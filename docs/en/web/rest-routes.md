# Web client REST routes

Static call catalog; no requests were executed. Mixed modules containing excluded functions are skipped entirely. The shared URL reference (module 652215) is excluded; therefore `Rsh.NAME(args)` is the exact expression from the calling module, **not a recovered HTTP path**. Substituting an assumed path from public documentation would be unsupported. `—` means that the key is absent from this call object, not that the server prohibits the parameter. A body variable requires reading the specified function. Server types and required fields are unknown.

Only `url`, `query`, `body` and the HTTP method are listed; auxiliary identification and observation fields are not extracted. Full catalog without Markdown escaping: `rest-calls.tsv`.

## Messages, reactions, attachments

| Method | Path / URL symbol (see limitation) | Query | Body | Source |
|---|---|---|---|---|
| DELETE | a.Rsh.MENTIONS_MESSAGE_ID(e) | `—` | `—` | module 378939 (`../modules/web.7313b47fcaa51471/378939.js`):60 |
| PATCH | r.Rsh.EXPLICIT_MEDIA_SCAN_MESSAGES(e) | `—` | { message_ids: t } | module 135598 (`../modules/web.7313b47fcaa51471/135598.js`):17 |
| PATCH | r.Rsh.EXPLICIT_MEDIA_SCAN_MULTI_CHANNEL_MESSAGES | `—` | { messages: t } | module 135598 (`../modules/web.7313b47fcaa51471/135598.js`):25 |
| GET | g.Rsh.GRAVITY_ATTACHMENTS | `—` | `—` | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):443 |
| GET | a.Rsh.MESSAGE_INTERACTION_DATA(e, t) | `—` | `—` | module 706727 (`../modules/web.7313b47fcaa51471/706727.js`):21 |
| POST | d.Rsh.ATTACHMENTS_REFRESH_URLS | `—` | { attachment_urls: [e] } | module 679164 (`../modules/web.7313b47fcaa51471/679164.js`):68 |
| GET | l.Rsh.GET_SAVED_MESSAGES | { bookmark_ids: !0 } | `—` | module 216623 (`../modules/web.7313b47fcaa51471/216623.js`):20 |
| DELETE | l.Rsh.DELETE_SAVED_MESSAGE(e.channelId, e.messageId) | `—` | `—` | module 216623 (`../modules/web.7313b47fcaa51471/216623.js`):91 |
| PUT | l.Rsh.PUT_SAVED_MESSAGE(e.channelId, e.messageId) | `—` | { due_at: e.dueAt, source: e.source } | module 216623 (`../modules/web.7313b47fcaa51471/216623.js`):99 |
| PATCH | l.Rsh.SCHEDULED_MESSAGE(t) | `—` | { scheduled_timestamp: n, content: e, flags: c } | module 151282 (`../modules/web.7313b47fcaa51471/151282.js`):21 |
| POST | l.Rsh.SCHEDULED_MESSAGE_SEND(e) | `—` | `—` | module 151282 (`../modules/web.7313b47fcaa51471/151282.js`):46 |
| DELETE | l.Rsh.SCHEDULED_MESSAGE(e) | `—` | `—` | module 151282 (`../modules/web.7313b47fcaa51471/151282.js`):64 |
| POST | l.Rsh.SCHEDULED_MESSAGES | `—` | { channel_id: t, content: i.content, scheduled_timestamp: n, flags: i.flags, message_reference: i.message_reference, allowed_mentions: i.allowed_mentions, sticker_ids: i.sticker_ids, poll: i.poll, attachments: i.attachments ?? [], } | module 151282 (`../modules/web.7313b47fcaa51471/151282.js`):83 |
| GET | l.Rsh.SCHEDULED_MESSAGES | `—` | `—` | module 151282 (`../modules/web.7313b47fcaa51471/151282.js`):120 |
| POST | o.Rsh.USER_PROFILE_WIDGET_CLIP_UPLOAD | `—` | { file_size: e.size } | module 958805 (`../modules/web.7313b47fcaa51471/958805.js`):48 |
| POST | u.Rsh.TYPING(t) | `—` | `—` | module 741961 (`../modules/web.7313b47fcaa51471/741961.js`):114 |

## Channels, DMs and threads

| Method | Path / URL symbol (see limitation) | Query | Body | Source |
|---|---|---|---|---|
| PATCH | d.Rsh.CHANNEL(e) | `—` | { name: n, type: o, position: c, topic: u, bitrate: _, user_limit: E, nsfw: A, flags: f, permission_overwrites: h, rate_limit_per_user: I, default_thread_rate_limit_per_user: p, default_auto_archive_duration: m, template: g, rtc_region: S, video_quality_mode: N, auto_archive_duration: C, locked: O, invitable: R, default_reaction_emoji: null != T ? { emoji_id: T?.emojiId, emoji_name: T?.emojiName } : null === T ? null : void 0, available_tags: y?.map((e) => ({ id: e.id, name: e.name, emoji_id: e.emojiId, emoji_name: e.emojiName, moderated: e.moderated, })), default_sort_order: L, default_forum_layout: b, default_tag_setting: D, icon_emoji: null != v ? { id: v.id, name: v.name } : null === v ? null : void 0, theme_color: P, application_id: M, } | module 435183 (`../modules/web.7313b47fcaa51471/435183.js`):111 |
| DELETE | d.Rsh.CHANNEL(e) | `—` | `—` | module 435183 (`../modules/web.7313b47fcaa51471/435183.js`):166 |
| PUT | d.Rsh.UPDATE_VOICE_CHANNEL_STATUS(e) | `—` | { status: t } | module 435183 (`../modules/web.7313b47fcaa51471/435183.js`):188 |
| DELETE | d.Rsh.CHANNEL_LINKED_LOBBY(e) | `—` | `—` | module 435183 (`../modules/web.7313b47fcaa51471/435183.js`):195 |
| GET | o.Rsh.CHANNEL_WEBHOOKS(t) | `—` | `—` | module 824953 (`../modules/web.7313b47fcaa51471/824953.js`):34 |
| POST | o.Rsh.CHANNEL_WEBHOOKS(t) | `—` | { name: n } | module 824953 (`../modules/web.7313b47fcaa51471/824953.js`):51 |
| GET | `${location.protocol}//${location.host}/assets/version.${window.GLOBAL_ENV.RELEASE_CHANNEL}.json` | { _: (Date.now() / 1e3 / 60 / 5) \| 0 } | `—` | module 578152 (`../modules/web.7313b47fcaa51471/578152.js`):348 |
| POST | u.Rsh.USER_BADGE_ACK(e) | `—` | `—` | module 682618 (`../modules/web.7313b47fcaa51471/682618.js`):141 |
| GET | P.Rsh.CONJURE_APPLICATION_CHANNELS(e) | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):404 |
| POST | r.Rsh.CONNECTIONS_CALLBACK(e) | `—` | { ...t, insecure: n, friend_sync: r.txh.has(e) } | module 306677 (`../modules/web.7313b47fcaa51471/306677.js`):11 |
| POST | u.Rsh.DM_SETTINGS_UPSELL_ACK(e) | `—` | `—` | module 959702 (`../modules/web.7313b47fcaa51471/959702.js`):35 |
| GET | c.Rsh.EMOJI_PACKS | `—` | `—` | module 156880 (`../modules/web.7313b47fcaa51471/156880.js`):21 |
| PATCH | u.Rsh.CHANNEL(e) | `—` | { applied_tags: t } | module 919577 (`../modules/web.7313b47fcaa51471/919577.js`):62 |
| POST | _.Rsh.GUILD_JOIN_REQUEST_ACK(e, t) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):76 |
| GET | o.Rsh.OAUTH2_AUTHORIZE_WEBHOOK_CHANNELS | { guild_id: e } | `—` | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):14 |
| POST | s.Rsh.CHANNEL_SAFETY_WARNINGS_ACK(e) | `—` | { warning_ids: t } | module 544231 (`../modules/web.7313b47fcaa51471/544231.js`):41 |
| POST | a.Rsh.CHANNEL_BLOCKED_USER_WARNING_ACK(e) | `—` | `—` | module 105600 (`../modules/web.7313b47fcaa51471/105600.js`):13 |
| GET | I.Rsh.STICKER_PACKS | { locale: e } | `—` | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):55 |
| GET | I.Rsh.GUILD_STICKER_PACKS(e) | `—` | `—` | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):63 |
| POST | I.Rsh.GUILD_STICKER_PACKS(t) | `—` | "web" === e.platform ? e.body : void 0 | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):76 |
| GET | f.BVt.CHANNEL_SUMMARIES(e) | `—` | `—` | module 863922 (`../modules/web.7313b47fcaa51471/863922.js`):23 |
| GET | f.BVt.CHANNEL_SUMMARY(e, t) | `—` | `—` | module 863922 (`../modules/web.7313b47fcaa51471/863922.js`):55 |
| DELETE | f.BVt.CHANNEL_SUMMARY(e.channelId, e.id) | `—` | `—` | module 863922 (`../modules/web.7313b47fcaa51471/863922.js`):129 |
| GET | u.Rsh.CHANNEL(e) | `—` | `—` | module 353202 (`../modules/web.7313b47fcaa51471/353202.js`):48 |
| POST | u.Rsh.THREADS_BULK | `—` | { thread_ids: n } | module 353202 (`../modules/web.7313b47fcaa51471/353202.js`):85 |
| PATCH | S.Rsh.CHANNEL(e.id) | `—` | t | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):31 |
| POST | S.Rsh.THREAD_MEMBER(e.id) | { location: t } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):105 |
| POST | S.Rsh.THREAD_MEMBER(e.id, t) | { location: n } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):123 |
| DELETE | S.Rsh.THREAD_MEMBER(e.id) | { location: t } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):140 |
| DELETE | S.Rsh.THREAD_MEMBER(e, t) | { location: n } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):147 |
| PATCH | S.Rsh.CHANNEL(e.id) | `—` | { auto_archive_duration: t } | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):153 |
| PATCH | S.Rsh.CHANNEL(e.id) | `—` | i | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):172 |
| PATCH | S.Rsh.CHANNEL(e.id) | `—` | { flags: e.flags & ~N.lx.PINNED } | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):185 |
| PATCH | S.Rsh.CHANNEL(t.id) | `—` | { flags: t.flags \| N.lx.PINNED } | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):196 |
| PATCH | S.Rsh.THREAD_MEMBER_SETTINGS(e.id) | `—` | t | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):218 |
| GET | S.Rsh.THREAD_SEARCH(n) | { archived: !0, sort_by: "last_message_time", sort_order: "desc", limit: 25, tag: s.size > 0 ? Array.from(s).join(",") : void 0, tag_setting: l, offset: o, } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):239 |
| GET | S.Rsh.THREAD_SEARCH(t) | { name: n, tag: o, tag_setting: l } | `—` | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):303 |
| POST | S.Rsh.AI_SUMMARIZE_THREAD(e.id) | `—` | { ephemeral: t ?? !0 } | module 7909 (`../modules/web.7313b47fcaa51471/7909.js`):324 |
| POST | l.Rsh.ORB_USER_CHALLENGES_UNREAD_STATE_ACK | `—` | `—` | module 12510 (`../modules/web.7313b47fcaa51471/12510.js`):48 |
| GET | l.Rsh.ORB_USER_CHALLENGES_UNREAD_STATE | `—` | `—` | module 12510 (`../modules/web.7313b47fcaa51471/12510.js`):62 |

## Guilds and members

| Method | Path / URL symbol (see limitation) | Query | Body | Source |
|---|---|---|---|---|
| GET | c.Rsh.APPLIED_GUILD_BOOSTS_FOR_GUILD(e) | t ? { include_ended: !0 } : void 0 | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):50 |
| GET | c.Rsh.USER_APPLIED_GUILD_BOOSTS | { paused: e } | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):65 |
| GET | c.Rsh.USER_GUILD_BOOST_SLOTS | `—` | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):77 |
| PUT | c.Rsh.APPLIED_GUILD_BOOSTS_FOR_GUILD(e) | `—` | { user_premium_guild_subscription_slot_ids: t, disable_powerup_auto_apply: n } | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):90 |
| DELETE | c.Rsh.APPLIED_GUILD_BOOST(e, t) | `—` | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):106 |
| POST | c.Rsh.USER_GUILD_BOOST_SLOT_CANCEL(e) | `—` | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):119 |
| POST | c.Rsh.USER_GUILD_BOOST_SLOT_UNCANCEL(e) | `—` | `—` | module 559201 (`../modules/web.7313b47fcaa51471/559201.js`):128 |
| PATCH | a.Rsh.GUILD_MEMBER_NICK(e, n) | `—` | { nick: l } | module 715943 (`../modules/web.7313b47fcaa51471/715943.js`):9 |
| GET | o.Rsh.GUILD_WEBHOOKS(e) | `—` | `—` | module 824953 (`../modules/web.7313b47fcaa51471/824953.js`):18 |
| PUT | E.Rsh.APPLICATION_BOT_GUILD_COMMAND_PERMISSIONS(e, t, n) | `—` | { permissions: i } | module 721768 (`../modules/web.7313b47fcaa51471/721768.js`):111 |
| GET | d.Rsh.GUILD_APPLICATIONS(e) | { ...n, include_team: t } | `—` | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):276 |
| GET | d.Rsh.GUILD_EMBEDDED_APPLICATIONS(e) | { channel_id: n, surface: t } | `—` | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):286 |
| GET | d.Rsh.EMOJI_SOURCE_DATA(e) | `—` | `—` | module 624793 (`../modules/web.7313b47fcaa51471/624793.js`):15 |
| GET | s.Rsh.TOP_EMOJIS_FOR_GUILD(e) | `—` | `—` | module 451731 (`../modules/web.7313b47fcaa51471/451731.js`):14 |
| GET | g.Rsh.INTEGRATION_APPLICATION_IDS_FOR_MY_GUILDS | `—` | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):320 |
| GET | _.Rsh.GUILD_DISCOVERY | r.As({ offset: 0, limit: a.FEATURED_DEFAULT_LIMIT }) | `—` | module 808097 (`../modules/web.7313b47fcaa51471/808097.js`):37 |
| GET | _.Rsh.GUILD_DISCOVERY | r.As({ categories: [t] }) | `—` | module 808097 (`../modules/web.7313b47fcaa51471/808097.js`):68 |
| GET | l.Rsh.GUILD_BASIC(e) | `—` | `—` | module 832286 (`../modules/web.7313b47fcaa51471/832286.js`):17 |
| POST | h.Rsh.GUILD_AUTOMOD_VALIDATE_RULE(e.guildId) | `—` | t | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):97 |
| POST | h.Rsh.GUILD_AUTOMOD_RULES(e.guildId) | `—` | t | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):111 |
| PATCH | h.Rsh.GUILD_AUTOMOD_RULE(e.guildId, e.id) | `—` | t | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):124 |
| DELETE | h.Rsh.GUILD_AUTOMOD_RULE(t, e) | `—` | `—` | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):134 |
| GET | h.Rsh.GUILD_AUTOMOD_RULES(e) | `—` | `—` | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):139 |
| POST | h.Rsh.GUILD_AUTOMOD_ALERT_ACTION(t.guild_id) | `—` | { message_id: e, channel_id: t.id, alert_action_type: n } | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):144 |
| POST | h.Rsh.GUILD_AUTOMOD_CLEAR_MENTION_RAID(e) | `—` | `—` | module 179832 (`../modules/web.7313b47fcaa51471/179832.js`):159 |
| PATCH | l.Rsh.SET_GUILD_MEMBER(e) | `—` | f | module 159001 (`../modules/web.7313b47fcaa51471/159001.js`):38 |
| PATCH | l.Rsh.SET_GUILD_MEMBER(e) | `—` | t | module 445077 (`../modules/web.7313b47fcaa51471/445077.js`):23 |
| GET | _.Rsh.GUILD_JOIN_REQUESTS(t) | { status: n, limit: l, before: a, after: s } | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):32 |
| GET | _.Rsh.GUILD_JOIN_REQUESTS_FOR_USER(e, t) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):59 |
| DELETE | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):87 |
| PATCH | _.Rsh.GUILD_JOIN_REQUEST(e, n) | `—` | { action: s, rejection_reason: l } | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):103 |
| POST | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):125 |
| GET | _.Rsh.USER_JOIN_REQUEST_GUILDS | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):138 |
| POST | o.Rsh.GUILD_MEMBER_SEARCH(t) | `—` | n | module 300649 (`../modules/web.7313b47fcaa51471/300649.js`):20 |
| POST | d.Rsh.MEMBER_SAFETY_SUPPLEMENTAL(e) | `—` | { user_ids: i } | module 11541 (`../modules/web.7313b47fcaa51471/11541.js`):103 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_TRIALS(e) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):14 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTING_TRIAL(e, t) | `—` | n | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):26 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t) | `—` | { ...l, price_tier: s } | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):40 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_TRIAL_ELIGIBILITY(e, t, n) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):53 |
| GET | a.Rsh.SUBSCRIPTION_PLAN_GUILD_ROLE_GROUP_LISTING(e) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):65 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTING_ARCHIVE(e, t, n) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):77 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e, t) | { include_draft_listings: n.includeDraftListings, include_archived_listings: n.includeArchivedListings, } | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):90 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e) | `—` | t | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):119 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTIONS_SETTINGS(e) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):131 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t, n) | `—` | { ...o, price_tier: l } | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):155 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTIONS_SETTINGS(e) | `—` | t | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):168 |
| DELETE | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t, n) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):180 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e) | n | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):196 |
| GET | a.Rsh.GUILD_WEB_PAGE(e) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):208 |
| POST | h.Rsh.GUILD_ROOM_UPDATE(e, t) | `—` | n | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):56 |
| POST | h.Rsh.GUILD_ROOM_OBJECT_UPDATE(e, t, n) | `—` | i | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):130 |
| POST | h.Rsh.GUILD_ROOM_OBJECT_CREATE(e, t) | `—` | n | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):151 |
| DELETE | h.Rsh.GUILD_ROOM_OBJECT_DELETE(e, t, n) | `—` | i | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):164 |
| GET | h.Rsh.GUILD_ROOM(e, t) | `—` | `—` | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):174 |
| POST | h.Rsh.GUILD_ROOM_CONNECT(e, t) | `—` | { position: u, seat: _ } | module 303227 (`../modules/web.7313b47fcaa51471/303227.js`):207 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | `—` | { status: f.XG.ACTIVE } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):23 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | `—` | { status: f.XG.COMPLETED } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):29 |
| PATCH | h.Rsh.GUILD_EVENT(n, e) | `—` | l | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):53 |
| POST | h.Rsh.GUILD_EVENTS_FOR_GUILD(t) | `—` | n | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):72 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | `—` | { status: f.XG.CANCELED } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):133 |
| DELETE | h.Rsh.GUILD_EVENT(t, e) | `—` | `—` | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):139 |
| GET | h.Rsh.USER_GUILD_EVENTS | { guild_ids: [e] } | `—` | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):141 |
| PUT | h.Rsh.USER_GUILD_EVENT(n, e, t) | `—` | { response: a } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):164 |
| DELETE | h.Rsh.USER_GUILD_EVENT(n, e, t) | `—` | `—` | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):198 |
| GET | h.Rsh.GUILD_EVENT_USERS(n, e, t) | { limit: a, with_member: !0 } | `—` | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):234 |
| POST | h.Rsh.GUILD_EVENT_EXCEPTIONS(t, n) | `—` | { original_scheduled_start_time: r, scheduled_start_time: a, scheduled_end_time: s, is_canceled: l, } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):257 |
| PATCH | h.Rsh.GUILD_EVENT_EXCEPTION(t, n, r) | `—` | { scheduled_start_time: a, scheduled_end_time: s, is_canceled: l } | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):270 |
| DELETE | h.Rsh.GUILD_EVENT_EXCEPTION(e, t, n) | `—` | `—` | module 496092 (`../modules/web.7313b47fcaa51471/496092.js`):277 |
| GET | d.Rsh.GUILD_ROLE_MEMBER_COUNTS(e) | `—` | `—` | module 545868 (`../modules/web.7313b47fcaa51471/545868.js`):21 |
| GET | d.Rsh.GUILD_ROLE_MEMBER_IDS(e, t) | `—` | `—` | module 545868 (`../modules/web.7313b47fcaa51471/545868.js`):39 |
| GET | l.Rsh.GUILD_WIDGET(e) | `—` | `—` | module 794967 (`../modules/web.7313b47fcaa51471/794967.js`):13 |
| GET | l.Rsh.GUILD_INTEGRATIONS(e) | { include_applications: !0, include_role_connections_metadata: !0 } | `—` | module 794967 (`../modules/web.7313b47fcaa51471/794967.js`):27 |
| GET | a.Rsh.GUILD_VANITY_URL(e) | `—` | `—` | module 310527 (`../modules/web.7313b47fcaa51471/310527.js`):11 |
| PATCH | a.Rsh.GUILD_VANITY_URL(e) | `—` | { code: t } | module 310527 (`../modules/web.7313b47fcaa51471/310527.js`):29 |
| PUT | s.Rsh.USER_SET_GUILD_IDENTITY | `—` | { identity_guild_id: e, identity_enabled: t } | module 933725 (`../modules/web.7313b47fcaa51471/933725.js`):13 |
| POST | g.Rsh.GRAVITY_TOPIC_GUILDS | `—` | { category_ids: e, offset: t } | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):92 |
| POST | g.Rsh.GRAVITY_JOIN_GUILD | `—` | { guild_ids: e, location: t } | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):351 |
| GET | g.Rsh.GRAVITY_RECOMMENDED_GUILDS | `—` | `—` | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):429 |
| DELETE | o.Rsh.GUILD_LEAVE(e) | `—` | { lurking: !0 } | module 854492 (`../modules/web.7313b47fcaa51471/854492.js`):18 |
| POST | c.Rsh.GUILD_POWERUP_TOGGLE(e, t) | `—` | `—` | module 533993 (`../modules/web.7313b47fcaa51471/533993.js`):227 |
| DELETE | c.Rsh.GUILD_POWERUP_TOGGLE(e, t) | `—` | `—` | module 533993 (`../modules/web.7313b47fcaa51471/533993.js`):230 |
| GET | s.Rsh.ELIGIBLE_APPLICATION_SUBSCRIPTION_GUILDS | { application_id: e, sku_id: t } | `—` | module 337095 (`../modules/web.7313b47fcaa51471/337095.js`):13 |
| GET | s.Rsh.GUILD_ENTITLEMENTS(e) | { with_sku: !0, with_application: !0 } | `—` | module 337095 (`../modules/web.7313b47fcaa51471/337095.js`):44 |
| GET | g.Rsh.TOP_SOUNDBOARD_SOUNDS_FOR_GUILD(t) | `—` | `—` | module 105415 (`../modules/web.7313b47fcaa51471/105415.js`):131 |
| GET | I.Rsh.STICKER(e) | `—` | `—` | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):34 |
| PATCH | I.Rsh.GUILD_STICKER(e, t) | `—` | n | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):41 |
| DELETE | I.Rsh.GUILD_STICKER(e.guild_id, e.id) | `—` | `—` | module 631576 (`../modules/web.7313b47fcaa51471/631576.js`):104 |
| PATCH | o.Rsh.USER_GUILD_SETTINGS(o.ME) | `—` | t | module 931260 (`../modules/web.7313b47fcaa51471/931260.js`):20 |
| PATCH | o.Rsh.USER_GUILD_SETTINGS_BULK | `—` | { guilds: e } | module 931260 (`../modules/web.7313b47fcaa51471/931260.js`):50 |
| GET | a.Rsh.GUILD_WELCOME_SCREEN(e) | `—` | `—` | module 225315 (`../modules/web.7313b47fcaa51471/225315.js`):13 |
| PATCH | a.Rsh.GUILD_WELCOME_SCREEN(e) | `—` | { description: t.description, welcome_channels: t.channels, enabled: t.enabled } | module 225315 (`../modules/web.7313b47fcaa51471/225315.js`):39 |
| GET | s.Rsh.GUILD_AFFINITIES | `—` | `—` | module 504047 (`../modules/web.7313b47fcaa51471/504047.js`):37 |

## Users, settings and connections

| Method | Path / URL symbol (see limitation) | Query | Body | Source |
|---|---|---|---|---|
| GET | a.Rsh.SETTINGS_CONSENT | `—` | `—` | module 290595 (`../modules/web.7313b47fcaa51471/290595.js`):29 |
| POST | a.Rsh.SETTINGS_CONSENT | `—` | { grant: e, revoke: t } | module 290595 (`../modules/web.7313b47fcaa51471/290595.js`):36 |
| GET | s.Rsh.ENTITLEMENTS_FOR_USER | { with_sku: t, with_application: n, entitlement_type: l, exclude_ended: a } | `—` | module 339048 (`../modules/web.7313b47fcaa51471/339048.js`):54 |
| GET | f.Rsh.USER_GIFT_CODES | { sku_id: e, subscription_plan_id: t } | `—` | module 869038 (`../modules/web.7313b47fcaa51471/869038.js`):58 |
| POST | f.Rsh.USER_GIFT_CODE_CREATE | `—` | { sku_id: e, subscription_plan_id: t, gift_style: n } | module 869038 (`../modules/web.7313b47fcaa51471/869038.js`):79 |
| DELETE | f.Rsh.USER_GIFT_CODE_REVOKE(e) | `—` | `—` | module 869038 (`../modules/web.7313b47fcaa51471/869038.js`):93 |
| POST | f.Rsh.USER_GIFT_CODE_DELIVERIES | `—` | { checkout_session_id: t, recipient_ids: e } | module 869038 (`../modules/web.7313b47fcaa51471/869038.js`):117 |
| GET | l.Rsh.USER_ACTIVITY_STATISTICS | `—` | `—` | module 661439 (`../modules/web.7313b47fcaa51471/661439.js`):17 |
| PATCH | u.Rsh.ACCOUNT_NOTIFICATION_SETTINGS | `—` | { flags: a } | module 832712 (`../modules/web.7313b47fcaa51471/832712.js`):141 |
| GET | s.Rsh.USER_ACTIVITY_METADATA(t, e.session_id, e.application_id) | `—` | `—` | module 729937 (`../modules/web.7313b47fcaa51471/729937.js`):30 |
| POST | u.Rsh.USER_HARVEST | `—` | { backends: e } | module 631670 (`../modules/web.7313b47fcaa51471/631670.js`):40 |
| GET | u.Rsh.USER_BADGES(h(e)) | `—` | `—` | module 682618 (`../modules/web.7313b47fcaa51471/682618.js`):27 |
| GET | u.Rsh.USER_BADGE(h(n), e) | `—` | `—` | module 682618 (`../modules/web.7313b47fcaa51471/682618.js`):65 |
| GET | u.Rsh.USER_BADGE(h(n), t) | { with_progress: !1 } | `—` | module 682618 (`../modules/web.7313b47fcaa51471/682618.js`):89 |
| GET | P.Rsh.CONJURE_USER_PROJECTS | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):118 |
| GET | a.Rsh.CONNECTIONS | `—` | `—` | module 888363 (`../modules/web.7313b47fcaa51471/888363.js`):11 |
| POST | I.Rsh.USER_MEANINGFULLY_ONLINE | `—` | `—` | module 486917 (`../modules/web.7313b47fcaa51471/486917.js`):69 |
| POST | _.Rsh.GET_REFERRAL_ELIGIBLE_USERS | `—` | { index: e, limit: n ?? 10, search_query: t } | module 326084 (`../modules/web.7313b47fcaa51471/326084.js`):52 |
| POST | _.Rsh.GET_REFERRAL_ELIGIBLE_USERS | `—` | { index: 0, user_ids: e } | module 326084 (`../modules/web.7313b47fcaa51471/326084.js`):67 |
| GET | _.Rsh.CONNECTION_ACCESS_TOKEN(_.fg2.SPOTIFY, e) | `—` | `—` | module 107750 (`../modules/web.7313b47fcaa51471/107750.js`):38 |
| POST | f.BVt.USER_SUMMARIES | `—` | { channel_ids: e } | module 863922 (`../modules/web.7313b47fcaa51471/863922.js`):109 |
| GET | d.Rsh.USER_AFFINITIES_V2 | `—` | `—` | module 404885 (`../modules/web.7313b47fcaa51471/404885.js`):16 |
| GET | l.Rsh.USER_APPLICATION_IDENTITIES(e) | { with_profiles: !0 } | `—` | module 201718 (`../modules/web.7313b47fcaa51471/201718.js`):12 |
| PUT | o.Rsh.USER_PROFILE_WIDGETS | `—` | { widgets: n } | module 958805 (`../modules/web.7313b47fcaa51471/958805.js`):23 |
| GET | o.Rsh.USER_PROFILE_SUGGESTED_GAMES | `—` | `—` | module 958805 (`../modules/web.7313b47fcaa51471/958805.js`):71 |
| GET | s.Rsh.VIRTUAL_CURRENCY_USER_BALANCE | `—` | `—` | module 786953 (`../modules/web.7313b47fcaa51471/786953.js`):14 |
| GET | s.Rsh.VIRTUAL_CURRENCY_USER_TOTAL_REDEEMED | `—` | `—` | module 786953 (`../modules/web.7313b47fcaa51471/786953.js`):28 |
| GET | l.Rsh.ORB_USER_CHALLENGES_LIST | `—` | `—` | module 12510 (`../modules/web.7313b47fcaa51471/12510.js`):15 |
| POST | l.Rsh.ORB_USER_CHALLENGE_CLAIM(e) | `—` | `—` | module 12510 (`../modules/web.7313b47fcaa51471/12510.js`):30 |

## Search and other areas

| Method | Path / URL symbol (see limitation) | Query | Body | Source |
|---|---|---|---|---|
| POST | _.Rsh.APPLICATION_BRANCHES | `—` | { branch_ids: e } | module 485967 (`../modules/web.7313b47fcaa51471/485967.js`):38 |
| GET | _.Rsh.OWNED_APPLICATION_BRANCHES(e) | `—` | `—` | module 485967 (`../modules/web.7313b47fcaa51471/485967.js`):55 |
| GET | u.Rsh.APPLICATION_LIVE_BUILD(t, n) | { platform: (0, d.O)(), locale: h } | `—` | module 356645 (`../modules/web.7313b47fcaa51471/356645.js`):31 |
| GET | `https://cdn.discordapp.com/changelogs/config_${e}.json?${o()}` | `—` | `—` | module 256311 (`../modules/web.7313b47fcaa51471/256311.js`):32 |
| GET | `https://cdn.discordapp.com/changelogs/${s}/${e}/${t}.json${d}` | `—` | `—` | module 256311 (`../modules/web.7313b47fcaa51471/256311.js`):44 |
| GET | s.Rsh.ENTITLEMENTS_FOR_APPLICATION(e) | { exclude_consumed: t } | `—` | module 339048 (`../modules/web.7313b47fcaa51471/339048.js`):15 |
| GET | l.Rsh.APPLICATION_BRANCH_LIST(e.id) | `—` | `—` | module 110782 (`../modules/web.7313b47fcaa51471/110782.js`):16 |
| PATCH | a.Rsh.LIBRARY_APPLICATION_BRANCH(e, t) | `—` | { flags: n } | module 59636 (`../modules/web.7313b47fcaa51471/59636.js`):18 |
| GET | a.Rsh.MENTIONS | { before: t, limit: n, guild_id: s, roles: l, everyone: o, feature: d } | `—` | module 378939 (`../modules/web.7313b47fcaa51471/378939.js`):37 |
| PATCH | u.Rsh.ME | `—` | e | module 631670 (`../modules/web.7313b47fcaa51471/631670.js`):17 |
| POST | n | `—` | { password: e } | module 631670 (`../modules/web.7313b47fcaa51471/631670.js`):59 |
| DELETE | o.Rsh.WEBHOOK(t) | `—` | `—` | module 824953 (`../modules/web.7313b47fcaa51471/824953.js`):83 |
| PATCH | o.Rsh.WEBHOOK(t) | `—` | n | module 824953 (`../modules/web.7313b47fcaa51471/824953.js`):89 |
| POST | l.Rsh.GIFT_CODE_REDEEM(t) | `—` | { channel_id: u, payment_source_id: _?.id, gateway_checkout_context: await (0, s.ob)(_), } | module 75255 (`../modules/web.7313b47fcaa51471/75255.js`):14 |
| POST | `http://127.0.0.1:${this.port}/rpc?v=${c.dL4}` | `—` | { cmd: e, args: t, evt: n, nonce: (0, l.A)() } | module 129014 (`../modules/web.7313b47fcaa51471/129014.js`):99 |
| POST | d.Rsh.APPLICATION_PROXY_TICKET(e) | `—` | u | module 730602 (`../modules/web.7313b47fcaa51471/730602.js`):40 |
| GET | s.Rsh.APPLICATIONS_WITH_ASSETS | { with_team_applications: !0 } | `—` | module 578983 (`../modules/web.7313b47fcaa51471/578983.js`):14 |
| GET | s.Rsh.APPLICATION_MANAGED_ACTIVITY_LINK(e, n.decodedLinkId) | `—` | `—` | module 257269 (`../modules/web.7313b47fcaa51471/257269.js`):14 |
| GET | s.Rsh.APPLICATION_QUICK_ACTIVITY_LINK(e, n.decodedLinkId) | `—` | `—` | module 257269 (`../modules/web.7313b47fcaa51471/257269.js`):21 |
| POST | l.Rsh.AGE_VERIFICATION_SUSPENDED_METHODS_V2 | `—` | { token: e } | module 645769 (`../modules/web.7313b47fcaa51471/645769.js`):44 |
| GET | l.Rsh.AGE_VERIFICATION_METHODS_V2 | `—` | `—` | module 645769 (`../modules/web.7313b47fcaa51471/645769.js`):54 |
| POST | c.Rsh.AGE_VERIFICATION_SUSPENDED_MANUAL_REVIEW | `—` | { token: e } | module 277861 (`../modules/web.7313b47fcaa51471/277861.js`):38 |
| POST | c.Rsh.AGE_VERIFICATION_MANUAL_REVIEW | `—` | `—` | module 277861 (`../modules/web.7313b47fcaa51471/277861.js`):48 |
| POST | a.Rsh.AGE_VERIFICATION_RESET | `—` | `—` | module 96358 (`../modules/web.7313b47fcaa51471/96358.js`):11 |
| POST | o.Rsh.OAUTH2_ACCOUNT_LINKING_ACHIEVEMENT | `—` | { application_id: t } | module 772680 (`../modules/web.7313b47fcaa51471/772680.js`):54 |
| POST | E.Rsh.INTERACTIONS | `—` | { type: a.G.APPLICATION_COMMAND_AUTOCOMPLETE, application_id: e.applicationId, guild_id: t.guild?.id, channel_id: t.channel.id, session_id: o.default.getSessionId(), data: n, nonce: f, } | module 721768 (`../modules/web.7313b47fcaa51471/721768.js`):75 |
| GET | c.Rsh.WIDGET_CONFIGS_FEATURED | `—` | `—` | module 382483 (`../modules/web.7313b47fcaa51471/382483.js`):16 |
| GET | c.Rsh.WIDGET_CONFIGS_DEVELOPER | `—` | `—` | module 382483 (`../modules/web.7313b47fcaa51471/382483.js`):38 |
| GET | c.Rsh.APPLICATION_WIDGET_CONFIGS(e) | `—` | `—` | module 382483 (`../modules/web.7313b47fcaa51471/382483.js`):82 |
| GET | d.Rsh.APPLICATION_PUBLIC(e) | { with_guild: t } | `—` | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):38 |
| GET | d.Rsh.APPLICATIONS_PUBLIC | new URLSearchParams(n.map((e) => ["application_ids", e])).toString() | `—` | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):167 |
| POST | d.Rsh.APPLICATIONS | `—` | { name: t, type: i, guild_id: n, team_id: s } | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):259 |
| POST | d.Rsh.APPLICATION_OWNER_TRANSFER(t) | `—` | { team_id: n } | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):305 |
| GET | d.Rsh.APPLICATIONS_PUBLIC | new URLSearchParams(n.map((e) => ["application_ids", e])).toString() | `—` | module 627363 (`../modules/web.7313b47fcaa51471/627363.js`):331 |
| POST | n | `—` | { disclosures: t } | module 224750 (`../modules/web.7313b47fcaa51471/224750.js`):13 |
| GET | t | `—` | `—` | module 224750 (`../modules/web.7313b47fcaa51471/224750.js`):17 |
| POST | r.Rsh.BILLING_STRIPE_SETUP_INTENT_SECRET | `—` | `—` | module 219538 (`../modules/web.7313b47fcaa51471/219538.js`):12 |
| POST | r.Rsh.BILLING_STRIPE_SETUP_INTENT_SECRET_FOR_PAYMENT_ELEMENTS | `—` | `—` | module 219538 (`../modules/web.7313b47fcaa51471/219538.js`):23 |
| POST | (0, l.i_)("/__development/create_build_override_link") | `—` | e | module 148810 (`../modules/web.7313b47fcaa51471/148810.js`):19 |
| PUT | (0, l.i_)(o) | `—` | { overrides: e, version: l.hl } | module 148810 (`../modules/web.7313b47fcaa51471/148810.js`):35 |
| DELETE | (0, l.i_)(o) | `—` | `—` | module 148810 (`../modules/web.7313b47fcaa51471/148810.js`):48 |
| PUT | (0, l.i_)("/__development/link") | `—` | { payload: e, token: a.default.getToken(), version: l.hl } | module 148810 (`../modules/web.7313b47fcaa51471/148810.js`):53 |
| GET | r.GP(e) | `—` | `—` | module 380610 (`../modules/web.7313b47fcaa51471/380610.js`):54 |
| GET | r.GP(t) | `—` | `—` | module 380610 (`../modules/web.7313b47fcaa51471/380610.js`):84 |
| GET | f.Rsh.CHECKPOINT | `—` | `—` | module 796104 (`../modules/web.7313b47fcaa51471/796104.js`):58 |
| DELETE | f.Rsh.CHECKPOINT_RESET | `—` | `—` | module 796104 (`../modules/web.7313b47fcaa51471/796104.js`):88 |
| POST | f.Rsh.CHECKPOINT_COMPLETE | `—` | e | module 796104 (`../modules/web.7313b47fcaa51471/796104.js`):99 |
| GET | E.Rsh.CLIPS_MODULE_ASSETS | { model_set_version: "3" } | `—` | module 160759 (`../modules/web.7313b47fcaa51471/160759.js`):74 |
| GET | d.Rsh.CLIPS_AUTOCLIPS_GAME_CAPABILITIES(e) | `—` | `—` | module 564973 (`../modules/web.7313b47fcaa51471/564973.js`):21 |
| GET | x.Rsh.COLLECTIBLES_CATEGORIES_V2 | i | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):689 |
| GET | x.Rsh.COLLECTIBLES_PRODUCTS(e) | n | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):749 |
| PUT | x.Rsh.COLLECTIBLES_CLAIM | `—` | { sku_id: e } | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):788 |
| GET | x.Rsh.COLLECTIBLES_VALID_GIFT_RECIPIENT | { sku_id: t, recipient_id: e } | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):806 |
| GET | x.Rsh.COLLECTIBLES_MARKETING | n | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):822 |
| GET | x.Rsh.COLLECTIBLES_COLLECTION_SEQUENCED_OFFERS | `—` | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):836 |
| GET | x.Rsh.COLLECTIBLES_SHOP | i | `—` | module 969935 (`../modules/web.7313b47fcaa51471/969935.js`):908 |
| POST | e | `—` | t | module 382541 (`../modules/web.7313b47fcaa51471/382541.js`):10 |
| GET | P.Rsh.CONJURE_PROJECTS | { guild_id: e } | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):162 |
| GET | P.Rsh.CONJURE_PROJECT_LIMIT | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):262 |
| GET | P.Rsh.CONJURE_PROJECT(e) | null != i ? { ticket: i } : void 0 | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):285 |
| POST | P.Rsh.CONJURE_PROJECTS | `—` | { ...e, flags: e.flags ?? D.Zh.GUILD_COLLABORATION \| D.Zh.PUBLIC } | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):360 |
| PATCH | P.Rsh.CONJURE_PROJECT(e) | `—` | t | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):381 |
| DELETE | P.Rsh.CONJURE_PROJECT(e) | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):417 |
| DELETE | `${P.Rsh.CONJURE_PROJECT(e)}/server` | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):434 |
| PUT | `${P.Rsh.CONJURE_PROJECT(e)}/discord-mcp-access` | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):441 |
| PUT | `${P.Rsh.CONJURE_PROJECT(e)}/collaborator-install` | `—` | `—` | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):448 |
| PATCH | P.Rsh.CONJURE_PROJECT(e) | `—` | { approved_bot_permissions: a.TF(a.WQ(n, i), r).toString() } | module 233470 (`../modules/web.7313b47fcaa51471/233470.js`):467 |
| DELETE | l.Rsh.DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY(e.id) | `—` | `—` | module 86070 (`../modules/web.7313b47fcaa51471/86070.js`):16 |
| POST | l.Rsh.MY_SPOTIFY_CONTENT_INVENTORY | `—` | { connection_id: e, tracks: [t] } | module 86070 (`../modules/web.7313b47fcaa51471/86070.js`):33 |
| GET | l.Rsh.CONTENT_INVENTORY_OUTBOX(e) | `—` | `—` | module 86070 (`../modules/web.7313b47fcaa51471/86070.js`):46 |
| GET | l.Rsh.MY_CONTENT_INVENTORY(t) | { for_game_profile: n === s.X1.GAME_PROFILE_FEED, feature: r } | `—` | module 86070 (`../modules/web.7313b47fcaa51471/86070.js`):67 |
| PATCH | d.Rsh.MY_CONTENT_INVENTORY_APPLICATION(e) | `—` | t | module 13591 (`../modules/web.7313b47fcaa51471/13591.js`):20 |
| POST | f.Rsh.DISMISSIBLE_CONTENT_ARBITRATE | `—` | { candidates: n.map((e) => ({ content: e })) } | module 971932 (`../modules/web.7313b47fcaa51471/971932.js`):104 |
| GET | (0, a.s)(o(e)) | `—` | `—` | module 559447 (`../modules/web.7313b47fcaa51471/559447.js`):25 |
| GET | d.Rsh.APEX_EXPERIMENTS | { surface: a.Um.APP } | `—` | module 620233 (`../modules/web.7313b47fcaa51471/620233.js`):19 |
| GET | d.Rsh.APEX_EXPERIMENTS_METADATA | { surface: e } | `—` | module 620233 (`../modules/web.7313b47fcaa51471/620233.js`):43 |
| POST | r.Rsh.EXPLICIT_MEDIA_REPORT_FALSE_POSITIVE | `—` | { channel_id: e, message_id: t, attachment_ids: n, embed_ids: a } | module 135598 (`../modules/web.7313b47fcaa51471/135598.js`):10 |
| POST | r.Rsh.EXPLICIT_MEDIA_SENDER_REPORT_FALSE_POSITIVE | `—` | { channel_id: e, message_id: t, attachment_ids: n, filenames: a } | module 135598 (`../modules/web.7313b47fcaa51471/135598.js`):32 |
| POST | u.Rsh.FORUM_TAGS(t) | `—` | { name: e.name, emoji_id: e.emojiId, emoji_name: null != e.emojiId ? void 0 : e.emojiName, moderated: e.moderated, } | module 919577 (`../modules/web.7313b47fcaa51471/919577.js`):33 |
| PUT | u.Rsh.FORUM_TAG(t, e.id) | `—` | { name: e.name, emoji_id: e.emojiId, emoji_name: null == e.emojiId ? e.emojiName : void 0, moderated: e.moderated, } | module 919577 (`../modules/web.7313b47fcaa51471/919577.js`):44 |
| DELETE | u.Rsh.FORUM_TAG(e, t) | `—` | `—` | module 919577 (`../modules/web.7313b47fcaa51471/919577.js`):57 |
| POST | _.Rsh.FORUM_POSTS(e) | `—` | { thread_ids: t } | module 473503 (`../modules/web.7313b47fcaa51471/473503.js`):87 |
| POST | o.Rsh.ACTIVITY_TRACE_GRANT | `—` | `—` | module 397557 (`../modules/web.7313b47fcaa51471/397557.js`):33 |
| GET | a.Rsh.FRIEND_SUGGESTIONS | `—` | `—` | module 38910 (`../modules/web.7313b47fcaa51471/38910.js`):13 |
| DELETE | a.Rsh.FRIEND_SUGGESTION(e) | `—` | `—` | module 38910 (`../modules/web.7313b47fcaa51471/38910.js`):20 |
| GET | d.Rsh.GAMES | { game_ids: e } | `—` | module 920495 (`../modules/web.7313b47fcaa51471/920495.js`):12 |
| GET | d.Rsh.GAMES_AUTOCOMPLETE | { q: n, filter_group: t } | `—` | module 518805 (`../modules/web.7313b47fcaa51471/518805.js`):28 |
| GET | g.Rsh.APPLICATION_DIRECTORY_EMBED_APPLICATION(t) | `—` | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):54 |
| GET | g.Rsh.APPLICATION_DIRECTORY_APPLICATION(e) | { locale: u.default.locale, nocache: s } | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):101 |
| GET | g.Rsh.APPLICATION_DIRECTORY_CATEGORIES | { locale: u.default.locale } | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):123 |
| GET | g.Rsh.APPLICATION_DIRECTORY_SIMILAR(t) | { guild_id: n, page: r, locale: u.default.locale } | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):144 |
| GET | g.Rsh.APPLICATION_DIRECTORY_SEARCH | { query: t, guild_id: n, page: a, page_size: s, category_id: c, locale: u.default.locale, integration_type: _, min_user_install_command_count: E, exclude_apps_with_custom_install_url: A, exclude_non_embedded_apps: f, exclude_embedded_apps_without_primary_entry_point_app_command: h, source: p, } | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):215 |
| GET | g.Rsh.APPLICATION_DIRECTORY_COLLECTIONS | { surface: e, active_state: t, platform: (0, E.m0)() ? a.ANDROID : (0, E.un)() ? a.IOS : a.WEB, locale: u.default.locale, cache: A, } | `—` | module 503406 (`../modules/web.7313b47fcaa51471/503406.js`):286 |
| GET | _.Rsh.JOIN_REQUEST(e) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):169 |
| POST | _.Rsh.JOIN_REQUEST_INTERVIEW(e) | `—` | `—` | module 624458 (`../modules/web.7313b47fcaa51471/624458.js`):178 |
| GET | a.Rsh.PRICE_TIERS | { price_tier_type: s.L_.GUILD_ROLE_SUBSCRIPTIONS, guild_id: e } | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):106 |
| GET | a.Rsh.CREATOR_MONETIZATION_RESTRICTIONS(e) | `—` | `—` | module 695825 (`../modules/web.7313b47fcaa51471/695825.js`):141 |
| POST | d.tK | `—` | `—` | module 471865 (`../modules/web.7313b47fcaa51471/471865.js`):29 |
| GET | g.Rsh.GRAVITY_ITEMS_DEHYDRATED | d.toString() | `—` | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):225 |
| GET | g.Rsh.GRAVITY_ITEMS_DEHYDRATED | { refresh: i } | `—` | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):328 |
| POST | g.Rsh.GRAVITY_ITEMS_HYDRATE | `—` | { message_items: [{ channel_id: e, message_id: t }], activity_items: [] } | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):365 |
| POST | g.Rsh.GRAVITY_ITEMS_HYDRATE | `—` | { message_items: i, activity_items: r } | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):397 |
| GET | g.Rsh.GRAVITY_CUSTOM_SCORES | `—` | `—` | module 4106 (`../modules/web.7313b47fcaa51471/4106.js`):420 |
| POST | h.Rsh.INTERACTIONS | `—` | S | module 964363 (`../modules/web.7313b47fcaa51471/964363.js`):101 |
| GET | l.Rsh.OAUTH2_TOKENS | { application_ids: e } | `—` | module 712440 (`../modules/web.7313b47fcaa51471/712440.js`):21 |
| DELETE | l.Rsh.OAUTH2_TOKEN(e) | `—` | `—` | module 712440 (`../modules/web.7313b47fcaa51471/712440.js`):64 |
| POST | o.Rsh.OAUTH2_AUTHORIZE | { client_id: a, response_type: c, redirect_uri: u, code_challenge: _, code_challenge_method: E, scope: d.join(" "), state: A, nonce: g, } | { guild_id: h, webhook_channel_id: null != h && null != I ? I : void 0, channel_id: null == h && null != I ? I : void 0, permissions: f, authorize: i, integration_type: p, connected_account_provider: m, location_context: ((t = l.Ay.getChannelId()), (n = s.A.getBasicChannel(t)), { guild_id: n?.guild_id ?? "10000", channel_id: n?.id ?? "10000", channel_type: n?.type ?? o.rbe.UNKNOWN, }), } | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):42 |
| POST | o.Rsh.OAUTH2_DEVICE_FINISH | `—` | { user_code: e, result: t } | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):77 |
| POST | o.Rsh.OAUTH2_WHITELIST_ACCEPT | { token: e } | `—` | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):84 |
| POST | o.Rsh.OAUTH2_DEVICE_VERIFY | `—` | { user_code: e } | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):95 |
| GET | o.Rsh.OAUTH2_AUTHORIZE | { client_id: t, response_type: i, redirect_uri: a, code_challenge: s, code_challenge_method: l, scope: n.join(" "), state: d, integration_type: c, connected_account_provider: u, nonce: _, } | `—` | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):116 |
| POST | o.Rsh.OAUTH2_DEVICE_FINISH | `—` | { user_code: e, result: "two_way_link_error", error_code: t, error_source: n } | module 716965 (`../modules/web.7313b47fcaa51471/716965.js`):138 |
| GET | c.ir.VOID | `—` | `—` | module 442928 (`../modules/web.7313b47fcaa51471/442928.js`):58 |
| POST | c.ir.VOID | `—` | { sink_id: e.sinkId, quantity: e.quantity, batch_timestamp: e.batchTimestamp } | module 442928 (`../modules/web.7313b47fcaa51471/442928.js`):105 |
| GET | "/users/@me/parental-consent/warning" | `—` | `—` | module 491815 (`../modules/web.7313b47fcaa51471/491815.js`):33 |
| GET | c.Rsh.ORDER_ENTITLEMENTS(e) | `—` | `—` | module 158317 (`../modules/web.7313b47fcaa51471/158317.js`):109 |
| POST | c.Rsh.ORDER_SIGN(n) | `—` | o | module 158317 (`../modules/web.7313b47fcaa51471/158317.js`):137 |
| GET | c.Rsh.ORDER_GET(e) | `—` | `—` | module 158317 (`../modules/web.7313b47fcaa51471/158317.js`):171 |
| GET | _.Rsh.REFERRAL_OFFER_ID_RESOLVE(e) | `—` | `—` | module 326084 (`../modules/web.7313b47fcaa51471/326084.js`):91 |
| GET | _.Rsh.GET_REFERRALS_REMAINING | `—` | `—` | module 326084 (`../modules/web.7313b47fcaa51471/326084.js`):109 |
| POST | _.Rsh.CREATE_REFERRAL(i) | `—` | `—` | module 326084 (`../modules/web.7313b47fcaa51471/326084.js`):147 |
| GET | u.Rsh.BILLING_SUBSCRIPTIONS | { include_gift_expiration_context: !0, subscription_type: _.rz.PREMIUM } | `—` | module 379170 (`../modules/web.7313b47fcaa51471/379170.js`):61 |
| GET | A.Rsh.PROMOTIONS | { locale: e, platform: t } | `—` | module 597758 (`../modules/web.7313b47fcaa51471/597758.js`):20 |
| GET | A.Rsh.CLAIMED_OUTBOUND_PROMOTION_CODES | { locale: o.default.locale } | `—` | module 597758 (`../modules/web.7313b47fcaa51471/597758.js`):57 |
| GET | s.Rsh.APPLICATION_PUBLIC(e) | `—` | `—` | module 337095 (`../modules/web.7313b47fcaa51471/337095.js`):23 |
| GET | s.Rsh.APPLICATION_SUBSCRIPTION_GROUP_LISTING(e, t) | `—` | `—` | module 337095 (`../modules/web.7313b47fcaa51471/337095.js`):53 |
| GET | s.Rsh.SUBSCRIPTION_PLAN_GROUP_LISTING(e) | `—` | `—` | module 337095 (`../modules/web.7313b47fcaa51471/337095.js`):61 |
| GET | u.Rsh.EMBEDDED_SURVEY(e) | `—` | `—` | module 669700 (`../modules/web.7313b47fcaa51471/669700.js`):38 |
| POST | u.Rsh.EMBEDDED_SURVEY_RESPONSE(e) | `—` | { values_json: JSON.stringify(i) } | module 669700 (`../modules/web.7313b47fcaa51471/669700.js`):86 |
| POST | u.Rsh.EMBEDDED_SURVEY_ACTION | { force_survey_id: n, supports_native: !0, supports_nps: !0 } | l | module 669700 (`../modules/web.7313b47fcaa51471/669700.js`):105 |
| GET | o.Rsh.PROGRAM_REWARDS | `—` | `—` | module 961250 (`../modules/web.7313b47fcaa51471/961250.js`):13 |
| GET | y.Rsh.APPLICATION_RPC(e) | `—` | `—` | module 90924 (`../modules/web.7313b47fcaa51471/90924.js`):63 |
| GET | `https:${window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT}?v=${e}` | `—` | `—` | module 36851 (`../modules/web.7313b47fcaa51471/36851.js`):42 |
| GET | l.Rsh.GET_BOOKMARKS | { before: n ?? void 0, limit: 25 } | `—` | module 216623 (`../modules/web.7313b47fcaa51471/216623.js`):69 |
| POST | s.Rsh.ADD_SAFETY_WARNING(e) | `—` | { safety_warning_type: a._j.STRANGER_DANGER } | module 544231 (`../modules/web.7313b47fcaa51471/544231.js`):12 |
| POST | s.Rsh.SAFETY_WARNING_FALSE_POSITIVE(e) | `—` | `—` | module 544231 (`../modules/web.7313b47fcaa51471/544231.js`):22 |
| GET | t | i | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):36 |
| GET | t | n | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):79 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_LAUNCH_ANNOUNCEMENT | `—` | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):126 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONTS_ALL(e) | `—` | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):167 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_ANNOUNCEMENT(e) | `—` | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):191 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_CONFIG | `—` | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):251 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_BY_ID(e, t) | n | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):307 |
| POST | E.Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU_ELIGIBILITY(e, t) | `—` | `—` | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`):356 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(i) | `—` | { suppress: t, request_to_speak_timestamp: null, channel_id: e.id, ...(n ? { silent: n } : {}), } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):33 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(i, t) | `—` | { suppress: n, channel_id: e.id } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):48 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n) | `—` | { request_to_speak_timestamp: t ? new Date().toISOString() : null, channel_id: e.id, } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):70 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n, t) | `—` | { suppress: !1, request_to_speak_timestamp: new Date().toISOString(), channel_id: e.id, } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):93 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(t) | `—` | { suppress: !0, channel_id: e.id, self_video: !1, self_stream: !1 } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):114 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n, e.id) | `—` | { suppress: !0, channel_id: t.id, self_video: !1, self_stream: !1 } | module 849736 (`../modules/web.7313b47fcaa51471/849736.js`):141 |
| DELETE | r.Rsh.STAGE_INSTANCE(e) | `—` | `—` | module 602146 (`../modules/web.7313b47fcaa51471/602146.js`):10 |
| PATCH | r.Rsh.STAGE_INSTANCE(e) | `—` | { topic: t, privacy_level: n } | module 602146 (`../modules/web.7313b47fcaa51471/602146.js`):14 |
| POST | r.Rsh.STAGE_INSTANCES | `—` | { channel_id: e, topic: t, privacy_level: n, guild_scheduled_event_id: s, send_start_notification: a, } | module 602146 (`../modules/web.7313b47fcaa51471/602146.js`):23 |
| GET | E.Rsh.STOREFRONT_PROMOTIONS | { application_ids: e, ...(null != t ? { promotion_id_override: t } : {}) } | `—` | module 828596 (`../modules/web.7313b47fcaa51471/828596.js`):30 |
| GET | E.Rsh.STOREFRONT_PRICES | { ...(null != a ? { application_id: a } : { sku_ids: n }), country_code: s.A.ipCountryCode ?? void 0, ...(null != e ? { promotion_id_override: e } : {}), } | `—` | module 828596 (`../modules/web.7313b47fcaa51471/828596.js`):85 |
| POST | E.Rsh.STOREFRONT_PROMOTION_CLAIM(e) | `—` | {} | module 828596 (`../modules/web.7313b47fcaa51471/828596.js`):115 |
| GET | "/users/@me/affinities/channels" | `—` | `—` | module 863922 (`../modules/web.7313b47fcaa51471/863922.js`):164 |
| PUT | a.Rsh.TUTORIAL_INDICATOR(e) | `—` | `—` | module 787541 (`../modules/web.7313b47fcaa51471/787541.js`):15 |
| POST | a.Rsh.TUTORIAL_INDICATORS_SUPPRESS | `—` | `—` | module 787541 (`../modules/web.7313b47fcaa51471/787541.js`):22 |
| PATCH | l.Rsh.SELF_APPLICATION_IDENTITY_CONFIG(e, t) | `—` | n | module 201718 (`../modules/web.7313b47fcaa51471/201718.js`):31 |
| PUT | r | `—` | e | module 958805 (`../modules/web.7313b47fcaa51471/958805.js`):55 |
| GET | _.Rsh.VIDEO_FILTER_ASSETS | `—` | `—` | module 352430 (`../modules/web.7313b47fcaa51471/352430.js`):33 |
| POST | _.Rsh.VIDEO_FILTER_ASSETS | `—` | { type: t, asset: e, last_used: n?.toISOString() } | module 352430 (`../modules/web.7313b47fcaa51471/352430.js`):41 |
| DELETE | _.Rsh.VIDEO_FILTER_ASSET(e.id) | `—` | `—` | module 352430 (`../modules/web.7313b47fcaa51471/352430.js`):55 |
| POST | _.Rsh.VIDEO_FILTER_ASSET_LAST_USED(e.id) | `—` | `—` | module 352430 (`../modules/web.7313b47fcaa51471/352430.js`):71 |
| POST | u.Rsh.CALL_RING(t) | `—` | { recipients: e } | module 470710 (`../modules/web.7313b47fcaa51471/470710.js`):94 |
| GET | `https://api.twitch.tv/helix${e}` | t | `—` | module 794383 (`../modules/web.7313b47fcaa51471/794383.js`):25 |
| GET | "https://www.googleapis.com/youtube/v3/liveBroadcasts" | { part: "id,snippet", broadcastStatus: "active", broadcastType: "all" } | `—` | module 794383 (`../modules/web.7313b47fcaa51471/794383.js`):93 |
| POST | I.Rsh.APPLICATION_EXTERNAL_ASSETS(e) | `—` | { urls: n } | module 913659 (`../modules/web.7313b47fcaa51471/913659.js`):15 |
| GET | I.Rsh.APPLICATION_ASSETS(e) | `—` | `—` | module 913659 (`../modules/web.7313b47fcaa51471/913659.js`):188 |
| GET | c.Rsh.BILLING_STRIPE_PAYMENT_INTENTS(e) | `—` | `—` | module 558740 (`../modules/web.7313b47fcaa51471/558740.js`):100 |

## Expanded local helpers and query

The following table additionally traces local variables and helper calls. Literal paths remain unknown.

| Method | URL symbol / call | Query / body | Source |
|---|---|---|---|
| POST | Rsh.CONJURE_PROJECT_WS_TICKET(projectId) | No query; body undefined: helper o is called without a second argument | module 382541 (`../modules/web.7313b47fcaa51471/382541.js`), Et/dv |
| POST | Rsh.CONJURE_PROJECT_REMIX_TICKET(projectId) | No query; body is the second argument of exported gA, nested schema unknown | module 382541, gA |
| GET | Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT(guildId) / Rsh.SOCIAL_LAYER_STOREFRONT_BY_APPLICATION_ID(applicationId) | Query: test_mode=true when Fs(applicationId); promotion_id_override if not null; with_google_sku_ids=true according to the setting. No body | module 733391 (`../modules/web.7313b47fcaa51471/733391.js`), helper m, Rw/ap |
| GET | Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU_BY_APPLICATION_ID(appId,skuId) / Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU(appId,skuId) | Query: with_google_sku_ids=true according to the option; country_code if helper uJ(countryCode) is false; payment_gateway if not null; promotion_id_override if not null. No body | module 733391, helper g, Pp/qf |
| GET | Rsh.SOCIAL_LAYER_STOREFRONT_BY_ID(appId,storefrontId) | Query: test_mode=true when Fs(appId); promotion_id_override if not null. No body | module 733391, d8 |

## Coverage limits

Message creation and sending, ack, attachment uploads and search may be in excluded mixed modules. A missing row in the catalog does not mean that the client lacks the feature. Symbolic URLs cannot prove the API version, full path tree or base address. Observed `get/post/put/patch/del` calls do not cover dynamic method names, separate transport libraries or WASM.
