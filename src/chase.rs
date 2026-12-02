//! 문을 넘어 쫓기(0321): 플레이어 칸에서 퍼진 거리 지도 한 장을 쫓는 적이 같이 읽는다.
//!
//! 잠기지 않는 싸움방의 적은 플레이어가 방을 나가도 따라온다. 곧게 다가가는 걸음으로는 벽에 붙어 비비기만 하니,
//! 플레이어가 **안 보이는 동안만** 이 지도를 따라 걷는다(보이면 예전 그대로 — 다가가고, 예고하고, 친다).
//! - 지도는 벽 칸·잠긴 문과 **부딪힘 상자가 덮는 칸**(부술 것·상자)을 같이 안다 — 길과 몸이 같은 장애물을 본다.
//! - 겨누는 자리는 다음 칸이 아니라, 길을 따라 앞으로 몇 칸 가운데 **몸 폭으로 곧게 갈 수 있는 가장 먼 칸**(끈 당기기).
//! - 셈은 플레이어의 칸·문·상자가 바뀔 때만(`fresh`), 지도 크기에만 비례한다(적 수와 무관).
//!
//! KB `concepts/enemy-chase-pathfinding-for-action-games.md`.

use macroquad::prelude::*;

use crate::map::TILE;
use crate::room::Room;
use crate::tuning as t;

/// 닿을 수 없는 칸.
const FAR: u16 = u16::MAX;
const NEAR4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// 지도를 다시 셀 때를 가르는 열쇠: 플레이어의 칸 · 막는 사각형 수(부술 것이 깨지면 준다) · 문이 잠겼나.
type Key = (i32, i32, usize, bool);

pub struct Flow {
    w: i32,
    h: i32,
    blocked: Vec<bool>,
    dist: Vec<u16>,
    key: Key,
}

fn cell_of(p: Vec2) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
}

fn center((x, y): (i32, i32)) -> Vec2 {
    vec2(x as f32 * TILE + TILE / 2.0, y as f32 * TILE + TILE / 2.0)
}

impl Flow {
    fn key(room: &Room, goal: Vec2) -> Key {
        let (x, y) = cell_of(goal);
        (x, y, room.solids.len(), room.doors_locked())
    }

    /// 이 지도가 지금도 맞나(플레이어가 같은 칸에 있고 문·상자가 그대로다).
    pub fn fresh(&self, room: &Room, goal: Vec2) -> bool {
        self.key == Self::key(room, goal)
    }

    /// `goal`(플레이어)의 칸에서 너비 우선으로 퍼진 거리 지도. 격자 방이 아니면 없다.
    pub fn build(room: &Room, goal: Vec2) -> Option<Self> {
        let g = room.grid.as_ref()?;
        let (w, h) = (g.w as i32, g.h as i32);
        let mut blocked = vec![false; g.w * g.h];
        // 막는 사각형(벽 칸 묶음·잠긴 문·소품)이 덮는 칸. 칸 끝에 살짝 걸친 것은 이웃 칸까지 막지 않게 2px 여유.
        for s in &room.solids {
            if s.w <= 4.0 || s.h <= 4.0 {
                continue;
            }
            let x0 = (((s.x + 2.0) / TILE).floor() as i32).max(0);
            let y0 = (((s.y + 2.0) / TILE).floor() as i32).max(0);
            let x1 = (((s.right() - 2.0) / TILE).floor() as i32).min(w - 1);
            let y1 = (((s.bottom() - 2.0) / TILE).floor() as i32).min(h - 1);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    blocked[(y * w + x) as usize] = true;
                }
            }
        }
        let key = Self::key(room, goal);
        let mut flow = Self {
            w,
            h,
            blocked,
            dist: vec![FAR; g.w * g.h],
            key,
        };
        let (gx, gy) = (key.0, key.1);
        if gx < 0 || gy < 0 || gx >= w || gy >= h {
            return Some(flow);
        }
        // 플레이어가 선 칸은 막혀 있어도 연다(상자 곁에 붙어 선 칸).
        flow.blocked[(gy * w + gx) as usize] = false;
        flow.dist[(gy * w + gx) as usize] = 0;
        let mut queue = std::collections::VecDeque::from([(gx, gy)]);
        while let Some((x, y)) = queue.pop_front() {
            let d = flow.dist[(y * w + x) as usize];
            for (dx, dy) in NEAR4 {
                let (nx, ny) = (x + dx, y + dy);
                if flow.walkable((nx, ny)) && flow.at((nx, ny)) == FAR {
                    flow.dist[(ny * w + nx) as usize] = d + 1;
                    queue.push_back((nx, ny));
                }
            }
        }
        Some(flow)
    }

    fn walkable(&self, (x, y): (i32, i32)) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && !self.blocked[(y * self.w + x) as usize]
    }

    fn at(&self, (x, y): (i32, i32)) -> u16 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            FAR
        } else {
            self.dist[(y * self.w + x) as usize]
        }
    }

    /// 플레이어까지 걸어서 몇 칸인가(닿을 수 없으면 `None`).
    #[cfg(test)]
    pub fn steps(&self, from: Vec2) -> Option<u16> {
        Some(self.at(cell_of(from))).filter(|d| *d != FAR)
    }

    /// 반지름 `r`인 몸이 `a`에서 `b`까지 곧게 갈 수 있나: 가운데 줄 + 양옆(± 반지름) 줄. 양옆 줄은 처음·끝의 반지름 안을
    /// 빼고 본다 — 벽에 붙어 선 몸이나 벽에 붙어 선 플레이어 쪽이 늘 "막힘"이 되지 않게.
    pub fn clear(&self, a: Vec2, b: Vec2, r: f32) -> bool {
        let d = b - a;
        let len = d.length();
        if len < 1.0 {
            return true;
        }
        let dir = d / len;
        let side = dir.perp() * r;
        let n = (len / 4.0).ceil() as usize;
        for i in 0..=n {
            let s = (i as f32 * 4.0).min(len);
            let p = a + dir * s;
            if !self.walkable(cell_of(p)) {
                return false;
            }
            if s > r
                && s < len - r
                && (!self.walkable(cell_of(p + side)) || !self.walkable(cell_of(p - side)))
            {
                return false;
            }
        }
        true
    }

    /// `pos`에 선 몸이 걸어갈 쪽(단위 벡터). 길이 없으면(잠긴 문 너머) `None` — 그 자리에서 기다린다.
    pub fn steer(&self, pos: Vec2, r: f32) -> Option<Vec2> {
        let mut at = cell_of(pos);
        let mut first = None;
        if self.at(at) == FAR {
            // 벽 모서리·상자에 걸쳐 선 몸: 곁의 닿는 칸 가운데 플레이어에 가장 가까운 칸으로 먼저.
            at = NEAR4
                .iter()
                .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                .filter(|c| self.at(*c) != FAR)
                .min_by_key(|c| self.at(*c))?;
            first = Some(center(at));
        }
        let mut aim = first.filter(|c| self.clear(pos, *c, r));
        for _ in 0..t::CHASE_AHEAD {
            let d = self.at(at);
            if d == 0 {
                break;
            }
            let Some(next) = NEAR4
                .iter()
                .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                .find(|c| self.at(*c) == d - 1)
            else {
                break;
            };
            let c = center(next);
            first = first.or(Some(c));
            if self.clear(pos, c, r) {
                aim = Some(c);
            }
            at = next;
        }
        let to = aim.or(first)?;
        Some((to - pos).normalize_or_zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Cell, Grid};

    /// ASCII 지도에서 방을 만든다: `#` 벽, `D` 문, 나머지 바닥.
    fn room(rows: &[&str]) -> Room {
        let mut g = Grid::filled(rows[0].len(), rows.len(), Cell::Floor);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                match ch {
                    '#' => g.set(x, y, Cell::Wall),
                    'D' => g.set(x, y, Cell::Door),
                    _ => {}
                }
            }
        }
        Room::from_grid(g, Vec::new(), Vec::new())
    }

    fn spot(rows: &[&str], mark: char) -> Vec2 {
        for (y, row) in rows.iter().enumerate() {
            if let Some(x) = row.chars().position(|c| c == mark) {
                return center((x as i32, y as i32));
            }
        }
        panic!("지도에 {mark}가 없다");
    }

    const TWO_ROOMS: [&str; 9] = [
        "###################",
        "#........#........#",
        "#........#........#",
        "#.e......#........#",
        "#........#......p.#",
        "#........#........#",
        "#........D........#",
        "#........#........#",
        "###################",
    ];

    /// 벽 너머의 플레이어는 안 보이고, 지도를 따라 걸으면 문을 지나 닿는다 — 곧게 걸으면 벽에 붙어 비빈다.
    #[test]
    fn chaser_walks_through_the_door_to_reach_the_player() {
        let r = room(&TWO_ROOMS);
        let (e, p) = (spot(&TWO_ROOMS, 'e'), spot(&TWO_ROOMS, 'p'));
        let flow = Flow::build(&r, p).expect("격자 방");
        assert!(!flow.clear(e, p, 6.0), "벽 너머는 안 보인다");
        assert!(flow.steps(e).is_some());
        let mut pos = e;
        let mut seen = false;
        for _ in 0..600 {
            if flow.clear(pos, p, 6.0) {
                seen = true;
                break;
            }
            let dir = flow.steer(pos, 6.0).expect("길이 있다");
            pos += dir * 60.0 / 60.0;
            let mut q = pos;
            r.resolve_circle(&mut q, 6.0);
            pos = q;
        }
        assert!(seen, "10초 안에 플레이어가 보이는 자리까지 온다: {pos:?}");
        // 문을 지났다(오른쪽 방).
        assert!(pos.x > 9.0 * TILE);
    }

    /// 끈 당기기: 열린 바닥에서는 다음 칸이 아니라 멀리 곧게 겨눈다(계단처럼 꺾이지 않는다).
    #[test]
    fn steering_aims_far_across_open_floor() {
        let rows = [
            "###########",
            "#.........#",
            "#.e.......#",
            "#....#....#",
            "#....#..p.#",
            "#....#....#",
            "###########",
        ];
        let r = room(&rows);
        let (e, p) = (spot(&rows, 'e'), spot(&rows, 'p'));
        let flow = Flow::build(&r, p).expect("격자 방");
        let dir = flow.steer(e, 5.0).expect("길");
        // 오른쪽으로 벽 끝을 돌아간다: 겨누는 쪽에 오른쪽 성분이 크다(곧은 아래가 아니다).
        assert!(dir.x > 0.5, "{dir:?}");
    }

    /// 문이 잠기면 길이 끊긴다 — 문 밖에서 기다린다. 열리면 다시 셈한다(열쇠가 바뀐다).
    #[test]
    fn locked_door_cuts_the_path_until_it_opens() {
        let mut r = room(&TWO_ROOMS);
        let (e, p) = (spot(&TWO_ROOMS, 'e'), spot(&TWO_ROOMS, 'p'));
        r.set_doors_locked(true);
        let shut = Flow::build(&r, p).expect("격자 방");
        assert!(shut.steps(e).is_none() && shut.steer(e, 6.0).is_none());
        r.set_doors_locked(false);
        assert!(!shut.fresh(&r, p), "문이 열리면 지도를 다시 센다");
        let open = Flow::build(&r, p).expect("격자 방");
        assert!(open.fresh(&r, p) && open.steer(e, 6.0).is_some());
        // 플레이어가 다른 칸으로 가도 다시 센다.
        assert!(!open.fresh(&r, p + vec2(TILE, 0.0)));
    }

    /// 지도는 부딪힘 상자(부술 것·상자)도 안다 — 길이 상자를 지나가지 않는다.
    #[test]
    fn props_block_the_map_like_walls() {
        let rows = [
            "#########",
            "#...#...#",
            "#.e.x.p.#",
            "#...#...#",
            "#.......#",
            "#########",
        ];
        let mut r = room(&rows);
        let x = spot(&rows, 'x');
        let (e, p) = (spot(&rows, 'e'), spot(&rows, 'p'));
        let before = Flow::build(&r, p).expect("격자 방").steps(e);
        r.add_prop(crate::room::Prop {
            rect: Rect::new(x.x - 6.0, x.y - 6.0, 12.0, 12.0),
            kind: crate::room::PropKind::Rock,
        });
        let after = Flow::build(&r, p).expect("격자 방").steps(e);
        assert_eq!(before, Some(4));
        assert!(after.is_some_and(|d| d > 4), "상자를 돌아간다: {after:?}");
    }
}
