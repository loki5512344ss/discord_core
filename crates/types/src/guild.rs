use crate::{Channel, Snowflake};
use serde::{Deserialize, Serialize};

/// Also accepts unavailable guild stubs in READY.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Guild {
    pub id: Snowflake,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub unavailable: bool,
    #[serde(default)]
    pub channels: Vec<Channel>,
    #[serde(default)]
    pub threads: Vec<Channel>,
    #[serde(default)]
    pub members: Vec<crate::GuildMember>,
    #[serde(default)]
    pub emojis: Vec<crate::GuildEmoji>,
}
