#!/bin/bash
set -e

cd "$(dirname "$0")"

# Configuration
APP_NAME="SwiftDrop"
RUST_LIB_DIR="../target/release"
C_MODULE_DIR="Sources/CSwiftDropCore"
BUILD_DIR=".build/manual"
APP_BUNDLE="$BUILD_DIR/$APP_NAME.app"

echo "=== Building SwiftDrop macOS App ==="

# Ensure Rust library exists
if [ ! -f "$RUST_LIB_DIR/libswiftdrop_core.dylib" ]; then
    echo "Error: Rust library not found at $RUST_LIB_DIR/libswiftdrop_core.dylib"
    echo "Run: cd ../core && cargo build --release"
    exit 1
fi

# Clean build dir
rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/src"

# Copy Swift sources, removing cross-module imports
echo "[1/4] Preparing sources..."
for f in Sources/SwiftDropCore/*.swift Sources/SwiftDrop/**/*.swift Sources/SwiftDrop/*.swift; do
    if [ -f "$f" ]; then
        # Remove "import SwiftDropCore" since all files compile together
        sed 's/^import SwiftDropCore$/\/\/ import SwiftDropCore (compiled together)/' "$f" > "$BUILD_DIR/src/$(basename "$f")"
    fi
done

# List sources
SWIFT_SOURCES=$(find "$BUILD_DIR/src" -name "*.swift" -type f | sort)
echo "   Sources:"
for s in $SWIFT_SOURCES; do echo "     - $(basename $s)"; done

# Also remove "import CSwiftDropCore" since we use bridging header instead
for f in "$BUILD_DIR/src/"*.swift; do
    sed -i '' 's/^import CSwiftDropCore$/\/\/ import CSwiftDropCore (bridging header)/' "$f"
done

# Compile using bridging header (avoids module map conflicts with CLT)
echo "[2/4] Compiling Swift sources..."
swiftc \
    -import-objc-header "$C_MODULE_DIR/include/swiftdrop_core.h" \
    -L "$RUST_LIB_DIR" \
    -lswiftdrop_core \
    -Xlinker -rpath -Xlinker @executable_path/../Frameworks \
    -framework SwiftUI \
    -framework AppKit \
    -framework Network \
    -framework CoreImage \
    -parse-as-library \
    -O \
    -o "$BUILD_DIR/$APP_NAME" \
    $SWIFT_SOURCES

echo "   Compiled successfully!"

# Create .app bundle
echo "[3/4] Creating app bundle..."
mkdir -p "$APP_BUNDLE/Contents/MacOS"
mkdir -p "$APP_BUNDLE/Contents/Frameworks"
mkdir -p "$APP_BUNDLE/Contents/Resources"

# Copy binary
cp "$BUILD_DIR/$APP_NAME" "$APP_BUNDLE/Contents/MacOS/"

# Copy dylib
cp "$RUST_LIB_DIR/libswiftdrop_core.dylib" "$APP_BUNDLE/Contents/Frameworks/"

# Fix dylib rpath
install_name_tool -change \
    "libswiftdrop_core.dylib" \
    "@executable_path/../Frameworks/libswiftdrop_core.dylib" \
    "$APP_BUNDLE/Contents/MacOS/$APP_NAME" 2>/dev/null || true

# Create Info.plist
cat > "$APP_BUNDLE/Contents/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>SwiftDrop</string>
    <key>CFBundleDisplayName</key>
    <string>SwiftDrop</string>
    <key>CFBundleIdentifier</key>
    <string>com.swiftdrop.app</string>
    <key>CFBundleVersion</key>
    <string>1.0.0</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>CFBundleExecutable</key>
    <string>SwiftDrop</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSLocalNetworkUsageDescription</key>
    <string>SwiftDrop uses the local network to discover and transfer files to nearby devices.</string>
    <key>NSBonjourServices</key>
    <array>
        <string>_swiftdrop._tcp</string>
    </array>
    <key>NSAppTransportSecurity</key>
    <dict>
        <key>NSAllowsLocalNetworking</key>
        <true/>
    </dict>
</dict>
</plist>
EOF

echo "[4/4] Build complete!"
echo ""
echo "   App bundle: $APP_BUNDLE"
echo "   To run: open $APP_BUNDLE"
echo "   To install: cp -r $APP_BUNDLE /Applications/"
