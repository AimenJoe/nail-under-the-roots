# 마을·쉼터 새 그림 프롬프트(0224)

시트마다 **새 대화**에서 그림체 판 `tools/art/sources/ai/sprites/ref/ref_hub_style.png` 한 장만 붙이고 아래 프롬프트를 넣는다
(`python3 tools/art/hub_ref.py`가 만든다. 도형 판 `ref_hub_<a|b|c>.png`는 우리가 크기를 볼 때만 — 붙이면 베낀다).
시트 B·C도 A처럼 고쳐 쓴다(A 결과를 보고).
받은 원본은 `tools/art/sources/ai/sprites/hub_<a|b|c>_v1.png`로(✦는 `strip_logo.py`로 지운다).

배운 것(소품 0222·잡몹 0221): 크기가 가장 중요하다고 먼저 말하고, 참고 그림의 색·자리를 따르게 하고, 작은 표지는 굵게.

## 시트 A — 쉼터·마을 공용 물건 여섯 (두 장, 셋씩)

**첫 시도(2026-10-28)는 도형 판 `ref_hub_a.png`를 붙였더니 도형을 그대로 베껴 납작한 색면 + 선만 왔다.** 이제 붙이는 것은
그림체 판 `ref_hub_style.png`(게임에 이미 들어간 우리 새 그림) 한 장뿐, 크기는 글로. 한 장에 셋만 — 물건마다 결을 더 그리게.
받은 원본은 `hub_a1_v1.png`·`hub_a2_v1.png`.

### A1 — 가게 좌판 · 모닥불 화덕 · 뿌리 길 입구

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: visible wood grain, nails, cloth folds, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
1. A raccoon's tiny market stall, about twice as tall as the mole and as wide: a red-and-cream striped cloth awning on
   two wooden posts, a wooden counter with a little basket of red berries and a small tied seed sack.
2. A campfire ring, about one and a half moles wide and low: an oval of rounded grey stones with two crossed logs
   in the middle, NO fire (the game adds the flames).
3. A burrow entrance in the ground, about two and a half moles wide: a dark round hole with a lip of packed earth,
   gnarled roots curling around the rim, and a small wooden arrow signpost on the left.
```

### A2 — 그루터기 · 바위 · 통나무 자리

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: bark texture, cracks, moss, small highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows.
1. An old tree stump about as big as the mole: rings on the cut top, rough bark, three small roots gripping the ground.
2. A mossy boulder a bit bigger than the mole: rounded grey stone with cracks and a patch of green moss on top.
3. A short log lying on its side as a seat, a little wider than the mole: bark on the side, rings on the cut end.
```

### A3 — 뿌리 길 입구 다시(첫 A1에서 흙 바닥 위에 그려 옴)
> 들어감(2026-10-28, v0.5.1): 시안 다섯 가운데 팻말 + 첫 구멍 → `hub.png` 칸 5(`HUB_GATE`). A 여섯 끝, 남은 것은 B·C·D.

```
Draw one new prop in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left).
The attached sprites are only a STYLE reference: do not redraw them.

A burrow entrance, about two and a half moles wide: a dark round hole with a raised lip of packed earth around it,
gnarled roots curling over the rim, and a small wooden arrow signpost on the left.
IMPORTANT: draw ONLY the object on a solid magenta background (#FF00FF). Do NOT draw any ground, grass or soil tile
around it; the magenta must touch the outer dark outline of the earth lip all around. No text, no shadows.
```

## 시트 B — 마을 꾸미기 여섯

```
Redraw the six decorations in the attached image (to the right of the small mole) as a pixel art sprite sheet for
a cute top-down action game, a cozy village of forest animals. SIZE IS THE MOST IMPORTANT RULE: draw each object
exactly as big as it is in the attached image, next to the small mole, with the same pixel block size.

3 columns x 2 rows, 6 objects, each well separated, solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no glow effects. Top-down 3/4 view, light from the top-left, dark plum 1px outline. Keep details bold.
1. a small flowerbed: a soil mound with two round green bushes and three big flowers (red, yellow, white)
2. a firefly lantern: a glass lantern with tiny glowing bugs inside, hanging from the top of a wooden post
3. three glowing blue mushrooms of different heights with pale stems
4. a rustic bench made from a split log on two short legs
5. a wind chime: a wooden post with a cross bar and three hanging metal tubes
6. a string of small triangle flags (red, yellow, blue) between two wooden posts
```

## 시트 C — 마을 꾸미기 다섯

```
Redraw the five objects in the attached image (to the right of the small mole) as a pixel art sprite sheet for
a cute top-down action game, a cozy village of forest animals. SIZE IS THE MOST IMPORTANT RULE: draw each object
exactly as big as it is in the attached image, next to the small mole, with the same pixel block size.

3 columns x 2 rows (last cell empty), 5 objects, each well separated, solid magenta background (#FF00FF), no text,
no grid lines, no shadows, no glow effects. Top-down 3/4 view, light from the top-left, dark plum 1px outline.
1. a glass jar with a cork lid and four little yellow fireflies inside
2. a clay flower pot with three wildflowers (red, yellow, purple)
3. a swing: a wooden frame with two white silk threads holding a small wooden seat
4. a small shallow puddle of blue water with a light reflection line
5. a white silk thread loop tied to the top of a short wooden stick stuck in the ground
```

## 시트 E — 이웃의 흔적·이웃 등불·코드로 그린 꾸미기 (사장 판정 2026-11-27)

사장: "상의 없는 그림들", "갈대 피리·이웃 곁의 등불·샘 그릇 너무 성의 없음", 등불은 "그림 자체도 성의 없고 어떤 의미인지도 모르겠다".
이웃의 부탁 흔적 일곱(0273)과 이웃 등불(0304)은 0224 뒤에 코드로 그려 넣은 것이고, 꾸미기 가운데 바람종·깃발 줄·실 그네와 실 고리는
0224의 시트 B·C를 아직 받지 않아 코드 그림으로 남아 있다(나머지 꾸미기는 팩 그림). 위 시트 B·C 대신 **이 넷을 받는다** — A에서 배운 대로
그림체 판 `ref_hub_style.png` 한 장만 붙이고, 한 장에 셋, 크기는 글로.
받은 원본은 `tools/art/sources/ai/sprites/hub_e<1~4>_v1.png`로(✦는 `strip_logo.py`), `hub_ai.py`의 `ITEMS`에 줄을 더해 `hub.png` 칸으로.
등불 유리 속 빛·버섯 등의 빛·피리의 음표는 지금처럼 코드가 얹는다(그림에는 넣지 않는다).

### E1 — 이웃 등불 · 샘 그릇 · 갈대 피리

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: wood grain, glass shine, wet stone, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A small firefly lantern on a wooden post, about as tall as the mole and one third as wide: a round glass lantern with a tiny wooden roof, hanging from a curved hook at the top of a thin post. The glass is EMPTY and dark teal (the game adds the light).
2. A small stone wash bowl, about half a mole wide and low: a rough round grey stone bowl filled with clear blue spring water, one bright highlight on the water, two wet pebbles beside it.
3. A reed flute leaning on a short log, about as wide as the mole and half as tall: a short mossy log lying on its side, and a pale yellow reed flute with four finger holes and a red cord tied at one end leaning against it.
```

### E2 — 큰 깍정이 · 풀 방석 · 버섯 등

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: scaly acorn texture, braided straw, soft mushroom gills, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A big old acorn cap lying upside-down like a bowl, about half a mole wide: brown and scaly outside, smooth and pale inside, with a short stem.
2. A round woven grass cushion, about two thirds of a mole wide and flat: dry yellow straw braided in a spiral, a few loose blades sticking out.
3. A mushroom lamp, about half a mole wide and as tall as half a mole: a pale blue mushroom cap on a short white stem, set on a small flat grey stone. No glow (the game adds the light).
```

### E3 — 솜털 잠자리 · 모모의 꽃밭 · 바람종

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: fluffy seeds, tilled soil, petals, metal shine, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A little bed of dandelion fluff, about as wide as the mole and low: a ring of small twigs filled with soft white fluffy seeds.
2. A short row of four flowers planted in a strip of dark tilled soil, about as wide as the mole: pink and white flowers alternating, green stems and leaves.
3. A wind chime, about as tall as the mole and half as wide: a thin wooden post with a short cross bar and three hanging metal tubes of different lengths.
```

### E4 — 깃발 줄 · 실 그네 · 실 고리

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: wood grain, cloth folds, fine white thread, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A string of small triangle flags between two short wooden posts, about two moles wide and as tall as the mole: flags in red, yellow and blue.
2. A small swing, about as tall and as wide as the mole: a wooden frame with two white silk threads holding a small wooden seat.
3. A white silk thread loop tied to the top of a short wooden stick stuck upright, about half a mole wide and as tall as the mole.
```

### E5 — 텃밭: 빈 흙 칸 · 갓 심은 칸 · 다 익은 산딸기 덤불 (사장 2026-11-27 "텃밭도")

텃밭에서 코드로 그리는 것은 흙 칸(네모 넷)·갓 심은 씨앗(점 셋)·다 익은 산딸기의 빨간 알 셋이다. 자라는 새싹과 꽃 일곱은
팩·CC0 그림(`plants.png`)이라 그대로 둔다(`docs/art/code-drawn-inventory.md`).

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

Make the props rich and handcrafted: crumbly dark soil, wooden edging, leaves and berries, little highlights and dark corners.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. An empty garden plot, about as wide as the mole and low: a small rectangle of dark tilled soil with three furrows, edged with short wooden planks.
2. The same garden plot just planted: the same soil and plank edging, with three tiny seed mounds and a small wooden marker stick at one corner.
3. A ripe wild berry bush, about as wide as the mole and two thirds as tall: a round leafy green bush full of small bright red berries.
```

### 받은 것(2026-11-27)
- E1·E2·E3·E5: `hub_e1_v1.png`·`hub_e2_v1.png`·`hub_e3_v1.png`·`hub_e5_v1.png` → `hub_ai.py` `ITEMS` → `hub.png` 칸 6~17.
  바람종은 가는 기둥이 외곽선 벗기기(6px)에 사라져 따로 벗김 4px·키 30(`THIN`), 텃밭 흙은 줄이면 민무늬가 돼 이랑과 알갱이를
  찍는다(`soil_grain` — 사장 "중간에 노이즈가 좀 있어야").
- E4(깃발 줄·실 그네·실 고리): `hub_e4_v1.png`(JPEG로 와서 바탕 잡티를 순수 마젠타로 정리해 PNG로 저장) → 칸 21~23. 셋 다 가는 줄·실이
  있어 `THIN`. 실 고리는 받은 것이 "실을 묶은 막대 하나"라, 막대 그림을 둘 세우고 사이에 뜨는 실뜨기·빛은 코드로 둔다.

### E6 — 물웅덩이 · 다시 솟는 샘 · 길의 샘
첫 판은 각도를 적지 않아 돌 테두리의 옆면이 보이는 우물 같은 그림이 왔다(사장 "각도가 좀 맘에 안 드네"). 그림체 판에 화덕 돌 고리를
넣고(`hub_ref.py`) "그 고리와 같은 각도, 옆면 없이, 납작한 타원"이라고 적는다. 물결·솟는 물방울은 코드가 얹는다.

```
Draw three new props in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

VIEWING ANGLE IS THE MOST IMPORTANT RULE: all three are FLAT things lying on the ground, seen from high above,
at exactly the same angle as the grey stone campfire ring in the attached image (the last sprite on the right).
The water surface is level with the ground. Rim stones are low flat stones lying on the ground: show only their
tops, NO side walls, NO raised basin, NOT a well. Each shape is a wide flat oval, about twice as wide as it is tall.

Make them rich and handcrafted: clear water with soft reflections, wet dark earth, moss, small pebbles.
Solid magenta background (#FF00FF), one row, three props well separated, no text, no shadows, no glow.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A small shallow puddle, about as wide as the mole: clear blue water with a thin uneven rim of wet dark earth and one soft light reflection. No stones.
2. A small natural spring, a little wider than the mole: the same kind of flat pool with a loose ring of small flat mossy stones around it and a small circle of lighter water in the middle where water wells up.
3. A larger spring pool, about two moles wide: a flat oval pool of clear blue-green water with a loose ring of flat mossy stones and a few tiny white flowers between them.
```

**E6 받음(2026-11-27, `hub_e6_v1.png`)**: 위 프롬프트로 다시 받은 것도 "아직 너무 위에서 보는 것 같다"(사장) — 모델이 각도를 글로는 잘
안 따른다. 다시 받지 않고 **변환기가 세로로 누른다**(`hub_ai.py` `SQUASH`: 물웅덩이 0.72·샘 0.64·길의 샘 0.76 → 폭이 높이의 두 배쯤).
바닥에 누운 것을 받을 때는 각도를 글로 맞추려 하지 말고 받은 뒤 누르는 쪽이 빠르다.

## 시트 F — 굴에서 줍는 것 (사장 닫기 판정 2026-11-30 "v1.1에 넣는다. 자주 보이는 줍는 것부터")

코드로 그린 그림 목록(`code-drawn-inventory.md`)의 첫 묶음: 반딧불(4×5)·씨앗(4×7)·뿌리 심장(9×8)·산딸기(9×10)·쥬시 지렁이(9×5).
게임에서 가장 자주 보이는 것들인데 네모와 타원 몇 개다. 시트 E와 같은 방법으로 받는다 — 그림체 판 `ref_hub_style.png` 한 장만 붙인다.
- **아주 작게 쓰인다**(나일 키의 삼분의 일쯤). 줄이면 가는 선과 잔무늬가 사라지니 프롬프트에서 "단순하고 굵게, 색 넷까지"를 못 박는다
  (KB `agent-sprite-forge-small-sprite-lessons`: 줄일 때 사라지는 것은 선과 얼굴이다).
- 받은 뒤 게임 칸은 지금보다 조금 크게 잡는다(반딧불 7·씨앗 9·뿌리 심장 11·산딸기 11·지렁이 12×7px쯤 — 얹어 보고 정한다).
- 빛(반딧불의 빛 무리·뿌리 심장의 은은한 빛)·떠오르는 움직임·줍는 것 표시(`draw_pickup_mark`)는 지금처럼 코드가 얹는다. 그림에는 넣지 않는다.
- 같은 그림을 바닥·HUD·퀵 슬롯·마을 창 짐·가게가 같이 쓴다(지금도 한 함수다).
- 받은 원본은 `tools/art/sources/ai/sprites/loot_f<1~2>_v1.png`로(✦는 `strip_logo.py`).

### F1 — 반딧불 · 씨앗 · 뿌리 심장

```
Draw three new small pickup items in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These items are shown VERY SMALL in the game (each about one third of the mole's height), so keep them SIMPLE and BOLD:
big round shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Draw each one large and clear (about as wide as the mole in the reference) so the shape reads at a glance.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, three items well separated, no text, no shadows, no glow, no sparkles.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A firefly: a small round bug seen from above, with a dark brown head, two short folded wings, and a big round pale-yellow tail that is half of its body. (The game adds the glow.)
2. A seed: one plump teardrop-shaped brown seed standing upright, with a single bright green sprout leaf curling out of the top.
3. A root heart: a chubby warm-red heart wrapped by two pale twisted roots, with two short root tips curling out at the top.
```

### F2 — 산딸기 · 쥬시 지렁이

```
Draw two new small pickup items in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These items are shown VERY SMALL in the game (each about one third of the mole's height), so keep them SIMPLE and BOLD:
big round shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Draw each one large and clear (about as wide as the mole in the reference) so the shape reads at a glance.
Top-down 3/4 view. Solid magenta background (#FF00FF), one row, two items well separated, no text, no shadows, no glow, no sparkles.
IMPORTANT: draw ONLY the objects. Do NOT draw any ground, grass or soil around them.
1. A wild raspberry: one round bright red berry made of a few big bumpy drupelets, with a small green leafy cap on top.
2. A juicy worm: a short fat pink worm curled in a gentle S shape, with four or five round segments and one shiny highlight.
```

### 받은 것(2026-11-30)
- F1·F2: `loot_f1_v1.png`·`loot_f2_v1.png` → `tools/art/loot_ai.py` → `assets/art/loot.png`(16칸 다섯: 반딧불 6×5(처음엔 9×9 — 아래)·씨앗 8×11·뿌리 심장 14×14·산딸기 10×11·쥬시 지렁이 13×8).
  "단순하고 굵게"를 적은 덕에 한 번에 왔다 — 원본은 한 블록 15~23px, 키 17~27블록이라 두세 블록이 한 점으로 줄어도 모양이 남는다.
- 발바닥 줄을 칸의 맨 아랫줄에 두면 외곽선 한 줄이 칸 밖으로 잘린다(처음에 그랬다) → 발바닥 14, 외곽선이 15줄.
- 뿌리 심장은 키 10으로는 두 혹 사이가 메워져 덩어리로 보였다 → 12(외곽선 포함 14). 자주 나오지 않는 귀한 것이라 커도 된다.
- 지렁이는 키 7이면 15px 폭이라 퀵 슬롯에서 넘친다 → 6(13×8). 한 칸 그림이라 꿈틀거림은 좌우를 번갈아 뒤집어서.
- 게임 쪽: 그리는 곳이 열다섯(바닥·HUD·안내·마을 창·먹는 동작)이라 그림을 인자로 넘기지 않고 `art::draw_loot_art`가 읽는다(없으면 코드 그림).
  칸마다 그림의 키(`art::LOOT_H`)로 가운데를 맞추고, 시험 `loot_cells_match_the_sheet`가 시트와 견준다.
- **반딧불은 작게, 빛은 더해서**(사장 2026-11-30 "좀 더 작고 빛나야"). 겪은 차례:
  1. 9×9 그림 밑에 반투명 노란 원(보통 섞기) → **올리브색 덩어리.** 초록 위의 반투명 금빛은 탁한 올리브가 되고, 렌더 타깃의 알파까지
     깎여 화면에서는 오히려 어두워진다. 여럿이 겹치면 더하다. KB `pixel-art-without-an-artist` "눈에 띄어야 하는 물체"에 이미 적혀 있던 것이다 —
     노트를 먼저 읽지 않아 세 번 고쳤다.
  2. 빛을 **더하기 재질**(`lights::draw_world_lights`, 0081)로만: 그림 위의 보통 섞기는 꽁무니 안쪽 2×2 점 하나뿐.
     그 패스는 격자 없는 방(아레나·개발 시험 방)에서는 통째로 건너뛰고 있어 시험 방에서 빛이 안 보였다 → 지도에 붙은 빛만 건너뛰게 고침.
  3. 더하기 빛은 겹치면 하얗게 탄다(적 하나가 열두 마리를 한자리에 떨어뜨린다) → 한 마리 기준으로 은은하게(반지름 9·5.5·2.5, 0.05·0.09·0.16).
  4. 그림은 6×5로(외곽선 안 키 5). 몸의 절반이 밝은 꽁무니라 작아야 "빛"으로 읽힌다.
  5. **빛나는 것은 테두리 없이**(같은 KB 노트): 꽁무니 둘레의 외곽선을 걷었다(`loot_ai.bare_light` — 몸에 맞닿은 선은 남긴다).
     짙은 테가 있으면 "노란 알을 든 벌레"다.
  떠 있는 빛이라 그림자 패스에는 넣지 않는다.

## 시트 G — 무기 (사장 2026-12-01 "각종 무기 등의 아이템들은 이미지 필요 없어?")

필요하다. 지금 무기 열넷(독 발톱 자리 빼고)은 **종류마다 한 꼴에 색만 다르다** — 발톱은 막대 셋, 뒷발 무기는 띠, 던지는 것은 열매(`pause::draw_weapon_icon`).
이름은 "가시덩굴 각반"·"밤송이"인데 그림은 초록 띠·갈색 열매라 가방에서 이름을 읽어야 구별된다. 바닥에 떨어진 무기(`props::draw_pickup`)도 같은 세 꼴이다.
- 쓰이는 곳: 일시정지 가방 칸·획득 창(`App::draw_found_icon` 옆 `Card::Gear`)·바닥. 한 장의 그림을 같이 쓰게 한다(줍는 것 `draw_loot_art`와 같은 틀).
- 칸은 16(줍는 것과 같게, 그림 키 12~13)부터 얹어 본다. 같은 종류 다섯이 나란히 놓이니 **색보다 윤곽**으로 갈려야 한다 — 프롬프트에 무기마다 윤곽을 바꾸는 한 가지를 적었다.
- 캐릭터 그림에는 무기가 없다(발톱·발·던지는 손) — 이 그림은 아이콘·바닥 것만이다.
- 붙이는 그림은 그림체 판 `ref_hub_style.png` 한 장 — **2026-12-01에 다시 만들었다**(`python3 tools/art/hub_ref.py`): 시트 F 때 붙인 판에는 옛 Naïl(v4)이 들어 있었다(판을 Naïl v5가 들어오기 전에 만들고 다시 돌리지 않았다). 새 판은 Naïl v5 + 받아들인 줍는 것 넷(씨앗·뿌리 심장·산딸기·지렁이)을 끝에 — 작은 물건의 결 기준. 판은 게임 시트에서 읽어 만드니, 캐릭터·물건 그림이 바뀌면 프롬프트를 건네기 전에 다시 돌린다.
- 받은 원본은 `tools/art/sources/ai/sprites/gear_g<1~3>_v1.png`로(✦는 `strip_logo.py`).
- 장신구 스물넷(지금은 "끈에 매단 둥근 돌" 한 꼴)은 **시트 H**로 — 무기를 얹어 칸 크기와 프롬프트 문구를 확인한 뒤에 쓴다(F 때 크기를 두 번 고쳤다).

### G1 — Naïl의 발톱 넷

```
Draw four new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Each icon is ONE mole digging claw glove: a small rounded mitt at the bottom with THREE big thick claws pointing up, slightly fanned.
The four must be easy to tell apart by SILHOUETTE, not only by color.
Draw each one large and clear (about as wide as the mole in the reference). Front view, upright.
Solid magenta background (#FF00FF), one row, four items well separated, no text, no shadows, no glow, no sparkles.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Sprout claws: short slim pale-green claws like young shoots, with ONE small round leaf growing from the side of the mitt.
2. Mole claws: plain cream-ivory claws of medium length on a soft pink-brown mitt. The basic one, nothing added.
3. Stone claws: very wide, blunt, heavy grey rock claws with flat chipped tips, on a dark grey mitt. Clearly the biggest and heaviest.
4. Beetle claws: glossy teal-green beetle-shell claws, the middle claw much longer and curved like a stag beetle horn.
```

### G2 — 모모의 뒷발 무기 다섯

```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Each icon is ONE piece of footwear for a rabbit's long hind foot, seen from the side, toes pointing right.
The five must be easy to tell apart by SILHOUETTE, not only by color.
Draw each one large and clear (about as wide as the mole in the reference).
Solid magenta background (#FF00FF), one row, five items well separated, no text, no shadows, no glow, no sparkles.
IMPORTANT: draw ONLY the objects. No ground, no legs, no characters.
1. Sturdy hind foot: a bare, long white rabbit foot with a pink sole pad and a simple pale-pink cloth band around the ankle.
2. Bramble wrap: a green vine wound three times into a thick ankle cuff, with four big thorns sticking outward.
3. Pebble overshoe: a round, heavy grey river-stone boot, like a smooth pebble hollowed into a clog. Clearly the heaviest.
4. Petal anklet: a pink ribbon tied in a bow, with three large round pink flower petals hanging from it.
5. Sprout sandal: a flat woven straw sandal, golden yellow, with one small green sprout with two leaves on the strap.
```

### G2 다시(v2, 2026-12-01) — 파란 바탕

처음 받은 G2는 쓰지 않는다. 그림 넷은 좋았지만:
- **바탕이 마젠타가 아니라 흰색에 가까운 색**(245,249,250)으로 왔다 — 분홍 꽃잎·분홍 띠가 마젠타와 부딪혀 모델이 바탕을 바꾼 것으로 보인다
  (KB `pixel-art-without-an-artist`: "바탕색은 대상의 주된 색에서 먼 것으로"). 그 바탕 위의 **흰 발**(254,254,254)은 색으로 떼어 낼 수 없다.
- 발이 **위에서 잘려** 윤곽이 열려 있다(다리가 위로 이어지다 끊김).
- 한 블록이 9.5px로 G1(20px)·G3(15.5px)의 절반 굵기 — 같은 가방에 놓이면 결이 다르다.
그래서 바탕을 **파랑**으로(다섯 가운데 파란 것이 없다), 발은 발목에서 닫히게, 블록을 굵게. 붙이는 판도 파란 바탕 `ref_hub_style_blue.png`.
받은 원본은 `gear_g2_v2.png`.

```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide.
Each icon is ONE piece of footwear for a rabbit's long hind foot, seen from the side, toes pointing right.
The five must be easy to tell apart by SILHOUETTE, not only by color.
Background: solid pure BLUE (#0000FF), exactly like the attached image. Do NOT use white, grey or magenta for the background.
One row, five items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no legs, no characters.
1. Sturdy hind foot: a short, chubby white rabbit foot that ENDS at the ankle with a rounded closed top (no leg above it), a pink sole pad at the toes, and a simple rose-pink cloth band tied around the ankle.
2. Bramble wrap: a green vine wound three times into a thick ankle cuff, with four big thorns sticking outward.
3. Pebble overshoe: a round, heavy grey river-stone boot, like a smooth pebble hollowed into a clog. Clearly the heaviest.
4. Petal anklet: a pink ribbon tied in a bow, with three large round pink flower petals hanging from it.
5. Sprout sandal: a flat woven straw sandal, golden yellow, with one small green sprout with two leaves on the strap.
```

### 받은 것(2026-12-01) — G1·G3
- `gear_g1_v1.png`·`gear_g3_v1.png` → `tools/art/gear_ai.py` → `assets/art/gear.png`(16칸 열다섯 — **칸 번호 = 무기 번호**, 그림이 없는 무기 칸은 빈 칸).
  들어간 것: 새싹·두더지·바위·딱정벌레 발톱, 도토리·솔방울·호두·밤송이·해바라기씨(모두 외곽선 포함 키 14) — 모모 것은 아래 "G2 다시". 가방 칸·획득 창·바닥 무기가 같은 그림(`art::draw_gear_art`).
- **가는 발톱이 줄이며 사라졌다**: 새싹·두더지 발톱은 원본에서 한 블록(20px) 굵기인데 줄인 한 점이 30px쯤이라 다수결에서 져, 새싹 발톱이 발톱 없는 장갑으로 나왔다
  → 줄이기 전에 발톱 색만 사방으로 7~9px 불린다(`gear_ai.fatten`). 프롬프트에 "THREE big thick claws"라고 썼지만 모델은 가늘게 넷·다섯을 그렸다 —
  다음에 가는 것을 받을 때는 굵기를 블록 수로 적는다("each claw at least 3 blocks wide").
- **해바라기씨의 줄무늬**는 외곽선과 같은 색이라 외곽선을 벗길 때 같이 뜯겨 씨앗이 조각났다 → 안쪽의 어두운 점만 옅은 갈색으로 바꾼 뒤 줄인다(`soften`).
- 새싹 발톱은 갈색 장갑 + 초록 싹 + 잎이라 작게 보면 **화분**처럼도 읽힌다(사장 판정에 묻는다).
- G2(모모)의 ✦는 그림이 잘려 와 `strip_logo.py`가 자리를 10px쯤 빗맞혔다(n 0.50, 반쯤 남음) — 잘린 그림은 지운 뒤 별 자리를 크게 봐서 확인한다.

### 받은 것(2026-12-01) — G2 다시(v2)
- `gear_g2_v2.png`(파란 바탕) → 같은 변환기 → `gear.png` 칸 4·6·7·8·13(튼튼한 뒷발 15×13·가시덩굴 각반 14×14·조약돌 덧신 14×11·꽃잎 발목끈 15×12·새싹 짚신 14×12).
  이로써 무기 열넷이 다 그림이다(독 발톱 자리만 빈 칸).
- **파란 바탕이 통했다**: 바탕이 주문대로 왔고 발은 발목에서 닫혔다. 변환기는 파랑이 뚜렷이 센 점을 마젠타로 바꾼 뒤 평소대로(`gear_ai.prep_g2`),
  분홍 꽃잎이 바탕으로 지워지지 않게 `Source.pink`.
- 그림이 1024×254로 작게 왔다(한 블록 7px) — "20 blocks wide"는 지켰고(한 물건 24블록쯤) 줄이는 데는 지장 없었다.
- 짚신의 끈이 노랑이 아니라 검푸른 색으로 왔다(쪼리 끈처럼) — 작게는 "노란 바닥 + 싹"으로 읽혀 그대로 썼다.
- 가시덩굴 각반은 작게 보면 가시가 거의 안 보여 **초록 덤불**로 읽힌다(사장 판정에 묻는다).

### G3 — 도토가 던지는 것 다섯

```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
chunky pixels, each pixel a 6x6 block, dark plum 1px outline, soft 3-4 tone shading, light from the top-left,
warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details.
Each icon is a nut or seed that a squirrel throws. The five must be easy to tell apart by SILHOUETTE, not only by color.
Draw each one large and clear (about as wide as the mole in the reference).
Solid magenta background (#FF00FF), one row, five items well separated, no text, no shadows, no glow, no sparkles.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Acorn: one plump orange-brown acorn, upright, with a dark bumpy cap and a short stem.
2. Pine cone: one tall egg-shaped brown pine cone made of a few big overlapping scales.
3. Walnut: one big round pale-tan walnut with a clear seam down the middle and a few deep wrinkles. The roundest and heaviest.
4. Chestnut burr: one round dark-brown ball covered in many short thick spikes, split open a little to show a shiny chestnut inside.
5. Sunflower seeds: THREE small flat teardrop seeds in a loose fan, cream with dark stripes.
```

## 시트 H — 장신구 스물넷 (2026-12-01, 무기 다음)

지금은 스물넷이 모두 "끈에 매단 둥근 돌" 한 꼴에 색만 다르다(`pause::draw_charm_icon`·바닥 `props::draw_charm_drop`).
무기와 같은 틀로 받는다 — 16칸, 가방 칸·획득 창·바닥이 같은 그림. 시트 G에서 배운 것을 프롬프트에 넣었다:
- **굵기를 블록 수로 적는다**("at least 3 blocks thick") — "thick"만으로는 발톱이 가늘게 왔다.
- **바탕색은 그 장의 물건 색에서 먼 것으로**: 분홍·보랏빛이 있는 장(H2)과 붉은 단풍이 있는 장(H4)은 파랑(`ref_hub_style_blue.png`),
  파란 이슬이 있는 장(H3)과 H1은 마젠타(`ref_hub_style.png`). H3에는 분홍을 쓰지 않게 꽃을 흰색·노랑으로 적었다.
- 한 장에 여섯, 한 줄. 받은 원본은 `charm_h<1~4>_v1.png`.
- 장신구 번호(`equipment::CHARMS`의 자리): H1 = 0 굳은 껍질·1 날쌘 수염·3 날 선 부싯돌·4 뿌리 부적·5 들쥐 방울·11 흰 실 매듭,
  H2 = 2 촉촉한 흙·6 할매의 실·15 흙 묻은 장갑·16 지렁이 굴 지도·17 두더지 앞니·7 모모의 꽃잎,
  H3 = 8 토끼풀 잎·9 솜꼬리·10 들꽃 화관·18 민들레 솜·19 아침 이슬·20 클로버 꽃반지,
  H4 = 12 솔방울·13 깍정이 모자·14 단풍잎 목도리·21 볼주머니·22 꼬리털 빗·23 송진.

### H1 — 누구나 쓰는 것 여섯 (마젠타 판)

```
Draw six new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lucky charm that a little forest animal would carry. The six must be easy to tell apart by SILHOUETTE, not only by color.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, six items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Hardened shell: one thick domed plate of tan-brown shell, like a piece of armadillo armor, with two raised ridges across it.
2. Swift whisker: three thick pale-grey whiskers bound together at one end with a red thread, fanning out to the right like a small brush.
3. Sharp flint: one wedge-shaped blue-grey flint stone with one bright, sharp, chipped edge.
4. Root amulet: a golden-yellow root twisted into a chunky pretzel-shaped knot, with one tiny green leaf on top.
5. Field-mouse bell: one round golden jingle bell with a dark slit across the bottom, hanging from a short red cord loop.
6. White thread knot: a thick white silk cord tied into a round flower-shaped knot with two short tails hanging down.
```

### H2 — Naïl의 것 다섯 + 모모의 꽃잎 (파란 판)

```
Draw six new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lucky charm that a little mole would carry. The six must be easy to tell apart by SILHOUETTE, not only by color.
Background: solid pure BLUE (#0000FF), exactly like the attached image. Do NOT use white, grey or magenta for the background.
One row, six items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Moist soil: one rounded clump of dark brown soil with one shiny wet highlight and a tiny pale root sticking out of the top.
2. Grandma's thread: a fat round ball of pale lilac-white silk thread, with one loose end curling out to the side.
3. Soiled glove: one chubby tan-brown work mitten, thumb out to the side, with dark dirt on the fingertips.
4. Worm tunnel map: a small unrolled scrap of pinkish-tan parchment with curled corners and ONE thick dark winding line drawn across it.
5. Mole incisor: one big curved cream-white front tooth, wide and blunt at the tip, with a brown root end.
6. Momo's petal: one big heart-shaped pink flower petal with a paler pink center.
```

### H3 — 모모의 것 여섯 (마젠타 판)

```
Draw six new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lucky charm that a little rabbit would carry. The six must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink or purple in any of the items (only green, white, cream, yellow and light blue).
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, six items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Clover leaf: one bright green three-leaf clover with three big round leaves and a short thick stem.
2. Cotton tail: one round fluffy white pom-pom, like a rabbit's tail, with soft cream shading at the bottom.
3. Wildflower crown: a round wreath ring of green stems with four big daisies on it (white petals, yellow centers). The middle of the ring is empty.
4. Dandelion fluff: one round white dandelion puffball on a short thick green stalk.
5. Morning dew: one big teardrop-shaped water drop, light sky blue with a white highlight, sitting on a small green leaf.
6. Clover flower ring: a small ring braided from a thick green stem, with one round white clover blossom on top like a gem.
```

### H4 — 도토의 것 여섯 (파란 판)

```
Draw six new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lucky charm that a little squirrel would carry. The six must be easy to tell apart by SILHOUETTE, not only by color.
Background: solid pure BLUE (#0000FF), exactly like the attached image. Do NOT use white, grey or magenta for the background.
One row, six items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Pine cone charm: one small round brown pine cone hanging from a thick loop of green twine, like a pendant.
2. Acorn-cap hat: one empty bumpy brown acorn cap, shaped like a little beret, with its short stem on top. No nut inside.
3. Maple-leaf scarf: one big orange-red maple leaf with five points, its thick stem tied in a knot like a scarf.
4. Cheek pouch: one small round tan drawstring pouch, bulging full, with the top of one acorn peeking out.
5. Tail comb: one chunky light-brown wooden comb with a rounded back and five thick short teeth.
6. Resin: one big glossy amber-gold drop of tree resin, teardrop-shaped, with one white highlight.
```

### 받은 것(2026-12-01) — H1~H4
- `charm_h1~h4_v1.png` → `tools/art/charms_ai.py` → `assets/art/charms.png`(16칸 스물넷, 칸 번호 = 장신구 번호). 가방 칸·획득 창·바닥이 같은 그림(`art::draw_charm_art`).
- **"3블록 이상 굵게"가 통했다**: 수염·매듭·화관처럼 가늘어지기 쉬운 것이 줄여도 남았다. 솔방울 목걸이의 끈만 두 블록이라 줄이기 전에 불렸다(`charms_ai.twine`).
- **바탕색**: H2·H4는 파랑, H3은 마젠타로 주문대로. H1은 옅은 마젠타(244,100,249)로 왔지만 변환기의 바탕 판정에는 걸린다.
- **그림이 바싹 잘려 왔다**(H1 1024×123, H4 1024×106 — 등딱지·매듭·단풍잎·목걸이가 가장자리에 닿음). 잘린 쪽에는 원본 외곽선이 없지만 변환기가 외곽선을 벗기고 다시 두르니 닫힌다.
  ✦는 잘린 그림에서 `strip_logo.py`가 자리를 못 맞춘다(크기·자리를 그림 넓이로 어림하기 때문) → 눈으로 자리를 보고 그 둘레만 훑어 지웠다
  (H1 (981,80)·H3 (972,139)·H4 (981,63), 배율 0.34~0.43, n 1.0 — 지운 뒤 크게 봐서 확인). 잘리지 않은 H2는 평소대로(n 1.07).
- **작게 줄이니 뜻이 흐려진 것**(사장 판정에 묻는다): 깍정이 모자와 촉촉한 흙이 둘 다 "갈색 무더기"로 읽힌다(깍정이의 오톨도톨한 무늬·흙의 물기가 사라짐).
  다시 받는다면 깍정이는 비늘 무늬를 두 색으로 크게·옅은 회갈색으로, 흙은 큰 초록 싹과 물방울을 얹어서.

## 시트 K — 화면으로 보고 고른 나쁜 것들 (2026-12-01)

`code-drawn-inventory.md` "화면으로 본 판정"의 그림으로 바꿀 것 가운데 일곱(재주 나무 칸 그림 서른여섯은 따로). 실의 기억은 받지 않았다 —
장신구 "할매의 실" 그림(`charms.png` 칸 6)이 같은 물건이라 그것을 쓴다. 세 장 모두 **마젠타 판**(`ref_hub_style.png`), 분홍은 쓰지 않게 적었다.
받은 원본은 `misc_k<1~3>_v1.png`.
- K1: 굴의 것 다섯 — 문가의 야광버섯·가시뿌리 덤불·묻힌 도토리·바닥의 실 그물·Naïl의 드릴. 크기가 서로 다르지만 한 장에 받고 변환기가 줄인다.
  드릴은 **오른쪽을 보는 한 칸**만 받는다: 게임이 나아가는 쪽으로 돌리고, 도는 느낌은 칸을 위아래로 번갈아 뒤집어서(홈이 비스듬하면 뒤집을 때 돈다).
- K2·K3: 부탁 물건 일곱. K3에는 작게 줄이니 "갈색 무더기"가 된 장신구 둘(깍정이 모자·촉촉한 흙)을 다시 받는 칸을 같이 넣었다.

### K1 — 굴의 것 다섯

```
Draw five new small game objects in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These objects are shown SMALL in the game, so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each,
one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each object is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Do NOT use pink or purple in any of the objects.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five objects well separated, no text, no shadows, no glow, no sparkles.
Every object must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no grass, no characters.
1. Glow mushrooms: two small mushrooms growing side by side, one taller than the other, with round bright cyan caps and short pale stems. (The game adds the glow.)
2. Thorn root bush: a low, wide tangle of three thick dark wine-red roots arching out of the ground, covered with big pale bone-white thorns pointing outward. It must look painful to step on.
3. Buried acorn: a small low mound of brown soil with the top half of one orange-brown acorn (with its dark cap) poking out of the middle.
4. Silk web: a round spider web lying FLAT on the ground, seen from above at an angle so it looks like a wide oval: six thick white silk spokes and two thick white rings. The gaps between the threads are empty (background color).
5. Claw drill: a short fat cone pointing to the RIGHT, like a drill bit made of ivory-cream mole claws twisted together, with three wide diagonal grooves in a darker tan. The wide round base is on the left, the sharp tip on the right.
```

### K2 — 부탁 물건 넷

```
Draw four new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lost thing that a little forest animal asked you to find. The four must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, four items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Wet pebble: one smooth round grey river pebble with a light blue wet shine across the top and one big light-blue water drop sitting on it.
2. Reed pipe: one short thick flute cut from a pale green-tan reed, lying at a slant, with three big dark finger holes in a row.
3. Flower seed pouch: one small plump cream cloth pouch tied at the top with a green string, with one big white-and-yellow daisy printed on the front.
4. Old acorn cap: one big empty acorn cap lying upside down like a little bowl, so the hollow inside is visible, with a big crack on the rim. Pale grey-brown outside with large scale bumps, darker inside.
```

### K3 — 부탁 물건 셋 + 다시 받는 장신구 둘

```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
The five must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, five items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Dry grass bundle: one sheaf of straw-yellow dry grass tied in the middle with a brown cord, fanning out at both ends like a bow tie.
2. Glowing mushroom cap: one big round mushroom cap with no stem, bright cyan-blue on top with three big pale spots, seen slightly from above.
3. Dandelion fluff: three big white dandelion seeds floating together, each one a small brown seed with a round white tuft on top like a tiny umbrella.
4. Acorn-cap hat: one acorn cap worn as a little hat, shaped like a wide beret, LIGHT tan (not dark brown), with a clear pattern of big two-tone scale squares, a short stem on top, and one small green leaf tucked into the side like a feather.
5. Moist soil: one round ball of medium-brown soil sitting on a big bright green leaf, with a big light-blue water drop on top of it and a tiny green sprout beside the drop.
```

### 받은 것(2026-12-01) — K1~K3
- `misc_k1_v1.png` → `tools/art/den_ai.py` → `assets/art/den.png`(24칸 다섯: 야광버섯 11×10·가시뿌리 덤불 17×14·묻힌 도토리 13×9·실 그물 16×13·드릴 16×13).
  `misc_k2_v1.png`·`misc_k3_v1.png` → `quests_ai.py` → `quests.png`(16칸 일곱). K3의 뒤 두 칸(깍정이 모자·촉촉한 흙)은 `charms_ai.py`가 쓴다.
- K2는 넷을 주문했는데 **여섯이 왔다**(짧은 갈대 토막·통째 깍정이가 덤) — 주문한 넷만 썼다.
- **실 그물**: 가닥이 한 블록(5px)이라 그대로 줄이면 끊기고, 4px 불리면 구멍이 메워져 크림색 원판이 됐다 → 1px만 불린다. 가닥마다 외곽선을 두르면 검은 그물이라
  외곽선 없이, 게임에서 조금 비치게(0.70~0.95).
- **야광버섯**: 빛나는 갓 둘레의 외곽선을 걷었다(반딧불과 같은 처방). 몸은 더하기 패스 안에서 보통 재질로 잠깐 바꿔 그린다(그림을 더하면 하얗게 탄다).
- **드릴**: 오른쪽을 보는 한 칸을 `draw_texture_ex`의 회전으로 나아가는 쪽에 맞추고, 0.03초마다 위아래를 뒤집는다 — 비스듬한 홈이 번갈아 뒤집혀 도는 것처럼 보인다.
- 다시 받은 장신구: 깍정이 모자는 옅은 황갈색 + 초록 잎이라 "갈색 무더기"에서 벗어났고(작게는 빵·호박처럼도 읽힌다), 촉촉한 흙은 잎 위의 흙 + 물방울이라 뜻이 읽힌다.
- ✦: K1·K3는 평소대로(n 1.05·1.04). K2는 잘려 와서 눈으로 자리를 보고 지웠다((981, 63), 배율 0.32 — 쓰지 않는 덤 칸 위였다).

## 시트 L — 고유 재주 셋 (2026-12-01)

재주 나무의 다른 칸은 그림을 받지 않고 "동작 그림 × 바뀌는 것"으로 그린다(`code-drawn-inventory.md` 8). 고유 재주 셋만 물건에 가까워 받는다.
마젠타 판(`ref_hub_style.png`). 받은 원본은 `sig_l_v1.png`, 칸은 18(그림 키 14쯤).

```
Draw three new small ability icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game:
BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors).
The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 14 pixels tall), so keep them SIMPLE and BOLD:
big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
The three must be easy to tell apart by SILHOUETTE, not only by color. Do NOT use purple.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, three icons well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no characters.
1. Venom claws: one mole digging mitt (soft brown) with three big thick cream claws pointing up, the claw tips coated in bright green poison, and one big bright green drop falling from the middle claw.
2. Thorn foot: one long white rabbit hind foot seen from the side, toes pointing right, with a thick green bramble vine with three big thorns sprouting from the ground right in front of the toes.
3. Splitting nut: one orange-brown acorn broken into TWO halves flying apart to the left and right, with a jagged zigzag break between them and the dark cap split in two.
```

### 받은 것(2026-12-01) — L
- `sig_l_v1.png` → `tools/art/sig_ai.py` → `assets/art/sig.png`(16칸 셋: 독 발톱 14×15·가시 발 13×15·갈라지는 열매 16×12). ✦는 바탕 위라 평소대로(n 1.02).
- 한 번에 썼다. 가시 발은 다리까지 길게 와서(프롬프트는 "발"만) 작게는 "흰 장화 + 덩굴"로 읽힌다 — 재주 칸에서는 이름이 같이 보인다.
