# Gateway and internal events

This document separates transport protocol messages from internal Flux actions. The client was not run; network exchanges were not captured. Mixed modules containing excluded features were skipped entirely. This is not a complete Gateway specification.

## Transport: what was established

| Question | Result | Evidence / boundary |
|---|---|---|
| Numeric opcodes | Not established from the allowed portion of the snapshot | Allowed extracted modules contain no confirmed Gateway opcode table; `web/modules/index.tsv` records omissions |
| `op/d/s/t` envelope | Complete wire form not confirmed | Store handlers receive already converted actions, for example module 596344 |
| IDENTIFY | Fields outside the excluded block were also not recovered: the corresponding transport factory is skipped entirely | Mixed module omission rule; list in the index. The excluded block was not analyzed |
| Heartbeat / ACK | Interval, timer algorithm, and response to lost ACK are unknown | Internal store actions cannot establish the transport timer |
| RESUME | Command shape, re-identification conditions, and sequence persistence in the web client are unknown | No allowed confirmed trace is available |
| Compression | Selection of zlib/zstd specifically for web Gateway is not established | Native zstd presence in Electron does not prove its use for Gateway |
| Reconnection | Stores handle `CONNECTION_OPEN`, `RESET_SOCKET`, `LOGOUT`; wire conditions that generate them are unknown | module 71393 in `web/modules/web.7313b47fcaa51471/71393.js`, module 596344 in `web/modules/web.7313b47fcaa51471/596344.js` |

Phoenix separately has known strings about zstd-stream and fallback to zlib-stream, but this behavior cannot be attributed to the web client: [comparison](../compare/electron-vs-phoenix-web.md).

## Event names and data shapes after adaptation

The following are **internal actions** semantically close to server dispatches. A matching server event name does not prove a matching structure. CamelCase, `Date`, the Channel model, and optimistic flags may appear after deserialization. `?` here means the handler allows a missing value, not whether the server protocol requires the field.

| Action | Fields read / shape | Store behavior | Source |
|---|---|---|---|
| `CONNECTION_OPEN` | `guilds: array`, `unavailableGuilds: array` | Reconciles guilds with the existing database and deletes missing ones | module 71393 in `web/modules/web.7313b47fcaa51471/71393.js` |
| `GUILD_CREATE`, `GUILD_UPDATE` | `guild: object` | Creates/updates a Guild record; allows an incomplete description when cached data exists | module 71393 |
| `GUILD_DELETE` | `guild: {id, unavailable?}` | Deletes only if not unavailable | module 71393 |
| `GUILD_MEMBER_ADD` | `guildId`, `joinedAt: string or Date`, `user: {id}` | Updates join time for the current user | module 71393 |
| `MESSAGE_CREATE` | `channelId`, `message`, `optimistic?`, `isPushNotification?` | Inserts a message, reconciles optimistic nonce; separate push branch | module 596344 in `web/modules/web.7313b47fcaa51471/596344.js` |
| `MESSAGE_UPDATE` | `message: {id, channel_id, ...partial}` | Updates only an existing message | module 596344 |
| `MESSAGE_DELETE` | `id`, `channelId`, `local?` | Deletes a message and related local indexes | module 596344 |
| `MESSAGE_DELETE_BULK` | `ids: array`, `channelId` | Bulk deletion | module 596344 |
| `MESSAGE_REACTION_ADD_MANY` | `channelId`, `messageId`, `reactions: array` | Reaction batch accounting for the current user | module 596344 |
| `MESSAGE_REACTION_REMOVE_ALL` | `channelId`, `messageId` | Resets reactions to `[]` | module 596344 |
| `MESSAGE_REACTION_REMOVE_EMOJI` | `channelId`, `messageId`, `emoji` | Removes reactions for a specific emoji | module 596344 |
| `THREAD_CREATE`, `THREAD_UPDATE` | `channel: Channel` | Updates memberCount and memberIdsPreview | module 802958 in `web/modules/web.7313b47fcaa51471/802958.js` |
| `THREAD_LIST_SYNC` | `threads: array`; also `guildId`, `members?` for the joined-store | Synchronizes channels and membership | module 802958; module 152007 in `web/modules/web.7313b47fcaa51471/152007.js` |
| `THREAD_MEMBERS_UPDATE` | `id`, `guildId`, `memberCount`, `memberIdsPreview?`, `addedMembers?`, `removedMemberIds?` | Updates counters and current user membership | modules 802958, 152007 |
| `THREAD_MEMBER_UPDATE` | `id`, `userId`, `guildId`, `flags`, `muted`, `muteConfig`, `joinTimestamp` | Applies only to the current user | module 152007 |
| `THREAD_DELETE` | `channel: {id}` | Deletes the thread record and membership | modules 802958, 152007 |
| `TYPING_STOP` | `channelId`, `userId`, `guildId` | Locally stops the typing indicator | module 741961 in `web/modules/web.7313b47fcaa51471/741961.js` |

Complete automatically discovered handler catalog: `dispatch-handlers.tsv`. It lists object keys with functions and explicitly destructured fields of the first parameter. It does **not** establish the action source, wire types, required fields, nested schemas, or registration of every match in the dispatcher. Handlers passed by function name require manual reading and are not automatically included in this catalog.

## Local actions that cannot be treated as Gateway dispatches

`LOCAL_MESSAGE_CREATE`, `MESSAGE_SEND_FAILED`, `THREAD_CREATE_LOCAL`, `THREAD_MEMBER_LOCAL_UPDATE`, `LOAD_MESSAGES_SUCCESS`, and `SEARCH_MESSAGES_SUCCESS` belong to internal client coordination (modules 596344, 152007, 802958). In particular, a REST response may trigger `THREAD_UPDATE`: module 7909 in `web/modules/web.7313b47fcaa51471/7909.js`. Constructing a server protocol from a simple Flux action list is therefore incorrect.
