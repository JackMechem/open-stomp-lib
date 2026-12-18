# Commands

Every SysEx command the pedal understands, with its read, write and reply forms, the startup handshake, and write
sequences captured from the official app. Frames are shown without `F0 00 21 7A` and `F7`; see
[SysEx framing](/protocol/sysex) for those and for the payload encodings.

## Command table

| `cmd` | Object | Read (`dir` 0) | Write (`dir` 1) | Encoding | Status |
|---|---|---|---|---|---|
| [`0x09`](#cmd-09) | User IR slot info (4-byte field, name) | `70 09 00 <slot>` | `70 09 01 <slot> <packed>` | Mixed | Confirmed |
| [`0x0B`](#cmd-0b) | Preset (by index) | `70 0B 00 <idx> 00*13` | `70 0B 01 <packed 126 B>` | Packed | Confirmed |
| [`0x0C`](#cmd-0c) | Current / edit-buffer preset | `70 0C 00 00*14` | Unknown | Packed | Read confirmed |
| [`0x0D`](#cmd-0d) | Chain order (live edit buffer) | `70 0D 00` | `70 0D 01 <8 B>`, answered by a **reply** | Plain | Confirmed 2026-12-03 |
| [`0x10`](#cmd-10) | User IR data (upload chunks, read back) | `70 10 00 <packed hdr>` | `70 10 01 <packed chunk>` | Packed | Confirmed |
| [`0x12`](#cmd-12) | Preset name | | `70 12 01 <slot> <16 B ASCII>` | Plain ASCII | Confirmed |
| [`0x14`](#cmd-14) | System settings | `70 14 00` | `70 14 01 <packed 20 B>` | Packed | Confirmed |
| [`0x15`](#cmd-15) | Current state | `70 15 00` | Unknown | Plain | Read confirmed |
| [`0x16`](#cmd-16) | Delete IR | | `70 16 01 <slot>`, answered by a **reply** | Plain | Seen in one capture |
| [`0x18`](#cmd-18) | Looper settings/state | `70 18 00` | `70 18 01 <5 B>` | Plain | Confirmed |
| [`0x19`](#cmd-19) | Drum | `70 19 00` | Static analysis only | Plain | Read confirmed |
| [`0x1B`](#cmd-1b) | Bluetooth params | Static analysis only | | | Not seen |
| [`0x58`](#cmd-58) | User AMP (NAM) slot: info, data, delete | `70 58 00 <packed hdr>` | `70 58 01 <packed>` | Packed | Confirmed |
| [`0x6F`](#cmd-6f) | Tuner | `70 6F 00` | `70 6F 01 <status> 00 0A 00 00` | Plain | Confirmed |
| `0x7E` | [Notification](/protocol/sysex#notifications) (pedal only) | | | Plain | Confirmed |

- **Answers:** a read gets a `dir 02` reply; a write gets a `dir 03` ack, except `0x0D` and `0x16`, which get a
  `dir 02` reply.
- **Acks are short:** `70 <cmd> 03` + a few bytes, often zeros, sometimes an echo of the request header.
- **Names in the app** (from the [static analysis](/protocol/static-analysis#command-table)) are given per command
  below.

## Startup handshake

What the official app sends on connect, about 320 ms in total over USB (about 19 s over Bluetooth). Each line waits
for its answer.

```text
F0 00 21 7A 00 F7               version
70 14 00                        system settings
70 15 00                        current state
70 19 00                        drum
70 09 00 <0..9>       ×10       user IR slots
F0 00 21 7A 60 F7               product name
70 58 00 <12 B>       ×10       user AMP (NAM) slot info: packed header 00 <slot 0..9> 04 00*9
70 0B 00 <active> 00*13         the active preset first
70 0C 00 00*14                  edit buffer
70 18 00                        looper
70 0B 00 <n> 00*13    ×98       the other presets, alternating below and above the active one
```

- **Preset order:** the app starts at the active preset and works outward, wrapping around: `0x50`, `4F`, `51`, `4E`,
  `52`… in the main session, `00`, `62`, `01`, `61`… in `02-ir-tests.log`. 99 presets in total (P01–P99).
- **Active preset:** in both captures the first preset read equals byte 0 of the [`0x15`](#cmd-15) reply.
- **open-stomp's order** is version, product, settings, state, drum, IR ×10, AMP ×10, presets 0–98, edit buffer,
  looper, tuner ([`queue::handshake`](https://github.com/JackMechem/open-stomp-lib/blob/main/src/queue.rs)). It reads
  the presets before the edit buffer so it can find the active preset by matching the edit buffer against them.

## `0x09` User IR slot info {#cmd-09}

| Form | Bytes |
|---|---|
| Read | `70 09 00 <slot>` (slot 0–9) |
| Reply | `70 09 02 <slot> <packed record>` (43 payload bytes) |
| Write | `70 09 01 <slot> <packed record>` |
| Ack | `70 09 03 00*8`, preceded by CC `B0 7E <slot>` |

- **Record:** a 4-byte field, then a 32-byte name ([layout](/protocol/records#user-ir-slot)).
- **Use:** the last step of an IR import, or on its own to rename a slot ([uploads](/protocol/uploads#renaming-a-slot)).
- **App names:** `getAllIRCrcAndName` (read), `setIRCrcAndName` (write).

## `0x0B` Preset {#cmd-0b}

| Form | Bytes |
|---|---|
| Read | `70 0B 00 <idx> 00*13` (a packed 12-byte header with the index at byte 0) |
| Reply | `70 0B 02 <packed 126 B>` |
| Write | `70 0B 01 <packed 126 B>`: stores the record in the slot named by its byte 0 |
| Ack | `70 0B 03 <14 B>`: the record's first 12 bytes, packed. Captured: `15 00 00 00 00 00 00 00 00 44 01 00 00 00` |

- **Record:** 110 bytes, [preset layout](/protocol/preset). The whole body is one packed stream, index byte included.
- **Index:** 0-based, P01 = 0, the same index as Program Change.
- **Writes confirmed on hardware (2026-11-19):** Open Stomp Manager's preset import over USB, `program(i)` then
  `host::save_preset(i, p)`, stores the record byte for byte. It reads back identical apart from the index byte when
  copied to another slot, and each write is acked.
- **App names:** the "getPresetV2" path (fn `0x55260`), stored under `preset` / `curPreset.` (struct 1008/2008).

## `0x0C` Edit buffer {#cmd-0c}

| Form | Bytes |
|---|---|
| Read | `70 0C 00 00*14` |
| Reply | `70 0C 02 <packed 126 B>` |
| Write | Unknown: the app only uses live CCs and the `0x0B` save ([open questions](/protocol/open-questions)) |

- **Record:** same layout as `0x0B`, with the index field always 0.
- **Which preset is active:** no read is known to name it for sure. Byte 0 of [`0x15`](#cmd-15) is the likely answer;
  open-stomp matches the edit buffer against the stored presets instead.
- **Keep the 14 zero bytes.** The pedal takes request parameters from them; a bare request returned empty or truncated
  replies over BLE.
- **App names:** `getCursetV2` (fn `0x54360`, named arg `drb`=6), stored under `tuner`/`curset`.

## `0x0D` Chain order {#cmd-0d}

The live edit buffer's signal-chain order, found by probing on 2026-12-03 (V1.1.1, USB) and checked on the pedal's
display. The official app has never been seen using it.

| Form | Bytes |
|---|---|
| Read | `70 0D 00` |
| Reply | `70 0D 02 <8 module indices>` |
| Write | `70 0D 01 <8 module indices>` |
| Answer to a write | `70 0D 02 <8 module indices>`: a **reply carrying the new order, not an ack** |

```text
→ F0 00 21 7A 70 0D 00 F7
← F0 00 21 7A 70 0D 02 06 00 01 02 07 03 04 05 F7    GATE OD/FX AMP CAB EQ MOD DLY RVB
→ F0 00 21 7A 70 0D 01 06 00 01 02 07 04 03 05 F7    swap MOD and DELAY
← F0 00 21 7A 70 0D 02 06 00 01 02 07 04 03 05 F7    reply (not an ack) = the new order
```

- **Module numbers** are the CC `0x3B` page values: OD/FX 0, AMP 1, CAB 2, MOD 3, DLY 4, RVB 5, GATE 6, EQ 7. LOOPER and
  DRUM aren't in the chain; they always follow it.
- **Valid order:** all eight effect modules (0–7), each exactly once. GATE is included.
- **GATE can move too:** `00 06 01 …` was accepted and shown, though every factory preset has GATE first.
- **Live edit:** a preset change drops it, and a `0x0B` save stores it (bytes 82–89 of the
  [preset record](/protocol/preset#chain-order)). No auto-save: all 99 stored presets read back unchanged after test
  writes.
- **Moves on the pedal** send the notification `70 7E 02 0D 02 00*6` and CC `0x3B` per move. Read `70 0D 00` for the
  new order.
- **App names:** `getCurrentPresetLink` (dir 0/1), `getModuleLink` (dir 2), struct `NBA150PLinkStruct`.

## `0x10` User IR data {#cmd-10}

| Form | Bytes |
|---|---|
| Write | `70 10 01 <packed: header + up to 136 data bytes>` |
| Ack | `70 10 03 <packed header>` (echoes the header) |
| Read | `70 10 00 <packed header, no data>` |
| Reply | `70 10 02 <packed: header + 136 data bytes>` |

- **Header:** the slot is in **byte 0** (unlike `0x58`), sub-command 0.
- **Procedures:** [IR upload](/protocol/uploads#user-ir), [reading a slot back](/protocol/uploads#reading-a-slot-back).

## `0x12` Preset name {#cmd-12}

| Form | Bytes |
|---|---|
| Write | `70 12 01 <slot> <16 B ASCII>` (plain ASCII, zero padded) |
| Ack | `70 12 03 00*8` |

- **First byte:** the **active** preset (the slot being edited), even when saving to another slot. P69 = `0x44` was
  selected just before the captured save.
- **Effect:** sets the edit buffer's name. The app sends it before the `0x0B` write of a save.
- **App name:** `setPresetName`.

## `0x14` System settings {#cmd-14}

| Form | Bytes |
|---|---|
| Read | `70 14 00` |
| Reply | `70 14 02 <packed 20 B>` |
| Write | `70 14 01 <packed 20 B>` |
| Ack | `70 14 03 00*8` |

- **Record:** 17 bytes, [settings layout](/protocol/records#system-settings).
- **Always read, modify, write back** the whole record, like the official app.
- **App names:** `getSystemSetV2` (dir 2), `getSystemSet` (dir 0/1, also used for set), struct 1005 `SysSet`.

## `0x15` Current state {#cmd-15}

| Form | Bytes |
|---|---|
| Read | `70 15 00` |
| Reply | `70 15 02 <8 plain bytes>`, e.g. `50 01 00 00 00 00 00 00` |
| Write | Unknown |

- **Record:** [current state](/protocol/records#current-state). Byte 0 is likely the active preset index.
- **App names:** `getCurStateV2` (dir 2), `getDeviceState` (dir 0), struct 1002.

## `0x16` Delete IR {#cmd-16}

| Form | Bytes |
|---|---|
| Write | `70 16 01 <slot>` |
| Answer | `70 16 02 <slot> 00*7`: a **reply**, not an ack |
| Then | Notification `70 7E 02 16 02 <slot> 00*5` |

- **Seen** nine times in `captures/logs/02-ir-tests.log` (slots 0, 1, 2, 4–9), each a few seconds before an IR import
  into the same slot. Not before slot 3's import, nor before the session's first import.
- **Unverified:** what it does to the slot. The app never re-read the slot between the delete and the next import.
- **App name:** `deleteIR` (dir 1).

## `0x18` Looper {#cmd-18}

| Form | Bytes |
|---|---|
| Read | `70 18 00` |
| Reply | `70 18 02 <byte0> <rec> <play> <state> 00 …` |
| Write | `70 18 01 <5 B>` |
| Ack | `70 18 03 01 00 …` |

- **Record:** [looper](/protocol/records#looper).
- **Use:** the app reads it when the loop panel opens and writes the first 5 bytes back unchanged.
- **App names:** `getLoop` / `setLoop` (dir 0/1), struct 1004.

## `0x19` Drum {#cmd-19}

| Form | Bytes |
|---|---|
| Read | `70 19 00` |
| Reply | `70 19 02 <8 plain bytes>`, e.g. `00 00 32 00 00 78 00 00` |
| Write | Not captured; `setDrum` exists in the app |

- **Record:** [drum](/protocol/records#drum). Pattern, level and on/off also have [CCs](/protocol/midi-cc#drum); BPM
  only travels here and in the drum notification.
- **App names:** `getDrum` / `setDrum` (dir 2/0/1), struct 1003.

## `0x1B` Bluetooth params {#cmd-1b}

Known only from the static analysis: a read (dir 0) in `getBluetoothParams` (fn `0x54e8c`), stored under
`curBluetooth` / `bluetooth` (struct 1001 `NBA150PBluetoothStruct`). Never seen on the wire.

## `0x58` User AMP (NAM) slot {#cmd-58}

One command for slot info, model data and delete, selected by a sub-command in the packed header.

| Sub | Form | Bytes |
|---|---|---|
| 4 | Read slot info | `70 58 00 <packed: 00 <slot> 04 00 …>` → `70 58 02 <packed, 160 MIDI bytes>` |
| 3 | Write slot info | `70 58 01 <packed: header, 128-byte record>` → `70 58 03 <header>` |
| 1 | Write data chunk | `70 58 01 <packed: header, 136 bytes>` → `70 58 03 <header>` |
| 0 | Read data chunk | `70 58 00 <packed header, no data>` → `70 58 02 <packed: header, 136 bytes>` |
| 6 | Delete slot | `70 58 01 00 00 18 00…` → `70 58 03 03` |

- **Example read request:** slot 1 info is `F0 00 21 7A 70 58 00 00 02 10 00 00 00 00 00 00 00 00 00 00 00 F7`.
- **Header layout, sub-commands and procedures:** [NAM and IR uploads](/protocol/uploads#user-amp-nam).
- **Slot-info record:** [128-byte layout](/protocol/records#user-amp-slot-info).
- **Likely app names:** `getAllNamInfo`, `loadNamFile`, `clearLoadNam` (the static analysis found no msgId for them).

## `0x6F` Tuner {#cmd-6f}

| Form | Bytes |
|---|---|
| Read | `70 6F 00` |
| Reply | `70 6F 02 <status> 00 0A 00 00 …` |
| Write | `70 6F 01 <status> 00 0A 00 00` |
| Ack | `70 6F 03 <status> 00 …` |

- **Switching:** writing status 1 or 0 turns the tuner on or off. The pedal acks and sends its `0x6F` notification
  (confirmed 2026-11-24, V1.1.1, USB).
- **Live pitch** comes as CCs [`0x45`/`0x46`/`0x48`](/protocol/midi-cc#tuner).
- **Record:** [tuner](/protocol/records#tuner).
- **App names:** `getTuner` / `setTuner` (dir 2/0/1), struct 1007.

## Captured write sequences

### Rename and save-as

The app's save dialog, changing both name and number:

```text
→ 70 12 01  44  34 4F 6F 7A 21 00…00             set name "4Ooz!" (first byte 0x44 = the active preset, P69)
← 70 12 03  00*8
→ 70 0B 01  <126 B packed preset, index 0x15>     write the full preset to index 21 (P22)
← 70 0B 03  15 00 00 00 00 00 00 00 00 44 01 00 00 00
→ C1 15                                           select the new slot (channel-2 Program Change)
```

### Settings change

The app rewrites the **whole** settings block on every change, dozens of times per second while a slider is dragged:

```text
→ 70 14 01 <20 B packed>
← 70 14 03 00*8
```

### Tuner opened on the pedal

```text
← 70 7E 02 6F 02 00…            notification
→ 70 6F 00                      read
← 70 6F 02 01 00 0A 00 00 …     status 1: tuner on
→ 70 6F 01 01 00 0A 00 00       write back unchanged
← 70 6F 03 01 00 …              ack
```

### Opening the looper panel

```text
→ B1 3B 08                                        show the LOOP page on the pedal
→ 70 18 00
← 70 18 02 01 32 32 <state> 00 …
→ 70 18 01 01 32 32 <state> 00
← 70 18 03 01 00 …
```

### Uploads

The NAM and IR import sequences are on the [uploads page](/protocol/uploads#user-amp-nam).
