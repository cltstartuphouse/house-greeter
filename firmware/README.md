# firmware

Rust that runs on the **Arduino UNO Q's microcontroller**, an STM32U585 (Arm Cortex-M33), built with [Embassy](https://embassy.dev). It watches the door with a distance sensor, reads the push-to-talk button and sends one line of text per event to the [agent](../agent/README.md). The agent runs on the board's own Linux side, and the two talk over the board's internal serial link. It only measures distance and never knows who is there.

## Wiring

| UNO Q pin | STM32 pin | Goes to |
| --- | --- | --- |
| 5V / GND | | HC-SR04 VCC / GND |
| D2 | PB3 | HC-SR04 TRIG |
| D3 | PB0 | HC-SR04 ECHO |
| D4 | PA12 | Push button, other leg to GND (internal pull-up, no resistor needed) |
| LED3 green | PH11 | On the board: lit while someone is at the door |

The UNO Q's pins run at 3.3 V, but a classic HC-SR04 sends back a 5 V echo. Until someone checks the board's specs, put a voltage divider on ECHO (for example 1 kΩ in series and 2 kΩ to GND) or use a 3.3 V version of the sensor (HC-SR04P, RCWL-1601).

Pin names come from Arduino's [UNO Q board definition](https://github.com/arduino/ArduinoCore-zephyr/blob/main/variants/arduino_uno_q_stm32u585xx/arduino_uno_q_stm32u585xx.overlay).

## Build and flash

From the repo root, with [mise](https://mise.jdx.dev) and the board plugged in over USB-C:

```bash
mise install            # Rust with the STM32 target
mise run setup          # adb, which reaches the board over USB-C
mise run firmware:build # no board needed
mise run firmware:flash
```

The STM32 has no programming port of its own. The board's Linux side programs it with OpenOCD. `scripts/flash.sh` copies the firmware over with adb and runs the same OpenOCD sequence as the board's own `/opt/openocd/bin/arduino-flash.sh`.

**Flashing replaces Arduino's firmware on the microcontroller.** App Lab and Arduino sketches won't run on that board until Arduino's firmware goes back on. Arduino's tools can do that, but nobody here has tried it yet.

## How it talks to Linux

The internal link is LPUART1: TX on PG7, which shows up on Linux as `/dev/ttyHS1`, at 115200 baud. Arduino's router service normally holds that port, so run `mise run board:router-stop` before starting the agent. See [agent/README.md](../agent/README.md) for the protocol.

Tuning lives at the top of `src/main.rs`: `NEAR_CM` (how close counts as "at the door") and `READINGS_TO_CHANGE` (how many readings must agree).

Never commit the compiled firmware (`target/`, `.elf`, `.bin`). Source only.
