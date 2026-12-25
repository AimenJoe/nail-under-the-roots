# 2장 넷째 지역(잊힌 정원) 그림 프롬프트

수관 마을과 같은 길(0379 "그림은 만들기 시작할 때 목록과 프롬프트를"). 누가 무엇인지는 `docs/chapter-2/regions.md` "잊힌 정원"(적 표·주인 표·고르는 일)과 `docs/chapter-2.md` 4.4·"사람"(어치 토리). 장면 글은 `docs/chapter-2/script.md` G-1~G-6.
쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 잊힌 정원은 **웃자란 풀(초록 — 언덕·물가·수관의 풀이 뒤섞임)·회색 돌담·짙은 흙 두둑·녹슨 붉은빛과 옅은 금빛의 마른 풀**이다. 초록·회색·흙갈색을 몸의 큰 빛깔로 쓰지 않는다 — 민달팽이는 살구빛, 사마귀는 난초사마귀의 분홍빛 흰색, 어치는 분홍빛 도는 담황색에 푸른 깃.

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받은 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 둘 시트(4×2씩): 민달팽이 · 사마귀(정예) | `sprites/ref/ref_redo_style.png` | `sprites/slug_v1.png`·`mantis_v1.png` — **받음(2026-12-15)** | `mobs_ai.py` `MOBS` 한 줄씩(민달팽이 24칸, 사마귀 32칸) |
| 2 | 토리(어치, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/jay_concepts.png` — **받음(2026-12-15)**, ①을 골랐다(아래) | 실제 크기 시안 → 고르기(0331로 Claude가 정하고 보고) → `sprites/ref/ref_jay_pick.png` |
| 3 | 고른 안으로 토리 시트 둘 · 캐릭터 시트 · 초상화 넷 | 고른 안 | `sprites/jay_v1.png`·`jay_v1b.png`·`sheets/jay.png`·`sheets/jay_portraits_v1.png` — **받아 붙임(2026-12-23, 0485)** | `mobs_ai.py` `jay` → `jay.png` 40칸 열셋 · `split_portraits.py` → `ai_portraits.py` 칸 69~72 — 프롬프트는 이 문서 3장 |
| 4 | 정원의 것 넷(큰 것 다섯 · 참나무 · 덩굴 여덟 · 작은 것 여덟) | `sprites/ref/ref_hub_style.png` | `sprites/garden_big_v1.png`·`garden_oak_v1.png`·`garden_vine_v1.png`·`garden_small_v1.png` — **받음(2026-12-15)** | 수관 `canopy_ai.py`와 같은 틀(`garden_ai.py`) |
| 5 | 일러스트 `garden_buried` — 풀에 묻힌 돌담(G-1) | 없음(사람 없는 풍경) | `illust/garden_buried.png` — **받음(2026-12-15)** | `ai_illust.py` `AI_SCENES` |
| 6 | 일러스트 `garden_handover` — 자리를 부르는 어치와 받아 적는 라미(G-5) | 토리 캐릭터 시트 `sheets/jay.png` · 라미 캐릭터 시트 `sheets/rami.png` | `illust/garden_handover.png` — **받아 붙임(2026-12-23, 0485)** | 같음 — G-5 가운데 두 줄을 그림 위에서 |
| 7 | 씨앗 굴 어귀(흙 둔덕의 돌 문틀 구멍) 한 장 — 0419에서 더함 | `sprites/ref/ref_hub_style.png` | `sprites/garden_cellar_v1.png` — **받아 붙임(2026-12-25, 0490)** | `garden_ai.py BIG_MORE` → `garden.png` 칸 5(`art::GARDEN_CELLAR`, 40×25 — 꼬리표가 읽히게 30×19보다 크게) |
| — | 도토 동행 · 라미 · 포포 | 없음 — 지금 시트를 쓴다 | | |

타일(돌담·도랑·두둑·볕 드는 칸의 밝기)은 먼저 코드로 짜 보고(`terrain.rs`), 모자라면 그때 목록을 낸다(수관과 같다).
곡(가장 조용한 곡)은 CC0에서 Claude가 고른다(`make_audio.py`).

## 1. 잡몹 둘(새 대화마다 `ref_redo_style.png` 한 장)

게임 크기(외곽선까지 키, 오른쪽을 본 옆모습): 민달팽이 약 8px(길이 약 17) · 사마귀 약 22px(낫을 든 채).
칸은 1장 잡몹(0221)과 같은 뜻(1 서기 · 2·3 움직임 · 4 겨눔 · 5 침 · 6 다침 · 7 그 벌레만의 것 · 8 주저앉음). 4열 × 2줄.

### 1-1. 민달팽이 (체력 5, 느리다 · 지나간 자리에 느려지는 끈끈한 자국을 6초 남긴다) → `sprites/slug_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a plump, soft GARDEN SLUG with NO shell, a glossy warm APRICOT-PEACH body, a paler cream belly-foot
underneath, a smooth rounded mantle on its back, and two short thick eye stalks with round glossy black eyes on top
(each with one white highlight). It leaves a shiny wet trail. It is a real bug drawn as a cute game creature: slow,
sleepy and squishy, a little silly, never scary or slimy-gross. It is NOT evil or corrupted: no red glow, no purple
threads, no mouth line. Make the body look WET and glossy (one bright white highlight streak along the back).
Do NOT use green, grey or brown on the body (the game's ground is overgrown green grass, grey stones and dark soil).
Draw the eye stalks THICK (at least 3 pixel blocks wide). Dark plum outline (#2B1D2A) of one color around the whole
silhouette.

Size: the slug is about one third as tall as the raccoon in the reference, and long and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. resting, eye stalks up   2. crawling (body stretched out long and flat)   3. crawling (body bunched up shorter
and taller)   4. front end raised, eye stalks pointing forward, about to lunge   5. lunging forward head first,
body stretched to its longest   6. hurt (eye stalks pulled in short, eyes squeezed shut, body squished)
7. leaving a big shiny puddle of trail: the slug sits in a small round glossy pale-peach puddle that spreads on the
ground under it   8. knocked out: flopped flat on its side, eye stalks drooping, eyes closed (dazed, not dead)
```

### 1-2. 사마귀 (정예, 체력 14 · 낫 두 번 — 띠 둘이 0.4초 사이, 둘 다 받아친다 · 뒷걸음질) → `sprites/mantis_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: an ORCHID MANTIS, a slender praying mantis whose body is soft creamy WHITE with pale PINK petal-shaped
flaps on its legs, a small triangle head with two big round glossy dark eyes (each with one white highlight), two
short antennae, and two big folded front arms like scythes with a row of small blunt teeth, held up in front of its
chest. It stands tall on four thin back legs. It is a real bug drawn as a cute game creature: proud, calm and
very precise, like a little fencing master, a little fussy, never scary. It is NOT evil or corrupted: no red glow,
no purple threads, no mouth line, no angry eyebrows. Draw the scythe arms, the legs and the antennae THICK and bold
(at least 3 pixel blocks wide) — make the petal flaps big and simple.
Do NOT use green, grey or brown on the body. Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the mantis is about as tall as the raccoon in the reference, standing upright, arms folded.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing, scythe arms folded up in front of the chest   2. stepping forward (legs on one side forward)
3. stepping backward, body leaning back, arms still folded (a careful back-step)   4. both scythe arms raised high
and wide, body tall, about to strike   5. first slash: the FRONT scythe arm sweeps down and forward in a big arc
6. hurt (flinching back, arms pulled in, eyes squeezed shut)   7. second slash: the OTHER scythe arm sweeps down and
forward, the first arm already pulled back   8. knocked out: lying on its back, legs and arms curled up, eyes closed
(dazed, not dead)
```

## 2. 토리 — 1단계 생김새 여섯 안(새 대화, `ref_redo_style.png` 한 장)

### 2-1. 토리 (어치 — 산까치, 잊힌 정원의 주인. 정원 씨앗 삼천이백의 자리를 하나도 잊지 못해 떠나지 못한다. 까칠하고 꼼꼼하다. 악당이 아니다) → `sprites/jay_concepts.png`
```
Character design exploration for the BOSS of a region in a cute top-down pixel art action game: TORI, a EURASIAN
JAY who lives alone in an old, forgotten walled garden. Tori remembers the exact place of every one of the garden's
3,200 seeds and cannot forget a single one, so Tori never leaves. Tori is not a villain: prickly, precise, proud,
a little lonely, and in the end willing to share what it remembers.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Tori in a 3x2 grid, each standing in a 3/4 top-down view facing right, each about one
and a quarter times as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as a jay from its silhouette alone, even when shrunk to 30 pixels tall: a soft pinkish-buff
body, a raisable streaked crest on the head, a bold black "moustache" stripe from the beak down the cheek, a bright
patch of BLUE-and-BLACK barred feathers on the wing (make this patch big and clear — it is Tori's mark), a white
rump, a black tail, a short strong dark beak, round pale eyes with a dark pupil and a white highlight. Keep Tori
cute and round-bodied.
Give each design one keeper's thing: an acorn held in the beak, a tiny bundle of seed tags on a string around the
neck, a small blue feather tucked behind the crest like a pen, or one foot resting on a little pile of acorns.
Vary the six: round and fluffy / sleek and upright / crest raised high, scolding / an acorn in the beak / a string
of seed tags round the neck / one wing raised, pointing like a teacher.
Never draw green, grey or dark brown as the main color (the ground is green grass, grey stone walls and dark soil).
```

### 고른 안(Claude 정함 2026-12-15 — 0331, 게임 크기 시안으로)
여섯 안을 키 32px로 줄여 풀빛·돌담 회색·흙 바탕에 나란히 놓고 골랐다.
| | 고른 것 | 까닭 | 바꾸려면 |
|---|---|---|---|
| 토리 | **① 왼쪽 위 — 둥근 몸 + 볏 뒤에 꽂은 푸른 깃 하나** | 32px에서 둥근 담황색 몸이 풀·돌·흙 어느 바닥에서도 떠오르고, 날개의 푸른 띠와 볏 뒤의 푸른 깃이 같은 빛이라 "토리의 표"가 두 번 읽힌다. 깃이 펜처럼 꽂혀 있어 "자리를 다 적어 두는 새"가 그대로 보이고, 그 깃이 주인의 것(장신구 "어치의 푸른 깃")이 된다. ②도 깃을 꽂았지만 날씬한 몸이 32px에서 다리·꼬리만 길어 보였고, 도토리를 문 안(④)·꼬리표 목걸이 안(⑤)은 작게 줄면 얼굴 곁 얼룩이 됐고, 볏을 세운 안(③)은 꾸짖는 얼굴이 처음부터 너무 세다(토리는 악당이 아니다 — 까칠함은 몸짓으로) | 아래 프롬프트의 첫 첨부를 다른 안으로(`jay_concepts.png`에서 잘라 `ref/ref_jay_pick.png`) |

## 3. 2단계 시트(고른 안으로)
까치 내외(`ch2-canopy-prompts.md` 3-5~3-8)와 같은 꼴. 열두 몸짓을 두 장(3×2씩)에 나눈다 — 황새·다루처럼 "같은 새·같은 블록"으로 둘째 장을
받아 한 배율로 줄인다(`mobs_ai.py`의 `below`). 게임 칸 40(키 약 32px — 포포보다 조금 크다). 주인 싸움의 수는 `docs/chapter-2/regions.md`
"주인 — 어치 토리"(낮게 스치기 · 도토리 떨구기 · 덩굴 일으키기 · 가림막 젖히기).

### 3-1. 토리 시트 ① → `sprites/jay_v1.png`
새 대화. 첨부: ① `sprites/ref/ref_jay_pick.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the jay in the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of the second
attached image (chunky pixels, dark plum outline, soft 3-4 tone shading, light from the top-left). The second image
is only a style reference: do not draw those animals. Draw only this one jay.
Keep Tori's design exactly as in the first image: a round, plump pinkish-buff body, a streaked cream-and-black crest
on the head, a bold black "moustache" stripe from the beak down the cheek, a big patch of bright BLUE-and-BLACK barred
feathers on the wing, a white rump, a black tail, a short strong dark beak, round pale eyes with a dark pupil and a
white highlight, and ONE small blue feather tucked behind the crest like a pen. Draw the blue wing patch BIG and the
tucked feather and the moustache stripe THICK (at least 3 pixel blocks) so they stay clear when the game shrinks the
sheet. Tori is a boss but not a villain: prickly, precise and proud, never red glowing eyes, purple threads, angry
eyebrows or anything scary. Dark plum outline (#2B1D2A) of one color around the whole silhouette. Never green, grey
or dark brown as the main color.

3 columns x 2 rows, six frames evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no ground, no branch, no effects, no motion lines. Every frame the same jay size and the same pixel block
size, side view facing RIGHT.
Row 1: (1) standing, crest half raised; (2) standing, breathing: body 1 pixel lower; (3) hopping forward, both feet
       off the ground.
Row 2: (1) taking off: wings raised high above the back, about to fly; (2) flying: wings swept down, body level;
       (3) low swoop: gliding fast and low, beak first, wings spread flat and straight out.
```

### 3-2. 토리 시트 ② → `sprites/jay_v1b.png`
새 대화. 첨부: ① 3-1에서 받은 `sprites/jay_v1.png` ② `sprites/ref/ref_jay_pick.png`.
```
Using the first attached sprite sheet (the SAME jay, the same size, the same pixel block size, the same colors and
outline, the same layout of 3 columns x 2 rows), draw six NEW frames of the same jay. The second image is the jay's
design: keep the round pinkish-buff body, the streaked crest, the black moustache stripe, the big blue-and-black wing
patch, the black tail and the small blue feather tucked behind the crest exactly the same. Never scary.

3 columns x 2 rows, six frames evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no ground, no branch, no effects, no motion lines, side view facing RIGHT.
Row 1: (1) dropping an acorn: flying, wings spread, one shiny golden acorn just let go below its feet;
       (2) pulling a cord: standing, leaning back hard, a short bright straw-yellow cord held in the beak and pulled
       tight toward the left edge (draw the cord THICK, at least 2 pixel blocks); (3) tumbling: rolled over on the
       ground on its back after a missed swoop, wings out, feet in the air, dizzy (not hurt).
Row 2: (1) hurt: flinching back, feathers ruffled, eyes squeezed shut; (2) perched: crouched low and fluffed up,
       feet gripping as if on a branch (do not draw the branch), eyes half closed, resting; (3) calling the places:
       standing tall, crest raised, beak wide open mid-word, one wing stretched out pointing far to the right like
       a teacher.
```

### 3-3. 토리 캐릭터 시트 → `sheets/jay.png`
새 대화. 첨부: ① `sprites/ref/ref_jay_pick.png` ② `sheets/popo.png`(그림체만). 일러스트 6(`garden_handover`)의 첨부가 된다.
```
Create a character reference sheet for a cozy pixel-art game: the jay from the first attached image, shown from the
front, from a three-quarter view and from the side, three figures in one row on a plain light background (#E8E0D0),
full body, same proportions and colors as the first image. Tori: a round, plump Eurasian jay with a pinkish-buff
body, a streaked cream-and-black crest, a bold black moustache stripe, a big bright blue-and-black barred patch on
the wing, a white rump, a black tail, a short dark beak, round pale eyes, and one small blue feather tucked behind
the crest like a pen. Tori lives alone in an old forgotten walled garden and remembers the place of every one of its
3,200 seeds: prickly, precise and proud, a little lonely, never a villain. Use the second attached image only as a
style reference for line, palette and pixel density: clean dark plum outline, feathers drawn as a few big soft shapes
with 3-4 flat shades (no noisy texture), a clean face. Take the jay's design only from the first image. Never green,
grey or dark brown as the main color. A clean, wordless image with no title, labels or color swatches.
Aspect ratio 16:9.
```

### 3-4. 토리 초상화 넷 → `sheets/jay_portraits_v1.png`
새 대화. 첨부: ① 3-3에서 받은 `sheets/jay.png` 하나만. 받으면 `ai_portraits.py`의 다음 칸 넷(`jay_<표정>.png` — 보통·뿌듯·지침·고집).
```
Using the attached character sheet of the jay, create a 2x2 grid of four dialogue portraits of Tori for the same
game. The four panels are squares of the same size, each with the same head-and-shoulders framing, centered, facing
slightly to the right, with the beak, the crest and the tucked blue feather fully inside the panel, on the same plain
flat light background (#E8E0D0). The four panels are identical except for the face and the crest.
Top left: precise and matter-of-fact, crest half raised, beak closed, looking straight on, as if correcting someone.
Top right: quietly proud, chin up, eyes softly closed in a small smug smile, crest raised.
Bottom left: weary, crest flat, eyes half closed and tired, beak slightly open in a sigh.
Bottom right: stubborn, crest fully raised, eyes narrowed, beak firmly shut, leaning forward a little.
Exactly four panels and exactly one jay in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, colors and pixel style exactly the same as the
sheet. Never scary. Aspect ratio 1:1.
```

## 4. 정원의 것 — 네 장(수관 4와 같은 틀)
크기끼리 나눈다. 넷 다 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
풀밭과 흙 두둑 위에 놓이는 것은 **초록 풀·회색 돌·짙은 흙 위에서** 읽혀야 한다 — 밝은 꿀빛 나무·밝은 테라코타·크림빛 천으로, 짙은 갈색·초록을 큰 빛깔로 쓰지 않는다(덩굴만은 초록이 제 빛 — 대신 밝은 연두와 노란 꽃눈으로).

| 받는 것 | 받은 원본 이름 | 쓰는 곳 |
|---|---|---|
| 4-1 정원의 큰 것 다섯 | `sprites/garden_big_v1.png` | 가림막(펴짐·걷힘 — 볕과 자람의 손잡이)·씨앗 항아리 줄(씨앗 굴)·문 덩굴(돌담 틈)·울리지 않는 방울과 긁힌 돌(G-6) |
| 4-2 참나무 | `sprites/garden_oak_v1.png` | 정원 한가운데 `O`(3×3 글자 = 12×12칸). 감은 덩굴 한 겹 띠(뜰 하나 끝날 때마다 한 겹씩 걷힌다) → `garden_oak.png` 64칸(0418 — 원본 해상도대로 키 56, 지도의 밑동을 그림에 맞춰 줄였다. 고리는 겹쳐 셋) |
| 4-3 덩굴 여덟 | `sprites/garden_vine_v1.png` | 덩굴씨 → 자라는 덩굴 → 길이 된 덩굴 · 벽이 된 덩굴 · 시든 덩굴 · 덩굴 덫(섬·누움) · 심는 자리 |
| 4-4 정원의 작은 것 여덟 | `sprites/garden_small_v1.png` | 씨앗 꼬리표 셋(언덕·물가·수관) · 심을 씨앗 셋(띠풀 씨·부들 솜·덩굴 꼬투리) · 어치의 도토리(선물) · 어치의 푸른 깃(장신구 → `charms.png`) | → `garden_small.png` 16칸(0417 — 꼬리표·씨앗을 `trail`에)

### 4-1. 정원의 큰 것 다섯 → `sprites/garden_big_v1.png`
```
Draw five new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 and 2 are two moles wide and two moles tall, 3 is three moles wide and
one and a half moles tall, 4 is two moles wide and two moles tall, 5 is two moles wide and one mole tall.
Do NOT use blue, pink or purple in any of the objects. These objects sit on green grass, grey stone and dark soil, so
use LIGHT honey-colored wood, pale cream cloth, warm terracotta clay and pale gold straw, never dark brown or green as
the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no grass around them, no characters. Seen from the same top-down three-quarter view as the reference.
1. Sun screen, OPEN: two thick pale wooden poles standing upright with a crossbar on top, and a wide woven cream reed
   mat hanging down from the crossbar between them like a curtain, old and a little frayed at the bottom edge, tied
   to the crossbar with bright NEW straw-yellow cord.
2. Sun screen, ROLLED UP: the SAME two poles and crossbar, but the cream reed mat is rolled up into a thick roll
   tied tight under the crossbar with the same bright new straw-yellow cord, so the space between the poles is empty.
3. Row of seed jars: three round terracotta clay jars of slightly different sizes standing in a row, each with a
   round wooden lid and a small flat wooden tag hanging from a string around its neck.
4. Vine gate: a short section of grey stone wall with a gap in the middle, and the gap completely filled with a thick
   tangled mat of twisting light-green vines with a few small yellow buds, like a living door.
5. Silent bell and scratched stone: a small old greenish-bronze bell lying tipped on its side, half sunk in the
   ground, its cord long gone; and beside it a flat pale grey stone with a few deep scratched lines on its face
   (simple straight scratches, not letters).
```

### 4-2. 참나무와 감은 덩굴 → `sprites/garden_oak_v1.png`
```
Draw two new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, a thick clear silhouette, NO thin lines, NO tiny details.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image. Two objects side by side, well separated,
no text, no shadows, no glow. Every object must be a COMPLETE closed shape with the dark outline all the way around
it. Nothing may touch or be cut off by the image edge. Draw ONLY the objects: no ground, no characters.
Seen from the same top-down three-quarter view as the reference.
1. An old OAK TREE in the middle of a garden: a very thick, short, gnarled trunk with big roots spreading out on the
   ground at its foot, and a wide round crown of oak leaves seen a little from above. One thick low branch reaches out
   to the right, flat on top, where a bird could sit. Warm grey-brown bark with pale highlights, the crown in deep and
   soft greens with golden autumn edges. The tree is about twelve moles wide and twelve moles tall.
2. A band of vines to wrap around that trunk: one thick ring of twisted light-green vines with a few small yellow
   buds, drawn as a wide flat band, as wide as the trunk, as if wrapped around it, about two moles tall.
```

### 4-3. 덩굴 여덟 → `sprites/garden_vine_v1.png`
```
Draw eight new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action
game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These are ground tiles of a magic garden where vines grow in the sun and wither in the shade, so they must read at a
glance even when tiny: keep them SIMPLE and BOLD, at most 4 colors each, thick clear shapes, NO thin lines.
Every object fits in a square about one mole wide, except 4, which is one mole wide and one and a half moles tall.
Vines are bright LIGHT-GREEN with small YELLOW buds (much brighter than grass). Background: solid pure MAGENTA
(#FF00FF). 4 columns x 2 rows, eight objects well separated, no text, no shadows, no glow, no ground under them.
Every object must be a COMPLETE closed shape with the dark outline all the way around it.
Seen from the same top-down three-quarter view as the reference.
1. Vine seed: a small round dark seed pod sitting in a little pit of dug soil, one tiny green tip peeking out.
2. Growing vine: the same pod opened, with two short curling light-green shoots reaching up.
3. Vine path: a flat square mat of tightly woven light-green vines lying on the ground, like a little bridge you can
   walk on, seen from above.
4. Vine wall: a tall thick tangle of light-green vines standing up like a small hedge, too thick to walk through.
5. Withered vine: the same vines dried out to pale straw-gold and lying flat in a loose heap.
6. Vine trap, standing: one thick light-green vine rising and curling over at the top like a hook, with two small
   leaf hands ready to grab, a yellow bud at the tip.
7. Vine trap, lying down: the same vine lying flat and curled up on the ground, asleep, its bud closed.
8. Planting spot: a small round patch of soft dark dug soil with a ring of pale small stones around it, empty.
```

### 4-4. 정원의 작은 것 여덟 → `sprites/garden_small_v1.png`
```
Draw eight new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action
game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown VERY SMALL in the game, as treasures lying on the ground, so keep them SIMPLE and BOLD: big
chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details,
NO texture. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: every object is half a mole wide.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
4 columns x 2 rows, eight objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no characters.
1. Seed tag with a GRASS mark: a small flat light wooden tag with a short loop of string, carved with three tall
   blades of grass side by side.
2. Seed tag with a WATER mark: the same tag, carved with two wavy lines.
3. Seed tag with a TREE mark: the same tag, carved with three short straight lines and one round drop below them.
4. Grass seed head: one fluffy pale-gold head of wild grass seeds on a short thick stem.
5. Cattail fluff: one short brown cattail head bursting into a puff of cream fluff on one side.
6. Vine seed pod: one plump light-green bean-like pod, curled a little, with a yellow tip.
7. Jay's acorn: one shiny round acorn with a neat little cap, polished and warm golden, with one bright highlight.
8. Jay's blue feather: one short wide jay wing feather striped in bright BLUE, black and white bands (the only blue
   object on this sheet).
```

### 4-5. 씨앗 굴 어귀 → `sprites/garden_cellar_v1.png` (0419에서 더함)
```
Draw ONE new game object in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep it SIMPLE and BOLD: big chunky shapes, at most 5 colors, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Size compared to the mole in the reference: two moles wide and one and a half moles tall.
This object sits on green grass, so use pale grey stone, warm light soil and pale gold straw, never dark brown or
green as the main color. Do NOT use blue, pink or purple.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
No text, no shadows, no glow, no sparkles. The object must be a COMPLETE closed shape with the dark outline all the
way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the object. No grass around it, no characters. Seen from the same top-down three-quarter view.
Seed cellar entrance: a low rounded mound of light soil with a dark round doorway in its front face, the doorway
framed by three chunky pale grey stones (two side stones and one lintel stone on top), a few dry pale-gold vine
strands hanging over the lintel, and one small flat wooden tag on a string hanging from the lintel.
```

## 5. 일러스트 `garden_buried` — 풀에 묻힌 돌담(G-1) → `illust/garden_buried.png`
받으면 `illust.rs`에 한 줄 + `cutscene/garden.rs`의 G-1 첫머리를 `Step::Illust`로(그 전엔 월드 안 카메라).
게임 640×360. 장면 글은 `docs/chapter-2/script.md` G-1(숲 속. 언덕의 풀, 물가의 부들, 수관의 덩굴이 한자리에 뒤섞여 자란다. 풀에 묻힌 돌담). 사람은 넣지 않는다 — 대화는 그림 위에서 한다. 새 대화, 첨부 없음.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: deep in the forest, the friends find an old walled garden that everyone has forgotten. The mood is hushed, green and gently mysterious, like finding a secret, never scary.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Soft light comes from the upper left. A warm, muted, earthy limited palette of moss greens, soft rust-red, pale gold and stone grey.
Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm and simple, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene. There are no characters in this image.
Scene: A quiet forest clearing in soft late-morning light. Across the middle of the picture runs a low, old wall of rounded grey stones, half buried in tall plants, curving away to the right as if it encloses a large round garden. The plants growing over and in front of the wall are clearly a MIX of three different places: tall golden hill grass with feathery seed heads, dark brown cattails with cream fluff from a riverbank, and bright light-green climbing vines with small yellow buds that crawl over the stones. Above the wall, inside the garden, the rounded crown of one big old oak tree rises in the distance, its edges touched with gold. In front of the wall, at its foot, there are three small round patches of dark dug soil in a row, empty, as if waiting for something to be planted. A few seeds drift in the air. The bottom third is plain soft grass and a little path, simple, because a text box covers it. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```

## 6. 일러스트 `garden_handover` — 자리를 부르는 어치와 받아 적는 라미(G-5) → `illust/garden_handover.png`
**토리 캐릭터 시트(3)를 받은 뒤에.** 첨부: ① `sheets/jay.png`(토리) ② `sheets/rami.png`(라미) — 생김새만.
장면 글: 【새는 불렀고, 들쥐는 적었다. 해가 기울 때까지.】 받으면 `cutscene/garden.rs` G-5의 내레이션 자리 `Step::Illust`로.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: in a forgotten walled garden, a jay who remembers the place of every seed finally shares what it remembers, and a young field mouse writes it all down on a map. The mood is warm, busy and tender, a long golden afternoon of work, never scary; there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of moss greens, soft rust-red, pale gold and stone grey. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces and important things sit in the upper two-thirds; the bottom third is calm, simple ground, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene.
Tori: the jay in the first attached reference (match the design only; draw Tori as part of the full illustration, not as a sprite). Rami: the young field mouse in the second attached reference (match the design only).
Scene: Under a big old oak tree in an overgrown garden, in warm golden late-afternoon light. Tori sits on a low, thick branch of the oak on the upper right, crest raised, beak open, one wing stretched out pointing far away, calling out the places of the seeds one after another, very precise and a little impatient. Below on the left, Rami sits on a root with a big wooden map board on the knees, writing as fast as possible with a little pencil, tongue out in concentration, a few finished sheets of paper scattered around. On the map board, many thin lines spread out from one point like the roots of a plant. Long golden light falls through the leaves; a few seeds and leaves float in the air. Tori and Rami sit in the upper two-thirds; the bottom third is plain grass and oak roots, calm and simple, because a text box covers it. There are no other animals in this image. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```
- 라미가 그림을 그리는 것처럼(붓) 나오면: `… Rami is WRITING with a small pencil, quickly, not painting.`
- 토리가 화난 것처럼 나오면: `… Tori is not angry: proud and busy, beak open mid-word, eyes bright.`
