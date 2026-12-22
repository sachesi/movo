@file:OptIn(ExperimentalTvMaterial3Api::class)

package org.movo.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.unit.dp
import androidx.tv.material3.Border
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.ButtonColors
import androidx.tv.material3.ButtonDefaults
import androidx.tv.material3.CardDefaults
import androidx.tv.material3.CardScale
import androidx.tv.material3.ClickableChipScale
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.FilterChipDefaults
import androidx.tv.material3.Glow
import androidx.tv.material3.ListItemDefaults
import androidx.tv.material3.ListItemScale
import androidx.tv.material3.SelectableChipScale
import androidx.tv.material3.AssistChip as TvMaterialAssistChip
import androidx.tv.material3.Button as TvMaterialButton
import androidx.tv.material3.Card as TvMaterialCard
import androidx.tv.material3.FilterChip as TvMaterialFilterChip
import androidx.tv.material3.IconButton as TvMaterialIconButton
import androidx.tv.material3.ListItem as TvMaterialListItem

/**
 * The tv-material controls the television layout is built from, answering a touch as well as
 * the remote.
 *
 * tv-material's clickable surface handles exactly two things: the D-pad centre key and the
 * semantics click action. It reads no pointer input at all, so on a phone or tablet showing the
 * television layout nothing tapped responded, and a phone switched to that layout could not even
 * reach the setting to switch back. Every use in the app goes through these wrappers, which add
 * the tap; a new tv-material control belongs here too rather than at a call site.
 */
@Composable
internal fun TvButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    colors: ButtonColors = ButtonDefaults.colors(),
    content: @Composable RowScope.() -> Unit,
) = TvMaterialButton(onClick, modifier.tapToClick(enabled, onClick), enabled = enabled, colors = colors, content = content)

@Composable
internal fun TvIconButton(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    content: @Composable BoxScope.() -> Unit,
) = TvMaterialIconButton(onClick, modifier.tapToClick(enabled, onClick), enabled = enabled, content = content)

@Composable
internal fun TvFilterChip(
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    scale: SelectableChipScale = FilterChipDefaults.scale(),
    trailingIcon: (@Composable () -> Unit)? = null,
    content: @Composable () -> Unit,
) = TvMaterialFilterChip(
    selected,
    onClick,
    modifier.tapToClick(enabled, onClick),
    enabled = enabled,
    trailingIcon = trailingIcon,
    scale = scale,
    content = content,
)

@Composable
internal fun TvAssistChip(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    leadingIcon: (@Composable () -> Unit)? = null,
    trailingIcon: (@Composable () -> Unit)? = null,
    content: @Composable () -> Unit,
) = TvMaterialAssistChip(
    onClick,
    modifier.tapToClick(enabled, onClick),
    enabled = enabled,
    leadingIcon = leadingIcon,
    trailingIcon = trailingIcon,
    // No scale: these sit in rows that clip to their own height, which cut the focused chip off.
    scale = ClickableChipScale.None,
    content = content,
)

@Composable
internal fun TvListItem(
    selected: Boolean,
    onClick: () -> Unit,
    headlineContent: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    supportingContent: (@Composable () -> Unit)? = null,
    leadingContent: (@Composable BoxScope.() -> Unit)? = null,
    trailingContent: (@Composable () -> Unit)? = null,
    scale: ListItemScale = ListItemDefaults.scale(),
) = TvMaterialListItem(
    selected = selected,
    onClick = onClick,
    headlineContent = headlineContent,
    modifier = modifier.tapToClick(enabled, onClick),
    enabled = enabled,
    supportingContent = supportingContent,
    leadingContent = leadingContent,
    trailingContent = trailingContent,
    scale = scale,
)

/**
 * A card lifts a little and takes a thick border in the accent colour when focused. The library's
 * own focus border is a thin hairline in the text colour, which from across a room is not there.
 * The lift stays small because the rows and grids that hold cards clip to their own bounds.
 * Drawn with the theme's card shape, so the focus border follows the same corners as the phone's.
 */
@Composable
internal fun TvCard(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    scale: CardScale = CardScale.None,
    content: @Composable ColumnScope.() -> Unit,
) {
    val shape = MaterialTheme.shapes.medium
    TvMaterialCard(
        onClick,
        modifier.tapToClick(true, onClick),
        shape = CardDefaults.shape(shape),
        colors = CardDefaults.colors(
            containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
            focusedContainerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ),
        scale = scale,
        border = CardDefaults.border(
            focusedBorder = Border(BorderStroke(3.dp, TvMaterialTheme.colorScheme.primary), shape = shape),
        ),
        glow = CardDefaults.glow(Glow.None, Glow.None, Glow.None),
        content = content,
    )
}

/**
 * A tap on a tv-material surface takes its focus and runs its click. Focus first, so the
 * highlight follows the finger the way it follows the remote and the focus memory records the
 * row the user left from. Skipped on real televisions, which have no touchscreen and would
 * otherwise allocate hundreds of unused pointer-input coroutines and ripple draw nodes.
 */
@Composable
private fun Modifier.tapToClick(enabled: Boolean, onClick: () -> Unit): Modifier {
    if (LocalConfiguration.current.isTelevision) return this
    val focusRequester = remember { FocusRequester() }
    val interactionSource = remember { MutableInteractionSource() }
    val latestEnabled by rememberUpdatedState(enabled)
    val latestOnClick by rememberUpdatedState(onClick)
    return this
        .focusRequester(focusRequester)
        .indication(interactionSource, ripple())
        .pointerInput(interactionSource) {
            detectTapGestures(
                onPress = { offset ->
                    if (!latestEnabled) return@detectTapGestures
                    val press = PressInteraction.Press(offset)
                    interactionSource.emit(press)
                    val released = tryAwaitRelease()
                    interactionSource.emit(
                        if (released) PressInteraction.Release(press) else PressInteraction.Cancel(press),
                    )
                },
                onTap = {
                    if (!latestEnabled) return@detectTapGestures
                    runCatching { focusRequester.requestFocus() }
                    latestOnClick()
                },
            )
        }
}

/**
 * Moves TV focus out of a single-line [androidx.compose.material3.OutlinedTextField] on D-pad
 * navigation once the soft keyboard is dismissed, instead of trapping arrows inside the text input.
 */
internal fun Modifier.tvTextFieldDpadEscape(
    isTv: Boolean,
    focusManager: FocusManager,
    escapeHorizontal: Boolean = false,
): Modifier {
    if (!isTv) return this
    return onPreviewKeyEvent { event ->
        if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
        val direction = when (event.key) {
            Key.DirectionUp -> FocusDirection.Up
            Key.DirectionDown -> FocusDirection.Down
            Key.DirectionLeft -> if (escapeHorizontal) FocusDirection.Left else null
            Key.DirectionRight -> if (escapeHorizontal) FocusDirection.Right else null
            else -> null
        } ?: return@onPreviewKeyEvent false
        focusManager.moveFocus(direction)
    }
}
