# TODO: вопросы по Phoenix (обновлено 2026-12-13)

Исходные номера сохранены: ниже закрытые вопросы и открытые остатки повторного
статического исследования и захвата до входа. Каждый пункт указывает результат и его пределы.
Если доказательств нет, явно фиксировать «не установлено», не угадывать.
Закрытые пункты сохранены; частичный результат не означает закрытия всего
сетевого контракта. Даты и адреса доказательств — в тематических разделах.

## Gateway

1. **Поля IDENTIFY/RESUME в ETF не подтверждены построчно.**
   Прежняя запись о `capabilities`/`presence` в discord_core относится к
   публичной конвенции, НЕ подтверждённой байтом в этом бинарнике
   (см. `protocol/gateway.md:164`, попытка RE уже предпринималась и не дала
   дешёвой зацепки — нет уникальной строки-якоря вроде `"Discord Client"`).
   Самый быстрый путь закрыть вопрос — не доламывать Ghidra-трассировку
   сериализатора с нуля, а снять живой ETF-пейлоад (SSLKEYLOGFILE + разбор
   TLS-дампа реального Phoenix-клиента) и прочитать поля напрямую. Payload
   Electron описывает Electron и не закрывает автоматически схему Phoenix.
    Повторные статические зацепки 2026-12-13 полной схемы не дали.
    Захват до входа схему не проверяет: **нужен вход, пользователь снимает сам**;
    см. [живой захват](protocol/live-capture.md), раздел 6.
2. **1–3 служебных байта перед первым zstd-фреймом** (`bVar19`/`uVar13` в
   функции `0x162853e0`, `protocol/gateway.md`, раздел «Ещё не разобрано»).
   Прежняя гипотеза dictionary ID/skippable marker опровергнута: стандартный
   трёхбайтовый zstd Block_Header — закрыто, см. protocol/gateway.md:71.
3. **Коды закрытия (close codes) Gateway** — частично закрыты 2026-12-13:
   доказаны числовые ветки, 4004 (условная остановка, а не безусловная) и
   fallback 1007. Дополнительно закрыты: перенос reason enum в formatter
   (byte N == name N; значения 4006–4009 совпадают с документацией Discord,
   «корзины» только у 4005 и 4010–4014), формула backoff
   `clamp(trunc(delay*jitter), min, base)` с jitter из [1.0, 3.0] и
   `retry_at_ms = now + delay`. Открыты: числовые min/base, producer
   byte 9 (TlsUnavailable), единицы retry_at_ms, смысл полей S+0x180/S+0x420;
   см. protocol/gateway.md.
4. **Закрыто: дефолт zstd-stream.** `Compression::default()` выбирает `ZstdStream`,
   как в имеющемся захвате **Electron** (`protocol/gateway.md`).

## HTTP-заголовки

5. **`X-Fingerprint` — частично.** Установлены reader optional HTTP state и
   условное добавление заголовка. Захват до входа 2026-12-13 подтвердил источник:
   ответ GET /api/v9/experiments?with_guild_experiments=true, первое повторное
   использование — POST /api/v9/science. Источник в этом сценарии закрыт;
   все ветви writer/сохранения остаются открытыми; см. [живой захват](protocol/live-capture.md), раздел 5.
6. **`X-Discord-TC`** — назначение аббревиатуры не установлено.
   Повторный подход к xref дал частичный результат: доказана цепочка
   experiments/api_request_tc → identity → header. Расшифровка, назначение и
   фактическое значение открыты; Electron sl-v1 не перенесён в Phoenix.
   В двух запусках до входа заголовок отсутствовал; отсутствие не закрывает
   вопрос условий отправки. См. [живой захват](protocol/live-capture.md), раздел 5.
7. **Точные значения `Sec-Fetch-Mode`/`Sec-Fetch-Dest`** (`cors`/`empty`) —
   в первоначальном разборе были best-effort.
   Значения empty/cors/same-origin привязаны к конкретным записям условной
   группы — закрыто, см. protocol/http.md:163. Захват подтвердил эту группу
   в REST до входа; безусловная отправка не доказана. См. [живой захват](protocol/live-capture.md), раздел 3.

## HTTP routes / REST (`protocol/http-routes.md`)

8. **Схема поиска — восстановлена.** Capstone обошёл ошибку overlapping
   instructions обеих функций. Доказаны два GET-пути, query, отдельный
   POST /users/@me/messages/search/tabs с полным телом
   `{tabs:{messages:filters}, track_exact_total_hits, include_nsfw?, channel_ids?}`
   (16 ключей filters, limit=25, offset до 9975), per-field типы ответов
   RawSearchResults и tabs (каждая вкладка — полный RawSearchResults),
   HTTP 202 только через header retry-after (JSON code:110000 в бинарнике
   отсутствует) и два уровня массива messages. Открыты: server-side
   ограничения, defaults обязательных полей; см. protocol/http-routes.md.
9. **Attachments (`0x165385cd`, `0x165391a3`) — частично восстановлены.**
   PATCH explicit-media/message_ids и POST attachments с generic-value
   элементами files (`file_size` как JSON-ключ отсутствует). Response закрыт:
   `{attachments:[{id: string, upload_url: string, upload_filename: string}]}`.
   Storage PUT достижим (cloud_upload), но точная конструкция PUT-запроса не
   доведена до инструкций; см. protocol/http-routes.md.
10. **`endpoints.rs:536` — закрыт.** Helper получает thread starter через
    GET /channels/{c}/messages?limit=1&around={m} (selector 3 = around по
    jump table 0x5d7d21c; limit=1 — вывод) и сравнение ID; результат уходит
    в 0x1554b9c0 (ops/threads.rs:434); см. protocol/http-routes.md.
11. **JSON-поля внутри функций создания тредов** (`0x165e003b`, `0x165df3e7`)
    восстановлены: общий CreateThread, name/auto_archive_duration/type?/location?
     — закрыто, см. protocol/http-routes.md:89. `location` — необязательная
    JSON-строка (пропуск при sentinel -1). Семантика location, значения и
    серверные ограничения остаются неизвестными.
12. **`0x165df229` форматирует общий `/channels/{}`** — какая именно это
    операция установлена: PATCH треда с 12 условными полями ThreadPatch
     — закрыто, см. protocol/http-routes.md:116.
13. **`endpoints.rs:625` — частично.** Доказан POST /messages-log/guild-channels/get
     с двумя полями тела и параллельный маршрут /messages-log/private-channels/get.
     Цепочка десериализации ответа найдена (вызов из 0x15871420, sync.rs:227),
     но имена полей и тип элементов не закреплены байтом; см. protocol/http-routes.md.
14. **Message ack — частично.** Доказан POST /channels/{c}/messages/{m}/ack
    (сериализатор 0x165a2529: token всегда, last_viewed?/flags?) плюс второй
    маршрут ack 0x1658713c с телом {manual: true, mention_count}. Ответ {token}
    и единицы last_viewed байтом не доказаны, остаются D:A; см. protocol/http-routes.md.
15. **Прямая multipart-отправка файла для user-аккаунта статически опровергнута**:
    единственное multipart-использование в бинарнике — feedback-reports
    (payload_json + files[ + logs[), вложения сообщений идут через cloud upload.
    Разрешение сервера на прямой multipart для user-account не установлено —
    нужен живой тест. **Нужен вход, пользователь снимает сам**;
    захват до входа этот контракт не проверял.
16. **Версия REST API prefix у Phoenix не установлена** (шапка документа,
    строка 3). Встроенные production/PTB/Canary/staging constructors дают /api/v9
     — закрыто, см. protocol/http-routes.md:196. Захват 2026-12-13 подтвердил
     /api/v9 на проводе для production до входа; runtime override не проверен.
     См. [живой захват](protocol/live-capture.md), раздел 2.

## Electron vs Phoenix (`compare/electron-vs-phoenix.md`, раздел «Не сделано»)

17. **Полный renderer JS в двух проверенных ASAR Electron 1.0.171 — закрыто
    отрицательным результатом.** Исчерпывающий листинг (app 9 файлов/2 JS,
    core 5 файлов/3 JS; SHA-256 архивов и всех 14 entries зафиксированы)
    не содержит web-app JS; renderer грузится удалённо через loadURL на
    discord.com/app. «Никогда не лежал на диске» — факт только для этих двух
    архивов. Полное построчное сравнение с Phoenix открыто;
    см. compare/electron-vs-phoenix.md.
18. **Сравнение заголовков и client-identifying свойств — закрыто для локальной
    ASAR-поверхности отрицательным результатом:** все Discord-заголовки и
    Sec-Fetch-* дают 0 совпадений по всем байтам обоих архивов, User-Agent —
    только Sentry. Ранее исправлены заявления об уникальных Linux metadata и
    локальном UUID Installation ID. Заголовки, runtime UA и JSON properties
    Phoenix до входа сняты; см. [живой захват](protocol/live-capture.md), разделы 3–4.
    Wire headers и guards после входа открыты:
    **нужен вход, пользователь снимает сам**; см. compare/electron-vs-phoenix.md.

## Трафик — самый быстрый путь закрыть половину списка

19. **Захват Phoenix до входа выполнен 2026-12-13**: mitmproxy, изолированный
    Xvfb :97, два успешных наблюдения 25/40 секунд без ввода данных.
    Установлены стартовые запросы, fingerprint, UA/properties, HTTP/TLS;
    см. [живой захват](protocol/live-capture.md). TC не наблюдался, основной
    Gateway не подключался. #1 и #15: **нужен вход, пользователь снимает сам**.
    Старый отдельный захват относится к Electron; полный контракт Phoenix открыт.
20. **Встроенный захват: env-путь не включает его, общий отказ всей сборки
    не доказан.** Найдены Requests UI, Record/Record bodies/HAR/JSON и общий
    guard операций с ошибкой staff/developer builds. Работающий способ для
    обычного аккаунта не установлен статическим анализом, нужен живой трафик
    и проверка UI; см. protocol/capture.md:20. Встроенный Requests UI в захвате
    до входа не проверялся. Для проверки с аккаунтом **нужен вход, пользователь снимает сам**.
    Пункт остаётся открытым.

## Не RE, а интеграция — заметить отдельно

21. **Закрыто: явный `ClientIdentity::with_remote_info(&info)`** применяет полученные
    метаданные релиза; авто-вызова нет по дизайну.
