"""물가 숲에 남은 코드 그림의 원본(◆4 답, `docs/art/ch2-waterwood-prompts.md` 6) → `assets/art/water2.png`(64×64 칸, 한 줄).

실행: python3 tools/art/water2_ai.py [출력 경로]

원본(마젠타 판, ✦ 지움):
- `sources/ai/sprites/water_big2_v1.png` — 큰 나룻배 · 쓰러진 나무 · 둑 통나무 벽 · 걷어 쌓은 가지
- `sources/ai/sprites/water_small2_v1.png` — 짐 자루 · 짐 깔개 · 갈대 포기 · 배 장대 · 굴러오는 통나무 앞모습 · 통나무 다리
- `sources/ai/sprites/kongi_step_v1.png` — 디딤돌 콩이: 말린 채 가만히 · 밟혀 눌린 채 한쪽 눈
큰 나룻배·배 장대는 칸에 넣지 않는다(0382): 떠내려가는 배의 몸은 놀이 자리(갑판 칸)와 같은 크기의 코드 그림이어야 하고
(원본을 그 크기로 키우면 점 크기가 섞인다), 장대는 비스듬히 돌아가 1px 선이 맞다.

칸(`art::WATER2_*`): 0 쓰러진 나무(밑동 왼쪽), 1 둑 통나무 벽(통나무 더미 두 칸), 2 걷어 쌓은 가지, 3 짐 자루, 4 짐 깔개,
5 갈대 포기, 6 굴러오는 통나무 앞모습(위 껍질은 그리는 쪽이 늘인다), 7 통나무 다리(한 칸), 8 디딤돌 콩이, 9 밟힌 콩이.
모두 칸 바닥 가운데에 앉는다. 키는 바꿀 코드 그림의 크기(놀이 자리)에서 정했다 — 수치는 표의 주석.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 64, 63
SRC = HERE / "sources" / "ai" / "sprites"
# 파일, 외곽선 벗기기(px), [(이름, 상자, 외곽선 안 키)] — 같은 줄의 둘째 이름이 있으면 첫째와 같은 배율(키 = 원본 키의 비).
SHEETS = [
    ("water_big2_v1.png", 7, [
        ("tree", (529, 128, 1008, 336), 25),     # 밑동~잎 끝 약 60(쓰러진 나무 길이 `Trunk::rect` + 잎)
        ("dam", (57, 481, 455, 679), 14),        # 너비 약 30(더미 두 칸)
        ("heap", (641, 504, 896, 672), 13),      # 너비 약 20(옛 코드 그림 22×10)
    ]),
    ("water_small2_v1.png", 10, [
        ("sack", (96, 128, 245, 298), 10),       # 옛 자루 10×11
        ("pallet", (374, 176, 650, 288), 10),    # 너비 약 26(옛 깔개 28×9)
        ("reed", (790, 86, 917, 320), 19),       # 옛 갈대 줄기 14~22
        ("log_end", (438, 486, 586, 682), 13),   # 너비 약 10(구르는 통나무 굵기 `BEAVER_LOG_R`)
        ("bridge", (736, 470, 970, 682), 13),    # 너비 약 14(다리 한 칸)
    ]),
    ("kongi_step_v1.png", 19, [
        ("step", (106, 169, 587, 629), 16),      # 옛 공 칸 17×18
        ("step_on", (715, 190, 1238, 629), None),
    ]),
]


def build():
    cells = []
    for f, strip, items in SHEETS:
        for i, (name, box, h) in enumerate(items):
            if h is None:
                continue
            frames = {name: box}
            groups = {name: name}
            # 같은 배율로 받을 둘째 모습(키 None).
            if i + 1 < len(items) and items[i + 1][2] is None:
                twin, tbox, _ = items[i + 1]
                frames[twin] = tbox
                groups[twin] = name
            out = convert(Spec(sources=[Source(SRC / f, frames, groups=groups, tidy=0.02, strip=strip)],
                               palette_ref=(0, name), body_h=h))
            for k in frames:
                cells.append(seat(out[k], CELL, FOOT))
    sheet = np.zeros((CELL, CELL * len(cells), 4), np.uint8)
    for c, cell in enumerate(cells):
        sheet[:, c * CELL:(c + 1) * CELL] = cell
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/water2.png"
    Image.fromarray(build(), "RGBA").save(out)
