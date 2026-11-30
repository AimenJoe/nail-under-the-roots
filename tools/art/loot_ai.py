"""굴에서 줍는 것 다섯(사장 2026-11-30 닫기 판정 "코드로 그린 그림을 v1.1에, 줍는 것부터") → `assets/art/loot.png`(16×16 칸, 발바닥 14, 한 줄).

실행: python3 tools/art/loot_ai.py [출력 경로]

원본: `sources/ai/sprites/loot_f1_v1.png`(반딧불·씨앗·뿌리 심장)·`loot_f2_v1.png`(산딸기·쥬시 지렁이), ✦ 지움.
그림체 판(`ref_hub_style.png`)만 붙여 받았다(`docs/art/hub-sprite-prompts.md` 시트 F). 칸 순서는 `art::LOOT_*`:
0 반딧불, 1 씨앗, 2 뿌리 심장, 3 산딸기, 4 쥬시 지렁이.

전에는 네모 몇 개로 그리던 것들이다(4×5 ~ 9×10px). 원본은 한 블록이 15~23px인 큰 도트라 두세 블록이 한 점으로 줄어든다 —
그래서 프롬프트에서 "단순하고 굵게, 색 넷까지"를 못 박았고, 여기서는 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
`H`는 외곽선 안 키: 전보다 조금 크게 잡았다(게임에서 가장 자주 보이는 것들이라 한눈에 읽히게).
빛 무리·둥실 뜨는 움직임·줍는 것 표시는 코드가 얹는다(그림에는 없다).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 14
SRC = HERE / "sources" / "ai" / "sprites"
# 이름, 원본, 상자, 외곽선 안 키, 원본 외곽선 굵기(한 블록 px)
ITEMS = [
    ("glowbug", "loot_f1_v1.png", (151, 46, 571, 452), 5, 16),
    ("seed", "loot_f1_v1.png", (882, 29, 1184, 469), 9, 16),
    ("heart", "loot_f1_v1.png", (1488, 29, 1935, 469), 12, 16),
    ("berry", "loot_f2_v1.png", (360, 87, 671, 478), 10, 23),
    ("worm", "loot_f2_v1.png", (1017, 110, 1635, 479), 6, 23),
]


def bare_light(cell):
    """빛나는 것은 테두리 없이(KB `pixel-art-without-an-artist` "빛나는 물체는 테두리 없이 빛 알맹이 + 번짐"):
    반딧불의 꽁무니(밝은 노랑) 둘레에 두른 외곽선을 걷는다. 몸(짙은 머리·날개)에 맞닿은 외곽선은 남겨 몸의 윤곽은 지킨다.

    외곽선을 두른 채로는 게임이 빛을 얹었을 때 짙은 테가 빛을 가둬 "노란 알을 든 벌레"로 읽혔다(사장 "좀 더 작고 빛나야").
    """
    rgb, a = cell[..., :3].astype(int), cell[..., 3] > 0
    light = a & (rgb[..., 0] > 220) & (rgb[..., 1] > 200)
    line = a & (rgb.sum(-1) < 150)                      # 외곽선(가장 짙은 색)
    body = a & ~light & ~line
    out = cell.copy()
    h, w = a.shape
    for y in range(h):
        for x in range(w):
            if not line[y, x]:
                continue
            near = lambda m, d: any(0 <= y + dy < h and 0 <= x + dx < w and m[y + dy, x + dx] for dy, dx in d)
            four = ((0, 1), (0, -1), (1, 0), (-1, 0))
            eight = four + ((1, 1), (1, -1), (-1, 1), (-1, -1))
            if near(light, eight) and not near(body, four):
                out[y, x] = 0
    return out


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, src, box, h, strip) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=strip)],
                           palette_ref=(0, name), body_h=h))
        cell = seat(spr[name], CELL, FOOT)
        if name == "glowbug":
            cell = bare_light(cell)
            while not cell[-1, :, 3].any():             # 아랫줄의 테를 걷었으니 다시 칸 바닥에 앉힌다
                cell = np.roll(cell, 1, axis=0)
        sheet[:, c * CELL:(c + 1) * CELL] = cell
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/loot.png"
    Image.fromarray(build(), "RGBA").save(out)
