"""물가 숲의 것(M5, `docs/art/ch2-waterwood-prompts.md` 4) → `assets/art/water.png`(48×48 칸, 한 줄).

실행: python3 tools/art/water_ai.py [출력 경로]

원본(마젠타 판, ✦ 지움):
- `sources/ai/sprites/water_big_v1.png` — 수달네 집 · 나룻배(장대가 안에) · 떠내려오는 통나무 · 물문 닫힘 · 물문 열림
- `sources/ai/sprites/water_weir_v1.png` — 물목 닫힘 · 물목 열림 · 말뚝(띠 하나 주황 · 둘 노랑 · 셋 흰색)
  (`water_weir_v0.png`는 첫 판 — 열린 물목의 빗장이 기둥에서 떨어져 나와 다시 받았다. 쓰지 않는다)
- `sources/ai/sprites/water_small_v1.png` — 조개 목걸이 · 비버 이빨 조각 · 수달의 조개: 목걸이·이빨은 부탁 물건·장신구라
  그것을 만들 때 `quests_ai.py`·`charms_ai.py`(16칸)로 옮긴다. 수달의 조개만 여기 — 길머리 선반에 놓인다(0374).
- `sources/ai/sprites/kits_v1.png` — 다루네 새끼 셋(윗줄 서기, 아랫줄 같은 셋의 반기기). 셋을 같은 배율로(서기 키의 비).

칸(`art::WATER_*`): 0 집, 1 배, 2 통나무, 3 물문 닫힘, 4 물문 열림, 5 물목 닫힘, 6 물목 열림, 7~9 말뚝(띠 1·2·3),
10 수달의 조개, 11~13 새끼 셋 서기, 14~16 같은 셋 반기기.
모두 칸 바닥에 앉는다(발 자리 = 칸 아래 가운데). 같은 것의 두 모습(물문·물목)은 원본 높이의 비로 키를 맞춰 같은 배율이 된다.
언덕의 것(`hill_ai.py`)과 같은 길: 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from neighbors_ai import redraw_eyes  # noqa: E402
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 48, 47
SRC = HERE / "sources" / "ai" / "sprites"
# 파일, 외곽선 벗기기(px), [(이름, 상자, 외곽선 안 키)]
SHEETS = [
    ("water_big_v1.png", 4, [
        ("house", (13, 177, 285, 467), 44),      # 지도의 집 3×2칸 + 문 칸: 너비 약 42
        ("boat", (317, 270, 579, 425), 17),      # 너비 약 29(2칸 배, T5)
        ("log", (615, 270, 878, 421), 18),       # 너비 약 31(2칸)
        ("gate", (914, 261, 1176, 430), 26),
        ("gate_open", (1212, 233, 1475, 430), 30),   # 닫힘 26 × 197/169 — 같은 배율
    ]),
    ("water_weir_v1.png", 8, [
        ("latch", (37, 244, 336, 463), 16),
        ("latch_open", (401, 178, 719, 463), 21),    # 닫힘 16 × 285/219
        ("stake_1", (821, 196, 934, 454), 20),
        ("stake_2", (1072, 196, 1186, 454), 20),
        ("stake_3", (1315, 187, 1428, 454), 21),
    ]),
    ("water_small_v1.png", 6, [
        ("clam", (902, 230, 1240, 526), 7),       # 선반(판 20px) 위의 조개 하나
    ]),
    # 새끼 셋: 가운데 서기(원본 243px)를 19로 — 15에선 눈이 뭉개졌다 — 나머지는 원본 키의 비(232·222 / 반기기 249·263·239).
    ("kits_v1.png", 5, [
        ("kit_a", (41, 85, 274, 318), 18),
        ("kit_b", (361, 74, 629, 318), 19),
        ("kit_c", (723, 95, 981, 318), 18),
        ("kit_a_up", (47, 399, 287, 649), 19),
        ("kit_b_up", (371, 385, 646, 649), 20),
        ("kit_c_up", (730, 409, 983, 649), 19),
    ]),
]


def build():
    items = [(f, strip, it) for f, strip, its in SHEETS for it in its]
    sheet = np.zeros((CELL, CELL * len(items), 4), np.uint8)
    for c, (f, strip, (name, box, h)) in enumerate(items):
        spr = convert(Spec(sources=[Source(SRC / f, {name: box}, groups={name: name}, tidy=0.02, strip=strip)],
                           palette_ref=(0, name), body_h=h))[name]
        cell = seat(spr, CELL, FOOT)
        if name.startswith("kit"):
            # 새끼의 눈: 19px로 줄이면 둥근 눈 + 빛점이 뭉개진다 — 원본 눈 자리에 2×2 눈 + 빛점(반기기는 ^)을 다시 찍는다.
            src = np.asarray(Image.open(SRC / f).convert("RGB")).astype(int)
            cell = redraw_eyes(cell, src, box, name.endswith("_up"), band=(0.1, 0.6))
        sheet[:, c * CELL:(c + 1) * CELL] = cell
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/water.png"
    Image.fromarray(build(), "RGBA").save(out)
