// SPDX-License-Identifier: GPL-3.0-only
//! Loopback HTTP/1.1 endpoint. One bounded request per socket, no filesystem access.
//! Requests reach the engine only via a non-blocking send to its bounded mailbox.
use std::{
    fmt::Write as _,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{SyncSender, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

const MAX_HEADERS: usize = 8192;
const MAX_BODY: usize = 64 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const JSON: &str = "application/json";

pub struct Request {
    pub body: Option<Vec<u8>>,
    pub reply: SyncSender<(u16, String)>,
}

struct Host {
    authority: String,
    authorization: String,
    requests: SyncSender<Request>,
}

pub fn serve(product: &str, port: u16, requests: SyncSender<Request>) -> io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    let addr = listener.local_addr()?;
    let authority = if addr.port() == 80 {
        addr.ip().to_string()
    } else {
        addr.to_string()
    };
    let mut secret = [0; 32];
    getrandom::fill(&mut secret).map_err(|_| io::Error::other("entropy unavailable"))?;
    let mut token = String::with_capacity(64);
    for b in secret {
        write!(token, "{b:02x}").expect("String write");
    }
    let host = Arc::new(Host {
        authorization: format!("Bearer {token}"),
        authority,
        requests,
    });
    let (queue, rx) = sync_channel::<(TcpStream, Instant)>(8);
    let work = Arc::new(Mutex::new(rx));
    for _ in 0..4 {
        let work = Arc::clone(&work);
        let host = Arc::clone(&host);
        thread::Builder::new()
            .name("upr-http".into())
            .spawn(move || {
                loop {
                    // Release the receive lock before touching the network.
                    let task = work.lock().expect("HTTP mailbox").recv();
                    let Ok((mut stream, deadline)) = task else {
                        break;
                    };
                    let _ = host.handle(&mut stream, deadline);
                }
            })?;
    }
    let url = format!("http://{}/#token={token}", host.authority);
    println!("{product} {url}");
    if product.eq_ignore_ascii_case("terminal") && std::env::var_os("UPR_NO_OPEN").is_none() {
        open_browser(url);
    }
    for stream in listener.incoming() {
        let stream = stream?;
        if stream.peer_addr().is_ok_and(|addr| addr.ip().is_loopback()) {
            // Drop excess sockets rather than block the listener or grow memory.
            let _ = queue.try_send((stream, Instant::now() + IO_TIMEOUT));
        }
    }
    Ok(())
}

// Use a single generated loopback URL argument. Never pass operator input to a shell.
// A missing browser must not prevent use of the printed startup link.
fn open_browser(url: String) {
    let _ = thread::Builder::new()
        .name("upr-open".into())
        .spawn(move || {
            #[cfg(target_os = "windows")]
            let mut launcher = {
                let mut cmd = Command::new("rundll32.exe");
                cmd.arg("url.dll,FileProtocolHandler");
                cmd
            };
            #[cfg(target_os = "macos")]
            let mut launcher = Command::new("/usr/bin/open");
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            let mut launcher = Command::new("xdg-open");
            let _ = launcher
                .arg(url)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });
}

#[derive(Debug)]
enum Route {
    Asset(&'static str, &'static [u8]),
    State,
    Command(usize),
}

impl Host {
    fn route(&self, head: &str) -> Result<Route, u16> {
        let mut lines = head.split("\r\n");
        let line = lines.next().ok_or(400u16)?;
        let mut fields = std::collections::BTreeMap::new();
        for header in lines {
            let (name, value) = header.split_once(':').ok_or(400u16)?;
            if name.is_empty()
                || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
                || value.chars().any(|c| c.is_control() && c != '\t')
                || fields
                    .insert(name.to_ascii_lowercase(), value.trim())
                    .is_some()
            {
                return Err(400);
            }
        }
        let field = |key: &str| fields.get(key).copied();
        if field("host") != Some(self.authority.as_str())
            || field("origin").is_some_and(|o| o != format!("http://{}", self.authority))
            || field("sec-fetch-site").is_some_and(|s| !matches!(s, "none" | "same-origin"))
        {
            return Err(403);
        }
        if ["transfer-encoding", "expect", "content-encoding", "upgrade"]
            .iter()
            .any(|h| field(h).is_some())
        {
            return Err(400);
        }
        let size = match field("content-length") {
            None => 0,
            Some(n) if n.bytes().all(|b| b.is_ascii_digit()) => {
                n.parse::<usize>().map_err(|_| 400u16)?
            }
            _ => return Err(400),
        };
        if size > MAX_BODY {
            return Err(413);
        }
        if size != 0 && line != "POST /api/command HTTP/1.1" {
            return Err(400);
        }
        match line {
            "GET / HTTP/1.1" | "GET /index.html HTTP/1.1" => Ok(Route::Asset(
                "text/html; charset=utf-8",
                include_bytes!("../../../ui/index.html"),
            )),
            "GET /ultimatepr-station-icon.png HTTP/1.1" => Ok(Route::Asset(
                "image/png",
                include_bytes!("../../../ui/ultimatepr-station-icon.png"),
            )),
            "GET /app.js HTTP/1.1" => Ok(Route::Asset(
                "text/javascript; charset=utf-8",
                include_bytes!("../../../ui/app.js"),
            )),
            "GET /app.css HTTP/1.1" => Ok(Route::Asset(
                "text/css; charset=utf-8",
                include_bytes!("../../../ui/app.css"),
            )),
            "GET /en.json HTTP/1.1" => {
                Ok(Route::Asset(JSON, include_bytes!("../../../ui/en.json")))
            }
            "GET /pl.json HTTP/1.1" => {
                Ok(Route::Asset(JSON, include_bytes!("../../../ui/pl.json")))
            }
            "GET /api/state HTTP/1.1" | "POST /api/command HTTP/1.1" => {
                let supplied = field("authorization").unwrap_or("").as_bytes();
                if supplied.len() != self.authorization.len()
                    || supplied
                        .iter()
                        .zip(self.authorization.bytes())
                        .fold(0u8, |d, (a, b)| d | (a ^ b))
                        != 0
                {
                    return Err(401);
                }
                if line.starts_with("GET ") {
                    return Ok(Route::State);
                }
                if field("origin").is_none() {
                    return Err(403);
                }
                if field("content-type")
                    .and_then(|v| v.split(';').next())
                    .map(str::trim)
                    != Some(JSON)
                {
                    return Err(415);
                }
                if size == 0 {
                    return Err(400);
                }
                Ok(Route::Command(size))
            }
            _ => Err(404),
        }
    }

    fn handle(&self, stream: &mut TcpStream, deadline: Instant) -> io::Result<()> {
        let mut buf = [0; MAX_HEADERS];
        let mut used = 0;
        let end = loop {
            if used == MAX_HEADERS {
                return error(stream, 431);
            }
            let start = used.saturating_sub(3);
            used += read(stream, &mut buf[used..], deadline)?;
            if let Some(i) = buf[start..used].windows(4).position(|w| w == b"\r\n\r\n") {
                break start + i;
            }
        };
        if !buf[..end].is_ascii() {
            return error(stream, 400);
        }
        let route = match self.route(std::str::from_utf8(&buf[..end]).expect("ASCII")) {
            Ok(r) => r,
            Err(status) => return error(stream, status),
        };
        let initial = &buf[end + 4..used];
        let length = match route {
            Route::Command(n) => n,
            _ => 0,
        };
        if initial.len() > length {
            return error(stream, 400);
        }
        let body = match route {
            Route::Asset(mime, data) => return respond(stream, 200, mime, data),
            Route::State => None,
            Route::Command(n) => {
                let mut bytes = vec![0; n];
                let mut pos = initial.len();
                bytes[..pos].copy_from_slice(initial);
                while pos < n {
                    pos += read(stream, &mut bytes[pos..], deadline)?;
                }
                Some(bytes)
            }
        };
        let (reply, result) = sync_channel(1);
        if self.requests.try_send(Request { body, reply }).is_err() {
            return error(stream, 503);
        }
        match result.recv_timeout(Duration::from_secs(10)) {
            Ok((status, data)) => respond(stream, status, JSON, data.as_bytes()),
            Err(_) => error(stream, 504),
        }
    }
}

fn read(stream: &mut TcpStream, buf: &mut [u8], deadline: Instant) -> io::Result<usize> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(io::ErrorKind::TimedOut.into());
    }
    stream.set_read_timeout(Some(left))?;
    match stream.read(buf)? {
        0 => Err(io::ErrorKind::UnexpectedEof.into()),
        n => Ok(n),
    }
}

fn error(stream: &mut TcpStream, status: u16) -> io::Result<()> {
    respond(
        stream,
        status,
        JSON,
        format!(r#"{{"status":{status}}}"#).as_bytes(),
    )
}

fn respond(stream: &mut TcpStream, status: u16, mime: &str, data: &[u8]) -> io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\
        Connection: close\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\n\
        X-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\n\
        Cross-Origin-Resource-Policy: same-origin\r\nCross-Origin-Opener-Policy: same-origin\r\n\
        Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; \
        connect-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n\r\n",
        if status == 200 { "OK" } else { "Error" },
        data.len()
    );
    let deadline = Instant::now() + IO_TIMEOUT;
    for mut bytes in [header.as_bytes(), data] {
        while !bytes.is_empty() {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            stream.set_write_timeout(Some(left))?;
            let n = stream.write(bytes)?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            bytes = &bytes[n..];
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const AUTH: &str = "Host: 127.0.0.1:8080\r\nAuthorization: Bearer abc";
    const POST: &str = "POST /api/command HTTP/1.1\r\nHost: 127.0.0.1:8080\r\nAuthorization: Bearer abc\r\nOrigin: http://127.0.0.1:8080\r\nContent-Type: application/json";
    fn host() -> Host {
        Host {
            authority: "127.0.0.1:8080".into(),
            authorization: "Bearer abc".into(),
            requests: sync_channel(1).0,
        }
    }

    #[test]
    fn exact_authority_and_token() {
        let host = host();
        let state = format!("GET /api/state HTTP/1.1\r\n{AUTH}");
        assert!(matches!(host.route(&state), Ok(Route::State)));
        for (request, status) in [
            (state.replace("127.0.0.1", "localhost"), 403),
            (state.replace("Bearer abc", "Bearer abd"), 401),
            (state.replace("Authorization", "Unexpected"), 401),
            (format!("{state}\r\nOrigin: null"), 403),
            (format!("{state}\r\nSec-Fetch-Site: same-site"), 403),
            (format!("{state}\r\nhOst: other"), 400),
            (state.replace("/api/state", "/api/state?token=abc"), 404),
            (state.replace("/api/state", "/../Cargo.toml"), 404),
        ] {
            assert_eq!(host.route(&request).unwrap_err(), status);
        }
    }

    #[test]
    fn commands_require_origin_and_bounded_json() {
        let host = host();
        let req = format!("{POST}\r\nContent-Length: 2");
        assert!(matches!(host.route(&req), Ok(Route::Command(2))));
        for (request, status) in [
            (req.replace("Origin", "Unused"), 403),
            (req.replace("http://", "https://"), 403),
            (req.replace("application/json", "text/plain"), 415),
            (format!("{req}\r\nTransfer-Encoding: chunked"), 400),
            (format!("{req}\r\nContent-Length: 2"), 400),
            (format!("{POST}\r\nContent-Length: 65537"), 413),
            (POST.into(), 400),
        ] {
            assert_eq!(host.route(&request).unwrap_err(), status);
        }
    }

    #[test]
    fn socket_roundtrip_and_overload() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let (tx, rx) = sync_channel(1);
        let mut host = host();
        host.requests = tx;
        let exchange = |wire: &str| {
            let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
            client.set_read_timeout(Some(IO_TIMEOUT)).unwrap();
            let (mut stream, _) = listener.accept().unwrap();
            client.write_all(wire.as_bytes()).unwrap();
            host.handle(&mut stream, Instant::now() + IO_TIMEOUT)
                .unwrap();
            drop(stream);
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            response
        };
        let worker = thread::spawn(move || {
            let request = rx.recv_timeout(IO_TIMEOUT).unwrap();
            assert_eq!(request.body.unwrap(), b"{}");
            request.reply.send((200, "{}".into())).unwrap();
        });
        let result = exchange(&format!("{POST}\r\nContent-Length: 2\r\n\r\n{{}}"));
        worker.join().unwrap();
        assert!(result.starts_with("HTTP/1.1 200 "));
        assert!(result.contains("Content-Security-Policy:"));
        assert!(result.contains("Cache-Control: no-store"));
        assert!(!result.contains("Bearer"));
        assert!(result.ends_with("\r\n\r\n{}"));
        assert!(
            exchange(&format!("GET /api/state HTTP/1.1\r\n{AUTH}\r\n\r\n"))
                .starts_with("HTTP/1.1 503 ")
        );
        assert!(exchange(&"A".repeat(MAX_HEADERS)).starts_with("HTTP/1.1 431 "));
    }
}
