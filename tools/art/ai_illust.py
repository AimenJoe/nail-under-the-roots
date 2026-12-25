"""나노바나나로 그린 일러스트 원본(tools/art/sources/ai/illust/<장면>.png)을 게임 그림으로 만든다(docs/decisions/0125).

illust.py의 main()이 부른다. 원본이 있으면 그 장면을 이 그림으로 바꿔 끼우고, 없으면 코드로 그린 그림 그대로 둔다.
PNG를 손으로 고치지 않고, 원본에 할 일을 모두 여기에 둔다(같은 원본 = 같은 결과):
  1. 오른쪽 아래 ✦(Gemini 앱 로고)는 원본에서 이미 지웠다(strip_logo.py, 0133).
  2. 팔레트로 줄인다(디더 없이): 채도 높은 색(보라 실·빛나는 눈)에 VIVID_COLORS칸쯤을 색상별 묶음으로 따로 떼고 나머지 REST_COLORS칸.
     한 덩어리로 줄이면 보라 실이 갈색에 묶여 칙칙한 자줏빛이 됐고, 점이 적은 빨간 눈은 묶음 없이는 사라졌다.
     작은 캐릭터는 FOCUS에 자리를 적어 그 색에 FOCUS_COLORS칸을 따로 준다(momo_deep의 모모, 0135).
     FOCUS 자리의 칸은 어두운 선이 DARK_SHARE 넘으면 그 색(윤곽·털 결을 지킨다, title의 Naïl, 0137).
  3. 게임 칸(그림 크기의 절반, 일러스트는 게임 점의 2배 밀도)마다 그 자리에서 가장 흔한 색을 고른다(평균이면 덩어리 경계가 흐려진다).
     다만 칸의 VIVID_SHARE(15%) 넘게 채도 높은 색이면 그 색을 고른다: 작은 빨간 눈(한두 칸)이 흙색에 밀려 사라졌다.
  4. 2배로 키운다(다른 일러스트와 같은 2×2 점).
나노바나나 도트는 진짜 격자가 아니다(한 점이 3~5px로 들쭉날쭉, 자기상관으로 주기가 안 나온다). 그래서 격자를 찾지 않고 칸마다 고른다.
"""
import colorsys
import os

import numpy as np
from PIL import Image

import ref_pack

ROOT = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(ROOT, 'sources', 'ai', 'illust')
VIVID_COLORS = 16
REST_COLORS = 48
VIVID_SHARE = 0.15
FOCUS_COLORS = 12
DARK_SHARE = 0.25
DARK_RATIO = 0.7
# 장면 → 게임 그림 크기(src/illust.rs가 기대하는 크기, docs/art/nano-banana-prompts.md 4의 괄호).
SIZE = {
    'great_tree': (640, 560), 'mother_burrow': (640, 360), 'bori_freed': (640, 360), 'momo_bloom': (640, 360),
    'halmae_deep': (704, 360), 'last_bloom': (640, 440), 'sprout': (640, 360), 'molehill': (640, 360),
    'doto_memory': (640, 360), 'momo_deep': (704, 360), 'kongi_door': (640, 360), 'title': (640, 360),
    'clover_cocoon': (640, 360), 'kongi_beyond': (640, 360),
    # 실의 기억(0273 A): 할매의 지난날. 앨범의 일러스트 칸이 아니라 기억 칸에 나온다(`Illust::LOADED`).
    'mem_forest': (640, 360), 'mem_drought': (640, 360), 'mem_alone': (640, 360),
    'mem_first_sprout': (640, 360), 'mem_dyed_thread': (640, 360),
    # 2장(0339): 앨범 칸은 2장 앨범을 정할 때 — 지금은 `LOADED`에만.
    'ridge_tree': (640, 360),
    'stork_nest': (640, 360),
    'water_gate': (640, 360),
    'garden_buried': (640, 360),
    'beyond_bridge': (640, 360),
    'canopy_top': (640, 360),
    'garden_handover': (640, 360),
    'beyond_caught': (640, 360),
    'beyond_map': (640, 360),
    'ending_lanterns': (640, 360),
    'ending_first_line': (640, 360),
}
# 그림 안의 큰 네 꼭짓점 반짝이(가운데 x, y, 반지름, 원본 px): ✦ 로고와 똑같은 모양이라 로고처럼 보여 지운다(사장).
# 작은 점 반짝이는 남긴다. 밝은 덩어리(채도 낮고 아주 밝은 점 25개 넘음)를 찾아 구름을 빼고 골랐다.
SPARKLES = {
    'momo_bloom': [(326, 501, 11), (804, 456, 9), (710, 510, 11), (279, 456, 9)],
}
# 장면 → 팔레트 FOCUS_COLORS칸을 따로 떼어 줄 자리(원본 px, 자르기 전): 작은 캐릭터의 색. 나머지 색 팔레트에 섞으면 큰 면적 색(실·바위)이
# 칸을 다 차지해, momo_deep의 작은 모모(그림의 1%)의 황갈색 털이 라벤더 회색·꽃잎 빨강이 됐다(점을 빠짐없이 넣어도 분홍 얼룩이 남았다).
FOCUS = {
    'momo_deep': [(745, 225, 835, 340)],
    'kongi_door': [(265, 255, 450, 500)],   # 분홍 몸이 베이지 회색이 됐다
    'kongi_beyond': [(430, 200, 810, 640), (1010, 280, 1270, 520)],   # 콩이(분홍 몸·볼) · 할매 얼굴(감은 눈·볼)
    'title': [(80, 380, 250, 520), (255, 425, 345, 515)],   # 잠든 Naïl(갈색 털이 회색·분홍 덩어리가 됐다)·반딧불 병
    'mem_forest': [(465, 290, 560, 395)],
    'mem_drought': [(465, 290, 560, 395)],
    'mem_alone': [(465, 155, 560, 275)],
    'mem_first_sprout': [(575, 215, 690, 345), (470, 90, 560, 245)],   # 할매 · 도토리와 새싹
    'ridge_tree': [(140, 265, 365, 430), (365, 285, 560, 420)],   # Naïl 얼굴(갈색·주황 목도리가 흐려졌다) · 포포 얼굴(회색 털이 이끼색이 됐다), 0339
    'stork_nest': [(600, 100, 860, 350)],   # 두두(부리·다리의 주황빛 빨강이 벽돌색이 됐다), 0339
    'water_gate': [(320, 380, 470, 560), (470, 190, 650, 330)],   # 콩이(분홍 살이 회색이 됐다) · 다루 얼굴(주황 앞니·노란 연필)
    'beyond_map': [(1125, 165, 1295, 250)],   # 가장자리의 작은 바람 세 줄과 꽃씨(옅은 선이 종이색에 묻혔다), 0488
    # Naïl의 붉은 목도리(갈색 줄기에 묻혔다) · 분홍 코 · 노란 연필(회색이 됐다) · 등불 불꽃(금빛이 빠졌다) — 물건만 좁게 잡는다:
    # 넓게 잡으면 풀·종이가 칸을 차지해 빨강이 안 나온다, 0490
    'ending_first_line': [(765, 378, 875, 448), (748, 335, 800, 395), (572, 372, 628, 482), (712, 222, 772, 305)],
    'mem_dyed_thread': [(460, 300, 570, 380)],   # 할매 얼굴(꼭 감은 눈·볼)   # 작은 할매: 감은 눈·볼 홍조·버섯갓이 흰 덩어리에 묻혔다(0273)
}
# 장면 → 지울 자리(원본 px, 자르기 전): 네모 안을 둘레의 종이 색으로 메운다(`_mend`). 원본은 그대로 두고 여기서 지운다.
MEND = {
    'beyond_map': [(1138, 552, 1252, 665)],   # 프롬프트에 없던 나침반(사장 "나침반도 지워 줘", 0489) — 테두리 선·귀퉁이 무늬는 네모 밖
}
# 세로로 남을 때 자를 높이(0 위·1 아래). 없으면 가운데.
CROP_Y = {}
def _vivid(rgb):
    h, s, v = colorsys.rgb_to_hsv(*(c / 255 for c in rgb))
    return s > 0.42 and v > 0.35


def _palette(points, n):
    if not points:
        return []
    img = Image.new('RGB', (len(points), 1))
    img.putdata(points)
    q = img.quantize(colors=n, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    used = sorted(set(q.getdata()))
    raw = q.getpalette()
    return [tuple(raw[i * 3:i * 3 + 3]) for i in used]


def _vivid_palette(points, n, bins=12, min_points=30):
    """채도 높은 색을 색상별 묶음(12)으로 나눠 묶음마다 팔레트를 만든다. 점이 min_points 넘는 묶음은 적어도 두 칸.
    한 덩어리로 나누면 언덕의 올리브 초록이 칸을 다 차지해, 점 231개뿐인 빨간 눈이 다른 색에 묶여 사라졌다."""
    groups = {}
    for p in points:
        h = colorsys.rgb_to_hsv(*(c / 255 for c in p))[0]
        groups.setdefault(int(h * bins) % bins, []).append(p)
    groups = {k: v for k, v in groups.items() if len(v) >= min_points}
    total = sum(len(v) for v in groups.values()) or 1
    out = []
    for k in sorted(groups):
        out += _palette(groups[k], max(2, round(n * len(groups[k]) / total)))
    return out


def _crop_box(w, h, aspect, y_at=0.5):
    """게임 그림 비율로 자를 자리(나노바나나는 고를 수 있는 비율이 정해져 있다: 2:1 장면은 21:9로 받는다).
    2% 안쪽 차이(16:9 원본 1024×572와 640×360)는 자르지 않는다. 가로로 남으면 가운데, 세로로 남으면 y_at(0 위·1 아래)에서."""
    if abs(w / h - aspect) / aspect <= 0.02:
        return (0, 0, w, h)
    if w / h > aspect:
        nw = round(h * aspect)
        x0 = (w - nw) // 2
        return (x0, 0, x0 + nw, h)
    nh = round(w / aspect)
    y0 = round((h - nh) * y_at)
    return (0, y0, w, y0 + nh)


def _mend(img, box, rounds=4000):
    """네모 안을 둘레에서 번져 들어온 색으로 메운다: 네 변을 잇는 면으로 시작해 이웃 넷의 평균을 되풀이한다(라플라스).

    옆의 종이를 오려 덮으면 네모 자국이 남는다 — 종이는 얼룩이 넓게 번져 있어 자리마다 밝기가 다르다. 둘레 값에서 풀면
    네 변에서 이어지고 안쪽은 매끈하다(그 뒤 팔레트 줄이기·줄이기에서 둘레와 같은 색 띠가 된다).
    """
    x0, y0, x1, y1 = box
    a = np.asarray(img, np.float64)
    p = a[y0 - 1:y1 + 1, x0 - 1:x1 + 1].copy()   # 둘레 한 줄 포함
    h, w = p.shape[:2]
    v, u = np.linspace(0, 1, h)[:, None, None], np.linspace(0, 1, w)[None, :, None]
    top, bot, left, right = p[:1], p[-1:], p[:, :1], p[:, -1:]
    coons = ((1 - v) * top + v * bot + (1 - u) * left + u * right
             - ((1 - u) * (1 - v) * p[0, 0] + u * (1 - v) * p[0, -1] + (1 - u) * v * p[-1, 0] + u * v * p[-1, -1]))
    p[1:-1, 1:-1] = coons[1:-1, 1:-1]
    for _ in range(rounds):
        p[1:-1, 1:-1] = (p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]) / 4
    a[y0:y1, x0:x1] = p[1:-1, 1:-1]
    return Image.fromarray(np.clip(a + 0.5, 0, 255).astype(np.uint8), 'RGB')


def scene(name, size=None):
    """원본이 있으면 size(게임 그림 크기, 짝수, 없으면 SIZE)의 그림, 없으면 None."""
    size = size or SIZE.get(name)
    path = os.path.join(SRC, f'{name}.png')
    if not os.path.exists(path):
        return None
    img = Image.open(path).convert('RGB')
    for star in SPARKLES.get(name, ()):
        ref_pack.erase_star_at(img, *star)
    # 지울 자리는 메운 그림을 따로 둔다: 팔레트는 받은 그림에서 그대로 뽑아야 그림의 다른 곳이 점 하나도 안 바뀐다
    # (메운 그림에서 뽑으면 지운 것의 색이 빠져 팔레트가 다시 나뉘고, 지도 전체의 색이 조금씩 옮겨 갔다, 0489).
    mended = img
    for box in MEND.get(name, ()):
        mended = _mend(mended, box)
    # 자리 안의 어두운 바탕(밝기 합 150 아래)은 빼고 캐릭터 색만: 넣으면 칸 대부분이 바탕 검정에 갔다.
    # 채도 높은 점도 넣는다: 따뜻한 굴 방 안에서는 털·목도리가 다 채도 높은 색이라 빼면 Naïl이 회색·분홍이 됐다(title).
    focus = [p for box in FOCUS.get(name, ()) for p in img.crop(box).getdata() if sum(p) > 150]
    crop = _crop_box(*img.size, size[0] / size[1], CROP_Y.get(name, 0.5))
    img, mended = img.crop(crop), mended.crop(crop)
    w, h = img.size
    # 팔레트: 나머지 색은 점을 고르게 뽑아(전부 쓰면 느리다), 채도 높은 색은 원본 점을 전부 쓴다.
    # 4칸마다 뽑았더니 빨간 눈(눈 하나 3×2px)이 빠져 팔레트에 빨강이 없었다.
    allpx = list(img.getdata())
    vivid = [p for p in allpx if _vivid(p)]
    rest = [p for p in allpx[::16] if not _vivid(p)]
    entries = _vivid_palette(vivid, VIVID_COLORS) + _palette(rest, REST_COLORS) + _palette(focus, FOCUS_COLORS)
    pal = Image.new('P', (1, 1))
    flat = [v for c in entries for v in c]
    pal.putpalette(flat + flat[-3:] * (256 - len(entries)))
    idx = np.asarray(mended.quantize(palette=pal, dither=Image.Dither.NONE))
    is_vivid = np.array([_vivid(c) for c in entries] + [False] * (256 - len(entries)))
    k = len(entries)
    lum = np.array([0.3 * r + 0.59 * g + 0.11 * b for r, g, b in entries])
    gw, gh = size[0] // 2, size[1] // 2
    in_focus = np.zeros((gh, gw), bool)
    for x0, y0, x1, y1 in FOCUS.get(name, ()):
        cx0, cy0 = (x0 - crop[0]) * gw // w, (y0 - crop[1]) * gh // h
        cx1, cy1 = -(-(x1 - crop[0]) * gw // w), -(-(y1 - crop[1]) * gh // h)
        in_focus[max(cy0, 0):max(cy1, 0), max(cx0, 0):max(cx1, 0)] = True
    out = np.zeros((gh, gw), np.int32)
    for j in range(gh):
        y0, y1 = j * h // gh, (j + 1) * h // gh
        for i in range(gw):
            x0, x1 = i * w // gw, (i + 1) * w // gw
            counts = np.bincount(idx[y0:y1, x0:x1].ravel(), minlength=k)[:k]
            if in_focus[j, i]:
                # 캐릭터 자리: 칸의 DARK_SHARE 넘게 어두운 선(칸 가운데 밝기의 DARK_RATIO 아래)이면 그 색.
                # 3px쯤인 윤곽·털 결이 칸(원본 3px)에서 가장 흔한 색에 밀려, 굴 방과 같은 황갈색 Naïl이 바탕에 녹았다(title).
                order = np.repeat(lum[:k], counts)
                dark = counts * (lum[:k] < DARK_RATIO * np.median(order))
                if dark.sum() > DARK_SHARE * counts.sum():
                    out[j, i] = dark.argmax()
                    continue
            vc = counts * is_vivid[:k]
            if vc.sum() > VIVID_SHARE * counts.sum():
                out[j, i] = vc.argmax()
            else:
                out[j, i] = counts.argmax()
    colors = np.array(entries, np.uint8)
    return Image.fromarray(colors[out], 'RGB').resize(size, Image.NEAREST)
