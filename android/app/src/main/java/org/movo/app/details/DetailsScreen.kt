@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalAnimationApi::class,
    ExperimentalMaterial3WindowSizeClassApi::class,
    ExperimentalComposeUiApi::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app.details

import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.animation.ExperimentalAnimationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.Comment
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.ChevronRight
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.FavoriteBorder
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.RadioButtonUnchecked
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.StarRate
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.ListItemScale
import androidx.tv.material3.SelectableChipScale
import androidx.window.layout.FoldingFeature
import coil3.compose.AsyncImage
import kotlinx.coroutines.launch
import org.movo.app.R
import org.movo.app.catalog.MediaCard
import org.movo.app.core.AppState
import org.movo.app.core.DetailAction
import org.movo.app.core.Episode
import org.movo.app.core.MediaDetails
import org.movo.app.core.MovoViewModel
import org.movo.app.core.ProgressSnapshot
import org.movo.app.core.Season
import org.movo.app.core.Tab
import org.movo.app.core.Translator
import org.movo.app.player.formatTime
import org.movo.app.player.selectStream
import org.movo.app.settings.AppSettings
import org.movo.app.settings.Keys
import org.movo.app.settings.save
import org.movo.app.ui.ChoiceRow
import org.movo.app.ui.ErrorBanner
import org.movo.app.ui.LocalFold
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.LocalTvFocusMemory
import org.movo.app.ui.MovoChoiceChip
import org.movo.app.ui.OpeningOverlay
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.TvAssistChip
import org.movo.app.ui.TvButton
import org.movo.app.ui.TvCard
import org.movo.app.ui.TvFilterChip
import org.movo.app.ui.TvFocusMemory
import org.movo.app.ui.TvFocusPivot
import org.movo.app.ui.TvIconButton
import org.movo.app.ui.TvListItem
import org.movo.app.ui.placeholderTile
import org.movo.app.ui.seamWidth
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvFocusMemory
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Text as TvText

@Composable
internal fun DetailsScreen(
    state: AppState,
    isTv: Boolean,
    wideContent: Boolean,
    settings: AppSettings,
    model: MovoViewModel,
) {
    val details = state.details ?: return
    val people = remember(details.url) {
        (details.directorDetails + details.actorDetails).distinctBy { "${it.url}:${it.name}" }
    }
    val links = remember(details.url) {
        (details.genreLinks + details.countryLinks).distinctBy { "${it.url}:${it.name}" }
    }
    val collectionLinks = remember(details.url) {
        (details.includedIn + details.fromCollections).distinctBy { "${it.url}:${it.name}" }
    }
    val franchises = remember(details.url, details.franchises) {
        details.franchises.distinctBy { "${it.url}:${it.title}" }
    }
    val related = remember(details.url) { details.related.distinctBy { it.url } }
    val shareLabel = stringResource(R.string.share)
    val scope = rememberCoroutineScope()
    val translators = remember(details.translators, details.voiceRatings, settings.sortVoices) {
        if (!settings.sortVoices) details.translators else details.translators.sortedByDescending { voice ->
            details.voiceRatings.firstOrNull { it.title == voice.name }?.rating ?: 0f
        }
    }
    val playbackDetails = remember(details, translators) {
        if (translators === details.translators) details else details.copy(translators = translators)
    }
    val series = details.mediaType == "TVSeries" || details.seasons.isNotEmpty()
    var translator by remember(details.url) {
        mutableStateOf(preferredTranslator(translators, state.resumeTranslatorId))
    }
    var selectedSeasonId by remember(details.url) {
        mutableStateOf(state.resumeSeasonId ?: details.seasons.firstOrNull()?.id)
    }
    // Keep episodes synchronized with the active translator (including when sortVoices reorders
    // or a different voice-over was resumed last time).
    LaunchedEffect(details.url, translator?.id, series) {
        val voice = translator ?: return@LaunchedEffect
        if (wantsEpisodes(series, state.episodesTranslatorId, voice.id)) {
            model.loadEpisodes(voice)
        }
    }
    LaunchedEffect(details.seasons, state.episodesTranslatorId, translator?.id) {
        if (state.episodesTranslatorId == translator?.id &&
            (selectedSeasonId == null || details.seasons.none { it.id == selectedSeasonId })
        ) {
            selectedSeasonId = state.resumeSeasonId
                ?.takeIf { id -> details.seasons.any { it.id == id } }
                ?: details.seasons.firstOrNull()?.id
        }
    }

    var descExpanded by remember(details.url) { mutableStateOf(false) }
    var scheduleExpanded by remember(details.url) { mutableStateOf(false) }
    var descOverflows by remember(details.url) { mutableStateOf(false) }
    var showFavorites by remember(details.url) { mutableStateOf(false) }
    var showPlayback by remember(details.url) { mutableStateOf(false) }
    var showRating by remember(details.url) { mutableStateOf(false) }
    val context = LocalContext.current

    LaunchedEffect(state.detailAction) {
        when (state.detailAction) {
            DetailAction.Favorites -> showFavorites = true
            DetailAction.Comments -> model.loadComments()
            DetailAction.Rating -> showRating = true
            null -> return@LaunchedEffect
        }
        model.consumeDetailAction()
    }
    var selectedQuality by remember(state.preparedStream, settings.qualityMode, settings.lastQuality) {
        mutableStateOf(
            state.preparedStream?.let {
                selectStream(it, settings.qualityMode, settings.lastQuality.takeIf { _ -> settings.saveQuality })
            },
        )
    }
    val selectedSeason = details.seasons.firstOrNull { it.id == selectedSeasonId }
        ?: details.seasons.firstOrNull()
    val previewEpisode = selectedSeason?.episodes?.firstOrNull {
        it.id == state.resumeEpisodeId && selectedSeason.id == state.resumeSeasonId
    } ?: selectedSeason?.episodes?.firstOrNull()

    LaunchedEffect(
        showPlayback,
        translator?.id,
        state.episodesTranslatorId,
        selectedSeason?.id,
        previewEpisode?.id,
    ) {
        val voice = translator ?: return@LaunchedEffect
        if (!showPlayback) return@LaunchedEffect
        if (!series) {
            model.preparePlayback(voice)
        } else if (state.episodesTranslatorId == voice.id && selectedSeason != null && previewEpisode != null) {
            model.preparePlayback(voice, selectedSeason.id, previewEpisode.id)
        }
    }

    BackHandler { model.closeDetails() }

    val focusMemory = rememberSaveable(details.url, saver = TvFocusMemory.Saver) { TvFocusMemory() }
    focusMemory.destination = details.url
    focusMemory.fallback = "details:play"
    val pageFocus = remember { FocusRequester() }
    val clearError = { model.clearError(); if (isTv) runCatching { pageFocus.requestFocus() }; Unit }
    val scrollBehavior = if (isTv) null else TopAppBarDefaults.enterAlwaysScrollBehavior()
    val reducedMotion = LocalReducedMotion.current
    val backgroundColor = MaterialTheme.colorScheme.background

    val preferredQuality = settings.lastQuality.takeIf { settings.saveQuality }
    val canPlay = translators.isNotEmpty() && !state.playbackLoading
    val resumePoint = if (series) {
        details.seasons.firstOrNull { it.id == state.resumeSeasonId }?.let { season ->
            season.episodes.firstOrNull { it.id == state.resumeEpisodeId }?.let { episode -> season to episode }
        }
    } else null
    val filmProgress = if (!series) state.mediaProgress[0L to 0L] else null

    fun playDirectly(voice: Translator, seasonId: Long?, episodeId: Long?) {
        model.startPlayback(voice, preferredQuality, settings.qualityMode, seasonId, episodeId)
    }

    val onPrimaryPlay = {
        val voice = translator
        if (voice != null) {
            if (settings.askQuality) {
                showPlayback = true
            } else {
                val seasonId = if (series) selectedSeason?.id else null
                val episodeId = if (series) previewEpisode?.id else null
                if (!series || (seasonId != null && episodeId != null)) {
                    playDirectly(voice, seasonId, episodeId)
                } else {
                    showPlayback = true
                }
            }
        }
    }

    val onResume = {
        val voice = preferredTranslator(translators, state.resumeTranslatorId)
        val point = resumePoint
        if (voice != null && point != null) {
            translator = voice
            selectedSeasonId = point.first.id
            playDirectly(voice, point.first.id, point.second.id)
        }
    }

    Scaffold(
        modifier = scrollBehavior?.let { Modifier.nestedScroll(it.nestedScrollConnection) } ?: Modifier,
        topBar = {
            if (!isTv) {
                CenterAlignedTopAppBar(
                    title = { Text(details.title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                    scrollBehavior = scrollBehavior,
                    navigationIcon = {
                        IconButton(model::closeDetails) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
                        }
                    },
                )
            }
        },
    ) { padding ->
        CompositionLocalProvider(LocalTvFocusMemory provides (if (isTv) focusMemory else null)) {
            Box(Modifier.padding(padding).fillMaxSize()) {
                // Soft hero backdrop on phone and tablet; skipped on TV to avoid full-screen alpha
                // overdraw on low-fill-rate television GPUs.
                if (!isTv) {
                    (details.posterHqUrl ?: details.posterUrl)?.let { backdropUrl ->
                        Box(Modifier.fillMaxWidth().height(260.dp)) {
                            AsyncImage(
                                model = backdropUrl,
                                contentDescription = null,
                                modifier = Modifier.fillMaxSize().alpha(0.22f),
                                contentScale = ContentScale.Crop,
                            )
                            Box(
                                Modifier
                                    .fillMaxSize()
                                    .background(
                                        Brush.verticalGradient(
                                            listOf(
                                                backgroundColor.copy(alpha = 0.25f),
                                                backgroundColor.copy(alpha = 0.82f),
                                                backgroundColor,
                                            ),
                                        ),
                                    ),
                            )
                        }
                    }
                }

                key(details.url) {
                    val listState = rememberLazyListState()
                    TvFocusPivot {
                        LazyColumn(
                            state = listState,
                            modifier = Modifier
                                .widthIn(max = 1200.dp)
                                .fillMaxSize()
                                .align(Alignment.TopCenter)
                                .then(if (isTv) Modifier.focusRequester(pageFocus).focusRestorer() else Modifier)
                                .focusGroup(),
                            contentPadding = if (isTv) {
                                PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL)
                            } else {
                                PaddingValues(if (wideContent) 24.dp else 16.dp)
                            },
                            verticalArrangement = Arrangement.spacedBy(if (isTv) 12.dp else 18.dp),
                        ) {
                            item("hero") {
                                DetailsHeroHeader(
                                    details = details,
                                    isTv = isTv,
                                    wideContent = wideContent,
                                    canPlay = canPlay,
                                    playbackLoading = state.playbackLoading,
                                    resumePoint = resumePoint,
                                    filmProgress = filmProgress,
                                    listState = listState,
                                    reducedMotion = reducedMotion,
                                    scope = scope,
                                    onBack = model::closeDetails,
                                    onPlay = onPrimaryPlay,
                                    onResume = onResume,
                                    onFavorite = { showFavorites = true },
                                    onTrailer = model::loadTrailer,
                                    onRate = { showRating = true },
                                    onComments = { model.loadComments() },
                                    onShare = {
                                        context.startActivity(
                                            Intent.createChooser(
                                                Intent(Intent.ACTION_SEND).apply {
                                                    type = "text/plain"
                                                    putExtra(Intent.EXTRA_TEXT, details.url)
                                                },
                                                shareLabel,
                                            ),
                                        )
                                    },
                                )
                            }

                            // Inline translation, season and episode browser directly on the details page.
                            if (series && translators.isNotEmpty()) {
                                item("inline-series-browser") {
                                    InlineSeriesBrowser(
                                        translators = translators,
                                        selectedTranslator = translator,
                                        seasons = details.seasons,
                                        selectedSeason = selectedSeason,
                                        episodesLoading = state.episodesTranslatorId != translator?.id,
                                        resumeSeasonId = state.resumeSeasonId,
                                        resumeEpisodeId = state.resumeEpisodeId,
                                        mediaProgress = state.mediaProgress,
                                        playbackLoading = state.playbackLoading,
                                        isTv = isTv,
                                        onChooseTranslator = { voice ->
                                            translator = voice
                                            selectedSeasonId = null
                                            model.loadEpisodes(voice)
                                        },
                                        onChooseSeason = { selectedSeasonId = it },
                                        onPlayEpisode = { seasonId, episodeId ->
                                            val voice = translator ?: return@InlineSeriesBrowser
                                            if (settings.askQuality) {
                                                selectedSeasonId = seasonId
                                                showPlayback = true
                                            } else {
                                                playDirectly(voice, seasonId, episodeId)
                                            }
                                        },
                                    )
                                }
                            } else if (!series && translators.size > 1) {
                                item("inline-translators") {
                                    ChoiceRow(
                                        title = stringResource(R.string.translation),
                                        values = translators,
                                        selected = translator,
                                        label = { it.label() },
                                        itemKey = { it.id },
                                        choose = { translator = it },
                                        isTv = isTv,
                                    )
                                }
                            }

                            if (details.description.isNotBlank()) {
                                item("description") {
                                    Column {
                                        Text(
                                            text = details.description,
                                            style = MaterialTheme.typography.bodyLarge,
                                            maxLines = if (descExpanded) Int.MAX_VALUE else 6,
                                            overflow = TextOverflow.Ellipsis,
                                            onTextLayout = { if (!descExpanded) descOverflows = it.hasVisualOverflow },
                                        )
                                        if (descExpanded || descOverflows) {
                                            val label = stringResource(if (descExpanded) R.string.collapse else R.string.more)
                                            if (isTv) {
                                                TvButton({ descExpanded = !descExpanded }, Modifier.padding(top = 8.dp)) { TvText(label) }
                                            } else {
                                                TextButton({ descExpanded = !descExpanded }) { Text(label) }
                                            }
                                        }
                                    }
                                }
                            }

                            if (links.isNotEmpty()) {
                                item("links") {
                                    LazyRow(
                                        contentPadding = PaddingValues(vertical = 4.dp),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        items(links, key = { "${it.url}:${it.name}" }) { link ->
                                            LinkChip(link.name, isTv) { model.openDiscoveryPath(Tab.Search, link.name, link.url) }
                                        }
                                    }
                                }
                            }

                            if (franchises.size > 1) {
                                item("franchises") {
                                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text(
                                            stringResource(R.string.franchise),
                                            style = if (isTv) MaterialTheme.typography.titleLarge else MaterialTheme.typography.titleMedium,
                                            modifier = Modifier.sectionHeading(),
                                        )
                                        LazyRow(
                                            contentPadding = PaddingValues(vertical = 4.dp),
                                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        ) {
                                            items(franchises, key = { "${it.url}:${it.title}" }) { part ->
                                                val openPart = {
                                                    if (!part.current && part.url.isNotBlank()) model.openDetails(part.url)
                                                }
                                                val enabled = part.current || part.url.isNotBlank()
                                                if (isTv) {
                                                    TvFilterChip(
                                                        selected = part.current,
                                                        onClick = openPart,
                                                        enabled = enabled,
                                                        modifier = Modifier.widthIn(min = 200.dp, max = 300.dp),
                                                        scale = SelectableChipScale.None,
                                                        trailingIcon = if (!part.current) {
                                                            { TvIcon(Icons.Default.ChevronRight, contentDescription = null) }
                                                        } else null,
                                                    ) { TvText(part.title, maxLines = 1, overflow = TextOverflow.Ellipsis) }
                                                } else {
                                                    MovoChoiceChip(
                                                        selected = part.current,
                                                        onClick = openPart,
                                                        enabled = enabled,
                                                        label = { Text(part.title, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge) },
                                                        trailingIcon = if (!part.current) {
                                                            { Icon(Icons.Default.ChevronRight, contentDescription = null) }
                                                        } else null,
                                                        modifier = Modifier.widthIn(min = 140.dp, max = 280.dp),
                                                    )
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if (people.isNotEmpty()) {
                                item("people") {
                                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text(stringResource(R.string.people), style = MaterialTheme.typography.titleLarge, modifier = Modifier.sectionHeading())
                                        LazyRow(
                                            contentPadding = PaddingValues(vertical = 4.dp),
                                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        ) {
                                            items(people, key = { "${it.url}:${it.name}" }) { person ->
                                                LinkChip(person.name, isTv, enabled = person.url.isNotBlank(), icon = Icons.Default.Person) {
                                                    model.openActor(person.url)
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if (details.schedules.isNotEmpty()) {
                                item("schedules") {
                                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        val toggleIcon = if (scheduleExpanded) Icons.Default.ExpandLess else Icons.Default.ExpandMore
                                        val toggleLabel = stringResource(if (scheduleExpanded) R.string.collapse else R.string.more)
                                        if (isTv) {
                                            TvListItem(
                                                selected = false,
                                                onClick = { scheduleExpanded = !scheduleExpanded },
                                                headlineContent = { TvText(stringResource(R.string.schedule), style = MaterialTheme.typography.titleLarge) },
                                                trailingContent = { TvIcon(toggleIcon, toggleLabel) },
                                                modifier = Modifier.fillMaxWidth().sectionHeading(),
                                                scale = ListItemScale.None,
                                            )
                                        } else {
                                            Row(
                                                Modifier.fillMaxWidth().clickable(onClickLabel = toggleLabel) { scheduleExpanded = !scheduleExpanded },
                                                verticalAlignment = Alignment.CenterVertically,
                                            ) {
                                                Text(stringResource(R.string.schedule), style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f).sectionHeading())
                                                Icon(toggleIcon, null, Modifier.padding(12.dp))
                                            }
                                        }
                                        if (scheduleExpanded) {
                                            details.schedules.forEach { group ->
                                                if (group.name.isNotBlank()) Text(group.name, style = MaterialTheme.typography.titleMedium)
                                                group.items.forEach { episode ->
                                                    val watchedIcon = if (episode.watched) Icons.Default.CheckCircle else Icons.Default.RadioButtonUnchecked
                                                    val watchedLabel = stringResource(if (episode.watched) R.string.mark_unwatched else R.string.mark_watched)
                                                    val subtitle = listOfNotNull(episode.originalTitle, episode.date).joinToString(" • ")
                                                    if (isTv) {
                                                        TvListItem(
                                                            selected = false,
                                                            onClick = { model.toggleSchedule(episode) },
                                                            enabled = episode.id.isNotBlank(),
                                                            headlineContent = { TvText("${episode.episode}  ${episode.title}") },
                                                            supportingContent = { if (subtitle.isNotBlank()) TvText(subtitle) },
                                                            trailingContent = { TvIcon(watchedIcon, watchedLabel) },
                                                            modifier = Modifier.fillMaxWidth(),
                                                            scale = ListItemScale.None,
                                                        )
                                                    } else {
                                                        ListItem(
                                                            headlineContent = { Text("${episode.episode}  ${episode.title}") },
                                                            supportingContent = { if (subtitle.isNotBlank()) Text(subtitle) },
                                                            trailingContent = {
                                                                IconButton({ model.toggleSchedule(episode) }, enabled = episode.id.isNotBlank()) {
                                                                    Icon(watchedIcon, watchedLabel)
                                                                }
                                                            },
                                                            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                                        )
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if (collectionLinks.isNotEmpty()) {
                                item("collections") {
                                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text(stringResource(R.string.from_collections), style = MaterialTheme.typography.titleLarge, modifier = Modifier.sectionHeading())
                                        LazyRow(
                                            contentPadding = PaddingValues(vertical = 4.dp),
                                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                                        ) {
                                            items(collectionLinks, key = { "${it.url}:${it.name}" }) { link ->
                                                LinkChip(link.name, isTv) { model.openDiscoveryPath(Tab.Collections, link.name, link.url) }
                                            }
                                        }
                                    }
                                }
                            }

                            if (related.isNotEmpty()) {
                                item("related") {
                                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text(stringResource(R.string.related), style = MaterialTheme.typography.titleLarge, modifier = Modifier.sectionHeading())
                                        LazyRow(
                                            contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
                                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                                        ) {
                                            items(related, key = { it.url }) { item ->
                                                Box(Modifier.width(if (isTv) 156.dp else 132.dp)) {
                                                    MediaCard(item, isTv) { model.openDetails(item.url) }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                if (state.loading) {
                    LinearProgressIndicator(Modifier.fillMaxWidth().align(Alignment.TopCenter))
                }
                state.error?.let {
                    ErrorBanner(
                        it,
                        clearError,
                        Modifier.align(Alignment.BottomCenter),
                        retry = { model.openDetails(details.url, forceRefresh = true) },
                        isTv = isTv,
                    )
                }
                if (state.openingUrl != null) OpeningOverlay()
            }
        }
    }

    if (showFavorites) {
        FavoriteFoldersSheet(
            isTv = isTv,
            groups = state.favoriteGroups,
            selectedIds = details.favoriteCategoryIds,
            loading = state.loading,
            error = state.error,
            dismiss = { showFavorites = false },
            toggle = model::toggleFavorite,
        )
    }
    if (showPlayback) {
        PlaybackSheet(
            isTv = isTv,
            details = playbackDetails,
            series = series,
            translator = translator,
            selectedSeasonId = selectedSeasonId,
            preparedStream = state.preparedStream,
            selectedQuality = selectedQuality,
            mediaProgress = state.mediaProgress,
            loading = state.playbackLoading,
            episodesLoading = series && state.episodesTranslatorId != translator?.id,
            error = state.error,
            dismiss = {
                showPlayback = false
                model.cancelPlaybackPreparation()
            },
            chooseTranslator = {
                model.cancelPlaybackPreparation()
                translator = it
                selectedSeasonId = null
                if (series) model.loadEpisodes(it)
            },
            chooseSeason = {
                model.cancelPlaybackPreparation()
                selectedSeasonId = it
            },
            chooseQuality = { selectedQuality = it },
            play = { season, episode ->
                val voice = translator
                val quality = selectedQuality
                if (voice != null && quality != null) {
                    showPlayback = false
                    if (settings.saveQuality) scope.launch { context.save(Keys.LAST_QUALITY, quality.quality) }
                    model.startPlayback(voice, quality.quality, settings.qualityMode, season, episode)
                }
            },
        )
    }
    if (showRating) {
        RatingDialog(
            isTv = isTv,
            dismiss = { showRating = false },
            submit = { score -> showRating = false; model.rate(score) },
        )
    }
    state.actor?.let { ActorDialog(it, isTv, model) }
    state.comments?.let { CommentsDialog(it, state.loading, state.error, isTv, model) }
}

@Composable
private fun DetailsHeroHeader(
    details: MediaDetails,
    isTv: Boolean,
    wideContent: Boolean,
    canPlay: Boolean,
    playbackLoading: Boolean,
    resumePoint: Pair<Season, Episode>?,
    filmProgress: ProgressSnapshot?,
    listState: androidx.compose.foundation.lazy.LazyListState,
    reducedMotion: Boolean,
    scope: kotlinx.coroutines.CoroutineScope,
    onBack: () -> Unit,
    onPlay: () -> Unit,
    onResume: () -> Unit,
    onFavorite: () -> Unit,
    onTrailer: () -> Unit,
    onRate: () -> Unit,
    onComments: () -> Unit,
    onShare: () -> Unit,
) {
    val fold = LocalFold.current?.takeIf { it.orientation == FoldingFeature.Orientation.VERTICAL }
    var rowLeft by remember { mutableStateOf<Float?>(null) }
    val density = LocalDensity.current
    val posterWidth = if (isTv) 156.dp else if (wideContent) 180.dp else 128.dp
    val leftPane = fold?.let { hinge ->
        rowLeft?.let { left -> with(density) { (hinge.bounds.left - left).toDp() } }
    }?.takeIf { it > posterWidth + 18.dp }
    val favoriteIcon = if (details.favoriteCategoryIds.isEmpty()) Icons.Default.FavoriteBorder else Icons.Default.Favorite

    Column(
        Modifier
            .onGloballyPositioned { rowLeft = it.positionInWindow().x }
            .then(
                if (isTv) {
                    Modifier.onFocusChanged {
                        if (it.hasFocus && listState.canScrollBackward) {
                            scope.launch {
                                if (reducedMotion) listState.scrollToItem(0) else listState.animateScrollToItem(0)
                            }
                        }
                    }
                } else Modifier,
            ),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (isTv) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(18.dp),
            ) {
                TvIconButton(onBack, Modifier.tvFocusMemory("details:back")) {
                    TvIcon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
                }
                Text(
                    details.title,
                    style = MaterialTheme.typography.headlineMedium,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Box(if (leftPane != null) Modifier.width(leftPane - 18.dp) else Modifier) {
                val tile = placeholderTile()
                AsyncImage(
                    model = details.posterHqUrl ?: details.posterUrl,
                    contentDescription = null,
                    modifier = Modifier
                        .width(posterWidth)
                        .aspectRatio(2f / 3f)
                        .clip(RoundedCornerShape(if (isTv) 16.dp else 14.dp)),
                    placeholder = tile,
                    error = tile,
                    fallback = tile,
                    contentScale = ContentScale.Crop,
                )
            }
            if (fold != null) Spacer(Modifier.width(fold.seamWidth()))
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!isTv) {
                    Text(
                        details.title,
                        style = MaterialTheme.typography.headlineSmall,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                details.originalTitle?.let {
                    Text(
                        it,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        style = if (isTv) MaterialTheme.typography.bodyLarge else MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                val metadata = listOfNotNull(
                    details.year?.toString(),
                    details.duration,
                    details.genres.take(3).joinToString().ifBlank { null },
                ).joinToString(" • ")
                if (metadata.isNotEmpty()) {
                    Text(
                        metadata,
                        style = if (isTv) MaterialTheme.typography.bodyLarge else MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                RatingRow(details)
                if (isTv) {
                    TvDetailActionRow(
                        canPlay = canPlay,
                        loading = playbackLoading,
                        hasResume = resumePoint != null,
                        favoriteIcon = favoriteIcon,
                        trailerAvailable = details.trailerAvailable,
                        ratingPosted = details.ratingPosted,
                        onPlay = onPlay,
                        onResume = onResume,
                        onFavorite = onFavorite,
                        onTrailer = onTrailer,
                        onRate = onRate,
                        onComments = onComments,
                    )
                }
                resumePoint?.let { (season, episode) ->
                    Text(
                        stringResource(R.string.continue_watching, "${season.title} • ${episode.title}"),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
                if (filmProgress != null && filmProgress.positionMs > 0L) {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(
                            stringResource(R.string.resume_at, formatTime(filmProgress.positionMs)),
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                        if (filmProgress.fraction > 0f) {
                            LinearProgressIndicator(
                                progress = { filmProgress.fraction },
                                modifier = Modifier.fillMaxWidth().height(4.dp).clip(RoundedCornerShape(2.dp)),
                            )
                        }
                    }
                }
            }
        }
        if (!isTv) {
            val haptics = LocalHapticFeedback.current
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Button(
                        onClick = onPlay,
                        enabled = canPlay,
                        modifier = Modifier.weight(1f),
                    ) {
                        if (playbackLoading) {
                            CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = LocalContentColor.current)
                        } else {
                            Icon(Icons.Default.PlayArrow, contentDescription = null)
                        }
                        Spacer(Modifier.width(6.dp))
                        Text(stringResource(R.string.play))
                    }
                    if (resumePoint != null) {
                        FilledTonalButton(
                            onClick = onResume,
                            enabled = canPlay,
                            modifier = Modifier.weight(1f),
                        ) {
                            Icon(Icons.Default.PlayArrow, contentDescription = null)
                            Spacer(Modifier.width(4.dp))
                            Text(stringResource(R.string.resume_watching))
                        }
                    }
                }
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    DetailActionTile(
                        icon = favoriteIcon,
                        label = stringResource(R.string.favorite),
                        highlighted = details.favoriteCategoryIds.isNotEmpty(),
                        onClick = {
                            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                            onFavorite()
                        },
                        modifier = Modifier.weight(1f),
                    )
                    if (details.trailerAvailable) {
                        DetailActionTile(
                            icon = Icons.Default.Movie,
                            label = stringResource(R.string.trailer),
                            onClick = onTrailer,
                            modifier = Modifier.weight(1f),
                        )
                    }
                    DetailActionTile(
                        icon = Icons.Default.StarRate,
                        label = stringResource(R.string.rate_title),
                        enabled = !details.ratingPosted,
                        onClick = onRate,
                        modifier = Modifier.weight(1f),
                    )
                    DetailActionTile(
                        icon = Icons.AutoMirrored.Filled.Comment,
                        label = stringResource(R.string.comments),
                        onClick = onComments,
                        modifier = Modifier.weight(1f),
                    )
                    DetailActionTile(
                        icon = Icons.Default.Share,
                        label = stringResource(R.string.share),
                        onClick = onShare,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }
}

@Composable
private fun DetailActionTile(
    icon: ImageVector,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    highlighted: Boolean = false,
) {
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier,
        shape = MaterialTheme.shapes.medium,
        color = if (highlighted) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerHigh,
        contentColor = when {
            !enabled -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
            highlighted -> MaterialTheme.colorScheme.onSecondaryContainer
            else -> MaterialTheme.colorScheme.onSurface
        },
    ) {
        Column(
            Modifier.padding(horizontal = 4.dp, vertical = 10.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Icon(icon, contentDescription = null, modifier = Modifier.size(20.dp))
            Text(
                label,
                style = MaterialTheme.typography.labelSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun TvDetailActionRow(
    canPlay: Boolean,
    loading: Boolean,
    hasResume: Boolean,
    favoriteIcon: ImageVector,
    trailerAvailable: Boolean,
    ratingPosted: Boolean,
    onPlay: () -> Unit,
    onResume: () -> Unit,
    onFavorite: () -> Unit,
    onTrailer: () -> Unit,
    onRate: () -> Unit,
    onComments: () -> Unit,
) {
    Row(
        Modifier.padding(top = 8.dp).focusRestorer().focusGroup(),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TvButton(
            onClick = onPlay,
            enabled = canPlay,
            modifier = Modifier.tvFocusMemory("details:play"),
            colors = TvButtonDefaults.colors(
                containerColor = TvMaterialTheme.colorScheme.primary,
                contentColor = TvMaterialTheme.colorScheme.onPrimary,
            ),
        ) {
            if (loading) {
                CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = androidx.tv.material3.LocalContentColor.current)
            } else {
                TvIcon(Icons.Default.PlayArrow, contentDescription = null)
            }
            Spacer(Modifier.width(8.dp))
            TvText(stringResource(R.string.play))
        }
        if (hasResume) {
            TvButton(onClick = onResume, enabled = canPlay, modifier = Modifier.tvFocusMemory("details:continue")) {
                TvIcon(Icons.Default.PlayArrow, contentDescription = null)
                Spacer(Modifier.width(8.dp))
                TvText(stringResource(R.string.resume_watching))
            }
        }
        TvIconButton(onFavorite, Modifier.tvFocusMemory("details:favorite")) {
            TvIcon(favoriteIcon, stringResource(R.string.favorite))
        }
        if (trailerAvailable) {
            TvIconButton(onTrailer, Modifier.tvFocusMemory("details:trailer")) {
                TvIcon(Icons.Default.Movie, stringResource(R.string.trailer))
            }
        }
        TvIconButton(onRate, Modifier.tvFocusMemory("details:rate"), enabled = !ratingPosted) {
            TvIcon(Icons.Default.StarRate, stringResource(R.string.rate_title))
        }
        TvIconButton(onComments, Modifier.tvFocusMemory("details:comments")) {
            TvIcon(Icons.AutoMirrored.Filled.Comment, stringResource(R.string.comments))
        }
    }
}

@Composable
private fun InlineSeriesBrowser(
    translators: List<Translator>,
    selectedTranslator: Translator?,
    seasons: List<Season>,
    selectedSeason: Season?,
    episodesLoading: Boolean,
    resumeSeasonId: Long?,
    resumeEpisodeId: Long?,
    mediaProgress: Map<Pair<Long, Long>, ProgressSnapshot>,
    playbackLoading: Boolean,
    isTv: Boolean,
    onChooseTranslator: (Translator) -> Unit,
    onChooseSeason: (Long) -> Unit,
    onPlayEpisode: (Long, Long) -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        ChoiceRow(
            title = stringResource(R.string.translation),
            values = translators,
            selected = selectedTranslator,
            label = { it.label() },
            itemKey = { it.id },
            choose = onChooseTranslator,
            isTv = isTv,
        )
        if (episodesLoading) {
            Row(
                Modifier.padding(vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                Text(stringResource(R.string.loading_content), style = MaterialTheme.typography.bodyMedium)
            }
        } else if (seasons.isNotEmpty() && selectedSeason != null) {
            if (seasons.size > 1) {
                ChoiceRow(
                    title = stringResource(R.string.season),
                    values = seasons,
                    selected = selectedSeason,
                    label = { it.title },
                    itemKey = { it.id },
                    choose = { onChooseSeason(it.id) },
                    isTv = isTv,
                )
            }
            Text(
                stringResource(R.string.episode),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.sectionHeading(),
            )
            LazyRow(
                contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                modifier = if (isTv) Modifier.focusRestorer().focusGroup() else Modifier,
            ) {
                items(selectedSeason.episodes, key = { "${selectedSeason.id}:${it.id}" }) { episode ->
                    val progress = mediaProgress[selectedSeason.id to episode.id]
                    val isResume = selectedSeason.id == resumeSeasonId && episode.id == resumeEpisodeId
                    EpisodeTile(
                        episode = episode,
                        isResume = isResume,
                        progress = progress,
                        enabled = !playbackLoading,
                        isTv = isTv,
                        onClick = { onPlayEpisode(selectedSeason.id, episode.id) },
                    )
                }
            }
        }
    }
}

@Composable
private fun EpisodeTile(
    episode: Episode,
    isResume: Boolean,
    progress: ProgressSnapshot?,
    enabled: Boolean,
    isTv: Boolean,
    onClick: () -> Unit,
) {
    val contentAlpha = if (episode.watched) 0.65f else 1f
    val subtitle = when {
        progress != null && progress.positionMs > 0L -> stringResource(R.string.resume_at, formatTime(progress.positionMs))
        episode.watched -> stringResource(R.string.watched)
        isResume -> stringResource(R.string.resume_watching)
        else -> ""
    }
    val tileContent: @Composable () -> Unit = {
        Column(
            Modifier.width(if (isTv) 180.dp else 148.dp).padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(
                    episode.title,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    style = MaterialTheme.typography.titleSmall,
                    modifier = Modifier.weight(1f).alpha(contentAlpha),
                )
                if (episode.watched) {
                    Icon(
                        Icons.Default.CheckCircle,
                        contentDescription = stringResource(R.string.watched),
                        tint = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.size(16.dp),
                    )
                } else {
                    Icon(
                        Icons.Default.PlayArrow,
                        contentDescription = null,
                        tint = if (isResume) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
            Text(
                subtitle,
                minLines = 1,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.labelSmall,
                color = if (isResume || (progress != null && progress.positionMs > 0L)) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
            )
            if (progress != null && progress.fraction > 0f) {
                LinearProgressIndicator(
                    progress = { progress.fraction },
                    modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)),
                )
            }
        }
    }
    if (isTv) {
        TvCard(onClick = { if (enabled) onClick() }) { tileContent() }
    } else {
        Card(
            onClick = onClick,
            enabled = enabled,
            shape = MaterialTheme.shapes.medium,
            colors = CardDefaults.cardColors(
                containerColor = if (isResume) MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.45f)
                else MaterialTheme.colorScheme.surfaceContainerHigh,
            ),
        ) { tileContent() }
    }
}

@Composable
private fun LinkChip(
    label: String,
    isTv: Boolean,
    enabled: Boolean = true,
    icon: ImageVector? = null,
    onClick: () -> Unit,
) {
    if (isTv) {
        TvAssistChip(
            onClick = onClick,
            enabled = enabled,
            leadingIcon = icon?.let { { TvIcon(it, null) } },
        ) { TvText(label) }
    } else {
        AssistChip(
            onClick = onClick,
            label = { Text(label) },
            enabled = enabled,
            leadingIcon = icon?.let { { Icon(it, null) } },
        )
    }
}

internal fun wantsEpisodes(series: Boolean, listedFor: Long?, translatorId: Long) =
    series && translatorId != listedFor

internal fun preferredTranslator(translators: List<Translator>, translatorId: Long?) =
    translators.firstOrNull { it.id == translatorId } ?: translators.firstOrNull()

@Composable
internal fun Translator.label(): String {
    val premiumTag = stringResource(R.string.tag_premium)
    val alreadyNamedPremium = name.contains(premiumTag, ignoreCase = true) ||
        name.contains("премиум", ignoreCase = true) ||
        name.contains("premium", ignoreCase = true)
    return listOfNotNull(
        name,
        premiumTag.takeIf { premium && !alreadyNamedPremium },
        stringResource(R.string.tag_camrip).takeIf { camrip },
        stringResource(R.string.tag_ads).takeIf { hasAds },
        stringResource(R.string.tag_director_cut).takeIf { directorCut },
    ).joinToString(" · ")
}

@Composable
private fun RatingRow(details: MediaDetails) {
    val plain = if (details.ratings.isEmpty()) {
        listOfNotNull(
            details.ratingImdb?.let { stringResource(R.string.rating_imdb, it) },
            details.ratingKp?.let { stringResource(R.string.rating_kp, it) },
        )
    } else {
        emptyList()
    }
    val ratings = (
        listOfNotNull(details.ratingRezka?.let { stringResource(R.string.rating_rezka, it) }) +
            plain +
            details.ratings.map { rating ->
                buildString {
                    append(rating.name)
                    append(' ')
                    append(rating.value)
                    rating.votes?.let { append(" ($it)") }
                }
            }
        ).distinct()
    if (ratings.isNotEmpty()) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            ratings.forEach { badge ->
                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = MaterialTheme.colorScheme.secondaryContainer,
                    contentColor = MaterialTheme.colorScheme.onSecondaryContainer,
                ) {
                    Row(
                        Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Icon(Icons.Default.Star, null, Modifier.size(13.dp))
                        Text(badge, style = MaterialTheme.typography.labelMedium)
                    }
                }
            }
        }
    }
}
