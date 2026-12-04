# house-greeter

An agent that welcomes people when they walk into CLT Startup House and helps them find their way around, built on the house's Arduinos.

The first version gets built by the room at House Jam Nº 6 on Thursday, November 5, 2026, at CLT Startup House in Charlotte. It's open source, and the house keeps using it after tonight.

**Contents:** [About](#about) · [Getting started](#getting-started) · [How it fits together](#how-it-fits-together) · [Working with the board](#working-with-the-board) · [Commands](#commands) · [Contributing](#contributing) · [Privacy rules](#privacy-rules) · [License](#license)

## About

### The problem

People walk in and don't know where to go, what's on tonight, where the coffee is or how to get on the wifi. A host can't be at the door all the time. The greeter can.

### Ideas to start from

| Idea | What that means |
| --- | --- |
| Say hello | Notice someone at the door and greet them |
| Answer the basics | Wifi, parking, where the coffee is, what's on tonight |
| Know the calendar | Pull today's events from the house's public calendar and point people to the right room |
| Watch a shelf | Stretch goal: a camera pointed only at a shelf that notices what's missing, for [house-inventory](https://github.com/cltstartuphouse/house-inventory) |

**Done for tonight** is the smallest thing that runs end to end: someone walks up, the greeter notices and says hello, and it can answer one question.

### Where things stand

| Works today | Not yet |
| --- | --- |
| A web page with a **Someone's here** button (stands in for a door sensor) and a question box | A real sensor or button: the board came without any |
| Answers from the FAQ, greetings taken in turn | The calendar, a speaker, push-to-talk with a microphone |
| The UNO Q on the house Wi-Fi, running the agent and server at every boot | Restoring Arduino's own firmware, tested on the board |
| Our firmware on its microcontroller, talking to Linux over `/dev/ttyHS1` | The web page and the microcontroller talking to each other |

Everything is written in Rust.

## Getting started

You don't need the board to start. Everything below runs on your laptop.

### 1. Install the tools

Install [mise](https://mise.jdx.dev), which installs the right versions of everything else. Then, from the repo root:

```bash
mise install
```

That gets you Rust (with the targets for the board), zig (to build for the board's Linux) and taplo (to format TOML files).

### 2. Try the greeter

The web page, at http://localhost:8080:

```bash
mise run server:run
```

Click **Someone's here** to get a greeting, or ask about parking or coffee.

Or in your terminal:

```bash
mise run agent:sim
```

Type `arrival` to act like the door sensor, or type a question. Press Ctrl-D to quit.

### 3. Make a change

Good first changes need no Rust at all:

- **Greetings:** [docs/greetings.txt](docs/greetings.txt), one per line.
- **Answers:** [docs/faq.example.md](docs/faq.example.md). Each `## Heading` is a question, and the text under it is the answer. Keep private answers out of it (see [Privacy rules](#privacy-rules)).

Restart `server:run` or `agent:sim` to see your change. Before you commit:

```bash
mise run format   # formats Rust and TOML
mise run test     # runs the tests and builds the firmware
```

Then see [Contributing](#contributing) for how to open a pull request.

## How it fits together

```
Arduino UNO Q
├─ STM32U585 microcontroller: firmware/
│     reads the sensor and button (none yet), sends "arrival", "ptt down", ...
│        │
│        ▼  /dev/ttyHS1
└─ Debian Linux
      agent/   greets people and answers questions in a terminal
      server/  the web page and API: "Someone's here" button, question box
      both read docs/ (the FAQ and greetings)
```

| Folder | What it is | Runs on |
| --- | --- | --- |
| [firmware/](firmware/README.md) | Rust with [Embassy](https://embassy.dev). It reads the door sensor and button and sends events like `arrival` to Linux. It knows nothing about who is there. | The board's STM32U585 microcontroller |
| [agent/](agent/README.md) | Reads events from the microcontroller, greets people and answers typed questions. Also holds the FAQ matching and greetings that the server shares. | The board's Linux side, or a laptop with `--simulate` |
| [server/](server/README.md) | The web page (Leptos, rendered on the server as plain HTML) and a small JSON API (axum). | The board's Linux side, or a laptop |
| [docs/](docs/) | The FAQ and greeting lines both programs read | |
| [scripts/](scripts/) | The board tasks' scripts: deploy, Wi-Fi, the router hand-over, the link check | Your computer |
| [environments/](environments/.env.example) | `.env.example` lists the passwords the board tasks use. Your filled-in copy, `.env`, stays on your machine. | |

Today the agent and the server run side by side and don't talk to each other. The web page covers what the missing sensor and button would do.

## Working with the board

### Hardware

The house has Arduinos you can build with tonight. They belong to the house: build with them here and leave them here. Commit source code only, never compiled firmware.

The greeter runs on an **[Arduino UNO Q](https://docs.arduino.cc/hardware/uno-q/)** (the 4 GB model). It's two computers on one board:

- a Qualcomm chip running **Debian Linux**, where the agent and the server run
- an **STM32U585 microcontroller**, where the firmware runs and sensors would connect

The board came with **no sensor or button**. The firmware is ready for an HC-SR04 distance sensor and a push button for when parts arrive. Wiring is in [firmware/README.md](firmware/README.md).

### Connect

Plug the board into your computer with USB-C. You reach its Linux side with `adb`:

```bash
mise run setup        # once: installs adb if you don't have it
adb devices           # the board should be listed
mise run board:shell  # a shell on the board
```

### Save the board's passwords

Some board tasks need the board's password, and `board:wifi` needs the Wi-Fi password. Save them once in `environments/.env`, which git ignores:

```bash
cp environments/.env.example environments/.env   # then fill it in
```

[environments/.env.example](environments/.env.example) says what each value is. mise loads the file into every task and hides the values in task output. Without the file, the tasks ask for passwords instead.

A brand-new board has no password, and sudo won't work until it has one. Choose one, put it in `BOARD_PASSWORD`, and run this once:

```bash
mise run board:set-password
```

### Get it on Wi-Fi

```bash
mise run board:wifi   # joins WIFI_SSID from environments/.env, then prints the board's address
```

Pick the network the people using the page are on. Guest networks often stop devices from seeing each other. If the page won't load from a phone on the guest network, use the house network.

### Put the greeter on it

```bash
mise run deploy         # builds the agent and server, copies them to ~/house-greeter on the board
mise run board:install  # once: starts them at every boot
mise run board:logs     # follow what they're doing (Ctrl-C to stop)
```

`board:install` sets up two services that start at boot and restart if they crash:

- **greeter-server**: the web page and API on port 8080.
- **greeter-agent**: reads the microcontroller on `/dev/ttyHS1`.

Arduino's router no longer starts at boot. It's of no use once our firmware is on the microcontroller. After this, `mise run deploy` restarts the services itself. `mise run board:uninstall` puts the board back the way Arduino ships it.

To try something without installing, `mise run board:server` and `board:agent` run them in your terminal instead.

Then open `http://<the board's address>:8080` from any device on the same network. Without Wi-Fi, forward the port and open http://localhost:8080 on the computer the board is plugged into:

```bash
adb forward tcp:8080 tcp:8080
```

The real FAQ answers (the wifi password and so on) go in `~/house-greeter/docs/faq.local.md` **on the board**, never in the repo.

### Unplug it

The board is a small Linux computer, so shut it down before pulling its power:

```bash
mise run board:poweroff   # tells you when it's safe to unplug
```

Plugged into any USB-C power supply, it boots, rejoins the Wi-Fi it knows and starts the greeter by itself (with `board:install` done). The network may give it a new address. With the board on USB, `adb shell hostname -I` shows it.

### Flash the microcontroller

```bash
mise run firmware:flash
```

The microcontroller has no programming port of its own, so the board's Linux side flashes it. This replaces Arduino's own firmware, so **Arduino App Lab won't work on that board** until Arduino's firmware goes back on. A backup was taken before the first flash and is kept out of the repo. `mise run firmware:restore` writes it back. It needs that backup file in `firmware/backup/`, which only exists on the machine that took it.

### Use the link between the two chips

The microcontroller talks to Linux over `/dev/ttyHS1`, which Arduino's router service normally holds. The router tasks use `BOARD_PASSWORD`, or ask for it:

```bash
mise run board:router-stop   # free the port
mise run board:link-check    # reset the microcontroller and show what it sends ("ready")
mise run board:agent         # run the agent, reading the microcontroller
mise run board:router-start  # when you're done: give the port back to App Lab
```

More detail: [firmware/README.md](firmware/README.md), [agent/README.md](agent/README.md#on-the-uno-q), [server/README.md](server/README.md#on-the-uno-q).

## Commands

All of them run from the repo root. `mise tasks` lists them too.

| Command | What it does |
| --- | --- |
| **On your laptop** | |
| `mise run server:run` | The web page and API on http://localhost:8080 |
| `mise run agent:sim` | The greeter in your terminal, no board needed |
| `mise run test` | The agent's and server's tests, plus a firmware build |
| `mise run format` | Formats Rust and TOML (`format:check` only checks) |
| `mise run firmware:build` | Builds the firmware without a board |
| **With the board plugged in** | |
| `mise run setup` | Installs `adb` if needed |
| `mise run board:shell` | A shell on the board |
| `mise run board:set-password` | Gives a brand-new board's `arduino` user the password in `environments/.env` |
| `mise run board:wifi` | Joins the Wi-Fi in `environments/.env` and prints the board's address |
| `mise run deploy` | Copies the agent and server to the board |
| `mise run board:install` / `board:uninstall` | Starts the greeter at every boot, or gives the board back to Arduino's router |
| `mise run board:poweroff` | Shuts the board down and tells you when it's safe to unplug |
| `mise run board:logs` | Follows the greeter's logs on the board |
| `mise run board:server` | Runs the web page on the board, in your terminal |
| `mise run firmware:flash` | Flashes the microcontroller |
| `mise run firmware:restore` | Puts Arduino's own firmware back from the local backup |
| `mise run board:router-stop` / `board:router-start` | Takes `/dev/ttyHS1` from Arduino's router, or gives it back |
| `mise run board:link-check` | Resets the microcontroller and shows what it sends |
| `mise run board:agent` | Runs the agent on the board, in your terminal, against the microcontroller |
| `mise run agent:run <port>`, `mise run ports` | The agent against any serial port, and the list of ports |

## Contributing

### Start here

1. Read [CONTRIBUTING.md](CONTRIBUTING.md). It has a no-terminal path if you've never used git.
2. Pick an issue labeled for your level and comment "I'm on this":
   - [`level: beginner`](https://github.com/cltstartuphouse/house-greeter/issues?q=is%3Aissue+is%3Aopen+label%3A%22level%3A+beginner%22): the FAQ, greeting lines and wiring docs
   - [`level: intermediate`](https://github.com/cltstartuphouse/house-greeter/issues?q=is%3Aissue+is%3Aopen+label%3A%22level%3A+intermediate%22): greeting, answers, calendar and push-to-talk
   - [`level: advanced`](https://github.com/cltstartuphouse/house-greeter/issues?q=is%3Aissue+is%3Aopen+label%3A%22level%3A+advanced%22): the board, the architecture and presence detection
3. Issue #1, "Pick the board and the architecture," merges first. Until it does, work on the FAQ and greeting lines or pair with that group.

### Code style

- Rust is formatted with `rustfmt.toml` and TOML with `taplo.toml`. Run `mise run format` before you commit.
- `.editorconfig` sets 2-space indents and UTF-8 for any editor that supports it.
- `.claude/settings.json` holds shared settings for Claude Code. Your own settings go in `.claude/settings.local.json`, which git ignores.

### How changes land

Fork the repo, make your change on a branch and open a pull request into `main`. Automated checks run on every pull request, and a maintainer reviews and merges. See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## Privacy rules

The greeter sits at the front door of a place people trust, so these aren't optional:

- **No face recognition and no names.** It greets everyone the same way.
- **No recordings.** Don't save audio, video or images of people.
- **Push-to-talk only.** No always-on microphone.
- **The shelf camera points at the shelf.** It processes frames on the device and stores none.
- **Public calendar data only.** Event names and times from the house's public calendar. Never guest lists.
- **Private answers stay private.** The wifi password, door codes and anything else private go in `docs/faq.local.md` on the device, which git ignores. The repo only has [`docs/faq.example.md`](docs/faq.example.md) with placeholders. The API's list of questions (`GET /faq`) never includes answers.
- **No keys in code.** Passwords and keys go in `environments/.env`, which git ignores. That includes an AI model's key if you use one.

## License

[MIT](LICENSE). By contributing, you agree your work is licensed the same way.

Proximity creates collisions. Collisions create breakthroughs.
