//! 무브셋: 무기마다 다른 콤보를 데이터로. 플레이어 코드는 이 표만 읽는다.
//!
//! 규칙(docs/decisions/0009): 마지막 타가 가장 강하고 느리다. 굴파기(회피)는 각 타의 `dodge_cancel_after` 뒤에
//! 스윙을 끊을 수 있어 후딜레이를 취소하고 다음 콤보로 섞는다. 공격 입력은 활성 구간이 끝난 뒤 다음 타로 이어진다.
//! 어떤 캐릭터가 어떤 무기를 쓰는지는 equipment.rs(docs/decisions/0011). 새 무기는 여기에 `Moveset` 하나 + 장비 표 한 줄.

use macroquad::color::Color;

use crate::tuning as t;

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    /// 스윙 길이.
    pub swing: f32,
    /// 히트박스 활성 구간 (시작, 끝).
    pub active: (f32, f32),
    /// 스윙 뒤 추가 경직.
    pub recovery: f32,
    pub damage: i32,
    pub knockback: f32,
    pub stun: f32,
    pub hitstop: f32,
    pub shake: f32,
    /// 전방 반원 반지름.
    pub range: f32,
    /// 스윙 시작 시 전진.
    pub lunge: f32,
    /// 이 시간 뒤부터 굴파기로 끊을 수 있다. 0 = 언제나.
    pub dodge_cancel_after: f32,
    /// 맞은 적에게 거는 독(초). 0 = 없음. 독은 POISON_TICK마다 1씩 깎는다.
    pub poison: f32,
    /// 맞은 적에게 붙는 도꼬마리(초, 0358). 0 = 없음.
    pub burr: f32,
    /// 던지기(도토, 0195): 활성 구간 첫 틱에 탄을 낸다. `range`는 그때 손앞의 짧은 판정(받아치기·탄 베기)만 —
    /// 적은 손으로 때리지 않고 탄이 맞힌다. `Throw::None`이면 보통 근접 타.
    pub throw: Throw,
    /// 활성 구간 첫 틱에 발 앞에 가시 덤불을 남긴다(가시덩굴 각반, 0246). 밟은 적이 찔린다.
    pub thorns: bool,
    /// 등딱지에 튕기지 않고 연다(조약돌 덧신의 마무리 타, 0246).
    pub crush: bool,
    /// 활성 구간 첫 틱에 머리 앞에서 땅을 울린다(콩이 고유 재주 "울리는 머리", 0372 — `with_signature`만 켠다).
    pub quake: bool,
}

/// 던지는 탄(0195). 한 번에 `count`개를 `spread`(라디안) 간격의 부채꼴로. 탄은 `reach`(px)를 날면 떨어진다.
/// `splash` > 0이면 맞거나 떨어진 자리에서 그 반지름만큼 둘레를 친다(큰 도토리).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Throw {
    None,
    Shot {
        count: u8,
        spread: f32,
        speed: f32,
        reach: f32,
        radius: f32,
        splash: f32,
        /// 벽에 튕기는 횟수(솔방울, 0246).
        bounce: u8,
        /// 멈추는 자리(적·벽)에서 작은 조각으로 갈라지는 수(호두, 0246).
        split: u8,
        /// 멈추는 자리에 가시를 남긴다(밤송이, 0246).
        thorns: bool,
        /// 해바라기씨(0266): 작고 빠른 씨앗 그림. 판정은 다른 탄과 같다.
        seed: bool,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Moveset {
    pub hits: &'static [Hit],
    /// 스윙이 끝난 뒤 다음 타 입력이 유효한 시간.
    pub combo_window: f32,
    /// 공격 중 이동 속도 배율.
    pub move_factor: f32,
    /// 발톱 자국 색.
    pub mark: Color,
    /// 박자 창 배율(꽃잎 발목끈은 넓다, 0246).
    pub beat_window: f32,
    /// 박자에 맞춘 타가 게이지를 채우는 배율(0246).
    pub beat_sp: f32,
    /// 박자 길이(초, 0267): 다음 타의 박자는 스윙 시작부터 이만큼(스윙·후딜레이가 더 길면 그 끝). 무기의 무게를 따른다 —
    /// 가벼움 `BEAT_LIGHT`·보통 `BEAT_PERIOD`·던지기 `BEAT_THROW`·무거움 `BEAT_HEAVY`. 예전엔 모두 0.42초라 연타는 박자보다
    /// 빠를 수 없어서 "가볍고 빠른 4연타"가 빠르지 않고 약하기만 했다.
    pub beat: f32,
    /// 무기의 솜씨(0452): 타 하나의 수치로 못 적는 것 — 마무리가 집어 끌어당기기·맞으면 미끄러져 다른 적을 치기·탄이 한 번 튀어 다음 적까지.
    pub knack: Knack,
}

/// 무기의 솜씨(0452, 물가 숲 굴의 무기). 월드가 맞힌 순간에 본다(`World::resolve_strike`·`Player::throw_shots`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Knack {
    None,
    /// 가재 집게: 마무리·강타에 맞은 적을 플레이어 앞까지 끌어당긴다(보스 빼고) — 다음 콤보가 바로 닿는다.
    Pull,
    /// 말조개 투구: 모든 박치기가 맞은 적을 미끄러뜨린다 — 날아가는 동안 부딪는 적을 친다(모모의 볼링 0267과 같은 길).
    Slide,
    /// 물수제비 돌: 탄이 처음 맞은 적에서 튀어 멈추지 않고 날아가 다음 적을 친다(`SKIP_PASSES`번).
    Skip,
    /// 말벌 침 발톱(0458): 적이 보는 쪽의 반대(등)에서 친 손 타격은 `STING_REAR_MUL`배.
    Rear,
    /// 휘는 가지 각반(0458): 차기가 맞으면 플레이어가 맞은 쪽 반대로 튕겨 물러난다(`REBOUND_*`) — 치고 빠지기.
    Rebound,
    /// 단풍 씨앗(0458): 탄이 닿는 거리 끝에서 맴돌며 떠 있다(`SAMARA_*`).
    Hover,
    /// 하늘소 뿔 투구(0458): 마무리·강타가 맞은 적을 머리 너머 등 뒤로 넘긴다(보스 빼고, 등 뒤가 벽이면 그냥 민다 — `HORN_TOSS_GAP`·`HORN_TOSS_KEEP`).
    Toss,
    /// 사마귀 낫 발톱(0463): 손 타격이 맞으면 `SCYTHE_ECHO`초 뒤 둘째 날이 같은 적을 한 번 더 벤다.
    Echo,
    /// 끈끈이 덧신(0463): 마무리·강타가 맞힌 적 밑에 적만 느려지는 끈끈이 자국(`GOO_*`).
    Goo,
    /// 진흙 덩이(0463): 탄이 포물선으로 날아 적을 넘고 끝에서 터진다(`CLOD_*` — 튀김 `splash`).
    Lob,
    /// 도토리 깍정이 투구(0463): 마무리·강타가 맞으면 둘레의 다른 적을 바깥으로 밀고 세운다(`RING_*`).
    Ring,
}

impl Moveset {
    pub fn last(&self) -> usize {
        self.hits.len() - 1
    }

    /// 강공격(0161): 누르고 있다가 떼면. 마지막 타를 바탕으로 더 세고 넓고 조금 느리다.
    pub fn heavy(&self) -> Hit {
        heavy_of(self.hits[self.last()])
    }
}

/// 강공격 수치(0161 → 0168): 마지막 타에서 — 피해는 마지막 타 + 1(3 이상), 반지름 1.3배, 넉백 1.7배(벽 쿵이 노림수가 된다),
/// 경직 +0.5, 멈춤·흔들림 한 단 위, 스윙·후딜레이 조금 더 길고, 활성 구간이 끝나야 굴파기로 끊는다. 무기마다 따로 적지 않는다.
/// 같은 시간의 콤보(피해 4)보다 약하면 아무도 안 쓴다(0166).
/// 강타 활성 시작(초): 0 — 뗀 다음 틱에 판정(0189).
const HEAVY_ACTIVE_START: f32 = 0.0;

pub fn heavy_of(last: Hit) -> Hit {
    Hit {
        swing: last.swing + 0.06,
        // 떼는 순간 나간다(0189): 모으기가 이미 준비 동작이라, 마무리 타의 0.05초 준비를 또 기다리면 늦게 느껴졌다.
        active: (
            HEAVY_ACTIVE_START,
            HEAVY_ACTIVE_START + (last.active.1 - last.active.0) + 0.03,
        ),
        recovery: last.recovery + 0.08,
        damage: (last.damage + 1).max(3),
        knockback: last.knockback * 1.7,
        stun: last.stun + 0.5,
        hitstop: last.hitstop + 0.07,
        shake: last.shake + 0.2,
        range: last.range * 1.3,
        lunge: last.lunge + 10.0,
        dodge_cancel_after: HEAVY_ACTIVE_START + (last.active.1 - last.active.0) + 0.03,
        poison: last.poison,
        burr: last.burr,
        thorns: last.thorns,
        crush: last.crush,
        quake: last.quake,
        // 던지는 무기의 강타는 큰 도토리 하나(0195): 느리고 크게 날아가 맞은 자리에서 튄다.
        throw: match last.throw {
            Throw::None => Throw::None,
            Throw::Shot {
                speed,
                reach,
                radius,
                bounce,
                split,
                thorns,
                seed,
                ..
            } => Throw::Shot {
                count: 1,
                spread: 0.0,
                speed: speed * t::BIG_ACORN_SPEED,
                reach: reach * t::BIG_ACORN_REACH,
                radius: radius * t::BIG_ACORN_SIZE,
                splash: t::BIG_ACORN_SPLASH,
                bounce,
                split,
                thorns,
                seed,
            },
        },
    }
}

const BASE: Hit = Hit {
    swing: 0.12,
    active: (0.02, 0.08),
    recovery: 0.0,
    damage: 1,
    knockback: 90.0,
    stun: 0.15,
    hitstop: 0.08,
    shake: 0.15,
    range: t::CLAW_RANGE,
    lunge: t::CLAW_LUNGE,
    dodge_cancel_after: 0.0,
    poison: 0.0,
    burr: 0.0,
    throw: Throw::None,
    thorns: false,
    crush: false,
    quake: false,
};

const fn claw(i: usize) -> Hit {
    Hit {
        swing: t::CLAW_SWING_TIME[i],
        active: t::CLAW_ACTIVE[i],
        recovery: t::CLAW_RECOVERY[i],
        damage: t::CLAW_DAMAGE[i],
        knockback: t::CLAW_KNOCKBACK[i],
        stun: t::CLAW_STUN[i],
        hitstop: t::CLAW_HITSTOP[i],
        shake: t::CLAW_SHAKE[i],
        ..BASE
    }
}

/// 새싹 발톱(가벼움): 4연타, 짧고 빠르다. 한 방은 약하지만 끊김 없이 이어진다.
pub static SPROUT: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.09,
            active: (0.015, 0.06),
            knockback: 55.0,
            stun: 0.10,
            hitstop: 0.05,
            shake: 0.08,
            range: 14.4,
            lunge: 32.0,
            ..BASE
        },
        Hit {
            swing: 0.09,
            active: (0.015, 0.06),
            knockback: 55.0,
            stun: 0.10,
            hitstop: 0.05,
            shake: 0.08,
            range: 14.4,
            lunge: 32.0,
            ..BASE
        },
        Hit {
            swing: 0.09,
            active: (0.015, 0.06),
            knockback: 55.0,
            stun: 0.10,
            hitstop: 0.05,
            shake: 0.08,
            range: 14.4,
            lunge: 32.0,
            ..BASE
        },
        Hit {
            swing: 0.16,
            active: (0.04, 0.11),
            recovery: 0.08,
            // 마무리 타 넉백을 두더지 발톱과 같은 비율로 올림(0090, 예전 150).
            knockback: 205.0,
            stun: 0.35,
            hitstop: 0.11,
            shake: 0.36,
            range: 15.6,
            lunge: 50.0,
            ..BASE
        },
    ],
    combo_window: 0.28,
    move_factor: 0.6,
    mark: Color::new(0.80, 0.98, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_LIGHT,
    knack: Knack::None,
};

/// 두더지 발톱(기본): 1·2타 빠름, 3타 느리고 묵직. 언제든 굴파기로 끊는다.
pub static CLAWS: Moveset = Moveset {
    hits: &[claw(0), claw(1), claw(2)],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: t::CLAW_MOVE_FACTOR,
    mark: Color::new(0.97, 0.93, 0.85, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 모모의 뒷발(0056): 앞발 톡톡 둘 + 몸을 돌려 뒷발 차기(보스 모모의 차기). 마지막 타가 멀리 밀친다.
pub static KICKS: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.11,
            active: (0.02, 0.07),
            knockback: 80.0,
            stun: 0.14,
            range: 15.6,
            lunge: 30.0,
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 95.0,
            stun: 0.16,
            range: 16.8,
            lunge: 36.0,
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.10, 0.17),
            recovery: 0.12,
            damage: 2,
            // 0090: 예전 260.
            knockback: 340.0,
            stun: 0.48,
            hitstop: 0.14,
            shake: 0.55,
            range: 20.4,
            lunge: 22.0,
            dodge_cancel_after: 0.17,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.5,
    mark: Color::new(1.0, 0.82, 0.88, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 도토의 던지기(0195): 1·2타는 곧게 하나, 3타는 부채꼴 둘(0267: 셋이던 것 — 먼 거리에서 너무 셌다). 손앞의 짧은 판정(`range`)은 받아치기용.
/// 던지는 동안 잘 걷는다(멀리서 싸우는 몸짓). 1·2타는 가볍고(피해 1), 가까운 적은 뒤로 뛰기로 떼어 낸다.
const fn acorn(count: u8, spread: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed: t::ACORN_SPEED,
        reach: t::ACORN_REACH,
        radius: t::ACORN_RADIUS,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

pub static ACORNS: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 50.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: acorn(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 55.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: acorn(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.07, 0.14),
            recovery: 0.10,
            knockback: 120.0,
            stun: 0.25,
            hitstop: 0.07,
            shake: 0.22,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.14,
            throw: acorn(2, t::ACORN_FAN_SPREAD),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.65,
    mark: Color::new(0.86, 0.62, 0.32, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::None,
};

/// 바위 발톱(무거움): 2타. 느리고 넓고, 활성 구간이 끝나야 굴파기로 끊는다.
pub static STONE: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.24,
            active: (0.10, 0.18),
            damage: 2,
            knockback: 170.0,
            stun: 0.3,
            hitstop: 0.10,
            shake: 0.3,
            range: 21.6,
            lunge: 55.0,
            dodge_cancel_after: 0.18,
            ..BASE
        },
        Hit {
            swing: 0.36,
            active: (0.16, 0.26),
            recovery: 0.26,
            damage: 3,
            // 0090: 예전 300.
            knockback: 390.0,
            stun: 0.6,
            hitstop: 0.18,
            shake: 0.7,
            range: 24.0,
            lunge: 75.0,
            dodge_cancel_after: 0.26,
            ..BASE
        },
    ],
    combo_window: 0.35,
    move_factor: 0.25,
    mark: Color::new(0.78, 0.76, 0.74, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_HEAVY,
    knack: Knack::None,
};

/// 딱정벌레 발톱(Naïl의 길 무기, 0251): 단단한 날개껍질을 씌운 3연타. 모든 타가 등딱지에 튕기지 않고 연다.
/// 대신 기본 발톱보다 조금 느리고(스윙 ×1.25) 마무리가 덜 민다.
pub static BEETLE: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.03, 0.10),
            crush: true,
            ..claw(0)
        },
        Hit {
            swing: 0.15,
            active: (0.03, 0.10),
            crush: true,
            ..claw(1)
        },
        Hit {
            swing: 0.25,
            active: (0.07, 0.17),
            recovery: 0.16,
            knockback: 260.0,
            crush: true,
            ..claw(2)
        },
    ],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: 0.35,
    mark: Color::new(0.52, 0.74, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::None,
};

/// 독 발톱: 3연타, 한 방은 가볍지만 맞은 적에게 독. 마지막 타는 독이 길다.
pub static VENOM: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.13,
            knockback: 70.0,
            stun: 0.12,
            hitstop: 0.06,
            shake: 0.12,
            lunge: 40.0,
            poison: t::VENOM_POISON,
            ..BASE
        },
        Hit {
            swing: 0.13,
            knockback: 70.0,
            stun: 0.12,
            hitstop: 0.06,
            shake: 0.12,
            lunge: 40.0,
            poison: t::VENOM_POISON,
            ..BASE
        },
        Hit {
            swing: 0.22,
            active: (0.05, 0.14),
            recovery: 0.12,
            knockback: 160.0,
            stun: 0.30,
            hitstop: 0.08,
            shake: 0.30,
            lunge: 45.0,
            poison: t::VENOM_POISON_FINISHER,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.45,
    mark: Color::new(0.62, 0.92, 0.40, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

// ---- 모모·도토 무기 셋씩(0246) -------------------------------------------------

/// 모모 가시덩굴 각반: 가볍고 빠른 4연타. 마무리 차기가 발 앞에 가시 덤불을 남긴다(밟은 적이 찔린다).
pub static BRIAR: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.09,
            active: (0.015, 0.06),
            knockback: 50.0,
            stun: 0.10,
            hitstop: 0.05,
            shake: 0.08,
            range: 15.6,
            lunge: 30.0,
            ..BASE
        },
        Hit {
            swing: 0.09,
            active: (0.015, 0.06),
            knockback: 50.0,
            stun: 0.10,
            hitstop: 0.05,
            shake: 0.08,
            range: 15.6,
            lunge: 30.0,
            ..BASE
        },
        Hit {
            swing: 0.10,
            active: (0.02, 0.07),
            knockback: 60.0,
            stun: 0.12,
            hitstop: 0.05,
            shake: 0.1,
            range: 16.8,
            lunge: 32.0,
            ..BASE
        },
        Hit {
            swing: 0.22,
            active: (0.08, 0.14),
            recovery: 0.10,
            knockback: 230.0,
            stun: 0.35,
            hitstop: 0.11,
            shake: 0.4,
            range: 19.2,
            lunge: 24.0,
            dodge_cancel_after: 0.14,
            thorns: true,
            ..BASE
        },
    ],
    combo_window: 0.28,
    move_factor: 0.55,
    mark: Color::new(0.62, 0.84, 0.46, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_LIGHT,
    knack: Knack::None,
};

/// 모모 조약돌 덧신: 느리고 무거운 2연타. 마무리 차기는 등딱지에 튕기지 않고 연다.
pub static PEBBLE: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.24,
            active: (0.09, 0.16),
            damage: 2,
            knockback: 180.0,
            stun: 0.32,
            hitstop: 0.10,
            shake: 0.32,
            range: 20.4,
            lunge: 40.0,
            dodge_cancel_after: 0.16,
            ..BASE
        },
        Hit {
            swing: 0.36,
            active: (0.15, 0.24),
            recovery: 0.24,
            damage: 3,
            knockback: 400.0,
            stun: 0.6,
            hitstop: 0.18,
            shake: 0.75,
            range: 22.8,
            lunge: 30.0,
            dodge_cancel_after: 0.24,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.36,
    move_factor: 0.25,
    mark: Color::new(0.74, 0.72, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_HEAVY,
    knack: Knack::None,
};

/// 모모 꽃잎 발목끈: 가벼운 3연타. 박자 창이 넓고, 박자에 맞춘 차기가 기를 두 배로 채운다.
pub static PETAL: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.11,
            active: (0.02, 0.07),
            knockback: 70.0,
            stun: 0.12,
            range: 15.6,
            lunge: 28.0,
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 85.0,
            stun: 0.14,
            range: 16.8,
            lunge: 32.0,
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.09, 0.16),
            recovery: 0.10,
            damage: 2,
            knockback: 280.0,
            stun: 0.40,
            hitstop: 0.12,
            shake: 0.45,
            range: 19.2,
            lunge: 22.0,
            dodge_cancel_after: 0.16,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.5,
    mark: Color::new(1.0, 0.72, 0.84, 1.0),
    beat_window: t::PETAL_BEAT_WINDOW,
    beat_sp: t::PETAL_BEAT_SP,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 탄 하나 모양(도토 무기 공용): `acorn`을 바탕으로 속도·사거리·크기·튕김·갈라짐·가시만 바꾼다.
const fn shot(count: u8, spread: f32, speed: f32, reach: f32, radius: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed,
        reach,
        radius,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

const fn bouncing(t: Throw) -> Throw {
    match t {
        Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            split,
            thorns,
            seed,
            ..
        } => Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce: 1,
            split,
            thorns,
            seed,
        },
        Throw::None => Throw::None,
    }
}

/// 해바라기씨 한 알(0266).
const fn seed(count: u8, spread: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed: t::SEED_SPEED,
        reach: t::SEED_REACH,
        radius: t::SEED_RADIUS,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: true,
    }
}

/// 가벼운 던지기 한 타(해바라기씨 1~3타).
const SEED_TOSS: Hit = Hit {
    swing: 0.10,
    active: (0.025, 0.07),
    knockback: 35.0,
    stun: 0.08,
    hitstop: 0.03,
    shake: 0.04,
    range: t::ACORN_HAND,
    lunge: 0.0,
    throw: seed(1, 0.0),
    ..BASE
};

/// 도토 해바라기씨(0266, 수수가 준다): 가벼움. 작은 씨를 세 번 빠르게, 넷째는 둘로 퍼진다(0267). 한 알은 약하다.
/// Naïl의 새싹 발톱·모모의 새싹 짚신과 같은 자리(수수의 가벼운 무기).
pub static SEEDS: Moveset = Moveset {
    hits: &[
        SEED_TOSS,
        SEED_TOSS,
        SEED_TOSS,
        Hit {
            swing: 0.20,
            active: (0.06, 0.12),
            recovery: 0.08,
            knockback: 90.0,
            stun: 0.20,
            hitstop: 0.06,
            shake: 0.18,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.12,
            throw: seed(2, t::ACORN_FAN_SPREAD),
            ..BASE
        },
    ],
    combo_window: 0.28,
    move_factor: 0.7,
    mark: Color::new(0.92, 0.86, 0.50, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_LIGHT_THROW,
    knack: Knack::None,
};

/// 가벼운 차기 한 타(새싹 짚신 1~3타).
const SANDAL_KICK: Hit = Hit {
    swing: 0.09,
    active: (0.015, 0.06),
    knockback: 60.0,
    stun: 0.10,
    hitstop: 0.05,
    shake: 0.08,
    range: 15.0,
    lunge: 26.0,
    ..BASE
};

/// 모모 새싹 짚신(0266, 수수가 새싹 줄기로 엮었다): 가벼움. 차는 동안에도 거의 제 빠르기로 걷고(`move_factor`),
/// 마지막 차기는 멀리 날아든다(`lunge`). 같은 4연타인 가시덩굴 각반(길, 덤불을 남긴다)과 겹치지 않게 기동으로 가른다.
pub static SANDALS: Moveset = Moveset {
    hits: &[
        SANDAL_KICK,
        SANDAL_KICK,
        SANDAL_KICK,
        Hit {
            swing: 0.18,
            active: (0.05, 0.12),
            recovery: 0.08,
            knockback: 230.0,
            stun: 0.35,
            hitstop: 0.11,
            shake: 0.36,
            range: 17.0,
            lunge: 64.0,
            ..BASE
        },
    ],
    combo_window: 0.28,
    move_factor: 0.9,
    mark: Color::new(0.80, 0.98, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_LIGHT,
    knack: Knack::None,
};

/// 도토 솔방울: 가볍고 멀리 난다. 벽에 한 번 튕긴다. 3타는 둘.
pub static PINECONE: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 45.0,
            stun: 0.10,
            hitstop: 0.04,
            shake: 0.05,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: bouncing(shot(1, 0.0, t::PINE_SPEED, t::PINE_REACH, t::ACORN_RADIUS)),
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 50.0,
            stun: 0.10,
            hitstop: 0.04,
            shake: 0.05,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: bouncing(shot(1, 0.0, t::PINE_SPEED, t::PINE_REACH, t::ACORN_RADIUS)),
            ..BASE
        },
        Hit {
            swing: 0.20,
            active: (0.06, 0.12),
            recovery: 0.08,
            knockback: 110.0,
            stun: 0.22,
            hitstop: 0.06,
            shake: 0.18,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.12,
            throw: bouncing(shot(2, 0.16, t::PINE_SPEED, t::PINE_REACH, t::ACORN_RADIUS)),
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.7,
    mark: Color::new(0.62, 0.44, 0.26, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::None,
};

const fn splitting(t: Throw, n: u8) -> Throw {
    match t {
        Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce,
            thorns,
            seed,
            ..
        } => Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce,
            split: n,
            thorns,
            seed,
        },
        Throw::None => Throw::None,
    }
}

/// 도토 호두: 느리고 무겁다(2타). 멈추는 자리(적·벽)에서 작은 조각 셋으로 갈라진다.
pub static WALNUT: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.24,
            active: (0.08, 0.14),
            damage: 2,
            knockback: 120.0,
            stun: 0.25,
            hitstop: 0.08,
            shake: 0.2,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.14,
            throw: splitting(
                shot(1, 0.0, t::WALNUT_SPEED, t::WALNUT_REACH, t::WALNUT_RADIUS),
                3,
            ),
            ..BASE
        },
        Hit {
            swing: 0.32,
            active: (0.12, 0.18),
            recovery: 0.16,
            // 0267: 3 → 2. 멀리서 맞히고 조각까지 튀니 바위 발톱(2·3)보다 한 눈금 아래.
            damage: 2,
            knockback: 220.0,
            stun: 0.45,
            hitstop: 0.12,
            shake: 0.4,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.18,
            throw: splitting(
                shot(1, 0.0, t::WALNUT_SPEED, t::WALNUT_REACH, t::WALNUT_RADIUS),
                3,
            ),
            ..BASE
        },
    ],
    combo_window: 0.36,
    move_factor: 0.5,
    mark: Color::new(0.72, 0.58, 0.40, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_HEAVY,
    knack: Knack::None,
};

const fn spiky(t: Throw) -> Throw {
    match t {
        Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce,
            split,
            seed,
            ..
        } => Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce,
            split,
            thorns: true,
            seed,
        },
        Throw::None => Throw::None,
    }
}

/// 도토 밤송이: 3타. 마무리 둘이 떨어진 자리에 가시를 남긴다(밟은 적이 찔린다).
pub static CHESTNUT: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.16,
            active: (0.04, 0.10),
            knockback: 55.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: shot(1, 0.0, t::ACORN_SPEED, t::ACORN_REACH, t::ACORN_RADIUS),
            ..BASE
        },
        Hit {
            swing: 0.16,
            active: (0.04, 0.10),
            knockback: 60.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: shot(1, 0.0, t::ACORN_SPEED, t::ACORN_REACH, t::ACORN_RADIUS),
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.08, 0.15),
            recovery: 0.10,
            knockback: 125.0,
            stun: 0.25,
            hitstop: 0.07,
            shake: 0.22,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.15,
            throw: spiky(shot(
                2,
                0.22,
                t::ACORN_SPEED,
                t::CHESTNUT_REACH,
                t::ACORN_RADIUS,
            )),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.6,
    mark: Color::new(0.56, 0.36, 0.22, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::None,
};

// ---- 언덕의 무기 셋(0358): 2장 풀뿌리 굴을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다 ----------------------

/// Naïl 잔가지 발톱: 두두네 둥지에서 떨어진 잔가지를 라미의 노란 끈으로 묶었다. 기본 발톱과 같은 3연타인데
/// 가지가 길어 멀리 닿고(`TWIG_RANGE`), 가벼워 덜 민다. 바위 발톱(무거움)·새싹 발톱(빠름)·딱정벌레 발톱(등딱지)과 달리
/// "거리"로 가른다 — 예고를 보고 한 발 물러선 자리에서 닿는다.
pub static TWIG: Moveset = Moveset {
    hits: &[
        Hit {
            range: t::TWIG_RANGE,
            knockback: 70.0,
            lunge: 34.0,
            ..claw(0)
        },
        Hit {
            range: t::TWIG_RANGE,
            knockback: 75.0,
            lunge: 34.0,
            ..claw(1)
        },
        Hit {
            range: t::TWIG_RANGE + 2.0,
            knockback: 190.0,
            lunge: 40.0,
            ..claw(2)
        },
    ],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: t::CLAW_MOVE_FACTOR,
    mark: Color::new(0.98, 0.86, 0.36, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 모모 황새 깃 각반: 바람에 날려 온 흰 깃을 엮었다. 한 방은 가볍지만(피해 1) 모든 차기가 날갯바람처럼 멀리 민다 —
/// 둘러싸였을 때 자리를 연다. 마무리는 여느 뒷발처럼 날려 보낸다(볼링, 0267).
pub static FEATHER: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.12,
            active: (0.02, 0.08),
            knockback: 190.0,
            stun: 0.18,
            hitstop: 0.06,
            shake: 0.14,
            range: 16.8,
            lunge: 28.0,
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 210.0,
            stun: 0.18,
            hitstop: 0.06,
            shake: 0.14,
            range: 18.0,
            lunge: 30.0,
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.09, 0.16),
            recovery: 0.12,
            knockback: 380.0,
            stun: 0.40,
            hitstop: 0.12,
            shake: 0.45,
            range: 21.0,
            lunge: 20.0,
            dodge_cancel_after: 0.16,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.5,
    mark: Color::new(0.96, 0.96, 0.92, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 도꼬마리 한 알(갈고리 가시라 맞으면 붙는다).
const fn burr(count: u8, spread: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed: t::BURR_SPEED,
        reach: t::BURR_REACH,
        radius: t::BURR_RADIUS,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

/// 도토 도꼬마리: 몸에 붙어 따라온 씨. 도토리와 같은 3타(셋째는 둘로 퍼진다)인데, 맞은 적에게 붙어
/// `BURR_TIME`초 동안 그 적의 시간이 느리게 간다(`BURR_SLOW` — 걸음·예고·쉬기 모두). 피해는 늘 1.
pub static BURRS: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 40.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            burr: t::BURR_TIME,
            throw: burr(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 45.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            burr: t::BURR_TIME,
            throw: burr(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.07, 0.14),
            recovery: 0.10,
            knockback: 100.0,
            stun: 0.25,
            hitstop: 0.07,
            shake: 0.20,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.14,
            burr: t::BURR_TIME,
            throw: burr(2, t::ACORN_FAN_SPREAD),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.65,
    mark: Color::new(0.66, 0.62, 0.34, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::None,
};

/// 콩이 나무껍질 투구(0372, 시작 무기): 머리 방패로 들이받는 3타. 몸째 앞으로 나가고(긴 `lunge`), 마무리는 크게 들이받아
/// 등딱지도 연다(`crush` — 단단한 머리, 보스 콩이를 연 것이 솟구치기·드릴이었듯 이제 콩이의 머리가 연다).
pub static BASH: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 120.0,
            stun: 0.2,
            hitstop: 0.08,
            shake: 0.18,
            range: 15.6,
            lunge: 58.0,
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 130.0,
            stun: 0.22,
            hitstop: 0.08,
            shake: 0.18,
            range: 16.8,
            lunge: 62.0,
            ..BASE
        },
        Hit {
            swing: 0.28,
            active: (0.10, 0.18),
            recovery: 0.14,
            damage: 3,
            knockback: 360.0,
            stun: 0.55,
            hitstop: 0.16,
            shake: 0.6,
            range: 19.2,
            lunge: 90.0,
            dodge_cancel_after: 0.18,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.45,
    mark: Color::new(0.84, 0.70, 0.52, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 콩이 새싹 머리띠(수수, 0372): 가벼운 4연타 — 짧게 콕콕, 걸음이 빠르다. 한 번은 약하다.
const BAND_BUTT: Hit = Hit {
    swing: 0.11,
    active: (0.03, 0.08),
    knockback: 80.0,
    stun: 0.14,
    range: 15.0,
    lunge: 40.0,
    ..BASE
};
pub static BAND: Moveset = Moveset {
    hits: &[
        BAND_BUTT,
        BAND_BUTT,
        BAND_BUTT,
        Hit {
            swing: 0.20,
            active: (0.06, 0.13),
            recovery: 0.08,
            damage: 2,
            knockback: 260.0,
            stun: 0.38,
            hitstop: 0.11,
            shake: 0.38,
            range: 17.4,
            lunge: 70.0,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.28,
    move_factor: 0.8,
    mark: Color::new(0.80, 0.98, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_LIGHT,
    knack: Knack::None,
};

/// 콩이 달팽이 투구(길에서, 0372): 모든 타가 멀리 밀어낸다 — 적을 벽까지 보내 떼어 놓는 투구. 조금 느리다.
pub static SNAIL: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.19,
            active: (0.07, 0.13),
            knockback: 240.0,
            stun: 0.26,
            hitstop: 0.09,
            shake: 0.22,
            range: 17.4,
            lunge: 52.0,
            dodge_cancel_after: 0.08,
            ..BASE
        },
        Hit {
            swing: 0.19,
            active: (0.07, 0.13),
            knockback: 260.0,
            stun: 0.28,
            hitstop: 0.09,
            shake: 0.22,
            range: 18.0,
            lunge: 56.0,
            dodge_cancel_after: 0.08,
            ..BASE
        },
        Hit {
            swing: 0.32,
            active: (0.12, 0.20),
            recovery: 0.16,
            damage: 3,
            knockback: 460.0,
            stun: 0.6,
            hitstop: 0.16,
            shake: 0.6,
            range: 20.4,
            lunge: 84.0,
            dodge_cancel_after: 0.20,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.34,
    move_factor: 0.4,
    mark: Color::new(0.78, 0.70, 0.86, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 콩이 돌 투구(Naïl이 준다 — 바위 발톱의 답례, 0372): 느리고 무거운 2연타. 모든 타가 등딱지를 연다.
pub static HELM: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.26,
            active: (0.10, 0.17),
            damage: 2,
            knockback: 200.0,
            stun: 0.34,
            hitstop: 0.11,
            shake: 0.34,
            range: 18.0,
            lunge: 48.0,
            dodge_cancel_after: 0.17,
            crush: true,
            ..BASE
        },
        Hit {
            swing: 0.38,
            active: (0.16, 0.25),
            recovery: 0.24,
            damage: 4,
            knockback: 420.0,
            stun: 0.65,
            hitstop: 0.19,
            shake: 0.8,
            range: 20.4,
            lunge: 70.0,
            dodge_cancel_after: 0.26,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.36,
    move_factor: 0.25,
    mark: Color::new(0.74, 0.72, 0.70, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_HEAVY,
    knack: Knack::None,
};

/// 콩이 버섯갓 투구(저널, 0372): 말랑한 3연타. 박자 창이 넓고, 박자에 맞춘 박치기가 게이지를 두 배로(모모 꽃잎 발목끈과 같은 덤).
pub static CAP: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.13,
            active: (0.04, 0.09),
            knockback: 100.0,
            stun: 0.16,
            range: 15.6,
            lunge: 50.0,
            ..BASE
        },
        Hit {
            swing: 0.13,
            active: (0.04, 0.09),
            knockback: 110.0,
            stun: 0.18,
            range: 16.2,
            lunge: 54.0,
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.09, 0.17),
            recovery: 0.12,
            damage: 2,
            knockback: 320.0,
            stun: 0.45,
            hitstop: 0.13,
            shake: 0.5,
            range: 18.6,
            lunge: 80.0,
            dodge_cancel_after: 0.16,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.5,
    mark: Color::new(0.96, 0.62, 0.52, 1.0),
    beat_window: t::PETAL_BEAT_WINDOW,
    beat_sp: t::PETAL_BEAT_SP,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

// ---- 물가 숲 굴의 무기 넷 + 콩이의 언덕 투구(0452): 바위 밑 굴(물길)을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다 ----

/// Naïl 가재 집게: 기본 발톱과 같은 박자의 3연타인데 마무리(와 강타)가 집어 끌어당긴다(`Knack::Pull`) — 밀어내지 않고
/// 몸 앞에 붙여 다음 콤보가 바로 닿는다. 잔가지(멀리)·바위(무겁게)와 달리 "붙이기"로 가른다. 마무리 피해는 하나 덜.
pub static PINCER: Moveset = Moveset {
    hits: &[
        claw(0),
        claw(1),
        Hit {
            damage: 1,
            // 끌어당기기가 밀기를 덮는다 — 이 넉백은 끌려오지 않는 보스에게만(마무리가 가장 세게 민다는 규칙 0009은 지킨다).
            knockback: 120.0,
            stun: 0.62,
            range: t::CLAW_RANGE + 2.0,
            ..claw(2)
        },
    ],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: t::CLAW_MOVE_FACTOR,
    mark: Color::new(0.94, 0.56, 0.30, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Pull,
};

/// 모모 갈대 각반: 갈대 잎을 감아 다리가 길어진 듯 — 모든 차기가 멀리 닿는다(`REED_RANGE`). 대신 한 방이 가볍고 덜 민다.
pub static REED: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 70.0,
            stun: 0.14,
            range: t::REED_RANGE - 2.4,
            lunge: 24.0,
            ..BASE
        },
        Hit {
            swing: 0.13,
            active: (0.03, 0.09),
            knockback: 80.0,
            stun: 0.16,
            range: t::REED_RANGE - 1.2,
            lunge: 26.0,
            ..BASE
        },
        Hit {
            swing: 0.27,
            active: (0.10, 0.18),
            recovery: 0.12,
            damage: 2,
            knockback: 280.0,
            stun: 0.44,
            hitstop: 0.13,
            shake: 0.5,
            range: t::REED_RANGE + 1.2,
            lunge: 16.0,
            dodge_cancel_after: 0.18,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.5,
    mark: Color::new(0.56, 0.82, 0.38, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

/// 납작한 강돌 하나.
const fn skip_stone(count: u8, spread: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed: t::SKIP_SPEED,
        reach: t::SKIP_REACH,
        radius: t::SKIP_RADIUS,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

/// 도토 물수제비 돌: 도토리와 같은 3타(셋째는 둘)인데, 처음 맞은 적에서 튀어 다음 적까지 난다(`Knack::Skip`) — 줄 선 적에게.
pub static SKIP: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 50.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: skip_stone(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 55.0,
            stun: 0.12,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: skip_stone(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.07, 0.14),
            recovery: 0.10,
            knockback: 110.0,
            stun: 0.24,
            hitstop: 0.07,
            shake: 0.2,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.14,
            throw: skip_stone(2, t::ACORN_FAN_SPREAD),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.65,
    mark: Color::new(0.70, 0.74, 0.78, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::Skip,
};

/// 콩이 말조개 투구: 단단한 조개 껍데기 — 3연타, 모든 박치기가 맞은 적을 미끄러뜨려(`Knack::Slide`) 부딪는 적을 친다.
/// 마무리는 등딱지도 연다. 달팽이 투구(벽까지 멀리)와 달리 "적끼리 부딪히게"로 가른다.
pub static MUSSEL: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.17,
            active: (0.06, 0.12),
            knockback: 190.0,
            stun: 0.22,
            hitstop: 0.08,
            shake: 0.2,
            range: 16.2,
            lunge: 54.0,
            dodge_cancel_after: 0.06,
            ..BASE
        },
        Hit {
            swing: 0.17,
            active: (0.06, 0.12),
            knockback: 200.0,
            stun: 0.24,
            hitstop: 0.08,
            shake: 0.2,
            range: 16.8,
            lunge: 58.0,
            dodge_cancel_after: 0.06,
            ..BASE
        },
        Hit {
            swing: 0.30,
            active: (0.11, 0.19),
            recovery: 0.14,
            damage: 3,
            knockback: 360.0,
            stun: 0.5,
            hitstop: 0.15,
            shake: 0.55,
            range: 19.2,
            lunge: 84.0,
            dodge_cancel_after: 0.19,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.33,
    move_factor: 0.42,
    mark: Color::new(0.62, 0.60, 0.40, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Slide,
};

/// 콩이 풀뿌리 투구(언덕 — 풀뿌리 굴 첫 완주): 엮은 풀뿌리라 가볍다. 3연타인데 밀어내지 않고 얽어 붙든다 — 넉백은 작고
/// 경직이 길어(마무리는 거의 한 박자) 맞은 적이 그 자리에 선다. 달팽이 투구(멀리 떼기)의 반대, 새싹 머리띠(빠름)와도 다르다.
pub static ROOTCAP: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.13,
            active: (0.04, 0.09),
            knockback: 40.0,
            stun: 0.34,
            range: 15.6,
            lunge: 44.0,
            ..BASE
        },
        Hit {
            swing: 0.13,
            active: (0.04, 0.09),
            knockback: 45.0,
            stun: 0.38,
            range: 16.2,
            lunge: 46.0,
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.08, 0.16),
            recovery: 0.10,
            damage: 2,
            knockback: 90.0,
            stun: 0.95,
            hitstop: 0.12,
            shake: 0.36,
            range: 18.0,
            lunge: 60.0,
            dodge_cancel_after: 0.16,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.6,
    mark: Color::new(0.86, 0.74, 0.46, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::None,
};

// 수관 굴의 무기 넷(0458) — 나무 속 굴(`errands::CANOPY_CAVE_KEY`)을 그 캐릭터로 처음 끝까지. 굴에서 만나는 것들의 몸에서.

/// Naïl 말벌 침 발톱: 가늘고 날카롭다 — 기본 발톱과 같은 3연타에, 적이 보는 쪽의 반대(등)에서 친 타는 두 배(`Knack::Rear`).
/// 돌진·찌르기 틈에 등 뒤로 돌아 들어가는 손. 마무리는 조금 짧다(침).
pub static STING: Moveset = Moveset {
    hits: &[
        claw(0),
        claw(1),
        Hit {
            range: t::CLAW_RANGE - 1.0,
            ..claw(2)
        },
    ],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: t::CLAW_MOVE_FACTOR,
    mark: Color::new(1.0, 0.86, 0.30, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Rear,
};

/// 모모 휘는 가지 각반: 가지의 탄력 — 깊이 뛰어들어 차고, 맞으면 튕겨 물러난다(`Knack::Rebound`). 물러나니 덜 밀고 오래 세운다.
pub static BOUGH: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.11,
            active: (0.02, 0.07),
            knockback: 60.0,
            stun: 0.2,
            range: 15.6,
            lunge: 40.0,
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 70.0,
            stun: 0.22,
            range: 16.8,
            lunge: 46.0,
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.10, 0.17),
            recovery: 0.10,
            damage: 2,
            knockback: 240.0,
            stun: 0.52,
            hitstop: 0.14,
            shake: 0.5,
            range: 20.4,
            lunge: 34.0,
            dodge_cancel_after: 0.17,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.5,
    mark: Color::new(0.62, 0.78, 0.40, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Rebound,
};

/// 날개 달린 단풍 씨앗 하나.
const fn samara(count: u8, spread: f32) -> Throw {
    Throw::Shot {
        count,
        spread,
        speed: t::SAMARA_SPEED,
        reach: t::SAMARA_REACH,
        radius: t::SAMARA_RADIUS,
        splash: 0.0,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

/// 도토 단풍 씨앗: 도토리 틀의 3타(셋째는 둘)인데 느리고 조금 짧게 날아, 끝에서 맴돌며 떠 있다(`Knack::Hover`) — 지나가는
/// 적이 걸린다. 길목에 뿌려 두는 손.
pub static SAMARA: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 40.0,
            stun: 0.16,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: samara(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.04, 0.10),
            knockback: 45.0,
            stun: 0.16,
            hitstop: 0.04,
            shake: 0.06,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: samara(1, 0.0),
            ..BASE
        },
        Hit {
            swing: 0.24,
            active: (0.07, 0.14),
            recovery: 0.10,
            knockback: 90.0,
            stun: 0.3,
            hitstop: 0.07,
            shake: 0.2,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.14,
            throw: samara(2, t::ACORN_FAN_SPREAD),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.65,
    mark: Color::new(0.92, 0.66, 0.36, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::Hover,
};

/// 콩이 하늘소 뿔 투구: 굽은 뿔 둘 — 나무껍질 투구 틀의 3연타인데, 마무리·강타가 맞은 적을 머리 너머 등 뒤로 넘긴다
/// (`Knack::Toss`). 앞을 비우고 무리를 가른다. 마무리는 등딱지도 연다.
pub static HORN: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 110.0,
            stun: 0.2,
            hitstop: 0.08,
            shake: 0.18,
            range: 15.6,
            lunge: 56.0,
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 120.0,
            stun: 0.22,
            hitstop: 0.08,
            shake: 0.18,
            range: 16.8,
            lunge: 60.0,
            ..BASE
        },
        Hit {
            swing: 0.29,
            active: (0.10, 0.18),
            recovery: 0.14,
            damage: 3,
            knockback: 320.0,
            stun: 0.6,
            hitstop: 0.16,
            shake: 0.6,
            range: 19.2,
            lunge: 84.0,
            dodge_cancel_after: 0.18,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.45,
    mark: Color::new(0.40, 0.30, 0.24, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Toss,
};

// 정원 돌담 굴의 무기 넷(0463) — 돌담 굴(`errands::GARDEN_CAVE_KEY`)을 그 캐릭터로 처음 끝까지. 정원과 굴에서 만나는 것들에서.

/// Naïl 사마귀 낫 발톱: 길게 굽은 낫 — 기본 발톱 틀의 3연타인데 조금 느리고 1px 길다. 맞히면 둘째 날이 뒤따라 한 번 더
/// 벤다(`Knack::Echo`). 둘째 날이 닿게 덜 민다.
pub static SCYTHE: Moveset = Moveset {
    hits: &[
        Hit {
            swing: t::CLAW_SWING_TIME[0] + 0.02,
            range: t::CLAW_RANGE + 1.0,
            knockback: t::CLAW_KNOCKBACK[0] * 0.7,
            ..claw(0)
        },
        Hit {
            swing: t::CLAW_SWING_TIME[1] + 0.02,
            range: t::CLAW_RANGE + 1.0,
            knockback: t::CLAW_KNOCKBACK[1] * 0.7,
            ..claw(1)
        },
        Hit {
            swing: t::CLAW_SWING_TIME[2] + 0.02,
            range: t::CLAW_RANGE + 1.0,
            ..claw(2)
        },
    ],
    combo_window: t::CLAW_COMBO_WINDOW,
    move_factor: t::CLAW_MOVE_FACTOR,
    mark: Color::new(0.62, 0.84, 0.36, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Echo,
};

/// 모모 끈끈이 덧신: 민달팽이가 지나간 끈끈이를 바른 덧신 — 기본 차기 틀의 3연타, 마무리·강타가 맞힌 적 밑에 끈끈이
/// 자국을 남긴다(`Knack::Goo`). 자국에 붙어 있게 마무리는 덜 날린다.
pub static GOO: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.11,
            active: (0.02, 0.07),
            knockback: 80.0,
            stun: 0.14,
            range: 15.6,
            lunge: 30.0,
            ..BASE
        },
        Hit {
            swing: 0.12,
            active: (0.03, 0.08),
            knockback: 95.0,
            stun: 0.16,
            range: 16.8,
            lunge: 36.0,
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.10, 0.17),
            recovery: 0.12,
            damage: 2,
            knockback: 150.0,
            stun: 0.48,
            hitstop: 0.14,
            shake: 0.5,
            range: 20.4,
            lunge: 22.0,
            dodge_cancel_after: 0.17,
            ..BASE
        },
    ],
    combo_window: 0.30,
    move_factor: 0.5,
    mark: Color::new(0.78, 0.82, 0.88, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Goo,
};

/// 진흙 덩이 하나(`splash` = 터지는 둘레).
const fn clod(splash: f32) -> Throw {
    Throw::Shot {
        count: 1,
        spread: 0.0,
        speed: t::CLOD_SPEED,
        reach: t::CLOD_REACH,
        radius: t::CLOD_RADIUS,
        splash,
        bounce: 0,
        split: 0,
        thorns: false,
        seed: false,
    }
}

/// 도토 진흙 덩이: 도랑 바닥의 진흙을 뭉쳐 높이 던진다 — 날아가는 동안 앞의 적을 넘고 끝에서 철퍽 터져 둘레를 친다
/// (`Knack::Lob`). 셋째는 하나지만 크게 터진다. 앞을 막는 녀석 뒤의 무리를 노리는 손.
pub static CLOD: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.17,
            active: (0.05, 0.11),
            knockback: 50.0,
            stun: 0.18,
            hitstop: 0.04,
            shake: 0.08,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: clod(t::CLOD_SPLASH),
            ..BASE
        },
        Hit {
            swing: 0.17,
            active: (0.05, 0.11),
            knockback: 55.0,
            stun: 0.18,
            hitstop: 0.04,
            shake: 0.08,
            range: t::ACORN_HAND,
            lunge: 0.0,
            throw: clod(t::CLOD_SPLASH),
            ..BASE
        },
        Hit {
            swing: 0.26,
            active: (0.08, 0.15),
            recovery: 0.10,
            damage: 2,
            knockback: 110.0,
            stun: 0.32,
            hitstop: 0.08,
            shake: 0.25,
            range: t::ACORN_HAND,
            lunge: 0.0,
            dodge_cancel_after: 0.15,
            throw: clod(t::CLOD_SPLASH_BIG),
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.6,
    mark: Color::new(0.56, 0.40, 0.26, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_THROW,
    knack: Knack::Lob,
};

/// 콩이 도토리 깍정이 투구: 참나무의 큰 깍정이 — 나무껍질 투구 틀의 3연타, 마무리·강타가 맞으면 깍정이가 울려 둘레의
/// 다른 적을 바깥으로 밀고 세운다(`Knack::Ring`). 둘러싸였을 때 숨 돌릴 틈을 내는 손. 마무리는 등딱지도 연다.
pub static CUP: Moveset = Moveset {
    hits: &[
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 110.0,
            stun: 0.2,
            hitstop: 0.08,
            shake: 0.18,
            range: 15.6,
            lunge: 56.0,
            ..BASE
        },
        Hit {
            swing: 0.15,
            active: (0.05, 0.11),
            knockback: 120.0,
            stun: 0.22,
            hitstop: 0.08,
            shake: 0.18,
            range: 16.8,
            lunge: 60.0,
            ..BASE
        },
        Hit {
            swing: 0.30,
            active: (0.10, 0.18),
            recovery: 0.14,
            damage: 3,
            knockback: 260.0,
            stun: 0.6,
            hitstop: 0.16,
            shake: 0.7,
            range: 19.2,
            lunge: 80.0,
            dodge_cancel_after: 0.18,
            crush: true,
            ..BASE
        },
    ],
    combo_window: 0.32,
    move_factor: 0.45,
    mark: Color::new(0.70, 0.52, 0.30, 1.0),
    beat_window: 1.0,
    beat_sp: 1.0,
    beat: t::BEAT_PERIOD,
    knack: Knack::Ring,
};
