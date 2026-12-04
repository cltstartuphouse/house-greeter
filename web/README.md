# web

The page a visitor's phone opens, and the small server behind it. A visitor taps an NFC tag or scans a QR code, the page opens, they tap a question, see the answer and hear it from the speaker.

It is plain Python with no packages to install. It runs on the Linux side of the Arduino UNO Q, or on a laptop.

## Run it

```bash
cp .env.example .env                      # then set CALENDAR_URL
cp docs/faq.example.md docs/faq.local.md  # then fill in the real answers
python3 web/greeter.py
```

Open `http://<device address>:8090/` on a phone on the same wifi.

On Linux, install a voice first: `sudo apt install espeak-ng`. On a Mac the built-in `say` is used.

## Links for tags and QR codes

| Link | What happens |
| --- | --- |
| `/?q=hello` | Opens the page and says hello with today's next event. Put this one at the door. |
| `/?q=wifi` | Shows the wifi details on the phone. Never spoken. |
| `/?q=coffee`, `/?q=parking`, `/?q=bathroom`, `/?q=membership` | Shows and speaks that answer. |
| `/?q=tonight` | Shows and speaks today's events from the public calendar. |

NTAG215 tags work on iPhone and Android with no app. Write each link as a URL record with a tool like NFC Tools.

## Making it talk from other code

Anything on the board can make the speaker talk with one request:

```bash
curl -X POST localhost:8090/api/go/hello
curl -X POST localhost:8090/api/go/coffee
```

That is how a sensor or button event from the [agent](../agent/README.md) can reach the speaker.

## How it fits with the rest

- Questions and answers come from `docs/faq.local.md`, the same file the agent and [server](../server/README.md) read. Each `## heading` is a question. Edit the file and the page updates on the next tap.
- Greeting lines come from `docs/greetings.txt`, shared with the agent.
- The Rust server on port 8080 answers typed questions as JSON. This one serves the page, speaks, and reads the calendar. They overlap on FAQ answers and could be merged later.
- Every trigger calls `handle(name)` in `greeter.py`.
- Hello is spoken at most once every 30 seconds.

## Privacy

- Answers that mention wifi, a password or a door code are shown on the phone and never spoken.
- No request logs. The greeter keeps no record of who asked what.
- It only speaks sentences from the FAQ, the greeting lines and the calendar. A visitor cannot make it say their own text.
- Repeating calendar events are not expanded yet. Only events with their own entry for today show up.
