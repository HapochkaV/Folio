#!/bin/bash
# Assemble a locally signed bundle with Folio's icon and the original Arke notices. No installation or publishing.
set -euo pipefail
cd "$(dirname "$0")/../.."
profile=debug
if [[ "${1:-}" == "--release" ]]; then
    profile=release
    cargo build --locked --release -p arke-app --bin arke
else
    cargo build --locked -p arke-app --bin arke
fi
target="${CARGO_TARGET_DIR:-target}"
bundle="$target/Folio.app/Contents"
mkdir -p "$bundle/MacOS" "$bundle/Resources"
version=$(cat packaging/macos/VERSION)
cat > "$bundle/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.HapochkaV.Folio</string>
<key>CFBundleExecutable</key><string>Folio</string>
<key>CFBundleDisplayName</key><string>Folio</string>
<key>CFBundleName</key><string>Folio</string>
<key>CFBundleIconFile</key><string>Folio.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>7</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSAppleEventsUsageDescription</key><string>Folio requests read-only access to Finder to display the contents of the Trash. No files are modified.</string>
<key>CFBundleDocumentTypes</key><array><dict>
<key>CFBundleTypeName</key><string>Folder</string>
<key>CFBundleTypeRole</key><string>Viewer</string>
<key>LSHandlerRank</key><string>Alternate</string>
<key>LSItemContentTypes</key><array><string>public.folder</string></array>
</dict></array>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>zh-TW</string><string>zh-CN</string><string>de</string><string>es</string><string>pt-BR</string><string>ja</string><string>ru</string><string>fr</string><string>ko</string><string>th</string><string>vi</string><string>it</string><string>pl</string><string>uk</string></array>
<key>NSHighResolutionCapable</key><true/>
<key>NSHumanReadableCopyright</key><string>Folio by HapochkaV, based on Arke © 2026 Koimsurai. AGPL-3.0-only.</string>
</dict></plist>
PLIST
plutil -lint "$bundle/Info.plist"
icons="$target/Folio.iconset"
mkdir -p "$icons"
for side in 16 32 128 256 512; do
    for factor in 1 2; do
        size=$((side*factor))
        suffix=""
        if [[ $factor == 2 ]]; then suffix="@2x"; fi
        sips -s format png -z "$size" "$size" packaging/macos/Folio.png --out "$icons/icon_${side}x${side}${suffix}.png" >/dev/null
    done
done
iconutil -c icns "$icons" -o "$bundle/Resources/Folio.icns"
cp LICENSE NOTICE THIRD_PARTY_LICENSES.md THIRD_PARTY_NOTICES.md "$bundle/Resources/"
echo "Folio for macOS, modified 2026-12-31. Source https://github.com/HapochkaV/Folio" > "$bundle/Resources/MODIFICATIONS.txt"
install -m 755 "$target/$profile/arke" "$bundle/MacOS/Folio"
bash packaging/macos/cloud-helper.sh "$target" "$bundle"
codesign --force --sign - "$target/Folio.app"
codesign --verify --strict "$target/Folio.app"
