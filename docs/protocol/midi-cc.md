# MIDI CC reference

Every Control Change and Program Change the pedal sends and accepts, with every module, model and parameter. Use
this for live control; whole presets and settings go over [SysEx](/protocol/sysex).

::: info Status
Everything on this page is **confirmed from USB captures** (Dual Stomp Lite, firmware V1.1.1, Stomp Manager 1.0.2)
unless marked *unverified*. Code: [`catalog.rs`](https://github.com/JackMechem/open-stomp-lib/blob/main/src/catalog.rs),
[`midi.rs`](https://github.com/JackMechem/open-stomp-lib/blob/main/src/midi.rs).
:::

## Channels

| Direction | MIDI channel | Status bytes |
|---|---|---|
| Pedal → host (reports) | **1** | `B0` (CC), `C0` (PC) |
| Host → pedal (commands) | **2** | `B1` (CC), `C1` (PC) |

- **Reports:** the pedal reports every change made on the hardware as a CC/PC on channel 1.
- **Commands:** the official app commands the pedal on channel 2 using **the same CC numbers**.
- **No echo:** the pedal doesn't echo host commands, but it does report their consequences (after a model change it
  sends the new model's knob values).
- **Mirroring:** for `0x3B`, `0x3F`, `0x41` and `0x49` the official app mirrors the pedal's channel-1 report back on
  channel 2. As far as we can tell that's optional.

## Value conventions

- **Knobs and sliders:** 0–100, the exact number the app shows (not 0–127).
- **Enumerations and dropdowns:** 0-based index, in the order the app shows them.
- **Module head byte** (first CC of each module) = `(bypassed ? 0x40 : 0x00) | model_index`:
  - bit 6 set = module **OFF** (confirmed: turning the amp off sends `0x40`, on sends `0x00`);
  - bits 0–5 = model index, **0-based**. The app's list is 1-based: app "09. Klone" = model 8.
- **Keep the model when toggling:** to switch a module off, send the head CC with bit 6 set *and* the current model in
  the low bits.

Example: select Klone (model 8) on OD/FX, switch it on, and set DRIVE (its second parameter) to 66.

```text
B1 00 08     OD/FX head: on, model 8
B1 0D 42     OD/FX param 2 (DRIVE for Klone) = 66
```

## Program Change

| Message | Meaning |
|---|---|
| `C0 nn` (pedal → host) | The pedal switched to preset index `nn` |
| `C1 nn` (host → pedal) | Select preset index `nn` |

- **0-based:** the app labels presets `P01…P99`, so index `nn` is `P(nn+1)`. Example: "P85 DB751 Bass" = index 84 =
  `0x54`. SysEx preset reads and writes use the same index.
- **CC burst:** after a preset change the pedal sends a burst of CCs with the new preset's values. It appears to
  contain **only values that differ from the previous preset** (not yet proven, see
  [open questions](/protocol/open-questions)). Keep full state from a SysEx preset read and apply the CCs on top.

## Module map

The CC `0x3B` (page) value is the module index. "Head" is the model + on/off CC.

| Index (CC `0x3B`) | Module | Head CC | Param CCs | Models |
|---|---|---|---|---|
| 0 | OD/FX | `0x00` | `0x0C`–`0x0F` | 16 |
| 1 | AMP | `0x01` | `0x12`–`0x17` | 30 stock + 10 user (NAM) |
| 2 | CAB | `0x02` | `0x1A`–`0x1E` | 30 stock + 10 user (IR) |
| 3 | MOD | `0x03` | `0x2C`–`0x2F` | 13 |
| 4 | DELAY | `0x04` | `0x30`–`0x33` | 7 |
| 5 | REVERB | `0x05` | `0x36`–`0x39` | 6 |
| 6 | GATE | `0x06` | `0x08`–`0x09` | 1 |
| 7 | EQ | `0x07` | `0x20`–`0x2B` | 2 |
| 8 | LOOP (page only) | | see [Looper](#looper) | |
| 9 | DRUM (page only) | | see [Drum](#drum) | |

Parameters are in **app display order**: the first slider is the first CC of the range, and so on. The same index is
the module's number in the [chain order](/protocol/commands#cmd-0d) and its head byte offset in the
[preset record](/protocol/preset) (byte `12 + index`).

## Global CCs

| CC | Direction | Meaning | Values |
|---|---|---|---|
| `0x3A` | both | Preset VOL (top slider in the app) | 0–100 |
| `0x3B` | both | Page / module shown on the pedal. Host → pedal makes the pedal's display jump to that module | Module index ([map](#module-map)) |
| `0x3F` | both | Drum on/off | 1 playing, 0 stopped |
| `0x40` | both | Drum pattern (flat) | `style*10 + pattern`, 0–99 ([patterns](#drum)) |
| `0x41` | both | Drum level | 0–100 |
| `0x42` | both | Looper REC level | 0–100 |
| `0x43` | both | Looper PLAYBACK level | 0–100 |
| `0x44` | pedal → host | Looper **state** | [State report](#looper) |
| `0x44` | host → pedal | Looper **button command** | [Button commands](#looper) |
| `0x45` | pedal → host | Tuner: note detected | 1 detected, 0 released |
| `0x46` | pedal → host | Tuner: pitch class | 0–11, **A = 0** ([tuner](#tuner)) |
| `0x48` | pedal → host | Tuner: cents | `0x32` (50) = in tune ([tuner](#tuner)) |
| `0x49` | both | Looper LOOP SYNC | 0 Off, 1 On |
| `0x4A` | pedal → host | Looper LOOP MODE | 0 NR, 1 AR |
| `0x7E` | pedal → host | Sent just before the ack of a user IR name write (`0x09`) | The IR slot (0–9); meaning unknown |

- **Host → pedal confirmed on Linux** for `0x40` (drum pattern) and `0x42`/`0x43` (loop levels): send the channel-2
  CC, read `0x19`/`0x18` back, and the values have changed. The pedal sends no channel-1 report or drum notification
  in reply.
- **Host → pedal `0x4A`** is still unverified: `0x18` has no field for the loop mode.
- **BPM has no CC.** It only travels in SysEx [`0x19`](/protocol/records#drum).

## OD/FX

Head `0x00`, params `0x0C 0x0D 0x0E 0x0F`.

| # | App | Model | `0x0C` | `0x0D` | `0x0E` | `0x0F` |
|---|---|---|---|---|---|---|
| 0 | 01 | Red Comp | OUTPUT | SENSITIVITY | | |
| 1 | 02 | RS Comp | SUSTAIN | LEVEL | | |
| 2 | 03 | Yellow Dist | OUTPUT | Distortion | | |
| 3 | 04 | Boost RC | GAIN | VOLUME | BASS | TREBLE |
| 4 | 05 | Boost AC | GAIN | VOLUME | BASS | TREBLE |
| 5 | 06 | DS1 | GAIN | TONE | VOLUME | |
| 6 | 07 | TS9 | DRIVE | TONE | LEVEL | |
| 7 | 08 | BD2 | LEVEL | TONE | GAIN | |
| 8 | 09 | Klone | VOLUME | DRIVE | TONE | |
| 9 | 10 | Ratt2 | DIST | FILTER | VOLUME | |
| 10 | 11 | Red Drive | DRIVE | TONE | LEVEL | |
| 11 | 12 | Cruncher | VOLUME | TONE | GAIN | |
| 12 | 13 | Muff | VOLUME | TONE | SUSTAIN | |
| 13 | 14 | Boost | GAIN BOOST (switch 0/1) | VOLUME | | |
| 14 | 15 | Face Fuzz | GAIN | TONE | OUTPUT | |
| 15 | 16 | ST Drive | VOLUME | GAIN | FILTER | |

## AMP

Head `0x01`, params `0x12`–`0x17`. All amps, stock and user, have the same six knobs:

| CC | `0x12` | `0x13` | `0x14` | `0x15` | `0x16` | `0x17` |
|---|---|---|---|---|---|---|
| Knob | GAIN | BASS | MIDDLE | TREBLE | PRESENCE | MASTER |

Models 30–39 are **USER AMP 01–10**, the NAM slots ([uploads](/protocol/uploads#user-amp-nam)).

::: details AMP models 0–39
| # | Model | # | Model | # | Model |
|---|---|---|---|---|---|
| 0 | Black Twin | 10 | Mar Plexi100 | 20 | Fryman HB |
| 1 | Tweed 5F1 | 11 | Jazz CL | 21 | Fryman DS |
| 2 | Bassguy | 12 | Mes Rector | 22 | PVH 61 |
| 3 | Prince Rev | 13 | Mes MKIV Lead | 23 | Eddie 51 |
| 4 | Tweed 5F8 | 14 | Mes MKV Red | 24 | 2Rock J35 |
| 5 | Deluxe Rev | 15 | Mes LStar CL | 25 | Ampug SV Bass |
| 6 | Bdotone CL | 16 | Cornfed M50 | 26 | Ampug Port Bass |
| 7 | Voxy 30HW | 17 | ODS-100 | 27 | FR Bass |
| 8 | Mar J800 | 18 | Spawn Qrod | 28 | Mes 400 Bass |
| 9 | Mar J45 | 19 | Soloist 100 | 29 | Agula DP751 |
| 30–39 | **USER AMP 01–10** (NAM slots) | | | | |
:::

## CAB

Head `0x02`, params `0x1A`–`0x1E`.

| CC | Control | Values |
|---|---|---|
| `0x1A` | MIC | 0 E906, 1 M160, 2 MD421, 3 R121, 4 SM57, 5 SM58, 6 SM7B, 7 U47 |
| `0x1B` | POSITION | 0 EDGE, 1 MIDDLE, 2 CENTER |
| `0x1C` | LOW CUT (Hz) | Raw 0–100, raw 0 = 20 Hz. Hz curve *unverified*, probably a log table 20…1000 Hz |
| `0x1D` | HIGH CUT (Hz) | Raw 0–100, raw 100 = 20000 Hz. Curve *unverified*, probably 5000…20000 Hz |
| `0x1E` | VOLUME | 0–100 |

- **User IR slots** (models 30–39) hide MIC and POSITION in the app but use the **same** CCs for LOW CUT, HIGH CUT
  and VOLUME.
- **Empty user IR slots** show as `--` in the app.

::: details CAB models 0–39
| # | Model | # | Model | # | Model |
|---|---|---|---|---|---|
| 0 | Twin 212 | 10 | Mar V30 412 | 20 | Fryman 412 |
| 1 | Tweed 110 | 11 | Jazz 212 | 21 | Fryman 212 |
| 2 | Bassguy 410 | 12 | Mes OS 412 | 22 | PVH 412 |
| 3 | Prince 112 | 13 | Mes Trad 412 | 23 | Eddie 412 |
| 4 | Tweed 210 | 14 | Mes V30 212 | 24 | 2Rock 212 |
| 5 | Deluxe 112 | 15 | Mes EV 112 | 25 | Ampug 810 |
| 6 | Bdotone 212 | 16 | Cornfed 212 | 26 | Ampug 410 |
| 7 | Voxy 212 | 17 | ODS 212 | 27 | FR 210 |
| 8 | Mar G12M 412 | 18 | Spawn 412 | 28 | Mes 410 |
| 9 | Mar Silver 212 | 19 | SLO 412 | 29 | Agula 810 |
| 30–39 | **USER IR 01–10** (`--` when empty) | | | | |
:::

## MOD

Head `0x03`, params `0x2C 0x2D 0x2E 0x2F`.

| # | Model | `0x2C` | `0x2D` | `0x2E` | `0x2F` |
|---|---|---|---|---|---|
| 0 | Chorus-1 | INTENSITY | DEPTH | RATE | |
| 1 | Chorus-2 | RATE | DEPTH | | |
| 2 | Stereo Chorus | INTENSITY | WIDTH | RATE | |
| 3 | Vibrato | RATE | DEPTH | | |
| 4 | Detune | L | MIX | R | |
| 5 | Flanger | LEVEL | RATE | WIDTH | FEEDBACK |
| 6 | Phaser 90 | SPEED | | | |
| 7 | Phaser 100 | INTENSITY | SPEED | | |
| 8 | Chorus+ | SPEED | WIDTH | MODE | INTENSITY |
| 9 | Uni Vibe | SPEED | VOLUME | INTENSITY | MODE |
| 10 | Tremolo | RATE | DEPTH | | |
| 11 | Chorus-3 | RATE | DEPTH | TONE | |
| 12 | Harmony | KEY | MODE | HARM | MIX |

| Enumerated parameter | Values |
|---|---|
| Chorus+ MODE | 0 CHORUS, 1 FLANGER |
| Uni Vibe MODE | 0 CHORUS, 1 VIBE |
| Harmony KEY | 0–11: C, C#, D, Eb, E, F, F#, G, Ab, A, Bb, B |
| Harmony MODE | 0 MINOR, 1 MAJOR |
| Harmony HARM | 0–9: -8TH, -6TH, -5TH, -4TH, -3TH, 3TH, 4TH, 5TH, 6TH, 8TH |

## DELAY

Head `0x04`, params `0x30 0x31 0x32 0x33`. TIME shows as 0–100 in the app, not ms.

| # | Model | `0x30` | `0x31` | `0x32` | `0x33` |
|---|---|---|---|---|---|
| 0 | Analog Delay | TIME | FEEDBACK | LEVEL | |
| 1 | Digital Delay | TIME | FEEDBACK | LEVEL | |
| 2 | Mod Delay | TIME | FEEDBACK | MOD | LEVEL |
| 3 | Tape Delay | TIME | FEEDBACK | LEVEL | |
| 4 | Reverse Delay | TIME | FEEDBACK | LEVEL | |
| 5 | Pan Delay | TIME | FEEDBACK | LEVEL | |
| 6 | Physical Delay | TIME | FEEDBACK | LEVEL | |

## REVERB

Head `0x05`, params `0x36 0x37 0x38 0x39`.

| # | Model | `0x36` | `0x37` | `0x38` | `0x39` |
|---|---|---|---|---|---|
| 0 | Room | DECAY | TONE | LEVEL | |
| 1 | Hall | DECAY | TONE | PRE DELAY (ms) | LEVEL |
| 2 | Plate | DECAY | LEVEL | | |
| 3 | Spring | DECAY | LEVEL | | |
| 4 | Shimmer | LEVEL | DECAY | SHIMMER | |
| 5 | Damp | LEVEL | DEPTH | | |

## GATE

Head `0x06`, params `0x08 0x09`. One model, Noise Gate.

| CC | `0x08` | `0x09` |
|---|---|---|
| Knob | THRESHOLD | DECAY |

`0x07` is the EQ head, not a gate parameter.

## EQ

Head `0x07`, params `0x20`–`0x2B`. Raw 50 = slider centre, presumably 0 dB (the dB scaling is *unverified*).

| # | Model | `0x20` | `0x21` | `0x22` | `0x23` | `0x24` | `0x25` | `0x26` | `0x27` | `0x28` | `0x29` | `0x2A` | `0x2B` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 6-band EQ | 100Hz | 220Hz | 500Hz | 1.2kHz | 2.5kHz | 6.4kHz | | | | | | |
| 1 | 10-band EQ | GAIN | 31Hz | 62.5Hz | 125Hz | 250Hz | 500Hz | 1kHz | 2kHz | 4kHz | 8kHz | 16kHz | VOLUME |

## Drum

| CC | Direction | Meaning |
|---|---|---|
| `0x3F` | both | On/off: 1 playing, 0 stopped |
| `0x40` | both | Pattern: `style*10 + pattern`, 0–99 |
| `0x41` | both | Level 0–100 |

| `value / 10` | Style | `value / 10` | Style |
|---|---|---|---|
| 0 | Pop | 5 | Blues |
| 1 | Rock | 6 | Hip Hop |
| 2 | Metal | 7 | Jazz |
| 3 | Disco | 8 | Latin |
| 4 | Funk | 9 | Metro |

- **Pattern within a style** = `value % 10`. The app shows `Pop 01`…`Pop 10`.
- **Metro patterns** are time signatures, in order: 4/4, 2/4, 3/4, 5/4, 6/8, 7/8, 9/8, 10/8, 11/8, 12/8.
- **Pattern change on the pedal** also sends a SysEx drum [notification](/protocol/sysex#notifications) carrying that
  pattern's default BPM.
- **BPM has no CC.** It only travels in SysEx [`0x19`](/protocol/records#drum).

## Looper

### State report

Pedal → host, `B0 44 vv`, with `vv = (layer_flags << 4) | state`.

| State (low nibble) | Meaning |
|---|---|
| `0` | Empty / cleared |
| `1` | Recording |
| `2` | Playing |
| `3` | Overdubbing |
| `4` | Stopped |

| Flags (high nibble) | Meaning |
|---|---|
| `0x1_` | An overdub layer is on top (UNDO available) |
| `0x2_` | Base layer only: after the first take, or after an undo. REDO toggles back to `0x1_` |

Clean sequence captured: `01` rec → `22` play (base only) → `03` overdub → `12` play (+layer) → undo `22` → redo
`12` → `04` stop → `00` clear.

### Button commands

Host → pedal, `B1 44 vv`.

| `vv` | Button |
|---|---|
| `01` | REC / PLAY / DUB (record → play → overdub → play …) |
| `02` | STOP |
| `04` | CLEAR |
| `08` | UNDO / REDO |

The pedal's footswitches do the same: L = rec/play/dub, hold L = undo, R = stop, hold R = clear.

### Other looper CCs

`0x42` REC level, `0x43` PLAYBACK level, `0x49` LOOP SYNC and `0x4A` LOOP MODE are in [Global CCs](#global-ccs). The
looper's SysEx record is [`0x18`](/protocol/records#looper).

## Tuner

| CC | Meaning | Values |
|---|---|---|
| `0x45` | Note detected | 1 detected, 0 released |
| `0x46` | Pitch class | 0–11, counting from **A** |
| `0x48` | Cents | `0x32` (50) = in tune, lower = flat, higher = sharp (~1 unit per cent, *unverified*) |

| `0x46` | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Note | A | A# | B | C | C# | D | D# | E | F | F# | G | G# |

- **Confirmed on a bass:** open strings E, A, D, G send 7, 0, 5, 10.
- **Switching the tuner on/off** is a SysEx write, [`0x6F`](/protocol/commands#cmd-6f).
