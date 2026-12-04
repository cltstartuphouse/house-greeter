#!/usr/bin/env bash
# Start the greeter at boot on the UNO Q, or put the board back the way Arduino ships it.
#   scripts/services.sh install    greeter-server and greeter-agent start at boot;
#                                  Arduino's router no longer does
#   scripts/services.sh uninstall  removes both, and the router starts at boot again
# Uses BOARD_PASSWORD from environments/.env for sudo, or asks for it.
set -euo pipefail
cd "$(dirname "$0")"

units=(greeter-server.service greeter-agent.service)
routers=(arduino-router.service arduino-router-serial.service)

case "${1:-}" in
  install)
    for unit in "${units[@]}"; do
      adb push "systemd/$unit" "/tmp/$unit" >/dev/null
      ./board-sudo.sh install -m 644 "/tmp/$unit" "/etc/systemd/system/$unit"
    done
    ./board-sudo.sh systemctl daemon-reload
    ./board-sudo.sh systemctl disable --now "${routers[@]}"
    ./board-sudo.sh systemctl enable --now "${units[@]}"
    echo "Installed: the greeter starts at boot. Logs: mise run board:logs"
    ;;
  uninstall)
    ./board-sudo.sh systemctl disable --now "${units[@]}" || true
    for unit in "${units[@]}"; do
      ./board-sudo.sh rm -f "/etc/systemd/system/$unit"
    done
    ./board-sudo.sh systemctl daemon-reload
    ./board-sudo.sh systemctl enable --now "${routers[@]}"
    echo "Uninstalled: Arduino's router starts at boot again."
    ;;
  *)
    echo "usage: $0 install|uninstall" >&2
    exit 2
    ;;
esac
