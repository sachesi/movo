# Application and chrome
app-summary = Navegue por catálogos, pesquise títulos, sincronize favoritos e histórico e reproduza transmissões.
open-movo = Abrir Movo
quit = Sair
preferences = Preferências
keyboard-shortcuts = Atalhos de teclado
refresh = Atualizar
back = Voltar
cancel = Cancelar
apply = Aplicar
close = Fechar
done = Concluído

# Sidebar sections and destinations
section-browse = Explorar
section-library = Biblioteca
nav-home = Início
nav-catalog = Catálogo
nav-search = Pesquisa
nav-collections = Coleções
nav-notifications = Notificações
nav-favorites = Favoritos
nav-history = Histórico

# Shortcuts dialog sections and labels
shortcuts-navigation = Navegação
shortcuts-home = Início
shortcuts-catalog = Catálogo
shortcuts-collections = Coleções
shortcuts-search = Pesquisa
shortcuts-favorites = Favoritos
shortcuts-history = Histórico
shortcuts-notifications = Notificações
shortcuts-refresh = Atualizar visualização atual
shortcuts-preferences = Abrir preferências
shortcuts-player = Reprodutor
shortcuts-player-play-pause = Reproduzir ou pausar
shortcuts-player-fullscreen = Alternar tela cheia
shortcuts-player-mute = Ativar ou desativar som
shortcuts-player-seek-back = Retroceder
shortcuts-player-seek-forward = Avançar
shortcuts-player-volume-up = Aumentar volume
shortcuts-player-volume-down = Diminuir volume
shortcuts-player-close = Fechar reprodutor ou sair da tela cheia

# Errors and status
err-timeout = O provedor demorou muito para responder. Tente novamente em instantes.
err-network = Não foi possível alcançar o provedor. Verifique sua conexão.
err-provider = O provedor não está respondendo corretamente. Tente novamente mais tarde.
err-session = Sua sessão expirou. Entre novamente para continuar.
err-malformed = O provedor enviou uma página que esta versão do Movo não consegue ler.
err-account-changed = A conta mudou antes do início da solicitação
err-request-stopped = A solicitação foi interrompida inesperadamente
err-restore-stopped = A restauração da sessão foi interrompida inesperadamente
try-again = Tentar novamente
loading = Carregando
loading-more = Carregando mais…

# Home
home-loading = Carregando início
home-empty = O início está vazio
home-failed = Não foi possível carregar o início
home-continue-watching = Continuar assistindo
home-hot = Em alta
home-new = Lançamentos
home-watching = Assistindo agora
home-popular = Populares
home-coming-soon = Em breve
view-all = Ver tudo

# Catalog
catalog-category = Categoria
catalog-sort = Ordenar
catalog-country = País
catalog-all-countries = Todos os países
catalog-all = Tudo
catalog-movies = Filmes
catalog-series = Séries
catalog-cartoons = Desenhos animados
catalog-anime = Anime
catalog-sort-popular = Populares
catalog-sort-watching = Assistindo agora
catalog-sort-new = Lançamentos
catalog-sort-last = Adicionados recentemente
catalog-loading = Carregando catálogo
catalog-empty = O catálogo está vazio
catalog-failed = Não foi possível carregar o catálogo

# Collections
collections-loading = Carregando coleções
collections-empty = Nenhuma coleção
collections-failed = Não foi possível carregar as coleções
titles-count =
    { $count ->
        [one] { $count } título
       *[other] { $count } títulos
    }

# Search
search-placeholder = Pesquisar filmes, séries, desenhos animados…
search-filters = Filtros
search-advanced = Pesquisa avançada
search-recent = Pesquisas recentes
search-clear = Limpar
search-loading = Pesquisando
search-empty = Nada encontrado
search-empty-hint = Tente outro título ou abra Filtros para navegar por gênero, ano ou país.
search-failed = A pesquisa não foi concluída
search-prompt = Pesquisar algo
search-prompt-hint = Digite um título ou abra Filtros para navegar por gênero, ano ou país.
search-clear-stopped = A limpeza do histórico de pesquisa foi interrompida inesperadamente
search-load-stopped = O carregamento do histórico de pesquisa foi interrompido inesperadamente
search-genre = Gênero
search-year = Ano
search-any = Qualquer
search-browse = Navegar

# Listings (path view)
list-empty = Nada encontrado
list-failed = Não foi possível carregar esta lista

# Media types
type-film = Filme
type-series = Série de TV
type-cartoon = Desenho animado
type-anime = Anime
type-video = Vídeo

# Details
details-failed = Não foi possível carregar este título
details-watch = Assistir
details-continue = Continuar
details-trailer = Trailer
details-favorite = Favorito
details-favorites-group = Grupo de favoritos
details-rate = Avaliar
details-rated = Avaliado
details-comments = Comentários
details-playback = Reprodução
details-voice-over = Dublagem
details-season = Temporada
details-season-number = Temporada { $number }
details-episodes = Episódios
details-episodes-count =
    { $count ->
        [one] { $count } episódio
       *[other] { $count } episódios
    }
details-episodes-watched = { $watched } assistidos
details-parts-count =
    { $count ->
        [one] { $count } título
       *[other] { $count } títulos
    }
details-schedule = Calendário de episódios
details-genres = Gêneros
details-countries = Países
details-collections = Coleções
details-included-in = Incluído em
details-franchise = Franquia
details-related = Relacionados
details-director = Direção
details-cast = Elenco
details-genres-line = Gêneros: { $list }
details-country-line = País: { $list }
details-premium-item = Premium · { $name }
details-watched = Assistido
details-toggle-watched = Alternar estado de assistido
details-sign-in-favorites = Entre para gerenciar favoritos
details-sign-in-rate = Entre para avaliar este título
details-rated-toast = Avaliado em { $rating } de 10
details-no-trailer-app = Nenhum aplicativo pôde abrir o trailer
details-no-trailer = Nenhum trailer está disponível para este título

# Actor profile
actor-profile = Perfil
actor-load-stopped = O carregamento do perfil foi interrompido inesperadamente
actor-roles = Papéis
actor-filmography = Filmografia

# Comments
comments-title = Comentários
comments-previous = Anterior
comments-next = Próxima
comments-empty = Nenhum comentário ainda
comments-page = Página { $page } de { $total }
comments-show-spoiler = Mostrar spoiler
comments-like = Curtir
comments-account-changed-load = A conta mudou enquanto os comentários eram carregados
comments-account-changed-like = A conta mudou enquanto o comentário era curtido

# Rating dialog
rating-title = Avaliar este título
rating-body = O provedor aceita números inteiros de 1 a 10.
rating-label = Avaliação
rating-account-changed = A conta mudou antes do envio da avaliação

# Favorites
favorites-collection = Coleção
favorites-loading = Carregando favoritos
favorites-empty = Nenhum favorito ainda
favorites-failed = Não foi possível carregar os favoritos
favorites-sign-in = Entre para ver seus favoritos
favorites-empty-folders = Nenhuma coleção de favoritos encontrada

# History
history-loading = Carregando histórico
history-empty = O histórico está vazio
history-failed = Não foi possível carregar o histórico
history-sign-in = Entre para ver seu histórico
history-remove-title = Remover do histórico?
history-remove-body = Isso remove o título do histórico da sua conta e deste dispositivo.
history-remove = Remover
history-remove-tooltip = Remover do histórico

# Notifications
notifications-loading = Carregando notificações
notifications-empty = Nenhuma notificação
notifications-failed = Não foi possível carregar as notificações
notifications-sign-in = Entre para ver as notificações
notifications-unread = Ainda não aberto

# Account and Sign In
account-title = Conta
account-hdrezka = Conta HDRezka
account-hdrezka-desc = Sincronize favoritos, histórico de reprodução, notificações e qualidade Premium.
account-profile = Perfil
account-not-signed-in = Não conectado
account-not-signed-in-hint = Entre para sincronizar favoritos, histórico e notificações.
account-sign-in-row-hint = Entrar com sua conta HDRezka
account-sign-in = Entrar
account-sign-out = Sair
account-sign-in-title = Entrar no HDRezka
account-sign-in-desc = Entre com sua conta HDRezka para sincronizar favoritos e histórico.
account-username = Nome de usuário ou e-mail
account-password = Senha
account-enter-credentials = Informe seu nome de usuário e senha
account-sign-in-stopped = O início de sessão foi interrompido inesperadamente
account-signed-in-as = Conectado como { $user }
account-session-only-title = Conectado apenas para esta sessão
account-session-only-body = O chaveiro do sistema não está disponível, portanto esta sessão não pode ser salva. Você precisará entrar novamente na próxima vez que o Movo abrir.
account-sign-out-title = Sair da conta?
account-sign-out-body = Os dados locais da sessão serão removidos deste dispositivo.
account-sign-out-stopped = O encerramento de sessão foi interrompido inesperadamente
account-sign-out-secret-kept = Sessão encerrada, mas a sessão salva não foi removida
account-premium-days =
    { $days ->
        [one] Premium: { $days } dia
       *[other] Premium: { $days } dias
    }
account-vip = VIP / Premium
account-standard = Padrão

# Settings
settings-title = Preferências
settings-tab-general = Geral
settings-tab-playback = Reprodução
settings-tab-listings = Listagens
settings-appearance = Aparência
settings-theme = Tema
settings-theme-system = Sistema
settings-theme-light = Claro
settings-theme-dark = Escuro
settings-initial-screen = Tela inicial
settings-playback-desc = Os títulos são reproduzidos no reprodutor integrado por padrão ou em um reprodutor externo de sua escolha.
settings-default-quality = Qualidade padrão
settings-ask-quality = Perguntar a qualidade antes de reproduzir
settings-ask-quality-hint = Mostrar o seletor de qualidade sempre que a reprodução iniciar
settings-auto-next = Próximo episódio automático
settings-auto-next-hint = Continuar no próximo episódio quando um terminar
settings-sort-voices = Ordenar dublagens por avaliação
settings-sort-voices-hint = Mostrar primeiro as dublagens mais bem avaliadas do provedor
settings-player = Reprodutor
settings-player-command = Comando do reprodutor
settings-player-builtin = Integrado
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Perguntar sempre
settings-player-default = Padrão do sistema
settings-player-custom = Comando personalizado
settings-player-missing = { $command } não foi encontrado neste sistema
settings-player-builtin-hint = Reproduz no Movo com retomada, legendas, troca de qualidade, minireprodutor e destaque
settings-player-ask-hint = O aplicativo escolhido não recebe cabeçalhos, então a reprodução pode ser recusada
settings-player-default-hint = O manipulador do sistema não recebe cabeçalhos, então a reprodução pode ser recusada
settings-player-mpv-hint = O progresso é acompanhado no reprodutor integrado e no mpv
settings-listings = Listagens
settings-listings-desc = Títulos de países ocultos são excluídos de Início, Catálogo e Pesquisa.
settings-hidden-countries = Países ocultos
settings-hidden-none = Nenhum
settings-hidden-count =
    { $count ->
        [one] { $count } país oculto
       *[other] { $count } países ocultos
    }
settings-country-search = Pesquisar países…
settings-country-clear = Limpar tudo
settings-cache = Cache
settings-clear-cache = Limpar cache de imagens
settings-clear-cache-hint = Remove capas e pôsteres salvos do disco
settings-cleared = Limpo

# Playback launcher and mpv
play-sign-in = Entre para reproduzir este título
play-voice-missing = A dublagem { $id } não foi encontrada
play-no-streams = Nenhuma transmissão está disponível para a dublagem selecionada.
play-no-url = O provedor não retornou nenhuma transmissão reproduzível para esta qualidade.
play-history-stopped = O carregamento do histórico local foi interrompido inesperadamente
play-mpv-stopped = A inicialização do mpv foi interrompida inesperadamente
play-vlc-stopped = A inicialização do VLC foi interrompida inesperadamente
play-custom-stopped = A inicialização do reprodutor foi interrompida inesperadamente
play-start-failed = Não foi possível iniciar { $command }: { $error }
play-no-runtime-dir = O mpv abriu, mas o diretório de execução XDG não está disponível; o progresso não está sendo acompanhado.
play-vlc-untracked = O VLC não informa o progresso; a posição de retomada não é atualizada.
play-custom-untracked = Este reprodutor não informa o progresso; a posição de retomada não é atualizada.
play-system-untracked = Aberto com o reprodutor do sistema; defina mpv em Preferências para acompanhar o progresso.
play-choose-app = Abrir transmissão com
play-no-app-title = Nenhum aplicativo encontrado
play-no-app-body = Nenhum aplicativo neste sistema pode abrir este tipo de transmissão.
play-open-failed = Nenhum aplicativo pôde abrir a transmissão
play-choose-quality = Escolher qualidade
play-mpv-no-ipc = O mpv abriu, mas a conexão de histórico não foi estabelecida.
play-mpv-no-track = O mpv abriu, mas o acompanhamento de progresso não iniciou.
play-mpv-failed = O mpv não pôde reproduzir a transmissão: { $error }
play-unknown-error = erro desconhecido
play-save-stopped = O salvamento do progresso foi interrompido inesperadamente

# Built-in player
player-loading = Abrindo transmissão…
player-failed-title = Não foi possível iniciar a reprodução
player-failed-short = Falha na reprodução
player-open-external = Abrir externamente
player-previous-episode = Episódio anterior
player-next-episode = Próximo episódio
player-minimize = Minimizar reprodutor
player-expand = Expandir reprodutor
player-detach = Destacar reprodutor
player-attach = Anexar à janela principal
player-fullscreen = Tela cheia
player-exit-fullscreen = Sair da tela cheia
player-play = Reproduzir
player-pause = Pausar
player-subtitles-track = Legendas
