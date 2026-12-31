@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalAnimationApi::class,
    ExperimentalMaterial3WindowSizeClassApi::class,
    ExperimentalComposeUiApi::class,
    ExperimentalTvMaterial3Api::class,
)

package org.movo.app

import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import org.movo.app.ui.LocalFold
import androidx.compose.runtime.CompositionLocalProvider
import org.movo.app.ui.LocalReducedMotion
import org.movo.app.ui.reducedMotionEnabled
import org.movo.app.account.LoginScreen
import org.movo.app.details.DetailsScreen
import org.movo.app.home.HomeFlow
import org.movo.app.ui.Loading
import org.movo.app.ui.MovoBlue
import org.movo.app.ui.TV_OVERSCAN_HORIZONTAL
import org.movo.app.ui.TV_OVERSCAN_VERTICAL
import org.movo.app.ui.toTvColorScheme
import org.movo.app.ui.TvIconButton
import org.movo.app.core.Rating
import org.movo.app.core.AppEffect
import org.movo.app.core.DetailAction
import org.movo.app.core.MovoViewModel
import org.movo.app.core.Screen
import org.movo.app.core.observeOnlineState
import org.movo.app.settings.AppSettings
import org.movo.app.settings.Keys
import org.movo.app.settings.LayoutMode
import org.movo.app.settings.ThemePref
import org.movo.app.settings.save
import org.movo.app.settings.settings
import org.movo.app.player.PlayerActions
import org.movo.app.player.PlayerScreen
import org.movo.app.update.UpdateDialog
import org.movo.app.update.UpdateRelease
import org.movo.app.update.UpdateState
import org.movo.app.update.canInstallPackages
import org.movo.app.update.installApkIntent
import org.movo.app.update.installPermissionIntent
import java.io.File
import android.annotation.SuppressLint
import android.app.UiModeManager
import android.content.Intent
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.ComponentActivity
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.ExperimentalAnimationApi
import androidx.compose.animation.core.tween
import androidx.compose.animation.core.updateTransition
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.*
import androidx.compose.material3.*
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.material3.windowsizeclass.WindowWidthSizeClass
import androidx.compose.material3.windowsizeclass.WindowHeightSizeClass
import androidx.compose.material3.windowsizeclass.calculateWindowSizeClass
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.repeatOnLifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.core.net.toUri
import androidx.core.view.WindowCompat
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.launch
import kotlinx.coroutines.flow.MutableStateFlow
import androidx.tv.material3.ExperimentalTvMaterial3Api
import androidx.tv.material3.Icon as TvIcon
import androidx.tv.material3.MaterialTheme as TvMaterialTheme

class MainActivity : ComponentActivity() {
    private val deepLinks = MutableStateFlow<String?>(null)

    /**
     * Runs when the user heads for the launcher or recents. Before Android 12 the player enters
     * picture-in-picture from here; later releases enter on their own from the parameters it sets.
     */
    var onUserLeave: (() -> Unit)? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        takeDeepLink(intent)
        enableEdgeToEdge()
        // The theme's window background only has to cover the launch, before this activity draws.
        // Left in place it is a second opaque fill of the whole screen under a Compose surface
        // that already covers it, which on a television is the single largest piece of wasted
        // fill rate in the app.
        window.setBackgroundDrawable(null)
        setContent { MovoApp(deepLinks = deepLinks, consumeDeepLink = { deepLinks.value = null }) }
    }

    override fun onUserLeaveHint() {
        super.onUserLeaveHint()
        onUserLeave?.invoke()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        takeDeepLink(intent)
    }

    /**
     * Reads the link the activity was started with, then strips it off the intent. The intent
     * survives recreation, so a link left in place is handled again on every rotation and drags
     * the user back to the title they had already navigated away from.
     */
    private fun takeDeepLink(source: Intent?) {
        deepLinks.value = source?.data?.let { titlePageUrl(it.scheme, it.host, it.encodedPath) }
        source?.data = null
    }
}

private const val PROVIDER_HOST = "hdrzk.org"

/** A title page's path: sections, then the id and the name, `/films/drama/123-name-2020.html`. */
private val TITLE_PATH = Regex("""(/[A-Za-z0-9_-]+)+/\d+-[A-Za-z0-9_-]+\.html""")

/**
 * The title page a link opens, rebuilt from its path alone, or null for anything else. The page
 * is fetched with the user's session, and any app may hand this activity a link, so a link to
 * another page of the provider, or one carrying a query, would have the app request it as the
 * user.
 */
internal fun titlePageUrl(scheme: String?, host: String?, path: String?): String? =
    path?.takeIf { scheme == "https" && host == PROVIDER_HOST && TITLE_PATH.matches(it) }
        ?.let { "https://$PROVIDER_HOST$it" }

/** The smallest width the platform itself files under "tablet" (`sw600dp`). */
private const val TABLET_MIN_WIDTH_DP = 600

enum class Section { Home, Settings }

/**
 * Root composable. Resolves the Material 3 color scheme (dynamic color when available),
 * determines the effective Phone/TV mode (manual override in Settings wins over auto-detection)
 * and routes between full-screen surfaces: splash, login, the first-class player, the detail view
 * and the adaptive home flow (tabs + Settings).
 */
@Composable
private fun MovoApp(
    deepLinks: kotlinx.coroutines.flow.StateFlow<String?>,
    consumeDeepLink: () -> Unit,
    model: MovoViewModel = viewModel(),
) {
    val context = LocalContext.current
    val configuration = LocalConfiguration.current
    // The settings flow is built per read, and the collector below is keyed on the flow instance,
    // so an unremembered read restarted the DataStore collection on every recomposition here.
    val settingsFlow = remember(context) { context.settings }
    val loadedSettings by settingsFlow.collectAsStateWithLifecycle(initialValue = null)

    val isSystemTv =
        configuration.uiMode and Configuration.UI_MODE_TYPE_MASK ==
            Configuration.UI_MODE_TYPE_TELEVISION ||
            // From the application: on Android 14 the service never lets go of the context it came from.
            (context.applicationContext.getSystemService(Context.UI_MODE_SERVICE) as UiModeManager)
                .currentModeType == Configuration.UI_MODE_TYPE_TELEVISION

    val settings = loadedSettings
    if (settings == null) {
        val systemDark = isSystemInDarkTheme() || isSystemTv
        MaterialTheme(colorScheme = movoStaticColorScheme(systemDark), shapes = MOVO_SHAPES) {
            Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                Splash { Loading(stringResource(R.string.restoring_session)) }
            }
        }
        return
    }

    // Tablets and unfolded foldables use the adaptive Material 3 touch layout (NavigationRail,
    // ripples, pull-to-refresh, PiP, share); TV mode is reserved for real Android TV devices
    // unless the user picks it explicitly in Settings.
    val isBigScreen = configuration.smallestScreenWidthDp >= TABLET_MIN_WIDTH_DP
    val isTv = when (settings.layoutMode) {
        LayoutMode.Auto -> isSystemTv
        LayoutMode.Phone -> false
        LayoutMode.Tv -> true
    }

    val activity = checkNotNull(LocalActivity.current) { "MovoApp must be hosted by an activity" }
    val windowSize = calculateWindowSizeClass(activity)
    val useRail = usesNavigationRail(isTv, windowSize.widthSizeClass)
    val compactHeight = windowSize.heightSizeClass == WindowHeightSizeClass.Compact

    val isDark = resolveDarkTheme(settings.theme, isSystemInDarkTheme(), isTv)
    val dynamic = settings.useDynamicColor && Build.VERSION.SDK_INT >= 31
    val colorScheme = when {
        dynamic && isDark -> dynamicDarkColorScheme(context)
        dynamic -> dynamicLightColorScheme(context)
        else -> movoStaticColorScheme(isDark)
    }

    val systemUi = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
    SideEffect {
        systemUi.isAppearanceLightStatusBars = !isDark
        systemUi.isAppearanceLightNavigationBars = !isDark
    }

    val reducedMotion = remember(context) { reducedMotionEnabled(context) }
    val layout by remember(activity) { WindowInfoTracker.getOrCreate(activity).windowLayoutInfo(activity) }
        .collectAsStateWithLifecycle(initialValue = null)
    val fold = layout?.displayFeatures
        ?.filterIsInstance<FoldingFeature>()
        // A hinge held half open, or one that splits the display flat, as a dual screen does.
        ?.firstOrNull { it.state == FoldingFeature.State.HALF_OPENED || it.isSeparating }
    CompositionLocalProvider(
        LocalReducedMotion provides reducedMotion,
        LocalFold provides fold,
    ) {
        // The tv-material controls carry their own theme; restated once here from the resolved
        // scheme so every surface, the details page and its dialogs included, uses one palette.
        // One set of corners for the whole app: cards, grouped settings and modals used to carry
        // their own literal radii next to components on the library defaults.
        MaterialTheme(colorScheme = colorScheme, shapes = MOVO_SHAPES) {
            TvMaterialTheme(colorScheme = colorScheme.toTvColorScheme(isDark)) {
                Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    val screen by model.screen.collectAsStateWithLifecycle(initialValue = Screen.Restoring)
                    val deepLink by deepLinks.collectAsStateWithLifecycle()
                    val updateState by model.updateState.collectAsStateWithLifecycle()
                    val isOnline by remember(context) { observeOnlineState(context) }
                        .collectAsStateWithLifecycle(initialValue = true)
                    var wasOffline by remember { mutableStateOf(false) }
                    LaunchedEffect(isOnline, screen, isTv) {
                        if (!isOnline) {
                            wasOffline = true
                        } else if (wasOffline) {
                            wasOffline = false
                            if (screen == Screen.Home) model.retry(isTv)
                        }
                    }
                    LaunchedEffect(screen, settings.autoUpdateCheck) {
                        if (screen == Screen.Home && settings.autoUpdateCheck) {
                            model.maybeAutoCheckForUpdates(
                                enabled = true,
                                lastCheckMs = settings.lastUpdateCheckMs,
                                skippedVersion = settings.skippedUpdateVersion,
                            )
                        }
                    }
                    val installerUnavailableText = stringResource(R.string.update_installer_unavailable)
                    val launchInstall: (UpdateRelease, File) -> Unit = { release, apkFile ->
                        if (!canInstallPackages(context)) {
                            model.markUpdateNeedsPermission(release, apkFile)
                        } else {
                            runCatching { context.startActivity(installApkIntent(context, apkFile)) }
                                .onSuccess { model.dismissUpdate() }
                                .onFailure { model.markUpdateInstallFailed(installerUnavailableText, release) }
                        }
                    }
                    LaunchedEffect(updateState) {
                        val ready = updateState as? UpdateState.ReadyToInstall ?: return@LaunchedEffect
                        launchInstall(ready.release, ready.apkFile)
                    }
                    val lifecycle = LocalLifecycleOwner.current.lifecycle
                    DisposableEffect(lifecycle, updateState) {
                        val pending = updateState as? UpdateState.NeedsPermission
                        val observer = LifecycleEventObserver { _, event ->
                            if (event == Lifecycle.Event.ON_RESUME && pending != null && canInstallPackages(context)) {
                                model.markUpdateReadyToInstall(pending.release, pending.apkFile)
                            }
                        }
                        lifecycle.addObserver(observer)
                        onDispose { lifecycle.removeObserver(observer) }
                    }
                    // Screen.Player and Screen.Trailer are exclusive branches of the `when` below,
                    // so the details route would otherwise leave composition under them and lose
                    // its rememberSaveable state (focus memory, list scroll) on the way back.
                    // Holding it here keeps that state alive across the trip; cleared once the
                    // user is back at Home so a title visited earlier in the session cannot pin
                    // its saved state in memory forever.
                    val detailsState = rememberSaveableStateHolder()
                    LaunchedEffect(screen, settings.initialTab, isTv) {
                        if (screen == Screen.Home) model.ensureHomeLoaded(settings.initialTab, isTv)
                    }
                    // A layout change after that swaps what the Catalog tab shows; the initial tab
                    // is not applied again, so the new surface has to be asked for here.
                    var appliedLayout by rememberSaveable { mutableStateOf<Boolean?>(null) }
                    LaunchedEffect(screen, isTv) {
                        if (screen != Screen.Home) return@LaunchedEffect
                        if (appliedLayout != null && appliedLayout != isTv) model.layoutChanged(isTv)
                        appliedLayout = isTv
                    }
                    LaunchedEffect(screen, deepLink) {
                        val url = deepLink ?: return@LaunchedEffect
                        if (screen == Screen.Home || screen == Screen.Details) {
                            consumeDeepLink()
                            model.openDetails(url)
                        }
                    }
                    val snackbars = remember { SnackbarHostState() }
                    // Collected once here rather than per screen: a message can be raised while playback
                    // is on top, and the player is not inside the home Scaffold.
                    LaunchedEffect(model, lifecycle) {
                        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
                            model.effects.collect { effect ->
                                when (effect) {
                                    is AppEffect.Message -> snackbars.showSnackbar(effect.text)
                                }
                            }
                        }
                    }
                    Box(Modifier.fillMaxSize()) {
                        when (screen) {
                            Screen.Restoring -> Splash { Loading(stringResource(R.string.restoring_session)) }
                            Screen.Login -> LoginRoute(model, isTv)
                            // Keyed on the smallest width, not the current one: the current width
                            // changes with the very rotation the lock imposes, which on a phone
                            // opened in landscape flipped the lock on and off with every turn.
                            Screen.Player -> PlayerRoute(model, settings, isTv, lockLandscape = !isBigScreen)
                            Screen.Trailer -> TrailerRoute(model, isTv)
                            Screen.Home, Screen.Details -> {
                                val routeTransition = updateTransition(targetState = screen, label = "route")
                                LaunchedEffect(routeTransition.currentState, routeTransition.targetState) {
                                    if (routeTransition.currentState == Screen.Home && routeTransition.targetState == Screen.Home) {
                                        detailsState.removeState("details")
                                    }
                                }
                                routeTransition.AnimatedContent(
                                    transitionSpec = {
                                        when {
                                            reducedMotion || isTv -> EnterTransition.None togetherWith ExitTransition.None
                                            targetState == Screen.Details ->
                                                (fadeIn(tween(220)) + scaleIn(tween(220), initialScale = 0.96f)) togetherWith
                                                    fadeOut(tween(160))
                                            else ->
                                                fadeIn(tween(180)) togetherWith
                                                    (fadeOut(tween(180)) + scaleOut(tween(180), targetScale = 0.96f))
                                        }
                                    },
                                ) { activeScreen ->
                                    when (activeScreen) {
                                        Screen.Details -> detailsState.SaveableStateProvider("details") {
                                            DetailsRoute(
                                                model,
                                                isTv,
                                                windowSize.widthSizeClass != WindowWidthSizeClass.Compact,
                                                settings,
                                            )
                                        }
                                        else -> HomeRoute(model, isTv, useRail, compactHeight, settings)
                                    }
                                }
                            }
                        }
                        AnimatedVisibility(
                            visible = !isOnline && (screen == Screen.Home || screen == Screen.Details),
                            modifier = Modifier
                                .align(Alignment.TopCenter)
                                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top))
                                .padding(top = if (isTv) TV_OVERSCAN_VERTICAL else 8.dp),
                            enter = fadeIn(),
                            exit = fadeOut(),
                        ) {
                            OfflineBanner()
                        }
                        SnackbarHost(
                            snackbars,
                            // Outside every Scaffold; keep clear of Player ControlBar at bottom and TV overscan.
                            if (screen == Screen.Player) {
                                Modifier
                                    .align(Alignment.TopCenter)
                                    .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top))
                                    .padding(top = (if (isTv) TV_OVERSCAN_VERTICAL else 8.dp) + 68.dp)
                            } else {
                                Modifier
                                    .align(Alignment.BottomCenter)
                                    .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom))
                                    .padding(bottom = if (isTv) TV_OVERSCAN_VERTICAL else 0.dp)
                            },
                        )
                        if (screen != Screen.Player && screen != Screen.Trailer) {
                            UpdateDialog(
                                state = updateState,
                                currentVersion = remember(model) { model.currentAppVersion() },
                                isTv = isTv,
                                onDownload = model::downloadUpdate,
                                onCancelDownload = model::cancelUpdateDownload,
                                onSkipVersion = model::skipUpdateVersion,
                                onOpenPermissionSettings = {
                                    runCatching { context.startActivity(installPermissionIntent(context)) }
                                },
                                onInstall = launchInstall,
                                onDismiss = model::dismissUpdate,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun OfflineBanner() {
    Surface(
        shape = RoundedCornerShape(20.dp),
        color = MaterialTheme.colorScheme.surfaceContainerHighest,
        contentColor = MaterialTheme.colorScheme.onSurface,
        tonalElevation = 4.dp,
        shadowElevation = 2.dp,
    ) {
        Row(
            Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(Icons.Default.CloudOff, contentDescription = null, modifier = Modifier.size(16.dp))
            Text(stringResource(R.string.offline_banner), style = MaterialTheme.typography.labelMedium)
        }
    }
}

private fun movoStaticColorScheme(isDark: Boolean): ColorScheme = if (isDark) {
    darkColorScheme(
        primary = MovoBlue,
        onPrimary = Color(0xFF003258),
        primaryContainer = Color(0xFF00497D),
        onPrimaryContainer = Color(0xFFD1E4FF),
        secondary = Color(0xFFBBC7DB),
        onSecondary = Color(0xFF253140),
        secondaryContainer = Color(0xFF253345),
        onSecondaryContainer = Color(0xFFD7E3F7),
        tertiary = Color(0xFFB9E5FF),
        onTertiary = Color(0xFF003547),
        tertiaryContainer = Color(0xFF194B63),
        onTertiaryContainer = Color(0xFFD4F0FF),
        background = Color(0xFF0E1116),
        onBackground = Color(0xFFE3E7EE),
        surface = Color(0xFF11141A),
        onSurface = Color(0xFFE3E7EE),
        surfaceVariant = Color(0xFF1C212B),
        onSurfaceVariant = Color(0xFFB8C0CE),
        surfaceContainerLowest = Color(0xFF0B0D12),
        surfaceContainerLow = Color(0xFF151921),
        surfaceContainer = Color(0xFF191E28),
        surfaceContainerHigh = Color(0xFF212734),
        surfaceContainerHighest = Color(0xFF2A3140),
        outline = Color(0xFF5D6675),
        outlineVariant = Color(0xFF333B49),
    )
} else {
    lightColorScheme(
        primary = Color(0xFF0061A4),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFD1E4FF),
        onPrimaryContainer = Color(0xFF001D36),
        secondary = Color(0xFF535F70),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFD7E3F7),
        onSecondaryContainer = Color(0xFF101C2B),
        tertiary = Color(0xFF006687),
        onTertiary = Color.White,
        tertiaryContainer = Color(0xFFC2E8FF),
        onTertiaryContainer = Color(0xFF001E2C),
        background = Color(0xFFF8F9FC),
        onBackground = Color(0xFF191C20),
        surface = Color(0xFFF8F9FC),
        onSurface = Color(0xFF191C20),
        surfaceVariant = Color(0xFFE0E5EE),
        onSurfaceVariant = Color(0xFF43474E),
        surfaceContainerLowest = Color.White,
        surfaceContainerLow = Color(0xFFF2F4F8),
        surfaceContainer = Color(0xFFECEFF5),
        surfaceContainerHigh = Color(0xFFE6E9F0),
        surfaceContainerHighest = Color(0xFFE0E4EC),
        outline = Color(0xFF73777F),
        outlineVariant = Color(0xFFC3C7CF),
    )
}

private val MOVO_SHAPES = Shapes(
    medium = RoundedCornerShape(14.dp),
    large = RoundedCornerShape(16.dp),
    extraLarge = RoundedCornerShape(24.dp),
)

internal fun usesNavigationRail(isTv: Boolean, width: WindowWidthSizeClass) =
    isTv || width != WindowWidthSizeClass.Compact

internal fun resolveDarkTheme(theme: ThemePref, systemDark: Boolean, isTv: Boolean = false) = when (theme) {
    ThemePref.System -> if (isTv) true else systemDark
    ThemePref.Light -> false
    ThemePref.Dark -> true
}

@Composable
private fun LoginRoute(model: MovoViewModel, isTv: Boolean) {
    val state by model.state.collectAsStateWithLifecycle()
    LoginScreen(
        loading = state.loading,
        error = state.error,
        isTv = isTv,
        login = model::login,
        clearError = model::clearError,
    )
}

@Composable
private fun PlayerRoute(model: MovoViewModel, settings: AppSettings, isTv: Boolean, lockLandscape: Boolean) {
    val state by model.state.collectAsStateWithLifecycle()
    val stream = state.stream ?: return
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    // Both scan every episode of every season, so they are kept off the recomposition path.
    val adjacentEpisodes = remember(state.details, stream) {
        model.hasAdjacentEpisode(-1) to model.hasAdjacentEpisode(1)
    }
    val streamIdentity = remember(stream.id, stream.translatorId, stream.season, stream.episode) {
        listOf(stream.id, stream.translatorId, stream.season, stream.episode)
    }
    val resumePositionMs = remember(streamIdentity) { model.currentPlaybackPositionMs() }
    val actions = remember(model, settings.saveQuality, settings.qualityMode, scope, context) {
        object : PlayerActions {
            override fun saveProgress(positionMs: Long, durationMs: Long) = model.saveProgress(positionMs, durationMs)
            override fun playbackStarted(onResult: (Boolean) -> Unit) = model.playbackStarted(onResult)
            override fun playbackCompleted() = model.playbackCompleted()
            override fun close(completed: Boolean, positionMs: Long, durationMs: Long) {
                model.closePlayer(completed, positionMs, durationMs)
            }

            override fun previousEpisode(completed: Boolean) {
                model.previousEpisode(completed, settings.qualityMode)
            }

            override fun nextEpisode(completed: Boolean) {
                model.nextEpisode(completed, settings.qualityMode)
            }

            override fun playEpisode(season: Long, episode: Long, completed: Boolean) {
                model.playEpisode(season, episode, completed, settings.qualityMode)
            }

            override fun openRating(positionMs: Long, durationMs: Long) =
                model.openPlayerAction(DetailAction.Rating, positionMs, durationMs)

            override fun qualityChanged(quality: String, persist: Boolean) {
                model.selectPlaybackQuality(quality, fallback = !persist)
                if (persist && settings.saveQuality) scope.launch { context.save(Keys.LAST_QUALITY, quality) }
            }
        }
    }
    PlayerScreen(
        bundle = stream,
        title = state.details?.title.orEmpty(),
        resumePositionMs = resumePositionMs,
        preferredQuality = state.playbackQuality,
        syncError = state.error,
        isTv = isTv,
        hasPreviousEpisode = adjacentEpisodes.first,
        hasNextEpisode = adjacentEpisodes.second,
        seasons = state.details?.seasons.orEmpty(),
        settings = settings,
        actions = actions,
        lockLandscape = lockLandscape,
    )
}

/** Keeps a [WebView] on the one host it started on, over https only. */
private class SameHostWebViewClient(private val host: String?, private val onLoaded: () -> Unit) : WebViewClient() {
    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
        val url = request.url
        return !(url.scheme == "https" && url.host == host)
    }

    override fun onPageFinished(view: WebView, url: String?) = onLoaded()
}

@Composable
@SuppressLint("SetJavaScriptEnabled")
private fun TrailerRoute(model: MovoViewModel, isTv: Boolean) {
    val state by model.state.collectAsStateWithLifecycle()
    val url = state.trailerUrl ?: return
    val context = LocalContext.current
    // The embed shows nothing until its page has loaded, which on a slow link is seconds of
    // black; the spinner says the trailer is on its way.
    var loading by remember(url) { mutableStateOf(true) }
    val webView = remember(url) {
        runCatching {
            WebView(context).apply {
                settings.javaScriptEnabled = true
                settings.mediaPlaybackRequiresUserGesture = false
                settings.allowFileAccess = false
                settings.allowContentAccess = false
                settings.mixedContentMode = android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW
                webChromeClient = WebChromeClient()
                // The embed comes from the provider, so it is scripted content this app does not
                // control. Pin it to the host it was loaded from: a trailer never needs to navigate
                // anywhere else, and without this the page picks where the user goes next.
                webViewClient = SameHostWebViewClient(url.toUri().host) { loading = false }
                loadUrl(url)
            }
        }.getOrNull()
    }
    val lifecycleOwner = LocalLifecycleOwner.current
    // Leaving the app does not leave the composition, so without this the trailer keeps playing
    // its audio over whatever the user switched to.
    if (webView != null) {
        DisposableEffect(lifecycleOwner, webView) {
            val observer = LifecycleEventObserver { _, event ->
                when (event) {
                    Lifecycle.Event.ON_PAUSE -> webView.onPause()
                    Lifecycle.Event.ON_RESUME -> webView.onResume()
                    else -> Unit
                }
            }
            lifecycleOwner.lifecycle.addObserver(observer)
            onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
        }
    }
    BackHandler { model.clearTrailer() }
    Box(Modifier.fillMaxSize().background(Color.Black)) {
        if (webView != null) {
            // destroy() has to run after the view has left the composition's hierarchy, which
            // onRelease guarantees and DisposableEffect's onDispose does not.
            AndroidView(
                factory = { webView },
                onRelease = { it.stopLoading(); it.destroy() },
                modifier = Modifier.fillMaxSize(),
            )
            if (loading) CircularProgressIndicator(Modifier.align(Alignment.Center), color = Color.White)
        } else {
            Text(
                stringResource(R.string.operation_failed),
                color = Color.White,
                modifier = Modifier.align(Alignment.Center),
            )
        }
        val backModifier = Modifier
            .align(Alignment.TopStart)
            // Edge to edge, so without the insets the button sat under the status bar.
            .windowInsetsPadding(WindowInsets.safeDrawing)
            .padding(
                horizontal = if (isTv) TV_OVERSCAN_HORIZONTAL else 16.dp,
                vertical = if (isTv) TV_OVERSCAN_VERTICAL else 16.dp,
            )
        if (isTv) {
            TvIconButton(model::clearTrailer, backModifier) {
                TvIcon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
            }
        } else {
            IconButton(model::clearTrailer, backModifier) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back), tint = Color.White)
            }
        }
    }
}

@Composable
private fun DetailsRoute(
    model: MovoViewModel,
    isTv: Boolean,
    wideContent: Boolean,
    settings: AppSettings,
) {
    val state by model.state.collectAsStateWithLifecycle()
    DetailsScreen(state, isTv, wideContent, settings, model)
}

@Composable
private fun HomeRoute(
    model: MovoViewModel,
    isTv: Boolean,
    useRail: Boolean,
    compactHeight: Boolean,
    settings: AppSettings,
) {
    val state by model.state.collectAsStateWithLifecycle()
    HomeFlow(state, isTv, useRail, compactHeight, model, settings)
}

@Composable
private fun Splash(content: @Composable () -> Unit) {
    // Edge-to-edge draws under the camera cutout; keep the branding clear of display
    // cutouts and system bars instead of centering in the full screen.
    Box(
        Modifier
            .fillMaxSize()
            .windowInsetsPadding(WindowInsets.displayCutout)
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(
                stringResource(R.string.app_name),
                style = MaterialTheme.typography.headlineMedium,
                color = MaterialTheme.colorScheme.primary,
            )
            Text(
                stringResource(R.string.splash_tagline),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            content()
        }
    }
}
