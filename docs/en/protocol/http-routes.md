# HTTP: target routes of the user client

Investigated on December 11, 2026, expanded on December 13, without running Phoenix or making requests to the Discord API. The document contains methods, paths, parameters, bodies and responses with separate sources. The `discord_core` code was not modified. Paths are relative to the REST API prefix; the embedded Phoenix configuration uses **/api/v9**, established statically from the constructors below, not from a live request.

Notation: `snowflake` is a decimal JSON string, `int` is a JSON integer, `?` after a name marks an optional field, `T/null` or `T|null` allows null. An absent field and null are not equivalent. `c`, `m`, `g`, `u` are channel, message, guild and user IDs. Each column specifies its source separately: **D** is docs.discord.food (links below), **S** is binary strings, **B** is decompilation or disassembly with addresses and associated ELF data/relocations. A string's presence alone does not confirm the method, body schema or response. A success HTTP code is not attributed to the binary unless recovered.

| Operation | Method and source | Path and source | Query and source | Body and source | Response and source |
|---|---|---|---|---|---|
| Create/open a DM | `POST` **D:C** | `/users/@me/channels` **S**, **D:C** | None documented **D:C** | JSON `recipients: snowflake[]`, exactly one other user for a DM. The alternative `recipient_id: snowflake` is marked deprecated **D:C**. The Phoenix body has not been recovered | Private `Channel` object; returns the existing DM if one exists **D:C** |
| List DMs/private channels | `GET` **D:C** | `/users/@me/channels` **S**, **D:C** | None documented **D:C** | None **D:C** | `Channel[]` of active private channels, including group DMs; not a complete archive of all past DMs **D:C** |
| Create a thread from a message | `POST` **B**, **D:C** | `/channels/{c}/messages/{m}/threads` **B: vaddr 0x165e003b, Ghidra 0x166e003b**, **D:C** | None documented **D:C** | **B:** `name: string`, `auto_archive_duration: int`, `type?: int`, `location?: string` (optional JSON string), shared `CreateThread`, analysis dated 2026-12-13 below. **D:C:** `name` (1–100), `auto_archive_duration?` (60/1440/4320/10080), `rate_limit_per_user?` (0–21600); this is a separate documented schema | Thread `Channel`; thread ID equals `m`; type 11 for text, 10 for news **D:C** |
| Create a thread without a message | `POST` **B**, **D:C** | `/channels/{c}/threads` **B: vaddr 0x165df3e7, Ghidra 0x166df3e7**, **D:C** | None documented **D:C** | **B:** the same `CreateThread`: `name`, `auto_archive_duration` always, `type?`, `location?`. **D:C:** `name`, `auto_archive_duration?`, `rate_limit_per_user?`, `type` (11 public / 12 private), `invitable?`; the requirement for `type` in v10 is a documentation claim, not a serializer claim | Thread `Channel` **D:C**. For forum/media, the documentation additionally describes `message` and `applied_tags` |
| Join a thread | `PUT` **D:C** | `/channels/{c}/thread-members/@me` **D:C**; S contains only the fragment `/thread-members` | None functionally required **D:C** | None **D:C** | `204`, empty; the thread must be unarchived **D:C** |
| Leave a thread | `DELETE` **D:C** | `/channels/{c}/thread-members/@me` **D:C** | None functionally required **D:C** | None **D:C** | `204`, empty; the thread must be unarchived **D:C** |
| Add own reaction | `PUT` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/@me` **D:M**; S confirms only `/reactions` | `type?: int` (0 regular, 1 burst; default 0) **D:M** | None **D:M** | `204`, empty **D:M** |
| Delete own reaction | `DELETE` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/{reaction_type}/@me` **D:M** | None documented **D:M** | None **D:M** | `204`, empty **D:M** |
| Delete a user's reaction | `DELETE` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}/{reaction_type}/{u}` **D:M** | None documented **D:M** | None **D:M** | `204`, empty; deleting another user's reaction requires `MANAGE_MESSAGES` **D:M** |
| List users who reacted | `GET` **D:M** | `/channels/{c}/messages/{m}/reactions/{emoji}` **D:M** | `after?: snowflake`, `limit?: int` (1–100, default 25), `type?: int` (default 0) **D:M** | None **D:M** | Array of partial `User`, not an array of Reaction aggregates **D:M** |
| Edit a message | `PATCH` **D:M** | `/channels/{c}/messages/{m}` **D:M**, S contains `/messages` | None documented **D:M** | JSON `content?: string/null` (up to 2000), `allowed_mentions?: object/null`, `flags?: int/null` (`SUPPRESS_EMBEDS` can be changed), `attachments?: partial Attachment[]/null`; see multipart below **D:M**. The documentation forbids `embeds` and `components` for user accounts | `Message` object **D:M** |
| Delete a message | `DELETE` **D:M** | `/channels/{c}/messages/{m}` **D:M** | None documented **D:M** | None **D:M** | `204`, empty; deleting another user's message in a guild requires `MANAGE_MESSAGES` **D:M** |
| Send a file as multipart with a message | `POST` **D:M,R**; for edit `PATCH` **D:M** | `/channels/{c}/messages` or `/channels/{c}/messages/{m}` for edit **D:M,R** | None documented **D:M** | `multipart/form-data`: `payload_json` is a JSON string of the message body without file bytes; `files[0]`…`files[n]` are binary parts with filename; `attachments` in JSON specifies the ID of the corresponding part and metadata **D:R**; S contains `payload_json` and `files[` | `Message` **D:M**. This is the general multipart form; availability of direct upload for a user-account is not confirmed by B, and the D:M notes require prior cloud upload |
| Prepare cloud attachments | `POST` **D:U** | `/channels/{c}/attachments` **D:U**; S contains `/attachments` | None documented **D:U** | JSON `files: [{id?: snowflake/null, filename: string, file_size: int, is_clip?: bool, original_content_type?: string}]`, 1–10 files **D:U** | Wrapper `{attachments: [{id: snowflake/null, upload_url: string, upload_filename: string}]}` according to the example **D:U**; not a bare array |
| Upload cloud attachment bytes | `PUT` **D:U** | Exact `upload_url` from the preceding response; a separate storage URL **D:U** | Already included in the issued URL **D:U** | Raw file bytes, **not multipart** **D:U** | The documentation does not specify an exact schema/single success code for the storage response. Then create/edit a message with `attachments: [{id, filename, uploaded_filename: upload_filename}]` **D:U** |
| Search a guild | `GET` **D:M** | `/guilds/{g}/messages/search` **D:M**; S contains `/messages/search` | Shared search schema below **D:M** | None **D:M** | SearchResult or `202` indexing-pending, see below **D:M** |
| Search a private channel | `GET` **D:M** | `/channels/{c}/messages/search` **D:M** | Shared search schema below, without `channel_id` **D:M** | None **D:M** | SearchResult or `202` indexing-pending **D:M**. The documentation describes this endpoint specifically for a private channel; a guild-channel is searched using the guild endpoint with `channel_id` |
| Mark a message as read (ack) | `POST` **B**, **D:A** | `/channels/{c}/messages/{m}/ack` **B: 0x1658757e**, **D:A** | None documented **D:A** | **B:** `token: string/null` always, `last_viewed?: int`, `flags?: int` (route `0x1658757e`); a second ack route `0x1658713c` sends `{manual: true, mention_count: int}`. **D:A:** token is optional in the server contract; last_viewed units are days since the Discord epoch **D:A**, not B; the `{token}` response is not byte-proven | JSON `{token: string/null}` **D:A**; an empty `204` cannot be required exclusively |
| Typing indicator | `POST` **D:C** | `/channels/{c}/typing` **D:C**; S contains `/typing` | None documented **D:C** | None **D:C** | Usually `204`, empty; with a per-user cooldown, `200` with `{message_send_cooldown_ms?: number, thread_create_cooldown_ms?: number}` **D:C** |

Emoji use UTF-8 percent-encoding as a single path segment: a Unicode emoji or custom `name:id`. `reaction_type` in the deletion path is 0 regular / 1 burst. On the checked D:M page, deletion **contains** this segment; compatibility of the variant without it with Phoenix or the current API has not been established here.

The planned `upload_attachment(multipart)` contract is **`POST /channels/{c}/messages`**, binary part **`files[0]`** plus **`payload_json`**, returning **`Message`**. It is based on general documentation D:M,R and was not recovered from Phoenix. A separate CDN/storage `PUT` applies only to cloud upload, does not implement this multipart method and is also not confirmed as Phoenix behavior in this investigation.

When editing, `attachments` is the full list of attachments that should remain after the edit (also new ones starting with v10). `attachments: []` removes all; omitting the field preserves existing attachments. Do not automatically replace an absent list with an empty one. According to the D:M notes, user uploads must use cloud upload; the general multipart contract D:R does not prove that direct multipart sending is available to the current user-account. This is a material uncertainty for implementing `upload_attachment(multipart)`, not a confirmed Phoenix contract. `POST /channels/{c}/attachments` accepts JSON descriptions, not a multipart file.

The previously agreed minimum set based on documentation: DM, `{recipients: [id]}`; thread from message, `name` and optional `auto_archive_duration`/`rate_limit_per_user`, without `type`/`invitable`; search, `content?: string`, `offset?: int`; ack, `{token: null, last_viewed?: int}`. This is an implementation choice based on D, **not an exact reproduction of Phoenix**: the shared CreateThread found on 2026-12-13 always serializes auto_archive_duration and allows type/location, but does not contain rate_limit_per_user. `token: null` is now confirmed by B for ack; server-side token optionality, last_viewed units and the response `{token: string|null}` remain D:A.

For forum/media, creating a thread without a message requires `message: object` with the starter message content; `applied_tags?: snowflake[]` (up to 5). The response may additionally contain a `message` key. This is a separate case of the general `/threads`; a simple public/private thread API must not silently apply it to forum/media. Analytics context fields are intentionally excluded from the table.

Documented search query schema (table **D:M**; independently recovered
Phoenix behavior is provided in section #8 below):

| Parameters | Types and constraints |
|---|---|
| `content`, `contents`, `slop` | `string` up to 1024; `string[]` up to 100 tokenized conditions; `int` up to 100, default 2. Arrays are passed by repeating the query key, for example `contents=...&contents=...` |
| `channel_id`, `author_id`, `mentions`, `mentions_role_id`, `replied_to_user_id`, `replied_to_message_id` | `snowflake[]`; channel_id up to 500, author/mentions/roles/replies up to 100; channel_id does not apply to private search |
| `author_type`, `has`, `embed_type`, `embed_provider`, `link_hostname`, `attachment_filename`, `attachment_extension` | `string[]`; allowed enum/filters: D:M. `embed_provider`, `link_hostname`, `attachment_extension` up to 256 characters per value; filename up to 1024; up to 100 values for these four filters |
| `mention_everyone`, `pinned`, `include_nsfw` | `bool`; include_nsfw defaults to false, depends on account permissions |
| `min_id`, `max_id` | `snowflake`; may be used instead of offset for timestamp-sort |
| `limit`, `offset` | `int`, 1–25 default 25; offset up to 9975 |
| `sort_by`, `sort_order` | `timestamp` (default) / `relevance`; `asc` / `desc` (default); sort_order is ignored for relevance |
| `command_id`, `command_name` | `snowflake`, `string` up to 32; pass together; the documentation considers these parameters unstable |

SearchResult (**D:M**): `{total_results: int, messages: Message[][], doing_deep_historical_index: bool, documents_indexed?: int, channels?: Channel[], threads?: Channel[], members?: ThreadMember[]}`; the original response also contains `analytics_id: string`, which can be ignored for the functional contract. Message in search does not contain `reactions` and may have `hit: bool`. Do not flatten the nested array during deserialization. `202` returns `{message: string, code: 110000, documents_indexed: int, retry_after: number}`; this means waiting for indexing, not a successful empty SearchResult. The result count is unreliable during concurrent changes; the page size may be smaller than limit.

Minimum response models (**D:C,M**, fields may depend on the endpoint): DM `Channel`: `id`, `type` (1 DM, 3 group), `recipients: partial User[]`, `last_message_id?: snowflake|null`; thread: `id`, `type` (10/11/12), `guild_id?`, `parent_id?`, `owner_id?`, `name?`, `thread_metadata?` (`archived`, `auto_archive_duration`, `archive_timestamp`, `locked`, `invitable?`), `member?`, counters. Do not consider general Channel fields required for all its types. `Message` and `User` are the corresponding D:M and D:C objects at the structure links.

Evidence and limits of reverse engineering:

- First checked `phoenix-audit/phx.strings`: target fragments `/users/@me/channels`, `/threads`, `/thread-members`, `/messages`, `/reactions`, `/attachments`, `/messages/search`, `/ack`, `/typing`, `payload_json`, `files[`. General fields such as `recipient_id` and `auto_archive_duration` were not associated with an endpoint without additional evidence.
- Then `phoenix-audit/re/functions.tsv`: `routes/threads.rs` vaddr `0x165df229` (446 B, line 387), `0x165df3e7` (446 B, line 357), `0x165dfe82` (441 B, line 343), `0x165e003b` (475 B, line 373); `routes/search.rs` `0x1655c49d` (967 B, line 40), `0x1655c864` (707 B, line 123); `routes/read_states.rs` `0x165a2529` (502 B, line 31); `routes/attachments.rs` `0x165385cd` (838 B, line 238), `0x165391a3` (1663 B, line 118); `endpoints.rs` `0x151e1320` (2432 B, line 536), `0x1506f9a0` (576 B, line 625).
- Initial headless Ghidra process, readOnly/noanalysis, script `re/scripts/Decompile.java`: Ghidra address = vaddr + **0x100000**. Six functions were decompiled; five (`search` ×2, `attachments` ×2, `endpoints:536`) failed with overlapping instructions errors. This was the state of the first attempt; results of the follow-up investigation dated 2026-12-13 are provided below.
- In `0x165df3e7`, the path format is at Ghidra `0x01896740`: `/channels/{}/threads`; in `0x165e003b`, at `0x0197af65`: `/channels/{}/messages/{}/threads`. The bytes of these strings were additionally read using ELF LOAD mapping with base subtraction. These two associations confirm the paths, but not JSON fields or HTTP codes. Numeric discriminants in the request-builder were not interpreted as HTTP methods without checking the enum.
- `0x165dfe82` formats `/channels/{}/thread-members/@me/settings`, so it cannot be presented as join/leave. Uncertainties from the initial analysis of `0x165df229`, `0x165a2529` and `endpoints:625` were resolved by the follow-up investigation dated 2026-12-13 below; server contract limitations remain.
- The reference to `/tmp/opencode/dc-core2/` concerned the first session; those historical materials were not used in the follow-up investigation. Results dated 2026-12-13 are recorded here; temporary materials from the new session are removed before the report. Network behavior, permissions and endpoint currency were not checked live; unknowns in the binary are replaced with explicitly identified documentation, rather than assumptions.

docs.discord.food sources (read on the stated date):

- **C**: [Channels](https://docs.discord.food/resources/channel#list-private-channels), sections Create Private Channel, Create Thread from Message, Create Thread, Join/Leave Thread, Trigger Typing Indicator and Channel Object.
- **M**: [Messages](https://docs.discord.food/resources/message#search-guild-messages), sections Search Channel Messages, Create/List/Delete Reactions, Edit/Delete Message, Create Message, Attachment Object.
- **R**: [Reference / Uploading Files](https://docs.discord.food/reference#uploading-files).
- **U**: [Cloud Uploads / Create Message Attachments](https://docs.discord.food/topics/cloud-uploads#create-message-attachments). The wording "returns an array" differs from the JSON example with an `attachments` wrapper; the table follows the example and explicitly retains the discrepancy.
- **A**: [Read State / Acknowledge Message](https://docs.discord.food/topics/read-state#acknowledge-message).

## REST: threads, messages-log and message ack, 2026-12-13

GNU objdump/Capstone instructions, ELF `.rela.dyn`,
`.eh_frame_hdr` and `functions.tsv` were read again, without running the client, making network requests or
modifying the Ghidra project. All addresses below are **ELF vaddr**; add
`0x100000` in Ghidra. A zero GOT in the file image does not mean a missing call:
its target is recovered from the `R_X86_64_RELATIVE` addend.

Methods were verified using parser `0x17008faf`: comparison with `POST` at `0x17008fe1`
leads to discriminant 2 (`0x17009136`); with `PATCH` (`0x05d5f522`, 5 bytes)
at `0x1700908b–0x170090a0`, to 8 (`0x17009140`). Method constants
`0x019819b0` and `0x01985b78` start with 2 and 8 respectively; copying
the representation into the request builder was verified at `0x166163d8`. Enum values
were not taken from an assumed variant order in an external library.

### #11: shared CreateThread for two paths

`0x165df3e7` builds **POST /channels/{c}/threads**, and `0x165e003b` builds
**POST /channels/{c}/messages/{m}/threads**. The path formats at ELF
`0x01796740`/`0x0187af65` are compact Rust strings with control bytes,
not literal C strings with `{}`. Calls `0x165df43b` and `0x165e00a9`
go through GOT `0x18bfc378` to **the same serializer `0x16370f45`**.
The structure name is `CreateThread` (`0x0428b5a3`, length 12); method POST is passed
at `0x165df537`/`0x165e01a5` before shared constructor `0x162fbb68`.

| JSON key | ELF string; length | Association | Serializer behavior |
|---|---|---|---|
| `name` | `0x01913328`; 4 | key `0x16370fc7`, call `0x16370fd7` | Always, JSON string; chain `0x17cc12e0 → 0x17c54e00` |
| `type` | `0x01913e08`; 4 | check `0x16370f5a–0x16370f64`, key `0x16370fec` | Optional, omitted when word body+0x34 = `0xfffe`; when present, JSON integer from u16, without null |
| `auto_archive_duration` | `0x055936ef`; 21 | key `0x16371008`, call `0x16371015` | Always on the successful path, JSON integer from dword body+0x30 (`0x17cc1970 → 0x17ce1870`) |
| `location` | `0x018fb4d8`; 8 | check `0x16370f6b`, key `0x1637104d`, gate `0x16371043` | Optional JSON string, omitted when qword body+0x18 = -1; chain `0x1622838f` (null at -1) → `0x11dcfc66` → `0x11301955` (serde string) |

The complete successful path `0x16370f45–0x1637109e` contains exactly these four keys.
`rate_limit_per_user`, `invitable`, `message`, `applied_tags` are absent from it.
This differs from the D:C schema; documentation fields cannot be presented as Phoenix
serialization. The absence of `type` in the message-based call cannot be guaranteed: both
functions use the same serializer; values at all call sites have not been analyzed.
The requirement for `auto_archive_duration` here is serializer behavior, not
a server requirement. `location` is an **optional JSON string** (not an object/int/enum),
omitted at sentinel -1; its semantic content (snowflake vs arbitrary string)
**has not been established by static analysis; live traffic is required**. Ranges,
defaults and actual values of the other fields are also not established.

### #12: thread PATCH through /channels/{c}

`0x165df229` formats `/channels/{c}` (`0x0179be47`), calls
`[0x18bfc370] → 0x16371260` at `0x165df27d`, passes PATCH constant
`0x01985b78` at `0x165df379` and the shared constructor at `0x165df38e`.
The serializer name is **ThreadPatch**, `0x06624617`, length **11: the name length,
not the field count**. The successful path contains **12** conditional writes:

| Key | ELF key load | Absence condition in the internal body |
|---|---|---|
| `name` | `0x16371386` | qword +0x10 = -1 |
| `archived` | `0x163713ae` | byte +0x7a = 2 |
| `locked` | `0x163713d5` | byte +0x7b = 2 |
| `invitable` | `0x163713fe` | byte +0x7c = 2 |
| `auto_archive_duration` | `0x16371427` | dword +0x58 = 0 |
| `applied_tags` | `0x16371451` | qword +0x28 = -1 |
| `flags` | `0x16371477` | qword +0x00 = 0 |
| `rate_limit_per_user` | `0x163714a3` | dword +0x60 = 0 |
| `bitrate` | `0x163714cc` | dword +0x68 = 0 |
| `user_limit` | `0x163714f1` | dword +0x70 = 0 |
| `rtc_region` | `0x16371517` | qword +0x40 = -2 |
| `video_quality_mode` | `0x1637153c` | byte +0x78 = 0 |

The call from `ops/threads.rs:739`, `0x0d63d5ad → [0x18976c78] → 0x165df229`,
also agrees with this purpose. All field types and null semantics
have not been fully recovered; a zero in the Option representation does not automatically mean
omission of a user-supplied numeric value of 0. This is a ThreadPatch specialization,
not proof of the complete general Modify Channel contract.

### #13: endpoints.rs:625 and messages-log

`0x1506f9a0` is a helper for building a JSON map from 16-byte elements, with no URL of its own.
The chain `0x158f8420` (`endpoints.rs:622`) at `0x158f848c` →
`[0x18bbf740] → 0x1506b110`, then `0x1506b1ce → [0x18bbf7d0] → 0x1506f9a0` is proven.
The parent at `0x158f8788` loads **`/messages-log/guild-channels/get`**
(`0x01924460`, 32 bytes), passes the POST constant at `0x158f8781`, body in r8
at `0x158f877a` and calls `0x165fcf8d` at `0x158f879a`.

Confirmed body:

```text
POST /messages-log/guild-channels/get
{
  per_channel_limit: integer,
  last_synced_message_id_by_channel_id: {decimal_string: decimal_string, ...}
}
```

`per_channel_limit`: string `0x05d926ce`, 17 bytes, assembly at `0x158f84d6–0x158f84f1`,
serialization `0x158f8500` through `0x17c13230` from byte to JSON integer.
The second key is assembled from `0x05d926df`/`0x05d926ef` and suffix `l_id`, length
36, serialization `0x158f8632`. In the helper, the key is formatted as decimal at
`0x1506fa67`; the value passes through `0x1632ff6d → 0x177da508 → 0x17e6b340`
and becomes a **string** JSON variant, not an integer. A parallel route
**`/messages-log/private-channels/get`** exists in the strings next to the
guild variant.

The response is deserialized inside the endpoint: `0x158f8948` (empty-body branch) →
`0x165faefe` (`0x158f89c1`, reads the body at `[rdi+0x38]`/`[rdi+0x40]`, parses
via `0x17db5120`, walks via `0x17e28c90` with jump table `0x67e27e4`) →
map closure `0x1595bf60` (`0x158f8a2a`) → `0x14f378f0`/`0x14f37a00` →
`0x15034540`. The caller is `0x15871420` (`ops/background/sync.rs:227`,
call at `0x15871644`). **[fact]** The likely response shape is a map keyed by
channel ID with message arrays **[inference]**; exact field names and the
element type are **[unresolved]** (the deserializer is generic serde machinery,
the element is not pinned to the general Message model). The success code,
defaults, limits and endpoint availability have not been recovered.

### #14: direct association of the serializer with message ack

In one branch of async function `0x1658757e` (`client.rs:3238`/`routes/read_states.rs`),
`0x165875c0 → [0x18c07210] → 0x165a2529` builds the body in `rbx+0x58`.
The path at `0x165876e2` comes from format `0x0186c9ae`: `/channels/`, `/messages/`,
`/ack`, arguments from `rbx+0x48`/`rbx+0x50`. The same body is stored at
`0x1658773f`, passed in r8 at `0x165877a1`, together with method POST (discriminant
2, initialization at `0x165877b6–0x165877ce`) to constructor `0x165fcf8d`
at `0x16587823`. This proves **POST /channels/{c}/messages/{m}/ack**.

Serializer `0x165a2529` creates only:

- `token` always: key `0x01b78e6f`, 5 bytes, load `0x165a254b`; chain
  `0x1622838f` produces null for sentinel -1, otherwise a JSON string;
- `last_viewed` optionally: `0x05d464fa`, 11 bytes, key `0x165a25e6`,
  predicate byte body+0 != 0, JSON integer from qword body+8;
- `flags` optionally: `0x01ab5cf2`, 5 bytes, key `0x165a2635`,
  predicate byte body+0x10 != 0, JSON integer from qword body+0x18.

`manual`/`mention_count` are not written on this successful path. Units of
`last_viewed`, flags bit values, constraints and the response remain sourced from
**D:A**, rather than resulting from these instructions. Server-side token optionality
also does not follow from the Phoenix serializer, which always writes it.

**A second ack route** `0x1658713c` (`read_states.rs:110`) sends a different body:
`{manual: true, mention_count: int}`; key `manual` `0x1c44cde`
(6 bytes, value `0x8000000000000001` = serde true, `0x165871d3–0x165871fd`),
key `mention_count` `0x5d8a9ab` (13 bytes, value from `[rbx+0x328]`,
`0x16587224`), POST via transport `0x165fb968` (`0x1658738d`). The path is the same
`/channels/{}/messages/{}/ack` (`0x186c9ae`). **[fact]**

The response is parsed via the chain `0x1661a389 → 0x1633241a → 0x1631e6ec →
0x16514822 → 0x17e750b0` (branch of `0x1658757e`, `0x1658793b`). A `{token}`
response field is **not byte-proven** (the `token` key `0x1b78e6f` has many
xrefs, but none is unambiguously tied to this parser); the units of
`last_viewed` (snowflake vs timestamp vs day counter) are **not established**,
the fill site of `[r14+8]` was not traced.

### REST API prefix: /api/v9 (TODO #16)

Production constructor `0x16d98c87` selects the origin by index sil through
length table `0x01b506c0` and rel32 relative to `0x066e7368`:

| Index | rel32 slot | Origin ELF / length | Embedded base |
|---|---|---|---|
| 0 | `0x066e7368` | `0x043c8cbc` / 19 | `https://discord.com/api/v9` |
| 1 | `0x066e736c` | `0x049df0f8` / 23 | `https://ptb.discord.com/api/v9` |
| 2 | `0x066e7370` | `0x049df0de` / 26 | `https://canary.discord.com/api/v9` |

Instructions `0x16d98cc1–0x16d98ce0` format the selected origin with template
`0x0183fdb8`, exact bytes `c0 07 2f 61 70 69 2f 76 39 00`: argument,
seven-byte literal `/api/v9`, end. Decoding of the compact format
was verified at `0x17f0e060`; the result is stored in field +0x18
(`0x16d98da0–0x16d98dae`). Staging constructor `0x16d99839` independently
copies `https://staging.discord.co/api/v9` from `0x066e6d18`, length 33,
at `0x16d99858–0x16d99867`.

Selector `0x16d934cb` calls production through `[0x18bb5c30] → 0x16d98c87`
at `0x16d936c7`/`0x16d936e2`, staging through `[0x18c10258] → 0x16d99839`
at `0x16d93a5b`. There is handling of `LIBDISCORD_API_BASE` and a gate for developer env
knobs; override availability is unproven. This is the embedded configuration version,
not an observation of the actual URL; the complete field chain to the transport request,
localhost and override branches have not been recovered.

### Multipart for a user-account (TODO #15, direct sending refuted statically)

**[fact] The strings `payload_json` (`0x66285de`) and `files[` (`0x18c7eb0`,
`0x5d5eefc`) each have exactly one association, and both belong to
`routes/feedback_reports.rs` (function `0x16570617`, path `/feedback-reports`,
form `payload_json` + `files[` + `logs[`): this is the feedback-report multipart
upload, not message sending.** No `/channels/{c}/messages` route references
`payload_json`/`files[`. The message-attachment path in Phoenix is cloud upload:
POST /channels/{c}/attachments → slots {id, upload_url, upload_filename} →
storage PUT (module `cloud_upload`, function `0xd805ec1`, calls from
`ops/media.rs` `0xcb50e44`) → message creation with id/upload_filename.
**[inference]** Direct multipart message sending by a user account is not
statically supported; the only multipart form found is feedback reports.
Server-side availability of such a contract for a user account is
**not established; a live test with a real account is required**. Phoenix and
authenticated API requests were not run in this investigation.

## REST: search, attachments and thread starter, 2026-12-13 (TODO #8–10)

Follow-up Capstone and ELF relocation analysis bypassed the Ghidra overlapping
instructions error for all five original functions. Addresses below are ELF vaddr; for
Ghidra, add `0x100000`. **B** describes client behavior, not server
requirements. The complete contracts #8–10 remain partially open.

### #8: GET search and separate POST tabs

Wrappers `0x1655c49d` (search.rs:40) and `0x1655c864` (:123) use
`0x1655bc9e`, which calls transport `0x165fb968` at `0x1655c068`.
Constructor `0x16622c07` (search-query/query.rs:222) selects:

| Selector | Method and path B | Association |
|---|---|---|
| 0 | `GET /guilds/{g}/messages/search` | Format `0x018ea35e`, query-builder `0x16622ca6` |
| 1 | `GET /channels/{c}/messages/search` | Format `0x018063c2`, query-builder `0x16622c68` |
| Remaining branch | `POST /users/@me/messages/search/tabs` | Path `0x0662ca1b`, load `0x16622cef`; POST at `0x16622eb3` |

Both GETs call `0x16621f1b`; the following are established on the successful path up to `0x166227d9`:

| Query keys B | Form and condition | ELF instructions |
|---|---|---|
| `content` | Nonempty string after helper `0x0ac5de15` | Check `0x16621f68–0x16621f70`, key `0x16621f82` |
| `author_id`, `mentions`, `replied_to_user_id`, `mentions_role_id`, `channel_id` | Repeated decimal IDs, empty lists omitted | Keys `0x16621fe0`, `0x16622031`, `0x1662207d`, `0x166220bd`, `0x166221cb`; ID-helper `0x16624585` |
| `has`, `author_type`, `link_hostname`, `attachment_extension`, `attachment_filename` | Repeated string filters | `0x1662231a`, `0x1662233d`, `0x16622360`, `0x16622383`, `0x166223a6` |
| `pinned` | Repeated bool from a list | Key `0x16622479`, loop `0x16622489–0x166224d8` |
| `mention_everyone` | Optional bool, sentinel 2 omitted | `0x166224e5`, key `0x166224fa` |
| `min_id`, `max_id` | Optional IDs, decimal strings | Checks `0x16622538`/`0x16622591`, keys `0x16622553`/`0x166225ad` |
| `include_nsfw` | Optional bool, sentinel 2 omitted | `0x166225f1`, key `0x16622606` |
| `sort_by`, `sort_order` | Pairs `timestamp/desc`, `timestamp/asc`, `relevance/desc` | Tables `0x186d5c48`/`0x186d5c60`, keys `0x1662267c`/`0x166226c5` |
| `offset` | Always, unsigned clamp to an upper bound of **9975** | `0x16622703–0x16622710`, key `0x16622724` |
| `attempts` | If builder argument edx != 0, decimal number | `0x1662275d–0x166227a7`, string `0x01901d10`, 8 bytes |

The shared builder does not prove that the private-channel endpoint's server accepts
`channel_id`. GET `limit` and `track_exact_total_hits` were not found on this successful path.
Filter ranges, negation, server defaults and arguments of all callers have not
been recovered; additional D:M fields are not claimed as Phoenix serialization.

POST tabs has a full body **[fact]**; constructor `0x16622c07` (query.rs:222)
builds the filters via `0x16620fb2` (query.rs:236) and wraps them:

```text
POST /users/@me/messages/search/tabs
{
  "tabs": { "messages": <filters> },
  "track_exact_total_hits": <bool, always>,
  "include_nsfw"?: <bool, omitted at sentinel 2>,
  "channel_ids"?: [snowflake u64, ...]   // omitted when the list is empty
}
```

Wrapper `0x16621c5e` (query.rs:286) keys: `tabs` (`0x1908670`, 4),
`track_exact_total_hits` (`0x662c9f9`, 22, bool from byte [r15+0x144]),
`include_nsfw` (`0x662ca0f`, 12, byte [r15+0x147]), `channel_ids`
(`0x559e7f8`, 11, qword [r15+0xc0]==0 → omitted; u64 array via
`0x16620a01`). Filters are 16 serializer keys of `0x16620fb2` plus two
scalars from the constructor:

| Filters key | Type | Source |
|---|---|---|
| `sort_by`, `sort_order` | single string | tables `0x186d5c48`/`0x186d5c60`: timestamp/desc, timestamp/asc, relevance/desc |
| `content` | single string, when nonempty | [r12+0x128], helper `0xac5de15` |
| `author_id`, `mentions`, `replied_to_user_id` | ARRAY of snowflakes | serializer `0x17c12e10` |
| `mentions_role_id`, `has`, `author_type`, `link_hostname`, `attachment_extension`, `attachment_filename` | ARRAY of strings | serializer `0x17c12e20` |
| `pinned` | single bool (any of the Vec) | [r15+0xd0/0xd8], omitted when empty |
| `mention_everyone` | single bool, sentinel 2 | byte [r15+0x145] |
| `min_id`, `max_id` | single snowflake string | [r15+0]/[r15+0x10], flags 1 |
| `offset` | int, clamped to 9975 | dword [r14+0x140] |
| `limit` | int **= 25** | constant (byte `0x19`, `0x16622dc4`) |

### Search responses: per-field types (addition of 2026-12-13)

**[fact]** Matcher `0x1661d6ac` + deserializer `0x1661dcc2` (jump table
`0x662c8f8`) define the RawSearchResults fields and their JSON types:
`total_results` int, `messages` array of arrays, `threads`/`members`/`channels`
array, `analytics_id` string?, `doing_deep_historical_index` bool,
`documents_indexed` int?, `cursor` string?. **[fact]** The tabs response has
outer keys `tabs`/`analytics_id`/`doing_deep_historical_index`/
`documents_indexed` (matcher `0x1661d7f0`); the tabs map keys are
**messages/media/pins/links/files** (`0x1661d88a`), and each value is parsed
as a full RawSearchResults (`0x1661f79f → 0x166207bc → 0x1661dcc2`).
**[fact]** HTTP 202 is handled only via the **HTTP header retry-after**
(`0x1655c1df`, string `0x01936d6d`); the snake_case `retry_after`
(`0x65b9a71`) belongs to the generic FormErrors struct, and there is no literal
`code:110000` in the binary, so the 202 JSON fields remain D:M on the wire.

### Search responses: GET and tabs

`0x16622fda` separately checks HTTP **202** at `0x16622fec`, calls
`0x16622a99` at `0x16622ff6`. The shared HTTP-helper extracts **header retry-after**
(`0x1655c1df`, string `0x01936d6d`, calls `0x1655c1e9`/`0x1655c1fb`);
`0x16622a99` converts the floating-point value into a duration. **[fact] JSON
fields `retry_after`/`code:110000` are not parsed on this path** (see above); as
a wire schema they remain D:M.

GET response: `0x16622fda → 0x1661d5d0 → 0x1661d42b → 0x1661d69a →
0x1661dcc2`. Matcher `0x1661d6ac` recognizes **RawSearchResults**:
`total_results`, `messages`, `threads`, `members`, `analytics_id`,
`doing_deep_historical_index`, `documents_indexed`, `cursor`, `channels`.
An absent total_results receives 0; several collections allow
an empty default. Per-field JSON types were recovered above; the requiredness
of individual fields and defaults beyond total_results are not established.

For messages, chain `0x16620867 → 0x1661d946 → 0x1661d078 → 0x1661db60 →
0x1661d98f` requires an outer JSON array; elements through `0x11dcd930 →
0x17cdb2b0 → 0x17c590f0` also require `[` (`0x17c5912e`). **Two array
levels are confirmed**, but the final elements and correspondence to general Message
are unproven; Message/hit fields remain D:M. `0x1661d078` transforms the data,
so the internal model cannot automatically be treated as the wire schema.

Selector 2 (`0x1662301a`) uses a different chain: `0x16622fda →
0x1661d635 → 0x1661d4de → 0x1661d6a0 → 0x1661ee86`.
Matcher `0x16620672 → 0x1661d7f0` recognizes outer `tabs`, `analytics_id`,
`doing_deep_historical_index`, `documents_indexed`; `0x16620717 → 0x1661d88a`
recognizes a tabs map with keys **messages/media/pins/links/files**.
Map parser `0x1661f79f` calls `0x166207bc` for values; each tabs value is a
full RawSearchResults (see above). Handler `0x166237a2` separately
distinguishes 200 (`0x166237b2`) and 202 (`0x166237bc`). A GET response is not necessarily tabs.

### #9: explicit-media and upload slot preparation

`0x165385cd` (attachments.rs:238) is **PATCH /channels/{c}/explicit-media**:
format `0x017faf53`, use `0x16538620`; JSON key **message_ids**
at `0x16538659`, value through `0x163300c1` at `0x16538676`.
PATCH constant `0x01985b78` is passed at `0x16538705` to transport
`0x165fb968` at `0x1653871b`. The message_ids type and response have not been recovered.
This is a separate operation, not cloud-upload slots.

`0x165391a3` (attachments.rs:118) is **POST /channels/{c}/attachments**:
format `0x017a0a71`, use `0x165394cf`; key **files** at
`0x1653951d`, conversion through `0x163300e1 → 0x165180e8` at `0x1653953d`.
**[fact]** The `files` elements are serialized as a generic JSON value
(`0x165180e8 → 0x17c3e840 → 0x17c2ddf0`, a tagged union), not as a typed
descriptor; the string `file_size` does not exist as a JSON key in the binary
(all 13 occurrences are error texts and fields of the rich Attachment model).
Element fields, requiredness, null and the 1–10 limit remain D:U.
POST is confirmed by chain `0x1652fd26`: at `0x1652fd6a–0x1652fd7f`,
the 24-byte method representation is filled with bytes of value 2 and passed to
`0x165fcf8d` at `0x1652fde1`; vtable `0x186c6c18+0x18 → 0x16594791`
clones the method through `0x166163d8` at `0x165947d3` and passes it to transport
at `0x165947f3`. POST=2 and PATCH=8 were verified using the parser above.

Response chain `0x1652fd26 → 0x162f5c11 → 0x16349ccf → 0x1661a52d →
0x16338a35 → 0x1632a650 → 0x1636c7d5 → 0x1649d6eb` leads to parser
**AttachmentUploadSlots**. It requires outer **attachments** (matcher
`0x1637ceeb`, missing-field `0x1649d9bc`, duplicate-field `0x1649d9d4`).
This is a JSON array (`0x1650955e → 0x163b7200 → 0x1639592d`); elements are read by
`0x164e9c1f → 0x1636c7cf → 0x1649cda6`. **[fact]** The element fields are all
JSON strings: `id` (`0x1936806`, Option sentinel -2), `upload_url`
(`0x6623142`, sentinel -1), `upload_filename` (`0x19b5d0a`, sentinel -1); the
field names are proven in the missing-field branches `0x1649d4cb/0x1649d4b5/0x1649d4c0`.
The wrapper `{attachments:[{id, upload_url, upload_filename}]}` is closed by B.

Storage PUT is reachable: the `cloud_upload` module (`0xd805ec1`, 4227 bytes;
calls from `ops/media.rs` `0xcb50e44`), the PUT method is recognized by the parser,
and `upload_url`/`upload_filename` from the slot are threaded onward
(`0x164c8b43` etc.). **[inference]** The standard sequence is: POST
attachments → PUT of raw bytes to `upload_url` → create the message with
{id, filename, uploaded_filename}. The exact PUT request construction
(method + upload_url + raw body) inside `0xd805ec1` was **not** reduced to a
single instruction sequence [unresolved]. Multipart and server codes are not
analyzed here.

### #10: endpoints.rs:536: thread starter through the message list

`0x151e1320` is a helper for finding a thread starter message, not a separate endpoint.
At `0x151e1410`, it calls `0x15190dc0` (client.rs:3266), which uses
format **/channels/{}/messages** (`0x018a8eda`, use `0x15190fe5`)
and passes the request through `0x150d1900` at `0x151910d5`. The shared list-builder
contains query limit/before/after/around (`0x15190e6e`, `0x15190f99`,
`0x15190f1b`, `0x15190f5a`). **[fact] Selector 3 = `around`**: jump table
`0x5d7d21c` is decoded: idx0→limit (`0x15190e9d`), idx1→before
(`0x15190f79`, key `0x192eb57`), idx2→after (`0x15190efb`, key `0x192eb5d`),
idx3→around (`0x15190f3a`, key `0x192eb62`, 6 bytes); the original call has
selector 3 at `0x151e135e`, ID from `[rbx+0x18]` at `0x151e135a`.
The query of this call is **GET /channels/{c}/messages?limit=1&around={m}**
(limit=1 is **[inference]**: `mov word [rbx+0x3d8],0x100` at `0x151e1379`
yields byte 1; other list-builder callers may pass a different value).

**[fact]** The result is a Vec of messages (stride `0x2b0`, `0x151e1846`); each
ID is compared with the target at +0x1e8 (`0x151e18c2`); the found message is
copied and passed to `0x1554b9c0` (`ops/threads.rs:434`, tail call
`0x151e1af1`). The string **thread starter parent** is loaded at `0x151e1793`
from `0x05d93cba`: it is a tracing label, not a wire field. **[inference]** The
helper returns the thread's starter message (a thread's ID equals its starter
message ID). Error branches and the missing-record case have not been recovered.
**Item #10 is closed.**
