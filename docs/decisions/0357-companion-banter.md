# 0357. 동행 수다 — 걷는 동안의 말풍선, 모닥불의 긴 이야기

- 날짜: 2026-12-08
- 상태: 정했다(사장 2026-12-08 "이제 동료랑 같이 다니게 되었으니, 발더스 게이트처럼 중간중간 잡담이 있었으면 좋겠어. 멀티 엔딩도 염두에 두고" — 방법은 0331에 따라 Claude가 정하고 보고). 엔딩 설계는 [`docs/chapter-2/endings.md`](../chapter-2/endings.md).
- 코드: 규칙 표 `src/banter.rs`(`BANTERS` — 아이디·때 `When`·조건 `Need`·줄 `Line{who, text}`, 고르기 `pick`, 기록 키 `c2.banter.<id>`), 월드 쪽 `src/world/chatter.rs`(`World::chatter` — `banter_tick`을 `wild_post`에서, 고르기 `banter_pick`, 말하는 이의 자리 `voice_at`, 한 토막이 끝나면 `AdvEvent::Banter(id)`), 앱 `App::banter_said`(기록)·`sync_lore`(기록 → `chatter.said`)·모닥불 쉬기 `use_camp` → `cutscene::hill_camp_talk`, 그림 `App::draw_banter_bubble`(말하는 이 머리 위, 꼬리, 말 걸기 말풍선이 있으면 그 위로), 수 `tuning::BANTER_*`, 글 `bt_*` 서른일곱(열한 언어, 일본어·간체·번체 폰트에 아홉 자 더함).
- 시험: `banter::tests`(아이디가 겹치지 않고 모든 줄이 열한 언어에 있다 · Naïl이 하는 줄은 `Need::Nail`을, 모모가 하는 줄은 `Need::Momo`를 단다 · 가장 구체적인 줄이 이긴다), `world::chatter::tests`(언덕에 들어서면 한 토막이 나오고 다 하면 한 번만 · 싸움이 나면 멈추고 조용해지면 "아까 하던 얘기"로 잇는다 · 모닥불 이야기는 차례대로 한 번씩).

## 왜
동행(포포·모모)이 생겼는데 걷는 동안 말이 없으면 동행은 따라오는 그림일 뿐이다. 조사(2026-12-08, 출처는 끝) — 
- 수다는 **규칙 표 하나에서 "조건이 가장 많이 맞는 줄"을 고르는 것**이 가장 싸고 넓게 자란다(Valve, Ruskin GDC 2012 — Left 4 Dead 2의 동행 수다). 새 지역 = 표에 줄 몇 개. 분기 나무를 쓰지 않는다.
- 한 번 한 말은 다시 하지 않는다(Hades — 같은 말이 되풀이되면 수다가 소음이 된다).
- 걷는 동안의 수다는 **짧게, 싸움이 나면 멈추고, 끝나면 "아까 하던 얘기"로 잇는다**(God of War 2018 — Sophos; Veilguard에서 싸움 중 수다가 끊기지 않아 들렸다는 불만이 있었다).
- 긴 이야기는 **쉴 때 모닥불에서**(BG3 — 야영 대화는 길게 쉬기를 시작할 때 터진다). 0356에서 모닥불을 물건으로 만든 것이 이 자리다.

## 정한 것
| 것 | 정한 것 | 까닭 | 되돌릴 자리 |
|---|---|---|---|
| 둘로 나눔 | 걷는 동안 = 머리 위 말풍선(입력을 멈추지 않는다, 한 줄씩 저절로 넘어간다) · 모닥불 = 대화창(쉬기를 누른 뒤 한 토막) | 걷는 손을 멈추면 수다가 방해가 된다. 긴 이야기만 대화창으로 | `When::Rest`, `use_camp` |
| 때 | 들어섬(지역에 들어선 지 3초) · 곁(지도 글자 칸 48px 안 — 지금은 풀뿌리 굴 `u`) · 걷기(싸움 없이 35초) · 이김(깨어 있던 적이 다 쓰러짐) · 다침(이겼는데 체력 하나) · 쉼 | 무엇을 본 뒤에 말해야 뜻이 있다. 이김·다침은 쉬는 시간(`BANTER_GAP` 25초)을 기다리지 않는다 | `When`, `banter_tick` |
| 고르기 | 아직 안 했고 조건이 다 맞는 줄 가운데 조건이 가장 많은 줄, 같으면 난수 · 말하는 이가 다 곁에 있어야 | Ruskin의 규칙 — 구체적인 말이 일반적인 말을 이긴다 | `banter::pick` |
| 한 번만 | 다 한 토막은 기록 `c2.banter.<id>`에 — 런을 넘어 다시 안 한다. 아이디는 바꾸지 않는다 | 되풀이 없음. 엔딩이 이 기록을 읽는다(endings.md) | `App::banter_said` |
| 멈춤 | 곁 140px 안의 깨어난 적·잠긴 싸움·포포가 읽는 중·쓰러짐이면 말풍선을 숨기고 멈춤. 3초 조용하면 말하던 이의 "아까 하던 얘기" 한 줄 뒤에 그 줄부터 | 싸움의 읽힘이 먼저(A7). 끊긴 말을 이어 붙이면 사람처럼 들린다 | `banter_danger`, `talk_step` |
| 줄 길이 | 1.4초 + 글자당 0.07초, 5초까지 | 읽는 속도 — 열한 언어에서 같은 식 | `line_secs` |
| 말풍선 | 말하는 이 발밑에서 22px 위, 글 너비 150px로 감싸기, 꼬리는 말하는 이 쪽. 말 걸기 말풍선이 곁에 있으면 그 위로 | 누가 말하는지는 이름표가 아니라 꼬리로(화면이 좁다). 할 수 있는 일(말 걸기)이 가려지면 안 된다 | `draw_banter_bubble` |
| 누구의 말 | 걷는 캐릭터의 말(`Voice::Me`)은 지금은 Naïl만(`Need::Nail`) — 모모·도토로 걸으면 포포·모모의 줄만 나온다 | 캐릭터마다 말투가 다르다(0264). 모모·도토 줄은 지역을 더하며 | `Need::Nail` |
| 웃음 | 되풀이(포포의 "망본 거야")·흥정(반 알 값)·고집(모모의 "바람 탓") — 성격에서. 누가 작아지는 웃음은 없다 | A14 | `bt_*` |
| 첫 판 | 햇볕 언덕: 걷기 열 · 모닥불 셋(좌판 → 모모 → 원정대 판자, 판자는 좌판 이야기 뒤) | 한 지역 먼저, 다음 지역은 표에 줄을 더한다 | `BANTERS` |

## 다르게 한 것
- 첫 원고에서 "바람이 냄새를 다 가져가. 코가 심심해."를 포포에게, "눈은 내가 좋아."를 Naïl에게 주었다가 바꿨다 — 두더지는 코가 좋고 눈이 나쁘다(스크린숏에서 봤다). 
- 간체 한 줄("虽然" — Ark 간체에 '然'이 없다)은 "可我没见过大海"로 고쳐 썼다.
- 소리(말 소리 '뽁')는 아직 넣지 않았다 — 그림·글만. 넣으면 `sfx::Id` 한 줄.
- (M4 끝 넘침 검사, 2026-12-08) 일본어·러시아어·포르투갈어·독일어는 넘침 없음. 가짜 언어(Pseudo — 개발판은 브라우저 언어 `en-XA`로도 켜진다, `Lang::from_tag`)에서 네 줄 말풍선이 위쪽 HUD 띠(재화 숫자)를 덮었다 → 말풍선 윗끝은 `BANTER_TOP` 14px 아래로, 머리 위에 자리가 없으면 발밑 아래로 뒤집고 꼬리를 위로(꼬리가 머리에 닿아 사라지면 누가 말하는지 모른다).

## 되돌리려면
`src/banter.rs`, `src/world/chatter.rs`(`World::chatter`, `wild_post`의 `banter_tick` 한 줄), `AdvEvent::Banter`, `App::banter_said`·`sync_lore`의 세 줄·`use_camp`의 모닥불 이야기 블록, `draw_banter_bubble`과 그 부름, `cutscene::hill_camp_talk`, `bt_*` 글.

## 조사 출처(1차 = 만든 이의 발표·인터뷰를 직접 읽음, 2차 = 위키·기사 요약)
- Elan Ruskin, "AI-driven Dynamic Dialog through Fuzzy Pattern Matching. Empower Your Writers!", GDC 2012 — https://cdn.fastly.steamstatic.com/apps/valve/2012/GDC2012_Ruskin_Elan_DynamicDialog.pdf [1차, 발표 자료]
- Emily Short, "Beyond Branching: Quality-Based, Salience-Based, and Waypoint Narrative Structures" — https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/ [1차, 설계 글]
- Hades 대사 설계(Kasavin·Amir Rao) — https://gamedeveloper.com/audio/dive-into-the-dialogue-of-i-hades-i-at-gdc-2021 [2차, GDC 발표 기사]
- God of War 2018 걷는 동안의 이야기·끊고 잇기(Matt Sophos) — https://press-start.com.au/features/2018/04/13/interview-god-of-war-lead-writer-matt-sophos/ [1차, 인터뷰 — "끊긴 대화를 다시 잇는다"는 인터뷰의 요약으로만 확인]
- Veilguard 싸움 중 수다 — https://forums.ea.com/discussions/dragon-age-the-veilguard-tech-issues-en/no-companion-dialogue-during-enemy-battles/5035578/replies/5037468 [2차, 이용자 포럼 — 한 사례로만]
- BG3 수다·야영 — https://bg3.wiki/wiki/Banter · https://bg3.wiki/wiki/Camp [2차, 팬 위키]
