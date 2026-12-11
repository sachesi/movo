@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app.details

import androidx.compose.foundation.LocalOverscrollFactory
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Comment
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.FavoriteBorder
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.ThumbUp
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.ListItemScale
import coil3.compose.AsyncImage
import org.movo.app.R
import org.movo.app.core.ActorDetails
import org.movo.app.core.CommentsPage
import org.movo.app.core.FavoriteGroup
import org.movo.app.core.MediaDetails
import org.movo.app.core.MediaItem
import org.movo.app.core.MovoViewModel
import org.movo.app.core.ProgressSnapshot
import org.movo.app.core.StreamBundle
import org.movo.app.core.StreamEntry
import org.movo.app.core.Translator
import org.movo.app.player.formatTime
import org.movo.app.player.label
import org.movo.app.ui.AdaptiveModal
import org.movo.app.ui.ChoiceRow
import org.movo.app.ui.Empty
import org.movo.app.ui.TvButton
import org.movo.app.ui.TvListItem
import org.movo.app.ui.placeholderTile
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvInitialFocus
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Text as TvText

@Composable
internal fun RatingDialog(
    isTv: Boolean,
    dismiss: () -> Unit,
    submit: (Int) -> Unit,
) {
    var picked by remember { mutableIntStateOf(0) }
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.rate_title)) },
        text = {
            // Two rows of 5 buttons fit every screen without awkward horizontal scrolling.
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf(1..5, 6..10).forEach { range ->
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        range.forEach { score ->
                            val isSelected = picked == score
                            if (isTv) {
                                TvButton(
                                    onClick = { picked = score },
                                    modifier = Modifier.weight(1f).tvInitialFocus(score == 1),
                                    colors = if (isSelected) {
                                        TvButtonDefaults.colors(
                                            containerColor = TvMaterialTheme.colorScheme.primary,
                                            contentColor = TvMaterialTheme.colorScheme.onPrimary,
                                        )
                                    } else {
                                        TvButtonDefaults.colors()
                                    },
                                ) { TvText(score.toString()) }
                            } else if (isSelected) {
                                Button(
                                    onClick = { picked = score },
                                    modifier = Modifier.weight(1f),
                                    contentPadding = PaddingValues(horizontal = 0.dp),
                                ) { Text(score.toString()) }
                            } else {
                                FilledTonalButton(
                                    onClick = { picked = score },
                                    modifier = Modifier.weight(1f),
                                    contentPadding = PaddingValues(horizontal = 0.dp),
                                ) { Text(score.toString()) }
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            val haptics = LocalHapticFeedback.current
            val enabled = picked in 1..10
            val confirmAction = {
                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                submit(picked)
            }
            if (isTv) {
                TvButton(confirmAction, enabled = enabled) { TvText(stringResource(R.string.confirm)) }
            } else {
                Button(confirmAction, enabled = enabled) { Text(stringResource(R.string.confirm)) }
            }
        },
        dismissButton = {
            if (isTv) TvButton(dismiss) { TvText(stringResource(R.string.cancel)) }
            else TextButton(dismiss) { Text(stringResource(R.string.cancel)) }
        },
    )
}

@Composable
internal fun ActorDialog(actor: ActorDetails, isTv: Boolean, model: MovoViewModel) {
    AdaptiveModal(isTv, model::closeActor) {
        Column(Modifier.fillMaxHeight(if (isTv) 1f else .9f).padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                val tile = placeholderTile()
                AsyncImage(
                    actor.photoUrl,
                    null,
                    Modifier.width(120.dp).aspectRatio(2f / 3f).clip(RoundedCornerShape(12.dp)),
                    placeholder = tile,
                    error = tile,
                    fallback = tile,
                    contentScale = ContentScale.Crop,
                )
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(actor.name, style = MaterialTheme.typography.headlineSmall, modifier = Modifier.sectionHeading())
                    actor.originalName?.let { Text(it, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                    actor.birthDate?.let { Text(stringResource(R.string.born, it), style = MaterialTheme.typography.bodyMedium) }
                    actor.birthPlace?.let { Text(it, style = MaterialTheme.typography.bodyMedium) }
                    actor.height?.let { Text(it, style = MaterialTheme.typography.bodyMedium) }
                    if (actor.careers.isNotEmpty()) {
                        Text(actor.careers.joinToString(), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (actor.roles.isEmpty()) {
                    items(actor.films.distinctBy { it.url }, key = { it.url }) { film -> ActorFilmRow(film, isTv, model) }
                } else {
                    actor.roles.forEachIndexed { roleIndex, role ->
                        item("role:$roleIndex:${role.name}") {
                            Column(Modifier.padding(top = 8.dp)) {
                                Text(role.name, style = MaterialTheme.typography.titleLarge, modifier = Modifier.sectionHeading())
                                if (role.info.isNotBlank()) {
                                    Text(role.info, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                        items(role.films.distinctBy { it.url }, key = { "role:$roleIndex:${it.url}" }) { film ->
                            ActorFilmRow(film, isTv, model)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ActorFilmRow(film: MediaItem, isTv: Boolean, model: MovoViewModel) {
    val subtitle = listOfNotNull(film.year?.toString(), film.info).joinToString(" • ")
    val open = { model.closeActor(); model.openDetails(film.url) }
    val poster: @Composable () -> Unit = {
        val tile = placeholderTile()
        AsyncImage(
            film.posterUrl,
            null,
            Modifier.size(44.dp, 64.dp).clip(RoundedCornerShape(8.dp)),
            placeholder = tile,
            error = tile,
            fallback = tile,
            contentScale = ContentScale.Crop,
        )
    }
    if (isTv) {
        TvListItem(
            selected = false,
            onClick = open,
            leadingContent = { poster() },
            headlineContent = { TvText(film.title) },
            supportingContent = { if (subtitle.isNotBlank()) TvText(subtitle) },
            modifier = Modifier.fillMaxWidth(),
            scale = ListItemScale.None,
        )
    } else {
        ListItem(
            leadingContent = poster,
            headlineContent = { Text(film.title) },
            supportingContent = { if (subtitle.isNotBlank()) Text(subtitle) },
            modifier = Modifier.clickable(onClick = open),
            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        )
    }
}

@Composable
internal fun CommentsDialog(
    page: CommentsPage,
    loading: Boolean,
    error: String?,
    isTv: Boolean,
    model: MovoViewModel,
) {
    var revealedSpoilers by remember(page.page) { mutableStateOf(emptySet<String>()) }
    val distinctComments = remember(page.items) { page.items.distinctBy { "${it.id}:${it.username}:${it.date}" } }
    AdaptiveModal(isTv, model::closeComments) {
        Column(Modifier.fillMaxHeight(if (isTv) 1f else .9f)) {
            if (loading) LinearProgressIndicator(Modifier.fillMaxWidth())
            error?.let {
                Text(
                    it,
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp),
                )
            }
            if (distinctComments.isEmpty()) {
                Empty(stringResource(R.string.comments_empty), icon = Icons.AutoMirrored.Filled.Comment)
            } else {
                LazyColumn(
                    Modifier.weight(1f),
                    contentPadding = PaddingValues(24.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    item { Text(stringResource(R.string.comments), style = MaterialTheme.typography.headlineSmall, modifier = Modifier.sectionHeading()) }
                    items(distinctComments, key = { "${it.id}:${it.username}:${it.date}" }) { comment ->
                        val tile = placeholderTile()
                        val hidden = comment.hasSpoiler && comment.id !in revealedSpoilers
                        val reveal = { revealedSpoilers = revealedSpoilers + comment.id }
                        val like = { model.likeComment(comment.id) }
                        val likeLabel = stringResource(R.string.like_comment)
                        val likeSemantics = Modifier.semantics { selected = comment.liked }
                        val avatar: @Composable () -> Unit = {
                            AsyncImage(
                                comment.avatarUrl,
                                null,
                                Modifier.size(44.dp).clip(RoundedCornerShape(22.dp)),
                                placeholder = tile,
                                error = tile,
                                fallback = tile,
                                contentScale = ContentScale.Crop,
                            )
                        }
                        val indent = Modifier.padding(start = (comment.indent.coerceAtMost(4) * 12).dp)
                        if (isTv) {
                            TvListItem(
                                selected = false,
                                onClick = { if (hidden) reveal() },
                                headlineContent = { TvText(comment.username) },
                                supportingContent = {
                                    Column {
                                        if (hidden) TvText(stringResource(R.string.show_spoiler)) else TvText(comment.text)
                                        TvText(comment.date, style = MaterialTheme.typography.labelSmall)
                                    }
                                },
                                leadingContent = { avatar() },
                                trailingContent = {
                                    TvButton(like, likeSemantics) {
                                        TvIcon(Icons.Default.ThumbUp, likeLabel)
                                        Spacer(Modifier.width(8.dp))
                                        TvText(comment.likes.toString())
                                    }
                                },
                                modifier = indent.fillMaxWidth(),
                                scale = ListItemScale.None,
                            )
                        } else {
                            ListItem(
                                headlineContent = { Text(comment.username) },
                                supportingContent = {
                                    Column {
                                        if (hidden) {
                                            TextButton(reveal) {
                                                Icon(Icons.Default.Visibility, null)
                                                Spacer(Modifier.width(4.dp))
                                                Text(stringResource(R.string.show_spoiler))
                                            }
                                        } else {
                                            Text(comment.text)
                                        }
                                        Text(comment.date, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    }
                                },
                                leadingContent = avatar,
                                trailingContent = {
                                    TextButton(
                                        like,
                                        likeSemantics,
                                        colors = ButtonDefaults.textButtonColors(
                                            contentColor = if (comment.liked) MaterialTheme.colorScheme.primary else LocalContentColor.current,
                                        ),
                                    ) {
                                        Icon(Icons.Default.ThumbUp, likeLabel)
                                        Spacer(Modifier.width(4.dp))
                                        Text(comment.likes.toString())
                                    }
                                },
                                modifier = indent,
                                colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                            )
                        }
                    }
                    if (page.totalPages > 1) {
                        item {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                                val previous = { model.loadComments(page.page - 1) }
                                val next = { model.loadComments(page.page + 1) }
                                if (isTv) {
                                    TvButton(previous, enabled = page.page > 1) { TvText(stringResource(R.string.previous)) }
                                    TvButton(next, enabled = page.page < page.totalPages) { TvText(stringResource(R.string.next)) }
                                } else {
                                    OutlinedButton(previous, enabled = page.page > 1) { Text(stringResource(R.string.previous)) }
                                    OutlinedButton(next, enabled = page.page < page.totalPages) { Text(stringResource(R.string.next)) }
                                }
                                Text("${page.page} / ${page.totalPages}", style = MaterialTheme.typography.labelLarge)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun FavoriteFoldersSheet(
    isTv: Boolean,
    groups: List<FavoriteGroup>,
    selectedIds: List<Long>,
    loading: Boolean,
    error: String?,
    dismiss: () -> Unit,
    toggle: (Long, Boolean) -> Unit,
) {
    AdaptiveModal(isTv, dismiss) {
        Column(Modifier.fillMaxWidth()) {
            if (loading) LinearProgressIndicator(Modifier.fillMaxWidth())
            error?.let {
                Text(
                    it,
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp),
                )
            }
            if (groups.isEmpty()) {
                Box(Modifier.fillMaxWidth().height(220.dp), contentAlignment = Alignment.Center) {
                    if (loading) CircularProgressIndicator()
                    else Empty(stringResource(R.string.favorite_folders_empty), icon = Icons.Default.FavoriteBorder)
                }
            } else {
                LazyColumn(contentPadding = PaddingValues(top = if (isTv) 16.dp else 4.dp, bottom = 24.dp)) {
                    item {
                        Text(
                            stringResource(R.string.favorite_folders),
                            style = MaterialTheme.typography.headlineSmall,
                            modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp).sectionHeading(),
                        )
                    }
                    items(groups, key = { it.id ?: it.name }) { group ->
                        group.id?.let { id ->
                            val selected = id in selectedIds
                            if (isTv) {
                                TvListItem(
                                    selected = false,
                                    onClick = { toggle(id, !selected) },
                                    headlineContent = { TvText(group.name) },
                                    trailingContent = { Checkbox(selected, null) },
                                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp),
                                    scale = ListItemScale.None,
                                )
                            } else {
                                ListItem(
                                    headlineContent = { Text(group.name) },
                                    trailingContent = { Checkbox(selected, null) },
                                    modifier = Modifier.toggleable(
                                        value = selected,
                                        role = Role.Checkbox,
                                        onValueChange = { toggle(id, it) },
                                    ),
                                    colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun PlaybackSheet(
    isTv: Boolean,
    details: MediaDetails,
    series: Boolean,
    translator: Translator?,
    selectedSeasonId: Long?,
    preparedStream: StreamBundle?,
    selectedQuality: StreamEntry?,
    mediaProgress: Map<Pair<Long, Long>, ProgressSnapshot>,
    loading: Boolean,
    episodesLoading: Boolean,
    error: String?,
    dismiss: () -> Unit,
    chooseTranslator: (Translator) -> Unit,
    chooseSeason: (Long) -> Unit,
    chooseQuality: (StreamEntry) -> Unit,
    play: (Long?, Long?) -> Unit,
) {
    val season = details.seasons.firstOrNull { it.id == selectedSeasonId } ?: details.seasons.firstOrNull()
    val qualities = preparedStream?.streams?.filter { it.urls.isNotEmpty() }.orEmpty()
    var startingEpisodeId by remember(translator?.id, season?.id) { mutableStateOf<Long?>(null) }
    LaunchedEffect(loading) {
        if (!loading) startingEpisodeId = null
    }
    AdaptiveModal(isTv, dismiss) {
        Column(
            modifier = Modifier
                .fillMaxHeight(if (isTv) 1f else 0.85f)
                .padding(top = if (isTv) 20.dp else 4.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(
                stringResource(R.string.choose_playback),
                style = MaterialTheme.typography.headlineSmall,
                modifier = Modifier.padding(horizontal = 24.dp).sectionHeading(),
            )
            error?.let {
                Text(
                    it,
                    color = MaterialTheme.colorScheme.error,
                    modifier = Modifier.padding(horizontal = 24.dp),
                )
            }
            ChoiceRow(
                title = stringResource(R.string.translation),
                values = details.translators,
                selected = translator,
                label = { it.label() },
                itemKey = { it.id },
                choose = chooseTranslator,
                modifier = Modifier.padding(horizontal = 24.dp),
                isTv = isTv,
            )
            if (qualities.isNotEmpty()) {
                ChoiceRow(
                    title = stringResource(R.string.quality),
                    values = qualities,
                    selected = selectedQuality,
                    label = { it.label() },
                    itemKey = { it.quality },
                    choose = chooseQuality,
                    modifier = Modifier.padding(horizontal = 24.dp),
                    isTv = isTv,
                )
            } else {
                Column(Modifier.padding(horizontal = 24.dp)) {
                    Text(stringResource(R.string.quality), style = MaterialTheme.typography.titleMedium)
                    if (loading) {
                        CircularProgressIndicator(Modifier.size(32.dp), strokeWidth = 3.dp)
                    } else {
                        Text(stringResource(R.string.no_streams))
                    }
                }
            }
            if (!series) {
                val ready = translator != null && selectedQuality != null && !loading
                if (isTv) {
                    TvButton(
                        onClick = { play(null, null) },
                        enabled = ready,
                        modifier = Modifier.padding(horizontal = 24.dp),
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
                        TvText(stringResource(R.string.start_watching))
                    }
                } else {
                    Button(
                        onClick = { play(null, null) },
                        enabled = ready,
                        modifier = Modifier.padding(horizontal = 24.dp),
                    ) {
                        if (loading) CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                        else Icon(Icons.Default.PlayArrow, contentDescription = null)
                        Spacer(Modifier.width(6.dp))
                        Text(stringResource(R.string.start_watching))
                    }
                }
            } else if (episodesLoading) {
                Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                    CircularProgressIndicator()
                }
            } else if (season != null) {
                ChoiceRow(
                    title = stringResource(R.string.season),
                    values = details.seasons,
                    selected = season,
                    label = { it.title },
                    itemKey = { it.id },
                    choose = { chooseSeason(it.id) },
                    modifier = Modifier.padding(horizontal = 24.dp),
                    isTv = isTv,
                )
                HorizontalDivider()
                Text(
                    stringResource(R.string.episode),
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(horizontal = 24.dp),
                )
                key(season.id) {
                    CompositionLocalProvider(LocalOverscrollFactory provides null) {
                        LazyColumn(
                            modifier = Modifier.weight(1f),
                            contentPadding = PaddingValues(bottom = 24.dp),
                        ) {
                            items(season.episodes, key = { "${season.id}:${it.id}" }) { episode ->
                                val progress = mediaProgress[season.id to episode.id]
                                val contentAlpha = if (episode.watched) .65f else 1f
                                val playable = selectedQuality != null && !loading
                                val start = {
                                    startingEpisodeId = episode.id
                                    play(season.id, episode.id)
                                }
                                val subtitleText = when {
                                    progress != null && progress.positionMs > 0L -> stringResource(R.string.resume_at, formatTime(progress.positionMs))
                                    episode.watched -> stringResource(R.string.watched)
                                    else -> null
                                }
                                if (isTv) {
                                    TvListItem(
                                        selected = false,
                                        onClick = start,
                                        enabled = playable,
                                        headlineContent = { TvText(episode.title, modifier = Modifier.alpha(contentAlpha)) },
                                        supportingContent = if (subtitleText != null || (progress != null && progress.fraction > 0f)) {
                                            {
                                                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                                    if (subtitleText != null) TvText(subtitleText)
                                                    if (progress != null && progress.fraction > 0f) {
                                                        LinearProgressIndicator(
                                                            progress = { progress.fraction },
                                                            modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)),
                                                        )
                                                    }
                                                }
                                            }
                                        } else null,
                                        trailingContent = {
                                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                                                if (episode.watched) TvIcon(Icons.Default.CheckCircle, stringResource(R.string.watched))
                                                if (loading && startingEpisodeId == episode.id) {
                                                    CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                                                } else {
                                                    TvIcon(Icons.Default.PlayArrow, contentDescription = null)
                                                }
                                            }
                                        },
                                        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp),
                                        scale = ListItemScale.None,
                                    )
                                } else {
                                    ListItem(
                                        headlineContent = { Text(episode.title, modifier = Modifier.alpha(contentAlpha)) },
                                        supportingContent = if (subtitleText != null || (progress != null && progress.fraction > 0f)) {
                                            {
                                                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                                    if (subtitleText != null) Text(subtitleText, style = MaterialTheme.typography.bodySmall)
                                                    if (progress != null && progress.fraction > 0f) {
                                                        LinearProgressIndicator(
                                                            progress = { progress.fraction },
                                                            modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)),
                                                        )
                                                    }
                                                }
                                            }
                                        } else null,
                                        modifier = Modifier.clickable(
                                            enabled = playable,
                                            onClickLabel = stringResource(R.string.play_episode, episode.title),
                                            onClick = start,
                                        ),
                                        trailingContent = {
                                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                                                if (episode.watched) {
                                                    Icon(
                                                        Icons.Default.CheckCircle,
                                                        contentDescription = stringResource(R.string.watched),
                                                        tint = MaterialTheme.colorScheme.primary,
                                                        modifier = Modifier.size(18.dp),
                                                    )
                                                }
                                                if (loading && startingEpisodeId == episode.id) {
                                                    CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                                                } else {
                                                    Icon(
                                                        Icons.Default.PlayArrow,
                                                        contentDescription = null,
                                                        tint = LocalContentColor.current.copy(alpha = if (playable) 1f else .38f),
                                                    )
                                                }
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
    }
}
