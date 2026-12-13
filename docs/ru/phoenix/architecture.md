# Phoenix 2.0.101321: карта кода по крейтам

Сгенерировано `scripts/gen_phoenix_docs.py` из `functions.tsv` (функции, привязанные к исходным файлам по путям в panic-сообщениях). Покрытие неполное: это функции с паниками, не весь код. Назначение крейтов выведено из имён и путей, это предположения.

## Ядро клиента (платформо-независимые крейты)

| Крейт | Файлов | Функций | Байт | Крупнейшие файлы |
|---|---|---|---|---|
| `crates/client` | 378 | 5753 | 7156715 | `resource.rs`, `ops/activities.rs`, `ops/settings.rs` |
| `crates/http` | 119 | 898 | 763389 | `client.rs`, `endpoints.rs`, `routes/science.rs` |
| `crates/ops-conjure` | 64 | 428 | 479384 | `conjure/native_cdp/runner.rs`, `conjure/projects.rs`, `conjure/session.rs` |
| `crates/state-core` | 51 | 236 | 449999 | `channel_map.rs`, `push_replay.rs`, `domains/interactions.rs` |
| `crates/markup` | 23 | 154 | 324644 | `coded_links.rs`, `parser.rs`, `editor.rs` |
| `crates/ops-voice` | 43 | 249 | 243023 | `voice.rs`, `guild_rooms_sync.rs`, `webtransport_datagrams/quic.rs` |
| `crates/task` | 3 | 765 | 211830 | `rt.rs`, `work.rs`, `poll_timing.rs` |
| `crates/disk` | 11 | 39 | 196302 | `secrets.rs`, `budget.rs`, `push.rs` |
| `crates/ops-shop` | 31 | 214 | 178636 | `subscription_manage.rs`, `storefront_nav.rs`, `game_shop_embed.rs` |
| `crates/voice` | 29 | 81 | 178351 | `call/driver.rs`, `call/engine_event.rs`, `protocol.rs` |
| `crates/ops-surfaces` | 70 | 241 | 177444 | `dispatch.rs`, `checkpoint/mod.rs`, `game_org_invites.rs` |
| `crates/ops-quests` | 34 | 248 | 177023 | `quests.rs`, `quests/activity.rs`, `hexagon_campaign.rs` |
| `crates/ops-guild-settings` | 15 | 157 | 165082 | `onboarding.rs`, `guild_admin.rs`, `moderation.rs` |
| `crates/ops-activity-frame` | 6 | 51 | 161202 | `activity_frame.rs`, `activity_frame/frame_ui.rs`, `activity_frame/frame_share.rs` |
| `crates/api` | 39 | 177 | 159531 | `list.rs`, `list_hub.rs`, `views/members.rs` |
| `crates/net` | 18 | 47 | 157886 | `dial/mod.rs`, `capture/export.rs`, `resolver.rs` |
| `crates/media` | 26 | 98 | 126586 | `cloud_upload.rs`, `loader.rs`, `browser_jpeg.rs` |
| `crates/gateway` | 6 | 25 | 124496 | `transport.rs`, `transport/ws.rs`, `commands.rs` |
| `crates/conjure-model` | 43 | 133 | 117700 | `preview/native_cdp.rs`, `chat/mod.rs`, `debug/trace.rs` |
| `crates/ops-clips` | 14 | 84 | 107325 | `clips.rs`, `autoclips.rs`, `autoclips/ml.rs` |
| `crates/highlight` | 4 | 36 | 97952 | `lib.rs`, `shell.rs`, `asm.rs` |
| `crates/ops-store` | 2 | 52 | 93322 | `store.rs`, `writer.rs` |
| `crates/ops-apps` | 15 | 65 | 93005 | `apps.rs`, `app_storefront.rs`, `app_storefront_embed.rs` |
| `crates/ops-premium` | 24 | 108 | 91865 | `payment_entry.rs`, `saved_source_purchase.rs`, `game_server_checkout.rs` |
| `crates/ops-spotify` | 3 | 69 | 88506 | `spotify.rs`, `spotify/dealer.rs`, `connect_spotify_notice.rs` |
| `crates/intl` | 22 | 75 | 79886 | `dates.rs`, `message.rs`, `collate.rs` |
| `crates/exediff` | 10 | 60 | 78096 | `analysis.rs`, `apply.rs`, `derive.rs` |
| `crates/types-foundation` | 21 | 71 | 73091 | `channel_tabs.rs`, `quests/vtt.rs`, `telemetry_ring.rs` |
| `crates/ops-game-profile` | 14 | 68 | 63320 | `game_server_setup.rs`, `feed.rs`, `game_invite.rs` |
| `crates/log` | 15 | 80 | 63028 | `redact.rs`, `redact/upload.rs`, `log.rs` |
| `crates/types-models` | 11 | 33 | 63000 | `checkout.rs`, `app_link.rs`, `billing.rs` |
| `crates/ops-external-reports` | 4 | 33 | 60709 | `ops.rs`, `logs.rs`, `fields.rs` |
| `crates/ops-uploads` | 2 | 34 | 59109 | `uploads.rs`, `eclair_announcement.rs` |
| `crates/ops-profile` | 13 | 64 | 46031 | `application_widgets.rs`, `content_inventory_cards.rs`, `profile_widget_suggested_games.rs` |
| `crates/auth` | 4 | 18 | 44716 | `remote_auth.rs`, `webauthn_ctap.rs`, `webauthn.rs` |
| `crates/clips` | 15 | 27 | 42765 | `signals/cs2.rs`, `signals/dota.rs`, `montage.rs` |
| `crates/apps-model` | 13 | 44 | 40162 | `rpc.rs`, `frame_launch_timing.rs`, `interaction.rs` |
| `crates/ops-forums` | 10 | 42 | 39298 | `forum_composer.rs`, `forum_post_media.rs`, `game_invite_post.rs` |
| `crates/push` | 4 | 14 | 39072 | `mobile_text.rs`, `desktop.rs`, `safe_embeds.rs` |
| `crates/net-seam` | 3 | 25 | 37491 | `response.rs`, `context.rs`, `lib.rs` |
| `crates/ops-family-center` | 5 | 45 | 36692 | `page.rs`, `reviewed_writes.rs`, `family_center.rs` |
| `crates/ops-safety` | 8 | 36 | 35846 | `reporting_host.rs`, `age_verification_store.rs`, `reporting_host/session.rs` |
| `crates/premium-model` | 11 | 39 | 34728 | `payment_entry.rs`, `saved_source_token.rs`, `payment_entry/paypal.rs` |
| `crates/experiments` | 8 | 84 | 34685 | `def/mod.rs`, `apex/store.rs`, `registry.rs` |
| `crates/ops-guild-events` | 1 | 25 | 34313 | `lib.rs` |
| `crates/expressions` | 13 | 33 | 34041 | `emoji_picker.rs`, `autocomplete.rs`, `plain_mentions.rs` |
| `crates/views` | 19 | 55 | 34010 | `settings_search/index.rs`, `keybind_portal.rs`, `audit_log_changes.rs` |
| `crates/ops-search` | 6 | 32 | 33282 | `smart_search.rs`, `search.rs`, `search_header.rs` |
| `crates/channels` | 12 | 41 | 31628 | `lib.rs`, `sidebar_selectors.rs`, `unread_bars.rs` |
| `crates/chrono-node` | 3 | 17 | 29216 | `moment.rs`, `regex.rs`, `common.rs` |
| `crates/crash-reporter` | 13 | 25 | 28840 | `wer.rs`, `reporter.rs`, `injected.rs` |
| `crates/ops-chat` | 10 | 46 | 28527 | `chat_host.rs`, `conversations.rs`, `masked_links.rs` |
| `crates/games` | 7 | 22 | 28514 | `lib.rs`, `index.rs`, `overlay_usage.rs` |
| `crates/proto` | 5 | 10 | 23698 | `premium_marketing.rs`, `lib.rs`, `unknown_fields.rs` |
| `crates/shop-model` | 21 | 40 | 22941 | `boost_checkout.rs`, `css_gradient.rs`, `inbound_promotion.rs` |
| `crates/lottie` | 6 | 26 | 22745 | `render.rs`, `model.rs`, `expressions.rs` |
| `crates/ops-guild-space` | 3 | 50 | 21924 | `guild_space.rs`, `server_hub_analytics.rs`, `selectors.rs` |
| `crates/ops-expressions` | 4 | 23 | 20443 | `expression_picker_analytics.rs`, `favorite_gif_categories.rs`, `emoji_picker.rs` |
| `crates/errmon` | 10 | 22 | 19302 | `aggregator/mod.rs`, `example.rs`, `k2.rs` |
| `crates/search` | 7 | 23 | 18518 | `filters.rs`, `parse.rs`, `suggest.rs` |
| `crates/net-trace` | 5 | 10 | 18214 | `engine.rs`, `sys/unix.rs`, `display.rs` |
| `crates/analytics` | 7 | 16 | 17507 | `perf.rs`, `telemetry.rs`, `perf/screen_jank.rs` |
| `crates/html-text` | 3 | 21 | 17483 | `text_links.rs`, `lib.rs`, `htmlparser.rs` |
| `crates/ops-overlay` | 4 | 20 | 16207 | `overlay_notifications.rs`, `overlay_widget_analytics.rs`, `overlay_analytics.rs` |
| `crates/quests-model` | 6 | 26 | 14811 | `qualtrics.rs`, `native_survey.rs`, `video_quality.rs` |
| `crates/emoji-data` | 1 | 9 | 14344 | `lib.rs` |
| `crates/games-scan` | 1 | 1 | 13981 | `lib.rs` |
| `crates/ops-invites` | 1 | 14 | 13702 | `invites.rs` |
| `crates/ops-analytics` | 12 | 20 | 12859 | `video_qoe_analytics.rs`, `desktop_perf_analytics.rs`, `member_list_analytics.rs` |
| `crates/matching` | 3 | 37 | 11422 | `lib.rs`, `confusables.rs`, `fold.rs` |
| `crates/profile-model` | 7 | 25 | 10508 | `profile_clips.rs`, `badges.rs`, `profile_widget_board.rs` |
| `crates/safety-model` | 4 | 9 | 10352 | `age_verification_incode_capture.rs`, `age_verification_incode.rs`, `safety_flows.rs` |
| `crates/reporting` | 4 | 6 | 10205 | `report_target.rs`, `lib.rs`, `phoenix_report.rs` |
| `crates/ops-discovery` | 5 | 14 | 9805 | `discovery.rs`, `user_flow.rs`, `discovery_page.rs` |
| `crates/ws` | 1 | 3 | 9638 | `native.rs` |
| `crates/app-chrome` | 3 | 6 | 9116 | `changelog.rs`, `client_switch.rs`, `changelog/store.rs` |
| `crates/ops-devtools` | 1 | 13 | 8680 | `storefront_preview.rs` |
| `crates/runtime-modules` | 2 | 2 | 8649 | `manager.rs`, `fetch.rs` |
| `crates/ops-friends` | 3 | 13 | 8203 | `dm_invite_analytics.rs`, `friends_analytics.rs`, `active_now.rs` |
| `crates/ops-inbox` | 6 | 16 | 8105 | `inbox_unreads.rs`, `notifications_inbox_analytics.rs`, `icymi.rs` |
| `crates/ops-user-settings` | 3 | 9 | 7499 | `changelog.rs`, `dm_settings_upsell.rs`, `client_themes_coachmark.rs` |
| `crates/identity` | 4 | 5 | 7272 | `chromium_locale.rs`, `client_versions.rs`, `platform.rs` |
| `crates/ops-interactions` | 3 | 11 | 7137 | `interactions.rs`, `command_literal_keys.rs`, `command_recall.rs` |
| `crates/crash-outbox` | 2 | 9 | 6826 | `grouping.rs`, `scrub.rs` |
| `crates/guild-settings-model` | 5 | 8 | 6755 | `role_connections.rs`, `creator_earnings.rs`, `role_subscriptions.rs` |
| `crates/ops-in-app-feedback` | 2 | 8 | 6701 | `in_app_feedback/web.rs`, `in_app_feedback.rs` |
| `crates/inbox-model` | 2 | 5 | 6542 | `icymi/store.rs`, `notification_index.rs` |
| `crates/user-settings` | 2 | 16 | 5593 | `frecency.rs`, `lib.rs` |
| `crates/overlay-model` | 10 | 15 | 5300 | `overlay/click_zones.rs`, `overlay.rs`, `overlay/friends/game_action.rs` |
| `crates/search-query` | 1 | 3 | 4767 | `query.rs` |
| `crates/ops-app-channels` | 1 | 9 | 4528 | `app_channels.rs` |
| `crates/messaging` | 2 | 4 | 4353 | `announcement_composer.rs`, `slowmode.rs` |
| `crates/hdr` | 4 | 7 | 4328 | `gain_map.rs`, `jpeg.rs`, `webp.rs` |
| `crates/ui-state-contract` | 1 | 3 | 4281 | `retained.rs` |
| `crates/nexus-router` | 1 | 6 | 4245 | `lib.rs` |
| `crates/guild-admin` | 5 | 9 | 4228 | `automod.rs`, `guild_tag_raster.rs`, `automod/chiplets.rs` |
| `crates/types` | 2 | 3 | 4128 | `shared_generics.rs`, `js_number.rs` |
| `crates/spellcheck` | 1 | 5 | 4069 | `lib.rs` |
| `crates/guild-discovery-model` | 4 | 11 | 4018 | `guild_space.rs`, `guild_directory.rs`, `student_hub.rs` |
| `crates/ops-boosting` | 4 | 9 | 3879 | `guild_header_tooltips.rs`, `guild_boost_sidebar.rs`, `boost_checkout_copy.rs` |
| `crates/state` | 1 | 3 | 3855 | `domains/pins.rs` |
| `crates/view-rules` | 10 | 16 | 3692 | `family_controls.rs`, `guild_acronym.rs`, `try_it_out.rs` |
| `crates/onboarding-model` | 1 | 4 | 3429 | `onboarding.rs` |
| `crates/ops-onboarding` | 1 | 3 | 2926 | `onboarding_flow.rs` |
| `crates/process` | 2 | 4 | 2805 | `file_url.rs`, `user_folder.rs` |
| `crates/perf` | 4 | 4 | 2680 | `lib.rs`, `children.rs`, `run.rs` |
| `crates/chat-model` | 2 | 4 | 2624 | `poll_draft.rs`, `raging_demon.rs` |
| `crates/mux-data` | 2 | 3 | 2406 | `queue.rs`, `util.rs` |
| `crates/nexus-notify` | 2 | 6 | 2405 | `barrier.rs`, `notified.rs` |
| `crates/members` | 3 | 7 | 2399 | `subscriptions.rs`, `lib.rs`, `layout.rs` |
| `crates/reducers` | 1 | 1 | 2384 | `moderation.rs` |
| `crates/annotate` | 1 | 5 | 1979 | `lib.rs` |
| `crates/crash` | 3 | 6 | 1933 | `sdk/consent.rs`, `sdk/csp.rs`, `sdk/errmon.rs` |
| `crates/asset-pack` | 1 | 2 | 1842 | `read.rs` |
| `crates/phoenix-access` | 1 | 1 | 1678 | `login.rs` |
| `crates/conjure` | 3 | 3 | 1524 | `default_app_icon.rs`, `debug_time.rs`, `chat_toasts.rs` |
| `crates/rive-files` | 1 | 1 | 1431 | `lib.rs` |
| `crates/voice-device` | 1 | 1 | 1117 | `hardware_id.rs` |
| `crates/boosting-model` | 1 | 2 | 990 | `guild_powerups.rs` |
| `crates/app-state` | 1 | 5 | 975 | `lib.rs` |
| `crates/async-state` | 1 | 12 | 906 | `lib.rs` |
| `crates/ops-pinot` | 1 | 5 | 847 | `pinot.rs` |
| `crates/heartbeat-session` | 2 | 2 | 845 | `time_spent.rs`, `qos.rs` |
| `crates/ops-auth` | 3 | 5 | 842 | `invite_page.rs`, `passkey_ceremony.rs`, `register_web.rs` |
| `crates/shop-asset-preview` | 1 | 1 | 728 | `frames.rs` |
| `crates/timeline` | 1 | 1 | 607 | `automod_card.rs` |
| `crates/state-model` | 1 | 1 | 528 | `quests.rs` |
| `crates/dcf` | 1 | 1 | 480 | `fatigue.rs` |
| `crates/xxh64` | 1 | 2 | 432 | `lib.rs` |
| `crates/phoenix-welcome` | 1 | 1 | 425 | `shader.rs` |
| `crates/motion-math` | 1 | 2 | 391 | `keyframes.rs` |
| `crates/hash` | 1 | 1 | 380 | `lib.rs` |
| `crates/ops-feedback` | 1 | 1 | 367 | `ops.rs` |
| `crates/devtools-model` | 1 | 1 | 128 | `phoenix_bugs.rs` |
| `crates/qr` | 1 | 2 | 95 | `mask.rs` |
| `crates/rn-strings` | 1 | 1 | 58 | `hash.rs` |
| `crates/assets` | 1 | 1 | 46 | `lib.rs` |
| `crates/feature-registry` | 1 | 1 | 31 | `ordered.rs` |

## Десктоп: интерфейс и интеграция с ОС

| Крейт | Файлов | Функций | Байт | Крупнейшие файлы |
|---|---|---|---|---|
| `desktop/vendor/gpui-pre` | 92 | 53679 | 23160293 | `app.rs`, `element.rs`, `window.rs` |
| `desktop/leyline` | 145 | 1484 | 3480015 | `gpui_fields.rs`, `gpui_backend.rs`, `rich.rs` |
| `desktop/discord-desktop-voice` | 181 | 1242 | 1665087 | `voice/guild_room.rs`, `voice/call_body.rs`, `voice/soundboard.rs` |
| `desktop/discord-desktop-premium` | 107 | 894 | 1650935 | `nav/premium_checkout_modal.rs`, `nav/settings/user/subscriptions.rs`, `nav/premium_gift_checkout.rs` |
| `desktop/mana-gpui` | 130 | 1329 | 1647015 | `components/rich_text/layout.rs`, `components/selectable.rs`, `inline_box.rs` |
| `desktop/discord-desktop-devtools` | 150 | 893 | 1633213 | `features_ui/devtools/media.rs`, `features_ui/devtools/panel.rs`, `ui/devtools/memory_export.rs` |
| `desktop/discord-desktop-shared` | 30 | 3398 | 1627391 | `client_task.rs`, `bridge.rs`, `client_op.rs` |
| `desktop/discord-desktop-conjure` | 144 | 1017 | 1598377 | `conjure/chat_view.rs`, `conjure/cards_view.rs`, `conjure/builder.rs` |
| `desktop/discord-desktop-chat` | 189 | 1279 | 1512554 | `chat/list.rs`, `ui/accessories/cards.rs`, `chat/editor.rs` |
| `desktop/discord-desktop-platform` | 143 | 921 | 1350486 | `prefs.rs`, `activities/mod.rs`, `webview/card_host.rs` |
| `desktop/discord-desktop-profile` | 83 | 708 | 1298549 | `nav/profile/wishlist.rs`, `nav/profile/render.rs`, `nav/profile_widgets.rs` |
| `desktop/discord-desktop-shop` | 56 | 602 | 1120344 | `nav/shop_page.rs`, `nav/shop_product_modal.rs`, `nav/shop_checkout_modal.rs` |
| `desktop/discord-desktop-features-ui` | 171 | 826 | 1111192 | `features_ui/discord_video_player.rs`, `features_ui/profile_widget_board.rs`, `features_ui/guild_space/popular_music.rs` |
| `desktop/discord-desktop-apps` | 83 | 663 | 1090043 | `nav/game_profile/sections.rs`, `nav/apps/launcher.rs`, `nav/apps/directory/profile.rs` |
| `desktop/discord-desktop-guild-settings` | 76 | 680 | 1058851 | `nav/settings/guild/moderation/page.rs`, `nav/settings/guild/roles_page/page.rs`, `nav/settings/guild.rs` |
| `desktop/discord-desktop-quests` | 69 | 521 | 1050427 | `nav/quest_home.rs`, `nav/quest_bar.rs`, `features_ui/playground/native_surveys.rs` |
| `desktop/discord-desktop-safety` | 69 | 508 | 828169 | `nav/family_center/activity.rs`, `chat/dialogs/safety.rs`, `nav/family_center/controls.rs` |
| `desktop/discord-desktop-boosting` | 57 | 425 | 781368 | `nav/boosting/purchase_checkout.rs`, `nav/settings/guild/monetization_tier_benefits.rs`, `nav/settings/guild/monetization_tier.rs` |
| `desktop/discord-desktop-user-settings` | 66 | 465 | 754958 | `nav/settings/user/notifications.rs`, `nav/settings/user/overlay.rs`, `nav/settings/messaging.rs` |
| `desktop/discord-desktop-expressions` | 57 | 515 | 736530 | `chat/emoji_picker.rs`, `chat/sticker_picker.rs`, `chat/gif_picker.rs` |
| `desktop/discord-desktop-clips` | 41 | 341 | 651590 | `clips/gallery_view.rs`, `clips/editor/view.rs`, `clips/editor.rs` |
| `desktop/mana-foundation` | 27 | 1513 | 648818 | `window_state.rs`, `frames.rs`, `interval.rs` |
| `desktop/discord-desktop-guild-discovery` | 40 | 385 | 646759 | `nav/guild_space.rs`, `ui/accessories/cards/invite.rs`, `nav/settings/guild/landing_page.rs` |
| `desktop/vendor/gpui-pre-linux` | 38 | 424 | 626624 | `linux/platform.rs`, `linux/wayland/client.rs`, `linux/x11/client.rs` |
| `desktop/discord-desktop-friends` | 32 | 292 | 605785 | `nav/friends.rs`, `ui/member_activity_popout/mod.rs`, `nav/group_dm.rs` |
| `desktop/discord-desktop` | 70 | 357 | 601959 | `platform/test_control/ui.rs`, `ui/chat.rs`, `app.rs` |
| `desktop/discord-desktop-workspace` | 146 | 788 | 587124 | `nav/settings_kit.rs`, `nav/app_links.rs`, `ui/frame_root.rs` |
| `desktop/discord-desktop-commerce` | 74 | 456 | 578709 | `features_ui/nitro_home/mod.rs`, `features_ui/collectibles_shop.rs`, `features_ui/guild_shop.rs` |
| `desktop/discord-desktop-kit` | 89 | 651 | 517947 | `files.rs`, `settings/subnav.rs`, `text_layout/inline_flow.rs` |
| `desktop/discord-desktop-forums` | 35 | 239 | 501311 | `nav/forum.rs`, `nav/threads.rs`, `nav/forum_card.rs` |
| `desktop/vendor/gpui-pre-scheduler` | 2 | 1381 | 472273 | `executor.rs`, `scheduler.rs` |
| `desktop/discord-desktop-app-api` | 108 | 959 | 470362 | `nav/forms.rs`, `nav/purchase_authentication/controller.rs`, `menu.rs` |
| `desktop/discord-desktop-onboarding` | 26 | 275 | 430384 | `nav/settings/guild/server_guide.rs`, `nav/member/onboarding.rs`, `nav/settings/guild/onboarding_editor.rs` |
| `desktop/discord-desktop-overlay` | 33 | 184 | 325525 | `overlay/panels/layer.rs`, `overlay/panels/notes.rs`, `overlay/text_chat_widget.rs` |
| `desktop/discord-desktop-inbox` | 20 | 194 | 286529 | `nav/inbox.rs`, `nav/notifications_inbox.rs`, `nav/icymi/card.rs` |
| `desktop/discord-desktop-channel-list` | 27 | 228 | 268825 | `rows.rs`, `channel_menu.rs`, `notices.rs` |
| `desktop/discord-desktop-checkpoint` | 17 | 144 | 255925 | `nav/checkpoint/screens.rs`, `nav/checkpoint/layer.rs`, `nav/checkpoint/customization.rs` |
| `desktop/vendor/gpui-pre-wgpu` | 24 | 75 | 221744 | `cosmic_text_system.rs`, `wgpu_renderer/discord_plain.rs`, `wgpu_renderer/discord_render_effects.rs` |
| `desktop/discord-desktop-updater` | 17 | 55 | 214175 | `engine.rs`, `updater.rs`, `phoenix.rs` |
| `desktop/discord-desktop-guild-settings-view` | 23 | 107 | 201974 | `engagement.rs`, `emoji/studio.rs`, `server_tag.rs` |
| `desktop/discord-desktop-auth` | 24 | 132 | 192197 | `login.rs`, `login/unauthed_report.rs`, `nav/activate_device.rs` |
| `desktop/mana-stories` | 41 | 145 | 187883 | `guild_icons.rs`, `web_rows.rs`, `shell.rs` |
| `desktop/discord-desktop-channel-list-view` | 27 | 137 | 185955 | `create_channel.rs`, `channel_overview.rs`, `forum_upsell.rs` |
| `desktop/discord-desktop-video` | 16 | 88 | 178216 | `hw.rs`, `player.rs`, `video.rs` |
| `desktop/mana-image` | 19 | 193 | 167399 | `media.rs`, `media/store.rs`, `lottie/sticker.rs` |
| `desktop/discord-desktop-media-viewer` | 19 | 99 | 157829 | `viewer/view.rs`, `video.rs`, `video_player/dvp.rs` |
| `desktop/discord-desktop-search` | 13 | 78 | 153918 | `nav/search/results.rs`, `nav/search/popout.rs`, `nav/search/smart_block.rs` |
| `desktop/discord-desktop-user-settings-view` | 17 | 67 | 132268 | `voice/streaming.rs`, `appearance/rows.rs`, `account/rows.rs` |
| `desktop/discord-desktop-guild-rail` | 13 | 72 | 128450 | `rail/items.rs`, `rail.rs`, `rail/dnd.rs` |
| `desktop/discord-desktop-message-row` | 8 | 36 | 101405 | `chat/row_body.rs`, `chat/message_row/header.rs`, `chat/message_row.rs` |
| `desktop/discord-desktop-cef` | 12 | 56 | 100249 | `view.rs`, `remote.rs`, `host.rs` |
| `desktop/discord-desktop-auth-view` | 18 | 76 | 94535 | `phone_verification.rs`, `login.rs`, `account_edit.rs` |
| `desktop/discord-desktop-profile-view` | 16 | 87 | 91451 | `editor.rs`, `editor/fields.rs`, `editor/panel.rs` |
| `desktop/discord-desktop-guild-events` | 6 | 57 | 86734 | `nav/event_card.rs`, `nav/event_details.rs`, `nav/events.rs` |
| `desktop/discord-desktop-base` | 20 | 93 | 82352 | `features_ui/display_name.rs`, `features_ui/activity_pip.rs`, `features_ui/bot_tag.rs` |
| `desktop/discord-desktop-guild-discovery-view` | 4 | 37 | 70424 | `create_invite.rs`, `game_org_invite.rs`, `accept_invite.rs` |
| `desktop/vendor/cosmic-text` | 4 | 18 | 68416 | `shape.rs`, `font/fallback/mod.rs`, `font/system.rs` |
| `desktop/discord-desktop-forwarding` | 3 | 33 | 57630 | `dialog.rs`, `dialog_preview.rs`, `lib.rs` |
| `desktop/discord-desktop-markup` | 7 | 47 | 57602 | `chat/tree.rs`, `nav/channel_topic.rs`, `chat/markup/block_layout.rs` |
| `desktop/discord-desktop-chat-model` | 12 | 50 | 51257 | `prepare.rs`, `markup.rs`, `divider.rs` |
| `desktop/discord-desktop-private-channels-view` | 4 | 36 | 49525 | `new_message.rs`, `edit_group.rs`, `clean_up_gdms.rs` |
| `desktop/vendor/gpui-base` | 8 | 32 | 49364 | `text_selection.rs`, `scrollbar.rs`, `root.rs` |
| `desktop/orb-void-stage` | 10 | 50 | 47698 | `surface.rs`, `sprites.rs`, `rock_field.rs` |
| `desktop/discord-desktop-boosting-view` | 5 | 21 | 44768 | `marketing.rs`, `add_boosts.rs`, `apply.rs` |
| `desktop/discord-desktop-private-channels` | 3 | 24 | 44201 | `ui/sidebar/dms.rs`, `ui/sidebar/dm_row_view.rs`, `lib.rs` |
| `desktop/discord-desktop-nitro-home-view` | 10 | 18 | 43820 | `hero.rs`, `bento.rs`, `hero/art.rs` |
| `desktop/discord-desktop-chat-timeline-view` | 13 | 33 | 43800 | `text_preview_card.rs`, `text_whole.rs`, `publish.rs` |
| `desktop/discord-desktop-channel-members` | 6 | 33 | 43624 | `list.rs`, `mana_member_list.rs`, `hosted_row.rs` |
| `desktop/vendor/accesskit_atspi_common` | 4 | 24 | 43208 | `rect.rs`, `adapter.rs`, `node.rs` |
| `desktop/discord-desktop-guild-events-view` | 5 | 16 | 42682 | `create.rs`, `card.rs`, `markup.rs` |
| `desktop/discord-desktop-chat-composer-view` | 13 | 42 | 38598 | `autocomplete.rs`, `uploads/drop_area.rs`, `voice_status.rs` |
| `desktop/discord-desktop-apps-view` | 1 | 24 | 31280 | `interaction_modal.rs` |
| `desktop/discord-desktop-forwarding-view` | 3 | 17 | 22195 | `ui.rs`, `activity_share.rs`, `gates.rs` |
| `desktop/vendor/accesskit_consumer` | 3 | 35 | 21981 | `tree.rs`, `text.rs`, `node.rs` |
| `desktop/discord-desktop-guild-rail-view` | 2 | 21 | 19856 | `native.rs`, `discodo.rs` |
| `desktop/discord-desktop-quickswitcher-view` | 2 | 9 | 18262 | `nav/interactive.rs`, `nav/mod.rs` |
| `desktop/mana-gpui-tokens` | 5 | 33 | 16043 | `icons.rs`, `zoom.rs`, `tokens/themes.rs` |
| `desktop/discord-desktop-chat-embeds` | 2 | 11 | 15771 | `embeds.rs`, `field_grid.rs` |
| `desktop/discord-desktop-quests-view` | 2 | 21 | 14943 | `survey_card.rs`, `lib.rs` |
| `desktop/discord-desktop-onboarding-view` | 3 | 12 | 14462 | `channel_browser.rs`, `page.rs`, `nux.rs` |
| `desktop/discord-desktop-channel-members-view` | 5 | 11 | 12709 | `member_looks.rs`, `activity_popouts.rs`, `view_rows.rs` |
| `desktop/discord-desktop-chat-attachments` | 4 | 12 | 12129 | `tiles.rs`, `visual_placeholder.rs`, `attachments.rs` |
| `desktop/discord-desktop-voice-view` | 4 | 11 | 10549 | `console.rs`, `activity_card.rs`, `rtc_panel.rs` |
| `desktop/discord-desktop-premium-view` | 6 | 12 | 10035 | `features_ui/checkout/plan_radio_group.rs`, `features_ui/checkout/gift_plan_option.rs`, `features_ui/checkout/tier_card.rs` |
| `desktop/discord-desktop-message-preview` | 1 | 17 | 8820 | `preview_row_view.rs` |
| `desktop/mana-rive` | 3 | 7 | 8410 | `display_list.rs`, `gpu.rs`, `runtime.rs` |
| `desktop/discord-desktop-video-api` | 1 | 13 | 4869 | `stage.rs` |
| `desktop/discord-desktop-call-model` | 1 | 11 | 4727 | `call_models.rs` |
| `desktop/discord-desktop-inbox-view` | 2 | 6 | 4307 | `notification_settings.rs`, `for_later_coachmark.rs` |
| `desktop/discord-desktop-quickswitcher` | 2 | 5 | 3803 | `nav/pick.rs`, `lib.rs` |
| `desktop/discord-desktop-search-view` | 2 | 4 | 3539 | `rules.rs`, `popout.rs` |
| `desktop/discord-desktop-user-panel-view` | 2 | 8 | 2981 | `ops.rs`, `panel.rs` |
| `desktop/discord-desktop-safety-view` | 3 | 5 | 1327 | `dm_verification.rs`, `banners.rs`, `lib.rs` |
| `desktop/discord-gpui-support` | 3 | 7 | 1201 | `touchpad_fling.rs`, `frame_pacing.rs`, `file_transfer.rs` |
| `desktop/nexus-gpui` | 1 | 2 | 638 | `lib.rs` |
| `desktop/vendor/gpui-pre-http-client` | 1 | 4 | 368 | `http_client.rs` |
| `desktop/discord-desktop-shop-view` | 2 | 2 | 291 | `bundle_art.rs`, `browse.rs` |
| `desktop/discord-desktop-media-viewer-view` | 1 | 1 | 274 | `preload.rs` |
| `desktop/discord-desktop-features` | 1 | 1 | 165 | `lib.rs` |
| `desktop/discord-desktop-chat-uploads` | 1 | 1 | 128 | `files.rs` |

## Медиадвижок

| Крейт | Файлов | Функций | Байт | Крупнейшие файлы |
|---|---|---|---|---|
| `media_engine/foundation` | 26 | 159 | 1766755 | `scale/separable.rs`, `yuv.rs`, `plane.rs` |
| `media_engine/components` | 67 | 263 | 316095 | `codec/h265/parser.rs`, `codec/av1/parser.rs`, `stretch/mod.rs` |
| `media_engine/third_party` | 14 | 69 | 156464 | `bitstream.rs`, `mcu_prog.rs`, `mcu.rs` |
| `media_engine/engine` | 13 | 27 | 34905 | `link.rs`, `openh264.rs`, `library.rs` |
| `media_engine/sys` | 2 | 9 | 12499 | `library.rs`, `context.rs` |

## Сторонний код в дереве Discord

| Крейт | Файлов | Функций | Байт | Крупнейшие файлы |
|---|---|---|---|---|
| `third_party/discord-markdown` | 17 | 56 | 47351 | `range.rs`, `range/lossless.rs`, `node/inline/link/masked.rs` |
| `third_party/ruzstd` | 11 | 27 | 28672 | `fse/fse_decoder.rs`, `decoding/ringbuffer.rs`, `decoding/block_decoder.rs` |
| `third_party/minidumper` | 2 | 5 | 6128 | `ipc/server.rs`, `ipc.rs` |
