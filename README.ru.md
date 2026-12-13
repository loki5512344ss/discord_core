[English](README.md) | Русский

# discord_core

Библиотека Rust без UI для пользовательского аккаунта: модели Discord, HTTP API
v10, Gateway v9/ETF с опциональным zstd-stream, кэш серверов/каналов/ЛС/тредов и подписка на события.

Workspace: `dc-types`, `dc-http`, `dc-gateway`, `dc-core`.

## CI и сайт

[![CI](https://github.com/loki5512344ss/discord_core/actions/workflows/ci.yml/badge.svg)](https://github.com/loki5512344ss/discord_core/actions/workflows/ci.yml)

[Сайт и wiki](https://loki5512344ss.github.io/discord_core/) уже опубликованы
через GitHub Actions из каталога `site/`, включая русскую версию в `site/ru/`.
Workflow Pages публикует содержимое `site/` как корень сайта при push в `main`.

## Документация

См. [оглавление документации](docs/README.ru.md), [английские заметки](docs/en/)
и [русские заметки](docs/ru/).

## Лицензия

[MIT](LICENSE).

## TUI-пример

Запуск: `cargo run --offline -p dc-core --example tui`. Нужен терминал минимум
30×8 символов. Перед запуском задайте `DISCORD_TOKEN` в окружении своего shell;
аргументы, файлы с токеном и значение токена в логах пример не использует.
Без переменной или с пустым значением программа завершается до подключения
и переключения терминала. Сам запуск с токеном подключается к Discord;
автоматические проверки ниже используют только синтетические данные и loopback.

Слева перечисляются известные текстовые каналы/треды, сгруппированные именем
сервера, и ЛС; справа история и живые сообщения, ссылки на вложения и реакции;
внизу ввод, режим действия и статус. Список основан на частичном READY-кэше:
пример не получает автоматически все каналы/треды, которых нет в core.

| Клавиша | Действие |
|---|---|
| Tab / Shift-Tab | Переключить фокус: каналы, сообщения, ввод |
| ↑ / ↓ слева, Enter | Выбрать канал, загрузить последние 50 сообщений |
| ↑ / ↓ справа, Home / End | Выбрать сообщение, перейти к первому/последнему |
| PageUp / PageDown справа | На 10 сообщений назад/вперёд; PageUp также загружает более ранние 50 |
| Ctrl-↑ / Ctrl-↓ справа | Прокрутить строки выбранного сообщения, если оно выше окна |
| r справа | Ответить на выбранное, без упоминания автора |
| e справа | Править своё сообщение; текст попадает во ввод |
| d справа | Удалить своё, с подтверждением Enter; Esc отменяет |
| + справа | Ввести реакцию Unicode или `name:id`, подтвердить Enter |
| a справа | Явно отметить прочитанным до последнего загруженного сообщения |
| i справа | Перейти ко вводу |
| Enter во вводе | Отправить текст / подтвердить действие |
| Backspace / Esc | Удалить последний Unicode-символ / отменить режим и очистить ввод |
| Ctrl-C | Выйти, восстановить терминал и отменить сетевые задачи |

При наборе обычного сообщения/ответа/правки отправляется typing не чаще раза
в пять секунд; входящие TYPING_START показываются восемь секунд. Ввод ограничен
2000 Unicode-символами, редактирование в примере — в конце строки. Пока отправка
не завершена, ввод и смена активного канала заблокированы; просмотр сообщений
доступен. Ошибка сохраняет введённый текст и показывает общее сообщение без
серверного тела. Повтор POST после неоднозначной сетевой ошибки может создать
дубликат: перед повтором проверьте живые сообщения.

Модель хранит до 1000 сообщений только активного канала; при выборе канала
история загружается заново. Журнал частичных обновлений, удалений и ожидающих
реакций также ограничен 1000 записями; истёкшие typing удаляются. Для истории
глубже этого окна используйте повторную загрузку; это пример, не архив сообщений.
После нового READY ответы старого поколения отбрасываются, ещё не начатые
запросы старой очереди пропускаются. Уже переданный серверу запрос отменить
гарантированно нельзя.

Логика, HTTP-адаптер и отрисовка разделены в `crates/core/examples/tui/`.
HTTP выполняется последовательно через ограниченную очередь в Tokio LocalSet
(часть существующих HTTP future не Send), независимо от ввода и Gateway.
Пропуск/обрыв Gateway считается ошибкой и требует перезапуска; автоматический
повтор входа пример не делает. Голос, видео, загрузка файлов и создание ЛС
не входят в этот пример. Заметки для будущего голоса есть в
[исследовании голосового транспорта](docs/ru/protocol/voice.md).

`cargo test --offline` включает тесты TUI благодаря `test = true` у example;
отдельный запуск: `cargo test --offline -p dc-core --example tui`. Тесты модели,
мок-core, HTTP loopback и снимок ratatui TestBackend не требуют токена/терминала.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Пример: `cargo run -p dc-core --example cli`. Токен передаётся только через
`DISCORD_TOKEN`, не через аргументы и не из файлов. Значение заголовка
Authorization используется как есть: для пользовательского токена без префикса.
Пример печатает серверы; необязательные аргументы `<channel_id> <content>`
отправляют сообщение и ожидают соответствующий MESSAGE_CREATE.

Для локальных окружений предусмотрены `Client::with_base_url`,
`Gateway::connect_with_url` и `DiscordCore::login_with_urls`. HTTP base URL
содержит полный префикс API. Gateway по умолчанию добавляет `v=9&encoding=etf`.

## Версия и кодировка Gateway

`GatewayConfig::default()` выбирает `GatewayVersion::V9`, `Encoding::Etf`,
`Compression::None`. `Gateway::connect` / `connect_with_url` и
`DiscordCore::login` / `login_with_urls` используют эти настройки. ETF передаётся
бинарными WebSocket-сообщениями; JSON остаётся явной резервной настройкой,
передаётся текстовыми сообщениями. Автоматического переключения кодировки нет.

```rust,no_run
use dc_gateway::{Encoding, Gateway, GatewayConfig, GatewayVersion, Token};

# async fn example(token: Token) -> Result<(), dc_gateway::GatewayError> {
let config = GatewayConfig {
    version: GatewayVersion::V10, // V9 — по умолчанию; V10 — для сравнения/отладки
    encoding: Encoding::Json,    // Etf — по умолчанию
    ..Default::default()
};
let gateway = Gateway::connect_with_config(token, config).await?;
// Для локального сервера: Gateway::connect_with_url_and_config(token, url, config).
# drop(gateway);
# Ok(())
# }
```

## Идентичность клиента

Каждый HTTP-запрос отправляет `X-Super-Properties`: JSON структуры `SuperProperties`,
закодированный стандартным Base64. Gateway IDENTIFY отправляет те же свойства в
`d.properties` как ETF map. Порядок полей повторяет структуру native Linux-клиента,
разобранную реверс-инжинирингом Phoenix. Подтверждённые константы: `browser =
"Discord Client"`, `design_id = 4`, а также fallback-литералы конструктора
`runtime_environment = "native"`, `display_server = "unknown"`,
`window_manager = "unknown,unknown"`. ОС фиксирована как `linux`; версия ядра —
из `/proc/sys/kernel/osrelease` (запасной путь — `uname -r`), архитектура — из Rust,
locale — из `LC_ALL`/`LANG`, приведённая к BCP 47 (`ru_RU.UTF-8` → `ru-RU`),
дистрибутив — `PRETTY_NAME` или `ID` из `/etc/os-release`, display server — из
`WAYLAND_DISPLAY`/`DISPLAY`. Источники window manager
(`XDG_CURRENT_DESKTOP,GDMSESSION`) и дистрибутива взяты по аналогии с Electron-клиентом:
как именно Phoenix их определяет, реверсом не прослежено. Неопределённые
опциональные значения опускаются. HTTP `User-Agent` совпадает с
`browser_user_agent` внутри `X-Super-Properties`. UUID launch id и signature создаются при первом
`ClientIdentity::default()` и остаются общими для процесса; heartbeat session id
создаётся для каждого нового Gateway IDENTIFY.

Версию и номера сборки можно задать через `GatewayConfig.identity` типа
`ClientIdentity`; для отдельного HTTP-клиента доступен `Client::with_identity`.
`DiscordCore::login*` передаёт одну identity в оба места; при раздельном использовании
`dc-http` и `dc-gateway` передавайте один и тот же экземпляр, иначе HTTP и IDENTIFY
сообщат разные версии/номера сборки.
По умолчанию версия берётся из версии пакета `dc-types`, build number равен `0`,
а release channel — `stable`. Эти версия и номера сборки не гарантированно совпадают
с актуальным Discord-клиентом: значения меняются при релизах и не имеют постоянного
универсально правильного значения. `browser_user_agent` имеет формат
`Mozilla/5.0 (X11; Linux {arch}) AppleWebKit/537.36 (KHTML, like Gecko) discord/{client_version} Chrome/{CHROME_VERSION} Electron/{ELECTRON_VERSION} Safari/537.36`.
Версии Chromium `152.0.7977.169` и Electron `44.12.0` заданы константами в
`super_properties.rs`: значения подтверждены байтовым анализом исследованного
бинарника Phoenix. Со временем они устаревают; их нужно обновлять вручную по User-Agent
реального Discord Desktop, доступному в DevTools. `browser_version` и сегмент
`discord/...` используют `ClientIdentity.client_version` (по умолчанию версию библиотеки).

### HTTP-заголовки по умолчанию

Каждый REST-запрос (включая multipart и повторы после 429) отправляет `Authorization`,
`User-Agent`, `X-Super-Properties`, `Accept-Language`, `Sec-Fetch-Dest`,
`Sec-Fetch-Mode`, `Sec-Fetch-Site`, `X-Installation-ID` и `X-Discord-Timezone`.
`Authorization` содержит переданный приложением токен без изменений.
`Content-Type` добавляется по типу тела: JSON или multipart; это не заголовок каждого GET.

**Подтверждено байтовым анализом реального клиента:** формат UA и указанные выше
версии Chrome/Electron; структура и порядок `SuperProperties`; имена
`X-Super-Properties`, `Accept-Language`, `Sec-Fetch-Dest/Mode/Site`,
`X-Installation-ID`, `X-Discord-Timezone`; значение `Sec-Fetch-Site: same-origin`.
Наличие строк заголовков в бинарнике само по себе не доказывает условия их отправки
или алгоритмы вычисления значений.

**Публичная конвенция / best-effort, не подтверждено этим клиентом:**

- `Sec-Fetch-Dest: empty` и `Sec-Fetch-Mode: cors` — конвенция Chromium XHR/fetch для REST.
- `Accept-Language` строится из `system_locale`: например,
  `ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7`. Дубли удаляются без учёта регистра,
  веса оставшихся языков последовательно убывают; fallback — `en-US,en;q=0.9`.
- `X-Installation-ID` — отдельный случайный UUID v4, общий для HTTP-клиентов одного
  процесса через `OnceLock`. Сейчас он **per-process**, не сохраняется на диск и
  меняется между запусками; это не полноценный persistent installation ID.
- `X-Discord-Timezone` определяется при создании HTTP-клиента: IANA-имя из `TZ`
  (в том числе с префиксом `:` или путём к zoneinfo), затем из symlink `/etc/localtime`,
  иначе `UTC`. Проверяется форма имени, без проверки по базе IANA; произвольные
  POSIX TZ-правила не интерпретируются.

Точная отправка этих заголовков на каждом REST-запросе — выбранная политика библиотеки;
она проверена локально, без захвата трафика настоящего Phoenix.

Опциональная утилита `dc_http::fetch_remote_client_info().await` без авторизации
загружает публичную страницу `https://discord.com/app` и возвращает `build_number`,
а также доступные `version_hash` и `release_channel`. Build number можно передать в
`ClientIdentity { client_build_number: info.build_number, ..Default::default() }`
перед настройкой HTTP/Gateway клиентов. Это best-effort: если сайт недоступен или
изменит формат HTML, функция вернёт `HttpError`, не влияя на остальную библиотеку.
Вызов не входит в обязательный путь `login`/`start`.

Фасад экспортирует те же типы: `DiscordCore::login_with_config(token, config)`
и `DiscordCore::login_with_urls_and_config(token, http_base, gateway_url, config)`.
Выбор Gateway v9/v10 не меняет версию HTTP API. Настройки сохраняются при reconnect
и RESUME, включая `resume_gateway_url` из READY. Исходные query-параметры URL
заменяются выбранными параметрами протокола; без сжатия `compress` отсутствует.

`Compression::ZstdStream` добавляет `compress=zstd-stream` к URL и включает
персистентный `zstd::stream::raw::Decoder` на всё WebSocket-соединение.
Бинарные сообщения подаются как произвольные чанки одного непрерывного потока:
граница WebSocket-сообщения не обязана совпадать с границей zstd-фрейма или ETF-терма.
Распакованные байты буферизуются: полные ETF-документы обрабатываются по порядку,
неполный хвост ждёт следующих байтов. Для JSON действует аналогичный потоковый разбор.
При каждом reconnect (включая RESUME) декодер сбрасывается вместе с буфером и очередью
документов предыдущего сокета. Исходящие IDENTIFY/RESUME остаются несжатыми
в выбранной кодировке. По умолчанию сжатие по-прежнему отключено; для включения
задайте `compression: Compression::ZstdStream` в `GatewayConfig`.
Если декодирование zstd-потока завершается ошибкой, Gateway один раз переподключается
с `compress=zlib-stream` и новым персистентным декодером. Явный режим
`Compression::ZlibStream` также доступен; он использует непрерывный zlib-поток на
соединение. Новые Gateway-сессии по умолчанию продолжают выбирать zstd только при
явной настройке.

ETF-кодек реализует совместимое с JSON подмножество: UTF-8 строки и ключи как
`BINARY_EXT`, bool/null как атомы `true`/`false`/`nil`, массивы как `LIST_EXT`
(пустой — `NIL_EXT`), объекты как `MAP_EXT`, целые и `NEW_FLOAT_EXT`.
Дополнительно декодируются Latin-1 `ATOM_EXT`, UTF-8 атомы, `STRING_EXT` как
массив байтов и оба вида tuple как массивы. При повторном кодировании этих
значений выбирается каноническое представление: массивы — LIST/NIL, строки — BINARY;
исходный тег tuple/атома/STRING не сохраняется. Для точных i64/u64 используются
также `SMALL_BIG_EXT`/`LARGE_BIG_EXT` (значения шире 64 бит отклоняются).
Кодек ограничивает вложенность и отвергает некорректные длины, UTF-8, нестроковые
или дублирующиеся ключи map, improper lists, неизвестные теги и хвостовые байты.
ETF-сжатие `COMPRESSED_TERM` также не поддерживается.

IDENTIFY включает top-level `capabilities` и `presence` в `d`. Поля конфигурации
`GatewayConfig.capabilities` и `GatewayConfig.presence` можно настроить; по умолчанию
capabilities равны `16381`, а presence — `online`, `since: 0`, пустые `activities`,
`afk: false`. Эти значения — best-effort из публичной документации и экосистемы
Gateway; capabilities и presence не подтверждены реверс-инжинирингом именно этого
клиента, а значение capabilities может устареть. `presence: None` сериализуется как
`null`. Это не бот-intents.

URL v9/ETF/zstd-stream наблюдался у официального клиента, однако работа этого
ядра с настоящим сервером не проверялась. Точные поля IDENTIFY/RESUME в ETF
не подтверждены трафиком: существующие поля аутентификации сохранены, меняется
только их кодировка. Интервал heartbeat берётся из HELLO, не фиксируется в коде.

Фикстуры полностью синтетические. Проверки используют только loopback-серверы;
совместимость с реальным Discord и Phoenix вживую не подтверждена.
Источники протокола: [официальный Gateway](https://docs.discord.com/developers/events/gateway),
[rate limits](https://docs.discord.com/developers/topics/rate-limits),
[пользовательский Gateway](https://docs.discord.food/topics/gateway),
[сообщения](https://docs.discord.food/resources/message).

HTTP поддерживает `create_dm`, `list_dms`, `create_thread` (с `Some(message_id)`
или `None`), `join_thread`, `leave_thread`, `add_reaction`, `remove_reaction`,
`list_reactors`, `edit_message`, `delete_message`, `upload_attachment`,
`search_messages`, `ack_message`, `trigger_typing`. Параметры экспортируются
из `dc-http` и `dc-core`. Реакции HTTP пока обычные (type=0); emoji передаётся
Unicode-строкой или `name:id`, кодировка сегмента выполняется библиотекой.
`edit_message` меняет только текст и сохраняет вложения.

Третий этап добавляет 23 операции (два существующих маршрута расширены):

- `message_history(channel, &MessageHistory)` — limit 1–100 и максимум один из
  `before`/`after`/`around`; `messages(channel, limit)` сохранён.
- `reply_message(channel, message, content, mention_author)` — message_reference
  и явный allowed_mentions.replied_user; простой `send_message` сохранён.
- `list_pins(channel, before, limit)`, `pin_message`, `unpin_message` используют
  современный `/channels/{id}/messages/pins`. Ответ `PinnedMessages` содержит
  `items: [{pinned_at, message}], has_more`; limit 1–50, before — строка ISO8601.
- `channel`, `create_guild_channel`, `edit_channel`, `delete_channel`.
  Создание ограничено text/announcement/category (0/5/4), правка — именем,
  темой, родителем и slowmode. `EditChannel.topic` и `parent_id`: `None` пропускает,
  `Some(None)` сбрасывает в null. Удаление/закрытие возвращает `Channel`.
- `leave_guild`, `invite`, `accept_invite` — обычный выход и минимальное
  принятие приглашения без дополнительных контекстов.
- `user`, `user_profile(user, guild_id)`, `guild_member`, `guild_members`.
  Список участников имеет limit 1–1000 и after; доступность REST list для user
  account не проверена. Профиль — частичная функциональная модель.
- `relationships`, `request_friend(username, discriminator)`, `accept_friend`,
  `remove_relationship`. Для современного имени discriminator=None; принятие
  отправляет `{}`, удаление также позволяет отклонить заявку/снять блокировку.
- `update_guild_settings(guild_id, &GuildSettingsPatch)` — мьют/уведомления,
  channel_overrides; guild_id=None означает @me (приватные каналы). В запросе
  overrides — map по ID, в ответе — массив. `mute_config: Some(None)` сбрасывает
  конфигурацию, `None` не отправляет поле.
- `guild_emojis` и `bulk_ack(&[BulkAck])` — эмодзи сервера и пакет прочитанного.

Сверка источников и контракты описаны в
[заметках о покрытии REST](docs/ru/compare/rest-coverage.md).
Большинство новых операций отсутствует в разрешённой выборке 348 веб-вызовов;
их схемы основаны на docs.discord.food по памяти, без сети. Строки и карта Phoenix
не доказывают методы/тела. Современные pins, invite acceptance, REST member list
и friend requests проверены только локально, доступность настоящему аккаунту не установлена.

`CreateThread` поддерживает обычные public/private треды; при создании без
сообщения нужен `kind: Some(11)` или `Some(12)`. Создание forum/media постов
с начальным сообщением в этот метод не входит. `SearchScope::Channel` относится
к приватному каналу; для канала сервера используйте `SearchScope::Guild` и
`SearchQuery.channel_ids`. Ответ поиска сохраняет группы `Message[][]`.
При индексации возвращается `HttpError::SearchPending` с задержкой и числом
проиндексированных документов; автоматического повтора 202 нет.
`AckMessage.token` — ack token из предыдущего ответа, default отправляет null;
`last_viewed` измеряется в днях с 2015-01-01. `trigger_typing` возвращает
`TypingResponse`: пустой default для 204, cooldown-поля для 200.

`upload_attachment` отправляет сообщение с одним файлом через multipart
(`payload_json` и `files[0]`) и возвращает `Message`. Байты хранятся в памяти,
форма пересоздаётся при 429. Прямой multipart документирован в общей справке,
но доступность для пользовательского аккаунта и применение Phoenix не
подтверждены: примечания docs.discord.food требуют предварительный cloud upload.
Отдельный протокол выдачи URL/загрузки в storage здесь не реализован.

## Поведение сразу после READY: почему здесь нет двухфазного REST и джиттера

Исследование веб-клиента ([заметки о последовательности запуска](docs/ru/protocol/startup-sequence.md),
статический анализ без запуска клиента и без снятия сети) нашло, что реальный клиент
структурно разделяет обработку подключения на `CONNECTION_OPEN` (вероятно = серверный
`READY`; само это соответствие не подтверждено буквальным кодом, только формой данных) и
отложенный `POST_CONNECTION_OPEN`: на первом шаге — синхронная локальная реконсиляция
состояния из payload, без сети; на втором — несколько REST-запросов, все **условные**
(подписки/entitlements только для premium-eligible аккаунтов, `/guild-affinities`
троттлится раз в 24 часа), выполняемые последовательно, не одним параллельным залпом.
Единственный буквально найденный в коде искусственный джиттер — случайная задержка
1–31 секунда перед тестом RTC-latency; это конкретный тайминг конкретной фичи,
не общий принцип.

`DiscordCore::start()` (`crates/core/src/lib.rs`) уже соответствует первому шагу:
цикл ожидания `READY` только применяет payload к локальному `State` (`State::apply`,
`crates/core/src/state.rs`) и не делает сетевых запросов. Но второго шага —
REST-запросов, которые ядро само инициирует после `READY`, — в `discord_core` просто
нет: ни `crates/core`, ни `crates/http`, ни `crates/gateway` не содержат кода, который
после входа в сеть сам вызывает несколько HTTP-методов подряд (`http()` вызывается
только явно, по решению приложения-потребителя — см. `examples/cli.rs`, `examples/tui.rs`).
Поэтому в библиотеку не добавлены ни искусственное разделение на фазы, ни джиттер:
у обоих паттернов из исследования нет реального REST-залпа, к которому их можно было бы
применить без выдумывания несуществующего поведения. Если в будущем в `discord_core`
появится код, который сам по себе шлёт несколько REST-запросов сразу после `READY`,
этот раздел README и исследование выше — отправная точка для его разнесения на фазы
и добавления джиттера (порядка сотен миллисекунд — пары секунд, как разумное
приближение, а не подтверждённое байтами число).

Presence-сигналы из того же исследования (`USER_MEANINGFULLY_ONLINE`,
`ACTIVITY_TRACE_GRANT`) намеренно не реализованы: это телеметрия активности
пользователя, а не обычная видимая операция.

Gateway публикует типизированные CHANNEL_CREATE/UPDATE/DELETE,
THREAD_CREATE/UPDATE/DELETE и MESSAGE_REACTION_ADD/REMOVE. `State.channels`
содержит все известные каналы; `private_channels` и `threads` — их индексы.
`State.messages` хранит до 1024 последних по ID сообщений Gateway, обновляет
реакции известных сообщений и очищается при новом READY. История, загруженная
HTTP, в этот кэш автоматически не попадает. Частичные изменения каналов
сохраняют отсутствующие поля, включая вложенные thread_metadata.

Также типизированы RELATIONSHIP_ADD/UPDATE/REMOVE, GUILD_MEMBER_ADD/UPDATE/REMOVE,
GUILD_EMOJIS_UPDATE, CHANNEL_PINS_UPDATE, MESSAGE_ACK, USER_GUILD_SETTINGS_UPDATE.
`State.relationships`, `members` (ключ guild/user), `emojis`, `guild_settings`
(None — приватные каналы) и `read_states` обновляются до публикации события.
Кэш частичный: обновления неизвестных участников/отношений без начальной записи
не создают фиктивный полный объект; HTTP-ответы автоматически не импортируются.
READY поддерживает relationships и обе формы read_state/user_guild_settings:
массивы и versioned-объекты с `entries`; новый READY сбрасывает индексы.
`read_states` хранит только CHANNEL (`read_state_type=0`, также при отсутствии
поля); прочие типы сохраняются в событиях и не меняют прочитанность канала.
Nullable `joined_at` в member update различает отсутствие и явный null.
Удаление каналов/guild очищает
связанные индексы. CHANNEL_PINS_UPDATE меняет timestamp канала; это не позволяет
угадать ID закреплённого сообщения. MESSAGE_UPDATE учитывает поле pinned.

На первом этапе HTTP использует общий последовательный gate для клонов одного
клиента: 429 и исчерпание bucket задерживают все его маршруты. Повторы ограничены;
POST не повторяется при транспортной ошибке. Список серверов ограничен 200
элементами (пользовательский сценарий); пагинация больших bot-аккаунтов не реализована.
Gateway имеет ограниченный буфер событий; отставший потребитель получает ошибку.
Bot intents пока не настраиваются; маска пользовательских capabilities задаётся
через `GatewayConfig.capabilities`.

Защита диагностических логов: `dc-gateway` включает для `log` compile-time feature
`max_level_info`. Это отключает DEBUG/TRACE **во всём графе зависимостей приложения**,
включая payload-логи tungstenite, которые иначе раскрывают токен. INFO/WARN/ERROR
сохраняются. Такой компромисс выбран для первого этапа вместо vendoring транспорта;
приложениям, которым нужны DEBUG/TRACE, потребуется транспорт с редактированием payload.
Gateway lag внутри core считается терминальным: кэш после пропущенных событий
нельзя считать полным. Pump публикует ошибку и закрывает поток, после чего
приложение может выполнить новый login. Отставание отдельного подписчика core
возвращается обычным `broadcast::RecvError::Lagged`.
