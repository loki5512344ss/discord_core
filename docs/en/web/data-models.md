# Main data models

This document describes observed JS models and normalization from server objects. These are partial client schemas, not a server validation contract. Type `ID` below denotes an identifier value; handlers compare and index it but do not validate the snowflake format. Types inferred from defaults or operations are marked as inferences; a missing field often becomes `undefined`, `null`, or an empty collection.

## User

Source for all table rows: module 619019 in `web/modules/web.7313b47fcaa51471/619019.js`; update normalization: module 287809 in `web/modules/web.7313b47fcaa51471/287809.js`.

| Model fields | Type / default | Input and purpose |
|---|---|---|
| `id` | ID | User key |
| `username`, `discriminator` | string, `""` / `"0000"` | Direct copying with a default |
| `avatar`, `email`, `phone` | string or null (inference), null | Nullable values |
| `verified`, `bot`, `system`, `mfaEnabled`, `mobile`, `desktop`, `hasBouncedEmail` | boolean (from default), false | Snake_case and camelCase accepted for some fields |
| `premiumType` | enum/number or null/undefined | Input 0 becomes null |
| `flags`, `publicFlags`, `purchasedFlags`, `premiumUsageFlags` | bitmasks, default 0; full range not established | User privileges and attributes |
| `globalName`, `banner` | nullable/optional string (inference) | global_name → globalName |
| `guildMemberAvatars` | map, default `{}` | Per-guild avatars |
| `primaryGuild` | transformed object or null | Nested normalization |
| `avatarDecorationData`, `collectibles`, `displayNameStyles`, `typingIndicatorStyle`, `premiumState`, `perks`, `restrictedSchedule` | nested models; complete schemas not established | Separate converters are used |
| `appTransactionIds` | input value or null; exact type unknown | app_transaction_ids → appTransactionIds |

## Guild

Source: module 537975 in `web/modules/web.7313b47fcaa51471/537975.js`; storage and date restoration: module 71393 in `web/modules/web.7313b47fcaa51471/71393.js`.

| Model fields | Observed type | Conversion |
|---|---|---|
| `id`, `ownerId`, `application_id` | ID; application_id allows null | owner_id → ownerId |
| `name`, `description`, `icon`, `splash`, `banner`, `homeHeader` | string / nullable (inference) | Most media fields receive null when absent |
| `features` | collection of attributes after a helper | Should not be treated as an array without checking the converter |
| `joinedAt` | Date or null | Cache/connection data is normalized |
| `preferredLocale` | string (inference) | preferred_locale or default |
| `afkChannelId`, `systemChannelId`, `rulesChannelId`, `publicUpdatesChannelId` | ID or null | snake_case → camelCase |
| `afkTimeout`, `verificationLevel`, `explicitContentFilter`, `mfaLevel`, `premiumTier` | numeric values/enum (inference) | Defaults used when absent |
| `premiumSubscriberCount`, `maxMembers`, `maxVideoChannelUsers` | number (inference) | Counters and limits |
| `premiumProgressBarEnabled` | boolean (inference) | Input or default |
| `premiumProgressBarEnabledUserUpdatedAt` | Date or null | Date created explicitly |
| `guildTheme`, `premiumFeatures`, `profile` | nested nullable objects | Partial schemas; not fully recovered |

## Channel and Thread

All rows: module 95701 in `web/modules/web.7313b47fcaa51471/95701.js`. A single hierarchy includes DM, group DM, guild text/voice/stage, category, announcement, forum, media, threads, and other variants. Fields depend on the subclass; this is not a single object with all fields required.

| Fields | Type / semantics |
|---|---|
| `id`, `guild_id`, `parent_id`, `ownerId`, `application_id` | ID; guild_id defaults to null |
| `type`, `name` | channel type enum / string; defaults guild-text / empty string |
| `topic`, `position`, `bitrate`, `userLimit`, `nsfw`, `flags`, `rateLimitPerUser` | public getters over `_` fields; defaults visible in getters: topic `""`, position 0, bitrate 64000, userLimit 0 |
| `permissionOverwrites` | map/object; default frozen `{}` |
| `recipients`, `rawRecipients`, `nicks` | recipient/name collections for DM; recipients are copied and sorted |
| `lastMessageId`, `lastPinTimestamp`, `lastNonMessageActivityTimestamp` | ID / time values; full normalization depends on the subclass |
| `rtcRegion`, `videoQualityMode` | voice channel parameters |
| `defaultAutoArchiveDuration`, `defaultThreadRateLimitPerUser` | numeric thread parameters (inference) |
| `threadMetadata`, `member` | nested structures; complete wire contract unknown |
| `memberCount`, `messageCount`, `memberIdsPreview` | counters and an ID array (inference) |
| `availableTags`, `appliedTags` | arrays, default `[]` in the corresponding subclasses |
| `defaultReactionEmoji`, `defaultSortOrder`, `defaultForumLayout`, `defaultTagSetting` | forum channel settings |

## Message

Source: module 383233 in `web/modules/web.7313b47fcaa51471/383233.js`; partial update application and optimistic reconciliation: module 596344 in `web/modules/web.7313b47fcaa51471/596344.js`.

| Fields | Type / default |
|---|---|
| `id`, `channel_id`, `author` | ID, ID, author object; copied from input |
| `type`, `content` | enum / string, default DEFAULT / `""` |
| `timestamp`, `editedTimestamp` | default `new Date()` / null; a default alone does not prove the type of every input |
| `attachments`, `embeds`, `components`, `codedLinks` | arrays, default `[]`; complete nested schemas not recovered |
| `mentions`, `mentionRoles`, `mentionChannels` | arrays, default `[]` |
| `mentioned`, `mentionEveryone`, `pinned`, `tts`, `blocked`, `ignored`, `bot` | boolean, default false |
| `flags`, `state` | bitmask default 0 / enum default SENT |
| `nonce` | input value or undefined; used to reconcile a temporary message |
| `reactions`, `stickers`, `stickerItems`, `messageSnapshots` | arrays, default `[]` |
| `webhookId`, `applicationId`, `application`, `activity`, `activityInstance`, `call`, `messageReference` | values or null; nested schemas unknown |
| `interaction`, `interactionData`, `interactionMetadata`, `interactionError` | nullable interaction values |
| `poll`, `roleSubscriptionData`, `purchaseNotification`, `sharedClientTheme` | additional optional models |

## Reaction

Reactions are stored in Message as an array; updates work both per emoji and in batches. Established operations include `addReactionBatch`, `removeReactionsForEmoji`, and reset to `[]` (modules 383233, 596344). The following fields are confirmed by model operations in module 383233; whether they are required on the wire is unknown.

| Field | Observed type and meaning |
|---|---|
| `emoji` | object/value, compared by an emoji helper function |
| `count`, `burst_count` | number: increments/decrements of normal and burst reactions |
| `me`, `me_burst`, `me_vote` | boolean: own reaction by kind |
| `count_details` | object with numeric `normal`, `burst`, optional `vote` |
| `burst_colors` | array; when colors are absent, uses the supplied set or an empty array |

The code updates normal, burst, and vote separately; reducing all kinds to a single `count` is incompatible (module 383233, reaction addition and removal methods).

## ReadState

| Observed part | Type / status | Source |
|---|---|---|
| `readStates` table | separate local database table with transactional access | module 723176 in `web/modules/web.7313b47fcaa51471/723176.js` |
| `mention_count`, `read_state_type` | input fields; count is compared to 0; state type is compared to CHANNEL | module 458294 in `web/modules/web.7313b47fcaa51471/458294.js` |
| `mentionCounts[channelId]` | `{count, isMentionLowImportance}` in the internal guild aggregate | module 458294 |
| Complete ack/read-state record | Not recovered: the main ReadStateStore is in excluded module 217366 | `web/modules/index.tsv` |

GuildReadStateStore is a per-guild aggregate, not an exact ReadState wire model. It cannot establish the complete ACK protocol.

## ThreadMember and local join record

Source: module 152007 in `web/modules/web.7313b47fcaa51471/152007.js`; additional counter: module 802958 in `web/modules/web.7313b47fcaa51471/802958.js`.

| Local record field | Type / construction |
|---|---|
| `threadId`, `guildId` | ID, thread and guild key |
| `flags` | bitmask; local joining starts at 0 |
| `muted` | boolean; controls a local timer |
| `muteConfig` | nested object; uses `end_time`, complete schema unknown |
| `joinTimestamp` | Date, explicitly created from input |

Internal `THREAD_MEMBER_UPDATE` also contains `userId`; the store applies it only to the current user. This is an own-membership record, not a complete member list. `ThreadMembersStore` separately keeps `{guildId, parentId, memberCount, memberIdsPreview}` by thread id.
