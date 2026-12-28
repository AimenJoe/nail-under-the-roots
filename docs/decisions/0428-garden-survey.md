# 0428. 잊힌 정원의 고르는 일 ② — 생태 조사: 뒤섞여 자란 풀 일곱

- 날짜: 2026-12-15
- 상태: 정했다(0331). 0427(어치의 씨앗) 다음 조각. `regions.md` 잊힌 정원 "고르는 일" 줄:
  "생태 조사 | 뒤섞여 자란 풀 일곱 — 어느 곳의 것인지 맞춘다 | 수첩 쪽".
  고르는 일의 틀은 언덕(0354)과 같다 — 사건 표 밖, 진행은 기록에서 계산, 월드는 일어난 일만 알린다.
  남은 고르는 일: 숨은 길 `garden-water.drain`.

## 무엇
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 포기 일곱 | 돌담 어귀 잔디(들어오는 틈 오른쪽 위, 꼬리표 자리 셋의 서쪽)에 엉킨 포기 일곱 `n`. 언덕 띠풀 셋·물가 부들 둘·수관 덩굴 둘(`SURVEY_KINDS`, 지도 차례) | `errands::SURVEY_MARK`·`SURVEY_KINDS` · `wild.rs GARDEN_ROWS` 14~19줄 |
| 말 꺼내기 | `handover` 끝 뒤, 포기 하나에 `SURVEY_NOTICE_R`(24px) 안으로 처음 다가가면 한 번 `AdvEvent::SurveyOpen` → 장면: "띠풀이며 부들이며 덩굴이…" · 포포 "세 곳 것이 한데 엉켰어. 언덕이랑 물가랑 수관." · "하나씩 꺾어서 맞는 꼬리표 자리에 꽂아 보자." (기록 `c2.errand.garden.survey`) | `World::survey_tick` · `App::errand_found` · `cutscene/garden.rs survey_open` |
| 꺾기 | 말을 꺼낸 뒤, 빈손으로 아직 안 가른 포기 곁(`INTERACT_RADIUS`)에서 버튼 "꺾기" → 머리 위에 든다(밝은 깔개 위의 그 풀) | `Interact::Pluck` → `World::pluck` · `survey_hold` · `render/vines.rs draw_held_cutting` |
| 꽂기 | 든 채로 `trail`의 꼬리표 자리 셋(잎·물결·풀 무늬 — 0417 그대로) 곁에서 버튼 "심기" → 그 풀이 온 곳의 무늬면 꼬리표 오른쪽에 꽂히고(기록 비트 `c2.find.garden.survey`), 다른 무늬면 포포 "꼬리표 무늬랑 잎 생김새가 달라. 다른 자리 아닐까?" — 든 채로 | `Interact::Graft` → `App::graft` → `World::graft` · `errands::sort_plant` · `cutscene/garden.rs survey_wrong` |
| 다 가름 | 일곱이 다 차면 포포 "일곱 다 제자리야! 언덕 풀이 제일 많았네." · "포포가 수첩에 풀 그림을 세 칸으로 나눠 그린다." → 마을 수첩 "섞여 자란 풀" | `cutscene/garden.rs survey_done` · `village_notes::Spot::Survey` |
| 글 | 아홉 줄(장면 여섯·수첩 둘·버튼 "꺾기" `ia_pluck`), 열한 언어. 토리·포포의 성별은 쓰지 않았다. 일본어 폰트에 "摘" 한 자가 늘었다(간체 Cubic 빌림은 그대로 4) | `i18n` `survey_*`·`vn_survey*`·`ia_pluck` |

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| "맞춘다"의 손 | 고르기 창 없이 몸으로 — 꺾어 들고 걸어가 꼬리표 자리에 꽂는다 | 야영 자리(0356)·세 곳의 풀(0417)처럼 메뉴 대신 그 자리의 물건으로. 꼬리표 셋은 0417에서 이미 "세 곳의 풀"을 뜻한다 — 같은 무늬를 다시 읽게 된다 | `World::pluck`·`graft` |
| 꺾는 손 | 버튼("꺾기"). 처음엔 닿으면 줍기(`SOW_PICK_R` 11px)였다 | 실제 걷기로 찍어 보니 포기 사이를 지나며 스치기만 하고 안 집혔다 — 일곱이 다닥다닥 붙어 있어 "어느 것을" 고르는지도 버튼이 낫다. 말풍선이 어느 포기가 잡혔는지 알려 준다 | `adventure::interactable`의 `pluck_near` |
| 틀렸을 때 | 포포의 한 줄 + 든 채로(벌 없음) | 생태 조사는 맞혀 보는 놀이다 — 0417의 씨앗은 틀리면 아예 안 심겼지만, 여기는 틀린 시도에 대답이 있어야 "생김새를 다시 본다"가 된다 | `App::graft` |
| 언제 | `handover` 끝 뒤. 어치의 씨앗(0427)·`stone`과 차례를 묶지 않는다 | 고르는 일은 본편을 막지도 기다리지도 않는다(0354). 꼬리표 자리를 쓰므로 `trail`이 끝난 뒤여야 하고, 싸움(`jay`) 동안엔 열지 않는다 | `World::survey_now` |
| 몇 개씩 | 띠풀 셋·부들 둘·덩굴 둘 | 일곱을 세 곳에 — 언덕 것이 많은 까닭은 끝 한마디("언덕 풀이 제일 많았네")로. 정원에 언덕 풀씨가 흘러온 복선(언덕 생태 조사 "정원에서 쓸 언덕 풀씨의 복선")과 이어진다 | `SURVEY_KINDS` |
| 그림 | 엉킨 포기는 파인 흙 둔덕 + 짙은 외곽선을 두른 풀 넷, 든 포기는 밝은 깔개 한 장 위에, 꽂힌 포기는 꼬리표 오른쪽에 6px 간격 — 모두 불투명 코드 그림 | 처음 그림(풀만)은 풀밭과 명도가 같아 묻혔다 — KB `guides/pixel-art-without-an-artist.md` "눈에 띄어야 하는 물체"(밝은 것 + 짙은 외곽선, 자리 둘레를 짙게). 4px 간격은 부들 이삭이 붙어 한 덩어리로 보였다 | `render/vines.rs draw_tangle`·`draw_held_cutting`·`draw_survey` |
| 글자 | 포기 글자 `n`은 정원 지도에서만 읽는다(씨앗 굴의 꼬리표와 같은 글자, 지역이 다르다) | 들판 지도 글자는 거의 다 쓰였다(0427과 같은 까닭) | `errands::SURVEY_MARK` |

## 다르게 한 것(문서와)
- 명세의 "어느 곳의 것인지 맞춘다"를 고르는 창이 아니라 꼬리표 자리에 꽂는 몸의 일로 했다(위 "맞춘다의 손").
- 0417의 씨앗 심기는 틀린 자리를 받지 않았지만 여기는 틀린 시도를 받고 포포가 대답한다.

## 확인
- 개발 "2장 시험" → **"M7 잊힌 정원: 생태 조사"**(`handover` 끝 기록 — 오른쪽 위 포기 곁에 서면 말 꺼내기, 꺾기·틀린 꼬리표·맞는 꼬리표),
  **"…(여섯 갈랐음)"**(띠풀 하나만 남은 기록 — 맨 아래 풀 무늬에 꽂으면 끝 장면·수첩).
- 시험: `errands::tests::the_survey_sorts_seven_plants_from_three_places`(비트·끝·범위 밖),
  `world::tests::the_survey_takes_a_plant_and_only_its_own_tag_keeps_it`(건네받기 전엔 없음·일곱·말은 한 번·말 전엔 못 꺾음·닿기만으론 안 꺾임·든 동안 또 못 꺾음·틀린 꼬리표는 든 채로·맞으면 빈손·다 가르면 끝).
- 스크린숏으로 말 꺼내기 장면(글 넘침 없음)·엉킨 포기 일곱·든 포기(머리 위)·틀린 꼬리표의 한마디·꽂힌 포기(꼬리표 곁, 서로 안 겹침)·끝 장면 둘을 봤다.

## 되돌리려면
`errands::SURVEY_*`·`survey_bits`·`sort_plant`, `lore::Lore::survey_asked`·`survey`, `AdvEvent::SurveyOpen`, `Interact::Pluck`·`Graft`, `World::survey_hold`·`survey_*`·`pluck*`·`graft*`,
`App::graft`, 장면 셋, `render/vines.rs`의 조사 그림 넷, 수첩 `Spot::Survey`, 지도 `n` 일곱 칸, 글 아홉 줄, 튜닝 `SURVEY_NOTICE_R`, 개발 줄 둘. 기록 키는 남아도 읽지 않는다.
