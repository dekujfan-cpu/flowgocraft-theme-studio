#!/usr/bin/env bash
# Build a Debian package for the current machine (x86_64).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
NAME="flowgocraft-theme-studio"
ARCH="amd64"
BIN="$ROOT/target/release/$NAME"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

if [[ ! -x "$BIN" ]]; then
  echo "Binario di release assente: compilo..."
  cargo build --release
fi

mkdir -p \
  "$STAGE/DEBIAN" \
  "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps" \
  "$STAGE/usr/share/doc/$NAME"

install -m 0755 "$BIN" "$STAGE/usr/bin/$NAME"
strip --strip-unneeded "$STAGE/usr/bin/$NAME"
install -m 0644 "$ROOT/packaging/linux/$NAME.desktop" \
  "$STAGE/usr/share/applications/$NAME.desktop"
install -m 0644 "$ROOT/assets/icon.png" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps/$NAME.png"

cat > "$STAGE/usr/share/doc/$NAME/copyright" << EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: $NAME

Files: *
Copyright: 2026 FlowgoCraft Theme Studio contributors
License: LicenseRef-unspecified
 The author has not chosen a license yet. See the repository README.
EOF

INSTALLED_SIZE="$(du -sk "$STAGE" | cut -f1)"

cat > "$STAGE/DEBIAN/control" << EOF
Package: $NAME
Version: $VERSION
Section: education
Priority: optional
Architecture: $ARCH
Maintainer: FlowgoCraft Theme Studio <flowgocraft-theme-studio@users.noreply.github.com>
Installed-Size: $INSTALLED_SIZE
Depends: libc6 (>= 2.31), libgcc-s1 (>= 4.2), libgl1, libegl1, libx11-6, libxcb1, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1
Recommends: xdg-desktop-portal
Description: Editor grafico di temi .fclr per FlowgoCraft
 FlowgoCraft Theme Studio serve a creare, importare ed esportare
 combinazioni di colori Flowgorithm (.fclr), con anteprima dal vivo
 dei blocchi del diagramma di flusso.
EOF

mkdir -p "$ROOT/dist"
OUT="$ROOT/dist/${NAME}_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
echo "Creato: $OUT"
dpkg-deb --info "$OUT"
