# 1단계: 전투 프로토타입 요구사항

> 목표는 하나다. **"굴파기로 튀어나와 때리는 게 기분 좋은가?"** 에 답한다. 에셋·콘텐츠·메타는 전부 범위 밖.

## 범위 (In)
- 방 1개(320×180 안에 들어오는 고정 방, 벽 충돌).
- 플레이어 동작 3개: 이동(8방향, 아날로그 스틱 대응), 발톱 3연타, 굴파기.
- 적 2종: 돌격형(플레이어 쪽으로 돌진 후 잠시 멈춤), 원거리형(거리 유지, 느린 투사체).
- 피격·사망·즉시 재시작(R 또는 Start).
- 전투감 레이어: 히트스톱(명중 시 수 프레임 정지), 화면 흔들림, 피격 플래시(흰색), 넉백, 임시 사운드(합성음이라도).
- 입력: 키보드 + 게임패드(`gamepads` 크레이트, 데스크톱·웹). 전부 `Actions`로 번역.
- 회색 박스 그래픽. 플레이어/적/투사체는 도형. 방향은 "코"(작은 점)로 표시.
- 디버그 오버레이: fps, 적 상태, 히트박스 토글.

## 범위 밖 (Out)
에셋, 보상 선택, 허브, 저장, 사운드 믹싱, 두 번째 캐릭터, Android 빌드.

## 굴파기 명세 (초안, 손맛으로 조정)
- 입력: `dodge` 누름 → 즉시 땅속(무적, 이동 가능, 속도 1.3배, 그림자만 표시) → 0.35초 후 또는 `dodge` 다시 누름 → 솟구침(반경 ~16px 범위 공격, 적 넉백·경직). `dodge`를 누르고 있으면 0.45초까지 더 머물고 떼면 솟구침, 더 머문 만큼 쿨다운이 는다(0101). 더 머무는 동안 힘이 차서 솟구침이 커진다(반지름 ×1.45·피해 1 → 2·넉백 ×1.5, 0158).
- 쿨다운 0.6초. 쿨다운 중 `dodge`는 버퍼(0.1초)로 받는다.
- 땅속에서 `attack` → 조기 솟구침.
- 굴파기 중 공격받지 않지만, 솟구친 직후 0.1초는 **공격 불가**(리스크).

## 발톱 3연타 명세 (초안)
- 1타·2타 빠름(각 0.12초), 3타 느리고 넉백 큼(0.2초). 입력 버퍼 0.1초.
- 공격 중 이동 속도 0.4배. 공격 방향은 마지막 이동 방향(스틱) 또는 오른쪽 스틱.
- 히트박스는 반원(전방 14px). 디버그에서 표시.

## 기술 요구
- 고정 타임스텝(60Hz) 로직 + 가변 렌더. 히트스톱은 로직 시계만 멈춘다.
- 내부 해상도 320×180, 정수 배율(이미 `main.rs`에 있음).
- 모듈 분리: `input`(Actions), `player`, `enemy`, `combat`(히트박스·히트스톱), `room`, `render`. 각 모듈이 `Actions`와 월드 상태만 본다.
- 숫자(속도, 시간, 반경)는 한 파일(`tuning.rs`)에 모아 손맛 조정이 한 곳에서 되게.

## 판정 기준 (이 중 하나라도 "아니오"면 메커닉을 바꾼다)
1. 아무 설명 없이 처음 잡은 사람이 30초 안에 굴파기 → 솟구침 → 때리기를 스스로 한다.
2. 적 3마리를 상대할 때 "어디서 튀어나올까"를 생각하게 된다(위치 선정이 전투의 일부).
3. 3타째가 들어갈 때 "묵직하다"고 느낀다(히트스톱·흔들림·사운드가 합쳐진 결과).
4. 5분 플레이 후 더 하고 싶다.

## 완료 정의
- 위 판정 4개를 두 명 이상(본인 포함)이 통과.
- 웹 빌드가 Netlify에 배포되어 링크로 열린다(CI는 이미 준비됨, Netlify 시크릿만 등록).
- 손맛 수치가 `tuning.rs`에 정리되고, 결정 사항이 `docs/decisions/`에 기록.

## 구현 상태 (표는 2026-11-02·0260까지 — 그 뒤는 결정 문서와 아래 "사람이 할 일"의 묶음에, 머리말은 2026-12-02)
코드는 전부 들어갔다. **판정: 통과**(사장 판정 및 손맛 확인, 2026-10-25·29). 외부 한 사람의 초기 판정에서 약했던 굴파기·드릴도 0090 이후 사장이 다시 확인해 닫았다(2026-10-29 판정표 2·3). 현재 운영 버전은 v1.0.2(2026-12-01 — v1.0.0 정식 출시 2026-11-10)이며, 최신 구현과 남은 사람 확인은 아래 표와 할 일 목록을 따른다.

| 항목 | 위치 | 비고 |
|---|---|---|
| 고정 타임스텝 60Hz + 가변 렌더(보간) | `src/main.rs`, `world.rs` | 눌림은 `input.rs` 래치에 모아 틱이 소비. 히트스톱·일시정지 중엔 보간 prev를 현재로 맞춰 미끄러짐 방지 |
| 모듈 분리 | `input` `player` `enemy` `combat` `room` `render` `world` `tuning` `sfx` | `world`는 틱 순서를 엮는 곳, `sfx`는 임시 합성음(명세 밖 추가) |
| 발톱 3연타 | `player.rs` | 활성 구간이 끝나면 버퍼된 입력으로 다음 타가 바로 이어짐. 3타 뒤 추가 경직 0.14초. 스윙 시작 시 전방 전진(lunge) |
| 굴파기 | `player.rs`, `input.rs`(dodge_held) | 명세에서 바꿈: 솟구침 반지름 22·직후 공격 불가 0.06초·밀쳐내기 44(0090), 누르고 있기(0101), 누르고 있으면 힘 모으기 → 큰 솟구침(0158), 톡은 파고드는 그림 + 2.1배 대시 + 폴짝 솟구침(0160). 솟구침은 투사체도 지운다(추가). 쿨다운 바를 HUD 오른쪽 위에 표시 |
| 적(물든 이웃) | `enemy.rs`, `species.rs`, `tools/art/critters.py` | 그림 v2: 종마다 기본 자세를 손으로 찍고 동작은 옮기기·몇 점 바꾸기(v1 타원 쌓기는 얼룩져 안 읽혔다). 다섯 종: 들쥐·생쥐 떼·시궁쥐(돌격 셋), 다람쥐(도토리), 청설모(웅크렸다 뛰기, 착지 고리). 종류 표 = 수치·도감 글. 쥐가 절반 넘게 뽑힘. 개발 시나리오 "적 다섯 종"(docs/decisions/0021) |
| 내 캐릭터 구별 | `tools/art/critters.py`(taint), `render.rs`(draw_player_halo) | 물든 적은 털색을 보라 쪽 + 어둡게, 외곽선 차갑게. Naïl은 따뜻한 색 그대로 + 발밑 빛 고리(천천히 숨 쉼). 흑백으로 봐도 Naïl이 더 밝다 |
| 떨어진 것 | `loot.rs`(bounds), `adventure.rs`(loot_bounds, push_loot) | 던전에서는 떨어진 방 안쪽에서만 구른다(문 칸으로 굴러가 주우려다 옆 방으로 넘어가던 문제) |
| 공격 예고 | `render.rs`(draw_telegraphs), `room.rs`(ray_len) | 돌진 길 띠·조준 점선·착지 고리를 바닥에 반투명 붉게(채움 3→16%, 테두리 15→50%), 예고가 끝날수록 진하게 + 마지막 15% 깜빡임(docs/decisions/0025, 0026) |
| 웹 로딩 화면 | `web/index.html`, `src/loading.rs`, `main.rs` | 글 없는 걷는 Naïl + 막대. wasm 받은 바이트(0~60%) + 준비 5단계(60~100%), 첫 프레임 뒤 걷음(docs/decisions/0028). 느린 회선 흉내로 확인 |
| 웹 GL 컨텍스트 | `web/index.html` | 안티에일리어싱·투명 배경 끔, 고성능 GPU 요청. 아이폰급(dpr 3) 캔버스 2532×1170에서 매 프레임 4배 샘플을 없앰. 헤드리스 같은 3초 동안 그린 프레임 62 → 144(docs/decisions/0026) |
| 도감·상태 | `app.rs`(draw_bestiary, draw_status) | 도감: 만난 이웃, 능력은 말로. 상태: 플레이어 능력치 숫자(체력·공격력·공속·굴파기 대기·분노 충전·무기·장신구·반딧불·씨앗) |
| 조작 설정 | `input.rs`(Bindings, prompt, capture), `prefs.rs`, `app.rs`(draw_controls), `web/index.html`(nail_prefs) | 오른쪽 넷 = 공격·굴파기·필살기·아이템, 어깨 = 아이템 넘기기, Select = 지도. 다시 붙이기(겹치면 맞바꿈), 웹 저장(docs/decisions/0022) |
| 피격·사망·재시작 | `player/`, `world.rs`, `tuning.rs`(PLAYER_HP·MAX_HP_CAP) | 시작 체력 3, 재주·뿌리 심장·장신구를 합쳐도 최대 12(0253). 피격 무적 0.8s. 재시작은 메뉴 → 다시 시작 |
| 전투감 | `combat.rs`(Feel), `world.rs`, `render.rs` | 히트스톱(로직 시계만), trauma² 흔들림(정수 px), 흰색 플래시, 넉백(감쇠), 합성음 |
| 게임패드 | `input.rs`, `web/macroquad-gamepads-0.1.js` | 메뉴는 D패드·왼쪽 스틱 둘 다(스틱은 큰 축 하나, 0.5에서 잡고 0.3에서 풀림, 누르고 있으면 반복). 데스크톱(gilrs)·웹(플러그인). 웹은 비표준 매핑 패드도 받도록 플러그인 패치. Android 13 폰 브라우저 + 실기 패드로 인식 확인(2026-10-25). 데스크톱 실기는 미확인 |
| 터치(보조) | `input.rs` TouchState·`layout_for`, `render.rs` 오버레이, `web/index.html` | 왼쪽 반 떠다니는 스틱 + 버튼. 공격이 가장 크고(지름 ≈ 짧은 변의 27%, 가로 폰 약 105pt), 굴파기·필살기·아이템은 엄지 호를 따라(2026-10-25, 겹침·화면 안 테스트). R(다시 시작) 버튼은 뺐다(2026-10-27 사장: 쓰러진 뒤 ATK 탭으로 다시 시작하니 필요 없음). 모바일 브라우저용. 터치 좌표는 DPI로 나눠야 함(macroquad touches()는 물리 픽셀). Android 13 폰 브라우저 실기 확인(2026-10-25) |
| 디버그 | F1 오버레이(fps, 상태), F2 히트박스 | 기본 꺼짐. 설정에서도 켬/끔 |
| 그림 | `art.rs`, `biome.rs`, `render.rs`, `tools/art/` | Naïl 스프라이트 v2(직접 그림. 얼굴: 동그란 코·볼 홍조, 입 없음, 발톱은 발 줄에만 — v1은 이빨처럼 보였다), 대체 타일, 3/4 벽·y 정렬·그림자, 환경 3종(색조·장식·어둠), 발톱 자국 이펙트, 컷씬 레터박스. Sunnyside 팩은 레포 밖(docs/decisions/0010) |
| 장비 | `equipment.rs`, `moveset.rs` | 캐릭터마다 무기 종류와 전용 장비가 다르다. Naïl은 새싹·두더지·바위·딱정벌레 발톱 넷(독은 고유 재주), 모모·도토도 각각 무기 넷. 가방은 캐릭터별이며 규칙은 `cargo test`(0011·0246·0247·0251) |
| 무브셋 | `moveset.rs` | 무기별 콤보·박자 창·강공격을 표로 관리한다. 평타 박자 콤보와 강공격 모으기·떼기, 타별 회피 캔슬이 있다(0009·0161·0167·0189) |
| 튜토리얼 | `tutorial.rs`, `cutscene.rs`, `world.rs` | 라쿤 포포의 10단계: 이동·무기 줍기·공격·강공격·굴파기·솟구치기·패링(30초면 넘김)·필살기·아이템·마무리. 별도로 튜토리얼 보리 보스가 이어진다. 단계마다 대화와 현재 장치에 맞는 힌트가 나오며, 연습 중 체력은 줄지 않는다(0023·0161) |
| 개발 시나리오 | `scenario.rs` | 타이틀 "개발"(dev feature). 빈 방, 들쥐 1/3마리, 다람쥐 1마리, 1+1, 웨이브 3부터, 오프닝 컷씬 외 보스·장소·이야기 일러스트들. 판정 2(적 3마리)는 "들쥐 3마리"로 바로 들어간다 |
| 컷씬 | `cutscene.rs` | JRPG식 대화창·배우 이동·페이드·건너뛰기. 오프닝: 물든 모모(이름표 "???", 초상화 차가움·괴로움, 스프라이트)가 길을 막는다(docs/decisions/0008, 0029) — 음악 끊김·시든 꽃잎·대낮의 어둠·'???' 카드로 연출(0159 덧붙임). 장치(0159): 카메라 팬·어둠·음악 멈춤·이펙트 큐·이름 카드, 컷씬 중에도 입자는 흐른다 |
| 게임 틀 | `app/`, `ui.rs` | 인트로 → 타이틀(시작·이어하기·오늘의 굴·앨범·설정·개발) → 게임 ⇄ 일시정지. 커서 없는 탐색 + 탭/클릭 보조. 탭 여덟(메뉴·상태·가방·발자국·도감·지도·재주·안내). 처음엔 가방·지도가 틀만, 저널이 튜토리얼 퀘스트 4개였다(0007) — 현재 기능은 아래 관련 행 참조 |
| 글자 성능 | `ui.rs`(glyph_plan, warm), `render.rs`(present) | 픽셀 폰트를 원래 12 물리 px(정수배)로 굽고 정수배로 키움 + 언어를 정할 때 그 언어 글자를 한 번에 미리 굽기. 대화 중 텍스처 올리기 160MB → 0(헤드리스 측정). 화면은 수정 전과 픽셀 단위로 같음. Safari 버벅임 대응(실기 확인은 사람) |
| 다국어 | `i18n.rs`, `ui.rs`, `tools/fonts/`, `web/index.html` | 처음 다섯(한국어·영어·일본어·간체·브라질 포르투갈어, 0033) → 지금 열하나(+프랑스어·스페인어 0084, 독일어·러시아어 0085, 번체·폴란드어 0144) 표, 언어별 폰트(일·중은 Ark Pixel 서브셋, 번체는 + 俐方體11號), 기기 선호 목록으로 시작, 설정에서 전환, 가짜 언어 Pseudo. CJK 줄바꿈(금칙)·넘침 대비(fit·탭 여백). 폰트 글자·자리표시자 테스트(docs/decisions/0013, 0014). 번역은 직접 쓴 초안(원어민 검수 전) |
| 초상화 | `tools/art/portraits.py`, `art.rs`, `render.rs`(draw_portrait), `cutscene.rs`(Face) | 88×88, 게임 픽셀의 2배 밀도. 아홉 캐릭터 열세 묶음(나노바나나, 0107~0122), 그림자는 칸 4만 남김(docs/decisions/0015). 홀수 배율에서도 칸을 꽉 채운다(0111) |
| 반딧불·산딸기 | `loot.rs`, `world.rs`(drop_loot), `render/props.rs`(draw_pickup_mark) | 화폐(자석·HUD·상태 탭). 산딸기는 기본 1칸 회복하며, 잃은 체력 비율과 최근 획득 여부에 따라 드롭 확률 보정(불운 보정 10회). 시작 체력 3, 최대 12(0016·0252·0253). 줍는 표시는 공통 표시 함수 사용. 개발 시나리오 "떨어지는 것 확인" |
| 능력치·장신구 | `equipment.rs`(Stats, CHARMS), `app.rs`(가방 끼기/빼기, 상태 탭) | 장신구 8종(기본 5 + 저널 3) 2칸, 생명의 씨앗, 공격 속도 = 스윙 시계 배율(docs/decisions/0017) |
| 퀵 아이템 | `items.rs`, `player.rs`(State::Eat), `world.rs`(start_eating, finish_eating, revive), `render.rs`(퀵 슬롯·draw_eating) | 산딸기 1칸 회복, 쥬시 지렁이 가득 회복 + 목숨(최대 3), I·Y 먹기, Q·E / LB·RB 넘기기. 먹는 시간 0.35초(맞으면 끊김, 굴파기로 끊기) + 먹기 대기 1.5초, 슬롯 덮개·터치 테두리(0038) |
| 필살기 | `player.rs`(State::Drill/Recover), `world.rs`, `render.rs`(trail·super dim), `sfx.rs`(engine) | 분노 게이지. 시동 0.3초(적 정지·화면 어둡게) → 화면 한 폭 돌진(≈320px), 연타로 벽까지 끌고 가 쾅(번쩍임). 엔진음 하나. 단위 테스트(docs/decisions/0018, 0024) |
| 모험(필드·던전) | `adventure.rs`, `map.rs`, `field.rs`, `dungeon.rs`, `room.rs`(격자), `render.rs`(draw_grid_art) | 연속 스크롤 필드, 자는 적, 저장 지점, 굴 입구 → 생성 던전(문 잠금·보물·휴식·보스·출구), 밀기 전환, 지도 탭, 저장 지점 부활. 단위 테스트(docs/decisions/0019) |
| Android 패드 버튼 | `third_party/miniquad`(패치, `[patch.crates-io]`), `input.rs`(Pad::key·read_gamepads) | 패드 버튼 키코드 → F13~F25, 동작은 Bindings, 메뉴 A/B(뒤로)/Start/LB·RB, 다시 붙이기. 스틱은 Android가 바꿔 준 D패드 키(디지털). 패치 표 = Pad::key 테스트(0075) |
| 저장 지점 빛 | `render.rs`(draw_save_ring·draw_save_lights·light_material) | 버섯 일곱 + 짙은 고리 자국, 더하기 섞기 금빛 후광·포자(어둠 위), 안 들른 고리는 빛기둥 높이(0076) |
| 팩으로 갈아 끼운 소품 | `sunny.rs`(STALL·BENCH·POT_WILDFLOWER·HEART·SPROUT), `render.rs`(draw_stall_sunny·draw_seat_sunny·draw_decor_sunny·draw_hud_bars), `ui.rs`(sprite) | 가게 가판, 모모 빈 자리 그루터기, 꾸미기 의자·화분, HUD 하트·새싹. 팩이 없으면 예전 그림(0077) |
| 저장 슬롯 | `profile.rs`(SLOTS·slot·set_slot·load_slot·save_slot), `app/slots.rs`, `app.rs`(TitleItem), `web/index.html`(nail_save 칸 번호) | 슬롯 셋, 예전 기록 = 슬롯 1, 타이틀 시작하기·이어하기(기록이 있을 때만) → 슬롯 고르기, 요약·두 번 눌러 덮어쓰기·지우기(0078) |
| 쉼터부터 이어하기 | `suspend.rs`(RunSave), `app/run.rs`(checkpoint_run·resume_run·clear_run), `adventure.rs`(resume_camp), `profile.rs`(칸 4~6) | 쉼터 도착·가게 닫기·쉼터에서 타이틀로 갈 때 적고, 이어하기 → 그 쉼터(같은 길 지도·재화·가방·장비·통계). 새 런·마을·엔딩·덮어쓰기에서 지움(0080) |
| 특수효과(0081) | `world.rs`(FxKind Puff·Clod·Glint·Thread, puff·clods·spray·unravel, 발걸음), `render.rs`(draw_fx, draw_ambient, draw_world_lights) | 먼지·흙덩이·맞은 쪽 불똥·쓰러진 이웃의 보라 실·반짝임, 환경 입자, 더하기 빛(반딧불·모닥불·빛 버섯) |
| 음악 바탕(0081) | `music.rs`, `app.rs`(music_track, 설정 음악 줄), `prefs.rs`(칸 18), `sfx.rs`(같은 소리 30ms) | 장소마다 곡·1초 교차·대사/창에서 낮춤 |
| 공격 동작(0082) | `tools/art/nail.py`(bob·windup·settle, 줄 1 칸 9개), `render.rs`(draw_nail 단계, draw_claw_marks sweep) | 들기 → 치기 → 거두기, 1·2타 가까운 발·먼 발 번갈아, 마지막 타 두 발 + 윗몸 내리찍기, 발톱 자국도 번갈아(마지막은 X) |
| 타이틀 바탕(0083) | `tools/art/illust.py`(title), `art.rs`(Art::title), `render.rs`(draw_title_art), `app.rs`(타이틀·슬롯·설정 창) | 지금은 나노바나나 해 질 녘 땅의 단면(0137) + 흐르는 안개 두 겹·반딧불·보라 알갱이. v2 코드 그림(어둠 속 단면·굴 방 비네트)은 원본이 없을 때만 |
| 프랑스어·스페인어(0084) | `i18n.rs`(FR·ES 표, `Lang::Fr`·`Es`, `fr-*`·`es-*`), `prefs.rs`(언어 값 6·7), `assets/fonts/Galmuri11-Condensed.ttf`(+œŒŸ) | 일곱 언어. 헤드리스로 여섯 화면 넘침 확인·수정 |
| 콩이의 문·독일어·러시아어(0085) | `illust.py`(kongi_door), `illust.rs`(KongiDoor), `cutscene.rs`(kongi_returns), `app.rs`(앨범 5칸·두 줄 굴리기), `i18n.rs`(DE·RU, kongi_door), `prefs.rs`(8·9) | 콩이가 지키던 문의 컷씬 그림(지금은 나노바나나, 0136)·내레이션, 앨범 스크롤, 아홉 언어 |
| 소리 파일(0081) | `tools/audio/make_audio.py`, `assets/sfx`·`assets/music`, `sfx.rs`(FILES·변형), `music.rs`(TRACKS·들을 때 읽기·KEEP), `app.rs`(menu_sound) | CC0 효과음(Kenney: 메뉴·사기·안 됨·맞음·쓰러짐·다침·상자)·음악 7곡(칩튠 Aureolus_Omicron 넷 + 쉬는 곳 피아노·바이올린 셋, 0154). 웹 헤드리스로 받기·재생·고리 확인, 네이티브 실제 소리는 미확인. 0234: 사장이 듣기 페이지에서 고른 새 곡 열(옛 곡과 둘 다 — `music::choose`)·환경음 셋(`Music::ambience`)·효과음 열(발소리·휘두르기·회피·줍기 …), `make_audio.py oga` 단계 |
| 강공격(0161) | `input.rs`(attack_held), `player.rs`(Charging·Heavy·heavy_strike·parry_heavy), `moveset.rs`(heavy_of), `combat.rs`(StrikeKind::Heavy), `world.rs`, `render.rs`, `tutorial.rs`(Stage::Heavy) | 누르는 순간 평타, 누르고 있으면 활성 구간 뒤 모으기 → 0.45초 뒤 떼면 피해 2 이상·반지름 1.3배 한 방(마지막 타에서 만든다), 콤보는 다음 타로(후딜레이는 못 끊지만 잠금은 없다, 0167). 첫머리 창은 진홍 고리 공격도 받아친다. 튜토리얼 열 단계 중 4번째 |
| 박자 콤보(0167 → 0174) | `player/`(Queued·beat_clock·beat_at·combo_pending·queue_due·beat_cue·beat_pips), `tuning.rs`(BEAT_PERIOD·BEAT_WINDOW·BEAT_RING_*·BEAT_PIP_SHOW), `world.rs`·`sfx.rs`(Beat(n) 도미솔도), `render/actors.rs`(draw_beat_cue) | 평타는 누르는 순간. 다음 타의 박자는 스윙 시작 0.25초 뒤(스윙·후딜레이가 길면 그 끝). 창 ±0.06초 안이면 그 자리에서 + 덤·퍼지는 고리·오르는 종소리·머리 위 음표, 창 전이면 박자까지 기다렸다(스냅, 덤 없음), 창 뒤면 그 자리에서(덤 없음). 닫히는 고리가 박자를 보여 준다. 강공격 뒤 잠금 없음 |
| 설정 파일(0175) | `prefs.rs`(store::read_from·write_to·load_all·save_all), `profile.rs`(data_dir) | 데스크톱·Android·iOS도 기록 폴더의 `prefs.txt`에 설정을 남긴다(전엔 켤 때마다 기본값) |
| 적 공격 예고의 "언제"(0176 → 0179) | `enemy/mod.rs`(telegraph), `render/fx.rs`(draw_telegraphs·draw_fuse_front·draw_dots·draw_dotted_fuse·draw_fill_disk) | 방향 안내 자체가 차오른다: 돌진 띠는 적 쪽부터 끝까지 + 흰 가로줄, 점선은 밝아지며 흰 점, 둘레는 가운데부터 원. 끝에 닿는 순간 공격. 적 발밑 고리는 뺌 |
| 부술 수 있는 것(0177) | `room.rs`(PropKind::Breakable·remove_prop), `dungeon.rs`(breakables), `world.rs`(prop_break·stats.broken), `render/props.rs`(draw_breakable), `sfx.rs`(Break), `tuning.rs`(BREAK_*) | 굴 방마다 1~3개(지대마다 흙더미·뿌리혹·돌무더기·실뭉치), 공격이 닿으면 깨져 씨앗 30%·산딸기 12%·반딧불 10%·지렁이 4% |
| 안내 화면(0178) | `help.rs`(TOPICS), `app/help.rs`(update_help·draw_help), `i18n/`(h_* 30키 × 11), `app/pause.rs`(PAUSE_MENU 5), `app/title.rs`(TitleItem::Help) | 일시정지·타이틀의 "안내": 주제 열셋, 쪽 넘기기. 산딸기는 송이 비트맵(`draw_berry`) |
| 안내 탭·힌트 그림·메트로놈(0180) | `app/pause.rs`(PAUSE_TABS·TAB_HELP), `app/help.rs`, `help.rs`(Pic), `render/help.rs`(draw_pic → `pic_*`, 0230), `player/`(BeatTick·beat_period), `sfx.rs`(BeatTick) | 안내는 현재 일시정지 여덟째 탭(타이틀에는 없음). 주제마다 실제 그림으로 장면을 보여 준다. 콤보 중 박자에 '똑' + 과녁 번쩍(그 틱에 타가 나가면 없음) |
| 적 예고 면·느린 박자(0183) | `render/fx.rs`(tele_colors·draw_tele_lane·draw_tele_disk·TELE_EDGE_A·TELE_FILL_A0), `render/help.rs`, `tuning.rs`(BEAT_PERIOD 0.36·BEAT_WINDOW 0.08), `player/attack.rs`(combo_window_after_swing) | 예고는 면 + 진한 테두리, 안쪽이 진해져 테두리와 같은 색이 되는 순간 공격(황금 띠 = 받아침, 진홍 원판 + X = 피함). 평타 박자 0.25 → 0.36초, 창 ±0.08초 |
| 예고 채움이 자란다·박자 0.42초(0184) | `render/fx.rs`(fill_lane·draw_tele_lane·draw_tele_disk·TELE_BASE_A·TELE_GROW_A), `render/help.rs`(Pic::Combo 주기), `tuning.rs`(BEAT_PERIOD 0.42·BEAT_WINDOW 0.09) | 옅은 면 + 진한 테두리 안에서 진한 채움이 자라(띠는 적 쪽부터, 원은 가운데부터) 테두리 끝에 닿는 순간 공격. 평타 박자 0.36 → 0.42초 |
| 예고: 같은 투명도·띠는 폭이 넓어진다(0185) | `render/fx.rs`(TELE_A·fill_lane·draw_tele_lane·draw_tele_disk) | 테두리와 채움이 같은 색·같은 투명도(0.6) — 닿는 순간 한 덩어리가 되면 공격. 띠는 가운데 줄에서 양옆으로(진행 막대처럼 한쪽 끝부터 차지 않음), 원은 가운데부터 |
| 예고 외곽선 = 채움(0186) | `render/fx.rs`(TELE_RING·fill_ring·fill_poly·lane_outline·circle_pts, TELE_A 0.75) | 외곽선은 채움과 같은 색·같은 투명도의 2px 띠(어두운 밑띠 없음), 채움은 외곽선 안쪽까지만 자라 겹치지 않는다 — 다 차면 면 전체가 한 색 |
| 예고 색 하나(0187) | `render/fx.rs`(TELE_RGB), `i18n/`(h_parry_d·h_enemy_d) | 예고는 모두 붉은 계열. 받아칠 수 있는지는 모양으로 — 띠는 받아칠 수 있고, X가 있는 원은 피한다 |
| 예고가 다 찬 채로 0.1초(0188) | `tuning.rs`(TELE_FULL_HOLD), `enemy/mod.rs`(tele_progress), `render/fx.rs`(TELE_A 0.6·TELE_BASE_A 0.08) | 예고는 공격 0.1초 전에 다 차고 남는다(전엔 다 찬 그림이 한 프레임도 안 그려졌다). 공격 시각은 그대로 |
| 다 맞춘 마무리·즉시 강타·받아치기(0189) | `tuning.rs`(FULL_BEAT_DAMAGE·PARRY_COOLDOWN 0.3·PARRY_THREAT_*), `player/attack.rs`(full_beat), `moveset.rs`(heavy_of 활성 0초부터), `player/mod.rs`(threat·queue_due), `world.rs`(parry_threat) | 이음을 다 맞춘 마무리 타 피해 +1. 강타는 뗀 다음 틱에 맞는다. 받아칠 위협이 90px 안이면 창 전 눌림도 박자를 기다리지 않고, 받아치기 대기는 박자보다 짧게 |
| 길의 꽃잎·빛 건너가기·옅은 예고(0190) | `world.rs`(Story::petals·Cue::Trail·petal_tick), `field.rs`(petal_road), `cutscene.rs`(Step::Gloom 빛 보간), `render/fx.rs`(TELE_A 0.45) | 오프닝이 보리 공터 앞 길에 꽃잎을 하나 더 남긴다("이 길로 갔다"). 물든 것의 등장에서 빛이 Naïl에서 그쪽으로 0.9초에 건너간다. 예고 투명도 0.45 |
| 타격 피드백·강타 보상(0168) | `tuning.rs`(KICK_*·BEAT_*·HEAVY_PERFECT·WALL_SLAM_*·CHARGE_PULL_*), `combat.rs`(Feel::kick), `moveset.rs`(heavy_of), `player.rs`(on_beat·combo_beats·perfect), `enemy.rs`(slam), `world.rs`, `render.rs`(draw_enemy 진동·눌림, 킥), `sfx.rs`(ChargeUp·HitTick) | 히트스톱 5/9/13f, 맞은 적 진동·눌림, 맞히면 전진 멈춤 + 카메라 킥 2/3/4px, '틱'. 강타 피해 3·경직 +0.5·넉백 ×1.7 → 벽 쿵 +1, 콩이 등딱지 깨기, 모으는 동안 소리·웅크림·먼지. 박자 타 덤, 이음 다 맞춘 마무리 ×1.25, 다 모인 직후 뗀 강타 +1 |
| 코드 건강(0169 R1~R4) | `sfx.rs`(Queue·flush), `world.rs`(step 단계 메서드·enemy_down·Inventory·Story·RunStats·Hazards·Juice), `render/`(아홉 모듈), `app/`(pause·settings·album·title, start 넷으로), `scenario.rs`(통째 시험) | 로직은 오디오 장치를 모른다 → 시나리오 37개를 600틱씩 돌리는 시험. 동작 변화는 적 쓰러짐 손맛 통일뿐 |
| 코드 건강(0169 R5~R8) | `enemy/`(mod·melee·ranged·boss, `Ctx`), `i18n/`(mod + 언어 열하나), `tools/test/smoke.js`·`smoke-web.yml`, `equipment.rs`(발톱 상수), `profile.rs`·`prefs.rs`·`suspend.rs`(고정 샘플 시험), `tools/art/legacy/`, `build-android.yml`·`build-ios.yml`(main만), `render/actors.rs`(모모 웅크림) | 브라우저 연기 시험이 main push마다 돈다. 동작 변화는 모모 모으기 웅크림 1px뿐 |
| 추상화 깊이(0170 R9~R12·R14) | `player/`(attack·burrow·momo), `shade.rs`, `world.rs`(Story 비공개·StorySeed·beat, strike_feel), `enemy/`(receive·Struck·tongue_reaches), `bosses.rs`, `characters.rs`, `art.rs`(Portrait·Face) | 적이 "맞으면 무슨 일"을 정하고, 보스·캐릭터는 표 한 줄. 동작 변화 없음 |
| Android 키 반복(0171) | `third_party/miniquad`(MainActivity.java·QuadNative.java·android.rs), `input.rs` 테스트 | 패드 버튼을 누르고 있으면 반복 이벤트가 새 누름으로 들어와 땅파기·강타를 못 모았다 → repeat 플래그를 넘긴다. 실기 확인은 사장 |
| 터치 오버레이(0172) | `input.rs`(TouchKind·overlay·any_edge), `characters.rs`(Icon·touch), `render/hud.rs`(draw_touch_icon) | 장치가 터치일 때만 보이고 패드·키를 만지면 사라짐. 버튼은 픽토그램(캐릭터마다). 안내 글은 동작 이름 |
| 저널 새 단장(0173) | `journal.rs`(visible 순서·Cat::color·mobs3·heavy·heavy2·stat::HEAVY), `app/pause.rs`(draw_journal·draw_reward_icon), `app.rs`(Tally 10), `i18n/`(8키 × 11), `assets/fonts/NailCJK-*` | 받을 것부터, 갈래 띠·상태·진행 막대·보상 아이콘·받기 상자. 도감 15종에 맞춘 목표, 강공격 목표 둘 |
| 가장 깊은 곳(0162) | `adventure.rs`(Place::Deep·Transition::EnterDeep·enter_deep), `world.rs`(Deep·Knot·Pull·deep_tick·deep_hit), `tuning.rs`(DEEP_*), `render.rs`(draw_deep·draw_knot·draw_thread·draw_deep_bar), `cutscene.rs`(halmae_meet), `app/stage.rs`(DeepIntro·DeepDone·DeepSleep) | 콩이를 이기고 출구를 밟으면 내려가는 전환으로 지하 130 m 한 방: 할매(때릴 수 없음) + 매듭 셋(체력 6, 강공격 두 배) + 3.2초마다 당기기(황금 점선 예고 0.9초, 받아치면 끊김, 걸리면 1.3초 감기고 가까운 매듭이 다시 조여짐). 세 번 감기면 실에 잠겨 쉼터 모닥불에서 깸, 셋 다 끊으면 반쪽/참/모모 엔딩. 개발 → "가장 깊은 곳" |
| 얇은 장면 채우기(0163) | `cutscene.rs`(tainted_meet_steps·deep_sleep·momo_flee), `world.rs`(Cue::Vanish·Wrap, deep_release_fx), `render.rs`(draw_deep 놓아주기), `app.rs`(AfterCut::Respawn) | 대장·도토·콩이의 등장을 모모와 같은 문법으로(음악 끊김·어둠·팬·'???' 카드·울림), 모모는 꽃잎 속에 달아나 굴로 파고들고, 할매는 셋 다 끊기면 실이 풀리며 흰 꽃잎·빛·눈을 뜬다(3.4초), 세 번 감기면 어둠이 조여 오는 장면 뒤 쉼터에서 깬다 |
| 오프닝의 모모(0164) | `cutscene.rs`(opening, Cue::Eyes·Leave), `world.rs`(petal_at·petal_tick), `app.rs`(도감 '???'), `profile.rs`(key::PETAL) | 어둠 속 눈빛 → 걸어 나옴 → '???' 카드 → 덮쳐 한 방(피해 없음) → "…아니야." → Naïl을 엄마로 착각, "깊은 데로 가지 마. 실이… 들려." → 사라지며 시든 꽃잎을 남김 → 1초 침묵 → 포포가 굳는다. 꽃잎을 밟으면 토스트 + 도감 모모 칸이 '???'로 선다. 건너뛰기는 모모 앞에서 멈춘다(`Step::Checkpoint`, 한 번 더 누르면 끝까지) |
| 굴토끼 가족의 길(0165) | `biome.rs`(Silk), `terrain.rs`, `room.rs`(webs), `route.rs`(Warren·generate(seed, stage, warren)), `species.rs`(CLOVER), `enemy.rs`(Behavior::Clover·Thump·Gather), `world.rs`(cocoons·waves·thread_at·thump_at·Cue::Hatch), `cutscene.rs`(clover_meet·clover_returns), `village.rs`('j'), `journal.rs`·`equipment.rs`(SILK_KNOT), `story.rs`, `tools/art/critters.py` | 모모가 돌아온 뒤 셋째 길 보스 층이 둘(콩이의 문 / 굴토끼 옛 굴). 옛 굴은 흰 실 지대(흰 실 그물: 걸으면 느림, 발톱으로 끊김) 네 방, 끝에 토끼풀(발 구르기 충격파 + 실 그물 / 두 번 차기 / 내려앉기 / 반 아래 품기·실 한 가닥, 아기들의 고치는 못 때림). 이기면 고치가 풀려 가족이 마을로(모모 자리 곁), 저널 "가족" → 흰 실 매듭, 에필로그 한 줄. 개발 → "토끼풀"·"실타래 굴: 흰 실" |
| 패링 | `player.rs`(parry_dir), `world.rs`(parry_feedback), `enemy.rs`(parryable) | 스윙 첫 0.12초 앞쪽: 돌진 경직, 투사체 반사, SP +4(docs/decisions/0020). 창이 열린 뒤 0.45초는 새 창 없음(연타 방지), 성공하면 바로(0038). 곧게 오는 것(돌진·투사체·혀)만 받아치고 둘레 공격(내려앉기·튀어나오기·구름·돌)은 못 받아친다 — 예고가 황금 띠·점선 ↔ 진홍 고리 + ✕로 갈린다(0160) |
| 스테이지 고리 | `adventure.rs`, `camp.rs`, `route.rs`, `dungeon.rs`(Params), `app/stage.rs` | 필드 → 공터 보스 → 쉼터 → 길 지도(층 3 + 보스, 엇갈리지 않는 갈래, 다음 층만 보임) → 굴(굴·둥지·저장고·샘·보스) → 다음 쉼터. 쉼터: 체력 가득·저장 고리·포포 가게(씨앗)·보리·빈 자리, 공격 버튼 = 말 걸기. 쓰러지면 쉼터, 길은 새로. 단위 테스트(길 규칙 3, 고리 2)(docs/decisions/0030, 0031) |
| 마을 | `village.rs`, `adventure.rs`(World::village, Place::Village), `render.rs`(큰 나무·꾸미기·할매), `app/stage.rs`(꾸미기 가게·할매·뿌리 길) | 튜토리얼 뒤 시작·엔딩 뒤 돌아오는 허브. 큰 나무 잎 = 깬 횟수, 포포 꾸미기 가게(마을 씨앗 6가지), 보리·할매(실뜨기)·빈 자리(0045) |
| 모모 보스(세 번) | `enemy.rs`(Momo·Under·Pop), `species.rs`(MOMO), `dungeon.rs`(Params::boss), `adventure.rs`(MomoIntro·MomoBeaten), `app/stage.rs`(momo_beaten), `cutscene.rs`(momo_meet·momo_flee·momo_returns), `tools/art/critters.py`(MOMO_BLOOM) | 첫 길 끝방. 만날수록 한 수씩(뛰기·차기 → 굴 숨기 → 이어 뛰기), 쓰러지면 그 런은 보통 무리. 이길 때마다 빈 자리 꽃잎, 세 번째에 돌아와 마을 그루터기에 앉음(참 엔딩 조건 `momo`). 보스 막대를 화면 위로(0046) |
| 도토 보스(한 번) | `enemy.rs`(Doto·doto_next·Bury), `species.rs`(DOTO), `world.rs`(Mine·mines), `render.rs`(draw_mine), `adventure.rs`(DotoIntro·DotoBeaten), `app/stage.rs`(doto_beaten·큰 나무 독 발톱 줄), `cutscene.rs`(doto_meet·doto_returns), `tools/art/critters.py`(DOTO·DOTO_BACK), `portraits.py`(칸 30~32) | 둘째 길 끝방. 도토리 부채꼴(패링으로 되받기) → 높이 뛰기 → 도토리 묻기(발밑 + 둘레, 고리 둘, 파내기·굴로 넘김), 반 아래면 수가 늚. 이기면 씨앗 자리를 기억(`doto_memory`, 참 엔딩 조건 둘째), 마을 그루터기 밑. 큰 나무에서 독 발톱 깨우기(120, 런마다 가방에), 저널 목표 둘(0052) |
| 실의 꿈(0055) | `dream.rs`(보스 넷·열림·기록 키), `app/dream.rs`(고르기 창·꿈 싸움·깨어나기·HUD), `village.rs`(X), `adventure.rs`(Interact::Dream), `render.rs`(실 고리), `world.rs`(dream: 떨어뜨리지 않음) | 마을 할매 곁 실 고리에서 이긴 길의 주인과 빈 방에서 다시 싸움(모모는 세 번째 모습), 가장 빠른 기록·★(안 맞고 이김), 넷 다 이기면 이어서 꾸기, 얻는 것 없음, 저널 둘 |
| 콩이 보스(한 번) | `enemy.rs`(Kongi·Guard·kongi_next·shell_hit·break_guard·on_parried), `species.rs`(KONGI), `world.rs`(등딱지 튕김·열기), `player.rs`(recoil), `adventure.rs`(KongiIntro·KongiBeaten), `app/stage.rs`(kongi_beaten), `cutscene.rs`(kongi_meet·kongi_returns), `tools/art/critters.py`(KONGI)·`portraits.py`(칸 35~37) | 셋째 길 끝방. 구르기(벽에 튕기고 어질어질) ↔ 웅크려 버티기(발톱은 튕기고 바로 굴러 옴 — 패링 거울), 솟구치기·드릴로 등딱지 열기, 패링하면 구르기 멈춤. 이기면 바위 발톱(런마다 가방에), 마을 바위 곁, 저널 "깊은 곳의 문", 도감 목록 넘기기(0054) |
| 지도 그림(0062·0063) | `terrain.rs`(굽기·장식 자리·흙길), `render.rs`(구운 지도 + 바뀌는 칸), `dungeon.rs`(shape_room·KEEP) | 장소가 바뀔 때 지도를 한 장으로 굽는다: 잡음으로 물결치는 둥근 벽 윤곽, 3/4 벼랑(지층·뿌리·늘어진 잎)과 윗면(덤불·뿌리·돌), 바닥 큰 띠·반대 재질 얼룩·던전 흙길·그늘, 무리 지은 장식. 던전 방은 모서리·가장자리 혹·바위 무리로 굴처럼(문 앞 길·적 자리 보호, 이어짐 검사). 마을 큰 나무는 깨울 재주가 있으면 빛난다(0061). 굽기는 `terrain::Baker`로 프레임마다 12ms씩 나눠 하고 그동안 화면 검정·월드 틱 멈춤, 최근 장소 세 장은 남긴다(0068, 브라우저 가장 긴 프레임 133~150ms → 33ms) |
| 모모 플레이어블(0056) | `equipment.rs`(Character::Momo·WeaponKind::Kick·뒷발), `moveset.rs`(KICKS), `player.rs`(kit·Hop·Chain·stomp), `tuning.rs`(HOP_*·CHAIN_*), `app/pick.rs`(누구와 내려갈까), `app/stage.rs`(뿌리 길·reach_deepest), `cutscene.rs`(ending_momo·플레이어 배우), `illust.py`(momo_deep), `render.rs`(draw_momo_player) | 모모가 돌아온 뒤 마을 뿌리 길에서 Naïl/모모를 고름. 같은 버튼에 뒷발 3타·깡충(무적)·이어 뛰기(세 번 밟기), 발톱은 줍지 않음. 깬 수·실뜨기는 캐릭터마다, 모모 런은 모모 보스 없음, 가장 깊은 곳 → 모모 장면(`momo_deep`, 엔딩 깃발과 따로), 포포·할매 한마디, 저널 "꽃잎을 따라", 앨범 그때 10장(지금 11장) |
| 작은 것들(0053) | `camp.rs`(z), `cutscene.rs`(susu_meet·Portrait::SUSU), `app/stage.rs`(수수 말 걸기), `illust.rs`·`tools/art/illust.py`(doto_memory), `knots.rs`(6~10), `story.rs`(TalkDoto·진행 줄), `tools/art/critters.py`(SUSU)·`portraits.py`(칸 33~34) | 첫 쉼터의 땅강아지 수수가 새싹 발톱을 만들어 줌(런마다 가방에, 저널 "파는 손"), 도토 기억 일러스트(앨범 그때 9장, 지금 11장 5×2 굴리기), 실뜨기 10단계(걸음·보스 체력·패링 창·굴파기 대기·지렁이), 진행을 따르는 이웃 말 7줄 |
| 반딧불·큰 나무 재주 | `talents.rs`, `app/stage.rs`(bank_glowbugs·update_tree·draw_tree), `player.rs`·`world.rs`(재주 배율), `adventure.rs`(Interact::Tree), `sfx.rs`(드릴 소리 셋) | 쉼터·런 끝에 반딧불을 마을로. 마을 큰 나무에서 자리 넷 × 갈래 둘(굴파기·패링·드릴·먹기), 깨우기는 반딧불, 바꿔 끼기는 공짜(0047) |
| 임시 그림 다듬기 | `tools/art/portraits.py`(칸 12~17), `tools/art/illust.py`(bands, momo_bloom), `cutscene.rs`(Portrait::MOMO·HALMAE·MOM) | 돌아온 모모·누룩 할매·엄마 초상화, 일러스트 띠 경계 2×2 섞기, 모모 일러스트 몸·눈(0049). 지금은 나노바나나가 대신함(원본 없을 때만) |
| 작은 정리(0051) | `app.rs`(상태 탭·도감 쪽), `story.rs`(TalkBori·TalkMomo), `portraits.py`(털빛 초상화, 12칸 줄), `illust.py`(큰 나무 가지) | 상태 탭에 재주, 대화창 Naïl 털빛, 도감 이야기·공격·요령 쪽(확인으로 넘김), 진행을 따르는 보리·모모 말, 큰 나무 가지. 초상화·일러스트는 지금 나노바나나가 대신함 |
| 초상화 v4(0070·0071) | `tools/pixel`(점 도구·편집기), `tools/art/portraits.py`(fur_clumps·silhouette_tufts, 기본 v4) | 털 인물(Naïl·엄마·보리·모모·도토·포포)에 털 뭉치 경계·크기 섞인 실루엣 삐침·작은 하이라이트·빛 쪽 외곽선 한 단, Naïl 원통 목도리·평평한 발톱·정수리 한 가닥. 대화창에서 헤드리스 확인. 지금은 나노바나나가 대신함(칸 4 그림자 말고, 원본 없을 때만) |
| 일러스트 바탕(0072·0073) | `tools/art/illust.py`(set_style·SCENE_STYLE·pastel_bg·ambient_tint), `tools/art/sources/`, `tools/pixel/pxl.py`(pixelate --cel) | 그때 열 장 모두 v4(콩이의 문은 0085 실루엣 방식): 여섯 장(흙더미·큰 나무·마지막 꽃·엄마 굴·보리·모모)은 파스텔·수채·유화(CC0·퍼블릭 도메인) 바탕을 도트화, 땅속·꿈 네 장은 v4 규칙만. 지금은 나노바나나가 대신함(원본 없을 때만) |
| 저널 | `journal.rs`, `app.rs`(Tally·draw_journal), `app/stage.rs`(sync_journal·claim_journal·물웅덩이), `village.rs`(자리 7~9·W), `equipment.rs`(장신구 8), `tools/art/nail.py`(털빛 3) | 런을 넘어 남는 목표 38개(0048 때 31개, 보스·꿈·모모 등으로 늘어남)(이야기·싸움·탐험·이웃·마을), 앞 목표 뒤에 보임, 받기로 반딧불·씨앗·저널 전용 꾸미기 3·털빛 3·새 장신구 3(0048). 장신구는 받으면 가방에·런마다 들고 시작, 받은 뒤 보상이 어디 있는지 표시(0050) |
| 오늘의 굴 | `daily.rs`, `adventure.rs`(camp_start_seeded), `app.rs`(TitleItem) | 날짜(UTC) 시드, 첫 쉼터에서, 가장 먼 쉼터·완주 기록, 타이틀 줄에 날짜·기록, 한 달 넘은 기록 지움(0044) |
| 실뜨기 | `knots.rs`, `enemy.rs`(max_hp·windup·apply_knots), `world.rs`(knots), `app.rs`(begin_run·KnotPick) | 첫 클리어로 1단계, 가장 높은 단계로 닿으면 다음 단계. 시작할 때 고르기. 매듭: 적 체력 ×1.25 · 예고 ×0.8 · 산딸기 ×0.6 · 가게 ×1.5 · 먹기 대기 ×1.6(0043) |
| 런의 끝 | `tuning.rs`(FINAL_STAGE), `route.rs`(is_final), `adventure.rs`(AdvEvent::Deepest), `app/stage.rs`(reach_deepest) | 필드 + 길 3개, 셋째 길 보스 칸 = 가장 깊은 곳 → 반쪽/참 엔딩(조건 깃발) → 타이틀, 클리어 수 기록, 반쪽 엔딩 뒤 포포 한마디(0042) |
| 기록·다회차 | `profile.rs`, `story.rs`, `app.rs`(start·on_death·album·설정), `web/index.html`(nail_save), `player.rs`(resist) | 깃발 + 수 기록(웹 localStorage·데스크톱 파일·Android 앱 폴더), 튜토리얼 뒤 새 런은 바로 필드·보리 뒤엔 대장 없음, 런 사이 한마디(가장 구체적인 줄·한 번), 도감 유지, 앨범(타이틀), 포포의 응원(20%+2%/쓰러짐, 최대 80%), 기록 지우기(0041) |
| 컷씬 일러스트 | `illust.rs`, `cutscene.rs`(Step::Illust·Narrate, cut_to, 이야기 장면), `render.rs`(draw_illust), `tools/art/illust.py` | 2배 밀도 한 장 그림(기본 640×360, 패닝 장면은 더 큼) + 느린 패닝 + 입자, 내레이션 띠. 처음 8장(0039) → 지금 11장(+도토 기억 0053·모모 깊은 곳 0056·콩이의 문 0085), 모두 이야기 컷씬에서 나오고 앨범에 모인다. 개발 "이야기 일러스트"는 바로 보기용. 그림은 11장 모두 나노바나나(0125~0136), 내레이션 아홉 언어(0037, 0039) |
| 튜토리얼 보스 | `enemy.rs`(Chief), `species.rs`(CHIEF), `field.rs`(공터), `tools/art/chief.py`, `render.rs`(보스 막대) | 들쥐 대장 보리: 돌진 ↔ 뛰어 찍기, 반 아래면 생쥐 떼, 공격 중 슈퍼아머, 벽에 박으면 2.2초 틈. 32×32 그림, 초상화 3, 처치 컷씬 → 쉼터의 이웃. 헤드리스로 공터 잠금·막대·처치 컷씬·쉼터·가게·길 지도 확인(docs/decisions/0032) |
| iOS 빌드 1단계(0086) | `.github/workflows/build-ios.yml`, `ios/Info.plist`, `ios/icons/`, `profile.rs`(iOS 저장 자리) | macOS 러너에서 `aarch64-apple-ios` 빌드 → 서명 안 한 `.ipa` 아티팩트. 실기 실행은 미확인. TestFlight까지 하기로 했으나 계정·서명·iOS 패드는 v0.6.x 사람 몫(gilrs, 0232) |
| iOS 게임패드(0288) | `src/input/ios_pad.rs`(GCController 읽기·연결 알림), `src/input.rs`(`PadFrame`·`pad_frame_actions`, iOS `read_gamepads`·`capture`, 첫 장치 터치), `Cargo.toml`(iOS는 gamepads 빼고 objc-rs), `ios/Info.plist`(`GCSupportsControllerUserInteraction`·`GCSupportedGameControllers`), `build-ios.yml`(GameController 링크 확인) | 패드 버튼·D패드·스틱 둘을 다른 플랫폼과 같은 짝으로. 진동은 없음(Core Haptics). 실기 미확인 |
| 앱 아이콘(0087) | `tools/icons/make_icons.py`, `android/res/mipmap-*`, `Cargo.toml`(res·icon), `build-android.yml`(application-icon 검사) | iOS·Android 아이콘(그림은 0123에서 큰 나무·뿌리 실루엣으로 바꿈). Android는 옛 mipmap + 적응형(8+). CI가 APK에 아이콘이 없으면 실패 |
| 솟구치기·마무리 타(0090) | `tuning.rs`(EMERGE_*·CLAW_*), `moveset.rs`, `world.rs`(emerge_push·충격), `sfx.rs`(Impact) | 첫 바깥 판정 2·3("숨는 용도", "그저 그렇다") 뒤: 솟구침 반지름 22·피해 2(0158부터 톡 1·모으면 2)·넉백 340 + 반지름 44 밀쳐내기(잡몹만), 두 겹 고리·쿵. 마무리 타 넉백 ×1.35~1.45, 멈춤·흔들림↑, 충격 고리·쿵. 단위 테스트(밀쳐내기) |
| HUD·퀵 슬롯(0091) | `render.rs`(hud_plate·draw_quick_slots·draw_hud_bars), `items.rs`(Bag::take·flash) | 바탕판 셋·테두리 글자, 게이지 34px, 퀵 슬롯 22px·아이콘 2배·고른 칸 금빛 2px, 다 쓰면 가진 다른 것으로 저절로 + 1.2초 깜빡임(쓰러져 지렁이가 쓰여도). 가게 창 밑 HUD 숨김. 단위 테스트 |
| 화면 × 아홉 언어 점검(0089) | `ui.rs`(check, F3), 헤드리스 순회 | 넘침·겹침·잘림 검사기, 가게·꾸미기·실뜨기·조작·도감·저널·가방·상태·큰 나무·튜토리얼 힌트·말풍선 고침, 스페인어·러시아어 몇 줄 줄임 |
| 인트로·웹 로딩(0092) | `app.rs`(draw_intro), `loading.rs`(prefetch·bytes·texture·image·step), `art.rs`·`sfx.rs`(files), `main.rs` | 인트로 바탕 = 어둠 아래 타이틀 그림(줄마다 걷힘). 시작 파일 44개를 한꺼번에 받고 파일마다 막대: 지연 70ms·9Mbps 흉내에서 7.7초 → 4.4초 |
| 튜토리얼 아이템 단계(0093) | `tutorial.rs`, `world.rs`(start_eating, toast_eat_full) | 저장 지점에서 체력이 가득 차 막히던 것: 단계 동안 한 칸 비우고 산딸기를 둔다, 가득할 때 먹으면 알림 |
| 잠긴 문(0094·0096~0099) | `render.rs`(draw_root_gate·빛 패스), `sunny.rs`(FENCE_H·FENCE_V), `room.rs`(door_anim·tick_doors), `world.rs`(열릴 때 실 풀림) | 팩 나무 울타리 두 겹(가운데 칸만: 남북 39,2 · 동서 40,3, 가로대가 벽에서 벽까지, 팩이 없으면 물든 뿌리) + 가로대를 감는 보라 실, 0.35초에 솟아 닫히고 0.5초에 가라앉으며 실이 풀린다, 어둠 속에서도 실이 빛남 |
| 어둠 지도·야광버섯·그림자(0095·0100) | `render.rs`(dark_rt·cut_material·light_sources·draw_cast_shadows·draw_mushrooms), `art.rs`(light), `biome.rs` | 빛 자리마다 어둠을 빼는 렌더 타깃, 버섯 빛 64px·세기 0.28(은은하게 넓게), 심층 버섯 14%·뿌리 지대 4%, 빛 반대쪽으로 눕는 그림자 |
| 문 입구의 야광 표지(0260) | `render/lights.rs`(`doorway_lamp_positions`·`light_sources`·`draw_world_lights`) | 문짝 두 칸을 입구 하나로 묶어 안쪽 길가에 작은 야광버섯을 두고, 그 자리를 어둠 지도·그림자 광원으로 공유 |
| 해·모닥불 그림자(0102~0106, 시험) | `render.rs`(draw_sun_shadows·shadow_dir·sun_shear·silhouette_material, draw_sorted의 sun), `sunny.rs`(stamp_sun_shadow), `terrain.rs`(Baker::fires), `tuning.rs`(SUN_SHADOW_*·FIRE_SHADOW_*·DECOR_LIFT_*) | 서 있는 것의 모양을 발 줄 축으로 눕혀 렌더 타깃에 모아 한 번에 얹는다. 밝은 곳은 해(오른쪽 아래), 모닥불 곁은 불 바깥쪽(150px, 멀수록 길게, 불이 아래면 더 길게 0104, 어두운 곳은 바깥으로 옅게). 모닥불 돌은 돌만 키운 모양(뒤쪽은 짧게, 0105). 그림자 패스는 몸만(빛·표시·반투명·바닥 것 제외, 밝은 곳은 타원 그림자 끔, 0106). 구운 꽃·조약돌·풀포기는 높이 비율만큼 짧게 |
| Naïl·포포·모모(돌아옴·물듦)·보리(돌아옴·물듦)·누룩 할매·엄마·도토(돌아옴·물듦)·수수·콩이(돌아옴·물듦) 초상화 나노바나나(0107~0122, 이웃 그림자 칸 4 말고 모두) | `tools/art/sources/ai/*.png`, `tools/art/ai_portraits.py`, `tools/art/portraits.py`(sheet), `docs/art/nano-banana-prompts.md` | 표정 원본(✦는 `strip_logo.py`가 원본에서 지움, 0133) → 배경 투명·88×88·한 팔레트(눈 8색 따로)·털빛 셋(주둥이·발톱은 자리로 지킴). 포포: 틀 맞추기(높이 92%)·채도 높은 색 따로. 모모: 검은 선 → 자두빛, 틀 1.22(귀 끝을 칸 맨 위에, 가슴을 칸 아래로), 가슴이 지워지지 않게 아래 끝 번지기 끔. 물든 모모: 같은 틀, 실은 굵게·위로, 눈은 선명한 초록으로 고쳐 그림, 흰빛은 보랏빛으로 물들임. 보리: 시트를 통통하게 고쳐 그림, 틀 그대로. 들쥐 대장: 보리를 고쳐 그림, 눈 팔레트 안 뗌(보라 기운 털), 빨간 눈 밝게. 할매: 시트의 둥근 얼굴 판으로 표정 짝, 둘러싸인 배경 틈 지움. 엄마: Naïl 초상화를 함께 넣고 털을 짙고 매끈하게, 앞발은 따로 고쳐 그림. Naïl 결의: 덜 표독스럽게 다시 그림, 팔레트를 얼려 다른 칸은 그대로. 도토: 시트에서 조끼·보라 꽃·리본 빼고, 몸이 잘린 줄까지만 써 배 구멍 막음. 물든 도토: 도토를 고쳐 그림, 호박색 눈 밝게. 수수: 생김새 글을 새로 쓰고 삽발을 칸 아래에. 콩이: 3/4 모습 기준, 토끼 귀가 아닌 뾰족한 귀. 물든 콩이: 하늘빛 눈 밝히기, 배경색 잡기를 튀는 점에 강하게. |
| 앱 아이콘: 큰 나무·실에 얽힌 뿌리 실루엣(0123) | `tools/icons/make_icons.py`(`art`), `ios/icons`, `android/res/mipmap-*` | 64칸 코드 그림, 금빛 원 앞 나무 + 보랏빛 앞 뿌리 + 뿌리 다발을 묶는 실 고리 둘. 일러스트에서 자른 것과 견주어 이것을 유지(48px에서 읽힘) |
| 나노바나나 일러스트(0125~) | `tools/art/sources/ai/illust/*.png`, `tools/art/ai_illust.py`, `tools/art/illust.py`(main) | `great_tree`·`mother_burrow`(실을 지운 자리에 맨 나무껍질을 그리게 해 집 장면에서 실 제거)·`bori_freed`(물든 모습 그림을 빼고 시트대로 다시 그림)·`momo_bloom`(구도 그림을 빼고 비율을 글로)·`halmae_deep`(Naïl을 대화창 위로)·`last_bloom`(이웃 넷을 패닝 끝 대화창 위로)·`sprout`·`molehill`·`doto_memory`·`momo_deep`(작은 모모의 색은 `FOCUS` 팔레트, 0135)·`kongi_door`(0136)·타이틀 바탕 `title`(0137, 작은 캐릭터는 `FOCUS` 자리에서 어두운 선도 지킨다). 컷씬 일러스트 열하나 + 타이틀 모두 나노바나나. ✦ 로고는 원본에서 한 번 지운다(`tools/art/strip_logo.py`, 흰색 얹기 되돌리기, 0133). 게임 칸마다 가장 흔한 색 + 채도 높은 색은 색상별 팔레트·칸 문턱 15%(작은 빨간 눈을 지킨다). |
| 웨이브 | `world.rs`, `scenario.rs` | 지금은 개발 시나리오(아레나·웨이브 3부터)에서만. 적을 다 잡으면 1.2초 뒤 다음 웨이브(1C+1S → 2C+1S → 2C+2S → 3C+2S). 명세엔 없지만 5분 플레이 판정을 위해 넣음 |
| 리팩터링 R15~R18(0230) | `app/after.rs`(After·ORDER·Gate·Do), `app/flow.rs`(character·veteran·first/First·fall/Fall·back_to_village), `world.rs`(Hazards::clear_fight·clear_all·place_cocoons, tick_player → player_rumble·player_events·drill_fx), `art.rs`(frame·BigSheet::run4·CHIEF·Art::chief·has_run·run), `render/help.rs`(PicCtx·pic_*), `tools/art/sprite_ai.py`(sheet4·silhouette·lum·ramp), `tools/art/check_rebuild.py` | 동작은 그대로. 고친 것 둘: 장소를 옮길 때 지뢰·충격파도 치운다, `doto.png` 재현(색표 접기를 다수결 뒤로). 앱 흐름 시험 11 |

확인한 것: 데스크톱(Xvfb) 실행 캡처로 렌더 방향·공격 반원·굴파기·히트박스 표시, 헤드리스 Chromium으로 웹 빌드 로드·입력·콘솔(mismatch 없음). 확인 못 한 것: 판정 2·3 다시(0090 뒤), 데스크톱 실기 패드, 소리의 실제 느낌(컨테이너에 오디오 장치 없음).

## 사람이 할 일 (다음 세션 전)

### v1.1.0 "2장, 뿌리 문 너머" 출시 PR(사장 2026-12-26 "1.1.0 출시 PR 준비해 줘")
- [x] 버전: Cargo 1.1.0·version_code 107·`Cargo.lock`, `docs/releases/v1.1.0.md`(새 그림·Windows 입력기 줄을 더함), 공식 페이지 두 언어(최신 판·소식 한 줄 — 가장 오래된 v0.6.22 줄을 뺌), 사이트맵 날짜, Epic 소개 글 2장 문단(숨은 굴은 네 지역에만)
- [x] 릴리스 노트·공식 페이지·상점 글의 수를 코드와 맞춰 봄: 들판 5곳·숨은 굴 4·무기 16·주인 5·주인 장신구 5·발자국 25(`Cat::Wild`)·실의 꿈 5(`dream::KEEPERS`)·업적 10(`ACH_` 40 가운데 2장 몫)·도감 17(`FIELD_BESTIARY`, 1장 18과 더해 35)·등불 5·장면 그림 11
- [ ] 사람: PR `release/v1.1 → main` Merge → `deploy-web`의 `web-production` 승인(브라우저에서) → Release `v1.1.0`·운영 웹 버전 글자 확인. 소식 줄·릴리스 날짜는 2026-12-26으로 적었다 — 다른 날에 합치면 공식 페이지 두 언어·사이트맵의 날짜를 고친다
- [ ] 사람: 상점 — Epic 빌드 올리기(store-deploy)·content notes·패치 노트·소개 글의 2장 문단·**업적 10개와 총 XP 1,000 → 1,500**(0479), MS Store·토스 1.1.0 글(`docs/msstore`·`docs/toss`의 초안)
- [ ] 사람: 실기 — 휴대폰(APK·웹)과 PC에서 2장을 처음부터 한 번(타이틀에서 이어한 판으로도, 0474), 한글 입력기를 켠 Windows에서 창 모드·전체 화면·다른 창에 다녀온 뒤(0483)

### 공식 페이지 다시 짜기 — 땅속과 땅 위가 한 게임(2026-12-30, 사장 "2장이라는 표현 없애줘 … 원래 그런 볼륨이었던것 처럼", 0499)

- [x] 두 페이지에서 "2장"·"Chapter 2"를 뺐다. 위 막대 싸움 · 땅속 · 땅 위 · 이웃들, 첫 화면 아래 "한눈에" 띠(4개 지대 · 5개 지역 · 4명 · 35종 · 11개 언어), 이야기 셋째 문단(뿌리 문), 싸움에 함께 치기
- [x] 땅 위 구역을 길·쉼터 바로 뒤로 옮기고 이끼빛 층(`.layer-field`)으로 — 지역 다섯 + 포포의 지도 + 세 장(함께 치기·나룻배·지역의 주인), 깊이 눈금에 "뿌리 문 너머"
- [x] 이웃들에 "땅 위에서 만나는 이들" 일곱(초상화 `make_images.py`), 걷는 띠에 라미·미루·하미, 더 있는 것·소리·출시·묻는 것에 한 줄씩
- [x] 확인: 배포본을 띄워 두 언어 × 1440·720·390·320px 넘침·깨진 그림 없음. 실제 배포된 페이지는 아직 안 봤다(main에 들어가야 나간다)
- [x] `docs/releases/v1.1.0.md`에서 "2장,"·"Chapter 2:"를 뺐고, 소식 칸은 부제 머리의 장 번호를 떼고 보여 준다(`site.js unchapter`)
- [ ] 사람: GitHub의 Release v1.1.0 본문을 같은 글로 바꾸기(세션에서는 Release 쓰기가 막혀 있다) — 릴리스 페이지에 "2장"이 남아 있다
- [x] 낸 뒤 QA 넷(0499 붙임 1): 뿌리 문이 열리는 때 "이야기를 끝까지 풀면" · 영어 소식 줄은 제목까지만 링크 · 메뉴로 간 구역 제목이 위 막대에 안 가린다 · 장 번호 떼기는 쉼표·쌍점·띄어쓰기 뒤에만
- [ ] 사람: 소식 칸을 그대로 둘지(릴리스 기록이라 v1.1.0 줄은 남는다)

### v1.1.1 "긴 나룻배" 출시 채비 PR(2026-12-30 — 다른 세션이 옮겨 사장이 허용한 일감 "PR C: A와 B가 합쳐진 뒤 출시 채비(docs/release.md 절차)", 사장 "앞서 허용한 PR C(1.1.1 출시 채비)를 만들어서 열어 줘. 합치지는 마.")
- [x] 담은 것: #71~#77과 #79(긴 나룻배와 앉은 그림 0494·0496과 붙임 셋 · 물고기 떼 0495 · Android 설정 바꾸기 0497 · 선착 배와 곁에 세우기 0498). #78은 켜 보기 시험만이라 노트에 없다
- [x] 버전: Cargo 1.1.1·version_code 108·`Cargo.lock`, `docs/releases/v1.1.1.md`(개수 없이·개발 용어 없이), 공식 페이지 두 언어(최신 판·소식 한 줄 — 가장 오래된 v0.7.0 줄을 뺌), 사이트맵 날짜, Epic content notes·패치 노트 초안(`docs/epic/store-text.md` — Android 고침은 PC 글에 넣지 않았다)
- [x] main과 이음: `release/v1.1 → main`이 17곳에서 부딪쳤다(main은 스쿼시로 합쳐 와 갈래의 조상이 아니다). main `31392d3`의 tree가 갈래의 `f0ac1e4`(#70)와 같아 main에만 있는 내용이 없다 → 갈래에서 `git merge -s ours origin/main`으로 조상 관계만 이었다. **이 PR은 스쿼시하면 그 이음이 사라진다 — merge commit으로 합친다**
- [ ] 사람: 이 PR을 `release/v1.1`에 **merge commit으로** 합치기 → PR `release/v1.1 → main` → `deploy-web`의 `web-production` 승인 → Release `v1.1.1`·운영 웹 버전 글자 확인. 소식 줄·날짜는 2026-12-30으로 적었다 — 다른 날에 내면 공식 페이지 두 언어·사이트맵의 날짜를 고친다
- [ ] 사람: 상점 — Epic 빌드 올리기(store-deploy)·content notes·패치 노트, 캐러셀 `17-pond`(1.1.1이 나간 뒤), MS Store·토스 글은 이번에 쓰지 않았다(1.1.0 초안에 한 줄 붙여 낸다)
- [ ] 사람: 실기 — Android 폰에서 게임을 켜 둔 채 어두운 테마·글자 크기를 바꿔 보기(에뮬레이터로만 봤다), 못에서 배 타기
- [x] **v1.1.1 배포(2026-12-30, 사장 "응 합치고 배포해")**: #80을 merge commit으로 `release/v1.1`에(`5a368d6`) → PR #81 `release/v1.1 → main` 스쿼시(`d6af03c`, `build`·개발판 웹 연기 시험 통과 뒤) → Release `v1.1.1`(apk·PC 셋·ipa)·공식 페이지 v1.1.1 → main에서 `store-deploy` epic(run 52650927912, 사장이 Environment `store` 승인): Epic 아티팩트에 `1.1.1-d6af03c-windows`·`-macos`. 운영 웹은 `web-production` 승인 뒤에 나간다. 다음 판의 main 이음 절차를 `docs/release.md` 2번에 적었다

- [ ] 사람: 판정 — 개발 → 2장 시험 → "M9 배운 손: 부르기·가방에서 바꾸기(시험대)"(0471): 누가 왔는지 읽히는지, 필살기 대신 나가는 것이 억울하지 않은지
- [ ] 사람: 판정 — 개발 → 2장 시험 → "M9 등불: …" 다섯 줄 · "M9 배웅: …" 세 줄(0472): 빈 등불이 비어 보이는지, 말 걸기와 등불 버튼이 헷갈리지 않는지, 이야기의 결, 부른 배가 답답하지 않은지
- [ ] 사람: 판정 — 개발 → 2장 시험 → "M9 걷는 이: …" 세 줄(0475): 뿌리 문에서 고르기 창이 뜨는 것이 번거롭지 않은지, 푸른 짐 보따리가 읽히는지, 빈자리의 나일(나루의 낚시·둑의 디딤돌), 막힌 자리의 한 줄. 짐 보따리는 받은 그림(0490 — `camp.png` 칸 5)
- [ ] 사람: 판정 — 개발 → 2장 시험 → "M8 바람 너머: 여행자 셋의 짐"(0470): 줄에서 짐을 풀어 여행자에게 건네기, 걷는 지도의 소문 쪽지 셋

### v1.0.8 거리(0381, 사장 2026-12-10)
- [x] 강타 넉백에 벽에 박힘 — 빠른 몸은 `Room::sweep_circle`로 나눠 옮긴다(시험 `fast_knockback_never_lodges_in_a_wall`)
- [x] 어질어질 표시를 도는 별 셋으로(`draw_dizzy_stars`) — 처음 3×3은 너무 작아 5×5 + 테 + 반짝으로 다시(사장 "별 너무 작은 거 아냐")
- [x] PoE에서 배운 빛 셋(0383, 사장 "챕터2 범위가 아닌건 다 1.0.x") — 센 타·받아치기의 싸움의 빛 · 모닥불·야광버섯 아래 물에 비친 빛 · 토끼풀·무무 충격파의 화면 굽힘(정수 점, 흔들림 설정을 따른다)
- [ ] 사람: 판정 — 개발 → 도구 → "확인: 강타·벽·어질어질"
- [ ] 사람: 판정 — 개발 → "무무(물길 아레나)"의 꼬리 물결(화면 굽힘), 어두운 굴에서 강타(둘레가 잠깐 밝다)
- [x] 2차 QA(0387·0388, PR #46·#47)·3차 QA 공통(0389, PR #48)·웹 시작 안내(0385)도 이 판에
- [x] 실기기 확인 메모 "가격시 먼지 나는게 너무 시야를 가리는데?"(사장 2026-12-12) → 쓰러짐의 연기를 반쯤 비치게·0.47초로(0391)
- [ ] 사람: 판정 — 개발판에서 여럿을 쓰러뜨려 연기가 아직 가리는지
- [x] 실기기 확인 메모 "튜토리얼에서 첫 무기가 떨어지는 위치가 너무 가까워서 줍는게 스킵됨"(사장 2026-12-12) → 무기는 자석 거리 밖 88px(벽 앞에서 멈춤), 첫 허수아비는 80px(0392)
- [ ] 사람: 판정 — 새로 시작해 튜토리얼에서 무기를 걸어가 줍는지
- [x] 실기기 확인 메모 "아이템 획득 창이 화면 중앙이 아닌건" → 사장 "가운데로"(2026-12-12): 0388의 몸 피하기를 되돌려 늘 가운데 위(0393)
- [x] 실기기 확인 메모 "패링 성공했을때의 이펙트도 좀 과해"(사장 2026-12-12) → 반짝 터짐 반쯤 비치게, 고리 하나·불똥 다섯, 싸움의 빛은 센 타의 반(0394)
- [ ] 사람: 판정 — 개발판에서 받아치기를 몇 번 해 보고 아직 과한지, 너무 밋밋해졌는지
- [x] 실기기 확인 메모 "벽에 튕겼을때의 이펙트도 좀 위치가 어색해"(사장 2026-12-12) → 벽 쿵·콩이 굴러 박기 튕김의 고리·불똥·흙을 벽에 닿은 자리로, 불똥은 벽 바깥으로(0395)
- [ ] 사람: 판정 — 개발 → 도구 → "확인: 강타·벽·어질어질"에서 강타로 벽에 박기, 콩이로 굴러 벽에 튕기기
- [x] 사장 "그냥 강타 맞아도 벽꽝처럼 이펙트 보이는것 같아서"(2026-12-12) → 벽을 향한 빠르기만 세어, 벽을 따라 얕게 스치면 벽 쿵이 아니게(0396). 강타 자체의 충격(0168·0346)도 흰 고리·흰 불똥·흙덩이라 벽 쿵과 닮았다 — 모양을 가를지는 사장에게 물음
- [x] 사장 "바꾸기"(2026-12-12) → 벽 쿵은 흰 고리·흰 불똥을 빼고 벽에 닿은 자리에서 흙·돌 조각만 벽 바깥으로 튀게(0397)
- [x] 사장 "강타 이펙트가 벽꽝에 더 어울림.. 강타는 다른 효과"(2026-12-12) → 벽 쿵이 예전 센 타의 충격(흰 고리·충격 그림·흰 불똥)을 벽에서, 센 타(마무리·강타·솟구치기)는 흙빛 고리·흙 흩뿌림·먼지 + 보이지 않는 빛(0398). 팩의 다른 그림은 여기서 받지 못해 코드 효과로 — 사장이 팩에서 고른 그림을 올리면 붙인다
- [x] 사장 "벽꽝으로 쓰려던 효과는 아예 안보이는데?"(2026-12-12) → 효과는 그려지는데 벽 쿵이 거의 안 났다(0396의 120px/s 문턱은 넉백이 마찰로 줄어 벽에서 25px 안쪽만). 빠르기 문턱 30 + 스침은 각도(24°)로 가름(0399)
- [x] 사장 "벽에 저 동그라미가 붙어서 표시되어야 하지 않을까?"(2026-12-12) → 벽 쿵의 충격 그림을 벽을 향해 돌려, 터지는 면(점 동그라미)을 벽 면에·조각은 방 안쪽으로(0400)
- [x] 사장 "벽꽝 한번도 못봄... 발동이 안되는듯"(2026-12-12) → 강타가 잡몹을 한 방에 쓰러뜨려 살아 날아가야 나는 벽 쿵이 실제 플레이에서 안 났다: 쓰러뜨린 강타도 0.25초 안에 벽에 박힐 넉백이면 몸을 벽까지 옮겨 벽 쿵과 함께 쓰러뜨린다(0401)
- [x] 사장 "콤보 막타에도 밀리는 효과 넣어서 벽꽝 유발되게"(2026-12-12) → 콤보 마무리 발톱 타도 벽 쿵을 건다(산 적·쓰러뜨린 적 모두, 밀림은 그대로)(0402)
- [x] 사장 "기존 강타, 콤보 마지막타의 효과중 초기부분만 그대로 다시 살릴까? 피격 효과가 지금은 또 잘 안보이네"(2026-12-12) → 센 타의 맞는 순간에 예전 흰 고리 + 충격 그림 앞 세 칸, 흙빛 효과는 그대로(0403), 사장 "방향이 반전되어야해" → 그림을 뒤집어 맞은 자리에서 미는 쪽으로 뻗게
- [x] **v1.0.8 배포 준비(2026-12-11, 사장 "준비 시작")**: Cargo 1.0.8·version_code 105, `docs/releases/v1.0.8.md`, 공식 페이지 두 언어(최신 판·소식 한 줄), 사이트맵 날짜, 상점 글 1.0.8 절(Epic content notes·패치 노트·MS Store·토스). 연기·튜토리얼 무기·획득 창 가운데·받아치기 덜기·벽 부딪힘 자리·스침 판정·벽 쿵과 센 타 갈라 놓기·벽 쿵 문턱·충격 그림 방향·쓰러뜨린 강타·콤보 마무리의 벽 쿵(0391~0402)을 더하며 날짜를 2026-12-12로
- [ ] 사람: 실기기 확인(0389 "실기기로 볼 것") → 좋으면 PR `release/v1.0 → main`(v1.0.8) Merge

### 4차 QA(0404, 사장 "넷 다 고쳐" 2026-12-14)
- [x] 수수의 부탁을 보통 런에서도 끝낸다 — 부탁할 차례·열린 동안 수수가 마을 모닥불 곁에도 선다(`quests::susu_visits_village`), 안내 글 열한 언어
- [x] 이어하기: 길 가운데서 이으면 쉼터 알림("체력이 가득 찼다")을 걷는다
- [x] 앨범: 터치 안내 따로(자리표시자 없음), 크게 보기에서 ←→ 넘기기·확인/뒤로 닫기, ▲▼ 터치는 목록 굴리기
- [x] 도토·콩이의 올라오기(엔딩 뒤 마을로)는 돌기 그림을 위아래 뒤집어 머리부터
- [x] 이웃의 부탁은 여럿 함께 들어 두고, 부탁한 이웃 자신으로 걷는 런엔 그 물건을 놓지 않는다(0405, 사장 "둘 다 고치기")
- [x] 굴에는 들어 둔 부탁 가운데 그 굴 지대에 맞는 첫 것을 놓는다 — 다른 지대 부탁이 앞에 있어도 막히지 않는다(0405, 사장 "넣기")
- [ ] 사람: 판정 — 쓰러지지 않는 런에서 마을의 수수에게 부탁을 듣고 돌려주기, 터치 기기에서 앨범 넘기기
- [x] **v1.0.9 배포(2026-12-14, 사장 "Nail 1.0.9 배포 해줘. 에픽스토어에 바이너리 올려주고")**: Cargo 1.0.9·version_code 106, `docs/releases/v1.0.9.md`, 공식 페이지 두 언어(최신 판·소식 한 줄), 사이트맵 날짜, 상점 글 1.0.9 절(Epic content notes·패치 노트·MS Store·토스) — 0404·0405

### v1.0.x 콩이 플레이어블(0372, 사장 2026-12-09 "1.0.x 버전에 콩이가 플레이어블 캐릭터가 되도록 하자. 이걸 완료한 후 1.1 버전의 챕터2 에서 동행하는걸로")
- [x] K1 몸: 캐릭터 표 넷째 줄 — 박치기(`Bash`, 나무껍질 투구)·웅크리기(누르면 짧게·쥐면 길게, 닿는 공격·탄을 튕기고 게이지가 찬다 `World::shell_bounce`)·굴러 박기(벽에 튕겨 다시 친다)·게이지 버팀·고유 재주 울리는 머리·재주 고르기 넷·큰 나무(덤 여섯)·HUD 아이콘 셋·개발 줄 "콩이: 아레나", 열한 언어, CJK 글꼴
- [x] K2 일부: 무기 다섯(시작·수수 새싹 머리띠·길 달팽이 투구·Naïl 돌 투구·저널 버섯갓 투구)·저널 둘("문 너머로"·"구르는 문지기")·이웃 말(수수·Naïl·할매)·고르기 창 넷부터 아래 소개 상자(끝까지 간 수도 소개 상자 첫 줄로 — 카드 넷은 좁아 ja·pt·ru에서 잘렸다)
- [x] 안내 "콩이로 싸우기"(`help.rs` `kongi` — 콩이를 고를 수 있을 때 열림, 그림 `pic_kongi`: 달려든 생쥐가 웅크린 콩이에 튕기고 콩이가 굴러 박는다), 열한 언어
- [x] K2 남은 것: 콩이 장신구 셋(`Charm::only`) — 콩깍지("문 너머로" 보상)·나무 바퀴·모래 주머니(0372, 2026-12-10). 그림 시트 H5도 받아 넣었다(`charms.png` 24~26)
- [x] K3 이야기: 열다섯 줄 열한 언어 — 포포 배웅·쉼터 빈 자리·모모 만남 셋·토끼풀·가장 깊은 곳·끝 장면 `cutscene::ending_kongi`(그림 `kongi_beyond`), 콩이로 걸으면 마을의 콩이 자리·등불이 빈다(0372 "이야기")
- [x] 그림 넷 들어감(2026-12-10, 0372 "받은 그림"): 몸짓 다섯 칸(`kongi.png` 칸 12~16 — 시트 칸 32 → 40)·파 내려가기 영상(`dig_kongi.png`)·투구 다섯(`gear.png` 15~19)·울리는 머리(`sig.png` 넷째)
- [x] 끝 장면 `kongi_beyond` 들어감(2026-12-10, `Illust::KongiBeyond` — 콩이 엔딩·앨범)
- [ ] 사람: 판정 — 개발 → 싸움 → "콩이: 아레나"에서 웅크리기의 튕겨 내기 세기·쥐는 시간, 굴러 박기의 튕김, 박치기 세 칸(들기·뻗기·뒤)이 읽히는지. 마을 뿌리 길의 네 칸 고르기 창. 파 내려가기(콩이로 굴 출구)
- [ ] 다 되면 `release/v1.1`에 합치고 2장 동행 콩이(0358 `hill_weapon`)·함께 치기(옛 0372 → 0373~)
- [x] 장신구 셋 그림(시트 H5) 들어감(2026-12-10) · **v1.0.7 배포 준비(2026-12-10, 사장 "1.0.x 배포 준비 되면 말해줘")**: Cargo 1.0.7·version_code 104, `docs/releases/v1.0.7.md`, 공식 페이지 두 언어(네 캐릭터 칸·웅크리기 조작 줄·소식 한 줄, 걷는 띠의 콩이 칸 40), 상점 글 1.0.7 절(Epic content notes·패치 노트·MS Store·토스)
- [x] 판정 설문(2026-12-10): 다섯 항목 모두 좋음 · 배포는 v1.0.7로, 상점은 Epic만 같이(MS Store·토스는 심사 흐름을 본 뒤) · 메모 "콩이는 조금 빠르게 움직일 방법이 없어 답답하다" → 쥔 웅크리기 + 방향 = 공으로 빠르게 굴러 가기(0372 "빠르게 굴러 가기").
- [x] 받아치기 도움(2026-12-10, 사장 "Knellroot에 들어간 것처럼"): 공격을 누른 순간 창 안에 닿을 받아칠 공격(돌진·혀·탄)이 있으면 가장 먼저 닿는 쪽으로 돌아 휘두른다, 없으면 겨눈 쪽 그대로(0375, Knellroot 0360을 옮김). 떼 셋 400판: 받아침 181→301 · 맞음 368→298.
- [x] 콩이 펴며 밀치기(2026-12-10, 사장 "홀드 후 풀린 후 약간의 밀어내기"): 웅크리기·구르기를 펼 때 모모·도토 회피와 같은 피해 없는 밀치기(0214), 재주 펴며 밀기면 센 밀기가 대신(0377). 개발 "콩이" 줄로 확인.
- [x] 콩이 굴러 와 펴기(2026-12-27, 맡겨진 고침 "굴러 가다 펼 때 둘레 피해 0 → 2", v1.1.0에 함께): 공으로 `RUN_MIN` 넘게 굴러 가다 떼면 펴는 자리 둘레를 친다(피해 2, 그만큼 구르면 땅이 운다), 제자리 펴기·덜 구른 펴기는 피해 없는 밀치기 그대로, 재주 펴며 밀기면 둘레가 넓다(0491). 화면 확인은 아직
- [x] 콩이 굴러 가기 초반(2026-12-28, 맡겨진 고침, v1.1.0에 함께): 회피를 쥔 채 방향을 넣으면 0.42초가 아니라 0.2초 뒤에 공이 되어 굴러 간다(`CURL_ROLL_START`) — 걷기를 따라잡는 때 0.97초 → 0.48초, 굴러 와 펴기를 칠 수 있는 때 0.65초 → 0.42초. 톡 누른 말기 0.42초·제자리 버티기 1.2초·`RUN_MIN`은 그대로, 굴러 가기 전에 튕겨 내는 시간은 0.2초로 준다(0492). 화면 확인은 아직 — 개발 "콩이" 줄.
- [x] QA의 낮은 고칠 거리 둘(2026-12-28, 맡겨진 고침, v1.1.0에 함께): ① 콩이 "조금 긴 톡" — 방향을 넣고 0.2초 넘게 눌렀다 떼면 튕겨 내는 시간이 0.43초에서 0.20초로 뚝 떨어지던 것을, 덜 구르고(`RUN_MIN` 전) 떼면 톡의 남은 시간만큼 다시 말렸다 펴게(`Player::curl_again` — 누른 0.25·0.30·0.35초 → 튕겨 냄 0.38·0.33·0.28초, 0.4초부터는 굴러 와 펴기 그대로). 다시 말린 동안엔 또 굴러 가지도 버티기로 늘어나지도 않는다(`curl_back`). 0492 보충. ② 들판에서 말을 걸 사람은 가장 가까운 이(`World::meet_near` — 고개 밑 야영에서 모리 앞에 서도 마리가 열렸다), 말풍선도 열릴 그 사람 머리 위. 0493. 시험 셋을 더하고 하나를 고쳤다. 게임 화면에서 손으로 해 보지는 않았다.
- [x] 나룻배에 탄 모습(2026-12-28, 사장 "저 보트 이미지 … 버그같은 느낌" — 맡겨진 고침, **1.1.1 몫**): 못의 나룻배에서 포포가 배 밖 물 위에 서고 Naïl의 발이 배 밑으로 나오던 것 — 탄 이들의 자리를 표 하나 `BOAT_SEATS`(모는 이·뱃머리의 포포·고물의 동행)로 모아 배 그림의 뱃몸 안·앞 뱃전 뒤에 앉혔다. 뱃머리는 빠르기가 아니라 모는 쪽을 본다(기슭에 되튀어도 돌아앉지 않는다). 안내 그림도 같은 자리. 확인용 줄 "확인: 셋이 탄 나룻배"(0494). 장대는 여전히 안 보인다(그림이 있어야)
- [x] 물고기 떼는 배 한가운데에서 알아본다(2026-12-28, QA가 0494를 보다 찾음, **1.1.1 몫**): 알아보는 거리를 모는 이의 자리에서 재고 있어 자리를 5px 올리자 선착에서 곧장 동쪽으로 몰 때 장면이 안 떴다 — 배에 탔으면 배 한가운데에서 재고(`World::fish_tick`), 그 길이 꼭 문턱(다섯 칸)에 걸려 있어 문턱도 80 → 96px. 시험 `the_fish_are_noticed_from_the_middle_of_the_boat`, 결정 0495.
- [x] 물고기 떼 알아보는 문턱 다시 정하기(→ 0496에서 88로, QA 2026-12-28, **나룻배에 앉은 그림을 넣는 PR에서 함께**): `FISH_NOTICE_R` 96px은 선착에서 떼까지(102px)와 거의 같아, 저어 나가자마자(0.2~0.3초) "배에서 내리기" 말풍선이 떠 있을 때 장면이 시작된다(1.1.0은 25~50px 간 뒤). QA 계산으로는 88px쯤이면 동쪽 길에서도 뜨고 25px 남짓 간 뒤에 뜬다 — 띄워 본 값이 아니니 시험(`the_fish_are_noticed_from_the_middle_of_the_boat`)과 화면으로 확인하고 정한다.
- [x] 긴 나룻배와 앉은 그림(2026-12-28, 받은 그림 `boat_riders_v1.png`, **1.1.1 몫**, 0496): 못의 나룻배를 긴 배(54×25px — 배는 가로만 1.2배, 앉은 둘은 서 있는 그림과 머리 너비가 같게, `tools/art/boat_ai.py` → `boat.png`)로 바꾸고, 배에 탄 동안 Naïl·포포는 앉은 그림으로(왼쪽은 뒤집어). 앞 뱃전은 휘어 있어 따로 뽑은 칸으로 가린다(`BOAT_FRONT_ROW` 없앰). 자리는 둘일 때(`BOAT_SEATS_PAIR` — 배를 나눠 앉는다)와 셋일 때(`BOAT_SEATS`)로, 배 몸 `BOAT_HALF` (21, 7), 갈대밭 미로의 세로 물길 두 칸 → 세 칸·물고기 길도 그 가운데로. 앉은 그림이 없는 모모·도토·콩이는 선 칸을 3px 내려 다리를 뱃전에 가린다 — 콩이는 몸이 커서 동행으로 타면 고물을 다 채운다(어색함이 남는다). 물고기 떼 알아보는 거리 96 → 88(선착을 떠나 26px쯤 저은 뒤에 뜬다). 안내 그림·땅에 얹힌 배도 새 배. 상점 캐러셀 `carousel-17-pond` 한 장(1.1.1이 나간 뒤에 올린다). 화면은 헤드리스로 둘·셋·모모·도토·콩이가 모는 배를 좌우로 찍어 보았다 — 손으로 몰아 보지는 않았다
- [x] 밧줄이 풀린 뒤의 선착 배 · 따라온 이는 설 수 있는 곁에(2026-12-30, 1.1.0부터 있던 것 둘, **1.1.1 몫**, 0498): 짐을 지킨 뒤 밧줄 장면 도중에 닫고 이어 하면(떠내려가는 배에서 쓰러져 돌아와도) 선착 끝 빈 물에 "배에 오르기"만 떴다 → 배 그림의 자리를 기록의 함수 `lore::boat_on_isle` 하나로(첫 토막 동안은 선착에 그대로). 들어서거나 다시 설 때 포포·동행이 덤불·벽·깊은 물 속에 서던 여덟 자리(114곳 중) → 곁에 세우는 규칙 `World::arrive_beside` 한 곳(막힌 곁이면 반대 옆·위아래·가까운 곁·제자리). 개발 줄 "확인: 밧줄이 풀린 뒤의 선착".
- [x] 선착 끝에 얹힌 배를 물 쪽으로 반 칸(2026-12-28, QA PR #73 낮음, **1.1.1 몫**, 0496 붙임): 나루의 밤 동안 선착 끝의 긴 배가 고물로 풀밭(배에 오르려고 서는 자리)을 덮던 것 — 곁에 깊은 물이 있는 배는 그쪽으로 8px 내어 그린다(`wild::moored_boat_at`·`BOAT_MOOR_SHIFT`). 그림만 옮기고 오르는 자리는 그대로
- [x] 섬 서쪽 기슭에 얹힌 배는 뱃머리만 풀밭에(2026-12-28, QA PR #74 낮음, **1.1.1 몫**, 0496 붙임 2): 나루의 밤 셋째 토막의 섬 기슭 배가 길어져 풀밭 반을 덮고 포포가 배 위에 선 것처럼 보이던 것 — 배 자리를 `3`에서 (-40, 4)로(`BOAT_ISLE_OFF`, 그림·미루 자리·오르기가 같이 쓴다), 섬에 내려설 때 포포는 뭍 쪽에(`World::popo_arrive_off`). 확인용 개발 줄 "확인: 날이 샌 섬의 배"
- [x] 섬에서 다시 서도 포포는 뭍 쪽에 · 미루는 배 뒤쪽에(2026-12-29, QA PR #75 낮음 둘, **1.1.1 몫**, 0496 붙임 3): 섬에서 쓰러져 다시 서거나 이어 하면 포포가 배 위에 서던 것 → `wild_respawn`도 `popo_arrive_off`. 날이 샌 섬에서 버튼이 뱃머리의 미루를 먼저 잡아 "배에 오르기"가 안 뜨던 것 → 미루는 배 뒤쪽 `BOAT_ISLE_SEAT` (-18, -2)(QA 의견 -14는 얕은 물 끝 2px 띠에서 아직 잡힌다). 시험: 배에 닿는 모든 설 자리에서 버튼 = 배, 다시 서기·이어하기 뒤 포포 자리. 붙임 2 시험의 빈 단언(`blocked_by`)은 `is_solid`로. 화면으로 못 본 것: 날이 샌 섬에서 버튼 누르기(장면이 끝나면 배가 선착으로 간다).
- [x] Android: 켜 둔 채 기기 설정이 바뀌어도 앱이 남는다(2026-12-29, 사장 — fall-city PR #103에서 찾은 것, **1.1.1 몫**, 0497): 네이티브 앱은 켜 둔 채 어두운 테마·글자 크기·글자 굵기·화면 배율·언어가 바뀌면 꺼질 수 있었다 — cargo-quad-apk가 매니페스트 `configChanges`를 셋으로 굳혀 둬 Android가 액티비티를 다시 만들고, miniquad는 한 프로세스에서 두 번 시작하지 못한다. `tools/android/quad_apk.sh`가 그 한 줄만 고쳐 도구를 짓는다(커밋도 여기 한 곳, CI 캐시 열쇠 = 스크립트 내용). 네이티브 액티비티 `launchMode` singleTask, 웹뷰 셸 `configChanges`도 같은 목록. 묶인 APK는 `tools/android/check_manifest.sh`가, 켜서 바꿔 보는 것은 `tools/test/android-smoke.sh`(어두운 테마·글자 크기·글자 굵기·화면 배율·또 띄우기 — 같은 프로세스·같은 액티비티 객체)가 본다. `android-smoke.yml`은 손으로도 돈다(`run_id` = build-android 실행).
- [x] 0497 붙임 1 — Android 켜 보기 시험 다듬기(2026-12-30, #77을 합친 push에서 찾은 것 + QA 낮은 것 셋, **1.1.1 몫**): 시험이 `dev` 태그 대신 그 커밋의 build-android 실행이 끝나길 기다려 그 실행의 APK를 켠다(태그는 APK보다 몇 초 먼저 옮겨져, 그 틈에 받으면 404이거나 옛 APK였다) · 설정을 바꾼 뒤 값을 다시 읽어 정말 바뀐 걸음에만 ok · 확인 키 판정은 가만히 있던 화면이 바뀐 때만 · README의 도구 깔기 안내를 `tools/android/quad_apk.sh`로.
- [x] PR #41(v1.0.7) Merge `c66e3b0`(사장 "PR41 머지해주고", Claude가 대신 2026-12-10) · 운영 웹 승인·배포 · Release v1.0.7(APK·ipa·PC 셋) · Epic 업로드 `1.0.7-c66e3b0-windows`·`-macos`(run 48503088557)
- [ ] 사람: Epic 포털에서 1.0.7 바이너리 플랫폼·라벨·출시, 상점 소개 글(콩이 플레이)·content notes·패치 노트 붙이기(`docs/epic/store-text.md`) · PR #42(공식 페이지·상점 글 마무리) Merge · 홈페이지 플레이 영상·Epic 트레일러를 콩이까지 다시 찍을지
- [ ] 사람: 굴러 가기 해 보기("전투·적" → "콩이: 아레나", 회피를 쥔 채 방향) · 받아치기 도움 해 보기("전투·적" → "확인: 받아치기 도움", 들쥐 다섯에 둘러싸여 등 뒤 돌진에 공격) → PR `release/v1.0 → main`(v1.0.7) Merge → Epic 업로드(store-deploy `epic`)

### v1.0.x 이웃의 늘 하는 말 — 지난 일을 지금처럼 말하는 칸(사장 2026-12-09 "가장 마지막 pr 을 보고 … 검수해줘" → "제안대로 고쳐주고", PR #39 검수)
- [x] 모모 가운데 줄 `momo_v2_home`(토끼풀 가족이 돌아온 뒤 `clover`) · 수수 셋째 줄 `susu_v3_open`(참 엔딩 뒤 — 무기 요령 줄은 그대로), 열한 언어, 시험 `chatter_follows_story_state`. 도토는 고치지 않는다(`doto_memory`는 귀환 깃발 — 마을의 도토는 늘 그 뒤, 잊음은 2장 정본의 정체성). PR #40 Merge 06f0672(사장 "니가 머지하고 반영해줘") → `release/v1.1`에 합침 9b6e7b2
- [x] 2장 쪽: 캐릭터 바이블 `docs/character-bible.md` PR #39 squash Merge afe0732(`release/v1.1`). 2장 G-4 "난 다 잊어버렸어"는 그대로
- [ ] 사람: 판정 — 다음 설문 판에 모모(토끼풀 가족 귀환 뒤)·수수(참 엔딩 뒤, 세 캐릭터로) 말 걸기 한 줄씩. 다음 1.0.x 배포에 함께

### v1.0.x 그림 보완 — 조용한 굴 바닥·흰 실 바닥·효과 그림·HUD 틀(0346, 사장 2026-12-08 "1,2,3 다 진행하자. 1.0.x로")
- [x] 굴 바닥 조용히(싸우는 곳만, 지대마다 `terrain::calm`) · 흰 실 굴 바닥에 옅은 실 그물 · 센 타·쓰러짐·받아치기·어질어질 팩 효과(Gigapack 무료판, 크레딧) · HUD 나무 틀(Sunnyside UI). 팩 파일은 `nail-assets`에 더함
- [x] 사람: 화면 판정(설문 1차 2026-12-08) — 바닥·버섯·흰 실·충격·연기·받아치기·별 좋음, HUD 틀 "선이 두꺼운듯" → 2px로, 실 그물 "별로 안 느려짐" → 0.4배 + 벗어난 뒤 0.45초, 결정: 보라 진액 시안·"!" 넣어 봄·판정 좋으면 v1.0.5(0346 "설문 1차")
- [x] 사람: 설문 2차 — "!" 좋음, HUD는 고른 칸 표시만 두꺼웠다 → 판 3px로 되돌리고 고른 칸만 얇은 ㄱ자, 실 그물 "아직도 빠름" → 0.25배·0.8초, 진액 "보라 먼지 같고 과함" → 가는 방울(0346 "설문 2차")
- [x] 사람: 설문 3차 — 진액·실 그물 좋음, "좋으면 PR". 메모 둘(받아치기 효과가 과함·걸리는 그물과 바닥 무늬가 안 갈리고 부술 것인지 모름)을 고쳐 PR에(0346 "설문 3차")
- [x] 사장 채팅(3차 뒤): HUD 틀은 원래대로, 고른 빠른 칸만 한 겹 테로(0346 "3차 뒤")
- [x] **v1.0.6 배포(2026-12-08)**: PR #37을 사장 "머지해줘"로 Claude가 squash Merge(2acac58) — main의 deploy-web·release·build-android·build-ios·pages·smoke-web 모두 success, Release `v1.0.6`에 apk·ipa·PC 셋, 운영 웹 build.txt = 2acac58
- [x] **v1.0.6 뒤 정리·Epic 업로드(2026-12-08)**: PR #38(크레딧은 요구하는 것만·공식 페이지) Merge 095c54f — pages·deploy-web(사장 승인)·smoke·APK·iOS success, 운영 웹 build.txt = 095c54f. store-deploy epic run 48055194903 success → 빌드 `1.0.6-095c54f-windows`·`-macos`
- [ ] 사람: Epic 포털에서 1.0.6 빌드의 플랫폼 지정·라벨·출시 + content notes(store-text 1.0.6 절). MS Store·토스 1.0.6 — 패치 노트(영어·한국어)도 store-text 1.0.6 절에. Epic 법적 정보 푸터는 © Beardworks 그대로(크레딧은 게임 설정 → 라이선스)
- [x] 버전: v1.0.5는 2026-12-04에 이미 나갔다 — 설문에 "v1.0.5"라 쓴 것은 잘못, 이 판은 **v1.0.6**
- [x] 상점 소개 글의 Gigapack 크레딧 — 필수 아님(게임 안 라이선스 화면으로 채움, 사장 2026-12-08 "그냥 우리 라이선스쪽에 넣으면 안됨?" → 원문 3절 A 2로 확인). 넣는 것은 선택
- [x] 배포: v1.0.6으로 냈다(2026-12-08, PR #37·#38)

### v1.0.3 — 굴의 빛·그림자와 방의 이음(사장 2026-12-02, `release/v1.0` → `release/v1.1`에 합침 0314)
설문 답(2026-12-02, Artifact `answers`의 `q3-*`):
- 판정 — 문가 버섯 **좋음**(메모 "그림자가 너무 진한 경우도 있음"), 어둠 속 적·이웃 **좋음**, 적 둘레 밝힘 **좋음**, 빛 그림자 **좋음**, 하늘빛 그림자 **좋음**(메모 "밝은 지형에서는 그림자가 여럿인 경우가 너무 두드러짐, 태양이 가장 강하니 나머지 그림자는 옅은 식이어야 — 지형이 야외인지(밤·낮, 해가 잘 드는지) 구분되어서"), 해가 드는 곳의 그림자(메모를 반영한 뒤) **좋음**, 바닥 빛 **좋음**, 프레임 **좋음**, 넘겨다보는 카메라 **좋음**.
- 결정 — **G1 화면 미니맵 · G2·G3 지도 탭 · B 문 자리 흩기와 튼 벽 · C 통로 방 · D 큰 방·ㄱ자 방 · E 잠기지 않는 싸움 · F 걸어서 고르는 갈림길 = 모두 v1.0.3에 넣는다**, v1.0.3은 **넣기로 한 것까지 넣어서 낸다**(빈칸이던 G1·G2·G3·B·C도 같은 날 채움).
- [x] 메모 반영(0312 §5): 해가 드는 지대일수록 놓인 빛의 그림자는 옅고 하늘빛 그림자가 남는다(`Biome::sunlit` — 들판 1·뿌리 0.6·흰 실·물길 0.3·심층 0, `SUNLIT_LAMP_DIM`·`SUNLIT_FILL_DIM`), 겹친 그림자의 한도 `LAMP_SHADE_CAP` 0.5·`LAMP_SHADOW_MAX` 0.46 → 0.40, 하늘빛 뿌리 0.26·심층 0.16. 시험 `the_sun_casts_the_strongest_shadow_where_it_reaches` — 사장 판정 좋음(설문 `q3-sun`)
- 차례(제안서의 순서 — 지도와 문 자리가 뒤의 설계를 정한다, 가장 위험한 E는 마지막): G1 → G2·G3 → B → C → F → D → E. 걸음마다 결정 문서(0315~)·개발 줄·헤드리스 스크린숏·설문 판정 항목
- [x] **G1 굴 미니맵(0315)**: 오른쪽 위 게이지 아래에 굴 지도 — 지금 방(밝은 테)·가 본 방(종류 색)·문 너머의 안 가 본 방(윤곽)·곁방 보상 색 점(센 방은 붉은 윤곽). 모델 `Dungeon::chart`·그림 `render/minimap.rs`(지도 탭·안내 그림과 같이 쓴다), 설정 "작은 지도"로 끔(저장 칸 28), 안내 "굴 지도" 11개 언어
- [x] 사람: G1 판정(설문) — 개발 → 장소 → "확인: 굴 지도"·"던전 바로": 크기·자리·읽히는지, 안 가 본 방의 종류를 숨긴 것이 맞는지 → **좋음**(설문 2026-12-02 저녁)
- [x] **G2·G3 지도 탭(0316)**: 지도 탭 = 층의 표 `app/map_tab.rs` `MAP_LAYERS`(위아래로 바꿈) — `이곳`(굴이면 방 그래프: 안 가 본 문 너머 윤곽·방 종류 그림(샘·상자·끝방)·곁방 보상 그림·범례) · `이번 길`(길 지도 창과 같은 그림 `draw_route_chart`). 2장은 층을 더한다
- [x] 사람: G2·G3 판정(설문) — 굴에서 일시정지 → 지도(또는 지도 키), 위아래로 `이번 길` → **좋음**(설문 2026-12-02 저녁)
- [x] **지도 탭의 굴 지형 지도(0322)**: 사장 2026-12-02 "갔던 방이면 어느 정도 지형도 보이게 … 네모 라인으로 현재 방을 표시" → 지도 탭 `이곳`의 굴 지도가 방 그래프에서 지형으로(`minimap::draw_terrain` — 가 본 방의 벽·바닥·문·물·가시뿌리·그물, 바닥은 방 종류의 색·지금 방은 밝게, 문 너머는 윤곽만, **지금 화면은 밝은 네모 테**). 모델(`Dungeon::chart`)과 화면 미니맵은 그대로. 안내 글 11개 언어
- [x] 사람: 지형 지도 판정(설문) — 개발 → 장소 → "확인: 굴 지도"·"확인: 큰 방"에서 지도 키 → **좋음**(설문 2026-12-02 저녁)
- [x] **B 문 자리 흩기 + 넓게 튼 문(0317)**: 문 = `Gate{at, len}`(`DRoom::gates`) — 이음마다 두 칸 문을 변 어디에나, 셋 중 하나쯤은 넓게(위·아래 4~6칸, 옆 3~4칸 `GATE_WIDE_CHANCE`). 방을 깎지 않고 두 방의 지형(틀·기둥·능선)·시작방 출구를 피하는 자리만 고른다(`scatter_gates`), 접근로는 방 모양·소품이 비운다(`DRoom::lane`). 끝방 문은 가운데 그대로. 문 자리는 `DRoom::door_pos` 한 곳(바닥 표지·흙길·문가 버섯·지도의 문 선). 개발 줄 "확인: 문 자리"
- [x] 사람: B 판정(설문) — 개발 → 장소 → "확인: 문 자리"·"던전 바로": 길 찾기가 헷갈리지 않는지, 넓은 문의 비율·너비 → **좋음**(설문 2026-12-02 저녁)
- [x] **C 통로 방(0318)**: 싸움 없는 굽은 길 `RoomKind::Passage` — 문이 꼭 둘인 싸움방을 벽으로 채우고 세 칸 너비 길로 두 문을 잇는다(`carve_passage`: 제 몸과 겹치지 않고 곧은 구간 세 칸 이상, 걷는 길이 `PASSAGE_WALK` 24~30칸). 굴마다 하나(`Params::passages`, 옛 한 판 굴은 둘), 통로가 된 만큼 싸움방을 하나 더 뻗어 **싸움방 수는 그대로**. 굽이의 쉼 자리 `DRoom::nook`에 반딧불 하나 + 길가에 부술 것 하나나 둘(런 수입 +6% — `economy_probe`), 흙길은 길을 따라 `DRoom::trail`, 지도에는 띠로. 개발 줄 "확인: 통로 방"
- [x] 사람: C 판정(설문) — 개발 → 장소 → "확인: 통로 방"·"던전 바로": 길이·굴마다 하나·보상(반딧불 하나)·싸움 사이 박자 → **좋음**(설문 2026-12-02 저녁)
- [x] **F 걸어서 고르는 갈림길(0319)**: 굴 출구에서 길 지도 창을 열지 않는다 — 구멍이 곧 다음 칸(`AdvEvent::RoutePick`, 앱이 맡기고 적은 뒤 `choose_node`). 다음 칸이 둘·셋이면 끝방 곁에 갈림길 방 `RoomKind::Fork`(같은 굴 지도, 구멍이 그 수만큼 `Dungeon::forks`), 하나면 끝방의 출구 그대로. 구멍 앞 바닥에 그 굴의 그림(길 지도 칸 그림과 같은 `render/node_icon.rs`), 곁에 서면 위쪽에 이름·설명(`draw_exit_info`). 길 전체는 지도 탭 `이번 길`, 쉼터·마을의 길 지도 창은 그대로(한 런 열두 번 가운데 아홉 번이 걷기로). 지도 범례 "갈림길"·안내 "굴의 길" 한 문장 11개 언어. 개발 줄 "확인: 갈림길"
- [x] 사람: F 판정(설문) — 개발 → 장소 → "확인: 갈림길", 그리고 타이틀에서 보통 런으로 굴 두셋: 창보다 나은지·바닥 그림이 읽히는지·설명 칸 자리·쉼터의 창을 그대로 둘지 → **고칠 것**: "갈림길은 기존의 지도에서 선택하는게 더 직관적이야"(설문 2026-12-02 저녁) → 0323
- [x] **D 큰 방·ㄱ자 방(0320)**: 넓은 방 짝이 곁의 **빈 칸**으로 자란다(`Params::sprawl`) — 두 칸이 비면 2×2 큰 방(`HALL_SQUARE`), 한 칸이면 세 칸 ㄱ자 방(`HALL_BEND`), 나머지는 둘짜리 그대로. 덧붙인 칸은 싸움방을 대신하지도 적을 더하지도 않는다: 방 배치·싸움 수·적 수가 그대로고(덧붙인 칸의 물결이 원래 칸의 뒤 물결을 대신한다 — 런 수입 302/72 그대로, `economy_probe`), 처음엔 비어 있던 칸에서 뒤 물결이 솟는다. 넓은 방의 표현을 짝 하나에서 튼 벽 넷 `dungeon::Hall`로 — 묶음 `Dungeon::group`, 잠그는 안쪽 `inside`, ㄱ자 방의 빈 모서리 `notch`와 그것을 비스듬히 비켜 가는 카메라 `dungeon::skirt`, 떨어진 것의 자리 `hold`. 2×2 한가운데에는 바위 기둥이 남는다. 지도는 ㄱ자 테 + 선 칸의 흰 점. 시험 `halls_grow_into_bends_and_squares_on_spare_cells`·`bent_hall_camera_skirts_the_empty_corner`·`grown_halls_fight_as_one_room`
- [x] 사람: D 판정(설문) — 개발 → 장소 → "확인: ㄱ자 방"·"확인: 큰 방": 넓게 느껴지는지(적 수는 그대로)·모서리의 카메라·한가운데 기둥·세 모양의 비율 → **좋음**(설문 2026-12-02 저녁)
- [x] **E 잠기지 않는 싸움(0321)**: 굴마다 다 잡기 싸움방 하나까지(`Params::open`·`OPEN_ROOM_CHANCE` 0.7, 길의 굴 70%)는 문이 안 잠긴다(`DRoom::open` — 표시만, 방·적·보상은 그대로). 들어서면 깨어나고 알림 한 줄, 그 적(`Enemy::home`)은 플레이어가 안 보이는 동안 거리 지도(`src/chase.rs` — 플레이어 칸에서 퍼진 한 장, 벽·잠긴 문·상자를 같이 알고 몸 폭으로 곧게 갈 수 있는 가장 먼 칸을 겨눈다)를 따라 **문을 넘어 쫓아온다**. 그 방은 그 적이 어디서든 다 쓰러져야 비워진다. 쫓기는 채로 다른 싸움방에 들어서면 그 방은 잠기고 **방 안의 적만** 그 싸움(다음 물결·열림) — 문 밖의 적은 기다린다. 쫓기는 동안은 저장 경계가 아니다(`World::fighting`). 경제 그대로(302 / 72 / 처치 210). 안내 "싸움방"에 두 문장(열한 언어). 개발 줄 "확인: 열린 싸움"
- [x] 사람: E 판정(설문) — 개발 → 장소 → "확인: 열린 싸움": 물러서며 싸우는 맛·쫓아오는 걸음·굴마다 하나쯤이 맞는지·들어가기 전 표지가 필요한지·끝까지 따라오는 것이 과한지 → **고칠 것**: "굳이 설명을 보여줄 필요없음"(설문 2026-12-02 저녁) → 0323. 나머지는 그대로
- [x] **설문 판정을 고침(0323)**: ① 갈림길 방을 걷었다 — 길이 갈리면(다음 칸 둘·셋) 굴 끝의 구멍이 **길 지도 창**을 열고 거기서 고른다(`AdvEvent::RouteOpen`, 닫으면 구멍 곁에 그대로·말풍선 "길 지도"), 다음 칸이 하나뿐이면 0319 그대로 창 없이 곧장(`RoutePick`, 바닥 그림·위쪽 설명 칸). `RoomKind::Fork`·`carve_fork`·`Dungeon::forks`·`Params::forks`·범례 "갈림길"을 지웠고 굴 모양은 갈래 수와 무관하다. ② 열린 싸움방에 들어설 때의 알림 "문이 잠기지 않았다 — 물러서도 쫓아온다!"를 뺐다(`enc_open` 삭제). 안내 "길 위의 것" 한 문장 11개 언어, CJK 글꼴 다시. 개발 줄 "확인: 굴 끝(길이 갈림)"·"확인: 굴 끝(길이 하나)", 시험 `den_exit_opens_the_map_only_where_the_road_forks`
- [x] **길이 하나여도 길 지도(0324)**: 사장 "길이 하나여도 지도를 보여줘야 앞으로를 계획하지 않겠어?" → 길의 굴을 끝내면 구멍은 늘 길 지도 창을 연다(`AdvEvent::RouteOpen`만 — `RoutePick`·구멍 앞 바닥 그림 `exit_signs`·위쪽 설명 칸 `draw_exit_info`를 걷음). 굴 끝의 흐름은 v1.0.2와 같고, 창을 닫을 수 있는 것과 말풍선 "길 지도"만 다르다. 안내 한 문장 11개 언어. 시험 `den_exit_always_opens_the_route_map`
- [ ] 사람: 0323·0324 판정(설문) — 개발 → 장소 → "확인: 굴 끝(길이 갈림)"·"확인: 굴 끝(길이 하나)"·"확인: 열린 싸움": 굴 끝의 길 지도(닫을 수 있다), 알림 없는 열린 싸움
- [x] 배포 준비(사장 2026-12-02 "1.0.3은 배포 준비 해놓고"): `Cargo.toml` 1.0.3·`version_code` 100, `docs/releases/v1.0.3.md`, 공식 페이지 두 언어(최신 버전·소식 한 줄·굴 설명에 넓은 방·통로·작은 지도), 상점 글 문서 셋에 1.0.3 절(Epic content notes·MS Store 새로운 기능·토스 출시 노트). 일곱이 하루에 다 들어가 Epic 겨울 휴무 전 제출(12-14)에 맞출 수 있다(어림 2~3주는 틀렸다 — Epic 검토에 걸리는 날은 모른다)
- [x] PR #34 `release/v1.0 → main` Merge(사장 2026-12-02 "머지해줘" — Claude가 Merge, main `c8de4e3`). 설문의 "v1.0.3을 낼까요?"는 이것으로 답이 됐다
- **다음 세션에 이어서**(2026-12-02 세션이 토큰 한도 앞에서 끊김):
  - [ ] v1.0.3 배포 확인: main `c8de4e3`의 Actions(release·deploy-web·build-android·build-ios·smoke-web)가 초록인지, Release `v1.0.3`에 `nail.apk`·`nail.ipa`·PC 셋이 붙었는지(`docs/release.md`의 첨부 확인), https://nail.beardworks.io/play/ 가 1.0.3인지 → 사장에게 보고하고 Epic·MS Store·토스에 1.0.3을 올릴지 묻는다(Epic content notes·MS Store·토스 글은 `docs/*/store-text.md`의 1.0.3 절, Epic 절의 날짜·빌드 이름을 채운다)
  - [ ] 설문(같은 주소, Version 18)에 남은 답: `q3-j-fork3`·`q3-j-openfight2`(0323·0324 판정), `q3-d-fill`(화면 채우기)
  - [ ] 화면 채우기(v1.0.4)(사장 2026-12-02 "Poc 한번 보자. 별도 브랜치 만들어서" → "응 해보자"): 갈래 `poc/fit-view`(release/v1.0에서 갈라짐, 합치지 않았다). 배율은 정수 그대로, 시야 = 화면 ÷ 배율(`src/view.rs`, 한도 432×256), 렌더 타깃·카메라가 맞춘 시야를 쓰고 방 밖은 어둡게, HUD는 `Ui::pin`으로 가장자리에. 개발 키 F4(시야 맞추기)·F5(방 밖 어둡게), 찍기는 `SHOT_W`·`SHOT_H` + `tools/site/shots.js`. 본 것: 브라우저 창·Deck·폰·iPad에서 띠 없이 참, 문이 열린 방은 넘겨다보기(0313)처럼 옆 방이 더 보임, 고정 방(시험장·실의 꿈·잠긴 싸움방)은 가운데에 놓이고 둘레가 어둠(그 자리에 HUD). 컷씬도 맞췄다(그림 장면은 둘레 검정, 월드 장면 대사는 아래·건너뛰기 안내는 위). **개발판에 올림**(사장 2026-12-02 "잘라내기는 고려사항이 아니니 … 지금 방향이 맞을 듯. 개발에 배포해 볼래? 설문지도 준비해 줘"): 같은 커밋을 `release/poc-fit-view`로 push해 개발판 웹·미리 보기 APK `dev`가 지금 시안이다 — `release/v1.0`·`release/v1.1`을 다시 push하면 그쪽으로 돌아가니, 판정 전에는 두 갈래 push 뒤에 시안 갈래의 deploy-web을 다시 돌린다. **첫 판 판정(2026-12-02 밤)**: PC 창·태블릿·넘겨다보기 좋음, 휴대폰·고정 방은 "방 이동하면서 채워지는 게 어색함" → 고친 뒤 다시. **사장 방향(2026-12-03, 시안 갈래 `docs/decisions/0325-screen-fit.md`)**: 선명도·밸런스가 먼저, 억지로 채우지 않는다 — 16:9·16:10·4:3은 채우고 초와이드는 상한 + 양옆 공백, 고정 맵은 크게 그리고 카메라가 비춘다. **둘째 판**(시안 갈래): 방 밖 어둠(F5)을 걷고 실제 지도(옆 방·지도 밖은 굴의 흙 `terrain::outside_tile`)를 비춤, 시야 상한 384×256. **둘째 판 판정(2026-12-03)**: 휴대폰·고정 방 "아직도 검은 배경이 남음 … 큰 지도를 만들고 해상도에 맞게 카메라가" → 고칠 것, 끄는 옵션 두지 않음, PC 최소 창 넣음, 상한 384 고름. **셋째 판**(시안 갈래): 원인은 배율을 논리 픽셀로 잰 것(dpi 2.625 휴대폰이 ×5.25에 양옆 8%) → 기기 픽셀로 재고, 웹 캔버스 `image-rendering: pixelated`, 상한은 휴대폰·21:9까지 덮는 432로 되돌림(384 답과 휴대폰 메모가 부딪혀 Claude 판단, 설문에서 다시 묻는다), miniquad 패치로 PC 창 최소 320×180. **작업 크기**(사장 2026-12-03 "비율별 네모를 겹치고 모두를 포함하는 네모가 기본 작업 크기"): 432×256 · 보장 영역 320×180, 고정 방(시험장·실의 꿈·가장 깊은 곳) 둘레를 작업 크기까지 그림, 개발 키 F5 = 비율 틀, 일러스트·타이틀을 넓히는 것은 2장부터(`docs/chapter-2/maps.md` "화면" — release/v1.1). 설문 셋째 판(판정 `q6-j-phone3`·`q6-j-room3`, 결정 `q6-d-go`·`q6-d-max`)의 답을 기다린다. 남은 것(넣기로 하면): 노치 안전 영역, 타이틀·길 지도·마을 창·가게·큰 나무·내려가는 단면, 컷씬 영화 띠, 최소 창을 실제 PC에서 확인, 시안 갈래를 release/v1.0에 합치기. 판정이 끝나면 `release/poc-fit-view` 갈래는 지운다. **셋째 판 판정(2026-12-03 저녁)**: 휴대폰·고정 방 좋음, **넣는다 → v1.0.4**, 상한 432 확정 → 시안 갈래를 `release/v1.0`에 합침(`release/poc-fit-view`·`poc/fit-view`는 세션 프록시가 갈래 지우기를 막아 남아 있다 — 사장이 GitHub에서 지운다). 새 제보 "뚫려 있는 것 같은 방이 사실은 지나갈 수 없다": 막힌 칸은 없음(굴 237개 시험 `every_floor_cell_is_reachable_from_the_start`) — 넓어진 시야로 문 없는 옆 방의 바닥·적이 벽 너머로 보이는 것. 처리(안 가 본 방 덮기 · 벽 두껍게 · 그대로)는 설문 `q7-d-peek` 답 대기. **남은 화면(2026-12-03 밤)**: 안전 영역(웹 env · Android 15+ 컷아웃 · iOS safeAreaInsets → 가장자리 HUD · 터치 버튼만 비킴), 배율 여유 4 기기 px(2400×1080 폰이 브라우저에서 1078로 잡혀 ×5로 떨어지던 것), 영화 띠 시야 끝, 내려가는 단면 · 화면 밖 출구 표시를 시야 기준으로 — 0325 "v1.0.4로 더한 것". 마을 창 · 텃밭 · 길 지도는 4:3에서 고칠 것 없음. **넷째 판정(2026-12-03)**: 노치 · 컷씬 띠 · 내려가는 단면 좋음, 뚫려 보이는 방은 그대로 둔다, 컷씬 · 메뉴는 둘레 검게(2장 그림 넓히기도 하지 않음 — 타이틀 둘레를 검게 고침). 노치 메모 "꽉 채우면 안 되는 영역(guide layout)"은 q9 답 "그림은 끝까지, HUD · 터치 단추를 둥근 모서리 · 화면 끝 몇 mm도 피하게" → 손에 드는 기기는 가장자리 UI를 늘 16 논리 px 띄움. v1.0.4 남은 것: PC 최소 창 실제 확인(사장 PC), 릴리스 노트 · 배포 물음.
  - [x] **v1.0.4 배포 준비(사장 2026-12-03 "그 후 1.0.4 배포 준비 하고")**: `Cargo.toml` 1.0.4·`version_code` 101, `docs/releases/v1.0.4.md`, 공식 페이지 두 언어(최신 버전·소식 한 줄), 상점 글 셋에 1.0.4 절(Epic content notes — Epic은 1.0.3 다음, MS Store·토스는 1.0.2 다음에 1.0.3을 건너뛰고 1.0.4로 내니 1.0.3의 것까지 — 사장 "1.0.2는 리뷰중이니 1.0.3에 합쳐서"). PR `release/v1.0 → main` — **사장이 Merge**
  - [x] Epic에 1.0.3 올림(사장 2026-12-03 "에픽 스토어에 올려줘", store-deploy `epic`, 빌드 `1.0.3-c8de4e3-windows`·`-macos`) — 라벨·활성화는 사장이 포털에서
  - [x] **v1.0.4 내기 전에 더함(사장 2026-12-03, 0326)**: ① 공격 예고가 바닥에 묻힘 → 테두리 1px만 진하게 + 빛 그림자 위로 ② 적 공격 모션 → 맞기 0.33초 전 몸 테두리 번쩍·'팅'·뒤로 젖히기, 받아치기 안내 한 줄(열한 언어) ③ 둘 중 하나 칸 — 시안 A(⇄ 스위치)·B(한 자리 ●○), `NAIL_PICK_MOCK`
  - [x] 0326 판정(설문 2026-12-03): ①② 좋음, ③ B — 한 자리에 겹친 두 장(앞 = 낀 쪽, 점 ●○), 커서가 오면 위아래로 펼치고 고른 장이 위로(`PICK_PEEK`·`PICK_FAN`), `NAIL_PICK_MOCK`은 걷음
  - [x] **더 더함(사장 2026-12-03, 0327)**: ① 예고는 닿기 0.25초(반응 시간) 전에 다 찬다 ② 말 걸기 말풍선은 알림이 떠 있어도 바로 ③ 걷는 적 모두 거리 지도로 기둥·덤불을 돌아온다
    ④ HUD 조각은 플레이어 곁에서 옅게 ⑤ 낀 무기·장신구를 캐릭터마다 기억 ⑨ 이야기 물건(부탁·실의 기억)이 상자와 겹치지 않게 ⑥ 부술 것 다섯 그림(받아 넣음 — 물길 굴 강돌도 우리 그림, 0327 10)·⑦ 파 내려가기 영상(받아 넣음 — Naïl 30칸, 0327 11)
  - [x] 0327 판정(설문 2026-12-03) 반영(0327 12~15): ①~⑤ 좋음, 파 내려가기 윙크는 런의 첫 내려가기만·그동안 깊이 멈춤·올라올 때는 돌기만, 깬 자리에 밑동이 잠깐, 예고 색은 바닥의 보색(테두리 0.7·채움 0.25 반투명 — 사장 "좀더 불투명하게"), 뿌리 심장은 길의 주인 것만 두 칸까지 영구
  - [x] v1.0.4 배포 결정(사장 2026-12-04 "좋아 1.0.4 배포하자" — 설문 다음 판을 기다리지 않고 지금 것으로). Epic 상점 그림은 다시 찍지 않는다(같은 날 "마이너")
  - [x] **v1.0.4 배포**(2026-12-04, 사장 "머지해줘. 에픽스토어 배포해줘"): PR #35 머지 `3a3f4e2` → Release v1.0.4(APK·PC 셋·ipa)·운영 웹·공식 페이지, Epic은 store-deploy로 `1.0.4-3a3f4e2-windows`·`-macos`를 아티팩트에 올림(승인 사장)
  - [ ] 사람: Epic 포털에서 1.0.4 바이너리 플랫폼·라벨·content notes(`docs/epic/store-text.md` 1.0.4 절) · MS Store·토스 1.0.4(1.0.2 심사 뒤) · 위 반영 판정(설문 다음 판 — 1.0.5에서 고친다) · 닫힌 좌우 문이 열린 길처럼 보인 것(재현 못 함 — 설문에 그림을 붙여 묻는다)
  - [x] **v1.0.5 — 재주 고르기 짝이 펼쳐지는 움직임**(사장 2026-12-04 "겹쳐있는걸 선택하면 자연스럽게 펼쳐지는 애니메이션이 나오면서 펼쳐져야 함"): 0326 B의 겹친 두 장이 커서가 오면 한 프레임에 툭 펼쳐지던 것 → 겹친 자리(앞 장·`PICK_PEEK`의 뒤 장)에서 위아래 자리로 두 장이 미끄러져 나가고 판이 같이 자란다(세제곱 ease-out, 펼침 `PICK_OPEN_SECS` 0.16초·접힘 `PICK_CLOSE_SECS` 0.10초 — KB 메뉴 노트의 UI 움직임 100~160ms, 도중에 돌아서도 이어짐, 짝마다 `App::tree_fans`). 큰 나무 창·일시정지 재주 탭 둘 다(`draw_tree_grid`). 헤드리스로 16ms씩 찍어 확인(펼침 약 6프레임·접힘 약 3프레임). 판정: 설문 다음 판(개발 → 마을 → 큰 나무, 또는 아무 장면에서 일시정지 → 재주 탭, 첫 칸 ↔ 둘째 칸을 좌우로)
  - [x] **v1.0.5 — 무너지는 천장의 돌은 갈 수 있는 자리에만**(사장 2026-12-04 "돌이 낙하하는 범위도 실제 갈수 있는 지형에서만 떨어져야함"): 돌 자리는 플레이어·적 둘레에서 뽑아 벽 밖으로 밀기만 해서, 벽에 붙어 서면 벽 너머 옆 방(잠긴 문 밖)·벽 칸·상자 칸에 떨어졌다. 이제 플레이어 칸에서 퍼진 거리 지도(적 길찾기와 같은 `chase::Flow` — 벽·잠긴 문·상자를 안다)로 걸어 닿는 칸일 때만 받고, 아니면 다시 뽑는다(`ROCK_TRIES` 12번, 적 둘레가 다 안 되면 플레이어 둘레, 그래도 없으면 그 돌은 건너뜀 — `world::rock_spot`). 시험 `falling_rocks_land_only_where_the_player_can_walk`: 심층 굴 11개의 잠긴 싸움방 바닥 칸마다 서서 26,192번 — 예전 뽑기는 1,552번(약 6%) 닿지 않는 자리, 새 뽑기는 0번. 판정: 설문 다음 판(개발 → "실타래 굴: 심층", 싸움방에서 벽에 붙어 서 보기)
  - [x] **v1.0.5 — 할매의 마지막 굵은 실**(사장 2026-12-04 "패링해야 하는데 너무 어려움. 실이 실제로 보여야함. 너무 순식간에 공격해서", 0328): 예고 끝 한 틱 판정 → 끝이 130px/초로 보이게 다가와 닿는 틱에 판정(닿기 16px 앞부터 받아침), 닿기 0.33초 전 번쩍·'팅', 띠 채움도 끝이 닿는 때에 맞춤, 실을 띠 위에, 셋째 매듭 뒤 어둠 걷힘, 할매 당기기를 받아칠 위협에, 굵은 실은 어느 쪽을 보고 휘둘러도 받아침(Claude 결정). 이어서 사장 "패링창이 좀 넉넉해야겠어": 굵은 실만 받아치기 창 0.35초 + 닿은 뒤 0.1초 늦은 누름 — 번쩍 뒤 0~0.42초(전 0.12~0.32초), 셋째 매듭을 끊으면 감긴 수를 0으로(마지막 실은 세 번 해 봄). 판정: 설문 다음 판(개발 → 이야기 → "확인: 할매의 마지막 실")
  - [x] **v1.0.5 배포 준비**(사장 2026-12-04 "이어서 패치 버전 릴리즈 준비하자"): `Cargo.toml` 1.0.5·`version_code` 102, `docs/releases/v1.0.5.md`, 공식 페이지 두 언어(최신 버전·소식 한 줄, 2026-12-04), 상점 글 셋에 1.0.5 절(MS Store·토스는 1.0.4를 아직 안 냈으면 1.0.4 글에 붙여 1.0.5로). PR은 설문 `q13-d-ship` 답 뒤
  - [x] 드롭률 재기(사장 2026-12-04 "아이템 드랍률은 좀 어때?"): `economy_probe`가 버티기 방 물건을 반딧불 90%로 세던 것을 고치고 물건·산딸기·지렁이도 센다. 한 런(길 셋): 처치 210·상자 3.0·곁방 보상 12.9·부술 것 107 → 반딧불 301·씨앗 72(목표 그대로), 물건 기회 1.10(실타래 0.55·상자 0.30·버티기 0.25), 산딸기(처치 말고) 16.1(부술 것 12.8), 지렁이 4.8(처치 2.1·부술 것 1.6·둥지 1.1 — 0252의 "3마리 남짓"보다 많다). 설문 `q13-d-berry`·`q13-d-worm`·`q13-d-gear`
  - [x] 사람: v1.0.5 설문(같은 주소 "나일 1.0.x 고침 판정", 2026-12-04) — 돌·예고 색·깬 밑동·파 내려가기(Naïl·모모·도토)·땅 단면·뿌리 심장 좋음, 굵은 실 좋음 + "창 0.3초·조금 빠르게", 재주 짝 고칠 것 "커서가 오고 터치(클릭)하면 펼쳐져야", 산딸기 5%·상자 물건 20%, 지렁이 답 없음(그대로), 닫힌 옆문 "다시 보이면 스크린숏", **v1.0.5로 낸다**("수정할 것 하고 내")
  - [x] **설문 반영(0329)**: 부술 것 산딸기 12% → 5%(처치 말고 런당 ≈16 → ≈8.6), 상자 물건 10% → 20%(물건 기회 ≈1.1 → ≈1.4), 재주 짝은 커서 + 확인·터치·클릭으로 펼치고(`App::tree_open`, 뒤로 = 접기), 굵은 실 160px/초·창 0.22 + 늦은 누름 0.08(판정은 닿을 때만 — '팅' 뒤 0.13~0.40초). 이어서 사장 "아주 약간만 더 빨리 … 튕기면 되돌아가도록": 180px/초, 받아치면 끝이 할매에게 튕겨 돌아가 닿을 때 다 풀린다(`Pull::back`, 360px/초) 릴리스 노트·상점 글에 더함
  - [x] 모모·도토 파 내려가기 영상(사장 2026-12-03 받음 → `dig_ai.py` 표·`DIG_CLIPS`, 0327 16) — 판정은 설문 다음 판(개발 "출구: 모모"·"출구: 도토")
  - [x] 땅 단면 바탕을 나노바나나 무늬로(사장 2026-12-03 "너무 직선으로 찍 그려놓은 것 같네" → 다섯 장 + 뿌리·깊은 곳 다시 받음, `strata_ai.py` → `strata.png`, 0327 17) — 판정은 설문 다음 판(개발 "출구"·"출구: 도토")
  - [x] **v1.0.6 — 마을에서 한 일이 기록에 남지 않던 것**(사장 2026-12-07 "마을에서 가방 열어봤을 땐 다시 원상복귀 되어 있다가 런 시작 시 장착되더라"·"안내의 점은 뭐야?"): 마을은 `Scenario::Village`인데 기록을 읽고 적는 자리가 `recording()`(첫 시작 런만)을 봐서 ① 마을 가방은 낀 것(0327 5)을 다시 끼지 않고 시작 무기·빈 칸으로 보였고, 마을에서 바꾼 것도 적지 않았다 ② 안내의 "새" 점(잠겼다 열린 주제)이 마을에서 봐도 지워지지 않았다 ③ 마을의 등불 맡기기·텃밭은 바로 저장되지 않았다(다음 저장 전에 타이틀로 나가면 잃었다). → `App::story_record`(이야기 런 + 마을) 하나로. 함께: 다시 낀 장신구가 재주보다 먼저 능력치에 들어가지 않던 것(칸 자르기가 장신구를 넣기 전에 돌던 죽은 코드) → `App::fit_charms`를 끼운 뒤에. 판정: 설문 다음 판(마을에서 가방을 열어 지난 런에 낀 것이 보이는지, 바꾸고 타이틀로 나갔다 들어와도 남는지, 안내 주제를 고르면 점이 사라지는지)
  - [x] **1.0.x 다음 패치 — 대화창 이름표가 초상화에 가려지던 것**(사장 2026-12-09 "대화창에서 캐릭터이름의 z 축이 초상화보다 뒤쪽이라 가려짐"): 초상화 그림은 칸 아래에 맞춰 칸보다 크게 찍혀 위로 나오는데(`draw_portrait`), 이름표를 그보다 먼저 그렸다 → 이름표를 초상화 다음에(`App` 컷씬 대화창). 판정: 아무 대화 장면에서 이름이 다 보이는지
  - [ ] v1.0.4 Merge 뒤: Epic에 1.0.4, MS Store·토스는 1.0.2 검토가 끝나면 1.0.4로. 실기로 못 본 것 — PC 최소 창(실제 창), 노치 값(실기)
  - [ ] 화면 채우기 스터디(사장 2026-12-02 "요즘 나오는 레트로풍 게임들은 이 문제를 어떻게 해결하는지 스터디 해볼까?"): 조사는 KB `concepts/pixel-art-screen-fill.md`(다섯 방법·게임별 사례 — 출처를 다시 열어 보는 교차검증은 아직, status draft). 요지: ① 띠를 그대로 두는 게임이 지금도 가장 많다(Celeste·Animal Well은 Steam Deck에서 띠) ② 방 단위 탑다운의 1차 증거인 Enter the Gungeon은 띠를 게임 화면으로 채우려다 게임플레이 문제로 못 넣었다 ③ 채우는 쪽은 뷰 확장(Shovel Knight)·띠를 그림으로(Deltarune 콘솔판, Android 가이드 — 띠에 HUD·터치 버튼)·스무딩(옵션). Naïl에 대한 Claude의 생각(결정 아님): 앞서 권한 "시야 맞추기를 v1.0.4로"는 조사 뒤 한 걸음 물린다 — 방이 320×192 한 화면이라 넓은 화면에서 옆 방이 보이는 것이 Gungeon이 말한 문제 그대로다. 싼 것부터: (1) 폰(20:9, 양옆 240px)의 띠에 터치 버튼을 옮기고 띠를 굴 흙빛 테두리로, (2) 시야 맞추기는 확인용 줄로 16:10·20:9·4:3 화면을 찍어 옆 방이 얼마나 보이는지 본 뒤 사장이 판정, (3) 스무딩은 브라우저 창에만 도움이라 뒤로. 사장에게 이 요지를 보고하고 설문 `q3-d-fill`의 보기를 조사에 맞춰 고친다(보기: 띠에 터치 버튼·테두리 / 시야 맞추기 시안 먼저 / 지금대로)
- [x] **갈래 규칙을 바꿈(0314, 사장 2026-12-02)**: 1.0.x 고침·더하기는 `release/v1.0`에 커밋하고 `release/v1.1`에 합친다, v1.1에는 2장만. 이날 `release/v1.0`을 v1.1 머리로 빨리 감기해 둘을 같게 맞췄다(2장 코드가 아직 없어 골라 옮긴 것 없음). Dependabot도 `release/v1.0`으로
- [x] **1.0.x 고침 — 굴의 빛과 그림자(0312, 사장 2026-12-02)**: ① 문가의 야광버섯이 캐릭터를 가리던 것(몸을 빛 패스에서 그렸다) → 몸은 정렬 그리기 `Drawable::Lamp`, 빛만 빛 패스 ② 어두운 지대에서 적이 안 보이던 것 → 적·길동무·이웃의 몸 둘레 어둠을 걷고(`LightKind::Aid`) 어둠을 낮춤(심층 0.78 → 0.66·흰 실 0.55 → 0.50·물길 0.62 → 0.56, 그늘빛 `Biome::shade`) ③ 굴의 빛마다 스프라이트 모양 그림자(센 빛 둘, 겹친 자리는 더 어둡게 — `lamp_casts`·`draw_lamp_shadows`, 그루터기·돌도) + 야광버섯 바닥 빛 웅덩이 ④ 하늘빛 그림자(사장 "광원은 태양도 포함 — 그림자 없는 세계는 없잖아?"): 빛에서 먼 자리에도 늘 오른쪽 아래로 눕는 그림자(`Biome::sky_shadow`·`sky_cast`, 곁의 센 빛이 메운다, 바닥 장식은 굽기). 헤드리스 앞·뒤 스크린숏으로 확인, 쉼터·마을 그림자는 그대로
- [x] **판정(설문 2026-12-02 — 위 "설문 답"): 굴의 빛과 그림자** — 개발 → 환경 → "환경: 어두운 심층"·"환경: 물길 굴"·"실타래 굴: 심층": 어둠이 너무 옅어지지 않았는지, 적 둘레의 밝은 자리가 어색하지 않은지, 그림자 진하기(`LAMP_SHADOW_GAIN`·`MAX`). 실기(핸드헬드)에서 끊기지 않는지
- [x] **정할 것(설문 2026-12-02 — 위 "설문 답"): 방이 따로 노는 느낌·지도(사장 2026-12-02 "각 스테이지가 너무 따로따로 방처럼 … 반복하다 보면 지루해짐, 지도도 챕터 2를 대비하면 더 고도화 필요")** — 제안 A~G는 `docs/research/2026-12-02-den-continuity.md`. A(넘겨다보는 카메라, 0313)만 실험으로 들어감 — 개발 → 모험 → "던전 바로"에서 문 쪽으로 걸어 본다

### v1.1 "건네주는 빛"(0304, `release/v1.1`, 2026-11-23 시작) — **v1.0.2로 냄(2026-12-01, PR #33)**
- [x] **버전 규칙(0310, 사장 2026-11-30 "지금까지 수정을 패치버전으로 올리고, 2장부터는 장마다 마이너 버전을")**: 장 = 마이너(2장 = v1.1.0, 3장 = v1.2.0), 그 사이의 더하기·고침 = 패치. 이 묶음은 v1.0.2(아래 줄들의 "v1.1"은 이것으로 읽는다). 갈래 이름은 그대로 — `release/v1.1`에 2장이 쌓이고, v1.0.2는 PR #30이 main에 들어간 뒤 `release/v1.1`의 끊는 자리(2장 코드 직전 커밋)를 `release/v1.0`에 합쳐 낸다. `Cargo.toml`은 아직 1.0.1
- [x] **v1.0.2 배포 준비(사장 2026-12-01 "1.0.1 머지해 주고, 1.0.2 배포 준비하자")**: 버전 1.0.2·version_code 99, `docs/releases/v1.0.2.md`, 공식 페이지 소식·마을 글(한·영 — 날짜는 Merge 날로 고친다)·나일 걷는 띠와 파비콘(새 나일), Epic content notes·토스 출시 노트·MS Store "새로운 기능" 1.0.2. 내기 전 확인으로 11개 언어 재주 화면(일시정지 탭 셋·큰 나무 창)의 글자 넘침 검사(F3)를 돌림
- [x] **내기 전 확인에서 찾아 고친 것(2026-12-01)**: 가방 탭 빈 칸의 설명이 개발 초기 임시 글("아이템은 2단계에서 들어온다. 지금은 틀만 있다", 11개 언어)이던 것 → 안내의 "무기·장신구는 상자, 가게, 이웃, 발자국 보상으로 얻는다" 첫 문장으로. 실의 꿈에서 지도 탭이 "1층 · 지대"와 임시 글("층 구조·방 연결은 3단계에서")을 보이던 것 → 제목은 "실의 꿈", 풀이는 뺌(`map_note` 키를 지움). `tools/site/make_images.py`가 도토 띠에서 죽던 것(`shifted`의 Pillow 읽기)
- [x] **11개 언어 글자 넘침 검사 결과(2026-12-01, F3 `ui::check`를 헤드리스로 — 일시정지 재주 탭 × 캐릭터 셋, 마을 큰 나무 창 × 탭 셋, 칸을 다 돎)**: 재주 탭은 11개 언어 다 걸리는 것 없음. 큰 나무 창은 일본어 셋·중국어(간체·번체) 하나가 줄 끝의 '。'를 다음 줄로 넘기지 않아(금칙) 경계 상자가 틀을 2~4px 넘는다 — 화면으로 보니 글자는 틀 안이라 그대로 둔다. 가방 탭의 일본어 "ナイルのどうぐ 1/15マス"가 '…'로 잘리던 것은 'マス'를 빼서 고침. PR #33(`release/v1.0 → main`)을 만듦
- [x] **내기 전 판정의 답(사장 2026-12-01, 설문)**: 판정 아홉(재주 칸 그림·고유 재주 셋·공격 예고 진하기·무기 14·장신구 24·부탁 물건 7·굴의 새 그림·빛과 매듭 표시·가방 빈 칸 글) **다 좋음**. 정한 것 — **이대로 낸다(사장이 Merge)** · Microsoft Store와 토스는 **1.0.2로 바로**("근데 아직 가입 프로세스 진행 중") · 재주 칸 표시 풀이는 안내에 **넣지 않는다** · 공식 페이지 스크린숏과 영상은 **다시 찍은 뒤에 낸다**
- [x] **v1.0.2 배포** — PR #33(`release/v1.0 → main`) Merge 2026-12-01(웹·APK·PC)
- [x] **공식 페이지 스크린숏 10장과 싸움 클립(한·영)을 새 나일로 다시 찍음(2026-12-01, 사장 설문 "다시 찍은 뒤에 낸다")**: 마을(등불·텃밭·우물이 보이는 장)·쉼터 둘·지대 넷·넓은 방·길의 주인·도토, 클립 20초(들쥐 대장 → 넓은 방의 나일·모모·도토 → 실타래 굴 → 길의 주인 모모). 길 지도 둘은 그대로(나일이 안 나온다). 찍는 도구를 다시 씀 — `tools/site/shots.js`가 개발 줄을 이름으로 찾는 몰이꾼(마을 기준선 도구와 같은 가짜 시계 틀), `steps_still.js`·`clip.js`는 걸음 파일. 옛 도구는 개발 메뉴 번호로 줄을 골라 묶음 탭 뒤로는 못 갔고, 옛 클립 시계로는 월드가 검게 찍혔다. 대체 텍스트·영상 설명을 새 그림에 맞춤(영어 영상 설명은 훨씬 옛 클립의 것이 남아 있었다). **영어 페이지는 영어 화면으로**(사장 2026-12-01 "영어로 찍어야 하지 않니" — 전에는 영어 페이지도 한국어 HUD 스크린숏을 썼다): `s_*_en.png` 10장을 따로 찍어 `site/en`이 쓴다
- [x] **v1.0.2를 냄(2026-12-01, PR #33 — 사장 "머지해 줘")**, Epic에 `1.0.2-15e3cca-windows`·`-macos` 올림(store-deploy `epic`, 활성화는 사장이 포털에서)
- [x] 상점 그림을 새 나일로(2026-12-01): Epic 캐러셀 6장·세로 표지, MS Store 스크린숏(영·한)·포스터 — `docs/epic/shots`·`epic_media.py`·`msstore_media.py`
- [x] **Epic 트레일러를 새 나일로 다시 만듦(2026-12-01, 사장 "트레일러 다시 만들어")**: 29.4초 1920×1080(들판 무리 → 넓은 방 → 콩이 → 모모 → 무무 → 마을이 자라는 네 단계, 효과음은 기록에서 다시 섞음), 덮개 둘. 녹화는 `shots.js`의 걸음 파일로 옮김(옛 방식은 월드가 검게 찍혔다), 소리 넘침을 막는 제한기를 `trailer.py`에. 영상은 레포에 넣지 않는다(대화로 전달)
- [ ] 사람: Epic 포털 — 1.0.2 빌드·그림(캐러셀 6장·세로 표지)은 Stage → Live까지 끝(사장 2026-12-01). **남은 것: 그 뒤에 올린 영상·덮개와 IARC 설문을 Push to Stage → 검토 → Live**(겨울 휴무 전 12-14까지 내기)
- [ ] **사람: Epic IARC 설문 다시 하기(2027-01-13 전) — 설문은 했다(사장 2026-12-01), Stage로 올리기와 대만·사우디 등급이 붙었는지 확인이 남음** — Epic 소식(2026-12-01): 사우디아라비아·대만은 지역별 등급이 있어야 팔 수 있다(IARC v10, 2027-01-13부터 Generic 등급 불가 — 없으면 그 두 곳에서만 살 수 없게 된다). 우리는 두 곳 다 팔고 있다(공개 가격 자료: TWD·SAR, $0.99). 포털의 "Retake the IARC Questionnaire" — 답은 그대로(폭력·결제·소통·확률형 변화 없음). **아직 검토에 내지 않은 업데이트는 등급을 더하거나 그 지역을 빼야 낼 수 있다**고 하니 1.0.2 업데이트를 낼 때 걸리면 먼저 한다. 다시 하면 Global Rating ID가 바뀌는지 보고 `docs/epic/store-text.md`와 MS Store 제출에 새 값을 쓴다
- [ ] 사람: Epic 겨울 휴무(2026-12-21~2027-01-01) — 상점 글·빌드·오퍼 검토는 **12-14까지** 내야 제때 본다. 문의는 EOSHelp 대신 Developer Issue Reporting(Epic Developer Community)
- [x] 이웃 등불 장치(`src/lanterns.rs`, 마을 창 "등불" 탭, 셋째 뒤 이웃 곁 등불) + 포포 세 장면 열한 언어
- [x] 나머지 다섯 이웃(보리·모모·도토·콩이·토끼풀) 15장면 열한 언어·표 `lanterns::ALL` 여섯 줄(짝 이웃·부탁·엔딩 조건, 시험 `neighbors_show_up_and_wait_for_their_pairs`) — 사장 "응 계속해" 2026-11-23
- [x] 다섯 이웃 장면 글 결 확인 — 닫기 판정에서 좋음(2026-11-30)
- [x] 앨범 다시 보기(이웃 × 셋 칸, 고르면 마을 배경으로 그 장면 — 이름 카드 + 대화창)·수첩 "이웃 곁의 등불" 한 줄
- [x] 마을 텃밭(G1): 뿌리 길 오른쪽 아래 칸 셋(`f`), 꽃씨 6·산딸기 씨 4 마을 씨앗, 런을 떠날 때마다 한 단계·둘이면 다 자람, 산딸기는 다음 런 가방(짐 한도와 따로)·꽃은 마을 열 자리에 옮겨 심기, 안내 "텃밭"
- [x] 경제 점검(0305)·화단 꽃 일곱 + 돌려 심기·바탕 들꽃(CC0 Idylwild·SpiderDave, 0306)
- [x] 텃밭 결(값·자라는 속도·칸 자리·화단 꽃·바탕 들꽃 그림 결) — 닫기 판정에서 좋음(2026-11-30). 배포는 v1.0.1이 상점들과 나간 뒤에 이어서
- [x] **v1.1 닫기 판정(설문 https://claude.ai/artifact/Ta7KUkmq5ZPVCBvvM2sK5A, 2026-11-30 — 사장 "이제 다음 진행하자" → "v1.1 닫기부터")**: 남은 확인을 한 장에 모음 — 등불 이야기 열여덟 장면의 글·등불과 흔적의 새 그림·텃밭(값·속도·그림·터치)·꾸미기와 물 그림 / 고친 것(우물·발자국의 부탁 추적·받기 상자) / 새 Naïl 그림 다섯(크기·서기와 걷기·파고들기·치기·맞음) / 정할 것 넷(등불의 뜻·v1.1을 닫는 뜻·배포 시점·코드로 그린 나머지 그림). 볼 수 있게 개발 메뉴 "장소"에 확인용 줄 셋을 더함: **확인: 등불 이야기**(반딧불 4000, 열여덟 장면을 다 건넬 수 있다)·**확인: 들어 둔 부탁**·**확인: 찾은 부탁** + 시험
- [x] **닫기 판정의 답(사장 2026-11-30)**: 판정 열일곱(등불 글과 그림·흔적·텃밭·꾸미기와 물·우물·부탁 추적·받기 상자·새 Naïl 다섯) **다 좋음**. 정한 것 — 등불은 **첫 등불부터 곁에 걸리고 들은 이야기 수만큼 유리 속 반딧불이 는다** · v1.1은 **이 판정에서 나온 것을 고치면 닫는다**(배포는 따로, 그 뒤 2장 시작) · 배포는 **v1.0.1이 상점들과 나간 뒤에 이어서** · 코드로 그린 나머지 그림은 **v1.1에 넣는다, 줍는 것부터**
- [x] 등불의 뜻(0304 덧): `village::State::lamps`를 수(0~3)로 — 첫 이야기부터 이웃 곁에 등불, 유리 속 도는 반딧불 점이 하나·둘·셋, 빛도 단계마다 커진다. 수첩 "이웃 곁의 등불" 줄은 첫 등불부터 보이고 글을 고침(열한 언어)
- [x] **줍는 것 그림 다섯(사장이 받은 시트 F1·F2, 2026-11-30)**: 반딧불·씨앗·뿌리 심장·산딸기·쥬시 지렁이 → `tools/art/loot_ai.py` → `assets/art/loot.png`(16칸). 바닥·퀵 슬롯·마을 창 짐·안내 그림이 같은 그림을 쓴다(`art::draw_loot_art` — 그리는 곳이 열다섯이라 인자로 넘기지 않는다, 없으면 옛 코드 그림). 반딧불은 사장 "좀 더 작고 빛나야"로 6×5·꽁무니 테두리 없이, 빛은 더하기 패스에서만(보통 섞기의 반투명 원은 올리브색 덩어리가 됐다 — KB에 있던 것, 이제 도트를 고칠 때는 KB 노트를 먼저 읽는다). 시험 `loot_cells_match_the_sheet`, `check_rebuild.py` 25장
- [x] **무기 그림 G1·G3(사장이 받은 시트, 2026-12-01)**: Naïl 발톱 넷·도토가 던지는 것 다섯 → `tools/art/gear_ai.py` → `assets/art/gear.png`(16칸, 칸 번호 = 무기 번호). 가방 칸·획득 창·바닥 무기가 같은 그림(`art::draw_gear_art`), 그림이 없는 무기는 옛 코드 그림. 가는 발톱은 줄이기 전에 굵힘. 개발 "떨어지는 것 확인" 위쪽 줄에 무기 열다섯을 놓았다
- [x] **모모의 뒷발 무기 다섯(G2를 파란 바탕으로 다시 받음, 2026-12-01)**: 처음 것은 바탕이 흰색에 가깝고 발이 잘려 쓰지 않았다. 다시 받은 `gear_g2_v2.png` → `gear.png` 칸 4·6·7·8·13 — 무기 열넷이 다 그림(독 발톱 자리만 빈 칸)
- [x] **장신구 그림 스물넷(사장이 받은 시트 H1~H4, 2026-12-01)**: `tools/art/charms_ai.py` → `assets/art/charms.png`(16칸, 칸 번호 = 장신구 번호). 가방 칸·획득 창·바닥이 같은 그림(`art::draw_charm_art`). 개발 "떨어지는 것 확인" 아래쪽 두 줄에 스물넷을 놓았다
- [x] **남은 코드 그림을 화면으로 보고 나쁜 것 고르기(사장 2026-12-01 "확인해 보고 퀄리티가 나쁜 걸 골라내자")**: 개발 메뉴 스물다섯 줄을 찍어 봄 — 그림으로 바꿀 것 여덟(문가 야광버섯 = 글자 T·부탁 물건 일곱·실의 기억·가시뿌리 덤불·Naïl 드릴 = 흰 세모·바닥 실 그물·묻힌 도토리·재주 나무 칸 그림), 코드로 고칠 것 둘(빛 밑의 회색 원판·매듭 표시 네모), 그대로 둘 것과 못 본 것은 `docs/art/code-drawn-inventory.md` "화면으로 본 판정"
- [x] **판정에서 코드로 고칠 것 둘 + 실의 기억(사장 2026-12-01 "응 진행하자")**: 빛 밑의 회색 원판 → 세 겹으로 푼 더하기 빛(`lights::soft_glow` — 야광버섯·심층 빛 알갱이·이야기 물건), 가장 깊은 곳 매듭 표시 네모 → 둥근 실뭉치, 실의 기억 → 장신구 "할매의 실" 그림을 같이 씀
- [x] **공격 예고를 더 투명하게(사장 2026-12-01 "공격 예고가 너무 찐해 — 뚜렷하게 보이면 안 되고 안내의 뜻이니 투명도가 있었으면")**: 잉크 0.25 → 0.14·가운데 X 0.5 → 0.3·빈 안쪽 0.03 → 0.02(`render/fx.rs TELE_INK_*`). 설정 기본값(50%)에서 다 찬 띠가 0.18 → 0.10 — 풀밭에서 짙은 그늘 띠로 보이던 것이 옅은 띠로. 설정 "공격 예고" 100%면 0.20. 0198 뒤로 이 말을 적어 둔 기록은 찾지 못했다(누락이었다면 여기서 닫는다)
- [x] **(좋음 — 사장 2026-12-01 설문) 예고 투명도가 맞는지**(개발 → 전투 → "들쥐 3마리": 돌진 띠. 더 옅게·덜 옅게는 `TELE_INK_*`의 `a` 한 숫자)
- [x] **시트 K1~K3(사장이 받은 그림, 2026-12-01)**: 굴의 것 다섯(문가 야광버섯·가시뿌리 덤불·묻힌 도토리·바닥 실 그물·Naïl 드릴) → `den.png`, 부탁 물건 일곱 → `quests.png`(굴 바닥·획득 창), 장신구 깍정이 모자·촉촉한 흙은 다시 받은 그림으로. 드릴은 나아가는 쪽으로 돌리고 위아래로 번갈아 뒤집어 돈다
- [x] **재주 나무 칸 그림을 "동작 그림 × 바뀌는 것"으로(사장 2026-12-01 "응 그러자. 고유 재주는 받고")**: 덤 서른하나·고르기 스물넷을 터치 버튼의 동작 그림 + 5×5 표시 열로(`app/tree.rs boon_pic`·`pick_pic`), 칸 14 → 18, 큰 나무 창·일시정지 재주 탭 줄 간격을 맞춤. 고유 재주 셋은 그림을 받는다
- [x] **고유 재주 그림 셋(사장이 받은 시트 L, 2026-12-01)**: 독 발톱·가시 발·갈라지는 열매 → `tools/art/sig_ai.py` → `assets/art/sig.png`(16칸), 재주 나무의 고유 재주 칸이 그림으로
- [x] **(좋음 — 사장 2026-12-01 설문) 재주 칸을 게임에서 보고 좋은지**(마을 큰 나무·일시정지 재주 탭 — 표시 열의 뜻이 바로 읽히는지, 안내에 표시 풀이 한 줄이 필요한지)
- [x] **2장의 자람(0311, 사장 2026-12-01 "응 그러자")**: 제안 셋과 ChatGPT 검토(`docs/research/chatgpt-2026-12-01-chapter-2-growth.md`)를 합친 다섯 — 맞잡은 손 = **배운 손**(지역이 풀리면 그 이웃의 함께 치기가 남고 하나를 골라 낀다) · 굴에서도 낀 손이 나온다("굴에는 아무도 없다"를 바꿈) · 새 사람들에게 등불(지역마다 한둘, 이야기 + 지도의 불빛 + 배웅 — 본편의 조건 아님) · 장신구 셋째 칸(수관 마을이 풀릴 때, 조건 없이) · 발자국의 지역 목표(한 일을 적는 것). 규칙은 `chapter-2/systems.md` S7b, 등불을 받는 이는 `chapter-2/regions.md`. 문서만 — 코드는 v1.0.2를 닫은 뒤
- [ ] **사람(2장을 만들 때): 자람의 출발안 판정** — 곁 = 동행·그 밖 = 낀 손이 손에 붙는지(T3 시험), 달려온 이웃의 짧은 꼴, 등불을 받는 다섯과 배웅, 주인 셋을 넣을지, 값(0311 "출발안으로 둔 것")
- [x] **(좋음 — 사장 2026-12-01 설문) 새 그림을 게임에서 보고 좋은지**(가시뿌리 덤불이 어두운 굴에서 충분히 보이는지 — 몸이 짙은 자주라 어둡다, 드릴이 달릴 때 어색하지 않은지, 갈대 피리가 가는 막대로 읽히는지). 재주 나무 칸 그림 서른여섯은 그 뒤에 따로 정한다
- [x] **(좋음 — 사장 2026-12-01 설문) 장신구 그림을 게임에서 보고 좋은지**(개발 → 아이템 → "떨어지는 것 확인" 아래 두 줄, "장신구·필살기 확인"의 가방) — 깍정이 모자·촉촉한 흙이 갈색 무더기로 읽혀 무엇인지 알기 어렵다(다시 받을지), 솔방울 목걸이가 가늘다
- [x] **(좋음 — 사장 2026-12-01 설문) 무기 그림을 게임에서 보고 좋은지**(개발 → 아이템 → "떨어지는 것 확인"의 위쪽 줄, "무기 비교"의 가방) — 새싹 발톱이 화분처럼, 가시덩굴 각반이 초록 덤불처럼 읽히는지
- [x] **(좋음 — 사장 2026-12-01 닫기·내기 전 판정) 줍는 것 그림을 게임 화면에서 보고 좋은지**(개발 → 아이템 → "떨어지는 것 확인") — 좋으면 **v1.1을 닫는다**(배포는 v1.0.1이 상점들과 나간 뒤에 이어서). 그 뒤 2장 시작
- [x] 리팩터링 0307 1단계: R41(마을 상태 = `village::State::of`, 재주를 깨우거나 발자국 반딧불을 받은 뒤 우물 반딧불이 바로 따라옴)·R43(저장은 `App::write_profile` 한 곳 — 꾸미기·큰 나무·발자국 보상에서도 그 자리에서 업적)
- [x] 리팩터링 0307 2단계: 화면 기준선이 같은 그림을 내게(가짜 시계 `pauseAt`·확인용 줄 난수 고정), R45(`draw_sorted` 단계)·R44(이웃의 몸 하나)·R42(마을 창 = 줄 표 하나 + `VillageUi` + 한마디의 기분) — 기준선 66장으로 견줌. 겉으로 바뀐 것은 텃밭에서 심거나 거둔 뒤 포포가 웃는 것 하나
- [x] Naïl v5(0308, 사장 2026-11-27): 초상화 얼굴에서 다시 받은 시트 둘 + 걷기 영상 네 칸, 칸 28 → 32, 눈 도장·감은 눈·물들인 외곽선·안쪽 선, 머리 0.85배(포포와 나란히), 땅 단면 그림의 털색 맞춤, 파고들기 두 칸(영상)·솟구치기 칸(시트 B)·맞음과 쓰러짐(영상)·치기 여섯 칸(영상). 사장 확인 좋음(설문 2026-11-30). 공식 페이지·상점 그림은 v1.1 낼 때 다시 찍는다
- [x] 텃밭 씨앗 바꾸기를 터치로(사장 2026-11-28 "터치스크린으로 어떻게 다른 식물을 고를 수 있지?"): 이름 곁의 "◀ ▶"가 글자뿐이라 터치로는 못 바꿨다 → 자세히 칸에 누르는 ◀ ▶ 단추(`Hit::PackStep`을 같이 쓴다), 왼쪽은 이제 앞 씨앗으로 돌아간다(전에는 좌우 모두 다음 씨앗)
- [x] 들어 둔 부탁을 발자국에서 추적(사장 2026-11-28 "이웃의 부탁은 어떻게 추적할 수 있지?"): 어느 부탁을 받았고 찾았는지 보여 주는 곳이 없었다 → 발자국에서 들어 둔 부탁은 받을 것 바로 다음 줄·채운 네모·강조 색, 못 찾았으면 숫자 자리에 "찾는 중"(`j_quest_seek`, 열한 언어), 찾았으면 설명 자리에 누구에게 가져갈지(주웠을 때의 글). `journal::quest_of`·`is_open_quest` + 시험
- [x] 발자국의 받기 상자를 누르면 받는다(사장 2026-11-28 "버튼처럼 생겼는데 동작 안 하니 이상함"): 전에는 고른 줄을 한 번 더 눌러야만 받았다 — 그 방식은 그대로 두고 상자도 같은 일을 한다(누르는 자리는 상자보다 위아래 4px 넓게)
- [x] **2장 방향과 시나리오의 뼈대(0309 · `docs/chapter-2.md`, 사장 대화 둘 + 설문 2026-11-30)**: 가운데 수수께끼는 **어긋나는 길**, 지역은 정해진 순서의 다섯(햇볕 언덕 → 물가 숲 → 수관 마을 → 잊힌 정원 → 바람 너머), 앞 사건의 풀림이 다음 사건의 조건, 추구미는 크로노 트리거(있는 사람 먼저·웃음은 성격에서), 나들이 구조·쓰러지면 포포가 야영 자리로·발견한 굴·굴파기는 싸움의 수. 대화의 안 가운데 인과의 사슬·지역의 주인 다섯(황새·비버·까치·어치·거미)·거점(마을)은 대안으로 바꿨다 — 설문 2에서 판정받음(아래 줄). **시작은 v1.1을 닫은 뒤, 다 만든 뒤 통째로** — 그 전에는 시험 줄도 만들지 않는다
- [x] **2장 설계를 만들 수 있는 단위로(사장 2026-11-30 "설계는 충분히 구체적이어야 개발 중에 다른 방향으로 빠지지 않는다")**: `docs/chapter-2.md` 0장 "방향을 지키는 것"(바꾸지 않는 것 열다섯 + 깨졌는지 보는 물음 · 말하지 않는 것 · 맞추는 것 · 새고 있다는 신호) + `docs/chapter-2/systems.md`(놀이 규칙 S1~S10: 나들이·자라는 지도·포포·싸움과 지키기·지역의 놀이 아홉·굴·보상·화면·기록 키·하지 않는 것) + `docs/chapter-2/regions.md`(프롤로그와 다섯 지역: 지도·사건 단계 스물여덟·사람과 말·적·주인의 수·고르는 일·풀린 뒤·하지 않는 것·판정). 문서만 — 코드와 시험 줄은 v1.1을 닫은 뒤
- [x] **2장 설문 2의 답 반영(사장 2026-11-30)**: 사슬·사람 배치·되풀이·방울 확정, 두건·끝 장면의 실은 뺌, 거점의 물건은 마을 뒤편의 새 자리 **길머리**로("큰 나무 마을은 너무 붐빈다"), 포포는 좌판을 등에 지고 샘물 병을 찬다, 이름 여덟(나래·가람·토담·쿠리·덤이와 누리·아람·고비), 콩이는 물에 들어가지 않는다(세띠아르마딜로), 마지막의 끝은 받아치기 대신 **줄 끝을 잡고 달려 건다**. 습성 교차검증은 KB 동물 노트에
- [x] **2장 설문 3의 답 반영(사장 2026-11-30)**: 길머리·어치·포포의 등짐과 병 확정, 마지막의 끝은 받아쳐서 세 번 건다(되돌림), 이름 여덟은 뺌(후보를 다시 냄), "새로운 도전을 두려워하지 말자" → 지키는 것 A9 고침·A16 더함 + **도전하는 시스템 다섯**(`docs/chapter-2/systems.md` S11: 걷는 지도·높낮이·동행과 함께 치기·움직이는 싸움터·모는 나룻배, 저마다 물러설 자리), "대사 전문까지" → **`docs/chapter-2/script.md`**(컷씬 47개 한국어 초고)
- [x] **2장 설문 4의 답 반영(사장 2026-11-30)**: 도전하는 시스템 다섯 확정, 대사 초고의 말투 좋음, 이름은 라미 그대로·늙은 거미 = **조청 할배**(나머지 여섯은 "이 가운데 없다"). 구역 배치 지도 초안 **`docs/chapter-2/maps.md`**(걷는 지도 한 장 + 지역 지도 열세 장, 배치에서 지키는 것)
- [x] **2장 설문 5의 답 반영(사장 2026-11-30)**: 이름의 꼴 = 라미 같은 부드러운 두 글자 · 황새 **두두** · 수달 나루지기 **미루** · 어치 **토리**(도토 + 토리 = 도토리) — 대사·명세의 화자 줄과 이름 카드에 반영
- [x] **2장 설문 6의 답 반영(사장 2026-11-30) — 설계를 닫음**: 비버 **다루** · 하늘다람쥐 바구니지기 **하미** · 까치 내외 **마리와 모리**. 이름 여덟이 다 정해졌고 사장 확인 전인 것은 없다
- [ ] **2장 만들기 시작(사장 2026-12-07 "구체적인 챕터2 구현 계획을 세우고 개발 진행하자")**: 이정표 M0~M9와 판정 자리 ◆1~◆8은 `docs/chapter-2/plan.md`(지금 위치도 거기). M0~M4 끝(2026-12-08 — M4 햇볕 언덕 세로 조각: 마을의 뿌리 문 → 초록 가장자리 → 언덕의 사건 넷·고르는 일·풀뿌리 굴·언덕 무기·야영 물건·동행 수다, 결정 0342~0358, 개발 → 2장 시험 "1장 참 엔딩 뒤부터"부터 이어 걷는다). 다음은 ◆3 설문 https://claude.ai/artifact/6paQK7fVtH4vuFLX2CjV16 → 답 0359(계획대로 물가 숲 · 언덕 남은 그림은 지금 · 물가 숲 그림은 시작할 때). **다음 M5 물가 숲**, 사장: 그림 원본 — 언덕 소품 셋(`docs/art/ch2-hill-prompts.md` 10)·물가 숲 1~2(`docs/art/ch2-waterwood-prompts.md`)
- [x] **리팩터링 0307 3단계 R46 끝(2026-12-07, 2장 시작 전 — `docs/chapter-2/plan.md` M0)**: `world.rs` 5,489줄 → 1,487줄 + `world/{fx,hazards,strike,story,deep,tests}.rs`(본문 그대로, 옮긴 비공개 항목만 `pub(super)`), 시험 이름 428개 앞뒤 같음. `release/v1.0`에서 하고 `release/v1.1`에 합쳐 두 갈래가 같은 꼴이라 뒤의 1.0.x 패치도 저절로 합쳐진다. 옛 줄: PR #30은 Merge됐다 — 1.0.x 일이라 `release/v1.0`에서, v1.0.3의 굴 고침(같은 파일)이 끝난 뒤에, 동작을 안 바꾸는 옮기기만 작은 걸음으로(사장 2026-11-27 "합치고 하자, 임팩트가 적은 방향으로"). R47(`App` 상태 묶음)은 미룸
- [x] 판정 1차 반영(사장 2026-11-27, 설문 페이지 — 0307 "판정 1차"): 우물 반딧불이 보이게·돌 우물은 길을 막는다·갈대 피리 소리 줄이기·등불과 텃밭 탭의 설명 자리·오른쪽 위 글자·포포 초상화 테두리·확인용 줄 이름
- [x] 판정 2차 반영(사장 2026-11-27, 0307 "판정 2차"·"새 그림 넣기"): 우물의 막는 자리·수첩 물웅덩이 줄·쉼터 가게 초상화 테두리, 나노바나나 새 그림(등불·흔적 일곱·바람종·깃발 줄·실 그네·실 고리·텃밭·물). 남은 "등불의 뜻"은 닫기 판정에서 다시 묻는다
- [ ] 사람: 개발판에서 마을 창 한 바퀴(꾸미기·짐·등불·수첩·텃밭) — 리팩터링 뒤 달라 보이는 곳이 없는지. 등불·텃밭 결 검토는 이 구조 위에서
- [ ] 사람: 개발판에서 큰 나무에서 재주를 깨운 뒤 돌 우물 위 반딧불이 주는지(맡긴 반딧불 400 → 399 이하로 내려가는 깨우기에서 한 단계) 한 번 봐 주기

### v1.0.1 — 상점과 함께 내기(2026-11-23, 사장 "Ms store 준비되면 1.0.1 같이 배포하자")
(처음 계획은 "PR #30은 MS Store 인증이 끝날 때까지 Merge하지 않는다"였다 — Epic이 먼저 나가 있어 기다리지 않고 2026-12-01에 Merge했다, 아래. MS Store·토스는 1.0.2로 바로 낸다.)
- [x] 버전 1.0.1·version_code 98, `docs/releases/v1.0.1.md`, 공식 페이지 소식(한·영 — 날짜는 Merge 날로 고친다), Epic content notes 1.0.1, 토스 1.0.1 출시 노트
- [x] MS Store 상점 그림(`tools/store/msstore_media.py` → `docs/msstore/media/`)·등록 글(`docs/msstore/store-text.md`)
- [ ] 사람: MS Store 계정 → 이름 예약 → "제품 ID" 세 값 → (Claude) `pc/msix/identity.env` 커밋 → store-deploy `msstore` → 사람: Partner Center 제출(1.0.2로 — 가입 진행 중, 사장 2026-12-01)
- [x] (Claude 실행 · 사람 승인 2026-11-23) store-deploy `epic` → Epic 아티팩트에 `1.0.1-9b4480d-windows`·`-macos` 등록, `toss` → 1.0.1 번들(deploymentId `01a208a4-c5b8-72c6-b12c-19e46f069850`, 메모 `v1.0.1 · 9b4480d — 1.0.1 후보`) — 올리기만, 출시는 아직
- [ ] 사람: 토스 앱으로 번들 실기(QR — 내려 두기·큰 나무 고르기 칸) — 1.0.2 번들을 올린 뒤에(store-deploy `toss`)
- [ ] 사람: Windows PC(VC++ 없는 것이면 더 좋음)에서 zip(Release `v1.0.2`의 Windows 묶음)이 켜지는지
- [x] **Epic은 1.0.1이 나가 있다(2026-12-01 확인)**: store-deploy `epic-list`(BuildPatchTool `ListBinaries`, 읽기만)로 봄 — `1.0.1-9b4480d-windows`·`-macos`가 **Live**(라벨 2026-11-25), `1.0.0-be1ac3f`는 Rollback. 사장이 포털에서 활성화했다. 웹·APK·PC Release는 아직 1.0.0(PR #30 열림) — "같은 날"은 이미 어긋났다
- [x] **v1.0.1을 냄(2026-12-01, 사장 "1.0.1 머지 리퀘스트 머지해 주고")**: Epic이 먼저 나가 있어 MS Store를 기다리지 않았다. 소식 날짜를 12-01로 고쳐 PR #30 Merge(Claude, 사장 지시) → Release `v1.0.1`·웹·APK·iOS·페이지 성공
- [ ] MS Store·토스는 아직 게시 전 — **1.0.2로 바로 낸다**(사장 설문 2026-12-01, MS Store는 가입 진행 중): 준비되면 store-deploy `msstore`·`toss`를 1.0.2(또는 그때의 최신 1.0.x)로 다시 돌린다
- [ ] Steam: 앱·데포가 준비되면 같은 판으로(아직 대기)

### 2026-11-23 수정 목록(0301·0302·0303)
- [x] Microsoft Store: store-deploy `msstore` → 서명하지 않은 MSIX(CI 통과, 35MB), Windows C 런타임 정적 링크(0301)
- [ ] 사람: storedeveloper.microsoft.com 계정(개인/회사) → 앱 이름 예약 → "제품 ID" 세 값을 알려 주면 `pc/msix/identity.env`에 넣는다 → 첫 제출·등급(Epic Global Rating ID 가져오기)·가격(`docs/msstore/store-text.md`)
- [x] M으로 메뉴 닫기·맞선 키 최근 입력 우선·수첩 이웃 아이콘·씨앗 주머니 반짝임·짐 ●○ 빼기·재주 목표 빼기·고르기 칸(0302)
- [ ] 사람: 개발판에서 수첩 이웃 아이콘·짐 꾸리기 그림·재주 고르기 칸(틀·한쪽 가지)이 눈에 맞는지
- [ ] 사람: 0303 제안 — 다회차 재화(이웃 등불·텃밭)·사이드 스토리·더 깊이 도망가는 누룩의 방향과 마일스톤

- [ ] **iPhone 가로 시작 여백(0296, 2026-11-19)**: 가로로 든 채 웹을 열어 아래·옆에 빈 띠가 없는지, 주소창이 접힐 때·돌릴 때도 꽉 차는지(iPhone 13 Pro Max) — 개발판 https://dev--nail-under-the-roots.netlify.app 에서 확인 뒤 배포 여부
- [x] **iOS 홈 화면 앱 가로 시작(0297, 2026-11-19 — 사장 실기 확인)**: 홈 화면에 깐 앱을 가로로 든 채 켰을 때 아래 띠 없이 꽉 차는지(0296으로 안 고쳐졌다 — 상자 높이를 lvh로 + 모자라면 화면 높이로). 앱을 닫았다 다시 열어 새 빌드인지 먼저

### 앱인토스(0299, 2026-11-20)
- [ ] 사람: 콘솔에 미니앱(게임) 등록 — 등급은 나중에 채널톡 문의(Epic IARC가 되는지, 안 되면 Google Play 등급으로)
- [x] API 키 → Environment `store` `TOSS_API_KEY`(사장 2026-11-20)
- [ ] 사람: Environment `store`에 Variable `TOSS_APP_NAME`(콘솔의 appName) → Actions → store-deploy → toss → 실행 요약의 테스트 스킴을 토스 앱에서 열어 실기(가로·X 버튼 겹침·뒤로 키·소리, 0300)

### 앱이 내려갔을 때(0298, 2026-11-19)
- [x] 게임 중 내려가면 일시정지 창 + 적기(모든 플랫폼), 웹은 탭이 숨으면 소리를 멈춘다 — 웹 연기 시험 `bg:` 통과
- [ ] 사람: 실기 — Android(홈 키·알림·전화 뒤 돌아오기)와 휴대폰 브라우저(탭 바꾸기)에서 소리가 멈추고 돌아오면 일시정지 창인지

### Google Play 준비(0295, 2026-11-19)
- [ ] 법적 이름 표기(사업자등록증 한글 그대로 / 홈택스 영문 상호로 통일) — D&B·결제 프로필에 똑같이
- [ ] 사업장 주소 공개 여부(유료 앱이면 Play에 보인다) — 옮길 거면 D-U-N-S 신청 전에
- [ ] D-U-N-S 조회(my.dnb.com/lookup) → 없으면 D&B 무료 신청(최대 30영업일)
- [ ] 번호가 나오면 Play Console 조직 계정($25), 개발자 이름 `Beardworks`
- [ ] 올리기 키(`docs/release.md` "Google Play") → Environment `store`에 `ANDROID_UPLOAD_KEYSTORE_B64`·`ANDROID_UPLOAD_KEYSTORE_PASS`
- [x] AAB 빌드(APK → aapt2 proto → bundletool, `tools/android/make_aab.sh`) + 16KB 정렬 검사 + store-deploy `play` — 첫 CI 결과 확인은 Claude

### 운영 웹판을 nail.beardworks.io/play/ 로(0294, 2026-11-18)
- [x] Worker `web-game-nail` 만들기(사장)
- [x] API 토큰(Worker `web-game-nail` Editor + beardworks.io Workers Routes Edit) → GitHub Environment **`web-production`에만** `CLOUDFLARE_API_TOKEN`·`CLOUDFLARE_ACCOUNT_ID`
- [x] PR #30(2026-12-01)에서 바뀜: 운영은 `nail.beardworks.io/play/`, 옛 Netlify 주소는 기록 넘김 페이지
- [ ] 확인: beardworks `ops/src/config.js` nail `prod`·상점 등록 정보의 웹 링크가 새 주소인지

### iOS ipa를 공식 페이지에(0291, 2026-11-10, main 패치)
- [x] Release에 `nail.ipa`(운영판, 서명 안 함 — 처음 하루는 `nail-ios.ipa`, #24에서 이름을 `nail.apk`와 같은 꼴로)를 붙이는 길(`release.yml` `ios` 잡·`build-ios.yml` `release_tag`), 공식 페이지 두 언어 "직접 설치" 칸·버튼·FAQ
- [x] PR #23·#24 Merge·build-ios 수동 실행(main, `release_tag` = `v1.0.0`)은 Claude가 함(사장 2026-11-10 "실행해") → v1.0.0 Release에 `nail.ipa`
- [ ] 문의가 오면: 설치·실행·패드 문제(실기 확인 없이 열었다, 사장 결정)

### 웹 호스팅은 나중에 Cloudflare로(0292, 2026-11-10 — 방향만) → 운영은 옮김(0294, 2026-12-01), Netlify는 개발판·넘김 페이지만
- [x] Netlify 요금제는 **Legacy**(월 100 GB, 사장 2026-11-10) — 급하지 않다, 상점 출시·홍보 전에 다시 본다
- [x] (거둠) Netlify 대역폭 지켜보기 — 운영이 Cloudflare로 옮겨 가 개발판·넘김 페이지만 남았다

### v1.0.0 정식 출시 — 나일의 생일(0289, 2026-11-10)
- [x] (v1.0.0은 2026-11-10에 나감) release/v1.0 → main PR이 합쳐지면 운영 배포 잡의 `web-production` 승인(Approve), Release `v1.0.0`에 `nail.apk`·PC 셋이 붙었는지, https://nail.beardworks.io 첫 화면 "정식 출시 2026-11-10"·"다음" 칸.
- [x] 상점판: Epic PC는 나갔다(2026-11-25 1.0.1 Live → 2026-12-01 1.0.2). Steam은 대기(아래 "v1.0 상점 출시").

### iOS 게임패드(0288, 2026-11-10, release/v1.0)
- [x] iOS 앱이 GCController를 프레임마다 읽는다(`src/input/ios_pad.rs`, 짝은 다른 패드와 같다, 첫 장치 = 터치, Info.plist 컨트롤러 키 둘)
- [ ] 사람: 실기 — 개발판 `.ipa`(Actions `build-ios` → `nail-ios-unsigned-dev`)를 Sideloadly로 깔고 블루투스 패드로 메뉴·걷기·조준·강타 모으기·일시정지·다시 붙이기·켠 뒤 붙이고 떼기·안내 글이 장치를 따라 바뀌는지(0288 "사람이 할 일")

### 개발판 APK가 켜자마자 죽던 것(0286, 2026-11-07, release/v1.0)
- [ ] 사람: 폰에 깔린 옛 "Naïl dev"(켜지지 않는 것, 패키지 `io.github.aimenjoe.nail.dev`)는 지우고, 미리 보기 Release `dev`의 새 `nail-dev.apk`를 깔기 — 패키지가 `io.github.aimenjoe.dev.nail`로 바뀌어 덮어 깔리지 않고 따로 깔린다. 개발판 기록은 원래 운영판과 따로였고 옛 개발판은 켜지지도 않았으니 잃는 것은 없다(패키지가 바뀌면 옛 개발판 기록 폴더는 새 개발판에서 안 보인다)

### v0.9.2 패치 — 돌진 띠 예고 = 몸이 닿는 순간(0285, 2026-11-07, main에서 합침)
- [ ] 사람: 웹뷰 개발판(0376) — 미리 보기 Release `dev`의 `nail-dev-web.apk`("Naïl dev (web)")를 깔고 블루투스·내장 패드로 메뉴·걷기·조준·강타 모으기, 소리, 몰입 전체 화면, 뒤로 → 일시정지, 홈으로 내렸다 돌아오기, Family Link로 Chrome을 막은 기기에서 켜지는지. 웹에 새 판이 올라간 뒤 셸을 다시 켜면 새 판인지(타이틀 구석의 버전 뒤 커밋 일곱 자)
- [ ] 사람: 손맛 판정 — 들쥐·뒤쥐·대장·콩이·무무 돌진에서 띠가 다 차는 때가 몸이 닿는 때와 맞는지, 멀리서 오는 돌진도 같은 박자로 받아쳐지는지

### v0.9.1 패치 — 키보드(사장 2026-11-05, release/v1.0에서 옮김)
- [x] 웹 키 입력: 포커스가 캔버스 밖이거나 `code`가 빈 키도 게임에(0278), 메뉴 뒤로에 회피 키 K(0280), iOS touchstart를 막지 않음(0281), 키는 자리로·이름은 배열 글자로(0282, Linux 자리 패치), 화살표 고정·WASD 다시 붙이기(0283)
- [x] 배포 파이프라인(0277 등): 웹 배포 build/publish + Environment(레포 Netlify 시크릿을 지웠으므로 이것 없이는 운영 배포가 건너뛰어진다), 액션 SHA 고정·Rust 1.99.1, 운영판 연기 시험·배포 확인. `build-desktop.yml`의 SHA 고정·상점 묶기는 v1.0과 함께
- [x] 알려진 문제: iPad 홈 화면 웹앱은 클릭으로 포커스를 주기 전엔 실제 키보드가 안 듣는다(사장 실기)
- [x] PR #12 Merge(사장 2026-11-05) → main을 release/v1.0에 합침
- [x] (v0.9.1은 2026-11-05에 나감) 운영 배포 승인(`web-production`) → v0.9.1 Release 확인

### v1.0 상점 출시(0276) — Epic은 나감(2026-11-25~), Steam 대기, `release/v1.0`
- [x] 범위(사장 2026-11-04): Steam 출시 + 버그 고치기만, OS 셋(Windows·Linux·macOS — 맥은 공증 없이 먼저), 업적 약 서른, Next Fest·데모 안 함, 모바일은 준비 중
- [x] S1 Steam 연동 뼈대(`steam` 기능·`src/steam.rs`, 없으면 조용히 그냥 켜짐) — 실제 Steam 클라이언트로는 앱 번호가 생긴 뒤
- [x] S2 업적 서른(`src/achievements.rs`, 저널 목표에서 빌림) + 등록표 열한 언어 + 일괄 올리기 CSV 둘 + 아이콘 60장 256px(`docs/steam/`, Steam 원문대로 2026-11-04)
- [ ] **사람**: 본인 확인 → 앱 만들기(앱·데포 번호), W-8BEN·은행, 빌더 계정, 업적 등록, Auto-Cloud 경로
- [x] 업적 API 이름 확정(`ACH_` 서른, 시험으로 얼림) · S3 코드: Steam 계정별 기록 폴더 + 옛 기록 가져오기(2026-11-04)
- [ ] S4 Steam 올리기(`store-deploy.yml`의 `steam` — 워크플로는 있다, 앱 번호 뒤에 값만) · S3 파트너 사이트 Auto-Cloud 설정 · S5 Deck · S6 상점 페이지(Coming Soon 2주 이상)
- [x] 배포 파이프라인 지키기(사장 2026-11-04, `docs/release.md`): 웹 배포 build/publish 분리 + Environment, CODEOWNERS, 규칙 `main-only`(사장만)·`release-branches`(사장·Claude), main은 PR을 사장이 Merge
- [x] 사람: 규칙 둘 + Environment 둘에 Netlify 시크릿(2026-11-04)
- [x] 사람: 레포 Secrets의 Netlify 두 값 지움, Actions 설정(포크 승인·기본 읽기 권한)(2026-11-04)
- [ ] (선택) Claude 앱 레포 범위 좁히기(github.com/settings/installations), 2단계 인증 확인
- [x] 코드·자료(2026-11-04, 실기 전): Epic XP 표·EOS 일괄 파일, `src/epic.rs`(기능 `epic`), PC 묶기 `tools/pc/package.sh`, `build-desktop` 상점 판, `store-deploy.yml`(Steam 베타 갈래·Epic UploadBinary)
- [x] Environment `store`와 Epic·토스 값, 비공개 에셋 레포 Release `eos`의 EOS C SDK zip·BuildPatchTool zip(store-deploy `epic`·`epic-list`·`toss`가 2026-11-23·12-01에 돌았다)
- [ ] 사람: Environment `store`의 Steam 값(앱 번호 뒤, `docs/release.md` "상점 업로드")
- [x] **Epic Games Store 출시(2026-11-25 1.0.1 Live, 2026-12-01 1.0.2)** — **2026-11-16 사장: 검토 통과, 상점 주소가 `https://store.epicgames.com/p/nail-under-the-roots-e118b5`로 바뀜**(공식 페이지·beardworks.io 링크도 바꿈). 반려 대응 기록은 `docs/epic/store-text.md`와 KB `guides/epic-games-store-review-and-release.md`. 남은 것: 상점이 아직 "출시 예정" — Offer Dates의 정해진 출시일·Push to Live·한국 지역 켜기(IARC 뒤)를 사장이 확인(사장 2026-11-04, 0276 E1~E5): 포털 가입·상품(2026-11-05 됨) → 클라이언트·EAS 브랜드 검토(자체 도메인 필요, 0276 "E1 메모") → EOS 업적 연동(`epic` 기능) → XP 1,000 표 → 빌드 올리기 → IARC·검토. Epic이 늦으면 Steam 먼저
- [x] 한국 등급(사장 2026-11-04): 등급 없이 열고, 적법한 민원·시정 요구가 오면 한국 판매 중지 또는 GCRB 등급(0276)
- [x] 사장(2026-11-04): 가격 $0.99, 레포 공개, 웹·APK 무료 전판 그대로 — Steam판은 응원값(0276 "사장 답 둘째"). 상점·Steam 소식에는 무료판을 알리지 않는다(Valve 규칙)
- [x] 키보드 기본값(0280, 사장 2026-11-05 — 0278 보조 키·0279 방향키는 거둠): 쿼터뷰 액션 관례대로 WASD + 오른손 J·K·L·I·Q/E·M 그대로, 메뉴 뒤로에 회피 키(K) — 확인 J·뒤로 K. 웹은 포커스가 캔버스 밖이거나 `code`가 빈 키도 게임에 닿게(0278, `web/nail-host.js`)
- [x] iPad 홈 화면 웹앱에서 실제 키보드가 안 듣던 것(0281): iOS에서 touchstart를 막지 않는다(WebKit 206887·276640)
- [x] 키는 자리로·이름은 배열 글자로(0282): Linux X11·Wayland도 자리(miniquad `pc_scancode`, Xvfb AZERTY로 확인), 이름은 웹(Chrome 계열)·Windows·macOS가 지금 배열 글자
- [x] 화살표는 늘 이동·WASD는 다시 붙이기(0283, 사장 2026-11-05): 조작 설정 첫 줄 "이동"(↑←↓→ 차례로), 기본값으로|돌아가기 한 줄
- [ ] **실기로 볼 것(0282)**: Windows·macOS를 프랑스(AZERTY) 배열로 — 조작 설정·튜토리얼에 ZQSD·A/E가 보이는지, 움직임은 그대로인지
- [x] 실기(0281, 사장 iPad 2026-11-05): 홈 화면 웹앱은 마우스로 한 번 클릭해 포커스를 주기 전엔 키가 안 듣는다 — **알려진 문제**로 둔다(저절로 포커스 안 감)
- [ ] **실기로 볼 것(0278·0280)**: 휴대폰 브라우저 + 블루투스 키보드에서 첫 화면부터 키가 듣는지(한글 입력 상태 포함), 기기·브라우저·키보드 앱 이름
- [ ] 출시 전 손질: 아래 쌓인 "실기로 볼 것", 번역 검수
- 자세한 순서·고려할 것은 0276 "현황"

### v0.9 "옆 굴"(0275) — 닫음, v0.9.0 배포 2026-11-04
- [x] 마일스톤 종류·자리(사장 2026-11-03): **넷째 길**, **엔딩 뒤 갈래**(셋째 길 끝에서 가장 깊은 곳 / 옆 굴)
- [x] 사장(2026-11-03): 이야기 **S1 물길**, 여는 조건 **엔딩 하나라도**, 지대 **물길 굴**, 주인 **무무**. 소리 넷 + 둘째 곡 셋(듣기 페이지 세 번). 무무는 이웃이 되지 않고 마을엔 샘이 다시 솟는 흔적만(마을이 좁다)
- [x] `release/v0.9`를 갈라 R38(마지막 길 `route::Leg`)·R39(쉼터 표 `camp::CAMPS` + 옆 굴 쉼터)·R40(옆 굴 소리 일곱)
- [x] P1: 엔딩을 본 기록이면 셋째 길 끝 출구에서 "가장 깊은 곳 / 물길 굴"을 묻는다(`Scene::SideAsk`). 처음 하는 사람에게는 묻지 않는다
- [x] P3 물길 굴 지대(`Biome::Water`) + 물살 장애물(`Room::streams`, 걷는 것을 흐르는 쪽으로 — 적도)
- [x] P4 잡몹 둘(사장 2026-11-03 고름): 가재(집게 띠 — 받아침, 맞으면 꼬리 쳐 뒤로 튀고 벽에 박히면 어질어질)·소금쟁이(물 위에서 빠름, 물결 고리 — 피함). 그림 오기 전엔 코드 그림
- [x] P5 주인 무무(눈먼 늙은 도롱뇽): 물줄기·미끄러져 돌진·꼬리 물결, 2단계, 만남·풀려남 컷씬, 마을 물웅덩이가 다시 솟는 샘·수첩, 실의 꿈 — 싸움 그림은 나노바나나 `mumu.png`(2026-11-04), 초상화·풀린 모습은 아직
- [x] P7 저널 둘("옆 굴"·"물길지기", 엔딩 뒤에만 보임)·안내 "물길"(옆 굴로 내려간 뒤)·도감 셋·사이트 한 줄(스포일러 없이)·색약
- [x] 무무 그림: 싸움 시트(`mumu.png`)·캐릭터 시트·초상화 둘(물든 칸 41·풀린 칸 42) 모두 받음(2026-11-04). 풀린 무무 월드 그림 `mumu_freed.png`(싸움 시트를 고쳐 그림)도 받아 풀려남 컷씬에 선다
- [x] 러시아어 이름 "Муму" 그대로(사장 2026-11-04)
- [x] 가재 시트 받음(2026-11-04) → `crayfish.png` 32칸
- [x] 소금쟁이 시트 받음(2026-11-04) → `strider.png` 32칸
- [x] 물길 굴 부술 것: 사장이 Sunnyside 시안 D를 고름(2026-11-03) → `Breakable::RiverStone`(팩에서 런타임에 읽어 외곽선·이끼, 레포엔 안 넣는다)
- [ ] **사람**: 무무·잡몹 둘·물길 굴 그림(나노바나나 — Claude가 하나씩 프롬프트 + 참조 그림을 주면 사장이 그림을 붙인다, 2026-11-03)
- [ ] **실기로 볼 것(개발판)**: 엔딩 본 기록으로 셋째 길 끝 출구 → 묻는 창, "물길 굴" → 옆 굴 쉼터·새 곡, 물살의 세기(개발 "환경: 물길 굴"·"실타래 굴: 물길"), 가재 꼬리 튀기·물결 고리 넓이·잦기(개발 "물길 굴 잡몹")

### v0.7.0 "놓아준 뒤"(0269) — **2026-11-02 배포**(사장 "2.1까지 + 홈페이지 → 배포", 2.10은 v0.7.x)
- [x] **계획 보기**(닫음 2026-11-03 — v0.7.0으로 배포됨): 요구 열 가지의 조사·순서·리팩터링 R31~R37·조건표(0269). 이름·범위(D1)
- [x] **먼저 고칠 결함 B1~B4**(D2, 사장 "v0.6.22로 배포해줘"): 참 엔딩만 본 기록의 `half_ending` 누락, 컷씬 흔들림, 개발 메뉴가 진짜 기록에 씀, 낡은 안내 글 → v0.6.22
- [ ] **v0.6.22 실기로 볼 것**: 참 엔딩만 본 기록을 불러와 마을에서 할매의 첫 한마디가 나오는지, 컷씬(대장 등장 등)의 땅울림이 컷씬 안에서 흔들리는지, 바뀐 안내 글(방 표지·화폐·무기 수)
- [x] **이야기 결정 D5~D10**(닫음 2026-11-03 — 0269 6절 끝 "사장 답"에 다 있고 v0.7.x에 들어감. D8의 B·C·D는 0273 실의 기억·이야기 조각이 D 몫을 했고 B·C는 하지 않는다): 누룩 힌트 어디까지·`half_3` 새 문장, 깊은 곳의 할매를 무엇으로 볼지, `half_5`와 마을 이사, 반딧불·씨앗 다회차 안(A + B/C/D), 씨앗을 누가 묻나(0265), 모모·도토 먼저 끝냈을 때 실뜨기
- [x] **작은 결정 D3·D4·D11~D14**(닫음 2026-11-03 — 0269 "사장 답": PWA 넣음, iPhone은 안내 한 줄만, 패드 진동 웹·PC, 흔들림/번쩍임 둘로, 꾸미기 숨기기 뺌, F2만 개발판): PWA와 데모, iPhone 홈 화면 기록(갈리는 것은 사장이 확인 — 안내만 할지 내보내기·가져오기까지), 패드 진동, 흔들림/번쩍임 설정, 꾸미기 숨기기, F1·F2 운영판
- [x] 반딧불 병 → **지움**(사장 2026-11-02 "잘 못 그리겠으면 그냥 삭제": 코드 그림이 나노바나나 그림과 맞지 않았다). 저널 "빛을 돌려주기" 보상은 마을 씨앗 15. 시트 C(꾸미기 여섯)는 여전히 선택
- [x] 안내·마을 수첩(2.6·2.7, 0269 구현): 방 안내 하나 → 다섯(싸움방·방 표지·길 위의 것·위험물·길 지도) + 그림 여섯, 마을 안내 → 셋(큰 나무·발자국과 짐·실뜨기와 꿈 — 할매가 온 뒤), 기록이 닿은 주제만 보이고 새로 열리면 금빛 점, 마을 창 셋째 탭 "마을 수첩"(장소·이웃 열셋, 이웃은 돌아온 뒤·할매는 온 뒤)
- [ ] **안내·수첩 실기로 볼 것**: 새 기록으로 시작해 안내 목록이 짧은지·첫 런 뒤 굴 항목이 점과 함께 열리는지, 수첩 글 어감(특히 할매·실 고리가 너무 많이 말하지 않는지), 월드에서 살펴보기(`Interact::Look`)를 더할지
- [x] 누룩 힌트(2.1, D5): 공식 페이지 할매 칸은 생김새·자리만, 이름 카드 "오래된 균사"는 놓아준 뒤에만(처음엔 "가장 깊은 곳"), 목표 글에서 "할매에게 이어진" 뺌, `half_3` "할머니… 나무가 목말라해요."(열한 언어), 어두운 심층·흰 실 굴의 버섯 셋 중 하나쯤 밑동에서 옅은 보라 실(글 없음)
- [x] 공식 페이지: 마을 스크린숏(새 꾸미기·우물 반딧불·돌아온 이웃), 마을·큰 나무 재주·브라우저(홈 화면에 추가·오프라인·가로)·플랫폼·기록 FAQ 글, 소식 v0.7.0
- [x] 배포 v0.7.0(사장 2026-11-02) + `release/v0.6` 지움, 앞으로 작업은 `release/v0.7`에서 바로
- [x] **2.10 할매가 올라온 뒤 이야기**(0270, 사장 "응 그러자"): 반쪽 뒤 할매는 실을 깊은 데 두고 온 채 마을에(한 번 줄), 참 뒤엔 눈을 뜬다(그림 칸 4·5·첫 한마디), 말 걸면 한마디 → 실뜨기, 이웃 다섯(콩이·토끼풀·수수·도토·집의 나일)의 할매 이야기 한 번씩, 다시 내려간 깊은 곳은 "할매가 두고 간 실", 이미 본 엔딩은 짧게, 모모·도토의 약속이 이뤄진 뒤 끝줄
- [x] 배포 v0.7.1(사장 "0.7.1 배포하면서 홈페이지 업데이트 하자", 2026-11-03): 2.10 이야기 + 공식 페이지의 낡은 글 여덟 고침(릴리스 절차에 "페이지 기능 글 대조" 더함)
- [x] **2.10 화면 확인**(2026-11-03, 헤드리스 웹 개발판): 반쪽만 본 기록 — 마을 할매 눈 감은 그림 → 말 걸기 한마디 → 실뜨기 창, 참까지 본 기록 — 눈 뜬 그림 + 참 뒤 한마디, 가장 깊은 곳 이름 카드 부제 "오래된 균사" + 놓아준 뒤 첫 세 줄, 짧은 엔딩 둘·이뤄진 약속 끝줄(개발 "이야기 일러스트"가 기록에 반쪽·참 엔딩이 있으면 `cutscene::release_preview`로 튼다). 한국어·일본어·독일어·러시아어로 찍고 F3 넘침 검사 깨끗, 새 줄 34 × 열한 언어는 글꼴 폭으로 재어 다 3줄 안
- [x] **대화창 장 넘김**(0271, 사장 "응 장 넘김으로 바꿔줘", 2026-11-03): 세 줄이 넘는 대사·내레이션은 잘리지 않고 "▼"마다 다음 장, "▼"는 글 칸 바깥으로(꽉 찬 셋째 줄과 겹침 고침). release/v0.7, 배포 전
- [x] **털빛·오늘의 굴 빼기, 저널 다듬기**(0272, 사장 2026-11-03): 털빛 목표 셋은 같은 단계 재화로(받았던 기록에 한 번 돌려줌), 새 목표 둘(부수기·모모 볼링), 오늘의 굴 목표는 뺌
- [x] 배포 v0.7.2(사장 "위 기능 삭제까지 넣고 0.7.x 버전 배포", 2026-11-03): 장 넘김(0271) + 0272
- [x] v0.8 준비(사장 "0.8 개발 준비하고, 진행하자", 2026-11-03): 갈래 `release/v0.8`, 계획·이야기 초안 0273(마일스톤 조건표 A1~A3·B1·C1)
- [x] 0273 채택(사장 권장안 넷: 이 줄기·한 런에 하나·B 넷(모모·도토·포포·보리)·그림은 프롬프트를 주면 사장이 그린다)
- [x] **v0.8 A 실의 기억**(0273 "구현 — A"): 반쪽 엔딩 뒤 둘째 굴부터 한 런에 한 조각 → 그림 + 내레이션, 여섯 다 보면 마을 할매 한 줄, 앨범 다시 보기, 저널·안내, 열한 언어. 새 그림 다섯 프롬프트는 `docs/art/nano-banana-prompts.md`
- [x] **v0.8 C 이야기 조각**(0273 "구현 — C"): 저널 보상 `Reward::Tale` 여섯(힘이 아닌 것), 앨범 이야기 칸, 새 목표 "모두 돌아왔다"
- [x] **v0.8 B 이웃의 부탁 넷**(0273 "구현 — B"): 포포·보리·모모·도토 — 부탁 → 굴에서 찾기 → 돌려주기 → 마을 흔적 → 이야기 조각
- [x] **획득 창**(사장 2026-11-03 "위에만 떴다 사라지면 못 본다"): 부탁 물건·뿌리 심장·처음 주운 꽃잎도 무기·장신구의 획득 창으로(0273 "획득 창으로"). 둘째부터의 꽃잎은 길 표시라 한 줄 알림 그대로(사장 "그대로 두고")
- [x] **배포 v0.8.0 "실의 기억"**(사장 "그대로 두고 v0.8.0 배포하자", 2026-11-03): A·B·C + 획득 창, 공식 페이지 소식·"더 있는 것"·"다음" 칸(스포일러 없이)
- [ ] 사장: 부탁 한마디·이야기 조각 글의 어감, 마을 흔적 넷의 그림
- [x] 실의 기억 새 그림 다섯(사장이 나노바나나로, 2026-11-03): `mem_forest`·`mem_drought`·`mem_alone`·`mem_first_sprout`·`mem_dyed_thread` — 받은 판·다시 받은 까닭은 `docs/art/nano-banana-prompts.md` "실의 기억 다섯". release/v0.8(개발판)
- [x] **v0.8.1 배포**(2026-11-03, 0273 "v0.8.1"): 부탁 셋 더(수수·콩이·토끼풀)·이야기 조각 셋·수첩 흔적 일곱·보리 피리 소리·도토 대사 + 실의 기억 그림 다섯
- [x] **v0.8.2 배포**(0274, 2026-11-03, 사장 "0.8.2 업데이트 하자"): 다시 시작·타이틀로는 묻는 창(기본 "취소"), 공터 굴 입구도 확인 버튼으로 내려가기, 일시정지의 Lab은 설정 아래·타이틀로 위, 첫 꽃잎은 공터 문 바로 앞
- [ ] 사장: 실의 기억 조각 글의 어감
- [ ] 2.10 사람이 볼 것: 글의 어감(할매의 "나는 그 애가 두고 간 실이란다" 등)은 사장
- [ ] **v0.7.0 실기로 볼 것**: 폰 홈 화면에 추가(Android·iPhone)·오프라인·Android 전체 화면 가로 잠금, 패드 진동, 맞을 때 다섯 단계의 세기, 마을 창 터치(두 번 눌러 사기·짐 빼기), 우물 반딧불이 보이는지, 해바라기 크기, 심층 버섯의 보라 실이 너무 옅거나 짙지 않은지, 처음 가장 깊은 곳 이름 카드

### 0264~0267 유지보수 패치(2026-11-02, v0.6.20) — 사장 확인
- [x] 설계 확인 일곱(0264) → 사장 답(0265): 이웃 말은 캐릭터별로(표 `story::CHATTER`), 선물은 본인 것(콩이), 회피 이름 캐릭터별, 물웅덩이는 제 모습, 실의 꿈·모모 둘째 만남 그대로
- [x] 저장은 5초 주기 대신 이벤트(0265: 방 경계·상자·물건·일시정지)
- [x] 무기 다시 짜기(0266, 사장 "무기는 리뉴얼 해도 좋아"): 캐릭터마다 수수 = 가벼운 것·콩이 = 무거운 것 — 모모 새싹 짚신·도토 해바라기씨(새), 도토 호두는 콩이로. 물웅덩이는 되돌림(Naïl만 있다)
- [ ] **새 무기 손맛**: 새싹 짚신·해바라기씨(개발 "무기 비교"에서 모모·도토로), 씨 그림이 보이는지
- [x] **도토 `doto_t_true`**(사장 "좀더 자연스러운 쪽으로", 2026-11-03): `true_1`을 "나일은 도토가 잊었던 씨앗을 찾아 할매 곁에 놓았다"로, 도토 두 줄도 그에 맞춰(열한 언어)
- [ ] **새 대사 어감**(0264 표 18줄 + 0265 표: 수수·콩이가 모모·도토에게, 콩이의 선물 말·Naïl에게 바위 발톱, 회피 이름, 0266의 수수 짚신·해바라기씨·콩이 호두 말)
- [ ] **실기로 볼 것**: 심층 굴 물방울이 바닥에 붙어 있는지, 포자 구름 속 걸음·공격, 모모·도토로 콩이를 이긴 뒤 선물·마을의 Naïl 바위 발톱 — 저장(창 닫고 이어하기·방 경계 저장)은 사장 확인 "잘 됨, 에러는 아직 못 봄"(2026-11-03)
- [x] 무기·재주 다시 보기(0267, 사장 "1부터 5까지 다 진행"): 박자 = 무기 무게(가벼움 0.30·보통 0.42·던지기 0.46·무거움 0.68초), 게이지는 한 번 휘두르기·던지기에 첫 적만 다(둘째부터 0.25배), 도토리·해바라기씨 부채꼴 둘·호두 2타 2, 모모 볼링(날려 보낸 적이 다른 적을 친다), 큰 나무 같은 덤 두 칸까지 + 새 덤 넷(여진·흙 묻은 발톱·볼링 핀·튕기는 마무리), 박자 귀는 모모로, 필살기 타격으로 게이지 되찾기(맞힐 때 0.5, 한 번에 3까지)
- [ ] **0267 손맛**: 가벼운 무기 박자 0.30초가 맞출 만한지·무거운 0.68초가 답답하지 않은지, 도토 게이지가 너무 느린지, 볼링이 보이고 재밌는지(줄줄이가 지나치지 않은지), 새 덤 넷
- [x] 고유 재주 겹침·설명(0268): 갈라지는 열매는 호두에 조각 +1, 가시 발은 각반 덤불을 두 배로, 설명 셋을 쉬운 말로(열한 언어). v0.6.21로 배포(사장 "이걸로 배포하자", 2026-11-02)
- [x] 배포: 0264~0267 묶음을 v0.6.20으로(사장 "그런 후 다음 패치 배포해줘", 2026-11-02)

### 결정 대기 한눈에(2026-10-29 정리) → 사장 답 0232
- [x] 팔 것인가 → **판다(Steam)**. v0.6 → **팔 수 있는 판**(0232 범위 1~8)
- [x] 레포 → 홈페이지만 공개 레포로 분리, 게임은 비공개(에셋 레포처럼). 웹 무료판 → 데모로. 그림 → 바꾸지 않음(구체적 AI 공개). 그림 제품 → Gemini 앱(무료)
- [x] v0.5.4 배포(2026-10-29). 쉼터 갈래 → 안 함, "캠프 하나 더" = 넷째 길 → 다회차 깊이(v0.6 뒤)
- [x] v0.5.5 배포(2026-10-29): 판정에서 나온 할 일 넷(떨어진 것 표시·터치 아이콘·보스 2단계 0233·고른 소리 0234)
- [x] 보물 상자를 버튼으로 열기(사장 2026-10-29): 곁에서 공격 버튼(쉼터 말 걸기와 같은 "{버튼} 열기" 말풍선, 열한 언어), 닿기만 하면 안 열린다. 시험 `chest_opens_with_button_not_by_touch`
- [x] 리팩터링 R19·R20·R24(0235): 소리 표 이름으로·플랫폼마다 한쪽 소리만 싣기(APK 약 24MB 줄어듦)·안내 띠 하나로
- [x] 경제(0236, 사장 "씨앗도 반딧불도 너무 흔하다"): 떨어뜨리는 수를 줄임 — 한 런 반딧불 422 → 239, 씨앗 78 → 48(길마다 ≈15, 쉼터마다 심장 또는 장신구 하나). 사장 확인: 두세 런 해 보고 가게에서 고민이 생기는지
- [x] 설정 → 라이선스(크레딧 대신, 사장 2026-10-29): 제3자 고지를 앱 안에서 굴려 본다
- [x] 설정 창 정렬(0239, 사장 "아래 세 줄 들여쓰기 필요 없다"): 모든 줄 같은 왼쪽 선, 묶음 셋(값·다른 화면 →·기록 지우기 붉은 글) 사이 가는 선, 돌아가기 줄 빼고 안내 띠에 "{뒤로} 닫기", ▲▼는 제목 줄로
- [x] Naïl·콩이·큰 나무 다시 그리기(0238, 사장 고름 Naïl 1·콩이 3): Naïl 28칸·키 22px, 콩이 키 22px, 큰 나무 `tree.png` 잎 단계 다섯 칸(시든 줄기 + 잎 덩어리). 사장 확인: 걷기·물든 콩이 얼굴·나무 단계. 남음: 파 내려가기·초상화 속 Naïl
- [x] PC 빌드(0240): Windows·macOS(겸용 .app, 임시 서명)·Linux, 타이틀 끝내기·설정 전체 화면(F11). **v0.6.0 배포(2026-10-29, 사장 결정)** — 0232 나머지는 v0.6.x. 사장 확인: Windows PC·Mac에서 켜기(경고 넘기기)·패드·전체 화면
- [x] v0.6.6(0245·0246, 사장 "무기 셋씩, 재주 3개 분기 8개 깊이"): 모모·도토 무기 셋씩, 큰 나무 갈래 셋 × 깊이 여덟, 캐릭터 장신구 셋씩, 바닥에 떨어지는 장신구, 가방은 캐릭터마다. 사장 확인: 새 무기 손맛(가시·조각·튕김), 큰 나무 값(한 캐릭터 ≈ 6천 반딧불)
- [x] 터치 버튼 고침(사장 2026-10-29): 아이템 대기가 넘기기 버튼에·필살기 게이지가 아이템 버튼에 그려지던 것(칸 번호가 배치와 어긋남 → `TouchOverlay::button_mut(kind)`), 아이템 버튼은 고른 아이템 그림(산딸기·지렁이)·없으면 옅게, 필살기는 다 찰 때까지 옅게, 공격도 휘두르는 동안 대기 고리(`Player::attack_ready`) — 모든 행동이 같은 꼴. 안내 "반딧불과 씨앗"이 깜빡이던 진짜 까닭: 그림이 프레임마다 `Loot::place`로 새로 만들어 날갯짓·빛·반짝임 박자(`phase`)가 매 프레임 무작위였다(초당 60번 깜빡임 — 빠르기를 늦춰도 그대로였다). 박자를 고정(`still_loot`), 빠르기는 0.4 그대로. **v0.6.7 배포(2026-10-29, 사장 결정)**
- [x] Naïl 걷기(0241): 원본 걷기 네 칸이 발은 그대로·앞발만 깜박여 미끄러지듯 → 한 칸에서 발을 번갈아 딛는 네 칸 + 1px 들썩임. 홈페이지 첫 화면 버튼 두 줄(브라우저·Android·iOS 자리 / Windows·macOS·Linux). **v0.6.1 배포(2026-10-29, 사장 결정)** → 뒷걸음처럼 보여(든 발이 뒤로) v0.6.2에서 고침. 콩이·보리 걷기도 같은 방식 + 적 걷기 칸은 걸은 거리로(v0.6.3, 몸이 칸마다 달라 꿈틀거림·느린 보스가 제자리 파닥임). 사장 확인: 걸음이 자연스러운지
- [x] Naïl 머리 키우기(0242): 시험(원본에서 머리 1.35배 + 큰 눈 `chibi`) → 그 비율로 새로 받은 v4 시트(2.5등신·큰 눈)로 바꿈, 키 약 24px, 눈은 `eye` 도장. v0.6.3에 함께. 사장 확인: 게임 속 크기에서 귀여운지·걸음
- [x] Naïl 크기 줄이기(0242 덧붙임): 외곽선까지 키 약 21px(모모 23·도토 25보다 작게, 사장 "아기 느낌"), 눈 도장 자리 자동(`auto_eye`). 지렁이로 일어나기(0243): 0.9초 눕고 지렁이 먹고 터지며 일어난다. 사장 확인: 크기·부활 연출
- [x] 넓은 굴(0244, 사장 "지도가 너무 적은 방들로"): 굴마다 방 6개쯤(보통·둥지·보스 4 → 6, 실타래 3 → 5, 저장고 3 → 4), 화면 두 칸짜리 넓은 방(카메라가 따라감, 두 칸 적이 함께), 방 지형 넷(굴 그대로·뿌리 기둥·골짜기·돌밭). 잡몹 반딧불·씨앗은 0.65배로 경제 유지. 안내 그림 반딧불·씨앗 속도 0.4배. 홈페이지 스크린숏·영상을 실제 굴에서 다시(20초). **v0.6.5 배포(2026-10-29, 사장 결정 — 처음엔 v0.6.6으로 냈다가 "건너뛰지 말라"에 지우고 v0.6.5로 다시)**. 사장 확인: 한 런 길이·넓은 방 싸움
- [x] 사장 시험 고침(0245): 도토·모모 런이 엔딩·올라오기·마을까지 그 캐릭터, 할매 방 투명벽·안 보이던 매듭(화살표·안내 한 줄), 굴파기 장신구는 Naïl만, 도토 파 내려가기 귀·꼬리, 도토 걷기 네 칸, 큰 나무 밑동. 사장 확인: 도토 엔딩·할매 방·걷기
- [x] 장신구 드롭(0246 1): 상자·엘리트·싸움방(5%)의 장신구가 바닥에 떨어져 주워야 얻는다. 가방은 캐릭터마다(0246 1b: 다른 캐릭터 것은 기록에만, 획득 창에 누구 가방인지). 큰 나무 밑동 풀은 덩어리로. 모모·도토 무기 셋씩(길·콩이·수수·저널), 캐릭터 장신구 셋씩, 큰 나무 갈래 셋 × 깊이 여덟(0246, v0.6.6)
- [x] v0.6.8(0247, 사장 2026-10-29 묶음): 고유 재주(가지 갈래 한 칸, Naïl 독 발톱·모모 가시 발·도토 갈라지는 열매 — 독 발톱 무기·특별 줄 없앰), 큰 나무 칸 그림·잠긴 칸까지 길·값·목표, 일시정지 재주 탭(탭 여덟, 넘치면 ◀▶ 창), 실의 꿈 캐릭터 고르기, 실뜨기 단계마다 반딧불 +15%, 컷씬 길게 눌러 건너뛰기(0.8초), 저널 → "발자국", 안내 그림 빠르기 실제대로. 사장 확인: 목표 정하기가 계획에 도움이 되는지, 고유 재주 셋의 세기(가지 7번째 칸 값 405), 길게 누르기 0.8초가 알맞은지, "발자국" 이름
- [x] v0.6.9(0248, 사장 "R27~R30 다 진행, 독발톱 대사 바꾸고 함께 배포"): 꿈꾸기도 들어가기 전 캐릭터 고르기 창, 리팩터링 R25~R30(안 쓰는 글 11개·던진 것 치우기 버그·고유 재주 한 곳·큰 나무 셈 순수화·시나리오 함수·일시정지 탭 표), 도토 대사 `doto_v3` 새로. 사장 확인: 쓰러진 뒤 덤불·묻은 도토리가 남지 않는지, 일시정지 탭 넘기기가 전과 같은지
- [x] v0.6.10(0249, 사장 "나일이 마을에서 없어지면 거시기", "도토 땅파기 꼬리가 원에 가까움"): 모모·도토로 걸으면 Naïl이 마을 모닥불 곁 이웃(대사 넷, 열한 언어), 토끼풀 말이 플레이어 이름으로 나오던 것 고침, 도토 파 내려가기 꼬리를 등 따라 길쭉하게. 사장 확인: 자리·대사 느낌, 꼬리 모양 / (0250) 도토 공중 던지기는 적이 없어도 겨눈 쪽으로, 싸움방 장신구 드롭 없앰 / (0251) Naïl 길 무기 딱정벌레 발톱(모든 타가 등딱지를 연다), 상자는 반딧불 90% · 물건 10%(길 무기 → 장신구). 사장 확인: 장신구·길 무기 나오는 느낌(적으면 `CHEST_GEAR`만 올린다), 둥지 칸의 고를 이유
- [x] v0.6.11(0252, 사장 "게임 밸런스 조정이니 빨리 배포"): 산딸기는 깎인 비율로(기본 체력에서 한 칸 5%, 최대 체력과 무관), 쥬시 지렁이 처치 1%·부술 것 1.5%, 둥지 끝 무리를 다 잡으면 지렁이 확정. 사장 확인: 회복이 너무 빠듯하지 않은지
- [x] v0.6.12(0253): 체력 시작 3·최대 12(HUD 이름표 겹침 피함), 두꺼비 혀가 0.12초 뻗는 동안만 뻗은 길이까지 맞힘, 발밑 바라보는 쪽 삼각형, 덜 모은 강타 = 다음 평타, 산딸기 불운 보정 10·기본 3%. 사장 확인: 3칸 첫 런 난이도, 방향 표시 크기, 덜 모은 강타 손맛
- [x] v0.6.13(0254): 두꺼비 겨눔 0.8초·혀 뻗기 0.22초, 쓰러진 포자버섯 구름은 0.8초 예고 뒤, 적 겨눔 회전은 가속 후 최대 ≈140°/s. 포포의 응원 다시 짜기는 제안(사장 고름)
- [x] v0.6.13(0255): 모으는 자세를 보였으면 떼면 늘 공격(다 모였으면 강타, 아니면 다음 평타). 모으기는 쥔 지 0.27초·스윙이 끝난 뒤에만 들어선다 — 다음 타를 늦추는 것은 공격 속도뿐
- [x] v0.6.13(0256): 포포의 응원 = 설정 안 창, 항목 넷(받는 피해 끔/-25/-50/-75%/쓰러질수록·쓰러져도 계속·예고 길게 +30/+60%·받아치기 창 +50/+100%). 길의 주인 건너뛰기는 뺐다
- [x] v0.6.13(0257, 사장 "B, A, C, F까지 완료 후 D 몇 장"): 굴의 방 짜임 — 지대 무리 표·세기 곡선, 싸움 종류(다 잡기·물결·매복·버티기), 곁방 보상 표지(붉은 테 = 센 방), 등장(솟기·떨어지기), 손으로 짠 방 틀 여섯 × 뒤집기. 안내 "굴의 방". 사장 확인: 짜임 비율·버티기 15초·곁방 보상 경제, 3칸 체력에서 버티기 난이도
- [x] v0.6.14(0258): 새 콤보 1타는 박자 안 기다림, 돌진·두꺼비 혀는 닿기 전에도 받아침(창을 앞쪽에), 가시뿌리 덤불은 걷는 적도 찌름(박쥐는 바닥 함정 면역), 근접 범위 1.2배, 런 끝 실뿌리는 화면 테두리에서·반투명, 이야기 물건(시든 꽃잎)도 어둠 위에 반짝임
- [x] v0.6.15(0259, 사장 "모인 재화가 없어지는 게 불합리"·"꾸미기 외에 쓸 곳"·"쉼터를 지나지 않고 바로"·"바닥에 새겨진 것처럼"·"저장 빈도"): 쓰러져도 재화 그대로·런이 끝나면 반딧불은 마을로·씨앗은 마을 씨앗으로, 마을 포포 가게 짐 꾸리기(산딸기·지렁이·씨앗 주머니), 마을 뿌리 길에서 첫 길 지도 → 고른 굴로 곧장, 방 표지는 바닥에 새긴 홈, 이어하기는 굴 출구·다시 섬마다 + 길 진행·체력, 통계 10초 안에 저장, 도토 이어하기가 모모가 되던 것 고침. 사장 확인: 짐 값·한도, 쓰러짐이 너무 가벼운지, 바닥 표지 읽힘
- [ ] 사장 확인(0260): 심층·뿌리·흰 실 굴에서 야광버섯이 문 입구를 잘 보여 주면서 통로를 가리지 않는지
- [x] v0.6.19(0263, 사장 "땅파기로 캔슬되듯이 필살기로"·"방 안내가 잘 구분이 안 됨"·"누룩할매 밍밍" A·B·D·"재주 캐릭 기본 없이, 깨운 것은 캐릭터에 귀속"): 필살기 후딜레이 캔슬(눌러 둔 것도), 바닥 표지에 종류별 색 흙, 할매 단계(부채꼴 세 가닥+실 그물+도토 그림자 → 둘레 쓸기+어둠+콩이 그림자 → 가장 굵은 실을 받아쳐야 풀림), 캐릭터별 재주 나무(덤 27종, 공통 덤 없음, 받아치기·먹기 고르기도 캐릭터마다, 옛 공유 키는 옮김). 사장 확인: 할매 난이도(단계·그림자·굵은 실 예고 1.3초), 새 덤·고르기의 세기
- [ ] 귀·손으로 확인(사장, v0.5.5): 음악·환경음·효과음 크기 균형, 발소리가 거슬리는지, "고리 ?" 곡의 이음매, 보스 2단계 곡 넘김과 세기(`tuning::BOSS_P2_*`), 핸드헬드 메모리·멈칫(긴 곡 175초 ≈ 61MB)
- [x] Android 정식 계정($25)·iOS TestFlight를 목표로 결정(0232). 계정 가입·서명은 아래 v0.6 사람 몫에 남음. Steam 페이지·Next Fest 시기는 판매 준비 뒤 정한다
- [ ] 그림 받기(사장): 마을·쉼터 C 꾸미기 열하나 → D 아기 굴토끼(0224, `docs/art/hub-sprite-prompts.md`). B 큰 나무는 0238에서 끝(두 장 → 단계 다섯)
- [ ] v0.6 사람 몫(0232): Steamworks 가입·$100·W-8BEN, Android Developer Console $25, Apple $99/년, 새 공개 레포 이름·비공개 전환 시점, 출시 전 번역 검수 외주(원어민 없음)

### 판정표(2026-10-29 정리, 72칸 → 14) — 직접 해 보고 답할 것. Claude가 하나씩 묻는다
1. [x] **싸움 손맛**: 박자 콤보(0.42초 템포·창·스냅·고리·종소리·음표), 강공격(모으기·떼는 순간)·딱 맞춘 강타, 받아치기 반응, 타격 피드백(카메라 킥·진동·벽 쿵), 1·2타 발 번갈아·마지막 타, 솟구치기 밀쳐내기(0090·0161·0167·0168·0174·0183·0184·0189·0205) — **좋음(사장, 2026-10-29)**
2. [x] **굴파기**: 톡(파고들기 → 대시 → 폴짝)과 길게 누르기가 구분되는지, 힘 모으기 0.45초·솟구침 세기, 누르고 있기(0101·0158·0160) — **좋음(사장)**
3. [x] **드릴·스틱**: 드릴 겨누기가 엉뚱한 적에 끌리지 않는지·속도 270, 아날로그 스틱 이동 세기·메뉴 한 칸씩(0139·0143·0149) — **사장: 드릴 속도는 아직 조금 빠르지만 괜찮은 정도. 닫음**
4. [x] **위험 표시**: 적 예고(설정 "공격 예고" 기본값이 알맞은지), 덤불·떨어지는 돌·첫 찔림, 부술 것이 보이는지, 색약(0150·0198·0205) — **좋음(사장)**
5. [x] **보스 여섯**: 대장·모모·도토·콩이·토끼풀·할매(가장 깊은 곳 당기기·매듭)의 수와 세기, 실의 꿈 — **사장: 전체적으로 조금 약하다 → 할 일: 체력 반 아래에서 2단계, 경직을 조금 줄이기(아래 "판정에서 나온 할 일")**
6. [x] **모모·도토로 하기**: 깡충·달리기·멀리뛰기, 던지기·묻기, 재주·장신구, 고르기 창(0142·0195·0209) — **좋음(사장)**
7. [x] **런 구조·경제**: 한 런 길이, 실뿌리 셋(0210)이 가혹한지, 반딧불·씨앗 값, 부술 것 개수·빈손, 실뜨기·오늘의 굴 — **좋음(사장)**
8. [x] **그림**: 새 그림(보스·이웃·잡몹·소품·마을), 걷기 네 칸, 초상화·일러스트·타이틀·앱 아이콘, 특수효과, 해·모닥불 그림자(시험 — 빼자고 하면 끈다), 울타리·버섯 빛 — **좋음(사장). 해·모닥불 그림자 시험은 유지 확정**
9. [x] **연출·이야기**: 오프닝의 모모, 보스 등장·돌아오기, 굴토끼 가족, 단면·지대 카드, 엔딩 뒤 올라오기, 튜토리얼·이웃 말투 — **사장: 모모 꽃잎을 줍는 건지 잘 모르겠다 — 이펙트 필요. 산딸기·쥬시 지렁이 줍기도 → 할 일**
10. [x] **소리**: 새 곡(타이틀·마을·쉼터), 박자 '똑', 강타·피격 소리 — **사장: 음악·효과음이 더 필요. 여러 후보 풀에서 직접 들어 보고 고르고 싶다 → 할 일**
11. [x] **UI·안내**: 안내 탭·그림, 타이틀·키캡·단추감, HUD·퀵 슬롯, 앨범·목록 스크롤 — **사장: 터치스크린 아이콘이 아직 다듬어지지 않았다 → 할 일**
12. [x] **기기·저장**: Android(장소 바꿀 때 멈칫, 설정·기록이 남는지, 덮어 설치), 이어하기·슬롯·저장 지점, iPhone Safari·터치 — **좋음(사장)**
13. [x] **쉼터·마을 걸어 보기**: 길·이웃·숨은 자리 찾기, 굴 입구 곁 시작, 모모 런 배웅 — **좋음(사장)**
14. [x] **번역 원어민 검수**: 프랑스어·스페인어·독일어·러시아어·번체·폴란드어·브라질 포르투갈어(원어민이 있을 때) — **원어민 없음 → 출시 전 언어별 검수 외주(v0.6 사람 몫, 0232)**



### 판정에서 나온 할 일(2026-10-29) → 넷 다 v0.5.5로 배포(2026-10-29)
- [x] **떨어진 것 표시**(판정 9, 사장 "줍기 연출이 아니라 떨어진 아이템에 대한 표시"): 줍는 것 모두(꽃잎·산딸기·쥬시 지렁이·씨앗·뿌리 심장·무기)에 같은 "주울 수 있다" 표시 — 발밑 옅은 빛 자리 + 1.2초마다 퍼지는 고리 + 1.6초마다 네 갈래 별, 어두운 지대에선 별을 어둠 위에 한 번 더(`render/props.rs draw_pickup_mark`, `tuning::PICKUP_*`). 개발 "떨어지는 것 확인" 왼쪽 줄로 본다. 사장 확인
- [x] **터치 아이콘 다듬기**(판정 11): 선으로 그리던 픽토그램을 12×12 점 그림(`render/hud.rs icon_mask`)으로 — 흰 채움 + 어두운 1점 외곽선, 정수 배율로 찍어 흐림이 없다. 열두 아이콘(발톱·발·흙더미·뛰기·드릴·이음·도토리·멀리 뛰기·묻기·산딸기·바꾸기·메뉴), 시험 `touch_icons_are_12_by_12`. 사장 확인
- [x] **소리 후보 듣기**(판정 10, 0234): CC0 후보 142개(26칸) 듣기 페이지에서 사장이 다 고름 → 넣음. 음악은 옛 곡과 새 곡을 둘 다(상황으로 가르기·런마다 번갈아, 보스 2단계에서 곡 넘김), 새 칸(실 지대·가장 깊은 곳·엔딩), 환경음 층(들판·굴·깊은 곳), 효과음 열(발소리·회피는 새로). 사장 확인: 크기 균형·발소리·고리 이음매·핸드헬드 메모리
- [x] **보스 2단계**(판정 5, 0233): 다섯 보스는 체력 반 아래에서 한 번 깨어난다(예고 0.85배·쉬기 1.4배 빨리·걸음 1.15배·멈칫 0.6배, 붉은 발밑 고리·불씨, 막대 반 눈금), 경직은 1단계도 0.35 → 0.3. 모모는 2단계면 첫 만남에도 굴로 숨고 뛰기 두 번. 할매는 매듭 하나 남으면 당기기 두 번. 개발 "보스 2단계: 대장/모모". 사장 확인(수치는 `tuning::BOSS_P2_*`)

### v0.3.0 마일스톤(0081, 완성도) — 사람 몫
- [x] 세션 네트워크 허용 도메인에 `kenney.nl`·`opengameart.org` 추가
- [x] **v0.1.11 귀로 판정**(0081 진행 2): 곡이 장소에 맞는지(타이틀·마을·들판·쉼터·뿌리·심층·보스), 고리 이음매가 들리는지, 음악과 효과음 크기 균형, 메뉴 소리가 거슬리지 않는지, 맞음·쓰러짐·다침 변형이 반복으로 들리지 않는지, 폰 스피커·이어폰. 바꾸고 싶은 곡·소리는 "어디 → 무엇"으로 알려 주면 표만 고친다 — **정리(2026-10-29): 닫음: 사장 "귀 좋음"(2026-10-27, 아래 "먼저"). 새 곡은 판정표 10**
- [x] **v0.1.12 공격 동작**(0082): 1·2타가 발을 번갈아 치는 것으로 보이는지, 상체 들썩임이 너무 잔잔한지·과한지, 마지막 타(두 발 + 내리찍기 + X 자국)가 확실히 큰지 — **정리(2026-10-29): → 판정표 1**
- [x] **v0.1.14 프랑스어·스페인어**(0084): 원어민이 있으면 말투·용어 검수(특히 쥐 이름, 프랑스어 ! ? 앞 띄어쓰기, 스페인어 Mando/Control) — **정리(2026-10-29): → 판정표 14**
- [x] **v0.1.15**(0085): 앨범 스크롤, 독일어·러시아어(원어민 검수가 있으면 좋다) — **정리(2026-10-29): → 판정표 11(앨범)·14(독일어·러시아어)**
- [x] **번체·폴란드어**(0144): 원어민이 있으면 말투·용어 검수(번체: 보리에게 您, 輕觸·點擊 / 폴란드어: kopać 가려 쓰기, Bori 격변화, PŻ·HP). 대만·홍콩·폴란드어 기기로 켜면 그 언어로 시작하는지 — **정리(2026-10-29): → 판정표 14**
- [x] **iOS**(0086): 원하면 `nail-ios-unsigned` 아티팩트를 Sideloadly(Windows·Mac)로 내 Apple ID 서명해 설치 → 화면·터치·소리·저장(0086) — **정리(2026-10-29): 닫음: TestFlight로 가기로(0232)**
- [x] Android에서 장소를 바꿀 때 곡을 읽느라 멈칫하는지(검은 화면이 길어지는지), 보스가 깨어날 때 멈칫하지 않는지 — **정리(2026-10-29): → 판정표 12**
- [x] 새 특수효과(먼지·흙덩이·보라 실·꽃가루·모닥불 빛)가 지나치거나 모자라지 않은지 — **정리(2026-10-29): → 판정표 8**
- [x] **모모 재주·장신구**(0142): 큰 나무에서 모모 탭으로 바꿔 깨우기·끼기, 모모로 내려가 멀리뛰기(멀리 가는지)·발 구르기(착지에 꽃잎 고리·적이 맞는지)·네 번 뛰기·높이 뛰기(넓은 고리) 손맛, 모모 런 상자·가게에서 토끼풀 잎·솜꼬리가 나오는지(Naïl 런에서는 안 나오는지) — **정리(2026-10-29): → 판정표 6**
- [x] **Android 아날로그 스틱**(0143): 왼쪽 스틱을 살짝 기울이면 천천히 걷는지, 오른쪽 스틱으로 조준(필살기 포함)되는지, D패드가 그대로 듣는지, 메뉴에서 스틱 한 번 = 한 칸인지(두 칸 가지 않는지) — **정리(2026-10-29): → 판정표 3**

### v0.6.0 "팔 수 있는 판" — 배포 완료(2026-10-29), 나머지는 v0.6.x
- [x] 무엇을 담을지(사장) — 닫음: Steam에 판매할 수 있는 판(0232)
- [x] 그 앞의 리팩터링(0230): R15 앱 흐름(`app/after.rs`·`app/flow.rs`)·R13 위험물 수명·R16 칸 표(`art::frame`·`CHIEF`)·R17 그림 도구(`sheet4`·`check_rebuild.py`)·R18 긴 함수 둘 — 다 들어감(2026-10-29, 개발판)
- [x] PC 빌드(0240)와 함께 v0.6.0 배포. 현재 운영 버전은 v0.6.16.
- 남은 판매 준비는 아래 v0.6 사람 몫과 `docs/decisions/0232`를 따른다.

### v0.5.1·v0.5.2 — 개발판 고침을 운영으로(0227, 2026-10-28·29)
- [x] 마을·쉼터 새 그림(0224, 사장 지시 2026-10-28): **A 다섯 들어감**(좌판·화덕·그루터기·바위·통나무 자리, `hub.png`). **뿌리 길 입구도 들어감**(A3, `HUB_GATE`). 남은 것: B 큰 나무 자람 다섯 → C 꾸미기 열하나 → D 아기 굴토끼. 그림체 판 `ref_hub_style.png`만 붙인다(`docs/art/hub-sprite-prompts.md`) — **정리(2026-10-29): 맨 위 "결정 대기"의 그림 받기로 옮김**
- [x] 0226(개발판): 마을 → 내려가며 길 지도 바로(첫 쉼터는 깨어나는 자리로만), 가게 장신구는 이 캐릭터 풀에서, 보리 할매 아래·의자 왼쪽(16,6). **도토 달리기 네 칸 들어감**(`doto.png` 칸 8~11)
- [x] 사장 피드백 한 묶음(0225, 개발판): 재주·독 발톱 값 ×3, 마을 뿌리 길 → 첫 쉼터 곧장(필드 안 거침, 도착 한마디는 단면 뒤), 실뿌리 셋째 쓰러짐에 런 끝 + 실뿌리가 감는 끝 연출(개발 "쉼터: 실뿌리 둘"), 맞음 피드백(카메라 킥·붉은 테두리·'아야'). 사장 확인: 값이 알맞은지, 전환·연출 길이, 맞음이 잘 느껴지는지
- [x] 도감 그림 크기·자리(큰 시트는 몸 자리에 맞춰 키운다), 메뉴 고른 칸의 글자 세로 가운데(`ui::mid_y`), 마을에 토끼풀 가족이 안 나오던 것(마커 `j`) — 개발판. 사장 확인: 도감 열다섯 종·메뉴 고른 칸·마을의 토끼풀 가족
- [x] 걷기 네 칸(0229, 개발판): 포포·보리·수수·콩이·토끼풀·모모(깡충) 들어감(게임·페이지). 사장 확인: 마을·쉼터·보스 걸음, 모모로 걷기·달리기 — **정리(2026-10-29): → 판정표 8**
- [x] 공식 페이지: 게임 클립(가짜 시계로 한 칸씩, 0228)·새 쉼터·마을 스크린숏·도토 달리기 띠·글(흐름·실뿌리·다음)

### 공개 데모(0223 → 0227 → 0232): v0.6 데모 빌드로 흡수
- [x] A0. v0.5에서 넘긴 판정 칸(아래 v0.5 절의 빈 칸): 새 그림·쓰러짐의 대가·달리기·도토 런 한 바퀴 — **정리(2026-10-29): → 판정표 5~8**
- [x] A1. 데모 범위: ① 운영판 전체를 그대로(추천) / ② 첫 길만 따로 빌드 — **정리(2026-10-29): 닫음: 데모로 줄인다(튜토리얼 + 첫 길 + 마을, 0232)**
- [x] A2. 처음 15분 다듬기(새 슬롯 → 첫 쉼터까지 재고 막히는 곳 고치기) — Claude — **정리(2026-10-29): v0.6 데모 빌드 작업으로(Claude, 0232)**
- [x] A3. 처음 여는 사람의 기술 점검(첫 로딩·브라우저 넷·저사양·소리 시작·오류 알림) — Claude, 사장은 실기 한두 대 — **정리(2026-10-29): v0.6 데모 빌드 작업으로(Claude, 0232)**
- [x] A4. "의견 보내기"(버전·언어·장치·런 요약을 붙인 설문, 판정 넷) — 설문 서비스는 사장 확인 — **정리(2026-10-29): v0.6 데모 빌드 작업으로(0232)**
- [x] A5. itch.io 페이지 + CI zip 올리기(`butler`) — 사장: 계정·API 키 시크릿·공개 버튼 — **정리(2026-10-29): 데모를 공개할 때(Steam 페이지 시기와 함께, v0.6 뒤 결정, 0232)**
- [x] A6. 모르는 사람 다섯 이상이 해 보고 설문 — 사장이 알리기 — **정리(2026-10-29): 데모를 공개할 때(0232)**
- [x] A7. A6에서 나온 것 고치기 — **정리(2026-10-29): 데모를 공개할 때(0232)**

### v0.5.0 마일스톤(0191) — "도토와 새 옷" — 닫음(2026-10-28, v0.5.0). 아래 남은 칸은 보류한 0223의 A0(사장 판정)으로 넘김
- [x] B1. 도토 킷 설계(0195, 초안대로 진행): 던지기 3타·큰 도토리 강타·뒤로 뛰기·도토리 묻기·던지는 순간 받아치기
- [x] C1. 그림 규칙(0203) 채택(사장 "응 다 진행해도 되겠음"): 이름 있는 보스 24×24, 어두운 외곽선 1px, 2등신, Naïl 서기·걷기 시험 한 장 먼저
- [x] C2. 도구 `pxl.py snap`(0203 "C2 구현"): 나노바나나 시트 → 그림 찾기·블록 크기·어긋남 → 16칸 `.pxl` + 한 줄 검사, 왕복 시험 `tools/pixel/test_snap.py`
- [x] B4. 도토 이야기(0201): 씨앗을 찾지만 묻지는 않는 엔딩, 포포 배웅·빈 자리·마을 한마디 — 사장 "너의 각색으로". B5 안내 "도토로 싸우기"(그림)
- [x] B2·B3. 도토 손맛·성장(0195, 개발판): 개발 → "도토: 아레나"로 던지기·큰 도토리·뒤로 뛰기·묻기, 마을 뿌리 길 고르기 창 셋 칸, 큰 나무 도토 탭, 도토 장신구 셋(솔방울·깍정이 모자·단풍잎 목도리)의 맞바꿈. 도토 엔딩은 0201(제안) — **정리(2026-10-29): → 판정표 6**
- [x] 모모·도토 달리기·멀리뛰기(0209, 개발판, 사장 "손맛은 좋아졌어" — 거리만 72px로 줄임): 회피를 꾹 쥐면 내려앉은 뒤 달리고 떼면 멀리 뛴다(모모 착지 밟기, 도토 공중 던지기 한 번). 거리는 늘 72px(84에서 줄임, 사장 "지나치게 멀리"), 달리는 동안 앞 바닥에 내려앉을 자리(0211), 모모는 앞쪽 적에게 붙는다(0213). 첫 점프(깡충 착지·뒤로 뛰기 도약)는 피해 없이 밀치기만(0214). 달리며 모으기에도 땅울림(소리·흔들림·흙알·몸 떨림, 0215). 도토는 꼭대기에서 가장 가까운 적에게 저절로 부채꼴 셋(0212). 아레나 둘에서 빠르기·거리·표시가 잘 보이는지
- [x] 쓰러짐의 대가(0210, 개발판, 사장 "0.4.x에서 죽었을 때의 디메리트가 별로 없다는 의견"): 쉼터 뒤 실뿌리 셋(HUD 체력 아래) — 넷째로 쓰러지면 마을로, 길의 주인은 쓰러져도 남는다, 맡기지 않은 반딧불은 다 잃는다. 한 런을 돌아 보며 너무 가혹한지 — **정리(2026-10-29): → 판정표 7**
- [x] C3. **Naïl 새 옷**(0206, 사장 "좋아 이걸로 하자"): 실루엣 시안 1 몸 + 둥근 시트의 눈·볼(`nail_s1_v2`) + 동작 시트 B(`nail_s1_v2_b`), 몸 16px·칸 24, 분홍 손발, 걷기 앞발 흔들기(위아래 + 얼굴과 선), 숨쉬기 두 칸은 한 그림에서. 걷기 넷의 눈을 서기 눈 하나로(0212). 파 내려가기 그림(`dig.py`)도 목도리를 둘렀다
- [x] C3. 모모·도토 새 그림(개발판, 0206): 보스(물든 모모 보라·초록 눈·시든 꽃 / 물든 도토 회보라·호박색 눈)·플레이어·마을·컷씬에서 크기·꽃·모자·깡충·차기·던지기가 읽히는지. 개발 "모모: 아레나"로 모모를 바로 움직여 본다. 몸의 해 그림자는 위아래 1px 메움(0208, 도토 꼬리·머리 그림자가 갈라졌다) — **정리(2026-10-29): → 판정표 8**
- [x] C4. 잡몹 열·보스 다섯·이웃 — **보리(들쥐 대장) 새 그림 들어감**(0216, 개발판: 40칸, 물든 대장은 색 바꾸기 + 목의 보라 실), **콩이 새 그림 들어감**(0217, 개발판: 32칸, 공 두 칸은 따로 배율 + 공의 띠는 원본에서 옮기고 서기 칸의 띠는 "(" 곡선으로 새로 긋기, 물든 콩이는 색 바꾸기 + 빛나는 파란 눈 + 보라 실), **토끼풀 새 그림 들어감**(0218, 개발판: 40칸, 꽃을 살리려 변환기에 `pink` 바탕 판정, 물든 토끼풀은 색 바꾸기 + 초록 눈 + 보라 실). 보스 다섯 끝, **할매 새 그림 들어감**(0219, 개발판: 0191 목록에 빠져 있던 가장 깊은 곳의 주인 — 사장 "할매부터". 원본 한 장 → 가장 깊은 곳 96칸 + 마을 40칸, 마을 크기는 얼굴을 다시 찍는다, 마을의 보리는 모닥불 왼쪽으로(할매·큰 나무와 안 겹치게)), **이웃 포포·수수 새 그림 들어감**(0220, 32칸, 포포 연필은 원본에서 옮겨 칠하고 가면 속 눈에 빛점, 수수는 네 칸만 받아 날숨·걷기를 만들고 더듬이·눈을 원본에서 다시 찍는다). 다음은 잡몹 열 — **24칸으로 올린다**(0221, 사장 확인; 참고 그림·프롬프트 `mobs_ref.py` → `docs/art/mob-sprite-prompts.md`), **잡몹 열 종 모두 들어감**(`mobs_ai.py`, 박쥐만 32칸 — 날개, 연습 허수아비는 critters 16칸 그대로). C4의 그림(보스 여섯·이웃·잡몹)은 끝 — 사장 확인 남음 — **정리(2026-10-29): → 판정표 8**
- [x] C5. 소품 — 부술 수 있는 것 넷 + 보물 상자만(0222, 사장 "1, 2 하자"; 땅·벽·나무 등은 이미 Sunnyside 팩, 효과·장애물·줍는 것은 코드 그대로). **들어감**(`props_ai.py` → `props.png`, 금은 원본에서 옮겨 칠한다, 반짝은 코드). 다음은 D(사장 판정)
- [x] **박자 2타·부술 것 표시**(0205): 보통으로 톡 눌러 박자에 2타·3타가 이어지는지(무기마다), 굴에서 부술 것(흙더미·뿌리혹·돌무더기·실뭉치)이 외곽선·금·반짝으로 바로 보이는지 — **정리(2026-10-29): → 판정표 1·4**
- [x] **엔딩 뒤 마을로 올라오기**(0204, 사장 "할매 이후 지상 마을로 가는 게 안 보인다"): 개발 → "마을로 올라오기"로 130m → 0m 단면·뿌리 길 곁 튀어나오기·1초 뒤 포포 한마디의 길이와 손맛 — **정리(2026-10-29): → 판정표 9**
- [x] D. 사장 "0.5.0 배포해줘"(2026-10-28) — 판정 칸(위의 빈 칸들)은 보류한 0223의 A0에서 본다

### v0.4.0 마일스톤(0145) — "깊은 곳" — 닫음(2026-10-28, v0.4.0). 아래 남은 칸은 v0.4.x에서 계속 볼 것
- [x] A. 굴토끼 가족의 길(0165): 셋째 길 갈래 '굴토끼 옛 굴'(모모 귀환 뒤), 흰 실 지대 + 실 그물, 어미 토끼풀(발 구르기·두 번 차기·내려앉기·품기, 고치는 못 때림), 가족 귀환(마을·저널 "가족"·흰 실 매듭·에필로그). 초상 3칸(칸 38~40)·일러스트 `clover_cocoon`(귀환 장면, 앨범)까지 들어갔다
- [x] B. 가장 깊은 곳의 마지막 싸움(0162): 할매는 싸우지 않고 실을 당긴다, 매듭 셋을 끊으면 놓아준다. 세 번 감기면 쉼터 모닥불에서 깸. 손맛·길이·할매 그림은 사장(개발 → "가장 깊은 곳")
- [x] C. 새 잡몹 다섯(0146): 땃쥐(두 번 물기)·고슴도치(가시 공, 발톱 튕김)·두꺼비(혀로 끌기)·박쥐(공중, 솟구치기 안 닿음)·포자버섯(구름). 지대마다 다른 뽑기 표. 손맛·난이도·심층에서 잘 보이는지는 사장(개발 → "새 졸개 다섯")
- [x] D. 스테이지 다양화(0147): 뿌리 지대 가시뿌리 덤불(걸으면 찔림, 돌진하던 적은 박혀 멈칫), 심층 무너지는 천장(예고 뒤 돌), 길 지도 "실타래" 칸(엘리트 + 졸개 둘, 이기면 장신구). 세기·빈도는 사장(개발 → "실타래 굴: 뿌리/심층")
- [x] E. 열한 언어·도감·저널(0146·0147·0162·0165의 글은 모두 열한 언어. 앨범은 토끼풀 일러스트 원본이 오면)
- [x] F. 사장 판정(2026-10-28 "0.4.0으로 배포하자")
- [x] **안내 탭·그림·'똑'(0180)**: '똑'이 박자를 잡게 해 주는지·거슬리지 않는지, 그림 칸 크기, 그림이 바로 읽히는지 — **정리(2026-10-29): → 판정표 10·11**
- [x] **안내 화면(0178)**: 빠진 주제가 있는지, 설명이 너무 긴 언어(쪽 셋 넘음), 산딸기가 산딸기로 보이는지 — **정리(2026-10-29): → 판정표 11**
- [x] **설정 파일(0175)**: Android에서 언어·음량·버튼을 바꾸고 껐다 켜면 남는지, APK를 덮어 설치해도 남는지 — **정리(2026-10-29): → 판정표 12**
- [x] **적 예고 면(0179 → … → 0187 → 0188)**: 다 찬 뒤 0.1초가 "이제 온다"로 읽히는지, 투명도 0.6, 붉은 한 색에서 띠(받아침)와 X 원(피함)이 모양만으로 갈리는지, 붉은 지대에서 묻히지 않는지, 다 찬 순간 외곽선과 채움이 한 색으로 보이는지, 밑띠 없이 풀밭·어두운 지대에서 외곽선이 보이는지, 채움이 테두리에 닿아 "한 덩어리가 되는 순간"이 피할 만큼 읽히는지, 좁은 띠(던지기·혀)의 폭 변화, 풀밭 위 황금 띠의 대비, 여러 적이 겹칠 때 면이 쌓여 진해지지 않는지, 짧은 예고(땃쥐), 어두운 지대 — **정리(2026-10-29): 닫음: 사장 피드백으로 0192·0196·0197을 거쳐 진하기를 설정으로(0198). 남은 확인은 판정표 4**
- [x] **부술 수 있는 것(0177)**: 방마다 1~3개가 알맞은지, 빈손 44%가 "운"으로 느껴지는지, 들판·쉼터·마을에도 둘지 — **정리(2026-10-29): → 판정표 7**
- [x] **길의 꽃잎·빛 건너가기·옅은 예고(0190)**: 보리 공터 앞 꽃잎이 눈에 띄는지, 빛 건너가기 0.9초, 예고 0.45가 너무 옅지 않은지 — **정리(2026-10-29): 닫음: 꽃잎은 사장 피드백으로 0194, 예고 진하기는 설정(0198)**
- [x] **강타·받아치기 반응(0189)**: 강타가 떼는 순간 나가는지, 받아치기가 누른 때 바로인지, 위협 90px, 다 맞춘 마무리 +1이 센지 — **정리(2026-10-29): → 판정표 1**
- [x] **박자 콤보(0174 → 0183 → 0184)**: 0.42초 템포가 "타·타·탕"으로 읽히는지, 창 ±0.09초, 연타가 박자에 스냅되는 게 둔하지 않은지, 닫히는 고리·종소리·음표가 싸움을 가리거나 유치하지 않은지, 모모 발차기의 쉼 — **정리(2026-10-29): → 판정표 1**

### v0.3.0 마일스톤(0081·0140) — 닫음(2026-10-27, 사장 결정으로 v0.3.0 배포, 0148). 7·10~12는 아래 "먼저"로 넘김
- [x] 1~6. 특수효과·소리 바탕·메뉴 소리·효과음·음악(0081)
- [x] 7. 귀로 판정(사장) — **정리(2026-10-29): 닫음: 사장 "좋음"(2026-10-27)**
- [x] 8. 입자 효과 설정(0141): 설정 0~100%, 장식 효과·환경·일러스트·타이틀 입자를 줄이고 공격 범위 고리는 남김
- [x] 9. Android 아날로그 스틱·오른쪽 스틱 조준(0143): 왼쪽 스틱 세기, 오른쪽 스틱(Z·RZ) 조준, HAT D패드. 실기 확인은 사장
- [x] 10~12. 실기 스틱·드릴 겨누기·판정 2·3 다시(사장) — **정리(2026-10-29): → 판정표 1·3(아래 "먼저"와 같은 칸)**
- [x] 13. 모모 전용 재주·장신구(0142): 큰 나무 Naïl/모모 탭, 멀리뛰기·발 구르기·네 번 뛰기·높이 뛰기, 토끼풀 잎·솜꼬리(모모 런 상자·가게)·들꽃 화관(저널 "모모와 가장 깊은 곳")

### v0.2.0 마일스톤(0079) — 닫음(2026-10-26, 사장 결정으로 v0.2.0 배포)
- [x] 1. 본인 외 한 사람의 판정(2026-10-26 사장의 아들: 1·4 동의, 2·3 약함 → 0090)
- [x] 2. Android 실기 확인: 설치·패드 버튼·덮어 설치 뒤 저장 이어짐(2026-10-26 사장 확인)
- [x] 3. 1·2에서 나온 것 고치기(Claude): 솟구치기 밀쳐내기·마무리 타(0090) 들어감(v0.1.16~) → **같은 사람에게 판정 2·3을 다시** 물으면 끝. 이것만 남은 채 사장이 닫았다(아래 "먼저"의 판정 2·3 다시는 그대로 남긴다) — **정리(2026-10-29): → 판정표 1·2(판정 2·3 다시)**
- [x] 4. 쉼터부터 이어하기(Claude, 0080, v0.1.9)
- [x] 5. 문서를 실제와 맞추기(0079, concept.md, CLAUDE.md)

### 먼저
- [x] **v0.3.0에서 넘어온 판정**(0148·0149): ~~7 귀~~ 좋음, ~~10 오른쪽 스틱 조준~~ 됨(2026-10-27). 남은 것: 10의 이동 세기·메뉴 한 칸씩, 11 드릴 겨누기가 엉뚱한 적에 끌리지 않는지 — **정리(2026-10-29): → 판정표 3**
- [x] **0152·0153 보기**: 타이틀 메뉴 뒤 둥근 그늘·고른 줄(▶ + 밝은 글), 오프닝 내레이션(아래에서 옅어지는 어둠), 안내 글의 키캡(Enter·Esc·패드 버튼이 테두리 칸으로), 타이틀 안내 두 항목 — **정리(2026-10-29): → 판정표 11**
- [x] **0157 단추감**: 시작·이어하기 창의 단추가 눌리는 느낌이 나는지, 0.12초가 늦게 느껴지지 않는지(키·패드·터치) — **정리(2026-10-29): → 판정표 11**
- [x] **0165 굴토끼 가족의 길**: 흰 실 지대가 심층과 다르게 읽히는지, 실 그물이 귀찮기만 하지 않은지, 토끼풀 수 넷의 손맛(충격파·두 번 차기·품기), 고치를 때리면 안 되는 게 읽히는지, 귀환 장면·마을의 가족, 모모 런의 "엄마, 나야!", 흰 실 매듭, 콩이의 문/옛 굴을 매 런 고르는 맛. 초상 3칸(칸 38~40)이 대화창에 맞는지, 귀환 장면의 일러스트 `clover_cocoon`과 내레이션이 흐름을 끊지 않는지 — **정리(2026-10-29): → 판정표 5·9**
- [x] **0164 오프닝의 모모**: 덮침이 "공격당했다"로 읽히는지, 착각(엄마)·이상한 한마디가 궁금증을 만드는지, 포포의 한마디, 꽃잎을 밟게 되는지, 도감 '???' 칸 — **정리(2026-10-29): → 판정표 9**
- [x] **0163 얇은 장면**: 대장(대낮 공터)·도토·콩이 등장 연출이 어울리는지, 놓아주기 3.4초와 눈 뜬 할매, 잠드는 장면 뒤 되살아나기 토스트가 거슬리지 않는지. 남은 얇은 곳(쉼터 모닥불·발톱 받기·저장 고리·큰 나무·저널·꿈·마을 나무 성장)은 다음에 — **정리(2026-10-29): → 판정표 9**
- [x] **0162 가장 깊은 곳**: 당기기 3.2초·예고 0.9초가 읽히는지, 감기면 매듭이 다시 조여지는 벌이 무겁거나 가벼운지, 세 번에 잠드는 게 알맞은지, 할매 코드 그림(나노바나나 원본은 사장이 그린 뒤 바꿔 끼움), 끝났을 때 "놓아준다"로 읽히는지, 모모 런에서도 같은 싸움이 맞는지 — **정리(2026-10-29): → 판정표 5(할매 그림은 0219로 들어감)**
- [x] **0168 타격 피드백·강타 보상**: 카메라 킥 2/3/4px가 어지럽지 않은지, 피격자 진동·눌림이 읽히는지, 벽 쿵이 노림수가 되는지(넉백 ×1.7), 딱 맞춘 강타 창 0.15초, '틱'·올라가는 소리 크기, 강타 3·딱 맞춤 4가 잡몹에 너무 센지 — **정리(2026-10-29): → 판정표 1**
- [x] **0161·0167 강공격·박자 콤보**: 모으기 0.45초·이동 0.5배가 알맞은지, 강공격 뒤 후딜레이 0.22초가 알맞은지, 박자 창(활성 끝 0.03초 앞부터)이 빡빡하지 않은지·연타 벌칙 0.08초가 "조금 느리게"인지·'틱' 소리가 박자를 가르치는지, 평타 연타 중 실수로 모으기에 들어가지 않는지, 강공격으로 대장·모모 내려앉기를 받아치는 손맛, 터치에서 누르고 있기, 포포의 새 단계([4/10]) — **정리(2026-10-29): → 판정표 1**
- [x] **0160 톡 굴파기·받아치기 구분**: 톡이 "동작"으로 느껴지는지(파고들기 → 2.1배 대시 약 66px → 폴짝), 모으는 동안 0.55배가 답답하지 않은지, 황금 예고 = 받아칠 수 있음·진홍 고리 ✕ = 피하기가 읽히는지, 대장·모모 내려앉기를 못 받아치게 된 것이 싸움을 어렵게 하지 않는지 — **정리(2026-10-29): → 판정표 2**
- [x] **0159 모모 등장·돌아오기·샘·출구**: 오프닝의 모모(음악 끊김 → 꽃잎 → 대낮의 어둠 → 어둠에서 걸어 나옴 → 카드)가 보리의 "그 아이도…"까지 기억에 남는지. 굴 끝방 첫 만남(어둠 → 빛·카메라가 모모에게 → 꽃잎·땅 울림 → '???' 카드)이 궁금증을 만드는지, 약 5초가 길지 않은지, 굴의 시든 꽃잎이 눈에 띄는지. 보리·모모·도토·콩이가 돌아올 때 실이 풀리는 이펙트·소리. 샘에 발을 담그는 게 읽히는지(글 없이 빛·물결만). 끝방 출구가 "내려간다"로 읽히고, 화면 밖 표시가 거슬리지 않는지 — **정리(2026-10-29): → 판정표 9**
- [x] **0158 굴파기 힘 모으기**: 톡과 길게 누르기가 손에 구분되는지, 0.45초 모으기가 길지 않은지, 다 모은 솟구침(반지름 32·피해 2)이 세서 굴파기만 반복하게 되지 않는지, 우는 소리·큰 솟구침 소리, 터치에서도 모이는지 — **정리(2026-10-29): → 판정표 2**
- [x] **0156 보기**: 굴로·다음 쉼터로 갈 때 땅을 파 내려가는 단면(1.2초)이 길지 않은지, 깊이 숫자·지대 이름 카드("뿌리 지대 · 지하 12m")가 읽히는지, 비스듬한 길 지도(왼쪽 위 쉼터 → 오른쪽 아래 보스), 뿌리 지대의 빛줄기·떨어지는 흙, 심층의 물방울이 보이는지·거슬리지 않는지 — **정리(2026-10-29): → 판정표 9**
- [x] **0154 듣기**: 타이틀(바이올린·하프)·마을(피아노·바이올린)·쉼터(피아노 왈츠)가 장소에 맞는지, 칩튠 곡과 크기가 맞는지, 마을 곡 리미터가 들리는지, 타이틀 고리가 돌 때 첫 큰 화음이 거슬리는지(거슬리면 첫 3초를 고리에서 뺀다), 마을에 들어갈 때 멈칫하는지(네이티브 157초 곡). 아들에게 피아노·바이올린이 잘 들리는지도 물어보면 좋다 — **정리(2026-10-29): → 판정표 10**
- [x] **0151 걸어 보기**: 둘째(뿌리 동굴)·셋째(버섯 숲) 쉼터에서 길·이웃을 찾기 쉬운지, 숨은 자리(반딧불·씨앗)가 알맞게 숨었는지, 두 번째 런부터 굴 입구 곁에서 시작하는 게 어색하지 않은지 — **정리(2026-10-29): → 판정표 13**
- [x] **0149·0150 다시 보기**: 느려진 드릴(270px/s), 적 그림자(짧고 둥글게, 남북도 두껍게), 못 할 때 "안 됨" 소리·HUD 떨림·✕, 덤불(어두운 몸 + 흰 가시)·어둠 위 돌 예고, 밝아진 공격 예고 테두리, 첫 찔림 안내. 가능하면 색약인 사람 한 명에게도 — **정리(2026-10-29): → 판정표 3·4**
- [x] **본인 외 한 사람에게 건네기**(2026-10-26, 결과는 0090 배경)
- [x] **판정 2·3 다시**(0090, 2026-10-27 사장 "판정은 좋아", 0149): 솟구치기로 일부러 튀어나와 때리게 되는지(밀쳐내기·충격 고리·쿵), 3타가 묵직한지. 너무 세면(적이 흩어져 싸움이 늘어짐, 굴파기만 반복) 0090의 "다시 볼 조건"대로
- [x] **HUD·퀵 슬롯**(0091): 체력·게이지·퀵 슬롯이 폰 화면에서 바로 보이는지(너무 어둡거나 크지 않은지), 산딸기를 다 먹으면 지렁이로 바뀌고 깜빡이는 것이 알아보이는지, 그래서 지렁이를 실수로 먹게 되지 않는지 — **정리(2026-10-29): → 판정표 11**
- [x] **v0.1.18 확인**: — **정리(2026-10-29): → 판정표 2(누르고 있기)·8(울타리·버섯 빛·그림자)**
  - 굴파기 누르고 있기(0101): 0.45초 더 머무는 게 알맞은지, 더 머문 만큼 늘어나는 대기가 무거운지, 터치에서도 누르고 있기가 되는지
  - 잠긴 문 울타리(0094·0096~0099): 솟고 가라앉는 움직임, 보라 실 굵기
  - 어두운 굴의 버섯 빛(0095·0100): 충분히 보이는지, 심층이 너무 밝아지지 않았는지
  - 해·모닥불 그림자(0102~0106, 시험): 방향·길이·진하기가 맞는지, 팩에 구운 아래 그림자와 둘이 어색하지 않은지, 모닥불 곁 그림자가 퍼지는 모양, 빼자고 하면 끈다
- [x] **드릴 겨누기**(0139): 시동 동안 누른 쪽 둘레(±34°)의 적에게 모서리 표시가 뜨고 그쪽으로 나가는지, 원하지 않는 적에게 끌리지 않는지, 점선이 거슬리지 않는지 — **정리(2026-10-29): → 판정표 3**
- [x] **v0.2.0 확인**(나노바나나 그림, 0107~0138): — **정리(2026-10-29): → 판정표 8**
  - 대화 초상화 아홉 캐릭터(열세 묶음): 배율 3·5(홀수)에서도 칸을 꽉 채우는지(0111), 표정이 갈리는지, 물든 눈(빨강·초록·호박·하늘빛)이 보이는지
  - 컷씬 일러스트 열하나: 대화창·내레이션에 얼굴이 가리지 않는지(특히 패닝 끝: `last_bloom`·`momo_deep`), 작은 캐릭터(모모·콩이·잠든 Naïl)가 알아보이는지
  - 타이틀 바탕(0137): 해 질 녘 그림 위 메뉴 글이 읽히는지, 안개·반딧불이 어색하지 않은지, 저작권 줄이 굴 방에 겹치는 것이 거슬리는지
  - 앱 아이콘(0123): 폰 런처(원·둥근 네모)에서 뿌리 끝이 잘리는 게 거슬리는지
- [x] **v0.1.10 확인**(0058~0081을 한 번에): 웹·APK에서 — **정리(2026-10-29): → 판정표 12(저장·이어하기·슬롯·저장 지점·Chrome)·13(모모 런 배웅). 팩 소품(0077)은 나노바나나 마을 물건(0224)으로 바뀌어 닫음**
  - [x] **APK가 설치되는지**(사장 확인. 0074: v0.1.4까지는 Android 12+에서 "package appears to be invalid"로 거부됐다). 기기 모델·Android 버전을 함께 적는다
  - [x] **Android 패드 버튼**(0075, 2026-10-26 사장 "다 됨"): A·B·X·Y·LB·RB·LT·RT·Start·Select가 듣는지, 메뉴에서 A 확인·B 뒤로·기기 뒤로 키, 설정에서 버튼 다시 붙이기, 안내 글이 패드 이름으로 나오는지. 스틱이 디지털(8방향)인 게 답답한지(답답하면 아날로그·오른쪽 스틱을 넣는다)
  - **저장 지점**(0076): 필드·쉼터에서 멀리서도 보이는지, 너무 번쩍이지 않는지
  - **팩으로 바꾼 소품**(0077): 가게 가판·모모 빈 자리·마을 의자·화분, HUD 하트·새싹이 어색하지 않은지
  - **쉼터부터 이어하기**(0080): 쉼터에서 앱을 껐다 켜고 이어하기 → 같은 쉼터·같은 씨앗·가방인지, 굴 안에서 끄면 마지막 쉼터부터인지
  - **저장 슬롯**(0078): 덮어 설치한 뒤 예전 기록이 슬롯 1로 이어지는지, 타이틀 시작하기·이어하기 → 슬롯 고르기, 덮어쓰기·지우기(두 번)
  - Sunnyside 그림(큰 나무·들판 나무·꽃·모닥불·버섯)이 나오는지, 장소를 바꿀 때 멈칫 없이 밝아지는지(검정이 0.2초쯤 길어진 게 거슬리지 않는지)
  - Android Chrome 글자 색, 타이틀 "v<버전> · <커밋>"
  - 모모 런: 포포 배웅과 쉼터 빈 자리 말(나일은 마을에서 기다린다)
- [x] GitHub에서 Secret `SECRETS_TOKEN`과 그 fine-grained 토큰을 지운다(0067, 2026-10-27 사장 "Secret은 지웠어")
- [x] 공식 페이지 켜기(0069, 2026-10-25 사장이 Source = GitHub Actions, `pages` 4번째 실행 성공)
- [x] **공식 페이지 보기**(0155로 다시 짬): https://aimenjoe.github.io/nail-under-the-roots/ 를 폰·PC로 보고 글·그림이 어색한 곳을 알려 준다. 실제 기기로 찍은 짧은 플레이 영상이 있으면 첫 화면·싸움 칸에 넣는다 — **정리(2026-10-29): 닫음: 사장이 2026-10-27~29 여러 번 보고 고침을 요청해 반영(0228·0229)**

### 판정 (한 사람의 의견을 들은 뒤, 몰아서)
- [x] **싸움 손맛**: 패링 창 0.12초·분노 +4, 행동 대기(먹기 0.35초·대기 1.5초, 0038), 공격 예고가 읽히는지(0025), 드릴 시동·거리·벽 쿵(0024), 장신구·퀵 아이템 — **정리(2026-10-29): → 판정표 1**
- [x] **보스**: 튜토리얼 보스 체력 36·슈퍼아머, 모모(0046) 셋째 이어 뛰기 세기, 도토(0052) 부채꼴·묻은 도토리, 콩이(0054) 튕김·버티기, 실의 꿈(0055) 보랏빛·체력 2 회복 — **정리(2026-10-29): → 판정표 5**
- [x] **모모 플레이어블**(0056): 깡충 56px·대기, 이어 뛰기 세 번 × 2, 뒷발 사거리, 작아 보이는지, 고르기 창, 모모 장면·`momo_deep` 그림 — **정리(2026-10-29): → 판정표 6(깡충은 0209·0229로 바뀜)**
- [x] **런 구조**: 필드 + 길 3개가 10~15분인지(0042), 필드 크기·적 밀도·던전 방 수·카메라 속도·부활 규칙, 반딧불·씨앗·산딸기 개수와 자석 반경, 포포의 응원 비율, 길 지도 갈래(다음 층만 보임), 쉼터 가게 값, 마을(0045) 꾸미기 값·잎 자람, 큰 나무 재주 값(0047)·빛남(0061), 저널 목표 숫자(0048), 실뜨기 1~10 어려움(0043), 오늘의 굴(0044) — **정리(2026-10-29): → 판정표 7**
- [x] **그림**: 지도(0062·0063: 둥근 벽·바닥 띠가 어지럽지 않은지, 던전 바위가 싸움을 막는지), 적 다섯 종 구별, Naïl 스프라이트(털빛), 모모 물든 모습(스프라이트), 컷씬 일러스트 길이·패닝(0039). 초상화·일러스트 그림은 위 "v0.2.0 확인" — **정리(2026-10-29): → 판정표 8(적·모모 그림은 새 그림 C3·C4로 바뀜)**
- [x] **이야기·글**: 0037 뼈대에서 어색한 곳, 튜토리얼 10단계 길이·포포 말투(0023), 수수·이웃 말투 — **정리(2026-10-29): → 판정표 9**
- [x] **기기**: iPhone Safari(안티에일리어싱 끔, 0026·대화창 버벅임, 저전력 모드 끄고), 폰 터치 공격 버튼 크기·가게/길 지도 닫기(✕·바깥 탭), 패드 실기(다시 붙이기, 장치별 안내 0036, 닌텐도 배치), 화면 떨림(0034), 타이틀 글자 테두리(0035), 가게 사기 전 확인 창, 세로↔가로 초상화 크기, 껐다 켜도 기록이 남는지(0041) — **정리(2026-10-29): → 판정표 12**
- [x] **번역**: 브라질 포르투갈어 검수(가능하면 원어민, 0033) — **정리(2026-10-29): → 판정표 14**

### 정할 것
- [x] 필드 = 넓은 쉼터로 합칠지(0030 "제안") → 합치지 않고 쉼터 지도 셋·숨은 자리·필드 지름길(0151)
- [x] 굴토끼 가족(할매 실 속) 갈래를 이야기에 넣을지(2026-10-27 넣는다: v0.4.0 A, 셋째 길 갈래·모모의 엄마, 0145), 모모 전용 재주·장신구(0142로 넣음)
- [x] 컷씬 일러스트를 사람이 그릴지(본인/외주). 정하면 `docs/art/cutscene-illustrations.md`를 넘긴다(0039) — **정리(2026-10-29): 닫음: 그림은 바꾸지 않는다(0232)**
- [x] 다음 캐릭터(0040 순서 7) — **정리(2026-10-29): 다회차 깊이 묶음으로(v0.6 뒤, 0232)**
- [x] iOS 배포 길(0086): Apple Developer Program($99/년) + CI 서명 → TestFlight로 갈지, iOS 패드 다리(GCController)를 언제 넣을지 — **정리(2026-10-29): 닫음: TestFlight까지(0232)**
- [x] Android 개발자 인증(2026-09 일부 나라, 2027 전 세계): 사이드로드 APK도 인증된 개발자 서명이 필요해진다(ADB 설치는 예외). 무료 "제한 배포" 계정(기기 20대)으로 할지, 정식 등록할지, 릴리스 서명 키를 언제 만들지 — **정리(2026-10-29): 닫음: 정식 계정 $25(0232)**
