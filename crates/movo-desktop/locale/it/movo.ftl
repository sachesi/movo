# Application and chrome
app-summary = Sfoglia i cataloghi, cerca titoli, sincronizza preferiti e cronologia e riproduci flussi.
open-movo = Apri Movo
quit = Esci
preferences = Preferenze
keyboard-shortcuts = Scorciatoie da tastiera
refresh = Aggiorna
back = Indietro
cancel = Annulla
apply = Applica
close = Chiudi
done = Fine

# Sidebar sections and destinations
section-browse = Esplora
section-library = Libreria
nav-home = Home
nav-catalog = Catalogo
nav-search = Cerca
nav-collections = Raccolte
nav-notifications = Notifiche
nav-favorites = Preferiti
nav-history = Cronologia

# Shortcuts dialog sections and labels
shortcuts-navigation = Navigazione
shortcuts-home = Home
shortcuts-catalog = Catalogo
shortcuts-collections = Raccolte
shortcuts-search = Cerca
shortcuts-favorites = Preferiti
shortcuts-history = Cronologia
shortcuts-notifications = Notifiche
shortcuts-refresh = Aggiorna la vista corrente
shortcuts-preferences = Apri preferenze
shortcuts-player = Lettore
shortcuts-player-play-pause = Riproduci o metti in pausa
shortcuts-player-fullscreen = Attiva o disattiva schermo intero
shortcuts-player-mute = Attiva o disattiva audio
shortcuts-player-seek-back = Vai indietro
shortcuts-player-seek-forward = Vai avanti
shortcuts-player-volume-up = Alza il volume
shortcuts-player-volume-down = Abbassa il volume
shortcuts-player-close = Chiudi lettore o esci da schermo intero

# Errors and status
err-timeout = Il fornitore ha impiegato troppo tempo a rispondere. Riprova tra un momento.
err-network = Impossibile raggiungere il fornitore. Controlla la connessione.
err-provider = Il fornitore non risponde correttamente. Riprova più tardi.
err-session = La sessione è scaduta. Accedi di nuovo per continuare.
err-malformed = Il fornitore ha inviato una pagina che questa versione di Movo non riesce a leggere.
err-account-changed = L'account è cambiato prima dell'avvio della richiesta
err-request-stopped = La richiesta si è interrotta in modo imprevisto
err-restore-stopped = Il ripristino della sessione si è interrotto in modo imprevisto
try-again = Riprova
loading = Caricamento
loading-more = Caricamento di altri elementi…

# Home
home-loading = Caricamento della Home
home-empty = La Home è vuota
home-failed = Impossibile caricare la Home
home-continue-watching = Continua a guardare
home-hot = Di tendenza
home-new = Nuove uscite
home-watching = In visione ora
home-popular = Popolari
home-coming-soon = In arrivo
view-all = Mostra tutto

# Catalog
catalog-category = Categoria
catalog-sort = Ordina
catalog-country = Paese
catalog-all-countries = Tutti i paesi
catalog-all = Tutto
catalog-movies = Film
catalog-series = Serie
catalog-cartoons = Cartoni animati
catalog-anime = Anime
catalog-sort-popular = Popolari
catalog-sort-watching = In visione ora
catalog-sort-new = Nuove uscite
catalog-sort-last = Aggiunti di recente
catalog-loading = Caricamento del catalogo
catalog-empty = Il catalogo è vuoto
catalog-failed = Impossibile caricare il catalogo

# Collections
collections-loading = Caricamento delle raccolte
collections-empty = Nessuna raccolta
collections-failed = Impossibile caricare le raccolte
titles-count =
    { $count ->
        [one] { $count } titolo
       *[other] { $count } titoli
    }

# Search
search-placeholder = Cerca film, serie, cartoni animati…
search-filters = Filtri
search-advanced = Ricerca avanzata
search-recent = Ricerche recenti
search-clear = Cancella
search-loading = Ricerca in corso
search-empty = Nessun risultato
search-empty-hint = Prova un titolo diverso o apri Filtri per sfogliare per genere, anno o paese.
search-failed = La ricerca non è terminata
search-prompt = Cerca qualcosa
search-prompt-hint = Digita un titolo o apri Filtri per sfogliare per genere, anno o paese.
search-clear-stopped = La cancellazione della cronologia di ricerca si è interrotta in modo imprevisto
search-load-stopped = Il caricamento della cronologia di ricerca si è interrotto in modo imprevisto
search-genre = Genere
search-year = Anno
search-any = Qualsiasi
search-browse = Sfoglia

# Listings (path view)
list-empty = Nessun risultato
list-failed = Impossibile caricare questo elenco

# Media types
type-film = Film
type-series = Serie TV
type-cartoon = Cartone animato
type-anime = Anime
type-video = Video

# Details
details-failed = Impossibile caricare questo titolo
details-watch = Guarda
details-continue = Continua
details-trailer = Trailer
details-favorite = Preferito
details-favorites-group = Gruppo di preferiti
details-rate = Valuta
details-rated = Valutato
details-comments = Commenti
details-playback = Riproduzione
details-voice-over = Doppiaggio
details-season = Stagione
details-season-number = Stagione { $number }
details-episodes = Episodi
details-episodes-count =
    { $count ->
        [one] { $count } episodio
       *[other] { $count } episodi
    }
details-episodes-watched = { $watched } visti
details-parts-count =
    { $count ->
        [one] { $count } titolo
       *[other] { $count } titoli
    }
details-schedule = Calendario episodi
details-genres = Generi
details-countries = Paesi
details-collections = Raccolte
details-included-in = Incluso in
details-franchise = Saga
details-related = Correlati
details-director = Regia
details-cast = Cast
details-genres-line = Generi: { $list }
details-country-line = Paese: { $list }
details-premium-item = Premium · { $name }
details-watched = Visto
details-toggle-watched = Attiva o disattiva stato visto
details-sign-in-favorites = Accedi per gestire i preferiti
details-sign-in-rate = Accedi per valutare questo titolo
details-rated-toast = Valutato { $rating } su 10
details-no-trailer-app = Nessuna applicazione può aprire il trailer
details-no-trailer = Nessun trailer disponibile per questo titolo

# Actor profile
actor-profile = Profilo
actor-load-stopped = Il caricamento del profilo si è interrotto in modo imprevisto
actor-roles = Ruoli
actor-filmography = Filmografia

# Comments
comments-title = Commenti
comments-previous = Precedente
comments-next = Successivo
comments-empty = Nessun commento ancora
comments-page = Pagina { $page } di { $total }
comments-show-spoiler = Mostra spoiler
comments-like = Mi piace
comments-account-changed-load = L'account è cambiato durante il caricamento dei commenti
comments-account-changed-like = L'account è cambiato durante la valutazione del commento

# Rating dialog
rating-title = Valuta questo titolo
rating-body = Il fornitore accetta numeri interi da 1 a 10.
rating-label = Valutazione
rating-account-changed = L'account è cambiato prima dell'invio della valutazione

# Favorites
favorites-collection = Raccolta
favorites-loading = Caricamento dei preferiti
favorites-empty = Nessun preferito ancora
favorites-failed = Impossibile caricare i preferiti
favorites-sign-in = Accedi per vedere i tuoi preferiti
favorites-empty-folders = Nessuna raccolta di preferiti trovata

# History
history-loading = Caricamento della cronologia
history-empty = La cronologia è vuota
history-failed = Impossibile caricare la cronologia
history-sign-in = Accedi per vedere la tua cronologia
history-remove-title = Rimuovere dalla cronologia?
history-remove-body = Questo rimuove il titolo dalla cronologia del tuo account e da questo dispositivo.
history-remove = Rimuovi
history-remove-tooltip = Rimuovi dalla cronologia

# Notifications
notifications-loading = Caricamento delle notifiche
notifications-empty = Nessuna notifica
notifications-failed = Impossibile caricare le notifiche
notifications-sign-in = Accedi per vedere le notifiche
notifications-unread = Non ancora aperto

# Account and Sign In
account-title = Account
account-hdrezka = Account HDRezka
account-hdrezka-desc = Sincronizza preferiti, cronologia di visione, notifiche e qualità Premium.
account-profile = Profilo
account-not-signed-in = Non connesso
account-not-signed-in-hint = Accedi per sincronizzare preferiti, cronologia e notifiche.
account-sign-in-row-hint = Accedi con il tuo account HDRezka
account-sign-in = Accedi
account-sign-out = Esci
account-sign-in-title = Accedi a HDRezka
account-sign-in-desc = Accedi con il tuo account HDRezka per sincronizzare preferiti e cronologia.
account-username = Nome utente o e-mail
account-password = Password
account-enter-credentials = Inserisci nome utente e password
account-sign-in-stopped = L'accesso si è interrotto in modo imprevisto
account-signed-in-as = Connesso come { $user }
account-session-only-title = Connesso solo per questa sessione
account-session-only-body = Il portachiavi di sistema non è disponibile, quindi questa sessione non può essere salvata. Dovrai accedere di nuovo al prossimo avvio di Movo.
account-sign-out-title = Disconnettersi?
account-sign-out-body = I dati locali della sessione verranno rimossi da questo dispositivo.
account-sign-out-stopped = La disconnessione si è interrotta in modo imprevisto
account-sign-out-secret-kept = Disconnesso, ma la sessione salvata non è stata rimossa
account-premium-days =
    { $days ->
        [one] Premium: { $days } giorno
       *[other] Premium: { $days } giorni
    }
account-vip = VIP / Premium
account-standard = Standard

# Settings
settings-title = Preferenze
settings-tab-general = Generale
settings-tab-playback = Riproduzione
settings-tab-listings = Elenchi
settings-appearance = Aspetto
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-light = Chiaro
settings-theme-dark = Scuro
settings-initial-screen = Schermata iniziale
settings-playback-desc = I titoli vengono riprodotti nel lettore integrato per impostazione predefinita o in un lettore esterno a scelta.
settings-default-quality = Qualità predefinita
settings-ask-quality = Chiedi la qualità prima della riproduzione
settings-ask-quality-hint = Mostra il selettore della qualità ogni volta che inizia la riproduzione
settings-auto-next = Episodio successivo automatico
settings-auto-next-hint = Continua con l'episodio successivo al termine di quello corrente
settings-sort-voices = Ordina doppiaggi per valutazione
settings-sort-voices-hint = Mostra per primi i doppiaggi più apprezzati del fornitore
settings-player = Lettore
settings-player-command = Comando del lettore
settings-player-builtin = Integrato
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Chiedi ogni volta
settings-player-default = Predefinito di sistema
settings-player-custom = Comando personalizzato
settings-player-missing = { $command } non è stato trovato su questo sistema
settings-player-builtin-hint = Riproduce in Movo con ripresa, sottotitoli, cambio qualità, mini-lettore e finestra separata
settings-player-ask-hint = L'applicazione scelta non riceve intestazioni, quindi la riproduzione potrebbe essere rifiutata
settings-player-default-hint = Il gestore di sistema non riceve intestazioni, quindi la riproduzione potrebbe essere rifiutata
settings-player-mpv-hint = L'avanzamento viene tracciato nel lettore integrato e in mpv
settings-listings = Elenchi
settings-listings-desc = I titoli dei paesi nascosti vengono esclusi da Home, Catalogo e Cerca.
settings-hidden-countries = Paesi nascosti
settings-hidden-none = Nessuno
settings-hidden-count =
    { $count ->
        [one] { $count } paese nascosto
       *[other] { $count } paesi nascosti
    }
settings-country-search = Cerca paesi…
settings-country-clear = Cancella tutto
settings-cache = Cache
settings-clear-cache = Svuota cache immagini
settings-clear-cache-hint = Rimuove copertine e locandine salvate dal disco
settings-cleared = Svuotata

# Playback launcher and mpv
play-sign-in = Accedi per riprodurre questo titolo
play-voice-missing = Il doppiaggio { $id } non è stato trovato
play-no-streams = Nessun flusso disponibile per il doppiaggio selezionato.
play-no-url = Il fornitore non ha restituito alcun flusso riproducibile per questa qualità.
play-history-stopped = Il caricamento della cronologia locale si è interrotto in modo imprevisto
play-mpv-stopped = L'avvio di mpv si è interrotto in modo imprevisto
play-vlc-stopped = L'avvio di VLC si è interrotto in modo imprevisto
play-custom-stopped = L'avvio del lettore si è interrotto in modo imprevisto
play-start-failed = Impossibile avviare { $command }: { $error }
play-no-runtime-dir = mpv è stato aperto, ma la directory di esecuzione XDG non è disponibile; l'avanzamento non viene tracciato.
play-vlc-untracked = VLC non segnala l'avanzamento; la posizione di ripresa non viene aggiornata.
play-custom-untracked = Questo lettore non segnala l'avanzamento; la posizione di ripresa non viene aggiornata.
play-system-untracked = Aperto con il lettore di sistema; imposta mpv nelle Preferenze per tracciare l'avanzamento.
play-choose-app = Apri flusso con
play-no-app-title = Nessuna applicazione trovata
play-no-app-body = Nessuna applicazione su questo sistema può aprire questo tipo di flusso.
play-open-failed = Nessuna applicazione può aprire il flusso
play-choose-quality = Scegli qualità
play-mpv-no-ipc = mpv è stato aperto, ma la connessione per la cronologia non è stata stabilita.
play-mpv-no-track = mpv è stato aperto, ma il tracciamento dell'avanzamento non è iniziato.
play-mpv-failed = mpv non è riuscito a riprodurre il flusso: { $error }
play-unknown-error = errore sconosciuto
play-save-stopped = Il salvataggio dell'avanzamento si è interrotto in modo imprevisto

# Built-in player
player-loading = Apertura del flusso…
player-failed-title = Impossibile avviare la riproduzione
player-failed-short = Riproduzione non riuscita
player-open-external = Apri esternamente
player-previous-episode = Episodio precedente
player-next-episode = Episodio successivo
player-minimize = Riduci lettore
player-expand = Espandi lettore
player-detach = Separa lettore
player-attach = Aggancia alla finestra principale
player-fullscreen = Schermo intero
player-exit-fullscreen = Esci da schermo intero
player-play = Riproduci
player-pause = Pausa
player-subtitles-track = Sottotitoli
