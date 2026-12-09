# 0363. 물가 숲 잡몹 — 물방개

- 날짜: 2026-12-09
- 상태: 정했다(0331 — 무엇을 어떻게는 Claude가 정하고 보고). 명세는 `docs/chapter-2/regions.md` 잡몹 표 "물방개 | 3 | 물 칸에 잠겼다가 곁의 땅으로 솟는다(솟는 동안 안 맞는다)". 그림은 0359에서 받은 `diving_beetle.png`(칸 8 = 잠김).
  첫 판을 짠 뒤 사장이 "스펙 저렇게 괜찮은거야?"라고 물어 KB에 비춰 다시 보고 고친 판이다(아래 "다르게 한 것").
- 코드:
  - 종 `Kind::DivingBeetle` · `species::DIVING_BEETLE`(체력 3, 땅 걸음 22 — 느리다, `trigger` 64, 예고 0.55, 뛰기 0.42, `rest` 1.5, 내려앉는 둘레 12) · `Behavior::Diver`.
  - 흐름(`src/enemy/diver.rs`): 잠김 `State::Under`(물 칸 안에서만 `DIVER_SWIM_SPEED`로 헤엄 — 물 밖으로 나가는 걸음은 한 축씩 버린다, `swims_at` = 물 칸이고 막히지 않음, 깊은 물 `:`은 막는 칸이라 못 들어간다)
    → `DIVER_UNDER_MIN` 뒤 가까우면 물속 웅크림 `Crouch`(청설모·거미와 같은 원판 예고) → `Leap`(땅으로 솟아 덮친다 — `Event::Dive`로 물보라·철썩)
    → 내려앉으면 `Rest` 1.5초 버둥 → `Keep`(`tick_wade`: 가장 가까운 물 칸으로 기어간다) → 물 칸이면 잠김.
  - 안 맞는 때: `Enemy::submerged`(자는 동안·잠김·물속 웅크림·솟는 중) — `hittable`이 본다. 그림은 잠긴 칸 + 물결(`render/actors.rs draw_diver_ripples`, 웅크리면 빨리·거품), 그림자 없음.
  - 물속을 친 타: `Enemy::splash_by` → `Struck::Splashed{flushed}` — 피해 없이 물만 튄다(물보라·고리·철썩, `world/strike.rs`).
    강타·솟구치기·여는 타(`crush`)면 `flushed` — 놀라 튀어나와 `State::Down`(`DIVER_FLUSHED` 1.6초, 뒤집힘 칸) → `Rest` → 물로.
  - 지도 글자 `;`(`wild::DIVER_MARK`, `map.rs` — 다른 지도 어디에도 안 쓰는 글자). 그 칸은 웅덩이 물로 굽는다(`World::build_wild`가 `pools`에 더한다).
    ① 마른 개울 가운데 작은 웅덩이 하나 · ② 나루 북쪽 기슭의 얕은 물 하나.
  - 그림 `art::DIVING_BEETLE_ROW`(`BIG_ONLY + 13`) · `BIG_SHEETS` 한 줄(24칸).
  - 글 `mob_diving_beetle`(열한 언어 — 간체 `龙虱`·번체 `龍蝨`로 폰트를 다시 만들었다).
- 시험: `enemy::tests::diving_beetle_surfaces_onto_land_and_goes_back`(일찍 안 솟는다 · 웅크림·솟기 동안 안 맞는다 · 땅에서 맞는다 · 물로 돌아가 잠긴다), `…diving_beetle_splash_and_flush`(발톱은 물만 · 강타는 끌어내 뒤집는다 · 그 뒤 맞는다), `scenario::tests::ch2_dam_and_ferry_are_walkable_but_deep_water_stops`에 물방개 칸 = 얕은 물.
- 개발: **"M5 잡몹: 물방개"**(마른 개울 서쪽 기슭에서 동쪽 웅덩이로).

## 왜
한 줄 명세의 "물속에선 안 맞는다"는 그대로 두면 **한 바퀴의 대부분이 무적**이다. KB `concepts/enemy-attack-rhythm.md`(예고 … 맞음 … 쉼의 쉼이 공략의 자리)와 `ranged-boss-for-melee-player.md`(이미 배운 동작으로 새 위험에 대응하게 — "배운 게 쓸모 있다")에 비추면, 기다리기만 하는 싸움이 되고, 물속을 친 발톱이 그냥 지나가면 "헛쳤다/버그"로 읽힌다(`enemy-chase-pathfinding-for-action-games.md` — 그림이 거짓말하면 억울함). 그래서 셋을 더했다: **어디에 내려앉든 남는 틈**, **물속을 치면 물이 튄다**, **강타·솟구치기로 끌어낸다**.

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 땅의 틈 | 내려앉으면 어디든(물 위여도) 1.5초 버둥(맞음 칸) 뒤 물로 기어간다 | 물가에 선 플레이어에게는 물방개가 물 바로 곁에 내려앉아 "물로 돌아가는 길"이 없다 — 버둥이 늘 남는 틈. 실제 물방개도 땅에선 서툴다 | `DIVING_BEETLE.rest`, `species.rs` |
| 처음 만남 | 잠긴 채 시작해도 `DIVER_UNDER_MIN`(1.2초)이 지나야 솟는다 | 깨자마자 덮치는 매복은 처음 보는 적에 예고 0.55초 — 읽기 전에 맞는다 | `Enemy::new`의 `Under { time: 0.0 }` |
| 헤엄 | 물 칸 안에서만, 땅 걸음의 두 배 반 | 물에서는 빠르고 땅에서는 느린 대비가 "땅으로 끌어내라"를 말한다 | `DIVER_SWIM_SPEED` |
| 놓는 자리 | 읽을 것 곁에는 두지 않는다(① 북쪽 웅덩이 `x`에서 뺐다) | 읽는 동안은 입력이 멈춘다(`wild::Reading`) — 그 사이 덮치면 억울하다 | `WATER_ROWS`·`FERRY_ROWS`의 `;` |

## 다르게 한 것(명세에 없던 것)
| 것 | 명세 | 한 것 | 되돌릴 자리 |
|---|---|---|---|
| 물속을 치면 | (없음 — 안 맞는다) | 피해 없이 물보라·고리·철썩(`Struck::Splashed{flushed: false}`) | `Enemy::splash_by`, `world/strike.rs` |
| 끌어내기 | (없음) | 강타·솟구치기·여는 타로 물을 치면 놀라 튀어나와 1.6초 뒤집힌다 — 기다리지 않고 공략하는 길 | `splash_by`의 `flushed`, `DIVER_FLUSHED` |
| 솟는 동안 | 안 맞는다 | 그대로 — 물속 웅크림까지 안 맞는다(물 밖으로 나오기 전) | `Enemy::submerged` |

## 남은 것
- ~~끌어내기를 아무도 알려 주지 않는다~~ → 안내 한 줄 "물속의 적"(`help.rs` id `diver`, 그림 `Pic::Diver` — 그냥 치기 둘은 물만 튀고, 모아 강타하면 끌려 나와 뒤집혀 버둥·별). 열리는 때는 **물가 숲 야영 자리에 닿은 기록**(`c2.place.water` ≥ 감) — 물방개가 있는 웅덩이는 들어서는 어귀의 야영 자리보다 안쪽이다. 사건(`dry`)으로 걸지 않은 것은 미루를 만나기 전에도 물방개를 만날 수 있어서. 물 그림은 안내 그림과 몸 둘레가 같은 함수(`actors::diver_ripples`)를 쓴다. 개발 "M5 잡몹: 물방개"는 그 기록을 얹는다(`prep_c2_water_been`).
  - 수다 한 줄은 아직 — 언덕의 수다 표에는 물가 숲 줄이 없고, "곁의 지도 글자"(`When::Near`)는 깨어난 적이 곁에 있으면 멈춰서(물방개는 다가가면 깬다) 이 일에 맞지 않는다. 물가 숲 수다(plan.md "물 발자국·수다")를 쓸 때 `When::Won` 줄로.
- 소리: 잠기기·솟기·물을 친 것이 모두 꼬리 치기와 같은 `Splash` — 판정 설문에서 귀로 본다.
- 끌려나온 뒤집힘 칸은 원본의 "뒤집힘"(칸 7)이라 땅에서 버둥(칸 6)과 갈린다 — 실제 화면에서 둘이 읽히는지 설문에서.
