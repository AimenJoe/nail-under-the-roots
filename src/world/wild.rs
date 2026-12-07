//! 2장 들판의 월드 쪽(`src/wild.rs`의 지도·규칙을 얹는다 — `docs/chapter-2/systems.md` S3·S4·S5):
//! 지역 지도로 월드 만들기, 큰 풀(느려짐·숨기·눕기), 맴도는 바람(밀기), 보이는 적이 깨는 거리, 따라오는 포포.

use super::*;
use crate::heights::Heights;
use crate::wild::{self, Grass, Wind, REGIONS};

impl World {
    /// 지역 지도 한 장의 월드. `start`가 있으면 그 표시(`'1'`~`'9'`) 자리에서, 없으면 `P`에서 시작한다(개발 줄).
    /// 들쥐는 자는 채로 놓인다(보이는 적 — 가까이 가야 깬다). 포포가 곁에서 따라온다.
    pub fn wild(region: usize, start: Option<char>) -> World {
        let r = &REGIONS[region];
        let p = crate::map::parse(r.rows);
        let heights = Heights::parse(r.levels, &p.grid);
        let at = start
            .and_then(|c| p.marks.iter().find(|(m, _)| *m == c).map(|(_, at)| *at))
            .unwrap_or(p.start);
        let mut w = World::empty();
        w.room = Room::from_grid(p.grid, p.props, p.spawn_points);
        w.room.heights = Some(heights);
        w.room.grass = Grass::parse(r.rows);
        w.room.wind = Wind::parse(r.rows);
        for (kind, pos) in p.enemies {
            let mut e = Enemy::new(kind, pos);
            e.asleep = true;
            w.enemies.push(e);
        }
        w.player.pos = at;
        w.player.prev_pos = at;
        w.npc = Some(Npc::standing(Who::Popo, at + vec2(-24.0, 4.0)));
        w.adv.place = Place::Wild;
        w.adv.home = Place::Wild;
        w.adv.save_pos = at;
        w.adv.entrance_pos = at;
        w.adv.shown_biome = Some(r.biome);
        w.biome = r.biome;
        w.snap_cam();
        w
    }

    /// 플레이어 틱 전: 큰 풀 안이면 느리게, 풀은 일어서고, 보이는 적이 깨는 거리를 정한다(풀 안에 숨으면 절반).
    pub(super) fn wild_pre(&mut self, dt: f32) {
        self.player.wade = false;
        if self.adv.place != Place::Wild {
            return;
        }
        let hidden = self
            .room
            .grass
            .as_ref()
            .is_some_and(|g| g.at(self.player.pos));
        self.player.wade = hidden && self.player.on_foot();
        if let Some(g) = self.room.grass.as_mut() {
            g.tick(dt);
        }
        let wake = if hidden {
            t::WILD_WAKE_GRASS
        } else {
            t::WILD_WAKE
        };
        for e in &mut self.enemies {
            e.aggro = wake;
        }
    }

    /// 플레이어 틱 뒤: 바람이 걷는 플레이어를 밀고(땅속·뛰는 중은 그대로), 휘두른 자리의 풀이 눕는다.
    pub(super) fn wild_post(&mut self, strike: Option<&Strike>, dt: f32) {
        if self.adv.place != Place::Wild {
            return;
        }
        let gust = wild::gust(self.time);
        if gust > 0.0 && self.player.on_foot() && self.player.is_alive() {
            if let Some(d) = self.room.wind.as_ref().and_then(|w| w.at(self.player.pos)) {
                self.player.pos += d * t::WIND_STRONG * gust * dt;
                let r = self.player.radius();
                self.room.resolve_circle(&mut self.player.pos, r);
            }
        }
        if let (Some(s), Some(g)) = (strike, self.room.grass.as_mut()) {
            // 휘두른 자리: 원이면 한가운데, 부채꼴이면 앞쪽 가운데.
            let at = match s.shape {
                crate::combat::Shape::Circle { center, .. } => center,
                crate::combat::Shape::Sector { origin, dir, r } => origin + dir * r * 0.6,
            };
            if g.flatten(at) {
                puff(&mut self.juice.fx, at, 4, GRASS_CHAFF, 5.0, 0.4);
            }
        }
    }

    /// 따라오는 포포(S3): 플레이어가 지나온 자리를 `TAIL_GAP` 뒤에서 그대로 밟는다. 막지도 맞지도 않는다.
    /// 깨어 있는 적이 가까우면 그 자리에 웅크리고(큰 풀밭이면 풀이 가려 준다), 조용해지면 다시 따라온다.
    /// 적 틱 뒤에 부른다(이웃의 `prev_pos`를 거기서 남긴다).
    pub(super) fn tick_tail(&mut self, dt: f32) {
        if self.adv.place != Place::Wild {
            return;
        }
        let pp = self.player.pos;
        let Some(n) = self.npc.as_mut() else { return };
        if self.player.on_foot() {
            self.trail.leave(pp);
        }
        self.trail.hiding = self
            .enemies
            .iter()
            .any(|e| e.alive && !e.asleep && e.pos.distance(pp) < t::TAIL_HIDE_R);
        if self.trail.hiding {
            return;
        }
        let to = self.trail.follow(n.pos, pp, t::TAIL_SPEED * dt);
        let step = to - n.pos;
        if step.length() > t::TAIL_FAR * 0.5 {
            // 한 번에 따라붙었다: 미끄러져 보이지 않게 그 자리에서 다시 선다.
            n.prev_pos = to;
        }
        if step.x.abs() > 0.05 {
            n.face_left = step.x < 0.0;
        }
        n.pos = to;
    }
}

/// 풀을 쳤을 때 날리는 검불.
const GRASS_CHAFF: Color = Color::new(0.62, 0.80, 0.36, 1.0);
