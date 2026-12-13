use dc_types::{
    Channel, ChannelDelete, ChannelPinsUpdate, ChannelUpdate, Guild, GuildEmojisUpdate,
    GuildMemberAdd, GuildMemberRemove, GuildMemberUpdate, GuildSettings, Message, MessageAck,
    MessageDelete, MessageUpdate, ReactionEvent, ReadState, Relationship, RelationshipUpdate, User,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct Ready {
    pub user: User,
    pub session_id: String,
    pub resume_gateway_url: Option<String>,
    #[serde(default)]
    pub guilds: Vec<Guild>,
    #[serde(default)]
    pub private_channels: Vec<Channel>,
    #[serde(default)]
    pub relationships: Vec<Relationship>,
    pub read_state: Option<ReadStateEntries>,
    pub user_guild_settings: Option<GuildSettingsEntries>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(from = "Entries<ReadState>")]
pub struct ReadStateEntries {
    pub entries: Vec<ReadState>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "Entries<GuildSettings>")]
pub struct GuildSettingsEntries {
    pub entries: Vec<GuildSettings>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Entries<T> {
    Array(Vec<T>),
    Versioned { entries: Vec<T> },
}

impl<T> Entries<T> {
    fn into_vec(self) -> Vec<T> {
        match self {
            Self::Array(entries) | Self::Versioned { entries } => entries,
        }
    }
}

impl From<Entries<ReadState>> for ReadStateEntries {
    fn from(value: Entries<ReadState>) -> Self {
        Self {
            entries: value.into_vec(),
        }
    }
}

impl From<Entries<GuildSettings>> for GuildSettingsEntries {
    fn from(value: Entries<GuildSettings>) -> Self {
        Self {
            entries: value.into_vec(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Ready(Ready),
    MessageCreate(Message),
    MessageUpdate(MessageUpdate),
    MessageDelete(MessageDelete),
    ChannelCreate(Channel),
    ChannelUpdate(ChannelUpdate),
    ChannelDelete(ChannelDelete),
    ThreadCreate(Channel),
    ThreadUpdate(ChannelUpdate),
    ThreadDelete(ChannelDelete),
    MessageReactionAdd(ReactionEvent),
    MessageReactionRemove(ReactionEvent),
    RelationshipAdd(Relationship),
    RelationshipUpdate(RelationshipUpdate),
    RelationshipRemove(RelationshipUpdate),
    GuildMemberAdd(GuildMemberAdd),
    GuildMemberUpdate(GuildMemberUpdate),
    GuildMemberRemove(GuildMemberRemove),
    GuildEmojisUpdate(GuildEmojisUpdate),
    ChannelPinsUpdate(ChannelPinsUpdate),
    MessageAck(MessageAck),
    UserGuildSettingsUpdate(GuildSettings),
    Unknown { name: String, data: Value },
}

#[derive(Deserialize)]
pub(crate) struct Payload {
    pub op: u64,
    #[serde(default)]
    pub d: Value,
    pub s: Option<u64>,
    pub t: Option<String>,
}

pub(crate) fn dispatch(name: String, data: Value) -> Result<Event, serde_json::Error> {
    Ok(match name.as_str() {
        "READY" => Event::Ready(serde_json::from_value(data)?),
        "MESSAGE_CREATE" => Event::MessageCreate(serde_json::from_value(data)?),
        "MESSAGE_UPDATE" => Event::MessageUpdate(serde_json::from_value(data)?),
        "MESSAGE_DELETE" => Event::MessageDelete(serde_json::from_value(data)?),
        "CHANNEL_CREATE" => Event::ChannelCreate(serde_json::from_value(data)?),
        "CHANNEL_UPDATE" => Event::ChannelUpdate(serde_json::from_value(data)?),
        "CHANNEL_DELETE" => Event::ChannelDelete(serde_json::from_value(data)?),
        "THREAD_CREATE" => Event::ThreadCreate(serde_json::from_value(data)?),
        "THREAD_UPDATE" => Event::ThreadUpdate(serde_json::from_value(data)?),
        "THREAD_DELETE" => Event::ThreadDelete(serde_json::from_value(data)?),
        "MESSAGE_REACTION_ADD" => Event::MessageReactionAdd(serde_json::from_value(data)?),
        "MESSAGE_REACTION_REMOVE" => Event::MessageReactionRemove(serde_json::from_value(data)?),
        "RELATIONSHIP_ADD" => Event::RelationshipAdd(serde_json::from_value(data)?),
        "RELATIONSHIP_UPDATE" => Event::RelationshipUpdate(serde_json::from_value(data)?),
        "RELATIONSHIP_REMOVE" => Event::RelationshipRemove(serde_json::from_value(data)?),
        "GUILD_MEMBER_ADD" => Event::GuildMemberAdd(serde_json::from_value(data)?),
        "GUILD_MEMBER_UPDATE" => Event::GuildMemberUpdate(serde_json::from_value(data)?),
        "GUILD_MEMBER_REMOVE" => Event::GuildMemberRemove(serde_json::from_value(data)?),
        "GUILD_EMOJIS_UPDATE" => Event::GuildEmojisUpdate(serde_json::from_value(data)?),
        "CHANNEL_PINS_UPDATE" => Event::ChannelPinsUpdate(serde_json::from_value(data)?),
        "MESSAGE_ACK" => Event::MessageAck(serde_json::from_value(data)?),
        "USER_GUILD_SETTINGS_UPDATE" => {
            Event::UserGuildSettingsUpdate(serde_json::from_value(data)?)
        }
        _ => Event::Unknown { name, data },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ready_accepts_array_versioned_and_absent_collections() {
        for wrapped in [false, true] {
            let reads = json!([{"id":"20","last_message_id":"30"}]);
            let settings = json!([{"guild_id":"10","muted":true}]);
            let data = json!({"user":{"id":"1","username":"self"},"session_id":"s",
                "read_state":if wrapped {json!({"entries":reads,"version":1})} else {reads},
                "user_guild_settings":if wrapped {json!({"entries":settings,"version":1})} else {settings}});
            let Event::Ready(ready) = dispatch("READY".into(), data).unwrap() else {
                panic!("READY expected")
            };
            assert_eq!(ready.read_state.unwrap().entries.len(), 1);
            assert_eq!(ready.user_guild_settings.unwrap().entries.len(), 1);
        }
        let ready: Ready =
            serde_json::from_value(json!({"user":{"id":"1","username":"self"},"session_id":"s"}))
                .unwrap();
        assert!(ready.read_state.is_none() && ready.user_guild_settings.is_none());
    }

    #[test]
    fn typed_channel_thread_and_reaction_dispatch() {
        for (name, data) in [
            ("CHANNEL_CREATE", json!({"id":"20","type":1})),
            (
                "THREAD_CREATE",
                json!({"id":"21","type":11,"parent_id":"20"}),
            ),
            ("THREAD_UPDATE", json!({"id":"21","name":"new"})),
            (
                "THREAD_DELETE",
                json!({"id":"21","guild_id":"10","parent_id":"20","type":11}),
            ),
            (
                "MESSAGE_REACTION_ADD",
                json!({"channel_id":"20","message_id":"30","user_id":"2","emoji":{"id":null,"name":"👍"},"type":0}),
            ),
            (
                "MESSAGE_REACTION_REMOVE",
                json!({"channel_id":"20","message_id":"30","user_id":"2","emoji":{"id":"42","name":"x"},"burst":true,"type":1}),
            ),
        ] {
            let event = dispatch(name.into(), data).unwrap();
            assert!(!matches!(event, Event::Unknown { .. }), "{name}");
        }
    }

    #[test]
    fn chat_dispatches_are_typed() {
        for (name, data) in [
            ("RELATIONSHIP_ADD", json!({"id":"2","type":3})),
            ("RELATIONSHIP_UPDATE", json!({"id":"2","nickname":null})),
            ("RELATIONSHIP_REMOVE", json!({"id":"2","type":3})),
            (
                "GUILD_MEMBER_ADD",
                json!({"guild_id":"10","user":{"id":"2","username":"peer"},"roles":[]}),
            ),
            (
                "GUILD_MEMBER_UPDATE",
                json!({"guild_id":"10","user":{"id":"2"},"nick":null}),
            ),
            (
                "GUILD_MEMBER_REMOVE",
                json!({"guild_id":"10","user":{"id":"2"}}),
            ),
            ("GUILD_EMOJIS_UPDATE", json!({"guild_id":"10","emojis":[]})),
            (
                "CHANNEL_PINS_UPDATE",
                json!({"channel_id":"20","last_pin_timestamp":null}),
            ),
            (
                "MESSAGE_ACK",
                json!({"channel_id":"20","message_id":"30","mention_count":0}),
            ),
            (
                "USER_GUILD_SETTINGS_UPDATE",
                json!({"guild_id":"10","muted":true}),
            ),
        ] {
            assert!(
                !matches!(dispatch(name.into(), data).unwrap(), Event::Unknown { .. }),
                "{name}"
            );
        }
    }
}
