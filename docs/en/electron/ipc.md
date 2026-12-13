# Electron IPC: actual calls, handlers, and argument shapes

## How to read this document

This is a static map of `ipcRenderer`, `ipcMain`, and `DiscordIPC` call sites, not a runtime trace. The source contains Rspack/webpack tables; references identify the original file, **module id**, and original line. In the minified core, most application code is on line 27; the id locates it precisely within that line. Entry code outside the table is marked separately. Subsystems excluded from the research and their channels are not described.

| Form | Semantics | Source |
|---|---|---|
| `invoke(channel, ...args)` / `ipcMain.handle` | Request/Promise response; handler errors reject the Promise | `mainScreenPreload.js:1`, module **95347**, delegation to Electron invoke/handle |
| `sendSync(channel, ...args)` / `ipcMain.on` | Synchronous request; the handler assigns `event.returnValue` | `mainScreenPreload.js:46`, **55835**; `core/bundle.js:27`, **1188** |
| `send(channel, ...args)` / `ipcMain.on` | One-way message; a response may use a separate channel | `mainScreenPreload.js:46`, **49113** |
| `ipcRenderer.on` | Renderer subscription to a main→renderer channel; this is not a request | `mainScreenPreload.js:46`, **26174** |
| Normalization | `getDiscordIPCEvent` adds `DISCORD_` if the prefix is absent; main wrapper **55883** normalizes on/handle/reply/removeListener | `mainScreenPreload.js:1`, **47664**; `core/bundle.js:27`, **55883** |

Distinguish `DiscordNative.ipc` (**49113**) from internal `DiscordIPC` (**95347**). The former checks separate send/invoke whitelists; the latter is a thin Electron wrapper for preload/main code. A channel missing from the generic invoke whitelist therefore does not mean a typed preload method cannot call it. Generic `on` removes the original Electron event and passes `null, ...payload` to the callback (`mainScreenPreload.js:46`, **49113**; `mainScreenPreload.js:1`, **95347**).

## Main functional contracts

All rows below imply the `DISCORD_` prefix. `key` selects a popout; a null/missing key usually means the main window, but the specific handler defines the exact argument order.

| Channel / group | Transfer and result | Sources |
|---|---|---|
| `NATIVE_MODULES_GET_PATHS` | sync and invoke; `{mainAppDirname, browserModulePaths}` | `preload:46`, **55835** → `core:27`, **1188** |
| `NATIVE_MODULES_GET_HAS_NEW_UPDATER` | sync → boolean indicating updater availability | `preload:46`, **55835** → `core:27`, **1188** |
| `NATIVE_MODULES_GET_MODULE_PATH` | sync `(name)` → committed path/null | `preload:46`, **55835** → `core:27`, **1188** |
| `NATIVE_MODULES_INSTALL` | invoke `(name)` → installModule and commitModules; resolved Promise without an updater | `preload:46`, **55835** → `core:27`, **1188** |
| `APP_GET_RELEASE_CHANNEL_SYNC`, `APP_GET_HOST_VERSION_SYNC`, `APP_GET_BUILD_NUMBER`, `APP_GET_ARCH` | sendSync during app bridge initialization; values are cached | `preload:1`, **30440**; `core:1`, **8875** |
| `APP_GET_MODULE_VERSIONS`, `APP_GET_PATH` | invoke; versions are written to a local object; getPath has a preload allowlist | `preload:1`, **30440**, **7673**; `core:1`, **8875** |
| `APP_SET_BADGE_COUNT`, `APP_DOCK_*`, `APP_RELAUNCH` | invoke for typed app methods; cancelBounce first checks for a nonnegative numeric id | `preload:1`, **30440**; `core:1`, **8875** |
| `CLIPBOARD_WRITE_TEXT`, `WRITE_IMAGE`, `WRITE_FILE`, `COPY`, `CUT`, `PASTE` | invoke; copy(text) calls COPY when text is empty | `preload:1`, **92201** |
| `CLIPBOARD_READ_TEXT`, `CLIPBOARD_HAS_MIXED_CONTENT` | sendSync | `preload:1`, **92201** |
| `WINDOW_MINIMIZE/RESTORE/MAXIMIZE/FOCUS/BLUR/CLOSE` | invoke `(key)`; maximize toggles the state; closing the main window on macOS hides the application | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_SET_ALWAYS_ON_TOP` / `WINDOW_IS_ALWAYS_ON_TOP` | invoke `(key, enabled)` / `(key)` → boolean; the getter returns false for a missing window | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_SET_PROGRESS_BAR` | invoke `(key, progress)`; the public method takes `(progress, key)` | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_SET_MINIMUM_SIZE`, `SET_BACKGROUND_THROTTLING`, `SET_FRAME_RATE` | invoke `(width,height)`, `(enabled)`, `(key,fps)`; the last uses optional `setMaxFPS` | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_GET_NATIVE_HANDLE` / `GET_MEDIA_SOURCE_ID` | invoke `(key)`; handle returns a decimal readInt32LE string or null; media source returns id/null | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_SET_CONTENT_PROTCTION` | The name specifically contains `PROTCTION`; invoke `(enabled)` for a set of windows; the public wrapper is enabled only on Windows | `preload:52`, **27259** → `core:27`, **48758** |
| `WINDOW_SET_WINDOW_CONTENT_PROTECTION` | invoke `(key,enabled)`; the per-window override is combined with global protection | `preload:52`, **27259** → `core:27`, **48758** |
| `FRAME_VIEW_CREATE/DESTROY/SET_LAYOUT/POST_MESSAGE/INPUT/CAPTURE` | invoke for keyed operations; data and results depend on the operation; main checks trusted owner/frame/origin | `preload:46`, **25655** → `core:27`, **87468** |
| `FRAME_VIEW_MESSAGE/LOAD/CURSOR/FOCUS/EXIT/UNDER` | renderer subscriptions → callback façade | `preload:46`, **25655**; main **87468**, `core:27` |
| `FRAME_VIEW_SHELL_READY/LOAD/MESSAGE/EXIT/POINTER_OUTSIDE` | invoke from a separate frame shell; READY returns iframe options; MESSAGE passes data/origin | `frameViewPreload:1`, **8943** → `core:27`, **87468** |
| `DESKTOP_CAPTURER_GET_SOURCES` | invoke `(options)` → desktop capture sources | `preload:23`, **90021** |
| `ACTIVITY_CAPTURE_STREAM_START/STOP/UPDATE`, `ACTIVITY_CAPTURE_IMAGE` | invoke `(options)`, `(captureId)`, `(captureId,options)`, `(options)` | `preload:1`, **33866** |
| `ACTIVITY_CAPTURE_CAN_CAPTURE_STREAM_SYNC` | sendSync, separate capture capability check | `preload:1`, **33866** |
| `ACTIVITY_CAPTURE_STREAM_STOPPED/PAUSED` | subscriptions with payload `(captureId,reason)` / `(captureId,paused)` | `preload:1`, **33866** |
| `LOAD_CLIP/LOAD_CLIPS_DIRECTORY/DELETE_CLIP/MOVE_CLIP/UPDATE_CLIP_METADATA/RENDER_MONTAGE_RECIPE` | invoke typed file/clip operations | `preload:1`, **44492**; `core:1`, **87495** |
| `SETTINGS_GET/GET_SYNC/SET` | async get `(name,defaultValue)`, sync get, async set `(name,value)`; set saves only allowlisted names | `preload:52`, **966** → `core:27`, **21839** |
| `USER_DATA_CACHE_GET/SAVE/DELETE` | GET invoke, SAVE send `(userData)`, DELETE send | `preload:52`, **93500** |
| `SAFE_STORAGE_IS_ENCRYPTION_AVAILABLE/ENCRYPT_STRING/DECRYPT_STRING` | sendSync, plainText/encrypted arguments | `preload:52`, **21793** |
| `POWER_MONITOR_RESUME/SUSPEND/LOCK_SCREEN/UNLOCK_SCREEN` | renderer subscriptions, local EventEmitter | `preload:46`, **26174** |
| `POWER_SAVE_BLOCKER_BLOCK_DISPLAY_SLEEP/UNBLOCK_DISPLAY_SLEEP/CLEANUP_DISPLAY_SLEEP` | invoke; unblock takes a blocker id | `preload:46`, **38177** |
| `SPELLCHECK_*` | dictionaries/locale/languages/learned words/replace via invoke, RESULT via subscription | `preload:52`, **84413** |
| `CHECK_FOR_UPDATES`, `QUIT_AND_INSTALL` | generic bridge send whitelist; main on starts the corresponding update branch | `preload:46`, **49113** → `core:27`, **70527** |
| `CONSTANTS_GET` | invoke `("API_ENDPOINT")`, used by the HTTP helper | `preload:46`, **22447** |

## Why the constant list is not a list of supported calls

### Exact arguments for frame and file calls

All rows use the `DISCORD_` prefix. Requests go renderer → main and return a Promise; the preload wrapper alone does not establish the specific result type. The main handler for the frame group is in module **87468** (`core/bundle.js:27`); the file group handler is **87495** (`core/bundle.js:1`). Nested options/layout/input/metadata require separate schemas.

| Channel | Arguments in order / callback | Source |
|---|---|---|
| FRAME_VIEW_CREATE | `(key, options)` | module 25655, `preload:46` |
| FRAME_VIEW_DESTROY, FRAME_VIEW_ENTER | `(key)` | module 25655 |
| FRAME_VIEW_SET_LAYOUT | `(key, layout)` | module 25655 |
| FRAME_VIEW_POST_MESSAGE | `(key, message, targetOrigin)` | module 25655 |
| FRAME_VIEW_INPUT | `(key, input)` | module 25655 |
| FRAME_VIEW_CAPTURE | `(key, options)`; the result format is unknown from preload | module 25655 |
| FRAME_VIEW_SET_COLOR_SCHEME, FRAME_VIEW_SET_ON_TOP | `(key, colorScheme)` / `(key, onTop)` | module 25655 |
| FRAME_VIEW_MESSAGE | main → renderer, callback `(key, message, origin)` | module 25655 |
| FRAME_VIEW_LOAD, FRAME_VIEW_UNDER | main → renderer, callback `(key)` | module 25655 |
| FRAME_VIEW_CURSOR, FRAME_VIEW_FOCUS, FRAME_VIEW_EXIT | main → renderer, callback `(key, cursor)` / `(key, focused)` / `(key, reverse)` | module 25655 |
| LOAD_CLIP, LOAD_CLIPS_DIRECTORY, DELETE_CLIP | `(path)` | module 44492, `preload:1` |
| MOVE_CLIP | `(sourcePath, destPath)` | module 44492 |
| UPDATE_CLIP_METADATA | `(filepath, metadata)` | module 44492 |
| RENDER_MONTAGE_RECIPE | `(recipeJson, outputPath, metadata)` | module 44492 |

Frame subscriptions return an unsubscribe function that removes the callback from the local EventEmitter; the original Electron event is not exposed (module 25655).

Enum **18503** contains channel names but does not define whether a handler is required or how to call it. For example, GET_PATHS has both sync `on` and async `handle`, GET_MODULE_PATH has sync `on`, and INSTALL has async `handle` (`core/bundle.js:27`, module **1188**). A name alone cannot establish this.

The mixed web façade factory was skipped entirely (`web/modules/index.tsv`). A handler not found here means “not confirmed by this extraction,” not “the operation is impossible in every version.”

## Call site catalog boundaries

The table groups **actual call expressions**, not enum declarations. Rows with only a preload source confirm a call or subscription; their main implementation has not been established. A call's presence cannot prove a complete backend or successful operation.

The catalog is limited to statically resolvable channel names in direct calls to IPC wrappers. It does not expand dynamic `ev`, generic whitelists into calls, `webContentsSend` into subscriptions, or arbitrary function aliases. Excluded channels are deliberately filtered. This is a navigation map; the functional meaning of verified operations is given above.
