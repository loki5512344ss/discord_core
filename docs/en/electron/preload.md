# Preload and the DiscordNative bridge

## Exposing the bridge

The main preload checks `process.isMainFrame` and throws an exception if false. For a window without an opener, it creates a `DiscordNative` object, exposes it through `contextBridge.exposeInMainWorld("DiscordNative", ...)`, and after process `loaded` places the same object in `global.DiscordNative`. This code is **in the entry, without a webpack id**: `core/mainScreenPreload.js:552`. Main window WebPreferences are independently confirmed in `core/bundle.js:27`, module **70527**: `contextIsolation:true`, `nodeIntegration:false`, `sandbox:false`.

For a window with an opener, the main bridge creation branch does not run: load/beforeunload handlers register/remove the window in `window.opener.popouts` by window.name. This is a conditional source branch, not evidence of which popouts actually receive an opener at runtime (`core/mainScreenPreload.js:552`, `entry`; `core/bundle.js:27`, module **22230**).

## Functional surfaces of the main bridge

The table describes the functional part of the object; subsystems excluded from the research are deliberately omitted. A method's presence means a preload export, not availability of its platform backend.

| DiscordNative field | Available functionality | Implementation and source |
|---|---|---|
| `nativeModules` | `requireModule`, `ensureModule`, `getModulePath`, `hasUpdater` | `mainScreenPreload.js:46`, module **55835**; details in [native-modules.md](native-modules.md) |
| `app` | version/release/build/arch, module versions, paths, badge/dock, relaunch, system languages and UI direction, open-on-start state | `mainScreenPreload.js:1`, **30440** |
| `clipboard` | copy/cut/paste, text/image/file, sync read and hasMixedContent | `mainScreenPreload.js:1`, **92201** |
| `ipc` | `send`, `invoke` with separate whitelists; `on` with prefix normalization and removal of the Electron event from the callback | `mainScreenPreload.js:46`, **49113** |
| `gpuSettings` | Hardware acceleration and Chromium switches through IPC | `mainScreenPreload.js:46`, **83024** |
| `window` | minimize/restore/maximize/focus/blur/close/fullscreen, always-on-top, native handle, media source, PiP, background throttling, minimum size, frame rate, content protection | `mainScreenPreload.js:52`, **27259** |
| `powerMonitor` | resume/suspend/lock-screen/unlock-screen and system idle time | `mainScreenPreload.js:46`, **26174** |
| `powerSaveBlocker` | block/unblock/cleanup display sleep | `mainScreenPreload.js:46`, **38177** |
| `ntpClock` | start, now, offset, sync info, onSync | `mainScreenPreload.js:46`, **72527** |
| `spellCheck` | dictionaries, locale, languages, learned words, replaceMisspelling, results | `mainScreenPreload.js:52`, **84413** |
| `desktopCapture` | `getDesktopCaptureSources(options)` through invoke | `mainScreenPreload.js:23`, **90021** |
| `activityCapture` | captureStream/canCaptureStream/stop/update, captureImage, stopped/paused callbacks with unsubscribe | `mainScreenPreload.js:1`, **33866** |
| `fileManager` | Dialogs, module/cache paths, file operations, and media saving; some code works directly with Node fs | `mainScreenPreload.js:46`, **7958** |
| `clips` | load/loadDirectory/delete/move/updateMetadata/renderMontageRecipe; path conversion to a custom clip protocol URL | `mainScreenPreload.js:1`, **44492** |
| `frameView` | create/destroy/layout/postMessage, events, input/capture, enter, colorScheme, onTop/onUnder | `mainScreenPreload.js:46`, **25655** |
| `frameDebugger` | attach/runBatch/detach/input and detach notification | `mainScreenPreload.js:46`, **39185** |
| `http` | `getAPIEndpoint`, callback wrapper `makeChunkedRequest` | `mainScreenPreload.js:46`, **22447** |
| `accessibility` | `isAccessibilitySupportEnabled()` through invoke | `mainScreenPreload.js:1`, **65855** |
| `features` | Retrieves browser features | `mainScreenPreload.js:46`, **25660** |
| `settings` | async get/set, sync getSync; set allowlist checked in both preload and main | `mainScreenPreload.js:52`, **966**; `core/bundle.js:27`, **21839** |
| `userDataCache` | getCached, cacheUserData, deleteCache | `mainScreenPreload.js:52`, **93500** |
| `safeStorage` | sync isEncryptionAvailable/encryptString/decryptString | `mainScreenPreload.js:52`, **21793** |
| `hardware` | getDisplayCount | `mainScreenPreload.js:46`, **42207** |
| `thumbar` | Windows taskbar buttons and click callback | `mainScreenPreload.js:52`, **70328** |
| `sysimg` | capabilities, canConvertHeic/Jxr, backend name, convertBytes; addon hidden behind the preload API | `mainScreenPreload.js:52`, **87311** |
| `webAuthn` | register/authenticate and accepted credentials/current user/unknown credential signals; a response with a known code is converted to DOMException | `mainScreenPreload.js:52`, **41769** |

The mapping between object fields and import ids is in `mainScreenPreload.js:552`, `entry`; each field's implementation is identified by id in the table. This distinguishes the bridge API from the native addon implementation: for example, `DiscordNative.http` is a Node HTTP helper, not the web application's entire REST stack (**22447**).

## Contracts that are easy to misinterpret

| API | Observed semantics | Source |
|---|---|---|
| `window.maximize(key)` | Toggles maximize/unmaximize; does not guarantee a maximized state | `core/bundle.js:27`, module **48758** |
| `window.setZoomFactor(factor)` | Uses `webFrame.setZoomFactor(factor / 100)`, so accepts a percentage | `mainScreenPreload.js:52`, **27259** |
| `window.setProgressBar(progress, key)` | IPC arguments are `key ?? null, progress`, in a different order from the public method | `mainScreenPreload.js:52`, **27259** |
| `window.getNativeHandle(key)` | Main returns `handle.readInt32LE().toString(10)` or null; this does not promise a complete pointer of any size | `core/bundle.js:27`, **48758** |
| `supportsContentProtection()` | True only on Windows in this preload wrapper | `mainScreenPreload.js:52`, **27259** |
| `app.getModuleVersions()` | Returns a local object populated after async IPC when preload loads | `mainScreenPreload.js:1`, **30440** |
| `app.getPath(name)` | Preload checks allowed app path names, then invokes; the research did not call the method | `mainScreenPreload.js:1`, **7673** |
| `safeStorage` | IPC is synchronous; exports do not prove encryption is available on this OS | `mainScreenPreload.js:52`, **21793** |
| `nativeModules.ensureModule` | Awaits installation and updates require paths; does not return module exports | `mainScreenPreload.js:46`, **55835** |

## HTTP helper

`makeChunkedRequest(route, chunks, options, callback)` reads `method`, `chunkInterval`, `token`, and `contentType`; obtains the API endpoint through `DISCORD_CONSTANTS_GET`, constructs a URL using the endpoint's host/protocol, and sets authorization, content type, and Content-Length for `chunks.join("")`. It then calls `req.write` sequentially at an interval, followed by `req.end`. The response is `{status: res.statusCode, body: responseData}`; body remains a UTF-8 string; errors are passed as the first callback argument (`mainScreenPreload.js:46`, module **22447**). This helper cannot establish all REST routes or be considered the only HTTP transport.

## Frame-view preload and splash preload

| Preload | Input / output | Source |
|---|---|---|
| Frame shell ready | invoke `FRAME_VIEW_SHELL_READY` → iframe options | `frameViewPreload.js:1`, module **8943** |
| Frame layout | Receives SHELL_LAYOUT, applies zoom, rounds bounds for devicePixelRatio, adds overscan `2/devicePixelRatio` | `frameViewPreload.js:1`, **8943** |
| Frame messaging | SHELL_POST_MESSAGE → iframe.postMessage; message from its own iframe → SHELL_MESSAGE(data, origin) | `frameViewPreload.js:1`, **8943** |
| Frame focus/input | Sentinels transfer focus through SHELL_EXIT; mouse outside iframe → SHELL_POINTER_OUTSIDE; load → SHELL_LOAD | `frameViewPreload.js:1`, **8943** |
| Splash DOM | Sends `DISCORD_SPLASH_SCREEN_READY` after DOMContentLoaded; receives `DISCORD_SPLASH_UPDATE_STATE`, redraws status/progress | `app/splashScreenPreload.js:13`, `entry` |
| Splash progress | HostDownload/ModuleDownload/HostInstall/ModuleInstall aggregation, stages and statuses | `app/splashScreenPreload.js:1`, module **73729** |

The main `DiscordNative` is not exposed by frameViewPreload itself: its entry starts module **8943**, which creates an iframe and routes events (`frameViewPreload.js:1`). This is an established difference between **these files**, not a claim that other Electron globals are absent.

## Web adapter and version mismatch

The mixed web bridge factory was skipped entirely. The web façade structure and its caching are not established here; the document describes only allowed preload/main modules and separately allowed consumers (`web/modules/index.tsv`, skipped entries index).

Compatibility requires a discovered call, whitelist, and main handler from the corresponding version; a shared enum is insufficient (`mainScreenPreload.js:46`, **49113**; `core/bundle.js:27`, **55883**).

Actual server feature gates, installed addons, IPC success, and native implementation behavior are unknown; this research did not run the application.
