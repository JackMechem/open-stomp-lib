//! A library for the SORAN Dual Stomp (Lite) guitar multi-effects pedal over USB-MIDI.
//!
//! The protocol was reverse engineered from the vendor's *Stomp Manager* app; `docs/` in the
//! repository describes it in full (the Library section, `docs/library/`, is the guide to this crate).
//! The crate has two layers:
//!
//! * **Protocol** (always available, no I/O, no dependencies): [`pack`] (8-in-7 bitstream),
//!   [`midi`] (message parsing, SysEx framing, stream reassembly, request and command builders),
//!   [`catalog`] (modules, models, parameters), [`records`] (preset and settings records),
//!   [`state`] (a model of the pedal that every message is applied to), [`queue`] (the
//!   one-request-at-a-time pacing the pedal needs), [`upload`] (user AMP/IR upload framing) and
//!   [`capture`] (capture log reader).
//! * **NAM** (feature `nam`, on by default): [`nam`] loads and runs Neural Amp Modeler `.nam`
//!   models and converts them into the pedal's user AMP format, as the official app does.
//! * **Device** (feature `device`, on by default): [`device`] runs a background engine that finds
//!   the pedal, connects, performs the startup sync, sends edits and reports everything that
//!   happens, or replays a capture log instead of a real pedal.
//!
//! ```no_run
//! # #[cfg(feature = "device")] {
//! use open_stomp::device::{Config, Device, Update};
//! use open_stomp::DeviceState;
//!
//! let dev = Device::spawn(Config::default()); // finds and connects to the pedal by itself
//! let mut state = DeviceState::default();
//! while let Ok(update) = dev.recv() {
//!     match update {
//!         Update::Reset => state = DeviceState::default(),
//!         Update::Message { origin, bytes, .. } => {
//!             let ev = state.apply(&bytes, origin);
//!             println!("{:8} {} = {}", ev.category.label(), ev.subject, ev.value);
//!         }
//!         _ => {}
//!     }
//! }
//! // and to control it: dev.select_preset(4); dev.set_param(Module::Amp, 0, 100); ...
//! # }
//! ```
//!
//! Tested against the Dual Stomp Lite on firmware V1.1.1. The capture logs in `captures/logs/`
//! are the test vectors.

#[cfg(feature = "ble")]
pub mod ble;
pub mod blemidi;
pub mod capture;
pub mod catalog;
pub mod ir;
#[cfg(feature = "device")]
pub mod device;
pub mod midi;
#[cfg(feature = "nam")]
pub mod nam;
pub mod pack;
pub mod queue;
pub mod records;
pub mod state;
pub mod upload;

pub use catalog::Module;
pub use midi::{Assembler, Msg};
pub use records::{Preset, Settings};
pub use state::{Category, DeviceState, Event, Origin};

/// USB vendor and product id of the pedal (`3962:2000`, "JME STOMPBOX").
pub const USB_ID: (u16, u16) = (0x3962, 0x2000);

/// Whether a MIDI port name belongs to the pedal. Matches what the official app matches
/// (`.*JME.*`, `.*SORAN AMPEY.*`) plus the product name, ignoring case.
pub fn is_stomp_port(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    n.contains("JME") || n.contains("SORAN") || n.contains("STOMPBOX")
}

/// Suffix of the port name the engine gives a pedal found over Bluetooth LE MIDI (feature `ble`):
/// `"JME STOMPBOX (Bluetooth)"`.
pub const BLE_PORT_SUFFIX: &str = " (Bluetooth)";

/// Whether a port name is a pedal found over Bluetooth (see [`BLE_PORT_SUFFIX`]).
pub fn is_ble_port(name: &str) -> bool {
    name.ends_with(BLE_PORT_SUFFIX)
}

/// Whether a port is the one BlueZ's MIDI plugin makes for a pedal connected over Bluetooth
/// (Linux): `"JME STOMPBOX:JME STOMPBOX Bluetooth 128:0"` as ALSA lists it. It only exists while
/// the Bluetooth link is up, so it is never taken for a USB connection.
pub fn is_bluez_port(name: &str) -> bool {
    let base = alsa_base(name);
    base.ends_with(" Bluetooth") && is_stomp_port(base)
}

/// A MIDI port name without ALSA's trailing "client:port" numbers.
pub(crate) fn alsa_base(name: &str) -> &str {
    match name.rsplit_once(' ') {
        Some((base, ids)) if ids.split(':').count() == 2 && ids.split(':').all(|n| n.parse::<u32>().is_ok()) => base,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn port_names() {
        for n in ["JME STOMPBOX MIDI 1", "JME STOMPBOX:JME STOMPBOX MIDI 1 24:0", "jme stompbox"] {
            assert!(super::is_stomp_port(n), "{n}");
        }
        assert!(!super::is_stomp_port("IAC Driver Bus 1"));
        assert!(super::is_stomp_port("JME STOMPBOX (Bluetooth)") && super::is_ble_port("JME STOMPBOX (Bluetooth)"));
        assert!(!super::is_ble_port("JME STOMPBOX MIDI 1"));
        assert!(super::is_bluez_port("JME STOMPBOX:JME STOMPBOX Bluetooth 128:0"));
        assert!(super::is_bluez_port("JME STOMPBOX Bluetooth"));
        for n in ["JME STOMPBOX MIDI 1", "JME STOMPBOX:JME STOMPBOX MIDI 1 24:0", "JME STOMPBOX (Bluetooth)", "Keyboard:Keyboard Bluetooth 130:0"] {
            assert!(!super::is_bluez_port(n), "{n}");
        }
        // the Open Stomp custom firmware's Bluetooth name isn't a stock pedal's
        assert!(!super::is_stomp_port("Open Stomp") && !super::is_bluez_port("Open Stomp:Open Stomp Bluetooth 128:0"));
        assert_eq!(super::alsa_base("Open Stomp:Open Stomp Bluetooth 128:0"), "Open Stomp:Open Stomp Bluetooth");
        assert_eq!(super::alsa_base("Open Stomp Bluetooth"), "Open Stomp Bluetooth");
    }
}
