# 0434. 바람 너머 — 줄지기 거미

- 날짜: 2026-12-16
- 상태: 정했다(0331). M8의 넷째 조각. `regions.md` 바람 너머의 적 표("줄지기 거미 | 5 | 줄을 쏘아 3초 묶는다(띠 — 받아치면 되감긴다)")를 따른다.

## 만든 것
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 줄지기 거미 | `Kind::Ropekeeper` — 체력 5, 두꺼비 혀(`Behavior::Tongue`)와 같은 틀(거리 두기 48~86 · 예고 0.85초 · 띠 예고 = 받아침, 0187), 닿는 거리만 `ROPE_REACH` 100(혀 64) | `species::ROPEKEEPER` · `enemy/ranged.rs lash_reach` |
| 묶기 | 줄에 맞으면 **다치지 않고** 발이 `ROPE_BIND` 3초 묶인다(흰 실 매듭 `wrap_mul`이 줄인다). 묶인 동안 걷기·회피(구르기·뛰기·웅크리기 다)는 안 되고 휘두르기·받아치기·특기는 된다. 특기는 줄을 끊는다(덩굴 덫 0422와 같은 탈출). 줄은 맞힌 틱에 거둔다(한 번 쏘아 한 번), 묶인 동안 또 맞아도 늘지 않는다 | `Player::bound` · `speed`·`start_dodge`·`start_special` · `world/strike.rs`(혀 갈래) · `world/beyond.rs tie_player` |
| 받아치기 | 날아오는 줄을 받아치면 거미가 제 줄에 감겨 `ROPE_SELF_BIND` 2.4초 멎는다(보통 받아치기 `PARRY_STUN`보다 길다 — "되감긴다") | `world/strike.rs parry_stun` |
| 자리 | 바람 너머 오르막에서만 읽는 글자 `j`(`wild::RIDGE_MOBS` — 수관 층의 `j`는 송충이): 가운데 띠 동쪽(둘째 줄 앞, 50,15)·위 띠 서쪽(셋째 줄 앞, 22,6) 둘. 고개(주인 싸움터)엔 없다 | `wild::CLIMB_ROWS` · `world/wild.rs wild_foes` |
| 그림(대역) | 몸은 작은 거미 시트 + 등에 진 줄 타래(코드), 제 줄에 감긴 동안은 몸을 두른 줄 두 가닥. 쏜 줄은 꼰 줄 한 가닥(오르막 줄과 같은 세 빛) + 끝의 올가미 고리. 묶인 플레이어는 발목을 감은 줄 두 바퀴와 늘어진 끝. 묶이는 순간 크림빛 고리·'싹둑'·흔들림(덩굴 덫과 같은 세기) | `render/ridge.rs draw_shot_rope`·`draw_keeper_rope`·`draw_bound_feet` · `render/actors.rs draw_tongue` · `render/sorted.rs` |
| 그림(2026-12-23 받음) | 몸은 받은 시트 `ropekeeper.png`(`mobs_ai.py` — 몸 15px, 등의 줄 타래가 그림에 있다)로 — 코드로 얹던 줄 타래 `draw_keeper_rope`는 걷었다. 제 줄에 감긴 동안(`State::Stunned`)은 아홉째 칸(감긴 몸), 뒤집혀 버둥대는 동안(`State::Down`)은 맞은 칸으로(아홉째 칸이 뒤집힌 몸이 아니라 감긴 몸이라서) | `tools/art/mobs_ai.py` · `art::ROPEKEEPER_ROW` · `render/actors.rs draw_enemy` |
| 안내 | "줄지기 거미"(바람 너머에 들면 — `offmap` 시작) + 그림: 줄에 발이 묶여 서 있다가 → 다음 줄을 받아치면 거미가 감긴다 → 다가가 친다 | `help.rs` `ropekeeper` · `render/help.rs pic_ropekeeper` |

- 글 3키 열한 언어(`mob_ropekeeper`·`h_ropekeeper`·`h_ropekeeper_d`). 이름은 "줄을 맡아 지키는 거미" — 프랑스어·스페인어·포르투갈어·러시아어·폴란드어는 "밧줄장이"(cordière·cordelera·cordoeira·канатчик·powroźnik), 독일어 Seilwächter, 중국어 守绳蜘蛛, 일본어 ロープ番のクモ. 러시아어·폴란드어는 플레이어에게 성별 과거형을 쓰지 않았다.
- 시험: `world::tests::ropekeeper_rope_ties_feet_and_a_parry_ties_the_keeper`(안 다친다 · 묶인 시간 · 줄을 거둔다 · 묶인 동안 제자리 · 풀리면 걷는다 · 특기가 끊는다 · 받아치면 `ROPE_SELF_BIND`) · `ropekeepers_wait_on_the_climb`(오르막에 둘, 바위 위·잠든 채 · 고개엔 없다). `the_cocoons_open_caught_and_spiderlings_come_down`은 "지키기가 부른 것은 새끼 거미뿐"으로 고쳤다(지도의 줄지기 거미는 빼고 센다).
- 개발 "M8 바람 너머: 줄지기 거미" — `offmap`을 끝낸 기록으로 가운데 띠 동쪽 끝 `3`에서(북동쪽에 하나).

## 정한 것
- **혀의 틀을 그대로**: 곧게 뻗어 오는 공격(띠 예고·닿기 전 받아치기 0258·박자 스냅의 받아칠 위협)이 이미 판정을 받은 틀이다. 다른 것은 거리와 맞았을 때 일어나는 일뿐.
- **다치지 않는다**: 명세가 "묶는다"뿐이다. 바람 너머는 떨어져도 안 다치는 곳(0431) — 위험은 "멈춰 선 채 다른 것에 맞는다"에서 온다. 혼자 만나면 묶인 3초 동안 거미는 거리를 두고 다음 줄을 겨눈다(쉬기 1.1초 + 예고 0.85초) — 묶인 채로 받아치기 연습을 하게 된다.
- **묶여도 손은 쓴다**: 걷기·회피만 막는다. 다 막으면(덩굴 덫처럼 `Recover`) 3초는 너무 길다 — 덫은 0.8초다.
- **정예가 아니다**: 앞 보고에 "정예"라 적었지만 명세 체력이 5라 정예(체력 ×3)로 하지 않았다. 띠마다 하나뿐이라 무리 속 정예 같은 자리는 된다.
- **자리 둘**: 줄 위에서 쏘면(줄 위에서 멎는 것 + 바람) 억울하다 — 줄을 건너기 전 바위 위에서 만난다. 첫 띠(배우는 곳)와 고개(주인)엔 두지 않는다.

## 다르게 한 것
- 없다. 명세의 "받아치면 되감긴다"는 그림 목록(`ch2-beyond-prompts.md` 1-2)의 "줄이 되감겨 제가 묶인다"로 읽어 거미가 멎게 했다 — 줄을 따라 끌려가는 것까지는 하지 않았다(받아친 쪽이 이득을 보는 것이 받아치기의 약속).

## 되돌릴 자리
- 수치: `tuning::ROPE_REACH`·`ROPE_BIND`·`ROPE_SELF_BIND`, 거미 `species::ROPEKEEPER`.
- 자리: `wild::CLIMB_ROWS`의 `j` 둘, 글자 표 `wild::RIDGE_MOBS`.
- 그림: `render/ridge.rs` — 그림 원본(`docs/art/ch2-beyond-prompts.md`의 줄지기 거미)이 오면 시트 줄로 바꾸고 등의 타래 코드 그림은 걷는다.
