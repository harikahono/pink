use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::time::Duration;

use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Alignment, Length, Limits, Subscription, window::Id};
use cosmic::prelude::*;
use cosmic::widget;
use cosmic::widget::qr_code;

const APP_ID: &str = "io.github.harikahono.Pink";

#[derive(PartialEq)]
enum ServerStatus {
    Running,
    Down,
}

struct Strings {
    folder: &'static str,
    browser: &'static str,
    no_token: &'static str,
    server_down: &'static str,
}

fn strings() -> Strings {
    strings_for(pink::lang_is_id())
}

fn strings_for(id: bool) -> Strings {
    if id {
        Strings {
            folder: "Buka ~/Drops",
            browser: "Buka di browser",
            no_token: "Token belum ada — jalankan Pink sekali.",
            server_down: "Server Pink tidak jalan — jalankan: systemctl --user start pink",
        }
    } else {
        Strings {
            folder: "Open ~/Drops",
            browser: "Open in browser",
            no_token: "No token yet — run Pink once.",
            server_down: "Pink server is not running — start it with: systemctl --user start pink",
        }
    }
}

fn drops_dir() -> PathBuf {
    pink::home_dir().join("Drops")
}

fn read_token() -> Option<String> {
    let token = std::fs::read_to_string(pink::token_path()).ok()?;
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
    Some(format!("http://{ip}:{}/?t={token}", pink::PORT))
}

fn probe_addr(addr: SocketAddr) -> bool {
    use std::io::{Read, Write};
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(200)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    if stream
        .write_all(b"GET / HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 512];
    let n = stream.read(&mut buf).unwrap_or(0);
    let body = String::from_utf8_lossy(&buf[..n]);
    body.starts_with("HTTP/1.0 200") && body.contains("Pink")
}

fn probe_status(addr: SocketAddr) -> ServerStatus {
    if probe_addr(addr) {
        ServerStatus::Running
    } else {
        ServerStatus::Down
    }
}

fn server_addr() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, pink::PORT))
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
            status: probe_status(server_addr()),
            url: None,
            qr: None,
        };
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
                self.status = probe_status(server_addr());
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
            ServerStatus::Down => "dialog-error-symbolic",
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

        if self.status == ServerStatus::Down {
            children.push(
                widget::text::body(s.server_down)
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
    fn strings_follow_locale() {
        let id = strings_for(true);
        assert_eq!(id.browser, "Buka di browser");
        assert_eq!(id.folder, "Buka ~/Drops");
        assert!(id.server_down.contains("systemctl --user start pink"));
        let en = strings_for(false);
        assert_eq!(en.browser, "Open in browser");
        assert_eq!(en.folder, "Open ~/Drops");
        assert!(en.server_down.contains("systemctl --user start pink"));
    }

    #[test]
    fn probe_running_when_pink_answers() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(1) {
                let mut s = stream.unwrap();
                use std::io::Write;
                let _ = s.write_all(
                    b"HTTP/1.0 200 OK\r\nContent-Type: text/html\r\n\r\n\
                      <!doctype html><title>Pink</title><p>Open the QR code in the Pink panel applet</p>",
                );
            }
        });
        assert!(probe_status(addr) == ServerStatus::Running);
    }

    #[test]
    fn probe_down_when_nothing_listens_or_other_server() {
        let dead = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let dead_addr = dead.local_addr().unwrap();
        drop(dead);
        assert!(probe_status(dead_addr) == ServerStatus::Down);

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let other_addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(1) {
                let mut s = stream.unwrap();
                use std::io::Write;
                let _ = s.write_all(b"HTTP/1.0 200 OK\r\n\r\nhello");
            }
        });
        assert!(probe_status(other_addr) == ServerStatus::Down);
    }
}
