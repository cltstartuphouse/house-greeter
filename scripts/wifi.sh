#!/usr/bin/env bash
# Put the UNO Q on Wi-Fi with WIFI_SSID and WIFI_PASSWORD from environments/.env.
# The board's arduino user may join networks without sudo.
set -euo pipefail

: "${WIFI_SSID:?Set WIFI_SSID in environments/.env}"
if [ -z "${WIFI_PASSWORD:-}" ]; then
  if [ ! -t 0 ]; then
    echo "WIFI_PASSWORD is empty in environments/.env, and there's no terminal to ask in." >&2
    exit 1
  fi
  # No password saved: let nmcli ask for it on the board.
  adb shell -t nmcli --ask device wifi connect "'$WIFI_SSID'"
else
  # Sent on stdin, so it stays out of adb's command line and your shell history.
  # nmcli still receives it as an argument on the board, briefly.
  printf '%s\n' "$WIFI_PASSWORD" | adb shell \
    "read -r pw && nmcli device wifi connect '$WIFI_SSID' password \"\$pw\""
fi
echo "The board's address:"
adb shell hostname -I
