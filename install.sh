#!/bin/sh
# Installs (or with --uninstall removes) Señalero, its launcher, its icons and
# the .senalero file type.
# PREFIX defaults to ~/.local; packagers can set DESTDIR. Build first:
#   cargo build --release
set -eu

cd "$(dirname "$0")"
PREFIX="${PREFIX:-$HOME/.local}"
DESTDIR="${DESTDIR:-}"
ID=io.github.tooclassyforthisworld.Senalero
BIN="$DESTDIR$PREFIX/bin/senalero"
DESKTOP="$DESTDIR$PREFIX/share/applications/$ID.desktop"
ICONS="$DESTDIR$PREFIX/share/icons/hicolor"
SOURCE_ICONS=data/icons/hicolor
MIME="$DESTDIR$PREFIX/share/mime/packages/$ID.xml"

refresh_caches() {
    # Only for a live install: packages do this in their own hooks.
    [ -z "$DESTDIR" ] || return 0
    if command -v update-mime-database >/dev/null 2>&1; then
        update-mime-database "$PREFIX/share/mime" || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$PREFIX/share/applications" || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f "$PREFIX/share/icons/hicolor" || true
    fi
}

if [ "${1:-}" = --uninstall ]; then
    rm -f "$BIN" "$DESKTOP" "$MIME" \
        "$ICONS/scalable/apps/$ID.svg" "$ICONS/symbolic/apps/$ID-symbolic.svg"
    refresh_caches
    exit 0
fi

if [ ! -x target/release/senalero ]; then
    echo "target/release/senalero not found: run 'cargo build --release' first." >&2
    exit 1
fi

install -Dm755 target/release/senalero "$BIN"
install -Dm644 "$SOURCE_ICONS/scalable/apps/$ID.svg" "$ICONS/scalable/apps/$ID.svg"
install -Dm644 "$SOURCE_ICONS/symbolic/apps/$ID-symbolic.svg" "$ICONS/symbolic/apps/$ID-symbolic.svg"
install -Dm644 "data/$ID.desktop" "$DESKTOP"
install -Dm644 "data/$ID.mime.xml" "$MIME"
# Use the full path: the desktop session may not have $PREFIX/bin in PATH.
sed -i "s|^Exec=senalero|Exec=\"$PREFIX/bin/senalero\"|; s|^TryExec=senalero|TryExec=$PREFIX/bin/senalero|" "$DESKTOP"
refresh_caches
echo "Installed in $PREFIX"
