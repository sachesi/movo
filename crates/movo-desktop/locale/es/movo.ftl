# Application and chrome
app-summary = Explora catálogos, busca títulos, sincroniza favoritos e historial y reproduce transmisiones.
open-movo = Abrir Movo
quit = Salir
preferences = Preferencias
keyboard-shortcuts = Atajos de teclado
refresh = Actualizar
back = Atrás
cancel = Cancelar
apply = Aplicar
close = Cerrar
done = Listo

# Sidebar sections and destinations
section-browse = Explorar
section-library = Biblioteca
nav-home = Inicio
nav-catalog = Catálogo
nav-search = Buscar
nav-collections = Colecciones
nav-notifications = Notificaciones
nav-favorites = Favoritos
nav-history = Historial

# Shortcuts dialog sections and labels
shortcuts-navigation = Navegación
shortcuts-home = Inicio
shortcuts-catalog = Catálogo
shortcuts-collections = Colecciones
shortcuts-search = Buscar
shortcuts-favorites = Favoritos
shortcuts-history = Historial
shortcuts-notifications = Notificaciones
shortcuts-refresh = Actualizar la vista actual
shortcuts-preferences = Abrir preferencias
shortcuts-player = Reproductor
shortcuts-player-play-pause = Reproducir o pausar
shortcuts-player-fullscreen = Alternar pantalla completa
shortcuts-player-mute = Silenciar o activar sonido
shortcuts-player-seek-back = Retroceder
shortcuts-player-seek-forward = Avanzar
shortcuts-player-volume-up = Subir volumen
shortcuts-player-volume-down = Bajar volumen
shortcuts-player-close = Cerrar reproductor o salir de pantalla completa

# Errors and status
err-timeout = El proveedor tardó demasiado en responder. Inténtalo de nuevo en un momento.
err-network = No se pudo conectar con el proveedor. Comprueba tu conexión.
err-provider = El proveedor no responde correctamente. Inténtalo más tarde.
err-session = Tu sesión ha expirado. Inicia sesión de nuevo para continuar.
err-malformed = El proveedor envió una página que esta versión de Movo no puede leer.
err-account-changed = La cuenta cambió antes de iniciar la solicitud
err-request-stopped = La solicitud se detuvo de forma inesperada
err-restore-stopped = La restauración de la sesión se detuvo de forma inesperada
try-again = Reintentar
loading = Cargando
loading-more = Cargando más…

# Home
home-loading = Cargando inicio
home-empty = El inicio está vacío
home-failed = No se pudo cargar el inicio
home-continue-watching = Seguir viendo
home-hot = En tendencia
home-new = Estrenos
home-watching = Viendo ahora
home-popular = Populares
home-coming-soon = Próximamente
view-all = Ver todo

# Catalog
catalog-category = Categoría
catalog-sort = Ordenar
catalog-country = País
catalog-all-countries = Todos los países
catalog-all = Todo
catalog-movies = Películas
catalog-series = Series
catalog-cartoons = Dibujos animados
catalog-anime = Anime
catalog-sort-popular = Populares
catalog-sort-watching = Viendo ahora
catalog-sort-new = Estrenos
catalog-sort-last = Añadidos recientemente
catalog-loading = Cargando catálogo
catalog-empty = El catálogo está vacío
catalog-failed = No se pudo cargar el catálogo

# Collections
collections-loading = Cargando colecciones
collections-empty = No hay colecciones
collections-failed = No se pudieron cargar las colecciones
titles-count =
    { $count ->
        [one] { $count } título
       *[other] { $count } títulos
    }

# Search
search-placeholder = Buscar películas, series, dibujos animados…
search-filters = Filtros
search-advanced = Búsqueda avanzada
search-recent = Búsquedas recientes
search-clear = Borrar
search-loading = Buscando
search-empty = No se encontró nada
search-empty-hint = Prueba con otro título o abre Filtros para explorar por género, año o país.
search-failed = La búsqueda no terminó
search-prompt = Buscar algo
search-prompt-hint = Escribe un título o abre Filtros para explorar por género, año o país.
search-clear-stopped = El borrado del historial de búsqueda se detuvo de forma inesperada
search-load-stopped = La carga del historial de búsqueda se detuvo de forma inesperada
search-genre = Género
search-year = Año
search-any = Cualquiera
search-browse = Explorar

# Listings (path view)
list-empty = No se encontró nada
list-failed = No se pudo cargar esta lista

# Media types
type-film = Película
type-series = Serie de TV
type-cartoon = Dibujo animado
type-anime = Anime
type-video = Vídeo

# Details
details-failed = No se pudo cargar este título
details-watch = Ver
details-continue = Continuar
details-trailer = Tráiler
details-favorite = Favorito
details-favorites-group = Grupo de favoritos
details-rate = Valorar
details-rated = Valorado
details-comments = Comentarios
details-playback = Reproducción
details-voice-over = Doblaje
details-season = Temporada
details-season-number = Temporada { $number }
details-episodes = Episodios
details-episodes-count =
    { $count ->
        [one] { $count } episodio
       *[other] { $count } episodios
    }
details-episodes-watched = { $watched } vistos
details-parts-count =
    { $count ->
        [one] { $count } título
       *[other] { $count } títulos
    }
details-schedule = Calendario de episodios
details-genres = Géneros
details-countries = Países
details-collections = Colecciones
details-included-in = Incluido en
details-franchise = Franquicia
details-related = Relacionados
details-director = Dirección
details-cast = Reparto
details-genres-line = Géneros: { $list }
details-country-line = País: { $list }
details-premium-item = Premium · { $name }
details-watched = Visto
details-toggle-watched = Cambiar estado de visto
details-sign-in-favorites = Inicia sesión para gestionar favoritos
details-sign-in-rate = Inicia sesión para valorar este título
details-rated-toast = Valorado con { $rating } de 10
details-no-trailer-app = Ninguna aplicación pudo abrir el tráiler
details-no-trailer = No hay tráiler disponible para este título

# Actor profile
actor-profile = Perfil
actor-load-stopped = La carga del perfil se detuvo de forma inesperada
actor-roles = Papeles
actor-filmography = Filmografía

# Comments
comments-title = Comentarios
comments-previous = Anterior
comments-next = Siguiente
comments-empty = Aún no hay comentarios
comments-page = Página { $page } de { $total }
comments-show-spoiler = Mostrar spoiler
comments-like = Me gusta
comments-account-changed-load = La cuenta cambió mientras se cargaban los comentarios
comments-account-changed-like = La cuenta cambió mientras se marcaba el comentario

# Rating dialog
rating-title = Valorar este título
rating-body = El proveedor acepta números enteros del 1 al 10.
rating-label = Valoración
rating-account-changed = La cuenta cambió antes de enviar la valoración

# Favorites
favorites-collection = Colección
favorites-loading = Cargando favoritos
favorites-empty = Aún no hay favoritos
favorites-failed = No se pudieron cargar los favoritos
favorites-sign-in = Inicia sesión para ver tus favoritos
favorites-empty-folders = No se encontraron colecciones de favoritos

# History
history-loading = Cargando historial
history-empty = El historial está vacío
history-failed = No se pudo cargar el historial
history-sign-in = Inicia sesión para ver tu historial
history-remove-title = ¿Quitar del historial?
history-remove-body = Esto quita el título del historial de tu cuenta y de este dispositivo.
history-remove = Quitar
history-remove-tooltip = Quitar del historial

# Notifications
notifications-loading = Cargando notificaciones
notifications-empty = No hay notificaciones
notifications-failed = No se pudieron cargar las notificaciones
notifications-sign-in = Inicia sesión para ver las notificaciones
notifications-unread = Aún sin abrir

# Account and Sign In
account-title = Cuenta
account-hdrezka = Cuenta de HDRezka
account-hdrezka-desc = Sincroniza favoritos, historial de reproducción, notificaciones y calidad Premium.
account-profile = Perfil
account-not-signed-in = Sin iniciar sesión
account-not-signed-in-hint = Inicia sesión para sincronizar favoritos, historial y notificaciones.
account-sign-in-row-hint = Inicia sesión con tu cuenta de HDRezka
account-sign-in = Iniciar sesión
account-sign-out = Cerrar sesión
account-sign-in-title = Iniciar sesión en HDRezka
account-sign-in-desc = Inicia sesión con tu cuenta de HDRezka para sincronizar favoritos e historial.
account-username = Usuario o correo electrónico
account-password = Contraseña
account-enter-credentials = Introduce tu usuario y contraseña
account-sign-in-stopped = El inicio de sesión se detuvo de forma inesperada
account-signed-in-as = Sesión iniciada como { $user }
account-session-only-title = Sesión iniciada solo para esta vez
account-session-only-body = El depósito de claves del sistema no está disponible, así que no se puede guardar esta sesión. Tendrás que iniciar sesión de nuevo la próxima vez que abras Movo.
account-sign-out-title = ¿Cerrar sesión?
account-sign-out-body = Los datos de sesión locales se eliminarán de este dispositivo.
account-sign-out-stopped = El cierre de sesión se detuvo de forma inesperada
account-sign-out-secret-kept = Sesión cerrada, pero no se pudo eliminar la sesión guardada
account-premium-days =
    { $days ->
        [one] Premium: { $days } día
       *[other] Premium: { $days } días
    }
account-vip = VIP / Premium
account-standard = Estándar

# Settings
settings-title = Preferencias
settings-tab-general = General
settings-tab-playback = Reproducción
settings-tab-listings = Listados
settings-appearance = Apariencia
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-light = Claro
settings-theme-dark = Oscuro
settings-initial-screen = Pantalla inicial
settings-playback-desc = Los títulos se reproducen en el reproductor integrado de forma predeterminada o en el reproductor externo que elijas.
settings-default-quality = Calidad predeterminada
settings-ask-quality = Preguntar la calidad antes de reproducir
settings-ask-quality-hint = Mostrar el selector de calidad cada vez que comience la reproducción
settings-auto-next = Siguiente episodio automático
settings-auto-next-hint = Continuar con el siguiente episodio al terminar el actual
settings-sort-voices = Ordenar doblajes por valoración
settings-sort-voices-hint = Mostrar primero los doblajes mejor valorados del proveedor
settings-player = Reproductor
settings-player-command = Comando del reproductor
settings-player-builtin = Integrado
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Preguntar siempre
settings-player-default = Predeterminado del sistema
settings-player-custom = Comando personalizado
settings-player-missing = No se encontró { $command } en este sistema
settings-player-builtin-hint = Reproduce en Movo con reanudación, subtítulos, cambio de calidad, minirreproductor y desacople
settings-player-ask-hint = La aplicación elegida no recibe cabeceras, por lo que la reproducción podría rechazarse
settings-player-default-hint = El gestor del sistema no recibe cabeceras, por lo que la reproducción podría rechazarse
settings-player-mpv-hint = El progreso se guarda en el reproductor integrado y en mpv
settings-listings = Listados
settings-listings-desc = Los títulos de los países ocultos se omiten en Inicio, Catálogo y Buscar.
settings-hidden-countries = Países ocultos
settings-hidden-none = Ninguno
settings-hidden-count =
    { $count ->
        [one] { $count } país oculto
       *[other] { $count } países ocultos
    }
settings-country-search = Buscar países…
settings-country-clear = Borrar todo
settings-cache = Caché
settings-clear-cache = Vaciar caché de imágenes
settings-clear-cache-hint = Elimina del disco las portadas y pósteres guardados
settings-cleared = Vaciado

# Playback launcher and mpv
play-sign-in = Inicia sesión para reproducir este título
play-voice-missing = No se encontró el doblaje { $id }
play-no-streams = No hay transmisiones disponibles para el doblaje seleccionado.
play-no-url = El proveedor no devolvió ninguna transmisión reproducible para esta calidad.
play-history-stopped = La carga del historial local se detuvo de forma inesperada
play-mpv-stopped = El inicio de mpv se detuvo de forma inesperada
play-vlc-stopped = El inicio de VLC se detuvo de forma inesperada
play-custom-stopped = El inicio del reproductor se detuvo de forma inesperada
play-start-failed = No se pudo iniciar { $command }: { $error }
play-no-runtime-dir = Se abrió mpv, pero el directorio de ejecución XDG no está disponible; no se registrará el progreso.
play-vlc-untracked = VLC no informa del progreso; la posición de reanudación no se actualiza.
play-custom-untracked = Este reproductor no informa del progreso; la posición de reanudación no se actualiza.
play-system-untracked = Abierto con el reproductor del sistema; configura mpv en Preferencias para seguir el progreso.
play-choose-app = Abrir transmisión con
play-no-app-title = No se encontró ninguna aplicación
play-no-app-body = Ninguna aplicación en este sistema puede abrir este tipo de transmisión.
play-open-failed = Ninguna aplicación pudo abrir la transmisión
play-choose-quality = Elegir calidad
play-mpv-no-ipc = Se abrió mpv, pero no se estableció la conexión de historial.
play-mpv-no-track = Se abrió mpv, pero no se inició el seguimiento del progreso.
play-mpv-failed = mpv no pudo reproducir la transmisión: { $error }
play-unknown-error = error desconocido
play-save-stopped = El guardado del progreso se detuvo de forma inesperada

# Built-in player
player-loading = Abriendo transmisión…
player-failed-title = No se pudo iniciar la reproducción
player-failed-short = Error de reproducción
player-open-external = Abrir externamente
player-previous-episode = Episodio anterior
player-next-episode = Episodio siguiente
player-minimize = Minimizar reproductor
player-expand = Expandir reproductor
player-detach = Desacoplar reproductor
player-attach = Acoplar a la ventana principal
player-fullscreen = Pantalla completa
player-exit-fullscreen = Salir de pantalla completa
player-play = Reproducir
player-pause = Pausar
player-subtitles-track = Subtítulos
