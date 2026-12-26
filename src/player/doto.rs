//! 도토의 몸(0195): 던지기(탄 내기), 뒤로 뛰기(회피), 도토리 묻기(특기). 탄과 묻은 도토리는 월드가 날리고 터뜨린다
//! (`world::toss`) — 플레이어는 이번 틱에 낼 것을 `spawns`에 쌓기만 한다(소리·이펙트의 `events`처럼).

use super::*;
use crate::moveset::Throw;

/// 이번 틱에 플레이어가 월드에 내놓는 것(0195). 월드가 `World::tick_player`에서 비운다.
#[derive(Debug, Clone, Copy)]
pub enum Spawn {
    /// 던진 도토리 하나. `strike`는 맞을 때 쓸 타격(번호·모양은 월드가 정한다).
    Shot {
        from: Vec2,
        vel: Vec2,
        reach: f32,
        radius: f32,
        splash: f32,
        bounce: u8,
        split: u8,
        thorns: bool,
        seed: bool,
        /// 물수제비 돌(0452): 맞은 적에서 튀어 더 날 횟수, 납작한 돌 그림.
        skip: u8,
        stone: bool,
        /// 단풍 씨앗(0458): 닿는 거리 끝에서 맴돌며 천천히 떠 있다(`SAMARA_HOVER`) — 그동안 닿는 첫 적을 친다.
        samara: bool,
        /// 진흙 덩이(0463): 포물선 — 날아가는 동안 적을 넘고 끝에서 터진다.
        lob: bool,
        strike: Strike,
    },
    /// 가시 덤불(가시덩굴 각반·밤송이, 0246): 잠시 남아 밟은 적을 찌른다.
    /// 가시 덤불: `time`초 남는다.
    Thorns { at: Vec2, time: f32 },
    /// 묻은 도토리 하나: `fuse`초 뒤 `radius` 둘레를 친다(적만).
    Bury {
        at: Vec2,
        fuse: f32,
        radius: f32,
        damage: i32,
        /// 터질 때의 타격 종류: 묻은 도토리 `Burst`, Naïl의 여진 `Emerge`(0267, 도토리 그림 없이 땅 금만).
        kind: StrikeKind,
    },
}

impl Player {
    /// 던지는 타의 활성 구간 첫 틱에 탄을 낸다(평타·강타 공통). `strike`는 그 타의 근접 수치(피해·멈춤·박자 덤).
    /// 도토의 재주가 던지는 작은 도토리(0263 되던지기·씨 뱉기): 바라보는 쪽 부채꼴로 `n`개, 첫 타의 피해.
    pub(super) fn snack_toss(&mut self, n: u8) {
        let dir = self.facing.normalize_or(vec2(1.0, 0.0));
        self.swing_id += 1;
        let strike = self.hit_strike(0, dir);
        self.throw_shots(
            Throw::Shot {
                count: n,
                spread: t::TAL_TOSS_SPREAD,
                speed: t::ACORN_SPEED,
                reach: t::TAL_TOSS_REACH,
                radius: 3.0,
                splash: 0.0,
                bounce: 0,
                split: 0,
                thorns: false,
                seed: false,
            },
            dir,
            strike,
        );
    }

    pub(super) fn throw_shots(&mut self, throw: Throw, dir: Vec2, strike: Strike) {
        let Throw::Shot {
            count,
            spread,
            speed,
            reach,
            radius,
            splash,
            bounce,
            split,
            thorns,
            seed,
        } = throw
        else {
            return;
        };
        let n = count.max(1) as i32;
        let stone = self.moveset.knack == crate::moveset::Knack::Skip;
        let samara = self.moveset.knack == crate::moveset::Knack::Hover;
        let lob = self.moveset.knack == crate::moveset::Knack::Lob;
        for i in 0..n {
            let off = (i as f32 - (n - 1) as f32 * 0.5) * spread;
            let d = Vec2::from_angle(off).rotate(dir);
            self.spawns.push(Spawn::Shot {
                from: self.pos + d * 5.0,
                vel: d * speed,
                reach: reach * self.stats.throw_reach,
                radius,
                splash: splash * self.stats.blast,
                bounce,
                split,
                thorns,
                seed,
                skip: if stone { t::SKIP_PASSES } else { 0 },
                stone,
                samara,
                lob,
                strike,
            });
        }
    }

    /// 발 앞에 가시 덤불(0246).
    /// 무기가 원래 덤불을 남기는데(가시덩굴 각반) 가시 발까지 깨웠으면 덤불이 `SIG_THORNS_LONG`배 오래 남는다(0268 — 전엔 겹쳐서 아무것도 아니었다).
    pub(super) fn leave_thorns(&mut self, dir: Vec2, range: f32) {
        let own = self.moveset.hits.iter().any(|h| h.thorns);
        let sig = self.talents.signature() == Some(crate::talents::Signature::Thorns);
        let time = t::THORN_PATCH_TIME * if own && sig { t::SIG_THORNS_LONG } else { 1.0 };
        self.spawns.push(Spawn::Thorns {
            at: self.pos + dir * (range * 0.8),
            time,
        });
    }

    /// 뒤로 뛰기(0195): 움직이고 있으면 그쪽으로, 서 있으면 겨눈 쪽 반대로. 겨눈 쪽(`facing`)은 그대로 — 물러나며 겨눈다.
    pub(super) fn start_leap(&mut self, move_dir: Vec2) {
        let dir = if move_dir != Vec2::ZERO {
            move_dir.normalize()
        } else {
            -self.facing
        };
        self.dodge_buf = 0.0;
        self.attack_buf = 0.0;
        self.combo_timer = 0.0;
        self.vel = Vec2::ZERO;
        if self.talents.leap_drop() {
            // 떨구고 뛰기: 뛰어오른 자리에 도토리 하나.
            self.spawns.push(Spawn::Bury {
                at: self.pos,
                fuse: t::TAL_DROP_FUSE,
                radius: t::BURY_RADIUS * 0.8 * self.stats.blast,
                damage: t::TAL_DROP_DAMAGE + self.stats.damage,
                kind: StrikeKind::Burst,
            });
        }
        self.state = State::Leap { time: 0.0, dir };
        self.events.push(Event::Hop);
    }

    pub(super) fn tick_leap(&mut self, c: &Ctx<'_>, time: f32, dir: Vec2) -> Option<Strike> {
        // 도약 첫 틱: 곁의 적을 밀치고 물러난다(0214).
        let shove = (time == 0.0).then(|| {
            self.events.push(Event::Shove);
            self.shove_strike()
        });
        let time = time + c.dt;
        self.pos +=
            dir * (self.talents.leap_dist() * self.stats.leap_mul / t::BACKLEAP_TIME) * c.dt;
        if time >= t::BACKLEAP_TIME {
            self.events.push(Event::Land(false));
            self.land_dodge(c);
        } else {
            self.state = State::Leap { time, dir };
        }
        shove
    }

    /// 도토리 묻기(0195): 겨눈 쪽 앞에 부채꼴로(재주에 따라 셋·다섯), 잠시 뒤 터진다. 게이지를 다 쓴다.
    pub(super) fn start_bury(&mut self, move_dir: Vec2) {
        let dir = move_dir.normalize_or(self.facing);
        self.sp = 0.0;
        self.attack_buf = 0.0;
        self.dodge_buf = 0.0;
        self.combo_timer = 0.0;
        self.vel = Vec2::ZERO;
        self.facing = dir;
        let n = (self.talents.bury_count() as i32 + self.stats.bury).max(1) as usize;
        for i in 0..n {
            let k = i as f32 - (n - 1) as f32 * 0.5;
            let d = Vec2::from_angle(k * t::BURY_SPREAD).rotate(dir);
            // 다섯이면 가운데 줄이 조금 더 멀리 — 겹치지 않게.
            let ahead = t::BURY_AHEAD + if n > 3 { (2.0 - k.abs()) * 8.0 } else { 0.0 };
            self.spawns.push(Spawn::Bury {
                at: self.pos + d * ahead,
                fuse: self.talents.bury_fuse(),
                radius: self.talents.bury_radius() * self.stats.blast,
                damage: t::BURY_DAMAGE + self.stats.damage,
                kind: StrikeKind::Burst,
            });
        }
        self.state = State::Recover {
            time: t::BURY_RECOVER,
        };
        self.events.push(Event::Bury);
    }
}
