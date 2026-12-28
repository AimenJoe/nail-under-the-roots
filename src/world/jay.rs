//! 어치 토리(2장 잊힌 정원의 주인, 0423 — `regions.md` "주인 — 어치 토리"): 묻을 자리의 규칙(`crate::jay::Grove`)을 월드에 얹는다.
//!
//! 어치의 손은 `enemy/boss.rs jay_next`가 고르고, 여기는 그 손이 남긴 일(도토리 원판·덩굴 벽·묻기·가림막 걷기)과 싸움터의 흐름 —
//! 내려앉을 자리와 걷을 가림막을 어치에게 적어 주기(`grove_aim`), 그늘이 눕힌 벽을 들여다보러 내려앉기, 반 아래의 싹,
//! 물러난 뒤 참나무 가지로 날아오르기(`Fact::KeeperCalm`)를 맡는다.

use super::*;
use crate::enemy::State;
use crate::ventures::Fact;

/// 어치의 깃(분홍빛 도는 담황 · 날개의 파랑) — 흩날리는 깃.
const JAY_BUFF: Color = Color::new(0.84, 0.66, 0.56, 1.0);
const JAY_BLUE: Color = Color::new(0.30, 0.52, 0.86, 1.0);
/// 도토리 껍질(떨어진 자리에 튀는 조각).
const ACORN_SHELL: Color = Color::new(0.58, 0.40, 0.20, 1.0);
/// 덩굴 벽이 서고 누울 때 튀는 잎·마른 잎.
const WALL_LEAF: Color = Color::new(0.42, 0.62, 0.26, 1.0);
const WALL_STRAW: Color = Color::new(0.78, 0.70, 0.40, 1.0);

impl World {
    /// 이 지도에 깨어 있거나 잠든 어치(물러난 것 포함) — 하나뿐이다.
    fn jay_index(&self) -> Option<usize> {
        self.enemies
            .iter()
            .position(|e| e.alive && e.kind == Kind::Jay)
    }

    /// 칸에 그늘이 드리웠나(정원의 가림막, `vines::Vines::shaded`).
    fn shaded_cell(&self, cell: (i32, i32)) -> bool {
        self.vines.as_ref().is_some_and(|v| v.shaded(cell))
    }

    /// 덩굴 벽·싹이 막는 칸(`wild_walls`가 모은다).
    pub(super) fn grove_walls(&self) -> Vec<Rect> {
        self.grove
            .iter()
            .flat_map(|g| g.blocking())
            .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0))
            .collect()
    }

    /// 어치 싸움터 한 틱(적이 움직인 뒤, `lodge_tick` 곁).
    pub(super) fn grove_tick(&mut self, dt: f32) {
        if self.grove.is_none() {
            return;
        }
        self.grove_aim();
        let player = self.player.pos;
        let vines = self.vines.clone();
        let shaded = |c: (i32, i32)| vines.as_ref().is_some_and(|v| v.shaded(c));
        let Some(g) = self.grove.as_mut() else { return };
        let step = g.tick(dt, player, shaded);
        for at in &step.thuds {
            clods(&mut self.juice.fx, *at, 4, ACORN_SHELL, 50.0);
        }
        if !step.thuds.is_empty() {
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
        }
        if let Some(g) = self.grove.as_mut() {
            g.thuds = step.thuds.clone();
        }
        if let Some(at) = step.looked {
            clods(&mut self.juice.fx, at, 3, WALL_STRAW, 30.0);
            self.juice.audio.play(sfx::Id::Snip);
            self.jay_look(at);
        }
        if step.walls {
            self.grove_rebuild();
        }
        self.jay_phase();
    }

    /// 어치에게 내려앉을 자리(`origin`)와 걷을 가림막(`goal`)을 적는다 — 날아가는 중(`Gather`)엔 그대로 둔다.
    /// 걷을 가림막: 펴진 것 가운데 묻을 자리에 그늘을 드리우는 것, 플레이어에게 가장 가까운 것.
    fn grove_aim(&mut self) {
        let Some(i) = self.jay_index() else { return };
        if matches!(
            self.enemies[i].state,
            State::Gather { .. } | State::Guard { .. }
        ) {
            return;
        }
        let from = self.enemies[i].pos;
        let p = self.player.pos;
        let land = self.grove.as_ref().and_then(|g| g.landing(from));
        let goal = match (self.grove.as_ref(), self.vines.as_ref()) {
            (Some(g), Some(v)) => v
                .screens
                .iter()
                .filter(|s| s.hung && g.spots.iter().any(|sp| s.shades(sp.cell)))
                .min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p)))
                .map(|s| s.at + vec2(0.0, -6.0)),
            _ => None,
        };
        let e = &mut self.enemies[i];
        if let Some(l) = land {
            e.origin = l;
        }
        e.goal = goal;
    }

    /// 그늘이 덩굴 벽을 눕혔다: 날고 있는 어치가 그 자리로 내려와 들여다본다(`JAY_LAND_LOOK` — 빈틈, `chain` 2).
    fn jay_look(&mut self, at: Vec2) {
        let Some(i) = self.jay_index() else { return };
        let e = &mut self.enemies[i];
        let free = matches!(
            e.state,
            State::Approach | State::Rest { .. } | State::Howl { .. } | State::Thump { .. }
        );
        if e.asleep || e.spent || !free {
            return;
        }
        e.jay_look(at + vec2(0.0, 12.0));
    }

    /// 막는 칸이 바뀌었다: 벽을 다시 짓고, 막힌 칸 위의 몸은 곁의 빈 칸으로.
    fn grove_rebuild(&mut self) {
        self.wild_walls();
        let Some(g) = self.grove.as_ref() else { return };
        let closed: Vec<Vec2> = g.blocking().collect();
        for c in &closed {
            clods(&mut self.juice.fx, *c, 1, WALL_LEAF, 30.0);
        }
        let on = |p: Vec2| closed.iter().any(|c| (p - *c).abs().max_element() < 8.0);
        if on(self.player.pos) {
            if let Some(to) = self.dry_near(self.player.pos) {
                self.player.pos = to;
                self.player.prev_pos = to;
            }
        }
        let outs: Vec<(usize, Vec2)> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && !e.flying() && on(e.pos))
            .filter_map(|(i, e)| self.dry_near(e.pos).map(|to| (i, to)))
            .collect();
        for (i, to) in outs {
            self.enemies[i].pos = to;
            self.enemies[i].prev_pos = to;
        }
    }

    /// 반 아래면 싹을 틔우고(한 번), 물러났으면 참나무 가지로 날아올라 싸움을 끝낸다.
    fn jay_phase(&mut self) {
        let Some(i) = self.jay_index() else { return };
        let (roused, spent, at) = {
            let e = &self.enemies[i];
            (e.roused, e.spent, e.pos)
        };
        if roused && !spent && self.grove.as_ref().is_some_and(|g| !g.sprouted) {
            if let Some(g) = self.grove.as_mut() {
                g.sprout(at);
            }
            self.juice.audio.play(sfx::Id::Step);
            for s in self
                .grove
                .iter()
                .flat_map(|g| &g.spots)
                .filter(|s| s.sprouted())
            {
                clods(&mut self.juice.fx, s.at, 3, WALL_LEAF, 35.0);
            }
        }
        if !spent {
            return;
        }
        if self.grove.as_ref().is_some_and(|g| !g.calm) {
            if let Some(g) = self.grove.as_mut() {
                g.settle();
            }
            self.grove_rebuild();
            burst(&mut self.juice.fx, at, 10, JAY_BUFF, 55.0);
            burst(&mut self.juice.fx, at, 4, JAY_BLUE, 45.0);
            self.juice.audio.play(sfx::Id::Unbind);
        }
        // 참나무 가지(`&`)로 천천히 날아오른다 — 가 앉으면 그대로. 앉는 틱에 `KeeperCalm`(G-4가 가지 위의 토리를 비춘다).
        let Some(perch) = self.keeper.map(|k| k.nest) else {
            self.jay_told();
            return;
        };
        let (time, player) = (self.time, self.player.pos);
        let e = &mut self.enemies[i];
        let d = perch - e.pos;
        let step = t::JAY_PERCH_FLY * t::TICK_DT;
        if d.length() > step {
            e.facing = d.normalize();
            e.pos += e.facing * step;
        } else {
            // 가지에 앉아 줄을 센다(좌우를 번갈아) — 손님이 곁에 오면 가끔 흘끗(0424).
            e.pos = perch;
            e.prev_pos = perch;
            let near = player.distance(perch) < t::TORI_GLANCE_NEAR;
            let side = if crate::jay::glances(time, near) {
                player.x - perch.x
            } else if (time / t::TORI_COUNT_TURN) as i32 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            e.facing = vec2(if side < 0.0 { -1.0 } else { 1.0 }, 0.0);
            self.jay_told();
        }
    }

    /// 물러난 어치가 가지에 앉았다: `Fact::KeeperCalm` 한 번(앱이 `jay`를 끝내고 G-4).
    fn jay_told(&mut self) {
        let Some(g) = self.grove.as_mut().filter(|g| g.calm && !g.told) else {
            return;
        };
        g.told = true;
        self.adv
            .events
            .push(crate::adventure::AdvEvent::Venture(Fact::KeeperCalm));
        if let Some(r) = self.adv.region {
            self.adv.facts.push((r, Fact::KeeperCalm));
        }
    }

    /// 도토가 담 밑 빈자리에 묻은 제 도토리(G-5 끝, 0424 — `lore::ACORN_MARK`): 발 자리. 정원 지도에서 G-5를 본 뒤.
    pub fn acorn_mound(&self) -> Option<Vec2> {
        (self.adv.region == Some(crate::wild::GARDEN) && crate::lore::acorn_buried(&self.adv.lore))
            .then(|| self.wild_mark(crate::lore::ACORN_MARK))
            .flatten()
            .map(|q| q + vec2(0.0, 4.0))
    }

    /// 물러나 참나무 가지에 앉은 토리에게 말을 거는 자리(0424): 가지 아래 밑동 앞 — 가지는 걸어 닿는 땅에서 멀다.
    pub fn tori_calm_at(&self) -> Option<Vec2> {
        let perch = self.keeper.map(|k| k.nest)?;
        let calm = self.grove.as_ref().is_some_and(|g| g.calm);
        self.enemies
            .iter()
            .find(|e| {
                calm && e.alive && e.spent && e.kind == Kind::Jay && e.pos.distance(perch) < 1.0
            })
            .map(|e| e.pos + vec2(0.0, t::TORI_TALK_BELOW))
    }

    /// 어치가 도토리를 떨군다(`Event::Acorns`).
    pub(super) fn jay_volley(&mut self) {
        if let Some(g) = self.grove.as_mut() {
            g.volley();
        }
        self.juice.audio.play(sfx::Id::Rumble);
    }

    /// 어치가 덩굴을 일으킨다(`Event::Raise`): 볕 든 묻을 자리마다.
    pub(super) fn jay_raise(&mut self) {
        let vines = self.vines.clone();
        let shaded = |c: (i32, i32)| vines.as_ref().is_some_and(|v| v.shaded(c));
        let n = self.grove.as_mut().map_or(0, |g| g.raise(shaded));
        if n > 0 {
            self.juice.audio.play(sfx::Id::Step);
        }
        if let Some(i) = self.jay_index() {
            let at = self.enemies[i].pos;
            puff(&mut self.juice.fx, at, 6, JAY_BLUE, 12.0, 0.5);
        }
    }

    /// 어치가 내려앉아 묻었다(`Event::Cache`).
    pub(super) fn jay_cache(&mut self, at: Vec2) {
        if let Some(g) = self.grove.as_mut() {
            g.cache(at);
        }
        clods(&mut self.juice.fx, at + vec2(0.0, 4.0), 3, DIRT, 30.0);
        self.juice.audio.play(sfx::Id::Burrow);
    }

    /// 어치가 가림막을 걷어 올렸다(`Event::Pull`): `at`에서 가장 가까운 펴진 가림막.
    pub(super) fn jay_pull(&mut self, at: Vec2) {
        let Some(v) = self.vines.as_mut() else { return };
        if let Some(s) = v
            .screens
            .iter_mut()
            .filter(|s| s.hung)
            .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
        {
            s.hung = false;
            s.since = 0.0;
            puff(&mut self.juice.fx, s.at, 5, JAY_BUFF, 10.0, 0.5);
        }
        self.juice.audio.play(sfx::Id::Snip);
    }

    /// 플레이어가 싸움터를 떠났다(`keeper_tick`): 떨어지는 것·벽·싹을 걷는다.
    pub(super) fn grove_reset(&mut self) {
        if let Some(g) = self.grove.as_mut() {
            g.reset();
            self.wild_walls();
        }
    }

    /// 쓰러져 다시 선다(`wild_respawn`, QA 0423): 싸움을 처음으로 — 싹·벽·도토리를 걷고, 어치가 걷어 올린 가림막도
    /// 지도의 처음 모습대로 다시 편다(볕과 그늘이 처음과 같아야 같은 싸움이다).
    pub(super) fn grove_respawn(&mut self) {
        let Some(g) = self.grove.as_mut() else {
            return;
        };
        // 물러난 토리가 가지로 날아가는 동안 쓰러졌다면(아직 `KeeperCalm` 전) 싸움은 끝나지 않았다 — 다시 이기면 다시 걷는다(QA).
        if g.calm && !g.told {
            g.calm = false;
        }
        let first = self
            .adv
            .region
            .and_then(|r| crate::vines::Vines::parse(r, crate::wild::REGIONS[r].rows));
        if let (Some(v), Some(first)) = (self.vines.as_mut(), first) {
            for s in &mut v.screens {
                if let Some(f) = first.screens.iter().find(|f| f.cell == s.cell) {
                    if s.hung != f.hung {
                        s.hung = f.hung;
                        s.since = 0.0;
                    }
                }
            }
        }
        self.grove_reset();
    }

    /// 그늘이 어치 싸움터의 묻을 자리에 지는가(그림 — 덩굴 벽이 곧 누울 자리를 옅게).
    pub fn grove_shaded(&self, cell: (i32, i32)) -> bool {
        self.shaded_cell(cell)
    }
}
