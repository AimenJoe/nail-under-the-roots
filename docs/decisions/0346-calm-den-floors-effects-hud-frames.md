# 0346. 1장 그림 보완 — 조용한 굴 바닥 · 흰 실 굴 바닥의 실 그물 · 팩 효과 그림 · HUD 나무 틀

- 날짜: 2026-12-08
- 상태: 만들었다(사장 2026-12-08 "1,2,3 다 진행하자. 1.0.x로"). 화면 맛은 사장 판정을 기다린다(설문).
- 갈래: `release/v1.0`(1.0.x) → `release/v1.1`에 합침(0314).
- 근거: `docs/art/asset-candidates.md`의 "게임 그림 점검"(2장 세션, 2026-12-08 — `release/v1.1`에 있다), 0345(2장 들판의 `calm`·`speck`),
  KB `guides/pixel-art-without-an-artist.md`("바탕과 같은 색상·명도는 묻힌다", "반투명 섞기는 올리브색이 된다")·`concepts/game-feel-particles-and-light.md`(세기의 사다리, 입자는 제한해서, 빨강은 위험 예고에).
- 코드: `terrain.rs`(`Calm`·`calm`·`LOUD`·`decor_at(…, den)`·`Baker::in_den`·`with_den_art`·`WEB_FLOOR_*`), `render/mod.rs`(`den_floor`), `vfx.rs`(새), `uikit.rs`(새), `world/fx.rs`(`FxKind::Sheet`·`sheet`), `world/strike.rs`, `render/fx.rs`·`actors.rs`·`hud.rs`, `ui.rs`(`sprite_to`).

## 왜
공식 페이지 스크린숏 아홉을 보니(2장 세션의 점검) 1장 굴은 바닥이 바빠 적과 공격 예고가 묻히고, 흰 실 굴은 가장 밋밋했고,
맞기·센 타·쓰러짐·받아치기가 다 가는 흰 고리 + 작은 흰 연기로 비슷했고, HUD 판만 그림이 아닌 검은 네모였다.

## 정한 것
1. **굴 바닥을 조용하게**(싸우는 곳만 — 길의 굴 `Place::Dungeon`·가장 깊은 곳 `Place::Deep`, `render::den_floor`). 지대마다 `terrain::calm(biome, den)`:
   잔 점 0.35배(0345와 같은 수), 얼룩 속 결 0.4배(흰 실 굴 0.25), 얼룩 가장자리 잔 잡음 0.25 → 0.12(흰 실 0.08), 장식은 여섯에 둘(꽃·풀포기·조약돌·뿌리·이끼),
   빛나는 버섯은 여섯에 둘(심층은 셋 — 어둠이 가장 짙어 길잡이로 남긴다, 0095), 꽃 둘레 송이 하나까지. 덜어 내기만 한다 — 남은 장식의 자리·종류는 그대로
   (시험 `calm_dens_only_thin_the_floor`). 굽기와 어둠 뒤 다시 그리는 버섯이 같은 `decor_at(…, den)`을 본다. 마을·쉼터·필드는 그대로(`LOUD` — 싸움이 없다).
2. **흰 실 굴 바닥**: 위 조용함 + 우리 실 그물 그림(`den.png` 칸 `DEN_WEB`)을 바닥 칸 열에 하나쯤(`WEB_FLOOR_CHANCE` 0.10) 0.40만 섞어 굽는다(자리 흔들림·좌우 뒤집기).
   밟으면 느려지는 실 그물(`Room::webs` — 밝고 둥근 빛)과 헷갈리지 않게 바닥에 스민 빛깔로만.
3. **효과 그림**(우리 것 먼저 → Sunnyside에는 타격 효과가 없다 → Super Pixel Effects Gigapack 무료판, 24~32px만, 줄이지 않는다). `vfx.rs`의 표 넷:
   - 마무리·강타·솟구치기 = `directional_impact_001`(29×32, 파랑) — 민 쪽으로 직각 넷 중 가까운 쪽(도트가 깨지지 않게).
   - 쓰러짐 = `directional_smoke_burst_001`(20×32, 흰) — 발밑에서 위로, 30fps로 0.7초.
   - 받아치기 = `round_sparkle_burst_001`(32, 파랑) — 차가운 흰빛(KB의 패링 색), 드문 순간이라 32px.
   - 어질어질(`enemy::State::Stunned`) = `status_confused_001`(22×23, 노랑 별) — 머리 위에서 되풀이. 예전엔 노란 점 하나.
   평타는 그대로 흰 고리 + 불똥(세기의 사다리: 평타 < 센 타 < 쓰러짐). 코드 고리·불똥은 늘 함께 내고, 그림이 없으면(팩 없는 빌드) 그것만 남는다.
   센 타·받아치기 그림은 "입자 줄이기" 설정에서도 솎지 않는다(세기를 알리는 표시, `thin_fx`).
4. **HUD 틀**: Sunnyside V2.1 `UI/`의 나무 틀 9쪽(`dt_box_9slice_*`)·빈 막대 틀(`redbar_00`)·고른 칸 모서리(`selectbox_*`)를 읽어 한 장으로 붙인다(`uikit.rs`).
   틀만 그림이고 안쪽(반투명 판·막대 채움 색)은 우리 것 그대로 — 판 뒤 굴이 비치고 막대 색의 뜻(0150)은 그대로. `hud_plate`(빠른 칸·실뿌리·미니맵·체력 줄)·
   위쪽 이름 판·보스 체력·싸움 막대·게이지 두 줄·고른 빠른 칸. 보스·싸움 막대 안쪽은 3px(틀 아래가 두꺼워 알림 판 위 26에 닿지 않게).
5. **라이선스·크레딧**(Gigapack 전문 http://untiedgames.com/files/license.txt 을 2026-12-08에 다 읽었다 — 지난번 503): 크레딧 필수, AI 학습 금지,
   압축 내용 공개 배포 금지. 원본은 비공개 `nail-assets`의 `gigapack/`(팩 경로 그대로, 쓰는 `spritesheet.png` 넷 + `license.txt` + 전문 사본)에만.
   게임 안 크레딧 화면이 없어 크레딧은 `THIRD_PARTY_LICENSES.txt`(`tools/licenses.py` — 배포물마다 들어간다)·공식 페이지 크레딧 줄(두 언어)·`assets/LICENSES.md`에.
   CI는 `ASSETS_REPO`를 통째로 `assets/vendor`에 받으므로 새 파일도 그대로 실린다(빈칸 있는 경로도 웹에서 읽힘을 헤드리스로 확인).

## 다르게 한 것
- 맞기(평타)의 튀김 `directional_splatter_*`은 쓰지 않았다: 빨강이다 — 이 게임에서 빨강은 위험 표시 자리였고(0197·0327), 맞은 적의 진액도 빨강이 아니다(KB).
  센 타와 평타가 갈리는 것은 충격 그림으로 이미 된다.
- Sunnyside `expression_confused`(보라 소용돌이)·`expression_alerted`("!")는 어질어질에 Gigapack 별이 더 읽혀(움직임·노랑) 쓰지 않았고, "알아챔"은 지금 게임에 그 순간
  (잠든 적이 깨어남)이 보스뿐이라 넣지 않았다 — 열린 싸움(0321)에서 쫓기 시작하는 적에 붙일지는 다음 판단.
- 공식 페이지 스크린숏(`site/img/s_*`)은 다시 찍지 않았다(배포 뒤).

## 되돌릴 자리
- 바닥: `terrain::calm`의 수(지대별) — `den`을 끄려면 `render::den_floor`가 false를 내면 예전 그대로(열쇠도 바뀐다).
- 흰 실 바닥: `WEB_FLOOR_CHANCE`·`WEB_FLOOR_A`, 또는 `with_den_art(None)`.
- 효과: `vfx::Vfx::spec`(파일·속도), 끄려면 `strike.rs`의 `sheet(…)` 세 줄과 `actors.rs` 별 한 줄. 팩 파일을 `nail-assets`에서 지워도 코드 효과로 물러선다.
- HUD: `uikit::load`가 실패하면(파일 없음) 모든 자리가 옛 네모로 그린다.

## 설문 1차(2026-12-08 저녁) → 고침
판정: 굴 바닥·심층 버섯·흰 실 바닥·충격·연기·받아치기·어질 별 **좋음**, HUD 틀 **고칠 것**("선이 좀 두꺼운듯?"). 흰 실 바닥 메모 "근데 별로 느려지는것 같지 않음".
결정: 평타 튀김 — "보라(뿌리 진액)로 바꾼 시안을 보고 싶다", 알아챔 "!" — "열린 싸움의 쫓는 적에 넣어 본다", 배포 — "판정이 좋으면 v1.0.5에 넣는다".
1. **HUD 틀을 얇게**: 9쪽 틀(테 3px: 어두운 선·밝은 선·갈색 줄)에서 가운데 갈색 줄을 뺀 테 2px 틀을 붙일 때 만든다(`uikit::thin_box` — 귀는 둥근 맛이 남게 한 칸 안쪽에서 딴다). 판 안쪽은 1px 더 넓어졌다.
2. **실 그물이 느려지게**: 겹친 몇 틱만 느려 걸어 지나면 몰랐다 → 느림 0.5 → 0.4배, 벗어난 뒤에도 `WEB_STICK` 0.45초 실이 발에 붙어 느리다(`Player::web_stick`, 땅속·뛰기·드릴로 떨치고, 발톱으로 끊으면 풀린다). 시험 `silk_webs_slow_walking_and_are_cut_by_claws`에 더함.
3. **보라 진액 시안**: `directional_splatter_003`(24, 팩은 빨강)을 읽을 때 밝기 차례대로 보라 네 빛으로 바꿔(`vfx::sap_color`, 가운데 빛은 실 보라) 평타에만 민 쪽으로 튄다(센 타는 충격 그림). 시험 `sap_is_never_red`.
4. **알아챔 "!"**: 열린 싸움의 적(`Enemy::chases`)이 처음으로 길을 따라 쫓기 시작하면 머리 위에 Sunnyside `expression_alerted`(4×9)가 톡 튀어 `ALERT_TIME` 0.8초 — 적마다 한 번(`Enemy::alerted`). 시험 `open_fight_keeps_the_doors_open_and_follows_the_player`에 더함.
- 되돌릴 자리: 틀 두께는 `uikit::plate`의 `BOX2`(예전 3px은 9쪽 그대로 `(3,3,3,3)`), 그물은 `WEB_SLOW`·`WEB_STICK`, 진액은 `strike.rs`의 `Vfx::Sap` 한 줄, "!"는 `world.rs`의 알아챔 몇 줄.

## 설문 2차(2026-12-08 밤) → 고침
판정: 알아챔 "!" **좋음**. HUD **고칠 것**("기존 틀은 괜찮았고, 아이템 선택됨 인디케이터가 특히 두꺼웠던거야"), 실 그물 **고칠 것**("아직도 빠름"), 보라 진액 **고칠 것**("보라 먼지처럼 보이는데.. 좀 과한 느낌도 있음"). 결정: v1.0.5 — "좋으면 PR을 만들어 달라".
1. **HUD**: 판은 다시 3px 나무 틀(1차 그대로). 고른 빠른 칸만 팩의 고른 칸 모서리(8×9, 속이 찬 굵은 귀) 대신 얇은 틀(테 2px)의 ㄱ자 넷(`uikit::select`, 팔 5px).
2. **실 그물**: 느림 0.4 → 0.25배, 발에 붙는 시간 0.45 → 0.8초(`WEB_SLOW`·`WEB_STICK`). 걷는 적도 같은 배율.
3. **보라 진액**: 덩어리진 `directional_splatter_003`(빛 넷, 넓게 번진다 — 먼지로 읽혔다)에서 가는 방울 `directional_splatter_001`(빛 둘, 25×23)로, 30fps로 0.27초. 비공개 레포의 `_003`은 지웠다.
