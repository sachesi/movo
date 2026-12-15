package org.movo.app.settings

import org.movo.app.R
import org.movo.app.core.Tab
import android.content.Context
import androidx.datastore.core.handlers.ReplaceFileCorruptionHandler
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.map
import java.io.IOException

/**
 * UI-only configuration persisted with Jetpack DataStore Preferences (typed, coroutine-first,
 * no blocking `SharedPreferences` reads). Observed as state so Settings changes re-compose
 * the whole UI live — e.g. switching Phone ↔ TV mode takes effect instantly.
 */

enum class LayoutMode { Auto, Phone, Tv }
enum class ThemePref { System, Light, Dark }
enum class VideoFit { Contain, Cover, Fill }
enum class SubtitleSize(val label: Int, val fraction: Float) {
    Small(R.string.subtitle_size_small, 0.044f),
    Normal(R.string.subtitle_size_normal, 0.0533f),
    Large(R.string.subtitle_size_large, 0.068f),
}

/**
 * How the player resolves a stream's quality.
 * `Max` selects the highest resolution; fixed modes prefer their exact label and otherwise
 * select the closest available resolution.
 */
enum class QualityMode(val label: Int, val targetHeight: Int? = null) {
    Max(R.string.quality_max),
    P480(R.string.quality_480, 480),
    P720(R.string.quality_720, 720),
    P1080(R.string.quality_1080, 1080),
    P2160(R.string.quality_4k, 2160),
}

private const val SETTINGS_NAME = "movo_settings"

// A truncated preferences file otherwise fails every write with no read ever having thrown
// (reads already fall back to defaults), and Settings writes are launched from composables with
// nothing to catch it.
private val Context.settingsDataStore by preferencesDataStore(
    name = SETTINGS_NAME,
    corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
)

/** Preference keys; `internal` because callers name them when saving. */
internal object Keys {
    val LAYOUT_MODE = stringPreferencesKey("layout_mode")
    val THEME = stringPreferencesKey("theme")
    val USE_DYNAMIC_COLOR = booleanPreferencesKey("use_dynamic_color")
    val QUALITY_MODE = stringPreferencesKey("quality_mode")
    val AUTO_NEXT = booleanPreferencesKey("auto_next")
    val PICTURE_IN_PICTURE = booleanPreferencesKey("picture_in_picture")
    val SEEK_SECONDS = intPreferencesKey("seek_seconds")
    val PLAYBACK_SPEED = floatPreferencesKey("playback_speed")
    val VIDEO_FIT = stringPreferencesKey("video_fit")
    val SUBTITLE_SIZE = stringPreferencesKey("subtitle_size")
    val SHOW_BUFFER = booleanPreferencesKey("show_buffer")
    val SHOW_END_TIME = booleanPreferencesKey("show_end_time")
    val BUFFER_SECONDS = intPreferencesKey("buffer_seconds")
    val TV_CENTER_PAUSES = booleanPreferencesKey("tv_center_pauses")
    val TV_PAUSE_SHOWS_CONTROLS = booleanPreferencesKey("tv_pause_shows_controls")
    val ASK_QUALITY = booleanPreferencesKey("ask_quality")
    val SAVE_QUALITY = booleanPreferencesKey("save_quality")
    val LAST_QUALITY = stringPreferencesKey("last_quality")
    val SORT_VOICES = booleanPreferencesKey("sort_voices")
    val INITIAL_TAB = stringPreferencesKey("initial_tab")
    val HIDDEN_COUNTRIES = stringPreferencesKey("hidden_countries")
    val AUTO_UPDATE_CHECK = booleanPreferencesKey("auto_update_check")
    val LAST_UPDATE_CHECK_MS = longPreferencesKey("last_update_check_ms")
    val SKIPPED_UPDATE_VERSION = stringPreferencesKey("skipped_update_version")
}

data class AppSettings(
    val layoutMode: LayoutMode = LayoutMode.Auto,
    val theme: ThemePref = ThemePref.System,
    val useDynamicColor: Boolean = true,
    val qualityMode: QualityMode = QualityMode.P1080,
    val autoNext: Boolean = true,
    /** Phone layout only: playback follows the user out of the app in a floating window. */
    val pictureInPicture: Boolean = false,
    val seekSeconds: Int = 10,
    val playbackSpeed: Float = 1f,
    val videoFit: VideoFit = VideoFit.Contain,
    val subtitleSize: SubtitleSize = SubtitleSize.Normal,
    val showBuffer: Boolean = true,
    val showEndTime: Boolean = true,
    val bufferSeconds: Int = 0,
    val tvCenterPauses: Boolean = true,
    val tvPauseShowsControls: Boolean = true,
    val askQuality: Boolean = false,
    val saveQuality: Boolean = true,
    val lastQuality: String? = null,
    val sortVoices: Boolean = false,
    val initialTab: Tab = Tab.Catalog,
    /** Country names, comma-separated as typed; titles from them are left out of listings. */
    val hiddenCountries: String = "",
    val autoUpdateCheck: Boolean = false,
    val lastUpdateCheckMs: Long = 0L,
    val skippedUpdateVersion: String = "",
)

internal inline fun <reified T : Enum<T>> safeValueOf(name: String?, default: T): T {
    if (name == null) return default
    return runCatching { enumValueOf<T>(name) }.getOrDefault(default)
}

/** Flow of the current settings, defaulting sensibly for first-run users. */
val Context.settings: Flow<AppSettings>
    get() = settingsDataStore.data
        .catch { if (it is IOException) emit(emptyPreferences()) else throw it }
        .map { prefs ->
            AppSettings(
                layoutMode = safeValueOf(prefs[Keys.LAYOUT_MODE], LayoutMode.Auto),
                theme = safeValueOf(prefs[Keys.THEME], ThemePref.System),
                useDynamicColor = prefs[Keys.USE_DYNAMIC_COLOR] ?: true,
                qualityMode = safeValueOf(prefs[Keys.QUALITY_MODE], QualityMode.P1080),
                autoNext = prefs[Keys.AUTO_NEXT] ?: true,
                pictureInPicture = prefs[Keys.PICTURE_IN_PICTURE] ?: false,
                seekSeconds = prefs[Keys.SEEK_SECONDS] ?: 10,
                playbackSpeed = prefs[Keys.PLAYBACK_SPEED] ?: 1f,
                videoFit = safeValueOf(prefs[Keys.VIDEO_FIT], VideoFit.Contain),
                subtitleSize = safeValueOf(prefs[Keys.SUBTITLE_SIZE], SubtitleSize.Normal),
                showBuffer = prefs[Keys.SHOW_BUFFER] ?: true,
                showEndTime = prefs[Keys.SHOW_END_TIME] ?: true,
                bufferSeconds = prefs[Keys.BUFFER_SECONDS] ?: 0,
                tvCenterPauses = prefs[Keys.TV_CENTER_PAUSES] ?: true,
                tvPauseShowsControls = prefs[Keys.TV_PAUSE_SHOWS_CONTROLS] ?: true,
                askQuality = prefs[Keys.ASK_QUALITY] ?: false,
                saveQuality = prefs[Keys.SAVE_QUALITY] ?: true,
                lastQuality = prefs[Keys.LAST_QUALITY],
                sortVoices = prefs[Keys.SORT_VOICES] ?: false,
                initialTab = safeValueOf(prefs[Keys.INITIAL_TAB], Tab.Catalog),
                hiddenCountries = prefs[Keys.HIDDEN_COUNTRIES] ?: "",
                autoUpdateCheck = prefs[Keys.AUTO_UPDATE_CHECK] ?: false,
                lastUpdateCheckMs = prefs[Keys.LAST_UPDATE_CHECK_MS] ?: 0L,
                skippedUpdateVersion = prefs[Keys.SKIPPED_UPDATE_VERSION] ?: "",
            )
        }

/**
 * Writes one preference. Callers name the key, so a new setting needs a key and a call site
 * rather than another one-line wrapper. Enum-valued settings store their [Enum.name].
 */
suspend fun <T> Context.save(key: Preferences.Key<T>, value: T) {
    settingsDataStore.edit { it[key] = value }
}
