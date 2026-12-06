# Compatibility

Which pedals work with Open Stomp Manager and the open-stomp library. Everything here applies to both.

## Tested

| Pedal | Firmware | Connection | Result | Tested by |
|---|---|---|---|---|
| **SORAN Dual Stomp Lite** | V1.1.1 | USB and Bluetooth (Linux, macOS) | Everything works | Maintainer |
| **SORAN Dual Stomp** | V1.1.1 | USB (Linux) | Everything works; the expression pedal isn't visible over USB (see below) | Maintainer |
| **SORAN Tiny Stomp** | V1.1.1 | USB (Linux) | Everything works, NAM and IR imports included | Maintainer |
| **Strich Master Tone** | V1.1.0 | USB and Bluetooth (Ubuntu, `.deb` package) | Works, NAM and IR imports included | [Matt Garman](https://github.com/matt-garman) |

- **Same pedal underneath:** the Dual Stomp, the Tiny Stomp and the Strich Master Tone (a rebranded Dual Stomp Lite) all
  identify themselves like the Lite over USB (`SORAN JME STOMPBOX`, ID `3962:2000`), and presets, NAM and IR slots
  are the same.
- **Dual Stomp expression pedal:** it works on the pedal itself, and its toe switch swaps volume and wah mode, but the
  firmware doesn't send it over USB. Moving it or pressing the toe switch sends no MIDI and changes no record the
  pedal can be asked for, and the pedal ignores the unused CCs `0x3C`–`0x3E`. So Open Stomp Manager can't show the
  pedal's position or set its mode, and SORAN's own app can't either.
- **Bluetooth on Linux:** distributions whose BlueZ includes its MIDI plugin (Ubuntu, for one) are handled since
  Manager 0.10.1. See [Bluetooth on Linux](/manager/troubleshooting#bluetooth-on-linux) if it still won't connect.

## Check your pedal

A compatible pedal shows up as USB ID `3962:2000`, named `JME STOMPBOX`, whatever the brand on the case.

::: code-group

```sh [Linux]
lsusb | grep 3962:2000      # Bus 003 Device 007: ID 3962:2000 SORAN JME STOMPBOX
amidi -l                    # IO  hw:3,0,0  JME STOMPBOX MIDI 1
```

```sh [macOS]
system_profiler SPUSBDataType | grep -A4 "JME STOMPBOX"
```

:::

Open Stomp Manager shows the firmware version in the top bar once it's connected.

## Report your pedal

Tried a pedal or firmware version that isn't in the tested list? A report helps everyone, whether it worked or not.

1. Open a [hardware report](https://github.com/JackMechem/open-stomp-lib/issues/new?template=hardware_report.yml).
2. Include the pedal, its firmware version, your OS, and USB or Bluetooth.
3. Say what worked and what didn't: connecting, editing, saving presets, NAM and IR imports.
4. On Linux, add the output of `lsusb` and `amidi -l`.
