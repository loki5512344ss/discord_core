# Discord web client architecture

Research of a local snapshot, without running the client or making network requests. The source unit is a webpack module, not an original TypeScript file. An identifier is unique only within a chunk: for example, 841873 occurs in two builds. References below identify the specific instance. Minified variables were not renamed.

## Loading and code splitting

| Layer | Confirmed structure | Source |
|---|---|---|
| HTML | The startup page contains resource references; HTML was not executed | `web/app.html` |
| Main bundle | `web.7313b47fcaa51471.js` contains a table of numeric factories and the webpack runtime; supporting code outside the table is not a separate module | original chunk `web/assets/web.7313b47fcaa51471.js`, module 12303 in `web/modules/web.7313b47fcaa51471/12303.js` |
| Additional chunks | Registration form: `webpackChunkdiscord_app.push([[chunkId], {moduleId: factory}])`; factories were separated through static AST analysis | module 62986 in `web/modules/10071.4f37c6cd3f5104cf/62986.js`, original chunk `web/assets/10071.4f37c6cd3f5104cf.js` |
| Context imports | Module 12303 maps spritesheet resource names to ids; this is a webpack context, not a server route | module 12303 |
| WASM | The wrapper loads `4e382ce920233ca7.module.wasm` through webpack `n.v` and passes imported functions from JS | module 797916 in `web/modules/libdiscore-wasm-fetch.6526b078bcef681e/797916.js` |
| Core initialization | Shared promise in `_libdiscoreInitPromise`, result in `_libdiscoreWasm`; the overlay branch does not run this initialization; unsupported browsers and retries are handled | module 349627 in `web/modules/libdiscore-wasm-fetch.6526b078bcef681e/349627.js` |
| JS/WASM boundary | `__wbg_ptr` pointers, linear memory, string conversion, `free`, `FinalizationRegistry` are visible wasm-bindgen glue | module 841873 in `web/modules/libdiscore-wasm-fetch.6526b078bcef681e/841873.js` |

## State and event flow

```mermaid
flowchart LR
  A[UI actions / data adapters] --> D[Dispatcher]
  D --> S[JS stores]
  S --> R[React bindings]
  D -. available API, full coverage not proven .-> W[FluxApi in WASM]
  W -. replication .-> S
  S --> C[Local tables and caches]
```

Arrows describe discovered interfaces, not a verified trace of the running application. The evidence is given in the table.

| Component | Structure | Source |
|---|---|---|
| Dispatcher instance | Created with `new mk(...)`, export `h`; dependencies are injected at creation | module 73153 in `web/modules/web.7313b47fcaa51471/73153.js` |
| Flux infrastructure | `dispatch`, `subscribe`, `unsubscribe`; stores have `waitFor`, `emitChange`; React is connected through `connectStores`; persisted/device/offline variants exist | module 855986 in `web/modules/web.7313b47fcaa51471/855986.js` |
| GuildStore | KV database `guilds`, id/list/count selectors, handlers for connection opening, guild creation, update, deletion, and cache loading | module 71393 in `web/modules/web.7313b47fcaa51471/71393.js` |
| ChannelStore | Channel indexes and lazy reading of guild channels; load generation is checked after waiting | module 734057 in `web/modules/web.7313b47fcaa51471/734057.js` |
| UserStore | User cache, snake_case to camelCase normalization, model update/merge | module 287809 in `web/modules/web.7313b47fcaa51471/287809.js` |
| MessageStore | Per-channel message collections, optimistic nonce, loading, editing, deletion, reactions, clearing on logout | module 596344 in `web/modules/web.7313b47fcaa51471/596344.js` |
| Threads | ThreadMembersStore keeps counts/preview; JoinedThreadsStore keeps current user membership and mute | module 802958 in `web/modules/web.7313b47fcaa51471/802958.js`, module 152007 in `web/modules/web.7313b47fcaa51471/152007.js` |
| Disk abstraction | Access to channels, messages, guilds, readStates, userSettings tables and transactions; database selected by current user | module 723176 in `web/modules/web.7313b47fcaa51471/723176.js` |
| Rust core connection | `FluxApi.connectStore`, `dispatchAction`, `flushReplicationStates`, `getRegisteredActionTypes`, `findStoresThatCanHandleActionType`; these are visible ABI calls, not core internals | module 841873 |

Store names extracted from `displayName` are in `stores.tsv`. This is a catalog of discovered names, not proof that every store is created simultaneously. The handler catalog is `dispatch-handlers.tsv`; it includes local UI actions and therefore is not a Gateway dispatch list.

## Coverage and limitations

`web/modules/index.tsv` records all discovered factories; `web/modules/manifest.json` contains statistics for all 381 JS files. Files marked “skipped: identification/telemetry” were not extracted. Filtering is conservative: a mixed module is excluded entirely. This reduces the completeness of the transport and route map.

The snapshot covers JS glue for libdiscore. The presence of FluxApi does not establish that the entire Gateway, REST, or all stores have moved to WASM. This snapshot does not prove that the web core and Phoenix contain identical Rust code; Phoenix findings are discussed separately in the [comparison](../compare/electron-vs-phoenix-web.md).
