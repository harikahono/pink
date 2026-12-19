pub mod auth;
pub mod notify;
pub mod store;

use std::path::PathBuf;
use std::sync::Arc;

pub const PORT: u16 = 7465;
pub const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub token: Arc<String>,
    pub drops_dir: PathBuf,
    pub notify_bin: String,
}

pub fn locale_is_id(value: &str) -> bool {
    value.to_ascii_lowercase().starts_with("id")
}

pub fn lang_is_id() -> bool {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key)
            && !value.is_empty()
        {
            return locale_is_id(&value);
        }
    }
    false
}

pub fn config_dir() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|s| !s.is_empty()) {
        return PathBuf::from(xdg);
    }
    home_dir().join(".config")
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("HOME is not set")
}

pub fn token_path() -> PathBuf {
    config_dir().join("pink/token")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_detection() {
        assert!(locale_is_id("id_ID.UTF-8"));
        assert!(locale_is_id("ID"));
        assert!(!locale_is_id("en_US.UTF-8"));
        assert!(!locale_is_id("C"));
        assert!(!locale_is_id(""));
    }
}