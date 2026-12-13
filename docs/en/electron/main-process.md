# Electron: main process, windows, and updates

## Basis and notation

Static analysis of `electron/src/app` and `electron/src/core`; the JavaScript and native libraries under study were not executed. `1.0.171` is the shell designation from the task, not an independently recovered executable version. `44.9.3` is the Electron **devDependency** version in `app/package.json:22` and `core/package.json:31`, not evidence of the runtime version actually used.

References identify unmodified source files; `module N` is a key in the particular bundle's `__webpack_modules__` table. Many modules occupy a single original line: for example, the core modules below are on line 27. Line numbers from temporarily formatted copies are deliberately not used. Entry code outside the table has no id and is explicitly marked `entry`.

## Startup chain

| Stage | Confirmed operation | Source |
|---|---|---|
| Entry | Both packages declare `main: bundle.js`; bootstrap and core are separate packages | `app/package.json:5`, `core/package.json:5`, id not applicable |
| Bootstrap | GPU settings first, then waiting for `app.whenReady`, menus, then `65197.update(startMinimized, done, show)` | `app/bundle.js:10`, module **67603** |
| Updater preparation | If `disableUpdater` is off and `tryInitUpdater` succeeds, attaches the updater; otherwise registers local module paths | `app/bundle.js:1`, module **65197** |
| Core loading | The `APP_SHOULD_LAUNCH` callback calls `requireNative("discord_desktop_core")`, then `core.startup(...)` with bootstrap dependencies | `app/bundle.js:10`, module **67603** |
| Core initialization | `35836.startup` passes dependencies to `65531`, initializes constants and features, replaces the GPU backend, injects updater/settings/window backends, and creates mainScreen | `core/bundle.js:27`, modules **35836**, **1188**, **21839**, **48758**; `core/bundle.js:1`, **65531** |
| Display | A separate `APP_SHOULD_SHOW` callback calls `setMainWindowVisible(!startMinimized, startInactive)` | `app/bundle.js:10`, module **67603** |
| Deep links | The URL from arguments is saved until core is available; `open-url`, `second-instance`, and macOS `continue-activity` are passed to `core.handleOpenUrl` | `app/bundle.js:10`, module **67603** |
| Second instance | In core, `second-instance` shows and focuses mainWindow, except in uninstall/multi-instance branches | `core/bundle.js:27`, module **70527** |

Dependencies are injected through JS objects: core need not create the updater itself. This matters for a compatible host/core split: `startup` accepts pre-created `Constants`, `GPUSettings`, `appSettings`, `autoStart`, `buildInfo`, `logger`, `paths`, `splashScreen`, and `updater` (`app/bundle.js:10`, module **67603**; `core/bundle.js:1`, **65531**). Subsystems excluded from the research are not described.

## Main window and web application URL

| Property | Value / behavior | Source |
|---|---|---|
| Endpoint | `DISCORD_WEBAPP_ENDPOINT` takes priority, followed by the `WEBAPP_ENDPOINT` setting; stable selects `discord.com` or legacy `discordapp.com` according to migration state; development uses canary, other channels use the release channel subdomain | `core/bundle.js:27`, module **70527** |
| Path | `WEBAPP_PATH` from settings or the APP/CONFERENCE_MODE path; a time query is appended. The resulting URL is passed to `mainWindow.loadURL` | `core/bundle.js:27`, **70527**; `core/bundle.js:1`, **67041** |
| Geometry | Initially 1280×720; minimum 940×500, overridable by settings; saved bounds take priority | `core/bundle.js:27`, **70527** |
| Appearance | `frame:false`, `resizable:true`, `transparent:false`; macOS hidden title bar and traffic lights position; Linux icon beside the executable | `core/bundle.js:27`, **70527** |
| Runtime webPreferences | `nodeIntegration:false`, `contextIsolation:true`, `sandbox:false`, `spellcheck:true`, preload `mainScreenPreload.js` | `core/bundle.js:27`, **70527** |
| DevTools | Allowed outside stable; stable depends on an explicit source setting | `core/bundle.js:27`, **70527**, **35836** |
| macOS close | Cancels closing, exits fullscreen or hides the application | `core/bundle.js:27`, **70527** |
| Windows/Linux close | Saves configuration; `MINIMIZE_TO_TRAY`, true by default, hides the window and cancels closing; otherwise calls `app.quit()` | `core/bundle.js:27`, **70527** |
| Window API | The backend selects mainWindow for an empty key, otherwise the popout by key; `maximize` toggles maximize/unmaximize; `focus` calls show and clears skipTaskbar | `core/bundle.js:27`, **35836**, **48758** |

## Secondary surface types

| Surface | Structure | Source |
|---|---|---|
| Splash | Separate frameless/non-resizable BrowserWindow, initially hidden; local `file: .../splash/index.html`, preload `splashScreenPreload.js`, same `nodeIntegration:false/contextIsolation:true/sandbox:false` | `app/bundle.js:12`, module **55754** |
| Popout | Registry of keyed windows, `openOrFocusWindow`, `setupPopout`, `closePopouts`; core injects access to these windows into the window backend | `core/bundle.js:27`, modules **22230**, **35836** |
| Frame view | `WebContentsView` is added to the window's contentView; its own shell/preload, layout, visibility, focus, and messaging controls | `core/bundle.js:27`, module **87468** |
| Nested frame | `frameViewPreload` creates an iframe; receives `src`, `sandbox`, `allow`, `referrerPolicy`, `csp`, and `colorScheme` from the SHELL_READY response | `core/frameViewPreload.js:1`, module **8943** |

Frame view has its own route: `FRAME_VIEW_*` → main → `FRAME_VIEW_SHELL_*`. Main checks the owner, main frame, and webapp origin; the shell accepts messages only from its own iframe and forwards `data` together with `origin`. This describes local component boundaries, not a conclusion about protection of the entire application (`core/bundle.js:27`, module **87468**; `core/frameViewPreload.js:1`, **8943**).

## Updater: JS adapter and native backend

| Layer | Confirmed contract | Source |
|---|---|---|
| Creation | `new Updater({release_channel, platform, repository_url, root_path, user_data_path})`; valid is determined by nativeUpdater availability | `app/bundle.js:15`, module **98713** |
| Native addon | Loads `updater.node` beside the executable on Windows/Linux, in Resources on macOS. On `MODULE_NOT_FOUND`, the constructor leaves an invalid adapter | `app/bundle.js:15`, **98713** |
| Asynchronous wire | `nativeUpdater.command(JSON.stringify([requestId, detail]))`; JS stores a Promise and progress callback by requestId; the response handler parses JSON | `app/bundle.js:15`, **98713** |
| Synchronous wire | `command_blocking` with the same JSON envelope; a missing response is an error; the sync parser recognizes `Error` | `app/bundle.js:15`, **98713** |
| Commands | `QueryCurrentVersions`, `Repair`, `CollectGarbage`, `SetManifests`, `InstallModule`, `UpdateToLatest`; separate macOS host/launcher operations | `app/bundle.js:15`, **98713** |
| Update settings | `skip_host_delta`, `skip_module_delta`, `skip_all_module_delta`, `allow_optional_updates`; `allow_interleaved_install_progress:true` | `app/bundle.js:15`, **98713** |
| Module commit | `commitModules` gets current versions and updates committed sets/maps; `NATIVE_MODULES_INSTALL` performs `installModule(name)` → `commitModules({})` | `app/bundle.js:15`, **98713**; `core/bundle.js:27`, **1188** |
| Startup with splash | With an updater, splash invokes the update loop; without it, schedules main startup through nextTick | `app/bundle.js:12`, **55754** |
| Update from main | Menus and `CHECK_FOR_UPDATES` route to `checkForUpdatesWithUpdater`; `QUIT_AND_INSTALL` has a separate handler; state is sent to the web window | `core/bundle.js:27`, **70527** |
| Relaunch | `quitAndInstallUpdates` distinguishes a host update from the current host; macOS has a launcher path/bundle reply and `app.relaunch` | `app/bundle.js:15`, **98713** |

Splash receives `DISCORD_SPLASH_UPDATE_STATE` and displays `checking-for-updates`, `downloading-updates`, `installing-updates`, `update-failure`, and `launching`. Module **73729** aggregates Host/Module Download/Install tasks; progress is monotonic and weighted by package size when sizes are known. This is a task UI model, not a reconstruction of the update manifest format (`app/splashScreenPreload.js:1`, **73729**; `app/splashScreenPreload.js:13`, `entry`).

## Limits of established findings

| Question | Status |
|---|---|
| Actual remote webapp and updater loading | Not tested; calls and source branches were established, not their execution |
| updater.node internals, delta format, server manifest | Not present in the JS read; the JS→native contract is confirmed, implementation is unknown |
| Matching web and shell versions | Not proven: web contains additional bridge branches; see [preload.md](preload.md) and the [comparison](../compare/electron-vs-phoenix-web.md) |
| User settings/cache | Only names and operations in code were studied; actual user files were not read |
| Excluded subsystems | Identification, anti-abuse, and telemetry are not documented |
