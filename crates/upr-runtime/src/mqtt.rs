// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 UltimatePR Station contributors. Adapted for UPR Engine.
//! Small, isolated MQTT publisher for read-only station status.
//!
//! The publisher owns its network threads. A broker outage therefore cannot
//! block the AX.25/runtime thread. Commands are bounded and stale snapshots
//! are discarded when the queue is full.
use crate::web_config::WebConfig;
use rumqttc::{Client, LastWill, MqttOptions, QoS, Transport};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

pub struct Message {
    pub topic: String,
    pub payload: String,
    pub retain: bool,
}

pub struct Publisher {
    client: Client,
    stopped: Arc<AtomicBool>,
}

impl Publisher {
    pub fn start(
        config: &WebConfig,
        password: String,
        callsign: String,
    ) -> Result<Option<Self>, String> {
        if !config.mqtt_enabled {
            return Ok(None);
        }
        let (host, port, tls) = parse_broker(&config.mqtt_broker, config.mqtt_tls)?;
        if config.mqtt_client_id.is_empty() || config.mqtt_topic_prefix.is_empty() {
            return Err("MQTT wymaga identyfikatora klienta i prefiksu tematów".into());
        }
        let mut options = MqttOptions::new(&config.mqtt_client_id, host, port);
        options.set_keep_alive(Duration::from_secs(30));
        if !config.mqtt_username.is_empty() {
            options.set_credentials(&config.mqtt_username, password);
        }
        if tls {
            options.set_transport(Transport::tls_with_default_config());
        }
        let status_topic = format!("{}/{callsign}/status", config.mqtt_topic_prefix);
        options.set_last_will(LastWill::new(
            status_topic,
            "{\"state\":\"offline\"}",
            QoS::AtLeastOnce,
            true,
        ));
        let (client, mut connection) = Client::new(options, 16);
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        thread::Builder::new()
            .name("upr-mqtt-eventloop".into())
            .spawn(move || {
                for event in connection.iter() {
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    if event.is_err() {
                        // Back off even when the OS immediately rejects the connection.
                        thread::sleep(Duration::from_secs(2));
                        if stop.load(Ordering::Acquire) {
                            break;
                        }
                    }
                }
            })
            .map_err(|e| format!("Cannot start MQTT event loop: {e}"))?;
        Ok(Some(Self { client, stopped }))
    }

    pub fn publish(&self, messages: Vec<Message>) {
        // rumqttc already owns a bounded queue. Never wait for broker progress
        // in the radio loop or join a blocked publishing worker at shutdown.
        for message in messages {
            if self
                .client
                .try_publish(
                    message.topic,
                    QoS::AtLeastOnce,
                    message.retain,
                    message.payload,
                )
                .is_err()
            {
                break;
            }
        }
    }
}

impl Drop for Publisher {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
    }
}

fn parse_broker(value: &str, tls: bool) -> Result<(String, u16, bool), String> {
    let value = value.trim();
    let (value, scheme_tls) = if let Some(value) = value.strip_prefix("mqtt://") {
        (value, false)
    } else if let Some(value) = value.strip_prefix("mqtts://") {
        (value, true)
    } else {
        (value, tls)
    };
    let (host, port) = value
        .rsplit_once(':')
        .ok_or("Broker MQTT musi mieć postać host:port")?;
    let port = port.parse::<u16>().map_err(|_| "Nieprawidłowy port MQTT")?;
    if host.is_empty() || port == 0 {
        return Err("Nieprawidłowy adres brokera MQTT".into());
    }
    Ok((host.to_owned(), port, scheme_tls || tls))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stalled_broker_does_not_block_radio_shutdown() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let config = WebConfig {
            mqtt_enabled: true,
            mqtt_tls: false,
            mqtt_broker: listener.local_addr().unwrap().to_string(),
            ..Default::default()
        };
        let (done, wait) = std::sync::mpsc::channel();
        let worker = thread::spawn(move || {
            let publisher = Publisher::start(&config, String::new(), "TEST".into())
                .unwrap()
                .unwrap();
            for _ in 0..64 {
                publisher.publish(vec![Message {
                    topic: "test/status".into(),
                    payload: "online".into(),
                    retain: true,
                }]);
            }
            drop(publisher);
            done.send(()).unwrap();
        });
        wait.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.join().unwrap();
    }
}
