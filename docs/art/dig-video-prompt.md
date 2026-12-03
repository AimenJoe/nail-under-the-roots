# 파 내려가기 영상 프롬프트(0327)

사장(2026-12-03): "땅파고 내려가는 애니메이션도 이제 gif로 받으면 더 예쁘게 나올 듯". 지금 땅 단면 전환(`draw_descent`)의
파 내려가기는 코드 그림(`tools/art/dig.py`, 32칸 × 16칸 — 긁기 여섯 · 고개 들어 보기 · 윙크 · 한 바퀴 여덟)이다. 걷기·치기·쓰러짐처럼
영상에서 칸을 뽑는다(0308 — 16:9 첫 칸 + "카메라·비율 유지" 한 줄을 붙이면 지켜졌다).

## 1. 첫 칸(나노바나나)
새 대화에서 `tools/art/sources/ai/sprites/nail_v5_a.png`(Naïl 원본 — 생김새)와 `tools/art/sources/ai/sprites/ref/ref_dig_pose.png`
(카메라·자세 — 머리가 아래, 등이 위) 두 장을 붙이고:

```
Using the first image only for the character's look (brown mole, pink hands and feet, cream claws, orange scarf)
and the second image only for the camera and pose, draw ONE frame: the same mole seen from straight above,
from behind, head pointing down toward the bottom of the image, digging into the soil. Its back, rump, short tail
and the soles of its back feet face the viewer; the face is not visible. Both front paws are at the sides of the
shoulders, scooping soil. Pixel art in the same style and block size as the first image, dark plum outline.
The mole is centered and takes about one third of the image height. Background: flat dark brown soil
(#3A2E26), no texture, no text, no shadows, no effects. Aspect ratio 16:9.
```
받은 것은 `tools/art/sources/ai/sprites/dig_first_v1.png`.

## 2. 영상(첫 칸에서)
위 그림을 첫 칸으로 두고:

```
Keep the camera fixed, straight above. Keep the mole's size, proportions and pixel art style exactly as in the first
frame. The mole digs down into the soil: its front paws scoop fast, left and right, throwing small clumps of soil up
and back; then it stops, turns its head to look up at the camera and winks once; then it spins around its body axis
like a corkscrew and sinks into the ground, head first, until only the tail tip is visible. Plain dark soil
background, no camera movement, no zoom, no extra objects, no text. 3 to 4 seconds.
```
- 받은 GIF·MP4는 `tools/art/sources/ai/sprites/dig_nail_v1.gif`로. Claude가 칸을 뽑아(걷기처럼 눈·외곽선은 `nail_ai.py`의 도장·`tinted_outline`)
  `dig.png` 줄 0을 바꾼다. 모모·도토는 Naïl 것이 자리를 잡은 뒤 같은 틀로(첫 칸의 첫째 그림만 `momo_v2.png`·`doto_v1.png`로).
- 털빛 꾸미기는 걷었다(0272) — 지금 `dig.png`의 줄 1~3(털빛)은 게임이 읽지 않는다. 새 시트는 Naïl·모모·도토 세 줄만 만들고
  `characters.rs`의 `dig_row`를 0·1·2로 옮긴다(털빛 줄의 그림·영상은 받지 않는다, 사장 2026-12-03).
- 바뀌어 나오기 쉬운 것: 카메라가 옆으로 돈다(→ "no camera movement" 그대로, 첫 칸을 꼭 붙인다), 얼굴이 처음부터 보인다(→ 첫 칸이 뒷모습인지),
  끝에 구멍만 남고 몸이 사라진다(→ 꼬리 끝까지 — 마지막 칸은 코드의 흙 덮기가 맡는다).

## 받은 것(2026-12-03)
- Naïl: `tools/art/sources/ai/sprites/dig_nail_v1.gif`(30칸·10fps) → `tools/art/dig_ai.py` → `assets/art/dig_nail.png`. `dig.png`는 털빛 줄을 빼 Naïl·모모·도토 세 줄(모모 1·도토 2). 넣은 자리·박자는 결정 0327 11.
