English | [Русский](README.ru.md)

# Documentation

These notes document the reverse engineering of Discord's web client, Electron
shell, and Phoenix native client, and their comparison with `discord_core`.
The English documentation is in [en/](en/); the matching Russian documentation
is in [ru/](ru/). Both trees use the same filenames.

Raw Discord binaries, JS bundles, string dumps and Ghidra databases are intentionally not part of this repository; only documentation and helper scripts are.

## How to read

Start with the architecture and comparison notes for context. Read the protocol
notes for individual transports and contracts, then the REST coverage matrix for
the relationship between the research and the library. [TODO](en/TODO.md) tracks
open questions and distinguishes research from integration work.

Evidence markers preserve the source notes' confidence levels: `[fact]`,
`[inference]`, `[assumption]`, and `[unresolved]`. Source letters such as P, W, E,
D, S, and B retain their definitions in the individual documents. A string or
function map alone does not confirm runtime behavior. Paths to absent raw
artifacts appear as inline code rather than repository links.

## Contents

| Area | Documents |
|---|---|
| Open questions | [TODO](en/TODO.md) |
| Protocol | [HTTP](en/protocol/http.md), [Gateway](en/protocol/gateway.md), [HTTP routes](en/protocol/http-routes.md), [Traffic capture](en/protocol/capture.md), [Phoenix live capture before sign-in](en/protocol/live-capture.md), [Voice](en/protocol/voice.md), [Startup sequence](en/protocol/startup-sequence.md) |
| Comparisons | [Electron vs Phoenix](en/compare/electron-vs-phoenix.md), [Web, Electron, and Phoenix](en/compare/electron-vs-phoenix-web.md), [REST coverage](en/compare/rest-coverage.md) |
| Phoenix | [Overview](en/phoenix/overview.md), [Architecture](en/phoenix/architecture.md), [Dependencies](en/phoenix/dependencies.md), [Extensibility and Wasm](en/phoenix/extensibility-and-wasm.md) |
| Electron | [Main process](en/electron/main-process.md), [Preload](en/electron/preload.md), [IPC](en/electron/ipc.md), [Native modules](en/electron/native-modules.md) |
| Web | [Architecture](en/web/architecture.md), [Data models](en/web/data-models.md), [Features](en/web/features.md), [Gateway](en/web/gateway.md), [REST routes](en/web/rest-routes.md) |
| Shared tools | [Helper scripts](tools/README.md) |

See the [project README](../README.md) for the library's behavior, usage, and limitations.
