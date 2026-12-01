#!/bin/sh
# Install Edit Atari for the current user: the program in ~/.local/bin,
# its icon, and a menu entry. Run from the unpacked folder.
set -e
cd "$(dirname "$0")"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
mkdir -p "$HOME/.local/bin" "$data/applications"
# Up to version 1.5.0 the program was called atari_editor: remove what that install left behind.
rm -f "$HOME/.local/bin/atari_editor" "$data/applications/atari_editor.desktop"
rm -rf "$data/atari_editor"
for size in 16 32 48 64 128 256 512; do
    rm -f "$data/icons/hicolor/${size}x${size}/apps/atari_editor.png"
done
install -m 755 edit-atari "$HOME/.local/bin/edit-atari"
# Atari fonts for View > Fonts.
mkdir -p "$data/edit-atari/fonts"
cp fonts/FNT/* "$data/edit-atari/fonts/"
# The sample files, for Help > Copy Samples.
mkdir -p "$data/edit-atari/samples"
cp samples/* "$data/edit-atari/samples/"
for size in 16 32 48 64 128 256 512; do
    dir="$data/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dir"
    install -m 644 "icons/edit-atari-$size.png" "$dir/edit-atari.png"
done
sed "s|^Exec=edit-atari|Exec=$HOME/.local/bin/edit-atari|" edit-atari.desktop \
    > "$data/applications/edit-atari.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$data/icons/hicolor" 2>/dev/null || true
echo "Installed. Edit Atari is in your applications menu;"
echo "the program is $HOME/.local/bin/edit-atari."
