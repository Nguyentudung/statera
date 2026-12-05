#!/usr/bin/env bash
set -euo pipefail

version="${1:?usage: package-linux.sh VERSION TARGET}"
target="${2:?usage: package-linux.sh VERSION TARGET}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'invalid version' >&2; exit 1; }
[[ "$target" == x86_64-unknown-linux-gnu ]] || { echo 'unsupported Linux target' >&2; exit 1; }

root="$(cd "$(dirname "$0")/.." && pwd)"
binary="$root/target/$target/release/geogebrax-desktop"
[[ -x "$binary" ]] || { echo "missing executable: $binary" >&2; exit 1; }
[[ "$("$binary" --version)" == "GeoGebraX $version" ]] || { echo 'executable version mismatch' >&2; exit 1; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$root/dist" "$stage/portable" "$stage/deb/DEBIAN" "$stage/deb/usr/bin" "$stage/deb/usr/share/applications" "$stage/deb/usr/share/doc/geogebrax"
install -m755 "$binary" "$stage/portable/geogebrax-desktop"
sed "s/VERSION/$version/g" "$root/scripts/packaging/README-linux.txt" > "$stage/portable/README.txt"
install -m644 "$root/scripts/packaging/geogebrax.desktop" "$stage/portable/geogebrax.desktop"
install -m644 "$root/LICENSE" "$stage/portable/LICENSE"
tar -C "$stage/portable" -czf "$root/dist/geogebrax-$version-linux-x86_64.tar.gz" .

install -m755 "$binary" "$stage/deb/usr/bin/geogebrax-desktop"
install -m644 "$root/scripts/packaging/geogebrax.desktop" "$stage/deb/usr/share/applications/geogebrax.desktop"
install -m644 "$root/LICENSE" "$stage/deb/usr/share/doc/geogebrax/copyright"
sed "s/VERSION/$version/g" "$root/scripts/packaging/README-linux.txt" > "$stage/deb/usr/share/doc/geogebrax/README"
chmod 644 "$stage/deb/usr/share/doc/geogebrax/README"
cat > "$stage/deb/DEBIAN/control" <<EOF
Package: geogebrax
Version: $version
Section: education
Priority: optional
Architecture: amd64
Maintainer: GeoGebraX project <https://github.com/Nguyentudung/geogebrax>
Depends: libc6, libgcc-s1, libxcb1, libxcb-xkb1, libxkbcommon0, libxkbcommon-x11-0, libvulkan1, libfontconfig1
Description: Native mathematical graphing application
 GeoGebraX provides a two-dimensional graphing desktop application.
EOF
find "$stage/deb" -type d -exec chmod 755 {} +
dpkg-deb --build --root-owner-group "$stage/deb" "$root/dist/geogebrax-$version-linux-x86_64.deb"
test -s "$root/dist/geogebrax-$version-linux-x86_64.tar.gz"
test -s "$root/dist/geogebrax-$version-linux-x86_64.deb"
[[ "$(dpkg-deb --field "$root/dist/geogebrax-$version-linux-x86_64.deb" Version)" == "$version" ]] || { echo 'Debian version mismatch' >&2; exit 1; }
mkdir -p "$stage/verify-tar" "$stage/verify-deb"
tar -C "$stage/verify-tar" -xzf "$root/dist/geogebrax-$version-linux-x86_64.tar.gz"
dpkg-deb --extract "$root/dist/geogebrax-$version-linux-x86_64.deb" "$stage/verify-deb"
[[ "$("$stage/verify-tar/geogebrax-desktop" --version)" == "GeoGebraX $version" ]] || { echo 'tar executable version mismatch' >&2; exit 1; }
[[ "$("$stage/verify-deb/usr/bin/geogebrax-desktop" --version)" == "GeoGebraX $version" ]] || { echo 'Debian executable version mismatch' >&2; exit 1; }
