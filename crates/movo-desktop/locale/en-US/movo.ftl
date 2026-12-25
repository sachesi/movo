# Application and chrome
app-summary = Browse catalogs, search titles, sync favorites and watch history, and play streams.
open-movo = Open Movo
quit = Quit
preferences = Preferences
keyboard-shortcuts = Keyboard Shortcuts
refresh = Refresh
back = Back
cancel = Cancel
apply = Apply
close = Close
done = Done

# Sidebar sections and destinations
section-browse = Browse
section-library = Library
nav-home = Home
nav-catalog = Catalog
nav-search = Search
nav-collections = Collections
nav-notifications = Notifications
nav-favorites = Favorites
nav-history = History

# Shortcuts dialog sections and labels
shortcuts-navigation = Navigation
shortcuts-home = Home
shortcuts-catalog = Catalog
shortcuts-collections = Collections
shortcuts-search = Search
shortcuts-favorites = Favorites
shortcuts-history = History
shortcuts-notifications = Notifications
shortcuts-refresh = Refresh Current View
shortcuts-preferences = Open Preferences
shortcuts-player = Player
shortcuts-player-play-pause = Play or Pause
shortcuts-player-fullscreen = Toggle Fullscreen
shortcuts-player-mute = Mute or Unmute
shortcuts-player-seek-back = Seek Backward
shortcuts-player-seek-forward = Seek Forward
shortcuts-player-volume-up = Volume Up
shortcuts-player-volume-down = Volume Down
shortcuts-player-close = Close Player or Exit Fullscreen

# Errors and status
err-timeout = The provider took too long to answer. Try again in a moment.
err-network = Could not reach the provider. Check your connection.
err-provider = The provider is not answering properly. Try again later.
err-session = Your session has ended. Sign in again to continue.
err-malformed = The provider sent a page this version of Movo cannot read.
err-account-changed = The account changed before the request started
err-request-stopped = The request stopped unexpectedly
err-restore-stopped = Restoring the session stopped unexpectedly
try-again = Try Again
loading = Loading
loading-more = Loading more…

# Home
home-loading = Loading Home
home-empty = Home Is Empty
home-failed = Home Did Not Load
home-continue-watching = Continue Watching
home-hot = Hot Now
home-new = New Releases
home-watching = Watching Now
home-popular = Popular
home-coming-soon = Coming Soon
view-all = View All

# Catalog
catalog-category = Category
catalog-sort = Sort
catalog-country = Country
catalog-all-countries = All Countries
catalog-all = All
catalog-movies = Movies
catalog-series = Series
catalog-cartoons = Cartoons
catalog-anime = Anime
catalog-sort-popular = Popular
catalog-sort-watching = Watching Now
catalog-sort-new = New Releases
catalog-sort-last = Recently Added
catalog-loading = Loading Catalog
catalog-empty = The Catalog Is Empty
catalog-failed = The Catalog Did Not Load

# Collections
collections-loading = Loading Collections
collections-empty = No Collections
collections-failed = Collections Did Not Load
titles-count =
    { $count ->
        [one] { $count } title
       *[other] { $count } titles
    }

# Search
search-placeholder = Search movies, series, cartoons…
search-filters = Filters
search-advanced = Advanced Search
search-recent = Recent Searches
search-clear = Clear
search-loading = Searching
search-empty = Nothing Found
search-empty-hint = Try a different title or open Filters to browse by genre, year, or country.
search-failed = Search Did Not Finish
search-prompt = Search for Something
search-prompt-hint = Type a title or open Filters to browse by genre, year, or country.
search-clear-stopped = Clearing search history stopped unexpectedly
search-load-stopped = Loading search history stopped unexpectedly
search-genre = Genre
search-year = Year
search-any = Any
search-browse = Browse

# Listings (path view)
list-empty = Nothing Found
list-failed = This List Did Not Load

# Media types
type-film = Film
type-series = TV Series
type-cartoon = Cartoon
type-anime = Anime
type-video = Video

# Details
details-failed = This Title Did Not Load
details-watch = Watch
details-continue = Continue
details-trailer = Trailer
details-favorite = Favorite
details-favorites-group = Favorites Group
details-rate = Rate
details-rated = Rated
details-comments = Comments
details-playback = Playback
details-voice-over = Voice-over
details-season = Season
details-season-number = Season { $number }
details-episodes = Episodes
details-episodes-count =
    { $count ->
        [one] { $count } episode
       *[other] { $count } episodes
    }
details-episodes-watched = { $watched } watched
details-parts-count =
    { $count ->
        [one] { $count } title
       *[other] { $count } titles
    }
details-schedule = Episode Schedule
details-genres = Genres
details-countries = Countries
details-collections = Collections
details-included-in = Included In
details-franchise = Franchise
details-related = Related
details-director = Director
details-cast = Cast
details-genres-line = Genres: { $list }
details-country-line = Country: { $list }
details-premium-item = Premium · { $name }
details-watched = Watched
details-toggle-watched = Toggle Watched Status
details-sign-in-favorites = Sign in to manage favorites
details-sign-in-rate = Sign in to rate this title
details-rated-toast = Rated { $rating } out of 10
details-no-trailer-app = No application could open the trailer
details-no-trailer = No trailer is available for this title

# Actor profile
actor-profile = Profile
actor-load-stopped = Loading the profile stopped unexpectedly
actor-roles = Roles
actor-filmography = Filmography

# Comments
comments-title = Comments
comments-previous = Previous
comments-next = Next
comments-empty = No Comments Yet
comments-page = Page { $page } of { $total }
comments-show-spoiler = Show Spoiler
comments-like = Like
comments-account-changed-load = The account changed while comments were loading
comments-account-changed-like = The account changed while the comment was being liked

# Rating dialog
rating-title = Rate This Title
rating-body = The provider accepts whole numbers from 1 to 10.
rating-label = Rating
rating-account-changed = The account changed before the rating was sent

# Favorites
favorites-collection = Collection
favorites-loading = Loading Favorites
favorites-empty = No Favorites Yet
favorites-failed = Favorites Did Not Load
favorites-sign-in = Sign In to See Your Favorites
favorites-empty-folders = No favorite collections found

# History
history-loading = Loading History
history-empty = History Is Empty
history-failed = History Did Not Load
history-sign-in = Sign In to See Your History
history-remove-title = Remove From History?
history-remove-body = This removes the title from your account history and this device.
history-remove = Remove
history-remove-tooltip = Remove from History

# Notifications
notifications-loading = Loading Notifications
notifications-empty = No Notifications
notifications-failed = Notifications Did Not Load
notifications-sign-in = Sign In to See Notifications
notifications-unread = Not opened yet

# Account and Sign In
account-title = Account
account-hdrezka = HDRezka Account
account-hdrezka-desc = Sync favorites, watch history, notifications, and premium quality.
account-profile = Profile
account-not-signed-in = Not Signed In
account-not-signed-in-hint = Sign in to sync favorites, watch history, and notifications.
account-sign-in-row-hint = Sign in with your HDRezka account
account-sign-in = Sign In
account-sign-out = Sign Out
account-sign-in-title = Sign In to HDRezka
account-sign-in-desc = Sign in with your HDRezka account to sync favorites and history.
account-username = Username or Email
account-password = Password
account-enter-credentials = Enter your username and password
account-sign-in-stopped = Signing in stopped unexpectedly
account-signed-in-as = Signed in as { $user }
account-session-only-title = Signed In for This Session Only
account-session-only-body = The system keyring is unavailable, so this session cannot be stored. You will have to sign in again the next time Movo starts.
account-sign-out-title = Sign Out?
account-sign-out-body = Local session data will be removed from this device.
account-sign-out-stopped = Signing out stopped unexpectedly
account-sign-out-secret-kept = Signed out, but the stored session was not removed
account-premium-days =
    { $days ->
        [one] Premium: { $days } day
       *[other] Premium: { $days } days
    }
account-vip = VIP / Premium
account-standard = Standard

# Settings
settings-title = Preferences
settings-tab-general = General
settings-tab-playback = Playback
settings-tab-listings = Listings
settings-appearance = Appearance
settings-theme = Theme
settings-theme-system = System
settings-theme-light = Light
settings-theme-dark = Dark
settings-initial-screen = Initial Screen
settings-playback-desc = Titles play in the built-in player by default, or in an external player of your choice.
settings-default-quality = Default Quality
settings-ask-quality = Ask Quality Before Playback
settings-ask-quality-hint = Show the quality picker every time playback starts
settings-auto-next = Auto-Next Episode
settings-auto-next-hint = Continue with the next episode when one finishes
settings-sort-voices = Sort Voice-overs by Rating
settings-sort-voices-hint = Show the highest-rated provider voice-overs first
settings-player = Player
settings-player-command = Player Command
settings-player-builtin = Built-in
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Ask Every Time
settings-player-default = System Default
settings-player-custom = Custom Command
settings-player-missing = { $command } was not found on this system
settings-player-builtin-hint = Plays inside Movo with resume progress, subtitles, quality switching, mini-player, and detach support
settings-player-ask-hint = The chosen application receives no headers, so playback may be refused
settings-player-default-hint = The system handler receives no headers, so playback may be refused
settings-player-mpv-hint = Progress is tracked in the built-in player and mpv
settings-listings = Listings
settings-listings-desc = Titles from hidden countries are left out of Home, Catalog, and Search.
settings-hidden-countries = Hidden Countries
settings-hidden-none = None
settings-hidden-count =
    { $count ->
        [one] { $count } country hidden
       *[other] { $count } countries hidden
    }
settings-country-search = Search countries…
settings-country-clear = Clear All
settings-cache = Cache
settings-clear-cache = Clear Image Cache
settings-clear-cache-hint = Removes saved covers and posters from disk
settings-cleared = Cleared

# Playback launcher and mpv
play-sign-in = Sign in to play this title
play-voice-missing = Voice-over { $id } was not found
play-no-streams = No streams are available for the selected voice-over.
play-no-url = The provider returned no playable stream for this quality.
play-history-stopped = Loading local history stopped unexpectedly
play-mpv-stopped = Starting mpv stopped unexpectedly
play-vlc-stopped = Starting VLC stopped unexpectedly
play-custom-stopped = Starting the player stopped unexpectedly
play-start-failed = Could not start { $command }: { $error }
play-no-runtime-dir = mpv opened, but the XDG runtime directory is unavailable; progress is not tracked.
play-vlc-untracked = VLC does not report progress; the resume position is not updated.
play-custom-untracked = This player does not report progress; the resume position is not updated.
play-system-untracked = Opened with the system player; set mpv in Preferences for progress.
play-choose-app = Open Stream With
play-no-app-title = No Application Found
play-no-app-body = No application on this system can open this kind of stream.
play-open-failed = No application could open the stream
play-choose-quality = Choose Quality
play-mpv-no-ipc = mpv opened, but the history connection was not established.
play-mpv-no-track = mpv opened, but progress tracking did not start.
play-mpv-failed = mpv could not play the stream: { $error }
play-unknown-error = unknown error
play-save-stopped = Saving progress stopped unexpectedly

# Built-in player
player-loading = Opening stream…
player-failed-title = Playback Could Not Start
player-failed-short = Playback failed
player-open-external = Open Externally
player-previous-episode = Previous Episode
player-next-episode = Next Episode
player-minimize = Minimize Player
player-expand = Expand Player
player-detach = Detach Player
player-attach = Attach to Main Window
player-fullscreen = Fullscreen
player-exit-fullscreen = Exit Fullscreen
player-play = Play
player-pause = Pause
player-subtitles-track = Subtitles
