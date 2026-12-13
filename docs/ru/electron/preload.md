# Preload и мост DiscordNative

## Публикация моста

Главный preload проверяет `process.isMainFrame`; при false бросает исключение. Для окна без opener создаёт объект `DiscordNative`, публикует его через `contextBridge.exposeInMainWorld("DiscordNative", ...)`, а после process `loaded` кладёт тот же объект в `global.DiscordNative`. Этот код находится **в entry, без webpack id**: core/mainScreenPreload.js:552 (`../src/core/mainScreenPreload.js#L552`). WebPreferences основного окна подтверждены независимо в core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **70527**: `contextIsolation:true`, `nodeIntegration:false`, `sandbox:false`.

Для окна с opener главная ветка создания моста не выполняется: обработчики load/beforeunload регистрируют/удаляют окно в `window.opener.popouts` по window.name. Это условная ветвь исходника, не доказательство того, какие popout действительно получают opener в runtime (core/mainScreenPreload.js:552 (`../src/core/mainScreenPreload.js#L552`), `entry`; core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **22230**).

## Функциональные поверхности главного моста

Таблица описывает функциональную часть объекта; исключённые из исследования подсистемы намеренно не перечислены. Наличие метода означает экспорт preload, а не доступность его платформенного backend.

| Поле DiscordNative | Доступная функциональность | Реализация и источник |
|---|---|---|
| `nativeModules` | `requireModule`, `ensureModule`, `getModulePath`, `hasUpdater` | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), модуль **55835**; подробности [native-modules.md](native-modules.md) |
| `app` | version/release/build/arch, module versions, пути, badge/dock, relaunch, системные языки и направление UI, состояние open-on-start | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **30440** |
| `clipboard` | copy/cut/paste, text/image/file, sync read и hasMixedContent | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **92201** |
| `ipc` | `send`, `invoke` с отдельными whitelist; `on` с нормализацией префикса и удалением Electron event из callback | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **49113** |
| `gpuSettings` | Аппаратное ускорение и Chromium switches через IPC | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **83024** |
| `window` | minimize/restore/maximize/focus/blur/close/fullscreen, always-on-top, native handle, media source, PiP, background throttling, minimum size, frame rate, content protection | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **27259** |
| `powerMonitor` | resume/suspend/lock-screen/unlock-screen и system idle time | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **26174** |
| `powerSaveBlocker` | block/unblock/cleanup display sleep | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **38177** |
| `ntpClock` | start, now, offset, sync info, onSync | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **72527** |
| `spellCheck` | dictionaries, locale, languages, learned words, replaceMisspelling, результаты | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **84413** |
| `desktopCapture` | `getDesktopCaptureSources(options)` через invoke | mainScreenPreload.js:23 (`../src/core/mainScreenPreload.js#L23`), **90021** |
| `activityCapture` | captureStream/canCaptureStream/stop/update, captureImage, callbacks stopped/paused с unsubscribe | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **33866** |
| `fileManager` | Диалоги, module/cache paths, файловые операции и сохранение медиа; часть кода работает непосредственно с Node fs | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **7958** |
| `clips` | load/loadDirectory/delete/move/updateMetadata/renderMontageRecipe; преобразование пути в URL custom clip protocol | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **44492** |
| `frameView` | create/destroy/layout/postMessage, события, input/capture, enter, colorScheme, onTop/onUnder | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **25655** |
| `frameDebugger` | attach/runBatch/detach/input и уведомление detach | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **39185** |
| `http` | `getAPIEndpoint`, callback-обёртка `makeChunkedRequest` | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **22447** |
| `accessibility` | `isAccessibilitySupportEnabled()` через invoke | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **65855** |
| `features` | Получение браузерных features | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **25660** |
| `settings` | async get/set, sync getSync; проверка set allowlist и в preload, и main | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **966**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **21839** |
| `userDataCache` | getCached, cacheUserData, deleteCache | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **93500** |
| `safeStorage` | sync isEncryptionAvailable/encryptString/decryptString | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **21793** |
| `hardware` | getDisplayCount | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **42207** |
| `thumbar` | Windows taskbar buttons и callback click | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **70328** |
| `sysimg` | capabilities, canConvertHeic/Jxr, backend name, convertBytes; addon скрыт за preload API | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **87311** |
| `webAuthn` | register/authenticate и сигналы accepted credentials/current user/unknown credential; ответ с известным кодом преобразуется в DOMException | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **41769** |

Связь полей объекта с id импортов находится в mainScreenPreload.js:552 (`../src/core/mainScreenPreload.js#L552`), `entry`; конкретная реализация каждого поля — по id в таблице. Это различает API моста и реализацию native addon: например, `DiscordNative.http` — Node HTTP helper, а не весь REST-стек веб-приложения (**22447**).

## Контракты, где легко ошибиться

| API | Наблюдаемая семантика | Источник |
|---|---|---|
| `window.maximize(key)` | Переключает maximize/unmaximize, не гарантирует максимизированное состояние | core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **48758** |
| `window.setZoomFactor(factor)` | Использует `webFrame.setZoomFactor(factor / 100)`, то есть принимает процентную величину | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **27259** |
| `window.setProgressBar(progress, key)` | IPC аргументы идут `key ?? null, progress`, порядок отличается от публичного метода | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **27259** |
| `window.getNativeHandle(key)` | Main возвращает `handle.readInt32LE().toString(10)` либо null; это не обещание полноценного указателя любого размера | core/bundle.js:27 (`../src/core/bundle.js#L27`), **48758** |
| `supportsContentProtection()` | В данной preload-обёртке true только на Windows | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **27259** |
| `app.getModuleVersions()` | Возвращает локальный объект, который заполняется после async IPC при загрузке preload | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **30440** |
| `app.getPath(name)` | Preload проверяет допустимые app path names, затем invoke; исследование не вызывало метод | mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **7673** |
| `safeStorage` | IPC синхронный; наличие экспортов не доказывает, что шифрование доступно на данной ОС | mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **21793** |
| `nativeModules.ensureModule` | Ожидает install и обновляет require paths; не возвращает exports модуля | mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835** |

## HTTP helper

`makeChunkedRequest(route, chunks, options, callback)` читает `method`, `chunkInterval`, `token`, `contentType`; получает API endpoint через `DISCORD_CONSTANTS_GET`, строит URL с host/protocol endpoint, устанавливает authorization, content type и Content-Length для `chunks.join("")`. Далее последовательно `req.write` с интервалом и `req.end`. Ответ — `{status: res.statusCode, body: responseData}`, body остаётся UTF-8 строкой; ошибки идут в callback первым аргументом (mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), модуль **22447**). По этому helper нельзя восстановить все REST routes или считать его единственным HTTP-транспортом.

## Frame-view preload и splash preload

| Preload | Вход / выход | Источник |
|---|---|---|
| Frame shell ready | invoke `FRAME_VIEW_SHELL_READY` → options iframe | frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), модуль **8943** |
| Frame layout | Получает SHELL_LAYOUT, применяет zoom, округляет границы под devicePixelRatio, добавляет overscan `2/devicePixelRatio` | frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), **8943** |
| Frame messaging | SHELL_POST_MESSAGE → iframe.postMessage; message от своего iframe → SHELL_MESSAGE(data, origin) | frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), **8943** |
| Frame focus/input | Sentinels передают фокус через SHELL_EXIT; мышь вне iframe → SHELL_POINTER_OUTSIDE; load → SHELL_LOAD | frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), **8943** |
| Splash DOM | После DOMContentLoaded отправляет `DISCORD_SPLASH_SCREEN_READY`; получает `DISCORD_SPLASH_UPDATE_STATE`, перерисовывает status/progress | app/splashScreenPreload.js:13 (`../src/app/splashScreenPreload.js#L13`), `entry` |
| Splash progress | Агрегация HostDownload/ModuleDownload/HostInstall/ModuleInstall, этапы и статусы | app/splashScreenPreload.js:1 (`../src/app/splashScreenPreload.js#L1`), модуль **73729** |

Главный `DiscordNative` не публикуется самим frameViewPreload: в нём entry запускает модуль **8943**, который создаёт iframe и маршрутизирует события (frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`)). Это установленное отличие **этих файлов**, не утверждение об отсутствии иных глобальных объектов Electron.

## Web-адаптер и несовпадение версий

Смешанная веб-фабрика моста пропущена целиком. Устройство web façade и его кэширование здесь не устанавливаются; документ описывает только разрешённые preload/main-модули и отдельно разрешённые потребители (индекс пропусков (`../../web/modules/index.tsv`)).

Для совместимости нужны найденный вызов, whitelist и main-handler соответствующей версии; наличие общего enum недостаточно (mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **49113**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **55883**).

Неизвестны реальные feature gates сервера, установленный набор addon, успешность IPC и поведение native implementations; это исследование не запускало приложение.
