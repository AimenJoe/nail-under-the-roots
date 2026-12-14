"""소품 그림: 부술 수 있는 것 다섯 + 보물 상자(닫힘·열림) → `assets/art/props.png`(24×24 칸 일곱, 발바닥 22, 한 줄).

실행: python3 tools/art/props_ai.py [출력 경로]

부술 것 다섯(0327): `sources/ai/sprites/props_v2.png`(✦ 지움) — 게임 Naïl을 10배로 키운 자(`ref/ref_props_v2.png`)를 붙여
받았다. 받은 그림의 두더지 키 194px = 게임 24px이라 한 블록 ≈ 8.1px. 물건은 부탁(18~22블록)보다 커서(27~32블록)
모두 같은 배율 `SCALE`로 줄인다 — 서로의 크기가 원본 그대로 남는다(흙더미가 실뭉치보다 크다). 금 + 틈의 따뜻한 빛 +
가장자리의 작은 단서(산딸기·싹·반딧불)가 "깨진다·안에 뭐가 있다"를 말한다.
상자 둘은 옛 원본 `props_v1.png`(0222, 열린 상자는 닫힌 상자와 같은 배율 — 뚜껑만큼 키가 크다).
칸 순서는 `art::PROP_*`: 0 흙더미, 1 뿌리혹, 2 돌무더기, 3 실뭉치, 4 상자, 5 열린 상자, 6 젖은 강돌(물길 굴),
7 덩굴 마개(수관 마을 줄기 속, 2장 M6 — `canopy_rope_v1.png`의 다섯째. 부술 것이라 수관의 것 `canopy_ai.py`가 아니라 여기:
지대가 바뀌어도 같은 약속(외곽선·반짝·깬 자리 밑동, 0205·0327)을 나눠 쓴다. 뿌리혹(16)보다 조금 작게 — 넷이 한 줄로 길을 막는다).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 24, 22
SPRITES = HERE / "sources" / "ai" / "sprites"
V1, V2 = SPRITES / "props_v1.png", SPRITES / "props_v2.png"
ROPE = SPRITES / "canopy_rope_v1.png"
BLOCK = 8.1     # props_v2의 한 블록(원본 px) — 자 두더지 194px / 게임 24px
SCALE = 0.55    # 블록 → 게임 px. 0.65는 돌무더기가 Naïl 어깨까지 와 길을 막아 보였다(2026-12-03 견줌)


def v2(box):
    """v2 물건의 외곽선 안 키: 원본 키를 블록으로 세어 같은 배율로(외곽선 두 겹을 뺀다)."""
    return round((box[3] - box[1]) / BLOCK * SCALE) - 2


# 칸 순서 = `art::PROP_*`. (이름, 원본, 원본 상자, 외곽선 안 키)
MOUND, GALL, ROCKS, SILK, RIVER = (197, 359, 436, 592), (451, 332, 651, 592), (660, 349, 888, 592), \
    (908, 392, 1091, 614), (1100, 370, 1355, 604)
PROPS = [
    ("mound", V2, MOUND, v2(MOUND)),
    ("gall", V2, GALL, v2(GALL)),
    ("rocks", V2, ROCKS, v2(ROCKS)),
    ("silk", V2, SILK, v2(SILK)),
    ("chest", V1, (718, 37, 852, 148), 12),
    ("chest_open", V1, (887, 3, 1020, 150), 16),
    ("river", V2, RIVER, v2(RIVER)),
    ("vine", ROPE, (1081, 294, 1260, 468), 14),
]


def build():
    sheet = np.zeros((CELL, CELL * len(PROPS), 4), np.uint8)
    for c, (name, src, box, h) in enumerate(PROPS):
        strip = 5 if src == ROPE else 8   # 수관 다리 장은 외곽선 블록이 작다
        spr = convert(Spec(sources=[Source(src, {name: box}, groups={name: name}, tidy=0.1, strip=strip)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/props.png"
    Image.fromarray(build(), "RGBA").save(out)
