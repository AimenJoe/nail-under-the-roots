# 2장 첫 지역(햇볕 언덕) 그림 프롬프트

`docs/chapter-2/plan.md` "사람이 할 일"의 M1 ◆1 뒤 항목: 라미 · 등짐 진 포포 · 개미 · 풍뎅이 · 작은 거미 · 호박벌 · 황새 두두 · 초상화 라미.
누가 무엇인지는 `docs/chapter-2/regions.md` "햇볕 언덕"(적 표·주인 표)과 `docs/chapter-2.md` "사람"(라미·두두). 그림 규칙은 0203, 받는 틀은 0220(이웃)·0221(잡몹)·0308(영상 칸).

## 붙일 그림(여기서 바로 저장해 붙인다)
GitHub에서 이 문서를 열면 그림이 보인다 — 그림을 눌러 연 뒤 저장하거나 끌어다 붙인다. 아직 없는 첨부(고른 안 `ref_rami_pick.png` 같은 것)는 Claude가 만들면 이 표에 더한다.

| 첨부 | 어디에 | 그림 |
|---|---|---|
| 그림체 판 `sprites/ref/ref_redo_style.png` | 1(잡몹 넷)·2(여섯 안)·3(시트) — 새 대화마다 | ![그림체 판: 모모·도토·포포·수수·보리](../../tools/art/sources/ai/sprites/ref/ref_redo_style.png) |
| 포포 캐릭터 시트 `sheets/popo.png` | 3 라미 캐릭터 시트(그림체 참고) | ![포포 캐릭터 시트](../../tools/art/sources/ai/sheets/popo.png) |
| 포포 시트 `sprites/popo_v1.png`(✦ 지운 판) | 4-1 등짐 진 포포 | ![포포 서기·말하기·기쁨 시트](../../tools/art/sources/ai/sprites/popo_v1.png) |
| 포포 걷기 `sprites/popo_walk_v1.png` | 4-2 등짐 진 포포 걷기 | ![포포 걷기 네 칸](../../tools/art/sources/ai/sprites/popo_walk_v1.png) |
| 포포 걷기 영상 첫 칸 `sprites/ref/ref_popo_walk_first.png` | 8-1 포포 걷기 영상 | ![포포 걷기 영상 첫 칸](../../tools/art/sources/ai/sprites/ref/ref_popo_walk_first.png) |
| 등짐 포포 걷기 영상 첫 칸 `sprites/ref/ref_popo_pack_walk_first.png` | 8-2 등짐 포포 걷기 영상 | ![등짐 포포 걷기 영상 첫 칸](../../tools/art/sources/ai/sprites/ref/ref_popo_pack_walk_first.png) |

## 0. 쓰는 법

### 지키는 것(앞서 배운 것)
- **2장의 적은 물들지 않았다**(`chapter-2.md` [고침] 3, A3): 붉은 눈·보라 실·보라 뿌리를 그리지 않는다. 1장 잡몹 틀(`mob-sprite-prompts.md`)의 "corrupted by purple threads" 문장은 **빼고** 아래 2장 틀을 쓴다. 말 없는 벌레붙이 — 제 일을 하는 진짜 벌레를 귀엽게, 무섭지 않게.
- **대화마다 새로**, 붙이는 그림은 한두 장. 붙인 캐릭터의 생김새는 따라 그려진다(0206·0224·0238 — Naïl·포포·보리 그림을 붙이면 섞인다). 그림체는 사장이 좋다고 한 판 `tools/art/sources/ai/sprites/ref/ref_redo_style.png`(모모·도토·포포·수수·보리)만.
- **크기는 글로, 다만 견줄 것을 짚어서**("as tall as the raccoon in the reference"). 줄이는 것은 우리(변환기)가 한다 — 시트에서는 칸마다 같은 크기·같은 블록 크기만 지키면 된다.
- **가는 것은 굵게**: 소금쟁이 다리가 줄이며 끊겼다(0275). 벌레의 다리·더듬이·거미줄은 "at least 3 pixel blocks wide, with an outline".
- **적은 한 색 어두운 외곽선**: 작은 그림에서 먼저 보여야 하는 것은 곁의 색을 따르는 외곽선보다 한 색이 안전하다(KB `reference/assets/agent-sprite-forge-small-sprite-lessons.md`). 이웃(라미·포포)은 Naïl v5처럼 변환기가 곁의 색 외곽선을 입힌다.
- **풀밭 위에서 읽혀야 한다**: 햇볕 언덕 바닥은 밝은 풀색이다. 초록·연두 몸은 피한다(풍뎅이는 구릿빛, 거미는 잿빛 갈색).
- **걷기는 영상에서**(0308): 따로 그린 네 칸은 걸음마다 튄다. 이웃 걷기는 시트의 서기 칸을 첫 칸으로 둔 영상(16:9 첫 칸 + "카메라·비율 유지")에서 칸을 뽑는다. 잡몹은 1장처럼 시트 두 칸.
- **자세는 원본을 붙여 다르게 할 것만**: 받은 시트를 붙이고 "같은 캐릭터·같은 크기·같은 블록, 이 자세만"(Naïl v5 시트 B, 무무 풀린 모습).
- 받은 원본은 ✦를 `python3 tools/art/strip_logo.py <파일>`로 먼저 지운다(0133). 해상도는 고를 수 있으면 가장 크게.

### 차례(권하는 것)
1. **잡몹 넷**(개미·풍뎅이·작은 거미·호박벌) — 서로 기대지 않는다. 받는 대로 P2·지금 시험 줄의 들쥐 대역을 바꾼다.
2. **라미·두두 생김새 여섯 안** → 사장이 고른다(판정 설문에 실제 크기로 줄인 시안과 함께 — Claude가 만든다).
3. 고른 안으로 **시트** → 라미 **걷기 영상** → 라미 **캐릭터 시트와 초상화**.
4. **등짐 진 포포**는 언제든(지금 포포 원본을 고쳐 그린다).

| 받은 것 | 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|
| 잡몹 넷 | `sprites/ant_v1.png`·`beetle_v1.png`·`spider_v1.png`·`bumblebee_v1.png` | `mobs_ai.py` 표 `MOBS`에 한 줄씩(24칸, 호박벌은 32칸 — 날개) |
| 라미 여섯 안 · 두두 여섯 안 | `sprites/rami_concepts.png`·`dudu_concepts.png` | 실제 크기로 줄인 시안·한 색 실루엣 시험 → 설문 |
| 라미 시트 · 걷기 영상 | `sprites/rami_v1.png`·`rami_walk_v1.gif` | `neighbors_ai.py` `SHEETS`에 `rami`(32칸) |
| 라미 캐릭터 시트 · 초상화 | `sheets/rami.png` · 2×2 한 장 `sheets/rami_portraits_v1.png` → `rami_normal·happy·worried·proud.png` | `ai_portraits.py` → 초상화 칸 43~46 |
| 두두 시트 | `sprites/dudu_v1.png`·`dudu_v1b.png` | `mobs_ai.py`(64칸, 무무 56칸과 같은 길) |
| 등짐 진 포포 | `sprites/popo_pack_v1.png`·`popo_pack_walk_v1.png`·`popo_pack_acts_v1.png` | `neighbors_ai.py`에 `popo_pack`(같은 상자로 자른다) |

**받은 것(2026-12-08)**: 잡몹 넷 · 라미 여섯 안·시트·걷기 영상·캐릭터 시트·초상화 넷 · 두두 시트 두 장 · 등짐 포포 4×2(두 안 — A를 골랐다)·동작 1×4 — 0337·0338. 등짐 포포 걷기(6-1)·마루 일러스트(6-2)·둥지를 푸는 황새(6-4)도 같은 날 왔다(0339). Naïl 초상화(7-3)·포포 걷기 영상 둘(8)도 같은 날 왔다(0340 — 초상화는 원본 크기). 뿌리 문(6-3)도 같은 날 왔다(0341). 첫 지역 그림은 다 받았다. 등짐 포포 세 장(시트·걷기)·Naïl 초상화 2×2는 절반 크기로 와서 두 배로 키워 썼다 — 원본 크기가 있으면 바꿔 넣는다. 두두 여섯 안은 건너뛰고 시트가 바로 왔다.

## 1. 잡몹 넷(새 대화마다 `ref_redo_style.png` 한 장)

![붙일 그림: 그림체 판](../../tools/art/sources/ai/sprites/ref/ref_redo_style.png)

게임 크기(외곽선까지 키, 오른쪽을 본 옆모습): 개미 약 9px(길이 약 16) · 풍뎅이 약 12px · 작은 거미 약 9px · 호박벌 약 13px(날개까지).
칸은 1장 잡몹(0221)과 같은 뜻 + 2장에서 더 쓰는 칸 하나(일곱째). 4열 × 2줄.

### 개미 (체력 1, 줄지어 온다 · 물고 늘어진다 · 털기의 기본 — 무리를 파헤친다)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a busy little WOOD ANT, warm reddish-brown with a darker head and abdomen, a big round head with two
bent antennae, small strong mandibles, three clear body parts and six legs. It is a real bug drawn as a cute game
creature: stubborn and hard-working, a little grumpy, never scary. It is NOT evil or corrupted: glossy black eyes
with one white highlight, no red glow, no purple threads, no mouth line. Draw the legs and antennae THICK and bold
(at least 3 pixel blocks wide), because the game shrinks the sheet a lot and thin lines disappear.
Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the ant is about one third as tall as the raccoon in the reference, and long and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing   2. walking (legs on one side forward)   3. walking (the other legs forward)   4. head low, mandibles
open, about to bite   5. lunging forward, biting   6. hurt (flinching back, eyes squeezed shut)
7. digging: head down, front legs scraping the ground hard   8. knocked out: lying on its back, legs curled up,
eyes closed (dazed, not dead)
```

### 풍뎅이 (체력 4, 짧은 돌진 · 앞에서 치면 튕긴다 · 받아치거나 벽에 박으면 2초 뒤집힌다 — 배가 약점)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a round, sturdy CHAFER BEETLE with a shiny COPPER-BRONZE shell (never green), a small dark head with
a short blunt horn-like ridge on the front, short fan-tipped antennae, six stout legs and a soft PALE CREAM belly.
It is a real bug drawn as a cute game creature: heavy, stubborn, a little clumsy, never scary. It is NOT evil or
corrupted: small glossy black eyes with one white highlight, no red glow, no purple threads, no mouth line.
Make the shell look hard (a bright highlight band on top), and the belly look soft. Draw the legs THICK and bold
(at least 3 pixel blocks wide). Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the beetle is about half as tall as the raccoon in the reference.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT, except frame 7.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing   2. walking (legs on one side forward)   3. walking (the other legs forward)   4. crouched low, head
down, about to charge   5. charging forward, shell tilted forward   6. hurt (bounced back, eyes squeezed shut)
7. flipped onto its back: the pale belly up, all six legs waving in the air, dizzy   8. knocked out: lying on its
side, legs curled, eyes closed (dazed, not dead)
```

### 작은 거미 (체력 2, 풀 사이 줄 곁에 숨었다가 줄에 닿은 것에게 뛴다)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a tiny fuzzy JUMPING SPIDER, warm grey-brown with one cream stripe across the back, a round fluffy
body, short thick legs, and two BIG round front eyes with white highlights (very cute, like a jumping spider
really looks). It is a real bug drawn as a cute game creature: curious and quick, never scary. It is NOT evil or
corrupted: no red glow, no purple threads, no mouth line, no fangs showing. Draw the legs THICK and bold (at least
3 pixel blocks wide) — fewer, thicker legs read better than eight thin ones. Dark plum outline (#2B1D2A) of one
color around the whole silhouette.

Size: the spider is about one third as tall as the raccoon in the reference.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects, no web.
1. standing   2. walking (legs on one side forward)   3. walking (the other legs forward)   4. crouched very low,
front legs raised, about to jump   5. jumping forward through the air, legs stretched forward   6. hurt (flinching
back, big eyes squeezed shut)   7. hiding: pressed flat against the ground, only the big eyes peeking up
8. knocked out: lying on its back, legs curled up, eyes closed (dazed, not dead)
```

### 호박벌 (정예, 체력 12, 꽃 둘레를 돈다 · 꽃가루 구름 · 돌진 뒤 꽃줄기에 박혀 1.5초 어질 — 늘 난다)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a big, round, fuzzy BUMBLEBEE, a warm golden-yellow and dark brown striped body (wide clear stripes),
a fluffy collar, small round wings, short legs with orange pollen balls on the back legs, a tiny stinger.
It is a real bug drawn as a cute game creature: proud, busy and grumpy about anyone near its flowers, never scary.
It is NOT evil or corrupted: glossy black eyes with one white highlight, no red glow, no purple threads, no mouth
line. Draw the wings as solid pale shapes with an outline (not thin lines, not see-through). Dark plum outline
(#2B1D2A) of one color around the whole silhouette.

Size: the bumblebee is about half as tall as the raccoon in the reference, round and chubby. It is always flying.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects, no
flowers, no pollen cloud (the game draws them).
1. hovering, wings up   2. hovering, wings down   3. flying forward, wings up   4. reared back, stinger end tucked,
about to dash   5. dashing forward, body stretched, wings blurred back   6. hurt (flinching back, eyes squeezed
shut)   7. stuck: head-first into a short green plant stem, legs and wings flailing, dizzy (draw only that short
piece of stem)   8. knocked out: fallen on its back on the ground, wings folded, eyes closed (dazed, not dead)
```

## 2. 라미 · 두두 — 1단계 생김새 여섯 안(새 대화마다 `ref_redo_style.png` 한 장)

![붙일 그림: 그림체 판](../../tools/art/sources/ai/sprites/ref/ref_redo_style.png)

### 라미 (들쥐, 언덕의 길잡이 — 요즘 길을 잃어 기가 죽었다. 사건 뒤 지도를 그리기 시작한다. 보리의 무리)
```
Character design exploration for a NEIGHBOR character in a cute top-down pixel art action game: RAMI, a young
FIELD MOUSE who is the guide of a sunny grassy hill. Lately the paths keep changing and Rami keeps getting lost, so
Rami is a little downcast and unsure — gentle, earnest, easy to like. Later Rami will start drawing maps.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). The old mouse chief in the reference is from the same field-mouse folk, but
Rami must look clearly different from him: young, smaller, lighter fur. Do not redraw the attached characters.

Draw SIX different designs of Rami in a 3x2 grid, each standing in a 3/4 top-down view facing right, each about as
tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as a young field mouse from its silhouette alone, even when shrunk to 24 pixels tall:
big round ears with pink insides, a pink nose, a long thin pink tail (drawn thick enough to survive shrinking),
big gentle dark eyes with a white highlight, warm sandy or golden-brown fur with a cream belly, no mouth line.
Give each design a guide's things: a small walking stick or reed, a little shoulder satchel, a folded paper or a
bit of charcoal for marking the way. Vary the six: slim and tall ears / round and chubby / a woven grass cap /
a leaf-green neckerchief / a big satchel and tiny body / holding the stick in both paws, worried.
Never green fur or green clothes as the main color (the game's ground is bright grass).
```

### 두두 (황새, 햇볕 언덕의 주인 — 말이 없고 부리를 딱딱 부딪친다. 길을 잃고 떠밀려 와 외나무에 해마다 커지는 둥지를 쌓는다. 무섭지 않다)
```
Character design exploration for the BOSS of a region in a cute top-down pixel art action game: DUDU, a WHITE
STORK who lost its way on the wind and keeps piling twigs onto a huge nest on a lone tree. Dudu has no voice and
talks by clattering its beak. Dudu is not a villain: big, stubborn, worried about its nest, a little tired and
lonely, and in the end gentle. The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline,
soft 3-4 tone shading, light from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Dudu in a 3x2 grid, each standing in a 3/4 top-down view facing right, each about
TWO AND A HALF times as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no
shadows. Every design must read as a white stork from its silhouette alone, even when shrunk to 56 pixels tall:
a white body, black flight feathers at the wing ends, a long straight RED beak and long RED legs (drawn thick
enough to survive shrinking), a kind dark eye with a white highlight. Keep it cute and rounded: a soft round body,
a slightly big head. Vary the six: tall and elegant / round and fluffy / a few twigs and straws stuck in its
feathers / ruffled windswept feathers / an old one with a slightly crooked beak tip / holding a long twig in its
beak. Never draw red glowing eyes, purple threads or anything scary.
```

## 3. 2단계 시트(고른 안을 받은 뒤)
붙이는 것: **고른 안**(Claude가 1단계 원본에서 잘라 `sprites/ref/ref_rami_pick.png`·`ref_dudu_pick.png`로 둔다) + **그림체 판** `ref_redo_style.png`.

### 라미 시트 — 서기·말하기·기쁨·지도 그리기·시무룩(이웃 칸, 0220)
```
Redraw the young field mouse from the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style
of the second attached image (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left).
The second image is only a style reference: do not draw those animals. Keep Rami's design exactly as in the first
image (fur colors, ears, tail, clothes and the guide's things). The big shiny eye and the pink nose must be visible
in every frame except where noted. The fur stays clearly lighter than the outline in every frame.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no effects. Every frame the same character size and the same pixel block size, facing right in a 3/4
top-down view, feet on the same baseline.
Row 1: (1) idle: standing, a little hunched, holding the stick; (2) idle breathing: body 1 pixel lower;
       (3) pointing the way ahead with the stick, ears up.
Row 2: (1) happy: eyes closed in a smile, ears up, both paws raised; (2) drawing: sitting and drawing on a small
       paper on its knees with a bit of charcoal, looking down; (3) downcast: ears drooping, looking at the ground.
```
걷기는 영상으로(아래).

### 라미 걷기 영상(받은 시트의 서기 칸을 16:9 첫 칸으로)
첫 칸: Claude가 받은 시트의 서기 칸을 마젠타 16:9 판 가운데에 키워 둔다(`sprites/ref/ref_rami_walk_first.png`). 이것을 첫 칸으로:
```
Keep the camera fixed. Keep the field mouse's size, proportions, colors and pixel art style exactly as in the first
frame, always seen from the side, facing right. The mouse walks in place: short steps, one foot then the other,
the stick swinging gently, ears and tail bobbing a little. Plain magenta background, no camera movement, no zoom,
no extra objects, no text, no impact effects. 3 seconds, a smooth loop.
```

### 라미 캐릭터 시트 · 초상화(`nano-banana-prompts.md` 0-1·0-2 틀)
- 캐릭터 시트: 0-1 틀, 첨부 = 고른 안 + 그림체 참고 `sheets/popo.png`(포포와 대화창에 나란히 선다). 캐릭터 글:

  ![붙일 그림: 포포 캐릭터 시트](../../tools/art/sources/ai/sheets/popo.png)

  `Rami: a young field mouse, the hill's guide, with warm sandy-brown fur, a cream belly, big round ears with pink insides, a pink nose, a long thin pink tail, big gentle dark eyes, a small shoulder satchel and a walking stick. Gentle, earnest, a little unsure.` (고른 안의 옷·물건으로 고친다)
- 초상화(0-2, 88×88, 시트만 첨부, 상징 = `the top of the walking stick held in one paw`): 보통 `calm but a little downcast, ears slightly lowered` · 기쁨 `happy, eyes closed in a smile, ears up` · 걱정 `worried, ears drooping, holding the stick close`. 표정은 늘 보통 그림을 고친다.
- **한 번에 받기(먼저 해 볼 것)**: 2026-10-26에 넷을 한 줄로 받다 겹친 것은 정사각형 넷(4:1)에 16:9를 적어서였다 — 2×2는 1:1에 꼭 맞는다. 시트만 첨부, 아래 그대로. 받은 그림은 Claude가 네 칸으로 잘라 `rami_normal·happy·worried·proud.png`로 둔다. 칸 수가 틀리거나 얼굴이 칸마다 다르면 위의 한 장씩(보통 → 고치기)으로.
  ```
  Using the attached character sheet of Rami, create a 2x2 grid of four dialogue portraits of the same character for
  the same game. The four panels are squares of the same size, each with the same head-and-shoulders framing,
  centered, facing slightly to the right, with the top of the walking stick held in one paw visible at the bottom,
  on the same plain flat light background (#E8E0D0). The four panels are identical except for the face: the same
  size, position, body, paw, clothing, colors and pixel style.
  Top left: calm but a little downcast, ears slightly lowered.
  Top right: happy, eyes closed in a smile, ears up.
  Bottom left: worried, ears drooping, brows raised.
  Bottom right: a small proud smile, eyes open and bright, ears up.
  Exactly four panels and exactly one Rami in each panel. Thin straight gaps of the background color between the
  panels, no borders, no text, no labels. Keep the character's design, clothing, colors and pixel style exactly the
  same as the sheet. Aspect ratio 1:1.
  ```
  넷째(뿌듯함)는 지도를 다 그린 뒤의 라미 — 대본에 쓸 자리가 생기면 쓰고, 아니면 버린다.

### 두두 시트 — 두 장(3×2씩, 칸이 크다)
게임 칸 64(키 약 56px). 1장(`dudu_v1.png`)을 받은 뒤, 2장(`dudu_v1b.png`)은 **받은 1장을 붙여** "같은 새, 같은 크기, 같은 블록"으로.
```
Redraw the white stork from the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of the
second attached image (chunky pixels, dark plum outline, soft 3-4 tone shading, light from the top-left). The second
image is only a style reference: do not draw those animals. Keep Dudu's design exactly as in the first image.
Dudu is a boss but not a villain: never red glowing eyes, purple threads or anything scary. The beak and the legs
stay thick and bold in every frame. Dark plum outline (#2B1D2A) of one color around the whole silhouette.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no effects, no motion lines. Every frame the same bird size and the same pixel block size, side view
facing RIGHT, feet on the same baseline.
Row 1: (1) standing; (2) standing, breathing: body 1 pixel lower; (3) walking: one long leg stepping forward.
Row 2: (1) beak clatter: head thrown back, beak pointing up and open (how a stork "talks"); (2) beak thrust
       wind-up: neck pulled back like a spring, beak aimed forward; (3) beak thrust: neck shot forward low and
       straight, beak at ground level.
```
2장:
```
Using the attached sprite sheet of Dudu the white stork (same bird, same size, same pixel block size, same colors
and outline), draw six more frames in the same pixel style. 2 rows x 3 frames, evenly spaced on a solid magenta
background (#FF00FF), no text, no grid lines, no shadows, no ground, no feathers flying, no wind lines, side view
facing RIGHT, feet on the same baseline. The beak and the legs stay thick and bold. Never scary.
Row 1: (1) beak stuck: the beak driven into the ground, tail up, wings flapping helplessly; (2) wing sweep: both
       wings spread wide and low, body turning; (3) wing gust: leaning back, both wings beating forward hard.
Row 2: (1) carrying a long twig crosswise in its beak, walking; (2) hurt: flinching back, feathers ruffled, eye
       squeezed shut; (3) tired: sitting down on its folded legs, head low, eye half closed (the fight is over,
       not dead).
```

## 4. 등짐 진 포포(지금 포포 원본을 고쳐 그린다 — 칸이 1px까지 같아야 같은 상자로 자른다)
마을 밖의 포포(`systems.md` "등짐과 병"): 접은 좌판을 등에 지고 샘물 병을 허리에 찬다. **두건은 쓰지 않는다**(사장).

### 4-1. 서기·말하기·기쁨(첨부: `sprites/popo_v1.png`, ✦ 지운 판)

![붙일 그림: 포포 시트](../../tools/art/sources/ai/sprites/popo_v1.png)
```
Edit this image, the pixel art sprite sheet of Popo the raccoon. Give Popo the travel pack in every frame: a folded
market stall strapped on the back (two short wooden boards folded flat, two short posts, and a red-and-cream striped
cloth rolled up and tied on top with rope), and a small corked glass bottle of spring water hanging at the hip on a
cord. The pack sits behind the shoulders and never covers the face or the arms. No hood, no hat. Keep everything
else exactly the same: the same frames, the same poses, the same size and position of every frame, the same
outline, the same solid magenta background (#FF00FF) and the same pixel style. No text, no grid lines, no shadows.
```

### 4-2. 걷기(첨부: `sprites/popo_walk_v1.png`)

![붙일 그림: 포포 걷기](../../tools/art/sources/ai/sprites/popo_walk_v1.png)

위 글의 첫 줄을 `Edit this image, the walk cycle sprite sheet of Popo the raccoon.`로 바꿔 그대로. 등짐이 걸음마다 1px 들썩이는 것은 우리가 하지 않아도 된다(몸을 따라간다).

### 4-3. 읽기·웅크리기(첨부: 4-1에서 받은 `popo_pack_v1.png`)
읽기: 병의 물로 손을 적시고(0.5초) 땅의 흔적에 손·코를 댄다(S3). 웅크리기: 싸움이 나면 그 자리에 웅크린다(P1).
```
Using the attached sprite sheet of Popo the raccoon with the travel pack (same character, same size, same pixel
block size, same colors, outline and pack), draw four new frames in the same pixel style. 1 row x 4 frames, evenly
spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows, no ground, no effects, no water
drops (the game draws them), facing right in a 3/4 top-down view, feet on the same baseline.
(1) wetting a paw: tipping the little bottle onto one front paw; (2) reading the ground: crouched, the wet paw
touching the ground, nose low and sniffing, eyes open and focused; (3) hiding: crouched low with the pack on top,
both paws over the head, eyes squeezed shut; (4) peeking: still crouched low, one eye open, looking forward.
```

## 5. 받은 뒤(Claude)
- 잡몹: `mobs_ai.py` `MOBS`에 한 줄(원본 칸 → 게임 칸 `order`, 일곱째 칸은 개미 = 털기의 파헤치기, 풍뎅이 = 뒤집힘 `State::Flip`, 거미 = 숨기, 호박벌 = 박힘). 2장의 적은 표지 옮기기(붉은 눈·보라 뿌리)를 하지 않는다.
- 게임에 얹은 시안을 실제 크기·밝은 풀밭 위로 찍어 설문에 올리고, 흑백·색약 화면(`tools/a11y/cvd.py`)으로 적이 풀밭에서 갈리는지 본다.
- 받은 것·고친 말은 이 문서 끝에 날짜와 함께 적는다(무엇이 바뀌어 왔는지 — 다음 지역의 프롬프트가 거기서 배운다).

## 6. 남은 넷(2026-12-08)
받은 그림과 견줘 모자란 것 넷. 블록 하나를 통째로 붙여 넣는다(공통 스타일·세계 규칙까지 들어 있다). 받은 원본은 **미리 보기·공유 썸네일이 아니라 내려받은 원본 크기**로 — 등짐 포포 두 장이 512×190(절반)으로 왔다.

| 첨부 | 어디에 | 그림 |
|---|---|---|
| 등짐 포포 시트 `sprites/popo_pack_v1.png`(A안) | 6-1(첫째) | ![등짐 포포 시트 A안](../../tools/art/sources/ai/sprites/popo_pack_v1.png) |
| 포포 걷기 `sprites/popo_walk_v1.png` | 6-1(둘째 = 고칠 그림, 마지막에) | ![포포 걷기 네 칸](../../tools/art/sources/ai/sprites/popo_walk_v1.png) |
| Naïl 새 캐릭터 시트 `sheets/nail_v2.png`(7-1에서 받는 것 — 오기 전엔 `sprites/ref/ref_nail_v5.png`) | 6-2 | ![Naïl v5 참고](../../tools/art/sources/ai/sprites/ref/ref_nail_v5.png) |
| 포포 캐릭터 시트 `sheets/popo.png` | 6-2 | ![포포 캐릭터 시트](../../tools/art/sources/ai/sheets/popo.png) |
| 등짐 참고 `sprites/ref/ref_popo_pack.png` | 6-2(셋째) | ![등짐 진 포포 참고](../../tools/art/sources/ai/sprites/ref/ref_popo_pack.png) |
| 크기 자 `sprites/ref/ref_props_v2.png`(게임 Naïl ×10) | 6-3(첫째) | ![크기 자: Naïl 10배](../../tools/art/sources/ai/sprites/ref/ref_props_v2.png) |
| 큰 나무 원본 `sprites/tree_v1.png` | 6-3(둘째 — 뿌리 나무결만) | ![큰 나무 원본](../../tools/art/sources/ai/sprites/tree_v1.png) |
| 두두 참고 `sprites/ref/ref_dudu.png` | 6-4 | ![두두 참고](../../tools/art/sources/ai/sprites/ref/ref_dudu.png) |

### 6-1. 등짐 포포 걷기(4-2를 고친 것) → `sprites/popo_pack_walk_v1.png`
4-2의 "첫 줄만 바꿔"로는 등짐 모양이 받은 A안과 달라지기 쉽다. A안을 함께 붙여 등짐을 그대로 옮기게 한다. **첨부 순서: A안 → 걷기**(고칠 그림을 마지막에 — 비율은 마지막 그림을 따른다).
```
Edit the last attached image, the walk cycle sprite sheet of Popo the raccoon. Give Popo exactly the same travel
pack as in the first attached image, in every frame: a wooden frame pack of short plank boards strapped on the back
with brown cords, a rolled red cloth with a cream spiral tied on top, and a small corked light-blue glass bottle of
spring water hanging at the hip on a cord. Copy the pack's shape, size, colors and position from the first image.
The pack sits behind the shoulders and never covers the face or the arms. No hood, no hat. Keep everything else in
the last image exactly the same: the same number of frames, the same poses, the same size and position of every
frame, the same outline, the same solid magenta background (#FF00FF) and the same pixel style. No text, no grid
lines, no shadows.
```
- 칸 수가 바뀌거나 포포가 커지면: `Keep exactly four frames in one row, each the same size and position as in the last attached image.`

### 6-2. 일러스트 `ridge_tree` — 언덕 마루에서 돌아본 큰 나무(P-5) → `illust/ridge_tree.png`
게임 640×360. 장면 글은 `docs/chapter-2/script.md` P-5("돌아보니 큰 나무가 손바닥만 했다"). 아래 1/3은 대화창. **첨부 순서: Naïl 새 시트(7-1) → 포포 시트 → 등짐 참고.** 옛 `sheets/nail.png`는 붙이지 않는다(옛 얼굴을 따라 그린다) — 7-1을 먼저 받는다.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: after the great tree's roots were healed, the friends walk out across the wide sunny fields beyond the great tree for the first time. The mood is warm and open, a little wistful, never scary; there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of browns, moss greens, dusky lavender and soft gold. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces and important things sit in the upper two-thirds; the bottom third is calm, simple ground, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene; all roots are clean, bare brown wood.
Naïl: a tiny baby mole with no visible ears (a mole's ears are hidden in its fur), a round, fluffy brown body, a big pink snout, large pink front paws with cream claws, small shiny lavender eyes with a white highlight, and a knitted red-orange scarf tied at the front. Match the first attached character sheet of Naïl.
Popo: a raccoon with grey fur, a black eye mask, a white muzzle and round ears, with a small pencil tucked behind one ear. Match the second attached character sheet of Popo. He carries a travel pack exactly like the third attached image: a wooden plank pack on his back, a rolled red cloth with a cream spiral tied on top, and a small blue glass bottle at his hip.
Scene: The top of a grassy ridge on a bright, breezy late afternoon. Naïl and Popo have just reached the crest and stand side by side on the left side of the image, seen from behind and a little from the side so their faces show in profile, small but clearly readable (about a quarter of the image height). They have turned to look back the way they came. A fresh wind blows over the crest from behind them: the grass at their feet bends forward, and Naïl's scarf flutters. Below them the land falls away into a wide, sunlit green valley of meadows, a winding old dirt path and small groves. Far away on the horizon, in the right half of the image, stands the great tree in full green leaf with a few pale blossoms, but tiny, a small silhouette no bigger than a thumbnail; at its foot, too small to see clearly, a few round roofs of a mound village. A big open sky with soft drifting clouds fills the upper half. The feeling: for the first time they have come so far that home looks small; a little awe, a little homesick, warm, not sad. Keep Naïl, Popo and the great tree above the bottom third of the image; the bottom third is the near grassy slope of the ridge, calm and simple, because a text box covers it. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```
- 큰 나무가 크게 나오면: `Keep everything the same, but make the great tree much smaller and farther away, a tiny silhouette on the horizon.`
- 둘이 이쪽을 보면: `… but turn Naïl and Popo so we see them from behind, looking back toward the tiny great tree.`
- 포포에 등짐이 없거나 다르면: 포포 시트 → 등짐 참고 → 받은 그림 순서로 붙이고 `Redraw only Popo's travel pack to match the second attached image.`

### 6-3. 뿌리 문 → `sprites/root_door_v1.png`
마을 큰 나무 뒤편 벽의 문(`wild::ROOT_DOOR`, 지금은 코드 대역). 게임에서는 벽 위에 얹으니 **문만**(둘레 벽·땅 없이) 받는다. 세 칸: 닫힘(1장 내내) · 열리는 중(P-3, 콩이가 민다) · 열림(2장). 크기는 `ref_props_v2`처럼 Naïl을 10배로 키운 자로 — 글로 크기를 말하면 두 배쯤 잘게 온다(KB 작은 스프라이트 노트). **첨부 순서: 크기 자 → 큰 나무 원본.**
```
The small mole on the left of the first attached image is a game sprite enlarged 10 times: each square block is one
game pixel. Next to it, draw three frames of a door made of tree roots for the same cute top-down pixel art game,
with exactly the same block size as the mole (one block = one pixel, no smaller detail). Use the roots of the great
tree in the second attached image only as a reference for the root wood: its brown colors, bark shading and dark
plum outline. Do not draw the tree.

The door is set into a steep earthen wall behind the village's great tree. Draw only the door itself, the roots and
the opening, with no wall, ground or sky around it, so it can be placed on any wall. Each frame is about 30 blocks
wide and 32 blocks tall, seen from the front in a top-down 3/4 view, light from the top-left, a dark plum outline
one block thick around the roots, flat colors with 3-4 shades, no anti-aliasing, no gradients.
1. closed: thick old brown roots woven tightly across a rounded opening like a knotted gate, with only a few thin
   dark gaps between them.
2. opening: the same roots pushed apart from the middle and bending outward; a dark tunnel shows between them.
3. open: the roots pulled aside into a rounded arch around the opening (the opening about 16 blocks wide and 20
   blocks tall, big enough for the mole to walk through), a few thin rootlets hanging from the top of the arch;
   inside, a short dark earthen tunnel with soft green daylight glowing at its far end.
The roots are brown wood, never purple, and there are no threads. The three frames sit in one row to the right of
the mole, evenly spaced, the same size and on the same ground line, on a solid magenta background (#FF00FF),
no text, no grid lines, no shadows, no effects. Aspect ratio 16:9.
```
- 칸이 잘게(블록이 작게) 오면: `Make each block exactly as big as one block of the mole; the door is only a little taller than the mole.`
- 둘레에 흙벽을 그리면: `Remove the wall and ground around the door; keep only the roots and the opening on the magenta background.`

### 6-4. 일러스트 `stork_nest` — 둥지를 푸는 황새(H-6) → `illust/stork_nest.png`
게임 640×360. 장면 글은 `docs/chapter-2/script.md` H-6("새는 제 둥지를 제 부리로 풀었다"). 두두 혼자. **첨부: 두두 참고 한 장**(게임 시트의 서기 칸 — 생김새만, 그림은 일러스트로).
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: after the great tree's roots were healed, the friends walk out across the wide sunny fields beyond the great tree for the first time. The mood is warm and open, a little wistful, never scary; there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of browns, moss greens, dusky lavender and soft gold. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces and important things sit in the upper two-thirds; the bottom third is calm, simple ground, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene; all roots are clean, bare brown wood.
Dudu: a large white stork with black flight feathers at the wing tips, a long, thick red-orange beak, long red-orange legs and a small dark gentle eye. Quiet and old-fashioned, never scary, never glowing eyes. Match the attached reference of Dudu for the design only; draw Dudu as part of the full illustration, not as a sprite.
Scene: After a long struggle, on a hilltop where one lone old tree stands against a wide sky in warm late-afternoon light. In the fork of the tree sits a huge, untidy nest of sticks and twigs, piled up year after year until it became a wall against the wind; now half of it has collapsed, and broken twigs lie scattered on the grass below. Dudu stands on the remaining half of the nest and, with its long beak, carefully pulls out one more twig on purpose, taking apart its own nest. Wind streams through the new gaps: a few loose twigs and leaves drift away to the right, and the grass on the hill bends with the wind. Dudu's eye is calm and a little sad, never angry; the posture is quiet and deliberate. The feeling: letting go of something built out of fear, release and relief, gentle. Dudu and the nest sit in the upper two-thirds of the image, a little right of center; the bottom third is the plain grassy hilltop with fallen twigs, calm and simple, because a text box covers it. There are no other animals in this image. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```
- 둥지를 짓는 것처럼 보이면(가지를 꽂음): `… Dudu is pulling the twig OUT of the nest and letting it fall, not adding it.`
- 무섭게(날개를 펴고 노려봄) 나오면: `… make Dudu calm: wings folded, head lowered, the eye soft and half closed.`

받으면 Claude가: 6-1은 `neighbors_ai.py` `popo_pack`의 `walk_fill`을 걷기 넷으로 바꾸고, 6-2·6-4는 `strip_logo.py` → `ai_illust.py`(`ridge_tree`는 P-5 `prologue.rs ridge`의 `Step::Illust`, `stork_nest`는 M4 H-6), 6-3은 칸으로 잘라 `draw_root_door`를 그림으로(닫힘 칸은 1장 마을 벽에도 둘지 그때 본다).

## 7. Naïl 초상화 다시(2026-12-08, 사장 "나일 초상화는 너무 옛날 그림 같은데?")
**왜 옛날 같나**: 지금 초상화 넷(`nail_normal·happy·worried·determined.png`)은 2026-10-26 첫 판이다(0107·0108). 그 뒤 받은 포포·라미 초상화와 견주면
털이 가시처럼 잘게 뻗고 결이 잡음처럼 흩어져 있고(손으로 문지른 듯한 점), 선이 흐리고, 눈이 머리에 비해 작다. 라미·포포는 털을 큰 덩어리 3~4단으로 나누고
선이 고르고 얼굴이 깨끗하다. 게임 Naïl(v5, 0308)은 이 초상화 얼굴에서 다시 그린 것이라 **생김새는 그대로 두고 그림체만** 새 판에 맞춘다.
옛 캐릭터 시트 `sheets/nail.png`는 더 옛날(둥근 공 몸·민무늬 목도리)이라 붙이지 않는다 — 붙이면 그 얼굴을 따라 그린다(0206·0224·0238에서 겪음).

| 첨부 | 어디에 | 그림 |
|---|---|---|
| Naïl v5 참고 `sprites/ref/ref_nail_v5.png`(게임 시트의 서기 칸) | 7-1(첫째 — 생김새) | ![Naïl v5 참고](../../tools/art/sources/ai/sprites/ref/ref_nail_v5.png) |
| 라미 캐릭터 시트 `sheets/rami.png` | 7-1(둘째 — 그림체만) | ![라미 캐릭터 시트](../../tools/art/sources/ai/sheets/rami.png) |

### 7-1. 새 캐릭터 시트 → `sheets/nail_v2.png`
**첨부 순서: Naïl v5 참고 → 라미 시트.** 새 대화.
```
Create a character reference sheet for a cozy pixel-art game: the baby mole from the first attached image, standing,
shown from the front and from a three-quarter view side by side on a plain light background (#E8E0D0), full body,
same proportions and colors as the first image. Naïl: a tiny baby mole with no visible ears (a mole's ears are hidden
in its fur), a big round head on a small round body, soft brown fur with a small tuft on top of the head, a big round
pink nose on a short tan muzzle, big shiny lavender eyes with a white highlight, rosy cheeks, large pink front paws
with cream claws, short legs, and a knitted red-orange checked scarf tied at the front with a knot. Cute and brave.
Use the second attached image only as a style reference for line, palette and pixel density: clean dark plum outline,
fur drawn as a few big soft shapes with 3-4 flat shades (not many thin spikes, no noisy texture), a clean face.
Take Naïl's design only from the first image. A clean, wordless image with no title, labels or color swatches.
Aspect ratio 16:9.
```
- 털이 또 가시처럼 잘게 나오면: `Keep everything the same, but draw the fur as a few big smooth tufts like the second attached image, with clean flat shading.`
- 귀가 생기면: `Remove the ears; a mole's ears are hidden in its fur.`

### 7-2. 초상화 넷(2×2 한 장) → `sheets/nail_portraits_v2.png`
**첨부: 7-1에서 받은 새 시트 한 장.** 새 대화. 받은 것은 Claude가 네 칸으로 잘라 `nail_normal·happy·worried·determined.png`를 바꾼다(라미 초상화와 같은 길, 0338).
```
Using the attached character sheet of Naïl, create a 2x2 grid of four dialogue portraits of the same character for
the same game. The four panels are squares of the same size, each with the same head-and-shoulders framing,
centered, facing slightly to the right, with his big pink front paws with cream claws raised in front of his scarf
visible at the bottom, on the same plain flat light background (#E8E0D0). The four panels are identical except for
the face: the same size, position, body, paws, scarf, colors and pixel style.
Top left: calm and neutral.
Top right: happy, eyes closed in a smile.
Bottom left: gently concerned, brows raised and a small, uneasy mouth.
Bottom right: gentle, brave determination: brows only slightly lowered, eyes bright and steady, a small firm but
soft mouth, never fierce.
Exactly four panels and exactly one Naïl in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, clothing, colors and pixel style exactly the
same as the sheet. No visible ears. Aspect ratio 1:1.
```
- 걱정 칸이 거절되면("언어 모델일 뿐이라…"): 맨 앞에 `Edit this image.`, 걱정을 `thoughtful, slightly unsure look`으로(0-2의 적어 둔 길).
- 네 얼굴이 칸마다 달라지면: 보통 하나만 1:1로 받고 0-2의 "표정만 바꾸기"로.

받으면 Claude가: 넷을 잘라 `ai_portraits.py`의 `nail` 칸(0~3)에 넣고, 털빛 셋(칸 18~29, `fur_variant`)이 새 털에서 다시 맞는지·얼린 팔레트 `nail_palette.png`를 새로 떠야 하는지 본다. 게임 Naïl(v5)과 얼굴이 어긋나 보이면 그때 따로 말한다.

### 7-3. 다시 — 앞모습의 그림체로(2026-12-08)
7-1·7-2를 받아 게임 크기(88칸)로 견줘 보니 **새 초상화가 옛것과 거의 같았다** — 털이 여전히 가시처럼 잘고 결이 잡음 같다. 까닭: 7-1 시트의
**옆모습(오른쪽)이 v5 참고의 옛 털 결을 그대로 옮겼고**, 7-2는 그 시트에서 그렸다. 시트의 **앞모습(왼쪽)만** 새 그림체(큰 털 덩어리·깨끗한 얼굴)로 나왔다.
앞모습은 주둥이가 납작해(고양이 입) 두더지의 튀어나온 분홍 코를 잃었다 — 그래서 **그림체는 앞모습에서, 주둥이·코 모양만 v5에서** 가져오게 한다.
받은 7-1·7-2는 기록으로 `sheets/nail_v2.png`·`nail_portraits_v2.png`에 두었다(게임에는 넣지 않았다). **이번에도 원본 크기로**(7-2가 512×512로 왔다).

| 첨부 | 어디에 | 그림 |
|---|---|---|
| 새 시트의 앞모습 `sprites/ref/ref_nail_v2_front.png` | 7-3(첫째 — 그림체·털·얼굴) | ![Naïl 앞모습](../../tools/art/sources/ai/sprites/ref/ref_nail_v2_front.png) |
| Naïl v5 참고 `sprites/ref/ref_nail_v5.png` | 7-3(둘째 — 주둥이·코 모양만) | ![Naïl v5 참고](../../tools/art/sources/ai/sprites/ref/ref_nail_v5.png) |

**첨부 순서: 앞모습 → v5 참고.** 새 대화.
```
Create a 2x2 grid of four dialogue portraits of Naïl, the baby mole, for a cozy pixel-art game.
Draw him exactly in the style of the first attached image: soft fur drawn as a few big rounded tufts with 3-4 flat
shades, a clean dark plum outline, big shiny lavender eyes with white highlights, rosy cheeks, the knitted red-orange
checked scarf, and big pink front paws with cream claws. Never spiky, thin or noisy fur. No visible ears.
Turn him a little to the right (a three-quarter view). Seen this way, his short tan muzzle sticks out forward with a
big round pink nose at its tip, like the second attached image; take only the shape of the muzzle and nose from the
second image, nothing else.
The four panels are squares of the same size, each with the same head-and-shoulders framing, centered, his big pink
front paws raised in front of his scarf visible at the bottom, on the same plain flat light background (#E8E0D0).
The four panels are identical except for the face: the same size, position, body, paws, scarf, colors and pixel style.
Top left: calm and neutral.
Top right: happy, eyes closed in a smile.
Bottom left: gently concerned, brows raised and a small, uneasy mouth.
Bottom right: gentle, brave determination: brows only slightly lowered, eyes bright and steady, a small firm but
soft mouth, never fierce.
Exactly four panels and exactly one Naïl in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Aspect ratio 1:1.
```
- 또 털이 가시처럼 나오면: 받은 그림을 앞모습 → 받은 그림 순서로 붙이고 `Edit the last attached image. Redraw only the fur to match the first attached image: a few big smooth rounded tufts with clean flat shading. Keep the faces, muzzle, nose, eyes, scarf and paws exactly the same.`
- 주둥이가 납작하면(고양이 입): `… make his muzzle stick out forward to the right with the big round pink nose at its tip, like a mole.`

## 8. 포포 걷기 영상 둘(2026-12-08, 사장 "그냥 포포 걷는걸 gif 로 다시 받자. 그러면서 짐 멘 버전의 gif 도 받고")
**왜 영상으로**: 지금 포포 걷기(`popo_walk_v1.png`)는 시트 한 장으로 받아 칸마다 따로 그려졌다 — 머리가 서기 칸보다 크고, 칸마다 얼굴·몸 너비가 조금씩 다르다. 등짐 판(6-1)은 그것을 고쳐 그려 같은 흠을 물려받았고 절반 크기로 왔다. 영상은 한 몸이 이어져 칸마다 얼굴·몸 너비가 같다(Naïl 0308·라미 0337이 그 길). 두 영상의 **첫 칸을 같은 자리·같은 배율**로 만들어 두어(서기 칸을 세 배로, 1280×720 마젠타 판) 둘이 같은 창으로 잘리고 같은 크기로 들어온다.

받으면 Claude가: `walk_ai.CLIPS`에 `popo`·`popo_pack` 두 줄(디딤·지나감 네 칸을 고르고 같은 창) → `<이름>_walk_v1.png` 띠를 영상에서 다시 만들고 `WALK` 상자를 띠에 맞춘다. 1장 마을의 포포 걷기도 함께 바뀐다(같은 포포). 그때까지는 지금 그림(6-1을 두 배로 키운 것)을 쓴다.

### 8-1. 포포 걷기 → `sprites/popo_walk_v1.gif`
**첫 칸: `ref_popo_walk_first.png`.** 16:9.
```
Keep the camera fixed. Keep the raccoon's size, proportions, colors and pixel art style exactly as in the first
frame, always in the same three-quarter view, facing right. The raccoon walks in place: short, easy steps, one foot
then the other, the arms swinging a little, the big striped tail swaying and the ears bobbing gently. The yellow
pencil stays behind his ear. Plain magenta background, no camera movement, no zoom, no extra objects, no text,
no impact effects. 3 seconds, a smooth loop.
```

### 8-2. 등짐 포포 걷기 → `sprites/popo_pack_walk_v1.gif`
**첫 칸: `ref_popo_pack_walk_first.png`.** 16:9. 8-1과 같은 말에 등짐 한 줄만 더했다(두 걸음이 같은 박자로 오게).
```
Keep the camera fixed. Keep the raccoon's size, proportions, colors and pixel art style exactly as in the first
frame, always in the same three-quarter view, facing right. The raccoon walks in place: short, easy steps, one foot
then the other, the arms swinging a little, the big striped tail swaying and the ears bobbing gently. The yellow
pencil stays behind his ear. The wooden travel pack stays strapped on his back, bouncing slightly with each step,
and the small blue bottle at his hip swings a little; the pack never covers his face or arms. Plain magenta
background, no camera movement, no zoom, no extra objects, no text, no impact effects. 3 seconds, a smooth loop.
```
- 옆모습으로 돌아서면: `… keep the same three-quarter view as the first frame; do not turn him to a side view.`
- 앞으로 걸어 나가면(화면 안에서 움직이면): `… he walks in place and stays in the center of the frame.`

**받은 뒤(0340)**: 7-3은 새 그림체로 왔다 — 다만 앞모습이고 주둥이가 튀어나오지 않았다(작은 분홍 코). 고치기 한 줄(`Edit the attached image. In all four panels, make only Naïl's nose bigger: a big round pink mole nose about twice as wide, sticking out a little from the tan muzzle. Keep everything else exactly the same.`)로 코를 키운 판(`sheets/nail_portraits_v3b.png`)을 쓴다. 8-1·8-2는 프롬프트대로 제자리 걸음 30칸, 한 걸음 6칸.

## 9. 언덕의 무기 셋 · 야영 자리 물건 · 작은 들쥐 초상화(2026-12-08)
사장: "이미지 생성할것 있으면 생성해달라 해." 지금 코드로 그리는 2장 그림과 다음 일(언덕 무기, #38)에 쓸 그림. 틀은 `hub-sprite-prompts.md`의 시트 G(무기)·K(작은 물건)와 위의 라미 초상화 2×2.
그림체 판은 2026-12-08에 다시 만들었다(`python3 tools/art/hub_ref.py` — 0327에서 부술 것 그림이 바뀌어 옛 판과 달랐다).

| 받는 것 | 붙일 그림 | 받은 원본 이름 |
|---|---|---|
| 9-1 언덕 무기 셋 | `sprites/ref/ref_hub_style_blue.png`(흰 깃털이 있어 파란 판) | `sprites/gear_g4_v1.png` |
| 9-2 야영 자리 물건 넷 + 굴 어귀 | `sprites/ref/ref_hub_style.png` | `sprites/camp_l1_v1.png` |
| 9-3 작은 들쥐 초상화 넷(2×2) | `sheets/rami.png` + `sheets/rami_portraits_v1.png` | `sheets/pup_portraits_v1.png` |

- 9-1 무기 셋은 지역 물건에서 왔다(A1 — 건네받은 것): Naïl = 두두의 둥지 가지를 라미의 노란 끈으로 묶은 발톱, 모모 = 황새 깃 각반, 도토 = 도꼬마리(털에 붙어 오는 씨 — "길을 잃은 것들은 몸에 딴 곳의 것이 붙어 있다", `chapter-2.md` 5장). 무기 번호는 15·16·17(`equipment::WEAPONS` 끝).
- 9-2는 0356의 코드 그림 넷(`render/wild.rs draw_stall`·`draw_map_stone`·`draw_home_sign`·`draw_ribbon_stake`)과 0355의 굴 어귀(`draw_cave_mouth`).
- 9-3 작은 들쥐는 H-4에서 말하는 이(`Speaker::Pup`) — 지금 초상화는 색 네모다.

### 9-1. 언덕 무기 셋
```
Draw three new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Do NOT use blue in any of the icons.
Background: solid pure BLUE, exactly like the attached image.
One row, three items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no legs, no characters.
1. Twig claws: a mole's digging mitt made of light-brown woven twigs, with THREE thick knobbly twig claws pointing up and slightly fanned, and one bright yellow ribbon wound twice around the mitt with a short loose end.
2. Stork feather cuff: for a rabbit's long hind foot, seen from the side, toes pointing right. A thick ankle cuff of white feathers with black tips, the feathers fanning backward like a small wing. The foot is closed at the ankle (not cut off).
3. Cocklebur: one oval olive-tan burr, taller than wide, covered in short thick hooked spines, with two bigger curved horns at the top. Clearly not round.
```

### 9-1b. 도꼬마리 다시(2026-12-08)
v1의 도꼬마리는 옆 가시가 좌우 쌍이라 가방 칸(22px)에서 작은 벌레처럼 읽혔다 — 사장 "도꼬마리 다시 받자". v1 원본(`sprites/gear_g4_v1.png`)을 붙여 고치기로 → `sprites/gear_g4_v2.png`(변환기는 셋째 칸만 v2에서).
```
Edit the attached image. Change ONLY the third item on the right (the cocklebur). Keep the first two items, the blue background, the pixel size and the canvas exactly the same.

Redraw the cocklebur so it can NOT be mistaken for a bug or a beetle:
- One plump olive-shaped seed pod, a little taller than wide, slightly tilted, in olive green-brown (two or three tones, one light highlight at the top-left).
- Covered ALL OVER with many short stubby hooked spines: small light-tan bumps sticking out evenly all around the outline, at different angles, NOT in matching left-right pairs, and some spine dots on the body too.
- Two big thick curved hooks at the top, like two little horns bending outward.
- No center line or seam down the middle, no head, no legs, no segments, no eyes.
- Same chunky pixel blocks and the same dark plum outline as the other two items, every part at least 2 blocks thick.
```

### 9-2. 야영 자리 물건 넷 + 굴 어귀
```
Draw five new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown SMALL in the game, so keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each,
one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is as wide as the mole and half as tall, 2 is a little smaller than the mole,
3 is as tall as the mole, 4 is as tall as the mole but thin, 5 is about one and a half moles wide.
Do NOT use pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No grass around them, no characters. Seen from the same top-down three-quarter view as the reference.
1. Trader's mat: a small woven straw mat lying on the ground with three goods on it: a little pile of red berries, a small cloth seed pouch, and a glass jar with a yellow-green firefly glow inside.
2. Map stone: a flat grey stone with a sheet of cream paper map spread on top, held down by two small pebbles; a simple brown dotted path line on the paper.
3. Village signpost: a short wooden post with one arrow board pointing LEFT, a tiny house shape carved into the board.
4. Ribbon stake: a thin wooden stake pushed into the ground with a bright yellow ribbon tied near the top, the ribbon ends fluttering to the right.
5. Hill cave mouth: a low rounded grassy mound with a dark round burrow opening in the front, a few thick roots hanging over the opening, small stones around the base.
```

### 9-3. 작은 들쥐 초상화 넷(2×2)
라미와 같은 무리의 어린 들쥐. 캐릭터 시트 없이 라미 시트·초상화를 그림체 기준으로 바로 받는다 — 말하는 장면이 H-4 하나라 몸 그림(스프라이트)은 받지 않는다(지킬 것의 그림이 몸이다).
```
Using the attached character sheet and portraits of Rami as the style and framing reference, create a 2x2 grid of four
dialogue portraits of a NEW character for the same game: a very young field mouse pup from the same herd as Rami.
Smaller and rounder than Rami, light golden-brown fur, a cream belly, oversized round ears with pink insides, a tiny pink nose,
big shiny dark eyes, a little tuft of fur on top of the head, and a small green leaf tied around the neck like a scarf. No bag, no stick.
The four panels are squares of the same size with the same head-and-shoulders framing as Rami's portraits, centered,
facing slightly to the right, on the same plain flat light background (#E8E0D0). The four panels are identical except
for the face: the same size, position, body, scarf, colors and pixel style.
Top left: curious, looking up a little, ears forward.
Top right: worried, ears drooping, paws held together at the chest.
Bottom left: happy, eyes closed in a big smile, ears up.
Bottom right: surprised, eyes wide, ears straight up.
Exactly four panels and exactly one pup in each panel. Thin straight gaps of the background color between the panels,
no borders, no text, no labels. Aspect ratio 1:1.
```

## 10. 언덕의 남은 코드 그림(2026-12-08, ◆3 설문 "지금 언덕 소품 시트 한 장으로")
지금 코드로 그리는 언덕의 것을 원본으로 바꾼다. 틀은 9-2(야영 자리 물건)와 같다 — 한 줄, 그림 사이 띄움, 닫힌 외곽선, 마젠타 바탕.
**갇힌 무리는 어린 들쥐로 바꾼다**(Claude 정함 2026-12-08): 지금 그림은 진딧물 꼴 초록 벌레(임시)였는데, H-4가 "작은 짐승들 사이에서"이고 말하는 이가 작은 들쥐(9-3 초상화)다 — 지킬 것이 무리의 새끼들이면 털기(개미가 파헤친다)가 더 아프고, 초상화와 몸이 이어진다.

| 받는 것 | 붙일 그림 | 받은 원본 이름 | 지금 코드 그림 |
|---|---|---|---|
| 10-1 어린 들쥐(갇힌 무리) 네 칸 | `sheets/pup_portraits_v1.png` + `sprites/ref/ref_hub_style.png` | `sprites/pup_v1.png`(받음, 넣음) | `draw_herd_bug` |
| 10-2 언덕의 작은 것 여섯 | `sprites/ref/ref_hub_style.png` | `sprites/hill_small_v1.png`(받은 둘째 판, 넣음) | `draw_read_seed`·`draw_sprout`(셋)·`draw_bloom_clump`·방울(`draw_errands`)·`draw_branch` |
| 10-3 언덕의 큰 것 다섯 | `sprites/ref/ref_hub_style.png` | `sprites/hill_big_v1.png`(받음, 넣음) | `draw_nest`(온전·반쪽)·`draw_mark_stone`(읽기 전·뒤)·`draw_board` |

### 10-1. 어린 들쥐(갇힌 무리) 네 칸
```
Using the attached portraits of the field mouse pup as the character reference and the attached sprites as the STYLE reference,
draw a small sprite sheet of the SAME pup character for a cute top-down action game, seen from the same top-down three-quarter
view as the style sprites: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left.
The pup is tiny: about HALF as tall as the mole in the style reference. Light golden-brown fur, cream belly, oversized round ears
with pink insides, a tiny pink nose, big shiny dark eyes, a little tuft of fur on top of the head, a small green leaf scarf.
Keep it SIMPLE and BOLD for a very small sprite: at most 5 colors, every part at least 3 blocks thick, no thin whiskers.
One row of FOUR frames, the same pup at the same size in every frame, all facing slightly to the right, well separated:
1. Sitting, paws together, ears up.
2. Sitting, huddled and scared, ears flat back, eyes squeezed shut.
3. Walking, left foot forward.
4. Walking, right foot forward.
Background: solid pure MAGENTA (#FF00FF). No text, no shadows, no glow, no ground.
Every frame must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
```

### 10-2. 언덕의 작은 것 여섯
```
Draw six new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, on bright green grass, so keep them SIMPLE and BOLD: big chunky shapes,
at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick. Do NOT make anything green-on-green: give every leaf a dark outline.
Sizes compared to the mole in the reference: 1 is a quarter of the mole, 2 to 4 grow from a quarter to half of the mole,
5 is a quarter of the mole, 6 is as wide as the mole and a quarter as tall.
Do NOT use pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, six objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no grass around them, no characters.
1. Strange seed: one plump oval seed lying on its side, warm chestnut brown, one cream white speck on top. Clearly a seed, not a stone.
2. Sprout: a tiny stem with two round seed leaves, standing up.
3. Bud: the same stem, a little taller, with two leaves and one closed round flower bud on top.
4. Hill flowers: a small clump of THREE open flowers on short stems, one orange, one pale yellow, one lavender blue, each with a dark center.
5. Little bell: one round brass bell with a short loop of bright red string on top.
6. Fallen branch: one short forked branch lying down, light brown bark, two side twigs with a few small leaves.
```

### 10-3. 언덕의 큰 것 다섯
```
Draw five new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 and 2 are two moles wide and one mole tall, 3 and 4 are one and a half moles wide
and half a mole tall, 5 is one and a half moles wide and one and a half moles tall.
Do NOT use pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no grass, no tree, no characters. Seen from the same top-down three-quarter view as the reference.
1. Big stork nest: a wide messy bowl of thick sticks and twigs woven together, a few sticks poking out at the sides, empty inside.
2. The same nest half pulled apart: only the left half is still there, the right side is gone, with a few loose sticks hanging off the broken edge.
3. Flat mark stone: a low flat grey stone with three short carved lines on top that all lead into one carved water drop shape.
4. The same flat mark stone after it was read: the carved lines and the water drop now hold a little bright blue water.
5. Notice board: two short wooden posts holding one wide plank, and a sheet of cream paper pinned on the plank with a simple drawing:
   a green hill, a brown dotted path, and one small blue water drop in the empty right corner.
```
