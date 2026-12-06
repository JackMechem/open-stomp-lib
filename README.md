# open-stomp

**An open-source library for the SORAN Dual Stomp Lite guitar pedal.**

[![CI](https://github.com/JackMechem/open-stomp-lib/actions/workflows/ci.yml/badge.svg)](https://github.com/JackMechem/open-stomp-lib/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/JackMechem/open-stomp-lib)](https://github.com/JackMechem/open-stomp-lib/releases)
[![Docs](https://img.shields.io/badge/docs-site-blue)](https://jackmechem.github.io/open-stomp-lib/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

Version **0.7.1** · Rust and Python · Linux, macOS, Windows ·
[Documentation](https://jackmechem.github.io/open-stomp-lib/) · [Changelog](CHANGELOG.md)

`open-stomp` speaks the pedal's USB-MIDI and Bluetooth MIDI protocol, which was reverse engineered from the
vendor's *Stomp Manager* app. It reads and edits presets, follows everything happening on the pedal, and imports
NAM amp models and cab IRs with conversions that sound closer to the original than the official app's. This
repository also holds the full protocol documentation.

The desktop editor [Open Stomp Manager](https://github.com/JackMechem/open-stomp-manager) is built on it.

## Compatibility

| Pedal | Status |
|---|---|
| SORAN Dual Stomp Lite | Tested (firmware V1.1.1, USB and Bluetooth) |
| Strich Master Tone | Tested by [Matt Garman](https://github.com/matt-garman) (firmware V1.1.0, USB and Bluetooth). A rebranded Dual Stomp Lite. |
| SORAN Dual Stomp | Tested (firmware V1.1.1, USB). The expression pedal works on the pedal but isn't sent over USB, so it can't be shown or set. |
| SORAN Tiny Stomp | Tested (firmware V1.1.1, USB) |

Any pedal that shows up as USB `3962:2000` "JME STOMPBOX" is likely the same hardware. Tried the library with another pedal or
firmware? Please send a [hardware report](https://github.com/JackMechem/open-stomp-lib/issues/new?template=hardware_report.yml).
More on the [compatibility page](https://jackmechem.github.io/open-stomp-lib/compatibility).

## Features

- **Full protocol:** parse and build every message the official app sends or receives: live CC/PC control,
  vendor SysEx, and the packed preset and settings records.
- **State tracking:** `DeviceState` follows all 99 presets, the live sound, looper, drum machine, tuner, settings
  and user slots, and describes each message in plain English (`AMP · Mar J800 · GAIN = 64`).
- **Connection engine:** finds the pedal, connects, follows hotplug, runs the startup sync and paces requests the
  way the pedal needs. Works over USB and Bluetooth LE.
- **NAM and IR import:** converts `.nam` models and WAV cab IRs for the pedal's user slots
  ([results](#nam-and-ir-conversion)).
- **Develop without a pedal:** replay recorded sessions through the real engine.
- **Python bindings:** the same library from Python, fully typed.

The protocol layer has no I/O and no dependencies, so it can be used with any MIDI transport.

## Installation

The crate isn't on crates.io yet. Add it from GitHub:

```toml
[dependencies]
open-stomp = { git = "https://github.com/JackMechem/open-stomp-lib", tag = "v0.7.1" }
```

To follow releases instead of pinning one, use `branch = "stable"` (newest release) or `branch = "unstable"`
(newest release or pre-release); `cargo update` then moves you forward.

For Python ≥ 3.9, download the wheel for your platform from
[Releases](https://github.com/JackMechem/open-stomp-lib/releases) and `pip install` it, or build from a checkout:

```sh
pip install ./bindings/python
```

**Requirements:** Rust 1.88 or newer. On Linux, install the ALSA and D-Bus headers
(`libasound2-dev libdbus-1-dev` on Debian/Ubuntu, `alsa-lib-devel dbus-devel` on Fedora). macOS and Windows need
nothing extra. The pedal is class compliant, so no driver is needed on any OS.

| Feature | Default | Adds |
|---|---|---|
| `device` | ✓ | The connection engine (MIDI through [`midir`](https://crates.io/crates/midir)) |
| `ble` | ✓ | Bluetooth LE MIDI ([`btleplug`](https://crates.io/crates/btleplug)) |
| `nam` | ✓ | NAM model loading, inference and conversion; optimised IR conversion |

`default-features = false` gives the protocol layer alone.

## Quick start

```rust
use open_stomp::device::{Config, Device, Update};
use open_stomp::{DeviceState, Module};

let dev = Device::spawn(Config::default()); // finds and connects to the pedal by itself

// Print everything that happens on the pedal:
let mut state = DeviceState::default();
let mut edited = false;
while let Ok(update) = dev.recv() {
    match update {
        Update::Reset => state = DeviceState::default(),
        Update::Message { origin, bytes, .. } => {
            let ev = state.apply(&bytes, origin);
            println!("{:8} {} = {}", ev.category.label(), ev.subject, ev.value);
        }
        // Once the startup sync is done, change the live sound (nothing is stored until you save):
        Update::Sync { total: 0, .. } if !edited && state.firmware.is_some() => {
            edited = true;
            dev.select_preset(4);               // P05
            dev.set_head(Module::Amp, 8, true); // AMP on, model 8 (Mar J800)
            dev.set_param(Module::Amp, 0, 100); // GAIN = 100
        }
        _ => {}
    }
}
```

Commands sent before the pedal is connected are refused, so edits wait for the sync to finish
([connecting](https://jackmechem.github.io/open-stomp-lib/library/connecting)).

The same in Python:

```python
from open_stomp import Device, DeviceState

state = DeviceState()
with Device() as dev:
    for update in dev:
        if ev := state.feed(update):
            print(ev)                        # AMP      Mar J800 · GAIN = 64
```

No pedal? Replay a recorded session:

```sh
git clone https://github.com/JackMechem/open-stomp-lib && cd open-stomp-lib
cargo run --example monitor -- --replay captures/logs/01-main-session.log --speed 8
```

With a pedal plugged in, run `cargo run --example monitor` (add `--listen` to never send anything).

## NAM and IR conversion

The pedal can't run a neural network. Each user amp slot holds two 512-tap filters with a fixed saturation curve
between them, and each cab slot plays only the first 384 samples of an IR. Every import is an approximation.

open-stomp fits those filters to the original through a measured simulation of the pedal, instead of copying the
official app's approach. The official app's algorithm is also available, reproduced exactly.

![How far each NAM conversion is from the original model and IR, by frequency](docs/public/images/nam-reamp-difference.png)

A bass DI re-amped through the pedal, compared with the original model and IR in software (rms error; lower is
better):

| | Official app | open-stomp |
|---|---|---|
| Overall tone (40 Hz–10 kHz) | 9.4 dB | **2.1 dB** |
| Low end (40–160 Hz) | 3.0 dB | 3.3 dB |
| Closer to the original | 9% of the recording | **91%** |

Cab IRs improve the same way: 2.1–5.2 dB rms from the full IR, against 5.3–16.1 dB for the official upload.
See the [charts and the full measurements](https://jackmechem.github.io/open-stomp-lib/nam/).

## Status

| | |
|---|---|
| Live control, state tracking, startup sync | Verified on hardware (USB and Bluetooth) |
| NAM and IR import (optimised and official) | Verified on hardware |
| Preset save/rename, settings writes | Byte-identical to the official app; not yet run on hardware |
| LSTM / ConvNet NAM models | Not supported yet |

Writing bad data to a pedal could corrupt presets. Back them up before trying preset or settings writes.

## Documentation

Everything is on the [documentation site](https://jackmechem.github.io/open-stomp-lib/) (sources in [`docs/`](docs/)):

| | |
|---|---|
| [Library](https://jackmechem.github.io/open-stomp-lib/library/) | Rust and Python quick starts, guides to the engine, state, edits, presets and imports |
| [Protocol](https://jackmechem.github.io/open-stomp-lib/protocol/) | Every MIDI CC and SysEx message, the record layouts, and how they were reverse engineered |
| [NAM and IR research](https://jackmechem.github.io/open-stomp-lib/nam/) | How the pedal plays models and IRs, and the measurements on hardware |
| [Open Stomp Manager](https://jackmechem.github.io/open-stomp-lib/manager/) | The desktop app built on this library |
| [API reference](https://jackmechem.github.io/open-stomp-lib/api/open_stomp/) | rustdoc (`cargo doc --open` builds it locally) |

## Contributing

Contributions are welcome, from bug reports and captures from other pedals to code and docs. See
[CONTRIBUTING.md](CONTRIBUTING.md) for setup, tests and how to send a change.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option. Unless you
state otherwise, any contribution you submit is dual-licensed the same way, without additional terms.

The NeuralAmpModelerCore example models in `tests/data/nam` are MIT-licensed by their authors.

## Disclaimer

open-stomp is an independent interoperability project. It is not affiliated with or endorsed by SORAN, NUX/Cherub
or JiYou; product names are trademarks of their owners. This repository contains no vendor binaries or firmware.
Use it at your own risk.
