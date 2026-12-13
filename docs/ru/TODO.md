# TODO: вопросы по Phoenix (обновлено 2026-12-13)

Исходные номера сохранены: ниже закрытые вопросы и открытые остатки повторного
статического исследования. Каждый пункт указывает результат и его пределы.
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
2. **1–3 служебных байта перед первым zstd-фреймом** (`bVar19`/`uVar13` в
   функции `0x162853e0`, `protocol/gateway.md`, раздел «Ещё не разобрано»).
   Прежняя гипотеза dictionary ID/skippable marker опровергнута: стандартный
   трёхбайтовый zstd Block_Header — закрыто, см. protocol/gateway.md:71.
3. **Коды закрытия (close codes) Gateway** — частично разобраны 2026-12-13:
   доказаны числовые ветки, 4004 и fallback 1007. Полный перенос reason enum
   в formatter и окончательная retry policy открыты; см. protocol/gateway.md.
4. **Расхождение дефолта.** Реальный клиент согласовал
   `compress=zstd-stream` в имеющемся захвате **Electron** (`protocol/gateway.md`);
   прежняя запись о discord_core: `Compression::default()` — `None`
   (`crates/gateway/src/config.rs`). Разобраться в выборе default и необходимости
   его изменения — внешняя интеграционная задача:
   discord_core в этой сессии не читался и не изменялся. Default Phoenix
   имеющимся захватом Electron не доказан.

## HTTP-заголовки

5. **`X-Fingerprint` — частично.** Установлены reader optional HTTP state и
   условное добавление заголовка. Серверный источник Phoenix не прослежен:
   не установлено статическим анализом, нужен живой трафик либо разбор writer.
6. **`X-Discord-TC`** — назначение аббревиатуры не установлено.
   Повторный подход к xref дал частичный результат: доказана цепочка
   experiments/api_request_tc → identity → header. Расшифровка, назначение и
   фактическое значение открыты; Electron sl-v1 не перенесён в Phoenix.
7. **Точные значения `Sec-Fetch-Mode`/`Sec-Fetch-Dest`** (`cors`/`empty`) —
   в первоначальном разборе были best-effort.
   Значения empty/cors/same-origin привязаны к конкретным записям условной
   группы — закрыто, см. protocol/http.md:163. Безусловная отправка не доказана.

## HTTP routes / REST (`protocol/http-routes.md`)

8. **Схема query поиска — частично восстановлена.** Capstone обошёл ошибку
   overlapping instructions обеих функций. Доказаны два GET-пути, большая
   часть query, отдельный POST tabs, HTTP 202/header retry-after и два уровня
   массива messages. Полные POST filters/tabs, конечные типы ответов,
   defaults/null и серверные ограничения открыты; см. protocol/http-routes.md:236.
9. **Attachments (`0x165385cd`, `0x165391a3`) — частично восстановлены.**
   Инструментальная преграда снята: PATCH explicit-media/message_ids и POST
   attachments/files, обёртка ответа attachments[]. Типы элементов, часть
   response и дальнейшая upload-последовательность открыты; см. protocol/http-routes.md:307.
10. **`endpoints.rs:536` — частично восстановлен.** Инструментальная преграда
    снята; helper получает thread starter через messages-list и сравнение ID.
    Точный pagination-query, ошибки и полная форма результата открыты;
    см. protocol/http-routes.md:335.
11. **JSON-поля внутри функций создания тредов** (`0x165e003b`, `0x165df3e7`)
    восстановлены: общий CreateThread, name/auto_archive_duration/type?/location?
     — закрыто, см. protocol/http-routes.md:89. Схема location, значения и
    серверные ограничения остаются неизвестными.
12. **`0x165df229` форматирует общий `/channels/{}`** — какая именно это
    операция установлена: PATCH треда с 12 условными полями ThreadPatch
     — закрыто, см. protocol/http-routes.md:116.
13. **`endpoints.rs:625` не дал читаемого целевого контракта** — не ясно,
    какой это endpoint вообще. Доказан helper POST /messages-log/guild-channels/get
     и два поля тела — закрыто, см. protocol/http-routes.md:145. Ответ не восстановлен.
14. **Привязка `0x165a2529` именно к message-ack endpoint не доказана** —
    подтверждены только сериализуемые поля (`token`, `last_viewed`, `flags`),
    не сам endpoint. Теперь доказана общая ветвь serializer/body/path/request
     — закрыто, см. protocol/http-routes.md:172. Ответ и единицы полей остаются D:A.
15. **Доступность прямой multipart-отправки файла для user-аккаунта** (не
    bot) не подтверждена ни докой, ни бинарником (строка 33) — нужен живой
    тест или трафик с реального аккаунта.
16. **Версия REST API prefix у Phoenix не установлена** (шапка документа,
    строка 3). Встроенные production/PTB/Canary/staging constructors дают /api/v9
     — закрыто, см. protocol/http-routes.md:196. Runtime override и URL на проводе
    этим не доказаны.

## Electron vs Phoenix (`compare/electron-vs-phoenix.md`, раздел «Не сделано»)

17. **Полный renderer JS не найден в двух проверенных ASAR Electron 1.0.171.**
    Удалённая загрузка /app доказана вызовом loadURL. Публичный web JS прочитан;
    цепочки desktop properties/header setters сравнены статически. Полное
    построчное REST/Gateway сравнение и точный JS локальной версии открыты;
    см. compare/electron-vs-phoenix.md. «Никогда не лежал на диске» не доказано.
18. **Прямое сравнение заголовков и client-identifying свойств** между
     Electron и Phoenix — частично выполнено статическое сравнение:
    исправлены заявления об уникальных Linux metadata и локальном UUID
    Installation ID. Wire headers/runtime UA/guards Phoenix требуют трафика;
    см. compare/electron-vs-phoenix.md.

## Трафик — самый быстрый путь закрыть половину списка

19. **Живой трафик с Phoenix не снимался вообще** (SSLKEYLOGFILE/mitmproxy) —
     всё расследование Phoenix статическое. В этой сессии клиент также не
     запускался. Живой трафик нужен для оставшихся значений/условий пунктов
     1, 5, 6, 15; #7 закрыт статически. Старый захват относится к Electron.
20. **Встроенный захват: env-путь не включает его, общий отказ всей сборки
    не доказан.** Найдены Requests UI, Record/Record bodies/HAR/JSON и общий
    guard операций с ошибкой staff/developer builds. Работающий способ для
    обычного аккаунта не установлен статическим анализом, нужен живой трафик
    и проверка UI; см. protocol/capture.md:20. Пункт остаётся открытым.

## Не RE, а интеграция — заметить отдельно

21. `fetch_remote_client_info()` в `crates/http/src/client_info.rs` тянет
    build number с `discord.com/app`, но нигде в крейтах не вызывается
    автоматически — вызывающая сторона должна сама дёрнуть его и передать
    `build_number` в `SuperProperties`, иначе поле остаётся `0`. Не находка,
    а напоминание проверить интеграцию. Вне scope этой задачи: discord_core
    не читался и не изменялся; прежнее описание вызовов здесь не перепроверялось.
