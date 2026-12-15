//! 까치 내외 마리와 모리(2장 수관 마을의 주인, 0409 — `regions.md` "주인 — 까치 내외"): 꼭대기 둥지 양옆의 까치 둘.
//!
//! 한 마리의 손(내리꽂기·잡동사니·날개로 밀기)은 `enemy/boss.rs magpie_next`가, 둘 사이의 일은 여기가 맡는다 —
//! 내리꽂기는 번갈아(하나가 겨누거나 꽂는 동안 다른 하나의 차례를 미룬다), 몇 번째마다 둘이 함께(띠 둘이 엇갈린다 — 그 뒤 둘 다 빈틈),
//! 하나가 물러나면 남은 하나가 깬다(`rouse`), 둘 다 물러나면 싸움 끝(`Fact::KeeperCalm`).
//! 떨어진 잡동사니는 황새의 가지와 같은 `Yard::branches`(X 원으로 떨어진다)로 두되 땅에 닿으면 걸림돌이다.
//! 날개로 밀기는 다치지 않고 둥지에서 바깥으로 민다 — 꼭대기 가장자리는 다 허공이라 떨어질 수 있다(떨어지면 `magpie_fall`).

use super::*;
use crate::enemy::State;
use crate::ventures::Fact;
use crate::wild;

/// 날개로 밀 때 흩날리는 깃(검정·흰 — 까치 빛).
const PLUME_DARK: Color = Color::new(0.14, 0.16, 0.22, 1.0);
const PLUME_WHITE: Color = Color::new(0.92, 0.93, 0.95, 1.0);
/// 잡동사니가 떨어진 자리의 반짝임·티끌.
const JUNK_GLINT: Color = Color::new(0.86, 0.84, 0.76, 1.0);

/// 까치인가(마리·모리).
pub(crate) fn is_magpie(k: Kind) -> bool {
    matches!(k, Kind::Mari | Kind::Mori)
}

impl World {
    /// 이 지도가 까치 내외의 꼭대기인가: 주인 자리가 있고 까치 자리 `!`가 둘이다.
    pub(crate) fn is_duo(&self) -> bool {
        self.keeper.is_some() && self.magpie_perches().len() == 2
    }

    /// 까치 자리 둘(서 = 마리, 동 = 모리 — 지도 글자 `!`의 차례).
    pub(crate) fn magpie_perches(&self) -> Vec<Vec2> {
        let Some(r) = self.adv.region.filter(|_| self.adv.place == Place::Wild) else {
            return Vec::new();
        };
        wild::cells_of(wild::REGIONS[r].rows, wild::STORK_MARK)
    }

    /// 까치 내외를 기록대로 세운다(`sync_keeper`의 꼭대기 갈래): 없을 때면 둘 다 걷고, 있을 때면 제자리에 하나씩 —
    /// 싸움 전엔 자고, 물러난 뒤엔(풀림) 제자리에 앉아 있다.
    pub(super) fn sync_magpies(&mut self, state: crate::lore::Keeper) {
        let Some(k) = self.keeper else { return };
        let calm = state == crate::lore::Keeper::Calm || self.has_fact(Fact::KeeperCalm);
        if state == crate::lore::Keeper::Away {
            self.enemies.retain(|e| !is_magpie(e.kind));
            self.yard = None;
            return;
        }
        // 새 바구니가 오르내린 뒤(0413)엔 둘이 가지 층 승강대 곁에 가 있다 — 새로 지은 꼭대기에는 세우지 않는다
        // (C-7을 본 이 월드엔 그대로 둔다: 둘이 둥지에서 내려다보는 장면).
        let away = crate::lore::lift_running(&self.adv.lore) && !self.canopy_told;
        let perches = if away {
            Vec::new()
        } else {
            self.magpie_perches()
        };
        for (kind, at) in [Kind::Mari, Kind::Mori].into_iter().zip(perches) {
            if self.enemies.iter().any(|e| e.kind == kind) {
                continue;
            }
            let mut e = Enemy::new(kind, at);
            e.guard = Some(k.nest);
            e.asleep = true;
            e.facing = (k.nest - at).normalize_or(vec2(0.0, 1.0));
            e.apply_knots(self.knots, self.tell_mul);
            // 둘이 같은 때 겨누지 않게 모리는 조금 늦게 시작한다.
            e.fire_cd = if kind == Kind::Mori {
                t::MAGPIE_TURN_GAP * 2.0
            } else {
                t::MAGPIE_TURN_GAP
            };
            if calm {
                e.hp = 0;
                e.spent = true;
                e.state = State::Rest { time: 0.0 };
            }
            self.enemies.push(e);
        }
        if self.yard.is_none() {
            self.yard = Some(wild::Yard {
                calm,
                junk: true,
                ..Default::default()
            });
        }
    }

    /// 꼭대기의 주인 한 틱(`keeper_tick`의 꼭대기 갈래): 기다리면 둘레를 볼 틈 뒤 한 번 `KeeperNear`, 싸움이면 싸움터에
    /// 들어설 때 둘 다 깬다(꼭대기는 지도 전체가 싸움터 — 떠나는 길은 사다리뿐이라 싸움 중엔 막힌다).
    pub(super) fn magpie_keep(&mut self, state: crate::lore::Keeper) {
        let Some(k) = self.keeper else { return };
        let p = self.player.pos;
        match state {
            crate::lore::Keeper::Waiting => {
                let looked = self.time - self.here_since > t::CANOPY_ARRIVE_WAIT;
                if k.inside(p) && !k.asked && looked {
                    if let Some(k) = self.keeper.as_mut() {
                        k.asked = true;
                    }
                    self.adv.events.push(crate::adventure::AdvEvent::KeeperNear);
                }
            }
            crate::lore::Keeper::Fighting if k.inside(p) => {
                for e in self
                    .enemies
                    .iter_mut()
                    .filter(|e| e.alive && is_magpie(e.kind) && e.asleep && !e.spent)
                {
                    e.wake_now();
                    e.facing = (p - e.pos).normalize_or(vec2(0.0, 1.0));
                }
            }
            _ => {}
        }
    }

    /// 까치 내외 한 틱(적이 움직인 뒤, `stork_tick` 곁): 번갈아·함께·혼자 남으면 깨기·둘 다 물러나면 끝, 날개에 밀린 몸,
    /// 걸림돌이 된 잡동사니.
    pub(super) fn magpie_tick(&mut self, dt: f32) {
        if !self.yard.as_ref().is_some_and(|y| y.junk) {
            return;
        }
        self.magpie_turns();
        self.magpie_rouse();
        self.magpie_shove(dt);
        self.junk_block();
    }

    /// 내리꽂기 차례(말벌 `wasp_turns`와 같은 꼴): 하나가 겨누거나 꽂는 동안 다른 하나의 차례를 미룬다. 둘 다 차례가 되었고
    /// 내리꽂은 수가 `MAGPIE_TOGETHER_EVERY`의 자리면 둘이 함께 겨눈다 — 둘의 띠는 플레이어 자리에서 엇갈린다.
    /// 함께 꽂은 뒤 둘 다 `MAGPIE_TOGETHER_REST` 쉰다(빈틈).
    fn magpie_turns(&mut self) {
        let mut started = 0;
        let mut together_rest = Vec::new();
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if !e.alive || !is_magpie(e.kind) || e.spent {
                continue;
            }
            if matches!(e.state, State::Windup { time } if time <= 0.0) {
                if started > 0 {
                    // 같은 틱에 둘이 혼자 겨누기 시작했다 — 늦은 쪽은 차례를 미룬다(함께는 월드가 고른 때만).
                    e.state = State::Approach;
                    e.pattern = e.pattern.saturating_sub(1);
                    e.hold_turn(t::MAGPIE_TURN_GAP);
                    continue;
                }
                started += 1;
            }
            // 함께 꽂은 까치(`summons` = 1)가 쉬기 시작했다 — 빈틈을 늘린다.
            if e.summons == 1 && matches!(e.state, State::Rest { .. } | State::Stunned { .. }) {
                together_rest.push(i);
            }
        }
        for i in together_rest {
            let e = &mut self.enemies[i];
            e.summons = 0;
            if let State::Rest { time } = e.state {
                e.state = State::Rest {
                    time: time.max(t::MAGPIE_TOGETHER_REST),
                };
            }
        }
        let Some(y) = self.yard.as_mut() else { return };
        y.dives += started;
        let busy = self.enemies.iter().any(|e| {
            e.alive
                && is_magpie(e.kind)
                && !e.spent
                && matches!(e.state, State::Windup { .. } | State::Charge { .. })
        });
        let ready: Vec<usize> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.alive
                    && is_magpie(e.kind)
                    && !e.spent
                    && !e.asleep
                    && matches!(e.state, State::Approach)
            })
            .map(|(i, _)| i)
            .collect();
        let left = self
            .enemies
            .iter()
            .filter(|e| e.alive && is_magpie(e.kind) && !e.spent)
            .count();
        let mut due = (y.dives + 1).is_multiple_of(t::MAGPIE_TOGETHER_EVERY);
        if due && left < 2 {
            // 혼자 남았으면 함께는 없다 — 그 차례는 건너뛴다.
            y.dives += 1;
            due = false;
        }
        if !busy && due && ready.len() == 2 {
            // 둘이 함께: 둘 다 지금 겨눈다(엇갈리는 띠 둘). 한 번으로 센다.
            let p = self.player.pos;
            for &i in &ready {
                let e = &mut self.enemies[i];
                e.facing = (p - e.pos).normalize_or(vec2(0.0, 1.0));
                e.pattern += 1;
                e.summons = 1;
                e.fire_cd = e.sp().fire_every;
                e.state = State::Windup { time: 0.0 };
            }
            if let Some(y) = self.yard.as_mut() {
                y.dives += 1;
            }
            self.juice.audio.play(sfx::Id::Glint);
            return;
        }
        if busy || due {
            // 하나가 꽂는 동안, 그리고 둘이 함께 할 차례(짝이 돌아올 때까지)엔 혼자 겨누지 않는다.
            for &i in &ready {
                self.enemies[i].hold_turn(t::MAGPIE_TURN_GAP);
            }
        }
    }

    /// 하나가 물러나면 남은 하나가 깬다(명세 "빨라지고, 떨구는 것이 는다"). 둘 다 물러나면 싸움이 끝난다 —
    /// 잡동사니를 치우고 `Fact::KeeperCalm`(앱이 흥정 장면을 튼다).
    fn magpie_rouse(&mut self) {
        let spent = self
            .enemies
            .iter()
            .filter(|e| is_magpie(e.kind) && e.spent)
            .count();
        let total = self.enemies.iter().filter(|e| is_magpie(e.kind)).count();
        if total == 0 {
            return;
        }
        if spent == total {
            let Some(y) = self.yard.as_mut() else { return };
            if !y.calm {
                y.calm = true;
                y.branches.clear();
                y.shove = None;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::Venture(Fact::KeeperCalm));
                if let Some(r) = self.adv.region {
                    self.adv.facts.push((r, Fact::KeeperCalm));
                }
                let at: Vec<Vec2> = self
                    .enemies
                    .iter()
                    .filter(|e| is_magpie(e.kind))
                    .map(|e| e.pos)
                    .collect();
                for q in at {
                    burst(&mut self.juice.fx, q, 6, PLUME_DARK, 50.0);
                    burst(&mut self.juice.fx, q, 4, PLUME_WHITE, 40.0);
                }
                self.juice.audio.play(sfx::Id::Unbind);
            }
            return;
        }
        if spent == 0 {
            return;
        }
        let mut roused = Vec::new();
        for e in self
            .enemies
            .iter_mut()
            .filter(|e| e.alive && is_magpie(e.kind) && !e.spent && !e.roused && !e.asleep)
        {
            e.rouse_alone();
            roused.push(e.pos);
        }
        for at in roused {
            self.rouse_fx(at);
        }
    }

    /// 까치가 날개로 밀었다(`enemy::Event::Push`): 원판 안의 걷는 플레이어를 둥지에서 바깥으로 민다 — 다치지 않는다.
    /// 땅속·뛰는 중은 밑·위로 지나간다.
    pub(super) fn magpie_push(&mut self, at: Vec2) {
        burst(&mut self.juice.fx, at, 6, PLUME_DARK, 60.0);
        burst(&mut self.juice.fx, at, 4, PLUME_WHITE, 50.0);
        self.juice.audio.play(sfx::Id::Dodge);
        let p = self.player.pos;
        let rr = t::MAGPIE_PUSH_R + self.player.radius();
        if !self.player.on_foot() || !self.player.is_alive() || p.distance_squared(at) > rr * rr {
            return;
        }
        let from = self.keeper.map(|k| k.nest).unwrap_or(at);
        let dir = (p - from).normalize_or((p - at).normalize_or(vec2(0.0, 1.0)));
        if let Some(y) = self.yard.as_mut() {
            y.shove = Some((dir, t::MAGPIE_PUSH_TIME));
        }
        self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
    }

    /// 날개에 밀린 몸: 남은 시간 동안 미는 쪽으로(벽에 막히고, 허공이면 떨어진다 — `air_falls`).
    fn magpie_shove(&mut self, dt: f32) {
        let Some(y) = self.yard.as_mut() else { return };
        let Some((dir, left)) = y.shove else { return };
        let left = left - dt;
        y.shove = (left > 0.0).then_some((dir, left));
        if !self.player.on_foot() || !self.player.is_alive() || self.air_fall.is_some() {
            return;
        }
        let r = self.player.radius();
        let from = self.player.pos;
        // 두두의 깃(0412)이면 절반만 밀린다.
        self.player.pos += dir * t::MAGPIE_PUSH_SPEED * self.player.stats.wind * dt;
        self.room.sweep_circle(from, &mut self.player.pos, r);
        if (self.time * 20.0) as i32 % 3 == 0 {
            puff(
                &mut self.juice.fx,
                self.player.pos + vec2(0.0, 4.0),
                1,
                PLUME_WHITE,
                4.0,
                0.3,
            );
        }
    }

    /// 땅에 닿은 잡동사니는 걸림돌: 걷는 플레이어는 비켜 간다(벽처럼 밀어낸다).
    fn junk_block(&mut self) {
        let Some(y) = self.yard.as_ref() else { return };
        if !self.player.on_foot() {
            return;
        }
        let r = self.player.radius() + t::MAGPIE_JUNK_R;
        for b in y.branches.iter().filter(|b| b.lying()) {
            let d = self.player.pos - b.pos;
            let len = d.length();
            if len < r {
                self.player.pos = b.pos + d.normalize_or(vec2(0.0, 1.0)) * r;
            }
        }
    }

    /// 까치가 잡동사니를 떨군다(`enemy::Event::Branches`의 꼭대기 갈래): 플레이어 발밑 하나와 둘레에 — 걸을 수 있는 자리만
    /// (허공 위에는 떨구지 않는다). 짝이 물러나 혼자 남았으면 더 많이.
    pub(super) fn drop_junk(&mut self) {
        let p = self.player.pos;
        let roused = self
            .enemies
            .iter()
            .any(|e| is_magpie(e.kind) && e.roused && !e.spent);
        let n = if roused {
            t::MAGPIE_JUNK_ROUSED
        } else {
            t::MAGPIE_JUNK
        };
        let turn = self.time * 1.7;
        let mut spots = vec![p];
        for i in 1..n {
            let a = turn + i as f32 * std::f32::consts::TAU / (n - 1).max(1) as f32;
            let q = p + vec2(a.cos(), a.sin()) * t::MAGPIE_JUNK_SPREAD;
            if !self.room.is_solid(q, t::MAGPIE_JUNK_R) && !self.room.over_air(q) {
                spots.push(q);
            }
        }
        if let Some(y) = self.yard.as_mut() {
            y.branches.extend(spots.into_iter().map(wild::Branch::junk));
        }
        self.juice.audio.play(sfx::Id::Glint);
    }

    /// 잡동사니가 땅에 닿았다(`stork_tick`이 모은 자리): 반짝·티끌.
    pub(super) fn junk_thud(&mut self, at: Vec2) {
        puff(&mut self.juice.fx, at, 3, JUNK_GLINT, 6.0, 0.4);
        self.juice.fx.push(glint(at + vec2(0.0, -3.0), WHITE, 0.4));
        self.juice.audio.play(sfx::Id::WallHit);
    }

    /// 꼭대기에서 허공으로 떨어졌다(오른 자리로 되돌아온다, `start_air_fall`): 까치들은 제자리로 돌아가 쉰다(체력은 안 찬다),
    /// 떨어지던·누운 잡동사니는 치운다.
    pub(super) fn magpie_fall(&mut self) {
        let perches = self.magpie_perches();
        for e in self
            .enemies
            .iter_mut()
            .filter(|e| e.alive && is_magpie(e.kind) && !e.spent)
        {
            if let Some(at) = perches.get(if e.kind == Kind::Mori { 1 } else { 0 }) {
                e.pos = *at;
                e.prev_pos = *at;
            }
            e.vel = Vec2::ZERO;
            e.summons = 0;
            e.state = State::Rest {
                time: t::MAGPIE_FALL_REST,
            };
        }
        if let Some(y) = self.yard.as_mut() {
            y.branches.clear();
            y.shove = None;
        }
    }
}
