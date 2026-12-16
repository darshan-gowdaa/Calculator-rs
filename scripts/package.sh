#!/bin/sh
# Packages a release build for Linux or macOS into dist/: the raw binary used by
# install.sh and self-update, and a tar.gz with the binary, documentation and
# installer scripts (plus calculator-rs.app on macOS).
#
#   sh scripts/package.sh                       # binary from target/release
#   sh scripts/package.sh x86_64-apple-darwin   # binary from target/<triple>/release
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
triple="${1:-}"
if [ -n "$triple" ]; then
    binary="$root/target/$triple/release/calculator-rs"
else
    binary="$root/target/release/calculator-rs"
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) triple=x86_64-unknown-linux-gnu ;;
        Linux-aarch64) triple=aarch64-unknown-linux-gnu ;;
        Darwin-arm64) triple=aarch64-apple-darwin ;;
        Darwin-x86_64) triple=x86_64-apple-darwin ;;
        *) echo "Unsupported build host" >&2; exit 1 ;;
    esac
fi
case "$triple" in
    x86_64-unknown-linux-gnu) platform=linux-x86_64 ;;
    aarch64-unknown-linux-gnu) platform=linux-aarch64 ;;
    aarch64-apple-darwin) platform=macos-aarch64 ;;
    x86_64-apple-darwin) platform=macos-x86_64 ;;
    *) echo "No release platform for $triple" >&2; exit 1 ;;
esac
[ -x "$binary" ] || { echo "Build first: cargo build --release --locked${1:+ --target $1}" >&2; exit 1; }
[ "$(wc -c < "$binary")" -le 67108864 ] || { echo "Executable exceeds the self-update size limit." >&2; exit 1; }

dist="$root/dist"
mkdir -p "$dist"
cp "$binary" "$dist/calculator-rs-$platform"
chmod 755 "$dist/calculator-rs-$platform"

stage="$(mktemp -d "${TMPDIR:-/tmp}/calculator-rs-package-XXXXXX")"
trap 'rm -rf "$stage"' EXIT
folder="calculator-rs-v$version-$platform"
mkdir -p "$stage/$folder"
cp "$binary" "$stage/$folder/calculator-rs"
cp "$root/README.md" "$root/LICENSE" "$root/CHANGELOG.md" "$stage/$folder/"
cp -R "$root/licenses" "$stage/$folder/licenses"
if [ "${platform%%-*}" = linux ]; then
    cp "$root/assets/calculator-rs.desktop" "$stage/$folder/"
    cp "$root/assets/calculator-rs.png" "$stage/$folder/"
fi
if [ "${platform%%-*}" = macos ]; then
    # A self-contained app for drag-and-drop installs; self-update replaces the
    # binary inside it.
    app="$stage/$folder/calculator-rs.app/Contents"
    mkdir -p "$app/MacOS" "$app/Resources" "$stage/calculator-rs.iconset"
    cp -R "$root/licenses" "$app/Resources/licenses"
    cp "$binary" "$app/MacOS/calculator-rs"
    for size in 16 32 128 256 512; do
        sips -z "$size" "$size" "$root/assets/calculator-rs.png" --out "$stage/calculator-rs.iconset/icon_${size}x${size}.png" >/dev/null
        twice=$((size * 2))
        sips -z "$twice" "$twice" "$root/assets/calculator-rs.png" --out "$stage/calculator-rs.iconset/icon_${size}x${size}@2x.png" >/dev/null
    done
    iconutil -c icns "$stage/calculator-rs.iconset" -o "$app/Resources/calculator-rs.icns"
    cat > "$app/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>calculator-rs</string>
<key>CFBundleIdentifier</key><string>local.calculator-rs.desktop</string>
<key>CFBundleExecutable</key><string>calculator-rs</string>
<key>CFBundleIconFile</key><string>calculator-rs</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
fi
tar -C "$stage" -czf "$dist/$folder.tar.gz" "$folder"
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$dist" && sha256sum "calculator-rs-$platform" "$folder.tar.gz" > "$folder-SHA256SUMS")
else
    (cd "$dist" && shasum -a 256 "calculator-rs-$platform" "$folder.tar.gz" > "$folder-SHA256SUMS")
fi
echo "Packaged calculator-rs v$version for $platform in $dist"
