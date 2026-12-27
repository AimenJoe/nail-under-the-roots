# Microsoft Store 상점 글·그림 (0301, 2026-11-23)

본문 글은 Epic 것을 다시 쓴다(`docs/epic/store-text.md` "About" — 영어·한국어, AI 공개 한 줄 포함). 다른 상점·무료판으로 이끄는 글은 넣지 않는다(0276). 그림은 `python3 tools/store/msstore_media.py` → `docs/msstore/media/`(규격은 그 스크립트 머리말 — Microsoft 문서 2026-11-23).

## Partner Center에서 사람이(순서)
1. **계정**: storedeveloper.microsoft.com → Get started for free → 개인 또는 회사(Beardworks). 신분증·셀카 확인. Partner Center로 바로 가면 옛 유료 경로가 뜰 수 있다.
2. **앱 이름 예약**: `Naïl: Under the Roots` — 예약 이름과 패키지 표시 이름이 같아야 한다(다르면 `pc/msix/identity.env`의 `MSIX_DISPLAY_NAME`을 예약 이름으로).
3. **제품 ID**(앱 → 제품 관리 → 제품 ID): `Package/Identity/Name`·`Publisher`·`PublisherDisplayName` 세 값을 Claude에게 → `pc/msix/identity.env`에 커밋 → Actions → store-deploy → `msstore` → 아티팩트의 `.msix`를 제출의 "패키지"에.
4. **가격·시장**: 사장이 정한다(무료 / $0.99 — Steam·Epic과 맞출지). 시장은 전 세계.
5. **속성**: 범주 게임 → 액션 및 모험(하위 롤플레잉), 개인정보처리방침 `https://beardworks.io/privacy.html`, 지원 연락처는 이메일 — 지원 링크에 GitHub는 넣지 않는다(Epic 반려 이유와 같게). 하드웨어: 키보드·게임패드 지원, 터치 없음. 최소 Windows 10 1809 x64.
6. **연령 등급**: "이미 IARC 등급이 있다" → Global Rating ID `e2dc4e64-c235-82d2-8a40-3fbbabbe1eed`(Epic에서 받은 것). 설문을 물으면 Epic 때와 같은 답(폭력: 만화풍·피 없음, 결제·채팅·확률형 없음).
7. **상점 목록**(영어 필수 + 한국어): 아래 칸 → 제출.

## 상점 목록 칸
| 칸 | 넣을 것 |
|---|---|
| 설명 | Epic "About" 본문 그대로(영어·한국어), 마지막 줄 AI 공개 |
| 짧은 설명 | Epic "짧은 설명"(영어 176자·한국어) |
| 이 버전의 새로운 기능 | 아래 "1.0.2" — 첫 제출이 1.0.2다(사장 2026-12-01). 더 뒤의 판으로 내게 되면 그 판의 릴리스 노트로 바꾼다 |
| 제품 기능(줄마다 하나) | 아래 "기능" |
| 검색어 | mole, roguelite, action, pixel art, parry, top-down, cute (한국어: 두더지, 로그라이트, 액션, 도트, 패링, 탑다운, 귀여운) |
| 스크린숏 | 영어 목록 `media/screenshot-en-*.png`(1920×1080, 6장), 한국어 목록 `media/screenshot-ko-*.png`(5장) |
| 상자 그림 1:1 | `media/box-art-2160x2160.png` |
| 포스터 | 화면이 묻는 비율로 `media/poster-1440x2160.png`(2:3) 또는 `media/poster-1440x2560.png`(9:16) |
| 히어로 | 글자 없는 것 `media/hero-3840x2160.png`, 제목 넣은 것 `media/hero-titled-1920x1080.png` |
| 저작권 | © 2026 Beardworks |

### (쓰지 않음 — 1.0.1은 MS Store에 내지 않았다) 이 버전의 새로운 기능 (1.0.1)
- EN: First Microsoft Store release. The game pauses and saves when you leave it, the map key closes the menu it opened, holding opposite directions follows the last key, and the Great Tree's pick-one-of-two cells are easier to read.
- KO: Microsoft Store 첫 출시. 게임을 내려 두면 일시정지하고 저장하며, 지도 키로 연 메뉴는 같은 키로 닫히고, 맞선 방향 키는 나중에 누른 쪽을 따르며, 큰 나무의 둘 중 하나 칸이 더 잘 보인다.

### 이 버전의 새로운 기능 (1.0.2 — 첫 제출이라 맨 앞에 "First Microsoft Store release." / "Microsoft Store 첫 출시."를 붙인다)
- EN: A light to hand on. Give lanterns to your neighbors in the village and hear their stories, grow flowers and berries in a small garden between runs, and meet a redrawn Naïl. Weapons, charms and pickups have new art, Great Tree cells are easier to read, and floor attack warnings are fainter.
- KO: 건네주는 빛. 마을에서 이웃에게 등불을 건네고 이야기를 듣고, 작은 텃밭에서 꽃과 산딸기를 키우고, 새로 그린 나일을 만난다. 무기·장신구·줍는 것에 새 그림이 생겼고, 큰 나무의 칸이 더 잘 읽히며, 바닥의 공격 예고가 더 옅어졌다.

### (쓰지 않음 — MS Store는 1.0.2 다음에 1.0.4로, 사장 2026-12-03) 이 버전의 새로운 기능 (1.0.3 — 첫 제출이 이 판이 되면 맨 앞에 "First Microsoft Store release." / "Microsoft Store 첫 출시."를 붙인다)
- EN: Burrow maps and light. A small minimap in the corner shows the rooms you have visited and what lies behind each door, and the map tab draws the terrain of the burrow. Glowing mushrooms and carried light now cast shadows. Burrows have doors in new places, winding passages with no fight, L-shaped and big halls, and fight rooms whose doors stay open. The route map at the end of a burrow can be closed and reopened.
- KO: 굴의 지도와 빛. 화면 구석의 작은 지도가 가 본 방과 문 너머를 보여 주고, 지도 탭은 굴의 지형을 그린다. 야광버섯과 든 빛이 그림자를 드리운다. 굴에는 방마다 다른 문 자리, 싸움 없는 굽은 통로, ㄱ자 방과 큰 방, 문이 잠기지 않는 싸움방이 생겼다. 굴 끝의 길 지도는 닫았다 다시 열 수 있다.

### 이 버전의 새로운 기능 (1.0.4 — 1.0.2 다음에 내는 판. MS Store에는 1.0.3을 내지 않으니 1.0.3의 것까지 함께 적었다. 첫 제출이 이 판이 되면 맨 앞에 "First Microsoft Store release." / "Microsoft Store 첫 출시."를 붙인다)
- EN: Edge to edge, burrow maps and light. The game now fills 16:10, 4:3 and ultrawide screens without black borders, with pixels still crisp. Enemies flash and chime just before they strike, floor warnings stand out on any ground, and root hearts from Path Keepers stay for the next run. A small minimap in the corner shows the rooms you have visited and what lies behind each door, and the map tab draws the terrain of the burrow. Glowing mushrooms and carried light cast shadows. Burrows have doors in new places, winding passages with no fight, L-shaped and big halls, and fight rooms whose doors stay open.
- KO: 화면을 끝까지, 굴의 지도와 빛. 16:10·4:3·울트라와이드 화면에서 검은 테두리 없이 게임 화면이 차고, 점은 그대로 또렷하다. 적이 공격하기 직전 몸이 번쩍이며 소리가 나고, 바닥의 공격 예고가 어느 바닥에서나 잘 보이며, 길의 주인이 준 뿌리 심장은 다음 런에도 남는다. 화면 구석의 작은 지도가 가 본 방과 문 너머를 보여 주고, 지도 탭은 굴의 지형을 그린다. 야광버섯과 든 빛이 그림자를 드리운다. 굴에는 방마다 다른 문 자리, 싸움 없는 굽은 통로, ㄱ자 방과 큰 방, 문이 잠기지 않는 싸움방이 생겼다.

### 이 버전의 새로운 기능 (1.1.0 초안 — 앞 판을 아직 내지 않았으면 이 글로 갈음해 1.1.0으로 낸다)
- EN: Chapter 2: Beyond the Root Door. After the true ending, walk five outdoor regions on a map Popo draws as you go. Friends fight at your side and strike with you, campfires are your resting places, and finished regions can be walked as Momo, Doto or Kongi. Sixteen new weapons, a third charm slot, 25 journal goals, five more Thread Dreams and stories from new people. Your save carries over.
- KO: 2장: 뿌리 문 너머. 참 엔딩 뒤 땅 위의 지역 다섯을 포포가 그려 가는 지도로 걷는다. 친구가 곁에서 싸우며 함께 치고, 모닥불에서 쉬어 가고, 이야기를 다 푼 지역은 모모·도토·콩이로도 걷는다. 새 무기 16개, 장신구 셋째 칸, 발자국 25개, 실의 꿈 5개, 새 사람들의 이야기. 기록은 그대로 이어진다.

### 이 버전의 새로운 기능 (1.0.9 — 앞 판을 아직 내지 않았으면 그 글 끝에 이 문장을 붙여 1.0.9로 낸다)
- EN: Favors side by side: take on several neighbors' requests at once, find the one that fits each burrow, Susu waits by the village campfire too, and the album flips through pictures in full view.
- KO: 이웃의 부탁 여럿: 부탁을 여럿 함께 들어 두고 굴마다 그 지대에 맞는 것을 찾으며, 수수가 마을 모닥불 곁에도 서고, 앨범 크게 보기에서 그림을 넘긴다.

### 이 버전의 새로운 기능 (1.0.8 — 앞 판을 아직 내지 않았으면 그 글 끝에 이 문장을 붙여 1.0.8로 낸다)
- EN: Light in the fight: heavy hits and parries briefly light up dark burrows, knockback no longer pushes anyone into walls, cut-off text in several languages now fits, and the game saves when you switch away.
- KO: 싸움의 빛: 센 타와 받아치기가 어두운 굴을 잠깐 밝히고, 넉백에 밀린 몸이 벽에 박히지 않으며, 여러 언어에서 잘리던 글을 고치고, 다른 창으로 나가면 저장한다.

### 이 버전의 새로운 기능 (1.0.7 — 앞 판을 아직 내지 않았으면 그 글 끝에 이 문장을 붙여 1.0.7로 낸다)
- EN: A fourth playable hero: wake Kongi the armadillo on the third path, then pick Kongi in the village — headbutts, a curl that bounces attacks back and a Rolling Ram special, with five helmets, three charms, two journal goals and an ending of Kongi's own.
- KO: 넷째 캐릭터 콩이: 셋째 길에서 깨우면 마을에서 골라 데려간다 — 박치기, 공격을 튕겨 내는 웅크리기, 벽에 튕기는 굴러 박기, 투구 다섯·장신구 셋·저널 둘·콩이만의 끝 장면.

### 이 버전의 새로운 기능 (1.0.6 — 앞 판을 아직 내지 않았으면 그 글 끝에 이 문장을 붙여 1.0.6으로 낸다)
- EN: Calmer burrow floors so enemies and warnings stand out, new hit effects (impact, purple sap, smoke, parry ring, dizzy stars), a "!" when an enemy starts chasing you, and stickier silk webs.
- KO: 싸우는 굴의 바닥이 차분해져 적과 예고가 먼저 보이고, 센 타·보라 진액·연기·받아치기·어질 별 효과, 쫓아오기 시작한 적의 "!", 더 끈적한 흰 실 그물.

### 이 버전의 새로운 기능 (1.0.5 — 1.0.4를 아직 내지 않았으면 위 1.0.4 글 끝에 이 문장을 붙여 1.0.5로 낸다)
- EN: The last thick thread in the deepest place now visibly travels toward you, with a flash, a chime and a roomier parry window. Either-or talent cards slide open on the Great Tree, falling rocks only land where you can walk, breakables drop fewer berries and chests give weapons and charms more often.
- KO: 가장 깊은 곳의 마지막 굵은 실이 눈에 보이게 다가오고, 닿기 전 번쩍이며 소리가 나고, 받아치기 창이 넉넉해졌다. 큰 나무의 둘 중 하나 카드가 펼쳐지는 움직임, 무너지는 천장의 돌은 걸어 갈 수 있는 자리에만, 부술 것의 산딸기는 덜·상자의 무기·장신구는 더 자주.

### 기능
- EN: Beat-timed claw combos, heavy strikes and parries / Burrow under attacks and burst up / Branching path maps with burrows dug fresh every run / Four zones and a Path Keeper at the end of each path / Free the neighbors and grow the village under the great tree / Play as Naïl, Momo, Doto or Kongi / Chapter 2: five outdoor regions with friends fighting at your side / Great Tree talents, a separate tree for each hero / Boss rush, journal goals, bestiary and album / Keyboard and gamepad with remappable controls / Assist options and warnings readable without color / 11 languages
- KO: 박자에 맞춘 발톱 콤보·강타·받아치기 / 땅속으로 피하고 솟구쳐 들이받기 / 매번 새로 파이는 굴과 갈래 지도 / 지대 넷과 길 끝의 길의 주인 / 이웃을 풀어 큰 나무 아래 마을을 키우기 / 나일·모모·도토·콩이로 플레이 / 2장: 친구와 함께 싸우며 걷는 땅 위의 지역 다섯 / 캐릭터마다 따로인 큰 나무 재주 / 보스 다시 싸우기·발자국 목표·도감·앨범 / 키보드·게임패드, 버튼 바꾸기 / 도움 설정과 색 없이도 읽히는 예고 / 11개 언어

## 앱인토스 등급(0299)
상점 페이지가 열리면 그 링크 + 페이지의 게임위 등급을 토스 콘솔 등급 칸에(채널톡으로 받는지 먼저 확인).
