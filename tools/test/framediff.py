#!/usr/bin/env python3
"""두 화면(adb exec-out screencap 의 날것)에서 다른 점의 수를 센다: `framediff.py a.raw b.raw` → "다른 점 수 전체 점 수".

켜 보기 시험(android-smoke.sh)이 "확인을 눌러 화면이 바뀌었나"를 볼 때 쓴다(0497 붙임 1). 화면이 같은지 다른지만 보면
저절로 움직이는 장면(떠다니는 먼지·깜박이는 ▼)에서는 입력이 안 먹어도 "달라졌다"가 된다 — 얼마나 달라졌는지를 재서
가만히 둘 때와 견준다. 날것의 머리는 너비·높이·형식(+ 색 공간) 4바이트씩 12 또는 16바이트, 그 뒤가 점마다 4바이트.
표준 라이브러리만 쓴다(러너에 그림 라이브러리가 없다).
"""
import struct
import sys


def load(path):
    data = open(path, "rb").read()
    if len(data) < 16:
        raise SystemExit(f"{path}: 화면이 아니다({len(data)}바이트)")
    w, h = struct.unpack_from("<II", data)
    head = len(data) - w * h * 4
    if w == 0 or h == 0 or head not in (12, 16):
        raise SystemExit(f"{path}: 날것 화면이 아니다({w}x{h}, 머리 {head}바이트)")
    return w, h, memoryview(data[head:]).cast("I")


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    wa, ha, a = load(sys.argv[1])
    wb, hb, b = load(sys.argv[2])
    if (wa, ha) != (wb, hb):
        raise SystemExit(f"크기가 다르다: {wa}x{ha} · {wb}x{hb}")
    print(sum(1 for x, y in zip(a, b) if x != y), wa * ha)


if __name__ == "__main__":
    main()
