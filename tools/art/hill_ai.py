"""햇볕 언덕의 남은 코드 그림(0359) → `assets/art/hill.png`(32×32 칸, 한 줄).

실행: python3 tools/art/hill_ai.py [출력 경로]

원본(마젠타 판, `docs/art/ch2-hill-prompts.md` 10, ✦ 지움):
- `sources/ai/sprites/pup_v1.png` — 어린 들쥐(갇힌 무리) 네 칸: 앉음 · 웅크림 · 걷기 둘
- `sources/ai/sprites/hill_small_v1.png` — 낯선 씨앗 · 떡잎 · 봉오리 · 언덕 꽃 · 모모의 방울 · 떨어진 가지
- `sources/ai/sprites/hill_big_v1.png` — 둥지 · 반쪽 둥지 · 표지 돌 · 읽은 표지 돌 · 라미의 판자

칸(`art::HILL_*`): 0~3 들쥐, 4 씨앗, 5 떡잎, 6 봉오리, 7 꽃, 8 방울, 9 가지, 10 둥지, 11 반쪽 둥지, 12 돌, 13 읽은 돌, 14 판자.
모두 칸 바닥에 앉는다(발 자리 = 칸 아래 가운데). 키는 코드 그림의 크기에 맞췄다(`render/wild.rs` — 그림이 없으면 코드 그림 그대로).
둥지 둘·돌 둘은 같은 키로 줄여 같은 배율이 된다(원본에서 둘의 높이가 같다). 야영 자리의 것(`camp_ai.py`)과 같은 길:
원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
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
# 파일, 외곽선 벗기기(px), 분홍(들쥐 귀·코), [(이름, 상자, 외곽선 안 키)]
SHEETS = [
    ("pup_v1.png", 8, True, [
        ("pup_sit", (25, 59, 231, 316), 11),
        ("pup_huddle", (281, 85, 495, 316), 10),
        ("pup_walk_a", (537, 42, 743, 316), 12),
        ("pup_walk_b", (793, 42, 999, 316), 12),
    ]),
    ("hill_small_v1.png", 6, False, [
        ("seed", (47, 288, 128, 361), 5),
        ("sprout", (192, 263, 320, 361), 5),
        ("bud", (368, 215, 480, 361), 8),
        ("flowers", (528, 231, 665, 361), 9),
        ("bell", (720, 256, 825, 361), 7),
        ("branch", (871, 256, 1009, 361), 9),
    ]),
    ("hill_big_v1.png", 6, False, [
        ("nest", (12, 163, 192, 286), 17),
        ("nest_half", (217, 163, 384, 286), 17),
        ("stone", (422, 176, 602, 286), 9),
        ("stone_read", (627, 176, 807, 286), 9),
        ("board", (831, 131, 1012, 305), 22),
    ]),
]


def build():
    items = [(f, strip, pink, it) for f, strip, pink, its in SHEETS for it in its]
    sheet = np.zeros((CELL, CELL * len(items), 4), np.uint8)
    for c, (f, strip, pink, (name, box, h)) in enumerate(items):
        spr = convert(Spec(sources=[Source(SRC / f, {name: box}, groups={name: name}, tidy=0.02, strip=strip, pink=pink)],
                           palette_ref=(0, name), body_h=h))[name]
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr, CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/hill.png"
    Image.fromarray(build(), "RGBA").save(out)
