# Gateway (черновик, только строки и карта функций)

## Установлено по строкам
- Адреса: `wss://gateway.discord.gg`, staging `wss://staging-gateway.discord.co`, вход по QR `wss://remote-auth-gateway.discord.gg/?v=2`.
- Транспортное сжатие: `zstd-stream`, при сбое клиент переподключается с `zlib-stream` (сообщения `gateway: zstd-stream failed; reconnecting with zlib-stream`).
- Есть поле `resume_gateway_url`, сессия сохраняется (`struct StoredSession with 5 elements`).
- Среди имён опкодов: `QOS_HEARTBEAT`, `UPDATE_TIME_SPENT_SESSION_ID`, `REQUEST_CHANNEL_INFO`.
- HTTP-заголовки клиента: `X-Super-Properties`, `X-Discord-Timezone`, `X-Debug-Options`, `Accept-Language`; ответы о лимитах: `x-ratelimit-remaining`, `x-ratelimit-reset`, `x-ratelimit-reset-after`, `x-ratelimit-scope`.

## Где в бинарнике (vaddr)
| Файл | Функции |
|---|---|
| `gateway/src/transport.rs` | `15246440` (63 КБ, основной цикл, предположение), `1594a070` |
| `gateway/src/transport/ws.rs` | `16279b50`, `1627af90`, `1627c3d0`, `1627dbf0` |
| `gateway/src/session.rs` | `1628ec00`, `16290490` |
| `gateway/src/compression.rs` | `16283c40`, `16284800`, `162853e0` |
| `gateway/src/commands.rs` | `162808a0` |
| `client/src/client/connection.rs` | `1512c520` (24 КБ) |

## Проверено на живом официальном клиенте (Electron, 2026-12-12)
Снята расшифровка TLS (SSLKEYLOGFILE) и захват пакетов на тестовой сессии пользователя, из консоли и трафика реального клиента:
```
[GatewaySocket] [CONNECT] wss://gateway.discord.gg, encoding: etf, version: 9, compression: zstd-stream
[GatewaySocket] [CONNECTED] wss://gateway.discord.gg/?encoding=etf&v=9&compress=zstd-stream
[HELLO] heartbeat interval: 41250
```
Эта запись подтверждает **Electron**: `encoding=etf`, `v=9`, `compress=zstd-stream`.
Она не устанавливает параметры живого Phoenix или default другого проекта;
состояние `discord_core` в повторном исследовании не проверялось.

В прежней попытке декомпрессии наблюдались `Unknown frame descriptor` и
`cannot use a decompressobj multiple times`. Эти ошибки сами по себе не
доказывают lifetime фрейма или соответствие фреймов WS-сообщениям. Повторный
разбор Phoenix 2026-12-13 ниже исправляет прежнюю интерпретацию.

Хосты при подключении, подтверждённые трафиком: `gateway.discord.gg`, `discord.com`, `cdn.discordapp.com`, `status.discord.com`, `images-ext-1.discordapp.net`, `latency.discord.media`, `eeu.discord.media` (голосовой медиа-хост).

## Разбор `compression.rs` в Phoenix (2026-12-12)

Первоначально декомпилированы `16283c40`, `16284800`, `162853e0` через Ghidra.
Слот `param_2[0x13]` действительно хранит состояние между вызовами. Однако
прежние выводы о dictionary-ID, FxHash/wyhash, C FFI и сбросе только при reconnect
оказались неверными. Они заменены проверенными инструкциями в разделе
2026-12-13 ниже. Старые `0x1636a740` и `LAB_1638550d` также были опечатками:
ELF-адреса — `0x1626a740` и `0x1628550d`.

### Причина ошибок прежнего декодирования

Без исходного захвата и воспроизведения скрипта точная причина не установлена.
Гипотеза о случайном flush не доказана; конец фрейма внутри сессии поддерживается
кодом Phoenix. Нельзя выводить сетевые границы из одного сообщения Python API.

### Рекомендация для `discord_core`
Сохранять состояние незавершённого zstd-фрейма между порциями входа и учитывать
реальное завершение фрейма, checksum и следующий frame header. Ограничение
«пересоздавать только при reconnect/RESUME» не соответствует разобранному коду.
Границы ETF-документов и WS-сообщений отдельным исследованием здесь не установлены;
интеграционный проект не читался и не изменялся.

## Ещё не разобрано
Точные поля исходящего IDENTIFY/RESUME Phoenix, реальные frame/WS boundaries,
окончательная политика reconnect и полный перенос close reason в события.
Параметры URL выше наблюдались у Electron; живой Phoenix не захватывался.

## Повторный разбор compression и close codes — 2026-12-13

objdump/Capstone, ELF RELA и карта функций; все адреса — ELF vaddr, для Ghidra
прибавить `0x100000`. Клиент не запускался. SHA-256 ELF:
`ab5935e07cdff9e493d915af485018e8e1c0ec574a42cc726619ba39a3c28ba6`.

### #2 — стандартный трёхбайтовый zstd Block_Header

В `0x162853e0` код по `0x1628574a` проверяет наличие трёх байт, читает первый
по `0x16285759`, затем `shr ecx,1; and ecx,3` по `0x16285760/0x16285762`.
Для `H = data[0] | data[1]<<8 | data[2]<<16`:

```text
Last_Block = H & 1
Block_Type = (H >> 1) & 3
Block_Size = H >> 3
```

Type 0 raw, 1 RLE, 2 compressed, 3 reserved. Для RLE wire-порция 4 байта
(3 header + 1 payload, `0x162858df`); для raw/compressed собирается H>>3+3
(`0x162858eb–0x162858fb`). Reserved и размер >128 KiB передаются декодеру
как один заголовок для формирования ошибки. `0x1628594b → [0x18bf5900] →
0x162a41d0` — **ruzstd/decoding/frame_decoder.rs:469**, не установленная C FFI.
Вложенный декодер повторяет разбор (`0x162a437c–0x162a43aa`) и вызывает
`0x162a0030` (block_decoder.rs:89). Last_Block проверяется по `0x16285970`.
Имена полей совпадают со [спецификацией zstd](https://github.com/facebook/zstd/blob/dev/doc/zstd_compression_format.md#blocks);
арифметика и связи проверены в бинарнике. Это блок **внутри фрейма**, не
Phoenix-префикс и не Dictionary_ID/skippable marker.

Настоящий frame header разбирается отдельно: `0x16285598` читает data[4],
`0x162855bf–0x1628562f` использует Single_Segment, длины Dictionary_ID 0/1/2/4
и Frame_Content_Size; `0x16285638` сравнивает magic `0xFD2FB528`.

### Lifetime и checksum — исправление прежних утверждений

После Last_Block ruzstd ставит decoder+0x2a8 (`0x162a452f`), при checksum flag
читает trailer в decoder+0x28c и отмечает decoder+0x288. Внешний код
`0x162854d0–0x16285507` проверяет именно эти поля; после завершения и checksum
вызывает destructor `0x16285514 → 0x1626a740`, ставит sentinel -1
(`0x16285519`), сбрасывает состояние и переходит к следующему frame header
`0x1628554c`. Есть и чтение checksum отдельной следующей порцией.
Доказано сохранение **незавершённого** фрейма, а не бесконечный frame на сессию.
Частота границ в реальном Phoenix не измерялась.

`0x16284800` выполняет finalization **xxHash64, low32**: ротации 1/7/12/18,
константы и avalanche shifts 33/29/32. Прямая связь с checksum:
`0x16285da1` читает trailer, `0x16285dac` вызывает `0x16284800`,
`0x16285db7–0x16285db9` сравнивает low32, несовпадение даёт ошибку.
Это часть проверки zstd content checksum, не несвязанный FxHash/wyhash.

### #3 — числовая классификация закрытия Gateway

Доказана цепочка `0x1594a070` (transport.rs:1103), вызовы `0x1594a7e0/0x1594a984`
→ `[0x18bc9470] → 0x16295a80 → [0x18bf59a8] → 0x162914e0`.
Код берётся как u16 по `0x1594a7cd`, presence-флаг по `0x1594a7d4`.
S ниже — указатель состояния r14 в `0x162914e0`.

| Close code | Адрес ветки | Доказанное действие |
|---|---|---|
| Нет кода | `0x162917b8 → 0x16291821` | reason byte 7, очищает optional S+0x380, сбрасывает S+0x464 |
| 4004 | `0x162917e1` | Отдельные две ветви с reset; подробности ниже |
| 4005 | `0x16291955` | reason byte 8 |
| 4006 | `0x16291983` | reason byte 2 |
| 4007 | `0x1629197b` | reason byte 1 |
| 4008 | `0x1629198b` | reason byte 4 |
| 4009 | `0x16291973` | reason byte 3 |
| 4010–4014 | `0x16291955–0x1629196a` | reason byte 5 |
| 1001 | `0x16291882–0x1629189f` | reason byte 6, увеличивает S+0x464 |
| Прочие | `0x16291955–0x1629196a` | reason byte 8; отдельной классификации 4000–4003/4015+ здесь нет |

Switch 4004–4009 использует signed rel32 table `0x06616ed0`, поэтому поиск
только положительных immediates пропускал коды. Отдельный formatter
`0x0fe7b76c` по таблице `0x04243780`/строковой базе `0x042433a7` сопоставляет:
0 AuthenticationFailed, 1 InvalidSeq, 2 InvalidSession, 3 SessionTimeout,
4 RateLimited, 5 InvalidConfiguration, 6 GoingAway, 7 ConnectionLost,
8 Other, 9 TlsUnavailable. Formatter связан с debug `Closed code reason` /
`Reconnecting code reason in_ms retry_at_ms` через slots `0x1830d460/0x1830d480`.
Reason byte из close handler копируется без изменений (`0x16295b57`,
`0x16295b8f`), поэтому в прослеженном окне **byte N == name N**. Ветвь
handler, порождающая byte 9 (TlsUnavailable), не найдена.

4004 проверяет optional S+0x420 и сравнивает его с S+0x180 через
`0x17e3ef30` (побайтовое сравнение двух heap-объектов, `0x162917fc`);
смысл объектов не восстановлен. При отсутствии/истинном сравнении вызывает
`0x1628ff20`, выдаёт tag=1, byte=0; при ложном сравнении тот же reset и
очистка S+0x420, но tag=0, byte=0, delay=0, дополнительный flag=1. Обёртка
публикует разные variants 12/14; окончательные названия событий не
установлены. Tag=1 ведёт к полному teardown соединения (`0x1594ad1a`),
tag=0 — к продолжению reconnect loop (`0x1594a994`); строка
`gateway closed with non-retryable code ` по `0x1853fd8`. Поэтому
**4004 останавливает reconnect условно, а не безусловно**: остановка при
S+0x420 == null или S+0x420 == S+0x180, иначе повтор с delay 0.

Обычный путь пишет delay-like результат по out+8; формула backoff/jitter
восстановлена ниже (продолжение #3). При S+0x3f0>=5 и S+0x328!=3 очищает
сохранённые поля S+0x1b8/+0x1c8 (`0x162918e5–0x1629191a`). Для 1001 флаг
out+2 равен **count==3**, не >=3; эффект флага и входного r8b не установлен.

1007 при режиме S+0x1b4==3 (`0x16291502–0x16291523`) дополнительно вызывает
host zstd fallback, пишет режим 1 по `0x16291731`; дальше reason byte 8.
Отдельный local decode fallback `0x1628da30` с условием режима 2 пишет режим 1
по `0x1628de01`; вызов из transport loop `0x1524e6b6 → [0x18bc1b28]`.
Разные состояния 2/3 и host/local failures не следует смешивать.

### #3 (продолжение) — reason enum → formatter, backoff и retry policy

Повторная сессия статического разбора (Capstone/objdump, адреса — ELF vaddr):

- **[факт] Соответствие код → имя закрыто.** Handler `0x162914e0` порождает
  reason bytes: 4006→2 (InvalidSession), 4007→1 (InvalidSeq), 4008→4
  (RateLimited), 4009→3 (SessionTimeout), 4005 и прочие→8 (Other),
  4010–4014→5 (InvalidConfiguration), 1001→6 (GoingAway), нет кода→7
  (ConnectionLost), 4004→0 (условно, см. выше). Это **совпадает** с
  документированными значениями кодов Discord (4006 invalid session,
  4007 invalid seq, 4008 rate limited, 4009 session timed out); сворачиваются
  в общие «корзины» только 4005 и 4010–4014. Прежняя заметка о «перепутанных
  кодах» ошибочна и удалена. Byte копируется в событие без трансформации
  (`0x16295b57`, `0x16295b8f`), formatter `0x0fe7b76c` индексирует имя
  напрямую, поэтому byte N == name N. Producer byte 9 (TlsUnavailable)
  **[не установлено]**.
- **[факт] Backoff-движок `0x17e01a00`** (состояние по rdi = &S+0x3d8:
  min@+0, base@+8, current@+0x10, counter@+0x18):
  `delay' = clamp(trunc(delay * jitter), min, base)`,
  `jitter = 2*clamp01(rand) + 1` из диапазона [1.0, 3.0]
  (`0x17e01a1f–0x17e01a3b`; NaN/Inf → 2.0 по `0x17e01a15`). Сброс при
  reconnect: current = min, counter = 0 (`0x1594a875`, `0x1594a86b`).
  Числовые значения min/base **[не установлено]** (инициализируются при
  конструировании). Упакованные double [180.0, 2880.0] по `0x1745930` —
  магия преобразования u64→f64 (0x45340000/0x43340000), **не** лимиты backoff.
- **[факт] retry_at_ms = now + delay**: `0x16295b70` читает монотонные часы
  (`0x178f6358`), `0x16295b76` складывает с delay, результат пишется в поля
  события; debug-строка `Reconnecting code reason in_ms retry_at_ms`
  (`0x4243676`). Единицы (ms vs ns) **[не установлено]**.
- **Итог #3: частично закрыто.** Закрыты перенос reason enum → formatter,
  формула backoff, retry_at_ms и условность 4004; открыты числовые
  min/base, producer byte 9 и точные имена событий/поля S+0x180/S+0x420.

### #1 и #4 — что осталось открытым

Якоря IDENTIFY/RESUME привели к `0x15358b40`: код выбирает текстовую метку
по READY, а не доказывает serializer payload. Проверены commands.rs `0x162808a0`,
StoredSession/resume_gateway_url и guild_versions; исходящая ETF-схема не найдена.
`capabilities`, presence, properties, client_state **не установлены статическим
анализом, нужен живой трафик** Phoenix либо отдельный полный разбор ETF writer.
Electron payload не закрывает контракт Phoenix автоматически.

Default и причины выбора `Compression::default()` в другом проекте не
исследовались: `discord_core` не читался и не изменялся. Поддержка zstd
и fallback в Phoenix не доказывает его runtime default. Это внешняя интеграционная
задача, не закрытая текущим статическим RE.
