use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::{is_owned_temp_profile_name, USER_WINDOW_PROFILE_PREFIX};

pub const ENV_CHROME_USER_DATA_DIR: &str = "OVERLEAF_SWITCHER_CHROME_USER_DATA_DIR";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChromeProfileDiscovery {
    pub user_data_dir: Option<String>,
    pub local_state_path: Option<String>,
    pub local_state_present: bool,
    pub profiles: Vec<ChromeProfileSummary>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChromeProfileSummary {
    pub name: String,
    pub display_name: String,
    pub email: Option<String>,
    pub profile_dir: String,
    pub cookie_store_present: bool,
    pub last_active: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub connections: Vec<u64>,
}

pub fn chrome_user_data_dir_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(path) = env::var(ENV_CHROME_USER_DATA_DIR) {
        if !path.trim().is_empty() {
            candidates.push(PathBuf::from(path));
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(local_app_data)
                    .join("Google")
                    .join("Chrome")
                    .join("User Data"),
            );
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = env::var("HOME") {
            candidates.push(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Google")
                    .join("Chrome"),
            );
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(home) = env::var("HOME") {
            let config = PathBuf::from(home).join(".config");
            candidates.push(config.join("google-chrome"));
            candidates.push(config.join("chromium"));
        }
    }

    dedupe_paths(candidates)
}

pub fn default_chrome_user_data_dir() -> Option<PathBuf> {
    let candidates = chrome_user_data_dir_candidates();
    candidates
        .iter()
        .find(|path| path.join("Local State").is_file())
        .cloned()
        .or_else(|| candidates.into_iter().next())
}

pub fn discover_chrome_profiles_from_environment() -> ChromeProfileDiscovery {
    let Some(user_data_dir) = default_chrome_user_data_dir() else {
        return ChromeProfileDiscovery {
            user_data_dir: None,
            local_state_path: None,
            local_state_present: false,
            profiles: Vec::new(),
            error: Some("Chrome user data directory was not found from environment".to_string()),
        };
    };

    match discover_chrome_profiles(&user_data_dir) {
        Ok(discovery) => discovery,
        Err(error) => ChromeProfileDiscovery {
            user_data_dir: Some(path_to_string(&user_data_dir)),
            local_state_path: Some(path_to_string(&user_data_dir.join("Local State"))),
            local_state_present: user_data_dir.join("Local State").is_file(),
            profiles: Vec::new(),
            error: Some(error.to_string()),
        },
    }
}

pub fn discover_chrome_profiles(
    user_data_dir: impl AsRef<Path>,
) -> io::Result<ChromeProfileDiscovery> {
    let user_data_dir = user_data_dir.as_ref();
    let local_state_path = user_data_dir.join("Local State");
    if !local_state_path.is_file() {
        return Ok(ChromeProfileDiscovery {
            user_data_dir: Some(path_to_string(user_data_dir)),
            local_state_path: Some(path_to_string(&local_state_path)),
            local_state_present: false,
            profiles: Vec::new(),
            error: None,
        });
    }

    let local_state = fs::read_to_string(&local_state_path)?;
    let value: Value = serde_json::from_str(&local_state)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let info_cache = value["profile"]["info_cache"].as_object();
    let last_active = value["profile"]["last_active_profiles"].as_array();

    let mut profiles = Vec::new();
    if let Some(info_cache) = info_cache {
        for (name, info) in info_cache {
            let profile_dir = user_data_dir.join(name);
            if Path::new(name).file_name() != Some(name.as_ref())
                || !profile_dir.is_dir()
                || is_non_switchable_profile_name(name)
            {
                continue;
            }
            let display_name = info
                .get("name")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
                .unwrap_or(name)
                .to_string();
            let email = info
                .get("user_name")
                .or_else(|| info.get("gaia_name"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned);
            let cookie_store_present = profile_dir.join("Network").join("Cookies").is_file()
                || profile_dir.join("Cookies").is_file();

            profiles.push(ChromeProfileSummary {
                name: name.to_string(),
                display_name,
                email,
                profile_dir: path_to_string(&profile_dir),
                cookie_store_present,
                last_active: last_active.is_some_and(|profiles| profiles.iter().any(|p| p == name)),
                connections: Vec::new(),
            });
        }
    }
    profiles.sort_by(|left, right| left.name.cmp(&right.name));

    Ok(ChromeProfileDiscovery {
        user_data_dir: Some(path_to_string(user_data_dir)),
        local_state_path: Some(path_to_string(&local_state_path)),
        local_state_present: true,
        profiles,
        error: None,
    })
}

impl ChromeProfileDiscovery {
    pub(crate) fn match_connection(&mut self, extension: &str, installation: &str, connection: u64) {
        if installation.len() != 36
            || !installation.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
        {
            return;
        }
        let value = format!("\"{installation}\"");
        let mut matches = self.profiles.iter_mut().filter(|profile| {
            let storage = Path::new(&profile.profile_dir)
                .join("Local Extension Settings")
                .join(extension);
            matches_installation(&storage, value.as_bytes()).unwrap_or(false)
        });
        if let (Some(profile), None) = (matches.next(), matches.next()) {
            profile.connections.push(connection);
        }
    }
}

// 仅读取扩展的单个安装标记。档案名只用于显示，换号始终按在线连接定位。
fn matches_installation(storage: &Path, value: &[u8]) -> io::Result<bool> {
    let key = b"oas_client_id";
    let mut latest_log = None;
    let mut table_match = None;
    for entry in fs::read_dir(storage)? {
        let entry = entry?;
        let path = entry.path();
        let log = match path.extension().and_then(|ext| ext.to_str()) {
            Some("log") => true,
            Some("ldb") => false,
            _ => continue,
        };
        if !entry.file_type()?.is_file() || entry.metadata()?.len() > 1024 * 1024 {
            return Ok(false);
        }
        let data = fs::read(path)?;
        let Some(index) = data.windows(key.len()).rposition(|w| w == key) else {
            continue;
        };
        let tail = &data[index + key.len()..];
        if log {
            // LevelDB 日志按文件编号和写入顺序追加，最后一次写入优先于旧表。
            let matches = tail.first() == Some(&(value.len() as u8))
                && tail[1..].starts_with(value);
            latest_log = latest_log.max(Some((entry.file_name(), matches)));
        } else {
            // 表中的键带 8 字节类型和序列号；多份记录不一致时不推断档案。
            let matches = tail.first() == Some(&1)
                && tail.get(8..).is_some_and(|v| v.starts_with(value))
                && !data[..index].windows(key.len()).any(|w| w == key);
            table_match = Some(table_match.unwrap_or(true) && matches);
        }
    }
    Ok(latest_log.map_or(table_match == Some(true), |(_, matches)| matches))
}

fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut unique = Vec::new();
    for path in paths {
        if !unique.iter().any(|existing| existing == &path) {
            unique.push(path);
        }
    }
    unique
}

fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn is_non_switchable_profile_name(name: &str) -> bool {
    is_owned_temp_profile_name(name) || name.starts_with(USER_WINDOW_PROFILE_PREFIX)
}
