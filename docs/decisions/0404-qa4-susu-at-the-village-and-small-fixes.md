# 0404. 4차 QA: 수수는 마을 모닥불 곁에도, 이어하기 알림·앨범·도토와 콩이의 올라오기

- 날짜: 2026-12-14
- 상태: 정했다(사장 "넷 다 고쳐" 2026-12-14, 수수는 마을 모닥불 곁에도 세우기). 모두 1장·공통이라 1.0.x, `release/v1.0`에 넣고 `release/v1.1`에 합친다.
- 보고서: QA 채널 `game-qa/qa-round4-nail.md`(기준 release/v1.1 44e6fbf6 = release/v1.0 92f745db).

## 1. 수수의 부탁은 마을에서도 끝낸다
### 까닭
수수는 첫 쉼터에만 선다. 보리를 깨운 뒤엔 마을 뿌리 길이 첫 쉼터를 건너뛰고 굴로 바로 내려가(0259), 쓰러지지 않으면 첫 쉼터를
다시 못 본다. 부탁은 한 번에 하나라(0273) 수수 부탁이 열린 채 남으면 다른 이웃 부탁과 저널 목표도 막혔다.

### 정한 것
- 수수의 부탁이 열릴 때가 되었고(깃발) 아직 안 끝났으며, 다른 부탁이 열려 있지 않으면(수수 부탁이 열려 있거나 아무것도 없으면)
  수수가 **마을 모닥불 곁**(`n` 자리 + `village::SUSU_SEAT`, 끝난 뒤 남는 방석 흔적과 같은 자리)에도 선다 — `quests::susu_visits_village`
  → `village::State::susu`. 듣기·돌려주기·고맙다는 말 모두 거기서 된다(첫 쉼터의 수수도 그대로).
- 다른 부탁이 열려 있는 동안은 마을에 오지 않는다 — 한 번에 하나(0273)를 그대로 지킨다. 다 끝나면 방석 흔적만 남는다.
- 이웃이 가까이 여럿이면 말 걸기는 가장 가까운 이웃에게(`interactable`, 수수가 포포 곁에 서서).
- 안내 글 `q_susu_found`·`jg_q_susu_d`(열한 언어)는 "마을 모닥불 곁(또는 첫 쉼터)의 수수에게".
- 시험: `susu_is_reachable_on_a_run_that_never_falls`·`susu_stays_away_while_another_request_is_open`.
- 남은 것(고치지 않음): 수수가 주는 가벼운 무기(다른 캐릭터 몫)도 첫 쉼터에서만 받는다 — 같은 뿌리지만 이번 범위 밖.

## 2. 이어하기: 쉼터 알림을 굴로 끌고 가지 않는다
`resume_camp` → `enter_camp`가 띄운 "뿌리 밑 쉼터. 체력이 가득 찼다."가, 길 가운데서 이을 때(`resume_route`) 길 지도·페이드 동안
줄지 않아 굴 첫 방에서 보였다(체력도 가득이 아니다). `resume_route`가 유효한 길 칸으로 이을 때 알림을 걷는다(`descend_to_node`와 같음).
쉼터에서만 이을 때는 알림 그대로. 시험 `route_resume_does_not_claim_camp_full_hp_inside_the_burrow`.

## 3. 앨범 메뉴
- 터치 기기 안내를 따로 쓴다(`album_hint_touch`·`album_close_touch`) — 터치 글 자리에 키 틀을 넘겨 "{1} 고르기"가 그대로 나왔다.
- 키 안내에 고르기(←→↑↓)·보기·닫기(뒤로)를 모두(`Verb::Confirm/Change/Pick/Back`), 크게 보기는 넘기기(←→)·닫기(뒤로).
- 크게 보기: 공격(확인)·뒤로로 닫고, ←→(↑↓)로 본 그림끼리 넘긴다(안 본 칸·등불 칸은 건너뜀). 터치는 양옆 ¼ 넘기기·가운데 닫기.
  아무 버튼이나 닫던 것을 바꿨다.
- ▲▼ 터치는 목록을 굴린다(`Hit::Scroll`, 다른 메뉴와 같음). 키 ↑↓는 그대로 줄 옮기기.
- 시험 `qa4_album_touch_hints_have_no_placeholders`·`album_view_flips_through_seen_pictures_only`.
- 하지 않은 것: 구역 탭, 2장 일러스트 칸(0339 미정), 안 본 칸 확인음, 글 띠 줄 수 제한.

## 4. 도토·콩이는 머리부터 올라온다
올라올 때(0204) 돌기 칸을 그대로 썼는데, 도토(20~23)·콩이(23~26)의 돌기는 머리를 박고 꼬리를 세운 그림이라 올라오는 단면에서
거꾸로 파고드는 것처럼 보였다. `DigClip::head_down_spin`이면 올라올 때만 위아래를 뒤집는다(`dig_flip`, 몸 가운데도 칸 안에서
뒤집어 같은 자리). Naïl·모모(둥근 회오리)와 내려가기는 그대로. 시험 `qa4_doto_rises_head_up`.

## 되돌릴 자리
1: `quests::susu_visits_village`, `village::State::susu`, `adventure.rs World::village`의 수수 한 줄. 2: `resume_route`의 `juice.toast = None`.
3: `app/album.rs`의 크게 보기 입력·안내. 4: `render/descent.rs`의 `head_down_spin`·`dig_flip`.
