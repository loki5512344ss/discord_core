# Web client features by area

This maps capabilities with models, stores, or calling functions found in the local JS snapshot. Code presence does not mean a feature is enabled for every account, platform, or experiment. Network operations and user flows were not run. Sources identify state or call implementations, not merely interface text.

| Area | Confirmed client parts | Source |
|---|---|---|
| Messages | Display model, local creation, optimistic nonce, send errors, partial updates, deletion, and bulk deletion | module 383233 in `web/modules/web.7313b47fcaa51471/383233.js`, module 596344 in `web/modules/web.7313b47fcaa51471/596344.js` |
| Message content | Attachments, embeds, components, stickers, snapshots, poll, and interaction model fields | module 383233 |
| Reactions | Normal, burst, and vote; own reactions, batch addition, removal by emoji | module 383233, module 596344 |
| Channels | Type hierarchy, permissions, topic, position, typing rate limit, server field conversion | module 95701 in `web/modules/web.7313b47fcaa51471/95701.js` |
| Channel configuration | Channel settings PATCH, deletion, voice status, and linked lobby | module 435183 in `web/modules/web.7313b47fcaa51471/435183.js` |
| Direct and group channels | Specialized recipient models and sorting; channel index | module 95701, module 734057 in `web/modules/web.7313b47fcaa51471/734057.js` |
| Guilds | Models and cache, record creation/update/deletion, unavailable guilds, cache restoration | module 537975 in `web/modules/web.7313b47fcaa51471/537975.js`, module 71393 in `web/modules/web.7313b47fcaa51471/71393.js` |
| Profiles | User model, global name, guild avatars, decorations, and premium fields | module 619019 in `web/modules/web.7313b47fcaa51471/619019.js`, module 287809 in `web/modules/web.7313b47fcaa51471/287809.js` |
| Forums and threads | Tags, sorting, auto-archive, joining/leaving, pinned flags, mute, and thread search | module 95701, module 7909 in `web/modules/web.7313b47fcaa51471/7909.js`, module 152007 in `web/modules/web.7313b47fcaa51471/152007.js` |
| Thread membership | Member count and preview, record synchronization and deletion | module 802958 in `web/modules/web.7313b47fcaa51471/802958.js` |
| Thread loading | Fetching an individual channel and bulk loading by thread_ids | module 353202 in `web/modules/web.7313b47fcaa51471/353202.js` |
| Typing | Local start/stop and POST to the symbolic TYPING URL, indicator timer | module 414798 in `web/modules/web.7313b47fcaa51471/414798.js`, module 741961 in `web/modules/web.7313b47fcaa51471/741961.js` |
| Read state | read_states table, per-guild mention count aggregates; complete ACK protocol not established | module 723176 in `web/modules/web.7313b47fcaa51471/723176.js`, module 458294 in `web/modules/web.7313b47fcaa51471/458294.js` |
| Mentions | List retrieval with before, limit, guild_id, roles, everyone, feature filters; record deletion | module 378939 in `web/modules/web.7313b47fcaa51471/378939.js` |
| Webhooks | Retrieval by channel/guild, creation, editing, deletion | module 824953 in `web/modules/web.7313b47fcaa51471/824953.js` |
| Boost | Retrieval of slots and applied boosts, application/removal, slot cancellation/resumption | module 559201 in `web/modules/web.7313b47fcaa51471/559201.js` |
| Gifts | Retrieval, creation, revocation, and delivery of gift codes | module 869038 in `web/modules/web.7313b47fcaa51471/869038.js` |
| Application commands | Autocomplete interactions and command permission changes | module 721768 in `web/modules/web.7313b47fcaa51471/721768.js` |
| Activities | Separate shelf and embedded activity stores; availability depends on the environment | module 918052 in `web/modules/web.7313b47fcaa51471/918052.js`, module 933958 in `web/modules/web.7313b47fcaa51471/933958.js` |
| Voice and video | ChannelRTCStore, VideoSpeakerStore, voice/stage channel parameters; these do not establish the complete media transport | module 628983 in `web/modules/web.7313b47fcaa51471/628983.js`, module 94247 in `web/modules/web.7313b47fcaa51471/94247.js`, module 95701 |
| Clips | Clip storage and automatic clip capabilities; specific platform availability not established | module 419490 in `web/modules/web.7313b47fcaa51471/419490.js`, module 507868 in `web/modules/web.7313b47fcaa51471/507868.js` |
| Appearance | Client theme background and saved theme stores | module 47671 in `web/modules/web.7313b47fcaa51471/47671.js`, module 74396 in `web/modules/web.7313b47fcaa51471/74396.js` |
| Accessibility | Separate accessibility state | module 775602 in `web/modules/web.7313b47fcaa51471/775602.js` |
| Offline/cache | Per-user messages, guilds, channels, settings tables; lazy channel reading | module 723176, module 734057 |
| Local RPC communication | HTTP call to localhost `/rpc` with cmd/args/evt/nonce | module 129014 in `web/modules/web.7313b47fcaa51471/129014.js` |
| Shared WASM core | FluxApi for store registration and action forwarding | module 841873 in `web/modules/libdiscore-wasm-fetch.6526b078bcef681e/841873.js` |

Additional areas are represented in the store catalog `stores.tsv`, call catalog `rest-calls.tsv`, and handler catalog `dispatch-handlers.tsv`. These catalogs guide further reading and do not prove that user features are complete. Excluded features and their implementation details are not described. Transport and schema limitations are listed in [gateway.md](gateway.md) and [data-models.md](data-models.md).
