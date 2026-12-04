#!/usr/bin/env bash
# Put Arduino's own firmware back on the microcontroller from the backup taken before the
# first flash (firmware/backup/arduino-mcu-backup.bin, which git ignores). After this,
# `mise run board:router-start` and App Lab work again. `mise run firmware:flash` undoes it.
set -euo pipefail
cd "$(dirname "$0")/.."

backup=backup/arduino-mcu-backup.bin
remote=/tmp/arduino-mcu-backup.bin
if [ ! -f "$backup" ]; then
  echo "No backup at firmware/$backup. It only exists on the machine that took it." >&2
  exit 1
fi

adb push "$backup" "$remote"
adb shell /opt/openocd/bin/openocd -d2 -s /opt/openocd -f openocd_gpiod.cfg \
  -c "'reset_config srst_only srst_push_pull; init; reset; halt; flash write_image erase $remote 0x08000000 bin; reset; shutdown'"
