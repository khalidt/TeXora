#!/bin/sh
# Makes the portable Linux download: an AppImage, one file that runs on most distributions without
# installing anything (make it executable, then open it). Made from the .tar.gz package that
# scripts/build-cross.sh made.
#
# An AppImage is the AppImage project's small start-up program (the "type 2 runtime") followed by a
# SquashFS image of the files. The runtime is fetched from a fixed release and its checksum is checked,
# so the download can never change under us. Needs mksquashfs, so it runs on Linux: on GitHub, and on
# a Mac inside a Linux container (scripts/release.sh does that with Docker).
# Usage: sh scripts/make-appimage.sh linux-x64|linux-arm64
set -eu
cd "$(dirname "$0")/.."
KIND=$1
RUNTIME_RELEASE=20251108
case "$KIND" in
  linux-x64) ARCH=x86_64; SUM=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d ;;
  linux-arm64) ARCH=aarch64; SUM=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 ;;
  *) echo "Unknown kind: $KIND" >&2; exit 2 ;;
esac
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
OUT="dist/$VERSION"
PKG="TeXora-$VERSION-$KIND"
[ -f "$OUT/$PKG.tar.gz" ] || { echo "$OUT/$PKG.tar.gz is missing; run scripts/build-cross.sh $KIND first" >&2; exit 1; }
command -v mksquashfs >/dev/null || { echo "mksquashfs is not installed (package squashfs-tools)" >&2; exit 1; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
RUNTIME="$WORK/runtime-$ARCH"
curl -fsSL -o "$RUNTIME" "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME_RELEASE/runtime-$ARCH"
echo "$SUM  $RUNTIME" | sha256sum -c - >/dev/null || { echo "The AppImage runtime's checksum does not match; not using it" >&2; exit 1; }

# The files go together into usr/lib/texora: TeXora looks for its PDF engine beside itself.
APP="$WORK/TeXora.AppDir"
mkdir -p "$APP/usr/lib/texora"
tar -xzf "$OUT/$PKG.tar.gz" -C "$WORK"
cp -a "$WORK/$PKG"/. "$APP/usr/lib/texora/"
find "$APP" -name '._*' -delete
rm -f "$APP/usr/lib/texora"/*.desktop
for need in TeXora libpdfium.so TeXora.png; do
  [ -f "$APP/usr/lib/texora/$need" ] || { echo "$PKG.tar.gz has no $need" >&2; exit 1; }
done
chmod 755 "$APP/usr/lib/texora/TeXora"

cat > "$APP/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/lib/texora/TeXora" "$@"
EOF
chmod 755 "$APP/AppRun"
cat > "$APP/texora.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=TeXora
GenericName=Presentation presenter
Comment=Present PDF and LaTeX Beamer slides
Exec=TeXora %f
Icon=texora
Terminal=false
Categories=Office;Presentation;Education;
MimeType=application/pdf;text/x-tex;
EOF
cp "$APP/usr/lib/texora/TeXora.png" "$APP/texora.png"
ln -s texora.png "$APP/.DirIcon"

mksquashfs "$APP" "$WORK/files.squashfs" -root-owned -noappend -comp zstd -quiet >/dev/null
cat "$RUNTIME" "$WORK/files.squashfs" > "$OUT/$PKG.AppImage"
chmod 755 "$OUT/$PKG.AppImage"
echo "Portable: $PKG.AppImage ($(( $(wc -c < "$OUT/$PKG.AppImage") / 1024 )) KB)"
echo "Portable: $PKG.AppImage made (AppImage runtime $RUNTIME_RELEASE)" >> "$OUT/$PKG.validation.txt"
