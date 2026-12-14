#!/usr/bin/env bash
# Run this on macOS. Produces a universal .dmg (Apple Silicon + Intel).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
NAME="flowgocraft-theme-studio"
APP_NAME="FlowgoCraft Theme Studio"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

BIN="$STAGE/$NAME"
lipo -create \
  "target/aarch64-apple-darwin/release/$NAME" \
  "target/x86_64-apple-darwin/release/$NAME" \
  -output "$BIN"
chmod 755 "$BIN"

APP="$STAGE/$APP_NAME.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/$NAME"
cp "$ROOT/assets/icon.png" "$APP/Contents/Resources/icon.png"

# icns is optional; the window icon is drawn by the app itself.
if command -v sips >/dev/null && command -v iconutil >/dev/null; then
  ICONSET="$STAGE/icon.iconset"
  mkdir -p "$ICONSET"
  sips -z 16 16     assets/icon.png --out "$ICONSET/icon_16x16.png" >/dev/null
  sips -z 32 32     assets/icon.png --out "$ICONSET/icon_16x16@2x.png" >/dev/null
  sips -z 32 32     assets/icon.png --out "$ICONSET/icon_32x32.png" >/dev/null
  sips -z 64 64     assets/icon.png --out "$ICONSET/icon_32x32@2x.png" >/dev/null
  sips -z 128 128   assets/icon.png --out "$ICONSET/icon_128x128.png" >/dev/null
  sips -z 256 256   assets/icon.png --out "$ICONSET/icon_128x128@2x.png" >/dev/null
  sips -z 256 256   assets/icon.png --out "$ICONSET/icon_256x256.png" >/dev/null
  sips -z 512 512   assets/icon.png --out "$ICONSET/icon_256x256@2x.png" >/dev/null
  sips -z 512 512   assets/icon.png --out "$ICONSET/icon_512x512.png" >/dev/null
  cp assets/icon.png "$ICONSET/icon_512x512@2x.png"
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/icon.icns"
fi

cat > "$APP/Contents/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>$APP_NAME</string>
  <key>CFBundleDisplayName</key>
  <string>$APP_NAME</string>
  <key>CFBundleIdentifier</key>
  <string>app.flowgocraft.theme-studio</string>
  <key>CFBundleVersion</key>
  <string>$VERSION</string>
  <key>CFBundleShortVersionString</key>
  <string>$VERSION</string>
  <key>CFBundleExecutable</key>
  <string>$NAME</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleIconFile</key>
  <string>icon</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

mkdir -p "$ROOT/dist" "$STAGE/dmg"
cp -R "$APP" "$STAGE/dmg/"
ln -s /Applications "$STAGE/dmg/Applications"

OUT="$ROOT/dist/${NAME}_${VERSION}_universal.dmg"
rm -f "$OUT"
hdiutil create \
  -volname "$APP_NAME" \
  -srcfolder "$STAGE/dmg" \
  -ov \
  -format UDZO \
  "$OUT"
echo "Creato: $OUT"
