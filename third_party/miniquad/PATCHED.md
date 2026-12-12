# miniquad 0.4.11 — nail-under-the-roots 패치본

crates.io `miniquad 0.4.11` 원본(MIT OR Apache-2.0, 라이선스 파일 그대로)에서 아래를 고쳤다(docs/decisions/0075·0143).

- `src/native/android/keycodes.rs`: Android 게임패드 버튼 키코드(KEYCODE_BUTTON_A 96 … BUTTON_MODE 110)를
  `KeyCode::F13`~`F25`로 넘긴다. 원본은 이 키코드들을 `Unknown`으로 버려서, Android에서 D패드(화살표 키로 들어온다)
  말고는 패드 버튼이 하나도 들어오지 않았다.

루트 `Cargo.toml`의 `[patch.crates-io]`가 이 폴더를 쓴다. cargo-quad-apk도 `java/MainActivity.java`를 이 폴더에서 가져간다.
miniquad를 올릴 때는 새 원본을 받아 같은 패치를 다시 넣는다(`git diff`로 이 파일의 변경을 본다).
- `src/lib.rs` 맨 위 `#![allow(warnings)]`: 경로 의존성은 cargo가 경고를 숨기지 않아(crates.io 의존성은 `--cap-lints`로 숨긴다) 원본의 dead_code 경고가 우리 빌드·clippy 출력에 섞였다.
- 패드 축(0143): `java/MainActivity.java` `QuadSurface.onGenericMotionEvent`(조이스틱 축 여섯을 넘기고 true, import `InputDevice`),
  `java/QuadNative.java` `surfaceOnJoystick`, `src/native/android.rs`의 JNI 진입점 `surfaceOnJoystick` + `pub fn joystick_axes()`.
  cargo-quad-apk는 `QuadNative.java`도 이 폴더에서 가져간다(build.rs의 `miniquad_root_path.join("java")`).
- 키 반복(0171): 원본은 Android가 버튼을 누르고 있는 동안 보내는 반복 `ACTION_DOWN`(`getRepeatCount() > 0`)을 전부 새 누름으로
  넘겨(`key_down_event(…, false)`) macroquad의 `is_key_pressed`가 누르고 있는 내내 다시 참이 됐다 — 땅파기·강타 모으기가 안 됐다.
  `java/MainActivity.java` `onKey`가 `surfaceOnKeyDown(keyCode, repeat)`로 플래그를 넘기고, `QuadNative.java`·`src/native/android.rs`
  (`Message::KeyDown { repeat }`)가 `key_down_event`까지 전한다. 웹(`event.repeat`)·데스크톱과 같아졌다.
- 키 자리(0282): `src/native/pc_scancode.rs`(새 파일, `src/native.rs`에 `pub mod`, `src/lib.rs`에서 `scancode_position` 다시 내보냄) —
  글자·숫자·기호 블록의 PC 스캔코드 = evdev 코드 → `KeyCode`. `src/native/linux_x11.rs`의 KeyPress·KeyRelease(`xkey.keycode − 8`)와
  `src/native/linux_wayland.rs`의 키 두 곳(`key`)이 이것을 먼저 보고, 없으면 원래 keysym 번역. 원본은 배열(AZERTY 등)을 거친 글자로 정해
  웹·Windows·macOS(자리)와 달랐다. 게임 시험 `linux_keys_follow_position`이 표를 본다.
- 창 최소 크기(0325): `src/conf.rs` `Platform::min_window_size`(기본 None = 원본대로). 크기를 바꿀 수 있는 창에서만 —
  Windows `src/native/windows.rs`(`WM_GETMINMAXINFO`에서 안쪽 크기 + `AdjustWindowRectEx`, 값은 `MIN_W`·`MIN_H`),
  macOS `src/native/macos.rs`(`setContentMinSize:`), X11 `src/native/linux_x11/libx11_ex.rs`(`PMinSize`),
  Wayland `src/native/linux_wayland.rs`(`xdg_toplevel.set_min_size`). 원본은 크기를 못 바꾸는 창에만 최소·최대를 걸었다.
- 안전 영역(0325): 대상 SDK 35+는 Android 15부터 창이 카메라 컷아웃까지 그린다(DEFAULT·SHORT_EDGES도 ALWAYS로 읽힌다).
  `java/MainActivity.java` `ResizingLayout.onApplyWindowInsets`(Android 11+)가 시스템 막대 여백이 아직 덮지 않은 컷아웃 폭을
  `java/QuadNative.java` `surfaceOnSafeInsets`로 넘기고, `src/native/android.rs`의 JNI 진입점 + `pub fn safe_insets()`(기기 px)가 받는다.
  게임은 `src/safe_area.rs`가 dpi로 나눠 HUD·터치 버튼만 비킨다.
- 웹 `/`·`'`(0388): `src/native/wasm/keycodes.rs` `translate_keycode`에 `189 => Slash`, `222 => Apostrophe`. 번들(`js/gl.js`·`web/mq_js_bundle.js`)이
  `e.code` "Slash"·"Quote"를 189·222로 보내는데 원본 표는 47·39만 알아 `Unknown`이 됐다. 번들은 고치지 않는다(web/README.md). 게임 시험 `web_bundle_sends_codes_the_wasm_table_knows`가 본다.
- 내려갈 때 저장(0389): iOS `src/native/ios.rs` — 원본은 `applicationWillResignActive`의 Pause에 고리만 멈춰 앱이 최소화 사건을 못 받았다
  (일시정지 창·저장 없이 내려감). 첫 Pause에 `window_minimized_event`를 넘기고 `MainThreadState::pause_frames` 두 프레임을 더 그린 뒤 멈춘다.
  새로 단 `applicationDidEnterBackground:`(두 번째 Pause)는 남은 프레임을 기다리지 않고 바로 멈춘다. Resume은 `window_restored_event`도 넘긴다.
  웹 `src/native/wasm.rs` `focus(false)`: 사건 뒤 `update`·`draw`를 한 번 바로 돌린다 — 숨은 탭은 rAF가 멈춰 저장이 탭을 다시 열 때까지 밀렸다.
- Android 16 뒤로(0389): `java/MainActivity.java` `onCreate`가 Android 13+에서 `OnBackInvokedCallback`을 걸어
  `surfaceOnKeyDown/Up(KEYCODE_BACK)`을 보낸다. targetSdk 36 + Android 16은 뒤로를 키로 주지 않아, 없으면 앱이 닫혔다.
- 60Hz 힌트(0389): `java/MainActivity.java` `surfaceCreated`가 Android 11+에서 `Surface.setFrameRate(60, DEFAULT)`를 건다
  (120Hz 폰 발열·배터리, 3차 QA). 힌트라 기기가 120에 남을 수 있다. iOS는 원래 `setPreferredFramesPerSecond:60`.
