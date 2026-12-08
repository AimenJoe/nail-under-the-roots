# 2장 둘째 지역(물가 숲) 그림 프롬프트

◆3 설문(2026-12-08)의 답 "만들기 시작할 때 목록과 프롬프트를 대화로 — 언덕과 같은 차례". 누가 무엇인지는 `docs/chapter-2/regions.md` "물가 숲"(적 표·주인 표·드는 것)과 `docs/chapter-2.md` "사람"(미루·다루). 쓰는 법·지키는 것은 [`ch2-hill-prompts.md`](ch2-hill-prompts.md) 0장 그대로(2장의 적은 물들지 않았다 · 대화마다 새로 · 크기는 견줄 것을 짚어 · 가는 것은 굵게 · 적은 한 색 외곽선 · 바닥 위에서 읽혀야 한다 · 걷기는 영상에서 · ✦는 `strip_logo.py`로).

**바닥이 바뀐다**: 물가 숲은 짙은 흙·젖은 돌·물(파랑)이다. 언덕처럼 초록을 피하는 것보다 **파랑과 짙은 갈색을 피한다** — 물방개는 짙은 몸이면 물 칸에서 사라진다(등에 밝은 노란 테).

## 목록과 차례
| 차례 | 받는 것 | 붙일 그림 | 받은 원본 이름(`tools/art/sources/ai/` 아래) | Claude가 하는 것 |
|---|---|---|---|---|
| 1 | 잡몹 물방개 시트(4×2) | `sprites/ref/ref_redo_style.png` | `sprites/diving_beetle_v1.png` | `mobs_ai.py` `MOBS` 한 줄(24칸) |
| 2 | 미루(수달 나루지기) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/miru_concepts.png` | 실제 크기 시안 → 고르기(대화) |
| 2 | 다루(비버 둑 목수, 주인) 생김새 여섯 안 | `sprites/ref/ref_redo_style.png` | `sprites/daru_concepts.png` | 같음 |
| 3 | 고른 안으로 미루 시트·걷기 영상·캐릭터 시트·초상화 넷 | 고른 안 | `sprites/miru_v1.png`·`miru_walk_v1.gif`·`sheets/miru.png`·`sheets/miru_portraits_v1.png` | 언덕의 라미와 같은 길(`neighbors_ai.py`·`ai_portraits.py`) |
| 3 | 고른 안으로 다루 시트 두 장(3×2씩)·초상화 넷·새끼 셋 | 고른 안 | `sprites/daru_v1.png`·`daru_v1b.png`·`sheets/daru_portraits_v1.png`·`sprites/kits_v1.png` | 두두와 같은 길(`mobs_ai.py` 48칸) |
| 4 | 물가의 것(나룻배·장대·떠내려오는 통나무·물목 말뚝 셋 빛깔·물문·수달네 집 문·조개 목걸이·비버 이빨 조각) | `sprites/ref/ref_hub_style.png` | `sprites/water_props_v1.png` | 언덕 10-2·10-3과 같은 틀 |
| 5 | 일러스트 `water_gate` — 물문 앞의 수달과 비버(맺음 장면) | 고른 안 둘 | `illust/water_gate.png` | `ai_illust.py` `AI_SCENES` |
| — | 콩이 동행 걷기 | 없음 — 지금 `kongi.png` 걷기 넷을 쓴다 | | |

타일(둑·선착·물목·수위 두 장)은 먼저 팩(Sunnyside 물가)과 코드로 짜 보고, 모자라면 그때 목록을 낸다.
곡(밤 변주)은 CC0에서 Claude가 고른다(`make_audio.py`).

## 1. 물방개 (체력 3, 물 칸에 잠겼다가 곁의 땅으로 솟는다 — 솟는 동안 안 맞는다)
```
Draw a new creature in EXACTLY the pixel art style of the attached sprites (a cute top-down action game: chunky
pixels, soft 3-4 tone shading, light from the top-left, warm cozy colors). The attached sprites are only a STYLE
reference: do not draw those animals.

The creature: a round little DIVING BEETLE, a smooth oval shell in deep olive-brown with a BRIGHT YELLOW rim all
around the edge of the shell, a small head with two short stubby antennae, and two big flat paddle-like hind legs
with a fringe. It is a real water bug drawn as a cute game creature: bouncy and curious, never scary. It is NOT evil
or corrupted: glossy black eyes with one white highlight, no red glow, no purple threads, no mouth line. Draw the
legs and antennae THICK and bold (at least 3 pixel blocks wide), because the game shrinks the sheet a lot.
Dark plum outline (#2B1D2A) of one color around the whole silhouette. Do NOT use blue on the beetle.

Size: the beetle is about half as tall as the raccoon in the reference, round and low.
4 columns x 2 rows, 8 frames, every frame the same body size and the same pixel block size.
EVERY frame is a side view facing RIGHT (never a back view or front view).
Solid magenta background (#FF00FF), figures well separated, no text, no grid lines, no shadows, no effects, no water.
1. standing   2. walking (paddle legs forward)   3. walking (paddle legs back)   4. crouching low, about to dive
5. only the top of the shell and the eyes showing, the rest hidden below (submerged; draw just the visible top part
with a flat bottom edge)   6. bursting up and forward out of the ground, legs spread
7. hurt (flinching back, eyes squeezed shut)   8. knocked out: lying on its back, legs curled up, eyes closed
```

## 2. 미루 · 다루 — 1단계 생김새 여섯 안(새 대화마다 `ref_redo_style.png` 한 장)

### 미루 (수달, 나루지기 — 물이 말라 배가 안 떠서 애가 탄다. 말이 빠르고 걱정이 많지만 배를 모는 솜씨는 자랑이다)
```
Character design exploration for a NEIGHBOR character in a cute top-down pixel art action game: MIRU, a river
OTTER who runs the little ferry of a riverside wood. The stream has dried up and the boat cannot float, so Miru is
worried and talks fast — warm, proud of steering the boat, easy to like.
The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone shading, light
from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Miru in a 3x2 grid, each standing upright in a 3/4 top-down view facing right, each
about as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as an otter from its silhouette alone, even when shrunk to 28 pixels tall: a long sleek body,
a small round head with tiny round ears, a wide pale muzzle with whiskers drawn thick, a long thick tapering tail,
webbed paws, glossy chestnut-brown fur with a cream throat and belly, big kind dark eyes with a white highlight,
no mouth line. Give each design a ferryman's thing: a long wooden pushing pole, a coil of rope, a small oilcloth
hat or a neck scarf. Vary the six: slim and tall / round and chubby / a wide straw ferry hat / a striped neck scarf
and a rope over the shoulder / holding the pole in both paws, worried / an older one with grey whiskers.
Never draw blue fur or blue clothes as the main color (the game's ground is water).
```

### 다루 (비버, 둑 목수 — 물문 앞 둑이 제 집. "둑은 집이야. 집을 헐라고?" 고집 세고 자랑스럽지만 새끼 셋의 부모. 무섭지 않다)
```
Character design exploration for the BOSS of a region in a cute top-down pixel art action game: DARU, a BEAVER
who builds and guards a big dam of logs and sticks. The dam is Daru's home, and three little kits live behind it.
Daru is not a villain: big, stubborn, proud of the dam, a hard-working carpenter, worried for the kits, and in the
end gentle. The attached sprites are the STYLE reference (chunky pixels, dark plum 1px outline, soft 3-4 tone
shading, light from the top-left, warm cozy colors). Do not redraw the attached characters.

Draw SIX different designs of Daru in a 3x2 grid, each standing upright in a 3/4 top-down view facing right, each
about TWICE as tall as the raccoon in the reference. Solid magenta background (#FF00FF), no text, no shadows.
Every design must read as a beaver from its silhouette alone, even when shrunk to 44 pixels tall: a big round
heavy body, small round ears, two big orange front teeth, a BIG flat paddle tail with a crisscross pattern (drawn
large and clear), warm brown fur with a lighter muzzle, kind dark eyes with a white highlight. Keep it cute and
rounded. Give each design a carpenter's things: a gnawed stick, a leather tool apron, wood chips stuck in the fur,
a pencil-like twig behind one ear. Vary the six: tall and broad / round and fluffy / a carpenter's apron / a big
log carried on the shoulder / an old one with a chipped tooth / arms crossed, stubborn. Never draw red glowing
eyes, purple threads or anything scary. Never blue as the main color.
```

3~5(시트·초상화·물가의 것·일러스트)는 고른 안을 받은 뒤 이 문서에 더하고 대화로 드린다.
