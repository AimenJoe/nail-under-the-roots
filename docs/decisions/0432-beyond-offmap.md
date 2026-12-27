# 0432. 바람 너머 — `offmap`(B-1 라미 지도의 끝)과 고개 밑의 모모

- 날짜: 2026-12-15
- 상태: 정했다(0331). M8의 둘째 조각. `script.md` B-1 · `maps.md` "바람 너머 ①" · `systems.md` S5 "줄"을 따른다.

## 만든 것
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 사건 `offmap` | 바람 너머 자리, `stone` 뒤. 오르막의 첫 줄 앞 `2`에서 `BEYOND_ARRIVE_R` 40px 안에 처음 서면 `AdvEvent::BeyondArrive` → 시작·B-1. 첫 줄을 건너 맞은편 바위(줄 끝 너머 `BEYOND_ACROSS_R` 40px 안, 걸어서 · 허공·줄 칸이 아닐 때)에 서면 `Fact::Crossed` = 끝 | `ventures.rs` · `world/beyond.rs beyond_tick`·`first_rope` |
| B-1 장면 | 카메라가 첫 줄 가운데로 → 라미 지도의 끝 · 포포가 줄을 만진다("할매 실은 붙잡는 실이었어. 이건… 막는 실이야.") → 고개 밑의 모모로 → 돌아온다 | `cutscene/beyond.rs offmap` |
| 건넌 뒤 한 줄 | 포포가 "바람이 잦아들 때만 건너는 거야"를 한 번 더 — 규칙의 말 | `cutscene::beyond_crossed` |
| 고개 밑의 모모 | 오르막 위 띠의 야영 곁 `Q`(56,5)에 `offmap` 시작부터 `gather` 전까지. 말을 걸면 두 줄을 번갈아 | `lore::STANDS` · `MOMO_PASS_MARK` · `Meet::MomoPass` · `beyond_momo_chat` |
| 안내 "줄" | 잦아들 때 건넌다 · 떨어지면 디딘 바위로 — 그림은 바람 부는 동안 기다렸다 잦아들면 건너는 Naïl(`pic_rope`). `offmap`을 시작하면 열린다 | `help.rs` `rope` · `render/help.rs` |

- 글 15키 열한 언어(`beyond1_*`·`beyond_cross`·`momo_b1/2`·`h_rope*`).
- 시험: `world::tests::the_first_rope_opens_beyond_and_crossing_it_ends_offmap`(어귀에선 안 열림 · `2`에서 한 번 · 모모가 선다 · 잦아든 틈에 건너면 맞은편 바위에서만 끝) · `lore::tests::momo_waits_below_the_pass_from_offmap`.

## 정한 것
- **끝 = 첫 줄을 건넌 때**: B-1이 "첫 줄 앞"에서 줄을 만지는 장면이고, 대본의 다음 장면 B-2는 가운데 띠의 걸린 사람들이다. 첫 줄을 건너는 일이
  곧 "줄 건너기를 배웠다"이므로 그 순간을 끝으로 — 따로 할 일을 더 두지 않았다.
- **줄 위·허공 위에서는 끝나지 않는다**: 줄 끝을 밟자마자 끝내면 떨어지는 중에 장면이 끼어들 수 있다. 바위를 디딘 때만.
- **모모는 장면에서 걷지 않고 서 있다**: 위 띠 고개 밑(야영 곁)은 오르막 끝이라 지금 닿을 수 없다 — 카메라가 비추기만 하고, 닿으면 말을 건다.
  `gather`(B-3)에서 사람들이 모이면 그 장면이 모모를 받는다.

## 다르게 한 것
- **대본에 없는 줄 셋**: 건넌 뒤 포포 한 줄, 고개 밑 모모 두 줄. 규칙을 말로 한 번 더 굳히고, 닿은 모모가 말이 없으면 비어 보여서.
- **안내 "줄"을 이 조각에**: 0431(줄 건너기)에서 빠뜨렸다 — 사건이 열리는 때로 잠갔다.

## 되돌릴 자리
- 여는 거리·건넌 거리: `tuning::BEYOND_ARRIVE_R`·`BEYOND_ACROSS_R`. 여는 자리: `world/beyond.rs ROPE_FIRST_MARK`.
- 모모 자리: `wild::CLIMB_ROWS`의 `Q`, 머무는 때: `lore::STANDS`의 모모 줄.
- 장면 글: `i18n` `beyond1_*`.
