package org.movo.app.player

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ActivityInfo
import android.graphics.Rect
import android.media.AudioManager
import android.os.Build
import android.os.SystemClock
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.app.PictureInPictureModeChangedInfo
import androidx.core.content.ContextCompat
import androidx.core.util.Consumer
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.media3.common.PlaybackException
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.Tracks
import androidx.media3.common.VideoSize
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import androidx.window.layout.FoldingFeature
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import org.movo.app.MainActivity
import org.movo.app.R
import org.movo.app.core.Season
import org.movo.app.core.StreamBundle
import org.movo.app.settings.AppSettings
import org.movo.app.settings.VideoFit
import org.movo.app.settings.label
import org.movo.app.ui.LocalFold
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.topHeight

internal const val PROGRESS_SAVE_INTERVAL_MS = 5_000L
internal const val TV_TIMELINE_SEEK_SECONDS = 2 * 60
internal const val TV_TIMELINE_HOLD_DELAY_MS = 500L
internal const val TV_TIMELINE_FAST_HOLD_MS = 2_000L
internal const val TV_TIMELINE_MAX_SEEK_SECONDS = 20 * 60

private const val PHONE_CONTROLS_TIMEOUT_MS = 3_500L
private const val SYNC_ERROR_VISIBLE_MS = 6_000L
private const val TV_CONTROLS_TIMEOUT_MS = 5_000L
private const val WATCHED_FRACTION = 0.9f

/** What the player asks of the rest of the app. */
@Stable
interface PlayerActions {
    fun saveProgress(positionMs: Long, durationMs: Long = 0L)
    fun playbackStarted(onResult: (Boolean) -> Unit)
    fun playbackCompleted()
    fun close(completed: Boolean, positionMs: Long, durationMs: Long = 0L)
    fun previousEpisode(completed: Boolean)
    fun nextEpisode(completed: Boolean)
    fun playEpisode(season: Long, episode: Long, completed: Boolean)
    fun openRating(positionMs: Long, durationMs: Long = 0L)

    /** [persist] is set when the user picked the quality, rather than a fallback choosing it. */
    fun qualityChanged(quality: String, persist: Boolean)
}

@Composable
fun PlayerScreen(
    bundle: StreamBundle,
    title: String,
    resumePositionMs: Long,
    preferredQuality: String?,
    syncError: String?,
    isTv: Boolean,
    hasPreviousEpisode: Boolean,
    hasNextEpisode: Boolean,
    seasons: List<Season>,
    settings: AppSettings,
    actions: PlayerActions,
    lockLandscape: Boolean,
) {
    val context = LocalContext.current
    val activity = LocalActivity.current
    val haptics = LocalHapticFeedback.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val playerFocusRequester = remember { FocusRequester() }
    val playPauseFocusRequester = remember { FocusRequester() }
    val upNextFocusRequester = remember { FocusRequester() }
    val contentKey = Triple(bundle.id, bundle.season, bundle.episode)
    val streamIdentity = remember(bundle.id, bundle.translatorId, bundle.season, bundle.episode) {
        listOf(bundle.id, bundle.translatorId, bundle.season, bundle.episode)
    }
    val currentSeasonObj = seasons.firstOrNull { it.id == bundle.season }
    val episodeTitle = currentSeasonObj?.episodes?.firstOrNull { it.id == bundle.episode }?.title
    val (headerTitle, headerSubtitle) = playerHeaderTitles(title, currentSeasonObj?.title, episodeTitle, isTv)
    val mediaDisplayTitle = episodeTitle?.takeUnless { it == title }?.let { "$title • $it" } ?: title

    val ui = remember { PlayerUiState(initialSpeed = settings.playbackSpeed) }
    val content = remember(streamIdentity) {
        val default = bundle.subtitles.firstOrNull { it.default }
        PlayerContentState(
            initialStream = selectStream(bundle, settings.qualityMode, preferredQuality),
            initialSubtitle = when (val chosen = ui.subtitleLanguage) {
                null -> default
                SUBTITLES_OFF -> null
                else -> bundle.subtitles.firstOrNull { it.language == chosen } ?: default
            },
            initialPositionMs = resumePositionMs,
        )
    }
    // Reset zoom/pan cleanly when moving to another episode.
    LaunchedEffect(streamIdentity) {
        ui.videoScale = 1f
        ui.videoOffset = Offset.Zero
    }

    val lastInteractionMs = remember { mutableLongStateOf(0L) }
    val latestBundle by rememberUpdatedState(bundle)
    val latestContent by rememberUpdatedState(content)
    val latestActions by rememberUpdatedState(actions)
    val latestAutoNext by rememberUpdatedState(settings.autoNext && hasNextEpisode)
    val latestIsTv by rememberUpdatedState(isTv)
    val latestPauseShowsControls by rememberUpdatedState(settings.tvPauseShowsControls)
    val latestHasPrev by rememberUpdatedState(hasPreviousEpisode)
    val latestHasNext by rememberUpdatedState(hasNextEpisode)

    var shownSyncError by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(syncError) {
        shownSyncError = syncError
        if (syncError != null) {
            delay(SYNC_ERROR_VISIBLE_MS)
            shownSyncError = null
        }
    }
    val noStreamsText = stringResource(R.string.no_streams)
    val playbackFailedText = stringResource(R.string.playback_failed)
    val mirrorUnavailableText = stringResource(R.string.mirror_unavailable)

    val headers = remember { StreamHeadersHolder(bundle.userAgent, bundle.referer) }
    headers.userAgent = bundle.userAgent
    headers.referer = bundle.referer

    // One ExoPlayer + MediaSession reused across episode switches instead of destroying codecs each time.
    val player = remember(settings.bufferSeconds, isTv) {
        createExoPlayer(context, headers, settings.bufferSeconds, isTv).apply {
            addListener(object : Player.Listener {
                override fun onPlaybackStateChanged(state: Int) {
                    val active = latestContent
                    ui.isBuffering = state == Player.STATE_BUFFERING
                    if (state == Player.STATE_READY) {
                        active.everReady = true
                        active.playbackError = null
                        if (!active.timelineScrubbing && active.pendingSeekTargetMs != null) {
                            active.pendingSeekTargetMs = null
                            active.positionMs = currentPosition.coerceAtLeast(0L)
                        }
                    }
                    if (state == Player.STATE_ENDED) {
                        active.completed = true
                        ui.controlsVisible = true
                        if (latestAutoNext && !active.upNextDismissed) latestActions.nextEpisode(true)
                        else latestActions.playbackCompleted()
                    }
                }

                override fun onTracksChanged(tracks: Tracks) {
                    val active = latestContent
                    active.audioTracks = extractAudioTracks(tracks)
                    applySubtitleSelection(this@apply, active.subtitle)
                }

                override fun onIsPlayingChanged(playing: Boolean) {
                    val active = latestContent
                    if (shouldShowControlsForPause(playing, active.playWhenReady, latestIsTv, latestPauseShowsControls)) {
                        ui.controlsVisible = true
                    }
                    if (playing && !active.historySynced) {
                        latestActions.playbackStarted { synced ->
                            if (synced) active.historySynced = true
                        }
                    }
                }

                override fun onPlayWhenReadyChanged(ready: Boolean, reason: Int) {
                    latestContent.playWhenReady = ready
                    if (shouldShowControlsForPause(false, ready, latestIsTv, latestPauseShowsControls)) {
                        ui.controlsVisible = true
                    }
                }

                override fun onPositionDiscontinuity(
                    oldPosition: Player.PositionInfo,
                    newPosition: Player.PositionInfo,
                    reason: Int,
                ) {
                    val active = latestContent
                    if (reason == Player.DISCONTINUITY_REASON_SEEK && !active.timelineScrubbing) {
                        active.pendingSeekTargetMs = null
                        active.positionMs = newPosition.positionMs.coerceAtLeast(0L)
                    }
                }

                override fun onVideoSizeChanged(videoSize: VideoSize) {
                    latestContent.videoFrame = IntSize(videoSize.width, videoSize.height)
                }

                override fun onPlayerError(error: PlaybackException) {
                    val active = latestContent
                    val urls = active.stream?.urls.orEmpty()
                    if (!isHostFailure(error.errorCode)) {
                        urls.getOrNull(active.urlIndex)?.let { active.brokenFiles += it.file() }
                    }
                    val next = nextSource(urls, active.urlIndex, active.brokenFiles)
                    if (next != null) {
                        active.urlIndex = next
                    } else {
                        val fallback = nextLowerStream(latestBundle, active.stream)
                        if (fallback != null) {
                            active.stream = fallback
                            active.urlIndex = 0
                            latestActions.qualityChanged(fallback.quality, false)
                        } else {
                            val rawMessage = error.message?.takeUnless {
                                it.isBlank() || it.equals("Source error", ignoreCase = true)
                            }
                            active.playbackError = rawMessage ?: playbackFailedText
                            ui.controlsVisible = true
                        }
                    }
                }
            })
        }
    }

    fun currentDurationMs(): Long = player.duration.takeIf { it > 0L } ?: content.durationMs

    fun finished(): Boolean {
        val duration = currentDurationMs()
        return content.completed || (duration > 0L && player.currentPosition >= duration * WATCHED_FRACTION)
    }

    fun exitPlayer() {
        player.pause()
        actions.close(finished(), player.currentPosition, currentDurationMs())
    }

    fun previousEpisode() {
        player.pause()
        actions.saveProgress(player.currentPosition, currentDurationMs())
        actions.previousEpisode(finished())
    }

    fun nextEpisode() {
        player.pause()
        actions.saveProgress(player.currentPosition, currentDurationMs())
        actions.nextEpisode(finished())
    }

    val latestPreviousEpisode by rememberUpdatedState({ previousEpisode() })
    val latestNextEpisode by rememberUpdatedState({ nextEpisode() })

    val mediaSession = remember(player) {
        createMediaSession(
            context = context,
            player = player,
            hasPrevious = { latestHasPrev },
            hasNext = { latestHasNext },
            onPrevious = { latestPreviousEpisode() },
            onNext = { latestNextEpisode() },
        )
    }
    DisposableEffect(mediaSession, player) {
        onDispose {
            mediaSession.release()
            player.release()
        }
    }

    fun prepare() {
        val uri = content.stream?.urls?.getOrNull(content.urlIndex)
        if (uri.isNullOrEmpty()) {
            content.playbackError = if (content.stream == null) noStreamsText else mirrorUnavailableText
            ui.controlsVisible = true
            return
        }
        val sameContent = ui.preparedContentKey == contentKey
        val position = playbackStartPosition(
            sameContent = sameContent,
            currentPosition = content.pendingSeekTargetMs ?: player.currentPosition,
            resumePosition = resumePositionMs,
            everReady = content.everReady,
        )
        ui.preparedContentKey = contentKey
        player.setMediaItem(buildPlayerMediaItem(uri, mediaDisplayTitle, bundle))
        applySubtitleSelection(player, content.subtitle)
        player.prepare()
        if (position > 0L) player.seekTo(position)
        if (!sameContent) player.playWhenReady = true
        ui.isPlaying = player.playWhenReady
    }

    // Subtitle changes update track selection only (zero video re-buffering); only stream/mirror/retry prepares.
    LaunchedEffect(player, streamIdentity, content.stream, content.urlIndex, content.retryTrigger) { prepare() }
    LaunchedEffect(player, content.subtitle) { applySubtitleSelection(player, content.subtitle) }
    LaunchedEffect(player, ui.playbackSpeed) { player.playbackParameters = PlaybackParameters(ui.playbackSpeed) }

    LaunchedEffect(player) {
        while (isActive) {
            val active = latestContent
            val playing = player.isPlaying
            val reportedPosition = player.currentPosition.coerceAtLeast(0L)
            val pending = active.pendingSeekTargetMs
            if (pending == null) {
                active.positionMs = reportedPosition
            } else {
                val elapsed = (SystemClock.uptimeMillis() - active.pendingSeekCommittedAtMs).coerceAtLeast(0L)
                if (shouldClearPendingSeek(pending, reportedPosition, active.timelineScrubbing, ui.isBuffering, elapsed)) {
                    active.pendingSeekTargetMs = null
                    active.positionMs = reportedPosition
                } else {
                    active.positionMs = pending
                }
            }
            val dur = player.duration
            if (dur > 0) active.durationMs = dur
            active.bufferedMs = player.bufferedPosition.coerceAtLeast(0L)
            ui.isPlaying = playing
            delay(250)
        }
    }
    LaunchedEffect(player) {
        while (isActive) {
            delay(PROGRESS_SAVE_INTERVAL_MS)
            if (player.isPlaying) {
                val duration = player.duration.takeIf { it > 0L } ?: latestContent.durationMs
                latestActions.saveProgress(player.currentPosition, duration)
            }
        }
    }
    LaunchedEffect(ui.controlsVisible, ui.isPlaying, isTv, ui.menuOpen, content.timelineScrubbing) {
        if (!shouldAutoHideControls(ui.controlsVisible, ui.isPlaying, ui.menuOpen, content.timelineScrubbing)) return@LaunchedEffect
        val timeout = if (isTv) TV_CONTROLS_TIMEOUT_MS else PHONE_CONTROLS_TIMEOUT_MS
        lastInteractionMs.longValue = SystemClock.uptimeMillis()
        var idle = SystemClock.uptimeMillis() - lastInteractionMs.longValue
        while (idle < timeout) {
            delay(timeout - idle)
            idle = SystemClock.uptimeMillis() - lastInteractionMs.longValue
        }
        ui.controlsVisible = false
    }
    LaunchedEffect(ui.seekFeedback) {
        if (ui.seekFeedback != null) {
            delay(700)
            ui.seekFeedback = null
        }
    }
    LaunchedEffect(ui.gestureFeedback) {
        if (ui.gestureFeedback != null) {
            delay(800)
            ui.gestureFeedback = null
        }
    }
    LaunchedEffect(ui.statusMessageRes) {
        if (ui.statusMessageRes != null) {
            delay(1_400)
            ui.statusMessageRes = null
        }
    }

    DisposableEffect(lifecycleOwner, player) {
        val observer = LifecycleEventObserver { _, event ->
            val active = latestContent
            if (event == Lifecycle.Event.ON_STOP && !active.completed) {
                val duration = player.duration.takeIf { it > 0L } ?: active.durationMs
                latestActions.saveProgress(player.currentPosition, duration)
                player.pause()
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    val insetsController = remember(activity) {
        activity?.let { WindowCompat.getInsetsController(it.window, it.window.decorView) }
    }
    DisposableEffect(activity, insetsController, lockLandscape) {
        val types = WindowInsetsCompat.Type.systemBars()
        val previousOrientation = if (lockLandscape) activity?.requestedOrientation else null
        if (lockLandscape) activity?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        insetsController?.hide(types)
        insetsController?.setSystemBarsBehavior(WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE)
        onDispose {
            previousOrientation?.let { activity?.requestedOrientation = it }
            insetsController?.show(types)
            // Reset any window brightness override back to system default on exit.
            activity?.window?.let { window ->
                val attrs = window.attributes
                if (attrs.screenBrightness >= 0f) {
                    attrs.screenBrightness = -1f
                    window.attributes = attrs
                }
            }
        }
    }

    val effectiveVideoFit = ui.videoFitOverride ?: settings.videoFit
    val upNextTitle = remember(seasons, bundle.season, bundle.episode) {
        nextEpisodeLabel(seasons, bundle.season, bundle.episode)
    }

    val pip = remember(activity, isTv, settings.pictureInPicture) {
        activity?.takeIf { !isTv && settings.pictureInPicture }?.let(::pictureInPicture)
    }
    var inPip by remember(pip) { mutableStateOf(pip?.active == true) }
    val showUpNext = !inPip && !ui.controlsLocked && content.playbackError == null &&
        upNextTitle != null &&
        shouldShowUpNext(
            positionMs = content.positionMs,
            durationMs = content.durationMs,
            completed = content.completed,
            hasNextEpisode = hasNextEpisode,
            dismissed = content.upNextDismissed,
        )

    LaunchedEffect(ui.controlsVisible, showUpNext, isTv) {
        if (!isTv || ui.controlsVisible) return@LaunchedEffect
        val target = if (showUpNext) upNextFocusRequester else playerFocusRequester
        runCatching { target.requestFocus() }
    }

    BackHandler {
        when {
            ui.controlsLocked -> ui.controlsVisible = true
            showUpNext && !content.completed -> content.upNextDismissed = true
            isTv && ui.controlsVisible && ui.isPlaying -> ui.controlsVisible = false
            else -> exitPlayer()
        }
    }

    fun togglePlayback() {
        if (content.completed) {
            player.seekTo(0)
            content.completed = false
            player.play()
        } else if (player.playWhenReady) {
            player.pause()
        } else {
            player.play()
        }
    }

    fun seekTo(targetMs: Long) {
        val duration = currentDurationMs()
        val target = seekTarget(targetMs, duration, 0)
        if (shouldResetCompletedAfterSeek(target, duration)) content.completed = false
        content.pendingSeekTargetMs = target
        content.pendingSeekCommittedAtMs = SystemClock.uptimeMillis()
        player.seekTo(target)
        content.positionMs = target
    }

    fun commitPendingSeek() {
        content.pendingSeekTargetMs?.let { target ->
            val duration = currentDurationMs()
            if (shouldResetCompletedAfterSeek(target, duration)) content.completed = false
            content.pendingSeekCommittedAtMs = SystemClock.uptimeMillis()
            player.seekTo(target)
            content.positionMs = target
        }
    }

    LaunchedEffect(ui.controlsVisible) {
        if (ui.controlsVisible && content.hiddenSeekPendingCommit) {
            content.hiddenSeekPendingCommit = false
            content.hiddenSeekDirection = null
            content.timelineScrubbing = false
            commitPendingSeek()
        }
    }

    fun seekBy(seconds: Int, commit: Boolean = true) {
        val duration = currentDurationMs()
        val startMs = (content.pendingSeekTargetMs ?: player.currentPosition).coerceAtLeast(0L)
        val target = nextSeekTarget(
            logicalTargetMs = content.pendingSeekTargetMs,
            reportedPositionMs = player.currentPosition,
            durationMs = duration,
            seconds = seconds,
        )
        if (shouldResetCompletedAfterSeek(target, duration)) content.completed = false
        content.pendingSeekTargetMs = target
        content.positionMs = target
        if (commit) {
            content.pendingSeekCommittedAtMs = SystemClock.uptimeMillis()
            player.seekTo(target)
        }
        if (seconds != 0 && target != startMs) {
            val previous = ui.seekFeedback?.first
            val total = if (previous != null && (previous > 0) == (seconds > 0)) previous + seconds else seconds
            ui.seekFeedback = total to System.nanoTime()
        }
    }

    val videoBounds = remember { mutableStateOf<Rect?>(null) }
    val autoEnter = wantsPictureInPicture(content.playWhenReady, content.completed, content.playbackError != null)
    val latestAutoEnter by rememberUpdatedState(autoEnter)
    val latestTogglePlayback by rememberUpdatedState({ togglePlayback() })
    val latestExitPlayer by rememberUpdatedState({ exitPlayer() })
    val latestSeekBy by rememberUpdatedState({ seconds: Int -> seekBy(seconds) })
    val playPauseTitle = stringResource(if (ui.isPlaying) R.string.pause else R.string.play)
    val previousTitle = stringResource(R.string.previous_episode)
    val nextTitle = stringResource(R.string.next_episode)

    if (pip != null) {
        LaunchedEffect(pip, autoEnter, content.videoFrame, videoBounds.value, mediaDisplayTitle, ui.isPlaying, hasPreviousEpisode, hasNextEpisode) {
            val controls = buildList {
                if (hasPreviousEpisode) add(PipControl(PIP_PREVIOUS, R.drawable.pip_previous, previousTitle))
                add(PipControl(PIP_PLAY_PAUSE, if (ui.isPlaying) R.drawable.pip_pause else R.drawable.pip_play, playPauseTitle))
                if (hasNextEpisode) add(PipControl(PIP_NEXT, R.drawable.pip_next, nextTitle))
            }
            val frame = content.videoFrame
            pip.update(autoEnter, pipAspectRatio(frame.width, frame.height), videoBounds.value, mediaDisplayTitle, controls)
        }
        DisposableEffect(pip, lifecycleOwner) {
            val host = activity as? ComponentActivity
            val modeListener = Consumer<PictureInPictureModeChangedInfo> { info ->
                inPip = info.isInPictureInPictureMode
                if (!inPip && lifecycleOwner.lifecycle.currentState == Lifecycle.State.CREATED) latestExitPlayer()
            }
            host?.addOnPictureInPictureModeChangedListener(modeListener)
            val main = activity as? MainActivity
            val onLeave = { if (latestAutoEnter) pip.enter() }
            if (Build.VERSION.SDK_INT < 31) main?.onUserLeave = onLeave
            val receiver = object : BroadcastReceiver() {
                override fun onReceive(context: Context, intent: Intent) {
                    when (intent.getIntExtra(PIP_CONTROL_EXTRA, 0)) {
                        PIP_PLAY_PAUSE -> latestTogglePlayback()
                        PIP_PREVIOUS -> latestPreviousEpisode()
                        PIP_NEXT -> latestNextEpisode()
                    }
                }
            }
            ContextCompat.registerReceiver(context, receiver, IntentFilter(PIP_CONTROL_ACTION), ContextCompat.RECEIVER_NOT_EXPORTED)
            onDispose {
                context.unregisterReceiver(receiver)
                host?.removeOnPictureInPictureModeChangedListener(modeListener)
                if (main != null && main.onUserLeave === onLeave) main.onUserLeave = null
                pip.disarm()
            }
        }
    }

    val overlayInsets = Modifier
        .windowInsetsPadding(WindowInsets.displayCutout)
        .then(if (isTv) Modifier.padding(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL) else Modifier)

    val fold = LocalFold.current?.takeIf { it.orientation == FoldingFeature.Orientation.HORIZONTAL }
    val videoHeight = fold?.topHeight()
    val overlay = ui.controlsVisible && !inPip
    val bottomGradient = remember {
        Brush.verticalGradient(listOf(Color.Transparent, Color.Black.copy(alpha = 0.92f)))
    }
    val audioManager = remember(context) { context.getSystemService(Context.AUDIO_SERVICE) as? AudioManager }

    Box(
        Modifier
            .fillMaxSize()
            .background(Color.Black)
            .pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        awaitPointerEvent(PointerEventPass.Initial)
                        lastInteractionMs.longValue = SystemClock.uptimeMillis()
                    }
                }
            }
            .pointerInput(settings.seekSeconds, ui.controlsLocked) {
                detectTapGestures(
                    onTap = { ui.controlsVisible = !ui.controlsVisible },
                    onDoubleTap = { offset ->
                        if (ui.controlsLocked) return@detectTapGestures
                        haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        latestSeekBy(if (offset.x < size.width / 2) -settings.seekSeconds else settings.seekSeconds)
                    },
                )
            }
            .then(
                if (!isTv) {
                    Modifier.pointerInput(ui.controlsLocked, ui.videoScale) {
                        var brightnessMode = false
                        var currentLevel = 0.5f
                        detectVerticalDragGestures(
                            onDragStart = { start ->
                                if (ui.controlsLocked || ui.videoScale > 1f) return@detectVerticalDragGestures
                                brightnessMode = start.x < size.width / 2f
                                currentLevel = if (brightnessMode) {
                                    activity?.window?.attributes?.screenBrightness?.takeIf { it >= 0f } ?: 0.5f
                                } else {
                                    val max = audioManager?.getStreamMaxVolume(AudioManager.STREAM_MUSIC)?.coerceAtLeast(1) ?: 1
                                    val cur = audioManager?.getStreamVolume(AudioManager.STREAM_MUSIC) ?: 0
                                    cur.toFloat() / max
                                }
                            },
                            onVerticalDrag = { _, dragAmount ->
                                if (ui.controlsLocked || ui.videoScale > 1f) return@detectVerticalDragGestures
                                currentLevel = adjustLevel(currentLevel, dragAmount, size.height.toFloat())
                                if (brightnessMode) {
                                    activity?.window?.let { window ->
                                        val attrs = window.attributes
                                        attrs.screenBrightness = currentLevel.coerceAtLeast(0.01f)
                                        window.attributes = attrs
                                    }
                                    ui.gestureFeedback = GestureFeedback.Brightness(currentLevel)
                                } else if (audioManager != null) {
                                    val max = audioManager.getStreamMaxVolume(AudioManager.STREAM_MUSIC).coerceAtLeast(1)
                                    audioManager.setStreamVolume(AudioManager.STREAM_MUSIC, (currentLevel * max).toInt(), 0)
                                    ui.gestureFeedback = GestureFeedback.Volume(currentLevel)
                                }
                            },
                        )
                    }
                } else Modifier,
            )
            .then(
                if (isTv) {
                    Modifier
                        .focusRequester(playerFocusRequester)
                        .onPreviewKeyEvent { event ->
                            if (event.type == KeyEventType.KeyDown) lastInteractionMs.longValue = SystemClock.uptimeMillis()
                            handleMediaKey(
                                event = event,
                                seekSeconds = settings.seekSeconds,
                                hasPrevious = hasPreviousEpisode,
                                hasNext = hasNextEpisode,
                                onTogglePlay = ::togglePlayback,
                                onPlay = { if (content.completed) togglePlayback() else player.play() },
                                onPause = { player.pause() },
                                onSeekBy = { seekBy(it) },
                                onPrevious = ::previousEpisode,
                                onNext = ::nextEpisode,
                                onToggleControls = { ui.controlsVisible = !ui.controlsVisible },
                            )
                        }
                        .onKeyEvent { event ->
                            val direction = when (event.key) {
                                Key.DirectionLeft -> -1
                                Key.DirectionRight -> 1
                                else -> 0
                            }
                            if (direction != 0) {
                                if (event.type == KeyEventType.KeyUp && content.hiddenSeekDirection == event.key) {
                                    content.hiddenSeekDirection = null
                                    if (content.hiddenSeekPendingCommit) {
                                        content.hiddenSeekPendingCommit = false
                                        content.timelineScrubbing = false
                                        commitPendingSeek()
                                    }
                                    true
                                } else if (event.type == KeyEventType.KeyDown && !ui.controlsVisible) {
                                    val isRepeat = event.nativeKeyEvent.repeatCount > 0 && content.hiddenSeekDirection == event.key
                                    content.hiddenSeekDirection = event.key
                                    if (isRepeat) {
                                        content.hiddenSeekPendingCommit = true
                                        content.timelineScrubbing = true
                                        seekBy(direction * settings.seekSeconds, commit = false)
                                    } else {
                                        content.hiddenSeekPendingCommit = false
                                        content.timelineScrubbing = false
                                        seekBy(direction * settings.seekSeconds, commit = true)
                                    }
                                    true
                                } else {
                                    false
                                }
                            } else {
                                if (event.type != KeyEventType.KeyDown || ui.controlsVisible) return@onKeyEvent false
                                if (event.key == Key.DirectionUp || event.key == Key.DirectionCenter || event.key == Key.Enter) {
                                    if (event.key == Key.DirectionUp) {
                                        ui.controlsVisible = tvControlsVisibleAfterKey(ui.controlsVisible, event.key)
                                    } else if (settings.tvCenterPauses) {
                                        val wasPlaying = player.playWhenReady
                                        togglePlayback()
                                        if (settings.tvPauseShowsControls && wasPlaying) ui.controlsVisible = true
                                    } else {
                                        ui.controlsVisible = true
                                    }
                                    true
                                } else {
                                    false
                                }
                            }
                        }
                        .focusable(enabled = !ui.controlsVisible)
                } else {
                    Modifier
                },
            ),
    ) {
        AndroidView(
            factory = { ctx ->
                PlayerView(ctx).apply {
                    this.player = player
                    useController = false
                }
            },
            update = {
                it.player = player
                it.keepScreenOn = content.playWhenReady && !content.completed
                it.resizeMode = when (effectiveVideoFit) {
                    VideoFit.Contain -> AspectRatioFrameLayout.RESIZE_MODE_FIT
                    VideoFit.Cover -> AspectRatioFrameLayout.RESIZE_MODE_ZOOM
                    VideoFit.Fill -> AspectRatioFrameLayout.RESIZE_MODE_FILL
                }
                val controlsShownForSubs = overlay && !ui.controlsLocked
                val subtitleKey = Triple(settings.subtitleSize, isTv, controlsShownForSubs)
                if (it.tag != subtitleKey) {
                    applySubtitleStyle(it.subtitleView, settings.subtitleSize, isTv, controlsShownForSubs)
                    it.tag = subtitleKey
                }
            },
            modifier = Modifier
                .then(
                    if (videoHeight != null) {
                        Modifier.fillMaxWidth().height(videoHeight).align(Alignment.TopCenter)
                    } else {
                        Modifier.fillMaxSize()
                    },
                )
                .onSizeChanged { ui.videoSize = it }
                .onGloballyPositioned { coordinates ->
                    val bounds = coordinates.boundsInWindow()
                    val rect = Rect(bounds.left.toInt(), bounds.top.toInt(), bounds.right.toInt(), bounds.bottom.toInt())
                    if (rect != videoBounds.value) videoBounds.value = rect
                }
                .pointerInput(ui.videoSize, ui.controlsLocked) {
                    detectTransformGestures(panZoomLock = true) { centroid, pan, zoom, _ ->
                        if (ui.controlsLocked) return@detectTransformGestures
                        if (zoom == 1f && ui.videoScale == 1f) return@detectTransformGestures
                        val transformed = updateVideoTransform(ui.videoScale, ui.videoOffset, centroid, pan, zoom, ui.videoSize)
                        ui.videoScale = transformed.first
                        ui.videoOffset = transformed.second
                    }
                }
                .graphicsLayer {
                    scaleX = ui.videoScale
                    scaleY = ui.videoScale
                    translationX = ui.videoOffset.x
                    translationY = ui.videoOffset.y
                },
        )

        AnimatedVisibility(
            visible = overlay,
            modifier = Modifier.align(Alignment.TopCenter),
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            PlayerTopBar(
                displayTitle = headerTitle,
                subtitleLine = headerSubtitle,
                isTv = isTv,
                controlsLocked = ui.controlsLocked,
                onToggleLock = {
                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                    ui.controlsLocked = !ui.controlsLocked
                },
                onExit = ::exitPlayer,
                modifier = overlayInsets,
            )
        }

        val playbackError = content.playbackError
        val visibleSyncError = shownSyncError
        if (playbackError != null) {
            PlaybackErrorCard(
                message = playbackError,
                isTv = isTv,
                onRetry = {
                    content.urlIndex = 0
                    content.brokenFiles = emptySet()
                    content.playbackError = null
                    player.playWhenReady = true
                    content.retryTrigger++
                },
                onExit = ::exitPlayer,
                modifier = Modifier.align(Alignment.Center),
            )
        } else if (visibleSyncError != null) {
            Text(
                text = visibleSyncError,
                color = MaterialTheme.colorScheme.onErrorContainer,
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .then(overlayInsets)
                    .padding(horizontal = 16.dp, vertical = 72.dp)
                    .background(MaterialTheme.colorScheme.errorContainer, RoundedCornerShape(12.dp))
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                style = MaterialTheme.typography.bodyMedium,
            )
        }

        val centerOverlayAlignment = if (videoHeight != null) Alignment.BottomCenter else Alignment.Center
        val centerOverlayPadding = if (videoHeight != null) Modifier.padding(bottom = 148.dp) else Modifier

        AnimatedVisibility(
            visible = ui.isBuffering && content.playbackError == null,
            modifier = Modifier.align(centerOverlayAlignment).then(centerOverlayPadding),
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            CircularProgressIndicator(color = Color.White)
        }

        ui.seekFeedback?.let { (seconds, _) ->
            Text(
                text = formatSeekDelta(
                    seconds = seconds,
                    minuteUnit = stringResource(R.string.unit_minutes),
                    secondUnit = stringResource(R.string.unit_seconds),
                ),
                color = Color.White,
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier
                    .align(centerOverlayAlignment)
                    .then(centerOverlayPadding)
                    .background(Color.Black.copy(alpha = 0.55f), RoundedCornerShape(24.dp))
                    .padding(horizontal = 20.dp, vertical = 10.dp),
            )
        }

        ui.gestureFeedback?.let { feedback ->
            GestureHudPill(
                feedback = feedback,
                modifier = Modifier.align(Alignment.TopCenter).padding(top = 64.dp),
            )
        }

        ui.statusMessageRes?.let { statusRes ->
            Text(
                text = stringResource(statusRes),
                color = Color.White,
                style = MaterialTheme.typography.titleSmall,
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .then(overlayInsets)
                    .padding(top = 64.dp)
                    .background(Color.Black.copy(alpha = 0.68f), RoundedCornerShape(20.dp))
                    .padding(horizontal = 16.dp, vertical = 8.dp),
            )
        }

        AnimatedVisibility(
            visible = showUpNext,
            modifier = Modifier
                .align(Alignment.BottomEnd)
                .then(overlayInsets)
                .padding(end = 16.dp, bottom = if (overlay) 124.dp else 20.dp),
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            val remainingSeconds = if (content.completed) 0
            else ((content.durationMs - content.positionMs).coerceAtLeast(0L) / 1000L).toInt()
            UpNextCard(
                nextTitle = upNextTitle.orEmpty(),
                remainingSeconds = remainingSeconds,
                autoNext = settings.autoNext,
                isTv = isTv,
                takeInitialFocus = !overlay,
                playNowFocusRequester = upNextFocusRequester,
                onPlayNow = ::nextEpisode,
                onDismiss = { content.upNextDismissed = true },
            )
        }

        // Touch devices get Play/Pause + ±seek buttons; TV keeps one Play/Pause control in ControlBar.
        if (!isTv) {
            PlayerTouchCenterControls(
                visible = overlay && !ui.controlsLocked && ui.seekFeedback == null && !ui.isBuffering && content.playbackError == null,
                isPlaying = ui.isPlaying,
                completed = content.completed,
                seekSeconds = settings.seekSeconds,
                onTogglePlay = ::togglePlayback,
                onSeekBackward = { seekBy(-settings.seekSeconds) },
                onSeekForward = { seekBy(settings.seekSeconds) },
                modifier = Modifier.align(centerOverlayAlignment).then(centerOverlayPadding),
            )
        }

        AnimatedVisibility(
            visible = overlay && !ui.controlsLocked,
            modifier = Modifier.align(Alignment.BottomCenter),
            enter = if (LocalReducedMotion.current) fadeIn() else fadeIn() + slideInVertically { it / 3 },
            exit = if (LocalReducedMotion.current) fadeOut() else fadeOut() + slideOutVertically { it / 3 },
        ) {
            Column(
                Modifier
                    .fillMaxWidth()
                    .background(bottomGradient)
                    .then(overlayInsets)
                    .padding(top = 32.dp, bottom = 8.dp),
            ) {
                SeekRow(
                    positionMs = content.positionMs,
                    durationMs = content.durationMs,
                    bufferedMs = content.bufferedMs,
                    storyboard = bundle.storyboard,
                    showBuffer = settings.showBuffer,
                    showEndTime = settings.showEndTime,
                    playbackSpeed = ui.playbackSpeed,
                    isTv = isTv,
                    seekBy = { seconds, commit -> seekBy(seconds, commit) },
                    seekTo = ::seekTo,
                    commitPendingSeek = ::commitPendingSeek,
                    onTogglePlay = ::togglePlayback,
                    onScrubbingChange = { content.timelineScrubbing = it },
                    downFocusRequester = playPauseFocusRequester,
                )
                ControlBar(
                    bundle = bundle,
                    stream = content.stream,
                    subtitle = content.subtitle,
                    audioTracks = content.audioTracks,
                    playbackSpeed = ui.playbackSpeed,
                    videoFit = effectiveVideoFit,
                    isPlaying = ui.isPlaying,
                    completed = content.completed,
                    onTogglePlay = ::togglePlayback,
                    onSelectStream = {
                        content.stream = it
                        content.urlIndex = 0
                        content.brokenFiles = emptySet()
                        content.playbackError = null
                        actions.qualityChanged(it.quality, true)
                    },
                    onSelectSubtitle = { content.subtitle = it; ui.subtitleLanguage = it?.language ?: SUBTITLES_OFF },
                    onSelectAudioTrack = { applyAudioTrackSelection(player, it) },
                    onSelectSpeed = { ui.playbackSpeed = it },
                    zoomed = ui.videoScale > 1f,
                    onCycleVideoFit = {
                        if (ui.videoScale > 1f) {
                            ui.videoScale = 1f
                            ui.videoOffset = Offset.Zero
                            ui.statusMessageRes = R.string.fit_video
                        } else {
                            val nextFit = nextVideoFit(effectiveVideoFit)
                            ui.videoFitOverride = nextFit
                            ui.statusMessageRes = nextFit.label
                        }
                    },
                    isTv = isTv,
                    takeInitialFocus = isTv && content.playbackError == null,
                    previousEpisode = ::previousEpisode,
                    nextEpisode = ::nextEpisode,
                    hasPreviousEpisode = hasPreviousEpisode,
                    hasNextEpisode = hasNextEpisode,
                    seasons = seasons,
                    currentSeason = bundle.season,
                    currentEpisode = bundle.episode,
                    playEpisode = { season, episode ->
                        player.pause()
                        actions.saveProgress(player.currentPosition, currentDurationMs())
                        actions.playEpisode(season, episode, finished())
                    },
                    openRating = { actions.openRating(player.currentPosition, currentDurationMs()) },
                    onMenuOpenChange = { open ->
                        ui.openMenuCount = (ui.openMenuCount + if (open) 1 else -1).coerceAtLeast(0)
                    },
                    onHideControls = { ui.controlsVisible = false },
                    enterPictureInPicture = pip?.let { { it.enter() } },
                    playPauseFocusRequester = playPauseFocusRequester,
                )
            }
        }
    }
}

internal fun handleMediaKey(
    event: androidx.compose.ui.input.key.KeyEvent,
    seekSeconds: Int,
    hasPrevious: Boolean,
    hasNext: Boolean,
    onTogglePlay: () -> Unit,
    onPlay: () -> Unit,
    onPause: () -> Unit,
    onSeekBy: (Int) -> Unit,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
    onToggleControls: () -> Unit,
): Boolean {
    val handled = when (event.key) {
        Key.MediaPlayPause, Key.Spacebar, Key.MediaPlay, Key.MediaPause,
        Key.MediaFastForward, Key.MediaRewind, Key.Menu, Key.Info -> true
        Key.MediaNext -> hasNext
        Key.MediaPrevious -> hasPrevious
        else -> false
    }
    if (!handled) return false
    if (event.type == KeyEventType.KeyUp) return true
    if (event.type != KeyEventType.KeyDown) return false
    when (event.key) {
        Key.MediaPlayPause, Key.Spacebar -> onTogglePlay()
        Key.MediaPlay -> onPlay()
        Key.MediaPause -> onPause()
        Key.MediaFastForward -> onSeekBy(seekSeconds)
        Key.MediaRewind -> onSeekBy(-seekSeconds)
        Key.MediaNext -> onNext()
        Key.MediaPrevious -> onPrevious()
        Key.Menu, Key.Info -> onToggleControls()
        else -> return false
    }
    return true
}
