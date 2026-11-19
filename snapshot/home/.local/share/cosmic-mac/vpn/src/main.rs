//! VPN menu for the COSMIC panel (macOS menu-bar VPN feel).
//!
//! Panel: a shield, outlined when no VPN is up, half filled while one connects, filled while
//! connected. Popover (macOS menu styling): every NetworkManager VPN / WireGuard connection with
//! a switch, a spinner while it connects, and the error when it failed. One VPN at a time:
//! switching one on first drops the others. A slow first activation is retried once.
//! Connections are found with nmcli (nothing is hardcoded); their settings and keys are never
//! touched, only `nmcli connection up|down`.
//! Live state: `nmcli monitor` (NetworkManager's signals) triggers a refresh, plus a slow timer
//! as a safety net; the bar is only redrawn when something changed.

#[path = "../../shared/net.rs"]
mod net;
#[path = "../../shared/style.rs"]
mod style;
#[path = "../../shared/watch.rs"]
mod watch;

use std::{process::Stdio, time::Duration};

use cosmic::iced::futures::{SinkExt, channel::mpsc::Sender};

use cosmic::{
    Element, Task, app,
    iced::{Alignment, Length, Subscription, stream, window},
    surface,
    theme::Button,
    widget::{Column, button, container, icon, row, text, toggler},
};
use tokio::io::{AsyncBufReadExt, BufReader};

const APP_ID: &str = "com.aqib.CosmicMacVpn";
const SPINNER: [&str; 8] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<Vpn>(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    Down,
    Connecting,
    Connected,
    Disconnecting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    name: String,
    link: Link,
    /// unix time the connection was activated (connected ones only)
    since: Option<u64>,
}

async fn nmcli(args: &[&str]) -> Result<String, String> {
    let o = tokio::process::Command::new("nmcli").args(args).output().await.map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&o.stderr);
        let out = String::from_utf8_lossy(&o.stdout);
        Err(format!("{err}{out}"))
    }
}

/// All VPN connections with their state, sorted by name.
async fn gather() -> Vec<Entry> {
    let all = nmcli(&["-t", "-f", "NAME,UUID,TYPE", "connection", "show"]).await.unwrap_or_default();
    let active = nmcli(&["-t", "-f", "UUID,STATE", "connection", "show", "--active"]).await.unwrap_or_default();
    let active: Vec<Vec<String>> = active.lines().map(net::fields).collect();
    let mut out: Vec<Entry> = all
        .lines()
        .map(net::fields)
        .filter(|f| f.len() >= 3 && matches!(f[2].as_str(), "vpn" | "wireguard"))
        .map(|f| {
            let link = match active.iter().find(|a| a.first() == Some(&f[1])).and_then(|a| a.get(1)).map(String::as_str) {
                Some("activated") => Link::Connected,
                Some("activating") => Link::Connecting,
                Some("deactivating") => Link::Disconnecting,
                _ => Link::Down,
            };
            Entry { name: f[0].clone(), link, since: None }
        })
        .collect();
    for e in out.iter_mut().filter(|e| e.link == Link::Connected) {
        e.since = nmcli(&["-t", "-g", "connection.timestamp", "connection", "show", "id", &e.name]).await.ok().and_then(|t| t.trim().parse().ok());
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// First line of nmcli's complaint, in plain words.
/// "5m", "1h 02m".
fn elapsed(since: Option<u64>) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mins = since.map_or(0, |s| now.saturating_sub(s) / 60);
    if mins < 60 { format!("{mins}m") } else { format!("{}h {:02}m", mins / 60, mins % 60) }
}

fn explain(raw: &str) -> String {
    let line = raw.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let line = line.trim_start_matches("Error:").trim();
    if line.is_empty() {
        "Could not connect".to_string()
    } else if line.to_lowercase().contains("timeout") || line.to_lowercase().contains("timed out") {
        "Timed out. Try again".to_string()
    } else {
        line.to_string()
    }
}

/// Switch `name` on: drop whatever else is up, activate (one retry after a slow start),
/// and cancel a failed attempt so nothing stays half-open.
async fn connect(name: String, others: Vec<String>) -> Result<(), String> {
    for o in others {
        let _ = nmcli(&["connection", "down", "id", &o]).await;
    }
    let mut result = nmcli(&["-w", "45", "connection", "up", "id", &name]).await;
    if result.is_err() {
        let _ = nmcli(&["connection", "down", "id", &name]).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        result = nmcli(&["-w", "45", "connection", "up", "id", &name]).await;
    }
    match result {
        Ok(_) => Ok(()),
        Err(e) => {
            let _ = nmcli(&["connection", "down", "id", &name]).await;
            Err(explain(&e))
        }
    }
}

async fn disconnect(name: String) -> Result<(), String> {
    nmcli(&["connection", "down", "id", &name]).await.map(|_| ()).map_err(|e| explain(&e))
}

#[derive(Default)]
struct Vpn {
    core: app::Core,
    popup: Option<window::Id>,
    entries: Vec<Entry>,
    /// VPN being switched on by us (it may not show as activating yet)
    pending: Option<String>,
    error: Option<(String, String)>,
    frame: usize,
}

#[derive(Debug, Clone)]
enum Message {
    TogglePopup,
    CloseRequested(window::Id),
    OpenRequest,
    Entries(Vec<Entry>),
    Refresh,
    Set(String, bool),
    Done(String, Result<(), String>),
    Tick,
    Settings,
}

impl Vpn {
    fn link(&self, e: &Entry) -> Link {
        if self.pending.as_deref() == Some(&e.name) && e.link == Link::Down { Link::Connecting } else { e.link }
    }

    fn overall(&self) -> Link {
        let links: Vec<Link> = self.entries.iter().map(|e| self.link(e)).collect();
        if links.contains(&Link::Connected) {
            Link::Connected
        } else if links.iter().any(|l| matches!(l, Link::Connecting | Link::Disconnecting)) {
            Link::Connecting
        } else {
            Link::Down
        }
    }

    fn refresh() -> app::Task<Message> {
        cosmic::task::future(async { cosmic::Action::App(Message::Entries(gather().await)) })
    }

    fn close_popup(&mut self) -> app::Task<Message> {
        match self.popup.take() {
            Some(p) => surface::surface_task(surface::action::destroy_popup(p)),
            None => Task::none(),
        }
    }
}

impl cosmic::Application for Vpn {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = APP_ID;

    fn init(core: app::Core, _flags: ()) -> (Self, app::Task<Message>) {
        (Self { core, ..Default::default() }, Self::refresh())
    }

    fn core(&self) -> &app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut app::Core {
        &mut self.core
    }

    fn update(&mut self, message: Message) -> app::Task<Message> {
        match message {
            Message::TogglePopup => {
                if self.popup.is_some() {
                    return self.close_popup();
                }
                let new_id = window::Id::unique();
                let open = surface::surface_task(surface::action::app_popup(
                    |_| Default::default(),
                    move |app: &mut Vpn| {
                        app.popup.replace(new_id);
                        app.core.applet.get_popup_settings(app.core.main_window_id().unwrap(), new_id, Some((1, 1)), None, None)
                    },
                    None,
                ))
                .chain(style::blur(new_id))
                .chain(style::blur_soon(new_id, 150))
                .chain(style::blur_soon(new_id, 700));
                return Task::batch([open, Self::refresh()]);
            }
            Message::CloseRequested(id) => {
                if Some(id) == self.popup {
                    self.popup = None;
                }
            }
            Message::OpenRequest => return self.update(Message::TogglePopup),
            Message::Refresh => return Self::refresh(),
            Message::Entries(entries) => {
                if let Some(p) = &self.pending {
                    // the attempt is visible in NetworkManager now (or gone): stop faking it
                    if entries.iter().any(|e| &e.name == p && e.link != Link::Down) {
                        self.pending = None;
                    }
                }
                if entries != self.entries {
                    self.entries = entries;
                }
            }
            Message::Set(name, on) => {
                self.error = None;
                if on {
                    let others: Vec<String> =
                        self.entries.iter().filter(|e| e.name != name && e.link != Link::Down).map(|e| e.name.clone()).collect();
                    self.pending = Some(name.clone());
                    let n = name.clone();
                    return cosmic::task::future(async move { cosmic::Action::App(Message::Done(n.clone(), connect(n, others).await)) });
                }
                // off, also cancels a connection attempt in progress
                self.pending = None;
                let n = name.clone();
                return cosmic::task::future(async move { cosmic::Action::App(Message::Done(n.clone(), disconnect(n).await)) });
            }
            Message::Done(name, result) => {
                if self.pending.as_deref() == Some(&name) {
                    self.pending = None;
                }
                self.error = result.err().map(|e| (name, e));
                return Self::refresh();
            }
            Message::Tick => self.frame = (self.frame + 1) % SPINNER.len(), // also redraws the connected time
            Message::Settings => {
                std::thread::spawn(|| {
                    let _ = std::process::Command::new("cosmic-settings").arg("vpn").status();
                });
                return self.close_popup();
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let glyph = match self.overall() {
            Link::Connected => "com.aqib.vpn-active-symbolic",
            Link::Down => "com.aqib.vpn-symbolic",
            _ => "com.aqib.vpn-connecting-symbolic",
        };
        let (icon_size, _) = self.core.applet.suggested_size(true);
        let mut content = row![].spacing(4).align_y(Alignment::Center);
        content = content.push(icon::from_name(glyph).size(icon_size).symbolic(true));
        if let Some(e) = self.entries.iter().find(|e| e.link == Link::Connected) {
            content = content.push(self.core.applet.text(format!("{} · {}", e.name, elapsed(e.since))));
        }
        let btn = button::custom(content)
            .on_press_down(Message::TogglePopup)
            .class(Button::AppletIcon)
            .padding(style::bar_padding(&self.core.applet));
        self.core.applet.autosize_window(btn).into()
    }

    fn view_window(&self, _id: window::Id) -> Element<'_, Message> {
        let item = |c: Element<'static, Message>| -> Element<'static, Message> { container(c).padding([4, 14]).width(Length::Fill).into() };
        let status = match self.entries.iter().find(|e| self.link(e) == Link::Connected) {
            Some(e) => format!("Connected to {} · {}", e.name, elapsed(e.since)),
            None if self.overall() == Link::Connecting => "Connecting…".to_string(),
            None => "Not Connected".to_string(),
        };
        let mut col = Column::new()
            .push(item(Column::new().push(text::heading("VPN").size(15)).push(style::secondary_small(status)).into()))
            .push(style::separator());
        if self.entries.is_empty() {
            col = col.push(item(style::secondary("No VPN connections")));
        }
        for e in &self.entries {
            let link = self.link(e);
            let sub = match (&self.error, link) {
                (Some((n, err)), Link::Down) if n == &e.name => err.clone(),
                (_, Link::Connected) => "Connected".to_string(),
                (_, Link::Connecting) => format!("{} Connecting…", SPINNER[self.frame]),
                (_, Link::Disconnecting) => "Disconnecting…".to_string(),
                _ => String::new(),
            };
            let label = Column::new().push(text::body(e.name.clone())).push(style::secondary_small(sub)).width(Length::Fill);
            let name = e.name.clone();
            col = col.push(item(
                row![label, toggler(link != Link::Down).on_toggle(move |on| Message::Set(name.clone(), on))].align_y(Alignment::Center).into(),
            ));
        }
        col = col
            .push(style::separator())
            .push(button::custom(text::body("VPN Settings…")).class(Button::AppletMenu).padding([4, 14]).width(Length::Fill).on_press(Message::Settings));
        style::popover(col.spacing(2).padding([10, 0]), 300.0)
    }

    fn subscription(&self) -> Subscription<Message> {
        // NetworkManager signals, through `nmcli monitor`; bursts are folded into one refresh
        let signals = Subscription::run(|| {
            stream::channel(1, |mut tx: Sender<()>| async move {
                loop {
                    let child = tokio::process::Command::new("nmcli")
                        .arg("monitor")
                        .stdout(Stdio::piped())
                        .stderr(Stdio::null())
                        .kill_on_drop(true)
                        .spawn();
                    if let Ok(mut child) = child {
                        if let Some(out) = child.stdout.take() {
                            let mut lines = BufReader::new(out).lines();
                            while let Ok(Some(_)) = lines.next_line().await {
                                while let Ok(Ok(Some(_))) = tokio::time::timeout(Duration::from_millis(250), lines.next_line()).await {}
                                if tx.send(()).await.is_err() {
                                    return;
                                }
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    if tx.send(()).await.is_err() {
                        return;
                    }
                }
            })
        });
        let mut subs = vec![
            signals.map(|_| Message::Refresh),
            // safety net in case a signal is missed
            cosmic::iced::time::every(Duration::from_secs(60)).map(|_| Message::Refresh),
            watch::open_requests(APP_ID).map(|_| Message::OpenRequest),
        ];
        if self.popup.is_some() && self.entries.iter().any(|e| self.link(e) == Link::Connecting) {
            subs.push(cosmic::iced::time::every(Duration::from_millis(100)).map(|_| Message::Tick));
        }
        if self.entries.iter().any(|e| e.link == Link::Connected) {
            subs.push(cosmic::iced::time::every(Duration::from_secs(30)).map(|_| Message::Tick));
        }
        Subscription::batch(subs)
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::CloseRequested(id))
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
