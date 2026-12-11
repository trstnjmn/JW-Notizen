#!/bin/sh
# Packt dieselbe Rust/egui-App als Linux-AppImage.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
APP=$(cd "$HERE/.." && pwd)
OUT="$APP/Theokratische-Notizen-x86_64.AppImage"
DIR="$HERE/AppDir"
RUNTIME=/tmp/opencode/appimage-runtime

cargo build --offline --release --manifest-path "$APP/Cargo.toml"
if [ ! -f "$RUNTIME" ]; then
  # Laufzeitteil aus einem vorhandenen Typ-2-AppImage übernehmen.
  python3 - "$RUNTIME" <<'PY'
import sys, subprocess
src = '/home/torsten/Applications/craft-anything-0.7.0-linux-x86_64.AppImage'
i = int(subprocess.check_output([src, '--appimage-offset']).decode().strip())
assert i > 0
b = open(src,'rb').read()
assert b[i:i+4] == b'hsqs'
open(sys.argv[1],'wb').write(b[:i])
PY
fi
rm -rf "$DIR" "$HERE/Theokratische-Notizen.squashfs"
mkdir -p "$DIR/usr/bin" "$DIR/usr/share/icons/hicolor/256x256/apps"
cp "$APP/target/release/theokratische-notizen" "$DIR/usr/bin/"
cp "$HERE/icon.png" "$DIR/usr/share/icons/hicolor/256x256/apps/theokratische-notizen.png"
cp "$HERE/icon.png" "$DIR/theokratische-notizen.png"
cp "$HERE/theokratische-notizen.desktop" "$DIR/"
cat > "$DIR/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/theokratische-notizen" "$@"
EOF
chmod +x "$DIR/AppRun" "$DIR/usr/bin/theokratische-notizen"
mksquashfs "$DIR" "$HERE/Theokratische-Notizen.squashfs" -root-owned -noappend -comp gzip -all-root -quiet
cat "$RUNTIME" "$HERE/Theokratische-Notizen.squashfs" > "$OUT"
chmod +x "$OUT"
echo "AppImage fertig: $OUT"
