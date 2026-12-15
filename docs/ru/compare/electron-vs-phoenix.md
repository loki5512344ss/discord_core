# Electron (Discord 1.0.171, stable) и Phoenix (2.0.101321)

Источник: `app.asar` и `core.asar` Electron-клиента из Nix store, строки Phoenix (`phx.strings`). Данные пользователя (`~/.config/discord`) не читались.

## Устройство
| | Electron 1.0.171 | Phoenix 2.0.101321 |
|---|---|---|
| Оболочка | Electron, JS: `app.asar` 4 МБ, `core.asar` 2 МБ | один бинарник Rust ~416 МБ (GPUI) |
| Интерфейс | веб-клиент, грузится с `discord.com` при запуске | нативный, на диске (~5600 исходных файлов, 1007 крейтов) |
| Нативные модули | `discord_voice`, `discord_krisp`, `discord_dispatch`, `discord_erlpack`, `discord_zstd`, `discord_rpc`, `discord_game_utils`, `discord_ndi`, `discord_cloudsync`, `discord_spellcheck` | `libdiscord_media_core.so`, `discord_media`, `video-codec-probe`, `discord-openh264-helper`, модели Krisp `.kef` |
| Встроенный Chromium | Electron | CEF (`discord_cef-0`), для веб-вставок |
| Обновления | `updates.discord.com`, `disableUpdater: true` в Nix-сборке | `updates.discord.com`, `dl.discordapp.net`, крейт `discord-desktop-updater` |

## Адреса
- В оболочке Electron всего ~30 хостов: `discord.com`, `canary.discord.com`, `discordapp.com`, `cdn.discordapp.com`, `updates.discord.com`, `o447951.ingest.sentry.io` и вспомогательные Sentry.
- В Phoenix ~270 хостов, потому что интерфейс внутри: `gateway.discord.gg`, `remote-auth-gateway.discord.gg`, `latency.discord.media`, `router.discordapp.net`, `media.discordapp.net`, `images-ext-1.discordapp.net`, `discord.gift`, `discord.gg`, платежи (Stripe, PayPal), интеграции (Spotify, Twitch, Steam, Xbox, YouTube, Reddit). Разность строк двух упаковок не доказывает разность поддерживаемых сервисов: `gateway.discord.gg` есть и в Electron ASAR в списке warmup domains (проверка ниже).
- Служебные и тестовые адреса в Phoenix: `staging.discord.co`, `staging-gateway.discord.co`, `staging-media.discord.co`, `router-stg.discordapp.net`, `datadog.discord.tools` (в строках найден путь `/apm/traces`), `design.discord.tools`, `support-dev.discord.com`, `discordappcom.cloudflareaccess.com`.
- Заглушки `*.libdiscord.invalid` (`upload`, `provisional-avatar`, `shop-asset-preview`) работают как внутренние имена, не реальные адреса.
- Захардкоженных адресов серверов (IPv4) ни там, ни там не найдено: совпадения в строках это номера версий и идентификаторы OID.

## Сбор данных (только что видно по строкам)
- Electron: Sentry (`o447951.ingest.sentry.io`), в `build_info.json` указаны `sentryRelease`, `sentryDist`.
- Phoenix: свой крэш-обработчик (`discord-desktop-crash-handler`, крейт `crash-reporter`, 56 упоминаний `minidump`), строка Datadog APM; упоминаний Sentry-хоста нет.
- Какие данные и куда реально уходят в Phoenix, статически не установлено: нужен перехват трафика.

## Не сделано
- Пункт #17 **закрыт (отрицательный результат)** для двух проверенных ASAR Electron 1.0.171: исчерпывающий листинг (9 + 5 файлов, SHA-256 архивов и всех 14 entries зафиксированы) содержит только 5 shell JS, renderer грузится удалённо через `loadURL(URL_TO_LOAD)` на `https://discord.com/app`. Это не вывод обо всех сборках и пользовательских кэшах. Публичная desktop-ветка web JS статически сравнена ниже.
- Пункт #18 **закрыт для локальной ASAR-поверхности (отрицательный результат)**: все Discord client-заголовки (`X-Super-Properties`, `X-Discord-*`, `X-Fingerprint`, `X-Installation-ID`, `X-Debug-Options`, `X-Routing-Key`) и `Sec-Fetch-*` дают 0 совпадений по всем байтам обоих архивов; `User-Agent` — только Sentry-телеметрия. Прямое сравнение runtime-значений и wire-заголовков Electron/Phoenix не проведено; статическое сравнение не заменяет захват трафика.

## ASAR и статическое сравнение свойств — 2026-12-13

Проверен официальный Electron 1.0.171 из
`/nix/store/2j81phj1pm46rlx6ii4i6fc81psd2d2w-discord-unwrapped-1.0.171/opt/Discord/`.
Пользовательские профили не читались, клиенты не запускались. Прочитаны два
ASAR и публичные HTML/JS с discord.com без cookies и без выполнения JS.
Сведения Phoenix сопоставлялись с `protocol/http.md`; это сравнение статических
источников, **не wire headers**. Публичный web build не привязан к дате упаковки
локального Electron и не доказывает, какой JS получит именно эта сборка.

### Что есть в локальной упаковке

| Архив относительно корня | Размер, байт | SHA-256 | Начало payload |
|---|---:|---|---:|
| `resources/app.asar` | 4208093 | `f6f6889c90f813d0d85ec8304be0072658082f0818f04b3ec6a9d66921fd8966` | 2432 |
| `modules/discord_desktop_core/core.asar` | 2096423 | `abc610753aaec043e98f54c065e47c789b2e77936ca07ba506ee1176235e5e88` | 1332 |

В app 9 packed files, два JS (`bundle.js`, `splashScreenPreload.js`); в core
5 files, три JS (`bundle.js`, `frameViewPreload.js`, `mainScreenPreload.js`).
SHA-256 всех 14 entries совпали с `integrity.hash` архивов, последние entries
заканчиваются ровно на концах ASAR. В пяти JS не найдены точные якоря
`X-Super-Properties`, `superProperties`, `browser_user_agent`, `client_build_number`,
`X-Discord-TC`, `X-Fingerprint`, `X-Installation-ID`, `Sec-Fetch-`.

Здесь и далее JS offsets — десятичные байтовые, от нуля. В `core.asar/bundle.js`
byte 2599 задаёт `WEBAPP_PATHS={APP:"/app",CONFERENCE_MODE:"/conference-mode"}`;
bytes 181470–183069 выбирают host и `URL_TO_LOAD`; byte **186506** вызывает
`mainWindow?.loadURL(URL_TO_LOAD)` (абсолютный offset ASAR **187838**).
`core.asar/mainScreenPreload.js` byte 1575068 публикует `DiscordNative` через
`contextBridge.exposeInMainWorld`. Удалённая загрузка приложения подтверждена
вызовом, а отрицательный результат ограничен прочитанными архивами.
`gateway.discord.gg` в `app.asar/bundle.js` byte 39541 — элемент
`DESKTOP_TTI_WARMUP_DOMAINS`, не реализация Gateway.

### Публичный JS и сравнение

Источник: [discord.com/app](https://discord.com/app), HTML SHA-256
`582a357de0219ccbf944ab683defdd080c11844d79f608f491245bb06017a57c`.
Прочитаны HTML и 381 уникальный same-host script URL из него, всего 18705126
байт. Вложенные chunks по вычисленным runtime URL, WASM и source maps не читались.
Основной [web.7313b47fcaa51471.js](https://discord.com/assets/web.7313b47fcaa51471.js)
имеет размер 13530651 байт и SHA-256
`738c2dd294de17724f70c0757060abd49d6d1954cdfd2fa508f61af848b69198`.
Все offsets следующей таблицы относятся к нему. Модуль 613412, byte 328319,
сериализует `JSON.stringify(e)` в base64; bytes 332995+ выбирают desktop-ветку
по `window.DiscordNative`, а `prepareRequest` byte 3118685 устанавливает
`X-Super-Properties` через `getSuperPropertiesBase64()`.

| Свойство/заголовок | Desktop-ветка публичного JS | Phoenix и предел сравнения |
|---|---|---|
| `browser`, OS/архитектура/locale/версии | Initializer bytes 333270+, `browser:"Discord Client"`, значения из native bridge | Общие имена с сериализатором ELF `0x16d95bba` (Ghidra `0x16e95bba`); конкретные runtime-значения не сравнивались |
| `window_manager`, `distro`, `runtime_environment`, `display_server` | Linux-ветка bytes 333825+, metadata из `DiscordNative.crashReporter.getMetadata()` | **Не уникальны Phoenix**; прежний вывод в http.md исправлен |
| `os_build_revision` | Ветка win32, строка из `os.buildRevision` | Наличие optional поля в Rust не делает его Linux-specific |
| `native_build_number` | Byte 337993, условный `getBuildNumber()` | Поле общее; значение не равно автоматически host version |
| `client_build_number` | Литерал 693686, bytes 337715+ | Это web build, не Electron 1.0.171 и не Phoenix 2.0.101321 |
| `browser_user_agent`, `browser_version` | Byte 333706, добавляются при parser platform `electron` | JSON-свойство не доказывает HTTP User-Agent |
| `launch_signature`, heartbeat id, app state | Bytes 12673673, 4733170–4733444 | Общие имена; алгоритмы и значения не сопоставлены |
| `design_id` | Enum module 689953 byte 2269024: `DESIGN_TABS_IA=2`, `PHOENIX=4`; найденный `design_id:2` byte 9021063 относится к metrics tags | В Phoenix конструкторе 4; **Electron header design_id=2 не доказан** |
| `X-Fingerprint`, `X-Installation-ID` | Bytes 3118757/3118839, только непустые store values | Phoenix источник и условия не подтверждены этим JS |
| `Accept-Language` | Embedded-ветка, bytes 3119030+: весь `navigator.languages`, q от 0.9 с минимумом 0.1 | Фиксированный ru/en набор не подтверждён как Phoenix-контракт |
| `X-Discord-Locale`, `X-Discord-Timezone` | Locale из request context; timezone byte 3119121, non-null helper `Intl.DateTimeFormat().resolvedOptions().timeZone` | Нельзя переносить JS guards в Rust без трассировки |
| `X-Debug-Options`, `X-Routing-Key` | Только непустые значения debug-store getters | Наличие строк Phoenix не доказывает безусловную отправку |
| `X-Discord-TC` | Byte 3119481: config `.tc`; defaults null, experiments bytes 3117240–3117559, одна конфигурация `tc:"sl-v1"` | Расшифровка TC и соответствие Phoenix не установлены; `sl-v1` нельзя переносить в Phoenix |
| `Sec-Fetch-*`, HTTP `User-Agent` | Явные setters не найдены в пяти ASAR JS и основном web JS | Автоматические браузерные заголовки требуют наблюдения трафика |

Большинство setters `prepareRequest` (bytes 3118325–3119540) находятся внутри
`if ("/" === e.url[0])`, затем добавляется API base. Это не список заголовков
каждого запроса. Есть отдельный keepalive `fetch` (module 434797, bytes 4732500+)
с более узким явным набором. Отсутствие setter не доказывает отсутствие заголовка.

Linux metadata независимо подтверждены локальным `core.asar/bundle.js`, bytes
290100–291739: `wm` из XDG_CURRENT_DESKTOP/GDMSESSION, `runtime_environment`
native/flatpak/snap/appimage, `display_server` из XDG_SESSION_TYPE, distro через
os-release. Preload byte 19912 возвращает `getMetadata()`. Native build number
в core byte 23280 берётся из updater `metadata_version` либо null. Второй
публичный [fast-connect.f8c8d09df0319f09.js](https://discord.com/assets/fast-connect.f8c8d09df0319f09.js),
SHA-256 `d4c4719b47b2415fa09a6573876c343985d2463266fbe983f38443dbe7e49b2f`,
bytes 2500–3420, содержит аналогичную desktop-ветку свойств.

### Источник Installation ID и открытые вопросы

AuthenticationStore module 46653 читает ключ `installation_id_v3` и мигрирует
`analytics_installation` (byte 12028287). Код ответа `EXPERIMENTS`, bytes
12028720–12029599, принимает `installation` и dispatch `INSTALLATION_ID`;
обработчик byte 12029967 принимает и сохраняет значение **только при отсутствии
уже непустого ID** (`if(null!=x&&x.length>0)return!1`); существующий непустой ID
не перезаписывается. `CONNECTION_OPEN` принимает также
`apexExperiments.installation`. `getInstallationForTracking()` byte 12031348
возвращает сохранённое значение. В ответе EXPERIMENTS также читается `fingerprint`.
Это доказательство серверного источника в прочитанной Electron/web реализации,
не доказательство полного server contract или того же источника у Phoenix.
Рекомендация «сгенерировать локальный случайный UUID» не следует из этого кода.

TODO #17 закрыт отрицательным результатом для двух SHA-256-зафиксированных
архивов: полный листинг прочитан из ASAR headers, все 14 entries сверены по
SHA-256, renderer JS в них отсутствует, главный window загружает
`https://discord.com/app` через `loadURL` (core bundle.js byte 186506); web-app
якоря (`X-Super-Properties`, `superProperties`, `/api/v9`, `IDENTIFY`,
`GUILD_CREATE`, `wss://`) дают 0 совпадений по всем байтам. «Никогда не лежал
на диске» — факт только для этих двух архивов, для остальных сборок и кэшей
**[не установлено]**. #18 закрыт для локальной ASAR-поверхности: все
Discord-заголовки и `Sec-Fetch-*` отсутствуют в каждом байте, единственные
`User-Agent`/`Authorization`/`Referer` — Sentry и request-lib; runtime UA и
wire headers удалённого web-app и Phoenix **не установлены статическим
анализом, нужен живой трафик**. Полного построчного сравнения REST/Gateway
Electron/Phoenix пока нет.
