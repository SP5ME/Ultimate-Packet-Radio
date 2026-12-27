// SPDX-License-Identifier: GPL-3.0-only
//! Optional one-device GATT transport. The host owns reconnection and KISS.
use btleplug::{
    api::{
        Central, CentralEvent, CharPropFlags as Flags, Characteristic, Manager as _, Peripheral,
        ScanFilter, WriteType,
    },
    platform::{Adapter, Manager, Peripheral as Device},
};
use serde::Deserialize;
use std::{
    io::{Read, Write},
    sync::mpsc::sync_channel,
    time::Duration,
};
use tokio::time::{sleep, timeout};
use tokio_stream::StreamExt;
use uuid::Uuid;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    device: String,
    service: Uuid,
    rx: Uuid,
    tx: Uuid,
    response: bool,
    pair: bool,
    chunk: usize,
    interval_ms: u64,
}
impl Profile {
    fn parse(reader: impl Read) -> Result<Self> {
        let mut bytes = Vec::new();
        reader.take(4097).read_to_end(&mut bytes)?;
        if bytes.len() > 4096 {
            return Err("oversized profile".into());
        }
        let p: Self = serde_json::from_slice(&bytes)?;
        if p.device.trim().is_empty() || !(1..=512).contains(&p.chunk) || p.interval_ms > 1000 {
            return Err("invalid BLE profile".into());
        }
        if p.pair {
            return Err("Pair via the system first, then set pair=false, or use Bleak".into());
        }
        Ok(p)
    }
    fn fragment(&self, mtu: u16) -> Result<usize> {
        if mtu < 4 {
            return Err("invalid ATT MTU".into());
        }
        Ok(self.chunk.min(usize::from(mtu - 3)))
    }
    fn endpoints(&self, chars: &[Characteristic]) -> Result<(Characteristic, Characteristic)> {
        let get = |uuid| {
            let mut candidates = chars
                .iter()
                .filter(|c| c.service_uuid == self.service && c.uuid == uuid);
            let one = candidates.next()?.clone();
            candidates.next().is_none().then_some(one)
        };
        let rx = get(self.rx).ok_or("missing or ambiguous RX")?;
        let tx = get(self.tx).ok_or("missing or ambiguous TX")?;
        let write = if self.response {
            Flags::WRITE
        } else {
            Flags::WRITE_WITHOUT_RESPONSE
        };
        if !rx.properties.intersects(Flags::NOTIFY | Flags::INDICATE)
            || !tx.properties.contains(write)
        {
            return Err("unsupported GATT properties".into());
        }
        Ok((rx, tx))
    }
}
// One watcher for the whole UI session. Each host heartbeat requests a
// snapshot. End even if the browser disappears without sending Stop.
async fn watch() -> Result<()> {
    let adapter = Manager::new()
        .await?
        .adapters()
        .await?
        .into_iter()
        .next()
        .ok_or("no Bluetooth adapter")?;
    adapter.start_scan(ScanFilter::default()).await?;
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        while input.read_exact(&mut [0]).is_ok() && tx.blocking_send(()).is_ok() {}
    });
    while let Ok(Some(())) = timeout(Duration::from_secs(8), rx.recv()).await {
        let mut devices = Vec::new();
        for dev in adapter.peripherals().await?.into_iter().take(512) {
            let name = dev
                .properties()
                .await
                .ok()
                .flatten()
                .and_then(|p| p.local_name);
            devices.push(serde_json::json!({"device":dev.id().to_string(),"name":name}));
        }
        println!("{}", serde_json::Value::Array(devices));
        std::io::stdout().flush()?;
    }
    adapter.stop_scan().await?;
    Ok(())
}

async fn find(target: Option<&str>) -> Result<Option<(Adapter, Device)>> {
    let adapter = Manager::new()
        .await?
        .adapters()
        .await?
        .into_iter()
        .next()
        .ok_or("no Bluetooth adapter")?;
    // A selected Windows address need not advertise again within eight seconds.
    #[cfg(windows)]
    if std::env::var_os("UPR_BLE_RESCAN").is_none()
        && let Some(address) = target.and_then(|id| id.parse::<btleplug::api::BDAddr>().ok())
    {
        let d = adapter.add_peripheral(&address.into()).await?;
        return Ok(Some((adapter, d)));
    }
    adapter.start_scan(ScanFilter::default()).await?;
    sleep(Duration::from_secs(8)).await;
    adapter.stop_scan().await?;
    for dev in adapter.peripherals().await? {
        let id = dev.id().to_string();
        let address = dev.address().to_string();
        if let Some(target) = target {
            if target.eq_ignore_ascii_case(&id)
                || (address != "00:00:00:00:00:00" && target.eq_ignore_ascii_case(&address))
            {
                return Ok(Some((adapter, dev)));
            }
        } else {
            let name = dev.properties().await?.and_then(|p| p.local_name);
            println!("{}", serde_json::json!({"device":id,"name":name}));
        }
    }
    if target.is_some() {
        return Err("device not found".into());
    }
    Ok(None)
}
// btleplug keeps its GattSession private. Request maintenance only while
// this helper owns an established link, never while scanning or inspecting.
#[cfg(windows)]
struct Lease(windows::Devices::Bluetooth::GenericAttributeProfile::GattSession);
#[cfg(windows)]
impl Lease {
    async fn acquire(d: &Device) -> Result<Self> {
        use windows::Devices::Bluetooth::{
            BluetoothLEDevice, GenericAttributeProfile::GattSession,
        };
        let device = BluetoothLEDevice::FromBluetoothAddressAsync(d.address().into())?.await?;
        let session = GattSession::FromDeviceIdAsync(&device.BluetoothDeviceId()?)?.await?;
        if !session.CanMaintainConnection()? {
            return Err("maintenance unavailable".into());
        }
        session.SetMaintainConnection(true)?;
        Ok(Self(session))
    }
}
#[cfg(windows)]
impl Drop for Lease {
    fn drop(&mut self) {
        let _ = self.0.SetMaintainConnection(false);
    }
}

async fn bridge(adapter: &Adapter, d: &Device, p: &Profile) -> Result<()> {
    let mut changes = adapter.events().await.ok();
    let chars: Vec<_> = d.characteristics().into_iter().collect();
    let (rx, tx) = p.endpoints(&chars)?;
    let size = p.fragment(d.mtu())?;
    let mode = if p.response {
        WriteType::WithResponse
    } else {
        WriteType::WithoutResponse
    };
    let mut notifications = d.notifications().await?;
    d.subscribe(&rx)
        .await
        .map_err(|e| format!("GATT subscribe: {e}"))?;
    #[cfg(windows)]
    let _lease = timeout(Duration::from_secs(2), Lease::acquire(d))
        .await
        .ok()
        .and_then(Result::ok);
    if !d.is_connected().await? {
        return Err("disconnected during subscription".into());
    }
    let mut stdout = std::io::stdout();
    stdout.write_all(b"R")?;
    stdout.flush()?;
    let (to_host, output) = sync_channel::<Vec<u8>>(32);
    std::thread::spawn(move || {
        for bytes in output {
            if stdout
                .write_all(&bytes)
                .and_then(|_| stdout.flush())
                .is_err()
            {
                break;
            }
        }
    });
    let (input, mut from_host) = tokio::sync::mpsc::channel::<Vec<u8>>(16);
    std::thread::spawn(move || {
        let mut buf = [0; 1024];
        while let Ok(n) = std::io::stdin().read(&mut buf) {
            if n == 0 || input.blocking_send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    let writer = async {
        while let Some(bytes) = from_host.recv().await {
            for chunk in bytes.chunks(size) {
                timeout(Duration::from_secs(10), d.write(&tx, chunk, mode)).await??;
                if p.interval_ms > 0 {
                    sleep(Duration::from_millis(p.interval_ms)).await;
                }
            }
        }
        Ok(())
    };
    let reader = async {
        while let Some(msg) = notifications.next().await {
            if msg.uuid == p.rx && msg.service_uuid == p.service && !msg.value.is_empty() {
                if msg.value.len() > 512 {
                    return Err("oversized BLE notification".into());
                }
                to_host
                    .try_send(msg.value)
                    .map_err(|_| "BLE receive queue full or closed")?;
            }
        }
        Err("BLE notification channel closed".into())
    };
    let disconnected = async {
        if let Some(events) = changes.as_mut() {
            while let Some(event) = events.next().await {
                if matches!(event, CentralEvent::DeviceDisconnected(id) if id == d.id()) {
                    return Err("BLE device disconnected".into());
                }
            }
        }
        // Some adapters do not deliver events. Keep the status check below.
        std::future::pending::<Result<()>>().await
    };
    let monitor = async {
        loop {
            sleep(Duration::from_secs(1)).await;
            if !timeout(Duration::from_secs(5), d.is_connected()).await?? {
                return Err("disconnected".into());
            }
        }
    };
    tokio::select! { result=disconnected=>result,result=reader=>result,result=writer=>result,result=monitor=>result }
}
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let arg = args
        .next()
        .ok_or("expected --scan, --inspect DEVICE or PATH")?;
    if arg == "--watch" {
        if let Err(error) = watch().await {
            println!("!{}", error.to_string().replace(['\r', '\n'], " "));
        }
        return Ok(());
    }
    if arg == "--scan" {
        timeout(Duration::from_secs(15), find(None)).await??;
        return Ok(());
    }
    let profile = if arg == "--profile" {
        let data = args.next().ok_or("missing profile")?;
        Some(Profile::parse(data.as_bytes())?)
    } else if arg == "--inspect" {
        None
    } else {
        Some(Profile::parse(std::fs::File::open(arg)?)?)
    };
    let target = profile
        .as_ref()
        .map(|p| p.device.clone())
        .or_else(|| args.next())
        .ok_or("missing device")?;
    let (adapter, device) = timeout(Duration::from_secs(30), async {
        let (adapter, d) = find(Some(&target)).await?.ok_or("device not found")?;
        if !d.is_connected().await? {
            d.connect_with_timeout(Duration::from_secs(12))
                .await
                .map_err(|e| format!("GATT connect: {e}"))?;
        }
        if !d.is_connected().await? {
            return Err("GATT connect: device is not connected after connect".into());
        }
        d.discover_services()
            .await
            .map_err(|e| format!("GATT discovery: {e}"))?;
        Result::Ok((adapter, d))
    })
    .await??;
    let result = if let Some(p) = profile {
        bridge(&adapter, &device, &p).await
    } else {
        for c in device.characteristics() {
            println!(
                "{}",
                serde_json::json!({"service":c.service_uuid,"characteristic":c.uuid,"properties":format!("{:?}",c.properties),
                "notify":c.properties.intersects(Flags::NOTIFY | Flags::INDICATE),
                "write":c.properties.contains(Flags::WRITE),
                "fast":c.properties.contains(Flags::WRITE_WITHOUT_RESPONSE)})
            );
        }
        Ok(())
    };
    if let Err(e) = &result {
        eprintln!("{e}");
    }
    let _ = timeout(Duration::from_secs(2), device.disconnect()).await;
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../../example.json");
    #[test]
    fn bounded_profiles() {
        for (field, invalid) in [
            ("chunk", serde_json::json!(0)),
            ("chunk", serde_json::json!(513)),
            ("pair", serde_json::json!(true)),
            ("interval_ms", serde_json::json!(1001)),
        ] {
            let mut profile: serde_json::Value = serde_json::from_str(SAMPLE).unwrap();
            profile[field] = invalid;
            assert!(Profile::parse(profile.to_string().as_bytes()).is_err());
        }
        let oversized = format!("{SAMPLE}{}", " ".repeat(4096));
        assert!(Profile::parse(oversized.as_bytes()).is_err());
        let crlf = SAMPLE.lines().collect::<Vec<_>>().join("\r\n");
        assert!(Profile::parse(crlf.as_bytes()).is_ok());
    }
    #[test]
    fn mtu_and_profile_both_limit_fragments() {
        let p = Profile::parse(SAMPLE.as_bytes()).unwrap();
        assert_eq!(p.fragment(23).unwrap(), 20);
        assert_eq!(p.fragment(16).unwrap(), 13);
        assert_eq!(p.fragment(517).unwrap(), 20);
        assert!(p.fragment(3).is_err());
    }
    #[test]
    fn check_service_and_write_mode() {
        let mut p = Profile::parse(SAMPLE.as_bytes()).unwrap();
        let mut c = Characteristic {
            service_uuid: p.service,
            uuid: p.rx,
            properties: Flags::WRITE_WITHOUT_RESPONSE | Flags::NOTIFY,
            descriptors: Default::default(),
        };
        assert!(p.endpoints(std::slice::from_ref(&c)).is_ok());
        assert!(p.endpoints(&[c.clone(), c.clone()]).is_err());
        p.response = true;
        assert!(p.endpoints(std::slice::from_ref(&c)).is_err());
        c.service_uuid = Uuid::nil();
        c.properties |= Flags::WRITE;
        assert!(p.endpoints(&[c]).is_err());
    }
}
