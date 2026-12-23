# 0433. 바람 너머 — `caught`(B-2 줄에 걸린 것들)와 새끼 거미

- 날짜: 2026-12-16
- 상태: 정했다(0331). M8의 셋째 조각. `script.md` B-2 · `regions.md` 사건 표 `caught`("지키기 — 버팀 4, 새끼 거미 떼") · `maps.md` "바람 너머 ①"을 따른다.

## 만든 것
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 지킬 것 자리 | 오르막 가운데 띠 서쪽, 둘째 줄을 서쪽으로 건너 닿는 바위의 `4`(22,16). 지도 글자 `4`는 땅 위 지키기와 같다 | `wild::CLIMB_ROWS` · `world/wild.rs guard_of` → `Guard::caught` |
| 사건 `caught` | `offmap` 뒤. 고치 곁 `BEYOND_CAUGHT_R` 56px 안에 처음 서면 `AdvEvent::BeyondCaught` → 시작·B-2. 지키기가 끝나면(버텼든 털렸든 — 땅 위 지키기와 같다) `Fact::GuardEnded` = 끝 → B-2 뒤 장면 | `world/beyond.rs beyond_tick` · `app/outing.rs beyond_caught`·`venture_fact` · `lore::guard_open`·`guard_gone` |
| 지키기 | 버팀 4, 42초를 다 버텨야 끝난다(`whole` — 배·바구니와 같은 "푸는 동안" 지키기). 14초마다 고치 하나가 풀려 밑에 앉는다(`Guard::freed`) — 끝나면 셋 다 | `wild::Guard::caught`·`freed` · `tuning::CAUGHT_*` |
| 새끼 거미 | `Kind::Spiderling` — 체력 1, 개미와 같은 돌진(예고 0.3초), 조금 빠르고(58) 작다. 물결 4·5·6마리(털기 2·2·3), 위에서 떨어져 들어온다(`Entry::Drop` — "줄을 타고 내려온다"). 고치에 닿은 털기는 다시 감는다(버팀 −1) | `species::SPIDERLING` · `world/wild.rs guard_tick` |
| 그림(대역) | 말뚝 둘 사이 꼰 줄에 매달린 고치 셋 — 위아래가 가는 실패 꼴·비스듬한 감개 띠·빼꼼 나온 얼굴(여행자마다 털빛), 다시 감길수록 줄에 엉킨 가닥, 막 감긴 동안 떨린다. 풀리면 고치 밑에 둥근 몸·머리·귀(고슴도치는 가시)의 여행자가 앉는다. 다 끝난 뒤에도 그 자리에 셋이 앉아 있다(`gather`가 데려갈 때까지). 새끼 거미 몸은 작은 거미 시트 | `render/ridge.rs draw_cocoons`·`draw_travelers_rest`·`traveler_fur` |
| 그림(2026-12-23 받음) | 새끼 거미는 시트 `spiderling.png`(`mobs_ai.py` — 몸 8px: 더 작게는 다리가 뭉개진다, 내려오는 동안은 실에 매달린 아홉째 칸 + 위로 이어진 실 한 가닥). 여행자 셋은 `beyond.png`(`beyond_ai.py`, 원본 `travelers_v1.png` 3×3) — 걸린 동안은 고치 대신 줄에 감겨 매달린 몸, 풀리면 앉은 몸, 짐을 돌려받으면(0470) 선 몸. 풀린 뒤의 셋은 정렬 그리기(`Drawable::Traveler` — 키 18px라 뒤로 지나는 몸을 가려야 한다), 자리는 `TRAVELER_SEATS`(몸이 넓어 간격 15 → 19). 고치·둥근 몸 코드 그림은 시트가 없을 때의 대역으로 남긴다 | `tools/art/beyond_ai.py` · `art::traveler_cell`·`BEYOND_SIZE` · `render/ridge.rs draw_cocoons`·`draw_traveler` · `render/sorted.rs` |
| 장면 | B-2: 카메라가 고치로 → 여행자·나일·여행자 → "나일이 줄을 풀기 시작한다…" → 포포 "푸는 동안만 버텨!" → 돌아온다. 끝: 카메라가 고치로 → "셋이 다 풀려났다." → 대본 그대로 셋 | `cutscene/beyond.rs caught`·`freed` |
| 화자 | `Speaker::Traveler(k)`(0 겨울잠쥐·1 고슴도치·2 밭쥐) — 이름 "걸려 있던 여행자", 초상화 전엔 털빛 네모 | `cutscene.rs` |

- 글 12키 열한 언어(`mob_spiderling`·`name_traveler`·`caught1_*`·`caught2_*`). 러시아어·폴란드어는 여행자의 말에 성별 과거형을 피했다.
- 시험: `world::tests::the_cocoons_open_caught_and_spiderlings_come_down`(동쪽 끝에선 안 열림 · 고치 곁에서 한 번 · 사건 전엔 지키기 안 함 · 시작하면 새끼 거미만, 허공 위엔 안 솟는다 · 끝난 기록이면 고치가 없다) · `wild::tests::caught_frees_one_traveler_per_third`.
- 개발 "M8 바람 너머: 줄에 걸린 것들" — `offmap`을 끝낸 기록으로 고치 곁 `7`에서(곧 B-2).

## 정한 것
- **버티는 지키기(`whole`)**: 대본이 "푸는 동안만 버텨"이다 — 거미를 다 잡아서 끝나면 푸는 일이 없어진다. 배·바구니처럼 시간을 다 가야 끝난다.
- **하나씩 풀린다**: 42초를 셋으로 나눠 고치가 하나씩 열린다. 버티는 동안 무엇이 나아지는지 눈에 보여야 끝까지 버틴다(지키기 진행 칸은 그대로 있다).
- **털려도 진행된다**: 땅 위 지키기와 같은 규칙(0347 — 다시 하기 없음). 털리면 장면은 같고 "셋이 다 풀려났다" — 나일이 끝까지 푼 것.
- **물결 수**: 처음엔 6·6·8(털기 3·3·4)로 짰다가 언덕 지키기(개미 4·3·4, 털기 2·1·2, 모모 동행)를 견주어 4·5·6(털기 2·2·3)으로 — 여기엔 동행이 없다. 새끼 거미의 돌진은 개미와 같은 수치라 읽힘은 이미 판정을 받은 것.
- **장면 여는 거리 56px**: 지키기 시작 거리(64px)보다 안쪽이라 장면이 끝나면 그 자리에서 바로 지키기.

## 다르게 한 것
- **대본에 없는 한 줄**: 끝 장면 첫머리의 해설 "셋이 다 풀려났다." — 대본의 "(셋을 다 풀고.)"를 글로.
- **풀린 뒤 앉아 있는 셋**: 대본엔 없다. 사라지면 방금 구한 이들이 어디 갔는지 묻게 되어서 — 다음 조각 `gather`가 데려간다.
- **새 안내는 없다**: 언덕 지키기의 안내 `herd`(지킬 것·털기)가 그대로 맞는다.

## 되돌릴 자리
- 수치: `tuning::BEYOND_CAUGHT_R`·`CAUGHT_STURDY`·`CAUGHT_TIME`·`CAUGHT_WAVES`, 새끼 거미 `species::SPIDERLING`.
- 자리: `wild::CLIMB_ROWS`의 `4`(고치)·`7`(개발 시작).
- 그림: `render/ridge.rs` — 그림 원본(`spiderling_v1.png`·`travelers_v1.png`, `docs/art/ch2-beyond-prompts.md` 1·4)이 오면 시트 칸으로 바꾼다.
- 장면 글: `i18n` `caught1_*`·`caught2_*`.
