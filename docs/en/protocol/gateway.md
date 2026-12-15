# Gateway (draft, strings and function map only)

## Established from strings
- Addresses: `wss://gateway.discord.gg`, staging `wss://staging-gateway.discord.co`, QR login `wss://remote-auth-gateway.discord.gg/?v=2`.
- Transport compression: `zstd-stream`; on failure, the client reconnects with `zlib-stream` (messages `gateway: zstd-stream failed; reconnecting with zlib-stream`).
- The `resume_gateway_url` field exists; the session is stored (`struct StoredSession with 5 elements`).
- Opcode names include: `QOS_HEARTBEAT`, `UPDATE_TIME_SPENT_SESSION_ID`, `REQUEST_CHANNEL_INFO`.
- Client HTTP headers: `X-Super-Properties`, `X-Discord-Timezone`, `X-Debug-Options`, `Accept-Language`; rate-limit responses: `x-ratelimit-remaining`, `x-ratelimit-reset`, `x-ratelimit-reset-after`, `x-ratelimit-scope`.

## Locations in the binary (vaddr)
| File | Functions |
|---|---|
| `gateway/src/transport.rs` | `15246440` (63 KB, main loop, assumption), `1594a070` |
| `gateway/src/transport/ws.rs` | `16279b50`, `1627af90`, `1627c3d0`, `1627dbf0` |
| `gateway/src/session.rs` | `1628ec00`, `16290490` |
| `gateway/src/compression.rs` | `16283c40`, `16284800`, `162853e0` |
| `gateway/src/commands.rs` | `162808a0` |
| `client/src/client/connection.rs` | `1512c520` (24 KB) |

## Verified with the live official client (Electron, 2026-12-12)
TLS decryption (SSLKEYLOGFILE) and a packet capture were obtained from a user's test session, using the console and traffic of the real client:
```
[GatewaySocket] [CONNECT] wss://gateway.discord.gg, encoding: etf, version: 9, compression: zstd-stream
[GatewaySocket] [CONNECTED] wss://gateway.discord.gg/?encoding=etf&v=9&compress=zstd-stream
[HELLO] heartbeat interval: 41250
```
This record confirms **Electron**: `encoding=etf`, `v=9`, `compress=zstd-stream`.
It does not establish the parameters of live Phoenix or the default of another project;
the state of `discord_core` was not checked in the follow-up investigation.

The earlier decompression attempt produced `Unknown frame descriptor` and
`cannot use a decompressobj multiple times`. These errors alone do not
prove frame lifetime or a correspondence between frames and WS messages. The follow-up
Phoenix analysis dated 2026-12-13 below corrects the earlier interpretation.

Hosts on connection, confirmed by traffic: `gateway.discord.gg`, `discord.com`, `cdn.discordapp.com`, `status.discord.com`, `images-ext-1.discordapp.net`, `latency.discord.media`, `eeu.discord.media` (voice media host).

## Phoenix `compression.rs` analysis (2026-12-12)

Initially, `16283c40`, `16284800`, `162853e0` were decompiled with Ghidra.
Slot `param_2[0x13]` does store state between calls. However,
the earlier conclusions about dictionary-ID, FxHash/wyhash, C FFI and resets only on reconnect
were incorrect. They are replaced by verified instructions in the
2026-12-13 section below. The old `0x1636a740` and `LAB_1638550d` were also typos:
the ELF addresses are `0x1626a740` and `0x1628550d`.

### Cause of the earlier decoding errors

Without the original capture and a reproduction of the script, the exact cause is unknown.
The accidental flush hypothesis is unproven; Phoenix code supports frame completion
within a session. Network boundaries cannot be inferred from a single Python API message.

### Recommendation for `discord_core`
Preserve the state of an incomplete zstd frame across input chunks and account for
actual frame completion, the checksum and the next frame header. The restriction
"recreate only on reconnect/RESUME" does not match the analyzed code.
ETF document and WS message boundaries have not been established by a separate investigation here;
the integration project was neither read nor modified.

## Not yet analyzed
The exact fields of outgoing Phoenix IDENTIFY/RESUME, actual frame/WS boundaries,
the final reconnect policy and the complete propagation of close reason into events.
The URL parameters above were observed in Electron; live Phoenix was not captured.

## Follow-up analysis of compression and close codes, 2026-12-13

objdump/Capstone, ELF RELA and the function map; all addresses are ELF vaddr; for Ghidra,
add `0x100000`. The client was not run. ELF SHA-256:
`ab5935e07cdff9e493d915af485018e8e1c0ec574a42cc726619ba39a3c28ba6`.

### #2: standard three-byte zstd Block_Header

In `0x162853e0`, the code at `0x1628574a` checks that three bytes are available, reads the first
at `0x16285759`, then performs `shr ecx,1; and ecx,3` at `0x16285760/0x16285762`.
For `H = data[0] | data[1]<<8 | data[2]<<16`:

```text
Last_Block = H & 1
Block_Type = (H >> 1) & 3
Block_Size = H >> 3
```

Type 0 raw, 1 RLE, 2 compressed, 3 reserved. For RLE, the wire chunk is 4 bytes
(3 header + 1 payload, `0x162858df`); for raw/compressed, H>>3+3 is assembled
(`0x162858eb–0x162858fb`). Reserved and size >128 KiB are passed to the decoder
as a single header to produce an error. `0x1628594b → [0x18bf5900] →
0x162a41d0` is **ruzstd/decoding/frame_decoder.rs:469**, not an established C FFI.
The nested decoder repeats the parsing (`0x162a437c–0x162a43aa`) and calls
`0x162a0030` (block_decoder.rs:89). Last_Block is checked at `0x16285970`.
The field names match the [zstd specification](https://github.com/facebook/zstd/blob/dev/doc/zstd_compression_format.md#blocks);
the arithmetic and connections were verified in the binary. This is a block **inside a frame**, not
a Phoenix prefix or a Dictionary_ID/skippable marker.

The actual frame header is parsed separately: `0x16285598` reads data[4],
`0x162855bf–0x1628562f` uses Single_Segment, Dictionary_ID lengths 0/1/2/4
and Frame_Content_Size; `0x16285638` compares the magic `0xFD2FB528`.

### Lifetime and checksum: correction of earlier claims

After Last_Block, ruzstd sets decoder+0x2a8 (`0x162a452f`); with the checksum flag,
it reads the trailer into decoder+0x28c and marks decoder+0x288. The outer code
`0x162854d0–0x16285507` checks these specific fields; after completion and checksum,
it calls destructor `0x16285514 → 0x1626a740`, sets sentinel -1
(`0x16285519`), resets the state and moves to the next frame header
`0x1628554c`. Reading the checksum in a separate subsequent chunk is also supported.
Preservation of an **incomplete** frame is proven, rather than an endless frame per session.
The frequency of boundaries in real Phoenix was not measured.

`0x16284800` performs **xxHash64, low32** finalization: rotations 1/7/12/18,
constants and avalanche shifts 33/29/32. Direct connection to the checksum:
`0x16285da1` reads the trailer, `0x16285dac` calls `0x16284800`,
`0x16285db7–0x16285db9` compares low32; a mismatch produces an error.
This is part of the zstd content checksum check, not an unrelated FxHash/wyhash.

### #3: numeric classification of Gateway closure

The chain `0x1594a070` (transport.rs:1103), calls `0x1594a7e0/0x1594a984`
→ `[0x18bc9470] → 0x16295a80 → [0x18bf59a8] → 0x162914e0` is proven.
The code is read as u16 at `0x1594a7cd`, the presence flag at `0x1594a7d4`.
S below is the state pointer r14 in `0x162914e0`.

| Close code | Branch address | Proven action |
|---|---|---|
| No code | `0x162917b8 → 0x16291821` | reason byte 7, clears optional S+0x380, resets S+0x464 |
| 4004 | `0x162917e1` | Two separate branches with reset; details below |
| 4005 | `0x16291955` | reason byte 8 |
| 4006 | `0x16291983` | reason byte 2 |
| 4007 | `0x1629197b` | reason byte 1 |
| 4008 | `0x1629198b` | reason byte 4 |
| 4009 | `0x16291973` | reason byte 3 |
| 4010–4014 | `0x16291955–0x1629196a` | reason byte 5 |
| 1001 | `0x16291882–0x1629189f` | reason byte 6, increments S+0x464 |
| Other | `0x16291955–0x1629196a` | reason byte 8; no separate classification of 4000–4003/4015+ here |

Switch 4004–4009 uses signed rel32 table `0x06616ed0`, so searching
only for positive immediates missed codes. A separate formatter
`0x0fe7b76c` uses table `0x04243780`/string base `0x042433a7` to map:
0 AuthenticationFailed, 1 InvalidSeq, 2 InvalidSession, 3 SessionTimeout,
4 RateLimited, 5 InvalidConfiguration, 6 GoingAway, 7 ConnectionLost,
8 Other, 9 TlsUnavailable. The formatter is connected to debug `Closed code reason` /
`Reconnecting code reason in_ms retry_at_ms` through slots `0x1830d460/0x1830d480`.
The reason byte from the close handler is copied unchanged (`0x16295b57`,
`0x16295b8f`), so in the traced window **byte N == name N**. The handler
branch producing byte 9 (TlsUnavailable) was not found.

4004 checks optional S+0x420 and compares it with S+0x180 via
`0x17e3ef30` (byte-wise comparison of two heap objects, `0x162917fc`);
the meaning of the objects has not been recovered. If absent/the comparison is true, it calls `0x1628ff20`,
produces tag=1, byte=0; if the comparison is false, the same reset and clearing of S+0x420 occur,
but with tag=0, byte=0, delay=0, extra flag=1. The wrapper publishes different
variants 12/14; final event names have not been established. Tag=1 leads to a full
connection teardown (`0x1594ad1a`), tag=0 to continuing the reconnect loop
(`0x1594a994`); the string `gateway closed with non-retryable code ` is at `0x1853fd8`.
Therefore **4004 stops reconnect conditionally, not unconditionally**: it stops
when S+0x420 == null or S+0x420 == S+0x180, otherwise it retries with delay 0.

The normal path writes a delay-like result at out+8; the backoff/jitter formula
was recovered below (continuation of #3). When S+0x3f0>=5 and S+0x328!=3, it clears stored fields S+0x1b8/+0x1c8
(`0x162918e5–0x1629191a`). For 1001, flag out+2 equals **count==3**, not >=3;
the effect of the flag and input r8b has not been established.

1007 in mode S+0x1b4==3 (`0x16291502–0x16291523`) additionally invokes
host zstd fallback and writes mode 1 at `0x16291731`; reason byte 8 follows.
A separate local decode fallback `0x1628da30`, conditional on mode 2, writes mode 1
at `0x1628de01`; call from the transport loop `0x1524e6b6 → [0x18bc1b28]`.
The different states 2/3 and host/local failures must not be conflated.

### #3 (continued): reason enum to formatter, backoff and retry policy

Follow-up static analysis session (Capstone/objdump, addresses are ELF vaddr):

- **[fact] The code to name mapping is closed.** Handler `0x162914e0` emits
  reason bytes: 4006→2 (InvalidSession), 4007→1 (InvalidSeq), 4008→4
  (RateLimited), 4009→3 (SessionTimeout), 4005 and others→8 (Other),
  4010–4014→5 (InvalidConfiguration), 1001→6 (GoingAway), no code→7
  (ConnectionLost), 4004→0 (conditional, see above). This **matches** the
  documented Discord close-code meanings (4006 invalid session, 4007 invalid
  seq, 4008 rate limited, 4009 session timed out); only 4005 and 4010–4014
  are collapsed into generic buckets. The earlier note about "scrambled
  codes" was wrong and has been removed. The byte is copied into the event
  without transformation (`0x16295b57`, `0x16295b8f`), and the formatter
  `0x0fe7b76c` indexes the name directly, so byte N == name N. The producer
  of byte 9 (TlsUnavailable) is **[unresolved]**.
- **[fact] Backoff engine `0x17e01a00`** (state at rdi = &S+0x3d8:
  min@+0, base@+8, current@+0x10, counter@+0x18):
  `delay' = clamp(trunc(delay * jitter), min, base)`,
  `jitter = 2*clamp01(rand) + 1` in [1.0, 3.0]
  (`0x17e01a1f–0x17e01a3b`; NaN/Inf → 2.0 at `0x17e01a15`). Reset on
  reconnect: current = min, counter = 0 (`0x1594a875`, `0x1594a86b`).
  The numeric values of min/base are **[unresolved]** (initialized at
  construction). The packed doubles [180.0, 2880.0] at `0x1745930` are the
  u64→f64 conversion magic (0x45340000/0x43340000), **not** backoff limits.
- **[fact] retry_at_ms = now + delay**: `0x16295b70` reads a monotonic clock
  (`0x178f6358`), `0x16295b76` adds the delay, the result is stored in the
  event fields; the debug string `Reconnecting code reason in_ms retry_at_ms`
  is at `0x4243676`. The unit (ms vs ns) is **[unresolved]**.
- **Item #3 verdict: partially closed.** Closed: reason enum to formatter
  mapping, the backoff formula, retry_at_ms and the conditional nature of
  4004; still open: the numeric min/base, the producer of byte 9 and the
  exact event names / the meaning of fields S+0x180/S+0x420.

### #1 and #4: what remains open

IDENTIFY/RESUME anchors led to `0x15358b40`: the code selects a text label
based on READY, rather than proving the serializer payload. commands.rs `0x162808a0`,
StoredSession/resume_gateway_url and guild_versions were checked; the outgoing ETF schema was not found.
`capabilities`, presence, properties, client_state **have not been established by static
analysis; live Phoenix traffic is required**, or a separate complete analysis of the ETF writer.
The Electron payload does not automatically establish the Phoenix contract.

The default and reasons for selecting `Compression::default()` in another project were not
investigated: `discord_core` was neither read nor modified. Support for zstd
and fallback in Phoenix does not prove its runtime default. This is an external integration
task that the current static RE has not resolved.
