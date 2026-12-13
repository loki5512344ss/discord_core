use crate::{
    AckMessage, AckResponse, Client, CreateThread, HttpError, SearchQuery, SearchScope,
    TypingResponse, client::Body, ratelimit,
};
use dc_types::{Channel, Message, SearchResult, Snowflake, User};
use reqwest::Method;
use serde_json::json;

/// Кодировать один сегмент, включая /, %, ?, # и custom emoji colon.
pub(crate) fn segment(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

fn reaction(channel: Snowflake, message: Snowflake, emoji: &str) -> String {
    format!(
        "/channels/{channel}/messages/{message}/reactions/{}",
        segment(emoji)
    )
}

impl Client {
    /// Открыть DM с одним пользователем.
    pub async fn create_dm(&self, recipient: Snowflake) -> Result<Channel, HttpError> {
        self.request(
            Method::POST,
            "/users/@me/channels",
            Some(json!({"recipients":[recipient]})),
        )
        .await
    }
    /// Активные приватные каналы, включая group DM.
    pub async fn list_dms(&self) -> Result<Vec<Channel>, HttpError> {
        self.request(Method::GET, "/users/@me/channels", None).await
    }
    /// Создать тред из сообщения (Some) или обычный public/private тред (None).
    pub async fn create_thread(
        &self,
        channel: Snowflake,
        message: Option<Snowflake>,
        options: &CreateThread,
    ) -> Result<Channel, HttpError> {
        if options.name.is_empty()
            || options.name.chars().count() > 100
            || options
                .auto_archive_duration
                .is_some_and(|v| ![60, 1440, 4320, 10080].contains(&v))
            || options.rate_limit_per_user.is_some_and(|v| v > 21600)
            || (message.is_none() && !matches!(options.kind, Some(11 | 12)))
        {
            return Err(HttpError::InvalidParameters);
        }
        let mut body = serde_json::to_value(options).map_err(|_| HttpError::InvalidParameters)?;
        let route = if let Some(message) = message {
            body.as_object_mut()
                .expect("serialized struct")
                .remove("type");
            body.as_object_mut()
                .expect("serialized struct")
                .remove("invitable");
            format!("/channels/{channel}/messages/{message}/threads")
        } else {
            if options.kind != Some(12) {
                body.as_object_mut()
                    .expect("serialized struct")
                    .remove("invitable");
            }
            format!("/channels/{channel}/threads")
        };
        self.request(Method::POST, &route, Some(body)).await
    }
    pub async fn join_thread(&self, thread: Snowflake) -> Result<(), HttpError> {
        self.execute(
            Method::PUT,
            &format!("/channels/{thread}/thread-members/@me"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    pub async fn leave_thread(&self, thread: Snowflake) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("/channels/{thread}/thread-members/@me"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    /// Обычная реакция (type=0).
    pub async fn add_reaction(
        &self,
        channel: Snowflake,
        message: Snowflake,
        emoji: &str,
    ) -> Result<(), HttpError> {
        self.execute(
            Method::PUT,
            &format!("{}/@me", reaction(channel, message, emoji)),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    /// Удалить свою обычную реакцию (type=0).
    pub async fn remove_reaction(
        &self,
        channel: Snowflake,
        message: Snowflake,
        emoji: &str,
    ) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("{}/0/@me", reaction(channel, message, emoji)),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    pub async fn list_reactors(
        &self,
        channel: Snowflake,
        message: Snowflake,
        emoji: &str,
        after: Option<Snowflake>,
        limit: u8,
    ) -> Result<Vec<User>, HttpError> {
        if !(1..=100).contains(&limit) {
            return Err(HttpError::InvalidLimit);
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        if let Some(after) = after {
            query.append_pair("after", &after.to_string());
        }
        query.append_pair("limit", &limit.to_string());
        self.request(
            Method::GET,
            &format!("{}?{}", reaction(channel, message, emoji), query.finish()),
            None,
        )
        .await
    }
    /// Изменить только content, сохранив существующие вложения.
    pub async fn edit_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
        content: &str,
    ) -> Result<Message, HttpError> {
        self.request(
            Method::PATCH,
            &format!("/channels/{channel}/messages/{message}"),
            Some(json!({"content":content})),
        )
        .await
    }
    pub async fn delete_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
    ) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("/channels/{channel}/messages/{message}"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    /// Отправить сообщение с файлом через multipart. Доступность этого пути для
    /// user-account не проверена; cloud upload — отдельный протокол.
    pub async fn upload_attachment(
        &self,
        channel: Snowflake,
        filename: &str,
        data: Vec<u8>,
        content: &str,
    ) -> Result<Message, HttpError> {
        let payload = json!({"content":content,"attachments":[{"id":0,"filename":filename}]});
        self.execute(
            Method::POST,
            &format!("/channels/{channel}/messages"),
            Body::Multipart {
                payload,
                filename: filename.into(),
                data,
            },
        )
        .await?
        .json()
        .await
        .map_err(|_| HttpError::Decode)
    }
    pub async fn search_messages(
        &self,
        scope: SearchScope,
        options: &SearchQuery,
    ) -> Result<SearchResult, HttpError> {
        if options.offset.is_some_and(|v| v > 9975)
            || options.limit.is_some_and(|v| !(1..=25).contains(&v))
            || options
                .content
                .as_ref()
                .is_some_and(|v| v.chars().count() > 1024)
            || options.channel_ids.len() > 500
            || options.author_ids.len() > 100
            || (matches!(scope, SearchScope::Channel(_)) && !options.channel_ids.is_empty())
        {
            return Err(HttpError::InvalidParameters);
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        if let Some(content) = &options.content {
            query.append_pair("content", content);
        }
        if let Some(offset) = options.offset {
            query.append_pair("offset", &offset.to_string());
        }
        if let Some(limit) = options.limit {
            query.append_pair("limit", &limit.to_string());
        }
        for id in &options.channel_ids {
            query.append_pair("channel_id", &id.to_string());
        }
        for id in &options.author_ids {
            query.append_pair("author_id", &id.to_string());
        }
        if let Some(id) = options.min_id {
            query.append_pair("min_id", &id.to_string());
        }
        if let Some(id) = options.max_id {
            query.append_pair("max_id", &id.to_string());
        }
        let query = query.finish();
        let mut route = match scope {
            SearchScope::Guild(id) => format!("/guilds/{id}/messages/search"),
            SearchScope::Channel(id) => format!("/channels/{id}/messages/search"),
        };
        if !query.is_empty() {
            route.push('?');
            route.push_str(&query);
        }
        let response = self.execute(Method::GET, &route, Body::Empty).await?;
        if response.status().as_u16() == 202 {
            let value: serde_json::Value = response.json().await.map_err(|_| HttpError::Decode)?;
            let retry_after =
                ratelimit::delay(value["retry_after"].as_f64().ok_or(HttpError::Decode)?)?;
            let documents_indexed = value["documents_indexed"]
                .as_u64()
                .ok_or(HttpError::Decode)?;
            return Err(HttpError::SearchPending {
                retry_after,
                documents_indexed,
            });
        }
        response.json().await.map_err(|_| HttpError::Decode)
    }
    pub async fn ack_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
        options: &AckMessage,
    ) -> Result<AckResponse, HttpError> {
        if options.mention_count.is_some() && options.manual != Some(true) {
            return Err(HttpError::InvalidParameters);
        }
        self.request(
            Method::POST,
            &format!("/channels/{channel}/messages/{message}/ack"),
            Some(serde_json::to_value(options).map_err(|_| HttpError::InvalidParameters)?),
        )
        .await
    }
    pub async fn trigger_typing(&self, channel: Snowflake) -> Result<TypingResponse, HttpError> {
        let response = self
            .execute(
                Method::POST,
                &format!("/channels/{channel}/typing"),
                Body::Empty,
            )
            .await?;
        if response.status().as_u16() == 204 {
            return Ok(TypingResponse::default());
        }
        response.json().await.map_err(|_| HttpError::Decode)
    }
}
