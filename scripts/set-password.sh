#!/usr/bin/env bash
# Set the password of the UNO Q's `arduino` user to BOARD_PASSWORD from environments/.env.
# A brand-new board has no password, and sudo won't work until it has one. This uses
# Arduino's own /usr/local/bin/arduino-passwd (what App Lab runs at setup), which the
# arduino user may run without a password. The password goes over stdin, never on a
# command line.
set -euo pipefail

: "${BOARD_PASSWORD:?Choose a password and put it in BOARD_PASSWORD in environments/.env}"
printf '%s\n' "$BOARD_PASSWORD" | adb shell sudo -n /usr/local/bin/arduino-passwd
adb shell passwd -S arduino | grep -q ' P ' && echo "Password set." || {
  echo "The password didn't take: check with mise run board:shell" >&2
  exit 1
}
