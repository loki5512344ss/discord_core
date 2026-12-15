# Electron (Discord 1.0.171, stable) and Phoenix (2.0.101321)

Source: the Electron client's `app.asar` and `core.asar` from the Nix store, Phoenix strings (`phx.strings`). User data (`~/.config/discord`) was not read.

## Structure
| | Electron 1.0.171 | Phoenix 2.0.101321 |
|---|---|---|
| Shell | Electron, JS: `app.asar` 4 MB, `core.asar` 2 MB | a single Rust binary ~416 MB (GPUI) |
| UI | web client, loaded from `discord.com` at startup | native, on disk (~5600 source files, 1007 crates) |
| Native modules | `discord_voice`, `discord_krisp`, `discord_dispatch`, `discord_erlpack`, `discord_zstd`, `discord_rpc`, `discord_game_utils`, `discord_ndi`, `discord_cloudsync`, `discord_spellcheck` | `libdiscord_media_core.so`, `discord_media`, `video-codec-probe`, `discord-openh264-helper`, Krisp `.kef` models |
| Embedded Chromium | Electron | CEF (`discord_cef-0`), for web embeds |
| Updates | `updates.discord.com`, `disableUpdater: true` in the Nix build | `updates.discord.com`, `dl.discordapp.net`, `discord-desktop-updater` crate |

## Addresses
- The Electron shell contains only ~30 hosts: `discord.com`, `canary.discord.com`, `discordapp.com`, `cdn.discordapp.com`, `updates.discord.com`, `o447951.ingest.sentry.io` and auxiliary Sentry hosts.
- Phoenix contains ~270 hosts because it includes the UI: `gateway.discord.gg`, `remote-auth-gateway.discord.gg`, `latency.discord.media`, `router.discordapp.net`, `media.discordapp.net`, `images-ext-1.discordapp.net`, `discord.gift`, `discord.gg`, payments (Stripe, PayPal), integrations (Spotify, Twitch, Steam, Xbox, YouTube, Reddit). Differences between the strings in the two packages do not prove differences in supported services: `gateway.discord.gg` also appears in the Electron ASAR warmup domains list (checked below).
- Internal and test addresses in Phoenix: `staging.discord.co`, `staging-gateway.discord.co`, `staging-media.discord.co`, `router-stg.discordapp.net`, `datadog.discord.tools` (the `/apm/traces` path was found in strings), `design.discord.tools`, `support-dev.discord.com`, `discordappcom.cloudflareaccess.com`.
- The `*.libdiscord.invalid` placeholders (`upload`, `provisional-avatar`, `shop-asset-preview`) act as internal names, not real addresses.
- No hardcoded server addresses (IPv4) were found in either: string matches are version numbers and OID identifiers.

## Data collection (only what strings reveal)
- Electron: Sentry (`o447951.ingest.sentry.io`); `build_info.json` specifies `sentryRelease`, `sentryDist`.
- Phoenix: its own crash handler (`discord-desktop-crash-handler`, `crash-reporter` crate, 56 mentions of `minidump`), a Datadog APM string; no mentions of a Sentry host.
- What data Phoenix actually sends and where it sends it were not established statically: traffic capture is needed.

## Not done
- Item #17 is **closed (negative result)** for the two checked Electron 1.0.171 ASARs: the exhaustive listing (9 + 5 files, SHA-256 of the archives and all 14 entries pinned) contains only 5 shell JS files; the renderer is loaded remotely via `loadURL(URL_TO_LOAD)` to `https://discord.com/app`. This is not a conclusion about all builds and user caches. The public desktop branch of web JS is compared statically below.
- Item #18 is **closed for the local ASAR surface (negative result)**: all Discord client headers (`X-Super-Properties`, `X-Discord-*`, `X-Fingerprint`, `X-Installation-ID`, `X-Debug-Options`, `X-Routing-Key`) and `Sec-Fetch-*` have zero matches across every byte of both archives; `User-Agent` appears only in Sentry telemetry. A direct comparison of runtime values and wire headers of Electron/Phoenix was not done; static comparison does not replace traffic capture.

## ASAR and static property comparison: 2026-12-13

The official Electron 1.0.171 package from
`/nix/store/2j81phj1pm46rlx6ii4i6fc81psd2d2w-discord-unwrapped-1.0.171/opt/Discord/`
was checked. User profiles were not read, and clients were not launched. Two
ASARs and public HTML/JS from discord.com were read without cookies or executing JS.
Phoenix information was compared against `protocol/http.md`; this compares static
sources, **not wire headers**. The public web build is not tied to the packaging date
of the local Electron and does not prove which JS this particular build will receive.

### Contents of the local package

| Archive relative to root | Size, bytes | SHA-256 | Payload start |
|---|---:|---|---:|
| `resources/app.asar` | 4208093 | `f6f6889c90f813d0d85ec8304be0072658082f0818f04b3ec6a9d66921fd8966` | 2432 |
| `modules/discord_desktop_core/core.asar` | 2096423 | `abc610753aaec043e98f54c065e47c789b2e77936ca07ba506ee1176235e5e88` | 1332 |

The app contains 9 packed files, two JS (`bundle.js`, `splashScreenPreload.js`); core
contains 5 files, three JS (`bundle.js`, `frameViewPreload.js`, `mainScreenPreload.js`).
The SHA-256 values of all 14 entries matched the archives' `integrity.hash`; the last entries
end exactly at the ASAR ends. The five JS files contain none of the exact anchors
`X-Super-Properties`, `superProperties`, `browser_user_agent`, `client_build_number`,
`X-Discord-TC`, `X-Fingerprint`, `X-Installation-ID`, `Sec-Fetch-`.

Here and below, JS offsets are decimal byte offsets starting at zero. In `core.asar/bundle.js`,
byte 2599 sets `WEBAPP_PATHS={APP:"/app",CONFERENCE_MODE:"/conference-mode"}`;
bytes 181470–183069 select the host and `URL_TO_LOAD`; byte **186506** calls
`mainWindow?.loadURL(URL_TO_LOAD)` (absolute ASAR offset **187838**).
`core.asar/mainScreenPreload.js` byte 1575068 exposes `DiscordNative` through
`contextBridge.exposeInMainWorld`. Remote application loading is confirmed
by the call; the negative result is limited to the archives read.
`gateway.discord.gg` at `app.asar/bundle.js` byte 39541 is an element of
`DESKTOP_TTI_WARMUP_DOMAINS`, not a Gateway implementation.

### Public JS and comparison

Source: [discord.com/app](https://discord.com/app), HTML SHA-256
`582a357de0219ccbf944ab683defdd080c11844d79f608f491245bb06017a57c`.
The HTML and its 381 unique same-host script URLs were read, totaling 18705126
bytes. Nested chunks at computed runtime URLs, WASM and source maps were not read.
The main [web.7313b47fcaa51471.js](https://discord.com/assets/web.7313b47fcaa51471.js)
is 13530651 bytes long, with SHA-256
`738c2dd294de17724f70c0757060abd49d6d1954cdfd2fa508f61af848b69198`.
All offsets in the following table refer to it. Module 613412, byte 328319,
serializes `JSON.stringify(e)` to base64; bytes 332995+ select the desktop branch
based on `window.DiscordNative`, and `prepareRequest` byte 3118685 sets
`X-Super-Properties` through `getSuperPropertiesBase64()`.

| Property/header | Desktop branch of public JS | Phoenix and comparison limits |
|---|---|---|
| `browser`, OS/architecture/locale/versions | Initializer bytes 333270+, `browser:"Discord Client"`, values from native bridge | Shared names with ELF serializer `0x16d95bba` (Ghidra `0x16e95bba`); specific runtime values were not compared |
| `window_manager`, `distro`, `runtime_environment`, `display_server` | Linux branch bytes 333825+, metadata from `DiscordNative.crashReporter.getMetadata()` | **Not unique to Phoenix**; the earlier conclusion in http.md was corrected |
| `os_build_revision` | win32 branch, string from `os.buildRevision` | An optional field in Rust does not make it Linux-specific |
| `native_build_number` | Byte 337993, conditional `getBuildNumber()` | Shared field; its value is not automatically the host version |
| `client_build_number` | Literal 693686, bytes 337715+ | This is the web build, not Electron 1.0.171 or Phoenix 2.0.101321 |
| `browser_user_agent`, `browser_version` | Byte 333706, added when the parser platform is `electron` | A JSON property does not prove the HTTP User-Agent |
| `launch_signature`, heartbeat id, app state | Bytes 12673673, 4733170–4733444 | Shared names; algorithms and values were not compared |
| `design_id` | Enum module 689953 byte 2269024: `DESIGN_TABS_IA=2`, `PHOENIX=4`; the found `design_id:2` at byte 9021063 belongs to metrics tags | The Phoenix constructor uses 4; **Electron header design_id=2 is not proven** |
| `X-Fingerprint`, `X-Installation-ID` | Bytes 3118757/3118839, only nonempty store values | This JS does not confirm the Phoenix source and conditions |
| `Accept-Language` | Embedded branch, bytes 3119030+: all of `navigator.languages`, q from 0.9 with a minimum of 0.1 | A fixed ru/en set is not confirmed as a Phoenix contract |
| `X-Discord-Locale`, `X-Discord-Timezone` | Locale from request context; timezone byte 3119121, non-null helper `Intl.DateTimeFormat().resolvedOptions().timeZone` | JS guards cannot be transferred to Rust without tracing |
| `X-Debug-Options`, `X-Routing-Key` | Only nonempty values from debug-store getters | Phoenix strings do not prove unconditional sending |
| `X-Discord-TC` | Byte 3119481: config `.tc`; defaults null, experiments bytes 3117240–3117559, one configuration `tc:"sl-v1"` | The meaning of TC and correspondence with Phoenix are not established; `sl-v1` cannot be transferred to Phoenix |
| `Sec-Fetch-*`, HTTP `User-Agent` | No explicit setters found in the five ASAR JS files or main web JS | Automatic browser headers require traffic observation |

Most `prepareRequest` setters (bytes 3118325–3119540) are inside
`if ("/" === e.url[0])`, followed by adding the API base. This is not the header list
for every request. A separate keepalive `fetch` (module 434797, bytes 4732500+)
has a narrower explicit set. The absence of a setter does not prove the absence of a header.

Linux metadata is independently confirmed in local `core.asar/bundle.js`, bytes
290100–291739: `wm` from XDG_CURRENT_DESKTOP/GDMSESSION, `runtime_environment`
native/flatpak/snap/appimage, `display_server` from XDG_SESSION_TYPE, distro through
os-release. Preload byte 19912 returns `getMetadata()`. The native build number
at core byte 23280 comes from the updater's `metadata_version` or null. A second
public script, [fast-connect.f8c8d09df0319f09.js](https://discord.com/assets/fast-connect.f8c8d09df0319f09.js),
SHA-256 `d4c4719b47b2415fa09a6573876c343985d2463266fbe983f38443dbe7e49b2f`,
bytes 2500–3420, contains a similar desktop property branch.

### Installation ID source and open questions

AuthenticationStore module 46653 reads the `installation_id_v3` key and migrates
`analytics_installation` (byte 12028287). The `EXPERIMENTS` response code, bytes
12028720–12029599, accepts `installation` and dispatches `INSTALLATION_ID`;
the handler at byte 12029967 accepts and saves the value **only if a nonempty ID
is not already present** (`if(null!=x&&x.length>0)return!1`); an existing nonempty ID
is not overwritten. `CONNECTION_OPEN` also accepts
`apexExperiments.installation`. `getInstallationForTracking()` byte 12031348
returns the saved value. The EXPERIMENTS response also reads `fingerprint`.
This is evidence of a server source in the Electron/web implementation read,
not proof of the full server contract or the same source in Phoenix.
The recommendation to "generate a local random UUID" does not follow from this code.

TODO #17 is closed with a negative result for the two SHA-256-pinned archives: the complete
listing was read from the ASAR headers, all 14 entries verified by SHA-256, no renderer JS is
present, and the main window loads `https://discord.com/app` via `loadURL` (core bundle.js
byte 186506); web-app anchors (`X-Super-Properties`, `superProperties`, `/api/v9`, `IDENTIFY`,
`GUILD_CREATE`, `wss://`) have zero matches across all bytes. "Never existed on disk" is a fact
only for these two archives; for other builds and caches it is **[unresolved]**. #18 is closed
for the local ASAR surface: all Discord headers and `Sec-Fetch-*` are absent from every byte,
the only `User-Agent`/`Authorization`/`Referer` hits are Sentry and the request library; the
runtime UA and wire headers of the remote web app and of Phoenix are **not established by
static analysis; live traffic is needed**. A complete line-by-line REST/Gateway comparison of
Electron and Phoenix is still missing.
