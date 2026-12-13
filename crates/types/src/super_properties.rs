use serde::Serialize;
use serde_json::Value;
use std::{env, fs, process::Command, sync::OnceLock};
use uuid::Uuid;

/// Chromium version byte-confirmed in the audited Phoenix binary (December 2026).
/// Public values become stale; update manually from a current desktop client UA.
/// Other byte-confirmed UA platforms, for future reference only:
/// `Windows NT 10.0; Win64; x64` and `Macintosh; Intel Mac OS X 10_15_7`.
const CHROME_VERSION: &str = "152.0.7977.169";
/// Electron version byte-confirmed alongside [`CHROME_VERSION`]; update manually.
const ELECTRON_VERSION: &str = "44.12.0";

/// Best-effort release metadata parsed from the public Discord app page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteClientInfo {
    pub build_number: u64,
    pub version_hash: Option<String>,
    pub release_channel: Option<String>,
}

/// Release information supplied by the application embedding `dc-types`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIdentity {
    pub release_channel: String,
    pub client_version: String,
    pub client_build_number: u64,
    pub native_build_number: Option<u64>,
    pub client_launch_id: String,
    pub launch_signature: String,
}

impl ClientIdentity {
    /// Apply explicitly fetched release metadata without making a network request.
    ///
    /// Replaces the client build number and, when supplied, the release channel.
    /// Other identity fields are preserved. The web bundle's `version_hash` is
    /// not the desktop `client_version` and has no matching identity field.
    /// Fetching metadata remains the caller's choice; login never fetches it.
    ///
    /// # Examples
    ///
    /// ```
    /// use dc_types::{ClientIdentity, RemoteClientInfo};
    ///
    /// let info = RemoteClientInfo {
    ///     build_number: 693686,
    ///     version_hash: Some("abc123".into()),
    ///     release_channel: Some("stable".into()),
    /// };
    /// let identity = ClientIdentity::default().with_remote_info(&info);
    /// assert_eq!(identity.client_build_number, 693686);
    /// assert_eq!(identity.release_channel, "stable");
    /// ```
    #[must_use]
    pub fn with_remote_info(mut self, info: &RemoteClientInfo) -> Self {
        self.client_build_number = info.build_number;
        if let Some(channel) = &info.release_channel {
            self.release_channel.clone_from(channel);
        }
        self
    }
}

impl Default for ClientIdentity {
    fn default() -> Self {
        static PROCESS_IDS: OnceLock<(String, String)> = OnceLock::new();
        let (client_launch_id, launch_signature) =
            PROCESS_IDS.get_or_init(|| (Uuid::new_v4().to_string(), Uuid::new_v4().to_string()));
        Self {
            release_channel: "stable".into(),
            client_version: env!("CARGO_PKG_VERSION").into(),
            client_build_number: 0,
            native_build_number: None,
            client_launch_id: client_launch_id.clone(),
            launch_signature: launch_signature.clone(),
        }
    }
}

/// Ordered native Linux client properties used by HTTP and Gateway IDENTIFY.
#[derive(Debug, Clone, Serialize)]
pub struct SuperProperties {
    pub os: String,
    pub browser: String,
    pub release_channel: String,
    pub client_version: String,
    pub os_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_version_is_release: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_sdk_version: Option<String>,
    pub os_arch: String,
    pub app_arch: String,
    pub system_locale: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_client_mods: Option<bool>,
    pub design_id: u32,
    pub client_launch_id: String,
    pub browser_user_agent: String,
    pub browser_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_manager: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distro: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime_environment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_build_revision: Option<String>,
    pub client_build_number: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_build_number: Option<u64>,
    pub client_event_source: Value,
    pub launch_signature: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_heartbeat_session_id: Option<String>,
    pub client_app_state: String,
}

impl SuperProperties {
    /// Collect runtime Linux details and combine them with configured release values.
    pub fn new(identity: &ClientIdentity) -> Self {
        let arch = env::consts::ARCH.to_owned();
        let locale = ["LC_ALL", "LANG"]
            .into_iter()
            .find_map(|name| bcp47_locale(&env::var(name).ok()?))
            .unwrap_or_else(|| "en-US".into());
        let browser_user_agent = format!(
            "Mozilla/5.0 (X11; Linux {arch}) AppleWebKit/537.36 (KHTML, like Gecko) discord/{} Chrome/{CHROME_VERSION} Electron/{ELECTRON_VERSION} Safari/537.36",
            identity.client_version
        );
        Self {
            os: "linux".into(),
            browser: "Discord Client".into(),
            release_channel: identity.release_channel.clone(),
            client_version: identity.client_version.clone(),
            os_version: kernel_release().unwrap_or_else(|| "unknown".into()),
            os_version_is_release: None,
            os_sdk_version: None,
            os_arch: arch.clone(),
            app_arch: arch,
            system_locale: locale,
            has_client_mods: None,
            design_id: 4,
            client_launch_id: identity.client_launch_id.clone(),
            browser_user_agent,
            browser_version: identity.client_version.clone(),
            window_manager: Some(window_manager()),
            distro: distro_name(),
            runtime_environment: Some("native".into()),
            // "unknown" is the fallback literal confirmed in the Phoenix constructor.
            display_server: Some(
                if env::var_os("WAYLAND_DISPLAY").is_some() {
                    "wayland"
                } else if env::var_os("DISPLAY").is_some() {
                    "x11"
                } else {
                    "unknown"
                }
                .into(),
            ),
            os_build_revision: None,
            client_build_number: identity.client_build_number,
            native_build_number: identity.native_build_number,
            client_event_source: Value::Null,
            launch_signature: identity.launch_signature.clone(),
            client_heartbeat_session_id: None,
            client_app_state: "focused".into(),
        }
    }
}

/// Kernel release as printed by `uname -r`, without spawning a process.
fn kernel_release() -> Option<String> {
    let from_proc = fs::read_to_string("/proc/sys/kernel/osrelease").ok();
    let value = match from_proc {
        Some(value) => value,
        None => {
            let output = Command::new("uname").arg("-r").output().ok()?;
            if !output.status.success() {
                return None;
            }
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
    };
    Some(value.trim().to_owned()).filter(|value| !value.is_empty())
}

/// Convert a POSIX locale (`ru_RU.UTF-8@euro`) to BCP 47 (`ru-RU`).
/// `C`/`POSIX` carry no language and fall through to the next source.
fn bcp47_locale(value: &str) -> Option<String> {
    let language = value.split(['.', '@']).next()?.trim();
    if language.is_empty() || language == "C" || language == "POSIX" {
        return None;
    }
    Some(language.replace('_', "-"))
}

/// `<desktop>,<session>`; the `unknown,unknown` fallback is confirmed in Phoenix,
/// the XDG_CURRENT_DESKTOP/GDMSESSION sources follow the Electron client (assumption).
fn window_manager() -> String {
    let var = |name| {
        env::var(name)
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "unknown".into())
    };
    format!("{},{}", var("XDG_CURRENT_DESKTOP"), var("GDMSESSION"))
}

fn distro_name() -> Option<String> {
    // os-release(5): /etc/os-release takes precedence over /usr/lib/os-release.
    let contents = fs::read_to_string("/etc/os-release")
        .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
        .ok()?;
    os_release_distro(&contents)
}

fn os_release_distro(contents: &str) -> Option<String> {
    let field = |name: &str| {
        contents.lines().find_map(|line| {
            let value = line.trim().strip_prefix(name)?.strip_prefix('=')?.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(value);
            // Empty values (PRETTY_NAME="") count as unset and fall through.
            Some(value.to_owned()).filter(|value| !value.is_empty())
        })
    };
    field("PRETTY_NAME").or_else(|| field("ID"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_falls_back_from_empty_pretty_name_to_id() {
        assert_eq!(
            os_release_distro("ID=nixos\nPRETTY_NAME=\"NixOS 25.11\"\n").as_deref(),
            Some("NixOS 25.11")
        );
        assert_eq!(
            os_release_distro("PRETTY_NAME=\"\"\nID=nixos\n").as_deref(),
            Some("nixos")
        );
        assert_eq!(
            os_release_distro("PRETTY_NAME=''\nID='arch'\n").as_deref(),
            Some("arch")
        );
        assert_eq!(os_release_distro("PRETTY_NAME=\nID=\"\"\n"), None);
    }

    #[test]
    fn posix_locales_become_bcp47() {
        assert_eq!(bcp47_locale("ru_RU.UTF-8").as_deref(), Some("ru-RU"));
        assert_eq!(bcp47_locale("de_DE@euro").as_deref(), Some("de-DE"));
        assert_eq!(bcp47_locale("en").as_deref(), Some("en"));
        assert_eq!(bcp47_locale("C.UTF-8"), None);
        assert_eq!(bcp47_locale("POSIX"), None);
        assert_eq!(bcp47_locale(""), None);
    }
}
