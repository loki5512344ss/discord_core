# REST comparison: web, Phoenix and discord_core, Part A

Date: December 12, 2026. Part A is a static investigation, not a review. The original A statuses are retained for comparison; the final B changes are listed separately below.

## Method and limits of the evidence

All **348 call rows** in `web/docs/rest-calls.tsv` (file lines 2–349) were checked. This counts call sites, not unique methods/paths; repeated calls have not been deduplicated. ID W001 corresponds to TSV line 2, W348 to line 349. The complete ledger is provided in the appendix. The original rest-routes.md categorization was not used for the arithmetic: for example, it assigns service ACKs to channels and prohibited features to messages. Here, each call is assigned to exactly one area.

`W` is the exact method/query/body from the TSV and a module reference. `U` is only a standalone REST path string from module 652215; JS was not executed. The filter accepts a direct value/arrow function with a single string literal, simple `${identifier}` placeholders and a safe REST root; expressions and composite/mixed templates are skipped. The module body and surrounding code are not published. **91 safe symbols with standalone REST templates** were extracted, and U was found for **115 allowed call sites**. This is not a complete reconstruction of the URL catalog. Allowed symbols without a safe U remain symbols.

`F` is a function record in `functions.tsv` and the original `discord/crates/http/src/routes/*.rs`; one record does not equal one endpoint: a route may have several functions, and functions may be shared. There are **413 records, 108 unique route source files** in total. Their categorization below follows file ownership, not the reconstructed semantics of each function. `S` is only the presence of a preselected safe fragment in `phx.strings`, without the surrounding concatenated strings. S does not prove the method, JSON, query or association with F.

`P` denotes path formats actually established in the local http-routes.md: `/channels/{c}/threads`, `/channels/{c}/messages/{m}/threads`, `/channels/{c}/thread-members/@me/settings`, `/channels/{c}`. These are **4 path formats**, not 4 proven method+path contracts. Only the first two have a documented POST; the method was not recovered from the binary enum. The third is a settings function; the fourth is a general channel path with an unknown operation. No Phoenix JSON/query in this report is claimed to have been recovered.

`D-cache` is docs.discord.food, already cited in the local http-routes.md (December 11); `D-memory` is knowledge of the schema from memory, **without a new check of the page/date/current server requirements**. D-memory links are pointers, not evidence that the page was read in this session. For other specific routes, the F area map does not become proven overlap: they are explicitly called candidates. `—` in query/body means that the key is absent from the specific call object; variables and spreads have not been recovered or replaced with an invented schema.

## Counts by area

| Area | Web: call sites | Phoenix: F records | Phoenix: F files | Established P formats | Core at the original snapshot / gaps |
|---|---|---|---|---|---|
| Messages | 19 | 16 | 7 | 0 | methods.rs: edit_message, delete_message, upload_attachment, trigger_typing; client.rs: messages(limit), send_message(content). No mentions, saved/scheduled, refresh URLs; history before/after/around and reply are unsupported. |
| Channels | 4 | 2 | 1 | 1 | client.rs channels(guild); no GET/PATCH/DELETE for an individual channel. |
| Guilds | 38 | 50 | 7 | 0 | client.rs guilds, channels; no basic/leave/events/vanity/widget. |
| Members and roles | 6 | 11 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| DMs and groups | 0 | 8 | 2 | 0 | create_dm, list_dms; no group recipients management. |
| Friends and relationships | 3 | 5 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| Profiles | 11 | 11 | 3 | 0 | client.rs current_user; no modification of the current user or profile of an arbitrary user. |
| Invites | 2 | 3 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| Pins | 0 | 0 | 0 | 0 | No dedicated methods in methods.rs/client.rs. |
| Emoji and stickers | 9 | 6 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| Notifications and mute | 4 | 4 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| Read states | 0 | 2 | 1 | 0 | ack_message; no bulk ack. |
| Voice/calls | 21 | 24 | 8 | 0 | No dedicated methods in methods.rs/client.rs. |
| Search | 0 | 3 | 1 | 0 | search_messages, 2 scopes, limited query; no thread search. |
| Threads | 20 | 7 | 2 | 3 | create_thread (2 paths), join_thread PUT, leave_thread DELETE; no PATCH of channels/member settings, bulk/search/forum tags. |
| Reactions | 0 | 0 | 0 | 0 | add_reaction, remove_reaction, list_reactors (regular type=0); no removal of another user’s reaction. |
| Settings | 2 | 2 | 1 | 0 | No dedicated methods in methods.rs/client.rs. |
| Other | 35 | 89 | 27 | 0 | No dedicated methods in methods.rs/client.rs. |
| Skipped | 174 | 170 | 43 | 0 | skipped |


Totals: 348 call sites; 413 F; 108 F files; 4 P. Zero F for reactions and pins **does not mean the implementation is absent**: there is no dedicated source file with that name. guild_admin/moderation/account may contain several areas. The “web” counter does not include paths found only in U that are absent from the 348. The “skipped” section only accounts for excluded records; contracts for these areas were not extracted.

## Priority overlaps and explicitly limited candidates

P1 denotes basic chat operations, P2 convenience and management, P3 secondary features. The table retains all allowed call sites, so unproven candidates are also visible: **rows marked “overlap unproven” and “Candidate” are not part of the confirmed overlap**. Repetitions are retained intentionally for complete query/body coverage. For D-memory rows, a known endpoint is confirmed to match U/W, but the current docs schema has not been rechecked.

| ID / priority | Method W | Path U / expression W | Query W | Body W | Sources and overlap level | Core status A |
|---|---|---|---|---|---|---|
| W011 P3 | GET | `https://cdn.discordapp.com/changelogs/config_${e}.json?${o()}` (U not obtained) | `—` | `—` | web: module 256311: `../web/modules/web.7313b47fcaa51471/256311.js#L32`; Path not recovered; overlap unproven | No |
| W012 P3 | GET | `https://cdn.discordapp.com/changelogs/${s}/${e}/${t}.json${d}` (U not obtained) | `—` | `—` | web: module 256311: `../web/modules/web.7313b47fcaa51471/256311.js#L44`; Path not recovered; overlap unproven | No |
| W013 P1 | PATCH | /guilds/${e}/members/${t}/nick | `—` | { nick: l } | web: module 715943: `../web/modules/web.7313b47fcaa51471/715943.js#L9`; U; D-memory: guild | No |
| W014 P1 | PATCH | /channels/${e} | `—` | { name: n, type: o, position: c, topic: u, bitrate: _, user_limit: E, nsfw: A, flags: f, permission_overwrites: h, rate_limit_per_user: I, default_thread_rate_limit_per_user: p, default_auto_archive_duration: m, template: g, rtc_region: S, video_quality_mode: N, auto_archive_duration: C, locked: O, invitable: R, default_reaction_emoji: null != T ? { emoji_id: T?.emojiId, emoji_name: T?.emojiName } : null === T ? null : void 0, available_tags: y?.map((e) => ({ id: e.id, name: e.name, emoji_id: e.emojiId, emoji_name: e.emojiName, moderated: e.moderated, })), default_sort_order: L, default_forum_layout: b, default_tag_setting: D, icon_emoji: null != v ? { id: v.id, name: v.name } : null === v ? null : void 0, theme_color: P, application_id: M, } | web: module 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L111`; U; D-memory: channel | No |
| W015 P1 | DELETE | /channels/${e} | `—` | `—` | web: module 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L166`; U; D-memory: channel | No |
| W016 P3 | PUT | /channels/${e}/voice-status | `—` | { status: t } | web: module 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L188`; U; D-memory: other | No |
| W017 P3 | DELETE | /channels/${e}/linked-lobby | `—` | `—` | web: module 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L195`; U; Candidate; Phoenix area map exists, contract not established | No |
| W029 P2 | GET | /users/@me/mentions | { before: t, limit: n, guild_id: s, roles: l, everyone: o, feature: d } | `—` | web: module 378939: `../web/modules/web.7313b47fcaa51471/378939.js#L37`; U; D-memory: message | No |
| W030 P2 | DELETE | /users/@me/mentions/${e} | `—` | `—` | web: module 378939: `../web/modules/web.7313b47fcaa51471/378939.js#L60`; U; D-memory: message | No |
| W031 P1 | PATCH | /users/@me/notification-settings | `—` | { flags: a } | web: module 832712: `../web/modules/web.7313b47fcaa51471/832712.js#L141`; U; D-memory: other | No |
| W033 P3 | PATCH | /users/@me | `—` | e | web: module 631670: `../web/modules/web.7313b47fcaa51471/631670.js#L17`; U; D-memory: user | No dedicated method; current_user is GET only |
| W036 P3 | GET | /guilds/${e}/webhooks | `—` | `—` | web: module 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L18`; U; D-memory: guild | No |
| W037 P3 | GET | /channels/${e}/webhooks | `—` | `—` | web: module 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L34`; U; D-memory: other | No |
| W038 P3 | POST | /channels/${e}/webhooks | `—` | { name: n } | web: module 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L51`; U; D-memory: other | No |
| W039 P3 | DELETE | o.Rsh.WEBHOOK(t) (U not obtained) | `—` | `—` | web: module 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L83`; Path not recovered; overlap unproven | No |
| W040 P3 | PATCH | o.Rsh.WEBHOOK(t) (U not obtained) | `—` | n | web: module 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L89`; Path not recovered; overlap unproven | No |
| W042 P3 | POST | `http://127.0.0.1:${this.port}/rpc?v=${c.dL4}` (U not obtained) | `—` | { cmd: e, args: t, evt: n, nonce: (0, l.A)() } | web: module 129014: `../web/modules/web.7313b47fcaa51471/129014.js#L99`; Path not recovered; overlap unproven | No |
| W053 P3 | POST | E.Rsh.INTERACTIONS (U not obtained) | `—` | { type: a.G.APPLICATION_COMMAND_AUTOCOMPLETE, application_id: e.applicationId, guild_id: t.guild?.id, channel_id: t.channel.id, session_id: o.default.getSessionId(), data: n, nonce: f, } | web: module 721768: `../web/modules/web.7313b47fcaa51471/721768.js#L75`; Path not recovered; overlap unproven | No |
| W067 P3 | GET | `${location.protocol}//${location.host}/assets/version.${window.GLOBAL_ENV.RELEASE_CHANNEL}.json` (U not obtained) | { _: (Date.now() / 1e3 / 60 / 5) \| 0 } | `—` | web: module 578152: `../web/modules/web.7313b47fcaa51471/578152.js#L348`; Path not recovered; overlap unproven | No |
| W068 P3 | GET | /users/${e}/badges | `—` | `—` | web: module 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L27`; U; D-memory: user | No |
| W069 P3 | GET | /users/${e}/badges/${t} | `—` | `—` | web: module 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L65`; U; D-memory: user | No |
| W070 P3 | GET | /users/${e}/badges/${t} | { with_progress: !1 } | `—` | web: module 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L89`; U; D-memory: user | No |
| W071 P3 | POST | /users/@me/badges/${e}/acknowledge | `—` | `—` | web: module 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L141`; U; Candidate; Phoenix area map exists, contract not established | No |
| W078 P3 | GET | r.GP(e) (U not obtained) | `—` | `—` | web: module 380610: `../web/modules/web.7313b47fcaa51471/380610.js#L54`; Path not recovered; overlap unproven | No |
| W079 P3 | GET | r.GP(t) (U not obtained) | `—` | `—` | web: module 380610: `../web/modules/web.7313b47fcaa51471/380610.js#L84`; Path not recovered; overlap unproven | No |
| W083 P3 | GET | E.Rsh.CLIPS_MODULE_ASSETS (U not obtained) | { model_set_version: "3" } | `—` | web: module 160759: `../web/modules/web.7313b47fcaa51471/160759.js#L74`; Path not recovered; overlap unproven | No |
| W084 P3 | GET | d.Rsh.CLIPS_AUTOCLIPS_GAME_CAPABILITIES(e) (U not obtained) | `—` | `—` | web: module 564973: `../web/modules/web.7313b47fcaa51471/564973.js#L21`; Path not recovered; overlap unproven | No |
| W105 P3 | GET | /users/@me/connections | `—` | `—` | web: module 888363: `../web/modules/web.7313b47fcaa51471/888363.js#L11`; U; D-memory: user | No |
| W107 P3 | DELETE | l.Rsh.DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY(e.id) (U not obtained) | `—` | `—` | web: module 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L16`; Path not recovered; overlap unproven | No |
| W108 P3 | POST | l.Rsh.MY_SPOTIFY_CONTENT_INVENTORY (U not obtained) | `—` | { connection_id: e, tracks: [t] } | web: module 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L33`; Path not recovered; overlap unproven | No |
| W109 P3 | GET | l.Rsh.CONTENT_INVENTORY_OUTBOX(e) (U not obtained) | `—` | `—` | web: module 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L46`; Path not recovered; overlap unproven | No |
| W110 P3 | GET | l.Rsh.MY_CONTENT_INVENTORY(t) (U not obtained) | { for_game_profile: n === s.X1.GAME_PROFILE_FEED, feature: r } | `—` | web: module 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L67`; Path not recovered; overlap unproven | No |
| W111 P3 | PATCH | d.Rsh.MY_CONTENT_INVENTORY_APPLICATION(e) (U not obtained) | `—` | t | web: module 13591: `../web/modules/web.7313b47fcaa51471/13591.js#L20`; Path not recovered; overlap unproven | No |
| W113 P3 | POST | /users/@me/guilds/${e}/member/ack-dm-upsell-settings | `—` | `—` | web: module 959702: `../web/modules/web.7313b47fcaa51471/959702.js#L35`; U; Candidate; Phoenix area map exists, contract not established | No |
| W114 P3 | GET | (0, a.s)(o(e)) (U not obtained) | `—` | `—` | web: module 559447: `../web/modules/web.7313b47fcaa51471/559447.js#L25`; Path not recovered; overlap unproven | No |
| W115 P2 | GET | c.Rsh.EMOJI_PACKS (U not obtained) | `—` | `—` | web: module 156880: `../web/modules/web.7313b47fcaa51471/156880.js#L21`; Path not recovered; overlap unproven | No |
| W116 P2 | GET | /emojis/${e}/source | `—` | `—` | web: module 624793: `../web/modules/web.7313b47fcaa51471/624793.js#L15`; U; D-memory: other | No |
| W117 P2 | GET | /guilds/${e}/top-emojis | `—` | `—` | web: module 451731: `../web/modules/web.7313b47fcaa51471/451731.js#L14`; U; D-memory: other | No |
| W124 P2 | POST | /channels/${e}/tags | `—` | { name: e.name, emoji_id: e.emojiId, emoji_name: null != e.emojiId ? void 0 : e.emojiName, moderated: e.moderated, } | web: module 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L33`; U; D-memory: channel | No |
| W125 P2 | PUT | /channels/${e}/tags/${t} | `—` | { name: e.name, emoji_id: e.emojiId, emoji_name: null == e.emojiId ? e.emojiName : void 0, moderated: e.moderated, } | web: module 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L44`; U; D-memory: channel | No |
| W126 P2 | DELETE | /channels/${e}/tags/${t} | `—` | `—` | web: module 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L57`; U; D-memory: channel | No |
| W127 P1 | PATCH | /channels/${e} | `—` | { applied_tags: t } | web: module 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L62`; U; D-memory: channel | No |
| W128 P2 | POST | /channels/${e}/post-data | `—` | { thread_ids: t } | web: module 473503: `../web/modules/web.7313b47fcaa51471/473503.js#L87`; U; Candidate; Phoenix area map exists, contract not established | No |
| W130 P2 | GET | /friend-suggestions | `—` | `—` | web: module 38910: `../web/modules/web.7313b47fcaa51471/38910.js#L13`; U; D-memory: other | No |
| W131 P2 | DELETE | /friend-suggestions/${e} | `—` | `—` | web: module 38910: `../web/modules/web.7313b47fcaa51471/38910.js#L20`; U; D-memory: other | No |
| W132 P3 | GET | /games | { game_ids: e } | `—` | web: module 920495: `../web/modules/web.7313b47fcaa51471/920495.js#L12`; U; Candidate; Phoenix area map exists, contract not established | No |
| W133 P3 | GET | /games/autocomplete | { q: n, filter_group: t } | `—` | web: module 518805: `../web/modules/web.7313b47fcaa51471/518805.js#L28`; U; Candidate; Phoenix area map exists, contract not established | No |
| W141 P3 | GET | _.Rsh.GUILD_DISCOVERY (U not obtained) | r.As({ offset: 0, limit: a.FEATURED_DEFAULT_LIMIT }) | `—` | web: module 808097: `../web/modules/web.7313b47fcaa51471/808097.js#L37`; Path not recovered; overlap unproven | No |
| W142 P3 | GET | _.Rsh.GUILD_DISCOVERY (U not obtained) | r.As({ categories: [t] }) | `—` | web: module 808097: `../web/modules/web.7313b47fcaa51471/808097.js#L68`; Path not recovered; overlap unproven | No |
| W143 P3 | GET | /guilds/${e}/basic | `—` | `—` | web: module 832286: `../web/modules/web.7313b47fcaa51471/832286.js#L17`; U; D-memory: guild | No |
| W144 P3 | POST | /guilds/${e}/auto-moderation/rules/validate | `—` | t | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L97`; U; Candidate; Phoenix area map exists, contract not established | No |
| W145 P3 | POST | /guilds/${e}/auto-moderation/rules | `—` | t | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L111`; U; Candidate; Phoenix area map exists, contract not established | No |
| W146 P3 | PATCH | /guilds/${e}/auto-moderation/rules/${t} | `—` | t | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L124`; U; Candidate; Phoenix area map exists, contract not established | No |
| W147 P3 | DELETE | /guilds/${e}/auto-moderation/rules/${t} | `—` | `—` | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L134`; U; Candidate; Phoenix area map exists, contract not established | No |
| W148 P3 | GET | /guilds/${e}/auto-moderation/rules | `—` | `—` | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L139`; U; Candidate; Phoenix area map exists, contract not established | No |
| W149 P3 | POST | /guilds/${e}/auto-moderation/alert-action | `—` | { message_id: e, channel_id: t.id, alert_action_type: n } | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L144`; U; Candidate; Phoenix area map exists, contract not established | No |
| W150 P3 | POST | /guilds/${e}/auto-moderation/clear-mention-raid | `—` | `—` | web: module 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L159`; U; Candidate; Phoenix area map exists, contract not established | No |
| W151 P1 | PATCH | /guilds/${e}/members/@me | `—` | f | web: module 159001: `../web/modules/web.7313b47fcaa51471/159001.js#L38`; U; D-memory: guild | No |
| W152 P1 | PATCH | /guilds/${e}/members/@me | `—` | t | web: module 445077: `../web/modules/web.7313b47fcaa51471/445077.js#L23`; U; D-memory: guild | No |
| W153 P3 | GET | _.Rsh.GUILD_JOIN_REQUESTS(t) (U not obtained) | { status: n, limit: l, before: a, after: s } | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L32`; Path not recovered; overlap unproven | No |
| W154 P3 | GET | _.Rsh.GUILD_JOIN_REQUESTS_FOR_USER(e, t) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L59`; Path not recovered; overlap unproven | No |
| W155 P3 | POST | _.Rsh.GUILD_JOIN_REQUEST_ACK(e, t) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L76`; Path not recovered; overlap unproven | No |
| W156 P3 | DELETE | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L87`; Path not recovered; overlap unproven | No |
| W157 P3 | PATCH | _.Rsh.GUILD_JOIN_REQUEST(e, n) (U not obtained) | `—` | { action: s, rejection_reason: l } | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L103`; Path not recovered; overlap unproven | No |
| W158 P3 | POST | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L125`; Path not recovered; overlap unproven | No |
| W159 P3 | GET | _.Rsh.USER_JOIN_REQUEST_GUILDS (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L138`; Path not recovered; overlap unproven | No |
| W160 P3 | GET | _.Rsh.JOIN_REQUEST(e) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L169`; Path not recovered; overlap unproven | No |
| W161 P3 | POST | _.Rsh.JOIN_REQUEST_INTERVIEW(e) (U not obtained) | `—` | `—` | web: module 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L178`; Path not recovered; overlap unproven | No |
| W162 P2 | POST | /guilds/${e}/members-search | `—` | n | web: module 300649: `../web/modules/web.7313b47fcaa51471/300649.js#L20`; U; Candidate; Phoenix area map exists, contract not established | No |
| W180 P3 | POST | /guilds/${e}/rooms/${t}/update | `—` | n | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L56`; U; Candidate; Phoenix area map exists, contract not established | No |
| W181 P3 | POST | /guilds/${e}/rooms/${t}/objects/${n}/update | `—` | i | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L130`; U; Candidate; Phoenix area map exists, contract not established | No |
| W182 P3 | POST | /guilds/${e}/rooms/${t}/objects | `—` | n | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L151`; U; Candidate; Phoenix area map exists, contract not established | No |
| W183 P3 | DELETE | /guilds/${e}/rooms/${t}/objects/${n} | `—` | i | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L164`; U; Candidate; Phoenix area map exists, contract not established | No |
| W184 P3 | GET | /guilds/${e}/rooms/${t} | `—` | `—` | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L174`; U; Candidate; Phoenix area map exists, contract not established | No |
| W185 P3 | POST | /guilds/${e}/rooms/${t}/connect | `—` | { position: u, seat: _ } | web: module 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L207`; U; Candidate; Phoenix area map exists, contract not established | No |
| W186 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | `—` | { status: f.XG.ACTIVE } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L23`; U; D-memory: guild | No |
| W187 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | `—` | { status: f.XG.COMPLETED } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L29`; U; D-memory: guild | No |
| W188 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | `—` | l | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L53`; U; D-memory: guild | No |
| W189 P3 | POST | /guilds/${e}/scheduled-events | `—` | n | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L72`; U; D-memory: guild | No |
| W190 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | `—` | { status: f.XG.CANCELED } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L133`; U; D-memory: guild | No |
| W191 P3 | DELETE | /guilds/${e}/scheduled-events/${t} | `—` | `—` | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L139`; U; D-memory: guild | No |
| W192 P3 | GET | /users/@me/scheduled-events | { guild_ids: [e] } | `—` | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L141`; U; Candidate; Phoenix area map exists, contract not established | No |
| W193 P3 | PUT | h.Rsh.USER_GUILD_EVENT(n, e, t) (U not obtained) | `—` | { response: a } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L164`; Path not recovered; overlap unproven | No |
| W194 P3 | DELETE | h.Rsh.USER_GUILD_EVENT(n, e, t) (U not obtained) | `—` | `—` | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L198`; Path not recovered; overlap unproven | No |
| W195 P3 | GET | h.Rsh.GUILD_EVENT_USERS(n, e, t) (U not obtained) | { limit: a, with_member: !0 } | `—` | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L234`; Path not recovered; overlap unproven | No |
| W196 P3 | POST | /guilds/${e}/scheduled-events/${t}/exceptions | `—` | { original_scheduled_start_time: r, scheduled_start_time: a, scheduled_end_time: s, is_canceled: l, } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L257`; U; Candidate; Phoenix area map exists, contract not established | No |
| W197 P3 | PATCH | /guilds/${e}/scheduled-events/${t}/exceptions/${n} | `—` | { scheduled_start_time: a, scheduled_end_time: s, is_canceled: l } | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L270`; U; Candidate; Phoenix area map exists, contract not established | No |
| W198 P3 | DELETE | /guilds/${e}/scheduled-events/${t}/exceptions/${n} | `—` | `—` | web: module 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L277`; U; Candidate; Phoenix area map exists, contract not established | No |
| W199 P2 | GET | /guilds/${e}/roles/member-counts | `—` | `—` | web: module 545868: `../web/modules/web.7313b47fcaa51471/545868.js#L21`; U; D-memory: guild | No |
| W200 P2 | GET | /guilds/${e}/roles/${t}/member-ids | `—` | `—` | web: module 545868: `../web/modules/web.7313b47fcaa51471/545868.js#L39`; U; D-memory: guild | No |
| W201 P3 | GET | /guilds/${e}/widget | `—` | `—` | web: module 794967: `../web/modules/web.7313b47fcaa51471/794967.js#L13`; U; D-memory: guild | No |
| W202 P3 | GET | /guilds/${e}/integrations | { include_applications: !0, include_role_connections_metadata: !0 } | `—` | web: module 794967: `../web/modules/web.7313b47fcaa51471/794967.js#L27`; U; D-memory: guild | No |
| W203 P2 | GET | /guilds/${e}/vanity-url | `—` | `—` | web: module 310527: `../web/modules/web.7313b47fcaa51471/310527.js#L11`; U; D-memory: guild | No |
| W204 P2 | PATCH | /guilds/${e}/vanity-url | `—` | { code: t } | web: module 310527: `../web/modules/web.7313b47fcaa51471/310527.js#L29`; U; D-memory: guild | No |
| W205 P3 | PUT | /users/@me/clan | `—` | { identity_guild_id: e, identity_enabled: t } | web: module 933725: `../web/modules/web.7313b47fcaa51471/933725.js#L13`; U; D-memory: user | No |
| W207 P3 | POST | g.Rsh.GRAVITY_TOPIC_GUILDS (U not obtained) | `—` | { category_ids: e, offset: t } | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L92`; Path not recovered; overlap unproven | No |
| W208 P3 | GET | /users/@me/gravity-icymi | d.toString() | `—` | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L225`; U; Candidate; Phoenix area map exists, contract not established | No |
| W209 P3 | GET | /users/@me/gravity-icymi | { refresh: i } | `—` | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L328`; U; Candidate; Phoenix area map exists, contract not established | No |
| W210 P3 | POST | /guilds/gravity-join | `—` | { guild_ids: e, location: t } | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L351`; U; Candidate; Phoenix area map exists, contract not established | No |
| W211 P3 | POST | g.Rsh.GRAVITY_ITEMS_HYDRATE (U not obtained) | `—` | { message_items: [{ channel_id: e, message_id: t }], activity_items: [] } | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L365`; Path not recovered; overlap unproven | No |
| W212 P3 | POST | g.Rsh.GRAVITY_ITEMS_HYDRATE (U not obtained) | `—` | { message_items: i, activity_items: r } | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L397`; Path not recovered; overlap unproven | No |
| W213 P3 | GET | g.Rsh.GRAVITY_CUSTOM_SCORES (U not obtained) | `—` | `—` | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L420`; Path not recovered; overlap unproven | No |
| W214 P3 | GET | g.Rsh.GRAVITY_RECOMMENDED_GUILDS (U not obtained) | `—` | `—` | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L429`; Path not recovered; overlap unproven | No |
| W215 P3 | GET | /users/@me/gravity-attachments | `—` | `—` | web: module 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L443`; U; Candidate; Phoenix area map exists, contract not established | No |
| W216 P2 | GET | /channels/${e}/messages/${t}/interaction-data | `—` | `—` | web: module 706727: `../web/modules/web.7313b47fcaa51471/706727.js#L21`; U; Candidate; Phoenix area map exists, contract not established | No |
| W217 P3 | POST | h.Rsh.INTERACTIONS (U not obtained) | `—` | S | web: module 964363: `../web/modules/web.7313b47fcaa51471/964363.js#L101`; Path not recovered; overlap unproven | No |
| W218 P1 | DELETE | /users/@me/guilds/${e} | `—` | { lurking: !0 } | web: module 854492: `../web/modules/web.7313b47fcaa51471/854492.js#L18`; U; D-memory: guild | No |
| W219 P2 | POST | /attachments/refresh-urls | `—` | { attachment_urls: [e] } | web: module 679164: `../web/modules/web.7313b47fcaa51471/679164.js#L68`; U; D-memory: message | No |
| W256 P3 | GET | `https:${window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT}?v=${e}` (U not obtained) | `—` | `—` | web: module 36851: `../web/modules/web.7313b47fcaa51471/36851.js#L42`; Path not recovered; overlap unproven | No |
| W257 P2 | GET | /users/@me/saved-messages | { bookmark_ids: !0 } | `—` | web: module 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L20`; U; D-memory: message | No |
| W258 P2 | GET | /users/@me/saved-messages/bookmarks | { before: n ?? void 0, limit: 25 } | `—` | web: module 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L69`; U; D-memory: message | No |
| W259 P2 | DELETE | /users/@me/saved-messages/${e}/${t} | `—` | `—` | web: module 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L91`; U; D-memory: message | No |
| W260 P2 | PUT | /users/@me/saved-messages/${e}/${t} | `—` | { due_at: e.dueAt, source: e.source } | web: module 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L99`; U; D-memory: message | No |
| W261 P2 | PATCH | /users/@me/scheduled-messages/${e} | `—` | { scheduled_timestamp: n, content: e, flags: c } | web: module 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L21`; U; D-memory: message | No |
| W262 P2 | POST | /users/@me/scheduled-messages/${e}/send | `—` | `—` | web: module 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L46`; U; D-memory: message | No |
| W263 P2 | DELETE | /users/@me/scheduled-messages/${e} | `—` | `—` | web: module 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L64`; U; D-memory: message | No |
| W264 P2 | POST | /users/@me/scheduled-messages | `—` | { channel_id: t, content: i.content, scheduled_timestamp: n, flags: i.flags, message_reference: i.message_reference, allowed_mentions: i.allowed_mentions, sticker_ids: i.sticker_ids, poll: i.poll, attachments: i.attachments ?? [], } | web: module 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L83`; U; D-memory: message | No |
| W265 P2 | GET | /users/@me/scheduled-messages | `—` | `—` | web: module 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L120`; U; D-memory: message | No |
| W278 P3 | GET | /guilds/${e}/top-soundboard-sounds | `—` | `—` | web: module 105415: `../web/modules/web.7313b47fcaa51471/105415.js#L131`; U; Candidate; Phoenix area map exists, contract not established | No |
| W280 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(i) (U not obtained) | `—` | { suppress: t, request_to_speak_timestamp: null, channel_id: e.id, ...(n ? { silent: n } : {}), } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L33`; Path not recovered; overlap unproven | No |
| W281 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(i, t) (U not obtained) | `—` | { suppress: n, channel_id: e.id } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L48`; Path not recovered; overlap unproven | No |
| W282 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n) (U not obtained) | `—` | { request_to_speak_timestamp: t ? new Date().toISOString() : null, channel_id: e.id, } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L70`; Path not recovered; overlap unproven | No |
| W283 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n, t) (U not obtained) | `—` | { suppress: !1, request_to_speak_timestamp: new Date().toISOString(), channel_id: e.id, } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L93`; Path not recovered; overlap unproven | No |
| W284 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(t) (U not obtained) | `—` | { suppress: !0, channel_id: e.id, self_video: !1, self_stream: !1 } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L114`; Path not recovered; overlap unproven | No |
| W285 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n, e.id) (U not obtained) | `—` | { suppress: !0, channel_id: t.id, self_video: !1, self_stream: !1 } | web: module 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L141`; Path not recovered; overlap unproven | No |
| W286 P3 | DELETE | /stage-instances/${e} | `—` | `—` | web: module 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L10`; U; D-memory: other | No |
| W287 P3 | PATCH | /stage-instances/${e} | `—` | { topic: t, privacy_level: n } | web: module 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L14`; U; D-memory: other | No |
| W288 P3 | POST | /stage-instances | `—` | { channel_id: e, topic: t, privacy_level: n, guild_scheduled_event_id: s, send_start_notification: a, } | web: module 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L23`; U; D-memory: other | No |
| W289 P2 | GET | /stickers/${e} | `—` | `—` | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L34`; U; D-memory: other | No |
| W290 P2 | PATCH | /guilds/${e}/stickers/${t} | `—` | n | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L41`; U; D-memory: guild | No |
| W291 P2 | GET | /sticker-packs | { locale: e } | `—` | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L55`; U; D-memory: other | No |
| W292 P2 | GET | /guilds/${e}/stickers | `—` | `—` | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L63`; U; D-memory: guild | No |
| W293 P2 | POST | /guilds/${e}/stickers | `—` | web === e.platform ? e.body : void 0 | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L76`; U; D-memory: guild | No |
| W294 P2 | DELETE | /guilds/${e}/stickers/${t} | `—` | `—` | web: module 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L104`; U; D-memory: guild | No |
| W298 P2 | GET | f.BVt.CHANNEL_SUMMARIES(e) (U not obtained) | `—` | `—` | web: module 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L23`; Path not recovered; overlap unproven | No |
| W299 P2 | GET | f.BVt.CHANNEL_SUMMARY(e, t) (U not obtained) | `—` | `—` | web: module 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L55`; Path not recovered; overlap unproven | No |
| W300 P2 | POST | f.BVt.USER_SUMMARIES (U not obtained) | `—` | { channel_ids: e } | web: module 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L109`; Path not recovered; overlap unproven | No |
| W301 P2 | DELETE | f.BVt.CHANNEL_SUMMARY(e.channelId, e.id) (U not obtained) | `—` | `—` | web: module 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L129`; Path not recovered; overlap unproven | No |
| W302 P2 | GET | /users/@me/affinities/channels (U not obtained) | `—` | `—` | web: module 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L164`; Path not recovered; overlap unproven | No |
| W303 P1 | GET | /channels/${e} | `—` | `—` | web: module 353202: `../web/modules/web.7313b47fcaa51471/353202.js#L48`; U; D-memory: channel | No |
| W304 P2 | POST | u.Rsh.THREADS_BULK (U not obtained) | `—` | { thread_ids: n } | web: module 353202: `../web/modules/web.7313b47fcaa51471/353202.js#L85`; Path not recovered; overlap unproven | No |
| W305 P1 | PATCH | /channels/${e} | `—` | t | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L31`; U; D-memory: channel | No PATCH; create_thread/join/leave do not replace this |
| W306 P2 | POST | S.Rsh.THREAD_MEMBER(e.id) (U not obtained) | { location: t } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L105`; Path not recovered; overlap unproven | No |
| W307 P2 | POST | S.Rsh.THREAD_MEMBER(e.id, t) (U not obtained) | { location: n } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L123`; Path not recovered; overlap unproven | No |
| W308 P2 | DELETE | S.Rsh.THREAD_MEMBER(e.id) (U not obtained) | { location: t } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L140`; Path not recovered; overlap unproven | No |
| W309 P2 | DELETE | S.Rsh.THREAD_MEMBER(e, t) (U not obtained) | { location: n } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L147`; Path not recovered; overlap unproven | No |
| W310 P1 | PATCH | /channels/${e} | `—` | { auto_archive_duration: t } | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L153`; U; D-memory: channel | No PATCH; create_thread/join/leave do not replace this |
| W311 P1 | PATCH | /channels/${e} | `—` | i | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L172`; U; D-memory: channel | No PATCH; create_thread/join/leave do not replace this |
| W312 P1 | PATCH | /channels/${e} | `—` | { flags: e.flags & ~N.lx.PINNED } | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L185`; U; D-memory: channel | No PATCH; create_thread/join/leave do not replace this |
| W313 P1 | PATCH | /channels/${e} | `—` | { flags: t.flags \| N.lx.PINNED } | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L196`; U; D-memory: channel | No PATCH; create_thread/join/leave do not replace this |
| W314 P2 | PATCH | /channels/${e}/thread-members/@me/settings | `—` | t | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L218`; U; D-memory: channel | No |
| W315 P2 | GET | /channels/${e}/threads/search | { archived: !0, sort_by: "last_message_time", sort_order: "desc", limit: 25, tag: s.size > 0 ? Array.from(s).join(",") : void 0, tag_setting: l, offset: o, } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L239`; U; D-memory: channel | No |
| W316 P2 | GET | /channels/${e}/threads/search | { name: n, tag: o, tag_setting: l } | `—` | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L303`; U; D-memory: channel | No |
| W317 P2 | POST | S.Rsh.AI_SUMMARIZE_THREAD(e.id) (U not obtained) | `—` | { ephemeral: t ?? !0 } | web: module 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L324`; Path not recovered; overlap unproven | No |
| W318 P3 | PUT | /tutorial/indicators/${e} | `—` | `—` | web: module 787541: `../web/modules/web.7313b47fcaa51471/787541.js#L15`; U; Candidate; Phoenix area map exists, contract not established | No |
| W319 P3 | POST | /tutorial/indicators/suppress | `—` | `—` | web: module 787541: `../web/modules/web.7313b47fcaa51471/787541.js#L22`; U; Candidate; Phoenix area map exists, contract not established | No |
| W320 P2 | GET | /users/@me/affinities/v2/users | `—` | `—` | web: module 404885: `../web/modules/web.7313b47fcaa51471/404885.js#L16`; U; Candidate; Phoenix area map exists, contract not established | No |
| W323 P3 | PUT | /users/@me/widgets | `—` | { widgets: n } | web: module 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L23`; U; D-memory: user | No |
| W324 P3 | POST | /users/@me/widgets/clips/upload | `—` | { file_size: e.size } | web: module 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L48`; U; Candidate; Phoenix area map exists, contract not established | No |
| W325 P3 | PUT | r (U not obtained) | `—` | e | web: module 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L55`; Path not recovered; overlap unproven | No |
| W326 P3 | GET | /users/@me/widgets/suggested-games | `—` | `—` | web: module 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L71`; U; Candidate; Phoenix area map exists, contract not established | No |
| W327 P1 | PATCH | /users/@me/guilds/${e}/settings | `—` | t | web: module 931260: `../web/modules/web.7313b47fcaa51471/931260.js#L20`; U; D-memory: user | No |
| W328 P1 | PATCH | /users/@me/guilds/settings | `—` | { guilds: e } | web: module 931260: `../web/modules/web.7313b47fcaa51471/931260.js#L50`; U; D-memory: user | No |
| W329 P3 | GET | /users/@me/video-filters/assets | `—` | `—` | web: module 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L33`; U; Candidate; Phoenix area map exists, contract not established | No |
| W330 P3 | POST | /users/@me/video-filters/assets | `—` | { type: t, asset: e, last_used: n?.toISOString() } | web: module 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L41`; U; Candidate; Phoenix area map exists, contract not established | No |
| W331 P3 | DELETE | /users/@me/video-filters/assets/${e} | `—` | `—` | web: module 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L55`; U; Candidate; Phoenix area map exists, contract not established | No |
| W332 P3 | POST | /users/@me/video-filters/assets/${e}/last-used | `—` | `—` | web: module 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L71`; U; Candidate; Phoenix area map exists, contract not established | No |
| W339 P3 | GET | /guilds/${e}/welcome-screen | `—` | `—` | web: module 225315: `../web/modules/web.7313b47fcaa51471/225315.js#L13`; U; D-memory: guild | No |
| W340 P3 | PATCH | /guilds/${e}/welcome-screen | `—` | { description: t.description, welcome_channels: t.channels, enabled: t.enabled } | web: module 225315: `../web/modules/web.7313b47fcaa51471/225315.js#L39`; U; D-memory: guild | No |
| W341 P1 | POST | /channels/${e}/call/ring | `—` | { recipients: e } | web: module 470710: `../web/modules/web.7313b47fcaa51471/470710.js#L94`; U; D-memory: other | No |
| W342 P3 | GET | `https://api.twitch.tv/helix${e}` (U not obtained) | t | `—` | web: module 794383: `../web/modules/web.7313b47fcaa51471/794383.js#L25`; Path not recovered; overlap unproven | No |
| W343 P3 | GET | https://www.googleapis.com/youtube/v3/liveBroadcasts (U not obtained) | { part: "id,snippet", broadcastStatus: "active", broadcastType: "all" } | `—` | web: module 794383: `../web/modules/web.7313b47fcaa51471/794383.js#L93`; Path not recovered; overlap unproven | No |
| W344 P3 | GET | /users/@me/affinities/guilds | `—` | `—` | web: module 504047: `../web/modules/web.7313b47fcaa51471/504047.js#L37`; U; Candidate; Phoenix area map exists, contract not established | No |
| W345 P1 | POST | /channels/${e}/typing | `—` | `—` | web: module 741961: `../web/modules/web.7313b47fcaa51471/741961.js#L114`; U; D-memory: channel | Has trigger_typing (methods.rs:274) |


## Phoenix matrix: checked safe fragments

The count below is the number of occurrences of the exact fragment throughout `phx.strings`, **not the number of routes**. Fragments were checked with targeted text searches; the concatenated context is not used to reconstruct the schema. F is only a thematic association, not a proven call to this particular endpoint.

| Area | S: exact fragment | Occurrences | F: candidate files |
|---|---|---|---|
| Channels | /channels/ | 106 | threads.rs |
| Threads | /thread-members | 3 | threads.rs |
| Thread search | /threads/search | 1 | search.rs threads.rs |
| Pins | /messages/pins | 2 | guild_admin.rs |
| Scheduled messages | /users/@me/scheduled-messages | 4 | scheduled_messages.rs |
| Saved messages | /users/@me/saved-messages | 3 | saved_messages.rs |
| Mentions | /users/@me/mentions | 2 | read_states.rs |
| Notification settings | /users/@me/notification-settings | 3 | settings.rs push.rs |
| Guild leave/settings | /users/@me/guilds | 9 | guild_admin.rs settings.rs |
| Call | /call/ring | 1 | calls.rs |
| Voice status | /voice-status | 1 | calls.rs |
| Emoji | /top-emojis | 1 | expressions.rs |
| Member search | /members-search | 1 | moderation.rs |
| Friends | /friend-suggestions | 2 | relationships.rs |
| Relationships | /relationships | 13 | relationships.rs |
| Bulk ACK | /read-states/ack-bulk | 1 | read_states.rs |


## Differences between web and Phoenix: established and unproven findings

- **Thread-member:** W306–W309: POST/DELETE symbol THREAD_MEMBER with query `location`. A safe U was not extracted: the path expression is more complex than the accepted filter allows. D-cache gives PUT/DELETE `/channels/{c}/thread-members/@me`, and the core follows D. Phoenix P proves only the settings path, not join/leave. Therefore POST vs PUT is an observed difference between the web and D/core, **not a proven Phoenix bug or proven equality of the paths**.
- **Thread member settings:** W314 PATCH + U `/channels/${e}/thread-members/@me/settings`; Phoenix P `0x165dfe82` matches the path format. The Phoenix method and body are unknown; W body `t` has not been recovered. This is the only exact priority match of U with P settings; it does not confirm the body schema.
- **Channel:** GET W303, DELETE W015 and PATCH W014/W127/W305/W310–W313 use the same U `/channels/${e}`. Phoenix `0x165df229` confirms the same general format, but not the operation. One function does not establish that Phoenix supports all three methods. The web PATCH contains many optional fields; the Phoenix serializer has not been recovered.
- **Joining/creating a thread:** Phoenix P has creation paths with/without a message; the corresponding POSTs are absent from the 348. This does not mean that the feature is absent from the entire web client. The core supports both according to D-cache.
- **Leaving a guild:** W218 DELETE U `/users/@me/guilds/${e}` with `{lurking: !0}`. This is a special lurker call; it does not make `lurking=true` mandatory for a regular leave operation. S `/users/@me/guilds` does not prove the Phoenix body.
- **Pins:** presence in the separate U catalog does not count as W. The 348 contain no message list/pin/unpin operations. PATCH flags `PINNED` in module 7909 changes a thread flag, not a message pin. S `/messages/pins` does not prove the method/current response; the old `/pins` and new `/messages/pins` cannot be declared interchangeable.
- **Reactions:** 0 call sites in the 348, despite the implemented core methods and S `/reactions`. D-cache uses `reaction_type` in DELETE; no difference with Phoenix has been established.
- **History/reply/friends/profile/invite/bulk ack:** the corresponding regular methods are absent from the 348, even if they are useful to a chat client or U/S or F is present. These are independent B candidates, not W overlap. GET friend-suggestions does not equal GET relationships; PATCH ME does not equal GET user profile; GUILD_VANITY_URL does not equal accept invite.
- **Saved/scheduled messages:** U and S confirm path families, W confirms methods and bodies. Neither F saved_messages.rs=1 nor F scheduled_messages.rs=2 justifies treating 4 and 5 Phoenix contracts, respectively, as recovered. An empty body and spreads in W do not confirm that fields are mandatory on the server.
- **Notifications:** W327 calls USER_GUILD_SETTINGS with argument `o.ME`, so the specific observed address is `/users/@me/guilds/@me/settings` (private channel settings), not a proven call for an arbitrary guild. W328 has bulk body `{guilds:e}`; the nested Phoenix schema is unknown.
- **Search:** message search in a guild/DM is supported by the core and D-cache, but only thread search (W315/W316) is visible in the 348, with `archived`, `sort_by`, `sort_order`, `limit`, `tag`, `tag_setting`, `offset` or `name`. Its query cannot be transferred to search_messages.
- **Multipart/cloud upload:** W219 refresh URLs does not equal POST attachment descriptors or upload bytes. Direct core multipart according to D-cache remains unconfirmed for a user account; the Phoenix body is unknown.

## Part B candidates for agreement: 23 operations

This is a proposal for the main session based on the refined set: it contains 23 operations when the three pins operations, two invite operations and four relationships operations are counted separately. Implementation and its statuses were not carried out. Candidates marked “no W” intentionally go beyond the confirmed overlap, relying on the task and D-memory; before coding, exact schemas must be fixed in tests and limitations noted. The HTTP methods below are not attributed to Phoenix. Bulk settings, modification of the current member and thread-member settings remain in research table A but are excluded from this B set in favor of `user get`.

| No. | Method | Candidate path | Benefit/limitation | Basis |
|---|---|---|---|---|
| 1 | GET | /channels/{c}/messages | before/after/around, limit; extend the existing history | no W; D-memory message |
| 2 | POST | /channels/{c}/messages | message_reference; extend send_message | no W; D-memory message |
| 3 | GET | /channels/{c}/messages/pins | list pins; the current response schema requires care | no W; S, D-memory |
| 4 | PUT | /channels/{c}/messages/pins/{m} | pin | no W; D-memory |
| 5 | DELETE | /channels/{c}/messages/pins/{m} | unpin | no W; D-memory |
| 6 | GET | /channels/{c} | load/refresh a channel | W303; U; P general channel |
| 7 | POST | /guilds/{g}/channels | create a channel | no W; D-memory channel |
| 8 | PATCH | /channels/{c} | name/topic and partial parameters | W014; U; P general channel |
| 9 | DELETE | /channels/{c} | close a DM/delete a channel as permitted | W015; U; P general channel |
| 10 | DELETE | /users/@me/guilds/{g} | leave a guild without forcing lurking | W218; U; D-memory |
| 11 | GET | /invites/{code} | view an invite | no W; D-memory invite |
| 12 | POST | /invites/{code} | join via an invite | no W; D-memory invite; functional body only |
| 13 | GET | /users/{u}/profile | conversation partner’s profile | no W; D-memory user |
| 14 | GET | /guilds/{g}/members/{u} | server member | no W; D-memory guild |
| 15 | GET | /guilds/{g}/members | member pagination | no W; D-memory, user account availability unchecked |
| 16 | GET | /users/@me/relationships | friends/blocks list | no W; F relationships, D-memory user |
| 17 | POST | /users/@me/relationships | request by username | no W; D-memory user |
| 18 | PUT | /users/@me/relationships/{u} | accept/create a relationship by ID | no W; D-memory user |
| 19 | DELETE | /users/@me/relationships/{u} | remove/reject | no W; D-memory user |
| 20 | PATCH | /users/@me/guilds/{g}/settings | mute and channel overrides | W327 only g=@me; U; D-memory |
| 21 | GET | /guilds/{g}/emojis | server emoji list | no W: TOP_EMOJIS does not equal GUILD_EMOJIS |
| 22 | POST | /read-states/ack-bulk | read state batch | no W; S; D-memory read-state |
| 23 | GET | /users/{u} | basic User, separate from the extended profile | no W; F users.rs; D-memory user |

### Candidate functional contracts and source limitations

All schemas below are **D-memory**, not extracted Phoenix bodies or the contents of absent W. Web-specific W bodies are reproduced verbatim above. For optional parameters, `?` denotes the chosen minimal contract; an absent field must not be replaced with `null`. For new pins, invites and relationships, current server validity has not been established without network access. If necessary, the main session can reduce the set while retaining the source designations.

| No. | Candidate query | Candidate JSON body | Phoenix: what can be asserted |
|---|---|---|---|
| 1 | `limit?: 1..100`, one of `before?/after?/around?: snowflake` | `—` | S `/messages` is a general fragment; the exact method/list-query is not established |
| 2 | `—` | `content`, `message_reference: {message_id, channel_id?, guild_id?, fail_if_not_exists?}`, `allowed_mentions?` | S `/messages`; the reply schema is not established; W264 contains message_reference only for a **scheduled** POST |
| 3 | `before?: ISO8601 timestamp`, `limit?` (exact limits require confirmation) | `—` | S `/messages/pins`; neither GET nor the `{items,has_more}` format was recovered from Phoenix; legacy `/pins` may have a different response |
| 4 | `—` | `—` | S `/messages/pins`; PUT from D memory; no association of F with this method |
| 5 | `—` | `—` | S `/messages/pins`; DELETE from D memory; no association of F with this method |
| 6 | `—` | `—` | P `/channels/{}`: 0x165df229; GET is not proven by the binary; W303 proves web GET |
| 7 | `—` | `name`, `type?`, `topic?`, `parent_id?`, `permission_overwrites?` and other allowed fields separately | Thematic F guild_admin.rs; no recovered creation schema |
| 8 | `—` | partial `name?`, `topic?`, `parent_id?`, `position?`, `rate_limit_per_user?`, standard voice/thread fields according to channel type | P general channel; W014 proves a large set of web fields; Phoenix body unknown |
| 9 | `—` | `—` | P general channel, but Phoenix DELETE is unproven; W015 proves web DELETE |
| 10 | `—` | `{}` or `lurking?: bool` only when that semantics is needed | S `/users/@me/guilds`; W218 proves only `{lurking:true}` in a specific flow |
| 11 | `with_counts?`, `with_expiration?`, `guild_scheduled_event_id?` | `—` | F invites.rs: 3 functions, methods and schemas not recovered |
| 12 | `—` | Minimal `{}`; `session_id?` only if functionally necessary and separately justified | F invites.rs; anti-automation and similar contexts skipped; successful joining with a token alone unchecked |
| 13 | `guild_id?`, `with_mutual_guilds?`, `with_mutual_friends_count?` | `—` | F users.rs: 3 functions; these do not equal three proven endpoints; do not attribute profile to these functions without an association |
| 14 | `—` | `—` | F moderation.rs/guild_admin.rs are thematic; exact GET member not established |
| 15 | `limit?`, `after?: snowflake` | `—` | F moderation.rs/guild_admin.rs; list availability for a user client not established; POST `/members-search` W162 is a different operation |
| 16 | `—` | `—` | S `/relationships`, F relationships.rs: 5 functions; GET/body not recovered |
| 17 | `—` | `username: string`, `discriminator?` for a legacy name (modern username omits it); do not guess whether legacy discriminator is mandatory | S `/relationships`, F relationships.rs; W130 friend-suggestions does not prove request friend |
| 18 | `—` | `{}` to accept an incoming request; `type?` has separate semantics, do not force block/request | S `/relationships`, F relationships.rs; methods/bodies not recovered |
| 19 | `—` | `—` | S `/relationships`, F relationships.rs; DELETE not separately confirmed |
| 20 | `—` | `muted?`, `mute_config?`, `message_notifications?`, `channel_overrides?: { [channel_id]: {muted?,mute_config?,message_notifications?} }` | S `/users/@me/guilds`; W327 has body variable `t`, the nested structure is **from D-memory**, not W. For DMs, use `@me` instead of g |
| 21 | `—` | `—` | F expressions.rs: 6 functions; S `/top-emojis` confirms a different endpoint, not list guild emojis |
| 22 | `—` | `{read_states: [{channel_id, message_id, read_state_type?}]}`; additional fields only after separate confirmation | Exact S `/read-states/ack-bulk`; F read_states.rs: 2 functions; the local report recovers token/last_viewed/flags fields of another function, association with bulk unproven |
| 23 | `—` | `—` | F users.rs, without proven association with a specific GET user; the core’s `current_user` GET `/users/@me` does not replace this method |

**Presence of set B in the 348:** Nos. 6, 8, 9, 10 are definitely present. No. 20 is present only for `g=@me` (W327); an arbitrary guild and nested `channel_overrides` are not proven by this W. **Nos. 1–5, 7, 11–19, 21–23 are absent.** That is 18 entirely absent operations, 4 exact matches and 1 partially represented operation. The existing `messages(limit)` and `send_message(content)` are visible in the core, but not in sample W. In this report, the presence of U/S/F is not used to compensate for the absence of W.


## Appendix: complete ledger of 348 calls

For prohibited rows, only the number and “skipped” are retained: neither the symbol nor query/body is repeated. In allowed rows, `D` means memory, `P` an established format, `F/S` only indirect confirmation of an area/fragment, `?` an unknown contract. Details of allowed rows are in the main table above.

| ID (TSV line = ID+1) | Area | Symbol / decision |
|---|---|---|
| W001 | Skipped | skipped |
| W002 | Skipped | skipped |
| W003 | Skipped | skipped |
| W004 | Skipped | skipped |
| W005 | Skipped | skipped |
| W006 | Skipped | skipped |
| W007 | Skipped | skipped |
| W008 | Skipped | skipped |
| W009 | Skipped | skipped |
| W010 | Skipped | skipped |
| W011 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W012 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W013 | Members and roles | GUILD_MEMBER_NICK; D-memory: guild |
| W014 | Channels | CHANNEL; D-memory: channel |
| W015 | Channels | CHANNEL; D-memory: channel |
| W016 | Channels | UPDATE_VOICE_CHANNEL_STATUS; D-memory: other |
| W017 | Channels | CHANNEL_LINKED_LOBBY; Candidate; Phoenix area map exists, contract not established |
| W018 | Skipped | skipped |
| W019 | Skipped | skipped |
| W020 | Skipped | skipped |
| W021 | Skipped | skipped |
| W022 | Skipped | skipped |
| W023 | Skipped | skipped |
| W024 | Skipped | skipped |
| W025 | Skipped | skipped |
| W026 | Skipped | skipped |
| W027 | Skipped | skipped |
| W028 | Skipped | skipped |
| W029 | Messages | MENTIONS; D-memory: message |
| W030 | Messages | MENTIONS_MESSAGE_ID; D-memory: message |
| W031 | Notifications and mute | ACCOUNT_NOTIFICATION_SETTINGS; D-memory: other |
| W032 | Skipped | skipped |
| W033 | Profiles | ME; D-memory: user |
| W034 | Skipped | skipped |
| W035 | Skipped | skipped |
| W036 | Other | GUILD_WEBHOOKS; D-memory: guild |
| W037 | Other | CHANNEL_WEBHOOKS; D-memory: other |
| W038 | Other | CHANNEL_WEBHOOKS; D-memory: other |
| W039 | Other | WEBHOOK; Path not recovered; overlap unproven |
| W040 | Other | WEBHOOK; Path not recovered; overlap unproven |
| W041 | Skipped | skipped |
| W042 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W043 | Skipped | skipped |
| W044 | Skipped | skipped |
| W045 | Skipped | skipped |
| W046 | Skipped | skipped |
| W047 | Skipped | skipped |
| W048 | Skipped | skipped |
| W049 | Skipped | skipped |
| W050 | Skipped | skipped |
| W051 | Skipped | skipped |
| W052 | Skipped | skipped |
| W053 | Other | INTERACTIONS; Path not recovered; overlap unproven |
| W054 | Skipped | skipped |
| W055 | Skipped | skipped |
| W056 | Skipped | skipped |
| W057 | Skipped | skipped |
| W058 | Skipped | skipped |
| W059 | Skipped | skipped |
| W060 | Skipped | skipped |
| W061 | Skipped | skipped |
| W062 | Skipped | skipped |
| W063 | Skipped | skipped |
| W064 | Skipped | skipped |
| W065 | Skipped | skipped |
| W066 | Skipped | skipped |
| W067 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W068 | Profiles | USER_BADGES; D-memory: user |
| W069 | Profiles | USER_BADGE; D-memory: user |
| W070 | Profiles | USER_BADGE; D-memory: user |
| W071 | Profiles | USER_BADGE_ACK; Candidate; Phoenix area map exists, contract not established |
| W072 | Skipped | skipped |
| W073 | Skipped | skipped |
| W074 | Skipped | skipped |
| W075 | Skipped | skipped |
| W076 | Skipped | skipped |
| W077 | Skipped | skipped |
| W078 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W079 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W080 | Skipped | skipped |
| W081 | Skipped | skipped |
| W082 | Skipped | skipped |
| W083 | Other | CLIPS_MODULE_ASSETS; Path not recovered; overlap unproven |
| W084 | Other | CLIPS_AUTOCLIPS_GAME_CAPABILITIES; Path not recovered; overlap unproven |
| W085 | Skipped | skipped |
| W086 | Skipped | skipped |
| W087 | Skipped | skipped |
| W088 | Skipped | skipped |
| W089 | Skipped | skipped |
| W090 | Skipped | skipped |
| W091 | Skipped | skipped |
| W092 | Skipped | skipped |
| W093 | Skipped | skipped |
| W094 | Skipped | skipped |
| W095 | Skipped | skipped |
| W096 | Skipped | skipped |
| W097 | Skipped | skipped |
| W098 | Skipped | skipped |
| W099 | Skipped | skipped |
| W100 | Skipped | skipped |
| W101 | Skipped | skipped |
| W102 | Skipped | skipped |
| W103 | Skipped | skipped |
| W104 | Skipped | skipped |
| W105 | Profiles | CONNECTIONS; D-memory: user |
| W106 | Skipped | skipped |
| W107 | Other | DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY; Path not recovered; overlap unproven |
| W108 | Other | MY_SPOTIFY_CONTENT_INVENTORY; Path not recovered; overlap unproven |
| W109 | Other | CONTENT_INVENTORY_OUTBOX; Path not recovered; overlap unproven |
| W110 | Other | MY_CONTENT_INVENTORY; Path not recovered; overlap unproven |
| W111 | Other | MY_CONTENT_INVENTORY_APPLICATION; Path not recovered; overlap unproven |
| W112 | Skipped | skipped |
| W113 | Notifications and mute | DM_SETTINGS_UPSELL_ACK; Candidate; Phoenix area map exists, contract not established |
| W114 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W115 | Emoji and stickers | EMOJI_PACKS; Path not recovered; overlap unproven |
| W116 | Emoji and stickers | EMOJI_SOURCE_DATA; D-memory: other |
| W117 | Emoji and stickers | TOP_EMOJIS_FOR_GUILD; D-memory: other |
| W118 | Skipped | skipped |
| W119 | Skipped | skipped |
| W120 | Skipped | skipped |
| W121 | Skipped | skipped |
| W122 | Skipped | skipped |
| W123 | Skipped | skipped |
| W124 | Threads | FORUM_TAGS; D-memory: channel |
| W125 | Threads | FORUM_TAG; D-memory: channel |
| W126 | Threads | FORUM_TAG; D-memory: channel |
| W127 | Threads | CHANNEL; D-memory: channel |
| W128 | Threads | FORUM_POSTS; Candidate; Phoenix area map exists, contract not established |
| W129 | Skipped | skipped |
| W130 | Friends and relationships | FRIEND_SUGGESTIONS; D-memory: other |
| W131 | Friends and relationships | FRIEND_SUGGESTION; D-memory: other |
| W132 | Other | GAMES; Candidate; Phoenix area map exists, contract not established |
| W133 | Other | GAMES_AUTOCOMPLETE; Candidate; Phoenix area map exists, contract not established |
| W134 | Skipped | skipped |
| W135 | Skipped | skipped |
| W136 | Skipped | skipped |
| W137 | Skipped | skipped |
| W138 | Skipped | skipped |
| W139 | Skipped | skipped |
| W140 | Skipped | skipped |
| W141 | Guilds | GUILD_DISCOVERY; Path not recovered; overlap unproven |
| W142 | Guilds | GUILD_DISCOVERY; Path not recovered; overlap unproven |
| W143 | Guilds | GUILD_BASIC; D-memory: guild |
| W144 | Guilds | GUILD_AUTOMOD_VALIDATE_RULE; Candidate; Phoenix area map exists, contract not established |
| W145 | Guilds | GUILD_AUTOMOD_RULES; Candidate; Phoenix area map exists, contract not established |
| W146 | Guilds | GUILD_AUTOMOD_RULE; Candidate; Phoenix area map exists, contract not established |
| W147 | Guilds | GUILD_AUTOMOD_RULE; Candidate; Phoenix area map exists, contract not established |
| W148 | Guilds | GUILD_AUTOMOD_RULES; Candidate; Phoenix area map exists, contract not established |
| W149 | Guilds | GUILD_AUTOMOD_ALERT_ACTION; Candidate; Phoenix area map exists, contract not established |
| W150 | Guilds | GUILD_AUTOMOD_CLEAR_MENTION_RAID; Candidate; Phoenix area map exists, contract not established |
| W151 | Members and roles | SET_GUILD_MEMBER; D-memory: guild |
| W152 | Members and roles | SET_GUILD_MEMBER; D-memory: guild |
| W153 | Guilds | GUILD_JOIN_REQUESTS; Path not recovered; overlap unproven |
| W154 | Guilds | GUILD_JOIN_REQUESTS_FOR_USER; Path not recovered; overlap unproven |
| W155 | Guilds | GUILD_JOIN_REQUEST_ACK; Path not recovered; overlap unproven |
| W156 | Guilds | GUILD_MEMBER_REQUEST_TO_JOIN; Path not recovered; overlap unproven |
| W157 | Guilds | GUILD_JOIN_REQUEST; Path not recovered; overlap unproven |
| W158 | Guilds | GUILD_MEMBER_REQUEST_TO_JOIN; Path not recovered; overlap unproven |
| W159 | Guilds | USER_JOIN_REQUEST_GUILDS; Path not recovered; overlap unproven |
| W160 | Guilds | JOIN_REQUEST; Path not recovered; overlap unproven |
| W161 | Guilds | JOIN_REQUEST_INTERVIEW; Path not recovered; overlap unproven |
| W162 | Members and roles | GUILD_MEMBER_SEARCH; Candidate; Phoenix area map exists, contract not established |
| W163 | Skipped | skipped |
| W164 | Skipped | skipped |
| W165 | Skipped | skipped |
| W166 | Skipped | skipped |
| W167 | Skipped | skipped |
| W168 | Skipped | skipped |
| W169 | Skipped | skipped |
| W170 | Skipped | skipped |
| W171 | Skipped | skipped |
| W172 | Skipped | skipped |
| W173 | Skipped | skipped |
| W174 | Skipped | skipped |
| W175 | Skipped | skipped |
| W176 | Skipped | skipped |
| W177 | Skipped | skipped |
| W178 | Skipped | skipped |
| W179 | Skipped | skipped |
| W180 | Voice/calls | GUILD_ROOM_UPDATE; Candidate; Phoenix area map exists, contract not established |
| W181 | Voice/calls | GUILD_ROOM_OBJECT_UPDATE; Candidate; Phoenix area map exists, contract not established |
| W182 | Voice/calls | GUILD_ROOM_OBJECT_CREATE; Candidate; Phoenix area map exists, contract not established |
| W183 | Voice/calls | GUILD_ROOM_OBJECT_DELETE; Candidate; Phoenix area map exists, contract not established |
| W184 | Voice/calls | GUILD_ROOM; Candidate; Phoenix area map exists, contract not established |
| W185 | Voice/calls | GUILD_ROOM_CONNECT; Candidate; Phoenix area map exists, contract not established |
| W186 | Guilds | GUILD_EVENT; D-memory: guild |
| W187 | Guilds | GUILD_EVENT; D-memory: guild |
| W188 | Guilds | GUILD_EVENT; D-memory: guild |
| W189 | Guilds | GUILD_EVENTS_FOR_GUILD; D-memory: guild |
| W190 | Guilds | GUILD_EVENT; D-memory: guild |
| W191 | Guilds | GUILD_EVENT; D-memory: guild |
| W192 | Guilds | USER_GUILD_EVENTS; Candidate; Phoenix area map exists, contract not established |
| W193 | Guilds | USER_GUILD_EVENT; Path not recovered; overlap unproven |
| W194 | Guilds | USER_GUILD_EVENT; Path not recovered; overlap unproven |
| W195 | Guilds | GUILD_EVENT_USERS; Path not recovered; overlap unproven |
| W196 | Guilds | GUILD_EVENT_EXCEPTIONS; Candidate; Phoenix area map exists, contract not established |
| W197 | Guilds | GUILD_EVENT_EXCEPTION; Candidate; Phoenix area map exists, contract not established |
| W198 | Guilds | GUILD_EVENT_EXCEPTION; Candidate; Phoenix area map exists, contract not established |
| W199 | Members and roles | GUILD_ROLE_MEMBER_COUNTS; D-memory: guild |
| W200 | Members and roles | GUILD_ROLE_MEMBER_IDS; D-memory: guild |
| W201 | Guilds | GUILD_WIDGET; D-memory: guild |
| W202 | Guilds | GUILD_INTEGRATIONS; D-memory: guild |
| W203 | Invites | GUILD_VANITY_URL; D-memory: guild |
| W204 | Invites | GUILD_VANITY_URL; D-memory: guild |
| W205 | Profiles | USER_SET_GUILD_IDENTITY; D-memory: user |
| W206 | Skipped | skipped |
| W207 | Other | GRAVITY_TOPIC_GUILDS; Path not recovered; overlap unproven |
| W208 | Other | GRAVITY_ITEMS_DEHYDRATED; Candidate; Phoenix area map exists, contract not established |
| W209 | Other | GRAVITY_ITEMS_DEHYDRATED; Candidate; Phoenix area map exists, contract not established |
| W210 | Other | GRAVITY_JOIN_GUILD; Candidate; Phoenix area map exists, contract not established |
| W211 | Other | GRAVITY_ITEMS_HYDRATE; Path not recovered; overlap unproven |
| W212 | Other | GRAVITY_ITEMS_HYDRATE; Path not recovered; overlap unproven |
| W213 | Other | GRAVITY_CUSTOM_SCORES; Path not recovered; overlap unproven |
| W214 | Other | GRAVITY_RECOMMENDED_GUILDS; Path not recovered; overlap unproven |
| W215 | Other | GRAVITY_ATTACHMENTS; Candidate; Phoenix area map exists, contract not established |
| W216 | Messages | MESSAGE_INTERACTION_DATA; Candidate; Phoenix area map exists, contract not established |
| W217 | Other | INTERACTIONS; Path not recovered; overlap unproven |
| W218 | Guilds | GUILD_LEAVE; D-memory: guild |
| W219 | Messages | ATTACHMENTS_REFRESH_URLS; D-memory: message |
| W220 | Skipped | skipped |
| W221 | Skipped | skipped |
| W222 | Skipped | skipped |
| W223 | Skipped | skipped |
| W224 | Skipped | skipped |
| W225 | Skipped | skipped |
| W226 | Skipped | skipped |
| W227 | Skipped | skipped |
| W228 | Skipped | skipped |
| W229 | Skipped | skipped |
| W230 | Skipped | skipped |
| W231 | Skipped | skipped |
| W232 | Skipped | skipped |
| W233 | Skipped | skipped |
| W234 | Skipped | skipped |
| W235 | Skipped | skipped |
| W236 | Skipped | skipped |
| W237 | Skipped | skipped |
| W238 | Skipped | skipped |
| W239 | Skipped | skipped |
| W240 | Skipped | skipped |
| W241 | Skipped | skipped |
| W242 | Skipped | skipped |
| W243 | Skipped | skipped |
| W244 | Skipped | skipped |
| W245 | Skipped | skipped |
| W246 | Skipped | skipped |
| W247 | Skipped | skipped |
| W248 | Skipped | skipped |
| W249 | Skipped | skipped |
| W250 | Skipped | skipped |
| W251 | Skipped | skipped |
| W252 | Skipped | skipped |
| W253 | Skipped | skipped |
| W254 | Skipped | skipped |
| W255 | Skipped | skipped |
| W256 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W257 | Messages | GET_SAVED_MESSAGES; D-memory: message |
| W258 | Messages | GET_BOOKMARKS; D-memory: message |
| W259 | Messages | DELETE_SAVED_MESSAGE; D-memory: message |
| W260 | Messages | PUT_SAVED_MESSAGE; D-memory: message |
| W261 | Messages | SCHEDULED_MESSAGE; D-memory: message |
| W262 | Messages | SCHEDULED_MESSAGE_SEND; D-memory: message |
| W263 | Messages | SCHEDULED_MESSAGE; D-memory: message |
| W264 | Messages | SCHEDULED_MESSAGES; D-memory: message |
| W265 | Messages | SCHEDULED_MESSAGES; D-memory: message |
| W266 | Skipped | skipped |
| W267 | Skipped | skipped |
| W268 | Skipped | skipped |
| W269 | Skipped | skipped |
| W270 | Skipped | skipped |
| W271 | Skipped | skipped |
| W272 | Skipped | skipped |
| W273 | Skipped | skipped |
| W274 | Skipped | skipped |
| W275 | Skipped | skipped |
| W276 | Skipped | skipped |
| W277 | Skipped | skipped |
| W278 | Voice/calls | TOP_SOUNDBOARD_SOUNDS_FOR_GUILD; Candidate; Phoenix area map exists, contract not established |
| W279 | Skipped | skipped |
| W280 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W281 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W282 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W283 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W284 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W285 | Voice/calls | UPDATE_VOICE_STATE; Path not recovered; overlap unproven |
| W286 | Voice/calls | STAGE_INSTANCE; D-memory: other |
| W287 | Voice/calls | STAGE_INSTANCE; D-memory: other |
| W288 | Voice/calls | STAGE_INSTANCES; D-memory: other |
| W289 | Emoji and stickers | STICKER; D-memory: other |
| W290 | Emoji and stickers | GUILD_STICKER; D-memory: guild |
| W291 | Emoji and stickers | STICKER_PACKS; D-memory: other |
| W292 | Emoji and stickers | GUILD_STICKER_PACKS; D-memory: guild |
| W293 | Emoji and stickers | GUILD_STICKER_PACKS; D-memory: guild |
| W294 | Emoji and stickers | GUILD_STICKER; D-memory: guild |
| W295 | Skipped | skipped |
| W296 | Skipped | skipped |
| W297 | Skipped | skipped |
| W298 | Messages | CHANNEL_SUMMARIES; Path not recovered; overlap unproven |
| W299 | Messages | CHANNEL_SUMMARY; Path not recovered; overlap unproven |
| W300 | Messages | USER_SUMMARIES; Path not recovered; overlap unproven |
| W301 | Messages | CHANNEL_SUMMARY; Path not recovered; overlap unproven |
| W302 | Messages | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W303 | Threads | CHANNEL; D-memory: channel |
| W304 | Threads | THREADS_BULK; Path not recovered; overlap unproven |
| W305 | Threads | CHANNEL; D-memory: channel |
| W306 | Threads | THREAD_MEMBER; Path not recovered; overlap unproven |
| W307 | Threads | THREAD_MEMBER; Path not recovered; overlap unproven |
| W308 | Threads | THREAD_MEMBER; Path not recovered; overlap unproven |
| W309 | Threads | THREAD_MEMBER; Path not recovered; overlap unproven |
| W310 | Threads | CHANNEL; D-memory: channel |
| W311 | Threads | CHANNEL; D-memory: channel |
| W312 | Threads | CHANNEL; D-memory: channel |
| W313 | Threads | CHANNEL; D-memory: channel |
| W314 | Threads | THREAD_MEMBER_SETTINGS; D-memory: channel |
| W315 | Threads | THREAD_SEARCH; D-memory: channel |
| W316 | Threads | THREAD_SEARCH; D-memory: channel |
| W317 | Threads | AI_SUMMARIZE_THREAD; Path not recovered; overlap unproven |
| W318 | Settings | TUTORIAL_INDICATOR; Candidate; Phoenix area map exists, contract not established |
| W319 | Settings | TUTORIAL_INDICATORS_SUPPRESS; Candidate; Phoenix area map exists, contract not established |
| W320 | Friends and relationships | USER_AFFINITIES_V2; Candidate; Phoenix area map exists, contract not established |
| W321 | Skipped | skipped |
| W322 | Skipped | skipped |
| W323 | Profiles | USER_PROFILE_WIDGETS; D-memory: user |
| W324 | Profiles | USER_PROFILE_WIDGET_CLIP_UPLOAD; Candidate; Phoenix area map exists, contract not established |
| W325 | Profiles | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W326 | Profiles | USER_PROFILE_SUGGESTED_GAMES; Candidate; Phoenix area map exists, contract not established |
| W327 | Notifications and mute | USER_GUILD_SETTINGS; D-memory: user |
| W328 | Notifications and mute | USER_GUILD_SETTINGS_BULK; D-memory: user |
| W329 | Voice/calls | VIDEO_FILTER_ASSETS; Candidate; Phoenix area map exists, contract not established |
| W330 | Voice/calls | VIDEO_FILTER_ASSETS; Candidate; Phoenix area map exists, contract not established |
| W331 | Voice/calls | VIDEO_FILTER_ASSET; Candidate; Phoenix area map exists, contract not established |
| W332 | Voice/calls | VIDEO_FILTER_ASSET_LAST_USED; Candidate; Phoenix area map exists, contract not established |
| W333 | Skipped | skipped |
| W334 | Skipped | skipped |
| W335 | Skipped | skipped |
| W336 | Skipped | skipped |
| W337 | Skipped | skipped |
| W338 | Skipped | skipped |
| W339 | Guilds | GUILD_WELCOME_SCREEN; D-memory: guild |
| W340 | Guilds | GUILD_WELCOME_SCREEN; D-memory: guild |
| W341 | Voice/calls | CALL_RING; D-memory: other |
| W342 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W343 | Other | dynamic/external URL; ?; Path not recovered; overlap unproven |
| W344 | Guilds | GUILD_AFFINITIES; Candidate; Phoenix area map exists, contract not established |
| W345 | Messages | TYPING; D-memory: channel |
| W346 | Skipped | skipped |
| W347 | Skipped | skipped |
| W348 | Skipped | skipped |


## Appendix: Phoenix arithmetic by file

The distribution is mutually exclusive, totaling 108 files / 413 records. Excluded areas have only a “skipped” marker. The address list of allowed functions comes directly from `functions.tsv`, not from function names, which the map does not contain.

| Area | F file | Function records |
|---|---|---|
| Messages | attachments.rs | 6 |
| Messages | greet.rs | 1 |
| Messages | conversations.rs | 3 |
| Messages | polls.rs | 1 |
| Messages | saved_messages.rs | 1 |
| Messages | scheduled_messages.rs | 2 |
| Messages | summaries.rs | 2 |
| Channels | channel_following.rs | 2 |
| Guilds | guild_admin.rs | 19 |
| Guilds | discovery.rs | 6 |
| Guilds | guild_directory.rs | 3 |
| Guilds | guild_templates.rs | 4 |
| Guilds | onboarding.rs | 14 |
| Guilds | scheduled_events.rs | 2 |
| Guilds | guild_profile.rs | 2 |
| Members and roles | moderation.rs | 11 |
| DMs and groups | group_dms.rs | 6 |
| DMs and groups | message_requests.rs | 2 |
| Friends and relationships | relationships.rs | 5 |
| Profiles | users.rs | 3 |
| Profiles | badges.rs | 4 |
| Profiles | connections.rs | 4 |
| Invites | invites.rs | 3 |
| Emoji and stickers | expressions.rs | 6 |
| Notifications and mute | push.rs | 4 |
| Read states | read_states.rs | 2 |
| Voice/calls | calls.rs | 5 |
| Voice/calls | stage.rs | 6 |
| Voice/calls | rtc_latency.rs | 1 |
| Voice/calls | soundboard.rs | 4 |
| Voice/calls | voice_hangout.rs | 4 |
| Voice/calls | streams.rs | 1 |
| Voice/calls | video_filters.rs | 2 |
| Voice/calls | guild_space.rs | 1 |
| Search | search.rs | 3 |
| Threads | threads.rs | 4 |
| Threads | forums.rs | 3 |
| Settings | settings.rs | 2 |
| Other | account.rs | 17 |
| Other | activities.rs | 11 |
| Other | ai.rs | 5 |
| Other | app_channels.rs | 1 |
| Other | clip_feedback.rs | 1 |
| Other | clips.rs | 1 |
| Other | content_inventory.rs | 1 |
| Other | dismissible_content.rs | 1 |
| Other | dispatch.rs | 4 |
| Other | external_streaming.rs | 1 |
| Other | family_center.rs | 9 |
| Other | feedback_reports.rs | 2 |
| Other | game_organizations.rs | 2 |
| Other | game_servers.rs | 1 |
| Other | games.rs | 4 |
| Other | gifs.rs | 1 |
| Other | intelligence.rs | 2 |
| Other | interactions.rs | 1 |
| Other | library.rs | 1 |
| Other | networking.rs | 1 |
| Other | reporting.rs | 6 |
| Other | rich_presence.rs | 2 |
| Other | safety_alerts.rs | 3 |
| Other | spotify.rs | 2 |
| Other | student_hub.rs | 1 |
| Other | webhooks.rs | 2 |
| Other | wishlist.rs | 6 |


Excluded F: 170 records / 43 files, **skipped**.


## Sources and reproducibility

- Web TSV: `../web/docs/rest-calls.tsv`, [primary catalog](../web/rest-routes.md).
- `phoenix-audit/re/functions.tsv`, `phoenix-audit/phx.strings`, [local Phoenix HTTP report](../protocol/http-routes.md). P addresses: 0x165df3e7, 0x165e003b, 0x165dfe82, 0x165df229; Ghidra was not used in this session.
- [methods.rs](../../../crates/http/src/methods.rs), [client.rs](../../../crates/http/src/client.rs), [README](../../../README.md). The snapshot has 14 public async methods in methods.rs; create_thread and search_messages each select two paths. Another 5 REST methods are in client.rs: current_user, guilds, channels, messages, send_message.
- D-cache: https://docs.discord.food/resources/channel, https://docs.discord.food/resources/message, https://docs.discord.food/topics/read-state, https://docs.discord.food/topics/cloud-uploads, https://docs.discord.food/reference#uploading-files. D-memory: additionally https://docs.discord.food/resources/user, https://docs.discord.food/resources/guild, https://docs.discord.food/resources/invite.
- Checked only as text; no network access, live Discord, Phoenix/Electron, JS or Cargo was run. User data and ~/.config/discord were not read. Core code was not changed; no commits. Part A temporary extracts are removed from `/tmp/opencode/dc-core3/` before the report is handed over; the source materials are retained.

After the main session corrected the exclusions: W001–W348 each occur exactly once in the complete ledger; 174 records are “skipped”, 174 allowed; area row totals are 348 W / 413 F / 108 F files / 4 P; 23 numbered B operations. This checks completeness of accounting, not server behavior.

SHA-256 of the original snapshot:

| File | SHA-256 |
|---|---|
| `rest-calls.tsv` | `6acac9aacd99c7328acf65207749227a8d10e6270da542863f668530be9699c8` |
| `functions.tsv` | `ab352ec7a9f8ab4b89be238049c9db9a475176fab23316e90f7b1f0c58354576` |
| methods.rs before B | `665d9c5d18c2af517561e2dff76014d01623daee72735fe1aee01e2e6112850c` |

## Part B: 23 selected and implemented operations

The basic chat client cycle was selected: retrieve history and reply, manage a channel,
join/leave a server, view the conversation partner and members, handle friendship,
pins, read states and notifications. This takes priority over expanding service subsystems.
Nos. 1 and 2 extend existing method+path contracts; Nos. 3–23 are new to the core.
The full web channel PATCH schema is not claimed to be implemented: a small
typed subset is supported; the remaining fields are still gaps.

| No. in A | dc-http API | Implemented contract and rationale |
|---|---|---|
| 1 | message_history | GET history; limit 1–100, at most one of before/after/around. Needed for scrolling; the old messages is retained. |
| 2 | reply_message | POST content + message_reference {message_id,channel_id}, allowed_mentions {replied_user}. Needed for replies with mention control. |
| 3 | list_pins | GET current /messages/pins; limit 1–50, before ISO8601; response {items:[{pinned_at,message}],has_more}. Not legacy Message[]. |
| 4 | pin_message | PUT /messages/pins/{m}, no body, empty successful response. |
| 5 | unpin_message | DELETE /messages/pins/{m}, no body, empty successful response. |
| 6 | channel | GET /channels/{c}, Channel. Covers W303. |
| 7 | create_guild_channel | POST name/type/topic?/parent_id?/rate_limit_per_user?; 0/4/5, name 1–100, topic up to 1024, slowmode up to 21600. |
| 8 | edit_channel | PATCH name?/topic?/parent_id?/rate_limit_per_user?; topic/parent distinguish absence from null. W014 is partial; thread flags/tags/archive are not implemented. |
| 9 | delete_channel | DELETE /channels/{c}, Channel response; covers W015. |
| 10 | leave_guild | DELETE /users/@me/guilds/{g}, {}. Regular leave; the special {lurking:true} from W218 is not forced. |
| 11 | invite | GET /invites/{code}, no query, Invite; code is encoded as one segment. |
| 12 | accept_invite | POST /invites/{code}, {}, Invite. Minimal functional contract, additional flows not implemented. |
| 13 | user_profile | GET /users/{u}/profile, guild_id?; UserProfile with partial ProfileDetails/GuildMember. |
| 14 | guild_member | GET /guilds/{g}/members/{u}, GuildMember. |
| 15 | guild_members | GET /guilds/{g}/members, limit 1–1000, after?; GuildMember array. Availability for a user account unchecked. |
| 16 | relationships | GET /users/@me/relationships, Relationship[] preserving numeric type. |
| 17 | request_friend | POST username, discriminator?; modern name without discriminator, legacy with it. |
| 18 | accept_friend | PUT /users/@me/relationships/{u}, {}. Accepts an incoming request, without forcing type. |
| 19 | remove_relationship | DELETE /users/@me/relationships/{u}, no body; removal/rejection. |
| 20 | update_guild_settings | PATCH /users/@me/guilds/{g or @me}/settings; muted?/message_notifications?/mute_config?/channel_overrides map. In the response, overrides is an array. W327 is covered, overrides schema from D-memory. |
| 21 | guild_emojis | GET /guilds/{g}/emojis, GuildEmoji[]; needed for emoji selection. |
| 22 | bulk_ack | POST /read-states/ack-bulk, {read_states:[{channel_id,message_id,read_state_type}]}; empty successful response. An empty array is rejected. |
| 23 | user | GET /users/{u}, User; brief information separate from the profile. |

All these contracts are checked with loopback tests, not a real server. The sources
remain as listed in A: having implementation B does not strengthen the W/Phoenix evidence.
The pins limits (1–50), page schema and friend acceptance with {} were chosen from D-memory,
without reading the network. Compatibility with a specific server version is not established.

Gateway: added RELATIONSHIP_ADD/UPDATE/REMOVE, GUILD_MEMBER_ADD/UPDATE/REMOVE,
GUILD_EMOJIS_UPDATE, CHANNEL_PINS_UPDATE, MESSAGE_ACK, USER_GUILD_SETTINGS_UPDATE.
State updates relationship/member/emoji/settings/read-state indexes, the channel pins
timestamp and pinned from MESSAGE_UPDATE. Partial data does not replace
absent fields with default values; joined_at distinguishes absence from null.
READY accepts arrays and objects with entries; a new READY clears the indexes.
The read_state_type value is preserved; the read_states cache is restricted to CHANNEL (0),
and other event types do not change the channel’s read state. REST responses
are not imported into the cache automatically. An unknown member/relationship requires
an initial snapshot or ADD; UPDATE does not create an invented complete object.

The other allowed A routes remain unimplemented, in particular
saved/scheduled/mentions, thread settings/search/tags, roles, extended channel
fields, voice transport, bulk settings and notifications beyond the selected subset.
Prohibited areas are marked “skipped”; they are not part of the expansion plan.
