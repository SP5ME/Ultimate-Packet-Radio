// SPDX-License-Identifier: GPL-3.0-only
//! One virtual KISS data port (0) per physical interface. No TNC control commands.
use std::{
    io,
    net::{Ipv4Addr, TcpListener},
};
use upr_engine::kiss::{Command, Packet};
use upr_tnc::Connection;

#[derive(Default)]
pub(crate) struct Proxy {
    listeners: Vec<TcpListener>,
    peers: [Option<Connection>; 8],
    retry: u64,
    pub error: Option<String>,
}

impl Proxy {
    pub fn clients(&self) -> usize {
        self.peers.iter().flatten().count()
    }

    #[cfg(test)]
    pub(crate) fn address(&self) -> std::net::SocketAddr {
        self.listeners[0].local_addr().unwrap()
    }

    /// True if at least one client accepted the frame into its queue.
    pub fn broadcast(&mut self, data: &[u8], except: Option<usize>) -> bool {
        let mut forwarded = false;
        for (index, slot) in self.peers.iter_mut().enumerate() {
            if Some(index) != except
                && let Some(peer) = slot
            {
                if peer
                    .enqueue(Packet {
                        port: 0,
                        command: Command::Data(data.to_vec()),
                    })
                    .is_err()
                {
                    // A slow reader must never stall the radio thread.
                    *slot = None;
                } else {
                    forwarded = true;
                }
            }
        }
        forwarded
    }

    fn listen(port: u16, lan: Option<Ipv4Addr>) -> io::Result<Vec<TcpListener>> {
        std::iter::once(Ipv4Addr::LOCALHOST)
            .chain(lan)
            .map(|ip| {
                let listener = TcpListener::bind((ip, port))?;
                listener.set_nonblocking(true)?;
                Ok(listener)
            })
            .collect()
    }

    pub fn poll(
        &mut self,
        port: u16,
        lan: Option<Ipv4Addr>,
        now: u64,
        mut send: impl FnMut(&[u8]) -> io::Result<()>,
    ) {
        if self.listeners.is_empty() && now >= self.retry {
            match Self::listen(port, lan) {
                Ok(listeners) => {
                    self.listeners = listeners;
                    self.error = None;
                }
                Err(e) => {
                    self.error = Some(format!("KISS Proxy {port}: {e}"));
                    self.retry = now + 5000;
                }
            }
        }
        for listener in &self.listeners {
            if let Ok((socket, std::net::SocketAddr::V4(addr))) = listener.accept()
                && (addr.ip().is_loopback() || addr.ip().is_private())
                && let Some(slot) = self.peers.iter_mut().find(|p| p.is_none())
            {
                *slot = Connection::from_client(socket).ok();
            }
        }
        // One bounded stream read per client per tick. No replay on reconnect.
        for index in 0..self.peers.len() {
            let Some(peer) = &mut self.peers[index] else {
                continue;
            };
            let mut frames = Vec::new();
            if peer
                .poll_chunk(|event| {
                    if let Ok(Packet {
                        port: 0,
                        command: Command::Data(data),
                    }) = event
                        && data.len() >= 15
                    {
                        frames.push(data);
                    }
                })
                .is_err()
            {
                self.peers[index] = None;
                continue;
            }
            for data in frames {
                if send(&data).is_err() {
                    self.peers[index] = None;
                    break;
                }
                self.broadcast(&data, Some(index));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, encode};
    use std::{
        io::{Read, Write},
        net::TcpStream,
        time::Duration,
    };

    #[test]
    fn config_defaults_scope_and_roundtrip() {
        let base = "callsign=TEST-1\ninterface_A=127.0.0.1:8001,12\ninterface_B=127.0.0.1:8002,0\n";
        let parse = |extra: &str| Config::parse(&format!("{base}{extra}"));
        assert!(
            parse("")
                .unwrap()
                .interfaces
                .iter()
                .all(|i| i.proxy_port.is_none())
        );
        let config = parse("proxy_A=8100\nproxy_B=8101,192.168.1.42").unwrap();
        let saved = Config::parse(&encode(&config)).unwrap();
        assert_eq!(saved.interfaces[0].proxy_port, Some(8100));
        assert_eq!(saved.interfaces[0].proxy_lan, None);
        assert_eq!(
            saved.interfaces[1].proxy_lan,
            Some(Ipv4Addr::new(192, 168, 1, 42))
        );
        for bad in [
            "proxy_A=8100\nproxy_B=8100",
            "proxy_A=8001",
            "proxy_C=8100",
            "proxy_A=8100,0.0.0.0",
            "proxy_A=8100,8.8.8.8",
            "proxy_A=80",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn fanout_without_echo_and_without_tnc_commands() {
        let mut proxy = Proxy::default();
        proxy.poll(0, None, 0, |_| panic!());
        let addr = proxy.listeners[0].local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        let mut a = TcpStream::connect(addr).unwrap();
        let mut b = TcpStream::connect(addr).unwrap();
        for stream in [&a, &b] {
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
        }
        let mut sent = Vec::new();
        let frame = vec![0xdb; 16];
        let wire = Packet {
            port: 0,
            command: Command::Data(frame.clone()),
        }
        .encode(upr_engine::kiss::Direction::ToTnc)
        .unwrap();
        for _ in 0..2 {
            proxy.poll(0, None, 0, |_| panic!());
        }
        assert_eq!(proxy.clients(), 2);
        a.write_all(&[0xc0, 1, 30, 0xc0]).unwrap();
        a.write_all(&wire[..3]).unwrap();
        proxy.poll(0, None, 0, |_| panic!());
        a.write_all(&wire[3..]).unwrap();
        for _ in 0..100 {
            proxy.poll(0, None, 0, |bytes| {
                sent.push(bytes.to_vec());
                Ok(())
            });
            if !sent.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(sent, [frame]);
        proxy.broadcast(&[42; 16], None);
        proxy.poll(0, None, 0, |_| panic!());
        let mut data = vec![0; wire.len()];
        b.read_exact(&mut data).unwrap();
        assert_eq!(data, wire);
        let mut rx = [0; 19];
        for stream in [&mut a, &mut b] {
            stream.read_exact(&mut rx).unwrap();
            assert_eq!(rx[2..18], [42; 16]);
        }
    }
}
