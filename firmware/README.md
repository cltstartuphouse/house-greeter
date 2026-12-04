# firmware

Rust that runs on the Arduino. It watches the door with a distance sensor, reads the push-to-talk button and sends one line of text per event to the [agent](../agent/README.md) over USB serial. It only measures distance and never knows who is there.

Built on [avr-hal](https://github.com/Rahix/avr-hal) for an **Arduino Uno**. For another board, change the `arduino-hal` feature in `Cargo.toml`, `target-cpu` in `.cargo/config.toml` and `board` in `Ravedude.toml`.

## Wiring

| Uno pin | Goes to |
| --- | --- |
| 5V / GND | HC-SR04 VCC / GND |
| D2 | HC-SR04 TRIG |
| D3 | HC-SR04 ECHO |
| D4 | Push button, other leg to GND (internal pull-up, no resistor needed) |
| D13 | On-board LED: lit while someone is at the door |

## Build and flash

From the repo root, with [mise](https://mise.jdx.dev):

```bash
mise install          # Rust and ravedude
mise run setup        # avr-gcc and avrdude (Homebrew on macOS, apt on Linux)
mise run firmware:check   # type-check only, no board needed
mise run firmware:flash   # build, flash the plugged-in Uno, open its serial console
```

Without mise: install [rustup](https://rustup.rs), avr-gcc and avrdude, then `cargo install ravedude` and run `cargo run --release` in this folder. `rust-toolchain.toml` pins the nightly Rust that the AVR target needs, and rustup installs it automatically.

If ravedude can't find the board, set the port: `RAVEDUDE_PORT=/dev/cu.usbmodemXXXX mise run firmware:flash`.

Tuning lives at the top of `src/main.rs`: `NEAR_CM` (how close counts as "at the door") and `READINGS_TO_CHANGE` (how many readings must agree).

Never commit the compiled firmware (`target/`, `.hex`, `.elf`). Source only.
