#!/usr/bin/env python3
"""House greeter, web tap version.

Serves a small page with one button per FAQ question. Tapping a button shows
the answer on the phone and says it through the speaker. Every trigger (page
button, tag link, QR code, and later a sensor) goes through handle().

Standard library only. Run with: python3 web/greeter.py
"""

import json
import os
import queue
import random
import re
import shlex
import shutil
import subprocess
import threading
import time
import urllib.request
from datetime import datetime, timedelta, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from zoneinfo import ZoneInfo

WEB_DIR = Path(__file__).resolve().parent
ROOT = WEB_DIR.parent

HELLO_COOLDOWN_SECONDS = 30
CALENDAR_CACHE_SECONDS = 300
ASK_A_HOST = "I don't have that answer yet. Please ask a host."
ON_YOUR_SCREEN = "That one is on your screen."

# Short names for the questions in the FAQ, so links can be /?q=wifi.
KEYWORDS = [
    ("wifi", "wifi"),
    ("park", "parking"),
    ("coffee", "coffee"),
    ("tonight", "tonight"),
    ("bathroom", "bathroom"),
    ("membership", "membership"),
]
# Answers that are shown on the phone and never spoken aloud.
PRIVATE = re.compile(r"wi-?fi|password|door code", re.IGNORECASE)
PLACEHOLDER = re.compile(r"\[[^\]]*\]")

DEFAULT_GREETINGS = [
    "Welcome to CLT Startup House.",
    "Hey, welcome in. Glad you're here.",
    "Welcome. Make yourself at home.",
]


def load_env():
    """Read KEY=VALUE lines from .env at the repo root, if it exists."""
    path = ROOT / ".env"
    if not path.exists():
        return
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        os.environ.setdefault(key.strip(), value.strip().strip("\"'"))


def local_tz():
    return ZoneInfo(os.environ.get("GREETER_TZ", "America/New_York"))


# ---------- FAQ ----------

def slug_for(title):
    lower = title.lower()
    for needle, slug in KEYWORDS:
        if needle in lower:
            return slug
    return re.sub(r"[^a-z0-9]+", "-", lower.replace("'", "")).strip("-")


def clean(text):
    """Turn a markdown answer into plain text, keeping line breaks."""
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)  # [label](url) -> label
    text = text.replace("`", "")
    lines = [line.strip() for line in text.strip().splitlines()]
    return "\n".join(line for line in lines if line)


def load_faq():
    """Return {slug: {"title", "answer"}} from the device's FAQ file."""
    for name in ("faq.local.md", "faq.example.md"):
        path = ROOT / "docs" / name
        if path.exists():
            break
    else:
        return {}
    faq, title, body = {}, None, []

    def flush():
        if title:
            faq[slug_for(title)] = {"title": title, "answer": clean("\n".join(body))}

    for line in path.read_text().splitlines():
        if line.startswith("## "):
            flush()
            title, body = line[3:].strip(), []
        elif title is not None:
            body.append(line)
    flush()
    return faq


# ---------- Calendar ----------

_calendar = {"fetched": 0.0, "events": None}
_calendar_lock = threading.Lock()


def _unescape(value):
    return value.replace("\\n", " ").replace("\\N", " ").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\")


def _parse_start(params, value):
    """Return (start, all_day). Start is a datetime in the house's timezone."""
    tz = local_tz()
    if len(value) == 8:
        return datetime.strptime(value, "%Y%m%d").replace(tzinfo=tz), True
    naive = datetime.strptime(value.rstrip("Z"), "%Y%m%dT%H%M%S")
    if value.endswith("Z"):
        return naive.replace(tzinfo=timezone.utc).astimezone(tz), False
    try:
        source = ZoneInfo(params.get("TZID", ""))
    except Exception:
        source = tz
    return naive.replace(tzinfo=source).astimezone(tz), False


def parse_ics(text):
    """Pull start time, name and place out of each event. Repeating events are not expanded."""
    text = re.sub(r"\r?\n[ \t]", "", text)
    events, current = [], None
    for line in text.splitlines():
        if line == "BEGIN:VEVENT":
            current = {}
        elif line == "END:VEVENT":
            if current and "start" in current and current.get("name"):
                events.append(current)
            current = None
        elif current is not None and ":" in line:
            head, value = line.split(":", 1)
            name, *raw_params = head.split(";")
            params = dict(p.split("=", 1) for p in raw_params if "=" in p)
            if name == "DTSTART":
                try:
                    current["start"], current["all_day"] = _parse_start(params, value.strip())
                except ValueError:
                    pass
            elif name == "SUMMARY":
                current["name"] = _unescape(value.strip())
            elif name == "LOCATION":
                current["place"] = _unescape(value.strip())
    return events


def all_events():
    """Events from the public calendar, cached. Keeps the last good copy if a fetch fails."""
    url = os.environ.get("CALENDAR_URL", "").strip()
    if not url:
        return None
    with _calendar_lock:
        if time.time() - _calendar["fetched"] > CALENDAR_CACHE_SECONDS:
            try:
                with urllib.request.urlopen(url, timeout=8) as response:
                    _calendar["events"] = parse_ics(response.read().decode("utf-8", "replace"))
            except Exception as error:
                print(f"calendar fetch failed: {error}")
            _calendar["fetched"] = time.time()
        return _calendar["events"]


def events_today():
    events = all_events()
    if events is None:
        return None
    today = datetime.now(local_tz()).date()
    return sorted((e for e in events if e["start"].date() == today), key=lambda e: e["start"])


def describe(event):
    text = event["name"]
    if not event["all_day"]:
        text += " at " + event["start"].strftime("%I:%M %p").lstrip("0")
    if event.get("place"):
        text += ", " + event["place"]
    return text


def tonight_answer():
    events = events_today()
    if events is None:
        return ASK_A_HOST
    if not events:
        return "Nothing is on the calendar for today."
    return "On today:\n" + "\n".join(describe(e) + "." for e in events)


def next_event_sentence():
    events = events_today() or []
    now = datetime.now(local_tz())
    for event in events:
        if event["all_day"] or event["start"] > now - timedelta(minutes=30):
            return "On today: " + describe(event) + "."
    return ""


# ---------- Speech ----------

_speech = queue.Queue(maxsize=3)


def say_command():
    custom = os.environ.get("GREETER_SAY_CMD", "").strip()
    if custom:
        return shlex.split(custom)
    for command in (["say"], ["espeak-ng"], ["espeak"], ["spd-say", "--wait"]):
        if shutil.which(command[0]):
            return command
    return None


def _speech_worker():
    command = say_command()
    if command is None:
        print("No speech program found. Install espeak-ng or set GREETER_SAY_CMD. Printing instead.")
    while True:
        text = _speech.get()
        if command is None:
            print(f"[would say] {text}")
            continue
        try:
            subprocess.run(command + [text], timeout=60, check=False)
        except Exception as error:
            print(f"speech failed: {error}")


def say(text):
    """Queue a sentence for the speaker. Returns False if the speaker is too busy."""
    text = " ".join(text.split()).lstrip("-")
    try:
        _speech.put_nowait(text)
        return True
    except queue.Full:
        return False


# ---------- The one door ----------

_last_hello = 0.0
_hello_lock = threading.Lock()


def greeting_lines():
    path = ROOT / "docs" / "greetings.txt"
    if path.exists():
        lines = [l.strip() for l in path.read_text().splitlines()]
        lines = [l for l in lines if l and not l.startswith("#")]
        if lines:
            return lines
    return DEFAULT_GREETINGS


def handle(name):
    """Every trigger ends up here. Returns what to show, or None for an unknown name."""
    global _last_hello
    if name == "hello":
        text = " ".join(filter(None, [random.choice(greeting_lines()), next_event_sentence()]))
        with _hello_lock:
            fresh = time.time() - _last_hello > HELLO_COOLDOWN_SECONDS
            if fresh:
                _last_hello = time.time()
        return {"title": "Hello", "answer": text, "spoken": fresh and say(text)}

    entry = load_faq().get(name)
    if entry is None:
        return None
    title = entry["title"]
    answer = tonight_answer() if name == "tonight" else entry["answer"]
    if PRIVATE.search(title) or PRIVATE.search(answer):
        spoken = say(ON_YOUR_SCREEN)
    elif PLACEHOLDER.search(answer) or not answer:
        answer = ASK_A_HOST
        spoken = say(answer)
    else:
        spoken = say(answer)
    return {"title": title, "answer": answer, "spoken": spoken}


# ---------- Web ----------

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass  # Keep no record of who asked what.

    def _send(self, status, body, content_type):
        data = body if isinstance(body, bytes) else body.encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def _json(self, status, payload):
        self._send(status, json.dumps(payload), "application/json")

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        if path in ("/", "/index.html"):
            self._send(200, (WEB_DIR / "page.html").read_bytes(), "text/html; charset=utf-8")
        elif path == "/api/menu":
            faq = load_faq()
            self._json(200, [{"name": slug, "title": entry["title"]} for slug, entry in faq.items()])
        else:
            self._json(404, {"error": "not found"})

    def do_POST(self):
        path = self.path.split("?", 1)[0]
        match = re.fullmatch(r"/api/go/([a-z0-9-]{1,60})", path)
        result = handle(match.group(1)) if match else None
        if result is None:
            self._json(404, {"error": "I don't know that one."})
        else:
            self._json(200, result)


def main():
    load_env()
    port = int(os.environ.get("GREETER_WEB_PORT", "8090"))
    threading.Thread(target=_speech_worker, daemon=True).start()
    server = ThreadingHTTPServer(("0.0.0.0", port), Handler)
    print(f"Greeter is running. Open http://<this device's address>:{port}/ on a phone on the same wifi.")
    print(f"Door link (says hello when opened): http://<this device's address>:{port}/?q=hello")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")


if __name__ == "__main__":
    main()
