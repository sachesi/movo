# Application and chrome
app-summary = Parcourir les catalogues, rechercher des titres, synchroniser les favoris et l'historique, et lire des flux.
open-movo = Ouvrir Movo
quit = Quitter
preferences = Préférences
keyboard-shortcuts = Raccourcis clavier
refresh = Actualiser
back = Retour
cancel = Annuler
apply = Appliquer
close = Fermer
done = Terminé

# Sidebar sections and destinations
section-browse = Explorer
section-library = Bibliothèque
nav-home = Accueil
nav-catalog = Catalogue
nav-search = Recherche
nav-collections = Collections
nav-notifications = Notifications
nav-favorites = Favoris
nav-history = Historique

# Shortcuts dialog sections and labels
shortcuts-navigation = Navigation
shortcuts-home = Accueil
shortcuts-catalog = Catalogue
shortcuts-collections = Collections
shortcuts-search = Recherche
shortcuts-favorites = Favoris
shortcuts-history = Historique
shortcuts-notifications = Notifications
shortcuts-refresh = Actualiser la vue actuelle
shortcuts-preferences = Ouvrir les préférences
shortcuts-player = Lecteur
shortcuts-player-play-pause = Lecture ou pause
shortcuts-player-fullscreen = Activer ou quitter le plein écran
shortcuts-player-mute = Couper ou rétablir le son
shortcuts-player-seek-back = Reculer
shortcuts-player-seek-forward = Avancer
shortcuts-player-volume-up = Augmenter le volume
shortcuts-player-volume-down = Baisser le volume
shortcuts-player-close = Fermer le lecteur ou quitter le plein écran

# Errors and status
err-timeout = Le fournisseur a mis trop de temps à répondre. Réessayez dans un instant.
err-network = Impossible de joindre le fournisseur. Vérifiez votre connexion.
err-provider = Le fournisseur ne répond pas correctement. Réessayez plus tard.
err-session = Votre session a expiré. Connectez-vous à nouveau pour continuer.
err-malformed = Le fournisseur a renvoyé une page que cette version de Movo ne peut pas lire.
err-account-changed = Le compte a changé avant le début de la requête
err-request-stopped = La requête s'est arrêtée de manière inattendue
err-restore-stopped = La restauration de la session s'est arrêtée de manière inattendue
try-again = Réessayer
loading = Chargement
loading-more = Chargement de plus d'éléments…

# Home
home-loading = Chargement de l'accueil
home-empty = L'accueil est vide
home-failed = L'accueil n'a pas pu être chargé
home-continue-watching = Reprendre la lecture
home-hot = Tendances
home-new = Nouveautés
home-watching = En cours de visionnage
home-popular = Populaires
home-coming-soon = Prochainement
view-all = Tout afficher

# Catalog
catalog-category = Catégorie
catalog-sort = Tri
catalog-country = Pays
catalog-all-countries = Tous les pays
catalog-all = Tout
catalog-movies = Films
catalog-series = Séries
catalog-cartoons = Dessins animés
catalog-anime = Anime
catalog-sort-popular = Populaires
catalog-sort-watching = En cours de visionnage
catalog-sort-new = Nouveautés
catalog-sort-last = Ajouts récents
catalog-loading = Chargement du catalogue
catalog-empty = Le catalogue est vide
catalog-failed = Le catalogue n'a pas pu être chargé

# Collections
collections-loading = Chargement des collections
collections-empty = Aucune collection
collections-failed = Les collections n'ont pas pu être chargées
titles-count =
    { $count ->
        [one] { $count } titre
       *[other] { $count } titres
    }

# Search
search-placeholder = Rechercher films, séries, dessins animés…
search-filters = Filtres
search-advanced = Recherche avancée
search-recent = Recherches récentes
search-clear = Effacer
search-loading = Recherche en cours
search-empty = Aucun résultat
search-empty-hint = Essayez un autre titre ou ouvrez Filtres pour parcourir par genre, année ou pays.
search-failed = La recherche n'a pas abouti
search-prompt = Rechercher un titre
search-prompt-hint = Saisissez un titre ou ouvrez Filtres pour parcourir par genre, année ou pays.
search-clear-stopped = L'effacement de l'historique de recherche s'est arrêté de manière inattendue
search-load-stopped = Le chargement de l'historique de recherche s'est arrêté de manière inattendue
search-genre = Genre
search-year = Année
search-any = Tous
search-browse = Parcourir

# Listings (path view)
list-empty = Aucun résultat
list-failed = Cette liste n'a pas pu être chargée

# Media types
type-film = Film
type-series = Série TV
type-cartoon = Dessin animé
type-anime = Anime
type-video = Vidéo

# Details
details-failed = Ce titre n'a pas pu être chargé
details-watch = Regarder
details-continue = Continuer
details-trailer = Bande-annonce
details-favorite = Favori
details-favorites-group = Groupe de favoris
details-rate = Noter
details-rated = Noté
details-comments = Commentaires
details-playback = Lecture
details-voice-over = Doublage
details-season = Saison
details-season-number = Saison { $number }
details-episodes = Épisodes
details-episodes-count =
    { $count ->
        [one] { $count } épisode
       *[other] { $count } épisodes
    }
details-episodes-watched = { $watched } vus
details-parts-count =
    { $count ->
        [one] { $count } titre
       *[other] { $count } titres
    }
details-schedule = Calendrier des épisodes
details-genres = Genres
details-countries = Pays
details-collections = Collections
details-included-in = Inclus dans
details-franchise = Franchise
details-related = Titres similaires
details-director = Réalisateur
details-cast = Distribution
details-genres-line = Genres : { $list }
details-country-line = Pays : { $list }
details-premium-item = Premium · { $name }
details-watched = Vu
details-toggle-watched = Basculer l'état vu
details-sign-in-favorites = Connectez-vous pour gérer vos favoris
details-sign-in-rate = Connectez-vous pour noter ce titre
details-rated-toast = Noté { $rating } sur 10
details-no-trailer-app = Aucune application n'a pu ouvrir la bande-annonce
details-no-trailer = Aucune bande-annonce n'est disponible pour ce titre

# Actor profile
actor-profile = Profil
actor-load-stopped = Le chargement du profil s'est arrêté de manière inattendue
actor-roles = Rôles
actor-filmography = Filmographie

# Comments
comments-title = Commentaires
comments-previous = Précédent
comments-next = Suivant
comments-empty = Aucun commentaire pour le moment
comments-page = Page { $page } sur { $total }
comments-show-spoiler = Afficher le spoiler
comments-like = J'aime
comments-account-changed-load = Le compte a changé pendant le chargement des commentaires
comments-account-changed-like = Le compte a changé pendant la mention J'aime

# Rating dialog
rating-title = Noter ce titre
rating-body = Le fournisseur accepte des nombres entiers de 1 à 10.
rating-label = Note
rating-account-changed = Le compte a changé avant l'envoi de la note

# Favorites
favorites-collection = Collection
favorites-loading = Chargement des favoris
favorites-empty = Aucun favori pour le moment
favorites-failed = Les favoris n'ont pas pu être chargés
favorites-sign-in = Connectez-vous pour voir vos favoris
favorites-empty-folders = Aucune collection de favoris trouvée

# History
history-loading = Chargement de l'historique
history-empty = L'historique est vide
history-failed = L'historique n'a pas pu être chargé
history-sign-in = Connectez-vous pour voir votre historique
history-remove-title = Retirer de l'historique ?
history-remove-body = Cela retire le titre de l'historique de votre compte et de cet appareil.
history-remove = Retirer
history-remove-tooltip = Retirer de l'historique

# Notifications
notifications-loading = Chargement des notifications
notifications-empty = Aucune notification
notifications-failed = Les notifications n'ont pas pu être chargées
notifications-sign-in = Connectez-vous pour voir les notifications
notifications-unread = Pas encore ouvert

# Account and Sign In
account-title = Compte
account-hdrezka = Compte HDRezka
account-hdrezka-desc = Synchronisez vos favoris, votre historique, vos notifications et la qualité Premium.
account-profile = Profil
account-not-signed-in = Non connecté
account-not-signed-in-hint = Connectez-vous pour synchroniser vos favoris, votre historique et vos notifications.
account-sign-in-row-hint = Se connecter avec votre compte HDRezka
account-sign-in = Se connecter
account-sign-out = Se déconnecter
account-sign-in-title = Se connecter à HDRezka
account-sign-in-desc = Connectez-vous avec votre compte HDRezka pour synchroniser vos favoris et votre historique.
account-username = Nom d'utilisateur ou e-mail
account-password = Mot de passe
account-enter-credentials = Saisissez votre nom d'utilisateur et votre mot de passe
account-sign-in-stopped = La connexion s'est arrêtée de manière inattendue
account-signed-in-as = Connecté en tant que { $user }
account-session-only-title = Connecté pour cette session uniquement
account-session-only-body = Le trousseau du système est indisponible, cette session ne peut donc pas être enregistrée. Vous devrez vous reconnecter au prochain démarrage de Movo.
account-sign-out-title = Se déconnecter ?
account-sign-out-body = Les données de session locales seront supprimées de cet appareil.
account-sign-out-stopped = La déconnexion s'est arrêtée de manière inattendue
account-sign-out-secret-kept = Déconnecté, mais la session enregistrée n'a pas été supprimée
account-premium-days =
    { $days ->
        [one] Premium : { $days } jour
       *[other] Premium : { $days } jours
    }
account-vip = VIP / Premium
account-standard = Standard

# Settings
settings-title = Préférences
settings-tab-general = Général
settings-tab-playback = Lecture
settings-tab-listings = Listes
settings-appearance = Apparence
settings-theme = Thème
settings-theme-system = Système
settings-theme-light = Clair
settings-theme-dark = Sombre
settings-initial-screen = Écran initial
settings-playback-desc = Les titres sont lus par défaut dans le lecteur intégré ou dans un lecteur externe de votre choix.
settings-default-quality = Qualité par défaut
settings-ask-quality = Demander la qualité avant la lecture
settings-ask-quality-hint = Afficher le sélecteur de qualité à chaque début de lecture
settings-auto-next = Épisode suivant automatique
settings-auto-next-hint = Passer à l'épisode suivant à la fin de l'épisode actuel
settings-sort-voices = Trier les doublages par note
settings-sort-voices-hint = Afficher d'abord les doublages les mieux notés du fournisseur
settings-player = Lecteur
settings-player-command = Commande du lecteur
settings-player-builtin = Intégré
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Demander à chaque fois
settings-player-default = Par défaut du système
settings-player-custom = Commande personnalisée
settings-player-missing = { $command } est introuvable sur ce système
settings-player-builtin-hint = Lit dans Movo avec reprise, sous-titres, changement de qualité, mini-lecteur et détachement
settings-player-ask-hint = L'application choisie ne reçoit aucun en-tête, la lecture peut donc être refusée
settings-player-default-hint = Le gestionnaire du système ne reçoit aucun en-tête, la lecture peut donc être refusée
settings-player-mpv-hint = La progression est suivie dans le lecteur intégré et dans mpv
settings-listings = Listes
settings-listings-desc = Les titres des pays masqués sont exclus de l'accueil, du catalogue et de la recherche.
settings-hidden-countries = Pays masqués
settings-hidden-none = Aucun
settings-hidden-count =
    { $count ->
        [one] { $count } pays masqué
       *[other] { $count } pays masqués
    }
settings-country-search = Rechercher des pays…
settings-country-clear = Tout effacer
settings-cache = Cache
settings-clear-cache = Vider le cache d'images
settings-clear-cache-hint = Supprime les jaquettes et affiches enregistrées sur le disque
settings-cleared = Vidé

# Playback launcher and mpv
play-sign-in = Connectez-vous pour lire ce titre
play-voice-missing = Le doublage { $id } est introuvable
play-no-streams = Aucun flux n'est disponible pour le doublage sélectionné.
play-no-url = Le fournisseur n'a renvoyé aucun flux lisible pour cette qualité.
play-history-stopped = Le chargement de l'historique local s'est arrêté de manière inattendue
play-mpv-stopped = Le démarrage de mpv s'est arrêté de manière inattendue
play-vlc-stopped = Le démarrage de VLC s'est arrêté de manière inattendue
play-custom-stopped = Le démarrage du lecteur s'est arrêté de manière inattendue
play-start-failed = Impossible de démarrer { $command } : { $error }
play-no-runtime-dir = mpv s'est ouvert, mais le répertoire d'exécution XDG est indisponible ; la progression n'est pas suivie.
play-vlc-untracked = VLC ne signale pas la progression ; la position de reprise n'est pas mise à jour.
play-custom-untracked = Ce lecteur ne signale pas la progression ; la position de reprise n'est pas mise à jour.
play-system-untracked = Ouvert avec le lecteur système ; choisissez mpv dans les préférences pour le suivi de progression.
play-choose-app = Ouvrir le flux avec
play-no-app-title = Aucune application trouvée
play-no-app-body = Aucune application sur ce système ne peut ouvrir ce type de flux.
play-open-failed = Aucune application n'a pu ouvrir le flux
play-choose-quality = Choisir la qualité
play-mpv-no-ipc = mpv s'est ouvert, mais la connexion d'historique n'a pas été établie.
play-mpv-no-track = mpv s'est ouvert, mais le suivi de progression n'a pas démarré.
play-mpv-failed = mpv n'a pas pu lire le flux : { $error }
play-unknown-error = erreur inconnue
play-save-stopped = L'enregistrement de la progression s'est arrêté de manière inattendue

# Built-in player
player-loading = Ouverture du flux…
player-failed-title = La lecture n'a pas pu démarrer
player-failed-short = Échec de la lecture
player-open-external = Ouvrir en externe
player-previous-episode = Épisode précédent
player-next-episode = Épisode suivant
player-minimize = Réduire le lecteur
player-expand = Agrandir le lecteur
player-detach = Détacher le lecteur
player-attach = Rattacher à la fenêtre principale
player-fullscreen = Plein écran
player-exit-fullscreen = Quitter le plein écran
player-play = Lecture
player-pause = Pause
player-subtitles-track = Sous-titres
