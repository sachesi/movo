@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalTvMaterial3Api::class,
    ExperimentalComposeUiApi::class,
)

package org.movo.app.ui

import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.itemsIndexed
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.focus.focusRestorer
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.os.ConfigurationCompat
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.SelectableChipScale
import androidx.tv.material3.Text as TvText
import org.movo.app.R
import org.movo.app.core.Country

internal val POPULAR_COUNTRY_CODES = listOf(
    "us", "gb", "ua", "ru", "fr", "de", "jp", "kr", "cn",
    "in", "tr", "it", "es", "ca", "pl", "by", "su",
)

internal data class NamedCountry(val country: Country, val label: String)

internal data class CountryGroups(
    val popular: List<NamedCountry>,
    val other: List<NamedCountry>,
    val filtered: List<NamedCountry>?,
)

internal fun Country.localizedName(language: String?): String = when (language) {
    "uk" -> name.uk
    "ru" -> name.ru
    else -> name.en
}

internal fun canonicalCountryCode(token: String, countries: List<Country>): String {
    val lower = token.trim().lowercase()
    return countries.firstOrNull { lower == it.code || lower in it.aliases }?.code ?: lower
}

internal fun parseSelectedCountryCodes(value: String, countries: List<Country>): List<String> =
    value.split(',')
        .map { it.trim() }
        .filter { it.isNotEmpty() }
        .map { canonicalCountryCode(it, countries) }
        .distinct()

internal fun localizedCountryName(code: String?, countries: List<Country>, language: String?): String? {
    if (code.isNullOrBlank()) return null
    val normalized = canonicalCountryCode(code, countries)
    return countries.firstOrNull { it.code == normalized }?.localizedName(language) ?: code
}

internal fun partitionCountries(
    countries: List<Country>,
    language: String?,
    query: String,
): CountryGroups {
    val named = countries.distinctBy { it.code }.map { NamedCountry(it, it.localizedName(language)) }
    val trimmed = query.trim()
    if (trimmed.isNotEmpty()) {
        val matches = named
            .filter { (country, label) ->
                label.contains(trimmed, ignoreCase = true) ||
                    country.code.equals(trimmed, ignoreCase = true) ||
                    country.aliases.any { it.contains(trimmed, ignoreCase = true) }
            }
            .sortedWith(
                compareByDescending<NamedCountry> { it.label.startsWith(trimmed, ignoreCase = true) }
                    .thenBy { it.label },
            )
        return CountryGroups(popular = emptyList(), other = emptyList(), filtered = matches)
    }
    val byCode = named.associateBy { it.country.code }
    val popular = POPULAR_COUNTRY_CODES.mapNotNull { byCode[it] }
    val popularSet = popular.mapTo(HashSet()) { it.country.code }
    val other = named.filter { it.country.code !in popularSet }.sortedBy { it.label }
    return CountryGroups(popular = popular, other = other, filtered = null)
}

@Composable
internal fun MultiCountryPickerModal(
    title: String,
    hint: String,
    countries: List<Country>,
    loading: Boolean,
    value: String,
    isTv: Boolean,
    onRetry: () -> Unit,
    onApply: (String) -> Unit,
    dismiss: () -> Unit,
) {
    val language = ConfigurationCompat.getLocales(LocalConfiguration.current)[0]?.language
    var selected by remember(value, countries) { mutableStateOf(parseSelectedCountryCodes(value, countries)) }
    var query by remember { mutableStateOf("") }
    val groups = remember(countries, language, query) { partitionCountries(countries, language, query) }
    val selectedSet = remember(selected) { selected.toSet() }
    val toggle: (String) -> Unit = { code ->
        selected = if (code in selectedSet) selected.filterNot { it == code } else selected + code
    }
    val applyAndClose = {
        onApply(selected.joinToString(", "))
        dismiss()
    }

    CountryModalFrame(isTv = isTv, dismiss = dismiss) {
        Column(
            Modifier.fillMaxHeight(if (isTv) 1f else 0.88f).padding(horizontal = 24.dp, vertical = 18.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(title, style = MaterialTheme.typography.headlineSmall, modifier = Modifier.sectionHeading())
                Text(hint, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (selected.isNotEmpty()) {
                SelectedCountriesRow(selected, countries, language, isTv, onRemove = toggle)
            }
            if (!isTv && countries.isNotEmpty()) {
                CountrySearchField(query) { query = it }
            }
            Box(Modifier.weight(1f).fillMaxWidth().clipToBounds()) {
                when {
                    loading && countries.isEmpty() -> CountryLoadingBox()
                    countries.isEmpty() -> CountryRetryBox(isTv, onRetry)
                    isTv -> TvCountryGrid(
                        groups = groups,
                        selectedCodes = selectedSet,
                        showAllOption = false,
                        allSelected = false,
                        onSelectAll = {},
                        onToggle = toggle,
                    )
                    else -> TouchCountryList(
                        groups = groups,
                        selectedCodes = selectedSet,
                        multiSelect = true,
                        showAllOption = false,
                        allSelected = false,
                        onSelectAll = {},
                        onPick = toggle,
                    )
                }
            }
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            MultiPickerFooter(
                selectedCount = selected.size,
                isTv = isTv,
                onClear = { selected = emptyList() },
                onCancel = dismiss,
                onApply = applyAndClose,
            )
        }
    }
}

@Composable
internal fun SingleCountryPickerModal(
    title: String,
    countries: List<Country>,
    loading: Boolean,
    selectedCode: String?,
    allowAll: Boolean,
    isTv: Boolean,
    onRetry: () -> Unit,
    onSelect: (String?) -> Unit,
    dismiss: () -> Unit,
) {
    val language = ConfigurationCompat.getLocales(LocalConfiguration.current)[0]?.language
    var query by remember { mutableStateOf("") }
    val groups = remember(countries, language, query) { partitionCountries(countries, language, query) }
    val normalizedSelected = remember(selectedCode, countries) {
        selectedCode?.let { canonicalCountryCode(it, countries) }
    }
    val selectedSet = remember(normalizedSelected) { setOfNotNull(normalizedSelected) }
    val pick: (String?) -> Unit = { code ->
        onSelect(code)
        dismiss()
    }

    CountryModalFrame(isTv = isTv, dismiss = dismiss) {
        Column(
            Modifier.fillMaxHeight(if (isTv) 1f else 0.88f).padding(horizontal = 24.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text(title, style = MaterialTheme.typography.headlineSmall, modifier = Modifier.weight(1f).sectionHeading())
                if (isTv) {
                    TvButton(onClick = dismiss) { TvText(stringResource(R.string.cancel)) }
                }
            }
            if (!isTv && countries.isNotEmpty()) {
                CountrySearchField(query) { query = it }
            }
            Box(Modifier.weight(1f).fillMaxWidth().clipToBounds()) {
                when {
                    loading && countries.isEmpty() -> CountryLoadingBox()
                    countries.isEmpty() -> CountryRetryBox(isTv, onRetry)
                    isTv -> TvCountryGrid(
                        groups = groups,
                        selectedCodes = selectedSet,
                        showAllOption = allowAll,
                        allSelected = normalizedSelected == null,
                        onSelectAll = { pick(null) },
                        onToggle = { pick(it) },
                    )
                    else -> TouchCountryList(
                        groups = groups,
                        selectedCodes = selectedSet,
                        multiSelect = false,
                        showAllOption = allowAll && query.isBlank(),
                        allSelected = normalizedSelected == null,
                        onSelectAll = { pick(null) },
                        onPick = { pick(it) },
                    )
                }
            }
        }
    }
}

@Composable
private fun CountryModalFrame(isTv: Boolean, dismiss: () -> Unit, content: @Composable () -> Unit) {
    if (isTv) {
        Dialog(
            onDismissRequest = dismiss,
            properties = DialogProperties(usePlatformDefaultWidth = false),
        ) {
            Surface(
                modifier = Modifier
                    .fillMaxWidth(0.84f)
                    .widthIn(max = 820.dp)
                    .fillMaxHeight(0.88f)
                    .focusRestorer()
                    .focusGroup(),
                shape = MaterialTheme.shapes.extraLarge,
                tonalElevation = 6.dp,
            ) { content() }
        }
    } else {
        ModalBottomSheet(
            onDismissRequest = dismiss,
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        ) { content() }
    }
}

@Composable
private fun MultiPickerFooter(
    selectedCount: Int,
    isTv: Boolean,
    onClear: () -> Unit,
    onCancel: () -> Unit,
    onApply: () -> Unit,
) {
    Row(
        Modifier.fillMaxWidth().then(if (isTv) Modifier.focusRestorer().focusGroup() else Modifier),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (selectedCount > 0) {
            if (isTv) TvButton(onClick = onClear) { TvText(stringResource(R.string.clear)) }
            else TextButton(onClick = onClear) { Text(stringResource(R.string.clear)) }
        }
        Spacer(Modifier.weight(1f))
        val applyLabel = stringResource(R.string.apply) + if (selectedCount > 0) " ($selectedCount)" else ""
        if (isTv) {
            TvButton(onClick = onCancel) { TvText(stringResource(R.string.cancel)) }
            TvButton(
                onClick = onApply,
                colors = TvButtonDefaults.colors(
                    containerColor = TvMaterialTheme.colorScheme.primary,
                    contentColor = TvMaterialTheme.colorScheme.onPrimary,
                ),
            ) { TvText(applyLabel) }
        } else {
            TextButton(onClick = onCancel) { Text(stringResource(R.string.cancel)) }
            Button(onClick = onApply) { Text(applyLabel) }
        }
    }
}

@Composable
private fun SelectedCountriesRow(
    selectedCodes: List<String>,
    countries: List<Country>,
    language: String?,
    isTv: Boolean,
    onRemove: (String) -> Unit,
) {
    LazyRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = if (isTv) Modifier.fillMaxWidth().focusRestorer().focusGroup() else Modifier.fillMaxWidth(),
    ) {
        items(selectedCodes, key = { "selected:$it" }) { code ->
            val label = localizedCountryName(code, countries, language) ?: code
            if (isTv) {
                TvFilterChip(
                    selected = true,
                    onClick = { onRemove(code) },
                    scale = SelectableChipScale.None,
                    trailingIcon = { TvIcon(Icons.Default.Close, contentDescription = null, modifier = Modifier.size(16.dp)) },
                ) { TvText(label) }
            } else {
                InputChip(
                    selected = true,
                    onClick = { onRemove(code) },
                    label = { Text(label) },
                    trailingIcon = { Icon(Icons.Default.Close, contentDescription = null, modifier = Modifier.size(16.dp)) },
                )
            }
        }
    }
}

@Composable
private fun CountrySearchField(query: String, onQueryChange: (String) -> Unit) {
    OutlinedTextField(
        value = query,
        onValueChange = onQueryChange,
        modifier = Modifier.fillMaxWidth(),
        singleLine = true,
        label = { Text(stringResource(R.string.filter_countries)) },
        leadingIcon = { Icon(Icons.Default.Search, contentDescription = null) },
        trailingIcon = if (query.isNotEmpty()) {
            {
                IconButton(onClick = { onQueryChange("") }) {
                    Icon(Icons.Default.Clear, contentDescription = stringResource(R.string.clear_search))
                }
            }
        } else null,
    )
}

@Composable
private fun TvCountryGrid(
    groups: CountryGroups,
    selectedCodes: Set<String>,
    showAllOption: Boolean,
    allSelected: Boolean,
    onSelectAll: () -> Unit,
    onToggle: (String) -> Unit,
) {
    TvFocusPivot {
        LazyVerticalGrid(
            columns = GridCells.Fixed(3),
            contentPadding = PaddingValues(vertical = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.fillMaxWidth().focusRestorer().focusGroup(),
        ) {
            if (showAllOption) {
                item(key = "tv-country-all", span = { GridItemSpan(maxLineSpan) }) {
                    TvFilterChip(
                        selected = allSelected,
                        onClick = onSelectAll,
                        modifier = Modifier.fillMaxWidth().tvInitialFocus(),
                        scale = SelectableChipScale.None,
                        trailingIcon = if (allSelected) {
                            { TvIcon(Icons.Default.Check, contentDescription = null, modifier = Modifier.size(18.dp)) }
                        } else null,
                    ) { TvText(stringResource(R.string.all_countries)) }
                }
            }
            if (groups.popular.isNotEmpty()) {
                item(key = "header-popular", span = { GridItemSpan(maxLineSpan) }) {
                    CountrySectionTitle(stringResource(R.string.popular_countries))
                }
                itemsIndexed(groups.popular, key = { _, item -> "pop:${item.country.code}" }) { index, item ->
                    TvCountryGridTile(
                        item = item,
                        selected = item.country.code in selectedCodes,
                        initialFocus = !showAllOption && index == 0,
                        onClick = { onToggle(item.country.code) },
                    )
                }
            }
            if (groups.other.isNotEmpty()) {
                item(key = "header-all", span = { GridItemSpan(maxLineSpan) }) {
                    CountrySectionTitle(stringResource(R.string.all_countries))
                }
                itemsIndexed(groups.other, key = { _, item -> "all:${item.country.code}" }) { index, item ->
                    TvCountryGridTile(
                        item = item,
                        selected = item.country.code in selectedCodes,
                        initialFocus = !showAllOption && groups.popular.isEmpty() && index == 0,
                        onClick = { onToggle(item.country.code) },
                    )
                }
            }
        }
    }
}

@Composable
private fun TvCountryGridTile(
    item: NamedCountry,
    selected: Boolean,
    initialFocus: Boolean,
    onClick: () -> Unit,
) {
    TvFilterChip(
        selected = selected,
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().tvInitialFocus(initialFocus),
        scale = SelectableChipScale.None,
        trailingIcon = if (selected) {
            { TvIcon(Icons.Default.Check, contentDescription = null, modifier = Modifier.size(16.dp)) }
        } else null,
    ) {
        TvText(item.label, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun TouchCountryList(
    groups: CountryGroups,
    selectedCodes: Set<String>,
    multiSelect: Boolean,
    showAllOption: Boolean,
    allSelected: Boolean,
    onSelectAll: () -> Unit,
    onPick: (String) -> Unit,
) {
    val filtered = groups.filtered
    if (filtered != null && filtered.isEmpty()) {
        Empty(stringResource(R.string.no_countries_match), icon = Icons.Default.Public)
        return
    }
    LazyColumn(verticalArrangement = Arrangement.spacedBy(2.dp)) {
        if (showAllOption) {
            item("touch-country-all") {
                TouchCountryRow(
                    label = stringResource(R.string.all_countries),
                    selected = allSelected,
                    multiSelect = false,
                    onClick = onSelectAll,
                )
            }
        }
        if (filtered != null) {
            items(filtered, key = { "filtered:${it.country.code}" }) { item ->
                TouchCountryRow(item.label, item.country.code in selectedCodes, multiSelect) { onPick(item.country.code) }
            }
        } else {
            if (groups.popular.isNotEmpty()) {
                item("header-popular") { CountrySectionTitle(stringResource(R.string.popular_countries)) }
                items(groups.popular, key = { "pop:${it.country.code}" }) { item ->
                    TouchCountryRow(item.label, item.country.code in selectedCodes, multiSelect) { onPick(item.country.code) }
                }
            }
            if (groups.other.isNotEmpty()) {
                item("header-all") { CountrySectionTitle(stringResource(R.string.all_countries)) }
                items(groups.other, key = { "all:${it.country.code}" }) { item ->
                    TouchCountryRow(item.label, item.country.code in selectedCodes, multiSelect) { onPick(item.country.code) }
                }
            }
        }
    }
}

@Composable
private fun TouchCountryRow(
    label: String,
    selected: Boolean,
    multiSelect: Boolean,
    onClick: () -> Unit,
) {
    val container = if (selected) MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.45f) else Color.Transparent
    ListItem(
        headlineContent = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        trailingContent = {
            when {
                multiSelect -> Checkbox(checked = selected, onCheckedChange = null)
                selected -> Icon(Icons.Default.Check, contentDescription = null, tint = MaterialTheme.colorScheme.primary)
            }
        },
        modifier = Modifier
            .fillMaxWidth()
            .clip(MaterialTheme.shapes.medium)
            .toggleable(
                value = selected,
                role = if (multiSelect) Role.Checkbox else Role.RadioButton,
                onValueChange = { onClick() },
            ),
        colors = ListItemDefaults.colors(containerColor = container),
    )
}

@Composable
private fun CountrySectionTitle(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 8.dp, bottom = 2.dp).sectionHeading(),
    )
}

@Composable
private fun CountryLoadingBox() {
    Box(Modifier.fillMaxWidth().height(200.dp), contentAlignment = Alignment.Center) {
        CircularProgressIndicator()
    }
}

@Composable
private fun CountryRetryBox(isTv: Boolean, onRetry: () -> Unit) {
    Box(Modifier.fillMaxWidth().height(200.dp), contentAlignment = Alignment.Center) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(stringResource(R.string.operation_failed), color = MaterialTheme.colorScheme.onSurfaceVariant)
            if (isTv) {
                TvButton(onClick = onRetry, modifier = Modifier.tvInitialFocus()) {
                    TvIcon(Icons.Default.Refresh, contentDescription = null)
                    Spacer(Modifier.width(6.dp))
                    TvText(stringResource(R.string.retry))
                }
            } else {
                Button(onClick = onRetry) {
                    Icon(Icons.Default.Refresh, contentDescription = null)
                    Spacer(Modifier.width(6.dp))
                    Text(stringResource(R.string.retry))
                }
            }
        }
    }
}
