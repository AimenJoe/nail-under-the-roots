//! 히트박스 모양·판정, 타격 정보, 전투감 상태(히트스톱·흔들림).
//!
//! 히트스톱은 로직 시계만 멈춘다: `World::tick`이 `Feel::hitstop > 0`이면 입력 버퍼만 갱신하고 돌아간다.
//! 렌더는 계속 돌아가므로 흔들림·플래시는 멈춘 화면 위에서 보인다.

use macroquad::prelude::*;

use crate::tuning;

#[derive(Debug, Clone, Copy)]
pub enum Shape {
    Circle {
        center: Vec2,
        r: f32,
    },
    /// 전방 반원. `dir`은 단위 벡터.
    Sector {
        origin: Vec2,
        dir: Vec2,
        r: f32,
    },
}

impl Shape {
    /// 원(적·투사체)과 겹치는가.
    /// 부채꼴이면 그 방향, 원이면 None(0162 매듭 불똥 방향용).
    pub fn dir(&self) -> Option<Vec2> {
        match *self {
            Shape::Sector { dir, .. } => Some(dir),
            Shape::Circle { .. } => None,
        }
    }

    pub fn overlaps_circle(&self, c: Vec2, cr: f32) -> bool {
        match *self {
            Shape::Circle { center, r } => (c - center).length_squared() <= (r + cr) * (r + cr),
            Shape::Sector { origin, dir, r } => {
                let d = c - origin;
                let dist2 = d.length_squared();
                if dist2 > (r + cr) * (r + cr) {
                    return false;
                }
                // 바로 붙어 있으면 방향과 무관하게 맞는다. 아니면 전방 180도만.
                dist2 <= cr * cr || d.dot(dir) >= 0.0
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrikeKind {
    Claw(usize),
    /// 강공격(0161): 모았다 떼는 한 방. 발톱처럼 등딱지에 튕기고 분노를 채운다.
    Heavy,
    Emerge,
    /// 필살기 드릴의 연타 한 번.
    Drill,
    /// 드릴이 벽에 부딪힌 충격파.
    DrillWall,
    /// 모모의 이어 뛰기 착지(0056).
    Stomp,
    /// 도토의 던지는 손(0195): 적은 안 맞고(탄이 맞힌다), 받아치기·탄 베기만.
    Toss,
    /// 도토가 묻은 도토리가 터짐(0195). 둘레라 등딱지도 연다.
    Burst,
    /// 회피의 밀치기(0214): 모모 깡충 착지·도토 뒤로 뛰기 도약. 피해·경직·번쩍 없이 밀기만 — 적의 공격(예고)은 끊지 않는다.
    Shove,
    /// 가시 덤불이 찌름(0246): 피해 작게, 등딱지에는 튕긴다.
    Prick,
    /// 볼링(0267): 모모가 날려 보낸 적이 다른 적에 부딪힘. 등딱지에는 튕기고, 맞은 적도 날아가 벽에 박힐 수 있다.
    Bowl,
    /// 콩이의 굴러 박기(0372): 구르는 공에 닿음. 드릴처럼 등딱지를 연다.
    Roll,
}

/// 플레이어가 이번 틱에 휘두르는 공격 하나.
#[derive(Debug, Clone, Copy)]
pub struct Strike {
    /// 스윙마다 다른 번호. 같은 스윙은 같은 적을 두 번 때리지 않는다.
    pub id: u32,
    pub kind: StrikeKind,
    pub shape: Shape,
    pub damage: i32,
    pub knockback: f32,
    pub stun: f32,
    pub hitstop: f32,
    pub shake: f32,
    /// 콤보의 마지막 타인가(튜토리얼·통계용).
    pub finisher: bool,
    /// 맞은 적에게 거는 독(초).
    pub poison: f32,
    /// 맞은 적에게 붙는 도꼬마리(초, 0358): 붙어 있는 동안 그 적의 시간이 느리게 간다. 0 = 없음.
    pub burr: f32,
    /// 등딱지에 튕기지 않고 연다(조약돌 덧신 마무리, 0246).
    pub crush: bool,
    /// 필살기 게이지를 버는 단위(0267): 0이면 `id`. 탄은 던진 스윙 번호를 지녀(조각·부채꼴 모두) 한 번 던지기 = 한 번 벌기.
    pub src: u32,
}

impl Strike {
    /// 벽 쿵을 거는 타(0168·0402): 강타·볼링, 그리고 콤보 마무리 발톱 타(사장 "콤보 막타에도 밀리는 효과 넣어서 벽꽝 유발").
    pub fn slams_wall(&self) -> bool {
        matches!(self.kind, StrikeKind::Heavy | StrikeKind::Bowl)
            || (self.finisher && matches!(self.kind, StrikeKind::Claw(_)))
    }

    /// 게이지를 버는 단위 번호.
    pub fn sp_key(&self) -> u32 {
        if self.src != 0 {
            self.src
        } else {
            self.id
        }
    }
    /// 공격이 향한 쪽(원형이면 `fallback`).
    pub fn shape_dir_or(&self, fallback: Vec2) -> Vec2 {
        self.shape.dir().unwrap_or(fallback)
    }
}

/// 플레이어가 맞은 근원의 등급(0269, 요구 2.3): 손맛 한 벌(`tuning::HURT_*`)을 고른다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HurtTier {
    /// 보통 잡몹의 몸통·탄.
    Light,
    /// 곧게 오는 센 공격(돌진·혀)·피해 2 이상.
    Heavy,
    /// 길의 주인·엘리트·토끼풀 충격파.
    Boss,
    /// 덤불·떨어진 돌·묻은 도토리.
    Hazard,
    /// 포자 구름(스며드는 피해).
    Seep,
}

impl HurtTier {
    /// 몸으로 부딪힌 적의 등급: 보스·엘리트 > 곧게 오는 공격·센 피해 > 보통.
    pub fn of_contact(boss: bool, straight: bool, dmg: i32) -> Self {
        if boss {
            HurtTier::Boss
        } else if straight || dmg >= 2 {
            HurtTier::Heavy
        } else {
            HurtTier::Light
        }
    }

    /// 이 등급의 지금 손맛(개발판은 Lab 덮어쓰기).
    pub fn feel(self) -> tuning::HurtFeel {
        use crate::lab::{tun, K};
        let f = |hitstop, shake, kick, edge| tuning::HurtFeel {
            hitstop: tun(hitstop),
            shake: tun(shake),
            kick: tun(kick),
            edge: tun(edge),
        };
        match self {
            HurtTier::Light => f(
                K::HURT_LIGHT_HITSTOP,
                K::HURT_LIGHT_SHAKE,
                K::HURT_LIGHT_KICK,
                K::HURT_LIGHT_EDGE,
            ),
            HurtTier::Heavy => f(
                K::HURT_HEAVY_HITSTOP,
                K::HURT_HEAVY_SHAKE,
                K::HURT_HEAVY_KICK,
                K::HURT_HEAVY_EDGE,
            ),
            HurtTier::Boss => f(
                K::HURT_BOSS_HITSTOP,
                K::HURT_BOSS_SHAKE,
                K::HURT_BOSS_KICK,
                K::HURT_BOSS_EDGE,
            ),
            HurtTier::Hazard => f(
                K::HURT_HAZARD_HITSTOP,
                K::HURT_HAZARD_SHAKE,
                K::HURT_HAZARD_KICK,
                K::HURT_HAZARD_EDGE,
            ),
            HurtTier::Seep => tuning::HurtFeel {
                hitstop: 0.0,
                shake: tun(K::HURT_SEEP_SHAKE),
                kick: 0.0,
                edge: tun(K::HURT_SEEP_EDGE),
            },
        }
    }
}

/// 전투감 상태. 수치는 tuning.rs.
#[derive(Default)]
pub struct Feel {
    /// 남은 히트스톱(초). 로직 시계를 멈춘다.
    pub hitstop: f32,
    /// 흔들림 "외상" 0..1. 오프셋 = max × trauma². (Squirrel Eiserloh, GDC 2016 "Math for Game Programmers: Juicing Your Cameras With Math")
    pub trauma: f32,
    /// 이번 틱의 흔들림 오프셋(정수 px).
    pub shake_offset: Vec2,
    /// 화면 번쩍임(남은 초). 렌더가 하얗게 덮는다.
    pub flash: f32,
    /// 맞음 테두리(남은 초): 플레이어가 맞으면 화면 가장자리가 붉게 번쩍인다(렌더).
    pub hurt: f32,
    /// 카메라 킥(0168): 맞힌 쪽으로 찼다가 지수로 돌아오는 오프셋(px). 흔들림의 제곱 곡선이 못 담는 작은 타격을 맡는다.
    pub kick: Vec2,
}

impl Feel {
    /// 매 틱, 히트스톱 여부와 무관하게 호출.
    pub fn tick(&mut self, dt: f32) {
        use crate::lab::{tun, K};
        self.trauma = (self.trauma - tun(K::SHAKE_DECAY) * dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        self.hurt = (self.hurt - dt).max(0.0);
        self.kick *= (-tun(K::KICK_DECAY) * dt).exp();
        if self.kick.length_squared() < 0.04 {
            self.kick = Vec2::ZERO;
        }
        let amount = tun(K::SHAKE_MAX_OFFSET) * self.trauma * self.trauma;
        self.shake_offset = if amount < 0.5 {
            Vec2::ZERO
        } else {
            vec2(
                (rand::gen_range(-1.0, 1.0) * amount).round(),
                (rand::gen_range(-1.0, 1.0) * amount).round(),
            )
        };
    }

    pub fn add_hitstop(&mut self, s: f32) {
        self.hitstop = self.hitstop.max(s);
    }

    pub fn add_trauma(&mut self, t: f32) {
        self.trauma = (self.trauma + t).min(1.0);
    }

    /// 외상을 적어도 `t`로(더하지 않는다): 맞은 흔들림이 다른 흔들림(적이 쓰러짐·벽 쿵)과 쌓여 길게 남지 않게(0269).
    pub fn raise_trauma(&mut self, t: f32) {
        self.trauma = self.trauma.max(t.min(1.0));
    }

    /// 카메라를 `dir` 쪽으로 `px`만큼 찬다(큰 쪽이 남는다).
    pub fn add_kick(&mut self, dir: Vec2, px: f32) {
        let k = dir.normalize_or_zero() * px;
        if k.length_squared() > self.kick.length_squared() {
            self.kick = k;
        }
    }
}

/// 넉백 속도 감쇠.
pub fn apply_friction(vel: &mut Vec2, dt: f32) {
    *vel *= (-tuning::KNOCKBACK_FRICTION * dt).exp();
    if vel.length_squared() < 1.0 {
        *vel = Vec2::ZERO;
    }
}

/// 점에서 선분까지 거리.
pub fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let k = if ab.length_squared() > 1e-6 {
        ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a + ab * k - p).length()
}

#[cfg(test)]
mod hurt_tests {
    use super::*;

    #[test]
    fn contact_tier_prefers_boss_then_straight_or_big_hits() {
        assert_eq!(HurtTier::of_contact(true, false, 1), HurtTier::Boss);
        assert_eq!(HurtTier::of_contact(true, true, 2), HurtTier::Boss);
        assert_eq!(HurtTier::of_contact(false, true, 1), HurtTier::Heavy);
        assert_eq!(HurtTier::of_contact(false, false, 2), HurtTier::Heavy);
        assert_eq!(HurtTier::of_contact(false, false, 1), HurtTier::Light);
        // 등급이 셀수록 손맛도 세다(포자는 멈춤·킥 없음).
        let [l, h, b] = [HurtTier::Light, HurtTier::Heavy, HurtTier::Boss].map(|t| t.feel());
        assert!(l.shake < h.shake && h.shake < b.shake && l.kick < h.kick && h.kick < b.kick);
        let s = HurtTier::Seep.feel();
        assert_eq!((s.hitstop, s.kick), (0.0, 0.0));
    }

    #[test]
    fn hurt_shake_does_not_pile_up() {
        let mut f = Feel::default();
        f.trauma = 0.3;
        f.raise_trauma(0.5);
        assert_eq!(f.trauma, 0.5);
        f.raise_trauma(0.2);
        assert_eq!(f.trauma, 0.5);
    }
}
