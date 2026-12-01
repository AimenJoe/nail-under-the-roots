"""이웃의 부탁 물건 일곱(사장 2026-12-01 화면 판정: 네모 상자에 점 몇 개) → `assets/art/quests.png`(16×16 칸, 발바닥 14, 한 줄).

실행: python3 tools/art/quests_ai.py [출력 경로]

원본: `sources/ai/sprites/misc_k2_v1.png`(넷)·`misc_k3_v1.png`(셋 — 같은 장의 뒤 둘은 장신구라 `charms_ai.py`가 쓴다), 마젠타 판, ✦ 지움.
**칸 번호 = 부탁 번호**(`quests::ALL`의 자리): 0 젖은 조약돌, 1 갈대 피리, 2 꽃씨 주머니, 3 오래된 깍정이, 4 마른 풀 다발,
5 빛나는 버섯갓, 6 민들레 솜털. 굴 바닥의 물건과 획득 창이 같은 그림을 쓴다(`art::draw_quest_art`).
K2는 넷을 주문했는데 여섯이 왔다(짧은 갈대 토막·통째 깍정이가 덤) — 주문한 넷만 쓴다.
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
STRIP = {"misc_k2_v1.png": 4, "misc_k3_v1.png": 14}
# 부탁 번호, 이름, 원본, 상자, 외곽선 안 키
ITEMS = [
    (0, "pebble", "misc_k2_v1.png", (9, 2, 155, 106), 9),
    (1, "pipe", "misc_k2_v1.png", (329, 0, 522, 106), 7),
    (2, "pouch", "misc_k2_v1.png", (579, 0, 676, 106), 12),
    (3, "cap", "misc_k2_v1.png", (731, 2, 867, 106), 9),
    (4, "grass", "misc_k3_v1.png", (5, 159, 382, 436), 9),
    (5, "glowcap", "misc_k3_v1.png", (384, 144, 719, 472), 12),
    (6, "fluff", "misc_k3_v1.png", (714, 115, 1078, 472), 12),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, name, src, box, h in ITEMS:
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=STRIP[src])],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/quests.png"
    Image.fromarray(build(), "RGBA").save(out)
