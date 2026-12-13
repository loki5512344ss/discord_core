use crate::HttpError;
use serde_json::Value;
use std::time::Duration;

/// Best-effort release metadata parsed from the public Discord app page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteClientInfo {
    pub build_number: u64,
    pub version_hash: Option<String>,
    pub release_channel: Option<String>,
}

/// Fetch client release metadata from the unauthenticated public app page.
///
/// This is an optional utility; login and Gateway startup never call it.
///
/// # Errors
/// Returns an HTTP error if the page cannot be fetched or no longer contains
/// the expected `window.GLOBAL_ENV` JSON object.
pub async fn fetch_remote_client_info() -> Result<RemoteClientInfo, HttpError> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| HttpError::Transport)?;
    let response = client
        .get("https://discord.com/app")
        .send()
        .await
        .map_err(|_| HttpError::Transport)?;
    let status = response.status();
    if !status.is_success() {
        return Err(HttpError::Status(status.as_u16()));
    }
    let html = response.text().await.map_err(|_| HttpError::Decode)?;
    parse_global_env(&html)
}

fn parse_global_env(html: &str) -> Result<RemoteClientInfo, HttpError> {
    const ASSIGNMENT: &str = "window.GLOBAL_ENV";
    let assignment = html
        .find(ASSIGNMENT)
        .map(|index| &html[index + ASSIGNMENT.len()..])
        .ok_or(HttpError::InvalidClientInfo)?;
    let object_start = assignment
        .trim_start()
        .strip_prefix('=')
        .ok_or(HttpError::InvalidClientInfo)?
        .trim_start();
    let object_end = json_object_end(object_start).ok_or(HttpError::InvalidClientInfo)?;
    let value: Value = serde_json::from_str(&object_start[..object_end])
        .map_err(|_| HttpError::InvalidClientInfo)?;
    let build_number = value
        .get("BUILD_NUMBER")
        .and_then(Value::as_str)
        .and_then(|value| value.parse().ok())
        .ok_or(HttpError::InvalidClientInfo)?;

    Ok(RemoteClientInfo {
        build_number,
        version_hash: value
            .get("VERSION_HASH")
            .and_then(Value::as_str)
            .map(str::to_owned),
        release_channel: value
            .get("RELEASE_CHANNEL")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

fn json_object_end(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    let start = input.len() - input.trim_start().len();
    if bytes.get(start) != Some(&b'{') {
        return None;
    }

    let mut depth = 0_u32;
    let mut in_string = false;
    let mut escaped = false;
    for (index, &byte) in bytes.iter().enumerate().skip(start) {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_global_env_build_and_optional_fields() {
        let html = r#"<html><script>window.GLOBAL_ENV = {"BUILD_NUMBER":"693686","VERSION_HASH":"abc123","RELEASE_CHANNEL":"stable","nested":{"text":"} escaped \\\" quote"}};</script></html>"#;

        let info = parse_global_env(html).unwrap();

        assert_eq!(info.build_number, 693686);
        assert_eq!(info.version_hash.as_deref(), Some("abc123"));
        assert_eq!(info.release_channel.as_deref(), Some("stable"));
    }

    #[test]
    fn missing_global_env_is_a_typed_error() {
        assert!(matches!(
            parse_global_env("<html>no config</html>"),
            Err(HttpError::InvalidClientInfo)
        ));
    }

    #[test]
    fn truncated_global_env_json_is_a_typed_error() {
        assert!(matches!(
            parse_global_env(r#"window.GLOBAL_ENV = {"BUILD_NUMBER":"123""#),
            Err(HttpError::InvalidClientInfo)
        ));
    }
}
