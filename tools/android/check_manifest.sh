#!/usr/bin/env bash
# 묶인 APK의 매니페스트가 "켜 둔 채 기기 설정이 바뀌어도 액티비티를 다시 만들지 않는다"를 지키는지 본다(docs/decisions/0497).
# 네이티브 판(build-android.yml)과 웹뷰 셸(build-android-web.yml)이 같이 쓴다.
#
#   bash tools/android/check_manifest.sh <apk> [aapt2]
#
# 보는 것
# - android:configChanges에 아래 설정이 다 들어 있나. 하나라도 빠지면 그 설정이 바뀔 때 액티비티가 다시 만들어진다
#   (네이티브: miniquad가 두 번 시작하지 못해 꺼진다 · 웹뷰: 게임을 다시 받는다).
# - android:launchMode가 singleTask인가(런처 말고 다른 길로 또 띄워도 액티비티는 하나).
set -euo pipefail

APK=$1
AAPT2=${2:-}
if [ -z "$AAPT2" ]; then
  SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}
  [ -n "$SDK" ] || { echo "ANDROID_HOME이 없다" >&2; exit 1; }
  AAPT2=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)/aapt2
fi

TREE=$("$AAPT2" dump xmltree "$APK" --file AndroidManifest.xml)
echo "$TREE" | grep -E "configChanges|launchMode" || true

# aapt2는 깃발 속성을 16진수로 찍는다: `A: http://…/android:configChanges(0x0101001f)=0xd000ffff`.
value=$(echo "$TREE" | sed -n 's/.*:configChanges(0x0101001f)=\(0x[0-9a-fA-F]*\).*/\1/p' | head -1)
[ -n "$value" ] || { echo "::error::$APK: 매니페스트에서 android:configChanges를 읽지 못했다"; exit 1; }

# 이름 = ActivityInfo.CONFIG_* 값(android.content.pm.ActivityInfo).
need="locale:0x4 orientation:0x80 screenLayout:0x100 uiMode:0x200 screenSize:0x400 smallestScreenSize:0x800 \
density:0x1000 layoutDirection:0x2000 fontWeightAdjustment:0x10000000 fontScale:0x40000000"
missing=""
for pair in $need; do
  name=${pair%%:*}; bit=${pair##*:}
  [ $(( value & bit )) -ne 0 ] || missing="$missing $name"
done
if [ -n "$missing" ]; then
  echo "::error::$APK: android:configChanges($value)에$missing 이(가) 없다 — 그 설정이 바뀌면 액티비티가 다시 만들어진다(0497)"
  exit 1
fi

# launchMode는 열거형: standard 0 · singleTop 1 · singleTask 2 · singleInstance 3.
mode=$(echo "$TREE" | sed -n 's/.*:launchMode(0x0101001d)=\([0-9a-fx]*\).*/\1/p' | head -1)
if [ $(( ${mode:-0} )) -ne 2 ]; then
  echo "::error::$APK: android:launchMode가 singleTask(2)가 아니다(읽은 값: ${mode:-없음}) — 0497"
  exit 1
fi
echo "manifest OK: configChanges=$value launchMode=singleTask"
