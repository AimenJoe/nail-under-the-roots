//! 문을 넘어 쫓기(0321): 플레이어 칸에서 퍼진 거리 지도 한 장을 쫓는 적이 같이 읽는다.
//!
//! 잠기지 않는 싸움방의 적은 플레이어가 방을 나가도 따라온다. 곧게 다가가는 걸음으로는 벽에 붙어 비비기만 하니,
//! 플레이어가 **안 보이는 동안만** 이 지도를 따라 걷는다(보이면 예전 그대로 — 다가가고, 예고하고, 친다).
//! - 지도는 벽 칸·잠긴 문과 **부딪힘 상자가 덮는 칸**(부술 것·상자)을 같이 안다 — 길과 몸이 같은 장애물을 본다.
//! - 겨누는 자리는 다음 칸이 아니라, 길을 따라 앞으로 몇 칸 가운데 **몸 폭으로 곧게 갈 수 있는 가장 먼 칸**(끈 당기기).
//! - 셈은 플레이어의 칸·문·상자가 바뀔 때만(`fresh`), 지도 크기에만 비례한다(적 수와 무관).
//! - 0327(사장 2026-12-03 "막힌 길이나 함정을 돌아오지 않고 직선으로만 접근하는 게 너무 멍청함"): 쫓는 적만이 아니라
//!   **걷는 적 모두**가 쓴다. 칸마다 걸음 값이 있어(가시덤불 `CHASE_THORN_COST`·물살 `CHASE_STREAM_COST`·실 그물 `CHASE_WEB_COST`)
//!   거리 지도는 걸음 값의 합(다익스트라)이다 — 덤불을 돌아가는 길이 짧으면 돌아간다. "곧게 보인다"(`clear`)는 덤불 칸을
//!   막힘으로 본다(끝 칸은 빼고) — 덤불 너머의 플레이어에게 곧게 걸어 들어가지 않는다.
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
type Key = (i32, i32, usize, bool, usize);

pub struct Flow {
    w: i32,
    h: i32,
    blocked: Vec<bool>,
    /// 칸에 들어설 때의 걸음 값(바닥 1, 함정은 더 크다).
    cost: Vec<u8>,
    dist: Vec<u16>,
    key: Key,
    /// 2장 T2 턱(`heights::Drop`): (턱 칸, 내려앉는 칸) — 위에서 아래로만 잇는다.
    drops: Vec<((i32, i32), (i32, i32))>,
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
        (
            x,
            y,
            room.solids.len(),
            room.doors_locked(),
            room.thorns.len() + room.streams.len() + room.webs.len(),
        )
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
        // 함정 칸의 걸음 값: 같은 칸에 둘이면 큰 쪽.
        let mut cost = vec![1u8; g.w * g.h];
        let mut mark = |p: Vec2, c: u8| {
            let (x, y) = cell_of(p);
            if x >= 0 && y >= 0 && x < w && y < h {
                let i = (y * w + x) as usize;
                cost[i] = cost[i].max(c);
            }
        };
        for p in &room.thorns {
            mark(*p, t::CHASE_THORN_COST);
        }
        for (p, _) in &room.streams {
            mark(*p, t::CHASE_STREAM_COST);
        }
        for p in &room.webs {
            mark(*p, t::CHASE_WEB_COST);
        }
        let key = Self::key(room, goal);
        let mut flow = Self {
            w,
            h,
            blocked,
            cost,
            dist: vec![FAR; g.w * g.h],
            key,
            drops: room
                .heights
                .as_ref()
                .map(|h| {
                    h.drops()
                        .iter()
                        .map(|d| (d.from, cell_of(d.land)))
                        .collect()
                })
                .unwrap_or_default(),
        };
        let (gx, gy) = (key.0, key.1);
        if gx < 0 || gy < 0 || gx >= w || gy >= h {
            return Some(flow);
        }
        // 플레이어가 선 칸은 막혀 있어도 연다(상자 곁에 붙어 선 칸).
        flow.blocked[(gy * w + gx) as usize] = false;
        flow.dist[(gy * w + gx) as usize] = 0;
        // 걸음 값이 작은 정수라 다익스트라를 칸 무더기(버킷)로 — 지도 크기에 비례한다.
        let mut buckets: Vec<Vec<(i32, i32)>> = vec![vec![(gx, gy)]];
        let mut d = 0usize;
        while d < buckets.len() {
            while let Some((x, y)) = buckets[d].pop() {
                if flow.at((x, y)) as usize != d {
                    continue;
                }
                // 턱(2장 T2): 이 칸에 내려앉는 턱 칸은 여기서 한 걸음(`CHASE_LEDGE_COST`) — 거꾸로(올라오기)는 없다.
                let ups = flow
                    .drops
                    .iter()
                    .filter(|(_, land)| *land == (x, y))
                    .map(|(from, _)| (*from, t::CHASE_LEDGE_COST));
                let near = NEAR4.iter().map(|(dx, dy)| ((x + dx, y + dy), 0u8));
                for ((nx, ny), ledge) in near.chain(ups).collect::<Vec<_>>() {
                    if !flow.walkable((nx, ny)) {
                        continue;
                    }
                    let i = (ny * w + nx) as usize;
                    let nd = d + if ledge > 0 {
                        ledge as usize
                    } else {
                        flow.cost[i] as usize
                    };
                    if nd < flow.dist[i] as usize && nd < FAR as usize {
                        flow.dist[i] = nd as u16;
                        if buckets.len() <= nd {
                            buckets.resize_with(nd + 1, Vec::new);
                        }
                        buckets[nd].push((nx, ny));
                    }
                }
            }
            d += 1;
        }
        Some(flow)
    }

    fn walkable(&self, (x, y): (i32, i32)) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && !self.blocked[(y * self.w + x) as usize]
    }

    /// 곧게 걸어 들어가지 않는 칸(가시덤불).
    fn avoid(&self, (x, y): (i32, i32)) -> bool {
        x >= 0
            && y >= 0
            && x < self.w
            && y < self.h
            && self.cost[(y * self.w + x) as usize] >= t::CHASE_THORN_COST
    }

    fn at(&self, (x, y): (i32, i32)) -> u16 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            FAR
        } else {
            self.dist[(y * self.w + x) as usize]
        }
    }

    /// 턱 칸에 선 몸이 뛰어내리는 것이 플레이어로 가는 가장 짧은 길이면 내려앉을 칸 가운데(2장 T2).
    pub fn drop_from(&self, pos: Vec2) -> Option<Vec2> {
        let at = cell_of(pos);
        let here = self.at(at);
        let walk = NEAR4
            .iter()
            .map(|(dx, dy)| self.at((at.0 + dx, at.1 + dy)))
            .min()
            .unwrap_or(FAR);
        self.drops
            .iter()
            .filter(|(from, land)| *from == at && self.at(*land) < here && self.at(*land) < walk)
            .min_by_key(|(_, land)| self.at(*land))
            .map(|(_, land)| center(*land))
    }

    /// 이 자리의 칸에 플레이어가 걸어서 닿나(벽·잠긴 문·상자 너머가 아니다). 무너지는 천장의 돌 자리(사장 2026-12-04).
    pub fn reaches(&self, p: Vec2) -> bool {
        self.at(cell_of(p)) != FAR
    }

    /// 플레이어까지 걸음 값의 합(바닥만이면 칸 수, 닿을 수 없으면 `None`).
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
        let (from, to) = (cell_of(a), cell_of(b));
        for i in 0..=n {
            let s = (i as f32 * 4.0).min(len);
            let p = a + dir * s;
            let c = cell_of(p);
            if !self.walkable(c) {
                return false;
            }
            // 덤불은 곧게 지나가지 않는다 — 선 칸·플레이어 칸은 빼고(덤불 위에 선 플레이어에게는 다가간다).
            if c != from && c != to && self.avoid(c) {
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
            // 걸음 값이 칸마다 달라 "하나 작은 칸"이 아니라 가장 작은 이웃으로(다익스트라의 내리막).
            let Some(next) = NEAR4
                .iter()
                .map(|(dx, dy)| (at.0 + dx, at.1 + dy))
                .filter(|c| self.at(*c) < d)
                .min_by_key(|c| self.at(*c))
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
        let mut r = Room::from_grid(g, Vec::new(), Vec::new());
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == 't' {
                    r.thorns.push(center((x as i32, y as i32)));
                }
            }
        }
        r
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

    /// 가시덤불 띠(0327): 곧게 가면 덤불을 지나는 자리라도 "곧게 보인다"가 아니다 — 띠 끝의 틈으로 돌아간다.
    /// 틈이 너무 멀면(덤불 한 칸이 돌아가는 길보다 싸면) 덤불을 지난다.
    #[test]
    fn walkers_go_around_thorns_when_the_way_round_is_short() {
        let rows = [
            "#############",
            "#...........#",
            "#.....t.....#",
            "#.e...t...p.#",
            "#.....t.....#",
            "#.....t.....#",
            "#...........#",
            "#############",
        ];
        let r = room(&rows);
        let (e, p) = (spot(&rows, 'e'), spot(&rows, 'p'));
        let flow = Flow::build(&r, p).expect("격자 방");
        assert!(!flow.clear(e, p, 5.0), "덤불 너머로 곧게 걷지 않는다");
        let mut pos = e;
        let mut stung = false;
        for _ in 0..600 {
            if flow.clear(pos, p, 5.0) {
                break;
            }
            pos += flow.steer(pos, 5.0).expect("길") * 1.0;
            let mut q = pos;
            r.resolve_circle(&mut q, 5.0);
            pos = q;
            stung |= r
                .thorns
                .iter()
                .any(|c| (*c - pos).length() < t::THORN_R + 5.0 - 2.0);
        }
        assert!(flow.clear(pos, p, 5.0), "돌아가 보이는 자리까지: {pos:?}");
        assert!(!stung, "덤불을 밟지 않는다");
        // 덤불로 꽉 막힌 벽이면 지나서라도 온다(길이 없지는 않다).
        let wall = [
            "#########",
            "#...t...#",
            "#.e.t.p.#",
            "#...t...#",
            "#########",
        ];
        let r = room(&wall);
        let (e, p) = (spot(&wall, 'e'), spot(&wall, 'p'));
        let flow = Flow::build(&r, p).expect("격자 방");
        assert_eq!(flow.steps(e), Some(3 + t::CHASE_THORN_COST as u16));
        assert!(flow.steer(e, 5.0).is_some_and(|d| d.x > 0.5));
    }
}
