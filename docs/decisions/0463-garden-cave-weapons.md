# 0463 — 정원 돌담 굴의 무기 넷

- 날짜: 2026-12-18
- 상태: 정했다(0331에 따라 Claude가 정하고 보고). 틀은 0458(수관 굴의 무기)·0452(물가 숲)·0358(언덕), 굴은 0461(돌담 굴), 그림 주문 `docs/art/chapter-2-item-prompts.md` G8(아직 안 받음 — 칸 32~35는 비었다).
- 코드: 무기 표 `equipment::WEAPONS` 32~35(`SCYTHE`·`GOO`·`CLOD`·`CUP`, 열쇠 `weapon.scythe`·`weapon.goo`·`weapon.clod`·`weapon.cup`),
  주는 곳 새 `garden_weapon`, 앱 `App::cave_cleared`가 `errands::GARDEN_CAVE_KEY`로 고른다, 포포의 말 `cutscene::hill_cave_back`(무기마다 한 줄 `cave_gift_*`).
  솜씨 `moveset::Knack`에 넷: `Echo`(손 타격이 맞힌 적에게 `SCYTHE_ECHO` 뒤 둘째 날 — `world::toss::Nick`·`tick_nicks`)·`Goo`(마무리·강타가 맞힌 걷는 적 자리에 끈끈한 자국 — `Goo`·`spread_goo`·`tick_goo`, 그림 `render/vines.rs draw_goo`)·
  `Lob`(탄이 포물선으로 적·벽을 넘어 닿는 거리 끝에서 터진다 — `Shot::lob`, 그림 `render/actors.rs draw_clod`)·`Ring`(마무리·강타가 둘레를 바깥으로 민다 — `World::cup_ring`).
  월드 `World::resolve_strike`(손 타격만)·`World::fly`. 그림 `gear.png` 칸 32~35는 비워 두었다(`art::GEAR_H` 0 — 옛 코드 그림).
- 개발 줄: "무기 비교"(Naïl·모모의 새 무기가 가방 맨 끝에)·"무기 비교: 도토"(진흙 덩이)·"무기 비교: 콩이"(깍정이 투구), "떨어지는 것 확인"(무기 서른다섯 — 열여덟씩 두 줄), "M7 잊힌 정원: 돌담 굴"(첫 완주에 그 캐릭터의 무기).
- 시험: `equipment::tests::region_weapons_one_per_character`(정원 넷 — 캐릭터마다 하나·겹치지 않음·솜씨·넉백·터짐 넓이),
  `world::toss::tests::the_scythe_cuts_twice`·`the_goo_finisher_leaves_slime_that_slows_foes`·`the_clod_sails_over_the_front_foe_and_splats_at_the_end`·`the_cup_finisher_rings_and_pushes_the_crowd`,
  `cave_back_hands_over_the_hill_weapon`에 넷, `gear_cells_match_the_sheet`(칸 서른여섯).

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 무엇에서 | 그 굴에서 만나는 것들의 몸: 사마귀 낫·민달팽이 끈끈이·돌담 밑 진흙·참나무 깍정이 | 앞 세 지역과 같은 틀 — 굴의 잡몹(사마귀·민달팽이)과 정원의 흙·참나무. `regions.md`에 정원 굴의 무기 이름이 없어 이 틀로 지었다 | `equipment::garden_weapon` |
| 사마귀 낫 발톱(Naïl) | 기본 발톱 3연타(스윙 +0.02초·닿는 거리 +1px·앞 두 타 넉백 ×0.7), 손 타격이 맞힌 적에게 0.2초 뒤 둘째 날(피해 1, 넉백·멈춤 없음, 초록 고리). 그 사이 다른 것에 맞은 적은 빠진다(`last_hit_by`) | 굴의 사마귀가 "첫 칼을 막아도 둘째가 온다"(0438) — 그 손을 무기로. 앞 무기들이 멀리·무겁게·끌어당김·등이라 "한 번 더"로 갈랐다. 넉백을 줄여 둘째 날이 몸에 닿게 | `moveset::SCYTHE`·`SCYTHE_ECHO*`·`tick_nicks` |
| 끈끈이 덧신(모모) | 차기 틀(80·95·150 넉백), 마무리·강타가 맞힌 걷는 적 자리에 반지름 12px 자국이 4초(셋까지, 넘으면 오래된 것부터 뺀다). 그 위의 걷는 적만 도꼬마리처럼 느려진다(`burr` 0.25초씩 채움) — 플레이어·나는 적은 그대로 | 민달팽이의 끈끈한 자국(0422)을 거꾸로 — 플레이어를 늦추던 것이 적을 늦춘다. 모모의 마무리는 날려 보내니(0267) 자국은 맞은 자리에 남아 "보낸 길"을 막는다 | `moveset::GOO`·`GOO_*`·`tick_goo` |
| 진흙 덩이(도토) | 도토리 틀의 3타(셋째 피해 2), 190px/s로 88px까지 포물선(높이 12px)으로 날아 적·벽을 넘고 끝에서 철퍽(반지름 14, 셋째 20) | 던지기 넷(튕김·갈라짐·꿰뚫음·떠 있음)이 모두 "앞에서 먼저 닿는 것"이라 "넘어서 뒤"로 갈랐다 — 가시·껍데기로 앞을 막는 굴 무리(고슴도치·풍뎅이) 너머를 친다 | `moveset::CLOD`·`CLOD_*`·`World::fly`의 `aloft` |
| 도토리 깍정이 투구(콩이) | 뿔 투구 틀의 3연타(110·120·260, 마무리 피해 3·등딱지 엶), 마무리·강타가 맞으면 둘레 34px의 그 타에 안 맞은 걷는 적을 바깥으로 150px/s 밀고 0.45초 세운다(피해 없음, 보스·나는 적 빼고) | 콩이는 둘러싸이는 몸 — 뿔 투구(뒤로 넘김)·말조개(앞으로 볼링)와 달리 "둘레를 한꺼번에". 피해를 안 줘 센 손이 되지 않게 | `moveset::CUP`·`RING_*`·`World::cup_ring` |
| 그림 | G8 프롬프트를 적었다(마젠타, 칸 32~35). 받기 전엔 옛 코드 그림 | 그림 원본은 사장이 만든다 | `art::GEAR_H`·`gear_ai.py` COUNT 36 |

## 다르게 한 것 · 남은 것
- 시험이 처음엔 허수아비의 첫 틱 매듭(체력이 다시 참)과 마무리의 멈춤(히트스톱 동안 탄·자국이 안 돈다)에 걸려, 한 틱 먼저 돌리고 멈춤이 풀린 뒤에 본다.
- 손맛 수치는 판정 때 다시 본다 — 둘째 날의 늦음(0.2초)·피해, 끈끈이 자국의 넓이·시간, 진흙 덩이의 거리(너무 멀면 가까운 적을 못 친다 — 가까운 적은 발밑 손 타격 `ACORN_HAND`가 맡는다), 깍정이 고리의 넓이.
- 동행·함께 치기 타격에는 솜씨가 안 붙는다(0452와 같다 — 손 타격 갈래만).
- G8 그림은 2026-12-19에 받아 붙였다: `gear_g8_v1.png`(2048×512, 한 블록 16px) → `gear_ai.py` ITEMS 32~35(안 키 낫 12·덧신 8·진흙 6·깍정이 10 — 옆으로 넓은 셋은 너비 12에 맞춰), `GEAR_H` 14·10·8·12.

## 되돌리려면
무기 넷을 빼려면 `WEAPONS` 끝 넷·`garden_weapon`·`App::cave_cleared`의 `GARDEN_CAVE_KEY` 갈래·`cave_gift_*`·`Knack`의 넷과 그 갈래(`strike.rs`·`toss.rs`)·`GEAR_H` 끝 넷·i18n 열쇠를 지운다. 가진 기록 `weapon.*`은 남아도 읽지 않는다.
