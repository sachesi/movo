# Application and chrome
app-summary = Kataloge durchsuchen, Titel finden, Favoriten und Verlauf synchronisieren sowie Streams abspielen.
open-movo = Movo öffnen
quit = Beenden
preferences = Einstellungen
keyboard-shortcuts = Tastenkürzel
refresh = Aktualisieren
back = Zurück
cancel = Abbrechen
apply = Anwenden
close = Schließen
done = Fertig

# Sidebar sections and destinations
section-browse = Entdecken
section-library = Mediathek
nav-home = Start
nav-catalog = Katalog
nav-search = Suche
nav-collections = Sammlungen
nav-notifications = Benachrichtigungen
nav-favorites = Favoriten
nav-history = Verlauf

# Shortcuts dialog sections and labels
shortcuts-navigation = Navigation
shortcuts-home = Start
shortcuts-catalog = Katalog
shortcuts-collections = Sammlungen
shortcuts-search = Suche
shortcuts-favorites = Favoriten
shortcuts-history = Verlauf
shortcuts-notifications = Benachrichtigungen
shortcuts-refresh = Aktuelle Ansicht aktualisieren
shortcuts-preferences = Einstellungen öffnen
shortcuts-player = Wiedergabe
shortcuts-player-play-pause = Wiedergabe oder Pause
shortcuts-player-fullscreen = Vollbild umschalten
shortcuts-player-mute = Ton aus oder an
shortcuts-player-seek-back = Zurückspulen
shortcuts-player-seek-forward = Vorspulen
shortcuts-player-volume-up = Lauter
shortcuts-player-volume-down = Leiser
shortcuts-player-close = Player schließen oder Vollbild verlassen

# Errors and status
err-timeout = Der Anbieter hat zu lange nicht geantwortet. Bitte in einem Moment erneut versuchen.
err-network = Der Anbieter konnte nicht erreicht werden. Überprüfen Sie Ihre Verbindung.
err-provider = Der Anbieter antwortet nicht richtig. Bitte später erneut versuchen.
err-session = Ihre Sitzung ist abgelaufen. Melden Sie sich erneut an, um fortzufahren.
err-malformed = Der Anbieter hat eine Seite gesendet, die diese Version von Movo nicht lesen kann.
err-account-changed = Das Konto hat sich geändert, bevor die Anfrage gestartet wurde
err-request-stopped = Die Anfrage wurde unerwartet abgebrochen
err-restore-stopped = Das Wiederherstellen der Sitzung wurde unerwartet abgebrochen
try-again = Erneut versuchen
loading = Wird geladen
loading-more = Weitere werden geladen…

# Home
home-loading = Startseite wird geladen
home-empty = Startseite ist leer
home-failed = Startseite konnte nicht geladen werden
home-continue-watching = Weiterschauen
home-hot = Gerade angesagt
home-new = Neuerscheinungen
home-watching = Jetzt beliebt
home-popular = Beliebt
home-coming-soon = Demnächst
view-all = Alle anzeigen

# Catalog
catalog-category = Kategorie
catalog-sort = Sortierung
catalog-country = Land
catalog-all-countries = Alle Länder
catalog-all = Alle
catalog-movies = Filme
catalog-series = Serien
catalog-cartoons = Zeichentrick
catalog-anime = Anime
catalog-sort-popular = Beliebt
catalog-sort-watching = Jetzt beliebt
catalog-sort-new = Neuerscheinungen
catalog-sort-last = Kürzlich hinzugefügt
catalog-loading = Katalog wird geladen
catalog-empty = Der Katalog ist leer
catalog-failed = Der Katalog konnte nicht geladen werden

# Collections
collections-loading = Sammlungen werden geladen
collections-empty = Keine Sammlungen
collections-failed = Sammlungen konnten nicht geladen werden
titles-count =
    { $count ->
        [one] { $count } Titel
       *[other] { $count } Titel
    }

# Search
search-placeholder = Filme, Serien, Zeichentrick suchen…
search-filters = Filter
search-advanced = Erweiterte Suche
search-recent = Letzte Suchen
search-clear = Leeren
search-loading = Suche läuft
search-empty = Nichts gefunden
search-empty-hint = Versuchen Sie einen anderen Titel oder öffnen Sie Filter, um nach Genre, Jahr oder Land zu stöbern.
search-failed = Suche konnte nicht abgeschlossen werden
search-prompt = Nach etwas suchen
search-prompt-hint = Geben Sie einen Titel ein oder öffnen Sie Filter, um nach Genre, Jahr oder Land zu stöbern.
search-clear-stopped = Das Löschen des Suchverlaufs wurde unerwartet abgebrochen
search-load-stopped = Das Laden des Suchverlaufs wurde unerwartet abgebrochen
search-genre = Genre
search-year = Jahr
search-any = Beliebig
search-browse = Durchsuchen

# Listings (path view)
list-empty = Nichts gefunden
list-failed = Diese Liste konnte nicht geladen werden

# Media types
type-film = Film
type-series = Serie
type-cartoon = Zeichentrick
type-anime = Anime
type-video = Video

# Details
details-failed = Dieser Titel konnte nicht geladen werden
details-watch = Ansehen
details-continue = Fortsetzen
details-trailer = Trailer
details-favorite = Favorit
details-favorites-group = Favoritengruppe
details-rate = Bewerten
details-rated = Bewertet
details-comments = Kommentare
details-playback = Wiedergabe
details-voice-over = Synchronisation
details-season = Staffel
details-season-number = Staffel { $number }
details-episodes = Folgen
details-episodes-count =
    { $count ->
        [one] { $count } Folge
       *[other] { $count } Folgen
    }
details-episodes-watched = { $watched } gesehen
details-parts-count =
    { $count ->
        [one] { $count } Titel
       *[other] { $count } Titel
    }
details-schedule = Episodenplan
details-genres = Genres
details-countries = Länder
details-collections = Sammlungen
details-included-in = Enthalten in
details-franchise = Reihe
details-related = Ähnliche Titel
details-director = Regie
details-cast = Besetzung
details-genres-line = Genres: { $list }
details-country-line = Land: { $list }
details-premium-item = Premium · { $name }
details-watched = Gesehen
details-toggle-watched = Gesehen-Status umschalten
details-sign-in-favorites = Zum Verwalten von Favoriten anmelden
details-sign-in-rate = Zum Bewerten dieses Titels anmelden
details-rated-toast = Mit { $rating } von 10 bewertet
details-no-trailer-app = Keine Anwendung konnte den Trailer öffnen
details-no-trailer = Für diesen Titel ist kein Trailer verfügbar

# Actor profile
actor-profile = Profil
actor-load-stopped = Das Laden des Profils wurde unerwartet abgebrochen
actor-roles = Rollen
actor-filmography = Filmografie

# Comments
comments-title = Kommentare
comments-previous = Zurück
comments-next = Weiter
comments-empty = Noch keine Kommentare
comments-page = Seite { $page } von { $total }
comments-show-spoiler = Spoiler anzeigen
comments-like = Gefällt mir
comments-account-changed-load = Das Konto hat sich geändert, während Kommentare geladen wurden
comments-account-changed-like = Das Konto hat sich geändert, während der Kommentar bewertet wurde

# Rating dialog
rating-title = Diesen Titel bewerten
rating-body = Der Anbieter akzeptiert ganze Zahlen von 1 bis 10.
rating-label = Bewertung
rating-account-changed = Das Konto hat sich geändert, bevor die Bewertung gesendet wurde

# Favorites
favorites-collection = Sammlung
favorites-loading = Favoriten werden geladen
favorites-empty = Noch keine Favoriten
favorites-failed = Favoriten konnten nicht geladen werden
favorites-sign-in = Anmelden, um Ihre Favoriten zu sehen
favorites-empty-folders = Keine Favoritensammlungen gefunden

# History
history-loading = Verlauf wird geladen
history-empty = Verlauf ist leer
history-failed = Verlauf konnte nicht geladen werden
history-sign-in = Anmelden, um Ihren Verlauf zu sehen
history-remove-title = Aus dem Verlauf entfernen?
history-remove-body = Dadurch wird der Titel aus Ihrem Kontoverlauf und von diesem Gerät entfernt.
history-remove = Entfernen
history-remove-tooltip = Aus dem Verlauf entfernen

# Notifications
notifications-loading = Benachrichtigungen werden geladen
notifications-empty = Keine Benachrichtigungen
notifications-failed = Benachrichtigungen konnten nicht geladen werden
notifications-sign-in = Anmelden, um Benachrichtigungen zu sehen
notifications-unread = Noch nicht geöffnet

# Account and Sign In
account-title = Konto
account-hdrezka = HDRezka-Konto
account-hdrezka-desc = Favoriten, Wiedergabeverlauf, Benachrichtigungen und Premium-Qualität synchronisieren.
account-profile = Profil
account-not-signed-in = Nicht angemeldet
account-not-signed-in-hint = Melden Sie sich an, um Favoriten, Verlauf und Benachrichtigungen zu synchronisieren.
account-sign-in-row-hint = Mit Ihrem HDRezka-Konto anmelden
account-sign-in = Anmelden
account-sign-out = Abmelden
account-sign-in-title = Bei HDRezka anmelden
account-sign-in-desc = Melden Sie sich mit Ihrem HDRezka-Konto an, um Favoriten und Verlauf zu synchronisieren.
account-username = Benutzername oder E-Mail
account-password = Passwort
account-enter-credentials = Geben Sie Benutzername und Passwort ein
account-sign-in-stopped = Die Anmeldung wurde unerwartet abgebrochen
account-signed-in-as = Angemeldet als { $user }
account-session-only-title = Nur für diese Sitzung angemeldet
account-session-only-body = Der System-Schlüsselbund ist nicht verfügbar, daher kann diese Sitzung nicht gespeichert werden. Beim nächsten Start von Movo müssen Sie sich erneut anmelden.
account-sign-out-title = Abmelden?
account-sign-out-body = Lokale Sitzungsdaten werden von diesem Gerät entfernt.
account-sign-out-stopped = Die Abmeldung wurde unerwartet abgebrochen
account-sign-out-secret-kept = Abgemeldet, aber die gespeicherte Sitzung wurde nicht entfernt
account-premium-days =
    { $days ->
        [one] Premium: { $days } Tag
       *[other] Premium: { $days } Tage
    }
account-vip = VIP / Premium
account-standard = Standard

# Settings
settings-title = Einstellungen
settings-tab-general = Allgemein
settings-tab-playback = Wiedergabe
settings-tab-listings = Listen
settings-appearance = Erscheinungsbild
settings-theme = Design
settings-theme-system = System
settings-theme-light = Hell
settings-theme-dark = Dunkel
settings-initial-screen = Startbildschirm
settings-playback-desc = Titel werden standardmäßig im integrierten Player oder in einem externen Player Ihrer Wahl abgespielt.
settings-default-quality = Standardqualität
settings-ask-quality = Qualität vor Wiedergabe abfragen
settings-ask-quality-hint = Qualitätsauswahl vor jeder Wiedergabe anzeigen
settings-auto-next = Nächste Folge automatisch abspielen
settings-auto-next-hint = Mit der nächsten Folge fortfahren, wenn eine endet
settings-sort-voices = Synchronisationen nach Bewertung sortieren
settings-sort-voices-hint = Die am besten bewerteten Synchronisationen zuerst anzeigen
settings-player = Player
settings-player-command = Player-Befehl
settings-player-builtin = Integriert
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Jedes Mal fragen
settings-player-default = Systemstandard
settings-player-custom = Benutzerdefinierter Befehl
settings-player-missing = { $command } wurde auf diesem System nicht gefunden
settings-player-builtin-hint = Spielt in Movo mit Fortsetzen, Untertiteln, Qualitätswechsel, Miniplayer und Abdocken ab
settings-player-ask-hint = Die gewählte Anwendung erhält keine Header, weshalb die Wiedergabe abgelehnt werden kann
settings-player-default-hint = Der System-Handler erhält keine Header, weshalb die Wiedergabe abgelehnt werden kann
settings-player-mpv-hint = Der Fortschritt wird im integrierten Player und in mpv verfolgt
settings-listings = Listen
settings-listings-desc = Titel aus ausgeblendeten Ländern werden auf Start, im Katalog und in der Suche ausgeblendet.
settings-hidden-countries = Ausgeblendete Länder
settings-hidden-none = Keine
settings-hidden-count =
    { $count ->
        [one] { $count } Land ausgeblendet
       *[other] { $count } Länder ausgeblendet
    }
settings-country-search = Länder suchen…
settings-country-clear = Alle zurücksetzen
settings-cache = Cache
settings-clear-cache = Bild-Cache leeren
settings-clear-cache-hint = Entfernt gespeicherte Cover und Poster vom Datenträger
settings-cleared = Geleert

# Playback launcher and mpv
play-sign-in = Zum Abspielen dieses Titels anmelden
play-voice-missing = Synchronisation { $id } wurde nicht gefunden
play-no-streams = Für die ausgewählte Synchronisation sind keine Streams verfügbar.
play-no-url = Der Anbieter hat keinen abspielbaren Stream für diese Qualität zurückgegeben.
play-history-stopped = Das Laden des lokalen Verlaufs wurde unerwartet abgebrochen
play-mpv-stopped = Das Starten von mpv wurde unerwartet abgebrochen
play-vlc-stopped = Das Starten von VLC wurde unerwartet abgebrochen
play-custom-stopped = Das Starten des Players wurde unerwartet abgebrochen
play-start-failed = { $command } konnte nicht gestartet werden: { $error }
play-no-runtime-dir = mpv wurde geöffnet, aber das XDG-Laufzeitverzeichnis ist nicht verfügbar; der Fortschritt wird nicht verfolgt.
play-vlc-untracked = VLC meldet keinen Fortschritt; die Fortsetzungsposition wird nicht aktualisiert.
play-custom-untracked = Dieser Player meldet keinen Fortschritt; die Fortsetzungsposition wird nicht aktualisiert.
play-system-untracked = Mit dem System-Player geöffnet; wählen Sie mpv in den Einstellungen für die Fortschrittsverfolgung.
play-choose-app = Stream öffnen mit
play-no-app-title = Keine Anwendung gefunden
play-no-app-body = Keine Anwendung auf diesem System kann diese Art von Stream öffnen.
play-open-failed = Keine Anwendung konnte den Stream öffnen
play-choose-quality = Qualität wählen
play-mpv-no-ipc = mpv wurde geöffnet, aber die Verlaufsverbindung wurde nicht hergestellt.
play-mpv-no-track = mpv wurde geöffnet, aber die Fortschrittsverfolgung wurde nicht gestartet.
play-mpv-failed = mpv konnte den Stream nicht abspielen: { $error }
play-unknown-error = Unbekannter Fehler
play-save-stopped = Das Speichern des Fortschritts wurde unerwartet abgebrochen

# Built-in player
player-loading = Stream wird geöffnet…
player-failed-title = Wiedergabe konnte nicht gestartet werden
player-failed-short = Wiedergabe fehlgeschlagen
player-open-external = Extern öffnen
player-previous-episode = Vorherige Folge
player-next-episode = Nächste Folge
player-minimize = Player minimieren
player-expand = Player erweitern
player-detach = Player abdocken
player-attach = An Hauptfenster andocken
player-fullscreen = Vollbild
player-exit-fullscreen = Vollbild verlassen
player-play = Abspielen
player-pause = Pause
player-subtitles-track = Untertitel
