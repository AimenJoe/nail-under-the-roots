#!/usr/bin/env bash
# Android 에뮬레이터에서 APK를 켜 보고 로그를 남긴다(2026-11-07, Knellroot 045ff55·bab436d를 옮김 — nail 0286).
#   bash tools/test/android-smoke.sh <apk> <나갈 폴더> [패키지]
# 패키지를 주지 않으면 APK에서 읽는다(aapt2 — 개발판은 io.github.aimenjoe.dev.nail, 0286). 하는 일: 깔기 → 켜기 → 20초 뒤 화면·살아 있나
# → Enter 둘(타이틀 → 시작) → 15초 뒤 화면·살아 있나 → 홈 키로 내려 보냈다가 다시 켜기(0298: 게임 중이면 일시정지 창이 떠 있어야
# 한다 — 화면 3-back.png) → 켜 둔 채 기기 설정 바꾸기(0497: 어두운 테마·글자 크기·글자 굵기·화면 배율 — 화면 4-settings.png)
# → 런처 말고 다른 길로 또 띄우기(0497 singleTask — 화면 5-again.png) → 확인을 누르면 가만히 둘 때보다 크게 바뀌나(5-still.png → 6-key.png, 점 수는 framediff.py) → logcat.
# 켜고 20초 뒤 죽어 있거나, 내려갔다 돌아온 뒤 죽어 있거나, 설정이 바뀌거나 또 띄웠을 때 액티비티가 다시 만들어지면 실패(종료 코드 1).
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
# 확인 누르기: 키보드 Enter, 웹뷰 셸은 패드 A.
press() {
  if [ "${SMOKE_PAD:-}" = 1 ]; then
    adb shell input gamepad keyevent KEYCODE_BUTTON_A
  else
    adb shell input keyevent 66
  fi
}
for _ in 1 2; do
  press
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

# 켜 둔 채 기기 설정 바꾸기(0497). 매니페스트의 configChanges에 없는 설정이 바뀌면 Android가 액티비티를 다시 만든다 —
# 네이티브 판은 miniquad가 한 프로세스에서 두 번 시작하지 못해 꺼지고, 웹뷰 셸은 게임을 처음부터 다시 받는다.
# 바꿀 때마다 셋을 본다: 같은 프로세스(pid) · 같은 액티비티 객체(dumpsys가 찍는 "Local Activity <해시>" — 다시 만들어지면 바뀐다) ·
# 앞에 있나. 웹뷰 셸은 페이지를 다시 열지 않았는지도(logcat의 "page start" 줄 수).
# 언어(locale)는 에뮬레이터에서 adb로 바꿀 길이 마땅치 않아 켜서 보지 않는다 — 매니페스트 검사(tools/android/check_manifest.sh)가 본다.
pid() { adb shell pidof "$PKG" 2>/dev/null | tr -d '\r\n '; }
inst() { adb shell dumpsys activity "$PKG" 2>/dev/null | tr -d '\r' | sed -n 's/.*Local Activity \([0-9a-f]*\) State.*/\1/p' | head -1; }
front() { adb shell dumpsys activity activities 2>/dev/null | grep "ResumedActivity" | grep -q "$PKG"; }
pages() { adb logcat -d 2>/dev/null | grep -c "page start"; }
pid0=$(pid); inst0=$(inst); pages0=$(pages)
echo "before settings: pid=$pid0 activity=$inst0 pages=$pages0" | tee "$OUT/settings.txt"
[ -n "$inst0" ] || echo "::warning::dumpsys에서 액티비티 객체를 읽지 못했다 — 액티비티가 다시 만들어졌는지는 pid·page start로만 본다" | tee -a "$OUT/settings.txt"
changed=""
# 바꾸고 3초 뒤 셋(넷)을 본다.
same() {
  local what=$1 p i n why=""
  sleep 3
  p=$(pid); i=$(inst); n=$(pages)
  [ "$p" = "$pid0" ] && [ -n "$p" ] || why="$why 프로세스가 바뀌었다(pid $pid0 → ${p:-없음} — 꺼졌다)"
  [ -z "$inst0" ] || [ "$i" = "$inst0" ] || why="$why 액티비티가 다시 만들어졌다($inst0 → ${i:-없음})"
  [ "$n" -le "$pages0" ] || why="$why 페이지를 다시 열었다(page start $pages0 → $n)"
  front || why="$why 앞에서 사라졌다"
  if [ -n "$why" ]; then
    echo "FAIL $what:$why" | tee -a "$OUT/settings.txt"
    [ -n "$changed" ] || changed="$what:$why"
  else
    echo "ok   $what" | tee -a "$OUT/settings.txt"
  fi
}
# 한 걸음: 이름 · 바꾼 값을 다시 읽는 명령 · 그 출력에 있어야 할 것(정규식, 앞에 !면 없어야 할 것) · 바꾸는 adb shell 명령.
# 바꾸는 명령이 조용히 실패하면(없는 명령·막힌 설정) 앱은 당연히 그대로다 — 다시 읽어 정말 바뀐 것을 본 뒤에만 ok를 준다.
step() {
  local what=$1 probe=$2 want=$3 got hit=no; shift 3
  adb shell "$@" > /dev/null 2>&1
  got=$(adb shell "$probe" 2>/dev/null | tr -d '\r' | tr '\n' ' ')
  if [ "${want#!}" != "$want" ]; then
    printf '%s' "$got" | grep -qE "${want#!}" || hit=yes
  else
    printf '%s' "$got" | grep -qE "$want" && hit=yes
  fi
  if [ "$hit" != yes ]; then
    echo "FAIL $what: 설정이 바뀌지 않았다(\`$probe\` → ${got:-빈 출력}, 기대 $want) — 이 걸음은 아무것도 시험하지 못했다" | tee -a "$OUT/settings.txt"
    [ -n "$changed" ] || changed="$what: 설정이 바뀌지 않았다"
    return 0
  fi
  same "$what"
}
step "어두운 테마 켜기"   "cmd uimode night"                            'Night mode: yes'    cmd uimode night yes
step "어두운 테마 끄기"   "cmd uimode night"                            'Night mode: no'     cmd uimode night no
step "글자 크기 1.3"      "settings get system font_scale"              '^1\.3 *$'           settings put system font_scale 1.3
step "글자 크기 1.0"      "settings get system font_scale"              '^1\.0 *$'           settings put system font_scale 1.0
step "글자 굵기 +300"     "settings get secure font_weight_adjustment"  '^300 *$'            settings put secure font_weight_adjustment 300
step "글자 굵기 되돌리기" "settings get secure font_weight_adjustment"  '^null *$'           settings delete secure font_weight_adjustment
step "화면 배율 280dpi"   "wm density"                                  'Override density: 280' wm density 280
step "화면 배율 되돌리기" "wm density"                                  '!Override density'  wm density reset
adb exec-out screencap -p > "$OUT/4-settings.png"

# 또 띄우기(0497, launchMode singleTask): 런처의 인텐트(MAIN·LAUNCHER)가 아닌 길 — 설치 화면의 "열기"·다른 앱의 인텐트 — 로
# 켜진 앱을 또 띄우면, 기본값(standard)에서는 켜진 것 위에 둘째 액티비티가 만들어진다(네이티브 판은 그 순간 꺼진다).
ACT=$(adb shell cmd package resolve-activity --brief "$PKG" 2>/dev/null | tr -d '\r' | tail -1)
echo "launch again: am start -n $ACT" | tee -a "$OUT/settings.txt"
[ -n "$ACT" ] || echo "::warning::$PKG의 시작 액티비티를 찾지 못했다 — 또 띄우기를 보지 못한다" | tee -a "$OUT/settings.txt"
adb shell am start -n "$ACT" 2>&1 | tr -d '\r' | tee -a "$OUT/settings.txt"
same "또 띄우기"
count=$(adb shell dumpsys activity activities 2>/dev/null | grep -cE "Hist +#[0-9]+: ActivityRecord\{[^}]* $PKG/")
echo "activities in task: $count" | tee -a "$OUT/settings.txt"
if [ "$count" -gt 1 ]; then
  echo "FAIL 또 띄우기: 액티비티가 $count개다" | tee -a "$OUT/settings.txt"
  [ -n "$changed" ] || changed="또 띄우기: 액티비티가 $count개다"
fi
adb exec-out screencap -p > "$OUT/5-again.png"
# 남아 있기만 한 것이 아니라 아직 그리고 입력을 받는지: 확인을 한 번 누르고 화면이 달라졌나(가만한 장면도 글이 넘어간다).
# 같다·다르다만 보면 안 된다: 여는 장면에는 먼지가 떠다녀 가만히 둬도 점 백여 개가 바뀐다 — 입력이 안 먹어도 "달라졌다"가 된다.
# 그래서 먼저 누르지 않고 3초씩 두 번 달라진 점을 세고(5-again → 5-mid → 5-still, 큰 쪽), 누른 뒤 3초의 것(5-still → 6-key)과
# 견준다. 여는 장면은 가만히 70~150점 · 글이 넘어가면 1,700~1,800점, 타이틀은 안개가 흘러 가만히 15,000점 · 창이 열리면
# 50,000점(640×320). 가만히 둘 때의 두 배 + 화면의 1/700을 넘으면 입력이 먹은 것으로 본다.
# 장면에 따라 확인이 아무것도 안 바꿀 수 있어 실패로 치지는 않고 적어만 둔다.
HERE=$(cd "$(dirname "$0")" && pwd)
raw() { adb exec-out screencap > "$OUT/$1.raw"; }
moved() { python3 "$HERE/framediff.py" "$OUT/$1.raw" "$OUT/$2.raw" 2>/dev/null || true; }
raw 5-again
sleep 3
raw 5-mid
sleep 3
raw 5-still
adb exec-out screencap -p > "$OUT/5-still.png"
press
sleep 3
raw 6-key
adb exec-out screencap -p > "$OUT/6-key.png"
read -r idle total <<< "$(moved 5-again 5-mid)" || true
read -r idle2 _ <<< "$(moved 5-mid 5-still)" || true
read -r key _ <<< "$(moved 5-still 6-key)" || true
rm -f "$OUT"/5-again.raw "$OUT"/5-mid.raw "$OUT"/5-still.raw "$OUT"/6-key.raw
if [ -n "${idle:-}" ] && [ -n "${idle2:-}" ] && [ "$idle2" -gt "$idle" ]; then idle=$idle2; fi
if [ -z "${idle:-}" ] || [ -z "${idle2:-}" ] || [ -z "${key:-}" ] || [ -z "${total:-}" ]; then
  echo "note 화면을 재지 못했다 — 확인 키로 입력을 받는지는 5-still.png · 6-key.png를 본다" | tee -a "$OUT/settings.txt"
elif [ "$key" -gt $((idle * 2 + total / 700)) ]; then
  echo "ok   확인을 누르니 화면이 가만히 둘 때보다 크게 바뀌었다(가만히 ${idle}점 → 누른 뒤 ${key}점 — 아직 그리고 입력을 받는다)" | tee -a "$OUT/settings.txt"
elif [ "$idle" -eq 0 ] && [ "$key" -eq 0 ]; then
  echo "::warning::$PKG — 설정을 바꾼 뒤 확인을 눌러도 화면이 그대로다(5-still.png = 6-key.png) — 멈춘 것인지 화면을 본다" | tee -a "$OUT/settings.txt"
else
  echo "note 확인을 눌러도 가만히 둘 때만큼만 바뀌었다(가만히 ${idle}점 → 누른 뒤 ${key}점) — 이 장면에서는 입력을 받는지 가릴 수 없다" | tee -a "$OUT/settings.txt"
fi
echo "after settings: $(alive)" | tee -a "$OUT/alive.txt"
adb logcat -d > "$OUT/logcat.txt"
grep -inE "panicked|RustStdoutStderr|UnsatisfiedLinkError|Fatal signal|backtrace|SIGSEGV|SIGABRT|AndroidRuntime|nail|chromium.*Console" "$OUT/logcat.txt" | head -200 > "$OUT/crash.txt" || true
echo "----- crash lines -----"
cat "$OUT/crash.txt"
[ "$first" = alive ] || { echo "::error::$PKG가 켜고 ${WAIT}초 안에 죽었다(위 crash lines·아티팩트 logcat)"; exit 1; }
[ "$back" = alive ] || { echo "::error::$PKG가 내려갔다 돌아온 뒤 죽었다(0298, 위 crash lines·아티팩트 logcat)"; exit 1; }
[ -z "$changed" ] || { echo "::error::$PKG — 켜 둔 채 설정 바꾸기·또 띄우기 걸음이 통과하지 못했다(0497: 액티비티가 남지 않았거나 설정이 바뀌지 않았다) — $changed (아티팩트 settings.txt·logcat)"; exit 1; }
