# Other records

Layouts of every SysEx record except presets: system settings, user IR and AMP slot info, current state, looper,
drum and tuner. The preset has [its own page](/protocol/preset).

Offsets are into the **unpacked** struct (after [8-in-7 decoding](/protocol/sysex#packed-8-in-7)) unless the record is
marked *plain*. Code: [`records.rs`](https://github.com/JackMechem/open-stomp-lib/blob/main/src/records.rs),
[`upload.rs`](https://github.com/JackMechem/open-stomp-lib/blob/main/src/upload.rs).

| Record | Command | Encoding | Size |
|---|---|---|---|
| [System settings](#system-settings) | `0x14` | Packed | 20 MIDI → 17 bytes |
| [User IR slot](#user-ir-slot) | `0x09` | Plain slot byte + packed | 42 MIDI → 36 bytes |
| [User AMP slot info](#user-amp-slot-info) | `0x58` sub 3 / 4 | Packed | 12-byte header + 128 bytes |
| [Current state](#current-state) | `0x15` | Plain | 8 bytes |
| [Looper](#looper) | `0x18` | Plain | 8 bytes read, 5 written |
| [Drum](#drum) | `0x19` | Plain | 8 bytes (6 in the notification) |
| [Tuner](#tuner) | `0x6F` | Plain | 5 bytes written |
| Chain order | `0x0D` | Plain | 8 bytes, see [`0x0D`](/protocol/commands#cmd-0d) |

## System settings

SysEx [`0x14`](/protocol/commands#cmd-14): 20 packed bytes → 17 struct bytes.

Factory values: `00 0A 1E 0A 32 32 32 32 32 01 01 3C B4 00 00 00 00`.

| Offset | Field | Values | Factory | Status |
|---|---|---|---|---|
| 0 | ? | | 0 | Unknown |
| 1 | **Input Trim** | 0–20 → −10…+10 dB (10 = 0 dB) | 10 | Confirmed |
| 2 | ? | | 30 | Unknown |
| 3 | ? | | 10 | Unknown |
| 4 | **Global EQ Bass** | 0–100 (50 centre) | 50 | Confirmed |
| 5 | **Global EQ Mid** | 0–100 | 50 | Confirmed |
| 6 | **Global EQ Treble** | 0–100 | 50 | Confirmed |
| 7 | ? | | 50 | Unknown |
| 8 | ? | | 50 | Unknown |
| 9 | **Wireless** | 0 off, 1 on | 1 | Confirmed |
| 10 | **LoopBack** | 0 off, 1 on | 1 | Confirmed |
| 11 | ? | Energy-saving timeout? (*guess*) | 60 | Unknown |
| 12 | ? | | 180 | Unknown |
| 13–16 | ? | | 0 | Unknown |

- **Always read, modify, write back** the whole record, like the official app.
- **Global EQ changed on the pedal** is not reported over USB.
- **Unknown bytes:** candidates from the app's strings are energy-saving mode, USB audio routing (Normal / LoopBack /
  Reamp / Dry-Wet), display and MIDI channel ([open questions](/protocol/open-questions)).

## User IR slot

SysEx [`0x09`](/protocol/commands#cmd-09), the *mixed* encoding: a plain slot byte, then a packed record.

```text
read:   70 09 00 <slot>                      (slot 0..9)
reply:  70 09 02 <slot> <packed record>      (43 payload bytes in total)
write:  70 09 01 <slot> <packed record>
```

| Offset | Size | Field | Notes |
|---|---|---|---|
| 0–3 | 4 | Field of unknown meaning | `01 00 00 00` after every import seen; `00 00 00 00` when empty. Static name: `crc` (`MidiUint28`) |
| 4–35 | 32 | Name | ASCII, zero padded |

- **Empty slot:** `00 00 00 00 "--------"`.
- **After an import:** the app wrote `01 00 00 00 "Delay And Reverb"`. All eleven captured imports (ten slots,
  different files and names) had `01 00 00 00`, so it's probably a constant or a "slot in use" flag rather than a CRC.
- **Name length:** the record holds 31 characters plus a terminator; the official app cuts IR names to 16.
- **Static struct:** `NBA150PIrNameStruct` (index, crc `MidiUint28`, name `Char[32]`).

## User AMP slot info

SysEx [`0x58`](/protocol/commands#cmd-58): sub 4 reads it, sub 3 writes it (the first frame of a NAM import).

```text
read:   70 58 00 <packed: 00 <slot> 04 00 ...>
reply:  70 58 02 <packed, 160 MIDI bytes>
```

The packed body is the 12-byte [upload header](/protocol/uploads#chunk-format) (`[1]` = slot, `[2]` = 4, total = 128 at
`[8..12]`, so `[8]` = `0x80`), then the 128-byte record:

| Record bytes | Meaning |
|---|---|
| 0–31 | Name, ASCII, zero padded. The app sends the file name without `.nam`, up to 31 characters |
| 32–35 | `u32` = 256 in every record seen, empty or imported |
| 36–51 | 0 |
| 52–55 | `f32` **factor**: 1.0 in every import (a constant in the converter). Not an output gain: an upload with factor 2.0 plays at exactly the same level (re-amped, 2026-10) |
| 56–95 | 0 after an import. An empty slot reads back with `1.0` in each of the ten floats 56–95 |
| 96–127 | 0 |

- **Empty slot:** name `"USER AMP NN"`, the `u32` 256 and eleven `1.0`s at 52–95.
- **Byte-identical imports:** both captured imports and the re-import matched apart from the name.
- **Early note reconciled:** the "`01` at offset ~45" of the first analysis is record byte 33, part of the `u32` 256.

## Current state

SysEx [`0x15`](/protocol/commands#cmd-15), *plain*. Reply payload in the main session: `50 01 00 00 00 00 00 00`.

| Byte | Value seen | Meaning | Status |
|---|---|---|---|
| 0 | `0x50` (80), `0x00` | Active preset index | Likely |
| 1 | `01` | ? | Unknown |
| 2–7 | 0 | ? | Unknown |

- **Why byte 0 is likely the active preset:** in both captures the official app's handshake reads this preset first
  (`0x50` in the main session, `0x00` in `02-ir-tests.log`), and the first field of the app's struct 1002
  (`NBA150PCurstateStruct`) is named `preset`. An earlier guess was VOL (80 is also the factory VOL).
- **Static field names:** preset, auxeq, micNGEnable, micNGSens, micNGDecay, spkeq.

## Looper

SysEx [`0x18`](/protocol/commands#cmd-18), *plain*. Payload: `01 32 32 <state> 00 …`.

| Byte | Field | Notes |
|---|---|---|
| 0 | ? | 0 or 1 in captures (0 in two reads, 1 in three) |
| 1 | REC level | 50 by default (= CC `0x42`) |
| 2 | PLAYBACK level | 50 by default (= CC `0x43`) |
| 3 | Looper state | Same encoding as CC [`0x44`](/protocol/midi-cc#looper) |
| 4 | 0 | |

- **Write:** the first 5 bytes. The app reads the record when the loop panel opens and writes them back unchanged.
- **No loop-mode field:** LOOP MODE (CC `0x4A`) and LOOP SYNC (CC `0x49`) aren't in this record.
- **Static struct:** `NBA150PLoopStruct` (level, state, nrar).

## Drum

SysEx [`0x19`](/protocol/commands#cmd-19), *plain*. Read reply (8 bytes): `00 00 32 00 00 78 00 00`.

| Byte | Field | Notes |
|---|---|---|
| 0 | ? | 0 |
| 1 | Pattern | Flat `style*10 + pattern`, = CC [`0x40`](/protocol/midi-cc#drum) |
| 2 | Level | = CC `0x41` |
| 3 | ? | 0 |
| 4–5 | **BPM** | 14-bit, high byte first: `(b4 << 7) \| b5` (`00 78` = 120) |

- **Notification form:** `70 7E 02 19 02 <same 6 bytes>`, sent on tap tempo, BPM knob, pattern change and loop
  recorded.
- **BPM has no CC**; it only travels here.
- **Static struct:** `NBA150PDrumStruct` (drum_command, drumtype, drum_vol, drumeqL, drumeqM, drumeqH,
  tmpo `MidiUint14`).

## Tuner

SysEx [`0x6F`](/protocol/commands#cmd-6f), *plain*. Payload: `<status> 00 0A 00 00`.

| Byte | Field | Notes |
|---|---|---|
| 0 | Status | 1 = tuner active, 0 = off |
| 1 | ? | 0 |
| 2 | `0x0A` | Probably the A4 reference (maybe 430 + 10 = 440 Hz, *guess*) |
| 3–4 | ? | 0 |

- **Writing** status 1 or 0 switches the tuner on or off (confirmed 2026-11-24, V1.1.1, USB).
- **Static field names:** status, mode, pitch, mute (`NBA150PTunerIDStruct`).
- **Live pitch** comes as CCs [`0x45`/`0x46`/`0x48`](/protocol/midi-cc#tuner).
