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
    ("glowbug", "loot_f1_v1.png", (151, 46, 571, 452), 8, 16),
    ("seed", "loot_f1_v1.png", (882, 29, 1184, 469), 9, 16),
    ("heart", "loot_f1_v1.png", (1488, 29, 1935, 469), 12, 16),
    ("berry", "loot_f2_v1.png", (360, 87, 671, 478), 10, 23),
    ("worm", "loot_f2_v1.png", (1017, 110, 1635, 479), 6, 23),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, src, box, h, strip) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=strip)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/loot.png"
    Image.fromarray(build(), "RGBA").save(out)
