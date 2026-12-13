# Native modules: loading and actual calls

## What the sources establish

Reading JS confirms the loaded addon name and called methods, but not the `.node` implementation, availability on every platform, or actual installation. This document distinguishes an **actual call site**, a **premap list entry**, an **allowed name**, and a **backend outside the snapshot**. A module id always refers to the specified file; the same number in another bundle is not a global identifier.

## requireModule / ensureModule chain

| Step | Contract | Source |
|---|---|---|
| Allowed names | Preload accepts `^discord_[a-z0-9_-]+$` or exactly `erlpack`; separately prohibits public loading of `discord_premap` and `discord_sysimg` | `core/mainScreenPreload.js:46`, module **55835** |
| Paths | Initial sync `NATIVE_MODULES_GET_PATHS` returns `mainAppDirname`, `browserModulePaths`; preload removes paths containing `electron.asar` and adds the first two `_nodeModulePaths(mainAppDirname)` | `core/mainScreenPreload.js:46`, **55835**; `core/bundle.js:27`, **1188** |
| Require | `_resolveFilename(name, nativeModule, false)`, comparison of resolved/realpath against allowed roots, then `nativeModule.require(resolved)` | `core/mainScreenPreload.js:46`, **17323** |
| Hook | Calls `runBeforeRequireModuleHook(name)` before require | `core/mainScreenPreload.js:46`, **55835**, **72483** |
| Installation | `ensureModule(name)` caches the `NATIVE_MODULES_INSTALL` Promise; clears the entry on rejection; after success updates paths through async GET_PATHS | `core/mainScreenPreload.js:46`, **55835** |
| Main installation | With an updater: `installModule(name)` → `commitModules({})`; without an updater: resolved Promise without installation | `core/bundle.js:27`, **1188** |
| Committed path | `getModulePath(name)` asks main synchronously; main reads `updater.committedModulePaths.get(name) ?? null` | `core/mainScreenPreload.js:46`, **55835**; `core/bundle.js:27`, **1188** |

`ensureModule` does not establish successful addon loading: without an updater, main returns Promise.resolve. Name resolution protection in `requireModule` and path restrictions in **17323** are separate checks. The regex check does not enumerate the complete installed module set (`mainScreenPreload.js:46`, **55835**, **17323**; `core/bundle.js:27`, **1188**).

## Confirmed addons and consumers

| Module | Confirmed consumer and methods | Evidence boundary / source |
|---|---|---|
| `discord_voice` | Present in the premap list; the web call site in a mixed factory is excluded; ABI not established | `core/mainScreenPreload.js:52`, module **30820** |
| `discord_krisp` | `getNcModelFilename`, `setNcModel`, optional `setSuppressionLevel`; errors are suppressed; the getter returns Promise.resolve(null) | `web/modules/.../217284.js:9`, module **217284** |
| `discord_dispatch`, `discord_modules` | Loading order and core calls are not established: mixed calling factories were skipped entirely | `web/modules/index.tsv`, skipped entries index |
| `discord_zstd` | Present in the shell's allowed premap targets list; web Gateway compression selection is unknown; transport factories were skipped entirely | `core/mainScreenPreload.js:52`, module **30820**; [web research boundaries](../web/gateway.md#transport-what-was-established) |
| `discord_erlpack`, `erlpack` | Local RPC WebSocket tries the first addon, then the second; calls `pack/unpack` for ETF, JSON.stringify/parse for JSON | `web/modules/.../33006.js:22`, **33006**; pack `33006.js:83`, unpack `33006.js:203` |
| `discord_rpc` / `RPCIPC` | `net.createConnection`, `net.createServer`, `getAvailableSocket`; local framed RPC | `web/modules/.../998921.js:14`, **998921** |
| `discord_rpc` / `RPCWebSocket` | `http.createServer`, `new ws.Server`, loopback listen; HTTP/WS RPC | `web/modules/.../33006.js:29`, **33006**, also `33006.js:111` |
| `discord_cloudsync` | Present in the premap list; specific exports not established | `core/mainScreenPreload.js:52`, module **30820** |
| `discord_utils` | Main contains an external require | `core/bundle.js:32`, module **44928** |
| `discord_game_utils` | ensureModule → requireModule in an allowed web consumer | module 306044, `web/modules/web.7313b47fcaa51471/306044.js:31` |
| `discord_spellcheck` | ensureModule → requireModule, reads export `cld` | `web/modules/.../334604.js:53`, **334604** |
| `discord_clips` | Web ensureModule → requireModule; main separately resolves the `discord_clips[.exe]` executable path for render recipe | `web/modules/.../160759.js:190`, **160759**; `core/bundle.js:1`, **87495** |
| `discord_overlay2` | Web ensureModule and requireModule in the overlay loader | `web/modules/.../899699.js:25`, **899699** |
| `discord_desktop_overlay` | Web ensureModule → requireModule; main gets the committed path for its own backend | `web/modules/.../244055.js:89`, **244055**; `core/bundle.js:27`, **59472** |
| `discord_notifications` | Main external require and platform backend with a fallback path | `core/bundle.js:32`, **25385**; `core/bundle.js:27`, **65260** |
| `discord_intents` | Main gets the committed path or moduleDataPath fallback and attaches the backend | `core/bundle.js:27`, **55719** |
| `discord_webauthn` | Web ensureModule through the native bridge; main gets the backend path | `web/modules/.../402002.js:27`, **402002**; `core/bundle.js:27`, **38724** |
| `discord_sysimg` | Preload-only lazy install/load, capabilities and conversion; public require prohibited | `core/mainScreenPreload.js:52`, **87311**; `core/mainScreenPreload.js:46`, **55835** |
| `discord_premap` | Preload-only Windows path, `premapModules(targets)` and hook `dequeuePremap(path)` | `core/mainScreenPreload.js:52`, **30820**; `core/mainScreenPreload.js:46`, **55835** |
| `discord_media` | Present in the premap target list; exports and web façade not established | `core/mainScreenPreload.js:52`, module **30820** |
| `updater.node` | Direct require, `new Updater`, `command`, `command_blocking`, `destroy` | `app/bundle.js:15`, **98713**; does not go through public requireModule |

## Premap does not mean installation

Premap is enabled only on Windows with the `--enable-native-premap` argument. Target list: `discord_voice`, `discord_zstd`, `discord_cloudsync`, `discord_media`; only available committed paths are used. Missing paths or addon result in a saved startupError. The list does not prove all four addons are installed and does not enumerate every addon in the application (`mainScreenPreload.js:52`, module **30820**).

## RPC is a separate local protocol

| Characteristic | Confirmation | Source |
|---|---|---|
| RPCIPC frame | 8-byte header: int32 little-endian opcode and UTF-8 JSON length, then JSON bytes | `998921.js:56`, module **998921** |
| RPCIPC opcodes | HANDSHAKE=0, FRAME=1, CLOSE=2, PING=3, PONG=4 | `998921.js:16`, **998921** |
| RPCIPC buffer | MAX_BUFFER_SIZE=5 MiB; frame size limited to 3 MiB | `998921.js:70`, `998921.js:126`, **998921** |
| WS/HTTP listen | `127.0.0.1`, port selected using imported base/count; HTTP path `/rpc`; WS encoding json/etf, HTTP json | `33006.js:36`, `33006.js:74`, `33006.js:128`, **33006** |

This RPCIPC is distinct from Electron IPC: the former serves local socket clients through `discord_rpc`, the latter uses `ipcRenderer/ipcMain` and `DISCORD_*` channels (`998921.js:14`, **998921**; `core/mainScreenPreload.js:1`, **95347**).

## Unknown and missing details

The provided `electron/src` tree contains no `.node` addons themselves: JS wrappers, package manifests, and assets are available; this describes the contents of **this tree**, not the installed application. The `discord_voice` ABI, Krisp, dispatch, and zstd implementations, addon versions, OS support, and installation success are not established. Local RPC Erlpack call sites prove the corresponding branch is possible, not that every connection must use ETF (`33006.js:22`, module **33006**). Whether erlpack or native zstd is used specifically in Gateway is unknown: mixed transport factories were excluded entirely ([web/gateway.md](../web/gateway.md#transport-what-was-established)).
