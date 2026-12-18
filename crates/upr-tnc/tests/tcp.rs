// SPDX-License-Identifier: GPL-3.0-only
use std::{
    io::{Read, Write},
    net::TcpListener,
    time::{Duration, Instant},
};
use upr_engine::{ax25::Address, link::*};
use upr_tnc::{Endpoint, Manager, Notice};

fn wait(m: &mut Manager, now: u64, accept: impl Fn(&Notice) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if m.poll(now).unwrap().iter().any(&accept) {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("no event at {now}");
}
#[test]
fn tcp_fragmented_kiss_connect_and_reconnect() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut m = Manager::new(Address::new("LOCAL", 0).unwrap());
    m.add(
        Interface(1),
        Endpoint::Tcp(listener.local_addr().unwrap().to_string()),
        &[Port(0), Port(12)],
        Config::default(),
    )
    .unwrap();
    wait(&mut m, 0, |e| matches!(e, Notice::Online(..)));
    let (mut stream, _) = listener.accept().unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let route = m.route(Interface(1), Port(12)).unwrap();
    let remote = Address::new("REMOTE", 0).unwrap();
    let sabm = [
        192, 219, 220, 152, 158, 134, 130, 152, 64, 224, 164, 138, 154, 158, 168, 138, 97, 63, 192,
    ];
    stream.write_all(&sabm[..2]).unwrap();
    m.poll(1).unwrap();
    stream.write_all(&sabm[2..]).unwrap();
    wait(&mut m, 2, |e| {
        matches!(e, Notice::Link(Event::Connected(_)))
    });
    let id = m.engine().session(route, remote).unwrap();
    assert!(
        m.engine()
            .session(m.route(Interface(1), Port(0)).unwrap(), remote)
            .is_none()
    );
    let mut reply = [0; 19];
    stream.read_exact(&mut reply).unwrap();
    assert_eq!(
        reply,
        [
            192, 219, 220, 164, 138, 154, 158, 168, 138, 96, 152, 158, 134, 130, 152, 64, 225, 115,
            192
        ]
    );
    drop(stream);
    wait(&mut m, 3, |e| matches!(e, Notice::Lost(..)));
    assert!(m.engine().snapshot(id).is_none());
    assert!(m.route(Interface(1), Port(12)).is_none());
    wait(&mut m, 1003, |e| matches!(e, Notice::Online(..)));
    assert_ne!(route, m.route(Interface(1), Port(12)).unwrap());
    assert_eq!(
        m.command(|e| e.send(id, 240, b"old")).unwrap_err(),
        Error::Stale
    );
}
