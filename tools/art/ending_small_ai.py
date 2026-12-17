"""2장 맺음: 길머리 선반 앞 땅의 작은 것 여덟(E-2c, 0447) → `assets/art/ending_small.png`(16×16 칸, 발바닥 15, 한 줄).

실행: python3 tools/art/ending_small_ai.py [출력 경로]

원본: `sources/ai/sprites/ending_small_v1.png`(1152×864, 두 줄 넷, ✦ 지움 — 프롬프트 `docs/art/ch2-beyond-prompts.md` 7).
칸 순서 = `lore::Small` 차례 = `art::ENDING_SMALL_*`: 0 노란 끈, 1 핀 꽃, 2 꽃잎, 3 방울 짝, 4 뿌리 조각, 5 깍정이의 싹,
6 풀 다발, 7 조약돌. 조개·비늘(0448·0449)은 뒤에 더한 일이라 아직 코드 그림.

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
SRC = HERE / "sources" / "ai" / "sprites" / "ending_small_v1.png"
STRIP = 9
# 이름, 상자(원본 px), 외곽선 안 키
ITEMS = [
    ("cord", (36, 207, 252, 378), 8),
    ("bloom", (324, 198, 540, 369), 8),
    ("petal", (612, 216, 828, 369), 7),
    ("chime", (900, 198, 1116, 378), 8),
    ("root", (54, 477, 243, 675), 9),
    ("sprout", (342, 468, 531, 684), 9),
    ("herbs", (612, 468, 828, 684), 9),
    ("pebble", (918, 513, 1098, 648), 6),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, box, h) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC, {name: box}, groups={name: name}, tidy=0.0, strip=STRIP)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/ending_small.png"
    Image.fromarray(build(), "RGBA").save(out)
