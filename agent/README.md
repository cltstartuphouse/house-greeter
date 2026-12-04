# agent

Rust that runs on the Arduino UNO Q's Linux side, or on a laptop for development. It reads events from the [firmware](../firmware/README.md), greets whoever arrives and answers questions from the FAQ.

## On a laptop

From the repo root, with [mise](https://mise.jdx.dev):

```bash
mise install
mise run agent:sim    # no board needed: type events and questions
mise run test
```

Without mise: install [rustup](https://rustup.rs), then `cargo run -- --simulate` in this folder.

In `--simulate` mode, type `arrival`, `clear`, `ptt down` or `ptt up` to act like the board, or type a question.

## On the UNO Q

The board has no Rust toolchain. The agent cross-compiles on your machine (with zig as the linker) and is copied over USB-C with adb.

```bash
mise run setup              # adb
mise run deploy             # build the agent and server, copy to ~/house-greeter on the board
mise run firmware:flash     # the microcontroller side (see firmware/README.md first)
mise run board:router-stop  # free /dev/ttyHS1 from Arduino's router (asks for the board's password)
mise run board:agent        # run it; type a question any time
mise run board:router-start # when you're done: give the port back to App Lab
```

The private answers go in `~/house-greeter/docs/faq.local.md` **on the board**. Copy `faq.example.md` there and fill it in. It never goes in the repo.

## Where things live

| File | What it does |
| --- | --- |
| `src/main.rs` | Wiring: reads input, reacts to events. `say()` is the one place the greeter talks. Hook up a speaker or screen there. |
| `src/protocol.rs` | Parses the lines the board sends |
| `src/faq.rs` | Picks the FAQ answer whose heading best matches the question |
| `../docs/greetings.txt` | Greeting lines, one per line |
| `../docs/faq.example.md` | FAQ with placeholders. On the device, copy it to `docs/faq.local.md` (git ignores it) and fill in the real answers. |

## Protocol: board to agent

115200 baud, one event per line, over `/dev/ttyHS1` on the UNO Q.

| Line | Meaning |
| --- | --- |
| `ready` | The board booted |
| `arrival` | Someone stepped up to the door |
| `clear` | The doorway is empty again |
| `ptt down` | Push-to-talk button pressed |
| `ptt up` | Push-to-talk button released |

To add an event, change `firmware/src/main.rs`, `src/protocol.rs` and this table together.
