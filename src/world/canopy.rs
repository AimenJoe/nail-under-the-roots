//! 수관 마을(M6, 0384): 허공(벼랑 — systems S5)으로 떨어지기와 층 사이 오르내리기.
//!
//! 층마다 지도 한 장(`wild::LAYERS`). 층 사이 길목은 검정 대신 줄기 속 단면이 흐르는 전환(`Transition::Climb`)으로 건넌다.
//! 허공 칸은 바닥 칸이라 몸이 밀려 나갈 수 있고, 발이 닿으면 떨어진다 — 다치지 않고 `AIR_FALL_SINK` 뒤 아래 층의 정한 자리.
//! 적도 떨어진다(사건 싸움에서는 잡은 것으로 센다 — 월드에서 빠지니 남은 적 수에서 빠진다).

use super::*;
use crate::adventure::Transition;
use crate::wild;

/// 떨어질 때 흩날리는 잎.
const LEAF: Color = Color::new(0.42, 0.62, 0.30, 1.0);
const LEAF_DARK: Color = Color::new(0.28, 0.46, 0.24, 1.0);

impl World {
    /// 길목이 수관 마을의 층 사이면 오르내리는 전환, 아니면 그냥 어두워졌다 밝아지는 전환.
    pub(crate) fn way_transition(&self, way: &wild::Way) -> Transition {
        let wild::Spot::Region(to) = way.to else {
            return Transition::Way;
        };
        match (wild::layer_of(self.adv.region), wild::layer_of(Some(to))) {
            (Some(a), Some(b)) if a.up != b.up => {
                Transition::Climb(if b.up > a.up { 1 } else { -1 })
            }
            _ => Transition::Way,
        }
    }

    /// 수관 마을의 사건(0384): 물가 숲을 풀고(`pillar` 끝) 밑동에 닿으면 `CanopyArrive`(C-1 —
    /// 앱이 `fall`을 시작하고 하미가 내려온다), `fall`을 하는 중에 가지 층에 서면 `Fact::Boughs`(`fall` 끝).
    pub(super) fn canopy_tick(&mut self) {
        use crate::ventures::Stage;
        if self.canopy_told || self.adv.place != Place::Wild || self.adv.fade.is_some() {
            return;
        }
        let fall = self.adv.lore.stage("fall");
        match self.adv.region {
            Some(wild::CANOPY_ROOT)
                if fall == Stage::NotYet && self.adv.lore.stage("pillar") == Stage::Done =>
            {
                // 닿자마자가 아니라 둘레를 한 번 볼 틈을 두고(밝아진 뒤 잠깐).
                let near = self.time - self.here_since > t::CANOPY_ARRIVE_WAIT;
                if near {
                    self.canopy_told = true;
                    self.adv
                        .events
                        .push(crate::adventure::AdvEvent::CanopyArrive);
                }
            }
            Some(wild::BOUGHS) if fall == Stage::Doing => {
                self.canopy_told = true;
                self.adv.events.push(crate::adventure::AdvEvent::Venture(
                    crate::ventures::Fact::Boughs,
                ));
            }
            _ => {}
        }
    }

    /// 몸이 공중에 떠 있는 동작(뛰기·내려앉기) 중이면 허공을 건너도 떨어지지 않는다.
    fn airborne(p: &Player) -> bool {
        matches!(
            p.state,
            crate::player::State::Hop { .. }
                | crate::player::State::Leap { .. }
                | crate::player::State::Jump { .. }
                | crate::player::State::Drop { .. }
        )
    }

    /// 틱마다(적이 움직인 뒤): 허공 위의 적은 떨어지고, 플레이어는 발이 닿으면 가라앉다가 아래 층으로.
    pub(super) fn air_falls(&mut self, dt: f32) {
        if self.room.air.is_empty() || self.adv.place != Place::Wild {
            return;
        }
        for e in self.enemies.iter_mut() {
            if !e.alive || e.flying() || e.is_boss() || !e.hittable() {
                continue;
            }
            if !self.room.over_air(e.pos) {
                continue;
            }
            e.alive = false;
            self.stats.kills += 1;
            self.juice.audio.play(sfx::Id::Dodge);
            fall_leaves(&mut self.juice.fx, e.pos, 8);
        }
        if let Some(t) = self.air_fall.as_mut() {
            *t += dt;
            // 가라앉는 동안 제자리(아래로 떨어지는 그림은 렌더가 `air_fall`로).
            self.player.prev_pos = self.player.pos;
            if *t >= t::AIR_FALL_SINK && self.adv.fade.is_none() {
                self.start_air_fall();
            }
            return;
        }
        if self.adv.fade.is_some()
            || self.aboard
            || !self.player.is_alive()
            || Self::airborne(&self.player)
            || !self.room.over_air(self.player.pos)
        {
            return;
        }
        self.air_fall = Some(0.0);
        self.player.vel = Vec2::ZERO;
        self.juice.audio.play(sfx::Id::Dodge);
        fall_leaves(&mut self.juice.fx, self.player.pos, 10);
    }

    /// 떨어진 몸을 아래 층의 정한 자리로(지역 표 `Layer::fall`). 정한 곳이 없는 층이면(시험) 들어선 자리로 되돌린다.
    fn start_air_fall(&mut self) {
        let fall = wild::layer_of(self.adv.region).and_then(|l| l.fall);
        match fall {
            Some((region, mark)) => {
                self.adv.way = Some(wild::Way {
                    mark: ' ',
                    to: wild::Spot::Region(region),
                    arrive: Some(mark),
                });
                self.start_fade(Transition::Climb(-2));
            }
            None => {
                self.air_fall = None;
                let at = self.adv.save_pos;
                self.player.pos = at;
                self.player.prev_pos = at;
                self.snap_cam();
            }
        }
    }

    /// 층을 건너온 뒤(전환의 어두운 한가운데): 떨어졌으면 잎 더미에 폭 내려앉는다.
    pub(crate) fn landed(&mut self, dir: i8) {
        self.air_fall = None;
        if dir == -2 {
            let at = self.player.pos;
            fall_leaves(&mut self.juice.fx, at, 14);
            puff(
                &mut self.juice.fx,
                at + vec2(0.0, 4.0),
                4,
                LEAF_DARK,
                6.0,
                0.5,
            );
            self.juice.audio.play(sfx::Id::Burrow);
            self.juice.feel.add_trauma(t::WALL_SLAM_SHAKE);
        }
    }
}

/// 잎이 흩날린다(떨어지는 자리·내려앉는 자리).
fn fall_leaves(fx: &mut Vec<Fx>, at: Vec2, n: usize) {
    burst(fx, at, n / 2, LEAF, 70.0);
    burst(fx, at, n - n / 2, LEAF_DARK, 50.0);
}
