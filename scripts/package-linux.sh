#!/usr/bin/env bash
# Empaqueta el binario Linux en .tar.gz y .deb y genera SHA256SUMS.
#
# Uso (dentro de Linux, con el binario ya compilado):
#   ./scripts/package-linux.sh /ruta/a/target/release/onvif-viewer [version] [salida]
#
# Ejemplo:
#   ./scripts/package-linux.sh ~/onvif-visor-build/target/release/onvif-viewer 0.1.0 entregables
set -euo pipefail

BIN=${1:-}
VERSION=${2:-0.1.0}
OUT=${3:-entregables}

if [ -z "$BIN" ] || [ ! -x "$BIN" ]; then
    echo "Uso: $0 <ruta-al-binario> [version] [salida]" >&2
    exit 2
fi

ROOT=$(cd "$(dirname "$0")/.." && pwd)
ARCH=$(uname -m)
case "$ARCH" in
    x86_64|amd64) DEB_ARCH=amd64 ;;
    aarch64|arm64) DEB_ARCH=arm64 ;;
    *) DEB_ARCH=$ARCH ;;
esac

DESKTOP="$ROOT/packaging/linux/onvif-viewer.desktop"
LEEME="$ROOT/entregables/LEEME-linux.md"
for f in "$DESKTOP" "$LEEME"; do
    [ -f "$f" ] || { echo "Falta $f" >&2; exit 2; }
done

mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

PKG="onvif-viewer-linux-$ARCH"
TARBALL="$OUT/$PKG.tar.gz"
DEB="$OUT/onvif-viewer_${VERSION}_${DEB_ARCH}.deb"

# --- tar.gz ---------------------------------------------------------------
mkdir -p "$STAGE/$PKG"
install -m755 "$BIN" "$STAGE/$PKG/onvif-viewer"
install -m644 "$DESKTOP" "$STAGE/$PKG/onvif-viewer.desktop"
install -m644 "$LEEME" "$STAGE/$PKG/LEEME-linux.md"
tar -C "$STAGE" -czf "$TARBALL" "$PKG"

# --- .deb -----------------------------------------------------------------
DEBROOT="$STAGE/deb"
mkdir -p "$DEBROOT/DEBIAN" \
         "$DEBROOT/usr/bin" \
         "$DEBROOT/usr/share/applications" \
         "$DEBROOT/usr/share/doc/onvif-viewer"

install -m755 "$BIN" "$DEBROOT/usr/bin/onvif-viewer"
install -m644 "$DESKTOP" "$DEBROOT/usr/share/applications/onvif-viewer.desktop"
install -m644 "$LEEME" "$DEBROOT/usr/share/doc/onvif-viewer/LEEME-linux.md"

INSTALLED_SIZE=$(du -sk "$DEBROOT" | cut -f1)
cat > "$DEBROOT/DEBIAN/control" <<EOF
Package: onvif-viewer
Version: $VERSION
Section: video
Priority: optional
Architecture: $DEB_ARCH
Maintainer: publidmlan <publidmlan@gmail.com>
Installed-Size: $INSTALLED_SIZE
Depends: libc6 (>= 2.36), libgcc-s1, libgtk-3-0, libwebkit2gtk-4.1-0, libxdo3
Recommends: ffmpeg
Description: Visor de camaras IP ONVIF
 Visor de camaras IP ONVIF escrito en Rust con Dioxus: video RTSP,
 PTZ, audio en tiempo real y pantalla completa.
EOF

dpkg-deb --root-owner-group --build "$DEBROOT" "$DEB" >/dev/null

# --- hashes ---------------------------------------------------------------
(
    cd "$OUT"
    sha256sum "$(basename "$TARBALL")" "$(basename "$DEB")" > SHA256SUMS-linux.txt
)

echo "Generado:"
ls -lh "$TARBALL" "$DEB" "$OUT/SHA256SUMS-linux.txt"
