# Electron: основной процесс, окна и обновления

## Основание и обозначения

Статический разбор `electron/src/app` и `electron/src/core`; исследуемый JavaScript и нативные библиотеки не запускались. Число `1.0.171` — обозначение оболочки из задания, а не независимо восстановленная версия исполняемого файла. `44.9.3` — версия **devDependency** Electron в app/package.json:22 (`../src/app/package.json#L22`) и core/package.json:31 (`../src/core/package.json#L31`), не доказательство версии реально запущенного runtime.

Ссылки указывают на неизменённые исходные файлы; `модуль N` — ключ таблицы `__webpack_modules__` конкретного bundle. Многие модули целиком находятся на одной исходной строке: например, core-модули ниже на строке 27. Номера строк временно отформатированных копий намеренно не используются. У entry-кода вне таблицы id отсутствует, это явно помечается как `entry`.

## Цепочка запуска

| Этап | Подтверждённая операция | Источник |
|---|---|---|
| Вход | Оба package объявляют `main: bundle.js`; bootstrap и core — отдельные пакеты | app/package.json:5 (`../src/app/package.json#L5`), core/package.json:5 (`../src/core/package.json#L5`), id неприменим |
| Bootstrap | Сначала GPU-настройки, ожидание `app.whenReady`, меню, затем `65197.update(startMinimized, done, show)` | app/bundle.js:10 (`../src/app/bundle.js#L10`), модуль **67603** |
| Подготовка updater | Если `disableUpdater` выключен и `tryInitUpdater` успешен, подключает updater; иначе регистрирует локальные пути модулей | app/bundle.js:1 (`../src/app/bundle.js#L1`), модуль **65197** |
| Загрузка core | Callback `APP_SHOULD_LAUNCH` вызывает `requireNative("discord_desktop_core")`, затем `core.startup(...)` с зависимостями bootstrap | app/bundle.js:10 (`../src/app/bundle.js#L10`), модуль **67603** |
| Инициализация core | `35836.startup` передаёт зависимости в `65531`, инициализирует константы и features, подменяет GPU backend, внедряет updater/settings/window backend, создаёт mainScreen | core/bundle.js:27 (`../src/core/bundle.js#L27`), модули **35836**, **1188**, **21839**, **48758**; core/bundle.js:1 (`../src/core/bundle.js#L1`), **65531** |
| Показ | Отдельный callback `APP_SHOULD_SHOW` вызывает `setMainWindowVisible(!startMinimized, startInactive)` | app/bundle.js:10 (`../src/app/bundle.js#L10`), модуль **67603** |
| Deep links | URL из аргументов сохраняется до появления core; `open-url`, `second-instance`, macOS `continue-activity` передаются в `core.handleOpenUrl` | app/bundle.js:10 (`../src/app/bundle.js#L10`), модуль **67603** |
| Повторный экземпляр | В core `second-instance` показывает и фокусирует mainWindow, кроме uninstall/multi-instance ветвей | core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **70527** |

Зависимости внедряются через JS-объекты: core не обязан самостоятельно создавать updater. Это существенно для совместимого разделения host/core: метод `startup` принимает уже созданные `Constants`, `GPUSettings`, `appSettings`, `autoStart`, `buildInfo`, `logger`, `paths`, `splashScreen`, `updater` (app/bundle.js:10 (`../src/app/bundle.js#L10`), модуль **67603**; core/bundle.js:1 (`../src/core/bundle.js#L1`), **65531**). Исключённые из исследования подсистемы не описываются.

## Основное окно и адрес веб-приложения

| Свойство | Значение / поведение | Источник |
|---|---|---|
| Endpoint | Приоритет `DISCORD_WEBAPP_ENDPOINT`, затем настройка `WEBAPP_ENDPOINT`; stable выбирает `discord.com` или старый `discordapp.com` по состоянию миграции; development использует canary, прочие каналы — поддомен release channel | core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **70527** |
| Путь | `WEBAPP_PATH` из settings либо APP/CONFERENCE_MODE path; добавляется временной query. Итоговый URL передаётся `mainWindow.loadURL` | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527**; core/bundle.js:1 (`../src/core/bundle.js#L1`), **67041** |
| Геометрия | Начальная 1280×720; minimum 940×500, настройки могут переопределить; сохранённые bounds имеют приоритет | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| Оформление | `frame:false`, `resizable:true`, `transparent:false`; macOS hidden title bar и позиция traffic lights; Linux icon рядом с executable | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| Runtime webPreferences | `nodeIntegration:false`, `contextIsolation:true`, `sandbox:false`, `spellcheck:true`, preload `mainScreenPreload.js` | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| DevTools | Вне stable разрешены; stable зависит от явной настройки в исходнике | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527**, **35836** |
| Закрытие macOS | Отменяет закрытие, выходит из fullscreen либо скрывает приложение | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| Закрытие Windows/Linux | Сохраняет конфигурацию; `MINIMIZE_TO_TRAY` по умолчанию true скрывает окно и отменяет закрытие; иначе `app.quit()` | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| Оконный API | Backend выбирает mainWindow при пустом key, иначе popout по key; `maximize` переключает maximize/unmaximize; `focus` вызывает show и снимает skipTaskbar | core/bundle.js:27 (`../src/core/bundle.js#L27`), **35836**, **48758** |

## Типы вторичных поверхностей

| Поверхность | Устройство | Источник |
|---|---|---|
| Splash | Отдельный frameless/non-resizable BrowserWindow, изначально скрыт; локальный `file: .../splash/index.html`, preload `splashScreenPreload.js`, те же `nodeIntegration:false/contextIsolation:true/sandbox:false` | app/bundle.js:12 (`../src/app/bundle.js#L12`), модуль **55754** |
| Popout | Реестр keyed окон, `openOrFocusWindow`, `setupPopout`, `closePopouts`; core внедряет доступ к этим окнам в оконный backend | core/bundle.js:27 (`../src/core/bundle.js#L27`), модули **22230**, **35836** |
| Frame view | `WebContentsView` добавляется в contentView окна; собственный shell/preload, управление layout, видимостью, фокусом и сообщениями | core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **87468** |
| Вложенный frame | `frameViewPreload` создаёт iframe; получает `src`, `sandbox`, `allow`, `referrerPolicy`, `csp`, `colorScheme` из ответа SHELL_READY | core/frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), модуль **8943** |

Frame view имеет собственный маршрут `FRAME_VIEW_*` → main → `FRAME_VIEW_SHELL_*`. Main проверяет владельца, main frame и webapp origin; shell передаёт сообщения только от своего iframe и пересылает `data` вместе с `origin`. Это описание локальных границ компонентов, а не вывод о защите всего приложения (core/bundle.js:27 (`../src/core/bundle.js#L27`), модуль **87468**; core/frameViewPreload.js:1 (`../src/core/frameViewPreload.js#L1`), **8943**).

## Updater: JS-адаптер и нативный backend

| Уровень | Подтверждённый контракт | Источник |
|---|---|---|
| Создание | `new Updater({release_channel, platform, repository_url, root_path, user_data_path})`; valid определяется наличием nativeUpdater | app/bundle.js:15 (`../src/app/bundle.js#L15`), модуль **98713** |
| Native addon | Загружает `updater.node` рядом с executable на Windows/Linux, в Resources на macOS. При `MODULE_NOT_FOUND` конструктор оставляет невалидный адаптер | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |
| Асинхронный wire | `nativeUpdater.command(JSON.stringify([requestId, detail]))`; JS хранит Promise и progress callback по requestId, response handler разбирает JSON | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |
| Синхронный wire | `command_blocking` с тем же JSON envelope; отсутствующий ответ — ошибка; sync parser распознаёт `Error` | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |
| Команды | `QueryCurrentVersions`, `Repair`, `CollectGarbage`, `SetManifests`, `InstallModule`, `UpdateToLatest`; отдельные операции macOS host/launcher | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |
| Настройки update | `skip_host_delta`, `skip_module_delta`, `skip_all_module_delta`, `allow_optional_updates`; `allow_interleaved_install_progress:true` | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |
| Commit модулей | `commitModules` получает current versions и обновляет committed sets/maps; `NATIVE_MODULES_INSTALL` делает `installModule(name)` → `commitModules({})` | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188** |
| Запуск с splash | При наличии updater splash вызывает update loop; без него планирует запуск main через nextTick | app/bundle.js:12 (`../src/app/bundle.js#L12`), **55754** |
| Обновление из main | Меню и `CHECK_FOR_UPDATES` направлены в `checkForUpdatesWithUpdater`; `QUIT_AND_INSTALL` — отдельный обработчик; состояние отправляется веб-окну | core/bundle.js:27 (`../src/core/bundle.js#L27`), **70527** |
| Перезапуск | `quitAndInstallUpdates` различает host update и текущий host; для macOS существует launcher path/bundle reply и `app.relaunch` | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713** |

Splash принимает `DISCORD_SPLASH_UPDATE_STATE` и отображает `checking-for-updates`, `downloading-updates`, `installing-updates`, `update-failure`, `launching`. Модуль **73729** агрегирует задачи Host/Module Download/Install; прогресс монотонен, при известных размерах взвешен по package size. Это UI-модель задач, не восстановление формата update manifest (app/splashScreenPreload.js:1 (`../src/app/splashScreenPreload.js#L1`), **73729**; app/splashScreenPreload.js:13 (`../src/app/splashScreenPreload.js#L13`), `entry`).

## Границы установленного

| Вопрос | Статус |
|---|---|
| Реальная загрузка remote webapp и updater | Не проверялась; установлены вызовы и ветви в исходниках, не их выполнение |
| Внутренности updater.node, формат delta, серверный manifest | Не представлены в прочитанных JS; контракт JS→native подтверждён, реализация неизвестна |
| Совпадение версии web и shell | Не доказано: web содержит дополнительные bridge-ветви; см. [preload.md](preload.md) и [сравнение](../compare/electron-vs-phoenix-web.md) |
| Пользовательские settings/cache | Изучены только имена и операции в коде, реальные файлы пользователя не читались |
| Исключённые подсистемы | Опознавание, антиабьюз и телеметрия не документируются |
