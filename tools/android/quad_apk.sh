#!/usr/bin/env bash
# 네이티브 APK를 묶는 cargo-quad-apk를 깐다(docs/decisions/0497). build-android.yml이 부른다 — 개발판·운영판·상점판이 같은 도구로 묶인다.
#
#   bash tools/android/quad_apk.sh
#
# 원본은 매니페스트의 android:configChanges를 "orientation|keyboardHidden|screenSize" 셋으로 굳혀 둔다(src/ops/build.rs).
# 거기 없는 설정(어두운 테마·글자 크기·글자 굵기·화면 배율·언어·배경 화면의 색)이 켜 둔 채 바뀌면 Android가 액티비티를 다시
# 만들고(onDestroy → onCreate), miniquad는 한 프로세스에서 quad_main을 두 번 시작하지 못해 앱이 꺼진다 — 마지막 저장 뒤의
# 진행도 같이 사라진다. Cargo.toml(activity_attributes)로는 그 줄을 바꿀 수 없어(같은 속성을 두 번 적게 된다) 그 한 줄만 고쳐 빌드한다.
# 목록은 웹뷰 셸(android-web/AndroidManifest.xml)과 같게 둔다. 묶인 APK의 값은 tools/android/check_manifest.sh가 본다.
#
# 커밋(rev)은 여기 한 곳 — 의도적으로만 올린다(CLAUDE.md "하지 않는 것"). CI의 도구 캐시 열쇠는 이 파일의 내용이라,
# rev나 고치는 줄을 바꾸면 도구를 다시 짓는다.
set -euo pipefail

# not-fl3/cargo-quad-apk master, 2026-07-28 (NDK 29 lib64 대응, API 36).
rev=d411c8fe1c08339e46d7dc6b40ac04ea5e3a01b6

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
git -C "$work" fetch -q --depth 1 https://github.com/not-fl3/cargo-quad-apk "$rev"
git -C "$work" checkout -q FETCH_HEAD
python3 - "$work/src/ops/build.rs" <<'PY'
import sys
from pathlib import Path

file = Path(sys.argv[1])
text = file.read_text()
old = 'android:configChanges="orientation|keyboardHidden|screenSize"'
new = (
    'android:configChanges="mcc|mnc|locale|layoutDirection|touchscreen|keyboard|keyboardHidden|navigation'
    '|orientation|screenLayout|screenSize|smallestScreenSize|uiMode|density|fontScale|fontWeightAdjustment'
    '|colorMode|grammaticalGender|assetsPaths"'
)
# 원본이 그 줄을 바꾸면(도구를 올렸을 때) 조용히 지나가지 않고 여기서 멈춘다.
assert text.count(old) == 1, "cargo-quad-apk의 configChanges 줄이 바뀌었다 — tools/android/quad_apk.sh를 고친다"
file.write_text(text.replace(old, new))
PY
cargo install --locked --path "$work"
