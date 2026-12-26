"""걷기 네 칸(0229): 따로 받은 나노바나나 걷기 시트 → 그 이웃 시트 끝에 붙일 네 칸. 각 변환기가 부른다.

원본: `sources/ai/sprites/<이름>_walk_v1.png`(✦ 지움, 마젠타 바탕 한 줄 네 칸). 참고 그림은 `walk_ref.py`, 프롬프트는
`docs/art/walk-cycle-prompts.md`.

- 색표는 그 이웃 원본 시트의 서기 칸에서(다른 칸과 같은 색) — 원본 서기 칸을 이 Spec의 원본 0으로 함께 싣는다.
- 배율은 네 칸이 한 무리(기준 칸 `ref`)라 걸음의 들썩임이 남는다. `h`는 기준 칸의 외곽선 안 키 — 서기 칸과 나란히
  놓아 머리·몸통 크기가 같아지게 맞춘 값.
"""
import sys
from pathlib import Path

from PIL import Image, ImageSequence

from sprite_ai import Source, Spec, convert, seat, thick_lines

HERE = Path(__file__).resolve().parent
NAMES = ["walk4_a", "walk4_b", "walk4_c", "walk4_d"]
# 이름: 칸 상자(디딤·지나감·디딤·지나감 순), 기준 칸, 기준 칸 키, 원본 외곽선 두께(px), 진분홍 여부.
WALK = {
    "popo": dict(boxes=[(24, 67, 250, 303), (268, 40, 496, 302), (519, 66, 746, 302), (763, 40, 997, 302)],
                 ref=1, h=24, strip=9),
    "bori": dict(boxes=[(32, 41, 230, 306), (288, 41, 486, 306), (553, 33, 746, 306), (793, 24, 1011, 306)],
                 ref=0, h=25, strip=9),
    "susu": dict(boxes=[(33, 99, 257, 384), (272, 113, 499, 384), (520, 99, 744, 384), (758, 94, 1004, 384)],
                 ref=0, h=18, strip=12),
    # 콩이는 0238부터 걷기 넷이 제 시트 안(kongi_ai.py) — 이 줄은 옛 원본 기록.
    "kongi": dict(boxes=[(41, 124, 278, 302), (284, 106, 520, 293), (529, 115, 766, 302), (779, 89, 1016, 293)],
                  ref=0, h=19, strip=8),
    "clover": dict(boxes=[(25, 111, 256, 309), (273, 68, 512, 309), (532, 46, 775, 237), (782, 89, 1019, 308)],
                   ref=3, h=26, strip=6, pink=True),
    # 모모 깡충: 원본의 ✦가 바탕(마젠타)에 있어 그 자리만 마젠타로 다시 칠해 저장했다(메우기는 발 둘레를 번지게 했다).
    "momo": dict(boxes=[(34, 142, 241, 293), (293, 61, 490, 293), (528, 43, 739, 213), (779, 106, 990, 293)],
                 ref=3, h=21, strip=9),
}

# 걷기 영상(0308처럼 — 같은 몸이 이어져 칸마다 얼굴·몸 너비가 같다)에서 뽑는 네 칸: 이름 → (영상, 칸 번호, 창).
# 칸 번호는 디딤·지나감·디딤·지나감. 라미(0337): 30칸 영상에서 한 걸음 바퀴가 약 13칸 — 1·7 디딤, 4·10 지나감.
# `python3 tools/art/walk_ai.py <이름>`이 창으로 잘라 나란히 붙여 `<이름>_walk_v1.png`를 쓴다(위 표의 상자는 그 띠의 것).
CLIPS = {
    "rami": ("rami_walk_v1.gif", (1, 4, 7, 10), (120, 40, 440, 330)),
    # 포포·등짐 포포(사장 2026-12-08 "그냥 포포 걷는걸 gif 로 다시 받자", 0340): 같은 자리·배율의 첫 칸에서 받아 창이 같다.
    # 한 걸음 6칸(머리가 내려앉는 칸 9·15·21 ↔ 뜨는 칸 13·19) — 두 영상에서 같은 박자(발을 크게 벌린 디딤부터)를 고른다.
    "popo": ("popo_walk_v1.gif", (9, 12, 15, 18), (150, 40, 450, 335)),
    "popo_pack": ("popo_pack_walk_v1.gif", (16, 19, 22, 25), (150, 40, 450, 335)),
    # 미루(2장 물가 숲의 나루지기 수달, M5): 30칸 영상에서 한 걸음 바퀴가 약 11칸 — 발·꼬리가 가장 벌어진 2·13, 모인 7·18.
    "miru": ("miru_walk_v1.gif", (2, 7, 13, 18), (180, 55, 450, 300)),
    # 하미(M6): 30칸 영상, 한 걸음 바퀴가 12칸(0과 12가 같은 자세) — 3칸씩. 오른쪽 아래 ✦는 창 밖에 둔다.
    "hami": ("hami_walk_v1.gif", (0, 3, 6, 9), (20, 20, 350, 270)),
}

# 포포·등짐 포포(0340): 영상에서 뽑은 띠(창 300×295 넷). 위 `WALK["popo"]` 상자는 옛 시트(0229)의 기록 — 여기서 바꾼다.
_POPO_STRIP = [(i * 300, 0, (i + 1) * 300, 295) for i in range(4)]
WALK["popo"] = dict(boxes=_POPO_STRIP, ref=1, h=23, strip=8)
WALK["popo_pack"] = dict(boxes=_POPO_STRIP, ref=1, h=23, strip=8)

# 장대는 미루 시트처럼 줄이기 전에 굵은 띠로(띠 좌표, `sprite_ai.thick_lines`).
WALK["miru"] = dict(boxes=[(i * 270, 0, (i + 1) * 270, 245) for i in range(4)], ref=0, h=26, strip=8,
                    prep=thick_lines([(250, 45, 205, 240), (495, 25, 490, 220), (787, 47, 735, 225),
                                      (1032, 25, 1025, 218)], (176, 106, 64), 16))
WALK["hami"] = dict(boxes=[(i * 330, 0, (i + 1) * 330, 250) for i in range(4)], ref=0, h=24, strip=8)
WALK["rami"] = dict(boxes=[(0, 0, 320, 290), (320, 0, 640, 290), (640, 0, 960, 290), (960, 0, 1280, 290)],
                    ref=0, h=21, strip=8)


def clip_strip(name):
    """영상에서 네 칸을 같은 창으로 잘라 한 줄 띠로(창이 같아 칸 자리·크기가 영상 그대로 남는다)."""
    file, pick, (x0, y0, x1, y1) = CLIPS[name]
    clip = [f.convert("RGB") for f in ImageSequence.Iterator(Image.open(HERE / "sources" / "ai" / "sprites" / file))]
    w, h = x1 - x0, y1 - y0
    out = Image.new("RGB", (w * len(pick), h))
    for i, k in enumerate(pick):
        out.paste(clip[k].crop((x0, y0, x1, y1)), (i * w, 0))
    return out


def source(name):
    return HERE / "sources" / "ai" / "sprites" / f"{name}_walk_v1.png"


def spec(name, orig, stand="idle_a"):
    """`orig`: 그 이웃 원본 시트의 Source(서기 칸 `stand`의 색표를 쓴다)."""
    w = WALK[name]
    walk = Source(source(name), dict(zip(NAMES, w["boxes"])),
                  groups=dict.fromkeys(NAMES, NAMES[w["ref"]]), tidy=0.15, strip=w["strip"], pink=w.get("pink", False),
                  prep=w.get("prep"))
    base = Source(orig.path, {stand: orig.frames[stand]}, groups={stand: stand}, tidy=orig.tidy, strip=orig.strip,
                  pink=orig.pink, prep=orig.prep)
    return Spec(sources=[base, walk], palette_ref=(0, stand), body_h=w["h"])


def cells(name, orig, cell, foot, stand="idle_a"):
    """이름 → 칸에 앉힌 걷기 네 칸(외곽선 포함)."""
    spr = convert(spec(name, orig, stand))
    return {k: seat(spr[k], cell, foot) for k in NAMES}


if __name__ == "__main__":
    for name in sys.argv[1:] or list(CLIPS):
        clip_strip(name).save(source(name))
        print(source(name).name)
