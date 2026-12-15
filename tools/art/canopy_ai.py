"""수관 마을의 것(M6, `docs/art/ch2-canopy-prompts.md` 4) → `assets/art/canopy.png`(48×48 칸, 한 줄).

실행: python3 tools/art/canopy_ai.py [출력 경로]   (조각 크기 표는 `--table`로 찍는다 — `art::CANOPY_SIZE`)

원본(마젠타 판, ✦ 지움):
- `sources/ai/sprites/canopy_big_v1.png` — 하늘다람쥐네 나무 구멍 집 · 넘어진 바구니와 줄 똬리 · 옛 승강대 틀 · 새 승강 바구니 · 까치 둥지
- `sources/ai/sprites/canopy_rope_v1.png` — 밧줄 다리(가로 · 세로) · 연결 자리 말뚝(풀림 · 묶임) · 막힌 속길(덩굴 마개 — 부술 것이라
  `props_ai.py`의 칸으로 옮긴다, `Breakable::Vine`)
- `sources/ai/sprites/canopy_small_v1.png` — 쇠고리 · 병뚜껑 · 씨앗 꼬리표 · 방울 · 까치 고리: 줍는 것·장신구라 그것을 만들 때
  `quests_ai.py`·`charms_ai.py`(16칸)로 옮긴다(물가의 조개 목걸이와 같은 길). 방울만은 줍지 않고 길머리 선반 곁에 걸리므로
  여기 칸 13으로(C-8, 0414).

칸(`art::CANOPY_*`): 0 집, 1 넘어진 바구니, 2 옛 승강대 틀, 3 새 바구니, 4 까치 둥지, 5 말뚝 풀림, 6 말뚝 묶임 — 칸 바닥에 앉는다
(발 자리 = 칸 아래 가운데). 13 윗마을의 방울도 앉는다(뒤에 붙여 앞 칸 번호를 지킨다). 7~9 가로 다리 왼끝·가운데·오른끝, 10~12 세로 다리 위끝·가운데·아래끝 — 칸 왼쪽 위에 붙는다.
다리는 길이가 지도마다 달라서 한 장을 판자 자리에서 셋으로 자른다: 끝 조각 둘 사이에 가운데 조각(판자 하나 + 틈)을 되풀이하면
이음매 없이 이어진다(밧줄 줄은 같은 줄이라 맞는다). 자르는 자리는 줄인 그림의 판자 외곽선을 세어 찾는다.
언덕·물가의 것(`hill_ai.py`·`water_ai.py`)과 같은 길: 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

CELL, FOOT = 48, 47
STRIP_SMALL = 9
SRC = HERE / "sources" / "ai" / "sprites"
BIG, ROPE, SMALL = "canopy_big_v1.png", "canopy_rope_v1.png", "canopy_small_v1.png"
# 앉는 것: (이름, 파일, 외곽선 벗기기(px), 상자, 외곽선 안 키)
SEATED = [
    ("house", BIG, 5, (26, 273, 273, 520), 42),         # 문 칸 + 위 두 칸(48×32 막는 자리)을 덮는다
    ("basket_fallen", BIG, 5, (304, 367, 525, 520), 15),  # 밑동 `]` 한 칸 + 줄 똬리
    ("lift_frame", BIG, 5, (556, 236, 788, 520), 36),
    ("basket_new", BIG, 5, (819, 304, 977, 520), 28),
    ("nest", BIG, 5, (1008, 294, 1318, 520), 31),        # 가지 층에서 올려다보는 먼 둥지(옛 코드 그림 너비 52)
    ("post", ROPE, 5, (688, 294, 835, 473), 15),
    ("post_tied", ROPE, 5, (898, 294, 1014, 462), 14),   # 풀림 15 × 168/179 — 같은 배율
]
# 다리: (이름, 상자, 외곽선 안 키(가로) 또는 너비(세로), 세로인가)
BRIDGE_H = ("bridge_h", (31, 304, 420, 457), 18)
BRIDGE_V = ("bridge_v", (472, 183, 630, 578), 18)
# 다리 뒤의 앉는 것(칸 13~): 윗마을의 방울(C-8 — 길머리 선반 곁 고리에 매단다)
AFTER = [
    ("bell", SMALL, STRIP_SMALL, (829, 273, 1049, 482), 12),
]


def sprite(name, f, strip, box, h):
    return convert(Spec(sources=[Source(SRC / f, {name: box}, groups={name: name}, tidy=0.02, strip=strip)],
                        palette_ref=(0, name), body_h=h))[name]


def plank_cuts(spr, vertical):
    """판자 왼(위) 끝 자리: 다리 한가운데 줄(세로면 칸)은 판자 사이가 비어 있다(허공이 비친다) — 판자가 시작하는 곳."""
    a = spr if not vertical else spr.transpose(1, 0, 2)
    ys = np.nonzero(a[..., 3].any(1))[0]
    mid = (ys[0] + ys[-1]) // 2
    row = a[mid]
    solid = row[..., 3] > 0
    return [x for x in range(1, len(solid)) if solid[x] and not solid[x - 1]]


def bridge_pieces(name, box, size, vertical):
    """다리 한 장을 판자 자리에서 끝 · 가운데 · 끝으로 자른다. 세로 다리는 원본을 눕혀 줄이고 다시 세운다(같은 길)."""
    if vertical:
        # 세로 다리의 너비 = 가로 다리의 키(같은 판자·밧줄 굵기): 원본 너비/키의 비로 키를 정한다.
        w, h = box[2] - box[0], box[3] - box[1]
        spr = sprite(name, ROPE, 5, box, round(size * h / w))
    else:
        spr = sprite(name, ROPE, 5, box, size)
    alpha = spr[..., 3] > 0
    ys, xs = np.nonzero(alpha)
    spr = spr[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    cuts = plank_cuts(spr, vertical)
    # 판자 다섯의 왼 외곽선 다섯이 잡혀야 한다 — 둘째·셋째 사이가 가운데 조각, 다섯째부터가 끝 조각.
    planks = cuts
    assert len(planks) == 5, (name, cuts)
    a, b, e = planks[1], planks[2], planks[4]
    if vertical:
        return [spr[:a], spr[a:b], spr[e:]]
    return [spr[:, :a], spr[:, a:b], spr[:, e:]]


def build():
    return build_with_sizes()[0]


def build_with_sizes():
    cells = []
    for name, f, strip, box, h in SEATED:
        cells.append(seat(sprite(name, f, strip, box, h), CELL, FOOT))
    sizes = []
    for (name, box, size), vertical in ((BRIDGE_H, False), (BRIDGE_V, True)):
        for p in bridge_pieces(name, box, size, vertical):
            cell = np.zeros((CELL, CELL, 4), np.uint8)
            cell[:p.shape[0], :p.shape[1]] = p
            cells.append(cell)
            sizes.append((p.shape[1], p.shape[0]))
    for name, f, strip, box, h in AFTER:
        cells.append(seat(sprite(name, f, strip, box, h), CELL, FOOT))
    return np.concatenate(cells, axis=1), sizes


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    sheet, sizes = build_with_sizes()
    if "--table" in sys.argv:
        print("다리 조각(너비, 키):", sizes)
    out = args[0] if args else "assets/art/canopy.png"
    Image.fromarray(sheet, "RGBA").save(out)
