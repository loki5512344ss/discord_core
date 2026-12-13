# Phoenix 2.0.101321: overview

Source: `phoenix-audit/` (stable Linux build). Confidence levels appear in brackets: **[fact]** verified against files, **[inference]** follows from facts, **[assumption]**.

## Package
- `bin/discord-phoenix` (416 MB, ELF x86-64, PIE, stripped), wrapper `Discord`, manifest `discord-packaging.json` (`channel: stable`, `runtime_executable: Discord`). **[fact]**
- `lib/discord-phoenix/`: media core `libdiscord_media_core.so` (112 MB), `discord_media`, `video-codec-probe`, `discord-openh264-helper`, `discord-desktop-crash-handler`, Krisp noise suppression models (`*.kef`), embedded CEF in `modules/discord_cef-0/`. **[fact]**
- License: proprietary first-party code; third-party components are listed in `share/doc/.../ThirdPartyNotices.html` (see `dependencies.md`). **[fact]**

## Build
- Rust `1.102.0-nightly (739adecd4 2026-11-24)`, clang 20.1.2, LLD. No debug symbols; a separate file is named in `.gnu_debuglink`, but is absent from the package. **[fact]**
- Source paths in panic messages provide a code map (`architecture.md`): ~5600 files, 247 crates, including `discord/crates/*` (core), `discord/desktop/*` (UI), `discord/media_engine/*`. **[fact]**

## Architecture
- GPUI UI (vendored `gpui-pre`, backends `gpui-pre-linux`, `gpui-pre-wgpu`), `mana-*` design system, `leyline` animations and layout. **[fact: path names]**
- Core: `crates/client` (state, operations), `crates/http` (REST), `crates/gateway` (WebSocket, compression, session), `crates/net` (DNS, connection pool, SOCKS/tunnel, capture), `crates/state-core` (cache), `crates/markup` (message markup), `crates/voice` and `crates/ops-voice` (voice), `crates/disk` (storage, secrets). **[fact: names], purposes [inference]**
- Web embeds: CEF (`discord-desktop-cef`), including parts that have not been rewritten natively. **[inference]**

## Network
- Gateway: `wss://gateway.discord.gg`, `zstd-stream` compression with fallback to `zlib-stream`, storage of `resume_gateway_url`. Details: `phoenix-audit/re/protocol/gateway.md`. **[fact: strings]**
- REST: routes in `crates/http/src/routes/*` (19 of them, for DMs, threads, reactions, etc., are collected in `http-routes.md`). **[partial fact]**
- Hosts: see `compare-electron-vs-phoenix.md` (in `phoenix-audit/re/`). **[fact]**

## Environment variables
`DISCORD_USER_DATA_DIR`, `DISCORD_DESKTOP_CDP_SOCKET`, `DISCORD_DESKTOP_DIAG_DUMP`, `DISCORD_DESKTOP_DIAG_INTERVAL_MS`, `DISCORD_DESKTOP_DIAG_TOP`, `DISCORD_DESKTOP_QUIET_MACHINE_NOTICES`, `DISCORD_DESKTOP_VIDEO_READBACK`, `DISCORD_GPUI_DAMAGE`, `DISCORD_HOOK_DIR`, `DISCORD_PIPEWIRE_LIBRARY`, `LIBDISCORD_ENV`, `LIBDISCORD_NET_WATCH`. `LIBDISCORD_NET_CAPTURE_AT_LAUNCH` is read, but its value is discarded (`capture.md`). The purposes of the others are inferred from their names and have not been verified. **[fact: names]**
