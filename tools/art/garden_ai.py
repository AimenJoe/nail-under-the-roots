"""잊힌 정원의 것(M7, `docs/art/ch2-garden-prompts.md` 4) → `assets/art/garden.png`(48칸 한 줄) · `garden_vine.png`(24칸 한 줄).

실행: python3 tools/art/garden_ai.py            (세 장 다)
      python3 tools/art/garden_ai.py vine       (한 장만 — big · vine · small · oak)

원본(마젠타 판, ✦ 지움):
- `sources/ai/sprites/garden_big_v1.png` — 가림막(펴짐 · 걷힘) · 씨앗 항아리 줄 · 문 덩굴 · 울리지 않는 방울과 긁힌 돌
- `sources/ai/sprites/garden_cellar_v1.png` — 씨앗 굴 어귀 한 장(`docs/art/ch2-garden-prompts.md` 4-5, 원본 한 점이 18px): 밝은 흙
  둔덕에 박힌 돌 문틀, 짚 지붕과 문 위의 꼬리표 → `garden.png`의 칸 5(0490)
- `sources/ai/sprites/garden_vine_v1.png` — 덩굴씨 · 자라는 덩굴 · 길이 된 덩굴 · 벽이 된 덩굴 · 시든 덩굴 · 덩굴 덫(섬 · 누움) · 심는 자리
- `sources/ai/sprites/garden_small_v1.png` — 씨앗 꼬리표 셋(언덕 · 물가 · 수관) · 씨앗 셋(띠풀 씨 · 부들 솜 · 덩굴 꼬투리) ·
  어치의 도토리 · 푸른 깃 → `garden_small.png`(16칸, `trail`의 심는 자리·줍는 씨앗, 0417. 깃은 장신구가 될 때 `charms_ai.py`로)
- `sources/ai/sprites/garden_oak_v1.png` — 참나무 · 감은 덩굴 고리 → `garden_oak.png`(64칸, 0418 — 원본 한 점이 약 13.7px라
  원본 해상도에 가까운 키 56으로 찍고, 지도의 밑동 벽을 거기 맞춰 줄였다. 고리는 같은 배율 — `yards`를 하나 풀 때마다 한 겹 걷힌다)

칸(`art::GARDEN_*`): 0 가림막 펴짐, 1 가림막 걷힘(둘은 같은 배율 — 같은 기둥), 2 씨앗 항아리 줄, 3 문 덩굴, 4 방울과 돌,
5 씨앗 굴 어귀 — 칸 바닥에 앉는다(발 = 칸 아래 가운데). 덩굴(`art::GARDEN_VINE_*`, 24칸, 발 23 — 지도 칸 16의 바닥 줄에 맞춘다): 0 덩굴씨, 1 자라는 덩굴,
2 길(너비 16 = 지도 칸 하나), 3 벽(너비 16), 4 시든 덩굴, 5 덫 섬, 6 덫 누움, 7 심는 자리.
참나무(`art::GARDEN_OAK_*`, 64칸, 발 63): 0 참나무, 1 감은 덩굴 고리(줄기에 겹쳐 그린다), 2 어린 참나무(마을 텃밭, 0430).
작은 것(`art::GARDEN_SMALL_*`, 16칸, 발 15): 0~2 꼬리표 언덕·물가·수관(같은 배율), 3 띠풀 씨, 4 부들 솜, 5 덩굴 꼬투리, 6 도토리, 7 깃.
언덕·물가·수관의 것과 같은 길: 원본 외곽선(한 블록)을 벗기고 줄인 뒤 한 겹을 다시 두른다.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sprite_ai import Source, Spec, convert, seat  # noqa: E402

SRC = HERE / "sources" / "ai" / "sprites"
BIG, VINE, SMALL, OAK = "garden_big_v1.png", "garden_vine_v1.png", "garden_small_v1.png", "garden_oak_v1.png"
CELLAR = "garden_cellar_v1.png"
STRIP = 5

# 큰 것(48칸, 발 47): (무리 — 같은 무리는 같은 배율, 무리의 기준 이름, 외곽선 안 키, [(이름, 상자)])
CELL, FOOT = 48, 47
BIG_GROUPS = [
    ("screen_open", 26, [("screen_open", (24, 256, 264, 500)), ("screen_rolled", (288, 256, 528, 500))]),
    ("jars", 22, [("jars", (548, 344, 788, 500))]),
    ("gate", 30, [("gate", (812, 328, 1056, 500))]),
    ("bell", 16, [("bell", (1080, 380, 1320, 500))]),
]
# 큰 것 뒤에 붙는 다른 원본의 칸: (파일, 외곽선 벗기기, 기준 이름, 외곽선 안 키, [(이름, 상자)]) — 씨앗 굴 어귀는 40×25(풀뿌리 굴 어귀
# 31×19보다 한 단 크게: 돌 문틀과 꼬리표가 읽히는 가장 작은 크기).
BIG_MORE = [
    (CELLAR, 18, "cellar", 24, [("cellar", (126, 144, 1026, 720))]),
]
# 덩굴(24칸, 발 23): 길·벽은 너비가 지도 칸 하나(외곽선까지 16)가 되게 키를 골랐다.
VCELL, VFOOT = 24, 23
VINE_GROUPS = [
    ("seed", 8, [("seed", (36, 304, 252, 436))]),
    ("grow", 12, [("grow", (324, 232, 540, 436))]),
    ("path", 11, [("path", (620, 268, 820, 432))]),
    ("wall", 20, [("wall", (900, 108, 1120, 432))]),
    ("dry", 8, [("dry", (32, 620, 252, 748))]),
    ("trap_up", 16, [("trap_up", (340, 520, 524, 748))]),
    ("trap_down", 8, [("trap_down", (600, 600, 840, 748))]),
    ("spot", 8, [("spot", (888, 612, 1128, 748))]),
]

# 작은 것(16칸, 발 15): 꼬리표 셋은 한 배율.
SCELL, SFOOT = 16, 15
SMALL_GROUPS = [
    ("tag_hill", 15, [("tag_hill", (72, 64, 260, 324)), ("tag_water", (412, 64, 596, 324)),
                      ("tag_canopy", (744, 64, 932, 324))]),
    ("grass_seed", 12, [("grass_seed", (1072, 72, 1280, 324))]),
    ("reed_fluff", 12, [("reed_fluff", (64, 440, 284, 692))]),
    ("vine_pod", 10, [("vine_pod", (388, 440, 620, 680))]),
    ("acorn", 10, [("acorn", (736, 452, 944, 680))]),
    ("feather", 12, [("feather", (1060, 440, 1292, 692))]),
]

# 참나무(64칸, 발 63): 나무와 고리는 한 배율.
OCELL, OFOOT = 64, 63
OAK_GROUPS = [
    ("oak", 56, [("oak", (28, 25, 650, 718)), ("ring", (780, 225, 1235, 520))]),
    # 마을 텃밭에서 자란 어린 참나무(0430): 같은 나무를 반 키로 — 정원 참나무의 아이로 읽힌다.
    ("sapling", 28, [("sapling", (28, 25, 650, 718))]),
]


def group(f, ref, h, items, strip=STRIP):
    frames = dict(items)
    return convert(Spec(sources=[Source(SRC / f, frames, groups=dict.fromkeys(frames, ref), tidy=0.02, strip=strip)],
                        palette_ref=(0, ref), body_h=h))


def sheet(f, groups, cell, foot):
    cells = []
    for ref, h, items in groups:
        spr = group(f, ref, h, items)
        cells += [seat(spr[name], cell, foot) for name, _ in items]
    return np.concatenate(cells, axis=1)


def build(which=None):
    if which == "vine":
        return sheet(VINE, VINE_GROUPS, VCELL, VFOOT)
    if which == "small":
        return sheet(SMALL, SMALL_GROUPS, SCELL, SFOOT)
    if which == "oak":
        return sheet(OAK, OAK_GROUPS, OCELL, OFOOT)
    more = [seat(group(f, ref, h, items, strip)[name], CELL, FOOT)
            for f, strip, ref, h, items in BIG_MORE for name, _ in items]
    return np.concatenate([sheet(BIG, BIG_GROUPS, CELL, FOOT)] + more, axis=1)


def sizes(img, cell):
    """칸마다 그림의 (너비, 키) — `art::GARDEN_SIZE`·`GARDEN_VINE_SIZE`."""
    out = []
    for i in range(img.shape[1] // cell):
        a = img[:, i * cell:(i + 1) * cell, 3] > 0
        ys, xs = np.nonzero(a)
        out.append((int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1)))
    return out


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    for which, out, cell in ((None, "assets/art/garden.png", CELL), ("vine", "assets/art/garden_vine.png", VCELL),
                             ("small", "assets/art/garden_small.png", SCELL), ("oak", "assets/art/garden_oak.png", OCELL)):
        if args and (which or "big") not in args:
            continue
        img = build(which)
        Image.fromarray(img, "RGBA").save(out)
        print(out, sizes(img, cell))
