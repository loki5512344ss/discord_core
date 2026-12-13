use dc_types::Snowflake;
use serde::{Deserialize, Serialize};

/// Создание обычного public/private треда; forum/media требуют отдельного API.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateThread {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_duration: Option<u16>,
    /// Для создания без сообщения обязателен 11 (public) или 12 (private).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u16>,
}

#[derive(Debug, Clone, Copy)]
pub enum SearchScope {
    Guild(Snowflake),
    /// Только приватный канал; guild-канал ищется через Guild и channel_ids.
    Channel(Snowflake),
}

/// Документированный поднабор фильтров поиска; массив channel_ids — повтор query key.
#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    pub content: Option<String>,
    pub offset: Option<u16>,
    pub limit: Option<u8>,
    pub channel_ids: Vec<Snowflake>,
    pub author_ids: Vec<Snowflake>,
    pub min_id: Option<Snowflake>,
    pub max_id: Option<Snowflake>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct AckMessage {
    /// Ack token из предыдущего ответа; не Authorization.
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mention_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<u64>,
    /// Дни с Discord epoch (2015-01-01), не Unix timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_viewed: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AckResponse {
    pub token: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TypingResponse {
    pub message_send_cooldown_ms: Option<f64>,
    pub thread_create_cooldown_ms: Option<f64>,
}

/// Страница истории, максимум один из трёх курсоров.
#[derive(Debug, Clone)]
pub struct MessageHistory {
    pub limit: u8,
    pub before: Option<Snowflake>,
    pub after: Option<Snowflake>,
    pub around: Option<Snowflake>,
}
impl Default for MessageHistory {
    fn default() -> Self {
        Self {
            limit: 50,
            before: None,
            after: None,
            around: None,
        }
    }
}

/// Поднабор создания обычного текстового канала или категории.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateChannel {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Snowflake>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u16>,
}

/// None пропускает поле; Some(None) явно сбрасывает topic/parent_id в null.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EditChannel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Option<Snowflake>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<u16>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ChannelOverridePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_notifications: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_config: Option<Option<dc_types::MuteConfig>>,
}

/// Запрос использует map overrides, в отличие от массива в ответе/Gateway.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GuildSettingsPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_notifications: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute_config: Option<Option<dc_types::MuteConfig>>,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub channel_overrides: std::collections::BTreeMap<Snowflake, ChannelOverridePatch>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BulkAck {
    pub channel_id: Snowflake,
    pub message_id: Snowflake,
    pub read_state_type: u8,
}
