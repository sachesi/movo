package org.movo.app

import com.sun.net.httpserver.HttpServer
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.movo.app.update.AppUpdater
import org.movo.app.update.ChecksumMismatchException
import org.movo.app.update.GitHubAsset
import org.movo.app.update.GitHubRelease
import org.movo.app.update.UPDATE_CHECK_INTERVAL_MS
import org.movo.app.update.UpdateCheckOutcome
import org.movo.app.update.cleanupCachedApks
import org.movo.app.update.isAllowedDownloadUrl
import org.movo.app.update.isNewerVersion
import org.movo.app.update.parseDigestSha256
import org.movo.app.update.parseSemVer
import org.movo.app.update.parseSha256Sum
import org.movo.app.update.selectReleaseUpdate
import org.movo.app.update.shouldAutoCheck
import java.io.File
import java.net.InetSocketAddress
import java.security.MessageDigest

class AppUpdaterTest {
    @get:Rule
    val tempFolder = TemporaryFolder()

    @Test
    fun semVerComparisonHandlesTagsAndRejectsInvalidVersions() {
        assertEquals(Triple(0, 7, 0), parseSemVer("v0.7.0"))
        assertEquals(Triple(1, 2, 0), parseSemVer("1.2"))
        assertEquals(Triple(0, 7, 1), parseSemVer("0.7.1-rc1"))
        assertNull(parseSemVer(""))
        assertNull(parseSemVer("latest"))

        assertTrue(isNewerVersion("v0.7.0", "0.6.0"))
        assertTrue(isNewerVersion("v0.6.1", "0.6.0"))
        assertTrue(isNewerVersion("v1.0.0", "0.9.9"))
        assertFalse(isNewerVersion("v0.6.0", "0.6.0"))
        assertFalse(isNewerVersion("v0.5.9", "0.6.0"))
        assertFalse(isNewerVersion("not-a-version", "0.6.0"))
    }

    @Test
    fun autoCheckIsOptInAndThrottledToTwelveHours() {
        val now = 1_000_000_000L
        assertFalse(shouldAutoCheck(enabled = false, nowMs = now, lastCheckMs = 0L))
        assertTrue(shouldAutoCheck(enabled = true, nowMs = now, lastCheckMs = 0L))
        assertFalse(shouldAutoCheck(enabled = true, nowMs = now, lastCheckMs = now - UPDATE_CHECK_INTERVAL_MS + 1_000L))
        assertTrue(shouldAutoCheck(enabled = true, nowMs = now, lastCheckMs = now - UPDATE_CHECK_INTERVAL_MS))
    }

    @Test
    fun downloadUrlGuardEnforcesHttpsAndGitHubHosts() {
        assertTrue(isAllowedDownloadUrl("https://api.github.com/repos/sachesi/movo/releases/latest"))
        assertTrue(isAllowedDownloadUrl("https://github.com/sachesi/movo/releases/download/v0.7.0/movo-0.7.0.apk"))
        assertTrue(isAllowedDownloadUrl("https://objects.githubusercontent.com/github-production-release-asset/foo"))
        assertFalse(isAllowedDownloadUrl("http://github.com/sachesi/movo/releases/download/v0.7.0/movo-0.7.0.apk"))
        assertFalse(isAllowedDownloadUrl("https://evil.example.com/movo-0.7.0.apk"))
        assertFalse(isAllowedDownloadUrl("https://github.com.evil.example.com/movo-0.7.0.apk"))
    }

    @Test
    fun checksumParsersValidateSixtyFourHexCharacters() {
        val valid = "a".repeat(64)
        assertEquals(valid, parseDigestSha256("sha256:$valid"))
        assertEquals(valid, parseDigestSha256(valid.uppercase()))
        assertNull(parseDigestSha256("sha256:short"))
        assertEquals(valid, parseSha256Sum("$valid  movo-0.7.0.apk\n", "movo-0.7.0.apk"))
        assertEquals(valid, parseSha256Sum("$valid *movo-0.7.0.apk", "movo-0.7.0.apk"))
        assertNull(parseSha256Sum("not-a-hash  movo-0.7.0.apk", "movo-0.7.0.apk"))
    }

    @Test
    fun releaseSelectionRejectsPrereleaseDraftUntrustedHostOrMissingChecksum() {
        val digest = "sha256:" + "b".repeat(64)
        val validApk = GitHubAsset(
            name = "movo-0.7.0.apk",
            downloadUrl = "https://github.com/sachesi/movo/releases/download/v0.7.0/movo-0.7.0.apk",
            size = 18_000_000L,
            digest = digest,
        )
        val base = GitHubRelease(
            tagName = "v0.7.0",
            name = "Movo 0.7.0",
            body = "Release notes",
            assets = listOf(validApk),
        )

        assertNotNull(selectReleaseUpdate(base, "0.6.0"))
        assertNull(selectReleaseUpdate(base.copy(draft = true), "0.6.0"))
        assertNull(selectReleaseUpdate(base.copy(prerelease = true), "0.6.0"))
        assertNull(selectReleaseUpdate(base, "0.7.0"))
        assertNull(selectReleaseUpdate(base.copy(assets = listOf(validApk.copy(digest = null))), "0.6.0"))
        assertNull(
            selectReleaseUpdate(
                base.copy(assets = listOf(validApk.copy(downloadUrl = "https://untrusted.example/movo.apk"))),
                "0.6.0",
            ),
        )
    }

    @Test
    fun updaterChecksDownloadsVerifiesAndRejectsTamperedApks() = runBlocking {
        val apkBytes = "fake-apk-binary-payload-for-sha256-verification".toByteArray()
        val goodHash = sha256Hex(apkBytes)
        val badHash = "0".repeat(64)

        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        val baseUrl = "http://127.0.0.1:${server.address.port}"
        var servedHash = goodHash

        server.createContext("/releases/latest") { exchange ->
            val payload = """
                {
                  "tag_name": "v0.7.0",
                  "name": "Movo 0.7.0",
                  "body": "Notes",
                  "draft": false,
                  "prerelease": false,
                  "html_url": "$baseUrl/releases/v0.7.0",
                  "assets": [
                    {
                      "name": "movo-0.7.0.apk",
                      "browser_download_url": "$baseUrl/download/movo-0.7.0.apk",
                      "size": ${apkBytes.size},
                      "digest": "sha256:$servedHash"
                    },
                    {
                      "name": "movo-0.7.0.apk.sha256",
                      "browser_download_url": "$baseUrl/download/movo-0.7.0.apk.sha256",
                      "size": 80
                    }
                  ]
                }
            """.trimIndent().toByteArray()
            exchange.sendResponseHeaders(200, payload.size.toLong())
            exchange.responseBody.use { it.write(payload) }
        }
        server.createContext("/download/movo-0.7.0.apk") { exchange ->
            exchange.sendResponseHeaders(200, apkBytes.size.toLong())
            exchange.responseBody.use { it.write(apkBytes) }
        }
        server.createContext("/download/movo-0.7.0.apk.sha256") { exchange ->
            val line = "$servedHash  movo-0.7.0.apk\n".toByteArray()
            exchange.sendResponseHeaders(200, line.size.toLong())
            exchange.responseBody.use { it.write(line) }
        }
        server.start()
        try {
            val updater = AppUpdater(apiUrl = "$baseUrl/releases/latest", allowLocalTest = true)

            assertEquals(UpdateCheckOutcome.UpToDate, updater.checkLatest("0.7.0"))

            val available = updater.checkLatest("0.6.0") as UpdateCheckOutcome.Available
            assertEquals("0.7.0", available.release.version)

            val cacheDir = tempFolder.newFolder("cache")
            var lastBytes = -1L
            val file = updater.downloadAndVerify(available.release, cacheDir, onProgress = { cur, _ -> lastBytes = cur })
            assertTrue(file.exists())
            assertEquals(apkBytes.size.toLong(), lastBytes)
            assertEquals(apkBytes.toList(), file.readBytes().toList())

            cleanupCachedApks(cacheDir)
            assertFalse(file.exists())

            // Tampered checksum must fail closed and leave no partial file behind.
            servedHash = badHash
            val tampered = updater.checkLatest("0.6.0") as UpdateCheckOutcome.Available
            var mismatchThrown = false
            try {
                updater.downloadAndVerify(tampered.release, cacheDir, onProgress = { _, _ -> })
            } catch (_: ChecksumMismatchException) {
                mismatchThrown = true
            }
            assertTrue("Expected ChecksumMismatchException", mismatchThrown)
            val leftOver = File(cacheDir, "updates").listFiles().orEmpty()
            assertEquals(0, leftOver.size)
        } finally {
            server.stop(0)
        }
    }

    private fun sha256Hex(bytes: ByteArray): String =
        MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
}
