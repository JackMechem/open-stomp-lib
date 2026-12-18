# Protocol overview

How the SORAN Dual Stomp Lite talks to a computer over USB-MIDI and BLE-MIDI. This section is for you if you are
implementing the protocol yourself, or want to know how it was reverse engineered.

::: info Firmware tested
Everything here was captured on a Dual Stomp Lite on firmware **V1.1.1** with Stomp Manager 1.0.2, unless a page
says otherwise. The [open-stomp library](/library/) implements everything confirmed here except the `0x16` delete-IR write and the
`0x18` looper record write.
:::

## The device

| | |
|---|---|
| Product | SORAN Dual Stomp Lite. The Dual Stomp, the Tiny Stomp and the Strich Master Tone identify the same way and speak the same protocol (see [Compatibility](/compatibility)) |
| USB IDs | VID **`0x3962`**, PID **`0x2000`** |
| USB strings | Manufacturer `SORAN`, product **`JME STOMPBOX`**, serial = a date-like string |
| USB speed | High-speed (480 Mb/s) |
| Firmware tested | **V1.1.1** (the pedal reports `V1.1.1` / `JME-01`) |
| MCU | NXP i.MX RT10xx (Cortex-M7), per firmware strings |
| Vendor | App and firmware are by **NUX** (Cherub): bundle id `com.jiyou.stompManager`, NUX build paths, NUX DFU container |

## USB interfaces

All interfaces are class compliant. There is **no vendor-specific interface**.

| If | Class | Purpose | Linux driver |
|---|---|---|---|
| 0 | Audio Control (UAC2, protocol `0x20`) | Audio interface | `snd-usb-audio` |
| 1, 2 | Audio Streaming (UAC2) | Playback / capture | `snd-usb-audio` |
| 3 | Audio Control (MIDI) | | `snd-usb-audio` |
| 4 | **MIDI Streaming** | **All control traffic** | `snd-usb-audio` → ALSA rawmidi/seq |

- **No driver needed:** everything the editor does goes over standard USB-MIDI. On Linux you need no kernel driver,
  no libusb and no udev rule beyond ALSA access.
- **Port name:** the pedal shows up in `amidi -l` / `aconnect -l` as `JME STOMPBOX`.
- **Firmware updates** use a separate NUX "Device Firmware Updater" over USB **HID** in DFU mode, not MIDI. They are
  out of scope here ([static analysis](/protocol/static-analysis#firmware)).

## Transports

The pedal speaks exactly the same messages over both transports. Only the framing and the timing differ.

| | USB-MIDI | BLE-MIDI |
|---|---|---|
| Available | Always | With **Wireless** on in the pedal settings |
| Name | `JME STOMPBOX` | `JME STOMPBOX` |
| Service / characteristic | | `03b80e5a-ede8-4b33-a751-6ce34ec4c700` / `7772e5db-3868-4112-a1a9-f2669d106bf3` (standard BLE-MIDI) |
| Reply latency | About 1 ms | 40–240 ms (median 95 ms) |
| Pacing | Official app sends CCs ≥ 11 ms apart (typically 16 ms) | **Required:** an unpaced burst (61 CCs back to back) froze the pedal until a power cycle |
| Startup sync | About 320 ms | About 19 s |
| NAM / IR import | About 100 ms of transfer | Works, though the official app doesn't offer it: NAM 10.5 s (62 acked writes), IR 12.4 s |

- **Confirmed over BLE on V1.1.1:** the full startup sync, every live control, preset switching, acked SysEx writes,
  and NAM and IR imports with both slot names read back (`examples/ble_check.rs`).
- **Classic Bluetooth:** the separate "headset" device (A2DP/AVRCP) is the pedal's Bluetooth audio, not MIDI.
- BLE framing and pacing details: [SysEx framing → Bluetooth LE](/protocol/sysex#bluetooth-le).

## Channels

| Direction | MIDI channel | Status bytes |
|---|---|---|
| Pedal → host (reports) | **1** | `B0` (CC), `C0` (PC) |
| Host → pedal (commands) | **2** | `B1` (CC), `C1` (PC) |

Both directions use the **same CC numbers**. The pedal doesn't echo host commands back, so update your own state when
you send one.

## Message families

| Family | Shape | Used for | Reference |
|---|---|---|---|
| **Live control** | CC and Program Change | Every knob, model, on/off, preset switch, looper, drum and tuner report | [MIDI CC reference](/protocol/midi-cc) |
| **Vendor SysEx** | `F0 00 21 7A 70 <cmd> <dir> … F7` | Whole presets, names, settings, looper/drum/tuner records, NAM/IR uploads | [SysEx framing](/protocol/sysex), [Commands](/protocol/commands) |
| **Notifications** | `F0 00 21 7A 70 7E 02 <cmd> 02 … F7` | Pedal-side changes that have no CC (tuner toggled, tempo, chain moved, preset saved) | [Notifications](/protocol/sysex#notifications) |

- **Head CCs:** every module has a head CC = `(off ? 0x40 : 0) | model` plus a block of parameter CCs whose values
  are the 0–100 numbers the app shows.
- **SysEx is request → response:** read (0), write (1), reply (2), ack (3), one request in flight at a time.
- **Large records** are 8-bit structs packed into a 7-bit little-endian bitstream.

## Cheat sheet

| | |
|---|---|
| USB | `3962:2000`, class-compliant UAC2 + USB-MIDI, no vendor interface |
| Channels | Pedal → host on channel 1, host → pedal on channel 2, same CC numbers both ways |
| Head CCs | `(off ? 0x40 : 0) \| model`: OD/FX `0x00`, AMP `0x01`, CAB `0x02`, MOD `0x03`, DLY `0x04`, RVB `0x05`, GATE `0x06`, EQ `0x07` |
| Parameter CCs | OD/FX `0x0C–0F`, GATE `0x08–09`, AMP `0x12–17`, CAB `0x1A–1E`, EQ `0x20–2B`, MOD `0x2C–2F`, DLY `0x30–33`, RVB `0x36–39`; VOL `0x3A`, page `0x3B` |
| Presets | Program Change 0–98 = P01–P99 |
| SysEx | `F0 00 21 7A 70 <cmd> <dir> … F7`; dir 0 read, 1 write, 2 reply, 3 ack; `7E` notify |
| Commands | `09` IR slot, `0B` preset, `0C` edit buffer, `0D` chain order, `10` IR data, `12` name, `14` settings, `15` state, `16` delete IR, `18` looper, `19` drum, `58` user amp (NAM), `6F` tuner |
| Packed records | 7-bit LSB-first bitstream (126 MIDI bytes ↔ 110 struct bytes for a preset) |
| User AMP | 2048 floats uploaded; the pedal runs the first 512 taps of each of its two filters |
| User IRs | 2048 floats uploaded; the pedal plays only the first 384 taps (`ir::PEDAL_IR_TAPS`) |

## The official app

The vendor's editor is what was reverse engineered ([capturing](/protocol/capturing),
[static analysis](/protocol/static-analysis)).

| | |
|---|---|
| App | Stomp Manager 1.0.2 (build 1), macOS universal |
| Framework | **Flutter** (Dart 3.12.2 AOT, obfuscated) |
| MIDI | `flutter_midi_command` (CoreMIDI) |
| BLE | `universal_ble` |
| Native libs | `nux_plugins` (JUCE audio file → 48 kHz WAV for IRs), `imagelib` (NeuralAmpModelerCore: NAM → device format), `nux_helper` (trivial) |
| Linux | The dependency list includes `flutter_midi_command_linux` and `bluez`: the vendor builds for Linux internally but doesn't ship it |

::: details App layout (for reference when building a clone)
- **Left:** preset list P01–P99 with save / import / export icons.
- **Top:** VOL slider, connection indicator, tuner, settings (wrench).
- **Signal chain:** GATE → OD/FX → AMP → CAB → EQ → MOD → DEL → REV → LOOP → DRUM (coloured = on).
- **Edit panel:** module list → model list → parameter sliders and an ON/OFF toggle.
- **Settings:** Input Trim, Global EQ (Bass/Mid/Treble), Wireless, LoopBack, Language, version info.
:::

## In this section

| Page | Contents |
|---|---|
| [MIDI CC reference](/protocol/midi-cc) | Every CC and Program Change: modules, models, parameters, looper, drum, tuner |
| [SysEx framing](/protocol/sysex) | Frame shapes, `dir` values, payload encodings, notifications, pacing, BLE |
| [Commands](/protocol/commands) | Every SysEx command with its read/write/reply forms, the startup handshake, captured write sequences |
| [Preset record](/protocol/preset) | The 110-byte preset layout (`0x0B` / `0x0C`) |
| [Other records](/protocol/records) | Settings, IR and AMP slot info, current state, looper, drum, tuner |
| [NAM and IR uploads](/protocol/uploads) | Chunked uploads, read-back, delete, rename, and what the 2048 floats are |
| [Capturing traffic](/protocol/capturing) | The CoreMIDI sniffer, log format, decoders, Linux tools |
| [Static analysis](/protocol/static-analysis) | What the official app's binary, native libraries and firmware revealed |
| [Open questions](/protocol/open-questions) | What is still unknown, ordered by value |
