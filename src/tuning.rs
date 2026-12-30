//! 손맛 수치. 전부 여기에. (docs/phase-1-combat-prototype.md 초안 → 플레이하며 조정)
//!
//! 단위: 거리 px(내부 해상도 320×180 기준), 시간 초, 속도 px/s.

// ---- 시간 --------------------------------------------------------------
/// 로직 고정 타임스텝(60Hz).
pub const TICK_DT: f32 = 1.0 / 60.0;
/// 한 렌더 프레임이 이보다 길면 잘라서 "죽음의 나선"을 막는다.
pub const MAX_FRAME_DT: f32 = 0.25;

// ---- 방 ----------------------------------------------------------------
pub const VIEW_W: f32 = 320.0;
pub const VIEW_H: f32 = 180.0;
pub const WALL: f32 = 8.0;
/// 위쪽 벽 두께. 3/4 시점이라 벼랑 앞면(16px)이 보인다(docs/decisions/0006).
pub const WALL_TOP: f32 = 24.0;

// ---- 플레이어 ------------------------------------------------------------
pub const PLAYER_RADIUS: f32 = 6.0;
pub const PLAYER_SPEED: f32 = 90.0;
/// 시작 체력. 3이면 오래 못 버틴다(사장 피드백 2026-10-25) → 5 + 산딸기 회복(docs/decisions/0016)
/// → 다시 3(0253, 사장 "시작시에는 3개로": 재주·뿌리 심장·장신구로 늘어나는 폭이 커져 16칸까지 갔다).
pub const PLAYER_HP: i32 = 3;
/// 최대 체력의 상한(0253, 사장 "최대 12개까지만"): 재주·뿌리 심장·장신구를 다 더해도 이 위로는 안 오른다.
/// 하트 12칸 = HUD 왼쪽 위 123px — 화면 가운데 보스 이름표(x 130~)에 닿지 않는다.
pub const MAX_HP_CAP: i32 = 12;
/// 퀵 슬롯이 저절로 바뀌었을 때 깜빡이는 시간(0091).
pub const QUICK_FLASH: f32 = 1.2;
/// 피격 후 무적 시간.
pub const PLAYER_HURT_INVULN: f32 = 0.8;
pub const PLAYER_HURT_KNOCKBACK: f32 = 170.0;
/// 맞음 테두리(화면 가장자리 붉은 번쩍임)가 가장 진한 길이(초). 등급의 `edge`가 이보다 길면 그만큼 진하게 머문다(렌더가 나눈다).
pub const PLAYER_HURT_EDGE: f32 = 0.35;

/// 맞은 쪽(플레이어)의 손맛 한 벌(0269, 요구 2.3): 히트스톱(초)·흔들림 외상(0..1, 흔들림 = `SHAKE_MAX_OFFSET` × 외상²)·
/// 킥(px, 밀려난 쪽으로)·붉은 테두리(초). 전엔 모든 근원이 0.12 / 0.7 / 5 / 0.35 하나였다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HurtFeel {
    pub hitstop: f32,
    pub shake: f32,
    pub kick: f32,
    pub edge: f32,
}

/// 보통 잡몹의 몸통·탄. 외상 0.35 → 흔들림 0.49px라 반올림에서 0 — 작은 타격은 킥이 맡는다(KB melee-light…: 제곱 곡선).
pub const HURT_LIGHT: HurtFeel = HurtFeel {
    hitstop: 0.08,
    shake: 0.35,
    kick: 3.0,
    edge: 0.30,
};
/// 곧게 오는 센 공격(돌진·혀)·피해 2 이상.
pub const HURT_HEAVY: HurtFeel = HurtFeel {
    hitstop: 0.12,
    shake: 0.55,
    kick: 5.0,
    edge: 0.40,
};
/// 길의 주인·엘리트·토끼풀 충격파.
pub const HURT_BOSS: HurtFeel = HurtFeel {
    hitstop: 0.14,
    shake: 0.70,
    kick: 6.0,
    edge: 0.45,
};
/// 바닥·천장의 것(덤불·떨어진 돌·묻은 도토리): 짧게 — 걸음이 덜 끊기게.
pub const HURT_HAZARD: HurtFeel = HurtFeel {
    hitstop: 0.06,
    shake: 0.30,
    kick: 2.0,
    edge: 0.30,
};
/// 포자 구름(0264, 스며드는 피해): 멈춤·킥 없음 — 테두리와 아주 옅은 흔들림만.
pub const HURT_SEEP: HurtFeel = HurtFeel {
    hitstop: 0.0,
    shake: 0.12,
    kick: 0.0,
    edge: 0.25,
};
/// 입력 버퍼. 이 시간 안에 들어온 공격/굴파기 입력은 가능해지는 순간 실행된다.
pub const INPUT_BUFFER: f32 = 0.10;
/// 스틱 데드존(반지름). 데스크톱·웹 패드와 Android 패드 축(0143)이 같이 쓴다.
pub const STICK_DEADZONE: f32 = 0.2;
/// 메뉴 탐색(스틱): 큰 축이 이만큼 기울면 한 칸, 이 밑으로 돌아와야 다음 칸(히스테리시스).
/// 데드존을 뺀 뒤 0..1 값 기준. 0.5/0.3은 흔한 UI 내비게이션 기본값 근처(KB gamepad-and-android-input).
pub const NAV_PRESS: f32 = 0.5;
pub const NAV_RELEASE: f32 = 0.3;
/// 누르고 있을 때 반복: 처음 지연, 그 뒤 간격(초).
pub const NAV_REPEAT_DELAY: f32 = 0.35;
pub const NAV_REPEAT_EVERY: f32 = 0.1;
/// 컷씬 건너뛰기: 뒤로(또는 터치로 건너뛰기 안내)를 이만큼 누르고 있어야 한다(실수로 넘기지 않게, 0247).
pub const SKIP_HOLD: f32 = 0.8;

// ---- 발톱 3연타 ------------------------------------------------------------
/// 타별 스윙 길이. 1·2타 빠름, 3타 느림.
pub const CLAW_SWING_TIME: [f32; 3] = [0.12, 0.12, 0.20];
/// 타별 히트박스 활성 구간 (시작, 끝).
pub const CLAW_ACTIVE: [(f32, f32); 3] = [(0.02, 0.08), (0.02, 0.08), (0.05, 0.14)];
/// 3타 뒤 추가 경직.
pub const CLAW_RECOVERY: [f32; 3] = [0.0, 0.0, 0.14];
/// 스윙이 끝난 뒤 다음 타로 이어지는 입력 유효 시간.
pub const CLAW_COMBO_WINDOW: f32 = 0.30;
/// 공격 중 이동 속도 배율.
pub const CLAW_MOVE_FACTOR: f32 = 0.4;
/// 히트박스: 전방 반원 반지름.
pub const CLAW_RANGE: f32 = 17.0; // 0258: 14 → 17(사장 "타격 범위가 좁다", 무기 표의 근접 타 범위도 모두 1.2배)
/// 스윙 시작 시 전방으로 살짝 전진.
pub const CLAW_LUNGE: f32 = 45.0;
pub const CLAW_DAMAGE: [i32; 3] = [1, 1, 2];
/// 3타(마무리)는 "그저 그렇다"(첫 바깥 판정, 0090): 넉백 230 → 330(마찰 9로 약 25px → 37px 밀림), 멈춤·흔들림·경직도 올림.
/// 마무리 타의 충격 이펙트·소리는 world(`finisher_impact`).
pub const CLAW_KNOCKBACK: [f32; 3] = [90.0, 90.0, 330.0];
pub const CLAW_STUN: [f32; 3] = [0.15, 0.15, 0.50];
pub const CLAW_HITSTOP: [f32; 3] = [0.08, 0.08, 0.15];
pub const CLAW_SHAKE: [f32; 3] = [0.15, 0.15, 0.55];

// ---- 가장 깊은 곳: 실매듭 끊기(0162) ----------------------------------------
/// 매듭 체력(평타 1, 마무리 타 2, 강공격은 `DEEP_HEAVY_MUL`배). 매듭 반지름(판정·그림).
pub const DEEP_KNOT_HP: i32 = 6;
pub const DEEP_KNOT_R: f32 = 10.0;
pub const DEEP_HEAVY_MUL: i32 = 2;
/// 할매의 당기기: 사이 시간(초, 끊은 매듭마다 `DEEP_PULL_STEP`씩 짧아진다), 예고(초), 뻗는 시간(초), 닿는 거리, 실의 반폭.
pub const DEEP_PULL_EVERY: f32 = 3.2;
pub const DEEP_PULL_STEP: f32 = 0.7;
pub const DEEP_PULL_WINDUP: f32 = 0.9;
pub const DEEP_PULL_TIME: f32 = 0.3;
pub const DEEP_PULL_REACH: f32 = 150.0;
pub const DEEP_THREAD_W: f32 = 5.0;
/// 감기면: 가운데로 끌려가는 속도, 감겨 있는 시간, 몇 번 감기면 실에 잠기나(쉼터 모닥불로).
pub const DEEP_PULL_SPEED: f32 = 240.0;
/// 할매 2단계(0233): 매듭이 하나 남으면 당기기가 두 번 잇달아 온다 — 둘째는 첫째가 끝나고 이만큼 뒤.
pub const DEEP_ECHO_GAP: f32 = 0.7;
pub const DEEP_WRAP_TIME: f32 = 1.3;
pub const DEEP_WRAPS: u32 = 3;
/// 셋 다 끊은 뒤 엔딩까지: 놓아주기 이펙트(0163, 실이 풀리고 흰 꽃잎, 빛이 커진다)를 본다.
pub const DEEP_DONE_DELAY: f32 = 3.4;
/// 단계(0263): 첫 매듭 뒤 부채꼴 세 가닥의 벌어짐(라디안)·바닥 실 그물 수.
pub const DEEP_FAN_SPREAD: f32 = 0.32;
pub const DEEP_WEBS: usize = 4;
/// 둘째 매듭 뒤: 둘레를 쓰는 실(사이·예고·반 바퀴 시간), 어둠(덮는 정도·Naïl 둘레 빛 반지름).
pub const DEEP_SWEEP_EVERY: f32 = 5.5;
pub const DEEP_SWEEP_WINDUP: f32 = 1.0;
pub const DEEP_SWEEP_TIME: f32 = 2.0;
pub const DEEP_GLOOM: f32 = 0.45;
pub const DEEP_GLOOM_RADIUS: f32 = 70.0;
/// 길의 주인의 실 그림자(0263 B): 남는 시간·체력.
pub const DEEP_SHADE_TIME: f32 = 9.0;
pub const DEEP_SHADE_HP: i32 = 6;
/// 마지막 굵은 실(0263 D): 셋째 매듭 뒤 첫 당기기까지, 예고(길게), 반폭, 못 받아쳤을 때 다음까지.
pub const DEEP_FINAL_DELAY: f32 = 1.2;
pub const DEEP_FINAL_WINDUP: f32 = 1.3;
pub const DEEP_FINAL_W: f32 = 9.0;
pub const DEEP_FINAL_GAP: f32 = 1.4;
/// 굵은 실의 끝이 뻗어 오는 빠르기(px/초, 사장 2026-12-04 "실이 실제로 보여야함 … 너무 순식간"): 전에는 예고 끝 한 틱에 판정했다.
/// 130으로 넣었다가 설문(같은 날) "지금은 또 너무 느리니 조금만 빨리" → 160 → "아주 약간만 더 빨리" 180.
/// 60~120px 앞의 Naïl에게 0.33~0.67초 — 끝이 보이고, 닿기 `STRIKE_CUE_LEAD` 전에 번쩍·'팅'이 들린 뒤 누르면 받아치기 창 안에 든다.
pub const DEEP_FINAL_SPEED: f32 = 180.0;
/// 받아친 굵은 실의 끝이 할매에게 되돌아가는 빠르기(px/초, 사장 2026-12-04 "튕기면 되돌아가도록") — 뻗어 온 것의 두 배,
/// 100px이면 0.28초 뒤 할매에 닿아 다 풀린다.
pub const DEEP_FINAL_BACK_SPEED: f32 = 360.0;
/// 굵은 실의 받아치기 창(사장 2026-12-04 "패링창이 좀 넉넉해야겠어" → 설문 "0.3초 정도의 창으로"): 끝이 닿기 이만큼(초) 안에
/// 휘둘렀으면 받아친다(보통 `PARRY_WINDOW` 0.12초 — 휘두르기가 끝나도 센다), 닿은 뒤에도 `DEEP_FINAL_LATE`초는 늦은 누름을 받는다.
/// 둘을 더해 약 0.3초 — 번쩍·'팅'(닿기 0.33초 전) 뒤 0.1~0.4초쯤, 사람이 보고 누르는 0.25초가 한가운데.
pub const DEEP_FINAL_PARRY_WINDOW: f32 = 0.22;
pub const DEEP_FINAL_LATE: f32 = 0.08;

// ---- 토끼풀(물든 어미 굴토끼, 0165) ----------------------------------------
/// 발 구르기 예고(초, 반 아래면 짧게). 충격파 반지름·퍼지는 시간·떨어지는 실 그물 수·밀어내는 힘.
pub const CLOVER_THUMP_WINDUP: f32 = 0.7;
pub const CLOVER_THUMP_WINDUP_HURT: f32 = 0.5;
pub const CLOVER_WAVE_R: f32 = 44.0;
pub const CLOVER_WAVE_TIME: f32 = 0.35;
pub const CLOVER_WAVE_WEBS: usize = 3;
pub const CLOVER_WAVE_KNOCK: f32 = 180.0;
/// 뒷발 차기: 연달아 차는 수, 차기를 고르는 거리, 둘째 차기 예고에서 건너뛰는 비율.
pub const CLOVER_KICKS: u32 = 2;
pub const CLOVER_KICK_NEAR: f32 = 40.0;
pub const CLOVER_KICK_REAIM: f32 = 0.6;
/// 품기(반 아래, 한 번): 고치로 가 실을 감는 시간, 실 한 가닥을 뻗는 때·닿는 길이·반폭, 걸리면 끌려가는 힘·잠금.
pub const CLOVER_GATHER_TIME: f32 = 2.2;
pub const CLOVER_THREAD_AT: f32 = 1.0;
pub const CLOVER_THREAD_REACH: f32 = 150.0;
pub const CLOVER_THREAD_WIDTH: f32 = 5.0;
pub const CLOVER_PULL: f32 = 220.0;
pub const CLOVER_PULL_LOCK: f32 = 0.6;
/// 늘 고치와 Naïl 사이에 서려 한다: 고치 가운데에서 플레이어 쪽으로 이만큼.
pub const CLOVER_GUARD_DIST: f32 = 34.0;
/// 아기들의 고치(때릴 수 없다) 반지름.
pub const COCOON_R: f32 = 9.0;

// ---- 강공격(0161) --------------------------------------------------------
/// 공격은 떼는 순간 평타(사장 선택 2026-10-27: 1타부터 강공격이 되게). 누른 지 이만큼(초) 안에 떼면 평타,
/// 그 뒤로는 모으는 자세(느려지고 발톱에 빛). 모으기 수치는 누른 때부터 센다.
/// 누른 때(또는 평타 뒤 계속 누른 때)부터 이만큼(초) 지나 떼면 강공격(수치는 `moveset::heavy_of`).
pub const HEAVY_CHARGE: f32 = 0.45;
/// 평타를 낸 누름을 이만큼(초) 넘게 쥐고 있으면 모으는 자세(0255). 그 아래는 그냥 누른 것 — 모으기에 들어서지 않는다.
/// 모으기에 들어선 뒤에는 언제 떼든 무언가 나간다(다 모였으면 강타, 아니면 다음 평타; 사장 "중간 취소로 공격이 나가지 않는
/// 경우는 없어야 함"). 박자에 누르는 손은 0.25초까지 쥐고 있어(시험 `every_weapon_chains_every_hit_on_the_beat_whatever_the_tap_length`)
/// 그보다 길게. 모으기는 스윙·후딜레이가 끝난 뒤에만 들어선다 — 다음 타를 늦추는 것은 무기의 공격 속도뿐이다.
pub const HEAVY_HOLD_START: f32 = 0.27;
/// 모으기 시계는 스윙 시작에서 이만큼(초) 뒤부터 센다(0255): 다 모이는 때 = 누른 지 `HEAVY_CHARGE_LEAD + HEAVY_CHARGE`(0.55초) —
/// 예전에 활성 구간 끝(0.1초 안팎)부터 세던 것과 같은 느낌, 스윙이 긴 무기도 같다.
pub const HEAVY_CHARGE_LEAD: f32 = 0.1;
/// 적 예고가 다 찬 채로 보이는 시간(초, 0188). 공격이 나가는 틱에 예고가 사라지므로, 진행이 그 틱에 1이 되면 다 찬 그림은
/// 한 번도 그려지지 않았다(마지막에 보이는 건 97% 안팎 — "꽉 차기 전에 공격이 나온다", 사장). 공격 시각은 그대로 두고
/// 그림만 이만큼 먼저 다 찬다. 짧은 예고는 길이의 `TELE_FULL_SHARE`까지만.
/// 0327(사장 2026-12-03 "실제 충돌 타이밍보다 약간만 빨리 완료되면 좋겠어. 사람이 보고 반응하는 시간 만큼은 있어야"): 0.1 → 0.25초 —
/// 다 찬 것을 보고 누르기까지 사람 반응 0.2~0.3초(KB 적 공격의 박자)라, 다 찬 순간에 반응하면 받아치기 창(`PARRY_WINDOW`) 안에 든다.
/// 돌진 띠는 몸이 닿기 이만큼 전에(`Enemy::lane_fill`). 몸의 번쩍(`STRIKE_CUE_LEAD` 0.33초)이 조금 앞서 "번쩍 → 다 참 → 맞음".
pub const TELE_FULL_HOLD: f32 = 0.25;
/// 짧은 예고는 다 찬 채로 남는 시간이 예고 길이의 이 몫까지(0327: 1/4 → 0.4 — 반응 시간을 남기되 차오르는 그림도 보이게).
pub const TELE_FULL_SHARE: f32 = 0.4;
/// 몸의 번쩍(0326, 사장 2026-12-03 "공격 모션이 명확하고 박자가 맞으면 예고 없이 모션만 보고도 패링 가능"): 공격이 닿기 이만큼(초)
/// 전에 적의 몸 테두리가 한 번 빛나고 '팅'. 보고 → 누르기까지 사람 반응 0.2~0.3초(KB 적 공격의 박자 · 신호 + 공격 ≥ 340ms)라
/// 번쩍을 보고 누르면 받아치기 창(`PARRY_WINDOW` 0.12초 — 닿기 전에 휘두른 것) 안에 든다. 모든 적이 같은 앞섬이라
/// "번쩍 → 한 박 → 맞음"이 몸에 익는다. 준비가 이보다 짧으면 그 70% 앞에서.
pub const STRIKE_CUE_LEAD: f32 = 0.33;
/// 번쩍이 보이는 길이(초). 짧게 — 길게 켜 두면 "언제"가 흐려진다(번쩍은 순간, 바닥은 자리).
pub const STRIKE_CUE_TIME: f32 = 0.12;
/// 박자 콤보(0167 → 0174): 다음 타의 박자는 이번 스윙(평타·강타) 시작부터 `BEAT_PERIOD`(초) — 스윙·후딜레이가 더 길면 그 끝.
/// 박자 ±`BEAT_WINDOW` 안에서 누르면 그 자리에서 나가고 덤(`Event::Beat`). 창 전에 누르면 박자까지 기다렸다 나간다(스냅,
/// 덤 없음 — 연타는 박자보다 빠를 수 없다). 창 뒤에 누르면 그 자리에서 나간다(덤 없음).
/// 0.25초(초당 4타)는 귀로 박자를 잡기엔 빨랐다(사장, 0183) → 0.36초도 "아직 조금 빠르다"(0184) → 0.42초(약 143 BPM,
/// 사람이 편하게 두드리는 간격 0.45~0.6초의 바로 아래), 창 ±0.09초.
pub const BEAT_PERIOD: f32 = 0.42;
/// 무기 무게마다 박자(0267, 사장 "무기의 공격속도에 따라 박자가 달라지는게 맞아"). `BEAT_PERIOD`는 보통 무기(두더지 발톱·뒷발).
/// 가벼운 4연타(새싹 발톱·가시덩굴 각반·새싹 짚신)는 빨리, 무거운 2연타(바위 발톱·조약돌 덧신·호두)는 느리게, 던지기는 조금 느리게.
/// 창(`BEAT_WINDOW`)은 박자 길이에 비례한다. 초당 피해(한 대상): 가벼움 3.3 · 보통 3.2 · 던지기 2.9 · 무거움 3.7(등딱지·넉백의 값).
pub const BEAT_LIGHT: f32 = 0.30;
pub const BEAT_LIGHT_THROW: f32 = 0.36;
pub const BEAT_THROW: f32 = 0.46;
pub const BEAT_HEAVY: f32 = 0.68;
pub const BEAT_WINDOW: f32 = 0.09;
/// 박자 고리(0174): 스윙 시작에 `BEAT_RING_START` 반지름에서 박자에 `BEAT_RING_END`(과녁 고리)로 닫힌다. 창 안이면 밝게.
pub const BEAT_RING_START: f32 = 18.0;
pub const BEAT_RING_END: f32 = 7.0;
/// 박자를 맞춘 뒤 머리 위 음표(연속 수)가 남는 시간(초).
pub const BEAT_PIP_SHOW: f32 = 0.9;
/// 박자에 맞춰 나간 타는 조금 더 세게 느껴진다(0168, 사장 "내 아이디어도 차용"): 멈춤·흔들림·카메라 킥 덤.
pub const BEAT_HITSTOP_BONUS: f32 = 0.02;
pub const BEAT_SHAKE_BONUS: f32 = 0.05;
/// 콤보의 모든 이음이 박자였으면 마무리 타 넉백 배율 + 피해 덤(0189, 사장: 다 맞춘 보상이 손에 잡히게 — 딱 맞춘 강타와 같은 +1).
pub const FULL_BEAT_KNOCK: f32 = 1.25;
pub const FULL_BEAT_DAMAGE: i32 = 1;
/// 다 모인 뒤 이만큼(초) 안에 떼면 "딱 맞춘 강타"(0168): 피해 +1, 더 긴 멈춤·큰 킥.
pub const HEAVY_PERFECT: f32 = 0.15;
pub const HEAVY_PERFECT_DAMAGE: i32 = 1;
pub const HEAVY_PERFECT_HITSTOP: f32 = 0.04;
/// 카메라 킥(0168): 맞힌 쪽으로 이만큼(px) 찼다가 `KICK_DECAY`/초의 지수로 돌아온다. 평타 / 마무리 타 / 강공격 / 박자·딱 맞춤 덤.
pub const KICK_LIGHT: f32 = 2.0;
pub const KICK_FINISHER: f32 = 3.0;
pub const KICK_HEAVY: f32 = 4.0;
pub const KICK_BONUS: f32 = 1.0;
pub const KICK_DECAY: f32 = 22.0;
/// 강공격이 맞은 순간·다 모인 순간의 흰 번쩍(초, 흔들림 설정을 따른다).
pub const HEAVY_HIT_FLASH: f32 = 0.04;
pub const HEAVY_READY_FLASH: f32 = 0.03;
/// 벽 쿵(0168): 강공격 넉백으로 벽을 향해 이 속도(px/s) 넘게 박히면 피해 +1 + 파편 + 긴 멈춤.
/// 벽을 향한 몫만 센다(0396) — 벽을 따라 스치는 것은 쿵이 아니다. 스침은 빠르기가 아니라 각도로 가른다(0399):
/// 벽을 향한 몫이 전체 빠르기의 `WALL_SLAM_ANGLE`배(약 24°) 넘어야. 0396의 120은 넉백이 마찰로 줄어 벽에서 25px 안쪽만 쿵이 났고
/// 보스(넉백 0.45배)는 거의 안 났다(실기기 "벽꽝으로 쓰려던 효과는 아예 안보이는데?").
pub const WALL_SLAM_DAMAGE: i32 = 1;
pub const WALL_SLAM_SPEED: f32 = 30.0;
pub const WALL_SLAM_ANGLE: f32 = 0.4;
/// 쓰러뜨린 센 타도 벽 쿵(0401, 사장 "벽꽝 한번도 못봄"): 강타가 잡몹을 거의 한 방에 쓰러뜨려, 살아서 날아가야 나는 벽 쿵이
/// 실제 플레이에서는 나지 않았다. 쓰러진 몸이 이 초 안에 벽에 박힐 넉백이면 몸을 벽까지 옮겨 벽 쿵과 함께 쓰러뜨린다
/// (두더지 강타로 벽에서 약 50px 안쪽 — 더 멀면 한 번에 옮기는 거리가 커 어색하다).
pub const WALL_SLAM_KILL_TIME: f32 = 0.25;
/// 볼링(0267, 모모): 마무리 차기·강타에 맞은 적이 `LAUNCH_TIME`초 동안 `LAUNCH_MIN_SPEED`보다 빠르게 날면 부딪는 적을 친다 —
/// 피해 `BOWL_DAMAGE`, 공이 날던 쪽으로 `BOWL_KNOCK`(맞은 적도 날아가 다음 적을 칠 수 있다), 공은 `BOWL_KEEP`배로 느려진다.
pub const LAUNCH_TIME: f32 = 0.45;
pub const LAUNCH_MIN_SPEED: f32 = 110.0;
pub const BOWL_DAMAGE: i32 = 1;
pub const BOWL_KNOCK: f32 = 170.0;
pub const BOWL_STUN: f32 = 0.3;
pub const BOWL_KEEP: f32 = 0.6;
pub const BOWL_CD: f32 = 0.4;
pub const BOWL_HITSTOP: f32 = 0.05;
pub const WALL_SLAM_HITSTOP: f32 = 0.12;
pub const WALL_SLAM_SHAKE: f32 = 0.5;
/// 모으는 동안 발 쪽으로 빨려 드는 먼지: 간격(초)·반지름.
pub const CHARGE_PULL_EVERY: f32 = 0.07;
pub const CHARGE_PULL_R: f32 = 13.0;
/// 모으는 동안 이동 배율.
pub const HEAVY_MOVE_FACTOR: f32 = 0.5;

// ---- 굴파기 ------------------------------------------------------------
/// 땅속 최대 시간. 지나면 자동으로 솟구친다.
pub const BURROW_MAX_TIME: f32 = 0.35;
/// 땅속 이동 배율(0160): 정한 시간까지는 빠르게 파고 가는 대시(톡 = 피하기), 그 뒤 힘을 모으는 동안은 느리다.
/// 전엔 내내 1.3배라 톡이 "잠깐 숨었다 나옴"으로만 느껴졌다(사장 "짧은 땅파기가 동작하는 느낌이 별로 없네").
pub const BURROW_DASH_FACTOR: f32 = 2.1;
pub const BURROW_CHARGE_FACTOR: f32 = 0.55;
/// 파고드는 그림(0160): 이 시간 동안 Naïl이 땅속으로 가라앉고 흙더미가 솟는다.
pub const BURROW_DIVE_TIME: f32 = 0.1;
/// 솟구칠 때 튀어 오르는 높이(px, 0160): 땅에서 폴짝 뛰쳐나왔다 내려앉는다.
pub const EMERGE_POP_HEIGHT: f32 = 11.0;
/// 굴파기 버튼을 누르고 있으면 땅속 시간에 이만큼(초)까지 더 머문다. 떼면 바로 솟구친다(0101).
pub const BURROW_HOLD_EXTRA: f32 = 0.45;
/// 더 머문 1초마다 굴파기 대기가 이만큼(초) 늘어난다: 오래 숨을수록 다음 굴이 늦다.
pub const BURROW_HOLD_CD: f32 = 1.0;
/// 누르고 있기 = 힘 모으기(0158): 정한 시간을 지나 머무는 동안 힘이 BURROW_HOLD_EXTRA에 걸쳐 0→1로 찬다.
/// 다 차면 솟구침이 이만큼 커진다(반지름·넉백은 배, 나머지는 더함). 밀쳐내기 반지름도 같은 배.
pub const EMERGE_CHARGE_RADIUS: f32 = 1.45;
pub const EMERGE_CHARGE_KNOCKBACK: f32 = 1.5;
pub const EMERGE_CHARGE_DAMAGE: i32 = 1;
pub const EMERGE_CHARGE_STUN: f32 = 0.3;
pub const EMERGE_CHARGE_HITSTOP: f32 = 0.05;
pub const EMERGE_CHARGE_SHAKE: f32 = 0.35;
/// 힘을 모으는 동안 땅이 운다: 틱마다 더하는 흔들림(힘에 비례) · 흙알 튀는 간격(틱).
pub const BURROW_RUMBLE_SHAKE: f32 = 0.012;
pub const BURROW_RUMBLE_EVERY: u32 = 5;
/// 달리며 모으기(0215): 멀리뛰기를 뛸 수 있게 되면(`RUN_MIN` 뒤) 땅파기 모으기처럼 땅이 운다 — 흔들림은 땅파기를 다 모았을 때의 이만큼.
pub const RUN_RUMBLE: f32 = 0.6;

// ---- 길의 샘·출구(0159) ------------------------------------------------------
/// 샘 가운데에서 이 안이면 발을 담근 것(회복).
pub const SPRING_RADIUS: f32 = 15.0;
/// 끝방 출구가 화면 밖일 때 가장자리 표시를 띄우기까지(초): 보상을 줍는 동안은 조용히.
pub const EXIT_MARK_DELAY: f32 = 1.5;
/// 실뿌리(0210): 쉼터를 지난 런에서 쓰러져 쉼터에서 깨어날 수 있는 횟수. 다 감긴 뒤 또 쓰러지면 런이 끝난다(도움 모드는 없음).
pub const RUN_LIVES: u32 = 3;
/// 쿨다운(솟구친 순간부터).
pub const BURROW_COOLDOWN: f32 = 0.6;
/// 모모의 회피 깡충(0056): 체공 시간·거리·높이(그림). 공중에서는 안 맞고 적·탄·묻힌 도토리를 넘는다. 대기는 굴파기 대기와 같은 값을 쓴다.
pub const HOP_TIME: f32 = 0.34;
pub const HOP_DIST: f32 = 56.0;
pub const HOP_HEIGHT: f32 = 10.0;
/// 달리기·멀리뛰기(0209, 모모·도토): 회피를 쥔 채 내려앉으면 걷기의 `RUN_SPEED`배로 달린다. `RUN_MIN`보다 짧게
/// 달리고 떼면 그냥 서고(대기만 돈다), 그 뒤로 떼면 달리는 쪽으로 늘 `JUMP_DIST`만큼 뛴다 — 달리는 동안 내려앉을 자리를
/// 바닥에 보이고, 조준은 달리는 방향과 떼는 자리로 한다(0211, 예전엔 달린 시간만큼 64~100px라 어디 내려앉을지 몰랐다).
/// 멀리뛰기는 공중 무적(`JUMP_TIME`), 모모는 내려앉으며 둘레를 밟는다(재주 발 구르기면 `JUMP_STOMP_TALENT`배 넓고 +1).
pub const RUN_SPEED: f32 = 1.5;
/// 회피의 밀치기(0214): 모모 깡충 착지·도토 뒤로 뛰기 도약 자리 둘레 `SHOVE_RADIUS` 안의 적을 `SHOVE_KNOCK`으로(피해 없음).
/// 보스는 `SHOVE_BOSS`배.
pub const SHOVE_RADIUS: f32 = 20.0;
pub const SHOVE_KNOCK: f32 = 150.0;
pub const SHOVE_BOSS: f32 = 0.35;
pub const RUN_MIN: f32 = 0.2;
pub const JUMP_TIME: f32 = 0.42;
pub const JUMP_DIST: f32 = 72.0;
/// 모모 멀리뛰기 조준 붙기(0213): 달리는 쪽 부채꼴(코사인 `JUMP_LOCK_COS` ≈ 50°) 안, `JUMP_LOCK_MIN`~`JUMP_LOCK_MAX` 거리의
/// 적이 있으면 내려앉을 자리가 그 적에게 붙는다(여럿이면 원래 자리에서 가장 가까운 적). 떼면 그 적 위로 뛴다.
pub const JUMP_LOCK_COS: f32 = 0.64;
pub const JUMP_LOCK_MIN: f32 = 20.0;
pub const JUMP_LOCK_MAX: f32 = 104.0;
pub const JUMP_HEIGHT: f32 = 18.0;
pub const JUMP_STOMP_RADIUS: f32 = 22.0;
pub const JUMP_STOMP_DAMAGE: i32 = 2;
pub const JUMP_STOMP_TALENT: f32 = 1.3;
/// 모모의 특기 이어 뛰기(0056): 기 게이지를 다 써서 세 번 뛴다. 뛸 때마다 입력 쪽으로 다시 겨누고, 착지마다 둘레에 피해.
pub const CHAIN_HOPS: u32 = 3;
pub const CHAIN_HOP_TIME: f32 = 0.30;
pub const CHAIN_HOP_DIST: f32 = 60.0;
pub const CHAIN_HOP_HEIGHT: f32 = 16.0;
pub const CHAIN_RADIUS: f32 = 28.0;
pub const CHAIN_DAMAGE: i32 = 2;
pub const CHAIN_KNOCKBACK: f32 = 180.0;
pub const CHAIN_STUN: f32 = 0.5;
pub const CHAIN_HITSTOP: f32 = 0.06;
pub const CHAIN_SHAKE: f32 = 0.35;
pub const CHAIN_RECOVER: f32 = 0.25;
/// 이어 뛰기 겨누기(0261): 입력 쪽 원뿔 안·이 거리 안의 가장 가까운 방향의 적에게 뛴다.
pub const CHAIN_ASSIST_CONE: f32 = 0.6;
pub const CHAIN_ASSIST_RANGE: f32 = 180.0;
/// 솟구침 범위 공격 반지름. 16이면 적 바로 밑에서만 맞아 "숨는 용도"로만 썼다(첫 바깥 판정, 0090) → 22.
pub const EMERGE_RADIUS: f32 = 22.0;
/// 솟구침 동작 시간(이동 불가). 0.12 → 0.15: 튀어 올랐다 내려앉는 그림이 보이게(0160).
pub const EMERGE_TIME: f32 = 0.15;
/// 솟구친 직후 공격 불가 시간(리스크). 솟구친 뒤 바로 발톱으로 잇게 0.10 → 0.06(0090).
pub const EMERGE_NO_ATTACK: f32 = 0.06;
/// 기습 보상: 평타 한 대(1)보다 세게(0090).
/// 사장 2026-10-27: 톡은 1, 힘을 다 모으면 2(0090의 "세면 1로"를 힘 모으기와 함께 적용, 0158).
pub const EMERGE_DAMAGE: i32 = 1;
pub const EMERGE_KNOCKBACK: f32 = 340.0;
pub const EMERGE_STUN: f32 = 0.6;
pub const EMERGE_HITSTOP: f32 = 0.11;
pub const EMERGE_SHAKE: f32 = 0.5;
/// 밀쳐내기(0090): 맞는 반지름 밖, 이 반지름 안의 잡몹은 피해 없이 바깥으로 밀려나고 잠깐 멈춘다(보스는 안 밀린다).
/// 가까울수록 세게(바깥 끝은 `EMERGE_PUSH_EDGE`배).
pub const EMERGE_PUSH_RADIUS: f32 = 44.0;
pub const EMERGE_PUSH_KNOCKBACK: f32 = 260.0;
pub const EMERGE_PUSH_EDGE: f32 = 0.55;
pub const EMERGE_PUSH_STUN: f32 = 0.25;
/// 솟구칠 때(맞든 안 맞든) 흔들림. 땅이 터지는 느낌(예전 0.15).
pub const EMERGE_BURST_SHAKE: f32 = 0.25;

/// 이웃 NPC(포포)가 걷는 속도.
pub const NPC_SPEED: f32 = 70.0;
/// 적의 한 걸음(px) = 몸 반지름 × 이것(0241). 걷기 칸은 걸어온 길로 넘긴다 — 콩이(반지름 9, 30px/s)는 초당 약 7.4칸,
/// 보리(11, 34px/s)는 약 6.9칸(네 칸 걷기는 한 걸음에 두 칸). 작은 쥐(5~6)는 예전 시계 박자(초당 8걸음)와 비슷하다.
pub const WALK_STEP_PER_RADIUS: f32 = 0.9;

// ---- 적 ----------------------------------------------------------
// 종류별 체력·속도·예고 시간 등은 src/species.rs 표(docs/decisions/0021). 여기는 모든 종에 같은 것.
/// 뛰기형(청설모): 체공 높이(그리기 px), 내려앉기 직전 피해가 있는 시간.
pub const LEAP_HEIGHT: f32 = 14.0;
pub const LEAP_LAND_WINDOW: f32 = 0.06;
/// 던지는 도토리.
pub const PROJECTILE_RADIUS: f32 = 3.0;
pub const PROJECTILE_DAMAGE: i32 = 1;

// ---- 획득 ------------------------------------------------------------
/// 바닥 무기에 이만큼 다가가면 줍는다. 자석 거리(`LOOT_MAGNET_RADIUS`) 안이면 먼저 끌려온다(0207).
pub const PICKUP_RADIUS: f32 = 10.0;

// ---- 떨어지는 것: 반딧불(화폐)·산딸기(회복) (src/loot.rs, docs/decisions/0016) -------------
/// 튀어나오는 수평 속도(최대)와 위로 튀는 속도, 가짜 중력.
pub const LOOT_POP_SPEED: f32 = 70.0;
pub const LOOT_POP_UP: f32 = 90.0;
pub const LOOT_GRAVITY: f32 = 420.0;
/// 바닥에서 미끄러짐이 멎는 정도(초당).
pub const LOOT_FRICTION: f32 = 5.0;
/// 나온 뒤 이 시간 동안은 줍지 않는다(튀어나오는 걸 보게).
pub const LOOT_PICKUP_DELAY: f32 = 0.35;
/// 이 거리 안이면 줍는다.
pub const LOOT_COLLECT_RADIUS: f32 = 8.0;
/// 자석: 떨어진 것은 이 거리 안이면 끌려온다(넉넉하게 — "스쳤는데 못 주웠다"가 없게).
/// 반딧불·씨앗만 끌던 것을 산딸기·지렁이·뿌리 심장까지(사장 2026-10-28 "아이템 습득 반경이 좁다", 0207).
/// 가방이 차서 못 담는 것은 끌지 않는다(`can_take`).
pub const LOOT_MAGNET_RADIUS: f32 = 44.0;
pub const LOOT_MAGNET_ACCEL: f32 = 900.0;
pub const LOOT_MAGNET_MAX_SPEED: f32 = 230.0;
/// 산딸기가 떨어질 확률 = 기본 + 깎인 **비율** × 이것. 체력이 가득이면 0.
/// 정할 때의 기본 체력(5칸, 지금 `PLAYER_HP`는 3 — 0253)에서 한 칸에 5%(사장 2026-10-29, 예전 칸마다 8%). 칸 수가 아니라 비율이라
/// 최대 체력이 커도(뿌리 심장·장신구) 같은 비율만큼 깎였으면 같은 확률이다(0252, 사장 "최대 체력이 높을수록 더 잘 나오면 부당").
pub const BERRY_BASE_CHANCE: f32 = 0.03; // 0254: 6% → 3%(사장 "확률은 아직도 꽤나 높아")
pub const BERRY_CHANCE_MISSING_ALL: f32 = 0.05 * PLAYER_HP as f32; // 시작 체력 3이면 다 깎여도 +15%
/// 체력이 깎인 채로 이만큼 처치해도 안 나왔으면 다음엔 반드시(불운 보정). 0254: 6 → 10 — 한 칸 깎였을 때 평균 처치 ≈5 → ≈8번에 하나.
pub const BERRY_PITY_KILLS: u32 = 10;
/// 산딸기 하나가 채우는 체력.
pub const BERRY_HEAL: i32 = 1;
/// 쥬시 지렁이: 처치마다 이 확률로 떨어진다(체력과 무관, 드묾). 0252: 3.5% → 1%(한 런 ≈7 → ≈2), 대신 둥지 칸 끝에서 확정.
/// 부술 것(`BREAK_WORM`)·둥지까지 한 런 ≈4.8마리(0329 `economy_probe` — 설문에서 그대로 둠).
pub const WORM_CHANCE: f32 = 0.01;
/// 부술 수 있는 것(0175): 타격 판정 반지름, 깨졌을 때 나오는 것의 확률(순서대로 씨앗·산딸기·반딧불·지렁이, 나머지는 빈손).
/// 산딸기 12% → 5%(사장 설문 2026-12-04, 0329): 굴이 넓어져 부술 것이 한 런 ≈107개 — 체력과 상관없이 런당 ≈13개가 나와
/// 가방이 늘 찼다. 이제 ≈5개(곁방 보상 ≈3을 더해 처치 말고 ≈8). 몰렸을 때의 회복은 처치 드롭(깎인 비율 + 불운 보정)이 맡는다.
pub const BREAK_R: f32 = 8.0;
pub const BREAK_SEED: f32 = 0.18;
pub const BREAK_BERRY: f32 = 0.05;
pub const BREAK_GLOWBUG: f32 = 0.06;
pub const BREAK_WORM: f32 = 0.015;

// ---- 가방(퀵 아이템, src/items.rs, docs/decisions/0017) ----------------------------------
/// 들고 다닐 수 있는 수. 가득이면 바닥에 남는다.
pub const BERRY_MAX: u8 = 5;
/// 쥬시 지렁이 = 목숨. 들고 있다가 쓰러지면 저절로 먹고 일어난다. 최대 목숨 = 1 + 이것.
pub const WORM_MAX: u8 = 2;
/// 먹는 데 걸리는 시간(docs/decisions/0038). 이 동안 걸음이 느려지고 공격은 못 한다. 다 먹어야 회복된다.
/// 맞으면 끊기고 먹지 않은 것으로(아이템은 그대로). 굴파기로는 끊을 수 있다(먹지 않음).
pub const BERRY_EAT_TIME: f32 = 0.35;
pub const WORM_EAT_TIME: f32 = 0.6;
pub const EAT_MOVE_FACTOR: f32 = 0.5;
/// 먹기 시작부터 다음 먹기까지(끊겨도, 지렁이로 일어나도 같다). 같은 행동이 바로 다시 나가지 않게.
pub const ITEM_COOLDOWN: f32 = 1.5;
/// 쓰러졌다 일어날 때 체력(최대의 비율, 올림)과 무적 시간.
pub const REVIVE_HP_FRAC: f32 = 0.6;
/// 쓰러졌다가 지렁이로 일어나기 전에 누워 있는 시간(0243): 쓰러진 걸 보이고, 지렁이가 입으로 들어가는 짬.
/// 이 동안은 안 맞는다. 쓰러지는 순간 멈춤은 `REVIVE_HITSTOP`.
pub const REVIVE_DOWN_TIME: f32 = 0.9;
pub const REVIVE_HITSTOP: f32 = 0.2;
pub const REVIVE_INVULN: f32 = 2.0;
/// 일어날 때 주변을 밀어내는 충격.
pub const REVIVE_PUSH_RADIUS: f32 = 40.0;
pub const REVIVE_PUSH_KNOCKBACK: f32 = 260.0;
/// 상점 화폐 씨앗: 보물 상자 한 줌(최소, 최대), 보스.
pub const CHEST_SEEDS: (u32, u32) = (2, 3);
/// 상자에서 물건이 나올 확률(0251, 사장 "반딧불 90%, 10%가 무기 또는 장신구" → 설문 2026-12-04 20%, 0329): 길 무기가 아직
/// 없으면 그것, 있으면 장신구. 나머지는 반딧불 한 줌 `CHEST_GLOWBUGS`. 한 런 상자 ≈ 3.0개 → 물건 기회는 실타래·버티기 방을 더해 ≈1.4번.
pub const CHEST_GEAR: f32 = 0.2;
/// 쉼터 가게의 길 무기 값(씨앗).
pub const PRICE_WEAPON: u32 = 18;
pub const BOSS_SEEDS: u32 = 4;
/// 끝방 출구는 마지막으로 쓰러진 자리·플레이어에서 이만큼(px) 넘게 떨어진 칸에 생긴다(0060). 보상을 줍기 전에 빠지지 않게.
pub const EXIT_MIN_DIST: f32 = 80.0;
/// 잠긴 문(물든 뿌리 + 보라 실, 0094)이 자라 막는 시간 / 풀려 걷히는 시간.
pub const DOOR_CLOSE_TIME: f32 = 0.35;
pub const DOOR_OPEN_TIME: f32 = 0.5;
/// 해 그림자(0102): 밝은 곳에서 서 있는 것의 h px 높이는 바닥 위 (X·h, Y·h)로 눕는다(오른쪽 아래 = 해가 왼쪽 위 뒤).
pub const SUN_SHADOW_X: f32 = 0.45;
pub const SUN_SHADOW_Y: f32 = 0.35;
/// 해 그림자 진하기(겹쳐도 같다).
pub const SUN_SHADOW_ALPHA: f32 = 0.28;
/// 모닥불 그림자(0103): 불 밑동에서 이 거리(px)까지 그림자가 진다(어두운 곳은 바깥으로 옅게, 밝은 곳은 해 방향으로 돌아간다).
pub const FIRE_SHADOW_REACH: f32 = 150.0;
/// 불 곁 그림자 길이(높이 1px당): 바로 곁 MIN, 닿는 끝에서 MIN + GROW. 멀수록 길다.
pub const FIRE_SHADOW_MIN: f32 = 0.5;
pub const FIRE_SHADOW_GROW: f32 = 1.1;
/// 불이 아래(앞)에 있어 그림자가 뒤(위)로 눕을 때 더 늘이는 비율(바로 위로 눕으면 1 + 이 값 배, 0104).
pub const FIRE_SHADOW_BACK: f32 = 0.8;
/// 모닥불 돌무더기의 그림자: 돌 그림을 이만큼 키운 모양(0105, 가로는 불 한가운데·세로는 뒤 끝이 축). 돌마다 바깥쪽으로 진다.
pub const FIRE_PIT_SPREAD: f32 = 0.28;
/// 옆으로 눕는 그림자의 두께(높이 1px당 뒤로). 없으면 발 줄 한 줄로 납작해진다.
pub const FIRE_SHADOW_THICK: f32 = 0.3;
/// 지도에 구운 장식의 그림자 길이 비율(0103): 3/4 시점에서 바닥에 깔린 것은 그림 높이만큼 서 있지 않다.
pub const DECOR_LIFT_FLOWER: f32 = 0.3;
pub const DECOR_LIFT_PEBBLE: f32 = 0.45;
pub const DECOR_LIFT_TUFT: f32 = 0.6;
/// 어두운 곳(쉼터) 모닥불 그림자 진하기. 어둠 지도가 위에 덮이므로 해보다 진하게.
pub const FIRE_SHADOW_ALPHA: f32 = 0.42;
/// 어두운 곳 모닥불 그림자가 옅어지는 구간(닿는 거리 FIRE_SHADOW_REACH의 비율, 그림자 자리마다): 시작 · 다 사라짐.
/// 0.55 · 1.0이었을 때 불에서 128px 떨어진 쉼터의 보리는 그림자가 발부터 거의 안 보였다(사장 "덩치도 큰 녀석이 그림자가 없다").
/// 닿는 끝 너머까지 조금 남겨, 빛 가장자리에 선 이웃도 발치는 진하고 끝으로 옅어지게.
pub const FIRE_SHADOW_FADE: (f32, f32) = (0.7, 1.15);
/// 굴의 카메라가 문이 난 쪽으로 방 밖을 넘겨다보는 거리(px, 0313). 가로 벽은 두 칸(32px)·세로 벽은 세 칸(48px)이라, 벽을 넘어
/// 다음 방의 바닥이 두 칸쯤 보이는 값. 싸우는 동안(문이 잠긴 동안)은 0 — 방에 꼭 묶인다.
pub const PEEK_X: f32 = 64.0;
pub const PEEK_Y: f32 = 80.0;
/// 굴의 빛 그림자(사장 2026-12-02 "광원과 여러 광원이 있을 때의 그림자"): 야광버섯·문가 버섯·저장 지점·출구·플레이어가 든 빛이
/// 곁의 것들에 모양 그림자를 드리운다(센 빛 둘까지). 닿는 거리 = 빛 반지름 × `REACH`, 진하기 = 남은 세기 × `GAIN`(`MAX`까지).
pub const LAMP_SHADOW_REACH: f32 = 1.15;
pub const LAMP_SHADOW_GAIN: f32 = 1.5;
pub const LAMP_SHADOW_MAX: f32 = 0.40;
/// 해가 드는 지대일수록 놓인 빛의 그림자는 옅다(사장 2026-12-02 설문 "태양이 가장 강하니 나머지 그림자는 옅은 식이어야"): 진하기 ×
/// (1 − `Biome::sunlit` × `LAMP_DIM`). 그런 곳에서는 놓인 빛이 하늘빛 그림자를 메우는 힘도 (1 − sunlit × `FILL_DIM`)배로 준다 —
/// 뿌리 지대(0.6)에서는 버섯 바로 곁에서도 하늘빛 그림자(0.22 위)가 버섯 그림자(0.18 아래)보다 진하다.
pub const SUNLIT_LAMP_DIM: f32 = 0.9;
pub const SUNLIT_FILL_DIM: f32 = 1.5;
/// 그림자들이 겹친 자리의 진하기 한도(설문 "그림자가 너무 진한 경우도 있음"): 빛 둘 + 하늘빛이 한 자리에 겹쳐도 이보다 어둡지 않다.
pub const LAMP_SHADE_CAP: f32 = 0.5;
/// 굴의 하늘빛 그림자(진하기는 `Biome::sky_shadow`): 길이는 해 그림자의 이 배(해와 같게), 곁의 빛이 셀수록 옅어진다
/// (진하기 × (1 − 가장 센 빛의 세기 × `SKY_SHADOW_FILL`) — 센 빛 곁에서는 그 빛의 그림자가 맡는다).
pub const SKY_SHADOW_LEN: f32 = 1.0;
pub const SKY_SHADOW_FILL: f32 = 1.5;
/// 어둠 속 배우(적·길동무·이웃)의 몸 둘레에서 걷는 어둠: 반지름 = 몸 × 1.3 + 이 값, 세기 = 그 지대 어둠 × 이 몫.
pub const ACTOR_AID_R: f32 = 12.0;
pub const ACTOR_AID: f32 = 0.8;
/// 야광버섯의 빛(0095·0100): 어둠 지도에서 빼는 반지름(px)·세기(0..1). 은은하게 넓게: 여럿이 겹쳐야 바닥이 드러난다.
pub const MUSH_LIGHT_R: f32 = 64.0;
pub const MUSH_LIGHT: f32 = 0.28;
/// 뿌리 심장으로 늘릴 수 있는 최대 체력 상한(기본 PLAYER_HP 위로).
pub const ROOT_HEART_MAX: i32 = 5;
/// 그 가운데 런을 넘어 남는 것(보스가 떨군 것만, 0327 15 — 사장 2026-12-03 설문 "보스가 주는 것만 남기고, 런 밖 최대 +2쯤").
pub const ROOT_HEART_KEEP: i32 = 2;

// ---- 패링(공격 타이밍, docs/decisions/0020) -----------------------------------------
/// 스윙을 시작하고 이 시간 안에 앞쪽에서 공격이 닿으면 튕겨낸다(실제 시간, 공격 속도와 무관).
pub const PARRY_WINDOW: f32 = 0.12;
/// 앞쪽 판정: 공격 방향과 위협 방향의 내적이 이보다 크면.
pub const PARRY_FRONT: f32 = 0.2;
/// 닿기 직전 받아치기(0258): 곧게 돌진해 오는 적이 닿기 이만큼(px) 앞에서도 받아친다 — 창이 닿는 순간보다 앞에 놓인다.
pub const PARRY_REACH: f32 = 16.0;
/// 받아치기는 먼저 닿는 공격 쪽을 본다(0375, Knellroot 0360을 옮김): 공격을 누른 순간 받아칠 수 있는 공격이 받아치기 창
/// (도움·재주 배율을 곱한 것) + 이만큼(초) 안에 닿으면, 휘두르는 쪽을 그 가운데 가장 먼저 닿는 것으로 돌린다.
/// 그 밖이면 돌지 않는다(겨눈 쪽·보던 쪽 그대로). 덤은 닿기 직전 받아치기(`PARRY_REACH`)가 주는 앞섬만큼.
pub const PARRY_AIM_SLACK: f32 = 0.1;
/// 패링 창이 열린 순간부터 다음 창이 열릴 수 있기까지(docs/decisions/0038). 연타로 창을 이어 붙이지 못하게.
/// 성공하면 바로 다시 열 수 있다(여럿을 연달아 튕겨내는 건 보상).
/// 0.45 → 0.3(0189): 박자(0.42초)마다 휘두르면 두 번에 한 번은 창이 안 열렸다. 연타는 박자 스냅이 이미 막는다.
pub const PARRY_COOLDOWN: f32 = 0.3;
/// 받아칠 위협이 이 거리(px) 안에 있으면(돌진 중인 적·다 차 가는 예고·날아오는 탄) 박자 스냅을 건너뛴다(0189).
pub const PARRY_THREAT_R: f32 = 90.0;
/// 예고가 이만큼 찼으면 위협.
pub const PARRY_THREAT_TELE: f32 = 0.6;
pub const PARRY_SP: f32 = 4.0;
pub const PARRY_HITSTOP: f32 = 0.12;
pub const PARRY_SHAKE: f32 = 0.35;
/// 튕겨낸 돌격형: 긴 경직 + 뒤로 밀림.
pub const PARRY_STUN: f32 = 1.1;
pub const PARRY_KNOCKBACK: f32 = 220.0;
/// 되돌린 투사체: 빨라지고 적을 때린다.
pub const PARRY_REFLECT_SPEED: f32 = 1.4;
pub const PARRY_REFLECT_DAMAGE: i32 = 2;

// ---- 모험(필드·던전, src/adventure.rs, docs/decisions/0019) ------------------------------
/// 실뜨기 매듭(src/knots.rs, docs/decisions/0043): 적 체력 배율, 예고 배율, 산딸기 확률 배율, 가게 값 배율, 먹기 대기 배율.
pub const KNOT_ENEMY_HP: f32 = 1.25;
pub const KNOT_WINDUP: f32 = 0.8;
pub const KNOT_BERRY: f32 = 0.6;
pub const KNOT_PRICE: f32 = 1.5;
pub const KNOT_EAT_CD: f32 = 1.6;
/// 실뜨기 6~10(0053): 적 걸음 ×1.15, 길의 주인 체력 ×1.25(1단계에 더해), 패링 창 ×0.75, 굴파기 대기 ×1.25, 지렁이 안 떨어짐.
pub const KNOT_SPEED: f32 = 1.15;
pub const KNOT_BOSS_HP: f32 = 1.25;
pub const KNOT_PARRY: f32 = 0.75;
pub const KNOT_BURROW_CD: f32 = 1.25;
/// 실뜨기의 보상(0247): 단계마다 마을로 보내는 반딧불 +15%(10단계면 ×2.5).
pub const KNOT_GLOW_STEP: f32 = 0.15;
/// 마을 씨앗(docs/decisions/0045): 가장 깊은 곳에 닿으면 남은 씨앗 + 이것, 새 실뜨기 단계 + 이것.
pub const VILLAGE_SEEDS_CLEAR: u32 = 5;
pub const VILLAGE_SEEDS_KNOT: u32 = 10;
/// 한 런 = 필드 + 길 몇 개. 이 번째 길의 주인을 이기면 가장 깊은 곳(엔딩, docs/decisions/0042).
pub const FINAL_STAGE: u32 = 3;
/// 옆 굴(0275): 셋째 길 끝에서 내려가지 않고 옆으로 난 넷째 길. 쉼터·길 번호로는 넷째지만 깊이는 셋째 길 끝과 같다.
/// 어느 길이 무엇인지는 `route::leg` 한 곳에서 읽는다(0275 R38).
pub const SIDE_STAGE: u32 = 4;

/// "주울 수 있다" 표시(판정 9): 발밑 고리가 퍼지는 주기, 머리 위 별이 반짝이는 주기(초).
pub const PICKUP_RING_EVERY: f32 = 1.2;
pub const PICKUP_GLINT_EVERY: f32 = 1.6;
/// 장소를 바꿀 때 어두워지는(그리고 밝아지는) 시간.
pub const FADE_HALF: f32 = 0.3;
/// 내려가는 전환(굴로·다음 쉼터로)의 반: 이 동안 지층 단면이 흐른다(0156). 굽기가 길면 가운데가 더 길어진다.
pub const DESCENT_HALF: f32 = 0.6;
/// 수관 마을의 층 사이를 오르내리는 전환의 반(0384): 이 동안 줄기 속 단면이 흐른다 — 검은 화면보다 어디로 가는지 읽힌다.
pub const CLIMB_HALF: f32 = 0.55;
/// 허공에 발이 닿고 아래 층으로 옮겨지기까지(S5 "벼랑" — 0.6초 뒤 아래의 정해진 자리, 다치지 않는다).
pub const AIR_FALL_SINK: f32 = 0.6;
/// 수관 마을 밑동(C-1, 0384): 닿고 나서 이만큼(초) 뒤에 하미가 내려온다 — 밝아진 둘레를 한 번 볼 틈.
pub const CANOPY_ARRIVE_WAIT: f32 = 1.2;
/// 잊힌 정원(0417): 놓인 씨앗을 줍는 둘레(px) — 무더기 한가운데에 닿으면.
pub const SOW_PICK_R: f32 = 11.0;
/// 생태 조사(0428): 엉킨 풀 포기에서 이만큼 안에 처음 서면 포포가 말을 꺼낸다(한 칸 반 — 지나가다 스치면).
pub const SURVEY_NOTICE_R: f32 = 24.0;
/// 수관 생태 조사(0455): 나이테 방 한가운데에서 이만큼 안에 처음 서면 포포가 말을 꺼낸다(둥근 방의 반지름쯤 — 들어서면).
pub const RINGS_NOTICE_R: f32 = 64.0;
/// 줄에 걸린 씨앗들(0464): 씨앗 곁 이 안에 처음 서면 포포가 말을 꺼낸다(px).
pub const SEEDS_NOTICE_R: f32 = 30.0;
/// 새김을 드러낸 장면(QA 0457): 앞 바닥 자리에서 이만큼 아래로 물러서서 본다 — 판(바닥 9~19px 위)이 머리에 가리지 않게
/// (몸이 가장 큰 콩이의 머리 끝도 판 밑보다 아래).
pub const RINGS_LOOK_BACK: f32 = 26.0;
/// 물가 숲 생태 조사(0449): 물고기 떼가 배를 기다리다 다음 자리로 가는 거리 · 헤엄 빠르기(배 `BOAT_SPEED`의 3/4 —
/// 배가 따라잡아 곁에서 같이 간다) · 포포가 떼를 알아보는 거리 · 숨은 못의 떼 곁에 닿았다고 보는 거리.
pub const FISH_LEAD_R: f32 = 64.0;
pub const FISH_SPEED: f32 = BOAT_SPEED * 0.75;
/// 선착에서 곧장 동쪽으로 몰면 떼와 가장 가까울 때가 꼭 다섯 칸(80px)이다 — 문턱이 그 값이면 자리 1px에 장면이 갈린다.
/// 반 칸 넉넉히 88(0496): 한 칸 넉넉한 96(0495)은 선착에서 떼까지(102px)와 거의 같아 배를 밀자마자("배에서 내리기"
/// 말풍선이 뜬 채) 장면이 시작됐다 — 88이면 동쪽으로만 몰아도 뜨고 25px쯤 저어 나간 뒤다(시험이 둘 다 본다).
/// 재는 곳은 배 한가운데(`World::fish_tick`).
pub const FISH_NOTICE_R: f32 = 88.0;
pub const FISH_FOUND_R: f32 = 40.0;
/// 볕 드는 뜰의 잠든 화단(0418): 이만큼 다가가면 핀다.
pub const YARD_BED_R: f32 = 14.0;
/// 참나무의 덩굴 고리(0418): 맨 아래 고리의 바닥이 밑동에서 이만큼 위, 고리마다 이만큼 더 위.
pub const OAK_RING_LOW: f32 = 3.0;
pub const OAK_RING_STEP: f32 = 4.0;
/// 씨앗 굴(0419): 꼬리표를 줍는 거리 · 씨앗 항아리 줄 앞에 선 거리(줄은 막는 것 — 그 앞 한 칸쯤).
pub const CELLAR_TAG_R: f32 = 12.0;
pub const CELLAR_SHELF_R: f32 = 24.0;
/// 가지 층 광장(`P`)에서 이만큼 안에 서면 다투는 마을(C-2, 0406)이 시작된다 — 줄기에서 나온 자리 `1`(두 칸 곁)도 든다.
pub const PLAZA_NEAR: f32 = 64.0;
/// 꼭대기의 까치 둥지(가지 층에서 올려다보는 것, 0406): 큰 줄기 칸의 윗끝에서 이만큼 위 — 줄기 그림은 지도 위끝 너머까지
/// 솟으니 둥지는 그 줄기 높이에 걸린다(가지 층 지도의 넷째 줄쯤).
pub const NEST_RISE: f32 = 88.0;
/// 엔딩 뒤 마을로 올라오는 전환의 반(0204). 가장 깊은 곳(130m) → 땅 위라 내려가기 한 칸보다 길다.
pub const ASCENT_HALF: f32 = 1.6;
/// 런의 첫 내려가기에서 다 덮인 뒤 깊이가 흐르기 전에 멈추는 시간(초, 0327): 파 들어가 → 우리를 보고 윙크 → 돌아서기까지
/// (Naïl 영상 0~21을 28fps ≈ 0.79초 — 덮는 0.24초 동안 이미 흐른다). 끝나면 돌며 내려간다.
pub const DIG_WINK_HOLD: f32 = 0.6;
/// 땅 위로 튀어나온 뒤 마을의 이야기 한마디까지(0204). 튀어나오는 흙을 말풍선이 가리지 않게.
pub const ASCENT_STORY_DELAY: f32 = 1.0;
/// 지대 이름 카드가 떠 있는 시간(0156).
pub const BIOME_CARD_TIME: f32 = 3.2;
/// 카메라가 목표를 따라가는 빠르기(초당, 지수 감쇠). 던전 방을 넘을 때 이 속도로 미끄러진다.
pub const CAM_FOLLOW: f32 = 9.0;
/// 필드의 자는 적이 깨는 거리.
pub const ENEMY_AGGRO_RADIUS: f32 = 110.0;
/// 던전 전투방에 들어선 뒤 적이 움직이기 시작하기까지.
pub const ROOM_WAKE_DELAY: f32 = 0.7;
/// 방에 나타나기(0257): 땅에서 솟는 데·천장에서 떨어지는 데 걸리는 시간, 떨어지기 시작하는 높이(px).
pub const BURROW_ARRIVE: f32 = 0.9;
pub const DROP_ARRIVE: f32 = 0.75;
pub const DROP_HEIGHT: f32 = 90.0;

// ---- 필살기: 드릴 돌진 (player.rs State::Drill, docs/decisions/0018, 0024) ---------------------
/// SP 게이지 최대. 발톱이 맞으면 1, 마지막 타는 2 찬다(장신구로 배율).
pub const SP_MAX: f32 = 12.0;
pub const SP_PER_HIT: f32 = 1.0;
pub const SP_FINISHER_BONUS: f32 = 1.0;
/// 같은 스윙·같은 던지기가 둘째 적부터 버는 몫(0267). 도토 부채꼴·호두 조각이 한 번에 몇 칸씩 채우던 것을 막는다.
pub const SP_CROWD: f32 = 0.25;
/// 필살기가 적을 맞힐 때마다 되찾는 게이지와, 한 번 쓴 필살기로 되찾는 끝(0267). 꽉 찬 게이지 12의 4분의 1까지.
pub const SPECIAL_SP_PER_HIT: f32 = 0.5;
pub const SPECIAL_SP_CAP: f32 = 3.0;
/// 시동(부아아…): 제자리에서 돌며 힘을 모은다. 이동 없음·무적, 적·투사체는 멈춘다(필살기 정지 연출).
/// 이 동안은 방향을 마음대로 고른다.
pub const DRILL_REV: f32 = 0.3;
/// 돌진(…아앙): 시동 뒤 이 시간. 처음 DRILL_ACCEL 동안 START → SPEED로 붙는다. 거리 ≈ 화면 한 폭(320px).
/// 사장 "필살기 아직도 전진속도가 너무 빠른 것 같아"(0149): 최고 380 → 270, 시간을 늘려 거리는 거의 그대로(약 300px).
pub const DRILL_TIME: f32 = 1.15;
pub const DRILL_SPEED_START: f32 = 170.0;
pub const DRILL_SPEED: f32 = 270.0;
pub const DRILL_ACCEL: f32 = 0.2;
/// 직진성: 초당 이만큼(라디안)만 방향을 틀 수 있다.
pub const DRILL_TURN: f32 = 2.2;
/// 겨누기(0139): 시동 동안 입력 방향 ±이 각도(라디안), 이 거리 안의 적 가운데 방향이 가장 가까운 적 쪽으로 맞춘다.
/// 8방향 입력의 틈(45°)을 덮게 반각 ~34°. 거리는 돌진 거리(~320)보다 짧게: 화면 끝의 적보다 눈앞의 적.
pub const DRILL_ASSIST_CONE: f32 = 0.6;
pub const DRILL_ASSIST_RANGE: f32 = 240.0;
/// 연타 간격과 한 번의 피해. 넉백이 돌진보다 세서 적이 앞으로 튕겨 나갔다가 다시 잡힌다(벽까지 끌고 간다).
pub const DRILL_HIT_EVERY: f32 = 0.06;
pub const DRILL_RADIUS: f32 = 12.0;
pub const DRILL_DAMAGE: i32 = 1;
pub const DRILL_KNOCKBACK: f32 = 430.0;
pub const DRILL_STUN: f32 = 0.25;
pub const DRILL_HITSTOP: f32 = 0.025;
pub const DRILL_HIT_SHAKE: f32 = 0.14;
/// 돌진하는 동안 계속 걸리는 흔들림(틱당 trauma).
pub const DRILL_RIDE_SHAKE: f32 = 0.012;
/// 벽 쿵: 부딪힌 자리 충격파.
pub const DRILL_WALL_RADIUS: f32 = 36.0;
pub const DRILL_WALL_DAMAGE: i32 = 4;
pub const DRILL_WALL_KNOCKBACK: f32 = 260.0;
pub const DRILL_WALL_STUN: f32 = 0.9;
pub const DRILL_WALL_HITSTOP: f32 = 0.2;
pub const DRILL_WALL_SHAKE: f32 = 1.0;
/// 벽 쿵 순간 화면이 하얗게 번쩍(초).
pub const DRILL_WALL_FLASH: f32 = 0.12;
/// 드릴이 끝나거나 벽에 부딪힌 뒤 경직.
pub const DRILL_RECOVER: f32 = 0.22;
pub const DRILL_WALL_RECOVER: f32 = 0.4;
/// 획득 창: 최소 표시 시간(연타로 바로 닫히지 않게), 자동으로 닫히는 시간.
pub const GIFT_MIN: f32 = 0.5;
pub const GIFT_AUTO_CLOSE: f32 = 3.5;

// ---- 독 ------------------------------------------------------------
/// 독은 이 간격마다 체력 1을 깎는다. 경직·넉백은 없다.
pub const POISON_TICK: f32 = 0.8;
/// 독 발톱 1·2타가 거는 독(초), 마지막 타가 거는 독(초).
pub const VENOM_POISON: f32 = 0.9;
pub const VENOM_POISON_FINISHER: f32 = 2.5;
/// 갈라지는 열매(도토의 고유 재주, 0247): 마무리 던지기·큰 도토리가 갈라지는 조각 수.
pub const SIG_SPLIT: u8 = 2;
/// 가시 발 + 원래 덤불을 남기는 무기(가시덩굴 각반): 덤불이 남는 시간 배율(0268).
pub const SIG_THORNS_LONG: f32 = 2.0;

// ---- 공통 전투 ------------------------------------------------------------
/// 넉백 속도 감쇠(1/s). v *= exp(-k·dt).
pub const KNOCKBACK_FRICTION: f32 = 9.0;
/// 피격 플래시(흰색) 시간.
pub const HIT_FLASH: f32 = 0.08;
/// 적끼리 겹치지 않게 밀어내는 힘.
pub const ENEMY_SEPARATION_SPEED: f32 = 40.0;
pub const ENEMY_DIE_SHAKE: f32 = 0.2;

// ---- 화면 흔들림 ------------------------------------------------------------
/// 최대 오프셋 px. 실제 오프셋 = max × trauma².
pub const SHAKE_MAX_OFFSET: f32 = 4.0;
/// trauma 감쇠(1/s).
pub const SHAKE_DECAY: f32 = 2.2;

// ---- 사망 연출 ------------------------------------------------------------
/// 쓰러진 뒤 화면이 어두워지는 시간.
pub const DEATH_FADE: f32 = 0.8;
/// 런이 끝나는 쓰러짐(0225)에서 실뿌리가 화면 가장자리부터 나일까지 자라는 시간(초).
pub const RUN_LOST_GROW: f32 = 1.4;
/// 쓰러진 뒤 입력을 버리는 시간. 연타 중이던 손이 멈출 여유. 이 뒤에 안내가 뜨고 새 눌림만 받는다.
pub const DEATH_INPUT_LOCK: f32 = 1.2;

// ---- 컷씬 ------------------------------------------------------------
/// 레터박스 띠 높이(논리 px)와 내려오는/걷히는 시간.
pub const LETTERBOX_BAR: f32 = 18.0;
pub const LETTERBOX_TIME: f32 = 0.4;
/// 컷씬 중 화면 가장자리 비네트 세기(0..1).
pub const CUTSCENE_VIGNETTE: f32 = 0.75;

// ---- 웨이브 ------------------------------------------------------------
pub const WAVE_RESPAWN_DELAY: f32 = 1.2;
/// 스폰 지점이 플레이어와 이보다 가까우면 피한다.
pub const SPAWN_MIN_DIST: f32 = 70.0;

// ---- 사운드 ------------------------------------------------------------
pub const MASTER_VOLUME: f32 = 0.5;

// ---- 보스(들쥐 대장, docs/decisions/0032) ------------------------------------------
/// 울부짖기 예고 = 예고 시간 × 이 배율.
pub const CHIEF_HOWL_MUL: f32 = 1.6;
/// 부하를 부르는 최대 횟수(한 번에 생쥐 떼 하나 = 셋).
pub const CHIEF_SUMMONS: u32 = 2;
/// 공격이 아닐 때 맞으면 멈칫하는 시간 배율(보통 적의 경직 × 이것). 판정 5(보스가 약하다)로 0.35 → 0.3(0233).
pub const CHIEF_STUN_MUL: f32 = 0.3;
/// 보스 2단계(0233): 체력이 반 아래로 내려가면 한 번 깨어난다 — 예고 × `BOSS_P2_WINDUP`, 쉬는 시간은 `BOSS_P2_REST`배
/// 빨리 지나고, 걸음 × `BOSS_P2_SPEED`, 맞았을 때 멈칫 × `BOSS_P2_STUN`. 깨어나는 순간 히트스톱·흔들림.
pub const BOSS_P2_WINDUP: f32 = 0.85;
pub const BOSS_P2_REST: f32 = 1.4;
pub const BOSS_P2_SPEED: f32 = 1.15;
pub const BOSS_P2_STUN: f32 = 0.6;
pub const BOSS_P2_HITSTOP: f32 = 0.12;
pub const BOSS_P2_TRAUMA: f32 = 0.4;

// ---- 새 잡몹(src/species.rs, docs/decisions/0146) -------------------------------------
/// 뒤쥐: 한 번 예고에 몇 번 무나, 다음 물기 예고는 종 예고 × 이것(짧게 다시 겨눈다).
/// 지름길(0151): 보리가 돌아온 뒤의 런은 굴 입구(D) 이만큼 위(공터 안)에서 시작한다.
pub const FIELD_SHORTCUT_UP: f32 = 64.0;
/// 쉼터의 숨은 자리(0151): 반딧불·씨앗 수.
pub const CAMP_NOOK_BUGS: u32 = 4;
pub const CAMP_NOOK_SEEDS: u32 = 2;
/// 할 수 없는 행동(0149): 눌렀는데 조건 때문에 안 되면 HUD 칸이 이 시간 동안 붉게 떤다.
pub const DENY_TIME: f32 = 0.35;

// 지대 장애물·엘리트(0147).
/// 가시뿌리 덤불 하나(칸 가운데)의 반지름. 뿌리 지대 싸움방에 무리 1~2개.
pub const THORN_R: f32 = 6.5;
/// 흰 실 그물(0165, 흰 실 굴의 장애물): 반지름(판정·그림), 걸린 동안 걷는 속도 배율(Naïl·모모·걷는 적).
pub const WEB_R: f32 = 9.0;
pub const WEB_SLOW: f32 = 0.25;
/// 그물을 벗어난 뒤에도 실이 발에 붙어 느린 시간(0346 — 사장 2026-12-08 "별로 느려지는것 같지 않음": 겹친 몇 틱만 느려 걸어 지나면 몰랐다).
/// 2차 "아직도 빠름" → 0.4배·0.45초에서 0.25배·0.8초로.
pub const WEB_STICK: f32 = 0.8;
/// 알아챔 "!"가 머리 위에 떠 있는 시간(0346 — 열린 싸움의 적이 처음 쫓기 시작할 때).
pub const ALERT_TIME: f32 = 0.8;
/// 물살(0275, 물길 굴의 장애물): 걷는 것을 흐르는 쪽으로 미는 빠르기(px/s — 걷기 90보다 느려 거슬러 갈 수 있다),
/// 물줄기 하나의 칸 수(최소~최대). 몸 가운데가 칸 안일 때만 밀린다(발만 걸치면 안 밀린다).
pub const STREAM_PUSH: f32 = 46.0;
pub const STREAM_RUN_MIN: usize = 6;
pub const STREAM_RUN_MAX: usize = 18;
/// 돌진하다 덤불에 박은 적: 피해·멈칫.
pub const THORN_ENEMY_DAMAGE: i32 = 1;
pub const THORN_STUN: f32 = 0.9;
/// 걷거나 서 있다 덤불에 찔린 적(0258): 다시 찔리기까지(초)·짧은 멈칫. 덤불 밖으로 조금 밀린다.
pub const THORN_ENEMY_PERIOD: f32 = 0.8;
pub const THORN_STAND_STUN: f32 = 0.25;
/// 심층 싸움방의 무너지는 천장: 다음 돌까지(초, 사이에서 고른다), 떨어지기까지 예고, 맞는 반지름.
pub const ROCK_EVERY: (f32, f32) = (2.6, 4.2);
pub const ROCK_FALL: f32 = 1.0;
pub const ROCK_R: f32 = 11.0;
/// 돌이 떨어지는 자리: 플레이어(또는 적) 둘레 이만큼 안.
pub const ROCK_SPREAD: f32 = 26.0;
/// 돌 자리를 뽑아 보는 번 수(걸어 닿는 칸이 나올 때까지, 사장 2026-12-04).
pub const ROCK_TRIES: usize = 12;
pub const ROCK_ENEMY_DAMAGE: i32 = 2;
/// 엘리트(실타래 칸의 끝방, 0147): 체력 배수, 예고 배수, 넉백 배수, 함께 나오는 졸개 수.
pub const ELITE_HP: f32 = 3.0;
pub const ELITE_WINDUP: f32 = 0.8;
pub const ELITE_KNOCK: f32 = 0.5;
pub const ELITE_ESCORTS: usize = 2;
/// 넓은 굴(0244): 넓은 방을 만들 기회마다 실제로 만들 확률, 싸움방 지형의 누적 확률(굴 그대로·뿌리 기둥·골짜기, 나머지 돌밭).
pub const HALL_CHANCE: f32 = 0.8;
/// 큰 방·ㄱ자 방(0320): 넓은 방을 곁의 빈 칸으로 키울 확률 — 나란한 두 칸이 다 비어 있으면 2×2로, 아니면(또는 안 뽑히면) 한 칸이
/// 비어 있을 때 ㄱ자로. 나머지는 둘짜리 그대로. 길의 굴에서 둘짜리 : ㄱ자 : 2×2가 대략 4 : 4 : 2.
pub const HALL_SQUARE: f32 = 0.7;
pub const HALL_BEND: f32 = 0.7;
pub const LAYOUT_ODDS: [f32; 3] = [0.3, 0.55, 0.78];
/// 잠기지 않는 싸움(0321): 굴마다 열린 싸움방 자리 하나가 실제로 나올 확률(다 잡기 싸움방이 없으면 안 나온다).
pub const OPEN_ROOM_CHANCE: f32 = 0.7;
/// 문을 넘어 쫓기(0321): 거리 지도를 따라 앞으로 몇 칸까지 보고 곧게 갈 수 있는 가장 먼 칸을 겨누나.
pub const CHASE_AHEAD: usize = 8;
/// 2장 T2: 적이 턱에서 뛰어내리는 길의 걸음 값(바닥 한 칸 = 1).
pub const CHASE_LEDGE_COST: u8 = 2;
/// 걷는 적의 거리 지도(0327): 칸에 들어설 때의 걸음 값(바닥 1). 가시덤불은 돌아가는 길이 이 칸 수보다 짧으면 돌아간다 —
/// 덤불은 찌르고 멈춰 세우니(`THORN_STUN`) 크게. 물살은 밀려나고, 실 그물은 느려지니 조금.
pub const CHASE_THORN_COST: u8 = 8;
pub const CHASE_STREAM_COST: u8 = 2;
pub const CHASE_WEB_COST: u8 = 2;
/// 손으로 짠 방 틀(0257, `dungeon::TEMPLATES`)이 나올 확률(나머지는 위 지형).
pub const TEMPLATE_CHANCE: f32 = 0.35;
/// 문 자리 흩기(0317): 이음 가운데 이만큼은 넓게 튼다(위·아래 4~6칸, 옆 3~4칸). 나머지는 두 칸 문을 변 어디에나.
pub const GATE_WIDE_CHANCE: f32 = 0.3;
/// 통로 방(0318): 문에서 문까지 걷는 길이(칸)의 폭 — 굽이를 이 길이에 맞춰 고른다. 방 가로가 20칸이다.
pub const PASSAGE_WALK: (usize, usize) = (24, 30);
/// 통로 방의 쉼 자리에 떠 있는 반딧불 수. 굴마다 통로가 하나라 런 하나에 열 마리쯤(런 수입의 4%쯤, `economy_probe`).
pub const PASSAGE_GLOWBUGS: usize = 1;
/// 방 짜임(0257): 굴리는 싸움방의 누적 확률 — 다 잡기 · 물결 · 매복, 나머지는 버티기.
pub const ENCOUNTER_ODDS: [f32; 3] = [0.4, 0.65, 0.85];
/// 다 잡기·물결 방의 처음 무리가 나타나는 방법의 누적 확률(그 자리에서 깨기 · 땅에서 솟기, 나머지는 천장에서). 들판은 덜 떨어진다.
pub const ENTRY_ODDS: [f32; 2] = [0.25, 0.75];
pub const ENTRY_ODDS_MEADOW: [f32; 2] = [0.4, 0.85];
/// 물결: 남은 적이 이만큼 아래로 줄면 다음 무리.
pub const WAVE_NEXT_AT: usize = 1;
/// 버티기: 버티는 시간(초), 한 번에 살아 있는 수, 처음 무리 밖에 더 솟을 수(+ 깊이), 솟는 사이(초).
pub const HOLD_TIME: f32 = 15.0;
pub const HOLD_ALIVE: usize = 3;
pub const HOLD_EXTRA: usize = 4;
pub const HOLD_SPAWN_EVERY: f32 = 1.2;
/// 매복: 방 가운데에서 이만큼(px) 안에 오면 잠기고 떨어진다. 떨어지는 자리는 적 자리를 가운데 쪽으로 이만큼 당긴 곳.
pub const AMBUSH_TRIGGER: f32 = 56.0;
pub const AMBUSH_PULL: f32 = 0.55;
/// 곁방 보상(0257): 다 잡기·매복 방에 붙을 확률(물결·버티기는 늘), 버티기 방이 물건(길 무기·장신구)일 확률,
/// 씨앗·반딧불의 누적 확률(나머지 산딸기), 씨앗·반딧불 수. 한 런 곁방 보상 ≈ 15개 — 씨앗 +12·반딧불 +15쯤(경제 0148을 크게 안 흔든다).
pub const BOUNTY_CHANCE: f32 = 0.5;
pub const BOUNTY_GIFT: f32 = 0.3;
pub const BOUNTY_ODDS: [f32; 2] = [0.4, 0.75];
pub const BOUNTY_SEEDS: u32 = 2;
pub const BOUNTY_GLOWBUGS: u32 = 3;
/// 굴이 넓어져(방이 약 1.6배) 싸움이 늘었으니, 쓰러진 적이 떨어뜨리는 반딧불 한 마리·씨앗이 실제로 나올 확률(0244, 경제 0148을 지킨다).
pub const KILL_LOOT_KEEP: f32 = 0.65;
/// 들판 빈 풀밭 칸에 작은 들꽃(CC0 SpiderDave, 0306)을 굽는 확률. 팩 꽃 무리가 없는 칸만.
pub const WILD_PLANT_CHANCE: f32 = 0.07;
/// 상자에서 물건 대신 나오는 반딧불 한 줌(0250 → 0251). 한 런 ≈ +14마리(상자 ≈ 3.0개 × 80%, 런 반딧불 ≈ 299의 5% — 0329 `economy_probe`).
pub const CHEST_GLOWBUGS: u32 = 6;

pub const SHREW_BITES: u32 = 2;
pub const SHREW_REAIM: f32 = 0.4;
/// 두꺼비: 혀가 닿는 거리·두께(플레이어 반지름에 더함)·내민 채 머무는 시간·맞으면 끌려가는 속도.
pub const TOAD_TONGUE_REACH: f32 = 70.0;
/// 가재 꼬리 튀기(0275 P4): 처음 빠르기(px/s, 끝으로 갈수록 30%까지 준다)·길이·다시 튀기까지·끝난 뒤 쉼·벽에 박힌 어질어질.
/// 0.28초 × 평균 약 0.65 × 300 ≈ 55px — 방 가운데서는 거리만 벌리고, 벽 앞 세 칸 안이면 박힌다.
pub const CRAY_FLIP_SPEED: f32 = 300.0;
pub const CRAY_FLIP_TIME: f32 = 0.28;
pub const CRAY_FLIP_CD: f32 = 1.4;
pub const CRAY_FLIP_REST: f32 = 0.35;
pub const CRAY_WALL_STUN: f32 = 1.5;
/// 소금쟁이(0275 P4): 물 칸 위 걸음 배율, 물결 고리(다 퍼진 반지름·퍼지는 시간·밀기, 땅에서 두드리면 반지름 배율).
/// 토끼풀 충격파(44px, 0.35초)보다 넓고 느리다 — 고리가 오는 게 보여 회피·땅속·깡충으로 넘는다.
pub const STRIDER_WATER_MUL: f32 = 4.0;
pub const RIPPLE_R: f32 = 56.0;
pub const RIPPLE_TIME: f32 = 0.9;
pub const RIPPLE_KNOCK: f32 = 110.0;
pub const RIPPLE_LAND_MUL: f32 = 0.6;
/// 무무(0275 P5): 물줄기(겨누는 거리·물방울 수·물방울 사이·2단계 세 갈래의 벌어짐), 미끄러져 돌진(2단계 둘째 겨눔 덜기),
/// 꼬리 내리치기(가까이 와야·예고·물결 반지름·퍼지는 시간·밀기·두 겹 사이). 그림 임시 배율(두꺼비 줄).
pub const MUMU_JET_RANGE: f32 = 170.0;
pub const MUMU_JET_BEADS: usize = 4;
pub const MUMU_JET_GAP: f32 = 9.0;
pub const MUMU_JET_SPREAD: f32 = 0.32;
pub const MUMU_SLIDE_REAIM: f32 = 0.45;
pub const MUMU_SLAM_NEAR: f32 = 64.0;
pub const MUMU_SLAM_WINDUP: f32 = 0.9;
pub const MUMU_WAVE_R: f32 = 72.0;
pub const MUMU_WAVE_TIME: f32 = 0.85;
pub const MUMU_WAVE_KNOCK: f32 = 170.0;
pub const MUMU_WAVE_GAP: f32 = 0.4;
pub const TOAD_TONGUE_WIDTH: f32 = 4.0;
pub const TOAD_LASH_TIME: f32 = 0.22;
/// 혀가 다 뻗기까지(0253, 사장 "두꺼비 혀가 보이지도 않고 맞음"): 이 동안 혀끝이 자라며, 맞는 판정도 지금 뻗은 길이까지.
/// 그 뒤 `TOAD_LASH_TIME` 동안 말려 들어간다.
pub const TOAD_EXTEND_TIME: f32 = 0.22; // 0254: 0.12 → 0.22(사장 "아직도 거의 즉시, 패링 불가능할 정도")
pub const TOAD_PULL: f32 = 260.0;
/// 박쥐: 나는 높이(그리기용 px). 날고 있어 솟구치기가 닿지 않는다.
pub const BAT_HEIGHT: f32 = 9.0;
/// 실버섯: 포자 구름 반지름·남는 시간·터뜨리는 몸짓·구름이 다 퍼지기 전 비킬 틈(이 동안은 다치지 않는다).
pub const SPORE_CLOUD_R: f32 = 22.0;
pub const SPORE_CLOUD_TIME: f32 = 2.6;
pub const SPORE_PUFF_TIME: f32 = 0.3;
pub const SPORE_CLOUD_GRACE: f32 = 0.3;
/// 포자버섯이 쓰러지며 뿜는 구름은 이만큼(초) 뒤에(0254, 사장 "죽자마자 바로 독가스"): 그동안 그 자리에 둘레 공격 예고(X 원).
pub const SPORE_DEATH_DELAY: f32 = 0.8;
/// 적이 예고 동안 겨눈 쪽을 돌리는 빠르기(0254, 사장 "조준이 한순간에 변경되어 예측 못 하는 경로로"): 예고가 시작되면
/// 0에서 `ENEMY_TURN_ACCEL`(rad/s²)로 빨라져 `ENEMY_TURN_MAX`(rad/s, ≈140°/s)까지. 0.45초 예고 동안 ≈35°만 돈다.
pub const ENEMY_TURN_ACCEL: f32 = 6.0;
pub const ENEMY_TURN_MAX: f32 = 2.4;

// ---- 큰 나무의 재주(src/talents.rs, docs/decisions/0047) -------------------------------
/// 굴파기 A 깊은 굴: 땅속 시간·솟구침 반지름·대기 배율. B 얕은 굴.
pub const TAL_DEEP_TIME: f32 = 0.6;
pub const TAL_DEEP_RADIUS: f32 = 30.0;
pub const TAL_DEEP_CD: f32 = 1.4;
pub const TAL_SHALLOW_TIME: f32 = 0.2;
pub const TAL_SHALLOW_RADIUS: f32 = 16.0;
pub const TAL_SHALLOW_CD: f32 = 0.55;
/// 패링 A 되받아치기: 튕겨낸 돌격에 주는 피해(게이지는 0). B 빛 모으기: 패링 한 번에 차는 게이지.
pub const TAL_PARRY_COUNTER: i32 = 2;
pub const TAL_PARRY_SP: f32 = 8.0;
/// 드릴 A 긴 드릴: 돌진 시간 배율·게이지 배율. B 짧은 드릴.
pub const TAL_LONG_DRILL: f32 = 1.5;
pub const TAL_LONG_DRILL_SP: f32 = 0.75;
pub const TAL_SHORT_DRILL: f32 = 0.55;
pub const TAL_SHORT_DRILL_SP: f32 = 1.6;
/// 먹기 A 꼭꼭 씹기: 먹는 시간 배율·산딸기 회복. B 한입에: 먹는 시간 배율.
pub const TAL_CHEW_TIME: f32 = 2.0;
pub const TAL_CHEW_HEAL: i32 = 2;
pub const TAL_GULP_TIME: f32 = 0.4;
/// 모모(0142) 자리 1 A 멀리뛰기: 깡충 거리·대기 배율. B 발 구르기: 깡충 착지 밟기 피해·반지름·대기 배율.
pub const TAL_LEAP_DIST: f32 = 80.0;
pub const TAL_LEAP_CD: f32 = 1.3;
pub const TAL_STAMP_DAMAGE: i32 = 1;
pub const TAL_STAMP_RADIUS: f32 = 18.0;
pub const TAL_STAMP_CD: f32 = 1.25;
/// 모모 자리 3 A 네 번 뛰기: 이어 뛰기 수·기 게이지 배율. B 높이 뛰기: 뛰기 수·밟기 반지름·경직.
pub const TAL_FOUR_HOPS: u32 = 4;
pub const TAL_FOUR_HOPS_SP: f32 = 0.75;
pub const TAL_HIGH_HOPS: u32 = 2;
pub const TAL_HIGH_RADIUS: f32 = 40.0;
pub const TAL_HIGH_STUN: f32 = 0.9;

// ---- 모모(첫 길의 보스, 세 번, docs/decisions/0046) -----------------------------------
/// 뒷발 차기(짧은 돌진) 시간. 높이 뛰기 체공은 종 표의 dash_time.
pub const MOMO_KICK_TIME: f32 = 0.2;
/// 굴로 숨기: 흙 둔덕이 플레이어를 따라오는 시간과 속도(플레이어 걸음보다 느리다). 멈춘 뒤 예고 시간만큼 떨다가 튀어나온다.
pub const MOMO_DIG_TRACK: f32 = 1.1;
pub const MOMO_DIG_SPEED: f32 = 64.0;
/// 튀어나오는 동작 시간과 그 첫머리의 둘레 피해 시간.
pub const MOMO_POP_TIME: f32 = 0.35;
pub const MOMO_POP_WINDOW: f32 = 0.1;
/// 세 번째 싸움: 높이 뛰기를 이어서 몇 번. 이어 뛰는 웅크림은 예고의 이 비율에서 시작한다(짧다).
pub const MOMO_HOP_CHAIN: u32 = 3;
pub const MOMO_CHAIN_SKIP: f32 = 0.45;
/// 몇 번 이기면 돌아오나(0037 3-A).
pub const MOMO_FIGHTS: u32 = 3;

// ---- 도토(둘째 길의 보스, docs/decisions/0052) -----------------------------------------
/// 부채꼴 던지기: 도토리 수와 이웃 사이 각(라디안). 체력이 반 아래면 둘 더.
pub const DOTO_FAN: usize = 3;
pub const DOTO_FAN_HURT: usize = 5;
pub const DOTO_FAN_SPREAD: f32 = 0.32;
/// 도토리 묻기: 땅을 파는 예고(종 예고 × 이 배율), 묻는 수(하나는 플레이어 발밑, 나머지는 둘레), 둘레 거리.
pub const DOTO_BURY_MUL: f32 = 1.2;
pub const DOTO_MINES: usize = 3;
pub const DOTO_MINES_HURT: usize = 4;
pub const DOTO_MINE_SPREAD: f32 = 34.0;
/// 묻힌 도토리: 터지기까지(흙이 부풀며 고리가 좁혀 온다), 터지는 둘레. 발톱으로 미리 파내면 안 터진다.
pub const DOTO_MINE_FUSE: f32 = 1.3;
pub const DOTO_MINE_RADIUS: f32 = 14.0;

// ---- 플레이어블 도토(0195) ----
/// 던진 도토리: 속도(px/s), 나는 거리(px), 반지름(px), 3타 부채꼴 간격(라디안). 사거리 약 110px(0191 B1).
pub const ACORN_SPEED: f32 = 280.0;
pub const ACORN_REACH: f32 = 112.0;
pub const ACORN_RADIUS: f32 = 3.0;
pub const ACORN_FAN_SPREAD: f32 = 0.26;
/// 던지는 손앞의 짧은 판정(받아치기·탄 베기, px).
pub const ACORN_HAND: f32 = 13.0;
/// 강타 = 큰 도토리: 속도·거리·크기 배율, 튀는 둘레 반지름(px).
pub const BIG_ACORN_SPEED: f32 = 0.65;
pub const BIG_ACORN_REACH: f32 = 1.15;
pub const BIG_ACORN_SIZE: f32 = 1.8;
pub const BIG_ACORN_SPLASH: f32 = 22.0;

// 모모·도토 무기 셋씩(0246).
/// 꽃잎 발목끈: 박자 창 배율과, 박자에 맞춘 타가 기를 채우는 배율.
pub const PETAL_BEAT_WINDOW: f32 = 1.7;
pub const PETAL_BEAT_SP: f32 = 2.0;
/// 솔방울: 빠르고 멀리(벽에 한 번 튕긴다).
pub const PINE_SPEED: f32 = 330.0;
pub const PINE_REACH: f32 = 150.0;
/// 호두: 느리고 크다. 멈추면 조각 셋(조각은 짧게 날고 피해 1).
pub const WALNUT_SPEED: f32 = 210.0;
pub const WALNUT_REACH: f32 = 100.0;
pub const WALNUT_RADIUS: f32 = 4.5;
pub const SHARD_SPEED: f32 = 230.0;
pub const SHARD_REACH: f32 = 38.0;
pub const SHARD_RADIUS: f32 = 2.0;
/// 해바라기씨(0266, 도토의 가벼운 무기 — 수수가 준다): 작고 빠르고 덜 멀리. 넷째 던지기는 셋.
pub const SEED_SPEED: f32 = 340.0;
pub const SEED_REACH: f32 = 104.0;
pub const SEED_RADIUS: f32 = 2.5;
pub const SHARD_SPREAD: f32 = 0.9;
/// 밤송이 마무리 둘의 사거리(가시를 놓을 자리라 조금 짧게).
pub const CHESTNUT_REACH: f32 = 96.0;
/// 가시 덤불(가시덩굴 각반·밤송이): 이만큼 남아 `THORN_PATCH_PERIOD`마다 둘레의 적을 찌른다.
pub const THORN_PATCH_TIME: f32 = 3.0;
pub const THORN_PATCH_RADIUS: f32 = 10.0;
pub const THORN_PATCH_PERIOD: f32 = 0.5;
pub const THORN_PATCH_DAMAGE: i32 = 1;
/// 한 번에 놓일 수 있는 가시 덤불 수(오래된 것부터 사라진다).
pub const THORN_PATCH_MAX: usize = 6;

// ---- 언덕의 무기 셋(0358, 2장 풀뿌리 굴 첫 완주) ----
/// 잔가지 발톱(Naïl): 가지가 길어 멀리 닿는다 — 근접 타 범위(`CLAW_RANGE` 17)보다 넓고, 대신 한 방이 덜 민다.
pub const TWIG_RANGE: f32 = 22.0;
/// 도꼬마리(도토): 맞은 적에게 이만큼(초) 붙어, 그동안 그 적의 시간이 `BURR_SLOW`배로 간다(주인은 `BURR_SLOW_BOSS`).
/// 다시 맞으면 남은 시간을 새로 채운다(더하지 않는다).
pub const BURR_TIME: f32 = 2.5;
pub const BURR_SLOW: f32 = 0.6;
pub const BURR_SLOW_BOSS: f32 = 0.85;
pub const BURR_SPEED: f32 = 250.0;
pub const BURR_REACH: f32 = 100.0;
pub const BURR_RADIUS: f32 = 3.0;

// ---- 물가 숲 굴의 무기 넷 + 콩이의 언덕 투구(0452) ----
/// 가재 집게(Naïl): 마무리·강타에 맞은 적이 플레이어 몸 앞 `PINCER_STOP`px까지 끌려온다. 끄는 속도는 남은 거리 × 넉백 마찰
/// (`KNOCKBACK_FRICTION` — 마찰로 서는 거리가 곧 남은 거리)이고 `PINCER_PULL_MAX`를 넘지 않는다(약 60px까지).
pub const PINCER_STOP: f32 = 3.0;
pub const PINCER_PULL_MAX: f32 = 540.0;
/// 집게에 끌려온 가재(꼬리 치기로 달아나려던 몸)가 멈칫하는 시간 — 끌려오는 동안(약 0.3초) + 칠 틈(0459).
pub const PINCER_HOLD: f32 = 0.6;
/// 갈대 각반(모모): 길게 닿는 차기 — 여느 뒷발(15.6~20.4)·황새 깃(16.8~21)보다 멀다.
pub const REED_RANGE: f32 = 22.8;
/// 물수제비 돌(도토): 탄이 처음 맞은 적에서 튀어 이만큼 더 적을 치고, 튈 때마다 남은 거리를 `SKIP_REACH_KEEP`배로.
pub const SKIP_PASSES: u8 = 1;
pub const SKIP_REACH_KEEP: f32 = 0.8;
pub const SKIP_SPEED: f32 = 300.0;
pub const SKIP_REACH: f32 = 124.0;
pub const SKIP_RADIUS: f32 = 3.0;
/// 수관 굴의 무기(0458). 말벌 침 발톱(Naïl): 적이 보는 쪽의 반대에서 친 손 타격은 `STING_REAR_MUL`배(하늘소의 뒤 판정
/// `LONGHORN_REAR_COS`와 같은 넓이 — 하늘소에게는 겹치지 않고 한 번만).
pub const STING_REAR_MUL: i32 = 2;
/// 휘는 가지 각반(모모): 차기가 맞으면 맞은 쪽 반대로 튕겨 물러난다 — 이음 타 · 마무리·강타(px/s, 넉백 마찰로 선다).
pub const REBOUND_SPEED: f32 = 130.0;
pub const REBOUND_FINISH: f32 = 210.0;
/// 단풍 씨앗(도토): 느리게 날아 닿는 거리 끝에서 `SAMARA_DRIFT`px/s로 `SAMARA_HOVER`초 떠 있다 — 그동안 닿는 첫 적을 친다.
pub const SAMARA_SPEED: f32 = 200.0;
pub const SAMARA_REACH: f32 = 92.0;
pub const SAMARA_RADIUS: f32 = 3.5;
pub const SAMARA_DRIFT: f32 = 10.0;
pub const SAMARA_HOVER: f32 = 2.4;
/// 하늘소 뿔 투구(콩이): 마무리·강타가 맞은 적을 머리 너머 등 뒤로 넘긴다 — 콩이 몸 뒤 이만큼 떨어진 자리에 내려놓고,
/// 미는 속도는 이만큼 남겨 등 뒤 쪽으로.
pub const HORN_TOSS_GAP: f32 = 2.0;
pub const HORN_TOSS_KEEP: f32 = 0.9;
/// 정원 돌담 굴의 무기(0463). 사마귀 낫 발톱(Naïl): 손 타격이 맞으면 `SCYTHE_ECHO`초 뒤 같은 적을 둘째 날이 한 번 더 벤다
/// (피해 `SCYTHE_ECHO_DAMAGE` — 사마귀의 두 칼 0438, 그 사이 다른 것에 맞으면 둘째 날은 빗나간다).
pub const SCYTHE_ECHO: f32 = 0.2;
pub const SCYTHE_ECHO_DAMAGE: i32 = 1;
/// 끈끈이 덧신(모모): 마무리·강타가 맞힌 적 밑에 적만 느려지는 끈끈이 자국을 남긴다 — 반지름·남는 시간, 안에 있는 동안
/// 적의 시계를 도꼬마리처럼 늦춘다(`burr`를 `GOO_SLOW`초씩 이어 붙인다).
pub const GOO_R: f32 = 12.0;
pub const GOO_TIME: f32 = 4.0;
pub const GOO_SLOW: f32 = 0.25;
pub const GOO_MAX: usize = 3;
/// 진흙 덩이(도토): 포물선으로 던져 날아가는 동안 적을 넘고, 닿는 거리 끝(또는 벽)에서 철퍽 터져 둘레를 친다.
pub const CLOD_SPEED: f32 = 190.0;
pub const CLOD_REACH: f32 = 88.0;
pub const CLOD_RADIUS: f32 = 4.0;
pub const CLOD_SPLASH: f32 = 14.0;
pub const CLOD_SPLASH_BIG: f32 = 20.0;
/// 그림: 포물선의 가장 높은 곳(px).
pub const CLOD_ARC: f32 = 12.0;
/// 도토리 깍정이 투구(콩이): 마무리·강타가 맞으면 깍정이가 울려 둘레(반지름)의 다른 적을 바깥으로 밀고 잠깐 세운다(피해 없음).
pub const RING_R: f32 = 34.0;
pub const RING_KNOCK: f32 = 150.0;
pub const RING_STUN: f32 = 0.45;
/// 뒤로 뛰기(회피): 시간·거리·높이. 서 있으면 겨눈 쪽 반대로, 움직이면 그쪽으로. 공중에서는 안 맞는다.
pub const BACKLEAP_TIME: f32 = 0.32;
pub const BACKLEAP_DIST: f32 = 62.0;
pub const BACKLEAP_HEIGHT: f32 = 12.0;
/// 도토리 묻기(특기): 앞쪽 셋, 거리(px)·부채꼴 간격, 터지기까지(초), 둘레(px), 피해, 넉백, 경직, 묻는 동작 시간.
pub const BURY_COUNT: usize = 3;
pub const BURY_AHEAD: f32 = 34.0;
pub const BURY_SPREAD: f32 = 0.55;
pub const BURY_FUSE: f32 = 1.3;
pub const BURY_RADIUS: f32 = 18.0;
pub const BURY_DAMAGE: i32 = 3;
pub const BURY_KNOCKBACK: f32 = 200.0;
pub const BURY_STUN: f32 = 0.6;
pub const BURY_RECOVER: f32 = 0.22;
/// 도토의 재주(0195). 자리 1: A 떨구고 뛰기(대기 배율, 떨군 도토리의 터지기까지·피해) / B 가벼운 발(거리 배율·대기 배율).
pub const TAL_DROP_CD: f32 = 1.25;
pub const TAL_DROP_FUSE: f32 = 0.8;
pub const TAL_DROP_DAMAGE: i32 = 2;
pub const TAL_LIGHT_DIST: f32 = 0.7;
pub const TAL_LIGHT_CD: f32 = 0.7;
/// 자리 3: A 한가득(묻는 수·게이지 배율) / B 빨리 터지기(터지기까지·둘레).
pub const TAL_HEAP_COUNT: usize = 5;
pub const TAL_HEAP_SP: f32 = 0.8;
pub const TAL_QUICK_FUSE: f32 = 0.6;
pub const TAL_QUICK_RADIUS: f32 = 13.0;
// ---- 콩이(셋째 길의 보스, docs/decisions/0054) -----------------------------------------
/// 구르기: 벽에 몇 번 튕기나(체력이 반 아래면 더). 튕길 때 플레이어 쪽으로 이만큼 꺾는다.
/// 디딤돌 콩이(둑 허리 끝, 0382): 플레이어가 이만큼 가까이 서면 눌린 채 한쪽 눈을 뜬다(그림).
pub const KONGI_STEP_NEAR: f32 = 22.0;
/// 싸움의 빛(0383): 센 타·받아치기 터짐이 잠깐 켜는 놓인 빛 — 반지름·처음 세기(효과 길이 동안 제곱으로 꺼진다).
/// 어둠을 걷고 곁의 몸에 그림자를 드리운다. 모닥불(80·0.95)보다 작고 약하게: 번쩍이 아니라 "둘레가 데워졌다".
pub const IMPACT_LIGHT_R: f32 = 44.0;
pub const IMPACT_LIGHT: f32 = 0.8;
/// 받아치기 터짐의 빛은 센 타의 이만큼(0394).
pub const PARRY_LIGHT_MUL: f32 = 0.5;
/// 물에 비친 모닥불(0383): 불 아래로 비치는 길이(px)와 조각 하나의 세기(더하기, 밤 짙기를 곱한다).
pub const FIRE_REFLECT_REACH: f32 = 56.0;
pub const FIRE_REFLECT: f32 = 0.30;
/// 화면을 휘는 충격 고리(0382, 함께 치기): 다 퍼진 반지름·시간. 미는 폭은 `SHOCK_AMP` 점(정수로 끊는다 — 점 격자를 지킨다),
/// 고리 두께 `SHOCK_WIDTH` — 기울기(폭 × 2.33 ÷ 두께)가 0.6쯤을 넘으면 그림이 찢어져 보인다(KB PoE 노트).
pub const SHOCK_R: f32 = 46.0;
pub const SHOCK_TIME: f32 = 0.32;
pub const SHOCK_AMP: f32 = 2.0;
pub const SHOCK_WIDTH: f32 = 8.0;
pub const KONGI_BOUNCES: u32 = 2;
pub const KONGI_BOUNCES_HURT: u32 = 4;
pub const KONGI_BOUNCE_AIM: f32 = 0.3;
/// 웅크려 버티기 시간. 그동안 발톱은 등딱지에 튕긴다. 치면 바로 굴러 온다(예고의 이 비율에서 시작).
pub const KONGI_GUARD_TIME: f32 = 1.4;
/// 버티기는 발톱이 닿을 만큼 다가온 뒤에(미끼: 치면 튕기고 바로 굴러 온다).
pub const KONGI_GUARD_NEAR: f32 = 40.0;
pub const KONGI_COUNTER_SKIP: f32 = 0.5;
/// 등딱지에 튕긴 Naïl: 밀려나는 세기, 그동안 다시 못 휘두르는 시간.
pub const KONGI_RECOIL: f32 = 170.0;
pub const KONGI_RECOIL_LOCK: f32 = 0.35;
/// 솟구치기(아래 배)·드릴로 등딱지를 열면 이만큼 어질어질.
pub const KONGI_BREAK_STUN: f32 = 1.6;

// ---- 플레이어 콩이(넷째 플레이어블, docs/decisions/0372) --------------------------------------
/// 웅크리기(회피): 톡 누르면 `CURL_TIME`, 쥐고 있으면 `CURL_HOLD_MAX`까지 말린 채 버틴다(그동안 안 맞는다).
/// 말린 채 걷는 빠르기 배율, 더 쥔 시간 1초마다 대기가 늘어나는 값(굴파기 `BURROW_HOLD_CD`와 같은 꼴).
pub const CURL_TIME: f32 = 0.42;
pub const CURL_HOLD_MAX: f32 = 1.2;
pub const CURL_MOVE: f32 = 0.45;
pub const CURL_HOLD_CD: f32 = 0.8;
/// 말린 채 굴러 가기(사장 판정 2026-12-10 "다른 캐릭터와 다르게 조금 빠르게 이동할 수 있는 방법이 없다"): 쥔 채 방향을 넣고
/// `CURL_ROLL_START`가 지나면 공이 되어 걷기의 이만큼 빠르게 구른다 — 모모·도토의 달리기(`RUN_SPEED`, 0209)와 같은 문법.
/// 구르는 동안은 등딱지가 튕기지 않는다(버티기는 제자리에서만).
pub const CURL_ROLL_SPEED: f32 = 1.5;
/// 굴러 가기로 넘어가는 때(0492): 회피를 쥔 채 방향을 넣고 있을 때만 본다. 0.42초(`CURL_TIME`) → 0.2초 — 그동안은
/// 걸음의 `CURL_MOVE`배라 걷는 것보다 뒤처지는데, 0.42초면 굴러서 걷기를 따라잡는 데 누른 지 0.97초가 걸렸다(이제 0.48초 — 시험이 잰 값).
/// 톡 누른 말기(`CURL_TIME`)·제자리에서 쥐고 버티기(`CURL_HOLD_MAX`)는 이 값을 보지 않는다. 굴러 가기 전에 튕겨 내는
/// 시간도 이만큼으로 준다.
pub const CURL_ROLL_START: f32 = 0.2;
/// 굴러 와 펴기(0491): 공으로 `RUN_MIN` 넘게 굴러 가다 떼면 펴는 자리 둘레(`SHOVE_RADIUS`, 재주 펴며 밀기면
/// `TAL_PUSH_RADIUS`)를 친다 — 모모의 멀리뛰기 밟기(`JUMP_STOMP_DAMAGE`)·Naïl의 다 모은 솟구치기와 같은 값.
/// 제자리에서 말았다 펴는 쪽·덜 구르고 떼는 쪽은 피해 없는 밀치기 그대로(0214).
pub const CURL_SLAM_DAMAGE: i32 = 2;
/// 펴고 나서 잠깐 못 휘두르는 시간(말린 몸을 펴는 틈).
pub const CURL_UNCURL: f32 = 0.08;
/// 말린 등딱지에 닿은 공격은 튕긴다(콩이 보스의 버티기를 뒤집은 것, 0054): 친 적이 밀려나고 멈춘다, 게이지가 찬다.
/// 튕긴 적은 멈칫하는 동안 공격 상태가 아니라 다시 튕기지 않는다(따로 쿨다운이 없다).
pub const CURL_BOUNCE_KNOCK: f32 = 200.0;
pub const CURL_BOUNCE_STUN: f32 = 0.6;
pub const CURL_BOUNCE_SP: f32 = 2.0;
/// 튕길 때 화면이 이만큼은 흔들린다(더하지 않고 "적어도").
pub const CURL_BOUNCE_SHAKE: f32 = 0.18;
/// 굴러 박기(특기): 말린 공으로 겨눈 쪽으로 굴러 간다. 벽에 `ROLL_BOUNCES`번 튕기고(되비침), 튕길 때마다 같은 적을 다시 친다.
pub const ROLL_SPEED: f32 = 240.0;
pub const ROLL_TIME: f32 = 1.3;
pub const ROLL_BOUNCES: u32 = 2;
pub const ROLL_TURN: f32 = 1.6;
pub const ROLL_RADIUS: f32 = 13.0;
pub const ROLL_DAMAGE: i32 = 3;
pub const ROLL_KNOCKBACK: f32 = 300.0;
pub const ROLL_STUN: f32 = 0.6;
pub const ROLL_HITSTOP: f32 = 0.07;
pub const ROLL_SHAKE: f32 = 0.4;
pub const ROLL_WALL_SHAKE: f32 = 0.3;
/// 다 구른 뒤 어질어질(짧게 — 보스 콩이의 1.8초와 달리 플레이어 몸은 금방 선다).
pub const ROLL_RECOVER: f32 = 0.3;
/// 콩이 재주(0372): 웅크리기 A 단단한 등딱지 / B 펴며 밀기, 받아치기 A 등딱지 버티기 / B 되받아 굴리기,
/// 굴러 박기 A 오래 구르기 / B 세게 박기, 먹기 A 든든한 배 / B 걸으며 먹기.
pub const TAL_SHELL_HOLD: f32 = 1.5;
pub const TAL_SHELL_STUN: f32 = 1.5;
pub const TAL_SHELL_CD: f32 = 1.3;
pub const TAL_PUSH_HOLD: f32 = 0.6;
pub const TAL_PUSH_CD: f32 = 0.8;
pub const TAL_PUSH_RADIUS: f32 = 26.0;
pub const TAL_PUSH_DAMAGE: i32 = 1;
pub const TAL_GUARD_TIME: f32 = 0.7;
/// 든든한 배가 막은 뒤 잠깐 등딱지(맞은 틱의 다른 공격까지 막는다).
pub const TAL_SHIELD_GUARD: f32 = 0.3;
pub const TAL_LONG_ROLL_BOUNCES: u32 = 4;
pub const TAL_LONG_ROLL_TIME: f32 = 1.8;
pub const TAL_LONG_ROLL_SP: f32 = 0.75;
pub const TAL_HARD_ROLL_BOUNCES: u32 = 1;
pub const TAL_HARD_ROLL_DAMAGE: i32 = 2;
pub const TAL_HARD_ROLL_STUN: f32 = 1.0;
pub const TAL_WALK_EAT_MOVE: f32 = 1.0;
pub const TAL_WALK_EAT_TIME: f32 = 1.2;
/// 콩이 큰 나무 덤(0372): 웅크리기 더 오래·튕긴 적 더 멈춤·벽 한 번 더·튕기면 게이지 더.
pub const TREE_SHELL: f32 = 0.2;
pub const TREE_REBOUND: f32 = 0.2;
pub const TREE_GRIT: f32 = 1.0;
/// 고유 재주 "울리는 머리": 마무리 박치기·강타가 머리 앞에서 땅을 울린다(둘레 피해, 조금 뒤).
pub const SIG_QUAKE_DELAY: f32 = 0.1;
pub const SIG_QUAKE_RADIUS: f32 = 22.0;
pub const SIG_QUAKE_DAMAGE: i32 = 1;

/// 큰 나무 재주·독 발톱 값의 배율(0225). 한 런(길 셋)에 반딧불이 350~450 모여, 처음 값(재주 40~80, 셋 캐릭터 다 해서
/// 940 + 독 발톱 120)으로는 세 런이면 다 깨웠다(사장 "반딧불 수집량이 너무 많다"). 줍는 손맛은 두고 값을 올린다.
pub const TALENT_PRICE_MUL: u32 = 3;

// ---- 쉼터·상점(docs/decisions/0030) ---------------------------------------------------
/// 상점 값(씨앗). 산딸기 · 쥬시 지렁이 · 뿌리 심장(최대 체력 +1, 쉼터마다 하나) · 장신구.
pub const PRICE_BERRY: u32 = 3;
pub const PRICE_WORM: u32 = 10;
pub const PRICE_HEART: u32 = 14;
pub const PRICE_CHARM: u32 = 12;
/// 길 지도의 끝 무리(굴·둥지)를 잡으면 나오는 씨앗.
pub const PACK_SEEDS: u32 = 2;
/// 이웃 곁에서 말 걸기 버튼이 먹히는 거리(px).
pub const INTERACT_RADIUS: f32 = 22.0;
/// 동행 수다(0357): 다음 수다까지 쉬는 시간(초).
pub const BANTER_GAP: f32 = 25.0;
/// 싸움 없이 이만큼 걸으면 걷는 수다를 묻는다(초).
pub const BANTER_IDLE: f32 = 35.0;
/// 지역에 들어서 이만큼 조용히 걸으면 들어섬 수다(초).
pub const BANTER_ARRIVE: f32 = 3.0;
/// 멈춘 수다를 다시 잇기까지 조용한 시간(초).
pub const BANTER_RESUME: f32 = 3.0;
/// 이 안에 깨어난 적이 있으면 수다를 멈춘다(px).
pub const BANTER_DANGER_R: f32 = 140.0;
/// 지도 글자 곁 수다(`When::Near`)의 거리(px).
pub const BANTER_NEAR_R: f32 = 48.0;
/// 한 줄이 떠 있는 시간: 기본 + 글자마다, 최대(초).
pub const BANTER_LINE_BASE: f32 = 1.4;
pub const BANTER_LINE_PER_CHAR: f32 = 0.07;
pub const BANTER_LINE_MAX: f32 = 5.0;
/// 수다 말풍선의 글 너비(px)와 말하는 이 발밑에서 머리 위까지(px).
pub const BANTER_BUBBLE_W: f32 = 150.0;
pub const BANTER_HEAD: f32 = 22.0;
/// 말풍선 윗끝은 위쪽 HUD 띠(체력·재화 칸, 바닥 12px) 아래로 — 긴 말(Pseudo 네 줄)이 위로 자라 재화 숫자를 덮었다. 머리 위에 자리가 없으면 발밑 아래로 뒤집는다.
pub const BANTER_TOP: f32 = 14.0;
/// 야영 자리 물건(0356)끼리 떨어진 거리(px) — 말풍선이 선 자리로 갈린다.
pub const CAMP_THING_GAP: f32 = 26.0;
/// 들판에서 찾은 굴(0355)의 싸움방 수 — 짧은 한 판(명세 S6 "방 5~7").
pub const CAVE_ROOMS: usize = 6;

// 큰 나무 갈래 셋 × 깊이 여덟(0246).
/// 덤 칸 값(깊이마다, 처음 정한 값 — 실제는 `TALENT_PRICE_MUL`배). 깊이 0은 늘 고르기 칸이라 쓰지 않는다.
/// 한 캐릭터를 다 깨우면 6,555(고르기 칸은 한쪽만)~7,245 반딧불 ≈ 23~25런(끝까지 간 런 벌이 ≈ 285, 0305 `economy_probe`).
pub const TREE_COST: [u32; 8] = [40, 45, 55, 70, 90, 110, 135, 165];
pub const TREE_STUN: f32 = 0.1;
pub const TREE_KNOCK: f32 = 1.2;
pub const TREE_HASTE: f32 = 1.08;
pub const TREE_BEAT: f32 = 1.25;
/// 여진(0267, Naïl): 솟구친 뒤 몇 초에, 솟구침 둘레의 몇 배로 다시 울리나.
pub const TREE_AFTERSHOCK_DELAY: f32 = 0.45;
pub const TREE_AFTERSHOCK_RADIUS: f32 = 1.2;
/// 흙 묻은 발톱(0267, Naïl): 솟구친 뒤 발톱 피해 +1이 남는 시간(깨운 한 칸마다).
pub const TREE_EARTH_CLAW: f32 = 1.2;
/// 볼링 핀(0267, 모모): 날아가는 시간 배율(한 칸마다 더하는 몫).
pub const TREE_PINS_LAUNCH: f32 = 0.5;
pub const TREE_CHARGE: f32 = 0.8;
pub const TREE_KI: f32 = 1.15;
pub const TREE_SPEED: f32 = 1.06;
pub const TREE_DODGE: f32 = 0.88;
/// 캐릭터마다 다른 덤(0263): Naïl 땅속 +초·솟구침 둘레 +px·땅울림 멈춤 +초·드릴 더 멀리 비율·받아치기 게이지(SP),
/// 모모·도토 거리 +비율(깡충·멀리뛰기·뒤로 뛰기)·이어 뛰기 쿵 둘레 +px, 도토 달리기 +비율·묻은 도토리 둘레 +px·터지는 시간 배율.
pub const TREE_DEEP_BREATH: f32 = 0.25;
pub const TREE_QUAKE: f32 = 5.0;
pub const TREE_TREMOR: f32 = 0.15;
pub const TREE_LONG_BORE: f32 = 0.15;
pub const TREE_PARRY_LIGHT: f32 = 2.0;
pub const TREE_FAR: f32 = 0.10;
pub const TREE_STOMP: f32 = 4.0;
pub const TREE_SCAMPER: f32 = 0.08;
pub const TREE_BLAST: f32 = 4.0;
pub const TREE_FUSE: f32 = 0.85;
/// 캐릭터마다 다른 받아치기·먹기 고르기(0263): 모모 넘어뜨리기 멈춤 배율, 도토 다람쥐 눈 창 배율,
/// 모모 풀잎 숨기 먹는 시간 배율, 도토 까먹기 게이지(SP 비율).
pub const TAL_TRIP_STUN: f32 = 1.6;
pub const TAL_SQUIRREL_EYE: f32 = 1.4;
pub const TAL_HIDE_EAT_TIME: f32 = 1.3;
pub const TAL_SNACK_KI: f32 = 0.25;
/// 도토 되던지기·씨 뱉기(0263): 도토리 수, 부채 벌어짐(라디안), 닿는 거리.
pub const TAL_TOSS_COUNT: u8 = 2;
pub const TAL_SPIT_COUNT: u8 = 3;
pub const TAL_TOSS_SPREAD: f32 = 0.3;
pub const TAL_TOSS_REACH: f32 = 120.0;

// ── 사건 흔들림·멈춤(0269 R32): 예전엔 부르는 자리에 숫자로 있었다. 값은 그대로, 이름만. ──
/// 파고들기(0160).
pub const BURROW_SHAKE: f32 = 0.12;
/// 드릴 출발.
pub const DRILL_START_SHAKE: f32 = 0.35;
/// 모모 이어 뛰기 큰 착지.
pub const CHAIN_LAND_SHAKE: f32 = 0.25;
/// 발 구르기.
pub const STAMP_SHAKE: f32 = 0.1;
/// 멀리뛰기 내려찍기.
pub const JUMP_STOMP_SHAKE: f32 = 0.18;
/// 볼링 부딪힘(0267).
pub const BOWL_SHAKE: f32 = 0.2;
/// 적이 벽에 부딪힘.
pub const ENEMY_WALL_SHAKE: f32 = 0.2;
/// 적 내려앉기.
pub const ENEMY_LAND_SHAKE: f32 = 0.12;
/// 땅에서 솟는 적.
pub const ENEMY_POP_SHAKE: f32 = 0.25;
/// 방에 떨어져 나타남(0257).
pub const ENEMY_ARRIVE_SHAKE: f32 = 0.1;
/// 무너지는 천장 돌.
pub const ROCK_LAND_SHAKE: f32 = 0.18;
/// 대장의 생쥐 부르기.
pub const SUMMON_SHAKE: f32 = 0.2;
/// 묻은 도토리 터짐.
pub const MINE_POP_SHAKE: f32 = 0.15;
/// 콩이 말린 등딱지에 튕김.
pub const GUARD_BOUNCE_SHAKE: f32 = 0.2;
/// 드릴로 부숨.
pub const DRILL_BREAK_SHAKE: f32 = 0.3;
/// 지렁이로 일어남(0243).
pub const WORM_RISE_SHAKE: f32 = 0.5;
/// 지렁이로 일어남(0243).
pub const WORM_RISE_HITSTOP: f32 = 0.08;
/// 컷씬 묶음: 실이 풀림.
pub const CUE_UNBIND_SHAKE: f32 = 0.3;
/// 컷씬 묶음: 솟아오름.
pub const CUE_RISE_SHAKE: f32 = 0.4;
/// 컷씬 묶음: 사라짐.
pub const CUE_VANISH_SHAKE: f32 = 0.15;
/// 컷씬 묶음: 실에 감김.
pub const CUE_WRAP_SHAKE: f32 = 0.35;
/// 토끼풀 발 구르기(0165).
pub const CLOVER_THUMP_SHAKE: f32 = 0.45;
/// 토끼풀 발 구르기(0165).
pub const CLOVER_THUMP_HITSTOP: f32 = 0.03;
/// 토끼풀 품기(당김).
pub const CLOVER_PULL_SHAKE: f32 = 0.25;
/// 고치에 튕김.
pub const COCOON_BOUNCE_HITSTOP: f32 = 0.04;
/// 부술 것 깨짐(0177).
pub const PROP_BREAK_SHAKE: f32 = 0.08;
/// 깨진 소품의 밑동이 남는 시간(끝의 `WRECK_FADE`초 동안 옅어진다, 0327 — 사장 2026-12-03 "잠깐 깨진 형태로 남아 있어야").
pub const WRECK_TIME: f32 = 1.6;
pub const WRECK_FADE: f32 = 0.5;
/// 가장 깊은 곳: 굵은 실 받아침.
pub const DEEP_FINAL_HITSTOP: f32 = 0.12;
/// 가장 깊은 곳: 굵은 실 받아침.
pub const DEEP_FINAL_SHAKE: f32 = 0.5;
/// 가장 깊은 곳: 둘레 실에 감김.
pub const DEEP_SWEEP_SHAKE: f32 = 0.3;
/// 가장 깊은 곳: 놓아주기 첫 풀림.
pub const DEEP_RELEASE_SHAKE: f32 = 0.25;
/// 가장 깊은 곳: 놓아주기 둘째 풀림.
pub const DEEP_RELEASE_SHAKE_2: f32 = 0.2;
/// 가장 깊은 곳: 매듭 끊음.
pub const DEEP_KNOT_SHAKE: f32 = 0.35;
/// 플레이어가 묻은 것 터짐.
pub const TOSS_MINE_SHAKE: f32 = 0.15;
/// 보스 싸움 시작.
pub const BOSS_INTRO_SHAKE: f32 = 0.35;
/// 잠긴 방 싸움 시작(0257).
pub const ENCOUNTER_SHAKE: f32 = 0.25;
/// 버티기 끝: 굴이 무너짐.
pub const HOLD_BURY_SHAKE: f32 = 0.35;
/// 컷씬 `Step::Shake`의 세기 넷(작게·보통·크게·아주 크게).
pub const CUT_SHAKE_SMALL: f32 = 0.15;
pub const CUT_SHAKE: f32 = 0.2;
pub const CUT_SHAKE_BIG: f32 = 0.35;
pub const CUT_SHAKE_HUGE: f32 = 0.4;

/// 보리의 갈대 피리(0273 B): 음표가 오르는 주기(초당 횟수)·들리는 거리(px, 마을 칸 약 셋 — 보리 바로 곁)·
/// 소리는 음표 몇 번에 한 번(약 8.6초). 음표마다·여섯 칸 밖까지 들리던 것은 배경 음악을 방해했다(사장 2026-11-27).
pub const PIPE_RATE: f32 = 0.35;
pub const PIPE_HEAR: f32 = 44.0;
pub const PIPE_EVERY: u32 = 3;

/// HUD 조각이 플레이어 곁에서 옅어지는 정도(0327): 몸이 겹치면 이만큼까지, 몸에서 `HUD_FADE_REACH` px 밖이면 그대로.
pub const HUD_FADE_MIN: f32 = 0.3;
pub const HUD_FADE_REACH: f32 = 14.0;

// ── 2장 높낮이(T2, `docs/chapter-2/plan.md` · `src/heights.rs`) — 시험 줄의 출발값 ──
/// 턱 쪽으로 이만큼 누르고 있어야 뛰어내린다(ALttP의 20프레임 턱 타이머 — 손을 떼거나 쪽을 바꾸면 처음부터. 실수로 떨어지지 않게).
pub const LEDGE_HOLD: f32 = 0.3;
/// 뛰어내리는 시간(공중 무적)과 높이(그리기 px — 몸만 뜨고 그림자는 땅에).
pub const LEDGE_DROP_TIME: f32 = 0.34;
pub const LEDGE_DROP_HEIGHT: f32 = 16.0;
/// 뛰기 전 웅크림(제자리, 공중 무적 시간에 더한다)과 꼭대기의 자리(0..1 — 짧게 솟고 길게 떨어진다: 아래 단으로 내려가는 무게).
/// 사장 2026-12-09 "난간에서 내려오는것도 그냥 '이동'의 느낌이지, 점프의 느낌이 아냐".
pub const LEDGE_CROUCH: f32 = 0.07;
pub const LEDGE_PEAK: f32 = 0.32;
/// 내려앉은 뒤 몸이 눌리는 시간(그림 한 줄 웅크림)과 흔들림.
pub const LEDGE_LAND_SQUASH: f32 = 0.10;
pub const LEDGE_LAND_SHAKE: f32 = 0.10;
/// 뛰어내려 찍기(턱 끝에서 턱 쪽으로 누른 채 공격): 내려앉는 자리 둘레의 강타.
pub const PLUNGE_RADIUS: f32 = 26.0;
pub const PLUNGE_DAMAGE: i32 = 3;
pub const PLUNGE_KNOCKBACK: f32 = 150.0;
pub const PLUNGE_STUN: f32 = 0.6;
pub const PLUNGE_HITSTOP: f32 = 0.09;
pub const PLUNGE_SHAKE: f32 = 0.35;
/// 밀쳐 떨어뜨리기: 턱 칸에서 이 빠르기보다 세게 턱 쪽으로 밀린 적은 아래 단으로 떨어진다 — 피해와 어질.
pub const KNOCK_FALL_SPEED: f32 = 60.0;
pub const FALL_DAMAGE: i32 = 1;
pub const FALL_STUN: f32 = 2.0;

// ── 2장 P1: 큰 풀·맴도는 바람·보이는 적·따라오는 포포(`docs/chapter-2/systems.md` S3·S4·S5의 출발값, `src/wild.rs`) ──
/// 큰 풀 안에서 걷는 속도.
pub const GRASS_SLOW: f32 = 0.85;
/// 벤 자리의 풀이 밑동만 남아 있는 시간(끝의 `GRASS_REGROW` 동안 다시 자란다). 3초는 "없어졌다 섰다"로만 읽혀
/// 길을 내는 손짓이 못 됐다(◆1 m1-p1-flat·grass 사장 답, 0344).
pub const GRASS_FLAT_TIME: f32 = 6.0;
pub const GRASS_REGROW: f32 = 1.2;
/// 친 자리에서 이 안에 가운데가 든 칸을 벤다(곁의 네 칸까지 — 대각선은 남아 벤 자리가 둥글다).
pub const GRASS_CUT_R: f32 = 20.0;
/// 큰 풀을 헤치고 걸을 때 풀잎이 날리는 간격(초), 벨 때 칸마다 날리는 풀잎 수.
pub const GRASS_RUSTLE_EVERY: f32 = 0.22;
pub const GRASS_CLIPPINGS: usize = 4;
/// 들판의 보이는 적이 깨는 거리. 플레이어가 큰 풀 안이면 절반.
pub const WILD_WAKE: f32 = 56.0;
pub const WILD_WAKE_GRASS: f32 = 28.0;
/// 사마귀(0422)는 들판에서 이만큼 와야 깬다 — 앉아서 기다리다 바로 앞에 온 것만 덮치는 매복 사냥꾼(QA 0463: 돌담 굴 뜰이
/// 7×3칸이라 `WILD_WAKE`로는 어디서 와도 먼저 깨어 0461의 "잠든 사마귀 곁은 그대로 들어간다"가 되지 않았다).
pub const MANTIS_WAKE: f32 = 28.0;
/// 개미 굴 터(0335): 이만큼 다가가면 굴 터의 개미가 다 깬다 · 굴 터의 개미로 세는 제자리 반지름 · 다 잡으면 나오는 씨앗.
pub const NEST_WAKE_R: f32 = 64.0;
pub const NEST_R: f32 = 80.0;
pub const NEST_REWARD_SEEDS: usize = 3;
/// 주인을 이긴 지역(0331 m1-r-respawn · 0334)에서 피해 가는 "약한 적": 체력이 이만큼까지(개미 1·들쥐·거미 2 — 풍뎅이 4는 남는다).
pub const WILD_SHY_HP: i32 = 3;
/// 들판에서 자는 적을 친 첫 타의 피해 배수(◆1 m1-r-sneak, 2026-12-08 — 몰래 다가간 보상, 보스 빼고).
pub const SNEAK_MUL: i32 = 2;
/// 맴도는 바람(강풍)이 미는 속도. 걷기 90보다 약해서 불 때도 억지로 거슬러 들어갈 수 있고(느리고 옆으로 밀린다),
/// 잦아든 틈에 건너면 편하다(◆1 m1-d-wind 사장 답 2026-12-08 — 0331의 130을 되돌림, 0344).
pub const WIND_STRONG: f32 = 60.0;
/// 바람 너머의 틈(줄 위·허공, 0431)에서 다 불 때 미는 속도. 걷기 90보다 느려 곧게 버티면 서 있을 수는 있지만, 줄을 따라 걸으며
/// 버티지는 못한다(대각선으로 걸어도 0.7초면 줄 한 칸 반 폭에서 밀려난다) — 잦아든 틈에 건넌다. 바위 위에는 불지 않는다.
/// 맴도는 바람(`WIND_STRONG`)보다 센 것은 줄이 한 칸이라서다(◆1 m1-d-wind "억지로 거슬러 갈 수 있게"는 땅 위에서 그대로).
pub const RIDGE_GUST: f32 = 75.0;
/// 바람 너머 B-1(0432): 첫 줄 앞 턱 글자에서 이만큼(px) 안에 들면 장면 — 서쪽 어귀에서 걸어와 줄이 보이는 자리.
pub const BEYOND_ARRIVE_R: f32 = 40.0;
/// 첫 줄을 건넜나: 줄 먼 끝 너머 바위 칸 한가운데에서 이만큼(px) 안의 바위에 섰다(줄의 가까운 끝 밖은 일곱 칸 넘게 멀다).
pub const BEYOND_ACROSS_R: f32 = 40.0;
/// 줄에 걸린 것들(B-2 `caught`, 0433): 고치 셋 곁 이만큼 안에 처음 서면 장면 — 지키기 시작(`GUARD_START_R`)보다 가까워
/// 장면이 닫히자마자 지키기가 시작된다.
pub const BEYOND_CAUGHT_R: f32 = 56.0;
/// 고치 곁의 세로 너비(px, QA 0433): 가운데 띠(고치 위 세 줄·아래 다섯 줄)를 다 덮고 위·아래 띠에는 닿지 않는다(여섯 줄 = 96 미만).
/// 가로로 `BEYOND_CAUGHT_R` 안이면 띠의 끝으로 비켜 지나가도 장면이 열린다.
pub const BEYOND_CAUGHT_BAND: f32 = 88.0;
/// 고치 셋을 푸는 동안(`regions.md` caught "버팀 4, 새끼 거미 떼"): 새끼 거미가 고치에 닿아 실을 다시 감으면 버팀 −1.
pub const CAUGHT_STURDY: u8 = 4;
/// 다 푸는 데 걸리는 시간 — 셋째 고치가 이때 열린다(하나는 `CAUGHT_TIME / 3`마다).
pub const CAUGHT_TIME: f32 = 42.0;
/// 새끼 거미 물결: (언제, 몇 마리, 그 가운데 털기). 체력 1이라 한 번에 많이, 털기는 반까지(`Guard::due_wave`).
/// 줄지기 거미(0434): 줄이 닿는 거리(두꺼비 혀 70보다 멀다 — 거리를 두는 정예), 맞으면 발이 묶이는 시간(`regions.md` "3초 묶는다",
/// 흰 실 매듭이 줄인다), 받아치면 제가 묶여 멈칫하는 시간(받아치기 멈칫 `PARRY_STUN`보다 길다 — 다가가 칠 틈).
pub const ROPE_REACH: f32 = 100.0;
pub const ROPE_BIND: f32 = 3.0;
pub const ROPE_SELF_BIND: f32 = 2.4;
pub const CAUGHT_WAVES: [(f32, usize, usize); 3] = [(0.0, 4, 2), (13.0, 5, 2), (26.0, 6, 3)];
/// 조청 할배(바람 너머의 주인, 0437 — `regions.md` "체력 56"). 가운데 섬 밖으로는 나서지 않는다(허공·줄 위로 밀리면 되돌린다 —
/// 섬 위에서 싸운다). 기다리는 할배 앞 `WARDEN_NEAR_R` 안에 서면 B-4·깬다.
pub const WARDEN_HP: i32 = 56;
pub const WARDEN_NEAR_R: f32 = 60.0;
/// 줄 쏘기(띠 — 받아친다): 줄지기 거미의 줄보다 멀리 닿는다. 맞으면 발이 묶인다(줄지기 거미와 같은 `ROPE_BIND`).
pub const WARDEN_ROPE_REACH: f32 = 150.0;
/// 다리로 찍기(원판 + X — 피한다): 예고 뒤 둘레 이만큼(px)을 한 번.
pub const WARDEN_STOMP_WINDUP: f32 = 0.85;
pub const WARDEN_STOMP_R: f32 = 34.0;
pub const WARDEN_STOMP_KNOCK: f32 = 150.0;
/// 바람(틈이 있다): 다리를 들고(`WARDEN_GUST_WARN`) 분다 — `WARDEN_GUST_ON` 불고 `WARDEN_GUST_OFF` 잦아들기를 되풀이해 모두
/// `WARDEN_GUST_TIME`. 부는 동안 걷는 플레이어를 할배에게서 바깥으로 민다(px/초, 두두의 깃이 줄인다) — 섬 끝이면 떨어진다.
pub const WARDEN_GUST_WARN: f32 = 0.5;
pub const WARDEN_GUST_ON: f32 = 0.55;
pub const WARDEN_GUST_OFF: f32 = 0.45;
pub const WARDEN_GUST_TIME: f32 = 3.0;
pub const WARDEN_GUST_PUSH: f32 = 95.0;
/// 줄 끊기(2단계부터): 끊을 줄의 가운데 섬 쪽 끝에 가서 `WARDEN_CUT_TIME` 동안 줄을 흔든 뒤 끊는다(3단계는 `_P3` — 끊으러 가는
/// 할배가 가장 큰 빈틈). 끊는 자리에서 줄 끝까지 이만큼(px) 안이어야 끊긴다. 처음 끊기까지·그 뒤 다음 줄까지(초).
pub const WARDEN_CUT_TIME: f32 = 1.0;
pub const WARDEN_CUT_TIME_P3: f32 = 2.6;
pub const WARDEN_CUT_REACH: f32 = 26.0;
pub const WARDEN_CUT_FIRST: f32 = 2.5;
pub const WARDEN_CUT_EVERY: f32 = 8.0;
pub const WARDEN_CUT_EVERY_P3: f32 = 6.0;
/// 끊긴 줄을 말뚝 곁의 사람들이 다시 거는 데(초, `regions.md` "15초 안에 돌아온다"). 3단계는 더 빨리.
pub const WARDEN_REHANG: f32 = 15.0;
pub const WARDEN_REHANG_P3: f32 = 7.0;
/// 받아서 건다(끝): 쓰러지고 첫 줄까지 · 줄 사이(초), 던진 줄이 날아오는 시간(느리다 — 띠가 차는 동안), 줄 끝이 닿기 이만큼 전부터
/// 받아치면 잡힌다. 쥔 줄을 거는 말뚝까지의 거리(px). 받아치기 창은 플레이어의 것 그대로.
pub const WARDEN_THROW_FIRST: f32 = 1.4;
pub const WARDEN_THROW_GAP: f32 = 1.6;
pub const WARDEN_THROW_TIME: f32 = 1.9;
pub const WARDEN_CATCH_EARLY: f32 = 0.45;
pub const WARDEN_THROW_REACH: f32 = 220.0;
pub const WARDEN_POST_R: f32 = 22.0;
/// 줄다리(0440 — B-7·B-8): 풀린 할배가 앉은 다리 한끝(`6`) 이 안에 서면 B-7, 다리 맞은편 끝(`7`) 이 안에 서면 B-8.
pub const BRIDGE_HEAD_R: f32 = 44.0;
pub const BRIDGE_END_R: f32 = 28.0;
/// 맴도는 바람의 박자: `WIND_PERIOD`마다 끝의 `WIND_LULL` 동안 잦아든다. 오르내림은 `WIND_RAMP`.
pub const WIND_PERIOD: f32 = 6.0;
pub const WIND_LULL: f32 = 2.0;
pub const WIND_RAMP: f32 = 0.3;
/// 잦아들기 이만큼 전부터 꽃가루가 가라앉는다.
pub const WIND_WARN: f32 = 1.0;
/// 고리 바람이 도는 몫(나머지는 바깥으로 민다). 0이면 곧게 밀어내고 1이면 돌기만 한다.
pub const WIND_SWIRL: f32 = 0.45;
/// 포포: 플레이어 뒤로 두는 거리(자취를 따라 잰 길이), 이보다 자취가 길면 달려서 따라온다, 걷는 속도, 달리는 속도,
/// 자취 점 간격. 찾아오는 게 먼저다 — 자취가 `TAIL_LOST`보다 길어야(화면 두 장 너머) 한 번에 곁으로 온다(◆1 m1-p1-popo 사장 답, 0344).
pub const TAIL_GAP: f32 = 28.0;
pub const TAIL_FAR: f32 = 72.0;
pub const TAIL_SPEED: f32 = 112.0;
pub const TAIL_RUN: f32 = 200.0;
pub const TAIL_LOST: f32 = 560.0;
pub const TAIL_CRUMB: f32 = 4.0;
/// 보이는 적(S4): 제 자리에서 `LEASH_R` 넘게 끌려간 채 `LEASH_TIME`이 지나면 돌아가 다시 잔다(`LEASH_HOME` 안에 닿으면).
pub const LEASH_R: f32 = 96.0;
pub const LEASH_TIME: f32 = 5.0;
pub const LEASH_HOME: f32 = 6.0;
/// 돌아가다 이만큼 더 가까워지지 못하면(벽·옆면에 막혔다) 땅을 파고 제 자리에서 솟는다.
pub const LEASH_STUCK: f32 = 1.5;
/// 깨어 있는 적이 플레이어에게서 이 안에 있으면 포포는 웅크린다.
pub const TAIL_HIDE_R: f32 = 150.0;
/// 플레이어가 볼거리(닫힌 상자·길목)의 이 안에 들면 포포가 먼저 가서 곁에 선다(◆1 m1-r-popo). 이 1.5배 밖으로 멀어지면 다시 뒤따른다.
pub const TAIL_LEAD_R: f32 = 96.0;
/// 포포의 읽기(0342, `wild::Reading`): 읽을 것 곁(왼쪽)에 서는 자리, 걸어가다 이만큼 지나면 그 자리에 다시 선다,
/// 손을 적시는 동안, 만지는 동안(끝나면 말이 열린다), 말이 끝난 뒤 이만큼 더 멀어지면 다시 따라온다.
pub const READ_SIDE: f32 = 11.0;
pub const READ_WALK_MAX: f32 = 1.5;
pub const READ_WET: f32 = 0.55;
pub const READ_TOUCH: f32 = 0.7;
pub const READ_LEAVE_R: f32 = 40.0;

// ── 2장 P2: 지키기·털기(`docs/chapter-2/systems.md` S4 "지키기"의 출발값, `src/wild.rs` `Guard`·`Raider`) ──
/// 지킬 것에서 이 안으로 들어서면 싸움이 시작된다.
pub const GUARD_START_R: f32 = 64.0;
/// 버팀 칸(갇힌 무리 — `regions.md` herd).
pub const GUARD_STURDY: u8 = 4;
/// 버틸 시간. 다 되면 남은 무리는 흩어진다(이김).
pub const GUARD_TIME: f32 = 45.0;
/// 물결: (싸움이 시작되고 몇 초 뒤, 몇 마리, 그 가운데 털기 몇). 털기는 그 물결의 절반까지(S4).
pub const GUARD_WAVES: [(f32, usize, usize); 3] = [(0.0, 4, 2), (15.0, 3, 1), (30.0, 4, 2)];
/// 물결이 솟는 자리: 지킬 것에서 이만큼 떨어진 둘레.
pub const GUARD_SPAWN_R: f32 = 100.0;
/// 연결 자리(M6 `knots`, `regions.md` "줄 묶는 수수 버팀 3, 30초 버티기"): 수수가 감는 줄 세 가닥 · 30초.
pub const KNOT_STURDY: u8 = 3;
pub const KNOT_TIME: f32 = 30.0;
/// 연결 자리의 물결 (시각, 몇 마리, 그 가운데 갉는 송충이): 끝 가지가 좁아 한 번에 적게, 자주.
pub const KNOT_WAVES: [(f32, usize, usize); 3] = [(0.0, 3, 2), (10.0, 3, 2), (20.0, 4, 2)];
/// 털기의 걸음 = 플레이어 걷기의 이 배(억울하지 않게 — 따라잡을 수 있다).
pub const RAID_SPEED: f32 = 0.6;
/// 털기가 지킬 것에 닿았다고 보는 거리(가운데끼리).
pub const RAID_REACH: f32 = 16.0;
/// 파헤치기: 예고 원판이 다 차기까지. 다 차면 버팀 −1, 그 적은 물러났다(`RAID_BACK`) 다시 온다.
pub const RAID_DIG: f32 = 2.5;
pub const RAID_BACK: f32 = 1.5;
/// 털기를 한 대라도 치면 이만큼 플레이어를 노린다(끊기).
pub const RAID_ANGRY: f32 = 8.0;
/// 한 번에 파헤치는 것은 이만큼까지. 나머지는 이 거리에서 둘레를 돈다.
pub const RAID_DIGGERS: usize = 2;
pub const RAID_ORBIT_R: f32 = 30.0;
/// 지킬 것 위 예고 원판의 반지름.
pub const GUARD_DISK_R: f32 = 14.0;
/// 지켜 냈을 때 무리가 내놓는 씨앗.
pub const GUARD_REWARD_SEEDS: usize = 5;
/// 버팀이 한 칸 깎일 때의 흔들림.
pub const GUARD_BREAK_SHAKE: f32 = 0.15;

// --- 2장 P4 황새 두두(`docs/chapter-2/regions.md` "황새 두두", `docs/chapter-2/plan.md` P4) ---
/// 받아친 부리가 땅에 박혀 있는 시간(빈틈 — 다리를 친다).
pub const STORK_STUCK: f32 = 2.0;
/// 날개 쓸기를 고르는 거리, 쓸리는 둘레(원판 — 물러난다).
pub const STORK_SWEEP_NEAR: f32 = 56.0;
pub const STORK_SWEEP_R: f32 = 40.0;
/// 쓸려 밀리는 세기.
pub const STORK_SWEEP_KNOCK: f32 = 160.0;
/// 날갯바람: 날개를 드는 동안(바람 무늬가 모인다) → 부는 시간(반 아래면 더 길다).
pub const STORK_GUST_WARN: f32 = 0.9;
pub const STORK_GUST_TIME: f32 = 3.0;
pub const STORK_GUST_TIME_ROUSED: f32 = 5.0;
/// 날갯바람이 미는 빠르기(px/s) — 걷기 90보다 조금 세다: 거슬러 걸어도 천천히 밀려난다(바람막이를 찾게). 가장자리 덤불에 닿으면 그 바람은 더 밀지 않는다(`Yard::pricked`).
pub const STORK_GUST_PUSH: f32 = 100.0;
/// 바람막이: 바람이 오는 쪽으로 이만큼 안에 서 있는 큰 풀(누운 풀은 아니다)이나 떨어진 가지가 있으면 밀리지 않는다.
pub const STORK_SHELTER_REACH: f32 = 28.0;
/// 가지 떨구기: 개수, 떨어지는 시간(X 원이 차는 동안), 떨어진 가지가 바람막이로 남는 시간, 플레이어 둘레로 흩어지는 거리.
pub const STORK_BRANCHES: usize = 3;
pub const STORK_BRANCH_FALL: f32 = 1.1;
pub const STORK_BRANCH_KEEP: f32 = 6.0;
pub const STORK_BRANCH_SPREAD: f32 = 44.0;
/// 가지가 맞히는 둘레.
pub const STORK_BRANCH_R: f32 = 10.0;
/// 반 아래: 수 몇 번마다 둥지로 가지를 붙잡으러 가나(수 하나 ≈ 3초 — 약 12초), 둥지에서 붙잡는 시간(빈틈).
pub const STORK_GRAB_EVERY: u32 = 4;
pub const STORK_GRAB_TIME: f32 = 4.0;

// 까치 내외 마리와 모리(2장 수관 마을의 주인, 0409 — `regions.md` "주인 — 까치 내외").
/// 받아친 내리꽂기: 그 까치가 바닥에서 버둥대는 시간(명세 1.5초 — 빈틈).
pub const MAGPIE_FLOP: f32 = 1.5;
/// 잡동사니를 둥지에서 물어 오는 시간(그동안 날개를 접고 물고 있다 — 떨어질 자리 X 원은 그 뒤에 찬다).
pub const MAGPIE_CARRY_TIME: f32 = 0.45;
/// 떨구는 잡동사니 수(명세 X 원 넷), 짝이 물러난 뒤(혼자 남아 `rouse` — "떨구는 것이 는다").
pub const MAGPIE_JUNK: usize = 4;
pub const MAGPIE_JUNK_ROUSED: usize = 6;
/// 떨어진 잡동사니가 걸림돌로 남는 시간(명세 4초)과 그 몸(걸으면 비켜 간다), 플레이어 둘레로 흩는 거리.
pub const MAGPIE_JUNK_KEEP: f32 = 4.0;
pub const MAGPIE_JUNK_R: f32 = 7.0;
pub const MAGPIE_JUNK_SPREAD: f32 = 40.0;
/// 날개로 밀기: 예고(원판) 길이·원판 반지름·이 거리 안에서만 고른다, 미는 빠르기와 시간(다치지 않는다 — 벼랑으로 민다).
/// 120 × 0.32 ≈ 38px(두 칸 남짓) — 둥지 곁에 붙어 있으면 벼랑까지 못 간다.
pub const MAGPIE_PUSH_WINDUP: f32 = 0.75;
pub const MAGPIE_PUSH_R: f32 = 40.0;
pub const MAGPIE_PUSH_NEAR: f32 = 48.0;
pub const MAGPIE_PUSH_SPEED: f32 = 120.0;
pub const MAGPIE_PUSH_TIME: f32 = 0.32;
/// 내리꽂기 사이(짝과 번갈아): 하나가 겨누거나 꽂는 동안 다른 하나의 차례를 이만큼 미룬다.
pub const MAGPIE_TURN_GAP: f32 = 0.8;
/// 내리꽂기 몇 번마다 둘이 함께(띠 둘이 엇갈린다)인가, 그 뒤 둘 다 쉬는 시간(빈틈).
pub const MAGPIE_TOGETHER_EVERY: u32 = 4;
pub const MAGPIE_TOGETHER_REST: f32 = 1.6;
/// 플레이어가 벼랑으로 떨어지면 까치들이 둥지 곁 제자리에서 쉬는 시간(체력은 안 찬다 — 명세 "사다리로 10초 안에 돌아온다"를
/// 한 번의 되돌리기로 줄였다, 0409).
pub const MAGPIE_FALL_REST: f32 = 2.5;

// 어치 토리(2장 잊힌 정원의 주인, 0423 — `regions.md` "주인 — 어치 토리"). 체력 44는 `species::JAY`.
/// 받아친 낮은 활강(띠): 바닥을 구르며 버둥대는 시간(명세 "2초 빈틈").
pub const JAY_TUMBLE: f32 = 2.0;
/// 내려앉아 도토리를 묻는 시간(평소의 빈틈 — 이때만 맞는다, 명세 "내려앉았을 때만 맞는다").
pub const JAY_PERCH: f32 = 1.4;
/// 내려앉을 자리·가림막으로 날아가는 빠르기(종의 걸음 배수).
pub const JAY_FLIT_MUL: f32 = 2.6;
/// 날아가다 이만큼 가까우면 닿았다.
pub const JAY_ARRIVE: f32 = 4.0;
/// 날아가는 데 이보다 오래 걸리면 그 자리에서 내려앉는다(벽에 막혔을 때 빈틈이 끝없이 밀리지 않게).
pub const JAY_FLIT_MAX: f32 = 2.4;
/// 도토리 떨구기: 원판 수 · 원판 사이 · 하나가 떨어지는 시간 · 반지름 · 마지막 원판 뒤 쉬기 전 맴돎.
pub const JAY_ACORNS: usize = 5;
pub const JAY_ACORN_GAP: f32 = 0.34;
pub const JAY_ACORN_FALL: f32 = 0.95;
pub const JAY_ACORN_R: f32 = 9.0;
/// 떨어진 도토리가 이만큼 안의 묻을 자리에 박힌다(명세 "도토리는 묻을 자리에 박힌다").
pub const JAY_ACORN_STICK: f32 = 28.0;
/// 덩굴 일으키기: 날개를 드는 예고 · 볕 든 묻을 자리에서 벽이 서는 시간 · 볕에서 선 채 있는 시간 · 그늘이 눕히는 시간.
pub const JAY_RAISE_WINDUP: f32 = 0.9;
pub const JAY_WALL_RISE: f32 = 0.5;
pub const JAY_WALL_HOLD: f32 = 7.0;
pub const JAY_WALL_LAY: f32 = 0.6;
/// 덩굴이 그늘에 눕는 것을 보고 어치가 내려앉아 들여다보는 시간(빈틈, 명세 "그늘이 벽을 눕히면 어치가 내려앉는다").
pub const JAY_LAND_LOOK: f32 = 2.2;
/// 가림막 걷기: 매달려 걷어 올리는 시간(매달린 동안은 땅에 있다 — 맞으면서도 놓지 않는다).
pub const JAY_PULL_TIME: f32 = 1.3;
/// 반 아래에서 묻은 도토리가 싹을 틔우는 시간(싹은 막는다 — 싸움터가 좁아진다).
pub const JAY_SPROUT_TIME: f32 = 0.8;
/// 싸움이 끝나 참나무 가지로 날아오르는 빠르기.
pub const JAY_PERCH_FLY: f32 = 70.0;
/// 물러난 토리(0424, `regions.md` 풀린 뒤 "어치가 가끔 온 손님을 흘끗 본다"): 손님이 이만큼 가까우면 이 주기마다 한 번,
/// 이만큼 고개를 돌린다 — 나머지는 줄을 센다(이 주기로 좌우를 번갈아 본다). 말 거는 자리는 가지에서 이만큼 아래(밑동 앞).
pub const TORI_GLANCE_NEAR: f32 = 96.0;
pub const TORI_GLANCE_EVERY: f32 = 4.5;
pub const TORI_GLANCE_HOLD: f32 = 1.1;
pub const TORI_COUNT_TURN: f32 = 1.7;
pub const TORI_TALK_BELOW: f32 = 34.0;

/// 언덕의 외나무 마루(0349): 싸움터(덤불이 두른 네모)에서 이만큼 더 멀어지면 떠난 것 — 황새가 둥지로 돌아가 다시
/// 가지를 끼운다(깎인 체력은 그대로). 입구 곁에서 쪼기·날갯바람에 밀려 난 것은 떠난 것이 아니다 — 48이던 때
/// 서쪽 입구에서 쪼기 한 번(밀림 ≈ 60)에 싸움이 풀렸다. 여섯 칸 ≈ 화면 반: 일부러 걸어 나가야 떠난다.
pub const KEEPER_LEAVE: f32 = 96.0;
/// 2장 주인의 꿈(0478): 싸움터 네모 밖으로 이만큼에 실을 두른다 ·
/// 시작하는 거리 · 주인이 깨는 때(1장의 꿈과 같은 1초).
pub const DREAM_PEN: f32 = 28.0;
pub const DREAM_START: f32 = 72.0;
pub const DREAM_WAKE: f32 = 1.0;

// 비버 다루(2장 물가 숲의 주인, 0373 — `regions.md` "주인 — 비버 다루"). 체력 46은 `species::BEAVER`.
/// 수를 낼 자리(줄 맞추기·가까이)를 이만큼 못 찾으면 그 수를 건너뛴다(초).
pub const BEAVER_SEEK: f32 = 2.5;
/// 같은 줄·칸으로 치는 어긋남(px) — 통나무 굵기 안.
pub const BEAVER_ALIGN: f32 = 6.0;
/// 통나무를 굴리는 거리(이보다 멀면 다가오며 줄을 맞춘다).
pub const BEAVER_ROLL_RANGE: f32 = 190.0;
/// 굴러가는 통나무: 빠르기·되굴러가는 빠르기·반굵기(구르는 쪽)·반길이(가로놓인 쪽)·가장 멀리 가는 길.
pub const BEAVER_LOG_SPEED: f32 = 140.0;
pub const BEAVER_LOG_BACK_SPEED: f32 = 190.0;
pub const BEAVER_LOG_R: f32 = 6.0;
pub const BEAVER_LOG_HALF: f32 = 13.0;
pub const BEAVER_LOG_MAX: f32 = 260.0;
/// 되굴러간 통나무가 다루를 친다: 피해(명세 3)·멈칫(명세 1.5초 빈틈)·밀림.
pub const BEAVER_LOG_DMG: i32 = 3;
pub const BEAVER_LOG_STUN: f32 = 1.5;
pub const BEAVER_LOG_KNOCK: f32 = 150.0;
/// 통나무를 민 뒤 다루가 굴러가는 것을 지켜보는 동안(되굴러온 통나무에 맞을 자리에 선다).
pub const BEAVER_LOG_WATCH: f32 = 1.7;
/// 나무 쓰러뜨리기: 가까이(이 안에서 갉는다)·갉는 시간(명세 2초 빈틈)·원판 셋(첫 원판까지·사이·반지름)·쓰러진 나무의 반굵기·
/// 남는 나무 수(넘으면 가장 오래된 것을 다루가 끌어 간다).
pub const BEAVER_FELL_NEAR: f32 = 76.0;
pub const BEAVER_GNAW: f32 = 2.0;
pub const BEAVER_FELL_START: f32 = 22.0;
pub const BEAVER_FELL_STEP: f32 = 20.0;
pub const BEAVER_FELL_R: f32 = 11.0;
pub const BEAVER_TRUNK_HALF: f32 = 5.0;
pub const BEAVER_TRUNKS: usize = 3;
/// 쓰러지는 나무에 맞으면 비켜나는 세기.
pub const BEAVER_FELL_KNOCK: f32 = 150.0;
/// 꼬리 물결의 예고(무무의 물결 고리 `Wave::slam` 둘을 그대로 쓴다).
pub const BEAVER_TAIL_WINDUP: f32 = 0.8;

// ── 2장 T3 동행·함께 치기(systems.md S11 T3 · 0331 m1-r-auto) ──
/// 동행이 걷는 자리: 플레이어 곁 옆으로 이만큼.
pub const COMP_SIDE: f32 = 16.0;
/// 동행이 걷는 빠르기(플레이어보다 조금 빨라 떨어지지 않는다).
pub const COMP_SPEED: f32 = 120.0;
/// 곁 자리로 다가가는 빠르기 = 남은 거리 × 이 값(1/초, `COMP_SPEED`까지). 플레이어가 걷는 동안 곁 자리에서 15px쯤 뒤에서
/// 끊기지 않고 따라온다(0380).
pub const COMP_EASE: f32 = 6.0;
/// 이어 치기: 플레이어가 맞힌 적이 동행에게서 이 안이면 달려가 찬다.
pub const COMP_FOLLOW_R: f32 = 72.0;
/// 이어 치기 사이(초) — 혼자 판을 바꾸지 않게 드물게.
pub const COMP_FOLLOW_CD: f32 = 1.4;
/// 이어 치기: 달려가 차기까지(초).
pub const COMP_FOLLOW_DELAY: f32 = 0.22;
/// 이어 치기 피해(작게 — 마무리는 플레이어의 것).
pub const COMP_FOLLOW_DMG: i32 = 1;
pub const COMP_FOLLOW_KNOCK: f32 = 110.0;
/// 함께 치기를 여는 거리(곁, S7b G1의 24px보다 조금 넉넉히 — 걸어 다니는 곁이 16px 옆이다).
pub const COMP_JOIN_R: f32 = 28.0;
/// 맞잡은 손 칸이 차는 몫(0379 — ◆4 사장 "공격을 안 하면 같이 모험하는 느낌이 없다… 나일보다는 일찍 차야 하지 않나?
/// 가만히 있어도 조금씩 차고, 난사할 정도는 아니고"): 맞힌 타 하나(박자 밖도)·박자 맞춘 타의 덤·동행의 이어 치기 하나·
/// 받아치기 하나, 그리고 동행이 곁에 있는 동안 초마다 조금. 세 타 콤보 + 이어 치기 둘이면 반쯤 —
/// 필살 게이지(평타 아홉 남짓, `SP_MAX`)보다 일찍, 가만히 있으면 `1 / HAND_IDLE`초(45초)에 한 번.
pub const HAND_HIT: f32 = 0.10;
pub const HAND_BEAT: f32 = 0.08;
pub const HAND_FOLLOW: f32 = 0.06;
pub const HAND_PARRY: f32 = 0.34;
pub const HAND_IDLE: f32 = 1.0 / 45.0;
/// 차올려 받기(모모): Naïl 둘레 이 안의 적을 띄운다.
pub const TOGETHER_R: f32 = 56.0;
/// 띄운 뒤 모모가 차기까지(초).
pub const TOGETHER_KICK_DELAY: f32 = 0.24;
/// 띄우는 동안 묶어 두는 시간(초) — 차기 전에 떨어져 흩어지지 않게.
pub const TOGETHER_LIFT: f32 = 0.4;
/// 차서 날리는 피해·밀기.
pub const TOGETHER_DMG: i32 = 2;
pub const TOGETHER_KNOCK: f32 = 260.0;
/// 함께 치기의 손맛: 띄울 때 흔들림, 찰 때 멈춤·흔들림.
pub const TOGETHER_LIFT_SHAKE: f32 = 0.25;
/// 함께 치기가 닿는 순간의 멈춤·카메라 킥(px)·번쩍(0380 — 0.06은 평타 한 타(0.08)보다 짧아 "타격감이 전혀 없다").
/// 강타 끝(0.15)·벽 쿵(0.12) 사이, 킥은 강타(4)보다 조금 세게.
pub const TOGETHER_HITSTOP: f32 = 0.13;
pub const TOGETHER_KICK: f32 = 5.0;
pub const TOGETHER_FLASH: f32 = 0.05;
/// 굴러 가는 공이 적을 칠 때마다(한 굴림에 여럿 — 하나하나는 짧게).
pub const TOGETHER_ROLL_HITSTOP: f32 = 0.07;
pub const TOGETHER_ROLL_SHAKE: f32 = 0.25;
pub const TOGETHER_KICK_SHAKE: f32 = 0.35;
/// 콩이와 함께 치기 "굴려 보내기"(0378): 콩이가 Naïl 앞에서 몸을 말고 맞기까지(그동안 보는 쪽을 고친다).
pub const TOGETHER_ROLL_DELAY: f32 = 0.22;
/// 맞은 콩이가 굴러 가는 빠르기·가장 멀리(벽·깊은 물·높이가 다른 곳에서 먼저 멎는다).
pub const TOGETHER_ROLL_SPEED: f32 = 300.0;
pub const TOGETHER_ROLL_DIST: f32 = 176.0;
/// 굴러 가는 공에 닿는 거리(공 가운데 ↔ 적 가운데).
pub const TOGETHER_ROLL_R: f32 = 16.0;
/// 지나며 미는 힘(날려 보내 벽에 박는다 — 0267의 날리기).
pub const TOGETHER_ROLL_KNOCK: f32 = 240.0;
/// 다 굴러 몸을 펴는 동안.
pub const TOGETHER_UNROLL: f32 = 0.3;
/// 수수와 함께 치기 "줄 당기기"(0408): 수수가 Naïl이 보는 쪽으로 갈고리 줄을 던진다 — 가장 멀리(벽·높이가 다른 곳에서
/// 먼저 멎는다, 허공 위로는 건넌다)·갈고리가 날아가는 시간·줄에 걸리는 너비(줄 ↔ 적 가운데).
pub const TOGETHER_PULL_LEN: f32 = 128.0;
pub const TOGETHER_PULL_OUT: f32 = 0.3;
pub const TOGETHER_PULL_BAND: f32 = 12.0;
/// 걸린 적을 Naïl 쪽으로 끌어당기는 힘·뒤집혀 있는 시간(systems T3 "줄 위의 적을 2초 뒤집는다").
pub const TOGETHER_PULL_KNOCK: f32 = 150.0;
pub const TOGETHER_PULL_FLIP: f32 = 2.0;
/// 당긴 뒤 팽팽한 줄이 보이는 시간.
pub const TOGETHER_PULL_HOLD: f32 = 0.2;
/// 도토와 함께 치기 "쪼개 치기"(0421): 도토가 Naïl 앞(`TOGETHER_SPLIT_FRONT` px)으로 큰 열매를 던져 올려 떨어지기까지(초)·
/// 포물선 높이(px). 떨어지는 순간 Naïl이 쳐서 여섯 조각이 부채꼴로 난다 — 빠르기·가장 멀리·닿는 거리(조각 ↔ 적 몸 가장자리)·
/// 미는 힘. 조각은 벽·높이가 다른 곳에서 멎는다. 띠(돌진)보다 짧고 넓다 — 앞의 무리를 한꺼번에.
pub const TOGETHER_SPLIT_TOSS: f32 = 0.42;
pub const TOGETHER_SPLIT_FRONT: f32 = 14.0;
pub const TOGETHER_SPLIT_ARC: f32 = 26.0;
pub const TOGETHER_SPLIT_SPEED: f32 = 260.0;
pub const TOGETHER_SPLIT_LEN: f32 = 104.0;
pub const TOGETHER_SPLIT_R: f32 = 6.0;
pub const TOGETHER_SPLIT_KNOCK: f32 = 170.0;
/// 배운 손(S7b G1, 0471): 이웃이 뛰어와 닿기까지·돌아가기까지(초)·뛰어오르는 높이(px).
pub const HELP_COME: f32 = 0.34;
pub const HELP_GO: f32 = 0.42;
pub const HELP_ARC: f32 = 26.0;
/// 혼자 하는 제 몫은 같이 맞춘 것보다 한 단 약하다(피해는 작은 정수라 2 → 1, 굴러 가는 거리·줄·조각이 닿는 거리는 이만큼).
pub const HELP_DMG: i32 = 1;
pub const HELP_REACH: f32 = 0.7;
/// 수수가 혼자 당기면 뒤집혀 있는 시간(둘이면 `TOGETHER_PULL_FLIP`).
pub const HELP_FLIP: f32 = 1.2;
/// 혼자 하는 것의 멈춤·흔들림(함께 치기의 몫).
pub const HELP_FEEL: f32 = 0.6;
/// 동행 없이 걸을 때 손 칸이 차는 몫 — 같이 걷는 편이 빠르다(가만히 있으면 차지 않는다). 박자 맞춘 타 아홉 남짓.
pub const HAND_ALONE: f32 = 0.6;
/// 동행 콩이가 둑 허리 끝의 디딤돌 자리로 앉으러 가는 거리(같은 높이에서, 0378).
pub const KONGI_PARK_R: f32 = 56.0;

// ── 2장 T1 걷는 지도·P5 자라는 지도(systems.md S2·S11 T1 · 0332) ──
/// 지도 위 걸음(px/s). 이웃한 자리 사이가 길 200px 남짓이라 4초쯤 — 40(5초)은 ◆4에서 "좀 느림"(0379).
pub const ATLAS_SPEED: f32 = 50.0;
/// 서두르기(확인 버튼을 쥐고 걷기·짚어 가는 길)의 배수 — 이웃한 자리 사이 2초쯤(0379).
pub const ATLAS_HURRY: f32 = 2.0;
/// 길 띠의 반폭(px): 발밑이 길의 가운데 선에서 이만큼 안이면 걷는다. 그림의 띠는 이보다 조금 좁다.
pub const ATLAS_BAND: f32 = 6.0;
/// 자리 그림의 걸을 수 있는 둘레·들어가기를 묻는 거리(px).
pub const ATLAS_SITE_R: f32 = 13.0;
/// 걷는 지도에서 손가락으로 자리를 짚었다고 볼 거리(px, 0343) — 손가락은 커서보다 굵다.
pub const ATLAS_TAP_R: f32 = 28.0;
/// 걷는 지도 둘러보기(사장 2026-12-09 "지도 화면에서 스크롤 되지 않는것도 불편해"): 오른쪽 스틱으로 미는 빠르기(px/초)·
/// 휠 한 칸·다시 걸으면 걷는 이에게 돌아오는 빠르기(1/초).
pub const ATLAS_LOOK_SPEED: f32 = 180.0;
pub const ATLAS_LOOK_WHEEL: f32 = 24.0;
pub const ATLAS_LOOK_RETURN: f32 = 6.0;
/// 포포가 지나온 길을 따라 뒤에 서는 거리(px).
pub const ATLAS_POPO_GAP: f32 = 20.0;
/// 떠내려가는 가지의 빠르기(px/s)와 한 번 흘러간 뒤 다음 가지까지 쉬는 시간(초).
pub const ATLAS_DRIFT_SPEED: f32 = 14.0;
pub const ATLAS_DRIFT_REST: f32 = 3.0;

// ── 2장 언덕 잡몹(M4-3, `regions.md` 잡몹 표 · 0348) ──
/// 풍뎅이의 앞(등껍질이 막는 쪽): 몸이 보는 쪽과 플레이어 쪽의 cos가 이보다 크면 앞 — 0.5 = 양옆 60°씩, 앞 120°.
pub const BEETLE_FRONT_COS: f32 = 0.5;
/// 받아치거나 벽에 박으면 뒤집혀 버둥대는 시간(초, 명세 2초)과 그동안 배에 받는 피해 배율.
pub const BEETLE_FLIP: f32 = 2.0;
pub const BEETLE_BELLY_MUL: i32 = 2;
/// 작은 거미가 줄에 닿은 플레이어를 느끼는 거리(px). 줄 셋이 거미 둘레 이 안에 놓인다.
pub const SPIDER_SENSE_R: f32 = 56.0;
/// 물방개(M5-3): 잠겨 헤엄치는 빠르기(px/s — 땅의 걸음 `DIVING_BEETLE.speed`보다 훨씬 빠르다)와
/// 잠긴 뒤 다시 솟을 수 있기까지(초 — 물에 들자마자 또 솟지 않게, 땅에서 물로 돌아가는 동안과 합쳐 한 번의 틈).
pub const DIVER_SWIM_SPEED: f32 = 58.0;
pub const DIVER_UNDER_MIN: f32 = 1.2;
/// 물속의 물방개 위를 친 타가 닿는 덤 둘레(px, 물 위로 보이는 등보다 조금 넓게)와,
/// 강타·솟구치기로 물을 쳐 끌어냈을 때 뒤집혀 버둥대는 시간(초 — 그 뒤 `rest`만큼 더 쉬고 물로 간다).
pub const DIVER_SPLASH_R: f32 = 4.0;
pub const DIVER_FLUSHED: f32 = 1.6;
/// 거미 곁의 줄 자리(거미에서, px): 풀 사이에 걸린 세 매듭.
pub const SPIDER_WEB_AT: [(f32, f32); 3] = [(-20.0, 2.0), (20.0, 2.0), (0.0, 18.0)];
/// 호박벌이 꽃 둘레를 도는 반지름(px)·각속도(rad/s).
pub const BEE_ORBIT_R: f32 = 18.0;
pub const BEE_ORBIT_SPEED: f32 = 1.8;
/// 돌진 끝에 꽃줄기에 박혀 어질어질한 시간(초, 명세 1.5초).
pub const BEE_STUCK: f32 = 1.5;
/// 꽃가루 구름: 반지름(px)·머무는 시간(초). 안에 있으면 적은 플레이어를 못 보고, 안의 적은 흐리게 그린다.
pub const POLLEN_R: f32 = 26.0;
pub const POLLEN_TIME: f32 = 5.0;

// ── 2장 수관 마을 잡몹(0385, `regions.md` 수관 마을 적 표) ──
/// 송충이: 천장에 매달려 자는 높이(px, 그림만 — 실이 그 위로 화면 밖까지)·떨어지기 시작하는 거리(px)·떨어지는 시간(초).
/// 떨어지는 동안은 안 맞고 안 아프다(`Enemy::arriving`) — 내려앉을 자리의 그림자가 커진다.
pub const CATER_HANG: f32 = 34.0;
pub const CATER_DROP_NEAR: f32 = 40.0;
pub const CATER_DROP_TIME: f32 = 0.45;
/// 말벌: 벽에 박은 침이 박혀 있는 시간(초 — 그동안 땅에 있다)과, 한 말벌이 찌른 뒤 다음 말벌이 겨누기까지의 틈(초, "셋이 번갈아").
pub const WASP_STUCK: f32 = 1.4;
pub const WASP_TURN_GAP: f32 = 0.5;
/// 말벌 하나가 깨면 이 둘레(px)의 자는 말벌도 함께 깬다(한 무리).
pub const WASP_RALLY: f32 = 96.0;
/// 하늘소: 돌아서는 빠르기(rad/s — 느려서 옆·뒤로 돌아 들 수 있다), 뒤(약점)의 cos(몸이 보는 쪽과 친 자리 쪽이
/// 이보다 작으면 뒤 — -0.3 = 뒤쪽 약 145°), 뒤에서 친 피해 배율, 머리로 민 플레이어의 밀림 빠르기
/// (px/s — 마찰 `KNOCKBACK_FRICTION` 9로 약 48px = 3칸).
pub const LONGHORN_TURN: f32 = 1.6;
pub const LONGHORN_REAR_COS: f32 = -0.3;
pub const LONGHORN_REAR_MUL: i32 = 2;
pub const LONGHORN_SHOVE: f32 = 430.0;
// --- 잊힌 정원 잡몹(0422, `regions.md` 4 "적") ---
/// 민달팽이의 끈끈한 자국: 한 방울 반지름(px — 판정·그림), 남는 시간(초, 명세 "6초"), 방울 사이(px — 이만큼 기어가면 새 방울),
/// 밟고 벗어난 뒤에도 발에 붙어 느린 시간(초 — 그물 `WEB_STICK`보다 짧게: 자국은 흔하고 얇다).
pub const SLIME_R: f32 = 5.0;
pub const SLIME_TIME: f32 = 6.0;
pub const SLIME_GAP: f32 = 7.0;
pub const SLIME_STICK: f32 = 0.35;
/// 덩굴 덫: 닿는 둘레(px), 감겨 손을 못 쓰는 시간(초 — 흰 실 매듭 `wrap_mul`이 줄인다), 한 번 감은 뒤 다시 감기까지(초 — 그동안 걸어 나간다),
/// 감을 때 덫 가운데로 끌어당기는 몫(0..1).
pub const SNARE_R: f32 = 7.0;
pub const SNARE_LOCK: f32 = 0.8;
pub const SNARE_REARM: f32 = 2.2;
pub const SNARE_PULL: f32 = 0.5;
/// 덩굴 덫이 볕에서 다 서기까지·그늘에서 다 눕기까지(초): 눕기는 빠르게 — 가림막을 치면 곧 지나갈 수 있다(명세 "그늘이 되면 눕는다").
pub const SNARE_RISE: f32 = 3.0;
pub const SNARE_FALL: f32 = 0.8;
/// 덫에 감기는 순간의 화면 흔들림.
pub const SNARE_TRAUMA: f32 = 0.15;
/// 사마귀: 첫 베기 뒤 둘째 베기 예고가 남는 몫(뒤쥐 `SHREW_REAIM`처럼 — 예고 0.56초의 절반 0.28초 + 첫 베기 0.12초 = 두 띠가
/// 0.4초 사이, 명세), 둘째 베기 뒤 뒷걸음 빠르기(px/s)·시간(초)·뒷걸음 끝의 쉼(초), 뒷걸음하다 벽에 박힌 멈칫(초).
pub const MANTIS_REAIM: f32 = 0.5;
pub const MANTIS_BACK_SPEED: f32 = 150.0;
pub const MANTIS_BACK_TIME: f32 = 0.32;
pub const MANTIS_BACK_REST: f32 = 0.7;
pub const MANTIS_WALL_STUN: f32 = 1.1;
// --- 나루의 밤(0364) ---
/// 밤의 어둠 짙기·플레이어 둘레 빛 반지름(px): 물길 굴(0.56·114)보다 조금 옅게 — 밤이지 굴이 아니다, 모닥불과 달빛.
pub const NIGHT_DARK: f32 = 0.5;
pub const NIGHT_R: f32 = 120.0;
/// 밤의 그늘빛(어둠 지도를 채우는 색): 검정이 아니라 푸른 밤.
pub const NIGHT_SHADE: (f32, f32, f32) = (0.012, 0.022, 0.075);
/// 들판에서 밤이 오고 가는 데 걸리는 시간(초). 장면 속 밤은 `Step::Night`가 따로.
pub const NIGHT_FADE: f32 = 2.5;
// --- 윗마을의 방울(C-8, 0414) ---
/// 나들이에서 길머리로 돌아와 방울이 울리기까지(초) — 건너오는 어둠이 걷힌 뒤에 들린다.
pub const BELL_DELAY: f32 = 0.9;
/// 친 방울이 흔들리다 멎기까지(초) · 흔들림 폭(px, 처음).
pub const BELL_SWING: f32 = 1.4;
pub const BELL_SWAY: f32 = 2.0;
/// 떠내려가는 배(트인 강) 위의 밤 짙기 몫(0380): 달빛 — 흐르는 물·강가가 보여야 배가 가는 줄 안다.
pub const DRIFT_MOON: f32 = 0.45;

// ── 나루의 밤 둘째 토막: 떠내려가는 배(T4 — `docs/chapter-2/systems.md` T4 "12×6칸, 90초" · `regions.md` ferry "버팀 5", 0365) ──
/// 배 위 짐의 버팀 칸(`regions.md` ferry ② "버팀 5").
pub const BOAT_STURDY: u8 = 5;
/// 섬에 닿기까지(T4 "90초"). 무리를 다 잡아도 배는 이 시간을 다 간다.
pub const BOAT_TIME: f32 = 90.0;
/// 물결: (몇 초 뒤, 몇 마리, 그 가운데 털기 몇). 땅 위 지키기(45초에 셋)와 같은 숨 — 15~18초마다 하나, 통나무가 사이를 메운다.
pub const BOAT_WAVES: [(f32, usize, usize); 5] = [
    (0.0, 3, 1),
    (16.0, 3, 1),
    (34.0, 4, 2),
    (52.0, 3, 1),
    (70.0, 4, 2),
];
/// 첫 통나무는 싸움이 시작되고 이만큼 뒤(첫 물결을 먼저 보게).
pub const LOG_FIRST: f32 = 7.0;
/// 통나무 사이(초). 땅 위 위험물(돌·덤불)처럼 "늘 하나는 눈에" — 예고 + 지나가기 ≈ 3초, 그 두 배 남짓.
pub const LOG_EVERY: f32 = 6.5;
/// 예고 띠(흐르는 쪽 가장자리에서 배를 가로질러): 이 시간 동안 차고 `TELE_FULL_HOLD` 남긴 채 다 찬다(0327).
pub const LOG_WARN: f32 = 1.4;
/// 통나무가 배를 가로지르는 빠르기(px/s): 배 너비 192px을 1.3초 남짓.
pub const LOG_SPEED: f32 = 150.0;
/// 통나무 몸의 반 길이(가로)·반 두께(세로). 맞기 판정은 몸 네모 + 몸 반지름.
pub const LOG_HALF_LEN: f32 = 14.0;
pub const LOG_HALF_THICK: f32 = 5.0;
/// 통나무에 맞으면 흐르는 쪽(서쪽)으로 밀린다.
pub const LOG_KNOCK: f32 = 170.0;
/// 통나무가 적을 치는 피해·밀림·멈칫(돌과 같은 꼴 — 무리를 통나무 줄로 끄는 수).
pub const LOG_ENEMY_DAMAGE: i32 = 2;
pub const LOG_ENEMY_KNOCK: f32 = 160.0;
pub const LOG_ENEMY_STUN: f32 = 0.6;
/// 통나무 줄은 짐 가운데에서 이만큼 넘게 떨어진 가로줄만(짐을 치지 않는다 — 짐 바로 위아래 줄은 들어간다:
/// 짐을 파헤치는 털기가 통나무에 쓸리는 수, 0365).
pub const LOG_CARGO_CLEAR: f32 = 12.0;
/// 섬에 닿기 이만큼 전부터는 새 통나무가 오지 않는다(닿는 장면이 깨끗하게).
pub const LOG_QUIET_END: f32 = 4.0;

// ── 수관 마을 새 승강대: 오르는 바구니(T4 — `docs/chapter-2/systems.md` T4 "8×6칸, 60초" · `regions.md` lift "말벌 떼 물결 둘", 0411) ──
/// 수수가 감는 줄의 버팀(C-6 "줄을 둘로 걸어. 하나가 가면 하나가 잡게" — 두 줄 + 잡아 주는 줄).
pub const LIFT_STURDY: u8 = 3;
/// 꼭대기에 닿기까지(T4 "60초"). 무리를 다 잡아도 바구니는 이 시간을 다 오른다.
pub const LIFT_TIME: f32 = 60.0;
/// 물결 둘(`regions.md` "말벌 떼 물결 둘"): (몇 초 뒤, 몇 마리, 그 가운데 털기 몇). 털기는 곁가지에서 실을 타고 떨어지는
/// 송충이(줄을 갉는다), 나머지는 말벌. 배(15~18초마다)보다 성기고 크다 — 사이는 곁가지가 메운다.
pub const LIFT_WAVES: [(f32, usize, usize); 2] = [(0.0, 4, 1), (26.0, 5, 2)];
/// 둘레가 흘러내리는 빠르기(px/s, 그림만): 바구니가 오르는 빠르기.
pub const LIFT_RISE: f32 = 36.0;
/// 첫 곁가지는 싸움이 시작되고 이만큼 뒤(첫 물결을 먼저 보게).
pub const TWIG_FIRST: f32 = 6.0;
/// 곁가지 사이(초). 배의 통나무(6.5초)보다 조금 잦다 — 바구니가 작아 한 번에 쓸리는 길이 짧다.
pub const TWIG_EVERY: f32 = 5.0;
/// 예고 띠(위 가장자리에서 바구니를 세로로): 통나무와 같은 숨(`LOG_WARN`).
pub const TWIG_WARN: f32 = LOG_WARN;
/// 곁가지가 바구니를 쓸고 내려가는 빠르기(px/s): 바구니 높이 96px을 0.7초 남짓.
pub const TWIG_SPEED: f32 = 130.0;
/// 곁가지 몸의 반 너비(가로)·반 두께(세로). 맞기 판정은 몸 네모 + 몸 반지름.
pub const TWIG_HALF_W: f32 = 12.0;
pub const TWIG_HALF_H: f32 = 5.0;
/// 곁가지에 맞으면 아래로 밀린다(바구니 가장자리 쪽 — 떨어져도 다치지 않고 올라온다).
pub const TWIG_KNOCK: f32 = 150.0;
/// 수수가 앉은 세로줄은 곁가지가 오지 않는다(줄을 감는 자리).
pub const TWIG_SUSU_CLEAR: f32 = 10.0;
/// 꼭대기에 닿기 이만큼 전부터는 새 곁가지가 오지 않는다.
pub const TWIG_QUIET_END: f32 = 4.0;

// 수위(0370, `systems.md` S5 "물목을 치면 그 묶음이 2초에 걸쳐 바뀐다 … 바뀌기 전에 물결이 인다").
/// 물목을 친 뒤 묶음이 다 바뀌기까지(초).
pub const SLUICE_TURN: f32 = 2.0;
/// 그 가운데 처음 이만큼은 물결만 인다(예고) — 그 뒤 물이 오르내린다. 차오르는 묶음은 이때부터 막는다.
pub const SLUICE_WARN: f32 = 0.5;
/// 물목 빗장의 맞는 반지름(px)과 몸으로 막는 네모 반 너비.
pub const LATCH_R: f32 = 8.0;
pub const LATCH_HALF: (f32, f32) = (9.0, 3.0);
/// 차오르는 물에서 밀려나 설 마른 칸을 찾는 거리(칸).
pub const SLUICE_PUSH_CELLS: i32 = 6;

// 볕과 자람(0415, `systems.md` S5 "볕과 자람" — 잊힌 정원).
/// 볕 든 덩굴씨가 다 자라기까지·그늘의 덩굴이 다 시들기까지(초). 길은 다 자란 뒤부터 다 시들 때까지 밟히고,
/// 벽은 다 자란 뒤부터 다 시들 때까지 막는다 — 그늘이 지고도 4초는 건널 수 있다.
pub const VINE_GROW: f32 = 4.0;
pub const VINE_WITHER: f32 = 4.0;
/// 펴진 가림막이 그늘을 드리우는 칸(가림막 칸에서 가로 `.0`..=`.1`, 세로 `.2`..=`.3` — 해가 왼쪽 위라 오른쪽 아래로).
pub const SCREEN_SHADE: (i32, i32, i32, i32) = (0, 2, 1, 3);
/// 가림막을 접고 펴는 몸짓(초, 그림).
pub const SCREEN_TURN: f32 = 0.35;
/// 가림막의 맞는 반지름(px)과 기둥 발이 막는 네모 반 너비.
pub const SCREEN_R: f32 = 9.0;
pub const SCREEN_HALF: (f32, f32) = (10.0, 3.0);

// 나루의 밤 셋째 토막 — 섬의 솟는 구멍(0366, `regions.md` `ferry` ③ "물이 솟는 구멍 셋을 쳐서 막는다(버티기, 다 막으면 끝)").
/// 구멍 하나를 막는 데 드는 흙(타 하나 = 1, 강타·솟구치기·드릴·여는 타 = 2). 평타 이음 셋이면 한 구멍 — 한 번 다가가 다 메운다.
pub const SEEP_FILL: u8 = 3;
/// 구멍의 맞는 둘레(타의 모양이 이 원에 닿으면 메운다).
pub const SEEP_HOLE_R: f32 = 7.0;
/// 섬에 들어 이만큼 가까워지면 구멍이 열린다(섬에 내린 자리에서 다 닿는다).
pub const SEEP_START_R: f32 = 96.0;
/// 구멍마다 물것이 솟는 첫 때와 사이(구멍 차례마다 `SEEP_SPAWN_STAGGER`씩 늦게) — 막을수록 덜 온다(끝이 있는 솟음, KB room-variety).
pub const SEEP_SPAWN_FIRST: f32 = 3.0;
pub const SEEP_SPAWN_EVERY: f32 = 7.0;
pub const SEEP_SPAWN_STAGGER: f32 = 2.3;
/// 구멍에서 솟은 것이 한꺼번에 이만큼 넘게 살아 있으면 더 솟지 않는다.
pub const SEEP_MAX_FOES: usize = 4;
/// 물기둥: 열린 구멍은 이만큼마다 솟구친다 — `SEEP_GUSH_WARN` 동안 둘레가 차오르고(원판 + X = 피한다, 0187), 다 차면
/// `SEEP_GUSH_R` 안을 친다(피해 1, 밀림). 구멍마다 `SEEP_GUSH_STAGGER`씩 어긋나 셋이 한꺼번에 솟지 않는다.
pub const SEEP_GUSH_EVERY: f32 = 4.8;
pub const SEEP_GUSH_WARN: f32 = 1.1;
pub const SEEP_GUSH_STAGGER: f32 = 1.6;
pub const SEEP_GUSH_R: f32 = 20.0;
pub const SEEP_GUSH_KNOCK: f32 = 150.0;
/// 물기둥이 서 있는 시간(그림).
pub const SEEP_GUSH_SHOW: f32 = 0.45;

// ── 장대로 모는 나룻배(T5, 0367) ──
/// 배의 빠르기: 걷기의 0.8배(명세 T5).
pub const BOAT_SPEED: f32 = PLAYER_SPEED * 0.8;
/// 누른 쪽으로 붙는 빠르기(1/초): 작을수록 미끄러진다. 4면 ¼초쯤에 거의 붙는다 — "조금 미끄러진다".
pub const BOAT_GRIP: f32 = 4.0;
/// 물살이 배를 미는 빠르기(px/초): 걷는 이를 미는 물살(`STREAM_PUSH`)의 0.7 — 거슬러 오를 수는 있되 느리게.
pub const BOAT_CURRENT: f32 = STREAM_PUSH * 0.7;
/// 배 몸의 반 너비·반 높이(px): 긴 배 그림(54×26, 0496)보다 조금 좁게 — 세 칸 물길(48px)을 양쪽 3px 남기고 지난다
/// (옛 두 칸 배는 13 — 두 칸 물길에 같은 여유였다). 그림의 뱃머리·고물 끝은 6px씩 몸 밖이다.
pub const BOAT_HALF: (f32, f32) = (21.0, 7.0);
/// 배에 탄 이들의 자리(0494 → 0496 — 배 한가운데 기준, 뱃머리가 오른쪽일 때. 왼쪽을 보면 x를 뒤집는다): 모는 이 ·
/// 뱃머리의 포포 · 고물의 동행. 자리는 몸 그림의 발밑에서 `BOAT_SIT_FOOT` 위 — 발밑 줄이 앞 뱃전(`art::BOAT_FRONT`)의
/// 윗선 바로 아래에 와야 뱃전이 엉덩이를 가린다(시험 `boat_riders_sit_inside_the_hull`). 뱃전은 가운데가 가장 낮고 양 끝으로
/// 올라가니 끝자리일수록 y가 작다.
pub const BOAT_SEATS: [(f32, f32); 3] = [(0.0, -3.0), (13.0, -6.0), (-14.0, -3.0)];
/// 동행 없이 둘만 탔을 때(모는 이 · 포포): 모는 이가 고물 쪽으로 물러앉아 둘이 배를 나눠 앉는다(본보기 그림).
pub const BOAT_SEATS_PAIR: [(f32, f32); 2] = [(-11.0, -3.0), (10.0, -6.0)];
/// 탄 이의 자리에서 몸 그림의 발밑(맨 아랫줄)까지(px).
pub const BOAT_SIT_FOOT: f32 = 6.0;
/// 앉은 그림이 없는 이(모모·도토·콩이 — 모는 이든 동행이든)는 선 그림을 이만큼 내려 그린다: 다리가 앞 뱃전에 가려져
/// 배 바닥에 앉은 것처럼 읽힌다(그대로면 발이 뱃전 위에 얹혀 배 위에 서 있다).
pub const BOAT_STAND_DROP: f32 = 3.0;
/// 선착 끝에 얹힌 배는 글자 칸 한가운데에서 물 쪽으로 이만큼 내어 그린다(px): 긴 배(0496)의 고물이 선착 끝 풀밭 —
/// 배에 오르려고 서는 자리 — 을 덮지 않게.
pub const BOAT_MOOR_SHIFT: f32 = 8.0;
/// 섬 서쪽 기슭에 얹힌 배의 자리(나루 지도의 `3`에서, px): 긴 배(0496)는 뱃머리만 풀밭 끝에 걸치고 몸은 물 위에 —
/// 배 끝이 내려선 자리(`3`)의 몸에 닿지 않고, 풀밭 끝 칸에 서면 오를 수 있는 거리(`INTERACT_RADIUS` + 8) 안.
pub const BOAT_ISLE_OFF: (f32, f32) = (-40.0, 4.0);
/// 날이 샌 섬에서 미루가 걸터앉는 자리(섬 기슭의 배 자리에서, px): 배 뒤쪽(고물, 물 위) — 뭍 어디에 서도 말 걸기 거리
/// (`INTERACT_RADIUS`) 밖이라 버튼이 늘 배를 잡는다("배에 오르기"). 뱃머리에 앉았을 땐 풀밭 끝에서 미루가 먼저 잡혔다.
pub const BOAT_ISLE_SEAT: (f32, f32) = (-18.0, -2.0);
/// 들어서거나 다시 서는 자리 곁에 따라온 이를 세울 때(`World::arrive_beside`, 0498): 그 몸이 설 수 있는지 보는 반지름 ·
/// 먼저 선 이와 띄울 거리.
pub const ARRIVE_BODY: f32 = 5.0;
pub const ARRIVE_APART: f32 = 12.0;
/// 기슭에 부딪으면 되튀는 몫·부딪힘으로 치는 빠르기.
pub const BOAT_BOUNCE: f32 = 0.25;
pub const BOAT_BUMP: f32 = 30.0;
/// 배 댈 곳에 이만큼 다가가면 내릴 수 있다(px).
pub const DOCK_REACH: f32 = 26.0;
/// 배 곁 이만큼이면 탈 수 있다(px) — 내린 땅에서 배까지(두 칸)보다 넉넉히.
pub const BOARD_REACH: f32 = 40.0;
/// 줄을 당겨 부른 배(미루의 배웅, 0472): 오는 빠르기(px/초)·이만큼 앞에서부터 온다(px — 그보다 먼 길은 건너뛴다).
pub const BOAT_CALL_SPEED: f32 = 150.0;
pub const BOAT_CALL_FAR: f32 = 210.0;
