use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::Command;

pub fn lang_is_id() -> bool {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            if !value.is_empty() {
                return value.to_ascii_lowercase().starts_with("id");
            }
        }
    }
    false
}

fn summary(id: bool, date: &str, files: &[String]) -> String {
    match (id, files) {
        (true, [one]) => format!("1 file masuk: {one}"),
        (true, many) => format!("{} file masuk ke ~/Drops/{date}", many.len()),
        (false, [one]) => format!("1 file received: {one}"),
        (false, many) => format!("{} files received in ~/Drops/{date}", many.len()),
    }
}

fn action_label(id: bool) -> &'static str {
    if id { "default=Buka folder" } else { "default=Open folder" }
}

pub fn notify_batch(bin: &str, date: &str, files: &[String], day_dir: &Path) {
    let id = lang_is_id();
    let summary = summary(id, date, files);
    let action = action_label(id);
    let bin = bin.to_owned();
    let day_dir: PathBuf = day_dir.to_owned();
    tokio::spawn(async move {
        let child = Command::new(&bin)
            .arg("-a")
            .arg("Pink")
            .arg("-i")
            .arg("io.github.harikahono.Pink")
            .arg("--action")
            .arg(action)
            .arg("Pink")
            .arg(&summary)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(child) = child else {
            return;
        };
        let Ok(output) = child.wait_with_output().await else {
            return;
        };
        if String::from_utf8_lossy(&output.stdout).trim() == "default" {
            let _ = Command::new("xdg-open").arg(&day_dir).spawn();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_single_and_batch_both_languages() {
        let one = vec!["shot.png".to_owned()];
        let many = vec!["a.png".to_owned(), "b.png".to_owned(), "c.png".to_owned()];
        assert_eq!(summary(true, "2026-12-19", &one), "1 file masuk: shot.png");
        assert_eq!(summary(true, "2026-12-19", &many), "3 file masuk ke ~/Drops/2026-12-19");
        assert_eq!(summary(false, "2026-12-19", &one), "1 file received: shot.png");
        assert_eq!(summary(false, "2026-12-19", &many), "3 files received in ~/Drops/2026-12-19");
    }

    #[tokio::test]
    async fn missing_binary_is_ignored() {
        let files = vec!["a.png".to_owned()];
        notify_batch("pink-test-no-such-notify-binary", "2026-12-19", &files, Path::new("/tmp"));
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}
