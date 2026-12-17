// SPDX-License-Identifier: GPL-3.0-only
//! Common operator loop. The UI can disappear without taking down the TNC.
#![forbid(unsafe_code)]
mod http;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use upr_engine::{
    ax25::{Address, Codec, Modulo},
    link::{Config, Event, Interface, Port, State},
};
use upr_tnc::{
    Endpoint, Manager, Notice,
    services::{Beacon, Heard},
};

const RADIO: Interface = Interface(1);
type Response<T> = Result<T, u16>;
fn address(s: &str) -> Response<Address> {
    let (call, id) = s.split_once('-').unwrap_or((s, "0"));
    if !id.bytes().all(|b| b.is_ascii_digit()) || id.len() > 2 {
        return Err(400);
    }
    Address::new(&call.to_ascii_uppercase(), id.parse().map_err(|_| 400u16)?).map_err(|_| 400)
}
fn label(a: Address) -> String {
    if a.ssid == 0 {
        a.call().to_string()
    } else {
        format!("{}-{}", a.call(), a.ssid)
    }
}
fn field<'a>(v: &'a Value, k: &str) -> Response<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && !s.contains('\0'))
        .ok_or(400)
}
struct Radio {
    local: Address,
    port: Port,
    manager: Manager,
    status: &'static str,
    settings: Value,
    heard: Heard,
    beacon: Option<Beacon>,
}
impl Radio {
    fn configure(input: &Value) -> Response<Self> {
        let local = address(field(input, "call")?)?;
        let port = Port(input["port"].as_u64().filter(|v| *v <= 15).ok_or(400u16)? as u8);
        let kind = field(input, "kind")?;
        let path = field(input, "endpoint")?;
        if path.len() > 1024 || path.chars().any(char::is_control) {
            return Err(400);
        }
        let baud = input["baud"].as_u64().unwrap_or(9600);
        let endpoint = match kind {
            "tcp"
                if path.rsplit_once(':').is_some_and(|(host, port)| {
                    !host.is_empty() && port.parse::<u16>().is_ok_and(|n| n > 0)
                }) =>
            {
                Endpoint::Tcp(path.into())
            }
            "serial"
                if matches!(
                    baud,
                    1200 | 2400 | 4800 | 9600 | 19200 | 38400 | 57600 | 115200
                ) =>
            {
                Endpoint::Serial(path.into(), baud as u32)
            }
            "ble" if std::path::Path::new(path).is_absolute() => Endpoint::Ble(path.into()),
            _ => return Err(400),
        };
        let mut manager = Manager::new(local);
        manager
            .add(RADIO, endpoint, &[port], Config::default())
            .map_err(|_| 400u16)?;
        let settings =
            json!({"call":label(local),"port":port.0,"kind":kind,"endpoint":path,"baud":baud});
        Ok(Self {
            local,
            port,
            manager,
            status: "connecting",
            settings,
            heard: Heard::default(),
            beacon: None,
        })
    }
}
#[derive(Default)]
struct Console {
    radio: Option<Radio>,
    log: VecDeque<Value>,
    seq: u64,
}
impl Console {
    fn record(&mut self, kind: &str, remote: &str, text: &str) {
        self.seq = self.seq.wrapping_add(1);
        if self.log.len() >= 256 {
            self.log.pop_front();
        }
        self.log.push_back(json!({"seq":self.seq,"kind":kind,"remote":remote,"text":text.chars().take(2048).collect::<String>()}));
    }
    fn events(&mut self, now: u64, batch: Vec<Notice>) {
        for notice in batch {
            let Some(r) = &mut self.radio else { return };
            match notice {
                Notice::Online(..) => {
                    r.status = "online";
                    self.record("notice", "", "TNC ↑")
                }
                Notice::Lost(_, reason) => {
                    let changed = r.status != "lost";
                    r.status = "lost";
                    r.beacon = None;
                    if changed {
                        self.record("error", "", &format!("TNC {reason:?}"))
                    }
                }
                Notice::Invalid(_, err) => self.record("error", "", &format!("KISS {err:?}")),
                Notice::Rx(route, bytes) => {
                    r.heard.observe(route, r.local, now, &bytes);
                    self.monitor(false, &bytes)
                }
                Notice::Link(event) => match event {
                    Event::Tx(_, bytes) => self.monitor(true, &bytes),
                    Event::Data(id, pid, bytes) => {
                        let name = r
                            .manager
                            .engine()
                            .peers()
                            .find(|(sid, _, _, _)| *sid == id)
                            .map(|(_, _, peer, _)| label(peer))
                            .unwrap_or_default();
                        self.record("message", &name, &payload(pid, &bytes));
                    }
                    Event::Ui(_, source, pid, bytes) => {
                        self.record("ui", &label(source), &payload(pid, &bytes))
                    }
                    Event::Fault(_, _, err) => self.record("error", "", &format!("{err:?}")),
                    other => self.record("notice", "", &format!("{other:?}")),
                },
            }
        }
    }
    fn monitor(&mut self, tx: bool, bytes: &[u8]) {
        let (source, destination) = Codec::addresses(bytes)
            .map(|(d, s)| (label(s), label(d)))
            .unwrap_or_default();
        let preview = &bytes[..bytes.len().min(64)];
        self.record(
            if tx { "tx" } else { "rx" },
            if tx { &destination } else { &source },
            &format!("{source} → {destination} [{}] {preview:02X?}", bytes.len()),
        );
    }
    fn state(&self, product: &str, now: u64) -> Value {
        let mut value = json!({"product":product,"log":self.log,"status":"off","call":"","endpoint":"","kind":"tcp","port":0,"baud":9600,"heard":[],"sessions":[]});
        if let Some(r) = &self.radio {
            for (key, v) in r.settings.as_object().unwrap() {
                value[key] = v.clone()
            }
            value["status"] = json!(r.status);
            value["beacon"] = json!(r.beacon.is_some());
            value["heard"]=Value::Array(r.heard.entries(now).map(|e|json!({"call":label(e.source),"count":e.frames,"age":now.saturating_sub(e.last_ms)/1000})).collect());
            value["sessions"] = Value::Array(
                r.manager
                    .engine()
                    .peers()
                    .map(|(_, _, peer, s)| {
                        let state = match s.state {
                            State::Closing => "closing",
                            State::Connected => "connected",
                            State::Connecting => "connecting",
                            State::Negotiating => "negotiating",
                            State::Recovery => "recovery",
                            _ => "error",
                        };
                        json!({"remote":label(peer),"state":state})
                    })
                    .collect(),
            );
        }
        value
    }
    fn poll(&mut self, now: u64) {
        if let Some(r) = &mut self.radio {
            let mut events = r.manager.poll(now).expect("monotonic clock");
            if let Some(beacon) = &mut r.beacon
                && let Ok(batch) = r.manager.command(|e| beacon.tick(e, now))
            {
                events.extend(batch)
            }
            self.events(now, events)
        }
    }
    fn command(&mut self, input: &Value, now: u64) -> Response<()> {
        let op = field(input, "action")?;
        if op == "stop" {
            self.radio = None;
            return Ok(());
        }
        if op == "configure" {
            if self.radio.is_some() {
                return Err(409);
            }
            self.radio = Some(Radio::configure(input)?);
            self.log.clear();
            return Ok(());
        }
        let r = self.radio.as_mut().ok_or(409u16)?;
        let route = r.manager.route(RADIO, r.port).ok_or(409u16)?;
        if op == "stopBeacon" {
            r.beacon = None;
            return Ok(());
        }
        let remote = address(field(input, "remote")?)?;
        if remote == r.local {
            return Err(400);
        }
        let text = input["text"].as_str().unwrap_or("");
        let id = r.manager.engine().session(route, remote);
        if op == "beacon" {
            if r.beacon.is_some() {
                return Err(409);
            }
            let interval = input["seconds"]
                .as_u64()
                .filter(|n| (30..=86400).contains(n))
                .ok_or(400u16)?;
            r.beacon = Some(
                Beacon::new(
                    route,
                    remote,
                    text.as_bytes().to_vec(),
                    interval * 1000,
                    now,
                )
                .map_err(|_| 400u16)?,
            );
            return Ok(());
        }
        let batch = match op {
            "connect" => r.manager.command(|e| e.connect(route, remote)),
            "connect128" => r
                .manager
                .command(|e| e.connect_mode(route, remote, Modulo::Extended)),
            "disconnect" => {
                let id = id.ok_or(409u16)?;
                r.manager.command(|e| e.disconnect(id))
            }
            "ui" | "send" => {
                if text.is_empty() || text.len() > 4096 || (op == "ui" && text.len() > 256) {
                    return Err(400);
                }
                if op == "ui" {
                    r.manager
                        .command(|e| e.ui(route, remote, 240, text.as_bytes()))
                } else {
                    let id = id.ok_or(409u16)?;
                    let mut bytes = text.as_bytes().to_vec();
                    bytes.push(13);
                    r.manager.command(|e| e.send(id, 240, &bytes))
                }
            }
            _ => return Err(400),
        }
        .map_err(|_| 409u16)?;
        let failed = batch
            .iter()
            .any(|e| matches!(e, Notice::Lost(..) | Notice::Link(Event::Fault(..))));
        self.events(now, batch);
        if failed {
            return Err(409);
        }
        if matches!(op, "send" | "ui") {
            self.record("sent", &label(remote), text)
        }
        Ok(())
    }
}
fn payload(pid: u8, data: &[u8]) -> String {
    if pid == 240 {
        String::from_utf8_lossy(data)
            .trim_end_matches(['\r', '\n'])
            .to_string()
    } else {
        format!("PID {pid:02X} [{}]", data.len())
    }
}

pub fn run(product: &'static str) -> io::Result<()> {
    let mut port = 0;
    let mut app = Console::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or(io::ErrorKind::InvalidInput)?;
        match arg.as_str() {
            "--port" => port = value.parse().map_err(|_| io::ErrorKind::InvalidInput)?,
            "--config" => {
                use io::Read;
                let mut bytes = vec![];
                std::fs::File::open(value)?
                    .take(65537)
                    .read_to_end(&mut bytes)?;
                if bytes.len() > 65536 {
                    return Err(io::ErrorKind::InvalidInput.into());
                }
                let config: Value = serde_json::from_slice(&bytes)?;
                app.radio =
                    Some(Radio::configure(&config).map_err(|_| io::ErrorKind::InvalidInput)?)
            }
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
    }
    let (tx, rx) = mpsc::sync_channel::<http::Request>(8);
    thread::Builder::new()
        .name("upr-radio".into())
        .spawn(move || {
            let start = Instant::now();
            loop {
                let now = start.elapsed().as_millis() as u64;
                app.poll(now);
                let delay = if app.radio.is_some() {
                    Duration::from_millis(10)
                } else {
                    Duration::from_millis(500)
                };
                match rx.recv_timeout(delay) {
                    Ok(req) => {
                        let result = if let Some(body) = req.body {
                            let status = serde_json::from_slice(&body)
                                .map_err(|_| 400u16)
                                .and_then(|v| app.command(&v, now));
                            (status.err().unwrap_or(200), "{}".to_owned())
                        } else {
                            (200, app.state(product, now).to_string())
                        };
                        let _ = req.reply.try_send(result);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        })?;
    http::serve(product, port, tx)
}
