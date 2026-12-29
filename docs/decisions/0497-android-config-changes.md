# 0497 — Android: 켜 둔 채 기기 설정이 바뀌어도 앱이 남는다

- 날짜: 2026-12-29
- 상태: 채택(사장 2026-12-29 — AimenJoe/fall-city PR #103에서 찾은 것을 이 게임에도). **1.1.1 몫**, PR은 `release/v1.1`로
- 바탕: 0005(cargo-quad-apk로 APK), 0075(패치한 miniquad), 0286(개발판 패키지·켜 보기 시험), 0298(앱이 내려갈 때), 0376(웹뷰 셸)

## 왜

네이티브 앱을 켜 둔 채 기기의 **어두운 테마·글자 크기·글자 굵기·화면 배율·언어**가 바뀌면 앱이 꺼질 수 있었다 —
마지막 저장 뒤의 진행도 같이 사라진다. 어두운 테마를 해 질 때 저절로 켜 두는 기기는 놀다가 그 시각을 지나기만 해도 걸린다.

까닭은 두 겹이다(둘 다 소스에서 확인).

1. **cargo-quad-apk가 매니페스트의 `android:configChanges`를 셋으로 굳혀 둔다**(`src/ops/build.rs`:
   `orientation|keyboardHidden|screenSize`). Android는 여기 없는 설정이 바뀌면 액티비티를 부수고 다시 만든다
   (`onDestroy` → `onCreate`, Android 문서 "activity element"의 `configChanges`).
2. **miniquad는 한 프로세스에서 두 번 시작하지 못한다.** `MainActivity.onCreate`가 `QuadNative.activityOnCreate`를 부르고
   그것이 `quad_main()`을 또 부른다(`third_party/miniquad/src/native/android.rs`) — 앞의 것은 `onDestroy`의 `Message::Destroy`로
   끝나는 중이고, 게임 쪽 전역 상태는 그대로다.

`Cargo.toml`의 `activity_attributes`로는 못 고친다 — 그 줄 뒤에 같은 속성을 한 번 더 적게 되어 매니페스트가 깨진다.

같은 뿌리의 다른 길도 하나 있었다: 액티비티의 `launchMode`가 기본값(standard)이라, 켜진 앱을 **런처가 아닌 길**(설치 화면의
"열기", 다른 앱의 인텐트)로 또 띄우면 켜진 것 위에 둘째 액티비티가 만들어진다 — 역시 `quad_main`이 두 번 돈다.

웹뷰 셸(0376)은 꺼지지는 않지만 액티비티가 다시 만들어지면 WebView가 게임을 처음부터 다시 받는다. 그쪽 `configChanges`에는
어두운 테마·화면 배율은 있었고 글자 크기·글자 굵기·언어가 없었다.

## 정한 것

1. **`tools/android/quad_apk.sh`가 cargo-quad-apk의 그 한 줄만 고쳐 짓는다**(fall-city PR #103의 같은 스크립트를 옮김).
   고정한 커밋을 받아 `configChanges` 문자열 하나를 바꾸고 `cargo install --path`. 그 줄이 원본에서 바뀌면(도구를 올렸을 때)
   `assert`로 멈춘다 — 조용히 옛 값으로 묶이지 않게. 커밋(`rev`)도 이 스크립트 한 곳으로 옮겼다(전엔 `build-android.yml`의
   `CARGO_QUAD_APK_REV`).
2. **목록**(네이티브·웹뷰 셸이 같다):
   `mcc|mnc|locale|layoutDirection|touchscreen|keyboard|keyboardHidden|navigation|orientation|screenLayout|screenSize|`
   `smallestScreenSize|uiMode|density|fontScale|fontWeightAdjustment|colorMode|grammaticalGender|assetsPaths`.
   - 사장이 짚은 것: 어두운 테마 `uiMode` · 글자 크기 `fontScale` · 글자 굵기 `fontWeightAdjustment` · 화면 배율 `density`
     (+ 그때 같이 바뀌는 `screenLayout`·`smallestScreenSize`) · 언어 `locale`·`layoutDirection`.
   - 나머지(`mcc`·`mnc` 유심, `touchscreen`·`keyboard`·`navigation` 입력 장치 — 패드·키보드를 꽂고 뺄 때, `colorMode`,
     `grammaticalGender`, `assetsPaths` 배경 화면의 색·화면 꾸밈이 바뀔 때)도 같은 까닭이라 fall-city와 같게 넣었다.
   - 게임은 Android 자원(레이아웃·문자열·그림 자원)을 설정에 따라 다시 읽을 것이 없다 — 화면은 캔버스 하나고 글은 게임이
     그린다. 그래서 "다시 만들지 않는다"가 잃는 것이 없다. 화면 크기가 바뀌면 전처럼 surface가 바뀌어 게임이 크기를 다시 잰다.
3. **도구 캐시 열쇠 = 스크립트의 내용**(`hashFiles('tools/android/quad_apk.sh')`). 커밋만 열쇠면 고치는 줄을 바꿔도 옛 도구가
   캐시에서 나온다. 스크립트를 고친 push는 `build-android`도 다시 돈다(경로에 더함).
4. **네이티브 액티비티에 `launchMode="singleTask"`**(`Cargo.toml` `activity_attributes`). 웹뷰 셸은 전부터 그랬다.
5. **웹뷰 셸 `android-web/AndroidManifest.xml`의 `configChanges`도 같은 목록으로.**
6. **묶인 APK를 본다 — `tools/android/check_manifest.sh`**: `aapt2 dump xmltree`로 `configChanges`의 깃발 값에 위 설정들이
   다 있고 `launchMode`가 singleTask인지. 네이티브 APK·AAB에서 뽑은 APK(`build-android.yml`)·웹뷰 셸(`build-android-web.yml`)이
   같이 쓴다. 언어는 에뮬레이터에서 바꿔 볼 길이 마땅치 않아 이 검사가 맡는다.
7. **켜 보기 시험(`tools/test/android-smoke.sh`)에 두 걸음**:
   - 설정 바꾸기: 어두운 테마 켜고 끄기 · 글자 크기 1.3 ↔ 1.0 · 글자 굵기 +300 ↔ 되돌리기 · 화면 배율 280dpi ↔ 되돌리기.
     바꿀 때마다 **같은 프로세스(pid) · 같은 액티비티 객체(`dumpsys activity`의 "Local Activity <해시>") · 앞에 있나**,
     웹뷰 셸은 페이지를 다시 열지 않았는지(logcat "page start")까지.
   - 또 띄우기: `am start -n <패키지>/.MainActivity`(런처 인텐트가 아닌 길) 뒤에도 같은 프로세스·같은 객체·액티비티 하나.
   - 화면 `4-settings.png`·`5-again.png`, 걸음마다의 결과 `settings.txt`.
8. **`android-smoke.yml`을 손으로 돌릴 수 있다**: `run_id`에 `build-android` 실행 번호를 주면 그 실행의 APK 아티팩트를 켜 본다.
   전에는 `release/**`에 올라간 개발판 APK만 켜 볼 수 있어, 합치기 전에는 네이티브 고침을 켜 볼 길이 없었다.

## 다르게 한 것 · 하지 않은 것

- 사장 요청은 웹뷰 셸에 `fontScale`·`fontWeightAdjustment`·`locale`·`layoutDirection` 넷을 더하는 것이었다. 넷을 넣으면서
  네이티브와 한 목록이 되게 여섯(`mcc`·`mnc`·`touchscreen`·`colorMode`·`grammaticalGender`·`assetsPaths`)을 같이 넣었다
  (Claude의 판단, 0331). 목록이 둘이면 한쪽만 고치게 된다. 넷만 두려면 그 줄에서 여섯을 빼면 된다.
- fall-city의 시험은 node 스크립트(`smoke.mjs`)다. 여기는 쓰던 bash 스크립트에 걸음을 더했다 — 몰이꾼을 바꾸지 않는다.
  웹뷰 쪽 "게임을 다시 받지 않았나"는 fall-city가 개발자 도구로 `performance.timeOrigin`을 읽는 자리에, 여기는 액티비티 객체의
  해시와 셸이 이미 찍는 logcat "page start" 줄 수로 본다.
- miniquad를 "두 번 시작해도 되게" 고치지 않는다. 전역 상태를 다 되돌려야 해서 크고, 다시 만들지 않으면 필요가 없다.
- `resourcesUnused`(API 36 — "자원을 쓰지 않으니 어떤 설정에도 다시 만들지 않는다")는 쓰지 않는다. Android 16부터만 듣는다.

## 되돌릴 자리

- 네이티브 목록·도구 커밋: `tools/android/quad_apk.sh`(`new`·`rev`). 스크립트를 안 쓰려면 `build-android.yml`의
  "Install cargo-quad-apk"를 `cargo install --git … --rev …`로.
- `launchMode`: `Cargo.toml` `[package.metadata.android.activity_attributes]`의 한 줄.
- 웹뷰 목록: `android-web/AndroidManifest.xml`의 `android:configChanges`.
- 시험의 걸음: `tools/test/android-smoke.sh`의 `step …` 줄들과 "또 띄우기" 토막. 매니페스트 검사: `check_manifest.sh`의 `need`.
