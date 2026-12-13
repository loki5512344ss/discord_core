# Phoenix 2.0.101321: обзор

Источник: `phoenix-audit/` (сборка stable для Linux). Уровень уверенности указан в скобках: **[факт]** проверено по файлам, **[вывод]** следует из фактов, **[предположение]**.

## Пакет

<!-- Phoenix 2.0.101321 Linux archive: http://185.176.94.38/phoenix-official-2.0.101321.zip -->

- `bin/discord-phoenix` (416 МБ, ELF x86-64, PIE, stripped), обёртка `Discord`, манифест `discord-packaging.json` (`channel: stable`, `runtime_executable: Discord`). **[факт]**
- `lib/discord-phoenix/`: медиаядро `libdiscord_media_core.so` (112 МБ), `discord_media`, `video-codec-probe`, `discord-openh264-helper`, `discord-desktop-crash-handler`, модели шумоподавления Krisp (`*.kef`), встроенный CEF в `modules/discord_cef-0/`. **[факт]**
- Лицензия: свой код проприетарный, сторонние компоненты перечислены в `share/doc/.../ThirdPartyNotices.html` (см. `dependencies.md`). **[факт]**

## Сборка
- Rust `1.102.0-nightly (739adecd4 2026-11-24)`, clang 20.1.2, LLD. Отладочных символов нет, отдельный файл указан в `.gnu_debuglink`, но его в пакете нет. **[факт]**
- Пути исходников в сообщениях паник дают карту кода (`architecture.md`): ~5600 файлов, 247 крейтов, в том числе `discord/crates/*` (ядро), `discord/desktop/*` (интерфейс), `discord/media_engine/*`. **[факт]**

## Архитектура
- Интерфейс на GPUI (вендорная копия `gpui-pre`, бэкенды `gpui-pre-linux`, `gpui-pre-wgpu`), дизайн-система `mana-*`, анимации и раскладка `leyline`. **[факт: имена путей]**
- Ядро: `crates/client` (состояние, операции), `crates/http` (REST), `crates/gateway` (WebSocket, сжатие, сессия), `crates/net` (DNS, пул соединений, SOCKS/туннель, захват), `crates/state-core` (кэш), `crates/markup` (разметка сообщений), `crates/voice` и `crates/ops-voice` (голос), `crates/disk` (хранение, секреты). **[факт: имена], назначение [вывод]**
- Web-вставки: CEF (`discord-desktop-cef`), в том числе для частей, которые не переписаны нативно. **[вывод]**

## Сеть
- Gateway: `wss://gateway.discord.gg`, сжатие `zstd-stream` с откатом на `zlib-stream`, хранение `resume_gateway_url`. Подробности: `phoenix-audit/re/protocol/gateway.md`. **[факт: строки]**
- REST: маршруты в `crates/http/src/routes/*` (19 из них для ЛС, тредов, реакций и т.д. собраны в `http-routes.md`). **[факт частично]**
- Хосты: см. `compare-electron-vs-phoenix.md` (в `phoenix-audit/re/`). **[факт]**

## Переменные окружения
`DISCORD_USER_DATA_DIR`, `DISCORD_DESKTOP_CDP_SOCKET`, `DISCORD_DESKTOP_DIAG_DUMP`, `DISCORD_DESKTOP_DIAG_INTERVAL_MS`, `DISCORD_DESKTOP_DIAG_TOP`, `DISCORD_DESKTOP_QUIET_MACHINE_NOTICES`, `DISCORD_DESKTOP_VIDEO_READBACK`, `DISCORD_GPUI_DAMAGE`, `DISCORD_HOOK_DIR`, `DISCORD_PIPEWIRE_LIBRARY`, `LIBDISCORD_ENV`, `LIBDISCORD_NET_WATCH`. Переменная `LIBDISCORD_NET_CAPTURE_AT_LAUNCH` читается, но значение выбрасывается (`capture.md`). Назначение остальных по именам, не проверено. **[факт: имена]**
