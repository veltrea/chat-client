#!/bin/bash
# Build and package ChatClient.app
set -euo pipefail
cd "$(dirname "$0")"

echo "Building release..."
cargo build --release

APP="ChatClient.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/chat-client "$APP/Contents/MacOS/chat-client"
chmod +x "$APP/Contents/MacOS/chat-client"

echo "Done: $APP ($(du -sh "$APP" | cut -f1))"
echo "  open ChatClient.app"
echo "  ENDPOINT=http://host:port open ChatClient.app"
