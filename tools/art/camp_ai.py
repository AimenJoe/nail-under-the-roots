"""야영 자리의 물건 넷(0356) + 풀뿌리 굴 어귀(0355) + 친구들의 짐 보따리(0475) → `assets/art/camp.png`(32×32 칸, 한 줄).

실행: python3 tools/art/camp_ai.py [출력 경로]

원본: `sources/ai/sprites/camp_l1_v1.png`(마젠타 판, `docs/art/ch2-hill-prompts.md` 9-2) ·
`friends_pack_v1.png`(짐 보따리 한 장, `docs/art/chapter-2-item-prompts.md` H7 — 원본 한 점이 32px), ✦ 지움.
칸(`art::CAMP_*`): 0 포포의 좌판 깔개, 1 지도 돌, 2 마을 길 표지(왼쪽을 가리킨다), 3 노란 끈 막대, 4 굴 어귀,
5 친구들의 짐 보따리(귀 둘 선 푸른 보자기 + 비스듬한 지팡이, 0490).
모두 칸 바닥에 앉는다(발 자리 = 칸 아래 가운데) — 게임은 물건이 땅에 닿는 자리에 칸 바닥을 둔다.

전에는 코드 도형이었다(`render/wild.rs`의 `draw_stall`·`draw_map_stone`·`draw_home_sign`·`draw_ribbon_stake`·`draw_cave_mouth` —
그림이 없을 때 그대로 남는다). 굴의 것(`den_ai.py`)과 같은 길: 원본 외곽선(한 블록, 약 6px)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
키는 코드 그림의 크기에 맞췄다(좌판 19×10·지도 돌 17×13·표지 15×20·막대 11×15·굴 어귀 31×19·보따리 18×13).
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
L1, PACK = "camp_l1_v1.png", "friends_pack_v1.png"
# 이름, 파일, 외곽선 벗기기(px — 원본의 한 점), 상자, 외곽선 안 키
ITEMS = [
    ("stall", L1, 6, (32, 178, 242, 303), 11),
    ("map", L1, 6, (269, 190, 425, 303), 10),
    ("sign", L1, 6, (446, 142, 572, 298), 18),
    ("stake", L1, 6, (617, 160, 718, 298), 13),
    ("cave", L1, 6, (739, 135, 992, 303), 18),
    ("pack", PACK, 32, (110, 205, 915, 850), 12),
]


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, f, strip, box, h) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC / f, {name: box}, groups={name: name}, tidy=0.02, strip=strip)],
                           palette_ref=(0, name), body_h=h))[name]
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr, CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/camp.png"
    Image.fromarray(build(), "RGBA").save(out)
