# 0374. 물문(W-7)·못 바닥의 기둥(`pillar`, W-8)·풀린 뒤(W-9)

- 날짜: 2026-12-10
- 상태: 정했다(0331 — 규칙·지도 자리는 Claude가 정하고 보고). `script.md` W-7·W-8과 `regions.md` "풀린 뒤"를 0373(다루네 마당)과
  0370(수위 묶음) 위에 쌓는다. 앞 반(a, `f8bcb31`): 물문 장면·서쪽 못가가 빠짐·기둥 읽기·`pillar` 사건. 뒤 반(b): 풀린 뒤 — 개울에 물이
  흐름·물문의 미루/다루·가지 더미·길머리의 선반과 조개·W-9·마을의 콩이 한마디(아래 "풀린 뒤").
- 흐름:
  1. 다루가 꼬리를 내려 `beaver`가 끝나면(0373) `App::venture_fact`가 기록을 적고(`save_progress`) W-7 `cutscene::water_gate`를 튼다.
  2. W-7: 집 앞 → 다루·포포·콩이 → 그림 `Illust::WaterGate`("둑은 그대로 있었다. 문이 하나 생겼을 뿐이었다") → 카메라가 물문으로 →
     `Cue::Gate`(물소리·흔들림·물보라, `World::open_gate(false)`) → 미루·다루가 "번갈아" → 모모의 낚싯대.
  3. 물문이 열리면 **못의 서쪽 가장자리**(둑 지도 6~15줄 · 3~11칸, 지도 글자 `d` = `wild::EBB_MARK`)가 빠진다 — 0370의 수위 묶음을
     물목 없이(`Lodge::ebb`, 처음엔 찬 물), 문이 열리면 빠지는 쪽으로 돌린다(`Lodge::open_gate` — 물결 뒤 1.5초). 빠진 칸은 걷는 땅.
  4. 빠진 바닥 가운데 돌기둥 `X`(`wild::PILLAR_MARK`, 7줄 10칸)가 드러난다 — 읽을 것 `READS[lore::PILLAR]`(`water.pillar`, `beaver` 끝 뒤에만
     열림). 읽으면 `App::read_done`이 `pillar`를 시작·끝내고 W-8 `cutscene::water_pillar`(언덕 표지와 같은 무늬 "선 셋, 물방울 하나" →
     둘이 고개를 들어 못 너머의 아주 큰 나무들). `pillar`는 끝에 다음 지역 `CANOPY`를 걷는 지도에 "봄"으로 드러내고 `water-canopy` 길을 연다.
- 다시 지을 때: `apply_facts`가 `KeeperCalm`인데 문이 안 열린 월드면 `open_gate(true)` — 장면 없이 바로 빠진 채(이어하기·다시 들어옴).
  장면을 건너뛰면 `finish_fast`가 `Cue::Gate`를 바로 연 문으로.
- 막는 것: 기둥 몸(12×10)과 아직 찬 `d` 칸은 `Lodge::blockers` → `World::wild_walls` 한 곳. 빠지면 `lodge_tick`이 벽을 다시 잰다.
- 그림(코드, 불투명 색만 — KB 픽셀 아트 노트): 물문은 `WATER_GATE_OPEN` + 넘쳐 흐르는 물 띠(세 단 — 깊음·물·빛), 기둥은 말뚝 둘·진흙·
  두 면의 돌(12×24)·새김 무늬와 위로 갈라진 금. 읽기 전엔 진흙이 아래 반을 덮는다(`draw_pillar`, 정렬 그리기 `Drawable::StonePillar`).
  빠지는 물은 마당의 물과 같은 `draw_basins` 겹치기.
- 글: W-7 스물여덟 줄·W-8 열 줄 — 열한 언어(`water7_*`·`water8_*`), CJK 서브셋 다시 만듦(杭 등).
- 개발 줄: "M5 물가 숲: 물문"(`beaver` 하는 중, 다루 체력 1 — 치면 W-7) · "M5 물가 숲: 못 바닥의 기둥"(`beaver` 끝 기록, 기둥 앞).
- 시험(`world::tests`): `the_water_gate_drains_the_west_pond_edge` · `a_calm_dam_is_built_with_the_gate_open` ·
  `the_pillar_reads_after_the_beaver_and_shows_the_canopy`, 시나리오 걷기 시험은 둑 지도의 `d`·`X`를 처음엔 닿지 않는 칸으로 본다.
- 되돌릴 자리: 빠지는 범위는 지도 글자 `d`만 바꾸면 된다. 기둥을 진흙 없이 처음부터 보이게 하려면 `draw_pillar`의 `read` 갈래.

## 풀린 뒤(b) — `regions.md` 물가 숲 "풀린 뒤"
- **개울에 물이 돈다**: 다루가 풀리면(`Fact::KeeperCalm` — 물가 숲 세 장 아랫마을·둑 밑·나루 모두) 마른 바닥 `_`(+ 둑 밑의 걸린
  가지 자리 `?`)를 한 장의 물로 덮는다(`wild::Sluices::creek` → `World::creek`, `World::let_creek_flow` — 월드를 지을 때
  `apply_facts`가, 둑 밑에선 물문이 열리는 순간에도). **막지 않는다** — 개울은 둑 밑·나루로 가는 길이라 얕은 물로 걸어 건넌다.
  그래서 물빛은 막는 물(수위·마당의 물 — 깊은 물의 한 단 어두운 빛, 0368)이 아니라 웅덩이와 같은 얕은 빛(`terrain::basin_image`의
  `deep` 인자), 그 위로 칸 둘에 하나 물살 빛이 아래로 흐른다(`draw_creek_flow` — 불투명 색만).
- **물문지기 "번갈아"**: 둑 밑 물문 곁(`lore::GATE_MARK` `n`)에 미루와 다루가 나들이마다 바꿔 선다 — 기록 `c2.water.gate_turn`(수,
  다루가 풀린 뒤 `App::outing_home`이 하나씩 — 홀수면 다루). 서지 않는 이는 제 자리(미루는 나루, 다루는 마당의 집 앞). 둘 다 말을
  걸면 `Meet::GateChat` → `cutscene::water_gate_chat`(미루: 번갈아 · 길머리 선반에 조개를 두고 왔다 / 다루: 정했으니 지켜 · 걷어
  쌓은 가지는 위에서 쓸 데가 있다 — 수관 마을 흥정의 복선).
- **가지 더미**: 둑 밑의 걸린 가지(`?` 자리)는 걷히고, 개울 동쪽 기슭(`lore::BRANCHES_MARK` `p`)에 두 단으로 쌓인다(막는다,
  `World::branch_heap` · `draw_branch_heap`).
- **길머리의 선반과 조개**: `pillar`가 끝나면 판자 곁(`lore::SHELF_MARK` `h`)에 낮은 선반과 조개 하나 — 미루가 물길을 따라 먼저
  다녀갔다(`regions.md` "선물 두 가지 — 조개, 주는 이 미루"). 선반은 앞으로 지역마다 하나씩 놓일 자리(방울·도토리·매듭 끈).
  조개는 받은 그림(수달의 조개, `water_small_v1` → `art::WATER_CLAM`, 2026-12-10) — 처음엔 점 그림으로 그렸다가 받아 둔 원본이 있어 바꿨다(점 그림은 그림이 없을 때만).
- **W-9 돌아온 길머리**: 기둥을 읽고 원정대 귀환(H-8)을 본 뒤면 길머리에 콩이(`K`)와 보리(`A`) — 콩이·보리·라미 누구에게 말을
  걸어도 `Meet::WaterHome` → `cutscene::water_home`(기록 `c2.met.water.home`). 선반의 조개 → 라미 "물길을 그렸어요 … 가지 더미는
  뭐예요?" → 포포·나일 → 라미가 가지를 그린다(그 뒤 판자 아래 오른쪽에 갈색 획 — `draw_board`의 `branches`) → 콩이 "둑은 멀쩡해"
  → 보리 "원정이 길어지는구나" → 둘은 마을 쪽으로 걸어 나간다(`cutscene::hill::walk_out` — H-8과 같은 손으로 나눴다). H-8을
  기둥 뒤에 보면 보리는 그 장면에서 나가지 않고 남아 W-9를 맞는다.
- **마을의 콩이**: W-9 뒤 한 번 "둑은 멀쩡해. … 샘 소리가 좀 달라졌지?"(`story.rs` `c2_water_kongi`) — `regions.md`의 "샘 소리가
  조금 달라진다"는 소리를 바꾸지 않고 콩이의 말로 했다.
- 글: 열세 줄(`gate_*` 넷 · `water9_*` 여덟 · `c2_water_kongi`) 열한 언어. 미루·라미는 성별을 정하지 않았으니 러시아어·폴란드어·
  프랑스어에서 성이 드러나는 꼴을 피했다(다루·콩이는 앞의 글대로 남성).
- 개발 줄: "M5 물가 숲: 풀린 개울"(`pillar` 끝, 아랫마을 개울 머리 — 둑 밑으로 올라가면 물문지기·가지 더미) · "M5 물가 숲: 돌아온
  길머리"(`pillar` 끝 + 귀환 봄, 길머리 바깥 길).
- 시험: `the_creek_flows_again_after_the_beaver` · `miru_and_daru_take_turns_at_the_gate` · `the_trailhead_welcomes_the_waterside_once`.

## 다르게 한 것
- `script.md` W-9는 "선반에 조개 하나"로 시작하지만 누가 두었는지는 말하지 않는다 — 해설에 "물길을 따라 미루가 먼저 다녀갔다"를
  더하고 미루의 물문 한마디로 미리 알렸다(`regions.md` "주는 이 미루"와 맞춤).
- "배가 다닌다"는 그림으로 따로 만들지 않았다 — 나룻배 몰기(T5)는 못에서만, 개울은 걸어 건넌다.
- 물문지기 차례는 시간이 아니라 나들이 수로 — 게임에 날짜가 없다.

## 되돌릴 자리
- 개울을 막는 물로: `World::wild_walls`에 `creek`의 칸을 더하고 `draw_basin_set(c, true)`.
- 물문지기를 늘 미루로: `lore::Lore::daru_turn`을 늘 false.
