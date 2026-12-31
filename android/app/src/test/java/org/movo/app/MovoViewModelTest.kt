package org.movo.app

import org.movo.app.core.CoreTransport
import org.movo.app.core.MovoViewModel
import org.movo.app.core.NativeBridge
import org.movo.app.core.Tab
import androidx.lifecycle.viewModelScope
import androidx.test.core.app.ApplicationProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Answers bridge requests from a canned table and records what was asked. */
private class FakeCore(private val replies: Map<String, String>) : CoreTransport {
    val requested = mutableListOf<String>()
    val payloads = mutableListOf<kotlinx.serialization.json.JsonObject>()

    override fun send(request: String): String {
        val jsonObject = NativeBridge.json.parseToJsonElement(request) as kotlinx.serialization.json.JsonObject
        val type = (jsonObject.getValue("type") as kotlinx.serialization.json.JsonPrimitive).content
        requested += type
        payloads += jsonObject
        return replies[type] ?: """{"error":"no reply for $type"}"""
    }
}

private const val CATALOG_REPLY =
    """{"data":[{"id":1,"title":"Dune","url":"/films/dune"}]}"""
private const val SUGGESTIONS_REPLY = """{"data":["dune","dune two"]}"""
private const val FAVORITE_GROUPS_REPLY =
    """{"data":[{"id":1,"name":"Later","url":"/favorites/1","count":0}]}"""
private const val DETAILS_REPLY =
    """{"data":{"id":1,"title":"Dune","url":"/films/dune","description":"","media_type":"Film","genres":[],"countries":[],"directors":[],"actors":[],"translators":[],"seasons":[],"franchises":[]}}"""

/** Comfortably shorter than the debounce, so four keystrokes still make one request. */
private const val SUGGEST_KEYSTROKE_GAP_MS = 50L

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
class MovoViewModelTest {
    private val core = FakeCore(
        mapOf(
            "catalog" to CATALOG_REPLY,
            "search_suggestions" to SUGGESTIONS_REPLY,
            "details" to DETAILS_REPLY,
            "favorite_categories" to FAVORITE_GROUPS_REPLY,
            "set_favorite" to """{"data":null}""",
        ),
    )

    private val createdModels = mutableListOf<MovoViewModel>()

    private fun track(model: MovoViewModel): MovoViewModel = model.also { createdModels += it }

    private fun model(scheduler: kotlinx.coroutines.test.TestCoroutineScheduler): MovoViewModel {
        val dispatcher = StandardTestDispatcher(scheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = core
        NativeBridge.dispatcher = dispatcher
        return track(MovoViewModel(ApplicationProvider.getApplicationContext()))
    }

    @After
    fun tearDown() {
        createdModels.forEach { it.viewModelScope.cancel() }
        createdModels.clear()
        Dispatchers.resetMain()
        NativeBridge.dispatcher = Dispatchers.IO
    }

    @Test
    fun typingASuggestionDoesNotCancelTheLoadBesideIt() = runTest {
        val model = model(testScheduler)
        model.loadCatalog()
        model.suggest("du")
        advanceUntilIdle()

        assertEquals(listOf("Dune"), model.state.value.items.map { it.title })
    }

    @Test
    fun typingSendsOneSuggestionRequestPerPause() = runTest {
        val model = model(testScheduler)
        model.selectTab(Tab.Search, isTv = false)
        // Time has to pass between the keystrokes: without it every launch is cancelled before it
        // is ever dispatched, and the test would pass whether or not the typing is debounced.
        "dune".forEach {
            model.suggest("query$it")
            advanceTimeBy(SUGGEST_KEYSTROKE_GAP_MS)
        }
        advanceUntilIdle()

        assertEquals(1, core.requested.count { it == "search_suggestions" })
    }

    @Test
    fun aSecondPressOnTheSameCardDoesNotRestartTheLoad() = runTest {
        val model = model(testScheduler)
        model.openDetails("/films/dune")
        assertEquals("/films/dune", model.state.value.openingUrl)
        model.openDetails("/films/dune")
        advanceUntilIdle()

        assertEquals(1, core.requested.count { it == "details" })
        assertEquals(null, model.state.value.openingUrl)
    }

    @Test
    fun returningToATabShowsItsListingWithoutFetchingAgain() = runTest {
        val model = model(testScheduler)
        model.selectTab(Tab.Catalog, isTv = false)
        advanceUntilIdle()
        assertEquals(listOf("Dune"), model.state.value.items.map { it.title })

        model.selectTab(Tab.History, isTv = false)
        assertEquals(emptyList<String>(), model.state.value.items.map { it.title })
        model.selectTab(Tab.Catalog, isTv = false)
        assertEquals(listOf("Dune"), model.state.value.items.map { it.title })
        advanceUntilIdle()

        assertEquals(1, core.requested.count { it == "catalog" })
    }

    /** Writes behind a playing title are not what the banner is for, and must not clear it either. */
    @Test
    fun syncingPlaybackLeavesTheErrorBannerAlone() = runTest {
        val model = model(testScheduler)
        advanceUntilIdle()
        val json = kotlinx.serialization.json.Json { ignoreUnknownKeys = true }
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val state = field.get(model) as kotlinx.coroutines.flow.MutableStateFlow<org.movo.app.core.AppState>
        state.value = state.value.copy(
            user = json.decodeFromString("""{"user_id":"42","username":"Tester","is_logged_in":true,"is_vip":false}"""),
            details = json.decodeFromString(DETAILS_REPLY.removePrefix("""{"data":""").removeSuffix("}")),
            stream = json.decodeFromString("""{"id":1,"translator_id":238,"streams":[],"subtitles":[]}"""),
            error = "shown",
        )

        model.playbackStarted { }
        advanceUntilIdle()
        assertEquals("shown", model.state.value.error)

        model.playbackCompleted()
        advanceUntilIdle()
        assertEquals("shown", model.state.value.error)
    }

    @Test
    fun filtersThatFailAfterLeavingSearchRaiseNoBanner() = runTest {
        val model = model(testScheduler)
        advanceUntilIdle()

        model.loadSearchFilters()
        model.selectTab(Tab.Catalog, isTv = false)
        advanceUntilIdle()

        assertEquals(null, model.state.value.error)
    }

    @Test
    fun aFailureWithAKnownKindIsPutInTheUsersWords() = runTest {
        val model = model(testScheduler)
        NativeBridge.transport = CoreTransport { """{"error":"HTTP GET request failed: dns error","code":"network"}""" }
        model.loadHistory()
        advanceUntilIdle()

        val expected = ApplicationProvider.getApplicationContext<android.content.Context>().getString(R.string.error_network)
        assertEquals(expected, model.state.value.error)
    }

    @Test
    fun theFavouriteFoldersAreFetchedAgainOnlyOnceAFavouriteChanged() = runTest {
        val model = model(testScheduler)
        model.openDetails("/films/dune")
        advanceUntilIdle()
        model.closeDetails()
        model.openDetails("/films/dune")
        advanceUntilIdle()
        assertEquals(1, core.requested.count { it == "favorite_categories" })

        model.toggleFavorite(1, favorite = true)
        advanceUntilIdle()

        assertEquals(2, core.requested.count { it == "favorite_categories" })
    }

    @Test
    fun closingAListingOpenedFromATitleReopensTheTitle() = runTest {
        val model = model(testScheduler)
        model.openDetails("/films/dune")
        advanceUntilIdle()
        model.openDiscoveryPath(Tab.Search, "Drama", "/drama")
        advanceUntilIdle()
        assertEquals(null, model.state.value.details)

        model.closeCollection()
        advanceUntilIdle()

        assertEquals("/films/dune", model.state.value.details?.url)
        assertEquals(null, model.state.value.collectionPath)
    }

    @Test
    fun failedFavoriteToggleRollsBackOptimisticState() = runTest {
        val failing = FakeCore(
            mapOf(
                "details" to DETAILS_REPLY,
                "favorite_categories" to FAVORITE_GROUPS_REPLY,
                "set_favorite" to """{"error":"server error","code":"provider","rejected":false}""",
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = failing
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        model.openDetails("/films/dune")
        advanceUntilIdle()
        assertEquals(emptyList<Long>(), model.state.value.details?.favoriteCategoryIds)

        model.toggleFavorite(1, favorite = true)
        advanceUntilIdle()

        assertEquals(emptyList<Long>(), model.state.value.details?.favoriteCategoryIds)
    }

    @Test
    fun midSessionRejectionSignsOutTheUser() = runTest {
        val model = model(testScheduler)
        advanceUntilIdle()
        val json = kotlinx.serialization.json.Json { ignoreUnknownKeys = true }
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val state = field.get(model) as kotlinx.coroutines.flow.MutableStateFlow<org.movo.app.core.AppState>
        state.value = state.value.copy(
            restoring = false,
            user = json.decodeFromString("""{"user_id":"42","username":"Tester","is_logged_in":true,"is_vip":false}"""),
        )
        NativeBridge.transport = CoreTransport {
            """{"error":"Authenticated session was rejected","code":"session","rejected":true}"""
        }

        model.loadHistory()
        advanceUntilIdle()

        assertEquals(null, model.state.value.user)
    }

    @Test
    fun recreatedViewModelRestoresTabAndLoadsAfterProcessDeath() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = core
        NativeBridge.dispatcher = dispatcher

        val savedState = androidx.lifecycle.SavedStateHandle(mapOf("nav.tab" to Tab.Catalog.name))
        val restored = track(MovoViewModel(ApplicationProvider.getApplicationContext(), savedState))
        restored.ensureHomeLoaded(Tab.Catalog, isTv = false)
        advanceUntilIdle()

        assertEquals(listOf("Dune"), restored.state.value.items.map { it.title })
    }

    @Test
    fun closingDetailsBackStackUsesCachedDetailsWithoutRefetching() = runTest {
        val twoTitles = FakeCore(
            mapOf(
                "details" to DETAILS_REPLY,
                "favorite_categories" to FAVORITE_GROUPS_REPLY,
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = twoTitles
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        model.openDetails("/films/dune")
        advanceUntilIdle()
        model.openDetails("/films/dune-two")
        advanceUntilIdle()
        val fetchesBeforeBack = twoTitles.requested.count { it == "details" }

        model.closeDetails()
        advanceUntilIdle()

        assertEquals("/films/dune", model.state.value.details?.url)
        assertEquals(fetchesBeforeBack, twoTitles.requested.count { it == "details" })
    }

    @Test
    fun updatingHiddenCountriesClearsStaleHomeSectionsFromOtherTabsAndAppliesImmediately() = runTest {
        val homeReply = """{"data":[{"id":"hot","items":[{"id":1,"title":"Film A","url":"/films/a"}]}]}"""
        val bridge = FakeCore(
            mapOf(
                "home" to homeReply,
                "history" to """{"data":{"entries":[]}}""",
                "set_hidden_countries" to """{"data":null}""",
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        model.loadHome()
        advanceUntilIdle()
        assertEquals(1, model.state.value.homeSections.size)

        // Move to another tab before updating hidden countries from Settings.
        model.selectTab(Tab.History, isTv = false)
        advanceUntilIdle()

        model.updateHiddenCountries("ru")
        advanceUntilIdle()

        assertEquals(true, "set_hidden_countries" in bridge.requested)
        assertEquals(emptyList<org.movo.app.core.HomeSection>(), model.state.value.homeSections)
        model.updateHiddenCountries("")
        advanceUntilIdle()
    }

    @Test
    fun countryCatalogFilterPassesCountryAndSwitchesToBrowse() = runTest {
        val bridge = FakeCore(
            mapOf(
                "catalog" to CATALOG_REPLY,
                "set_hidden_countries" to """{"data":null}""",
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))

        model.openCountryCatalog("jp")
        advanceUntilIdle()

        assertEquals(Tab.Catalog, model.state.value.tab)
        assertEquals("jp", model.state.value.country)
        val catalogPayload = bridge.payloads.last { (it["type"] as kotlinx.serialization.json.JsonPrimitive).content == "catalog" }
        assertEquals("jp", (catalogPayload["country"] as kotlinx.serialization.json.JsonPrimitive).content)
    }

    @Test
    fun autoUpdateCheckStaysIdleWhenOptOutAndRespectsSkippedVersion() = runTest {
        val model = model(testScheduler)
        model.maybeAutoCheckForUpdates(enabled = false, lastCheckMs = 0L, skippedVersion = "")
        advanceUntilIdle()
        assertEquals(org.movo.app.update.UpdateState.Idle, model.updateState.value)

        model.skipUpdateVersion("0.7.0")
        advanceUntilIdle()
        assertEquals(org.movo.app.update.UpdateState.Idle, model.updateState.value)
    }

    @Test
    fun rapidFavoriteTogglesDoNotCancelOrRollBackEachOther() = runTest {
        val toggled = mutableListOf<Long>()
        val activeIds = mutableSetOf<Long>()
        val bridge = CoreTransport { raw ->
            val payload = NativeBridge.json.parseToJsonElement(raw) as kotlinx.serialization.json.JsonObject
            val type = (payload["type"] as kotlinx.serialization.json.JsonPrimitive).content
            when (type) {
                "details" -> DETAILS_REPLY
                "favorite_categories" -> FAVORITE_GROUPS_REPLY
                "set_favorite" -> {
                    val catId = (payload["category_id"] as kotlinx.serialization.json.JsonPrimitive).content.toLong()
                    toggled += catId
                    activeIds += catId
                    val idsJson = activeIds.sorted().joinToString(",")
                    """{"data":{"id":1,"title":"Dune","url":"/films/dune","description":"","media_type":"Film","genres":[],"countries":[],"directors":[],"actors":[],"translators":[],"seasons":[],"franchises":[],"favorite_category_ids":[$idsJson]}}"""
                }
                else -> """{"data":null}"""
            }
        }
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        model.openDetails("/films/dune")
        advanceUntilIdle()

        model.toggleFavorite(1L, true)
        model.toggleFavorite(2L, true)
        advanceUntilIdle()

        assertEquals(listOf(1L, 2L), toggled)
        assertEquals(listOf(1L, 2L), model.state.value.details?.favoriteCategoryIds)
    }

    @Test
    fun logoutClearsAllSavedNavigationStateKeys() = runTest {
        val bridge = FakeCore(
            mapOf(
                "catalog" to CATALOG_REPLY,
                "search" to CATALOG_REPLY,
                "logout" to """{"data":null}""",
                "set_hidden_countries" to """{"data":null}""",
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val savedState = androidx.lifecycle.SavedStateHandle()
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext(), savedState))
        model.setCatalog(
            category = org.movo.app.core.CatalogCategory.Films,
            sort = "watching",
            country = "jp",
        )
        model.search("matrix")
        advanceUntilIdle()
        assertEquals("matrix", savedState.get<String>("nav.query"))
        assertEquals("Films", savedState.get<String>("nav.category"))

        model.logout()
        advanceUntilIdle()

        assertEquals(null, savedState.get<String>("nav.query"))
        assertEquals(null, savedState.get<String>("nav.category"))
        assertEquals(null, savedState.get<String>("nav.sort"))
        assertEquals(null, savedState.get<String>("nav.catalogView"))
    }

    @Test
    fun duplicateLanguageSubtitleTracksResolveDistinctOverrides() {
        val forced = org.movo.app.core.SubtitleTrack("ru", "Русский (надписи)", "https://cdn.example/ru-forced.vtt", "ru", true)
        val full = org.movo.app.core.SubtitleTrack("ru", "Русский (полные)", "https://cdn.example/ru-full.vtt", "ru", false)
        val forcedFormat = androidx.media3.common.Format.Builder()
            .setId(org.movo.app.player.subtitleTrackId(forced))
            .setSampleMimeType("text/vtt")
            .setLanguage("ru")
            .setLabel(forced.title)
            .build()
        val fullFormat = androidx.media3.common.Format.Builder()
            .setId(org.movo.app.player.subtitleTrackId(full))
            .setSampleMimeType("text/vtt")
            .setLanguage("ru")
            .setLabel(full.title)
            .build()
        val group1 = androidx.media3.common.Tracks.Group(
            androidx.media3.common.TrackGroup("text-0", forcedFormat),
            false,
            intArrayOf(androidx.media3.common.C.FORMAT_HANDLED),
            booleanArrayOf(true),
        )
        val group2 = androidx.media3.common.Tracks.Group(
            androidx.media3.common.TrackGroup("text-1", fullFormat),
            false,
            intArrayOf(androidx.media3.common.C.FORMAT_HANDLED),
            booleanArrayOf(false),
        )
        val tracks = androidx.media3.common.Tracks(listOf(group1, group2))

        assertEquals(group1.mediaTrackGroup, org.movo.app.player.findSubtitleOverride(tracks, forced)?.mediaTrackGroup)
        assertEquals(group2.mediaTrackGroup, org.movo.app.player.findSubtitleOverride(tracks, full)?.mediaTrackGroup)
    }

    private fun kotlinx.coroutines.test.TestScope.awaitUntil(condition: () -> Boolean) {
        val deadline = System.nanoTime() + 5_000_000_000L
        while (!condition() && System.nanoTime() < deadline) {
            advanceUntilIdle()
            Thread.sleep(5)
        }
        advanceUntilIdle()
    }

    @Test
    fun cachedSeriesPreservesLoadedEpisodesTranslatorAcrossBackNavigation() = runTest {
        val seriesReply = """{"data":{"id":10,"title":"Show","url":"/series/show","description":"","media_type":"TVSeries","genres":[],"countries":[],"directors":[],"actors":[],"translators":[{"id":1,"name":"Voice A","is_premium":false},{"id":2,"name":"Voice B","is_premium":false}],"seasons":[{"id":1,"title":"Season 1","episodes":[{"id":1,"season_id":1,"title":"Ep 1"}]}],"franchises":[]}}"""
        val altSeasonsReply = """{"data":[{"id":1,"title":"Season 1","episodes":[{"id":1,"season_id":1,"title":"Ep 1"},{"id":2,"season_id":1,"title":"Ep 2"}]}]}"""
        val bridge = CoreTransport { raw ->
            val payload = NativeBridge.json.parseToJsonElement(raw) as kotlinx.serialization.json.JsonObject
            val type = (payload["type"] as kotlinx.serialization.json.JsonPrimitive).content
            when (type) {
                "details" -> {
                    val url = (payload["url"] as kotlinx.serialization.json.JsonPrimitive).content
                    if (url == "/series/show") seriesReply else DETAILS_REPLY
                }
                "episodes" -> altSeasonsReply
                "favorite_categories" -> FAVORITE_GROUPS_REPLY
                else -> """{"data":null}"""
            }
        }
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        advanceUntilIdle()
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val stateFlow = field.get(model) as kotlinx.coroutines.flow.MutableStateFlow<org.movo.app.core.AppState>
        stateFlow.value = stateFlow.value.copy(
            restoring = false,
            user = org.movo.app.core.UserProfile(userId = "42", username = "Tester", loggedIn = true, vip = false),
        )

        model.openDetails("/series/show")
        awaitUntil { model.state.value.details?.url == "/series/show" }
        assertEquals(1L, model.state.value.episodesTranslatorId)

        model.loadEpisodes(org.movo.app.core.Translator(id = 2, name = "Voice B", premium = false))
        awaitUntil { model.state.value.episodesTranslatorId == 2L }
        assertEquals(2L, model.state.value.episodesTranslatorId)

        model.openDetails("/films/dune")
        awaitUntil { model.state.value.details?.url == "/films/dune" }
        model.closeDetails()
        awaitUntil { model.state.value.details?.url == "/series/show" }

        assertEquals("/series/show", model.state.value.details?.url)
        assertEquals(2L, model.state.value.episodesTranslatorId)
        assertEquals(2, model.state.value.details?.seasons?.firstOrNull()?.episodes?.size)
    }

    @Test
    fun toggleFavoriteSyncsEpisodesTranslatorIdWithConfirmedDetails() = runTest {
        val seriesReply = """{"data":{"id":10,"title":"Show","url":"/series/show","description":"","media_type":"TVSeries","genres":[],"countries":[],"directors":[],"actors":[],"translators":[{"id":1,"name":"Voice A","is_premium":false},{"id":2,"name":"Voice B","is_premium":false}],"seasons":[{"id":1,"title":"Season 1","episodes":[{"id":1,"season_id":1,"title":"Ep 1"}]}],"franchises":[]}}"""
        val altSeasonsReply = """{"data":[{"id":1,"title":"Season 1","episodes":[{"id":1,"season_id":1,"title":"Ep 1"},{"id":2,"season_id":1,"title":"Ep 2"}]}]}"""
        val bridge = FakeCore(
            mapOf(
                "details" to seriesReply,
                "episodes" to altSeasonsReply,
                "favorite_categories" to FAVORITE_GROUPS_REPLY,
                "set_favorite" to seriesReply,
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        advanceUntilIdle()
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val stateFlow = field.get(model) as kotlinx.coroutines.flow.MutableStateFlow<org.movo.app.core.AppState>
        stateFlow.value = stateFlow.value.copy(
            restoring = false,
            user = org.movo.app.core.UserProfile(userId = "42", username = "Tester", loggedIn = true, vip = false),
        )

        model.openDetails("/series/show")
        awaitUntil { model.state.value.details?.url == "/series/show" }
        model.loadEpisodes(org.movo.app.core.Translator(id = 2, name = "Voice B", premium = false))
        awaitUntil { model.state.value.episodesTranslatorId == 2L }
        assertEquals(2L, model.state.value.episodesTranslatorId)

        model.toggleFavorite(1L, favorite = true)
        awaitUntil { bridge.requested.any { it == "set_favorite" } && !model.state.value.loading }

        assertEquals(1L, model.state.value.episodesTranslatorId)
    }

    @Test
    fun switchEpisodeWorksWhenTranslatorIdWasDefaultedTo238() = runTest {
        val bridge = FakeCore(
            mapOf(
                "episode_stream" to """{"data":{"id":10,"translator_id":238,"season":1,"episode":2,"streams":[{"quality":"1080p","is_premium":false,"urls":["https://cdn.example/s1e2.mp4"]}],"subtitles":[]}}""",
            ),
        )
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        NativeBridge.transport = bridge
        NativeBridge.dispatcher = dispatcher
        val model = track(MovoViewModel(ApplicationProvider.getApplicationContext()))
        advanceUntilIdle()
        val field = MovoViewModel::class.java.getDeclaredField("_state").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val stateFlow = field.get(model) as kotlinx.coroutines.flow.MutableStateFlow<org.movo.app.core.AppState>
        stateFlow.value = stateFlow.value.copy(
            restoring = false,
            user = org.movo.app.core.UserProfile(userId = "42", username = "Tester", loggedIn = true, vip = false),
            details = org.movo.app.core.MediaDetails(
                id = 10,
                title = "Show",
                url = "/series/show",
                description = "",
                mediaType = "TVSeries",
                genres = emptyList(),
                countries = emptyList(),
                directors = emptyList(),
                actors = emptyList(),
                translators = listOf(org.movo.app.core.Translator(id = 0, name = "Default", premium = false)),
                seasons = listOf(
                    org.movo.app.core.Season(
                        id = 1,
                        title = "Season 1",
                        episodes = listOf(
                            org.movo.app.core.Episode(id = 1, seasonId = 1, title = "Ep 1"),
                            org.movo.app.core.Episode(id = 2, seasonId = 1, title = "Ep 2"),
                        ),
                    ),
                ),
                franchises = emptyList(),
            ),
            stream = org.movo.app.core.StreamBundle(
                id = 10,
                translatorId = 238,
                season = 1,
                episode = 1,
                streams = listOf(org.movo.app.core.StreamEntry("1080p", false, listOf("https://cdn.example/s1e1.mp4"))),
                subtitles = emptyList(),
            ),
        )

        model.nextEpisode(completed = false)
        awaitUntil { model.state.value.stream?.episode == 2L }

        assertEquals(2L, model.state.value.stream?.episode)
        assertEquals(1, bridge.requested.count { it == "episode_stream" })
    }

    @Test
    @org.robolectric.annotation.Config(sdk = [34])
    fun pictureInPictureUpdateAndDisarmIgnorePlatformPolicyExceptions() {
        val blockedActivity = object : android.app.Activity() {
            override fun setPictureInPictureParams(params: android.app.PictureInPictureParams) {
                throw IllegalStateException("Picture-in-picture disabled by policy")
            }

            override fun getMaxNumPictureInPictureActions(): Int = 3
        }
        val pip = org.movo.app.player.PictureInPicture(blockedActivity)
        pip.update(autoEnter = true, aspect = 16 to 9, sourceRect = null, title = "Movie", controls = emptyList())
        pip.disarm()
    }

    @Test
    fun audioTrackOverrideRejectsStaleIndicesAndNonAudioGroups() {
        val audioFormat = androidx.media3.common.Format.Builder()
            .setSampleMimeType("audio/mp4a-latm")
            .setLanguage("en")
            .build()
        val textFormat = androidx.media3.common.Format.Builder()
            .setSampleMimeType("text/vtt")
            .setLanguage("en")
            .build()
        val audioGroup = androidx.media3.common.Tracks.Group(
            androidx.media3.common.TrackGroup("audio-0", audioFormat),
            false,
            intArrayOf(androidx.media3.common.C.FORMAT_HANDLED),
            booleanArrayOf(true),
        )
        val textGroup = androidx.media3.common.Tracks.Group(
            androidx.media3.common.TrackGroup("text-1", textFormat),
            false,
            intArrayOf(androidx.media3.common.C.FORMAT_HANDLED),
            booleanArrayOf(false),
        )
        val tracks = androidx.media3.common.Tracks(listOf(audioGroup, textGroup))

        val valid = org.movo.app.player.AudioTrackOption("0:0", "English", groupIndex = 0, trackIndex = 0, selected = true)
        val outOfBounds = org.movo.app.player.AudioTrackOption("0:3", "Stale", groupIndex = 0, trackIndex = 3, selected = false)
        val wrongType = org.movo.app.player.AudioTrackOption("1:0", "Subs", groupIndex = 1, trackIndex = 0, selected = false)

        assertEquals(audioGroup.mediaTrackGroup, org.movo.app.player.findAudioTrackOverride(tracks, valid)?.mediaTrackGroup)
        assertEquals(null, org.movo.app.player.findAudioTrackOverride(tracks, outOfBounds))
        assertEquals(null, org.movo.app.player.findAudioTrackOverride(tracks, wrongType))
    }
}
