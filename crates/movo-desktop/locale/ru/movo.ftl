# Application and chrome
app-summary = Просмотр каталога, поиск фильмов и сериалов, синхронизация избранного и истории, воспроизведение потоков.
open-movo = Открыть Movo
quit = Завершить
preferences = Настройки
keyboard-shortcuts = Комбинации клавиш
refresh = Обновить
back = Назад
cancel = Отмена
apply = Применить
close = Закрыть
done = Готово

# Sidebar sections and destinations
section-browse = Обзор
section-library = Библиотека
nav-home = Главная
nav-catalog = Каталог
nav-search = Поиск
nav-collections = Коллекции
nav-notifications = Уведомления
nav-favorites = Избранное
nav-history = История

# Shortcuts dialog sections and labels
shortcuts-navigation = Навигация
shortcuts-home = Главная
shortcuts-catalog = Каталог
shortcuts-collections = Коллекции
shortcuts-search = Поиск
shortcuts-favorites = Избранное
shortcuts-history = История
shortcuts-notifications = Уведомления
shortcuts-refresh = Обновить текущую страницу
shortcuts-preferences = Открыть настройки
shortcuts-player = Плеер
shortcuts-player-play-pause = Воспроизведение / Пауза
shortcuts-player-fullscreen = Полный экран
shortcuts-player-mute = Выключить или включить звук
shortcuts-player-seek-back = Перемотать назад
shortcuts-player-seek-forward = Перемотать вперёд
shortcuts-player-volume-up = Увеличить громкость
shortcuts-player-volume-down = Уменьшить громкость
shortcuts-player-close = Закрыть плеер или выйти из полного экрана

# Errors and status
err-timeout = Сайт слишком долго не отвечает. Повторите попытку чуть позже.
err-network = Не удалось связаться с сайтом. Проверьте подключение.
err-provider = Сайт отвечает с ошибками. Повторите попытку позже.
err-session = Сеанс завершён. Войдите снова, чтобы продолжить.
err-malformed = Сайт прислал страницу, которую эта версия Movo не может прочитать.
err-account-changed = Аккаунт изменился до начала запроса
err-request-stopped = Запрос неожиданно прервался
err-restore-stopped = Восстановление сеанса неожиданно прервалось
try-again = Повторить
loading = Загрузка
loading-more = Загрузка…

# Home
home-loading = Загрузка главной
home-empty = На главной пока пусто
home-failed = Главная не загрузилась
home-continue-watching = Продолжить просмотр
home-hot = Сейчас в тренде
home-new = Новинки
home-watching = Сейчас смотрят
home-popular = Популярные
home-coming-soon = Скоро
view-all = Смотреть все

# Catalog
catalog-category = Категория
catalog-sort = Сортировка
catalog-country = Страна
catalog-all-countries = Все страны
catalog-all = Все
catalog-movies = Фильмы
catalog-series = Сериалы
catalog-cartoons = Мультфильмы
catalog-anime = Аниме
catalog-sort-popular = Популярные
catalog-sort-watching = Сейчас смотрят
catalog-sort-new = Новинки
catalog-sort-last = Свежие
catalog-loading = Загрузка каталога
catalog-empty = В каталоге пока ничего нет
catalog-failed = Каталог не загрузился

# Collections
collections-loading = Загрузка коллекций
collections-empty = Нет коллекций
collections-failed = Подборки не загрузились
titles-count =
    { $count ->
        [one] { $count } материал
        [few] { $count } материала
       *[other] { $count } материалов
    }

# Search
search-placeholder = Поиск фильмов, сериалов, мультфильмов…
search-filters = Фильтры
search-advanced = Расширенный поиск
search-recent = Недавние поиски
search-clear = Очистить
search-loading = Поиск
search-empty = Ничего не найдено
search-empty-hint = Попробуйте другое название или откройте «Фильтры» для подбора по жанру, году или стране.
search-failed = Поиск не завершился
search-prompt = Начните поиск
search-prompt-hint = Введите название или откройте «Фильтры» для подбора по жанру, году или стране.
search-clear-stopped = Очистка истории поиска неожиданно прервалась
search-load-stopped = Загрузка истории поиска неожиданно прервалась
search-genre = Жанр
search-year = Год
search-any = Любой
search-browse = Показать

# Listings (path view)
list-empty = Ничего не найдено
list-failed = Список не загрузился

# Media types
type-film = Фильм
type-series = Сериал
type-cartoon = Мультфильм
type-anime = Аниме
type-video = Видео

# Details
details-failed = Страница не загрузилась
details-watch = Смотреть
details-continue = Продолжить
details-trailer = Трейлер
details-favorite = В избранное
details-favorites-group = Группа избранного
details-rate = Оценить
details-rated = Оценено
details-comments = Комментарии
details-playback = Просмотр
details-voice-over = Озвучка
details-season = Сезон
details-season-number = Сезон { $number }
details-episodes = Серии
details-episodes-count =
    { $count ->
        [one] { $count } серия
        [few] { $count } серии
       *[other] { $count } серий
    }
details-episodes-watched = просмотрено { $watched }
details-parts-count =
    { $count ->
        [one] { $count } часть
        [few] { $count } части
       *[other] { $count } частей
    }
details-schedule = Расписание серий
details-genres = Жанры
details-countries = Страны
details-collections = Коллекции
details-included-in = Входит в
details-franchise = Франшиза
details-related = Похожее
details-director = Режиссёр
details-cast = В ролях
details-genres-line = Жанры: { $list }
details-country-line = Страна: { $list }
details-premium-item = Премиум · { $name }
details-watched = Просмотрено
details-toggle-watched = Переключить отметку просмотра
details-sign-in-favorites = Войдите, чтобы управлять избранным
details-sign-in-rate = Войдите, чтобы поставить оценку
details-rated-toast = Оценка { $rating } из 10
details-no-trailer-app = Ни одно приложение не смогло открыть трейлер
details-no-trailer = Трейлер недоступен

# Actor profile
actor-profile = Профиль
actor-load-stopped = Загрузка профиля неожиданно прервалась
actor-roles = Роли
actor-filmography = Фильмография

# Comments
comments-title = Комментарии
comments-previous = Назад
comments-next = Далее
comments-empty = Комментариев пока нет
comments-page = Страница { $page } из { $total }
comments-show-spoiler = Показать спойлер
comments-like = Нравится
comments-account-changed-load = Аккаунт изменился во время загрузки комментариев
comments-account-changed-like = Аккаунт изменился во время отправки отметки «нравится»

# Rating dialog
rating-title = Оценить материал
rating-body = Провайдер принимает целые числа от 1 до 10.
rating-label = Оценка
rating-account-changed = Аккаунт изменился до отправки оценки

# Favorites
favorites-collection = Коллекция
favorites-loading = Загрузка избранного
favorites-empty = Избранное пусто
favorites-failed = Избранное не загрузилось
favorites-sign-in = Войдите, чтобы увидеть избранное
favorites-empty-folders = Группы избранного не найдены

# History
history-loading = Загрузка истории
history-empty = История пуста
history-failed = История не загрузилась
history-sign-in = Войдите, чтобы увидеть историю
history-remove-title = Удалить из истории?
history-remove-body = Это удалит запись из истории аккаунта и с этого устройства.
history-remove = Удалить
history-remove-tooltip = Удалить из истории

# Notifications
notifications-loading = Загрузка уведомлений
notifications-empty = Нет уведомлений
notifications-failed = Уведомления не загрузились
notifications-sign-in = Войдите, чтобы увидеть уведомления
notifications-unread = Ещё не открыто

# Account and Sign In
account-title = Учетная запись
account-hdrezka = Учетная запись HDRezka
account-hdrezka-desc = Синхронизация избранного, истории, уведомлений и премиум-качества.
account-profile = Профиль
account-not-signed-in = Не выполнен вход
account-not-signed-in-hint = Войдите, чтобы синхронизировать избранное, историю и уведомления.
account-sign-in-row-hint = Войдите в аккаунт HDRezka
account-sign-in = Войти
account-sign-out = Выйти
account-sign-in-title = Вход в HDRezka
account-sign-in-desc = Войдите в аккаунт HDRezka, чтобы синхронизировать избранное и историю.
account-username = Логин или E-mail
account-password = Пароль
account-enter-credentials = Пожалуйста, заполните логин и пароль
account-sign-in-stopped = Вход неожиданно прервался
account-signed-in-as = Вы вошли как { $user }
account-session-only-title = Вход выполнен только для этого сеанса
account-session-only-body = Системное хранилище ключей недоступно, поэтому сеанс не удастся сохранить. При следующем запуске Movo придётся войти снова.
account-sign-out-title = Выйти из учётной записи?
account-sign-out-body = Локальные данные сеанса будут удалены с этого устройства.
account-sign-out-stopped = Выход неожиданно прервался
account-sign-out-secret-kept = Выход выполнен, но сохранённый сеанс не удалён
account-premium-days =
    { $days ->
        [one] Премиум: { $days } день
        [few] Премиум: { $days } дня
       *[other] Премиум: { $days } дней
    }
account-vip = VIP / Премиум
account-standard = Стандартный

# Settings
settings-title = Настройки
settings-tab-general = Общие
settings-tab-playback = Просмотр
settings-tab-listings = Списки
settings-appearance = Оформление
settings-theme = Тема
settings-theme-system = Системная
settings-theme-light = Светлая
settings-theme-dark = Тёмная
settings-initial-screen = Начальный экран
settings-playback-desc = Видео воспроизводится во встроенном плеере по умолчанию или в выбранном внешнем плеере.
settings-default-quality = Качество по умолчанию
settings-ask-quality = Спрашивать качество перед воспроизведением
settings-ask-quality-hint = Показывать выбор качества при каждом запуске
settings-auto-next = Автопереход к следующей серии
settings-auto-next-hint = Продолжать со следующей серии после окончания
settings-sort-voices = Сортировать озвучки по рейтингу
settings-sort-voices-hint = Сначала показывать озвучки с наивысшим рейтингом провайдера
settings-player = Плеер
settings-player-command = Команда плеера
settings-player-builtin = Встроенный
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Спрашивать каждый раз
settings-player-default = Системный по умолчанию
settings-player-custom = Своя команда
settings-player-missing = { $command } не найден в системе
settings-player-builtin-hint = Воспроизведение внутри Movo с сохранением прогресса, субтитрами, сменой качества, мини-плеером и отдельным окном
settings-player-ask-hint = Выбранное приложение не получает заголовки, поэтому воспроизведение может быть отклонено
settings-player-default-hint = Системный обработчик не получает заголовки, поэтому воспроизведение может быть отклонено
settings-player-mpv-hint = Прогресс отслеживается во встроенном плеере и mpv
settings-listings = Списки
settings-listings-desc = Фильмы и сериалы скрытых стран не попадают на главную, в каталог и в поиск.
settings-hidden-countries = Скрытые страны
settings-hidden-none = Нет
settings-hidden-count =
    { $count ->
        [one] Скрыта { $count } страна
        [few] Скрыто { $count } страны
       *[other] Скрыто { $count } стран
    }
settings-country-search = Поиск стран…
settings-country-clear = Очистить все
settings-cache = Кэш
settings-clear-cache = Очистить кэш изображений
settings-clear-cache-hint = Удаляет сохранённые обложки и постеры с диска
settings-cleared = Очищено

# Playback launcher and mpv
play-sign-in = Войдите, чтобы смотреть
play-voice-missing = Переводчик { $id } не найден
play-no-streams = Для выбранного перевода нет доступных потоков.
play-no-url = Провайдер не вернул поток для этого качества.
play-history-stopped = Загрузка локальной истории неожиданно прервалась
play-mpv-stopped = Запуск mpv неожиданно прервался
play-vlc-stopped = Запуск VLC неожиданно прервался
play-custom-stopped = Запуск плеера неожиданно прервался
play-start-failed = Не удалось запустить { $command }: { $error }
play-no-runtime-dir = mpv открыт, но XDG runtime directory недоступен; прогресс не отслеживается.
play-vlc-untracked = VLC не сообщает прогресс; позиция возобновления не обновляется.
play-custom-untracked = Этот плеер не сообщает прогресс; позиция возобновления не обновляется.
play-system-untracked = Открыто системным плеером; укажите mpv в настройках, чтобы сохранять прогресс.
play-choose-app = Открыть поток с помощью
play-no-app-title = Приложение не найдено
play-no-app-body = Ни одно приложение в системе не может открыть этот тип потока.
play-open-failed = Ни одно приложение не смогло открыть поток
play-choose-quality = Выбор качества
play-mpv-no-ipc = mpv открыт, но соединение истории не установлено.
play-mpv-no-track = mpv открыт, но наблюдение за прогрессом не запущено.
play-mpv-failed = mpv не смог воспроизвести поток: { $error }
play-unknown-error = неизвестная ошибка
play-save-stopped = Сохранение прогресса неожиданно прервалось

# Built-in player
player-loading = Открытие потока…
player-failed-title = Не удалось начать воспроизведение
player-failed-short = Ошибка воспроизведения
player-open-external = Открыть во внешнем плеере
player-previous-episode = Предыдущая серия
player-next-episode = Следующая серия
player-minimize = Свернуть в мини-плеер
player-expand = Развернуть плеер
player-detach = Открепить в отдельное окно
player-attach = Вернуть в главное окно
player-fullscreen = На весь экран
player-exit-fullscreen = Выйти из полноэкранного режима
player-play = Воспроизвести
player-pause = Пауза
player-subtitles-track = Субтитры
