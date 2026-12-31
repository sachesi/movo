package org.movo.app.core

import android.app.Application
import androidx.annotation.VisibleForTesting
import androidx.datastore.preferences.core.Preferences
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put
import org.movo.app.R
import org.movo.app.player.selectStream
import org.movo.app.settings.Keys
import org.movo.app.settings.QualityMode
import org.movo.app.settings.save
import org.movo.app.settings.settings
import org.movo.app.update.AppUpdater
import org.movo.app.update.ChecksumMismatchException
import org.movo.app.update.MissingChecksumException
import org.movo.app.update.UpdateCheckOutcome
import org.movo.app.update.UpdateRelease
import org.movo.app.update.UpdateState
import org.movo.app.update.canInstallPackages
import org.movo.app.update.cleanupCachedApks
import org.movo.app.update.shouldAutoCheck
import java.io.File

/** Whether the Catalog tab displays curated home rails or the filterable catalog grid. */
enum class CatalogView { Home, Browse }

data class AppState(
    val restoring: Boolean = true,
    val user: UserProfile? = null,
    val loading: Boolean = false,
    val playbackLoading: Boolean = false,
    val error: String? = null,
    val tab: Tab = Tab.Catalog,
    val catalogView: CatalogView = CatalogView.Browse,
    val items: List<MediaItem> = emptyList(),
    val hasMoreItems: Boolean = true,
    val homeSections: List<HomeSection> = emptyList(),
    val category: CatalogCategory = CatalogCategory.All,
    val sort: String = "popular",
    val country: String? = null,
    val page: Int = 1,
    val query: String = "",
    val suggestions: List<String> = emptyList(),
    val searchHistory: List<String> = emptyList(),
    val searchFilters: List<SearchFilter> = emptyList(),
    val collections: List<CollectionItem> = emptyList(),
    val hasMoreCollections: Boolean = true,
    val collectionPath: String? = null,
    val collectionTitle: String? = null,
    val favoriteGroups: List<FavoriteGroup> = emptyList(),
    val favoriteGroup: Long? = null,
    val history: List<HistoryEntry> = emptyList(),
    val historyProgress: Map<Long, ProgressSnapshot> = emptyMap(),
    val notifications: List<NotificationGroup> = emptyList(),
    val unreadNotificationKeys: Set<String> = emptySet(),
    val notificationCount: Int = 0,
    val premiumDays: Int? = null,
    val details: MediaDetails? = null,
    val mediaProgress: Map<Pair<Long, Long>, ProgressSnapshot> = emptyMap(),
    val actor: ActorDetails? = null,
    val comments: CommentsPage? = null,
    val trailerUrl: String? = null,
    val resumeSeasonId: Long? = null,
    val resumeEpisodeId: Long? = null,
    val resumeTranslatorId: Long? = null,
    val episodesTranslatorId: Long? = null,
    val preparedStream: StreamBundle? = null,
    val preparedTranslator: Translator? = null,
    val stream: StreamBundle? = null,
    val playbackQuality: String? = null,
    val playbackPositionMs: Long = 0,
    val focusedUrl: String? = null,
    val detailAction: DetailAction? = null,
    /** The title a press is fetching, so the page can show the press landed. */
    val openingUrl: String? = null,
    /** Countries the settings and catalog filter pickers offer, from the core. */
    val countries: List<Country> = emptyList(),
    val countriesLoading: Boolean = false,
)

/**
 * Something the app should say once and forget. Anything still true after the screen is rebuilt
 * belongs on [AppState] instead: this is only for what the UI shows and moves past.
 */
sealed interface AppEffect {
    data class Message(val text: String) : AppEffect
}

private const val SUGGEST_DEBOUNCE_MS = 300L
private const val HOME_RAIL_COUNT = 5
private const val RESTORE_TIMEOUT_MS = 10_000L
private const val HISTORY_RECONCILE_PROTECT_MS = 5 * 60 * 1_000L

private const val KEY_TAB = "nav.tab"
private const val KEY_CATALOG_VIEW = "nav.catalogView"
private const val KEY_CATEGORY = "nav.category"
private const val KEY_SORT = "nav.sort"
private const val KEY_COUNTRY = "nav.country"
private const val KEY_QUERY = "nav.query"
private const val KEY_COLLECTION_PATH = "nav.collectionPath"
private const val KEY_COLLECTION_TITLE = "nav.collectionTitle"
private const val KEY_DETAILS_URL = "nav.detailsUrl"
private const val KEY_DETAILS_STACK = "nav.detailsStack"

enum class Tab { Catalog, Search, Collections, Favorites, History, Notifications, Account }
enum class Screen { Restoring, Login, Player, Trailer, Details, Home }
enum class DetailAction { Favorites, Comments, Rating }

class MovoViewModel(
    application: Application,
    private val savedState: SavedStateHandle,
) : AndroidViewModel(application) {
    @VisibleForTesting
    constructor(application: Application) : this(application, SavedStateHandle())

    private val store = SessionStore(application)
    private val _state = MutableStateFlow(restoredInitialState(savedState))
    val state = _state.asStateFlow()
    val screen = state.map {
        when {
            it.restoring -> Screen.Restoring
            it.user == null -> Screen.Login
            it.stream != null -> Screen.Player
            it.trailerUrl != null -> Screen.Trailer
            it.details != null -> Screen.Details
            else -> Screen.Home
        }
    }.distinctUntilChanged()

    private val _effects = Channel<AppEffect>(Channel.BUFFERED)
    val effects = _effects.receiveAsFlow()

    // Kept out of AppState so 5-second periodic saves during playback never recompose routes.
    private val _playbackPositionMs = MutableStateFlow(0L)
    fun currentPlaybackPositionMs(): Long = _playbackPositionMs.value

    // Kept out of AppState so APK download progress ticks never recompose Browse/Home/Details.
    private val _updateState = MutableStateFlow<UpdateState>(UpdateState.Idle)
    internal val updateState = _updateState.asStateFlow()
    internal var updater: AppUpdater = AppUpdater()

    private var activeOperations = 0
    private var activePlaybackOperations = 0
    private var contentJob: Job? = null
    private var suggestJob: Job? = null
    private var filtersJob: Job? = null
    private var detailsJob: Job? = null
    private var actorJob: Job? = null
    private var commentsJob: Job? = null
    private var trailerJob: Job? = null
    private var episodesJob: Job? = null
    private var playbackJob: Job? = null
    private var storyboardJob: Job? = null
    private var progressJob: Job? = null
    private var syncJob: Job? = null
    private var completionJob: Job? = null
    private var loginJob: Job? = null
    private var lateRestore: Job? = null
    private var updateCheckJob: Job? = null
    private var updateDownloadJob: Job? = null
    private var autoUpdateChecked = false

    private val detailsBackStack = ArrayDeque<String>(
        savedState.get<ArrayList<String>>(KEY_DETAILS_STACK).orEmpty(),
    )
    private val detailsCache = DetailsCache()
    private val pendingHistoryToggles = HashSet<String>()
    private val pendingHistoryRemovals = HashSet<String>()
    private var pendingDetailsUrl: String? = null
    private var detailsBackLoading = false
    private var discoveryReturnUrl: String? = null
    private var pathReturnFocus: String? = null
    private val listings = HashMap<Tab, Listing>()
    private var favoriteGroupsCurrent = false
    private var desiredHiddenCountries: String = ""
    private var appliedHiddenCountries: String? = null
    private var pendingHiddenCountries: String? = null
    private var hiddenCountriesJob: Job? = null
    private var homeBootstrapped = false

    init {
        restore()
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { cleanupCachedApks(getApplication<Application>().cacheDir) }
        }
        viewModelScope.launch {
            getApplication<Application>().settings
                .map { it.hiddenCountries }
                .distinctUntilChanged()
                .collect { hidden ->
                    desiredHiddenCountries = hidden
                    if (hidden == appliedHiddenCountries || hidden == pendingHiddenCountries) return@collect
                    applyAndReloadHiddenCountries(hidden)
                }
        }
    }

    /** Writes a preference on [viewModelScope] so leaving Settings immediately cannot cancel it. */
    fun <T> saveSetting(key: Preferences.Key<T>, value: T) {
        viewModelScope.launch { getApplication<Application>().save(key, value) }
    }

    /** Saves and immediately pushes hidden countries to the core, purging every stale listing. */
    fun updateHiddenCountries(hidden: String) {
        desiredHiddenCountries = hidden
        viewModelScope.launch { getApplication<Application>().save(Keys.HIDDEN_COUNTRIES, hidden) }
        if (hidden != appliedHiddenCountries && hidden != pendingHiddenCountries) {
            hiddenCountriesJob?.cancel()
            hiddenCountriesJob = viewModelScope.launch { applyAndReloadHiddenCountries(hidden) }
        }
    }

    /**
     * Ensures the home screen (or the details route active before process death) loads once per
     * ViewModel lifecycle, replacing the Activity-scoped `rememberSaveable` flag that stayed true
     * across process death and left the UI blank.
     */
    fun ensureHomeLoaded(initialTab: Tab, isTv: Boolean) {
        if (homeBootstrapped) return
        homeBootstrapped = true
        val savedDetailsUrl = savedState.get<String>(KEY_DETAILS_URL)
        val savedTabName = savedState.get<String>(KEY_TAB)
        val savedView = savedState.get<String>(KEY_CATALOG_VIEW)
            ?.let { runCatching { CatalogView.valueOf(it) }.getOrNull() }
            ?: if (isTv) CatalogView.Home else CatalogView.Browse
        _state.update { it.copy(catalogView = savedView) }
        val savedPath = savedState.get<String>(KEY_COLLECTION_PATH)
        val savedTitle = savedState.get<String>(KEY_COLLECTION_TITLE)
        val targetTab = savedTabName
            ?.let { runCatching { Tab.valueOf(it) }.getOrNull() }
            ?: initialTab
        if (savedPath != null && savedTabName != null) {
            _state.update {
                it.copy(tab = targetTab, collectionPath = savedPath, collectionTitle = savedTitle)
            }
            loadPath(savedPath)
        } else {
            selectTab(targetTab, isTv)
        }
        if (savedDetailsUrl != null) {
            openDetails(savedDetailsUrl)
        }
    }

    private fun persistNavigation() {
        val current = state.value
        savedState[KEY_TAB] = current.tab.name
        savedState[KEY_CATALOG_VIEW] = current.catalogView.name
        savedState[KEY_CATEGORY] = current.category.name
        savedState[KEY_SORT] = current.sort
        savedState[KEY_COUNTRY] = current.country
        savedState[KEY_QUERY] = current.query
        savedState[KEY_COLLECTION_PATH] = current.collectionPath
        savedState[KEY_COLLECTION_TITLE] = current.collectionTitle
        savedState[KEY_DETAILS_URL] = current.details?.url
        savedState[KEY_DETAILS_STACK] = ArrayList(detailsBackStack)
    }

    private suspend fun applyHiddenCountries(hidden: String): Boolean {
        if (hidden.isBlank() && appliedHiddenCountries == null) {
            appliedHiddenCountries = ""
            return true
        }
        val applied = attempt {
            NativeBridge.call("set_hidden_countries", buildJsonObject { put("countries", hidden) })
        } != null
        if (applied) appliedHiddenCountries = hidden
        return applied
    }

    private suspend fun ensureHiddenCountriesSynced() {
        val desired = desiredHiddenCountries
        if (appliedHiddenCountries != desired) applyHiddenCountries(desired)
    }

    private suspend fun applyAndReloadHiddenCountries(hidden: String) {
        val previous = appliedHiddenCountries
        pendingHiddenCountries = hidden
        try {
            if (!applyHiddenCountries(hidden)) return
        } finally {
            if (pendingHiddenCountries == hidden) pendingHiddenCountries = null
        }
        if (previous == null && hidden.isBlank()) return
        listings.clear()
        detailsCache.clear()
        _state.update {
            it.copy(
                homeSections = emptyList(),
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
            )
        }
        reloadListings()
    }

    private fun reloadListings() {
        val current = state.value
        if (current.details != null || current.stream != null) return
        val activePath = current.collectionPath
        when {
            activePath != null -> loadPath(activePath)
            current.tab == Tab.Catalog && current.catalogView == CatalogView.Home -> loadHome(force = true)
            current.tab == Tab.Catalog -> loadCatalog()
            current.tab == Tab.Search && current.query.isNotBlank() -> search(current.query)
        }
    }

    private fun behindPlayback(block: suspend () -> Unit) = viewModelScope.launch { attempt { block() } }

    private fun run(
        isPlayback: Boolean = false,
        block: suspend () -> Unit,
    ) = viewModelScope.launch {
        activeOperations++
        if (isPlayback) activePlaybackOperations++
        _state.update {
            it.copy(
                loading = true,
                playbackLoading = activePlaybackOperations > 0,
                error = null,
            )
        }
        try {
            block()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: BridgeException) {
            if (error.sessionRejected) {
                handleSessionExpired(describe(error))
            } else {
                _state.update { it.copy(error = describe(error)) }
            }
        } catch (error: Exception) {
            _state.update { it.copy(error = describe(error)) }
        } finally {
            activeOperations = (activeOperations - 1).coerceAtLeast(0)
            if (isPlayback) activePlaybackOperations = (activePlaybackOperations - 1).coerceAtLeast(0)
            _state.update {
                it.copy(
                    loading = activeOperations > 0,
                    playbackLoading = activePlaybackOperations > 0,
                    restoring = false,
                )
            }
        }
    }

    private suspend fun handleSessionExpired(message: String) = withContext(NonCancellable) {
        lateRestore?.cancel()
        cancelRequests()
        listings.clear()
        detailsCache.clear()
        detailsBackStack.clear()
        favoriteGroupsCurrent = false
        homeBootstrapped = false
        clearSavedNavigation()
        _state.value = AppState(restoring = false, error = message)
        store.saveSecret(null)
    }

    private fun clearSavedNavigation() {
        savedState.remove<String>(KEY_TAB)
        savedState.remove<String>(KEY_CATALOG_VIEW)
        savedState.remove<String>(KEY_CATEGORY)
        savedState.remove<String>(KEY_SORT)
        savedState.remove<String>(KEY_COUNTRY)
        savedState.remove<String>(KEY_QUERY)
        savedState.remove<String>(KEY_COLLECTION_PATH)
        savedState.remove<String>(KEY_COLLECTION_TITLE)
        savedState.remove<String>(KEY_DETAILS_URL)
        savedState.remove<ArrayList<String>>(KEY_DETAILS_STACK)
    }

    private fun describe(error: Exception): String {
        val code = (error as? BridgeException)?.code
        val id = when (code) {
            "timeout" -> R.string.error_timeout
            "network" -> R.string.error_network
            "provider" -> R.string.error_provider
            "session" -> R.string.error_session
            "malformed" -> R.string.error_malformed
            else -> return error.message ?: text(R.string.operation_failed)
        }
        return text(id)
    }

    private fun restore() = run {
        // Overlap native library load with DataStore and AndroidKeyStore reads so cold start pays
        // the longest of them rather than their sum.
        val (secret, known) = coroutineScope {
            val bridgeReady = async { warmUpNativeBridge() }
            val hiddenDeferred = async {
                runCatching { getApplication<Application>().settings.first().hiddenCountries }.getOrDefault("")
            }
            val secretDeferred = async { store.secret() }
            val profileDeferred = async { store.profile() }
            bridgeReady.await()
            val hidden = hiddenDeferred.await()
            desiredHiddenCountries = hidden
            applyHiddenCountries(hidden)
            secretDeferred.await() to profileDeferred.await()
        }
        if (secret == null) return@run
        val restoring = viewModelScope.async {
            NativeBridge.decode<UserProfile>("restore", buildJsonObject { put("secret", secret) })
        }
        val user = try {
            if (known == null) restoring.await()
            else withTimeoutOrNull(RESTORE_TIMEOUT_MS) { restoring.await() }
        } catch (error: BridgeException) {
            if (error.sessionRejected) {
                store.saveSecret(null)
                throw error
            }
            // Offline or unreachable provider: open on the last known profile with a banner
            // rather than kicking a signed-in user back to the login screen.
            if (known != null && (error.code == "network" || error.code == "timeout")) {
                _state.update { it.copy(user = known, error = describe(error)) }
                return@run
            }
            throw error
        }
        if (user == null) {
            _state.update { it.copy(user = known, error = text(R.string.error_timeout)) }
            lateRestore = viewModelScope.launch { finishRestore(restoring) }
            return@run
        }
        restored(user)
    }

    private suspend fun restored(user: UserProfile) {
        store.saveProfile(user)
        _state.update { it.copy(user = user) }
        viewModelScope.launch {
            attempt { refreshAccountData(false) }
            attempt { preloadHistoryForHome(user.userId) }
        }
    }

    private suspend fun preloadHistoryForHome(userId: String) {
        if (state.value.history.isNotEmpty()) return
        val result = NativeBridge.decode<HistoryResult>("history")
        if (state.value.user?.userId != userId) return
        val progress = store.latestProgressByMedia(userId)
        _state.update { it.copy(history = result.entries.distinctBy { entry -> entry.id }, historyProgress = progress) }
    }

    private suspend fun finishRestore(restoring: Deferred<UserProfile>) {
        val user = try {
            restoring.await()
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: BridgeException) {
            if (!error.sessionRejected) return
            handleSessionExpired(describe(error))
            return
        } catch (_: Exception) {
            return
        }
        restored(user)
        _state.update { if (it.error == text(R.string.error_timeout)) it.copy(error = null) else it }
    }

    fun login(login: String, password: String) {
        if (loginJob?.isActive == true) return
        loginJob = run {
            require(login.isNotBlank() && password.isNotBlank()) { text(R.string.enter_credentials) }
            val result = NativeBridge.decode<LoginResult>(
                "login",
                buildJsonObject { put("login", login.trim()); put("password", password) },
            )
            store.saveSecret(result.secret)
            store.saveProfile(result.user)
            homeBootstrapped = false
            _state.update { it.copy(user = result.user) }
            attempt { refreshAccountData(false) }
            attempt { preloadHistoryForHome(result.user.userId) }
        }
    }

    fun logout() = run {
        lateRestore?.cancel()
        cancelRequests()
        try {
            NativeBridge.call("logout")
        } finally {
            listings.clear()
            detailsCache.clear()
            detailsBackStack.clear()
            favoriteGroupsCurrent = false
            homeBootstrapped = false
            clearSavedNavigation()
            _state.value = AppState(restoring = false)
            store.saveSecret(null)
        }
    }

    fun selectTab(tab: Tab, isTv: Boolean) {
        cancelRequests()
        detailsBackStack.clear()
        discoveryReturnUrl = null
        val leaving = state.value
        listings[leaving.tab] = Listing(
            leaving.items,
            leaving.page,
            leaving.hasMoreItems,
            leaving.collectionPath,
            leaving.collectionTitle,
            pathReturnFocus,
        )
        val kept = listings[tab]?.takeIf { it.items.isNotEmpty() }
        pathReturnFocus = kept?.returnFocus
        _state.update {
            it.copy(
                tab = tab,
                details = null,
                collectionPath = kept?.collectionPath,
                collectionTitle = kept?.collectionTitle,
                items = kept?.items.orEmpty(),
                page = kept?.page ?: 1,
                hasMoreItems = kept?.hasMore ?: true,
                focusedUrl = null,
                error = null,
            )
        }
        persistNavigation()
        when (tab) {
            Tab.Catalog -> loadActiveCatalog(isTv, kept != null)
            Tab.Search -> {
                state.value.user?.userId?.let { userId ->
                    viewModelScope.launch { _state.update { it.copy(searchHistory = store.searchHistory(userId)) } }
                }
                if (kept == null) state.value.query.takeIf { it.isNotBlank() }?.let(::search)
            }
            Tab.Collections -> if (kept == null && state.value.collections.isEmpty()) loadCollections()
            Tab.Favorites -> if (kept == null) loadFavorites()
            Tab.History -> loadHistory()
            Tab.Notifications -> loadAccountData(true)
            Tab.Account -> loadAccountData(false)
        }
    }

    private fun loadActiveCatalog(isTv: Boolean, hasKeptItems: Boolean) {
        val view = state.value.catalogView
        if (isTv && view == CatalogView.Home) {
            loadHome()
        } else if (view == CatalogView.Home && state.value.homeSections.size < HOME_RAIL_COUNT) {
            loadHome()
        } else if (view == CatalogView.Browse && !hasKeptItems) {
            loadCatalog()
        }
    }

    fun setCatalogView(view: CatalogView) {
        if (state.value.catalogView == view) return
        _state.update { it.copy(catalogView = view, focusedUrl = null, error = null) }
        persistNavigation()
        if (view == CatalogView.Home) {
            if (state.value.homeSections.size < HOME_RAIL_COUNT) loadHome()
        } else if (state.value.items.isEmpty()) {
            loadCatalog()
        }
    }

    /** Preserves layout switches while keeping the user's chosen Catalog view intact. */
    fun layoutChanged(isTv: Boolean) {
        if (state.value.tab != Tab.Catalog) return
        if (isTv && state.value.catalogView == CatalogView.Home) {
            loadHome()
        } else if (!isTv && state.value.catalogView == CatalogView.Browse && state.value.items.isEmpty()) {
            loadCatalog()
        }
    }

    fun setCatalog(
        category: CatalogCategory = state.value.category,
        sort: String = state.value.sort,
        country: String? = state.value.country,
    ) {
        val normalizedCountry = country?.trim()?.takeIf { it.isNotEmpty() }
        _state.update {
            it.copy(
                catalogView = CatalogView.Browse,
                category = category,
                sort = sort,
                country = normalizedCountry,
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
                focusedUrl = null,
            )
        }
        persistNavigation()
        loadCatalog()
    }

    fun openCountryCatalog(countryCode: String) {
        val normalized = countryCode.trim().takeIf { it.isNotEmpty() } ?: return
        cancelRequests()
        detailsBackStack.clear()
        discoveryReturnUrl = null
        pathReturnFocus = null
        _state.update {
            it.copy(
                tab = Tab.Catalog,
                catalogView = CatalogView.Browse,
                category = CatalogCategory.All,
                country = normalized,
                collectionPath = null,
                collectionTitle = null,
                details = null,
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
                focusedUrl = null,
                error = null,
            )
        }
        persistNavigation()
        loadCatalog()
    }

    fun loadHome(force: Boolean = false) {
        if (!force && state.value.homeSections.size >= HOME_RAIL_COUNT) return
        contentJob?.cancel()
        contentJob = run {
            ensureHiddenCountriesSynced()
            val userId = state.value.user?.userId
            val shouldFetchHistory = (force || state.value.history.isEmpty()) && userId != null
            coroutineScope {
                val homeDeferred = async {
                    NativeBridge.decode<List<HomeSection>>("home")
                        .map { section -> section.copy(items = section.items.distinctBy { it.url }) }
                        .filter { it.items.isNotEmpty() }
                }
                val historyDeferred = if (shouldFetchHistory) {
                    async { attempt { fetchAndReconcileHistory(userId) } }
                } else {
                    null
                }
                val sections = homeDeferred.await()
                if (sections.isEmpty()) error(text(R.string.home_failed))
                val syncedHistory = historyDeferred?.await()
                if (state.value.tab == Tab.Catalog) {
                    _state.update {
                        it.copy(
                            homeSections = sections,
                            history = syncedHistory?.first ?: it.history,
                            historyProgress = syncedHistory?.second ?: it.historyProgress,
                        )
                    }
                }
            }
        }
    }

    fun loadCatalog(append: Boolean = false) {
        if (append && !state.value.hasMoreItems) return
        contentJob?.cancel()
        contentJob = run {
            ensureHiddenCountriesSynced()
            val category = state.value.category
            val sort = state.value.sort
            val country = state.value.country
            val page = if (append) state.value.page + 1 else 1
            val items = NativeBridge.decode<List<MediaItem>>(
                "catalog",
                buildJsonObject {
                    put("category", category.name)
                    put("filter", sort)
                    if (country != null) put("country", country)
                    put("page", page)
                },
            )
            if (
                state.value.tab == Tab.Catalog &&
                state.value.category == category &&
                state.value.sort == sort &&
                state.value.country == country
            ) {
                val combined = merged(state.value.items, items, append)
                val more = items.isNotEmpty() && (!append || combined.size > state.value.items.size)
                _state.update { it.copy(items = combined, page = page, hasMoreItems = more) }
            }
        }
    }

    private fun <T> merged(current: List<T>, page: List<T>, append: Boolean, key: (T) -> String): List<T> =
        (if (append) current + page else page).distinctBy(key)

    private fun merged(current: List<MediaItem>, page: List<MediaItem>, append: Boolean) =
        merged(current, page, append) { it.url }

    fun search(query: String, append: Boolean = false) {
        if (append && !state.value.hasMoreItems) return
        contentJob?.cancel()
        suggestJob?.cancel()
        if (query.isBlank()) {
            _state.update { it.copy(query = "", items = emptyList(), hasMoreItems = true) }
            persistNavigation()
            return
        }
        val normalized = query.trim()
        if (!append) {
            _state.update {
                it.copy(
                    query = normalized,
                    suggestions = emptyList(),
                    items = emptyList(),
                    page = 1,
                    hasMoreItems = true,
                    focusedUrl = null,
                )
            }
            persistNavigation()
        }
        contentJob = run {
            ensureHiddenCountriesSynced()
            val page = if (append) state.value.page + 1 else 1
            val items = NativeBridge.decode<List<MediaItem>>(
                "search",
                buildJsonObject { put("query", normalized); put("page", page) },
            )
            if (state.value.tab == Tab.Search && state.value.query == normalized) {
                val history = if (append) state.value.searchHistory
                else store.saveSearch(state.value.user?.userId ?: return@run, normalized)
                val combined = merged(state.value.items, items, append)
                val more = items.isNotEmpty() && (!append || combined.size > state.value.items.size)
                _state.update {
                    it.copy(
                        query = normalized,
                        searchHistory = history,
                        suggestions = emptyList(),
                        items = combined,
                        page = page,
                        hasMoreItems = more,
                    )
                }
            }
        }
    }

    fun clearSearchHistory() = viewModelScope.launch {
        state.value.user?.userId?.let { store.clearSearchHistory(it) }
        _state.update { it.copy(searchHistory = emptyList()) }
    }

    fun suggest(query: String) {
        suggestJob?.cancel()
        if (query.length < 2) {
            _state.update { it.copy(suggestions = emptyList()) }
            return
        }
        suggestJob = viewModelScope.launch {
            delay(SUGGEST_DEBOUNCE_MS)
            val values = attempt {
                NativeBridge.decode<List<String>>("search_suggestions", buildJsonObject { put("query", query.trim()) })
            }?.distinct() ?: return@launch
            if (state.value.tab == Tab.Search) _state.update { it.copy(suggestions = values) }
        }
    }

    fun loadCountries(force: Boolean = false) {
        if (!force && (state.value.countries.isNotEmpty() || state.value.countriesLoading)) return
        viewModelScope.launch {
            _state.update { it.copy(countriesLoading = true) }
            val loaded = attempt { NativeBridge.decode<List<Country>>("countries") }
            _state.update {
                it.copy(
                    countries = loaded ?: it.countries,
                    countriesLoading = false,
                )
            }
        }
    }

    fun loadSearchFilters() {
        if (state.value.searchFilters.isNotEmpty()) return
        filtersJob?.cancel()
        filtersJob = run {
            val filters = NativeBridge.decode<List<SearchFilter>>("search_filters")
                .distinctBy { "${it.name}:${it.path}" }
            _state.update { it.copy(searchFilters = filters) }
        }
    }

    fun loadCollections(append: Boolean = false) {
        if (append && !state.value.hasMoreCollections) return
        contentJob?.cancel()
        contentJob = run {
            val page = if (append) state.value.page + 1 else 1
            val values = NativeBridge.decode<List<CollectionItem>>("collections", buildJsonObject { put("page", page) })
            if (state.value.tab == Tab.Collections && state.value.collectionPath == null) {
                val combined = merged(state.value.collections, values, append) { c -> c.url }
                val more = values.isNotEmpty() && (!append || combined.size > state.value.collections.size)
                _state.update { it.copy(collections = combined, page = page, hasMoreCollections = more) }
            }
        }
    }

    fun openCollection(collection: CollectionItem) {
        openPath(collection.title, collection.url, returnFocus = collection.url)
    }

    fun openPath(title: String, path: String, returnFocus: String? = null) {
        contentJob?.cancel()
        pathReturnFocus = returnFocus
        discoveryReturnUrl = null
        _state.update {
            it.copy(
                collectionPath = path,
                collectionTitle = title,
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
                focusedUrl = null,
            )
        }
        persistNavigation()
        loadPath(path)
    }

    fun openDiscoveryPath(tab: Tab, title: String, path: String) {
        val leavingTab = state.value.tab
        if (leavingTab != tab) {
            val leaving = state.value
            listings[leavingTab] = Listing(
                leaving.items,
                leaving.page,
                leaving.hasMoreItems,
                leaving.collectionPath,
                leaving.collectionTitle,
                pathReturnFocus,
            )
        }
        // Keep the current title and its back stack intact so closing the listing returns cleanly.
        discoveryReturnUrl = state.value.details?.url
        clearTransientDetails(clearBackStack = false)
        pathReturnFocus = null
        _state.update {
            it.copy(
                tab = tab,
                collectionPath = path,
                collectionTitle = title,
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
                focusedUrl = null,
            )
        }
        persistNavigation()
        loadPath(path)
    }

    fun closeCollection() {
        contentJob?.cancel()
        val returnFocus = pathReturnFocus
        pathReturnFocus = null
        val returnUrl = discoveryReturnUrl
        discoveryReturnUrl = null
        _state.update {
            it.copy(
                collectionPath = null,
                collectionTitle = null,
                items = emptyList(),
                page = 1,
                hasMoreItems = true,
                focusedUrl = returnFocus,
            )
        }
        persistNavigation()
        if (returnUrl != null) {
            openDetails(returnUrl)
            return
        }
        when (state.value.tab) {
            Tab.Collections -> if (state.value.collections.isEmpty()) loadCollections()
            Tab.Search -> state.value.query.takeIf { it.isNotBlank() }?.let(::search)
            else -> Unit
        }
    }

    fun loadPath(path: String? = state.value.collectionPath, append: Boolean = false) {
        val selectedPath = path ?: return
        if (append && !state.value.hasMoreItems) return
        contentJob?.cancel()
        contentJob = run {
            ensureHiddenCountriesSynced()
            val page = if (append) state.value.page + 1 else 1
            val values = NativeBridge.decode<List<MediaItem>>(
                "path",
                buildJsonObject { put("path", selectedPath); put("page", page) },
            )
            if (state.value.collectionPath == selectedPath) {
                val combined = merged(state.value.items, values, append)
                val more = values.isNotEmpty() && (!append || combined.size > state.value.items.size)
                _state.update { it.copy(items = combined, page = page, hasMoreItems = more) }
            }
        }
    }

    fun loadAccountData(markRead: Boolean = state.value.tab == Tab.Notifications) {
        contentJob?.cancel()
        contentJob = run {
            refreshAccountData(markRead)
        }
    }

    private suspend fun refreshAccountData(markRead: Boolean) {
        val userId = state.value.user?.userId ?: return
        val data = NativeBridge.decode<AccountData>("account_data")
        if (state.value.user?.userId != userId) return
        val keys = data.notifications.flatMap { group -> group.items.map { "${it.url}|${it.info}" } }.toSet()
        val seen = store.seenNotifications(userId)
        val unread = keys.filterTo(HashSet()) { it !in seen }
        if (markRead) store.markNotificationsSeen(userId, keys)
        _state.update {
            it.copy(
                notifications = data.notifications,
                unreadNotificationKeys = if (markRead) unread else it.unreadNotificationKeys.ifEmpty { unread },
                premiumDays = data.premiumDays,
                notificationCount = if (markRead) 0 else unread.size,
            )
        }
    }

    fun loadFavorites(group: Long? = state.value.favoriteGroup, append: Boolean = false) {
        if (append && !state.value.hasMoreItems) return
        contentJob?.cancel()
        contentJob = run {
            val groups = if (append) state.value.favoriteGroups
            else NativeBridge.decode<List<FavoriteGroup>>("favorite_categories")
                .distinctBy { it.id ?: it.name }
            val selected = group ?: groups.firstOrNull()?.id
            val page = if (append) state.value.page + 1 else 1
            val items = NativeBridge.decode<List<MediaItem>>(
                "favorites",
                buildJsonObject { selected?.let { put("category_id", it) }; put("page", page) },
            )
            if (state.value.tab == Tab.Favorites) {
                if (!append) favoriteGroupsCurrent = true
                val combined = merged(state.value.items, items, append)
                val more = items.isNotEmpty() && (!append || combined.size > state.value.items.size)
                _state.update {
                    it.copy(
                        favoriteGroups = groups,
                        favoriteGroup = selected,
                        items = combined,
                        page = page,
                        hasMoreItems = more,
                    )
                }
            }
        }
    }

    fun loadHistory() {
        contentJob?.cancel()
        val userId = state.value.user?.userId
        contentJob = run {
            val (entries, progress) = fetchAndReconcileHistory(userId)
            if (state.value.user?.userId != userId) return@run
            if (state.value.tab == Tab.History) {
                _state.update { it.copy(history = entries, historyProgress = progress) }
            }
        }
    }

    private suspend fun fetchAndReconcileHistory(userId: String?): Pair<List<HistoryEntry>, Map<Long, ProgressSnapshot>> {
        val entries = NativeBridge.decode<HistoryResult>("history").entries.distinctBy { it.id }
        if (userId == null || state.value.user?.userId != userId) return entries to emptyMap()
        val activeIds = entries.mapNotNull { extractMediaId(it.url) }.toSet()
        store.reconcileMedia(userId, activeIds, System.currentTimeMillis() - HISTORY_RECONCILE_PROTECT_MS)
        return entries to store.latestProgressByMedia(userId)
    }

    fun openDetails(url: String, returnFocus: String? = null, forceRefresh: Boolean = false) {
        if (!forceRefresh && state.value.openingUrl == url) return
        detailsJob?.cancel()
        val previousUrl = state.value.details?.url
        if (previousUrl == null) {
            if (discoveryReturnUrl == null) detailsBackStack.clear()
            _state.update { it.copy(focusedUrl = returnFocus) }
        }
        val cached = if (!forceRefresh) detailsCache[url] else null
        if (cached != null) {
            if (previousUrl != null && previousUrl != url) detailsBackStack.addLast(previousUrl)
            detailsJob = viewModelScope.launch {
                applyLoadedDetails(cached.details, cached.episodesTranslatorId, fetchedGroups = null)
            }
            return
        }
        _state.update { it.copy(openingUrl = url) }
        pendingDetailsUrl = url.takeIf { previousUrl != null && previousUrl != url }
        detailsJob = run {
            try {
                loadDetails(url)
                if (previousUrl != null && previousUrl != url) detailsBackStack.addLast(previousUrl)
                persistNavigation()
            } finally {
                if (pendingDetailsUrl == url) pendingDetailsUrl = null
                _state.update { if (it.openingUrl == url) it.copy(openingUrl = null) else it }
            }
        }
    }

    private suspend fun loadDetails(url: String) = coroutineScope {
        val groups = if (favoriteGroupsCurrent) null else async {
            attempt { NativeBridge.decode<List<FavoriteGroup>>("favorite_categories") }
        }
        val details = NativeBridge.decode<MediaDetails>("details", buildJsonObject { put("url", url) })
        val episodesTranslatorId = details.translators.firstOrNull()?.id
        detailsCache[url] = CachedDetails(details, episodesTranslatorId)
        val fetchedGroups = groups?.await()?.distinctBy { it.id ?: it.name }
        if (fetchedGroups != null) favoriteGroupsCurrent = true
        applyLoadedDetails(details, episodesTranslatorId, fetchedGroups)
    }

    private suspend fun applyLoadedDetails(
        details: MediaDetails,
        episodesTranslatorId: Long?,
        fetchedGroups: List<FavoriteGroup>?,
    ) {
        val userId = state.value.user?.userId
        val resume = userId?.let { store.lastWatchedEpisode(it, details.id) }
        val progress = userId?.let { store.mediaProgress(it, details.id) }.orEmpty()
        _state.update {
            it.copy(
                details = details,
                mediaProgress = progress,
                favoriteGroups = fetchedGroups ?: it.favoriteGroups,
                resumeSeasonId = resume?.first,
                resumeEpisodeId = resume?.second,
                resumeTranslatorId = resume?.third,
                episodesTranslatorId = episodesTranslatorId,
            )
        }
        persistNavigation()
    }

    fun closeDetails() {
        if (detailsBackLoading) return
        if (pendingDetailsUrl != null) {
            pendingDetailsUrl = null
            detailsJob?.cancel()
            return
        }
        val previousUrl = detailsBackStack.removeLastOrNull()
        if (previousUrl != null) {
            detailsJob?.cancel()
            actorJob?.cancel()
            commentsJob?.cancel()
            trailerJob?.cancel()
            episodesJob?.cancel()
            playbackJob?.cancel()
            storyboardJob?.cancel()
            progressJob?.cancel()
            syncJob?.cancel()
            _state.update {
                it.copy(
                    actor = null,
                    comments = null,
                    trailerUrl = null,
                    detailAction = null,
                    preparedStream = null,
                    preparedTranslator = null,
                    stream = null,
                    playbackQuality = null,
                )
            }
            val cached = detailsCache[previousUrl]
            if (cached != null) {
                detailsJob = viewModelScope.launch {
                    applyLoadedDetails(cached.details, cached.episodesTranslatorId, fetchedGroups = null)
                }
                return
            }
            detailsBackLoading = true
            detailsJob = run {
                try {
                    loadDetails(previousUrl)
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (error: Exception) {
                    detailsBackStack.addLast(previousUrl)
                    throw error
                } finally {
                    detailsBackLoading = false
                }
            }
            return
        }
        clearTransientDetails(clearBackStack = true)
    }

    private fun clearTransientDetails(clearBackStack: Boolean) {
        pendingDetailsUrl = null
        detailsBackLoading = false
        if (clearBackStack) detailsBackStack.clear()
        detailsJob?.cancel()
        actorJob?.cancel()
        commentsJob?.cancel()
        trailerJob?.cancel()
        episodesJob?.cancel()
        playbackJob?.cancel()
        storyboardJob?.cancel()
        progressJob?.cancel()
        syncJob?.cancel()
        _state.update {
            it.copy(
                details = null,
                mediaProgress = emptyMap(),
                error = null,
                actor = null,
                comments = null,
                trailerUrl = null,
                detailAction = null,
                resumeSeasonId = null,
                resumeEpisodeId = null,
                resumeTranslatorId = null,
                episodesTranslatorId = null,
                preparedStream = null,
                preparedTranslator = null,
                stream = null,
                playbackQuality = null,
            )
        }
        persistNavigation()
    }

    fun openPlayerAction(action: DetailAction, positionMs: Long, durationMs: Long = 0L) {
        saveProgress(positionMs, durationMs)
        _state.update { it.copy(stream = null, playbackQuality = null, detailAction = action) }
    }

    fun consumeDetailAction() { _state.update { it.copy(detailAction = null) } }

    fun openActor(url: String) {
        actorJob?.cancel()
        actorJob = run {
            val actor = NativeBridge.decode<ActorDetails>("actor", buildJsonObject { put("url", url) })
            if (state.value.details != null) _state.update { it.copy(actor = actor) }
        }
    }

    fun closeActor() {
        actorJob?.cancel()
        _state.update { it.copy(actor = null) }
    }

    fun loadComments(page: Int = 1) {
        val details = state.value.details ?: return
        commentsJob?.cancel()
        commentsJob = run {
            val comments = NativeBridge.decode<CommentsPage>(
                "comments",
                buildJsonObject { put("post_id", details.id); put("page", page) },
            )
            if (state.value.details?.id == details.id) _state.update { it.copy(comments = comments) }
        }
    }

    fun closeComments() {
        commentsJob?.cancel()
        _state.update { it.copy(comments = null) }
    }

    fun likeComment(id: String) {
        val details = state.value.details ?: return
        val currentPage = state.value.comments ?: return
        val wasLiked = currentPage.items.firstOrNull { it.id == id }?.liked ?: return
        // Optimistically toggle like state, rolling back only this comment on failure.
        _state.update { current ->
            current.copy(
                comments = current.comments?.copy(
                    items = current.comments.items.map { item ->
                        if (item.id == id) item.copy(
                            liked = !wasLiked,
                            likes = (item.likes + if (wasLiked) -1 else 1).coerceAtLeast(0),
                        ) else item
                    },
                ),
            )
        }
        run {
            try {
                NativeBridge.call("like_comment", buildJsonObject { put("id", id) })
                val comments = NativeBridge.decode<CommentsPage>(
                    "comments",
                    buildJsonObject { put("post_id", details.id); put("page", currentPage.page) },
                )
                if (state.value.details?.url == details.url && state.value.comments != null) {
                    _state.update { it.copy(comments = comments) }
                }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                _state.update { current ->
                    current.copy(
                        comments = current.comments?.copy(
                            items = current.comments.items.map { item ->
                                if (item.id == id && item.liked != wasLiked) item.copy(
                                    liked = wasLiked,
                                    likes = (item.likes + if (wasLiked) 1 else -1).coerceAtLeast(0),
                                ) else item
                            },
                        ),
                    )
                }
                throw error
            }
        }
    }

    fun rate(rating: Int) {
        val details = state.value.details ?: return
        run {
            NativeBridge.call("rate", buildJsonObject { put("post_id", details.id); put("rating", rating) })
            detailsCache.remove(details.url)
            if (state.value.details?.url == details.url) loadDetails(details.url)
        }
    }

    fun loadTrailer() {
        val details = state.value.details ?: return
        trailerJob?.cancel()
        trailerJob = run {
            val url = NativeBridge.decode<String?>("trailer", buildJsonObject { put("post_id", details.id) })
            if (url == null) notify(text(R.string.no_streams))
            if (state.value.details?.id == details.id) _state.update { it.copy(trailerUrl = url) }
        }
    }

    fun clearTrailer() {
        trailerJob?.cancel()
        _state.update { it.copy(trailerUrl = null) }
    }

    fun toggleSchedule(item: ScheduleItem) {
        if (item.id.isBlank()) return
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        run {
            NativeBridge.call("toggle_schedule_watched", buildJsonObject { put("id", item.id) })
            detailsCache.remove(details.url)
            if (state.value.user?.userId == userId && state.value.details?.url == details.url) {
                loadDetails(details.url)
            }
        }
    }

    fun loadEpisodes(translator: Translator) {
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        episodesJob?.cancel()
        episodesJob = run {
            val seasons = NativeBridge.decode<List<Season>>(
                "episodes",
                buildJsonObject {
                    put("post_id", details.id)
                    put("translator_id", translator.id)
                    put("schedules", NativeBridge.json.encodeToJsonElement(details.schedules))
                },
            )
            if (state.value.user?.userId == userId && state.value.details?.url == details.url) {
                val updated = state.value.details?.copy(seasons = seasons)
                if (updated != null) detailsCache[details.url] = CachedDetails(updated, translator.id)
                _state.update { it.copy(details = updated, episodesTranslatorId = translator.id) }
            }
        }
    }

    fun toggleFavorite(groupId: Long, favorite: Boolean) {
        val details = state.value.details ?: return
        _state.update { current ->
            current.copy(
                details = current.details?.let { active ->
                    val nextIds = if (favorite) (active.favoriteCategoryIds + groupId).distinct()
                    else active.favoriteCategoryIds - groupId
                    active.copy(favoriteCategoryIds = nextIds)
                },
            )
        }
        run {
            try {
                val confirmed = NativeBridge.decode<MediaDetails?>(
                    "set_favorite",
                    buildJsonObject {
                        put("url", details.url)
                        put("post_id", details.id)
                        put("category_id", groupId)
                        put("favorite", favorite)
                    },
                )
                favoriteGroupsCurrent = false
                listings.remove(Tab.Favorites)
                if (state.value.tab == Tab.Favorites) loadFavorites()
                if (confirmed != null) {
                    val confirmedEpisodesTranslatorId = confirmed.translators.firstOrNull()?.id
                    detailsCache[details.url] = CachedDetails(confirmed, confirmedEpisodesTranslatorId)
                    val groups = attempt { NativeBridge.decode<List<FavoriteGroup>>("favorite_categories") }
                        ?.distinctBy { it.id ?: it.name }
                    if (groups != null) favoriteGroupsCurrent = true
                    if (state.value.details?.url == details.url) {
                        _state.update {
                            it.copy(
                                details = confirmed,
                                episodesTranslatorId = confirmedEpisodesTranslatorId,
                                favoriteGroups = groups ?: it.favoriteGroups,
                            )
                        }
                    }
                } else if (state.value.details?.url == details.url) {
                    detailsCache.remove(details.url)
                    loadDetails(details.url)
                }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                if (state.value.details?.url == details.url) {
                    _state.update { current ->
                        current.copy(
                            details = current.details?.let { active ->
                                val reverted = if (favorite) active.favoriteCategoryIds - groupId
                                else (active.favoriteCategoryIds + groupId).distinct()
                                active.copy(favoriteCategoryIds = reverted)
                            },
                        )
                    }
                }
                throw error
            }
        }
    }

    private suspend fun fetchStream(
        details: MediaDetails,
        translator: Translator,
        season: Long?,
        episode: Long?,
        includeStoryboard: Boolean = false,
    ): StreamBundle {
        val fields = buildJsonObject {
            put("post_id", details.id)
            put("include_storyboard", includeStoryboard)
            if (season == null || episode == null) {
                put("translator", NativeBridge.json.encodeToJsonElement(Translator.serializer(), translator))
            } else {
                put("translator_id", translator.id)
                put("season", season)
                put("episode", episode)
            }
        }
        val type = if (season == null || episode == null) "movie_stream" else "episode_stream"
        return NativeBridge.decode(type, fields)
    }

    /** Lazily loads seek preview thumbnails after playback has already started. */
    private fun loadStoryboardInBackground(bundle: StreamBundle) {
        storyboardJob?.cancel()
        val url = bundle.storyboardUrl?.takeIf { it.isNotBlank() && bundle.storyboard.isEmpty() } ?: return
        storyboardJob = viewModelScope.launch {
            val cues = attempt {
                NativeBridge.decode<List<StoryboardCue>>("storyboard", buildJsonObject { put("url", url) })
            }.orEmpty()
            if (cues.isEmpty()) return@launch
            _state.update { current ->
                val active = current.stream ?: return@update current
                if (active.id == bundle.id && active.season == bundle.season && active.episode == bundle.episode) {
                    current.copy(stream = active.copy(storyboard = cues))
                } else {
                    current
                }
            }
        }
    }

    fun preparePlayback(translator: Translator, season: Long? = null, episode: Long? = null) {
        val userId = state.value.user?.userId ?: return
        playbackJob?.cancel()
        _state.update { it.copy(preparedStream = null, preparedTranslator = null, playbackQuality = null) }
        playbackJob = run(isPlayback = true) {
            val details = state.value.details ?: return@run
            val stream = fetchStream(details, translator, season, episode, includeStoryboard = false)
            if (state.value.user?.userId == userId && state.value.details?.url == details.url) {
                _state.update { it.copy(preparedStream = stream, preparedTranslator = translator) }
            }
        }
    }

    fun startPlayback(
        translator: Translator,
        preferredQuality: String?,
        qualityMode: QualityMode,
        season: Long? = null,
        episode: Long? = null,
    ) {
        val userId = state.value.user?.userId ?: return
        playbackJob?.cancel()
        playbackJob = run(isPlayback = true) {
            val details = state.value.details ?: return@run
            val prepared = state.value.preparedStream?.takeIf {
                (state.value.preparedTranslator == null || state.value.preparedTranslator == translator) &&
                    it.translatorId == translator.id &&
                    it.season == season &&
                    it.episode == episode
            }
            val stream = prepared ?: fetchStream(details, translator, season, episode, includeStoryboard = false)
            val selected = selectStream(stream, qualityMode, preferredQuality)
            if (selected == null) {
                notify(text(R.string.quality_unavailable))
                return@run
            }
            if (state.value.user?.userId == userId && state.value.details?.url == details.url) {
                val positionMs = store.progress(progressKey(userId, details.id, stream))
                _playbackPositionMs.value = positionMs
                _state.update {
                    it.copy(
                        preparedStream = null,
                        preparedTranslator = null,
                        stream = stream,
                        playbackQuality = selected.quality,
                        playbackPositionMs = positionMs,
                    )
                }
                loadStoryboardInBackground(stream)
            }
        }
    }

    fun cancelPlaybackPreparation() {
        playbackJob?.cancel()
        _state.update { it.copy(preparedStream = null, preparedTranslator = null, playbackQuality = null) }
    }

    fun playbackStarted(onResult: (Boolean) -> Unit) {
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        val stream = state.value.stream ?: return
        syncJob?.cancel()
        syncJob = behindPlayback {
            try {
                rememberLastPlayed(userId, details.id, stream.season, stream.episode, stream.translatorId)
                NativeBridge.call(
                    "save_watch",
                    buildJsonObject {
                        put("post_id", details.id)
                        put("translator_id", stream.translatorId)
                        stream.season?.let { put("season", it) }
                        stream.episode?.let { put("episode", it) }
                    },
                )
                if (state.value.user?.userId == userId) onResult(true)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (_: Exception) {
                onResult(false)
            }
        }
    }

    fun saveProgress(positionMs: Long, durationMs: Long = 0L) {
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        val stream = state.value.stream ?: return
        val key = progressKey(userId, details.id, stream)
        _playbackPositionMs.value = positionMs
        progressJob?.cancel()
        progressJob = viewModelScope.launch { store.saveProgress(key, positionMs, durationMs) }
    }

    fun playbackCompleted() {
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        val stream = state.value.stream ?: return
        completionJob?.cancel()
        completionJob = behindPlayback {
            if (state.value.user?.userId != userId) return@behindPlayback
            store.clearProgress(progressKey(userId, details.id, stream))
            if (state.value.tab == Tab.History) refreshHistory()
        }
    }

    private suspend fun rememberLastPlayed(
        userId: String,
        postId: Long,
        season: Long?,
        episode: Long?,
        translatorId: Long,
    ) {
        store.saveLastEpisode(userId, postId, season, episode, translatorId)
        if (state.value.details?.id == postId) {
            _state.update {
                it.copy(
                    resumeSeasonId = season,
                    resumeEpisodeId = episode,
                    resumeTranslatorId = translatorId,
                )
            }
        }
    }

    private fun adjacentEpisode(details: MediaDetails, stream: StreamBundle, offset: Int): Pair<Long, Long>? {
        val episodes = details.seasons.flatMap { season -> season.episodes.map { season.id to it.id } }
        val index = episodes.indexOfFirst { (seasonId, episode) -> seasonId == stream.season && episode == stream.episode }
        return if (index >= 0) episodes.getOrNull(index + offset) else null
    }

    fun hasAdjacentEpisode(offset: Int): Boolean {
        val details = state.value.details ?: return false
        val stream = state.value.stream ?: return false
        return adjacentEpisode(details, stream, offset) != null
    }

    fun previousEpisode(completed: Boolean, qualityMode: QualityMode = QualityMode.Max) =
        playAdjacentEpisode(-1, completed, qualityMode)

    fun nextEpisode(completed: Boolean, qualityMode: QualityMode = QualityMode.Max) =
        playAdjacentEpisode(1, completed, qualityMode)

    fun selectPlaybackQuality(quality: String, fallback: Boolean = false) {
        _state.update { it.copy(playbackQuality = quality) }
        if (fallback) notify(getApplication<Application>().getString(R.string.quality_fallback, quality))
    }

    fun playEpisode(
        season: Long,
        episode: Long,
        completed: Boolean = false,
        qualityMode: QualityMode = QualityMode.Max,
    ) {
        switchEpisode(season, episode, completed, qualityMode)
    }

    private fun playAdjacentEpisode(offset: Int, completed: Boolean, qualityMode: QualityMode) {
        val details = state.value.details ?: return
        val current = state.value.stream ?: return
        val (season, episode) = adjacentEpisode(details, current, offset) ?: return
        switchEpisode(season, episode, completed, qualityMode)
    }

    private fun switchEpisode(season: Long, episode: Long, completed: Boolean, qualityMode: QualityMode) {
        val userId = state.value.user?.userId ?: return
        val details = state.value.details ?: return
        val current = state.value.stream ?: return
        val translator = details.translators.firstOrNull { it.id == current.translatorId }
            ?: Translator(id = current.translatorId, name = "", premium = false).takeIf { current.translatorId > 0L }
            ?: return
        playbackJob?.cancel()
        playbackJob = run(isPlayback = true) {
            if (completed) store.clearProgress(progressKey(userId, details.id, current))
            val next = fetchStream(details, translator, season, episode, includeStoryboard = false)
            if (state.value.user?.userId != userId || state.value.details?.url != details.url || state.value.stream != current) {
                return@run
            }
            val selected = selectStream(next, qualityMode, state.value.playbackQuality)
            if (selected == null) {
                notify(text(R.string.quality_unavailable))
            } else {
                val positionMs = store.progress(progressKey(userId, details.id, next))
                _playbackPositionMs.value = positionMs
                _state.update {
                    it.copy(
                        stream = next,
                        playbackQuality = selected.quality,
                        playbackPositionMs = positionMs,
                    )
                }
                loadStoryboardInBackground(next)
            }
        }
    }

    fun closePlayer(completed: Boolean, positionMs: Long, durationMs: Long = 0L) {
        playbackJob?.cancel()
        storyboardJob?.cancel()
        val details = state.value.details
        val stream = state.value.stream
        val userId = state.value.user?.userId
        progressJob?.cancel()
        _state.update { it.copy(stream = null, playbackQuality = null, error = null) }
        if (details == null || stream == null || userId == null) return
        behindPlayback {
            if (state.value.user?.userId != userId) return@behindPlayback
            if (completed) {
                store.clearProgress(progressKey(userId, details.id, stream))
                adjacentEpisode(details, stream, 1)?.let { (season, episode) ->
                    rememberLastPlayed(userId, details.id, season, episode, stream.translatorId)
                }
            } else {
                store.saveProgress(progressKey(userId, details.id, stream), positionMs, durationMs)
            }
            val updatedProgress = store.mediaProgress(userId, details.id)
            if (state.value.details?.id == details.id) {
                _state.update { it.copy(mediaProgress = updatedProgress) }
            }
            if (state.value.tab == Tab.History || state.value.catalogView == CatalogView.Home) refreshHistory()
        }
    }

    private fun refreshHistory() {
        contentJob?.cancel()
        contentJob = viewModelScope.launch {
            attempt {
                val userId = state.value.user?.userId ?: return@launch
                val (entries, progress) = fetchAndReconcileHistory(userId)
                if (state.value.user?.userId != userId) return@launch
                _state.update { it.copy(history = entries, historyProgress = progress) }
            }
        }
    }

    private fun progressKey(userId: String, mediaId: Long, stream: StreamBundle) =
        "$userId:$mediaId:${stream.season ?: 0}:${stream.episode ?: 0}"

    private fun cancelRequests() {
        contentJob?.cancel()
        suggestJob?.cancel()
        filtersJob?.cancel()
        detailsJob?.cancel()
        actorJob?.cancel()
        commentsJob?.cancel()
        trailerJob?.cancel()
        episodesJob?.cancel()
        playbackJob?.cancel()
        storyboardJob?.cancel()
        progressJob?.cancel()
        syncJob?.cancel()
        completionJob?.cancel()
    }

    fun toggleHistory(entry: HistoryEntry) {
        val userId = state.value.user?.userId ?: return
        if (!pendingHistoryToggles.add(entry.id)) return
        val watched = !entry.watched
        run {
            try {
                NativeBridge.call("set_history_watched", buildJsonObject { put("id", entry.id); put("watched", watched) })
                if (state.value.user?.userId == userId) {
                    _state.update { current ->
                        current.copy(history = current.history.map { if (it.id == entry.id) it.copy(watched = watched) else it })
                    }
                }
            } finally {
                pendingHistoryToggles.remove(entry.id)
            }
        }
    }

    fun removeHistory(entry: HistoryEntry) {
        val userId = state.value.user?.userId ?: return
        if (!pendingHistoryRemovals.add(entry.id)) return
        val knownMediaId = extractMediaId(entry.url)
        run {
            try {
                val removed = NativeBridge.decode<RemovedHistory>(
                    "remove_history",
                    buildJsonObject {
                        put("id", entry.id)
                        knownMediaId?.let { put("media_id", it) }
                    },
                )
                if (state.value.user?.userId != userId) return@run
                store.clearProgressForMedia(userId, removed.mediaId)
                val progress = store.latestProgressByMedia(userId)
                _state.update { current ->
                    current.copy(
                        history = current.history.filterNot { it.id == entry.id },
                        historyProgress = progress,
                    )
                }
            } finally {
                pendingHistoryRemovals.remove(entry.id)
            }
        }
    }

    private fun notify(text: String) {
        _effects.trySend(AppEffect.Message(text))
    }

    private fun text(id: Int): String = getApplication<Application>().getString(id)

    fun clearError() { _state.update { it.copy(error = null) } }

    fun currentAppVersion(): String {
        val app = getApplication<Application>()
        return runCatching { app.packageManager.getPackageInfo(app.packageName, 0).versionName }
            .getOrNull()
            .orEmpty()
    }

    fun maybeAutoCheckForUpdates(enabled: Boolean, lastCheckMs: Long, skippedVersion: String) {
        if (!enabled || autoUpdateChecked) return
        if (!shouldAutoCheck(enabled, System.currentTimeMillis(), lastCheckMs)) return
        autoUpdateChecked = true
        checkForUpdates(manual = false, skippedVersion = skippedVersion)
    }

    fun checkForUpdates(manual: Boolean, skippedVersion: String = "") {
        if (_updateState.value is UpdateState.Downloading) return
        if (updateCheckJob?.isActive == true) return
        updateCheckJob = viewModelScope.launch {
            _updateState.value = UpdateState.Checking(manual)
            val outcome = updater.checkLatest(currentAppVersion())
            when (outcome) {
                is UpdateCheckOutcome.Available -> {
                    getApplication<Application>().save(Keys.LAST_UPDATE_CHECK_MS, System.currentTimeMillis())
                    if (!manual && outcome.release.version == skippedVersion) {
                        _updateState.value = UpdateState.Idle
                    } else {
                        _updateState.value = UpdateState.Available(outcome.release)
                    }
                }
                UpdateCheckOutcome.UpToDate -> {
                    getApplication<Application>().save(Keys.LAST_UPDATE_CHECK_MS, System.currentTimeMillis())
                    if (manual) {
                        _updateState.value = UpdateState.UpToDate
                        _effects.trySend(AppEffect.Message(text(R.string.update_up_to_date)))
                    } else {
                        _updateState.value = UpdateState.Idle
                    }
                }
                is UpdateCheckOutcome.Failed -> {
                    _updateState.value = if (manual) UpdateState.Failed(outcome.message) else UpdateState.Idle
                }
            }
        }
    }

    internal fun downloadUpdate(release: UpdateRelease) {
        updateDownloadJob?.cancel()
        updateDownloadJob = viewModelScope.launch {
            _updateState.value = UpdateState.Downloading(release, 0L, release.apkSizeBytes)
            try {
                val app = getApplication<Application>()
                val apkFile = updater.downloadAndVerify(
                    release = release,
                    cacheDir = app.cacheDir,
                    onProgress = { downloaded, total ->
                        _updateState.value = UpdateState.Downloading(release, downloaded, total)
                    },
                    onVerifying = {
                        val current = _updateState.value as? UpdateState.Downloading
                        _updateState.value = UpdateState.Downloading(
                            release = release,
                            downloadedBytes = current?.downloadedBytes ?: release.apkSizeBytes,
                            totalBytes = current?.totalBytes ?: release.apkSizeBytes,
                            verifying = true,
                        )
                    },
                )
                _updateState.value = if (canInstallPackages(app)) {
                    UpdateState.ReadyToInstall(release, apkFile)
                } else {
                    UpdateState.NeedsPermission(release, apkFile)
                }
            } catch (cancelled: CancellationException) {
                _updateState.value = UpdateState.Idle
                throw cancelled
            } catch (_: ChecksumMismatchException) {
                _updateState.value = UpdateState.Failed(text(R.string.update_checksum_failed), release)
            } catch (_: MissingChecksumException) {
                _updateState.value = UpdateState.Failed(text(R.string.update_missing_checksum), release)
            } catch (error: Exception) {
                _updateState.value = UpdateState.Failed(
                    error.message ?: text(R.string.operation_failed),
                    release,
                )
            }
        }
    }

    fun cancelUpdateDownload() {
        updateDownloadJob?.cancel()
        updateDownloadJob = null
        _updateState.value = UpdateState.Idle
    }

    fun skipUpdateVersion(version: String) {
        saveSetting(Keys.SKIPPED_UPDATE_VERSION, version)
        _updateState.value = UpdateState.Idle
    }

    fun dismissUpdate() {
        if (_updateState.value !is UpdateState.Downloading) {
            _updateState.value = UpdateState.Idle
        }
    }

    internal fun markUpdateNeedsPermission(release: UpdateRelease, apkFile: File) {
        _updateState.value = UpdateState.NeedsPermission(release, apkFile)
    }

    internal fun markUpdateReadyToInstall(release: UpdateRelease, apkFile: File) {
        _updateState.value = UpdateState.ReadyToInstall(release, apkFile)
    }

    internal fun markUpdateInstallFailed(message: String, release: UpdateRelease) {
        _updateState.value = UpdateState.Failed(message, release)
    }

    fun retry(isTv: Boolean) {
        clearError()
        state.value.collectionPath?.let {
            loadPath(it)
            return
        }
        when (state.value.tab) {
            Tab.Catalog -> if (state.value.catalogView == CatalogView.Home) loadHome(force = true) else loadCatalog()
            Tab.Collections -> loadCollections()
            Tab.Favorites -> loadFavorites()
            Tab.History -> loadHistory()
            Tab.Notifications, Tab.Account -> loadAccountData(markRead = state.value.tab == Tab.Notifications)
            Tab.Search -> {
                state.value.query.takeIf { it.isNotBlank() }?.let(::search)
                if (state.value.searchFilters.isEmpty()) loadSearchFilters()
            }
        }
    }
}

private fun restoredInitialState(savedState: SavedStateHandle): AppState {
    val tab = savedState.get<String>(KEY_TAB)
        ?.let { runCatching { Tab.valueOf(it) }.getOrNull() }
        ?: Tab.Catalog
    val catalogView = savedState.get<String>(KEY_CATALOG_VIEW)
        ?.let { runCatching { CatalogView.valueOf(it) }.getOrNull() }
        ?: CatalogView.Browse
    val category = savedState.get<String>(KEY_CATEGORY)
        ?.let { runCatching { CatalogCategory.valueOf(it) }.getOrNull() }
        ?: CatalogCategory.All
    return AppState(
        tab = tab,
        catalogView = catalogView,
        category = category,
        sort = savedState.get<String>(KEY_SORT) ?: "popular",
        country = savedState.get<String>(KEY_COUNTRY),
        query = savedState.get<String>(KEY_QUERY) ?: "",
        collectionPath = savedState.get<String>(KEY_COLLECTION_PATH),
        collectionTitle = savedState.get<String>(KEY_COLLECTION_TITLE),
    )
}

private suspend inline fun <T> attempt(block: () -> T): T? = try {
    block()
} catch (cancelled: CancellationException) {
    throw cancelled
} catch (_: Exception) {
    null
}

private class Listing(
    val items: List<MediaItem>,
    val page: Int,
    val hasMore: Boolean,
    val collectionPath: String?,
    val collectionTitle: String?,
    val returnFocus: String?,
)
