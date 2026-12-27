//! 다루네 마당(2장 물가 숲의 주인 싸움, 0373 — `regions.md` "주인 — 비버 다루")의 월드 쪽: 굴러가는 통나무(받아치면
//! 되굴러가 다루를 친다·물 위로 구르다 멎으면 다리)·쓰러진 나무(벽)·반 아래에 차오르는 물(섬 셋). 규칙은 `wild::Lodge`.

use super::*;
use crate::ventures::Fact;

impl World {
    /// 물문을 낸다(W-7 `Cue::Gate`, 0374): 물문이 열리고 서쪽 못가의 물이 빠지기 시작한다(물결 뒤 `SLUICE_TURN`).
    /// `now`면 소리·물보라 없이 바로 빠진 채(장면을 건너뛸 때).
    pub fn open_gate(&mut self, now: bool) {
        let Some(l) = self.lodge.as_mut() else { return };
        if l.gate_open && !now {
            return;
        }
        l.open_gate(now);
        let gate = l.gate;
        self.let_creek_flow();
        if now {
            self.wild_walls();
            return;
        }
        if let Some(g) = gate {
            self.juice.audio.play(sfx::Id::Wash);
            self.juice.feel.add_trauma(t::CUE_RISE_SHAKE);
            splash(&mut self.juice.fx, g + vec2(0.0, 6.0), 18, 90.0);
        }
    }

    /// 마당 한 틱(지키기·수위 뒤, 적 이벤트 앞): 쓰러진 원판 자리를 비우고, 물을 올리고 내리고, 통나무를 굴리고,
    /// 다루가 꼬리를 내리면 싸움을 끝낸다. 다루가 반 아래로 깨어나면(2단계) 물이 차고, 떠나서 다시 자면 물이 빠진다.
    pub(super) fn lodge_tick(&mut self, dt: f32) {
        let Some(l) = self.lodge.as_mut() else {
            return;
        };
        l.thuds.clear();
        for tr in &mut l.trunks {
            tr.age += dt;
        }
        let step = l.flood.tick(dt);
        let ebbed = l
            .ebb
            .as_mut()
            .is_some_and(|e| !e.tick(dt).drained.is_empty());
        if !step.filled.is_empty() {
            self.flood_filled();
        }
        if !step.drained.is_empty() || ebbed {
            self.wild_walls();
        }
        self.roll_logs(dt);
        let Some(e) = self
            .enemies
            .iter()
            .find(|e| e.alive && e.kind == Kind::Beaver)
        else {
            return;
        };
        let (spent, roused, asleep, at) = (e.spent, e.roused, e.asleep, e.pos);
        let Some(l) = self.lodge.as_mut() else {
            return;
        };
        if spent {
            if !l.calm {
                l.calm = true;
                l.reset();
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::Venture(Fact::KeeperCalm));
                if let Some(r) = self.adv.region {
                    self.adv.facts.push((r, Fact::KeeperCalm));
                }
                self.wild_walls();
                splash(&mut self.juice.fx, at, 10, 60.0);
                self.juice.audio.play(sfx::Id::Unbind);
            }
            return;
        }
        if asleep {
            // 떠났다(`keeper_tick`이 재웠다): 마당은 처음으로.
            if l.flooded() || !l.logs.is_empty() || !l.trunks.is_empty() {
                l.reset();
                self.wild_walls();
            }
        } else if roused && !l.flooded() && l.rise() {
            // 반 아래(명세): 물이 차오른다 — 물결 뒤 마당이 섬 셋으로.
            self.juice.audio.play(sfx::Id::Splash);
            self.juice.feel.add_trauma(t::CLOVER_THUMP_SHAKE);
        }
    }

    /// 물이 다 차 막기 시작했다: 막는 자리를 다시 짓고, 물 칸 위의 몸을 마른 칸으로 — 다루는 제 섬(집 앞의 `!`)으로 헤엄쳐 간다.
    fn flood_filled(&mut self) {
        self.wild_walls();
        let home = self.keeper.map(|k| k.at);
        let Some(l) = self.lodge.as_ref() else {
            return;
        };
        let wet = |p: Vec2| l.water_cell(p).is_some();
        let mid = l
            .flood
            .basins
            .first()
            .and_then(|b| b.cells.first())
            .copied();
        let player = wet(self.player.pos);
        let foes: Vec<usize> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && (wet(e.pos) || e.kind == Kind::Beaver))
            .map(|(k, _)| k)
            .collect();
        let buddy = self.companion.as_ref().is_some_and(|c| wet(c.pos));
        let popo = self.npc.as_ref().is_some_and(|n| wet(n.pos));
        if let Some(m) = mid {
            splash(&mut self.juice.fx, m, 10, 70.0);
        }
        self.juice.audio.play(sfx::Id::Splash);
        if player {
            if let Some(to) = self.dry_near(self.player.pos) {
                self.player.pos = to;
                self.player.prev_pos = to;
            }
        }
        for k in foes {
            let e = &self.enemies[k];
            let to = if e.kind == Kind::Beaver {
                home
            } else {
                self.dry_near(e.pos)
            };
            if let Some(to) = to {
                splash(&mut self.juice.fx, self.enemies[k].pos, 6, 50.0);
                let e = &mut self.enemies[k];
                e.pos = to;
                e.prev_pos = to;
                e.vel = Vec2::ZERO;
            }
        }
        if buddy {
            if let Some(to) = self.companion.as_ref().and_then(|c| self.dry_near(c.pos)) {
                if let Some(c) = self.companion.as_mut() {
                    c.pos = to;
                }
            }
        }
        if popo {
            if let Some(to) = self.npc.as_ref().and_then(|n| self.dry_near(n.pos)) {
                if let Some(n) = self.npc.as_mut() {
                    n.pos = to;
                }
            }
        }
    }

    /// 다루네 새끼 셋의 발 자리(`script.md` W-6 "새끼 셋이 나와 비버 뒤에 붙는다"): 다루가 꼬리를 내린 뒤로는 늘 집 앞에
    /// 나와 있다 — 싸우는 동안은 문틈의 눈 셋(`render/wild.rs draw_lodge_house`). 가운데가 한 걸음 앞.
    pub fn lodge_kits(&self) -> Option<[Vec2; 3]> {
        let l = self.lodge.as_ref()?;
        (l.calm || self.has_fact(Fact::KeeperCalm)).then(|| {
            let d = l.door;
            [
                d + vec2(-15.0, -2.0),
                d + vec2(0.0, 2.0),
                d + vec2(15.0, -2.0),
            ]
        })
    }

    /// 통나무가 `p`(가운데)에서 막히나: 벽·집·더미·쓰러진 나무 — 찬 물 칸은 막지 않는다(물 위로 구른다).
    pub fn log_blocked(&self, p: Vec2) -> bool {
        let Some(l) = self.lodge.as_ref() else {
            return self.room.is_solid(p, t::BEAVER_LOG_R * 0.5);
        };
        self.room
            .is_solid_but(p, t::BEAVER_LOG_R * 0.5, |r| l.is_water_rect(r))
    }

    /// `from`에서 `dir`로 통나무가 굴러갈 수 있는 거리(예고 띠의 길이 — `BEAVER_LOG_MAX`까지).
    pub fn log_reach(&self, from: Vec2, dir: Vec2) -> f32 {
        let mut d = 0.0;
        while d < t::BEAVER_LOG_MAX {
            let next = (d + 4.0).min(t::BEAVER_LOG_MAX);
            if self.log_blocked(from + dir * next) {
                return d;
            }
            d = next;
        }
        t::BEAVER_LOG_MAX
    }

    /// 굴러가는 통나무를 한 틱: 4px씩 — 막히면 멎고, 지나온 찬 물 칸을 적는다. 되굴러가는 것은 다루에 닿으면 친다
    /// (명세 3 · 1.5초 빈틈). 멎은 것은 지나온 물 칸을 다리로 남기고 걷힌다.
    pub(super) fn roll_logs(&mut self, dt: f32) {
        let Some(mut logs) = self.lodge.as_mut().map(|l| std::mem::take(&mut l.logs)) else {
            return;
        };
        let mut thunks = Vec::new();
        for g in logs.iter_mut().filter(|g| !g.done) {
            let mut left = g.speed() * dt;
            while left > 0.0 && !g.done {
                let s = left.min(4.0);
                left -= s;
                let next = g.pos + g.dir * s;
                if self.log_blocked(next) {
                    g.done = true;
                    thunks.push(g.pos + g.dir * t::BEAVER_LOG_R);
                    break;
                }
                g.pos = next;
                g.went += s;
                if let Some(c) = self.lodge.as_ref().and_then(|l| l.water_cell(next)) {
                    if !g.wet.contains(&c) {
                        g.wet.push(c);
                    }
                }
                if g.went >= t::BEAVER_LOG_MAX {
                    g.done = true;
                }
            }
            if !g.back || g.done {
                continue;
            }
            let Some(e) = self.enemies.iter_mut().find(|e| {
                e.alive
                    && e.kind == Kind::Beaver
                    && !e.spent
                    && !e.asleep
                    && g.touches(e.pos, e.radius())
            }) else {
                continue;
            };
            e.hurt(
                t::BEAVER_LOG_DMG,
                g.dir,
                t::BEAVER_LOG_KNOCK,
                t::BEAVER_LOG_STUN,
            );
            // 맞고 멈칫하는 동안이 명세의 빈틈 — 공격 중(슈퍼아머)이어도 통나무는 세운다.
            if !e.spent {
                e.state = crate::enemy::State::Stunned {
                    time: t::BEAVER_LOG_STUN,
                };
            }
            g.done = true;
            let p = e.pos;
            self.juice.audio.play(sfx::Id::Impact);
            self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
            self.juice.feel.add_hitstop(t::WALL_SLAM_HITSTOP);
            self.juice.fx.push(ring(p, 4.0, 22.0, 0.25, WHITE));
            clods(&mut self.juice.fx, p, 8, BARK, 90.0);
        }
        for at in thunks {
            self.juice.audio.play(sfx::Id::WallHit);
            clods(&mut self.juice.fx, at, 6, BARK, 70.0);
        }
        let mut walls = false;
        if let Some(l) = self.lodge.as_mut() {
            for g in logs.iter().filter(|g| g.done) {
                walls |= !g.wet.is_empty();
                l.lay_bridge(g);
            }
            logs.retain(|g| !g.done);
            l.logs = logs;
        }
        if walls {
            self.juice.audio.play(sfx::Id::Splash);
            self.wild_walls();
        }
    }

    /// 다루가 통나무를 밀었다(`Event::RollLog`).
    pub(super) fn roll_log(&mut self, at: Vec2, dir: Vec2) {
        let Some(l) = self.lodge.as_mut() else {
            return;
        };
        l.logs.push(crate::wild::RollingLog::new(at, dir));
        self.juice.audio.play(sfx::Id::Charge);
        clods(&mut self.juice.fx, at, 4, DIRT, 40.0);
    }

    /// 다루가 갉던 나무가 쓰러졌다(`Event::Fell`): 원판 셋 자리를 치고(맞기 판정은 `hit_player`가 `thuds`로) 벽으로 남는다.
    pub(super) fn fell_tree(&mut self, from: Vec2, dir: Vec2) {
        let Some(l) = self.lodge.as_mut() else {
            return;
        };
        for p in crate::wild::fell_spots(from, dir) {
            l.thuds.push((p, dir));
            clods(&mut self.juice.fx, p, 5, BARK, 60.0);
        }
        l.add_trunk(from, dir);
        self.juice.audio.play(sfx::Id::Break);
        self.juice.feel.add_trauma(t::CLOVER_THUMP_SHAKE);
        self.wild_walls();
        // 눕힌 줄기가 벽이 된다 — 그 밑에 깔린 몸은 곁의 빈 칸으로(맞기는 `hit_player`가 원판으로 따로 본다).
        let pr = self.player.radius() * 0.5;
        if self.room.is_solid(self.player.pos, pr) {
            if let Some(to) = self.dry_near(self.player.pos) {
                self.player.pos = to;
                self.player.prev_pos = to;
            }
        }
        if let Some(c) = self.companion.as_ref().map(|c| c.pos) {
            if self.room.is_solid(c, 4.0) {
                if let Some(to) = self.dry_near(c) {
                    if let Some(c) = self.companion.as_mut() {
                        c.pos = to;
                    }
                }
            }
        }
    }

    /// 굴러오는 통나무가 받아칠 위협인가(박자 스냅을 건너뛴다, 0189).
    pub(super) fn log_threat(&self, p: Vec2) -> bool {
        self.lodge.as_ref().is_some_and(|l| {
            l.logs
                .iter()
                .any(|g| !g.back && !g.done && g.coming_at(p, 0.0, t::PARRY_THREAT_R))
        })
    }
}
