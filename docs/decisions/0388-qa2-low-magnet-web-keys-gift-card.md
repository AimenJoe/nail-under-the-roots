# 0388. 2차 QA 낮음 — 벽 너머 자석 · 웹 `/`·`'` 키 · 몸을 가리는 획득 창

- 날짜: 2026-12-11
- 상태: 정했다(2차 QA 결과, 사장 "낮음 항목도 이어서 진행해줘" 2026-12-11 — 1.0.x, `release/v1.0`에 PR, merge 뒤 `release/v1.1`에 합친다).

## 1. 바닥의 무기·장신구가 자석으로 벽을 뚫고 끌려왔다
**까닭**: `World::tick_pickups`의 자석은 플레이어 쪽으로 곧게 옮기기만 하고 벽을 보지 않았다. 벽 너머에 떨어진 것이 벽을 지나
플레이어 발밑까지 왔다(QA `nail-collision.patch`).

**정한 것**: 자석으로 옮기는 몫을 `Room::sweep_circle`(반지름 2)로 옮긴다(0381과 같은 길). 벽에 막힌 것은 벽 곁에 머문다 —
돌아가서 주우면 된다. 시험 `weapon_pickup_is_not_pulled_through_a_wall`(벽 너머는 끌려오지 않고 벽 안에도 박히지 않는다, 같은 쪽은 줍는다).

## 2. 웹판에서 `/`와 `'`를 다시 붙이기에도, 붙여 둔 동작에도 쓸 수 없었다
**까닭**: 번들(`web/mq_js_bundle.js` = miniquad `js/gl.js` `into_sapp_keycode`)은 `e.code` "Slash"·"Quote"를 DOM keyCode 189·222로
보내는데, wasm 쪽 표(`native/wasm/keycodes.rs translate_keycode`)는 47·39만 알아 `KeyCode::Unknown`이 됐다.

**정한 것**: 번들은 상류 그대로 둔다(web/README.md "수정 없음"). 우리 패치본 miniquad 표에 `189 => Slash`, `222 => Apostrophe`를 더한다
(third_party/miniquad/PATCHED.md에 적음). 시험 `web_bundle_sends_codes_the_wasm_table_knows`는 다시 붙일 수 있는 키(`KEYS`) 마흔여덟 모두를
본다 — 번들이 보내는 숫자가 표에 그 키로 있어야 한다. 번들이나 miniquad를 올리면 이 시험이 먼저 말한다.

## 3. 획득 창이 플레이어를 가렸다
**까닭**: 획득 창은 늘 가운데 위(56,42 — 208×86)에 떴고, 뜬 동안 월드가 멈춘다. 카메라가 플레이어를 가운데 두면 몸이 창 밑에 갇혔다.

**정한 것**: 자리를 순수 함수 `gift_card_rect(몸, 퀵 칸 오른쪽 끝)`가 고른다. 늘 자리가 몸(`render::body_rect`, HUD 옅어짐 0327과 같은
칸)을 덮지 않으면 그대로. 덮으면 화면 위 끝(y 14)과 아래 끝(y 93) 중 몸을 덜 덮는 쪽 — 가운데 몸이면 아래 끝, 발밑 아래다. 아래 끝 창은
왼쪽 아래 퀵 칸(`render::quick_slots_right`, 언어마다 안내 글 폭이 다르다)을 비켜 오른쪽으로 민다. 시험 `gift_card_keeps_off_the_player`
(가운데·아래쪽·비킨 자리, 그리고 화면 어디서든 늘 자리보다 몸을 더 덮지 않는다).

## 되돌릴 자리
- 1: `world.rs tick_pickups`의 `room.sweep_circle(from, …)` 줄을 지운다.
- 2: `third_party/miniquad/src/native/wasm/keycodes.rs`의 189·222 두 줄.
- 3: `app.rs draw_gift`의 자리를 `Rect::new(56.0, 42.0 + …, 208.0, 86.0)`로.
