#!/usr/bin/env bash
# Check the link from the microcontroller to Linux: listen on /dev/ttyHS1, reset the
# microcontroller, and print what it sends. Our firmware sends "ready" when it starts.
# Arduino's router must be stopped first (mise run board:router-stop).
set -euo pipefail

if adb shell systemctl is-active --quiet arduino-router; then
  echo "Arduino's router still holds /dev/ttyHS1. Run: mise run board:router-stop" >&2
  exit 1
fi

echo "Listening on /dev/ttyHS1 for 5 seconds and resetting the microcontroller..."
adb shell 'stty -F /dev/ttyHS1 115200 raw -echo \
  && (timeout 5 cat /dev/ttyHS1 &) \
  && sleep 0.5 \
  && /opt/openocd/bin/arduino-reset.sh >/dev/null 2>&1; sleep 5'
echo "(done: you should see \"ready\" above)"
