# HTTP: целевые маршруты пользовательского клиента

Исследовано 11 декабря 2026, дополнено 13 декабря, без запуска Phoenix и без запросов к API Discord. Документ содержит методы, пути, параметры, тела и ответы с отдельными источниками. Код `discord_core` не изменялся. Пути относительны к REST API prefix; встроенная конфигурация Phoenix использует **/api/v9**, установлено статически по конструкторам ниже, не по живому запросу.

Обозначения: `snowflake` — десятичная строка JSON, `int` — JSON integer, `?` после имени — необязательное поле, `T/null` или `T|null` — допустим null. Отсутствующее поле и null не эквивалентны. `c`, `m`, `g`, `u` — ID канала, сообщения, сервера и пользователя. В каждом столбце источник указан отдельно: **D** — docs.discord.food (ссылки ниже), **S** — строки бинарника, **B** — декомпиляция или дизассемблирование с адресами и связанными данными ELF/релокациями. Наличие строки само по себе не подтверждает метод, схему тела или ответ. HTTP-код успеха не приписывается бинарнику, если он не восстановлен.

| Операция | Метод и источник | Путь и источник | Query и источник | Тело и источник | Ответ и источник |
|---|---|---|---|---|---|
| Создать/открыть DM | `POST` **D:C** | `/users/@me/channels` **S**, **D:C** | Нет документированных **D:C** | JSON `recipients: snowflake[]`, для DM ровно один другой пользователь. Альтернатива `recipient_id: snowflake` помечена deprecated **D:C**. Тело Phoenix не восстановлено | Объект приватного `Channel`; при существующем DM возвращается он **D:C** |
| Список DM/приватных каналов | `GET` **D:C** | `/users/@me/channels` **S**, **D:C** | Нет документированных **D:C** | Нет **D:C** | `Channel[]` активных приватных каналов, включая group DM; это не полный архив всех прежних DM **D:C** |
| Создать тред из сообщения | `POST` **B**, **D:C** | `/channels/{c}/messages/{m}/threads` **B: vaddr 0x165e003b, Ghidra 0x166e003b**, **D:C** | Нет документированных **D:C** | **B:** `name: string`, `auto_archive_duration: int`, `type?: int`, `location?: string` (необязательная JSON-строка), общий `CreateThread`, разбор 2026-12-13 ниже. **D:C:** `name` (1–100), `auto_archive_duration?` (60/1440/4320/10080), `rate_limit_per_user?` (0–21600); это отдельная документированная схема | `Channel` треда; ID треда равен `m`; тип 11 для text, 10 для news **D:C** |
| Создать тред без сообщения | `POST` **B**, **D:C** | `/channels/{c}/threads` **B: vaddr 0x165df3e7, Ghidra 0x166df3e7**, **D:C** | Нет документированных **D:C** | **B:** тот же `CreateThread`: `name`, `auto_archive_duration` всегда, `type?`, `location?`. **D:C:** `name`, `auto_archive_duration?`, `rate_limit_per_user?`, `type` (11 public / 12 private), `invitable?`; обязательность `type` в v10 — утверждение документации, не сериализатора | `Channel` треда **D:C**. Для forum/media документация дополнительно описывает `message` и `applied_tags` |
| Вступить в тред | `PUT` **D:C** | `/channels/{c}/thread-members/@me` **D:C**; S содержит только фрагмент `/thread-members` | Функционально обязательных нет **D:C** | Нет **D:C** | `204`, пусто; тред должен быть неархивным **D:C** |
| Выйти из треда | `DELETE` **D:C** | `/channels/{c}/thread-members/@me` **D:C** | Функционально обязательных нет **D:C** | Нет **D:C** | `204`, пусто; тред должен быть неархивным **D:C** |
| Добавить свою реакцию | `PUT` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/@me` **D:M**; S подтверждает только `/reactions` | `type?: int` (0 regular, 1 burst; default 0) **D:M** | Нет **D:M** | `204`, пусто **D:M** |
| Удалить свою реакцию | `DELETE` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/{reaction_type}/@me` **D:M** | Нет документированных **D:M** | Нет **D:M** | `204`, пусто **D:M** |
| Удалить реакцию пользователя | `DELETE` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/{reaction_type}/{u}` **D:M** | Нет документированных **D:M** | Нет **D:M** | `204`, пусто; для чужой реакции требуется `MANAGE_MESSAGES` **D:M** |
| Список поставивших реакцию | `GET` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}` **D:M** | `after?: snowflake`, `limit?: int` (1–100, default 25), `type?: int` (default 0) **D:M** | Нет **D:M** | Массив partial `User`, а не массив агрегатов Reaction **D:M** |
| Редактировать сообщение | `PATCH` **D:M** | `/channels/{c}/messages/{m}` **D:M**, S содержит `/messages` | Нет документированных **D:M** | JSON `content?: string/null` (до 2000), `allowed_mentions?: object/null`, `flags?: int/null` (изменять можно `SUPPRESS_EMBEDS`), `attachments?: partial Attachment[]/null`; multipart см. ниже **D:M**. `embeds` и `components` документация запрещает пользовательским аккаунтам | Объект `Message` **D:M** |
| Удалить сообщение | `DELETE` **D:M** | `/channels/{c}/messages/{m}` **D:M** | Нет документированных **D:M** | Нет **D:M** | `204`, пусто; удаление чужого сообщения в guild требует `MANAGE_MESSAGES` **D:M** |
| Отправить файл multipart вместе с сообщением | `POST` **D:M,R**; для edit `PATCH` **D:M** | `/channels/{c}/messages` либо `/channels/{c}/messages/{m}` для edit **D:M,R** | Нет документированных **D:M** | `multipart/form-data`: `payload_json` — строка JSON тела сообщения без байтов файла; `files[0]`…`files[n]` — бинарные части с filename; `attachments` в JSON задаёт ID соответствующей части и metadata **D:R**; S содержит `payload_json` и `files[` | `Message` **D:M**. Это общая multipart-форма; доступность прямой загрузки для user-account не подтверждена B, а примечания D:M требуют предварительную cloud-загрузку |
| Подготовить cloud-вложения | `POST` **D:U** | `/channels/{c}/attachments` **D:U**; S содержит `/attachments` | Нет документированных **D:U** | JSON `files: [{id?: snowflake/null, filename: string, file_size: int, is_clip?: bool, original_content_type?: string}]`, 1–10 файлов **D:U** | Обёртка `{attachments: [{id: snowflake/null, upload_url: string, upload_filename: string}]}` по примеру **D:U**; не голый массив |
| Загрузить байты cloud-вложения | `PUT` **D:U** | Точный `upload_url` из предыдущего ответа; отдельный storage URL **D:U** | Уже включены в выданный URL **D:U** | Сырые байты файла, **не multipart** **D:U** | Документация не задаёт точную схему/единственный код успешного ответа storage. Затем создать/изменить сообщение с `attachments: [{id, filename, uploaded_filename: upload_filename}]` **D:U** |
| Поиск в guild | `GET` **D:M** | `/guilds/{g}/messages/search` **D:M**; S содержит `/messages/search` | Общая схема поиска ниже **D:M** | Нет **D:M** | SearchResult либо `202` indexing-pending, см. ниже **D:M** |
| Поиск в приватном канале | `GET` **D:M** | `/channels/{c}/messages/search` **D:M** | Общая схема поиска ниже, без `channel_id` **D:M** | Нет **D:M** | SearchResult либо `202` indexing-pending **D:M**. Документация описывает этот endpoint именно для private channel; guild-channel ищется guild endpoint с `channel_id` |
| Отметить сообщение прочитанным (ack) | `POST` **B**, **D:A** | `/channels/{c}/messages/{m}/ack` **B: 0x1658757e**, **D:A** | Нет документированных **D:A** | **B:** `token: string/null` всегда, `last_viewed?: int`, `flags?: int` (маршрут `0x1658757e`); второй маршрут ack `0x1658713c` шлёт `{manual: true, mention_count: int}`. **D:A:** token необязателен в серверном контракте; единицы last_viewed — дни с Discord epoch **D:A**, не B; ответ `{token}` байтом не доказан | JSON `{token: string/null}` **D:A**; нельзя требовать только пустой `204` |
| Индикатор набора | `POST` **D:C** | `/channels/{c}/typing` **D:C**; S содержит `/typing` | Нет документированных **D:C** | Нет **D:C** | Обычно `204`, пусто; при per-user cooldown — `200` с `{message_send_cooldown_ms?: number, thread_create_cooldown_ms?: number}` **D:C** |

Для emoji используется percent-encoding UTF-8 как одного path segment: Unicode emoji либо custom `name:id`. `reaction_type` в пути удаления — 0 regular / 1 burst. В проверенной странице D:M удаление **содержит** этот сегмент; совместимость варианта без него с Phoenix или текущим API здесь не установлена.

Планируемый контракт `upload_attachment(multipart)` — **`POST /channels/{c}/messages`**, бинарная часть **`files[0]`** плюс **`payload_json`**, возвращает **`Message`**. Он основан на общей документации D:M,R и не восстановлен из Phoenix. Отдельный CDN/storage `PUT` относится только к cloud upload, не является реализацией этого multipart-метода и также не подтверждён как поведение Phoenix в данном исследовании.

При редактировании `attachments` — полный список вложений, которые должны остаться после edit (начиная с v10 также новые). `attachments: []` удаляет все; отсутствие поля сохраняет существующие. Не заменять автоматически отсутствующий список пустым. Пользовательская загрузка по примечаниям D:M должна идти через cloud upload; общий multipart-контракт D:R не доказывает, что прямая multipart-отправка доступна текущему user-account. Это существенная неопределённость для реализации `upload_attachment(multipart)`, а не подтверждённый Phoenix-контракт. `POST /channels/{c}/attachments` принимает JSON описаний, а не multipart файла.

Ранее согласованный минимальный набор на основе документации: DM — `{recipients: [id]}`; thread from message — `name` и optional `auto_archive_duration`/`rate_limit_per_user`, без `type`/`invitable`; поиск — `content?: string`, `offset?: int`; ack — `{token: null, last_viewed?: int}`. Это выбор реализации по D, **не точное воспроизведение Phoenix**: найденный 2026-12-13 общий CreateThread всегда сериализует auto_archive_duration и допускает type/location, но не содержит rate_limit_per_user. `token: null` теперь подтверждён B для ack; необязательность token у сервера, единицы last_viewed и ответ `{token: string|null}` остаются D:A.

Для forum/media создание треда без сообщения требует `message: object` с содержимым стартового сообщения; `applied_tags?: snowflake[]` (до 5). Ответ может дополнительно содержать ключ `message`. Это отдельный случай общего `/threads`; простой public/private thread API не должен молча применять его к forum/media. Поля аналитического контекста в таблицу намеренно не включены.

Документированная схема query поиска (таблица **D:M**; независимо восстановленное
поведение Phoenix приведено в разделе #8 ниже):

| Параметры | Типы и ограничения |
|---|---|
| `content`, `contents`, `slop` | `string` до 1024; `string[]` до 100 токенизированных условий; `int` до 100, default 2. Массивы передаются повторением query key, например `contents=...&contents=...` |
| `channel_id`, `author_id`, `mentions`, `mentions_role_id`, `replied_to_user_id`, `replied_to_message_id` | `snowflake[]`; channel_id до 500, author/mentions/roles/replies до 100; channel_id не применим к private search |
| `author_type`, `has`, `embed_type`, `embed_provider`, `link_hostname`, `attachment_filename`, `attachment_extension` | `string[]`; допустимые enum/фильтры — D:M. `embed_provider`, `link_hostname`, `attachment_extension` до 256 символов на значение; filename до 1024; до 100 значений у этих четырёх фильтров |
| `mention_everyone`, `pinned`, `include_nsfw` | `bool`; include_nsfw default false, зависит от разрешений аккаунта |
| `min_id`, `max_id` | `snowflake`; для timestamp-sort могут использоваться вместо offset |
| `limit`, `offset` | `int`, 1–25 default 25; offset до 9975 |
| `sort_by`, `sort_order` | `timestamp` (default) / `relevance`; `asc` / `desc` (default); sort_order не учитывается при relevance |
| `command_id`, `command_name` | `snowflake`, `string` до 32; передавать вместе; документация считает параметры нестабильными |

SearchResult (**D:M**): `{total_results: int, messages: Message[][], doing_deep_historical_index: bool, documents_indexed?: int, channels?: Channel[], threads?: Channel[], members?: ThreadMember[]}`; исходный ответ также содержит `analytics_id: string`, который для функционального контракта можно игнорировать. Message в поиске не содержит `reactions`, может иметь `hit: bool`. Не уплощать вложенный массив при десериализации. `202` возвращает `{message: string, code: 110000, documents_indexed: int, retry_after: number}`; это ожидание индекса, не успешный пустой SearchResult. Число результатов ненадёжно при параллельных изменениях; размер страницы может быть меньше limit.

Минимальные модели ответов (**D:C,M**, поля могут зависеть от endpoint): DM `Channel` — `id`, `type` (1 DM, 3 group), `recipients: partial User[]`, `last_message_id?: snowflake|null`; тред — `id`, `type` (10/11/12), `guild_id?`, `parent_id?`, `owner_id?`, `name?`, `thread_metadata?` (`archived`, `auto_archive_duration`, `archive_timestamp`, `locked`, `invitable?`), `member?`, счётчики. Не считать поля общего Channel обязательными для всех его типов. `Message` и `User` — соответствующие объекты D:M и D:C по ссылкам структуры.

Подтверждения и пределы реверса:

- Первым проверен `phoenix-audit/phx.strings`: целевые фрагменты `/users/@me/channels`, `/threads`, `/thread-members`, `/messages`, `/reactions`, `/attachments`, `/messages/search`, `/ack`, `/typing`, `payload_json`, `files[`. Общие поля вроде `recipient_id` и `auto_archive_duration` не связывались с endpoint без дополнительных подтверждений.
- Затем `phoenix-audit/re/functions.tsv`: `routes/threads.rs` vaddr `0x165df229` (446 B, line 387), `0x165df3e7` (446 B, line 357), `0x165dfe82` (441 B, line 343), `0x165e003b` (475 B, line 373); `routes/search.rs` `0x1655c49d` (967 B, line 40), `0x1655c864` (707 B, line 123); `routes/read_states.rs` `0x165a2529` (502 B, line 31); `routes/attachments.rs` `0x165385cd` (838 B, line 238), `0x165391a3` (1663 B, line 118); `endpoints.rs` `0x151e1320` (2432 B, line 536), `0x1506f9a0` (576 B, line 625).
- Первоначальный headless-процесс Ghidra, readOnly/noanalysis, скрипт `re/scripts/Decompile.java`: адрес Ghidra = vaddr + **0x100000**. Шесть функций декомпилированы, пять (`search` ×2, `attachments` ×2, `endpoints:536`) завершились ошибками overlapping instructions. Это состояние первой попытки; результаты повторного исследования 2026-12-13 приведены ниже.
- В `0x165df3e7` формат пути расположен по Ghidra `0x01896740`: `/channels/{}/threads`; в `0x165e003b` по `0x0197af65`: `/channels/{}/messages/{}/threads`. Байты этих строк дополнительно прочитаны по ELF LOAD mapping с вычитанием base. Эти две привязки подтверждают пути, но не JSON-поля и не HTTP-коды. Числовые discriminant в request-builder не трактовались как HTTP-метод без проверки enum.
- `0x165dfe82` форматирует `/channels/{}/thread-members/@me/settings`, поэтому его нельзя выдавать за join/leave. Неопределённости первоначального разбора `0x165df229`, `0x165a2529` и `endpoints:625` сняты повторным исследованием 2026-12-13 ниже; ограничения серверных контрактов сохраняются.
- Указание на `/tmp/opencode/dc-core2/` относилось к первой сессии; эти исторические материалы в повторном исследовании не использовались. Результаты 2026-12-13 сохранены здесь, временные материалы новой сессии удаляются перед отчётом. Сетевое поведение, разрешения и актуальность endpoint не проверялись вживую; неизвестное в бинарнике заменено явно обозначенной документацией, а не предположением.

Источники docs.discord.food (прочитаны в указанную дату):

- **C**: [Channels](https://docs.discord.food/resources/channel#list-private-channels), разделы Create Private Channel, Create Thread from Message, Create Thread, Join/Leave Thread, Trigger Typing Indicator и Channel Object.
- **M**: [Messages](https://docs.discord.food/resources/message#search-guild-messages), разделы Search Channel Messages, Create/List/Delete Reactions, Edit/Delete Message, Create Message, Attachment Object.
- **R**: [Reference / Uploading Files](https://docs.discord.food/reference#uploading-files).
- **U**: [Cloud Uploads / Create Message Attachments](https://docs.discord.food/topics/cloud-uploads#create-message-attachments). Формулировка «returns an array» расходится с JSON-примером-обёрткой `attachments`; таблица следует примеру, расхождение сохранено явно.
- **A**: [Read State / Acknowledge Message](https://docs.discord.food/topics/read-state#acknowledge-message).

## REST: треды, messages-log и message ack — 2026-12-13

Повторно прочитаны инструкции GNU objdump/Capstone, ELF `.rela.dyn`,
`.eh_frame_hdr` и `functions.tsv`, без запуска клиента, сетевых запросов и
изменения Ghidra-проекта. Все адреса ниже — **ELF vaddr**, в Ghidra прибавлять
`0x100000`. Нулевой GOT в файловом образе не означает отсутствующего вызова:
его цель восстанавливается по addend `R_X86_64_RELATIVE`.

Методы проверены по парсеру `0x17008faf`: сравнение с `POST` по `0x17008fe1`
ведёт к discriminant 2 (`0x17009136`), с `PATCH` (`0x05d5f522`, 5 байт)
по `0x1700908b–0x170090a0` — к 8 (`0x17009140`). Константы методов
`0x019819b0` и `0x01985b78` начинаются соответственно с 2 и 8; копирование
представления в request builder проверено по `0x166163d8`. Значения enum
не взяты из предполагаемого порядка вариантов внешней библиотеки.

### #11 — общий CreateThread у двух путей

`0x165df3e7` строит **POST /channels/{c}/threads**, а `0x165e003b` —
**POST /channels/{c}/messages/{m}/threads**. Форматы пути по ELF
`0x01796740`/`0x0187af65` — компактные строки Rust с управляющими байтами,
а не буквальные C-строки с `{}`. Вызовы `0x165df43b` и `0x165e00a9`
идут через GOT `0x18bfc378` к **одному сериализатору `0x16370f45`**.
Имя структуры `CreateThread` (`0x0428b5a3`, длина 12); метод POST передаётся
по `0x165df537`/`0x165e01a5` перед общим конструктором `0x162fbb68`.

| JSON-ключ | Строка ELF; длина | Привязка | Поведение сериализатора |
|---|---|---|---|
| `name` | `0x01913328`; 4 | ключ `0x16370fc7`, вызов `0x16370fd7` | Всегда, JSON string; цепочка `0x17cc12e0 → 0x17c54e00` |
| `type` | `0x01913e08`; 4 | проверка `0x16370f5a–0x16370f64`, ключ `0x16370fec` | Optional, пропуск при word body+0x34 = `0xfffe`; при наличии JSON integer из u16, без null |
| `auto_archive_duration` | `0x055936ef`; 21 | ключ `0x16371008`, вызов `0x16371015` | Всегда на успешном пути, JSON integer из dword body+0x30 (`0x17cc1970 → 0x17ce1870`) |
| `location` | `0x018fb4d8`; 8 | проверка `0x16370f6b`, ключ `0x1637104d`, гейт `0x16371043` | Optional JSON string, пропуск при qword body+0x18 = -1; цепочка `0x1622838f` (null при -1) → `0x11dcfc66` → `0x11301955` (serde string) |

Полный успешный путь `0x16370f45–0x1637109e` содержит ровно эти четыре ключа.
`rate_limit_per_user`, `invitable`, `message`, `applied_tags` в нём отсутствуют.
Это отличается от схемы D:C; нельзя выдавать поля документации за сериализацию
Phoenix. Нельзя гарантировать отсутствие `type` в message-based вызове: обе
функции используют один сериализатор, значения всех вызывающих мест не разобраны.
Обязательность `auto_archive_duration` здесь — поведение сериализатора, не
требование сервера. `location` — **необязательная JSON-строка** (не объект/int/enum),
пропускается при sentinel -1; её смысловое содержимое (snowflake vs произвольная
строка) **не установлено статическим анализом, нужен живой трафик**. Диапазоны,
дефолты и фактические значения остальных полей также не установлены.

### #12 — PATCH треда через /channels/{c}

`0x165df229` форматирует `/channels/{c}` (`0x0179be47`), вызывает
`[0x18bfc370] → 0x16371260` по `0x165df27d`, передаёт PATCH-константу
`0x01985b78` по `0x165df379` и общий конструктор по `0x165df38e`.
Имя сериализатора — **ThreadPatch**, `0x06624617`, длина **11 — длина имени,
не число полей**. В успешном пути найдено **12** условных записей:

| Ключ | Загрузка ключа ELF | Условие отсутствия во внутреннем body |
|---|---|---|
| `name` | `0x16371386` | qword +0x10 = -1 |
| `archived` | `0x163713ae` | byte +0x7a = 2 |
| `locked` | `0x163713d5` | byte +0x7b = 2 |
| `invitable` | `0x163713fe` | byte +0x7c = 2 |
| `auto_archive_duration` | `0x16371427` | dword +0x58 = 0 |
| `applied_tags` | `0x16371451` | qword +0x28 = -1 |
| `flags` | `0x16371477` | qword +0x00 = 0 |
| `rate_limit_per_user` | `0x163714a3` | dword +0x60 = 0 |
| `bitrate` | `0x163714cc` | dword +0x68 = 0 |
| `user_limit` | `0x163714f1` | dword +0x70 = 0 |
| `rtc_region` | `0x16371517` | qword +0x40 = -2 |
| `video_quality_mode` | `0x1637153c` | byte +0x78 = 0 |

Вызов из `ops/threads.rs:739`, `0x0d63d5ad → [0x18976c78] → 0x165df229`,
дополнительно согласуется с назначением. Типы всех полей и null-семантика
полностью не восстановлены; ноль в представлении Option не означает автоматически
пропуск пользовательского числового значения 0. Это специализация ThreadPatch,
не доказательство полного контракта общего Modify Channel.

### #13 — endpoints.rs:625 и messages-log

`0x1506f9a0` — helper сборки JSON-карты из элементов по 16 байт, без своего URL.
Доказана цепочка `0x158f8420` (`endpoints.rs:622`) по `0x158f848c` →
`[0x18bbf740] → 0x1506b110`, затем `0x1506b1ce → [0x18bbf7d0] → 0x1506f9a0`.
Родитель по `0x158f8788` загружает **`/messages-log/guild-channels/get`**
(`0x01924460`, 32 байта), передаёт POST-константу по `0x158f8781`, body в r8
по `0x158f877a` и вызывает `0x165fcf8d` по `0x158f879a`.

Подтверждено тело:

```text
POST /messages-log/guild-channels/get
{
  per_channel_limit: integer,
  last_synced_message_id_by_channel_id: {decimal_string: decimal_string, ...}
}
```

`per_channel_limit`: строка `0x05d926ce`, 17 байт, сборка по `0x158f84d6–0x158f84f1`,
сериализация `0x158f8500` через `0x17c13230` из byte в JSON integer.
Второй ключ собирается из `0x05d926df`/`0x05d926ef` и суффикса `l_id`, длина
36, сериализация `0x158f8632`. В helper ключ форматируется десятично по
`0x1506fa67`; значение проходит `0x1632ff6d → 0x177da508 → 0x17e6b340`
и становится **строковым** JSON variant, не integer. Параллельный маршрут
**`/messages-log/private-channels/get`** присутствует в строках рядом с
guild-вариантом.

Ответ разбирается внутри endpoint: `0x158f8948` (empty-body ветвь) →
`0x165faefe` (`0x158f89c1`, читает тело по `[rdi+0x38]`/`[rdi+0x40]`, парсит
через `0x17db5120`, обходит через `0x17e28c90` с jump table `0x67e27e4`) →
map-closure `0x1595bf60` (`0x158f8a2a`) → `0x14f378f0`/`0x14f37a00` →
`0x15034540`. Вызывающая функция — `0x15871420` (`ops/background/sync.rs:227`,
вызов по `0x15871644`). **[факт]** Вероятная форма ответа — map по ID канала
со списками сообщений **[вывод]**; точные имена полей и тип элементов
**[не установлено]** (десериализатор — общий serde machinery, элемент не
привязан к общей модели Message). Код успеха, дефолты, лимиты и доступность
endpoint не восстановлены.

### #14 — прямая привязка сериализатора к message ack

В одной ветви async-функции `0x1658757e` (`client.rs:3238`/`routes/read_states.rs`)
`0x165875c0 → [0x18c07210] → 0x165a2529` формирует body в `rbx+0x58`.
Путь по `0x165876e2` берётся из формата `0x0186c9ae`: `/channels/`, `/messages/`,
`/ack`, аргументы из `rbx+0x48`/`rbx+0x50`. Тот же body сохраняется по
`0x1658773f`, передаётся в r8 по `0x165877a1`, вместе с методом POST (discriminant
2, инициализация по `0x165877b6–0x165877ce`) в конструктор `0x165fcf8d`
по `0x16587823`. Таким образом доказан **POST /channels/{c}/messages/{m}/ack**.

Сериализатор `0x165a2529` создаёт только:

- `token` всегда: ключ `0x01b78e6f`, 5 байт, загрузка `0x165a254b`; цепочка
  `0x1622838f` даёт null при sentinel -1, иначе JSON string;
- `last_viewed` опционально: `0x05d464fa`, 11 байт, ключ `0x165a25e6`,
  предикат byte body+0 != 0, JSON integer из qword body+8;
- `flags` опционально: `0x01ab5cf2`, 5 байт, ключ `0x165a2635`,
  предикат byte body+0x10 != 0, JSON integer из qword body+0x18.

`manual`/`mention_count` в этом успешном пути не записываются. Единицы
`last_viewed`, значения битов flags, ограничения и ответ остаются источником
**D:A**, а не результатом этих инструкций. Необязательность token у сервера
также не следует из сериализатора Phoenix, который записывает его всегда.

**Второй маршрут ack** `0x1658713c` (`read_states.rs:110`) отправляет другое
тело: `{manual: true, mention_count: int}` — ключ `manual` `0x1c44cde`
(6 байт, значение `0x8000000000000001` = serde true, `0x165871d3–0x165871fd`),
ключ `mention_count` `0x5d8a9ab` (13 байт, значение из `[rbx+0x328]`,
`0x16587224`), POST через transport `0x165fb968` (`0x1658738d`). Путь тот же
`/channels/{}/messages/{}/ack` (`0x186c9ae`). **[факт]**

Ответ разбирается по цепочке `0x1661a389 → 0x1633241a → 0x1631e6ec →
0x16514822 → 0x17e750b0` (ветвь `0x1658757e`, `0x1658793b`). Поле `{token}`
в ответе байтом **не доказано** (ключ `token` `0x1b78e6f` имеет много xref,
но ни один однозначно не привязан к этому parser); единицы `last_viewed`
(snowflake vs timestamp vs счётчик дней) **не установлены** — сайт заполнения
`[r14+8]` не прослежен.

### REST API prefix — /api/v9 (TODO #16)

Production-конструктор `0x16d98c87` выбирает origin по индексу sil через
таблицу длин `0x01b506c0` и rel32 относительно `0x066e7368`:

| Индекс | rel32 slot | Origin ELF / длина | Встроенный base |
|---|---|---|---|
| 0 | `0x066e7368` | `0x043c8cbc` / 19 | `https://discord.com/api/v9` |
| 1 | `0x066e736c` | `0x049df0f8` / 23 | `https://ptb.discord.com/api/v9` |
| 2 | `0x066e7370` | `0x049df0de` / 26 | `https://canary.discord.com/api/v9` |

Инструкции `0x16d98cc1–0x16d98ce0` форматируют выбранный origin с шаблоном
`0x0183fdb8`, точные байты `c0 07 2f 61 70 69 2f 76 39 00`: argument,
семибайтный литерал `/api/v9`, конец. Декодирование компактного формата
проверено по `0x17f0e060`; результат сохраняется в поле +0x18
(`0x16d98da0–0x16d98dae`). Staging-конструктор `0x16d99839` независимо
копирует `https://staging.discord.co/api/v9` из `0x066e6d18`, длина 33,
по `0x16d99858–0x16d99867`.

Selector `0x16d934cb` вызывает production через `[0x18bb5c30] → 0x16d98c87`
по `0x16d936c7`/`0x16d936e2`, staging через `[0x18c10258] → 0x16d99839`
по `0x16d93a5b`. Есть обработка `LIBDISCORD_API_BASE` и gate developer env
knobs; доступность override не доказана. Это встроенная версия конфигурации,
не наблюдение фактического URL; полная цепочка поля до transport request,
localhost и override-ветки не восстановлены.

### Multipart для user-account (TODO #15, статически опровергнута прямая отправка)

**[факт] Строки `payload_json` (`0x66285de`) и `files[` (`0x18c7eb0`,
`0x5d5eefc`) имеют ровно по одной привязке и обе относятся к
`routes/feedback_reports.rs` (функция `0x16570617`, путь `/feedback-reports`,
форма `payload_json` + `files[` + `logs[`) — это multipart загрузки
feedback-отчётов, а не отправки сообщения.** В маршрутах
`/channels/{c}/messages` нет ни одной ссылки на `payload_json`/`files[`.
Путь вложений в сообщении у Phoenix — cloud upload:
POST /channels/{c}/attachments → слоты {id, upload_url, upload_filename} →
storage PUT (модуль `cloud_upload`, фция `0xd805ec1`, вызовы из
`ops/media.rs` `0xcb50e44`) → создание сообщения с id/upload_filename.
**[вывод]** Прямая multipart-отправка сообщения пользовательским аккаунтом
статически не подтверждена; единственный найденный multipart-формат —
feedback-reports. Доступность такого контракта на сервере для user-account
**не установлена, нужен живой тест с реального аккаунта**. Phoenix и
авторизованные API-запросы в этом исследовании не запускались.

## REST: поиск, attachments и thread starter — 2026-12-13 (TODO #8–10)

Повторный разбор Capstone и ELF-релокаций обошёл ошибку Ghidra overlapping
instructions у всех пяти исходных функций. Адреса ниже — ELF vaddr; для
Ghidra прибавить `0x100000`. **B** описывает поведение клиента, не требования
сервера. Полные контракты #8–10 остаются частично открытыми.

### #8 — GET-поиск и отдельный POST tabs

Обёртки `0x1655c49d` (search.rs:40) и `0x1655c864` (:123) используют
`0x1655bc9e`, вызывающий transport `0x165fb968` по `0x1655c068`.
Конструктор `0x16622c07` (search-query/query.rs:222) выбирает:

| Selector | Метод и путь B | Привязка |
|---|---|---|
| 0 | `GET /guilds/{g}/messages/search` | Формат `0x018ea35e`, query-builder `0x16622ca6` |
| 1 | `GET /channels/{c}/messages/search` | Формат `0x018063c2`, query-builder `0x16622c68` |
| Остальная ветвь | `POST /users/@me/messages/search/tabs` | Путь `0x0662ca1b`, загрузка `0x16622cef`; POST по `0x16622eb3` |

Оба GET вызывают `0x16621f1b`; на успешном пути до `0x166227d9` установлены:

| Query-ключи B | Форма и условие | Инструкции ELF |
|---|---|---|
| `content` | Непустая строка после helper `0x0ac5de15` | Проверка `0x16621f68–0x16621f70`, ключ `0x16621f82` |
| `author_id`, `mentions`, `replied_to_user_id`, `mentions_role_id`, `channel_id` | Повторяемые десятичные ID, пустые списки пропускаются | Ключи `0x16621fe0`, `0x16622031`, `0x1662207d`, `0x166220bd`, `0x166221cb`; ID-helper `0x16624585` |
| `has`, `author_type`, `link_hostname`, `attachment_extension`, `attachment_filename` | Повторяемые строковые фильтры | `0x1662231a`, `0x1662233d`, `0x16622360`, `0x16622383`, `0x166223a6` |
| `pinned` | Повторяемые bool из списка | Ключ `0x16622479`, цикл `0x16622489–0x166224d8` |
| `mention_everyone` | Optional bool, sentinel 2 пропускается | `0x166224e5`, ключ `0x166224fa` |
| `min_id`, `max_id` | Optional ID, десятичные строки | Проверки `0x16622538`/`0x16622591`, ключи `0x16622553`/`0x166225ad` |
| `include_nsfw` | Optional bool, sentinel 2 пропускается | `0x166225f1`, ключ `0x16622606` |
| `sort_by`, `sort_order` | Пары `timestamp/desc`, `timestamp/asc`, `relevance/desc` | Таблицы `0x186d5c48`/`0x186d5c60`, ключи `0x1662267c`/`0x166226c5` |
| `offset` | Всегда, unsigned clamp сверху до **9975** | `0x16622703–0x16622710`, ключ `0x16622724` |
| `attempts` | Если аргумент builder edx != 0, десятичное число | `0x1662275d–0x166227a7`, строка `0x01901d10`, 8 байт |

Общий builder не доказывает приём `channel_id` сервером private-channel
endpoint. GET `limit` и `track_exact_total_hits` в этом успешном пути не найдены.
Диапазоны фильтров, отрицание, server defaults и аргументы всех callers не
восстановлены; дополнительные поля D:M не объявляются сериализацией Phoenix.

POST tabs — полный body **[факт]**, конструктор `0x16622c07` (query.rs:222)
собирает filters через `0x16620fb2` (query.rs:236) и оборачивает их:

```text
POST /users/@me/messages/search/tabs
{
  "tabs": { "messages": <filters> },
  "track_exact_total_hits": <bool, всегда>,
  "include_nsfw"?: <bool, пропуск при sentinel 2>,
  "channel_ids"?: [snowflake u64, ...]   // пропуск при пустом списке
}
```

Ключи обёртки `0x16621c5e` (query.rs:286): `tabs` (`0x1908670`, 4),
`track_exact_total_hits` (`0x662c9f9`, 22, bool из byte [r15+0x144]),
`include_nsfw` (`0x662ca0f`, 12, byte [r15+0x147]), `channel_ids`
(`0x559e7f8`, 11, qword [r15+0xc0]==0 → пропуск; массив u64 через
`0x16620a01`). Filters — 16 ключей сериализатора `0x16620fb2` плюс два
скаляра из конструктора:

| Ключ filters | Тип | Источник |
|---|---|---|
| `sort_by`, `sort_order` | single string | таблицы `0x186d5c48`/`0x186d5c60`: timestamp/desc, timestamp/asc, relevance/desc |
| `content` | single string, при непустом | [r12+0x128], helper `0xac5de15` |
| `author_id`, `mentions`, `replied_to_user_id` | ARRAY snowflake | сериализатор `0x17c12e10` |
| `mentions_role_id`, `has`, `author_type`, `link_hostname`, `attachment_extension`, `attachment_filename` | ARRAY string | сериализатор `0x17c12e20` |
| `pinned` | single bool (any из Vec) | [r15+0xd0/0xd8], пропуск при пустом |
| `mention_everyone` | single bool, sentinel 2 | byte [r15+0x145] |
| `min_id`, `max_id` | single snowflake-string | [r15+0]/[r15+0x10], флаги 1 |
| `offset` | int, clamp до 9975 | dword [r14+0x140] |
| `limit` | int **= 25** | константа (байт `0x19`, `0x16622dc4`) |

### Ответы поиска: per-field типы (дополнение 2026-12-13)

**[факт]** Matcher `0x1661d6ac` + десериализатор `0x1661dcc2` (jump table
`0x662c8f8`) задают поля RawSearchResults и их JSON-типы: `total_results` int,
`messages` array of arrays, `threads`/`members`/`channels` array,
`analytics_id` string?, `doing_deep_historical_index` bool,
`documents_indexed` int?, `cursor` string?. **[факт]** Ответ tabs:
внешние ключи `tabs`/`analytics_id`/`doing_deep_historical_index`/
`documents_indexed` (matcher `0x1661d7f0`); tabs map ключи
**messages/media/pins/links/files** (`0x1661d88a`), каждое значение парсится
как полный RawSearchResults (`0x1661f79f → 0x166207bc → 0x1661dcc2`).
**[факт]** 202 обрабатывается только через **HTTP header retry-after**
(`0x1655c1df`, строка `0x01936d6d`); snake_case `retry_after`
(`0x65b9a71`) относится к общей структуре ошибок FormErrors, а литерала
`code:110000` в бинарнике нет — JSON-поля 202-ответа остаются D:M.

### Ответы поиска: GET и tabs

`0x16622fda` отдельно проверяет HTTP **202** по `0x16622fec`, вызывает
`0x16622a99` по `0x16622ff6`. Общий HTTP-helper извлекает **header retry-after**
(`0x1655c1df`, строка `0x01936d6d`, вызовы `0x1655c1e9`/`0x1655c1fb`),
`0x16622a99` превращает floating-point значение в duration. **[факт] JSON-поля
`retry_after`/`code:110000` в этом пути не парсятся** (см. выше); как wire-схема
они остаются D:M.

GET response: `0x16622fda → 0x1661d5d0 → 0x1661d42b → 0x1661d69a →
0x1661dcc2`. Matcher `0x1661d6ac` распознаёт **RawSearchResults**:
`total_results`, `messages`, `threads`, `members`, `analytics_id`,
`doing_deep_historical_index`, `documents_indexed`, `cursor`, `channels`.
Отсутствующий total_results получает 0, несколько коллекций допускают
пустой default. Per-field JSON-типы восстановлены выше; обязательность
отдельных полей и defaults, кроме total_results, не установлены.

Для messages цепочка `0x16620867 → 0x1661d946 → 0x1661d078 → 0x1661db60 →
0x1661d98f` требует внешний JSON array; элементы через `0x11dcd930 →
0x17cdb2b0 → 0x17c590f0` также требуют `[` (`0x17c5912e`). **Два уровня
array подтверждены**, но конечные элементы и соответствие общей Message
не доказаны; поля Message/hit остаются D:M. `0x1661d078` преобразует данные,
поэтому внутреннюю модель нельзя автоматически считать wire-схемой.

Selector 2 (`0x1662301a`) использует другую цепочку: `0x16622fda →
0x1661d635 → 0x1661d4de → 0x1661d6a0 → 0x1661ee86`.
Matcher `0x16620672 → 0x1661d7f0` распознаёт внешние `tabs`, `analytics_id`,
`doing_deep_historical_index`, `documents_indexed`; `0x16620717 → 0x1661d88a`
распознаёт tabs map с ключами **messages/media/pins/links/files**.
Parser map `0x1661f79f` вызывает `0x166207bc` для значений; каждое значение
tabs — полный RawSearchResults (см. выше). Handler `0x166237a2` отдельно
различает 200 (`0x166237b2`) и 202 (`0x166237bc`). GET-ответ не обязательно tabs.

### #9 — explicit-media и подготовка upload slots

`0x165385cd` (attachments.rs:238) — **PATCH /channels/{c}/explicit-media**:
формат `0x017faf53`, использование `0x16538620`; JSON-ключ **message_ids**
по `0x16538659`, значение через `0x163300c1` по `0x16538676`.
PATCH-константа `0x01985b78` передаётся по `0x16538705` в transport
`0x165fb968` по `0x1653871b`. Тип message_ids и ответ не восстановлены.
Это отдельная операция, не cloud-upload slots.

`0x165391a3` (attachments.rs:118) — **POST /channels/{c}/attachments**:
формат `0x017a0a71`, использование `0x165394cf`; ключ **files** по
`0x1653951d`, конверсия через `0x163300e1 → 0x165180e8` по `0x1653953d`.
**[факт]** Элементы `files` сериализуются как generic JSON value
(`0x165180e8 → 0x17c3e840 → 0x17c2ddf0`, tagged-union), а не как типизированный
descriptor; строка `file_size` в бинарнике отсутствует как JSON-ключ (все 13
вхождений — тексты ошибок и поля rich-модели Attachment). Поля элементов,
обязательность, null и лимит 1–10 остаются D:U.
POST подтверждён цепочкой `0x1652fd26`: по `0x1652fd6a–0x1652fd7f`
24-байтное представление метода заполнено байтами 2 и передано в
`0x165fcf8d` по `0x1652fde1`; vtable `0x186c6c18+0x18 → 0x16594791`
клонирует метод через `0x166163d8` по `0x165947d3` и передаёт transport
по `0x165947f3`. POST=2 и PATCH=8 проверены по парсеру выше.

Response-цепочка `0x1652fd26 → 0x162f5c11 → 0x16349ccf → 0x1661a52d →
0x16338a35 → 0x1632a650 → 0x1636c7d5 → 0x1649d6eb` ведёт к parser
**AttachmentUploadSlots**. Он требует внешнее **attachments** (matcher
`0x1637ceeb`, missing-field `0x1649d9bc`, duplicate-field `0x1649d9d4`).
Это JSON array (`0x1650955e → 0x163b7200 → 0x1639592d`), элементы читает
`0x164e9c1f → 0x1636c7cf → 0x1649cda6`. **[факт] Поля элемента — все JSON
string: `id` (`0x1936806`, Option sentinel -2), `upload_url` (`0x6623142`,
sentinel -1), `upload_filename` (`0x19b5d0a`, sentinel -1)**; имена полей
подтверждены в missing-field ветках `0x1649d4cb/0x1649d4b5/0x1649d4c0`.
Обёртка `{attachments:[{id, upload_url, upload_filename}]}` закрыта B.

Storage PUT достижим: модуль `cloud_upload` (`0xd805ec1`, 4227 байт;
вызовы из `ops/media.rs` `0xcb50e44`), метод PUT распознан парсером, а
`upload_url`/`upload_filename` из слота пробрасываются далее
(`0x164c8b43` и др.). **[вывод]** Стандартная последовательность: POST
attachments → PUT сырых байтов на `upload_url` → создание сообщения с
{id, filename, uploaded_filename}. Точная конструкция PUT-запроса
(method + upload_url + raw body) внутри `0xd805ec1` до одной инструкции
**не доведена** [не установлено]. Multipart и серверные коды здесь не разобраны.

### #10 — endpoints.rs:536: thread starter через список сообщений

`0x151e1320` — helper поиска стартового сообщения треда, не отдельный endpoint.
По `0x151e1410` вызывает `0x15190dc0` (client.rs:3266), который использует
формат **/channels/{}/messages** (`0x018a8eda`, использование `0x15190fe5`)
и передаёт запрос через `0x150d1900` по `0x151910d5`. Общий list-builder
содержит query limit/before/after/around (`0x15190e6e`, `0x15190f99`,
`0x15190f1b`, `0x15190f5a`). **[факт] Selector 3 = `around`**: jump table
`0x5d7d21c` декодирована — idx0→limit (`0x15190e9d`), idx1→before
(`0x15190f79`, ключ `0x192eb57`), idx2→after (`0x15190efb`, ключ `0x192eb5d`),
idx3→around (`0x15190f3a`, ключ `0x192eb62`, 6 байт); у исходного вызова
selector 3 записан по `0x151e135e`, ID из `[rbx+0x18]` по `0x151e135a`.
Запрос этого вызова: **GET /channels/{c}/messages?limit=1&around={m}**
(limit=1 — **[вывод]**: `mov word [rbx+0x3d8],0x100` по `0x151e1379` даёт
байт 1; другие вызовы list-builder могут передавать иное).

**[факт]** Результат — Vec сообщений (stride `0x2b0`, `0x151e1846`), ID
каждого сравнивается с целевым по +0x1e8 (`0x151e18c2`); найденное сообщение
копируется и уходит в `0x1554b9c0` (`ops/threads.rs:434`, tail call
`0x151e1af1`). Строка **thread starter parent** загружается по `0x151e1793`
из `0x05d93cba` — это tracing-м label, не wire-поле. **[вывод]** Helper
возвращает стартовое сообщение треда (ID треда = ID его starter message).
Ветви ошибок и отсутствие записи не восстановлены. **Пункт #10 закрыт.**
