#!/bin/sh
# Baut „Kinder Kalender.app“ (Apple Silicon + Intel) in dist/ – zum Weitergeben per AirDrop, USB-Stick oder Cloud.
set -e
cd "$(dirname "$0")"
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
cargo build --release --target aarch64-apple-darwin
TARGETS="target/aarch64-apple-darwin/release/kinder_kalender"
if rustup target list --installed | grep -q x86_64-apple-darwin; then
  cargo build --release --target x86_64-apple-darwin
  TARGETS="$TARGETS target/x86_64-apple-darwin/release/kinder_kalender"
fi
APP="dist/Kinder Kalender.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create $TARGETS -output "$APP/Contents/MacOS/Kinder Kalender"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Kinder Kalender</string>
  <key>CFBundleDisplayName</key><string>Kinder Kalender</string>
  <key>CFBundleIdentifier</key><string>de.kinderkalender.app</string>
  <key>CFBundleExecutable</key><string>Kinder Kalender</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key><array><dict>
    <key>CFBundleTypeName</key><string>Kinder-Kalender-Plan</string>
    <key>CFBundleTypeExtensions</key><array><string>kinderplan</string></array>
    <key>CFBundleTypeRole</key><string>Editor</string>
  </dict></array>
</dict></plist>
PLIST
# App-Symbol aus icon.png (falls vorhanden)
if [ -f icon.png ]; then
  ICONSET="$(mktemp -d)/AppIcon.iconset"; mkdir -p "$ICONSET"
  for s in 16 32 128 256 512; do
    sips -z $s $s icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
    d=$((s*2)); sips -z $d $d icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
fi
codesign --force --deep -s - "$APP"
cd dist
rm -f "Kinder Kalender.zip" Kinder-Kalender-*.dmg Kinder-Kalender-macOS*
ditto -c -k --keepParent "Kinder Kalender.app" "Kinder Kalender.zip"
# DMG zum Installieren: App + Verknüpfung zum Programme-Ordner
STAGE="$(mktemp -d)/Kinder Kalender"
mkdir -p "$STAGE"
cp -R "Kinder Kalender.app" "$STAGE/"
ln -s /Applications "$STAGE/Programme"
hdiutil create -quiet -volname "Kinder Kalender $VERSION" -srcfolder "$STAGE" -ov -format UDZO "Kinder-Kalender-macOS.dmg"
# gleichbleibender Dateiname, damit der Download-Link auf GitHub immer zur neuesten Version führt
cp "Kinder Kalender.zip" "Kinder-Kalender-macOS.zip"
echo "Fertig ($VERSION): dist/Kinder Kalender.app, dist/Kinder-Kalender-macOS.zip und dist/Kinder-Kalender-macOS.dmg"
