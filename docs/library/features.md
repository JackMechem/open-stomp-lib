# Feature flags

The `open-stomp` crate's Cargo features: what each one adds, what it pulls in, and how to turn them off. All three are on by default.

## The features

| Feature | Default | Adds | Pulls in |
|---|---|---|---|
| `device` | On | `open_stomp::device`: the connection engine (port scan, auto-connect, startup sync, request pacing, edits, uploads, capture replay) | [`midir`](https://crates.io/crates/midir) (ALSA on Linux, CoreMIDI on macOS, WinMM on Windows); `core-foundation-sys` on macOS |
| `ble` | On | Bluetooth LE MIDI: the engine also finds and connects to the pedal wirelessly ([Bluetooth](/library/connecting#bluetooth)). Turns on `device` | [`btleplug`](https://crates.io/crates/btleplug) (CoreBluetooth, BlueZ, WinRT), `tokio`, `futures-util`, `uuid` |
| `nam` | On | `open_stomp::nam`: load, run and convert `.nam` models; `ir::convert_optimised` and `ir::Method::Optimised`; `Device::import_nam_file*` | `serde_json`, `rustfft` |

Without any of them you get the protocol layer alone: parsing, building and state tracking, with no MIDI I/O (only `ir` reads WAV files) and no dependencies.

## Choosing features

::: code-group

```toml [Everything (default)]
[dependencies]
open-stomp = { git = "https://github.com/JackMechem/open-stomp-lib", tag = "v0.8.0" }
```

```toml [Protocol only]
[dependencies]
open-stomp = { git = "https://github.com/JackMechem/open-stomp-lib", tag = "v0.8.0", default-features = false }
```

```toml [USB engine, no Bluetooth]
[dependencies]
open-stomp = { git = "https://github.com/JackMechem/open-stomp-lib", tag = "v0.8.0", default-features = false, features = ["device", "nam"] }
```

```toml [NAM conversion only]
[dependencies]
open-stomp = { git = "https://github.com/JackMechem/open-stomp-lib", tag = "v0.8.0", default-features = false, features = ["nam"] }
```

:::

## What each build has

| | No features | `nam` | `device` | `device` + `ble` |
|---|---|---|---|---|
| `pack`, `midi`, `catalog`, `records`, `state`, `queue`, `upload`, `capture`, `blemidi` | Yes | Yes | Yes | Yes |
| `ir` (WAV, resampling, the official conversion) | Yes | Yes | Yes | Yes |
| `ir::convert_optimised` | | Yes | | |
| `nam` | | Yes | | |
| `device::Device` | | | Yes | Yes |
| `Device::import_nam_file*` | | | With `nam` | With `nam` |
| `Device::import_ir_file` default | | | Official conversion (optimised with `nam`) | Same |
| Bluetooth pedal | | | | Yes |
| `ble::Ble` (the Bluetooth link, also for other devices) | | | | Yes |

- **`Config::bluetooth`** exists with or without `ble`, but is ignored without it.
- **`Device::import_ir_file`** uses the optimised conversion when `nam` is on, and the official one otherwise.

## System requirements

| Feature | Linux | macOS, Windows |
|---|---|---|
| `device` | ALSA headers: `libasound2-dev` (Debian/Ubuntu), `alsa-lib-devel` (Fedora) | Nothing |
| `ble` | D-Bus headers: `libdbus-1-dev` / `dbus-devel`; BlueZ at run time | Nothing (macOS asks for Bluetooth permission on first use) |
| `nam` | Nothing | Nothing |

Rust 1.88 or newer for all of them.

## Examples and features

Some examples need a feature:

| Example | Needs |
|---|---|
| `monitor`, `ports` | `device` |
| `ble_check` | `ble` |
| `nam_convert`, `nam_check`, `nam_optimise`, `nam_render`, `nam_level`, `ir_compare` | `nam` |
| `decode`, `ir_check`, `ir_capture_check`, `ir_test_files` | Nothing |

## Python

The Python package is built with every feature: the engine, Bluetooth and NAM conversion are always there. On Linux, building it from source needs both the ALSA and D-Bus headers.

## API docs

The [Rust API reference](https://open-stomp.dev/api/open_stomp/) is built with all features on. Locally, `cargo doc --open` builds it with the features you have enabled.
