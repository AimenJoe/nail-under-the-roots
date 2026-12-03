# 소품 새 그림 프롬프트(0222)

새 대화에서 `tools/art/sources/ai/sprites/ref/ref_props.png` 한 장만 붙이고 아래를 넣는다. 받은 원본은 `tools/art/sources/ai/sprites/props_v1.png`로.

```
Redraw the six small objects in the attached image (to the right of the small mole) as a pixel art sprite sheet for
a cute top-down action game. Keep their shapes and colors, but make them look like nice pixel art props.

Use the attached image for size: draw each object as big as it is there, next to the small mole, same pixel block size.

3 columns x 2 rows, 6 objects, each well separated, solid magenta background (#FF00FF), no text, no grid lines,
no shadows, no effects. Seen from a top-down 3/4 view, light from top-left, dark plum 1px outline around each object.
Every breakable object (1-4) has one bright zigzag crack down its middle, so the player sees it can be broken.
1. a small brown dirt mound with two pebbles
2. a reddish root gall (a knobby lump) wrapped by a dark root
3. a pile of three grey stones
4. a pale lilac ball of silk thread with a few purple threads around it
5. a small wooden treasure chest, closed, with a gold latch
6. the same chest, opened (lid up, dark empty inside)
```

## 2. 물길 굴의 부술 것(0275 P3) — 하나만 (쓰지 않음: 사장이 Sunnyside 시안 D를 골라 `Breakable::RiverStone`으로, 2026-11-03)
새 대화에서 `tools/art/sources/ai/sprites/props_v1.png`(지금 소품 원본, 그림체·크기 참고) 한 장만 붙이고 아래를 넣는다. 받은 원본은 `tools/art/sources/ai/sprites/props_water_v1.png`로(Claude가 ✦를 지우고 `props_ai.py`에 일곱째 칸으로 넣는다). 들어오기 전에는 심층 돌무더기를 쓴다.

```
Using the attached sprite sheet only as a style and size reference, draw ONE new breakable object for the same
cute top-down pixel art game: a small pile of three wet, rounded river stones in cool blue-grey, with a patch of
teal-green moss on top and one tiny pale snail shell tucked between the stones. Draw it about as big as the
grey stone pile (the third object) in the attached sheet, with the same pixel block size, the same dark plum 1px
outline and the same top-down 3/4 view with light from the top-left. Like the other breakable objects, it has
one bright pale-yellow zigzag crack down its middle so the player sees it can be broken. Make it look wet: a few
small bright highlights on the stones, no water around it. One object only, centered, on a solid magenta
background (#FF00FF), no text, no grid lines, no shadows, no effects. Aspect ratio 1:1.
```
- 바뀌어 나오기 쉬운 것: 금이 노랑이 아니라 하양(→ "pale-yellow zigzag crack like the other objects"), 물웅덩이를 그려 넣음(→ "no water around it"), 외곽선이 검정(→ "dark plum outline").

## 3. 부술 것 다시(0327, 사장 2026-12-03 "아이템 획득 가능한 부숴지는 오브젝트 그림 다시 받아야 할 것 같다")
지금 그림(`props_v1.png`)은 금 하나로만 "깨진다"를 말하고, 안에 무엇이 들었는지는 말하지 않는다. 물길 굴 것은 팩 돌을 런타임에 고쳐 써서
우리 그림이 아니다. 다섯을 한 장에, **한 블록 = 게임의 한 점**이 되게 받는다(KB `reference/assets/agent-sprite-forge-small-sprite-lessons.md` —
글로 크기를 말하면 두 배쯤 잘게 온다, 크게 키운 게임 스프라이트를 자로 둔다).

새 대화에서 `tools/art/sources/ai/sprites/ref/ref_props_v2.png`(게임 속 Naïl을 10배로 키운 것 — 크기 자) 한 장만 붙이고 아래를 넣는다.
받은 원본은 `tools/art/sources/ai/sprites/props_v2.png`로(Claude가 ✦를 지우고 `props_ai.py`에 넣는다).

```
The small mole on the left of the attached image is a game sprite enlarged 10 times: each square block is one
game pixel. Next to it, draw five small breakable objects for the same cute top-down pixel art game, with exactly
the same block size as the mole (one block = one pixel, no smaller detail). Each object is about as tall as the
mole's head and body together (about 18 to 22 blocks wide), sitting on the same ground line as the mole.

Top-down 3/4 view, light from the top-left, a dark plum 1px outline (one block) around each object, flat colors with
2-3 shades, no anti-aliasing, no gradients. Every object must say two things at a glance:
- "I break": one bright pale-yellow zigzag crack down its middle.
- "something is inside": a small warm glint peeking out of the crack (one or two blocks of soft yellow-white light),
  and one tiny clue of what is inside showing at the edge (a red berry, a green seed, a firefly speck).
Give each a clear, chunky silhouette that is different from the others.

1. a dirt mound with two pebbles and a sprout on top (meadow)
2. a knobby reddish root gall wrapped by a dark root (roots)
3. a pile of three grey stones, the top one cracked (deep cave)
4. a pale lilac ball of silk thread with a few purple threads hanging (silk cave)
5. three wet, rounded blue-grey river stones with teal-green moss and small bright wet highlights, no water around (water cave)

Keep the mole as it is. Five objects in one row to the right of the mole, well separated, solid magenta background
(#FF00FF), no text, no grid lines, no shadows, no effects. Aspect ratio 16:9.
```
- 바뀌어 나오기 쉬운 것: 블록이 잘게(→ "exactly the same block size as the mole" 한 번 더), 금이 하양(→ "pale-yellow"),
  외곽선이 검정(→ "dark plum"), 안의 것이 크게 쏟아져 나옴(→ "only one tiny clue at the edge").
- 받으면: `props_ai.py`의 `PROPS`를 다섯 + 상자 둘로(칸 순서 `art::PROP_*`에 물길 돌 한 칸을 더한다), `draw_river_stone`의 팩 돌 고치기를 걷는다.
