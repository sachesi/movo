@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalAnimationApi::class,
    ExperimentalMaterial3WindowSizeClassApi::class,
    ExperimentalComposeUiApi::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app.account

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Logout
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.FavoriteBorder
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.NewReleases
import androidx.compose.material.icons.filled.NotificationsNone
import androidx.compose.material.icons.filled.RadioButtonUnchecked
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.filled.WorkspacePremium
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.ProgressIndicatorDefaults
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.runtime.Composable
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
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.ListItemScale
import androidx.tv.material3.SelectableChipScale
import androidx.tv.material3.SurfaceDefaults
import coil3.compose.AsyncImage
import kotlinx.coroutines.launch
import org.movo.app.R
import org.movo.app.catalog.MediaGrid
import org.movo.app.core.AppState
import org.movo.app.core.FavoriteGroup
import org.movo.app.core.HistoryEntry
import org.movo.app.core.MovoViewModel
import org.movo.app.core.ProgressSnapshot
import org.movo.app.core.Tab
import org.movo.app.core.extractMediaId
import org.movo.app.home.ConfirmLogoutDialog
import org.movo.app.player.formatTime
import org.movo.app.ui.Empty
import org.movo.app.ui.ListSkeleton
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.MovoChoiceChip
import org.movo.app.ui.MovoTooltip
import org.movo.app.ui.ScrollToTopOnReselect
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.TvButton
import org.movo.app.ui.TvFilterChip
import org.movo.app.ui.TvFocusPivot
import org.movo.app.ui.TvIconButton
import org.movo.app.ui.TvListItem
import org.movo.app.ui.placeholderTile
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvFocusMemory
import org.movo.app.ui.tvInitialFocus
import org.movo.app.ui.tvTextFieldDpadEscape
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Surface as TvSurface
import androidx.tv.material3.Text as TvText

@Composable
internal fun LoginScreen(
    loading: Boolean,
    error: String?,
    isTv: Boolean,
    login: (String, String) -> Unit,
    clearError: () -> Unit,
) {
    var name by rememberSaveable { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    var passwordVisible by remember { mutableStateOf(false) }
    val focusManager = LocalFocusManager.current
    // App branding scrolls with the form so landscape screens and soft keyboards never crush the card.
    Box(
        Modifier
            .fillMaxSize()
            .windowInsetsPadding(WindowInsets.displayCutout)
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))
            .imePadding()
            .verticalScroll(rememberScrollState()),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            Modifier.widthIn(max = 440.dp).padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    stringResource(R.string.app_name),
                    style = MaterialTheme.typography.headlineLarge,
                    color = MaterialTheme.colorScheme.primary,
                )
                Text(
                    stringResource(R.string.splash_tagline),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Card(
                Modifier.fillMaxWidth(),
                shape = MaterialTheme.shapes.extraLarge,
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
            ) {
                Column(
                    Modifier.padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Text(stringResource(R.string.sign_in_account), style = MaterialTheme.typography.titleMedium)
                    OutlinedTextField(
                        value = name,
                        onValueChange = { name = it; clearError() },
                        modifier = Modifier
                            .fillMaxWidth()
                            .semantics { contentType = ContentType.Username }
                            .tvTextFieldDpadEscape(isTv, focusManager)
                            .tvInitialFocus(isTv),
                        label = { Text(stringResource(R.string.login_hint)) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Email,
                            imeAction = ImeAction.Next,
                        ),
                    )
                    OutlinedTextField(
                        value = password,
                        onValueChange = { password = it; clearError() },
                        modifier = Modifier
                            .fillMaxWidth()
                            .semantics { contentType = ContentType.Password }
                            .tvTextFieldDpadEscape(isTv, focusManager),
                        label = { Text(stringResource(R.string.password_hint)) },
                        singleLine = true,
                        visualTransformation = if (passwordVisible) VisualTransformation.None else PasswordVisualTransformation(),
                        trailingIcon = {
                            val eye = if (passwordVisible) Icons.Default.VisibilityOff else Icons.Default.Visibility
                            val eyeLabel = stringResource(if (passwordVisible) R.string.hide_password else R.string.show_password)
                            if (isTv) {
                                TvIconButton({ passwordVisible = !passwordVisible }) { TvIcon(eye, eyeLabel) }
                            } else {
                                IconButton({ passwordVisible = !passwordVisible }) { Icon(eye, eyeLabel) }
                            }
                        },
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Password,
                            imeAction = ImeAction.Done,
                        ),
                        keyboardActions = KeyboardActions(
                            onDone = { if (name.isNotBlank() && password.isNotBlank()) login(name, password) },
                        ),
                    )
                    error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodyMedium) }
                    val submitLabel = stringResource(if (loading) R.string.signing_in else R.string.sign_in)
                    val canSubmit = !loading && name.isNotBlank() && password.isNotBlank()
                    if (isTv) {
                        TvButton(
                            onClick = { login(name, password) },
                            modifier = Modifier.fillMaxWidth(),
                            enabled = canSubmit,
                            colors = TvButtonDefaults.colors(
                                containerColor = TvMaterialTheme.colorScheme.primary,
                                contentColor = TvMaterialTheme.colorScheme.onPrimary,
                            ),
                        ) {
                            Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                                TvText(submitLabel)
                            }
                        }
                    } else {
                        Button(
                            onClick = { login(name, password) },
                            modifier = Modifier.fillMaxWidth(),
                            enabled = canSubmit,
                        ) { Text(submitLabel) }
                    }
                    Text(
                        stringResource(R.string.password_disclaimer),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }
    }
}

@Composable
internal fun NotificationsScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
    if (state.notifications.isEmpty()) {
        if (state.loading) ListSkeleton(isTv, count = 6)
        else Empty(stringResource(R.string.notifications_empty), icon = Icons.Default.NotificationsNone)
        return
    }
    val focusedIndex = remember(state.notifications, state.focusedUrl) {
        state.notifications
            .flatMap { group -> listOf(group.date) + group.items.map { "${group.date}:${it.url}:${it.info}" } }
            .indexOf(state.focusedUrl)
            .coerceAtLeast(0)
    }
    val listState = rememberLazyListState(initialFirstVisibleItemIndex = focusedIndex)
    val reducedMotion = LocalReducedMotion.current
    ScrollToTopOnReselect(Tab.Notifications) {
        if (reducedMotion) listState.scrollToItem(0) else listState.animateScrollToItem(0)
    }
    TvFocusPivot {
        LazyColumn(
            state = listState,
            contentPadding = if (isTv) PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL) else PaddingValues(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            modifier = if (isTv) Modifier.focusRestorer().focusGroup() else Modifier.focusGroup(),
        ) {
            state.notifications.forEachIndexed { groupIndex, group ->
                item("notif-group:$groupIndex:${group.date}") {
                    Text(
                        group.date,
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.padding(start = 4.dp, top = 8.dp).sectionHeading(),
                    )
                }
                val distinctItems = group.items.distinctBy { "${it.url}:${it.info}" }
                items(distinctItems, key = { "notif:$groupIndex:${it.url}:${it.info}" }) { item ->
                    val focusKey = "${group.date}:${item.url}:${item.info}"
                    val isUnread = "${item.url}|${item.info}" in state.unreadNotificationKeys
                    val modifier = Modifier
                        .fillMaxWidth()
                        .then(if (isTv) Modifier.tvFocusMemory(focusKey) else Modifier)
                    if (isTv) {
                        TvListItem(
                            selected = false,
                            onClick = { model.openDetails(item.url, focusKey) },
                            headlineContent = { TvText(item.title) },
                            supportingContent = { TvText(item.info) },
                            leadingContent = { TvIcon(Icons.Default.NewReleases, null) },
                            trailingContent = if (isUnread) {
                                { Box(Modifier.size(8.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary)) }
                            } else null,
                            modifier = modifier,
                            scale = ListItemScale.None,
                        )
                    } else {
                        ElevatedCard(
                            onClick = { model.openDetails(item.url, focusKey) },
                            modifier = modifier,
                            colors = if (isUnread) {
                                CardDefaults.elevatedCardColors(
                                    containerColor = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.28f),
                                )
                            } else {
                                CardDefaults.elevatedCardColors()
                            },
                        ) {
                            ListItem(
                                headlineContent = { Text(item.title) },
                                supportingContent = { Text(item.info) },
                                leadingContent = {
                                    Icon(
                                        Icons.Default.NewReleases,
                                        null,
                                        tint = if (isUnread) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                },
                                trailingContent = if (isUnread) {
                                    { Box(Modifier.size(8.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary)) }
                                } else null,
                                colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
internal fun AccountScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
    val user = state.user ?: return
    var confirmLogout by remember { mutableStateOf(false) }
    if (isTv) {
        TvAccountScreen(state) { confirmLogout = true }
        if (confirmLogout) ConfirmLogoutDialog(true, { confirmLogout = false }) {
            confirmLogout = false
            model.logout()
        }
        return
    }
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.TopCenter) {
        ElevatedCard(Modifier.widthIn(max = 720.dp).padding(20.dp)) {
            Column(
                Modifier.padding(24.dp).verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    val tile = placeholderTile()
                    AsyncImage(
                        user.avatarUrl,
                        null,
                        Modifier.size(80.dp).clip(RoundedCornerShape(18.dp)),
                        placeholder = tile,
                        error = tile,
                        fallback = tile,
                        contentScale = ContentScale.Crop,
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(user.username, style = MaterialTheme.typography.headlineSmall)
                        user.email?.let { Text(it, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                        val days = state.premiumDays ?: user.premiumDays
                        if (user.vip || days != null) {
                            AssistChip(
                                onClick = {},
                                enabled = false,
                                label = {
                                    Text(
                                        days?.let { pluralStringResource(R.plurals.premium_days, it, it) }
                                            ?: stringResource(R.string.premium_active),
                                    )
                                },
                                leadingIcon = { Icon(Icons.Default.WorkspacePremium, null, Modifier.size(16.dp)) },
                            )
                        }
                    }
                }
                HorizontalDivider()
                Text(stringResource(R.string.official_account), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                OutlinedButton({ confirmLogout = true }) {
                    Icon(Icons.AutoMirrored.Filled.Logout, null)
                    Spacer(Modifier.width(8.dp))
                    Text(stringResource(R.string.menu_sign_out))
                }
                HorizontalDivider()
                AboutSection()
            }
        }
    }
    if (confirmLogout) ConfirmLogoutDialog(isTv = false, dismiss = { confirmLogout = false }) {
        confirmLogout = false
        model.logout()
    }
}

@Composable
private fun TvAccountScreen(state: AppState, requestLogout: () -> Unit) {
    val user = state.user ?: return
    val context = LocalContext.current
    val version = remember(context) {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
            .getOrNull()
            .orEmpty()
    }
    var aboutExpanded by rememberSaveable { mutableStateOf(false) }
    TvFocusPivot {
        LazyColumn(
            Modifier.fillMaxSize().focusRestorer().focusGroup(),
            contentPadding = PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            item("account-card") {
                TvSurface(
                    modifier = Modifier.widthIn(max = 760.dp).fillMaxWidth(),
                    shape = MaterialTheme.shapes.large,
                    colors = SurfaceDefaults.colors(containerColor = TvMaterialTheme.colorScheme.surfaceVariant),
                ) {
                    Column(
                        Modifier.padding(24.dp),
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(18.dp),
                        ) {
                            val tile = placeholderTile()
                            AsyncImage(
                                user.avatarUrl,
                                null,
                                Modifier.size(96.dp).clip(RoundedCornerShape(18.dp)),
                                placeholder = tile,
                                error = tile,
                                fallback = tile,
                                contentScale = ContentScale.Crop,
                            )
                            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                Text(user.username, style = MaterialTheme.typography.headlineSmall)
                                user.email?.let { Text(it, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                                val days = state.premiumDays ?: user.premiumDays
                                if (user.vip || days != null) {
                                    Text(
                                        days?.let { pluralStringResource(R.plurals.premium_days, it, it) }
                                            ?: stringResource(R.string.premium_active),
                                        color = MaterialTheme.colorScheme.primary,
                                        style = MaterialTheme.typography.labelLarge,
                                    )
                                }
                            }
                        }
                        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                        Text(
                            stringResource(R.string.official_account),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        TvButton(
                            onClick = requestLogout,
                            modifier = Modifier.tvFocusMemory("account:logout"),
                        ) {
                            TvIcon(Icons.AutoMirrored.Filled.Logout, contentDescription = null)
                            Spacer(Modifier.width(8.dp))
                            TvText(stringResource(R.string.menu_sign_out))
                        }
                    }
                }
            }
            item("about-card") {
                TvSurface(
                    modifier = Modifier.widthIn(max = 760.dp).fillMaxWidth(),
                    shape = MaterialTheme.shapes.large,
                    colors = SurfaceDefaults.colors(containerColor = TvMaterialTheme.colorScheme.surfaceVariant),
                ) {
                    Column(Modifier.padding(vertical = 6.dp)) {
                        TvListItem(
                            selected = aboutExpanded,
                            onClick = { aboutExpanded = !aboutExpanded },
                            modifier = Modifier.fillMaxWidth().tvFocusMemory("account:about"),
                            headlineContent = { TvText(stringResource(R.string.about_title)) },
                            leadingContent = { TvIcon(Icons.Default.Info, contentDescription = null) },
                            trailingContent = {
                                TvIcon(
                                    if (aboutExpanded) Icons.Default.ExpandLess else Icons.Default.ExpandMore,
                                    contentDescription = stringResource(if (aboutExpanded) R.string.collapse else R.string.more),
                                )
                            },
                            scale = ListItemScale.None,
                        )
                        if (aboutExpanded) {
                            Column(
                                Modifier.padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 14.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(stringResource(R.string.about_body), style = MaterialTheme.typography.bodyMedium)
                                Text(
                                    stringResource(R.string.about_disclaimer),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Text(
                                    stringResource(R.string.about_version, version),
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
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
private fun AboutSection() {
    val context = LocalContext.current
    val version = remember(context) {
        runCatching {
            context.packageManager.getPackageInfo(context.packageName, 0).versionName
        }.getOrNull().orEmpty()
    }
    var expanded by rememberSaveable { mutableStateOf(false) }
    Column(
        Modifier
            .fillMaxWidth()
            .clickable { expanded = !expanded },
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Icon(
                Icons.Default.Info,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.size(20.dp),
            )
            Text(
                stringResource(R.string.about_title),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.weight(1f),
            )
            Icon(
                if (expanded) Icons.Default.ExpandLess else Icons.Default.ExpandMore,
                contentDescription = stringResource(if (expanded) R.string.collapse else R.string.more),
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        AnimatedVisibility(visible = expanded) {
            Column(Modifier.padding(top = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(R.string.about_body), style = MaterialTheme.typography.bodyMedium)
                Text(
                    stringResource(R.string.about_disclaimer),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    stringResource(R.string.about_version, version),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
internal fun FavoritesScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
    val gridFocusRequester = remember { FocusRequester() }
    val distinctGroups = remember(state.favoriteGroups) {
        state.favoriteGroups.distinctBy { it.id ?: it.name }
    }
    Column(Modifier.fillMaxSize()) {
        if (isTv) {
            TvFavoriteFilters(
                distinctGroups,
                state.favoriteGroup,
                gridFocusRequester,
                model::loadFavorites,
                hasItems = state.items.isNotEmpty(),
            )
        } else {
            LazyRow(
                contentPadding = PaddingValues(12.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(distinctGroups, key = { it.id ?: it.name }) { group ->
                    MovoChoiceChip(
                        selected = state.favoriteGroup == group.id,
                        onClick = { model.loadFavorites(group.id) },
                        label = { Text("${group.name} (${group.count})") },
                    )
                }
            }
        }
        key(state.favoriteGroup) {
            MediaGrid(
                items = state.items,
                isTv = isTv,
                loading = state.loading,
                hasMore = state.hasMoreItems,
                focusedUrl = state.focusedUrl,
                open = { url -> model.openDetails(url, url) },
                emptyTitle = stringResource(R.string.favorites_empty),
                emptyHint = stringResource(R.string.favorites_empty_hint),
                emptyIcon = Icons.Default.FavoriteBorder,
                entryFocusRequester = if (isTv) gridFocusRequester else null,
                topPadding = if (isTv) 12.dp else 4.dp,
                reselectTab = Tab.Favorites,
                loadMore = { model.loadFavorites(append = true) },
            )
        }
    }
}

@Composable
internal fun TvFavoriteFilters(
    groups: List<FavoriteGroup>,
    selectedGroup: Long?,
    gridFocusRequester: FocusRequester,
    select: (Long?) -> Unit,
    hasItems: Boolean = true,
) {
    val distinctGroups = remember(groups) { groups.distinctBy { it.id ?: it.name } }
    LazyRow(
        contentPadding = PaddingValues(
            start = TV_OVERSCAN_HORIZONTAL,
            end = TV_OVERSCAN_HORIZONTAL,
            top = TV_OVERSCAN_VERTICAL,
            bottom = 4.dp,
        ),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier
            .focusProperties { if (hasItems) down = gridFocusRequester }
            .focusRestorer()
            .focusGroup(),
    ) {
        items(distinctGroups, key = { it.id ?: it.name }) { group ->
            TvFilterChip(
                selected = selectedGroup == group.id,
                onClick = { select(group.id) },
                modifier = Modifier
                    .tvFocusMemory("favorites:group:${group.id}")
                    .testTag("tv-favorite-group-${group.id ?: group.name}"),
                scale = SelectableChipScale.None,
            ) {
                TvText("${group.name} (${group.count})")
            }
        }
    }
}

@Composable
internal fun HistoryScreen(state: AppState, isTv: Boolean, model: MovoViewModel) {
    val distinctHistory = remember(state.history) { state.history.distinctBy { it.id } }
    if (distinctHistory.isEmpty()) {
        if (state.loading) ListSkeleton(isTv)
        else Empty(stringResource(R.string.history_empty), icon = Icons.Default.History)
        return
    }
    val initialIndex = remember(distinctHistory, state.focusedUrl) {
        distinctHistory.indexOfFirst { state.focusedUrl?.startsWith(it.id) == true }.coerceAtLeast(0)
    }
    val listState = rememberLazyListState(initialFirstVisibleItemIndex = initialIndex)
    val reducedMotion = LocalReducedMotion.current
    ScrollToTopOnReselect(Tab.History) {
        if (reducedMotion) listState.scrollToItem(0) else listState.animateScrollToItem(0)
    }
    Box(Modifier.fillMaxSize()) {
        TvFocusPivot {
            LazyColumn(
                state = listState,
                contentPadding = if (isTv) PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL) else PaddingValues(12.dp),
                verticalArrangement = Arrangement.spacedBy(if (isTv) 16.dp else 8.dp),
                modifier = Modifier
                    .widthIn(max = 1100.dp)
                    .fillMaxSize()
                    .align(if (isTv) Alignment.TopStart else Alignment.TopCenter)
                    .then(if (isTv) Modifier.focusRestorer().focusGroup() else Modifier.focusGroup()),
            ) {
                items(distinctHistory, key = { it.id }) { entry ->
                    val progress = extractMediaId(entry.url)?.let { state.historyProgress[it] }
                    HistoryCard(entry, progress, isTv, model)
                }
            }
        }
    }
}

@Composable
private fun HistoryCard(entry: HistoryEntry, progress: ProgressSnapshot?, isTv: Boolean, model: MovoViewModel) {
    if (isTv) {
        TvHistoryCard(
            entry = entry,
            open = { model.openDetails(entry.url, entry.id) },
            toggle = { model.toggleHistory(entry) },
            remove = { model.removeHistory(entry) },
            progress = progress,
        )
        return
    }
    var confirmRemoval by remember { mutableStateOf(false) }
    val haptics = LocalHapticFeedback.current
    val scope = rememberCoroutineScope()
    val dismissState = rememberSwipeToDismissBoxState()
    val toggleLabel = stringResource(if (entry.watched) R.string.mark_unwatched else R.string.mark_watched)
    val removeLabel = stringResource(R.string.remove_history)

    SwipeToDismissBox(
        state = dismissState,
        onDismiss = { direction ->
            haptics.performHapticFeedback(HapticFeedbackType.LongPress)
            when (direction) {
                SwipeToDismissBoxValue.StartToEnd -> model.toggleHistory(entry)
                SwipeToDismissBoxValue.EndToStart -> confirmRemoval = true
                SwipeToDismissBoxValue.Settled -> Unit
            }
            scope.launch { dismissState.reset() }
        },
        backgroundContent = {
            HistorySwipeBackground(dismissState.dismissDirection, entry.watched, toggleLabel, removeLabel)
        },
    ) {
        ElevatedCard(
            onClick = { model.openDetails(entry.url, entry.id) },
            modifier = Modifier
                .fillMaxWidth()
                .alpha(if (entry.watched) .75f else 1f),
            shape = MaterialTheme.shapes.large,
        ) {
            ListItem(
                headlineContent = { Text(entry.title.ifEmpty { stringResource(R.string.unknown) }) },
                supportingContent = {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        val line = listOfNotNull(
                            entry.info,
                            entry.additionalInfo,
                            entry.date,
                            stringResource(R.string.watched).takeIf { entry.watched },
                        ).joinToString(" • ")
                        if (line.isNotEmpty()) Text(line)
                        if (!entry.watched && progress != null && progress.positionMs > 0L) {
                            Text(
                                stringResource(R.string.resume_at, formatTime(progress.positionMs)),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            if (progress.fraction > 0f) {
                                LinearProgressIndicator(
                                    progress = { progress.fraction },
                                    modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)),
                                )
                            }
                        }
                    }
                },
                leadingContent = {
                    val tile = placeholderTile()
                    AsyncImage(
                        model = entry.posterUrl,
                        contentDescription = null,
                        modifier = Modifier.size(64.dp, 92.dp).clip(RoundedCornerShape(10.dp)),
                        placeholder = tile,
                        error = tile,
                        fallback = tile,
                        contentScale = ContentScale.Crop,
                    )
                },
                trailingContent = {
                    val watched = entry.watched
                    Row {
                        MovoTooltip(toggleLabel) {
                            IconButton({ model.toggleHistory(entry) }) {
                                Icon(
                                    if (watched) Icons.Default.CheckCircle else Icons.Default.RadioButtonUnchecked,
                                    contentDescription = toggleLabel,
                                    tint = if (watched) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                        MovoTooltip(removeLabel) {
                            IconButton({ confirmRemoval = true }) {
                                Icon(Icons.Default.Delete, contentDescription = removeLabel)
                            }
                        }
                    }
                },
                colors = ListItemDefaults.colors(containerColor = Color.Transparent),
            )
        }
    }
    if (confirmRemoval) {
        AlertDialog(
            onDismissRequest = { confirmRemoval = false },
            title = { Text(stringResource(R.string.remove_history_title)) },
            text = { Text(stringResource(R.string.remove_history_message, entry.title)) },
            confirmButton = {
                TextButton(
                    { confirmRemoval = false; model.removeHistory(entry) },
                    colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error),
                ) {
                    Text(stringResource(R.string.remove))
                }
            },
            dismissButton = {
                TextButton({ confirmRemoval = false }) { Text(stringResource(R.string.cancel)) }
            },
        )
    }
}

@Composable
private fun HistorySwipeBackground(
    direction: SwipeToDismissBoxValue,
    watched: Boolean,
    toggleLabel: String,
    removeLabel: String,
) {
    val (container, contentTint) = when (direction) {
        SwipeToDismissBoxValue.StartToEnd -> MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer
        SwipeToDismissBoxValue.EndToStart -> MaterialTheme.colorScheme.errorContainer to MaterialTheme.colorScheme.onErrorContainer
        SwipeToDismissBoxValue.Settled -> Color.Transparent to Color.Transparent
    }
    val alignment = if (direction == SwipeToDismissBoxValue.StartToEnd) Alignment.CenterStart else Alignment.CenterEnd
    Box(
        Modifier
            .fillMaxSize()
            .clip(MaterialTheme.shapes.large)
            .background(container)
            .padding(horizontal = 20.dp),
        contentAlignment = alignment,
    ) {
        when (direction) {
            SwipeToDismissBoxValue.StartToEnd -> Icon(
                if (watched) Icons.Default.RadioButtonUnchecked else Icons.Default.CheckCircle,
                contentDescription = toggleLabel,
                tint = contentTint,
            )
            SwipeToDismissBoxValue.EndToStart -> Icon(
                Icons.Default.Delete,
                contentDescription = removeLabel,
                tint = contentTint,
            )
            SwipeToDismissBoxValue.Settled -> Unit
        }
    }
}

@Composable
internal fun TvHistoryCard(
    entry: HistoryEntry,
    open: () -> Unit,
    toggle: () -> Unit,
    remove: () -> Unit,
    progress: ProgressSnapshot? = null,
) {
    var confirmRemoval by remember { mutableStateOf(false) }
    var cardFocused by remember { mutableStateOf(false) }
    val contentAlpha = if (entry.watched) .65f else 1f
    val progressTint = if (cardFocused) MaterialTheme.colorScheme.inversePrimary else MaterialTheme.colorScheme.primary
    val progressTrack = if (cardFocused) {
        MaterialTheme.colorScheme.inverseOnSurface.copy(alpha = 0.22f)
    } else {
        ProgressIndicatorDefaults.linearTrackColor
    }

    Row(
        Modifier.fillMaxWidth().focusRestorer().focusGroup(),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TvListItem(
            selected = false,
            onClick = open,
            headlineContent = { TvText(entry.title.ifEmpty { stringResource(R.string.unknown) }, Modifier.alpha(contentAlpha)) },
            supportingContent = {
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    val line = listOfNotNull(
                        entry.info,
                        entry.additionalInfo,
                        entry.date,
                        stringResource(R.string.watched).takeIf { entry.watched },
                    ).joinToString(" • ")
                    if (line.isNotEmpty()) TvText(line, Modifier.alpha(contentAlpha))
                    if (!entry.watched && progress != null && progress.positionMs > 0L) {
                        TvText(
                            stringResource(R.string.resume_at, formatTime(progress.positionMs)),
                            color = progressTint,
                        )
                        if (progress.fraction > 0f) {
                            LinearProgressIndicator(
                                progress = { progress.fraction },
                                modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)),
                                color = progressTint,
                                trackColor = progressTrack,
                            )
                        }
                    }
                }
            },
            leadingContent = {
                val tile = placeholderTile()
                AsyncImage(
                    model = entry.posterUrl,
                    contentDescription = null,
                    modifier = Modifier.size(88.dp, 132.dp).clip(RoundedCornerShape(10.dp)).alpha(contentAlpha),
                    placeholder = tile,
                    error = tile,
                    fallback = tile,
                    contentScale = ContentScale.Crop,
                )
            },
            modifier = Modifier
                .weight(1f)
                .onFocusChanged { cardFocused = it.isFocused }
                .tvFocusMemory(entry.id)
                .testTag("tv-history-primary"),
            scale = ListItemScale.None,
        )
        TvIconButton(
            onClick = toggle,
            modifier = Modifier.tvFocusMemory("${entry.id}:toggle").testTag("tv-history-toggle"),
        ) {
            TvIcon(
                if (entry.watched) Icons.Default.CheckCircle else Icons.Default.RadioButtonUnchecked,
                contentDescription = stringResource(
                    if (entry.watched) R.string.mark_unwatched else R.string.mark_watched,
                ),
            )
        }
        TvIconButton(
            onClick = { confirmRemoval = true },
            modifier = Modifier.tvFocusMemory("${entry.id}:delete").testTag("tv-history-delete"),
        ) {
            TvIcon(Icons.Default.Delete, contentDescription = stringResource(R.string.remove_history))
        }
    }

    if (confirmRemoval) {
        AlertDialog(
            onDismissRequest = { confirmRemoval = false },
            title = { Text(stringResource(R.string.remove_history_title)) },
            text = { Text(stringResource(R.string.remove_history_message, entry.title)) },
            confirmButton = {
                TvButton(
                    onClick = { confirmRemoval = false; remove() },
                    colors = TvButtonDefaults.colors(
                        containerColor = TvMaterialTheme.colorScheme.errorContainer,
                        contentColor = TvMaterialTheme.colorScheme.onErrorContainer,
                    ),
                ) {
                    TvText(stringResource(R.string.remove))
                }
            },
            dismissButton = {
                TvButton(
                    onClick = { confirmRemoval = false },
                    modifier = Modifier
                        .tvInitialFocus()
                        .testTag("tv-history-cancel"),
                ) {
                    TvText(stringResource(R.string.cancel))
                }
            },
        )
    }
}
