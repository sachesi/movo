@file:OptIn(androidx.tv.material3.ExperimentalTvMaterial3Api::class)

package org.movo.app.player

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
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
import androidx.compose.foundation.lazy.itemsIndexed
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
import androidx.compose.material.icons.filled.FastForward
import androidx.compose.material.icons.filled.FastRewind
import androidx.compose.material.icons.filled.FitScreen
import androidx.compose.material.icons.filled.Forward10
import androidx.compose.material.icons.filled.Forward30
import androidx.compose.material.icons.filled.Forward5
import androidx.compose.material.icons.filled.HighQuality
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.LockOpen
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PictureInPictureAlt
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Replay
import androidx.compose.material.icons.filled.Replay10
import androidx.compose.material.icons.filled.Replay30
import androidx.compose.material.icons.filled.Replay5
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
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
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
import org.movo.app.ui.TvButton
import org.movo.app.ui.motionSpec
import org.movo.app.ui.tvFocusScale
import org.movo.app.ui.tvInitialFocus
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Text as TvText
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
                    seekBackwardIcon(seekSeconds),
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
                    seekForwardIcon(seekSeconds),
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
                if (isTv) {
                    TvButton(
                        onClick = onRetry,
                        modifier = Modifier.tvInitialFocus(true),
                        colors = TvButtonDefaults.colors(
                            containerColor = TvMaterialTheme.colorScheme.primary,
                            contentColor = TvMaterialTheme.colorScheme.onPrimary,
                        ),
                    ) {
                        TvIcon(Icons.Default.Refresh, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        TvText(stringResource(R.string.retry))
                    }
                    TvButton(
                        onClick = onExit,
                        colors = TvButtonDefaults.colors(
                            containerColor = MaterialTheme.colorScheme.onErrorContainer.copy(alpha = 0.16f),
                            contentColor = MaterialTheme.colorScheme.onErrorContainer,
                        ),
                    ) {
                        TvText(stringResource(R.string.back))
                    }
                } else {
                    Button(onClick = onRetry) {
                        Icon(Icons.Default.Refresh, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(6.dp))
                        Text(stringResource(R.string.retry))
                    }
                    TextButton(
                        onClick = onExit,
                        colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.onErrorContainer),
                    ) {
                        Text(stringResource(R.string.back))
                    }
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
    playNowFocusRequester: FocusRequester,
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
            val secUnit = stringResource(R.string.unit_seconds)
            val header = if (autoNext && remainingSeconds > 0) {
                "${stringResource(R.string.up_next)} · $remainingSeconds$secUnit"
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
                if (isTv) {
                    TvButton(
                        onClick = onPlayNow,
                        modifier = Modifier
                            .focusRequester(playNowFocusRequester)
                            .tvInitialFocus(takeInitialFocus),
                        colors = TvButtonDefaults.colors(
                            containerColor = TvMaterialTheme.colorScheme.primary,
                            contentColor = TvMaterialTheme.colorScheme.onPrimary,
                        ),
                    ) {
                        TvIcon(Icons.Default.PlayArrow, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(4.dp))
                        TvText(stringResource(R.string.play_now))
                    }
                    TvButton(
                        onClick = onDismiss,
                        colors = TvButtonDefaults.colors(
                            containerColor = Color.White.copy(alpha = 0.14f),
                            contentColor = Color.White,
                        ),
                    ) {
                        TvText(stringResource(R.string.cancel))
                    }
                } else {
                    Button(
                        onClick = onPlayNow,
                        modifier = Modifier.focusRequester(playNowFocusRequester),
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
    onTogglePlay: () -> Unit = {},
    onScrubbingChange: (Boolean) -> Unit = {},
    downFocusRequester: FocusRequester? = null,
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
    val activeMs = activePosition.toLong()
    val bufferedFraction = (bufferedMs.coerceIn(0L, duration).toFloat() / duration.toFloat()).coerceIn(0f, 1f)
    val tabularLabel = MaterialTheme.typography.labelMedium.copy(fontFeatureSettings = "tnum")
    val tabularSmall = MaterialTheme.typography.labelSmall.copy(fontFeatureSettings = "tnum")

    DisposableEffect(Unit) {
        onDispose {
            if (hold.direction != null) {
                finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
            } else if (dragging) {
                onScrubbingChange(false)
            }
        }
    }

    Column {
        val previewing = dragging || hold.direction != null
        val cue = if (previewing) storyboard.firstOrNull { activeMs in it.startMs until it.endMs } else null
        val spriteSize = cue?.let { spriteSizes[it.imageUrl] }
        if (cue != null && spriteSize != null && cue.width > 0 && cue.height > 0 && spriteSize.first > 0 && spriteSize.second > 0) {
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
                formatTime(activeMs),
                color = Color.White.copy(alpha = 0.92f),
                style = tabularLabel,
                modifier = Modifier.widthIn(min = 44.dp),
            )
            val sliderColors = SliderDefaults.colors(
                thumbColor = accent,
                activeTrackColor = accent,
                inactiveTrackColor = Color.White.copy(alpha = 0.24f),
                disabledThumbColor = Color.White.copy(alpha = 0.5f),
                disabledActiveTrackColor = Color.White.copy(alpha = 0.25f),
                disabledInactiveTrackColor = Color.White.copy(alpha = 0.15f),
            )
            val trackHeight = if (focused && isTv) 6.dp else 4.dp
            Slider(
                value = activePosition.coerceIn(0f, duration.toFloat()),
                onValueChange = {
                    dragging = true
                    dragPosition = it
                    onScrubbingChange(true)
                },
                onValueChangeFinished = {
                    // Material3 Slider also invokes this on D-pad KeyUp; ignore it unless a pointer
                    // drag actually started so focus movement never jumps back to a stale dragPosition.
                    if (dragging) {
                        dragging = false
                        onScrubbingChange(false)
                        seekTo(dragPosition.toLong())
                    }
                },
                valueRange = 0f..duration.toFloat(),
                enabled = durationMs > 0,
                colors = sliderColors,
                thumb = {
                    Box(
                        Modifier.size(if (focused && isTv) 26.dp else 14.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (focused && isTv) {
                            Box(Modifier.size(26.dp).background(accent.copy(alpha = 0.34f), CircleShape))
                        }
                        Box(
                            Modifier
                                .size(if (focused && isTv) 16.dp else 14.dp)
                                .background(accent, CircleShape),
                        )
                    }
                },
                track = { sliderState ->
                    Box(
                        Modifier.fillMaxWidth().height(trackHeight),
                        contentAlignment = Alignment.CenterStart,
                    ) {
                        if (bufferedFraction > 0f) {
                            Box(
                                Modifier
                                    .fillMaxWidth(bufferedFraction)
                                    .fillMaxHeight()
                                    .clip(CircleShape)
                                    .background(Color.White.copy(alpha = 0.36f)),
                            )
                        }
                        SliderDefaults.Track(
                            sliderState = sliderState,
                            colors = sliderColors,
                            drawStopIndicator = null,
                            thumbTrackGapSize = 0.dp,
                            modifier = Modifier.height(trackHeight),
                        )
                    }
                },
                modifier = Modifier
                    .weight(1f)
                    .then(
                        if (downFocusRequester != null) {
                            Modifier.focusProperties { down = downFocusRequester }
                        } else {
                            Modifier
                        },
                    )
                    .onFocusChanged { state ->
                        val nowFocused = state.hasFocus
                        focused = nowFocused
                        if (!nowFocused && hold.direction != null) {
                            finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
                        }
                    }
                    .onPreviewKeyEvent { event ->
                        if (!isTv) return@onPreviewKeyEvent false
                        handleSliderTvKey(
                            event = event,
                            hold = hold,
                            focusManager = focusManager,
                            seekBy = seekBy,
                            commitPendingSeek = commitPendingSeek,
                            onScrubbingChange = onScrubbingChange,
                            onTogglePlay = onTogglePlay,
                        )
                    },
            )
            Text(
                formatTime(durationMs),
                color = Color.White.copy(alpha = 0.92f),
                style = tabularLabel,
                modifier = Modifier.widthIn(min = 44.dp),
            )
            if (showBuffer && durationMs > 0L) {
                Text(
                    "+${formatTime((bufferedMs - activeMs).coerceAtLeast(0L))}",
                    color = Color.White.copy(alpha = 0.6f),
                    style = tabularSmall,
                )
            }
            if (showEndTime && durationMs > activeMs) {
                val endText = remember(activeMs / 15_000L, durationMs, playbackSpeed) {
                    endTimeFormat.format(
                        Date(System.currentTimeMillis() + remainingPlaybackTimeMs(durationMs, activeMs, playbackSpeed)),
                    )
                }
                Text(
                    endText,
                    color = Color.White.copy(alpha = 0.6f),
                    style = tabularSmall,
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
                .size(if (isTv) 52.dp else 48.dp)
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
            Icon(icon, contentDescription, Modifier.size(if (isTv) 30.dp else 24.dp))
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
    takeInitialFocus: Boolean,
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
    playPauseFocusRequester: FocusRequester? = null,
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
                modifier = Modifier
                    .then(if (playPauseFocusRequester != null) Modifier.focusRequester(playPauseFocusRequester) else Modifier)
                    .tvInitialFocus(takeInitialFocus),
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
            horizontalArrangement = Arrangement.spacedBy(if (isTv) 12.dp else 4.dp),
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
                ) { open, triggerModifier ->
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Audiotrack,
                        contentDescription = stringResource(R.string.audio_track),
                        isTv = isTv,
                        modifier = triggerModifier,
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
                ) { open, triggerModifier ->
                    if (qualityTag != null) {
                        PlayerTextPillButton(
                            text = qualityTag,
                            contentDescription = "${stringResource(R.string.quality)}: $qualityTag",
                            isTv = isTv,
                            modifier = triggerModifier,
                            onClick = open,
                        )
                    } else {
                        PlayerIconButton(
                            onClick = open,
                            icon = Icons.Default.HighQuality,
                            contentDescription = stringResource(R.string.quality),
                            isTv = isTv,
                            modifier = triggerModifier,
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
                ) { open, triggerModifier ->
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Subtitles,
                        contentDescription = stringResource(R.string.subtitles),
                        isTv = isTv,
                        modifier = triggerModifier,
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
            ) { open, triggerModifier ->
                if (playbackSpeed != 1f) {
                    val speedText = formatSpeed(playbackSpeed)
                    PlayerTextPillButton(
                        text = speedText,
                        contentDescription = "${stringResource(R.string.speed)}: $speedText",
                        isTv = isTv,
                        modifier = triggerModifier,
                        onClick = open,
                    )
                } else {
                    PlayerIconButton(
                        onClick = open,
                        icon = Icons.Default.Speed,
                        contentDescription = stringResource(R.string.speed),
                        isTv = isTv,
                        modifier = triggerModifier,
                    )
                }
            }
        }
    }
}

@Composable
private fun PlayerTextPillButton(
    text: String,
    contentDescription: String,
    isTv: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    var focused by remember { mutableStateOf(false) }
    val lit = focused && isTv
    TextButton(
        onClick = onClick,
        shape = RoundedCornerShape(24.dp),
        modifier = modifier
            .heightIn(min = if (isTv) 44.dp else 40.dp)
            .semantics { this.contentDescription = contentDescription }
            .onFocusChanged { focused = it.isFocused }
            .tvFocusScale(isTv, 1.08f),
        colors = ButtonDefaults.textButtonColors(
            containerColor = if (lit) MaterialTheme.colorScheme.primary else Color.White.copy(alpha = 0.14f),
            contentColor = if (lit) MaterialTheme.colorScheme.onPrimary else Color.White,
        ),
        contentPadding = PaddingValues(horizontal = if (isTv) 14.dp else 10.dp, vertical = 6.dp),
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
    val triggerFocusRequester = remember { FocusRequester() }
    var wasOpen by remember { mutableStateOf(false) }
    LaunchedEffect(expanded) {
        if (wasOpen && !expanded && isTv) runCatching { triggerFocusRequester.requestFocus() }
        wasOpen = expanded
    }
    DisposableEffect(expanded) {
        val open = expanded
        if (open) onMenuOpenChange(true)
        onDispose { if (open) onMenuOpenChange(false) }
    }
    val episodes = remember(seasons) {
        seasons
            .distinctBy { it.id }
            .flatMap { season -> season.episodes.distinctBy { it.id }.map { episode -> season to episode } }
    }
    val currentIndex = remember(episodes, currentSeason, currentEpisode) {
        episodes.indexOfFirst { (season, episode) ->
            season.id == currentSeason && episode.id == currentEpisode
        }
    }
    val initialFocusIndex = if (currentIndex >= 0) currentIndex else 0
    val listState = rememberLazyListState()
    LaunchedEffect(expanded, currentIndex) {
        if (expanded && currentIndex >= 0) {
            listState.scrollToItem(episodeMenuAnchorIndex(currentIndex))
        }
    }
    Box {
        PlayerIconButton(
            onClick = { expanded = true },
            icon = Icons.Default.VideoLibrary,
            contentDescription = stringResource(R.string.episode),
            isTv = isTv,
            modifier = Modifier.focusRequester(triggerFocusRequester),
        )
        if (expanded) {
            Popup(
                popupPositionProvider = AboveOrBelowAnchor,
                onDismissRequest = { expanded = false },
                properties = PopupProperties(focusable = true),
            ) {
                Surface(
                    shape = MaterialTheme.shapes.medium,
                    tonalElevation = 3.dp,
                    shadowElevation = 3.dp,
                    modifier = Modifier.focusGroup(),
                ) {
                    LazyColumn(
                        state = listState,
                        modifier = Modifier.width(EPISODE_MENU_WIDTH).heightIn(max = EPISODE_MENU_MAX_HEIGHT),
                        contentPadding = PaddingValues(vertical = 8.dp),
                    ) {
                        itemsIndexed(episodes, key = { _, (season, episode) -> "${season.id}:${episode.id}" }) { index, (season, episode) ->
                            val isCurrent = season.id == currentSeason && episode.id == currentEpisode
                            PlayerMenuItem(
                                text = "${season.title} • ${episode.title}",
                                selected = isCurrent,
                                isTv = isTv,
                                initialFocus = isTv && index == initialFocusIndex,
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
        val gap = 12
        val x = anchorBounds.left.coerceIn(0, (windowSize.width - popupContentSize.width).coerceAtLeast(0))
        val below = anchorBounds.bottom + gap
        val y = if (below + popupContentSize.height <= windowSize.height) below else anchorBounds.top - popupContentSize.height - gap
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
    trigger: @Composable (open: () -> Unit, triggerModifier: Modifier) -> Unit,
) {
    var expanded by remember(openKey) { mutableStateOf(false) }
    val triggerFocusRequester = remember { FocusRequester() }
    var wasOpen by remember { mutableStateOf(false) }
    LaunchedEffect(expanded) {
        if (wasOpen && !expanded && isTv) runCatching { triggerFocusRequester.requestFocus() }
        wasOpen = expanded
    }
    DisposableEffect(expanded) {
        val open = expanded
        if (open) onMenuOpenChange(true)
        onDispose { if (open) onMenuOpenChange(false) }
    }
    val selectedIndex = items.indexOfFirst { it == selected }
    val focusReset = reset != null && selectedIndex < 0
    val focusItemIndex = when {
        selectedIndex >= 0 -> selectedIndex
        reset == null -> 0
        else -> -1
    }
    Box {
        trigger({ expanded = true }, Modifier.focusRequester(triggerFocusRequester))
        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            modifier = Modifier.heightIn(max = EPISODE_MENU_MAX_HEIGHT),
            shape = MaterialTheme.shapes.medium,
        ) {
            if (reset != null) {
                val (resetLabel, onReset) = reset
                PlayerMenuItem(resetLabel, selected == null, isTv, initialFocus = isTv && focusReset) {
                    expanded = false
                    onReset()
                }
            }
            items.forEachIndexed { index, item ->
                PlayerMenuItem(label(item), item == selected, isTv, initialFocus = isTv && index == focusItemIndex) {
                    expanded = false
                    onSelect(item)
                }
            }
        }
    }
}

@Composable
private fun PlayerMenuItem(
    text: String,
    selected: Boolean,
    isTv: Boolean,
    initialFocus: Boolean = false,
    onClick: () -> Unit,
) {
    var focused by remember { mutableStateOf(false) }
    val lit = focused && isTv
    val colors = MaterialTheme.colorScheme
    DropdownMenuItem(
        onClick = onClick,
        text = { Text(text, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        modifier = Modifier
            .tvInitialFocus(initialFocus)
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

private fun seekBackwardIcon(seconds: Int): ImageVector = when (seconds) {
    5 -> Icons.Default.Replay5
    10 -> Icons.Default.Replay10
    30 -> Icons.Default.Replay30
    else -> Icons.Default.FastRewind
}

private fun seekForwardIcon(seconds: Int): ImageVector = when (seconds) {
    5 -> Icons.Default.Forward5
    10 -> Icons.Default.Forward10
    30 -> Icons.Default.Forward30
    else -> Icons.Default.FastForward
}

private fun finishTimelineHold(
    hold: TimelineHoldState,
    commitPendingSeek: () -> Unit,
    onScrubbingChange: (Boolean) -> Unit,
) {
    hold.direction = null
    hold.startedAtMs = 0L
    hold.appliedSeconds = 0
    onScrubbingChange(false)
    commitPendingSeek()
}

private fun handleSliderTvKey(
    event: KeyEvent,
    hold: TimelineHoldState,
    focusManager: FocusManager,
    seekBy: (Int, Boolean) -> Unit,
    commitPendingSeek: () -> Unit,
    onScrubbingChange: (Boolean) -> Unit,
    onTogglePlay: () -> Unit,
): Boolean = when (event.key) {
    Key.DirectionUp -> {
        if (event.type == KeyEventType.KeyDown) {
            if (hold.direction != null) finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
            focusManager.moveFocus(FocusDirection.Up)
        }
        true
    }
    Key.DirectionDown -> {
        if (event.type == KeyEventType.KeyDown) {
            if (hold.direction != null) finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
            focusManager.moveFocus(FocusDirection.Down)
        }
        true
    }
    Key.DirectionLeft -> handleTimelineKey(event, -1, hold, seekBy, commitPendingSeek, onScrubbingChange)
    Key.DirectionRight -> handleTimelineKey(event, 1, hold, seekBy, commitPendingSeek, onScrubbingChange)
    Key.DirectionCenter, Key.Enter -> {
        if (event.type == KeyEventType.KeyDown) {
            if (hold.direction != null) finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
            else onTogglePlay()
        }
        true
    }
    Key.PageUp, Key.PageDown, Key.MoveHome, Key.MoveEnd -> true
    else -> false
}

internal fun handleTimelineKey(
    event: KeyEvent,
    direction: Int,
    hold: TimelineHoldState,
    seekBy: (Int, Boolean) -> Unit,
    commitPendingSeek: () -> Unit,
    onScrubbingChange: (Boolean) -> Unit = {},
): Boolean {
    val key = event.key
    val native = event.nativeKeyEvent
    return when (event.type) {
        KeyEventType.KeyDown -> {
            val freshPress = hold.direction != key || native.repeatCount == 0
            if (freshPress) {
                hold.direction = key
                hold.startedAtMs = native.eventTime
                hold.appliedSeconds = TV_TIMELINE_SEEK_SECONDS
                onScrubbingChange(true)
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
                finishTimelineHold(hold, commitPendingSeek, onScrubbingChange)
            }
            true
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
