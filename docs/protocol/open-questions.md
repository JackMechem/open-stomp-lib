# Open questions

What is still unknown about the pedal, ordered by how much it matters for an editor. Each item says how it could be
answered.

Most need a [capture of the official app](/protocol/capturing) or an experiment on the pedal. If you find an answer,
please open an issue or a pull request that updates this page.

## High value

| # | Question | How to answer it |
|---|---|---|
| 1 | **Preset unknown bytes:** offset 8 (`0x62`), 79–81, 90–93 ([layout](/protocol/preset#byte-layout)) | Toggle things in the app that aren't covered yet (tempo/BPM per preset, scenes if any) and diff `0x0C` reads |
| 2 | **Host → pedal loop mode, CC `0x4A`:** does the pedal accept it? | Send it on channel 2 and watch the pedal; `0x18` has no loop-mode field to read back |
| 3 | **Writing the edit buffer** (`0x0C` dir 1): does it exist? | The app only uses live CCs and the `0x0B` save. Try a write with a known record and read `0x0C` back |
| 4 | **Settings writes with changed values:** open-stomp's `0x14` writes match the official app byte for byte, and an unchanged rewrite is acked (`examples/ble_check.rs`), but writing changed values hasn't been checked on a pedal from this code | Change one setting from open-stomp, read `0x14` back, check the pedal |
| 5 | **IR slot 4-byte field** (`0x09` record bytes 0–3): `01 00 00 00` in all eleven captured imports (ten slots, different files and names), so probably a constant or a "slot in use" flag. The app names it a `MidiUint28` CRC | Write other values and see what the pedal or app does with them |
| 6 | **Delete IR, `0x16`:** what does it do to the slot? Seen only in `02-ir-tests.log`, before some imports ([`0x16`](/protocol/commands#cmd-16)) | Send it to a filled slot, then read `0x09` and the slot's data back |

## Medium

| # | Question | How to answer it |
|---|---|---|
| 7 | **Settings unknown bytes** 0, 2 (30), 3 (10), 7–8 (50, 50), 11 (60), 12 (180) ([layout](/protocol/records#system-settings)) | Candidates: energy-saving mode, USB audio routing (Normal / LoopBack / Reamp / Dry-Wet per static strings), display, MIDI channel. Change them on the pedal and diff `0x14` |
| 8 | **Value → unit curves:** CAB LOW/HIGH CUT raw → Hz, EQ raw → dB, tuner cents scale, delay TIME → ms, Hall pre-delay | Read the app's displayed value at several raw values, or find the tables in the snapshot (the static analysis found log-spaced "20…1000" and "5000…20000" string tables) |
| 9 | **Current state `0x15`:** byte 0 is likely the active preset index (it matches the first preset the app reads in both captures); byte 1 (`01`) and bytes 2–7 are unknown ([record](/protocol/records#current-state)) | Read `0x15` after switching presets, and after changing the fields the app's struct names (auxeq, mic noise gate, speaker EQ) |
| 10 | **Unsolicited `F0 00 21 7A 10 F7`**, seen twice mid-session | Look at what preceded it in `01-main-session.log`; try to reproduce |
| 11 | **Delta CC dumps:** does the CC burst after a Program Change only contain changed values? | Switch between two presets that differ in one parameter |
| 12 | **CC `0x7E` from the pedal:** sent with the IR slot as its value just before each `0x09` name-write ack | Check whether it appears for other writes, or on renames |
| 13 | **LSTM and ConvNet NAM models:** the app's NAM core supports ConvNet too; open-stomp converts WaveNet models only | Capture an import of such a model and compare |

## Low or out of scope

| # | Question | Notes |
|---|---|---|
| 14 | **Bluetooth pacing:** 15 ms between messages works; the fastest safe pacing is unknown | Lower the gap until the pedal misbehaves (an unpaced burst freezes it until a power cycle) |
| 15 | **The official app's import/export/backup file formats** (`.bin`, the preset import list dialog) | Not captured |
| 16 | **Bluetooth params, `0x1B`:** known only from the static analysis | Try a read (`70 1B 00`) |
| 17 | **Firmware DFU over USB HID** (separate updater) | Not explored here |
| 18 | **The legacy "Syx/Cherub" header** `43 58 70 7E` seen in the static analysis | Never observed from this pedal |
