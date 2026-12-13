# HTTP: strings, serializers and static chains

## Headers found in the binary (actual sending not checked separately)
- `X-Super-Properties`: the code references this string in function `0x16d9e2a0` (the `net` layer), but decompilation has not yet revealed the exact JSON contents (see “Still unresolved” below). [strings + disassembly, partial]
- `X-Discord-Timezone`, `X-Discord-TC` (abbreviation not expanded), `X-Debug-Options`, `X-Fingerprint`, `X-Installation-Id`, `Accept-Language`, `Sec-Fetch-Dest/Mode/Site`: present as strings near X-Super-Properties. [strings]
- Rate limit responses: `x-ratelimit-remaining`, `x-ratelimit-reset`, `x-ratelimit-reset-after`, `x-ratelimit-scope`. [strings]
- Fields suggesting what X-Super-Properties contains (the names occur in the same string region where struct labels typically reside): `client_build_number`, `release_channel`, `os_version`, `referring_domain`, `client_event_source`. [strings, assumption: this is a set of fields for the entire application, not necessarily this header]
- Domains: `discord.com`, `checkout.discord.com`, `router.discordapp.net`, `latency.discord.media`. [strings]

## Correction
- The earlier note “decompiled addresses are offset by 0x1000000” was my mistake: the image base in Ghidra is `0x100000` (checked with `scripts/Info.java`); the decompilation was correct.
- Calling `Decompile.java` again with an address already taken from decompiler output (rather than `functions.tsv`) caused the same error again (the output address is already absolute; the script adds the image base a second time). This is accounted for: output addresses are compensated by subtracting `0x100000` before another call.

## `SuperProperties`: X-Super-Properties structure (2026-12-12, at the user's explicit request)

Previously, I deliberately did not analyze the contents of this header. At the user's direct request (following the risk of repeating the incident with an immediate account logout on the Electron protocol), I removed this restriction.

I found the structure serializer through an xref to the string `client_build_number` → ELF functions `0x16d953d7`, `0x16d95a10`, `0x16d95bba` (Ghidra `0x16e953d7`, `0x16e95a10`, `0x16e95bba`, respectively; different field sets, apparently for different platforms/modes). `0x16d95bba` has the most complete set; the structure name in the code (serde `serialize_struct`) is **`SuperProperties`** (ELF `0x066e6ab7`, Ghidra `0x067e6ab7`, length 15). The order follows the `serialize_field` calls in the decompilation:

| No. | Field | Conditionality |
|---|---|---|
| 1 | `os` | always |
| 2 | `browser` | always |
| 3 | `release_channel` | always |
| 4 | `client_version` | always |
| 5 | `os_version` | always |
| 6 | `os_version_is_release` | only if the internal flag is `!= 2` |
| 7 | `os_sdk_version` | only if set (`!= 0`) |
| 8 | `os_arch` | always |
| 9 | `app_arch` | always |
| 10 | `system_locale` | always |
| 11 | `has_client_mods` | only if set |
| 12 | `design_id` | always |
| 13 | `client_launch_id` | always |
| 14 | `browser_user_agent` | always |
| 15 | `browser_version` | always |
| 16 | `window_manager` | only if set (`!= -1`) |
| 17 | `distro` | only if set |
| 18 | `runtime_environment` | only if set |
| 19 | `display_server` | only if set |
| 20 | `os_build_revision` | only if set |
| 21 | `client_build_number` | always |
| 22 | `native_build_number` | only if set (`!= 0`) |
| 23 | `client_event_source` | always (usually `null`) |
| 24 | `launch_signature` | always |
| 25 | `client_heartbeat_session_id` | only if set (`!= -1`) |
| 26 | `client_app_state` | always |

This is the field set of the Phoenix serializer found, but it is not unique to the native
client. A check on 2026-12-13 also found `window_manager`, `distro`, `display_server`,
`runtime_environment` and conditional `native_build_number` in the desktop branch of
the public Electron/web JS; `os_build_revision` is in its Windows branch.
Details and exact sources are in [the client comparison](../compare/electron-vs-phoenix.md).

### Field values: constructor ELF `0x16d97c7a` (Ghidra `0x16e97c7a`)

Through an xref to the string `"Discord Client"` (ELF `0x066e6b78`, Ghidra `0x067e6b78`, length 14 bytes), I found the `SuperProperties` constructor function that calls the serializer. Constants confirmed from bytes:

| Field | Value | How confirmed |
|---|---|---|
| `browser` | `"Discord Client"` | literal string in `.rodata`, length matches (14) |
| `design_id` | `4` | literal assignment `*(undefined4*)(param_1+0x42) = 4;` directly in the decompilation |
| `window_manager` (fallback if detection fails) | `"unknown,unknown"` | literal string used when detection fails |
| `runtime_environment` (fallback) | `"native"` | literal string |
| `display_server` (fallback) | `"unknown"` | literal string |

The other fields (`os`, `release_channel`, `client_version`, `os_version`, `os_arch`, `app_arch`, `system_locale`, `browser_user_agent`, `browser_version`, `client_build_number`, `native_build_number`, `client_launch_id`, `launch_signature`, `client_heartbeat_session_id`, `client_app_state`) are not one fixed set of literals: the constructor copies input parameters or constructs values at runtime. System sources for all fields have not been traced separately. `release_channel` is selected by index from a `.data.rel.ro` table; rereading with relocations established `stable`/`ptb`/`canary`, see the dated section at the end of this document. The earlier claim that this table could not be read statically is withdrawn.

### Result: what can be implemented in discord_core
The `SuperProperties` structure (its name and field order are facts from bytes, see the table above) with `browser: "Discord Client"`, `design_id: 4` as constants; collect the other fields at runtime in the same way as the client itself (uname/os-release/locale), without copying specific build numbers from this binary (they will become outdated and will not match the current real client anyway).

### `browser_user_agent`: exact format found (2026-12-12)

Searching the binary for `Mozilla/`, `AppleWebKit`, `Chrome/`, `Electron/`, `Safari/` strings found a template string in `.rodata` (file offset `25472701` = ELF vaddr `0x0184aebd`, Ghidra `0x0194aebd`; corrected 2026-12-13):

```
Mozilla/5.0 ({OS}) AppleWebKit/537.36 (KHTML, like Gecko) {BROWSER}/{BROWSER_VERSION} Chrome/{CHROME_VER} Electron/{ELECTRON_VER} Safari/537.36
```

(Braces mark runtime formatting placeholders; I did not trace the exact Rust
`format!` code, but the literal fragments between placeholders are confirmed
byte for byte.) This is an Electron-like `browser_user_agent` template. Its use
specifically as the HTTP `User-Agent` and the reason for choosing it **are not established** by this observation;
the earlier explanation involving server/anti-automation heuristics was an assumption.
The constructed string and the header actually sent require a separate check.

### `capabilities`/`presence` in IDENTIFY: not found with an inexpensive approach (2026-12-12)

The string `"capabilities"` occurs 70 times in the binary, but none of the occurrences lies in the address range of gateway/IDENTIFY code (confirmed through xref: all calling functions found are devtools/voice-session/unrelated code, or functions whose path cannot be determined). Decompiling several candidate functions near the `compression.rs` address (where the persistent zstd decoder was found) did not yield readable IDENTIFY-related code. Further investigation would require fully tracing the IDENTIFY serializer from scratch, comparable in scope to the `SuperProperties` work but with a much less clear lead (no unique anchor string such as `"Discord Client"`). Decision: stop blind RE and take `capabilities`/`presence` as **publicly known** fields from open documentation in the Discord Gateway reverse-engineering ecosystem (used by many open self-bot tools). This is a public protocol, not a Phoenix secret. `capabilities` is a client capability bitmask; `presence` is an initial status object (`status`, `since`, `activities`, `afk`). Integrate into discord_core with an explicit note: “from public documentation, not confirmed from bytes in this binary”.

### `zlib-stream` fallback: behavior already documented

`gateway.md` analyzes separate host/local failure paths with messages about
reconnecting with zlib-stream. The repeat check on 2026-12-13 withdrew the earlier claim
of a single never-ending zstd frame per connection: Phoenix preserves the state of
an incomplete frame and resets it on completion/checksum. Actual traffic boundaries
and the Phoenix runtime default are not established here.

### Exact Chrome/Electron versions in User-Agent: found in bytes (2026-12-12)

The same `.rodata` region that contains `Sec-Fetch-Dest`/`Sec-Fetch-Mode`/`Sec-Fetch-Site`/
`X-Super-Properties`/`Accept-Language`/`X-Debug-Options` also contains literals for the platform part
of the UA for other operating systems, and specific versions:

```
"Windows NT 10.0; Win64; x64"              - platform for Windows
"Macintosh; Intel Mac OS X 10_15_7"        - platform for macOS
"44.12.0"                                  - ELECTRON_VERSION (current in this build)
"152.0.7977.169"                           - CHROME_VERSION (current in this build)
```

This provides exact values (as of the build time of this particular binary) instead of the guess
“current public version”. Use them in discord_core instead of the current placeholders
in `crates/types/src/super_properties.rs` (the comment there mentioned “Electron 45.7.0”, which
was the agent's own guess, unsupported by bytes; there is now an exact fact).
They will still become outdated over time, like the build number. This is expected, not secret.

### More headers found near X-Super-Properties strings (2026-12-12)

A byte dump in the same region confirmed the full set of headers from strings (without decompiling
the sending conditions; only the existence of the strings in the HTTP layer runtime):
`Sec-Fetch-Dest`, `Sec-Fetch-Mode`, `Sec-Fetch-Site`, `Accept-Language`, `X-Debug-Options`,
`X-Routing-Key`, and (in another region, closer to `/users/@me/...` routes) `X-Fingerprint`,
`X-Installation-ID` (not `-Id`, specifically `-ID`), `X-Context-Properties`, `X-Captcha-Key`,
`X-Captcha-Rqtoken`, `X-Captcha-Session-Id`, `X-Audit-Log-Reason`, `X-Failed-Requests`,
`If-None-Match`, `X-Discord-Original-MD5`.

Clarification of earlier recommendations (2026-12-13): the presence of strings does not prove
that these headers are always sent. `Accept-Language` from a fixed ru/en
list and local UUID generation for `X-Installation-ID` were not recovered as
a Phoenix contract. Sec-Fetch values `empty`/`cors`/`same-origin` are now proven
for a conditional group, see the section below. An IANA time zone is plausible from
the meaning of the name `X-Discord-Timezone`, but its Phoenix source and conditions still need separate investigation.
`X-Fingerprint`/`X-Discord-TC` and contextual `X-Context-Properties`, `X-Captcha-*`,
`X-Audit-Log-Reason`, `X-Failed-Requests`, `X-Discord-Original-MD5` should not
be filled with invented values. Phoenix evidence is given in the dated
section below; the static Electron/web source is in the client comparison.

## Still unresolved
- Completeness of `crates/http/src/routes/*` routes; see `http-routes.md` for the methods, paths and bodies already recovered.

## Corrections from Electron/web sources, 2026-12-13

[The client comparison](../compare/electron-vs-phoenix.md) records ASAR and public JS hashes with
byte offsets. The `DiscordNative` desktop branch uses JSON → base64 for
`X-Super-Properties`; Linux metadata are already present in local Electron.
The public AuthenticationStore accepts `installation` and `fingerprint` from the
EXPERIMENTS response; setting the Installation ID header reads the stored
value. This does not confirm a local random UUID as an equivalent and does not
prove the same Phoenix source. `X-Discord-TC` in the public JS is conditionally taken
from experiment config `.tc` (default null, one variant `sl-v1`); the expansion of TC
and whether the value matches Phoenix **are not established by static analysis; live
traffic is needed**. Neither the Electron value nor web build number 693686 can be carried over
to Phoenix based only on similar names.

## Phoenix headers: instructions and relocations, 2026-12-13

Repeat static analysis of the ELF using Capstone, pyelftools and a cross-check with
objdump; addresses below are ELF vaddr (add `0x100000` in Ghidra). Evidence
in this section comes from Phoenix; Electron information was not used for it.
Zero GOT entries in the file are resolved through `R_X86_64_RELATIVE`.

### Sec-Fetch: exact values and condition (TODO #7)

Function `0x16d9df29` constructs five entries of 0x28 bytes: Origin, Referer and three
Sec-Fetch headers. The name and value are copied into one entry; the association is not based on
adjacent strings:

| Header | Name ELF; length | Value ELF; length | Value / name load; entry |
|---|---|---|---|
| `Sec-Fetch-Dest` | `0x066e6e18`; 14 | `0x019bf7bd`; 5, **empty** | `0x16d9e015` / `0x16d9e028`; `[rbx+0x50]` |
| `Sec-Fetch-Mode` | `0x066e6e26`; 14 | `0x019058b0`; 4, **cors** | `0x16d9e051` / `0x16d9e068`; `[rbx+0x78]` |
| `Sec-Fetch-Site` | `0x066e6e3f`; 14 | `0x066e6e34`; 11, **same-origin** | `0x16d9e09b` / `0x16d9e147`; `[rbx+0xa0]` |

`0x0aad461a` copies String with explicit lengths. The group is conditional:
`0x16d9df3a–0x16d9df60` reads `[[rsi+0x10]+0x310]`, transforms the tag and
allows variants 0 or 3; otherwise `0x16d9e18b` returns an empty Vec.
The variant names are not recovered. Calls leading to the combined set are
`0x16d9ee17 → 0x16d9e2a0`, then `0x16d9ee24 → [0x18c17c90] → 0x16d9df29`,
merge `0x16d9ee56 → [0x18c17ca8] → 0x16da1758`.
Best-effort status for these three values is removed; the claim “always sent”
is not confirmed. Conditions for other headers do not follow from this.

### X-Fingerprint: stored optional value (TODO #5, partial)

In builder `0x165fd14c`, comparison `cmp bpl,2` (`0x165fd4a4`) skips
addition on mismatch; the meaning of 2 is not established, so it cannot be called “after login”.
`0x165fd4b2 → [0x18ab0d08] → 0x165fb8d9` reads HTTP state:
the reader locks `state+0x110` and clones the optional String `state+0x118`
at `0x165fb900`. Addition is skipped for sentinel -1 (`0x165fd4b8`);
otherwise the name `X-Fingerprint` (`0x0662a950`, 13) is loaded at `0x165fd4d9`,
and `0x165fd4eb → 0x16602ce4` adds the cloned value.

The reader and addition conditions are statically proven. The writer, retrieval from
a specific response, absence of early local computation and token format
**are not established by static analysis; live traffic is needed**, or further
writer tracing. The Electron server source does not prove Phoenix behavior.

### X-Discord-TC: experiments → identity → header (TODO #6, partial)

At `0x16d9e563`, `0x16d9e2a0` calls reader `0x16d9f089`: the payload is
at `allocation+0x20`, with allocation taken from `identity+0x30`; after locking,
the optional String `payload+0x48` is cloned. If absent (-1), append
is skipped; otherwise `0x16d9e588` loads `X-Discord-TC` (`0x066e6b0b`, 12),
and `0x16d9e5c5 → 0x16d970a2` adds an entry.

Setter `0x16d9ecf4` normalizes None/an empty string to an absent value,
takes the write lock `allocation+0x10` and writes a triple to `[lock+0x58]`,
that is, `allocation+0x68 = payload+0x48` (`0x16d9ed5c–0x16d9ed99`).
On change, counter `[lock+0x70]` is incremented.
Caller `0x14ca7810` loads key **api_request_tc** (`0x05d9e3b1`, 14)
at `0x14ca7836`, reads experiment getter `0x14d76420`
(`experiments/src/def/mod.rs:221`) through `[0x18bb2590]` with descriptor
`0x18875e40`; if there is no result, it tries `0x18875f70`.
The result is converted to an optional String and passed at `0x14ca790a` to
`[0x18bb25a0] → 0x16d9ecf4`.

Thus the chain **experiments / api_request_tc → identity
optional String → X-Discord-TC** is proven. The expansion of TC, purpose and complete domain
of values **are not established by static analysis; live traffic is needed** and/or
analysis of specific experiment variants. The Electron value `sl-v1` is not
declared a Phoenix value; the specific getter result was not traced.

### Checking old addresses and release_channel, 2026-12-13

Addresses in the old SuperProperties section are normalized to ELF with explicit
Ghidra pairs. The starts of four functions were checked against `.eh_frame_hdr`, as were
the structure name and browser strings and the UA template. Decimal file offset 25472701 equals
`0x0184aebd`; the previous `0x16472701` was an arithmetic error.

The earlier claim that the release_channel table could not be read statically
is withdrawn. Constructor ELF `0x16d97c7a` uses table
`0x185dbd50` at `0x16d97dda`; lengths are at `0x01c54568`. The first three RELATIVE addends/lengths yield
`stable` (`0x01ad31e4`, 6), `ptb` (`0x01c48274`, 3), `canary`
(`0x01c48277`, 6). The value `development` is not confirmed by this reading.
