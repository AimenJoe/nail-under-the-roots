"""장신구 그림 스물넷(사장 2026-12-01, 무기 다음) → `assets/art/charms.png`(16×16 칸, 발바닥 14, 한 줄).

실행: python3 tools/art/charms_ai.py [출력 경로]

원본: `sources/ai/sprites/charm_h1_v1.png`(누구나 쓰는 것 여섯, 마젠타)·`charm_h2_v1.png`(Naïl 것 다섯 + 모모의 꽃잎, 파랑)·
`charm_h3_v1.png`(모모 것 여섯, 마젠타)·`charm_h4_v1.png`(도토 것 여섯, 파랑), ✦ 지움.
그림체 판만 붙여 받았다(`docs/art/hub-sprite-prompts.md` 시트 H). **칸 번호 = 장신구 번호**(`equipment::CHARMS`의 자리).

전에는 스물넷이 "끈에 매단 둥근 돌" 한 꼴에 색만 달랐다. 무기(`gear_ai.py`)와 같은 길 — 원본 외곽선을 벗기고 줄인 뒤 한 겹을
다시 두른다. H1·H4는 위아래가 바싹 잘려 와 몇 그림이 가장자리에 닿아 있다(잘린 쪽에는 원본 외곽선이 없다): 외곽선을 여기서
다시 두르니 닫힌다. `H`는 외곽선 안 키 — 너비·키 어느 쪽도 12를 넘지 않게.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gear_ai import fatten, prep_g2 as blue_to_magenta  # noqa: E402
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 14
COUNT = 32                      # `equipment::CHARMS`의 줄 수
SRC = HERE / "sources" / "ai" / "sprites"
# 원본 → (한 블록 px = 벗길 외곽선 굵기, 파란 바탕인가)
SHEETS = {
    "charm_h1_v1.png": (5, False),
    "charm_h2_v1.png": (9, True),
    "charm_h3_v1.png": (6, False),
    "charm_h4_v1.png": (4, True),
    # 다시 받은 둘(시트 K3의 뒤 두 칸): 깍정이 모자·촉촉한 흙은 처음 것이 작게 줄이니 둘 다 "갈색 무더기"였다.
    "misc_k3_v1.png": (14, False),
    # 콩이 셋(0372, 2026-12-10): 한 블록 10~11px.
    "charm_h5_v1.png": (10, False),
    # 2장 주인 장신구(0412, 시트 H6 — 받음 2026-12-10, `docs/art/chapter-2-item-prompts.md`): 한 블록 8px. 다섯 가운데
    # 앞에서부터 두두·다루·까치·어치(0423)·조청 할배의 줄 타래(0476).
    "charm_h6_v1.png": (8, False),
}
# 장신구 번호, 이름, 원본, 상자, 외곽선 안 키
ITEMS = [
    (0, "shell", "charm_h1_v1.png", (0, 9, 160, 123), 8),
    (1, "whisker", "charm_h1_v1.png", (192, 0, 354, 121), 9),
    (3, "flint", "charm_h1_v1.png", (409, 9, 511, 121), 12),
    (4, "amulet", "charm_h1_v1.png", (560, 0, 702, 123), 11),
    (5, "bell", "charm_h1_v1.png", (739, 0, 844, 121), 12),
    (11, "knot", "charm_h1_v1.png", (913, 15, 1024, 121), 11),
    (2, "soil", "misc_k3_v1.png", (1426, 132, 1785, 484), 12),
    (6, "thread", "charm_h2_v1.png", (204, 220, 350, 356), 11),
    (15, "glove", "charm_h2_v1.png", (375, 211, 504, 348), 12),
    (16, "wormmap", "charm_h2_v1.png", (538, 220, 674, 348), 11),
    (17, "incisor", "charm_h2_v1.png", (717, 228, 811, 348), 12),
    (7, "petal", "charm_h2_v1.png", (853, 228, 973, 348), 11),
    (8, "clover", "charm_h3_v1.png", (19, 11, 168, 181), 12),
    (9, "cotton", "charm_h3_v1.png", (188, 18, 333, 174), 11),
    (10, "crown", "charm_h3_v1.png", (357, 11, 529, 181), 12),
    (18, "dandelion", "charm_h3_v1.png", (549, 11, 681, 181), 12),
    (19, "dew", "charm_h3_v1.png", (700, 11, 840, 181), 12),
    (20, "ring", "charm_h3_v1.png", (861, 11, 1005, 181), 12),
    (12, "pinecone", "charm_h4_v1.png", (65, 0, 132, 106), 12),
    (13, "cap", "misc_k3_v1.png", (1084, 148, 1425, 446), 10),
    (14, "maple", "charm_h4_v1.png", (455, 0, 543, 106), 12),
    (21, "cheek", "charm_h4_v1.png", (591, 0, 686, 106), 12),
    (22, "comb", "charm_h4_v1.png", (740, 12, 865, 106), 8),
    (23, "resin", "charm_h4_v1.png", (915, 16, 970, 106), 12),
    (24, "beanpod", "charm_h5_v1.png", (36, 58, 305, 283), 11),
    (25, "wheel", "charm_h5_v1.png", (378, 36, 646, 305), 12),
    (26, "sandbag", "charm_h5_v1.png", (740, 36, 966, 305), 12),
    (27, "stork", "charm_h6_v1.png", (24, 48, 184, 208), 12),
    (28, "tooth", "charm_h6_v1.png", (248, 56, 368, 208), 12),
    (29, "magpie", "charm_h6_v1.png", (432, 64, 592, 200), 10),
    (30, "jay", "charm_h6_v1.png", (640, 48, 800, 216), 12),
    (31, "skein", "charm_h6_v1.png", (832, 40, 1008, 201), 12),
]


def twine(a):
    """솔방울 목걸이의 초록 끈."""
    return (a[..., 1] > a[..., 0] + 20) & (a[..., 1] > a[..., 2] + 20)


def prep(src, blue):
    def run(img, frames):
        if blue:
            img, frames = blue_to_magenta(img, frames)
        # 솔방울의 끈 고리는 두 블록(7px) 굵기라 줄인 한 점(9px)에 못 미쳐 군데군데 끊겼다 — 줄이기 전에 불린다.
        if "pinecone" in frames:
            img = fatten(img, frames["pinecone"], twine, 3)
        return img, frames
    return run


def build():
    sheet = np.zeros((CELL, CELL * COUNT, 4), np.uint8)
    for c, name, src, box, h in ITEMS:
        strip, blue = SHEETS[src]
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=strip,
                                           prep=prep(src, blue), pink=blue)],
                           palette_ref=(0, name), body_h=h))
        body = spr[name]
        # 줄 타래의 늘어진 끝은 한 점이 안 되어 줄이면 맨 아래가 빈 줄로 남는다 — 빈 줄은 빼고 앉힌다.
        body = body[:np.nonzero(body[..., 3].any(axis=1))[0].max() + 1]
        sheet[:, c * CELL:(c + 1) * CELL] = seat(body, CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/charms.png"
    Image.fromarray(build(), "RGBA").save(out)
