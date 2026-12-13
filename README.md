English | [Русский](README.ru.md)

# discord_core

A Rust library without a UI for user accounts: Discord models, HTTP API
v10, Gateway v9/ETF with optional zstd-stream, a guild/channel/DM/thread cache, and event subscriptions.

Workspace: `dc-types`, `dc-http`, `dc-gateway`, `dc-core`.

## CI and website

[![CI](https://github.com/loki5512344ss/discord_core/actions/workflows/ci.yml/badge.svg)](https://github.com/loki5512344ss/discord_core/actions/workflows/ci.yml)

The [website and wiki](https://loki5512344ss.github.io/discord_core/) are published
through GitHub Actions from `site/`, including the Russian version in `site/ru/`.
The Pages workflow publishes `site/` as the website root on pushes to `main`.

## Documentation

See the [documentation index](docs/README.md), [English notes](docs/en/),
and [Russian notes](docs/ru/).

## License

[MIT](LICENSE).

## TUI example

Run: `cargo run --offline -p dc-core --example tui`. A terminal of at least
30×8 characters is required. Set `DISCORD_TOKEN` in your shell environment before
starting; the example does not use arguments or token files, or log the token value.
If the variable is missing or empty, the program exits before connecting
or switching terminal mode. Running with a token connects to Discord;
the automated checks below use only synthetic data and loopback.

The left pane lists known text channels/threads grouped by guild name,
and DMs; the right pane shows history and live messages, attachment links, and reactions;
the bottom pane contains input, action mode, and status. The list uses a partial READY cache:
the example does not automatically fetch every channel/thread missing from core.

| Key | Action |
|---|---|
| Tab / Shift-Tab | Switch focus: channels, messages, input |
| ↑ / ↓ on the left, Enter | Select a channel, load the latest 50 messages |
| ↑ / ↓ on the right, Home / End | Select a message, jump to the first/last |
| PageUp / PageDown on the right | Move 10 messages backward/forward; PageUp also loads 50 earlier messages |
| Ctrl-↑ / Ctrl-↓ on the right | Scroll the selected message's lines if it is taller than the pane |
| r on the right | Reply to the selection without mentioning the author |
| e on the right | Edit your message; its text is placed in the input |
| d on the right | Delete your message, confirm with Enter; Esc cancels |
| + on the right | Enter a Unicode reaction or `name:id`, confirm with Enter |
| a on the right | Explicitly mark read through the latest loaded message |
| i on the right | Focus the input |
| Enter in the input | Send text / confirm an action |
| Backspace / Esc | Delete the last Unicode character / cancel the mode and clear the input |
| Ctrl-C | Exit, restore the terminal, and cancel network tasks |

While composing a normal message/reply/edit, typing is sent at most once
every five seconds; incoming TYPING_START events are shown for eight seconds. Input is limited
to 2000 Unicode characters, and editing in the example happens at the end of the line. Until sending
finishes, input and active channel changes are blocked; message browsing
remains available. An error preserves the input and shows a generic message without
the server body. Retrying POST after an ambiguous network error can create
a duplicate: check live messages before retrying.

The model holds up to 1000 messages for the active channel only; selecting a channel
reloads its history. The journal of partial updates, deletions, and pending
reactions is also limited to 1000 entries; expired typing entries are removed. To access history
beyond this window, reload it; this is an example, not a message archive.
After a new READY, responses from the old generation are discarded, and requests
from the old queue that have not started are skipped. A request already sent to
the server cannot be reliably cancelled.

Logic, the HTTP adapter, and rendering are separated in `crates/core/examples/tui/`.
HTTP runs sequentially through a bounded queue in a Tokio LocalSet
(some existing HTTP futures are not Send), independently of input and Gateway.
A Gateway gap/disconnection is treated as an error and requires a restart; the example
does not automatically log in again. Voice, video, file uploads, and DM creation
are outside this example. Notes for future voice support are in
the [voice transport research](docs/en/protocol/voice.md).

`cargo test --offline` includes TUI tests because the example has `test = true`;
run them separately with `cargo test --offline -p dc-core --example tui`. Model tests,
mock-core, HTTP loopback, and the ratatui TestBackend snapshot need no token or terminal.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Example: `cargo run -p dc-core --example cli`. The token is passed only through
`DISCORD_TOKEN`, never through arguments or files. The Authorization header value
is used as supplied: without a prefix for a user token.
The example prints guilds; optional arguments `<channel_id> <content>`
send a message and wait for its MESSAGE_CREATE.

Local environments can use `Client::with_base_url`,
`Gateway::connect_with_url`, and `DiscordCore::login_with_urls`. The HTTP base URL
contains the full API prefix. Gateway adds `v=9&encoding=etf` by default.

## Gateway version and encoding

`GatewayConfig::default()` selects `GatewayVersion::V9`, `Encoding::Etf`,
and `Compression::None`. `Gateway::connect` / `connect_with_url` and
`DiscordCore::login` / `login_with_urls` use these settings. ETF is sent
in binary WebSocket messages; JSON remains an explicit fallback setting,
sent in text messages. There is no automatic encoding switch.

```rust,no_run
use dc_gateway::{Encoding, Gateway, GatewayConfig, GatewayVersion, Token};

# async fn example(token: Token) -> Result<(), dc_gateway::GatewayError> {
let config = GatewayConfig {
    version: GatewayVersion::V10, // V9 is the default; V10 is for comparison/debugging
    encoding: Encoding::Json,    // Etf is the default
    ..Default::default()
};
let gateway = Gateway::connect_with_config(token, config).await?;
// For a local server: Gateway::connect_with_url_and_config(token, url, config).
# drop(gateway);
# Ok(())
# }
```

## Client identity

Every HTTP request sends `X-Super-Properties`: the JSON of the `SuperProperties`
structure encoded with standard Base64. Gateway IDENTIFY sends the same properties in
`d.properties` as an ETF map. Field order follows the native Linux client's structure,
established by reverse engineering Phoenix. Confirmed constants: `browser =
"Discord Client"`, `design_id = 4`, and the constructor fallback literals
`runtime_environment = "native"`, `display_server = "unknown"`,
`window_manager = "unknown,unknown"`. The OS is fixed to `linux`; the kernel version
comes from `/proc/sys/kernel/osrelease` (fallback: `uname -r`), architecture from Rust,
locale from `LC_ALL`/`LANG`, normalized to BCP 47 (`ru_RU.UTF-8` → `ru-RU`),
distribution from `PRETTY_NAME` or `ID` in `/etc/os-release`, and display server from
`WAYLAND_DISPLAY`/`DISPLAY`. The window manager
(`XDG_CURRENT_DESKTOP,GDMSESSION`) and distribution sources follow the Electron client:
the exact way Phoenix determines them has not been traced through reverse engineering.
Unknown optional values are omitted. The HTTP `User-Agent` matches
`browser_user_agent` inside `X-Super-Properties`. The launch id UUID and signature are created
on the first `ClientIdentity::default()` and shared across the process; a heartbeat session id
is created for each new Gateway IDENTIFY.

Version and build numbers can be set through `GatewayConfig.identity` of type
`ClientIdentity`; a separate HTTP client can use `Client::with_identity`.
`DiscordCore::login*` passes one identity to both; when using
`dc-http` and `dc-gateway` separately, pass the same instance, otherwise HTTP and IDENTIFY
will report different versions/build numbers.
By default, the version comes from the `dc-types` package version, the build number is `0`,
and the release channel is `stable`. This version and build numbers are not guaranteed to match
the current Discord client: values change with releases and have no permanently
correct universal value. `browser_user_agent` has the format
`Mozilla/5.0 (X11; Linux {arch}) AppleWebKit/537.36 (KHTML, like Gecko) discord/{client_version} Chrome/{CHROME_VERSION} Electron/{ELECTRON_VERSION} Safari/537.36`.
Chromium version `152.0.7977.169` and Electron version `44.12.0` are constants in
`super_properties.rs`: these values were confirmed by byte analysis of the studied
Phoenix binary. They become outdated over time and must be updated manually using the User-Agent
of the actual Discord Desktop client, available in DevTools. `browser_version` and the
`discord/...` segment use `ClientIdentity.client_version` (the library version by default).

### Default HTTP headers

Every REST request (including multipart and retries after 429) sends `Authorization`,
`User-Agent`, `X-Super-Properties`, `Accept-Language`, `Sec-Fetch-Dest`,
`Sec-Fetch-Mode`, `Sec-Fetch-Site`, `X-Installation-ID`, and `X-Discord-Timezone`.
`Authorization` contains the token supplied by the application without changes.
`Content-Type` is added according to the body type: JSON or multipart; it is not a header on every GET.

**Confirmed by byte analysis of the actual client:** the UA format and Chrome/Electron
versions above; the structure and order of `SuperProperties`; the names
`X-Super-Properties`, `Accept-Language`, `Sec-Fetch-Dest/Mode/Site`,
`X-Installation-ID`, `X-Discord-Timezone`; the value `Sec-Fetch-Site: same-origin`.
The presence of header strings in the binary alone does not prove when they are sent
or how their values are calculated.

**Public convention / best-effort, not confirmed for this client:**

- `Sec-Fetch-Dest: empty` and `Sec-Fetch-Mode: cors` follow the Chromium XHR/fetch convention for REST.
- `Accept-Language` is built from `system_locale`: for example,
  `ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7`. Duplicates are removed case-insensitively,
  and the weights of remaining languages decrease sequentially; the fallback is `en-US,en;q=0.9`.
- `X-Installation-ID` is a separate random UUID v4 shared by HTTP clients in one
  process through `OnceLock`. It is currently **per-process**, is not saved to disk,
  and changes between runs; it is not a fully persistent installation ID.
- `X-Discord-Timezone` is determined when the HTTP client is created: the IANA name from `TZ`
  (including a `:` prefix or a zoneinfo path), then from the `/etc/localtime` symlink,
  otherwise `UTC`. The name's form is validated without checking the IANA database;
  arbitrary POSIX TZ rules are not interpreted.

Sending these exact headers on every REST request is the library's chosen policy;
it has been tested locally without capturing real Phoenix traffic.

The optional `dc_http::fetch_remote_client_info().await` utility fetches the public
`https://discord.com/app` page without authorization and returns `build_number`,
plus `version_hash` and `release_channel` when available. The build number can be passed in
`ClientIdentity { client_build_number: info.build_number, ..Default::default() }`
before configuring HTTP/Gateway clients. This is best-effort: if the site is unavailable or
changes its HTML format, the function returns `HttpError` without affecting the rest of the library.
The call is outside the required `login`/`start` path.

The facade exports the same types: `DiscordCore::login_with_config(token, config)`
and `DiscordCore::login_with_urls_and_config(token, http_base, gateway_url, config)`.
Choosing Gateway v9/v10 does not change the HTTP API version. Settings persist across reconnect
and RESUME, including `resume_gateway_url` from READY. Original URL query parameters
are replaced with the selected protocol parameters; without compression, `compress` is absent.

`Compression::ZstdStream` adds `compress=zstd-stream` to the URL and enables
a persistent `zstd::stream::raw::Decoder` for the entire WebSocket connection.
Binary messages are fed as arbitrary chunks of one continuous stream:
a WebSocket message boundary need not coincide with a zstd frame or ETF term boundary.
Decompressed bytes are buffered: complete ETF documents are processed in order,
and an incomplete tail waits for more bytes. JSON uses equivalent streaming parsing.
On every reconnect (including RESUME), the decoder, buffer, and document queue
of the previous socket are reset. Outgoing IDENTIFY/RESUME remain uncompressed
in the selected encoding. Compression is still disabled by default; enable it by setting
`compression: Compression::ZstdStream` in `GatewayConfig`.
If decoding the zstd stream fails, Gateway reconnects once with
`compress=zlib-stream` and a new persistent decoder. Explicit
`Compression::ZlibStream` mode is also available; it uses a continuous zlib stream per
connection. New Gateway sessions still select zstd only when explicitly configured.

The ETF codec implements a JSON-compatible subset: UTF-8 strings and keys as
`BINARY_EXT`, bool/null as atoms `true`/`false`/`nil`, arrays as `LIST_EXT`
(`NIL_EXT` when empty), objects as `MAP_EXT`, integers, and `NEW_FLOAT_EXT`.
It also decodes Latin-1 `ATOM_EXT`, UTF-8 atoms, `STRING_EXT` as
a byte array, and both tuple types as arrays. Re-encoding these
values selects the canonical representation: arrays use LIST/NIL, strings use BINARY;
the original tuple/atom/STRING tag is not preserved. Exact i64/u64 values also use
`SMALL_BIG_EXT`/`LARGE_BIG_EXT` (values wider than 64 bits are rejected).
The codec limits nesting and rejects invalid lengths, UTF-8, non-string
or duplicate map keys, improper lists, unknown tags, and trailing bytes.
ETF compression `COMPRESSED_TERM` is also unsupported.

IDENTIFY includes top-level `capabilities` and `presence` in `d`. The configuration fields
`GatewayConfig.capabilities` and `GatewayConfig.presence` are configurable; by default,
capabilities are `16381`, and presence is `online`, `since: 0`, empty `activities`,
and `afk: false`. These are best-effort values from public documentation and the
Gateway ecosystem; capabilities and presence have not been confirmed by reverse engineering
this particular client, and the capabilities value may become outdated. `presence: None` serializes to
`null`. These are not bot intents.

The v9/ETF/zstd-stream URL was observed in the official client, but this core's
operation against the actual server has not been tested. Exact IDENTIFY/RESUME fields in ETF
are not confirmed by traffic: existing authentication fields are preserved, and only
their encoding changes. The heartbeat interval comes from HELLO and is not hardcoded.

Fixtures are entirely synthetic. Checks use loopback servers only;
live compatibility with real Discord and Phoenix is unconfirmed.
Protocol sources: [official Gateway](https://docs.discord.com/developers/events/gateway),
[rate limits](https://docs.discord.com/developers/topics/rate-limits),
[user Gateway](https://docs.discord.food/topics/gateway),
[messages](https://docs.discord.food/resources/message).

HTTP supports `create_dm`, `list_dms`, `create_thread` (with `Some(message_id)`
or `None`), `join_thread`, `leave_thread`, `add_reaction`, `remove_reaction`,
`list_reactors`, `edit_message`, `delete_message`, `upload_attachment`,
`search_messages`, `ack_message`, and `trigger_typing`. Parameters are exported
from `dc-http` and `dc-core`. HTTP reactions are currently normal (type=0); emoji is passed
as a Unicode string or `name:id`, and the library encodes the segment.
`edit_message` changes only the text and preserves attachments.

The third stage adds 23 operations (two existing routes are extended):

- `message_history(channel, &MessageHistory)` supports limit 1–100 and at most one of
  `before`/`after`/`around`; `messages(channel, limit)` is preserved.
- `reply_message(channel, message, content, mention_author)` uses message_reference
  and explicit allowed_mentions.replied_user; simple `send_message` is preserved.
- `list_pins(channel, before, limit)`, `pin_message`, and `unpin_message` use
  the modern `/channels/{id}/messages/pins`. The `PinnedMessages` response contains
  `items: [{pinned_at, message}], has_more`; limit is 1–50, and before is an ISO8601 string.
- `channel`, `create_guild_channel`, `edit_channel`, `delete_channel`.
  Creation is limited to text/announcement/category (0/5/4), and editing to the name,
  topic, parent, and slowmode. For `EditChannel.topic` and `parent_id`, `None` omits the field,
  and `Some(None)` resets it to null. Deleting/closing returns `Channel`.
- `leave_guild`, `invite`, `accept_invite` provide normal leaving and minimal
  invite acceptance without additional contexts.
- `user`, `user_profile(user, guild_id)`, `guild_member`, `guild_members`.
  The member list supports limit 1–1000 and after; REST list availability for a user
  account is untested. The profile is a partial functional model.
- `relationships`, `request_friend(username, discriminator)`, `accept_friend`,
  `remove_relationship`. Modern usernames use discriminator=None; acceptance
  sends `{}`, and removal also allows declining a request/unblocking.
- `update_guild_settings(guild_id, &GuildSettingsPatch)` handles mute/notifications
  and channel_overrides; guild_id=None means @me (private channels). In requests,
  overrides is a map by ID; in responses it is an array. `mute_config: Some(None)` resets
  the configuration, while `None` omits the field.
- `guild_emojis` and `bulk_ack(&[BulkAck])` provide guild emoji and bulk read acknowledgements.

Source comparison and contracts are described in the
[REST coverage notes](docs/en/compare/rest-coverage.md).
Most new operations are absent from the permitted sample of 348 web calls;
their schemas rely on docs.discord.food from memory, without network access. Phoenix strings
and its map do not prove methods/bodies. Modern pins, invite acceptance, REST member lists,
and friend requests have only been tested locally; availability to a real account is unknown.

`CreateThread` supports normal public/private threads; creation without
a message requires `kind: Some(11)` or `Some(12)`. Creating forum/media posts
with an initial message is outside this method. `SearchScope::Channel` applies
to a private channel; for a guild channel, use `SearchScope::Guild` and
`SearchQuery.channel_ids`. Search responses preserve `Message[][]` groups.
During indexing, `HttpError::SearchPending` is returned with a delay and the number of
indexed documents; there is no automatic retry for 202.
`AckMessage.token` is the ack token from the previous response; the default sends null;
`last_viewed` is measured in days since 2015-01-01. `trigger_typing` returns
`TypingResponse`: an empty default for 204, cooldown fields for 200.

`upload_attachment` sends a message with one file through multipart
(`payload_json` and `files[0]`) and returns `Message`. Bytes are held in memory,
and the form is rebuilt on 429. Direct multipart is documented in the general reference,
but its availability for user accounts and use by Phoenix are
unconfirmed: docs.discord.food notes require a preliminary cloud upload.
The separate protocol for obtaining a URL/uploading to storage is not implemented here.

## Behavior immediately after READY: why there is no two-phase REST or jitter here

Web client research (the [startup sequence notes](docs/en/protocol/startup-sequence.md),
static analysis without running the client or capturing network traffic) found that the real client
structurally splits connection handling into `CONNECTION_OPEN` (likely the server's
`READY`; this correspondence is not confirmed by literal code, only by the data shape) and
deferred `POST_CONNECTION_OPEN`: the first step synchronously reconciles local
state from the payload without network activity; the second makes several REST requests, all **conditional**
(subscriptions/entitlements only for premium-eligible accounts, `/guild-affinities`
throttled to once every 24 hours), executed sequentially rather than as one parallel burst.
The only artificial jitter literally found in code is a random delay
of 1–31 seconds before an RTC-latency test; this is the specific timing of a specific feature,
not a general principle.

`DiscordCore::start()` (`crates/core/src/lib.rs`) already matches the first step:
the loop waiting for `READY` only applies the payload to the local `State` (`State::apply`,
`crates/core/src/state.rs`) and makes no network requests. However, the second step,
REST requests initiated by the core itself after `READY`, simply does not exist in
`discord_core`: neither `crates/core`, `crates/http`, nor `crates/gateway` contains code
that automatically calls multiple HTTP methods in a row after going online (`http()` is called
only explicitly, at the consuming application's discretion; see `examples/cli.rs`, `examples/tui.rs`).
Therefore, neither artificial phase separation nor jitter has been added to the library:
neither research pattern has an actual REST burst to which it could be applied
without inventing nonexistent behavior. If `discord_core` eventually gains code
that independently sends several REST requests immediately after `READY`,
this README section and the research above are the starting point for splitting it into phases
and adding jitter (on the order of hundreds of milliseconds to a couple of seconds,
as a reasonable approximation rather than a byte-confirmed value).

Presence signals from the same research (`USER_MEANINGFULLY_ONLINE`,
`ACTIVITY_TRACE_GRANT`) are deliberately unimplemented: they are user activity telemetry,
not a normal visible operation.

Gateway publishes typed CHANNEL_CREATE/UPDATE/DELETE,
THREAD_CREATE/UPDATE/DELETE, and MESSAGE_REACTION_ADD/REMOVE. `State.channels`
contains all known channels; `private_channels` and `threads` are their indexes.
`State.messages` holds up to 1024 latest Gateway messages by ID, updates
reactions on known messages, and is cleared on a new READY. History loaded over
HTTP is not automatically added to this cache. Partial channel changes
preserve missing fields, including nested thread_metadata.

RELATIONSHIP_ADD/UPDATE/REMOVE, GUILD_MEMBER_ADD/UPDATE/REMOVE,
GUILD_EMOJIS_UPDATE, CHANNEL_PINS_UPDATE, MESSAGE_ACK, and USER_GUILD_SETTINGS_UPDATE are also typed.
`State.relationships`, `members` (guild/user key), `emojis`, `guild_settings`
(None for private channels), and `read_states` are updated before the event is published.
The cache is partial: updates to unknown members/relationships without an initial entry
do not create a fictitious full object; HTTP responses are not automatically imported.
READY supports relationships and both read_state/user_guild_settings forms:
arrays and versioned objects with `entries`; a new READY resets the indexes.
`read_states` stores only CHANNEL (`read_state_type=0`, also when the field is
absent); other types are preserved in events and do not change channel read state.
Nullable `joined_at` in member updates distinguishes absence from explicit null.
Deleting channels/guilds clears related indexes. CHANNEL_PINS_UPDATE changes the
channel timestamp; this does not reveal the pinned message's ID. MESSAGE_UPDATE handles the pinned field.

In the first stage, HTTP uses a shared sequential gate for clones of one
client: 429 and bucket exhaustion delay all its routes. Retries are bounded;
POST is not retried on transport errors. The guild list is limited to 200
entries (user scenario); pagination for large bot accounts is unimplemented.
Gateway has a bounded event buffer; a lagging consumer receives an error.
Bot intents are not configurable yet; the user capabilities mask is set
through `GatewayConfig.capabilities`.

Diagnostic log protection: `dc-gateway` enables the `max_level_info` compile-time
feature for `log`. This disables DEBUG/TRACE **throughout the application's dependency graph**,
including tungstenite payload logs that would otherwise expose the token. INFO/WARN/ERROR
remain available. This tradeoff was chosen for the first stage instead of vendoring the transport;
applications that need DEBUG/TRACE will require a transport with payload redaction.
Gateway lag inside core is terminal: after missed events, the cache
cannot be considered complete. The pump publishes an error and closes the stream, after which
the application can perform a new login. Lag in an individual core subscriber
is returned as a normal `broadcast::RecvError::Lagged`.
