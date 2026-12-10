#!/usr/bin/env bash
# 웹뷰 개발판 셸 APK(docs/decisions/0376)를 Gradle 없이 묶는다: aapt2(자원·매니페스트) → javac → d8 → zipalign → apksigner.
# 자바 파일 하나·아이콘뿐이라 Gradle·AndroidX를 들이지 않는다. CI(build-android-web.yml)의 러너에는 SDK가 미리 깔려 있다.
#
#   tools/android/webview_apk.sh [나갈 APK]          기본 target/android-web/nail-dev-web.apk
#
# 환경 변수
#   ANDROID_HOME   SDK(build-tools·platforms;android-36). 없으면 ANDROID_SDK_ROOT.
#   KEYSTORE       서명 키(기본 ~/.android/debug.keystore — 네이티브 개발판과 같은 키), KEYSTORE_PASS(기본 android).
#   NAIL_WEB_URL   띄울 주소(기본은 MainActivity.URL — 개발판 웹 dev 별칭). 다른 미리 보기를 띄워 볼 때.
#   VERSION_CODE   (기본 git 커밋 수 — 새 빌드가 옛 빌드 위에 깔리게 늘 는다), VERSION_NAME(기본 web-<짧은 SHA>).
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT_APK=${1:-$ROOT/target/android-web/nail-dev-web.apk}
SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}
[ -n "$SDK" ] || { echo "ANDROID_HOME이 없다" >&2; exit 1; }
BT=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
PLATFORM=$SDK/platforms/android-36/android.jar
[ -f "$PLATFORM" ] || { echo "platforms;android-36이 없다: $PLATFORM" >&2; exit 1; }
KEYSTORE=${KEYSTORE:-$HOME/.android/debug.keystore}
KEYSTORE_PASS=${KEYSTORE_PASS:-android}
VERSION_CODE=${VERSION_CODE:-$(git -C "$ROOT" rev-list --count HEAD 2>/dev/null || echo 1)}
VERSION_NAME=${VERSION_NAME:-web-$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo local)}

WORK=$ROOT/target/android-web/work
rm -rf "$WORK"
mkdir -p "$WORK/src" "$WORK/classes" "$WORK/dex" "$(dirname "$OUT_APK")"

# 1) 자원: 네이티브 판의 아이콘(android/res — tools/icons/make_icons.py)을 그대로 쓴다.
"$BT/aapt2" compile --dir "$ROOT/android/res" -o "$WORK/res.zip"
"$BT/aapt2" link -o "$WORK/base.apk" -I "$PLATFORM" \
  --manifest "$ROOT/android-web/AndroidManifest.xml" \
  --min-sdk-version 26 --target-sdk-version 36 \
  --version-code "$VERSION_CODE" --version-name "$VERSION_NAME" \
  "$WORK/res.zip"

# 2) 코드: 주소를 바꿀 때만 사본을 고친다.
cp -r "$ROOT/android-web/src/." "$WORK/src/"
if [ -n "${NAIL_WEB_URL:-}" ]; then
  sed -i "s|static final String URL = \".*\";|static final String URL = \"$NAIL_WEB_URL\";|" \
    "$WORK/src/io/github/aimenjoe/dev/nailweb/MainActivity.java"
fi
# shellcheck disable=SC2046
javac -nowarn -Xlint:-options -source 8 -target 8 -bootclasspath "$PLATFORM" -encoding UTF-8 \
  -d "$WORK/classes" $(find "$WORK/src" -name '*.java')
(cd "$WORK/classes" && jar cf "$WORK/classes.jar" .)
"$BT/d8" --release --min-api 26 --lib "$PLATFORM" --output "$WORK/dex" "$WORK/classes.jar"

# 3) 묶고 맞추고 서명한다.
cp "$WORK/base.apk" "$WORK/unsigned.apk"
(cd "$WORK/dex" && zip -q -j "$WORK/unsigned.apk" classes.dex)
"$BT/zipalign" -f -p 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "pass:$KEYSTORE_PASS" --out "$OUT_APK" "$WORK/aligned.apk"
"$BT/apksigner" verify "$OUT_APK"
echo "$OUT_APK ($VERSION_NAME, code $VERSION_CODE)"
