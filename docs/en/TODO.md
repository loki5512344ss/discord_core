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
3. **Gateway close codes** were partially analyzed on 2026-12-13:
   numeric branches, 4004 and fallback 1007 are proven. The complete mapping of the reason enum
   to the formatter and the final retry policy remain open; see protocol/gateway.md.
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

8. **Search query schema: partially recovered.** Capstone bypassed the
   overlapping instructions error in both functions. Two GET paths, most of
   the query, a separate POST tabs, HTTP 202/header retry-after and two levels of
   the messages array are proven. Full POST filters/tabs, final response types,
   defaults/null and server restrictions remain open; see protocol/http-routes.md:236.
9. **Attachments (`0x165385cd`, `0x165391a3`): partially recovered.**
   The tooling obstacle is removed: PATCH explicit-media/message_ids and POST
   attachments/files, the attachments[] response wrapper. Element types, part of
   the response and the subsequent upload sequence remain open; see protocol/http-routes.md:307.
10. **`endpoints.rs:536`: partially recovered.** The tooling obstacle
    is removed; the helper obtains the thread starter through messages-list and ID comparison.
    The exact pagination-query, errors and complete result shape remain open;
    see protocol/http-routes.md:335.
11. **JSON fields inside thread creation functions** (`0x165e003b`, `0x165df3e7`)
    are recovered: shared CreateThread, name/auto_archive_duration/type?/location?
    Closed; see protocol/http-routes.md:89. The location schema, values and
    server restrictions remain unknown.
12. **`0x165df229` formats the generic `/channels/{}`**: the specific
    operation is established: thread PATCH with 12 conditional ThreadPatch fields.
    Closed; see protocol/http-routes.md:116.
13. **`endpoints.rs:625` did not yield a readable target contract**: it was unclear
    which endpoint this was. The helper POST /messages-log/guild-channels/get
    and two body fields are proven. Closed; see protocol/http-routes.md:145. The response is not recovered.
14. **The link between `0x165a2529` and the message-ack endpoint is not proven**:
    only the serialized fields (`token`, `last_viewed`, `flags`) were confirmed,
    not the endpoint itself. The shared serializer/body/path/request branch is now proven.
    Closed; see protocol/http-routes.md:172. The response and field units remain D:A.
15. **Availability of direct multipart file sending for a user account** (not
    a bot) is confirmed by neither documentation nor the binary (line 33); a live
     test or traffic from a real account is needed. **Sign-in required; the user captures it themselves**;
     the signed-out capture did not test this contract.
16. **The Phoenix REST API prefix version is not established** (document header,
    line 3). Built-in production/PTB/Canary/staging constructors yield /api/v9.
     Closed; see protocol/http-routes.md:196. The capture on 2026-12-13 confirmed
     /api/v9 on the wire for signed-out production; runtime override was not tested.
     See [live capture](protocol/live-capture.md), section 2.

## Electron vs Phoenix (`compare/electron-vs-phoenix.md`, “Not done” section)

17. **The full renderer JS was not found in the two checked Electron 1.0.171 ASARs.**
    Remote /app loading is proven by the loadURL call. The public web JS was read;
    desktop properties/header setters chains were compared statically. A complete
    line-by-line REST/Gateway comparison and the exact JS of the local version remain open;
    see compare/electron-vs-phoenix.md. “Never existed on disk” is not proven.
18. **Direct comparison of headers and client-identifying properties** between
    Electron and Phoenix: static comparison is partially complete:
    claims about unique Linux metadata and a local UUID
    Installation ID are corrected. Signed-out Phoenix headers, runtime UA, and JSON properties
    were captured; see [live capture](protocol/live-capture.md), sections 3–4.
    The complete Electron comparison and post-sign-in guards remain open:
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
