# 2장 다섯째 지역(바람 너머) 그림 프롬프트

잊힌 정원과 같은 길(0379 "그림은 만들기 시작할 때 목록과 프롬프트를"). 누가 무엇인지는 `docs/chapter-2/regions.md` 5 "바람 너머"(적 표·주인 표·고르는 일)와 `docs/chapter-2.md` "사람"(조청 할배). 장면 글은 `docs/chapter-2/script.md` B-1~B-8, 맺음은 E-1·E-2.
쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 바람 너머는 **짧은 고산 풀(초록)·회색 바위·옅은 회청색 안개 골짜기**다(지금 굽기 — 0431). 초록·회색·옅은 회청을 몸의 큰 빛깔로 쓰지 않는다 — 거미들은 꿀빛 호박색과 크림(줄은 밝은 크림 — 줄과 같은 빛이라 "줄을 치는 것"이 한눈에), 여행자 셋은 저마다 따뜻한 빛(살구·적갈색·밀빛).
**지켜야 할 것**(`regions.md` 5 "하지 않는 것"): 거미는 무섭게 그리지 않는다 — 털이 보송한 둥근 몸, 큰 눈, 다리는 굵고 짧게. 조청 할배는 악당이 아니다(줄을 끊거나 쓰러뜨리지 않는다 — 넘겨받는다). 고개 너머의 들은 멀리 연기 하나까지만.

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받을 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 둘 시트(4×2씩): 새끼 거미 · 줄지기 거미 | `sprites/ref/ref_redo_style.png` | `sprites/spiderling_v1.png`·`ropekeeper_v1.png` — **받아 붙임(2026-12-23)** | `mobs_ai.py` `MOBS` 한 줄씩(둘 다 24칸 — 새끼 거미는 몸 8px: 6·7px로는 다리가 뭉개졌다, 줄지기 15px) → `spiderling.png`·`ropekeeper.png`. 아홉째 칸: 새끼 거미 = 실에 매달려 내려옴, 줄지기 = 제 줄에 감김 |
| 2 | 조청 할배(파수자, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/warden_concepts.png` — **받음(2026-12-23), ③으로 정함** | 실제 크기 시안 → 고르기(0331로 Claude가 정하고 보고) → `sprites/ref/ref_warden_pick.png` |
| 3 | 고른 안으로 시트 둘 · 캐릭터 시트 · 초상화 넷 | 고른 안 | `sprites/warden_v1.png`·`warden_v1b.png`·`sheets/warden.png`·`sheets/warden_portraits_v1.png` — **받아 붙임(2026-12-23, 0485)** | `mobs_ai.py` `warden` → `warden.png` 56칸 열둘(원본이 왼쪽을 봐서 칸마다 뒤집는다) · `split_portraits.py` → `ai_portraits.py` 칸 73~76 — 프롬프트는 이 문서 3장 |
| 4 | 줄에 걸린 여행자 셋(한 장, 3×3) | `sprites/ref/ref_redo_style.png` | `sprites/travelers_v1.png` — **받아 붙임(2026-12-23)**, 같은 날 매달린 줄·앉은 줄의 짐을 뺀 판으로 바꿈(0485) | `beyond_ai.py` → `beyond.png`(32칸 아홉: 여행자마다 매달림·섬·앉음 — 걷지 않는 사람이라 이웃 표 대신 물건 시트로). 줄에 걸린 동안은 매달린 칸, 풀리면 앉은 칸, 짐을 돌려받으면(0470) 선 칸 |
| 5 | 바람 너머의 것 — 큰 것 다섯 · 작은 것 여덟 | `sprites/ref/ref_hub_style.png` | `sprites/beyond_big_v1.png`·`beyond_small_v1.png` — **받아 붙임(2026-12-23, 0486)** | `beyond_ai.py` `THINGS` → `beyond.png` 칸 9~16(말뚝 둘 · 줄에 걸린 것 더미 · 바람막이 돌 · 매듭 끈 · 여행자 짐 셋). 줄다리 한끝·씨앗 셋·푸른 깃은 쓰지 않았다(왜는 0486) |
| 6 | 일러스트 `beyond_caught` — 줄에 걸린 것들(B-2) | 없음(사람 없는 풍경) | `illust/beyond_caught.png` — **받아 붙임(2026-12-23, 0486)** | `ai_illust.py` → `Illust::BeyondCaught`, B-2의 첫 해설 한 줄이 그림 위에서 |
| 7 | 일러스트 `beyond_bridge` — 줄다리 위의 황새(B-8) | `sprites/ref/ref_dudu.png` · `sprites/ref/ref_bridge_game.png` | `illust/beyond_bridge.png` — **받음(2026-12-17)** | 같음 — `cutscene/beyond.rs bridge_end`의 `Illust::BeyondBridge`(0444) |
| 8 | 일러스트 `beyond_map` — 다 자란 지도(E-2 끝) | 없음 | `illust/beyond_map.png` | 같음 — 걷는 지도 그림(`render/atlas/paper.rs`)을 찍어 첨부로 줄 수 있다 |
| 9 | 일러스트 `ending_lanterns` — 등불이 켜지는 마을(맺음 둘째 답) | 마을 집 · 큰 나무(6-4) | `illust/ending_lanterns.png` — **받아 붙임(2026-12-25, 0490)** | `ai_illust.py` → `Illust::EndingLanterns`, 맺음 둘째 답의 끝줄이 그림 위에서 |
| 10 | 일러스트 `ending_first_line` — 빈 종이의 첫 선(맺음 셋째 답) | 포포 · Naïl 캐릭터 시트(6-5) | `illust/ending_first_line.png` — **받아 붙임(2026-12-25, 0490)** | `ai_illust.py` → `Illust::EndingFirstLine`, 맺음 셋째 답의 끝줄이 그림 위에서(목도리·불꽃 색은 `FOCUS`로 지킨다) |
| — | 모모 · 콩이 · 수수 · 도토 · 라미 · 미루 · 까치 내외 · 포포 | 없음 — 지금 시트를 쓴다 | | |

타일(고갯바위·줄·말뚝·안개 골짜기)은 코드로 먼저 짰다(0431 — `terrain.rs air_px_ridge`, `render/ridge.rs`). 모자라면 그때 목록을 낸다.
곡 둘(고개 · 맺음)은 CC0에서 Claude가 고른다(`make_audio.py`).

## 1. 잡몹 둘(새 대화마다 `ref_redo_style.png` 한 장)

게임 크기(외곽선까지 키, 오른쪽을 본 옆모습): 새끼 거미 약 7px · 줄지기 거미 약 16px.
칸은 1장 잡몹(0221)과 같은 뜻(1 서기 · 2·3 움직임 · 4 겨눔 · 5 침 · 6 다침 · 7 그 벌레만의 것 · 8 주저앉음). 4열 × 2줄.

### 1-1. 새끼 거미 (체력 1 · 줄을 타고 위에서 내려온다 · 털기 — 지키는 것을 노린다) → `sprites/spiderling_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a tiny, round, fluffy BABY SPIDER, almost just a fuzzy ball: a soft round body of warm HONEY-AMBER fuzz
with a paler cream belly, two big round glossy black eyes in front (each with one white highlight) and two tiny
dots of eyes above them, and eight very short stubby legs (only four show from the side). A thin bright CREAM
thread trails up from its back. It is a real bug drawn as a cute game creature: a busy little baby, cheeky and
excitable, never scary. It is NOT evil or corrupted: no red glow, no purple threads, no fangs, no mouth line.
Draw the legs THICK and short (at least 3 pixel blocks wide).
Do NOT use green, grey or pale blue on the body (the game's ground is short mountain grass, grey rock and pale misty
blue-grey valley). Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the baby spider is about one quarter as tall as the raccoon in the reference.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing, legs tucked   2. scurrying (legs on one side forward)   3. scurrying (legs on the other side forward)
4. crouched low, bottom up, about to hop   5. hopping forward, legs spread   6. hurt (eyes squeezed shut, fuzz
puffed out)   7. hanging upside down from its cream thread, legs waving (dropping down from above)
8. knocked out: flopped on its back, legs curled up, eyes closed (dazed, not dead)
```

### 1-2. 줄지기 거미 (체력 5 · 줄을 쏘아 3초 묶는다 — 곧은 띠, 받아치면 줄이 되감겨 제가 묶인다) → `sprites/ropekeeper_v1.png`
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a ROPE-KEEPER SPIDER, a sturdy round spider like a little dockhand: a plump round abdomen of warm
HONEY-AMBER fuzz with three paler CREAM stripes across it, a smaller round head with two big round glossy black eyes
(each with one white highlight) and two small dot eyes above them, eight short thick legs, and a neat coil of bright
CREAM rope slung across its body like a sailor's coil. It is a real bug drawn as a cute game creature: serious,
dutiful and a bit grumpy, like a gatekeeper on duty, never scary. It is NOT evil or corrupted: no red glow, no purple
threads, no fangs, no mouth line, no angry eyebrows. Draw the legs and the rope THICK (at least 3 pixel blocks wide).
Do NOT use green, grey or pale blue on the body. Dark plum outline (#2B1D2A) of one color around the whole silhouette.

Size: the spider is about half as tall as the raccoon in the reference and a little wider than tall.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
1. standing, rope coil on its back   2. walking (legs on one side forward)   3. walking (legs on the other side
forward)   4. reared back on its back legs, abdomen tipped forward under its body, aiming   5. shooting: a straight,
thick bright cream rope shoots out forward from the tip of its abdomen (draw only the first short piece of the rope)
6. hurt (eyes squeezed shut, legs pulled in)   7. tangled in its own rope: a cream rope wound around its body twice,
legs sticking out, eyes wide and surprised   8. knocked out: on its back, legs curled up, eyes closed (dazed, not dead)
```

## 2. 조청 할배 — 1단계 생김새 여섯 안(새 대화, `ref_redo_style.png` 한 장)

### 2-1. 조청 할배 (바람길의 파수자, 바람 너머의 주인 — 늙은 거미. 넘어간 것이 돌아오지 않는 것을 세다가, 마지막 남은 길을 줄로 막아 지킨다. 매듭 진 끈으로 센다. 악당이 아니다) → `sprites/warden_concepts.png`
```
Character design exploration for the BOSS of the last region in a cute top-down pixel art action game: GRANDPA
JOCHEONG, a very OLD SPIDER who guards the last mountain pass. For years he counted everyone who crossed the pass and
never came back, tying one knot for each on a long cord, and now he strings ropes across the pass so nobody can
leave. He is not a villain: stern, tired, careful, a grandfather who is afraid of losing one more, and in the end he
lets the friends turn his rope into a bridge.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Grandpa Jocheong in a 3x2 grid, each in a 3/4 top-down view facing right, each about
TWO times as tall as the raccoon in the reference (he is big and heavy). Solid magenta background (#FF00FF), no text,
no shadows.
Every design must read as a spider from its silhouette alone, even when shrunk to 64 pixels tall, and must look
gentle and old, never scary: a big round soft abdomen of deep warm AMBER, like grain syrup with a glossy sheen
(his name means "grain syrup"), shaggy pale cream "old man" fuzz around the face like eyebrows and a beard, two big
round tired eyes with heavy lids and a white highlight, eight thick legs, and in one front leg a long CREAM cord
covered in many small knots (his counting cord — make the knots big and clear).
Vary the six: sitting heavy on a coil of rope / standing tall on his back legs, cord raised / thick white eyebrows
hiding the eyes / a little round shell of spectacles / a shawl of old woven rope over the back / one leg resting
on a wooden stake like a cane.
Never draw green, grey or pale blue as the main color (the ground is short mountain grass, grey rock and a pale misty
valley). No fangs, no red eyes, no purple threads.
```

### 고른 안(Claude 정함 2026-12-23 — 0331, 게임 크기 시안으로)
받은 여섯 안(`sprites/warden_concepts.png`)을 키 40px로 줄여 바람 고개 화면(풀 섬·안개 골짜기·줄다리) 위에 나란히 놓고 골랐다.
| | 고른 것 | 까닭 | 바꾸려면 |
|---|---|---|---|
| 조청 할배 | **③ 오른쪽 위 — 눈을 덮는 굵은 흰 눈썹, 앞다리에 매듭 끈** | 40px에서 남는 것은 큰 덩어리뿐이다: 조청빛 둥근 배와 흰 얼굴 털. ③은 눈썹이 눈을 덮어 얼굴이 흰 덩어리 하나로 읽히고(늙음·지침이 눈이 없어도 보인다), 지금의 코드 대역(호박색 배 · 흰 눈썹, 0437)과 같은 모습이라 도감 글·장면과 어긋나지 않는다. 안경(④)·지팡이(⑥)·든 끈(②)은 줄이면 사라졌고, 줄 타래 위에 앉은 안(①)은 타래가 고개의 줄과 섞이고 걷는 싸움에 못 쓰며, 줄 숄(⑤)은 조청빛 배를 가려 이름의 빛이 없어졌다 | 아래 프롬프트의 첫 첨부를 다른 안으로(`warden_concepts.png`에서 잘라 `ref/ref_warden_pick.png`) |

## 3. 2단계 시트(고른 안으로)
토리(`ch2-garden-prompts.md` 3-1~3-4)와 같은 꼴 — 열두 몸짓을 두 장(3×2씩)에 나누고, 둘째 장은 첫 장을 붙여 "같은 거미·같은 블록"으로 받는다.
싸움의 수는 `regions.md` 5 "주인 — 바람길의 파수자"·`enemy/boss.rs warden_next`: 미는 바람(앞다리를 든다) · 줄 쏘기(띠) · 다리 구르기(원판) · 줄 끊기(한 다리를 뻗어 줄을 떤다) · 가장 굵은 줄을 꽁무니에서 뽑아 던지기(받아친다) · 물러나면 낮게 앉는다 · 풀린 뒤엔 다리 한끝에 앉아 끈을 센다.

### 3-1. 조청 할배 시트 ① → `sprites/warden_v1.png`
새 대화. 첨부: ① `sprites/ref/ref_warden_pick.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the old spider in the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of the
second attached image (BIG chunky pixels, dark plum outline, soft 3-4 tone shading, light from the top-left). The
second image is only a style reference: do not draw those animals. Draw only this one spider.
Keep Grandpa Jocheong's design exactly as in the first image: a very big, round, glossy abdomen of deep warm AMBER
(like grain syrup) with one soft highlight, a smaller head covered in shaggy pale CREAM fuzz, two THICK drooping
cream eyebrows that completely hide the eyes, a cream moustache and a short pointed beard, eight thick jointed
amber-brown legs, and a short CREAM cord with big round knots held in one front leg. Simplify the fur and the leg
joints into a few big flat shapes: use pixel blocks as large as in the second image, no fine texture. Draw the
eyebrows, the legs and the knots THICK (at least 3 pixel blocks) so they stay clear when the game shrinks the sheet.
He is a boss but not a villain: old, heavy, stern and tired, never scary. No fangs, no glowing eyes, no red,
no purple threads. Dark plum outline (#2B1D2A) of one color around the whole silhouette. Never green, grey or pale
blue as the main color.

3 columns x 2 rows, six frames evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no ground, no web, no effects, no motion lines. Every frame the same spider size and the same pixel
block size, the same three-quarter view facing RIGHT as the first image.
Row 1: (1) standing still, head low; (2) standing, breathing: abdomen 1 pixel lower; (3) walking: the legs on the
       near side stepping forward.
Row 2: (1) walking: the legs on the far side stepping forward; (2) rearing: the two front legs raised HIGH above
       the head, body tipped back, about to strike the ground; (3) stomp: the two front legs slammed down flat in
       front, body pressed low, abdomen bouncing up.
```

### 3-2. 조청 할배 시트 ② → `sprites/warden_v1b.png`
새 대화. 첨부: ① 3-1에서 받은 `sprites/warden_v1.png` ② `sprites/ref/ref_warden_pick.png`.
```
Using the first attached sprite sheet (the SAME old spider, the same size, the same pixel block size, the same
colors and outline, the same layout of 3 columns x 2 rows), draw six NEW frames of the same spider. The second image
is the spider's design: keep the big glossy amber abdomen, the shaggy cream head, the thick drooping eyebrows that
hide the eyes, the moustache and beard and the eight thick legs exactly the same. Never scary.

3 columns x 2 rows, six frames evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no ground, no web, no effects, no motion lines, the same three-quarter view facing RIGHT.
Row 1: (1) aiming: braced on all legs, the abdomen curled forward under the body so its tip points to the right;
       (2) shooting: the same pose, a straight THICK bright cream rope shooting out to the right from the tip of
       the abdomen (draw only the first short piece of the rope, at least 3 pixel blocks thick);
       (3) plucking: one front leg stretched far out to the right and hooked, as if pulling a tight rope (do not
       draw the rope), the other legs braced.
Row 2: (1) hurt: flinching back, eyebrows flying up so two small round surprised eyes show for once, legs pulled in;
       (2) worn out: sitting flat on the ground, legs splayed out loosely, head hanging, eyebrows drooping low
       (tired, not dead, not hurt); (3) at peace: sitting upright, holding the knotted cream cord up in two front
       legs and counting the knots, a small gentle smile under the moustache.
```

### 3-3. 조청 할배 캐릭터 시트 → `sheets/warden.png`
새 대화. 첨부: ① `sprites/ref/ref_warden_pick.png` ② `sheets/popo.png`(그림체만). 초상화(3-4)와 맺음 그림의 첨부가 된다.
```
Create a character reference sheet for a cozy pixel-art game: the old spider from the first attached image, shown
from the front, from a three-quarter view and from the side, three figures in one row on a plain light background
(#E8E0D0), full body, same proportions and colors as the first image. Grandpa Jocheong: a very old, big, heavy
spider with a round glossy abdomen of deep warm amber (like grain syrup), a head covered in shaggy pale cream fuzz,
two thick drooping cream eyebrows that hide the eyes, a cream moustache and a short pointed beard, eight thick
jointed amber-brown legs, and a cream cord with big round knots held in one front leg. For years he has guarded the
last mountain pass and tied one knot for everyone who crossed it and never came back: stern, tired and careful, a
grandfather who is afraid of losing one more, never a villain. Use the second attached image only as a style
reference for line, palette and pixel density: clean dark plum outline, fur drawn as a few big soft shapes with 3-4
flat shades (no noisy texture), a clean face. Take the spider's design only from the first image. No fangs, no red,
no purple. Never green, grey or pale blue as the main color. A clean, wordless image with no title, labels or color
swatches. Aspect ratio 16:9.
```

### 3-4. 조청 할배 초상화 넷 → `sheets/warden_portraits_v1.png`
새 대화. 첨부: ① 3-3에서 받은 `sheets/warden.png` 하나만. 받으면 `ai_portraits.py`의 다음 칸 넷(`warden_<표정>.png` — 엄함·지침·놀람·풀림).
```
Using the attached character sheet of the old spider, create a 2x2 grid of four dialogue portraits of Grandpa
Jocheong for the same game. The four panels are squares of the same size, each with the same head-and-shoulders
framing, centered, facing slightly to the right, with the whole shaggy head, the eyebrows and the beard fully inside
the panel and the top of the amber abdomen behind it, on the same plain flat light background (#E8E0D0). The four
panels are identical except for the face.
Top left: stern, eyebrows low and level hiding the eyes, moustache straight, as if saying "no one passes".
Top right: weary and sad, eyebrows drooping at the outer ends, head bowed a little, moustache sagging.
Bottom left: startled, eyebrows lifted high so two small round dark eyes show, moustache puffed.
Bottom right: at peace, eyebrows relaxed and lifted a little so the lower half of two gentle eyes shows, a small
smile under the moustache.
Exactly four panels and exactly one spider in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, colors and pixel style exactly the same as the
sheet. Never scary. Aspect ratio 1:1.
```

## 4. 줄에 걸린 여행자 셋 → `sprites/travelers_v1.png`
B-2 "넘어가려던 것뿐인데." 셋 다 다치지 않았다 — 창피하고 배고프다. 풀려난 뒤엔 야영 자리에 앉아 있다가 짐을 찾아 주면 저마다 가려던 곳을 말한다.
```
Draw three new small characters in EXACTLY the pixel art style of the attached sprites (a cute top-down action game:
chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The
attached sprites are only a STYLE reference: do not redraw those characters.

Three small travelers who tried to cross a windy mountain pass and got caught in a big spider's ropes. They are not
hurt, only embarrassed and hungry. Each is about two thirds as tall as the raccoon in the reference.
A) a young dormouse with big round ears, warm APRICOT fur and a small bundle tied on a stick over the shoulder.
B) a little hedgehog with soft RUST-RED spines, a cream face and a rolled blanket strapped on the back.
C) a young field vole with WHEAT-colored fur, a long scarf and a small woven backpack.
Do NOT use green, grey or pale blue as the main color.

3 columns (A, B, C) x 3 rows, one character per column, every frame the same size and the same pixel block size,
all in a 3/4 top-down view facing right.
Row 1: caught — wrapped loosely in a few loops of bright CREAM rope like a soft cocoon, hanging, only the head and
feet poking out, a sheepish face.
Row 2: freed — standing, stretching, rope loops lying at the feet.
Row 3: sitting by a campfire spot (no fire drawn), hugging the knees, relieved and smiling.
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects.
```

## 5. 바람 너머의 것 — 두 장(정원 4와 같은 틀)
두 장 다 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
풀·바위·안개 위에 놓이는 것은 **초록 풀·회색 바위·옅은 회청 안개 위에서** 읽혀야 한다 — 밝은 꿀빛 나무·크림빛 줄·따뜻한 테라코타로, 회색·초록을 큰 빛깔로 쓰지 않는다.

| 받는 것 | 받을 원본 이름 | 쓰는 곳 |
|---|---|---|
| 5-1 큰 것 다섯 | `sprites/beyond_big_v1.png` | 말뚝 셋의 자리(받은 줄을 거는 말뚝 — 빈 것·줄이 감긴 것) · 줄에 걸린 것 더미(씨앗·깃털·마른 잎) · 고개의 바람막이 돌 · 줄다리 한끝 |
| 5-2 작은 것 여덟 | `sprites/beyond_small_v1.png` | 매듭 끈(선물) · 여행자 짐 셋 · 줄에 걸린 씨앗 셋(조사) · 푸른 깃(정원에서 날아온 것 — 장신구 그림을 다시 쓴다면 빼도 된다) |

### 5-1. 바람 너머의 큰 것 다섯 → `sprites/beyond_big_v1.png`
```
Draw five new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: big chunky shapes, at most 5 colors each, one bright highlight, a thick clear silhouette,
NO thin lines, NO tiny details. Use very large pixel blocks and make EVERY part at least 3 blocks thick.
Sizes compared to the mole in the reference: 1 and 2 are one mole wide and one and a half moles tall, 3 is two moles
wide and one mole tall, 4 is two moles wide and one and a half moles tall, 5 is two moles wide and one mole tall.
These objects sit on short green grass and grey rock beside a pale blue-grey misty drop, so use LIGHT honey-colored
wood, bright cream rope and warm terracotta, never dark brown, grey or green as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no grass around them, no characters. Seen from the same top-down three-quarter view as the reference.
1. Empty stake: a thick honey-colored wooden stake driven into a small pile of pale stones, its top rounded and worn.
2. Tied stake: the SAME stake, with a thick bright cream rope wound around it three times and tied in a big neat knot,
   the rope's end leading off to the right.
3. Things caught on a rope: a short piece of taut cream rope with a little clump caught on it: two fluffy seeds, a
   small striped feather and a curled dry leaf.
4. Windbreak rock: a big rounded pale rock with a hollow on the sheltered side, a few tufts of short grass at its foot.
5. Rope bridge end: two short thick stakes side by side with three taut cream ropes running off to the right from
   them, woven together with short cross-ropes like a simple net bridge.
```

### 5-2. 바람 너머의 작은 것 여덟 → `sprites/beyond_small_v1.png`
```
Draw eight new small game items in EXACTLY the same pixel art style as the attached sprites (a cute top-down action
game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: each item fits in a square about half as tall as the mole in the reference, at most 4 colors
each, one bright highlight, NO thin lines. Make EVERY part at least 3 blocks thick.
Background: solid pure MAGENTA (#FF00FF). Two rows of four, well separated, no text, no shadows, no glow.
Every item must be a COMPLETE closed shape with the dark outline all the way around it.
1. Knot cord: a short coil of cream cord with four big round knots along it.
2. A small bundle tied on a stick (apricot cloth).
3. A rolled blanket with a strap (rust red).
4. A small woven backpack (wheat yellow).
5. A fluffy round thistle seed with a white puff.
6. A flat winged maple seed (pale gold).
7. A tiny round burr seed with little hooks (warm tan).
8. A small blue-and-black barred jay feather.
```

## 6. 일러스트 다섯
16:9 그대로, 둘레는 검게(0325). 꼭 보여야 하는 것은 가운데에, 아래 1/3은 대사 창이 덮으니 조용하게.

### 6-1. `beyond_caught` — 줄에 걸린 것들(B-2) → `illust/beyond_caught.png`
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game
about a baby mole and his neighbors. This scene is from chapter 2, near its end: high on a windy mountain slope the
friends find that the way over the pass is strung with ropes, and everything that tried to cross is caught in them.
The mood is strange, quiet and a little sad, but not frightening.

Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm and
simple, because a dialogue box covers it. A clean, wordless illustration that fills the frame edge to edge.

Scene: A steep grassy mountain slope with big grey rocks under a wide pale sky, strong wind bending the short grass.
Between the rocks, many taut bright cream ropes are strung across a gap, crossing each other like the lines of a
loom. Caught on the ropes, fluttering in the wind: fluffy seeds, small feathers, curled dry leaves — and in the
middle, three small soft cream cocoons of rope hanging side by side, each with a small round furry head and a pair of
feet poking out (a dormouse, a hedgehog, a vole — cute, sheepish, unhurt). Far below the ropes, a pale blue misty
valley. High up at the top of the slope, a dark notch of the pass against the sky. No large spider is visible.
Soft overcast afternoon light. Aspect ratio 16:9.
```

### 6-2. `beyond_bridge` — 줄다리 위의 황새(B-8) → `illust/beyond_bridge.png`
게임 640×360. 장면 글은 `docs/chapter-2/script.md` B-8("다리 끝에서 고개 너머가 보였다. 들이 있었고, 연기가 오르는 데가 있었다" — 큰 날개 그림자, 딱 한 번). 다리 위에 사람은 그리지 않는다(대사 창 위로 초상화가 나온다). **첨부 둘**: ① `sprites/ref/ref_dudu.png` — 두두 생김새만 ② `sprites/ref/ref_bridge_game.png` — 게임 속 줄다리(0440: 널빤지를 크림색 밧줄 난간 둘 사이에 엮은 다리, 짧은 말뚝) 모양만. 그림체는 언덕의 `stork_nest`와 같게.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This is the last big view of chapter 2: the friends have turned an old spider's ropes into a bridge across a windy mountain pass, and from its far end they see, for the first time, the land beyond. The mood is wide, calm and full of quiet hope; there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Outlines in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of browns, moss greens, pale blue-grey mist, dusky lavender and soft gold.
Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm and simple, because a dialogue box covers it. A clean, wordless illustration that fills the frame edge to edge.
The bridge: match the second attached image for its design only — a narrow bridge of short warm-brown wooden slats lashed side by side between two thick cream rope rails, tied at each end to short wooden stakes, sagging gently in the middle. No metal, no planks wider than a slat.
Dudu: a large white stork with black flight feathers at the wing tips, a long, thick red-orange beak, long red-orange legs tucked back in flight and a small dark gentle eye. Quiet and old-fashioned, never scary. Match the first attached image for the design only; draw Dudu as part of the full illustration, not as a sprite.
Scene: The bridge runs from the lower-left corner out across a deep gap filled with soft pale blue-grey mist, toward a small grassy rock on the right. Beyond the pass, a wide new land opens up far below in soft layers: green fields, a winding silver stream, a few round trees, and far away a single thin line of smoke rising from somewhere — a home no one in the story has seen yet. Nothing else of that land is clear. In the sky above the bridge, Dudu flies away toward that land, wings spread wide, seen from below and behind; its long soft shadow falls across the slats of the bridge. Late-afternoon gold light, long soft shadows, a few small clouds, short alpine grass bending a little in the wind at the near end. No characters on the bridge and no other animals. Aspect ratio 16:9.
```
- 다리가 밧줄 셋으로만 나오면: `… the bridge has a floor of short wooden slats between two cream rope rails, like the second attached image.`
- 고개 너머가 마을·성처럼 또렷하면: `… the land beyond is only soft far fields, a stream and ONE thin line of smoke; no buildings are visible.`
- 두두가 앞을 보고 나오면: `… Dudu is flying AWAY from the viewer toward the far land; we see its back and the undersides of its wings.`

### 6-3. `beyond_map` — 다 자란 지도(E-2 끝) → `illust/beyond_map.png`
**받아 붙임(2026-12-25, 0488)** — 맺음 첫째 답의 끝줄이 이 그림 위에서 나온다(`Illust::BeyondMap`). 프롬프트에 없던 나침반이 오른쪽 아래에 있었다 — 변환기가 지운다(사장 "나침반도 지워 줘", `ai_illust.py MEND`, 0489). 원본 파일은 받은 그대로.

걷는 지도를 다 그린 모습(모든 자리·모든 길·숨은 길 셋)을 찍어 첨부한다(`render/atlas/paper.rs`가 굽는 한 장 — 받기 전에 Claude가 찍어 둔다).
```
Purpose: the very last image of chapter 2 of "Naïl: Under the Roots", a cozy top-down pixel-art action game about a
baby mole and his neighbors. The camera pulls back from a hand-drawn map that the friends filled in together, place
by place. The mood is warm, finished, and quietly open-ended.

Redraw the attached hand-drawn game map as a full painted illustration in the same cozy pixel-art style: a sheet of
warm cream paper with soft watercolor patches, drawn by a raccoon with care — little drawings of a village with a
big tree on the left, a sunny hill, a stream and a pond, a giant tree village, a round walled garden, and on the far
right a mountain pass with a tiny rope bridge. Dotted and solid paths link them. Keep every place where the attached
map puts it. At the right edge, beyond the pass, the paper is still blank, and a tiny curl of wind (a few small
curved lines and one drifting flower seed) moves across that blank part. Seen from straight above, flat on a wooden
table, with a small ink pot and a feather pen at one corner. No text, no letters. Aspect ratio 16:9.
```

### 6-4. `ending_lanterns` — 등불이 켜지는 마을(맺음 둘째 답) → `illust/ending_lanterns.png`
새 대화. 첨부 둘을 차례로: ① 마을 집 그림(`illust/molehill.png` — 집 생김새만) ② 큰 나무 그림(832×832 — 나무 생김새만).
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This is one of the last images of chapter 2: after a long journey the friends decide to go home, and in the evening the lanterns of their little village light up one by one. The mood is warm, safe and quietly happy, like seeing your own window lit from far away.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Outlines in dark plum (#2B1D2A), about two pixels thick. A warm, muted limited palette: dusky lavender and deep blue evening shadows, moss greens, earthy browns, and small pools of soft gold lantern light.
Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm, simple dark grass, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene; all roots are clean, bare brown wood.
References: use the first attached image only for the look of the houses: small round grassy mound houses with round wooden doors, round windows and little stone chimneys. Use the second attached image only for the look of the great tree: a huge, thick, gnarled brown trunk with spreading roots, bare twisting branches and a few round clumps of fresh green leaves with tiny pink blossoms. Do not copy the thin young tree, the dirt pile or the mole from the first image.
Scene: Early evening, just after sunset, seen from a low grassy rise looking down at the village. The great tree stands left of the center, and five or six small mound houses nestle around its roots. Small round glass lanterns with tiny wooden roofs hang from curved wooden posts beside the houses and along a dirt path. The lanterns closest to the tree are already glowing soft gold, one in the middle is just beginning to glow, and the two farthest away are still dark, so it is clear that they are lighting up one after another. A few round windows glow too. A thin curl of smoke rises from a small campfire that has burned low. On the right, the dirt path leads out of the village to a simple wooden gate between two bushes, and there, small and far away, one little round-eared animal stands as a plain dark silhouette against the last pale light of the sky, one arm raised high, waving. Nobody else is visible. Two or three fireflies drift above the grass. Aspect ratio 16:9.
```

### 6-5. `ending_first_line` — 빈 종이의 첫 선(맺음 셋째 답) → `illust/ending_first_line.png`
새 대화. 첨부 둘을 차례로: ① 포포 캐릭터 시트(`sheets/popo.png`) ② Naïl 캐릭터 시트(`sheets/nail_v2.png`).
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This is one of the last images of chapter 2: the mole says they will go wherever his friend the raccoon wants to go, and the raccoon, shy and delighted, spreads out a blank sheet of paper and draws the very first line of a new map. The mood is intimate, hopeful and full of quiet excitement.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. A warm, muted, earthy limited palette of browns, moss greens, dusky lavender and soft gold. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces, paws and the paper sit in the upper two-thirds; the bottom third is calm, simple dark grass, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge, with no text and no letters anywhere. Do not copy the captions or the layout of the attached sheets.
There are no violet threads anywhere in this scene; all roots are clean, bare brown wood.
Popo: a raccoon with grey fur, a black eye mask, a white muzzle and round ears with white rims. Match the first attached character sheet of Popo. His small yellow pencil is in his paw now, not behind his ear.
Naïl: a tiny baby mole with no visible ears, a round, fluffy brown body, a big pink snout, large pink front paws with cream claws, small shiny lavender eyes with a white highlight, and a knitted red-orange scarf tied at the front. Match the second attached character sheet of Naïl. He is clearly smaller than Popo.
Scene: Evening at the foot of a huge old tree, seen from slightly above. Thick brown roots curve around a small grassy hollow like the back of a sofa. Popo kneels on the grass a little left of the center, leaning forward over one large sheet of cream paper spread flat on the ground, with small pebbles holding down two of its corners. He is smiling and concentrating, and the tip of his pencil has just drawn ONE short, slightly wobbly dark line near the middle of the paper. The rest of the paper is completely empty: no other lines, no drawings, no letters, no symbols, no compass. Naïl sits close beside him on the right, both big paws on his knees, leaning in to watch, eyes shining. A small round glass lantern on the grass behind the paper throws soft gold light on their faces and makes the empty paper the brightest thing in the picture. A tiny green sprout with two leaves grows beside the root. Behind them, the dim blue-lavender evening and a few fireflies. Aspect ratio 16:9.
```

## 7. 맺음: 선반 앞의 작은 것 여덟 → `sprites/ending_small_v1.png` (E-2c, 0447)
길머리 선반 앞 땅에 놓이는 것 — 지역마다 끝낸 고르는 일 하나에 하나(`lore::smalls_on_shelf`). **받아 붙임**(2026-12-17, 0450 — `tools/art/ending_small_ai.py` → `assets/art/ending_small.png`, 그 전엔 코드 대역 6×6).
새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만). **짧은 초록 풀 위에** 놓이니 초록을 큰 빛깔로 쓰지 않는다(싹·풀 다발은 밝은 연두 + 짙은 둘레).
게임 칸은 16칸 한 줄(줍는 것 `loot.png`와 같은 크기) — 받으면 변환기 표에 한 줄 더하고 `draw_shelf_small`이 칸을 고른다.
```
Draw eight new small game items in EXACTLY the same pixel art style as the attached sprites (a cute top-down action
game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

Keep them SIMPLE and BOLD: each item fits in a square about half as tall as the mole in the reference, at most 4 colors
each, one bright highlight, NO thin lines. Make EVERY part at least 3 blocks thick.
They lie on short green grass, so never use green as the main color of an item (items 6 and 7 use a very light
lime green with a dark outline).
Background: solid pure MAGENTA (#FF00FF). Two rows of four, well separated, no text, no shadows, no glow.
Every item must be a COMPLETE closed shape with the dark outline all the way around it.
1. A small loop of bright yellow string tied in a bow.
2. A single pink flower with a short stem, lying on its side.
3. Three loose orange-yellow petals in a little heap.
4. Two tiny brass bells tied together with a short red ribbon.
5. A short twisted piece of brown root.
6. An acorn cup holding a tiny light-lime sprout with two leaves.
7. A small bundle of seven different grass stems tied in the middle with cream string.
8. A smooth rounded blue-grey river pebble with one white shine.
```
| 칸 | 무엇 | 끝낸 일(지역 — 표에서 앞의 것 하나) |
|---|---|---|
| 1 | 라미의 노란 끈 | 언덕 — 샛길 셋 |
| 2 | 핀 꽃 한 송이 | 언덕 — 읽은 씨앗이 다 자람 |
| 3 | 꽃잎 | 언덕 — 호박벌 꽃 그늘 |
| 4 | 방울 짝 | 언덕 — 모모의 방울 |
| 5 | 뿌리 조각 | 언덕 — 풀뿌리 굴 |
| 6 | 깍정이에 든 싹 | 정원 — 토리의 씨앗(맡김) |
| 7 | 풀 다발 | 정원 — 생태 조사 일곱 |
| 8 | 조약돌 | 정원 — 숨은 물길 |
