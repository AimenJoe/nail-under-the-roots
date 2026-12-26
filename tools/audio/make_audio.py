"""효과음·음악 파일 만들기(docs/decisions/0081). 산출물(assets/sfx, assets/music)을 커밋하고, 이 파일이 원본이다.

실행(단계마다 따로, 자기 표의 파일만 다시 쓴다):
  python3 tools/audio/make_audio.py kenney <Kenney 폴더>
  python3 tools/audio/make_audio.py music <rpgchip 폴더> <어쿠스틱 폴더>
  python3 tools/audio/make_audio.py oga <OpenGameArt 폴더> [이름 …]   (이름을 주면 그 줄만 — 새 줄을 더할 때 옛 원본을 다시 받지 않는다)
  - Kenney(CC0): https://kenney.nl/assets/interface-sounds · impact-sounds · rpg-audio 의 zip을 한 폴더에 푼다.
  - rpgchip(CC0, Aureolus_Omicron): https://opengameart.org/content/15-melodic-rpg-chiptunes 의 zip을 푼다.
  - 어쿠스틱(CC0, OpenGameArt, 0154): 아래 `ACOUSTIC` 표의 페이지에서 받아 표의 파일 이름으로 한 폴더에 둔다.
  - OpenGameArt(CC0, 0234): `OGA_*` 표. 페이지 https://opengameart.org/content/<slug> 마다 <slug> 폴더 하나에 받은
    파일을 그대로 두고, zip은 그 안 x/에 푼다.
  → assets/sfx/<이름>_<n>.wav, assets/music/<이름>.ogg(데스크톱·Android) + .mp3(웹)
  ffmpeg(libvorbis·libmp3lame)와 numpy가 있어야 한다.

- 효과음: 44.1kHz 모노 16비트 WAV(웹·네이티브 모두 그대로 푼다, quad-snd는 mp3를 못 푼다). 끝의 조용한 꼬리를
  자르고(봉우리 −40dB 아래) 끝 5ms를 줄인다. 봉우리를 −1dBFS로 맞춘다(Kenney ogg는 풀면 +2dB까지 넘는 것이 있어
  그대로 16비트로 쓰면 깨진다). 소리마다 크기는 코드(`sfx.rs`의 표)에서 곱한다.
- 음악: 칩튠은 사실상 모노(옆 성분 −36dB 아래)라 모노로 줄인다(크기 절반). 어쿠스틱 곡은 좌우 폭이 넓어(−1~−3dB)
  스테레오로 둔다(네이티브는 어차피 스테레오 f32로 풀어 메모리는 같다). 처음·끝 5ms를 줄여 고리 이음매의 딸깍을
  없앤다. 평균 크기를 −15dB RMS 근처로 맞추되 봉우리는 −1dBFS를 넘기지 않는다. ogg q4, mp3 V5.
- 표(SFX·MUSIC·OGA_*)를 고치면 그 단계를 다시 돌리고, sfx.rs·music.rs의 표와 assets/LICENSES.md를 함께 고친다.
"""
import glob
import os
import subprocess
import sys

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SR = 44100

# (게임 이름, Kenney 파일 이름들, 최대 길이 초). 같은 이름의 여러 파일 = 무작위로 고르는 변형.
# 메뉴 이동·확인·적 맞음·상자는 사장이 고른 OpenGameArt 소리로 바꿨다(`OGA_SFX`, 0234).
SFX = [
    ("ui_back", ["back_002"], 0.12),
    ("buy", ["handleCoins2"], 0.40),
    ("deny", ["error_004"], 0.15),
    ("enemy_die", ["impactSoft_heavy_000", "impactSoft_heavy_002", "impactSoft_heavy_004"], 0.45),
    ("hurt", ["impactPunch_heavy_002", "impactPunch_heavy_004"], 0.40),
]

# (게임 이름, 출처, 파일 이름). 출처 "chip" = rpgchip 폴더(모노), "acoustic" = 어쿠스틱 폴더(스테레오).
# music.rs의 TRACKS와 같은 이름. 쉬는 곳(타이틀·마을·쉼터)은 피아노·바이올린, 모험하는 곳은 칩튠(0154).
MUSIC = [
    ("title", "acoustic", "prologue_theme"),
    ("village", "acoustic", "lovely_town"),
    ("field", "chip", "rpgchip02_bittersweet_story"),
    ("camp", "acoustic", "snowfall_looped"),
    ("roots", "chip", "rpgchip06_dungeon"),
    ("deep", "chip", "rpgchip07_the_shrine_of_mysteries"),
    ("boss", "chip", "rpgchip14_battle_2"),
]

# 어쿠스틱 곡의 출처(모두 OpenGameArt 페이지 라이선스 칸 "CC0", 2026-10-27 받음). 파일 이름 ← 받은 파일.
ACOUSTIC = {
    "prologue_theme": "https://opengameart.org/content/prologue-theme (Cleyton Kauffman, zip 안 Prologue Theme.wav)",
    "lovely_town": "https://opengameart.org/content/lovely-town (fluffclipse, Lovely town_0.ogg)",
    "snowfall_looped": "https://opengameart.org/content/snowfall (Kistol, Snowfall (Looped ver.)_0.ogg)",
}

# OpenGameArt에서 사장이 듣고 고른 소리(0234, 2026-10-29 듣기 페이지). 모두 페이지 라이선스 칸이 "CC0" 하나뿐인 것만.
# 출처·작가는 assets/LICENSES.md. 효과음: (게임 이름, slug, 그 폴더 안의 파일들 = 변형, 최대 길이 초).
JUNKALA = "x/The Essential Retro Video Game Sound Effects Collection [512 sounds] By Juhani Junkala/"
OGA_SFX = [
    ("ui_move", "interface-sounds", ["x/Audio/tick_002.ogg"], 0.08),
    ("ui_confirm", "interface-sounds", ["x/Audio/confirmation_001.ogg"], 0.30),
    ("enemy_hit", "512-sound-effects-8-bit-style",
     [JUNKALA + "Weapons/Melee/sfx_wpn_punch2.wav", JUNKALA + "Weapons/Melee/sfx_wpn_punch3.wav"], 0.30),
    ("chest", "50-rpg-sound-effects", ["x/OGG/doorOpen_1.ogg"], 0.90),
    ("swing", "rpg-sound-pack", ["x/RPG Sound Pack/battle/swing.wav"], 0.25),
    ("step", "50-rpg-sound-effects", [f"x/OGG/footstep0{i}.ogg" for i in range(4)], 0.30),
    ("pickup", "gem-collect-sfx", ["gem-gather-stereo-reverb.wav"], 1.50),
    ("dodge", "swishes-sound-pack", ["x/swishes/swish-12.wav"], 0.20),
    ("burrow", "shovel-sound", ["shovel_0.ogg"], 0.90),
    ("emerge", "jump-landing-sound", ["jumpland.wav"], 0.45),
    # 물가 숲(M5-2, 0362): 다루의 꼬리 치기 = 빠르게 치고 짧게 흩어지는 첨벙 둘(변형), 물벽 = 묵직하고 긴 첨벙.
    # Claude가 숫자로 고름(활성 0.5초 안팎·봉우리 30ms 안·무게중심 3~4kHz / 1.4초·1.6kHz·300Hz 위 72%) — 귀 판정은 사장.
    ("splash", "40-cc0-water-splash-slime-sfx", ["x/splash_02.ogg", "x/splash_12.ogg"], 0.60),
    ("wash", "ocean-splash", ["cannon_miss_0.ogg"], 1.50),
]
# 음악: (게임 이름, slug, 파일). 모두 어쿠스틱 곡처럼 스테레오·−19dB RMS·리미터. 옛 곡은 지우지 않고 같이 쓴다(music.rs).
OGA_MUSIC = [
    ("title_light", "first-light-particles-%E2%80%93-cc0-atmospheric-pianoambient", "first_light_particles_0.wav"),
    ("village_springs", "hot-springs-town", "hot_spring_town_1.ogg"),
    ("field_overworld", "2-whimsical-rpg-themes", "RPG%20Overworld.flac"),
    ("camp_calm", "jrpg-pack-4-calm", "x/Calm1 - A Place I Call Home.ogg"),
    ("roots_explorer", "cave-explorer", "caveexplorer_hq.mp3"),
    ("deep_pool", "the-seeing-pool", "the_seeing_pool.flac"),
    ("silk", "the-relic-under-the-ice", "the_relic_under_the_ice_0.wav"),
    ("boss_rise", "jrpg-pack-5-action", "x/Action1 - Encounter With The Witches.ogg"),
    ("final", "fantasy-lament-for-a-warriors-soul", "Lament_for_a_Warriors_Soul_REUPLOAD.mp3"),
    ("ending", "goodbye-to-friends", "TS3.mp3"),
    # 옆 굴(0275 R40, 사장이 듣기 페이지에서 고름 2026-11-03): 쉼터 하프 독주·굴 종소리 아르페지오·주인 싸움 관현악.
    ("side_camp", "meadow-thoughts", "Meadow%20Thoughts.ogg"),
    ("side_path", "crystal-cave-song18", "song18_0.mp3"),
    ("side_keeper", "boss-battle-music", "Juhani%20Junkala%20-%20Epic%20Boss%20Battle%20%5BSeamlessly%20Looping%5D.wav"),
    # 2차(장소마다 곡 둘, 0234): 굴은 런마다 번갈아, 주인은 1단계 곡(깨어나면 위 side_keeper로).
    ("side_path_alt", "mysterious-cave-theme-loop", "cave_in_game.ogg"),
    ("side_keeper_calm", "battle-theme-b-for-rpg", "battleThemeB.mp3"),
    # 3차: 쉼터 둘째 곡(런마다 side_camp와 번갈아).
    ("side_camp_alt", "a-small-fire-will-do-calming-loop", "a_small_fire_will_do.wav"),
    # 2장 들판(0482): 지역마다 하나 + 나루의 밤. 사장이 듣기 페이지에서 골랐다(2026-12-23).
    ("ch2_hill", "forest-exploration", "forest_exploration_loop.flac"),
    ("ch2_water", "river-at-8pm", "River at 8pm.mp3"),
    ("ch2_water_night", "happy-lullaby-song17", "song17.mp3"),
    ("ch2_canopy", "beautiful-forest-orchestra", "beautiful_forest_16bit_44.1khz_1.ogg"),
    ("ch2_garden", "yellow-flowers-and-tall-mossy-trees", "flora.ogg"),
    ("ch2_ridge", "icy-heights", "theme-loop.ogg"),
]
# 원본 끝의 빈 소리를 잘라 고리가 바로 이어지게 한다: 이름 → (초, 줄이는 초).
# ch2_water 원본은 165.5초 — 여음이 160초에 −60dB 아래로 잦아들고 그 뒤 5.5초는 들리지 않는다.
OGA_CUT = {"ch2_water": (160.0, 0.3)}
# 같은 RMS로 맞춰도 귀에는 작은 곡을 더 올린다: 이름 → dB. ch2_water는 여린 앞뒤가 길고 낮은 소리가 많아 들판 곡 가운데 가장 작았다.
OGA_GAIN = {"ch2_water": 2.0}
# 환경음(음악 밑에 깔린다, 모노): (게임 이름, slug, 파일, 모양). "loop" = 그대로 고리,
# "scatter" = 3초 새소리 조각을 AMB_BED초 바탕 위 `SCATTER` 자리에 흩어 둔다(3초마다 같은 소리가 되풀이되지 않게).
OGA_AMB = [
    ("amb_meadow", "bird-chirping-sounds", "birdchirping071414.wav", "scatter"),
    ("amb_cave", "dripping-water-loop", "atmosbasement.mp3_.flac", "loop"),
    ("amb_deep", "rumble-fx", "rumble.wav", "loop"),
    # 옆 굴의 땅속 물길(0275 R40): 낮은 바람 + 물방울 고리.
    ("amb_stream", "loopable-dungeon-ambience", "dungeon_ambient_1_0.ogg", "loop"),
]
AMB_BED = 24.0
SCATTER = [(0.8, 1.0), (5.6, 0.55), (9.1, 0.85), (14.3, 0.5), (18.4, 0.75)]  # (초, 크기)
AMB_RMS = -24

PEAK = 10 ** (-1 / 20)
ACOUSTIC_RMS = -19


def decode(path, channels=1):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", str(channels), "-ar", str(SR), "-"],
        capture_output=True, check=True,
    ).stdout
    a = np.frombuffer(raw, dtype=np.float32).astype(np.float64)
    return a.reshape(-1, channels) if channels > 1 else a


def find(folder, name):
    hits = [
        p
        for ext in ("ogg", "wav", "flac", "mp3")
        for p in glob.glob(os.path.join(folder, "**", f"{name}.{ext}"), recursive=True)
    ]
    if not hits:
        sys.exit(f"없다: {name}.ogg|wav|flac|mp3 ({folder})")
    return sorted(hits)[0]


def fade_edges(a, ms_in, ms_out):
    a = a.copy()
    n_in, n_out = int(SR * ms_in / 1000), int(SR * ms_out / 1000)
    shape = (-1, 1) if a.ndim > 1 else (-1,)
    if n_in:
        a[:n_in] *= np.linspace(0.0, 1.0, n_in).reshape(shape)
    if n_out:
        a[-n_out:] *= np.linspace(1.0, 0.0, n_out).reshape(shape)
    return a


def write_wav(path, a):
    pcm = (np.clip(a, -1.0, 1.0) * 32767).astype("<i2")
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", "1", "-i", "-",
         "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", path],
        input=pcm.tobytes(), check=True,
    )


def write_sfx(name, sources, max_s):
    """효과음 하나(변형들): 이 이름의 옛 변형을 지우고 <이름>_<n>.wav로 쓴다."""
    out = os.path.join(ROOT, "assets", "sfx")
    os.makedirs(out, exist_ok=True)
    for old in glob.glob(os.path.join(out, f"{name}_[0-9]*.wav")):
        os.remove(old)
    for i, src in enumerate(sources):
        a = decode(src)
        # 소리가 시작하기 전 빈 곳과 조용한 꼬리를 자른다.
        loud = np.nonzero(np.abs(a) > np.abs(a).max() * 0.01)[0]
        a = a[max(loud[0] - 22, 0):loud[-1] + 1][: int(SR * max_s)]
        a = fade_edges(a, 0, 5) * (PEAK / np.abs(a).max())
        path = os.path.join(out, f"{name}_{i}.wav")
        write_wav(path, a)
        print(f"{os.path.relpath(path, ROOT)}  {len(a) / SR * 1000:.0f}ms  ← {os.path.basename(src)}")


def make_sfx(kenney):
    for name, files, max_s in SFX:
        write_sfx(name, [find(kenney, f) for f in files], max_s)


def limit(a, block=64, attack_db=1.0, release_db=0.03):
    """미리 보는 봉우리 리미터: 64샘플(1.5ms) 칸마다 −1dBFS를 넘지 않을 이득을 구하고, 내려갈 때는 칸마다 1dB씩
    미리(≈6ms 앞부터), 올라올 때는 칸마다 0.03dB씩(4dB를 ≈190ms에) 움직인다. 칸 가운데 사이를 직선으로 이어
    어느 샘플도 −1dBFS를 넘지 않는다(이웃 칸의 최솟값을 쓰기 때문)."""
    n = len(a)
    nb = -(-n // block)
    peak = np.abs(a).reshape(n, -1).max(axis=1)
    peak = np.pad(peak, (0, nb * block - n)).reshape(nb, block).max(axis=1)
    need = np.minimum(0.0, 20 * np.log10(PEAK / np.maximum(peak, 1e-9)))
    g = np.minimum(need, np.minimum(np.r_[0.0, need[:-1]], np.r_[need[1:], 0.0]))
    for i in range(nb - 2, -1, -1):
        g[i] = min(g[i], g[i + 1] + attack_db)
    for i in range(1, nb):
        g[i] = min(g[i], g[i - 1] + release_db)
    centers = np.arange(nb) * block + block / 2
    gain = 10 ** (np.interp(np.arange(n), centers, g) / 20)
    print(f"  리미터: 가장 깊게 {g.min():.1f}dB, 1dB 넘게 누른 시간 {(g < -1).mean() * 100:.2f}%")
    return a * (gain.reshape(-1, 1) if a.ndim > 1 else gain)


def encode_music(name, a, label):
    """곡 하나를 ogg(네이티브)·mp3(웹)로. 처음·끝 5ms를 줄여 고리 이음매의 딸깍을 없앤다."""
    out = os.path.join(ROOT, "assets", "music")
    os.makedirs(out, exist_ok=True)
    ch = 2 if a.ndim > 1 else 1
    a = fade_edges(a, 5, 5)
    pcm = (np.clip(a, -1.0, 1.0) * 32767).astype("<i2").tobytes()
    for ext, args in [("ogg", ["-c:a", "libvorbis", "-q:a", "4"]), ("mp3", ["-c:a", "libmp3lame", "-q:a", "5"])]:
        path = os.path.join(out, f"{name}.{ext}")
        subprocess.run(
            ["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", str(ch), "-i", "-",
             "-map_metadata", "-1", *args, path],
            input=pcm, check=True,
        )
        print(f"{os.path.relpath(path, ROOT)}  {len(a) / SR:.1f}s  {os.path.getsize(path) // 1024}KB  ← {label}")


def acoustic_level(a, extra_db=0.0):
    """어쿠스틱 곡은 봉우리가 드물게 튀어 봉우리로만 맞추면 칩튠보다 5dB까지 작다. 칩튠 크기(−19dB RMS)로
    올리고 넘는 봉우리만 리미터로 누른다. 크기는 가운데(좌우 평균)로 잰다.
    `extra_db`만큼 목표보다 더 올린다(`OGA_GAIN`)."""
    mid = a.mean(axis=1) if a.ndim > 1 else a
    rms = np.sqrt((mid ** 2).mean())
    return limit(a * (10 ** ((ACOUSTIC_RMS + extra_db) / 20) / rms))


def make_music(chip, acoustic):
    for name, src, f in MUSIC:
        ch = 2 if src == "acoustic" else 1
        a = decode(find(acoustic if src == "acoustic" else chip, f), ch)
        if src == "acoustic":
            a = acoustic_level(a)
        else:
            # 크기는 −15dB RMS 근처, 봉우리는 −1dBFS를 넘기지 않는다.
            rms = np.sqrt((a ** 2).mean())
            a = a * min(10 ** (-15 / 20) / rms, PEAK / np.abs(a).max())
        encode_music(name, a, f)


def oga_path(oga, slug, f):
    path = os.path.join(oga, slug, f)
    if not os.path.exists(path):
        sys.exit(f"없다: {path} (https://opengameart.org/content/{slug} 에서 받는다)")
    return path


def make_oga(oga, only=()):
    """`only`(게임 이름들)를 주면 그 줄만 다시 만든다. 비우면 OGA_* 표 전부."""
    pick = lambda name: not only or name in only
    for name, slug, files, max_s in OGA_SFX:
        if pick(name):
            write_sfx(name, [oga_path(oga, slug, f) for f in files], max_s)
    for name, slug, f in OGA_MUSIC:
        if pick(name):
            a = decode(oga_path(oga, slug, f), 2)
            if name in OGA_CUT:
                end, out = OGA_CUT[name]
                a = fade_edges(a[: int(SR * end)], 0, out * 1000)
            encode_music(name, acoustic_level(a, OGA_GAIN.get(name, 0.0)), f)
    for name, slug, f, shape in OGA_AMB:
        if not pick(name):
            continue
        a = decode(oga_path(oga, slug, f))
        # 크기는 원본 조각으로 잰다(흩어 둔 바탕은 대부분 조용해 평균이 낮다). 물방울처럼 드문 봉우리는 누르지 않고
        # 봉우리에서 멈춘다(리미터로 누르면 똑 소리가 뭉개진다).
        a = a * min(10 ** (AMB_RMS / 20) / np.sqrt((a ** 2).mean()), PEAK / np.abs(a).max())
        if shape == "scatter":
            bed = np.zeros(int(SR * AMB_BED))
            for at, gain in SCATTER:
                i = int(SR * at)
                n = min(len(a), len(bed) - i)
                bed[i:i + n] += fade_edges(a[:n], 20, 200) * gain
            a = bed
        else:
            a = fade_edges(a, 30, 30)
        encode_music(name, a, f)


if __name__ == "__main__":
    step, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if step == "kenney" and len(args) == 1:
        make_sfx(*args)
    elif step == "music" and len(args) == 2:
        make_music(*args)
    elif step == "oga" and len(args) >= 1:
        make_oga(args[0], set(args[1:]))
    else:
        sys.exit(__doc__)
