"""Steam 업적 아이콘(0276 S2): 업적마다 두 장(64점 그림 → 256×256 파일) — 열림(색)·잠김(회색). 게임에 이미 있는 그림만 쓴다
(컷씬 일러스트·초상화·스프라이트 — 모두 나노바나나 원본에서 만든 우리 그림, 타일 팩 그림은 쓰지 않는다).

실행: python3 tools/steam/achievement_icons.py        → docs/steam/icons/<API>_ACHIEVED.png·<API>_UNACHIEVED.png(256×256) + 한눈에 보기 sheet.png
이미 있는 아이콘은 다시 만들지 않는다 — 상점에 올라간 것이고, 원본 그림이 그 뒤로 바뀌면 조용히 달라진다(0479).
다시 만들 것은 이름을 준다: python3 tools/steam/achievement_icons.py ACH_…
그림은 64점으로 짓고 4배로 키워 낸다(Steam 권장 256, 최소 64 — Steamworks 업적 문서 2026-11-04).
업적 표는 `src/achievements.rs` — 줄이 바뀌면 여기 `ICONS`도 바꾼다(`cargo test`가 아이콘이 다 있는지 본다).

- 그림: 일러스트·초상화는 게임 점의 2배로 저장돼 있어(초상화 88 = 44점, 일러스트 640 = 320점) 128×128을 잘라 반으로 줄이면
  점이 그대로 64×64에 맞는다(초상화는 64×64를 잘라 그대로 = 32점 × 2). 스프라이트는 정수 배로 키워 가운데에.
- 테두리: 바깥 1px 자두빛 선 + 2px 갈래 색(발자국 `journal::Cat::color`와 같은 색 — 이야기·싸움·탐험·이웃·마을·들판).
- 잠김: 그림을 흑백으로 어둡게, 테두리도 회색 — Steam이 이루기 전에 보여 주는 칸.
"""
import os
import sys

from PIL import Image, ImageOps

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ART = os.path.join(ROOT, 'assets', 'art')
OUT = os.path.join(ROOT, 'docs', 'steam', 'icons')
S = 64
BIG = 256
PLUM = (43, 29, 42)
# journal::Cat::color(0..1) × 255.
CAT = {
    'story': (230, 181, 120),
    'fight': (217, 115, 102),
    'explore': (140, 191, 115),
    'neighbors': (128, 179, 217),
    'village': (217, 140, 191),
    'wild': (237, 214, 107),
}

# (API 이름, 갈래, 그림): ('illust', 파일, 가운데 x, y) — 파일 점 기준, 128×128을 잘라 반으로
#                       ('portrait', 칸 번호, 잘라 낼 왼쪽 위 x, y) — 88칸 안에서 64×64
#                       ('sprite', 파일, 칸 크기, 열, 줄, 배율)
ICONS = [
    ('ACH_TUTORIAL', 'story', ('illust', 'molehill.png', 320, 190)),
    ('ACH_BORI_BACK', 'story', ('illust', 'bori_freed.png', 300, 196)),
    ('ACH_MOMO_FIRST_WIN', 'story', ('portrait', 7, 12, 16)),
    ('ACH_MOMO_BACK', 'story', ('portrait', 13, 12, 10)),
    ('ACH_DOTO_BACK', 'story', ('illust', 'doto_memory.png', 330, 196)),
    ('ACH_SUSU_SPROUT_CLAWS', 'story', ('portrait', 34, 12, 12)),
    ('ACH_KONGI_BACK', 'story', ('illust', 'kongi_door.png', 236, 232)),
    ('ACH_DEEPEST_PLACE', 'story', ('illust', 'halmae_deep.png', 400, 176)),
    ('ACH_CLOVER_BACK', 'story', ('illust', 'clover_cocoon.png', 350, 150)),
    ('ACH_ALL_NEIGHBORS_BACK', 'story', ('illust', 'last_bloom.png', 300, 236)),
    ('ACH_TRUE_ENDING', 'story', ('illust', 'last_bloom.png', 250, 110)),
    ('ACH_ALL_MEMORIES', 'story', ('illust', 'mem_dyed_thread.png', 326, 196)),
    ('ACH_SIDE_BURROW', 'story', ('portrait', 41, 14, 12)),
    ('ACH_MUMU_FREED', 'story', ('portrait', 42, 14, 12)),
    ('ACH_MOMO_DEEPEST', 'story', ('illust', 'momo_deep.png', 590, 230)),
    ('ACH_DOTO_DEEPEST', 'story', ('portrait', 32, 12, 12)),
    ('ACH_KILLS', 'fight', ('portrait', 3, 12, 12)),
    ('ACH_BURST_KILLS', 'fight', ('sprite', 'dig.png', 32, 6, 0, 2)),
    ('ACH_PARRIES', 'fight', ('sprite', 'nail.png', 32, 2, 0, 2)),
    ('ACH_HEAVY_HITS', 'fight', ('sprite', 'nail.png', 32, 7, 1, 2)),
    ('ACH_FINISHERS', 'fight', ('portrait', 9, 12, 12)),
    ('ACH_MOMO_BOWLING', 'fight', ('sprite', 'momo.png', 32, 5, 0, 2)),
    ('ACH_CHESTS', 'explore', ('sprite', 'props.png', 24, 5, 0, 2)),
    ('ACH_BREAKABLES', 'explore', ('sprite', 'props.png', 24, 1, 0, 2)),
    ('ACH_FALLS', 'explore', ('portrait', 2, 12, 12)),
    ('ACH_BESTIARY', 'neighbors', ('sprite', 'chipmunk.png', 24, 0, 0, 2)),
    ('ACH_TALENTS', 'neighbors', ('sprite', 'tree.png', 128, 2, 0, 1)),
    ('ACH_DREAM_RUSH', 'village', ('portrait', 30, 12, 12)),
    ('ACH_VILLAGE_DECOR', 'village', ('portrait', 6, 12, 12)),
    ('ACH_FIRST_KNOT', 'village', ('portrait', 16, 12, 12)),
    # 2장 들판(0479)
    ('ACH_ROOT_DOOR', 'wild', ('illust', 'kongi_beyond.png', 96, 150)),
    ('ACH_HILL_HOME', 'wild', ('portrait', 44, 14, 12)),
    ('ACH_FIGHT_TOGETHER', 'wild', ('portrait', 12, 12, 10)),
    ('ACH_CREEK_BACK', 'wild', ('illust', 'water_gate.png', 226, 240)),
    ('ACH_CANOPY_LIFT', 'wild', ('portrait', 60, 12, 8)),
    ('ACH_GARDEN_OAK', 'wild', ('illust', 'garden_buried.png', 410, 80)),
    ('ACH_GARDEN_SURVEY', 'wild', ('sprite', 'garden_small.png', 16, 1, 0, 3)),
    ('ACH_WIND_BRIDGE', 'wild', ('illust', 'beyond_bridge.png', 350, 110)),
    ('ACH_FIELD_ENDING', 'wild', ('illust', 'ridge_tree.png', 108, 208)),
    ('ACH_NEW_PATHS', 'wild', ('illust', 'ridge_tree.png', 480, 170)),
]


def _bg(color):
    """갈래 색을 자두빛에 섞은 어두운 바탕."""
    return tuple(int(p * 0.62 + c * 0.38) for p, c in zip(PLUM, color)) + (255,)


def picture(src, color):
    kind = src[0]
    base = Image.new('RGBA', (S, S), _bg(color))
    if kind == 'illust':
        _, f, cx, cy = src
        im = Image.open(os.path.join(ART, 'illust', f)).convert('RGBA')
        x0 = max(0, min(im.width - 128, cx - 64))
        y0 = max(0, min(im.height - 128, cy - 64))
        crop = im.crop((x0, y0, x0 + 128, y0 + 128)).resize((S, S), Image.NEAREST)
        base.alpha_composite(crop)
    elif kind == 'portrait':
        _, cell, ox, oy = src
        sheet = Image.open(os.path.join(ART, 'portraits.png')).convert('RGBA')
        px, py = (cell % 12) * 88, (cell // 12) * 88
        crop = sheet.crop((px + ox, py + oy, px + ox + S, py + oy + S))
        base.alpha_composite(crop)
    else:
        _, f, cell, col, row, k = src
        sheet = Image.open(os.path.join(ART, f)).convert('RGBA')
        crop = sheet.crop((col * cell, row * cell, (col + 1) * cell, (row + 1) * cell))
        bb = crop.getbbox()
        if bb:
            crop = crop.crop(bb)
        k = min(k, S // max(crop.width, 1), S // max(crop.height, 1)) or 1
        crop = crop.resize((crop.width * k, crop.height * k), Image.NEAREST)
        base.alpha_composite(crop, ((S - crop.width) // 2, (S - crop.height) // 2 + 2))
    return base


def frame(im, color):
    out = im.copy()
    px = out.load()
    for y in range(S):
        for x in range(S):
            d = min(x, y, S - 1 - x, S - 1 - y)
            if d == 0:
                px[x, y] = PLUM + (255,)
            elif d <= 2:
                px[x, y] = color + (255,)
    return out


def locked(im):
    g = ImageOps.grayscale(im.convert('RGB'))
    g = g.point(lambda v: int(v * 0.5 + 12))
    return frame(Image.merge('RGBA', (g, g, g, Image.new('L', (S, S), 255))), (96, 90, 100))


def main():
    os.makedirs(OUT, exist_ok=True)
    tiles = []
    path = lambda api, tag: os.path.join(OUT, f'{api}_{tag}.png')
    tags = ('ACHIEVED', 'UNACHIEVED')
    for api, cat, src in ICONS:
        if api not in sys.argv[1:] and all(os.path.exists(path(api, t)) for t in tags):
            tiles.append(tuple(Image.open(path(api, t)).resize((S, S), Image.NEAREST) for t in tags))
            continue
        pic = picture(src, CAT[cat])
        on = frame(pic, CAT[cat])
        off = locked(pic)
        # Steam 권장 256×256(최소 64) — 64점 그림을 4배 최근접으로 키워 점을 그대로 둔다.
        # 파일 이름은 Steam 일괄 올리기 규칙 `<API>_ACHIEVED.png`·`<API>_UNACHIEVED.png`(이름으로 업적에 붙는다).
        for im, tag in zip((on, off), tags):
            im.convert('RGB').resize((BIG, BIG), Image.NEAREST).save(path(api, tag))
        tiles.append((on, off))
    # 한눈에 보기: 열 여섯 칸씩 열림 줄 + 잠김 줄.
    cols = 10
    rows = (len(tiles) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * (S + 4), rows * 2 * (S + 4)), (24, 18, 26))
    for i, (on, off) in enumerate(tiles):
        x, y = (i % cols) * (S + 4), (i // cols) * 2 * (S + 4)
        sheet.paste(on.convert('RGB'), (x, y))
        sheet.paste(off.convert('RGB'), (x, y + S + 4))
    sheet.save(os.path.join(OUT, 'sheet.png'))
    print(len(tiles), 'icons')


if __name__ == '__main__':
    main()
