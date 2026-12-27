#!/bin/sh
# Makes the Linux installer for Fedora, Red Hat, openSUSE and their relatives: an .rpm, from the
# .tar.gz package that scripts/build-cross.sh made. It installs the same files as the .deb:
# /opt/texora, `texora` on the PATH, a menu entry and an icon.
#
# Needs rpmbuild, so it runs on Linux: on GitHub, and on a Mac inside a Fedora container
# (scripts/release.sh does that with Docker).
# Usage: sh scripts/make-rpm.sh linux-x64|linux-arm64
set -eu
cd "$(dirname "$0")/.."
KIND=$1
case "$KIND" in
  linux-x64) ARCH=x86_64 ;;
  linux-arm64) ARCH=aarch64 ;;
  *) echo "Unknown kind: $KIND" >&2; exit 2 ;;
esac
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
OUT="dist/$VERSION"
PKG="TeXora-$VERSION-$KIND"
[ -f "$OUT/$PKG.tar.gz" ] || { echo "$OUT/$PKG.tar.gz is missing; run scripts/build-cross.sh $KIND first" >&2; exit 1; }
command -v rpmbuild >/dev/null || { echo "rpmbuild is not installed" >&2; exit 1; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
tar -xzf "$OUT/$PKG.tar.gz" -C "$WORK"
SRC="$WORK/$PKG"
for need in TeXora libpdfium.so TeXora.png; do
  [ -f "$SRC/$need" ] || { echo "$PKG.tar.gz has no $need" >&2; exit 1; }
done
# No hidden macOS "._" files, and the package's own menu entry is replaced by the one below.
find "$SRC" -name '._*' -delete
rm -f "$SRC"/*.desktop
cp LICENSE "$WORK/copyright"

cat > "$WORK/texora.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=TeXora
GenericName=Presentation presenter
Comment=Present PDF and LaTeX Beamer slides
Exec=/opt/texora/TeXora %f
Icon=texora
Terminal=false
Categories=Office;Presentation;Education;
MimeType=application/pdf;text/x-tex;
EOF

# The program is already built (and stripped), so rpmbuild only packs it: no debug package, no
# stripping, and no dependencies guessed from the files. Those are written out instead, by library
# name rather than package name, so they hold on Fedora and openSUSE alike.
cat > "$WORK/texora.spec" <<EOF
%global debug_package %{nil}
%global source_date_epoch_from_changelog 0
%global __os_install_post %{nil}
Name:           texora
Version:        $VERSION
Release:        1
Summary:        Present PDF and LaTeX Beamer slides
License:        PolyForm-Noncommercial-1.0.0
URL:            https://github.com/khalidt/TeXora
AutoReqProv:    no
Requires:       libc.so.6(GLIBC_2.31)(64bit)
Requires:       libxcb.so.1()(64bit)
Recommends:     libGL.so.1()(64bit)
Recommends:     libxkbcommon.so.0()(64bit)
Recommends:     xdg-desktop-portal
Suggests:       texlive-beamer

%description
TeXora shows your notes, the current and next slide and the time, while the
audience sees only the slide. It compiles LaTeX Beamer source and rebuilds the
slides each time the file is saved.

%install
mkdir -p %{buildroot}/opt/texora %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/pixmaps %{buildroot}/usr/share/doc/texora
cp -a "$SRC"/. %{buildroot}/opt/texora/
chmod 755 %{buildroot}/opt/texora/TeXora
ln -s ../../opt/texora/TeXora %{buildroot}/usr/bin/texora
install -m 644 "$WORK/texora.desktop" %{buildroot}/usr/share/applications/texora.desktop
install -m 644 "$SRC/TeXora.png" %{buildroot}/usr/share/pixmaps/texora.png
install -m 644 "$WORK/copyright" %{buildroot}/usr/share/doc/texora/copyright

%files
/opt/texora
/usr/bin/texora
/usr/share/applications/texora.desktop
/usr/share/pixmaps/texora.png
/usr/share/doc/texora
EOF

rpmbuild -bb --quiet --target "$ARCH" \
  --define "_topdir $WORK/rpm" --define "_rpmdir $WORK/out" --define "_build_name_fmt %%{NAME}.rpm" \
  "$WORK/texora.spec"
# Named like the other downloads (TeXora-1.10.0-linux-x64.rpm); the package inside is "texora", so
# `sudo dnf remove texora` removes it.
cp "$WORK/out/texora.rpm" "$OUT/$PKG.rpm"
echo "Installer: $PKG.rpm ($(( $(wc -c < "$OUT/$PKG.rpm") / 1024 )) KB)"
echo "Installer: $PKG.rpm made" >> "$OUT/$PKG.validation.txt"
