use crate::{
    Channel, Event, Guild, Message, Reaction, ReactionCountDetails, ReactionEvent, Snowflake, User,
};
use dc_types::{GuildEmoji, GuildMember, GuildSettings, ReadState, Relationship};
use std::collections::{HashMap, HashSet};

/// In-memory state populated atomically before a READY is published.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub user: Option<User>,
    pub guilds: HashMap<Snowflake, Guild>,
    pub channels: HashMap<Snowflake, Channel>,
    pub private_channels: HashMap<Snowflake, Channel>,
    pub threads: HashMap<Snowflake, Channel>,
    /// Последние 1024 сообщения, полученные через Gateway; история HTTP сюда не попадает.
    pub messages: HashMap<Snowflake, Message>,
    pub relationships: HashMap<Snowflake, Relationship>,
    pub members: HashMap<(Snowflake, Snowflake), GuildMember>,
    pub emojis: HashMap<Snowflake, Vec<GuildEmoji>>,
    /// None — настройки приватных каналов, Some(guild) — настройки сервера.
    pub guild_settings: HashMap<Option<Snowflake>, GuildSettings>,
    /// Только CHANNEL (read_state_type=0); остальные типы доступны в событиях.
    pub read_states: HashMap<Snowflake, ReadState>,
}

impl State {
    pub(crate) fn apply(&mut self, event: &Event) {
        if let Event::Ready(ready) = event {
            self.user = Some(ready.user.clone());
            self.guilds.clear();
            self.channels.clear();
            self.private_channels.clear();
            self.threads.clear();
            self.messages.clear();
            self.relationships = ready
                .relationships
                .iter()
                .map(|r| (r.id, r.clone()))
                .collect();
            self.members.clear();
            self.emojis.clear();
            self.guild_settings = ready
                .user_guild_settings
                .as_ref()
                .map(|s| s.entries.iter().map(|s| (s.guild_id, s.clone())).collect())
                .unwrap_or_default();
            self.read_states = ready
                .read_state
                .as_ref()
                .map(|s| {
                    s.entries
                        .iter()
                        .filter(|s| s.read_state_type == 0)
                        .map(|s| (s.id, s.clone()))
                        .collect()
                })
                .unwrap_or_default();
            for guild in &ready.guilds {
                self.insert_guild(guild.clone());
            }
            for channel in &ready.private_channels {
                self.insert_channel(channel.clone());
            }
        } else if let Event::ChannelCreate(channel) | Event::ThreadCreate(channel) = event {
            self.insert_channel(channel.clone());
        } else if let Event::ChannelUpdate(update) | Event::ThreadUpdate(update) = event {
            if let Ok(data) = serde_json::to_value(update)
                && let Some(channel) = self
                    .channels
                    .get(&update.id)
                    .and_then(|current| merge(current, &data))
            {
                self.insert_channel(channel);
            }
        } else if let Event::ChannelDelete(channel) | Event::ThreadDelete(channel) = event {
            self.remove_channel(channel.id);
        } else if let Event::MessageCreate(message) = event {
            self.messages.insert(message.id, message.clone());
            if self.messages.len() > 1024
                && let Some(oldest) = self.messages.keys().copied().min()
            {
                self.messages.remove(&oldest);
            }
        } else if let Event::MessageUpdate(update) = event {
            if let Some(message) = self.messages.get_mut(&update.id) {
                if let Some(content) = &update.content {
                    message.content.clone_from(content);
                }
                if let Some(author) = &update.author {
                    message.author.clone_from(author);
                }
                if let Some(attachments) = &update.attachments {
                    message.attachments.clone_from(attachments);
                }
                if let Some(reactions) = &update.reactions {
                    message.reactions.clone_from(reactions);
                }
                if let Some(pinned) = update.pinned {
                    message.pinned = pinned;
                }
                if let Some(timestamp) = &update.edited_timestamp {
                    message.edited_timestamp.clone_from(timestamp);
                }
            }
        } else if let Event::MessageDelete(message) = event {
            self.messages.remove(&message.id);
        } else if let Event::MessageReactionAdd(reaction) = event {
            self.apply_reaction(reaction, true);
        } else if let Event::MessageReactionRemove(reaction) = event {
            self.apply_reaction(reaction, false);
        } else if let Event::RelationshipAdd(relationship) = event {
            self.relationships
                .insert(relationship.id, relationship.clone());
        } else if let Event::RelationshipUpdate(update) = event {
            if let Ok(data) = serde_json::to_value(update)
                && let Some(relationship) = self
                    .relationships
                    .get(&update.id)
                    .and_then(|r| merge(r, &data))
            {
                self.relationships.insert(update.id, relationship);
            }
        } else if let Event::RelationshipRemove(update) = event {
            self.relationships.remove(&update.id);
        } else if let Event::GuildMemberAdd(add) = event {
            if let Some(user) = &add.member.user {
                self.members
                    .insert((add.guild_id, user.id), add.member.clone());
                self.sync_members(add.guild_id);
            }
        } else if let Event::GuildMemberUpdate(update) = event {
            let key = (update.guild_id, update.user.id);
            if let Ok(data) = serde_json::to_value(update)
                && let Some(member) = self.members.get(&key).and_then(|m| merge(m, &data))
            {
                self.members.insert(key, member);
                self.sync_members(update.guild_id);
            }
        } else if let Event::GuildMemberRemove(remove) = event {
            self.members.remove(&(remove.guild_id, remove.user.id));
            self.sync_members(remove.guild_id);
        } else if let Event::GuildEmojisUpdate(update) = event {
            self.emojis.insert(update.guild_id, update.emojis.clone());
            if let Some(guild) = self.guilds.get_mut(&update.guild_id) {
                guild.emojis.clone_from(&update.emojis);
            }
        } else if let Event::ChannelPinsUpdate(update) = event {
            if let Some(mut channel) = self.channels.get(&update.channel_id).cloned() {
                channel
                    .last_pin_timestamp
                    .clone_from(&update.last_pin_timestamp);
                self.insert_channel(channel);
            }
        } else if let Event::MessageAck(ack) = event {
            if ack.read_state_type != 0 {
                return;
            }
            let state = self.read_states.entry(ack.channel_id).or_insert(ReadState {
                id: ack.channel_id,
                read_state_type: 0,
                last_message_id: None,
                mention_count: None,
            });
            state.last_message_id = Some(ack.message_id);
            if let Some(count) = ack.mention_count {
                state.mention_count = Some(count);
            }
        } else if let Event::UserGuildSettingsUpdate(update) = event {
            self.apply_settings(update);
        } else if let Event::Unknown { name, data } = event {
            let Some(id) = data
                .get("id")
                .and_then(|v| serde_json::from_value::<Snowflake>(v.clone()).ok())
            else {
                return;
            };
            match name.as_str() {
                "GUILD_CREATE" => {
                    if let Ok(guild) = serde_json::from_value::<Guild>(data.clone()) {
                        self.insert_guild(guild);
                    }
                }
                "GUILD_UPDATE" => {
                    if let Some(guild) = self.guilds.get(&id).and_then(|guild| merge(guild, data)) {
                        self.insert_guild(guild);
                    }
                }
                "GUILD_DELETE" => {
                    if data.get("unavailable").and_then(|v| v.as_bool()) == Some(true) {
                        if let Some(guild) = self.guilds.get_mut(&id) {
                            guild.unavailable = true;
                        }
                    } else {
                        let removed: HashSet<_> = self
                            .channels
                            .values()
                            .filter(|channel| channel.guild_id == Some(id))
                            .map(|channel| channel.id)
                            .collect();
                        self.guilds.remove(&id);
                        self.members.retain(|(guild, _), _| *guild != id);
                        self.emojis.remove(&id);
                        self.guild_settings.remove(&Some(id));
                        self.read_states
                            .retain(|channel, _| !removed.contains(channel));
                        self.channels
                            .retain(|_, channel| channel.guild_id != Some(id));
                        self.threads
                            .retain(|_, channel| channel.guild_id != Some(id));
                        self.messages.retain(|_, message| {
                            message.guild_id != Some(id) && !removed.contains(&message.channel_id)
                        });
                    }
                }
                "CHANNEL_CREATE" | "CHANNEL_UPDATE" => {
                    let channel = self
                        .channels
                        .get(&id)
                        .and_then(|channel| merge(channel, data))
                        .or_else(|| serde_json::from_value::<Channel>(data.clone()).ok());
                    if let Some(channel) = channel {
                        self.insert_channel(channel);
                    }
                }
                "CHANNEL_DELETE" => self.remove_channel(id),
                _ => {}
            }
        }
    }

    fn insert_guild(&mut self, mut guild: Guild) {
        self.members.retain(|(id, _), _| *id != guild.id);
        for member in &guild.members {
            if let Some(user) = &member.user {
                self.members.insert((guild.id, user.id), member.clone());
            }
        }
        self.emojis.insert(guild.id, guild.emojis.clone());
        self.channels
            .retain(|_, channel| channel.guild_id != Some(guild.id));
        self.threads
            .retain(|_, channel| channel.guild_id != Some(guild.id));
        for channel in &mut guild.channels {
            channel.guild_id = Some(guild.id);
            self.channels.insert(channel.id, channel.clone());
        }
        for thread in &mut guild.threads {
            thread.guild_id = Some(guild.id);
            self.channels.insert(thread.id, thread.clone());
            self.threads.insert(thread.id, thread.clone());
        }
        self.guilds.insert(guild.id, guild);
    }

    fn insert_channel(&mut self, channel: Channel) {
        // Обновление канала не удаляет его сообщения.
        self.private_channels.remove(&channel.id);
        self.threads.remove(&channel.id);
        for guild in self.guilds.values_mut() {
            guild.channels.retain(|c| c.id != channel.id);
            guild.threads.retain(|c| c.id != channel.id);
        }
        let thread = matches!(channel.kind, 10..=12);
        if let Some(guild) = channel.guild_id.and_then(|id| self.guilds.get_mut(&id)) {
            if thread {
                guild.threads.push(channel.clone());
            } else {
                guild.channels.push(channel.clone());
            }
        }
        if thread {
            self.threads.insert(channel.id, channel.clone());
        }
        if matches!(channel.kind, 1 | 3 | 18) {
            self.private_channels.insert(channel.id, channel.clone());
        }
        self.channels.insert(channel.id, channel);
    }

    fn apply_reaction(&mut self, event: &ReactionEvent, add: bool) {
        let Some(message) = self.messages.get_mut(&event.message_id) else {
            return;
        };
        if message.channel_id != event.channel_id || event.kind > 1 {
            return;
        }
        let burst = event.burst || event.kind == 1;
        let is_self = self
            .user
            .as_ref()
            .is_some_and(|user| user.id == event.user_id);
        let index = message
            .reactions
            .iter()
            .position(|r| match (r.emoji.id, event.emoji.id) {
                (Some(a), Some(b)) => a == b,
                (None, None) => r.emoji.name == event.emoji.name,
                _ => false,
            });
        let index = match index {
            Some(index) => index,
            None if add => {
                message.reactions.push(Reaction {
                    count: 0,
                    emoji: event.emoji.clone(),
                    me: false,
                    me_burst: false,
                    count_details: ReactionCountDetails::default(),
                });
                message.reactions.len() - 1
            }
            None => return,
        };
        let reaction = &mut message.reactions[index];
        let count = if burst {
            &mut reaction.count_details.burst
        } else {
            &mut reaction.count_details.normal
        };
        *count = if add {
            count.saturating_add(1)
        } else {
            count.saturating_sub(1)
        };
        reaction.count = reaction
            .count_details
            .normal
            .saturating_add(reaction.count_details.burst);
        if is_self {
            if burst {
                reaction.me_burst = add;
            } else {
                reaction.me = add;
            }
        }
        if reaction.count == 0 {
            message.reactions.remove(index);
        }
    }

    fn remove_channel(&mut self, id: Snowflake) {
        // Удаление категории не удаляет обычные дочерние каналы.
        // Треды, в отличие от них, не существуют без своего родителя.
        let mut removed: HashSet<_> = self
            .threads
            .values()
            .filter(|thread| thread.parent_id == Some(id))
            .map(|thread| thread.id)
            .collect();
        removed.insert(id);
        self.channels.retain(|id, _| !removed.contains(id));
        self.private_channels.retain(|id, _| !removed.contains(id));
        self.threads.retain(|id, _| !removed.contains(id));
        self.messages
            .retain(|_, message| !removed.contains(&message.channel_id));
        self.read_states.retain(|id, _| !removed.contains(id));
        for settings in self.guild_settings.values_mut() {
            settings
                .channel_overrides
                .retain(|c| !removed.contains(&c.channel_id));
        }
        for guild in self.guilds.values_mut() {
            guild
                .channels
                .retain(|channel| !removed.contains(&channel.id));
            guild
                .threads
                .retain(|channel| !removed.contains(&channel.id));
        }
    }

    fn sync_members(&mut self, guild_id: Snowflake) {
        if let Some(guild) = self.guilds.get_mut(&guild_id) {
            guild.members = self
                .members
                .iter()
                .filter(|((g, _), _)| *g == guild_id)
                .map(|(_, m)| m.clone())
                .collect();
        }
    }

    fn apply_settings(&mut self, update: &GuildSettings) {
        let Some(current) = self.guild_settings.get_mut(&update.guild_id) else {
            self.guild_settings.insert(update.guild_id, update.clone());
            return;
        };
        if let Some(value) = update.muted {
            current.muted = Some(value);
        }
        if let Some(value) = update.message_notifications {
            current.message_notifications = Some(value);
        }
        if let Some(value) = &update.mute_config {
            current.mute_config = Some(value.clone());
        }
        for override_update in &update.channel_overrides {
            if let Some(existing) = current
                .channel_overrides
                .iter_mut()
                .find(|c| c.channel_id == override_update.channel_id)
            {
                if let Ok(data) = serde_json::to_value(override_update)
                    && let Some(merged) = merge(existing, &data)
                {
                    *existing = merged;
                }
            } else {
                current.channel_overrides.push(override_update.clone());
            }
        }
    }
}

/// Merge partial lifecycle payloads without replacing absent fields by defaults.
fn merge<T: serde::Serialize + serde::de::DeserializeOwned>(
    current: &T,
    update: &serde_json::Value,
) -> Option<T> {
    let mut value = serde_json::to_value(current).ok()?;
    merge_value(&mut value, update);
    serde_json::from_value(value).ok()
}

fn merge_value(current: &mut serde_json::Value, update: &serde_json::Value) {
    if let (Some(current), Some(update)) = (current.as_object_mut(), update.as_object()) {
        for (key, value) in update {
            if let Some(old) = current.get_mut(key) {
                merge_value(old, value);
            } else {
                current.insert(key.clone(), value.clone());
            }
        }
    } else {
        *current = update.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn apply(state: &mut State, name: &str, data: serde_json::Value) {
        state.apply(&Event::Unknown {
            name: name.into(),
            data,
        });
    }

    #[test]
    fn chat_state_merges_updates_removes_scoped_data_and_resets() {
        let mut state = State::default();
        let ready=serde_json::from_value(json!({"user":{"id":"1","username":"self"},"session_id":"s","relationships":[{"id":"2","type":3,"nickname":"old"}],"read_state":{"entries":[{"id":"20","last_message_id":"29","mention_count":4}]},"user_guild_settings":{"entries":[{"guild_id":"10","muted":true,"channel_overrides":[{"channel_id":"20","muted":true}]}]}})).unwrap();
        state.apply(&Event::Ready(ready));
        assert_eq!(state.relationships[&Snowflake(2)].kind, 3);
        assert_eq!(state.read_states[&Snowflake(20)].mention_count, Some(4));
        assert_eq!(state.guild_settings[&Some(Snowflake(10))].muted, Some(true));
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","channels":[{"id":"20","type":0}],"members":[{"user":{"id":"2","username":"peer"},"roles":["4"],"nick":"old"}],"emojis":[{"id":"40","name":"party"}]}),
        );
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"11","channels":[{"id":"21","type":0}]}),
        );
        let event = |name: &str, data| dc_gateway_event_for_test(name, data);
        state.apply(&event(
            "RELATIONSHIP_UPDATE",
            json!({"id":"2","nickname":null}),
        ));
        assert_eq!(state.relationships[&Snowflake(2)].kind, 3);
        assert_eq!(state.relationships[&Snowflake(2)].nickname, None);
        state.apply(&event(
            "GUILD_MEMBER_UPDATE",
            json!({"guild_id":"10","user":{"id":"2"},"nick":null}),
        ));
        let member = &state.members[&(Snowflake(10), Snowflake(2))];
        assert_eq!(member.nick, None);
        assert_eq!(member.roles, vec![Snowflake(4)]);
        assert_eq!(member.user.as_ref().unwrap().username, "peer");
        state.apply(&event(
            "GUILD_EMOJIS_UPDATE",
            json!({"guild_id":"10","emojis":[]}),
        ));
        assert!(state.emojis[&Snowflake(10)].is_empty());
        state.apply(&event(
            "CHANNEL_PINS_UPDATE",
            json!({"channel_id":"20","last_pin_timestamp":"now"}),
        ));
        assert_eq!(
            state.channels[&Snowflake(20)].last_pin_timestamp.as_deref(),
            Some("now")
        );
        assert_eq!(
            state.guilds[&Snowflake(10)].channels[0]
                .last_pin_timestamp
                .as_deref(),
            Some("now")
        );
        state.apply(&event(
            "MESSAGE_ACK",
            json!({"channel_id":"20","message_id":"30"}),
        ));
        assert_eq!(
            state.read_states[&Snowflake(20)].last_message_id,
            Some(Snowflake(30))
        );
        assert_eq!(state.read_states[&Snowflake(20)].mention_count, Some(4));
        state.apply(&event("USER_GUILD_SETTINGS_UPDATE",json!({"guild_id":"10","message_notifications":1,"channel_overrides":[{"channel_id":"20","message_notifications":2}]})));
        let settings = &state.guild_settings[&Some(Snowflake(10))];
        assert_eq!(settings.muted, Some(true));
        assert_eq!(settings.channel_overrides[0].muted, Some(true));
        state.apply(&event("RELATIONSHIP_REMOVE", json!({"id":"2","type":3})));
        assert!(state.relationships.is_empty());
        state.apply(&event(
            "GUILD_MEMBER_REMOVE",
            json!({"guild_id":"10","user":{"id":"2"}}),
        ));
        assert!(state.members.is_empty());
        state.apply(&event(
            "GUILD_MEMBER_ADD",
            json!({"guild_id":"11","user":{"id":"3","username":"other"},"roles":[]}),
        ));
        state.apply(&event(
            "MESSAGE_ACK",
            json!({"channel_id":"21","message_id":"31","mention_count":1}),
        ));
        apply(&mut state, "GUILD_DELETE", json!({"id":"10"}));
        assert!(!state.emojis.contains_key(&Snowflake(10)));
        assert!(!state.guild_settings.contains_key(&Some(Snowflake(10))));
        assert!(!state.read_states.contains_key(&Snowflake(20)));
        assert!(state.read_states.contains_key(&Snowflake(21)));
        assert_eq!(state.members.len(), 1);
        state.apply(&Event::Ready(
            serde_json::from_value(json!({"user":{"id":"1","username":"self"},"session_id":"new"}))
                .unwrap(),
        ));
        assert!(
            state.members.is_empty()
                && state.emojis.is_empty()
                && state.guild_settings.is_empty()
                && state.read_states.is_empty()
        );
    }

    fn dc_gateway_event_for_test(name: &str, data: serde_json::Value) -> Event {
        match name {
            "RELATIONSHIP_UPDATE" => {
                Event::RelationshipUpdate(serde_json::from_value(data).unwrap())
            }
            "RELATIONSHIP_REMOVE" => {
                Event::RelationshipRemove(serde_json::from_value(data).unwrap())
            }
            "GUILD_MEMBER_ADD" => Event::GuildMemberAdd(serde_json::from_value(data).unwrap()),
            "GUILD_MEMBER_UPDATE" => {
                Event::GuildMemberUpdate(serde_json::from_value(data).unwrap())
            }
            "GUILD_MEMBER_REMOVE" => {
                Event::GuildMemberRemove(serde_json::from_value(data).unwrap())
            }
            "GUILD_EMOJIS_UPDATE" => {
                Event::GuildEmojisUpdate(serde_json::from_value(data).unwrap())
            }
            "CHANNEL_PINS_UPDATE" => {
                Event::ChannelPinsUpdate(serde_json::from_value(data).unwrap())
            }
            "MESSAGE_ACK" => Event::MessageAck(serde_json::from_value(data).unwrap()),
            "USER_GUILD_SETTINGS_UPDATE" => {
                Event::UserGuildSettingsUpdate(serde_json::from_value(data).unwrap())
            }
            _ => panic!("unknown test event"),
        }
    }

    #[test]
    fn message_update_replaces_present_fields_and_preserves_absent_fields() {
        let mut state = State::default();
        let mut message: serde_json::Value =
            serde_json::from_str(include_str!("../../types/tests/fixtures/message.json")).unwrap();
        message["attachments"] =
            json!([{"id":"40","filename":"a.txt","size":1,"url":"u","proxy_url":"p"}]);
        message["reactions"] = json!([{"count":2,"emoji":{"id":null,"name":"👍"},"count_details":{"normal":2,"burst":0}}]);
        message["edited_timestamp"] = json!("old");
        state.apply(&Event::MessageCreate(
            serde_json::from_value(message).unwrap(),
        ));
        let update = |data| Event::MessageUpdate(serde_json::from_value(data).unwrap());
        state.apply(&update(
            json!({"id":"30","channel_id":"20","content":"new"}),
        ));
        let message = &state.messages[&Snowflake(30)];
        assert_eq!(message.attachments.len(), 1);
        assert_eq!(message.reactions[0].count, 2);
        assert_eq!(message.edited_timestamp.as_deref(), Some("old"));
        state.apply(&update(json!({"id":"30","channel_id":"20","attachments":[],"reactions":[],"edited_timestamp":null})));
        let message = &state.messages[&Snowflake(30)];
        assert!(message.attachments.is_empty());
        assert!(message.reactions.is_empty());
        assert_eq!(message.edited_timestamp, None);
        state.apply(&update(json!({"id":"30","channel_id":"20","edited_timestamp":"new-time","reactions":[{"count":3,"emoji":{"id":null,"name":"👍"},"count_details":{"normal":2,"burst":1}}]})));
        state.apply(&update(
            json!({"id":"30","channel_id":"20","content":"last"}),
        ));
        let message = &state.messages[&Snowflake(30)];
        assert_eq!(message.edited_timestamp.as_deref(), Some("new-time"));
        assert_eq!(message.reactions[0].count, 3);
        assert_eq!(message.content, "last");
    }

    #[test]
    fn deleting_parent_removes_its_threads_and_messages_only() {
        let mut state = State::default();
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","channels":[{"id":"20","type":0},{"id":"25","type":0}],"threads":[{"id":"21","parent_id":"20","type":11},{"id":"22","parent_id":"20","type":12},{"id":"26","parent_id":"25","type":11}]}),
        );
        for (id, channel) in [(31, 21), (32, 22), (36, 26)] {
            state.apply(&Event::MessageCreate(serde_json::from_value(json!({"id":id.to_string(),"channel_id":channel.to_string(),"author":{"id":"1","username":"self"}})).unwrap()));
        }
        state.apply(&Event::ChannelDelete(
            serde_json::from_value(json!({"id":"20"})).unwrap(),
        ));
        assert!(!state.channels.contains_key(&Snowflake(20)));
        for id in [21, 22] {
            assert!(!state.channels.contains_key(&Snowflake(id)));
            assert!(!state.threads.contains_key(&Snowflake(id)));
        }
        assert_eq!(state.guilds[&Snowflake(10)].threads.len(), 1);
        assert_eq!(state.guilds[&Snowflake(10)].channels.len(), 1);
        assert_eq!(state.messages.len(), 1);
        assert!(state.messages.contains_key(&Snowflake(36)));
    }

    #[test]
    fn deleting_guild_preserves_messages_in_other_unknown_channels() {
        let mut state = State::default();
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","channels":[{"id":"20","type":0}],"threads":[{"id":"21","type":11,"parent_id":"20"}]}),
        );
        for (id, channel, guild) in [
            (30, 20, None),
            (31, 21, None),
            (40, 50, Some("11")),
            (41, 51, None),
            (42, 99, Some("10")),
        ] {
            state.apply(&Event::MessageCreate(serde_json::from_value(json!({"id":id.to_string(),"channel_id":channel.to_string(),"guild_id":guild,"author":{"id":"1","username":"self"}})).unwrap()));
        }
        apply(&mut state, "GUILD_DELETE", json!({"id":"10"}));
        assert!(state.messages.contains_key(&Snowflake(40)));
        assert!(state.messages.contains_key(&Snowflake(41)));
        assert_eq!(state.messages.len(), 2);
        assert!(state.channels.is_empty() && state.threads.is_empty());
    }

    #[test]
    fn guild_and_channel_lifecycle_updates_cache() {
        let mut state = State::default();
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","name":"old","channels":[{"id":"20","name":"old","type":0}]}),
        );
        assert_eq!(state.channels[&Snowflake(20)].guild_id, Some(Snowflake(10)));
        apply(&mut state, "GUILD_UPDATE", json!({"id":"10","name":"new"}));
        assert_eq!(state.guilds[&Snowflake(10)].name, "new");
        apply(
            &mut state,
            "CHANNEL_UPDATE",
            json!({"id":"20","name":"new"}),
        );
        assert_eq!(state.channels[&Snowflake(20)].name.as_deref(), Some("new"));
        assert_eq!(
            state.guilds[&Snowflake(10)].channels[0].name.as_deref(),
            Some("new")
        );
        apply(
            &mut state,
            "CHANNEL_CREATE",
            json!({"id":"21","guild_id":"10","type":0}),
        );
        assert_eq!(state.guilds[&Snowflake(10)].channels.len(), 2);
        apply(&mut state, "CHANNEL_DELETE", json!({"id":"21"}));
        assert!(!state.channels.contains_key(&Snowflake(21)));
        apply(
            &mut state,
            "GUILD_DELETE",
            json!({"id":"10","unavailable":true}),
        );
        assert!(state.guilds[&Snowflake(10)].unavailable);
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","name":"back","channels":[{"id":"20","type":0}]}),
        );
        assert!(!state.guilds[&Snowflake(10)].unavailable);
        apply(&mut state, "GUILD_DELETE", json!({"id":"10"}));
        assert!(state.guilds.is_empty());
        assert!(state.channels.is_empty());
    }

    #[test]
    fn dm_threads_reactions_and_fresh_ready() {
        let mut state = State::default();
        let dm: Channel = serde_json::from_value(
            json!({"id":"20","type":1,"recipients":[{"id":"2","username":"peer"}]}),
        )
        .unwrap();
        state.apply(&Event::ChannelCreate(dm));
        assert_eq!(
            state.private_channels[&Snowflake(20)].recipients[0].id,
            Snowflake(2)
        );
        let thread: Channel = serde_json::from_value(json!({"id":"21","type":11,"guild_id":"10","parent_id":"20","name":"old","thread_metadata":{"archived":false,"locked":false,"auto_archive_duration":60,"archive_timestamp":"now"}})).unwrap();
        state.apply(&Event::ThreadCreate(thread));
        state.apply(&Event::ThreadUpdate(
            serde_json::from_value(json!({"id":"21","name":"new"})).unwrap(),
        ));
        assert_eq!(state.threads[&Snowflake(21)].parent_id, Some(Snowflake(20)));
        assert_eq!(state.channels[&Snowflake(21)].name.as_deref(), Some("new"));
        let message =
            serde_json::from_str(include_str!("../../types/tests/fixtures/message.json")).unwrap();
        state.apply(&Event::MessageCreate(message));
        let reaction = |id: &str, burst: bool| {
            serde_json::from_value(json!({"channel_id":"20","message_id":"30","user_id":id,"emoji":{"id":null,"name":"👍"},"burst":burst,"type":if burst {1} else {0}})).unwrap()
        };
        state.user = Some(serde_json::from_value(json!({"id":"1","username":"self"})).unwrap());
        state.apply(&Event::MessageReactionAdd(reaction("1", false)));
        state.apply(&Event::MessageReactionAdd(reaction("2", true)));
        let r = &state.messages[&Snowflake(30)].reactions[0];
        assert_eq!(
            (
                r.count,
                r.count_details.normal,
                r.count_details.burst,
                r.me,
                r.me_burst
            ),
            (2, 1, 1, true, false)
        );
        state.apply(&Event::MessageReactionRemove(reaction("1", false)));
        state.apply(&Event::MessageReactionRemove(reaction("1", false)));
        let r = &state.messages[&Snowflake(30)].reactions[0];
        assert_eq!(
            (r.count, r.count_details.normal, r.count_details.burst, r.me),
            (1, 0, 1, false)
        );
        state.apply(&Event::MessageReactionRemove(reaction("2", true)));
        assert!(state.messages[&Snowflake(30)].reactions.is_empty());
        let custom = |name: &str| {
            serde_json::from_value(json!({"channel_id":"20","message_id":"30","user_id":"2","emoji":{"id":"42","name":name},"type":0})).unwrap()
        };
        state.apply(&Event::MessageReactionAdd(custom("old")));
        state.apply(&Event::MessageReactionRemove(custom("renamed")));
        assert!(state.messages[&Snowflake(30)].reactions.is_empty());
        state.apply(&Event::ThreadDelete(
            serde_json::from_value(json!({"id":"21"})).unwrap(),
        ));
        assert!(!state.threads.contains_key(&Snowflake(21)));
        assert!(!state.channels.contains_key(&Snowflake(21)));
        let ready =
            serde_json::from_value(json!({"user":{"id":"1","username":"self"},"session_id":"s"}))
                .unwrap();
        state.apply(&Event::Ready(ready));
        assert!(
            state.private_channels.is_empty()
                && state.threads.is_empty()
                && state.messages.is_empty()
        );
    }

    #[test]
    fn guild_threads_and_partial_metadata_remain_consistent() {
        let mut state = State::default();
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","threads":[{"id":"21","type":11,"parent_id":"20","thread_metadata":{"archived":false,"locked":false,"auto_archive_duration":60,"archive_timestamp":"now"}}]}),
        );
        assert_eq!(state.threads[&Snowflake(21)].guild_id, Some(Snowflake(10)));
        state.apply(&Event::ThreadUpdate(
            serde_json::from_value(
                json!({"id":"21","name":null,"thread_metadata":{"archived":true}}),
            )
            .unwrap(),
        ));
        let metadata = state.threads[&Snowflake(21)]
            .thread_metadata
            .as_ref()
            .unwrap();
        assert!(metadata.archived);
        assert_eq!(metadata.auto_archive_duration, 60);
        assert!(
            state.channels[&Snowflake(21)]
                .thread_metadata
                .as_ref()
                .unwrap()
                .archived
        );
        apply(&mut state, "GUILD_DELETE", json!({"id":"10"}));
        assert!(state.threads.is_empty() && state.channels.is_empty());
    }
    #[test]
    fn read_state_cache_ignores_other_types_and_ready_replaces_it() {
        let mut state = State::default();
        let ready = |reads, settings| {
            Event::Ready(serde_json::from_value(json!({"user":{"id":"1","username":"self"},"session_id":"s","read_state":reads,"user_guild_settings":settings})).unwrap())
        };
        state.apply(&ready(json!({"entries":[{"id":"20","last_message_id":"30","read_state_type":0},{"id":"20","last_message_id":"99","read_state_type":1}]}),json!({"entries":[]})));
        assert_eq!(
            state.read_states[&Snowflake(20)].last_message_id,
            Some(Snowflake(30))
        );
        state.apply(&dc_gateway_event_for_test(
            "MESSAGE_ACK",
            json!({"channel_id":"20","message_id":"98","mention_count":9,"read_state_type":1}),
        ));
        assert_eq!(
            state.read_states[&Snowflake(20)].last_message_id,
            Some(Snowflake(30))
        );
        state.apply(&ready(
            json!([{"id":"21","last_message_id":"31"}]),
            json!([{"guild_id":"10","muted":true}]),
        ));
        assert!(!state.read_states.contains_key(&Snowflake(20)));
        assert_eq!(
            state.read_states[&Snowflake(21)].last_message_id,
            Some(Snowflake(31))
        );
        assert_eq!(state.guild_settings[&Some(Snowflake(10))].muted, Some(true));
        state.apply(&ready(json!([]), json!([])));
        assert!(state.read_states.is_empty() && state.guild_settings.is_empty());
    }

    #[test]
    fn member_joined_at_preserves_absent_and_clears_null() {
        let mut state = State::default();
        apply(
            &mut state,
            "GUILD_CREATE",
            json!({"id":"10","members":[{"user":{"id":"2","username":"peer"},"joined_at":"old"}]}),
        );
        state.apply(&dc_gateway_event_for_test(
            "GUILD_MEMBER_UPDATE",
            json!({"guild_id":"10","user":{"id":"2"},"nick":"new"}),
        ));
        assert_eq!(
            state.members[&(Snowflake(10), Snowflake(2))]
                .joined_at
                .as_deref(),
            Some("old")
        );
        state.apply(&dc_gateway_event_for_test(
            "GUILD_MEMBER_UPDATE",
            json!({"guild_id":"10","user":{"id":"2"},"joined_at":null}),
        ));
        assert_eq!(
            state.members[&(Snowflake(10), Snowflake(2))].joined_at,
            None
        );
        assert_eq!(state.guilds[&Snowflake(10)].members[0].joined_at, None);
    }
}
