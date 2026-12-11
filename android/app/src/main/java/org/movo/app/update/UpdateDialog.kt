@file:OptIn(ExperimentalTvMaterial3Api::class)

package org.movo.app.update

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.tv.material3.ButtonDefaults as TvButtonDefaults
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.MaterialTheme as TvMaterialTheme
import androidx.tv.material3.Text as TvText
import org.movo.app.R
import org.movo.app.ui.TvButton
import org.movo.app.ui.tvInitialFocus
import java.io.File

internal sealed interface UpdateState {
    data object Idle : UpdateState
    data class Checking(val manual: Boolean) : UpdateState
    data object UpToDate : UpdateState
    data class Available(val release: UpdateRelease) : UpdateState
    data class Downloading(
        val release: UpdateRelease,
        val downloadedBytes: Long,
        val totalBytes: Long,
        val verifying: Boolean = false,
    ) : UpdateState

    data class NeedsPermission(val release: UpdateRelease, val apkFile: File) : UpdateState
    data class ReadyToInstall(val release: UpdateRelease, val apkFile: File) : UpdateState
    data class Failed(val message: String, val release: UpdateRelease? = null) : UpdateState
}

@Composable
internal fun UpdateDialog(
    state: UpdateState,
    currentVersion: String,
    isTv: Boolean,
    onDownload: (UpdateRelease) -> Unit,
    onCancelDownload: () -> Unit,
    onSkipVersion: (String) -> Unit,
    onOpenPermissionSettings: () -> Unit,
    onInstall: (UpdateRelease, File) -> Unit,
    onDismiss: () -> Unit,
) {
    when (state) {
        is UpdateState.Available -> AvailableUpdateDialog(
            release = state.release,
            currentVersion = currentVersion,
            isTv = isTv,
            onDownload = { onDownload(state.release) },
            onSkip = { onSkipVersion(state.release.version) },
            onDismiss = onDismiss,
        )
        is UpdateState.Downloading -> DownloadingUpdateDialog(
            state = state,
            isTv = isTv,
            onCancel = onCancelDownload,
        )
        is UpdateState.NeedsPermission -> PermissionUpdateDialog(
            release = state.release,
            isTv = isTv,
            onOpenSettings = onOpenPermissionSettings,
            onInstall = { onInstall(state.release, state.apkFile) },
            onDismiss = onDismiss,
        )
        is UpdateState.ReadyToInstall -> ReadyInstallDialog(
            release = state.release,
            isTv = isTv,
            onInstall = { onInstall(state.release, state.apkFile) },
            onDismiss = onDismiss,
        )
        is UpdateState.Failed -> FailedUpdateDialog(
            message = state.message,
            release = state.release,
            isTv = isTv,
            onRetry = { state.release?.let(onDownload) ?: onDismiss() },
            onDismiss = onDismiss,
        )
        UpdateState.Idle, is UpdateState.Checking, UpdateState.UpToDate -> Unit
    }
}

@Composable
private fun AvailableUpdateDialog(
    release: UpdateRelease,
    currentVersion: String,
    isTv: Boolean,
    onDownload: () -> Unit,
    onSkip: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.update_available_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(
                    text = stringResource(R.string.update_version_transition, currentVersion, release.version),
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
                if (release.apkSizeBytes > 0L) {
                    Text(
                        text = formatMegabytes(release.apkSizeBytes),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                if (release.notes.isNotBlank()) {
                    Text(
                        text = release.notes,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier
                            .heightIn(max = 220.dp)
                            .verticalScroll(rememberScrollState()),
                    )
                }
            }
        },
        confirmButton = {
            UpdatePrimaryButton(stringResource(R.string.update_download), isTv, onClick = onDownload)
        },
        dismissButton = {
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                UpdateSecondaryButton(stringResource(R.string.update_skip_version), isTv, onClick = onSkip)
                UpdateSecondaryButton(stringResource(R.string.update_later), isTv, onClick = onDismiss)
            }
        },
    )
}

@Composable
private fun DownloadingUpdateDialog(
    state: UpdateState.Downloading,
    isTv: Boolean,
    onCancel: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onCancel,
        title = {
            Text(
                stringResource(if (state.verifying) R.string.update_verifying else R.string.update_downloading),
            )
        },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (!state.verifying && state.totalBytes > 0L) {
                    val progress = (state.downloadedBytes.toFloat() / state.totalBytes).coerceIn(0f, 1f)
                    LinearProgressIndicator(progress = { progress }, modifier = Modifier.fillMaxWidth())
                    Text(
                        text = "${formatMegabytes(state.downloadedBytes)} / ${formatMegabytes(state.totalBytes)}",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                }
            }
        },
        confirmButton = {
            UpdateSecondaryButton(stringResource(R.string.cancel), isTv, initialFocus = isTv, onClick = onCancel)
        },
    )
}

@Composable
private fun PermissionUpdateDialog(
    release: UpdateRelease,
    isTv: Boolean,
    onOpenSettings: () -> Unit,
    onInstall: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.update_permission_title)) },
        text = { Text(stringResource(R.string.update_permission_message, release.version)) },
        confirmButton = {
            UpdatePrimaryButton(stringResource(R.string.update_open_settings), isTv, onClick = onOpenSettings)
        },
        dismissButton = {
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                UpdateSecondaryButton(stringResource(R.string.update_install), isTv, onClick = onInstall)
                UpdateSecondaryButton(stringResource(R.string.cancel), isTv, onClick = onDismiss)
            }
        },
    )
}

@Composable
private fun ReadyInstallDialog(
    release: UpdateRelease,
    isTv: Boolean,
    onInstall: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.update_available_title)) },
        text = { Text(release.title) },
        confirmButton = {
            UpdatePrimaryButton(stringResource(R.string.update_install), isTv, onClick = onInstall)
        },
        dismissButton = {
            UpdateSecondaryButton(stringResource(R.string.cancel), isTv, onClick = onDismiss)
        },
    )
}

@Composable
private fun FailedUpdateDialog(
    message: String,
    release: UpdateRelease?,
    isTv: Boolean,
    onRetry: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.settings_group_updates)) },
        text = { Text(stringResource(R.string.update_failed, message)) },
        confirmButton = {
            if (release != null) {
                UpdatePrimaryButton(stringResource(R.string.retry), isTv, onClick = onRetry)
            } else {
                UpdatePrimaryButton(stringResource(R.string.dismiss), isTv, onClick = onDismiss)
            }
        },
        dismissButton = if (release != null) {
            { UpdateSecondaryButton(stringResource(R.string.cancel), isTv, onClick = onDismiss) }
        } else null,
    )
}

@Composable
private fun UpdatePrimaryButton(label: String, isTv: Boolean, onClick: () -> Unit) {
    if (isTv) {
        TvButton(
            onClick = onClick,
            modifier = Modifier.tvInitialFocus(),
            colors = TvButtonDefaults.colors(
                containerColor = TvMaterialTheme.colorScheme.primary,
                contentColor = TvMaterialTheme.colorScheme.onPrimary,
            ),
        ) { TvText(label) }
    } else {
        Button(onClick = onClick) { Text(label) }
    }
}

@Composable
private fun UpdateSecondaryButton(
    label: String,
    isTv: Boolean,
    initialFocus: Boolean = false,
    onClick: () -> Unit,
) {
    if (isTv) {
        TvButton(onClick = onClick, modifier = Modifier.tvInitialFocus(initialFocus)) { TvText(label) }
    } else {
        TextButton(onClick = onClick) { Text(label) }
    }
}

private fun formatMegabytes(bytes: Long): String {
    val tenths = ((bytes.coerceAtLeast(0L) * 10L) / (1024L * 1024L)).toInt()
    return "${tenths / 10}.${tenths % 10} MB"
}
