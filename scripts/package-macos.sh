#!/usr/bin/env bash
set -euo pipefail

version="${1:?usage: package-macos.sh VERSION TARGET ARCH}"
target="${2:?usage: package-macos.sh VERSION TARGET ARCH}"
arch="${3:?usage: package-macos.sh VERSION TARGET ARCH}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'invalid version' >&2; exit 1; }
[[ "$target" == "$arch-apple-darwin" ]] || { echo 'target and architecture mismatch' >&2; exit 1; }
[[ "$arch" == aarch64 || "$arch" == x86_64 ]] || { echo 'unsupported macOS architecture' >&2; exit 1; }
platform_arch="$arch"
if [[ "$arch" == aarch64 ]]; then platform_arch=arm64; fi

root="$(cd "$(dirname "$0")/.." && pwd)"
binary="$root/target/$target/release/geogebrax-desktop"
[[ -x "$binary" ]] || { echo "missing executable: $binary" >&2; exit 1; }
[[ "$("$binary" --version)" == "GeoGebraX $version" ]] || { echo 'executable version mismatch' >&2; exit 1; }
stage="$(mktemp -d)"
mount="$(mktemp -d)"
mounted=0
cleanup() {
  if [[ "$mounted" == 1 ]]; then hdiutil detach -quiet "$mount" || true; fi
  rm -rf "$stage" "$mount"
}
trap cleanup EXIT
app="$stage/GeoGebraX.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$root/dist"
install -m755 "$binary" "$app/Contents/MacOS/geogebrax-desktop"
install -m644 "$root/LICENSE" "$app/Contents/Resources/LICENSE"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>GeoGebraX</string>
<key>CFBundleDisplayName</key><string>GeoGebraX</string>
<key>CFBundleIdentifier</key><string>com.github.nguyentudung.geogebrax</string>
<key>CFBundleExecutable</key><string>geogebrax-desktop</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
</dict></plist>
EOF
cat > "$stage/README.txt" <<EOF
GeoGebraX $version for macOS $platform_arch.
Drag GeoGebraX.app into Applications. This build is unsigned and not notarized;
macOS Gatekeeper may require an explicit Open approval. No app icon is bundled.
EOF
hdiutil create -volname "GeoGebraX $version" -srcfolder "$stage" -ov -format UDZO "$root/dist/geogebrax-$version-macos-$platform_arch.dmg"
test -s "$root/dist/geogebrax-$version-macos-$platform_arch.dmg"
hdiutil attach -quiet -readonly -nobrowse -mountpoint "$mount" "$root/dist/geogebrax-$version-macos-$platform_arch.dmg"
mounted=1
plist="$mount/GeoGebraX.app/Contents/Info.plist"
plutil -lint "$plist"
for key in CFBundleShortVersionString CFBundleVersion; do
  [[ "$(/usr/libexec/PlistBuddy -c "Print :$key" "$plist")" == "$version" ]] || { echo "$key mismatch" >&2; exit 1; }
done
[[ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleName' "$plist")" == GeoGebraX ]] || { echo 'bundle name mismatch' >&2; exit 1; }
[[ "$("$mount/GeoGebraX.app/Contents/MacOS/geogebrax-desktop" --version)" == "GeoGebraX $version" ]] || { echo 'DMG executable version mismatch' >&2; exit 1; }
