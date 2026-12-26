"""무기 그림(사장 2026-12-01 "각종 무기 등의 아이템들은 이미지 필요 없어?") → `assets/art/gear.png`(16×16 칸, 발바닥 14, 한 줄).

실행: python3 tools/art/gear_ai.py [출력 경로]

원본: `sources/ai/sprites/gear_g1_v1.png`(Naïl 발톱 넷)·`gear_g2_v2.png`(모모의 뒷발 무기 다섯, 파란 바탕)·
`gear_g3_v1.png`(도토가 던지는 것 다섯)·`gear_g4_v1.png`(언덕의 무기 셋, 파란 바탕, 0358)·`gear_g5_v1.png`(콩이 투구 다섯, 파란 바탕, 0372)·`gear_g6_v1.png`(콩이의 언덕 투구·물가 숲 굴의 무기 넷, 마젠타, 0452)·`gear_g7_v1.png`(수관 굴의 무기 넷, 마젠타, 0458)·`gear_g8_v1.png`(정원 돌담 굴의 무기 넷, 마젠타, 0463), ✦ 지움. 그림체 판(`ref_hub_style.png`, G2는 파란 바탕 판)만 붙여 받았다
(`docs/art/hub-sprite-prompts.md` 시트 G).
**칸 번호 = 무기 번호**(`equipment::WEAPONS`의 자리) — 그림이 없는 무기의 칸은 비워 두고 게임은 옛 코드 그림을 그린다
(`art::GEAR_H`가 0인 칸): 독 발톱(자리만 남은 줄).

전에는 종류마다 한 꼴(막대 셋·띠·열매)에 색만 달랐다. 줍는 것(`loot_ai.py`)과 같은 길: 원본 외곽선(한 블록)을 벗기고
줄인 뒤 한 겹을 다시 두른다. `H`는 외곽선 안 키 — 가방 칸(22px) 안에 들어가게 너비·키 어느 쪽도 12를 넘지 않게 잡는다.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 16, 14
COUNT = 36                      # `equipment::WEAPONS`의 줄 수
SRC = HERE / "sources" / "ai" / "sprites"
# 무기 번호, 이름, 원본, 상자, 외곽선 안 키, 원본 외곽선 굵기(한 블록 px)
ITEMS = [
    (0, "sprout", "gear_g1_v1.png", (58, 51, 507, 488), 12, 21),
    (1, "mole", "gear_g1_v1.png", (595, 51, 949, 488), 12, 21),
    (2, "stone", "gear_g1_v1.png", (1061, 29, 1474, 488), 12, 21),
    (12, "beetle", "gear_g1_v1.png", (1623, 29, 1971, 488), 12, 21),
    (4, "kick", "gear_g2_v2.png", (12, 48, 197, 213), 11, 8),
    (6, "briar", "gear_g2_v2.png", (220, 41, 398, 213), 12, 8),
    (7, "pebble", "gear_g2_v2.png", (420, 71, 604, 213), 9, 8),
    (8, "petal", "gear_g2_v2.png", (620, 56, 811, 213), 10, 8),
    (13, "sandal", "gear_g2_v2.png", (827, 56, 1009, 213), 10, 8),
    (5, "acorn", "gear_g3_v1.png", (113, 37, 380, 433), 12, 16),
    (9, "pine", "gear_g3_v1.png", (540, 37, 847, 433), 12, 16),
    (10, "walnut", "gear_g3_v1.png", (949, 37, 1310, 433), 12, 16),
    (11, "chestnut", "gear_g3_v1.png", (1407, 37, 1811, 448), 12, 16),
    (14, "seeds", "gear_g3_v1.png", (1910, 58, 2308, 433), 12, 16),
    # 콩이 투구 다섯(0372, 파란 바탕 — 달팽이의 연보라·버섯의 붉은빛). 옆으로 넓은 꼴이라 너비가 12를 넘지 않게 키를 낮춘다.
    (15, "bark", "gear_g5_v1.png", (20, 154, 194, 302), 8, 8),
    (16, "band", "gear_g5_v1.png", (225, 137, 390, 302), 11, 8),
    (17, "snail", "gear_g5_v1.png", (421, 163, 603, 302), 9, 8),
    (18, "helm", "gear_g5_v1.png", (634, 145, 799, 302), 11, 8),
    (19, "cap", "gear_g5_v1.png", (831, 154, 1004, 285), 8, 8),
    # 언덕의 무기 셋(0358): 잔가지 발톱·황새 깃 각반·도꼬마리. 흰 깃이 있어 파란 바탕으로 받았다(G2와 같은 바꾸기).
    # 원본이 이미 한 블록 16px의 큰 도트라 안 키를 블록 수 그대로(14) — 한 블록 = 한 점. 12로 줄이면 도꼬마리의
    # 가시(한 블록 굵기)가 다수결에서 져 사라지고 딱정벌레처럼 보였다(KB `agent-sprite-forge-small-sprite-lessons`).
    (20, "twig", "gear_g4_v1.png", (79, 160, 288, 416), 14, 16),
    (21, "feather", "gear_g4_v1.png", (384, 160, 640, 416), 14, 16),
    # 도꼬마리는 다시 받았다(v2, 2026-12-08): v1은 옆 가시가 좌우 쌍이라 가방 칸에서 벌레(다리)처럼 읽혔다.
    # v2는 v1을 고친 판이라 그림체는 같고 캔버스만 1344폭(한 블록 21px).
    (22, "burr", "gear_g4_v2.png", (945, 211, 1239, 546), 14, 21),
    # 콩이의 언덕 투구 + 물가 숲 굴의 무기 넷(0452, G6 — 마젠타 바탕, 한 블록 8px). 둥근 투구·조개·돌은 옆으로 넓어 키를 낮춘다.
    (23, "rootcap", "gear_g6_v1.png", (24, 64, 184, 224), 11, 8),
    (27, "mussel", "gear_g6_v1.png", (232, 80, 384, 208), 9, 8),
    (24, "pincer", "gear_g6_v1.png", (440, 64, 592, 224), 12, 8),
    (25, "reed", "gear_g6_v1.png", (656, 56, 776, 224), 12, 8),
    (26, "skip", "gear_g6_v1.png", (848, 96, 992, 200), 8, 8),
    # 수관 굴의 무기 넷(0458, G7 — 마젠타 바탕, 한 블록 약 10px). 각반·투구는 옆으로 넓어 키를 낮춘다.
    (28, "sting", "gear_g7_v1.png", (44, 244, 313, 512), 12, 10),
    (29, "bough", "gear_g7_v1.png", (380, 244, 628, 512), 10, 10),
    (30, "samara", "gear_g7_v1.png", (706, 244, 974, 512), 12, 10),
    (31, "horn", "gear_g7_v1.png", (1031, 244, 1300, 512), 10, 10),
    # 정원 돌담 굴의 무기 넷(0463, G8 — 마젠타 바탕, 한 블록 16px). 원본 안쪽 블록 수: 낫 23×23·덧신 24×17·진흙 24×13·
    # 깍정이 24×20 — 너비가 12를 넘지 않게 키를 잡는다(덧신·진흙·깍정이는 옆으로 넓다).
    (32, "scythe", "gear_g8_v1.png", (56, 56, 472, 473), 12, 16),
    (33, "goo", "gear_g8_v1.png", (551, 120, 984, 441), 8, 16),
    (34, "mudball", "gear_g8_v1.png", (1063, 136, 1496, 392), 6, 16),
    (35, "acorncap", "gear_g8_v1.png", (1575, 72, 2008, 441), 10, 16),
]


def fatten(img, box, is_part, px):
    """상자 안에서 `is_part`(색 → 참)인 점을 사방으로 px만큼 불린다(새 점은 곁의 그 색).

    가는 발톱은 원본에서 한 블록(약 20px) 굵기인데 줄이면 한 점이 30px쯤이라 다수결에서 져 사라졌다 — 새싹 발톱이
    발톱 없는 장갑으로 나왔다. KB `agent-sprite-forge-small-sprite-lessons`: 줄일 때 사라지는 것은 선이고, 꼭 남아야
    하는 것은 줄이기 전 큰 그림에서 손본다.
    """
    x0, y0, x1, y1 = box
    a = img[y0:y1, x0:x1].copy()
    m = is_part(a)
    for _ in range(px):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            src = np.roll(m, (dy, dx), (0, 1))
            new = src & ~m
            a[new] = np.roll(a, (dy, dx), (0, 1))[new]
            m = m | new
    img[y0:y1, x0:x1] = a
    return img


def soften(img, box, depth, to):
    """상자 안에서 바탕에서 depth px보다 깊이 든 어두운 점(안쪽 줄무늬)을 `to` 색으로.

    해바라기씨의 줄무늬는 외곽선과 같은 색이라 외곽선을 벗길 때 같이 뜯겨 씨앗이 조각났다.
    """
    x0, y0, x1, y1 = box
    a = img[y0:y1, x0:x1]
    near = (np.minimum(a[..., 0], a[..., 2]) - a[..., 1]) >= 60
    for _ in range(depth):
        g = near.copy()
        g[1:] |= near[:-1]
        g[:-1] |= near[1:]
        g[:, 1:] |= near[:, :-1]
        g[:, :-1] |= near[:, 1:]
        near = g
    a[(a.sum(-1) < 200) & ~near] = to
    return img


def pale_green(a):
    return (a[..., 1] > 200) & (a[..., 0] > 140) & (a[..., 2] > 110) & (a[..., 2] < 200)


def cream(a):
    return (a[..., 0] > 225) & (a[..., 1] > 200) & (a[..., 2] > 150)


def prep_g1(img, frames):
    img = fatten(img, frames["sprout"], pale_green, 9) if "sprout" in frames else img
    img = fatten(img, frames["mole"], cream, 7) if "mole" in frames else img
    return img, frames


def prep_g3(img, frames):
    if "seeds" in frames:
        img = soften(img, frames["seeds"], 20, (176, 150, 104))
    return img, frames


def prep_g2(img, frames):
    """파란 바탕 → 마젠타. 모모 것은 분홍(꽃잎·띠)이 있어 마젠타 바탕을 주문하면 모델이 바탕을 바꿔 왔다(처음 받은 G2는 흰 바탕에
    흰 발) — 그래서 파랑으로 받고 여기서 변환기가 아는 바탕색으로 바꾼다. 파랑이 다른 색보다 뚜렷이 센 점만 바탕이다
    (조약돌의 푸른 기 도는 회색은 차이가 20쯤이라 남는다)."""
    r, g, b = img[..., 0], img[..., 1], img[..., 2]
    bg = (b > r + 60) & (b > g + 60) & (b > 120)
    img = img.copy()
    img[bg] = (255, 0, 255)
    return img, frames


def prep_g4(img, frames):
    """파란 바탕 → 마젠타(G2와 같다) + 황새 깃 끝의 검정을 외곽선보다 밝은 먹색으로. 깃 끝(무채색, RGB 합 100쯤)이
    외곽선(자줏빛 먹)과 같이 "바탕에서 한 블록 안의 어두운 점"이라 벗겨져 깃이 흰 덩어리로 남았다."""
    img, frames = prep_g2(img, frames)
    if "feather" in frames:
        x0, y0, x1, y1 = frames["feather"]
        a = img[y0:y1, x0:x1].astype(int)
        r, g, b = a[..., 0], a[..., 1], a[..., 2]
        tip = (abs(r - g) < 14) & (a.sum(-1) < 200) & (b >= r)
        img = img.copy()
        img[y0:y1, x0:x1][tip] = (72, 72, 84)
    return img, frames


PREP = {"gear_g1_v1.png": prep_g1, "gear_g2_v2.png": prep_g2, "gear_g3_v1.png": prep_g3, "gear_g4_v1.png": prep_g4, "gear_g4_v2.png": prep_g2, "gear_g5_v1.png": prep_g2}
PINK = {"gear_g2_v2.png", "gear_g5_v1.png"}      # 진분홍이 있는 원본: 바탕을 "R≈B인 마젠타"로만 본다(`Source.pink`)


def build():
    sheet = np.zeros((CELL, CELL * COUNT, 4), np.uint8)
    for c, name, src, box, h, strip in ITEMS:
        spr = convert(Spec(sources=[Source(SRC / src, {name: box}, groups={name: name}, tidy=0.0, strip=strip,
                                           prep=PREP.get(src), pink=src in PINK)],
                           palette_ref=(0, name), body_h=h))
        sheet[:, c * CELL:(c + 1) * CELL] = seat(spr[name], CELL, FOOT)
    return sheet


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/art/gear.png"
    Image.fromarray(build(), "RGBA").save(out)
