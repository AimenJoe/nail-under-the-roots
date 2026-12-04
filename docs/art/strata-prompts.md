# 땅 단면(내려가는 전환) 그림 프롬프트

사장(2026-12-03): "땅속 배경도 좀 사실적인 픽셀풍으로 그릴 수 있나? 너무 직선으로 찍 그려놓은 것 같네". 지금 단면(`render/descent.rs draw_descent`)은
코드 그림이다 — 4m 띠를 한 색으로 칠하고 경계는 1px 줄, 뿌리는 1px 사인 곡선, 장식은 흩뿌린 점(0156). 코드로는 "설명 그림"을 벗기 어렵다
(KB `guides/pixel-art-without-an-artist.md` "ppt 같다"). 다른 그림처럼 나노바나나 원본에서 만든다.

## 무엇을 받나
깊이 지대 넷의 **이어 붙는 무늬(위아래·좌우로 이음매 없이)** + 땅 위 띠 하나. 게임은 무늬를 깊이에 따라 위로 흘리고 지대 사이는 섞는다.
판 굴·윙크·어둠 마스크·깊이 숫자는 코드 그대로.

| 그림 | 깊이 | 받을 파일 |
|---|---|---|
| ① 땅 위 띠(좌우만 이음) | 0 m | `tools/art/sources/ai/strata/surface_v1.png` |
| ② 겉흙 | 0~30 m | `tools/art/sources/ai/strata/topsoil_v1.png` |
| ③ 뿌리 흙 | 30~60 m | `tools/art/sources/ai/strata/roots_v1.png` → 다시 받음 `roots_v2.png` |
| ④ 검은 바위 | 60~100 m | `tools/art/sources/ai/strata/rock_v1.png` |
| ⑤ 가장 깊은 곳 | 100 m~ | `tools/art/sources/ai/strata/deep_v1.png` → 다시 받음 `deep_v2.png` |

붙일 그림(다섯 다 같은 것): `tools/art/sources/ai/sprites/ref/ref_strata_style.png` — 타이틀 원본(`illust/title.png`)의 땅 단면 부분(그림체·점 크기).
각 프롬프트는 새 대화에 그대로 붙여 넣는다(바꿔 넣을 자리 없음).

## ① 땅 위 띠
```
Using the attached image only for the pixel art style, block size and colors, draw a side-view cross-section strip of the ground surface: the top 30% of the image is flat solid magenta (#FF00FF) with nothing in it, then an uneven grass edge with small tufts and a few tiny flowers, then crumbly brown topsoil (#6B4A2E) with small pebbles and thin rootlets that fills the rest of the image down to the bottom edge. The strip must tile seamlessly left to right: the left edge continues exactly into the right edge. Flat even lighting, no vignette, no shadows at the edges, no sky, no horizon, no trees, no animals, no text, no logo. Pixel art with crisp square pixels, same block size as the attached image. Aspect ratio 16:9.
```

## ② 겉흙 (0~30 m)
```
Using the attached image only for the pixel art style, block size and colors, draw a seamless tileable texture of underground soil seen from the side as a cross-section, filling the whole image: loose brown topsoil in uneven horizontal layers (#6B4A2E, #5E4029, #4A3021) with soft wavy layer boundaries that are never straight lines, small rounded pebbles with lit tops, fine hair-like rootlets, one or two earthworms, a few tiny fossil shells, crumbly texture. The texture must tile seamlessly in both directions: the left edge continues into the right edge and the top edge continues into the bottom edge. Flat even lighting, no vignette, no frame, no surface, no sky, no animals, no text, no logo. Pixel art with crisp square pixels, same block size as the attached image. Aspect ratio 1:1.
```

## ③ 뿌리 흙 (30~60 m)
```
Using the attached image only for the pixel art style, block size and colors, draw a seamless tileable texture of deep soil seen from the side as a cross-section, filling the whole image: dark packed earth (#4A3021, #3E2A1E) crossed by thick gnarled tree roots that twist, branch and taper as they run through the frame, a few roots loosely wrapped with thin faintly glowing purple threads like in the attached image, rounded stones half buried in the soil, wavy layer boundaries that are never straight lines. The texture must tile seamlessly in both directions: the left edge continues into the right edge and the top edge continues into the bottom edge (roots that leave one edge come back in at the opposite edge). Flat even lighting, no vignette, no frame, no trunk, no surface, no animals, no text, no logo. Pixel art with crisp square pixels, same block size as the attached image. Aspect ratio 1:1.
```

## ④ 검은 바위 (60~100 m)
```
Using the attached image only for the pixel art style, block size and colors, draw a seamless tileable texture of deep underground rock seen from the side as a cross-section, filling the whole image: dense dark rock strata (#36261F, #2C221F, #241F29) in slightly tilted cracked layers, large boulders with softly lit top edges and dark undersides, thin seams of grey clay between the layers, a few thin dry roots reaching down into the cracks, rough uneven boundaries that are never straight lines. The texture must tile seamlessly in both directions: the left edge continues into the right edge and the top edge continues into the bottom edge. Flat even lighting, no vignette, no frame, no cave opening, no animals, no text, no logo. Pixel art with crisp square pixels, same block size as the attached image. Aspect ratio 1:1.
```

## ⑤ 가장 깊은 곳 (100 m~)
```
Using the attached image only for the pixel art style, block size and colors, draw a seamless tileable texture of the deepest ancient rock seen from the side as a cross-section, filling the whole image: very dark blue-violet stone (#1E1A26, #14121C) in heavy rough blocks with faint cold highlights on their edges, small clusters of pale blue glowing mushrooms tucked in a few crevices, a few tiny crystal shards, thin purple threads stretched between the rocks like a loose web. Mostly dark with only a few small glowing points. The texture must tile seamlessly in both directions: the left edge continues into the right edge and the top edge continues into the bottom edge. Flat even lighting, no vignette, no frame, no cave opening, no animals, no text, no logo. Pixel art with crisp square pixels, same block size as the attached image. Aspect ratio 1:1.
```

## 받은 뒤(Claude)
- `strip_logo.py`로 ✦ 로고를 지우고, `pxl.py snap --find`로 점 격자를 재서 게임 1px = 원본 한 점으로 줄인다(무늬 한 장 ≈ 200px 안팎).
  이음매가 남으면 끝 몇 줄을 반대쪽과 섞어 잇는다.
- ①은 마젠타를 지워 하늘(코드의 저녁 하늘) 위에 얹는다.
- 깊이마다 무늬를 고르고, 지대 사이는 디더(2×2 바둑판)로 몇 m에 걸쳐 바꾼다 — 반투명 섞기는 탁해진다(KB "반투명 섞기는 올리브색").
- 지금 코드의 띠·줄·흩뿌린 장식은 걷고, 판 굴 기둥은 가장자리를 들쭉날쭉하게(무늬 위에 어둡게).

## 받은 것(2026-12-03)
- 다섯 장 v1을 받았고, ③ 뿌리 흙·⑤ 가장 깊은 곳은 다시 받았다(`roots_v2.png`·`deep_v2.png`) — 첫 판은 큰 뿌리 덩어리 하나가 화면에
  나란히 두 번, 가장 깊은 곳은 그림 안이 4분의 1 조각의 2×2 되풀이(100px마다 같은 버섯)였다. 다시 받을 때 프롬프트에 더한 것:
  "many … roots spread evenly over the whole image — no single big root cluster, no focal point", "Every part of the image should look
  equally busy", "Do not build the image out of smaller repeated copies of the same pattern", "no dark band along the top or bottom"(뿌리),
  "rough blocks of many different sizes and shapes — not a regular grid", "only two or three small clusters … at irregular places"(깊은 곳).
- 변환·게임 쪽은 0327 17.

