#!/bin/sh
# Build the .rpm package. Run from the repository root:
#   packaging/linux/build-rpm.sh VERSION PROGRAM OUTPUT.rpm HOMEPAGE
# PROGRAM is the built edit-atari binary. Needs rpmbuild (package "rpm").
# The files and their places are the same as in build-deb.sh.
set -e
version=$1 program=$2 out=$3 homepage=$4
repo=$(pwd)
case $program in /*) ;; *) program=$repo/$program ;; esac
case $out in /*) ;; *) out=$repo/$out ;; esac
top=$(mktemp -d)
trap 'rm -rf "$top"' EXIT
root="$top/root"
mkdir -p "$top/SPECS" "$root"

install -D -m 755 "$program" "$root/usr/bin/edit-atari"
install -D -m 644 packaging/linux/edit-atari.desktop \
    "$root/usr/share/applications/edit-atari.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/edit-atari-$size.png" \
        "$root/usr/share/icons/hicolor/${size}x${size}/apps/edit-atari.png"
done
for f in assets/fonts/FNT/*.FNT; do
    install -D -m 644 "$f" "$root/usr/share/edit-atari/fonts/$(basename "$f")"
done
install -D -m 644 "assets/fonts/atari/EightBit Atari-Regular.ttf" \
    "$root/usr/share/fonts/truetype/edit-atari/EightBit Atari-Regular.ttf"
for f in samples/*; do
    install -D -m 644 "$f" "$root/usr/share/edit-atari/samples/$(basename "$f")"
done
doc="$root/usr/share/doc/edit-atari"
install -D -m 644 LICENSE "$doc/copyright"
install -m 644 README.md apps/edit-atari/THIRD_PARTY.txt "$doc/"
install -m 644 "assets/fonts/atari/OFL.txt" "$doc/EightBit Atari OFL.txt"
install -m 644 "assets/fonts/atari/Atari font license.txt" "$doc/"

cat > "$top/SPECS/edit-atari.spec" <<SPEC
# Nothing to strip or debug-package: the binary is already built.
%global debug_package %{nil}
%global __os_install_post %{nil}

Name:           edit-atari
Version:        $version
Release:        1
Summary:        Text editor for Atari 8-bit ATASCII files
License:        GPL-3.0-or-later
URL:            $homepage
BuildArch:      x86_64
# The binary is built beforehand (on Ubuntu 22.04, glibc 2.35).
Requires:       glibc >= 2.35
AutoReqProv:    no

%description
Edit Atari edits Atari 8-bit text and tokenized program files (Atari
BASIC, BASIC XL/XE, Turbo-BASIC XL, MAC/65 and others), and reads and
writes files inside ATR and XFD disk images.

%prep
%build
%install
cp -a "$root"/. %{buildroot}/

%post
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || true
command -v fc-cache >/dev/null && fc-cache -f /usr/share/fonts/truetype/edit-atari 2>/dev/null || true

%postun
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || true
command -v fc-cache >/dev/null && fc-cache -f /usr/share/fonts/truetype/edit-atari 2>/dev/null || true

%files
/usr/bin/edit-atari
/usr/share/applications/edit-atari.desktop
/usr/share/icons/hicolor/*/apps/edit-atari.png
/usr/share/edit-atari
/usr/share/fonts/truetype/edit-atari
/usr/share/doc/edit-atari
SPEC

rpmbuild -bb --quiet --define "_topdir $top" --define "_rpmdir $top/out" \
    "$top/SPECS/edit-atari.spec"
cp "$top"/out/*/*.rpm "$out"
