use crate::{Encoding, GatewayError};
use dc_types::ClientIdentity;
use serde::Serialize;
use serde_json::Value;

/// Publicly used Gateway capability mask; best-effort and not confirmed by
/// reverse engineering of the specific Discord desktop client.
pub const DEFAULT_CAPABILITIES: u64 = 16381;

/// Best-effort initial Gateway presence, based on public protocol documentation.
/// Not confirmed by reverse engineering of the specific Phoenix client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PresenceUpdate {
    pub status: String,
    pub since: u64,
    pub activities: Vec<Value>,
    pub afk: bool,
}

impl Default for PresenceUpdate {
    fn default() -> Self {
        Self {
            status: "online".into(),
            since: 0,
            activities: Vec::new(),
            afk: false,
        }
    }
}

/// Gateway protocol version, independent of the HTTP API version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GatewayVersion {
    #[default]
    V9,
    V10,
}

/// Transport compression, with one persistent stream decoder per connection.
/// Defaults to [`Compression::ZstdStream`], as negotiated in the Electron capture.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Compression {
    /// Uncompressed transport for debugging or local servers.
    None,
    #[default]
    ZstdStream,
    ZlibStream,
}

/// Options reused for initial connections, reconnects and resume URLs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayConfig {
    pub version: GatewayVersion,
    pub encoding: Encoding,
    /// Transport compression. Defaults to zstd-stream.
    pub compression: Compression,
    /// Best-effort capability bits from public Gateway ecosystem sources.
    /// Not confirmed by reverse engineering of the specific desktop client.
    pub capabilities: u64,
    /// Initial presence. Defaults to online; `None` serializes as null in IDENTIFY.
    pub presence: Option<PresenceUpdate>,
    /// Client version and build values included in IDENTIFY properties.
    /// A standalone `dc_http::Client` needs the same value via `with_identity`.
    pub identity: ClientIdentity,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            version: GatewayVersion::default(),
            encoding: Encoding::default(),
            compression: Compression::default(),
            capabilities: DEFAULT_CAPABILITIES,
            presence: Some(PresenceUpdate::default()),
            identity: ClientIdentity::default(),
        }
    }
}

impl GatewayConfig {
    /// Build a URL, replacing the supplied query with these protocol options.
    pub fn url(&self, value: &str) -> Result<String, GatewayError> {
        let mut url = url::Url::parse(value).map_err(|_| GatewayError::InvalidUrl)?;
        if !matches!(url.scheme(), "ws" | "wss")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err(GatewayError::InvalidUrl);
        }
        url.set_query(None);
        {
            let mut query = url.query_pairs_mut();
            query.append_pair(
                "v",
                match self.version {
                    GatewayVersion::V9 => "9",
                    GatewayVersion::V10 => "10",
                },
            );
            query.append_pair(
                "encoding",
                match self.encoding {
                    Encoding::Etf => "etf",
                    Encoding::Json => "json",
                },
            );
            match self.compression {
                Compression::None => {}
                Compression::ZstdStream => {
                    query.append_pair("compress", "zstd-stream");
                }
                Compression::ZlibStream => {
                    query.append_pair("compress", "zlib-stream");
                }
            }
        }
        Ok(url.into())
    }
}
