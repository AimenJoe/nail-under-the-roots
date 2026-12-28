"""나노바나나로 그린 초상화 원본(tools/art/sources/ai/*.png)을 대화창 초상화 칸(88×88)으로 만든다(docs/decisions/0107·0108).

portraits.py의 sheet()가 부른다. 원본이 있으면 그 칸을 이 그림으로 바꿔 끼우고, 없으면 직접 그린 그림 그대로 둔다.
PNG를 손으로 고치지 않고, 원본에 할 일을 모두 여기에 둔다(같은 원본 = 같은 결과):
  1. 오른쪽 아래 ✦(Gemini 앱 로고)는 원본에서 이미 지웠다(strip_logo.py, 0133).
  2. 고칠 것(검은 선 → 자두빛, 빨간 눈 밝히기 등)을 원본별 표대로.
  3. 배경(가장자리와 이어진 밝은 베이지)을 투명하게, 몸과 떨어진 반짝이·티끌은 지운다.
  4. 88×88로 줄이고(덩어리 평균), 같은 캐릭터 표정 넷을 한 팔레트로 맞춘다(디더 없이).
  5. Naïl 털빛 1~3: 털 색만 portraits.FUR_VARIANTS 경사로 옮긴다(목도리·주둥이·앞발·발톱·눈은 그대로).
  6. 틀 맞추기(FIT): 캐릭터마다 그림 속 여백이 달라 칸에서 크기가 달라 보인다(포포는 높이 71%, Naïl은 94%).
     표정들을 합친 캐릭터 영역으로 정사각형을 잘라, 높이가 칸의 FIT 비율이 되고 가슴 아래는 칸 밖으로 조금 나가게 한다.
     FIT가 1보다 크면 위(귀 끝)를 칸 맨 위에 맞추고 가슴 아래를 칸 밖으로 더 내보낸다(모모의 긴 귀).
"""
import colorsys
import os

from PIL import Image

ROOT = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(ROOT, 'sources', 'ai')
W = H = 88
# 캐릭터: 원본 이름 → (첫 칸, 표정 순서 = 칸 순서, 틀 맞추기). 틀이 None이면 원본 그대로(Naïl이 기준).
# 칸 번호는 portraits.py 맨 위 표, 표정 이름은 원본 파일 이름 `<이름>_<표정>.png`.
# vivid: 채도 높은 작은 색에 따로 뗄 팔레트 칸 수. 포포의 노란 연필이 회색 털에 밀려 황토색이 돼서 켰다.
# Naïl은 0: 켜면 나머지 색의 나뉨이 달라져 주둥이 중간 단이 털 색과 묶이고, 털빛 변형의 주둥이가 물들었다.
CHARACTERS = {
    'nail': (0, ('normal', 'happy', 'worried', 'determined'), None, 0),
    'popo': (5, ('normal', 'happy'), 0.92, 16),
    # 모모는 귀가 길어 높이로 맞추면 얼굴이 작아진다. 1보다 크게 잡아 귀 끝을 칸 맨 위에 두고 가슴을 칸 아래로 내보낸다
    # (처음엔 귀 끝을 잘랐는데 거슬렸다, 사장). 1.22에서 얼굴이 Naïl·포포와 비슷하다.
    'momo': (12, ('normal', 'happy', 'worried'), 1.22, 16),
    # 물든 모모: 돌아온 모모 보통 표정을 고쳐 그려 틀이 1px까지 같다 → 같은 틀. 보라 실은 눈 팔레트(보랏빛) 칸을, 초록 눈은 채도 칸을 쓴다.
    'momo_tainted': (7, ('normal', 'pained'), 1.22, 16),
    # 보리: 원본이 칸을 거의 채워(Naïl처럼) 틀은 그대로. 선도 짙은 자두빛이라 따로 고치지 않는다.
    'bori': (10, ('normal', 'happy'), None, 16),
    # 들쥐 대장 = 물든 보리(0032). 보리 보통 표정을 고쳐 그려 틀이 같다.
    'chief': (9, ('glare',), None, 16),
    # 누룩 할매: 몸이 칸 아래로 이어지고 흰 몸이 배경 베이지와 가까워 아래 끝 번지기를 끈다(CHEST_AT_BOTTOM). 틀은 그대로.
    'halmae': (15, ('normal', 'happy'), None, 16),
    # 엄마 두더지: Naïl 초상화를 함께 넣어 같은 그림체로 그리고, 털을 한 단 짙고 매끈하게 고쳐 Naïl과 갈랐다. 틀은 그대로.
    'mom': (17, ('gentle',), None, 16),
    # 도토: 몸이 원본 942줄에서 끝나(CUT_AT) 잘라 쓰고, 틀을 높이 96%로 맞춘다.
    'doto': (31, ('normal', 'happy'), 0.96, 16),
    # 물든 도토: 도토 보통 표정을 고쳐 그려 틀·잘린 줄이 같다. 눈은 호박색 빛(0052).
    'doto_tainted': (30, ('glare',), 0.96, 16),
    # 수수: 원본에 둘레 여백이 있어 틀을 맞춘다(높이 100%). 다리 사이에 갇힌 배경 틈을 지운다(HOLES).
    'susu': (33, ('normal', 'happy'), 1.0, 16),
    # 콩이: 원본이 칸을 채워 틀은 그대로. 주둥이 위 머리 판의 밝은 테두리가 배경색과 가까워 틈 지우기(HOLES)는 켜지 않는다.
    'kongi': (36, ('normal', 'happy'), None, 16),
    # 물든 콩이: 콩이 보통 표정을 고쳐 그려 틀이 같다. 눈은 옅은 하늘빛 빛(0054).
    'kongi_tainted': (35, ('glare',), None, 16),
    # 토끼풀(0165): 원본은 머리가 188~960줄(높이 75%)이라 틀을 높이 96%로 맞춘다. 꽃·잎은 vivid 칸으로.
    'clover': (39, ('normal', 'happy'), 0.96, 16),
    # 물든 토끼풀: 머리 틀은 보통과 같고 가슴이 1020줄까지 내려와 960줄에서 잘라(CUT_AT) 보통과 같은 틀로. 초록 빛 눈(FIXES).
    'clover_tainted': (38, ('glare',), 0.96, 16),
    # 무무(0275, 눈 없는 늙은 동굴도롱뇽): 칸 41 물든 무무, 칸 42 풀린 무무 보통. 원본이 몸을 칸 아래까지 채우고
    # 아가미가 양옆으로 뻗어 틀은 그대로. 아가미 산호색은 vivid 칸으로.
    'mumu': (42, ('normal',), None, 16),
    # 물든 무무: 보통 초상화를 고쳐 그려 틀이 같다. 눈 대신 피부 밑 붉은 빛 둘, 보라 실은 목·앞발·아가미 밑동.
    'mumu_tainted': (41, ('glare',), None, 16),
    # 라미(2장 햇볕 언덕의 길잡이 들쥐, 0338): 2×2 한 장(`sheets/rami_portraits_v1.png`)을 네 칸으로 잘라 받았다.
    # 칸 43~46 = 보통·기쁨·걱정·뿌듯함(뿌듯함은 `Face::Determined` 자리). 지팡이·가방까지 들어 높이로 맞추면 얼굴이
    # 포포보다 작다 — 1.0(가방은 칸 아래로). 1.1은 얼굴이 포포만 해지지만 넓은 오른귀가 칸 옆에서 잘렸다.
    'rami': (43, ('normal', 'happy', 'worried', 'proud'), 1.0, 16),
    # 작은 들쥐(H-4의 말하는 이, 0357 뒤): 2×2 한 장(`sheets/pup_portraits_v1.png`)을 네 칸으로 잘랐다.
    # 칸 47~50 = 보통(궁금함)·기쁨·걱정·놀람(놀람은 `Face::Determined` 자리). 라미와 같은 틀.
    'pup': (47, ('normal', 'happy', 'worried', 'surprised'), 1.0, 16),
    # 미루(2장 물가 숲의 나루지기 수달, M5): 2×2 한 장(`sheets/miru_portraits_v1.png`)을 네 칸으로 잘랐다(넷을 2배로 키운 1024칸).
    # 칸 51~54 = 보통(조금 불안)·기쁨·걱정·뿌듯함(뿌듯함은 결의 자리). 넓은 밀짚모자가 칸을 채워 라미와 같은 틀.
    'miru': (51, ('normal', 'happy', 'worried', 'proud'), 1.0, 16),
    # 다루(물가 숲의 주인, 둑 목수 비버, M5): 같은 꼴(`sheets/daru_portraits_v1.png`). 칸 55~58 = 고집(보통 자리)·뿌듯한 웃음
    # (기쁨 자리)·걱정·다정함(결의 자리 — 싸움이 끝난 뒤의 얼굴).
    'daru': (55, ('stubborn', 'proud', 'worried', 'gentle'), 1.0, 16),
    # 하미(수관 마을의 바구니지기 하늘다람쥐, M6): 같은 꼴(`sheets/hami_portraits_v1.png` → `hami_<표정>.png` 넷). 칸 59~62 =
    # 점잖은 보통·흐뭇함(기쁨 자리)·한숨(걱정 자리)·놀람(결의 자리).
    'hami': (59, ('normal', 'happy', 'sigh', 'surprised'), 1.0, 16),
    # 마리와 모리(수관 마을의 주인 까치 내외, M6): 한 장 2×2(`sheets/magpie_portraits_v1.png` — 윗줄 마리, 아랫줄 모리)를 넷으로
    # 나눠 `mari_<표정>.png`·`mori_<표정>.png`. 둘 다 표정이 둘이라 보통·기쁨 자리에 같은 얼굴(뻔뻔함 — 이 내외는 웃을 때도
    # 그 얼굴이다), 걱정 자리에 둘째 얼굴: 마리 칸 63~65 = 뻔뻔·뻔뻔·뿔남, 모리 칸 66~68 = 값 부르기·값 부르기·삐침.
    'mari': (63, ('cheeky', 'cheeky', 'annoyed'), 1.0, 16),
    'mori': (66, ('sly', 'sly', 'sulk'), 1.0, 16),
    # 토리(잊힌 정원의 주인 어치, M7 — 0485): 2×2 한 장(`sheets/jay_portraits_v1.png`)을 `split_portraits.py`로 넷으로
    # (흰 틈 안쪽만) 나눠 `jay_<표정>.png`. 칸 69~72 = 바로잡는 보통·뿌듯함(기쁨 자리)·지침(걱정 자리)·고집(결의 자리).
    'jay': (69, ('normal', 'proud', 'weary', 'stubborn'), 1.0, 16),
    # 조청 할배(바람 너머의 주인, 늙은 거미, M8 — 0485): 같은 꼴(`sheets/warden_portraits_v1.png` → `warden_<표정>.png`).
    # 칸 73~76 = 엄함(보통 자리)·풀림(기쁨 자리 — 싸움이 끝난 뒤의 얼굴)·지침(걱정 자리)·놀람(결의 자리 — 눈이 보인다).
    'warden': (73, ('stern', 'peace', 'weary', 'startled'), 1.0, 16),
}
# 크림색 가슴이 원본 아래 끝에 닿는 캐릭터: 배경 지우기를 아래 끝에서 시작하지 않는다(_character_mask).
CHEST_AT_BOTTOM = {'momo', 'momo_tainted', 'halmae', 'doto', 'doto_tainted', 'clover_tainted', 'pup'}
# 몸이 원본 아래 끝보다 위에서 잘린 캐릭터: 그 줄(원본 1024px)까지만 쓴다. 도토는 942줄에서 몸이 끝나고 아래가 배경 띠라,
# 크림색 배(배경과 거리 30, 허용 34 안)가 그 띠를 타고 지워져 칸에 구멍이 났다. 잘라서 몸이 아래 끝에 닿게 하고 CHEST_AT_BOTTOM.
CUT_AT = {'doto': 942, 'doto_tainted': 942, 'clover_tainted': 960}
# 몸에 둘러싸인 배경 틈을 지울 캐릭터(_clear_holes): 할매 갓·대 사이, 수수 다리 사이.
HOLES = {'halmae', 'susu'}
# 몸 밑에 바닥 그림자가 깔린 원본: 그 색(배경과 이어진 것만 지운다)과 허용 거리. 조청 할배는 다리 사이에 그림자 조각이 남았다.
FLOOR = {'warden': (212, 185, 157)}
FLOOR_TOL = 14
# 틀 맞출 때 가슴 아래를 칸 밖으로 보내는 몫(잘린 가슴 = Naïl의 칸 밖으로 나간 앞발과 같은 틀).
FIT_CUT = 0.02
# 틀이 1보다 클 때 귀 끝 위에 남길 여백 몫.
FIT_TOP = 0.01
# 한 캐릭터 표정들을 맞출 팔레트: 눈(보랏빛) EYE_COLORS + 채도 높은 색(캐릭터 표의 vivid) + 나머지 REST_COLORS.
# 32·48색 한 덩어리면 Naïl 눈의 보랏빛과 목도리 주황이 털 갈색에 묻혔다(눈은 점이 적어 팔레트를 나눌 때 사라진다).
EYE_COLORS = 8
REST_COLORS = 56


def _hsv(c):
    return colorsys.rgb_to_hsv(c[0] / 255, c[1] / 255, c[2] / 255)


def _plum_lines(img, keep):
    """거의 검은 선을 Naïl·포포와 같은 자두빛 선으로(모모 원본만 선이 검정으로 나왔다). 눈 상자 keep 안(눈동자·속눈썹)은 그대로.
    좌표는 원본 1024px 기준. 밝기 순서는 지켜서 선 가장자리의 섞인 점도 자두빛 쪽으로 옮긴다."""
    lo, hi, top = (40, 24, 38), (64, 42, 52), 56
    sx = img.width / 1024
    boxes = [tuple(int(v * sx) for v in b) for b in keep]
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            c = px[x, y]
            m = max(c)
            if m < top and not any(x0 <= x < x1 and y0 <= y < y1 for (x0, y0, x1, y1) in boxes):
                t = m / top
                px[x, y] = tuple(int(lo[i] + (hi[i] - lo[i]) * t) for i in range(3))


# 모모 눈 상자(원본 1024px): 왼눈·오른눈. 세 표정 모두 같은 자리다.
MOMO_EYES = [(410, 470, 580, 640), (680, 480, 800, 640)]
# 물든 모모 괴로운 표정의 눈물(원본 1024px). 흰빛 물들이기에서 뺀다.
MOMO_TEAR = (395, 590, 465, 675)
# 들쥐 대장(물든 보리)에서 흰빛 물들이기를 뺄 자리(원본 1024px): 수염 왼쪽·오른쪽, 눈 둘.
CHIEF_KEEP = [(395, 520, 570, 710), (750, 510, 910, 700), (430, 410, 570, 510), (660, 420, 760, 500)]
# 몸 둘레에 빛 번짐이 붙은 캐릭터(빛나는 실): 흰빛을 보랏빛으로 물들인다(_tint_glow).
HALO = {
    'momo_tainted': MOMO_EYES + [MOMO_TEAR],
    'chief': CHIEF_KEEP,
}
# 보랏빛 눈 팔레트(EYE_COLORS)를 떼지 않는 캐릭터: 들쥐 대장은 눈이 빨강이고 털이 보라 기운 잿빛이라,
# 떼면 털이 그 칸을 다 차지해 보라 실이 털 색과 묶였다(흰 줄로 보였다). 실은 채도 칸으로 간다. 물든 도토·콩이도 털이 보라 기운이라 같다.
NO_EYE_SPLIT = {'chief', 'doto_tainted', 'kongi_tainted'}

def _glow_eyes(img, boxes, hues, out_hue, min_sat=0.4, out_sat=0.82):
    """눈 상자 안의 빛 색(색상이 hues 안, 채도 > 0.4)을 밝고 진하게. 흰 반사·검은 선은 그대로.
    물든 눈은 88px로 줄이면 흐려져 빛나는 눈으로 읽히지 않았다(들쥐 대장은 검붉게, 물든 도토는 흐린 주황 갈색).
    실에 묶인 동물 = 작게 빛나는 눈이 이야기 약속이다(nano-banana-prompts.md 세계 규칙). hues = (낮은 끝, 높은 끝), 0을 넘어가면 낮은 끝 > 높은 끝.
    min_sat·out_sat: 옮길 점의 채도 문턱과 옮긴 채도. 물든 콩이의 홍채는 채도 0.21의 흰빛 하늘색이라 문턱을 낮추고, 옅은 하늘빛이 남게 0.45로."""
    lo, hi = hues
    sx = img.width / 1024
    px = img.load()
    for (x0, y0, x1, y1) in boxes:
        for y in range(int(y0 * sx), int(y1 * sx)):
            for x in range(int(x0 * sx), int(x1 * sx)):
                h, s, v = _hsv(px[x, y])
                inside = (lo <= h <= hi) if lo <= hi else (h >= lo or h <= hi)
                if inside and s > min_sat and v > 0.18:
                    r, g, b = colorsys.hsv_to_rgb(out_hue, out_sat, min(1.0, 0.62 + v * 0.6))
                    px[x, y] = (int(r * 255), int(g * 255), int(b * 255))


# 얼린 팔레트(frozen_palette): 확인을 받은 캐릭터의 팔레트를 파일로 두고, 나중에 다시 그린 표정은 그 팔레트에 맞춰 찍기만 한다.
# 팔레트를 표정들로 새로 만들면 표정 하나를 다시 그려도 다른 표정의 색까지 바뀌었다(Naïl 결의를 다시 그리자 기쁨의 볼이
# 진한 빨강이 되고, 털빛 변형의 주둥이 중간 단이 털로 칠해졌다, 0117). Naïl만 얼렸다.
# 0340: Naïl 초상화를 새 그림체(`sheets/nail_portraits_v3b.png` — 코를 키운 판 — 2×2를 넷으로)로 바꾸며 팔레트를 새 넷에서 다시 떠 얼렸다(옛 것은 git에).

# 원본별로 더 고칠 것(원본 px 좌표). Naïl 결의 표정의 눈 색 고침은 다시 그린 원본이 처음부터 연보라라 뺐다(0117).
FIXES = {}
FIXES['chief_glare'] = lambda img: _glow_eyes(img, CHIEF_KEEP[2:], (0.95, 0.05), 0.99)
# 물든 도토 눈 상자(원본 1024px): 왼눈·오른눈. 호박색(색상 0.05~0.14)을 꿀빛으로.
DOTO_TAINTED_EYES = [(545, 480, 690, 610), (770, 480, 870, 610)]
FIXES['doto_tainted_glare'] = lambda img: _glow_eyes(img, DOTO_TAINTED_EYES, (0.05, 0.14), 0.09)
# 물든 콩이 눈 상자(원본 1024px). 흰빛 하늘색(색상 0.45~0.62, 채도 0.12 넘음)을 옅지만 분명한 하늘빛으로(0054).
KONGI_TAINTED_EYES = [(490, 460, 630, 570)]
FIXES['kongi_tainted_glare'] = lambda img: _glow_eyes(img, KONGI_TAINTED_EYES, (0.45, 0.62), 0.54, 0.12, 0.45)
# 물든 토끼풀 눈 상자(원본 1024px): 왼눈·오른눈. 머리 위 토끼풀 잎(300~410줄)은 상자 밖. 초록(색상 0.2~0.45)을 밝은 풀빛으로(0165).
CLOVER_TAINTED_EYES = [(455, 430, 625, 580), (695, 430, 830, 580)]
FIXES['clover_tainted_glare'] = lambda img: _glow_eyes(img, CLOVER_TAINTED_EYES, (0.2, 0.45), 0.33)
for _face in ('normal', 'happy', 'worried', 'tainted_normal', 'tainted_pained'):
    FIXES[f'momo_{_face}'] = lambda img: _plum_lines(img, MOMO_EYES)


def _drop_edge(img, n=4):
    """원본 네 가장자리의 흰 띠(2×2 한 장을 자를 때 남은 칸 사이 흰 줄, 1~2px)를 바로 안쪽 색으로 덮는다.
    작은 들쥐는 이 띠에서 배경색을 재어(_bg_color) 크림색 바탕이 하나도 지워지지 않고 네모로 남았다."""
    w, h = img.size
    px = img.load()
    for y in range(h):
        for x in range(w):
            if x < n or y < n or x >= w - n or y >= h - n:
                px[x, y] = px[min(max(x, n), w - 1 - n), min(max(y, n), h - 1 - n)]


for _face in ('normal', 'happy', 'worried', 'surprised'):
    FIXES[f'pup_{_face}'] = _drop_edge


def _bg_color(img):
    """배경색: 위 두 모서리와 좌우 가운데 네 점의 평균. 네 점 가운데 나머지와 먼(거리 40 넘는) 점은 뺀다.
    물든 콩이는 왼쪽 가운데가 짙은 등딱지 위라 평균이 배경에서 벗어나, 배경이 하나도 지워지지 않았다(0122)."""
    w, h = img.size
    px = img.load()
    pts = [px[0, 0], px[w - 1, 0], px[0, h // 2], px[w - 1, h // 2]]
    dist = lambda a, b: sum((a[i] - b[i]) ** 2 for i in range(3)) ** 0.5
    keep = [p for p in pts if sorted(dist(p, q) for q in pts)[2] <= 40] or pts
    return tuple(sum(c[i] for c in keep) // len(keep) for i in range(3))


def _character_mask(img, tol=34, from_bottom=True, floor=None):
    """가장자리와 이어진 배경(밝은 베이지)을 빼고, 남은 것 가운데 가장 큰 덩어리(캐릭터)만 참.
    from_bottom: 아래 끝에서도 배경을 번질지. Naïl은 앞발 사이 아래에 갇힌 배경이 있어 켜야 하고,
    모모는 크림색 가슴이 아래 끝에 닿고 배경 베이지와 가까워 켜면 가슴이 통째로 투명해진다(CHEST_AT_BOTTOM)."""
    w, h = img.size
    px = img.load()
    bg = _bg_color(img)
    near = lambda c, to, r: sum((c[i] - to[i]) ** 2 for i in range(3)) <= r * r
    # floor: 몸 밑에 깔린 바닥 그림자 색(조청 할배 — 다리 사이에 남았다). 배경과 이어진 것만, 좁은 허용으로 같이 지운다.
    near_bg = lambda c: near(c, bg, tol) or (floor is not None and near(c, floor, FLOOR_TOL))
    is_bg = [[False] * w for _ in range(h)]
    stack = [(x, 0) for x in range(w)] + ([(x, h - 1) for x in range(w)] if from_bottom else [])
    stack += [(0, y) for y in range(h)] + [(w - 1, y) for y in range(h)]
    while stack:
        x, y = stack.pop()
        if not (0 <= x < w and 0 <= y < h) or is_bg[y][x] or not near_bg(px[x, y]):
            continue
        is_bg[y][x] = True
        stack += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    # 남은 것의 덩어리: 가장 큰 것만(배경 위 반짝이·티끌을 지운다).
    label = [[0] * w for _ in range(h)]
    best, best_n, n = 0, 0, 0
    for y0 in range(h):
        for x0 in range(w):
            if is_bg[y0][x0] or label[y0][x0]:
                continue
            n += 1
            count, stack = 0, [(x0, y0)]
            label[y0][x0] = n
            while stack:
                x, y = stack.pop()
                count += 1
                for (i, j) in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    xx, yy = x + i, y + j
                    if 0 <= xx < w and 0 <= yy < h and not is_bg[yy][xx] and not label[yy][xx]:
                        label[yy][xx] = n
                        stack.append((xx, yy))
            if count > best_n:
                best, best_n = n, count
    return [[label[y][x] == best for x in range(w)] for y in range(h)]


def _tint_glow(img, mask, keep):
    """빛나는 실 둘레·가운데의 흰빛을 보랏빛으로. 원본의 흰빛은 실 빛과 밝은 배경 베이지가 섞인 것이라 어두운 대화창에서 하얗게 튀었다(사장).
    - 거의 배경색인 번짐(채도 < 0.12)은 어두운 보라(밝기 0.42): 어두운 바탕 위의 은은한 빛으로 읽힌다.
    - 그보다 짙은 흰빛(채도 < 0.3, 밝기 > 0.75)은 연보라(밝기 0.62~0.88, 밝을수록 밝게).
    번짐을 지우면(바깥에서 벗기기) 남은 실 고리가 칸 한 점(원본 약 12px)보다 가늘어져 88px로 줄일 때 귀 밖 고리가 사라졌다. 그래서 지우지 않고 물들인다.
    keep 상자(눈·눈물, 원본 1024px)는 그대로."""
    sx = img.width / 1024
    boxes = [tuple(int(v * sx) for v in b) for b in keep]
    px = img.load()
    for y in range(img.height):
        for x in range(img.width):
            if not mask[y][x] or any(x0 <= x < x1 and y0 <= y < y1 for (x0, y0, x1, y1) in boxes):
                continue
            hh, s, v = _hsv(px[x, y])
            if s < 0.3 and v > 0.75:
                value = 0.42 if s < 0.12 else min(0.88, 0.62 + (v - 0.75))
                r, g, b = colorsys.hsv_to_rgb(0.76, 0.42, value)
                px[x, y] = (int(r * 255), int(g * 255), int(b * 255))


def _clear_holes(img, mask, tol=20, min_area=200):
    """캐릭터에 둘러싸여 가장자리와 이어지지 않은 배경 틈(배경색에 아주 가까운 덩어리)도 지운다.
    할매 머리 위 갓·대 사이 틈이 베이지로 남았다(사장). 크림색 몸이 배경과 가까운 캐릭터(모모 가슴)는 지워지면 안 되니 HOLES에 든 캐릭터만."""
    w, h = img.size
    px = img.load()
    bg = _bg_color(img)
    near = lambda c: sum((c[i] - bg[i]) ** 2 for i in range(3)) <= tol * tol
    seen = [[False] * w for _ in range(h)]
    for y0 in range(h):
        for x0 in range(w):
            if seen[y0][x0] or not mask[y0][x0] or not near(px[x0, y0]):
                continue
            comp, stack = [], [(x0, y0)]
            seen[y0][x0] = True
            while stack:
                x, y = stack.pop()
                comp.append((x, y))
                for (i, j) in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    xx, yy = x + i, y + j
                    if 0 <= xx < w and 0 <= yy < h and not seen[yy][xx] and mask[yy][xx] and near(px[xx, yy]):
                        seen[yy][xx] = True
                        stack.append((xx, yy))
            if len(comp) >= min_area:
                for (x, y) in comp:
                    mask[y][x] = False


def _shrink(img, mask):
    """88×88로 줄인다: 칸마다 캐릭터 점의 평균 색, 칸의 절반 넘게 캐릭터면 불투명."""
    w, h = img.size
    px = img.load()
    out = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    o = out.load()
    for oy in range(H):
        y0, y1 = oy * h // H, (oy + 1) * h // H
        for ox in range(W):
            x0, x1 = ox * w // W, (ox + 1) * w // W
            acc, cnt, tot = [0, 0, 0], 0, 0
            for y in range(y0, y1):
                for x in range(x0, x1):
                    tot += 1
                    if mask[y][x]:
                        c = px[x, y]
                        acc[0] += c[0]
                        acc[1] += c[1]
                        acc[2] += c[2]
                        cnt += 1
            if cnt * 2 > tot:
                o[ox, oy] = (acc[0] // cnt, acc[1] // cnt, acc[2] // cnt, 255)
    return out


def _shared_palette(cells, vivid_colors, eye_split=True, frozen=None):
    """표정들을 한 팔레트로(디더 없이). 투명은 그대로."""
    strip = Image.new('RGB', (W * len(cells), H), (0, 0, 0))
    for i, c in enumerate(cells):
        flat = Image.new('RGB', (W, H), (0, 0, 0))
        flat.paste(c, (0, 0), c)
        strip.paste(flat, (i * W, 0))
    # 투명 칸의 검정이 팔레트를 먹지 않게, 불투명 점만 모아 팔레트를 만든다.
    opaque = [c.getpixel((x, y))[:3] for c in cells for y in range(H) for x in range(W)
              if c.getpixel((x, y))[3]]

    def is_eye(p):
        h, s, v = _hsv(p)
        return 0.6 <= h <= 0.85 and s > 0.12 and v > 0.2

    def colors(points, n):
        if not points:
            return []
        img = Image.new('RGB', (len(points), 1))
        img.putdata(points)
        q = img.quantize(colors=n, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        used = sorted({i for i in q.getdata()})
        raw = q.getpalette()
        return [tuple(raw[i * 3:i * 3 + 3]) for i in used]

    def is_vivid(p):
        h, s, v = _hsv(p)
        return s > 0.45 and v > 0.45

    if not eye_split:
        is_eye = lambda p: False
    eye = [p for p in opaque if is_eye(p)]
    if frozen:
        entries = frozen
        return _apply_palette(cells, entries)
    split = vivid_colors > 0
    vivid = [p for p in opaque if split and not is_eye(p) and is_vivid(p)]
    rest = [p for p in opaque if not is_eye(p) and not (split and is_vivid(p))]
    entries = colors(eye, EYE_COLORS) + colors(vivid, vivid_colors) + colors(rest, REST_COLORS)
    return _apply_palette(cells, entries)


def _apply_palette(cells, entries):
    """칸들을 팔레트 entries에 맞춰 찍는다(디더 없이, 가장 가까운 색). 투명은 그대로."""
    pal = Image.new('P', (1, 1))
    flat_pal = [v for c in entries for v in c]
    pal.putpalette(flat_pal + flat_pal[-3:] * (256 - len(entries)))
    out = []
    for c in cells:
        flat = Image.new('RGB', (W, H), (0, 0, 0))
        flat.paste(c, (0, 0), c)
        q = flat.quantize(palette=pal, dither=Image.Dither.NONE).convert('RGBA')
        q.putalpha(c.getchannel('A'))
        out.append(q)
    return out


def _is_fur(c):
    """털 갈색인가. 목도리·매듭(붉은 주황), 주둥이(밝은 베이지와 그 붉은 그늘), 앞발·볼(분홍), 눈(보라), 선(자두빛)은 아니다.
    88×88 팔레트를 위치와 함께 재 보니: 털은 밝은 단일수록 노란 쪽(색상 0.07~0.09, 밝기 ≤0.64), 어두운 단은 붉은 쪽(0.01~0.06).
    주둥이 그늘(0.05·밝기 0.62)과 매듭(0.04·0.63)은 밝은데 붉은 쪽이라 털이 아니다."""
    h, s, v = _hsv(c)
    # 밝은 결(밝기 0.66~0.8)도 털이다(잿빛 결의 표정 이마에 주황 획이 남았다). 같은 밝기의 주둥이·발톱은 자리로 지킨다(_cream).
    if not (0.25 <= s <= 0.5 and v <= 0.8):
        return False
    return 0.065 <= h <= 0.12 or (h < 0.065 and v < 0.55)


def _cream(cell):
    """털빛 변형에서 지킬 자리: 밝은 베이지(색상 0.08~0.14, 채도 0.2~0.42, 밝기 ≥0.7) 덩어리 가운데 주둥이(가장 큰 것)와 아래쪽 발톱.
    가장 큰 덩어리(주둥이)는 줄마다 왼쪽~오른쪽 끝까지 채우고(가운데 단·주름이 털과 같은 색이라), 모두 한 칸 넓힌다.
    색만으로 가르면 주둥이에 털색 얼룩이, 주둥이 아래 주름에 회색 줄이 생겼다."""
    px = cell.load()
    light = set()
    for y in range(H):
        for x in range(W):
            p = px[x, y]
            if p[3]:
                h, s, v = _hsv(p)
                if 0.08 <= h <= 0.14 and 0.2 <= s <= 0.42 and v >= 0.7:
                    light.add((x, y))
    comps, seen = [], set()
    for start in light:
        if start in seen:
            continue
        comp, stack = set(), [start]
        seen.add(start)
        while stack:
            x, y = stack.pop()
            comp.add((x, y))
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    q = (x + i, y + j)
                    if q in light and q not in seen:
                        seen.add(q)
                        stack.append(q)
        comps.append(comp)
    # 발톱은 아래쪽(앞발 줄) 덩어리만. 이마의 밝은 결도 같은 색이라 위쪽 작은 덩어리는 털로 둔다(결의 표정 이마에 주황 조각이 남았다).
    area = set()
    for comp in comps:
        if sum(p[1] for p in comp) / len(comp) >= H * 0.68:
            area |= comp
    if comps:
        muzzle = max(comps, key=len)
        area |= muzzle
        for y in {p[1] for p in muzzle}:
            xs = [p[0] for p in muzzle if p[1] == y]
            area.update((x, y) for x in range(min(xs), max(xs) + 1))
    return {(x + i, y + j) for (x, y) in area for i in (-1, 0, 1) for j in (-1, 0, 1)}


def fur_variant(cell, ramp):
    """털 색만 경사 ramp(어두움 → 밝음 5단)로 옮긴다. 털 색의 밝기 순서는 그대로. 주둥이·발톱 자리는 건드리지 않는다."""
    px = cell.load()
    keep = _cream(cell)
    furs = sorted({px[x, y][:3] for y in range(H) for x in range(W) if px[x, y][3] and _is_fur(px[x, y])},
                  key=lambda c: 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2])
    if not furs:
        return cell.copy()
    lum = lambda c: 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
    lo, hi = lum(furs[0]), lum(furs[-1])
    remap = {}
    for c in furs:
        t = (lum(c) - lo) / max(1.0, hi - lo) * (len(ramp) - 1)
        i = min(len(ramp) - 2, int(t))
        f = t - i
        remap[c] = tuple(int(ramp[i][k] + (ramp[i + 1][k] - ramp[i][k]) * f) for k in range(3))
    out = cell.copy()
    o = out.load()
    for y in range(H):
        for x in range(W):
            c = o[x, y]
            if c[3] and c[:3] in remap and (x, y) not in keep:
                o[x, y] = remap[c[:3]] + (c[3],)
    return out


def _fit(images, masks, frac):
    """표정들을 합친 캐릭터 영역으로 같은 정사각형을 잘라(표정끼리 틀이 같게) 높이가 frac이 되게 한다."""
    w, h = images[0].size
    ys = [y for m in masks for y in range(h) if any(m[y])]
    xs = [x for m in masks for x in range(w) if any(m[y][x] for y in range(0, h, 4))]
    top, bottom, left, right = min(ys), max(ys) + 1, min(xs), max(xs) + 1
    side = int((bottom - top) / frac)
    if frac > 1:
        # 키보다 칸이 작으면 위(귀 끝)를 칸 맨 위에 맞추고 남는 것은 가슴 아래로 내보낸다(귀가 잘리면 거슬린다, 사장).
        y0 = top - int(side * FIT_TOP)
        y1 = y0 + side
    else:
        y1 = bottom - int(side * FIT_CUT)
        y0 = y1 - side
    x0 = (left + right) // 2 - side // 2
    out_i, out_m = [], []
    for img, m in zip(images, masks):
        ci = Image.new('RGB', (side, side), img.getpixel((0, 0)))
        ci.paste(img.crop((max(0, x0), max(0, y0), min(w, x0 + side), min(h, y1))), (max(0, -x0), max(0, -y0)))
        cm = [[0 <= x0 + x < w and 0 <= y0 + y < h and m[y0 + y][x0 + x] for x in range(side)] for y in range(side)]
        out_i.append(ci)
        out_m.append(cm)
    return out_i, out_m


def character(name):
    """<이름>_<표정>.png를 칸 그림으로(표정 순서대로). 하나라도 없으면 None(직접 그린 그림을 쓴다)."""
    _, faces, fit, vivid = CHARACTERS[name]
    paths = [os.path.join(SRC, f'{name}_{f}.png') for f in faces]
    if not all(os.path.exists(p) for p in paths):
        return None
    images, masks = [], []
    for f, p in zip(faces, paths):
        img = Image.open(p).convert('RGB')   # ✦는 원본에서 이미 지웠다(strip_logo.py, 0133)
        if name in CUT_AT:
            img = img.crop((0, 0, img.width, CUT_AT[name]))
        fix = FIXES.get(f'{name}_{f}')
        if fix:
            fix(img)
        images.append(img)
        mask = _character_mask(img, from_bottom=name not in CHEST_AT_BOTTOM, floor=FLOOR.get(name))
        if name in HOLES:
            _clear_holes(img, mask)
        if name in HALO:
            _tint_glow(img, mask, HALO[name])
        masks.append(mask)
    if fit:
        images, masks = _fit(images, masks, fit)
    return _shared_palette([_shrink(i, m) for i, m in zip(images, masks)], vivid, name not in NO_EYE_SPLIT,
                           frozen_palette(name))


def frozen_palette(name):
    """얼린 팔레트 `sources/ai/<이름>_palette.png`(한 줄, 한 점 = 한 색)의 색들. 없으면 None(표정들로 새로 만든다)."""
    p = os.path.join(SRC, f'{name}_palette.png')
    if not os.path.exists(p):
        return None
    img = Image.open(p).convert('RGB')
    return [img.getpixel((x, 0)) for x in range(img.width)]


def cells(fur_variants):
    """{칸 번호: 88×88 RGBA}. 원본이 다 있는 캐릭터만. Naïl 털빛 k는 칸 18 + (k-1)*4부터."""
    out = {}
    for name, (first, _, _, _) in CHARACTERS.items():
        made = character(name)
        if not made:
            continue
        for i, c in enumerate(made):
            out[first + i] = c
        if name == 'nail':
            for k, ramp in fur_variants.items():
                for i, c in enumerate(made):
                    out[18 + (k - 1) * 4 + i] = fur_variant(c, ramp)
    return out
