# 0417. 잊힌 정원 `trail` — 세 곳의 풀과 G-1

- 날짜: 2026-12-15
- 상태: 정했다(0331 — 놀이의 꼴·자리·수치는 Claude가 정하고 보고). 0415·0416 다음 조각, `regions.md` 4장 사건 `trail`·`script.md` G-1.

## 사장 말
- 정원 그림을 붙인 뒤 다음 조각(씨앗 셋 심는 길, G-1 장면)으로 이어 간다(세션 사이 전달, 2026-12-15).

## 만든 것
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 들어서기 | 수관을 다 풀고(`lift` 끝) 정원 돌담 어귀(담 서쪽)에 둘레를 볼 틈만큼 서면 `GardenArrive` → 앱이 `trail`을 시작하고 G-1 | `World::garden_tick` · `App::garden_arrive` |
| G-1 | 풀에 묻힌 정원의 일러스트에서 시작(내레이션 둘) → 포포·나일 → 카메라가 도토로(돌담 앞, 한참 말이 없다) → 꼬리표 꽂힌 심는 자리로 | `cutscene/garden.rs trail_open` |
| 세 곳의 풀 | 돌담 어귀에 풀 무더기 셋(북쪽 언덕 띠풀 · 서쪽 야영 자리 곁 물가 부들 · 남쪽 수관 덩굴 — 코드 그림), 한가운데 씨앗(줍는 것 표시 `draw_pickup_mark`). 닿으면 줍는다 | `vines::TRAIL_SEEDS`·`Sowing` · `World::sow_tick` |
| 심는 자리 | 돌담 틈 앞 파인 흙 셋에 꼬리표(위에서부터 잎 · 물결 · 풀 무늬 — 무더기와 거꾸로). 맞는 씨앗을 들고 있을 때만 말풍선 "심기"(`Interact::Plant`), 들고 있으면 꼬리표 위에 반짝임 | `vines::TRAIL_BEDS` · `World::bed_near`·`plant` |
| 무너진 돌담 틈 | 지도의 `g`(정원에서만)는 잠든 덩굴씨 — 돌무더기가 막는다. 셋 다 심으면 깨어 볕에서 `VINE_GROW` 뒤 길(씨앗 → 싹 → 깔개가 돌 위로). 다 서면 `Fact::Sown` = `trail` 끝 → G-1 끝 장면 | `vines::GAP_MARK`·`Vine::gap`·`asleep`·`wake_gap` · `cutscene/garden.rs sown` |
| 도토 | `trail` 하는 동안 돌담 앞 `K`에. 말을 걸면 든 씨앗이 있나로 두 줄(무더기를 봐 / 꼬리표를 봐) | `lore::STANDS` · `cutscene/garden.rs doto_chat` |
| 그림 | 작은 것 여덟을 16칸 `garden_small.png`로(꼬리표 셋 · 씨앗 셋 · 도토리 · 깃) — 꼬리표·씨앗만 쓴다 | `garden_ai.py small` · `art::GARDEN_SMALL_*`·`draw_garden_small` · `render/vines.rs draw_trail` |
| 다시 지을 때 | `trail`이 끝난 기록이면 다 심은 채 · 돌담 틈은 다 자란 길로(`apply_facts` → `sync_sowing`) | `World::sync_sowing` |

- 개발 줄: "M7 잊힌 정원: 세 곳의 풀(G-1)"(수관을 다 푼 기록, 숲 속 길 어귀 `1`). "볕 드는 뜰" 줄은 `trail`까지 끝난 기록으로 바꿨다(담 안에서 시작하니까).
- 시험: `vines::tests::the_wall_gap_sleeps_until_all_three_seeds_are_planted` · `world::vines::tests::three_seeds_planted_open_the_wall_and_end_the_trail` · `cutscene::garden::tests::g1_opens_on_the_buried_garden_and_doto_speaks` · `art::tests::garden_cells_match_the_sheet`(작은 것까지).

## 정한 것
- **맞추기는 꼬리표의 무늬로**: 명세의 "맞는 씨앗을 심는다"를 고르는 창 없이 — 씨앗은 셋 다 들 수 있고, 꼬리표 자리에서는 그 자리의 씨앗을 들고
  있을 때만 심기가 뜬다. 무더기는 위에서부터 띠풀 · 부들 · 덩굴, 꼬리표 자리는 덩굴 · 부들 · 띠풀(거꾸로)이라 무늬를 읽어야 어디에 무엇을
  들고 갈지 안다. 틀리게 심는 길은 두지 않았다 — 도토의 "아무거나 묻으면 안 나와"가 벌이 되지 않게(정원의 놀이는 읽기, 0415).
- **끝은 "돌담 안"이 아니라 "길이 섰을 때"**: 명세의 끝 "돌담 안"은 길이 서면 누구든 걸어 들어가니 같은 뜻 — 장면을 길이 선 순간에 둬
  자라는 4초를 보고 나서 말이 나온다. G-1 끝의 한마디 셋(도토 · 포포 · 도토 "여러 곳의 씨앗이 모이던 데")은 대본에 더했다.
- **들고 다니는 씨앗은 기록에 남기지 않는다**: 짧은 일이라 나갔다 오면 다시 줍는다. 끝나면(`trail` 끝) 다시 지을 때 다 심은 채.
- **돌담 틈은 덩굴 규칙을 그대로**: 잠든 길 덩굴씨(`asleep`) — 깨면 0415의 이력(다 자라면 서고 다 시들면 눕는다)대로. 그늘이 들지 않는 자리라
  한 번 서면 늘 길이다.
- **도토는 동행이 아니라 돌담 앞 사람**: 명세의 도토 동행·함께 치기 "쪼개 치기"는 뜰 셋(`yards`)부터 — G-1에서 도토는 흙을 알아보는 이다.

## 다르게 한 것
- 무더기의 풀은 코드 그림(풀 그림이 없다 — 가는 잎 · 이삭 · 기는 잎 몇 점). 돌무더기도 코드 그림(돌담 타일을 지을 때 함께).
- `regions.md`의 "세 곳의 풀이 돋은 자리를 따라간다"는 무더기 셋을 찾는 것으로 줄였다(포포가 앞서 가는 볼거리에 씨앗·꼬리표 자리를 더했다).

## 되돌릴 자리
- 자리: `vines::TRAIL_SEEDS`·`TRAIL_BEDS`(차례 = `Sprig`). 줍는 둘레 `tuning::SOW_PICK_R`.
- 들어서는 때: `World::garden_tick`(담 서쪽 · `CANOPY_ARRIVE_WAIT`).
- 틀리게 심기를 더하려면 `Sowing::plant`가 아무 든 씨앗이나 받게 하고 맞는지는 꼬리표로 가른다.

## 남은 것
- 뜰 셋(`yards` — 씨앗 굴 · 도랑 · 볕 드는 뜰을 아무 차례로, 도토 동행 · 쪼개 치기), 민달팽이 · 덩굴 덫 · 사마귀, 어치 토리.
