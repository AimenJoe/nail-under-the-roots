//! 조청 할배(2장 바람 너머의 주인, 0437 — `regions.md` "주인 — 바람길의 파수자"): 바람 고개의 규칙(`crate::warden::Pass`)을
//! 월드에 얹는다.
//!
//! 할배의 손(줄 쏘기·찍기·바람)은 `enemy/boss.rs warden_next`가 고르고, 여기는 그 손이 남긴 일과 싸움의 흐름을 맡는다:
//! 깨우기(`warden_keep` — 다가가면, 떠나도 되돌리지 않는다), 가운데 섬 밖으로 나서지 않기, 바람이 미는 것(틈이 있다),
//! 단계(체력 ⅔·⅓)마다 끊을 줄을 적어 주고 끊긴 줄을 허공으로·되돌리기, 3단계에 줄이 걸릴 때마다 건너오는 이웃,
//! 끝(체력이 다하면)의 굵은 줄 — 받아쳐 잡고 말뚝까지 걸어가 걸기, 세 번이면 `Fact::KeeperCalm`.

use super::*;
use crate::adventure::{AdvEvent, WardenBeat};
use crate::enemy::State;
use crate::ventures::Fact;
use crate::warden::Throw;

/// 줄이 끊기고 걸릴 때 튀는 실 보푸라기(꿀빛 거미줄).
const SILK: Color = Color::new(0.94, 0.86, 0.62, 1.0);
/// 찍은 자리에 튀는 바위 부스러기.
const GRIT: Color = Color::new(0.62, 0.58, 0.52, 1.0);

impl World {
    /// 이 지도의 할배(쓰러지지 않는다 — 물러난 것 포함, 하나뿐이다).
    fn warden_index(&self) -> Option<usize> {
        self.enemies
            .iter()
            .position(|e| e.alive && e.kind == Kind::Warden)
    }

    /// 주인 틀의 바람 고개 갈래(`keeper_tick`에서): 기다리는 동안 할배 곁 `WARDEN_NEAR_R` 안에 서면 한 번 `KeeperNear`
    /// (앱이 B-4를 틀고 `warden`을 시작), 싸움이면 다가갈 때 깬다. 고개 전체가 싸움터라 떠나도 둥지로 되돌리지 않는다 —
    /// 줄이 끊겨 건너편 섬에 남은 채로도 싸움은 이어진다.
    pub(super) fn warden_keep(&mut self, state: crate::lore::Keeper) {
        let Some(k) = self.keeper else { return };
        let p = self.player.pos;
        let near = p.distance(k.at) <= t::WARDEN_NEAR_R;
        match state {
            crate::lore::Keeper::Waiting => {
                if near && !k.asked {
                    if let Some(k) = self.keeper.as_mut() {
                        k.asked = true;
                    }
                    self.adv.events.push(AdvEvent::KeeperNear);
                }
            }
            crate::lore::Keeper::Fighting => {
                let Some(i) = self.warden_index() else { return };
                let e = &mut self.enemies[i];
                if e.asleep && near && !e.spent {
                    e.wake_now();
                    e.facing = (p - e.pos).normalize_or(vec2(0.0, 1.0));
                }
            }
            crate::lore::Keeper::Away | crate::lore::Keeper::Calm => {}
        }
    }

    /// 고개의 싸움이 이는 중인가: 할배가 깨어난 뒤(단계 1~3)부터 끝의 받아서 걸기가 다 끝나기 전까지(0439).
    /// 그동안 고개를 나가는 길목은 닫힌다(`way_trigger`).
    pub fn warden_fighting(&self) -> bool {
        self.pass.as_ref().is_some_and(|p| p.phase > 0 && !p.calm)
    }

    /// 쓰러져 다시 설 때(`wild_respawn`): 줄은 다 걸리고 단계도 처음부터, 건너온 이웃은 말뚝으로.
    pub(super) fn pass_respawn(&mut self) {
        if self.pass.is_none() {
            return;
        }
        let Some(r) = self.adv.region else { return };
        self.pass = crate::warden::Pass::parse(crate::wild::REGIONS[r].rows);
        if !self.companion_lore {
            self.companion = None;
        }
        self.warden_air();
    }

    /// 주인이 기록대로 선 뒤(`sync_keeper`): 풀린 기록이면 세 줄이 다 걸린 채(다리), 싸움은 다시 일지 않는다.
    pub(super) fn sync_pass(&mut self, calm: bool) {
        if let Some(p) = self.pass.as_mut().filter(|_| calm) {
            p.phase = 4;
            p.hung = crate::warden::HANGS;
            p.calm = true;
            p.held = false;
            p.throw = None;
        }
        // 줄다리(0440)도 풀린 기록이면 놓인 채.
        self.warden_air();
    }

    /// 풀린 할배가 줄다리 한끝(지도 글자 `6`)에 앉는다(B-6 끝 `Cue::WardenSeat` · 풀린 기록으로 지은 월드의 `sync_keeper`, 0440).
    /// 줄다리 쪽(동쪽)을 본다.
    pub(crate) fn seat_warden(&mut self) {
        let Some(at) = self.wild_mark(crate::wild::WARDEN_SEAT) else {
            return;
        };
        let Some(i) = self.warden_index() else { return };
        let e = &mut self.enemies[i];
        e.pos = at;
        e.prev_pos = at;
        e.facing = vec2(1.0, 0.0);
        e.seated = true;
    }

    /// 끊기고 걸린 줄대로 허공·줄 칸을 다시 놓는다.
    pub(super) fn warden_air(&mut self) {
        if let Some(p) = self.pass.as_ref() {
            let (air, bridges) = p.air_and_bridges();
            self.room.set_air(air, bridges);
        }
    }

    /// 바람 고개 한 틱(`keeper_tick` 뒤, 적 이벤트 앞).
    pub(super) fn warden_tick(&mut self, dt: f32) {
        let Some(pass) = self.pass.as_mut() else {
            return;
        };
        pass.stomps.clear();
        pass.cuts.clear();
        if pass.calm {
            return;
        }
        let Some(i) = self.warden_index() else { return };
        let (asleep, spent, hp, max) = {
            let e = &self.enemies[i];
            (e.asleep, e.spent, e.hp, e.max_hp)
        };
        if asleep && !spent {
            return;
        }
        // 가운데 섬 밖으로는 나서지 않는다(허공·줄 위로 밀려나면 되돌린다).
        self.warden_hold(i);
        // 단계: 체력 ⅔·⅓, 다하면 끝.
        let to = crate::warden::phase_of(hp, max).max(1);
        let Some(pass) = self.pass.as_mut() else {
            return;
        };
        if to > pass.phase {
            let from = pass.phase;
            let hung = pass.enter(to);
            if !hung.is_empty() {
                self.warden_air();
                self.warden_rehung(&hung);
            }
            match to {
                2 if from >= 1 => self
                    .adv
                    .events
                    .push(AdvEvent::WardenBeat(WardenBeat::Close)),
                3 => {
                    // 첫 이웃(모모 "띄워!")은 B-5의 장면 끝에 말한다 — 한 틱에 장면 둘은 틀지 못한다.
                    self.adv.events.push(AdvEvent::WardenBeat(WardenBeat::Rise));
                    self.warden_join(false);
                }
                4 => {
                    self.enemies[i].goal = None;
                    // 건너온 이웃들은 말뚝으로 돌아간다(끝은 Naïl 혼자 받는다).
                    if !self.companion_lore {
                        self.companion = None;
                    }
                    self.warden_air();
                    self.adv
                        .events
                        .push(AdvEvent::WardenBeat(WardenBeat::Spent));
                }
                _ => {}
            }
        }
        let phase = self.pass.as_ref().map_or(0, |p| p.phase);
        if phase >= 4 {
            self.warden_finale(dt, i);
            return;
        }
        // 끊긴 줄을 다시 건다(말뚝 곁의 사람들). 3단계면 줄마다 이웃 하나가 건너온다.
        let hung = self.pass.as_mut().map(|p| p.tick(dt)).unwrap_or_default();
        if !hung.is_empty() {
            self.warden_air();
            self.warden_rehung(&hung);
            if phase == 3 {
                for _ in &hung {
                    self.warden_join(true);
                }
            }
        }
        self.warden_cut(i, phase);
        self.warden_gust(dt);
    }

    /// 할배가 가운데 섬 밖(허공·줄 위)으로 밀려났으면 되돌린다 — 처음 자리 쪽으로.
    fn warden_hold(&mut self, i: usize) {
        let home = self.keeper.map(|k| k.at);
        let e = &mut self.enemies[i];
        let off = |room: &Room, q: Vec2| room.over_air(q) || room.over_bridge(q);
        if off(&self.room, e.pos) {
            e.pos = if off(&self.room, e.prev_pos) {
                home.unwrap_or(e.prev_pos)
            } else {
                e.prev_pos
            };
            e.vel = Vec2::ZERO;
        }
    }

    /// 다시 걸린 줄: 줄 칸마다 보푸라기, 한 번 '팽'.
    fn warden_rehung(&mut self, hung: &[usize]) {
        let Some(p) = self.pass.as_ref() else { return };
        let cells: Vec<Vec2> = hung
            .iter()
            .filter_map(|i| p.strands.get(*i))
            .flat_map(|s| s.cells.iter().copied())
            .collect();
        for c in cells {
            puff(&mut self.juice.fx, c, 2, SILK, 8.0, 0.5);
        }
        self.juice.audio.play(sfx::Id::Unbind);
    }

    /// 3단계에 줄이 걸렸다: 차례의 이웃이 건너편 끝에서 건너온다(동행 — 함께 치기 한 번 몫으로 손 칸을 채운다).
    fn warden_join(&mut self, say: bool) {
        let Some(p) = self.pass.as_mut() else { return };
        let Some(who) = p.join_next() else { return };
        // 건너오는 자리: 플레이어에게 가장 가까운 걸린 줄의 가운데 섬 쪽 끝.
        let me = self.player.pos;
        let at = p
            .strands
            .iter()
            .filter(|s| s.whole())
            .map(|s| s.ends.0)
            .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)))
            .unwrap_or(me + vec2(16.0, 4.0));
        self.companion = Some(crate::wild::Companion::new(who, at));
        self.companion_lore = false;
        self.hand.fill = 1.0;
        burst(&mut self.juice.fx, at, 8, SILK, 40.0);
        if say {
            self.adv
                .events
                .push(AdvEvent::WardenBeat(WardenBeat::Join(who)));
        }
    }

    /// 2·3단계의 줄 끊기: 끊을 때가 되면 가장 가까운 걸린 줄 앞을 할배에게 적어 주고(`goal`), 그 앞에서 흔든 시간이 다 차면 끊는다.
    fn warden_cut(&mut self, i: usize, phase: u8) {
        if !(2..=3).contains(&phase) {
            return;
        }
        let Some(p) = self.pass.as_mut() else { return };
        let e = &mut self.enemies[i];
        let busy = matches!(
            e.state,
            State::Aim { .. } | State::Lash { .. } | State::Thump { .. } | State::Howl { .. }
        );
        if e.goal.is_none() && !busy {
            e.goal = p.goal(e.pos);
        }
        let shake = if phase >= 3 {
            t::WARDEN_CUT_TIME_P3
        } else {
            t::WARDEN_CUT_TIME
        };
        let State::Gather { time } = e.state else {
            return;
        };
        if time < shake {
            return;
        }
        let at = e.goal.take().unwrap_or(e.pos);
        e.state = State::Rest { time: e.sp().rest };
        if let Some(k) = p.cut_near(at) {
            p.cuts.push(at);
            let cells = p.strands[k].cells.clone();
            self.warden_air();
            for c in cells {
                puff(&mut self.juice.fx, c, 2, SILK, 10.0, 0.6);
            }
            self.juice.audio.play(sfx::Id::Snip);
            self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
        }
    }

    /// 지금 흔들리는 줄(끊으러 와서 흔드는 중이면 그 줄 번호와 진행 0..1 — 그림이 떤다).
    pub fn warden_shaking(&self) -> Option<(usize, f32)> {
        let p = self.pass.as_ref()?;
        let e = self.enemies.get(self.warden_index()?)?;
        let State::Gather { time } = e.state else {
            return None;
        };
        if time <= 0.0 {
            return None;
        }
        let g = e.goal?;
        let shake = if p.phase >= 3 {
            t::WARDEN_CUT_TIME_P3
        } else {
            t::WARDEN_CUT_TIME
        };
        let k = p
            .strands
            .iter()
            .position(|s| s.whole() && s.ends.0.distance(g) <= t::WARDEN_CUT_REACH)?;
        Some((k, (time / shake).min(1.0)))
    }

    /// 할배의 바람이 지금 부나(앞다리를 다 든 뒤 `WARDEN_GUST_ON`초 불고 `WARDEN_GUST_OFF`초 잦는다 — 그 틈에 다가간다).
    pub fn warden_gusting(&self) -> Option<Vec2> {
        let e = self.enemies.get(self.warden_index()?)?;
        let State::Howl { time } = e.state else {
            return None;
        };
        let k = time - t::WARDEN_GUST_WARN;
        (k >= 0.0 && k % (t::WARDEN_GUST_ON + t::WARDEN_GUST_OFF) < t::WARDEN_GUST_ON)
            .then_some(e.pos)
    }

    /// 바람이 부는 동안 걷는 플레이어를 할배에게서 바깥으로 민다(다치지 않는다 — 섬 가장자리면 허공으로 떨어진다).
    fn warden_gust(&mut self, dt: f32) {
        let Some(from) = self.warden_gusting() else {
            return;
        };
        if !self.player.on_foot() || !self.player.is_alive() {
            return;
        }
        let d = (self.player.pos - from).normalize_or(vec2(0.0, 1.0));
        let r = self.player.radius();
        self.player.pos += d * t::WARDEN_GUST_PUSH * self.player.stats.wind * dt;
        self.room.resolve_circle(&mut self.player.pos, r);
    }

    /// 끝 — 받아서 건다: 굵은 줄이 날아오고, 날아온 끝을 받아치면 잡는다. 쥔 채 차례의 말뚝에 닿으면 건다. 떨어지면 놓친다.
    fn warden_finale(&mut self, dt: f32, i: usize) {
        let hold = self.enemies[i].pos;
        let falling = self.air_fall.is_some();
        let Some(p) = self.pass.as_mut() else { return };
        if p.held && falling {
            p.drop_held();
            self.juice.audio.play(sfx::Id::Snip);
            return;
        }
        if p.held {
            let post = crate::lore::POST_MARKS
                .get(p.hung as usize)
                .and_then(|m| self.wild_marks.iter().find(|(c, _)| c == m))
                .map(|(_, q)| *q);
            let Some(post) = post else { return };
            if self.player.pos.distance(post) > t::WARDEN_POST_R {
                return;
            }
            let Some(p) = self.pass.as_mut() else { return };
            let n = p.hang();
            burst(&mut self.juice.fx, post, 10, SILK, 50.0);
            self.juice.audio.play(sfx::Id::Unbind);
            self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
            if n >= crate::warden::HANGS {
                p.calm = true;
                // 셋째 줄이 걸리는 순간 줄이 다리가 된다(B-6 → 0440 줄다리).
                self.warden_air();
                self.adv.events.push(AdvEvent::Venture(Fact::KeeperCalm));
                if let Some(r) = self.adv.region {
                    self.adv.facts.push((r, Fact::KeeperCalm));
                }
            } else {
                self.adv
                    .events
                    .push(AdvEvent::WardenBeat(WardenBeat::Tied(n)));
            }
            return;
        }
        // 멀거나 떨어지는 중엔 던지지 않는다(날아오던 줄은 그대로 끝까지).
        let reach = self.player.pos.distance(hold) <= t::WARDEN_THROW_REACH;
        if p.throw.is_none() && (!reach || falling || !self.player.on_foot()) {
            return;
        }
        let started = p.throw.is_none();
        let step = p.throw_tick(dt);
        if started && p.throw.is_some() {
            self.juice.audio.play(sfx::Id::Shoot);
        }
        match step {
            Throw::Catchable => {
                let from = (hold - self.player.pos).normalize_or_zero();
                if self
                    .player
                    .parry_dir()
                    .is_some_and(|d| d.dot(from) > t::PARRY_FRONT)
                {
                    let first = p.hung == 0;
                    p.catch();
                    self.parry_feedback();
                    if first {
                        self.adv
                            .events
                            .push(AdvEvent::WardenBeat(WardenBeat::Caught));
                    }
                }
            }
            Throw::Missed => {
                puff(&mut self.juice.fx, self.player.pos, 3, SILK, 10.0, 0.5);
            }
            Throw::Idle => {}
        }
    }

    /// 할배가 찍은 자리(이번 틱 — `hit_player`가 원판으로 본다).
    pub(super) fn warden_stomp(&mut self, at: Vec2) {
        if let Some(p) = self.pass.as_mut() {
            p.stomps.push(at);
        }
        clods(&mut self.juice.fx, at, 6, GRIT, 50.0);
        self.juice.audio.play(sfx::Id::Impact);
        self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
    }

    /// 지금 쥐고 있는 굵은 줄이 이어진 곳(할배 자리)과 다음 말뚝 자리 — 그림이 줄과 말뚝 표시를 그린다.
    pub fn warden_rope(&self) -> Option<(Vec2, Option<Vec2>)> {
        let p = self.pass.as_ref()?;
        let e = self.enemies.get(self.warden_index()?)?;
        let post = crate::lore::POST_MARKS
            .get(p.hung as usize)
            .and_then(|m| self.wild_mark(*m));
        (p.phase >= 4 && !p.calm).then_some((e.pos, post))
    }

    /// 다 걸었거나 걸고 있는 굵은 줄: 할배 자리 → 말뚝 자리들(걸린 수만큼).
    pub fn warden_hung(&self) -> Vec<(Vec2, Vec2)> {
        let Some(p) = self.pass.as_ref() else {
            return Vec::new();
        };
        let Some(e) = self.warden_index().and_then(|i| self.enemies.get(i)) else {
            return Vec::new();
        };
        crate::lore::POST_MARKS
            .iter()
            .take(p.hung as usize)
            .filter_map(|m| self.wild_mark(*m))
            .map(|q| (e.pos, q))
            .collect()
    }
}
