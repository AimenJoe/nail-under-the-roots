# 0483. Windows 입력기를 끈다 · Rust 1.100.1 · pin-project-lite 0.2.19

- 날짜: 2026-12-22
- 상태: 넣음(Windows 실기 확인 전)

## Windows 입력기(IME)
- **왜**: miniquad(0.4.11, `third_party/miniquad/src/native/windows.rs`)는 창이 포커스를 받을 때마다(`WM_SETFOCUS`) 닫힌 입력기를 다시 열고,
  키 누름도 `DefWindowProcW`로 넘긴다. 한글 상태로 WASD를 누르면 조합 창이 게임 위에 뜰 수 있다.
- **무엇을**: 시작할 때 `miniquad::window::set_ime_enabled(false)` 한 번(`main.rs`, `cfg(target_os = "windows")`). 창에서 입력기를 떼고,
  포커스를 다시 받아도 열지 않는다(`IME_USER_DISABLED`).
- **잃는 것 없음**: 키는 스캔코드로 읽는다(0282). 게임에 글자를 넣는 칸이 없다.
- **모르는 것**: 증상 보고는 없었다 — 소스를 읽고 미리 막은 것이다. 한글 입력기를 켠 Windows에서 창 모드·전체 화면·다른 창에 다녀온 뒤를 사람이 봐야 한다.
- **되돌릴 자리**: 글자를 넣는 칸이 생기면 그 칸이 열린 동안만 `set_ime_enabled(true)`.

## 버전 둘
- **pin-project-lite 0.2.17 → 0.2.19**: 0.2.17은 배포처에서 거둬들인 판이다(crates.io 색인에서 0.2.15~0.2.18이 모두 yanked). 까닭은 확인하지 못했다.
  `assets/THIRD_PARTY_LICENSES.txt`도 다시 만들었다.
- **Rust 1.99.1 → 1.100.1**(`rust-toolchain.toml` 한 줄, 0277): Knellroot와 같은 판으로 맞춘다.
