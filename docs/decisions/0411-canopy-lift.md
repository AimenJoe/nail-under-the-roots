# 0411. 새 승강대 `lift` — C-6 다시 짓기·오르는 바구니(T4)·C-7 꼭대기

- 날짜: 2026-12-14
- 상태: 정했다(0331 — Claude가 명세·시험으로 정하고 보고한다). 2장 → `release/v1.1`.
- 번호: `release/v1.0`의 마지막이 0405, `release/v1.1`의 마지막이 0410이라 0411.

## 사장 말
> 지금은, 챕터2 나머지 항목들 개발하자.

명세는 `docs/chapter-2/regions.md` 수관 마을(사건 `lift` "새 승강대 — 다 같이 짓는다 → 첫 오름(T4) → 꼭대기"), `systems.md` T4 "오르는 바구니"(떠내려가는 배와 같은 틀 — 바닥은 멎고 둘레가 흐른다, 그동안 지키기), 대사는 `docs/chapter-2/script.md` C-6·C-7.

## 만든 것
| 무엇 | 어떻게 | 어디 |
|---|---|---|
| 사건 한 줄 | `lift` — 자리 수관 마을, 앞 사건 `magpie`, 끝 `Fact::Summit`, 끝나면 둥근 터(`GARDEN`)가 걷는 지도에 "보임", 열리는 것 `canopy-garden` | `ventures.rs` |
| C-6 시작 | `magpie` 뒤 옛 승강대 틀 앞의 수수에게 말을 걸면 `Meet::LiftBuild`(기록하면 `lift` 시작) → `cutscene::canopy_lift_open`: 틀로 카메라 → 세 무리가 묻고 수수가 답한다 → "다 맞았던 거네"·"다 틀렸던 거지" → 끝의 `Cue::Lift`가 오르는 바구니로 | `lore.rs` · `app/outing.rs meet_folk` · `cutscene/canopy.rs` |
| 오르는 바구니 지역 | `wild::LIFT`(20×12 — 가운데 8×6 껍질 바닥, 나머지는 허공), 층 `Layer { up: 2, fall: None }`(떨어지면 다치지 않고 오른 자리로), 자리 `PARTS`의 수관 마을. 동쪽 `4`에 수수(도르래), `P`에 내린다 | `wild.rs` |
| 지키기 | `Guard::lift`(버팀 `LIFT_STURDY` 3, `LIFT_TIME` 60초 다 버틴다 `whole`, 물결 둘 `LIFT_WAVES` — 송충이가 바구니 가장자리에서 내려와 줄을 갉고 말벌이 덮친다). 시작하면 `GuardBeat::Lift` → 수수 "하필 지금!"·"위에서 곁가지 온다!". 지키는 동안은 말 걸기·바구니 타기가 없다 | `wild.rs` · `world/wild.rs` · `app/outing.rs guard_beat` |
| 곁가지 | `wild::Lift`·`Twig`(순수 규칙): `TWIG_FIRST` 뒤 `TWIG_EVERY`마다 위에서 — 예고 `TWIG_WARN` 동안 세로 띠(띠 = 받아침), 다 차면 `TWIG_SPEED`로 아래로 쓸어 간다. 수수의 세로줄은 비킨다(`TWIG_SUSU_CLEAR`), 끝 `TWIG_QUIET_END` 전부터는 없다. 걸린 적은 쓸려 간다(통나무 수치). 위를 보고 받아치면 꺾이고, 맞으면 피해 + 아래로 `TWIG_KNOCK` | `wild.rs` · `world/lift.rs lift_tick` · `world/strike.rs` |
| 끝 | 지키기가 끝나면(털렸어도 — 줄이 둘이라 하나가 잡는다) `record_lift_part(1)` → `canopy_lift_arrive`(털렸으면 "줄 하나 갔다! …남은 하나가 잡았어" 먼저) → "(눈을 감고) 다 왔나?" → `Cue::Lift`로 꼭대기 `LIFT_TOP`(`3`) | `app/outing.rs venture_fact` |
| C-7 | 꼭대기에 서서 둘레를 볼 틈(`CANOPY_ARRIVE_WAIT`) 뒤 `Fact::Summit` → `lift` 끝 → 이어하기를 적고 `canopy_lift_top`: 남쪽 아득한 숲 위의 둥근 터로 카메라 → "저긴 뭐야?"·하미 "길이 없으니" → 마리가 떨군 끈 달린 나무 조각 → 포포 "값표네!" → 도토 "…묻는 자리 표시야". 곁에 수수·도토·하미(`World::top_crew`) | `world/canopy.rs` · `cutscene/canopy.rs lift_top` |
| 그 뒤 | 바구니가 가지 층 틀 앞(`b`) ↔ 꼭대기 매달린 바구니를 오르내린다 — 말풍선 "바구니 타기" `Interact::Lift`, 길은 기록의 함수 `lore::lift_trip` | `world/lift.rs` · `app/stage.rs` |
| 그림(코드 대역) | 오르는 바구니: 서쪽 큰 줄기의 결·곁가지·잎이 `LIFT_RISE`로 아래로 흐르고(시계는 지키는 동안만), 네 귀퉁이의 두 겹 줄, 엮은 테두리, 수수 곁 도르래(감긴 줄 = 버팀, 손잡이가 돈다). 곁가지 띠·몸. 가지 층 틀의 새 바구니, 꼭대기 매달린 바구니, 둥근 터 자리(옅은 돌 고리) | `render/canopy.rs` · `render/fx.rs` · `render/wild.rs draw_twig` |
| 글 | `canopy6_*`(열일곱)·`canopy7_*`(열넷)·`ia_lift`, 열한 언어. 일본어·간체·번체 폰트를 다시 만들었다(Ark에 없는 揺·嘎·摇은 ゆらす·吱呀·把手로) | `i18n/*` |
| 개발 줄 | "M6 새 승강대(C-6)"·"M6 오르는 바구니(T4)"·"M6 꼭대기의 둥근 터(C-7)" | `scenario.rs` |
| 시험 | `the_lift_routes_follow_the_record` · `lift_twigs_skip_susu_and_sweep_the_basket_downward` · `the_lift_ride_is_a_guard_with_caterpillars_and_wasps` · `parrying_upward_snaps_a_lift_twig` · `reaching_the_top_after_the_ride_tells_summit_once` · `susu_at_the_frame_starts_the_lift_and_the_scene_boards_it` · `lift_scenes_end_on_the_basket` | `world/tests.rs` · `cutscene/canopy.rs` |

## 정한 것
- **오르는 바구니는 따로 한 화면 지역** — 떠내려가는 배(`DRIFT`, 0365)와 같은 틀: 바닥은 멎고 둘레가 흐른다. 가지 층 지도 위를 실제로 오르게 하면(바구니가 움직이는 바닥) 충돌·카메라·적 길찾기가 다 흔들린다. 한 화면이면 지키기가 읽히고, 이미 시험한 틀을 그대로 쓴다.
- **통나무 대신 위에서 오는 곁가지** — 오르는 동안 다가오는 것은 위에 있다. 받아치는 쪽이 위(=다가오는 쪽)라 배의 통나무(옆)와 손이 다르다. 걸린 적을 쓸어 가는 수는 같게(무리를 가지 줄로 끄는 재미).
- **수수의 세로줄엔 가지가 오지 않는다** — 지킬 것이 가지에 맞아 버팀이 깎이면 플레이어가 막을 길이 없다.
- **갉는 것은 송충이, 덮치는 것은 말벌** — 연결 자리(0407)와 같은 무리. 바구니 가장자리에서 내려온다(허공에 서지 않는다).
- **털려도 끝까지 오른다** — 대사 "줄을 둘로 걸어. 하나가 가면 하나가 잡게"를 놀이로: 버팀이 다 깎이면 줄 하나가 간 것이고 남은 줄이 잡는다. 연결 자리(갉혀도 다음 자리)와 같은 너그러움.
- **지키는 동안 말 걸기 없음** — 지키는 수수에게 말을 걸면 장면이 지키기를 얼린다.
- **C-7은 그림 없이 월드 안에서** — `Step::Illust`는 PNG가 있어야 한다. 그림(`canopy_top`, 프롬프트 `docs/art/ch2-canopy-prompts.md` 5)이 오기 전엔 꼭대기에서 카메라가 남쪽 허공 위의 둥근 터 자리(`wild::far_clearing`)로 내려다본다.
- **곁에 선 사람**: 꼭대기 바구니 곁에 수수·도토·하미(장면의 화자가 보이게). 까치는 둥지에.

## 다르게 한 것
- 대본에 없는 줄 넷: 첫 오름 직전 수수 "타, 두더지 꼬마. 감는 건 내가 할 테니 넌 둘레만 봐."(바구니에 오르는 까닭), 지키기 시작의 "위에서 곁가지 온다! 띠가 다 차면 위를 보고 쳐 내!"(새 수를 장면 안에서 일러 준다 — 안내 탭 줄은 아직), 털렸을 때 "줄 하나 갔다! …괜찮아, 남은 하나가 잡았어.", 내레이션 "바구니가 꼭대기에 닿는다. 삐걱, 멈춘다."
- 대본의 "까치가 떨어뜨린다"는 장면 내레이션만 — 나무 조각(씨앗 꼬리표, 4-3의 3)은 아직 가방에 넣지 않는다(M7 잊힌 정원이 쓸 때).

## 남은 것(다음 조각)
- 장신구 "까치 고리"(떨어진 것을 멀리서 줍는다)와 장신구 셋째 칸(S7b).
- 풀린 뒤: 까치가 승강대 곁에 앉아 "떨어진 것"을 기다린다, 물가 둑의 가지 더미가 한 단 준다(흥정 값).
- C-8 돌아온 길머리(방울).
- 안내 탭 "곁가지" 한 줄(띠 = 위를 보고 받아친다) — 떠내려가는 배의 통나무 안내(`h_logs`)와 묶을지 볼 것.
- 그림: 4-1의 3·4(옛 틀·새 바구니), 4-3의 3(씨앗 꼬리표), 5(`canopy_top`)가 오면 코드 대역을 바꾼다.

## 되돌릴 자리
- 곁가지 없이 지키기만: `World::lift_tick`을 부르지 않으면(`world.rs` 틱 순서 한 줄).
- 수치: `tuning.rs`의 `LIFT_*`·`TWIG_*`.
- 털리면 다시 오르기로: `App::venture_fact`의 승강대 갈래에서 `held`가 아니면 `record_lift_part`를 하지 않고 지키기를 다시 세운다.

## 확인
- `cargo test` — 위 일곱.
- `check.sh`(fmt·clippy 넷·wasm·android·ios·test).
