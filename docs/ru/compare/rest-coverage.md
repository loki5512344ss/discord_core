# Сверка REST: веб, Phoenix и discord_core — часть A

Дата: 12 декабря 2026. Часть A — статическое исследование, не ревью. Исходные статусы A сохранены для сравнения; итоговые изменения B перечислены отдельно ниже.

## Метод и пределы доказательств

Проверены все **348 строк вызовов** `web/docs/rest-calls.tsv` (строки файла 2–349). Это число call sites, а не уникальных методов/путей; повторные вызовы не устранены. ID W001 соответствует строке 2 TSV, W348 — строке 349. Полный учёт приведён в приложении. Исходная рубрикация rest-routes.md не использована для арифметики: она относит, например, служебные ACK к каналам, а запрещённые функции к сообщениям. Здесь каждый вызов отнесён ровно к одной области.

`W` — точный метод/query/body из TSV и ссылка на модуль. `U` — только самостоятельная строка REST-пути модуля 652215; JS не исполнялся. Фильтр принимает прямое значение/стрелку с единственным строковым литералом, простыми `${identifier}` и безопасным REST-root; выражения, составные/смешанные шаблоны пропускаются. Тело модуля и окружающий код не публикуются. Извлечён **91 безопасный символ с самостоятельным REST-шаблоном**, U найден для **115 разрешённых call sites**. Это не полное восстановление справочника URL. Разрешённые символы без безопасного U остаются символами.

`F` — запись функции в `functions.tsv` и исходный `discord/crates/http/src/routes/*.rs`; одна запись не равна endpoint: возможны несколько функций на маршрут и общие функции. Всего **413 записей, 108 уникальных route source files**. Их рубрикация ниже — по принадлежности файла, не по восстановленной семантике каждой функции. `S` — только наличие заранее выбранного безопасного фрагмента в `phx.strings`, без окружающих склеенных строк. S не доказывает метод, JSON, query или привязку к F.

`P` — фактически установленные форматы путей из локального http-routes.md: `/channels/{c}/threads`, `/channels/{c}/messages/{m}/threads`, `/channels/{c}/thread-members/@me/settings`, `/channels/{c}`. Это **4 формата путей**, а не 4 доказанных контракта method+path. Только первые два имеют документированный POST, метод не восстановлен из бинарного enum. Третий — функция settings; четвёртый — общий канал с неизвестной операцией. Ни один JSON/query Phoenix в этом отчёте не объявлен восстановленным.

`D-кэш` — docs.discord.food, уже процитированная в локальном http-routes.md (11 декабря); `D-память` — знание схемы по памяти, **без новой проверки страницы/даты/текущей серверной обязательности**. Ссылки D-память служат ориентирами, а не доказательством чтения страницы в этой сессии. Для остальных узких маршрутов карта области F не превращается в доказанное пересечение: они явно названы кандидатами. `—` в query/body означает отсутствие ключа в конкретном объекте вызова; переменные и spread не восстановлены и не заменены выдуманной схемой.

## Подсчёты по областям

| Область | Веб: call sites | Phoenix: записи F | Phoenix: файлов F | Установлено форматов P | Ядро на исходном снимке / пробелы |
|---|---|---|---|---|---|
| Сообщения | 19 | 16 | 7 | 0 | methods.rs: edit_message, delete_message, upload_attachment, trigger_typing; client.rs: messages(limit), send_message(content). Нет mentions, saved/scheduled, refresh URLs; history before/after/around и reply не поддержаны. |
| Каналы | 4 | 2 | 1 | 1 | client.rs channels(guild); нет GET/PATCH/DELETE отдельного канала. |
| Гильдии | 38 | 50 | 7 | 0 | client.rs guilds, channels; нет basic/leave/events/vanity/widget. |
| Участники и роли | 6 | 11 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| ЛС и группы | 0 | 8 | 2 | 0 | create_dm, list_dms; нет управления group recipients. |
| Друзья и отношения | 3 | 5 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Профили | 11 | 11 | 3 | 0 | client.rs current_user; нет изменения текущего пользователя и профиля произвольного пользователя. |
| Приглашения | 2 | 3 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Закрепы | 0 | 0 | 0 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Эмодзи и стикеры | 9 | 6 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Уведомления и мьют | 4 | 4 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Прочитанное | 0 | 2 | 1 | 0 | ack_message; нет bulk ack. |
| Голос/звонки | 21 | 24 | 8 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Поиск | 0 | 3 | 1 | 0 | search_messages, 2 scope, ограниченный query; нет thread search. |
| Треды | 20 | 7 | 2 | 3 | create_thread (2 пути), join_thread PUT, leave_thread DELETE; нет PATCH каналов/настроек участника, bulk/search/forum tags. |
| Реакции | 0 | 0 | 0 | 0 | add_reaction, remove_reaction, list_reactors (обычные type=0); нет удаления чужой реакции. |
| Настройки | 2 | 2 | 1 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Прочее | 35 | 89 | 27 | 0 | Специализированных методов в methods.rs/client.rs нет. |
| Пропущено | 174 | 170 | 43 | 0 | пропущено |


Итоги: 348 call sites; 413 F; 108 файлов F; 4 P. Нулевые F у реакций и закрепов **не означают отсутствия** реализации: выделенного source file с таким названием нет. guild_admin/moderation/account могут содержать несколько областей. Счётчик «веб» не включает пути из одного только U, которых нет в 348. Раздел «пропущено» содержит только учёт исключённых записей; контракты этих областей не извлекались.

## Приоритетные пересечения и явно ограниченные кандидаты

P1 — основные операции чата, P2 — удобства и управление, P3 — второстепенное. Таблица сохраняет все разрешённые call sites, поэтому в ней видны и не доказанные кандидаты: **строки с «пересечение не доказано» и «Кандидат» не входят в подтверждённое пересечение**. Повторы намеренно оставлены для полного покрытия query/body. Для строк D-память подтверждено совпадение известного endpoint с U/W, но современная схема docs не перепроверена.

| ID / приоритет | Метод W | Путь U / выражение W | Query W | Body W | Источники и уровень пересечения | Статус ядра A |
|---|---|---|---|---|---|---|
| W011 P3 | GET | `https://cdn.discordapp.com/changelogs/config_${e}.json?${o()}` (U не получен) | — | — | веб: модуль 256311: `../web/modules/web.7313b47fcaa51471/256311.js#L32`; Путь не восстановлен; пересечение не доказано | Нет |
| W012 P3 | GET | `https://cdn.discordapp.com/changelogs/${s}/${e}/${t}.json${d}` (U не получен) | — | — | веб: модуль 256311: `../web/modules/web.7313b47fcaa51471/256311.js#L44`; Путь не восстановлен; пересечение не доказано | Нет |
| W013 P1 | PATCH | /guilds/${e}/members/${t}/nick | — | { nick: l } | веб: модуль 715943: `../web/modules/web.7313b47fcaa51471/715943.js#L9`; U; D-память: guild | Нет |
| W014 P1 | PATCH | /channels/${e} | — | { name: n, type: o, position: c, topic: u, bitrate: _, user_limit: E, nsfw: A, flags: f, permission_overwrites: h, rate_limit_per_user: I, default_thread_rate_limit_per_user: p, default_auto_archive_duration: m, template: g, rtc_region: S, video_quality_mode: N, auto_archive_duration: C, locked: O, invitable: R, default_reaction_emoji: null != T ? { emoji_id: T?.emojiId, emoji_name: T?.emojiName } : null === T ? null : void 0, available_tags: y?.map((e) => ({ id: e.id, name: e.name, emoji_id: e.emojiId, emoji_name: e.emojiName, moderated: e.moderated, })), default_sort_order: L, default_forum_layout: b, default_tag_setting: D, icon_emoji: null != v ? { id: v.id, name: v.name } : null === v ? null : void 0, theme_color: P, application_id: M, } | веб: модуль 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L111`; U; D-память: channel | Нет |
| W015 P1 | DELETE | /channels/${e} | — | — | веб: модуль 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L166`; U; D-память: channel | Нет |
| W016 P3 | PUT | /channels/${e}/voice-status | — | { status: t } | веб: модуль 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L188`; U; D-память: прочее | Нет |
| W017 P3 | DELETE | /channels/${e}/linked-lobby | — | — | веб: модуль 435183: `../web/modules/web.7313b47fcaa51471/435183.js#L195`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W029 P2 | GET | /users/@me/mentions | { before: t, limit: n, guild_id: s, roles: l, everyone: o, feature: d } | — | веб: модуль 378939: `../web/modules/web.7313b47fcaa51471/378939.js#L37`; U; D-память: message | Нет |
| W030 P2 | DELETE | /users/@me/mentions/${e} | — | — | веб: модуль 378939: `../web/modules/web.7313b47fcaa51471/378939.js#L60`; U; D-память: message | Нет |
| W031 P1 | PATCH | /users/@me/notification-settings | — | { flags: a } | веб: модуль 832712: `../web/modules/web.7313b47fcaa51471/832712.js#L141`; U; D-память: прочее | Нет |
| W033 P3 | PATCH | /users/@me | — | e | веб: модуль 631670: `../web/modules/web.7313b47fcaa51471/631670.js#L17`; U; D-память: user | Нет отдельного метода; current_user — только GET |
| W036 P3 | GET | /guilds/${e}/webhooks | — | — | веб: модуль 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L18`; U; D-память: guild | Нет |
| W037 P3 | GET | /channels/${e}/webhooks | — | — | веб: модуль 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L34`; U; D-память: прочее | Нет |
| W038 P3 | POST | /channels/${e}/webhooks | — | { name: n } | веб: модуль 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L51`; U; D-память: прочее | Нет |
| W039 P3 | DELETE | o.Rsh.WEBHOOK(t) (U не получен) | — | — | веб: модуль 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L83`; Путь не восстановлен; пересечение не доказано | Нет |
| W040 P3 | PATCH | o.Rsh.WEBHOOK(t) (U не получен) | — | n | веб: модуль 824953: `../web/modules/web.7313b47fcaa51471/824953.js#L89`; Путь не восстановлен; пересечение не доказано | Нет |
| W042 P3 | POST | `http://127.0.0.1:${this.port}/rpc?v=${c.dL4}` (U не получен) | — | { cmd: e, args: t, evt: n, nonce: (0, l.A)() } | веб: модуль 129014: `../web/modules/web.7313b47fcaa51471/129014.js#L99`; Путь не восстановлен; пересечение не доказано | Нет |
| W053 P3 | POST | E.Rsh.INTERACTIONS (U не получен) | — | { type: a.G.APPLICATION_COMMAND_AUTOCOMPLETE, application_id: e.applicationId, guild_id: t.guild?.id, channel_id: t.channel.id, session_id: o.default.getSessionId(), data: n, nonce: f, } | веб: модуль 721768: `../web/modules/web.7313b47fcaa51471/721768.js#L75`; Путь не восстановлен; пересечение не доказано | Нет |
| W067 P3 | GET | `${location.protocol}//${location.host}/assets/version.${window.GLOBAL_ENV.RELEASE_CHANNEL}.json` (U не получен) | { _: (Date.now() / 1e3 / 60 / 5) \| 0 } | — | веб: модуль 578152: `../web/modules/web.7313b47fcaa51471/578152.js#L348`; Путь не восстановлен; пересечение не доказано | Нет |
| W068 P3 | GET | /users/${e}/badges | — | — | веб: модуль 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L27`; U; D-память: user | Нет |
| W069 P3 | GET | /users/${e}/badges/${t} | — | — | веб: модуль 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L65`; U; D-память: user | Нет |
| W070 P3 | GET | /users/${e}/badges/${t} | { with_progress: !1 } | — | веб: модуль 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L89`; U; D-память: user | Нет |
| W071 P3 | POST | /users/@me/badges/${e}/acknowledge | — | — | веб: модуль 682618: `../web/modules/web.7313b47fcaa51471/682618.js#L141`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W078 P3 | GET | r.GP(e) (U не получен) | — | — | веб: модуль 380610: `../web/modules/web.7313b47fcaa51471/380610.js#L54`; Путь не восстановлен; пересечение не доказано | Нет |
| W079 P3 | GET | r.GP(t) (U не получен) | — | — | веб: модуль 380610: `../web/modules/web.7313b47fcaa51471/380610.js#L84`; Путь не восстановлен; пересечение не доказано | Нет |
| W083 P3 | GET | E.Rsh.CLIPS_MODULE_ASSETS (U не получен) | { model_set_version: "3" } | — | веб: модуль 160759: `../web/modules/web.7313b47fcaa51471/160759.js#L74`; Путь не восстановлен; пересечение не доказано | Нет |
| W084 P3 | GET | d.Rsh.CLIPS_AUTOCLIPS_GAME_CAPABILITIES(e) (U не получен) | — | — | веб: модуль 564973: `../web/modules/web.7313b47fcaa51471/564973.js#L21`; Путь не восстановлен; пересечение не доказано | Нет |
| W105 P3 | GET | /users/@me/connections | — | — | веб: модуль 888363: `../web/modules/web.7313b47fcaa51471/888363.js#L11`; U; D-память: user | Нет |
| W107 P3 | DELETE | l.Rsh.DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY(e.id) (U не получен) | — | — | веб: модуль 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L16`; Путь не восстановлен; пересечение не доказано | Нет |
| W108 P3 | POST | l.Rsh.MY_SPOTIFY_CONTENT_INVENTORY (U не получен) | — | { connection_id: e, tracks: [t] } | веб: модуль 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L33`; Путь не восстановлен; пересечение не доказано | Нет |
| W109 P3 | GET | l.Rsh.CONTENT_INVENTORY_OUTBOX(e) (U не получен) | — | — | веб: модуль 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L46`; Путь не восстановлен; пересечение не доказано | Нет |
| W110 P3 | GET | l.Rsh.MY_CONTENT_INVENTORY(t) (U не получен) | { for_game_profile: n === s.X1.GAME_PROFILE_FEED, feature: r } | — | веб: модуль 86070: `../web/modules/web.7313b47fcaa51471/86070.js#L67`; Путь не восстановлен; пересечение не доказано | Нет |
| W111 P3 | PATCH | d.Rsh.MY_CONTENT_INVENTORY_APPLICATION(e) (U не получен) | — | t | веб: модуль 13591: `../web/modules/web.7313b47fcaa51471/13591.js#L20`; Путь не восстановлен; пересечение не доказано | Нет |
| W113 P3 | POST | /users/@me/guilds/${e}/member/ack-dm-upsell-settings | — | — | веб: модуль 959702: `../web/modules/web.7313b47fcaa51471/959702.js#L35`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W114 P3 | GET | (0, a.s)(o(e)) (U не получен) | — | — | веб: модуль 559447: `../web/modules/web.7313b47fcaa51471/559447.js#L25`; Путь не восстановлен; пересечение не доказано | Нет |
| W115 P2 | GET | c.Rsh.EMOJI_PACKS (U не получен) | — | — | веб: модуль 156880: `../web/modules/web.7313b47fcaa51471/156880.js#L21`; Путь не восстановлен; пересечение не доказано | Нет |
| W116 P2 | GET | /emojis/${e}/source | — | — | веб: модуль 624793: `../web/modules/web.7313b47fcaa51471/624793.js#L15`; U; D-память: прочее | Нет |
| W117 P2 | GET | /guilds/${e}/top-emojis | — | — | веб: модуль 451731: `../web/modules/web.7313b47fcaa51471/451731.js#L14`; U; D-память: прочее | Нет |
| W124 P2 | POST | /channels/${e}/tags | — | { name: e.name, emoji_id: e.emojiId, emoji_name: null != e.emojiId ? void 0 : e.emojiName, moderated: e.moderated, } | веб: модуль 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L33`; U; D-память: channel | Нет |
| W125 P2 | PUT | /channels/${e}/tags/${t} | — | { name: e.name, emoji_id: e.emojiId, emoji_name: null == e.emojiId ? e.emojiName : void 0, moderated: e.moderated, } | веб: модуль 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L44`; U; D-память: channel | Нет |
| W126 P2 | DELETE | /channels/${e}/tags/${t} | — | — | веб: модуль 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L57`; U; D-память: channel | Нет |
| W127 P1 | PATCH | /channels/${e} | — | { applied_tags: t } | веб: модуль 919577: `../web/modules/web.7313b47fcaa51471/919577.js#L62`; U; D-память: channel | Нет |
| W128 P2 | POST | /channels/${e}/post-data | — | { thread_ids: t } | веб: модуль 473503: `../web/modules/web.7313b47fcaa51471/473503.js#L87`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W130 P2 | GET | /friend-suggestions | — | — | веб: модуль 38910: `../web/modules/web.7313b47fcaa51471/38910.js#L13`; U; D-память: прочее | Нет |
| W131 P2 | DELETE | /friend-suggestions/${e} | — | — | веб: модуль 38910: `../web/modules/web.7313b47fcaa51471/38910.js#L20`; U; D-память: прочее | Нет |
| W132 P3 | GET | /games | { game_ids: e } | — | веб: модуль 920495: `../web/modules/web.7313b47fcaa51471/920495.js#L12`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W133 P3 | GET | /games/autocomplete | { q: n, filter_group: t } | — | веб: модуль 518805: `../web/modules/web.7313b47fcaa51471/518805.js#L28`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W141 P3 | GET | _.Rsh.GUILD_DISCOVERY (U не получен) | r.As({ offset: 0, limit: a.FEATURED_DEFAULT_LIMIT }) | — | веб: модуль 808097: `../web/modules/web.7313b47fcaa51471/808097.js#L37`; Путь не восстановлен; пересечение не доказано | Нет |
| W142 P3 | GET | _.Rsh.GUILD_DISCOVERY (U не получен) | r.As({ categories: [t] }) | — | веб: модуль 808097: `../web/modules/web.7313b47fcaa51471/808097.js#L68`; Путь не восстановлен; пересечение не доказано | Нет |
| W143 P3 | GET | /guilds/${e}/basic | — | — | веб: модуль 832286: `../web/modules/web.7313b47fcaa51471/832286.js#L17`; U; D-память: guild | Нет |
| W144 P3 | POST | /guilds/${e}/auto-moderation/rules/validate | — | t | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L97`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W145 P3 | POST | /guilds/${e}/auto-moderation/rules | — | t | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L111`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W146 P3 | PATCH | /guilds/${e}/auto-moderation/rules/${t} | — | t | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L124`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W147 P3 | DELETE | /guilds/${e}/auto-moderation/rules/${t} | — | — | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L134`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W148 P3 | GET | /guilds/${e}/auto-moderation/rules | — | — | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L139`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W149 P3 | POST | /guilds/${e}/auto-moderation/alert-action | — | { message_id: e, channel_id: t.id, alert_action_type: n } | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L144`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W150 P3 | POST | /guilds/${e}/auto-moderation/clear-mention-raid | — | — | веб: модуль 179832: `../web/modules/web.7313b47fcaa51471/179832.js#L159`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W151 P1 | PATCH | /guilds/${e}/members/@me | — | f | веб: модуль 159001: `../web/modules/web.7313b47fcaa51471/159001.js#L38`; U; D-память: guild | Нет |
| W152 P1 | PATCH | /guilds/${e}/members/@me | — | t | веб: модуль 445077: `../web/modules/web.7313b47fcaa51471/445077.js#L23`; U; D-память: guild | Нет |
| W153 P3 | GET | _.Rsh.GUILD_JOIN_REQUESTS(t) (U не получен) | { status: n, limit: l, before: a, after: s } | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L32`; Путь не восстановлен; пересечение не доказано | Нет |
| W154 P3 | GET | _.Rsh.GUILD_JOIN_REQUESTS_FOR_USER(e, t) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L59`; Путь не восстановлен; пересечение не доказано | Нет |
| W155 P3 | POST | _.Rsh.GUILD_JOIN_REQUEST_ACK(e, t) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L76`; Путь не восстановлен; пересечение не доказано | Нет |
| W156 P3 | DELETE | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L87`; Путь не восстановлен; пересечение не доказано | Нет |
| W157 P3 | PATCH | _.Rsh.GUILD_JOIN_REQUEST(e, n) (U не получен) | — | { action: s, rejection_reason: l } | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L103`; Путь не восстановлен; пересечение не доказано | Нет |
| W158 P3 | POST | _.Rsh.GUILD_MEMBER_REQUEST_TO_JOIN(e) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L125`; Путь не восстановлен; пересечение не доказано | Нет |
| W159 P3 | GET | _.Rsh.USER_JOIN_REQUEST_GUILDS (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L138`; Путь не восстановлен; пересечение не доказано | Нет |
| W160 P3 | GET | _.Rsh.JOIN_REQUEST(e) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L169`; Путь не восстановлен; пересечение не доказано | Нет |
| W161 P3 | POST | _.Rsh.JOIN_REQUEST_INTERVIEW(e) (U не получен) | — | — | веб: модуль 624458: `../web/modules/web.7313b47fcaa51471/624458.js#L178`; Путь не восстановлен; пересечение не доказано | Нет |
| W162 P2 | POST | /guilds/${e}/members-search | — | n | веб: модуль 300649: `../web/modules/web.7313b47fcaa51471/300649.js#L20`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W180 P3 | POST | /guilds/${e}/rooms/${t}/update | — | n | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L56`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W181 P3 | POST | /guilds/${e}/rooms/${t}/objects/${n}/update | — | i | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L130`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W182 P3 | POST | /guilds/${e}/rooms/${t}/objects | — | n | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L151`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W183 P3 | DELETE | /guilds/${e}/rooms/${t}/objects/${n} | — | i | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L164`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W184 P3 | GET | /guilds/${e}/rooms/${t} | — | — | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L174`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W185 P3 | POST | /guilds/${e}/rooms/${t}/connect | — | { position: u, seat: _ } | веб: модуль 303227: `../web/modules/web.7313b47fcaa51471/303227.js#L207`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W186 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | — | { status: f.XG.ACTIVE } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L23`; U; D-память: guild | Нет |
| W187 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | — | { status: f.XG.COMPLETED } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L29`; U; D-память: guild | Нет |
| W188 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | — | l | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L53`; U; D-память: guild | Нет |
| W189 P3 | POST | /guilds/${e}/scheduled-events | — | n | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L72`; U; D-память: guild | Нет |
| W190 P3 | PATCH | /guilds/${e}/scheduled-events/${t} | — | { status: f.XG.CANCELED } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L133`; U; D-память: guild | Нет |
| W191 P3 | DELETE | /guilds/${e}/scheduled-events/${t} | — | — | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L139`; U; D-память: guild | Нет |
| W192 P3 | GET | /users/@me/scheduled-events | { guild_ids: [e] } | — | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L141`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W193 P3 | PUT | h.Rsh.USER_GUILD_EVENT(n, e, t) (U не получен) | — | { response: a } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L164`; Путь не восстановлен; пересечение не доказано | Нет |
| W194 P3 | DELETE | h.Rsh.USER_GUILD_EVENT(n, e, t) (U не получен) | — | — | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L198`; Путь не восстановлен; пересечение не доказано | Нет |
| W195 P3 | GET | h.Rsh.GUILD_EVENT_USERS(n, e, t) (U не получен) | { limit: a, with_member: !0 } | — | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L234`; Путь не восстановлен; пересечение не доказано | Нет |
| W196 P3 | POST | /guilds/${e}/scheduled-events/${t}/exceptions | — | { original_scheduled_start_time: r, scheduled_start_time: a, scheduled_end_time: s, is_canceled: l, } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L257`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W197 P3 | PATCH | /guilds/${e}/scheduled-events/${t}/exceptions/${n} | — | { scheduled_start_time: a, scheduled_end_time: s, is_canceled: l } | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L270`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W198 P3 | DELETE | /guilds/${e}/scheduled-events/${t}/exceptions/${n} | — | — | веб: модуль 496092: `../web/modules/web.7313b47fcaa51471/496092.js#L277`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W199 P2 | GET | /guilds/${e}/roles/member-counts | — | — | веб: модуль 545868: `../web/modules/web.7313b47fcaa51471/545868.js#L21`; U; D-память: guild | Нет |
| W200 P2 | GET | /guilds/${e}/roles/${t}/member-ids | — | — | веб: модуль 545868: `../web/modules/web.7313b47fcaa51471/545868.js#L39`; U; D-память: guild | Нет |
| W201 P3 | GET | /guilds/${e}/widget | — | — | веб: модуль 794967: `../web/modules/web.7313b47fcaa51471/794967.js#L13`; U; D-память: guild | Нет |
| W202 P3 | GET | /guilds/${e}/integrations | { include_applications: !0, include_role_connections_metadata: !0 } | — | веб: модуль 794967: `../web/modules/web.7313b47fcaa51471/794967.js#L27`; U; D-память: guild | Нет |
| W203 P2 | GET | /guilds/${e}/vanity-url | — | — | веб: модуль 310527: `../web/modules/web.7313b47fcaa51471/310527.js#L11`; U; D-память: guild | Нет |
| W204 P2 | PATCH | /guilds/${e}/vanity-url | — | { code: t } | веб: модуль 310527: `../web/modules/web.7313b47fcaa51471/310527.js#L29`; U; D-память: guild | Нет |
| W205 P3 | PUT | /users/@me/clan | — | { identity_guild_id: e, identity_enabled: t } | веб: модуль 933725: `../web/modules/web.7313b47fcaa51471/933725.js#L13`; U; D-память: user | Нет |
| W207 P3 | POST | g.Rsh.GRAVITY_TOPIC_GUILDS (U не получен) | — | { category_ids: e, offset: t } | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L92`; Путь не восстановлен; пересечение не доказано | Нет |
| W208 P3 | GET | /users/@me/gravity-icymi | d.toString() | — | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L225`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W209 P3 | GET | /users/@me/gravity-icymi | { refresh: i } | — | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L328`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W210 P3 | POST | /guilds/gravity-join | — | { guild_ids: e, location: t } | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L351`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W211 P3 | POST | g.Rsh.GRAVITY_ITEMS_HYDRATE (U не получен) | — | { message_items: [{ channel_id: e, message_id: t }], activity_items: [] } | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L365`; Путь не восстановлен; пересечение не доказано | Нет |
| W212 P3 | POST | g.Rsh.GRAVITY_ITEMS_HYDRATE (U не получен) | — | { message_items: i, activity_items: r } | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L397`; Путь не восстановлен; пересечение не доказано | Нет |
| W213 P3 | GET | g.Rsh.GRAVITY_CUSTOM_SCORES (U не получен) | — | — | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L420`; Путь не восстановлен; пересечение не доказано | Нет |
| W214 P3 | GET | g.Rsh.GRAVITY_RECOMMENDED_GUILDS (U не получен) | — | — | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L429`; Путь не восстановлен; пересечение не доказано | Нет |
| W215 P3 | GET | /users/@me/gravity-attachments | — | — | веб: модуль 4106: `../web/modules/web.7313b47fcaa51471/4106.js#L443`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W216 P2 | GET | /channels/${e}/messages/${t}/interaction-data | — | — | веб: модуль 706727: `../web/modules/web.7313b47fcaa51471/706727.js#L21`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W217 P3 | POST | h.Rsh.INTERACTIONS (U не получен) | — | S | веб: модуль 964363: `../web/modules/web.7313b47fcaa51471/964363.js#L101`; Путь не восстановлен; пересечение не доказано | Нет |
| W218 P1 | DELETE | /users/@me/guilds/${e} | — | { lurking: !0 } | веб: модуль 854492: `../web/modules/web.7313b47fcaa51471/854492.js#L18`; U; D-память: guild | Нет |
| W219 P2 | POST | /attachments/refresh-urls | — | { attachment_urls: [e] } | веб: модуль 679164: `../web/modules/web.7313b47fcaa51471/679164.js#L68`; U; D-память: message | Нет |
| W256 P3 | GET | `https:${window.GLOBAL_ENV.RTC_LATENCY_ENDPOINT}?v=${e}` (U не получен) | — | — | веб: модуль 36851: `../web/modules/web.7313b47fcaa51471/36851.js#L42`; Путь не восстановлен; пересечение не доказано | Нет |
| W257 P2 | GET | /users/@me/saved-messages | { bookmark_ids: !0 } | — | веб: модуль 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L20`; U; D-память: message | Нет |
| W258 P2 | GET | /users/@me/saved-messages/bookmarks | { before: n ?? void 0, limit: 25 } | — | веб: модуль 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L69`; U; D-память: message | Нет |
| W259 P2 | DELETE | /users/@me/saved-messages/${e}/${t} | — | — | веб: модуль 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L91`; U; D-память: message | Нет |
| W260 P2 | PUT | /users/@me/saved-messages/${e}/${t} | — | { due_at: e.dueAt, source: e.source } | веб: модуль 216623: `../web/modules/web.7313b47fcaa51471/216623.js#L99`; U; D-память: message | Нет |
| W261 P2 | PATCH | /users/@me/scheduled-messages/${e} | — | { scheduled_timestamp: n, content: e, flags: c } | веб: модуль 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L21`; U; D-память: message | Нет |
| W262 P2 | POST | /users/@me/scheduled-messages/${e}/send | — | — | веб: модуль 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L46`; U; D-память: message | Нет |
| W263 P2 | DELETE | /users/@me/scheduled-messages/${e} | — | — | веб: модуль 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L64`; U; D-память: message | Нет |
| W264 P2 | POST | /users/@me/scheduled-messages | — | { channel_id: t, content: i.content, scheduled_timestamp: n, flags: i.flags, message_reference: i.message_reference, allowed_mentions: i.allowed_mentions, sticker_ids: i.sticker_ids, poll: i.poll, attachments: i.attachments ?? [], } | веб: модуль 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L83`; U; D-память: message | Нет |
| W265 P2 | GET | /users/@me/scheduled-messages | — | — | веб: модуль 151282: `../web/modules/web.7313b47fcaa51471/151282.js#L120`; U; D-память: message | Нет |
| W278 P3 | GET | /guilds/${e}/top-soundboard-sounds | — | — | веб: модуль 105415: `../web/modules/web.7313b47fcaa51471/105415.js#L131`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W280 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(i) (U не получен) | — | { suppress: t, request_to_speak_timestamp: null, channel_id: e.id, ...(n ? { silent: n } : {}), } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L33`; Путь не восстановлен; пересечение не доказано | Нет |
| W281 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(i, t) (U не получен) | — | { suppress: n, channel_id: e.id } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L48`; Путь не восстановлен; пересечение не доказано | Нет |
| W282 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n) (U не получен) | — | { request_to_speak_timestamp: t ? new Date().toISOString() : null, channel_id: e.id, } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L70`; Путь не восстановлен; пересечение не доказано | Нет |
| W283 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n, t) (U не получен) | — | { suppress: !1, request_to_speak_timestamp: new Date().toISOString(), channel_id: e.id, } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L93`; Путь не восстановлен; пересечение не доказано | Нет |
| W284 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(t) (U не получен) | — | { suppress: !0, channel_id: e.id, self_video: !1, self_stream: !1 } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L114`; Путь не восстановлен; пересечение не доказано | Нет |
| W285 P3 | PATCH | m.Rsh.UPDATE_VOICE_STATE(n, e.id) (U не получен) | — | { suppress: !0, channel_id: t.id, self_video: !1, self_stream: !1 } | веб: модуль 849736: `../web/modules/web.7313b47fcaa51471/849736.js#L141`; Путь не восстановлен; пересечение не доказано | Нет |
| W286 P3 | DELETE | /stage-instances/${e} | — | — | веб: модуль 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L10`; U; D-память: прочее | Нет |
| W287 P3 | PATCH | /stage-instances/${e} | — | { topic: t, privacy_level: n } | веб: модуль 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L14`; U; D-память: прочее | Нет |
| W288 P3 | POST | /stage-instances | — | { channel_id: e, topic: t, privacy_level: n, guild_scheduled_event_id: s, send_start_notification: a, } | веб: модуль 602146: `../web/modules/web.7313b47fcaa51471/602146.js#L23`; U; D-память: прочее | Нет |
| W289 P2 | GET | /stickers/${e} | — | — | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L34`; U; D-память: прочее | Нет |
| W290 P2 | PATCH | /guilds/${e}/stickers/${t} | — | n | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L41`; U; D-память: guild | Нет |
| W291 P2 | GET | /sticker-packs | { locale: e } | — | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L55`; U; D-память: прочее | Нет |
| W292 P2 | GET | /guilds/${e}/stickers | — | — | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L63`; U; D-память: guild | Нет |
| W293 P2 | POST | /guilds/${e}/stickers | — | web === e.platform ? e.body : void 0 | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L76`; U; D-память: guild | Нет |
| W294 P2 | DELETE | /guilds/${e}/stickers/${t} | — | — | веб: модуль 631576: `../web/modules/web.7313b47fcaa51471/631576.js#L104`; U; D-память: guild | Нет |
| W298 P2 | GET | f.BVt.CHANNEL_SUMMARIES(e) (U не получен) | — | — | веб: модуль 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L23`; Путь не восстановлен; пересечение не доказано | Нет |
| W299 P2 | GET | f.BVt.CHANNEL_SUMMARY(e, t) (U не получен) | — | — | веб: модуль 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L55`; Путь не восстановлен; пересечение не доказано | Нет |
| W300 P2 | POST | f.BVt.USER_SUMMARIES (U не получен) | — | { channel_ids: e } | веб: модуль 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L109`; Путь не восстановлен; пересечение не доказано | Нет |
| W301 P2 | DELETE | f.BVt.CHANNEL_SUMMARY(e.channelId, e.id) (U не получен) | — | — | веб: модуль 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L129`; Путь не восстановлен; пересечение не доказано | Нет |
| W302 P2 | GET | /users/@me/affinities/channels (U не получен) | — | — | веб: модуль 863922: `../web/modules/web.7313b47fcaa51471/863922.js#L164`; Путь не восстановлен; пересечение не доказано | Нет |
| W303 P1 | GET | /channels/${e} | — | — | веб: модуль 353202: `../web/modules/web.7313b47fcaa51471/353202.js#L48`; U; D-память: channel | Нет |
| W304 P2 | POST | u.Rsh.THREADS_BULK (U не получен) | — | { thread_ids: n } | веб: модуль 353202: `../web/modules/web.7313b47fcaa51471/353202.js#L85`; Путь не восстановлен; пересечение не доказано | Нет |
| W305 P1 | PATCH | /channels/${e} | — | t | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L31`; U; D-память: channel | Нет PATCH; create_thread/join/leave не заменяют это |
| W306 P2 | POST | S.Rsh.THREAD_MEMBER(e.id) (U не получен) | { location: t } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L105`; Путь не восстановлен; пересечение не доказано | Нет |
| W307 P2 | POST | S.Rsh.THREAD_MEMBER(e.id, t) (U не получен) | { location: n } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L123`; Путь не восстановлен; пересечение не доказано | Нет |
| W308 P2 | DELETE | S.Rsh.THREAD_MEMBER(e.id) (U не получен) | { location: t } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L140`; Путь не восстановлен; пересечение не доказано | Нет |
| W309 P2 | DELETE | S.Rsh.THREAD_MEMBER(e, t) (U не получен) | { location: n } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L147`; Путь не восстановлен; пересечение не доказано | Нет |
| W310 P1 | PATCH | /channels/${e} | — | { auto_archive_duration: t } | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L153`; U; D-память: channel | Нет PATCH; create_thread/join/leave не заменяют это |
| W311 P1 | PATCH | /channels/${e} | — | i | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L172`; U; D-память: channel | Нет PATCH; create_thread/join/leave не заменяют это |
| W312 P1 | PATCH | /channels/${e} | — | { flags: e.flags & ~N.lx.PINNED } | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L185`; U; D-память: channel | Нет PATCH; create_thread/join/leave не заменяют это |
| W313 P1 | PATCH | /channels/${e} | — | { flags: t.flags \| N.lx.PINNED } | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L196`; U; D-память: channel | Нет PATCH; create_thread/join/leave не заменяют это |
| W314 P2 | PATCH | /channels/${e}/thread-members/@me/settings | — | t | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L218`; U; D-память: channel | Нет |
| W315 P2 | GET | /channels/${e}/threads/search | { archived: !0, sort_by: "last_message_time", sort_order: "desc", limit: 25, tag: s.size > 0 ? Array.from(s).join(",") : void 0, tag_setting: l, offset: o, } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L239`; U; D-память: channel | Нет |
| W316 P2 | GET | /channels/${e}/threads/search | { name: n, tag: o, tag_setting: l } | — | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L303`; U; D-память: channel | Нет |
| W317 P2 | POST | S.Rsh.AI_SUMMARIZE_THREAD(e.id) (U не получен) | — | { ephemeral: t ?? !0 } | веб: модуль 7909: `../web/modules/web.7313b47fcaa51471/7909.js#L324`; Путь не восстановлен; пересечение не доказано | Нет |
| W318 P3 | PUT | /tutorial/indicators/${e} | — | — | веб: модуль 787541: `../web/modules/web.7313b47fcaa51471/787541.js#L15`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W319 P3 | POST | /tutorial/indicators/suppress | — | — | веб: модуль 787541: `../web/modules/web.7313b47fcaa51471/787541.js#L22`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W320 P2 | GET | /users/@me/affinities/v2/users | — | — | веб: модуль 404885: `../web/modules/web.7313b47fcaa51471/404885.js#L16`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W323 P3 | PUT | /users/@me/widgets | — | { widgets: n } | веб: модуль 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L23`; U; D-память: user | Нет |
| W324 P3 | POST | /users/@me/widgets/clips/upload | — | { file_size: e.size } | веб: модуль 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L48`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W325 P3 | PUT | r (U не получен) | — | e | веб: модуль 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L55`; Путь не восстановлен; пересечение не доказано | Нет |
| W326 P3 | GET | /users/@me/widgets/suggested-games | — | — | веб: модуль 958805: `../web/modules/web.7313b47fcaa51471/958805.js#L71`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W327 P1 | PATCH | /users/@me/guilds/${e}/settings | — | t | веб: модуль 931260: `../web/modules/web.7313b47fcaa51471/931260.js#L20`; U; D-память: user | Нет |
| W328 P1 | PATCH | /users/@me/guilds/settings | — | { guilds: e } | веб: модуль 931260: `../web/modules/web.7313b47fcaa51471/931260.js#L50`; U; D-память: user | Нет |
| W329 P3 | GET | /users/@me/video-filters/assets | — | — | веб: модуль 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L33`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W330 P3 | POST | /users/@me/video-filters/assets | — | { type: t, asset: e, last_used: n?.toISOString() } | веб: модуль 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L41`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W331 P3 | DELETE | /users/@me/video-filters/assets/${e} | — | — | веб: модуль 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L55`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W332 P3 | POST | /users/@me/video-filters/assets/${e}/last-used | — | — | веб: модуль 352430: `../web/modules/web.7313b47fcaa51471/352430.js#L71`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W339 P3 | GET | /guilds/${e}/welcome-screen | — | — | веб: модуль 225315: `../web/modules/web.7313b47fcaa51471/225315.js#L13`; U; D-память: guild | Нет |
| W340 P3 | PATCH | /guilds/${e}/welcome-screen | — | { description: t.description, welcome_channels: t.channels, enabled: t.enabled } | веб: модуль 225315: `../web/modules/web.7313b47fcaa51471/225315.js#L39`; U; D-память: guild | Нет |
| W341 P1 | POST | /channels/${e}/call/ring | — | { recipients: e } | веб: модуль 470710: `../web/modules/web.7313b47fcaa51471/470710.js#L94`; U; D-память: прочее | Нет |
| W342 P3 | GET | `https://api.twitch.tv/helix${e}` (U не получен) | t | — | веб: модуль 794383: `../web/modules/web.7313b47fcaa51471/794383.js#L25`; Путь не восстановлен; пересечение не доказано | Нет |
| W343 P3 | GET | https://www.googleapis.com/youtube/v3/liveBroadcasts (U не получен) | { part: "id,snippet", broadcastStatus: "active", broadcastType: "all" } | — | веб: модуль 794383: `../web/modules/web.7313b47fcaa51471/794383.js#L93`; Путь не восстановлен; пересечение не доказано | Нет |
| W344 P3 | GET | /users/@me/affinities/guilds | — | — | веб: модуль 504047: `../web/modules/web.7313b47fcaa51471/504047.js#L37`; U; Кандидат; есть карта области Phoenix, контракт не установлен | Нет |
| W345 P1 | POST | /channels/${e}/typing | — | — | веб: модуль 741961: `../web/modules/web.7313b47fcaa51471/741961.js#L114`; U; D-память: channel | Есть trigger_typing (methods.rs:274) |


## Матрица Phoenix: проверенные безопасные фрагменты

Количество ниже — число вхождений точного фрагмента во всём `phx.strings`, **не число маршрутов**. Фрагменты проверялись точечным текстовым поиском; склеенное окружение не используется для восстановления схемы. F — только тематическая привязка, не доказанный вызов именно этого endpoint.

| Область | S: точный фрагмент | Вхождений | F: файлы-кандидаты |
|---|---|---|---|
| Каналы | /channels/ | 106 | threads.rs |
| Треды | /thread-members | 3 | threads.rs |
| Поиск тредов | /threads/search | 1 | search.rs threads.rs |
| Закрепы | /messages/pins | 2 | guild_admin.rs |
| Отложенные сообщения | /users/@me/scheduled-messages | 4 | scheduled_messages.rs |
| Сохранённые сообщения | /users/@me/saved-messages | 3 | saved_messages.rs |
| Упоминания | /users/@me/mentions | 2 | read_states.rs |
| Настройки уведомлений | /users/@me/notification-settings | 3 | settings.rs push.rs |
| Выход/настройки guild | /users/@me/guilds | 9 | guild_admin.rs settings.rs |
| Звонок | /call/ring | 1 | calls.rs |
| Статус голоса | /voice-status | 1 | calls.rs |
| Emoji | /top-emojis | 1 | expressions.rs |
| Поиск участников | /members-search | 1 | moderation.rs |
| Друзья | /friend-suggestions | 2 | relationships.rs |
| Отношения | /relationships | 13 | relationships.rs |
| Bulk ACK | /read-states/ack-bulk | 1 | read_states.rs |


## Отличия веба и Phoenix: что установлено и что не доказано

- **Thread-member:** W306–W309: POST/DELETE символ THREAD_MEMBER с query `location`. Безопасный U не извлечён: выражение пути сложнее принятого фильтра. D-кэш даёт PUT/DELETE `/channels/{c}/thread-members/@me`, ядро следует D. Phoenix P доказывает только settings-путь, а не join/leave. Поэтому POST vs PUT — наблюдаемое расхождение веба с D/ядром, **не доказанная ошибка Phoenix и не доказанное равенство путей**.
- **Настройки участника треда:** W314 PATCH + U `/channels/${e}/thread-members/@me/settings`; P Phoenix `0x165dfe82` совпадает по формату пути. Метод и тело Phoenix неизвестны; W body `t` не восстановлено. Это единственное точное приоритетное совпадение U с P settings; оно не подтверждает схему тела.
- **Канал:** GET W303, DELETE W015 и PATCH W014/W127/W305/W310–W313 используют один U `/channels/${e}`. Phoenix `0x165df229` подтверждает тот же общий формат, но не операцию. Нельзя говорить, что Phoenix поддерживает каждый из трёх методов на основании одной функции. PATCH веба содержит многие необязательные поля; сериализатор Phoenix не восстановлен.
- **Вступление/создание треда:** Phoenix P имеет пути создания из сообщения/без сообщения; соответствующих POST нет в 348. Это не отсутствие функции во всём веб-клиенте. Ядро поддерживает оба по D-кэш.
- **Выход guild:** W218 DELETE U `/users/@me/guilds/${e}` с `{lurking: !0}`. Это специальный lurker-вызов; по нему нельзя сделать `lurking=true` обязательным для обычного выхода. S `/users/@me/guilds` не доказывает body Phoenix.
- **Закрепы:** в U отдельного справочника присутствие не учитывается как W. В 348 нет list/pin/unpin сообщений. PATCH flags `PINNED` в модуле 7909 меняет флаг треда, не закреп сообщения. S `/messages/pins` не доказывает метод/актуальный ответ; старый `/pins` и новый `/messages/pins` нельзя объявлять взаимозаменяемыми.
- **Реакции:** 0 call sites в 348, несмотря на реализованные методы ядра и S `/reactions`. D-кэш использует `reaction_type` в DELETE; различие с Phoenix не установлено.
- **История/ответ/друзья/профиль/invite/bulk ack:** в 348 отсутствуют соответствующие обычные методы, даже если это полезно чат-клиенту, присутствует U/S либо F. Это самостоятельные кандидаты B, не пересечение W. GET friend-suggestions не равен GET relationships; PATCH ME не равен GET user profile; GUILD_VANITY_URL не равен accept invite.
- **Сохранённые/отложенные сообщения:** U и S подтверждают семейства путей, W — методы и тела. Ни F saved_messages.rs=1, ни F scheduled_messages.rs=2 не дают права считать соответственно 4 и 5 контрактов Phoenix восстановленными. Пустой body и spread в W не подтверждают обязательность полей на сервере.
- **Уведомления:** W327 вызывает USER_GUILD_SETTINGS с аргументом `o.ME`, следовательно наблюдаемый конкретный адрес `/users/@me/guilds/@me/settings` (настройки приватных каналов), а не доказанный вызов для произвольной guild. W328 bulk body `{guilds:e}`; вложенная схема Phoenix неизвестна.
- **Поиск:** поиск сообщений в guild/DM поддержан ядром и D-кэш, но в 348 виден только thread search (W315/W316) с `archived`, `sort_by`, `sort_order`, `limit`, `tag`, `tag_setting`, `offset` либо `name`. Нельзя переносить его query в search_messages.
- **Multipart/cloud upload:** W219 refresh URLs не равен POST attachment descriptors и не равен upload bytes. Прямой multipart ядра по D-кэш остаётся неподтверждённым для user account; Phoenix body неизвестно.

## Согласуемые кандидаты части B: 23 операции

Это предложение для основной сессии с учётом уточнённого набора: он содержит 23 операции при отдельном учёте трёх операций pins, двух invite и четырёх relationships. Реализация и её статусы не выполнялись. Кандидаты с «нет W» сознательно выходят за подтверждённое пересечение, опираясь на задание и D-память; до кода нужно закрепить точные схемы тестами и отметить ограничения. HTTP-методы ниже не приписываются Phoenix. Bulk settings, изменение собственного участника и thread-member settings остаются в исследовательской таблице A, но исключены из этого набора B в пользу `user get`.

| № | Метод | Путь-кандидат | Польза/ограничение | Основание |
|---|---|---|---|---|
| 1 | GET | /channels/{c}/messages | before/after/around, limit; расширить имеющуюся историю | нет W; D-память message |
| 2 | POST | /channels/{c}/messages | message_reference; расширить send_message | нет W; D-память message |
| 3 | GET | /channels/{c}/messages/pins | список закрепов; современная схема ответа требует осторожности | нет W; S, D-память |
| 4 | PUT | /channels/{c}/messages/pins/{m} | закреп | нет W; D-память |
| 5 | DELETE | /channels/{c}/messages/pins/{m} | снять закреп | нет W; D-память |
| 6 | GET | /channels/{c} | загрузить/обновить канал | W303; U; P общий канал |
| 7 | POST | /guilds/{g}/channels | создание канала | нет W; D-память channel |
| 8 | PATCH | /channels/{c} | имя/topic и частичные параметры | W014; U; P общий канал |
| 9 | DELETE | /channels/{c} | закрыть DM/удалить канал по правам | W015; U; P общий канал |
| 10 | DELETE | /users/@me/guilds/{g} | выйти из guild без навязывания lurking | W218; U; D-память |
| 11 | GET | /invites/{code} | просмотр приглашения | нет W; D-память invite |
| 12 | POST | /invites/{code} | вступление по приглашению | нет W; D-память invite; только функциональное тело |
| 13 | GET | /users/{u}/profile | профиль собеседника | нет W; D-память user |
| 14 | GET | /guilds/{g}/members/{u} | участник сервера | нет W; D-память guild |
| 15 | GET | /guilds/{g}/members | пагинация участников | нет W; D-память, доступность user account не проверена |
| 16 | GET | /users/@me/relationships | список друзей/блокировок | нет W; F relationships, D-память user |
| 17 | POST | /users/@me/relationships | заявка по username | нет W; D-память user |
| 18 | PUT | /users/@me/relationships/{u} | принять/создать отношение по ID | нет W; D-память user |
| 19 | DELETE | /users/@me/relationships/{u} | удалить/отклонить | нет W; D-память user |
| 20 | PATCH | /users/@me/guilds/{g}/settings | мьют и overrides канала | W327 только g=@me; U; D-память |
| 21 | GET | /guilds/{g}/emojis | список emoji сервера | нет W: TOP_EMOJIS не равен GUILD_EMOJIS |
| 22 | POST | /read-states/ack-bulk | пакет прочитанного | нет W; S; D-память read-state |
| 23 | GET | /users/{u} | базовый User, отдельно от расширенного профиля | нет W; F users.rs; D-память user |

### Функциональные контракты кандидатов и ограничения источников

Все схемы ниже — **D-память**, не извлечённые тела Phoenix и не содержимое отсутствующих W. Веб-специфические тела W приведены выше дословно. Для необязательных параметров `?` означает выбранный минимальный контракт; отсутствие поля не заменять `null`. Для новых pins, приглашений и отношений серверная актуальность без сети не установлена. При необходимости основная сессия может сократить набор, сохранив обозначения источников.

| № | Query-кандидат | JSON body-кандидат | Phoenix: что можно утверждать |
|---|---|---|---|
| 1 | `limit?: 1..100`, один из `before?/after?/around?: snowflake` | — | S `/messages` — общий фрагмент, точный метод/list-query не установлен |
| 2 | — | `content`, `message_reference: {message_id, channel_id?, guild_id?, fail_if_not_exists?}`, `allowed_mentions?` | S `/messages`; reply-схема не установлена; W264 содержит message_reference только у **scheduled** POST |
| 3 | `before?: ISO8601 timestamp`, `limit?` (точные пределы требуют подтверждения) | — | S `/messages/pins`; ни GET, ни формат `{items,has_more}` из Phoenix не восстановлены; legacy `/pins` может иметь другой ответ |
| 4 | — | — | S `/messages/pins`; PUT по памяти D; нет привязки F к этому методу |
| 5 | — | — | S `/messages/pins`; DELETE по памяти D; нет привязки F к этому методу |
| 6 | — | — | P `/channels/{}`: 0x165df229; GET не доказан бинарником; W303 доказывает GET веба |
| 7 | — | `name`, `type?`, `topic?`, `parent_id?`, `permission_overwrites?` и другие разрешённые поля отдельно | Тематическая F guild_admin.rs; нет восстановленной схемы создания |
| 8 | — | частичные `name?`, `topic?`, `parent_id?`, `position?`, `rate_limit_per_user?`, типовые voice/thread поля по типу канала | P общий канал; W014 доказывает большой набор полей веба; Phoenix body неизвестно |
| 9 | — | — | P общий канал, но DELETE Phoenix не доказан; W015 доказывает DELETE веба |
| 10 | — | `{}` либо `lurking?: bool` только при нужной семантике | S `/users/@me/guilds`; W218 доказывает лишь `{lurking:true}` в конкретном потоке |
| 11 | `with_counts?`, `with_expiration?`, `guild_scheduled_event_id?` | — | F invites.rs: 3 функции, методы и схемы не восстановлены |
| 12 | — | Минимальное `{}`; `session_id?` только если функционально нужен и отдельно обоснован | F invites.rs; антиавтоматизация и подобные контексты пропущены; успешное вступление по одному токену не проверено |
| 13 | `guild_id?`, `with_mutual_guilds?`, `with_mutual_friends_count?` | — | F users.rs: 3 функции; не равны трём доказанным endpoint; не приписывать этим функциям profile без привязки |
| 14 | — | — | F moderation.rs/guild_admin.rs — тематические; точный GET member не установлен |
| 15 | `limit?`, `after?: snowflake` | — | F moderation.rs/guild_admin.rs; доступность list для пользовательского клиента не установлена; POST `/members-search` W162 — другая операция |
| 16 | — | — | S `/relationships`, F relationships.rs: 5 функций; GET/body не восстановлены |
| 17 | — | `username: string`, при legacy-имени `discriminator?` (современный username без него); не угадывать обязательность legacy discriminator | S `/relationships`, F relationships.rs; W130 friend-suggestions не доказывает request friend |
| 18 | — | `{}` для принятия входящего запроса; `type?` — отдельная семантика, не навязывать block/request | S `/relationships`, F relationships.rs; методы/тела не восстановлены |
| 19 | — | — | S `/relationships`, F relationships.rs; DELETE не подтверждён отдельно |
| 20 | — | `muted?`, `mute_config?`, `message_notifications?`, `channel_overrides?: { [channel_id]: {muted?,mute_config?,message_notifications?} }` | S `/users/@me/guilds`; W327 имеет body-переменную `t`, вложенная структура **из D-памяти**, не W. Для DM вместо g — `@me` |
| 21 | — | — | F expressions.rs: 6 функций; S `/top-emojis` подтверждает другой endpoint, не list guild emojis |
| 22 | — | `{read_states: [{channel_id, message_id, read_state_type?}]}`; дополнительные поля только после отдельного подтверждения | Точное S `/read-states/ack-bulk`; F read_states.rs: 2 функции; локальный отчёт восстанавливает поля token/last_viewed/flags другой функции, привязка к bulk не доказана |
| 23 | — | — | F users.rs, без доказанной привязки конкретного GET user; `current_user` ядра GET `/users/@me` не заменяет этот метод |

**Присутствие набора B в 348:** точно есть №6, №8, №9, №10. №20 есть только для `g=@me` (W327), произвольный guild и вложенный `channel_overrides` этим W не доказаны. **Отсутствуют №1–5, №7, №11–19, №21–23.** Это 18 полностью отсутствующих операций, 4 точных и 1 частично представленная. Существующий `messages(limit)` и `send_message(content)` видны в ядре, но не в выборке W. В этом отчёте наличие U/S/F не используется для исправления отсутствия W.


## Приложение: полный учёт 348 вызовов

Для запрещённых строк сохраняются лишь номер и «пропущено»: ни символ, ни query/body не повторяются. В разрешённых строках `D` означает память, `P` — установленный формат, `F/S` — лишь косвенное подтверждение области/фрагмента, `?` — контракт неизвестен. Подробности разрешённых строк находятся в основной таблице выше.

| ID (строка TSV = ID+1) | Область | Символ / решение |
|---|---|---|
| W001 | Пропущено | пропущено |
| W002 | Пропущено | пропущено |
| W003 | Пропущено | пропущено |
| W004 | Пропущено | пропущено |
| W005 | Пропущено | пропущено |
| W006 | Пропущено | пропущено |
| W007 | Пропущено | пропущено |
| W008 | Пропущено | пропущено |
| W009 | Пропущено | пропущено |
| W010 | Пропущено | пропущено |
| W011 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W012 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W013 | Участники и роли | GUILD_MEMBER_NICK; D-память: guild |
| W014 | Каналы | CHANNEL; D-память: channel |
| W015 | Каналы | CHANNEL; D-память: channel |
| W016 | Каналы | UPDATE_VOICE_CHANNEL_STATUS; D-память: прочее |
| W017 | Каналы | CHANNEL_LINKED_LOBBY; Кандидат; есть карта области Phoenix, контракт не установлен |
| W018 | Пропущено | пропущено |
| W019 | Пропущено | пропущено |
| W020 | Пропущено | пропущено |
| W021 | Пропущено | пропущено |
| W022 | Пропущено | пропущено |
| W023 | Пропущено | пропущено |
| W024 | Пропущено | пропущено |
| W025 | Пропущено | пропущено |
| W026 | Пропущено | пропущено |
| W027 | Пропущено | пропущено |
| W028 | Пропущено | пропущено |
| W029 | Сообщения | MENTIONS; D-память: message |
| W030 | Сообщения | MENTIONS_MESSAGE_ID; D-память: message |
| W031 | Уведомления и мьют | ACCOUNT_NOTIFICATION_SETTINGS; D-память: прочее |
| W032 | Пропущено | пропущено |
| W033 | Профили | ME; D-память: user |
| W034 | Пропущено | пропущено |
| W035 | Пропущено | пропущено |
| W036 | Прочее | GUILD_WEBHOOKS; D-память: guild |
| W037 | Прочее | CHANNEL_WEBHOOKS; D-память: прочее |
| W038 | Прочее | CHANNEL_WEBHOOKS; D-память: прочее |
| W039 | Прочее | WEBHOOK; Путь не восстановлен; пересечение не доказано |
| W040 | Прочее | WEBHOOK; Путь не восстановлен; пересечение не доказано |
| W041 | Пропущено | пропущено |
| W042 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W043 | Пропущено | пропущено |
| W044 | Пропущено | пропущено |
| W045 | Пропущено | пропущено |
| W046 | Пропущено | пропущено |
| W047 | Пропущено | пропущено |
| W048 | Пропущено | пропущено |
| W049 | Пропущено | пропущено |
| W050 | Пропущено | пропущено |
| W051 | Пропущено | пропущено |
| W052 | Пропущено | пропущено |
| W053 | Прочее | INTERACTIONS; Путь не восстановлен; пересечение не доказано |
| W054 | Пропущено | пропущено |
| W055 | Пропущено | пропущено |
| W056 | Пропущено | пропущено |
| W057 | Пропущено | пропущено |
| W058 | Пропущено | пропущено |
| W059 | Пропущено | пропущено |
| W060 | Пропущено | пропущено |
| W061 | Пропущено | пропущено |
| W062 | Пропущено | пропущено |
| W063 | Пропущено | пропущено |
| W064 | Пропущено | пропущено |
| W065 | Пропущено | пропущено |
| W066 | Пропущено | пропущено |
| W067 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W068 | Профили | USER_BADGES; D-память: user |
| W069 | Профили | USER_BADGE; D-память: user |
| W070 | Профили | USER_BADGE; D-память: user |
| W071 | Профили | USER_BADGE_ACK; Кандидат; есть карта области Phoenix, контракт не установлен |
| W072 | Пропущено | пропущено |
| W073 | Пропущено | пропущено |
| W074 | Пропущено | пропущено |
| W075 | Пропущено | пропущено |
| W076 | Пропущено | пропущено |
| W077 | Пропущено | пропущено |
| W078 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W079 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W080 | Пропущено | пропущено |
| W081 | Пропущено | пропущено |
| W082 | Пропущено | пропущено |
| W083 | Прочее | CLIPS_MODULE_ASSETS; Путь не восстановлен; пересечение не доказано |
| W084 | Прочее | CLIPS_AUTOCLIPS_GAME_CAPABILITIES; Путь не восстановлен; пересечение не доказано |
| W085 | Пропущено | пропущено |
| W086 | Пропущено | пропущено |
| W087 | Пропущено | пропущено |
| W088 | Пропущено | пропущено |
| W089 | Пропущено | пропущено |
| W090 | Пропущено | пропущено |
| W091 | Пропущено | пропущено |
| W092 | Пропущено | пропущено |
| W093 | Пропущено | пропущено |
| W094 | Пропущено | пропущено |
| W095 | Пропущено | пропущено |
| W096 | Пропущено | пропущено |
| W097 | Пропущено | пропущено |
| W098 | Пропущено | пропущено |
| W099 | Пропущено | пропущено |
| W100 | Пропущено | пропущено |
| W101 | Пропущено | пропущено |
| W102 | Пропущено | пропущено |
| W103 | Пропущено | пропущено |
| W104 | Пропущено | пропущено |
| W105 | Профили | CONNECTIONS; D-память: user |
| W106 | Пропущено | пропущено |
| W107 | Прочее | DELETE_MY_CONTENT_INVENTORY_OUTBOX_ENTRY_HISTORY; Путь не восстановлен; пересечение не доказано |
| W108 | Прочее | MY_SPOTIFY_CONTENT_INVENTORY; Путь не восстановлен; пересечение не доказано |
| W109 | Прочее | CONTENT_INVENTORY_OUTBOX; Путь не восстановлен; пересечение не доказано |
| W110 | Прочее | MY_CONTENT_INVENTORY; Путь не восстановлен; пересечение не доказано |
| W111 | Прочее | MY_CONTENT_INVENTORY_APPLICATION; Путь не восстановлен; пересечение не доказано |
| W112 | Пропущено | пропущено |
| W113 | Уведомления и мьют | DM_SETTINGS_UPSELL_ACK; Кандидат; есть карта области Phoenix, контракт не установлен |
| W114 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W115 | Эмодзи и стикеры | EMOJI_PACKS; Путь не восстановлен; пересечение не доказано |
| W116 | Эмодзи и стикеры | EMOJI_SOURCE_DATA; D-память: прочее |
| W117 | Эмодзи и стикеры | TOP_EMOJIS_FOR_GUILD; D-память: прочее |
| W118 | Пропущено | пропущено |
| W119 | Пропущено | пропущено |
| W120 | Пропущено | пропущено |
| W121 | Пропущено | пропущено |
| W122 | Пропущено | пропущено |
| W123 | Пропущено | пропущено |
| W124 | Треды | FORUM_TAGS; D-память: channel |
| W125 | Треды | FORUM_TAG; D-память: channel |
| W126 | Треды | FORUM_TAG; D-память: channel |
| W127 | Треды | CHANNEL; D-память: channel |
| W128 | Треды | FORUM_POSTS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W129 | Пропущено | пропущено |
| W130 | Друзья и отношения | FRIEND_SUGGESTIONS; D-память: прочее |
| W131 | Друзья и отношения | FRIEND_SUGGESTION; D-память: прочее |
| W132 | Прочее | GAMES; Кандидат; есть карта области Phoenix, контракт не установлен |
| W133 | Прочее | GAMES_AUTOCOMPLETE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W134 | Пропущено | пропущено |
| W135 | Пропущено | пропущено |
| W136 | Пропущено | пропущено |
| W137 | Пропущено | пропущено |
| W138 | Пропущено | пропущено |
| W139 | Пропущено | пропущено |
| W140 | Пропущено | пропущено |
| W141 | Гильдии | GUILD_DISCOVERY; Путь не восстановлен; пересечение не доказано |
| W142 | Гильдии | GUILD_DISCOVERY; Путь не восстановлен; пересечение не доказано |
| W143 | Гильдии | GUILD_BASIC; D-память: guild |
| W144 | Гильдии | GUILD_AUTOMOD_VALIDATE_RULE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W145 | Гильдии | GUILD_AUTOMOD_RULES; Кандидат; есть карта области Phoenix, контракт не установлен |
| W146 | Гильдии | GUILD_AUTOMOD_RULE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W147 | Гильдии | GUILD_AUTOMOD_RULE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W148 | Гильдии | GUILD_AUTOMOD_RULES; Кандидат; есть карта области Phoenix, контракт не установлен |
| W149 | Гильдии | GUILD_AUTOMOD_ALERT_ACTION; Кандидат; есть карта области Phoenix, контракт не установлен |
| W150 | Гильдии | GUILD_AUTOMOD_CLEAR_MENTION_RAID; Кандидат; есть карта области Phoenix, контракт не установлен |
| W151 | Участники и роли | SET_GUILD_MEMBER; D-память: guild |
| W152 | Участники и роли | SET_GUILD_MEMBER; D-память: guild |
| W153 | Гильдии | GUILD_JOIN_REQUESTS; Путь не восстановлен; пересечение не доказано |
| W154 | Гильдии | GUILD_JOIN_REQUESTS_FOR_USER; Путь не восстановлен; пересечение не доказано |
| W155 | Гильдии | GUILD_JOIN_REQUEST_ACK; Путь не восстановлен; пересечение не доказано |
| W156 | Гильдии | GUILD_MEMBER_REQUEST_TO_JOIN; Путь не восстановлен; пересечение не доказано |
| W157 | Гильдии | GUILD_JOIN_REQUEST; Путь не восстановлен; пересечение не доказано |
| W158 | Гильдии | GUILD_MEMBER_REQUEST_TO_JOIN; Путь не восстановлен; пересечение не доказано |
| W159 | Гильдии | USER_JOIN_REQUEST_GUILDS; Путь не восстановлен; пересечение не доказано |
| W160 | Гильдии | JOIN_REQUEST; Путь не восстановлен; пересечение не доказано |
| W161 | Гильдии | JOIN_REQUEST_INTERVIEW; Путь не восстановлен; пересечение не доказано |
| W162 | Участники и роли | GUILD_MEMBER_SEARCH; Кандидат; есть карта области Phoenix, контракт не установлен |
| W163 | Пропущено | пропущено |
| W164 | Пропущено | пропущено |
| W165 | Пропущено | пропущено |
| W166 | Пропущено | пропущено |
| W167 | Пропущено | пропущено |
| W168 | Пропущено | пропущено |
| W169 | Пропущено | пропущено |
| W170 | Пропущено | пропущено |
| W171 | Пропущено | пропущено |
| W172 | Пропущено | пропущено |
| W173 | Пропущено | пропущено |
| W174 | Пропущено | пропущено |
| W175 | Пропущено | пропущено |
| W176 | Пропущено | пропущено |
| W177 | Пропущено | пропущено |
| W178 | Пропущено | пропущено |
| W179 | Пропущено | пропущено |
| W180 | Голос/звонки | GUILD_ROOM_UPDATE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W181 | Голос/звонки | GUILD_ROOM_OBJECT_UPDATE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W182 | Голос/звонки | GUILD_ROOM_OBJECT_CREATE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W183 | Голос/звонки | GUILD_ROOM_OBJECT_DELETE; Кандидат; есть карта области Phoenix, контракт не установлен |
| W184 | Голос/звонки | GUILD_ROOM; Кандидат; есть карта области Phoenix, контракт не установлен |
| W185 | Голос/звонки | GUILD_ROOM_CONNECT; Кандидат; есть карта области Phoenix, контракт не установлен |
| W186 | Гильдии | GUILD_EVENT; D-память: guild |
| W187 | Гильдии | GUILD_EVENT; D-память: guild |
| W188 | Гильдии | GUILD_EVENT; D-память: guild |
| W189 | Гильдии | GUILD_EVENTS_FOR_GUILD; D-память: guild |
| W190 | Гильдии | GUILD_EVENT; D-память: guild |
| W191 | Гильдии | GUILD_EVENT; D-память: guild |
| W192 | Гильдии | USER_GUILD_EVENTS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W193 | Гильдии | USER_GUILD_EVENT; Путь не восстановлен; пересечение не доказано |
| W194 | Гильдии | USER_GUILD_EVENT; Путь не восстановлен; пересечение не доказано |
| W195 | Гильдии | GUILD_EVENT_USERS; Путь не восстановлен; пересечение не доказано |
| W196 | Гильдии | GUILD_EVENT_EXCEPTIONS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W197 | Гильдии | GUILD_EVENT_EXCEPTION; Кандидат; есть карта области Phoenix, контракт не установлен |
| W198 | Гильдии | GUILD_EVENT_EXCEPTION; Кандидат; есть карта области Phoenix, контракт не установлен |
| W199 | Участники и роли | GUILD_ROLE_MEMBER_COUNTS; D-память: guild |
| W200 | Участники и роли | GUILD_ROLE_MEMBER_IDS; D-память: guild |
| W201 | Гильдии | GUILD_WIDGET; D-память: guild |
| W202 | Гильдии | GUILD_INTEGRATIONS; D-память: guild |
| W203 | Приглашения | GUILD_VANITY_URL; D-память: guild |
| W204 | Приглашения | GUILD_VANITY_URL; D-память: guild |
| W205 | Профили | USER_SET_GUILD_IDENTITY; D-память: user |
| W206 | Пропущено | пропущено |
| W207 | Прочее | GRAVITY_TOPIC_GUILDS; Путь не восстановлен; пересечение не доказано |
| W208 | Прочее | GRAVITY_ITEMS_DEHYDRATED; Кандидат; есть карта области Phoenix, контракт не установлен |
| W209 | Прочее | GRAVITY_ITEMS_DEHYDRATED; Кандидат; есть карта области Phoenix, контракт не установлен |
| W210 | Прочее | GRAVITY_JOIN_GUILD; Кандидат; есть карта области Phoenix, контракт не установлен |
| W211 | Прочее | GRAVITY_ITEMS_HYDRATE; Путь не восстановлен; пересечение не доказано |
| W212 | Прочее | GRAVITY_ITEMS_HYDRATE; Путь не восстановлен; пересечение не доказано |
| W213 | Прочее | GRAVITY_CUSTOM_SCORES; Путь не восстановлен; пересечение не доказано |
| W214 | Прочее | GRAVITY_RECOMMENDED_GUILDS; Путь не восстановлен; пересечение не доказано |
| W215 | Прочее | GRAVITY_ATTACHMENTS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W216 | Сообщения | MESSAGE_INTERACTION_DATA; Кандидат; есть карта области Phoenix, контракт не установлен |
| W217 | Прочее | INTERACTIONS; Путь не восстановлен; пересечение не доказано |
| W218 | Гильдии | GUILD_LEAVE; D-память: guild |
| W219 | Сообщения | ATTACHMENTS_REFRESH_URLS; D-память: message |
| W220 | Пропущено | пропущено |
| W221 | Пропущено | пропущено |
| W222 | Пропущено | пропущено |
| W223 | Пропущено | пропущено |
| W224 | Пропущено | пропущено |
| W225 | Пропущено | пропущено |
| W226 | Пропущено | пропущено |
| W227 | Пропущено | пропущено |
| W228 | Пропущено | пропущено |
| W229 | Пропущено | пропущено |
| W230 | Пропущено | пропущено |
| W231 | Пропущено | пропущено |
| W232 | Пропущено | пропущено |
| W233 | Пропущено | пропущено |
| W234 | Пропущено | пропущено |
| W235 | Пропущено | пропущено |
| W236 | Пропущено | пропущено |
| W237 | Пропущено | пропущено |
| W238 | Пропущено | пропущено |
| W239 | Пропущено | пропущено |
| W240 | Пропущено | пропущено |
| W241 | Пропущено | пропущено |
| W242 | Пропущено | пропущено |
| W243 | Пропущено | пропущено |
| W244 | Пропущено | пропущено |
| W245 | Пропущено | пропущено |
| W246 | Пропущено | пропущено |
| W247 | Пропущено | пропущено |
| W248 | Пропущено | пропущено |
| W249 | Пропущено | пропущено |
| W250 | Пропущено | пропущено |
| W251 | Пропущено | пропущено |
| W252 | Пропущено | пропущено |
| W253 | Пропущено | пропущено |
| W254 | Пропущено | пропущено |
| W255 | Пропущено | пропущено |
| W256 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W257 | Сообщения | GET_SAVED_MESSAGES; D-память: message |
| W258 | Сообщения | GET_BOOKMARKS; D-память: message |
| W259 | Сообщения | DELETE_SAVED_MESSAGE; D-память: message |
| W260 | Сообщения | PUT_SAVED_MESSAGE; D-память: message |
| W261 | Сообщения | SCHEDULED_MESSAGE; D-память: message |
| W262 | Сообщения | SCHEDULED_MESSAGE_SEND; D-память: message |
| W263 | Сообщения | SCHEDULED_MESSAGE; D-память: message |
| W264 | Сообщения | SCHEDULED_MESSAGES; D-память: message |
| W265 | Сообщения | SCHEDULED_MESSAGES; D-память: message |
| W266 | Пропущено | пропущено |
| W267 | Пропущено | пропущено |
| W268 | Пропущено | пропущено |
| W269 | Пропущено | пропущено |
| W270 | Пропущено | пропущено |
| W271 | Пропущено | пропущено |
| W272 | Пропущено | пропущено |
| W273 | Пропущено | пропущено |
| W274 | Пропущено | пропущено |
| W275 | Пропущено | пропущено |
| W276 | Пропущено | пропущено |
| W277 | Пропущено | пропущено |
| W278 | Голос/звонки | TOP_SOUNDBOARD_SOUNDS_FOR_GUILD; Кандидат; есть карта области Phoenix, контракт не установлен |
| W279 | Пропущено | пропущено |
| W280 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W281 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W282 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W283 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W284 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W285 | Голос/звонки | UPDATE_VOICE_STATE; Путь не восстановлен; пересечение не доказано |
| W286 | Голос/звонки | STAGE_INSTANCE; D-память: прочее |
| W287 | Голос/звонки | STAGE_INSTANCE; D-память: прочее |
| W288 | Голос/звонки | STAGE_INSTANCES; D-память: прочее |
| W289 | Эмодзи и стикеры | STICKER; D-память: прочее |
| W290 | Эмодзи и стикеры | GUILD_STICKER; D-память: guild |
| W291 | Эмодзи и стикеры | STICKER_PACKS; D-память: прочее |
| W292 | Эмодзи и стикеры | GUILD_STICKER_PACKS; D-память: guild |
| W293 | Эмодзи и стикеры | GUILD_STICKER_PACKS; D-память: guild |
| W294 | Эмодзи и стикеры | GUILD_STICKER; D-память: guild |
| W295 | Пропущено | пропущено |
| W296 | Пропущено | пропущено |
| W297 | Пропущено | пропущено |
| W298 | Сообщения | CHANNEL_SUMMARIES; Путь не восстановлен; пересечение не доказано |
| W299 | Сообщения | CHANNEL_SUMMARY; Путь не восстановлен; пересечение не доказано |
| W300 | Сообщения | USER_SUMMARIES; Путь не восстановлен; пересечение не доказано |
| W301 | Сообщения | CHANNEL_SUMMARY; Путь не восстановлен; пересечение не доказано |
| W302 | Сообщения | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W303 | Треды | CHANNEL; D-память: channel |
| W304 | Треды | THREADS_BULK; Путь не восстановлен; пересечение не доказано |
| W305 | Треды | CHANNEL; D-память: channel |
| W306 | Треды | THREAD_MEMBER; Путь не восстановлен; пересечение не доказано |
| W307 | Треды | THREAD_MEMBER; Путь не восстановлен; пересечение не доказано |
| W308 | Треды | THREAD_MEMBER; Путь не восстановлен; пересечение не доказано |
| W309 | Треды | THREAD_MEMBER; Путь не восстановлен; пересечение не доказано |
| W310 | Треды | CHANNEL; D-память: channel |
| W311 | Треды | CHANNEL; D-память: channel |
| W312 | Треды | CHANNEL; D-память: channel |
| W313 | Треды | CHANNEL; D-память: channel |
| W314 | Треды | THREAD_MEMBER_SETTINGS; D-память: channel |
| W315 | Треды | THREAD_SEARCH; D-память: channel |
| W316 | Треды | THREAD_SEARCH; D-память: channel |
| W317 | Треды | AI_SUMMARIZE_THREAD; Путь не восстановлен; пересечение не доказано |
| W318 | Настройки | TUTORIAL_INDICATOR; Кандидат; есть карта области Phoenix, контракт не установлен |
| W319 | Настройки | TUTORIAL_INDICATORS_SUPPRESS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W320 | Друзья и отношения | USER_AFFINITIES_V2; Кандидат; есть карта области Phoenix, контракт не установлен |
| W321 | Пропущено | пропущено |
| W322 | Пропущено | пропущено |
| W323 | Профили | USER_PROFILE_WIDGETS; D-память: user |
| W324 | Профили | USER_PROFILE_WIDGET_CLIP_UPLOAD; Кандидат; есть карта области Phoenix, контракт не установлен |
| W325 | Профили | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W326 | Профили | USER_PROFILE_SUGGESTED_GAMES; Кандидат; есть карта области Phoenix, контракт не установлен |
| W327 | Уведомления и мьют | USER_GUILD_SETTINGS; D-память: user |
| W328 | Уведомления и мьют | USER_GUILD_SETTINGS_BULK; D-память: user |
| W329 | Голос/звонки | VIDEO_FILTER_ASSETS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W330 | Голос/звонки | VIDEO_FILTER_ASSETS; Кандидат; есть карта области Phoenix, контракт не установлен |
| W331 | Голос/звонки | VIDEO_FILTER_ASSET; Кандидат; есть карта области Phoenix, контракт не установлен |
| W332 | Голос/звонки | VIDEO_FILTER_ASSET_LAST_USED; Кандидат; есть карта области Phoenix, контракт не установлен |
| W333 | Пропущено | пропущено |
| W334 | Пропущено | пропущено |
| W335 | Пропущено | пропущено |
| W336 | Пропущено | пропущено |
| W337 | Пропущено | пропущено |
| W338 | Пропущено | пропущено |
| W339 | Гильдии | GUILD_WELCOME_SCREEN; D-память: guild |
| W340 | Гильдии | GUILD_WELCOME_SCREEN; D-память: guild |
| W341 | Голос/звонки | CALL_RING; D-память: прочее |
| W342 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W343 | Прочее | динамический/внешний URL; ?; Путь не восстановлен; пересечение не доказано |
| W344 | Гильдии | GUILD_AFFINITIES; Кандидат; есть карта области Phoenix, контракт не установлен |
| W345 | Сообщения | TYPING; D-память: channel |
| W346 | Пропущено | пропущено |
| W347 | Пропущено | пропущено |
| W348 | Пропущено | пропущено |


## Приложение: арифметика Phoenix по файлам

Распределение взаимно исключающее, суммарно 108 файлов / 413 записей. В исключённых областях только отметка «пропущено». Список адресов разрешённых функций берётся непосредственно из `functions.tsv`, а не из имён функций, которых карта не содержит.

| Область | Файл F | Записей функций |
|---|---|---|
| Сообщения | attachments.rs | 6 |
| Сообщения | greet.rs | 1 |
| Сообщения | conversations.rs | 3 |
| Сообщения | polls.rs | 1 |
| Сообщения | saved_messages.rs | 1 |
| Сообщения | scheduled_messages.rs | 2 |
| Сообщения | summaries.rs | 2 |
| Каналы | channel_following.rs | 2 |
| Гильдии | guild_admin.rs | 19 |
| Гильдии | discovery.rs | 6 |
| Гильдии | guild_directory.rs | 3 |
| Гильдии | guild_templates.rs | 4 |
| Гильдии | onboarding.rs | 14 |
| Гильдии | scheduled_events.rs | 2 |
| Гильдии | guild_profile.rs | 2 |
| Участники и роли | moderation.rs | 11 |
| ЛС и группы | group_dms.rs | 6 |
| ЛС и группы | message_requests.rs | 2 |
| Друзья и отношения | relationships.rs | 5 |
| Профили | users.rs | 3 |
| Профили | badges.rs | 4 |
| Профили | connections.rs | 4 |
| Приглашения | invites.rs | 3 |
| Эмодзи и стикеры | expressions.rs | 6 |
| Уведомления и мьют | push.rs | 4 |
| Прочитанное | read_states.rs | 2 |
| Голос/звонки | calls.rs | 5 |
| Голос/звонки | stage.rs | 6 |
| Голос/звонки | rtc_latency.rs | 1 |
| Голос/звонки | soundboard.rs | 4 |
| Голос/звонки | voice_hangout.rs | 4 |
| Голос/звонки | streams.rs | 1 |
| Голос/звонки | video_filters.rs | 2 |
| Голос/звонки | guild_space.rs | 1 |
| Поиск | search.rs | 3 |
| Треды | threads.rs | 4 |
| Треды | forums.rs | 3 |
| Настройки | settings.rs | 2 |
| Прочее | account.rs | 17 |
| Прочее | activities.rs | 11 |
| Прочее | ai.rs | 5 |
| Прочее | app_channels.rs | 1 |
| Прочее | clip_feedback.rs | 1 |
| Прочее | clips.rs | 1 |
| Прочее | content_inventory.rs | 1 |
| Прочее | dismissible_content.rs | 1 |
| Прочее | dispatch.rs | 4 |
| Прочее | external_streaming.rs | 1 |
| Прочее | family_center.rs | 9 |
| Прочее | feedback_reports.rs | 2 |
| Прочее | game_organizations.rs | 2 |
| Прочее | game_servers.rs | 1 |
| Прочее | games.rs | 4 |
| Прочее | gifs.rs | 1 |
| Прочее | intelligence.rs | 2 |
| Прочее | interactions.rs | 1 |
| Прочее | library.rs | 1 |
| Прочее | networking.rs | 1 |
| Прочее | reporting.rs | 6 |
| Прочее | rich_presence.rs | 2 |
| Прочее | safety_alerts.rs | 3 |
| Прочее | spotify.rs | 2 |
| Прочее | student_hub.rs | 1 |
| Прочее | webhooks.rs | 2 |
| Прочее | wishlist.rs | 6 |


Исключённые F: 170 записей / 43 файлов — **пропущено**.


## Источники и воспроизводимость

- Веб TSV: `../web/docs/rest-calls.tsv`, [первичный каталог](../web/rest-routes.md).
- `phoenix-audit/re/functions.tsv`, `phoenix-audit/phx.strings`, [локальный Phoenix HTTP-отчёт](../protocol/http-routes.md). Адреса P: 0x165df3e7, 0x165e003b, 0x165dfe82, 0x165df229; Ghidra в этой сессии не использовалась.
- [methods.rs](../../../crates/http/src/methods.rs), [client.rs](../../../crates/http/src/client.rs), [README](../../../README.ru.md). Всего на снимке 14 публичных async методов methods.rs; create_thread и search_messages выбирают по два пути. Ещё 5 методов REST в client.rs: current_user, guilds, channels, messages, send_message.
- D-кэш: https://docs.discord.food/resources/channel, https://docs.discord.food/resources/message, https://docs.discord.food/topics/read-state, https://docs.discord.food/topics/cloud-uploads, https://docs.discord.food/reference#uploading-files. D-память: дополнительно https://docs.discord.food/resources/user, https://docs.discord.food/resources/guild, https://docs.discord.food/resources/invite.
- Проверено только текстом; сеть, живой Discord, Phoenix/Electron, JS и Cargo не запускались. Пользовательские данные и ~/.config/discord не читались. Код ядра не изменялся; коммитов нет. Временные экстракты части A удаляются из `/tmp/opencode/dc-core3/` перед передачей отчёта; исходные материалы сохраняются.

После коррекции исключений основной сессией: W001–W348 ровно по одному в полном учёте; 174 записи «пропущено», 174 разрешено; суммы строк областей 348 W / 413 F / 108 файлов F / 4 P; 23 пронумерованные операции B. Это проверка полноты учёта, а не проверка серверного поведения.

SHA-256 исходного снимка:

| Файл | SHA-256 |
|---|---|
| `rest-calls.tsv` | `6acac9aacd99c7328acf65207749227a8d10e6270da542863f668530be9699c8` |
| `functions.tsv` | `ab352ec7a9f8ab4b89be238049c9db9a475176fab23316e90f7b1f0c58354576` |
| methods.rs до B | `665d9c5d18c2af517561e2dff76014d01623daee72735fe1aee01e2e6112850c` |

## Часть B: выбранные и реализованные 23 операции

Выбран базовый цикл чат-клиента: получить историю и ответить, управлять каналом,
войти/выйти из сервера, просмотреть собеседника и участников, обработать дружбу,
закрепы, прочитанное и уведомления. Это важнее расширения служебных подсистем.
№1 и №2 расширяют существующие method+path; №3–23 — новые для ядра.
Полная веб-схема PATCH канала не объявляется реализованной: поддержан небольшой
типизированный поднабор, остальные поля остаются пробелами.

| № A | API dc-http | Реализованный контракт и обоснование |
|---|---|---|
| 1 | message_history | GET истории; limit 1–100, максимум один before/after/around. Нужен для прокрутки; старый messages сохранён. |
| 2 | reply_message | POST content + message_reference {message_id,channel_id}, allowed_mentions {replied_user}. Нужен для ответа с управлением упоминанием. |
| 3 | list_pins | GET современного /messages/pins; limit 1–50, before ISO8601; ответ {items:[{pinned_at,message}],has_more}. Не legacy Message[]. |
| 4 | pin_message | PUT /messages/pins/{m}, без тела, пустой успешный ответ. |
| 5 | unpin_message | DELETE /messages/pins/{m}, без тела, пустой успешный ответ. |
| 6 | channel | GET /channels/{c}, Channel. Закрывает W303. |
| 7 | create_guild_channel | POST name/type/topic?/parent_id?/rate_limit_per_user?; 0/4/5, имя 1–100, topic до 1024, slowmode до 21600. |
| 8 | edit_channel | PATCH name?/topic?/parent_id?/rate_limit_per_user?; topic/parent различают отсутствие и null. W014 — частично; thread flags/tags/archive не реализованы. |
| 9 | delete_channel | DELETE /channels/{c}, ответ Channel; закрывает W015. |
| 10 | leave_guild | DELETE /users/@me/guilds/{g}, {}. Обычный выход; специальный {lurking:true} из W218 не навязывается. |
| 11 | invite | GET /invites/{code}, без query, Invite; code кодируется одним сегментом. |
| 12 | accept_invite | POST /invites/{code}, {}, Invite. Минимальный функциональный контракт, дополнительные потоки не реализованы. |
| 13 | user_profile | GET /users/{u}/profile, guild_id?; UserProfile с частичными ProfileDetails/GuildMember. |
| 14 | guild_member | GET /guilds/{g}/members/{u}, GuildMember. |
| 15 | guild_members | GET /guilds/{g}/members, limit 1–1000, after?; массив GuildMember. Доступность пользовательскому аккаунту не проверена. |
| 16 | relationships | GET /users/@me/relationships, Relationship[] с сохранением числового type. |
| 17 | request_friend | POST username, discriminator?; современное имя без discriminator, legacy с ним. |
| 18 | accept_friend | PUT /users/@me/relationships/{u}, {}. Принятие входящего запроса, без навязывания type. |
| 19 | remove_relationship | DELETE /users/@me/relationships/{u}, без тела; удаление/отклонение. |
| 20 | update_guild_settings | PATCH /users/@me/guilds/{g или @me}/settings; muted?/message_notifications?/mute_config?/channel_overrides map. В ответе overrides — массив. W327 покрыт, схема overrides из D-памяти. |
| 21 | guild_emojis | GET /guilds/{g}/emojis, GuildEmoji[]; нужен для выбора эмодзи. |
| 22 | bulk_ack | POST /read-states/ack-bulk, {read_states:[{channel_id,message_id,read_state_type}]}; пустой успешный ответ. Пустой массив отклоняется. |
| 23 | user | GET /users/{u}, User; краткие сведения отдельно от профиля. |

Все эти контракты проверяются loopback-тестами, не реальным сервером. Источники
остаются указанными в A: наличие реализации B не усиливает доказательства W/Phoenix.
Пределы pins (1–50), схема страницы и принятие друга с {} выбраны по D-памяти,
без чтения сети. Совместимость конкретной версии сервера не установлена.

Gateway: добавлены RELATIONSHIP_ADD/UPDATE/REMOVE, GUILD_MEMBER_ADD/UPDATE/REMOVE,
GUILD_EMOJIS_UPDATE, CHANNEL_PINS_UPDATE, MESSAGE_ACK, USER_GUILD_SETTINGS_UPDATE.
State обновляет индексы отношений/участников/emoji/settings/read-state, timestamp
закрепов канала и pinned из MESSAGE_UPDATE. Частичные данные не заменяют
отсутствующие поля default-значениями; joined_at различает отсутствие и null.
READY принимает массивы и объекты с entries; новый READY очищает индексы.
Тип read_state_type сохраняется; кэш read_states ограничен CHANNEL (0),
остальные типы событий не изменяют прочитанность канала. REST-ответы
не импортируются в кэш автоматически. Неизвестный участник/отношение требует
начального снимка или ADD; UPDATE не создаёт выдуманный полный объект.

Остались нереализованными остальные разрешённые маршруты A, в частности
saved/scheduled/mentions, thread settings/search/tags, роли, расширенные поля
каналов, голосовой транспорт, bulk settings и уведомления вне выбранного поднабора.
Запрещённые области отмечены «пропущено»; они не входят в план расширения.
