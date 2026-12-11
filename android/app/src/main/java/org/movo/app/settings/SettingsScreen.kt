@file:OptIn(ExperimentalMaterial3Api::class, ExperimentalTvMaterial3Api::class)

package org.movo.app.settings

import android.os.Build
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ChevronRight
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.SystemUpdate
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.surfaceColorAtElevation
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.core.os.ConfigurationCompat
import androidx.datastore.preferences.core.Preferences
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.ListItemScale
import androidx.tv.material3.SelectableChipScale
import androidx.tv.material3.SurfaceDefaults
import org.movo.app.R
import org.movo.app.core.Country
import org.movo.app.core.Tab
import org.movo.app.home.label
import org.movo.app.ui.MovoChoiceChip
import org.movo.app.ui.MultiCountryPickerModal
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.TvFilterChip
import org.movo.app.ui.TvFocusPivot
import org.movo.app.ui.TvListItem
import org.movo.app.ui.localizedCountryName
import org.movo.app.ui.parseSelectedCountryCodes
import org.movo.app.ui.sectionHeading
import org.movo.app.ui.tvFocusMemory
import org.movo.app.update.UpdateState
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Surface as TvSurface
import androidx.tv.material3.Switch as TvSwitch
import androidx.tv.material3.Text as TvText

/** Where the settings editor writes. One method, because every setting is one key and one value. */
@Stable
interface SettingsActions {
    fun <T> save(key: Preferences.Key<T>, value: T)
}

@Composable
internal fun SettingsContent(
    settings: AppSettings,
    isTv: Boolean,
    actions: SettingsActions,
    modifier: Modifier = Modifier,
    countries: List<Country> = emptyList(),
    countriesLoading: Boolean = false,
    onRetryCountries: () -> Unit = {},
    updateState: UpdateState = UpdateState.Idle,
    onCheckForUpdates: () -> Unit = {},
) {
    var showCountriesPicker by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val version = remember(context) {
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
            .getOrNull()
            .orEmpty()
    }
    Box(modifier.fillMaxSize()) {
        TvFocusPivot {
            LazyColumn(
                Modifier
                    .widthIn(max = if (isTv) 860.dp else 720.dp)
                    .fillMaxWidth()
                    .align(if (isTv) Alignment.TopStart else Alignment.TopCenter)
                    .then(if (isTv) Modifier.testTag("tv-settings-list") else Modifier)
                    .then(if (isTv) Modifier.focusRestorer().focusGroup() else Modifier),
                contentPadding = if (isTv) {
                    PaddingValues(horizontal = TV_OVERSCAN_HORIZONTAL, vertical = TV_OVERSCAN_VERTICAL)
                } else {
                    PaddingValues(top = 8.dp, bottom = 24.dp)
                },
            ) {
                item("general") {
                    SettingsGroup(title = stringResource(R.string.settings_group_general), isTv = isTv, isFirst = true) {
                        ChoiceSection(
                            title = stringResource(R.string.layout_mode),
                            values = LayoutMode.entries,
                            selected = settings.layoutMode,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.LAYOUT_MODE, it.name) },
                            isTv = isTv,
                        )
                        ChoiceSection(
                            title = stringResource(R.string.initial_screen),
                            values = Tab.entries,
                            selected = settings.initialTab,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.INITIAL_TAB, it.name) },
                            isTv = isTv,
                        )
                        SwitchItem(
                            label = stringResource(R.string.sort_voices),
                            checked = settings.sortVoices,
                            isTv = isTv,
                        ) { actions.save(Keys.SORT_VOICES, it) }
                        HiddenCountriesSummaryRow(
                            countries = countries,
                            value = settings.hiddenCountries,
                            isTv = isTv,
                            onOpen = { showCountriesPicker = true },
                        )
                    }
                }

                item("appearance") {
                    SettingsGroup(title = stringResource(R.string.settings_group_appearance), isTv = isTv) {
                        ChoiceSection(
                            title = stringResource(R.string.theme),
                            values = ThemePref.entries,
                            selected = settings.theme,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.THEME, it.name) },
                            isTv = isTv,
                        )
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                            SwitchItem(
                                label = stringResource(R.string.dynamic_color),
                                checked = settings.useDynamicColor,
                                isTv = isTv,
                                onCheckedChange = { actions.save(Keys.USE_DYNAMIC_COLOR, it) },
                            )
                        }
                    }
                }

                item("playback") {
                    SettingsGroup(title = stringResource(R.string.settings_group_playback), isTv = isTv) {
                        ChoiceSection(
                            title = stringResource(R.string.quality_mode),
                            values = QualityMode.entries,
                            selected = settings.qualityMode,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.QUALITY_MODE, it.name) },
                            isTv = isTv,
                        )
                        SwitchItem(
                            label = stringResource(R.string.ask_quality),
                            subtitle = stringResource(R.string.ask_quality_hint),
                            checked = settings.askQuality,
                            isTv = isTv,
                        ) { actions.save(Keys.ASK_QUALITY, it) }
                        SwitchItem(
                            label = stringResource(R.string.save_quality),
                            subtitle = stringResource(R.string.save_quality_hint),
                            checked = settings.saveQuality,
                            isTv = isTv,
                        ) { actions.save(Keys.SAVE_QUALITY, it) }
                        SwitchItem(
                            label = stringResource(R.string.auto_next),
                            checked = settings.autoNext,
                            isTv = isTv,
                        ) { actions.save(Keys.AUTO_NEXT, it) }
                        if (!isTv) {
                            SwitchItem(
                                label = stringResource(R.string.picture_in_picture),
                                checked = settings.pictureInPicture,
                                isTv = false,
                            ) { actions.save(Keys.PICTURE_IN_PICTURE, it) }
                        }
                        ChoiceSection(
                            title = stringResource(R.string.seek_interval),
                            values = listOf(5, 10, 15, 30),
                            selected = settings.seekSeconds,
                            label = { stringResource(R.string.seconds_short, it) },
                            choose = { actions.save(Keys.SEEK_SECONDS, it) },
                            isTv = isTv,
                        )
                        ChoiceSection(
                            title = stringResource(R.string.default_speed),
                            values = listOf(.75f, 1f, 1.25f, 1.5f, 2f),
                            selected = settings.playbackSpeed,
                            label = { "${it}×" },
                            choose = { actions.save(Keys.PLAYBACK_SPEED, it) },
                            isTv = isTv,
                        )
                        ChoiceSection(
                            title = stringResource(R.string.video_fit),
                            values = VideoFit.entries,
                            selected = settings.videoFit,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.VIDEO_FIT, it.name) },
                            isTv = isTv,
                        )
                        ChoiceSection(
                            title = stringResource(R.string.subtitle_size),
                            values = SubtitleSize.entries,
                            selected = settings.subtitleSize,
                            label = { stringResource(it.label) },
                            choose = { actions.save(Keys.SUBTITLE_SIZE, it.name) },
                            isTv = isTv,
                        )
                    }
                }

                item("overlay") {
                    SettingsGroup(title = stringResource(R.string.settings_group_player_overlay), isTv = isTv) {
                        SwitchItem(stringResource(R.string.show_buffer), settings.showBuffer, isTv) { actions.save(Keys.SHOW_BUFFER, it) }
                        SwitchItem(stringResource(R.string.show_end_time), settings.showEndTime, isTv) { actions.save(Keys.SHOW_END_TIME, it) }
                        ChoiceSection(
                            title = stringResource(R.string.buffer_window),
                            subtitle = stringResource(R.string.buffer_window_hint),
                            values = listOf(0, 15, 30, 60, 120, 180),
                            selected = settings.bufferSeconds,
                            label = { if (it == 0) stringResource(R.string.layout_auto) else stringResource(R.string.seconds_short, it) },
                            choose = { actions.save(Keys.BUFFER_SECONDS, it) },
                            isTv = isTv,
                        )
                    }
                }

                if (isTv) {
                    item("tv") {
                        SettingsGroup(title = stringResource(R.string.settings_group_tv), isTv = true) {
                            SwitchItem(stringResource(R.string.tv_center_pauses), settings.tvCenterPauses, true) { actions.save(Keys.TV_CENTER_PAUSES, it) }
                            if (settings.tvCenterPauses) {
                                SwitchItem(stringResource(R.string.tv_pause_shows_controls), settings.tvPauseShowsControls, true) { actions.save(Keys.TV_PAUSE_SHOWS_CONTROLS, it) }
                            }
                        }
                    }
                }

                item("updates") {
                    SettingsGroup(title = stringResource(R.string.settings_group_updates), isTv = isTv) {
                        SwitchItem(
                            label = stringResource(R.string.auto_update_check),
                            checked = settings.autoUpdateCheck,
                            isTv = isTv,
                            subtitle = stringResource(R.string.auto_update_check_hint),
                        ) { actions.save(Keys.AUTO_UPDATE_CHECK, it) }
                        CheckUpdatesRow(
                            version = version,
                            updateState = updateState,
                            isTv = isTv,
                            onCheck = onCheckForUpdates,
                        )
                    }
                }

                if (version.isNotBlank()) {
                    item("version") {
                        val inset = if (isTv) 4.dp else 20.dp
                        Text(
                            "${stringResource(R.string.app_name)} · ${stringResource(R.string.about_version, version)}",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = inset, vertical = 16.dp),
                        )
                    }
                }
            }
        }
    }

    if (showCountriesPicker) {
        MultiCountryPickerModal(
            title = stringResource(R.string.hidden_countries),
            hint = stringResource(R.string.hidden_countries_hint),
            countries = countries,
            loading = countriesLoading,
            value = settings.hiddenCountries,
            isTv = isTv,
            onRetry = onRetryCountries,
            onApply = { actions.save(Keys.HIDDEN_COUNTRIES, it) },
            dismiss = { showCountriesPicker = false },
        )
    }
}

@Composable
private fun CheckUpdatesRow(
    version: String,
    updateState: UpdateState,
    isTv: Boolean,
    onCheck: () -> Unit,
) {
    val checking = updateState is UpdateState.Checking
    val summary = when (updateState) {
        is UpdateState.Checking -> stringResource(R.string.update_checking)
        UpdateState.UpToDate -> stringResource(R.string.update_up_to_date)
        is UpdateState.Available -> stringResource(R.string.update_version_transition, version, updateState.release.version)
        is UpdateState.Downloading -> stringResource(
            if (updateState.verifying) R.string.update_verifying else R.string.update_downloading,
        )
        else -> if (version.isNotBlank()) stringResource(R.string.about_version, version) else ""
    }
    if (isTv) {
        TvListItem(
            selected = false,
            enabled = !checking,
            onClick = onCheck,
            leadingContent = { TvIcon(Icons.Default.SystemUpdate, contentDescription = null) },
            headlineContent = { TvText(stringResource(R.string.check_for_updates)) },
            supportingContent = summary.takeIf { it.isNotEmpty() }?.let { { TvText(it) } },
            trailingContent = {
                if (checking) CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                else TvIcon(Icons.Default.ChevronRight, contentDescription = null)
            },
            modifier = Modifier.fillMaxWidth().tvFocusMemory("settings:check_updates"),
            scale = ListItemScale.None,
        )
    } else {
        ListItem(
            leadingContent = { Icon(Icons.Default.SystemUpdate, contentDescription = null) },
            headlineContent = { Text(stringResource(R.string.check_for_updates)) },
            supportingContent = summary.takeIf { it.isNotEmpty() }?.let { { Text(it) } },
            trailingContent = {
                if (checking) CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                else Icon(Icons.Default.ChevronRight, contentDescription = null)
            },
            modifier = Modifier.fillMaxWidth().clickable(enabled = !checking, onClick = onCheck),
            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        )
    }
}

@Composable
private fun HiddenCountriesSummaryRow(
    countries: List<Country>,
    value: String,
    isTv: Boolean,
    onOpen: () -> Unit,
) {
    val language = ConfigurationCompat.getLocales(LocalConfiguration.current)[0]?.language
    val selectedNames = remember(value, countries, language) {
        parseSelectedCountryCodes(value, countries)
            .mapNotNull { localizedCountryName(it, countries, language) }
            .distinct()
    }
    val summary = when {
        selectedNames.isEmpty() -> stringResource(R.string.hidden_countries_none)
        selectedNames.size <= 3 -> selectedNames.joinToString(", ")
        else -> pluralStringResource(R.plurals.hidden_countries_count, selectedNames.size, selectedNames.size)
    }
    if (isTv) {
        TvListItem(
            selected = false,
            onClick = onOpen,
            leadingContent = { TvIcon(Icons.Default.Public, contentDescription = null) },
            headlineContent = { TvText(stringResource(R.string.hidden_countries)) },
            supportingContent = { TvText(summary) },
            trailingContent = { TvIcon(Icons.Default.ChevronRight, contentDescription = null) },
            modifier = Modifier.fillMaxWidth().tvFocusMemory("settings:hidden_countries"),
            scale = ListItemScale.None,
        )
    } else {
        ListItem(
            leadingContent = { Icon(Icons.Default.Public, contentDescription = null) },
            headlineContent = { Text(stringResource(R.string.hidden_countries)) },
            supportingContent = { Text(summary) },
            trailingContent = { Icon(Icons.Default.ChevronRight, contentDescription = null) },
            modifier = Modifier.fillMaxWidth().clickable(onClick = onOpen),
            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        )
    }
}

@Composable
private fun SettingsGroup(
    title: String,
    isTv: Boolean,
    isFirst: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) {
    val inset = if (isTv) 0.dp else 16.dp
    val topSpace = if (isFirst) 0.dp else 18.dp
    Text(
        text = title,
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(start = inset + 4.dp, top = topSpace, bottom = 6.dp).sectionHeading(),
    )
    val modifier = Modifier
        .fillMaxWidth()
        .padding(horizontal = inset, vertical = 2.dp)
    if (isTv) {
        TvSurface(
            modifier = modifier,
            shape = MaterialTheme.shapes.large,
            colors = SurfaceDefaults.colors(containerColor = TvMaterialTheme.colorScheme.surfaceVariant),
        ) {
            Column(Modifier.padding(vertical = 8.dp).focusRestorer().focusGroup(), content = content)
        }
    } else {
        Card(
            modifier = modifier,
            shape = MaterialTheme.shapes.large,
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceColorAtElevation(3.dp)),
        ) {
            Column(Modifier.padding(vertical = 8.dp), content = content)
        }
    }
}

@Composable
private fun SectionHeader(title: String, subtitle: String? = null) {
    Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) {
        Text(
            text = title,
            modifier = Modifier.sectionHeading(),
            style = MaterialTheme.typography.titleMedium,
        )
        if (subtitle != null) {
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun <T> ChoiceSection(
    title: String,
    values: Iterable<T>,
    selected: T,
    label: @Composable (T) -> String,
    choose: (T) -> Unit,
    isTv: Boolean,
    subtitle: String? = null,
) {
    SectionHeader(title, subtitle)
    FlowRow(
        modifier = Modifier
            .padding(start = 16.dp, end = 16.dp, top = 2.dp, bottom = 10.dp)
            .selectableGroup()
            .then(if (isTv) Modifier.focusRestorer().focusGroup() else Modifier),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        values.forEach { value ->
            if (isTv) {
                TvFilterChip(
                    selected = selected == value,
                    onClick = { choose(value) },
                    modifier = Modifier
                        .tvFocusMemory("settings:$title:${label(value)}")
                        .semantics { role = Role.RadioButton },
                    scale = SelectableChipScale.None,
                ) {
                    TvText(label(value))
                }
            } else {
                MovoChoiceChip(
                    selected = selected == value,
                    onClick = { choose(value) },
                    label = { Text(label(value)) },
                    modifier = Modifier.semantics { role = Role.RadioButton },
                )
            }
        }
    }
}

@Composable
private fun SwitchItem(
    label: String,
    checked: Boolean,
    isTv: Boolean,
    subtitle: String? = null,
    onCheckedChange: (Boolean) -> Unit,
) {
    if (isTv) {
        TvListItem(
            selected = false,
            onClick = { onCheckedChange(!checked) },
            headlineContent = { TvText(label) },
            supportingContent = subtitle?.let { { TvText(it) } },
            trailingContent = { TvSwitch(checked = checked, onCheckedChange = null) },
            modifier = Modifier.fillMaxWidth().tvFocusMemory("settings:$label"),
            scale = ListItemScale.None,
        )
        return
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .toggleable(
                value = checked,
                role = Role.Switch,
                onValueChange = onCheckedChange,
            )
            .padding(vertical = 12.dp, horizontal = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(label, style = MaterialTheme.typography.bodyLarge)
            if (subtitle != null) {
                Text(subtitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        Switch(checked = checked, onCheckedChange = null)
    }
}

private val LayoutMode.label: Int get() = when (this) {
    LayoutMode.Auto -> R.string.layout_auto
    LayoutMode.Phone -> R.string.layout_phone
    LayoutMode.Tv -> R.string.layout_tv
}

private val ThemePref.label: Int get() = when (this) {
    ThemePref.System -> R.string.theme_system
    ThemePref.Light -> R.string.theme_light
    ThemePref.Dark -> R.string.theme_dark
}

internal val VideoFit.label: Int get() = when (this) {
    VideoFit.Contain -> R.string.video_contain
    VideoFit.Cover -> R.string.video_cover
    VideoFit.Fill -> R.string.video_fill
}
