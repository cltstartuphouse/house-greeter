#!/usr/bin/env bash
# Hand /dev/ttyHS1 between Arduino's router and the greeter.
#   scripts/router.sh stop   free the port for the greeter
#   scripts/router.sh start  give it back to Arduino's router and App Lab
set -euo pipefail
cd "$(dirname "$0")"

case "${1:-}" in
  stop)
    ./board-sudo.sh systemctl stop arduino-router-serial arduino-router
    # What the router's own service sets: 37 low, then 70 high, which tells the
    # microcontroller Linux is ready. The arduino user may set GPIOs without sudo.
    adb shell gpioset -c /dev/gpiochip1 -t0 37=0
    adb shell gpioset -c /dev/gpiochip1 -t0 70=1
    # With the boot services installed, the greeter's agent takes the port straight back.
    if adb shell systemctl is-enabled --quiet greeter-agent 2>/dev/null; then
      ./board-sudo.sh systemctl start greeter-agent
      echo "Router stopped: greeter-agent has /dev/ttyHS1."
    else
      echo "Router stopped: /dev/ttyHS1 is free."
    fi
    ;;
  start)
    # Starting the router stops greeter-agent if it's running: the two conflict.
    ./board-sudo.sh systemctl start arduino-router arduino-router-serial
    echo "Router started: App Lab has /dev/ttyHS1 again (until the next boot, if"
    echo "the greeter's boot services are installed)."
    ;;
  *)
    echo "usage: $0 stop|start" >&2
    exit 2
    ;;
esac
