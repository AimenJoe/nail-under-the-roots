# 2장 셋째 지역(수관 마을) 그림 프롬프트

◆4 설문(2026-12-10, 0379)의 답 "수관 마을 그림은 만들기 시작할 때 목록과 프롬프트를 대화로". 누가 무엇인지는 `docs/chapter-2/regions.md` "수관 마을"(적 표·주인 표·고르는 일)과 `docs/chapter-2.md` 4.3·"사람"(하미·마리와 모리). 장면 글은 `docs/chapter-2/script.md` C-1~C-8.
쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 수관 마을은 **나무껍질(따뜻한 밝은 갈색)·이끼(초록)·그 아래 아득한 숲(짙은 초록)**이다. 언덕은 초록을, 물가는 파랑·짙은 갈색을 피했다 — 여기서는 **갈색과 초록을 몸의 큰 빛깔로 쓰지 않는다.** 송충이는 노랑·주황, 하늘소는 윤나는 검정에 흰 점, 말벌은 노랑·검정 띠.

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받은 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 셋 시트(4×2씩): 송충이 · 말벌 · 하늘소 — **받아 넣음(2026-12-11, 0386)** | `sprites/ref/ref_redo_style.png` | `sprites/caterpillar_v1.png`·`wasp_v1.png`·`longhorn_v1.png` | `mobs_ai.py` `MOBS` 한 줄씩(송충이 24칸, 말벌·하늘소 32칸) |
| 2 | 하미(하늘다람쥐 바구니지기) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/hami_concepts.png` | 실제 크기 시안 → 고르기(0331로 Claude가 정하고 보고) |
| 2 | 마리와 모리(까치 내외, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/magpie_concepts.png` | 같음 |
| 3 | 고른 안으로 하미 시트·걷기 영상·캐릭터 시트·초상화 넷 · 까치 시트 둘·캐릭터 시트·초상화 넷 | 고른 안 | `sprites/hami_v1.png`·`hami_walk_v1.gif`·`sheets/hami.png`·`sheets/hami_portraits_v1.png` · `sprites/magpie_v1.png`·`magpie_v1b.png`·`sheets/magpies.png`·`sheets/magpie_portraits_v1.png` | 물가의 미루·다루와 같은 길 — 프롬프트는 고른 뒤 이 문서 3장에 |
| 4 | 수관의 것 세 장(큰 것 다섯 · 다리와 연결 자리 다섯 · 작은 것 다섯) | `sprites/ref/ref_hub_style.png` | `sprites/canopy_big_v1.png`·`canopy_rope_v1.png`·`canopy_small_v1.png` | 물가 `water_ai.py`와 같은 틀(`canopy_ai.py`) |
| 5 | 일러스트 `canopy_top` — 꼭대기에서 내려다본 숲과 둥근 터(C-7) | 없음(사람 없는 풍경) | `illust/canopy_top.png` — **받아 붙임(2026-12-23, 0484)** | `ai_illust.py` `AI_SCENES` · `cutscene/canopy.rs lift_top`의 `Illust::CanopyTop` |
| 6 | 윗마을 사람 넷(고치자 쪽 · 끊자 쪽 · 새 길 쪽 · 아이) 한 장 — 다투는 마을 C-2(0406) | `sprites/ref/ref_redo_style.png` · 하미 시트 `sprites/hami_v1.png`(같은 마을 사람으로) | `sprites/upper_folk_v1.png` | `neighbors_ai.py` 한 줄씩(32칸) → `render/canopy.rs draw_upper_at`의 코드 대역을 바꾼다 |
| 7 | 까치 잡동사니 넷(병뚜껑 · 쇠고리 · 굽은 철사 · 단추) 한 장 | `sprites/ref/ref_hub_style.png` | `sprites/magpie_junk_v1.png` — **받아 붙임(2026-12-25, 0490)** | `canopy_ai.py` → `canopy.png` 칸 14~17(`art::CANOPY_JUNK`) — 원본 한 점 = 게임 한 점 |
| 8 | 줄사다리 둘(내린 것 · 걷은 것) 한 장 | `sprites/ref/ref_hub_style.png` | `sprites/rope_ladder_v1.png` — **받아 붙임(2026-12-25, 0490)** | `canopy_ai.py ladder_pieces` → `canopy.png` 칸 18~21(위 끝 · 한 단 · 매듭 · 뭉치) — 한 단만 되풀이해 가로대가 고르다 |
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

### 받은 것(2026-12-11, ✦ 지움)
- 2-1 → `sprites/hami_concepts.png`, 2-2 → `sprites/magpie_concepts.png`: 여섯 안씩 왔다. 아래 "고른 안".
- 4-1 → `sprites/canopy_big_v1.png`: 다섯 다 프롬프트대로(집·넘어진 바구니와 줄 똬리·옛 승강대 틀·새 바구니·둥지). `canopy_ai.py`로 옮기는 것은 아직.
- 4-3 → `sprites/canopy_small_v1.png`: 다섯 다 프롬프트대로(쇠고리·병뚜껑·씨앗 꼬리표·방울·까치 고리). 씨앗 꼬리표는 밝은 갈색이라 나무껍질 위에서 읽히는지는 옮길 때 본다.
- 5 → `illust/canopy_top.png`: 언덕·물빛·둥근 터·구석의 둥지가 다 있다. 2026-12-23에 게임 그림으로 옮겨 C-7에 붙였다(0484).
- 3-1~3-4 하미 넷(같은 날, ✦ 지움): 시트 `sprites/hami_v1.png`(여섯 칸 다 프롬프트대로 — 놀람·활공에서 비막이 넓게 펴진다),
  걷기 영상 `sprites/hami_walk_v1.gif`(30칸, 제자리 걸음 — 첫 칸 그림 없이 만들었지만 시트와 같은 몸이다, 영상은 ✦가 남은 채 두고
  `walk_ai.CLIPS`의 상자로 피한다), 캐릭터 시트 `sheets/hami.png`, 초상화 넷 `sheets/hami_portraits_v1.png`.
  귀 끝 흰 털은 캐릭터 시트·초상화에만 작게 있고 게임 시트 크기에서는 안 보인다 — 어른 티는 말투로 충분해 다시 받지 않는다.
  초상화는 고친 그림(n 1.91)이라 메우기가 밧줄 끝 외곽선을 번지게 해서 `strip_logo.py` `BLEND_ONLY`에 넣었다(바탕에 옅은 별 자국이 남는다 — 초상화 바탕은 잘라 낸다).
  **게임에 옮김(2026-12-14)**: `neighbors_ai.py` `hami` → `assets/art/hami.png` 32칸(키 26 — 칸 0·1 서기·숨, 4·5 말하기, 6~9 걷기는 영상
  0·3·6·9칸 `walk_ai.CLIPS`, 10 한숨·11 놀람·12 활공 `art::frame::HAMI_*`), 초상화는 2×2를 넷으로 나눠 `hami_<표정>.png` → 칸 59~62
  (`Portrait::HAMI` — 보통·흐뭇함·한숨(걱정 자리)·놀람(결의 자리)). 밑동에서는 한숨 칸으로 선다. 코드 대역 `draw_hami_at`은 시트가 없을 때만.
- 3-5~3-8 마리·모리 넷(같은 날, ✦ 지움): 시트 `sprites/magpie_v1.png`(마리)·`magpie_v1b.png`(모리) 아홉 칸씩, 캐릭터 시트 `sheets/magpies.png`,
  초상화 넷 `sheets/magpie_portraits_v1.png`. 36px로 줄여도 쇠고리·병뚜껑으로 둘이 갈린다. 병뚜껑은 시트에서 밀짚빛 모자처럼 보이지만(초상화에서는 톱니 뚜껑) 표시로는 충분하다.
  아홉째 칸(다침)만 둘 다 왼쪽을 보고 와서, 명진 말대로 원본에서 그 칸만 좌우를 뒤집었다(2026-12-11). 이제 아홉 칸 다 오른쪽을 본다. 셋째 칸(깡충)은 발이 땅에 닿아 있어 걷기로 쓴다.
  초상화는 별이 둘이었다(제자리 하나 + 오른쪽 아래 끝에 하나 더). 제자리 것은 `strip_logo.py`로, 끝의 것은 칸 바탕(고른 빛)이라 바탕색으로 메웠다.
  **게임에 옮김(2026-12-14)**: `mobs_ai.py` `mari`·`mori` → `assets/art/mari.png`·`mori.png` 48칸(키 34, `art::MARI_ROW`·`MORI_ROW` —
  칸 0·1 서기·숨, 2 깡충(걷기), 4 겨누기, 5 내리꽂기, 6 다침, 7 주저앉음, 8 날갯바람 `frame::MAGPIE_GUST`, 9 물어 가기 `MAGPIE_CARRY`).
  검은 머리에 검은 눈이 묻혀서 원본의 눈 반짝(머리 위쪽의 작은 흰 점)을 찾아 게임 칸에 옮긴다(`mobs_ai.glint`). 모리 눈은 모자 챙 바로 밑 — 원본 그대로.
  초상화는 2×2를 넷으로 나눠 `mari_cheeky`·`mari_annoyed`·`mori_sly`·`mori_sulk` → 칸 63~68(`Portrait::MARI`·`MORI` — 보통·흐뭇함 = 첫 얼굴, 걱정 = 둘째 얼굴, 결의는 보통으로).
  아직 게임에 세우는 자리는 없다 — 꼭대기 싸움(까치 내외)을 지을 때 쓴다.
- 4-2 → `sprites/canopy_rope_v1.png`(같은 날, ✦ 지움): 다섯 다 프롬프트대로(가로 다리·세로 다리·말뚝 풀림·묶임·막힌 속길). 세로 다리는 사다리처럼 보인다. `canopy_ai.py`로 옮기는 것은 아직.
- **4-1·4-2 게임에 옮김(2026-12-14)**: `canopy_ai.py` → `assets/art/canopy.png` 48칸 열셋(`art::CANOPY_*`). 집은 가지 층 `H`(물가의 수달네 집 자리와 같은 문 칸 + 위 두 칸),
  넘어진 바구니는 밑동 `]`, 둥지는 가지 층에서 올려다보는 먼 둥지(`draw_far_nest` — 쇠고리 번쩍은 코드). 밧줄 다리는 길이가 지도마다 달라서
  한 장을 판자 자리에서 끝·가운데·끝 셋으로 잘라(줄인 그림의 판자 사이 틈을 세어) 이어진 `-` 한 줄마다 끝 둘 사이에 가운데를 되풀이한다(`draw_bridge_runs`,
  매듭이 양쪽 바닥에 6px 걸친다). 덩굴 마개는 부술 것이라 `props_ai.py`의 일곱째 칸 `Breakable::Vine`으로 — 지대가 바뀌어도 같은 약속(반짝·깬 자리 밑동)을 나눠 쓴다.
  옛 승강대 틀·새 바구니(T4 `lift`)·말뚝 둘(`knots`)은 시트에만 넣고 그 놀이를 만들 때 쓴다. 4-3 작은 것 다섯은 줍는 것·장신구라 그것을 만들 때 16칸(`quests_ai.py`·`charms_ai.py`)으로.
  코드 그림(다리·바구니·둥지·수달네 집)은 시트가 없을 때만.
- 1 잡몹 셋은 2026-12-11 챕터2 작업 중에 받았으나 레포에 올라가지 않았다 — 그 작업을 이어 할 때 다시 받는다.

### 고른 안(Claude 정함 2026-12-11 — 0331, 게임 크기 시안으로)
하미를 26px·까치 한 쌍을 36px로 줄여 나무껍질빛·이끼빛 바탕에 나란히 놓고 골랐다(시안은 대화로 보임).
| | 고른 것 | 까닭 | 바꾸려면 |
|---|---|---|---|
| 하미 | **① 작고 둥근 몸 + 둥근 모자 + 어깨에 멘 줄** | 26px에서 남색 모자 하나가 머리 윤곽을 만들어 나무껍질·이끼 어느 바닥에서도 떠오른다. 어깨 줄이 "바구니지기"를 말한다. 어른인 티는 ③의 귀 끝 흰 털을 빌려 2단계에서 더한다(③을 통째로 쓰지 않은 것은 흰 털이 작게 줄면 반짝이 효과처럼 보여서). ④의 갈대 조끼는 갈색이 몸을 덮어 나무껍질에 묻혔고, ⑥은 비막이 가장 잘 보이지만 소품이 없어 하미가 누구인지 안 읽혔다 | 아래 프롬프트의 첫 첨부를 다른 안으로(`hami_concepts.png`에서 잘라 `ref/ref_hami_pick.png`) |
| 마리와 모리 | **④ 쇠고리 목걸이(왼쪽) · 병뚜껑 모자(오른쪽)** | 36px에서도 둘이 한눈에 갈리는 표시가 가장 또렷하다(머리 위 병뚜껑, 목의 회색 고리). 표시가 이야기의 물건 그대로다 — 쇠고리는 둥지에 엮은 승강대 고리, 병뚜껑은 흥정 값(C-7 "병뚜껑 둘"). 고리를 감싸는 쪽이 마리("튼튼해서 주운 거야"), 병뚜껑 값을 부르는 쪽이 모리. ⑤도 갈리지만 이마의 흰 털이 작게 줄면 반짝이처럼 보였다 | 같음(`ref/ref_magpie_pick.png`) |

## 3. 2단계 시트(고른 안으로)
**프롬프트는 칸마다 통째로 복사해 붙인다** — 다른 칸을 고쳐 쓰라는 칸은 없다. 칸마다 새 대화, 첨부는 적힌 차례대로.

### 3-1. 하미 시트 → `sprites/hami_v1.png` — **받음(2026-12-11)**
게임 칸 32(키 약 26px). 새 대화. 첨부: ① `sprites/ref/ref_hami_pick.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the flying squirrel from the first attached image as a pixel art sprite sheet, in EXACTLY the pixel style of
the second attached image (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left).
The second image is only a style reference: do not draw those animals. Keep Hami's design exactly as in the first
image (pale silver-grey fur, snow-white belly, HUGE round dark eyes with a white highlight, the small round slate-blue
cap, the thick cream rope worn across the body from one shoulder, the wide flat fluffy tail). Add one thing: short
white tufts of fur at the tips of both ears, because Hami is an elder. Show the loose furry gliding membrane as a
soft wide flap of fur between the front and back paws at the sides. Draw the rope, the ear tufts and the tail THICK
(at least 2-3 pixel blocks), because the game shrinks the sheet a lot. Never brown or green as the main color.

2 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no branches, no effects. Every frame the same character size and the same pixel block size, facing right
in a 3/4 top-down view, feet on the same baseline.
Row 1: (1) idle: standing calmly, paws folded in front; (2) idle breathing: body 1 pixel lower;
       (3) talking: one paw raised and open, calm and polite.
Row 2: (1) sighing: eyes half closed, shoulders and ears dropped, tail drooping; (2) surprised: eyes wide, both
       front paws thrown up so the gliding membrane opens wide like a cape; (3) gliding: seen from the side, all four
       legs stretched out wide, the membrane spread flat like a square kite, the tail streaming behind.
```

### 3-2. 하미 걷기 영상 → `sprites/hami_walk_v1.gif` — **받음(2026-12-11)**
새 대화(영상). 첫 칸으로 넣을 그림: `sprites/ref/ref_hami_walk_first.png`(3-1에서 받은 시트의 서기 칸을 마젠타 16:9 판 가운데에 두 배로 — 시트가 오면 Claude가 만든다).
```
Keep the camera fixed. Keep the flying squirrel's size, proportions, colors and pixel art style exactly as in the
first frame, always seen from the side, facing right. The flying squirrel walks in place: small calm unhurried steps,
one foot then the other, the round cap and the rope across its body staying in place, the wide flat tail swaying
gently behind. Plain magenta background, no camera movement, no zoom, no extra objects, no text, no branches.
3 seconds, a smooth loop.
```

### 3-3. 하미 캐릭터 시트 → `sheets/hami.png` — **받음(2026-12-11)**
새 대화. 첨부: ① `sprites/ref/ref_hami_pick.png` ② `sheets/popo.png`(그림체만).
```
Create a character reference sheet for a cozy pixel-art game: the flying squirrel from the first attached image,
standing, shown from the front and from a three-quarter view side by side on a plain light background (#E8E0D0),
full body, same proportions and colors as the first image. Hami: a Japanese dwarf flying squirrel, the keeper of the
lift basket in a village built high in the branches of giant trees, with soft pale silver-grey fur, a snow-white
belly, HUGE round dark eyes, small rounded ears with short white tufts at the tips (an elder), a loose furry gliding
membrane between the front and back paws, a wide flat fluffy tail, a small round slate-blue cap and a thick cream
rope worn across the body from one shoulder. Calm, polite and a little slow to speak, easy to like. Use the second
attached image only as a style reference for line, palette and pixel density: clean dark plum outline, fur drawn as
a few big soft shapes with 3-4 flat shades (not many thin spikes, no noisy texture), a clean face. Take Hami's
design only from the first image. Never brown or green as the main color. A clean, wordless image with no title,
labels or color swatches. Aspect ratio 16:9.
```

### 3-4. 하미 초상화 넷 → `sheets/hami_portraits_v1.png` — **받음(2026-12-11)**
새 대화. 첨부: ① 3-3에서 받은 `sheets/hami.png` 하나만.
```
Using the attached character sheet of Hami, create a 2x2 grid of four dialogue portraits of the same character for
the same game. The four panels are squares of the same size, each with the same head-and-shoulders framing,
centered, facing slightly to the right, with the round cap and both ear tufts fully inside the panel and the cream
rope across the chest visible at the bottom, on the same plain flat light background (#E8E0D0). The four panels are
identical except for the face: the same size, position, body, ears, cap, rope, colors and pixel style.
Top left: calm and polite, a small kind smile.
Top right: sighing, eyes half closed, ears drooping.
Bottom left: surprised, eyes very wide, mouth a little open.
Bottom right: gently pleased, eyes closed in a soft smile.
Exactly four panels and exactly one Hami in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the character's design, colors and pixel style exactly the same as the
sheet. Aspect ratio 1:1.
```

### 3-5. 마리 시트 → `sprites/magpie_v1.png` — **받음(2026-12-11)**
게임 칸 48(키 약 36px). 주인 싸움의 수는 `docs/chapter-2/regions.md` "주인 — 까치 내외 마리와 모리". 새 대화. 첨부: ① `sprites/ref/ref_magpie_pick.png` ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Redraw the LEFT magpie from the first attached image (the one wearing a bent iron ring around its neck) as a pixel
art sprite sheet, in EXACTLY the pixel style of the second attached image (chunky pixels, dark plum outline, soft
3-4 tone shading, light from the top-left). The second image is only a style reference: do not draw those animals.
Draw only this one magpie. Keep Mari's design exactly as in the first image: a round body, glossy black head, chest
and back, a bright white belly and big white shoulder patches, wings and a long tail with a blue-green sheen, a
strong black beak, round dark eyes with a white highlight, and the bent grey iron ring around the neck. Draw the
iron ring THICK (at least 3 pixel blocks) so it stays clear when the game shrinks the sheet. Mari is a boss but not
a villain: chatty and cheeky, never red glowing eyes, purple threads or anything scary. Dark plum outline (#2B1D2A)
of one color around the whole silhouette. Never brown or green as the main color.

3 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no nest, no effects, no motion lines. Every frame the same magpie size and the same pixel block size,
side view facing RIGHT.
Row 1: (1) standing; (2) standing, breathing: body 1 pixel lower; (3) hopping forward, both feet off the ground.
Row 2: (1) dive wind-up: crouched low, wings raised high, about to take off; (2) diving: flying steeply down and
       forward, wings swept back, beak first; (3) wing push: wings spread wide and swung forward in one big flap.
Row 3: (1) carrying: flying, wings spread, a small bent iron ring held in its feet; (2) floundering: tipped over on
       its back on the ground, wings flapping, feet in the air, dizzy (not hurt); (3) hurt: flinching back, feathers
       ruffled, eyes squeezed shut.
```

### 3-6. 모리 시트 → `sprites/magpie_v1b.png` — **받음(2026-12-11)**
새 대화. 첨부: ① 3-5에서 받은 `sprites/magpie_v1.png` ② `sprites/ref/ref_magpie_pick.png`.
```
Using the first attached sprite sheet (same size, same pixel block size, same colors, same outline and the same nine
poses in the same places), draw the same nine frames again for the OTHER magpie: the RIGHT magpie in the second
attached image. Mori looks exactly like the magpie in the sheet except for one mark: instead of the iron ring around
the neck, Mori wears a pale golden bottle cap on top of the head like a little hat (draw it THICK, at least 3 pixel
blocks), and in the carrying frame Mori holds a small bottle cap in its feet instead of an iron ring. Keep everything
else identical: round body, glossy black head, chest and back, bright white belly and shoulder patches, blue-green
sheen on the wings and long tail, strong black beak, round dark eyes with a white highlight. Never scary.

3 rows x 3 frames, evenly spaced on a solid magenta background (#FF00FF), no text, no grid lines, no shadows,
no ground, no nest, no effects, no motion lines, side view facing RIGHT, the frames in the same order as the sheet.
```

### 3-7. 마리와 모리 캐릭터 시트 → `sheets/magpies.png` — **받음(2026-12-11)**
새 대화. 첨부: ① `sprites/ref/ref_magpie_pick.png` ② `sheets/popo.png`(그림체만).
```
Create a character reference sheet for a cozy pixel-art game: the two magpies from the first attached image, each
shown from the front and from a three-quarter view, four figures in one row on a plain light background (#E8E0D0),
full body, same proportions and colors as the first image. On the left, Mari: a round magpie with a glossy black
head, chest and back, a bright white belly and big white shoulder patches, wings and a long tail with a blue-green
sheen, a strong black beak, round dark eyes, and a bent grey iron ring worn around her neck. On the right, Mori:
the same kind of magpie, wearing a pale golden bottle cap on his head like a little hat. A married couple who live
in a huge nest at the top of a giant tree: chatty, cheeky and shameless, always finishing each other's sentences,
never villains. Use the second attached image only as a style reference for line, palette and pixel density: clean
dark plum outline, feathers drawn as a few big soft shapes with 3-4 flat shades (no noisy texture), clean faces.
Take the magpies' design only from the first image. Never brown or green as the main color. A clean, wordless image
with no title, labels or color swatches. Aspect ratio 16:9.
```

### 3-8. 마리와 모리 초상화 넷 → `sheets/magpie_portraits_v1.png` — **받음(2026-12-11)**
새 대화. 첨부: ① 3-7에서 받은 `sheets/magpies.png` 하나만.
```
Using the attached character sheet of the two magpies, create a 2x2 grid of four dialogue portraits for the same
game. The top row is Mari (the magpie with the iron ring around her neck), the bottom row is Mori (the magpie with
the bottle cap on his head). The four panels are squares of the same size, each with the same head-and-shoulders
framing, centered, facing slightly to the right, with the beak fully inside the panel, Mari's iron ring visible at
the bottom of her panels and Mori's bottle cap fully inside his panels, on the same plain flat light background
(#E8E0D0). The two panels of each magpie are identical except for the face.
Top left: Mari, cheeky, chin up, beak a little open as if saying "we found it".
Top right: Mari, annoyed, feathers puffed, eyes narrowed.
Bottom left: Mori, sly, one eye half closed, naming a price.
Bottom right: Mori, sulking, beak turned aside, "tch".
Exactly four panels and exactly one magpie in each panel. Thin straight gaps of the background color between the
panels, no borders, no text, no labels. Keep the characters' design, colors and pixel style exactly the same as the
sheet. Never scary. Aspect ratio 1:1.
```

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

### 4-2. 다리와 연결 자리 다섯 → `sprites/canopy_rope_v1.png` — **받음(2026-12-11)**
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
지금(0411)은 그림 없이 꼭대기 월드 안에서 카메라가 남쪽 허공 위의 둥근 터 자리(코드 대역 — 옅은 돌 고리)로 내려다본다. 받으면 `illust.rs`에 한 줄 + `cutscene/canopy.rs lift_top`의 카메라를 `Step::Illust`로.
게임 640×360. 장면 글은 `docs/chapter-2/script.md` C-7(【숲이 발밑에 있었다. 언덕이 저기, 물빛이 저기.】【그리고 숲 한가운데, 빛깔이 다른 둥근 터가 하나 있었다.】). 사람은 넣지 않는다 — 대화는 그림 위에서 한다. 새 대화, 첨부 없음.
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole and his neighbors. This scene is from chapter 2: the friends have finally climbed to the very top of a giant tree in a village built in the branches, and look out over the whole forest for the first time. The mood is wide, quiet and full of wonder, a deep breath after a long climb, with a small mystery.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Soft light comes from the upper left. A warm, muted, earthy limited palette of moss greens, leafy golds, soft sky blues and late-afternoon gold.
Layout: a landscape game screen. The important things sit in the upper two-thirds; the bottom third is calm and simple, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
There are no violet threads anywhere in this scene. There are no characters in this image.
Scene: The view from the very top of a giant tree, looking out and down over a sea of green treetops that rolls away to the horizon in soft layers. In the bottom third, the closest thing is the rounded top of the tree itself: a broad, calm crown of big leaves and the edge of a messy magpie nest of grey sticks in one bottom corner, simple and soft, because a text box covers it. In the far left distance, a gentle sunny hill with tall golden grass under a wide sky. In the middle distance on the right, a glint of a winding river and a still pond flashing silver light between the trees. And in the very middle of the forest, framed between the treetops, one round open clearing whose color is clearly different from everything around it: a soft rust-red and pale gold ring of overgrown old garden, with a faint circle of tumbled grey stone wall barely showing through the plants, quiet and a little mysterious. A few small birds far away. Late afternoon gold light, long soft shadows across the treetops. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```

## 6. 윗마을 사람 넷 → `sprites/upper_folk_v1.png`
다투는 마을 C-2(0406)의 세 무리와 아이. 지금은 하미와 같은 코드 몸에 털빛만 다른 대역이다. 게임 칸 32(어른 키 약 24px, 아이 약 18px).
새 대화. 첨부: ① `sprites/hami_v1.png`(같은 마을의 하늘다람쥐 — 몸 꼴·크기 기준) ② `sprites/ref/ref_redo_style.png`(그림체만).
```
Draw four NEW flying squirrel villagers who live in the same tree village as the flying squirrel in the first
attached image, as a pixel art sprite sheet in EXACTLY the pixel style of the second attached image (chunky pixels,
dark plum 1px outline, soft 3-4 tone shading, light from the top-left). The second image is only a style reference:
do not draw those animals. Keep the same body plan as the first image (HUGE round dark eyes with a white highlight,
soft round head, small rounded ears, a loose furry gliding membrane at the sides, a wide flat fluffy tail, no mouth
line), but make each villager clearly different from Hami and from each other by FUR COLOR and ONE big prop, drawn
THICK (2-3 pixel blocks) because the game shrinks the sheet a lot:
(A) "Fix it" adult: warm reddish-chestnut fur, cream belly, a coil of new rope over one shoulder and a wooden mallet.
(B) "Cut it off" adult: cool ash-grey fur, white belly, arms crossed, a small pair of shears hanging at the hip.
(C) "New path" adult: yellow-brown fur, pale belly, a long thin stick used to point at branches, held upright.
(D) a child: light chestnut fur, much smaller (about three quarters the height of the adults), a tiny seashell
    on a string around the neck.
Never green as the main color (the ground is green moss); brown fur must be clearly lighter or redder than dark bark.

4 rows x 3 frames (one row per villager, A to D from top to bottom), evenly spaced on a solid magenta background
(#FF00FF), no text, no grid lines, no shadows, no ground, no branches, no effects. Every frame the same pixel block
size, facing right in a 3/4 top-down view, feet on the same baseline.
Each row: (1) idle standing; (2) idle breathing: body 1 pixel lower; (3) arguing: one paw raised, mouth-less but
clearly speaking up (for the child: looking up, holding the shell).
```

## 7. 까치 잡동사니 넷 → `sprites/magpie_junk_v1.png`
까치 내외가 싸움에서 떨구는 것. 게임에서 약 12px. 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
```
Draw four new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.
These objects are shown VERY SMALL in the game (about 12 pixels wide), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright white highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture. Use very large pixel blocks and make EVERY part at least 3 blocks thick. The four must be easy to tell apart by shape alone.
Sizes compared to the mole in the reference: every object is half a mole wide.
They lie on light brown tree bark, so never use brown as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, four objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no characters. Seen from the same top-down three-quarter view as the reference.
1. Bottle cap: one round bright RED bottle cap with a chunky crimped edge, lying flat, seen a little from the side.
2. Metal ring: one thick, round, shiny pale-gold ring lying flat, with a clear hole in the middle (the hole shows the magenta background).
3. Bent wire: one short, very THICK piece of pale silver wire bent into a clear zigzag, like a fat letter Z.
4. Button: one round BLUE button with a raised rim and two big dark holes.
```

## 8. 줄사다리 둘 → `sprites/rope_ladder_v1.png`
까치 둥지로 오르는 사다리의 내린 모습과 걷은 모습. 게임에서 너비 약 14px. 새 대화, 첨부는 `sprites/ref/ref_hub_style.png` 한 장(그림체만).
```
Draw two new game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.
These objects are shown SMALL in the game (about 14 pixels wide), so keep them SIMPLE and BOLD: at most 4 colors each, a thick clear silhouette, NO thin lines, NO tiny details, NO rope texture. Use very large pixel blocks and make EVERY part, the ropes and the rungs too, at least 2 blocks thick.
Sizes compared to the mole in the reference: 1 is two thirds of a mole wide and three and a half moles tall, 2 is two thirds of a mole wide and two moles tall. Both are exactly the same width and use the same pixel block size.
They hang in front of dark brown tree bark and dark green leaves, so use bright CREAM rope and LIGHT honey-colored wood, never dark brown or green as the main color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image. The gaps between the rungs show the magenta background.
One row, two objects well separated, no text, no shadows, no glow, no sparkles. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No tree, no ground, no leaves, no characters. Seen straight from the front, perfectly vertical, not tilted and not swaying.
1. Rope ladder, let down: two straight thick cream ropes side by side with nine short wooden rungs between them, every rung the same shape and evenly spaced, so that the middle part could be repeated. The two rope ends at the bottom finish in small round knots.
2. The same rope ladder, pulled up: the same two ropes and the same rungs at the top, only three rungs long, and below them the rest of the ladder rolled up into one fat round bundle of cream rope with two rung ends sticking out.
```
