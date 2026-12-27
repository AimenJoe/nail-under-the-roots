# 0448. 물가 숲의 고르는 일 ① — 수달 아이의 조개 목걸이

- 날짜: 2026-12-17
- 상태: 정했다(0331). 0447(선반의 작은 것) 다음 조각. `regions.md` 물가 숲 "고르는 일" 주민의 부탁 줄:
  "수달 아이의 떠내려간 조개 목걸이 — 물이 빠진 못 바닥에서 | 마을 선물 자리에 조개 하나 더".
  틀은 언덕(0354)·정원(0427)과 같다 — 사건 표 밖, 진행은 기록에서 계산, 월드는 일어난 일만 알린다.
  남은 물가 숲 고르는 일: 생태 조사(숨은 못의 물고기 떼)·숨은 싸움(바위 밑 굴)·숨은 길 `hill-water.burrow`.

## 무엇
| 무엇 | 어떻게 | 코드 |
|---|---|---|
| 단계 | 0 아직 · 1 아이가 말했다 · 2 목걸이를 찾았다 · 3 아이에게 돌려줬다. 키 `c2.errand.water.shell`·`c2.find.water.shell`·`c2.errand.water.shell.back` | `errands::shell_stage` → `lore::Lore::shell` |
| 아이 | 아랫마을 북쪽 집 앞의 수달 아이 `A`(`lore::OTTER_KID_MARK`) — 다루가 풀린 뒤(`beaver` 끝)부터 선다 | `lore::STANDS` `Folk::OtterKid` · `render/canopy.rs draw_otter_kid_at`(나무 사람 아이 틀의 코드 대역) |
| 부탁 | 처음 말을 걸면 `Meet::OtterKid` — 못 쪽을 돌아보는 아이 · 아이 "목걸이를 못에 빠뜨렸어. 조개 목걸이. 엄청 깊은 데였어." · 포포 "물문이 열려서 못가가 말랐잖아. 지금이면 보일지도 몰라." · 아이 "정말? 서쪽 끝이야! 깊은 물 바로 앞, 구석!" · 포포 "찾아올게." 그동안 다시 말을 걸면 "서쪽 끝 구석이야…" | `lore::meet`·`record_meet` · `cutscene/water.rs otter_kid` |
| 목걸이 | 둑 지도의 마당 서쪽, 물문이 연 뒤 빠지는 못 가장자리(`Lodge::ebb`의 첫 묶음 북서쪽 칸, 깊은 물 바로 곁). 아이가 말한 뒤에만, 그 칸이 마른 뒤에만 보인다 — 끈 고리와 조개 셋 + 반짝. 닿으면(12px) 한 번 `AdvEvent::ShellFound` → 포포 "조개 목걸이. 마른 바닥에 그대로 있었어. 가져다주자." | `wild::Lodge::shell_spot` · `World::shell_spot`·`errand_tick` · `render/wild.rs draw_shell_necklace` · `cutscene/water.rs shell_found` |
| 돌려주기 | 찾은 뒤 아이에게 말을 걸면 다시 `Meet::OtterKid` — 포포 "이거 맞지?" → 두 손으로 받고 조개 하나를 빼서 내민다 → 아이 "하나 줄게. 길머리 선반에 둬. 미루가 둔 조개 옆에. 하나면 심심하잖아." | `cutscene/water.rs otter_kid` |
| 보상 | 길머리 선반 앞의 작은 것 `Small::Shell`(물가 숲 줄의 첫째 — 끝낸 고르는 일 가운데 표에서 앞의 것 하나, 0447). 코드 그림 대역(6×6 조개) | `lore::smalls_on_shelf` · `render/wild.rs draw_shelf_small` |
| 그 뒤 | 아이의 한마디 "이제 깊은 데는 안 가. …얕은 데는 가." | `cutscene/water.rs otter_kid` |
| 글 | 열넷 줄(이름 하나 + 장면 열셋), 열한 언어. 아이는 성별을 정하지 않으므로 러시아어·폴란드어에서 과거형을 피했다(이름도 중성 "Выдрёнок"·"Wydrzątko"). 간체는 Cubic 글자 수 그대로(4) | `i18n` `name_otter_kid`·`otter_kid_*`·`shell_found_1` |

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 언제 | `beaver` 끝 뒤(물문이 못 가장자리를 빼는 때) | "물이 빠진 못 바닥에서" — 바닥이 드러나는 것은 W-7 물문 뒤뿐. 고르는 일은 본편을 막지도 기다리지도 않는다(0354) | `lore::STANDS`의 `here` |
| 아이 자리 | 아랫마을 북쪽 집 앞 — 마을에 돌아올 때 지나는 길가 | 아이는 마을에 산다. 목걸이(둑)와 떨어져 있어 "찾아갔다 돌아오는" 걸음이 생긴다 | `wild.rs` `WATER_ROWS` 10줄 |
| 목걸이 자리 | 빠진 못의 북서쪽 모퉁이, 깊은 물 바로 곁 — 지도 글자가 아니라 코드로 잰다 | 아이가 "엄청 깊은 데"라 했으니 깊은 물 가장자리. 빠지는 묶음 안에 글자를 박으면 묶음에 구멍이 나서 수위 그림·막음이 갈라진다 | `Lodge::shell_spot` |
| 찾는 손 | 걸어서 닿으면 된다(버튼 없이) — 방울(0354)·싹(0427)과 같은 손 | 걸어간 것이 일이다 | `World::errand_tick` |
| 보상 | 선반의 조개(명세 "선물 자리에 조개 하나 더"). 수첩 쪽은 두지 않는다 | 명세의 보상이 선반이다. 0447에서 지역마다 선반 줄을 두었고 물가 숲 줄이 비어 있었다 | `smalls_on_shelf`의 물가 숲 줄 |
| 아이 | 이름 없이 "수달 아이", 초상화는 색 네모, 몸은 코드 대역 | 명세가 이름을 주지 않았다(이름은 지역마다 둘까지, `regions.md`). 그림은 받을 때 | `Speaker::OtterKid` · `draw_otter_kid_at` |

## 다르게 한 것(문서와)
- 아이가 자리를 짚는 말("서쪽 끝·깊은 물 바로 앞·구석")과 "미루가 둔 조개 옆에"를 넣었다 — 찾아갈 단서를 주고, 선반에 이미 있는 수달의 조개(길머리 선물)와 이어지게.
- `regions.md` "등불을 받는 이"의 미루 줄("주민의 부탁(수달 아이의 목걸이) 뒤 · 나루에 야영 자리 하나 더")은 등불(0311 G3) 자체가 아직 없어 만들지 않았다. 등불을 만들 때 `errands::shell_stage(p) >= 3`을 열리는 때로 쓴다.

## 확인
- 개발 "2장 시험" → **"M5 물가 숲: 수달 아이의 목걸이"**(`beaver` 끝 기록, 아랫마을 — 아이에게 말을 걸면 부탁), **"…(못가)"**(부탁 뒤 둑 마당 서쪽 — 왼쪽 위로 걸어가면 목걸이), **"…(주운 뒤)"**(돌려주는 장면, 그 뒤 한마디). 개발 "M8 맺음: 선반의 작은 것(E-2c)"에 조개가 더해져 셋.
- 시험: `errands::tests::the_shell_necklace_goes_from_the_kid_to_the_pond_and_back`(단계·목걸이 칸이 빠지는 묶음 안), `lore::tests::the_otter_kid_asks_after_the_gate_and_gives_a_shell_back`(부탁 → 기다림 → 돌려주기 → 한마디·선반),
  `world::tests::the_shell_necklace_tells_once_after_the_kid_asks`(물문 뒤 마른 칸·부탁 전엔 없음·한 번·찾은 뒤엔 그만).
- 스크린숏으로 아이와 부탁 장면, 마른 바닥의 목걸이, 포포의 한마디를 봤다.

## 되돌리려면
`errands::SHELL_*`·`shell_stage`, `Lodge::shell_spot`, `lore::Folk::OtterKid`·`OTTER_KID_MARK`·STANDS 한 줄·`Meet::OtterKid`·`Small::Shell`·`Lore::shell`, `AdvEvent::ShellFound`, `World::shell_spot`·`errand_tick`의 둑 갈래,
`draw_errands`의 둑 갈래·`draw_shell_necklace`, 장면 둘, `Speaker::OtterKid`, 지도 `A` 한 칸, 글 열넷 줄. 기록 키는 남아도 읽지 않는다.
