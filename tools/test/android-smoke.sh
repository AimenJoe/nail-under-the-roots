#!/usr/bin/env bash
# Android 에뮬레이터에서 APK를 켜 보고 로그를 남긴다(2026-11-07, Knellroot 045ff55·bab436d를 옮김 — nail 0286).
#   bash tools/test/android-smoke.sh <apk> <나갈 폴더> [패키지]
# 패키지를 주지 않으면 APK에서 읽는다(aapt2 — 개발판은 io.github.aimenjoe.dev.nail, 0286). 하는 일: 깔기 → 켜기 → 20초 뒤 화면·살아 있나
# → Enter 둘(타이틀 → 시작) → 15초 뒤 화면·살아 있나 → 홈 키로 내려 보냈다가 다시 켜기(0298: 게임 중이면 일시정지 창이 떠 있어야
# 한다 — 화면 3-back.png) → logcat. 켜고 20초 뒤 죽어 있거나, 내려갔다 돌아온 뒤 죽어 있으면 실패(종료 코드 1).
# Rust 패닉은 logcat의 RustStdoutStderr·"panicked", 라이브러리를 못 찾으면 "UnsatisfiedLinkError",
# 네이티브 크래시는 "Fatal signal"·"backtrace"로 남는다.
# 웹뷰 셸(0376, build-android-web.yml)은 환경 변수로: SMOKE_WAIT=첫 화면까지 기다릴 초(웹을 받아 오니 길게),
# SMOKE_PAD=1이면 시작을 Enter 대신 패드 A로 누른다(`input gamepad` — 셸의 패드 다리 → NailPad → getGamepads까지 본다).
set -u
WAIT=${SMOKE_WAIT:-20}
APK=$1
OUT=$2
mkdir -p "$OUT"
if [ -n "${3:-}" ]; then
  PKG=$3
else
  BT=$(ls -d "$ANDROID_HOME"/build-tools/* 2>/dev/null | sort -V | tail -1)
  PKG=$("$BT/aapt2" dump badging "$APK" | sed -n "s/^package: name='\([^']*\)'.*/\1/p")
fi
echo "package: $PKG" | tee "$OUT/package.txt"
unzip -l "$APK" | grep "lib/arm64-v8a/" | tee -a "$OUT/package.txt"
adb install -r -g "$APK" > "$OUT/install.txt" 2>&1
# 몰입 전체 화면을 처음 켜면 시스템이 "전체 화면 보기" 안내 창을 띄워 첫 입력을 가져간다(웹뷰 셸, 0376) — 미리 넘긴다.
adb shell settings put secure immersive_mode_confirmations confirmed > /dev/null 2>&1 || true
cat "$OUT/install.txt"
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1
alive() { if adb shell pidof "$PKG" > /dev/null 2>&1; then echo alive; else echo DEAD; fi; }
sleep "$WAIT"
adb exec-out screencap -p > "$OUT/1-title.png"
first=$(alive)
echo "after launch: $first" | tee "$OUT/alive.txt"
for _ in 1 2; do
  if [ "${SMOKE_PAD:-}" = 1 ]; then
    adb shell input gamepad keyevent KEYCODE_BUTTON_A
  else
    adb shell input keyevent 66
  fi
  sleep 2
done
sleep 15
adb exec-out screencap -p > "$OUT/2-start.png"
echo "after start: $(alive)" | tee -a "$OUT/alive.txt"
# 앱 내려가기(0298): 홈 → 5초 → 다시 앞으로(실행 중인 작업을 띄운다).
adb shell input keyevent 3
sleep 5
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1
sleep 5
adb exec-out screencap -p > "$OUT/3-back.png"
back=$(alive)
echo "after background: $back" | tee -a "$OUT/alive.txt"
adb logcat -d > "$OUT/logcat.txt"
grep -inE "panicked|RustStdoutStderr|UnsatisfiedLinkError|Fatal signal|backtrace|SIGSEGV|SIGABRT|AndroidRuntime|nail|chromium.*Console" "$OUT/logcat.txt" | head -200 > "$OUT/crash.txt" || true
echo "----- crash lines -----"
cat "$OUT/crash.txt"
[ "$first" = alive ] || { echo "::error::$PKG가 켜고 ${WAIT}초 안에 죽었다(위 crash lines·아티팩트 logcat)"; exit 1; }
[ "$back" = alive ] || { echo "::error::$PKG가 내려갔다 돌아온 뒤 죽었다(0298, 위 crash lines·아티팩트 logcat)"; exit 1; }
