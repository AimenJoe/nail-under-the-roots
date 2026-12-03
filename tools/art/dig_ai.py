"""파 내려가기 영상(0327) → `assets/art/dig_<캐릭터>.png`: 땅 단면 전환에서 화면 가운데 나오는 캐릭터, 한 줄 30칸.

실행: python3 tools/art/dig_ai.py [출력 폴더]   (기본 assets/art — dig_nail.png·dig_momo.png·dig_doto.png)

원본: `sources/ai/sprites/dig_<캐릭터>_v1.gif`(사장이 받은 영상 30칸·10fps, 640×360, 바탕 짙은 흙색 — 캐릭터마다 `CLIPS`의 `bg`).
칸 차례는 영상마다 조금 다르다(게임 쪽 표 `render/descent.rs DIG_CLIPS`): Naïl 0~9 파 들어감 · 10~17 봄 · 18 윙크 · 19~21 돌아섬 ·
22~25 뱅글뱅글 · 26~29 가라앉음, 모모 0~10 · 11 봄 · 12~18 윙크 · 19~23 돌아서 뜀 · 24~25 회오리 · 26~29 꼬리만,
도토 0~10 · 11~13 봄 · 14~16 윙크 · 17~19 돌아섬 · 20~29 꼬리를 세운 채 뱅글뱅글 가라앉음.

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
    for f in ImageSequence.Iterator(Image.open(SRC / f"dig_{name}_v1.gif")):
        a = np.asarray(f.convert("RGB")).astype(int)[win[1]:win[3], win[0]:win[2]]
        keep = np.abs(a - bg).sum(-1) > TOL
        dark = lum(a) < DARK
        rim = grow(~keep, STRIP)
        out.append((a, keep & ~(dark & rim), keep & dark & ~rim))
    assert len(out) == FRAMES, len(out)
    return out


def shrink(a, keep, ink, pal):
    full = np.array(pal.getpalette()[:768]).reshape(-1, 3)
    colors = full[:sa.NCOL]
    fold = np.array([((colors - c) ** 2).sum(-1).argmin() for c in full])
    idx = np.asarray(Image.fromarray(a.astype(np.uint8)).quantize(palette=pal, dither=Image.Dither.NONE))
    H, W = a.shape[:2]
    h, w = round(H * SCALE), round(W * SCALE)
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
    cells = [shrink(a, k, i, pal) for a, k, i in src]
    return np.concatenate(cells, 1)


if __name__ == "__main__":
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "assets/art")
    for name in CLIPS:
        sheet = build(name)
        Image.fromarray(sheet, "RGBA").save(out / f"dig_{name}.png")
        print(name, sheet.shape[1] // FRAMES, sheet.shape[0])
