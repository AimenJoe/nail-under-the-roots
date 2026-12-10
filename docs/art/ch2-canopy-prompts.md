# 2장 셋째 지역(수관 마을) 그림 프롬프트

◆4 설문(2026-12-10, 0379)의 답 "수관 마을 그림은 만들기 시작할 때 목록과 프롬프트를 대화로". 누가 무엇인지는 `docs/chapter-2/regions.md` "수관 마을"(적 표·주인 표·고르는 일)과 `docs/chapter-2.md` 4.3·"사람"(하미·마리와 모리). 장면 글은 `docs/chapter-2/script.md` C-1~C-8.
쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 수관 마을은 **나무껍질(따뜻한 밝은 갈색)·이끼(초록)·그 아래 아득한 숲(짙은 초록)**이다. 언덕은 초록을, 물가는 파랑·짙은 갈색을 피했다 — 여기서는 **갈색과 초록을 몸의 큰 빛깔로 쓰지 않는다.** 송충이는 노랑·주황, 하늘소는 윤나는 검정에 흰 점, 말벌은 노랑·검정 띠.

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받은 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 셋 시트(4×2씩): 송충이 · 말벌 · 하늘소 | `sprites/ref/ref_redo_style.png` | `sprites/caterpillar_v1.png`·`wasp_v1.png`·`longhorn_v1.png` | `mobs_ai.py` `MOBS` 한 줄씩(송충이 24칸, 말벌·하늘소 32칸) |
| 2 | 하미(하늘다람쥐 바구니지기) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/hami_concepts.png` | 실제 크기 시안 → 고르기(0331로 Claude가 정하고 보고) |
| 2 | 마리와 모리(까치 내외, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/magpie_concepts.png` | 같음 |
| 3 | 고른 안으로 하미 시트·걷기 영상·캐릭터 시트·초상화 넷 · 까치 시트 둘·캐릭터 시트·초상화 넷 | 고른 안 | `sprites/hami_v1.png`·`hami_walk_v1.gif`·`sheets/hami.png`·`sheets/hami_portraits_v1.png` · `sprites/magpie_v1.png`·`magpie_v1b.png`·`sheets/magpies.png`·`sheets/magpie_portraits_v1.png` | 물가의 미루·다루와 같은 길 — 프롬프트는 고른 뒤 이 문서 3장에 |
| 4 | 수관의 것 세 장(큰 것 다섯 · 다리와 연결 자리 다섯 · 작은 것 다섯) | `sprites/ref/ref_hub_style.png` | `sprites/canopy_big_v1.png`·`canopy_rope_v1.png`·`canopy_small_v1.png` | 물가 `water_ai.py`와 같은 틀(`canopy_ai.py`) |
| 5 | 일러스트 `canopy_top` — 꼭대기에서 내려다본 숲과 둥근 터(C-7) | 없음(사람 없는 풍경) | `illust/canopy_top.png` | `ai_illust.py` `AI_SCENES` |
| — | 수수 동행 · 도토 길잡이 | 없음 — 지금 `susu.png`(걷기 넷 있음)·`doto.png`를 쓴다 | | |

타일(가지 바닥의 나무껍질·그 아래 아득한 숲·줄기 속)은 먼저 코드로 짜 보고(`terrain.rs`), 모자라면 그때 목록을 낸다.
곡은 CC0에서 Claude가 고른다(`make_audio.py`).

## 1. 잡몹 셋(새 대화마다 `ref_redo_style.png` 한 장)

게임 크기(외곽선까지 키, 오른쪽을 본 옆모습): 송충이 약 9px(길이 약 16) · 말벌 약 13px(날개까지) · 하늘소 약 14px(더듬이 빼고).
칸은 1장 잡몹(0221)과 같은 뜻 + 2장에서 더 쓰는 칸 하나(일곱째). 4열 × 2줄.

### 1-1. 송충이 (체력 1, 떼로 — 줄기 속 천장에서 실을 타고 내려온다) → `sprites/caterpillar_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a plump, fuzzy CATERPILLAR, bright warm YELLOW with soft ORANGE bands between its round body segments,
a row of short cream tufts of fuzz along its back, a round orange head with two tiny stubby horns, and little stubby
legs underneath. It is a real bug drawn as a cute game creature: squishy, wriggly and a little silly, never scary.
It is NOT evil or corrupted: glossy black eyes with one white highlight, no red glow, no purple threads, no mouth line.
Do NOT use green or brown on the body (the game's ground is green moss and brown bark).
Draw the tufts and legs THICK and bold (at least 3 pixel blocks wide), because the game shrinks the sheet a lot.
Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the caterpillar is about one third as tall as the raccoon in the reference, and long and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT, except frame 7.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing   2. crawling (body bunched up into a hump in the middle)   3. crawling (body stretched out long and flat)
4. rearing up, front half lifted, about to lunge   5. lunging forward, head first   6. hurt (curled back, eyes
squeezed shut)   7. hanging upside down from ONE thick cream-white silk thread that goes straight up out of the top
of the frame, body hanging straight down, head at the bottom (draw the thread at least 3 pixel blocks wide)
8. knocked out: curled into a loose ring on its side, eyes closed (dazed, not dead)
```

### 1-2. 말벌 (체력 3, 늘 난다 · 침 돌진(띠) · 셋이 번갈아) → `sprites/wasp_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a small, slim PAPER WASP, a bright golden-yellow body with wide clear black stripes, a narrow waist,
a round yellow face, two short bent antennae, two pairs of solid pale wings, thin legs tucked under, and a small
blunt stinger. It is a real bug drawn as a cute game creature: fussy, proud and quick-tempered about its nest, never
scary. It is NOT evil or corrupted: big glossy black eyes with one white highlight, no red glow, no purple threads,
no mouth line, no angry eyebrows. Draw the wings as solid pale shapes with an outline (not thin lines, not
see-through) and the legs and antennae THICK (at least 3 pixel blocks wide). Dark plum outline (#2B1D2A) of one
color around the whole silhouette.

Size: the wasp is about half as tall as the raccoon in the reference, slimmer than a bumblebee. It is always flying.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. hovering, wings up   2. hovering, wings down   3. flying forward, body level   4. pulling back in the air, tail
curled forward under the body, about to dart   5. darting forward fast, body straight like an arrow, stinger first
6. hurt (tumbling back in the air, eyes squeezed shut)   7. stuck: its stinger stuck in a small piece of bark,
wings buzzing, looking annoyed   8. knocked out: lying on its back, legs curled up, wings flat, eyes closed (dazed,
not dead)
```

### 1-3. 하늘소 (체력 6, 느리다 · 머리로 민다 — 맞으면 3칸 밀린다 · 뒤가 약점) → `sprites/longhorn_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a long, sturdy LONGHORN BEETLE with a glossy jet-BLACK shell covered in round bright WHITE spots,
a broad blunt head made for pushing, two very long antennae with black and pale-blue bands that curve back over its
body, and six strong legs. It is a real bug drawn as a cute game creature: slow, serious and stubborn, like a little
bulldozer, never scary. It is NOT evil or corrupted: small glossy dark eyes with one white highlight, no red glow,
no purple threads, no mouth line. Make the shell look hard (a bright highlight band on top). Draw the antennae and
legs THICK and bold (at least 3 pixel blocks wide) — shorten the antennae rather than make them thin.
Do NOT use brown or green on the body. Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the beetle is about two thirds as tall as the raccoon in the reference (not counting the antennae), long and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing   2. walking (legs on one side forward)   3. walking (the other legs forward)   4. head lowered, legs
braced wide, about to push   5. shoving forward hard with the top of its head, legs digging in   6. hurt (flinching
back, eyes squeezed shut)   7. turned halfway, showing its soft pale-cream back end, looking over its shoulder
in surprise   8. knocked out: lying on its back, legs curled up, eyes closed (dazed, not dead)
```

## 2. 하미 · 마리와 모리 — 1단계 생김새 여섯 안(새 대화마다 `ref_redo_style.png` 한 장)

### 2-1. 하미 (하늘다람쥐, 윗마을 바구니지기 — 내려가자는 쪽과 말자는 쪽 사이의 어른. 느긋하고 점잖다) → `sprites/hami_concepts.png`
```
Character design exploration for a NEIGHBOR character in a cute top-down pixel art action game: HAMI, a Japanese
dwarf FLYING SQUIRREL who keeps the lift basket of a village built high in the branches of giant trees. Hami is an
elder of the tree village, calm, polite and a little slow to speak, standing between those who want to go down and
those who want to stay up — easy to like.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Hami in a 3x2 grid, each standing upright in a 3/4 top-down view facing right, each
about as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as a flying squirrel from its silhouette alone, even when shrunk to 26 pixels tall:
HUGE round dark eyes with a white highlight, a soft round head with small rounded ears, a loose furry gliding
membrane between the front and back paws (drawn as a clear wide flap of fur at the sides), a wide flat fluffy tail,
soft pale silver-grey fur on the back and a snow-white belly, no mouth line. Give each design a basket keeper's
thing: a coil of thick rope over one shoulder, a small brass hand bell, a woven reed vest, or a little round cap.
Vary the six: small and round / tall and thin / an old one with white tufts at the ears / a woven reed vest and
a hand bell / rope coiled over the shoulder, arms crossed, thinking / the gliding membrane spread wide, calling down.
Never draw brown or green as the main color (the ground is brown bark and green moss).
```

### 2-2. 마리와 모리 (까치 내외, 수관 마을의 주인 — 쇠고리와 밧줄을 둥지에 엮었다. 수다스럽고 뻔뻔하다. 둘이 번갈아 말한다) → `sprites/magpie_concepts.png`
```
Character design exploration for the BOSS of a region in a cute top-down pixel art action game: MARI and MORI, a
married couple of MAGPIES who live in a huge nest at the very top of a giant tree. They took the iron rings and
ropes of the village lift to weave into their nest — not because they shine, but because they are strong. They are
not villains: chatty, cheeky, shameless, always finishing each other's sentences, and in the end easy to bargain with.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of the PAIR in a 3x2 grid. In each cell draw the two magpies side by side, both standing
in a 3/4 top-down view facing right, each about one and a half times as tall as the raccoon in the reference.
Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as magpies from the silhouette alone, even when shrunk to 36 pixels tall: a glossy black head,
chest and back, a bright white belly and big white shoulder patches, wings and a LONG tail with a blue-green sheen,
a strong black beak, round dark eyes with a white highlight. Keep them cute and round-bodied.
The two in each pair MUST be easy to tell apart at a glance, even as tiny sprites: give one of them one clear
mark the other does not have — for example a bent iron ring worn around the neck, a bottle cap stuck on the head
like a hat, a bright tuft of white on the forehead, or a much longer tail.
Vary the six pairs: round and fluffy / sleek and tall / one big and one small / one wears an iron ring, the other a
bottle cap / both puffed up, chattering with beaks open / one with wings spread wide, the other leaning on a stick.
Never draw brown or green as the main color.
```

## 3. 2단계 시트(고른 안으로)
고른 안이 오면 여기에 칸마다 통째로 쓴다(물가 숲 3장과 같은 꼴 — 칸마다 새 대화, 첨부는 적힌 차례대로).

## 4. 수관의 것 — 세 장(물가 4·6과 같은 틀)
크기끼리 세 장으로 나눈다(집·둥지 ↔ 병뚜껑). 셋 다 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
가지 위에 놓이는 것은 **밝은 갈색 나무껍질과 이끼 초록 위에서** 읽혀야 한다 — 나무는 밝은 꿀빛·회색빛 나무로, 짙은 갈색을 큰 빛깔로 쓰지 않는다.

| 받는 것 | 받은 원본 이름 | 쓰는 곳 |
|---|---|---|
| 4-1 수관의 큰 것 다섯 | `sprites/canopy_big_v1.png` | 하늘다람쥐네 나무 구멍 집(가지 층 `H`)·떨어진 바구니와 줄 똬리(밑동 `b`)·옛 승강대 틀·새 승강 바구니(`lift`)·까치 둥지(꼭대기 `N`) |
| 4-2 다리와 연결 자리 다섯 | `sprites/canopy_rope_v1.png` | 밧줄 다리 판자(가로·세로)·연결 자리 말뚝 풀림·묶임·막힌 속길(쳐서 뚫는 덩굴 마개) |
| 4-3 수관의 작은 것 다섯 | `sprites/canopy_small_v1.png` | 쇠고리·병뚜껑(흥정)·씨앗 꼬리표(C-7)·윗마을의 방울(길머리)·까치 고리(주인의 것 → `charms.png`) |

### 4-1. 수관의 큰 것 다섯 → `sprites/canopy_big_v1.png`
```
Draw five new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is two moles wide and two moles tall, 2 is one and a half moles wide and
one mole tall, 3 is two moles wide and two and a half moles tall, 4 is two moles wide and one and a half moles tall,
5 is four moles wide and three moles tall.
Do NOT use blue, pink or purple in any of the objects. These objects sit on light brown tree bark and green moss, so use
LIGHT honey-colored and silver-grey wood and pale straw colors, never dark brown or green as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no branches, no leaves around them, no characters. Seen from the same top-down three-quarter view as the reference.
1. Flying squirrel's house: a round tree-hollow cottage built into a short thick section of pale grey tree trunk, a
   round dark doorway, a small round window with warm light, and a little woven reed awning over the door.
2. Fallen lift basket: a big round woven straw basket lying tipped over on its side, one side squashed, with a thick
   coil of broken cream rope heaped beside it, the frayed rope end sticking up.
3. Old lift frame: a tall wooden A-frame of two thick pale poles crossed at the top, with a big wooden pulley wheel
   hanging at the top and a few short broken cream rope ends dangling, no basket.
4. New lift basket: a big round woven straw basket standing upright, clean and new, with TWO thick cream ropes rising
   from its rim and two shiny iron rings where the ropes are tied.
5. Magpie nest: a huge round untidy nest of light grey sticks and twigs woven together, with several bent iron rings,
   short lengths of cream rope and two small shiny bottle caps woven into the sticks, a deep dark hollow in the middle.
```

### 4-2. 다리와 연결 자리 다섯 → `sprites/canopy_rope_v1.png`
```
Draw five new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown SMALL in the game, on light brown bark and over a dark green forest far below, so keep them
SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines,
NO tiny details, NO texture. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 is two moles wide and half a mole tall, 2 is half a mole wide and two moles
tall, 3 and 4 are half a mole wide and one mole tall, 5 is one mole wide and one mole tall.
Do NOT use blue, pink or purple in any of the objects. Use LIGHT honey-colored wood and cream rope, never dark brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no branches, no characters. Seen from the same top-down three-quarter view as the reference.
1. Rope bridge, crossing left to right: a short straight walkway of five light wooden planks laid side by side across two
   thick cream ropes, with a thick cream hand rope running along the top edge and the bottom edge.
2. The same rope bridge, crossing top to bottom: the same planks and ropes, turned to run up and down.
3. Knot post, untied: one short thick wooden post with a loose cream rope lying slack at its foot.
4. The same knot post, tied: the same post with the cream rope wound tightly around it three times and a big neat knot.
5. Blocked tunnel: a round plug of tangled pale dry vines and wood chips stuffed into a dark round hole, sticking out a little.
```

### 4-3. 수관의 작은 것 다섯 → `sprites/canopy_small_v1.png`
```
Draw five new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, as treasures lying on the ground, so keep them SIMPLE and BOLD: big chunky
shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: every object is half a mole wide.
Do NOT use blue, pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no characters.
1. Iron ring: one thick round iron ring, warm grey with one bright highlight, a little bent.
2. Bottle cap: one round bottle cap with a crimped edge, bright golden yellow with one red stripe across the top.
3. Seed tag: a small flat wooden tag with a short loop of string at the top, and a simple carved mark on it: three
   short straight lines side by side and one round drop below them, drawn big and clear.
4. Signal bell: a small round brass bell with a short loop of red cord at the top and a little clapper showing below.
5. Magpie ring: a thick bent iron ring with one small black-and-white feather tied to it with cream string.
```

## 5. 일러스트 `canopy_top` — 꼭대기에서 내려다본 숲과 둥근 터(C-7) → `illust/canopy_top.png`
게임 640×360. 장면 글은 `docs/chapter-2/script.md` C-7(【숲이 발밑에 있었다. 언덕이 저기, 물빛이 저기.】【그리고 숲 한가운데, 빛깔이 다른 둥근 터가 하나 있었다.】). 사람은 넣지 않는다 — 대화는 그림 위에서 한다. 새 대화, 첨부 없음.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: the friends have finally climbed to the very top of a giant tree in a village built in the branches, and look out over the whole forest for the first time. The mood is wide, quiet and full of wonder, a deep breath after a long climb, with a small mystery.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Soft light comes from the upper left. A warm, muted, earthy limited palette of moss greens, leafy golds, soft sky blues and late-afternoon gold.
Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm and simple, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene. There are no characters in this image.
Scene: The view from the very top of a giant tree, looking out and down over a sea of green treetops that rolls away to the horizon in soft layers. In the bottom third, the closest thing is the rounded top of the tree itself: a broad, calm crown of big leaves and the edge of a messy magpie nest of grey sticks in one bottom corner, simple and soft, because a text box covers it. In the far left distance, a gentle sunny hill with tall golden grass under a wide sky. In the middle distance on the right, a glint of a winding river and a still pond flashing silver light between the trees. And in the very middle of the forest, framed between the treetops, one round open clearing whose color is clearly different from everything around it: a soft rust-red and pale gold ring of overgrown old garden, with a faint circle of tumbled grey stone wall barely showing through the plants, quiet and a little mysterious. A few small birds far away. Late afternoon gold light, long soft shadows across the treetops. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```
