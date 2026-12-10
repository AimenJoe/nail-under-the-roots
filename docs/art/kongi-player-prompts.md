# 콩이 플레이어 그림 — 나노바나나 프롬프트(0372)

콩이를 고를 수 있는 넷째 캐릭터로 만들면서(0372) 그림은 있는 것으로 대신해 두었다. 받을 것은 다섯 가지다.
각 프롬프트는 **새 대화**에서 **통째로** 붙여 넣는다(바꿔 넣을 자리 없음 — 사장 2026-12-03).
받은 원본은 적힌 이름으로 `tools/art/sources/ai/...`에 두면 Claude가 ✦를 `strip_logo.py`로 지우고 게임 칸으로 옮긴다.

**받음(2026-12-10): 1~6 모두** — 넣은 자리는 `docs/decisions/0372` "받은 그림".

| # | 무엇 | 지금(대역 — 받은 것은 "받음") | 받을 이름 |
|---|---|---|---|
| 1 | 콩이 박치기·모으기·반쯤 말기 다섯 칸 | 받음 → `kongi.png` 칸 12~16 | `sprites/kongi_player_v1.png` |
| 2 | 파 내려가기 영상(첫 칸 + 영상) | 받음 → `dig_kongi.png`(첫 칸 원본은 받지 않았다 — 영상만) | `sprites/dig_kongi_first_v1.png` → `sprites/dig_kongi_v1.gif` |
| 3 | 무기 다섯 아이콘(투구) | 받음 → `gear.png` 칸 15~19 | `sprites/gear_g5_v1.png` |
| 4 | 고유 재주 "울리는 머리" 아이콘 | 받음 → `sig.png` 넷째 칸 | `sprites/sig_kongi_v1.png` |
| 5 | 콩이의 끝 장면 일러스트 | 받음 → `assets/art/illust/kongi_beyond.png`(앨범 일러스트 칸) | `illust/kongi_beyond.png` |
| 6 | 콩이 장신구 셋 아이콘(시트 H5) | 받음 → `charms.png` 칸 24~26 | `sprites/charm_h5_v1.png` |

---

## 1. 콩이 플레이어 칸 다섯(박치기 셋·모으기·반쯤 말기)

붙일 그림: ① `tools/art/sources/ai/sprites/kongi_v2.png`(지금 콩이 시트 — 생김새·크기·점 크기) ② `tools/art/sources/ai/sprites/ref/ref_redo_style.png`(그림체 판)

서기·걷기 넷·공 둘·맞음·쓰러짐은 지금 시트에 있어 그대로 쓴다. 없는 것은 머리로 들이받는 칸이다.

```
The first attached image is the sprite sheet of Kongi, a small chubby three-banded armadillo with a sand-colored domed shell (three clear bands across the middle, a separate head shield and tail shield), big upright ears with pink insides, a pointy face with a pink snout, a pale belly and short sturdy legs with claws. The second attached image is only a style reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left): do not draw those animals.

Draw FIVE new frames of the SAME armadillo for a cute top-down action game, in exactly the same size, the same pixel block size, the same colors and the same outline as the standing sprite in the first image. 3/4 top-down view facing RIGHT, exactly like the frames in the first image. 1 row x 5 frames, evenly spaced, all feet on the same ground line. Solid magenta background (#FF00FF), no text, no shadows, no effects, no motion lines.
1. Headbutt wind-up: body pulled back, back legs bent, head lowered so the sand-colored head shield points forward like a ram, ears laid back.
2. Headbutt hit: body lunging far forward and stretched long, head shield thrust forward at the front, back legs pushing off, ears streaming back.
3. Headbutt follow-through: front feet planted, head shield still forward but lower, body settling back, a small happy squint.
4. Charging up: feet planted wide and low, head shield lowered, shell raised and tense, as if about to ram something very hard.
5. Half curled: halfway between standing and a ball, head and tail tucked in toward the belly, the shell bands curving over, legs still visible underneath.
Keep the head shield, ears and shell bands the same in every frame; only the pose changes.
```

- 들어갈 곳: `kongi.png` 돌아온 줄 끝 칸(`kongi_ai.py`), 렌더는 `render/actors.rs` 콩이 칸 고르기(지금 박치기 = `F::AIR`).
- 생김새 글은 스프라이트 `kongi_v2.png`(모래색 등딱지)를 따른다 — 일러스트 시트 `sheet_kongi.png`(분홍 몸·올리브 회색 등딱지)와 색이 다르니 섞지 않는다.
- 바뀌어 나오기 쉬운 것: 귀가 짧아진다(→ 첫 그림을 꼭 붙인다), 공처럼 다 말린다(5번은 "halfway" 그대로), 칸마다 크기가 다르다(→ "same size" 문장).

## 2. 파 내려가기 영상

Naïl·모모·도토와 **같은 차례**(파 들어감 → 고개 들어 봄·윙크 → 돌아섬 → 뱅글뱅글 → 가라앉음)여야 `render/descent.rs dig_frame`의 칸 묶음을 그대로 쓴다. 카메라·크기는 Naïl 영상의 첫 칸에 맞춘다.

### 2-1. 첫 칸(나노바나나, 새 대화)
붙일 그림: ① `tools/art/sources/ai/sprites/kongi_v2.png`(생김새) ② `tools/art/sources/ai/sprites/ref/ref_dig_nail_first.png`(카메라·크기·자세)
```
Using the first image only for the character's look and the second image only for the camera, size and pose, draw ONE frame: the same pose as the mole in the second image, but drawn as the armadillo from the first image. Seen from straight above, from behind, head pointing down toward the bottom of the image, digging into the soil, both front paws at the sides of the shoulders scooping soil. Its sand-colored domed shell with three clear bands across the middle, the tail shield and the soles of its back feet face the viewer; the tips of its big ears show at the front of the shell; the face is not visible. Same body size and position as the mole in the second image. Pixel art in the same style and block size as the first image, dark plum outline. Background: flat dark brown soil (#332921), no texture, no text, no shadows, no effects. Aspect ratio 16:9.
```

### 2-2. 영상(받은 첫 칸을 첫 프레임으로)
```
Keep the camera fixed, straight above. Keep the armadillo's size, proportions and pixel art style exactly as in the first frame. The armadillo digs down into the soil: its front paws scoop fast, left and right, throwing small clumps of soil up and back; then it stops, turns its head to look up at the camera and winks once; then it spins around its body axis like a corkscrew and sinks into the ground, head first, until only the tail tip is visible. Plain dark soil background, no camera movement, no zoom, no extra objects, no text. 3 to 4 seconds.
```
- 들어갈 곳: `tools/art/dig_ai.py` 표 `CLIPS`에 한 줄 → `dig_kongi.png`, 캐릭터 표의 `dig`를 `Some(3)`으로.
- 바뀌어 나오기 쉬운 것: 공처럼 말려 버린다(→ 파는 동안은 말지 않는다 — 다시 받을 때 "it does not curl into a ball"을 끝에 붙인다).

## 3. 무기 다섯 아이콘(시트 G5 — 투구)

붙일 그림: `tools/art/sources/ai/sprites/ref/ref_hub_style_blue.png`(파란 판 — 버섯갓의 붉은빛·달팽이의 보랏빛이 마젠타 바탕과 섞이지 않게)

칸 번호 = 무기 번호: 15 나무껍질 투구(시작) · 16 새싹 머리띠 · 17 달팽이 투구 · 18 돌 투구 · 19 버섯갓 투구.
```
Draw five new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is ONE small helmet for a little armadillo's head, seen from the side, front pointing right. The five must be easy to tell apart by SILHOUETTE, not only by color.
Background: solid pure BLUE (#0000FF), exactly like the attached image.
One row, five icons well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No heads, no characters, no ground.
1. Bark helmet: a simple rounded cap made of one curved piece of brown tree bark, with two thick darker bark ridges across it. The plain basic one.
2. Sprout headband: a thick pale-green woven band in a ring, with ONE big round young leaf standing up from the top.
3. Snail-shell helmet: a big round lavender-and-cream snail shell with one thick spiral, sitting low and wide, much wider than tall.
4. Stone helmet: a heavy, blocky grey stone helm with a flat top and a thick square brow ridge, chipped at one corner. Clearly the heaviest.
5. Mushroom-cap helmet: a soft dome of a red-orange mushroom cap with three big round cream spots and a short cream rim underneath.
```
- 들어갈 곳: `tools/art/gear_ai.py`의 `ITEMS`에 다섯 줄(15~19) → `gear.png`, `art::GEAR_H`의 그 칸을 0에서 키로.

## 4. 고유 재주 "울리는 머리" 아이콘(시트 L 넷째)

붙일 그림: `tools/art/sources/ai/sprites/ref/ref_hub_style.png`(마젠타 판)
```
Draw one new small ability icon in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

This icon is shown VERY SMALL in the game (about 14 pixels tall), so keep it SIMPLE and BOLD: big chunky shapes, at most 4 colors, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: the icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick. Do NOT use purple.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image. No text, no shadows, no glow, no sparkles.
The icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the object. No characters.
Ringing head: one sand-colored armadillo head shield (a rounded, banded shield shape) striking down onto a flat brown slab of ground, with a big jagged crack in the ground under it and two thick curved shock arcs, one on each side, bursting up from the crack.
```
- 들어갈 곳: `tools/art/sig_ai.py`의 `ITEMS`에 넷째 줄 → `sig.png`, `art::SIG_*`에 콩이 칸.

## 5. 콩이의 끝 장면 `kongi_beyond` — 16:9 (640×360)

콩이로 가장 깊은 곳에 닿았을 때(`cutscene::ending_kongi`, 글 `kend_*`). 받음(2026-12-10).
첨부: ① `sheet_kongi.png` ② `sheet_halmae.png`(레포에 두지 않는다 — `python3 tools/art/ref_pack.py <폴더>`가 만든다, 0124). 공통 스타일·세계 규칙·콩이·할매 글(`nano-banana-prompts.md` 1~3)을 이미 붙여 두었다:
```
Purpose: a full-screen story cutscene illustration for "Naïl: Under the Roots", a cozy top-down pixel-art action game about a baby mole who travels down through the roots of a dying great tree to calm a lonely old neighbor. The mood is tender and a little lonely, never scary; there are no villains.
Style: high-quality 2D pixel art like a cutscene from a 16-bit era console game. Chunky, clean pixel clusters, crisp hard pixel edges, and solid flat color bands with 3 to 5 shades per material. Characters are outlined in dark plum (#2B1D2A), about two pixels thick. Soft light comes from the upper left. A warm, muted, earthy limited palette of browns, moss greens, dusky lavender and soft gold, with saturated violet kept only for the threads. Cute, round animal characters with big gentle eyes.
Layout: a landscape game screen. Faces and important things sit in the upper two-thirds; the bottom third is calm, simple ground or shadow, because a dialogue box covers it. The picture is a clean, wordless illustration that fills the frame edge to edge.
World rules: The violet threads belong to Halmae, an ancient and lonely fungus grandmother who is afraid of being left alone. They are thin, softly glowing violet strands that wrap around tree roots. Tree roots are always brown wood, never purple; the violet threads only coil around them. Animals bound by the threads have small glowing eyes: red for the field mice, green for Momo the rabbit, amber for Doto the squirrel, and pale sky blue for Kongi the armadillo. When an animal is freed, its eyes return to their own gentle dark color and the threads loosen, fall away, and fade to white or sparkle.
Kongi (first attached image): a small, chubby, cute armadillo with a soft pink face, belly and limbs, a domed banded grey shell on his back and a grey head plate, a long rounded pink snout, two tall pink ears, small gentle dark eyes and rosy cheeks. Match the attached character sheet of Kongi.
Halmae (second attached image): an enormous, ancient fungus grandmother, a soft white cotton-like mycelium mound crowned with a cluster of tan mushroom caps, with a kind old face: closed eyes, rosy cheeks and a small smile. Her threads spread out in every direction, white with violet mixed in. Match the attached character sheet of Halmae.
Scene: The deepest place, seen from just inside the great stone door. The door stands wide open behind Kongi on the left edge of the picture, and warm golden light from the passage behind it spills in across the floor. Ahead, in the soft darkness on the right, Halmae's threads, white with some violet, hang from the roots and cling to them like small hands that do not want to let go; far back, the faint, gentle glow of Halmae's mound can be seen, sleeping. Kongi stands in the middle, fully uncurled, small and calm, looking up at the clinging threads with soft, understanding eyes; his own gentle dark eyes, no glow. The light from the open door rims his shell and ears; his pink face and belly are clearly visible, he is not a dark silhouette. Kongi is about a third of the image height and his feet stand above the bottom quarter of the image; the bottom quarter is plain dark floor, because a text box covers it. Recognition and empathy: he understands why they held on. A clean, wordless illustration that fills the frame edge to edge. Aspect ratio 16:9.
```
- 들어갈 곳: `tools/art/ai_illust.py` `AI_SCENES`에 한 줄 + `Illust::KongiBeyond`(앨범 칸), `ending_kongi`·`release_preview`의 `KongiDoor`를 바꾼다.

## 6. 콩이 장신구 셋 아이콘(시트 H5, 2026-12-10)

붙일 그림: `tools/art/sources/ai/sprites/ref/ref_hub_style.png`(마젠타 판 — 셋 다 분홍·보라가 없다)

칸 번호 = 장신구 번호(`equipment::CHARMS`): 24 콩깍지 · 25 나무 바퀴 · 26 모래 주머니. 효과는 `docs/decisions/0372` "콩이 장신구 셋".
```
Draw three new small item icons in EXACTLY the same pixel art style as the attached sprites (a cute top-down action game: BIG chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE reference: do not redraw them.

These icons are shown VERY SMALL in the game (about 13 pixels tall), so keep them SIMPLE and BOLD: big chunky shapes, at most 4 colors each, one bright highlight, a thick clear silhouette, NO thin lines, NO tiny details, NO texture.
Use very large pixel blocks: each icon is only about 20 blocks wide, and EVERY part of it is at least 3 blocks thick.
Each icon is a small lucky charm that a little armadillo would carry. The three must be easy to tell apart by SILHOUETTE, not only by color.
Do NOT use pink or purple in any of the items.
Background: solid pure MAGENTA (#FF00FF), exactly like the attached image.
One row, three items well separated, no text, no shadows, no glow, no sparkles.
Every icon must be a COMPLETE closed shape with the dark outline all the way around it. Nothing may touch or be cut off by the image edge.
IMPORTANT: draw ONLY the objects. No ground, no hands, no characters.
1. Bean pod: one plump bright-green bean pod, gently curved like a smile, split open along the top so three big round pale-green beans show inside.
2. Little wooden wheel: one round light-brown wooden wheel, like a toy cart wheel, with a thick rim, a round hub in the middle and four thick straight spokes.
3. Sand pouch: one small heavy sack of tan burlap, bulging and sagging at the bottom, its top tied shut with a thick dark-brown cord that sticks up in two short ears.
```
- 들어갈 곳: `tools/art/charms_ai.py`의 표에 세 줄 → `charms.png` 칸 24~26, `art::CHARM_H`의 그 칸을 0에서 키로.
- 콩깍지의 콩 셋·바퀴살 넷이 가늘게 오면 `charms_ai.twine`처럼 줄이기 전에 불린다.
