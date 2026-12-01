#!/bin/sh
# Build the .deb package. Run from the repository root:
#   packaging/linux/build-deb.sh VERSION PROGRAM OUTPUT.deb HOMEPAGE
# PROGRAM is the built atari_editor binary.
set -e
version=$1 program=$2 out=$3 homepage=$4
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -D -m 755 "$program" "$root/usr/bin/atari_editor"
install -D -m 644 packaging/linux/atari_editor.desktop \
    "$root/usr/share/applications/atari_editor.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/atari_editor-$size.png" \
        "$root/usr/share/icons/hicolor/${size}x${size}/apps/atari_editor.png"
done
# Atari fonts for View > Fonts (the program looks in /usr/share/atari_editor/fonts).
for f in assets/fonts/FNT/*.FNT; do
    install -D -m 644 "$f" "$root/usr/share/atari_editor/fonts/$(basename "$f")"
done
# The EightBit Atari font, for other programs.
install -D -m 644 "assets/fonts/atari/EightBit Atari-Regular.ttf" \
    "$root/usr/share/fonts/truetype/atari_editor/EightBit Atari-Regular.ttf"
doc="$root/usr/share/doc/atari_editor"
install -D -m 644 LICENSE "$doc/copyright"
install -m 644 README.md apps/atari_editor/THIRD_PARTY.txt "$doc/"
install -m 644 "assets/fonts/atari/OFL.txt" "$doc/EightBit Atari OFL.txt"
install -m 644 "assets/fonts/atari/Atari font license.txt" "$doc/"

size=$(du -sk "$root" | cut -f1)
mkdir "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<EOF
Package: atari-editor
Version: $version
Section: editors
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.35)
Installed-Size: $size
Maintainer: Steve Norton <apps@csd.ca>
Homepage: $homepage
Description: Text editor for Atari 8-bit ATASCII files
 Edit Atari edits Atari 8-bit text and tokenized program files (Atari
 BASIC, BASIC XL/XE, Turbo-BASIC XL, MAC/65 and others), and reads and
 writes files inside ATR and XFD disk images.
EOF
# Refresh the menu and icon caches after installing or removing.
for script in postinst postrm; do
    cat > "$root/DEBIAN/$script" <<'EOF'
#!/bin/sh
set -e
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || true
command -v fc-cache >/dev/null && fc-cache -f /usr/share/fonts/truetype/atari_editor 2>/dev/null || true
exit 0
EOF
    chmod 755 "$root/DEBIAN/$script"
done
dpkg-deb --root-owner-group --build "$root" "$out"
