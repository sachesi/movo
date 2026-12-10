package org.movo.app.player

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.VolumeUp
import androidx.compose.material.icons.filled.AspectRatio
import androidx.compose.material.icons.filled.Audiotrack
import androidx.compose.material.icons.filled.Brightness6
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.FitScreen
import androidx.compose.material.icons.filled.Forward10
import androidx.compose.material.icons.filled.HighQuality
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.LockOpen
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PictureInPictureAlt
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Replay
import androidx.compose.material.icons.filled.Replay10
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material.icons.filled.Speed
import androidx.compose.material.icons.filled.StarRate
import androidx.compose.material.icons.filled.Subtitles
import androidx.compose.material.icons.filled.VideoLibrary
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
import coil3.compose.AsyncImage
import coil3.request.ImageRequest
import org.movo.app.R
import org.movo.app.core.Season
import org.movo.app.core.StoryboardCue
import org.movo.app.core.StreamBundle
import org.movo.app.core.StreamEntry
import org.movo.app.core.SubtitleTrack
import org.movo.app.settings.VideoFit
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.MovoTooltip
import org.movo.app.ui.motionSpec
import org.movo.app.ui.tvFocusScale
import org.movo.app.ui.tvInitialFocus
import java.text.DateFormat
import java.util.Date
import kotlin.math.roundToInt

private val SPEEDS = listOf(
    0.25f, 0.5f, 0.75f, 1.0f, 1.1f, 1.25f, 1.5f, 1.75f, 2.0f, 2.25f, 2.5f, 2.75f, 3.0f,
)
private val EPISODE_MENU_MAX_HEIGHT = 320.dp
private val EPISODE_MENU_WIDTH = 320.dp

@Composable
internal fun PlayerTopBar(
    displayTitle: String,
    subtitleLine: String?,
    isTv: Boolean,
    controlsLocked: Boolean,
    onToggleLock: () -> Unit,
    onExit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val gradient = remember {
        Brush.verticalGradient(listOf(Color.Black.copy(alpha = 0.72f), Color.Transparent))
    }
    Row(
        Modifier
            .fillMaxWidth()
            .background(gradient)
            .then(modifier)
            .padding(start = 12.dp, end = 12.dp, top = 8.dp, bottom = 32.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (!controlsLocked) {
            PlayerIconButton(
                onClick = onExit,
                icon = Icons.AutoMirrored.Filled.ArrowBack,
                contentDescription = stringResource(R.string.back),
                isTv = isTv,
            )
            Column(Modifier.weight(1f)) {
                Text(
                    text = displayTitle,
                    color = Color.White,
                    style = if (isTv) MaterialTheme.typography.titleMedium else MaterialTheme.typography.titleLarge,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (subtitleLine != null) {
                    Text(
                        text = subtitleLine,
                        color = Color.White.copy(alpha = 0.72f),
                        style = MaterialTheme.typography.labelMedium,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        } else {
            Spacer(Modifier.weight(1f))
        }
        if (!isTv) {
            PlayerIconButton(
                onClick = onToggleLock,
                icon = if (controlsLocked) Icons.Default.Lock else Icons.Default.LockOpen,
                contentDescription = stringResource(if (controlsLocked) R.string.unlock_controls else R.string.lock_controls),
                isTv = false,
                selected = controlsLocked,
            )
        }
    }
}

@Composable
internal fun PlayerTouchCenterControls(
    visible: Boolean,
    isPlaying: Boolean,
    completed: Boolean,
    seekSeconds: Int,
    onTogglePlay: () -> Unit,
    onSeekBackward: () -> Unit,
    onSeekForward: () -> Unit,
    modifier: Modifier = Modifier,
) {
    AnimatedVisibility(
        visible = visible,
        modifier = modifier,
        enter = if (LocalReducedMotion.current) fadeIn() else fadeIn() + scaleIn(initialScale = 0.9f),
        exit = if (LocalReducedMotion.current) fadeOut() else fadeOut() + scaleOut(targetScale = 0.9f),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(28.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(
                onClick = onSeekBackward,
                modifier = Modifier.size(56.dp),
                colors = IconButtonDefaults.iconButtonColors(
                    containerColor = Color.Black.copy(alpha = 0.48f),
                    contentColor = Color.White,
                ),
            ) {
                Icon(
                    Icons.Default.Replay10,
                    contentDescription = stringResource(R.string.seek_backward, seekSeconds),
                    modifier = Modifier.size(30.dp),
                )
            }
            IconButton(
                onClick = onTogglePlay,
                modifier = Modifier.size(72.dp),
                colors = IconButtonDefaults.iconButtonColors(
                    containerColor = Color.White.copy(alpha = 0.94f),
                    contentColor = Color.Black,
                ),
            ) {
                Icon(
                    imageVector = when {
                        completed -> Icons.Default.Replay
                        isPlaying -> Icons.Default.Pause
                        else -> Icons.Default.PlayArrow
                    },
                    contentDescription = stringResource(
                        when {
                            completed -> R.string.replay
                            isPlaying -> R.string.pause
                            else -> R.string.play
                        },
                    ),
                    modifier = Modifier.size(38.dp),
                )
            }
            IconButton(
                onClick = onSeekForward,
                modifier = Modifier.size(56.dp),
                colors = IconButtonDefaults.iconButtonColors(
                    containerColor = Color.Black.copy(alpha = 0.48f),
                    contentColor = Color.White,
                ),
            ) {
                Icon(
                    Icons.Default.Forward10,
                    contentDescription = stringResource(R.string.seek_forward, seekSeconds),
                    modifier = Modifier.size(30.dp),
                )
            }
        }
    }
}

@Composable
internal fun PlaybackErrorCard(
    message: String,
    isTv: Boolean,
    onRetry: () -> Unit,
    onExit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.widthIn(max = 420.dp).padding(horizontal = 24.dp),
        color = MaterialTheme.colorScheme.errorContainer,
        contentColor = MaterialTheme.colorScheme.onErrorContainer,
        shape = RoundedCornerShape(16.dp),
        tonalElevation = 6.dp,
    ) {
        Column(
            Modifier.padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(message, style = MaterialTheme.typography.bodyLarge)
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Button(
                    onClick = onRetry,
                    modifier = Modifier.tvInitialFocus(isTv),
                ) {
                    Icon(Icons.Default.Refresh, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(stringResource(R.string.retry))
                }
                TextButton(onClick = onExit) {
                    Text(stringResource(R.string.back))
                }
            }
        }
    }
}

@Composable
internal fun GestureHudPill(feedback: GestureFeedback, modifier: Modifier = Modifier) {
    val (icon, label, fraction) = when (feedback) {
        is GestureFeedback.Brightness -> Triple(Icons.Default.Brightness6, stringResource(R.string.brightness), feedback.fraction)
        is GestureFeedback.Volume -> Triple(Icons.AutoMirrored.Filled.VolumeUp, stringResource(R.string.volume), feedback.fraction)
    }
    Surface(
        modifier = modifier,
        color = Color.Black.copy(alpha = 0.68f),
        contentColor = Color.White,
        shape = RoundedCornerShape(20.dp),
    ) {
        Row(
            Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Icon(icon, contentDescription = label, modifier = Modifier.size(20.dp))
            LinearProgressIndicator(
                progress = { fraction.coerceIn(0f, 1f) },
                modifier = Modifier.width(96.dp).height(4.dp).clip(RoundedCornerShape(2.dp)),
                color = Color.White,
                trackColor = Color.White.copy(alpha = 0.28f),
            )
            Text("${(fraction * 100).roundToInt()}%", style = MaterialTheme.typography.labelMedium)
        }
    }
}

@Composable
internal fun UpNextCard(
    nextTitle: String,
    remainingSeconds: Int,
    autoNext: Boolean,
    isTv: Boolean,
    takeInitialFocus: Boolean,
    onPlayNow: () -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.widthIn(min = 240.dp, max = 340.dp),
        color = Color(0xEB151922),
        contentColor = Color.White,
        shape = RoundedCornerShape(16.dp),
        tonalElevation = 6.dp,
    ) {
        Column(
            Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val header = if (autoNext && remainingSeconds > 0) {
                "${stringResource(R.string.up_next)} · ${remainingSeconds}s"
            } else {
                stringResource(R.string.up_next)
            }
            Text(
                header,
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.primary,
            )
            Text(
                nextTitle,
                style = MaterialTheme.typography.titleSmall,
                color = Color.White,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(
                    onClick = onPlayNow,
                    modifier = Modifier.tvInitialFocus(isTv && takeInitialFocus),
                ) {
                    Icon(Icons.Default.PlayArrow, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(4.dp))
                    Text(stringResource(R.string.play_now))
                }
                TextButton(
                    onClick = onDismiss,
                    colors = ButtonDefaults.textButtonColors(contentColor = Color.White.copy(alpha = 0.85f)),
                ) {
                    Text(stringResource(R.string.cancel))
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SeekRow(
    positionMs: Long,
    durationMs: Long,
    bufferedMs: Long,
    storyboard: List<StoryboardCue>,
    showBuffer: Boolean,
    showEndTime: Boolean,
    playbackSpeed: Float,
    isTv: Boolean,
    seekBy: (Int, Boolean) -> Unit,
    seekTo: (Long) -> Unit,
    commitPendingSeek: () -> Unit,
) {
    val context = LocalContext.current
    val focusManager = LocalFocusManager.current
    val endTimeFormat = remember { DateFormat.getTimeInstance(DateFormat.SHORT) }
    val spriteSizes = remember(storyboard) { storyboardSpriteSizes(storyboard) }
    val duration = durationMs.coerceAtLeast(1L)
    var dragging by remember { mutableStateOf(false) }
    var dragPosition by remember { mutableFloatStateOf(positionMs.toFloat()) }
    val hold = remember { TimelineHoldState() }
    var focused by remember { mutableStateOf(false) }
    val accent = if (focused && isTv) MaterialTheme.colorScheme.primary else Color.White
    val activePosition = if (dragging) dragPosition else positionMs.coerceIn(0L, duration).toFloat()

    Column {
        val previewMs = activePosition.toLong()
        val previewing = dragging || hold.direction != null
        val cue = if (previewing) storyboard.firstOrNull { previewMs in it.startMs until it.endMs } else null
        val spriteSize = cue?.let { spriteSizes[it.imageUrl] }
        if (cue != null && spriteSize != null && cue.width > 0 && cue.height > 0) {
            val scale = 192f / cue.width
            val previewHeight = (cue.height * scale).dp
            val spriteRequest = remember(cue.imageUrl, spriteSize) {
                ImageRequest.Builder(context)
                    .data(cue.imageUrl)
                    // Decode at the sprite's native pixel dimensions instead of scaling up by dp density.
                    .size(spriteSize.first, spriteSize.second)
                    .build()
            }
            Box(
                Modifier
                    .align(Alignment.CenterHorizontally)
                    .padding(bottom = 6.dp)
                    .size(192.dp, previewHeight)
                    .clip(RoundedCornerShape(10.dp))
                    .background(Color.Black.copy(alpha = 0.5f)),
                contentAlignment = Alignment.TopStart,
            ) {
                AsyncImage(
                    model = spriteRequest,
                    contentDescription = stringResource(R.string.seek_preview),
                    contentScale = ContentScale.FillBounds,
                    // requiredSize bypasses the clipped 192dp parent box constraints so offset lands on the cue.
                    modifier = Modifier
                        .requiredSize((spriteSize.first * scale).dp, (spriteSize.second * scale).dp)
                        .offset((-cue.x * scale).dp, (-cue.y * scale).dp),
                )
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                formatTime(activePosition.toLong()),
                color = Color.White.copy(alpha = 0.92f),
                style = MaterialTheme.typography.labelMedium,
                modifier = Modifier.widthIn(min = 44.dp),
            )
            val sliderColors = SliderDefaults.colors(
                thumbColor = accent,
                activeTrackColor = accent,
                inactiveTrackColor = Color.White.copy(alpha = 0.28f),
                disabledThumbColor = Color.White.copy(alpha = 0.5f),
                disabledActiveTrackColor = Color.White.copy(alpha = 0.25f),
                disabledInactiveTrackColor = Color.White.copy(alpha = 0.15f),
            )
            Slider(
                value = activePosition.coerceIn(0f, duration.toFloat()),
                onValueChange = { dragging = true; dragPosition = it },
                onValueChangeFinished = {
                    seekTo(dragPosition.toLong())
                    dragging = false
                },
                valueRange = 0f..duration.toFloat(),
                enabled = durationMs > 0,
                colors = sliderColors,
                thumb = {
                    Box(
                        Modifier
                            .size(if (focused && isTv) 18.dp else 14.dp)
                            .background(accent, CircleShape),
                    )
                },
                track = { sliderState ->
                    SliderDefaults.Track(
                        sliderState = sliderState,
                        colors = sliderColors,
                        drawStopIndicator = null,
                        thumbTrackGapSize = 0.dp,
                        modifier = Modifier.height(4.dp),
                    )
                },
                modifier = Modifier
                    .weight(1f)
                    .onFocusChanged { focused = it.isFocused }
                    .onPreviewKeyEvent { event ->
                        if (!isTv) return@onPreviewKeyEvent false
                        when (event.key) {
                            Key.DirectionUp -> {
                                if (event.type == KeyEventType.KeyDown) {
                                    focusManager.moveFocus(FocusDirection.Up)
                                    true
                                } else false
                            }
                            Key.DirectionDown -> {
                                if (event.type == KeyEventType.KeyDown) {
                                    focusManager.moveFocus(FocusDirection.Down)
                                    true
                                } else false
                            }
                            Key.DirectionLeft -> handleTimelineKey(event, -1, hold, seekBy, commitPendingSeek)
                            Key.DirectionRight -> handleTimelineKey(event, 1, hold, seekBy, commitPendingSeek)
                            else -> false
                        }
                    },
            )
            Text(
                formatTime(durationMs),
                color = Color.White.copy(alpha = 0.92f),
                style = MaterialTheme.typography.labelMedium,
                modifier = Modifier.widthIn(min = 44.dp),
            )
            if (showBuffer) {
                Text(
                    "+${formatTime((bufferedMs - positionMs).coerceAtLeast(0L))}",
                    color = Color.White.copy(alpha = 0.6f),
                    style = MaterialTheme.typography.labelSmall,
                )
            }
            if (showEndTime && durationMs > positionMs) {
                val endText = remember(positionMs / 15_000L, durationMs, playbackSpeed) {
                    endTimeFormat.format(
                        Date(System.currentTimeMillis() + remainingPlaybackTimeMs(durationMs, positionMs, playbackSpeed)),
                    )
                }
                Text(
                    endText,
                    color = Color.White.copy(alpha = 0.6f),
                    style = MaterialTheme.typography.labelSmall,
                )
            }
        }
    }
}

@Composable
internal fun PlayerIconButton(
    onClick: () -> Unit,
    icon: ImageVector,
    contentDescription: String,
    isTv: Boolean,
    modifier: Modifier = Modifier,
    selected: Boolean = false,
) {
    var focused by remember { mutableStateOf(false) }
    val scale by animateFloatAsState(
        targetValue = if (focused && isTv) 1.1f else 1f,
        animationSpec = motionSpec(spring()),
        label = "player control focus",
    )
    val containerColor = when {
        focused && isTv -> MaterialTheme.colorScheme.primary
        selected -> Color.White.copy(alpha = 0.2f)
        else -> Color.Transparent
    }
    val button: @Composable () -> Unit = {
        IconButton(
            onClick = onClick,
            modifier = modifier
                .size(if (isTv) 56.dp else 48.dp)
                .onFocusChanged { focused = it.isFocused }
                .graphicsLayer {
                    scaleX = scale
                    scaleY = scale
                },
            colors = IconButtonDefaults.iconButtonColors(
                containerColor = containerColor,
                contentColor = if (focused && isTv) MaterialTheme.colorScheme.onPrimary else Color.White,
            ),
        ) {
            Icon(icon, contentDescription, Modifier.size(if (isTv) 32.dp else 24.dp))
        }
    }
    if (isTv) button() else MovoTooltip(contentDescription, content = button)
}

@Composable
internal fun ControlBar(
    bundle: StreamBundle,
    stream: StreamEntry?,
    subtitle: SubtitleTrack?,
    audioTracks: List<AudioTrackOption>,
    playbackSpeed: Float,
    videoFit: VideoFit,
    isPlaying: Boolean,
    completed: Boolean,
    onTogglePlay: () -> Unit,
    onSelectStream: (StreamEntry) -> Unit,
    onSelectSubtitle: (SubtitleTrack?) -> Unit,
    onSelectAudioTrack: (AudioTrackOption) -> Unit,
    onSelectSpeed: (Float) -> Unit,
    zoomed: Boolean,
    onCycleVideoFit: () -> Unit,
    isTv: Boolean,
    previousEpisode: () -> Unit,
    nextEpisode: () -> Unit,
    hasPreviousEpisode: Boolean,
    hasNextEpisode: Boolean,
    seasons: List<Season>,
    currentSeason: Long?,
    currentEpisode: Long?,
    playEpisode: (Long, Long) -> Unit,
    openRating: () -> Unit,
    onMenuOpenChange: (Boolean) -> Unit,
    onHideControls: () -> Unit,
    enterPictureInPicture: (() -> Unit)?,
) {
    // Horizontally scrollable on narrow portrait/split-screen/tabletop windows so right-hand
    // quality, subtitle and speed controls never clip off-screen.
    Row(
        Modifier
            .fillMaxWidth()
            .then(if (!isTv) Modifier.horizontalScroll(rememberScrollState()) else Modifier)
            .onPreviewKeyEvent { event ->
                if (isTv && event.type == KeyEventType.KeyDown && event.key == Key.DirectionDown) {
                    onHideControls()
                    true
                } else {
                    false
                }
            }
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(if (isTv) 10.dp else 4.dp),
        ) {
            PlayerIconButton(
                onClick = onTogglePlay,
                icon = when {
                    completed -> Icons.Default.Replay
                    isPlaying -> Icons.Default.Pause
                    else -> Icons.Default.PlayArrow
                },
                contentDescription = stringResource(
                    when {
                        completed -> R.string.replay
                        isPlaying -> R.string.pause
                        else -> R.string.play
                    },
                ),
                isTv = isTv,
                modifier = Modifier.tvInitialFocus(isTv),
            )
            if (hasPreviousEpisode) {
                PlayerIconButton(previousEpisode, Icons.Default.SkipPrevious, stringResource(R.string.previous_episode), isTv)
            }
            if (hasNextEpisode) {
                PlayerIconButton(nextEpisode, Icons.Default.SkipNext, stringResource(R.string.next_episode), isTv)
            }
            if (seasons.isNotEmpty()) {
                EpisodeSelector(seasons, currentSeason, currentEpisode, playEpisode, isTv, onMenuOpenChange)
            }
            PlayerIconButton(openRating, Icons.Default.StarRate, stringResource(R.string.rate_title), isTv)
        }
        Spacer(Modifier.width(12.dp))
        Row(
            horizontalArrangement = Arrangement.spacedBy(if (isTv) 6.dp else 2.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (enterPictureInPicture != null) {
                PlayerIconButton(
                    onClick = enterPictureInPicture,
                    icon = Icons.Default.PictureInPictureAlt,
                    contentDescription = stringResource(R.string.picture_in_picture),
                    isTv = isTv,
                )
            }
            PlayerIconButton(
                onClick = onCycleVideoFit,
                icon = if (zoomed) Icons.Default.FitScreen else Icons.Default.AspectRatio,
                contentDescription = stringResource(if (zoomed) R.string.fit_video else R.string.video_fit),
                isTv = isTv,
                selected = zoomed || videoFit != VideoFit.Contain,
            )
            if (audioTracks.size > 1) {
                PlayerMenu(
                    items = audioTracks,
                    selected = audioTracks.firstOrNull { it.selected },
                    label = { it.label },
                    onSelect = onSelectAudioTrack,
                    isTv = isTv,
                    onMenuOpenChange = onMenuOpenChange,
                    openKey = audioTracks,
                ) { open ->
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Audiotrack,
                        contentDescription = stringResource(R.string.audio_track),
                        isTv = isTv,
                    )
                }
            }
            if (bundle.streams.size > 1) {
                val qualityTag = shortQualityTag(stream?.quality)
                PlayerMenu(
                    items = bundle.streams,
                    selected = stream,
                    label = { it.label() },
                    onSelect = onSelectStream,
                    isTv = isTv,
                    onMenuOpenChange = onMenuOpenChange,
                    openKey = bundle.streams,
                ) { open ->
                    if (qualityTag != null) {
                        PlayerTextPillButton(
                            text = qualityTag,
                            isTv = isTv,
                            onClick = open,
                        )
                    } else {
                        PlayerIconButton(
                            onClick = open,
                            icon = Icons.Default.HighQuality,
                            contentDescription = stringResource(R.string.quality),
                            isTv = isTv,
                        )
                    }
                }
            }
            if (bundle.subtitles.isNotEmpty()) {
                PlayerMenu(
                    items = bundle.subtitles,
                    selected = subtitle,
                    label = { it.title.ifEmpty { it.code } },
                    onSelect = onSelectSubtitle,
                    isTv = isTv,
                    onMenuOpenChange = onMenuOpenChange,
                    reset = stringResource(R.string.subtitles_off) to { onSelectSubtitle(null) },
                ) { open ->
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Subtitles,
                        contentDescription = stringResource(R.string.subtitles),
                        isTv = isTv,
                        selected = subtitle != null,
                    )
                }
            }
            PlayerMenu(
                items = SPEEDS,
                selected = playbackSpeed,
                label = { formatSpeed(it) },
                onSelect = onSelectSpeed,
                isTv = isTv,
                onMenuOpenChange = onMenuOpenChange,
            ) { open ->
                if (playbackSpeed != 1f) {
                    PlayerTextPillButton(formatSpeed(playbackSpeed), isTv, open)
                } else {
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Speed,
                        contentDescription = stringResource(R.string.speed),
                        isTv = isTv,
                    )
                }
            }
        }
    }
}

@Composable
private fun PlayerTextPillButton(text: String, isTv: Boolean, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    val lit = focused && isTv
    TextButton(
        onClick = onClick,
        modifier = Modifier.onFocusChanged { focused = it.isFocused }.tvFocusScale(isTv, 1.06f),
        colors = ButtonDefaults.textButtonColors(
            containerColor = if (lit) MaterialTheme.colorScheme.primary else Color.White.copy(alpha = 0.14f),
            contentColor = if (lit) MaterialTheme.colorScheme.onPrimary else Color.White,
        ),
        contentPadding = PaddingValues(horizontal = 10.dp, vertical = 6.dp),
    ) {
        Text(text, style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
internal fun EpisodeSelector(
    seasons: List<Season>,
    currentSeason: Long?,
    currentEpisode: Long?,
    playEpisode: (Long, Long) -> Unit,
    isTv: Boolean,
    onMenuOpenChange: (Boolean) -> Unit,
) {
    var expanded by remember(seasons, currentSeason, currentEpisode) { mutableStateOf(false) }
    DisposableEffect(expanded) {
        if (expanded) onMenuOpenChange(true)
        onDispose { if (expanded) onMenuOpenChange(false) }
    }
    val episodes = remember(seasons) {
        seasons.flatMap { season -> season.episodes.map { episode -> season to episode } }
    }
    val currentIndex = remember(episodes, currentSeason, currentEpisode) {
        episodes.indexOfFirst { (season, episode) ->
            season.id == currentSeason && episode.id == currentEpisode
        }
    }
    val listState = rememberLazyListState()
    LaunchedEffect(expanded, currentIndex) {
        if (expanded && currentIndex >= 0) {
            listState.scrollToItem(episodeMenuAnchorIndex(currentIndex))
        }
    }
    Box {
        PlayerIconButton({ expanded = true }, Icons.Default.VideoLibrary, stringResource(R.string.episode), isTv)
        if (expanded) {
            Popup(
                popupPositionProvider = AboveOrBelowAnchor,
                onDismissRequest = { expanded = false },
                properties = PopupProperties(focusable = true),
            ) {
                Surface(shape = MaterialTheme.shapes.extraSmall, tonalElevation = 3.dp, shadowElevation = 3.dp) {
                    LazyColumn(
                        state = listState,
                        modifier = Modifier.width(EPISODE_MENU_WIDTH).heightIn(max = EPISODE_MENU_MAX_HEIGHT),
                        contentPadding = PaddingValues(vertical = 8.dp),
                    ) {
                        items(episodes, key = { (season, episode) -> "${season.id}:${episode.id}" }) { (season, episode) ->
                            PlayerMenuItem(
                                text = "${season.title} • ${episode.title}",
                                selected = season.id == currentSeason && episode.id == currentEpisode,
                                isTv = isTv,
                            ) { expanded = false; playEpisode(season.id, episode.id) }
                        }
                    }
                }
            }
        }
    }
}

private object AboveOrBelowAnchor : PopupPositionProvider {
    override fun calculatePosition(
        anchorBounds: IntRect,
        windowSize: IntSize,
        layoutDirection: LayoutDirection,
        popupContentSize: IntSize,
    ): IntOffset {
        val x = anchorBounds.left.coerceIn(0, (windowSize.width - popupContentSize.width).coerceAtLeast(0))
        val below = anchorBounds.bottom
        val y = if (below + popupContentSize.height <= windowSize.height) below else anchorBounds.top - popupContentSize.height
        return IntOffset(x, y.coerceAtLeast(0))
    }
}

@Composable
private fun <T> PlayerMenu(
    items: List<T>,
    selected: T?,
    label: @Composable (T) -> String,
    onSelect: (T) -> Unit,
    isTv: Boolean,
    onMenuOpenChange: (Boolean) -> Unit,
    openKey: Any? = Unit,
    reset: Pair<String, () -> Unit>? = null,
    trigger: @Composable (open: () -> Unit) -> Unit,
) {
    var expanded by remember(openKey) { mutableStateOf(false) }
    DisposableEffect(expanded) {
        if (expanded) onMenuOpenChange(true)
        onDispose { if (expanded) onMenuOpenChange(false) }
    }
    Box {
        trigger { expanded = true }
        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
        ) {
            if (reset != null) {
                val (resetLabel, onReset) = reset
                PlayerMenuItem(resetLabel, selected == null, isTv) { expanded = false; onReset() }
            }
            items.forEach { item ->
                PlayerMenuItem(label(item), item == selected, isTv) { expanded = false; onSelect(item) }
            }
        }
    }
}

@Composable
private fun PlayerMenuItem(text: String, selected: Boolean, isTv: Boolean, onClick: () -> Unit) {
    var focused by remember { mutableStateOf(false) }
    val lit = focused && isTv
    val colors = MaterialTheme.colorScheme
    DropdownMenuItem(
        onClick = onClick,
        text = { Text(text, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        modifier = Modifier
            .onFocusChanged { focused = it.isFocused }
            .background(if (lit) colors.primary else Color.Transparent),
        trailingIcon = if (selected) {
            { Icon(Icons.Default.Check, contentDescription = null) }
        } else null,
        colors = MenuDefaults.itemColors(
            textColor = if (lit) colors.onPrimary else colors.onSurface,
            trailingIconColor = if (lit) colors.onPrimary else colors.onSurfaceVariant,
        ),
    )
}

internal fun formatSpeed(speed: Float) = if (speed == 1f) "1×" else "${speed}×"

@Composable
internal fun StreamEntry.label(): String =
    if (premium) "$quality · ${stringResource(R.string.tag_premium)}" else quality

internal fun handleTimelineKey(
    event: KeyEvent,
    direction: Int,
    hold: TimelineHoldState,
    seekBy: (Int, Boolean) -> Unit,
    commitPendingSeek: () -> Unit,
): Boolean {
    val key = event.key
    val native = event.nativeKeyEvent
    return when (event.type) {
        KeyEventType.KeyDown -> {
            if (hold.direction != key) {
                hold.direction = key
                hold.startedAtMs = native.eventTime
                hold.appliedSeconds = TV_TIMELINE_SEEK_SECONDS
                seekBy(direction * TV_TIMELINE_SEEK_SECONDS, false)
            } else {
                val total = timelineSeekSeconds(native.eventTime - hold.startedAtMs)
                val delta = total - hold.appliedSeconds
                if (delta != 0) {
                    seekBy(direction * delta, false)
                    hold.appliedSeconds = total
                }
            }
            true
        }
        KeyEventType.KeyUp -> {
            if (hold.direction == key) {
                commitPendingSeek()
                hold.direction = null
                hold.startedAtMs = 0L
                hold.appliedSeconds = 0
                true
            } else {
                false
            }
        }
        else -> false
    }
}

internal fun formatTime(ms: Long): String {
    val total = (if (ms < 0) 0 else ms) / 1000
    val h = total / 3600
    val m = (total % 3600) / 60
    val s = total % 60
    return if (h > 0) "$h:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}"
    else "$m:${s.toString().padStart(2, '0')}"
}
