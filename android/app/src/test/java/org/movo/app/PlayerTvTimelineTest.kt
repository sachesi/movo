package org.movo.app

import android.view.KeyEvent as AndroidKeyEvent
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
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
}
