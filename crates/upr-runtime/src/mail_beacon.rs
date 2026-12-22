// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    ax25::Call,
    mailbox::{Message, MessageType},
};
use std::collections::{BTreeSet, VecDeque};

const TTL: u64 = 30 * 60 * 1000;
const MAX_SENDERS: usize = 64;
const MAX_NOTIFIED_SENDERS: usize = 256;
const PAYLOAD_LIMIT: usize = 240;

pub(crate) fn matches(info: &[u8], local: &Call) -> bool {
    if info.len() > 256 {
        return false;
    }
    // A translated/custom header can end with a colon or a line break.
    matches_list(after_header(info), local)
}

fn after_header(info: &[u8]) -> &[u8] {
    info.iter()
        .position(|byte| matches!(byte, b':' | b'\r' | b'\n'))
        .map_or(&[], |index| &info[index + 1..])
}

fn matches_list(info: &[u8], local: &Call) -> bool {
    let local_address = local.address();
    info.split(|byte| byte.is_ascii_whitespace() || matches!(byte, b',' | b';'))
        .filter_map(|word| std::str::from_utf8(word).ok())
        .filter_map(|word| word.parse::<Call>().ok().map(|call| (word, call)))
        .any(|(word, call)| {
            call == *local || (!word.contains('-') && call.address().call() == local_address.call())
        })
}

pub(crate) fn payloads(header: &str, messages: &[Message]) -> Vec<String> {
    let recipients = messages
        .iter()
        .filter(|m| {
            !m.read && matches!(m.message_type, MessageType::Personal | MessageType::Traffic)
        })
        .map(|m| m.to.to_string())
        .collect::<BTreeSet<_>>();
    let prefix = format!("{header}:");
    let mut payload = prefix.clone();
    let mut output = Vec::new();
    for recipient in recipients {
        if payload.len() + 1 + recipient.len() > PAYLOAD_LIMIT {
            output.push(std::mem::replace(&mut payload, prefix.clone()));
        }
        payload.push(' ');
        payload.push_str(&recipient);
    }
    if payload != prefix {
        output.push(payload);
    }
    output
}

struct Sender {
    call: Call,
    name: String,
    via: Vec<Call>,
    seen: u64,
}

#[derive(Default)]
pub(crate) struct Inbox {
    recent: VecDeque<Sender>,
    notified: BTreeSet<String>,
}

impl Inbox {
    pub fn observe(&mut self, call: &Call, name: &str, via: Vec<Call>, now: u64) -> bool {
        self.recent
            .retain(|entry| now.saturating_sub(entry.seen) < TTL);
        let existing = self.recent.iter().position(|entry| entry.call == *call);
        if let Some(index) = existing {
            self.recent.remove(index);
        }
        self.recent.push_front(Sender {
            call: call.clone(),
            name: name.into(),
            via,
            seen: now,
        });
        self.recent.truncate(MAX_SENDERS);
        // Keep deduplication independent of the display lifetime. If the
        // history fills, keep showing beacons without sending extra alerts.
        self.notified.len() < MAX_NOTIFIED_SENDERS && self.notified.insert(call.to_string())
    }

    pub fn preserve_notifications_from(&mut self, previous: &mut Self) {
        self.notified = std::mem::take(&mut previous.notified);
    }

    pub fn snapshot(&self, now: u64) -> String {
        use crate::json::{array, object, string};
        array(
            self.recent
                .iter()
                .filter(|entry| now.saturating_sub(entry.seen) < TTL)
                .map(|entry| {
                    let via = entry
                        .via
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" ");
                    object([
                        ("call", string(&entry.call.to_string())),
                        ("interface", string(&entry.name)),
                        ("via", string(&via)),
                    ])
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_matching_and_repeat_suppression() {
        let local = "ALPHA-1".parse().unwrap();
        assert!(matches(b"Poczta dla: BRAVO alpha", &local));
        assert!(matches(b"Mail For:ALPHA-1", &local));
        assert!(matches(b"Mail For:\rALPHA-1", &local));
        assert!(!matches(b"ALPHA-1: ALPHA-2 XALPHA", &local));
        assert!(!matches(b"Mail For: ALPHA-0", &local));
        let peer = "BBS-8".parse().unwrap();
        let mut inbox = Inbox::default();
        assert!(inbox.observe(&peer, "A", vec![], 0));
        assert!(!inbox.observe(&peer, "B", vec![], 1));
        assert!(!inbox.observe(&peer, "A", vec![], TTL));
        let forty_five_minutes = 45 * 60 * 1000;
        assert_eq!(inbox.snapshot(TTL + forty_five_minutes), "[]");
        assert!(!inbox.observe(&peer, "A", vec![], TTL + forty_five_minutes));
        assert!(inbox.snapshot(TTL + forty_five_minutes).contains("BBS-8"));
        assert!(inbox.observe(
            &"NEWBBS".parse().unwrap(),
            "A",
            vec![],
            TTL + forty_five_minutes
        ));
        let mut reconfigured = Inbox::default();
        reconfigured.preserve_notifications_from(&mut inbox);
        assert!(!reconfigured.observe(&peer, "A", vec![], 0));
        assert!(Inbox::default().observe(&peer, "A", vec![], 0));
    }
}
