"""2장 맺음: 길머리 선반 앞 땅의 작은 것 열(E-2c, 0447) → `assets/art/ending_small.png`(16×16 칸, 발바닥 15, 한 줄).

실행: python3 tools/art/ending_small_ai.py [출력 경로]

원본: `sources/ai/sprites/ending_small_v1.png`(1152×864, 두 줄 넷, ✦ 지움 — 프롬프트 `docs/art/ch2-beyond-prompts.md` 7).
칸 순서 = `lore::Small` 차례 = `art::ENDING_SMALL_*`: 0 노란 끈, 1 핀 꽃, 2 꽃잎, 3 방울 짝, 4 뿌리 조각, 5 깍정이의 싹,
6 풀 다발, 7 조약돌, 8 조개, 9 비늘. 조개·비늘(0448·0449)은 뒤에 따로 받은 한 장씩(`ending_small_shell_v1.png`·
`ending_small_scale_v1.png`, 1024×1024, 한 블록 32px — 프롬프트 `ch2-waterwood-prompts.md` 7-2·8-1, 0488).
나이테 조각(10)은 아직 코드 그림.

선반 앞에 셋까지 나란히 놓인다(지역마다 하나) — 줍는 것(`loot_ai.py`)보다 작게, 외곽선 안 키 `H`를 5~6으로 잡아
가로 9px 안에 들게 했다. 원본 외곽선은 한 블록 9px.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 15
DIR = HERE / "sources" / "ai" / "sprites"
SRC = DIR / "ending_small_v1.png"
STRIP = 9
# 이름, 상자(원본 px), 외곽선 안 키[, 원본 파일, 외곽선 굵기]
ITEMS = [
    ("cord", (36, 207, 252, 378), 8),
    ("bloom", (324, 198, 540, 369), 8),
    ("petal", (612, 216, 828, 369), 7),
    ("chime", (900, 198, 1116, 378), 8),
    ("root", (54, 477, 243, 675), 9),
    ("sprout", (342, 468, 531, 684), 9),
    ("herbs", (612, 468, 828, 684), 9),
    ("pebble", (918, 513, 1098, 648), 6),
    ("shell", (224, 256, 800, 768), 8, DIR / "ending_small_shell_v1.png", 32),
    ("scale", (224, 256, 800, 768), 8, DIR / "ending_small_scale_v1.png", 32),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, box, h, *more) in enumerate(ITEMS):
        src, strip = more if more else (SRC, STRIP)
        spr = convert(Spec(sources=[Source(src, {name: box}, groups={name: name}, tidy=0.0, strip=strip)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/ending_small.png"
    Image.fromarray(build(), "RGBA").save(out)
