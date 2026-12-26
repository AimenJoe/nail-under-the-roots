//! 수관 마을의 새 승강대(M6 `lift`, 0411 — `docs/chapter-2/script.md` C-6·C-7, `systems.md` T4 "오르는 바구니").
//!
//! - 첫 오름: 가지 층 옛 승강대 틀 앞의 수수에게 말을 걸면(`Meet::LiftBuild`) C-6 → 장면 끝의 `Cue::Lift`로 오르는 바구니
//!   지역(`wild::LIFT`)에. 수수가 도르래를 감는 동안 지키기(`Guard::lift` — 송충이가 줄을 갉고 말벌 떼가 덮친다) +
//!   위에서 쓸고 내려오는 곁가지(`wild::Lift`, 띠 = 받아침). 다 오르면 장면 끝의 `Cue::Lift`로 꼭대기의 `wild::LIFT_TOP`에 —
//!   꼭대기에 서면 `Fact::Summit`(`lift` 끝, C-7).
//! - 그 뒤: 바구니가 가지 층과 꼭대기를 오르내린다(틀 앞·꼭대기의 바구니에서 버튼 `Interact::Lift`).

use super::*;
use crate::wild;

/// 곁가지에 쓸린 잎.
const LEAF: Color = Color::new(0.42, 0.62, 0.30, 1.0);

impl World {
    /// 오르는 바구니의 곁가지(T4, 0411): 수수가 감는 동안만 위에서 오고, 바구니를 세로로 쓸며 걸린 적을 친다 —
    /// 무리를 곁가지 줄로 끄는 수(떠내려가는 배의 통나무와 같은 꼴). 플레이어에 닿는 것·받아치기는 `hit_player`.
    pub(super) fn lift_tick(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let Some(end) = self.guard.as_ref().filter(|g| g.live()).map(|g| g.time) else {
            return;
        };
        let Some(l) = self.lift.as_mut() else { return };
        if l.step(dt, end) > 0 {
            // 내려오는 순간: 바구니 위 가장자리에 잎이 쏟아지고 바구니가 흔들린다.
            if let Some(g) = l
                .twigs
                .iter()
                .filter(|g| g.sweeping())
                .min_by(|a, b| a.y.total_cmp(&b.y))
            {
                puff(&mut self.juice.fx, vec2(g.x, l.deck.0.y), 4, LEAF, 6.0, 0.5);
            }
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::GUARD_BREAK_SHAKE * 0.5);
        }
        for g in l.twigs.iter().filter(|g| g.sweeping()) {
            for e in self.enemies.iter_mut() {
                if !e.alive || !e.hittable() || e.flash > 0.0 || !g.touches(e.pos, e.radius()) {
                    continue;
                }
                // 쓸려 내려가는 쪽(남)으로, 줄 밖으로 비켜. 나는 말벌도 가지에 걸린다(곁가지는 키 높이로 지나간다).
                let side = if e.pos.x < g.x { -1.0 } else { 1.0 };
                let away = vec2(side, 1.0).normalize();
                e.hurt(
                    t::LOG_ENEMY_DAMAGE,
                    away,
                    t::LOG_ENEMY_KNOCK,
                    t::LOG_ENEMY_STUN,
                );
                clods(&mut self.juice.fx, e.pos, 4, BARK, 60.0);
                self.juice.audio.play(sfx::Id::WallHit);
                if !e.alive {
                    enemy_down(
                        &mut self.juice.fx,
                        &mut self.juice.audio,
                        &mut self.juice.feel,
                        &mut self.stats.kills,
                        deaths,
                        e,
                        enemy_color(e.kind),
                    );
                }
            }
        }
    }

    /// 승강 바구니에 오르는 자리(말풍선·버튼 `Interact::Lift`, 0411): 탈 곳이 있을 때만(`lore::lift_trip`) — 가지 층은 옛
    /// 승강대 틀 앞, 꼭대기는 매달린 바구니. 오르는 바구니 위에서는 없다(장면이 데려간다). 싸움 한가운데에는 없다.
    pub fn lift_near(&self) -> Option<Vec2> {
        if self.lift.is_some() || self.threatened() {
            return None;
        }
        crate::lore::lift_trip(self.adv.region, &self.adv.lore)?;
        let at = self
            .lift_frame_at()
            .or(self.top_basket_at())
            .or(self.root_basket_at())?;
        (at.distance(self.player.pos) < t::INTERACT_RADIUS + 10.0).then_some(at)
    }

    /// 꼭대기에 매달린 새 바구니의 자리(동쪽 가장자리 `LIFT_TOP`의 허공 쪽 — 그림·버튼). 첫 오름을 지켜 낸 뒤부터.
    pub fn top_basket_at(&self) -> Option<Vec2> {
        if self.adv.region != Some(wild::TOP) || !self.lift_rode() {
            return None;
        }
        self.wild_mark(wild::LIFT_TOP).map(|q| q + vec2(26.0, 0.0))
    }

    /// 새 바구니가 꼭대기까지 한 번 올랐다(`lift` 토막 1 · 끝).
    pub fn lift_rode(&self) -> bool {
        let l = &self.adv.lore;
        l.stage("lift") == crate::ventures::Stage::Done
            || (l.stage("lift") == crate::ventures::Stage::Doing && l.lift_part() >= 1)
    }

    /// 버튼으로 바구니에 오른다(`Interact::Lift`).
    pub fn use_lift(&mut self) {
        self.take_lift();
    }

    /// 바구니를 타고 기록이 정한 곳으로(`lore::lift_trip` — 장면의 `Cue::Lift`도 이것): 끈이 삐걱, 어두워졌다가 그 지역의
    /// 그 글자로. 오르면 줄기 속 단면이 흐르는 전환(`way_transition` — 층이 다르면 `Climb`).
    pub(crate) fn take_lift(&mut self) {
        let Some((region, arrive)) = crate::lore::lift_trip(self.adv.region, &self.adv.lore) else {
            return;
        };
        self.juice.audio.play(sfx::Id::Rumble);
        let way = wild::Way {
            mark: ' ',
            to: wild::Spot::Region(region),
            arrive: Some(arrive),
        };
        let kind = self.way_transition(&way);
        self.adv.way = Some(way);
        self.start_fade(kind);
    }

    /// 꼭대기에 함께 올라온 이들(C-7, 0411): 바구니 곁에 수수(눈을 감고 앉아 있다)·도토·하미. 첫 오름을 지켜 낸 뒤부터.
    /// 풀린 뒤의 자리는 다음 조각에서 다시 정한다.
    pub(super) fn top_crew(&self) -> Vec<(crate::lore::Folk, Vec2)> {
        use crate::lore::Folk;
        if self.adv.region != Some(wild::TOP) || !self.lift_rode() {
            return Vec::new();
        }
        // C-7을 본 이 월드에만(0413): 그 뒤 새로 지은 꼭대기는 빈다 — 셋은 내려가 제 일로(수수·도토는 길머리 쪽으로).
        if crate::lore::lift_running(&self.adv.lore) && !self.canopy_told {
            return Vec::new();
        }
        let Some(q) = self.wild_mark(wild::LIFT_TOP) else {
            return Vec::new();
        };
        vec![
            (Folk::Susu, q + vec2(-6.0, 18.0)),
            (Folk::Doto, q + vec2(-30.0, -14.0)),
            (Folk::Hami, q + vec2(-44.0, 12.0)),
        ]
    }

    /// 꼭대기에서 내려다보는 둥근 터(C-7): 꼭대기 지도에서만.
    pub fn far_clearing_at(&self) -> Option<Vec2> {
        (self.adv.region == Some(wild::TOP))
            .then(wild::far_clearing)
            .flatten()
    }

    /// 풀린 뒤 승강대 곁에 앉은 까치 내외(0413, `regions.md` 수관 마을 "풀린 뒤"): 바구니가 오르내리면(`lift` 끝) 틀 동쪽 곁에
    /// 둘이 앉아 "떨어진 것"을 기다린다 — 꼭대기 둥지는 빈다(`sync_magpies`). 가지 층에서만.
    pub(super) fn lift_magpies(&self) -> Vec<(crate::lore::Folk, Vec2)> {
        use crate::lore::Folk;
        if !crate::lore::lift_running(&self.adv.lore) {
            return Vec::new();
        }
        let Some(q) = self.lift_frame_at() else {
            return Vec::new();
        };
        vec![
            (Folk::Mari, q + vec2(38.0, 0.0)),
            (Folk::Mori, q + vec2(50.0, 12.0)),
        ]
    }

    /// 풀린 뒤 윗마을 세 쪽이 바구니를 기다리는 자리(0413 — "여전히 투닥거리지만 같이 바구니를 탄다"): 바구니에서 내린 자리
    /// (`LIFT_BOUGHS`) 남동쪽에 한 줄로(서쪽은 하미네 집). 아이는 광장에서 모모와 그대로. 아직이면 `None`(광장의 제자리).
    pub(super) fn lift_queue(&self, k: u8) -> Option<Vec2> {
        if !crate::lore::lift_running(&self.adv.lore) || k == crate::lore::UPPER_KID {
            return None;
        }
        let off = [vec2(8.0, 18.0), vec2(22.0, 23.0), vec2(36.0, 18.0)];
        self.wild_mark(wild::LIFT_BOUGHS)
            .map(|q| q + off[k as usize % off.len()])
    }
}
