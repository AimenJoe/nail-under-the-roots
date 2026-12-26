# 0458 — 수관 굴의 무기 넷

- 날짜: 2026-12-17
- 상태: 정했다(0331에 따라 Claude가 정하고 보고). 틀은 0452(물가 숲 굴의 무기)·0358(언덕의 무기 셋), 굴은 0456(나무 속 굴), 그림 주문 `docs/art/chapter-2-item-prompts.md` G7(받아 붙임 — 칸 28~31).
- 코드: 무기 표 `equipment::WEAPONS` 28~31(`STING`·`BOUGH`·`SAMARA`·`HORN`, 열쇠 `weapon.sting`·`weapon.bough`·`weapon.samara`·`weapon.horn`),
  주는 곳 새 `canopy_weapon`, 앱 `App::cave_cleared`가 `errands::CANOPY_CAVE_KEY`로 고른다, 포포의 말 `cutscene::hill_cave_back`(무기마다 한 줄 `cave_gift_*`).
  솜씨 `moveset::Knack`에 넷: `Rear`(등을 친 손 타격 ×`STING_REAR_MUL`, 노란 불똥)·`Rebound`(차기가 맞으면 플레이어가 튕겨 물러남, `REBOUND_*`)·
  `Hover`(탄이 닿는 거리 끝에서 떠 있음 — `Shot::samara`·`hovered`, `SAMARA_*`, 날개 씨앗 그림 `render/actors.rs draw_samara`)·`Toss`(마무리·강타가 적을 콩이 등 뒤로 넘김, `HORN_TOSS_*`).
  월드 `World::resolve_strike`(손 타격만)·`World::fly`. 그림 `gear.png` 칸 28~31은 비워 두었다(`art::GEAR_H` 0 — 가방·획득 창·바닥이 옛 코드 그림).
- 개발 줄: "무기 비교"(Naïl·모모의 새 무기가 가방 맨 끝에)·"무기 비교: 도토"(단풍 씨앗)·"무기 비교: 콩이"(하늘소 뿔 투구), "떨어지는 것 확인"(무기 서른하나 — 열여섯씩 두 줄), "M6 수관: 나무 속 굴"(첫 완주에 그 캐릭터의 무기).
- 시험: `equipment::tests::region_weapons_one_per_character`(수관 넷 — 캐릭터마다 하나·겹치지 않음·솜씨·가지 각반이 덜 밀고 오래 세움·씨앗이 도토리보다 느리고 짧음),
  `world::toss::tests::samara_hovers_at_reach_end_and_catches_what_comes`·`the_sting_doubles_a_hit_from_behind`·`the_bough_kick_rebounds_off_the_foe`·`the_horn_finisher_tosses_the_foe_behind`,
  `cave_back_hands_over_the_hill_weapon`에 넷, `gear_cells_match_the_sheet`(칸 서른둘).

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 무엇에서 | 그 굴에서 만나는 것들의 몸: 말벌 침·휘는 가지·단풍 씨앗·하늘소 뿔 | 물가 숲(가재·갈대·강돌·말조개)과 같은 틀 — 굴의 잡몹(말벌·하늘소)과 수관의 가지·씨앗. 명세 `regions.md`에는 수관 굴의 무기 이름이 없어 이 틀로 지었다 | `equipment::canopy_weapon` |
| 말벌 침 발톱(Naïl) | 기본 발톱 3연타(마무리 1px 짧게), 적이 보는 쪽의 반대에서 친 손 타격은 두 배. 등의 넓이는 하늘소의 뒤 판정(`LONGHORN_REAR_COS` −0.3, 약 107° 밖)과 같다. 하늘소에게는 빼서 두 번 곱하지 않는다 | 굴의 말벌·하늘소가 "돌아 들어가야" 하는 적이라, 그 손을 무기로. 앞 무기들이 모두 "치는 방향"(멀리·무겁게·끌어당김)이라 "치는 자리"로 갈랐다. 넓이를 하늘소와 맞춰 플레이어가 한 감각으로 읽는다. 잠든 적(살금)과는 곱해진다 — 뒤로 몰래 다가가는 것은 같은 손이라 상 | `moveset::STING`·`STING_REAR_MUL`·`resolve_strike`의 `stung` |
| 휘는 가지 각반(모모) | 차기가 맞으면 맞은 첫 적의 반대쪽으로 튕겨 물러난다(이음 130px/s·마무리·강타 210px/s, 넉백 마찰로 선다). 덜 민다(60·70·240)·오래 세운다(0.2·0.22·0.52)·뛰어들기를 길게(40·46·34) | 모모의 차기는 들어갔다 남는다 — 가지의 탄력으로 "치고 빠지기". 물러나니 적을 덜 밀어야 다음 차기 때 다시 닿고, 오래 세워야 빠진 틈에 맞지 않는다. 갈대(멀리 닿음)·황새 깃(멀리 민다)과 겹치지 않는다 | `moveset::BOUGH`·`REBOUND_*` |
| 단풍 씨앗(도토) | 도토리 틀의 3타(셋째는 둘), 느리게(200px/s)·짧게(92px) 날아 아무것도 안 맞히면 끝에서 2.4초 떠 있다(초당 10px로 흐름) — 그동안 닿는 첫 적을 친다. 닿을 때 작은 빛 고리, 날개가 돈다 | 단풍 씨앗은 빙글빙글 떠 내려온다. 던지기 셋(솔방울 튕김·호두 갈라짐·물수제비 꿰뚫음)이 모두 "날아가며"라 "놓아 두기"로 갈랐다 — 길목에 뿌려 다가오는 적을 맞힌다. 벽·적·부술 것에 먼저 닿으면 떠 있지 않는다 | `moveset::SAMARA`·`SAMARA_*`·`World::fly` |
| 하늘소 뿔 투구(콩이) | 나무껍질 틀의 3연타(넉백 110·120·320, 마무리 피해 3·등딱지 엶), 마무리·강타가 맞힌 적을 콩이 몸 뒤 2px에 내려놓고 그쪽으로 0.9배 속도로 민다. 보스는 안 넘어간다. 등 뒤 자리가 벽이면 넘기지 않고 그냥 앞으로 민다 | 하늘소의 뿔로 들어 넘긴다. 몸끼리는 지나가지 못해 속도만 거꾸로 하면 콩이 앞에 붙어 섰다(시험이 잡음) — 그래서 머리 너머로 자리를 옮긴다. 둘러싸였을 때 앞을 트는 손, 말조개(앞으로 볼링)와 반대 방향 | `moveset::HORN`·`HORN_TOSS_*`·`resolve_strike`의 `toss` |
| 그림 | G7 원본 `gear_g7_v1.png`(마젠타, 1344×756)를 `gear_ai.py` ITEMS 28~31로 칸에 옮겼다 — 키 12·10·12·10(각반·투구는 옆으로 넓어 낮게), 게임 칸 높이 13·12·14·12 | 그림 원본은 사장이 만든다. 변환은 다른 무기와 같은 틀(블록 약 10px) | `art::GEAR_H`·`gear_ai.py` |

## 다르게 한 것 · 남은 것
- 하늘소 투구의 처음 안은 "속도만 거꾸로"였는데 몸끼리 막혀 넘어가지 않아(시험 `the_horn_finisher_tosses_the_foe_behind`가 잡음) 자리를 옮기는 꼴로 바꿨다.
- 손맛 수치는 판정 때 다시 본다 — 특히 가지 각반의 물러나는 속도(벼랑·허공 곁에서 너무 멀지 않은지, 들판의 허공은 `air_falls`가 받는다), 씨앗이 떠 있는 시간, 말벌 침의 등 넓이.
- 동행·함께 치기 타격에는 솜씨가 안 붙는다(0452와 같다 — 손 타격 갈래만).
- G7 그림은 받아 칸 28~31에 붙였다(시험 `gear_cells_match_the_sheet`).
