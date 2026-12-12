#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --locked
target="${CARGO_TARGET_DIR:-target}"
app="$target/Mark UI.app"
mkdir -p "$app/Contents/MacOS"
cp "$target/debug/mark-ui-gallery" "$app/Contents/MacOS/mark-ui-gallery"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Mark UI</string>
  <key>CFBundleExecutable</key><string>mark-ui-gallery</string>
  <key>CFBundleIdentifier</key><string>io.mark-ui.gallery</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$app"
echo "$app"
