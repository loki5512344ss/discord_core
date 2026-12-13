//! Discord wire types.
mod channel;
mod chat;
mod guild;
mod message;
mod snowflake;
mod super_properties;
mod user;

pub use channel::{Channel, ChannelDelete, ChannelUpdate, ThreadMember, ThreadMetadata};
pub use chat::*;
pub use guild::Guild;
pub use message::{
    Attachment, Emoji, Message, MessageDelete, MessageUpdate, Reaction, ReactionCountDetails,
    ReactionEvent, SearchResult,
};
pub use snowflake::Snowflake;
pub use super_properties::{ClientIdentity, RemoteClientInfo, SuperProperties};
pub use user::User;

/// An explicitly supplied authorization value; no implicit prefix is added.
#[derive(Clone)]
pub struct Token(String);

impl Token {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    /// Access only when constructing an authenticated wire payload.
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token([REDACTED])")
    }
}
