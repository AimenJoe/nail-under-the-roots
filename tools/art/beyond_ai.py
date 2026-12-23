"""바람 너머의 것(2장 M8) → `assets/art/beyond.png`(32×32 칸, 한 줄).

실행: python3 tools/art/beyond_ai.py [출력 경로]

원본(마젠타 판, `docs/art/ch2-beyond-prompts.md` 4, ✦ 지움):
- `sources/ai/sprites/travelers_v1.png` — 줄에 걸린 여행자 셋(겨울잠쥐 · 고슴도치 · 밭쥐), 3×3: 줄에 감겨 매달림 / 풀려 섬 / 앉아 쉼

칸(`art::BEYOND_*`): 여행자 `k`(0~2)의 칸 = `k * 3` + 0 매달림 · 1 섬 · 2 앉음. 모두 칸 바닥에 앉는다(발 자리 = 칸 아래 가운데) —
매달린 칸도 같다(게임이 줄 밑에 그 칸의 머리를 맞춘다, `BEYOND_SIZE`의 키로). 한 여행자의 세 칸은 선 칸의 키에 맞춘 같은
배율로 줄인다. 매달린 칸 위의 줄·선 칸 발밑에 풀린 줄 고리는 상자 밖에 둔다(줄은 게임이 그린다) — 상자 안에 남은 고리 토막은
떨어진 조각이라 `tidy`가 버린다. 언덕의 것(`hill_ai.py`)과 같은 길: 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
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
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/beyond.png"
    Image.fromarray(build(), "RGBA").save(out)
