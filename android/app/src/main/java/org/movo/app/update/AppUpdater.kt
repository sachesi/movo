package org.movo.app.update

import android.content.Context
import android.content.Intent
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import androidx.core.net.toUri
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.io.IOException
import java.security.MessageDigest
import java.util.concurrent.TimeUnit

internal const val GITHUB_LATEST_RELEASE_URL =
    "https://api.github.com/repos/sachesi/movo/releases/latest"
internal const val UPDATE_CHECK_INTERVAL_MS = 12L * 60L * 60L * 1_000L
private const val MAX_APK_BYTES = 150L * 1024L * 1024L
private const val MAX_CHECKSUM_BYTES = 4 * 1024
private const val UPDATES_DIR = "updates"
private const val APK_MIME_TYPE = "application/vnd.android.package-archive"
private const val BUFFER_BYTES = 16 * 1024

private val HEX_SHA256 = Regex("^[0-9a-f]{64}$")
private val SAFE_VERSION_CHARS = Regex("[^0-9A-Za-z._-]")

@Serializable
internal data class GitHubRelease(
    @SerialName("tag_name") val tagName: String,
    val name: String = "",
    val body: String = "",
    val draft: Boolean = false,
    val prerelease: Boolean = false,
    @SerialName("html_url") val htmlUrl: String = "",
    val assets: List<GitHubAsset> = emptyList(),
)

@Serializable
internal data class GitHubAsset(
    val name: String,
    @SerialName("browser_download_url") val downloadUrl: String,
    val size: Long = 0L,
    @SerialName("content_type") val contentType: String = "",
    val digest: String? = null,
)

internal data class UpdateRelease(
    val version: String,
    val title: String,
    val notes: String,
    val apkUrl: String,
    val apkName: String,
    val apkSizeBytes: Long,
    val sha256Url: String?,
    val expectedDigestSha256: String?,
    val releasePageUrl: String,
)

internal sealed interface UpdateCheckOutcome {
    data object UpToDate : UpdateCheckOutcome
    data class Available(val release: UpdateRelease) : UpdateCheckOutcome
    data class Failed(val message: String) : UpdateCheckOutcome
}

internal class ChecksumMismatchException : IOException("APK SHA-256 verification failed")
internal class MissingChecksumException : IOException("Release is missing a SHA-256 checksum")

internal fun parseSemVer(raw: String): Triple<Int, Int, Int>? {
    val cleaned = raw.trim().removePrefix("v").removePrefix("V")
        .substringBefore('-')
        .substringBefore('+')
    if (cleaned.isEmpty()) return null
    val parts = cleaned.split('.')
    if (parts.size !in 2..3) return null
    val major = parts[0].toIntOrNull()?.takeIf { it >= 0 } ?: return null
    val minor = parts[1].toIntOrNull()?.takeIf { it >= 0 } ?: return null
    val patch = if (parts.size == 3) parts[2].toIntOrNull()?.takeIf { it >= 0 } ?: return null else 0
    return Triple(major, minor, patch)
}

internal fun isNewerVersion(remote: String, current: String): Boolean {
    val remoteVer = parseSemVer(remote) ?: return false
    val currentVer = parseSemVer(current) ?: return false
    return when {
        remoteVer.first != currentVer.first -> remoteVer.first > currentVer.first
        remoteVer.second != currentVer.second -> remoteVer.second > currentVer.second
        else -> remoteVer.third > currentVer.third
    }
}

internal fun shouldAutoCheck(enabled: Boolean, nowMs: Long, lastCheckMs: Long): Boolean =
    enabled && (lastCheckMs <= 0L || nowMs - lastCheckMs >= UPDATE_CHECK_INTERVAL_MS)

internal fun isAllowedDownloadUrl(url: String, allowLocalTest: Boolean = false): Boolean {
    val parsed = url.toHttpUrlOrNull() ?: return false
    val host = parsed.host.lowercase()
    if (allowLocalTest && (host == "127.0.0.1" || host == "localhost")) {
        return parsed.scheme == "http" || parsed.scheme == "https"
    }
    if (parsed.scheme != "https") return false
    return host == "github.com" ||
        host == "api.github.com" ||
        host.endsWith(".githubusercontent.com")
}

internal fun parseDigestSha256(digest: String?): String? {
    val raw = digest?.trim()?.lowercase() ?: return null
    val hex = raw.removePrefix("sha256:").trim()
    return hex.takeIf { HEX_SHA256.matches(it) }
}

internal fun parseSha256Sum(content: String, expectedFileName: String? = null): String? {
    val lines = content.lineSequence().map { it.trim() }.filter { it.isNotEmpty() }.toList()
    if (lines.isEmpty()) return null
    val parsed = lines.mapNotNull { line ->
        val parts = line.split(Regex("\\s+"), limit = 2)
        val hash = parts[0].lowercase()
        if (!HEX_SHA256.matches(hash)) return@mapNotNull null
        val file = parts.getOrNull(1)?.removePrefix("*")?.trim()
        hash to file
    }
    if (expectedFileName != null) {
        parsed.firstOrNull { (_, file) -> file == expectedFileName }?.let { return it.first }
    }
    return parsed.singleOrNull()?.first
}

internal fun selectReleaseUpdate(
    release: GitHubRelease,
    currentVersion: String,
    allowLocalTest: Boolean = false,
): UpdateRelease? {
    if (release.draft || release.prerelease) return null
    if (!isNewerVersion(release.tagName, currentVersion)) return null
    val apks = release.assets.filter { asset ->
        asset.name.endsWith(".apk", ignoreCase = true) &&
            isAllowedDownloadUrl(asset.downloadUrl, allowLocalTest)
    }
    val apk = apks.firstOrNull { it.name.startsWith("movo-", ignoreCase = true) }
        ?: apks.singleOrNull()
        ?: return null
    val shaAsset = release.assets.firstOrNull { asset ->
        asset.name.equals("${apk.name}.sha256", ignoreCase = true) &&
            isAllowedDownloadUrl(asset.downloadUrl, allowLocalTest)
    }
    val digestHash = parseDigestSha256(apk.digest)
    if (digestHash == null && shaAsset == null) return null
    val normalizedVersion = release.tagName.trim().removePrefix("v").removePrefix("V")
    return UpdateRelease(
        version = normalizedVersion,
        title = release.name.ifBlank { "Movo $normalizedVersion" },
        notes = release.body.trim(),
        apkUrl = apk.downloadUrl,
        apkName = apk.name,
        apkSizeBytes = apk.size,
        sha256Url = shaAsset?.downloadUrl,
        expectedDigestSha256 = digestHash,
        releasePageUrl = release.htmlUrl,
    )
}

internal fun cleanupCachedApks(cacheDir: File) {
    val dir = File(cacheDir, UPDATES_DIR)
    if (!dir.isDirectory) return
    dir.listFiles()?.forEach { file -> file.delete() }
}

internal fun canInstallPackages(context: Context): Boolean =
    Build.VERSION.SDK_INT < Build.VERSION_CODES.O || context.packageManager.canRequestPackageInstalls()

internal fun installPermissionIntent(context: Context): Intent =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, "package:${context.packageName}".toUri())
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    } else {
        Intent(Settings.ACTION_SECURITY_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }

internal fun installApkIntent(context: Context, apkFile: File): Intent {
    val uri = FileProvider.getUriForFile(context, "${context.packageName}.update_provider", apkFile)
    return Intent(Intent.ACTION_VIEW).apply {
        setDataAndType(uri, APK_MIME_TYPE)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}

internal class AppUpdater(
    private val apiUrl: String = GITHUB_LATEST_RELEASE_URL,
    private val allowLocalTest: Boolean = false,
    client: OkHttpClient? = null,
) {
    private val json = Json { ignoreUnknownKeys = true }
    private val http: OkHttpClient = client ?: OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .addNetworkInterceptor { chain ->
            val request = chain.request()
            if (!isAllowedDownloadUrl(request.url.toString(), allowLocalTest)) {
                throw IOException("Blocked untrusted update host: ${request.url.host}")
            }
            chain.proceed(request)
        }
        .build()

    suspend fun checkLatest(currentVersion: String): UpdateCheckOutcome = withContext(Dispatchers.IO) {
        if (!isAllowedDownloadUrl(apiUrl, allowLocalTest)) {
            return@withContext UpdateCheckOutcome.Failed("Invalid update endpoint")
        }
        val request = Request.Builder()
            .url(apiUrl)
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "Movo-Android/$currentVersion")
            .build()
        try {
            http.newCall(request).execute().use { response ->
                if (!response.isSuccessful) {
                    return@withContext UpdateCheckOutcome.Failed("HTTP ${response.code}")
                }
                val body = response.body?.string() ?: return@withContext UpdateCheckOutcome.Failed("Empty response")
                val release = json.decodeFromString<GitHubRelease>(body)
                val update = selectReleaseUpdate(release, currentVersion, allowLocalTest)
                if (update != null) UpdateCheckOutcome.Available(update) else UpdateCheckOutcome.UpToDate
            }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: IOException) {
            UpdateCheckOutcome.Failed(error.message ?: "Network error")
        } catch (error: Exception) {
            UpdateCheckOutcome.Failed(error.message ?: "Update check failed")
        }
    }

    suspend fun downloadAndVerify(
        release: UpdateRelease,
        cacheDir: File,
        onProgress: (downloadedBytes: Long, totalBytes: Long) -> Unit,
        onVerifying: () -> Unit = {},
    ): File = withContext(Dispatchers.IO) {
        if (!isAllowedDownloadUrl(release.apkUrl, allowLocalTest)) {
            throw IOException("Blocked untrusted APK download URL")
        }
        val expectedSha256 = resolveExpectedSha256(release)
        cleanupCachedApks(cacheDir)
        val updatesDir = File(cacheDir, UPDATES_DIR).apply { mkdirs() }
        val safeVersion = release.version.replace(SAFE_VERSION_CHARS, "_")
        val partFile = File(updatesDir, "movo-$safeVersion.apk.part")
        val finalFile = File(updatesDir, "movo-$safeVersion.apk")

        try {
            val actualSha256 = streamDownloadAndHash(release, partFile, onProgress)
            onVerifying()
            val matches = MessageDigest.isEqual(
                actualSha256.toByteArray(Charsets.US_ASCII),
                expectedSha256.toByteArray(Charsets.US_ASCII),
            )
            if (!matches) throw ChecksumMismatchException()
            if (finalFile.exists()) finalFile.delete()
            if (!partFile.renameTo(finalFile)) {
                partFile.copyTo(finalFile, overwrite = true)
                partFile.delete()
            }
            finalFile
        } catch (error: Throwable) {
            partFile.delete()
            throw error
        }
    }

    private suspend fun resolveExpectedSha256(release: UpdateRelease): String {
        val fileHash = release.sha256Url?.let { fetchSha256Asset(it, release.apkName) }
        val digestHash = release.expectedDigestSha256
        if (fileHash != null && digestHash != null && fileHash != digestHash) {
            throw ChecksumMismatchException()
        }
        return fileHash ?: digestHash ?: throw MissingChecksumException()
    }

    private suspend fun fetchSha256Asset(url: String, apkName: String): String {
        currentCoroutineContext().ensureActive()
        if (!isAllowedDownloadUrl(url, allowLocalTest)) {
            throw IOException("Blocked untrusted checksum URL")
        }
        val request = Request.Builder()
            .url(url)
            .header("User-Agent", "Movo-Android")
            .build()
        http.newCall(request).execute().use { response ->
            if (!response.isSuccessful) {
                throw IOException("Checksum fetch failed (HTTP ${response.code})")
            }
            val body = response.body ?: throw IOException("Empty checksum response")
            val text = body.byteStream().use { input ->
                val out = ByteArray(MAX_CHECKSUM_BYTES)
                var total = 0
                while (total < MAX_CHECKSUM_BYTES) {
                    val read = input.read(out, total, MAX_CHECKSUM_BYTES - total)
                    if (read < 0) break
                    total += read
                }
                String(out, 0, total, Charsets.UTF_8)
            }
            return parseSha256Sum(text, apkName) ?: throw MissingChecksumException()
        }
    }

    private suspend fun streamDownloadAndHash(
        release: UpdateRelease,
        target: File,
        onProgress: (Long, Long) -> Unit,
    ): String {
        val request = Request.Builder()
            .url(release.apkUrl)
            .header("User-Agent", "Movo-Android")
            .build()
        http.newCall(request).execute().use { response ->
            if (!response.isSuccessful) {
                throw IOException("APK download failed (HTTP ${response.code})")
            }
            val body = response.body ?: throw IOException("Empty APK response")
            val total = body.contentLength().takeIf { it > 0L } ?: release.apkSizeBytes
            if (total > MAX_APK_BYTES) throw IOException("APK exceeds maximum allowed size")
            val digest = MessageDigest.getInstance("SHA-256")
            var downloaded = 0L
            var lastReported = 0L
            onProgress(0L, total)
            body.byteStream().use { input ->
                target.outputStream().use { output ->
                    val buffer = ByteArray(BUFFER_BYTES)
                    while (true) {
                        currentCoroutineContext().ensureActive()
                        val read = input.read(buffer)
                        if (read < 0) break
                        downloaded += read
                        if (downloaded > MAX_APK_BYTES) {
                            throw IOException("APK exceeds maximum allowed size")
                        }
                        output.write(buffer, 0, read)
                        digest.update(buffer, 0, read)
                        if (downloaded - lastReported >= 64 * 1024 || (total > 0L && downloaded >= total)) {
                            lastReported = downloaded
                            onProgress(downloaded, total)
                        }
                    }
                }
            }
            return digest.digest().joinToString("") { "%02x".format(it) }
        }
    }
}
