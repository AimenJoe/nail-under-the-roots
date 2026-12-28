# 0424. 잊힌 정원 — 건네받은 자리(G-5 `handover`)와 풀린 뒤의 토리

- 날짜: 2026-12-15
- 상태: 정했다(0331). 0423(어치 토리 A·B) 다음 조각 C. `regions.md` 4장 사건 표 `handover` · "풀린 뒤", `script.md` G-5.
  다음은 G-6 `stone`(방울과 돌, 길 `garden-beyond`)·G-7 길머리 선물(어치의 도토리).

## 무엇
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 사건 | `handover`: 자리 GARDEN · `jay` 뒤 · 끝내는 일 없음(앱이 만남으로 끝낸다) · 끝나면 바람 너머 = 소문(명세 `stone` 칸 "바람 너머 = 소문은 handover에서"). `jay`가 끝나는 순간 시작(G-4 앞) — `trail` → `yards`와 같은 꼴 | `ventures.rs` · `App::venture_fact` |
| 사람 | `handover` 하는 중부터 도토가 참나무 서쪽 `A`에(제 도토리를 기다린다). 끝나면 라미가 참나무 동쪽 `C`에. 토리는 표에 서지 않는다 — 가지 위의 주인(`Folk::Tori`, 두두와 같은 꼴) | `lore::STANDS` · `wild.rs` GARDEN 지도 |
| 말 걸기 | 정원 갈래 한 곳: 하는 중이면 도토·토리 누구든 `Meet::Handover` → G-5 → `handover` 끝. 그 뒤 토리 `ToriChat`(흘끗 + 한마디 둘을 번갈아) · 라미 `RamiGarden`(둘을 번갈아) · 도토 `DotoChat`(묻은 도토리 한 줄) | `lore::meet`·`record_meet` · `App::meet_folk` |
| 토리에게 닿기 | 가지 `&`는 밑동 둘레 벽 너머라 걸어 닿는 땅에서 멀다 — 말 거는 자리는 가지 아래 `TORI_TALK_BELOW`(밑동 앞), 말풍선은 몸 머리 위 | `World::tori_calm_at` · `interactable`·`interact_anchor` |
| 흘끗 보기 | 가지에 앉은 토리는 `TORI_COUNT_TURN`마다 좌우를 번갈아 본다(줄을 센다). 손님이 `TORI_GLANCE_NEAR` 안이면 `TORI_GLANCE_EVERY`마다 `TORI_GLANCE_HOLD` 동안 손님 쪽 | `jay::glances` · `World::jay_phase` |
| 묻은 도토리 | G-5 뒤 북쪽 담 밑 `Z`에 흙 둔덕 + 깍정이(묻힌 도토리 그림 `den.png` 칸 — 없으면 코드). 터지지 않는다, 막지 않는다 | `lore::ACORN_MARK`·`acorn_buried` · `World::acorn_mound` · `render/jay.rs draw_buried_acorn` |
| G-5 장면 | 라미가 숨차게 온다 → 토리가 부르고 라미가 받아 적는다 → 지도에 선 → "다 한 군데로 모여" → 카메라가 담 밑으로, 도토가 묻는다 → "적을 거야" | `cutscene/garden.rs handover` |
| 그림 자리 | 일러스트 `garden_handover`(자리를 부르는 어치와 받아 적는 라미)는 아직 없다 — 월드 안 카메라로 대신하고, 장면 함수의 `// 그림 자리` 두 곳에 `cut_to`를 끼울 자리를 남겼다(C-7과 같은 방식) | 같은 곳 doc |
| 씨앗길 | 걷는 지도: G-5 뒤 언덕·물가·수관·정원에서 바람 너머 아래의 고개 `SEED_PASS`로 모이는 풀빛 점선 넷 + 18px마다 씨앗 점 + 고개의 작은 동그라미. 걷는 길이 아니다(띠 없음) | `atlas::Lore::seeds`·`SEED_ROADS` · `render/atlas/paper.rs` 6½ |
| 글 | G-5 열다섯 줄 + 토리 둘·흘끗 하나·라미 둘·도토 하나, 열한 언어. 토리의 성별은 정하지 않는다 — 러시아어·폴란드어는 과거형 대신 "Проверено"·"Sprawdzone", 포르투갈어는 관사 없이 "Tori" | `i18n` |

## 정한 것
- **도토가 G-5를 연다**: 명세 "도토와 어치의 말 → 라미가 지도를 들고 온다". 라미는 처음부터 서 있지 않고 장면에서 온다 — 그래서
  하는 중엔 도토(와 가지 위 토리)만 말을 받는다. 라미는 끝난 뒤에 남아 지도에 이름을 단다.
- **흘끗은 고개만**: 몸을 날리지 않는다(풀린 주인은 싸우지 않는다). 좌우 번갈아 = 줄 세기, 가끔 손님 쪽 = 흘끗 — 대사에도 "흘끗" 한 줄.
- **씨앗길은 그림만**: 고개(바람 너머)로 가는 길은 G-6 `stone`의 `garden-beyond`가 연다. 여기선 "저기구나"만.
- **가지 위의 토리는 참나무 앞에 그린다**: 풀린 토리는 날지도 맞지도 않아 그리기가 "땅속"(둔덕만, 낮은 정렬)으로 보냈다 — 참나무에 가려 안 보였다. `render/sorted.rs collect_enemies`가 앉은 토리(`Kind::Jay` + `spent`)를 먼저 받아 정렬 키에 `TORI_TALK_BELOW`를 더하고, 가지 위라 발밑 그림자·그림자 패스는 뺀다. 둥지 `&`도 오른쪽 가지 끝(열 51)으로.
- 간체의 "地图边缘"은 "地图的边上"으로 — 缘은 Ark에 없고 간체 전용이라 Cubic에서 빌리지 않는다(빌린 斜·概는 간체·번체 모양이 같다).

## 다르게 한 것
- 명세의 일러스트를 월드 안 카메라로 대신했다(그림이 오면 끼운다).
- 대본의 지문 "라미가 지도판을 메고 숨차게 온다"를 내레이션 한 줄(`garden5_n0`)로 읽게 했다.

## 되돌릴 자리
- 말 거는 자리·흘끗 주기: `tuning.rs` `TORI_*`.
- 도토·라미·도토리 자리: GARDEN 지도의 `A`·`C`·`Z`.
- 씨앗길 꺾는 점: `atlas::SEED_ROADS`·`SEED_PASS`.
- 개발 줄: "M7 잊힌 정원: 건네받은 자리(G-5)".
- 시험: `lore::tests::the_handover_follows_the_jay_and_ends_on_a_word` · `world::tests::calm_tori_sits_on_the_oak_and_glances_at_guests` ·
  `cutscene::garden::tests::g5_rami_writes_down_what_tori_calls` · `atlas::tests::seed_roads_meet_at_one_pass_after_the_handover` ·
  `jay::tests::tori_glances_only_now_and_then_and_only_when_near`.
