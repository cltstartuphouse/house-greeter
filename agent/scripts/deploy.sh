#!/usr/bin/env bash
# Build the agent for the UNO Q's Linux side and copy it there over adb,
# with the greetings and the example FAQ, into ~/house-greeter on the board.
# The real answers go in ~/house-greeter/docs/faq.local.md on the board itself.
set -euo pipefail
cd "$(dirname "$0")/.."

target=aarch64-unknown-linux-gnu
cargo zigbuild --release --target "$target"

dest=/home/arduino/house-greeter
adb shell mkdir -p "$dest/docs"
adb push "target/$target/release/greeter-agent" "$dest/greeter-agent"
adb push ../docs/greetings.txt ../docs/faq.example.md "$dest/docs/"
echo "Deployed. Run it with: mise run board:agent"
