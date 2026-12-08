"""마을 뒤편 뿌리 문(2장, 0341) → `assets/art/root_door.png`(44×44 칸, 한 줄: 0 닫힘 · 1 열리는 중 · 2 열림).

실행: python3 tools/art/root_door_ai.py [출력 경로]

원본: `sources/ai/sprites/root_door_v1.png`(마젠타 판, `docs/art/ch2-hill-prompts.md` 6-3 — 크기 자 `ref_props_v2.png`의
Naïl을 왼쪽에 함께 그려 블록 크기가 같다), ✦ 지움. 원본의 Naïl은 202px = 게임 24px → 한 블록 ≈ 8.4px, 문 345px ≈ 41px.
색표는 열림 칸에서(닫힘 칸에는 굴 끝의 초록 빛이 없어 그 빛이 분홍이 됐다). 세 칸이 한 무리(같은 배율) — 열리는 동안 문의 크기가 그대로다. 문은 벽 위에 얹으니 칸 바닥에 앉힌다(게임이 벽의 아랫줄에 맞춘다).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 44, 43
SRC = HERE / "sources" / "ai" / "sprites" / "root_door_v1.png"
NAMES = ["closed", "opening", "open"]
BOXES = [(243, 243, 588, 588), (612, 243, 958, 588), (974, 243, 1319, 588)]
# 외곽선 안 키: 원본 345px ÷ 8.42px(한 블록) ≈ 41 → 외곽선 두 줄을 빼고 39.
BODY_H = 39
STRIP = 8


def build():
    spr = convert(Spec(sources=[Source(SRC, dict(zip(NAMES, BOXES)), groups=dict.fromkeys(NAMES, "closed"),
                                       tidy=0.0, strip=STRIP)],
                       palette_ref=(0, "open"), body_h=BODY_H))
    sheet = np.zeros((CELL, CELL * len(NAMES), 4), np.uint8)
    for c, name in enumerate(NAMES):
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/root_door.png"
    Image.fromarray(build(), "RGBA").save(out)
    print(out)
