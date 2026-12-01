"""고유 재주 셋의 그림(사장 2026-12-01 "고유 재주는 받고") → `assets/art/sig.png`(16×16 칸, 한 줄).

실행: python3 tools/art/sig_ai.py [출력 경로]

원본: `sources/ai/sprites/sig_l_v1.png`(마젠타 판, 시트 L — `docs/art/hub-sprite-prompts.md`), ✦ 지움.
칸(`art::SIG_*`): 0 독 발톱(Naïl), 1 가시 발(모모), 2 갈라지는 열매(도토).

재주 나무의 다른 칸은 "동작 그림 × 바뀌는 것"으로 그리고(`app/tree.rs`), 고유 재주만 물건에 가까워 그림을 받았다.
칸 18 안에 들어가게 외곽선 포함 16을 넘지 않는다(`H`는 외곽선 안 키).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 14
SRC = HERE / "sources" / "ai" / "sprites" / "sig_l_v1.png"
STRIP = 16
# 이름, 상자, 외곽선 안 키
ITEMS = [
    ("venom", (44, 67, 499, 565), 13),
    ("thorns", (557, 66, 1012, 565), 13),
    ("split", (1055, 157, 1541, 513), 10),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, box, h) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC, {name: box}, groups={name: name}, tidy=0.0, strip=STRIP)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/sig.png"
    Image.fromarray(build(), "RGBA").save(out)
