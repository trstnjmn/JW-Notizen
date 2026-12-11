#!/bin/sh
# Baut die Android-APK aus derselben Rust/egui-App (arm64, NativeActivity).
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
APP=$(cd "$HERE/.." && pwd)
SDK=/home/torsten/Android/Sdk
BT=$SDK/build-tools/36.0.0
PLATFORM=$SDK/platforms/android-36/android.jar
OUT=$APP/Theokratische-Notizen.apk
WORK=$APP/android/build
LIB=$APP/target/aarch64-linux-android/release/libtheokratische_notizen.so

cargo build --offline --target aarch64-linux-android --lib --release --manifest-path "$APP/Cargo.toml"
rm -rf "$WORK"
mkdir -p "$WORK/lib/arm64-v8a"
cp "$LIB" "$WORK/lib/arm64-v8a/"
$BT/aapt2 link -o "$WORK/base.apk" -I "$PLATFORM" --manifest "$HERE/AndroidManifest.xml" --auto-add-overlay
(cd "$WORK" && zip -q -r base.apk lib)
$BT/zipalign -f 4 "$WORK/base.apk" "$WORK/aligned.apk"
if [ ! -f "$HERE/debug.keystore" ]; then
  keytool -genkeypair -keystore "$HERE/debug.keystore" -storepass android -keypass android \
    -alias androiddebugkey -dname "CN=Android Debug,O=Android,C=US" -validity 10000 -keyalg RSA -keysize 2048 >/dev/null 2>&1
fi
$BT/apksigner sign --ks "$HERE/debug.keystore" --ks-pass pass:android --key-pass pass:android \
  --out "$OUT" "$WORK/aligned.apk"
$BT/apksigner verify "$OUT"
echo "APK fertig: $OUT"
