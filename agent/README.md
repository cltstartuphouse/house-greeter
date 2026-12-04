# agent

Rust that runs on a laptop or mini PC next to the Arduino. It reads events from the [firmware](../firmware/README.md), greets whoever arrives and answers questions from the FAQ.

## Run it

From the repo root, with [mise](https://mise.jdx.dev):

```bash
mise install
mise run agent:sim                          # no board needed: type events and questions
mise run ports                              # find the Arduino's port
mise run agent:run /dev/cu.usbmodemXXXX     # with the board plugged in
mise run test
```

Without mise: install [rustup](https://rustup.rs), then `cargo run -- --simulate` in this folder.

In `--simulate` mode, type `arrival`, `clear`, `ptt down` or `ptt up` to act like the board, or type a question. With the board attached, you can type a question at any time.

## Where things live

| File | What it does |
| --- | --- |
| `src/main.rs` | Wiring: reads input, reacts to events. `say()` is the one place the greeter talks. Hook up a speaker or screen there. |
| `src/protocol.rs` | Parses the lines the board sends |
| `src/faq.rs` | Picks the FAQ answer whose heading best matches the question |
| `../docs/greetings.txt` | Greeting lines, one per line |
| `../docs/faq.example.md` | FAQ with placeholders. On the device, copy it to `docs/faq.local.md` (git ignores it) and fill in the real answers. |

## Protocol: board to agent

57600 baud, one event per line.

| Line | Meaning |
| --- | --- |
| `ready` | The board booted |
| `arrival` | Someone stepped up to the door |
| `clear` | The doorway is empty again |
| `ptt down` | Push-to-talk button pressed |
| `ptt up` | Push-to-talk button released |

To add an event, change `firmware/src/main.rs`, `src/protocol.rs` and this table together.
