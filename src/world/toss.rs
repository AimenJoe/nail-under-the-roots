//! 도토의 도토리(0195): 던진 탄과 묻은 도토리. 플레이어가 `Player::spawns`에 쌓은 것을 월드가 받아 날리고 터뜨린다.
//! 탄이 맞는 순간은 손으로 때린 것과 같은 길(`World::resolve_strike`)을 탄다 — 피해·멈춤·킥·등딱지·게이지 규칙을
//! 두 번 쓰지 않는다. 적의 탄(`Projectile`)과는 따로 둔다(받아치기·플레이어 피격 규칙이 섞이지 않게).

use super::*;
use crate::combat::{Shape, StrikeKind};
use crate::player::Spawn;

/// 날아가는 도토리 하나.
pub struct Shot {
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    /// 남은 거리(px). 0이 되면 떨어진다(큰 도토리는 그 자리에서 튄다).
    pub left: f32,
    pub radius: f32,
    pub splash: f32,
    /// 남은 벽 튕김(솔방울), 멈출 때 갈라질 조각 수(호두), 멈춘 자리에 가시(밤송이). 0246.
    pub bounce: u8,
    pub split: u8,
    pub thorns: bool,
    /// 해바라기씨 그림(0266).
    pub seed: bool,
    /// 물수제비 돌(0452): 맞은 적에서 튀어 더 날 횟수(`SKIP_PASSES`), 납작한 돌 그림. 튄 적은 다시 안 친다(`id`로 표시).
    pub skip: u8,
    pub stone: bool,
    /// 단풍 씨앗(0458): 닿는 거리 끝에서 한 번 느려져 `SAMARA_HOVER`초 떠 있다(`hovered`). 날개 씨앗 그림.
    pub samara: bool,
    pub hovered: bool,
    /// 진흙 덩이(0463): 던진 거리(> 0이면 포물선 — 날아가는 동안 적·부술 것을 넘고 끝이나 벽에서 터진다). 그림의 높이도.
    pub lob: f32,
    /// 난 시간(그림의 도는 날개).
    pub spin: f32,
    /// 맞을 때 쓸 타격(모양·번호는 맞는 순간 정한다).
    pub strike: Strike,
    /// 날아가는 동안 그물·고치·매듭·부술 것에 쓰는 번호(같은 탄이 같은 것을 두 번 치지 않게).
    pub id: u32,
}

/// 묻은 도토리 하나(적만 맞는다).
pub struct Buried {
    pub pos: Vec2,
    pub time: f32,
    pub fuse: f32,
    pub radius: f32,
    pub damage: i32,
    /// `Burst`(도토리) 또는 `Emerge`(Naïl의 여진, 0267).
    pub kind: StrikeKind,
}

/// 가시 덤불(가시덩굴 각반·밤송이, 0246): `left`초 남아 `THORN_PATCH_PERIOD`마다 둘레의 적을 찌른다(적만).
pub struct Patch {
    pub pos: Vec2,
    pub left: f32,
    pub pulse: f32,
}

/// 사마귀 낫의 둘째 날(0463): 손 타격 `src`가 맞힌 적을 `left`초 뒤 한 번 더 벤다 — 그 사이 다른 것에 맞은 적
/// (`last_hit_by`가 바뀐 적)은 빗나간다.
pub struct Nick {
    pub src: u32,
    pub left: f32,
    pub dir: Vec2,
}

/// 끈끈이 덧신의 자국(0463): 적만 느려진다(플레이어는 안 붙는다 — 민달팽이 자국 `Slime`과 따로).
pub struct Goo {
    pub pos: Vec2,
    pub left: f32,
}

#[derive(Default)]
pub struct Toss {
    pub shots: Vec<Shot>,
    pub buried: Vec<Buried>,
    pub patches: Vec<Patch>,
    pub nicks: Vec<Nick>,
    pub goo: Vec<Goo>,
    next_id: u32,
}

impl Toss {
    /// 탄·터짐의 타격 번호: 플레이어 스윙 번호(작은 수)와 겹치지 않게 윗자리에서 센다.
    pub(super) fn id(&mut self) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        0x8000_0000 | (self.next_id & 0x7fff_ffff)
    }

    pub fn clear(&mut self) {
        self.shots.clear();
        self.buried.clear();
        self.patches.clear();
        self.nicks.clear();
        self.goo.clear();
    }

    /// 가시 덤불을 놓는다(많으면 오래된 것부터 뺀다).
    fn plant(&mut self, at: Vec2, time: f32) {
        if self.patches.len() >= t::THORN_PATCH_MAX {
            self.patches.remove(0);
        }
        self.patches.push(Patch {
            pos: at,
            left: time,
            // 놓자마자 한 번 찌른다.
            pulse: 0.0,
        });
    }
}

/// 도토리 색(그림·이펙트).
pub(crate) const ACORN: Color = Color::new(0.78, 0.52, 0.26, 1.0);
/// 가시 덤불 잎 색(흙 튀김).
pub(crate) const THORN_GREEN: Color = Color::new(0.42, 0.62, 0.30, 1.0);
/// 물수제비 돌이 튀는 자리의 물보라 고리(0452).
const SKIP_SPLASH: Color = Color::new(0.80, 0.90, 0.96, 1.0);
/// 사마귀 낫의 둘째 날·끈끈이 자국의 반짝(0463).
const NICK_LIGHT: Color = Color::new(1.0, 0.96, 0.78, 1.0);
const NICK_DARK: Color = Color::new(0.16, 0.20, 0.10, 1.0);
const GOO_GLINT: Color = Color::new(0.84, 0.88, 0.94, 1.0);
/// 둘째 날의 불똥: 풀빛·크림빛 고리 어느 쪽과도 갈리는 금빛.
const NICK_SPARK: Color = Color::new(1.0, 0.78, 0.22, 1.0);
/// 진흙 덩이가 터지는 흙빛(0463).
const MUD: Color = Color::new(0.46, 0.34, 0.22, 1.0);
/// 단풍 씨앗이 멈춰 떠오르는 자리의 작은 고리(0458) — 씨앗 날개의 밝은 빛.
const SAMARA_GLINT: Color = Color::new(0.98, 0.80, 0.46, 1.0);

impl World {
    /// 플레이어가 이번 틱에 내놓은 탄·묻은 도토리를 받는다.
    pub(super) fn take_spawns(&mut self) {
        for sp in std::mem::take(&mut self.player.spawns) {
            match sp {
                Spawn::Shot {
                    from,
                    vel,
                    reach,
                    radius,
                    splash,
                    bounce,
                    split,
                    thorns,
                    seed,
                    skip,
                    stone,
                    samara,
                    lob,
                    mut strike,
                } => {
                    let id = self.toss.id();
                    // 한 번 던지기 = 한 번 벌기(0267): 탄·조각은 던진 스윙의 번호를 지닌다.
                    strike.src = strike.sp_key();
                    self.toss.shots.push(Shot {
                        pos: from,
                        prev: from,
                        vel,
                        left: reach,
                        radius,
                        splash,
                        bounce,
                        split,
                        thorns,
                        seed,
                        skip,
                        stone,
                        samara,
                        hovered: false,
                        lob: if lob { reach } else { 0.0 },
                        spin: 0.0,
                        strike,
                        id,
                    });
                }
                Spawn::Thorns { at, time } => {
                    let mut p = at;
                    self.room.resolve_circle(&mut p, 4.0);
                    self.toss.plant(p, time);
                    clods(&mut self.juice.fx, p, 4, THORN_GREEN, 40.0);
                }
                Spawn::Bury {
                    at,
                    fuse,
                    radius,
                    damage,
                    kind,
                } => {
                    let mut p = at;
                    self.room.resolve_circle(&mut p, 4.0);
                    self.toss.buried.push(Buried {
                        pos: p,
                        time: 0.0,
                        fuse,
                        radius,
                        damage,
                        kind,
                    });
                    if kind == StrikeKind::Burst {
                        clods(&mut self.juice.fx, p, 5, DIRT, 50.0);
                    }
                }
            }
        }
    }

    /// 탄을 날리고 묻은 도토리를 터뜨린다. 시동(멈춤) 중에는 그대로.
    pub(super) fn tick_toss(&mut self, dt: f32, frozen: bool, deaths: &mut Vec<(Vec2, Kind)>) {
        if frozen {
            return;
        }
        let mut shots = std::mem::take(&mut self.toss.shots);
        shots.retain_mut(|s| self.fly(s, dt, deaths));
        // 날던 중에 새로 생긴 탄(없지만 혹시)을 잃지 않게 합친다.
        shots.append(&mut self.toss.shots);
        self.toss.shots = shots;

        let mut popped = Vec::new();
        for b in &mut self.toss.buried {
            b.time += dt;
            if b.time >= b.fuse {
                popped.push((b.pos, b.radius, b.damage, b.kind));
            }
        }
        self.toss.buried.retain(|b| b.time < b.fuse);
        for (at, r, damage, kind) in popped {
            let id = self.toss.id();
            let s = Strike {
                id,
                kind,
                shape: Shape::Circle { center: at, r },
                damage,
                knockback: t::BURY_KNOCKBACK,
                stun: t::BURY_STUN,
                hitstop: 0.06,
                shake: 0.3,
                finisher: false,
                poison: 0.0,
                burr: 0.0,
                crush: false,
                src: 0,
            };
            self.juice.audio.play(sfx::Id::Emerge);
            self.juice.feel.add_trauma(t::TOSS_MINE_SHAKE);
            self.juice.fx.push(ring(at, 3.0, r + 2.0, 0.25, ACORN));
            burst(&mut self.juice.fx, at, 12, DIRT, 110.0);
            self.touch_world(&s);
            self.resolve_strike(s, at, Vec2::ZERO, true, deaths);
        }
        self.tick_patches(dt, deaths);
        self.tick_nicks(dt, deaths);
        self.tick_goo(dt);
    }

    /// 사마귀 낫의 둘째 날(0463): 때가 되면 그 손 타격이 맞힌 적(아직 다른 것에 안 맞은)을 한 번 더 벤다.
    fn tick_nicks(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let mut due = Vec::new();
        for n in &mut self.toss.nicks {
            n.left -= dt;
            if n.left <= 0.0 {
                due.push((n.src, n.dir));
            }
        }
        self.toss.nicks.retain(|n| n.left > 0.0);
        for (src, dir) in due {
            let targets: Vec<(Vec2, f32)> = self
                .enemies
                .iter()
                .filter(|e| e.alive && e.hittable() && e.last_hit_by == src)
                .map(|e| (e.pos, e.radius()))
                .collect();
            for (at, r) in targets {
                let s = Strike {
                    id: self.toss.id(),
                    kind: StrikeKind::Prick,
                    shape: Shape::Circle {
                        center: at,
                        r: r + 1.0,
                    },
                    damage: t::SCYTHE_ECHO_DAMAGE,
                    knockback: 30.0,
                    stun: 0.15,
                    hitstop: 0.03,
                    shake: 0.08,
                    finisher: false,
                    poison: 0.0,
                    burr: 0.0,
                    crush: false,
                    src: 0,
                };
                // 둘째 날: 짙은 테 위의 밝은 크림빛 고리와 불똥(QA 0463 — 연둣빛 고리는 풀밭에서 묻혔다. 풀빛과 먼
                // 밝기 둘을 겹쳐 어느 바닥에서도 테 하나는 남는다).
                self.juice.fx.push(ring(at, 2.5, r + 7.0, 0.18, NICK_DARK));
                self.juice.fx.push(ring(at, 1.5, r + 6.0, 0.18, NICK_LIGHT));
                // 불똥은 고리 밖까지 날아가는 금빛(QA 0464 참고 — 크림빛 불똥이 고리 안에서 같이 번쩍여 묻혔다).
                for k in 0..6 {
                    let a = k as f32 * std::f32::consts::TAU / 6.0 + 0.3;
                    self.juice.fx.push(Fx {
                        pos: at,
                        vel: vec2(a.cos(), a.sin()) * 150.0,
                        time: 0.0,
                        dur: 0.2,
                        kind: FxKind::Spark { color: NICK_SPARK },
                    });
                }
                self.resolve_strike(s, at - dir * 8.0, dir, true, deaths);
            }
        }
    }

    /// 끈끈이 덧신의 자국(0463): 마르고, 안에 선 적의 시계를 늦춘다(보스도 — 느려지기만 한다).
    fn tick_goo(&mut self, dt: f32) {
        for g in &mut self.toss.goo {
            g.left -= dt;
        }
        self.toss.goo.retain(|g| g.left > 0.0);
        if self.toss.goo.is_empty() {
            return;
        }
        for e in self.enemies.iter_mut().filter(|e| e.alive && !e.flying()) {
            if self
                .toss
                .goo
                .iter()
                .any(|g| g.pos.distance(e.pos) <= t::GOO_R + e.radius() * 0.5)
            {
                e.burr = e.burr.max(t::GOO_SLOW);
            }
        }
    }

    /// 끈끈이 자국을 놓는다(많으면 오래된 것부터 뺀다).
    pub(super) fn spread_goo(&mut self, at: Vec2) {
        if self.toss.goo.len() >= t::GOO_MAX {
            self.toss.goo.remove(0);
        }
        self.toss.goo.push(Goo {
            pos: at,
            left: t::GOO_TIME,
        });
        puff(&mut self.juice.fx, at, 5, GOO_GLINT, 12.0, 0.3);
    }

    /// 가시 덤불: 때마다 둘레의 적을 찌른다(작게 밀고 잠깐 멈춘다). 플레이어는 안 다친다.
    fn tick_patches(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let mut pricks = Vec::new();
        for p in &mut self.toss.patches {
            p.left -= dt;
            p.pulse -= dt;
            if p.pulse <= 0.0 && p.left > 0.0 {
                p.pulse = t::THORN_PATCH_PERIOD;
                pricks.push(p.pos);
            }
        }
        self.toss.patches.retain(|p| p.left > 0.0);
        for at in pricks {
            let r = t::THORN_PATCH_RADIUS;
            let near = self
                .enemies
                .iter()
                .any(|e| e.alive && e.hittable() && (e.pos - at).length() <= r + e.radius());
            if !near {
                continue;
            }
            let s = Strike {
                id: self.toss.id(),
                kind: StrikeKind::Prick,
                shape: Shape::Circle { center: at, r },
                damage: t::THORN_PATCH_DAMAGE + self.player.stats.damage,
                knockback: 40.0,
                stun: 0.2,
                hitstop: 0.0,
                shake: 0.05,
                finisher: false,
                poison: 0.0,
                burr: 0.0,
                crush: false,
                src: 0,
            };
            self.resolve_strike(s, at, Vec2::ZERO, true, deaths);
        }
    }

    /// 탄 한 틱: 움직이고, 벽·적·그물·고치·부술 것·매듭에 닿는지. 계속 날면 true.
    fn fly(&mut self, s: &mut Shot, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) -> bool {
        let step = s.vel * dt;
        s.spin += dt;
        s.prev = s.pos;
        s.pos += step;
        s.left -= step.length();
        let dir = s.vel.normalize_or_zero();
        // 날아가는 동안 닿는 것(적 말고): 같은 번호라 한 번씩만.
        let touch = Strike {
            id: s.id,
            shape: Shape::Circle {
                center: s.pos,
                r: s.radius + 1.0,
            },
            ..s.strike
        };
        // 진흙 덩이(0463)는 높이 날아 적·그물·부술 것을 넘는다 — 벽이나 끝에서만 멈춘다.
        let aloft = s.lob > 0.0;
        let props = self.room.props.len();
        let cocoon_was = self.hazards.cocoon_bounce_id;
        if !aloft {
            self.touch_world(&touch);
        }
        let stopped = self.room.props.len() < props || self.hazards.cocoon_bounce_id != cocoon_was;
        let wall = self.room.is_solid(s.pos, s.radius);
        // 물수제비 돌이 이미 튀어 넘은 적(맞힌 번호가 이 탄의 `id`)은 건너뛴다.
        let enemy = !aloft
            && self.enemies.iter().any(|e| {
                e.alive && e.hittable() && e.last_hit_by != s.id && {
                    let rr = e.radius() + s.radius;
                    (e.pos - s.pos).length_squared() <= rr * rr
                }
            });
        if !(enemy || wall || stopped || s.left <= 0.0) {
            return true;
        }
        // 단풍 씨앗(0458): 닿는 거리 끝에서 한 번 — 벽·적·부술 것이 아니면 느려져 떠 있다(`SAMARA_DRIFT`로 `SAMARA_HOVER`초).
        if s.samara && !s.hovered && !(enemy || wall || stopped) {
            s.hovered = true;
            s.vel = dir * t::SAMARA_DRIFT;
            s.left = t::SAMARA_DRIFT * t::SAMARA_HOVER;
            self.juice
                .fx
                .push(ring(s.pos, 1.5, 5.0, 0.16, SAMARA_GLINT));
            return true;
        }
        // 물수제비 돌(0452): 적에 맞으면 그 적을 치고(번호 = 탄의 `id`라 다시 안 맞는다) 튀어 계속 난다.
        if enemy && !wall && !stopped && s.skip > 0 && s.left > 0.0 {
            s.skip -= 1;
            s.left *= t::SKIP_REACH_KEEP;
            let hit = Strike {
                id: s.id,
                shape: Shape::Circle {
                    center: s.pos,
                    r: s.radius + 2.0,
                },
                ..s.strike
            };
            self.juice.fx.push(ring(s.pos, 1.5, 6.0, 0.14, SKIP_SPLASH));
            self.resolve_strike(hit, s.pos - dir * 8.0, dir, true, deaths);
            return true;
        }
        // 솔방울(0246): 벽이면 한 번 튕겨 계속 난다. 축마다 막혔는지 보고 그 성분만 뒤집는다.
        if wall && !enemy && !stopped && s.bounce > 0 && s.left > 0.0 {
            s.bounce -= 1;
            let back = s.prev;
            if self.room.is_solid(vec2(s.pos.x, back.y), s.radius) {
                s.vel.x = -s.vel.x;
            }
            if self.room.is_solid(vec2(back.x, s.pos.y), s.radius) {
                s.vel.y = -s.vel.y;
            }
            if s.vel.normalize_or_zero() == dir {
                s.vel = -s.vel;
            }
            s.pos = back;
            self.juice.fx.push(ring(s.pos, 1.5, 4.0, 0.1, ACORN));
            return true;
        }
        let stop_at = if wall { s.prev } else { s.pos };
        // 맞은 적 뒤쪽에서 갈라진다(맞은 적을 조각이 또 치지 않게).
        let split_at = self
            .enemies
            .iter()
            .filter(|e| e.alive && e.hittable())
            .find(|e| (e.pos - s.pos).length() <= e.radius() + s.radius)
            .map_or(stop_at, |e| {
                e.pos + dir * (e.radius() + t::SHARD_RADIUS + 2.0)
            });
        // 호두(0246): 멈추는 자리에서 조각으로 갈라진다(뒤로 튀지 않게 앞쪽 부채꼴).
        if s.split > 0 {
            let n = s.split as i32;
            for i in 0..n {
                let id = self.toss.id();
                let off = (i as f32 - (n - 1) as f32 * 0.5) * t::SHARD_SPREAD;
                let d = Vec2::from_angle(off).rotate(if wall { -dir } else { dir });
                self.toss.shots.push(Shot {
                    pos: split_at,
                    prev: split_at,
                    vel: d * t::SHARD_SPEED,
                    left: t::SHARD_REACH,
                    radius: t::SHARD_RADIUS,
                    splash: 0.0,
                    bounce: 0,
                    split: 0,
                    thorns: false,
                    seed: false,
                    skip: 0,
                    stone: false,
                    samara: false,
                    hovered: false,
                    lob: 0.0,
                    spin: 0.0,
                    strike: Strike {
                        damage: 1 + self.player.stats.damage,
                        knockback: 60.0,
                        finisher: false,
                        ..s.strike
                    },
                    id,
                });
            }
            clods(&mut self.juice.fx, split_at, 5, ACORN, 80.0);
        }
        // 밤송이(0246): 멈춘 자리에 가시.
        if s.thorns {
            self.toss.plant(stop_at, t::THORN_PATCH_TIME);
        }
        if enemy || s.splash > 0.0 {
            let r = if s.splash > 0.0 {
                s.splash
            } else {
                s.radius + 2.0
            };
            let hit = Strike {
                id: self.toss.id(),
                shape: Shape::Circle { center: s.pos, r },
                ..s.strike
            };
            if s.splash > 0.0 {
                self.juice.audio.play(sfx::Id::Impact);
                let c = if s.lob > 0.0 { MUD } else { ACORN };
                self.juice.fx.push(ring(s.pos, 3.0, r + 2.0, 0.22, c));
                clods(&mut self.juice.fx, s.pos, 8, c, 110.0);
                self.touch_world(&hit);
            }
            self.resolve_strike(hit, s.pos - dir * 8.0, dir, true, deaths);
        } else {
            // 벽에 맞거나 다 날아 떨어졌다.
            self.juice.fx.push(ring(s.pos, 1.5, 5.0, 0.12, ACORN));
        }
        false
    }

    /// 적 말고 타격이 닿는 것들(손 타격은 `tick_player`가 부른다): 가장 깊은 곳의 매듭, 흰 실 그물, 고치, 부술 것.
    pub(super) fn touch_world(&mut self, s: &Strike) {
        self.deep_hit(s);
        self.web_cut(s);
        self.cocoon_hit(s);
        self.prop_break(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::{Character, ACORN, WEAPONS};

    /// 빈 방의 도토(도토리 든). 오른쪽을 본다.
    fn doto() -> World {
        let mut w = World::empty();
        w.character = Character::Doto;
        w.player.kit = Character::Doto;
        w.player.moveset = WEAPONS[ACORN].moveset;
        w.player.facing = vec2(1.0, 0.0);
        w
    }

    fn press() -> Actions {
        Actions {
            attack: true,
            attack_held: true,
            aim: vec2(1.0, 0.0),
            ..Default::default()
        }
    }

    fn run(w: &mut World, a: &Actions, ticks: usize) {
        for _ in 0..ticks {
            w.tick(a);
        }
    }

    /// 달리며 모으기(0215): 회피를 쥐고 달려 멀리뛰기를 뛸 수 있게 되면 땅울림이 켜지고, 떼서 뛰면 꺼진다.
    #[test]
    fn running_rumbles_once_the_jump_is_ready() {
        let mut w = doto();
        w.player.pos = w.room.center() - vec2(60.0, 0.0);
        let hold = Actions {
            move_dir: vec2(1.0, 0.0),
            dodge: true,
            dodge_held: true,
            ..Default::default()
        };
        w.tick(&hold);
        let keep = Actions {
            dodge: false,
            ..hold
        };
        run(&mut w, &keep, 20);
        assert!(matches!(w.player.state, crate::player::State::Run { .. }));
        run(&mut w, &keep, (t::RUN_MIN / t::TICK_DT) as usize + 2);
        assert!(w.run_rumble, "뛸 수 있게 되면 운다");
        w.tick(&Actions::default());
        assert!(!w.run_rumble, "떼서 뛰면 그친다");
    }

    /// 플레이어에서 `off`만큼 떨어진 자리에 허수아비.
    fn dummy(w: &mut World, off: Vec2) -> usize {
        let at = w.player.pos + off;
        w.spawn_mob(Kind::Dummy, at);
        // 맞아도 쓰러지지 않게(목록에서 빠지면 번호가 바뀐다).
        let i = w.enemies.len() - 1;
        w.enemies[i].max_hp = 99;
        w.enemies[i].hp = 99;
        i
    }

    /// 던지기(0195): 1타는 탄 하나가 멀리 있는 적을 맞힌다. 손앞의 짧은 판정은 바로 옆 적도 때리지 않는다.
    #[test]
    fn a_throw_hits_from_afar_and_the_hand_hits_no_one() {
        let mut w = doto();
        let far = dummy(&mut w, vec2(80.0, 0.0));
        let near = dummy(&mut w, vec2(0.0, 9.0));
        let (hp_far, hp_near) = (w.enemies[far].hp, w.enemies[near].hp);
        w.tick(&press());
        run(&mut w, &Actions::default(), 4);
        assert_eq!(w.toss.shots.len(), 1, "1타 = 탄 하나");
        run(&mut w, &Actions::default(), 40);
        assert!(w.enemies[far].hp < hp_far, "멀리 있는 적이 맞았다");
        assert_eq!(w.enemies[near].hp, hp_near, "손은 적을 때리지 않는다");
        assert!(w.toss.shots.is_empty());
    }

    /// 3타는 부채꼴 둘(0267), 다 날면(사거리 끝) 떨어진다.
    #[test]
    fn the_third_throw_is_a_fan_of_two_that_drops_at_its_reach() {
        let mut w = doto();
        let mut most = 0;
        for _ in 0..3 {
            w.tick(&press());
            for _ in 0..30 {
                w.tick(&Actions::default());
                most = most.max(w.toss.shots.len());
            }
        }
        assert_eq!(most, 2, "마지막 타는 둘");
        run(&mut w, &Actions::default(), 60);
        assert!(w.toss.shots.is_empty(), "사거리 끝에서 떨어진다");
    }

    /// 강타 = 큰 도토리(0195): 맞은 자리에서 튀어 둘레의 적도 맞는다.
    #[test]
    fn the_heavy_is_a_big_acorn_that_splashes() {
        let mut w = doto();
        let a = dummy(&mut w, vec2(70.0, 0.0));
        let b = dummy(&mut w, vec2(70.0, 16.0));
        let (ha, hb) = (w.enemies[a].hp, w.enemies[b].hp);
        let hold = Actions {
            attack_held: true,
            aim: vec2(1.0, 0.0),
            ..Default::default()
        };
        w.tick(&press());
        // 1타 탄이 a를 맞히기 전에, 계속 눌러 모았다가 뗀다.
        run(&mut w, &hold, (t::HEAVY_CHARGE / t::TICK_DT) as usize + 12);
        let hit_by_first = ha - w.enemies[a].hp;
        // 뗀 틱에 강타가 시작되고, 다음 틱(판정 첫 틱)에 큰 도토리가 나간다(0189).
        let mut big = false;
        for _ in 0..3 {
            w.tick(&Actions::default());
            big |= w.toss.shots.iter().any(|s| s.splash > 0.0);
        }
        assert!(big, "떼면 큰 도토리가 나간다");
        run(&mut w, &Actions::default(), 60);
        assert!(ha - w.enemies[a].hp > hit_by_first, "큰 도토리가 맞았다");
        assert!(w.enemies[b].hp < hb, "튀어서 옆의 적도");
    }

    /// 뒤로 뛰기(0195): 서 있으면 겨눈 쪽 반대로 물러나고, 공중에서는 안 맞고, 겨눈 쪽은 그대로.
    #[test]
    fn back_leap_retreats_from_the_aim_and_is_untouchable() {
        let mut w = doto();
        let x0 = w.player.pos.x;
        w.tick(&Actions {
            dodge: true,
            ..Default::default()
        });
        assert!(matches!(w.player.state, crate::player::State::Leap { .. }));
        assert!(w.player.is_invulnerable() && w.player.height() >= 0.0);
        run(
            &mut w,
            &Actions::default(),
            (t::BACKLEAP_TIME / t::TICK_DT) as usize + 2,
        );
        assert!(
            w.player.pos.x < x0 - t::BACKLEAP_DIST * 0.8,
            "뒤로 물러났다"
        );
        assert_eq!(w.player.facing, vec2(1.0, 0.0), "겨눈 쪽은 그대로");
        assert!(w.player.burrow_cd > 0.0);
    }

    /// 도토리 묻기(0195): 게이지 가득 + 특기 → 앞에 셋, 잠시 뒤 터져 적만 맞는다. 게이지는 빈다.
    #[test]
    fn buried_acorns_burst_on_enemies_only() {
        let mut w = doto();
        w.player.sp = t::SP_MAX;
        let e = dummy(&mut w, vec2(t::BURY_AHEAD, 0.0));
        let hp = w.enemies[e].hp;
        let php = w.player.hp;
        w.tick(&Actions {
            special: true,
            aim: vec2(1.0, 0.0),
            ..Default::default()
        });
        assert_eq!(w.toss.buried.len(), t::BURY_COUNT);
        assert_eq!(w.player.sp, 0.0);
        // 플레이어가 묻은 자리 위에 서 있어도 안 아프다.
        w.player.pos = w.toss.buried[0].pos;
        run(
            &mut w,
            &Actions::default(),
            (t::BURY_FUSE / t::TICK_DT) as usize + 4,
        );
        assert!(w.toss.buried.is_empty(), "다 터졌다");
        assert!(w.enemies[e].hp < hp, "적이 맞았다");
        assert_eq!(w.player.hp, php, "제 도토리에는 안 다친다");
    }

    /// 받아치기(0195): 던지는 순간 손앞의 판정이 날아오는 탄을 되받아친다.
    #[test]
    fn the_throwing_hand_parries_incoming_shots() {
        let mut w = doto();
        let p = w.player.pos;
        w.projectiles.push(Projectile {
            pos: p + vec2(20.0, 0.0),
            prev_pos: p + vec2(22.0, 0.0),
            vel: vec2(-120.0, 0.0),
            alive: true,
            friendly: false,
            level: 0,
        });
        w.tick(&press());
        run(&mut w, &Actions::default(), 4);
        assert!(
            w.projectiles.iter().any(|b| b.alive && b.friendly),
            "되받아쳤다"
        );
    }

    /// 그 캐릭터·무기로 바꾼다(0246).
    fn arm(w: &mut World, ch: Character, weapon: usize) {
        w.character = ch;
        w.player.kit = ch;
        w.player.moveset = WEAPONS[weapon].moveset;
    }

    /// 한 콤보(타 수만큼 누르고 기다리기)를 끝까지.
    /// 무기의 박자마다 누른다(0267: 박자는 무기 무게를 따른다).
    fn combo(w: &mut World) {
        let gap = (w.player.moveset.beat / t::TICK_DT).round() as usize - 1;
        for _ in 0..w.player.moveset.hits.len() {
            w.tick(&press());
            run(w, &Actions::default(), gap);
        }
    }

    /// 해바라기씨(0266, 수수가 도토에게): 씨앗 그림의 작은 탄을 세 번 하나씩, 넷째는 둘(0267). 맞히면 적이 깎인다.
    #[test]
    fn sunflower_seeds_fly_in_fours() {
        let mut w = doto();
        arm(&mut w, Character::Doto, crate::equipment::SEEDS);
        let hits = w.player.moveset.hits;
        assert_eq!(
            hits.len(),
            4,
            "가벼운 무기는 4연타(새싹 발톱·새싹 짚신과 같은 자리)"
        );
        let e = dummy(&mut w, vec2(50.0, 0.0));
        let hp = w.enemies[e].hp;
        w.tick(&press());
        let mut seen_seed = false;
        for _ in 0..30 {
            w.tick(&Actions::default());
            seen_seed |= w
                .toss
                .shots
                .iter()
                .any(|s| s.seed && s.radius == t::SEED_RADIUS);
        }
        assert!(seen_seed, "씨앗 그림의 탄");
        assert!(w.enemies[e].hp < hp, "맞힌다");
        let last = hits[3].throw;
        assert!(matches!(
            last,
            crate::moveset::Throw::Shot {
                count: 2,
                seed: true,
                ..
            }
        ));
    }

    /// 솔방울(0246): 벽에 닿으면 한 번 튕겨 되돌아 난다.
    #[test]
    fn pinecones_bounce_off_a_wall_once() {
        let mut w = doto();
        arm(&mut w, Character::Doto, crate::equipment::PINECONE);
        // 오른쪽 벽 가까이에서 오른쪽으로.
        let mut x = w.player.pos.x;
        while !w.room.is_solid(vec2(x + 30.0, w.player.pos.y), 3.0) {
            x += 4.0;
        }
        w.player.pos.x = x;
        w.tick(&press());
        let mut bounced = false;
        for _ in 0..40 {
            w.tick(&Actions::default());
            bounced |= w.toss.shots.iter().any(|s| s.vel.x < 0.0 && s.bounce == 0);
        }
        assert!(bounced, "벽에 튕겨 왼쪽으로 난다");
    }

    /// 호두(0246): 맞은 자리에서 조각 셋으로 갈라지고, 조각이 뒤의 적을 맞힌다(맞은 적은 다시 치지 않는다).
    #[test]
    fn walnuts_split_and_the_shards_fly_on() {
        let mut w = doto();
        arm(&mut w, Character::Doto, crate::equipment::WALNUT);
        let front = dummy(&mut w, vec2(50.0, 0.0));
        let back = dummy(&mut w, vec2(72.0, 0.0));
        let (hf, hb) = (w.enemies[front].hp, w.enemies[back].hp);
        w.tick(&press());
        let mut most = 0;
        for _ in 0..50 {
            w.tick(&Actions::default());
            most = most.max(w.toss.shots.len());
        }
        assert!(most >= 3, "조각 셋");
        assert_eq!(hf - w.enemies[front].hp, 2, "앞의 적은 호두에만(피해 2)");
        assert!(w.enemies[back].hp < hb, "뒤의 적은 조각에");
    }

    /// 밤송이(0246): 셋째 던지기가 떨어진 자리에 가시를 남기고, 그 위의 적이 찔린다(플레이어는 안 다친다).
    #[test]
    fn chestnut_burrs_leave_thorns_that_prick_enemies() {
        let mut w = doto();
        arm(&mut w, Character::Doto, crate::equipment::CHESTNUT);
        combo(&mut w);
        run(&mut w, &Actions::default(), 30);
        assert!(!w.toss.patches.is_empty(), "가시가 남았다");
        let at = w.toss.patches[0].pos;
        w.spawn_mob(Kind::Dummy, at);
        let e = w.enemies.len() - 1;
        w.enemies[e].max_hp = 99;
        w.enemies[e].hp = 99;
        let php = w.player.hp;
        w.player.pos = at + vec2(0.0, 2.0);
        run(&mut w, &Actions::default(), 40);
        assert!(w.enemies[e].hp < 99, "찔렸다");
        assert_eq!(w.player.hp, php);
        run(
            &mut w,
            &Actions::default(),
            (t::THORN_PATCH_TIME / t::TICK_DT) as usize,
        );
        assert!(w.toss.patches.is_empty(), "시간이 지나면 사라진다");
    }

    /// 가시덩굴 각반(0246): 마무리 차기가 발 앞에 가시를 남긴다.
    #[test]
    fn briar_finisher_leaves_thorns() {
        let mut w = doto();
        arm(&mut w, Character::Momo, crate::equipment::BRIAR);
        combo(&mut w);
        assert_eq!(w.toss.patches.len(), 1);
        assert!(
            w.toss.patches[0].pos.x > w.player.pos.x - 4.0,
            "앞쪽(오른쪽)에"
        );
    }

    /// 가시 발 + 가시덩굴 각반(0268): 덤불이 원래 남기는 무기에 고유 재주까지 깨웠으면 덤불이 두 배 오래 남는다.
    /// 다른 차기(뒷발)에 가시 발이면 보통 길이.
    #[test]
    fn thorn_feet_make_briar_patches_last_longer() {
        let left = |weapon: usize, sig: bool| {
            let mut w = doto();
            arm(&mut w, Character::Momo, weapon);
            w.player.talents.who = Character::Momo;
            w.player.talents.sig = sig;
            combo(&mut w);
            assert!(!w.toss.patches.is_empty(), "덤불이 있다");
            w.toss.patches.iter().map(|p| p.left).fold(0.0, f32::max)
        };
        let plain = left(crate::equipment::BRIAR, false);
        let long = left(crate::equipment::BRIAR, true);
        assert!(long > plain + t::THORN_PATCH_TIME * 0.5, "{plain} → {long}");
        let kicks = left(4, true);
        assert!(kicks <= t::THORN_PATCH_TIME, "뒷발 + 가시 발은 보통 길이");
    }

    /// 볼링(0267): 모모의 마무리 차기에 맞은 적이 날아가 뒤의 적을 친다. 같은 자리에서 Naïl의 마무리는 날려 보내지 않는다.
    #[test]
    fn momo_finisher_bowls_the_foe_into_the_one_behind() {
        let behind_hit = |ch: Character, weapon: usize| {
            let mut w = doto();
            arm(&mut w, ch, weapon);
            w.player.pos = w.room.center() - vec2(60.0, 0.0);
            let a = dummy(&mut w, vec2(12.0, 0.0));
            let b = dummy(&mut w, vec2(42.0, 0.0));
            let hp = w.enemies[b].hp;
            combo(&mut w);
            run(&mut w, &Actions::default(), 40);
            assert!(w.enemies[a].hp < 99, "앞의 적은 맞았다");
            (hp - w.enemies[b].hp, w.stats.bowls)
        };
        let (momo, bowls) = behind_hit(Character::Momo, 4);
        assert!(
            momo >= t::BOWL_DAMAGE && bowls >= 1,
            "모모: 뒤의 적이 볼링에 맞았다 ({momo}, {bowls})"
        );
        let (nail, bowls) = behind_hit(Character::Mole, crate::equipment::STONE_CLAW);
        assert_eq!((nail, bowls), (0, 0), "Naïl의 마무리는 날려 보내지 않는다");
    }

    /// 볼링 한 번: 날아가는 적이 닿은 적은 한 번만 맞고(공도 되받지 않는다), 맞은 적도 날아간다. 느리면 치지 않는다.
    #[test]
    fn a_launched_foe_hits_what_it_touches_once() {
        let mut w = doto();
        w.player.pos = w.room.center() - vec2(60.0, 0.0);
        let a = dummy(&mut w, vec2(30.0, 0.0));
        let b = dummy(&mut w, vec2(46.0, 0.0));
        w.enemies[a].launched = t::LAUNCH_TIME;
        w.enemies[a].vel = vec2(260.0, 0.0);
        run(&mut w, &Actions::default(), 20);
        assert_eq!(w.enemies[b].hp, 99 - t::BOWL_DAMAGE, "한 번만");
        assert_eq!(w.enemies[a].hp, 99, "공은 되받지 않는다");
        assert_eq!(w.stats.bowls, 1);
        // 느린 적은 공이 아니다.
        let mut w = doto();
        let a = dummy(&mut w, vec2(30.0, 0.0));
        let b = dummy(&mut w, vec2(46.0, 0.0));
        w.enemies[a].launched = t::LAUNCH_TIME;
        w.enemies[a].vel = vec2(t::LAUNCH_MIN_SPEED * 0.5, 0.0);
        run(&mut w, &Actions::default(), 20);
        assert_eq!(w.enemies[b].hp, 99);
    }

    /// 한 번 던지기 = 한 번 벌기(0267): 부채꼴 둘이 같은 적 하나를 맞혀도 게이지는 한 타 몫 + 둘째의 `SP_CROWD`만.
    #[test]
    fn one_throw_earns_the_gauge_once_however_many_shots_land() {
        let mut w = doto();
        let e = dummy(&mut w, vec2(40.0, 0.0));
        let hp = w.enemies[e].hp;
        // 3타(부채꼴)만 보려고 2타까지 지나간 콤보 자리에서 시작.
        w.player.sp = 0.0;
        w.player.on_beat = false;
        let strike = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
        w.player.throw_shots_for_test(2, vec2(1.0, 0.0), strike);
        w.take_spawns();
        assert_eq!(w.toss.shots.len(), 2);
        w.player.pos = w.enemies[e].pos - vec2(14.0, 0.0);
        for s in &mut w.toss.shots {
            s.pos = w.player.pos;
            s.prev = s.pos;
            s.vel = vec2(t::ACORN_SPEED, 0.0);
        }
        run(&mut w, &Actions::default(), 20);
        assert!(hp - w.enemies[e].hp >= 2, "둘 다 맞았다");
        let one = t::SP_PER_HIT + t::SP_FINISHER_BONUS;
        assert!(
            (w.player.sp - one * (1.0 + t::SP_CROWD)).abs() < 1e-3,
            "게이지 {} — 한 타 몫 + 덤 {}",
            w.player.sp,
            one * (1.0 + t::SP_CROWD)
        );
    }

    /// 필살기 타격으로 게이지 되찾기(0267): 묻은 도토리가 터져 맞히면 맞힌 적마다 `SPECIAL_SP_PER_HIT`, 한 번에 `SPECIAL_SP_CAP`까지.
    #[test]
    fn special_hits_refund_some_gauge_up_to_a_cap() {
        let mut w = doto();
        for i in 0..10 {
            dummy(&mut w, vec2(30.0, -20.0 + i as f32 * 4.0));
        }
        w.player.sp = 0.0;
        w.player.special_sp_reset_for_test();
        w.toss.buried.push(Buried {
            pos: w.player.pos + vec2(30.0, 0.0),
            time: 0.0,
            fuse: 0.01,
            radius: 40.0,
            damage: 1,
            kind: StrikeKind::Burst,
        });
        run(&mut w, &Actions::default(), 3);
        assert!(
            (w.player.sp - t::SPECIAL_SP_CAP).abs() < 1e-3,
            "열 마리를 맞혀도 끝까지만: {}",
            w.player.sp
        );
        // 한 마리면 한 몫.
        let mut w = doto();
        dummy(&mut w, vec2(30.0, 0.0));
        w.player.sp = 0.0;
        w.toss.buried.push(Buried {
            pos: w.player.pos + vec2(30.0, 0.0),
            time: 0.0,
            fuse: 0.01,
            radius: 20.0,
            damage: 1,
            kind: StrikeKind::Burst,
        });
        run(&mut w, &Actions::default(), 3);
        assert!(
            (w.player.sp - t::SPECIAL_SP_PER_HIT).abs() < 1e-3,
            "{}",
            w.player.sp
        );
    }

    /// 꽃잎 발목끈(0246): 박자 창이 넓고, 박자에 맞춘 타는 기를 두 배로 채운다.
    #[test]
    fn petal_anklet_widens_the_beat_and_doubles_ki() {
        let mut w = doto();
        arm(&mut w, Character::Momo, crate::equipment::PETAL);
        assert!(w.player.beat_window() > t::BEAT_WINDOW * 1.5);
        w.player.sp = 0.0;
        w.player.on_beat = false;
        w.player.gain_sp(false, 1);
        let off = w.player.sp;
        w.player.sp = 0.0;
        w.player.on_beat = true;
        w.player.gain_sp(false, 2);
        assert!((w.player.sp - off * t::PETAL_BEAT_SP).abs() < 1e-4);
    }

    /// 터치 공격 버튼의 대기(2026-10-29): 휘두르는 동안 0에서 차오르고, 다 휘두르면 1.
    #[test]
    fn attack_button_refills_over_the_swing() {
        let mut w = doto();
        assert_eq!(w.player.attack_ready(), 1.0);
        w.tick(&press());
        let first = w.player.attack_ready();
        assert!(first < 0.5, "{first}");
        w.tick(&Actions::default());
        assert!(w.player.attack_ready() > first, "차오른다");
        run(&mut w, &Actions::default(), 40);
        assert_eq!(w.player.attack_ready(), 1.0);
    }

    /// 물수제비 돌(0452): 한 알이 앞의 적에서 튀어 뒤의 적까지 맞힌다(앞의 적은 한 번만). 도토리는 앞에서 멈춘다.
    #[test]
    fn skipping_stones_hop_on_to_the_next_foe() {
        for (weapon, reaches_back) in [
            (crate::equipment::SKIP, true),
            (crate::equipment::ACORN, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Doto, weapon);
            let front = dummy(&mut w, vec2(36.0, 0.0));
            let back = dummy(&mut w, vec2(66.0, 0.0));
            w.tick(&press());
            run(&mut w, &Actions::default(), 50);
            assert!(w.toss.shots.is_empty());
            assert_eq!(99 - w.enemies[front].hp, 1, "앞의 적은 한 번");
            assert_eq!(w.enemies[back].hp < 99, reaches_back, "무기 {weapon}");
        }
    }

    /// 가재 집게(0452): 마무리가 맞힌 적이 몸 앞까지 끌려온다(겹치지 않는다). 기본 발톱의 마무리는 밀어낸다.
    #[test]
    fn the_pincer_finisher_pulls_the_foe_in() {
        for (weapon, pulled) in [
            (crate::equipment::PINCER, true),
            (crate::equipment::Character::Mole.starting_weapon(), false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Mole, weapon);
            let e = dummy(&mut w, vec2(22.0, 0.0));
            let before = (w.enemies[e].pos - w.player.pos).length();
            let s = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            w.player.vel = Vec2::ZERO;
            run(&mut w, &Actions::default(), 40);
            let after = (w.enemies[e].pos - w.player.pos).length();
            assert_eq!(after < before, pulled, "무기 {weapon}: {before} → {after}");
            if pulled {
                let touch = t::PLAYER_RADIUS + w.enemies[e].radius();
                assert!(after >= touch && after <= touch + t::PINCER_STOP + 1.5);
            }
        }
    }

    /// 가재 집게(0452 · QA 0459): 가재는 맞으면 꼬리를 쳐 달아나지만, 집게 마무리에 잡히면 끌려온다.
    #[test]
    fn the_pincer_pulls_in_a_crayfish_too() {
        let mut w = doto();
        arm(&mut w, Character::Mole, crate::equipment::PINCER);
        let at = w.player.pos + vec2(22.0, 0.0);
        w.spawn_mob(Kind::Crayfish, at);
        let e = w.enemies.len() - 1;
        w.enemies[e].max_hp = 99;
        w.enemies[e].hp = 99;
        w.enemies[e].asleep = false;
        let before = (w.enemies[e].pos - w.player.pos).length();
        let s = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
        let mut deaths = Vec::new();
        w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
        w.player.vel = Vec2::ZERO;
        run(&mut w, &Actions::default(), 20);
        let after = (w.enemies[e].pos - w.player.pos).length();
        assert!(after < before, "{before} → {after}");
    }

    /// 말조개 투구(0452): 첫 박치기에도 맞은 적이 미끄러진다(볼링). 나무껍질 투구의 첫 타는 아니다.
    #[test]
    fn the_mussel_helm_sends_every_hit_sliding() {
        for (weapon, slides) in [
            (crate::equipment::MUSSEL, true),
            (crate::equipment::BARK, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Kongi, weapon);
            let e = dummy(&mut w, vec2(14.0, 0.0));
            let s = w.player.hit_strike_for_test(0, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            assert_eq!(w.enemies[e].launched > 0.0, slides, "무기 {weapon}");
        }
    }

    /// 단풍 씨앗(0458): 아무것도 안 맞히면 닿는 거리 끝에서 떠 있다가(도토리는 사라진다), 그 자리로 온 적을 맞힌다.
    /// 떠 있는 시간이 지나면 사라진다.
    #[test]
    fn samara_hovers_at_reach_end_and_catches_what_comes() {
        for (weapon, hovers) in [
            (crate::equipment::SAMARA, true),
            (crate::equipment::ACORN, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Doto, weapon);
            w.tick(&press());
            run(&mut w, &Actions::default(), 45);
            assert_eq!(!w.toss.shots.is_empty(), hovers, "무기 {weapon}");
            if !hovers {
                continue;
            }
            assert!(w.toss.shots[0].hovered);
            assert!(w.toss.shots[0].vel.length() <= t::SAMARA_DRIFT + 1e-3);
            // 떠 있는 자리로 적이 온다 → 맞고 씨앗은 진다.
            let at = w.toss.shots[0].pos;
            let off = at - w.player.pos;
            let e = dummy(&mut w, off);
            run(&mut w, &Actions::default(), 3);
            assert!(w.enemies[e].hp < 99, "떠 있는 씨앗에 맞는다");
            assert!(w.toss.shots.is_empty());
        }
        // 아무도 안 오면 떠 있는 시간 뒤에 사라진다.
        let mut w = doto();
        arm(&mut w, Character::Doto, crate::equipment::SAMARA);
        w.tick(&press());
        run(&mut w, &Actions::default(), 45);
        assert!(!w.toss.shots.is_empty());
        run(
            &mut w,
            &Actions::default(),
            (t::SAMARA_HOVER / t::TICK_DT) as usize + 10,
        );
        assert!(w.toss.shots.is_empty());
    }

    /// 말벌 침 발톱(0458): 적이 보는 쪽의 반대(등)에서 친 타는 두 배, 앞에서는 그대로. 기본 발톱은 어디서든 같다.
    #[test]
    fn the_sting_doubles_a_hit_from_behind() {
        for (weapon, rear_mul) in [
            (crate::equipment::STING, t::STING_REAR_MUL),
            (crate::equipment::Character::Mole.starting_weapon(), 1),
        ] {
            let mut dealt = Vec::new();
            for look in [vec2(-1.0, 0.0), vec2(1.0, 0.0)] {
                let mut w = doto();
                arm(&mut w, Character::Mole, weapon);
                let e = dummy(&mut w, vec2(14.0, 0.0));
                // 플레이어는 왼쪽: 적이 왼쪽을 보면 앞, 오른쪽을 보면 등.
                w.enemies[e].facing = look;
                let s = w.player.hit_strike_for_test(0, vec2(1.0, 0.0));
                let mut deaths = Vec::new();
                w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
                dealt.push(99 - w.enemies[e].hp);
            }
            assert!(dealt[0] > 0, "무기 {weapon}");
            assert_eq!(dealt[1], dealt[0] * rear_mul, "무기 {weapon}: {dealt:?}");
        }
    }

    /// 휘는 가지 각반(0458): 차기가 맞으면 맞은 적의 반대쪽으로 튕겨 물러난다(마무리는 더 멀리). 다른 각반은 그 자리에 선다.
    #[test]
    fn the_bough_kick_rebounds_off_the_foe() {
        for (weapon, idx, speed) in [
            (crate::equipment::BOUGH, 0, t::REBOUND_SPEED),
            (crate::equipment::BOUGH, 2, t::REBOUND_FINISH),
            (crate::equipment::Character::Momo.starting_weapon(), 0, 0.0),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Momo, weapon);
            dummy(&mut w, vec2(14.0, 0.0));
            let s = w.player.hit_strike_for_test(idx, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            let v = w.player.vel;
            assert!(
                (v.length() - speed).abs() < 1e-3,
                "무기 {weapon} {idx}: {v}"
            );
            assert!(speed == 0.0 || v.x < 0.0, "적의 반대쪽으로: {v}");
        }
    }

    /// 하늘소 뿔 투구(0458): 마무리가 맞힌 적은 콩이의 등 뒤로 넘어간다. 나무껍질 투구의 마무리는 앞으로 민다.
    #[test]
    fn the_horn_finisher_tosses_the_foe_behind() {
        for (weapon, behind) in [
            (crate::equipment::HORN, true),
            (crate::equipment::BARK, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Kongi, weapon);
            let e = dummy(&mut w, vec2(14.0, 0.0));
            let s = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            w.player.vel = Vec2::ZERO;
            run(&mut w, &Actions::default(), 30);
            let x = w.enemies[e].pos.x - w.player.pos.x;
            assert_eq!(x < 0.0, behind, "무기 {weapon}: {x}");
        }
    }

    /// 사마귀 낫 발톱(0463): 손 타격이 맞으면 조금 뒤 둘째 날이 같은 적을 한 번 더 벤다. 기본 발톱은 한 번뿐.
    #[test]
    fn the_scythe_cuts_twice() {
        for (weapon, echo) in [
            (crate::equipment::SCYTHE, t::SCYTHE_ECHO_DAMAGE),
            (crate::equipment::Character::Mole.starting_weapon(), 0),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Mole, weapon);
            let e = dummy(&mut w, vec2(14.0, 0.0));
            // 첫 틱에 매듭(체력 배율)이 걸려 체력이 다시 찬다 — 그 뒤에 친다.
            run(&mut w, &Actions::default(), 1);
            w.enemies[e].hp = 99;
            let s = w.player.hit_strike_for_test(0, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            let first = 99 - w.enemies[e].hp;
            assert!(first > 0);
            run(
                &mut w,
                &Actions::default(),
                (t::SCYTHE_ECHO / t::TICK_DT) as usize + 6,
            );
            assert_eq!(99 - w.enemies[e].hp, first + echo, "무기 {weapon}");
            assert!(w.toss.nicks.is_empty());
        }
    }

    /// 끈끈이 덧신(0463): 마무리가 맞힌 적 밑에 자국이 남고, 자국 위의 적은 느려진다(플레이어는 안 붙는다). 기본 각반은 자국이 없다.
    #[test]
    fn the_goo_finisher_leaves_slime_that_slows_foes() {
        for (weapon, goo) in [
            (crate::equipment::GOO, true),
            (crate::equipment::Character::Momo.starting_weapon(), false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Momo, weapon);
            dummy(&mut w, vec2(14.0, 0.0));
            let s = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            assert_eq!(w.toss.goo.len(), usize::from(goo), "무기 {weapon}");
            if !goo {
                continue;
            }
            let at = w.toss.goo[0].pos;
            let off = at - w.player.pos;
            let b = dummy(&mut w, off);
            // 마무리의 멈춤(히트스톱)이 풀린 뒤까지.
            run(&mut w, &Actions::default(), 20);
            assert!(w.enemies[b].burr > 0.0, "자국 위의 적이 느려진다");
            w.player.pos = at;
            run(&mut w, &Actions::default(), 2);
            assert_eq!(w.player.web_stick, 0.0, "플레이어는 안 붙는다");
            run(
                &mut w,
                &Actions::default(),
                (t::GOO_TIME / t::TICK_DT) as usize + 2,
            );
            assert!(w.toss.goo.is_empty(), "마른다");
        }
    }

    /// 진흙 덩이(0463): 앞의 적을 넘어 날아가 끝에서 터진다 — 앞의 적은 안 맞고 끝 둘레의 적이 맞는다. 도토리는 앞의 적에 맞는다.
    #[test]
    fn the_clod_sails_over_the_front_foe_and_splats_at_the_end() {
        for (weapon, lob) in [
            (crate::equipment::CLOD, true),
            (crate::equipment::ACORN, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Doto, weapon);
            let near = dummy(&mut w, vec2(36.0, 0.0));
            w.tick(&press());
            for _ in 0..10 {
                if !w.toss.shots.is_empty() {
                    break;
                }
                w.tick(&Actions::default());
            }
            assert_eq!(w.toss.shots.len(), 1);
            let shot = &w.toss.shots[0];
            let end = shot.pos + shot.vel.normalize_or_zero() * shot.left;
            let off = end - w.player.pos;
            let far = dummy(&mut w, off + vec2(0.0, 6.0));
            run(&mut w, &Actions::default(), 60);
            assert!(w.toss.shots.is_empty());
            assert_eq!(w.enemies[near].hp == 99, lob, "무기 {weapon}: 앞의 적");
            assert_eq!(w.enemies[far].hp < 99, lob, "무기 {weapon}: 끝의 적");
        }
    }

    /// 도토리 깍정이 투구(0463): 마무리가 맞으면 둘레의 다른 적이 바깥으로 밀리고 선다(피해 없음). 나무껍질 투구는 둘레를 안 민다.
    #[test]
    fn the_cup_finisher_rings_and_pushes_the_crowd() {
        for (weapon, ring) in [
            (crate::equipment::CUP, true),
            (crate::equipment::BARK, false),
        ] {
            let mut w = doto();
            arm(&mut w, Character::Kongi, weapon);
            dummy(&mut w, vec2(14.0, 0.0));
            let side = dummy(&mut w, vec2(-22.0, 4.0));
            let s = w.player.hit_strike_for_test(2, vec2(1.0, 0.0));
            let mut deaths = Vec::new();
            w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
            let e = &w.enemies[side];
            assert_eq!(e.hp, 99, "울림은 피해가 없다");
            assert_eq!(e.vel.x < 0.0, ring, "무기 {weapon}: 바깥으로 — {}", e.vel);
        }
    }
}
