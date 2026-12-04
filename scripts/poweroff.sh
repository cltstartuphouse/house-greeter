#!/usr/bin/env bash
# Shut the UNO Q down cleanly and say when it's safe to unplug.
# Uses BOARD_PASSWORD from environments/.env for sudo, or asks for it.
set -euo pipefail
cd "$(dirname "$0")"

if ! adb get-state >/dev/null 2>&1; then
  echo "No board connected over USB." >&2
  exit 1
fi

echo "Shutting the board down..."
# The USB connection can drop before sudo returns, so a failure here isn't an error.
./board-sudo.sh systemctl poweroff || true

# The board leaves USB part-way through shutting down, while Linux is still unmounting
# its storage. Wait for that, then give it a margin before saying it's safe.
printf "Waiting for it to leave USB"
gone=0
for _ in $(seq 1 60); do
  if ! adb get-state >/dev/null 2>&1; then
    gone=1
    break
  fi
  printf "."
  sleep 1
done
echo

if [ "$gone" -ne 1 ]; then
  echo "The board is still connected after 60 seconds. Check it with: mise run board:shell" >&2
  exit 1
fi

margin=10
for ((i = margin; i > 0; i--)); do
  printf "\rFinishing shutdown: %2ds " "$i"
  sleep 1
done
printf "\rSafe to unplug the board now.   \n"
