# Phoenix extensibility, wasm and mods

Confidence levels: **[fact]** verified against files, **[inference]**, **[assumption]**. Static analysis; Phoenix was not launched.

## Wasm
- Web client: the `libdiscore-wasm-fetch.*.js` script loads `4e382ce920233ca7.module.wasm` through a wasm-bindgen wrapper (memory, strings, `FinalizationRegistry`, `__wbg_ptr` pointers). **[fact]**
- This is a Rust core compiled for the browser. Its exact responsibilities and whether Gateway, REST or stores have moved into it are not established. **[inference]**
- Based on the name, it seems plausible that it matches the Phoenix Rust core (`libdiscord_*`), but this is unproven. **[assumption]**
- Phoenix: the binary contains no `WebAssembly` string, and no wasm engine was found among the 955 crates. The word `wasm` appears only as a font table tag and as the `wasm_memory_bytes` field in CEF memory diagnostics. **[fact]**

## Does Phoenix have a plugin system
No general plugin system or public extension API was found. **[inference]**
- `Luau` in the binary: vendored `luau-c1c57894ff8f`, located in the `ld_desktop_rive` tree. This is the Rive animation scripting engine, not user plugins. **[fact: path], purpose [inference]**
- `DISCORD_DESKTOP_CDP_SOCKET` and the `conjure`, `ops-conjure/native_cdp` crates: apparently an app builder with previews through DevTools Protocol. It does not look like a general API; not verified. **[inference]**
- `DISCORD_HOOK_DIR`: purpose unclear; the word `packets` appears nearby in the strings. **[fact: name], purpose [assumption]**

## How to make mods (assessment)
Vencord works with Electron because the client is JavaScript in a single process. This approach will not work for Phoenix.

| Approach | Requirements | Time and risks |
|---|---|---|
| 1. Process patching (function hooks, `LD_PRELOAD`, binary patches) | finding functions without symbols, native plugins (Rust/C) | hooking one function takes 1–2 weeks, followed by repairs after every update (signatures) |
| 2. Local proxy | intercepting Phoenix's own TLS, modifying Gateway and REST data | changes only data, not the UI |
| 3. Custom client using `discord_core` + plugin loader (WASM, Lua or JS) | custom UI | months, but stable and independent of Phoenix versions |

Recommendation: approach 3. For plugins in the web client today, Vesktop with Vencord is already available.

## Rules
Modifying the official client and using a third-party client violate Discord's rules and may lead to an account ban. Hiding modifications from Discord's checks is outside the scope of this research.
