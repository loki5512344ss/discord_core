# Phoenix: живой захват до входа

Дата: 2026-12-13. Маркеры: [факт], [вывод], [не установлено].

## 1. Область и воспроизводимость

[факт] Запускался исходный Linux ELF Phoenix; SHA-256:
`ab5935e07cdff9e493d915af485018e8e1c0ec574a42cc726619ba39a3c28ba6`.
Лог запуска сообщил `client_build_number=687742`,
`release_version=0.1.0-dev.20261209223016.g5738c3c`,
`sha=5738c3cb341ccc1627c2b0a4b3d43728f0d813f7`.
Это идентификация исследованного файла, а не обещание актуальности релиза.

[факт] Использовались только собственный Xvfb `:97`, экран `1280x800x24`,
`DISPLAY=:97` и изолированные HOME/XDG-каталоги внутри
`/tmp/opencode/phoenix-live/`. Wayland-переменные и адрес пользовательского
сеансового D-Bus не наследовались. Дисплей `:0` не использовался.
Данные в приложение не вводились; вход не выполнялся, QR не сканировался.
Лог подтвердил `first screen (login)` и `fully loaded ... (signed out)`.
Снимок пустого корневого окна не использован как доказательство отображения формы.

[факт] Xvfb получен через `nix shell nixpkgs#xorg.xorgserver -c Xvfb :97
-screen 0 1280x800x24 -nolisten tcp`. Mitmproxy 12.3.1 запущен через окружение,
подготовленное `uvx --from mitmproxy mitmdump`, на `127.0.0.1:8097`.
Клиент получил `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` со значением
`http://127.0.0.1:8097` и `SSL_CERT_FILE` с системными публичными CA плюс
временным CA mitmproxy. Системное хранилище доверия не менялось.

[факт] Первые 2 попытки завершились при подготовке: сначала отсутствовали
`libxkbcommon.so.0`/`libxkbcommon-x11.so.0`, затем подходящий Vulkan adapter.
Библиотеки подключены через окружение процесса из Nix; для графики выбран
Mesa lavapipe через `VK_DRIVER_FILES`, `LP_NUM_THREADS=2`.
После этого выполнены 2 наблюдения продолжительностью 25 и 40 секунд,
второе — с новым профилем. Лимит cgroup — 6 GiB; наблюдавшееся потребление
оставалось ниже 2 GiB. Бинарник не патчился.

[факт] В первом успешном запуске клиент сам вызвал `xdg-open`, породив
браузер с временным профилем; его фоновые Mozilla-запросы исключены из анализа
Phoenix. Во втором запуске локальная заглушка `xdg-open` завершалась без
открытия URL. Таблица ниже относится именно к этому повтору.
Никакие действия с существующим браузером пользователя не выполнялись.

[вывод] Env proxy и временный CA достаточны для наблюдавшихся REST и
remote-auth соединений. Для них препятствие certificate pinning не обнаружено.
Аргумент `--proxy-server`, `SSLKEYLOGFILE` и разбор пакетов не понадобились;
это не проверка их поддержки. Параллельно записывался `strace -f -e trace=network`;
в повторе `-s 0` исключал содержимое строковых буферов.

## 2. Наблюдаемый порядок запросов

[факт] Относительное время отсчитывается от первого HTTP-запроса, увиденного
прокси; это порядок получения запросов прокси, а не порядок постановки задач
клиентом. Размер — длина `raw_content` ответа в mitmproxy, без заголовков и
TLS framing; это не полный размер соединения.

| № | Δ, с | Хост | Метод и путь с публичным query | Ответ | Байты тела |
|---|---|---|---|---|---|
| 1 | 0.000 | ciscobinary.openh264.org | GET /libopenh264-2.7.0-linux64.8.so.bz2 | 200 | 628667 |
| 2 | 0.030 | status.discord.com | GET /api/v2/scheduled-maintenances/upcoming.json | 200 | 143 |
| 3 | 0.145 | discord.com | GET /api/v9/apex/experiments?surface=2 | 200 | 272 |
| 4 | 0.146 | discord.com | GET /api/v9/auth/location-metadata | 200 | 128 |
| 5 | 11.109 | discord.com | GET /api/v9/experiments?with_guild_experiments=true | 200 | 1656 |
| 6 | 11.383 | discord.com | POST /api/v9/science | 204 | 0 |
| 7 | 11.489 | remote-auth-gateway.discord.gg | GET /?v=2, WebSocket Upgrade | 101 | 0 |

[факт] В первом успешном запуске `auth/location-metadata` предшествовал
`apex/experiments`; в повторе они поменялись местами. Остальная показанная
последовательность Phoenix совпала. Ответы также могли завершаться в ином
порядке: apex/location завершились раньше загрузки OpenH264.

[вывод] Эти 2 запроса запускаются достаточно близко для изменения порядка
наблюдения; обязательная последовательная зависимость между ними не доказана.
Наблюдаемые примерно 11 секунд до experiments не доказывают фиксированный таймер.

## 3. Заголовки и User-Agent

[факт] Для запросов apex/location прокси декодировал обычные заголовки в
следующем порядке. Имена сохранены как получены; `UA` — строка ниже,
`SP` — base64 JSON из следующего раздела.

| № | Имя | Значение |
|---|---|---|
| 1 | user-agent | UA |
| 2 | x-super-properties | SP |
| 3 | accept-language | en-US,en;q=0.9 |
| 4 | x-discord-locale | en-US |
| 5 | x-discord-timezone | Europe/Warsaw |
| 6 | origin | https://discord.com |
| 7 | referer | https://discord.com/channels/@me |
| 8 | sec-fetch-dest | empty |
| 9 | sec-fetch-mode | cors |
| 10 | sec-fetch-site | same-origin |
| 11 | accept | */* |
| 12 | accept-encoding | zstd,gzip,deflate,br |

```text
Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) discord/0.0.120 Chrome/152.0.7977.169 Electron/44.12.0 Safari/537.36
```

[факт] В experiments после `sec-fetch-site` добавлен `cookie` со скрытым
значением `<redacted>`, затем идут `accept`, `accept-encoding`.
В science порядок: `x-fingerprint` (`<redacted>`), группа от `user-agent`
до `sec-fetch-site`, затем `x-science-test` (`<redacted>`),
`content-type=application/json`, `cookie` (`<redacted>`), `accept`,
`accept-encoding`, `content-length=8244`. Тело science не публикуется.
В первом успешном запуске его длина была 9270.

[факт] OpenH264 передал только `accept=*/*`, `accept-encoding=zstd,gzip,deflate,br`.
Status передал `accept=*/*`, `user-agent=UA`, затем тот же `accept-encoding`.
У remote-auth порядок: `Host=remote-auth-gateway.discord.gg`,
`Connection=Upgrade`, `Upgrade=websocket`, `Sec-WebSocket-Version=13`,
`Sec-WebSocket-Key` (`<redacted>`), `user-agent=UA`, `Origin=https://discord.com`.

[не установлено] Порядок HTTP/2 pseudo-headers и детали HPACK не сохранялись.
Таблицы описывают декодированные клиентские заголовки mitmproxy, не побайтовый
HTTP/2 фрейм и не заголовки, заново отправленные прокси серверу.
Значения locale/timezone относятся только к этому окружению.

## 4. Декодированный X-Super-Properties

[факт] Base64 декодирован в JSON; наблюдались 22 поля в показанном порядке.
Динамический идентификатор запуска и подпись скрыты. Это пример запуска,
не шаблон для копирования идентичности.

```json
{
  "os": "Linux",
  "browser": "Discord Client",
  "release_channel": "stable",
  "client_version": "0.0.120",
  "os_version": "7.3.8",
  "os_version_is_release": true,
  "os_arch": "x64",
  "app_arch": "x64",
  "system_locale": "en-US",
  "has_client_mods": false,
  "design_id": 4,
  "client_launch_id": "<redacted>",
  "browser_user_agent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) discord/0.0.120 Chrome/152.0.7977.169 Electron/44.12.0 Safari/537.36",
  "browser_version": "44.12.0",
  "window_manager": "unknown,unknown",
  "distro": "NixOS 27.05 (Axolotl)",
  "runtime_environment": "tarball",
  "display_server": "x11",
  "client_build_number": 687742,
  "client_event_source": null,
  "launch_signature": "<redacted>",
  "client_app_state": "unfocused"
}
```

[факт] HTTP User-Agent совпал с `browser_user_agent`. Поля `os_sdk_version`,
`os_build_revision`, `native_build_number`, `client_heartbeat_session_id`
в этом примере отсутствовали. Это уточняет статический список
из [HTTP](http.md), не опровергая условные поля других платформ/режимов.

## 5. X-Fingerprint и TC

[факт] Ответ `GET /api/v9/experiments?with_guild_experiments=true` содержал
верхние ключи `fingerprint`, `assignments`, `guild_experiments`.
Запрос к нему ещё не нёс `x-fingerprint`. Значение ответа сравнивалось в памяти
с последующими заголовками: первым совпавшим был `POST /api/v9/science`.
Этот результат повторился в обоих успешных запусках. Само значение скрыто.

[факт] Ответ `apex/experiments?surface=2` содержал только верхний ключ
`assignments`; источником fingerprint в наблюдаемой цепочке был другой endpoint.

[вывод] Для этого старта без входа подтверждена цепочка «ответ experiments →
HTTP state → заголовок последующего science». Она закрывает вопрос серверного
источника в данном сценарии, но не доказывает все ветви writer и сохранения.

[факт] `X-Discord-TC` отсутствовал во всех 7 запросах повтора и в соответствующих
запросах первого успешного запуска. Наблюдался отдельный `x-science-test`;
приравнивать его к TC оснований нет.

[не установлено] Расшифровка TC, его непустое значение и условия включения
не определены. Отсутствие заголовка в этой выборке не означает, что Phoenix
никогда его не посылает. Статическая цепочка `api_request_tc` остаётся
описанной в [HTTP](http.md).

## 6. HTTP, TLS и Gateway

[факт] Первые 6 запросов использовали HTTP/2, TLS 1.3 и выбранный ALPN `h2`
на клиентском и серверном плечах прокси. Клиент предлагал `h2`, `http/1.1`.
Remote-auth использовал HTTP/1.1, TLS 1.3, без предложенного/выбранного ALPN;
получен WebSocket status 101 для `wss://remote-auth-gateway.discord.gg/?v=2`.
Query `encoding` и `compress` отсутствовали. Обмен remote-auth сообщениями
и QR-содержимое не анализировались и не публикуются.

[факт] В повторе ClientHello для `discord.com` дали JA3 MD5
`eecc3d60f95b4546f2b2663f9ba19dde` и `37ddd23a3e0b77eb55c16c70eb932b76`.
Они вычислены по клиентскому ClientHello: legacy version, cipher suites,
extensions, supported groups, point formats, с исключением GREASE.
Версия legacy — 771; cipher suites и группы совпали, порядок extensions различался.

[вывод] Единственный стабильный JA3 для Phoenix по этой выборке назначить
нельзя. Клиентские ClientHello наблюдались до TLS-терминации прокси;
серверное TLS-плечо создаёт mitmproxy, и его профиль не является профилем Phoenix.

[факт] За 25 и 40 секунд не наблюдалось соединения с `gateway.discord.gg`.
Автоматический remote-auth на экране входа — отдельный сервис.

[не установлено] URL/query основного Gateway Phoenix, IDENTIFY/RESUME,
компрессия и последовательность после входа этим захватом не проверены.
Нужен вход, пользователь снимает сам. То же относится к multipart от аккаунта
и сравнению заголовков после входа. Самостоятельные повторы после входа не выполнялись.

## 7. Результат и пределы хранения

[факт] Уточнены TODO #5, #7, #16, #18, #19: источник fingerprint, конкретная
группа заголовков, runtime `/api/v9`, UA/properties и старт до входа.
TODO #6 остаётся открытым; общий сетевой контракт не закрыт.
Оба текста имеют одинаковые таблицы, числа и структуру.

[факт] В репозиторий добавлен только очищенный отчёт. Сырой flow-файл не
сохранялся: перехватчик записывал только очищенную сводку запросов/ответов.
Содержимое WebSocket, CA, профили, трассы и журналы не включены; временные файлы удалены,
собственные процессы остановлены и сокет `:97` убран.
Для независимого воспроизведения нужен новый захват: сырых доказательств
после уборки не остаётся. См. [TODO](../TODO.md).
