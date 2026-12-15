# TODO: Phoenix questions (updated 2026-12-13)

The original numbers are retained: below are closed questions and remaining open issues from the repeat
static investigation and signed-out capture. Each item states the result and its limits.
If there is no evidence, explicitly record “not established” instead of guessing.
Closed items are retained; a partial result does not close the entire
network contract. Evidence dates and addresses are in the relevant sections.

## Gateway

1. **IDENTIFY/RESUME fields in ETF have not been confirmed line by line.**
   The previous note about `capabilities`/`presence` in discord_core refers to a
   public convention, NOT confirmed from bytes in this binary
   (see `protocol/gateway.md:164`; RE was already attempted and did not yield
   an inexpensive lead, as there is no unique anchor string such as `"Discord Client"`).
   The fastest way to resolve this is to stop rebuilding the Ghidra trace of the
   serializer from scratch and capture a live ETF payload (SSLKEYLOGFILE + analysis of
   a TLS dump from the real Phoenix client), then read the fields directly. An Electron payload
   describes Electron and does not automatically resolve the Phoenix schema.
    Further static leads on 2026-12-13 did not yield the full schema.
    The signed-out capture does not test this schema: **sign-in required; the user captures it themselves**;
    see [live capture](protocol/live-capture.md), section 6.
2. **1–3 control bytes before the first zstd frame** (`bVar19`/`uVar13` in
   function `0x162853e0`, `protocol/gateway.md`, “Still unresolved” section).
   The earlier dictionary ID/skippable marker hypothesis was disproved: a standard
   three-byte zstd Block_Header. Closed; see protocol/gateway.md:71.
3. **Gateway close codes** were partially closed on 2026-12-13:
   numeric branches, 4004 (a conditional stop, not an unconditional one) and
   fallback 1007 are proven. Additionally closed: the reason enum to formatter
   mapping (byte N == name N; the 4006-4009 values match Discord's documented
   meanings, only 4005 and 4010-4014 collapse into generic buckets), the backoff
   formula `clamp(trunc(delay*jitter), min, base)` with jitter in [1.0, 3.0] and
   `retry_at_ms = now + delay`. Still open: the numeric min/base, the producer
   of byte 9 (TlsUnavailable), the retry_at_ms unit and the meaning of fields
   S+0x180/S+0x420; see protocol/gateway.md.
4. **Closed: zstd-stream by default.** `Compression::default()` now selects
   `ZstdStream`, matching the available **Electron** capture (`protocol/gateway.md`).

## HTTP headers

5. **`X-Fingerprint`: partial.** The optional HTTP state reader and
   conditional header addition are established. The signed-out capture on 2026-12-13 confirmed the source:
   the GET /api/v9/experiments?with_guild_experiments=true response, first reused
   by POST /api/v9/science. The source in this scenario is resolved;
   all writer/persistence branches remain open; see [live capture](protocol/live-capture.md), section 5.
6. **`X-Discord-TC`**: the meaning of the abbreviation is not established.
   Another xref approach yielded a partial result: the chain
   experiments/api_request_tc → identity → header is proven. Expansion, purpose and
   actual value remain open; Electron sl-v1 was not carried over to Phoenix.
   The header was absent in two signed-out runs; absence does not resolve
   its sending conditions. See [live capture](protocol/live-capture.md), section 5.
7. **Exact `Sec-Fetch-Mode`/`Sec-Fetch-Dest` values** (`cors`/`empty`)
   were best-effort in the initial analysis.
   The empty/cors/same-origin values are linked to specific entries of a conditional
   group. Closed; see protocol/http.md:163. The capture confirmed this group
   in signed-out REST; unconditional sending is not proven. See [live capture](protocol/live-capture.md), section 3.

## HTTP routes / REST (`protocol/http-routes.md`)

8. **Search schema: recovered.** Capstone bypassed the
   overlapping instructions error in both functions. Two GET paths, the query, a separate
   POST /users/@me/messages/search/tabs with the full body
   `{tabs:{messages:filters}, track_exact_total_hits, include_nsfw?, channel_ids?}`
   (16 filters keys, limit=25, offset up to 9975), per-field response types of
   RawSearchResults and tabs (each tab is a full RawSearchResults),
   HTTP 202 only via the retry-after header (no JSON code:110000 in the binary)
   and two levels of the messages array are proven. Still open: server-side
   restrictions and defaults of required fields; see protocol/http-routes.md.
9. **Attachments (`0x165385cd`, `0x165391a3`): partially recovered.**
   PATCH explicit-media/message_ids and POST attachments with generic-value
   files elements (no `file_size` JSON key). The response is closed:
   `{attachments:[{id: string, upload_url: string, upload_filename: string}]}`.
   Storage PUT is reachable (cloud_upload), but the exact PUT request construction
   was not reduced to instructions; see protocol/http-routes.md.
10. **`endpoints.rs:536`: closed.** The helper obtains the thread starter via
    GET /channels/{c}/messages?limit=1&around={m} (selector 3 = around per
    jump table 0x5d7d21c; limit=1 is [inference]) and ID comparison; the result
    goes to 0x1554b9c0 (ops/threads.rs:434); see protocol/http-routes.md.
11. **JSON fields inside thread creation functions** (`0x165e003b`, `0x165df3e7`)
    are recovered: shared CreateThread, name/auto_archive_duration/type?/location?
    Closed; see protocol/http-routes.md:89. `location` is an optional JSON string
    (omitted at sentinel -1). The location semantics, values and server
    restrictions remain unknown.
12. **`0x165df229` formats the generic `/channels/{}`**: the specific
    operation is established: thread PATCH with 12 conditional ThreadPatch fields.
    Closed; see protocol/http-routes.md:116.
13. **`endpoints.rs:625`: partial.** POST /messages-log/guild-channels/get with two
    body fields is proven, plus the parallel route /messages-log/private-channels/get.
    The response deserialization chain is found (caller 0x15871420, sync.rs:227),
    but field names and the element type are not byte-pinned; see protocol/http-routes.md.
14. **Message ack: partial.** POST /channels/{c}/messages/{m}/ack is proven
    (serializer 0x165a2529: token always, last_viewed?/flags?), plus a second
    ack route 0x1658713c with body {manual: true, mention_count}. The {token}
    response and the last_viewed units are not byte-proven and remain D:A;
    see protocol/http-routes.md.
15. **Direct multipart file sending for a user account is refuted statically:**
    the only multipart use in the binary is feedback-reports
    (payload_json + files[ + logs[); message attachments go through cloud upload.
    Server permission for direct multipart from a user account is not established;
    a live test is needed. **Sign-in required; the user captures it themselves**;
    the signed-out capture did not test this contract.
16. **The Phoenix REST API prefix version is not established** (document header,
    line 3). Built-in production/PTB/Canary/staging constructors yield /api/v9.
     Closed; see protocol/http-routes.md:196. The capture on 2026-12-13 confirmed
     /api/v9 on the wire for signed-out production; runtime override was not tested.
     See [live capture](protocol/live-capture.md), section 2.

## Electron vs Phoenix (`compare/electron-vs-phoenix.md`, “Not done” section)

17. **The full renderer JS in the two checked Electron 1.0.171 ASARs: closed with a
    negative result.** The exhaustive listing (app 9 files/2 JS, core 5 files/3 JS;
    SHA-256 of the archives and all 14 entries pinned) contains no web-app JS; the
    renderer is loaded remotely via loadURL to discord.com/app. "Never existed on disk"
    is a fact only for these two archives. A complete line-by-line comparison with
    Phoenix remains open; see compare/electron-vs-phoenix.md.
18. **Header and client-identifying property comparison: closed for the local ASAR
    surface with a negative result:** all Discord headers and Sec-Fetch-* have zero
    matches across every byte of both archives, User-Agent appears only in Sentry.
    Earlier claims about unique Linux metadata and a local UUID Installation ID were
    corrected. Signed-out Phoenix headers, runtime UA, and JSON properties were
    captured; see [live capture](protocol/live-capture.md), sections 3-4.
    Wire headers and post-sign-in guards remain open:
    **sign-in required; the user captures it themselves**; see compare/electron-vs-phoenix.md.

## Traffic: the fastest way to resolve half the list

19. **Signed-out Phoenix capture completed on 2026-12-13**: mitmproxy, isolated
    Xvfb :97, two successful observations lasting 25/40 seconds without entering data.
    Startup requests, fingerprint, UA/properties, and HTTP/TLS were established;
    see [live capture](protocol/live-capture.md). TC was not observed; the main
    Gateway did not connect. #1 and #15: **sign-in required; the user captures it themselves**.
    The older separate capture concerns Electron; the complete Phoenix contract remains open.
20. **Built-in capture: the env path does not enable it; failure across the entire build
    is not proven.** Requests UI, Record/Record bodies/HAR/JSON and a shared
    operation guard with a staff/developer builds error were found. A working method for
    a regular account is not established by static analysis; live traffic
    and a UI check are needed; see protocol/capture.md:20. The built-in Requests UI was not
    tested in the signed-out capture. For account-based checks, **sign-in required; the user captures it themselves**.
    The item remains open.

## Integration rather than RE: note separately

21. **Closed: explicit `ClientIdentity::with_remote_info(&info)`** applies fetched
    release metadata; no automatic call by design.
