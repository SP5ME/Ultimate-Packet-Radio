// SPDX-License-Identifier: GPL-3.0-only
//! Exchange binary UI frames without network or radio access.
use upr_engine::{
    ax25::*,
    kiss::{Command, Decoder, Direction, Packet},
    transport::{self, Endpoint},
};

fn exchange(tx: &Endpoint, rx: &Endpoint, source: Address, destination: Address) {
    let codec = Codec {
        revision: Revision::September2017,
        modulo: Modulo::Eight,
        max_info: 256,
    };
    let sent = Frame {
        source,
        destination,
        path: vec![],
        role: Role::Command,
        poll_final: false,
        body: Body::Ui {
            pid: 0xf0,
            info: b"A\xc0\xdb",
        },
    };
    let packet = Packet {
        port: 12,
        command: Command::Data(codec.encode(&sent).unwrap()),
    };
    let wire = packet.encode(Direction::ToTnc).unwrap();
    tx.write(&wire).unwrap();
    let mut decoder = Decoder::new(Direction::ToHost);
    let mut count = 0;
    let mut buf = [0; 1];
    loop {
        match rx.read(&mut buf) {
            Ok(1) => {
                for result in decoder.feed(&buf) {
                    let received = result.unwrap();
                    assert_eq!(received.port, 12);
                    let Command::Data(data) = received.command else {
                        panic!("expected data")
                    };
                    assert_eq!(codec.decode(&data).unwrap(), sent);
                    count += 1;
                }
            }
            Err(transport::Error::Empty) => break,
            other => panic!("read: {other:?}"),
        }
    }
    assert_eq!(count, 1);
}

fn main() {
    let rounds = std::env::args()
        .nth(1)
        .map(|s| s.parse::<usize>().expect("round count"))
        .unwrap_or(1);
    assert!(rounds > 0);
    let (a, b) = transport::pair(64, 1).unwrap();
    let local = Address::new("LOCAL", 0).unwrap();
    let remote = Address::new("REMOTE", 0).unwrap();
    for _ in 0..rounds {
        exchange(&a, &b, remote, local);
        exchange(&b, &a, local, remote);
    }
    println!(
        "rounds={rounds} endpoints=REMOTE,LOCAL port=12 type=UI pid=F0 payload=41C0DB verified=true"
    );
}
