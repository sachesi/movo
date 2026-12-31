package org.movo.app.player

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.unit.IntSize
import androidx.media3.common.MimeTypes
import androidx.media3.common.PlaybackException
import org.movo.app.core.Season
import org.movo.app.core.StoryboardCue
import org.movo.app.core.StreamBundle
import org.movo.app.core.StreamEntry
import org.movo.app.settings.QualityMode
import org.movo.app.settings.VideoFit
import kotlin.math.abs

private const val MAX_VIDEO_ZOOM = 4f
private const val MIN_BUFFER_AFTER_REBUFFER_MS = 5_000
private const val TV_TARGET_BUFFER_BYTES = 32 * 1024 * 1024
private const val PHONE_TARGET_BUFFER_BYTES = 64 * 1024 * 1024
internal const val UP_NEXT_WINDOW_MS = 30_000L
private const val UP_NEXT_MIN_DURATION_MS = 60_000L
internal const val SEEK_SETTLE_TIMEOUT_MS = 1_500L
internal const val SEEK_SETTLE_MAX_MS = 5_000L

internal fun selectStream(
    bundle: StreamBundle,
    mode: QualityMode,
    preferredQuality: String? = null,
): StreamEntry? {
    val streams = bundle.streams.filter { it.urls.isNotEmpty() }
    if (streams.isEmpty()) return null
    streams.firstOrNull { it.quality == preferredQuality }?.let { return it }
    val target = preferredQuality?.qualityScore()?.takeIf { it > 0 } ?: mode.targetHeight
    return when {
        target != null -> streams.firstOrNull { it.quality.equals("${target}p", ignoreCase = true) }
            ?: streams.minByOrNull { abs(it.qualityScore() - target) }
        mode == QualityMode.Max -> streams.maxByOrNull { it.qualityScore() }
        else -> streams.first()
    }
}

internal fun nextLowerStream(bundle: StreamBundle, current: StreamEntry?): StreamEntry? {
    val currentScore = current?.qualityScore() ?: return null
    return bundle.streams
        .filter { it.urls.isNotEmpty() && it.qualityScore() < currentScore }
        .maxByOrNull { it.qualityScore() }
}

internal fun nextSource(urls: List<String>, index: Int, brokenFiles: Set<String>): Int? =
    (index + 1 until urls.size).firstOrNull { urls[it].file() !in brokenFiles }

internal fun String.file() = substringAfter("://").substringAfter('/', "")

internal fun isHostFailure(errorCode: Int) =
    errorCode / 1000 == PlaybackException.ERROR_CODE_IO_UNSPECIFIED / 1000

internal fun subtitleMimeType(url: String): String {
    val path = url.substringBefore('?').substringBefore('#').lowercase()
    return when {
        path.endsWith(".srt") -> MimeTypes.APPLICATION_SUBRIP
        path.endsWith(".ass") || path.endsWith(".ssa") -> MimeTypes.TEXT_SSA
        else -> MimeTypes.TEXT_VTT
    }
}

/**
 * Returns safe `(minBufferMs, maxBufferMs, targetBufferBytes)` for a user-chosen buffer window,
 * bounding memory on low-RAM TV devices.
 */
internal fun loadControlConfig(bufferSeconds: Int, isTv: Boolean): Triple<Int, Int, Int> {
    val maxMs = (bufferSeconds.coerceAtLeast(5)) * 1_000
    val minMs = (maxMs / 2).coerceAtLeast(MIN_BUFFER_AFTER_REBUFFER_MS)
    val maxBytes = if (isTv) TV_TARGET_BUFFER_BYTES else PHONE_TARGET_BUFFER_BYTES
    return Triple(minMs, maxMs, maxBytes)
}

internal fun adjustLevel(current: Float, dragDeltaY: Float, containerHeightPx: Float): Float {
    if (containerHeightPx <= 0f) return current.coerceIn(0f, 1f)
    val delta = -dragDeltaY / (containerHeightPx * 0.65f)
    return (current + delta).coerceIn(0f, 1f)
}

internal fun updateVideoTransform(
    scale: Float,
    offset: Offset,
    centroid: Offset,
    pan: Offset,
    zoomChange: Float,
    size: IntSize,
): Pair<Float, Offset> {
    val newScale = (scale * zoomChange).coerceIn(1f, MAX_VIDEO_ZOOM)
    if (newScale == 1f || size.width <= 0 || size.height <= 0) return newScale to Offset.Zero

    val ratio = newScale / scale
    val center = Offset(size.width / 2f, size.height / 2f)
    val moved = offset * ratio + (centroid - center) * (1f - ratio) + pan
    val maxX = size.width * (newScale - 1f) / 2f
    val maxY = size.height * (newScale - 1f) / 2f
    return newScale to Offset(
        moved.x.coerceIn(-maxX, maxX),
        moved.y.coerceIn(-maxY, maxY),
    )
}

internal fun playbackStartPosition(
    sameContent: Boolean,
    currentPosition: Long,
    resumePosition: Long,
    everReady: Boolean = true,
): Long = if (sameContent && (everReady || currentPosition > 0L)) currentPosition.coerceAtLeast(0L) else resumePosition

internal fun storyboardSpriteSizes(cues: List<StoryboardCue>) = cues
    .groupBy { it.imageUrl }
    .mapValues { (_, imageCues) ->
        imageCues.maxOf { it.x + it.width } to imageCues.maxOf { it.y + it.height }
    }

internal fun episodeMenuAnchorIndex(currentIndex: Int) = (currentIndex - 2).coerceAtLeast(0)

internal fun shouldAutoHideControls(
    visible: Boolean,
    playing: Boolean,
    menuOpen: Boolean,
    scrubbing: Boolean = false,
) = visible && playing && !menuOpen && !scrubbing

internal fun seekTarget(currentMs: Long, durationMs: Long, seconds: Int): Long {
    val target = currentMs + seconds * 1_000L
    return if (durationMs > 0L) target.coerceIn(0L, durationMs) else target.coerceAtLeast(0L)
}

internal fun nextSeekTarget(logicalTargetMs: Long?, reportedPositionMs: Long, durationMs: Long, seconds: Int) =
    seekTarget(logicalTargetMs ?: reportedPositionMs, durationMs, seconds)

internal fun seekTargetSettled(targetMs: Long, reportedPositionMs: Long) =
    abs(targetMs - reportedPositionMs) <= 1_000L

internal fun shouldClearPendingSeek(
    pendingMs: Long,
    reportedPositionMs: Long,
    scrubbing: Boolean,
    isBuffering: Boolean,
    elapsedSinceCommitMs: Long,
): Boolean {
    if (scrubbing) return false
    if (seekTargetSettled(pendingMs, reportedPositionMs)) return true
    if (!isBuffering && elapsedSinceCommitMs >= SEEK_SETTLE_TIMEOUT_MS) return true
    return elapsedSinceCommitMs >= SEEK_SETTLE_MAX_MS
}

internal fun shouldResetCompletedAfterSeek(targetMs: Long, durationMs: Long): Boolean =
    durationMs <= 0L || targetMs < (durationMs - 1_000L).coerceAtLeast(0L)

internal fun playerHeaderTitles(
    title: String,
    seasonTitle: String?,
    episodeTitle: String?,
    isTv: Boolean,
): Pair<String, String?> {
    val cleanEpisode = episodeTitle?.takeUnless { it.isBlank() || it == title }
        ?: return title to null
    if (!isTv) return "$title • $cleanEpisode" to null
    val season = seasonTitle?.takeIf { it.isNotBlank() && !cleanEpisode.contains(it, ignoreCase = true) }
    val subtitle = listOfNotNull(season, cleanEpisode).joinToString(" • ")
    return title to subtitle
}

internal fun shouldShowControlsForPause(
    playing: Boolean,
    playWhenReady: Boolean,
    isTv: Boolean,
    showOnPause: Boolean,
) = isTv && showOnPause && !playing && !playWhenReady

internal fun timelineSeekSeconds(heldMs: Long): Int {
    val elapsed = heldMs.coerceAtLeast(0L)
    return when {
        elapsed < TV_TIMELINE_HOLD_DELAY_MS -> TV_TIMELINE_SEEK_SECONDS
        elapsed < TV_TIMELINE_FAST_HOLD_MS -> TV_TIMELINE_SEEK_SECONDS + (((elapsed - TV_TIMELINE_HOLD_DELAY_MS) / 250L) * 30L).toInt()
        else -> (TV_TIMELINE_SEEK_SECONDS + 180 + (((elapsed - TV_TIMELINE_FAST_HOLD_MS) / 250L) * 60L).toInt())
            .coerceAtMost(TV_TIMELINE_MAX_SEEK_SECONDS)
    }
}

internal fun formatSeekDelta(
    seconds: Int,
    minuteUnit: String = "m",
    secondUnit: String = "s",
): String {
    val sign = if (seconds > 0) "+" else "-"
    val magnitude = abs(seconds)
    val minutes = magnitude / 60
    val remSeconds = magnitude % 60
    return when {
        minutes == 0 -> "$sign$magnitude$secondUnit"
        remSeconds == 0 -> "$sign$minutes$minuteUnit"
        else -> "$sign$minutes$minuteUnit $remSeconds$secondUnit"
    }
}

internal fun remainingPlaybackTimeMs(durationMs: Long, positionMs: Long, speed: Float): Long =
    (((durationMs - positionMs).coerceAtLeast(0L)).toDouble() / speed.coerceAtLeast(0.01f)).toLong()

internal fun tvControlsVisibleAfterKey(visible: Boolean, key: Key) =
    if (key == Key.DirectionUp) !visible else visible

internal fun nextVideoFit(current: VideoFit): VideoFit = when (current) {
    VideoFit.Contain -> VideoFit.Cover
    VideoFit.Cover -> VideoFit.Fill
    VideoFit.Fill -> VideoFit.Contain
}

internal fun shouldShowUpNext(
    positionMs: Long,
    durationMs: Long,
    completed: Boolean,
    hasNextEpisode: Boolean,
    dismissed: Boolean,
): Boolean {
    if (!hasNextEpisode || dismissed) return false
    if (completed) return true
    return durationMs >= UP_NEXT_MIN_DURATION_MS && (durationMs - positionMs) in 1L..UP_NEXT_WINDOW_MS
}

internal fun nextEpisodeLabel(seasons: List<Season>, currentSeason: Long?, currentEpisode: Long?): String? {
    val flat = seasons.flatMap { season -> season.episodes.map { episode -> season to episode } }
    val index = flat.indexOfFirst { (season, episode) -> season.id == currentSeason && episode.id == currentEpisode }
    if (index < 0) return null
    val (nextSeason, nextEpisode) = flat.getOrNull(index + 1) ?: return null
    return "${nextSeason.title} • ${nextEpisode.title}"
}

/** Short resolution pill label for the quality button, e.g. "1080p", "4K", "720p". */
internal fun shortQualityTag(quality: String?): String? {
    val raw = quality?.takeIf { it.isNotBlank() } ?: return null
    return when {
        raw.contains("2160", ignoreCase = true) || raw.contains("4K", ignoreCase = true) -> "4K"
        raw.contains("1440", ignoreCase = true) || raw.contains("2K", ignoreCase = true) -> "2K"
        raw.contains("Ultra", ignoreCase = true) -> "1080+"
        else -> Regex("""\d{3,4}p""", RegexOption.IGNORE_CASE).find(raw)?.value ?: raw.take(6)
    }
}

private fun StreamEntry.qualityScore() = quality.qualityScore()

private fun String.qualityScore(): Int = when {
    contains("2160", ignoreCase = true) || contains("4K", ignoreCase = true) -> 2160
    contains("1440", ignoreCase = true) || contains("2K", ignoreCase = true) -> 1440
    else -> Regex("""\d{3,4}""").find(this)?.value?.toIntOrNull() ?: 0
}
