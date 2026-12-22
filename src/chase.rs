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

/// 방 교체·장애물 배치가 달라지거나, 플레이어가 다른 칸으로 가면 다시 센다.
type Key = ((i32, i32), usize, usize, usize);
/// 짧은 정수 거리는 순환 버킷으로. 가장 긴 한 걸음보다 버킷이 많아 현재 거리와 다음 바퀴가 겹치지 않는다.
const BUCKETS: usize = 1 + max_cost([
    t::CHASE_THORN_COST,
    t::CHASE_STREAM_COST,
    t::CHASE_WEB_COST,
    t::CHASE_LEDGE_COST,
]);

const fn max_cost(costs: [u8; 4]) -> usize {
    let (mut max, mut i) = (1, 0);
    while i < costs.len() {
        if costs[i] as usize > max {
            max = costs[i] as usize;
        }
        i += 1;
    }
    max
}
type Edge = ((i32, i32), (i32, i32));

#[derive(Default)]
pub struct Flow {
    w: i32,
    h: i32,
    blocked: Vec<bool>,
    /// 칸에 들어설 때의 걸음 값(바닥 1, 함정은 더 크다).
    cost: Vec<u8>,
    dist: Vec<u16>,
    key: Key,
    /// 움직이는 적이 그물을 추가하고 공격이 자른다. 같은 틱에 개수가 같아져도 위치가 바뀌면 다시 센다.
    webs: Vec<Vec2>,
    /// 2장 T2 턱: (턱 칸, 내려앉는 칸) — 위에서 아래로만 잇는다.
    drops: Vec<Edge>,
    buckets: [Vec<(i32, i32)>; BUCKETS],
}

fn cell_of(p: Vec2) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
}

fn center((x, y): (i32, i32)) -> Vec2 {
    vec2(x as f32 * TILE + TILE / 2.0, y as f32 * TILE + TILE / 2.0)
}

impl Flow {
    fn key(room: &Room, goal: Vec2) -> Key {
        (
            cell_of(goal),
            room.block_layout(),
            room.thorns.len(),
            room.streams.len(),
        )
    }

    /// 같은 칸·충돌 배치·함정인가. 덤불과 물살의 위치는 진입할 때 정해지고, 그물은 전투 중에도 움직인다.
    pub fn fresh(&self, room: &Room, goal: Vec2) -> bool {
        self.key == Self::key(room, goal) && self.webs == room.webs
    }

    /// 한 번 만들어 바로 쓰는 시험·도구용 거리 지도. 플레이 중에는 `refresh`로 할당을 돌려 쓴다.
    #[cfg(test)]
    pub fn build(room: &Room, goal: Vec2) -> Option<Self> {
        let mut flow = None;
        Self::refresh(&mut flow, room, goal);
        flow
    }

    pub fn refresh(slot: &mut Option<Self>, room: &Room, goal: Vec2) {
        let Some(g) = &room.grid else {
            *slot = None;
            return;
        };
        let flow = slot.get_or_insert_with(Self::default);
        if flow.fresh(room, goal) {
            return;
        }
        flow.rebuild(room, g, goal);
    }

    fn rebuild(&mut self, room: &Room, g: &crate::map::Grid, goal: Vec2) {
        let (w, h) = (g.w as i32, g.h as i32);
        (self.w, self.h) = (w, h);
        let len = g.w * g.h;
        self.blocked.resize(len, false);
        self.blocked.fill(false);
        self.cost.resize(len, 1);
        self.cost.fill(1);
        self.dist.resize(len, FAR);
        self.dist.fill(FAR);
        self.key = Self::key(room, goal);
        self.webs.clone_from(&room.webs);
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
                    self.blocked[(y * w + x) as usize] = true;
                }
            }
        }
        // 함정 칸의 걸음 값: 같은 칸에 둘이면 큰 쪽.
        let mut mark = |p: Vec2, c: u8| {
            let (x, y) = cell_of(p);
            if x >= 0 && y >= 0 && x < w && y < h {
                let i = (y * w + x) as usize;
                self.cost[i] = self.cost[i].max(c);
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
        self.drops.clear();
        if let Some(h) = &room.heights {
            self.drops
                .extend(h.drops().iter().map(|d| (d.from, cell_of(d.land))));
        }
        let (gx, gy) = self.key.0;
        if gx < 0 || gy < 0 || gx >= w || gy >= h {
            return;
        }
        // 플레이어가 선 칸은 막혀 있어도 연다(상자 곁에 붙어 선 칸).
        self.blocked[(gy * w + gx) as usize] = false;
        self.dist[(gy * w + gx) as usize] = 0;
        self.buckets[0].push((gx, gy));
        let (mut d, mut pending) = (0usize, 1usize);
        while pending > 0 {
            while let Some((x, y)) = self.buckets[d % BUCKETS].pop() {
                pending -= 1;
                if self.at((x, y)) as usize != d {
                    continue;
                }
                for (dx, dy) in NEAR4 {
                    pending += usize::from(self.relax((x + dx, y + dy), d, None));
                }
                // 이 칸에 내려앉는 턱은 여기서 한 걸음 — 거꾸로 올라오기는 없다.
                for i in 0..self.drops.len() {
                    let (from, land) = self.drops[i];
                    if land == (x, y) {
                        pending += usize::from(self.relax(from, d, Some(t::CHASE_LEDGE_COST)));
                    }
                }
            }
            d += 1;
        }
    }

    fn relax(&mut self, to: (i32, i32), d: usize, ledge: Option<u8>) -> bool {
        if !self.walkable(to) {
            return false;
        }
        let i = (to.1 * self.w + to.0) as usize;
        let nd = d + ledge.unwrap_or(self.cost[i]) as usize;
        if nd >= self.dist[i] as usize {
            return false;
        }
        self.dist[i] = nd as u16;
        self.buckets[nd % BUCKETS].push(to);
        true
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
    fn refresh_handles_same_count_blocker_and_web_moves() {
        let mut room = Room::from_grid(
            crate::map::Grid::filled(12, 3, crate::map::Cell::Floor),
            Vec::new(),
            Vec::new(),
        );
        let left = center((0, 1));
        let right = center((11, 1));
        room.set_blockers(vec![Rect::new(TILE * 5.0, 0.0, TILE, TILE * 3.0)]);
        room.webs.push(center((1, 1)));
        let mut slot = Flow::build(&room, left);
        let before = slot.as_ref().unwrap();
        assert!(!before.reaches(right));
        let blocked = before.blocked.as_ptr();
        let distances = before.dist.as_ptr();

        // 같은 개수의 장애물을 끝으로 옮기면 막혔던 길이 열린다.
        room.set_blockers(vec![Rect::new(TILE * 5.0, 0.0, TILE, TILE)]);
        assert!(!before.fresh(&room, left));
        Flow::refresh(&mut slot, &room, left);
        let after = slot.as_ref().unwrap();
        assert!(after.reaches(right));
        assert_eq!(after.blocked.as_ptr(), blocked);
        assert_eq!(after.dist.as_ptr(), distances);
        assert_eq!(after.cost[13], t::CHASE_WEB_COST);

        // 그물을 같은 개수만큼 다시 깔아도 비용이 붙는 칸은 갱신된다.
        room.webs[0] = right;
        assert!(!after.fresh(&room, left));
        Flow::refresh(&mut slot, &room, left);
        let after = slot.as_ref().unwrap();
        assert_eq!(after.cost[13], 1);
        assert_eq!(after.cost[23], t::CHASE_WEB_COST);
        assert!(after.fresh(&room, left));
    }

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
