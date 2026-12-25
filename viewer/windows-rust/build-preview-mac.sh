#!/usr/bin/env bash
# Compile the same egui front end as Windows, with an isolated simulated grid.
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v cargo >/dev/null && [ -x /private/tmp/channel-cargo/bin/cargo ]; then
    export CARGO_HOME=/private/tmp/channel-cargo RUSTUP_HOME=/private/tmp/channel-rust
    export PATH="$CARGO_HOME/bin:$PATH"
fi
cargo build --locked
bundle="Channel One Rust Preview.app"
mkdir -p "$bundle/Contents/MacOS"
cat > "$bundle/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>ChannelOnePreview</string>
<key>CFBundleIdentifier</key><string>local.channelone.rustpreview</string>
<key>CFBundleName</key><string>Channel One Rust Preview</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.2.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
install -m 755 "${CARGO_TARGET_DIR:-target}/debug/channel-one" "$bundle/Contents/MacOS/ChannelOnePreview"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
printf 'Built %s/%s\n' "$PWD" "$bundle"
