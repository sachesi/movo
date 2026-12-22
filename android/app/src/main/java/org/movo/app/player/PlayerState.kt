package org.movo.app.player

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.unit.IntSize
import org.movo.app.core.StreamEntry
import org.movo.app.core.SubtitleTrack
import org.movo.app.settings.VideoFit

/** Transient HUD indicator shown while swiping vertically for brightness or volume. */
internal sealed interface GestureFeedback {
    data class Brightness(val fraction: Float) : GestureFeedback
    data class Volume(val fraction: Float) : GestureFeedback
}

/**
 * Playback state belonging to one stream bundle. Remembered with the bundle's content identity
 * (`id`, `translatorId`, `season`, `episode`) so background storyboard arrival does not reset
 * playback state, while switching episodes starts cleanly.
 */
@Stable
class PlayerContentState(
    initialStream: StreamEntry?,
    initialSubtitle: SubtitleTrack?,
    initialPositionMs: Long,
) {
    var stream by mutableStateOf(initialStream)
    var urlIndex by mutableIntStateOf(0)
    var retryTrigger by mutableIntStateOf(0)
    var brokenFiles = emptySet<String>()
    var subtitle by mutableStateOf(initialSubtitle)
    var playbackError by mutableStateOf<String?>(null)
    var completed by mutableStateOf(false)
    var everReady by mutableStateOf(false)
    var historySynced by mutableStateOf(false)
    var playWhenReady by mutableStateOf(false)
    var positionMs by mutableLongStateOf(initialPositionMs)
    var pendingSeekTargetMs by mutableStateOf<Long?>(null)
    var pendingSeekCommittedAtMs by mutableLongStateOf(0L)
    var timelineScrubbing by mutableStateOf(false)
    var hiddenSeekDirection by mutableStateOf<Key?>(null)
    var hiddenSeekPendingCommit by mutableStateOf(false)
    var durationMs by mutableLongStateOf(0L)
    var bufferedMs by mutableLongStateOf(0L)
    var videoFrame by mutableStateOf(IntSize.Zero)
    var upNextDismissed by mutableStateOf(false)
    internal var audioTracks by mutableStateOf<List<AudioTrackOption>>(emptyList())
}

@Stable
class TimelineHoldState {
    var direction by mutableStateOf<Key?>(null)
    var startedAtMs by mutableLongStateOf(0L)
    var appliedSeconds by mutableIntStateOf(0)
}

@Stable
class PlayerUiState(initialSpeed: Float) {
    var playbackSpeed by mutableFloatStateOf(initialSpeed)
    var controlsVisible by mutableStateOf(true)
    var controlsLocked by mutableStateOf(false)
    var isPlaying by mutableStateOf(false)
    var isBuffering by mutableStateOf(false)
    var videoScale by mutableFloatStateOf(1f)
    var videoOffset by mutableStateOf(Offset.Zero)
    var videoSize by mutableStateOf(IntSize.Zero)
    var seekFeedback by mutableStateOf<Pair<Int, Long>?>(null)
    var statusMessageRes by mutableStateOf<Int?>(null)
    var videoFitOverride by mutableStateOf<VideoFit?>(null)
    internal var gestureFeedback by mutableStateOf<GestureFeedback?>(null)
    var openMenuCount by mutableIntStateOf(0)
    val menuOpen: Boolean get() = openMenuCount > 0
    var preparedContentKey by mutableStateOf<Triple<Long, Long?, Long?>?>(null)
    var subtitleLanguage by mutableStateOf<String?>(null)
}

internal const val SUBTITLES_OFF = ""

internal val SubtitleTrack.language: String get() = languageCode ?: code
