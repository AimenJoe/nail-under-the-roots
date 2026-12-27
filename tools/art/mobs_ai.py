"""잡몹 새 그림(0221): 24×24 칸, 발바닥 22. 원본 `sources/ai/sprites/<이름>_v1.png`(✦ 지움) → `assets/art/<이름>.png`.

실행: python3 tools/art/mobs_ai.py [이름 ...]   (기본: 원본이 있는 잡몹 모두)

참고 그림·프롬프트는 `mobs_ref.py`(0221). 받은 시트는 3×2 여섯 칸(서기·걷기·예고·공격·맞음·쓰러짐)이 기본이지만 잡몹마다
다르게 와서(뒷모습 칸 등) `frames`(원본 칸 상자)와 `order`(게임 칸 여덟)로 고른다. "~이름"은 그 칸을 1px 내쉰 칸,
"!이름"은 좌우로 뒤집은 칸(왼쪽을 보고 온 칸). 칸 크기는 기본 24(발바닥 22), 박쥐만 날개 때문에 32(`cell`).
게임 칸(critters 그 잡몹 줄과 같은 뜻 + 큰 시트의 7): 0 서기, 1 날숨, 2·3 걷기, 4 예고, 5 공격, 6 맞음, 7 쓰러짐,
(2장 잡몹만) 8 제 동작(`extra`).
시트: 줄 0 잡몹, 줄 1은 줄 0과 같다(잡몹은 물든 모습 하나 — 큰 시트 줄 순서를 맞추려고), 줄 2·3 흰 실루엣(피격 번쩍).

물든 표지(붉은 눈·보라 뿌리)는 원본에서 드문 색이라 색표(NCOL)에 못 들거나 다수결에 진다 → 원본에서 옮겨 칠한다
(`neighbors_ai.transfer`, 포포 연필과 같은 길).
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from neighbors_ai import body_map, redraw_eyes, transfer  # noqa: E402
from sprite_ai import Source, Spec, breathe, convert, seat, sheet4  # noqa: E402

CELL, FOOT = 24, 22


def lum(r):
    return (r * [0.299, 0.587, 0.114]).sum(-1)


# 붉은 눈(240, 50, 100): 귓속·꼬리의 분홍(185, 100, 115)은 빼려고 G < 80, R > 210.
RED_EYE = (lambda r: (r[..., 0] > 210) & (r[..., 1] < 80) & (r[..., 2] < 140), (232, 44, 64), 2)
PURPLE = (lambda r: (r[..., 2] > 120) & (r[..., 2] - r[..., 1] > 50) & (r[..., 0] < 190) & (r[..., 0] > 80),
          (128, 70, 178), 3)
TAINT = [PURPLE, RED_EYE]

MOBS = {
    # 들쥐: 서기·걷기 두 칸이 뒷모습으로 왔다 — 옆모습 넷(웅크림·달리기·맞음·쓰러짐)만 쓴다. 서기는 웅크림(조금 낮은 서기로
    # 읽힌다), 걷기는 웅크림 ↔ 달리기, 예고 = 웅크림(게임이 떨고 붉게 한다).
    "field_mouse": dict(
        frames={"crouch": (548, 67, 760, 213), "dash": (29, 292, 306, 455), "hurt": (377, 271, 611, 462),
                "down": (712, 356, 995, 455)},
        order=["crouch", "~crouch", "dash", "crouch", "crouch", "dash", "hurt", "down"],
        body_h=12,
        strip=8,
        # 눈을 검게 그려 왔다(물든 잡몹은 붉은 눈) — 원본의 검은 눈 자리에 붉은 눈을 다시 찍는다(뜬 눈 칸만).
        red_eyes=("crouch", "dash"),
    ),
    "house_mouse": dict(
        frames={"stand": (62, 50, 300, 226), "walk": (370, 35, 642, 226), "crouch": (709, 57, 982, 226),
                "dash": (11, 286, 315, 469), "hurt": (394, 286, 638, 469), "down": (700, 343, 994, 469)},
        order=["stand", "~stand", "walk", "stand", "crouch", "dash", "hurt", "down"],
        body_h=10,
        strip=12,
    ),
    "sewer_rat": dict(
        frames={"stand": (58, 30, 283, 232), "walk": (359, 30, 627, 232), "crouch": (704, 45, 971, 233),
                "charge": (9, 281, 313, 480), "hurt": (375, 281, 632, 480), "down": (700, 326, 1006, 480)},
        order=["stand", "~stand", "walk", "stand", "crouch", "charge", "hurt", "down"],
        body_h=14,
        strip=12,
    ),
    # 다람쥐: 예고 칸이 도토리를 쳐들고 있다(게임은 큰 시트면 코드 도토리를 그리지 않는다, render/actors.rs).
    # 던지기 칸의 날아가는 도토리는 떨어진 조각이라 `tidy`가 버린다(투사체는 게임이 그린다).
    "chipmunk": dict(
        frames={"stand": (43, 40, 244, 243), "walk": (377, 40, 575, 243), "aim": (714, 29, 973, 243),
                "throw": (24, 276, 263, 483), "hurt": (406, 276, 625, 483), "down": (676, 370, 995, 483)},
        order=["stand", "~stand", "walk", "stand", "aim", "throw", "hurt", "down"],
        body_h=15,
        strip=12,
    ),
    "red_squirrel": dict(
        frames={"stand": (57, 22, 284, 227), "walk": (384, 22, 640, 227), "crouch": (719, 57, 981, 227),
                "leap": (15, 271, 320, 462), "hurt": (384, 271, 625, 490), "down": (697, 384, 1002, 476)},
        order=["stand", "~stand", "walk", "stand", "crouch", "leap", "hurt", "down"],
        body_h=16,
        strip=11,
    ),
    "shrew": dict(
        frames={"stand": (62, 65, 276, 182), "walk": (389, 65, 635, 185), "crouch": (713, 64, 980, 185),
                "dart": (8, 343, 333, 462), "hurt": (392, 286, 632, 462), "down": (705, 364, 995, 462)},
        order=["stand", "stand", "walk", "stand", "crouch", "dart", "hurt", "down"],   # 키 8이라 내쉴 줄이 없다
        body_h=8,
        strip=11,
    ),
    # 고슴도치: 예고·공격이 가시 공 두 장(구를 때 게임이 칸 4·5를 번갈아 쓴다 — 콩이와 같다).
    "hedgehog": dict(
        frames={"stand": (56, 45, 281, 210), "walk": (397, 45, 624, 220), "ball_a": (755, 45, 952, 219),
                "ball_b": (72, 292, 269, 483), "hurt": (392, 285, 632, 476), "down": (726, 320, 988, 483)},
        order=["stand", "~stand", "walk", "stand", "ball_a", "ball_b", "hurt", "down"],
        body_h=12,
        strip=11,
    ),
    # 두꺼비: 공격 칸은 입을 벌린다(혀는 게임이 그린다).
    "toad": dict(
        frames={"stand": (58, 49, 312, 216), "walk": (379, 47, 646, 227), "puff": (724, 29, 967, 228),
                "gape": (58, 271, 298, 469), "hurt": (399, 278, 625, 469), "down": (690, 342, 988, 469)},
        order=["stand", "~stand", "walk", "stand", "puff", "gape", "hurt", "down"],
        body_h=11,
        strip=12,
    ),
    # 박쥐: 거의 앞모습으로 왔다(날아다니는 잡몹이라 괜찮다). 늘 날아 서기·걷기 칸이 날갯짓 — 날개 든 칸 ↔ 활짝 편 칸.
    # 예고 = 활짝 편 칸, 내리꽂기 칸은 왼쪽 아래를 보고 와서 뒤집는다. 옆모습 한 칸(1줄 둘째)은 쓰지 않는다.
    # 날개를 펴면 폭이 24칸을 넘어 칸 32(발바닥 30).
    "bat": dict(
        frames={"up": (57, 43, 290, 219), "spread": (691, 43, 1016, 212), "dive": (93, 292, 263, 469),
                "hurt": (392, 278, 590, 483), "down": (712, 356, 974, 483)},
        order=["up", "spread", "up", "spread", "spread", "!dive", "hurt", "down"],
        body_h=13,
        strip=11,
        cell=(32, 30),
    ),
    # 포자버섯: 4×2 여덟 칸으로 왔다. 서기·걷기·눌림(예고)·포자 뿜기(공격, 2줄 첫째 — 위로 튄 포자 조각은 떨어진 조각이라
    # `tidy`가 버린다, 포자 구름은 게임이 그린다)·질끈 감은 눈(맞음)·쓰러짐. 1줄 넷째·2줄 둘째는 쓰지 않는다.
    "spore": dict(
        frames={"stand": (40, 43, 220, 233), "walk": (299, 43, 478, 233), "squash": (549, 62, 733, 233),
                "puff": (40, 287, 220, 483), "hurt": (549, 292, 729, 483), "down": (798, 328, 995, 483)},
        order=["stand", "~stand", "walk", "stand", "squash", "puff", "hurt", "down"],
        body_h=15,
        strip=11,
    ),
    # 가재(0275 P4): 3×2 여섯 칸이 프롬프트대로 왔다. 예고 = 집게를 쳐든 칸, 공격 = 집게를 닫으며 내지른 칸.
    # 몸이 길어(꼬리 + 집게) 24칸에 안 든다 — 박쥐처럼 칸 32(발바닥 30), 키는 낮게.
    "crayfish": dict(
        frames={"stand": (28, 64, 320, 221), "walk": (376, 64, 662, 221), "raise": (711, 42, 996, 221),
                "snap": (21, 305, 328, 470), "hurt": (384, 312, 655, 470), "down": (696, 341, 1011, 470)},
        order=["stand", "~stand", "walk", "stand", "raise", "snap", "hurt", "down"],
        body_h=10,
        strip=11,
        cell=(32, 30),
        bridge=(129, 41, 31),   # 쳐든 집게의 팔이 줄이며 끊긴다 — 짙은 껍데기 색으로 잇는다(외곽선 색이면 여전히 떠 보인다)
    ),
    # 소금쟁이(0275 P4): 다리를 굵게 그리라고 해서(가재에서 배움) 그대로 줄여도 남는다. 예고 = 다리를 낮게 구부린 칸
    # (발끝 둘레 점은 떨어진 조각이라 `tidy`가 버린다 — 물결은 게임이 그린다), 공격 = 다리로 내리찍는 칸.
    "strider": dict(
        frames={"stand": (42, 57, 299, 221), "walk": (384, 57, 640, 214), "tap": (719, 92, 1003, 221),
                "stamp": (42, 284, 299, 484), "hurt": (405, 298, 619, 477), "down": (703, 377, 1003, 484)},
        order=["stand", "~stand", "walk", "stand", "tap", "stamp", "hurt", "down"],
        body_h=12,   # 9면 다리가 뭉개지고 15면 32칸도 넘는다
        strip=4,   # 몸·다리가 짙은 갈색이라 외곽선 지우기(11)가 다리까지 지웠다 — 원본 외곽선만큼만
        cell=(32, 30),   # 다리를 벌리면 24칸을 넘는다(가재·박쥐와 같은 32)
    ),
    # 무무(0275 P5, 넷째 길의 주인 — 눈 없는 늙은 동굴도롱뇽): 몸이 길어 56칸. 예고 = 입 벌린 칸(물줄기, 물방울은 떨어진
    # 조각이라 `tidy`가 버린다 — 물은 게임이 그린다), 공격 = 배를 깔고 미끄러지는 칸(돌진·꼬리 내려치기, render/actors.rs).
    "mumu": dict(
        frames={"stand": (14, 36, 322, 162), "walk": (347, 36, 655, 162), "spit": (673, 36, 1015, 162),
                "slide": (28, 239, 329, 364), "hurt": (364, 239, 656, 364), "down": (716, 239, 990, 364)},
        order=["stand", "~stand", "walk", "stand", "spit", "slide", "hurt", "down"],
        body_h=15,   # 키 15(아가미 끝까지) — 몸 길이는 그 2.6배쯤이라 48칸이면 꼬리가 잘린다
        strip=12,
        cell=(56, 54),
    ),
    # 풀린 무무(0275): 싸움 시트를 고쳐 그린 판(실·붉은 빛 없음) — 칸 자리가 조금 달라 상자만 다시 잡는다. 표지 옮기기 없음.
    "mumu_freed": dict(
        frames={"stand": (14, 31, 322, 162), "walk": (347, 31, 655, 162), "spit": (673, 31, 1015, 162),
                "slide": (28, 228, 329, 365), "hurt": (366, 228, 656, 365), "down": (716, 228, 990, 365)},
        order=["stand", "~stand", "walk", "stand", "spit", "slide", "hurt", "down"],
        body_h=15,
        strip=12,
        cell=(56, 54),
        marks=[],
    ),
    # 2장 언덕 잡몹 넷(0337): 4×2 여덟 칸이 프롬프트대로 왔다 — 서기·걷기 둘·예고·공격·맞음·**일곱째**·쓰러짐.
    # 일곱째 원본 칸은 게임 칸 8(`extra`, `art::frame::SPECIAL`): 개미 파헤치기·풍뎅이 뒤집힘·거미 숨기·호박벌 박힘.
    # 2장의 적은 물들지 않았다 — 표지 옮기기 없음(`marks=[]`), 눈은 원본의 검은 눈 + 빛점을 다시 찍는다(`eyes`).
    "ant": dict(
        frames={"stand": (32, 104, 232, 256), "walk_a": (288, 104, 488, 256), "walk_b": (544, 112, 752, 256),
                "aim": (792, 128, 1008, 256), "bite": (24, 336, 240, 488), "hurt": (288, 320, 480, 488),
                "dig": (544, 360, 752, 496), "down": (792, 392, 1008, 488)},
        order=["stand", "~stand", "walk_a", "walk_b", "aim", "bite", "hurt", "down"],
        extra=["dig"],
        body_h=12,   # 더듬이까지 — 10이면 다리·더듬이가 다 뭉개져 붉은 덩어리였다
        strip=8,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "aim", "bite"),
    ),
    "beetle": dict(
        frames={"stand": (32, 76, 232, 216), "walk_a": (288, 72, 488, 216), "walk_b": (544, 72, 744, 216),
                "crouch": (792, 80, 1004, 216), "charge": (20, 320, 240, 472), "hurt": (288, 288, 476, 476),
                "flip": (540, 320, 748, 472), "down": (784, 352, 1012, 476)},
        order=["stand", "~stand", "walk_a", "walk_b", "crouch", "charge", "hurt", "down"],
        extra=["flip"],
        body_h=12,
        strip=8,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "crouch", "charge", "flip"),
    ),
    "spider": dict(
        frames={"stand": (32, 88, 224, 224), "walk_a": (288, 88, 488, 224), "walk_b": (544, 88, 736, 224),
                "crouch": (792, 96, 1008, 224), "jump": (16, 312, 240, 448), "hurt": (280, 320, 488, 480),
                "hide": (536, 368, 744, 480), "down": (800, 344, 992, 480)},
        order=["stand", "~stand", "walk_a", "walk_b", "crouch", "jump", "hurt", "down"],
        extra=["hide"],
        body_h=10,
        strip=8,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "crouch", "jump", "hide"),
    ),
    # 호박벌: 늘 난다 — 서기·걷기 칸이 날갯짓(박쥐처럼). 박힘 칸의 꽃줄기는 원본 그대로 남긴다(초록, 짧은 토막).
    "bumblebee": dict(
        frames={"up": (32, 80, 224, 248), "flap": (288, 116, 480, 248), "fly": (548, 72, 736, 244),
                "rear": (804, 76, 976, 256), "dash": (32, 348, 224, 496), "hurt": (288, 332, 472, 512),
                "stuck": (548, 320, 732, 528), "down": (800, 384, 996, 524)},
        order=["up", "flap", "fly", "flap", "rear", "dash", "hurt", "down"],
        extra=["stuck"],
        body_h=12,
        strip=8,
        marks=[],
        eyes=("up", "flap", "fly", "rear", "dash"),
        cell=(32, 30),
    ),
    # 물방개(2장 물가 숲, 0359 · `docs/art/ch2-waterwood-prompts.md` 1): 4×2 — 서기·걷기 둘·웅크림(잠기기 전 = 예고)·잠김(등과 눈만)·솟구침(= 공격)·맞음·뒤집힘.
    # 잠김 칸은 게임 칸 8(`extra`) — 물 칸 위로 등만 보이는 동안.
    "diving_beetle": dict(
        frames={"stand": (32, 119, 240, 249), "walk_a": (288, 103, 496, 249), "walk_b": (535, 103, 753, 249),
                "crouch": (792, 119, 1000, 249), "under": (32, 439, 240, 521), "burst": (295, 320, 480, 505),
                "hurt": (551, 327, 721, 521), "down": (800, 375, 1008, 521)},
        order=["stand", "~stand", "walk_a", "walk_b", "crouch", "burst", "hurt", "down"],
        extra=["under"],
        body_h=11,
        strip=8,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "burst"),
    ),
    # 2장 수관 마을 잡몹 셋(`docs/art/ch2-canopy-prompts.md` 1): 4×2 여덟 칸이 프롬프트대로 왔다.
    # 송충이: 늘어진 칸(일곱째)의 실은 원본에서 두 블록 굵기라 줄이면 사라진다 — 몸 바로 위의 짧은 토막만 남기고 자른다
    # (실은 게임이 줄기 속 천장에서 그린다). 게임 칸 8 = 늘어짐.
    "caterpillar": dict(
        frames={"stand": (27, 169, 309, 304), "hump": (353, 111, 655, 304), "flat": (689, 174, 991, 304),
                "rear": (1046, 74, 1306, 304), "lunge": (22, 505, 319, 682), "hurt": (374, 479, 645, 682),
                "hang": (757, 428, 918, 734), "down": (1046, 510, 1301, 682)},
        order=["stand", "~stand", "hump", "flat", "rear", "lunge", "hurt", "down"],
        extra=["hang"],
        body_h=9,
        strip=8,
        marks=[],
        eyes=("stand", "hump", "flat", "rear", "lunge", "hang"),
    ),
    # 말벌: 늘 난다 — 서기·걷기 칸이 날갯짓(호박벌처럼). 맞음 칸 둘레의 떨림 줄은 떨어진 조각이라 `tidy`가 버린다.
    # 박힘 칸의 나무껍질 조각은 원본 그대로(호박벌의 꽃줄기와 같다). 게임 칸 8 = 침이 박힘.
    "wasp": dict(
        frames={"up": (36, 167, 261, 396), "flap": (342, 198, 549, 400), "fly": (594, 190, 855, 378),
                "rear": (882, 180, 1125, 391), "dart": (18, 509, 265, 662), "hurt": (306, 468, 531, 688),
                "stuck": (598, 464, 846, 706), "down": (882, 563, 1134, 697)},
        order=["up", "flap", "fly", "flap", "rear", "dart", "hurt", "down"],
        extra=["stuck"],
        body_h=16,
        strip=4,
        marks=[],
        eyes=("up", "flap", "fly", "rear", "dart"),
        cell=(32, 30),
    ),
    # 하늘소: 더듬이가 등 위로 높이 휜다 — 키(더듬이까지)를 몸의 1.6배쯤으로 잡아 몸(껍질)이 약 14px. 게임 칸 8 = 돌아선 뒤(약점).
    "longhorn": dict(
        frames={"stand": (32, 74, 304, 324), "walk_a": (358, 80, 640, 325), "walk_b": (704, 74, 976, 324),
                "brace": (1030, 101, 1312, 324), "shove": (27, 458, 309, 692), "hurt": (374, 421, 645, 697),
                "back": (699, 400, 965, 703), "down": (1035, 505, 1317, 703)},
        order=["stand", "~stand", "walk_a", "walk_b", "brace", "shove", "hurt", "down"],
        extra=["back"],
        body_h=20,
        strip=4,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "brace", "shove", "back"),
        cell=(32, 30),
    ),
    # 황새 두두(2장 햇볕 언덕의 주인, 0338): 3×2 두 장(`dudu_v1.png` + "같은 새·같은 블록"으로 받은 `dudu_v1b.png`).
    # 두 장을 위아래로 이어 한 장처럼 줄인다(`below` — 둘째 장 상자는 y + 첫 장 높이) — 서기 칸 하나의 배율이 두 장에 같다.
    # 게임 칸: 0 서기 · 1 날숨 · 2·3 걷기(걷는 칸 ↔ 서기) · 4 찌르기 들기 · 5 찌르기 · 6 맞음 · 7 주저앉음(체력이 다했다) +
    # 8 부리 박힘 · 9 날개 쓸기 · 10 날갯바람 · 11 가지 물기 · 12 부리 딱딱(`frame::STORK_*`). 원본의 숨 칸(첫 장 둘째)은 안 쓴다.
    "dudu": dict(
        frames={"stand": (71, 32, 351, 397), "walk": (890, 65, 1183, 390), "clatter": (58, 448, 345, 813),
                "windup": (474, 500, 761, 813), "thrust": (845, 598, 1235, 806),
                "stuck": (58, 869, 358, 1219), "sweep": (424, 904, 824, 1228), "gust": (848, 886, 1211, 1227),
                "twig": (57, 1313, 396, 1638), "hurt": (474, 1323, 761, 1644), "tired": (869, 1410, 1198, 1639)},
        below="dudu_v1b.png",
        order=["stand", "~stand", "walk", "stand", "windup", "thrust", "hurt", "tired"],
        extra=["stuck", "sweep", "gust", "twig", "clatter"],
        body_h=54,   # 외곽선까지 56(`regions.md` "황새 64칸쯤")
        strip=4,   # 8이면 가는 다리가 몸과 끊겨 조각으로 버려졌다(서기 칸에 다리가 없었다)
        marks=[],
        cell=(64, 62),
    ),
    # 다루(2장 물가 숲의 주인, 둑 목수 비버, M5): 두 장(3×2씩) — `daru_v2.png` 서기·숨·걷기 / 꼬리 들기·꼬리 치기·통나무
    # 밀기, 아래 `daru_v2b.png` 갉기·갉아 돌진 준비·돌진 / 팔짱·맞음·주저앉음. 첫 판(v1)은 캐릭터 시트와 다른 날씬한 비버라
    # 다시 받았다(`docs/art/ch2-waterwood-prompts.md` 3-10·3-11). 게임 칸 8 = 서기·숨·걷기·서기·꼬리 들기·꼬리 치기·맞음·
    # 주저앉음, 뒤 칸 = 통나무·갉기·돌진 준비·돌진·팔짱.
    "daru": dict(
        frames={"stand": (30, 66, 363, 384), "breath": (452, 72, 780, 384), "walk": (865, 63, 1204, 382),
                "raise": (27, 482, 387, 783), "slap": (437, 490, 794, 783), "log": (848, 501, 1224, 786),
                "gnaw": (29, 886, 389, 1218), "ready": (446, 945, 800, 1216), "dash": (846, 962, 1233, 1207),
                "arms": (34, 1305, 332, 1616), "hurt": (445, 1320, 794, 1617), "done": (855, 1336, 1194, 1617)},
        file="daru_v2.png",
        below="daru_v2b.png",
        order=["stand", "~stand", "walk", "stand", "raise", "slap", "hurt", "done"],
        extra=["log", "gnaw", "ready", "dash", "arms"],
        body_h=44,   # 외곽선까지 46(`regions.md` 주인 48칸)
        strip=6,
        marks=[],
        cell=(48, 46),
    ),
    # 마리와 모리(2장 수관 마을의 주인, 까치 내외, M6): 한 장(3×3)씩 — `magpie_v1.png` 마리(목에 쇠고리)·`magpie_v1b.png` 모리
    # (머리에 병뚜껑), 같은 아홉 칸: 서기·숨·깡충 / 내리꽂기 채비·내리꽂기·날갯바람 / 고리 나르기·벌러덩·맞음
    # (`docs/art/ch2-canopy-prompts.md` 3-5·3-6 — 아홉째 칸은 원본에서 좌우를 뒤집어 받았다). 깡충은 발이 땅에 닿아 걷기로.
    # 게임 칸 8 = 서기·숨·깡충·서기·채비·내리꽂기·맞음·벌러덩(어질어질 — 싸움의 틈), 뒤 칸 = 날갯바람·고리(병뚜껑) 나르기.
    "mari": dict(
        frames={"stand": (34, 39, 288, 330), "hop": (704, 39, 984, 330),
                "windup": (15, 368, 328, 672), "dive": (360, 368, 664, 672), "gust": (696, 368, 1008, 672),
                "carry": (16, 704, 328, 1008), "flop": (367, 704, 664, 1008), "hurt": (720, 704, 1008, 1008)},
        file="magpie_v1.png",
        order=["stand", "~stand", "hop", "stand", "windup", "dive", "hurt", "flop"],
        extra=["gust", "carry"],
        # 검은 머리의 검은 눈은 줄이면 사라진다 — 원본 빛점을 옮겨 2×2 눈 + 흰 빛점(눈을 감은 맞음·벌러덩은 빼고).
        glint=("stand", "hop", "windup", "dive", "gust", "carry"),
        body_h=34,   # 외곽선까지 36(프롬프트 "게임 칸 48(키 약 36px)")
        strip=6,
        marks=[],
        cell=(48, 46),
    ),
    "mori": dict(
        frames={"stand": (36, 21, 288, 331), "hop": (703, 21, 984, 331),
                "windup": (15, 368, 329, 673), "dive": (359, 368, 664, 673), "gust": (696, 368, 1009, 673),
                "carry": (15, 704, 329, 1009), "flop": (348, 704, 665, 1009), "hurt": (719, 704, 1008, 1009)},
        file="magpie_v1b.png",
        order=["stand", "~stand", "hop", "stand", "windup", "dive", "hurt", "flop"],
        extra=["gust", "carry"],
        glint=("stand", "hop", "windup", "dive", "gust", "carry"),
        body_h=34,
        strip=6,
        marks=[],
        cell=(48, 46),
    ),
    # 토리(2장 잊힌 정원의 주인, 어치, M7 — 0485): 두 장(3×2씩) — `jay_v1.png` 서기·숨·깡충 / 날아오르기(날개 위)·날기(날개
    # 아래)·낮은 활강, 아래 `jay_v1b.png` 도토리 떨구기·줄 당기기·벌러덩 / 맞음·웅크려 앉음·자리 부르기
    # (`docs/art/ch2-garden-prompts.md` 3-1·3-2). 게임 칸 8 = 서기·숨·깡충·서기·날개 위(활강 채비)·활강·맞음·벌러덩, 뒤 칸 =
    # 날개 아래·떨구기·줄 당기기·앉음·부르기(`frame::JAY_*`). 떨구는 도토리는 떨어진 조각이라 버려진다(게임이 따로 그린다),
    # 줄 당기기의 줄은 부리 곁 한 토막만 남게 상자를 자른다(다 넣으면 칸을 넘는다).
    "jay": dict(
        frames={"stand": (32, 60, 356, 392), "hop": (864, 76, 1196, 376),
                "up": (32, 468, 384, 792), "fly": (432, 508, 808, 772), "swoop": (848, 544, 1232, 712),
                "drop": (32, 884, 384, 1208), "pull": (560, 924, 816, 1240), "tumble": (856, 944, 1224, 1216),
                "hurt": (40, 1316, 356, 1624), "perch": (448, 1340, 772, 1604), "call": (848, 1288, 1224, 1632)},
        below="jay_v1b.png",
        order=["stand", "~stand", "hop", "stand", "up", "swoop", "hurt", "tumble"],
        extra=["fly", "drop", "pull", "perch", "call"],
        body_h=30,   # 외곽선까지 32(프롬프트 "게임 칸 40(키 약 32px)")
        strip=6,
        marks=[],
        cell=(40, 38),
    ),
    # 조청 할배(2장 바람 너머의 주인, 늙은 거미, M8 — 0485): 두 장(3×2씩) — `warden_v1.png` 서기·숨·걷기 / 걷기·앞다리 들기·
    # 찍기, 아래 `warden_v1b.png` 겨누기·줄 쏘기·줄 뜯기 / 맞음(눈이 보인다)·지쳐 앉음·매듭 세기
    # (`docs/art/ch2-beyond-prompts.md` 3-1·3-2). 게임 칸 8 = 서기·숨·걷기 둘·앞다리 들기·찍기·맞음·지쳐 앉음, 뒤 칸 = 겨누기·
    # 줄 쏘기·줄 뜯기·매듭 세기(`frame::WARDEN_*`). 첫 장은 발밑에 매듭 끈이 있는 칸과 없는 칸이 섞여 있다 — 끈까지 넣으면
    # 발 줄이 칸마다 달라 몸이 들썩여서, 서기·걷기 상자를 발끝에서 자른다(끈은 "매듭 세기" 칸에만 온전히).
    "warden": dict(
        frames={"stand": (16, 44, 396, 334), "walk_a": (848, 52, 1232, 327),
                "walk_b": (12, 472, 408, 780), "rear": (440, 456, 816, 800), "stomp": (848, 476, 1232, 787),
                "aim": (16, 884, 396, 1188), "shoot": (432, 912, 832, 1200), "pluck": (848, 884, 1232, 1176),
                "hurt": (16, 1304, 408, 1612), "worn": (424, 1376, 828, 1624), "peace": (848, 1308, 1224, 1640)},
        below="warden_v1b.png",
        order=["stand", "~stand", "walk_a", "walk_b", "rear", "stomp", "hurt", "worn"],
        extra=["aim", "shoot", "pluck", "peace"],
        body_h=34,   # 외곽선까지 36 — 너비 약 43(조청빛 배가 화면에서 가장 큰 덩어리)
        strip=6,
        marks=[],
        # 원본은 왼쪽을 본다(프롬프트는 오른쪽이었다) — 다른 시트처럼 오른쪽을 보게 칸마다 뒤집는다. 줄은 꽁무니에서
        # 뒤로 나가므로, 게임은 겨누기·쏘기 동안 꽁무니를 겨눈 쪽으로 돌린다(`render/warden.rs`).
        mirror=True,
        # 줄 쏘기 칸에 그려 온 줄 토막은 바탕색으로 덮는다(0487): 그림의 줄은 늘 수평인데 게임의 줄은 겨눈 쪽으로 나가서,
        # 비스듬히·위로 쏘면 줄이 둘로 보였다. 꽁무니의 실젖(짧은 돌기)만 남기고, 줄은 게임이 거기서부터 그린다
        # (`render/warden.rs spinneret`).
        blank=[(736, 976, 840, 1024)],
        cell=(56, 54),
    ),
    # 민달팽이(2장 잊힌 정원 잡몹, M7, `docs/art/ch2-garden-prompts.md` 1-1): 4×2 — 쉼·길게 기기·움츠려 기기·앞을 듦 /
    # 뛰어듦·다침·끈끈한 자국 웅덩이·벌러덩. 게임 칸 8 = 웅덩이에 앉음(자국을 남긴다). 길고 낮다(키 약 12, 길이 약 17).
    "slug": dict(
        frames={"rest": (52, 104, 288, 268), "long": (372, 156, 684, 268), "bunch": (752, 148, 1012, 268),
                "rear": (1100, 96, 1372, 268), "lunge": (16, 472, 344, 620), "hurt": (428, 476, 636, 620),
                "puddle": (724, 456, 1032, 652), "down": (1088, 528, 1384, 620)},
        order=["rest", "~rest", "long", "bunch", "rear", "lunge", "hurt", "down"],
        extra=["puddle"],
        body_h=10,
        strip=8,
        marks=[],
    ),
    # 사마귀(2장 잊힌 정원 정예, M7, 1-2): 4×2 — 서기·앞걸음·뒷걸음·낫 둘 듦 / 첫 베기·다침·둘째 베기·벌러덩. 분홍빛 흰 몸이라
    # 바탕을 "R≈B인 마젠타"로만 본다(`pink`). 게임 칸 8 = 뒷걸음, 9 = 둘째 베기.
    "mantis": dict(
        frames={"stand": (44, 52, 284, 360), "step": (356, 60, 652, 360), "back": (712, 56, 956, 360),
                "raise": (1032, 52, 1324, 360), "slash": (20, 440, 324, 732), "hurt": (380, 428, 620, 732),
                "slash2": (692, 444, 972, 732), "down": (1032, 592, 1320, 720)},
        order=["stand", "~stand", "step", "stand", "raise", "slash", "hurt", "down"],
        extra=["back", "slash2"],
        body_h=26,   # 외곽선까지 28 — 22로는 가는 다리·낫이 뭉쳐 머리가 검은 덩어리로 읽혔다
        strip=6,
        pink=True,
        marks=[],
        # 큰 검은 눈이 줄이면 흰 머리에 묻힌다 — 원본 빛점을 옮겨 2×2 눈 + 흰 빛점(눈을 감은 다침·벌러덩은 빼고).
        glint=("stand", "step", "back", "raise", "slash", "slash2"),
        cell=(32, 30),
    ),
    # 새끼 거미(2장 바람 너머 잡몹, 0433, `docs/art/ch2-beyond-prompts.md` 1-1): 4×2 — 서기·걷기 둘·웅크림 / 뜀·다침·실에
    # 거꾸로 매달림·벌러덩. 털공 하나에 눈 둘 — 아주 작다(외곽선까지 키 10: 6·7로는 다리가 다 묻혀 주황 덩어리로만 읽혔다). 등에서 왼쪽으로 뻗은 흰 실은 상자 밖에 두고(실은 게임이
    # 그린다), 매달린 칸의 위쪽 실도 상자 위에서 자른다. 게임 칸 8 = 매달림(떨어져 내려오는 동안).
    "spiderling": dict(
        frames={"stand": (62, 140, 300, 340), "walk_a": (388, 130, 645, 340), "walk_b": (735, 130, 970, 340),
                "crouch": (1068, 140, 1305, 340), "hop": (62, 448, 308, 655), "hurt": (392, 468, 635, 688),
                "hang": (722, 446, 940, 688), "down": (1068, 490, 1305, 688)},
        # 날숨 칸은 서기 그대로: 몸이 여덟 줄이라 한 줄을 빼면 숨이 아니라 찌그러짐이다.
        order=["stand", "stand", "walk_a", "walk_b", "crouch", "hop", "hurt", "down"],
        extra=["hang"],
        body_h=8,
        strip=10,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "crouch", "hop", "hang"),
    ),
    # 줄지기 거미(2장 바람 너머 정예, 0434, 1-2): 4×2 — 서기·걷기 둘·일어서 겨눔 / 줄 쏘기·다침·제 줄에 감김·벌러덩. 등에
    # 크림색 줄 타래. 쏘는 칸의 줄 토막은 몸 폭에서 자른다(줄은 게임이 겨눈 쪽으로 그린다). 게임 칸 8 = 제 줄에 감김
    # (받아쳐 되감긴 동안).
    "ropekeeper": dict(
        frames={"stand": (40, 108, 302, 345), "walk_a": (375, 108, 650, 345), "walk_b": (712, 108, 975, 345),
                "aim": (1035, 75, 1300, 340), "shoot": (28, 448, 292, 712), "hurt": (375, 475, 645, 700),
                "bound": (695, 468, 995, 708), "down": (1030, 500, 1300, 716)},
        order=["stand", "~stand", "walk_a", "walk_b", "aim", "shoot", "hurt", "down"],
        extra=["bound"],
        body_h=15,
        strip=6,
        marks=[],
        eyes=("stand", "walk_a", "walk_b", "aim", "shoot", "bound"),
    ),
}


def _parts(alpha):
    """불투명 점의 이어진 덩어리들(8방향). 큰 것부터 점 목록."""
    h, w = alpha.shape
    seen = np.zeros_like(alpha, bool)
    parts = []
    for y0, x0 in zip(*np.nonzero(alpha)):
        if seen[y0, x0]:
            continue
        stack, pts = [(y0, x0)], []
        seen[y0, x0] = True
        while stack:
            y, x = stack.pop()
            pts.append((y, x))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < h and 0 <= xx < w and alpha[yy, xx] and not seen[yy, xx]:
                        seen[yy, xx] = True
                        stack.append((yy, xx))
        parts.append(pts)
    return sorted(parts, key=len, reverse=True)


def glint(cell, src, box, top=0.45):
    """눈의 흰 빛점을 원본에서 옮겨 한 점 찍는다: 검은 머리에 검은 눈이면 줄인 칸에서 눈이 사라진다(까치). 원본 몸 위쪽
    `top` 안의 작은 흰 덩어리(배·어깨의 흰 털은 크다)의 가운데를 칸 자리로 옮겨 그 점과 왼쪽 아래 점을 눈(외곽선 색)·빛점(흰)으로."""
    r, body, to = body_map(cell, src, box)
    white = body & (r.min(-1) > 215)
    rows = np.nonzero(body.any(1))[0]
    out = cell.copy()
    for pts in _parts(white):
        ys = [p[0] for p in pts]
        xs = [p[1] for p in pts]
        if not 4 <= len(pts) <= 400 or (np.mean(ys) - rows.min()) / (rows.max() - rows.min()) > top:
            continue
        ty, tx = (int(round(v)) for v in to(np.mean(ys), np.mean(xs)))
        if out[ty, tx, 3] and out[ty + 1, tx - 1, 3]:
            out[ty + 1, tx - 1, :3] = (43, 29, 42)
            out[ty, tx - 1, :3] = (43, 29, 42)
            out[ty + 1, tx, :3] = (43, 29, 42)
            out[ty, tx, :3] = (245, 242, 236)
    return out


def bridge(cell, ink):
    """줄이다 가는 팔이 끊겨 떠 버린 조각(가재 집게, 사장 "앞발 떨어졌네")을 몸통에 잇는다: 조각마다 가장 가까운
    몸통 점까지 `ink` 색 1px 줄. 몸통 = 가장 큰 덩어리."""
    out = cell.copy()
    parts = _parts(out[..., 3] > 0)
    if len(parts) < 2:
        return out
    body = np.array(parts[0])
    for part in parts[1:]:
        if len(part) < 3:
            continue
        p = np.array(part)
        d = ((p[:, None, :] - body[None, :, :]) ** 2).sum(-1)
        i, j = np.unravel_index(d.argmin(), d.shape)
        (y0, x0), (y1, x1) = p[i], body[j]
        n = max(abs(y1 - y0), abs(x1 - x0))
        for k in range(1, n):
            y = round(y0 + (y1 - y0) * k / n)
            x = round(x0 + (x1 - x0) * k / n)
            for yy in (y, y + 1):   # 두 줄 두께 — 한 줄이면 줄이 외곽선에 묻혀 여전히 떠 보인다
                if yy < out.shape[0] and out[yy, x, 3] == 0:
                    out[yy, x] = (*ink, 255)
    return out


def src_path(name):
    """원본 파일: 표의 `file`(다시 받은 판), 없으면 `<이름>_v1.png`."""
    return HERE / "sources" / "ai" / "sprites" / MOBS[name].get("file", f"{name}_v1.png")


def source_img(name):
    """원본(`below`가 있으면 그 장을 아래에 이어 붙인 한 장, `blank`의 네모는 바탕색으로 덮는다)."""
    img = np.asarray(Image.open(src_path(name)).convert("RGB")).astype(int)
    if MOBS[name].get("below"):
        low = np.asarray(Image.open(HERE / "sources" / "ai" / "sprites" / MOBS[name]["below"]).convert("RGB")).astype(int)
        assert low.shape == img.shape, (name, low.shape, img.shape)
        img = np.concatenate([img, low])
    for x0, y0, x1, y1 in MOBS[name].get("blank", ()):
        img[y0:y1, x0:x1] = (255, 0, 255)
    return img


def spec(name):
    m = MOBS[name]
    ref = m["order"][0].lstrip("~")
    prep = (lambda img, frames: (source_img(name), frames)) if m.get("below") or m.get("blank") else None
    return Spec(
        sources=[Source(src_path(name), m["frames"],
                        groups=dict.fromkeys(m["frames"], ref), tidy=0.15, strip=m["strip"], prep=prep,
                        pink=m.get("pink", False))],
        palette_ref=(0, ref),
        body_h=m["body_h"],
    )


def build(name):
    m = MOBS[name]
    spr = convert(spec(name))
    src = source_img(name)
    size, foot = m.get("cell", (CELL, FOOT))
    cols = []
    for src_name in m["order"] + m.get("extra", []):
        base = src_name.lstrip("~!")
        sprite = spr[base]
        if src_name.startswith("~"):
            sprite = breathe(sprite)
        if src_name.startswith("!") or m.get("mirror"):
            sprite = sprite[:, ::-1]
        cell = seat(sprite, size, foot)
        for pred, ink, hits in m.get("marks", TAINT) if not src_name.startswith("!") else []:
            cell = transfer(cell, src, m["frames"][base], pred, ink, hits)   # 뒤집은 칸은 자리가 안 맞아 건너뛴다
        if m.get("bridge"):
            cell = bridge(cell, m["bridge"])
        if base in m.get("eyes", ()):
            cell = redraw_eyes(cell, src, m["frames"][base], False, band=(0.1, 0.75))
        if base in m.get("glint", ()):
            cell = glint(cell, src, m["frames"][base])
        if base in m.get("red_eyes", ()):
            cell = redraw_eyes(cell, src, m["frames"][base], False, ink=RED_EYE[1], band=(0.15, 0.7))
        cols.append((cell, cell))
    return sheet4(cols)


if __name__ == "__main__":
    for name in sys.argv[1:] or [n for n in MOBS if src_path(n).exists()]:
        Image.fromarray(build(name), "RGBA").save(f"assets/art/{name}.png")
        print(name)
