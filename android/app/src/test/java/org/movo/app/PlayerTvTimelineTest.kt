package org.movo.app

import android.view.KeyEvent as AndroidKeyEvent
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.movo.app.core.Episode
import org.movo.app.core.Season
import org.movo.app.core.StreamBundle
import org.movo.app.core.StreamEntry
import org.movo.app.player.ControlBar
import org.movo.app.player.EpisodeSelector
import org.movo.app.player.SEEK_SETTLE_MAX_MS
import org.movo.app.player.SEEK_SETTLE_TIMEOUT_MS
import org.movo.app.player.SeekRow
import org.movo.app.player.TV_TIMELINE_SEEK_SECONDS
import org.movo.app.player.TimelineHoldState
import org.movo.app.player.formatSeekDelta
import org.movo.app.player.handleMediaKey
import org.movo.app.player.handleTimelineKey
import org.movo.app.player.playerHeaderTitles
import org.movo.app.player.shouldAutoHideControls
import org.movo.app.player.shouldClearPendingSeek
import org.movo.app.player.shouldResetCompletedAfterSeek
import org.movo.app.settings.VideoFit
import org.movo.app.ui.tvTextFieldDpadEscape
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class PlayerTvTimelineTest {
    @get:Rule val compose = createComposeRule()

    @Test
    fun releasingUpOrDownOnTvTimelineDoesNotSnapBackToStaleDragPosition() {
        var positionMs by mutableLongStateOf(60_000L)
        val seekToCalls = mutableListOf<Long>()
        val seekByCalls = mutableListOf<Pair<Int, Boolean>>()
        var toggleCalls = 0
        compose.setContent {
            MaterialTheme {
                Column {
                    Button(onClick = {}, modifier = Modifier.testTag("top-btn")) { Text("Top") }
                    SeekRow(
                        positionMs = positionMs,
                        durationMs = 3_600_000L,
                        bufferedMs = 600_000L,
                        storyboard = emptyList(),
                        showBuffer = true,
                        showEndTime = true,
                        playbackSpeed = 1f,
                        isTv = true,
                        seekBy = { sec, commit -> seekByCalls += sec to commit },
                        seekTo = { seekToCalls += it },
                        commitPendingSeek = {},
                        onTogglePlay = { toggleCalls++ },
                    )
                    Button(onClick = {}, modifier = Modifier.testTag("bottom-btn")) { Text("Bottom") }
                }
            }
        }
        compose.runOnIdle { positionMs = 300_000L }
        compose.waitForIdle()

        compose.onNodeWithTag("bottom-btn").performSemanticsAction(SemanticsActions.RequestFocus)
        compose.waitForIdle()
        compose.onNodeWithTag("bottom-btn").performKeyInput { keyDown(Key.DirectionUp) }
        compose.waitForIdle()
        compose.onNodeWithTag("bottom-btn").performKeyInput { keyUp(Key.DirectionUp) }
        compose.waitForIdle()

        assertTrue("Releasing DirectionUp onto TV timeline must not call seekTo, got $seekToCalls", seekToCalls.isEmpty())

        compose.onNodeWithTag("bottom-btn").performKeyInput { pressKey(Key.DirectionCenter) }
        compose.waitForIdle()
        assertEquals(1, toggleCalls)
    }

    @Test
    fun freshKeyDownAfterDroppedKeyUpDoesNotTriggerMaxHoldJump() {
        val hold = TimelineHoldState()
        val deltas = mutableListOf<Pair<Int, Boolean>>()
        val down1 = KeyEvent(AndroidKeyEvent(1_000L, 1_000L, AndroidKeyEvent.ACTION_DOWN, AndroidKeyEvent.KEYCODE_DPAD_RIGHT, 0))
        val down2AfterDroppedUp = KeyEvent(AndroidKeyEvent(20_000L, 20_000L, AndroidKeyEvent.ACTION_DOWN, AndroidKeyEvent.KEYCODE_DPAD_RIGHT, 0))

        handleTimelineKey(down1, 1, hold, { s, c -> deltas += s to c }, {})
        handleTimelineKey(down2AfterDroppedUp, 1, hold, { s, c -> deltas += s to c }, {})

        assertEquals(
            listOf(TV_TIMELINE_SEEK_SECONDS to false, TV_TIMELINE_SEEK_SECONDS to false),
            deltas,
        )
    }

    @Test
    fun strayKeyUpOnTimelineIsConsumedSoSliderCannotTriggerStaleSeek() {
        val hold = TimelineHoldState()
        val up = KeyEvent(AndroidKeyEvent(1_000L, 1_000L, AndroidKeyEvent.ACTION_UP, AndroidKeyEvent.KEYCODE_DPAD_RIGHT, 0))
        val consumed = handleTimelineKey(up, 1, hold, { _, _ -> }, {})
        assertTrue("Stray DirectionRight KeyUp must be consumed so Material3 Slider ignores it", consumed)
    }

    @Test
    fun pendingSeekNeverClearsWhileScrubbingAndSettlesOnKeyframeSnap() {
        assertFalse(shouldClearPendingSeek(120_000L, 120_000L, scrubbing = true, isBuffering = false, elapsedSinceCommitMs = 10_000L))
        assertTrue(shouldClearPendingSeek(120_000L, 119_500L, scrubbing = false, isBuffering = true, elapsedSinceCommitMs = 100L))
        assertFalse(shouldClearPendingSeek(120_000L, 116_000L, scrubbing = false, isBuffering = false, elapsedSinceCommitMs = 500L))
        assertTrue(shouldClearPendingSeek(120_000L, 116_000L, scrubbing = false, isBuffering = false, elapsedSinceCommitMs = SEEK_SETTLE_TIMEOUT_MS))
        assertFalse(shouldClearPendingSeek(120_000L, 116_000L, scrubbing = false, isBuffering = true, elapsedSinceCommitMs = SEEK_SETTLE_TIMEOUT_MS))
        assertTrue(shouldClearPendingSeek(120_000L, 116_000L, scrubbing = false, isBuffering = true, elapsedSinceCommitMs = SEEK_SETTLE_MAX_MS))
    }

    @Test
    fun headerTitlesAutoHideSeekDeltaAndMediaKeysBehaveConsistently() {
        assertEquals("Show" to "Season 1 • Episode 3", playerHeaderTitles("Show", "Season 1", "Episode 3", isTv = true))
        assertEquals("Show" to "Season 1 • Episode 3", playerHeaderTitles("Show", "Season 1", "Season 1 • Episode 3", isTv = true))
        assertEquals("Show • Episode 3" to null, playerHeaderTitles("Show", "Season 1", "Episode 3", isTv = false))
        assertEquals("Film" to null, playerHeaderTitles("Film", null, null, isTv = true))

        assertEquals("+10s", formatSeekDelta(10))
        assertEquals("+2m", formatSeekDelta(120))
        assertEquals("+2m 30s", formatSeekDelta(150))
        assertEquals("-1m 15s", formatSeekDelta(-75))
        assertEquals("+2хв 30с", formatSeekDelta(150, minuteUnit = "хв", secondUnit = "с"))

        assertFalse(shouldAutoHideControls(visible = true, playing = true, menuOpen = false, scrubbing = true))
        assertTrue(shouldResetCompletedAfterSeek(targetMs = 50_000L, durationMs = 60_000L))
        assertFalse(shouldResetCompletedAfterSeek(targetMs = 59_500L, durationMs = 60_000L))

        var toggled = 0
        var sought = 0
        val playPauseDown = KeyEvent(AndroidKeyEvent(AndroidKeyEvent.ACTION_DOWN, AndroidKeyEvent.KEYCODE_MEDIA_PLAY_PAUSE))
        val playPauseUp = KeyEvent(AndroidKeyEvent(AndroidKeyEvent.ACTION_UP, AndroidKeyEvent.KEYCODE_MEDIA_PLAY_PAUSE))
        val ffDown = KeyEvent(AndroidKeyEvent(AndroidKeyEvent.ACTION_DOWN, AndroidKeyEvent.KEYCODE_MEDIA_FAST_FORWARD))
        assertTrue(handleMediaKey(playPauseDown, 15, false, false, { toggled++ }, {}, {}, { sought += it }, {}, {}, {}))
        assertTrue(handleMediaKey(playPauseUp, 15, false, false, { toggled++ }, {}, {}, { sought += it }, {}, {}, {}))
        assertTrue(handleMediaKey(ffDown, 15, false, false, { toggled++ }, {}, {}, { sought += it }, {}, {}, {}))
        assertEquals(1, toggled)
        assertEquals(15, sought)
    }

    @Test
    fun closingPlayerMenusClearsMenuOpenAndRetainsTvFocusAcrossSpeedPillSwap() {
        var openMenus by mutableIntStateOf(0)
        var speed by mutableFloatStateOf(1f)
        val seasons = listOf(Season(1, "Season 1", listOf(Episode(1, 1, "Episode 1"), Episode(2, 1, "Episode 2"))))
        val bundle = StreamBundle(
            id = 1,
            translatorId = 1,
            streams = listOf(StreamEntry("1080p", false, listOf("http://example.invalid/1080.mp4"))),
            subtitles = emptyList(),
            season = 1,
            episode = 1,
        )
        compose.setContent {
            MaterialTheme {
                Column {
                    EpisodeSelector(
                        seasons = seasons,
                        currentSeason = 1,
                        currentEpisode = 1,
                        playEpisode = { _, _ -> },
                        isTv = true,
                        onMenuOpenChange = { open -> openMenus += if (open) 1 else -1 },
                    )
                    ControlBar(
                        bundle = bundle,
                        stream = bundle.streams.first(),
                        subtitle = null,
                        audioTracks = emptyList(),
                        playbackSpeed = speed,
                        videoFit = VideoFit.Contain,
                        isPlaying = true,
                        completed = false,
                        onTogglePlay = {},
                        onSelectStream = {},
                        onSelectSubtitle = {},
                        onSelectAudioTrack = {},
                        onSelectSpeed = { speed = it },
                        zoomed = false,
                        onCycleVideoFit = {},
                        isTv = true,
                        takeInitialFocus = false,
                        previousEpisode = {},
                        nextEpisode = {},
                        hasPreviousEpisode = false,
                        hasNextEpisode = false,
                        seasons = emptyList(),
                        currentSeason = 1,
                        currentEpisode = 1,
                        playEpisode = { _, _ -> },
                        openRating = {},
                        onMenuOpenChange = { open -> openMenus += if (open) 1 else -1 },
                        onHideControls = {},
                        enterPictureInPicture = null,
                    )
                }
            }
        }
        compose.waitForIdle()
        assertEquals(0, openMenus)

        // Open and close EpisodeSelector: openMenus must return to 0 so controls auto-hide again.
        compose.onNodeWithContentDescription("Episode").performClick()
        compose.waitForIdle()
        assertEquals(1, openMenus)
        compose.onNodeWithText("Season 1 • Episode 2").performClick()
        compose.waitForIdle()
        assertEquals("Closing EpisodeSelector must clear menuOpen", 0, openMenus)

        // Open Speed menu, pick 1.25× (swaps icon button to text pill): menuOpen must clear and pill keeps focus.
        compose.onNodeWithContentDescription("Speed").performClick()
        compose.waitForIdle()
        assertEquals(1, openMenus)
        compose.onNodeWithText("1.25×").performClick()
        compose.waitForIdle()
        assertEquals("Closing Speed menu must clear menuOpen", 0, openMenus)
        compose.onNodeWithContentDescription("Speed: 1.25×").assertIsFocused()
    }

    @Test
    fun tvTextFieldDpadEscapeMovesFocusDownToSubmitButton() {
        compose.setContent {
            MaterialTheme {
                val focusManager = LocalFocusManager.current
                val fieldRequester = remember { FocusRequester() }
                Column {
                    OutlinedTextField(
                        value = "secret",
                        onValueChange = {},
                        singleLine = true,
                        modifier = Modifier
                            .focusRequester(fieldRequester)
                            .tvTextFieldDpadEscape(isTv = true, focusManager = focusManager)
                            .testTag("tv-field"),
                    )
                    Button(onClick = {}, modifier = Modifier.testTag("tv-submit")) { Text("Sign in") }
                }
            }
        }
        compose.onNodeWithTag("tv-field").performSemanticsAction(SemanticsActions.RequestFocus)
        compose.waitForIdle()
        compose.onNodeWithTag("tv-field").performKeyInput { pressKey(Key.DirectionDown) }
        compose.waitForIdle()
        compose.onNodeWithTag("tv-submit").assertIsFocused()
    }
}
