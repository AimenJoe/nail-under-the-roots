# 0435. 2장 QA(ed16895 기준) 고치기 — 일곱 가지, 정할 것 둘은 남김

- 날짜: 2026-12-16
- 상태: 고쳤다(1~7). 8·9는 정할 것으로 남긴다(아래). QA는 다른 세션이 `ed16895`(0434까지)를 보고 냈다.
- 재현 시험 이름은 QA가 준 이름 그대로다. 고치기 전 코드에서는 실패하는지도 봤다(1번 도랑은 지도를 되돌려 실패를 봤다).

## 고친 것
| QA | 무엇이 문제였나 | 어떻게 고쳤나 | 시험 | 되돌릴 자리 |
|---|---|---|---|---|
| 1 [높음] 0429 | 나루 쪽 숨은 길(`v`)로 도랑에 나오면 큰 물길 북쪽 둑(`6`)에 섰는데, 큰 물길은 지을 때마다 다시 차 있어 물목 `}`(22,15)·나가는 길목 `yy`에 못 닿았다. 쓰러져도·이어해도 그 자리 | 도착 자리 `6`을 큰 물길 **남쪽** 마당 서쪽 끝(5,14)으로 옮겼다. 땅속 물길 구멍 `<` 바로 아래 기슭이라 "기어 나온 자리"로 읽히고, 마당이라 물목·나가는 길에 늘 닿는다 | `qa_drain_arrival_in_the_ditch_can_walk_out`(선 자리에서 걸어 닿는 칸에 물목 곁·`yy`가 있나) | `wild.rs DITCH_ROWS` 11·14줄의 `6` |
| 2 [중간] 0423 | 쓰러져 다시 서면(`wild_respawn`) 싹·덩굴 벽·떨어지는 도토리·어치가 걷은 가림막이 남은 채 다시 싸웠다 | `World::grove_respawn` — 싸움터를 처음으로(`grove_reset`) + 어치가 걷은 가림막을 지도의 처음 모습대로 다시 편다. 묻힌 도토리는 남긴다(떠날 때의 `grove_reset`과 같은 규칙) | `qa_jay_grove_resets_when_you_fall` | `world/jay.rs grove_respawn`, `wild_respawn`의 한 줄 |
| 3 [중간] 0434 | 달리던 모모·도토는 줄에 묶여도 `start_jump`로 빠져나갔다(턱의 `start_drop`도) | 묶이면 `tick_run`이 달리기를 끝내고 선다(대기는 돈다). 묶인 동안은 턱으로 내려뛰지 않는다(`Player::ledge`가 비어 있다) | `qa_bound_runner_cannot_jump_away` | `player/run.rs tick_run` 첫 줄, `player/mod.rs`의 `ledge` |
| 4 [중간] 0432 | B-1은 턱 `2`(18,29)의 40px 안에서만 열려, 줄 앞 바위(21,29)로 바로 오르면 안 열렸다 → 모모·안내·B-2가 다 막혔다 | B-1이 턱·**첫 줄 앞 바위**(`first_rope`의 가까운 끝)·**줄 위**에서도 열린다 | `qa_first_rope_can_be_crossed_without_opening_offmap` | `world/beyond.rs beyond_tick`의 `near` |
| 5 [낮음] 0434 | 줄 위에서 묶이면 묶임 3초 > 바람 틈 1.7초라 반드시 떨어졌다 | 줄 다리·허공 위에서는 줄지기의 줄이 묶지 않는다(튕겨 나가기만 — `recoil`도 없다). 바위에서 묶인 채 밀려 떨어지면 디딘 턱에서는 풀린 채 선다 | `qa_ropekeeper_on_rock_ties_you_mid_rope` | `world/beyond.rs tie_player` 첫 줄, `world/canopy.rs start_air_fall`의 `bound = 0` |
| 6 [낮음] | 어치를 달랜 뒤 동행 도토와 참나무 곁의 도토(`A`)가 둘 | 기록이 불러 세운 동행(`World::companion_lore`)은 기록이 더는 부르지 않으면 물러난다(`sync_companion`). 개발 줄이 손으로 세운 동행은 그대로 — 언덕의 모모(지키기 뒤)·물가의 콩이(다루 뒤)도 같은 규칙으로 물러난다 | `qa_only_one_doto_after_the_jay` | `World::companion_lore`, `sync_companion` 앞부분 |
| 7 [낮음] G-4 | `KeeperCalm`이 토리가 가지에 닿기 전에 나가 G-4가 빈 가지를 비췄다 | 물러난 순간엔 떨어지는 것·벽만 걷고(`settle`), `KeeperCalm`(→ `jay` 끝·G-4)은 토리가 참나무 가지에 앉는 틱에 한 번(`jay::Grove::told`, `World::jay_told`). 다시 지을 때 이미 풀린 기록이면 `told`도 켠다 | `qa_tori_is_on_the_branch_when_g4_starts` | `world/jay.rs jay_phase`·`jay_told`, `jay.rs Grove::told` |
| 재확인 [낮음] | 7번 고침이 만든 틈: 물러난 토리가 가지로 날아가는 사이(약 1초, `KeeperCalm` 전)에 쓰러지면 어치는 처음 체력으로 다시 서는데 `Grove::calm`은 참으로 남아, 다시 이겨도 `settle`·`grove_rebuild`가 안 돌아 덩굴 벽이 안 걷혔다 | `grove_respawn`이 `calm && !told`이면 `calm`을 되돌린다(아직 끝나지 않은 싸움) | `qar_falling_during_the_perch_flight_keeps_the_fight_consistent`·`qar_rematch_after_falling_mid_flight_settles_the_grove` | `world/jay.rs grove_respawn` 첫 줄 |

## 정할 것(멈추고 남김)
- **8. 두두의 깃(바람 ×0.5)을 끼면 고개 바람을 버틴다.** 바람 너머의 줄 놀이(바람 틈에 건너기, 0431)가 장신구 하나로 거의 사라진다.
  고를 것: (가) 그대로 — 언덕 주인을 이긴 상으로 바람 너머가 쉬워지는 것도 맞다 · (나) 고개 바람(`Wind::gaps`)만은 깃을 덜 받는다(예: ×0.8) ·
  (다) 고개 바람은 깃을 안 받는다. Claude는 (나)에 기운다 — 깃의 뜻(바람에 덜 밀린다)은 남기고 줄 틈을 읽는 놀이는 지킨다. 자리는 `world/wild.rs` 896줄 `stats.wind`.
- **9. `ventures.rs` 403~409: 한 자리의 사건이 다 끝나면 걷는 지도의 그 자리를 `Know::Done`으로 올린다.** 지금 바람 너머 표엔 `offmap`·`caught`만 있어 `caught`만 끝나도 Done이 되고,
  `raise`는 내리지 않아 뒤에 사건(`gather`·조청 할배·`bridge`)을 더해도 Done이 남는다(개발판 기록에만 생긴다 — 운영판엔 아직 2장이 없다).
  고를 것: (가) M8의 남은 사건을 표에 먼저 올려 두고(빈 사건), 다 만든 뒤에 판정 · (나) Done을 기록에 적지 않고 그때그때 사건 표로 계산 · (다) 개발판 기록은 버린다고 보고 그대로.

## QA의 "그 밖(추정)"
사마귀 첫 칼 받아치기 뒤 둘째 칼, 덩굴 덫 셋 잇달아 묶음, B-2 고치 56px 밖으로 돌아 `caught` 없이 위 띠 — 이번엔 보지 않았다(다음 조각 전에 본다).
