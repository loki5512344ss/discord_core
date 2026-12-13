# REST-маршруты веб-клиента

Статический каталог вызовов; запросы не выполнялись. Смешанные модули с исключёнными функциями пропущены целиком. Общий справочник URL (модуль 652215) исключён; поэтому `Rsh.NAME(args)` — точное выражение из вызывающего модуля, **не восстановленный HTTP-путь**. Подставлять предполагаемый путь из публичной документации было бы недоказанным. `—` означает, что ключ отсутствует в данном объекте вызова, а не запрет параметра сервером. Переменная тела требует чтения указанной функции. Типы и обязательность сервера неизвестны.

Указаны только `url`, `query`, `body` и HTTP-метод; служебные поля опознавания и наблюдения не извлекаются. Полный каталог без Markdown-экранирования: `rest-calls.tsv`.

## Сообщения, реакции, вложения

| Метод | Путь / символ URL (см. ограничение) | Query | Тело | Источник |
|---|---|---|---|---|
| DELETE | a.Rsh.MENTIONS_MESSAGE_ID(e) | — | — | модуль 378939 (`../modules/web.7313b47fcaa51471/378939.js`):60 |
| PATCH | r.Rsh.EXPLICIT_MEDIA_SCAN_MESSAGES(e) | — | { message_ids: t } | модуль 135598 (`../modules/web.7313b47fcaa51471/135598.js`):17 |
| PATCH | r.Rsh.EXPLICIT_MEDIA_SCAN_MULTI_CHANNEL_MESSAGES | — | { messages: t } | модуль 135598 (`../modules/web.7313b47fcaa51471/135598.js`):25 |
| GET | g.Rsh.GRAVITY_ATTACHMENTS | — | — | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):443 |
| GET | a.Rsh.MESSAGE_INTERACTION_DATA(e, t) | — | — | модуль 706727 (`../modules/web.7313b47fcaa51471/706727.js`):21 |
| POST | d.Rsh.ATTACHMENTS_REFRESH_URLS | — | { attachment_urls: [e] } | модуль 679164 (`../modules/web.7313b47fcaa51471/679164.js`):68 |
| GET | l.Rsh.GET_SAVED_MESSAGES | { bookmark_ids: !0 } | — | модуль 216623 (`../modules/web.7313b47fcaa51471/216623.js`):20 |
| DELETE | l.Rsh.DELETE_SAVED_MESSAGE(e.channelId, e.messageId) | — | — | модуль 216623 (`../modules/web.7313b47fcaa51471/216623.js`):91 |
| PUT | l.Rsh.PUT_SAVED_MESSAGE(e.channelId, e.messageId) | — | { due_at: e.dueAt, source: e.source } | модуль 216623 (`../modules/web.7313b47fcaa51471/216623.js`):99 |
| PATCH | l.Rsh.SCHEDULED_MESSAGE(t) | — | { scheduled_timestamp: n, content: e, flags: c } | модуль 151282 (`../modules/web.7313b47fcaa51471/151282.js`):21 |
| POST | l.Rsh.SCHEDULED_MESSAGE_SEND(e) | — | — | модуль 151282 (`../modules/web.7313b47fcaa51471/151282.js`):46 |
| DELETE | l.Rsh.SCHEDULED_MESSAGE(e) | — | — | модуль 151282 (`../modules/web.7313b47fcaa51471/151282.js`):64 |
| POST | l.Rsh.SCHEDULED_MESSAGES | — | { channel_id: t, content: i.content, scheduled_timestamp: n, flags: i.flags, message_reference: i.message_reference, allowed_mentions: i.allowed_mentions, sticker_ids: i.sticker_ids, poll: i.poll, attachments: i.attachments ?? [], } | модуль 151282 (`../modules/web.7313b47fcaa51471/151282.js`):83 |
| GET | l.Rsh.SCHEDULED_MESSAGES | — | — | модуль 151282 (`../modules/web.7313b47fcaa51471/151282.js`):120 |
| POST | o.Rsh.USER_PROFILE_WIDGET_CLIP_UPLOAD | — | { file_size: e.size } | модуль 958805 (`../modules/web.7313b47fcaa51471/958805.js`):48 |
| POST | u.Rsh.TYPING(t) | — | — | модуль 741961 (`../modules/web.7313b47fcaa51471/741961.js`):114 |

## Каналы, ЛС и треды

| Метод | Путь / символ URL (см. ограничение) | Query | Тело | Источник |
|---|---|---|---|---|
| PATCH | d.Rsh.CHANNEL(e) | — | { name: n, type: o, position: c, topic: u, bitrate: _, user_limit: E, nsfw: A, flags: f, permission_overwrites: h, rate_limit_per_user: I, default_thread_rate_limit_per_user: p, default_auto_archive_duration: m, template: g, rtc_region: S, video_quality_mode: N, auto_archive_duration: C, locked: O, invitable: R, default_reaction_emoji: null != T ? { emoji_id: T?.emojiId, emoji_name: T?.emojiName } : null === T ? null : void 0, available_tags: y?.map((e) => ({ id: e.id, name: e.name, emoji_id: e.emojiId, emoji_name: e.emojiName, moderated: e.moderated, })), default_sort_order: L, default_forum_layout: b, default_tag_setting: D, icon_emoji: null != v ? { id: v.id, name: v.name } : null === v ? null : void 0, theme_color: P, application_id: M, } | модуль 435183 (`../modules/web.7313b47fcaa51471/435183.js`):111 |
| DELETE | d.Rsh.CHANNEL(e) | — | — | модуль 435183 (`../modules/web.7313b47fcaa51471/435183.js`):166 |
| PUT | d.Rsh.UPDATE_VOICE_CHANNEL_STATUS(e) | — | { status: t } | модуль 435183 (`../modules/web.7313b47fcaa51471/435183.js`):188 |
| DELETE | d.Rsh.CHANNEL_LINKED_LOBBY(e) | — | — | модуль 435183 (`../modules/web.7313b47fcaa51471/435183.js`):195 |
| GET | o.Rsh.CHANNEL_WEBHOOKS(t) | — | — | модуль 824953 (`../modules/web.7313b47fcaa51471/824953.js`):34 |
| POST | o.Rsh.CHANNEL_WEBHOOKS(t) | — | { name: n } | модуль 824953 (`../modules/web.7313b47fcaa51471/824953.js`):51 |
| GET | `${location.protocol}//${location.host}/assets/version.${window.GLOBAL_ENV.RELEASE_CHANNEL}.json` | { _: (Date.now() / 1e3 / 60 / 5) \| 0 } | — | модуль 578152 (`../modules/web.7313b47fcaa51471/578152.js`):348 |
| POST | u.Rsh.USER_BADGE_ACK(e) | — | — | модуль 682618 (`../modules/web.7313b47fcaa51471/682618.js`):141 |
| GET | P.Rsh.CONJURE_APPLICATION_CHANNELS(e) | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):404 |
| POST | r.Rsh.CONNECTIONS_CALLBACK(e) | — | { ...t, insecure: n, friend_sync: r.txh.has(e) } | модуль 306677 (`../modules/web.7313b47fcaa51471/306677.js`):11 |
| POST | u.Rsh.DM_SETTINGS_UPSELL_ACK(e) | — | — | модуль 959702 (`../modules/web.7313b47fcaa51471/959702.js`):35 |
| GET | c.Rsh.EMOJI_PACKS | — | — | модуль 156880 (`../modules/web.7313b47fcaa51471/156880.js`):21 |
| PATCH | u.Rsh.CHANNEL(e) | — | { applied_tags: t } | модуль 919577 (`../modules/web.7313b47fcaa51471/919577.js`):62 |
| POST | _.Rsh.GUILD_JOIN_REQUEST_ACK(e, t) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):76 |
| GET | o.Rsh.OAUTH2_AUTHORIZE_WEBHOOK_CHANNELS | { guild_id: e } | — | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):14 |
| POST | s.Rsh.CHANNEL_SAFETY_WARNINGS_ACK(e) | — | { warning_ids: t } | модуль 544231 (`../modules/web.7313b47fcaa51471/544231.js`):41 |
| POST | a.Rsh.CHANNEL_BLOCKED_USER_WARNING_ACK(e) | — | — | модуль 105600 (`../modules/web.7313b47fcaa51471/105600.js`):13 |
| GET | I.Rsh.STICKER_PACKS | { locale: e } | — | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):55 |
| GET | I.Rsh.GUILD_STICKER_PACKS(e) | — | — | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):63 |
| POST | I.Rsh.GUILD_STICKER_PACKS(t) | — | "web" === e.platform ? e.body : void 0 | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):76 |
| GET | f.BVt.CHANNEL_SUMMARIES(e) | — | — | модуль 863922 (`../modules/web.7313b47fcaa51471/863922.js`):23 |
| GET | f.BVt.CHANNEL_SUMMARY(e, t) | — | — | модуль 863922 (`../modules/web.7313b47fcaa51471/863922.js`):55 |
| DELETE | f.BVt.CHANNEL_SUMMARY(e.channelId, e.id) | — | — | модуль 863922 (`../modules/web.7313b47fcaa51471/863922.js`):129 |
| GET | u.Rsh.CHANNEL(e) | — | — | модуль 353202 (`../modules/web.7313b47fcaa51471/353202.js`):48 |
| POST | u.Rsh.THREADS_BULK | — | { thread_ids: n } | модуль 353202 (`../modules/web.7313b47fcaa51471/353202.js`):85 |
| PATCH | S.Rsh.CHANNEL(e.id) | — | t | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):31 |
| POST | S.Rsh.THREAD_MEMBER(e.id) | { location: t } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):105 |
| POST | S.Rsh.THREAD_MEMBER(e.id, t) | { location: n } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):123 |
| DELETE | S.Rsh.THREAD_MEMBER(e.id) | { location: t } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):140 |
| DELETE | S.Rsh.THREAD_MEMBER(e, t) | { location: n } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):147 |
| PATCH | S.Rsh.CHANNEL(e.id) | — | { auto_archive_duration: t } | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):153 |
| PATCH | S.Rsh.CHANNEL(e.id) | — | i | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):172 |
| PATCH | S.Rsh.CHANNEL(e.id) | — | { flags: e.flags & ~N.lx.PINNED } | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):185 |
| PATCH | S.Rsh.CHANNEL(t.id) | — | { flags: t.flags \| N.lx.PINNED } | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):196 |
| PATCH | S.Rsh.THREAD_MEMBER_SETTINGS(e.id) | — | t | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):218 |
| GET | S.Rsh.THREAD_SEARCH(n) | { archived: !0, sort_by: "last_message_time", sort_order: "desc", limit: 25, tag: s.size > 0 ? Array.from(s).join(",") : void 0, tag_setting: l, offset: o, } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):239 |
| GET | S.Rsh.THREAD_SEARCH(t) | { name: n, tag: o, tag_setting: l } | — | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):303 |
| POST | S.Rsh.AI_SUMMARIZE_THREAD(e.id) | — | { ephemeral: t ?? !0 } | модуль 7909 (`../modules/web.7313b47fcaa51471/7909.js`):324 |
| POST | l.Rsh.ORB_USER_CHALLENGES_UNREAD_STATE_ACK | — | — | модуль 12510 (`../modules/web.7313b47fcaa51471/12510.js`):48 |
| GET | l.Rsh.ORB_USER_CHALLENGES_UNREAD_STATE | — | — | модуль 12510 (`../modules/web.7313b47fcaa51471/12510.js`):62 |

## Гильдии и участники

| Метод | Путь / символ URL (см. ограничение) | Query | Тело | Источник |
|---|---|---|---|---|
| GET | c.Rsh.APPLIED_GUILD_BOOSTS_FOR_GUILD(e) | t ? { include_ended: !0 } : void 0 | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):50 |
| GET | c.Rsh.USER_APPLIED_GUILD_BOOSTS | { paused: e } | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):65 |
| GET | c.Rsh.USER_GUILD_BOOST_SLOTS | — | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):77 |
| PUT | c.Rsh.APPLIED_GUILD_BOOSTS_FOR_GUILD(e) | — | { user_premium_guild_subscription_slot_ids: t, disable_powerup_auto_apply: n } | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):90 |
| DELETE | c.Rsh.APPLIED_GUILD_BOOST(e, t) | — | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):106 |
| POST | c.Rsh.USER_GUILD_BOOST_SLOT_CANCEL(e) | — | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):119 |
| POST | c.Rsh.USER_GUILD_BOOST_SLOT_UNCANCEL(e) | — | — | модуль 559201 (`../modules/web.7313b47fcaa51471/559201.js`):128 |
| PATCH | a.Rsh.GUILD_MEMBER_NICK(e, n) | — | { nick: l } | модуль 715943 (`../modules/web.7313b47fcaa51471/715943.js`):9 |
| GET | o.Rsh.GUILD_WEBHOOKS(e) | — | — | модуль 824953 (`../modules/web.7313b47fcaa51471/824953.js`):18 |
| PUT | E.Rsh.APPLICATION_BOT_GUILD_COMMAND_PERMISSIONS(e, t, n) | — | { permissions: i } | модуль 721768 (`../modules/web.7313b47fcaa51471/721768.js`):111 |
| GET | d.Rsh.GUILD_APPLICATIONS(e) | { ...n, include_team: t } | — | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):276 |
| GET | d.Rsh.GUILD_EMBEDDED_APPLICATIONS(e) | { channel_id: n, surface: t } | — | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):286 |
| GET | d.Rsh.EMOJI_SOURCE_DATA(e) | — | — | модуль 624793 (`../modules/web.7313b47fcaa51471/624793.js`):15 |
| GET | s.Rsh.TOP_EMOJIS_FOR_GUILD(e) | — | — | модуль 451731 (`../modules/web.7313b47fcaa51471/451731.js`):14 |
| GET | g.Rsh.INTEGRATION_APPLICATION_IDS_FOR_MY_GUILDS | — | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):320 |
| GET | _.Rsh.GUILD_DISCOVERY | r.As({ offset: 0, limit: a.FEATURED_DEFAULT_LIMIT }) | — | модуль 808097 (`../modules/web.7313b47fcaa51471/808097.js`):37 |
| GET | _.Rsh.GUILD_DISCOVERY | r.As({ categories: [t] }) | — | модуль 808097 (`../modules/web.7313b47fcaa51471/808097.js`):68 |
| GET | l.Rsh.GUILD_BASIC(e) | — | — | модуль 832286 (`../modules/web.7313b47fcaa51471/832286.js`):17 |
| POST | h.Rsh.GUILD_AUTOMOD_VALIDATE_RULE(e.guildId) | — | t | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):97 |
| POST | h.Rsh.GUILD_AUTOMOD_RULES(e.guildId) | — | t | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):111 |
| PATCH | h.Rsh.GUILD_AUTOMOD_RULE(e.guildId, e.id) | — | t | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):124 |
| DELETE | h.Rsh.GUILD_AUTOMOD_RULE(t, e) | — | — | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):134 |
| GET | h.Rsh.GUILD_AUTOMOD_RULES(e) | — | — | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):139 |
| POST | h.Rsh.GUILD_AUTOMOD_ALERT_ACTION(t.guild_id) | — | { message_id: e, channel_id: t.id, alert_action_type: n } | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):144 |
| POST | h.Rsh.GUILD_AUTOMOD_CLEAR_MENTION_RAID(e) | — | — | модуль 179832 (`../modules/web.7313b47fcaa51471/179832.js`):159 |
| PATCH | l.Rsh.SET_GUILD_MEMBER(e) | — | f | модуль 159001 (`../modules/web.7313b47fcaa51471/159001.js`):38 |
| PATCH | l.Rsh.SET_GUILD_MEMBER(e) | — | t | модуль 445077 (`../modules/web.7313b47fcaa51471/445077.js`):23 |
| GET | _.Rsh.GUILD_JOIN_REQUESTS(t) | { status: n, limit: l, before: a, after: s } | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):32 |
| GET | _.Rsh.GUILD_JOIN_REQUESTS_FOR_USER(e, t) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):59 |
| DELETE | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):87 |
| PATCH | _.Rsh.GUILD_JOIN_REQUEST(e, n) | — | { action: s, rejection_reason: l } | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):103 |
| POST | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):125 |
| GET | _.Rsh.USER_JOIN_REQUEST_GUILDS | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):138 |
| POST | o.Rsh.GUILD_MEMBER_SEARCH(t) | — | n | модуль 300649 (`../modules/web.7313b47fcaa51471/300649.js`):20 |
| POST | d.Rsh.MEMBER_SAFETY_SUPPLEMENTAL(e) | — | { user_ids: i } | модуль 11541 (`../modules/web.7313b47fcaa51471/11541.js`):103 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_TRIALS(e) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):14 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTING_TRIAL(e, t) | — | n | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):26 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t) | — | { ...l, price_tier: s } | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):40 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_TRIAL_ELIGIBILITY(e, t, n) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):53 |
| GET | a.Rsh.SUBSCRIPTION_PLAN_GUILD_ROLE_GROUP_LISTING(e) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):65 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTING_ARCHIVE(e, t, n) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):77 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e, t) | { include_draft_listings: n.includeDraftListings, include_archived_listings: n.includeArchivedListings, } | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):90 |
| POST | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e) | — | t | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):119 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTIONS_SETTINGS(e) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):131 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t, n) | — | { ...o, price_tier: l } | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):155 |
| PATCH | a.Rsh.GUILD_ROLE_SUBSCRIPTIONS_SETTINGS(e) | — | t | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):168 |
| DELETE | a.Rsh.GUILD_ROLE_SUBSCRIPTION_LISTINGS(e, t, n) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):180 |
| GET | a.Rsh.GUILD_ROLE_SUBSCRIPTION_GROUP_LISTINGS(e) | n | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):196 |
| GET | a.Rsh.GUILD_WEB_PAGE(e) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):208 |
| POST | h.Rsh.GUILD_ROOM_UPDATE(e, t) | — | n | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):56 |
| POST | h.Rsh.GUILD_ROOM_OBJECT_UPDATE(e, t, n) | — | i | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):130 |
| POST | h.Rsh.GUILD_ROOM_OBJECT_CREATE(e, t) | — | n | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):151 |
| DELETE | h.Rsh.GUILD_ROOM_OBJECT_DELETE(e, t, n) | — | i | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):164 |
| GET | h.Rsh.GUILD_ROOM(e, t) | — | — | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):174 |
| POST | h.Rsh.GUILD_ROOM_CONNECT(e, t) | — | { position: u, seat: _ } | модуль 303227 (`../modules/web.7313b47fcaa51471/303227.js`):207 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | — | { status: f.XG.ACTIVE } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):23 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | — | { status: f.XG.COMPLETED } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):29 |
| PATCH | h.Rsh.GUILD_EVENT(n, e) | — | l | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):53 |
| POST | h.Rsh.GUILD_EVENTS_FOR_GUILD(t) | — | n | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):72 |
| PATCH | h.Rsh.GUILD_EVENT(t, e) | — | { status: f.XG.CANCELED } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):133 |
| DELETE | h.Rsh.GUILD_EVENT(t, e) | — | — | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):139 |
| GET | h.Rsh.USER_GUILD_EVENTS | { guild_ids: [e] } | — | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):141 |
| PUT | h.Rsh.USER_GUILD_EVENT(n, e, t) | — | { response: a } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):164 |
| DELETE | h.Rsh.USER_GUILD_EVENT(n, e, t) | — | — | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):198 |
| GET | h.Rsh.GUILD_EVENT_USERS(n, e, t) | { limit: a, with_member: !0 } | — | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):234 |
| POST | h.Rsh.GUILD_EVENT_EXCEPTIONS(t, n) | — | { original_scheduled_start_time: r, scheduled_start_time: a, scheduled_end_time: s, is_canceled: l, } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):257 |
| PATCH | h.Rsh.GUILD_EVENT_EXCEPTION(t, n, r) | — | { scheduled_start_time: a, scheduled_end_time: s, is_canceled: l } | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):270 |
| DELETE | h.Rsh.GUILD_EVENT_EXCEPTION(e, t, n) | — | — | модуль 496092 (`../modules/web.7313b47fcaa51471/496092.js`):277 |
| GET | d.Rsh.GUILD_ROLE_MEMBER_COUNTS(e) | — | — | модуль 545868 (`../modules/web.7313b47fcaa51471/545868.js`):21 |
| GET | d.Rsh.GUILD_ROLE_MEMBER_IDS(e, t) | — | — | модуль 545868 (`../modules/web.7313b47fcaa51471/545868.js`):39 |
| GET | l.Rsh.GUILD_WIDGET(e) | — | — | модуль 794967 (`../modules/web.7313b47fcaa51471/794967.js`):13 |
| GET | l.Rsh.GUILD_INTEGRATIONS(e) | { include_applications: !0, include_role_connections_metadata: !0 } | — | модуль 794967 (`../modules/web.7313b47fcaa51471/794967.js`):27 |
| GET | a.Rsh.GUILD_VANITY_URL(e) | — | — | модуль 310527 (`../modules/web.7313b47fcaa51471/310527.js`):11 |
| PATCH | a.Rsh.GUILD_VANITY_URL(e) | — | { code: t } | модуль 310527 (`../modules/web.7313b47fcaa51471/310527.js`):29 |
| PUT | s.Rsh.USER_SET_GUILD_IDENTITY | — | { identity_guild_id: e, identity_enabled: t } | модуль 933725 (`../modules/web.7313b47fcaa51471/933725.js`):13 |
| POST | g.Rsh.GRAVITY_TOPIC_GUILDS | — | { category_ids: e, offset: t } | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):92 |
| POST | g.Rsh.GRAVITY_JOIN_GUILD | — | { guild_ids: e, location: t } | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):351 |
| GET | g.Rsh.GRAVITY_RECOMMENDED_GUILDS | — | — | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):429 |
| DELETE | o.Rsh.GUILD_LEAVE(e) | — | { lurking: !0 } | модуль 854492 (`../modules/web.7313b47fcaa51471/854492.js`):18 |
| POST | c.Rsh.GUILD_POWERUP_TOGGLE(e, t) | — | — | модуль 533993 (`../modules/web.7313b47fcaa51471/533993.js`):227 |
| DELETE | c.Rsh.GUILD_POWERUP_TOGGLE(e, t) | — | — | модуль 533993 (`../modules/web.7313b47fcaa51471/533993.js`):230 |
| GET | s.Rsh.ELIGIBLE_APPLICATION_SUBSCRIPTION_GUILDS | { application_id: e, sku_id: t } | — | модуль 337095 (`../modules/web.7313b47fcaa51471/337095.js`):13 |
| GET | s.Rsh.GUILD_ENTITLEMENTS(e) | { with_sku: !0, with_application: !0 } | — | модуль 337095 (`../modules/web.7313b47fcaa51471/337095.js`):44 |
| GET | g.Rsh.TOP_SOUNDBOARD_SOUNDS_FOR_GUILD(t) | — | — | модуль 105415 (`../modules/web.7313b47fcaa51471/105415.js`):131 |
| GET | I.Rsh.STICKER(e) | — | — | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):34 |
| PATCH | I.Rsh.GUILD_STICKER(e, t) | — | n | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):41 |
| DELETE | I.Rsh.GUILD_STICKER(e.guild_id, e.id) | — | — | модуль 631576 (`../modules/web.7313b47fcaa51471/631576.js`):104 |
| PATCH | o.Rsh.USER_GUILD_SETTINGS(o.ME) | — | t | модуль 931260 (`../modules/web.7313b47fcaa51471/931260.js`):20 |
| PATCH | o.Rsh.USER_GUILD_SETTINGS_BULK | — | { guilds: e } | модуль 931260 (`../modules/web.7313b47fcaa51471/931260.js`):50 |
| GET | a.Rsh.GUILD_WELCOME_SCREEN(e) | — | — | модуль 225315 (`../modules/web.7313b47fcaa51471/225315.js`):13 |
| PATCH | a.Rsh.GUILD_WELCOME_SCREEN(e) | — | { description: t.description, welcome_channels: t.channels, enabled: t.enabled } | модуль 225315 (`../modules/web.7313b47fcaa51471/225315.js`):39 |
| GET | s.Rsh.GUILD_AFFINITIES | — | — | модуль 504047 (`../modules/web.7313b47fcaa51471/504047.js`):37 |

## Пользователи, настройки и связи

| Метод | Путь / символ URL (см. ограничение) | Query | Тело | Источник |
|---|---|---|---|---|
| GET | a.Rsh.SETTINGS_CONSENT | — | — | модуль 290595 (`../modules/web.7313b47fcaa51471/290595.js`):29 |
| POST | a.Rsh.SETTINGS_CONSENT | — | { grant: e, revoke: t } | модуль 290595 (`../modules/web.7313b47fcaa51471/290595.js`):36 |
| GET | s.Rsh.ENTITLEMENTS_FOR_USER | { with_sku: t, with_application: n, entitlement_type: l, exclude_ended: a } | — | модуль 339048 (`../modules/web.7313b47fcaa51471/339048.js`):54 |
| GET | f.Rsh.USER_GIFT_CODES | { sku_id: e, subscription_plan_id: t } | — | модуль 869038 (`../modules/web.7313b47fcaa51471/869038.js`):58 |
| POST | f.Rsh.USER_GIFT_CODE_CREATE | — | { sku_id: e, subscription_plan_id: t, gift_style: n } | модуль 869038 (`../modules/web.7313b47fcaa51471/869038.js`):79 |
| DELETE | f.Rsh.USER_GIFT_CODE_REVOKE(e) | — | — | модуль 869038 (`../modules/web.7313b47fcaa51471/869038.js`):93 |
| POST | f.Rsh.USER_GIFT_CODE_DELIVERIES | — | { checkout_session_id: t, recipient_ids: e } | модуль 869038 (`../modules/web.7313b47fcaa51471/869038.js`):117 |
| GET | l.Rsh.USER_ACTIVITY_STATISTICS | — | — | модуль 661439 (`../modules/web.7313b47fcaa51471/661439.js`):17 |
| PATCH | u.Rsh.ACCOUNT_NOTIFICATION_SETTINGS | — | { flags: a } | модуль 832712 (`../modules/web.7313b47fcaa51471/832712.js`):141 |
| GET | s.Rsh.USER_ACTIVITY_METADATA(t, e.session_id, e.application_id) | — | — | модуль 729937 (`../modules/web.7313b47fcaa51471/729937.js`):30 |
| POST | u.Rsh.USER_HARVEST | — | { backends: e } | модуль 631670 (`../modules/web.7313b47fcaa51471/631670.js`):40 |
| GET | u.Rsh.USER_BADGES(h(e)) | — | — | модуль 682618 (`../modules/web.7313b47fcaa51471/682618.js`):27 |
| GET | u.Rsh.USER_BADGE(h(n), e) | — | — | модуль 682618 (`../modules/web.7313b47fcaa51471/682618.js`):65 |
| GET | u.Rsh.USER_BADGE(h(n), t) | { with_progress: !1 } | — | модуль 682618 (`../modules/web.7313b47fcaa51471/682618.js`):89 |
| GET | P.Rsh.CONJURE_USER_PROJECTS | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):118 |
| GET | a.Rsh.CONNECTIONS | — | — | модуль 888363 (`../modules/web.7313b47fcaa51471/888363.js`):11 |
| POST | I.Rsh.USER_MEANINGFULLY_ONLINE | — | — | модуль 486917 (`../modules/web.7313b47fcaa51471/486917.js`):69 |
| POST | _.Rsh.GET_REFERRAL_ELIGIBLE_USERS | — | { index: e, limit: n ?? 10, search_query: t } | модуль 326084 (`../modules/web.7313b47fcaa51471/326084.js`):52 |
| POST | _.Rsh.GET_REFERRAL_ELIGIBLE_USERS | — | { index: 0, user_ids: e } | модуль 326084 (`../modules/web.7313b47fcaa51471/326084.js`):67 |
| GET | _.Rsh.CONNECTION_ACCESS_TOKEN(_.fg2.SPOTIFY, e) | — | — | модуль 107750 (`../modules/web.7313b47fcaa51471/107750.js`):38 |
| POST | f.BVt.USER_SUMMARIES | — | { channel_ids: e } | модуль 863922 (`../modules/web.7313b47fcaa51471/863922.js`):109 |
| GET | d.Rsh.USER_AFFINITIES_V2 | — | — | модуль 404885 (`../modules/web.7313b47fcaa51471/404885.js`):16 |
| GET | l.Rsh.USER_APPLICATION_IDENTITIES(e) | { with_profiles: !0 } | — | модуль 201718 (`../modules/web.7313b47fcaa51471/201718.js`):12 |
| PUT | o.Rsh.USER_PROFILE_WIDGETS | — | { widgets: n } | модуль 958805 (`../modules/web.7313b47fcaa51471/958805.js`):23 |
| GET | o.Rsh.USER_PROFILE_SUGGESTED_GAMES | — | — | модуль 958805 (`../modules/web.7313b47fcaa51471/958805.js`):71 |
| GET | s.Rsh.VIRTUAL_CURRENCY_USER_BALANCE | — | — | модуль 786953 (`../modules/web.7313b47fcaa51471/786953.js`):14 |
| GET | s.Rsh.VIRTUAL_CURRENCY_USER_TOTAL_REDEEMED | — | — | модуль 786953 (`../modules/web.7313b47fcaa51471/786953.js`):28 |
| GET | l.Rsh.ORB_USER_CHALLENGES_LIST | — | — | модуль 12510 (`../modules/web.7313b47fcaa51471/12510.js`):15 |
| POST | l.Rsh.ORB_USER_CHALLENGE_CLAIM(e) | — | — | модуль 12510 (`../modules/web.7313b47fcaa51471/12510.js`):30 |

## Поиск и остальные области

| Метод | Путь / символ URL (см. ограничение) | Query | Тело | Источник |
|---|---|---|---|---|
| POST | _.Rsh.APPLICATION_BRANCHES | — | { branch_ids: e } | модуль 485967 (`../modules/web.7313b47fcaa51471/485967.js`):38 |
| GET | _.Rsh.OWNED_APPLICATION_BRANCHES(e) | — | — | модуль 485967 (`../modules/web.7313b47fcaa51471/485967.js`):55 |
| GET | u.Rsh.APPLICATION_LIVE_BUILD(t, n) | { platform: (0, d.O)(), locale: h } | — | модуль 356645 (`../modules/web.7313b47fcaa51471/356645.js`):31 |
| GET | `https://cdn.discordapp.com/changelogs/config_${e}.json?${o()}` | — | — | модуль 256311 (`../modules/web.7313b47fcaa51471/256311.js`):32 |
| GET | `https://cdn.discordapp.com/changelogs/${s}/${e}/${t}.json${d}` | — | — | модуль 256311 (`../modules/web.7313b47fcaa51471/256311.js`):44 |
| GET | s.Rsh.ENTITLEMENTS_FOR_APPLICATION(e) | { exclude_consumed: t } | — | модуль 339048 (`../modules/web.7313b47fcaa51471/339048.js`):15 |
| GET | l.Rsh.APPLICATION_BRANCH_LIST(e.id) | — | — | модуль 110782 (`../modules/web.7313b47fcaa51471/110782.js`):16 |
| PATCH | a.Rsh.LIBRARY_APPLICATION_BRANCH(e, t) | — | { flags: n } | модуль 59636 (`../modules/web.7313b47fcaa51471/59636.js`):18 |
| GET | a.Rsh.MENTIONS | { before: t, limit: n, guild_id: s, roles: l, everyone: o, feature: d } | — | модуль 378939 (`../modules/web.7313b47fcaa51471/378939.js`):37 |
| PATCH | u.Rsh.ME | — | e | модуль 631670 (`../modules/web.7313b47fcaa51471/631670.js`):17 |
| POST | n | — | { password: e } | модуль 631670 (`../modules/web.7313b47fcaa51471/631670.js`):59 |
| DELETE | o.Rsh.WEBHOOK(t) | — | — | модуль 824953 (`../modules/web.7313b47fcaa51471/824953.js`):83 |
| PATCH | o.Rsh.WEBHOOK(t) | — | n | модуль 824953 (`../modules/web.7313b47fcaa51471/824953.js`):89 |
| POST | l.Rsh.GIFT_CODE_REDEEM(t) | — | { channel_id: u, payment_source_id: _?.id, gateway_checkout_context: await (0, s.ob)(_), } | модуль 75255 (`../modules/web.7313b47fcaa51471/75255.js`):14 |
| POST | `http://127.0.0.1:${this.port}/rpc?v=${c.dL4}` | — | { cmd: e, args: t, evt: n, nonce: (0, l.A)() } | модуль 129014 (`../modules/web.7313b47fcaa51471/129014.js`):99 |
| POST | d.Rsh.APPLICATION_PROXY_TICKET(e) | — | u | модуль 730602 (`../modules/web.7313b47fcaa51471/730602.js`):40 |
| GET | s.Rsh.APPLICATIONS_WITH_ASSETS | { with_team_applications: !0 } | — | модуль 578983 (`../modules/web.7313b47fcaa51471/578983.js`):14 |
| GET | s.Rsh.APPLICATION_MANAGED_ACTIVITY_LINK(e, n.decodedLinkId) | — | — | модуль 257269 (`../modules/web.7313b47fcaa51471/257269.js`):14 |
| GET | s.Rsh.APPLICATION_QUICK_ACTIVITY_LINK(e, n.decodedLinkId) | — | — | модуль 257269 (`../modules/web.7313b47fcaa51471/257269.js`):21 |
| POST | l.Rsh.AGE_VERIFICATION_SUSPENDED_METHODS_V2 | — | { token: e } | модуль 645769 (`../modules/web.7313b47fcaa51471/645769.js`):44 |
| GET | l.Rsh.AGE_VERIFICATION_METHODS_V2 | — | — | модуль 645769 (`../modules/web.7313b47fcaa51471/645769.js`):54 |
| POST | c.Rsh.AGE_VERIFICATION_SUSPENDED_MANUAL_REVIEW | — | { token: e } | модуль 277861 (`../modules/web.7313b47fcaa51471/277861.js`):38 |
| POST | c.Rsh.AGE_VERIFICATION_MANUAL_REVIEW | — | — | модуль 277861 (`../modules/web.7313b47fcaa51471/277861.js`):48 |
| POST | a.Rsh.AGE_VERIFICATION_RESET | — | — | модуль 96358 (`../modules/web.7313b47fcaa51471/96358.js`):11 |
| POST | o.Rsh.OAUTH2_ACCOUNT_LINKING_ACHIEVEMENT | — | { application_id: t } | модуль 772680 (`../modules/web.7313b47fcaa51471/772680.js`):54 |
| POST | E.Rsh.INTERACTIONS | — | { type: a.G.APPLICATION_COMMAND_AUTOCOMPLETE, application_id: e.applicationId, guild_id: t.guild?.id, channel_id: t.channel.id, session_id: o.default.getSessionId(), data: n, nonce: f, } | модуль 721768 (`../modules/web.7313b47fcaa51471/721768.js`):75 |
| GET | c.Rsh.WIDGET_CONFIGS_FEATURED | — | — | модуль 382483 (`../modules/web.7313b47fcaa51471/382483.js`):16 |
| GET | c.Rsh.WIDGET_CONFIGS_DEVELOPER | — | — | модуль 382483 (`../modules/web.7313b47fcaa51471/382483.js`):38 |
| GET | c.Rsh.APPLICATION_WIDGET_CONFIGS(e) | — | — | модуль 382483 (`../modules/web.7313b47fcaa51471/382483.js`):82 |
| GET | d.Rsh.APPLICATION_PUBLIC(e) | { with_guild: t } | — | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):38 |
| GET | d.Rsh.APPLICATIONS_PUBLIC | new URLSearchParams(n.map((e) => ["application_ids", e])).toString() | — | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):167 |
| POST | d.Rsh.APPLICATIONS | — | { name: t, type: i, guild_id: n, team_id: s } | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):259 |
| POST | d.Rsh.APPLICATION_OWNER_TRANSFER(t) | — | { team_id: n } | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):305 |
| GET | d.Rsh.APPLICATIONS_PUBLIC | new URLSearchParams(n.map((e) => ["application_ids", e])).toString() | — | модуль 627363 (`../modules/web.7313b47fcaa51471/627363.js`):331 |
| POST | n | — | { disclosures: t } | модуль 224750 (`../modules/web.7313b47fcaa51471/224750.js`):13 |
| GET | t | — | — | модуль 224750 (`../modules/web.7313b47fcaa51471/224750.js`):17 |
| POST | r.Rsh.BILLING_STRIPE_SETUP_INTENT_SECRET | — | — | модуль 219538 (`../modules/web.7313b47fcaa51471/219538.js`):12 |
| POST | r.Rsh.BILLING_STRIPE_SETUP_INTENT_SECRET_FOR_PAYMENT_ELEMENTS | — | — | модуль 219538 (`../modules/web.7313b47fcaa51471/219538.js`):23 |
| POST | (0, l.i_)("/__development/create_build_override_link") | — | e | модуль 148810 (`../modules/web.7313b47fcaa51471/148810.js`):19 |
| PUT | (0, l.i_)(o) | — | { overrides: e, version: l.hl } | модуль 148810 (`../modules/web.7313b47fcaa51471/148810.js`):35 |
| DELETE | (0, l.i_)(o) | — | — | модуль 148810 (`../modules/web.7313b47fcaa51471/148810.js`):48 |
| PUT | (0, l.i_)("/__development/link") | — | { payload: e, token: a.default.getToken(), version: l.hl } | модуль 148810 (`../modules/web.7313b47fcaa51471/148810.js`):53 |
| GET | r.GP(e) | — | — | модуль 380610 (`../modules/web.7313b47fcaa51471/380610.js`):54 |
| GET | r.GP(t) | — | — | модуль 380610 (`../modules/web.7313b47fcaa51471/380610.js`):84 |
| GET | f.Rsh.CHECKPOINT | — | — | модуль 796104 (`../modules/web.7313b47fcaa51471/796104.js`):58 |
| DELETE | f.Rsh.CHECKPOINT_RESET | — | — | модуль 796104 (`../modules/web.7313b47fcaa51471/796104.js`):88 |
| POST | f.Rsh.CHECKPOINT_COMPLETE | — | e | модуль 796104 (`../modules/web.7313b47fcaa51471/796104.js`):99 |
| GET | E.Rsh.CLIPS_MODULE_ASSETS | { model_set_version: "3" } | — | модуль 160759 (`../modules/web.7313b47fcaa51471/160759.js`):74 |
| GET | d.Rsh.CLIPS_AUTOCLIPS_GAME_CAPABILITIES(e) | — | — | модуль 564973 (`../modules/web.7313b47fcaa51471/564973.js`):21 |
| GET | x.Rsh.COLLECTIBLES_CATEGORIES_V2 | i | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):689 |
| GET | x.Rsh.COLLECTIBLES_PRODUCTS(e) | n | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):749 |
| PUT | x.Rsh.COLLECTIBLES_CLAIM | — | { sku_id: e } | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):788 |
| GET | x.Rsh.COLLECTIBLES_VALID_GIFT_RECIPIENT | { sku_id: t, recipient_id: e } | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):806 |
| GET | x.Rsh.COLLECTIBLES_MARKETING | n | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):822 |
| GET | x.Rsh.COLLECTIBLES_COLLECTION_SEQUENCED_OFFERS | — | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):836 |
| GET | x.Rsh.COLLECTIBLES_SHOP | i | — | модуль 969935 (`../modules/web.7313b47fcaa51471/969935.js`):908 |
| POST | e | — | t | модуль 382541 (`../modules/web.7313b47fcaa51471/382541.js`):10 |
| GET | P.Rsh.CONJURE_PROJECTS | { guild_id: e } | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):162 |
| GET | P.Rsh.CONJURE_PROJECT_LIMIT | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):262 |
| GET | P.Rsh.CONJURE_PROJECT(e) | null != i ? { ticket: i } : void 0 | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):285 |
| POST | P.Rsh.CONJURE_PROJECTS | — | { ...e, flags: e.flags ?? D.Zh.GUILD_COLLABORATION \| D.Zh.PUBLIC } | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):360 |
| PATCH | P.Rsh.CONJURE_PROJECT(e) | — | t | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):381 |
| DELETE | P.Rsh.CONJURE_PROJECT(e) | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):417 |
| DELETE | `${P.Rsh.CONJURE_PROJECT(e)}/server` | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):434 |
| PUT | `${P.Rsh.CONJURE_PROJECT(e)}/discord-mcp-access` | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):441 |
| PUT | `${P.Rsh.CONJURE_PROJECT(e)}/collaborator-install` | — | — | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):448 |
| PATCH | P.Rsh.CONJURE_PROJECT(e) | — | { approved_bot_permissions: a.TF(a.WQ(n, i), r).toString() } | модуль 233470 (`../modules/web.7313b47fcaa51471/233470.js`):467 |
| DELETE | l.Rsh.DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY(e.id) | — | — | модуль 86070 (`../modules/web.7313b47fcaa51471/86070.js`):16 |
| POST | l.Rsh.MY_SPOTIFY_CONTENT_INVENTORY | — | { connection_id: e, tracks: [t] } | модуль 86070 (`../modules/web.7313b47fcaa51471/86070.js`):33 |
| GET | l.Rsh.CONTENT_INVENTORY_OUTBOX(e) | — | — | модуль 86070 (`../modules/web.7313b47fcaa51471/86070.js`):46 |
| GET | l.Rsh.MY_CONTENT_INVENTORY(t) | { for_game_profile: n === s.X1.GAME_PROFILE_FEED, feature: r } | — | модуль 86070 (`../modules/web.7313b47fcaa51471/86070.js`):67 |
| PATCH | d.Rsh.MY_CONTENT_INVENTORY_APPLICATION(e) | — | t | модуль 13591 (`../modules/web.7313b47fcaa51471/13591.js`):20 |
| POST | f.Rsh.DISMISSIBLE_CONTENT_ARBITRATE | — | { candidates: n.map((e) => ({ content: e })) } | модуль 971932 (`../modules/web.7313b47fcaa51471/971932.js`):104 |
| GET | (0, a.s)(o(e)) | — | — | модуль 559447 (`../modules/web.7313b47fcaa51471/559447.js`):25 |
| GET | d.Rsh.APEX_EXPERIMENTS | { surface: a.Um.APP } | — | модуль 620233 (`../modules/web.7313b47fcaa51471/620233.js`):19 |
| GET | d.Rsh.APEX_EXPERIMENTS_METADATA | { surface: e } | — | модуль 620233 (`../modules/web.7313b47fcaa51471/620233.js`):43 |
| POST | r.Rsh.EXPLICIT_MEDIA_REPORT_FALSE_POSITIVE | — | { channel_id: e, message_id: t, attachment_ids: n, embed_ids: a } | модуль 135598 (`../modules/web.7313b47fcaa51471/135598.js`):10 |
| POST | r.Rsh.EXPLICIT_MEDIA_SENDER_REPORT_FALSE_POSITIVE | — | { channel_id: e, message_id: t, attachment_ids: n, filenames: a } | модуль 135598 (`../modules/web.7313b47fcaa51471/135598.js`):32 |
| POST | u.Rsh.FORUM_TAGS(t) | — | { name: e.name, emoji_id: e.emojiId, emoji_name: null != e.emojiId ? void 0 : e.emojiName, moderated: e.moderated, } | модуль 919577 (`../modules/web.7313b47fcaa51471/919577.js`):33 |
| PUT | u.Rsh.FORUM_TAG(t, e.id) | — | { name: e.name, emoji_id: e.emojiId, emoji_name: null == e.emojiId ? e.emojiName : void 0, moderated: e.moderated, } | модуль 919577 (`../modules/web.7313b47fcaa51471/919577.js`):44 |
| DELETE | u.Rsh.FORUM_TAG(e, t) | — | — | модуль 919577 (`../modules/web.7313b47fcaa51471/919577.js`):57 |
| POST | _.Rsh.FORUM_POSTS(e) | — | { thread_ids: t } | модуль 473503 (`../modules/web.7313b47fcaa51471/473503.js`):87 |
| POST | o.Rsh.ACTIVITY_TRACE_GRANT | — | — | модуль 397557 (`../modules/web.7313b47fcaa51471/397557.js`):33 |
| GET | a.Rsh.FRIEND_SUGGESTIONS | — | — | модуль 38910 (`../modules/web.7313b47fcaa51471/38910.js`):13 |
| DELETE | a.Rsh.FRIEND_SUGGESTION(e) | — | — | модуль 38910 (`../modules/web.7313b47fcaa51471/38910.js`):20 |
| GET | d.Rsh.GAMES | { game_ids: e } | — | модуль 920495 (`../modules/web.7313b47fcaa51471/920495.js`):12 |
| GET | d.Rsh.GAMES_AUTOCOMPLETE | { q: n, filter_group: t } | — | модуль 518805 (`../modules/web.7313b47fcaa51471/518805.js`):28 |
| GET | g.Rsh.APPLICATION_DIRECTORY_EMBED_APPLICATION(t) | — | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):54 |
| GET | g.Rsh.APPLICATION_DIRECTORY_APPLICATION(e) | { locale: u.default.locale, nocache: s } | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):101 |
| GET | g.Rsh.APPLICATION_DIRECTORY_CATEGORIES | { locale: u.default.locale } | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):123 |
| GET | g.Rsh.APPLICATION_DIRECTORY_SIMILAR(t) | { guild_id: n, page: r, locale: u.default.locale } | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):144 |
| GET | g.Rsh.APPLICATION_DIRECTORY_SEARCH | { query: t, guild_id: n, page: a, page_size: s, category_id: c, locale: u.default.locale, integration_type: _, min_user_install_command_count: E, exclude_apps_with_custom_install_url: A, exclude_non_embedded_apps: f, exclude_embedded_apps_without_primary_entry_point_app_command: h, source: p, } | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):215 |
| GET | g.Rsh.APPLICATION_DIRECTORY_COLLECTIONS | { surface: e, active_state: t, platform: (0, E.m0)() ? a.ANDROID : (0, E.un)() ? a.IOS : a.WEB, locale: u.default.locale, cache: A, } | — | модуль 503406 (`../modules/web.7313b47fcaa51471/503406.js`):286 |
| GET | _.Rsh.JOIN_REQUEST(e) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):169 |
| POST | _.Rsh.JOIN_REQUEST_INTERVIEW(e) | — | — | модуль 624458 (`../modules/web.7313b47fcaa51471/624458.js`):178 |
| GET | a.Rsh.PRICE_TIERS | { price_tier_type: s.L_.GUILD_ROLE_SUBSCRIPTIONS, guild_id: e } | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):106 |
| GET | a.Rsh.CREATOR_MONETIZATION_RESTRICTIONS(e) | — | — | модуль 695825 (`../modules/web.7313b47fcaa51471/695825.js`):141 |
| POST | d.tK | — | — | модуль 471865 (`../modules/web.7313b47fcaa51471/471865.js`):29 |
| GET | g.Rsh.GRAVITY_ITEMS_DEHYDRATED | d.toString() | — | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):225 |
| GET | g.Rsh.GRAVITY_ITEMS_DEHYDRATED | { refresh: i } | — | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):328 |
| POST | g.Rsh.GRAVITY_ITEMS_HYDRATE | — | { message_items: [{ channel_id: e, message_id: t }], activity_items: [] } | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):365 |
| POST | g.Rsh.GRAVITY_ITEMS_HYDRATE | — | { message_items: i, activity_items: r } | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):397 |
| GET | g.Rsh.GRAVITY_CUSTOM_SCORES | — | — | модуль 4106 (`../modules/web.7313b47fcaa51471/4106.js`):420 |
| POST | h.Rsh.INTERACTIONS | — | S | модуль 964363 (`../modules/web.7313b47fcaa51471/964363.js`):101 |
| GET | l.Rsh.OAUTH2_TOKENS | { application_ids: e } | — | модуль 712440 (`../modules/web.7313b47fcaa51471/712440.js`):21 |
| DELETE | l.Rsh.OAUTH2_TOKEN(e) | — | — | модуль 712440 (`../modules/web.7313b47fcaa51471/712440.js`):64 |
| POST | o.Rsh.OAUTH2_AUTHORIZE | { client_id: a, response_type: c, redirect_uri: u, code_challenge: _, code_challenge_method: E, scope: d.join(" "), state: A, nonce: g, } | { guild_id: h, webhook_channel_id: null != h && null != I ? I : void 0, channel_id: null == h && null != I ? I : void 0, permissions: f, authorize: i, integration_type: p, connected_account_provider: m, location_context: ((t = l.Ay.getChannelId()), (n = s.A.getBasicChannel(t)), { guild_id: n?.guild_id ?? "10000", channel_id: n?.id ?? "10000", channel_type: n?.type ?? o.rbe.UNKNOWN, }), } | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):42 |
| POST | o.Rsh.OAUTH2_DEVICE_FINISH | — | { user_code: e, result: t } | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):77 |
| POST | o.Rsh.OAUTH2_WHITELIST_ACCEPT | { token: e } | — | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):84 |
| POST | o.Rsh.OAUTH2_DEVICE_VERIFY | — | { user_code: e } | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):95 |
| GET | o.Rsh.OAUTH2_AUTHORIZE | { client_id: t, response_type: i, redirect_uri: a, code_challenge: s, code_challenge_method: l, scope: n.join(" "), state: d, integration_type: c, connected_account_provider: u, nonce: _, } | — | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):116 |
| POST | o.Rsh.OAUTH2_DEVICE_FINISH | — | { user_code: e, result: "two_way_link_error", error_code: t, error_source: n } | модуль 716965 (`../modules/web.7313b47fcaa51471/716965.js`):138 |
| GET | c.ir.VOID | — | — | модуль 442928 (`../modules/web.7313b47fcaa51471/442928.js`):58 |
| POST | c.ir.VOID | — | { sink_id: e.sinkId, quantity: e.quantity, batch_timestamp: e.batchTimestamp } | модуль 442928 (`../modules/web.7313b47fcaa51471/442928.js`):105 |
| GET | "/users/@me/parental-consent/warning" | — | — | модуль 491815 (`../modules/web.7313b47fcaa51471/491815.js`):33 |
| GET | c.Rsh.ORDER_ENTITLEMENTS(e) | — | — | модуль 158317 (`../modules/web.7313b47fcaa51471/158317.js`):109 |
| POST | c.Rsh.ORDER_SIGN(n) | — | o | модуль 158317 (`../modules/web.7313b47fcaa51471/158317.js`):137 |
| GET | c.Rsh.ORDER_GET(e) | — | — | модуль 158317 (`../modules/web.7313b47fcaa51471/158317.js`):171 |
| GET | _.Rsh.REFERRAL_OFFER_ID_RESOLVE(e) | — | — | модуль 326084 (`../modules/web.7313b47fcaa51471/326084.js`):91 |
| GET | _.Rsh.GET_REFERRALS_REMAINING | — | — | модуль 326084 (`../modules/web.7313b47fcaa51471/326084.js`):109 |
| POST | _.Rsh.CREATE_REFERRAL(i) | — | — | модуль 326084 (`../modules/web.7313b47fcaa51471/326084.js`):147 |
| GET | u.Rsh.BILLING_SUBSCRIPTIONS | { include_gift_expiration_context: !0, subscription_type: _.rz.PREMIUM } | — | модуль 379170 (`../modules/web.7313b47fcaa51471/379170.js`):61 |
| GET | A.Rsh.PROMOTIONS | { locale: e, platform: t } | — | модуль 597758 (`../modules/web.7313b47fcaa51471/597758.js`):20 |
| GET | A.Rsh.CLAIMED_OUTBOUND_PROMOTION_CODES | { locale: o.default.locale } | — | модуль 597758 (`../modules/web.7313b47fcaa51471/597758.js`):57 |
| GET | s.Rsh.APPLICATION_PUBLIC(e) | — | — | модуль 337095 (`../modules/web.7313b47fcaa51471/337095.js`):23 |
| GET | s.Rsh.APPLICATION_SUBSCRIPTION_GROUP_LISTING(e, t) | — | — | модуль 337095 (`../modules/web.7313b47fcaa51471/337095.js`):53 |
| GET | s.Rsh.SUBSCRIPTION_PLAN_GROUP_LISTING(e) | — | — | модуль 337095 (`../modules/web.7313b47fcaa51471/337095.js`):61 |
| GET | u.Rsh.EMBEDDED_SURVEY(e) | — | — | модуль 669700 (`../modules/web.7313b47fcaa51471/669700.js`):38 |
| POST | u.Rsh.EMBEDDED_SURVEY_RESPONSE(e) | — | { values_json: JSON.stringify(i) } | модуль 669700 (`../modules/web.7313b47fcaa51471/669700.js`):86 |
| POST | u.Rsh.EMBEDDED_SURVEY_ACTION | { force_survey_id: n, supports_native: !0, supports_nps: !0 } | l | модуль 669700 (`../modules/web.7313b47fcaa51471/669700.js`):105 |
| GET | o.Rsh.PROGRAM_REWARDS | — | — | модуль 961250 (`../modules/web.7313b47fcaa51471/961250.js`):13 |
| GET | y.Rsh.APPLICATION_RPC(e) | — | — | модуль 90924 (`../modules/web.7313b47fcaa51471/90924.js`):63 |
| GET | `https:${window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT}?v=${e}` | — | — | модуль 36851 (`../modules/web.7313b47fcaa51471/36851.js`):42 |
| GET | l.Rsh.GET_BOOKMARKS | { before: n ?? void 0, limit: 25 } | — | модуль 216623 (`../modules/web.7313b47fcaa51471/216623.js`):69 |
| POST | s.Rsh.ADD_SAFETY_WARNING(e) | — | { safety_warning_type: a._j.STRANGER_DANGER } | модуль 544231 (`../modules/web.7313b47fcaa51471/544231.js`):12 |
| POST | s.Rsh.SAFETY_WARNING_FALSE_POSITIVE(e) | — | — | модуль 544231 (`../modules/web.7313b47fcaa51471/544231.js`):22 |
| GET | t | i | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):36 |
| GET | t | n | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):79 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_LAUNCH_ANNOUNCEMENT | — | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):126 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONTS_ALL(e) | — | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):167 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_ANNOUNCEMENT(e) | — | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):191 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_CONFIG | — | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):251 |
| GET | E.Rsh.SOCIAL_LAYER_STOREFRONT_BY_ID(e, t) | n | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):307 |
| POST | E.Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU_ELIGIBILITY(e, t) | — | — | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`):356 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(i) | — | { suppress: t, request_to_speak_timestamp: null, channel_id: e.id, ...(n ? { silent: n } : {}), } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):33 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(i, t) | — | { suppress: n, channel_id: e.id } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):48 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n) | — | { request_to_speak_timestamp: t ? new Date().toISOString() : null, channel_id: e.id, } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):70 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n, t) | — | { suppress: !1, request_to_speak_timestamp: new Date().toISOString(), channel_id: e.id, } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):93 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(t) | — | { suppress: !0, channel_id: e.id, self_video: !1, self_stream: !1 } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):114 |
| PATCH | m.Rsh.UPDATE_VOICE_STATE(n, e.id) | — | { suppress: !0, channel_id: t.id, self_video: !1, self_stream: !1 } | модуль 849736 (`../modules/web.7313b47fcaa51471/849736.js`):141 |
| DELETE | r.Rsh.STAGE_INSTANCE(e) | — | — | модуль 602146 (`../modules/web.7313b47fcaa51471/602146.js`):10 |
| PATCH | r.Rsh.STAGE_INSTANCE(e) | — | { topic: t, privacy_level: n } | модуль 602146 (`../modules/web.7313b47fcaa51471/602146.js`):14 |
| POST | r.Rsh.STAGE_INSTANCES | — | { channel_id: e, topic: t, privacy_level: n, guild_scheduled_event_id: s, send_start_notification: a, } | модуль 602146 (`../modules/web.7313b47fcaa51471/602146.js`):23 |
| GET | E.Rsh.STOREFRONT_PROMOTIONS | { application_ids: e, ...(null != t ? { promotion_id_override: t } : {}) } | — | модуль 828596 (`../modules/web.7313b47fcaa51471/828596.js`):30 |
| GET | E.Rsh.STOREFRONT_PRICES | { ...(null != a ? { application_id: a } : { sku_ids: n }), country_code: s.A.ipCountryCode ?? void 0, ...(null != e ? { promotion_id_override: e } : {}), } | — | модуль 828596 (`../modules/web.7313b47fcaa51471/828596.js`):85 |
| POST | E.Rsh.STOREFRONT_PROMOTION_CLAIM(e) | — | {} | модуль 828596 (`../modules/web.7313b47fcaa51471/828596.js`):115 |
| GET | "/users/@me/affinities/channels" | — | — | модуль 863922 (`../modules/web.7313b47fcaa51471/863922.js`):164 |
| PUT | a.Rsh.TUTORIAL_INDICATOR(e) | — | — | модуль 787541 (`../modules/web.7313b47fcaa51471/787541.js`):15 |
| POST | a.Rsh.TUTORIAL_INDICATORS_SUPPRESS | — | — | модуль 787541 (`../modules/web.7313b47fcaa51471/787541.js`):22 |
| PATCH | l.Rsh.SELF_APPLICATION_IDENTITY_CONFIG(e, t) | — | n | модуль 201718 (`../modules/web.7313b47fcaa51471/201718.js`):31 |
| PUT | r | — | e | модуль 958805 (`../modules/web.7313b47fcaa51471/958805.js`):55 |
| GET | _.Rsh.VIDEO_FILTER_ASSETS | — | — | модуль 352430 (`../modules/web.7313b47fcaa51471/352430.js`):33 |
| POST | _.Rsh.VIDEO_FILTER_ASSETS | — | { type: t, asset: e, last_used: n?.toISOString() } | модуль 352430 (`../modules/web.7313b47fcaa51471/352430.js`):41 |
| DELETE | _.Rsh.VIDEO_FILTER_ASSET(e.id) | — | — | модуль 352430 (`../modules/web.7313b47fcaa51471/352430.js`):55 |
| POST | _.Rsh.VIDEO_FILTER_ASSET_LAST_USED(e.id) | — | — | модуль 352430 (`../modules/web.7313b47fcaa51471/352430.js`):71 |
| POST | u.Rsh.CALL_RING(t) | — | { recipients: e } | модуль 470710 (`../modules/web.7313b47fcaa51471/470710.js`):94 |
| GET | `https://api.twitch.tv/helix${e}` | t | — | модуль 794383 (`../modules/web.7313b47fcaa51471/794383.js`):25 |
| GET | "https://www.googleapis.com/youtube/v3/liveBroadcasts" | { part: "id,snippet", broadcastStatus: "active", broadcastType: "all" } | — | модуль 794383 (`../modules/web.7313b47fcaa51471/794383.js`):93 |
| POST | I.Rsh.APPLICATION_EXTERNAL_ASSETS(e) | — | { urls: n } | модуль 913659 (`../modules/web.7313b47fcaa51471/913659.js`):15 |
| GET | I.Rsh.APPLICATION_ASSETS(e) | — | — | модуль 913659 (`../modules/web.7313b47fcaa51471/913659.js`):188 |
| GET | c.Rsh.BILLING_STRIPE_PAYMENT_INTENTS(e) | — | — | модуль 558740 (`../modules/web.7313b47fcaa51471/558740.js`):100 |

## Раскрытые локальные helpers и query

Следующая таблица дополнительно прослеживает локальные переменные и вызовы helper. Буквальные пути по-прежнему неизвестны.

| Метод | Символ URL / вызов | Query / тело | Источник |
|---|---|---|---|
| POST | Rsh.CONJURE_PROJECT_WS_TICKET(projectId) | Query нет; body undefined: helper o вызывается без второго аргумента | модуль 382541 (`../modules/web.7313b47fcaa51471/382541.js`), Et/dv |
| POST | Rsh.CONJURE_PROJECT_REMIX_TICKET(projectId) | Query нет; body — второй аргумент экспортированного gA, вложенная схема неизвестна | модуль 382541, gA |
| GET | Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT(guildId) / Rsh.SOCIAL_LAYER_STOREFRONT_BY_APPLICATION_ID(applicationId) | Query: test_mode=true при Fs(applicationId); promotion_id_override если не null; with_google_sku_ids=true по настройке. Body нет | модуль 733391 (`../modules/web.7313b47fcaa51471/733391.js`), helper m, Rw/ap |
| GET | Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU_BY_APPLICATION_ID(appId,skuId) / Rsh.SOCIAL_LAYER_APPLICATION_STOREFRONT_SKU(appId,skuId) | Query: with_google_sku_ids=true по опции; country_code если helper uJ(countryCode) ложен; payment_gateway если не null; promotion_id_override если не null. Body нет | модуль 733391, helper g, Pp/qf |
| GET | Rsh.SOCIAL_LAYER_STOREFRONT_BY_ID(appId,storefrontId) | Query: test_mode=true при Fs(appId); promotion_id_override если не null. Body нет | модуль 733391, d8 |

## Границы покрытия

Создание и отправка сообщений, ack, загрузка вложений и поиск могут находиться в смешанных исключённых модулях. Отсутствие строки в каталоге не означает отсутствия функции клиента. Символические URL не позволяют доказать версию API, полное дерево путей и базовый адрес. Наблюдаемые вызовы `get/post/put/patch/del` не охватывают динамические имена методов, отдельные транспортные библиотеки и WASM.
