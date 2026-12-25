#!/bin/bash
set -eu
cd "$(dirname "$0")"
dest="../Channel One.app/Contents"
mkdir -p "$dest/MacOS"
cat > "$dest/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Channel One</string>
<key>CFBundleExecutable</key><string>ChannelOne</string>
<key>CFBundleIdentifier</key><string>local.swiss.ChannelOne</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>NSLocalNetworkUsageDescription</key><string>Connect directly to your recorder to display channel 1.</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
clang -O2 launch.c -o "$dest/MacOS/ChannelOne"
codesign -s - --force "../Channel One.app"
codesign --verify "../Channel One.app"
