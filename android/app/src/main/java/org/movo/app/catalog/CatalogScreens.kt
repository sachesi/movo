@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalAnimationApi::class,
    ExperimentalMaterial3WindowSizeClassApi::class,
    ExperimentalComposeUiApi::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app.catalog

import androidx.activity.compose.BackHandler
import androidx.compose.animation.ExperimentalAnimationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.CloudOff
import androidx.compose.material.icons.filled.CollectionsBookmark
import androidx.compose.material.icons.filled.GridView
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Inbox
import androidx.compose.material.icons.filled.Public
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.VerticalDivider
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.os.ConfigurationCompat
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.SelectableChipScale
import coil3.compose.AsyncImage
import coil3.request.ImageRequest
import kotlin.math.roundToInt
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import org.movo.app.R
import org.movo.app.core.AppState
import org.movo.app.core.CatalogCategory
import org.movo.app.core.CatalogView
import org.movo.app.core.CollectionItem
import org.movo.app.core.HistoryEntry
import org.movo.app.core.HomeSection
import org.movo.app.core.MediaItem
import org.movo.app.core.MovoViewModel
import org.movo.app.core.ProgressSnapshot
import org.movo.app.core.Tab
import org.movo.app.core.extractMediaId
import org.movo.app.player.formatTime
import org.movo.app.ui.CollectionGridSkeleton
import org.movo.app.ui.Empty
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.MediaGridSkeleton
import org.movo.app.ui.MovoChoiceChip
import org.movo.app.ui.ScrollToTopButton
import org.movo.app.ui.ScrollToTopOnReselect
import org.movo.app.ui.SingleCountryPickerModal
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.TvCard
import org.movo.app.ui.TvFilterChip
import org.movo.app.ui.TvFocusPivot
import org.movo.app.ui.TvHomeSkeleton
import org.movo.app.ui.TvIconButton
import org.movo.app.ui.localizedCountryName
import org.movo.app.ui.placeholderTile
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvFocusMemory
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.Text as TvText

@Composable
internal fun CatalogScreen(
    state: AppState,
    isTv: Boolean,
    compactHeight: Boolean,
    model: MovoViewModel,
) {
    var showCountryPicker by remember { mutableStateOf(false) }
    val language = ConfigurationCompat.getLocales(LocalConfiguration.current)[0]?.language
    val selectedCountryLabel = remember(state.country, state.countries, language) {
        localizedCountryName(state.country, state.countries, language)
    }
    LaunchedEffect(model, state.catalogView) {
        if (state.catalogView == CatalogView.Browse) model.loadCountries()
    }
    if (isTv) {
        TvCatalogSurface(
            state = state,
            countryLabel = selectedCountryLabel,
            onOpenCountryPicker = { showCountryPicker = true; model.loadCountries() },
            model = model,
        )
        if (showCountryPicker) {
            SingleCountryPickerModal(
                title = stringResource(R.string.country),
                countries = state.countries,
                loading = state.countriesLoading,
                selectedCode = state.country,
                allowAll = true,
                isTv = true,
                onRetry = { model.loadCountries(force = true) },
                onSelect = { code -> model.setCatalog(country = code) },
                dismiss = { showCountryPicker = false },
            )
        }
        return
    }
    if (state.catalogView == CatalogView.Home) {
        Column(Modifier.fillMaxSize()) {
            CatalogModeHeader(
                selected = CatalogView.Home,
                onSelect = model::setCatalogView,
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
            )
            if (state.homeSections.isNotEmpty()) {
                PhoneHomeFeed(
                    sections = state.homeSections,
                    history = state.history.filter { !it.watched }.take(10),
                    historyProgress = state.historyProgress,
                    open = { url -> model.openDetails(url, url) },
                )
            } else if (state.loading || state.error == null) {
                MediaGridSkeleton(isTv = false)
            } else {
                Empty(
                    stringResource(R.string.home_failed),
                    stringResource(R.string.home_failed_hint),
                    Icons.Default.CloudOff,
                )
            }
        }
        return
    }
    key(state.category, state.sort, state.country) {
        MediaGrid(
            items = state.items,
            isTv = false,
            loading = state.loading,
            hasMore = state.hasMoreItems,
            focusedUrl = state.focusedUrl,
            open = { url -> model.openDetails(url, url) },
            emptyTitle = stringResource(R.string.catalog_empty),
            emptyHint = stringResource(R.string.catalog_empty_hint),
            emptyIcon = Icons.Default.GridView,
            reselectTab = Tab.Catalog,
            header = {
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    CatalogModeHeader(
                        selected = CatalogView.Browse,
                        onSelect = model::setCatalogView,
                        modifier = Modifier.padding(bottom = 4.dp),
                    )
                    CatalogFilterControls(
                        state = state,
                        compactHeight = compactHeight,
                        countryLabel = selectedCountryLabel,
                        onOpenCountryPicker = { showCountryPicker = true; model.loadCountries() },
                        onClearCountry = { model.setCatalog(country = null) },
                        model = model,
                    )
                }
            },
            loadMore = { model.loadCatalog(true) },
        )
    }
    if (showCountryPicker) {
        SingleCountryPickerModal(
            title = stringResource(R.string.country),
            countries = state.countries,
            loading = state.countriesLoading,
            selectedCode = state.country,
            allowAll = true,
            isTv = false,
            onRetry = { model.loadCountries(force = true) },
            onSelect = { code -> model.setCatalog(country = code) },
            dismiss = { showCountryPicker = false },
        )
    }
}

@Composable
private fun TvCatalogSurface(
    state: AppState,
    countryLabel: String?,
    onOpenCountryPicker: () -> Unit,
    model: MovoViewModel,
) {
    Column(Modifier.fillMaxSize()) {
        LazyRow(
            contentPadding = PaddingValues(
                start = TV_OVERSCAN_HORIZONTAL,
                end = TV_OVERSCAN_HORIZONTAL,
                top = TV_OVERSCAN_VERTICAL,
                bottom = 4.dp,
            ),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.focusRestorer().focusGroup(),
        ) {
            item("tv-mode-home") {
                TvFilterChip(
                    selected = state.catalogView == CatalogView.Home,
                    onClick = { model.setCatalogView(CatalogView.Home) },
                    modifier = Modifier.tvFocusMemory("catalog:mode:home"),
                    scale = SelectableChipScale.None,
                ) { TvText(stringResource(R.string.nav_home)) }
            }
            items(CatalogCategory.entries, key = { it.name }) { category ->
                TvFilterChip(
                    selected = state.catalogView == CatalogView.Browse && state.category == category,
                    onClick = { model.setCatalog(category = category) },
                    modifier = Modifier.tvFocusMemory("catalog:cat:${category.name}"),
                    scale = SelectableChipScale.None,
                ) { TvText(stringResource(category.label)) }
            }
        }
        if (state.catalogView == CatalogView.Home) {
            if (state.homeSections.isNotEmpty()) {
                TvHomeScreen(
                    sections = state.homeSections,
                    focusedUrl = state.focusedUrl,
                    topPadding = 10.dp,
                    history = state.history.filter { !it.watched }.take(10),
                    historyProgress = state.historyProgress,
                ) { url, key ->
                    model.openDetails(url, key)
                }
            } else {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    if (state.loading || state.error == null) TvHomeSkeleton(topPadding = 10.dp)
                    else Empty(stringResource(R.string.home_failed), stringResource(R.string.home_failed_hint), Icons.Default.CloudOff)
                }
            }
        } else {
            LazyRow(
                contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier.focusRestorer().focusGroup(),
            ) {
                item("tv-country-filter") {
                    TvFilterChip(
                        selected = state.country != null,
                        onClick = onOpenCountryPicker,
                        modifier = Modifier.tvFocusMemory("catalog:country"),
                        scale = SelectableChipScale.None,
                        trailingIcon = if (state.country != null) {
                            { TvIcon(Icons.Default.Public, contentDescription = null, modifier = Modifier.size(16.dp)) }
                        } else null,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            if (state.country == null) {
                                TvIcon(Icons.Default.Public, contentDescription = null, modifier = Modifier.size(16.dp))
                            }
                            TvText(countryLabel ?: stringResource(R.string.country))
                        }
                    }
                }
                if (state.country != null) {
                    item("tv-country-clear") {
                        TvFilterChip(
                            selected = false,
                            onClick = { model.setCatalog(country = null) },
                            modifier = Modifier.tvFocusMemory("catalog:country:clear"),
                            scale = SelectableChipScale.None,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                TvIcon(Icons.Default.Close, contentDescription = null, modifier = Modifier.size(16.dp))
                                TvText(stringResource(R.string.all_countries))
                            }
                        }
                    }
                }
                items(SORT_OPTIONS, key = { it.first }) { (value, label) ->
                    TvFilterChip(
                        selected = state.sort == value,
                        onClick = { model.setCatalog(sort = value) },
                        modifier = Modifier.tvFocusMemory("catalog:sort:$value"),
                        scale = SelectableChipScale.None,
                    ) { TvText(stringResource(label)) }
                }
            }
            key(state.category, state.sort, state.country) {
                MediaGrid(
                    items = state.items,
                    isTv = true,
                    loading = state.loading,
                    hasMore = state.hasMoreItems,
                    focusedUrl = state.focusedUrl,
                    open = { url -> model.openDetails(url, url) },
                    emptyTitle = stringResource(R.string.catalog_empty),
                    emptyHint = stringResource(R.string.catalog_empty_hint),
                    emptyIcon = Icons.Default.GridView,
                    topPadding = 12.dp,
                    loadMore = { model.loadCatalog(true) },
                )
            }
        }
    }
}

@Composable
private fun CatalogModeHeader(
    selected: CatalogView,
    onSelect: (CatalogView) -> Unit,
    modifier: Modifier = Modifier,
) {
    SingleChoiceSegmentedButtonRow(modifier.fillMaxWidth()) {
        SegmentedButton(
            selected = selected == CatalogView.Browse,
            onClick = { onSelect(CatalogView.Browse) },
            shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
            icon = { SegmentedButtonDefaults.Icon(selected == CatalogView.Browse) { Icon(Icons.Default.GridView, null, Modifier.size(16.dp)) } },
        ) {
            Text(stringResource(R.string.nav_browse))
        }
        SegmentedButton(
            selected = selected == CatalogView.Home,
            onClick = { onSelect(CatalogView.Home) },
            shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
            icon = { SegmentedButtonDefaults.Icon(selected == CatalogView.Home) { Icon(Icons.Default.Home, null, Modifier.size(16.dp)) } },
        ) {
            Text(stringResource(R.string.nav_home))
        }
    }
}

@Composable
private fun CatalogFilterControls(
    state: AppState,
    compactHeight: Boolean,
    countryLabel: String?,
    onOpenCountryPicker: () -> Unit,
    onClearCountry: () -> Unit,
    model: MovoViewModel,
) {
    val categoryDesc = stringResource(R.string.category)
    val sortDesc = stringResource(R.string.sort_by)
    val countryChip: @Composable () -> Unit = {
        MovoChoiceChip(
            selected = state.country != null,
            onClick = onOpenCountryPicker,
            label = {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    if (state.country == null) {
                        Icon(Icons.Default.Public, contentDescription = null, modifier = Modifier.size(16.dp))
                    }
                    Text(countryLabel ?: stringResource(R.string.country))
                }
            },
            trailingIcon = if (state.country != null) {
                {
                    Icon(
                        Icons.Default.Close,
                        contentDescription = stringResource(R.string.all_countries),
                        modifier = Modifier.size(16.dp).clickable(onClick = onClearCountry),
                    )
                }
            } else null,
        )
    }
    if (compactHeight) {
        LazyRow(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.semantics { contentDescription = "$categoryDesc, $sortDesc" },
        ) {
            items(CatalogCategory.entries, key = { it.name }) { category ->
                MovoChoiceChip(
                    selected = state.category == category,
                    onClick = { model.setCatalog(category = category) },
                    label = { Text(stringResource(category.label)) },
                )
            }
            item { VerticalDivider(Modifier.height(28.dp)) }
            item("country-chip") { countryChip() }
            items(SORT_OPTIONS, key = { it.first }) { (value, label) ->
                MovoChoiceChip(
                    selected = state.sort == value,
                    onClick = { model.setCatalog(sort = value) },
                    label = { Text(stringResource(label)) },
                )
            }
        }
    } else {
        LazyRow(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.semantics { contentDescription = categoryDesc },
        ) {
            items(CatalogCategory.entries, key = { it.name }) { category ->
                MovoChoiceChip(
                    selected = state.category == category,
                    onClick = { model.setCatalog(category = category) },
                    label = { Text(stringResource(category.label)) },
                )
            }
        }
        LazyRow(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.semantics { contentDescription = sortDesc },
        ) {
            item("country-chip") { countryChip() }
            items(SORT_OPTIONS, key = { it.first }) { (value, label) ->
                MovoChoiceChip(
                    selected = state.sort == value,
                    onClick = { model.setCatalog(sort = value) },
                    label = { Text(stringResource(label)) },
                )
            }
        }
    }
}

private fun uniqueHomeSections(sections: List<HomeSection>): List<HomeSection> = sections
    .distinctBy { it.id }
    .map { section -> section.copy(items = section.items.distinctBy { it.url }) }
    .filter { it.items.isNotEmpty() }

@Composable
private fun PhoneHomeFeed(
    sections: List<HomeSection>,
    history: List<HistoryEntry>,
    historyProgress: Map<Long, ProgressSnapshot>,
    open: (String) -> Unit,
) {
    val shown = remember(sections) { uniqueHomeSections(sections) }
    val distinctHistory = remember(history) { history.distinctBy { it.id } }
    val listState = rememberLazyListState()
    val reducedMotion = LocalReducedMotion.current
    ScrollToTopOnReselect(Tab.Catalog) {
        if (reducedMotion) listState.scrollToItem(0) else listState.animateScrollToItem(0)
    }
    LazyColumn(
        Modifier.fillMaxSize(),
        state = listState,
        contentPadding = PaddingValues(vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        if (distinctHistory.isNotEmpty()) {
            item("continue-watching") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        stringResource(R.string.home_continue),
                        style = MaterialTheme.typography.titleMedium,
                        modifier = Modifier.padding(horizontal = 12.dp).sectionHeading(),
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 12.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        items(distinctHistory, key = { it.id }) { entry ->
                            ContinueWatchingCard(
                                entry = entry,
                                progress = extractMediaId(entry.url)?.let { historyProgress[it] },
                                onClick = { open(entry.url) },
                            )
                        }
                    }
                }
            }
        }
        items(shown, key = { it.id }) { section ->
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(
                    stringResource(section.title),
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(horizontal = 12.dp).sectionHeading(),
                )
                LazyRow(
                    contentPadding = PaddingValues(horizontal = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    items(section.items, key = { it.url }) { media ->
                        Box(Modifier.width(126.dp)) {
                            MediaCard(media, isTv = false) { open(media.url) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ContinueWatchingCard(
    entry: HistoryEntry,
    progress: ProgressSnapshot?,
    onClick: () -> Unit,
) {
    val shape = MaterialTheme.shapes.medium
    Card(
        onClick = onClick,
        modifier = Modifier.width(148.dp),
        shape = shape,
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        ContinueWatchingCardContent(entry, progress, isTv = false, shape = shape)
    }
}

@Composable
internal fun TvHomeScreen(
    sections: List<HomeSection>,
    focusedUrl: String? = null,
    topPadding: androidx.compose.ui.unit.Dp = TV_OVERSCAN_VERTICAL,
    history: List<HistoryEntry> = emptyList(),
    historyProgress: Map<Long, ProgressSnapshot> = emptyMap(),
    open: (String, String) -> Unit,
) {
    val shown = remember(sections) { uniqueHomeSections(sections) }
    val distinctHistory = remember(history) { history.distinctBy { it.id } }
    val hasContinue = distinctHistory.isNotEmpty()
    val (railIndex, cardIndex) = remember(shown, focusedUrl, hasContinue, distinctHistory) {
        when {
            focusedUrl == null -> 0 to 0
            hasContinue && focusedUrl.startsWith("continue:") -> {
                val url = focusedUrl.removePrefix("continue:")
                0 to distinctHistory.indexOfFirst { it.url == url }.coerceAtLeast(0)
            }
            else -> {
                val (rail, card) = homeStartPosition(shown, focusedUrl)
                (rail + if (hasContinue) 1 else 0) to card
            }
        }
    }
    TvFocusPivot {
        LazyColumn(
            Modifier.fillMaxSize().testTag("tv-home-list").focusRestorer().focusGroup(),
            state = rememberLazyListState(initialFirstVisibleItemIndex = railIndex),
            contentPadding = PaddingValues(top = topPadding, bottom = TV_OVERSCAN_VERTICAL),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            if (hasContinue) {
                item("continue") {
                    Column(
                        Modifier.testTag("tv-home-rail-continue"),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Text(
                            stringResource(R.string.home_continue),
                            style = MaterialTheme.typography.titleLarge,
                            color = MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier.padding(horizontal = TV_OVERSCAN_HORIZONTAL).sectionHeading(),
                        )
                        LazyRow(
                            state = rememberLazyListState(initialFirstVisibleItemIndex = if (railIndex == 0) cardIndex else 0),
                            contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = 6.dp),
                            horizontalArrangement = Arrangement.spacedBy(16.dp),
                            modifier = Modifier.fillMaxWidth().focusRestorer().focusGroup(),
                        ) {
                            items(distinctHistory, key = { it.id }) { entry ->
                                val key = "continue:${entry.url}"
                                TvContinueWatchingCard(
                                    entry = entry,
                                    progress = extractMediaId(entry.url)?.let { historyProgress[it] },
                                    focusKey = key,
                                    onClick = { open(entry.url, key) },
                                )
                            }
                        }
                    }
                }
            }
            shown.forEachIndexed { index, section ->
                val listIndex = index + if (hasContinue) 1 else 0
                item(section.id) {
                    Column(
                        Modifier.testTag("tv-home-rail-${section.id}"),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Text(
                            stringResource(section.title),
                            style = MaterialTheme.typography.titleLarge,
                            color = MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier.padding(horizontal = TV_OVERSCAN_HORIZONTAL).sectionHeading(),
                        )
                        LazyRow(
                            state = rememberLazyListState(initialFirstVisibleItemIndex = if (listIndex == railIndex) cardIndex else 0),
                            contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = 6.dp),
                            horizontalArrangement = Arrangement.spacedBy(16.dp),
                            modifier = Modifier.fillMaxWidth().focusRestorer().focusGroup(),
                        ) {
                            items(section.items, key = { media -> media.url }) { media ->
                                val key = "${section.id}:${media.url}"
                                Box(Modifier.width(156.dp).testTag("tv-home-card-$key")) {
                                    MediaCard(media, true, focusKey = key) { open(media.url, key) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TvContinueWatchingCard(
    entry: HistoryEntry,
    progress: ProgressSnapshot?,
    focusKey: String,
    onClick: () -> Unit,
) {
    val shape = MaterialTheme.shapes.medium
    Box(Modifier.width(156.dp)) {
        TvCard(onClick = onClick, modifier = Modifier.fillMaxWidth().tvFocusMemory(focusKey)) {
            ContinueWatchingCardContent(entry, progress, isTv = true, shape = shape)
        }
    }
}

private val BADGE_SHAPE = RoundedCornerShape(6.dp)
private val TV_BADGE_BG = Color(0xFF141820)
private val TOUCH_BADGE_BG = Color(0xB8000000)
private val STAR_GOLD = Color(0xFFFFD54F)

@Composable
private fun rememberPosterRequest(url: String?, widthDp: Dp): Any? {
    if (url.isNullOrEmpty()) return null
    val context = LocalContext.current
    val widthPx = with(LocalDensity.current) { widthDp.roundToPx() }
    val heightPx = (widthPx * 3) / 2
    return remember(url, widthPx, context) {
        ImageRequest.Builder(context)
            .data(url)
            .size(widthPx, heightPx)
            .build()
    }
}

private fun formatScore(score: Float): String {
    val tenths = (score * 10f).roundToInt()
    return "${tenths / 10}.${tenths % 10}"
}

private fun secondCommaPart(info: String?): String? {
    if (info.isNullOrEmpty()) return null
    val first = info.indexOf(',')
    if (first < 0) return null
    val start = first + 1
    val second = info.indexOf(',', start)
    val slice = if (second < 0) info.substring(start) else info.substring(start, second)
    return slice.trim().takeIf { it.isNotEmpty() }
}

@Composable
private fun ContinueWatchingCardContent(
    entry: HistoryEntry,
    progress: ProgressSnapshot?,
    isTv: Boolean,
    shape: Shape,
) {
    val request = rememberPosterRequest(entry.posterUrl, if (isTv) 156.dp else 148.dp)
    // TvCard already clips its outer shape; skipping the redundant inner clip avoids a second
    // Skia clip layer per poster card on low-fill-rate television GPUs.
    Box(
        Modifier
            .fillMaxWidth()
            .aspectRatio(2f / 3f)
            .then(if (isTv) Modifier else Modifier.clip(shape)),
    ) {
        val tile = placeholderTile()
        AsyncImage(
            model = request,
            contentDescription = null,
            placeholder = tile,
            error = tile,
            fallback = tile,
            modifier = Modifier.fillMaxSize(),
            contentScale = ContentScale.Crop,
        )
        if (progress != null && progress.positionMs > 0L) {
            Text(
                stringResource(R.string.resume_at, formatTime(progress.positionMs)),
                style = MaterialTheme.typography.labelSmall,
                color = Color.White,
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .padding(start = 6.dp, end = 6.dp, top = 6.dp, bottom = if (progress.fraction > 0f) 9.dp else 6.dp)
                    .background(if (isTv) TV_BADGE_BG else TOUCH_BADGE_BG, BADGE_SHAPE)
                    .padding(horizontal = 6.dp, vertical = 2.dp),
            )
            if (progress.fraction > 0f) {
                LinearProgressIndicator(
                    progress = { progress.fraction },
                    modifier = Modifier.fillMaxWidth().height(3.dp).align(Alignment.BottomCenter),
                    color = MaterialTheme.colorScheme.primary,
                    trackColor = if (isTv) Color(0xFF2B313D) else Color.White.copy(alpha = 0.25f),
                )
            }
        }
    }
    Column(Modifier.padding(if (isTv) 10.dp else 8.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(
            entry.title.ifEmpty { stringResource(R.string.unknown) },
            minLines = 2,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            style = if (isTv) MaterialTheme.typography.titleSmall else MaterialTheme.typography.bodyMedium,
        )
        Text(
            entry.info.orEmpty(),
            minLines = 1,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

/** Rail and card indices of the home focus key `section:url`, or the top-left when it is not on the page. */
internal fun homeStartPosition(sections: List<HomeSection>, focusedUrl: String?): Pair<Int, Int> {
    val (sectionId, url) = focusedUrl?.split(':', limit = 2)?.takeIf { it.size == 2 } ?: return 0 to 0
    val rail = sections.indexOfFirst { it.id == sectionId }
    if (rail < 0) return 0 to 0
    return rail to sections[rail].items.indexOfFirst { it.url == url }.coerceAtLeast(0)
}

private val HomeSection.title: Int get() = when (id) {
    "hot" -> R.string.home_hot
    "new" -> R.string.sort_new
    "watching" -> R.string.sort_watching
    "popular" -> R.string.sort_popular
    "awaiting" -> R.string.home_awaiting
    else -> R.string.nav_catalog
}

private val SORT_OPTIONS = listOf(
    "popular" to R.string.sort_popular,
    "watching" to R.string.sort_watching,
    "new" to R.string.sort_new,
    "last" to R.string.sort_last,
)

@Composable
private fun categoryLabel(slug: String): String = when (slug.lowercase()) {
    "films", "film" -> stringResource(R.string.category_films)
    "series", "serial" -> stringResource(R.string.category_series)
    "cartoons", "cartoon" -> stringResource(R.string.category_cartoons)
    "animation", "anime" -> stringResource(R.string.category_animation)
    else -> slug
}

private val CatalogCategory.label: Int get() = when (this) {
    CatalogCategory.All -> R.string.category_all
    CatalogCategory.Films -> R.string.category_films
    CatalogCategory.Series -> R.string.category_series
    CatalogCategory.Cartoons -> R.string.category_cartoons
    CatalogCategory.Animation -> R.string.category_animation
}

@Composable
internal fun CollectionsScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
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
                    reselectTab = Tab.Collections,
                    loadMore = { model.loadPath(append = true) },
                )
            }
        }
        BackHandler { model.closeCollection() }
        return
    }
    val collections = remember(state.collections) { state.collections.distinctBy { it.url } }
    if (collections.isEmpty()) {
        if (state.loading) CollectionGridSkeleton(isTv)
        else Empty(stringResource(R.string.collections_empty), icon = Icons.Default.CollectionsBookmark)
        return
    }
    val initialIndex = remember(collections, state.focusedUrl) {
        collections.indexOfFirst { it.url == state.focusedUrl }.coerceAtLeast(0)
    }
    val gridState = rememberLazyGridState(initialFirstVisibleItemIndex = initialIndex)
    val reducedMotion = LocalReducedMotion.current
    val scope = rememberCoroutineScope()
    ScrollToTopOnReselect(Tab.Collections) {
        if (reducedMotion) gridState.scrollToItem(0) else gridState.animateScrollToItem(0)
    }
    if (state.hasMoreCollections) {
        LoadMoreOnScroll(gridState, collections.size, collections.first().url, state.loading) {
            model.loadCollections(true)
        }
    }
    val showScrollTop by remember(gridState, isTv) {
        derivedStateOf { !isTv && gridState.firstVisibleItemIndex >= 6 }
    }
    Box(Modifier.fillMaxSize()) {
        LazyVerticalGrid(
            state = gridState,
            columns = GridCells.Adaptive(220.dp),
            contentPadding = if (isTv) PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL) else PaddingValues(12.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = if (isTv) Modifier.focusRestorer().focusGroup() else Modifier.focusGroup(),
        ) {
            items(collections, key = { it.url }) { collection ->
                val modifier = if (isTv) Modifier.tvFocusMemory(collection.url) else Modifier
                if (isTv) {
                    TvCard(onClick = { model.openCollection(collection) }, modifier = modifier) {
                        CollectionCardContent(collection)
                    }
                } else {
                    Card(onClick = { model.openCollection(collection) }, modifier = modifier) {
                        CollectionCardContent(collection)
                    }
                }
            }
            if (state.loading && state.collections.isNotEmpty()) {
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Box(Modifier.fillMaxWidth().padding(vertical = 16.dp), contentAlignment = Alignment.Center) {
                        CircularProgressIndicator(Modifier.size(28.dp), strokeWidth = 3.dp)
                    }
                }
            }
        }
        ScrollToTopButton(
            visible = showScrollTop,
            onClick = {
                scope.launch {
                    if (reducedMotion) gridState.scrollToItem(0) else gridState.animateScrollToItem(0)
                }
            },
            modifier = Modifier.align(Alignment.BottomEnd).padding(16.dp),
        )
    }
}

@Composable
internal fun PathHeader(title: String, isTv: Boolean, back: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(
                start = if (isTv) TV_OVERSCAN_HORIZONTAL else 12.dp,
                end = if (isTv) TV_OVERSCAN_HORIZONTAL else 12.dp,
                top = if (isTv) TV_OVERSCAN_VERTICAL else 4.dp,
                bottom = 4.dp,
            )
            .then(if (isTv) Modifier.focusRestorer().focusGroup() else Modifier),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (isTv) {
            TvIconButton(onClick = back, modifier = Modifier.tvFocusMemory("path:back")) {
                TvIcon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
            }
        } else {
            IconButton(back) { Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back)) }
        }
        Text(title, style = MaterialTheme.typography.titleLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun CollectionCardContent(collection: CollectionItem) {
    val tile = placeholderTile()
    val context = LocalContext.current
    val widthPx = with(LocalDensity.current) { 260.dp.roundToPx() }
    val heightPx = (widthPx * 9) / 16
    val request = remember(collection.imageUrl, widthPx, context) {
        collection.imageUrl?.takeIf { it.isNotEmpty() }?.let { url ->
            ImageRequest.Builder(context).data(url).size(widthPx, heightPx).build()
        }
    }
    AsyncImage(
        request,
        null,
        Modifier.fillMaxWidth().aspectRatio(16f / 9f),
        placeholder = tile,
        error = tile,
        fallback = tile,
        contentScale = ContentScale.Crop,
    )
    ListItem(
        headlineContent = { Text(collection.title, maxLines = 2, overflow = TextOverflow.Ellipsis) },
        supportingContent = { Text(pluralStringResource(R.plurals.collection_items, collection.count, collection.count)) },
        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
    )
}

@Composable
internal fun MediaGrid(
    items: List<MediaItem>,
    isTv: Boolean,
    loading: Boolean,
    focusedUrl: String?,
    open: (String) -> Unit,
    emptyTitle: String,
    emptyHint: String? = null,
    emptyIcon: ImageVector = Icons.Default.Inbox,
    entryFocusRequester: FocusRequester? = null,
    hasMore: Boolean = true,
    topPadding: Dp = if (isTv) TV_OVERSCAN_VERTICAL else 12.dp,
    reselectTab: Tab? = null,
    header: (@Composable () -> Unit)? = null,
    loadMore: (() -> Unit)? = null,
) {
    val distinctItems = remember(items) { items.distinctBy { it.url } }
    if (distinctItems.isEmpty()) {
        Column(Modifier.fillMaxSize()) {
            if (header != null) {
                Box(Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) { header() }
            }
            if (loading) MediaGridSkeleton(isTv, topPadding = topPadding)
            else Empty(emptyTitle, emptyHint, emptyIcon)
        }
        return
    }
    val initialIndex = remember(distinctItems, focusedUrl) { distinctItems.indexOfFirst { it.url == focusedUrl }.coerceAtLeast(0) }
    val gridState = rememberLazyGridState(initialFirstVisibleItemIndex = initialIndex)
    val reducedMotion = LocalReducedMotion.current
    val scope = rememberCoroutineScope()
    ScrollToTopOnReselect(reselectTab) {
        if (reducedMotion) gridState.scrollToItem(0) else gridState.animateScrollToItem(0)
    }
    if (loadMore != null && hasMore) {
        LoadMoreOnScroll(gridState, distinctItems.size, distinctItems.first().url, loading, loadMore)
    }
    val showScrollTop by remember(gridState, isTv) {
        derivedStateOf { !isTv && gridState.firstVisibleItemIndex >= 6 }
    }
    Box(Modifier.fillMaxSize()) {
        TvFocusPivot {
            LazyVerticalGrid(
                state = gridState,
                columns = GridCells.Adaptive(if (isTv) 156.dp else 112.dp),
                contentPadding = if (isTv) {
                    PaddingValues(
                        start = TV_OVERSCAN_HORIZONTAL,
                        end = TV_OVERSCAN_HORIZONTAL,
                        top = topPadding,
                        bottom = TV_OVERSCAN_VERTICAL,
                    )
                } else {
                    PaddingValues(start = 12.dp, end = 12.dp, top = topPadding, bottom = 12.dp)
                },
                horizontalArrangement = Arrangement.spacedBy(if (isTv) 16.dp else 10.dp),
                verticalArrangement = Arrangement.spacedBy(if (isTv) 20.dp else 14.dp),
                modifier = if (isTv) {
                    Modifier
                        .then(entryFocusRequester?.let { Modifier.focusRequester(it) } ?: Modifier)
                        .focusRestorer(entryFocusRequester ?: FocusRequester.Default)
                        .focusGroup()
                } else {
                    Modifier.focusGroup()
                },
            ) {
                if (header != null) {
                    item(key = "grid-header", span = { GridItemSpan(maxLineSpan) }) { header() }
                }
                items(distinctItems, key = { it.url }) { item ->
                    MediaCard(item, isTv) { open(item.url) }
                }
                if (loading && distinctItems.isNotEmpty()) {
                    item(key = "grid-footer-loading", span = { GridItemSpan(maxLineSpan) }) {
                        Box(Modifier.fillMaxWidth().padding(vertical = 16.dp), contentAlignment = Alignment.Center) {
                            CircularProgressIndicator(Modifier.size(28.dp), strokeWidth = 3.dp)
                        }
                    }
                }
            }
        }
        ScrollToTopButton(
            visible = showScrollTop,
            onClick = {
                scope.launch {
                    if (reducedMotion) gridState.scrollToItem(0) else gridState.animateScrollToItem(0)
                }
            },
            modifier = Modifier.align(Alignment.BottomEnd).padding(16.dp),
        )
    }
}

@Composable
internal fun LoadMoreOnScroll(
    gridState: LazyGridState,
    itemCount: Int,
    firstKey: Any,
    loading: Boolean,
    loadMore: () -> Unit,
) {
    var requestedItemCount by remember(firstKey) { mutableIntStateOf(-1) }
    val isLoading by rememberUpdatedState(loading)
    LaunchedEffect(gridState, itemCount, loadMore) {
        snapshotFlow { (gridState.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: -1) to isLoading }
            .distinctUntilChanged()
            .collect { (lastVisibleIndex, loadingNow) ->
                if (shouldLoadMore(lastVisibleIndex, itemCount, loadingNow, requestedItemCount)) {
                    requestedItemCount = itemCount
                    loadMore()
                }
            }
    }
}

internal fun shouldLoadMore(lastVisibleIndex: Int, itemCount: Int, loading: Boolean, requestedItemCount: Int) =
    itemCount > 0 && !loading && requestedItemCount != itemCount && lastVisibleIndex >= itemCount - 12

@Composable
internal fun MediaCard(
    item: MediaItem,
    isTv: Boolean,
    focusKey: String = item.url,
    open: () -> Unit,
) {
    val shape = MaterialTheme.shapes.medium
    val modifier = Modifier
        .fillMaxWidth()
        .then(if (isTv) Modifier.tvFocusMemory(focusKey) else Modifier)
    if (isTv) {
        TvCard(onClick = open, modifier = modifier) {
            MediaCardContent(item, true, shape)
        }
    } else {
        Card(
            onClick = open,
            modifier = modifier,
            shape = shape,
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
        ) {
            MediaCardContent(item, false, shape)
        }
    }
}

@Composable
private fun MediaCardContent(item: MediaItem, isTv: Boolean, shape: Shape) {
    val tile = placeholderTile()
    val request = rememberPosterRequest(item.posterUrl, if (isTv) 156.dp else 126.dp)
    Box(
        Modifier
            .fillMaxWidth()
            .aspectRatio(2f / 3f)
            .then(if (isTv) Modifier else Modifier.clip(shape)),
    ) {
        AsyncImage(
            model = request,
            contentDescription = null,
            placeholder = tile,
            error = tile,
            fallback = tile,
            modifier = Modifier.fillMaxSize(),
            contentScale = ContentScale.Crop,
        )
        // Opaque lightweight badge (no nested Surface or per-card VectorPainter) to keep card
        // composition and GPU fill-rate minimal on low-power TVs.
        item.rating?.takeIf { it > 0f }?.let { score ->
            Row(
                Modifier
                    .align(Alignment.TopEnd)
                    .padding(6.dp)
                    .background(if (isTv) TV_BADGE_BG else TOUCH_BADGE_BG, BADGE_SHAPE)
                    .padding(horizontal = 5.dp, vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text("★", style = MaterialTheme.typography.labelSmall, color = STAR_GOLD)
                Text(
                    formatScore(score),
                    style = MaterialTheme.typography.labelSmall,
                    color = Color.White,
                )
            }
        }
        if (!isTv) {
            item.category?.takeIf { it.isNotBlank() }?.let { slug ->
                val scrim = remember {
                    Brush.verticalGradient(listOf(Color.Transparent, Color.Black.copy(alpha = 0.65f)))
                }
                Box(
                    Modifier
                        .fillMaxWidth()
                        .align(Alignment.BottomCenter)
                        .background(scrim)
                        .padding(horizontal = 6.dp, vertical = 5.dp),
                ) {
                    Text(
                        categoryLabel(slug),
                        style = MaterialTheme.typography.labelSmall,
                        color = Color.White.copy(alpha = 0.92f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
    Column(Modifier.padding(if (isTv) 10.dp else 8.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(
            item.title,
            minLines = 2,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            style = if (isTv) MaterialTheme.typography.titleSmall else MaterialTheme.typography.bodyMedium,
        )
        val subtitle = listOfNotNull(
            item.year?.toString(),
            if (isTv) item.category?.takeIf { it.isNotBlank() }?.let { categoryLabel(it) }
            else secondCommaPart(item.info),
        ).joinToString(" • ")
        Text(
            subtitle,
            minLines = 1,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
