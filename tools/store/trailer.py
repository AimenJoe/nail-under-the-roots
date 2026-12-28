#!/usr/bin/env python3
"""상점 영상(트레일러) 잇기: 장면 칸 + 게임이 낸 효과음(기록에서 다시 섞음) + 장면마다 고른 음악 → 1920×1080 MP4.

    python3 tools/store/trailer.py <찍은 폴더(tr)> <출력.mp4>
    python3 tools/store/trailer.py --site <찍은 폴더(tr)> site/img/play_en.mp4   # 공식 페이지(영어)용: 같은 장면, 카드·소리 없이 960×540
    python3 tools/store/trailer.py --cover docs/epic/media/video-cover-1920x1080  # 영상 덮개(.png·.jpg) = 영상의 처음 카드

- 장면은 `tools/store/trailer_capture.js`로 찍는다(영어 화면, 칸 + audio.json + bufs/).
- 효과음: 게임이 낸 그대로(언제·어느 소리·크기·멈춤)를 칸 시각에 맞춰 다시 섞는다 — 타격감은 게임의 것.
  음악·환경음(웹은 mp3, 반복)은 기록에서 빼고, 장면마다 `SCENES`의 곡을 깐다(같은 곡이 이어지면 끊지 않고, 바뀌면 겹쳐 넘긴다).
- 그림은 게임 화면(960×540 = 320×180의 3배)을 가장 가까운 칸으로 2배(도트가 흐려지지 않게). 처음·끝 카드는 타이틀 그림 ×3 + 로고.
- 규격: Epic Storefront Media Guide(2026-12-01 원문) — 1920×1080, 30fps, MP4, ≤300MB, 소리 AAC 스테레오 48kHz **320kbps**.
  영상은 H.264 High@4.2(문서는 코덱을 적지 않는다 — 가장 널리 받는 것으로) — docs/epic/store-text.md.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
import epic_media  # noqa: E402  (로고·글자 찍기를 같이 쓴다)

ROOT = Path(__file__).resolve().parents[2]
MUSIC = ROOT / "assets" / "music"
SR = 48_000
FPS = 30

# (찍은 장면 폴더, 시작 초, 길이 초, 곡). 곡 이름은 assets/music/<이름>.ogg(src/music.rs Track::file과 같은 이름),
# "이름@초"면 그 초부터 튼다(머리가 조용한 곡).
# 2026-12-01(v1.0.2, 새 나일)에 다시 찍음 — 줄(ENTRY)·초(SECS)·그 밖: wave "웨이브 3부터" 9 · hall "넓은 방" 7(지대가 실행마다 달라 풀빛 뿌리 굴이
# 나올 때까지) · kongi "콩이" 6 PRE_ESC=1 · momo "모모: 아레나" 7 · mumu "무무(물길 아레나)" 8 · village1~4 "마을" 3 ENTERS=10
# KEYS="ArrowUp:0.5,-:9" + PROFILE_ONLY(단계마다 쌓는 기록 — 아래 `VILLAGE_STAGES`). 싸움 장면의 기록은 shots.js 기본 + 도감 깃발.
# 같은 줄도 실행마다 흐름이 달라 **찍을 때마다 칸을 보고 시작 초를 다시 고른다.**
# 2026-12-28에 1장 장면도 다시 찍었다(옛 칸을 남겨 두지 않았다) — 같은 줄·같은 초, 넓은 방은 네 번째에 풀빛 뿌리 굴이 나왔다.
SCENES = [
    ("wave", 4.0, 2.4, "field_overworld"),        # 들판: 무리 싸움("튜토리얼 보스"는 보스 체력이 이상해 보였다). 앞부분은 왼쪽 아래 구석이라 가운데로 온 뒤만
    ("hall", 0.3, 3.0, "roots_explorer@14"),      # 뿌리 굴: 넓은 방 무리
    ("kongi", 0.5, 2.5, "boss"),                  # 보스: 물든 아르마딜로("The shell opened!")
    ("momo", 0.8, 3.0, "boss"),                   # 모모로 싸우기
    ("mumu", 2.0, 3.6, "side_keeper"),            # 넷째 길 물길 보스
    # 뿌리 문 너머의 들판(2026-12-28, v1.1.0 뒤 — 사장 "스토어용 이미지나 동영상은? … 업데이트 해야하지 않을까?"): 함께 치기 둘 ·
    # 주인 넷 · 오르는 바구니 · 걷는 장면 둘. 찍은 줄·초는 아래 `FIELD_TAKES`. 곡은 지역의 곡(src/music.rs field_track) — 정원·고개는 짧아 한 곡으로.
    # 못의 나룻배는 넣지 않았다(탄 모습 그림을 새로 받는 중, 0494).
    ("t_momo", 0.0, 2.6, "ch2_hill"),             # 햇볕 언덕: 모모와 함께 치기(차올려 받기)
    ("dudu", 7.2, 2.6, "ch2_hill"),               # 언덕의 주인 황새
    ("t_kongi", 0.2, 2.7, "ch2_water"),           # 물가 숲: 콩이와 함께 치기(굴려 보내기)
    ("daru", 6.7, 3.0, "ch2_water"),              # 물가 숲의 주인 비버 — 마당에 물이 차오른다
    ("x_canopy", 0.2, 2.6, "ch2_canopy"),         # 수관: 나무 위 마을을 걷는다
    ("lift", 2.0, 2.5, "ch2_canopy"),             # 수관: 오르는 바구니 지키기
    ("magpie", 1.3, 2.7, "ch2_canopy"),           # 수관의 주인 까치 내외
    ("tori", 5.2, 2.4, "ch2_ridge"),              # 정원의 주인 어치 — 덩굴 벽이 서고 가림막에 매달린다
    ("x_ridge", 3.6, 1.4, "ch2_ridge"),           # 바람 너머: 바람이 멎은 틈에 줄을 건넌다(칸 151부터는 장면이라 그 앞까지만)
    ("warden", 7.5, 2.5, "ch2_ridge"),            # 바람 고개의 주인
    # 마을은 **자라는 네 단계**를 같은 자리에서 이어 붙인다(사장 2026-12-01 "점점 기물이 많아지는 식으로"): 기록만 바꿔 네 번 찍고
    # (PROFILE_ONLY — 포포·보리뿐 → 모모·첫 등불·싹 → 도토·우물·등불 여럿·화단 → 이웃 전부·꾸미기 전부), 나일이 멈춘 뒤(0.8초)부터.
    ("village1", 0.8, 1.1, "village_springs"),
    ("village2", 0.8, 1.1, "village_springs"),
    ("village3", 0.8, 1.1, "village_springs"),
    ("village4", 0.8, 2.2, "village_springs"),
]
# 들판 장면을 찍은 줄(ENTRY) · 초(SECS) · 그 밖(2026-12-28, 찍기 전용 빌드 = `--features clip`). 주인 싸움은 "M9 꿈" 줄 — 장면 없이
# 제 싸움터에서 주인만 나온다(싸움터를 두르는 보랏빛 실과 오른쪽 아래 시계가 보인다). 함께 치기는 손 칸이 가득 찬 줄에서 특기 키(L)를
# 한 번 누른다(누른 틱만 사람 손, 나머지는 자동 조종).
FIELD_TAKES = {
    "t_momo": ("T3 동행: 손 칸 가득", 8, 'KEYS="-:1.2,KeyL:0.15,-:9"'),
    "t_kongi": ("M5 물가 숲: 콩이와 함께 치기", 7, 'KEYS="-:0.5,KeyL:0.15,-:9"'),
    "dudu": ("M9 꿈: 두두", 12, ""),
    "daru": ("M9 꿈: 다루", 12, ""),
    "magpie": ("M6 꼭대기: 까치 내외(시험대)", 12, ""),
    "tori": ("M9 꿈: 토리", 12, ""),
    "warden": ("M9 꿈: 조청 할배", 12, ""),
    "lift": ("M6 오르는 바구니(T4)", 10, "ENTERS=4"),
    # 걷는 장면은 **개발 빌드**(자동 조종 없음 — 찍기 전용 빌드는 손을 놓는 틱마다 공격 버튼을 눌러 문으로 들어가 버렸다)로, 길은 KEYS로.
    "x_canopy": ("M6 다투는 마을 뒤", 5, 'ENTERS=8 KEYS="KeyD:0.7,KeyW:0.7,KeyA:1.6,KeyS:1.0,KeyD:1.0"'),
    "x_ridge": ("M8 바람 너머: 오르막(줄 건너기)", 7, 'PRE_ESC=1 KEYS="KeyD:7"'),  # 처음 두 번은 바람에 밀려 떨어진다 — 건너는 것은 3.6초부터
}
# 마을 네 단계의 기록(PROFILE_ONLY에 앞 단계부터 `;`로 이어 붙인다 — 단계 n = 1..n을 합친 것).
VILLAGE_STAGES = [
    "flag tutorial;flag bori;flag line.village_intro;count village_seeds 20",
    "flag momo;count momo_wins 3;count clears.Mole 1;flag decor.0;flag decor.2;count glowbugs_banked 120;flag quest.popo.asked;"
    "flag quest.popo.found;flag quest.popo.done;count lamp.popo 1;count plot.0.crop 6;count plot.0.age 1",
    "flag doto_memory;flag kongi;count clears.Mole 3;flag decor.1;flag decor.3;flag decor.4;flag decor.9;count glowbugs_banked 300;"
    "flag quest.bori.asked;flag quest.bori.found;flag quest.bori.done;count lamp.popo 3;count lamp.bori 2;count lamp.momo 1;"
    "count plot.0.age 2;count plot.1.crop 2;count plot.1.age 1;count garden.flowers 2;count garden.spot.0 1;count garden.spot.1 3",
    "flag clover;flag half_ending;flag line.halmae_arrive;count clears.Mole 4;flag decor.5;flag decor.6;flag decor.7;flag decor.8;"
    "count glowbugs_banked 450;count lamp.doto 2;count lamp.kongi 3;count lamp.clover 1;flag quest.momo.asked;flag quest.momo.found;"
    "flag quest.momo.done;count garden.flowers 4;count garden.spot.2 4;count garden.spot.3 7;count garden.berries 1",
]
INTRO = (3.0, "title_light")   # 처음 카드: 길이, 곡
OUTRO = (4.0, "ending")        # 끝 카드
XFADE = 0.5                    # 곡이 바뀔 때 겹치는 초
# 게임이 실제로 낸 비율 그대로: 기본 설정에서 곡은 0.42까지 올린다(기록의 svol 최댓값, 효과음은 낸 크기 그대로).
# 다 섞은 뒤 loudnorm으로 전체 크기만 맞춘다(-16 LUFS).
MUSIC_GAIN = 0.42
SFX_GAIN = 1.0


def decode(src) -> np.ndarray:
    """소리(파일 경로 또는 바이트)를 48kHz 스테레오 float32 (n, 2)로."""
    args = ["ffmpeg", "-v", "error", "-i", "pipe:0" if isinstance(src, bytes) else str(src),
            "-f", "f32le", "-ac", "2", "-ar", str(SR), "pipe:1"]
    out = subprocess.run(args, input=src if isinstance(src, bytes) else None, capture_output=True, check=True).stdout
    return np.frombuffer(out, dtype=np.float32).reshape(-1, 2).copy()


def sfx_bus(scene: Path, start: float, dur: float) -> np.ndarray:
    """기록한 효과음을 [start, start+dur) 구간으로 다시 섞는다. 시각 0 = 첫 칸."""
    d = json.loads((scene / "audio.json").read_text())
    t0, fps = d["t0"], d["fps"]
    bufs, music_keys = {}, set()
    for f in (scene / "bufs").glob("*.bin"):
        b = f.read_bytes()
        if b[:4] == b"RIFF":
            bufs[int(f.stem)] = b
        else:
            music_keys.add(int(f.stem))  # mp3 = 음악·환경음
    cache = {}
    inst = {}          # 재생 번호 → {key, t, end, loop, gains:[(t, g)]}
    active = {}        # 소리 번호 → {재생 번호}
    for ev in d["events"]:
        kind, t = ev[0], (ev[1] - t0) / 1000.0 - 1.0 / fps  # 칸 n은 시계가 (n+1)/fps만큼 흐른 뒤 찍혔다
        if kind == "play":
            _, _, key, vol, loop, pb = ev
            if key in music_keys or key not in bufs:
                continue
            inst[pb] = {"key": key, "t": t, "end": None, "loop": bool(loop), "gains": [(t, vol)]}
            active.setdefault(key, set()).add(pb)
        elif kind == "svol":
            for pb in active.get(ev[2], ()):
                inst[pb]["gains"].append((t, ev[3]))
        elif kind == "pvol" and ev[2] in inst:
            inst[ev[2]]["gains"].append((t, ev[3]))
        elif kind == "stop":
            for pb in active.pop(ev[2], set()):
                if inst[pb]["end"] is None:
                    inst[pb]["end"] = t
        elif kind == "pstop" and ev[2] in inst:
            if inst[ev[2]]["end"] is None:
                inst[ev[2]]["end"] = t
    n = int(round(dur * SR))
    out = np.zeros((n, 2), np.float32)
    for p in inst.values():
        if p["key"] not in cache:
            cache[p["key"]] = decode(bufs[p["key"]])
        a = cache[p["key"]]
        if len(a) == 0:
            continue
        s0 = int(round((p["t"] - start) * SR))
        end_t = p["end"] if p["end"] is not None else (None if p["loop"] else p["t"] + len(a) / SR)
        s1 = n if end_t is None else int(round((end_t - start) * SR))
        s1 = min(s1, n)
        if s1 <= 0 or s0 >= n or s1 <= s0:
            continue
        length = s1 - s0
        sig = np.tile(a, (length // len(a) + 1, 1))[:length] if p["loop"] else a[:length]
        g = np.empty(len(sig), np.float32)
        gains = p["gains"]
        for i, (gt, gv) in enumerate(gains):
            a_i = max(0, int(round((gt - p["t"]) * SR)))
            b_i = len(sig) if i + 1 == len(gains) else max(0, int(round((gains[i + 1][0] - p["t"]) * SR)))
            g[a_i:b_i] = gv
        sig = sig * g[:, None]
        lo, hi = max(0, s0), min(n, s0 + len(sig))
        if hi > lo:
            out[lo:hi] += sig[lo - s0:hi - s0]
    return out * SFX_GAIN


def music_bus(blocks):
    """blocks = [(길이 초, 곡)] → 이어진 음악. 같은 곡이 이어지면 계속, 바뀌면 XFADE만큼 겹쳐 넘긴다."""
    total = int(round(sum(b[0] for b in blocks) * SR))
    out = np.zeros((total + int(XFADE * SR) * 2, 2), np.float32)
    tracks, pos, i = {}, 0, 0
    while i < len(blocks):
        name = blocks[i][1]
        j, length = i, 0.0
        while j < len(blocks) and blocks[j][1] == name:
            length += blocks[j][0]
            j += 1
        file, _, off = name.partition("@")  # "곡@초" = 그 초부터(조용한 머리를 건너뛴다)
        if name not in tracks:
            tracks[name] = decode(MUSIC / f"{file}.ogg")[int(float(off or 0) * SR):]
        a = tracks[name]
        n = int(round(length * SR))
        tail = int(XFADE * SR) if j < len(blocks) else 0
        seg = np.tile(a, ((n + tail) // len(a) + 1, 1))[: n + tail].copy()
        fi = int(XFADE * SR)
        if i > 0:
            seg[:fi] *= np.linspace(0, 1, fi, dtype=np.float32)[:, None]
        if tail:
            seg[-tail:] *= np.linspace(1, 0, tail, dtype=np.float32)[:, None]
        else:
            fo = int(1.2 * SR)  # 마지막 곡은 끝에서 천천히 내린다
            seg[-fo:] *= np.linspace(1, 0, fo, dtype=np.float32)[:, None]
        out[pos:pos + len(seg)] += seg
        pos += n
        i = j
    return out[:total] * MUSIC_GAIN


def card(path: Path, sub: str = ""):
    """타이틀 그림(640×360) ×3 = 1920×1080 + 로고(+ 아래 한 줄)."""
    base = Image.open(ROOT / "assets" / "art" / "illust" / "title.png").convert("RGBA")
    im = epic_media.up(base, 3)
    epic_media.place(im, epic_media.up(epic_media.wordmark(), 9), 960, 330)
    if sub:
        epic_media.place(im, epic_media.up(epic_media.text_layer(sub, 12, epic_media.CREAM, bold=False), 5), 960, 880)
    im.convert("RGB").save(path)


# 상점 영상의 H.264 인자(2026-12-01): 예전에는 `-preset slow -tune animation`만 줘서 1080p30인데 **레벨 5.0**으로 나왔다
# (참조 프레임이 많아서) — 받아 주는 곳이 드문 레벨이라 High@4.2·참조 4·2초마다 키프레임·bt709 표시로 못 박는다.
X264 = ["-c:v", "libx264", "-preset", "slow", "-tune", "animation", "-crf", "16", "-pix_fmt", "yuv420p",
        "-profile:v", "high", "-level:v", "4.2", "-refs", "4", "-g", "60", "-keyint_min", "30",
        "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]


def run(*args):
    subprocess.run(args, check=True)


def site_clip(tr: Path, out: Path):
    """공식 페이지 영어판의 반복 클립(소리 없이 자동 재생): 장면만 960×540 그대로(게임 3배), 첫 칸은 <out>_poster.png."""
    tmp = Path(tempfile.mkdtemp(prefix="siteclip_"))
    seq = tmp / "seq"
    seq.mkdir()
    k = 0
    for name, start, dur, _ in SCENES:
        f0, nf = int(round(start * FPS)), int(round(dur * FPS))
        for i in range(f0, f0 + nf):
            (seq / f"r_{k:04d}.png").symlink_to(tr / name / f"f_{i:04d}.png")
            k += 1
    run("ffmpeg", "-v", "error", "-y", "-framerate", str(FPS), "-i", str(seq / "r_%04d.png"), "-c:v", "libx264",
        "-preset", "slow", "-tune", "animation", "-crf", "16", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", str(out))
    Image.open(seq / "r_0000.png").convert("RGB").save(out.with_name(out.stem + "_poster.png"), optimize=True)
    print(out, f"{k / FPS:.1f}s")


def main():
    if sys.argv[1] == "--site":
        site_clip(Path(sys.argv[2]), Path(sys.argv[3]))
        return
    if sys.argv[1] == "--cover":  # 영상 덮개 = 영상의 처음 카드(타이틀 그림 + 로고) — <이름>.png와 .jpg
        stem = Path(sys.argv[2])
        card(stem.with_suffix(".png"))
        Image.open(stem.with_suffix(".png")).convert("RGB").save(stem.with_suffix(".jpg"), quality=92, subsampling=0)
        return
    tr, out = Path(sys.argv[1]), Path(sys.argv[2])
    tmp = Path(tempfile.mkdtemp(prefix="trailer_"))
    parts, blocks, sfx = [], [], []

    def still(img: Path, secs: float, name: str, fade_in=False, fade_out=False):
        f = []
        if fade_in:
            f.append("fade=t=in:st=0:d=0.6")
        if fade_out:
            f.append(f"fade=t=out:st={secs - 0.8}:d=0.8")
        vf = ",".join(f) if f else "null"
        p = tmp / f"{name}.mp4"
        run("ffmpeg", "-v", "error", "-y", "-loop", "1", "-framerate", str(FPS), "-i", str(img), "-t", str(secs),
            "-vf", vf, *X264, str(p))
        parts.append(p)

    card(tmp / "intro.png")
    # 처음 카드는 어둠에서 떠오르지 않는다 — 첫 칸이 검으면 캐러셀 미리 보기가 빈 칸으로 보인다(Epic: 덮개가 검으면 안 된다).
    still(tmp / "intro.png", INTRO[0], "00_intro")
    blocks.append(INTRO)
    sfx.append(np.zeros((int(round(INTRO[0] * SR)), 2), np.float32))

    for k, (name, start, dur, track) in enumerate(SCENES, 1):
        sc = tr / name
        f0, nf = int(round(start * FPS)), int(round(dur * FPS))
        p = tmp / f"{k:02d}_{name}.mp4"
        run("ffmpeg", "-v", "error", "-y", "-framerate", str(FPS), "-start_number", str(f0), "-i", str(sc / "f_%04d.png"),
            "-frames:v", str(nf), "-vf", "scale=1920:1080:flags=neighbor", *X264, str(p))
        parts.append(p)
        blocks.append((nf / FPS, track))
        sfx.append(sfx_bus(sc, f0 / FPS, nf / FPS))

    card(tmp / "outro.png", "Out now")
    still(tmp / "outro.png", OUTRO[0], "99_outro", fade_out=True)
    blocks.append(OUTRO)
    sfx.append(np.zeros((int(round(OUTRO[0] * SR)), 2), np.float32))

    s = np.concatenate(sfx)
    m = music_bus(blocks)
    n = min(len(s), len(m))
    mix = s[:n] + m[:n]
    peak = float(np.abs(mix).max()) or 1.0
    mix = mix / max(1.0, peak / 0.89)  # 넘치면 낮춘다(-1dBFS)
    wav = tmp / "mix.f32"
    mix.astype(np.float32).tofile(wav)

    # loudnorm 한 번으로는 큰 타격음 몇 표본이 AAC로 풀었을 때 1.0을 넘었다(2026-12-01, 최고 1.44) — 뒤에 제한기를 둔다.
    lst = tmp / "parts.txt"
    lst.write_text("".join(f"file '{p}'\n" for p in parts))
    run("ffmpeg", "-v", "error", "-y", "-f", "concat", "-safe", "0", "-i", str(lst),
        "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", str(wav),
        "-c:v", "copy", "-af", "loudnorm=I=-16:TP=-1.5:LRA=11,alimiter=limit=0.8:level=disabled", "-c:a", "aac", "-b:a", "320k", "-ar", str(SR), "-shortest", "-movflags", "+faststart", str(out))
    print(out, f"{n / SR:.1f}s", f"peak {peak:.2f}")


if __name__ == "__main__":
    main()
