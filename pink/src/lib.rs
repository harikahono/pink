pub mod auth;
pub mod notify;
pub mod store;

use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const PORT: u16 = 7465;
pub const MAX_UPLOAD_BYTES: usize = 50 * 1024 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub token: Arc<String>,
    pub drops_dir: PathBuf,
    pub notifier: Arc<dyn notify::Notifier>,
}

pub fn locale_is_id(value: &str) -> bool {
    value.to_ascii_lowercase().starts_with("id")
}

pub fn lang_is_id() -> bool {
    if let Some(locale) = sys_locale::get_locale() {
        return locale_is_id(&locale);
    }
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
    dirs::config_dir().expect("config directory is not available")
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().expect("home directory is not available")
}

pub fn token_path() -> PathBuf {
    config_dir().join("pink/token")
}

pub fn local_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

pub fn open_path(target: &Path) -> Result<(), opener::OpenError> {
    opener::open(target)
}

pub fn log(msg: &str) {
    use std::io::Write;
    // Ignore stderr errors: the release Windows build has no console.
    let _ = writeln!(std::io::stderr(), "{msg}");
    #[cfg(windows)]
    if let Some(path) = log_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "{msg}");
        }
    }
}

pub fn log_path_for(local_app_data: &Path) -> PathBuf {
    local_app_data.join("Pink").join("pink.log")
}

#[cfg(windows)]
pub fn log_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| log_path_for(&dir))
}

pub fn bind_error(port: u16, err: impl std::fmt::Display) -> String {
    format!("pink: cannot bind 0.0.0.0:{port}: {err} (is port {port} already in use?)")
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

    #[test]
    fn log_path_is_under_local_app_data() {
        let p = log_path_for(Path::new("/tmp/local"));
        assert_eq!(p, Path::new("/tmp/local/Pink/pink.log"));
    }

    #[test]
    fn bind_error_names_port() {
        let msg = bind_error(PORT, "Address already in use");
        assert!(msg.contains("port 7465"));
        assert!(msg.contains("0.0.0.0:7465"));
    }
}
