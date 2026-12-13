# Нативные модули: загрузка и реальные вызовы

## Что именно доказывают источники

Чтение JS подтверждает имя загружаемого addon и вызываемые методы, но не реализацию `.node`, доступность на каждой платформе или фактическую установку. Здесь различаются **реальный call site**, **запись списка для premap**, **разрешённое имя** и **backend вне снимка**. Модульный id всегда относится к указанному файлу; одинаковое число в другом bundle не является глобальным идентификатором.

## Цепочка requireModule / ensureModule

| Шаг | Контракт | Источник |
|---|---|---|
| Разрешённые имена | Preload принимает `^discord_[a-z0-9_-]+$` или ровно `erlpack`; отдельно запрещает публичную загрузку `discord_premap` и `discord_sysimg` | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), модуль **55835** |
| Пути | Sync начальное `NATIVE_MODULES_GET_PATHS` возвращает `mainAppDirname`, `browserModulePaths`; preload удаляет пути с `electron.asar`, добавляет первые два `_nodeModulePaths(mainAppDirname)` | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188** |
| Require | `_resolveFilename(name, nativeModule, false)`, сравнение resolved/realpath с разрешёнными roots, затем `nativeModule.require(resolved)` | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **17323** |
| Hook | Перед require вызывается `runBeforeRequireModuleHook(name)` | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835**, **72483** |
| Установка | `ensureModule(name)` кэширует Promise `NATIVE_MODULES_INSTALL`; при rejection очищает запись, после успеха обновляет пути асинхронным GET_PATHS | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835** |
| Main установка | При наличии updater: `installModule(name)` → `commitModules({})`; без updater: resolved Promise без установки | core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188** |
| Committed path | `getModulePath(name)` синхронно спрашивает main; main читает `updater.committedModulePaths.get(name) ?? null` | core/mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188** |

Из `ensureModule` нельзя выводить успешную загрузку addon: при отсутствии updater main возвращает Promise.resolve. Защита разрешения имени в `requireModule` и ограничение путей в **17323** — разные проверки. Проверка regex не перечисляет полный установленный набор модулей (mainScreenPreload.js:46 (`../src/core/mainScreenPreload.js#L46`), **55835**, **17323**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **1188**).

## Подтверждённые addon и потребители

| Модуль | Подтверждённый потребитель и методы | Предел доказательства / источник |
|---|---|---|
| `discord_voice` | Присутствует в списке premap; web call site из смешанной фабрики исключён, ABI не установлен | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), модуль **30820** |
| `discord_krisp` | `getNcModelFilename`, `setNcModel`, опциональный `setSuppressionLevel`; ошибки подавляются, getter возвращает Promise.resolve(null) | web/modules/.../217284.js:9 (`../../web/modules/web.7313b47fcaa51471/217284.js#L9`), модуль **217284** |
| `discord_dispatch`, `discord_modules` | Порядок загрузки и вызовы core не установлены: смешанные вызывающие фабрики пропущены целиком | индекс пропусков (`../../web/modules/index.tsv`) |
| `discord_zstd` | Присутствует в разрешённом списке premap targets оболочки; выбор compression для web Gateway неизвестен, транспортные фабрики пропущены целиком | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), модуль **30820**; [границы web-исследования](../web/gateway.md#транспорт-что-удалось-установить) |
| `discord_erlpack`, `erlpack` | Локальный RPC WebSocket пробует первый addon, затем второй; для ETF вызывает `pack/unpack`, для JSON — JSON.stringify/parse | web/modules/.../33006.js:22 (`../../web/modules/web.7313b47fcaa51471/33006.js#L22`), **33006**; pack строка 83 (`../../web/modules/web.7313b47fcaa51471/33006.js#L83`), unpack 203 (`../../web/modules/web.7313b47fcaa51471/33006.js#L203`) |
| `discord_rpc` / `RPCIPC` | `net.createConnection`, `net.createServer`, `getAvailableSocket`; локальный framed RPC | web/modules/.../998921.js:14 (`../../web/modules/web.7313b47fcaa51471/998921.js#L14`), **998921** |
| `discord_rpc` / `RPCWebSocket` | `http.createServer`, `new ws.Server`, loopback listen; HTTP/WS RPC | web/modules/.../33006.js:29 (`../../web/modules/web.7313b47fcaa51471/33006.js#L29`), **33006**, также 111 (`../../web/modules/web.7313b47fcaa51471/33006.js#L111`) |
| `discord_cloudsync` | Присутствует в списке premap; конкретные exports не установлены | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), модуль **30820** |
| `discord_utils` | Main содержит external require | core/bundle.js:32 (`../src/core/bundle.js#L32`), модуль **44928** |
| `discord_game_utils` | ensureModule → requireModule в разрешённом web-потребителе | модуль 306044 (`../../web/modules/web.7313b47fcaa51471/306044.js#L31`) |
| `discord_spellcheck` | ensureModule → requireModule, чтение export `cld` | web/modules/.../334604.js:53 (`../../web/modules/web.7313b47fcaa51471/334604.js#L53`), **334604** |
| `discord_clips` | Web ensureModule → requireModule; main отдельно разрешает путь к executable `discord_clips[.exe]` для render recipe | web/modules/.../160759.js:190 (`../../web/modules/web.7313b47fcaa51471/160759.js#L190`), **160759**; core/bundle.js:1 (`../src/core/bundle.js#L1`), **87495** |
| `discord_overlay2` | Web ensureModule и requireModule в загрузчике overlay | web/modules/.../899699.js:25 (`../../web/modules/web.7313b47fcaa51471/899699.js#L25`), **899699** |
| `discord_desktop_overlay` | Web ensureModule → requireModule; main получает committed path для собственного backend | web/modules/.../244055.js:89 (`../../web/modules/web.7313b47fcaa51471/244055.js#L89`), **244055**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **59472** |
| `discord_notifications` | Main external require и platform backend с fallback path | core/bundle.js:32 (`../src/core/bundle.js#L32`), **25385**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **65260** |
| `discord_intents` | Main получает committed path либо moduleDataPath fallback, подключает backend | core/bundle.js:27 (`../src/core/bundle.js#L27`), **55719** |
| `discord_webauthn` | Web ensureModule через native bridge; main получает path backend | web/modules/.../402002.js:27 (`../../web/modules/web.7313b47fcaa51471/402002.js#L27`), **402002**; core/bundle.js:27 (`../src/core/bundle.js#L27`), **38724** |
| `discord_sysimg` | Preload-only lazy install/load, capabilities и conversion; публичный require запрещён | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **87311**; 46 (`../src/core/mainScreenPreload.js#L46`), **55835** |
| `discord_premap` | Preload-only Windows path, `premapModules(targets)` и hook `dequeuePremap(path)` | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), **30820**; 46 (`../src/core/mainScreenPreload.js#L46`), **55835** |
| `discord_media` | Присутствует в premap target list; exports и web façade не установлены | core/mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), модуль **30820** |
| `updater.node` | Прямой require, `new Updater`, `command`, `command_blocking`, `destroy` | app/bundle.js:15 (`../src/app/bundle.js#L15`), **98713**; не проходит публичный requireModule |

## Premap не равен установке

Premap включается только при Windows и аргументе `--enable-native-premap`. Target list: `discord_voice`, `discord_zstd`, `discord_cloudsync`, `discord_media`; используются лишь доступные committed paths. При отсутствии paths или addon сохраняется startupError. Список не доказывает, что все четыре addon установлены, и не является перечнем всех addon приложения (mainScreenPreload.js:52 (`../src/core/mainScreenPreload.js#L52`), модуль **30820**).

## RPC — отдельный локальный протокол

| Характеристика | Подтверждение | Источник |
|---|---|---|
| RPCIPC frame | 8-byte header: int32 little-endian opcode и длина UTF-8 JSON, затем JSON bytes | 998921.js:56 (`../../web/modules/web.7313b47fcaa51471/998921.js#L56`), модуль **998921** |
| RPCIPC opcodes | HANDSHAKE=0, FRAME=1, CLOSE=2, PING=3, PONG=4 | 998921.js:16 (`../../web/modules/web.7313b47fcaa51471/998921.js#L16`), **998921** |
| RPCIPC буфер | MAX_BUFFER_SIZE=5 MiB; frame size ограничен 3 MiB | 998921.js:70 (`../../web/modules/web.7313b47fcaa51471/998921.js#L70`), 126 (`../../web/modules/web.7313b47fcaa51471/998921.js#L126`), **998921** |
| WS/HTTP listen | `127.0.0.1`, порт выбирается по импортированным base/count; HTTP path `/rpc`; WS encoding json/etf, HTTP json | 33006.js:36 (`../../web/modules/web.7313b47fcaa51471/33006.js#L36`), 74 (`../../web/modules/web.7313b47fcaa51471/33006.js#L74`), 128 (`../../web/modules/web.7313b47fcaa51471/33006.js#L128`), **33006** |

Этот RPCIPC не равен Electron IPC: первый обслуживает локальные socket-клиенты через `discord_rpc`, второй — `ipcRenderer/ipcMain` и каналы `DISCORD_*` (998921.js:14 (`../../web/modules/web.7313b47fcaa51471/998921.js#L14`), **998921**; core/mainScreenPreload.js:1 (`../src/core/mainScreenPreload.js#L1`), **95347**).

## Неизвестное и отсутствующее

В предоставленном дереве `electron/src` нет самих addon `.node`: доступны JS-обёртки, package manifests и assets; это утверждение о составе **данного дерева**, не об установленном приложении. ABI `discord_voice`, реализация Krisp, dispatch и zstd, версии addon, поддержка ОС и успешность установки не установлены. Erlpack-call sites локального RPC доказывают возможность соответствующей ветви, а не обязательный ETF во всех соединениях (33006.js:22 (`../../web/modules/web.7313b47fcaa51471/33006.js#L22`), модуль **33006**). Использование erlpack или native zstd именно в Gateway неизвестно: смешанные транспортные фабрики исключены целиком ([web/docs/gateway.md:9](../web/gateway.md#транспорт-что-удалось-установить)).
