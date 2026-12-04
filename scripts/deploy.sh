#!/usr/bin/env bash
# Build the agent and the server for the UNO Q's Linux side and copy them there over adb,
# with the greetings and the example FAQ, into ~/house-greeter on the board.
# The real answers go in ~/house-greeter/docs/faq.local.md on the board itself.
set -euo pipefail
cd "$(dirname "$0")/.."

target=aarch64-unknown-linux-gnu
dest=/home/arduino/house-greeter

(cd agent && cargo zigbuild --release --target "$target")
(cd server && cargo zigbuild --release --target "$target")

adb shell mkdir -p "$dest/docs"
adb push "agent/target/$target/release/greeter-agent" "$dest/greeter-agent"
adb push "server/target/$target/release/greeter-server" "$dest/greeter-server"
adb push docs/greetings.txt docs/faq.example.md "$dest/docs/"
echo "Deployed. Run them with: mise run board:server, mise run board:agent"
