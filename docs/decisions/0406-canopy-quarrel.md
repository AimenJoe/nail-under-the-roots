# 0406. 수관 마을 C-2 `quarrel` — 다투는 마을

- 날짜: 2026-12-14
- 상태: 정했다(0331 — Claude가 명세·시험·스크린숏으로 정하고 보고한다). 2장 → `release/v1.1`.
- 번호: 처음엔 0405로 쓰려 했으나 같은 날 `release/v1.0`의 PR #52(이웃의 부탁 여럿)가 0405를 써서 0406.

## 사장 말
> 지금은, 챕터2 나머지 항목들 개발하자.

명세는 `docs/chapter-2/regions.md` 수관 마을 사건 표의 `quarrel`, 대사는 `docs/chapter-2/script.md` C-2.

## 만든 것
| 무엇 | 어떻게 | 어디 |
|---|---|---|
| 사건 | `quarrel` — 자리 수관 마을, `fall` 뒤, 끝은 `Fact::NestSeen`(둥지를 본다). 사건 표 열넷째 줄 | `ventures.rs` |
| 시작 | `fall`이 끝난 뒤 가지 층에 `CANOPY_ARRIVE_WAIT` 넘게 서 있고 광장(지도 글자 `P` 자리) `PLAZA_NEAR` 64px 안에 들면 한 번 `AdvEvent::CanopyPlaza` → 앱 `canopy_plaza`가 `quarrel`을 시작·적고 C-2를 튼다 | `world/canopy.rs plaza_tick`·`World::plaza_told` · `app/outing.rs` |
| 광장 사람들 | 지도 글자: 하미 `Z`(`fall` 뒤엔 밑동 `A`에서 여기로) · 윗마을 넷 `L` 고치자 쪽 · `O` 끊자 쪽 · `Q` 새 길 쪽 · `J` 윗마을 아이 · 모모 `C` · 수수 `W`(`quarrel` 끝난 뒤부터 서 있다) | `lore::STANDS`(`Folk::Upper(k)`·`Folk::Susu`) · `wild.rs BOUGHS_ROWS` |
| C-2 장면 | 끊자 쪽으로 카메라 → 세 쪽·아이의 말 → 멈춤 → 모모 → 줄기 쪽으로 카메라, `Cue::BarkBurst`(나무 부스러기·쿵) 뒤 수수가 나타난다(`Step::Show`) → 수수·하미 → 꼭대기로 카메라, `Cue::NestGlint`(고리 번쩍) → `Fact::NestSeen` = `quarrel` 끝 | `cutscene/canopy.rs quarrel` · `world/fx.rs` |
| 꼭대기 둥지(멀리) | 가지 층 줄기 꼭대기 위(`NEST_RISE` 88px)에 짚빛 잔가지 그릇 — 3/4로 본 테두리와 우묵한 안, 사방으로 삐친 가지, 철사 두 가닥, 쇠고리, 4초마다 흰 십자 번쩍. 꼭대기 지도(`magpie`)가 생기기 전까지 이것이 "올라갈 곳"을 알린다 | `render/canopy.rs draw_far_nest` · `wild::far_nest` |
| 말 걸기 | 윗마을 넷: `quarrel` 전엔 C-2의 제 말, 뒤엔 새 한마디 · 모모 두 줄 번갈아 · 수수 두 줄 번갈아 · 하미는 가지 층에서 새 두 줄 | `lore::Meet::UpperChat`·`MomoCanopy`·`SusuChat` · `cutscene/canopy.rs` |
| 몸(대역) | 윗마을 넷은 하미와 같은 코드 몸(`draw_tree_folk`)에 털빛 넷 — 고치자 쪽 붉은 밤색·끊자 쪽 잿빛·새 길 쪽 누런 갈색·아이 옅은 밤색(3px 작고 더 들썩인다). 수수는 원래 그림 | `render/canopy.rs UPPER`·`draw_upper_at` |
| 글 | 열한 언어 32줄(이름 넷·C-2 대사·말 걸기). 러시아어·폴란드어는 수수의 성을 드러내지 않는 꼴. 일본어·간체·번체 폰트 다시 만듦 | `src/i18n` · `assets/fonts/NailCJK-*` |
| 개발 줄 | "M6 다투는 마을(C-2)"(`fall`을 마친 기록, 가지 층 `1`에서 서쪽 광장으로) · "M6 다투는 마을 뒤"(`quarrel`까지 마친 기록) | `scenario.rs` |

## 정한 것과 까닭
- **광장에 다가가면 저절로 시작**: 명세의 시작은 "광장". 말을 걸어야 시작하면 세 무리 중 누구에게 먼저 걸었는지에 따라 대사가 흩어진다 — 다툼은 듣는 장면이라 한 번에 튼다. 가지 층에 막 올라선 C-1 직후에 겹치지 않게 `CANOPY_ARRIVE_WAIT`를 기다린다.
- **이름표는 무리 이름**: 대본의 "주민 ㄱ·ㄴ·ㄷ"은 글쓴이의 표시라 화면에 쓸 수 없다. 사건 표의 세 쪽 말(고치자 · 끊고 살자 · 새 길을 내자)에서 "고치자 쪽 / 끊자 쪽 / 새 길 쪽 / 윗마을 아이"로 — 누가 무엇을 바라는지가 이름에서 읽힌다.
- **둥지는 멀리 보이는 그림부터**: 끝이 "까치 둥지를 본다"라서 꼭대기 지도보다 먼저 가지 층에서 보이는 둥지가 있어야 했다. 처음 그린 가로로 긴 덩어리는 껍질과 같은 밤색이라 통나무처럼 읽혀(스크린숏), 껍질보다 밝은 짚빛 + 3/4 그릇 꼴(테두리·우묵한 안·그늘)로 다시 그렸다.
- **수수는 장면 중에 나타난다**: 수수 배우는 장면 처음엔 숨겨 두고 `BarkBurst` 다음 `Show`로 세운다 — "껍질이 안에서부터 뚫리고 머리를 내민다". 시험 `quarrel_shows_susu_before_she_speaks_and_ends_on_the_nest`가 차례를 본다.

## 다르게 한 것
- 대본 C-2엔 하미의 "자네! 나무를 팠나!"까지만 하미가 말한다 — 그대로. 대신 `fall` 뒤 하미는 밑동이 아니라 광장(`Z`)에 선다(C-2에서 말하려면 광장에 있어야 한다). 밑동의 `A`는 `fall` 하는 동안만.

## 그림
- **하미**는 시트·걷기 영상·초상화를 이미 받았다(2026-12-11, `ch2-canopy-prompts.md` 3-1~3-4) — 게임에 옮기는 것이 다음 조각이다(Claude 몫). 그때 C-1·C-2의 색 네모 초상화도 바뀐다.
- **윗마을 사람 넷**은 그림 목록에 아직 없다 — 프롬프트를 `ch2-canopy-prompts.md`에 더해 사장께 드린다(원본 만들기는 사장 몫). 그 전까지 코드 대역 몸·색 네모 초상화.
- **꼭대기 둥지**는 받은 4-1 `canopy_big_v1.png`의 다섯째(둥지)를 `magpie`의 꼭대기 지도와 함께 옮긴다. 멀리 보이는 둥지(`draw_far_nest`)는 그때 그 그림을 줄여 쓸지 본다.

## 되돌릴 자리
- 시작 거리·기다림·둥지 높이: `tuning.rs` `PLAZA_NEAR`·`CANOPY_ARRIVE_WAIT`·`NEST_RISE`.
- 서 있는 자리: `BOUGHS_ROWS`의 `Z`·`W`·`L`·`O`·`Q`·`J`·`C`, 언제 서는지는 `lore::STANDS`.
- 장면: `cutscene/canopy.rs quarrel`(대사 차례·카메라), 둥지 그림 `draw_far_nest`.

## 확인
- 시험: `plaza_starts_the_quarrel_once_and_the_nest_glint_ends_it` · `plaza_folk_talk_their_own_lines` · `quarrel_shows_susu_before_she_speaks_and_ends_on_the_nest`.
- 웹 개발판 스크린숏(개발 "M6 다투는 마을(C-2)"): 광장의 세 무리·아이·모모 → 대사 → 줄기 쪽 부스러기와 수수 등장 → 꼭대기 둥지로 카메라.
