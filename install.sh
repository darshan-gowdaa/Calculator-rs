#!/bin/sh
# Installs calculator-rs on Linux or macOS from a GitHub Release or a verified
# local release folder. Never modifies shell startup files.
set -eu

fail() {
    printf 'calculator-rs installer: %s\n' "$1" >&2
    exit 1
}

repo="darshan-gowdaa/Calculator-rs"
script_dir="$(cd "$(dirname "$0")" && pwd)"
from_dir=""
version=""
install_dir="${HOME}/.local/share/calculator-rs"
no_link=0
no_desktop=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --from-directory)
            [ "$#" -ge 2 ] || fail "--from-directory requires a path"
            from_dir="$2"
            shift 2
            ;;
        --version)
            [ "$#" -ge 2 ] || fail "--version requires a value"
            version="$2"
            shift 2
            ;;
        --install-dir)
            [ "$#" -ge 2 ] || fail "--install-dir requires a path"
            install_dir="$2"
            shift 2
            ;;
        --no-link)
            no_link=1
            shift
            ;;
        --no-desktop)
            no_desktop=1
            shift
            ;;
        *)
            fail "Unknown option: $1"
            ;;
    esac
done

case "$(uname -s)-$(uname -m)" in
    Linux-aarch64) asset="calculator-rs-linux-aarch64"; os="linux" ;;
    Linux-*) asset="calculator-rs-linux-x86_64"; os="linux" ;;
    Darwin-arm64) asset="calculator-rs-macos-aarch64"; os="macos" ;;
    Darwin-*)
        asset="calculator-rs-macos-x86_64"; os="macos"
        if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = 1 ]; then
            asset="calculator-rs-macos-aarch64"
        fi
        ;;
    *) fail "Unsupported platform: $(uname -s)-$(uname -m)" ;;
esac

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

dl_tmp=""
cleanup() {
    if [ -n "$dl_tmp" ] && [ -d "$dl_tmp" ]; then
        rm -rf "$dl_tmp"
    fi
}
trap cleanup EXIT

if [ -n "$from_dir" ]; then
    [ -n "$version" ] || fail "Offline installation requires --version"
    src_dir="$(cd "$from_dir" && pwd)"
else
    dl_tmp="$(mktemp -d "${TMPDIR:-/tmp}/calculator-rs-dl-XXXXXX")"
    if [ -z "$version" ]; then
        version="$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" | sed -n 's/.*"tag_name": *"v\([^"]*\)".*/\1/p' | head -n 1)"
        [ -n "$version" ] || fail "Could not determine latest release version"
    fi
    base_url="https://github.com/$repo/releases/download/v$version"
    curl -fsSL "$base_url/SHA256SUMS" -o "$dl_tmp/SHA256SUMS" || fail "Could not download SHA256SUMS"
    curl -fsSL "$base_url/$asset" -o "$dl_tmp/$asset" || fail "Could not download $asset"
    curl -fsSL "$base_url/uninstall.sh" -o "$dl_tmp/uninstall.sh" 2>/dev/null || cp "$script_dir/uninstall.sh" "$dl_tmp/uninstall.sh" 2>/dev/null || true
    src_dir="$dl_tmp"
fi

manifest="$src_dir/SHA256SUMS"
[ -f "$manifest" ] || fail "Missing SHA256SUMS"
[ -f "$src_dir/$asset" ] || fail "Missing binary asset $asset"

if [ -d "$install_dir" ] && [ ! -f "$install_dir/install.json" ]; then
    if [ -n "$(ls -A "$install_dir" 2>/dev/null)" ]; then
        fail "Target directory is not empty and lacks a calculator-rs installation marker"
    fi
fi

expected_hash="$(tr -d '\r' < "$manifest" | awk -v name="$asset" '{
    f = $2; sub(/^\*/, "", f);
    if (f == name) { count++; h = tolower($1) }
}
END {
    if (count == 1) print h;
    else if (count > 1) print "DUP";
    else print "MISS";
}')"
[ "$expected_hash" = "DUP" ] && fail "SHA256SUMS must contain exactly one checksum entry for $asset"
[ "$expected_hash" = "MISS" ] && fail "Missing checksum for $asset"

actual_hash="$(sha256_file "$src_dir/$asset" | tr '[:upper:]' '[:lower:]')"
[ "$actual_hash" = "$expected_hash" ] || fail "SHA-256 verification failed for $asset"

mkdir -p "$install_dir/bin"
install_dir_abs="$(cd "$install_dir" && pwd -P)"
target="$install_dir_abs/bin/calculator-rs"
staged="$install_dir_abs/bin/.calculator-rs.staging.$$"
cp "$src_dir/$asset" "$staged"
chmod 755 "$staged"
probed="$("$staged" --version 2>/dev/null || true)"
if [ "$probed" != "calculator-rs $version" ]; then
    rm -f "$staged"
    fail "Executable version does not match v$version"
fi
mv -f "$staged" "$target"

if [ -f "$src_dir/uninstall.sh" ]; then
    cp "$src_dir/uninstall.sh" "$install_dir_abs/uninstall.sh"
    chmod 755 "$install_dir_abs/uninstall.sh"
elif [ -f "$script_dir/uninstall.sh" ]; then
    cp "$script_dir/uninstall.sh" "$install_dir_abs/uninstall.sh"
    chmod 755 "$install_dir_abs/uninstall.sh"
fi

created_file="$install_dir_abs/created"
touch "$created_file"
record_created() {
    if ! grep -Fqx "$1" "$created_file" 2>/dev/null; then
        printf '%s\n' "$1" >> "$created_file"
    fi
}

if [ "$no_link" = 0 ]; then
    bin_link_dir="$HOME/.local/bin"
    mkdir -p "$bin_link_dir"
    link_path="$bin_link_dir/calculator-rs"
    if [ -L "$link_path" ]; then
        existing="$(readlink "$link_path" || true)"
        if [ "$existing" = "$target" ] || [ "$(cd "$(dirname "$existing")" 2>/dev/null && pwd -P)/$(basename "$existing")" = "$target" ]; then
            ln -sf "$target" "$link_path"
            record_created "$link_path"
        fi
    elif [ ! -e "$link_path" ]; then
        ln -s "$target" "$link_path"
        record_created "$link_path"
    fi
fi

if [ "$no_desktop" = 0 ]; then
    if [ "$os" = "linux" ]; then
        apps_dir="$HOME/.local/share/applications"
        icon_dir="$HOME/.local/share/icons/hicolor/64x64/apps"
        mkdir -p "$apps_dir" "$icon_dir"
        desktop_path="$apps_dir/calculator-rs.desktop"
        icon_path="$icon_dir/calculator-rs.png"
        cat > "$desktop_path" <<EOF
[Desktop Entry]
Type=Application
Name=calculator-rs
Comment=Thoughtful offline desktop calculator
Exec=$target %U
Icon=calculator-rs
Categories=Utility;Calculator;
Terminal=false
EOF
        if [ -s "$src_dir/calculator-rs.png" ]; then
            cp "$src_dir/calculator-rs.png" "$icon_path"
        elif [ -s "$script_dir/assets/calculator-rs.png" ]; then
            cp "$script_dir/assets/calculator-rs.png" "$icon_path"
        else
            printf '\211PNG\r\n\032\n\000\000\000\rIHDR\000\000\000\001\000\000\000\001\010\006\000\000\000\037\025\304\211\000\000\000\nIDATx\234c\000\001\000\000\005\000\001\r\n-\264\000\000\000\000IEND\256B`\202' > "$icon_path"
        fi
        record_created "$desktop_path"
        record_created "$icon_path"
    else
        app_bundle="$HOME/Applications/calculator-rs.app"
        mkdir -p "$app_bundle/Contents/MacOS" "$app_bundle/Contents/Resources"
        quoted_target="$(printf '%s' "$target" | sed "s/'/'\\\\''/g")"
        cat > "$app_bundle/Contents/MacOS/calculator-rs" <<EOF
#!/bin/sh
exec '$quoted_target' "\$@"
EOF
        chmod 755 "$app_bundle/Contents/MacOS/calculator-rs"
        cat > "$app_bundle/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>calculator-rs</string>
<key>CFBundleIdentifier</key><string>local.calculator-rs.desktop</string>
<key>CFBundleExecutable</key><string>calculator-rs</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF
        record_created "$app_bundle"
    fi
fi

printf '{\n  "product": "calculator-rs",\n  "version": "%s",\n  "installDir": "%s"\n}\n' "$version" "$install_dir_abs" > "$install_dir_abs/install.json"
printf 'Installed calculator-rs v%s to %s\n' "$version" "$install_dir_abs"
