#!/usr/bin/env bash
set -euo pipefail

APP_NAME="HactechGVCN"
VERSION="3.0.1"
UNIVERSAL="${UNIVERSAL:-1}"

echo "=== Building $APP_NAME v$VERSION for macOS (UNIVERSAL=$UNIVERSAL) ==="

mkdir -p "dist/${APP_NAME}.app/Contents/MacOS"
mkdir -p "dist/${APP_NAME}.app/Contents/Resources"

if [ "$UNIVERSAL" = "1" ]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release --target aarch64-apple-darwin
  cargo build --release --target x86_64-apple-darwin
  lipo -create \
    "target/aarch64-apple-darwin/release/hactech-gvcn-desktop" \
    "target/x86_64-apple-darwin/release/hactech-gvcn-desktop" \
    -output "dist/${APP_NAME}.app/Contents/MacOS/${APP_NAME}"
  PKG_NAME="${APP_NAME}-macOS-Universal.zip"
else
  cargo build --release
  cp "target/release/hactech-gvcn-desktop" "dist/${APP_NAME}.app/Contents/MacOS/${APP_NAME}"
  PKG_NAME="${APP_NAME}-macOS-$(uname -m).zip"
fi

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
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

# Ký ad-hoc nội bộ (giúp Gatekeeper ổn định hơn trước khi phân phối nội bộ)
codesign --force --deep --sign - "dist/${APP_NAME}.app" 2>/dev/null || true

cd dist
rm -f "${PKG_NAME}"
zip -ry "${PKG_NAME}" "${APP_NAME}.app"
echo "Done! Package created at dist/${PKG_NAME}"
