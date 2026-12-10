"""고유 재주 셋의 그림(사장 2026-12-01 "고유 재주는 받고") → `assets/art/sig.png`(16×16 칸, 한 줄).

실행: python3 tools/art/sig_ai.py [출력 경로]

원본: `sources/ai/sprites/sig_l_v1.png`(마젠타 판, 시트 L — `docs/art/hub-sprite-prompts.md`)·
`sig_kongi_v1.png`(울리는 머리 한 장, 0372 — `docs/art/kongi-player-prompts.md`), ✦ 지움.
칸(`art::SIG_*`): 0 독 발톱(Naïl), 1 가시 발(모모), 2 갈라지는 열매(도토), 3 울리는 머리(콩이).

재주 나무의 다른 칸은 "동작 그림 × 바뀌는 것"으로 그리고(`app/tree.rs`), 고유 재주만 물건에 가까워 그림을 받았다.
칸 18 안에 들어가게 외곽선 포함 16을 넘지 않는다(`H`는 외곽선 안 키).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gear_ai import fatten  # noqa: E402
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 14
SRC = HERE / "sources" / "ai" / "sprites"
# 이름, 원본, 상자, 외곽선 안 키, 원본 외곽선 굵기(한 블록 px)
ITEMS = [
    ("venom", "sig_l_v1.png", (44, 67, 499, 565), 13, 16),
    ("thorns", "sig_l_v1.png", (557, 66, 1012, 565), 13, 16),
    ("split", "sig_l_v1.png", (1055, 157, 1541, 513), 10, 16),
    # 콩이(0372): 한 장에 하나 — 블록이 약 32px로 크게 왔다. 옆으로 넓어 너비가 14를 넘지 않게 키를 낮춘다.
    ("quake", "sig_kongi_v1.png", (112, 208, 912, 912), 11, 32),
]


def prep_quake(img, frames):
    """울리는 머리의 두 충격 호(크림색)는 두 블록 굵기라 14px로 줄이면 다수결에서 져 사라졌다(빵 덩어리 하나로 보였다) —
    줄이기 전에 원본에서 굵힌다(`gear_ai.fatten`, KB small-sprite-lessons: 사라지는 것은 선)."""
    def cream(a):
        a = a.astype(int)
        return (a[..., 0] > 225) & (a[..., 1] > 210) & (a[..., 2] > 160) & (a[..., 2] < 235)
    return fatten(img, frames["quake"], cream, QUAKE_FATTEN), frames


QUAKE_FATTEN = 20
PREP = {"sig_kongi_v1.png": prep_quake}


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, src, box, h, strip) in enumerate(ITEMS):
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=strip,
                                           prep=PREP.get(src))],
                           palette_ref=(0, name), body_h=h))
        img = spr[name]
        rows = np.nonzero((img[..., 3] > 0).any(1))[0]
        img = img[rows.min():rows.max() + 1]    # 빈 아랫줄이 남으면(울리는 머리) 한 줄 떠서 앉는다
        sheet[:, c * CELL:(c + 1) * CELL] = seat(img, CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/sig.png"
    Image.fromarray(build(), "RGBA").save(out)
