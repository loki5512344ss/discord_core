//! Discord Gateway transport.
// Compile-time log ceiling is a credential-protection feature for dependencies.
use log as _;
mod compression;
mod config;
mod connection;
mod encoding;
mod etf;
mod heartbeat;
mod payload;
pub use config::{
    Compression, DEFAULT_CAPABILITIES, GatewayConfig, GatewayVersion, PresenceUpdate,
};
pub use connection::{Gateway, GatewayError};
pub use dc_types::Token;
pub use encoding::Encoding;
pub use payload::{Event, Ready};
