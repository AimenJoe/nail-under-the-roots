# 0374. 물문(W-7)·못 바닥의 기둥(`pillar`, W-8)

- 날짜: 2026-12-10
- 상태: 정했다(0331 — 규칙·지도 자리는 Claude가 정하고 보고). `script.md` W-7·W-8과 `regions.md` "풀린 뒤"를 0373(다루네 마당)과
  0370(수위 묶음) 위에 쌓는다. 이 결정은 앞 반(a): 물문 장면·서쪽 못가가 빠짐·기둥 읽기·`pillar` 사건. 뒤 반(b — 개울에 물이 흐름·
  물문의 미루/다루·가지 더미·길머리 수달의 조개·W-9·마을의 콩이 한마디)은 다음 번호.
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
