package org.movo.app

import android.content.Context
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.activity.ComponentDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.lifecycle.viewModelScope
import androidx.test.core.app.ApplicationProvider
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.movo.app.core.AppState
import org.movo.app.core.CoreTransport
import org.movo.app.core.Episode
import org.movo.app.core.MediaDetails
import org.movo.app.core.MovoViewModel
import org.movo.app.core.NativeBridge
import org.movo.app.core.Season
import org.movo.app.core.StreamBundle
import org.movo.app.core.StreamEntry
import org.movo.app.core.Translator
import org.movo.app.core.UserProfile
import org.movo.app.details.DetailsScreen
import org.movo.app.details.PlaybackTarget
import org.movo.app.details.matchingPreparedStream
import org.movo.app.details.resolvePlaybackEpisode
import org.movo.app.settings.AppSettings
import org.movo.app.settings.settings
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowDialog
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

private class RecordingPlaybackCore(
    private val respond: ((String, JsonObject) -> String?)? = null,
) : CoreTransport {
    val requests = CopyOnWriteArrayList<JsonObject>()

    override fun send(request: String): String {
        val payload = NativeBridge.json.parseToJsonElement(request) as JsonObject
        val type = (payload["type"] as JsonPrimitive).content
        requests += payload
        respond?.invoke(type, payload)?.let { return it }
        return when (type) {
            "episode_stream" -> {
                val postId = (payload["post_id"] as JsonPrimitive).content.toLong()
                val translatorId = (payload["translator_id"] as JsonPrimitive).content.toLong()
                val season = (payload["season"] as JsonPrimitive).content.toLong()
                val episode = (payload["episode"] as JsonPrimitive).content.toLong()
                """{"data":{"id":$postId,"translator_id":$translatorId,"season":$season,"episode":$episode,"streams":[{"quality":"1080p","is_premium":false,"urls":["https://cdn.example/$season/$episode/1080.mp4"]},{"quality":"720p","is_premium":false,"urls":["https://cdn.example/$season/$episode/720.mp4"]}],"subtitles":[]}}"""
            }
            "movie_stream" -> {
                val postId = (payload["post_id"] as JsonPrimitive).content.toLong()
                """{"data":{"id":$postId,"translator_id":1,"streams":[{"quality":"1080p","is_premium":false,"urls":["https://cdn.example/movie/1080.mp4"]},{"quality":"720p","is_premium":false,"urls":["https://cdn.example/movie/720.mp4"]}],"subtitles":[]}}"""
            }
            "episodes" -> {
                """{"data":[{"id":1,"title":"Season 1","episodes":[{"id":1,"season_id":1,"title":"Episode 1"},{"id":2,"season_id":1,"title":"Episode 2"}]}]}"""
            }
            else -> """{"data":null}"""
        }
    }

    fun requestsOfType(type: String): List<JsonObject> =
        requests.filter { (it["type"] as JsonPrimitive).content == type }
}

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], qualifiers = "w800dp-h1280dp")
class DetailsPlaybackSelectionTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private val createdModels = mutableListOf<MovoViewModel>()

    @After
    fun tearDown() {
        createdModels.forEach { it.viewModelScope.cancel() }
        createdModels.clear()
        NativeBridge.dispatcher = Dispatchers.IO
    }

    private val seriesDetails = MediaDetails(
        id = 10,
        title = "Andor",
        url = "/series/andor",
        description = "Rebellion story",
        mediaType = "TVSeries",
        genres = listOf("sci-fi"),
        countries = listOf("US"),
        directors = emptyList(),
        actors = emptyList(),
        translators = listOf(
            Translator(id = 1, name = "Original", premium = false),
            Translator(id = 2, name = "Dub", premium = false),
        ),
        seasons = listOf(
            Season(
                id = 1,
                title = "Season 1",
                episodes = listOf(
                    Episode(id = 1, seasonId = 1, title = "Episode 1"),
                    Episode(id = 2, seasonId = 1, title = "Episode 2"),
                ),
            ),
            Season(
                id = 2,
                title = "Season 2",
                episodes = listOf(
                    Episode(id = 1, seasonId = 2, title = "Episode 1"),
                    Episode(id = 2, seasonId = 2, title = "Episode 2"),
                    Episode(id = 3, seasonId = 2, title = "Episode 3"),
                ),
            ),
        ),
        franchises = emptyList(),
    )

    private val movieDetails = MediaDetails(
        id = 20,
        title = "Dune",
        url = "/films/dune",
        description = "Desert planet",
        mediaType = "Film",
        genres = listOf("sci-fi"),
        countries = listOf("US"),
        directors = emptyList(),
        actors = emptyList(),
        translators = listOf(
            Translator(id = 1, name = "Original", premium = false),
            Translator(id = 2, name = "Dub", premium = false),
        ),
        seasons = emptyList(),
        franchises = emptyList(),
    )

    private fun seedModel(
        core: RecordingPlaybackCore,
        details: MediaDetails,
        resumeSeasonId: Long? = null,
        resumeEpisodeId: Long? = null,
        episodesTranslatorId: Long? = details.translators.firstOrNull()?.id,
        dispatcher: CoroutineDispatcher = Dispatchers.Main.immediate,
    ): MovoViewModel {
        NativeBridge.transport = core
        NativeBridge.dispatcher = dispatcher
        val model = MovoViewModel(ApplicationProvider.getApplicationContext()).also { createdModels += it }
        compose.waitUntil(5_000) {
            Shadows.shadowOf(Looper.getMainLooper()).idle()
            !model.state.value.restoring
        }
        core.requests.clear()
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val stateFlow = field.get(model) as MutableStateFlow<AppState>
        stateFlow.value = AppState(
            restoring = false,
            user = UserProfile(userId = "42", username = "Tester", loggedIn = true, vip = false),
            details = details,
            episodesTranslatorId = episodesTranslatorId,
            resumeSeasonId = resumeSeasonId,
            resumeEpisodeId = resumeEpisodeId,
        )
        return model
    }

    private fun waitFor(condition: () -> Boolean) {
        compose.waitUntil(5_000) {
            Shadows.shadowOf(Looper.getMainLooper()).idle()
            condition()
        }
        compose.waitForIdle()
    }

    private fun render(model: MovoViewModel, settings: AppSettings, isTv: Boolean = false) {
        compose.setContent {
            val state by model.state.collectAsState()
            MaterialTheme {
                TvMaterialTheme {
                    DetailsScreen(
                        state = state,
                        isTv = isTv,
                        wideContent = isTv,
                        settings = settings,
                        model = model,
                    )
                }
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun askQualityDefaultsToOffInSettingsAndDataStore() {
        assertFalse(AppSettings().askQuality)
        val context = ApplicationProvider.getApplicationContext<Context>()
        val loaded = runBlocking { context.settings.first() }
        assertFalse(loaded.askQuality)
    }

    @Test
    fun tappingAnEpisodeWithAskQualityOnPreparesThatEpisodeWithoutRepeatingEpisodes() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Season 2").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Episode 3").performClick()
        waitFor { model.state.value.preparedStream != null }

        val streamRequests = core.requestsOfType("episode_stream")
        assertEquals(1, streamRequests.size)
        assertEquals("2", (streamRequests[0]["season"] as JsonPrimitive).content)
        assertEquals("3", (streamRequests[0]["episode"] as JsonPrimitive).content)

        compose.onNodeWithText("Choose quality").assertIsDisplayed()
        compose.onNodeWithText("Season 2 • Episode 3").assertIsDisplayed()
        compose.onAllNodesWithText("Quality").assertCountEquals(0)
        compose.onAllNodesWithText("Episode 1").assertCountEquals(1)
        compose.onAllNodesWithText("Original").assertCountEquals(1)
        compose.onNodeWithText("720p").performClick()
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }

        assertEquals(1, core.requestsOfType("episode_stream").size)
        assertEquals(2L, model.state.value.stream?.season)
        assertEquals(3L, model.state.value.stream?.episode)
        assertEquals("720p", model.state.value.playbackQuality)
    }

    @Test
    fun pressingPlayOnASeriesWithAskQualityOnPreparesResumeEpisodeWithoutEpisodeList() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails, resumeSeasonId = 1L, resumeEpisodeId = 2L)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Play").performClick()
        waitFor { model.state.value.preparedStream != null }

        compose.onNodeWithText("Season 1 • Episode 2").assertIsDisplayed()
        compose.onAllNodesWithText("Episode 1").assertCountEquals(1)
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }

        assertEquals(1L, model.state.value.stream?.season)
        assertEquals(2L, model.state.value.stream?.episode)
    }

    @Test
    fun tappingAnEpisodeWithAskQualityOffStartsPlaybackDirectly() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = false, saveQuality = false))

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.stream != null }

        compose.onAllNodesWithText("Start watching").assertCountEquals(0)
        assertEquals(1L, model.state.value.stream?.season)
        assertEquals(2L, model.state.value.stream?.episode)
    }

    @Test
    fun pressingPlayOnAMovieWithAskQualityOnOpensQualityOnlySheet() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, movieDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Play").performClick()
        waitFor { model.state.value.preparedStream != null }

        compose.onNodeWithText("Choose quality").assertIsDisplayed()
        compose.onAllNodesWithText("Quality").assertCountEquals(0)
        compose.onAllNodesWithText("Original").assertCountEquals(1)
        compose.onNodeWithText("720p").performClick()
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }

        assertEquals(1, core.requestsOfType("movie_stream").size)
        assertEquals("720p", model.state.value.playbackQuality)
    }

    @Test
    fun tvEpisodeTapWithAskQualityOnConfirmsChosenEpisode() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false), isTv = true)

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.preparedStream != null }

        compose.onNodeWithText("Season 1 • Episode 2").assertIsDisplayed()
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }

        assertEquals(1L, model.state.value.stream?.season)
        assertEquals(2L, model.state.value.stream?.episode)
    }

    @Test
    fun switchingTranslatorInInlineBrowserFetchesEpisodesOnceAsync() {
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episodes") {
                entered.countDown()
                release.await(5, TimeUnit.SECONDS)
            }
            null
        }
        val model = seedModel(core, seriesDetails, dispatcher = Dispatchers.IO)
        render(model, AppSettings(askQuality = false, saveQuality = false))

        compose.onNodeWithText("Dub").performClick()
        waitFor { entered.count == 0L }
        compose.waitForIdle()
        release.countDown()
        waitFor { model.state.value.episodesTranslatorId == 2L }

        assertEquals(1, core.requestsOfType("episodes").size)
    }

    @Test
    fun reselectingTranslatorAfterEpisodesFailureRetriesFetch() {
        var attempts = 0
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episodes" && attempts++ == 0) {
                """{"error":"network down","code":"network"}"""
            } else {
                null
            }
        }
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = false, saveQuality = false))

        compose.onNodeWithText("Dub").performClick()
        waitFor { model.state.value.error != null }
        assertEquals(1L, model.state.value.episodesTranslatorId)

        compose.onNodeWithText("Dub").performClick()
        waitFor { model.state.value.episodesTranslatorId == 2L }
        assertEquals(2, core.requestsOfType("episodes").size)
    }

    @Test
    fun playbackSheetHoldsSpinnerWithoutNoStreamsFlashWhilePreparing() {
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episode_stream") {
                entered.countDown()
                release.await(5, TimeUnit.SECONDS)
            }
            null
        }
        val model = seedModel(core, seriesDetails, dispatcher = Dispatchers.IO)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { entered.count == 0L }

        compose.onAllNodesWithText("No streams available for this item").assertCountEquals(0)
        compose.onNodeWithText("Start watching").assertIsNotEnabled()

        release.countDown()
        waitFor { model.state.value.preparedStream != null }
        compose.onNodeWithText("Start watching").assertIsEnabled()
    }

    @Test
    fun playbackSheetShowsNoStreamsWhenPreparedBundleIsEmpty() {
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episode_stream") {
                """{"data":{"id":10,"translator_id":1,"season":1,"episode":2,"streams":[],"subtitles":[]}}"""
            } else {
                null
            }
        }
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.preparedStream != null }

        compose.onNodeWithText("No streams available for this item").assertIsDisplayed()
        compose.onNodeWithText("Start watching").assertIsNotEnabled()
    }

    @Test
    fun playbackSheetShowsErrorAndDisablesStartWhenPrepareFails() {
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episode_stream") {
                """{"error":"upstream failed","code":"provider"}"""
            } else {
                null
            }
        }
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false))

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.error != null }

        compose.onAllNodesWithText("The site returned an error")[0].assertIsDisplayed()
        compose.onNodeWithText("Start watching").assertIsNotEnabled()
    }

    @Test
    fun confirmingPlaybackWithSaveQualityPersistsChosenResolution() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails)
        val context = ApplicationProvider.getApplicationContext<Context>()
        var savedQuality: String? = null
        val collector = model.viewModelScope.launch {
            context.settings.collect { savedQuality = it.lastQuality }
        }
        compose.setContent {
            val state by model.state.collectAsState()
            MaterialTheme {
                TvMaterialTheme {
                    // Unmount DetailsScreen as soon as stream starts, matching MainActivity's route switch.
                    if (state.stream == null) {
                        DetailsScreen(
                            state = state,
                            isTv = false,
                            wideContent = false,
                            settings = AppSettings(askQuality = true, saveQuality = true),
                            model = model,
                        )
                    }
                }
            }
        }
        compose.waitForIdle()

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.preparedStream != null }
        compose.onNodeWithText("720p").performClick()
        compose.onNodeWithText("Start watching").performClick()
        waitFor { model.state.value.stream != null }
        waitFor { savedQuality == "720p" }
        collector.cancel()

        assertEquals("720p", savedQuality)
    }

    @Test
    fun dismissingPlaybackSheetCancelsPreparationAndReopeningPreparesNewEpisode() {
        val core = RecordingPlaybackCore()
        val model = seedModel(core, seriesDetails)
        render(model, AppSettings(askQuality = true, saveQuality = false), isTv = true)

        compose.onNodeWithText("Episode 1").performClick()
        waitFor { model.state.value.preparedStream?.episode == 1L }
        compose.runOnUiThread {
            (ShadowDialog.getLatestDialog() as ComponentDialog).onBackPressedDispatcher.onBackPressed()
        }
        waitFor { model.state.value.preparedStream == null }
        compose.onAllNodesWithText("Choose quality").assertCountEquals(0)

        compose.onNodeWithText("Episode 2").performClick()
        waitFor { model.state.value.preparedStream?.episode == 2L }
        compose.onNodeWithText("Season 1 • Episode 2").assertIsDisplayed()
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }

        assertEquals(1L, model.state.value.stream?.season)
        assertEquals(2L, model.state.value.stream?.episode)
    }

    @Test
    fun pressingPlayWhileEpisodesLoadWithAskQualityOffStartsDirectlyWithoutOpeningSheet() {
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episodes") {
                entered.countDown()
                release.await(5, TimeUnit.SECONDS)
            }
            null
        }
        val model = seedModel(
            core,
            seriesDetails,
            episodesTranslatorId = 2L,
            dispatcher = Dispatchers.IO,
        )
        render(model, AppSettings(askQuality = false, saveQuality = false))

        assertTrue(entered.await(5, TimeUnit.SECONDS))
        compose.onNodeWithText("Play").performClick()
        compose.waitForIdle()
        compose.onAllNodesWithText("Choose quality").assertCountEquals(0)

        release.countDown()
        waitFor { model.state.value.stream != null }
        compose.onAllNodesWithText("Choose quality").assertCountEquals(0)
        assertEquals(1L, model.state.value.stream?.season)
        assertEquals(1L, model.state.value.stream?.episode)
    }

    @Test
    fun resolvePlaybackEpisodeGuardsLoadingAndMissingTargets() {
        val season1 = seriesDetails.seasons[0]
        val season2 = seriesDetails.seasons[1]
        assertNull(resolvePlaybackEpisode(null, true, false, seriesDetails.seasons, season1, season1.episodes[0]))
        assertNull(resolvePlaybackEpisode(PlaybackTarget.Primary, false, false, seriesDetails.seasons, season1, season1.episodes[0]))
        assertNull(resolvePlaybackEpisode(PlaybackTarget.Primary, true, true, seriesDetails.seasons, season1, season1.episodes[0]))
        assertEquals(
            season1 to season1.episodes[1],
            resolvePlaybackEpisode(PlaybackTarget.Primary, true, false, seriesDetails.seasons, season1, season1.episodes[1]),
        )
        assertEquals(
            season2 to season2.episodes[2],
            resolvePlaybackEpisode(
                PlaybackTarget.EpisodeSelection(2L, 3L),
                true,
                false,
                seriesDetails.seasons,
                season1,
                season1.episodes[0],
            ),
        )
        assertNull(
            resolvePlaybackEpisode(
                PlaybackTarget.EpisodeSelection(2L, 99L),
                true,
                false,
                seriesDetails.seasons,
                season2,
                season2.episodes[0],
            ),
        )
    }

    @Test
    fun matchingPreparedStreamRejectsMismatchedEpisodeOrTranslator() {
        val voice = Translator(id = 1, name = "Original", premium = false)
        val otherVoice = Translator(id = 2, name = "Dub", premium = false)
        val fallbackVoice = Translator(id = 0, name = "Default", premium = false)
        val season2 = seriesDetails.seasons[1]
        val target = season2 to season2.episodes[2]
        val stream = StreamBundle(
            id = 10,
            translatorId = 1,
            season = 2,
            episode = 3,
            streams = listOf(StreamEntry("1080p", false, listOf("https://cdn.example/1080.mp4"))),
            subtitles = emptyList(),
        )
        val movieStream = stream.copy(season = null, episode = null)

        assertEquals(stream, matchingPreparedStream(stream, voice, series = true, targetEpisode = target))
        assertNull(matchingPreparedStream(stream, otherVoice, series = true, targetEpisode = target))
        assertNull(matchingPreparedStream(stream, voice, series = true, targetEpisode = season2 to season2.episodes[0]))
        assertNull(matchingPreparedStream(stream, voice, series = false, targetEpisode = null))
        assertEquals(movieStream, matchingPreparedStream(movieStream, voice, series = false, targetEpisode = null))
        assertEquals(movieStream, matchingPreparedStream(movieStream, fallbackVoice, series = false, targetEpisode = null))
    }

    @Test
    fun filmWithSameIdTranslatorVariantsRendersAndPreparesDirectorCutSeparately() {
        val theatrical = Translator(id = 111, name = "HDrezka Studio", premium = false)
        val directorCut = Translator(id = 111, name = "HDrezka Studio", premium = false, directorCut = true)
        val film = movieDetails.copy(
            translators = listOf(theatrical, directorCut, theatrical),
        )
        val core = RecordingPlaybackCore { type, payload ->
            if (type == "movie_stream") {
                val tr = payload["translator"] as JsonObject
                val isDirector = (tr["is_director_cut"] as? JsonPrimitive)?.content == "true"
                val url = if (isDirector) "https://cdn.example/director/1080.mp4" else "https://cdn.example/theatrical/1080.mp4"
                """{"data":{"id":20,"translator_id":111,"streams":[{"quality":"1080p","is_premium":false,"urls":["$url"]}],"subtitles":[]}}"""
            } else {
                null
            }
        }
        val model = seedModel(core, film)
        render(model, AppSettings(askQuality = true, saveQuality = false), isTv = true)

        compose.onNodeWithText("HDrezka Studio").assertIsDisplayed()
        compose.onNodeWithText("HDrezka Studio · Director's cut").assertIsDisplayed()

        // Prepare theatrical variant first, then switch to Director's cut (same translator id = 111).
        compose.onNodeWithText("Play").performClick()
        waitFor { model.state.value.preparedStream != null }
        assertEquals(
            "https://cdn.example/theatrical/1080.mp4",
            model.state.value.preparedStream?.streams?.firstOrNull()?.urls?.firstOrNull(),
        )
        compose.runOnUiThread {
            (ShadowDialog.getLatestDialog() as ComponentDialog).onBackPressedDispatcher.onBackPressed()
        }
        waitFor { model.state.value.preparedStream == null }

        compose.onNodeWithText("HDrezka Studio · Director's cut").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Play").performClick()
        waitFor { model.state.value.preparedStream != null }
        assertEquals(
            "https://cdn.example/director/1080.mp4",
            model.state.value.preparedStream?.streams?.firstOrNull()?.urls?.firstOrNull(),
        )
        compose.onNodeWithText("Start watching").assertIsEnabled().performClick()
        waitFor { model.state.value.stream != null }
        assertEquals(
            "https://cdn.example/director/1080.mp4",
            model.state.value.stream?.streams?.firstOrNull()?.urls?.firstOrNull(),
        )
    }

    @Test
    fun seriesWithDuplicateTranslatorSeasonEpisodeAndQualityKeysRendersWithoutCrashing() {
        val standard = Translator(id = 111, name = "HDrezka Studio", premium = false)
        val premium = Translator(id = 111, name = "HDrezka Studio", premium = true)
        val duplicatedSeries = seriesDetails.copy(
            translators = listOf(standard, premium, standard),
            seasons = listOf(
                Season(
                    id = 1,
                    title = "Season 1",
                    episodes = listOf(
                        Episode(id = 1, seasonId = 1, title = "Episode 1"),
                        Episode(id = 1, seasonId = 1, title = "Episode 1 duplicate"),
                    ),
                ),
                Season(
                    id = 1,
                    title = "Season 1 duplicate",
                    episodes = emptyList(),
                ),
                Season(
                    id = 2,
                    title = "Season 2",
                    episodes = listOf(Episode(id = 1, seasonId = 2, title = "Episode 1")),
                ),
            ),
        )
        val core = RecordingPlaybackCore { type, _ ->
            if (type == "episode_stream") {
                """{"data":{"id":10,"translator_id":111,"season":1,"episode":1,"streams":[
                    {"quality":"1080p","is_premium":false,"urls":["https://cdn.example/std1.mp4"]},
                    {"quality":"1080p","is_premium":false,"urls":["https://cdn.example/std2.mp4"]},
                    {"quality":"1080p","is_premium":true,"urls":["https://cdn.example/prem.mp4"]}
                ],"subtitles":[]}}"""
            } else {
                null
            }
        }
        val model = seedModel(core, duplicatedSeries, episodesTranslatorId = 111L)
        render(model, AppSettings(askQuality = true, saveQuality = false), isTv = true)

        compose.onNodeWithText("HDrezka Studio · Premium").performClick()
        compose.waitForIdle()
        compose.onNodeWithText("Episode 1").performClick()
        waitFor { model.state.value.preparedStream != null }

        compose.onNodeWithText("1080p").assertIsDisplayed()
        compose.onNodeWithText("1080p · Premium").assertIsDisplayed()
    }
}
