# 0376 — 웹뷰 개발판 APK를 하나 더 둔다

- 날짜: 2026-12-10
- 상태: 채택(사장 "좋아 그럼 기존 APK 배포는 그대로 둔채, APK 지만 웹뷰 기반인걸 하나 추가 하자.")
- 바탕: 0193(개발판 갈래·미리 보기 릴리스 `dev`), 0286(개발판 패키지 이름), 0298(앱이 내려가면 일시정지), 0300(앱인토스 다리 —
  뒤로 = Esc), 0005(로컬에 Android SDK를 두지 않는다)

## 왜

개발판을 판정하려면 APK를 매번 다시 깔아야 한다. 게임 안에서 새 코드를 받아 바꿔 끼우는 길(OTA)을 따져 봤다(2026-12-10 대화):

- 네이티브 APK가 받은 `.so`를 싣는 길은 targetSdk 29부터 막혀 있다 — 앱 데이터 폴더(`app_data_file`)의 파일을 실행·`dlopen`하는
  권한을 SELinux가 새 앱 도메인에서 뺐다(Android 10 동작 변경 "W^X", AOSP sepolicy). targetSdk를 28로 내리면 되지만
  그 사이에 바뀐 동작(저장소·권한·뒤로 등)을 다 옛것으로 돌려야 하고, 개발판만 다른 판이 된다.
- PWA(홈 화면에 추가한 웹판)는 이미 새 판을 받는다(`web/sw.js`). 다만 브라우저가 막힌 기기(Google Family Link 등 보호자 관리로
  Chrome을 막은 기기)에서는 켜지지 않는다(사장).
- 그래서 **앱 안에 WebView를 둔 셸**: 깔린 것은 앱이고(브라우저를 열지 않는다), 게임은 웹판을 그대로 받아 돈다 — 웹에 올리면
  셸을 다시 깔지 않아도 새 판이다. WebView는 시스템 구성 요소라 Chrome 앱을 막아도 대개 남는다(기기에서 확인할 것 — 아래).

Android WebView는 Gamepad API에 패드를 넘기지 않는다(`navigator.getGamepads()`가 빈 칸 — AnkiDroid 사용자 보고 등, Chromium에
WebView용 패드 공급자가 없다). 이 게임은 Android에서 패드가 필수(핸드헬드)라, 셸이 패드를 직접 읽어 웹에 넘긴다.

## 정한 것

- 기존 네이티브 개발판(`build-android.yml` → `nail-dev.apk`, `io.github.aimenjoe.dev.nail`)·운영판·상점판은 **그대로**.
- 셸 `android-web/`: 매니페스트 + 자바 파일 하나(`MainActivity.java`). 패키지 `io.github.aimenjoe.dev.nailweb`, 이름 "Naïl dev (web)"
  — 네이티브 개발판·운영판과 나란히 깔린다. 기록은 셸의 WebView 저장소라 따로다(브라우저·네이티브 앱의 기록과 섞이지 않는다).
  - 띄우는 주소: 개발판 웹 `https://dev--nail-under-the-roots.netlify.app/`(release/** 중 마지막에 올라간 것). 수동 빌드에서 다른
    주소(PR 미리 보기 등)를 넣을 수 있다(`build-android-web.yml` 입력 `url`).
  - 패드: Activity가 패드의 키·축 사건을 WebView보다 먼저 받아 표준 배치(W3C "standard": 버튼 0~16, 축 0~3) 상태로 모으고,
    `NailPad.state()`(JS 다리)로 준다. 오른쪽 스틱 `AXIS_Z/RZ`, D패드는 키 또는 `HAT_X/Y` — 네이티브 판과 같은 축. 사건은 삼킨다
    (안 그러면 WebView가 D패드를 화살표로, 시스템이 스틱을 D패드 키로 한 번 더 넣는다). 진동은 `NailPad.rumble`(패드 진동기).
  - `web/nail-host.js`: `window.NailPad`가 있으면 `navigator.getGamepads`를 그것으로 바꿔 끼운다(패드 플러그인은 손대지 않는다).
    셸에서는 전체 화면 줄·홈 화면 안내를 내지 않는다(셸이 늘 몰입 전체 화면·가로 고정). 브라우저에서는 아무것도 바뀌지 않는다.
  - 뒤로(화면·기기, Android 13+ 콜백 포함) = 게임의 Esc 한 번(0300 토스 다리와 같다). 앱 닫기는 홈·최근 앱.
  - 앱이 내려가면 `WebView.onPause`·`pauseTimers` → 웹 쪽이 탭 숨김으로 일시정지 창을 열고 소리를 멈춘다(0298).
  - 게임 주소 밖 링크는 기기의 브라우저로. `chrome://inspect`로 콘솔을 볼 수 있다(개발판).
- 빌드: Gradle 없이 `tools/android/webview_apk.sh`(aapt2 → javac → d8 → zipalign → apksigner, 네이티브 개발판과 같은 디버그 키).
  APK는 130KB쯤. 버전 코드 = 커밋 수.
- CI `build-android-web.yml`: release/** push에서 **셸이 바뀔 때만**(`android-web/`·아이콘·스크립트·워크플로) 빌드 → 검사 →
  미리 보기 릴리스 `dev`에 `nail-dev-web.apk`를 더한다(태그·릴리스 글은 `build-android.yml` 것 그대로). 그다음 에뮬레이터 연기
  시험(`tools/test/android-smoke.sh`에 `SMOKE_WAIT`·`SMOKE_PAD` — 시작을 패드 A로 눌러 다리까지 본다).

## 다르게 한 것

- Gradle·AndroidX를 들이지 않았다 — 자바 파일 하나라 SDK 도구 다섯으로 묶인다. 셸이 커지면(파일 받기·알림 등) 그때 Gradle로.
- 패드 여러 개를 따로 보지 않는다 — 모든 패드를 한 패드(0번)로 합친다(혼자 하는 게임).
- 화면 구멍(카메라) 자리로는 넓히지 않는다(기본 — 가로에서는 그 줄을 비운다). 안전 영역을 WebView가 넘겨주는지 확인한 뒤에.

## 되돌릴 자리

- 셸을 그만두려면: `build-android-web.yml`·`android-web/`·`tools/android/webview_apk.sh`를 지우고 `nail-host.js`의 `NailPad` 덩어리
  (`nailShell`)를 걷는다. 미리 보기 릴리스의 `nail-dev-web.apk`는 손으로 지운다. 네이티브 쪽은 건드린 것이 없다.

## 확인한 것

- 로컬(SDK 도구를 잠깐 받아서 — 받은 것은 지웠다, 0005): 스크립트로 APK가 묶이고 `apksigner verify` 통과, `aapt2 dump badging`의
  패키지·min 26·target 36·권한 INTERNET·VIBRATE·이름.
- `nail-host.js`의 받침을 가짜 `NailPad`로: 비트·축·트리거 값·진동 넘김·같은 상태면 같은 물건.

## 덧붙임: WebView 판의 바닥

- 첫 연기 시험(에뮬레이터 API 31)에서 셸은 살아 있는데 화면이 검었다. 셸이 웹 콘솔을 logcat(`NailWeb`)에 남기게 하자 까닭이
  나왔다: 그 이미지의 WebView가 91판(2021)이라 `WebAssembly.compileStreaming`이 "expected table index 0"으로 실패 — 게임
  wasm이 쓰는 reference-types는 Chromium 96부터다(웹판의 브라우저 바닥과 같다). 시험은 API 35 이미지로 옮겼다.
- 실제 기기의 WebView는 Play 스토어로 갱신된다. 갱신이 막힌 기기(오래된 판에 머문 WebView)에서는 웹판과 같이 켜지지 않는다 —
  셸이 바꿀 수 있는 것이 아니다.

## 못 한 것(사람이 기기에서)

- 실제 패드(블루투스·핸드헬드 내장)로 메뉴·걷기·조준·강타 모으기 — 에뮬레이터 연기 시험은 `input gamepad` 키만 본다.
- Family Link로 Chrome을 막은 기기에서 셸이 켜지는지(WebView는 남는다고 보지만 확인 못 함).
- 소리(첫 누름 뒤 나는지)·몰입 전체 화면·뒤로 → 일시정지·홈으로 내렸다 돌아오기.
- 성능: WebView의 WebGL·wasm이 Chrome 탭과 같은지(같은 엔진이지만 기기 WebView 판에 따라 다르다).
