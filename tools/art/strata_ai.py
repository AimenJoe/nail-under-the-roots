"""땅 단면 무늬(0327 17) → `assets/art/strata.png`: 내려가는 전환(`render/descent.rs draw_descent`)의 흙·바위 바탕 한 장.

실행: python3 tools/art/strata_ai.py [출력 폴더]   (기본 assets/art)

원본: `sources/ai/strata/<이름>_v<`VERSION`>.png`(사장이 받은 나노바나나 무늬 다섯, 프롬프트 `docs/art/strata-prompts.md`, ✦ 로고는 지움).
결과: 폭 `TILE_W`(좌우로 이어짐) × 깊이 0 m부터 `DEPTH_M` m까지(1 m = 12px, 게임 `DESCENT_PX_PER_M`) + 위로 땅 위 띠 `SKY`줄.
줄 `SKY`가 깊이 0(풀 밑). 그 위 땅 위 띠의 마젠타는 투명 — 게임이 저녁 하늘을 먼저 깐다.

순서
1. 점 격자로 줄이기: 원본 한 점(블록, 정사각 무늬 5.12px·띠 3.58px)의 가운데 반쪽 중앙값 = 게임 1px
   (KB `guides/pixel-art-without-an-artist.md` "블록 가운데 반쪽").
2. 이음매 잇기(image quilting, Efros & Freeman 2001): 무늬를 세로로 이으면 끝 줄이 첫 줄과 안 맞는다(뿌리·바위는 원본이
   이어지지 않았다). 끝 `OVERLAP`줄과 첫 `OVERLAP`줄이 겹치는 띠에서 두 그림의 차가 가장 작은 구불구불한 길을 찾아,
   길 위는 끝 줄·아래는 첫 줄을 쓰고 그만큼 무늬를 줄인다 — 섞지 않으니 색이 탁해지지 않는다. 좌우도 같은 식.
3. 지대 사이: 깊이 `ZONES`의 경계에서 값 잡음 덩어리로 들쭉날쭉하게 넘어간다(바둑판 디더는 홀수 배율에서 얼룩진다 —
   KB 같은 노트 "1px 바둑판", 칸 경계는 "가장자리 불규칙한 반대 재질 얼룩").
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SRC = HERE / "sources" / "ai" / "strata"

PX_PER_M = 12               # render/descent.rs DESCENT_PX_PER_M
OVERLAP = 16                # 이음매를 찾는 띠(px)
TILE_W = 200 - OVERLAP      # 정사각 무늬 200px - 겹침 = 좌우 한 바퀴
DEPTH_M = 150               # 가장 깊은 곳(130 m) 아래로 넉넉히 — 더 깊으면 게임이 마지막 무늬를 되풀이(`DEEP_REPEAT`)
# (무늬, 시작 깊이 m). 땅 위 띠는 따로.
ZONES = [("topsoil", 0), ("roots", 30), ("rock", 60), ("deep", 100)]
SEAM = 4.0                  # 지대 사이 들쭉날쭉한 폭(m, 위아래로)
SURFACE_SOIL = 64           # 땅 위 띠의 흙을 깊이 0부터 몇 px 쓰고 겉흙 무늬로 넘어가나
BLOCK = {"surface": 3.58}   # 나머지는 5.12(뿌리 흙은 격자 찾기가 굵은 뿌리에 속아 37로 잰다 — 같은 모델·같은 크기라 5.12)
# 다시 받은 원본(v1은 큰 뿌리 덩어리 하나 · 4분의 1 조각을 2×2로 붙인 무늬라 화면에서 되풀이가 보였다, 2026-12-03).
VERSION = {"roots": 2, "deep": 2}
MAGENTA_TOL = 120
COLORS = 128


def shrink(name):
    """원본 → 게임 px(블록 가운데 반쪽의 중앙값). 마젠타 칸은 알파 0."""
    a = np.asarray(Image.open(SRC / f"{name}_v{VERSION.get(name, 1)}.png").convert("RGB")).astype(int)
    h, w = a.shape[:2]
    b = BLOCK.get(name, 5.12)
    nx, ny = round(w / b), round(h / b)
    out = np.zeros((ny, nx, 4), np.uint8)
    for j in range(ny):
        y0, y1 = int(j * h / ny), int((j + 1) * h / ny)
        for i in range(nx):
            x0, x1 = int(i * w / nx), int((i + 1) * w / nx)
            mx, my = max(1, (x1 - x0) // 4), max(1, (y1 - y0) // 4)
            c = np.median(a[y0 + my:y1 - my, x0 + mx:x1 - mx].reshape(-1, 3), 0).astype(int)
            mag = abs(c[0] - 255) + c[1] + abs(c[2] - 255) < MAGENTA_TOL
            out[j, i] = (*c, 0 if mag else 255)
    return out


def seam_path(cost):
    """`cost`(겹침 줄 K × 폭 W)의 왼쪽 → 오른쪽 가장 싼 길. 칸마다 경계 줄 번호(0..K) — 위아래로 한 줄씩만 옮겨 간다."""
    k, w = cost.shape
    acc = cost.astype(float).copy()
    back = np.zeros((k, w), int)
    for x in range(1, w):
        for y in range(k):
            lo, hi = max(0, y - 1), min(k, y + 2)
            j = lo + int(np.argmin(acc[lo:hi, x - 1]))
            back[y, x] = j
            acc[y, x] += acc[j, x - 1]
    path = np.zeros(w, int)
    path[-1] = int(np.argmin(acc[:, -1]))
    for x in range(w - 1, 0, -1):
        path[x - 1] = back[path[x], x]
    return path


def wrap_rows(t, k=OVERLAP):
    """세로로 이어 붙게: 끝 k줄(위에서 이어 옴)과 첫 k줄(아래로 이어 감)을 가장 싼 길로 잘라 붙이고 k줄 줄인다."""
    h = t.shape[0]
    a, b = t[h - k:].astype(int), t[:k].astype(int)
    path = seam_path(np.abs(a[..., :3] - b[..., :3]).sum(-1))
    mix = a.copy()
    for x, p in enumerate(path):
        mix[p:, x] = b[p:, x]
    out = t[k:].copy()
    out[h - 2 * k:] = mix.astype(np.uint8)
    return out


def wrap_cols(t, k=OVERLAP):
    return wrap_rows(t.transpose(1, 0, 2), k).transpose(1, 0, 2)


def tile(name):
    t = shrink(name)[:200, :200]
    return wrap_cols(wrap_rows(t))


def surface():
    """땅 위 띠: 좌우로만 이어 붙는다(폭을 무늬와 같은 `TILE_W`로). 줄 0 = 풀 밑 흙의 시작."""
    s = shrink("surface")
    s = wrap_cols(s[:, :TILE_W + OVERLAP])
    opaque = s[..., 3] > 0
    top = opaque.argmax(0)                       # 열마다 첫 땅 줄(풀 끝)
    soil = int(np.median(top)) + 8               # 풀 덤불 밑 ≈ 흙
    return s, soil


def noise(w, h, cell, seed):
    """좌우로 이어지는 값 잡음(0..1), 덩어리 크기 `cell`px(폭이 `cell`의 배수여야 이어진다 — 184 = 23 × 8 = 4 × 46)."""
    rng = np.random.default_rng(seed)
    gx, gy = w // cell, h // cell + 2
    g = rng.random((gy, gx))
    ys, xs = np.mgrid[0:h, 0:w]
    fx, fy = xs / cell, ys / cell
    x0, y0 = fx.astype(int), fy.astype(int)
    tx, ty = fx - x0, fy - y0
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    x1 = (x0 + 1) % gx
    x0 %= gx
    v0 = g[y0, x0] * (1 - tx) + g[y0, x1] * tx
    v1 = g[y0 + 1, x0] * (1 - tx) + g[y0 + 1, x1] * tx
    return v0 * (1 - ty) + v1 * ty


def build():
    w, depth = TILE_W, DEPTH_M * PX_PER_M
    tiles = {n: tile(n) for n, _ in ZONES}
    for n, t in tiles.items():
        assert t.shape[1] == w, (n, t.shape)
    surf, soil0 = surface()
    sky = soil0                                   # 깊이 0 위로 이만큼(풀과 마젠타)
    out = np.zeros((sky + depth, w, 4), np.uint8)
    # 잡음: 큰 물결(경계가 굽이친다) + 작은 덩어리(가장자리가 부서진다).
    n = 0.65 * noise(w, depth, 23, 7) + 0.35 * noise(w, depth, 4, 8)
    ys = np.arange(depth)[:, None]
    zone = np.zeros((depth, w), int)
    for i, (_, m) in enumerate(ZONES[1:], 1):
        edge = m * PX_PER_M + (n - 0.5) * 2 * SEAM * PX_PER_M
        zone[ys >= edge] = i
    for i, (name, _) in enumerate(ZONES):
        t = tiles[name]
        rows = t[np.arange(depth) % t.shape[0]]
        out[sky:][zone == i] = rows[zone == i]
    # 땅 위 띠: 풀까지 그대로, 흙은 `SURFACE_SOIL`px 근처에서 겉흙 무늬로 들쭉날쭉하게 넘어간다.
    out[:sky] = surf[:sky]
    sh = surf.shape[0] - sky
    edge = SURFACE_SOIL + (n[:sh] - 0.5) * 24
    keep = np.arange(sh)[:, None] < edge
    out[sky:sky + sh][keep] = surf[sky:][keep]
    # 색 줄이기: 디더 없는 중앙값 자르기 `COLORS`색(KB 같은 노트 "디더 없이 색 줄이기") — 덩어리가 깨끗해지고 파일이 넷째로 준다.
    q = Image.fromarray(out[..., :3]).quantize(colors=COLORS, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    out[..., :3] = np.asarray(q.convert("RGB"))
    out[out[..., 3] == 0] = 0
    return Image.fromarray(out, "RGBA")


def save(img, path):
    """팔레트 PNG(투명은 색 하나)로 — 웹이 받는 크기."""
    a = np.asarray(img)
    cols, idx = np.unique(a.reshape(-1, 4), axis=0, return_inverse=True)
    p = Image.fromarray(idx.reshape(a.shape[:2]).astype(np.uint8), "P")
    p.putpalette([int(v) for c in cols for v in c[:3]])
    clear = [i for i, c in enumerate(cols) if c[3] == 0]
    p.save(path, optimize=True, **({"transparency": clear[0]} if clear else {}))


if __name__ == "__main__":
    dst = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "assets" / "art"
    img = build()
    save(img, dst / "strata.png")
    print(dst / "strata.png", img.size)
