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
    echo "Router stopped: /dev/ttyHS1 is free."
    ;;
  start)
    ./board-sudo.sh systemctl start arduino-router arduino-router-serial
    echo "Router started: App Lab has /dev/ttyHS1 again."
    ;;
  *)
    echo "usage: $0 stop|start" >&2
    exit 2
    ;;
esac
