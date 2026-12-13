# Electron IPC: реальные вызовы, обработчики и формы аргументов

## Как читать документ

Это статическая карта call sites `ipcRenderer`, `ipcMain` и `DiscordIPC`, а не runtime trace. Источник содержит Rspack/webpack-таблицы; в ссылках указан исходный файл, **id модуля** и исходная строка. В minified core большая часть прикладного кода находится на строке 27; id нужен для точного поиска внутри строки. Entry вне таблицы обозначен отдельно. Исключённые из исследования подсистемы и их каналы не описываются.

| Форма | Семантика | Источник |
|---|---|---|
| `invoke(channel, ...args)` / `ipcMain.handle` | Request/Promise response; ошибки handler отклоняют Promise | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), модуль **95347**, делегирование Electron invoke/handle |
| `sendSync(channel, ...args)` / `ipcMain.on` | Синхронный запрос, handler присваивает `event.returnValue` | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188** |
| `send(channel, ...args)` / `ipcMain.on` | Одностороннее сообщение; ответ может идти отдельным channel | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **49113** |
| `ipcRenderer.on` | Подписка renderer на main→renderer channel; это не запрос | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **26174** |
| Нормализация | `getDiscordIPCEvent` добавляет `DISCORD_`, если префикса ещё нет; main wrapper **55883** нормализует on/handle/reply/removeListener | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **47664**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **55883** |

Важно различать `DiscordNative.ipc` (**49113**) и внутренний `DiscordIPC` (**95347**). Первый проверяет отдельные send/invoke whitelist; второй — тонкая обёртка Electron для кода preload/main. Поэтому отсутствие канала в generic invoke whitelist не означает, что typed-метод preload не может его вызвать. Generic `on` убирает исходный Electron event и передаёт callback `null, ...payload` (mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **49113**; mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **95347**).

## Основные функциональные контракты

Во всех строках ниже подразумевается префикс `DISCORD_`. `key` выбирает popout; null/отсутствующий key обычно означает основное окно, но точный порядок аргументов задаёт конкретный handler.

| Канал / группа | Передача и результат | Источники |
|---|---|---|
| `NATIVE_MODULES_GET_PATHS` | sync и invoke; `{mainAppDirname, browserModulePaths}` | preload:46 (`../src/core/mainScreenPreload.js#L46`), **55835** → core:27 (`../src/core/bundle.js#L27`), **1188** |
| `NATIVE_MODULES_GET_HAS_NEW_UPDATER` | sync → boolean наличия updater | preload:46 (`../src/core/mainScreenPreload.js#L46`), **55835** → core:27 (`../src/core/bundle.js#L27`), **1188** |
| `NATIVE_MODULES_GET_MODULE_PATH` | sync `(name)` → committed path/null | preload:46 (`../src/core/mainScreenPreload.js#L46`), **55835** → core:27 (`../src/core/bundle.js#L27`), **1188** |
| `NATIVE_MODULES_INSTALL` | invoke `(name)` → installModule и commitModules; без updater resolved Promise | preload:46 (`../src/core/mainScreenPreload.js#L46`), **55835** → core:27 (`../src/core/bundle.js#L27`), **1188** |
| `APP_GET_RELEASE_CHANNEL_SYNC`, `APP_GET_HOST_VERSION_SYNC`, `APP_GET_BUILD_NUMBER`, `APP_GET_ARCH` | sendSync при инициализации app bridge; значения кэшируются | preload:1 (`../src/core/mainScreenPreload.js#L1`), **30440**; core:1 (`../src/core/bundle.js#L1`), **8875** |
| `APP_GET_MODULE_VERSIONS`, `APP_GET_PATH` | invoke; versions записываются в локальный объект; getPath имеет preload allowlist | preload:1 (`../src/core/mainScreenPreload.js#L1`), **30440**, **7673**; core:1 (`../src/core/bundle.js#L1`), **8875** |
| `APP_SET_BADGE_COUNT`, `APP_DOCK_*`, `APP_RELAUNCH` | invoke typed app методов; cancelBounce предварительно проверяет неотрицательный числовой id | preload:1 (`../src/core/mainScreenPreload.js#L1`), **30440**; core:1 (`../src/core/bundle.js#L1`), **8875** |
| `CLIPBOARD_WRITE_TEXT`, `WRITE_IMAGE`, `WRITE_FILE`, `COPY`, `CUT`, `PASTE` | invoke; copy(text) при пустом text вызывает COPY | preload:1 (`../src/core/mainScreenPreload.js#L1`), **92201** |
| `CLIPBOARD_READ_TEXT`, `CLIPBOARD_HAS_MIXED_CONTENT` | sendSync | preload:1 (`../src/core/mainScreenPreload.js#L1`), **92201** |
| `WINDOW_MINIMIZE/RESTORE/MAXIMIZE/FOCUS/BLUR/CLOSE` | invoke `(key)`; maximize переключает состояние; close основного окна на macOS скрывает приложение | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_SET_ALWAYS_ON_TOP` / `WINDOW_IS_ALWAYS_ON_TOP` | invoke `(key, enabled)` / `(key)` → boolean; отсутствующее окно для getter даёт false | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_SET_PROGRESS_BAR` | invoke `(key, progress)`; публичный метод принимает `(progress, key)` | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_SET_MINIMUM_SIZE`, `SET_BACKGROUND_THROTTLING`, `SET_FRAME_RATE` | invoke `(width,height)`, `(enabled)`, `(key,fps)`; последняя использует опциональный `setMaxFPS` | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_GET_NATIVE_HANDLE` / `GET_MEDIA_SOURCE_ID` | invoke `(key)`; handle возвращается десятичной строкой readInt32LE либо null; media source — id/null | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_SET_CONTENT_PROTCTION` | Имя содержит именно `PROTCTION`; invoke `(enabled)` для набора окон, публичная обёртка включена только Windows | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `WINDOW_SET_WINDOW_CONTENT_PROTECTION` | invoke `(key,enabled)`, per-window override объединяется с глобальным protection | preload:52 (`../src/core/mainScreenPreload.js#L52`), **27259** → core:27 (`../src/core/bundle.js#L27`), **48758** |
| `FRAME_VIEW_CREATE/DESTROY/SET_LAYOUT/POST_MESSAGE/INPUT/CAPTURE` | invoke keyed операций; данные и результат зависят от операции; main проверяет trusted owner/frame/origin | preload:46 (`../src/core/mainScreenPreload.js#L46`), **25655** → core:27 (`../src/core/bundle.js#L27`), **87468** |
| `FRAME_VIEW_MESSAGE/LOAD/CURSOR/FOCUS/EXIT/UNDER` | renderer subscriptions → callback façade | preload:46 (`../src/core/mainScreenPreload.js#L46`), **25655**; main **87468**, core:27 (`../src/core/bundle.js#L27`) |
| `FRAME_VIEW_SHELL_READY/LOAD/MESSAGE/EXIT/POINTER_OUTSIDE` | invoke из отдельного frame shell; READY возвращает iframe options, MESSAGE передаёт data/origin | frameViewPreload:1 (`../src/core/frameViewPreload.js#L1`), **8943** → core:27 (`../src/core/bundle.js#L27`), **87468** |
| `DESKTOP_CAPTURER_GET_SOURCES` | invoke `(options)` → desktop capture sources | preload:23 (`../src/core/mainScreenPreload.js#L23`), **90021** |
| `ACTIVITY_CAPTURE_STREAM_START/STOP/UPDATE`, `ACTIVITY_CAPTURE_IMAGE` | invoke `(options)`, `(captureId)`, `(captureId,options)`, `(options)` | preload:1 (`../src/core/mainScreenPreload.js#L1`), **33866** |
| `ACTIVITY_CAPTURE_CAN_CAPTURE_STREAM_SYNC` | sendSync, отдельная проверка возможности capture | preload:1 (`../src/core/mainScreenPreload.js#L1`), **33866** |
| `ACTIVITY_CAPTURE_STREAM_STOPPED/PAUSED` | subscriptions с payload `(captureId,reason)` / `(captureId,paused)` | preload:1 (`../src/core/mainScreenPreload.js#L1`), **33866** |
| `LOAD_CLIP/LOAD_CLIPS_DIRECTORY/DELETE_CLIP/MOVE_CLIP/UPDATE_CLIP_METADATA/RENDER_MONTAGE_RECIPE` | invoke typed file/clip operations | preload:1 (`../src/core/mainScreenPreload.js#L1`), **44492**; core:1 (`../src/core/bundle.js#L1`), **87495** |
| `SETTINGS_GET/GET_SYNC/SET` | async get `(name,defaultValue)`, sync get, async set `(name,value)`; set сохраняет только allowlisted names | preload:52 (`../src/core/mainScreenPreload.js#L52`), **966** → core:27 (`../src/core/bundle.js#L27`), **21839** |
| `USER_DATA_CACHE_GET/SAVE/DELETE` | GET invoke, SAVE send `(userData)`, DELETE send | preload:52 (`../src/core/mainScreenPreload.js#L52`), **93500** |
| `SAFE_STORAGE_IS_ENCRYPTION_AVAILABLE/ENCRYPT_STRING/DECRYPT_STRING` | sendSync, аргументы plainText/encrypted | preload:52 (`../src/core/mainScreenPreload.js#L52`), **21793** |
| `POWER_MONITOR_RESUME/SUSPEND/LOCK_SCREEN/UNLOCK_SCREEN` | renderer subscriptions, местный EventEmitter | preload:46 (`../src/core/mainScreenPreload.js#L46`), **26174** |
| `POWER_SAVE_BLOCKER_BLOCK_DISPLAY_SLEEP/UNBLOCK_DISPLAY_SLEEP/CLEANUP_DISPLAY_SLEEP` | invoke, unblock принимает blocker id | preload:46 (`../src/core/mainScreenPreload.js#L46`), **38177** |
| `SPELLCHECK_*` | dictionaries/locale/languages/learned words/replace через invoke, RESULT через subscription | preload:52 (`../src/core/mainScreenPreload.js#L52`), **84413** |
| `CHECK_FOR_UPDATES`, `QUIT_AND_INSTALL` | generic bridge send whitelist; main on запускает соответствующую update-ветвь | preload:46 (`../src/core/mainScreenPreload.js#L46`), **49113** → core:27 (`../src/core/bundle.js#L27`), **70527** |
| `CONSTANTS_GET` | invoke `("API_ENDPOINT")`, используется HTTP helper | preload:46 (`../src/core/mainScreenPreload.js#L46`), **22447** |

## Почему список констант не является списком поддерживаемых вызовов

### Точные аргументы frame и файловых вызовов

Во всех строках префикс `DISCORD_`. Направление запросов — renderer → main, возвращается Promise; конкретный тип результата не устанавливается одной preload-обёрткой. Main-обработчик frame-группы найден в модуле **87468** (core/bundle.js:27 (`../src/core/bundle.js#L27`)); для файловой группы — **87495** (core/bundle.js:1 (`../src/core/bundle.js#L1`)). Вложенные options/layout/input/metadata требуют отдельных схем.

| Канал | Аргументы по порядку / callback | Источник |
|---|---|---|
| FRAME_VIEW_CREATE | `(key, options)` | модуль 25655, preload:46 (`../src/core/mainScreenPreload.js#L46`) |
| FRAME_VIEW_DESTROY, FRAME_VIEW_ENTER | `(key)` | модуль 25655 |
| FRAME_VIEW_SET_LAYOUT | `(key, layout)` | модуль 25655 |
| FRAME_VIEW_POST_MESSAGE | `(key, message, targetOrigin)` | модуль 25655 |
| FRAME_VIEW_INPUT | `(key, input)` | модуль 25655 |
| FRAME_VIEW_CAPTURE | `(key, options)`; формат результата по preload неизвестен | модуль 25655 |
| FRAME_VIEW_SET_COLOR_SCHEME, FRAME_VIEW_SET_ON_TOP | `(key, colorScheme)` / `(key, onTop)` | модуль 25655 |
| FRAME_VIEW_MESSAGE | main → renderer, callback `(key, message, origin)` | модуль 25655 |
| FRAME_VIEW_LOAD, FRAME_VIEW_UNDER | main → renderer, callback `(key)` | модуль 25655 |
| FRAME_VIEW_CURSOR, FRAME_VIEW_FOCUS, FRAME_VIEW_EXIT | main → renderer, callback `(key, cursor)` / `(key, focused)` / `(key, reverse)` | модуль 25655 |
| LOAD_CLIP, LOAD_CLIPS_DIRECTORY, DELETE_CLIP | `(path)` | модуль 44492, preload:1 (`../src/core/mainScreenPreload.js#L1`) |
| MOVE_CLIP | `(sourcePath, destPath)` | модуль 44492 |
| UPDATE_CLIP_METADATA | `(filepath, metadata)` | модуль 44492 |
| RENDER_MONTAGE_RECIPE | `(recipeJson, outputPath, metadata)` | модуль 44492 |

Подписки frame возвращают функцию отписки, которая удаляет callback из локального EventEmitter; исходный Electron event наружу не передаётся (модуль 25655).

Enum **18503** содержит имена каналов, но не задаёт обязательность handler или правильный способ вызова. Например, GET_PATHS обслуживается одновременно sync `on` и async `handle`, GET_MODULE_PATH — sync `on`, INSTALL — async `handle` (core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **1188**). Это нельзя вывести из одного имени.

Смешанная фабрика web façade пропущена целиком (индекс (`../../web/modules/index.tsv`)). Не найденный здесь handler означает «не подтверждён данным извлечением», а не «операция невозможна во всех версиях».

## Границы каталога call sites

В таблице сгруппированы **реальные выражения вызовов**, не объявления enum. Строки с источником только в preload подтверждают вызов или подписку; реализация main в этих строках не установлена. Нельзя считать наличие вызова доказательством полноценного backend или успеха операции.

Каталог ограничен статически разрешимыми channel names в прямых вызовах IPC-обёрток. Он не разворачивает динамические `ev`, generic whitelist в вызовы, `webContentsSend` в подписки или произвольные alias функции. Исключённые каналы намеренно отфильтрованы. Это карта для навигации; функциональный смысл проверенных операций дан выше.
