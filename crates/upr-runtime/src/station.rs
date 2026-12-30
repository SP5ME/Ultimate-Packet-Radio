// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 UltimatePR Station contributors. Adapted for UPR Engine.
#[cfg(not(feature = "station"))]
use crate::station_events::StationEvent;
#[cfg(feature = "station")]
use crate::telegram;
use crate::{
    automation::{Automation, FILES},
    ax25::{Call, Frame, MonitorFrame},
    config::{Config, InterfaceConfig, TransportKind},
    digipeat::mark_for_repeat,
    link::{Engine, Event, SESSIONS, State},
    mailbox::{MessageType, Protocol, Store},
    mheard::Heard,
    transport::{Connector, Transport},
};
use crate::{
    history::History,
    json::{self, string as js},
    station_events::{Notification, NotificationKind},
    storage,
    transfers::Transfers,
    web_config::WebConfig,
};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const PING_TIMEOUT_MS: u64 = 15_000;
struct Ping {
    repeat_path: Option<Vec<Call>>,
    remote: Call,
    nonce: [u8; 8],
    started: u64,
    reply: Option<(u64, bool)>,
}
impl Ping {
    fn pending(&self, now: u64) -> bool {
        self.reply.is_none() && now.saturating_sub(self.started) < PING_TIMEOUT_MS
    }
    fn observe(&mut self, frame: &Frame, local: &Call, now: u64) {
        if let Some(path) = &self.repeat_path {
            if self.pending(now)
                && frame.control == 0xf3
                && frame.command
                && !frame.response
                && frame.source == *local
                && frame.destination == *local
                && frame.info == self.nonce
                && frame.path.len() == path.len()
                && frame
                    .path
                    .iter()
                    .zip(path)
                    .all(|((call, h), expected)| *h && call == expected)
            {
                self.reply = Some((now.saturating_sub(self.started), true));
            }
            return;
        }
        // AX.25 §4.3.3.8. A TEST response may omit the information field.
        if self.pending(now)
            && frame.control == 0xf3
            && frame.response
            && !frame.command
            && frame.source == self.remote
            && frame.destination == *local
            && frame.path.iter().all(|(_, repeated)| *repeated)
            && (frame.info == self.nonce || frame.info.is_empty())
        {
            self.reply = Some((now.saturating_sub(self.started), !frame.info.is_empty()));
        }
    }
    fn key(&self) -> String {
        format!("{:016x}", u64::from_be_bytes(self.nonce))
    }
}

enum TxOwner {
    Terminal,
    Mailbox,
    Digi,
}

struct Interface {
    ping: Option<Ping>,
    proxy: crate::proxy::Proxy,
    config: InterfaceConfig,
    transport: Option<Transport>,
    connector: Connector,
    error: String,
}
pub struct Station {
    update: crate::update::Update,
    config: Config,
    path: PathBuf,
    web_path: PathBuf,
    raw: String,
    engine: Engine,
    automatic: Automation,
    mailbox_engine: Option<Engine>,
    mailbox: Store,
    mail_protocol: Protocol,
    interfaces: Vec<Interface>,
    heard: Heard,
    mheard_path: PathBuf,
    mheard_dirty: bool,
    last_mheard_save: Instant,
    histories: [History; SESSIONS],
    tx_frame_cursor: [u64; SESSIONS],
    monitor: History,
    diagnostics: VecDeque<(String, String)>,
    statistics: crate::statistics::Statistics,
    transfers: Transfers,
    start: Instant,
    rx: u64,
    tx: u64,
    pub stopping: bool,
    #[cfg(feature = "station")]
    telegram_sender: Option<std::sync::mpsc::SyncSender<telegram::Command>>,
    #[cfg(feature = "station")]
    mqtt_discovery_sender: Option<std::sync::mpsc::SyncSender<()>>,
    #[cfg(not(feature = "station"))]
    event_sender: Option<std::sync::mpsc::SyncSender<crate::station_events::StationEvent>>,
    mailbox_seen: u64,
    mail_announcements: crate::mail_beacon::Inbox,
    mail_beacon_due: u64,
    mail_beacon_earliest: u64,
    mail_beacon_pending: VecDeque<String>,
    presence_mode: String,
    absence_profile: u8,
    heartbeat_timeout: Duration,
    last_heartbeat: Instant,
    last_web_config_check: Instant,
    notifications: VecDeque<Notification>,
    notification_sounds: VecDeque<(u64, u8)>,
    next_notification_id: u64,
}
pub struct Request {
    pub action: String,
    pub fields: HashMap<String, String>,
    pub body: Vec<u8>,
}
pub struct Reply {
    pub mime: &'static str,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(s: String) -> Self {
        Self {
            mime: "application/json; charset=utf-8",
            body: s.into_bytes(),
        }
    }
    pub fn text(s: String) -> Self {
        Self {
            mime: "text/plain; charset=utf-8",
            body: s.into_bytes(),
        }
    }
    fn ok() -> Self {
        Self::json("{\"ok\":true}".into())
    }
}
fn engine(config: &Config, mail: bool) -> Engine {
    let call = if mail {
        config.mailbox_call.clone()
    } else {
        config.call.clone()
    };
    let mut e = Engine::new(call.unwrap_or_else(|| "NOCALL".parse().unwrap()));
    for (index, interface) in config.interfaces.iter().enumerate() {
        e.set_port(index, interface.port);
    }
    e.t1 = config.t1;
    e.t3 = config.t3;
    e.n2 = config.n2;
    e.paclen = config.paclen;
    e.accept = if mail {
        config.mailbox_enabled
    } else {
        config.accept
    };
    e.autonegotiation = config.ax25_autonegotiation;
    e.modulo_128 = config.ax25_modulo_128;
    if mail {
        e.incoming_limit = 2;
    }
    e
}
impl Station {
    // Match both endpoints. A remote can simultaneously talk to another
    // station in a different mode, or be heard on another interface.
    fn incoming_mode(&self, dest: &Call, source: &Call, id: usize) -> Option<bool> {
        self.mailbox_engine
            .iter()
            .chain(std::iter::once(&self.engine))
            .filter(|engine| &engine.local == dest)
            .flat_map(|engine| engine.sessions.iter().flatten())
            .find(|s| s.interface == id && &s.remote == source)
            .map(|s| s.extended)
    }

    #[cfg(feature = "station")]
    pub fn set_telegram_sender(
        &mut self,
        sender: Option<std::sync::mpsc::SyncSender<telegram::Command>>,
    ) {
        self.telegram_sender = sender;
    }
    #[cfg(feature = "station")]
    pub fn notify_application_started(&mut self) {
        self.notify(
            NotificationKind::ApplicationStarted,
            "Uruchomienie aplikacji",
            "UPR Station jest gotowa do pracy",
        );
    }
    #[cfg(feature = "station")]
    pub fn set_mqtt_discovery_sender(&mut self, sender: Option<std::sync::mpsc::SyncSender<()>>) {
        self.mqtt_discovery_sender = sender;
    }
    #[cfg(feature = "station")]
    fn telegram_token_path(&self) -> PathBuf {
        let configured = PathBuf::from(self.config.telegram_token_file.trim());
        if configured.is_absolute() {
            configured
        } else {
            self.path
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .join(configured)
        }
    }
    #[cfg(feature = "station")]
    fn notify(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        body: impl Into<String>,
    ) {
        if self.stopping {
            return;
        }
        let module_enabled = match kind {
            NotificationKind::Yapp => self.config.yapp_enabled,
            _ => true,
        };
        if !module_enabled {
            return;
        }
        let rule = self.config.notifications.rule(kind).clone();
        if !rule.in_app
            && rule.sound == 0
            && !(rule.telegram
                && self.config.telegram_enabled
                && !self.config.telegram_chat_id.is_empty())
        {
            return;
        }
        let title = title.into();
        let body = body.into();
        let notification = Notification {
            id: self.next_notification_id,
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            kind,
            title: title.clone(),
            body: body.clone(),
            sound: rule.sound,
        };
        self.next_notification_id = self.next_notification_id.saturating_add(1);
        if rule.sound > 0 {
            self.notification_sounds
                .push_back((notification.id, rule.sound));
            while self.notification_sounds.len() > 100 {
                self.notification_sounds.pop_front();
            }
        }
        if rule.in_app {
            self.notifications.push_back(notification.clone());
            while self.notifications.len() > 100 {
                self.notifications.pop_front();
            }
        }
        if rule.telegram
            && self.config.telegram_enabled
            && !self.config.telegram_chat_id.is_empty()
            && let Some(sender) = &self.telegram_sender
        {
            let text = format!("{title}\n{body}");
            let _ = sender.try_send(telegram::Command::Send(telegram::MessageJob {
                token_path: self.telegram_token_path(),
                chat_id: self.config.telegram_chat_id.clone(),
                text,
            }));
        }
    }
    #[cfg(not(feature = "station"))]
    pub fn set_events(
        &mut self,
        sender: Option<std::sync::mpsc::SyncSender<crate::station_events::StationEvent>>,
    ) {
        self.event_sender = sender;
        self.mailbox_seen = self
            .mailbox
            .messages()
            .iter()
            .map(|m| m.id)
            .max()
            .unwrap_or(0);
    }

    #[cfg(not(feature = "station"))]
    pub fn notify_application_started(&mut self) {
        self.notify(
            NotificationKind::ApplicationStarted,
            "Uruchomienie aplikacji",
            "UPR Terminal jest gotowy do pracy",
        );
    }

    #[cfg(not(feature = "station"))]
    fn notify(
        &mut self,
        kind: NotificationKind,
        title: impl Into<String>,
        body: impl Into<String>,
    ) {
        if self.stopping {
            return;
        }
        let module_enabled = match kind {
            NotificationKind::Yapp => self.config.yapp_enabled,
            _ => true,
        };
        if !module_enabled {
            return;
        }
        let rule = self.config.notifications.rule(kind).clone();
        if !rule.in_app && !rule.native && rule.sound == 0 {
            return;
        }
        let title = title.into();
        let body = body.into();
        let notification = Notification {
            id: self.next_notification_id,
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            kind,
            title: title.clone(),
            body: body.clone(),
            sound: rule.sound,
        };
        self.next_notification_id = self.next_notification_id.saturating_add(1);
        if rule.sound > 0 {
            self.notification_sounds
                .push_back((notification.id, rule.sound));
            while self.notification_sounds.len() > 100 {
                self.notification_sounds.pop_front();
            }
        }
        if rule.in_app {
            self.notifications.push_back(notification.clone());
            while self.notifications.len() > 100 {
                self.notifications.pop_front();
            }
        }
        if rule.native
            && let Some(sender) = &self.event_sender
        {
            let _ = sender.try_send(StationEvent::Notification(notification));
        } else if rule.sound > 0
            && let Some(sender) = &self.event_sender
        {
            let _ = sender.try_send(StationEvent::Sound(rule.sound));
        }
    }
    fn receive_mail_beacon(&mut self, frame: &Frame, interface: usize, now: u64) {
        let Some(local) = &self.config.call else {
            return;
        };
        if frame.control & 0xef != 0x03
            || frame.pid != Some(0xf0)
            || frame.destination.to_string() != "MAIL"
            || frame.source == *local
            || self.config.mailbox_call.as_ref() == Some(&frame.source)
            || !frame.path.iter().all(|(_, repeated)| *repeated)
            || !crate::mail_beacon::matches(&frame.info, local)
        {
            return;
        }
        let via = frame
            .path
            .iter()
            .rev()
            .map(|(call, _)| call.clone())
            .collect();
        if self.mail_announcements.observe(
            &frame.source,
            &self.interfaces[interface].config.name,
            via,
            now,
        ) {
            let title = if self.config.language == "pl" {
                "Poczta oczekuje w BBS"
            } else {
                "Mail waiting at BBS"
            };
            self.notify(NotificationKind::Mailbox, title, frame.source.to_string());
        }
    }

    fn send_mail_beacon(&mut self, now: u64, station_beacon_sent: bool) {
        if self.stopping || !self.config.mail_beacon || !self.config.mailbox_enabled {
            self.mail_beacon_pending.clear();
            return;
        }
        if station_beacon_sent {
            self.mail_beacon_earliest = self.mail_beacon_earliest.max(now + 5_000);
            return;
        }
        if now < self.mail_beacon_earliest {
            return;
        }
        let Some(source) = self.config.mailbox_call.clone() else {
            return;
        };
        let routes: Vec<_> = self
            .interfaces
            .iter()
            .enumerate()
            .filter(|(_, i)| {
                i.config.beacon_enabled
                    && i.transport.as_ref().is_some_and(|t| t.queued_frames() < 8)
            })
            .map(|(id, i)| (id, i.config.beacon_path.clone()))
            .collect();
        if routes.is_empty() {
            return;
        }
        if self.mail_beacon_pending.is_empty() {
            if now < self.mail_beacon_due {
                return;
            }
            self.mail_beacon_due = now + self.config.beacon_seconds * 1000;
            self.mail_beacon_pending = crate::mail_beacon::payloads(
                &self.config.mail_beacon_header,
                self.mailbox.messages(),
            )
            .into();
        }
        let Some(payload) = self.mail_beacon_pending.pop_front() else {
            return;
        };
        self.mail_beacon_earliest = now
            + if self.mail_beacon_pending.is_empty() {
                60_000
            } else {
                5_000
            };
        let destination: Call = "MAIL".parse().expect("static callsign");
        for (route, path) in routes {
            self.transmit(
                route,
                Frame {
                    source: source.clone(),
                    destination: destination.clone(),
                    path: path.into_iter().map(|call| (call, false)).collect(),
                    command: true,
                    response: false,
                    control: 0x03,
                    extended: false,
                    pid: Some(0xf0),
                    info: payload.as_bytes().to_vec(),
                },
                TxOwner::Mailbox,
            );
        }
    }

    pub fn notify_mail(&mut self) {
        if self.config.mailbox_enabled
            && self.config.mail_beacon
            && self.config.mail_beacon_on_new
            && self.mailbox.messages().iter().any(|m| {
                m.id > self.mailbox_seen
                    && !m.read
                    && matches!(m.message_type, MessageType::Personal | MessageType::Traffic)
            })
        {
            self.mail_beacon_due = self.mail_beacon_due.min(self.now().saturating_add(5_000));
        }
        let mailbox_events = self
            .mailbox
            .messages()
            .iter()
            .filter_map(|m| {
                if m.id > self.mailbox_seen && self.config.call.as_ref() != Some(&m.from) {
                    Some((m.id, m.from.to_string(), m.subject.clone()))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for m in self.mailbox.messages() {
            self.mailbox_seen = self.mailbox_seen.max(m.id);
        }
        if !self.config.mailbox_enabled {
            return;
        }
        for (_, from, subject) in mailbox_events {
            self.notify(
                NotificationKind::Mailbox,
                "Nowa wiadomość MailBox",
                format!("Od: {from} · {subject}"),
            );
        }
    }

    pub fn new_with_web_config(path: PathBuf, web_path: Option<PathBuf>) -> Result<Self, String> {
        let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let s = Self::from_text(path, raw, web_path)?;
        if s.config.check_updates {
            s.update.start();
        }
        Ok(s)
    }
    fn from_text(path: PathBuf, raw: String, web_path: Option<PathBuf>) -> Result<Self, String> {
        let config = Config::parse(&raw)?;
        let web_settings = web_path
            .as_ref()
            .map(|path| WebConfig::load(path))
            .transpose()?
            .unwrap_or_default();
        let mut mailbox = Store::open(&path)?;
        // Previously initialized by the shared native-event host setter.
        // Server startup must not announce all persisted mail as newly received.
        let mailbox_seen = mailbox
            .messages()
            .iter()
            .map(|message| message.id)
            .max()
            .unwrap_or(0);
        let warnings = mailbox.take_warnings();
        let directory = if config.yapp_download_dir.trim().is_empty() {
            path.parent().unwrap().join("files")
        } else {
            let configured = PathBuf::from(config.yapp_download_dir.trim());
            let base = if configured.is_absolute() {
                configured
            } else {
                path.parent().unwrap().join(configured)
            };
            if base
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("UPR YAPP"))
            {
                base
            } else {
                base.join("UPR YAPP")
            }
        };
        let yapp_max_files = config.yapp_max_files;
        let yapp_auto_cleanup = config.yapp_auto_cleanup;
        let mheard_path = path.clone().with_file_name("mheard.dat");
        let heard = Heard::load(&mheard_path, Heard::current_utc(), config.interfaces.len());
        let mail_beacon_due = config.beacon_seconds * 500;
        let mut s = Self {
            update: Default::default(),
            engine: engine(&config, false),
            mailbox_engine: config.mailbox_enabled.then(|| engine(&config, true)),
            automatic: Automation::new(&config, &path, 0)?,
            interfaces: config
                .interfaces
                .iter()
                .map(|c| Interface {
                    ping: None,
                    proxy: Default::default(),
                    config: c.clone(),
                    transport: None,
                    connector: Connector::default(),
                    error: String::new(),
                })
                .collect(),
            config,
            web_path: web_path.unwrap_or_else(|| path.with_file_name("web.conf")),
            path: path.clone(),
            raw,
            mailbox,
            mail_protocol: Protocol::default(),
            heard,
            mheard_path,
            mheard_dirty: false,
            last_mheard_save: Instant::now(),
            histories: std::array::from_fn(|_| History::default()),
            tx_frame_cursor: [0; SESSIONS],
            monitor: History::default(),
            diagnostics: VecDeque::new(),
            statistics: crate::statistics::Statistics::load_with_retention(
                path.clone().with_file_name("statistics.json"),
                web_settings.statistics_enabled,
                web_settings.statistics_retention_days,
            ),
            transfers: Transfers::new(directory, yapp_max_files, yapp_auto_cleanup),
            start: Instant::now(),
            rx: 0,
            tx: 0,
            stopping: false,
            #[cfg(feature = "station")]
            telegram_sender: None,
            #[cfg(feature = "station")]
            mqtt_discovery_sender: None,
            #[cfg(not(feature = "station"))]
            event_sender: None,
            mailbox_seen,
            mail_announcements: Default::default(),
            mail_beacon_due,
            mail_beacon_earliest: 0,
            mail_beacon_pending: VecDeque::new(),
            presence_mode: web_settings.presence_mode,
            absence_profile: web_settings.absence_profile,
            heartbeat_timeout: Duration::from_secs(web_settings.heartbeat_timeout),
            // A freshly booted system may have a monotonic uptime shorter than
            // the configured timeout.  Do not subtract past Instant's origin.
            last_heartbeat: Instant::now()
                .checked_sub(Duration::from_secs(web_settings.heartbeat_timeout))
                .unwrap_or_else(Instant::now),
            last_web_config_check: Instant::now(),
            notifications: VecDeque::new(),
            notification_sounds: VecDeque::new(),
            next_notification_id: 1,
        };
        for w in warnings {
            s.log("error", &w);
        }
        s.log("info", "Station started");
        Ok(s)
    }
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    fn save_mheard_if_due(&mut self, force: bool) {
        let pruned = self
            .heard
            .prune(Heard::current_utc(), self.interfaces.len());
        self.mheard_dirty |= pruned;
        if !self.mheard_dirty
            || (!force && self.last_mheard_save.elapsed() < Duration::from_secs(5))
        {
            return;
        }
        match self.heard.save(&self.mheard_path) {
            Ok(()) => {
                self.mheard_dirty = false;
                self.last_mheard_save = Instant::now();
            }
            Err(error) => self.log(
                "error",
                &format!("Nie można zapisać pamięci MHeard: {error}"),
            ),
        }
    }
    pub fn files_directory(&self) -> PathBuf {
        self.transfers.directory.clone()
    }
    fn ports(&self) -> Vec<(String, String, bool)> {
        self.interfaces
            .iter()
            .map(|i| {
                (
                    i.config.name.clone(),
                    i.config.description.clone(),
                    i.transport.is_some(),
                )
            })
            .collect()
    }
    fn operator_available(&self) -> bool {
        match self.presence_mode.as_str() {
            "always" => true,
            "dnd" => false,
            _ => self.last_heartbeat.elapsed() <= self.heartbeat_timeout,
        }
    }
    fn incoming_profile(&self) -> u8 {
        if self.operator_available() {
            1
        } else {
            self.absence_profile.clamp(1, 4)
        }
    }
    fn record_diagnostic(&mut self, summary: String, detail: String) {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            % 86400;
        if self.diagnostics.len() >= 100 {
            self.diagnostics.pop_front();
        }
        self.diagnostics.push_back((
            format!(
                "{:02}:{:02}:{:02} UTC · {summary}",
                t / 3600,
                t / 60 % 60,
                t % 60
            ),
            detail,
        ));
    }
    fn log(&mut self, kind: &str, text: &str) {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            % 86400;
        self.monitor.note(
            kind,
            &format!("{:02}:{:02}:{:02} {text}", t / 3600, t / 60 % 60, t % 60),
        );
    }
    fn lost(&mut self, id: usize, error: String) {
        let retry = self.now() + 1000;
        if self.interfaces[id].transport.is_some() {
            let name = self.interfaces[id].config.name.clone();
            self.notify(
                NotificationKind::TncDisconnected,
                "Utrata połączenia z TNC",
                format!("Interfejs {name} · {error}"),
            );
        }
        self.log(
            "error",
            &format!("TNC {}: {error}", self.interfaces[id].config.name),
        );
        self.reset_interface(id, retry, error);
    }

    fn reset_interface(&mut self, id: usize, retry: u64, error: String) {
        let interface = &mut self.interfaces[id];
        interface.proxy = Default::default();
        interface.transport = None;
        interface.ping = None;
        interface.error = error;
        interface.connector.reset(retry);
        let ev = self.engine.interface_lost(id);
        self.events(ev, id, false);
        if let Some(e) = &mut self.mailbox_engine {
            let ev = e.interface_lost(id);
            self.events(ev, id, true);
        }
    }
    fn record_tx(&mut self, route: usize, summary: &str, proxy: bool) {
        self.tx += 1;
        let name = &self.interfaces[route].config.name;
        self.statistics.tx(name);
        let prefix = if proxy { "PROXY " } else { "" };
        self.log("tx", &format!("{prefix}[{name}] {summary}"));
    }

    fn transmit(&mut self, route: usize, frame: Frame, owner: TxOwner) {
        if let Some(i) = self.interfaces.get_mut(route)
            && let Some(t) = &mut i.transport
        {
            let bytes = frame.encode();
            match t.send(i.config.port, &bytes) {
                Ok(()) => {
                    match owner {
                        TxOwner::Mailbox => self.mailbox_engine.as_mut().unwrap().queued(
                            route,
                            &bytes,
                            t.last_record(),
                        ),
                        TxOwner::Terminal => self.engine.queued(route, &bytes, t.last_record()),
                        TxOwner::Digi => {} // forwarded digi traffic has no local session
                    }
                    i.proxy.broadcast(&bytes, None);
                    self.record_tx(route, &frame.summary(), false);
                }
                Err(e) => self.lost(route, e.to_string()),
            }
        }
    }
    fn events(&mut self, events: Vec<Event>, hint: usize, mail: bool) {
        let now = self.now();
        let ports = self.ports();
        let events = if mail {
            events
        } else {
            // YAPP data must never trigger automatic text commands.
            let (binary, text): (Vec<_>, Vec<_>) = events.into_iter().partition(
                |event| matches!(event,Event::Data(id,bytes) if self.transfers.handles(*id,bytes)),
            );
            let mut processed =
                self.automatic
                    .process_with_ports(&mut self.engine, &self.heard, &ports, text, now);
            processed.extend(binary);
            processed
        };
        let mut pending = VecDeque::from(events);
        while let Some(event) = pending.pop_front() {
            if let Event::Established(id) = &event {
                let e = if mail {
                    self.mailbox_engine.as_ref().unwrap()
                } else {
                    &self.engine
                };
                if e.sessions[*id].is_none() {
                    continue;
                }
                self.statistics.session();
                let connection =
                    (!mail)
                        .then(|| e.sessions[*id].as_ref())
                        .flatten()
                        .map(|session| {
                            (
                                session.incoming,
                                session.remote.to_string(),
                                self.interfaces
                                    .get(session.interface)
                                    .map(|item| item.config.name.clone())
                                    .unwrap_or_else(|| "TNC".into()),
                            )
                        });
                if let Some((incoming, call, interface)) = connection {
                    self.notify(
                        if incoming {
                            NotificationKind::IncomingConnection
                        } else {
                            NotificationKind::OutgoingConnection
                        },
                        if incoming {
                            "Nowe połączenie AX.25"
                        } else {
                            "Połączono przez AX.25"
                        },
                        format!("{call} przez {interface}"),
                    );
                }
            }
            match event {
                Event::Transmit(f) => {
                    let e = if mail {
                        self.mailbox_engine.as_ref().unwrap()
                    } else {
                        &self.engine
                    };
                    let route = e
                        .sessions
                        .iter()
                        .flatten()
                        .find(|s| s.remote == f.destination)
                        .map_or(hint, |s| s.interface);
                    self.transmit(
                        route,
                        f,
                        if mail {
                            TxOwner::Mailbox
                        } else {
                            TxOwner::Terminal
                        },
                    );
                }
                Event::TransmitOn(route, f) => self.transmit(
                    route,
                    f,
                    if mail {
                        TxOwner::Mailbox
                    } else {
                        TxOwner::Terminal
                    },
                ),
                Event::Restored(id) => {
                    if !mail && let Some(s) = &self.engine.sessions[id] {
                        self.histories[id]
                            .note("info", &format!("Link restored after reset: {}", s.remote));
                    }
                }
                Event::Established(id) if mail => {
                    let e = self.mailbox_engine.as_mut().unwrap();
                    let greeting = self.mail_protocol.connected(id, &e.local);
                    if let Ok(ev) = e.send(id, &greeting, now) {
                        pending.extend(ev);
                    }
                }
                Event::Established(id) => {
                    let profile = self.incoming_profile();
                    if !mail
                        && profile != 1
                        && self.engine.sessions[id]
                            .as_ref()
                            .is_some_and(|s| s.incoming)
                    {
                        let message = match profile {
                            2 => "Operator jest nieobecny. Dostępne komendy: /mh, /info, /ports.\r",
                            _ => "Operator jest obecnie niedostępny.\r",
                        };
                        if let Ok(ev) = self.engine.send(id, message.as_bytes(), now) {
                            pending.extend(ev);
                        }
                        // Profile 2 keeps the session open so the existing
                        // /mh, /info and /ports handlers remain available.
                        // Profile 3 announces the absence and disconnects.
                        if profile == 3 {
                            if let Ok(ev) = self.automatic.disconnect(&mut self.engine, id, now) {
                                pending.extend(ev);
                            }
                        }
                    }
                }
                Event::Data(id, bytes) if mail => {
                    let e = self.mailbox_engine.as_mut().unwrap();
                    if let Some(s) = &e.sessions[id] {
                        let remote = s.remote.clone();
                        for reply in self
                            .mail_protocol
                            .data(id, &remote, &bytes, &mut self.mailbox)
                        {
                            match e.send(id, &reply, now) {
                                Ok(ev) => pending.extend(ev),
                                Err(err) => self.monitor.note("error", &err),
                            }
                        }
                    }
                    if self.mail_protocol.take_disconnect(id)
                        && let Ok(ev) = e.disconnect(id, now)
                    {
                        pending.extend(ev);
                    }
                }
                Event::Data(id, bytes) => {
                    let (text, ev) = self.transfers.receive(
                        id,
                        &bytes,
                        self.config.yapp_enabled,
                        self.config.yapp_auto_receive,
                        &mut self.engine,
                        now,
                    );
                    self.histories[id].data(&text);
                    let message = String::from_utf8_lossy(&text);
                    if !message.trim().is_empty()
                        && let Some(session) = self.engine.sessions.get(id).and_then(Option::as_ref)
                    {
                        let interface = self
                            .interfaces
                            .get(session.interface)
                            .map(|item| item.config.name.clone())
                            .unwrap_or_else(|| "TNC".into());
                        let body = message.trim().chars().take(240).collect::<String>();
                        self.notify(
                            NotificationKind::TerminalMessage,
                            "Nowa wiadomość w terminalu",
                            format!("{} przez {}: {}", session.remote, interface, body),
                        );
                    }
                    pending.extend(ev);
                }
                Event::Diagnostic(id, summary, detail) => {
                    let engine = if mail {
                        self.mailbox_engine.as_ref().unwrap()
                    } else {
                        &self.engine
                    };
                    let name = if mail { "MailBox" } else { "AX.25" };
                    let peer = engine.sessions[id]
                        .as_ref()
                        .map(|s| format!(" {}", s.remote))
                        .unwrap_or_default();
                    self.record_diagnostic(format!("{name} #{}{peer} · {summary}", id + 1), detail);
                }
                Event::Status(id, text) | Event::Notice(id, text) => {
                    if mail {
                        self.log("info", &format!("MailBox {}: {text}", id + 1));
                        if self.mailbox_engine.as_ref().unwrap().sessions[id].is_none() {
                            self.mail_protocol.disconnected(id);
                        }
                    } else {
                        if text.to_ascii_lowercase().contains("disconnect") {
                            self.notify(
                                NotificationKind::Disconnection,
                                "Rozłączenie AX.25",
                                text.clone(),
                            );
                        }
                        self.histories[id].note("info", &text);
                        if self.engine.sessions[id].is_none() {
                            self.transfers.clear(id);
                            self.tx_frame_cursor[id] = 0;
                        }
                    }
                }
            }
        }
    }
    #[cfg(feature = "station")]
    fn telegram_token_present(&self) -> bool {
        storage::read_secret(&self.telegram_token_path()).is_ok_and(|bytes| !bytes.is_empty())
    }
    #[cfg(feature = "station")]
    fn mqtt_password_path(&self) -> PathBuf {
        self.web_path
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("mqtt.password")
    }
    #[cfg(feature = "station")]
    fn mqtt_password_present(&self) -> bool {
        storage::read_secret(&self.mqtt_password_path()).is_ok_and(|bytes| !bytes.is_empty())
    }
    pub fn tick(&mut self) {
        let now = self.now();
        self.save_mheard_if_due(false);
        if self.last_web_config_check.elapsed() >= Duration::from_secs(1) {
            if let Ok(settings) = WebConfig::load(&self.web_path) {
                self.presence_mode = settings.presence_mode;
                self.absence_profile = settings.absence_profile;
                self.heartbeat_timeout = Duration::from_secs(settings.heartbeat_timeout);
                if self.statistics.enabled != settings.statistics_enabled {
                    self.statistics.set_enabled(settings.statistics_enabled);
                }
                if self.statistics.retention_days() != settings.statistics_retention_days {
                    self.statistics
                        .set_retention_days(settings.statistics_retention_days);
                }
            }
            self.last_web_config_check = Instant::now();
        }
        self.engine.accept = self.config.accept && self.incoming_profile() != 4;
        let ports = self.ports();
        let ev = self
            .automatic
            .tick_on_interfaces(&mut self.engine, now, &ports, self.stopping);
        let sent_station_beacon = !ev.is_empty();
        self.events(ev, 0, false);
        self.send_mail_beacon(now, sent_station_beacon);
        if !self.config.mail_beacon
            && let Some(e) = &self.mailbox_engine
        {
            match self.automatic.mailbox_beacon(e, now, &ports) {
                Ok(ev) if !ev.is_empty() => self.events(ev, 0, true),
                Err(error) => self.log("error", &error),
                _ => {}
            }
        }
        for id in 0..self.interfaces.len() {
            let i = &mut self.interfaces[id];
            if !self.stopping
                && self.config.call.is_some()
                && i.config.enabled
                && i.transport.is_none()
                && let Some(result) = i.connector.poll(
                    &i.config.endpoint,
                    i.config.transport.clone(),
                    i.config.baud,
                    now,
                )
            {
                match result {
                    Ok(t) => {
                        i.transport = Some(t);
                        i.error.clear();
                        let name = self.interfaces[id].config.name.clone();
                        self.log("info", &format!("TNC {name} connected"));
                        self.notify(
                            NotificationKind::TncConnected,
                            "Połączono z TNC",
                            format!("Interfejs {name}"),
                        );
                    }
                    Err(e) => {
                        i.error = e.to_string();
                        if matches!(i.config.transport, TransportKind::Ble) {
                            let (attempt, delay) = i.connector.ble_retry(now);
                            let name = i.config.name.clone();
                            self.log(
                                "error",
                                &format!("TNC {name} · BLE #{attempt} · +{delay}s · {e}"),
                            );
                        }
                    }
                }
            }
            let i = &mut self.interfaces[id];
            if i.config.proxy_port.is_some() && (self.stopping || i.transport.is_none()) {
                i.proxy = Default::default();
            } else if let (Some(t), Some(port)) = (&mut i.transport, i.config.proxy_port) {
                let mut summaries = Vec::new();
                i.proxy.poll(port, i.config.proxy_lan, now, |data| {
                    if t.queued_frames() >= 8 || data.len() > 4096 {
                        return Err(std::io::ErrorKind::WouldBlock.into());
                    }
                    t.send(i.config.port, data)?;
                    // The proxy client owns its sequence mode. Only U frames
                    // have an unambiguous control field without session state.
                    let summary = match Frame::decode(data) {
                        Ok(f) if f.control & 3 == 3 => f.summary(),
                        Ok(f) => {
                            format!("{} > {} [AX.25] {} B", f.source, f.destination, data.len())
                        }
                        Err(_) => format!("[KISS DATA] {} B", data.len()),
                    };
                    summaries.push(summary);
                    Ok(())
                });
                for summary in summaries {
                    self.record_tx(id, &summary, true);
                }
            }
            let before = self.interfaces[id]
                .transport
                .as_ref()
                .map_or(0, Transport::invalid_frames);
            let mut frames = vec![];
            let i = &mut self.interfaces[id];
            if let Some(t) = &mut i.transport {
                let written = t.written_frames();
                if let Err(e) = t.poll_into(&mut frames) {
                    // Preserve counts for diagnosis, never replay a dead connection's batch.
                    let summary = format!(
                        "{} · {:?} · KISS · {:?} · {}",
                        i.config.name,
                        i.config.transport,
                        e.kind(),
                        e
                    );
                    let (written_label, queued_label, dropped_label, invalid_label) =
                        if self.config.language == "pl" {
                            (
                                "Zapisane KISS",
                                "W kolejce",
                                "Odrzucone RX przy utracie TNC",
                                "Błędy KISS",
                            )
                        } else {
                            (
                                "KISS written",
                                "Queued",
                                "RX discarded on TNC loss",
                                "KISS errors",
                            )
                        };
                    let detail = format!(
                        "{written_label} {} · {queued_label} {} · {dropped_label} {} · {invalid_label} {}",
                        t.written_frames(),
                        t.queued_frames(),
                        frames.len(),
                        t.invalid_frames()
                    );
                    self.record_diagnostic(summary, detail);
                    self.lost(id, e.to_string());
                    continue;
                }
                let through = t.written_frames();
                if written != through {
                    self.engine.written(id, through, now);
                    if let Some(m) = &mut self.mailbox_engine {
                        m.written(id, through, now);
                    }
                }
            }
            let i = &self.interfaces[id];
            let after = i.transport.as_ref().map_or(0, Transport::invalid_frames);
            if after > before {
                self.record_diagnostic(
                    format!(
                        "{} · {:?} · KISS RX +{} (Σ {after})",
                        i.config.name,
                        i.config.transport,
                        after - before
                    ),
                    String::new(),
                );
            }
            for (kind, bytes) in frames {
                if kind & 15 != 0 || kind >> 4 != self.interfaces[id].config.port {
                    continue;
                }
                let forwarded = self.interfaces[id].proxy.broadcast(&bytes, None);
                let prefix = if forwarded { "PROXY " } else { "" };
                let decoded = (|| {
                    let source = Frame::peek_source(&bytes)?;
                    let dest = Frame::peek_destination(&bytes)?;
                    let mode = self.incoming_mode(&dest, &source, id);
                    Frame::decode_for_monitor(&bytes, mode)
                })();
                match decoded {
                    Ok(MonitorFrame::Decoded(f)) => {
                        self.receive_mail_beacon(&f, id, now);
                        if let Some(ping) = &mut self.interfaces[id].ping {
                            ping.observe(&f, &self.engine.local, now);
                        }
                        self.rx += 1;
                        let name = self.interfaces[id].config.name.clone();
                        let route = f
                            .path
                            .iter()
                            .map(|(call, repeated)| {
                                format!("{call}{}", if *repeated { "*" } else { "" })
                            })
                            .collect::<Vec<_>>()
                            .join(" ");
                        self.statistics.rx(&f.source.to_string(), &name, &route);
                        self.log(
                            "rx",
                            &format!(
                                "{prefix}[{}] {} {}",
                                self.interfaces[id].config.name,
                                f.summary(),
                                String::from_utf8_lossy(&f.info)
                                    .replace('\r', "<CR>")
                                    .replace('\n', "<LF>")
                            ),
                        );
                        if !self
                            .mailbox_engine
                            .as_ref()
                            .is_some_and(|e| e.local == f.source)
                        {
                            let new_station = self.heard.record_on(
                                &f,
                                self.interfaces[id].config.port,
                                id,
                                &self.engine.local,
                                now,
                            );
                            self.mheard_dirty = true;
                            if new_station {
                                self.notify(
                                    NotificationKind::MheardNewStation,
                                    "MHeard",
                                    format!("Odebrano nową stacje: {}", f.source),
                                );
                            }
                        }
                        if self.config.digipeat {
                            let mut repeated = f.clone();
                            if mark_for_repeat(&mut repeated, &self.engine.local) {
                                self.transmit(id, repeated, TxOwner::Digi);
                            }
                        }
                    }
                    Ok(MonitorFrame::AmbiguousS { src, dst }) => {
                        self.log(
                            "rx",
                            &format!(
                                "{prefix}[{}] {src} > {dst} [S · modulo 8/128 ?]",
                                self.interfaces[id].config.name
                            ),
                        );
                    }
                    Err(e) if forwarded => self.log(
                        "rx",
                        &format!(
                            "PROXY [{}] [KISS DATA] {} B · {e}",
                            self.interfaces[id].config.name,
                            bytes.len()
                        ),
                    ),
                    Err(e) => self.log("error", e),
                }
                let mail = self.mailbox_engine.as_ref().is_some_and(|e| {
                    Frame::peek_destination(&bytes).is_ok_and(|dest| e.local == dest)
                });
                let engine = if mail {
                    self.mailbox_engine.as_mut().unwrap()
                } else {
                    &mut self.engine
                };
                let mut ev = engine.receive_raw_on(&bytes, now, id);
                for event in &mut ev {
                    if let Event::Diagnostic(_, summary, detail) = event {
                        let cfg = &self.interfaces[id].config;
                        *summary = format!(
                            "{} · {:?} · KISS {} · {summary}",
                            cfg.name, cfg.transport, cfg.port
                        );
                        // Post-KISS bytes up to the first control octet only. Never log payload.
                        if let Some(last) =
                            bytes.chunks_exact(7).take(10).position(|a| a[6] & 1 != 0)
                        {
                            use std::fmt::Write;
                            detail.push_str(" · RX AX.25 HEX");
                            for byte in bytes.iter().take(7 * (last + 1) + 1) {
                                let _ = write!(detail, " {byte:02X}");
                            }
                        }
                    }
                }
                self.events(ev, id, mail);
            }
        }
        let ev = self.engine.tick(now);
        self.events(ev, 0, false);
        if let Some(e) = &mut self.mailbox_engine {
            let ev = e.tick(now);
            self.events(ev, 0, true);
        }
        let ev = self.transfers.tick(&mut self.engine, now);
        self.events(ev, 0, false);
        if std::mem::take(&mut self.transfers.received) > 0 {
            self.notify(
                NotificationKind::Yapp,
                "Odebrano plik YAPP",
                "Transfer pliku został zakończony.",
            );
        }
        for (id, note) in std::mem::take(&mut self.transfers.notices) {
            self.histories[id].note("info", &note);
        }
    }
    fn configuration_requires_rebuild(&self, next: &Config) -> bool {
        let current = &self.config;
        current.call != next.call
            || current.t1 != next.t1
            || current.t3 != next.t3
            || current.n2 != next.n2
            || current.paclen != next.paclen
            || current.ax25_autonegotiation != next.ax25_autonegotiation
            || current.ax25_modulo_128 != next.ax25_modulo_128
            || current.mailbox_enabled != next.mailbox_enabled
            || current.mailbox_call != next.mailbox_call
            || current.yapp_enabled != next.yapp_enabled
            || current.yapp_download_dir != next.yapp_download_dir
            || current.interfaces.len() != next.interfaces.len()
            || current
                .interfaces
                .iter()
                .zip(&next.interfaces)
                .any(|(a, b)| {
                    a.name != b.name
                        || a.endpoint != b.endpoint
                        || a.transport != b.transport
                        || a.baud != b.baud
                        || a.port != b.port
                        || a.enabled != b.enabled
                })
    }

    pub fn active(&self) -> bool {
        self.engine.sessions.iter().any(Option::is_some)
            || self
                .mailbox_engine
                .as_ref()
                .is_some_and(|e| e.sessions.iter().any(Option::is_some))
    }
    pub fn shutdown(&mut self) {
        self.stopping = true;
        self.save_mheard_if_due(true);
        self.statistics.flush();
        let now = self.now();
        for id in 0..SESSIONS {
            // Shutdown is a transport-level event: send AX.25 DISC to every
            // live session immediately. Goodbye templates must not delay the
            // disconnect handshake while the process is leaving.
            if self.engine.sessions[id].is_some()
                && let Ok(ev) = self.engine.disconnect(id, now)
            {
                self.events(ev, 0, false);
            }
            if let Some(e) = &mut self.mailbox_engine
                && e.sessions[id].is_some()
                && let Ok(ev) = e.disconnect(id, now)
            {
                self.events(ev, 0, true);
            }
        }
    }
    pub fn command(&mut self, r: Request) -> Result<Reply, String> {
        let get = |k: &str| r.fields.get(k).map(String::as_str).unwrap_or("");
        let id = || -> Result<usize, String> {
            let id = get("session")
                .parse::<usize>()
                .map_err(|_| "Invalid session")?;
            if id >= SESSIONS {
                return Err("Invalid session".into());
            }
            Ok(id)
        };
        let now = self.now();
        if self.stopping {
            return Err("Station is shutting down".into());
        }

        match r.action.as_str() {
            #[cfg(not(feature = "station"))]
            "desktop/autostart" => {
                let enabled = match get("enabled") {
                    "" => None,
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => return Err("Invalid autostart setting".into()),
                };
                let sender = self
                    .event_sender
                    .as_ref()
                    .ok_or("Desktop host unavailable")?;
                let (reply, receiver) = std::sync::mpsc::sync_channel(1);
                sender
                    .try_send(StationEvent::Autostart { enabled, reply })
                    .map_err(|_| "Desktop preferences queue is busy")?;
                let enabled = receiver
                    .recv_timeout(Duration::from_secs(5))
                    .map_err(|_| "Desktop host did not respond")??;
                return Ok(Reply::json(json::object([
                    ("enabled", enabled.to_string()),
                    // Keep the response compatible with previously cached desktop panels.
                    ("available", "true".into()),
                ])));
            }
            "ping" | "ping/status" => {
                let route = get("interface")
                    .parse::<usize>()
                    .map_err(|_| "Invalid interface")?;
                let i = self.interfaces.get_mut(route).ok_or("Invalid interface")?;
                if r.action == "ping/status" {
                    let Some(p) = i.ping.as_ref().filter(|p| p.key() == get("key")) else {
                        return Ok(Reply::json(r#"{"status":"lost"}"#.into()));
                    };
                    let status = match p.reply {
                        Some((_, true)) => "reply",
                        Some((_, false)) => "empty",
                        None if p.pending(now) => "waiting",
                        None => "timeout",
                    };
                    return Ok(Reply::json(json::object([
                        ("status", js(status)),
                        (
                            "ms",
                            p.reply.map_or("null".into(), |(ms, _)| ms.to_string()),
                        ),
                    ])));
                }
                let local = self
                    .config
                    .call
                    .as_ref()
                    .ok_or("Configure your callsign first")?;
                let remote: Call = get("call").trim().parse()?;
                if self
                    .mailbox_engine
                    .as_ref()
                    .is_some_and(|e| remote == e.local)
                {
                    return Err("Local ping".into());
                }
                let path = get("via")
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|v| !v.is_empty())
                    .take(9)
                    .map(str::parse)
                    .collect::<Result<Vec<Call>, _>>()?;
                let repeat = remote == *local;
                if repeat && (path.is_empty() || path.contains(local)) {
                    return Err("Self ping path".into());
                }
                if path.len() > 8 {
                    return Err("Invalid ping path".into());
                }
                let transport = i.transport.as_mut().ok_or("TNC interface is offline")?;
                if i.ping.as_ref().is_some_and(|p| p.pending(now)) {
                    return Err("Ping busy".into());
                }
                let mut nonce = [0; 8];
                getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
                let frame = self.engine.test_frame(route, &remote, &path, &nonce)?;
                let bytes = frame.encode();
                transport
                    .send(i.config.port, &bytes)
                    .map_err(|e| e.to_string())?;
                i.proxy.broadcast(&bytes, None);
                let ping = Ping {
                    repeat_path: repeat.then_some(path),
                    remote,
                    nonce,
                    started: now,
                    reply: None,
                };
                let key = ping.key();
                i.ping = Some(ping);
                self.record_tx(route, &frame.summary(), false);
                return Ok(Reply::json(json::object([
                    ("repeat", repeat.to_string()),
                    ("key", js(&key)),
                    ("timeout", PING_TIMEOUT_MS.to_string()),
                ])));
            }
            "connect" => {
                if self.config.call.is_none() {
                    return Err("Configure your callsign first".into());
                }
                let route = get("interface")
                    .parse::<usize>()
                    .map_err(|_| "Invalid interface")?;
                if self
                    .interfaces
                    .get(route)
                    .is_none_or(|i| i.transport.is_none())
                {
                    return Err("TNC interface is offline".into());
                }
                let path = get("via")
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;
                let (selected, ev) = self.engine.connect_selected_on(
                    id()?,
                    get("call").parse()?,
                    path,
                    now,
                    route,
                )?;
                self.events(ev, route, false);
                return Ok(Reply::json(format!("{{\"session\":{selected}}}")));
            }
            "disconnect-all" => {
                for session in 0..SESSIONS {
                    if self.engine.sessions[session].is_some() {
                        let ev = self.automatic.disconnect(&mut self.engine, session, now)?;
                        self.events(ev, 0, false);
                    }
                    if let Some(engine) = &mut self.mailbox_engine
                        && engine.sessions[session].is_some()
                    {
                        let ev = engine.disconnect(session, now)?;
                        self.events(ev, 0, true);
                    }
                }
            }
            "disconnect" => {
                let ev = self.automatic.disconnect(&mut self.engine, id()?, now)?;
                self.events(ev, 0, false);
            }
            "send" => {
                let id = id()?;
                if self.transfers.busy(id) {
                    return Err("A YAPP transfer is active".into());
                }
                let text = get("text");
                if text.is_empty() || text.len() > 4096 {
                    return Err("Message must contain 1–4096 UTF-8 bytes".into());
                }
                if !self.engine.sessions[id]
                    .as_ref()
                    .is_some_and(|s| s.state == State::Connected)
                {
                    return Err("Session is not connected".into());
                }
                let mut bytes = text.as_bytes().to_vec();
                bytes.push(13);
                let tx_acked = self.engine.sessions[id].as_ref().map_or(0, |s| s.tx_acked);
                let tx_written = self.engine.sessions[id]
                    .as_ref()
                    .map_or(0, |s| s.tx_written);
                self.tx_frame_cursor[id] = self.tx_frame_cursor[id].max(tx_acked);
                let first_ack = self.tx_frame_cursor[id];
                let frame_size = self.engine.tx_info_limit(id).unwrap_or(256).max(1);
                let frame_count = bytes.len().div_ceil(frame_size);
                let ev = self.engine.send(id, &bytes, now)?;
                self.tx_frame_cursor[id] = first_ack.saturating_add(frame_count as u64);
                self.histories[id].message_tx(text, first_ack, tx_written, frame_count);
                self.events(ev, 0, false);
            }
            "broadcast" => {
                let route = get("interface")
                    .parse::<usize>()
                    .map_err(|_| "Invalid interface")?;
                if self
                    .interfaces
                    .get(route)
                    .is_none_or(|i| i.transport.is_none())
                {
                    return Err("TNC interface is offline".into());
                }
                if self.config.call.is_none() {
                    return Err("Configure your callsign first".into());
                }
                let destination = if get("destination").is_empty() {
                    "CQ".parse()?
                } else {
                    get("destination").parse()?
                };
                let path = get("via")
                    .split_whitespace()
                    .map(str::parse)
                    .collect::<Result<Vec<_>, _>>()?;
                if path.len() > 8 {
                    return Err("Broadcast path allows at most 8 digipeaters".into());
                }
                let text = get("text");
                if text.is_empty() || text.len() > 256 {
                    return Err("Broadcast message must contain 1-256 UTF-8 bytes".into());
                }
                let ev = self
                    .engine
                    .broadcast(route, destination, path, text.as_bytes(), now)?;
                self.events(ev, route, false);
            }
            "clear" => self.histories[id()?].clear(),
            "beacon" => {
                if self.config.call.is_none() {
                    return Err("Configure your callsign first".into());
                }
                let ports = self.ports();
                let ev = self.automatic.station_beacon(&self.engine, now, &ports)?;
                self.mail_beacon_pending.clear();
                self.mail_beacon_due = now + self.config.beacon_seconds * 500;
                self.events(ev, 0, false);
            }
            "reconnect" => {
                let id = get("interface")
                    .parse::<usize>()
                    .map_err(|_| "Invalid interface")?;
                let interface = self.interfaces.get(id).ok_or("Invalid interface")?;
                if !interface.config.enabled || interface.config.name != get("name") {
                    return Err("Interface disabled or changed".into());
                }
                if self.config.call.is_none() {
                    return Err("Set a callsign first".into());
                }
                self.log(
                    "info",
                    &format!("TNC {}: manual reconnect", interface.config.name),
                );
                self.reset_interface(id, now, String::new());
            }
            "retry" => {
                for i in &mut self.interfaces {
                    i.connector.retry(now);
                }
            }
            "config" => return Ok(Reply::text(self.raw.clone())),
            "stats" => return Ok(Reply::json(self.statistics.snapshot())),
            #[cfg(feature = "station")]
            "web/details" => {
                let config = WebConfig::load(&self.web_path)?;
                return Ok(Reply::json(json::object([
                    ("runtime", js("server")),
                    ("webPanel", "true".into()),
                    ("bind", js(&config.bind.to_string())),
                    (
                        "tokenFile",
                        js(&config
                            .token_file
                            .map(|p| p.display().to_string())
                            .unwrap_or_default()),
                    ),
                    (
                        "authEnabled",
                        (config.auth_enabled || !config.bind.ip().is_loopback()).to_string(),
                    ),
                    ("presenceMode", js(&config.presence_mode)),
                    (
                        "presenceBarEnabled",
                        config.presence_bar_enabled.to_string(),
                    ),
                    ("absenceProfile", config.absence_profile.to_string()),
                    ("heartbeatTimeout", config.heartbeat_timeout.to_string()),
                    ("statisticsEnabled", config.statistics_enabled.to_string()),
                    (
                        "statisticsRetentionDays",
                        js(&config
                            .statistics_retention_days
                            .map(|days| days.to_string())
                            .unwrap_or_else(|| "continuous".into())),
                    ),
                    ("mqttEnabled", config.mqtt_enabled.to_string()),
                    ("mqttBroker", js(&config.mqtt_broker)),
                    ("mqttUsername", js(&config.mqtt_username)),
                    ("mqttTls", config.mqtt_tls.to_string()),
                    ("mqttClientId", js(&config.mqtt_client_id)),
                    ("mqttTopicPrefix", js(&config.mqtt_topic_prefix)),
                    ("mqttDiscoveryTopic", js(&config.mqtt_discovery_topic)),
                    (
                        "mqttDiscoveryEnabled",
                        config.mqtt_discovery_enabled.to_string(),
                    ),
                    (
                        "mqttPasswordPresent",
                        self.mqtt_password_present().to_string(),
                    ),
                    ("path", js(&self.web_path.display().to_string())),
                ])));
            }
            #[cfg(feature = "station")]
            "notifications/test" => {
                let channel = get("channel");
                return match channel {
                    "in-app" => {
                        let notification = Notification {
                            id: self.next_notification_id,
                            time: SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs(),
                            kind: NotificationKind::Critical,
                            title: "Test powiadomienia".into(),
                            body: "To jest test Centrum powiadomień.".into(),
                            sound: 0,
                        };
                        self.next_notification_id = self.next_notification_id.saturating_add(1);
                        self.notifications.push_back(notification);
                        while self.notifications.len() > 100 {
                            self.notifications.pop_front();
                        }
                        Ok(Reply::ok())
                    }
                    _ => Err("Nieznany kanał testowy powiadomień".into()),
                };
            }
            #[cfg(feature = "station")]
            "telegram/status" => {
                let status = if !self.config.telegram_enabled {
                    "disabled"
                } else if !self.telegram_token_present() {
                    "missing_token"
                } else if self.config.telegram_chat_id.is_empty() {
                    "waiting_chat"
                } else {
                    "configured"
                };
                return Ok(Reply::json(json::object([
                    ("status", js(status)),
                    ("enabled", self.config.telegram_enabled.to_string()),
                    ("tokenPresent", self.telegram_token_present().to_string()),
                    ("chatId", js(&self.config.telegram_chat_id)),
                ])));
            }
            #[cfg(feature = "station")]
            "telegram/token" => {
                let token = get("token").trim();
                let path = self.telegram_token_path();
                if token.is_empty() {
                    match fs::remove_file(&path) {
                        Ok(()) => {}
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => {
                            return Err(format!("Nie można usunąć tokenu Telegrama: {error}"));
                        }
                    }
                } else {
                    crate::telegram::TelegramClient::new(token.to_owned())
                        .map_err(|e| e.to_string())?;
                    storage::write_secret_atomic(&path, token.as_bytes())
                        .map_err(|e| format!("Nie można zapisać tokenu Telegrama: {e}"))?;
                }
                return Ok(Reply::ok());
            }
            #[cfg(feature = "station")]
            "telegram/select" => {
                let chat = get("chat_id").trim();
                if !crate::telegram::valid_chat_id(chat) {
                    return Err("Nieprawidłowy identyfikator czatu Telegrama".into());
                }
                self.config.telegram_chat_id = chat.into();
                let encoded = crate::config::encode(&self.config);
                storage::backup_existing(&self.path).map_err(|e| e.to_string())?;
                storage::write_atomic(&self.path, encoded.as_bytes()).map_err(|e| e.to_string())?;
                self.raw = encoded;
                return Ok(Reply::ok());
            }
            #[cfg(feature = "station")]
            "telegram/discover" => {
                let Some(sender) = &self.telegram_sender else {
                    return Err("Klient Telegrama nie jest uruchomiony".into());
                };
                let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
                sender
                    .try_send(crate::telegram::Command::Discover {
                        token_path: self.telegram_token_path(),
                        reply: reply_tx,
                    })
                    .map_err(|_| "Kolejka Telegrama jest zajęta")?;
                let chats = reply_rx
                    .recv_timeout(Duration::from_secs(15))
                    .map_err(|_| "Telegram nie odpowiedział w wymaganym czasie")??;
                return Ok(Reply::json(json::array(chats.into_iter().map(|chat| {
                    json::object([
                        ("id", js(&chat.id)),
                        ("kind", js(&chat.kind)),
                        ("name", js(&chat.name)),
                    ])
                }))));
            }
            #[cfg(feature = "station")]
            "telegram/test" => {
                let chat = if get("chat_id").trim().is_empty() {
                    self.config.telegram_chat_id.clone()
                } else {
                    get("chat_id").trim().into()
                };
                if !crate::telegram::valid_chat_id(&chat) {
                    return Err("Wybierz lub wpisz identyfikator czatu Telegrama".into());
                }
                let Some(sender) = &self.telegram_sender else {
                    return Err("Klient Telegrama nie jest uruchomiony".into());
                };
                let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
                sender
                    .try_send(crate::telegram::Command::Test {
                        token_path: self.telegram_token_path(),
                        chat_id: chat,
                        reply: reply_tx,
                    })
                    .map_err(|_| "Kolejka Telegrama jest zajęta")?;
                reply_rx
                    .recv_timeout(Duration::from_secs(15))
                    .map_err(|_| "Telegram nie odpowiedział w wymaganym czasie")??;
                return Ok(Reply::ok());
            }
            #[cfg(feature = "station")]
            "mqtt/password" => {
                let password = get("password");
                if password.len() > 256 || password.bytes().any(|byte| byte.is_ascii_control()) {
                    return Err("Hasło MQTT może mieć maksymalnie 256 znaków i nie może zawierać znaków sterujących".into());
                }
                let path = self.mqtt_password_path();
                if password.is_empty() {
                    match fs::remove_file(&path) {
                        Ok(()) => {}
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => return Err(format!("Nie można usunąć hasła MQTT: {error}")),
                    }
                } else {
                    storage::write_secret_atomic(&path, password.as_bytes())
                        .map_err(|error| format!("Nie można zapisać hasła MQTT: {error}"))?;
                }
                return Ok(Reply::ok());
            }
            #[cfg(feature = "station")]
            "mqtt/discovery" => {
                let Some(sender) = &self.mqtt_discovery_sender else {
                    return Err(
                        "MQTT nie jest uruchomione. Włącz MQTT i zrestartuj aplikację.".into(),
                    );
                };
                sender
                    .try_send(())
                    .map_err(|_| "Kolejka MQTT jest zajęta albo usługa jest zatrzymywana")?;
                return Ok(Reply::ok());
            }
            #[cfg(not(feature = "station"))]
            "preferences/save" => {
                let mut config = WebConfig::load(&self.web_path)?;
                config.statistics_enabled = get("statistics_enabled")
                    .parse()
                    .map_err(|_| "Invalid statistics setting")?;
                config.statistics_retention_days = match get("statistics_retention_days") {
                    "continuous" => None,
                    value => Some(
                        value
                            .parse::<u64>()
                            .map_err(|_| "Invalid statistics retention")?,
                    ),
                };
                if config
                    .statistics_retention_days
                    .is_some_and(|days| ![7, 30, 90, 365].contains(&days))
                {
                    return Err("Invalid statistics retention".into());
                }
                storage::backup_existing(&self.web_path).map_err(|e| e.to_string())?;
                storage::write_atomic(&self.web_path, config.encode().as_bytes())
                    .map_err(|e| e.to_string())?;
                return Ok(Reply::ok());
            }
            #[cfg(not(feature = "station"))]
            "web/details" => {
                let config = WebConfig::load(&self.web_path)?;
                return Ok(Reply::json(json::object([
                    ("runtime", js("desktop")),
                    ("webPanel", "false".into()),
                    ("presenceMode", js(&config.presence_mode)),
                    (
                        "presenceBarEnabled",
                        config.presence_bar_enabled.to_string(),
                    ),
                    ("absenceProfile", config.absence_profile.to_string()),
                    ("heartbeatTimeout", config.heartbeat_timeout.to_string()),
                    ("statisticsEnabled", config.statistics_enabled.to_string()),
                    (
                        "statisticsRetentionDays",
                        js(&config
                            .statistics_retention_days
                            .map(|days| days.to_string())
                            .unwrap_or_else(|| "continuous".into())),
                    ),
                    ("path", js(&self.web_path.display().to_string())),
                ])));
            }
            #[cfg(not(feature = "station"))]
            "notifications/test" => {
                let channel = get("channel");
                return match channel {
                    "in-app" => {
                        let notification = Notification {
                            id: self.next_notification_id,
                            time: SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs(),
                            kind: NotificationKind::Critical,
                            title: "Test powiadomienia".into(),
                            body: "To jest test Centrum powiadomień.".into(),
                            sound: 0,
                        };
                        self.next_notification_id = self.next_notification_id.saturating_add(1);
                        self.notifications.push_back(notification);
                        while self.notifications.len() > 100 {
                            self.notifications.pop_front();
                        }
                        Ok(Reply::ok())
                    }
                    "native" => {
                        let Some(sender) = &self.event_sender else {
                            return Err(
                                "Powiadomienia systemowe są dostępne tylko w aplikacji desktopowej"
                                    .into(),
                            );
                        };
                        sender
                            .try_send(StationEvent::Notification(Notification {
                                id: self.next_notification_id,
                                time: SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_secs(),
                                kind: NotificationKind::Critical,
                                title: "Test powiadomienia".into(),
                                body: "To jest test dymka systemowego.".into(),
                                sound: 0,
                            }))
                            .map_err(|_| "Kolejka powiadomień desktopowych jest zajęta")?;
                        Ok(Reply::ok())
                    }
                    "sound" => {
                        let Some(sender) = &self.event_sender else {
                            return Err(
                                "Dźwięk systemowy jest dostępny tylko w aplikacji desktopowej"
                                    .into(),
                            );
                        };
                        sender
                            .try_send(StationEvent::Sound(1))
                            .map_err(|_| "Kolejka powiadomień desktopowych jest zajęta")?;
                        Ok(Reply::ok())
                    }
                    _ => Err("Nieznany kanał testowy powiadomień".into()),
                };
            }

            #[cfg(feature = "station")]
            "web/save" => {
                let old_web = WebConfig::load(&self.web_path)?;
                let bind: std::net::SocketAddr = get("bind")
                    .parse()
                    .map_err(|_| "Invalid web bind address")?;
                let token_file = get("token_file");
                let auth_enabled = !bind.ip().is_loopback()
                    || match get("auth_enabled") {
                        "true" => true,
                        "false" => false,
                        "" => old_web.auth_enabled,
                        _ => return Err("auth_enabled must be true/false".into()),
                    };
                let presence_mode = match get("presence_mode") {
                    "auto" | "always" | "dnd" => get("presence_mode").to_owned(),
                    "" => old_web.presence_mode.clone(),
                    _ => return Err("Invalid presence_mode".into()),
                };
                let presence_bar_enabled = match get("presence_bar_enabled") {
                    "true" => true,
                    "false" => false,
                    "" => old_web.presence_bar_enabled,
                    _ => return Err("presence_bar_enabled must be true/false".into()),
                };
                let absence_profile = if get("absence_profile").is_empty() {
                    old_web.absence_profile
                } else {
                    get("absence_profile")
                        .parse::<u8>()
                        .map_err(|_| "Invalid absence_profile")?
                };
                if !(1..=4).contains(&absence_profile) {
                    return Err("absence_profile must be 1..4".into());
                }
                let heartbeat_timeout = if get("heartbeat_timeout").is_empty() {
                    old_web.heartbeat_timeout
                } else {
                    get("heartbeat_timeout")
                        .parse::<u64>()
                        .map_err(|_| "Invalid heartbeat_timeout")?
                        .clamp(15, 3600)
                };
                let statistics_enabled = match get("statistics_enabled") {
                    "true" => true,
                    "false" => false,
                    "" => old_web.statistics_enabled,
                    _ => return Err("statistics_enabled must be true/false".into()),
                };
                let statistics_retention_days = match get("statistics_retention_days") {
                    "" => old_web.statistics_retention_days,
                    "continuous" => None,
                    value => Some(
                        value
                            .parse::<u64>()
                            .map_err(
                                |_| "statistics_retention_days must be continuous or a number",
                            )?
                            .clamp(1, 3650),
                    ),
                };
                let mqtt_enabled = match get("mqtt_enabled") {
                    "true" => true,
                    "false" => false,
                    "" => old_web.mqtt_enabled,
                    _ => return Err("mqtt_enabled must be true/false".into()),
                };
                let mqtt_tls = match get("mqtt_tls") {
                    "true" => true,
                    "false" => false,
                    "" => old_web.mqtt_tls,
                    _ => return Err("mqtt_tls must be true/false".into()),
                };
                let mqtt_discovery_enabled = match get("mqtt_discovery_enabled") {
                    "true" => true,
                    "false" => false,
                    "" => old_web.mqtt_discovery_enabled,
                    _ => return Err("mqtt_discovery_enabled must be true/false".into()),
                };
                let mqtt_broker = if get("mqtt_broker").is_empty() {
                    old_web.mqtt_broker.clone()
                } else {
                    get("mqtt_broker").trim().to_owned()
                };
                let mqtt_username = get("mqtt_username").trim().to_owned();
                let mqtt_client_id = if get("mqtt_client_id").trim().is_empty() {
                    old_web.mqtt_client_id.clone()
                } else {
                    get("mqtt_client_id").trim().to_owned()
                };
                let mqtt_topic_prefix = if get("mqtt_topic_prefix").trim().is_empty() {
                    old_web.mqtt_topic_prefix.clone()
                } else {
                    get("mqtt_topic_prefix").trim().to_owned()
                };
                let mqtt_discovery_topic = if get("mqtt_discovery_topic").trim().is_empty() {
                    old_web.mqtt_discovery_topic.clone()
                } else {
                    get("mqtt_discovery_topic").trim().to_owned()
                };
                if mqtt_broker.len() > 256
                    || mqtt_username.len() > 128
                    || mqtt_client_id.len() > 128
                    || mqtt_topic_prefix.len() > 128
                    || mqtt_discovery_topic.len() > 128
                {
                    return Err("Ustawienia MQTT przekraczają dozwolony rozmiar".into());
                }
                if mqtt_topic_prefix.chars().any(char::is_whitespace)
                    || mqtt_topic_prefix.contains('#')
                    || mqtt_topic_prefix.contains('+')
                {
                    return Err(
                        "Prefiks tematów MQTT nie może zawierać białych znaków, # ani +".into(),
                    );
                }
                if mqtt_discovery_topic.chars().any(char::is_whitespace)
                    || mqtt_discovery_topic.contains('#')
                    || mqtt_discovery_topic.contains('+')
                {
                    return Err(
                        "Temat Discovery MQTT nie może zawierać białych znaków, # ani +".into(),
                    );
                }
                let token_path = (!token_file.is_empty()).then(|| PathBuf::from(token_file));
                if token_path.as_ref().is_some_and(|path| {
                    path.components()
                        .any(|component| matches!(component, std::path::Component::ParentDir))
                }) {
                    return Err("Token file path cannot contain '..'".into());
                }
                let config = WebConfig {
                    bind,
                    token_file: token_path,
                    auth_enabled,
                    auth_configured: true,
                    presence_mode: presence_mode.clone(),
                    presence_bar_enabled,
                    absence_profile,
                    heartbeat_timeout,
                    statistics_enabled,
                    statistics_retention_days,
                    mqtt_enabled,
                    mqtt_broker,
                    mqtt_username,
                    mqtt_tls,
                    mqtt_client_id,
                    mqtt_topic_prefix,
                    mqtt_discovery_topic,
                    mqtt_discovery_enabled,
                };
                let restart_required = config.bind != old_web.bind
                    || config.token_file != old_web.token_file
                    || config.auth_enabled != old_web.auth_enabled
                    || config.mqtt_enabled != old_web.mqtt_enabled
                    || config.mqtt_broker != old_web.mqtt_broker
                    || config.mqtt_username != old_web.mqtt_username
                    || config.mqtt_tls != old_web.mqtt_tls
                    || config.mqtt_client_id != old_web.mqtt_client_id
                    || config.mqtt_topic_prefix != old_web.mqtt_topic_prefix
                    || config.mqtt_discovery_topic != old_web.mqtt_discovery_topic
                    || config.mqtt_discovery_enabled != old_web.mqtt_discovery_enabled;
                storage::backup_existing(&self.web_path).map_err(|e| e.to_string())?;
                storage::write_atomic(&self.web_path, config.encode().as_bytes())
                    .map_err(|e| e.to_string())?;
                self.presence_mode = presence_mode;
                self.absence_profile = absence_profile;
                self.heartbeat_timeout = Duration::from_secs(heartbeat_timeout);
                self.statistics.set_enabled(statistics_enabled);
                self.statistics
                    .set_retention_days(statistics_retention_days);
                return Ok(Reply::json(json::object([
                    ("ok", "true".into()),
                    ("restartRequired", restart_required.to_string()),
                ])));
            }
            "presence/mode" => {
                let mode = get("mode");
                if !matches!(mode, "auto" | "always" | "dnd") {
                    return Err("Invalid presence mode".into());
                }
                let mut config = WebConfig::load(&self.web_path)?;
                config.presence_mode = mode.to_owned();
                storage::backup_existing(&self.web_path).map_err(|e| e.to_string())?;
                storage::write_atomic(&self.web_path, config.encode().as_bytes())
                    .map_err(|e| e.to_string())?;
                self.presence_mode = mode.to_owned();
                return Ok(Reply::json(json::object([
                    ("ok", "true".into()),
                    ("presenceMode", js(mode)),
                    ("available", self.operator_available().to_string()),
                ])));
            }
            "presence/heartbeat" => {
                self.last_heartbeat = Instant::now();
                return Ok(Reply::json(json::object([
                    ("ok", "true".into()),
                    ("available", self.operator_available().to_string()),
                ])));
            }
            "onboarding/status" => {
                crate::onboarding::initialize(&self.path, self.config.call.is_some())?;
                let (setup, tutorial) =
                    crate::onboarding::load(&self.path, self.config.call.is_some())?;
                return Ok(Reply::json(json::object([
                    ("setup", js(&setup)),
                    ("tutorial", js(&tutorial)),
                ])));
            }
            "onboarding/save" => {
                crate::onboarding::save(
                    &self.path,
                    self.config.call.is_some(),
                    get("stage"),
                    get("status"),
                )?;
                return Ok(Reply::ok());
            }
            "config/details" => {
                let interfaces = self.config.interfaces.iter().map(|interface| {
                    let path = interface
                        .beacon_path
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" ");
                    json::object([
                        ("name", js(&interface.name)),
                        ("description", js(&interface.description)),
                        ("endpoint", js(&interface.endpoint)),
                        (
                            "transport",
                            js(match interface.transport {
                                TransportKind::Tcp => "tcp",
                                TransportKind::Ble => "ble",
                                TransportKind::Serial => "serial",
                            }),
                        ),
                        ("baud", interface.baud.to_string()),
                        ("port", interface.port.to_string()),
                        ("priority", interface.priority.to_string()),
                        ("enabled", interface.enabled.to_string()),
                        (
                            "proxyPort",
                            interface.proxy_port.unwrap_or_default().to_string(),
                        ),
                        (
                            "proxyLan",
                            js(&interface
                                .proxy_lan
                                .map(|ip| ip.to_string())
                                .unwrap_or_default()),
                        ),
                        ("beaconEnabled", interface.beacon_enabled.to_string()),
                        ("beaconPath", js(&path)),
                    ])
                });
                let notifications = crate::station_events::NotificationKind::ALL
                    .into_iter()
                    .map(|kind| {
                        let rule = self.config.notifications.rule(kind);
                        json::object([
                            ("kind", js(kind.key())),
                            ("label", js(kind.label())),
                            ("inApp", rule.in_app.to_string()),
                            ("native", rule.native.to_string()),
                            ("telegram", rule.telegram.to_string()),
                            ("sound", rule.sound.to_string()),
                        ])
                    });
                return Ok(Reply::json(json::object([
                    (
                        "callsign",
                        js(&self
                            .config
                            .call
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_default()),
                    ),
                    ("myname", js(&self.config.myname)),
                    ("locator", js(&self.config.locator)),
                    ("language", js(&self.config.language)),
                    ("checkUpdates", self.config.check_updates.to_string()),
                    ("welcome", self.config.welcome.to_string()),
                    ("goodbye", self.config.goodbye.to_string()),
                    ("remoteCommands", self.config.remote_commands.to_string()),
                    ("beacon", self.config.beacon.to_string()),
                    ("beaconSeconds", self.config.beacon_seconds.to_string()),
                    ("beaconTo", js(&self.config.beacon_to.to_string())),
                    ("digipeat", self.config.digipeat.to_string()),
                    ("t1", self.config.t1.to_string()),
                    ("t3", self.config.t3.to_string()),
                    ("retries", self.config.n2.to_string()),
                    ("paclen", self.config.paclen.to_string()),
                    ("accept", self.config.accept.to_string()),
                    (
                        "ax25Autonegotiation",
                        self.config.ax25_autonegotiation.to_string(),
                    ),
                    ("ax25Modulo128", self.config.ax25_modulo_128.to_string()),
                    ("mailboxEnabled", self.config.mailbox_enabled.to_string()),
                    ("mailBeacon", self.config.mail_beacon.to_string()),
                    (
                        "mailBeaconOnNew",
                        self.config.mail_beacon_on_new.to_string(),
                    ),
                    ("mailBeaconHeader", js(&self.config.mail_beacon_header)),
                    (
                        "mailboxCall",
                        js(&self
                            .config
                            .mailbox_call
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_default()),
                    ),
                    ("yappEnabled", self.config.yapp_enabled.to_string()),
                    ("yappAutoReceive", self.config.yapp_auto_receive.to_string()),
                    ("yappAskLocation", self.config.yapp_ask_location.to_string()),
                    ("yappDownloadDir", js(&self.config.yapp_download_dir)),
                    ("yappMaxFiles", self.config.yapp_max_files.to_string()),
                    ("yappAutoCleanup", self.config.yapp_auto_cleanup.to_string()),
                    ("telegramEnabled", self.config.telegram_enabled.to_string()),
                    ("telegramChatId", js(&self.config.telegram_chat_id)),
                    (
                        "telegramTokenPresent",
                        #[cfg(feature = "station")]
                        self.telegram_token_present().to_string(),
                        #[cfg(not(feature = "station"))]
                        "false".to_owned(),
                    ),
                    ("notifications", json::array(notifications)),
                    ("interfaces", json::array(interfaces)),
                ])));
            }
            "config/check" | "config/save" => {
                // A setup draft may remain open while another operator edits settings.
                if r.fields.contains_key("expected") && get("expected") != self.raw {
                    return Err("Configuration changed. Reopen setup before saving.".into());
                }
                let text = get("text");
                if text.len() > 65536 {
                    return Err("Configuration exceeds 64 KiB".into());
                }
                let mut config = Config::parse(text)?;
                #[cfg(feature = "station")]
                // Native channel settings belong to legacy Terminal profiles.
                // Keep them when the Station form (which has no native column)
                // omits those keys, without activating a desktop integration.
                for kind in NotificationKind::ALL {
                    let key = format!("notification_{}_native=", kind.key());
                    if !text.lines().any(|line| line.trim_start().starts_with(&key)) {
                        config.notifications.rule_mut(kind).native =
                            self.config.notifications.rule(kind).native;
                    }
                }
                #[cfg(not(feature = "station"))]
                {
                    // Preserve inactive service settings from the existing profile.
                    config.telegram_enabled = self.config.telegram_enabled;
                    config.telegram_chat_id = self.config.telegram_chat_id.clone();
                    config.telegram_token_file = self.config.telegram_token_file.clone();
                    for kind in NotificationKind::ALL {
                        config.notifications.rule_mut(kind).telegram =
                            self.config.notifications.rule(kind).telegram;
                    }
                }
                let rebuild = self.configuration_requires_rebuild(&config);
                if r.action == "config/check" {
                    return Ok(Reply::json(json::object([(
                        "requiresDisconnect",
                        (rebuild && self.active()).to_string(),
                    )])));
                }
                if rebuild && self.active() {
                    return Err(
                        "Disconnect terminal and MailBox sessions before saving configuration"
                            .into(),
                    );
                }
                let text = crate::config::encode(&config);
                if !rebuild {
                    storage::backup_existing(&self.path).map_err(|e| e.to_string())?;
                    storage::write_atomic(&self.path, text.as_bytes())
                        .map_err(|e| e.to_string())?;
                    self.automatic.apply_config(&config, self.now());
                    for (interface, settings) in self.interfaces.iter_mut().zip(&config.interfaces)
                    {
                        if interface.config.proxy_port != settings.proxy_port
                            || interface.config.proxy_lan != settings.proxy_lan
                        {
                            interface.proxy = Default::default();
                        }
                        interface.config = settings.clone();
                    }
                    self.engine.accept = config.accept && self.incoming_profile() != 4;
                    self.transfers.max_files = config.yapp_max_files;
                    self.transfers.auto_cleanup = config.yapp_auto_cleanup;
                    if self.config.mail_beacon != config.mail_beacon
                        || self.config.mail_beacon_header != config.mail_beacon_header
                        || self.config.beacon_seconds != config.beacon_seconds
                    {
                        self.mail_beacon_pending.clear();
                        self.mail_beacon_due = self.now() + config.beacon_seconds * 500;
                    }
                    self.config = config;
                    self.raw = text;
                    return Ok(Reply::ok());
                }
                let mut next =
                    Self::from_text(self.path.clone(), text.clone(), Some(self.web_path.clone()))?;
                storage::backup_existing(&self.path).map_err(|e| e.to_string())?;
                storage::write_atomic(&self.path, text.as_bytes()).map_err(|e| e.to_string())?;
                #[cfg(feature = "station")]
                next.set_telegram_sender(self.telegram_sender.clone());
                #[cfg(feature = "station")]
                next.set_mqtt_discovery_sender(self.mqtt_discovery_sender.clone());
                #[cfg(not(feature = "station"))]
                next.set_events(self.event_sender.clone());
                next.update = self.update.clone();
                if next.config.call == self.config.call {
                    next.mail_announcements
                        .preserve_notifications_from(&mut self.mail_announcements);
                }
                *self = next;
            }
            "templates" => {
                return Ok(Reply::json(json::array(
                    self.automatic.templates.text.iter().map(|t| js(t)),
                )));
            }
            "templates/save" => {
                let index = get("index")
                    .parse::<usize>()
                    .map_err(|_| "Invalid template")?;
                if index >= FILES.len() {
                    return Err("Invalid template".into());
                }
                crate::automation::validate(get("text"), index)?;
                let path = self
                    .path
                    .parent()
                    .unwrap()
                    .join("messages")
                    .join(FILES[index]);
                storage::write_atomic(&path, get("text").as_bytes()).map_err(|e| e.to_string())?;
                self.automatic.templates.text[index] = get("text").into();
            }
            "mail/create" => {
                let from = self
                    .config
                    .call
                    .clone()
                    .ok_or("Configure your callsign first")?;
                let kind = match get("kind") {
                    "B" => MessageType::Bulletin,
                    "T" => MessageType::Traffic,
                    _ => MessageType::Personal,
                };
                self.mailbox.add_typed(
                    from,
                    get("to").parse()?,
                    kind,
                    get("subject"),
                    get("body"),
                )?;
            }
            "mail/read" => {
                let id = get("id").parse::<u64>().map_err(|_| "Invalid message ID")?;
                let m = self
                    .mailbox
                    .messages()
                    .iter()
                    .find(|m| m.id == id)
                    .cloned()
                    .ok_or("Message not found")?;
                self.mailbox.mark_read(id)?;
                return Ok(Reply::json(json::object([
                    ("from", js(&m.from.to_string())),
                    ("subject", js(&m.subject)),
                    ("body", js(&m.body)),
                ])));
            }
            "mail/mark" => {
                let id = get("id").parse::<u64>().map_err(|_| "Invalid message ID")?;
                let read = match get("read") {
                    "true" => true,
                    "false" => false,
                    _ => return Err("read must be true or false".into()),
                };
                if !self.mailbox.set_read(id, read)? {
                    return Err("Message not found".into());
                }
            }
            "mail/delete" => {
                let id = get("id").parse::<u64>().map_err(|_| "Invalid message ID")?;
                if !self.mailbox.delete(id)? {
                    return Err("Message not found".into());
                }
            }
            "yapp/send" => {
                if !self.config.yapp_enabled {
                    return Err("Enable YAPP in configuration first".into());
                }
                let ev =
                    self.transfers
                        .start(id()?, get("name"), &r.body, &mut self.engine, now)?;
                self.events(ev, 0, false);
            }
            "yapp/accept" => {
                let ev =
                    self.transfers
                        .answer(id()?, get("accept") == "true", &mut self.engine, now)?;
                self.events(ev, 0, false);
            }
            "yapp/cancel" => {
                let ev = self.transfers.cancel(id()?, &mut self.engine, now)?;
                self.events(ev, 0, false);
            }
            "files/delete" => {
                self.transfers.delete_file(get("name"))?;
            }
            "diagnostics/ax25" => {
                return Ok(Reply::json(json::array(self.diagnostics.iter().rev().map(
                    |(summary, detail)| {
                        json::object([("summary", js(summary)), ("detail", js(detail))])
                    },
                ))));
            }
            "monitor/export" => return Ok(Reply::text(self.monitor.text())),
            "files" => {
                let files = self
                    .transfers
                    .list_files()
                    .into_iter()
                    .map(|(name, size, modified)| {
                        json::object([
                            ("name", js(&name)),
                            ("size", size.to_string()),
                            ("modified", modified.to_string()),
                        ])
                    })
                    .collect::<Vec<_>>();
                return Ok(Reply::json(json::object([
                    ("files", json::array(files)),
                    ("count", self.transfers.list_files().len().to_string()),
                    ("usedBytes", self.transfers.used_bytes().to_string()),
                    ("maxFiles", self.transfers.max_files.to_string()),
                    ("autoCleanup", self.transfers.auto_cleanup.to_string()),
                ])));
            }
            _ => return Err("Unknown command".into()),
        }
        Ok(Reply::ok())
    }
    #[cfg(feature = "station")]
    pub fn mqtt_callsign(&self) -> String {
        self.config
            .call
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| "NOCALL".into())
    }

    #[cfg(feature = "station")]
    pub fn mqtt_messages(
        &self,
        prefix: &str,
        discovery_enabled: bool,
        discovery_topic: &str,
    ) -> Vec<crate::mqtt::Message> {
        let callsign = self.mqtt_callsign();
        let base = format!("{}/{}", prefix.trim_end_matches('/'), callsign);
        let status_topic = format!("{base}/status");
        let tnc_topic = format!("{base}/tnc");
        let mheard_topic = format!("{base}/mheard");
        let device = json::object([
            ("ids", js(&format!("ultimatepr-{callsign}"))),
            ("name", js(&format!("UltimatePR {callsign}"))),
            ("mf", js("UltimatePR")),
            ("mdl", js("Station")),
        ]);
        let discovery = |component: &str,
                         unique: &str,
                         name: &str,
                         topic: &str,
                         template: &str,
                         attributes_template: Option<&str>| {
            let mut fields = vec![
                ("name", js(name)),
                ("uniq_id", js(unique)),
                ("stat_t", js(topic)),
                ("val_tpl", js(template)),
                ("dev", device.clone()),
            ];
            if let Some(attributes_template) = attributes_template {
                fields.push(("json_attributes_topic", js(topic)));
                fields.push(("json_attributes_template", js(attributes_template)));
            }
            crate::mqtt::Message {
                topic: format!(
                    "{}/sensor/ultimatepr-{callsign}/{component}/config",
                    discovery_topic.trim_end_matches('/'),
                ),
                payload: json::object(fields),
                retain: true,
            }
        };
        let mut messages = vec![
            crate::mqtt::Message {
                topic: status_topic.clone(),
                payload: json::object([
                    ("state", js("online")),
                    ("callsign", js(&callsign)),
                    ("uptime", (self.now() / 1000).to_string()),
                ]),
                retain: true,
            },
            crate::mqtt::Message {
                topic: tnc_topic.clone(),
                payload: json::array(self.interfaces.iter().map(|interface| {
                    json::object([
                        ("name", js(&interface.config.name)),
                        ("enabled", interface.config.enabled.to_string()),
                        ("online", interface.transport.is_some().to_string()),
                        ("error", js(&interface.error)),
                    ])
                })),
                retain: true,
            },
            crate::mqtt::Message {
                topic: mheard_topic.clone(),
                payload: json::array(self.heard.entries().iter().map(|entry| {
                    json::object([
                        ("call", js(&entry.source.to_string())),
                        (
                            "interface",
                            js(&self
                                .config
                                .interfaces
                                .get(entry.interface)
                                .map(|interface| interface.name.clone())
                                .unwrap_or_else(|| format!("TNC{}", entry.interface + 1))),
                        ),
                        (
                            "age",
                            entry
                                .age_seconds_at(self.now(), Heard::current_utc())
                                .to_string(),
                        ),
                        ("destination", js(&entry.destination.to_string())),
                        ("via", js(&entry.route())),
                    ])
                })),
                retain: true,
            },
        ];
        if discovery_enabled {
            messages.push(discovery(
                "status",
                &format!("ultimatepr-{callsign}-status"),
                &format!("{callsign} status"),
                &status_topic,
                "{{ value_json.state }}",
                None,
            ));
            messages.push(discovery(
                "tnc",
                &format!("ultimatepr-{callsign}-tnc"),
                &format!("{callsign} TNC"),
                &tnc_topic,
                "{{ value_json | length }}",
                Some("{\"interfaces\": {{ value_json | tojson }}}"),
            ));
            messages.push(discovery(
                "mheard",
                &format!("ultimatepr-{callsign}-mheard"),
                &format!("{callsign} MHeard"),
                &mheard_topic,
                "{{ value_json | length }}",
                Some("{\"stations\": {{ value_json | tojson }}}"),
            ));
        }
        messages
    }

    pub(crate) fn activity(&self) -> impl Eq + use<> {
        let sessions = self
            .engine
            .sessions
            .each_ref()
            .map(|s| s.as_ref().map(|s| (s.state, s.tx_acked, s.buffered())));
        let mut writes = [None; 10];
        for (slot, interface) in writes.iter_mut().zip(&self.interfaces) {
            *slot = interface.transport.as_ref().map(Transport::written_frames);
        }
        (self.rx, self.tx, sessions, writes)
    }

    #[cfg(test)]
    pub fn snapshot(&self) -> String {
        self.snapshot_at(0)
    }

    pub(crate) fn snapshot_at(&self, revision: u64) -> String {
        let sessions = json::array((0..SESSIONS).map(|id| {
            let s = &self.engine.sessions[id];
            json::object([
                ("id", id.to_string()),
                (
                    "call",
                    js(&s.as_ref().map(|s| s.remote.to_string()).unwrap_or_default()),
                ),
                (
                    "state",
                    js(&s
                        .as_ref()
                        .map(|s| format!("{:?}", s.state))
                        .unwrap_or("Idle".into())),
                ),
                (
                    "interface",
                    s.as_ref()
                        .map_or("null".into(), |s| s.interface.to_string()),
                ),
                (
                    "incoming",
                    s.as_ref()
                        .is_some_and(|session| session.incoming)
                        .to_string(),
                ),
                ("txAcked", s.as_ref().map_or(0, |s| s.tx_acked).to_string()),
                ("queued", s.as_ref().map_or(0, |s| s.buffered()).to_string()),
                (
                    "history",
                    self.histories[id].json(
                        s.as_ref()
                            .map(|session| (session.tx_acked, session.tx_written)),
                    ),
                ),
                ("transfer", self.transfers.snapshot(id)),
            ])
        }));
        json::object([
            (
                "callsign",
                js(&self
                    .config
                    .call
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()),
            ),
            ("operator", js(&self.config.myname)),
            ("uptime", (self.now() / 1000).to_string()),
            ("revision", revision.to_string()),
            ("rx", self.rx.to_string()),
            ("tx", self.tx.to_string()),
            ("stopping", self.stopping.to_string()),
            ("update", self.update.snapshot(self.config.check_updates)),
            ("sessions", sessions),
            (
                "interfaces",
                json::array(self.interfaces.iter().enumerate().map(|(id, i)| {
                    json::object([
                        ("id", id.to_string()),
                        ("name", js(&i.config.name)),
                        ("description", js(&i.config.description)),
                        ("endpoint", js(&i.config.endpoint)),
                        ("enabled", i.config.enabled.to_string()),
                        ("online", i.transport.is_some().to_string()),
                        (
                            "queuedFrames",
                            i.transport
                                .as_ref()
                                .map_or(0, Transport::queued_frames)
                                .to_string(),
                        ),
                        (
                            "writtenFrames",
                            i.transport
                                .as_ref()
                                .map_or(0, Transport::written_frames)
                                .to_string(),
                        ),
                        (
                            "invalidFrames",
                            i.transport
                                .as_ref()
                                .map_or(0, Transport::invalid_frames)
                                .to_string(),
                        ),
                        (
                            "proxyPort",
                            i.config.proxy_port.unwrap_or_default().to_string(),
                        ),
                        ("proxyClients", i.proxy.clients().to_string()),
                        ("error", js(i.proxy.error.as_deref().unwrap_or(&i.error))),
                    ])
                })),
            ),
            ("monitor", self.monitor.json(None)),
            (
                "notificationSounds",
                json::array(self.notification_sounds.iter().map(|(id, count)| {
                    json::object([("id", id.to_string()), ("count", count.to_string())])
                })),
            ),
            (
                "notifications",
                json::array(self.notifications.iter().map(|notification| {
                    json::object([
                        ("id", notification.id.to_string()),
                        ("time", notification.time.to_string()),
                        ("kind", js(notification.kind.key())),
                        ("title", js(&notification.title)),
                        ("body", js(&notification.body)),
                        ("sound", notification.sound.to_string()),
                    ])
                })),
            ),
            (
                "heard",
                json::array(self.heard.entries().iter().map(|e| {
                    json::object([
                        ("call", js(&e.source.to_string())),
                        ("interface", e.interface.to_string()),
                        ("frames", e.frames.to_string()),
                        (
                            "age",
                            e.age_seconds_at(self.now(), Heard::current_utc())
                                .to_string(),
                        ),
                        ("destination", js(&e.destination.to_string())),
                        ("via", js(&e.route())),
                        ("port", e.port.to_string()),
                        ("utc", js(&e.utc())),
                        ("last_frame", js(&e.last_frame)),
                    ])
                })),
            ),
            (
                "mail",
                json::array(self.mailbox.messages().iter().rev().map(|m| {
                    json::object([
                        ("id", m.id.to_string()),
                        ("from", js(&m.from.to_string())),
                        ("to", js(&m.to.to_string())),
                        ("subject", js(&m.subject)),
                        ("body", js(&m.body)),
                        ("kind", js(m.message_type.code())),
                        ("read", m.read.to_string()),
                        ("time", m.timestamp.to_string()),
                    ])
                })),
            ),
            ("locator", js(&self.config.locator)),
            (
                "mailAnnouncements",
                self.mail_announcements.snapshot(self.now()),
            ),
            ("mailboxEnabled", self.config.mailbox_enabled.to_string()),
            (
                "mailboxSessions",
                self.mailbox_engine
                    .as_ref()
                    .map_or(0, |e| e.sessions.iter().flatten().count())
                    .to_string(),
            ),
            ("yappEnabled", self.config.yapp_enabled.to_string()),
        ])
    }
}

#[cfg(test)]
mod configuration_tests {
    use super::*;

    #[cfg(feature = "station")]
    #[test]
    fn server_delivers_telegram_and_browser_sound_without_a_native_host() {
        let root = crate::test_temp_dir("server-service-boundary");
        fs::create_dir_all(&root).unwrap();
        let text = "callsign=TEST-1\ntelegram_enabled=true\ntelegram_chat_id=12345\nnotification_outgoing_connection_in_app=false\nnotification_outgoing_connection_sound=2\nnotification_outgoing_connection_telegram=true\n";
        let mut station = Station::from_text(root.join("station.conf"), text.into(), None).unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(8);
        station.set_telegram_sender(Some(sender));
        station.notify(NotificationKind::OutgoingConnection, "Connected", "PEER");
        assert!(matches!(
            receiver.try_recv(),
            Ok(telegram::Command::Send(_))
        ));
        assert!(station.notifications.is_empty());
        assert_eq!(station.notification_sounds.len(), 1);
        assert_eq!(station.notification_sounds[0].1, 2);
        assert!(station.command(request("desktop/autostart", "")).is_err());
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(feature = "station")]
    #[test]
    fn persisted_mail_is_not_reannounced_when_server_starts() {
        let root = crate::test_temp_dir("server-existing-mail");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("station.conf");
        let mut mailbox = Store::open(&path).unwrap();
        mailbox
            .add(
                "PEER-1".parse().unwrap(),
                "TEST-1".parse().unwrap(),
                "Old mail",
                "Existing message",
            )
            .unwrap();
        drop(mailbox);
        let text = "callsign=TEST-1\nmailbox_enabled=true\nmailbox_callsign=TEST-2\ntelegram_enabled=true\ntelegram_chat_id=12345\nnotification_mailbox_telegram=true\n";
        let mut station = Station::from_text(path, text.into(), None).unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(8);
        station.set_telegram_sender(Some(sender));
        station.notify_mail();
        assert!(receiver.try_recv().is_err());
        station
            .mailbox
            .add(
                "PEER-1".parse().unwrap(),
                "TEST-1".parse().unwrap(),
                "New mail",
                "New message",
            )
            .unwrap();
        station.notify_mail();
        assert!(matches!(
            receiver.try_recv(),
            Ok(telegram::Command::Send(_))
        ));
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(feature = "station"))]
    #[test]
    fn removed_services_have_no_api_and_form_save_preserves_legacy_secrets() {
        let root = crate::test_temp_dir("terminal-service-boundary");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("station.conf");
        let text = "callsign=TEST-1\ntelegram_enabled=true\ntelegram_chat_id=12345\nnotification_outgoing_connection_telegram=true\n";
        let mut station = Station::from_text(path, text.into(), None).unwrap();
        fs::write(root.join("telegram.bot-token"), "private-existing-token").unwrap();
        fs::write(root.join("mqtt.password"), "private-existing-password").unwrap();
        for action in [
            "telegram/status",
            "mqtt/password",
            "mqtt/discovery",
            "update/status",
            "update/upload",
            "update/install",
            "web/save",
        ] {
            assert!(station.command(request(action, "")).is_err(), "{action}");
        }
        station
            .command(request("config/save", "callsign=TEST-1\nmyname=Updated\n"))
            .unwrap();
        assert!(station.config.telegram_enabled);
        assert_eq!(station.config.telegram_chat_id, "12345");
        assert!(station.config.notifications.outgoing_connection.telegram);
        assert_eq!(
            fs::read_to_string(root.join("telegram.bot-token")).unwrap(),
            "private-existing-token"
        );
        assert_eq!(
            fs::read_to_string(root.join("mqtt.password")).unwrap(),
            "private-existing-password"
        );
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    fn request(action: &str, text: &str) -> Request {
        Request {
            action: action.into(),
            fields: HashMap::from([("text".into(), text.into())]),
            body: vec![],
        }
    }

    #[test]
    fn setup_checks_stale_drafts_and_keeps_completion_after_config_save() {
        let root = crate::test_temp_dir("setup-command");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("station.conf");
        let original = "check_updates=false\n";
        fs::write(&path, original).unwrap();
        let mut station = Station::from_text(path.clone(), original.into(), None).unwrap();
        let status = station.command(request("onboarding/status", "")).unwrap();
        assert!(String::from_utf8(status.body).unwrap().contains("pending"));
        let updated = "callsign=TEST-1\ncheck_updates=false\ninterface_SETUP=127.0.0.1:8001,0,0,false,\nbeacon_enabled=false\ndigipeat_enabled=false\n";
        let mut save = request("config/save", updated);
        save.fields.insert("expected".into(), "stale".into());
        assert!(station.command(save).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        let mut save = request("config/save", updated);
        save.fields.insert("expected".into(), original.into());
        station.command(save).unwrap();
        assert!(station.config.interfaces.iter().all(|i| !i.enabled));
        assert!(!station.config.beacon);
        assert!(!station.config.digipeat);
        assert_eq!(crate::onboarding::load(&path, true).unwrap().1, "pending");
        let mut complete = request("onboarding/save", "");
        complete.fields.insert("stage".into(), "setup".into());
        complete.fields.insert("status".into(), "completed".into());
        station.command(complete).unwrap();
        assert_eq!(crate::onboarding::load(&path, true).unwrap().0, "completed");
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(feature = "station"))]
    #[test]
    fn autostart_requests_are_desktop_only_and_use_native_host_reply() {
        let root = crate::test_temp_dir("autostart-runtime-boundary");
        fs::create_dir_all(&root).unwrap();
        let mut station =
            Station::from_text(root.join("station.conf"), "callsign=TEST-1\n".into(), None)
                .unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(8);
        station.set_events(Some(sender));
        let invalid = Request {
            action: "desktop/autostart".into(),
            fields: HashMap::from([("enabled".into(), "yes".into())]),
            body: vec![],
        };
        assert!(
            station
                .command(invalid)
                .err()
                .unwrap()
                .contains("Invalid autostart")
        );
        let host = std::thread::spawn(move || {
            for expected in [None, Some(true)] {
                match receiver.recv_timeout(Duration::from_secs(2)).unwrap() {
                    StationEvent::Autostart { enabled, reply } => {
                        assert_eq!(enabled, expected);
                        reply.send(Ok(enabled.unwrap_or(false))).unwrap();
                    }
                    _ => panic!("Expected native preferences request"),
                }
            }
        });
        let reply = station.command(request("desktop/autostart", "")).unwrap();
        assert_eq!(
            String::from_utf8(reply.body).unwrap(),
            "{\"enabled\":false,\"available\":true}"
        );
        let reply = station
            .command(Request {
                action: "desktop/autostart".into(),
                fields: HashMap::from([("enabled".into(), "true".into())]),
                body: vec![],
            })
            .unwrap();
        assert_eq!(
            String::from_utf8(reply.body).unwrap(),
            "{\"enabled\":true,\"available\":true}"
        );
        host.join().unwrap();
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(feature = "station"))]
    #[test]
    fn notification_sound_is_independent_bounded_and_not_duplicated_on_desktop() {
        let root = crate::test_temp_dir("station-independent-sound");
        fs::create_dir_all(&root).unwrap();
        let mut station =
            Station::from_text(root.join("station.conf"), "callsign=TEST-1\n".into(), None)
                .unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(8);
        station.event_sender = Some(sender);
        for (in_app, native) in [(false, false), (true, false), (false, true), (true, true)] {
            station.notifications.clear();
            station.notification_sounds.clear();
            let rule = &mut station.config.notifications.outgoing_connection;
            rule.in_app = in_app;
            rule.native = native;
            rule.telegram = false;
            rule.sound = 2;
            station.notify(NotificationKind::OutgoingConnection, "Connected", "PEER");
            assert_eq!(station.notifications.len(), usize::from(in_app));
            assert_eq!(station.notification_sounds.len(), 1);
            assert_eq!(station.notification_sounds[0].1, 2);
            let events: Vec<_> = receiver.try_iter().collect();
            assert_eq!(events.len(), 1);
            match &events[0] {
                StationEvent::Notification(n) => {
                    assert!(native);
                    assert_eq!(n.sound, 2);
                }
                StationEvent::Sound(count) => {
                    assert!(!native);
                    assert_eq!(*count, 2);
                }
                StationEvent::Autostart { .. } => panic!("Unexpected preferences request"),
            }
        }
        station.event_sender = None;
        station.notifications.clear();
        let rule = &mut station.config.notifications.outgoing_connection;
        rule.in_app = false;
        rule.native = false;
        rule.sound = 0;
        let before = station.notification_sounds.len();
        station.notify(NotificationKind::OutgoingConnection, "Silent", "");
        assert_eq!(station.notification_sounds.len(), before);
        station.config.notifications.outgoing_connection.sound = 1;
        for _ in 0..150 {
            station.notify(NotificationKind::OutgoingConnection, "Connected", "PEER");
        }
        assert_eq!(station.notification_sounds.len(), 100);
        assert!(station.notifications.is_empty());
        assert!(
            station
                .snapshot()
                .contains("\"notificationSounds\":[{\"id\":")
        );
        station.config.notifications.yapp.sound = 3;
        let last = *station.notification_sounds.back().unwrap();
        station.notify(NotificationKind::Yapp, "Disabled module", "");
        assert_eq!(*station.notification_sounds.back().unwrap(), last);
        station.stopping = true;
        station.notify(NotificationKind::OutgoingConnection, "Stopping", "");
        assert_eq!(*station.notification_sounds.back().unwrap(), last);
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn diagnostics_preserve_partial_terminal_line_and_operator_notices() {
        let root = crate::test_temp_dir("diagnostic-split");
        fs::create_dir_all(&root).unwrap();
        let mut station =
            Station::from_text(root.join("station.conf"), "callsign=SP5ME\n".into(), None).unwrap();
        station.histories[0].data(b"AX.25: ");
        for i in 0..101 {
            station.events(
                vec![Event::Diagnostic(
                    0,
                    format!("Reset {i}"),
                    "DecodeError".into(),
                )],
                0,
                false,
            );
        }
        station.histories[0].data(b"Protocol\r");
        station.events(vec![Event::Notice(0, "Operator notice".into())], 0, false);
        let history = station.histories[0].text();
        assert!(history.contains("AX.25: Protocol") && history.contains("Operator notice"));
        assert!(!history.contains("Reset") && !history.contains("DecodeError"));
        let reply = station.command(request("diagnostics/ax25", "")).unwrap();
        let log = String::from_utf8(reply.body).unwrap();
        assert!(
            log.contains("Reset 100") && !log.contains("Reset 0") && log.contains("DecodeError")
        );
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ping_correlates_only_final_responses_within_deadline() {
        let local: Call = "LOCAL".parse().unwrap();
        let remote: Call = "PEER-2".parse().unwrap();
        let mut ping = Ping {
            repeat_path: None,
            remote: remote.clone(),
            nonce: *b"12345678",
            started: 500,
            reply: None,
        };
        let mut station = Engine::new(local.clone());
        let mut peer = Engine::new(remote.clone());
        let request = station.test_frame(1, &remote, &[], &ping.nonce).unwrap();
        assert_eq!((request.control, request.pid), (0xf3, None));
        let events = peer.receive_raw_on(&request.encode(), 100, 0);
        let mut reply = events
            .into_iter()
            .find_map(|e| match e {
                Event::TransmitOn(0, frame) => Some(frame),
                _ => None,
            })
            .unwrap();
        assert_eq!(reply.info, ping.nonce);
        let valid = reply.clone();
        reply.control = 0xe3;
        ping.observe(&reply, &local, 600);
        reply = valid.clone();
        reply.source = "PEER-3".parse().unwrap();
        ping.observe(&reply, &local, 600);
        reply = valid.clone();
        reply.info[0] ^= 1;
        ping.observe(&reply, &local, 600);
        reply = valid.clone();
        reply.path.push(("DIGI".parse().unwrap(), false));
        ping.observe(&reply, &local, 600);
        assert!(ping.reply.is_none());
        ping.observe(&valid, &local, 725);
        ping.observe(&valid, &local, 750);
        assert_eq!(ping.reply, Some((225, true)));
        ping.reply = None;
        ping.started = 1000;
        ping.observe(&valid, &local, 1000 + PING_TIMEOUT_MS);
        assert!(ping.reply.is_none());
        assert!(!ping.pending(1000 + PING_TIMEOUT_MS));
        ping.started = 20_000;
        reply = valid;
        reply.info.clear();
        ping.observe(&reply, &local, 20_001);
        assert_eq!(ping.reply, Some((1, false)));
        assert!(
            station
                .sessions
                .iter()
                .chain(&peer.sessions)
                .all(Option::is_none)
        );
    }

    #[test]
    fn proxy_monitor_marks_each_direction_once() {
        use std::{
            io::Write,
            net::{TcpListener, TcpStream},
        };
        let root = crate::test_temp_dir("proxy-monitor");
        fs::create_dir_all(&root).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let mut station = Station::from_text(
            root.join("station.conf"),
            format!("callsign=TEST-1\ninterface_A={addr},0,0,true,Test\n"),
            None,
        )
        .unwrap();
        station.statistics.set_enabled(true);
        station.interfaces[0].config.proxy_port = Some(0);
        station.interfaces[0].transport = Some(Transport::connect(&addr).unwrap());
        let (mut radio, _) = listener.accept().unwrap();
        station.tick();
        let address = station.interfaces[0].proxy.address();
        let mut client = TcpStream::connect(address).unwrap();
        let _other = TcpStream::connect(address).unwrap();
        station.tick();
        station.tick();
        assert_eq!(station.interfaces[0].proxy.clients(), 2);
        let wire = [
            0xc0, 0, 0x86, 0xa2, 0x40, 0x40, 0x40, 0x40, 0xe0, 0x9c, 0x60, 0x86, 0x82, 0x98, 0x98,
            0x63, 3, 0xf0, 65, 0xc0,
        ];
        client.write_all(&[0xc0, 1, 30, 0xc0]).unwrap();
        client.write_all(&wire).unwrap();
        radio.write_all(&wire).unwrap();
        for _ in 0..100 {
            station.tick();
            if station.tx == 1 && station.rx == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!((station.tx, station.rx), (1, 1));
        assert_eq!(
            station
                .monitor
                .text()
                .matches("PROXY [A] N0CALL-1 > CQ")
                .count(),
            2
        );
        let json = station.monitor.json(None);
        for kind in ["tx", "rx"] {
            assert!(json.contains(&format!(r#""kind":"{kind}""#)));
        }
        assert!(
            station
                .statistics
                .snapshot()
                .contains(r#""name":"A","rx":1,"tx":1"#)
        );
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reconnect_reopens_only_selected_tnc() {
        let root = crate::test_temp_dir("reconnect");
        fs::create_dir_all(&root).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let text = format!(
            "callsign=TEST-1\ninterface_A={addr},0,0,true,First\ninterface_B={addr},0,0,true,Second\ninterface_C={addr},0,0,false,Third\n"
        );
        let mut station = Station::from_text(root.join("station.conf"), text, None).unwrap();
        let mut peers = Vec::new();
        for i in &mut station.interfaces[..2] {
            i.transport = Some(Transport::connect(&addr).unwrap());
            peers.push(listener.accept().unwrap().0);
        }
        let reconnect = |id: &str, name: &str| {
            let mut r = request("reconnect", "");
            r.fields.insert("interface".into(), id.into());
            r.fields.insert("name".into(), name.into());
            r
        };
        for (id, name) in [("0", "B"), ("2", "C"), ("9", "A")] {
            assert!(station.command(reconnect(id, name)).is_err());
        }
        assert!(station.interfaces[0].transport.is_some());
        station.command(reconnect("0", "A")).unwrap();
        assert!(station.interfaces[0].transport.is_none());
        assert!(station.interfaces[1].transport.is_some());
        station.command(reconnect("0", "A")).unwrap();
        for _ in 0..200 {
            station.tick();
            if station.interfaces[0].transport.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(station.interfaces[0].transport.is_some());
        listener.set_nonblocking(true).unwrap();
        assert!(listener.accept().is_ok());
        peers[1].set_nonblocking(true).unwrap();
        assert_eq!(
            peers[1].peek(&mut [0]).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn live_preferences_preserve_session_transport_and_station_state() {
        let root = crate::test_temp_dir("station-live-settings");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("station.conf");
        let text = "callsign=TEST-1\ninterface_VHF=127.0.0.1:8001,0,0,true,Radio\nax25_autonegotiation=false\nax25_modulo_128=false\n";
        let mut station = Station::from_text(path.clone(), text.into(), None).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        station.interfaces[0].transport =
            Some(Transport::connect(&listener.local_addr().unwrap().to_string()).unwrap());
        let (_peer, _) = listener.accept().unwrap();
        let (_, events) = station
            .engine
            .connect_selected_on(0, "TEST-2".parse().unwrap(), vec![], 0, 0)
            .unwrap();
        let sabm = events
            .into_iter()
            .find_map(|event| match event {
                Event::TransmitOn(_, frame) | Event::Transmit(frame) => Some(frame),
                _ => None,
            })
            .unwrap();
        let mut peer = Engine::new("TEST-2".parse().unwrap());
        let ua = peer
            .receive(sabm, 1)
            .into_iter()
            .find_map(|event| match event {
                Event::Transmit(frame) | Event::TransmitOn(_, frame) => Some(frame),
                _ => None,
            })
            .unwrap();
        station.engine.receive(ua, 2);
        assert_eq!(
            station.engine.sessions[0].as_ref().unwrap().state,
            State::Connected
        );
        let started = station.start;
        station.rx = 17;
        station.tx = 23;
        let mut next = Config::parse(text).unwrap();
        next.notifications.terminal_message.in_app = false;
        next.notifications.mheard_new_station.in_app = true;
        next.myname = "Operator".into();
        next.beacon_seconds = 1200;
        next.interfaces[0].description = "New description".into();
        next.interfaces[0].priority = 9;
        next.yapp_max_files = 15;
        let updated = crate::config::encode(&next);
        let impact = station.command(request("config/check", &updated)).unwrap();
        assert!(
            String::from_utf8(impact.body)
                .unwrap()
                .contains("\"requiresDisconnect\":false")
        );
        station.command(request("config/save", &updated)).unwrap();
        assert_eq!(
            station.engine.sessions[0].as_ref().unwrap().state,
            State::Connected
        );
        assert!(station.interfaces[0].transport.is_some());
        assert_eq!(station.start, started);
        assert_eq!((station.rx, station.tx), (17, 23));
        assert_eq!(station.transfers.max_files, 15);
        assert_eq!(station.config.myname, "Operator");
        assert!(!station.config.notifications.terminal_message.in_app);
        assert!(station.config.notifications.mheard_new_station.in_app);
        assert!(
            !station
                .notifications
                .iter()
                .any(|n| n.kind == NotificationKind::MheardNewStation)
        );
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .contains("myname=Operator")
        );
        next.call = Some("OTHER-1".parse().unwrap());
        let structural = crate::config::encode(&next);
        assert!(
            station
                .command(request("config/save", &structural))
                .is_err()
        );
        assert_eq!(station.engine.local.to_string(), "TEST-1");
        assert_eq!(fs::read_to_string(&path).unwrap(), updated);
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn retired_module_has_no_runtime_api_and_keeps_existing_files() {
        let root = crate::test_temp_dir("station-retired-module");
        fs::create_dir_all(root.join("wl2k")).unwrap();
        let legacy_data = root.join("wl2k/preserved.dat");
        let legacy_secret = root.join("wl2k.password");
        fs::write(&legacy_data, b"existing mail").unwrap();
        fs::write(&legacy_secret, b"existing secret").unwrap();
        let path = root.join("station.conf");
        let text = "callsign=TEST-1\nmailbox_enabled=true\nmailbox_callsign=TEST-2\nwl2k_enabled=true\nwl2k_gateway=RMS-1\nnotification_winlink_in-app=true\n";
        fs::write(&path, text).unwrap();
        let mut station = Station::from_text(path.clone(), text.into(), None).unwrap();
        assert!(station.mailbox_engine.is_some());
        for action in [
            "wl2k/sync",
            "wl2k/create",
            "wl2k/read",
            "wl2k/file",
            "wl2k/password",
            "wl2k/p2p/start",
            "wl2k/grib",
            "wl2k/disconnect",
            "wl2k/attachment",
            "wl2k/mark",
            "wl2k/queue",
        ] {
            assert!(station.command(request(action, "")).is_err(), "{action}");
        }
        station.command(request("config/save", text)).unwrap();
        let details =
            String::from_utf8(station.command(request("config/details", "")).unwrap().body)
                .unwrap();
        for body in [details, station.snapshot()] {
            assert!(!body.contains("wl2k"));
            assert!(!body.contains("winlink"));
            assert!(!body.contains("p2p"));
        }
        let saved = fs::read_to_string(&path).unwrap();
        assert!(!saved.contains("wl2k"));
        assert!(!saved.contains("winlink"));
        assert!(station.mailbox_engine.is_some());
        assert_eq!(fs::read(&legacy_data).unwrap(), b"existing mail");
        assert_eq!(fs::read(&legacy_secret).unwrap(), b"existing secret");
        assert!(!root.join("wl2k/messages").exists());
        assert!(!root.join("wl2k/attachments").exists());
        assert_eq!(fs::read_to_string(root.join("station.bak")).unwrap(), text);
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod tcp_audit {
    use super::*;
    use std::{
        io::Write,
        net::{Shutdown, TcpListener},
        time::Duration,
    };

    #[test]
    fn idle_tcp_is_not_eof_and_peer_fin_ends_the_session() {
        let root = crate::test_temp_dir("fin");
        fs::create_dir_all(&root).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let mut s = Station::from_text(
            root.join("station.conf"),
            format!("callsign=A\nwelcome_enabled=false\ninterface_A={addr},0,0,true,Test\n"),
            None,
        )
        .unwrap();
        s.interfaces[0].transport = Some(Transport::connect(&addr).unwrap());
        let (mut peer, _) = listener.accept().unwrap();
        // KISS port 0, SABM(P) B -> A via D*.
        peer.write_all(&[
            192, 0, 130, 64, 64, 64, 64, 64, 224, 132, 64, 64, 64, 64, 64, 96, 136, 64, 64, 64, 64,
            64, 225, 63, 192,
        ])
        .unwrap();
        for _ in 0..100 {
            s.tick();
            if s.engine.sessions.iter().any(Option::is_some) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        for _ in 0..5 {
            s.tick();
        }
        assert!(s.engine.sessions.iter().any(Option::is_some));
        peer.shutdown(Shutdown::Write).unwrap();
        for _ in 0..100 {
            s.tick();
            if s.interfaces[0].transport.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.interfaces[0].transport.is_none());
        assert!(
            s.diagnostics
                .iter()
                .any(|(summary, detail)| summary.contains("UnexpectedEof")
                    && detail.contains("KISS written"))
        );
        assert!(s.engine.sessions.iter().all(Option::is_none));
        assert_eq!(
            s.interfaces[0].error,
            std::io::Error::from(std::io::ErrorKind::UnexpectedEof).to_string()
        );
        drop(s);
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod mail_beacon_tests {
    use super::*;
    use std::{io::Read, net::TcpListener};

    #[test]
    fn unread_mail_is_sent_as_ui_to_mail_on_enabled_route() {
        let root = crate::test_temp_dir("mail-beacon");
        fs::create_dir_all(&root).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = listener.local_addr().unwrap().to_string();
        let mut station=Station::from_text(root.join("station.conf"),
            format!("callsign=LOCAL-1\nmailbox_enabled=true\nmailbox_callsign=BBS-8\nmail_beacon=true\ninterface_A={endpoint},0,0,true,Test\n"),
            None).unwrap();
        station.interfaces[0].transport = Some(Transport::connect(&endpoint).unwrap());
        let (mut tnc, _) = listener.accept().unwrap();
        tnc.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let from: Call = "PEER".parse().unwrap();
        let id = station
            .mailbox
            .add(from.clone(), "ALPHA".parse().unwrap(), "subject", "body")
            .unwrap();
        station
            .mailbox
            .add(from, "BRAVO-1".parse().unwrap(), "subject", "body")
            .unwrap();
        station.mailbox.mark_read(id).unwrap();
        station.send_mail_beacon(0, false);
        assert_eq!(
            station.interfaces[0]
                .transport
                .as_ref()
                .unwrap()
                .queued_frames(),
            0
        );
        station.send_mail_beacon(300_000, false);
        station.interfaces[0]
            .transport
            .as_mut()
            .unwrap()
            .poll()
            .unwrap();
        let mut wire = [0; 512];
        let mut frames = vec![];
        let mut decoder = upr_engine::kiss::Decoder::new(upr_engine::kiss::Direction::ToTnc);
        while frames.is_empty() {
            let count = tnc.read(&mut wire).unwrap();
            assert!(count > 0);
            decoder.feed(&wire[..count], |f| frames.push(f.unwrap()));
        }
        assert_eq!(frames.len(), 1);
        let upr_engine::kiss::Command::Data(bytes) = &frames[0].command else {
            panic!("expected data")
        };
        let frame = Frame::decode(bytes).unwrap();
        assert_eq!(
            (
                frame.source.to_string(),
                frame.destination.to_string(),
                frame.control,
                frame.pid
            ),
            ("BBS-8".into(), "MAIL".into(), 0x03, Some(0xf0))
        );
        assert_eq!(frame.info, b"Mail For: BRAVO-1");
        drop(station);
        fs::remove_dir_all(root).unwrap();
    }
}
