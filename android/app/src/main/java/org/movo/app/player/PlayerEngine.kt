package org.movo.app.player

import android.content.Context
import android.graphics.Color as AndroidColor
import android.graphics.Typeface
import androidx.core.net.toUri
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingPlayer
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.TrackSelectionOverride
import androidx.media3.common.Tracks
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.session.MediaSession
import androidx.media3.ui.CaptionStyleCompat
import androidx.media3.ui.SubtitleView
import org.movo.app.core.StreamBundle
import org.movo.app.core.SubtitleTrack
import org.movo.app.settings.SubtitleSize
import java.util.Locale
import java.util.concurrent.atomic.AtomicLong

internal data class AudioTrackOption(
    val id: String,
    val label: String,
    val groupIndex: Int,
    val trackIndex: Int,
    val selected: Boolean,
)

private val sessionCounter = AtomicLong()
private const val HTTP_CONNECT_TIMEOUT_MS = 15_000
private const val HTTP_READ_TIMEOUT_MS = 20_000

/**
 * Mutable HTTP header holder read on every Media3 data-source creation so a single [ExoPlayer]
 * instance can play across episodes without tearing down codecs or the [MediaSession].
 */
internal class StreamHeadersHolder(
    @Volatile var userAgent: String = "",
    @Volatile var referer: String = "",
) {
    fun dataSourceFactory(): DataSource.Factory = DataSource.Factory {
        DefaultHttpDataSource.Factory()
            .setUserAgent(userAgent.ifBlank { null })
            .setDefaultRequestProperties(if (referer.isNotBlank()) mapOf("Referer" to referer) else emptyMap())
            .setAllowCrossProtocolRedirects(true)
            .setConnectTimeoutMs(HTTP_CONNECT_TIMEOUT_MS)
            .setReadTimeoutMs(HTTP_READ_TIMEOUT_MS)
            .createDataSource()
    }
}

internal fun createExoPlayer(
    context: Context,
    headers: StreamHeadersHolder,
    bufferSeconds: Int,
    isTv: Boolean,
): ExoPlayer {
    val renderers = DefaultRenderersFactory(context).setEnableDecoderFallback(true)
    val audio = AudioAttributes.Builder()
        .setUsage(C.USAGE_MEDIA)
        .setContentType(C.AUDIO_CONTENT_TYPE_MOVIE)
        .build()
    val builder = ExoPlayer.Builder(context, renderers)
        .setMediaSourceFactory(DefaultMediaSourceFactory(headers.dataSourceFactory()))
        .setAudioAttributes(audio, true)
        .setHandleAudioBecomingNoisy(true)
    if (bufferSeconds > 0) {
        val (minMs, maxMs, targetBytes) = loadControlConfig(bufferSeconds, isTv)
        builder.setLoadControl(
            DefaultLoadControl.Builder()
                .setBufferDurationsMs(minMs, maxMs, 2_500, 5_000)
                .setTargetBufferBytes(targetBytes)
                .build(),
        )
    }
    return builder.build()
}

/**
 * Wraps [player] so Bluetooth headsets, lock-screen media controls and TV media keys can skip
 * between episodes even though each episode is prepared as a single [MediaItem].
 */
internal fun createMediaSession(
    context: Context,
    player: ExoPlayer,
    hasPrevious: () -> Boolean,
    hasNext: () -> Boolean,
    onPrevious: () -> Unit,
    onNext: () -> Unit,
): MediaSession {
    val forwarding = object : ForwardingPlayer(player) {
        override fun getAvailableCommands(): Player.Commands {
            val base = super.getAvailableCommands().buildUpon()
            if (hasPrevious()) base.add(COMMAND_SEEK_TO_PREVIOUS).add(COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM)
            if (hasNext()) base.add(COMMAND_SEEK_TO_NEXT).add(COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)
            return base.build()
        }

        override fun isCommandAvailable(command: Int): Boolean = when (command) {
            COMMAND_SEEK_TO_PREVIOUS, COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM -> hasPrevious()
            COMMAND_SEEK_TO_NEXT, COMMAND_SEEK_TO_NEXT_MEDIA_ITEM -> hasNext()
            else -> super.isCommandAvailable(command)
        }

        override fun seekToPrevious() {
            if (hasPrevious()) onPrevious() else super.seekToPrevious()
        }

        override fun seekToPreviousMediaItem() {
            if (hasPrevious()) onPrevious() else super.seekToPreviousMediaItem()
        }

        override fun seekToNext() {
            if (hasNext()) onNext() else super.seekToNext()
        }

        override fun seekToNextMediaItem() {
            if (hasNext()) onNext() else super.seekToNextMediaItem()
        }
    }
    return MediaSession.Builder(context, forwarding)
        .setId("movo-${sessionCounter.getAndIncrement()}")
        .build()
}

internal fun subtitleTrackId(track: SubtitleTrack): String =
    track.url.ifBlank { "${track.code}:${track.title}" }

/**
 * Builds one [MediaItem] carrying every subtitle track from [bundle], so switching subtitles
 * updates [Player.setTrackSelectionParameters] without re-preparing or re-buffering video.
 */
internal fun buildPlayerMediaItem(
    uri: String,
    displayTitle: String,
    bundle: StreamBundle,
): MediaItem {
    val subs = bundle.subtitles.map { track ->
        MediaItem.SubtitleConfiguration.Builder(track.url.toUri())
            .setId(subtitleTrackId(track))
            .setMimeType(subtitleMimeType(track.url))
            .setLanguage(track.languageCode ?: track.code)
            .setLabel(track.title.ifEmpty { track.code })
            .setSelectionFlags(if (track.default) C.SELECTION_FLAG_DEFAULT else 0)
            .build()
    }
    val metadata = MediaMetadata.Builder()
        .setTitle(displayTitle)
        .setMediaType(MediaMetadata.MEDIA_TYPE_MOVIE)
        .build()
    return MediaItem.Builder()
        .setUri(uri)
        .setSubtitleConfigurations(subs)
        .setMediaMetadata(metadata)
        .build()
}

internal fun findSubtitleOverride(tracks: Tracks, subtitle: SubtitleTrack): TrackSelectionOverride? {
    val targetId = subtitleTrackId(subtitle)
    val targetLabel = subtitle.title.ifEmpty { subtitle.code }
    val targetLang = subtitle.languageCode ?: subtitle.code
    var labelFallback: TrackSelectionOverride? = null
    for (group in tracks.groups) {
        if (group.type != C.TRACK_TYPE_TEXT) continue
        for (trackIndex in 0 until group.length) {
            if (!group.isTrackSupported(trackIndex)) continue
            val format = group.getTrackFormat(trackIndex)
            if (format.id == targetId) {
                return TrackSelectionOverride(group.mediaTrackGroup, trackIndex)
            }
            if (labelFallback == null &&
                format.label == targetLabel &&
                (format.language == null || format.language.equals(targetLang, ignoreCase = true))
            ) {
                labelFallback = TrackSelectionOverride(group.mediaTrackGroup, trackIndex)
            }
        }
    }
    return labelFallback
}

/** Switches subtitle track on the running [player] without interrupting video playback. */
internal fun applySubtitleSelection(player: ExoPlayer, subtitle: SubtitleTrack?) {
    val current = player.trackSelectionParameters
    val builder = current.buildUpon().clearOverridesOfType(C.TRACK_TYPE_TEXT)
    if (subtitle == null) {
        builder.setTrackTypeDisabled(C.TRACK_TYPE_TEXT, true)
    } else {
        builder.setTrackTypeDisabled(C.TRACK_TYPE_TEXT, false)
        val lang = subtitle.languageCode ?: subtitle.code
        builder.setPreferredTextLanguage(lang)
        findSubtitleOverride(player.currentTracks, subtitle)?.let { builder.setOverrideForType(it) }
    }
    val next = builder.build()
    if (next != current) {
        player.trackSelectionParameters = next
    }
}

internal fun extractAudioTracks(tracks: Tracks): List<AudioTrackOption> {
    val result = ArrayList<AudioTrackOption>()
    tracks.groups.forEachIndexed { groupIndex, group ->
        if (group.type != C.TRACK_TYPE_AUDIO) return@forEachIndexed
        for (trackIndex in 0 until group.length) {
            if (!group.isTrackSupported(trackIndex)) continue
            val format = group.getTrackFormat(trackIndex)
            val langName = format.language?.takeIf { it.isNotBlank() && it != C.LANGUAGE_UNDETERMINED }
                ?.let { Locale.forLanguageTag(it).displayLanguage.replaceFirstChar(Char::titlecase) }
            val label = listOfNotNull(
                format.label?.takeIf { it.isNotBlank() },
                langName?.takeIf { it != format.label },
            ).joinToString(" · ").ifBlank { "Track ${result.size + 1}" }
            result += AudioTrackOption(
                id = "$groupIndex:$trackIndex",
                label = label,
                groupIndex = groupIndex,
                trackIndex = trackIndex,
                selected = group.isTrackSelected(trackIndex),
            )
        }
    }
    return result
}

internal fun findAudioTrackOverride(tracks: Tracks, option: AudioTrackOption): TrackSelectionOverride? {
    val group = tracks.groups.getOrNull(option.groupIndex) ?: return null
    if (group.type != C.TRACK_TYPE_AUDIO || option.trackIndex !in 0 until group.length) return null
    return TrackSelectionOverride(group.mediaTrackGroup, option.trackIndex)
}

internal fun applyAudioTrackSelection(player: ExoPlayer, option: AudioTrackOption) {
    val override = findAudioTrackOverride(player.currentTracks, option) ?: return
    player.trackSelectionParameters = player.trackSelectionParameters
        .buildUpon()
        .setOverrideForType(override)
        .build()
}

/** High-contrast subtitle styling readable over bright scenes on phones, tablets and TVs. */
internal fun applySubtitleStyle(
    view: SubtitleView?,
    size: SubtitleSize,
    isTv: Boolean,
    controlsVisible: Boolean = false,
) {
    if (view == null) return
    val density = view.resources.displayMetrics.density
    val sidePx = if (isTv) (48f * density).toInt() else (16f * density).toInt()
    val bottomDp = when {
        isTv && controlsVisible -> 152f
        isTv -> 36f
        controlsVisible -> 124f
        else -> 16f
    }
    view.setPadding(sidePx, 0, sidePx, (bottomDp * density).toInt())
    view.setApplyEmbeddedStyles(false)
    view.setApplyEmbeddedFontSizes(false)
    view.setStyle(
        CaptionStyleCompat(
            AndroidColor.WHITE,
            AndroidColor.argb(184, 0, 0, 0),
            AndroidColor.TRANSPARENT,
            CaptionStyleCompat.EDGE_TYPE_DROP_SHADOW,
            AndroidColor.BLACK,
            Typeface.SANS_SERIF,
        ),
    )
    view.setFractionalTextSize(size.fraction)
    view.setBottomPaddingFraction(0.02f)
}
