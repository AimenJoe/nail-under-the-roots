//! 높낮이의 월드 쪽(2장 T2 — `src/heights.rs`): 턱 밖으로 밀린 적이 아래 단으로 떨어진다(밀쳐 떨어뜨리기).
//! 같은 단끼리만 맞는 것은 타격·맞기 자리에서 `Room::same_level`로 본다(`strike.rs`).

use super::*;

impl World {
    /// 턱 칸에서 맞아 밀리는 동안(`Stunned`) `KNOCK_FALL_SPEED`보다 세게 턱 쪽으로 밀린 걷는 적은 옆면을 넘어
    /// 아래 단으로 떨어진다 — 피해와 어질. 제 발로 걷거나 돌진해서는 떨어지지 않는다(옆면이 벽이라 막힌다).
    pub(super) fn ledge_falls(&mut self, deaths: &mut Vec<(Vec2, Kind)>) {
        if self.room.heights.is_none() {
            return;
        }
        for e in self.enemies.iter_mut() {
            if !e.alive || e.flying() || e.is_boss() || !e.hittable() {
                continue;
            }
            if !matches!(e.state, crate::enemy::State::Stunned { .. })
                || e.vel.length() < t::KNOCK_FALL_SPEED
            {
                continue;
            }
            let Some(d) = self.room.drop_toward(e.pos, e.vel) else {
                continue;
            };
            let to = if d.dir.x != 0.0 {
                vec2(d.land.x, e.pos.y)
            } else {
                vec2(e.pos.x, d.land.y)
            };
            puff(&mut self.juice.fx, e.pos, 5, DIRT, 3.0, 0.3);
            e.pos = to;
            e.prev_pos = to;
            e.hurt(t::FALL_DAMAGE, d.dir, 0.0, t::FALL_STUN);
            e.vel = Vec2::ZERO;
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::WALL_SLAM_SHAKE);
            self.juice.fx.push(ring(to, 3.0, 16.0, 0.22, WHITE));
            clods(&mut self.juice.fx, to, 6, DIRT, 90.0);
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
