/// Errors deliberately omit response bodies and request credentials.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("invalid or expired Discord token (HTTP 401)")]
    Unauthorized,
    #[error("HTTP transport failed")]
    Transport,
    #[error("invalid HTTP base URL")]
    InvalidBaseUrl,
    #[error("invalid authorization header")]
    InvalidToken,
    #[error("message history limit must be between 1 and 100")]
    InvalidLimit,
    #[error("invalid request parameters")]
    InvalidParameters,
    #[error("search index is not ready")]
    SearchPending {
        retry_after: std::time::Duration,
        documents_indexed: u64,
    },
    #[error("Discord returned HTTP {0}")]
    Status(u16),
    #[error("invalid Discord JSON response")]
    Decode,
    #[error("Discord app page has no valid client build metadata")]
    InvalidClientInfo,
    #[error("invalid rate limit delay")]
    InvalidRateLimit,
    #[error("rate limit retry budget exhausted")]
    RateLimited,
}
