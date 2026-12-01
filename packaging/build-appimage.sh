#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

cargo build --release

tool="packaging/tools/appimagetool-x86_64.AppImage"
if ! command -v appimagetool >/dev/null 2>&1 && [ ! -x "$tool" ]; then
    mkdir -p packaging/tools
    curl --fail --location --retry 3 -o "$tool" \
        https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
    chmod +x "$tool"
fi

appdir="dist/Joukaa.AppDir"
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/icons/hicolor/256x256/apps"

install -m755 target/release/joukaa "$appdir/usr/bin/joukaa"
install -m644 assets/joukaa.png "$appdir/joukaa.png"
install -m644 assets/joukaa.png "$appdir/usr/share/icons/hicolor/256x256/apps/joukaa.png"
install -m644 packaging/joukaa.desktop "$appdir/joukaa.desktop"
install -m755 packaging/AppRun "$appdir/AppRun"

if command -v appimagetool >/dev/null 2>&1; then
    ARCH=x86_64 appimagetool "$appdir" dist/Joukaa-x86_64.AppImage
else
    # --appimage-extract-and-run works without FUSE.
    ARCH=x86_64 "$tool" --appimage-extract-and-run \
        "$appdir" dist/Joukaa-x86_64.AppImage
fi

echo "dist/Joukaa-x86_64.AppImage"
