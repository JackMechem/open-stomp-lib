# Compatibility

Which pedals work with Open Stomp Manager and the open-stomp library. Everything here applies to both.

## Tested

| Pedal | Firmware | Connection | Result | Tested by |
|---|---|---|---|---|
| **SORAN Dual Stomp Lite** | V1.1.1 | USB and Bluetooth (Linux, macOS) | Everything works | Maintainer |
| **Strich Master Tone** | V1.1.0 | USB and Bluetooth (Ubuntu, `.deb` package) | Works, NAM and IR imports included | [Matt Garman](https://github.com/matt-garman) |

- **Strich Master Tone:** a rebranded Dual Stomp Lite. It even identifies itself the same way over USB: `SORAN JME STOMPBOX`, ID `3962:2000`.
- **Bluetooth on Linux:** on distributions whose BlueZ includes its MIDI plugin (Ubuntu, for one), disable the plugin first. See [Bluetooth on Linux](/manager/troubleshooting#bluetooth-on-linux).

## Untested

These share the Dual Stomp Lite's hardware and firmware family, but nobody has reported on them yet.

| Pedal | Expected | Notes |
|---|---|---|
| **SORAN Dual Stomp** | Should work, except the expression pedal | The same pedal as the Lite plus an expression pedal input. Expression pedal settings aren't supported or tested yet. |
| **SORAN Tiny Stomp** | Should work | The pocket-sized version. Expected to be identical to the Dual Stomp Lite. |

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
