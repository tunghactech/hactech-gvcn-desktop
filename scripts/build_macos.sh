#!/usr/bin/env bash
set -euo pipefail

APP_NAME="HactechGVCN"
VERSION="2.2.1"

echo "=== Building $APP_NAME v$VERSION for macOS ==="
cargo build --release

mkdir -p "dist/${APP_NAME}.app/Contents/MacOS"
mkdir -p "dist/${APP_NAME}.app/Contents/Resources"

cp "target/release/hactech-gvcn-desktop" "dist/${APP_NAME}.app/Contents/MacOS/${APP_NAME}"
chmod +x "dist/${APP_NAME}.app/Contents/MacOS/${APP_NAME}"

cat > "dist/${APP_NAME}.app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>HACTECH GVCN Desktop</string>
  <key>CFBundleDisplayName</key>
  <string>HACTECH GVCN Desktop</string>
  <key>CFBundleIdentifier</key>
  <string>vn.edu.hactech.gvcn</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

cd dist
zip -r "${APP_NAME}-macOS-$(uname -m).zip" "${APP_NAME}.app"
echo "Done! Package created at dist/${APP_NAME}-macOS-$(uname -m).zip"
