//! Bluetooth LE MIDI link for the engine (feature `ble`): the pedal's Wireless mode.
//!
//! A background thread runs btleplug on a small tokio runtime. It scans for pedals advertising
//! the BLE-MIDI service, connects on request, and turns notifications back into MIDI bytes for
//! the engine ([`blemidi`] does the framing). The engine sees a Bluetooth pedal as
//! one more port, named `"<name> (Bluetooth)"`.
//!
//! Linux: when BlueZ is built with its MIDI plugin (Ubuntu, NixOS), the plugin claims the pedal's
//! BLE-MIDI service as soon as it connects. BlueZ still lets other apps subscribe to it, but refuses
//! their writes (`org.bluez.Error.NotAuthorized`). The plugin makes its own ALSA MIDI port for the
//! pedal, `"<name> Bluetooth"`, and its writes do go through. So on that refusal the link sends
//! through that port instead, still paced, and keeps receiving through its own subscription.
//!
//! The engine's link takes the stock pedal's names ([`is_stomp_port`]). [`Ble::spawn_for`] runs the same link for
//! other BLE-MIDI devices, chosen by name: the Open Stomp Manager uses it for a pedal running the Open Stomp custom
//! firmware ("Open Stomp"), which the engine leaves alone. Each link has its own btleplug session; BlueZ, CoreBluetooth
//! and WinRT keep their scans and connections apart.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self as std_mpsc, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use btleplug::api::{Central, CentralEvent, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::{Adapter, Manager, Peripheral, PeripheralId};
use futures_util::stream::{Stream, StreamExt};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use uuid::Uuid;

use crate::blemidi::{self, Decoder, MIN_PACKET};
use crate::{BLE_PORT_SUFFIX, is_stomp_port};

/// How long a pedal stays listed after its last advertisement.
const STALE: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Minimum time between messages to the pedal. Its BLE module feeds the DSP over a serial link,
/// and an unpaced burst (61 CCs at once) froze the pedal. The official app sends CCs at ≥ 11 ms
/// (typically 16 ms, one per frame) over USB.
const GAP: Duration = Duration::from_millis(15);

/// What the link reports to the engine (or to the `events` callback of [`Ble::spawn_for`]).
pub enum Event {
    /// Pedals currently in range (port names).
    Ports(Vec<String>),
    /// MIDI bytes from the pedal (whole messages).
    Input(Vec<u8>),
    /// The connection dropped, with the reason when one is known.
    Lost(Option<String>),
    /// The pedal connects but nothing can be sent to it, and retrying won't change that.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Blocked(String),
    /// Something to show in the activity log.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Note(String),
    /// Bluetooth can't be used (no adapter, no permission); reported once.
    Unavailable(String),
}

enum Cmd {
    Connect(String, std_mpsc::Sender<Result<(), String>>),
    Disconnect,
    Send(Vec<Vec<u8>>),
}

/// Handle to the link thread. Dropping it stops the thread and disconnects.
pub struct Ble {
    tx: UnboundedSender<Cmd>,
    thread: Option<JoinHandle<()>>,
}

impl Ble {
    /// `client` names the MIDI client used for BlueZ's port (Linux, see the module docs).
    pub(crate) fn spawn(client: String, events: impl Fn(Event) + Send + 'static) -> Ble {
        Ble::spawn_for(client, is_stomp_port, events)
    }

    /// A link for the BLE-MIDI devices whose advertised name `accepts` takes (also given the name of BlueZ's MIDI
    /// port for one, `"<name>:<name> Bluetooth"`, Linux). They are listed in [`Event::Ports`] as `"<name> (Bluetooth)"`
    /// and connected to by that name. `client` names the MIDI client used for BlueZ's port (see the module docs).
    pub fn spawn_for(client: String, accepts: fn(&str) -> bool, events: impl Fn(Event) + Send + 'static) -> Ble {
        let (tx, rx) = unbounded_channel();
        let thread = thread::Builder::new()
            .name("open-stomp-ble".into())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                    Ok(rt) => rt,
                    Err(e) => return events(Event::Unavailable(e.to_string())),
                };
                rt.block_on(Link::run(rx, client, accepts, &events));
            })
            .expect("spawn ble thread");
        Ble { tx, thread: Some(thread) }
    }

    /// Connect to a pedal by port name; blocks until connected or failed.
    pub fn connect(&self, port: &str) -> Result<(), String> {
        let (tx, rx) = std_mpsc::channel();
        self.tx.send(Cmd::Connect(port.to_owned(), tx)).map_err(|_| "Bluetooth stopped".to_owned())?;
        rx.recv_timeout(CONNECT_TIMEOUT + Duration::from_secs(5))
            .unwrap_or_else(|_| Err("Bluetooth connect timed out".into()))
    }

    pub fn disconnect(&self) {
        let _ = self.tx.send(Cmd::Disconnect);
    }

    /// Send whole MIDI messages, in order.
    pub fn send(&self, msgs: Vec<Vec<u8>>) -> bool {
        self.tx.send(Cmd::Send(msgs)).is_ok()
    }
}

impl Drop for Ble {
    fn drop(&mut self) {
        // closing the channel ends the link loop, which disconnects
        let (tx, _) = unbounded_channel();
        drop(std::mem::replace(&mut self.tx, tx));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Connected {
    peripheral: Peripheral,
    characteristic: Characteristic,
    max_packet: usize,
    /// The pedal's Bluetooth name (BlueZ names its MIDI port after it).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    name: String,
    /// Linux: BlueZ's MIDI plugin has claimed the pedal, so messages go out through its port.
    #[cfg(target_os = "linux")]
    bluez: Option<midir::MidiOutputConnection>,
}

/// Why a send failed.
enum SendError {
    Lost(String),
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Blocked(String),
}

struct Link {
    adapter: Adapter,
    service: Uuid,
    characteristic: Uuid,
    /// Pedals seen advertising: id -> (port name, last seen).
    seen: HashMap<PeripheralId, (String, Instant)>,
    listed: Vec<String>,
    conn: Option<Connected>,
    decoder: Decoder,
    start: Instant,
    /// Messages waiting for their turn (see [`GAP`]).
    pending: VecDeque<Vec<u8>>,
    next_send: tokio::time::Instant,
    /// MIDI client name for BlueZ's port.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    client: String,
    /// Which devices this link is for, by name.
    accepts: fn(&str) -> bool,
}

type Notifications = std::pin::Pin<Box<dyn Stream<Item = btleplug::api::ValueNotification> + Send>>;

impl Link {
    async fn run(mut rx: UnboundedReceiver<Cmd>, client: String, accepts: fn(&str) -> bool, events: &(impl Fn(Event) + Send)) {
        let service = Uuid::parse_str(blemidi::SERVICE).expect("uuid");
        let characteristic = Uuid::parse_str(blemidi::CHARACTERISTIC).expect("uuid");
        let adapter = async {
            let manager = Manager::new().await.map_err(|e| e.to_string())?;
            let adapters = manager.adapters().await.map_err(|e| e.to_string())?;
            adapters.into_iter().next().ok_or_else(|| "no Bluetooth adapter".to_owned())
        };
        let adapter = match adapter.await {
            Ok(a) => a,
            Err(e) => {
                events(Event::Unavailable(e));
                // keep answering commands so the engine never blocks on a dead link
                while let Some(cmd) = rx.recv().await {
                    if let Cmd::Connect(_, reply) = cmd {
                        let _ = reply.send(Err("Bluetooth is unavailable".into()));
                    }
                }
                return;
            }
        };
        let mut central = match adapter.events().await {
            Ok(s) => s,
            Err(e) => return events(Event::Unavailable(e.to_string())),
        };
        let mut link = Link {
            adapter,
            service,
            characteristic,
            seen: HashMap::new(),
            listed: vec![],
            conn: None,
            decoder: Decoder::default(),
            start: Instant::now(),
            pending: VecDeque::new(),
            next_send: tokio::time::Instant::now(),
            client,
            accepts,
        };
        link.scan(true).await;
        let mut notes: Option<Notifications> = None;
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                cmd = rx.recv() => match cmd {
                    None => break,
                    Some(Cmd::Connect(port, reply)) => {
                        let r = link.connect(&port, events).await;
                        notes = match r {
                            Ok(n) => {
                                let _ = reply.send(Ok(()));
                                Some(n)
                            }
                            Err(e) => {
                                let _ = reply.send(Err(e));
                                None
                            }
                        };
                    }
                    Some(Cmd::Disconnect) => {
                        notes = None;
                        link.disconnect().await;
                    }
                    Some(Cmd::Send(msgs)) => {
                        if link.conn.is_some() {
                            for m in msgs {
                                link.enqueue(m);
                            }
                        }
                    }
                },
                _ = tokio::time::sleep_until(link.next_send), if !link.pending.is_empty() => {
                    let m = link.pending.pop_front().expect("pending");
                    link.next_send = tokio::time::Instant::now() + GAP;
                    if let Err(e) = link.send(&[m], events).await {
                        notes = None;
                        link.disconnect().await;
                        events(match e {
                            SendError::Lost(why) => Event::Lost(Some(why)),
                            SendError::Blocked(why) => Event::Blocked(why),
                        });
                    }
                }
                n = next_note(&mut notes) => match n {
                    Some(n) if n.uuid == link.characteristic => {
                        let bytes: Vec<u8> = link.decoder.push(&n.value).concat();
                        if !bytes.is_empty() {
                            events(Event::Input(bytes));
                        }
                    }
                    Some(_) => {}
                    None => {
                        notes = None;
                        link.disconnect().await;
                        events(Event::Lost(None));
                    }
                },
                e = central.next() => match e {
                    // BlueZ (btleplug 0.13) never sends DeviceUpdated, and DeviceDiscovered only when it first makes the
                    // device's object, which outlives a connection: a later advertisement only shows as an RSSI update.
                    // Without these a pedal disconnected once (or known to BlueZ before the scan) dropped out of the
                    // list after STALE and was never listed again.
                    Some(
                        CentralEvent::DeviceDiscovered(id)
                        | CentralEvent::DeviceUpdated(id)
                        | CentralEvent::RssiUpdate { id, .. }
                        | CentralEvent::ServicesAdvertisement { id, .. }
                        | CentralEvent::ServiceDataAdvertisement { id, .. }
                        | CentralEvent::ManufacturerDataAdvertisement { id, .. },
                    ) => link.saw(id).await,
                    Some(CentralEvent::DeviceDisconnected(id)) => {
                        if link.conn.as_ref().is_some_and(|c| c.peripheral.id() == id) {
                            notes = None;
                            link.disconnect().await;
                            events(Event::Lost(None));
                        }
                    }
                    Some(_) => {}
                    None => break,
                },
                _ = tick.tick() => {}
            }
            link.expire();
            let ports = link.ports();
            if ports != link.listed {
                link.listed = ports.clone();
                events(Event::Ports(ports));
            }
        }
        link.disconnect().await;
        let _ = link.adapter.stop_scan().await;
    }

    async fn scan(&self, on: bool) {
        let _ = if on {
            self.adapter.start_scan(ScanFilter { services: vec![self.service] }).await
        } else {
            self.adapter.stop_scan().await
        };
    }

    async fn saw(&mut self, id: PeripheralId) {
        // (advertisements come many times a second: a listed pedal is looked at again once a second at most)
        if let Some((_, at)) = self.seen.get(&id)
            && at.elapsed() < Duration::from_secs(1)
        {
            return;
        }
        let Ok(p) = self.adapter.peripheral(&id).await else {
            return;
        };
        let Ok(Some(props)) = p.properties().await else {
            return;
        };
        let name = props.local_name.unwrap_or_default();
        if props.services.contains(&self.service) && (self.accepts)(&name) {
            self.seen.insert(id, (format!("{name}{BLE_PORT_SUFFIX}"), Instant::now()));
        }
    }

    fn expire(&mut self) {
        let connected = self.conn.as_ref().map(|c| c.peripheral.id());
        self.seen.retain(|id, (_, at)| Some(id) == connected.as_ref() || at.elapsed() < STALE);
    }

    fn ports(&self) -> Vec<String> {
        let mut v: Vec<String> = self.seen.values().map(|(n, _)| n.clone()).collect();
        v.sort();
        v.dedup();
        v
    }

    async fn connect(&mut self, port: &str, events: &impl Fn(Event)) -> Result<Notifications, String> {
        self.disconnect().await;
        let id = self.seen.iter().find(|(_, (n, _))| n == port).map(|(id, _)| id.clone());
        let id = id.ok_or_else(|| format!("“{port}” is not in range"))?;
        let p = self.adapter.peripheral(&id).await.map_err(|e| e.to_string())?;
        self.scan(false).await;
        let mut r = self.attach(&p).await;
        // BlueZ refuses a connect while an earlier one to the device is still pending (one cut short by a timeout
        // or by the app quitting): disconnecting cancels it, then once more
        if matches!(&r, Err(e) if e.contains("InProgress")) {
            events(Event::Note(format!("Bluetooth: a connection to “{port}” was already pending: cancelling it and trying again")));
            let _ = p.disconnect().await;
            tokio::time::sleep(Duration::from_secs(1)).await;
            r = self.attach(&p).await;
        }
        match r {
            Ok((characteristic, notes, max_packet)) => {
                let name = port.strip_suffix(BLE_PORT_SUFFIX).unwrap_or(port).to_owned();
                self.conn = Some(Connected {
                    peripheral: p,
                    characteristic,
                    max_packet,
                    name,
                    #[cfg(target_os = "linux")]
                    bluez: None,
                });
                self.decoder = Decoder::default();
                Ok(notes)
            }
            Err(e) => {
                let _ = p.disconnect().await;
                self.scan(true).await;
                Err(e)
            }
        }
    }

    /// Connect to `p` and subscribe to its BLE-MIDI characteristic: the characteristic, its notifications and the
    /// largest packet.
    async fn attach(&self, p: &Peripheral) -> Result<(Characteristic, Notifications, usize), String> {
        // (the Debug form names BlueZ's error, e.g. org.bluez.Error.InProgress; the Display form may not)
        let why = |e: btleplug::Error| {
            let d = format!("{e:?}");
            match d.split(|c: char| !(c.is_alphanumeric() || c == '.')).find(|w| w.starts_with("org.bluez.Error.")) {
                Some(name) if !e.to_string().contains(name) => format!("{e} ({name})"),
                _ => e.to_string(),
            }
        };
        tokio::time::timeout(CONNECT_TIMEOUT, async {
            if !p.is_connected().await.unwrap_or(false) {
                p.connect().await?;
            }
            p.discover_services().await
        })
        .await
        .map_err(|_| "timed out".to_owned())?
        .map_err(why)?;
        let c = p
            .characteristics()
            .into_iter()
            .find(|c| c.uuid == self.characteristic)
            .ok_or_else(|| "the pedal has no BLE-MIDI characteristic".to_owned())?;
        p.subscribe(&c).await.map_err(why)?;
        let notes = p.notifications().await.map_err(why)?;
        // ATT MTU minus the 3-byte write header
        let max_packet = (p.mtu() as usize).saturating_sub(3).max(MIN_PACKET);
        Ok((c, notes, max_packet))
    }

    /// Queue a message. A CC that only replaces the value of the CC queued just before it
    /// (a slider drag) overwrites it, so a fast drag can't build a backlog.
    fn enqueue(&mut self, m: Vec<u8>) {
        let is_cc = |x: &[u8]| x.len() == 3 && x[0] & 0xF0 == 0xB0;
        if is_cc(&m)
            && let Some(last) = self.pending.back_mut()
            && is_cc(last)
            && last[..2] == m[..2]
        {
            *last = m;
            return;
        }
        self.pending.push_back(m);
    }

    async fn disconnect(&mut self) {
        self.pending.clear();
        if let Some(c) = self.conn.take() {
            let _ = c.peripheral.disconnect().await;
            self.scan(true).await;
        }
    }

    /// Write messages as BLE-MIDI packets (or through BlueZ's port, see the module docs).
    async fn send(&mut self, msgs: &[Vec<u8>], events: &impl Fn(Event)) -> Result<(), SendError> {
        let Some(c) = &mut self.conn else { return Err(SendError::Lost("not connected".into())) };
        #[cfg(target_os = "linux")]
        if let Some(out) = &mut c.bluez {
            return bluez::send(out, msgs);
        }
        let ts = (self.start.elapsed().as_millis() & 0x1FFF) as u16;
        for packet in blemidi::encode(msgs, ts, c.max_packet) {
            if let Err(e) = c.peripheral.write(&c.characteristic, &packet, WriteType::WithoutResponse).await {
                // refused before anything went out: the whole message goes through BlueZ's port
                #[cfg(target_os = "linux")]
                if bluez::refused(&e) {
                    let out = c.bluez.insert(bluez::open(&self.client, &c.name, self.accepts).await.map_err(SendError::Blocked)?);
                    events(Event::Note(
                        "BlueZ's MIDI plugin has claimed the pedal: sending through its MIDI port instead".into(),
                    ));
                    return bluez::send(out, msgs);
                }
                #[cfg(not(target_os = "linux"))]
                let _ = events;
                return Err(SendError::Lost(e.to_string()));
            }
        }
        Ok(())
    }
}

/// Linux: BlueZ's MIDI plugin and the port it makes for the pedal.
#[cfg(target_os = "linux")]
mod bluez {
    use midir::{MidiOutput, MidiOutputConnection};

    use super::SendError;
    use crate::alsa_base;

    /// How long to look for the plugin's port; it appears as the link comes up.
    const WAIT: std::time::Duration = std::time::Duration::from_secs(2);

    const BLOCKED: &str = "BlueZ's MIDI plugin has claimed the pedal and refuses writes from other apps \
        (org.bluez.Error.NotAuthorized), and its own MIDI port for the pedal wasn't found. \
        Start bluetoothd with --noplugin=midi: https://open-stomp.dev/manager/troubleshooting#bluetooth-on-linux";

    /// Whether a failed write was BlueZ refusing it because a plugin claimed the service.
    pub fn refused(e: &btleplug::Error) -> bool {
        format!("{e:?}").contains("org.bluez.Error.NotAuthorized")
    }

    /// Connect to the plugin's port for the pedal named `name` (`accepts`: the link's device names).
    pub async fn open(client: &str, name: &str, accepts: fn(&str) -> bool) -> Result<MidiOutputConnection, String> {
        let is_bluez_port = |n: &str| {
            let base = alsa_base(n);
            base.ends_with(" Bluetooth") && accepts(base)
        };
        let until = tokio::time::Instant::now() + WAIT;
        loop {
            let out = MidiOutput::new(client).map_err(|e| format!("{BLOCKED} ({e})"))?;
            let ports = out.ports();
            let names: Vec<String> = ports.iter().map(|p| out.port_name(p).unwrap_or_default()).collect();
            let found = names
                .iter()
                .position(|n| is_bluez_port(n) && n.starts_with(&format!("{name}:")))
                .or_else(|| {
                    // a single pedal whose BlueZ name differs from its advertised one
                    let mut all = names.iter().enumerate().filter(|(_, n)| is_bluez_port(n));
                    match (all.next(), all.next()) {
                        (Some((i, _)), None) => Some(i),
                        _ => None,
                    }
                });
            if let Some(i) = found {
                return out.connect(&ports[i], "stomp-out").map_err(|e| format!("{BLOCKED} ({e})"));
            }
            if tokio::time::Instant::now() >= until {
                return Err(BLOCKED.into());
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    pub fn send(out: &mut MidiOutputConnection, msgs: &[Vec<u8>]) -> Result<(), SendError> {
        for m in msgs {
            out.send(m).map_err(|e| SendError::Lost(format!("BlueZ's MIDI port: {e}")))?;
        }
        Ok(())
    }
}

async fn next_note(notes: &mut Option<Notifications>) -> Option<btleplug::api::ValueNotification> {
    match notes {
        Some(n) => n.next().await,
        None => std::future::pending().await,
    }
}

/// Engine-side sender for link events.
pub(crate) fn forward<T: Send + 'static>(tx: Sender<T>, wrap: fn(Event) -> T) -> impl Fn(Event) + Send + 'static {
    move |e| {
        let _ = tx.send(wrap(e));
    }
}
