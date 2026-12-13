use crate::{
    Compression, Encoding, GatewayConfig, Token,
    compression::{ZlibStream, ZstdStream},
    encoding::Documents,
    heartbeat::Heartbeat,
    payload::{self, Event, Payload},
};
use dc_types::SuperProperties;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    net::TcpStream,
    sync::broadcast,
    task::JoinHandle,
    time::{Duration, timeout},
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
const DEFAULT_URL: &str = "wss://gateway.discord.gg/";

enum StreamDecoder {
    Zstd(ZstdStream),
    Zlib(ZlibStream),
}

impl StreamDecoder {
    fn reset(&mut self) -> Result<(), GatewayError> {
        match self {
            Self::Zstd(decoder) => decoder.reset(),
            Self::Zlib(decoder) => {
                decoder.reset();
                Ok(())
            }
        }
    }

    fn feed(&mut self, bytes: &[u8]) -> Result<Vec<u8>, GatewayError> {
        match self {
            Self::Zstd(decoder) => decoder.feed(bytes),
            Self::Zlib(decoder) => decoder.feed(bytes),
        }
    }
}

/// Errors exclude wire payloads, close reasons, URLs, and credentials.
#[derive(Debug, Clone, thiserror::Error)]
pub enum GatewayError {
    #[error("invalid or expired Discord token (Gateway 4004)")]
    Unauthorized,
    #[error("invalid Gateway URL")]
    InvalidUrl,
    #[error("Gateway zstd-stream compression is not supported")]
    UnsupportedCompression,
    #[error("Gateway transport failed")]
    Transport,
    #[error("invalid Gateway payload")]
    Protocol,
    #[error("Gateway closed with fatal code {0}")]
    FatalClose(u16),
    #[error("Gateway reconnect budget exhausted")]
    ReconnectExhausted,
    #[error("Gateway event consumer lagged by {0} events")]
    Lagged(u64),
    #[error("Gateway event stream closed")]
    Closed,
}

/// Owns a background connection task; dropping it cancels all socket activity.
pub struct Gateway {
    events: broadcast::Receiver<Result<Event, GatewayError>>,
    task: JoinHandle<()>,
    terminal: Option<GatewayError>,
}
impl std::fmt::Debug for Gateway {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Gateway { .. }")
    }
}
impl Drop for Gateway {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl Gateway {
    pub async fn connect(token: Token) -> Result<Self, GatewayError> {
        Self::connect_with_url(token, DEFAULT_URL).await
    }
    pub async fn connect_with_url(token: Token, url: &str) -> Result<Self, GatewayError> {
        Self::connect_with_url_and_config(token, url, GatewayConfig::default()).await
    }
    pub async fn connect_with_config(
        token: Token,
        config: GatewayConfig,
    ) -> Result<Self, GatewayError> {
        Self::connect_with_url_and_config(token, DEFAULT_URL, config).await
    }
    pub async fn connect_with_url_and_config(
        token: Token,
        url: &str,
        config: GatewayConfig,
    ) -> Result<Self, GatewayError> {
        let decoder = match config.compression {
            Compression::None => None,
            Compression::ZstdStream => Some(StreamDecoder::Zstd(ZstdStream::new()?)),
            Compression::ZlibStream => Some(StreamDecoder::Zlib(ZlibStream::new())),
        };
        let initial = config.url(url)?;
        let super_properties = SuperProperties::new(&config.identity);
        let socket = open(&initial).await?;
        let (tx, events) = broadcast::channel(256);
        let task = tokio::spawn(async move {
            let mut connection = Connection {
                token,
                config,
                super_properties,
                initial,
                resume_url: None,
                session: None,
                sequence: None,
                socket,
                heartbeat: None,
                failures: 0,
                decoder,
                zlib_fallback_used: false,
                documents: Documents::default(),
            };
            loop {
                let result = connection.next().await;
                let fatal = result.is_err();
                if tx.send(result).is_err() || fatal {
                    break;
                }
            }
        });
        Ok(Self {
            events,
            task,
            terminal: None,
        })
    }
    pub async fn next_event(&mut self) -> Result<Event, GatewayError> {
        if let Some(error) = &self.terminal {
            return Err(error.clone());
        }
        match self.events.recv().await {
            Ok(Ok(event)) => Ok(event),
            Ok(Err(error)) => {
                self.terminal = Some(error.clone());
                Err(error)
            }
            Err(broadcast::error::RecvError::Lagged(n)) => Err(GatewayError::Lagged(n)),
            Err(broadcast::error::RecvError::Closed) => Err(GatewayError::Closed),
        }
    }
}

async fn open(url: &str) -> Result<Socket, GatewayError> {
    timeout(Duration::from_secs(10), connect_async(url))
        .await
        .map_err(|_| GatewayError::Transport)?
        .map(|(socket, _)| socket)
        .map_err(|_| GatewayError::Transport)
}

struct Connection {
    token: Token,
    config: GatewayConfig,
    super_properties: SuperProperties,
    initial: String,
    resume_url: Option<String>,
    session: Option<String>,
    sequence: Option<u64>,
    socket: Socket,
    heartbeat: Option<Heartbeat>,
    failures: u32,
    decoder: Option<StreamDecoder>,
    zlib_fallback_used: bool,
    documents: Documents,
}
impl Connection {
    fn clear_session(&mut self) {
        self.session = None;
        self.sequence = None;
        self.resume_url = None;
    }
    fn switch_to_zlib_fallback(&mut self) -> Result<bool, GatewayError> {
        if self.config.compression != Compression::ZstdStream || self.zlib_fallback_used {
            return Ok(false);
        }
        self.zlib_fallback_used = true;
        self.config.compression = Compression::ZlibStream;
        self.initial = self.config.url(&self.initial)?;
        self.resume_url = self
            .resume_url
            .as_deref()
            .map(|url| self.config.url(url))
            .transpose()?;
        self.decoder = Some(StreamDecoder::Zlib(ZlibStream::new()));
        Ok(true)
    }
    async fn send(&mut self, value: Value) -> Result<(), GatewayError> {
        let bytes = self.config.encoding.encode(&value)?;
        let message = match self.config.encoding {
            Encoding::Etf => Message::Binary(bytes.into()),
            Encoding::Json => Message::Text(
                String::from_utf8(bytes)
                    .map_err(|_| GatewayError::Protocol)?
                    .into(),
            ),
        };
        timeout(Duration::from_secs(10), self.socket.send(message))
            .await
            .map_err(|_| GatewayError::Transport)?
            .map_err(|_| GatewayError::Transport)
    }
    async fn authenticate(&mut self) -> Result<(), GatewayError> {
        let value = if let (Some(session), Some(seq)) = (&self.session, self.sequence) {
            json!({"op":6,"d":{"token":self.token.expose_secret(),"session_id":session,"seq":seq}})
        } else {
            self.super_properties.client_heartbeat_session_id =
                Some(uuid::Uuid::new_v4().to_string());
            json!({"op":2,"d":{"token":self.token.expose_secret(),"properties":serde_json::to_value(&self.super_properties).map_err(|_| GatewayError::Protocol)?,"compress":false,"capabilities":self.config.capabilities,"presence":&self.config.presence}})
        };
        self.send(value).await
    }
    async fn reconnect(&mut self, invalid_session: bool) -> Result<(), GatewayError> {
        loop {
            if self.failures >= 5 {
                return Err(GatewayError::ReconnectExhausted);
            }
            let delay = if invalid_session {
                Duration::from_secs(1)
            } else {
                Duration::from_millis(100 * (1 << self.failures))
            };
            self.failures += 1;
            tokio::time::sleep(delay).await;
            let target = self.resume_url.as_deref().unwrap_or(&self.initial);
            match open(target).await {
                Ok(socket) => {
                    self.socket = socket;
                    self.heartbeat = None;
                    if let Some(decoder) = &mut self.decoder {
                        decoder.reset()?;
                    }
                    self.documents = Documents::default();
                    return Ok(());
                }
                Err(_) => {
                    // Dial failure says nothing about session validity. Fall back
                    // to the initial host while preserving session and sequence.
                    self.resume_url = None;
                }
            }
        }
    }
    async fn heartbeat(&mut self) -> Result<(), GatewayError> {
        self.send(json!({"op":1,"d":self.sequence})).await?;
        if let Some(h) = &mut self.heartbeat {
            h.sent();
        }
        Ok(())
    }
    async fn next(&mut self) -> Result<Event, GatewayError> {
        loop {
            let value = if let Some(value) = self.documents.ready.pop_front() {
                value
            } else {
                let message = if let Some(h) = &self.heartbeat {
                    let deadline = h.next;
                    tokio::select! {
                        message = self.socket.next() => message,
                        _ = tokio::time::sleep_until(deadline) => {
                            if self.heartbeat.as_ref().is_some_and(|h| h.awaiting_ack) || self.heartbeat().await.is_err() {
                                self.reconnect(false).await?;
                            }
                            continue;
                        }
                    }
                } else {
                    match timeout(Duration::from_secs(10), self.socket.next()).await {
                        Ok(message) => message,
                        Err(_) => {
                            self.reconnect(false).await?;
                            continue;
                        }
                    }
                };
                let message = match message {
                    Some(Ok(message)) => message,
                    _ => {
                        self.reconnect(false).await?;
                        continue;
                    }
                };
                let bytes = match message {
                    Message::Text(text) => {
                        self.documents
                            .ready
                            .push_back(self.config.encoding.decode(text.as_bytes())?);
                        continue;
                    }
                    Message::Binary(bytes) => bytes.to_vec(),
                    Message::Close(frame) => {
                        if let Some(frame) = frame {
                            let code = u16::from(frame.code);
                            match code {
                                4004 => return Err(GatewayError::Unauthorized),
                                4010..=4014 => return Err(GatewayError::FatalClose(code)),
                                1000 | 1001 | 4007 | 4009 => self.clear_session(),
                                _ => {}
                            }
                        }
                        self.reconnect(false).await?;
                        continue;
                    }
                    Message::Ping(_) => {
                        let _ = self.socket.flush().await;
                        continue;
                    }
                    _ => continue,
                };
                if let Some(decoder) = &mut self.decoder {
                    match decoder.feed(&bytes) {
                        Ok(decoded) => self.documents.feed(self.config.encoding, &decoded)?,
                        Err(_) if self.switch_to_zlib_fallback()? => {
                            self.reconnect(false).await?;
                            continue;
                        }
                        Err(error) => return Err(error),
                    }
                } else {
                    self.documents
                        .ready
                        .push_back(self.config.encoding.decode(&bytes)?);
                }
                continue;
            };
            let p: Payload = serde_json::from_value(value).map_err(|_| GatewayError::Protocol)?;
            match p.op {
                10 => {
                    let milliseconds = p.d["heartbeat_interval"]
                        .as_u64()
                        .ok_or(GatewayError::Protocol)?;
                    self.heartbeat =
                        Some(Heartbeat::new(milliseconds).ok_or(GatewayError::Protocol)?);
                    if self.authenticate().await.is_err() {
                        self.reconnect(false).await?;
                    }
                }
                11 => {
                    if let Some(h) = &mut self.heartbeat {
                        h.awaiting_ack = false;
                    }
                }
                1 => {
                    if self.heartbeat().await.is_err() {
                        self.reconnect(false).await?;
                    }
                }
                7 => {
                    self.reconnect(false).await?;
                }
                9 => {
                    if p.d.as_bool() != Some(true) {
                        self.clear_session();
                    }
                    self.reconnect(true).await?;
                }
                0 => {
                    if let Some(seq) = p.s {
                        self.sequence = Some(seq);
                    }
                    let name = p.t.ok_or(GatewayError::Protocol)?;
                    let event = payload::dispatch(name, p.d).map_err(|_| GatewayError::Protocol)?;
                    if let Event::Ready(ready) = &event {
                        self.session = Some(ready.session_id.clone());
                        self.resume_url = ready
                            .resume_gateway_url
                            .as_deref()
                            .map(|url| self.config.url(url))
                            .transpose()?;
                        self.failures = 0;
                    } else if matches!(&event, Event::Unknown { name, .. } if name == "RESUMED") {
                        self.failures = 0;
                    }
                    return Ok(event);
                }
                _ => {}
            }
        }
    }
}
