@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalAnimationApi::class,
    ExperimentalMaterial3WindowSizeClassApi::class,
    ExperimentalComposeUiApi::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app.search

import android.content.Intent
import android.speech.RecognizerIntent
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.ExperimentalAnimationApi
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.CollectionsBookmark
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.SelectableChipScale
import org.movo.app.R
import org.movo.app.catalog.MediaGrid
import org.movo.app.catalog.PathHeader
import org.movo.app.core.AppState
import org.movo.app.core.MovoViewModel
import org.movo.app.core.SearchFilter
import org.movo.app.core.Tab
import org.movo.app.ui.AdaptiveModal
import org.movo.app.ui.ChoiceRow
import org.movo.app.ui.MovoChoiceChip
import org.movo.app.ui.SingleCountryPickerModal
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.TvAssistChip
import org.movo.app.ui.TvButton
import org.movo.app.ui.TvFilterChip
import org.movo.app.ui.TvIconButton
import org.movo.app.ui.searchEmptyHint
import org.movo.app.ui.searchEmptyIcon
import org.movo.app.ui.searchEmptyTitle
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvFocusMemory
import org.movo.app.ui.tvTextFieldDpadEscape
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.Text as TvText

@Composable
internal fun SearchScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
    var query by rememberSaveable { mutableStateOf(state.query) }
    var showFilters by remember { mutableStateOf(false) }
    var showCountryPicker by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val voiceIntent = remember {
        Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
    }
    val voiceAvailable = remember(context) { voiceIntent.resolveActivity(context.packageManager) != null }
    val keyboard = LocalSoftwareKeyboardController.current

    fun search(value: String) {
        query = value
        keyboard?.hide()
        model.search(value)
    }

    val voice = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        result.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.firstOrNull()?.let(::search)
    }
    LaunchedEffect(state.query) {
        if (state.query.isNotEmpty()) query = state.query
    }

    val openFilters = {
        showFilters = true
        if (state.searchFilters.isEmpty()) model.loadSearchFilters()
    }
    val openCountryPicker = {
        showCountryPicker = true
        model.loadCountries()
    }

    if (state.collectionPath != null) {
        Column(Modifier.fillMaxSize()) {
            PathHeader(state.collectionTitle.orEmpty(), isTv, model::closeCollection)
            key(state.collectionPath) {
                MediaGrid(
                    items = state.items,
                    isTv = isTv,
                    loading = state.loading,
                    hasMore = state.hasMoreItems,
                    focusedUrl = state.focusedUrl,
                    open = { url -> model.openDetails(url, url) },
                    emptyTitle = stringResource(R.string.collection_empty),
                    emptyIcon = Icons.Default.CollectionsBookmark,
                    topPadding = 12.dp,
                    reselectTab = Tab.Search,
                    loadMore = { model.loadPath(append = true) },
                )
            }
        }
        BackHandler { model.closeCollection() }
        return
    }
    if (isTv) {
        TvSearchContent(
            state = state,
            query = query,
            updateQuery = { value -> query = value; model.suggest(value) },
            voiceAvailable = voiceAvailable,
            launchVoice = { runCatching { voice.launch(voiceIntent) } },
            search = { search(query) },
            chooseHistory = ::search,
            clearHistory = model::clearSearchHistory,
            openFilters = openFilters,
            openCountryPicker = openCountryPicker,
            open = { url -> model.openDetails(url, url) },
            loadMore = { model.search(state.query, true) },
        )
        if (showFilters) {
            SearchFiltersModal(
                filters = state.searchFilters,
                loading = state.loading,
                isTv = true,
                dismiss = { showFilters = false },
            ) { title, path ->
                showFilters = false
                model.openPath(title, path)
            }
        }
        if (showCountryPicker) {
            SingleCountryPickerModal(
                title = stringResource(R.string.browse_by_country),
                countries = state.countries,
                loading = state.countriesLoading,
                selectedCode = state.country,
                allowAll = false,
                isTv = true,
                onRetry = { model.loadCountries(force = true) },
                onSelect = { code -> if (code != null) model.openCountryCatalog(code) },
                dismiss = { showCountryPicker = false },
            )
        }
        return
    }
    Column(Modifier.fillMaxSize().padding(top = 12.dp)) {
        OutlinedTextField(
            value = query,
            onValueChange = { value ->
                query = value
                if (value.isBlank()) model.search("") else model.suggest(value)
            },
            modifier = Modifier
                .widthIn(max = 720.dp)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = 12.dp),
            label = { Text(stringResource(R.string.search_hint)) },
            trailingIcon = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (query.isNotEmpty()) {
                        IconButton({ query = ""; model.search("") }) {
                            Icon(Icons.Default.Clear, stringResource(R.string.clear_search))
                        }
                    }
                    if (voiceAvailable) {
                        IconButton({ runCatching { voice.launch(voiceIntent) } }) {
                            Icon(Icons.Default.Mic, stringResource(R.string.voice_search))
                        }
                    }
                    IconButton({ search(query) }, enabled = query.isNotBlank()) {
                        Icon(Icons.Default.Search, stringResource(R.string.search))
                    }
                }
            },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = { if (query.isNotBlank()) search(query) }),
        )
        val distinctSuggestions = remember(state.suggestions) { state.suggestions.distinct() }
        if (distinctSuggestions.isNotEmpty()) {
            LazyRow(
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(distinctSuggestions, key = { it }) { suggestion ->
                    SuggestionChip(onClick = { search(suggestion) }, label = { Text(suggestion) })
                }
            }
        }
        val distinctHistory = remember(state.searchHistory) { state.searchHistory.distinct() }
        if (query.isBlank() && distinctHistory.isNotEmpty()) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(stringResource(R.string.recent_searches), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f).sectionHeading())
                TextButton(model::clearSearchHistory) { Text(stringResource(R.string.clear)) }
            }
            LazyRow(contentPadding = PaddingValues(horizontal = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(distinctHistory, key = { it }) { value ->
                    AssistChip(onClick = { search(value) }, label = { Text(value) }, leadingIcon = { Icon(Icons.Default.History, null) })
                }
            }
        }
        Row(
            Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            FilledTonalButton(openFilters) {
                Icon(Icons.Default.Tune, null, Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text(stringResource(R.string.advanced_search))
            }
            FilledTonalButton(openCountryPicker) {
                Icon(Icons.Default.Public, null, Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text(stringResource(R.string.browse_by_country))
            }
        }
        key(state.query) {
            MediaGrid(
                items = state.items,
                isTv = false,
                loading = state.loading && state.query.isNotBlank(),
                hasMore = state.hasMoreItems,
                focusedUrl = state.focusedUrl,
                open = { url -> model.openDetails(url, url) },
                emptyTitle = searchEmptyTitle(state.query),
                emptyHint = searchEmptyHint(state.query),
                emptyIcon = searchEmptyIcon(state.query),
                topPadding = 8.dp,
                reselectTab = Tab.Search,
                loadMore = { model.search(state.query, true) },
            )
        }
    }
    if (showFilters) {
        SearchFiltersModal(
            filters = state.searchFilters,
            loading = state.loading,
            isTv = false,
            dismiss = { showFilters = false },
        ) { title, path ->
            showFilters = false
            model.openPath(title, path)
        }
    }
    if (showCountryPicker) {
        SingleCountryPickerModal(
            title = stringResource(R.string.browse_by_country),
            countries = state.countries,
            loading = state.countriesLoading,
            selectedCode = state.country,
            allowAll = false,
            isTv = false,
            onRetry = { model.loadCountries(force = true) },
            onSelect = { code -> if (code != null) model.openCountryCatalog(code) },
            dismiss = { showCountryPicker = false },
        )
    }
}

@Composable
internal fun TvSearchContent(
    state: AppState,
    query: String,
    updateQuery: (String) -> Unit,
    voiceAvailable: Boolean,
    launchVoice: () -> Unit,
    search: () -> Unit,
    chooseHistory: (String) -> Unit,
    clearHistory: () -> Unit,
    openFilters: () -> Unit,
    openCountryPicker: () -> Unit = {},
    open: (String) -> Unit,
    loadMore: () -> Unit,
) {
    val focusManager = LocalFocusManager.current
    Column(
        Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Row(
            Modifier
                .fillMaxWidth()
                .padding(start = TV_OVERSCAN_HORIZONTAL, end = TV_OVERSCAN_HORIZONTAL, top = TV_OVERSCAN_VERTICAL)
                .focusRestorer()
                .focusGroup(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = query,
                onValueChange = updateQuery,
                modifier = Modifier
                    .weight(1f)
                    .tvTextFieldDpadEscape(isTv = true, focusManager = focusManager, escapeHorizontal = query.isEmpty())
                    .tvFocusMemory("search:field")
                    .testTag("tv-search-field"),
                label = { Text(stringResource(R.string.search_hint)) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { if (query.isNotBlank()) search() }),
            )
            TvIconButton(
                onClick = launchVoice,
                modifier = Modifier.tvFocusMemory("search:voice").testTag("tv-search-voice"),
                enabled = voiceAvailable,
            ) { TvIcon(Icons.Default.Mic, stringResource(R.string.voice_search)) }
            TvIconButton(
                onClick = search,
                modifier = Modifier.tvFocusMemory("search:submit").testTag("tv-search-submit"),
                enabled = query.isNotBlank(),
            ) { TvIcon(Icons.Default.Search, stringResource(R.string.search)) }
        }
        val distinctSuggestions = remember(state.suggestions) { state.suggestions.distinct() }
        if (distinctSuggestions.isNotEmpty()) {
            LazyRow(
                contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.focusRestorer().focusGroup(),
            ) {
                items(distinctSuggestions, key = { it }) { suggestion ->
                    TvAssistChip(
                        onClick = { chooseHistory(suggestion) },
                        modifier = Modifier.tvFocusMemory("search:suggestion:$suggestion"),
                    ) { TvText(suggestion) }
                }
            }
        }
        val distinctHistory = remember(state.searchHistory) { state.searchHistory.distinct() }
        if (query.isBlank() && distinctHistory.isNotEmpty()) {
            Row(
                Modifier.fillMaxWidth().padding(horizontal = TV_OVERSCAN_HORIZONTAL),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    stringResource(R.string.recent_searches),
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.weight(1f).sectionHeading(),
                )
                TvButton(
                    onClick = clearHistory,
                    modifier = Modifier.tvFocusMemory("search:clear"),
                ) { TvText(stringResource(R.string.clear)) }
            }
            LazyRow(
                contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.focusRestorer().focusGroup(),
            ) {
                items(distinctHistory, key = { it }) { value ->
                    TvAssistChip(
                        onClick = { chooseHistory(value) },
                        modifier = Modifier.tvFocusMemory("search:history:$value"),
                        leadingIcon = { TvIcon(Icons.Default.History, null) },
                    ) { TvText(value) }
                }
            }
        }
        Row(
            Modifier.padding(horizontal = TV_OVERSCAN_HORIZONTAL).focusRestorer().focusGroup(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            TvButton(
                onClick = openFilters,
                modifier = Modifier.tvFocusMemory("search:filters").testTag("tv-search-filter-row"),
            ) {
                TvIcon(Icons.Default.Tune, contentDescription = null)
                Spacer(Modifier.width(8.dp))
                TvText(stringResource(R.string.advanced_search))
            }
            TvButton(
                onClick = openCountryPicker,
                modifier = Modifier.tvFocusMemory("search:country").testTag("tv-search-country-row"),
            ) {
                TvIcon(Icons.Default.Public, contentDescription = null)
                Spacer(Modifier.width(8.dp))
                TvText(stringResource(R.string.browse_by_country))
            }
        }
        Box(Modifier.weight(1f).fillMaxWidth()) {
            key(state.query) {
                MediaGrid(
                    items = state.items,
                    isTv = true,
                    loading = state.loading && state.query.isNotBlank(),
                    hasMore = state.hasMoreItems,
                    focusedUrl = state.focusedUrl,
                    open = open,
                    emptyTitle = searchEmptyTitle(state.query),
                    emptyHint = searchEmptyHint(state.query),
                    emptyIcon = searchEmptyIcon(state.query),
                    topPadding = 12.dp,
                    loadMore = loadMore,
                )
            }
        }
    }
}

internal fun searchFilterPath(genre: String, year: String) = when (year) {
    "-1" -> genre.removeSuffix("/best")
    "0", "" -> genre
    else -> genre + year
}

@Composable
private fun SearchFiltersModal(
    filters: List<SearchFilter>,
    loading: Boolean,
    isTv: Boolean,
    dismiss: () -> Unit,
    apply: (String, String) -> Unit,
) {
    val recentLabel = stringResource(R.string.recent)
    val distinctFilters = remember(filters) { filters.distinctBy { "${it.name}:${it.path}" } }
    AdaptiveModal(isTv, dismiss) {
        if (distinctFilters.isEmpty()) {
            Box(Modifier.fillMaxWidth().height(240.dp), contentAlignment = Alignment.Center) {
                if (loading) CircularProgressIndicator()
                else Text(stringResource(R.string.operation_failed))
            }
            return@AdaptiveModal
        }
        var filter by remember(distinctFilters) { mutableStateOf(distinctFilters.first()) }
        var genre by remember(filter) { mutableStateOf(filter.genres.firstOrNull()) }
        var year by remember(filter) { mutableStateOf(filter.years.firstOrNull()) }
        Column(
            Modifier.fillMaxHeight(if (isTv) 1f else 0.85f).padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(stringResource(R.string.advanced_search), style = MaterialTheme.typography.headlineSmall, modifier = Modifier.sectionHeading())
            ChoiceRow(
                title = stringResource(R.string.category),
                values = distinctFilters,
                selected = filter,
                label = { it.name },
                itemKey = { "${it.name}:${it.path}" },
                choose = { filter = it; genre = it.genres.firstOrNull(); year = it.years.firstOrNull() },
                isTv = isTv,
            )
            LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                item("genres") {
                    Text(stringResource(R.string.genre), style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(bottom = 6.dp).sectionHeading())
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        modifier = if (isTv) Modifier.focusRestorer().focusGroup() else Modifier,
                    ) {
                        filter.genres.forEach { item ->
                            val label = if (item.url == "-1") recentLabel else item.name
                            if (isTv) {
                                TvFilterChip(
                                    selected = genre == item,
                                    onClick = { genre = item },
                                    scale = SelectableChipScale.None,
                                ) { TvText(label) }
                            } else {
                                MovoChoiceChip(selected = genre == item, onClick = { genre = item }, label = { Text(label) })
                            }
                        }
                    }
                }
                item("years") {
                    Text(stringResource(R.string.year), style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(bottom = 6.dp).sectionHeading())
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        modifier = if (isTv) Modifier.focusRestorer().focusGroup() else Modifier,
                    ) {
                        filter.years.forEach { item ->
                            val label = if (item.url == "-1") recentLabel else item.name
                            if (isTv) {
                                TvFilterChip(
                                    selected = year == item,
                                    onClick = { year = item },
                                    scale = SelectableChipScale.None,
                                ) { TvText(label) }
                            } else {
                                MovoChoiceChip(selected = year == item, onClick = { year = item }, label = { Text(label) })
                            }
                        }
                    }
                }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                if (isTv) {
                    TvButton(onClick = dismiss) { TvText(stringResource(R.string.cancel)) }
                    Spacer(Modifier.width(12.dp))
                    TvButton(
                        onClick = { genre?.let { apply(filter.name, searchFilterPath(it.url, year?.url.orEmpty())) } },
                        enabled = genre != null,
                    ) { TvText(stringResource(R.string.search)) }
                } else {
                    TextButton(dismiss) { Text(stringResource(R.string.cancel)) }
                    Spacer(Modifier.width(8.dp))
                    Button(
                        onClick = { genre?.let { apply(filter.name, searchFilterPath(it.url, year?.url.orEmpty())) } },
                        enabled = genre != null,
                    ) { Text(stringResource(R.string.search)) }
                }
            }
        }
    }
}
