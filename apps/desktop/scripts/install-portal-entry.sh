#!/bin/sh
# Give the desktop portal an application identity for an unbundled local build.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
binary="$root/src-tauri/target/release/parasoc"
if [ ! -x "$binary" ]; then
    echo "Build the Tauri release binary before installing the desktop entry." >&2
    exit 1
fi

dir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$dir"
# The Tauri identifier itself ends in .desktop. The file extension follows it.
entry="$dir/dev.parasoc.desktop.desktop"
set -C
cat > "$entry" <<END
[Desktop Entry]
Type=Application
Name=Parasoc
NoDisplay=true
Exec="$binary"
END
echo "Installed $entry"
