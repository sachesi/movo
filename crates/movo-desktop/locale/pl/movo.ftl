# Application and chrome
app-summary = Przeglądaj katalogi, wyszukuj tytuły, synchronizuj ulubione i historię oraz odtwarzaj strumienie.
open-movo = Otwórz Movo
quit = Zakończ
preferences = Preferencje
keyboard-shortcuts = Skróty klawiszowe
refresh = Odśwież
back = Wstecz
cancel = Anuluj
apply = Zastosuj
close = Zamknij
done = Gotowe

# Sidebar sections and destinations
section-browse = Przeglądaj
section-library = Biblioteka
nav-home = Start
nav-catalog = Katalog
nav-search = Szukaj
nav-collections = Kolekcje
nav-notifications = Powiadomienia
nav-favorites = Ulubione
nav-history = Historia

# Shortcuts dialog sections and labels
shortcuts-navigation = Nawigacja
shortcuts-home = Start
shortcuts-catalog = Katalog
shortcuts-collections = Kolekcje
shortcuts-search = Szukaj
shortcuts-favorites = Ulubione
shortcuts-history = Historia
shortcuts-notifications = Powiadomienia
shortcuts-refresh = Odśwież bieżący widok
shortcuts-preferences = Otwórz preferencje
shortcuts-player = Odtwarzacz
shortcuts-player-play-pause = Odtwórz lub wstrzymaj
shortcuts-player-fullscreen = Przełącz pełny ekran
shortcuts-player-mute = Wycisz lub wyłącz wyciszenie
shortcuts-player-seek-back = Przewiń wstecz
shortcuts-player-seek-forward = Przewiń do przodu
shortcuts-player-volume-up = Głośniej
shortcuts-player-volume-down = Ciszej
shortcuts-player-close = Zamknij odtwarzacz lub opuść pełny ekran

# Errors and status
err-timeout = Dostawca zbyt długo nie odpowiadał. Spróbuj ponownie za chwilę.
err-network = Nie udało się połączyć z dostawcą. Sprawdź połączenie.
err-provider = Dostawca nie odpowiada prawidłowo. Spróbuj ponownie później.
err-session = Twoja sesja wygasła. Zaloguj się ponownie, aby kontynuować.
err-malformed = Dostawca wysłał stronę, której ta wersja Movo nie potrafi odczytać.
err-account-changed = Konto zmieniło się przed rozpoczęciem żądania
err-request-stopped = Żądanie zostało nieoczekiwanie przerwane
err-restore-stopped = Przywracanie sesji zostało nieoczekiwanie przerwane
try-again = Spróbuj ponownie
loading = Wczytywanie
loading-more = Wczytywanie kolejnych…

# Home
home-loading = Wczytywanie strony głównej
home-empty = Strona główna jest pusta
home-failed = Nie udało się wczytać strony głównej
home-continue-watching = Oglądaj dalej
home-hot = Na czasie
home-new = Nowości
home-watching = Teraz oglądane
home-popular = Popularne
home-coming-soon = Wkrótce
view-all = Pokaż wszystko

# Catalog
catalog-category = Kategoria
catalog-sort = Sortowanie
catalog-country = Kraj
catalog-all-countries = Wszystkie kraje
catalog-all = Wszystko
catalog-movies = Filmy
catalog-series = Seriale
catalog-cartoons = Kreskówki
catalog-anime = Anime
catalog-sort-popular = Popularne
catalog-sort-watching = Teraz oglądane
catalog-sort-new = Nowości
catalog-sort-last = Ostatnio dodane
catalog-loading = Wczytywanie katalogu
catalog-empty = Katalog jest pusty
catalog-failed = Nie udało się wczytać katalogu

# Collections
collections-loading = Wczytywanie kolekcji
collections-empty = Brak kolekcji
collections-failed = Nie udało się wczytać kolekcji
titles-count =
    { $count ->
        [one] { $count } tytuł
        [few] { $count } tytuły
        [many] { $count } tytułów
       *[other] { $count } tytułu
    }

# Search
search-placeholder = Szukaj filmów, seriali, kreskówek…
search-filters = Filtry
search-advanced = Wyszukiwanie zaawansowane
search-recent = Ostatnie wyszukiwania
search-clear = Wyczyść
search-loading = Wyszukiwanie
search-empty = Nic nie znaleziono
search-empty-hint = Spróbuj innego tytułu lub otwórz Filtry, aby przeglądać według gatunku, roku lub kraju.
search-failed = Wyszukiwanie nie zostało ukończone
search-prompt = Wyszukaj coś
search-prompt-hint = Wpisz tytuł lub otwórz Filtry, aby przeglądać według gatunku, roku lub kraju.
search-clear-stopped = Czyszczenie historii wyszukiwania zostało nieoczekiwanie przerwane
search-load-stopped = Wczytywanie historii wyszukiwania zostało nieoczekiwanie przerwane
search-genre = Gatunek
search-year = Rok
search-any = Dowolny
search-browse = Przeglądaj

# Listings (path view)
list-empty = Nic nie znaleziono
list-failed = Nie udało się wczytać tej listy

# Media types
type-film = Film
type-series = Serial
type-cartoon = Kreskówka
type-anime = Anime
type-video = Wideo

# Details
details-failed = Nie udało się wczytać tego tytułu
details-watch = Oglądaj
details-continue = Kontynuuj
details-trailer = Zwiastun
details-favorite = Ulubione
details-favorites-group = Grupa ulubionych
details-rate = Oceń
details-rated = Oceniono
details-comments = Komentarze
details-playback = Odtwarzanie
details-voice-over = Lektor / dubbing
details-season = Sezon
details-season-number = Sezon { $number }
details-episodes = Odcinki
details-episodes-count =
    { $count ->
        [one] { $count } odcinek
        [few] { $count } odcinki
        [many] { $count } odcinków
       *[other] { $count } odcinka
    }
details-episodes-watched = obejrzano: { $watched }
details-parts-count =
    { $count ->
        [one] { $count } tytuł
        [few] { $count } tytuły
        [many] { $count } tytułów
       *[other] { $count } tytułu
    }
details-schedule = Harmonogram odcinków
details-genres = Gatunki
details-countries = Kraje
details-collections = Kolekcje
details-included-in = Zawarte w
details-franchise = Seria
details-related = Powiązane
details-director = Reżyseria
details-cast = Obsada
details-genres-line = Gatunki: { $list }
details-country-line = Kraj: { $list }
details-premium-item = Premium · { $name }
details-watched = Obejrzano
details-toggle-watched = Przełącz stan obejrzenia
details-sign-in-favorites = Zaloguj się, aby zarządzać ulubionymi
details-sign-in-rate = Zaloguj się, aby ocenić ten tytuł
details-rated-toast = Oceniono na { $rating } z 10
details-no-trailer-app = Żadna aplikacja nie mogła otworzyć zwiastuna
details-no-trailer = Dla tego tytułu brak zwiastuna

# Actor profile
actor-profile = Profil
actor-load-stopped = Wczytywanie profilu zostało nieoczekiwanie przerwane
actor-roles = Role
actor-filmography = Filmografia

# Comments
comments-title = Komentarze
comments-previous = Poprzednia
comments-next = Następna
comments-empty = Brak komentarzy
comments-page = Strona { $page } z { $total }
comments-show-spoiler = Pokaż spoiler
comments-like = Lubię to
comments-account-changed-load = Konto zmieniło się podczas wczytywania komentarzy
comments-account-changed-like = Konto zmieniło się podczas polubienia komentarza

# Rating dialog
rating-title = Oceń ten tytuł
rating-body = Dostawca przyjmuje liczby całkowite od 1 do 10.
rating-label = Ocena
rating-account-changed = Konto zmieniło się przed wysłaniem oceny

# Favorites
favorites-collection = Kolekcja
favorites-loading = Wczytywanie ulubionych
favorites-empty = Brak ulubionych
favorites-failed = Nie udało się wczytać ulubionych
favorites-sign-in = Zaloguj się, aby zobaczyć ulubione
favorites-empty-folders = Nie znaleziono kolekcji ulubionych

# History
history-loading = Wczytywanie historii
history-empty = Historia jest pusta
history-failed = Nie udało się wczytać historii
history-sign-in = Zaloguj się, aby zobaczyć historię
history-remove-title = Usunąć z historii?
history-remove-body = Usuwa tytuł z historii Twojego konta i z tego urządzenia.
history-remove = Usuń
history-remove-tooltip = Usuń z historii

# Notifications
notifications-loading = Wczytywanie powiadomień
notifications-empty = Brak powiadomień
notifications-failed = Nie udało się wczytać powiadomień
notifications-sign-in = Zaloguj się, aby zobaczyć powiadomienia
notifications-unread = Jeszcze nie otwarto

# Account and Sign In
account-title = Konto
account-hdrezka = Konto HDRezka
account-hdrezka-desc = Synchronizuj ulubione, historię oglądania, powiadomienia i jakość Premium.
account-profile = Profil
account-not-signed-in = Niezalogowano
account-not-signed-in-hint = Zaloguj się, aby synchronizować ulubione, historię i powiadomienia.
account-sign-in-row-hint = Zaloguj się na swoje konto HDRezka
account-sign-in = Zaloguj się
account-sign-out = Wyloguj się
account-sign-in-title = Zaloguj się do HDRezka
account-sign-in-desc = Zaloguj się na swoje konto HDRezka, aby synchronizować ulubione i historię.
account-username = Nazwa użytkownika lub e-mail
account-password = Hasło
account-enter-credentials = Wpisz nazwę użytkownika i hasło
account-sign-in-stopped = Logowanie zostało nieoczekiwanie przerwane
account-signed-in-as = Zalogowano jako { $user }
account-session-only-title = Zalogowano tylko na tę sesję
account-session-only-body = Systemowy pęk kluczy jest niedostępny, więc tej sesji nie można zapisać. Przy następnym uruchomieniu Movo trzeba będzie zalogować się ponownie.
account-sign-out-title = Wylogować się?
account-sign-out-body = Lokalne dane sesji zostaną usunięte z tego urządzenia.
account-sign-out-stopped = Wylogowanie zostało nieoczekiwanie przerwane
account-sign-out-secret-kept = Wylogowano, ale zapisana sesja nie została usunięta
account-premium-days =
    { $days ->
        [one] Premium: { $days } dzień
        [few] Premium: { $days } dni
        [many] Premium: { $days } dni
       *[other] Premium: { $days } dnia
    }
account-vip = VIP / Premium
account-standard = Standardowe

# Settings
settings-title = Preferencje
settings-tab-general = Ogólne
settings-tab-playback = Odtwarzanie
settings-tab-listings = Listy
settings-appearance = Wygląd
settings-theme = Motyw
settings-theme-system = Systemowy
settings-theme-light = Jasny
settings-theme-dark = Ciemny
settings-initial-screen = Ekran początkowy
settings-playback-desc = Tytuły są domyślnie odtwarzane we wbudowanym odtwarzaczu lub w wybranym zewnętrznym odtwarzaczu.
settings-default-quality = Domyślna jakość
settings-ask-quality = Pytaj o jakość przed odtwarzaniem
settings-ask-quality-hint = Pokazuj wybór jakości przed każdym rozpoczęciem odtwarzania
settings-auto-next = Automatyczny następny odcinek
settings-auto-next-hint = Przechodź do następnego odcinka po zakończeniu bieżącego
settings-sort-voices = Sortuj ścieżki lektorskie według oceny
settings-sort-voices-hint = Pokazuj najwyżej oceniane ścieżki dostawcy na początku
settings-player = Odtwarzacz
settings-player-command = Polecenie odtwarzacza
settings-player-builtin = Wbudowany
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Pytaj za każdym razem
settings-player-default = Domyślny systemowy
settings-player-custom = Własne polecenie
settings-player-missing = Nie znaleziono { $command } w tym systemie
settings-player-builtin-hint = Odtwarza w Movo ze wznawianiem, napisami, zmianą jakości, miniodtwarzaczem i odłączaniem okna
settings-player-ask-hint = Wybrana aplikacja nie otrzymuje nagłówków, więc odtwarzanie może zostać odrzucone
settings-player-default-hint = Systemowy program obsługujący nie otrzymuje nagłówków, więc odtwarzanie może zostać odrzucone
settings-player-mpv-hint = Postęp jest śledzony we wbudowanym odtwarzaczu i w mpv
settings-listings = Listy
settings-listings-desc = Tytuły z ukrytych krajów są pomijane na stronie głównej, w katalogu i wyszukiwaniu.
settings-hidden-countries = Ukryte kraje
settings-hidden-none = Brak
settings-hidden-count =
    { $count ->
        [one] Ukryto { $count } kraj
        [few] Ukryto { $count } kraje
        [many] Ukryto { $count } krajów
       *[other] Ukryto { $count } kraju
    }
settings-country-search = Szukaj krajów…
settings-country-clear = Wyczyść wszystko
settings-cache = Pamięć podręczna
settings-clear-cache = Wyczyść pamięć podręczną obrazów
settings-clear-cache-hint = Usuwa zapisane okładki i plakaty z dysku
settings-cleared = Wyczyszczono

# Playback launcher and mpv
play-sign-in = Zaloguj się, aby odtworzyć ten tytuł
play-voice-missing = Nie znaleziono ścieżki { $id }
play-no-streams = Brak dostępnych strumieni dla wybranej ścieżki.
play-no-url = Dostawca nie zwrócił żadnego odtwarzalnego strumienia dla tej jakości.
play-history-stopped = Wczytywanie lokalnej historii zostało nieoczekiwanie przerwane
play-mpv-stopped = Uruchamianie mpv zostało nieoczekiwanie przerwane
play-vlc-stopped = Uruchamianie VLC zostało nieoczekiwanie przerwane
play-custom-stopped = Uruchamianie odtwarzacza zostało nieoczekiwanie przerwane
play-start-failed = Nie udało się uruchomić { $command }: { $error }
play-no-runtime-dir = Otwarto mpv, ale katalog wykonawczy XDG jest niedostępny; postęp nie jest śledzony.
play-vlc-untracked = VLC nie raportuje postępu; pozycja wznowienia nie jest aktualizowana.
play-custom-untracked = Ten odtwarzacz nie raportuje postępu; pozycja wznowienia nie jest aktualizowana.
play-system-untracked = Otwarto w systemowym odtwarzaczu; ustaw mpv w Preferencjach, aby śledzić postęp.
play-choose-app = Otwórz strumień za pomocą
play-no-app-title = Nie znaleziono aplikacji
play-no-app-body = Żadna aplikacja w tym systemie nie potrafi otworzyć tego typu strumienia.
play-open-failed = Żadna aplikacja nie mogła otworzyć strumienia
play-choose-quality = Wybierz jakość
play-mpv-no-ipc = Otwarto mpv, ale nie nawiązano połączenia historii.
play-mpv-no-track = Otwarto mpv, ale śledzenie postępu nie zostało uruchomione.
play-mpv-failed = mpv nie mógł odtworzyć strumienia: { $error }
play-unknown-error = nieznany błąd
play-save-stopped = Zapisywanie postępu zostało nieoczekiwanie przerwane

# Built-in player
player-loading = Otwieranie strumienia…
player-failed-title = Nie udało się uruchomić odtwarzania
player-failed-short = Odtwarzanie nie powiodło się
player-open-external = Otwórz zewnętrznie
player-previous-episode = Poprzedni odcinek
player-next-episode = Następny odcinek
player-minimize = Zminimalizuj odtwarzacz
player-expand = Rozwiń odtwarzacz
player-detach = Odłącz odtwarzacz
player-attach = Przypnij do głównego okna
player-fullscreen = Pełny ekran
player-exit-fullscreen = Opuść pełny ekran
player-play = Odtwórz
player-pause = Wstrzymaj
player-subtitles-track = Napisy
