# Phoenix: live capture before sign-in

Date: 2026-12-13. Markers: [fact], [inference], [unresolved].

## 1. Scope and reproducibility

[fact] The original Linux Phoenix ELF was run; SHA-256:
`ab5935e07cdff9e493d915af485018e8e1c0ec574a42cc726619ba39a3c28ba6`.
The startup log reported `client_build_number=687742`,
`release_version=0.1.0-dev.20261209223016.g5738c3c`,
`sha=5738c3cb341ccc1627c2b0a4b3d43728f0d813f7`.
This identifies the examined file; it does not claim that the release is current.

[fact] Only a dedicated Xvfb `:97`, a `1280x800x24` screen,
`DISPLAY=:97`, and isolated HOME/XDG directories under
`/tmp/opencode/phoenix-live/` were used. Wayland variables and the user's
session D-Bus address were not inherited. Display `:0` was not used.
Nothing was entered into the application; no sign-in occurred and no QR was scanned.
The log confirmed `first screen (login)` and `fully loaded ... (signed out)`.
A screenshot of an empty root window was not used as proof that the form was displayed.

[fact] Xvfb was obtained using `nix shell nixpkgs#xorg.xorgserver -c Xvfb :97
-screen 0 1280x800x24 -nolisten tcp`. Mitmproxy 12.3.1 ran from an environment
prepared with `uvx --from mitmproxy mitmdump`, listening on `127.0.0.1:8097`.
The client received `HTTPS_PROXY`, `HTTP_PROXY`, and `ALL_PROXY` set to
`http://127.0.0.1:8097`, and `SSL_CERT_FILE` containing public system CAs plus
the temporary mitmproxy CA. The system trust store was not changed.

[fact] The first 2 attempts ended during preparation: initially
`libxkbcommon.so.0`/`libxkbcommon-x11.so.0` were missing, then a suitable Vulkan adapter.
Libraries were supplied from Nix through the process environment; rendering used
Mesa lavapipe through `VK_DRIVER_FILES`, with `LP_NUM_THREADS=2`.
This enabled 2 observations lasting 25 and 40 seconds,
the second with a new profile. The cgroup limit was 6 GiB; observed consumption
remained below 2 GiB. The binary was not patched.

[fact] In the first successful run, the client invoked `xdg-open` itself, spawning
a browser with a temporary profile; its background Mozilla requests were excluded
from the Phoenix analysis. In the second run a local `xdg-open` stub returned without
opening the URL. The table below describes that repeat specifically.
No actions were performed on the user's existing browser.

[inference] The env proxy and temporary CA were sufficient for the observed REST and
remote-auth connections. No certificate pinning obstacle was found for them.
The `--proxy-server` argument, `SSLKEYLOGFILE`, and packet analysis were unnecessary;
this does not test their support. `strace -f -e trace=network` was recorded alongside;
the repeat used `-s 0` to omit string buffer contents.

## 2. Observed request order

[fact] Relative time starts at the first HTTP request seen by
the proxy; this is the proxy's request arrival order, not the client's task
scheduling order. Size is the response `raw_content` length in mitmproxy, excluding
headers and TLS framing; it is not the total connection size.

| No. | Δ, s | Host | Method and path with public query | Response | Body bytes |
|---|---|---|---|---|---|
| 1 | 0.000 | ciscobinary.openh264.org | GET /libopenh264-2.7.0-linux64.8.so.bz2 | 200 | 628667 |
| 2 | 0.030 | status.discord.com | GET /api/v2/scheduled-maintenances/upcoming.json | 200 | 143 |
| 3 | 0.145 | discord.com | GET /api/v9/apex/experiments?surface=2 | 200 | 272 |
| 4 | 0.146 | discord.com | GET /api/v9/auth/location-metadata | 200 | 128 |
| 5 | 11.109 | discord.com | GET /api/v9/experiments?with_guild_experiments=true | 200 | 1656 |
| 6 | 11.383 | discord.com | POST /api/v9/science | 204 | 0 |
| 7 | 11.489 | remote-auth-gateway.discord.gg | GET /?v=2, WebSocket Upgrade | 101 | 0 |

[fact] In the first successful run, `auth/location-metadata` preceded
`apex/experiments`; in the repeat they swapped places. The remaining Phoenix
sequence shown here matched. Responses could also complete in a different
order: apex/location completed before the OpenH264 download.

[inference] These 2 requests start close enough for their observed order
to change; a mandatory sequential dependency between them is not established.
The approximately 11 seconds before experiments do not prove a fixed timer.

## 3. Headers and User-Agent

[fact] For apex/location requests the proxy decoded ordinary headers in
the following order. Names are preserved as received; `UA` is the string below,
and `SP` is the base64 JSON from the next section.

| No. | Name | Value |
|---|---|---|
| 1 | user-agent | UA |
| 2 | x-super-properties | SP |
| 3 | accept-language | en-US,en;q=0.9 |
| 4 | x-discord-locale | en-US |
| 5 | x-discord-timezone | Europe/Warsaw |
| 6 | origin | https://discord.com |
| 7 | referer | https://discord.com/channels/@me |
| 8 | sec-fetch-dest | empty |
| 9 | sec-fetch-mode | cors |
| 10 | sec-fetch-site | same-origin |
| 11 | accept | */* |
| 12 | accept-encoding | zstd,gzip,deflate,br |

```text
Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) discord/0.0.120 Chrome/152.0.7977.169 Electron/44.12.0 Safari/537.36
```

[fact] Experiments adds `cookie` with its value hidden as
`<redacted>` after `sec-fetch-site`, followed by `accept`, `accept-encoding`.
Science uses this order: `x-fingerprint` (`<redacted>`), the group from `user-agent`
through `sec-fetch-site`, then `x-science-test` (`<redacted>`),
`content-type=application/json`, `cookie` (`<redacted>`), `accept`,
`accept-encoding`, `content-length=8244`. The science body is not published.
Its length in the first successful run was 9270.

[fact] OpenH264 sent only `accept=*/*`, `accept-encoding=zstd,gzip,deflate,br`.
Status sent `accept=*/*`, `user-agent=UA`, then the same `accept-encoding`.
Remote-auth used this order: `Host=remote-auth-gateway.discord.gg`,
`Connection=Upgrade`, `Upgrade=websocket`, `Sec-WebSocket-Version=13`,
`Sec-WebSocket-Key` (`<redacted>`), `user-agent=UA`, `Origin=https://discord.com`.

[unresolved] HTTP/2 pseudo-header order and HPACK details were not retained.
The tables describe decoded client headers in mitmproxy, not byte-level
HTTP/2 frames or headers re-sent by the proxy to the server.
The locale/timezone values apply only to this environment.

## 4. Decoded X-Super-Properties

[fact] Base64 was decoded into JSON; 22 fields were observed in the order shown.
The dynamic launch identifier and signature are hidden. This is a run example,
not a template for copying identity.

```json
{
  "os": "Linux",
  "browser": "Discord Client",
  "release_channel": "stable",
  "client_version": "0.0.120",
  "os_version": "7.3.8",
  "os_version_is_release": true,
  "os_arch": "x64",
  "app_arch": "x64",
  "system_locale": "en-US",
  "has_client_mods": false,
  "design_id": 4,
  "client_launch_id": "<redacted>",
  "browser_user_agent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) discord/0.0.120 Chrome/152.0.7977.169 Electron/44.12.0 Safari/537.36",
  "browser_version": "44.12.0",
  "window_manager": "unknown,unknown",
  "distro": "NixOS 27.05 (Axolotl)",
  "runtime_environment": "tarball",
  "display_server": "x11",
  "client_build_number": 687742,
  "client_event_source": null,
  "launch_signature": "<redacted>",
  "client_app_state": "unfocused"
}
```

[fact] The HTTP User-Agent matched `browser_user_agent`. The fields `os_sdk_version`,
`os_build_revision`, `native_build_number`, and `client_heartbeat_session_id`
were absent in this example. This refines the static list
in [HTTP](http.md), without disproving conditional fields on other platforms/modes.

## 5. X-Fingerprint and TC

[fact] The response to `GET /api/v9/experiments?with_guild_experiments=true` contained
the top-level keys `fingerprint`, `assignments`, and `guild_experiments`.
Its request did not yet carry `x-fingerprint`. The response value was compared in memory
against subsequent headers: the first match was `POST /api/v9/science`.
This result repeated in both successful runs. The value itself is hidden.

[fact] The `apex/experiments?surface=2` response contained only the top-level key
`assignments`; another endpoint supplied fingerprint in the observed chain.

[inference] For this signed-out startup, the chain “experiments response →
HTTP state → subsequent science header” is confirmed. It resolves the server
source in this scenario, but does not establish all writer and persistence branches.

[fact] `X-Discord-TC` was absent from all 7 requests in the repeat and the corresponding
requests in the first successful run. A separate `x-science-test` was observed;
there is no basis for equating it with TC.

[unresolved] The expansion of TC, a nonempty value, and its enabling conditions
were not determined. Its absence from this sample does not mean Phoenix
never sends it. The static `api_request_tc` chain remains
documented in [HTTP](http.md).

## 6. HTTP, TLS, and Gateway

[fact] The first 6 requests used HTTP/2, TLS 1.3, and negotiated ALPN `h2`
on both the client and server sides of the proxy. The client offered `h2`, `http/1.1`.
Remote-auth used HTTP/1.1, TLS 1.3, with no offered/negotiated ALPN;
WebSocket status 101 was received for `wss://remote-auth-gateway.discord.gg/?v=2`.
The `encoding` and `compress` query parameters were absent. Remote-auth messages
and QR contents were not analyzed and are not published.

[fact] In the repeat, ClientHello messages for `discord.com` yielded JA3 MD5
`eecc3d60f95b4546f2b2663f9ba19dde` and `37ddd23a3e0b77eb55c16c70eb932b76`.
These were calculated from the client ClientHello: legacy version, cipher suites,
extensions, supported groups, and point formats, excluding GREASE.
The legacy version was 771; cipher suites and groups matched, but extension order differed.

[inference] This sample does not justify assigning one stable JA3 to Phoenix.
Client ClientHello messages were observed before the proxy's TLS termination;
mitmproxy creates the server-side TLS connection, whose profile is not Phoenix's profile.

[fact] No connection to `gateway.discord.gg` was observed during 25 and 40 seconds.
The automatic remote-auth connection on the sign-in screen is a separate service.

[unresolved] The main Phoenix Gateway URL/query, IDENTIFY/RESUME,
compression, and post-sign-in sequence were not tested by this capture.
Sign-in required; the user captures it themselves. This also applies to account
multipart uploads and post-sign-in header comparisons. No signed-in repeats were performed.

## 7. Results and retention limits

[fact] TODO #5, #7, #16, #18, and #19 are refined: fingerprint source, a specific
header group, runtime `/api/v9`, UA/properties, and signed-out startup.
TODO #6 remains open; the overall network contract is not resolved.
Both texts have identical tables, numbers, and structure.

[fact] Only a sanitized report was added to the repository. No raw flow file was
saved: the interceptor persisted only a sanitized request/response summary.
WebSocket contents, CA, profiles, traces, and logs are not included; temporary files were deleted,
owned processes stopped, and socket `:97` removed.
Independent reproduction requires a new capture: raw evidence does not remain
after cleanup. See [TODO](../TODO.md).
