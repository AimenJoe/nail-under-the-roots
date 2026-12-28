# 2장 둘째 지역(물가 숲) 그림 프롬프트

◆3 설문(2026-12-08)의 답 "만들기 시작할 때 목록과 프롬프트를 대화로 — 언덕과 같은 차례". 누가 무엇인지는 `docs/chapter-2/regions.md` "물가 숲"(적 표·주인 표·드는 것)과 `docs/chapter-2.md` "사람"(미루·다루). 쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 물가 숲은 짙은 흙·젖은 돌·물(파랑)이다. 언덕처럼 초록을 피하는 것보다 **파랑과 짙은 갈색을 피한다** — 물방개는 짙은 몸이면 물 칸에서 사라진다(등에 밝은 노란 테).

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받은 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 물방개 시트(4×2) | `sprites/ref/ref_redo_style.png` | `sprites/diving_beetle_v1.png` | `mobs_ai.py` `MOBS` 한 줄(24칸) |
| 2 | 미루(수달 나루지기) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/miru_concepts.png` | 실제 크기 시안 → 고르기(대화) |
| 2 | 다루(비버 둑 목수, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/daru_concepts.png` | 같음 |
| 3 | 고른 안으로 미루 시트·걷기 영상·캐릭터 시트·초상화 넷 | 고른 안 | `sprites/miru_v1.png`·`miru_walk_v1.gif`·`sheets/miru.png`·`sheets/miru_portraits_v1.png` | 언덕의 라미와 같은 길(`neighbors_ai.py`·`ai_portraits.py`) |
| 3 | 고른 안으로 다루 시트 두 장(3×2씩)·캐릭터 시트·초상화 넷·새끼 셋 | 고른 안 | `sprites/daru_v1.png`·`daru_v1b.png`·`sheets/daru.png`·`sheets/daru_portraits_v1.png`·`sprites/kits_v1.png` | 두두와 같은 길(`mobs_ai.py` 48칸) |
| 4 | 물가의 것 세 장(큰 것 다섯 · 물목과 말뚝 다섯 · 작은 것 셋) | `sprites/ref/ref_hub_style.png` | `sprites/water_big_v1.png`·`water_weir_v1.png`·`water_small_v1.png` | 언덕 10-2·10-3과 같은 틀(`hill_ai.py`처럼) |
| 5 | 일러스트 `water_gate` — 물문 앞의 수달과 비버(맺음 장면) | `sheets/daru.png`·`sheets/miru.png`·`sheets/kongi.png`·`sprites/kits_v1.png` | `illust/water_gate.png` | `ai_illust.py` `AI_SCENES` |
| 7 | 수달 아이 시트(1×3) · 선반의 조개 하나 — 고르는 일 ① 조개 목걸이(0448) | `sheets/miru.png`·`sprites/ref/ref_redo_style.png` / `sprites/ref/ref_hub_style.png` | `sprites/otter_kid_v1.png`·`sprites/ending_small_shell_v1.png` | `neighbors_ai.py` 한 줄 · 선반 작은 것 변환기 표 한 칸 |
| 8 | 선반의 물고기 비늘 하나 — 고르는 일 ② 숨은 못의 물고기 떼(0449) | `sprites/ref/ref_hub_style.png` | `sprites/ending_small_scale_v1.png` | 선반 작은 것 변환기 표 한 칸 |
| 9 | 배에 탄 모습 한 장(빈 긴 배 · 앉은 Naïl · 앉은 포포) | `sheets/nail_v2.png` · `sheets/popo.png` · 지금 게임의 나룻배(9-1) | `sprites/boat_riders_v1.png`·`sprites/boat_riders_together_v1.png` — **받음(2026-12-28)** | 못의 나룻배(0494)의 배와 탄 이를 바꾼다 — **붙임(2026-12-28, 0496)**: `tools/art/boat_ai.py` → `assets/art/boat.png`(배는 가로만 1.2배, 앉은 둘은 서 있는 그림과 머리 너비가 같게). `_together_`는 본보기라 변환하지 않는다 |
| — | 콩이 동행 걷기 | 없음 — 지금 `kongi.png` 걷기 넷을 쓴다 | | |

타일(둑·선착·물목·수위 두 장)은 먼저 팩(Sunnyside 물가)과 코드로 짜 보고, 모자라면 그때 목록을 낸다.
곡(밤 변주)은 CC0에서 Claude가 고른다(`make_audio.py`).

## 1. 물방개 (체력 3, 물 칸에 잠겼다가 곁의 땅으로 솟는다 — 솟는 동안 안 맞는다)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a round little DIVING BEETLE, a smooth oval shell in deep olive-brown with a BRIGHT YELLOW rim all
around the edge of the shell, a small head with two short stubby antennae, and two big flat paddle-like hind legs
with a fringe. It is a real water bug drawn as a cute game creature: bouncy and curious, never scary. It is NOT evil
or corrupted: glossy black eyes with one white highlight, no red glow, no purple threads, no mouth line. Draw the
legs and antennae THICK and bold (at least 3 pixel blocks wide), because the game shrinks the sheet a lot.
Dark plum outline (#2B1D2A) of one color around the whole silhouette. Do NOT use blue on the beetle.

Size: the beetle is about half as tall as the raccoon in the reference, round and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects, no water.
1. standing   2. walking (paddle legs forward)   3. walking (paddle legs back)   4. crouching low, about to dive
5. only the top of the shell and the eyes showing, the rest hidden below (submerged; draw just the visible top part
with a flat bottom edge)   6. bursting up and forward out of the ground, legs spread
7. hurt (flinching back, eyes squeezed shut)   8. knocked out: lying on its back, legs curled up, eyes closed
```

## 2. 미루 · 다루 — 1단계 생김새 여섯 안(새 대화마다 `ref_redo_style.png` 한 장)

### 미루 (수달, 나루지기 — 물이 말라 배가 안 떠서 애가 탄다. 말이 빠르고 걱정이 많지만 배를 모는 솜씨는 자랑이다)
```
Character design exploration for a NEIGHBOR character in a cute top-down pixel art action game: MIRU, a river
OTTER who runs the little ferry of a riverside wood. The stream has dried up and the boat cannot float, so Miru is
worried and talks fast — warm, proud of steering the boat, easy to like.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Miru in a 3x2 grid, each standing upright in a 3/4 top-down view facing right, each
about as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as an otter from its silhouette alone, even when shrunk to 28 pixels tall: a long sleek body,
a small round head with tiny round ears, a wide pale muzzle with whiskers drawn thick, a long thick tapering tail,
webbed paws, glossy chestnut-brown fur with a cream throat and belly, big kind dark eyes with a white highlight,
no mouth line. Give each design a ferryman's thing: a long wooden pushing pole, a coil of rope, a small oilcloth
hat or a neck scarf. Vary the six: slim and tall / round and chubby / a wide straw ferry hat / a striped neck scarf
and a rope over the shoulder / holding the pole in both paws, worried / an older one with grey whiskers.
Never draw blue fur or blue clothes as the main color (the game's ground is water).
```

### 다루 (비버, 둑 목수 — 물문 앞 둑이 제 집. "둑은 집이야. 집을 헐라고?" 고집 세고 자랑스럽지만 새끼 셋의 부모. 무섭지 않다)
```
Character design exploration for the BOSS of a region in a cute top-down pixel art action game: DARU, a BEAVER
who builds and guards a big dam of logs and sticks. The dam is Daru's home, and three little kits live behind it.
Daru is not a villain: big, stubborn, proud of the dam, a hard-working carpenter, worried for the kits, and in the
end gentle. The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone
shading, light from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Daru in a 3x2 grid, each standing upright in a 3/4 top-down view facing right, each
about TWICE as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as a beaver from its silhouette alone, even when shrunk to 44 pixels tall: a big round
heavy body, small round ears, two big orange front teeth, a BIG flat paddle tail with a crisscross pattern (drawn
large and clear), warm brown fur with a lighter muzzle, kind dark eyes with a white highlight. Keep it cute and
rounded. Give each design a carpenter's things: a gnawed stick, a leather tool apron, wood chips stuck in the fur,
a pencil-like twig behind one ear. Vary the six: tall and broad / round and fluffy / a carpenter's apron / a big
log carried on the shoulder / an old one with a chipped tooth / arms crossed, stubborn. Never draw red glowing
eyes, purple threads or anything scary. Never blue as the main color.
```

## 받은 것(2026-12-08)
- 1 물방개 → `sprites/diving_beetle_v1.png`(✦ 지움) → `mobs_ai.py` `diving_beetle`(24칸, 게임 칸 8 = 잠김) → `assets/art/diving_beetle.png`.
  적 `물방개`를 만들 때 쓴다(M5).
- 2 미루 여섯 안 → `sprites/miru_concepts.png` · 다루 여섯 안 → `sprites/daru_concepts.png`(✦ 지움).
- 3-1 미루 시트 → `sprites/miru_v1.png`(✦ 지움, 여섯 칸 다 맞음) — 걷기 영상 첫 칸 `sprites/ref/ref_miru_walk_first.png`를 만들어 둠.
- 3-2~3-9 한꺼번에(2026-12-08, ✦ 지움): 미루 걷기 영상 `sprites/miru_walk_v1.gif`·캐릭터 시트 `sheets/miru.png`·초상화
  `sheets/miru_portraits_v1.png`(→ `miru_<표정>.png` 넷) · 다루 시트 `sprites/daru_v1.png`·`daru_v1b.png`·캐릭터 시트
  `sheets/daru.png`·초상화 `sheets/daru_portraits_v1.png`(→ `daru_<표정>.png` 넷) · 새끼 셋 `sprites/kits_v1.png`.
  - 미루: 다 맞다 → `neighbors_ai.py` `miru`(32칸 — 가는 장대는 줄이기 전에 굵은 띠로 `sprite_ai.thick_lines`, 작은 눈은
    `eye_min`), 걷기 넷은 영상 2·7·13·18칸(`walk_ai.CLIPS`), 초상화 칸 51~54.
  - 다루: **캐릭터 시트·초상화(둥글고 복슬, 귀 뒤에 연필)와 스프라이트 시트 두 장(날씬한 몸, 머리에 잎 달린 가지)이 다른
    비버다.** 까닭은 Claude의 프롬프트: 고른 안의 귀 뒤 물건을 연필이 아니라 "twig"로 잘못 적었고, 시트 프롬프트는
    고른 안 한 장만 붙여 몸집이 빠졌다(nano-banana-prompts 0-2 "시트에서 몸집이 빠지기 쉽다"). 초상화·캐릭터 시트가 고른
    안에 맞으니 그쪽이 기준 — 스프라이트 시트 두 장만 아래 3-10·3-11로 다시 받는다(받은 v1은 기록으로 둔다). 초상화는 칸 55~58.
  - 3-10·3-11 다시 받음(2026-12-09) → `sprites/daru_v2.png`·`daru_v2b.png`(✦ 지움): 캐릭터 시트와 같은 둥근 비버·연필 —
    `mobs_ai.py` `daru`(48칸, 표의 `file`로 v2를 읽는다) → `assets/art/daru.png`. 서기 칸은 시트처럼 가지를 들고 있다.
  - 새끼 셋: 날씬한 시트 쪽 그림체지만 새끼라 몸집이 달라도 읽힌다(둥근 머리·주황 앞니·격자 꼬리) — 그대로 쓴다.
- 4·5 받음(2026-12-09, ✦ 지움):
  - 4-1 → `sprites/water_big_v1.png`: 다섯 다 맞다 → `water_ai.py`(48칸 0~4) → `assets/art/water.png`. 수달네 집·누운 배는
    지도에 바로 쓴다(`render/wild.rs draw_otter_house`·`draw_dry_boat` — 그림이 없으면 옛 코드 그림). 배 안의 장대는 29px에서 거의
    안 보이지만 배로 읽힌다.
  - 4-2 → 두 판이 왔다. 첫 판 `sprites/water_weir_v0.png`는 열린 물목의 빗장이 기둥에서 떨어져 따로 섰다(기록으로 둔다).
    둘째 판 `sprites/water_weir_v1.png`를 쓴다(칸 5~9): 물목 둘이 같은 기둥 · 말뚝 띠 1·2·3이 끈 끝까지 또렷하다.
    말뚝은 16px에서 띠 수가 뭉개져 21px로 키웠다(띠 수가 색약에도 남는 신호다).
  - 4-3 → `sprites/water_small_v1.png`: 조개 목걸이·수달의 조개는 맞다. **비버 이빨 조각은 다시**: 12px로 줄이면 주황
    덩어리(봉지·하트)로 읽히고 이빨로 안 읽힌다 — 이빨은 길쭉한 끌 모양이어야 한다. 아래 4-4로 한 장 더. 셋 다 부탁 물건·장신구·
    선물을 만들 때 `quests_ai.py`·`charms_ai.py`로 옮긴다. 수달의 조개는 2026-12-10 길머리 선반(0374)에 먼저 놓였다 —
    `water_ai.py` 칸 10(`art::WATER_CLAM`). 새끼 셋(`sprites/kits_v1.png`)도 같은 날 칸 11~16으로(0373 고침).
  - 5 → `illust/water_gate.png`: 맞다 → `ai_illust.py`(`FOCUS` 콩이·다루 얼굴) → `assets/art/illust/water_gate.png`,
    `Illust::WaterGate`(W-7을 만들 때 튼다). 콩이가 화면 높이의 절반 아래까지 내려와 대화창에 반쯤 걸린다 — W-7은 이 그림
    동안 내레이션 한 줄뿐이라 그대로 둔다(줄이 늘면 그때 판정).

- 6-1·6-2·6-3·4-4 받음(2026-12-10, ✦ 지움 — **0382**): `water_big2_v1.png`·`water_small2_v1.png`·`kongi_step_v1.png`·`water_tooth_v2.png`
  → `water2_ai.py`(64칸 열 장) → `assets/art/water2.png`. 쓰러진 나무·둑 통나무 벽·걷어 쌓은 가지·자루·짐 깔판·갈대 포기·통나무 끝·
  물 위 다리·콩이 디딤돌 둘을 넣었다. **큰 배**(갑판이 싸우는 자리라 늘이면 점 크기가 섞인다)와 **장대**(비스듬한 1점 선)는 코드 그림 그대로.
  이빨 v2는 끌 모양으로 읽힌다 — 부탁 물건·장신구를 만들 때 옮긴다.

### 4-4. 비버 이빨 조각 다시 → `sprites/water_tooth_v2.png`
새 대화. 첨부: ① `sprites/ref/ref_hub_style.png`(그림체만).
```
Draw ONE new small game object in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

This object is shown VERY SMALL in the game (as small as the red berry in the reference), as a charm lying on the ground,
so keep it SIMPLE and BOLD: at most 4 colors, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Do NOT use blue, pink or purple.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One object in the middle, no text, no shadows, no glow, no sparkles.
It must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the object. No ground, no characters.
Beaver tooth chip: ONE single beaver front tooth standing upright, clearly a TOOTH: a tall narrow rectangle about twice as tall
as it is wide, with a flat straight chisel edge at the bottom and one small corner chipped off. The front of the tooth is bright
ORANGE, the back edge is cream white. A short loop of brown leather cord is tied through a small hole at the top of the tooth.
```

### 고른 안(Claude 정함 2026-12-08 — 0331, 게임 크기 시안으로)
미루를 28px·다루를 44px로 줄여 흙빛·물빛 바탕에 나란히 놓고 골랐다(시안은 대화로 보임).
| | 고른 것 | 까닭 | 바꾸려면 |
|---|---|---|---|
| 미루 | **③ 밀짚 나룻 모자 + 비스듬한 장대** | 28px에서도 넓은 모자 윤곽 하나로 "나루지기"가 읽힌다. 마른 몸이라 둥근 다루와 나란히 서도 수달·비버가 갈린다(②의 둥근 몸은 다루와 겹쳤다). 모자의 밀짚빛이 흙·물 바닥 둘 다에서 떠오른다 | 아래 프롬프트의 첫 첨부를 다른 안으로(`miru_concepts.png`에서 잘라 `ref/ref_miru_pick.png`) |
| 다루 | **② 둥글고 복슬한 몸 + 연장 띠·갉은 막대** | 44px에서 꼬리 격자무늬와 앞니가 가장 또렷하고, 꼬리가 몸 뒤(왼쪽)에 와서 오른쪽 보기 시트에 맞는다(③·⑥은 꼬리가 앞쪽). 밝은 배가 짙은 흙 바닥에서 떠오르고, 둥근 몸이 "무섭지 않은 주인"에 맞는다. 앞치마(①③)는 짙은 갈색이라 흙에 묻혔다 | 같음(`ref/ref_daru_pick.png`) |

## 3. 2단계 시트(고른 안으로)
**프롬프트는 칸마다 통째로 복사해 붙인다** — 다른 칸을 고쳐 쓰라는 칸은 없다(사장 2026-12-08). 칸마다 새 대화, 첨부는 적힌 차례대로.

### 3-1. 미루 시트 → `sprites/miru_v1.png` — **받음(2026-12-08)**
서기·숨·빠른 말 / 기쁨·장대 밀기·걱정 여섯 칸이 프롬프트대로 왔다(✦ 지움). 받은 프롬프트(기록):
```
Redraw the river otter from the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of the
second attached image (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left).
The second image is only a style reference: do not draw those animals. Keep Miru's design exactly as in the first
image (chestnut fur, cream throat and belly, the wide straw ferry hat, the long wooden pole). The big shiny eye and
the whiskers must be visible in every frame. Draw the whiskers, the pole and the tail THICK (at least 2-3 pixel
blocks), because the game shrinks the sheet a lot. Never blue fur or blue clothes.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no water, no effects. Every frame the same character size and the same pixel block size, facing right in
a 3/4 top-down view, feet on the same baseline.
Row 1: (1) idle: standing, holding the pole upright beside it; (2) idle breathing: body 1 pixel lower;
       (3) talking fast: leaning forward, one paw raised and open, the pole in the other paw.
Row 2: (1) happy and proud: eyes closed in a smile, the pole raised high like a flag; (2) poling: both paws on the
       pole, pushing it down and back as if steering a boat; (3) worried: both paws on its cheeks, ears flat, the pole
       leaning on its shoulder.
```

### 3-2. 미루 걷기 영상 → `sprites/miru_walk_v1.gif`
새 대화(영상). 첫 칸으로 넣을 그림: `sprites/ref/ref_miru_walk_first.png`(받은 시트의 서기 칸을 마젠타 16:9 판 가운데에 두 배로).
```
Keep the camera fixed. Keep the otter's size, proportions, colors and pixel art style exactly as in the first frame,
always seen from the side, facing right. The otter walks in place: quick short steps, one foot then the other, the
long wooden pole held upright in one paw and swinging a little, the wide straw hat bobbing, the thick tail swaying
behind. Plain magenta background, no camera movement, no zoom, no extra objects, no text, no water. 3 seconds, a
smooth loop.
```

### 3-3. 미루 캐릭터 시트 → `sheets/miru.png`
새 대화. 첨부: ① `sprites/ref/ref_miru_pick.png` ② `sheets/popo.png`(그림체만).
```
Create a character reference sheet for a cozy pixel-art game: the river otter from the first attached image,
standing, shown from the front and from a three-quarter view side by side on a plain light background (#E8E0D0),
full body, same proportions and colors as the first image. Miru: a river otter, the ferry-keeper of a riverside
wood, with glossy chestnut-brown fur, a cream throat and belly, a wide pale muzzle with thick whiskers, small round
ears, a long thick tapering tail, webbed paws, big kind dark eyes, a wide woven straw ferry hat and a long wooden
pushing pole. Quick-talking, a little worried, proud of steering the boat. Use the second attached image only as a
style reference for line, palette and pixel density: clean dark plum outline, fur drawn as a few big soft shapes
with 3-4 flat shades (not many thin spikes, no noisy texture), a clean face. Take Miru's design only from the first
image. Never blue fur or blue clothes. A clean, wordless image with no title, labels or color swatches.
Aspect ratio 16:9.
```

### 3-4. 미루 초상화 넷 → `sheets/miru_portraits_v1.png`
새 대화. 첨부: ① 3-3에서 받은 `sheets/miru.png` 하나만.
```
Using the attached character sheet of Miru, create a 2x2 grid of four dialogue portraits of the same character for
the same game. The four panels are squares of the same size, each with the same head-and-shoulders framing,
centered, facing slightly to the right, with the brim of the straw hat fully inside the panel and the top of the
wooden pole held in one paw visible at the bottom, on the same plain flat light background (#E8E0D0). The four
panels are identical except for the face: the same size, position, body, paw, hat, pole, colors and pixel style.
Top left: calm, a little anxious, whiskers down.
Top right: happy, eyes closed in a smile, whiskers up.
Bottom left: worried, brows raised, mouth slightly open, talking fast.
Bottom right: proud, chin up, a confident little smile.
Exactly four panels and exactly one Miru in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, clothing, colors and pixel style exactly the
same as the sheet. Aspect ratio 1:1.
```

### 3-5. 다루 시트 첫 장 → `sprites/daru_v1.png`
게임 칸 48(키 약 44px). 새 대화. 첨부: ① `sprites/ref/ref_daru_pick.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the beaver from the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of the second
attached image (chunky pixels, dark plum outline, soft 3-4 tone shading, light from the top-left). The second image
is only a style reference: do not draw those animals. Keep Daru's design exactly as in the first image (round fluffy
brown body, lighter belly and muzzle, the tool belt, the twig behind the ear, two big orange front teeth, the BIG
flat paddle tail with a crisscross pattern). Daru is a boss but not a villain: never red glowing eyes, purple
threads or anything scary. The tail and the teeth stay big and clear in every frame. Dark plum outline (#2B1D2A) of
one color around the whole silhouette. Never blue as the main color.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no water, no effects, no motion lines. Every frame the same beaver size and the same pixel block size,
side view facing RIGHT (the tail behind, on the left), feet on the same baseline.
Row 1: (1) standing; (2) standing, breathing: body 1 pixel lower; (3) walking: a heavy waddling step forward.
Row 2: (1) tail slap wind-up: the big tail raised high over its back; (2) tail slap: the tail smacked flat down
       behind it, body bouncing; (3) log push: leaning forward with both paws on a short log lying in front of it,
       about to roll it.
```

### 3-6. 다루 시트 둘째 장 → `sprites/daru_v1b.png`
새 대화. 첨부: ① 3-5에서 받은 `sprites/daru_v1.png` 하나만.
```
Using the attached sprite sheet of Daru the beaver (same beaver, same size, same pixel block size, same colors and
outline), draw six more frames in the same pixel style. Keep Daru's design exactly as in the sheet: round fluffy
brown body, lighter belly and muzzle, the tool belt, the twig behind the ear, two big orange front teeth, the BIG
flat paddle tail with a crisscross pattern. Daru is a boss but not a villain: never red glowing eyes, purple threads
or anything scary. The tail and the teeth stay big and clear in every frame.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no water, no wood chips flying, no motion lines. Every frame the same beaver size and the same pixel
block size, side view facing RIGHT (the tail behind, on the left), feet on the same baseline.
Row 1: (1) gnawing: standing on its hind legs, front paws and teeth on a thin tree trunk in front of it (draw the
       trunk only from its feet to its head); (2) gnaw dash wind-up: crouched low, teeth bared, eyes narrowed;
       (3) gnaw dash: lunging forward low and fast, teeth first.
Row 2: (1) arms crossed, stubborn, chin up (talking); (2) hurt: flinching back, fur ruffled, eyes squeezed shut;
       (3) done: sitting down, the tail lowered flat on the ground, looking down gently (the fight is over, not
       dead).
```

### 3-7. 다루 캐릭터 시트 → `sheets/daru.png`
초상화와 맺음 일러스트(5 `water_gate`)가 이것을 쓴다. 새 대화. 첨부: ① `sprites/ref/ref_daru_pick.png` ② `sheets/popo.png`(그림체만).
```
Create a character reference sheet for a cozy pixel-art game: the beaver from the first attached image, standing,
shown from the front and from a three-quarter view side by side on a plain light background (#E8E0D0), full body,
same proportions and colors as the first image. Daru: a big round beaver, the dam carpenter of a riverside wood,
with thick fluffy warm-brown fur, a lighter tan belly and muzzle, small round ears, two big orange front teeth, big
dark eyes under heavy brows, a twig tucked behind one ear, a leather tool belt with a small mallet, and a BIG flat
paddle tail with a crisscross pattern. Stubborn and proud, but a gentle parent of three kits; never scary, never a
villain. Use the second attached image only as a style reference for line, palette and pixel density: clean dark
plum outline, fur drawn as a few big soft shapes with 3-4 flat shades (not many thin spikes, no noisy texture), a
clean face. Take Daru's design only from the first image. Never blue as the main color. A clean, wordless image with
no title, labels or color swatches. Aspect ratio 16:9.
```

### 3-8. 다루 초상화 넷 → `sheets/daru_portraits_v1.png`
새 대화. 첨부: ① 3-7에서 받은 `sheets/daru.png` 하나만.
```
Using the attached character sheet of Daru, create a 2x2 grid of four dialogue portraits of the same character for
the same game. The four panels are squares of the same size, each with the same head-and-shoulders framing,
centered, facing slightly to the right, with the twig behind one ear fully inside the panel and the top of the
tool belt with the small mallet visible at the bottom, on the same plain flat light background (#E8E0D0). The four
panels are identical except for the face: the same size, position, body, ears, twig, colors and pixel style. The
two big orange front teeth show in every panel.
Top left: stubborn, brows down, teeth showing.
Top right: proud, chin up, a big toothy grin.
Bottom left: worried, ears down, looking aside.
Bottom right: gentle, eyes soft, a small smile.
Exactly four panels and exactly one Daru in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, colors and pixel style exactly the same as the
sheet. Never scary. Aspect ratio 1:1.
```

### 3-9. 다루네 새끼 셋 → `sprites/kits_v1.png`
새 대화. 첨부: ① 3-5에서 받은 `sprites/daru_v1.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Draw three beaver kits, the children of the beaver in the first attached sprite sheet, as a pixel art sprite sheet
in EXACTLY the same pixel style, colors and dark plum outline as the first image. The second attached image is only
a style reference: do not draw those animals. Each kit is about one third as tall as the adult beaver, very round,
with warm-brown fluffy fur, a lighter belly, two small orange front teeth, a small flat paddle tail with the
crisscross pattern, and big shiny eyes. Make the three kits easy to tell apart: kit 1 has a wood chip on its head,
kit 2 is a little bigger than the others, kit 3 holds a small twig in its paws. Never scary, never blue.

3 columns x 2 rows, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows, no
ground, no water, no effects. Column 1 is kit 1, column 2 is kit 2, column 3 is kit 3. Every frame the same pixel
block size, side view facing RIGHT, feet on the same baseline.
Row 1: each kit standing.
Row 2: the same kit happy, jumping a little, eyes closed in a smile.
```

### 3-10. 다루 시트 첫 장 다시 → `sprites/daru_v2.png`
새 대화. 첨부: ① `sheets/daru.png`(받은 다루 캐릭터 시트) ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the beaver from the first attached character sheet as a pixel art sprite sheet, in EXACTLY the pixel style of
the second attached image (chunky pixels, dark plum outline, soft 3-4 tone shading, light from the top-left). The
second image is only a style reference: do not draw those animals. Keep Daru's design exactly as in the first image:
a BIG ROUND beaver whose body is almost as wide as it is tall, a big round fluffy head with no visible neck, thick
fluffy warm-brown fur, a lighter tan belly and muzzle, small round ears, two big orange front teeth, a yellow pencil
tucked behind one ear, a leather tool belt with a small silver hammer, and a BIG flat paddle tail with a crisscross
pattern. Do not make Daru slim or otter-like, and do not put leaves or a twig on the head. Daru is a boss but not a
villain: never red glowing eyes, purple threads or anything scary. The tail, the teeth and the pencil stay big and
clear in every frame. Dark plum outline (#2B1D2A) of one color around the whole silhouette. Never blue as the main
color.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no water, no effects, no motion lines. Every frame the same beaver size and the same pixel block size,
side view facing RIGHT (the tail behind, on the left), feet on the same baseline.
Row 1: (1) standing; (2) standing, breathing: body 1 pixel lower; (3) walking: a heavy waddling step forward.
Row 2: (1) tail slap wind-up: the big tail raised high over its back; (2) tail slap: the tail smacked flat down
       behind it, body bouncing; (3) log push: leaning forward with both paws on a short log lying in front of it,
       about to roll it.
```

### 3-11. 다루 시트 둘째 장 다시 → `sprites/daru_v2b.png`
새 대화. 첨부: ① 3-10에서 받은 `sprites/daru_v2.png` ② `sheets/daru.png`(받은 다루 캐릭터 시트).
```
Using the first attached sprite sheet of Daru the beaver (same beaver, same size, same pixel block size, same colors
and outline), draw six more frames in the same pixel style. The second attached image is Daru's character sheet: keep
the design exactly as in both images: a BIG ROUND beaver whose body is almost as wide as it is tall, a big round
fluffy head with no visible neck, a lighter tan belly and muzzle, two big orange front teeth, a yellow pencil tucked
behind one ear, a leather tool belt with a small silver hammer, and a BIG flat paddle tail with a crisscross pattern.
Do not make Daru slim or otter-like, and do not put leaves or a twig on the head. Daru is a boss but not a villain:
never red glowing eyes, purple threads or anything scary. The tail, the teeth and the pencil stay big and clear in
every frame.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no water, no wood chips flying, no motion lines. Every frame the same beaver size and the same pixel
block size, side view facing RIGHT (the tail behind, on the left), feet on the same baseline.
Row 1: (1) gnawing: standing on its hind legs, front paws and teeth on a thin tree trunk in front of it (draw the
       trunk only from its feet to its head); (2) gnaw dash wind-up: crouched low, teeth bared, eyes narrowed;
       (3) gnaw dash: lunging forward low and fast, teeth first.
Row 2: (1) arms crossed, stubborn, chin up (talking); (2) hurt: flinching back, fur ruffled, eyes squeezed shut;
       (3) done: sitting down, the tail lowered flat on the ground, looking down gently (the fight is over, not
       dead).
```

## 4. 물가의 것 — 세 장(언덕 10-2·10-3과 같은 틀)
여덟 가지를 한 장에 넣으면 크기가 너무 달라(집 ↔ 이빨 조각) 작은 것이 뭉개진다 — 크기끼리 세 장으로 나눴다. 셋 다 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
물 칸 위에 놓이는 것(배·통나무·말뚝)은 **파랑과 짙은 갈색을 피한다** — 바닥이 물(파랑)·젖은 흙(짙은 갈색)이다.

| 받는 것 | 받은 원본 이름 | 쓰는 곳 |
|---|---|---|
| 4-1 물가의 큰 것 다섯 | `sprites/water_big_v1.png` | 수달네 집(`draw_otter_house` 바꿈)·나룻배(`draw_dry_boat`·T5)·떠내려오는 통나무(`ferry` ②)·물문 닫힘·열림(`beaver` 끝) |
| 4-2 물목과 말뚝 다섯 | `sprites/water_weir_v1.png` | 물목 닫힘·열림(수위 S6)·같은 빛깔 말뚝 셋 |
| 4-3 물가의 작은 것 셋 | `sprites/water_small_v1.png` | 조개 목걸이(부탁 → `quests.png`)·비버 이빨 조각(주인의 것 → `charms.png`)·수달의 조개(선물) |

### 4-1. 물가의 큰 것 다섯 → `sprites/water_big_v1.png`
```
Draw five new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is two moles wide and two moles tall, 2 is one and a half moles wide and
one mole tall, 3 is two moles long and two thirds of a mole thick, 4 and 5 are two moles wide and one and a half moles tall.
Do NOT use blue, pink or purple in any of the objects. These objects sit on blue water and dark wet mud, so use LIGHT warm
wood and straw colors, never very dark brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no water, no grass, no characters. Seen from the same top-down three-quarter view as the reference.
1. Otter cottage: a small round cottage of light wooden planks with a thick golden straw roof, one round dark doorway at the
   front, one small warm-lit window, and a little fishing net hanging beside the door.
2. Ferry boat: a small empty flat-bottomed wooden boat seen from above at an angle, light planks, two seat boards across it,
   and one long wooden pushing pole lying inside the boat along its length.
3. Drifting log: one round log lying sideways, light warm bark, a pale cut end with rings, and one short broken branch stub
   with two green leaves on top.
4. Water gate, closed: a short straight section of a beaver dam built of stacked light logs and sticks, with a square wooden
   plank door set in the middle, shut.
5. The same water gate, open: the same dam section, the plank door slid up and resting on top, a dark empty opening below it.
```

### 4-2. 물목과 말뚝 다섯 → `sprites/water_weir_v1.png`
```
Draw five new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, next to blue water, so keep them SIMPLE and BOLD: big chunky shapes,
at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 and 2 are one mole wide and two thirds of a mole tall, 3 to 5 are a quarter
of a mole wide and two thirds of a mole tall.
Do NOT use blue, pink or purple in any of the objects. Use LIGHT warm wood, never very dark brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no water, no grass, no characters. Seen from the same top-down three-quarter view as the reference.
1. Wooden latch gate, closed: two short thick wooden posts with one thick wooden bar lying straight across between them, low down.
2. The same latch gate, open: the same two posts, the bar swung up and standing upright against the right post.
3. Marker stake with ONE band: a short pointed wooden stake with one wide bright ORANGE cloth band tied around its top.
4. Marker stake with TWO bands: the same stake with two wide bright YELLOW cloth bands tied around it, one above the other.
5. Marker stake with THREE bands: the same stake with three wide CREAM WHITE cloth bands tied around it, one above the other.
```

### 4-3. 물가의 작은 것 셋 → `sprites/water_small_v1.png`
```
Draw three new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, as treasures lying on the ground, so keep them SIMPLE and BOLD: big chunky
shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is half a mole wide, 2 is a third of a mole wide, 3 is half a mole wide.
Do NOT use blue, pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, three objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no water, no characters.
1. Shell necklace: a round loop of thick brown string with four small cream and peach-orange seashells threaded on it.
2. Beaver tooth chip: one big flat ORANGE beaver front tooth with a chipped corner, hanging from a short loop of brown leather cord.
3. Otter's clam: one big closed clam shell with wide ridges, cream with three warm golden stripes and one bright highlight.
```

## 5. 일러스트 `water_gate` — 물문 앞의 수달과 비버(W-7) → `illust/water_gate.png`
게임 640×360. 장면 글은 `docs/chapter-2/script.md` W-7("둑은 그대로 있었다. 문이 하나 생겼을 뿐이었다."). 새 대화. 첨부(생김새만, 그림은 일러스트로): ① `sheets/daru.png` ② `sheets/miru.png` ③ `sheets/kongi.png` ④ `sprites/kits_v1.png`.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: the friends have followed a dried-up stream into a riverside wood and found a beaver's dam holding back all the water. Nobody was wrong: the dam is the beaver family's home. The mood is warm and hopeful, everyone working together, with a little gentle humor; never scary, and there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of browns, moss greens, soft river blues and morning gold. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces and important things sit in the upper two-thirds; the bottom third is calm, simple ground, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene.
Daru (first attached image): a big round beaver with thick fluffy warm-brown fur, a lighter tan belly and muzzle, two big orange front teeth, a yellow pencil tucked behind one ear, a leather tool belt with a small silver hammer, and a big flat paddle tail with a crisscross pattern.
Miru (second attached image): a slim river otter with glossy chestnut-brown fur, a cream throat and belly, a wide pale muzzle with whiskers, a long thick tail, and a wide woven straw hat with a brown band.
Kongi (third attached image): a three-banded armadillo with pale beige skin, rosy cheeks, long upright rabbit-like ears with pink insides, and a round olive-grey banded shell.
The kits (fourth attached image): Daru's three small round beaver kits; one has a wood chip on its head, one is a little bigger, one holds a small leafy twig.
Match the attached references for the designs only; draw everyone as part of the full illustration, not as sprites.
Scene: A clear, fresh early morning in a riverside wood. Across the middle of the image runs a big beaver dam of stacked logs and sticks packed with mud; behind it, in the upper part of the image, a wide still pond reflects the morning sky and tall trees. In the middle of the dam, Daru stands on the logs and gnaws a neat square doorway into the dam with those big orange teeth, wood chips falling, looking focused and a little proud. Just to the left of Daru, Kongi is curled up tight into a round olive-grey armored ball, wedged into a narrow gap in the dam, holding back the water so Daru can work; only the tips of Kongi's long ears and one squeezed-shut eye peek out, brave but not happy about the water. From the right, Miru walks along the top of the dam carrying a long flat wooden plank on one shoulder for the new gate door, straw hat tilted, chattering. The three kits sit together on top of the dam beside Daru, watching; one waves its little paws. The feeling: the dam stays; it only gets a door. Daru, Kongi, Miru and the kits all sit in the upper two-thirds of the image; the bottom third is the dry pebbly stream bed below the dam with a thin first trickle of water starting to run through it, calm and simple, because a text box covers it. No other animals in this image. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```

## 6. 물가 숲에 남은 코드 그림 — 소품 세 장(◆4 답 2026-12-10, 0379)
◆4 설문 "물가 숲 남은 코드 그림 원본 → 지금 소품 시트로". 4와 같은 틀: 크기끼리 나눠 세 장 + 이빨 다시(4-4 그대로).
셋 다 새 대화. 6-1·6-2 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만), 6-3은 `sheets/kongi.png`도.
물 칸 위에 놓이는 것은 **파랑과 아주 짙은 갈색을 피한다**(바닥이 물·젖은 흙이다).

| 받는 것 | 받을 원본 이름 | 바꿀 코드 그림 |
|---|---|---|
| 6-1 물가의 큰 것 넷 | `sprites/water_big2_v1.png` | 떠내려가는 배(`draw_hull` — 3/4로 다시 그린 코드 그림, 0366)·쓰러진 나무(`fell_tree`)·둑 옆 통나무 벽(`draw_lodge_*`)·걷어 쌓은 가지(`draw_branch_heap`) |
| 6-2 물가의 작은 것 여섯 | `sprites/water_small2_v1.png` | 짐 자루·짐 깔개(`draw_cargo`)·갈대 포기(`draw_reed_row`)·배 장대·굴러오는 통나무 앞모습(`draw_log_upright`)·통나무 다리(`draw_bridge`) |
| 6-3 디딤돌 콩이 둘 | `sprites/kongi_step_v1.png` | 둑 허리 끝의 말린 콩이(디딤돌 — 지금은 `kongi.png` 공 칸을 늘려 씀) |
| 4-4 비버 이빨 조각 | `sprites/water_tooth_v2.png` | 위 4-4 그대로 |

### 6-1. 물가의 큰 것 넷 → `sprites/water_big2_v1.png`
```
Draw four new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is four moles long and one and a half moles tall, 2 is four moles long and
one mole tall, 3 is three moles wide and one mole tall, 4 is one and a half moles wide and one mole tall.
Do NOT use blue, pink or purple in any of the objects. These objects sit on blue water and dark wet mud, so use LIGHT warm
wood colors, never very dark brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
Two rows of two, four objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no water, no grass, no characters. Seen from the same top-down three-quarter view as the reference.
1. Big ferry boat, long side facing us: a wide flat-bottomed wooden boat seen from above at an angle, so we see the near side wall
   of light planks AND the empty inside floor with two seat boards across it. Pointed bow on the right, square stern on the left.
   Empty, nothing inside.
2. Fallen tree: one whole tree trunk lying flat on the ground from left to right, light warm bark, a pale torn stump end with
   rings on the left, a few short broken branches, and a round leafy green crown squashed flat on the right end.
3. Dam wall: a short straight piece of a beaver dam seen from the front, three rows of round light logs stacked on top of each
   other with their round cut ends facing us, packed with light mud and a few sticks poking out. The left and right ends are
   cut straight so several pieces can stand side by side.
4. Branch heap: a neat low pile of about six cut branches stacked crosswise, light bark, pale cut ends, two small green leaves.
```

### 6-2. 물가의 작은 것 여섯 → `sprites/water_small2_v1.png`
```
Draw six new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, next to blue water, so keep them SIMPLE and BOLD: big chunky shapes,
at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is half a mole wide and half a mole tall, 2 is one and a half moles wide and
a third of a mole tall, 3 is half a mole wide and one mole tall, 4 is two moles long and a sixth of a mole thick (still at least
3 blocks thick), 5 is two thirds of a mole wide and two thirds of a mole tall, 6 is one mole wide and one mole tall.
Do NOT use blue, pink or purple in any of the objects. Use LIGHT warm colors, never very dark brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
Two rows of three, six objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no water, no grass, no characters. Seen from the same top-down three-quarter view as the reference.
1. Cargo sack: one plump cloth sack, light cream-tan, tied at the top with a thick brown string, two brown acorns peeking out.
2. Cargo pallet: a low flat platform of three light wooden planks side by side, seen from above at an angle.
3. Reed clump: a tight bunch of five tall straight green reeds, two of them topped with a fat brown cattail head.
4. Boat pole: one long straight wooden pushing pole lying flat from left to right, light wood, a darker grip band near one end.
5. Rolling log, end-on: one short round log seen from the front so we look straight at its round pale cut end with two rings,
   a thick ring of light bark around it.
6. Log bridge: three short round light logs lying side by side, close together, their pale cut ends facing us, tied with one rope.
```

### 6-3. 디딤돌 콩이 둘 → `sprites/kongi_step_v1.png`
새 대화. 첨부: ① `sheets/kongi.png`(생김새) ② `sprites/ref/ref_hub_style.png`(그림체).
```
Draw two new sprite frames of the character in the first attached image (Kongi, a three-banded armadillo with pale beige
skin, rosy cheeks, long upright rabbit-like ears with pink insides and a round olive-grey banded shell), in EXACTLY the
pixel art style of the second attached image (a cute top-down action game: BIG chunky pixels, dark plum 1px outline,
soft 3-4 tone shading, light from the top-left, warm cozy colors). Do not redraw the second image's characters.

Kongi is curled up tight into a round armored ball and sits perfectly still, used as a stepping stone so a friend can climb
up a dam. Seen from the same top-down three-quarter view as the reference, so we see the top of the shell and a little of
its front.
Size: the ball is about as wide as the mole in the reference and two thirds as tall.
Keep it SIMPLE and BOLD: at most 5 colors, one bright highlight on the shell, NO thin lines. Make EVERY part at least
3 blocks thick: draw the ears THICK.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, two frames well separated, the same ball size and the same pixel block size in both, no text, no shadows, no water.
Every frame must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
1. Curled tight, still: only the shell bands and the two ear tips folded flat on top are showing.
2. The same ball, a little squashed flat as if someone is standing on it, both ear tips sticking up, one eye peeking out
   squeezed shut, brave.
```

## 7. 수달 아이와 조개 — 고르는 일 ① 조개 목걸이(0448)
**받아 붙임(2026-12-25, 0488)** — 수달 아이 `otter_kid.png`(`neighbors_ai.py` `otter_kid` 줄), 조개는 `ending_small.png` 칸 8.

아랫마을 북쪽 집 앞의 수달 아이(이름 없음)와 길머리 선반 앞에 놓이는 조개 하나. 받기 전에는 둘 다 코드 대역(`render/canopy.rs draw_otter_kid_at` — 나무 사람 아이 틀에 수달 털빛, `render/wild.rs draw_shelf_small` `Small::Shell`). 초상화는 색 네모로 둔다(대사가 짧다).

### 7-1. 수달 아이 → `sprites/otter_kid_v1.png`
게임 칸 32(키 약 18px — 미루보다 작게). 받으면 `neighbors_ai.py` 한 줄 → `draw_otter_kid_at`의 대역을 바꾼다.
새 대화. 첨부: ① `sheets/miru.png`(같은 마을의 수달 — 몸 꼴·털빛 기준) ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Draw a NEW little otter child who lives in the same riverside village as the otter in the first attached image, as a
pixel art sprite sheet in EXACTLY the pixel style of the second attached image (chunky pixels, dark plum 1px outline,
soft 3-4 tone shading, light from the top-left). The second image is only a style reference: do not draw those
animals. Keep the same body plan as the first image (small round head, tiny round ears, wide pale muzzle, long thick
tapering tail, glossy chestnut-brown fur with a cream throat and belly, big kind dark eyes with a white highlight, no
mouth line), but make it clearly a CHILD: about two thirds the height of the first otter, rounder, a bigger head,
and lighter, warmer fur. No pole, no hat. Draw the tail and paws THICK (2-3 pixel blocks) because the game shrinks
the sheet a lot. Never blue as the main color (the ground is water).

1 row x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows, no
ground, no water, no effects. Every frame the same pixel block size, facing right in a 3/4 top-down view, feet on the
same baseline.
(1) idle standing, looking a little to the side, worried; (2) idle breathing: body 1 pixel lower; (3) happy, holding
up a necklace of three small pink-and-cream seashells on a brown string in both paws (draw the shells as 3 clear
round blobs, not thin lines).
```

### 7-2. 선반의 조개 하나 → `sprites/ending_small_shell_v1.png`
§맺음 선반 앞의 작은 것 여덟(`ch2-beyond-prompts.md` 7)과 같은 크기·같은 길 — 그 장과 같은 대화에서 이어 받아도 된다. 받으면 변환기 표에 한 칸 더하고 `draw_shelf_small`이 칸을 고른다.
첨부: `sprites/ref/ref_hub_style.png` 한 장(그림체만).
```
Draw one small game item in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The
attached sprites are only a STYLE reference: do not redraw them.
The item: a single fan-shaped seashell (a cockle shell) in warm cream with soft pink ribs, lying flat, with one
bright highlight. Keep it SIMPLE and BOLD: about half as tall as the mole in the reference, at most 4 colors, NO thin
lines, every part at least 3 blocks thick, a COMPLETE closed shape with the dark outline all the way around it.
It lies on short green grass, so do not use green. Background: solid pure MAGENTA (#FF00FF), centered, no text, no
shadows, no glow.
```

## 8. 숨은 못의 물고기 떼 — 고르는 일 ② 생태 조사(0449)
나루 못의 물고기 떼와 길머리 선반 앞의 비늘 하나. 떼는 물고기 하나가 4점(은빛 등 셋 + 꼬리)인 코드 그림(`render/wild.rs draw_school`)이라 그림을 받지 않는다 — 시트로 받아 줄이면 점 하나 크기의 물고기가 남지 않는다. 받는 것은 선반의 비늘 하나뿐(`draw_shelf_small` `Small::Scale` 대역 자리).

### 8-1. 선반의 물고기 비늘 → `sprites/ending_small_scale_v1.png`
**받아 붙임(2026-12-25, 0488)** — `ending_small.png` 칸 9. **그 뒤 점 그림으로 바꿈(0489)**: 받은 그림을 줄이면 은빛 둥근 덩어리라
조약돌과 헷갈렸다 — `ending_small_ai.py`의 `DOTS`(하늘빛 부채꼴)가 칸 9를 찍는다. 받은 원본은 그대로 둔다(쓰지 않음).

7-2(조개)와 같은 크기·같은 길 — 같은 대화에서 이어 받아도 된다. 받으면 변환기 표에 한 칸 더하고 `draw_shelf_small`이 칸을 고른다.
첨부: `sprites/ref/ref_hub_style.png` 한 장(그림체만).
```
Draw one small game item in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The
attached sprites are only a STYLE reference: do not redraw them.
The item: a single big round fish scale, like a small silver-blue coin with a pearly shine, lying flat, with one
bright white highlight and two or three soft curved growth rings shown as broad bands (not thin lines). Keep it
SIMPLE and BOLD: about half as tall as the mole in the reference, at most 4 colors, every part at least 3 blocks
thick, a COMPLETE closed shape with the dark outline all the way around it. It lies on short green grass, so do not
use green. Background: solid pure MAGENTA (#FF00FF), centered, no text, no shadows, no glow.
```

## 9. 나룻배에 앉은 모습 — 못의 나룻배(0494)
지금은 서 있는 몸을 배에 얹고 앞 뱃전으로 다리를 가린다. 둘이 넉넉히 앉는 긴 배와, 앉은 Naïl·포포를 따로 받아 배에 앉힌다.
바탕은 마젠타가 아니라 **초록(#00FF00)**이다.

### 9-1. 빈 긴 배 · 앉은 Naïl · 앉은 포포 → `sprites/boat_riders_v1.png`
**받음(2026-12-28)** — 함께 받은 `sprites/boat_riders_together_v1.png`(둘이 긴 배에 탄 한 장)는 앉는 자리와 배 길이의 본보기다.
첨부 셋을 차례로: ① Naïl 캐릭터 시트(`sheets/nail_v2.png`) ② 포포 캐릭터 시트(`sheets/popo.png`) ③ 지금 게임의 나룻배를 키운 그림.
```
Draw a pixel art sprite sheet for a cute top-down action game: a little wooden ferry boat and two animals sitting in it.
Image 1 is Naïl the baby mole and image 2 is Popo the raccoon: keep their faces, fur, colors, Naïl's orange scarf and big pink claws, and the pencil behind Popo's ear. Image 3 is the boat used in the game now: keep its light wood and its simple shape, but make it LONGER so that two animals fit inside with room to spare.
Style: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left. The game shrinks this a lot, so keep shapes bold and avoid thin lines and tiny details.

One row, three separate pictures, well apart, all at the same scale and with the same pixel block size, all facing RIGHT in a 3/4 top-down view:
(1) The EMPTY boat: long and flat-bottomed, seen from the side and a little from above. We see the near side wall, the open inside and two seat boards. Pointed bow on the right. About three times as wide as one animal, and its near side wall is about one third of an animal's height.
(2) Naïl SITTING, ready to be placed in the rear half of the boat: looking to the right, both claws held forward in front of the chest as if gripping a pole. Do NOT draw the pole.
(3) Popo SITTING, ready to be placed in the front half of the boat: looking to the right, happy, one paw resting forward as if on the edge of the boat, the striped tail curled close to the body.
For (2) and (3): draw the head, body and folded legs as one complete compact shape. No feet hanging down. Sitting height is about three quarters of standing height.

Background: solid pure GREEN (#00FF00). No water, no ground, no shadows, no text, no grid lines, no glow. Do not use green anywhere in the pictures. Every picture is a complete closed shape with the dark outline all the way around, and nothing touches the image edge.
```
