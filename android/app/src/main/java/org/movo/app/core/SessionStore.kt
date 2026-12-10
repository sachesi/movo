package org.movo.app.core

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.util.Base64
import androidx.datastore.core.DataStore
import androidx.datastore.core.IOException
import androidx.datastore.core.handlers.ReplaceFileCorruptionHandler
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.core.stringSetPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withContext
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import java.security.KeyStore
import java.security.UnrecoverableKeyException
import javax.crypto.BadPaddingException
import javax.crypto.Cipher
import javax.crypto.IllegalBlockSizeException
import javax.crypto.KeyGenerator
import javax.crypto.spec.GCMParameterSpec

/** Saved playback position and optional duration for one movie or episode. */
data class ProgressSnapshot(val positionMs: Long, val durationMs: Long = 0L) {
    val fraction: Float
        get() = if (durationMs > 0L) (positionMs.toFloat() / durationMs).coerceIn(0f, 1f) else 0f
}

/**
 * Auth credentials live in their own DataStore so periodic 5-second playback progress writes
 * never rewrite or risk corrupting the file holding the encrypted session secret.
 */
private val Context.sessionDataStore by preferencesDataStore(
    name = SESSION_STORE_NAME,
    corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
)

private val Context.accountDataStore by preferencesDataStore(
    name = ACCOUNT_STORE_NAME,
    corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
)

private const val SESSION_STORE_NAME = "session"
private const val ACCOUNT_STORE_NAME = "account"
private const val MAX_PROGRESS_ENTRIES = 200

/**
 * Whether [error] says the stored session can never be decrypted: the ciphertext does not match
 * the key, the key was invalidated or cannot be recovered, or the stored bytes are no ciphertext
 * at all. A keystore that failed for a moment says none of that, and signing the user out over it
 * would lose a session that still works.
 */
internal fun isUnreadable(error: Exception) =
    error is BadPaddingException ||
        error is IllegalBlockSizeException ||
        error is KeyPermanentlyInvalidatedException ||
        error is UnrecoverableKeyException ||
        error is IllegalArgumentException

private val SESSION = stringPreferencesKey("session")
private val PROFILE = stringPreferencesKey("profile")

private fun progressKeyOf(key: String) = longPreferencesKey("progress:$key")
private fun progressDurationKeyOf(key: String) = longPreferencesKey("progress_dur:$key")
private fun progressTimeKeyOf(key: String) = longPreferencesKey("progress_ts:$key")
private fun lastEpisodeKeyOf(userId: String, postId: Long) = stringPreferencesKey("lastep:$userId:$postId")
private fun searchHistoryKeyOf(userId: String) = stringPreferencesKey("search-history:$userId")
private fun seenNotificationsKeyOf(userId: String) = stringSetPreferencesKey("seen-notifications:$userId")

class SessionStore private constructor(
    private val store: DataStore<Preferences>,
    private val authStore: DataStore<Preferences>,
) {
    constructor(context: Context) : this(context.accountDataStore, context.sessionDataStore)

    constructor(context: Context, store: DataStore<Preferences>) : this(store, store)

    private val keyStore by lazy { KeyStore.getInstance("AndroidKeyStore").apply { load(null) } }

    // Resolved once: two callers racing here would each generate a key, and the second would
    // replace the alias the first had already encrypted the session under.
    private val key by lazy {
        keyStore.getKey("movo-session", null) ?: KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").run {
            init(
                KeyGenParameterSpec.Builder("movo-session", KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                    .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                    .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .build(),
            )
            generateKey()
        }
    }

    private suspend fun readFrom(target: DataStore<Preferences>): Preferences = target.data
        .catch { if (it is IOException) emit(emptyPreferences()) else throw it }
        .first()

    /**
     * Migrates legacy credentials stored in `account.preferences_pb` into `session.preferences_pb`
     * on first read so upgrades from 0.6.0 stay signed in.
     */
    private suspend fun readAuth(): Preferences {
        val current = readFrom(authStore)
        if (authStore === store || current[SESSION] != null || current[PROFILE] != null) return current
        val legacy = readFrom(store)
        val legacySession = legacy[SESSION]
        val legacyProfile = legacy[PROFILE]
        if (legacySession == null && legacyProfile == null) return current
        authStore.edit { prefs ->
            legacySession?.let { prefs[SESSION] = it }
            legacyProfile?.let { prefs[PROFILE] = it }
        }
        store.edit { prefs ->
            prefs.remove(SESSION)
            prefs.remove(PROFILE)
        }
        return readFrom(authStore)
    }

    suspend fun secret(): String? = withContext(Dispatchers.IO) {
        readAuth()[SESSION]?.let { encoded ->
            try {
                val bytes = Base64.decode(encoded, Base64.NO_WRAP)
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, bytes, 0, 12))
                cipher.doFinal(bytes, 12, bytes.size - 12).decodeToString()
            } catch (error: Exception) {
                if (!isUnreadable(error)) throw error
                forgetSession()
            }
        }
    }

    private suspend fun forgetSession(): String? {
        authStore.edit { it.remove(SESSION); it.remove(PROFILE) }
        if (authStore !== store) {
            store.edit { it.remove(SESSION); it.remove(PROFILE) }
        }
        return null
    }

    /** The account as last seen, so the app can open on it while the provider is out of reach. */
    suspend fun profile(): UserProfile? = readAuth()[PROFILE]?.let {
        runCatching { NativeBridge.json.decodeFromString<UserProfile>(it) }.getOrNull()
    }

    suspend fun saveProfile(user: UserProfile) {
        authStore.edit { it[PROFILE] = NativeBridge.json.encodeToString(user) }
    }

    suspend fun saveSecret(value: String?) {
        if (value == null) {
            forgetSession()
            return
        }
        withContext(Dispatchers.IO) {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, key)
            val bytes = cipher.iv + cipher.doFinal(value.encodeToByteArray())
            authStore.edit { it[SESSION] = Base64.encodeToString(bytes, Base64.NO_WRAP) }
        }
    }

    suspend fun progress(key: String) = readFrom(store)[progressKeyOf(key)] ?: 0L

    suspend fun saveProgress(key: String, position: Long, durationMs: Long = 0L) {
        val now = System.currentTimeMillis()
        store.edit { prefs ->
            prefs[progressKeyOf(key)] = position
            if (durationMs > 0L) prefs[progressDurationKeyOf(key)] = durationMs
            prefs[progressTimeKeyOf(key)] = now
            pruneExcessProgress(prefs)
        }
    }

    suspend fun clearProgress(key: String) {
        store.edit { prefs ->
            prefs.remove(progressKeyOf(key))
            prefs.remove(progressDurationKeyOf(key))
            prefs.remove(progressTimeKeyOf(key))
        }
    }

    suspend fun clearProgressForMedia(userId: String, mediaId: Long) {
        val prefixes = listOf(
            "progress:$userId:$mediaId:",
            "progress_dur:$userId:$mediaId:",
            "progress_ts:$userId:$mediaId:",
        )
        store.edit { preferences ->
            preferences.asMap().keys
                .filter { key -> prefixes.any { key.name.startsWith(it) } }
                .forEach { preferences.remove(it) }
            preferences.remove(lastEpisodeKeyOf(userId, mediaId))
        }
    }

    /**
     * Drops local resume points and last-episode markers for titles no longer present in the
     * account's remote history, while keeping entries updated since [protectSinceMs] intact.
     */
    suspend fun reconcileMedia(userId: String, activeMediaIds: Set<Long>, protectSinceMs: Long) {
        val progressPrefix = "progress:$userId:"
        val lastEpPrefix = "lastep:$userId:"
        store.edit { prefs ->
            val snapshot = prefs.asMap()
            val protectedMedia = HashSet<Long>()
            val removableProgressKeys = ArrayList<String>()
            for ((prefKey, _) in snapshot) {
                val name = prefKey.name
                if (!name.startsWith(progressPrefix)) continue
                val suffix = name.removePrefix(progressPrefix)
                val mediaId = suffix.substringBefore(':').toLongOrNull() ?: continue
                val updatedAt = (snapshot[progressTimeKeyOf("$userId:$suffix")] as? Long) ?: 0L
                if (mediaId in activeMediaIds || updatedAt >= protectSinceMs) {
                    protectedMedia += mediaId
                } else {
                    removableProgressKeys += "$userId:$suffix"
                }
            }
            for (key in removableProgressKeys) {
                prefs.remove(progressKeyOf(key))
                prefs.remove(progressDurationKeyOf(key))
                prefs.remove(progressTimeKeyOf(key))
            }
            for (prefKey in snapshot.keys) {
                if (!prefKey.name.startsWith(lastEpPrefix)) continue
                val mediaId = prefKey.name.removePrefix(lastEpPrefix).toLongOrNull() ?: continue
                if (mediaId !in activeMediaIds && mediaId !in protectedMedia) {
                    prefs.remove(prefKey)
                }
            }
        }
    }

    /** Saved progress for every episode (or 0:0 for a film) of [mediaId]. */
    suspend fun mediaProgress(userId: String, mediaId: Long): Map<Pair<Long, Long>, ProgressSnapshot> {
        val prefix = "progress:$userId:$mediaId:"
        val snapshot = readFrom(store).asMap()
        val result = LinkedHashMap<Pair<Long, Long>, ProgressSnapshot>()
        for ((prefKey, rawValue) in snapshot) {
            if (!prefKey.name.startsWith(prefix)) continue
            val pos = rawValue as? Long ?: continue
            if (pos <= 0L) continue
            val parts = prefKey.name.removePrefix(prefix).split(':')
            if (parts.size != 2) continue
            val season = parts[0].toLongOrNull() ?: continue
            val episode = parts[1].toLongOrNull() ?: continue
            val key = "$userId:$mediaId:$season:$episode"
            val duration = (snapshot[progressDurationKeyOf(key)] as? Long) ?: 0L
            result[season to episode] = ProgressSnapshot(pos, duration)
        }
        return result
    }

    /** Most recently updated progress snapshot per media ID, for History cards. */
    suspend fun latestProgressByMedia(userId: String): Map<Long, ProgressSnapshot> {
        val prefix = "progress:$userId:"
        val snapshot = readFrom(store).asMap()
        val best = LinkedHashMap<Long, Pair<Long, ProgressSnapshot>>()
        for ((prefKey, rawValue) in snapshot) {
            if (!prefKey.name.startsWith(prefix)) continue
            val pos = rawValue as? Long ?: continue
            if (pos <= 0L) continue
            val suffix = prefKey.name.removePrefix(prefix)
            val mediaId = suffix.substringBefore(':').toLongOrNull() ?: continue
            val key = "$userId:$suffix"
            val duration = (snapshot[progressDurationKeyOf(key)] as? Long) ?: 0L
            val ts = (snapshot[progressTimeKeyOf(key)] as? Long) ?: 0L
            val existing = best[mediaId]
            if (existing == null || ts >= existing.first) {
                best[mediaId] = ts to ProgressSnapshot(pos, duration)
            }
        }
        return best.mapValues { it.value.second }
    }

    /**
     * What a title was last played as (season, episode, translatorId), for resume-on-reopen. A
     * movie has no season or episode and keeps only its voice-over.
     */
    suspend fun lastWatchedEpisode(userId: String, postId: Long): Triple<Long?, Long?, Long>? {
        val parts = readFrom(store)[lastEpisodeKeyOf(userId, postId)]?.split('|') ?: return null
        if (parts.size != 3) return null
        val translatorId = parts[2].toLongOrNull() ?: return null
        return Triple(parts[0].toLongOrNull(), parts[1].toLongOrNull(), translatorId)
    }

    suspend fun saveLastEpisode(userId: String, postId: Long, season: Long?, episode: Long?, translatorId: Long) {
        store.edit { it[lastEpisodeKeyOf(userId, postId)] = "${season ?: ""}|${episode ?: ""}|$translatorId" }
    }

    suspend fun searchHistory(userId: String): List<String> =
        readFrom(store)[searchHistoryKeyOf(userId)]?.let {
            runCatching { NativeBridge.json.decodeFromString<List<String>>(it) }.getOrDefault(emptyList())
        }.orEmpty()

    suspend fun saveSearch(userId: String, query: String): List<String> {
        val values = (listOf(query) + searchHistory(userId).filterNot { it.equals(query, true) }).take(20)
        store.edit { it[searchHistoryKeyOf(userId)] = NativeBridge.json.encodeToString(values) }
        return values
    }

    suspend fun clearSearchHistory(userId: String) {
        store.edit { it.remove(searchHistoryKeyOf(userId)) }
    }

    suspend fun seenNotifications(userId: String): Set<String> =
        readFrom(store)[seenNotificationsKeyOf(userId)].orEmpty()

    suspend fun markNotificationsSeen(userId: String, keys: Set<String>) {
        store.edit { it[seenNotificationsKeyOf(userId)] = keys }
    }

    private fun pruneExcessProgress(prefs: androidx.datastore.preferences.core.MutablePreferences) {
        val snapshot = prefs.asMap()
        val entries = snapshot.keys
            .mapNotNull { prefKey ->
                if (!prefKey.name.startsWith("progress:")) return@mapNotNull null
                val rawKey = prefKey.name.removePrefix("progress:")
                val ts = (snapshot[progressTimeKeyOf(rawKey)] as? Long) ?: 0L
                rawKey to ts
            }
        if (entries.size <= MAX_PROGRESS_ENTRIES) return
        entries.sortedBy { it.second }
            .take(entries.size - MAX_PROGRESS_ENTRIES)
            .forEach { (rawKey, _) ->
                prefs.remove(progressKeyOf(rawKey))
                prefs.remove(progressDurationKeyOf(rawKey))
                prefs.remove(progressTimeKeyOf(rawKey))
            }
    }
}
