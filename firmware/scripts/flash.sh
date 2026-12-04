#!/usr/bin/env bash
# Flash the greeter firmware onto the UNO Q's microcontroller.
#
# The STM32U585 has no programming port of its own: the board's Linux side
# flashes it over SWD with OpenOCD. This does what Arduino's remoteocd does:
# copy the firmware to the board over adb, then run the board's OpenOCD.
set -euo pipefail
cd "$(dirname "$0")/.."

elf=target/thumbv8m.main-none-eabihf/release/greeter-firmware
remote=/tmp/greeter-firmware.elf

cargo build --release
adb push "$elf" "$remote"
# Same OpenOCD sequence as the board's own /opt/openocd/bin/arduino-flash.sh.
# Our firmware starts at 0x08000000, so it replaces Arduino's Zephyr core.
adb shell /opt/openocd/bin/openocd -d2 -s /opt/openocd -f openocd_gpiod.cfg \
  -c "'reset_config srst_only srst_push_pull; init; reset; halt; flash write_image erase $remote; reset; shutdown'"
