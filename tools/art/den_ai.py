"""굴의 것 다섯(사장 2026-12-01 "확인해 보고 퀄리티가 나쁜 걸 골라내자" → 화면 판정에서 그림으로 바꿀 것) → `assets/art/den.png`(24×24 칸, 한 줄).

실행: python3 tools/art/den_ai.py [출력 경로]

원본: `sources/ai/sprites/misc_k1_v1.png`(마젠타 판, 시트 K1 — `docs/art/hub-sprite-prompts.md`), ✦ 지움.
칸(`art::DEN_*`): 0 문가의 야광버섯, 1 가시뿌리 덤불, 2 묻힌 도토리, 3 바닥의 실 그물, 4 Naïl의 드릴(오른쪽을 본다).

전에는 코드 도형이었다: 글자 T로 보이던 버섯, 낙서 같던 덤불, 어두운 뾰족 덩어리, 흐린 원판에 Y자, 흰 세모.
무기·장신구(`gear_ai.py`)와 같은 길 — 원본 외곽선을 벗기고 줄인 뒤 한 겹을 다시 두른다. 다른 점 둘:
- **실 그물은 외곽선을 두르지 않는다.** 실 사이가 비어 있는 그림이라 가닥마다 짙은 테가 붙으면 검은 그물이 된다. 바닥에 깔린 흰 실로만.
  가닥은 원본에서 한 블록(5px) 굵기라 줄이면(한 점 = 13px) 끊긴다 → 줄이기 전에 흰 실만 1px 불린다(더 불리면 구멍이 메워져 원판이 된다).
- 야광버섯은 빛나는 갓 둘레의 외곽선을 걷는다(`loot_ai.bare_light`와 같은 뜻: 빛나는 것은 테두리 없이).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gear_ai import fatten  # noqa: E402
from sprite_ai import Source, Spec, convert, outline, seat  # noqa: E402

CELL, FOOT = 24, 22
SRC = HERE / "sources" / "ai" / "sprites" / "misc_k1_v1.png"
STRIP = 6
# 이름, 상자, 외곽선 안 키
ITEMS = [
    ("lamp", (11, 65, 163, 214), 9),
    ("thorn", (169, 22, 397, 224), 13),
    ("mine", (409, 84, 577, 214), 8),
    ("web", (584, 41, 818, 230), 13),
    ("drill", (825, 53, 1013, 208), 11),
]


def silk(a):
    """실 그물의 흰 가닥."""
    return (a[..., 0] > 190) & (a[..., 1] > 180) & (a[..., 2] > 170)


def prep(img, frames):
    if "web" in frames:
        img = fatten(img, frames["web"], silk, 1)
    return img, frames


def bare_cap(cell):
    """빛나는 청록 갓 둘레의 외곽선을 걷는다(자루에 맞닿은 선은 남긴다)."""
    rgb, a = cell[..., :3].astype(int), cell[..., 3] > 0
    glow = a & (rgb[..., 2] > 170) & (rgb[..., 1] > 150) & (rgb[..., 0] < 140)
    line = a & (rgb.sum(-1) < 170)
    body = a & ~glow & ~line
    out = cell.copy()
    h, w = a.shape
    four = ((0, 1), (0, -1), (1, 0), (-1, 0))
    eight = four + ((1, 1), (1, -1), (-1, 1), (-1, -1))
    for y in range(h):
        for x in range(w):
            if not line[y, x]:
                continue
            near = lambda m, d: any(0 <= y + dy < h and 0 <= x + dx < w and m[y + dy, x + dx] for dy, dx in d)
            if near(glow, eight) and not near(body, four):
                out[y, x] = 0
    return out


def place(sprite, ring=True):
    """칸에 앉힌다(`seat`와 같은 자리). ring이 거짓이면 외곽선 없이."""
    if ring:
        return seat(sprite, CELL, FOOT)
    h, w = sprite.shape[:2]
    out = np.zeros((CELL, CELL, 4), np.uint8)
    top, left = FOOT - (h - 1), (CELL - w) // 2
    out[top:top + h, left:left + w] = sprite
    return out


def build():
    sheet = np.zeros((CELL, CELL * len(ITEMS), 4), np.uint8)
    for c, (name, box, h) in enumerate(ITEMS):
        # 실 그물은 원본의 짙은 테를 벗기되(strip) 새 테는 두르지 않는다.
        spr = convert(Spec(sources=[Source(SRC, {name: box}, groups={name: name}, tidy=0.0, strip=STRIP, prep=prep)],
                           palette_ref=(0, name), body_h=h))[name]
        if name == "web":
            spr = spr.copy()
            spr[spr[..., :3].astype(int).sum(-1) < 200] = 0     # 가닥 사이에 남은 원본 외곽선 조각
        cell = place(spr, ring=name != "web")
        if name == "drill":
            # 드릴은 게임이 돌리고 뒤집는다 — 칸 한가운데에 둔다(다른 것은 칸 바닥).
            ys = np.nonzero(cell[..., 3].any(1))[0]
            cell = np.roll(cell, (CELL - 1 - ys.max() - ys.min()) // 2, axis=0)
        if name == "lamp":
            cell = bare_cap(cell)
        if name in ("web", "lamp"):
            while not cell[-1, :, 3].any():             # 테가 없는(걷은) 그림도 칸 바닥에 앉힌다
                cell = np.roll(cell, 1, axis=0)
        sheet[:, c * CELL:(c + 1) * CELL] = cell
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/den.png"
    Image.fromarray(build(), "RGBA").save(out)
