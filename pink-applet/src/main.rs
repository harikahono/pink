use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Alignment, Length, Limits, Subscription, window::Id};
use cosmic::prelude::*;
use cosmic::widget;
use cosmic::widget::qr_code;

const PORT: u16 = 7465;
const APP_ID: &str = "io.github.harikahono.Pink";

enum ServerStatus {
    Running,
    Failed(String),
}

struct Strings {
    folder: &'static str,
    browser: &'static str,
    no_token: &'static str,
    error_prefix: &'static str,
}

fn locale_is_id(value: &str) -> bool {
    value.to_ascii_lowercase().starts_with("id")
}

fn lang_is_id() -> bool {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            if !value.is_empty() {
                return locale_is_id(&value);
            }
        }
    }
    false
}

fn strings() -> Strings {
    strings_for(lang_is_id())
}

fn strings_for(id: bool) -> Strings {
    if id {
        Strings {
            folder: "Buka ~/Drops",
            browser: "Buka di browser",
            no_token: "Token belum ada — server belum jalan.",
            error_prefix: "Server gagal jalan",
        }
    } else {
        Strings {
            folder: "Open ~/Drops",
            browser: "Open in browser",
            no_token: "No token yet — the server is not running.",
            error_prefix: "Server failed to start",
        }
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn token_path() -> PathBuf {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"));
    config.join("pink/token")
}

fn drops_dir() -> PathBuf {
    home_dir().join("Drops")
}

fn read_token() -> Option<String> {
    let token = std::fs::read_to_string(token_path()).ok()?;
    let token = token.trim();
    if token.is_empty() { None } else { Some(token.to_owned()) }
}

fn local_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_loopback() => Some(ip),
        _ => None,
    }
}

fn bootstrap_url() -> Option<String> {
    let ip = local_ip()?;
    let token = read_token()?;
    Some(format!("http://{ip}:{PORT}/?t={token}"))
}

fn server_bin() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(sibling) = exe.parent().map(|dir| dir.join("pink")) {
            if sibling.is_file() {
                return sibling;
            }
        }
    }
    PathBuf::from("pink")
}

fn spawn_server() -> std::io::Result<tokio::process::Child> {
    let mut cmd = std::process::Command::new(server_bin());
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        let parent = libc::getpid();
        cmd.pre_exec(move || {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            if libc::getppid() != parent {
                libc::_exit(1);
            }
            Ok(())
        });
    }
    tokio::process::Command::from(cmd).spawn()
}

fn open_with_xdg(target: &Path) {
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}

fn action_button<'a>(
    label: &'a str,
    message: Message,
    class: cosmic::theme::Button,
) -> Element<'a, Message> {
    widget::button::custom(
        widget::text::body(label)
            .width(Length::Fill)
            .align_x(Alignment::Center),
    )
    .on_press(message)
    .class(class)
    .padding([8, 14])
    .width(Length::Fill)
    .into()
}

pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    child: Option<tokio::process::Child>,
    started_at: Option<Instant>,
    fail_count: u32,
    status: ServerStatus,
    url: Option<String>,
    qr: Option<qr_code::Data>,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    Tick,
    OpenDrops,
    OpenBrowser,
}

impl AppModel {
    fn start_server(&mut self) {
        match spawn_server() {
            Ok(child) => {
                self.child = Some(child);
                self.started_at = Some(Instant::now());
                self.status = ServerStatus::Running;
            }
            Err(err) => {
                self.status = ServerStatus::Failed(err.to_string());
            }
        }
    }

    fn refresh_url(&mut self) {
        self.url = bootstrap_url();
        self.qr = self
            .url
            .as_deref()
            .and_then(|url| qr_code::Data::new(url.as_bytes()).ok());
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: Self::Flags) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let mut app = AppModel {
            core,
            popup: None,
            child: None,
            started_at: None,
            fail_count: 0,
            status: ServerStatus::Running,
            url: None,
            qr: None,
        };
        app.start_server();
        app.refresh_url();
        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    self.refresh_url();
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .min_width(300.0)
                        .max_width(372.0)
                        .min_height(360.0)
                        .max_height(720.0);
                    get_popup(popup_settings)
                };
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Message::Tick => {
                if let Some(child) = self.child.as_mut() {
                    if let Ok(Some(_)) = child.try_wait() {
                        let uptime = self.started_at.map(|t| t.elapsed()).unwrap_or_default();
                        self.child = None;
                        if uptime >= Duration::from_secs(2) {
                            self.fail_count = 0;
                            self.start_server();
                        } else {
                            self.fail_count += 1;
                            if self.fail_count >= 2 {
                                self.status = ServerStatus::Failed(format!("port {PORT} in use"));
                            } else {
                                self.start_server();
                            }
                        }
                        if matches!(self.status, ServerStatus::Running) {
                            self.refresh_url();
                        }
                    }
                }
            }
            Message::OpenDrops => open_with_xdg(&drops_dir()),
            Message::OpenBrowser => {
                if let Some(url) = &self.url {
                    open_with_xdg(Path::new(url));
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let icon = match self.status {
            ServerStatus::Failed(_) => "dialog-error-symbolic",
            ServerStatus::Running => "io.github.harikahono.Pink-symbolic",
        };
        self.core
            .applet
            .icon_button(icon)
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let s = strings();
        let mut children: Vec<Element<'_, Self::Message>> = Vec::new();
        let pad = cosmic::theme::active().cosmic().spacing.space_s;

        children.push(
            widget::text::title4("Pink")
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .into(),
        );

        if let Some(qr) = &self.qr {
            children.push(
                widget::container(qr_code::QRCode::new(qr).total_size(196.0))
                    .width(Length::Fill)
                    .center_x(Length::Fill)
                    .into(),
            );
        }

        if self.url.is_none() {
            children.push(
                widget::text::body(s.no_token)
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .into(),
            );
        }

        if let ServerStatus::Failed(reason) = &self.status {
            children.push(
                widget::text::body(format!("{}: {reason}", s.error_prefix))
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .into(),
            );
        }

        children.push(action_button(
            s.browser,
            Message::OpenBrowser,
            cosmic::theme::Button::Suggested,
        ));
        children.push(action_button(
            s.folder,
            Message::OpenDrops,
            cosmic::theme::Button::Standard,
        ));

        let content = widget::column(children)
            .spacing(pad)
            .width(Length::Fill)
            .padding(pad)
            .align_x(Alignment::Center);
        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        cosmic::iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<AppModel>(())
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
    fn strings_follow_locale() {
        let id = strings_for(true);
        assert_eq!(id.browser, "Buka di browser");
        assert_eq!(id.folder, "Buka ~/Drops");
        let en = strings_for(false);
        assert_eq!(en.browser, "Open in browser");
        assert_eq!(en.folder, "Open ~/Drops");
    }
}
