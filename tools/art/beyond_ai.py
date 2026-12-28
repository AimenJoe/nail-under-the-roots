"""바람 너머의 것(2장 M8) → `assets/art/beyond.png`(32×32 칸, 한 줄 — 여행자 아홉 칸 + 큰 것 넷 + 작은 것 넷).

실행: python3 tools/art/beyond_ai.py [출력 경로]

원본(마젠타 판, `docs/art/ch2-beyond-prompts.md` 4, ✦ 지움):
- `sources/ai/sprites/travelers_v1.png` — 줄에 걸린 여행자 셋(겨울잠쥐 · 고슴도치 · 밭쥐), 3×3: 줄에 감겨 매달림 / 풀려 섬 / 앉아 쉼
- `sources/ai/sprites/beyond_big_v1.png` — 빈 말뚝 · 줄 감은 말뚝 · 줄에 걸린 것 더미 · 바람막이 돌 · 줄다리 한끝. 줄다리 한끝은
  옮기지 않는다(0486): 그림은 줄을 그물처럼 엮은 다리인데 게임의 줄다리(0440)와 B-8 일러스트는 널빤지 다리다.
- `sources/ai/sprites/beyond_small_v1.png` — 매듭 끈 · 여행자 짐 셋(막대 봇짐 · 만 담요 · 엮은 배낭) · 씨앗 셋(갓털 · 날개 ·
  도꼬마리) · 푸른 깃. 씨앗 셋과 깃은 옮기지 않는다(0486): 줄 끝 씨앗 여섯(0464)은 5~8px 코드 그림인데 받은 갓털·날개 씨는
  그 크기에서 흰 공·금빛 막대로 읽혔고 색으로 가르게 고친 것(0467~0469)을 되돌린다, 도꼬마리는 여섯 가운데 자리가 없다,
  깃은 장신구 그림(`charms.png`)이 이미 있다.

칸(`art::BEYOND_*`): 여행자 `k`(0~2)의 칸 = `k * 3` + 0 매달림 · 1 섬 · 2 앉음. 모두 칸 바닥에 앉는다(발 자리 = 칸 아래 가운데) —
매달린 칸도 같다(게임이 줄 밑에 그 칸의 머리를 맞춘다, `BEYOND_SIZE`의 키로). 한 여행자의 세 칸은 선 칸의 키에 맞춘 같은
배율로 줄인다. 매달린 칸 위의 줄·선 칸 발밑에 풀린 줄 고리는 상자 밖에 둔다(줄은 게임이 그린다) — 상자 안에 남은 고리 토막은
떨어진 조각이라 `tidy`가 버린다. 언덕의 것(`hill_ai.py`)과 같은 길: 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
여행자 뒤의 칸(`art::BEYOND_POST`~, 0486): 9 빈 말뚝 · 10 줄 감은 말뚝(둘은 같은 배율 — 같은 말뚝) · 11 줄에 걸린 것 더미 ·
12 바람막이 돌 · 13 매듭 끈 · 14~16 여행자 짐(겨울잠쥐 봇짐 · 고슴도치 담요 · 밭쥐 배낭 — 털빛과 같은 살구·녹·밀).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 32, 31
SRC = HERE / "sources" / "ai" / "sprites"
# 선 칸의 외곽선 안 키: 포포(24)의 4분의 3 — 16으로는 얼굴(눈·주둥이)이 뭉개졌다.
STAND_H = 18
# 여행자마다 (매달림, 섬, 앉음) 상자.
TRAVELERS = [
    ("dormouse", (95, 52, 290, 305), (80, 350, 295, 552), (80, 648, 290, 838)),
    ("hedgehog", (475, 68, 655, 272), (478, 362, 655, 552), (478, 655, 662, 838)),
    ("vole", (868, 72, 1022, 298), (866, 368, 1038, 552), (846, 668, 1028, 838)),
]
POSES = ("caught", "stand", "sit")
# 여행자 뒤의 칸: (원본, 원본 한 블록 px, [(무리의 기준 이름, 외곽선 안 키, [(이름, 상자)])]) — 같은 무리는 같은 배율.
THINGS = [
    ("beyond_big_v1.png", 16, [
        ("post", 18, [("post", (96, 112, 320, 432)), ("post_tied", (496, 112, 752, 432))]),
        ("clump", 13, [("clump", (848, 160, 1200, 400))]),
        ("rock", 13, [("rock", (1264, 128, 1600, 416))]),
    ]),
    ("beyond_small_v1.png", 9, [
        ("cord", 8, [("cord", (54, 188, 244, 378))]),
        ("bundle", 10, [("bundle", (333, 189, 532, 378))]),
        ("blanket", 8, [("blanket", (621, 207, 820, 360))]),
        ("backpack", 10, [("backpack", (926, 188, 1089, 378))]),
    ]),
]


def things():
    cells = []
    for f, block, groups in THINGS:
        for ref, h, items in groups:
            frames = dict(items)
            spr = convert(Spec(sources=[Source(SRC / f, frames, groups=dict.fromkeys(frames, ref), tidy=0.02,
                                               strip=block)],
                               palette_ref=(0, ref), body_h=h))
            cells += [seat(spr[name], CELL, FOOT) for name, _ in items]
    return cells


def build():
    sheet = np.zeros((CELL, CELL * len(TRAVELERS) * len(POSES), 4), np.uint8)
    for k, (_, *boxes) in enumerate(TRAVELERS):
        frames = dict(zip(POSES, boxes))
        spr = convert(Spec(sources=[Source(SRC / "travelers_v1.png", frames, groups=dict.fromkeys(frames, "stand"),
                                           tidy=0.15, strip=8, pink=True)],
                           palette_ref=(0, "stand"), body_h=STAND_H))
        for p, pose in enumerate(POSES):
            c = k * len(POSES) + p
            sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[pose], CELL, FOOT)
    return np.concatenate([sheet, *things()], axis=1)


def sizes(img):
    """칸마다 그림의 (너비, 키) — `art::BEYOND_SIZE`."""
    out = []
    for i in range(img.shape[1] // CELL):
        ys, xs = np.nonzero(img[:, i * CELL:(i + 1) * CELL, 3] > 0)
        out.append((int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1)))
    return out


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/beyond.png"
    img = build()
    Image.fromarray(img, "RGBA").save(out)
    print(out, sizes(img))
