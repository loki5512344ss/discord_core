use crate::{HttpError, Token, ratelimit, routes};
use dc_types::{Channel, ClientIdentity, Guild, Message, Snowflake, SuperProperties, User};
use reqwest::{
    Method,
    header::{AUTHORIZATION, HeaderValue},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::{
    env, fs,
    path::Path,
    sync::{Arc, OnceLock},
    time::Duration,
};
use tokio::{sync::Mutex, time::Instant};

pub(crate) enum Body {
    Empty,
    Json(Value),
    Multipart {
        payload: Value,
        filename: String,
        data: Vec<u8>,
    },
}

/// Cloneable transport with a shared conservative rate-limit gate.
#[derive(Clone)]
pub struct Client {
    token: Token,
    http: reqwest::Client,
    base: String,
    gate: Arc<Mutex<Instant>>,
    super_properties: SuperProperties,
    timezone: String,
}
impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Client { token: [REDACTED], .. }")
    }
}
impl Client {
    pub fn new(token: Token) -> Self {
        Self {
            token,
            http: reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(30))
                .build()
                .expect("rustls HTTP client construction"),
            base: "https://discord.com/api/v10".into(),
            gate: Arc::new(Mutex::new(Instant::now())),
            super_properties: SuperProperties::new(&ClientIdentity::default()),
            timezone: system_timezone(),
        }
    }
    /// Override the release identity used in all subsequent HTTP requests.
    /// Pass the same value as `GatewayConfig.identity`; `DiscordCore::login*` does this.
    /// Otherwise HTTP and Gateway IDENTIFY report different versions/build numbers.
    pub fn with_identity(mut self, identity: ClientIdentity) -> Self {
        self.super_properties = SuperProperties::new(&identity);
        self
    }
    /// Replace the complete API root (including any API version path).
    pub fn with_base_url(mut self, base: &str) -> Result<Self, HttpError> {
        let url = url::Url::parse(base).map_err(|_| HttpError::InvalidBaseUrl)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(HttpError::InvalidBaseUrl);
        }
        self.base = base.trim_end_matches('/').to_owned();
        Ok(self)
    }
    pub async fn current_user(&self) -> Result<User, HttpError> {
        self.request(Method::GET, routes::CURRENT_USER, None).await
    }
    /// Up to 200 guilds (Discord user account maximum); bot pagination is out of scope.
    pub async fn guilds(&self) -> Result<Vec<Guild>, HttpError> {
        self.request(Method::GET, routes::GUILDS, None).await
    }
    pub async fn channels(&self, guild: Snowflake) -> Result<Vec<Channel>, HttpError> {
        self.request(Method::GET, &routes::channels(guild), None)
            .await
    }
    pub async fn messages(&self, channel: Snowflake, limit: u8) -> Result<Vec<Message>, HttpError> {
        if !(1..=100).contains(&limit) {
            return Err(HttpError::InvalidLimit);
        }
        self.request(
            Method::GET,
            &format!("{}?limit={limit}", routes::messages(channel)),
            None,
        )
        .await
    }
    pub async fn send_message(
        &self,
        channel: Snowflake,
        content: &str,
    ) -> Result<Message, HttpError> {
        self.request(
            Method::POST,
            &routes::messages(channel),
            Some(json!({"content":content})),
        )
        .await
    }
    pub(crate) async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        route: &str,
        body: Option<Value>,
    ) -> Result<T, HttpError> {
        self.execute(method, route, body.map_or(Body::Empty, Body::Json))
            .await?
            .json()
            .await
            .map_err(|_| HttpError::Decode)
    }

    pub(crate) async fn execute(
        &self,
        method: Method,
        route: &str,
        body: Body,
    ) -> Result<reqwest::Response, HttpError> {
        let mut authorization = HeaderValue::from_str(self.token.expose_secret())
            .map_err(|_| HttpError::InvalidToken)?;
        authorization.set_sensitive(true);
        // Serialize requests so global and per-route cooldowns cannot be bypassed by clones.
        // Conservative first-stage policy: exhausted buckets delay all routes.
        let mut deadline = self.gate.lock().await;
        for attempt in 0..=5 {
            tokio::time::sleep_until(*deadline).await;
            let mut request = self
                .http
                .request(method.clone(), format!("{}{route}", self.base))
                .header(AUTHORIZATION, authorization.clone())
                // Must equal browser_user_agent inside X-Super-Properties.
                .header(
                    reqwest::header::USER_AGENT,
                    &self.super_properties.browser_user_agent,
                )
                .header(
                    "X-Super-Properties",
                    build_x_super_properties_header(&self.super_properties),
                )
                .header(
                    reqwest::header::ACCEPT_LANGUAGE,
                    accept_language(&self.super_properties.system_locale),
                )
                .header("Sec-Fetch-Dest", SEC_FETCH_DEST)
                .header("Sec-Fetch-Mode", SEC_FETCH_MODE)
                .header("Sec-Fetch-Site", "same-origin")
                .header("X-Installation-ID", installation_id())
                .header("X-Discord-Timezone", &self.timezone);
            match &body {
                Body::Empty => {}
                Body::Json(value) => request = request.json(value),
                Body::Multipart {
                    payload,
                    filename,
                    data,
                } => {
                    // Form пересоздаётся для каждой попытки 429; байты воспроизводимы.
                    let form = reqwest::multipart::Form::new()
                        .text("payload_json", payload.to_string())
                        .part(
                            "files[0]",
                            reqwest::multipart::Part::bytes(data.clone())
                                .file_name(filename.clone()),
                        );
                    request = request.multipart(form);
                }
            }
            let response = request.send().await.map_err(|_| HttpError::Transport)?;
            let status = response.status();
            let retry_header = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<f64>().ok());
            if response
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                == Some("0")
                && let Some(seconds) = response
                    .headers()
                    .get("x-ratelimit-reset-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse().ok())
            {
                *deadline = Instant::now() + ratelimit::delay(seconds)?;
            }
            if status.as_u16() == 401 {
                return Err(HttpError::Unauthorized);
            }
            if status.as_u16() == 429 {
                let value = response.json::<Value>().await.ok();
                let seconds = value
                    .as_ref()
                    .and_then(|v| v["retry_after"].as_f64())
                    .or(retry_header)
                    .ok_or(HttpError::InvalidRateLimit)?;
                *deadline = (*deadline).max(Instant::now() + ratelimit::delay(seconds)?);
                if attempt == 5 {
                    return Err(HttpError::RateLimited);
                }
                continue;
            }
            if !status.is_success() {
                return Err(HttpError::Status(status.as_u16()));
            }
            return Ok(response);
        }
        Err(HttpError::RateLimited)
    }
}

/// REST fetch destination: best-effort, public convention, not byte-confirmed for this
/// specific client.
const SEC_FETCH_DEST: &str = "empty";
/// REST fetch mode: best-effort, public convention, not byte-confirmed for this
/// specific client. `Sec-Fetch-Site: same-origin` is byte-confirmed in Phoenix.
const SEC_FETCH_MODE: &str = "cors";

/// Separate random installation UUID shared by all HTTP clients in this process.
/// This is per-process, not a persistent-across-launches installation ID; no disk I/O.
fn installation_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| uuid::Uuid::new_v4().to_string())
}

/// Browser language preferences derived from the existing BCP 47 system locale.
fn accept_language(locale: &str) -> String {
    let mut parts = locale.split('-');
    let language = parts.next().unwrap_or_default();
    if language.is_empty()
        || !language.bytes().all(|b| b.is_ascii_alphabetic())
        || !parts.all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return "en-US,en;q=0.9".into();
    }
    let mut languages: Vec<&str> = Vec::with_capacity(4);
    for tag in [locale, language, "en-US", "en"] {
        if !languages
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(tag))
        {
            languages.push(tag);
        }
    }
    languages
        .into_iter()
        .enumerate()
        .map(|(index, tag)| {
            if index == 0 {
                tag.to_owned()
            } else {
                format!("{tag};q=0.{}", 10 - index)
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Capture the system IANA timezone at HTTP client construction; TZ takes precedence.
/// Missing, non-Unicode or unsupported sources fall back to the localtime link or UTC.
fn system_timezone() -> String {
    let tz = env::var("TZ").ok();
    let localtime = fs::read_link("/etc/localtime").ok();
    timezone_from_sources(tz.as_deref(), localtime.as_deref())
}

/// Pure source selection for deterministic tests without changing process environment.
fn timezone_from_sources(tz: Option<&str>, localtime: Option<&Path>) -> String {
    tz.and_then(timezone_name)
        .or_else(|| {
            localtime.and_then(Path::to_str).and_then(|path| {
                path.split_once("zoneinfo/")
                    .and_then(|(_, name)| timezone_name(name))
            })
        })
        .unwrap_or("UTC")
        .to_owned()
}

/// Accept IANA-shaped names (not arbitrary POSIX TZ rules); no timezone database lookup.
fn timezone_name(value: &str) -> Option<&str> {
    let value = value.strip_prefix(':').unwrap_or(value);
    let value = value
        .split_once("zoneinfo/")
        .map_or(value, |(_, name)| name);
    if matches!(value, "UTC" | "GMT") {
        return Some(value);
    }
    (value.contains('/')
        && value.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+'))
        }))
    .then_some(value)
}

/// Serialize properties as JSON and encode them using standard padded Base64.
pub fn build_x_super_properties_header(properties: &SuperProperties) -> String {
    use base64::Engine;
    let json = serde_json::to_vec(properties).expect("SuperProperties serialization is infallible");
    base64::engine::general_purpose::STANDARD.encode(json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn language_preferences_have_unique_tags_and_descending_weights() {
        for (locale, expected) in [
            ("ru-RU", "ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7"),
            ("ru", "ru,en-US;q=0.9,en;q=0.8"),
            ("en-US", "en-US,en;q=0.9"),
            ("en", "en,en-US;q=0.9"),
            ("en-GB", "en-GB,en;q=0.9,en-US;q=0.8"),
            ("EN-us", "EN-us,EN;q=0.9"),
            ("zh-Hant-TW", "zh-Hant-TW,zh;q=0.9,en-US;q=0.8,en;q=0.7"),
            ("", "en-US,en;q=0.9"),
            ("bad\r\nlocale", "en-US,en;q=0.9"),
        ] {
            assert_eq!(accept_language(locale), expected, "locale: {locale:?}");
        }
    }

    #[test]
    fn timezone_prefers_tz_then_localtime_zoneinfo_name() {
        let target = Some(Path::new("/usr/share/zoneinfo/Europe/Moscow"));
        assert_eq!(
            timezone_from_sources(Some("Asia/Tokyo"), target),
            "Asia/Tokyo"
        );
        assert_eq!(
            timezone_from_sources(Some(":Europe/Paris"), target),
            "Europe/Paris"
        );
        assert_eq!(timezone_from_sources(Some("UTC"), target), "UTC");
        assert_eq!(timezone_from_sources(None, target), "Europe/Moscow");
        assert_eq!(timezone_from_sources(Some(""), target), "Europe/Moscow");
        assert_eq!(timezone_from_sources(Some("UTC0"), target), "Europe/Moscow");
        assert_eq!(
            timezone_from_sources(
                Some("/usr/share/zoneinfo/America/Argentina/Buenos_Aires"),
                None
            ),
            "America/Argentina/Buenos_Aires"
        );
        assert_eq!(
            timezone_from_sources(None, Some(Path::new("../usr/share/zoneinfo/Etc/UTC"))),
            "Etc/UTC"
        );
    }

    #[test]
    fn timezone_falls_back_to_utc_without_usable_sources() {
        for tz in [
            None,
            Some(""),
            Some("UTC0"),
            Some("invalid\r\nvalue"),
            Some("/etc/passwd"),
            Some("Europe/../Paris"),
        ] {
            assert_eq!(timezone_from_sources(tz, None), "UTC");
            assert_eq!(
                timezone_from_sources(tz, Some(Path::new("/etc/localtime"))),
                "UTC"
            );
        }
    }
}
