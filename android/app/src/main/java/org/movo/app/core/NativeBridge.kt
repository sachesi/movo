package org.movo.app.core

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asExecutor
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import java.util.concurrent.atomic.AtomicLong

/**
 * A command the core refused. [code] names the kind of failure (timeout, network, provider,
 * session, malformed, other), which is what the app puts into words; the message is for the log
 * and for a failure of no particular kind. [sessionRejected] is set when the provider turned the
 * stored session down, which is the only case where the app should forget it: a request that never
 * reached the provider says nothing about whether the session is still good.
 */
class BridgeException(message: String, val code: String, val sessionRejected: Boolean) : IllegalStateException(message)

/** Sends one serialized request to the core and returns its serialized reply. */
internal fun interface CoreTransport {
    fun send(request: String): String

    /**
     * Asks the core to drop the request sent under `request_id` [id], which then answers at once.
     * Only a read stops; a change the user asked for runs to the end.
     */
    fun cancel(id: Long) {}
}

@Serializable
@PublishedApi
internal data class BridgeEnvelope<T>(
    val data: T? = null,
    val error: String? = null,
    val code: String = "other",
    val rejected: Boolean = false,
)

object NativeBridge {
    val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }

    /**
     * The entry point into the Rust core.
     *
     * Declared here, private, and named exactly this. The symbol the core exports spells out the
     * package and class name of whatever declares it, and nothing checks the two against each
     * other at build time: moving this method to another class, marking it `internal` (which
     * mangles the name it gets on the JVM) or moving the file to another package all compile
     * cleanly and then fail with an UnsatisfiedLinkError on the app's first request.
     */
    private external fun invoke(request: String): String?

    /** Drops a read [invoke] is running under [id]; the same rules as [invoke] hold for its name. */
    private external fun drop(id: Long)

    /** Holds the library load off until something actually sends, so a test can swap it out first. */
    private object JniTransport : CoreTransport {
        init { System.loadLibrary("movo_android") }

        override fun send(request: String) =
            invoke(request) ?: """{"error":"The request stopped unexpectedly","code":"other","rejected":false}"""

        override fun cancel(id: Long) = drop(id)
    }

    private val requestIds = AtomicLong()

    /**
     * Where requests go. Held behind a lazy default so the Rust library is loaded on first use
     * rather than on first touch of this object, which is what lets a JVM test swap it out.
     */
    internal var transport: CoreTransport? = null

    /**
     * Where the blocking call and the parse of its reply run. Injected rather than named inline so
     * a test can hand the work to its own scheduler and know when it has finished.
     */
    @PublishedApi
    internal var dispatcher: CoroutineDispatcher = Dispatchers.IO

    private val core: CoreTransport get() = transport ?: JniTransport

    /** Resolves [core], which loads the Rust library on the calling thread. */
    internal fun warmUp() { core }

    @PublishedApi
    internal suspend fun rawCall(type: String, fields: JsonObject = buildJsonObject {}): String = withContext(dispatcher) {
        val id = requestIds.incrementAndGet()
        val request = buildJsonObject { put("request_id", id); put("type", type); fields.forEach { (key, value) -> put(key, value) } }
        exchange(id, request.toString())
    }

    suspend fun call(type: String, fields: JsonObject = buildJsonObject {}): String = withContext(dispatcher) {
        val response = json.parseToJsonElement(rawCall(type, fields)).jsonObject
        response["error"]?.jsonPrimitive?.content?.let {
            throw BridgeException(
                it,
                response["code"]?.jsonPrimitive?.content ?: "other",
                response["rejected"]?.jsonPrimitive?.booleanOrNull == true,
            )
        }
        response.getValue("data").toString()
    }

    /**
     * Sends [request] from a worker of [dispatcher], so the caller waits for the reply without
     * being held to it. Blocking the caller on the core held a cancelled caller, and any timeout
     * around it, until the core answered, which on a network that swallows packets is over a
     * minute. A caller that stops waiting is let go at once, and the core is asked to drop the
     * request rather than finish it for nobody.
     */
    private suspend fun exchange(id: Long, request: String): String = suspendCancellableCoroutine { waiting ->
        val lock = Any()
        // Set while the core has the request, which is when there is something to drop.
        var sending: CoreTransport? = null
        var abandoned = false
        waiting.invokeOnCancellation {
            synchronized(lock) {
                abandoned = true
                sending?.cancel(id)
            }
        }
        dispatcher.asExecutor().execute {
            val reply = runCatching {
                val transport = core
                synchronized(lock) {
                    // Abandoned while queued: nothing has reached the core, so nothing is sent.
                    if (abandoned) return@execute
                    sending = transport
                }
                try {
                    transport.send(request)
                } finally {
                    synchronized(lock) { sending = null }
                }
            }
            waiting.resumeWith(reply)
        }
    }

    /**
     * Runs [type] on the core and decodes its envelope in a single JSON pass off the main thread,
     * avoiding intermediate `JsonElement` DOM allocation and string re-serialization.
     */
    suspend inline fun <reified T> decode(type: String, fields: JsonObject = buildJsonObject {}): T =
        withContext(dispatcher) {
            val envelope = json.decodeFromString<BridgeEnvelope<T>>(rawCall(type, fields))
            envelope.error?.let { throw BridgeException(it, envelope.code, envelope.rejected) }
            @Suppress("UNCHECKED_CAST")
            if (null is T) envelope.data as T
            else envelope.data ?: throw BridgeException("Missing response payload", "malformed", false)
        }
}

/**
 * Loads the Rust library from a worker thread, so the first real request does not pay for the
 * dlopen on whichever thread happens to make it.
 */
suspend fun warmUpNativeBridge() = withContext(Dispatchers.IO) { NativeBridge.warmUp() }
