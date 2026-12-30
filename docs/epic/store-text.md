# Epic Games Store 상점 글·그림 (0276 E5, 2026-11-06)

> 2026-11-11 Epic 검토 반려 세 가지를 반영: 법적 정보 푸터는 영어로만, 지원 페이지 링크에 GitHub 금지(비우거나 게임 사이트 안 페이지), 로그인 요건에 Epic ID(출시일을 정하기 전까지는 막지 않음). 근거는 Epic이 보낸 검토 글 — 원문 문서(dev.epicgames.com content-guidelines "Localization policies"·"Linked-to content", store-config "Product details")는 이번에 직접 못 읽었다.

규격은 Epic "Storefront Media Guide"·"Offer Details" 원문(2026-11-06 확인). 짧은 설명의 글자 수 제한은 원문에서 못 찾았다 — 상점 곳곳과 검색·공유 미리보기에 쓰인다고만 되어 있어 200자 안쪽으로 썼다. 필수 언어는 영어뿐.

## 짧은 설명 (Offers → General Details → Short Description)
- **English** (176자):
  A cute top-down action roguelite. Naïl, a baby mole, follows the roots of a withering great tree underground — parry to the beat and free the neighbors bound by purple threads.
- **한국어**:
  아기 두더지 나일이 시들어 가는 큰 나무의 뿌리를 따라 땅속으로 내려가는 귀여운 탑다운 액션 로그라이트. 박자에 맞춰 받아치며, 보라색 실에 묶인 이웃들을 풀어 주세요.

## About 글에 넣을 AI 공개 한 줄 (그림을 숨기지 않는다, 0232)
- EN: Character sprites, portraits and illustrations were made from originals generated with a Google Gemini image model, then converted to pixel art and touched up by hand.
- KO: 캐릭터 스프라이트·초상화·일러스트는 Google Gemini 이미지 모델로 그린 원본을 도트로 옮겨 손으로 다듬은 것입니다.

## 그림 (`python3 tools/store/epic_media.py` → `docs/epic/media/`)
| 파일 | 규격 | 올리는 곳 |
|---|---|---|
| `product-logo-960x540.png` | 960×540 PNG ≤1MB, 투명 | Store Settings → Product configuration → Product details |
| `offer-landscape-2560x1440.png` | 2560×1440 | Offers → Images: 일반(general) + 라이브러리(library) — "copy"로 같은 그림을 써도 된다 |
| `offer-portrait-1200x1600.png` | 1200×1600 | 같은 곳(가로·세로 하나씩 필수) |
| `carousel-1…17-*.png` | 1920×1080 ≤4MB | Pages → Product home → Media carousel(최소 1개, 영상 1개를 권장) — **영어 화면만**(아래) |
| `social-1200x1200.jpg` | 1200×1200 JPG | Pages → Social preview(선택) |



About 칸 그림은 폭 700px 이상이면 되므로 캐러셀 그림을 다시 써도 된다. 추가 이미지(선택)는 1920×1080 **JPG ≤1MB**라 PNG를 그대로 못 쓴다 — 필요하면 변환.

## 스토어 설정 → 제품 구성 → 제품 세부 정보 (2026-11-06)
| 칸 | 값 |
|---|---|
| 제품 로고 * | `media/product-logo-960x540.png` |
| 제품 아이콘 | `media/product-icon-512.png`(앱 아이콘 `web/icons/icon-512.png` 그대로) |
| 제품 표시명 * (64) | `Naïl: Under the Roots` — 특수 문자가 안 들어가면 `Nail: Under the Roots` |
| 짧은 설명 * (280) | 위 "짧은 설명" 영어(한국어는 현지화 메뉴에서) |
| 장르 * | Action · Rogue-Lite · Indie (목록에 있는 이름으로) |
| 기능 * | Single Player · Controller Support · Achievements. 클라우드 저장(Epic)은 아직 안 만들었으니 고르지 않는다 |
| 로그인 요건 | **Epic ID** — EAS(EOS Connect로 Epic 계정 로그인·업적)를 쓰니 넣어야 한다. 출시일을 정하기 전까지는 막지 않는다(Epic 검토 2026-11-11) |
| 지원 언어 · 오디오 | 비움(음성 없음) |
| 지원 언어 · 텍스트 * | English · Korean · Japanese · Chinese (Simplified) · Chinese (Traditional) · Portuguese (Brazil) · French · Spanish (Spain) · German · Russian · Polish |
| 법적 정보 푸터 * | 아래 |
| 개인정보 보호 링크 | `https://beardworks.io/en/privacy.html` |
| 이용 약관 · EULA | 비움(따로 만든 것 없음) |
| 지원 페이지 링크 | **비움** — GitHub 같은 제3자 저장소 링크는 금지, 지원 이메일이 있으면 비워도 된다(Epic 검토 2026-11-11). 페이지를 둔다면 게임 사이트(`nail.beardworks.io`) 안의 지원·연락처 페이지 |
| 지원 이메일 | `support@beardworks.io` |
| 개발자 · 퍼블리셔 이름 * | `Beardworks` · `Beardworks` |

법적 정보 푸터 — **영어로만**(Epic 출판 도구는 영어로 읽히지 않는 상품 페이지를 받지 않는다. 한글 상호 `털보네공업사`를 넣었다가 반려됨, Epic 검토 2026-11-11):

    © 2026 Beardworks. All rights reserved.

포털에 실제로 들어간 것은 이 한 줄이다(사장 2026-12-08). AI 생성 그림 고지와 출처는 **게임 홈페이지**(`site/` 크레딧 문단 → `assets/LICENSES.md`)에, 제3자 라이선스 고지는 **게임 설정 → 라이선스**에 있다 — 푸터에 더 넣지 않는다.

## 페이지 → Product home → About (필수: 글 + 그림 1장 이상, 10,000자 안)
그림은 `media/carousel-1-meadow.png`(폭 700px 이상이면 된다). 상점 글에는 무료판(웹·APK)을 알리지 않는다(0276).

### 헤드라인 (About 위 한 줄, 글자 수 제한은 원문에서 못 찾음 — 짧게)
- EN: `The great tree is withering. A baby mole sets out alone.`
- KO: `큰 나무가 시들어 간다. 아기 두더지가 혼자 길을 나선다.`

### English
    The great tree is withering. Purple threads have crept along its roots and wrapped the underground folk one by one, turning them against anyone who passes. Naïl, a baby mole, leaves the burrow alone for the first time to follow the roots down.

    FIGHT LIKE A MOLE
    Claw combos that hit harder on the beat, heavy strikes that slam foes into walls, burrowing under attacks and bursting up into a ram, and parries that knock charges and thrown attacks back. Every enemy shows its strike in red first — parry the lanes, dodge the circles.

    A NEW PATH EVERY RUN
    Pick your way on a branching path map: burrows, nests, caches, springs and tangles, each dug fresh every time. Four zones grow darker the deeper you go, each with its own creatures and dangerous ground, and a Path Keeper waits at the end of every path. Gathered glowbugs and seeds are never lost when you fall.

    WAKE THE NEIGHBORS, BRING THEM HOME
    Beat a tangled neighbor and the threads come loose. Momo the rabbit, Doto the squirrel, Kongi the armadillo and more settle in the village under the great tree, and the tree blooms again. Wake Momo, Doto and Kongi and play as them too — hind-leg kicks and leaps, acorns from range, or a shell that bounces attacks back and rolls.

    KEEP DIGGING
    • Great Tree talents: three branches of eight steps, a separate tree for each hero
    • Cat's Cradle difficulty 1–10, the Thread Dream boss rush, neighbors' requests, journal goals, bestiary and album
    • A fourth path that opens after you see an ending

    BEYOND THE ROOT DOOR
    After the true ending, chapter 2 opens onto the land above: five outdoor regions to walk, from a windy hill to a village in the treetops, crossed on a map Popo draws as you go. Friends fight at your side, campfires are your resting places, each region has its own keeper, and four of them hide a burrow with weapons of their own.

    PLAY YOUR WAY
    Keyboard or gamepad, with remappable controls. Popo's Cheer assist mode, warnings readable without color, and options to tone down shake, flashes and rumble. Eleven languages.

    Character sprites, portraits and illustrations were made from originals generated with a Google Gemini image model, then converted to pixel art and touched up by hand.

### 한국어 (현지화)
    큰 나무가 시들어 간다. 뿌리를 타고 번진 보라색 실이 땅속 이웃들을 하나둘 감아, 지나는 이를 막아서게 만들었다. 아기 두더지 나일이 처음으로 혼자 굴을 나서 뿌리를 따라 내려간다.

    두더지답게 싸운다
    박자에 맞추면 더 세지는 발톱 콤보, 적을 벽까지 밀어붙이는 강타, 땅속으로 파고들어 공격을 흘리고 솟구쳐 들이받기, 돌진과 던지기를 되받아치는 받아치기. 적은 공격하기 전에 붉게 예고한다 — 띠는 받아치고, 원은 피하자.

    런마다 새 길
    갈래 지도에서 다음 굴을 고른다. 굴·둥지·저장고·샘·실타래, 매번 새로 파인다. 깊이 내려갈수록 어두워지는 지대 넷, 지대마다 다른 생물과 위험한 바닥, 길 끝마다 기다리는 길의 주인. 모은 반딧불과 씨앗은 쓰러져도 잃지 않는다.

    이웃을 깨워 마을로
    실에 물든 이웃을 이기면 실이 풀린다. 토끼 모모, 다람쥐 도토, 아르마딜로 콩이…… 깨어난 이웃은 큰 나무 아래 마을에 자리를 잡고, 나무는 다시 꽃을 피운다. 모모·도토·콩이를 깨우면 직접 골라 내려갈 수도 있다 — 뒷발차기와 멀리뛰기, 멀리서 던지는 도토리, 또는 공격을 튕겨 내고 굴러 가는 등딱지.

    더 파고들 것
    • 큰 나무 재주: 세 갈래 × 여덟 깊이, 캐릭터마다 따로
    • 실뜨기 1~10 단계, 실의 꿈(보스 다시 싸우기), 이웃의 부탁, 발자국 목표, 도감과 앨범
    • 엔딩을 본 뒤 열리는 넷째 길

    뿌리 문 너머
    참 엔딩 뒤에는 2장이 땅 위로 열린다. 바람 부는 언덕에서 나무 꼭대기 마을까지, 걸어 다니는 지역 다섯을 포포가 그려 가는 지도로 잇는다. 친구가 곁에서 함께 싸우고, 모닥불에서 쉬어 간다. 지역마다 주인이 있고, 그 가운데 네 곳에는 숨은 굴과 그곳의 무기가 있다.

    내 방식대로
    키보드·게임패드, 버튼 바꾸기. 포포의 응원(도움 모드), 색 없이도 읽히는 예고, 흔들림·번쩍임·진동 줄이기. 열한 언어.

    캐릭터 스프라이트·초상화·일러스트는 Google Gemini 이미지 모델로 그린 원본을 도트로 옮겨 손으로 다듬은 것입니다.

## 페이지 → Media carousel (필수: 1개 이상, 1920×1080)
**영상(2026-11-17, 2026-12-01 새 나일로 다시)**: 영어 게임 화면 + 게임이 낸 효과음 + 장면마다 고른 곡, 29초 1920×1080 H.264 30fps·AAC 48kHz(Epic 권장). 레포에는 넣지 않고(바뀔 때마다 12MB) 도구로 다시 만든다:
영상 덮개(썸네일) `docs/epic/media/video-cover-1920x1080.png`·`.jpg` = 영상 속 한 칸(넓은 방 "Parried!", 찍은 칸 ×2 — 꾸민 카드는 영상과 달라 어색했다, 사장 2026-11-17), 대안 `video-cover-alt-*`(무무). `cargo build --release --target wasm32-unknown-unknown --features clip` → `tools/web/assemble.py` + clip wasm → `tools/store/trailer_capture.js`(장면마다 — `tools/site/shots.js`의 걸음 파일, 줄 이름·초는 `trailer.py`의 `SCENES` 위 주석) → `python3 tools/store/trailer.py <찍은 폴더> nail_trailer_en.mp4`. 효과음은 녹음이 아니라 오디오 플러그인 기록으로 다시 섞는다(가짜 시계로 찍으니 실제 소리가 칸과 맞지 않는다).
**영상 규격(Epic Storefront Media Guide "Media Carousel Assets File Specifications", 2026-12-01 원문 확인)**: 1920×1080 · ≤300MB · 30 또는 60fps · MP4 · Quality "High" · 소리 AAC 스테레오 48kHz **320kbps**. 코덱 이름은 문서에 없다. 영상 정책(Content Requirements "Media Asset Policies"): **덮개가 검으면 안 된다**(캐러셀 미리 보기가 빈 칸으로 보인다) · 영상은 내 것이어야 한다 · 등급 기관의 등급 표시를 넣지 않는다 · 다른 플랫폼을 언급할 때만 Epic 법적 고지.
**2026-12-01 "저번에도 비디오가 안 올라갔던 것 같은데"**: 원인은 KB에 적혀 있었다(`guides/game-trailer-from-web-build.md` 함정) — **휴대폰(iPhone 사파리)에서 대화 앱·파일 앱의 파일을 바로 고르면 올리기 진행 막대가 조금 차고 멈췄다. 기기에 다운로드한 뒤 다시 고르니 올라갔다(2026-11-17). 영상 파일 탓이 아니었다**(해시가 원본과 같았다). PC 브라우저가 가장 무난하다. 대화 앱으로 받은 그림은 줄어들어 "1920×1080이어야 한다"로 거절되니 그림은 레포의 raw 주소로 받는다. — 처음에 Claude가 이 기록을 찾지 못하고 파일을 의심해 규격과 견줬는데, 그때 찾은 다른 점 셋(소리 192kbps → 규격 320 · H.264 레벨 5.0 → 4.2 · 검은 첫 칸)은 원인이 아니라 **미리 맞춘 것**이다. 영상 원본은 비공개 에셋 레포의 Release `media` 첨부(세션에서는 첨부를 올릴 수 없다 — 사장이 끌어다 놓는다).
순서대로 `carousel-1-meadow` → `2-hall` → `3-boss` → `4-village` → `5-water` → `6-doto`. **2026-12-01 새 나일로 다시 만듦**(v1.0.2) — `docs/epic/shots`는 공식 페이지 영어 장 `site/img/s_*_en.png`(`tools/site/shots.js`로 찍음)와 물길 굴 한 장(같은 도구의 클립 칸). 세로 표지 `offer-portrait`의 나일도 새 걷는 띠. 영상(트레일러)과 덮개도 같은 날 새 나일로 다시 만들었다(사장 "트레일러 다시 만들어") — 29.4초, 장면·구간은 `tools/store/trailer.py`의 `SCENES`, 마을은 자라는 네 단계를 같은 자리에서 이어 붙임(사장 "점점 기물이 많아지는 식으로"), 덮개는 **영상의 처음 카드**(타이틀 그림 + 로고, `trailer.py --cover` — 사장 2026-12-01 "그냥 타이틀 같은 느낌으로": 영상이 이 카드로 시작하니 덮개와 영상이 이어진다), 대안 `video-cover-alt-*`는 넓은 방 36번 칸(×2).
**1.0.3·1.0.4 때는 다시 찍지 않았다**(사장 2026-12-04 "저 정도면 괜찮네? 실제 키 캐릭터나 이런 것들은 변경 없는 것이니까 마이너"): 달라진 것은 굴 미니맵·빛 그림자·문 자리·예고 색·부술 것 그림 정도. 다음에 다시 찍는 때는 캐릭터·장면이 바뀔 때(2장 v1.1.0, Steam 상점 열 때).
**2026-12-28(v1.1.0 뒤) — 들판 열 장을 더했다**(사장 "스토어용 이미지나 동영상은? 에픽스토어 스토어설정에 넣을 녀석들 업데이트 해야하지 않을까?" · "너무 컨텐츠 갯수에 목숨걸지 말고, 이런 저런 재미가 있다는 식으로"): `carousel-7`~`16`. 앞의 여섯 장은 그대로 둔다(1장 화면은 그 뒤로 바뀌지 않았다). 모두 12-25 그림이 들어간 뒤의 영어 화면이고, 그림 속 글은 게임 화면의 것뿐이다(장 번호 같은 개발 용어 없음). 걷는 장면은 개발판을 `tools/site/steps_field.js`로, 싸우는 장면은 찍기 전용 빌드(`--features clip`)를 `tools/store/trailer_capture.js`로 찍은 칸에서 골랐다 — 다시 찍으면 흐름이 달라지니 칸을 보고 다시 고른다.

| 그림 | 무엇 | 찍은 줄 · 칸 |
|---|---|---|
| `7-hill` | 햇볕 언덕을 걷는다 — 야영 자리·말풍선 수다·큰 풀 | `M4 사라진 발자국` 걸음 `hill`의 3 |
| `8-together` | 모모와 함께 치기 | `T3 동행: 손 칸 가득`, 특기 키 한 번(`KEYS="-:1.2,KeyL:0.15,-:9"`), 칸 36 |
| `9-stork` | 언덕의 주인 황새 | `M9 꿈: 두두` 칸 128 |
| `10-beaver` | 물가 숲의 주인 비버 — 물이 찬 마당 | `M9 꿈: 다루` 칸 340 |
| `11-canopy` | 나무 위 마을 | `M6 다투는 마을 뒤` 걸음 `canopy`의 5 |
| `12-magpies` | 수관의 주인 까치 내외(친구 하나와 함께) | `M6 꼭대기: 까치 내외(시험대)` 칸 60 |
| `13-lift` | 오르는 바구니 지키기 | `M6 오르는 바구니(T4)` `ENTERS=4` 칸 80 |
| `14-garden` | 잊힌 정원 — 자란 덩굴·심는 자리 | `M7 잊힌 정원: 볕 드는 뜰` 걸음 `garden`의 1 |
| `15-ridge` | 바람 부는 틈을 건너는 줄 | `M8 바람 너머: 여행자 셋의 짐` 걸음 `ridge`의 3 |
| `16-warden` | 바람 고개의 주인 — 묶는 줄과 바람 | `M9 꿈: 조청 할배` 칸 245 |
| `17-pond` | 못의 나룻배 — 긴 배에 앉은 나일과 포포, 물살과 섬(2026-12-28 더함, 0496 — **1.1.1이 나간 뒤에 올린다**: 1.1.0 게임의 배는 이 그림과 다르다) | `M5 물가 숲: 숨은 못의 물고기 떼`를 `POND=1 STEPS=tools/site/steps_boat.js`로, `h_e01` |

- 주인 싸움 셋(9·10·16)은 "M9 꿈" 줄이라 오른쪽 아래에 옅은 시계(★ 0:08.3)가 있다. 눈에 거슬리면 그 장만 이야기 줄(`M4 황새` 등)에서 다시 찍는다.
- **못의 나룻배 장면은 없다** — 배에 탄 모습 그림을 새로 받는 중이다(0494, 사장 2026-12-28 "배에 탄 모습을 그리는게 더 젛지 않을까?"). 받으면 그 그림으로 찍어 한 장 더한다.
- 다 넣지 않아도 된다. 싸움·걷기·친구·마을이 번갈아 나오게 고른다면: 영상 → `1-meadow` → `8-together` → `11-canopy` → `3-boss` → `7-hill` → `10-beaver` → `4-village` → `15-ridge` → `13-lift` → `2-hall` → `14-garden` → `16-warden`(나머지는 예비).
- 포털에 올리는 것은 사장 몫이다(이 그림들은 레포에만 있다 — raw 주소로 받는다, 위 "휴대폰에서 올리기" 함정 참고).

**영상도 2026-12-28에 새로 만들었다**(같은 요청) — 52.0초 · 23MB, 1920×1080 H.264 High@4.2 30fps · AAC 스테레오 48kHz(목표 320kbps, 잰 평균 285kbps) · -17.1 LUFS · 꼭대기 -1.1dBFS, 첫 칸은 타이틀 카드(검지 않다). 차례: 타이틀 카드 → 굴 아래의 싸움 다섯(들판 무리 · 넓은 방 · 물든 아르마딜로 · 모모로 싸우기 · 물길 굴의 주인) → 뿌리 문 너머 열(모모와 함께 치기 · 황새 · 콩이와 함께 치기 · 비버 · 나무 위 마을 걷기 · 오르는 바구니 · 까치 내외 · 어치 · 줄 건너기 · 바람 고개의 주인) → 자라는 마을 네 단계 → "Out now" 카드. 글자는 앞뒤 카드의 로고와 "Out now"뿐이다(장 번호 없음). 장면·구간·찍은 줄은 `tools/store/trailer.py`의 `SCENES`·`FIELD_TAKES`. 1장 장면도 같은 날 다시 찍었다(옛 칸이 남아 있지 않았다). 덮개 `video-cover-1920x1080`은 그대로다(영상의 처음 카드 — 다시 만들어도 같은 그림). 못의 나룻배 장면은 영상에도 없다(위와 같은 까닭). 공식 페이지용 짧은 클립(`trailer.py --site`)은 다시 만들지 않았다 — 지금 만들면 같은 장면 목록(들판 포함)으로 나온다.

**게임 화면은 영어로**(Epic 검토 2026-11-13 반려: "Media Carousel 그림에 영어가 아닌 글" — 처음엔 한국어 공식 페이지 스크린숏을 썼다). 원본은 `docs/epic/shots/*.png`(960×540, `tools/store/shots_en.js`가 en-US로 찍은 것에서 고름) → `epic_media.py`가 ×2. 다른 언어 화면을 보이고 싶으면 그 언어의 현지화(Localization) 페이지에만 넣는다. Epic은 영상 하나를 권한다(1920×1080 MP4, 30·60fps, ≤300MB, AAC 스테레오 48kHz) — 트레일러는 따로.

## IARC 등급 (2026-11-06 설문, Epic Games Store에서)
- Global Rating ID: `e2dc4e64-c235-82d2-8a40-3fbbabbe1eed` — 제품 Naïl: Under the Roots, 회사 Beardworks. **IARC에 참여한 다른 상점**(Google Play·Microsoft·ONE store 등)에 낼 때 "Global Rating ID / IARC Certificate ID"를 묻는 칸에 이 값을 넣으면 같은 설문을 다시 하지 않는다. Steam은 IARC 참여 상점이 아니다.
- 지역별 등급(한국 게임위 포함)은 IARC "Live Rating Notice" 메일의 표에 있다 — 앱인토스 같은 IARC 밖 플랫폼은 그 한국 등급을 따로 적는다.
- 업데이트로 설문 답(폭력·결제·이용자 간 소통 등)이 바뀌면 설문을 다시 해 새 등급을 받는다. 한국 판매를 켰다면 업데이트마다 content notes(0276 E5).

## 업데이트마다 content notes (한국 판매, 0276 E5)
한국에 팔면 **모든 업데이트에 content notes**(무엇이 바뀌었나)를 낸다 — 등급에 걸리는 변화면 Epic이 게임위로 보낸다(Epic "Game Rating Korea" 원문, 2026-11-04 KB `reference/game-business/selling-an-indie-game-rules-and-numbers.md`). 포털에서 어느 칸에 넣는지는 아직 화면으로 확인 못 함 — 업데이트를 검토에 낼 때 묻는 칸에. **2,000자 안**(포털이 받지 않는다 — 1.0.4 첫 글이 2,700자라 줄였다, 2026-12-04), 줄마다 `- 갈래: 내용.` 한 꼴로. 영어로 쓰고, 등급 설문 답(폭력·결제·이용자 간 소통·확률형 아이템)이 바뀌었는지를 꼭 적는다.

### 2026-12-30 — 1.1.1 긴 나룻배 (빌드 `1.1.1-d6af03c-windows`·`-macos`, 2026-12-30 store-deploy 실행 run 52650927912 — 플랫폼·라벨·출시는 사장이 포털에서, 앞 빌드 1.1.0-31392d3. Android 고침은 PC 상점 글에 넣지 않는다. 캐러셀 `17-pond`는 이 판을 포털에서 낸 뒤에 올린다)
    Version 1.1.1: a new, longer ferry picture with seated riders, and fixes.
    Rating: no changes to violence, language, in-game purchases, user interaction or randomized items. The IARC answers are unchanged.

    - Art: the pond ferry is redrawn longer; the player character and the companion Popo sit inside it instead of standing, and a second companion rides at the stern.
    - Fixes: moored boats rest on the water instead of covering the bank; a companion notices the school of fish from slightly farther away; the boat stays drawn at the pier until boarded during the night scene, also after quitting and continuing; companions stand on open ground beside the player when entering an area or getting back up, not inside bushes, walls or deep water.
    - No new enemies, characters, items, currencies or purchases.

#### 1.1.1 플레이어용 패치 노트(상점 소식·패치 노트 칸)
영어:

    Version 1.1.1 — The Long Ferry

    The ferry
    - The ferry on the Waterside Wood pond is longer and has new art. Naïl sits in the middle, Popo sits at the bow, and a friend who came along rides at the stern.
    - Boats moored at the pier and on the island shore rest out on the water with only the bow on land, so they no longer cover the grass where you stand to board.
    - Popo spots the school of fish from a little farther off as you row toward it.

    Fixes
    - During the night at the ferry landing, the boat stays at the pier until you board it. Quitting and continuing at that point no longer leaves a "Board the boat" prompt over empty water.
    - At dawn on the island, the prompt picks the boat right away.
    - When you enter a region or get back up after falling, Popo and your friend stand on open ground beside you instead of inside bushes or deep water.

    Your save carries over.

한국어:

    버전 1.1.1 — 긴 나룻배

    나룻배
    - 물가 숲의 못을 건너는 나룻배가 새 그림으로 길어졌습니다. 나일은 배 가운데에, 포포는 뱃머리에 앉고, 함께 온 친구는 고물에 탑니다.
    - 선착 끝과 섬 기슭에 댄 배가 물 쪽으로 나앉았습니다. 뱃머리만 뭍에 걸쳐, 오르려고 서는 풀밭을 덮지 않습니다.
    - 배를 저어 다가갈 때 포포가 물고기 떼를 조금 더 넉넉한 거리에서 알아봅니다.

    고침
    - 나루의 밤에 밧줄이 풀린 뒤에도 배에 오를 때까지 선착 끝에 배가 보입니다. 그 사이에 게임을 닫았다 이어 해도 빈 물 앞에 "배에 오르기"만 뜨지 않습니다.
    - 날이 샌 섬에서 배 곁에 서면 바로 배에 오를 수 있습니다.
    - 들판에 들어서거나 쓰러졌다 다시 설 때, 포포와 함께 온 친구가 덤불이나 깊은 물 속이 아니라 설 수 있는 곁에 섭니다.

    기록은 그대로 이어집니다.

### 2026-12-28 — 1.1.0 2장 (빌드 `1.1.0-31392d3-windows`·`-macos`, 2026-12-28 store-deploy 실행 run 52198258490. 소개 글의 "뿌리 문 너머" 문단도 포털에 옮겨 붙일 것. **업적 10개를 더하고 총 XP를 1,000 → 1,500으로 늘려야 한다** — `docs/decisions/0479`)
    Version 1.1.0: Chapter 2, a new story chapter included at no extra cost, which opens after the true ending.
    Rating: no changes to language, in-game purchases, user interaction or randomized items. Violence: the same cartoon animal fights with no blood or gore; beaten foes run off or calm down. The IARC answers are unchanged.

    - Areas: five outdoor regions past a small starting meadow, walked as continuous maps, plus a hand-drawn map to walk between them and four hidden burrows.
    - Play: wind and tall grass, water levels and a small ferry, climbing layers and rope bridges, vines that grow in sun and wither in shade, rope crossings. Up to one friend fights beside the player with a team-up strike.
    - Characters: new animal folk to talk to, five region bosses who are freed and not killed, about a dozen new insect and spider foes.
    - Items: sixteen weapons and five charms, earned by play only; a third charm slot.
    - Story: new scenes and short choices, optional favors, lantern stories for five new people, 25 journal goals, five boss rematches, 10 achievements.
    - Finished regions can also be walked as Momo, Doto or Kongi. Chapter 1 saves carry over.
    - Balance: Kongi, a playable character, starts rolling as a ball sooner and now strikes nearby foes when unrolling after the roll.
    - No new currencies, purchases, ads, online play or data collection. All text in 11 languages.

#### 1.1.0 플레이어용 패치 노트(상점 소식·패치 노트 칸)
영어:

    Version 1.1.0 — Chapter 2: Beyond the Root Door

    After the true ending, return to the village once more as Naïl. A door in the roots behind the great tree opens onto the land above.

    New regions
    - Walk Sunny Hill, Waterside Wood, Canopy Village, Forgotten Garden and Beyond the Wind, and cross between them on a map Popo draws as you go.
    - Each region plays its own way: circling winds, sluices and a ferry, rope bridges high in the branches, vines that follow the sun, and ropes to cross in the wind.
    - Rest at campfires. If you fall in the fields, you wake where you last rested.

    Side by side
    - Momo, Kongi, Susu and Doto fight at your side. Fill the hand gauge and press special to strike together.
    - Regions whose story is finished can be walked as Momo, Doto or Kongi.
    - Kongi hits back: roll as a ball, then unroll to strike nearby foes. The roll also starts sooner.

    More to find
    - Four hidden burrows with sixteen new weapons, a charm from each region's keeper and a third charm slot.
    - Optional favors, nature surveys and hidden paths, and lantern stories for five new people.
    - 25 journal goals, five more Thread Dreams and 10 achievements.

    Your chapter 1 save carries over.

한국어:

    버전 1.1.0 — 2장: 뿌리 문 너머

    참 엔딩을 본 다음 나일로 마을에 다시 들어서면, 큰 나무 뒤 뿌리의 문이 땅 위로 열립니다.

    새 지역
    - 햇볕 언덕·물가 숲·수관 마을·잊힌 정원·바람 너머를 걷고, 지역 사이는 포포가 그려 가는 지도 위를 걸어서 넘습니다.
    - 지역마다 놀이가 다릅니다. 맴도는 바람, 물목과 나룻배, 나뭇가지 위의 밧줄 다리, 볕을 따라 자라는 덩굴, 바람 속에 건너는 줄.
    - 모닥불에서 쉽니다. 들판에서 쓰러지면 마지막으로 쉰 자리에서 깨어납니다.

    나란히
    - 모모·콩이·수수·도토가 곁에서 싸웁니다. 손 칸이 차면 특기 버튼으로 함께 칩니다.
    - 이야기를 다 푼 지역은 모모·도토·콩이로도 걸을 수 있습니다.
    - 콩이는 공으로 굴러 가다 몸을 펴면 둘레의 적을 칩니다. 구르기도 전보다 빨리 시작됩니다.

    더 찾을 것
    - 숨은 굴 4곳과 새 무기 16개, 지역의 주인이 건네는 장신구, 장신구 셋째 칸.
    - 지나쳐도 되는 부탁과 생태 조사·숨은 길, 새로 만난 다섯 사람의 등불 이야기.
    - 발자국 25개, 실의 꿈 5개, 업적 10개.

    1장의 기록은 그대로 이어집니다.

### 2026-12-14 — 1.0.9 (빌드 `1.0.9-173b474-windows`·`-macos`, 2026-12-14 store-deploy 실행 run 49296861344 — 플랫폼·라벨·출시는 사장이 포털에서, 앞 빌드 1.0.8-5504e50)
    Version 1.0.9: neighbor requests can be taken on together, and a few fixes.
    Rating: no changes to violence, language, in-game purchases, user interaction or randomized items. The IARC answers are unchanged.

    - Requests: several village neighbors' requests can be open at the same time; each run places one unfound request item that fits that burrow's area; a run played as the neighbor who asked never holds that neighbor's own item.
    - Characters: Susu also waits by the village campfire while Susu's request is due or open, so it can be finished without returning to the first camp.
    - Fixes: continuing a run in the middle of a path no longer shows the camp's "HP is full" notice inside the burrow; Doto and Kongi come up head first when rising to the village after an ending.
    - Interface: the album's full view flips between seen pictures and closes with confirm or back; touch devices get their own album hints and the arrow buttons scroll the list; help text explains the new request rules in all eleven languages.
    - No new enemies, characters, items, currencies or purchases.

#### 1.0.9 플레이어용 패치 노트(상점 소식·패치 노트 칸)
영어:

    Version 1.0.9 — Favors Side by Side

    Neighbor requests
    - You can take on several neighbors' requests at once, so one that drags on no longer holds up the others or their journal goals.
    - Each run places one item you still need to find, picked to fit that burrow's area, so a request tied to another area no longer blocks the rest.
    - A run played as the neighbor who asked never holds that neighbor's own item.
    - Susu also waits by the village campfire while Susu's request is due or open, so you can finish it without going back to the first camp.

    Fixes
    - Continuing a run in the middle of a path no longer carries the camp's "HP is full" notice into the burrow.
    - In the album's full view, left and right flip through the pictures you've seen, and confirm or back closes it.
    - The album has its own touch hints, and the ▲▼ buttons scroll the list.
    - Doto and Kongi now come up head first when they rise to the village after an ending.

한국어:

    버전 1.0.9 — 이웃의 부탁 여럿

    이웃의 부탁
    - 이웃의 부탁을 여럿 함께 들어 둘 수 있어, 한 부탁이 늘어져도 다른 부탁과 그 저널 목표가 기다리지 않습니다.
    - 런마다 아직 못 찾은 물건 하나가 그 굴 지대에 맞게 놓여, 다른 지대에 정해진 부탁이 뒤의 부탁을 막지 않습니다.
    - 부탁한 이웃 자신으로 걷는 런에는 그 이웃의 물건이 놓이지 않습니다.
    - 수수의 부탁을 들을 차례이거나 열린 동안 수수가 마을 모닥불 곁에도 서서, 첫 쉼터로 돌아가지 않아도 부탁을 끝낼 수 있습니다.

    고침
    - 길 가운데서 이어할 때 쉼터의 "체력이 가득 찼다" 알림이 굴까지 따라오던 것을 고쳤습니다.
    - 앨범 크게 보기에서 ←→로 본 그림끼리 넘기고, 확인·뒤로로 닫습니다.
    - 앨범에 터치 기기용 안내가 따로 생겼고, ▲▼ 단추는 목록을 굴립니다.
    - 엔딩 뒤 마을로 올라올 때 도토·콩이가 머리부터 올라옵니다.

### 2026-12-12 — 1.0.8 (빌드 `1.0.8-5504e50-windows`·`-macos`, 2026-12-12 store-deploy 실행 run 48957351468 — 플랫폼·라벨·출시는 사장이 포털에서, 앞 빌드 1.0.7-c66e3b0)
    Version 1.0.8: light effects in fights and a round of fixes.
    Rating: no changes to language, in-game purchases, user interaction or randomized items. Violence: heavy hits and parries now leave a brief soft light where they land; enemies are the same cute animals and there is no blood or gore. The IARC answers are unchanged.

    - Visuals: heavy hits and parries briefly light up their surroundings; water under campfires and glowing mushrooms reflects light; two bosses' shockwaves slightly bend the screen (follows the screen-shake setting).
    - Fixes: knockback no longer pushes characters into or through walls; dizzy enemies show three circling stars; leaving while fallen settles the fall first; the key used to get back up no longer triggers an attack.
    - Text: lines that ran past their box in some languages now fit or end with an ellipsis; tidier intro, settings, controls, status and help screens.
    - Saving: the game pauses and saves when the app is sent to the background.
    - Interface: floor items are no longer pulled through walls; the HUD hides while paused; the smoke from a defeated enemy is now see-through and clears faster; the parry effect is toned down; wall-impact effects appear where the body meets the wall, grazing a wall no longer counts as a wall slam, wall slams burst with the full white impact while heavy hits and finishers burst a short white strike effect forward and add an earthy shock; combo finishers now wall slam too, and a heavy hit or finisher that defeats an enemy near a wall slams it into the wall; the tutorial's first weapon lands a few steps away so it is picked up on purpose.
    - No new enemies, characters, currencies or purchases.

#### 1.0.8 플레이어용 패치 노트(상점 소식·패치 노트 칸)
영어:

    Version 1.0.8 — Light in the Fight

    Light
    - Heavy hits and parries leave a brief light where they land, brightening dark burrows and casting shadows.
    - Water under campfires and glowing mushrooms catches the light.
    - Clover's and Mumu's shockwaves gently bend the screen (follows the shake setting).

    Fixes
    - Hard knockback no longer pushes enemies, training dummies, sleeping foes or you into or through walls.
    - Dizzy enemies show three circling stars.
    - Leaving or closing the game while fallen settles the fall first; the key pressed to get back up no longer swings or dodges.
    - Text that ran past its box in some languages now fits or ends with "…", and several screens got tidier layouts.
    - The game pauses and saves when you switch away from it.
    - Weapons and charms on the floor are no longer pulled through walls, and the HUD hides while paused.
    - The smoke from a defeated enemy is see-through and clears faster, so it no longer hides the fight.
    - A successful parry flashes less: a fainter burst, one ring, fewer sparks and a softer light.
    - When an enemy is knocked into a wall or Kongi rolls off one, the debris bursts where it meets the wall.
    - An enemy that only grazes a wall while flying no longer takes wall-slam damage.
    - Wall slams now burst with the full white impact from the wall, while heavy hits add an earthy shock of dirt, so the two no longer look alike.
    - Heavy hits and combo finishers burst a white strike effect forward from where they land, so they read clearly again.
    - Combo finishers now cause wall slams too, and a heavy hit or finisher that defeats an enemy near a wall carries it into the wall.
    - In the tutorial, the first weapon lands a few steps away and the training dummy stands apart from it.

한국어:

    버전 1.0.8 — 싸움의 빛

    빛
    - 센 타와 받아치기가 터지는 자리에 잠깐 빛이 놓여 어두운 굴을 밝히고 그림자를 드리웁니다.
    - 모닥불·야광버섯 아래 물에 빛이 비칩니다.
    - 토끼풀·무무의 충격파가 지나가면 화면이 살짝 굽습니다(설정의 흔들림을 따릅니다).

    고침
    - 강타에 밀려난 적·허수아비·자는 적, 그리고 내 몸이 벽에 박히거나 벽 너머로 나가던 것을 고쳤습니다.
    - 어질어질한 적의 머리 위로 별 셋이 돕니다.
    - 쓰러진 채 나가거나 창을 닫아도 쓰러짐을 먼저 치르고, 다시 서려고 누른 키가 휘두르기·구르기로 나가지 않습니다.
    - 여러 언어에서 칸을 넘던 글이 맞게 들어가거나 …로 끝나고, 여러 화면의 글 자리를 다듬었습니다.
    - 다른 창으로 나가면 게임이 멈추고 저장합니다.
    - 바닥의 무기·장신구가 벽을 뚫고 끌려오지 않고, 일시정지 중에는 체력·게이지 표시를 감춥니다.
    - 쓰러진 적에게서 피는 연기가 반쯤 비치고 빨리 흩어져 싸움을 가리지 않습니다.
    - 받아치기에 성공했을 때의 반짝임·고리·불똥·빛을 덜어 냈습니다.
    - 적이 벽에 박히거나 콩이가 굴러 벽에 튕길 때 파편이 벽에 닿은 자리에서 튑니다.
    - 날아가던 적이 벽을 스치기만 해도 벽 쿵 피해를 받던 것을 고쳤습니다.
    - 벽 쿵은 흰 충격이 벽에서 끝까지 터지고, 강타에는 흙빛 충격이 더해져 둘이 다르게 보입니다.
    - 강타·콤보 마무리 타가 맞는 순간 흰 타격 그림이 미는 쪽으로 터져 잘 보입니다.
    - 콤보 마무리 타도 벽 쿵을 내고, 강타·마무리 타로 쓰러뜨린 적도 벽 가까이면 벽까지 밀려 벽 쿵과 함께 쓰러집니다.
    - 튜토리얼의 첫 무기가 몇 걸음 떨어진 곳에 떨어지고, 허수아비도 그 자리에서 떨어져 섭니다.

### 2026-12-10 — 1.0.7 (빌드 `1.0.7-c66e3b0-windows`·`-macos`, 2026-12-10 store-deploy 실행 run 48503088557 — 플랫폼·라벨·출시는 사장이 포털에서, 앞 빌드 1.0.6-095c54f. 소개 글의 "골라 플레이"에 콩이를 넣었다 — 포털에 옮겨 붙일 것)
    Version 1.0.7: a fourth playable character, Kongi the armadillo.
    Rating: no changes to language, in-game purchases, user interaction or randomized items. Violence: the new character fights the same cute animal enemies with headbutts and by rolling into them, using the same stylized hit effects as before. There is no blood or gore; the IARC answers are unchanged.

    - Characters: Kongi, an armadillo met at the end of the third path, can be chosen as a fourth playable character after the player frees Kongi.
    - Moves: headbutt combo and charged headbutt; a curl that bounces attacks and projectiles back and shoves nearby enemies away when it ends (no damage); a rolling special that bounces off walls.
    - Items: five helmets and three charms used only by Kongi, a Kongi branch on the talent tree, two journal goals.
    - Story: new dialogue lines and an ending scene for runs played as Kongi.
    - Dialogue: two neighbor lines changed to past tense; character portraits no longer cover the speaker's name.
    - Combat: a parry turns toward the attack that is about to land first (all characters). Damage and enemies are unchanged.
    - No new enemies, currencies or purchases.

#### 1.0.7 플레이어용 패치 노트(상점 소식·패치 노트 칸)
영어:

    Version 1.0.7 — Kongi Joins

    A fourth hero
    - Wake Kongi, the armadillo who guarded the door at the end of the third path, and you can pick Kongi on the village root path.
    - Headbutt: quick headbutt combos; keep holding and let go for a charged ram.
    - Curl (dodge): attacks and shots that touch the rolled-up shell bounce off and fill your gauge. Hold to stay curled longer, or hold and steer to roll off fast as a ball. Unrolling shoves nearby foes away.
    - Rolling Ram (special): Kongi becomes a ball that caroms off the walls.
    - Five helmets, three charms found only on Kongi's runs, Kongi's branch of the Great Tree and two journal goals.
    - Kongi's own story: Popo's send-off, empty seats at camp and in the village, meetings with Momo and Clover, and an ending in the deepest place.

    Combat
    - Parries now face the blow that lands first: if a charge, tongue or shot is about to hit when you attack, the swing turns to meet it. Otherwise it still goes where you aim.

    Small fixes
    - Momo and Susu no longer talk about past events as if they were still happening.
    - Portraits no longer cover the speaker's name in the dialogue box.

한국어:

    버전 1.0.7 — 넷째 캐릭터 콩이

    넷째 캐릭터
    - 셋째 길 끝에서 문을 지키던 아르마딜로 콩이를 깨우면, 마을 뿌리 길에서 골라 데리고 내려갈 수 있습니다.
    - 박치기: 머리로 들이받는 연타, 계속 누르다 떼면 모았다 들이받는 강타.
    - 웅크리기(회피): 말린 등딱지에 닿은 공격과 탄이 튕겨 나가고 게이지가 찹니다. 쥐고 있으면 더 오래 말고, 쥔 채 방향을 넣으면 공이 되어 빠르게 굴러 갑니다. 펼 때는 곁의 적을 밀칩니다.
    - 굴러 박기(필살기): 공이 되어 구르며 벽에 튕깁니다.
    - 투구 다섯, 콩이 런에서만 나오는 장신구 셋, 큰 나무의 콩이 갈래, 저널 둘.
    - 콩이의 이야기: 포포의 배웅, 쉼터와 마을의 빈 자리, 모모·토끼풀과의 만남, 가장 깊은 곳의 끝 장면.

    싸움
    - 받아치기가 먼저 닿는 공격 쪽을 봅니다: 공격을 누른 순간 곧 닿을 돌진·혀·탄이 있으면 휘두르기가 그쪽으로 돌아 받아칩니다. 없으면 전처럼 겨눈 쪽으로.

    작은 고침
    - 모모(가족이 돌아온 뒤)와 수수(참 엔딩 뒤)가 지난 일을 지금 일처럼 말하던 줄을 고쳤습니다.
    - 대화창에서 초상화가 이름표를 가리던 것을 고쳤습니다.

### 2026-12-08 — 1.0.6 (빌드 `1.0.6-095c54f-windows`·`-macos`, 2026-12-08 store-deploy 실행 run 48055194903 — 플랫폼·라벨·출시는 사장이 포털에서, 앞 빌드 1.0.5-fa19cf2. 법적 정보 푸터는 그대로 © Beardworks 한 줄 — 크레딧은 게임 설정 → 라이선스에)
    Version 1.0.6: calmer burrow floors, new hit effects and stickier webs.
    Rating: no changes to language, in-game purchases, user interaction or randomized items. Violence: hits now show small stylized effects (an impact burst, a splash of purple plant sap, a puff of smoke when an enemy is defeated). There is no blood or gore; the IARC answers are unchanged.

    - Visuals: floors in combat burrows have fewer decorations so enemies and attack warnings are easier to see.
    - Hit effects: impact bursts on strong hits, a small purple plant-sap splash on light hits, smoke when an enemy is defeated, a ring on a successful parry, circling stars over dazed enemies.
    - Enemies: an exclamation mark appears over an enemy the first time it chases the player through a door.
    - Hazards: silk webs slow the player more and cling briefly after leaving them; they glint like other breakable objects.
    - Interface: the selected quick slot has a single thin border; text sits centered in its boxes.
    - Village: the bag shows the equipment worn last run, and lantern and garden actions are saved right away.
    - No new enemies, weapons, items, currencies or story content.

#### 1.0.6 플레이어용 패치 노트(상점 소식·패치 노트 칸 — 위 content notes와 따로, 사장 2026-12-08)
영어:

    Version 1.0.6 — Quiet Burrows, Hits You Can Feel

    Calmer burrows
    - Burrow floors where you fight are less busy: fewer specks, stones, tufts and glowing mushrooms, so enemies and attack warnings stand out. The deep zone keeps a few more mushrooms to light the way.
    - The white-silk burrow floor now shows faint web patterns.

    New hit effects
    - Finishers, heavy strikes and burrow bursts land with an impact burst.
    - Light hits splash a little purple root sap.
    - Defeated enemies vanish in a puff of smoke.
    - A successful parry flashes a cold ring.
    - Dazed enemies have stars circling their heads.

    Enemies and hazards
    - In fight rooms whose doors stay open, an enemy shows a "!" the first time it chases you through a door.
    - Silk webs slow you much more and cling to your feet for a moment after you step off. Webs now glint like other breakable objects, so you know you can cut them.

    Interface
    - Text sits centered in its boxes instead of hugging the top edge.
    - The selected quick slot has a single thin border.

    Village
    - Your bag in the village shows the weapon and charms you wore last run, and remembers changes you make there.
    - The "new" dot on a help topic clears once you read it.
    - Lantern and garden actions are saved right away.

한국어:

    버전 1.0.6 — 조용한 굴, 손에 닿는 타격

    차분해진 굴
    - 싸우는 굴의 바닥에서 잔 점·돌·풀포기·야광버섯을 덜어, 적과 공격 예고가 먼저 보입니다. 어두운 심층에는 길잡이 버섯을 조금 더 남겼습니다.
    - 흰 실 굴의 바닥에 옅은 실 그물 무늬가 생겼습니다.

    새 타격 효과
    - 마무리·강타·솟구치기에 충격 터짐이 납니다.
    - 평타에는 보라 뿌리 진액이 조금 튑니다.
    - 쓰러진 적은 연기로 사라집니다.
    - 받아치기에 성공하면 차가운 빛 고리가 번쩍입니다.
    - 어질어질한 적의 머리 위에 별이 돕니다.

    적과 장애물
    - 문이 잠기지 않는 싸움방에서, 적이 처음 문을 넘어 쫓아올 때 머리 위에 "!"가 뜹니다.
    - 흰 실 그물에 걸리면 훨씬 느려지고, 벗어난 뒤에도 잠깐 실이 발에 붙습니다. 그물이 다른 부술 것처럼 반짝여 끊을 수 있다는 걸 알 수 있습니다.

    화면
    - 글자가 글상자 위에 붙지 않고 가운데에 옵니다.
    - 고른 빠른 칸은 얇은 한 겹 테로 표시합니다.

    마을
    - 마을에서 가방을 열면 지난 런에 낀 무기·장신구가 보이고, 마을에서 바꾼 것도 남습니다.
    - 안내 주제의 "새" 점은 그 주제를 보면 사라집니다.
    - 등불 맡기기·텃밭은 바로 저장됩니다.

### 2026-12-04 — 1.0.5 (빌드 `1.0.5-fa19cf2-windows`·`-macos`, 2026-12-04 store-deploy 실행 run 47358348721 — 라벨·출시는 사장이 포털에서, 앞 빌드 1.0.4-3a3f4e2)
    Version 1.0.5: small fixes to the final fight, the talent screen and falling rocks.
    Rating: no changes to violence, language, in-game purchases, user interaction or randomized items. The IARC answers are unchanged.

    - Final fight: the last thick thread now travels toward the player where it can be seen, flashes with a short sound just before it arrives, and has a longer parry window (about 0.3 s). Parrying works facing any direction, and a parried thread flies back to its source before it unravels. Cutting the third knot resets the wrap count.
    - Talents: either-or talent cards slide open with a short animation when pressed.
    - Drops: breakable objects drop fewer berries (12% to 5%); treasure chests give a weapon or charm more often (10% to 20%). These are in-game rewards only, not purchases.
    - Hazards: falling rocks land only on floor the player can walk to.
    - No new enemies, weapons, items, currencies or story content. No text changes.

### 2026-12-04 — 1.0.4 (빌드 `1.0.4-3a3f4e2-windows`·`-macos`, 2026-12-04 store-deploy로 올림 — 라벨·출시는 사장이 포털에서, 앞 빌드 1.0.3-c8de4e3)
    Version 1.0.4: the game fills more screen shapes, and enemy attacks are easier to read.
    Rating: no changes to violence, language, in-game purchases, user interaction or randomized items. The IARC answers are unchanged.

    - Screen: the game fills 16:10, 4:3 and 21:9 screens with no black borders. Only very wide 32:9 screens keep side bars. Pixels stay sharp, and you see a little more of the area.
    - Screen: fixed-size rooms have ground out to the screen edge. Cutscene bars touch the top and bottom edges. Illustrations and the title art are shown on black.
    - Window: the window can no longer be made smaller than the game screen (320x180).
    - Attacks: an enemy's outline flashes, with a short sound, just before it attacks. Floor warnings use a color that stands out from the floor and fill up 0.25 s before the hit. Enemy damage and timing are unchanged.
    - Enemies: enemies walk around pillars, rocks and thorn bushes.
    - Root hearts: up to two root hearts (+1 max health) from Path Keepers now stay for the next run. Shop hearts last one run. The health cap is unchanged.
    - Equipment: each character's weapons and charms stay equipped for the next run.
    - Interface: HUD panels fade when the character is near them. Either-or talents show as one slot with stacked cards.
    - Art: new art for breakable objects, which leave a broken stump for a moment. New dig-down animations for all three characters. New soil, roots and rock in the descent scene.
    - Fixes: the character was drawn beside the tunnel during the descent on wide screens. The exit arrow showed for an exit that was already on screen. Quest items could be placed on top of a chest.
    - Content: no new enemies, weapons, items, currencies or story. Text: 3 lines added or changed in all 11 languages (parry help, root heart help, root heart description).

### 2026-12-03 — 1.0.3 (빌드 `1.0.3-c8de4e3-windows`·`-macos`, 앞 빌드 1.0.2-15e3cca)
    Quality-of-life update: burrow minimap, lighting, and room layout variety.
    No changes to violence, language, in-game purchases, user interaction, or randomized items; the IARC questionnaire answers are unchanged.
    - Minimap: a small map in the top-right corner of burrows shows visited rooms, outlines of rooms behind doors, and the reward each room gives. It can be turned off in Settings.
    - Map tab (pause menu): draws the terrain of visited rooms and marks the current screen; a second layer shows the whole route.
    - Lighting: glowing mushrooms and carried light cast shadows shaped like nearby characters and objects; a faint ambient shadow is always present. Visual only.
    - Burrow layout: doors are placed at varying spots and some are wide; short winding passages with no combat connect some rooms; wide rooms can be L-shaped or 2x2; the camera leans toward the next room near an open door.
    - About one combat room per burrow does not lock its doors; its enemies follow the player through the doors. Same enemies, same damage, same rewards as before.
    - The route map opened at the end of a burrow can be closed and reopened.
    - No new enemies, weapons, items, currencies, or story content. Text updated in all 11 languages.

### 2026-12-01 — 1.0.2 (빌드 `1.0.2-15e3cca-windows`·`-macos`, 앞 빌드 1.0.1-9b4480d — 2026-11-25부터 Live)
    Content update: village side activities, new art, and fixes.
    No changes to violence, language, in-game purchases, user interaction, or randomized items; the IARC questionnaire answers are unchanged.
    - Neighbor lanterns: in the village hub, spend banked glowbugs (in-game currency earned by playing; no real money) to give a lantern to each of six neighbors and hear three short, gentle story scenes from each (18 dialogue scenes, text only, all 11 languages).
    - Village garden: plant flower and berry seeds in three plots; they grow between runs. Berries are a healing item that already existed.
    - Art: the player character's sprite was redrawn; weapons, charms, quest items, pickups and burrow hazards have new pixel art. No new enemies, weapons, or combat mechanics.
    - Talent screen: cell icons redrawn. Attack warning markers on the floor are more transparent (visual aid only; damage and enemy behavior unchanged).
    - Journal tab shows the neighbor favor in progress. Text in all 11 languages reviewed.

### 2026-11-23 — 1.0.1 (빌드 `1.0.1-9b4480d-windows`·`-macos`, 앞 빌드 1.0.0-be1ac3f)
    Bug fixes and quality-of-life changes only. No new content.
    No changes to violence, language, in-game purchases, user interaction, or randomized items; the IARC questionnaire answers are unchanged.
    - Windows: the C runtime is now built into the executable, so the game starts on PCs without the Visual C++ Redistributable.
    - Menus: the map key also closes the menu it opened; holding two opposite movement keys follows the one pressed last.
    - Great Tree (talent screen): removed the goal pin; pick-one-of-two cells are framed together and show the other option's name.
    - Village window: neighbor icons in the notebook; removed a flickering highlight in the packing tab.
    - Text updated in all 11 languages for the talent screen changes.

### 2026-11-20 — 1.0.0 (빌드 `1.0.0-be1ac3f`, 앞 빌드 0.9.1-63f5da6)
    Bug fixes and quality-of-life changes only. No new content.
    No changes to violence, language, in-game purchases, user interaction, or randomized items; the IARC questionnaire answers are unchanged.
    - Charge attack warnings: the warning lane now fills exactly when the charging enemy reaches the player (timing aid only; damage and enemy behavior unchanged).
    - The game now pauses and saves when its window is minimized.
    - The in-game version label now shows 1.0.0.
    - Help text updated in all 11 languages to describe the new warning timing.

