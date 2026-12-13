# Behavioral sequence after connecting to the Gateway (web client)

Source: static analysis of previously extracted modules in `discord-research/web/modules/` (chunk
`web.7313b47fcaa51471`, unless stated otherwise). The client was not launched and network traffic was not captured. All claims
are based on reading minified code. Where an inference is an interpretation rather than a direct code quotation, it is
explicitly marked.

## 0. Key caveat: what `CONNECTION_OPEN` means

The literal string `"READY"` was not found anywhere in the code as a Gateway dispatch name (the only match is
module 108110 in chunk `687305...`, an `ogvjs` video player state machine unrelated to the Gateway). The module
that turns an incoming Gateway opcode into an internal Flux action (the transport factory) was **not included**
in the snapshot. This is already documented in [`gateway.md`](../web/gateway.md), line 11: "the corresponding
transport factory is skipped entirely". Separately, `architecture.md` (lines 41, 49) notes that the web client
uses the Rust/WASM core `libdiscore` through `FluxApi`, and that Gateway/REST logic itself may have been moved
there rather than residing in JS.

Therefore, the conclusion "**`CONNECTION_OPEN` is the internal name for the server's `READY`**" is a supported hypothesis,
but not one proven by the code. Its basis (all findings from this task, not an assumption made from scratch):
- `CONNECTION_OPEN` carries exactly what is expected from `READY` into stores: the full list of `guilds` and
  `unavailableGuilds` (module `71393.js`:59-70).
- `CONNECTION_OPEN` is explicitly distinguished from the `RESUME` equivalent: a separate `CONNECTION_RESUMED` action exists
  in the same client (for example, it appears among the actions of module `486917.js`:46 as a type separate from `CONNECTION_OPEN`). Thus `CONNECTION_OPEN` corresponds specifically to the first full state snapshot, rather than any session resumption.
- The action is used as a "once at the start of the connection" event: almost 150 files in the chunk register
  a handler for `CONNECTION_OPEN` or its derivative `POST_CONNECTION_OPEN`. This is a system-level
  "connection established" event rather than a local UI action.

The rest of this document uses `CONNECTION_OPEN`/`POST_CONNECTION_OPEN`, with "= READY" marked as
a hypothesis supported by the code only through the data shape, not the wire opcode.

## 1. Before connecting to the Gateway (between page load and `CONNECTION_OPEN`)

Code-confirmed REST calls unambiguously tied to "bootstrap before Gateway" (rather than user
actions or lazy UI loading) **could not be found**. The following candidates were specifically checked and not confirmed:

- `fetchInstallationExperiments` (GET `APEX_EXPERIMENTS`, module `620233.js`:14-39): the function exists and sends `GET` to an experiments/assignments endpoint, but **the snapshot contains no call site for it** (`grep` across all 11425 modules returned 0 calls to literal `.fetchInstallationExperiments(`). Either the calling module was caught by the "mixed module with an excluded function" filter (see `architecture.md`, "Coverage and limitations"), or the call resides in the WASM core.
- `APEX_EXPERIMENTS_METADATA` (the same module, function `s`, line 40) is called only from React hook `op` in module `386976.js`:17-18. This is the hook's `useEffect` for an **experiments/dev tools panel**, mounted on UI demand rather than application startup.
- GET `/assets/changelogs/config_${id}.json` (module `256311.js`:32, see [rest-routes.md:211](../web/rest-routes.md)): this looks like an on-demand changelog configuration request; a startup connection could not be confirmed (the calling context was not examined in detail).

Conclusion: reliably reconstructing the order of pre-Gateway REST requests within this snapshot **was not possible**.
This is recorded as a gap, not as "the client requests nothing before the Gateway".

## 2. Two code-confirmed stages after `CONNECTION_OPEN`

The general dispatch mechanism (structure rather than specific REST calls) is confirmed by module
`928439.js`:

- There is a registry of "lazily loaded" stores with metadata `loadRightBeforeConnectionOpen` and
  `loadAfterConnectionOpen`/`hasStoreChangeListeners`.
- A dispatcher interceptor (lines 7-17) listens to **all** actions; on `CONNECTION_OPEN` or
  `OVERLAY_INITIALIZE`, it sets a "connection has occurred" flag (`a = !0`) and initializes all stores registered
  for the current action type that are not marked `neverLoadBeforeConnectionOpen`.
- Registration (lines 26-36): a store with `loadRightBeforeConnectionOpen` subscribes to `CONNECTION_OPEN` +
  `OVERLAY_INITIALIZE`; a store with `hasStoreChangeListeners`/`loadAfterConnectionOpen` subscribes to
  `POST_CONNECTION_OPEN` + `OVERLAY_INITIALIZE`.

This proves a **structural separation into two phases**, "right when the connection opens" and
"after the connection opens", but **does not prove a fixed time gap** between them: both may
run within one dispatcher tick. The literal `dispatch({type: "POST_CONNECTION_OPEN"})` itself
was not found in the snapshot (nor was the one for `CONNECTION_OPEN`, likely in the excluded transport factory/WASM), so
it is unknown whether `POST_CONNECTION_OPEN` follows `CONNECTION_OPEN` synchronously or on a deferred tick
(`setTimeout`/microtask).

### 2.1. On `CONNECTION_OPEN` (= probably READY)

| # | What | Where in code | Details |
|---|---|---|---|
| 1 | Full reconciliation of the guild list from `guilds`/`unavailableGuilds` in `GuildStore` | Module `71393.js`:59-70 | Synchronous, without REST: data comes from the action payload itself, not a separate request. |
| 2 | Conditional `GET` for guild affinities (`/guild-affinities`, constant `Rsh.GUILD_AFFINITIES`) | Module `504047.js`:34-50 | The request is sent **only if** `Date.now() - lastFetched > 864e5` (24 hours, line 36). This is once-per-day throttling rather than "every connection". |

Also, according to `dispatch-handlers.tsv`, dozens of stores simply update local state on `CONNECTION_OPEN`
synchronously from the action's own data (messages, threads, members, etc.). REST is unnecessary because
the data is already in the payload. Separately, it is confirmed that `GuildStore` also handles `CACHE_LOADED` /
`CACHE_LOADED_LAZY` independently (module `71393.js`:83-90). Thus the local
cache (IndexedDB/persisted store) is rendered **before** `CONNECTION_OPEN`, without waiting for the network. This detail matters:
the real client immediately displays the old server list from cache, while `CONNECTION_OPEN` merely "reconciles" it with
the current list.

### 2.2. On `POST_CONNECTION_OPEN` (a derived action following `CONNECTION_OPEN`)

Below are only those `POST_CONNECTION_OPEN` handlers confirmed to make an HTTP REST request (rather than merely
update a local flag). The full list of 61 modules subscribed to `POST_CONNECTION_OPEN` is in
the working process's `/tmp` and is not published. Most of them make no requests at all (they set local
flags, subscribe to timers, or read local settings).

| # | What | Where in code | Condition / delay |
|---|---|---|---|
| 3 | `GET` billing subscriptions (`Rsh.BILLING_SUBSCRIPTIONS`, `include_gift_expiration_context`, `subscription_type: PREMIUM`) | Module `379170.js`:22,61, called from `maybeFetchSubscriptions` in module `344584.js`:14-29 | Only if the account is "premium-eligible" (`(0,c.ki)(e)`, line 24 of module 344584) and subscriptions have not yet been fetched (`hasFetchedSubscriptions()`). No artificial delay. |
| 4 | `GET` entitlements for the Nitro application (`Rsh.ENTITLEMENTS_FOR_APPLICATION`) | Module `339048.js`:11-20, called from module `344584.js`:24-26 | Only if, after (3), the subscription has no `paymentSourceId` and entitlements for this app id have not yet been fetched. Follows **after** (3) in the same function, `maybeFetchSubscriptions`. |
| 5 | IP geolocation request (country code) through internal calls `a.xe()`/`a.$o()` | Module `344584.js`:37-43 (`maybeFetchCountryCode`/`fetchCountryCode`) | Only for premium-eligible accounts and if `ipCountryCode` has not yet been fetched. Called in the same `POST_CONNECTION_OPEN` callback, **after** the call to (3)-(4), in the order listed on lines 15-17 of module 344584 (`maybeFetchSubscriptions(), maybeFetchCountryCode(), maybeFetchMostRecentSubscription()`). Thus the call order within one handler is literally confirmed by the code. |
| 6 | `GET` the user's most recent subscription | Module `344584.js`:31-36 (`maybeFetchMostRecentSubscription`) | Only if the user's `premiumType` ⇒ they previously had Nitro (`hasHadPremium()`) and the request is not already running. Third call in the same handler. |
| 7 | `GET` `/assets/version.<RELEASE_CHANNEL>.json` (client version check) | Module `578152.js`:55,164-168,349 | Runs **immediately** (`runScheduledCheck()` is called synchronously inside `handlePostConnectionOpen`, line 166), without delay. Query parameter `_` is deliberately rounded to a 5-minute window (`(Date.now()/1e3/60/5)\|0`): this throttles cache busting, not the request itself. After the first call, `setInterval(..., 1 hour)` (line 168) schedules repeated checks. |
| 8 | `GET` RTC latency test endpoint (`window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT`) | Module `36851.js`:19,42-54 | **The only explicit artificial jitter before a request found**: `setTimeout` with a random delay of `1000 + random()*30000` ms (1-31 seconds), line 54, before the first `GET`. Conditions: `window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT` is set, `isPlatformEmbedded` is true (judging by the name, this is an embedded/desktop context rather than an ordinary browser, not fully confirmed), and this is not `__OVERLAY__` mode. Repeats every 360 minutes (6 hours). |

Also confirmed, but **explicitly not recommended for inclusion in discord_core** (within the task's
excluded topics: activity/"user is meaningfully online" telemetry):

- Module `486917.js`:45,62-70: `POST_CONNECTION_OPEN` starts
  a `setTimeout` for `5 * 60_000` ms (5 minutes), after which, if the user's status is `ONLINE`/`STREAMING` and
  an hour has passed since the last such report, it sends `POST Rsh.USER_MEANINGFULLY_ONLINE`. This signals "the user
  is meaningfully online", rather than ordinary user data. Under the task's constraints, it is not
  carried over into discord_core.
- Module `397557.js`:22,33: `POST_CONNECTION_OPEN` may
  (only if experiment `2026-11-embedded-app-platform-trace-detail` is enabled, off by default) send
  `POST Rsh.ACTIVITY_TRACE_GRANT`. This is embedded-app platform diagnostics (Activities/iframe), unrelated to
  ordinary visible user operations. It is marked as a minor detail and excluded from the main
  sequence.

### 2.3. Found, but NOT part of automatic startup (conditional/deferred until a user action)

Specifically checked to avoid presenting them as part of the automatic startup sequence:

- Discovery/featured guilds (`GET Rsh.GUILD_DISCOVERY`) in module `808097.js`:19-37: subscribed to `POST_CONNECTION_OPEN`, but actually sends the request only if the corresponding `fetchFeaturedGuilds()`/`fetchCategoryFeaturedGuilds()` was called **beforehand** (from the UI, for example when opening the "Discover" tab) and queued (`queue`, line 20). Without that UI call, `POST_CONNECTION_OPEN` requests nothing.
- `PATCH USER_GUILD_SETTINGS_BULK` (collapsed channel categories) in module `931260.js`:15-17,67: on `POST_CONNECTION_OPEN`, it only takes a local state snapshot (`_()`); the real PATCH occurs with a 15-second debounce (`u = 15 * SECOND`, lines 11, 16) only after subsequent user actions (`CATEGORY_COLLAPSE`/`EXPAND`).
- `SETTINGS_CONSENT` (GET/POST, module `290595.js`:29,36): this file has **no** `CONNECTION_OPEN`/`POST_CONNECTION_OPEN` handler at all; called from the UI (settings/consent page), not at startup.
- Credential Manager lookup in module `647106.js`:13,19-26: subscribed to `POST_CONNECTION_OPEN`, but the condition `getLoginStatus() === NONE` means that after a successful login (when `CONNECTION_OPEN` has already occurred), this condition is usually false. In practice, this is a no-op for an already logged-in user.

## 3. No confirmed REST requests for "typical" data

Explicitly checked against `rest-routes.md`/`rest-calls.tsv` (33 KB, the full catalog of statically found calls):
there is **not a single** `GET /users/@me/settings`, `GET /users/@me/settings-proto/*`, `GET /users/@me/library`,
or similar route. This is consistent with such data (settings,
channel list, read states, notes) arriving in the real Discord protocol **inside the `READY`/`READY_SUPPLEMENTAL`
payload itself over the Gateway**, rather than as separate REST requests immediately after connecting. This could not be confirmed
directly in the snapshot (the transport itself is excluded), but no REST equivalent was found either. This is a negative yet meaningful result.

## 4. Assumptions NOT confirmed by code (explicitly marked)

1. **`CONNECTION_OPEN` = server `READY`**: a plausible interpretation based on the data shape (section 0), but
   the literal transformation of the opcode into this action name was not found in the snapshot (the transport factory is excluded).
2. **A time gap between `CONNECTION_OPEN` and `POST_CONNECTION_OPEN`**: only the structural
   separation into two phases is proven (section 2); whether they run synchronously in one tick or are separated by a real pause is unproven.
   Assumption: these are most likely two consecutive `dispatch()` calls in the same incoming transport
   message handler (in other words, practically without a pause, within milliseconds), but there is no literal
   confirmation.
3. **`isPlatformEmbedded` in module 36851 means "desktop/Electron"**: the context (a separate
   `!__OVERLAY__` check alongside it) suggests "embedded, non-overlay mode", but the exact function definition was not
   read/quoted here. This is marked as an unconfirmed interpretation of the name.
4. **Order between `GuildAffinitiesStore` (section 2.1, item 2) and `POST_CONNECTION_OPEN` handlers (section
   2.2)**: since they subscribe to different actions that are adjacent in time under hypothesis (2), it is natural
   to assume that item 2 in section 2.1 (on `CONNECTION_OPEN`) **precedes** all items in section 2.2 (on
   `POST_CONNECTION_OPEN`). This follows from the two distinct action names and the confirmed (section 2)
   two-phase store loading architecture, rather than direct observation of network traffic.
5. **Pre-Gateway REST requests (experiments/config) are absent or simply outside the snapshot**: section 1
   explicitly says "could not be confirmed", which differs from "confirmed absent". Do not present one
   conclusion as the other.

## 5. How this can be used in discord_core (description only, no code)

1. **Do not send the entire REST "burst" in one `tokio::spawn`/`join_all` immediately after processing READY.** Split
   processing into at least two logical steps, following the architecture found:
   `CONNECTION_OPEN` → `POST_CONNECTION_OPEN` (section 2). Step 1 is purely local state reconciliation from
   the READY payload itself (no network); step 2 is a separate subsequent pass where REST requests are allowed.
   A real delay need not be inserted between steps 1 and 2 (the code does not confirm one, section
   4.2), but step 2 requests need not all run in parallel "at once". Put them in a deterministic
   yet non-simultaneous order (visible in the literal call order in module 344584: subscriptions first,
   then geolocation, then the most recent subscription; section 2.2, items 3-6).
2. **Request conditions matter more than request count.** The real client does not send a fixed list of requests
   every time: `/guild-affinities` is throttled to once every 24 hours (section 2.1, item 2); billing/subscriptions are requested
   only for premium-eligible accounts and only if not already cached (section 2.2, items 3-6). In
   discord_core, keeping `last_fetched` timestamps for such calls would avoid repeating them on every
   reconnect. A bare client that requests everything anew each time is statistically distinguishable from
   the real one.
3. **The only code-confirmed example of artificial jitter** is the RTC latency test: a random
   delay of 1-31 seconds before the first request after connecting, then repetition every 6 hours (section 2.2,
   item 8, module `36851.js`:54). If discord_core needs
   a reproducible pattern of "do not send all requests in the first second", this is the safest literally
   confirmed precedent whose form can be followed (a random delay within a range of seconds, not a fixed
   constant).
4. **Version/update-check as "background noise"**: an immediate `GET /assets/version.<channel>.json` right after
   connecting and then hourly (section 2.2, item 7) is a universal request independent of the account.
   Reproducing it as Discord REST in discord_core has no purpose (it is for web/desktop auto-updates,
   not part of the user Discord API). Still, the fact that "the client immediately makes one
   external GET request outside the Discord API, without any delay" is part of the tab's typical network profile and is theoretically
   worth considering when comparing traffic profiles, without necessarily implementing it as-is.
5. **Do not implement the section 2.2 findings about `USER_MEANINGFULLY_ONLINE` and `ACTIVITY_TRACE_GRANT`.** They
   were found during research but fall directly within the task's restriction (activity/telemetry signals,
   not ordinary user-visible operations). They should not be carried over into discord_core.
6. **Do not invent `/users/@me/settings`/`/users/@me/library` REST requests at startup.** Section 3 shows
   that the web client has no separate REST call for this; in the real protocol, this data arrives through
   the Gateway itself (`READY`/`READY_SUPPLEMENTAL`). discord_core apparently already receives it this way (the core can
   log in and process the Gateway). Adding separate REST requests for it "for plausibility" would be
   wrong and would instead look suspicious (the real client does not make them).
