package org.movo.app

import androidx.compose.material3.MaterialTheme
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.core.app.ApplicationProvider
import org.movo.app.core.AppState
import org.movo.app.core.CatalogView
import org.movo.app.core.CoreTransport
import org.movo.app.core.Country
import org.movo.app.core.CountryName
import org.movo.app.core.Episode
import org.movo.app.core.FavoriteGroup
import org.movo.app.core.HistoryEntry
import org.movo.app.core.HomeSection
import org.movo.app.core.MediaItem
import org.movo.app.core.ProgressSnapshot
import org.movo.app.core.Season
import org.movo.app.core.Tab
import org.movo.app.core.Translator
import org.movo.app.core.MovoViewModel
import org.movo.app.core.NativeBridge
import org.movo.app.core.UserProfile
import org.movo.app.core.MediaDetails
import org.movo.app.details.DetailsScreen
import org.movo.app.home.HomeFlow
import org.movo.app.settings.SettingsActions
import org.movo.app.settings.SettingsContent
import androidx.datastore.preferences.core.Preferences
import org.movo.app.settings.AppSettings
import org.movo.app.ui.MultiCountryPickerModal
import org.movo.app.ui.SingleCountryPickerModal
import org.movo.app.update.UpdateDialog
import org.movo.app.update.UpdateRelease
import org.movo.app.update.UpdateState
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

private object EmptyCore2 : CoreTransport {
    override fun send(request: String) = """{"error":"offline"}"""
}

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [23, 28, 34])
class ScreenRenderTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    private fun model(): MovoViewModel {
        NativeBridge.transport = EmptyCore2
        return MovoViewModel(ApplicationProvider.getApplicationContext())
    }

    private val state = AppState(
        user = UserProfile(userId = "1", username = "u", loggedIn = true, vip = false),
        items = listOf(MediaItem(id = 1, title = "Dune", url = "/films/dune")),
    )

    @Test
    fun theHomeShellRendersOnAPhone() {
        val m = model()
        compose.setContent {
            MaterialTheme {
                HomeFlow(state, isTv = false, useRail = false, compactHeight = false, model = m, settings = AppSettings())
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun backOnAnotherTabReturnsToTheInitialTabInsteadOfLeaving() {
        val m = model()
        compose.setContent {
            MaterialTheme {
                HomeFlow(state.copy(tab = Tab.Search), isTv = false, useRail = false, compactHeight = false, model = m, settings = AppSettings())
            }
        }
        compose.waitForIdle()
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        assertEquals(Tab.Catalog, m.state.value.tab)
    }

    @Test
    fun theHomeShellRendersOnATv() {
        val m = model()
        compose.setContent {
            MaterialTheme {
                HomeFlow(state, isTv = true, useRail = true, compactHeight = false, model = m, settings = AppSettings())
            }
        }
        compose.waitForIdle()
    }

    private val details = MediaDetails(
        id = 1, title = "Dune", url = "/films/dune", description = "d",
        mediaType = "Film", genres = listOf("sci-fi"), countries = listOf("US"),
        directors = emptyList(), actors = emptyList(),
        translators = emptyList(), seasons = emptyList(), franchises = emptyList(),
    )

    @Test
    fun theDetailsScreenRendersOnAPhone() {
        val m = model()
        compose.setContent {
            MaterialTheme {
                DetailsScreen(state.copy(details = details), isTv = false, wideContent = false, settings = AppSettings(), model = m)
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun theDetailsScreenRendersOnATv() {
        val m = model()
        compose.setContent {
            MaterialTheme {
                DetailsScreen(state.copy(details = details), isTv = true, wideContent = true, settings = AppSettings(), model = m)
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun theSettingsScreenRenders() {
        compose.setContent {
            MaterialTheme {
                SettingsContent(
                    settings = AppSettings(),
                    isTv = false,
                    actions = object : SettingsActions {
                        override fun <T> save(key: Preferences.Key<T>, value: T) = Unit
                    },
                )
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun theTabletShellAndPhoneHomeRailsRender() {
        val m = model()
        val homeState = state.copy(
            catalogView = CatalogView.Home,
            homeSections = listOf(HomeSection("hot", listOf(MediaItem(id = 1, title = "Dune", url = "/films/dune", year = 2021, rating = 8.4f)))),
        )
        compose.setContent {
            MaterialTheme {
                HomeFlow(homeState, isTv = false, useRail = true, compactHeight = false, model = m, settings = AppSettings())
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun seriesDetailsRenderInlineEpisodesWithProgress() {
        val m = model()
        val seriesDetails = details.copy(
            mediaType = "TVSeries",
            translators = listOf(Translator(1, "Original", premium = false)),
            seasons = listOf(
                Season(1, "Season 1", listOf(Episode(1, 1, "Episode 1", watched = true), Episode(2, 1, "Episode 2"))),
            ),
        )
        val seriesState = state.copy(
            details = seriesDetails,
            episodesTranslatorId = 1L,
            resumeSeasonId = 1L,
            resumeEpisodeId = 2L,
            mediaProgress = mapOf((1L to 2L) to ProgressSnapshot(positionMs = 120_000L, durationMs = 2_400_000L)),
        )
        compose.setContent {
            MaterialTheme {
                DetailsScreen(seriesState, isTv = false, wideContent = false, settings = AppSettings(), model = m)
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun multiCountryPickerRendersOnTv() {
        val sampleCountries = listOf(
            Country("us", CountryName("USA", "США", "США"), listOf("usa", "сша")),
            Country("ua", CountryName("Ukraine", "Украина", "Україна"), listOf("ukraine", "украина", "україна")),
            Country("my", CountryName("Malaysia", "Малайзия", "Малайзія"), listOf("malaysia", "малайзия")),
        )
        compose.setContent {
            MaterialTheme {
                MultiCountryPickerModal(
                    title = "Hidden countries",
                    hint = "Hide selected",
                    countries = sampleCountries,
                    loading = false,
                    value = "us",
                    isTv = true,
                    onRetry = {},
                    onApply = {},
                    dismiss = {},
                )
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun singleCountryPickerRendersOnPhone() {
        val sampleCountries = listOf(
            Country("us", CountryName("USA", "США", "США"), listOf("usa", "сша")),
            Country("ua", CountryName("Ukraine", "Украина", "Україна"), listOf("ukraine", "украина", "україна")),
            Country("my", CountryName("Malaysia", "Малайзия", "Малайзія"), listOf("malaysia", "малайзия")),
        )
        compose.setContent {
            MaterialTheme {
                SingleCountryPickerModal(
                    title = "Country",
                    countries = sampleCountries,
                    loading = false,
                    selectedCode = "ua",
                    allowAll = true,
                    isTv = false,
                    onRetry = {},
                    onSelect = {},
                    dismiss = {},
                )
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun updateDialogRendersOnTv() {
        val release = UpdateRelease(
            version = "0.7.0",
            title = "Movo 0.7.0",
            notes = "- Improved TV performance\n- Added country filtering",
            apkUrl = "https://github.com/sachesi/movo/releases/download/v0.7.0/movo-0.7.0.apk",
            apkName = "movo-0.7.0.apk",
            apkSizeBytes = 18_200_000L,
            sha256Url = null,
            expectedDigestSha256 = "a".repeat(64),
            releasePageUrl = "https://github.com/sachesi/movo/releases/tag/v0.7.0",
        )
        compose.setContent {
            MaterialTheme {
                UpdateDialog(
                    state = UpdateState.Available(release),
                    currentVersion = "0.6.0",
                    isTv = true,
                    onDownload = {},
                    onCancelDownload = {},
                    onSkipVersion = {},
                    onOpenPermissionSettings = {},
                    onInstall = { _, _ -> },
                    onDismiss = {},
                )
            }
        }
        compose.waitForIdle()
    }

    @Test
    fun duplicateHistoryAndFavoriteGroupKeysRenderWithoutCrashing() {
        val m = model()
        val duplicateHistory = listOf(
            HistoryEntry(id = "dup-1", title = "Film A", url = "/films/a", watched = false),
            HistoryEntry(id = "dup-1", title = "Film A copy", url = "/films/a", watched = false),
        )
        val duplicateGroups = listOf(
            FavoriteGroup(id = 7L, name = "Watch later", url = "/favorites/7/", count = 2),
            FavoriteGroup(id = 7L, name = "Watch later", url = "/favorites/7/", count = 2),
        )
        val dupHomeState = state.copy(
            tab = Tab.Catalog,
            catalogView = CatalogView.Home,
            homeSections = listOf(
                HomeSection("hot", listOf(MediaItem(id = 1, title = "Dune", url = "/films/dune"))),
            ),
            history = duplicateHistory,
            favoriteGroups = duplicateGroups,
        )
        compose.setContent {
            MaterialTheme {
                HomeFlow(dupHomeState, isTv = true, useRail = true, compactHeight = false, model = m, settings = AppSettings())
            }
        }
        compose.waitForIdle()
    }
}
