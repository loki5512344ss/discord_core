//! Основные операции пользовательского чат-клиента.
use crate::{
    BulkAck, Client, CreateChannel, EditChannel, GuildSettingsPatch, HttpError, MessageHistory,
    client::Body, methods::segment,
};
use dc_types::{
    Channel, GuildEmoji, GuildMember, GuildSettings, Invite, Message, PinnedMessages, Relationship,
    Snowflake, User, UserProfile,
};
use reqwest::Method;
use serde::Serialize;
use serde_json::{Value, json};

fn body(value: &impl Serialize) -> Result<Value, HttpError> {
    serde_json::to_value(value).map_err(|_| HttpError::InvalidParameters)
}
fn valid_name(value: &str) -> bool {
    (1..=100).contains(&value.chars().count())
}
fn invite_path(code: &str) -> Result<String, HttpError> {
    if code.is_empty() || matches!(code, "." | "..") {
        return Err(HttpError::InvalidParameters);
    }
    Ok(format!("/invites/{}", segment(code)))
}

impl Client {
    /// История с одним из before/after/around; HTTP-ответ не меняет State.
    pub async fn message_history(
        &self,
        channel: Snowflake,
        options: &MessageHistory,
    ) -> Result<Vec<Message>, HttpError> {
        if !(1..=100).contains(&options.limit)
            || [options.before, options.after, options.around]
                .iter()
                .filter(|v| v.is_some())
                .count()
                > 1
        {
            return Err(HttpError::InvalidParameters);
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        query.append_pair("limit", &options.limit.to_string());
        for (key, id) in [
            ("before", options.before),
            ("after", options.after),
            ("around", options.around),
        ] {
            if let Some(id) = id {
                query.append_pair(key, &id.to_string());
            }
        }
        self.request(
            Method::GET,
            &format!("/channels/{channel}/messages?{}", query.finish()),
            None,
        )
        .await
    }
    /// Ответ на сообщение с явным выбором упоминания автора.
    pub async fn reply_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
        content: &str,
        mention_author: bool,
    ) -> Result<Message, HttpError> {
        self.request(Method::POST,&format!("/channels/{channel}/messages"),Some(json!({"content":content,"message_reference":{"message_id":message,"channel_id":channel},"allowed_mentions":{"replied_user":mention_author}}))).await
    }
    /// Современная страница закрепов; before — ISO8601 timestamp, limit 1..=50.
    pub async fn list_pins(
        &self,
        channel: Snowflake,
        before: Option<&str>,
        limit: u8,
    ) -> Result<PinnedMessages, HttpError> {
        if !(1..=50).contains(&limit) {
            return Err(HttpError::InvalidLimit);
        }
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        query.append_pair("limit", &limit.to_string());
        if let Some(before) = before {
            query.append_pair("before", before);
        }
        self.request(
            Method::GET,
            &format!("/channels/{channel}/messages/pins?{}", query.finish()),
            None,
        )
        .await
    }
    pub async fn pin_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
    ) -> Result<(), HttpError> {
        self.execute(
            Method::PUT,
            &format!("/channels/{channel}/messages/pins/{message}"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    pub async fn unpin_message(
        &self,
        channel: Snowflake,
        message: Snowflake,
    ) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("/channels/{channel}/messages/pins/{message}"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    pub async fn channel(&self, channel: Snowflake) -> Result<Channel, HttpError> {
        self.request(Method::GET, &format!("/channels/{channel}"), None)
            .await
    }
    /// Создать текстовый/announcement-канал или категорию (0/5/4).
    pub async fn create_guild_channel(
        &self,
        guild: Snowflake,
        options: &CreateChannel,
    ) -> Result<Channel, HttpError> {
        if !valid_name(&options.name)
            || !matches!(options.kind, 0 | 4 | 5)
            || options.rate_limit_per_user.is_some_and(|v| v > 21600)
            || options
                .topic
                .as_ref()
                .is_some_and(|v| v.chars().count() > 1024)
        {
            return Err(HttpError::InvalidParameters);
        }
        self.request(
            Method::POST,
            &format!("/guilds/{guild}/channels"),
            Some(body(options)?),
        )
        .await
    }
    pub async fn edit_channel(
        &self,
        channel: Snowflake,
        options: &EditChannel,
    ) -> Result<Channel, HttpError> {
        if options.name.as_ref().is_some_and(|v| !valid_name(v))
            || options.rate_limit_per_user.is_some_and(|v| v > 21600)
            || options
                .topic
                .as_ref()
                .and_then(|v| v.as_ref())
                .is_some_and(|v| v.chars().count() > 1024)
        {
            return Err(HttpError::InvalidParameters);
        }
        self.request(
            Method::PATCH,
            &format!("/channels/{channel}"),
            Some(body(options)?),
        )
        .await
    }
    /// Возвращает удалённый/закрытый канал. Для DM закрытие не удаляет историю.
    pub async fn delete_channel(&self, channel: Snowflake) -> Result<Channel, HttpError> {
        self.request(Method::DELETE, &format!("/channels/{channel}"), None)
            .await
    }
    /// Обычный выход; специальный lurking-поток веба сюда не переносится.
    pub async fn leave_guild(&self, guild: Snowflake) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("/users/@me/guilds/{guild}"),
            Body::Json(json!({})),
        )
        .await?;
        Ok(())
    }
    pub async fn invite(&self, code: &str) -> Result<Invite, HttpError> {
        self.request(Method::GET, &invite_path(code)?, None).await
    }
    /// Минимальное принятие приглашения по готовому токену.
    pub async fn accept_invite(&self, code: &str) -> Result<Invite, HttpError> {
        self.request(Method::POST, &invite_path(code)?, Some(json!({})))
            .await
    }
    pub async fn user_profile(
        &self,
        user: Snowflake,
        guild: Option<Snowflake>,
    ) -> Result<UserProfile, HttpError> {
        let mut path = format!("/users/{user}/profile");
        if let Some(guild) = guild {
            path.push_str(&format!("?guild_id={guild}"));
        }
        self.request(Method::GET, &path, None).await
    }
    pub async fn user(&self, user: Snowflake) -> Result<User, HttpError> {
        self.request(Method::GET, &format!("/users/{user}"), None)
            .await
    }
    pub async fn guild_member(
        &self,
        guild: Snowflake,
        user: Snowflake,
    ) -> Result<GuildMember, HttpError> {
        self.request(
            Method::GET,
            &format!("/guilds/{guild}/members/{user}"),
            None,
        )
        .await
    }
    /// Документированный REST list; разрешения пользовательского аккаунта не проверены.
    pub async fn guild_members(
        &self,
        guild: Snowflake,
        after: Option<Snowflake>,
        limit: u16,
    ) -> Result<Vec<GuildMember>, HttpError> {
        if !(1..=1000).contains(&limit) {
            return Err(HttpError::InvalidLimit);
        }
        let mut path = format!("/guilds/{guild}/members?limit={limit}");
        if let Some(after) = after {
            path.push_str(&format!("&after={after}"));
        }
        self.request(Method::GET, &path, None).await
    }
    pub async fn relationships(&self) -> Result<Vec<Relationship>, HttpError> {
        self.request(Method::GET, "/users/@me/relationships", None)
            .await
    }
    /// Современное имя без discriminator либо legacy имя с discriminator.
    pub async fn request_friend(
        &self,
        username: &str,
        discriminator: Option<&str>,
    ) -> Result<(), HttpError> {
        if username.is_empty() {
            return Err(HttpError::InvalidParameters);
        }
        let mut value = json!({"username":username});
        if let Some(discriminator) = discriminator {
            value["discriminator"] = json!(discriminator);
        }
        self.execute(Method::POST, "/users/@me/relationships", Body::Json(value))
            .await?;
        Ok(())
    }
    /// Принять входящую заявку; не добавляет type для блокировки/другой операции.
    pub async fn accept_friend(&self, user: Snowflake) -> Result<(), HttpError> {
        self.execute(
            Method::PUT,
            &format!("/users/@me/relationships/{user}"),
            Body::Json(json!({})),
        )
        .await?;
        Ok(())
    }
    pub async fn remove_relationship(&self, user: Snowflake) -> Result<(), HttpError> {
        self.execute(
            Method::DELETE,
            &format!("/users/@me/relationships/{user}"),
            Body::Empty,
        )
        .await?;
        Ok(())
    }
    /// None выбирает @me (настройки приватных каналов).
    pub async fn update_guild_settings(
        &self,
        guild: Option<Snowflake>,
        options: &GuildSettingsPatch,
    ) -> Result<GuildSettings, HttpError> {
        let guild = guild.map_or_else(|| "@me".into(), |id| id.to_string());
        self.request(
            Method::PATCH,
            &format!("/users/@me/guilds/{guild}/settings"),
            Some(body(options)?),
        )
        .await
    }
    pub async fn guild_emojis(&self, guild: Snowflake) -> Result<Vec<GuildEmoji>, HttpError> {
        self.request(Method::GET, &format!("/guilds/{guild}/emojis"), None)
            .await
    }
    pub async fn bulk_ack(&self, read_states: &[BulkAck]) -> Result<(), HttpError> {
        if read_states.is_empty() {
            return Err(HttpError::InvalidParameters);
        }
        self.execute(
            Method::POST,
            "/read-states/ack-bulk",
            Body::Json(json!({"read_states":read_states})),
        )
        .await?;
        Ok(())
    }
}
