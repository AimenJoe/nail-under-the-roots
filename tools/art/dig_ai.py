"""파 내려가기 영상(0327) → `assets/art/dig_<캐릭터>.png`: 땅 단면 전환에서 화면 가운데 나오는 캐릭터, 한 줄 30칸.

실행: python3 tools/art/dig_ai.py [출력 폴더]   (기본 assets/art — dig_nail.png·dig_momo.png·dig_doto.png·dig_kongi.png)

원본: `sources/ai/sprites/dig_<캐릭터>_v1.gif`(사장이 받은 영상 30칸·10fps, 640×360, 바탕 짙은 흙색 — 캐릭터마다 `CLIPS`의 `bg`).
칸 차례는 영상마다 조금 다르다(게임 쪽 표 `render/descent.rs DIG_CLIPS`): Naïl 0~9 파 들어감 · 10~17 봄 · 18 윙크 · 19~21 돌아섬 ·
22~25 뱅글뱅글 · 26~29 가라앉음, 모모는 두 영상을 이었다(`TAKES` — v2 0~9 · 10~11 고개 듦 · 12~19 윙크 · 20~22 머리부터 파고듦 ·
23~29 꼬리만 + v1 회오리 24·25 → 시트 30·31, 32칸),
도토 0~10 · 11~13 봄 · 14~16 윙크 · 17~19 돌아섬 · 20~29 꼬리를 세운 채 뱅글뱅글 가라앉음,
콩이(0372, 512×288로 받음) 0~9 · 10 고개 듦 · 11~17 봄·윙크 · 18~22 머리부터 파고듦 · 23~27 회오리 · 28~29 꼬리만.

영상은 점 격자가 없다(압축으로 흐려짐) → `sprite_ai`의 칸마다 그림 둘레로 자르는 줄이기를 쓰지 않고(칸마다 자리가 달라지면
가라앉는 움직임이 사라진다), 모든 칸을 같은 창 `WIN`·같은 배율 `SCALE`로 줄인다:
- 바탕: `BG`에서 RGB 차 합 `TOL` 안이면 버린다(구멍 속 짙은 흙도 같이 빠진다 — 게임은 판 굴 기둥이 뒤에 있다).
- 원본 외곽선: 바탕에서 `STRIP` px 안의 짙은 점은 버리고(줄이면 선이 두 겹), 다 줄인 뒤 몸 덩어리에만 1px 외곽선.
  흙먼지·회오리 줄은 외곽선 없이(외곽선을 두르면 무겁게 뭉친다).
- 눈·코·입: 바탕에서 먼 짙은 점(`ink`)이 한 칸의 `INK_SHARE` 넘게 차면 그 칸은 외곽선 색 — 다수결로 줄이면 눈이 털에 묻힌다
  (KB `reference/assets/agent-sprite-forge-small-sprite-lessons.md`).
색표는 `sprite_ai.shared_palette`(원본에 있는 색만).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageSequence

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import sprite_ai as sa  # noqa: E402

SRC = HERE / "sources" / "ai" / "sprites"
# 캐릭터 → 바탕색, 창(x0, y0, x1, y1 — 크기는 모두 384×320, 오른쪽 아래 영상 표지는 밖).
# 도토는 꼬리가 높아 창을 20px 올린다 — 게임은 `art::DIG_SHEETS`의 몸 가운데로 맞춘다.
CLIPS = {
    "nail": ((51, 41, 33), (128, 20, 512, 340)),
    "momo": ((48, 38, 28), (128, 20, 512, 340)),
    "doto": ((47, 38, 29), (128, 0, 512, 320)),
    # 콩이(0372): 영상이 512×288로 왔다(다른 셋은 640×360) — 창을 1/1.25로, 배율을 1.25배로(`SIZE`) 해서 칸 크기를 같게.
    "kongi": ((51, 41, 33), (102, 16, 409, 272)),
}
SIZE = {"kongi": 1.25}      # 원본 영상이 640×360보다 작은 만큼(같은 칸 73×61이 나오게)
# 칸을 어느 영상의 어느 칸에서 가져오나(없으면 `dig_<캐릭터>_v1.gif`의 30칸). 모모(사장 2026-12-03 "이거랑 우리꺼랑 조합 가능?"):
# 다시 받은 영상 v2(뒤돌아 머리부터 파고들며 가라앉음 — 회오리 없음) 30칸 + 첫 영상 v1의 회오리 두 칸(24·25 → 시트 30·31).
TAKES = {
    "momo": [("dig_momo_v2.gif", range(30)), ("dig_momo_v1.gif", (24, 25))],
}
SCALE = 0.19                # 원본 px → 게임 px: 앞을 본 몸 폭 ≈ 24(옛 32칸 그림의 25와 비슷)
TOL, STRIP, INK_SHARE = 40, 6, 0.3
DARK = 34                   # 밝기(BT.601) 이 아래 = 외곽선·눈
FRAMES = 30


def lum(a):
    return 0.299 * a[..., 0] + 0.587 * a[..., 1] + 0.114 * a[..., 2]


def grow(mask, steps):
    for _ in range(steps):
        g = mask.copy()
        g[1:] |= mask[:-1]
        g[:-1] |= mask[1:]
        g[:, 1:] |= mask[:, :-1]
        g[:, :-1] |= mask[:, 1:]
        mask = g
    return mask


def frames(name):
    """원본 칸 → (창 그림, 남길 점, 눈 점)."""
    bg, win = CLIPS[name]
    bg = np.array(bg)
    out = []
    for file, pick in TAKES.get(name, [(f"dig_{name}_v1.gif", range(FRAMES))]):
        clip = [f.convert("RGB") for f in ImageSequence.Iterator(Image.open(SRC / file))]
        assert len(clip) == FRAMES, (file, len(clip))
        out += [clip[i] for i in pick]
    return [cut(f, bg, win) for f in out]


def cut(f, bg, win):
    """칸 하나 → (창 그림, 남길 점, 눈 점)."""
    a = np.asarray(f).astype(int)[win[1]:win[3], win[0]:win[2]]
    keep = np.abs(a - bg).sum(-1) > TOL
    dark = lum(a) < DARK
    rim = grow(~keep, STRIP)
    return a, keep & ~(dark & rim), keep & dark & ~rim


def shrink(a, keep, ink, pal, scale=SCALE):
    full = np.array(pal.getpalette()[:768]).reshape(-1, 3)
    colors = full[:sa.NCOL]
    fold = np.array([((colors - c) ** 2).sum(-1).argmin() for c in full])
    idx = np.asarray(Image.fromarray(a.astype(np.uint8)).quantize(palette=pal, dither=Image.Dither.NONE))
    H, W = a.shape[:2]
    h, w = round(H * scale), round(W * scale)
    out = np.zeros((h, w, 4), np.uint8)
    for oy in range(h):
        for ox in range(w):
            ya, yb = int(oy * H / h), int((oy + 1) * H / h)
            xa, xb = int(ox * W / w), int((ox + 1) * W / w)
            k = keep[ya:yb, xa:xb]
            if k.mean() < 0.5:
                continue
            if ink[ya:yb, xa:xb].mean() >= INK_SHARE:
                out[oy, ox] = list(sa.OUTLINE) + [255]
                continue
            c = fold[np.bincount(idx[ya:yb, xa:xb][k], minlength=sa.NCOL).argmax()]
            out[oy, ox] = list(colors[c]) + [255]
    body = sa.main_parts(out[..., 3] > 0, 0.25)
    p = np.pad(body, 1)
    rim = (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) & ~body
    out[rim] = list(sa.OUTLINE) + [255]
    return out


def build(name):
    src = frames(name)
    pal = sa.shared_palette([(a, k) for a, k, _ in src[::3]], near=30)
    cells = [shrink(a, k, i, pal, SCALE * SIZE.get(name, 1.0)) for a, k, i in src]
    return np.concatenate(cells, 1)


if __name__ == "__main__":
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "assets/art")
    for name in CLIPS:
        sheet = build(name)
        Image.fromarray(sheet, "RGBA").save(out / f"dig_{name}.png")
        print(name, sheet.shape[1], sheet.shape[0])
