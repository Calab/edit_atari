#!/bin/sh
# Build the .deb package. Run from the repository root:
#   packaging/linux/build-deb.sh VERSION PROGRAM OUTPUT.deb HOMEPAGE
# PROGRAM is the built edit-atari binary.
set -e
version=$1 program=$2 out=$3 homepage=$4
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -D -m 755 "$program" "$root/usr/bin/edit-atari"
install -D -m 644 packaging/linux/edit-atari.desktop \
    "$root/usr/share/applications/edit-atari.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/edit-atari-$size.png" \
        "$root/usr/share/icons/hicolor/${size}x${size}/apps/edit-atari.png"
done
# Atari fonts for View > Fonts (the program looks in /usr/share/edit-atari/fonts).
for f in assets/fonts/FNT/*.FNT; do
    install -D -m 644 "$f" "$root/usr/share/edit-atari/fonts/$(basename "$f")"
done
# The EightBit Atari font, for other programs.
install -D -m 644 "assets/fonts/atari/EightBit Atari-Regular.ttf" \
    "$root/usr/share/fonts/truetype/edit-atari/EightBit Atari-Regular.ttf"
# Example files (Help > Copy Samples copies them somewhere the user can
# reach; the program looks in /usr/share/edit-atari/samples).
for f in samples/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-atari/samples/$(basename "$f")"
done
doc="$root/usr/share/doc/edit-atari"
install -D -m 644 LICENSE "$doc/copyright"
install -m 644 README.md apps/edit-atari/THIRD_PARTY.txt "$doc/"
install -m 644 "assets/fonts/atari/OFL.txt" "$doc/EightBit Atari OFL.txt"
install -m 644 "assets/fonts/atari/Atari font license.txt" "$doc/"

size=$(du -sk "$root" | cut -f1)
mkdir "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<EOF
Package: edit-atari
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
command -v fc-cache >/dev/null && fc-cache -f /usr/share/fonts/truetype/edit-atari 2>/dev/null || true
exit 0
EOF
    chmod 755 "$root/DEBIAN/$script"
done
dpkg-deb --root-owner-group --build "$root" "$out"
