# Application and chrome
app-summary = Перегляд каталогу, пошук фільмів і серіалів, синхронізація обраного й історії, відтворення потоків.
open-movo = Відкрити Movo
quit = Вийти
preferences = Налаштування
keyboard-shortcuts = Комбінації клавіш
refresh = Оновити
back = Назад
cancel = Скасувати
apply = Застосувати
close = Закрити
done = Готово

# Sidebar sections and destinations
section-browse = Огляд
section-library = Бібліотека
nav-home = Головна
nav-catalog = Каталог
nav-search = Пошук
nav-collections = Колекції
nav-notifications = Сповіщення
nav-favorites = Обране
nav-history = Історія

# Shortcuts dialog sections and labels
shortcuts-navigation = Навігація
shortcuts-home = Головна
shortcuts-catalog = Каталог
shortcuts-collections = Колекції
shortcuts-search = Пошук
shortcuts-favorites = Обране
shortcuts-history = Історія
shortcuts-notifications = Сповіщення
shortcuts-refresh = Оновити поточну сторінку
shortcuts-preferences = Відкрити налаштування
shortcuts-player = Програвач
shortcuts-player-play-pause = Відтворення / Пауза
shortcuts-player-fullscreen = Повний екран
shortcuts-player-mute = Вимкнути або увімкнути звук
shortcuts-player-seek-back = Перемотати назад
shortcuts-player-seek-forward = Перемотати вперед
shortcuts-player-volume-up = Збільшити гучність
shortcuts-player-volume-down = Зменшити гучність
shortcuts-player-close = Закрити програвач або вийти з повного екрана

# Errors and status
err-timeout = Сайт надто довго не відповідає. Повторіть спробу трохи згодом.
err-network = Не вдалося зв’язатися із сайтом. Перевірте підключення.
err-provider = Сайт відповідає з помилками. Повторіть спробу пізніше.
err-session = Сеанс завершено. Увійдіть знову, щоб продовжити.
err-malformed = Сайт надіслав сторінку, яку ця версія Movo не може прочитати.
err-account-changed = Обліковий запис змінився до початку запиту
err-request-stopped = Запит несподівано перервався
err-restore-stopped = Відновлення сеансу несподівано перервалося
try-again = Повторити
loading = Завантаження
loading-more = Завантаження…

# Home
home-loading = Завантаження головної
home-empty = На головній поки порожньо
home-failed = Головна не завантажилася
home-continue-watching = Продовжити перегляд
home-hot = Зараз у тренді
home-new = Новинки
home-watching = Зараз дивляться
home-popular = Популярні
home-coming-soon = Незабаром
view-all = Дивитися всі

# Catalog
catalog-category = Категорія
catalog-sort = Сортування
catalog-country = Країна
catalog-all-countries = Усі країни
catalog-all = Усі
catalog-movies = Фільми
catalog-series = Серіали
catalog-cartoons = Мультфільми
catalog-anime = Аніме
catalog-sort-popular = Популярні
catalog-sort-watching = Зараз дивляться
catalog-sort-new = Новинки
catalog-sort-last = Свіжі
catalog-loading = Завантаження каталогу
catalog-empty = У каталозі поки нічого немає
catalog-failed = Каталог не завантажився

# Collections
collections-loading = Завантаження колекцій
collections-empty = Немає колекцій
collections-failed = Добірки не завантажилися
titles-count =
    { $count ->
        [one] { $count } матеріал
        [few] { $count } матеріали
       *[other] { $count } матеріалів
    }

# Search
search-placeholder = Пошук фільмів, серіалів, мультфільмів…
search-filters = Фільтри
search-advanced = Розширений пошук
search-recent = Недавні пошуки
search-clear = Очистити
search-loading = Пошук
search-empty = Нічого не знайдено
search-empty-hint = Спробуйте іншу назву або відкрийте «Фільтри» для підбору за жанром, роком чи країною.
search-failed = Пошук не завершився
search-prompt = Почніть пошук
search-prompt-hint = Введіть назву або відкрийте «Фільтри» для підбору за жанром, роком чи країною.
search-clear-stopped = Очищення історії пошуку несподівано перервалося
search-load-stopped = Завантаження історії пошуку несподівано перервалося
search-genre = Жанр
search-year = Рік
search-any = Будь-який
search-browse = Показати

# Listings (path view)
list-empty = Нічого не знайдено
list-failed = Список не завантажився

# Media types
type-film = Фільм
type-series = Серіал
type-cartoon = Мультфільм
type-anime = Аніме
type-video = Відео

# Details
details-failed = Сторінка не завантажилася
details-watch = Дивитися
details-continue = Продовжити
details-trailer = Трейлер
details-favorite = В обране
details-favorites-group = Група обраного
details-rate = Оцінити
details-rated = Оцінено
details-comments = Коментарі
details-playback = Перегляд
details-voice-over = Озвучення
details-season = Сезон
details-season-number = Сезон { $number }
details-episodes = Серії
details-episodes-count =
    { $count ->
        [one] { $count } серія
        [few] { $count } серії
       *[other] { $count } серій
    }
details-episodes-watched = переглянуто { $watched }
details-parts-count =
    { $count ->
        [one] { $count } частина
        [few] { $count } частини
       *[other] { $count } частин
    }
details-schedule = Розклад серій
details-genres = Жанри
details-countries = Країни
details-collections = Колекції
details-included-in = Входить до
details-franchise = Франшиза
details-related = Схоже
details-director = Режисер
details-cast = У ролях
details-genres-line = Жанри: { $list }
details-country-line = Країна: { $list }
details-premium-item = Преміум · { $name }
details-watched = Переглянуто
details-toggle-watched = Перемкнути позначку перегляду
details-sign-in-favorites = Увійдіть, щоб керувати обраним
details-sign-in-rate = Увійдіть, щоб оцінити
details-rated-toast = Оцінка { $rating } з 10
details-no-trailer-app = Жодна програма не змогла відкрити трейлер
details-no-trailer = Трейлер недоступний

# Actor profile
actor-profile = Профіль
actor-load-stopped = Завантаження профілю несподівано перервалося
actor-roles = Ролі
actor-filmography = Фільмографія

# Comments
comments-title = Коментарі
comments-previous = Назад
comments-next = Далі
comments-empty = Коментарів поки немає
comments-page = Сторінка { $page } з { $total }
comments-show-spoiler = Показати спойлер
comments-like = Подобається
comments-account-changed-load = Обліковий запис змінився під час завантаження коментарів
comments-account-changed-like = Обліковий запис змінився під час позначення коментаря «подобається»

# Rating dialog
rating-title = Оцінити матеріал
rating-body = Провайдер приймає цілі числа від 1 до 10.
rating-label = Оцінка
rating-account-changed = Обліковий запис змінився до надсилання оцінки

# Favorites
favorites-collection = Колекція
favorites-loading = Завантаження обраного
favorites-empty = Обране порожнє
favorites-failed = Обране не завантажилося
favorites-sign-in = Увійдіть, щоб побачити обране
favorites-empty-folders = Групи обраного не знайдено

# History
history-loading = Завантаження історії
history-empty = Історія порожня
history-failed = Історія не завантажилася
history-sign-in = Увійдіть, щоб побачити історію
history-remove-title = Видалити з історії?
history-remove-body = Це видалить запис з історії облікового запису та з цього пристрою.
history-remove = Видалити
history-remove-tooltip = Видалити з історії

# Notifications
notifications-loading = Завантаження сповіщень
notifications-empty = Немає сповіщень
notifications-failed = Сповіщення не завантажилися
notifications-sign-in = Увійдіть, щоб побачити сповіщення
notifications-unread = Ще не відкрито

# Account and Sign In
account-title = Обліковий запис
account-hdrezka = Обліковий запис HDRezka
account-hdrezka-desc = Синхронізація обраного, історії, сповіщень та преміум-якості.
account-profile = Профіль
account-not-signed-in = Вхід не виконано
account-not-signed-in-hint = Увійдіть, щоб синхронізувати обране, історію та сповіщення.
account-sign-in-row-hint = Увійдіть в обліковий запис HDRezka
account-sign-in = Увійти
account-sign-out = Вийти
account-sign-in-title = Вхід до HDRezka
account-sign-in-desc = Увійдіть в обліковий запис HDRezka, щоб синхронізувати обране та історію.
account-username = Логін або електронна пошта
account-password = Пароль
account-enter-credentials = Введіть логін і пароль
account-sign-in-stopped = Вхід несподівано перервався
account-signed-in-as = Ви увійшли як { $user }
account-session-only-title = Вхід виконано лише для цього сеансу
account-session-only-body = Системне сховище ключів недоступне, тому сеанс не вдасться зберегти. Під час наступного запуску Movo доведеться увійти знову.
account-sign-out-title = Вийти з облікового запису?
account-sign-out-body = Локальні дані сеансу буде видалено з цього пристрою.
account-sign-out-stopped = Вихід несподівано перервався
account-sign-out-secret-kept = Вихід виконано, але збережений сеанс не видалено
account-premium-days =
    { $days ->
        [one] Преміум: { $days } день
        [few] Преміум: { $days } дні
       *[other] Преміум: { $days } днів
    }
account-vip = VIP / Преміум
account-standard = Стандартний

# Settings
settings-title = Налаштування
settings-tab-general = Загальні
settings-tab-playback = Перегляд
settings-tab-listings = Списки
settings-appearance = Оформлення
settings-theme = Тема
settings-theme-system = Системна
settings-theme-light = Світла
settings-theme-dark = Темна
settings-initial-screen = Початковий екран
settings-playback-desc = Відео відтворюється у вбудованому програвачі за замовчуванням або у вибраному зовнішньому програвачі.
settings-default-quality = Типова якість
settings-ask-quality = Питати якість перед відтворенням
settings-ask-quality-hint = Показувати вибір якості під час кожного запуску
settings-auto-next = Автоперехід до наступної серії
settings-auto-next-hint = Продовжувати з наступної серії після завершення
settings-sort-voices = Сортувати озвучення за рейтингом
settings-sort-voices-hint = Спочатку показувати озвучення з найвищим рейтингом провайдера
settings-player = Програвач
settings-player-command = Команда програвача
settings-player-builtin = Вбудований
settings-player-mpv = mpv
settings-player-vlc = VLC
settings-player-ask = Запитувати щоразу
settings-player-default = Системний за замовчуванням
settings-player-custom = Власна команда
settings-player-missing = { $command } не знайдено в системі
settings-player-builtin-hint = Відтворення всередині Movo зі збереженням прогресу, субтитрами, зміною якості, мініпрогравачем і окремим вікном
settings-player-ask-hint = Обрана програма не отримує заголовки, тому відтворення може бути відхилено
settings-player-default-hint = Системний обробник не отримує заголовки, тому відтворення може бути відхилено
settings-player-mpv-hint = Прогрес відстежується у вбудованому програвачі та mpv
settings-listings = Списки
settings-listings-desc = Фільми й серіали прихованих країн не потрапляють на головну, до каталогу та пошуку.
settings-hidden-countries = Приховані країни
settings-hidden-none = Немає
settings-hidden-count =
    { $count ->
        [one] Приховано { $count } країну
        [few] Приховано { $count } країни
       *[other] Приховано { $count } країн
    }
settings-country-search = Пошук країн…
settings-country-clear = Очистити всі
settings-cache = Кеш
settings-clear-cache = Очистити кеш зображень
settings-clear-cache-hint = Видаляє збережені обкладинки й постери з диска
settings-cleared = Очищено

# Playback launcher and mpv
play-sign-in = Увійдіть, щоб дивитися
play-voice-missing = Озвучення { $id } не знайдено
play-no-streams = Для вибраного озвучення немає доступних потоків.
play-no-url = Провайдер не повернув потік для цієї якості.
play-history-stopped = Завантаження локальної історії несподівано перервалося
play-mpv-stopped = Запуск mpv несподівано перервався
play-vlc-stopped = Запуск VLC несподівано перервався
play-custom-stopped = Запуск програвача несподівано перервався
play-start-failed = Не вдалося запустити { $command }: { $error }
play-no-runtime-dir = mpv відкрито, але каталог виконання XDG недоступний; прогрес не відстежується.
play-vlc-untracked = VLC не повідомляє прогрес; позиція відновлення не оновлюється.
play-custom-untracked = Цей програвач не повідомляє прогрес; позиція відновлення не оновлюється.
play-system-untracked = Відкрито системним програвачем; вкажіть mpv у налаштуваннях, щоб зберігати прогрес.
play-choose-app = Відкрити потік за допомогою
play-no-app-title = Застосунок не знайдено
play-no-app-body = Жоден застосунок у системі не може відкрити цей тип потоку.
play-open-failed = Жодна програма не змогла відкрити потік
play-choose-quality = Вибір якості
play-mpv-no-ipc = mpv відкрито, але з’єднання з історією не встановлено.
play-mpv-no-track = mpv відкрито, але відстеження прогресу не запущено.
play-mpv-failed = mpv не вдалося відтворити потік: { $error }
play-unknown-error = невідома помилка
play-save-stopped = Збереження прогресу несподівано перервалося

# Built-in player
player-loading = Відкриття потоку…
player-failed-title = Не вдалося почати відтворення
player-failed-short = Помилка відтворення
player-open-external = Відкрити у зовнішньому програвачі
player-previous-episode = Попередня серія
player-next-episode = Наступна серія
player-minimize = Згорнути в мініпрогравач
player-expand = Розгорнути програвач
player-detach = Відкріпити в окреме вікно
player-attach = Повернути до головного вікна
player-fullscreen = На весь екран
player-exit-fullscreen = Вийти з повноекранного режиму
player-play = Відтворити
player-pause = Пауза
player-subtitles-track = Субтитри
