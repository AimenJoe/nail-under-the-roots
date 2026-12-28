//! 물방개(2장 물가 숲, M5-3 — `regions.md` "물방개"): 얕은 물에 잠겨 헤엄치다 곁의 땅으로 솟아 덮치고, 땅에서는 물로 돌아간다.
//! 웅크림·솟기는 청설모·작은 거미와 같은 `Crouch` → `Leap`(내려앉을 자리 원판)을 쓴다 — 다른 것은 잠긴 동안과 땅의 걸음.

use super::*;

/// 물방개가 헤엄칠 수 있는 자리: 물 칸(물살·웅덩이)이고 막히지 않았다(깊은 물 `:`은 막는 칸이라 못 들어간다).
pub fn swims_at(room: &Room, p: Vec2) -> bool {
    room.water_at(p) && !room.is_solid(p, 1.0)
}

impl Enemy {
    /// 잠긴 동안: 물 칸 안에서만 플레이어 쪽으로 헤엄친다. `DIVER_UNDER_MIN`이 지나고 가까우면 물속에서 웅크린다.
    pub(super) fn tick_dive(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let time = time + dt;
        if !c.targetable {
            self.state = State::Under { time };
            return;
        }
        self.facing = c.dir_to_player.normalize_or(self.facing);
        if time >= t::DIVER_UNDER_MIN && c.dist < self.sp().trigger {
            self.state = State::Crouch {
                time: 0.0,
                target: c.player_pos,
            };
            return;
        }
        // 물 밖으로 나가는 걸음은 버린다 — 한 축씩이라도 물 안이면 그쪽으로(물가를 따라 미끄러진다).
        let step = c.dir_to_player * t::DIVER_SWIM_SPEED * dt;
        for s in [step, vec2(step.x, 0.0), vec2(0.0, step.y)] {
            if s != Vec2::ZERO && swims_at(c.room, self.pos + s) {
                self.pos += s;
                break;
            }
        }
        self.state = State::Under { time };
    }

    /// 땅 위(내려앉아 쉰 뒤): 물 칸이면 잠기고, 아니면 가장 가까운 물 칸으로 느리게 걷는다(그동안이 틈).
    /// 둘레에 물이 하나도 없으면 그 자리에서 다시 웅크려 뛴다(물가가 아닌 데 떨어진 때).
    pub(super) fn tick_wade(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        if swims_at(c.room, self.pos) {
            c.events.push(Event::Dive(self.pos));
            self.state = State::Under { time: 0.0 };
            return;
        }
        let near = c
            .room
            .water_cells()
            .filter(|w| !c.room.is_solid(*w, 1.0))
            .min_by(|a, b| {
                a.distance_squared(self.pos)
                    .total_cmp(&b.distance_squared(self.pos))
            });
        match near {
            Some(w) => {
                let d = (w - self.pos).normalize_or_zero();
                self.facing = d.normalize_or(self.facing);
                self.pos += d * self.speed() * dt;
            }
            None if c.targetable => {
                self.state = State::Crouch {
                    time: 0.0,
                    target: c.player_pos,
                };
            }
            None => {}
        }
    }
}
