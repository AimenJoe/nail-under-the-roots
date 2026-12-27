"""2×2로 받은 초상화 한 장을 표정 넷으로 나눈다 → `sources/ai/<이름>_<표정>.png`(1024칸, `ai_portraits.py`가 읽는다).

실행: python3 tools/art/split_portraits.py sheets/jay_portraits_v1.png jay normal proud weary stubborn
      (표정은 왼쪽 위 · 오른쪽 위 · 왼쪽 아래 · 오른쪽 아래 차례)

칸 사이·둘레에 흰 틈이 있는 장(토리·조청 할배)은 틈을 찾아 그 안쪽만 쓴다 — 틈까지 넣으면 모서리가 흰빛이라
`ai_portraits._bg_color`가 배경을 흰색으로 읽어 베이지 배경이 하나도 안 지워진다(0485). 틈이 없는 장(하미·까치)은 반씩.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
# 흰 틈 가장자리의 섞인 점을 피해 안쪽으로 들이는 폭.
INSET = 5


def _spans(white):
    """흰 줄이 아닌 구간 둘(칸 둘)의 (시작, 끝)."""
    runs, start = [], None
    for i, w in enumerate(list(white) + [True]):
        if not w and start is None:
            start = i
        if w and start is not None:
            runs.append((start, i))
            start = None
    runs.sort(key=lambda r: r[0] - r[1])
    return sorted(runs[:2])


def panels(img):
    a = np.asarray(img.convert('RGB')).astype(int)
    white = a.min(axis=2) > 245
    rows, cols = _spans(white.mean(axis=1) > 0.95), _spans(white.mean(axis=0) > 0.95)
    if len(rows) < 2 or len(cols) < 2:   # 틈이 없는 장: 반씩
        h, w = a.shape[:2]
        return [(x, y, x + w // 2, y + h // 2) for y in (0, h // 2) for x in (0, w // 2)]
    return [(x0 + INSET, y0 + INSET, x1 - INSET, y1 - INSET) for (y0, y1) in rows for (x0, x1) in cols]


if __name__ == '__main__':
    sheet, name, faces = sys.argv[1], sys.argv[2], sys.argv[3:]
    img = Image.open(HERE / 'sources' / 'ai' / sheet).convert('RGB')
    for face, box in zip(faces, panels(img)):
        side = min(box[2] - box[0], box[3] - box[1])
        cell = img.crop((box[0], box[1], box[0] + side, box[1] + side)).resize((1024, 1024), Image.NEAREST)
        cell.save(HERE / 'sources' / 'ai' / f'{name}_{face}.png')
        print(f'{name}_{face}.png', box)
