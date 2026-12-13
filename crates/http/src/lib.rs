//! Discord HTTP transport.
mod chat;
mod client;
mod client_info;
mod error;
mod methods;
mod options;
mod ratelimit;
mod routes;
pub use client::{Client, build_x_super_properties_header};
pub use client_info::{RemoteClientInfo, fetch_remote_client_info};
pub use dc_types::Token;
pub use error::HttpError;
pub use options::*;
