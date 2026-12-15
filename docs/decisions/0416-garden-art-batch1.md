# 0416. 잊힌 정원 그림 첫 묶음 붙이기 · 토리 고르기

- 날짜: 2026-12-15
- 상태: 정했다(0331 — 그림을 어디에 어떻게 붙이는지·크기·고르기는 Claude가 정하고 보고). 0415의 다음 조각.

## 사장 말
- 명진 님이 그린 아홉 장(`art/ch2-garden-batch1`)을 `release/v1.1`에 합쳐 `docs/art/ch2-garden-prompts.md` 표와
  `ch2-canopy-prompts.md` 6장(윗마을 사람 넷)대로 게임에 붙인다. 토리는 시안 첫째 안(왼쪽 위 — 둥근 몸, 볏 뒤 푸른 깃)으로 정했으니
  `ref_jay_pick.png`로 잘라 두고 문서 3장에 토리 프롬프트 넷을 쓴다(세션 사이 전달, 2026-12-15).

## 만든 것
| 받은 원본 | 붙인 곳 | 코드 |
|---|---|---|
| `slug_v1.png` 민달팽이 4×2 | `slug.png` 24칸(키 약 12, 길이 약 17) — 칸 8 = 끈끈한 자국 웅덩이 | `mobs_ai.py` `MOBS["slug"]` · `art::SLUG_ROW` |
| `mantis_v1.png` 사마귀 4×2 | `mantis.png` 32칸(키 28) — 칸 8 뒷걸음 · 9 둘째 베기. 분홍빛 흰 몸이라 `pink`, 눈은 원본 빛점으로 다시 찍는다(`glint`) | `MOBS["mantis"]` · `art::MANTIS_ROW` |
| `upper_folk_v1.png` 윗마을 넷 4×3 | `upper_fix`·`upper_cut`·`upper_path`·`upper_kid.png` 32칸(어른 키 24, 아이 18) — 광장·줄 선 어른·아이가 코드 대역 대신 그림으로(시트가 없을 때만 대역) | `neighbors_ai.py` `SHEETS["upper_*"]`(한 원본을 넷이 나눠 쓴다 `file`) · `art::UPPER_ROWS` · `render/sorted.rs` |
| `garden_big_v1.png` 큰 것 다섯 | `garden.png` 48칸: 가림막 펴짐·걷힘(같은 배율)이 코드 그림 대신. 항아리 줄·문 덩굴·방울과 돌은 시트에만(그 조각에서) | `garden_ai.py` · `art::GARDEN_*` · `render/vines.rs draw_screen` |
| `garden_vine_v1.png` 덩굴 여덟 | `garden_vine.png` 24칸(길·벽 너비 16 = 지도 칸 하나): 씨앗·싹·깔개·벽·마른 덩굴이 코드 그림 대신(`vine_look` 한 곳). 덫 둘·심는 자리는 시트에만 | `garden_ai.py vine` · `art::GARDEN_VINE_*` · `render/vines.rs` |
| `garden_buried.png` | 일러스트 640×360 `Illust::GardenBuried`(`LOADED`에만 — G-1이 쓴다) | `illust.py`·`ai_illust.py` · `src/illust.rs` |
| `jay_concepts.png` | ①을 `sprites/ref/ref_jay_pick.png`로 잘랐다(336×336). 문서 3장에 토리 시트 둘(3×2씩)·캐릭터 시트·초상화 넷 | `docs/art/ch2-garden-prompts.md` 3 |

- 모든 원본은 `strip_logo.py`로 ✦를 한 번 지웠다(윗마을 넷은 메우기까지). 시트는 `check_rebuild.py`가 점 하나까지 재현한다(+ 정원 둘·윗마을 넷).
- 시험: `art::tests::big_sheet_bands_keep_their_silhouette_rows_apart` · `garden_cells_match_the_sheet`.

## 정한 것
- **덩굴의 모습은 자리 잡음(`up`)으로**: 길은 자리를 잡은 동안 깔개, 시드는 뒤 반은 마른 덩굴 — 아직 밟히지만 "곧 꺼진다"가 보인다
  (0415 "다 시들 때까지 밟힌다"를 그림으로 읽게). 자리를 잡기 전엔 씨앗, 자람 1/3부터 싹. 벽은 막는 동안만 서고, 시드는 동안 반 키까지
  가라앉는다(아직 막는다 — 키로 남은 시간이 읽힌다). 픽셀 그림을 섞어 바래게 하면 올리브빛이 되므로(KB `guides/pixel-art-without-an-artist.md`)
  칸을 바꾸지 투명도·물들이기로 하지 않았다.
- **가림막은 반을 넘으면 그 칸**: 접고 펴는 0.35초 동안 그늘이 옅어지고 짙어지는 것은 바닥(`draw_shade`)이 맡는다.
- **도랑은 코드 그대로 두고 덩굴 칸을 얹는다**: 깔개 그림이 3/4 시점이라 16×12 — 칸 하나를 다 덮지 않아, 위아래 칸 사이로 도랑이
  비쳐 엮은 다리처럼 읽힌다(화면에서 확인).
- **사마귀는 22px이 아니라 28px**: 프롬프트의 "약 22"로 줄이니 가는 다리·낫이 뭉쳐 머리가 검은 덩어리로 읽혔다. 정예라 포포(26)보다
  조금 큰 것이 맞다.
- **윗마을 넷은 걷지 않는다**: 받은 셋째 칸(손짓)을 말하기 칸 4·5로, 둘째 칸은 서기와 거의 같아 날숨은 서기를 1px 내쉰 칸으로. 칸 6·7은
  큰 시트 표의 칸 수를 맞추려고 서기로 채웠다(다치지 않는 이웃).
- **큰 시트 둘째 묶음**: 큰 시트 번호 `BIG_ONLY + 0..22`가 다 차서(마지막이 사마귀), 그 실루엣 줄 뒤에서 다시 센다(`BIG_MORE`). 번쩍임은
  여전히 `+ CRITTER_ROWS` — `row_base`가 묶음마다 나눈다. 옛 번호는 그대로.
- **토리 ①** — 까닭은 `ch2-garden-prompts.md` "고른 안"(32px로 줄여 풀·돌·흙 바탕에서 견줬다): 둥근 담황색 몸이 어느 바닥에서도
  떠오르고, 날개의 푸른 띠와 볏 뒤 깃이 같은 빛이라 표가 두 번 읽힌다. 깃이 주인의 것(장신구 "어치의 푸른 깃")으로 이어진다.
- **토리 시트는 3×2 두 장**: 몸짓 열둘(서기·숨·깡충·날아오름·날기·낮게 스치기 / 도토리 떨구기·줄 당기기·구름·다침·앉아 쉼·자리를
  부름)을 황새·다루처럼 둘째 장을 "같은 새·같은 블록"으로 받아 한 배율로 줄인다. 게임 칸 40(키 약 32).

## 다르게 한 것
- 표 4의 "정원의 것 넷" 가운데 **참나무(`garden_oak_v1.png`)와 작은 것 여덟(`garden_small_v1.png`)은 아직 시트로 옮기지 않았다**:
  참나무는 지도의 밑동(지금 8×4칸 벽 — 그림 줄기에 맞추면 나무가 화면만큼 커진다)을 싸움터와 함께 다시 정할 때, 작은 것은
  줍는 것·장신구를 만들 때 16칸(`quests_ai.py`·`charms_ai.py`)으로 — 수관의 작은 것과 같은 길.
  (작은 것 여덟은 0417에 `garden_small.png` 16칸으로 옮겼다 — 꼬리표·씨앗을 `trail`에 쓴다. 참나무는 0418에 `garden_oak.png`로 —
  원본 해상도대로 키 56, 밑동 벽을 그림에 맞춰 줄였다.)
- 민달팽이·사마귀는 그림만 — 싸움(규칙·배치)은 뜰과 씨앗 굴을 만들 때.

## 되돌릴 자리
- 받은 그림을 끄려면: 시트 파일(`garden.png`·`garden_vine.png`·`upper_*.png`)을 지우면 코드 그림·대역으로 돌아간다.
- 덩굴 칸을 고르는 문턱: `render/vines.rs vine_look`(0.5 · 0.34), 벽이 가라앉는 깊이 `draw_vine_wall`(0.5 + 0.5 × 자람).
- 크기: `garden_ai.py`의 무리 표(키), `mobs_ai.py`의 `body_h`, `neighbors_ai.py`의 `body_h`.

## 남은 것
- 토리 시트 넷(3-1~3-4)을 받으면 `mobs_ai.py` 40칸 + 초상화 칸. 일러스트 6 `garden_handover`는 캐릭터 시트를 받은 뒤.
- 항아리 줄·문 덩굴·방울과 돌·덫·심는 자리는 그 조각(`trail`·씨앗 굴·G-6)에서 붙인다.
