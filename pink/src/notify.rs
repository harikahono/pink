use std::path::Path;

use notify_rust::{Notification, NotificationResponse};

use crate::lang_is_id;

pub const APP_ID: &str = "io.github.harikahono.Pink";

pub trait Notifier: Send + Sync {
    fn notify_batch(&self, date: &str, files: &[String], day_dir: &Path);
}

pub struct NativeNotifier;

impl Notifier for NativeNotifier {
    fn notify_batch(&self, date: &str, files: &[String], day_dir: &Path) {
        notify_batch(date, files, day_dir);
    }
}

pub struct NoopNotifier;

impl Notifier for NoopNotifier {
    fn notify_batch(&self, _date: &str, _files: &[String], _day_dir: &Path) {}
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
    if id { "Buka folder" } else { "Open folder" }
}

pub fn notify_batch(date: &str, files: &[String], day_dir: &Path) {
    let id = lang_is_id();
    let summary = summary(id, date, files);
    let label = action_label(id);
    let day_dir = day_dir.to_owned();
    std::thread::spawn(move || {
        let mut notification = Notification::new();
        notification
            .appname("Pink")
            .summary("Pink")
            .body(&summary)
            .icon(APP_ID)
            .action("default", label);
        #[cfg(target_os = "windows")]
        notification.app_id(APP_ID);
        let Ok(handle) = notification.show() else {
            return;
        };
        let _ = handle.wait_for_response(|response: &NotificationResponse| {
            let open = response.is_default_action()
                || matches!(response, NotificationResponse::Action(action) if action.as_str() == "default");
            if open {
                let _ = opener::open(&day_dir);
            }
        });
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

    #[test]
    fn noop_notifier_is_silent() {
        let files = vec!["a.png".to_owned()];
        NoopNotifier.notify_batch("2026-12-19", &files, Path::new("/tmp"));
        assert_eq!(action_label(true), "Buka folder");
        assert_eq!(action_label(false), "Open folder");
    }
}
