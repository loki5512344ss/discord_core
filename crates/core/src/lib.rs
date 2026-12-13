//! Discord client facade.
mod state;
use dc_gateway::Gateway;
pub use dc_gateway::{
    Compression, DEFAULT_CAPABILITIES, Encoding, Event, GatewayConfig, GatewayError,
    GatewayVersion, PresenceUpdate,
};
pub use dc_http::{
    AckMessage, AckResponse, BulkAck, ChannelOverridePatch, CreateChannel, CreateThread,
    EditChannel, GuildSettingsPatch, MessageHistory, SearchQuery, SearchScope, TypingResponse,
};
pub use dc_http::{Client, HttpError};
pub use dc_types::{
    Attachment, Channel, ChannelDelete, ChannelUpdate, ClientIdentity, Emoji, Guild, Message,
    Reaction, ReactionCountDetails, ReactionEvent, SearchResult, Snowflake, SuperProperties,
    ThreadMember, ThreadMetadata, Token, User,
};
pub use dc_types::{
    ChannelOverride, ChannelPinsUpdate, GuildEmoji, GuildEmojisUpdate, GuildMember, GuildMemberAdd,
    GuildMemberRemove, GuildMemberUpdate, GuildSettings, Invite, MessageAck, MessageReference,
    MuteConfig, PinnedMessage, PinnedMessages, ProfileDetails, ReadState, Relationship,
    RelationshipUpdate, UserProfile, UserUpdate,
};
pub use state::State;
use std::sync::Arc;
use tokio::{
    sync::{RwLock, broadcast},
    task::JoinHandle,
    time::{Duration, timeout},
};

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Gateway(#[from] GatewayError),
    #[error("timed out waiting for READY")]
    ReadyTimeout,
}

/// Authenticated client. Dropping it cancels its event pump and Gateway task.
pub struct DiscordCore {
    http: Client,
    state: Arc<RwLock<State>>,
    events: broadcast::Receiver<Result<Event, GatewayError>>,
    task: JoinHandle<()>,
}
impl std::fmt::Debug for DiscordCore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DiscordCore { .. }")
    }
}
impl Drop for DiscordCore {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl DiscordCore {
    /// Wait for successful Gateway authentication and the initial READY cache.
    pub async fn login(token: Token) -> Result<Self, CoreError> {
        Self::login_with_config(token, GatewayConfig::default()).await
    }
    /// Authenticate using explicit Gateway protocol options; HTTP stays on its configured API.
    pub async fn login_with_config(token: Token, config: GatewayConfig) -> Result<Self, CoreError> {
        let http = Client::new(token.clone()).with_identity(config.identity.clone());
        Self::start(http, Gateway::connect_with_config(token, config).await?).await
    }
    pub async fn login_with_urls(
        token: Token,
        http_base: &str,
        gateway_url: &str,
    ) -> Result<Self, CoreError> {
        Self::login_with_urls_and_config(token, http_base, gateway_url, GatewayConfig::default())
            .await
    }
    /// Use local/custom endpoints and explicit Gateway protocol options.
    pub async fn login_with_urls_and_config(
        token: Token,
        http_base: &str,
        gateway_url: &str,
        config: GatewayConfig,
    ) -> Result<Self, CoreError> {
        let http = Client::new(token.clone())
            .with_identity(config.identity.clone())
            .with_base_url(http_base)?;
        Self::start(
            http,
            Gateway::connect_with_url_and_config(token, gateway_url, config).await?,
        )
        .await
    }
    async fn start(http: Client, mut gateway: Gateway) -> Result<Self, CoreError> {
        let mut initial = State::default();
        timeout(Duration::from_secs(30), async {
            loop {
                let event = gateway.next_event().await?;
                initial.apply(&event);
                if matches!(event, Event::Ready(_)) {
                    return Ok::<_, GatewayError>(());
                }
            }
        })
        .await
        .map_err(|_| CoreError::ReadyTimeout)??;
        let state = Arc::new(RwLock::new(initial));
        let (task_events, events) = broadcast::channel(256);
        let task_state = Arc::clone(&state);
        let task = tokio::spawn(async move {
            loop {
                let result = gateway.next_event().await;
                if let Ok(event) = &result {
                    task_state.write().await.apply(event);
                }
                let fatal = result.is_err();
                let _ = task_events.send(result);
                if fatal {
                    break;
                }
            }
        });
        Ok(Self {
            http,
            state,
            events,
            task,
        })
    }
    pub fn http(&self) -> &Client {
        &self.http
    }
    /// Snapshot of the current cache; no lock escapes to the caller.
    pub async fn state(&self) -> State {
        self.state.read().await.clone()
    }
    /// Subscribe to future events. The stream closes after a terminal error.
    /// Internal Gateway lag is terminal because the cache may have missed changes.
    pub fn subscribe(&self) -> broadcast::Receiver<Result<Event, GatewayError>> {
        self.events.resubscribe()
    }
}
