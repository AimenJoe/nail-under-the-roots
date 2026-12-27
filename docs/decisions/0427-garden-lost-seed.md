# 0427. 잊힌 정원의 고르는 일 ① — 어치의 씨앗

- 날짜: 2026-12-15
- 상태: 정했다(0331). 0426(돌아온 길머리 G-7) 다음 조각. `regions.md` 잊힌 정원 "고르는 일" 주민의 부탁 줄:
  "어치: 딱 하나 자리가 기억나지 않는 씨앗이 있다(처음이다) — 찾아 주면 어치가 그냥 둔다. '…하나쯤은.' | 수첩 쪽. 어치의 한마디가 달라진다".
  고르는 일의 틀은 언덕(0354)과 같다 — 사건 표 밖, 진행은 기록에서 계산, 월드는 일어난 일만 알린다.
  남은 고르는 일: 생태 조사(뒤섞여 자란 풀 일곱)·숨은 길 `garden-water.drain`.

## 무엇
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 단계 | 0 아직 · 1 토리가 말했다 · 2 싹을 찾았다 · 3 토리에게 알렸다. 키 `c2.errand.garden.seed`·`c2.find.garden.seed`·`c2.errand.garden.seed.left` | `errands::lost_stage` → `lore::Lore::lost` |
| 부탁 | 건네받은 자리(`handover`) 뒤 정원의 토리에게 처음 말을 걸면 `Meet::ToriSeed` — 줄을 세다 한 자리에서 멈춘 토리: "……하나. 자리가 안 떠올라." · 포포 "자리를 다 외우잖아" · "처음이야, 이런 건. 담 밑이었어. 모퉁이." · 포포 "같이 찾아볼게" | `lore::meet`·`record_meet` · `cutscene/garden.rs tori_seed` |
| 싹 | 담 안 잔디 북서쪽 안 모퉁이(서쪽 담·북쪽 담이 만나는 칸) `J`. 토리가 말한 뒤에만 보인다 — 찾기 전엔 떡잎 + 반짝, 그 뒤엔 떡잎만 남는다. 닿으면(12px) 한 번 `AdvEvent::LostSeed` → 포포 "줄 밖에 혼자. 토리가 말한 게 이거야" | `errands::LOST_MARK` · `World::errand_tick` · `render/wild.rs draw_errands` · `cutscene/garden.rs seed_found` |
| 알림 | 찾은 뒤 토리에게 말을 걸면 다시 `Meet::ToriSeed` — 포포 "줄로 옮겨 심을까?" → 고개를 기울이고 한참 → 토리 "…하나쯤은." → 다시 줄을 센다, 그 자리는 건너뛰고 | `cutscene/garden.rs tori_seed` |
| 바뀐 한마디 | 그 뒤 토리의 한마디 둘째 줄이 "모퉁이 그건 안 세. …안 세도 자라더라."로(첫 줄 "셋째 줄 일곱째…"는 그대로) | `cutscene/garden.rs tori_chat` |
| 수첩 | 마을 수첩 "줄 밖의 싹" 한 쪽(그림은 떡잎) | `village_notes::Spot::LostSeed` |
| 글 | 열세 줄, 열한 언어. 토리는 성별을 정하지 않으므로 러시아어·폴란드어에서 토리·포포의 과거형을 피했다("Нашлось"·"Znalazło się" 등). 간체는 Cubic 글자 수 그대로(4) | `i18n` `tori_seed*`·`seed_found_1`·`tori_chat2`·`vn_lost_seed*` |

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 언제 | `handover` 끝 뒤(토리가 가지 위에서 줄을 세는 동안). `stone`(G-6)과 차례를 묶지 않는다 | 고르는 일은 본편을 막지도 기다리지도 않는다(0354). 토리가 자리를 부르고 난 바로 뒤라 "하나가 빈다"가 이어진다 | `lore::meet`의 정원 갈래 |
| 어디 | 잔디 북서쪽 안 모퉁이 — 들어오는 돌담 틈(서쪽)에서 위로 일곱 칸, 다른 일로는 잘 안 가는 구석 | "돌아가야 보인다"(`maps.md`). "담 밑 · 모퉁이"라는 말로 찾아갈 만하고, 반짝임이 화면 하나 안에서 보인다 | `wild.rs` `GARDEN_ROWS` 13줄 |
| 찾는 손 | 걸어서 닿으면 된다(버튼 없이) — 방울(0354)과 같은 손 | 이미 걸어간 것이 일이다. 줍지 않는다(어치가 그냥 두는 싹이니) | `World::errand_tick` |
| 그냥 두기 | 포포가 "옮겨 심을까?"라고 묻고 토리가 "…하나쯤은." — 옮기지도 적지도 않는다 | 명세 "찾아 주면 어치가 그냥 둔다"와 `regions.md` "하지 않는 것"(어치에게 "잊어라"고 하지 않는다 — 토리가 스스로 하나를 둔다). G-7 도토의 "잊어도 되는 것도 있고"의 작은 짝 | `tori_seed_5`·`_6`·`_n3` |
| 글자 | 싹 글자 `J`는 정원 지도에서만 읽는다(씨앗 굴의 항아리 줄과 같은 글자, 지역이 다르다 — 들판 지도 글자는 이미 거의 다 쓰였다) | `errand_tick`·`draw_errands`가 지역 `GARDEN`을 먼저 본다 | `errands::LOST_MARK` |
| 그림 | 떡잎은 언덕 씨앗의 그림(`draw_sprout` 1단계) 그대로 | 같은 들판의 "낯선 씨앗" 말투. 새 그림은 정원 그림을 받을 때 | `render/wild.rs` |

## 다르게 한 것(문서와)
- 명세에 없는 포포의 "줄로 옮겨 심을까?"를 넣었다 — 토리의 "…하나쯤은."이 무엇에 대한 대답인지 보이게.

## 확인
- 개발 "2장 시험" → **"M7 잊힌 정원: 어치의 씨앗"**(`handover` 끝 기록, 참나무 밑 토리 곁에 선다 — 말을 걸면 부탁), **"…(찾은 뒤)"**(싹을 찾은 기록 — 말을 걸면 알림 장면, 그 뒤 바뀐 한마디).
- 시험: `errands::tests::the_lost_seed_goes_from_tori_to_the_corner_and_back`(단계·지도에 싹 하나), `lore::tests::the_handover_follows_the_jay_and_ends_on_a_word`(부탁 → 한마디 → 알림 → 한마디),
  `world::tests::the_lost_seed_tells_once_after_tori_asks`(부탁 전엔 없음·한 번·찾은 뒤엔 그만, 싹은 바닥).
- 스크린숏으로 부탁 장면·반짝이는 싹·포포의 한마디·알림 장면·바뀐 한마디를 봤다.

## 되돌리려면
`errands::LOST_*`·`lost_stage`, `lore::Lore::lost`·`Meet::ToriSeed`, `AdvEvent::LostSeed`, `World::errand_tick`의 정원 갈래, `draw_errands`의 정원 갈래, 장면 둘, `tori_chat`의 셋째 줄,
수첩 `Spot::LostSeed`, 지도 `J` 한 칸, 글 열세 줄. 기록 키는 남아도 읽지 않는다.
