"""못의 나룻배와 배에 앉은 둘(0496, `docs/art/ch2-waterwood-prompts.md` 9-1) → `assets/art/boat.png`(64×48 칸, 한 줄).

실행: python3 tools/art/boat_ai.py [출력 경로]

원본(**초록** 판, ✦ 지움): `sources/ai/sprites/boat_riders_v1.png` — 빈 긴 배 · 앉은 Naïl · 앉은 포포, 뱃머리·얼굴이 오른쪽.
`boat_riders_together_v1.png`(둘이 탄 한 장)는 앉는 자리와 배 길이의 본보기라 변환하지 않는다.

칸(`art::BOAT_*`): 0 배 · 1 배의 앞 뱃전(가까운 뱃몸 — 탄 이들 위에 한 번 더 그린다) · 2 앉은 Naïl · 3 앉은 포포.
모두 칸 바닥·가운데에 앉는다(발 자리 = 칸 아래 가운데).

**배와 동물의 배율이 다르다.** 한 장에 같은 블록 크기(한 블록 약 10.5px)로 왔지만 그대로 겹치면 배가 둘에게도 비좁다(배 43블록,
동물 26~28블록). 본보기의 배는 동물 너비의 세 배가 넘는다 — 그래서
- 동물은 서 있는 그림과 머리 너비가 같게: Naïl 키 21(머리 16px — 서 있는 시트 17) · 포포 키 20.
- 배는 키 24(원본 한 블록 ≈ 게임 한 점 — 격자를 거의 그대로 읽는다)에 **가로만 1.2배**(줄이기 전 원본에서 늘린다): 54×26.
  키까지 같이 키우면(시안: 키 30) 뱃전이 동물 키의 반이 되어 "큰 통에 든" 그림이 됐다. 원본에서 늘리고 다수결로 한 번만 줄이니
  배의 점도 게임의 한 점이다(줄인 뒤 늘리지 않는다 — 점이 굵어지지 않는다).
앉은 둘의 색은 서 있는 시트의 색으로 맞추고(타고 내릴 때 털빛이 바뀌지 않게), Naïl의 눈은 서 있는 시트와 같은 도장이다.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from nail_ai import eye_shines, stamp_face, tinted_outline  # noqa: E402
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CW, CH, FOOT = 64, 48, 47
SRC = HERE / "sources" / "ai" / "sprites" / "boat_riders_v1.png"
ART = HERE.parent.parent / "assets" / "art"
STRIP = 8
BOAT_STRETCH = 1.2
# 이름 → (상자, 외곽선 안 키)
ITEMS = {
    "boat": ((64, 264, 535, 545), 24),
    "nail_sit": ((600, 190, 892, 577), 21),
    "popo_sit": ((946, 200, 1259, 576), 20),
}
# 앉은 그림의 색을 맞출 서 있는 시트(첫 칸)와 칸 크기.
STAND = {"nail_sit": ("nail.png", 32), "popo_sit": ("popo.png", 32)}
# 앞 뱃전의 윗선(칸 좌표): (이 열부터, 이 줄부터 아래가 앞 뱃전). 배 칸의 점 지도를 보고 적었다 — 뱃전 윗면의 밝은 줄이 시작하는 줄.
# 고물(왼쪽)에서 내려가 가운데가 가장 낮고 뱃머리(오른쪽)로 올라간다. 배 그림이 바뀌면 다시 적는다(`boat_cells_fit` 시험이 본다).
FRONT = [(0, 36), (10, 37), (12, 38), (13, 39), (14, 40), (16, 41), (18, 42), (29, 41), (36, 40), (39, 39), (44, 38),
         (47, 37), (48, 36), (51, 35), (53, 34), (55, 33)]


def green_to_magenta(img, frames):
    """초록 바탕 → 마젠타(변환기가 아는 바탕색). 분홍 발톱·볼이 있어 마젠타로 받지 않았다(9-1). 초록이 뚜렷이 센 점만 바탕."""
    r, g, b = img[..., 0], img[..., 1], img[..., 2]
    img = img.copy()
    img[(g > r + 60) & (g > b + 60) & (g > 120)] = (255, 0, 255)
    return img, frames


def stretch_boat(img, frames):
    """배 상자만 가로로 `BOAT_STRETCH`배(가장 가까운 점) — 줄이기 전이라 점이 굵어지지 않는다."""
    img, frames = green_to_magenta(img, frames)
    x0, y0, x1, y1 = frames["boat"]
    crop = Image.fromarray(img[y0:y1, x0:x1].astype(np.uint8))
    crop = crop.resize((round((x1 - x0) * BOAT_STRETCH), y1 - y0), Image.NEAREST)
    wide = np.full((img.shape[0], crop.width + 40, 3), (255, 0, 255), int)
    wide[y0:y1, 20:20 + crop.width] = np.asarray(crop)
    return wide, {"boat": (20, y0, 20 + crop.width, y1)}


def match_colors(spr, ref):
    """줄인 그림의 색을 서 있는 시트 칸이 쓰는 색 가운데 가장 가까운 것으로(외곽선과 그 물든 색은 빼고)."""
    cols = np.unique(ref[ref[..., 3] > 0][:, :3].reshape(-1, 3), axis=0).astype(int)
    cols = cols[cols.sum(1) > 150]
    out = spr.copy()
    for y, x in zip(*np.nonzero(spr[..., 3] > 0)):
        c = spr[y, x, :3].astype(int)
        out[y, x, :3] = cols[((cols - c) ** 2).sum(1).argmin()]
    return out


def wide_cell(spr):
    """64×48 칸의 바닥·가운데에(외곽선 한 겹)."""
    sq = seat(spr, CW, CW - 1)
    return sq[CW - CH:]


def front_row(x):
    row = FRONT[0][1]
    for x0, r in FRONT:
        if x >= x0:
            row = r
    return row


def build():
    cells = {}
    for name, (box, h) in ITEMS.items():
        prep = stretch_boat if name == "boat" else green_to_magenta
        spr = convert(Spec(sources=[Source(SRC, {name: box}, groups={name: name}, tidy=0.02, strip=STRIP, pink=True, prep=prep)],
                           palette_ref=(0, name), body_h=h))[name]
        if name in STAND:
            sheet, size = STAND[name]
            spr = match_colors(spr, np.asarray(Image.open(ART / sheet).convert("RGBA"))[:size, :size])
        if name == "nail_sit":
            # 줄인 눈은 얼룩이 된다(KB 작은 스프라이트 노트) — 원본의 반짝 자리에 서 있는 시트와 같은 눈을 찍는다.
            src, _ = green_to_magenta(np.asarray(Image.open(SRC).convert("RGB")).astype(int), None)
            spr = stamp_face(spr, eye_shines(src, box))
        cell = wide_cell(spr)
        cells[name] = tinted_outline(cell) if name == "nail_sit" else cell
    front = cells["boat"].copy()
    for x in range(CW):
        front[:front_row(x), x] = 0
    order = [cells["boat"], front, cells["nail_sit"], cells["popo_sit"]]
    sheet = np.zeros((CH, CW * len(order), 4), np.uint8)
    for c, cell in enumerate(order):
        sheet[:, c * CW:(c + 1) * CW] = cell
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/boat.png"
    Image.fromarray(build(), "RGBA").save(out)
