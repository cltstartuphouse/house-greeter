#!/usr/bin/env bash
# Run a command as root on the UNO Q over adb. Uses BOARD_PASSWORD from environments/.env
# when it's set, and otherwise asks for the board's password.
#   scripts/board-sudo.sh systemctl stop arduino-router
set -euo pipefail

if [ -n "${BOARD_PASSWORD:-}" ]; then
  # The password goes to sudo on stdin, so it never appears on a command line.
  printf '%s\n' "$BOARD_PASSWORD" | adb shell sudo -S -p "''" "$@"
else
  adb shell -t sudo "$@"
fi
