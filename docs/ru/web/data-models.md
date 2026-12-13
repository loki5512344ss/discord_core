# Основные модели данных

Описаны наблюдаемые JS-модели и нормализация из серверных объектов. Это частичные схемы клиента, не контракт валидации сервера. Тип `ID` ниже обозначает значение идентификатора; обработчики сравнивают и индексируют его, но не валидируют формат snowflake. Типы, выведенные из значений по умолчанию или операций, отмечены как вывод; отсутствие поля часто превращается в `undefined`, `null` или пустую коллекцию.

## User

Источник всех строк таблицы: модуль 619019 (`../modules/web.7313b47fcaa51471/619019.js`), нормализация обновлений — модуль 287809 (`../modules/web.7313b47fcaa51471/287809.js`).

| Поля модели | Тип / default | Вход и назначение |
|---|---|---|
| `id` | ID | Ключ пользователя |
| `username`, `discriminator` | string, `""` / `"0000"` | Прямое копирование с default |
| `avatar`, `email`, `phone` | string или null (вывод), null | Nullable значения |
| `verified`, `bot`, `system`, `mfaEnabled`, `mobile`, `desktop`, `hasBouncedEmail` | boolean (по default), false | Snake_case и camelCase принимаются для части полей |
| `premiumType` | enum/number или null/undefined | Вход 0 преобразуется в null |
| `flags`, `publicFlags`, `purchasedFlags`, `premiumUsageFlags` | маски, default 0; полный диапазон не установлен | Привилегии и признаки пользователя |
| `globalName`, `banner` | nullable/optional string (вывод) | global_name → globalName |
| `guildMemberAvatars` | map, default `{}` | Аватары по гильдиям |
| `primaryGuild` | преобразованный object или null | Вложенная нормализация |
| `avatarDecorationData`, `collectibles`, `displayNameStyles`, `typingIndicatorStyle`, `premiumState`, `perks`, `restrictedSchedule` | вложенные модели; полные схемы не установлены | Используются отдельные преобразователи |
| `appTransactionIds` | значение входа или null; точный тип неизвестен | app_transaction_ids → appTransactionIds |

## Guild

Источник: модуль 537975 (`../modules/web.7313b47fcaa51471/537975.js`), хранение и восстановление дат — модуль 71393 (`../modules/web.7313b47fcaa51471/71393.js`).

| Поля модели | Наблюдаемый тип | Преобразование |
|---|---|---|
| `id`, `ownerId`, `application_id` | ID; application_id допускает null | owner_id → ownerId |
| `name`, `description`, `icon`, `splash`, `banner`, `homeHeader` | string / nullable (вывод) | Большинство медиа-полей получают null при отсутствии |
| `features` | коллекция признаков после helper | Не следует считать массивом без проверки преобразователя |
| `joinedAt` | Date или null | Кэш/данные подключения нормализуются |
| `preferredLocale` | string (вывод) | preferred_locale либо default |
| `afkChannelId`, `systemChannelId`, `rulesChannelId`, `publicUpdatesChannelId` | ID или null | snake_case → camelCase |
| `afkTimeout`, `verificationLevel`, `explicitContentFilter`, `mfaLevel`, `premiumTier` | числовые значения/enum (вывод) | При отсутствии используются defaults |
| `premiumSubscriberCount`, `maxMembers`, `maxVideoChannelUsers` | number (вывод) | Счётчики и ограничения |
| `premiumProgressBarEnabled` | boolean (вывод) | Вход либо default |
| `premiumProgressBarEnabledUserUpdatedAt` | Date или null | Дата создаётся явно |
| `guildTheme`, `premiumFeatures`, `profile` | вложенные nullable объекты | Частичные схемы; не восстановлены полностью |

## Channel и Thread

Все строки: модуль 95701 (`../modules/web.7313b47fcaa51471/95701.js`). Одна иерархия включает DM, group DM, guild text/voice/stage, category, announcement, forum, media, threads и другие варианты. Набор полей зависит от подкласса; это не один объект со всеми обязательными полями.

| Поля | Тип / семантика |
|---|---|
| `id`, `guild_id`, `parent_id`, `ownerId`, `application_id` | ID; guild_id по умолчанию null |
| `type`, `name` | enum типа канала / string; defaults guild-text / пустая строка |
| `topic`, `position`, `bitrate`, `userLimit`, `nsfw`, `flags`, `rateLimitPerUser` | публичные getters поверх полей с `_`; defaults видны в getters: topic `""`, position 0, bitrate 64000, userLimit 0 |
| `permissionOverwrites` | map/объект; default замороженный `{}` |
| `recipients`, `rawRecipients`, `nicks` | коллекции получателей/имён для DM; recipients копируются и сортируются |
| `lastMessageId`, `lastPinTimestamp`, `lastNonMessageActivityTimestamp` | ID / временные значения; полная нормализация зависит от подкласса |
| `rtcRegion`, `videoQualityMode` | параметры голосового канала |
| `defaultAutoArchiveDuration`, `defaultThreadRateLimitPerUser` | числовые параметры потоков (вывод) |
| `threadMetadata`, `member` | вложенные структуры; полный wire-контракт неизвестен |
| `memberCount`, `messageCount`, `memberIdsPreview` | счётчики и массив ID (вывод) |
| `availableTags`, `appliedTags` | массивы, default `[]` в соответствующих подклассах |
| `defaultReactionEmoji`, `defaultSortOrder`, `defaultForumLayout`, `defaultTagSetting` | настройки форумного канала |

## Message

Источник: модуль 383233 (`../modules/web.7313b47fcaa51471/383233.js`); применение частичных обновлений и optimistic-согласование: модуль 596344 (`../modules/web.7313b47fcaa51471/596344.js`).

| Поля | Тип / default |
|---|---|
| `id`, `channel_id`, `author` | ID, ID, объект автора; копируются из входа |
| `type`, `content` | enum / string, default DEFAULT / `""` |
| `timestamp`, `editedTimestamp` | default `new Date()` / null; default сам по себе не доказывает тип всех входов |
| `attachments`, `embeds`, `components`, `codedLinks` | массивы, default `[]`; полные вложенные схемы не восстановлены |
| `mentions`, `mentionRoles`, `mentionChannels` | массивы, default `[]` |
| `mentioned`, `mentionEveryone`, `pinned`, `tts`, `blocked`, `ignored`, `bot` | boolean по default false |
| `flags`, `state` | маска default 0 / enum default SENT |
| `nonce` | значение входа либо undefined; используется для согласования временного сообщения |
| `reactions`, `stickers`, `stickerItems`, `messageSnapshots` | массивы, default `[]` |
| `webhookId`, `applicationId`, `application`, `activity`, `activityInstance`, `call`, `messageReference` | значения либо null; вложенные схемы неизвестны |
| `interaction`, `interactionData`, `interactionMetadata`, `interactionError` | nullable значения взаимодействия |
| `poll`, `roleSubscriptionData`, `purchaseNotification`, `sharedClientTheme` | дополнительные optional модели |

## Reaction

Реакции хранятся в Message как массив; обновляются как по одному emoji, так и пакетно. Установлены операции `addReactionBatch`, `removeReactionsForEmoji` и сброс в `[]` (модули 383233, 596344). Следующие поля подтверждены операциями модели в модуле 383233; обязательность на проводе неизвестна.

| Поле | Наблюдаемый тип и смысл |
|---|---|
| `emoji` | объект/значение, сравнивается helper-функцией для emoji |
| `count`, `burst_count` | number: увеличение/уменьшение обычных и burst-реакций |
| `me`, `me_burst`, `me_vote` | boolean: собственная реакция по виду |
| `count_details` | объект с числовыми `normal`, `burst`, optional `vote` |
| `burst_colors` | массив; при отсутствии цветов применяется переданный набор или пустой массив |

Код отдельно обновляет normal, burst и vote; сводить все виды к одному `count` для совместимости нельзя (модуль 383233, методы добавления и удаления реакций).

## ReadState

| Наблюдаемая часть | Тип / статус | Источник |
|---|---|---|
| Таблица `readStates` | отдельная таблица локальной базы с транзакционным доступом | модуль 723176 (`../modules/web.7313b47fcaa51471/723176.js`) |
| `mention_count`, `read_state_type` | входные поля, count сравнивается с 0; тип состояния сравнивается с CHANNEL | модуль 458294 (`../modules/web.7313b47fcaa51471/458294.js`) |
| `mentionCounts[channelId]` | `{count, isMentionLowImportance}` во внутреннем агрегате гильдии | модуль 458294 |
| Полная запись ack/read-state | Не восстановлена: основной ReadStateStore находится в исключённом модуле 217366 | индекс (`../modules/index.tsv`) |

GuildReadStateStore — агрегат по гильдиям, а не точная wire-модель ReadState. Из него нельзя выводить полный протокол ACK.

## ThreadMember и локальная запись вступления

Источник: модуль 152007 (`../modules/web.7313b47fcaa51471/152007.js`), дополнительный счётчик — модуль 802958 (`../modules/web.7313b47fcaa51471/802958.js`).

| Поле локальной записи | Тип / формирование |
|---|---|
| `threadId`, `guildId` | ID, ключ потока и гильдии |
| `flags` | маска; локальное вступление начинает с 0 |
| `muted` | boolean; управляет локальным таймером |
| `muteConfig` | вложенный объект; используется `end_time`, полная схема неизвестна |
| `joinTimestamp` | Date, создаётся явно из входа |

Внутренний `THREAD_MEMBER_UPDATE` также содержит `userId`; store применяет его только к текущему пользователю. Это запись собственного членства, а не полный список участников. `ThreadMembersStore` отдельно хранит `{guildId, parentId, memberCount, memberIdsPreview}` по id потока.
