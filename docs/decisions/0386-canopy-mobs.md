# 0386. 수관 마을 잡몹 셋 — 송충이·말벌·하늘소

- 날짜: 2026-12-11(작업) · 2026-12-14(합침)
- 상태: 정했다(0331 — Claude가 명세·시험·스크린숏으로 정하고 보고한다). 2장 → `release/v1.1`.
- 번호: 같은 날 `release/v1.0`의 PR #44가 0385(웹판 시작 실패 안내)를 써서 0386.

## 사장 말
그림 세 장(`docs/art/ch2-canopy-prompts.md` 1-1~1-3)을 글 없이 보냈다 — 받은 그림을 게임에 넣는다.
> 지금은, 챕터2 나머지 항목들 개발하자.

## 만든 것
| 무엇 | 어떻게 | 어디 |
|---|---|---|
| 그림 셋 | 받은 원본을 ✦ 지우고(`strip_logo.py`) `MOBS` 한 줄씩: 송충이 24칸(키 9)·말벌 32칸(키 16, 날개까지)·하늘소 32칸(키 20, 더듬이까지). 말벌·하늘소는 외곽선을 덜 벗긴다(`strip` 4 — 8이면 더듬이·띠가 지워졌다). 일곱째 칸(`SPECIAL`)은 송충이 = 실에 매달림, 말벌 = 침이 박힘, 하늘소 = 등을 보임 | `tools/art/mobs_ai.py` → `caterpillar.png`·`wasp.png`·`longhorn.png`, `art::CATERPILLAR_ROW`·`WASP_ROW`·`LONGHORN_ROW`(`BIG_ONLY` + 14~16) |
| 송충이 | 체력 1, 떼로(줄기 속에 여덟). 잠든 동안은 머리 위 `CATER_HANG` 34px에 **실에 매달려** 있고(안 맞는다 `Enemy::hanging`), 밑으로 `CATER_DROP_NEAR` 40px 안에 들면 `Entry::Drop`으로 내려와(`CATER_DROP_TIME` 0.45초) 그대로 돌진한다. 실은 크림색 1px, 내려오는 동안 옅어진다 | `Kind::Caterpillar` · `species::CATERPILLAR` · `render/actors.rs draw_enemy` |
| 말벌 | `Behavior::Swooper`(거리 44~80을 두고 맴돌다 곧게 찌른다 — 띠 예고 0.5초, 받아친다). 날기 때문에 바닥 함정·솟구치기가 안 닿는다(박힌 동안은 닿는다). 비켜서 벽·줄기에 박히면 `WASP_STUCK` 1.4초 버둥 — 칠 때. **하나가 깨면 `WASP_RALLY` 96px 안의 무리가 함께 깨고, 찌르기는 한 번에 하나** — 누가 겨누거나 찌르는 동안 나머지는 `WASP_TURN_GAP` 0.5초씩 미룬다 | `Kind::Wasp` · `World::wasp_turns` · `Enemy::hold_turn`·`turn_due` |
| 하늘소 | 체력 6, 무겁다(`knock_mul` 0.35). **느리게 돈다**(`LONGHORN_TURN` 1.6 rad/s — 겨눈 쪽과 0.9 안쪽이 될 때까지 걷지 않는다). 예고 0.7초 뒤 들이받아 **`LONGHORN_SHOVE` — 세 칸쯤 밀어낸다**(가지 끝이면 허공으로 — 밑동 잎 더미, 다치지 않는다 0384). 밀친 뒤 쉬는 동안(1.6초)은 등을 보이는 칸. **뒤(`LONGHORN_REAR_COS` -0.3 너머)에서 친 타는 `LONGHORN_REAR_MUL` 두 배** | `Kind::Longhorn` · `melee.rs turn_toward` · `Enemy::receive` · `world/strike.rs hit_player`(`shove`) |
| 배치 | 지역 표 기호가 다 찼으니 **수관 층에서만 읽는 글자** `wild::CANOPY_MOBS`(`j` 송충이·`z` 말벌·`d` 하늘소 — 다른 지역에선 그 글자가 다른 뜻). 줄기 속 송충이 여덟, 가지 층 동쪽 가지 끝 말벌 셋, 너른 가지 셋에 하늘소 하나씩 | `wild.rs` · `world/wild.rs wild_foes(p, region)` |
| 이름 | 열한 언어 `mob_caterpillar`·`mob_wasp`·`mob_longhorn` | `src/i18n` |
| 안내 | "하늘소의 등"(들이받아 멀리 민다 · 느리게 돈다 · 등은 두 배 · 쉬는 동안 등을 보인다) — 그림은 밀려나기 → 쉬는 틈에 다가가 등을 친다 → 돌아선다. `fall`이 시작되면 열린다 | `help.rs` `longhorn` · `render/help.rs pic_longhorn` |
| 개발 줄 | "M6 잡몹: 말벌·하늘소"(가지 층 `2`) — 송충이는 "M6 수관 마을: 줄기 속" | `scenario.rs` |

## 정한 것과 까닭
- **송충이는 '떨어지는 적'**: 줄기 속은 좁고 어둡다(0384) — 앞에 보이는 적보다 머리 위가 읽힘이 새롭다. 매달린 실이 1장 거미줄과 다르게 **위로 길게**(140px) 뻗어 "위에서 온다"를 미리 알린다. 내려오는 동안은 안 맞아(1장 `Entry::Drop`과 같은 규칙) 밑을 지나며 미리 휘두르는 것은 통하지 않는다.
- **말벌은 번갈아**: 셋이 한꺼번에 찌르면 띠 셋이 겹쳐 받아치기를 고를 수 없다. 시험 `wasps_take_turns`가 한 번에 하나를 본다. 깨는 것도 함께 — 하나만 깨고 둘이 자면 "번갈아"가 보이지 않았다(시험이 처음에 그것으로 실패했다).
- **하늘소의 밀치기는 피해 1 + 멀리**: 수관 마을의 위험은 허공(0384)이다. 세게 때리는 것보다 "가지 끝으로 밀린다"가 이 지역다운 무서움이고, 떨어져도 다치지 않으니 억울하지 않다. 대신 느리게 도는 몸과 두 배인 등으로 "돌아서 치기"를 가르친다 — 콩이 등딱지(앞은 튕김)·풍뎅이(앞 발톱 튕김)와 겹치지 않게 **앞을 막지는 않는다**.
- **개발 시작 `2`를 옮겼다**: 처음 자리는 말벌 둥지 한가운데라 가만히 서면 3.4초 만에 쓰러졌다(스크린숏). 둥지에서 열두 칸 서쪽 — 걸어 들어가며 깨운다. 실제 길(`1` 줄기 구멍)은 그대로.

## 다르게 한 것
- 프롬프트의 키(송충이 9·말벌 13·하늘소 14)와 달리 말벌 16·하늘소 20으로 줄였다 — 그 값은 **더듬이·날개를 뺀 몸** 기준이었고 `body_h`는 남는 실루엣 전체라서, 13·14로 줄이면 몸이 호박벌보다 작아 보였다.

## 되돌릴 자리
- 수치는 모두 `tuning.rs`의 `CATER_*`·`WASP_*`·`LONGHORN_*`, 종 수치는 `species.rs`.
- 배치는 지도의 `j`·`z`·`d`(`TRUNK_ROWS`·`BOUGHS_ROWS`) — 지우면 그 적이 없다.
- 그림 크기는 `mobs_ai.py` 세 줄의 `body_h`·`strip`.

## 확인
- 시험 넷: `canopy_mobs_sit_on_their_layers` · `caterpillar_drops_on_its_thread_when_you_pass_under` · `wasps_take_turns` · `longhorn_shoves_three_cells_and_its_rear_is_soft`.
- 웹 개발판 스크린숏: 줄기 속에서 실에 매달린 송충이 → 밑을 지나면 내려와 덮침 · 가지 층에서 말벌이 맴돎 · 하늘소의 띠 예고 → 들이받기 → 가지 끝 허공으로 밀림.
