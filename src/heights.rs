//! 높낮이(2장 T2, `docs/chapter-2/systems.md` S11 T2 · `docs/chapter-2/plan.md`): 한 장 안의 단 0·1·2.
//!
//! 그림 문법은 3/4 탑다운 그대로(0006). 높은 단은 **옆면 벽으로 둘러싸인 바닥**이다 — 옆면은 지도의 벽 칸(`#`)이고
//! 굽기가 벽 아래 16px을 흙 앞면으로 그리니(terrain.rs "3/4 벼랑") 따로 그림을 두지 않는다. 그래서 충돌은 지금 벽 그대로이고,
//! 이 모듈이 더하는 것은 셋뿐이다:
//! - **단**: 칸마다 0·1·2. 타격은 같은 단끼리(`same`) — ALttP가 같은 층끼리만 맞히는 것과 같다(조사 2026-12-07).
//! - **비탈**(`/`): 벽이 없는 틈이라 걸어서 오르내린다. 두 단에 다 속한다(아래 단 + 1).
//! - **턱**(`v`): 위 단의 끝 칸. 그 쪽의 옆면(벽)을 넘어 아래 단으로 뛰어내릴 수 있다 — 위에서 아래로만(`drop_toward`).
//!
//! 높이 글자 층은 지도 ASCII와 같은 크기의 둘째 층이다(`docs/chapter-2/maps.md`의 기호): `.` 단 0 · `-` 단 1 · `=` 단 2 ·
//! `/` 비탈 · `v` 턱. 그 밖의 글자(벽 자리의 `#` 등)는 단 0으로 읽는다 — 벽 칸의 단은 쓰지 않는다.

use macroquad::prelude::*;

use crate::map::{cell_center, Cell, Grid, TILE};

/// 턱에서 뛰어내릴 수 있는 옆면 너비(칸) — 그 안에서 아래 단의 바닥을 찾는다.
const DROP_SCAN: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Plain,
    Slope,
    Ledge,
}

/// 턱 칸 하나에서 한 쪽으로 뛰어내리는 길.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drop {
    /// 턱 칸(격자 자리).
    pub from: (i32, i32),
    /// 뛰는 쪽(가로·세로 한 칸 단위 벡터).
    pub dir: Vec2,
    /// 내려앉는 칸 가운데.
    pub land: Vec2,
    /// 몇 단 내려가나(1·2).
    pub fall: u8,
}

impl Drop {
    /// 턱 칸 안의 `pos`에서 뛰면 내려앉는 자리 — 옆으로 어긋난 만큼은 그대로, 앞뒤만 내려앉는 칸으로.
    pub fn landing(&self, pos: Vec2) -> Vec2 {
        if self.dir.x != 0.0 {
            vec2(self.land.x, pos.y)
        } else {
            vec2(pos.x, self.land.y)
        }
    }
}

#[derive(Debug, Clone)]
pub struct Heights {
    w: usize,
    h: usize,
    lv: Vec<u8>,
    mark: Vec<Mark>,
    drops: Vec<Drop>,
    rims: Vec<Rim>,
}

/// 막힌 벼랑 끝(0350): 높은 단의 바닥 칸 하나의 한 쪽이 옆면(벽) 너머로 낮은 바닥을 내려다보는데 턱이 아닌 곳.
/// 그림은 여기에 막는 물건을 세운다 — "열린 풀 입술 = 뛸 수 있다, 무언가 서 있다 = 못 간다"(KB 높낮이 노트 "읽힘").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rim {
    pub at: (i32, i32),
    pub dir: Vec2,
}

impl Heights {
    /// 높이 글자 층을 읽는다. `grid`는 같은 지도의 칸(바닥·벽) — 턱 너머의 내려앉을 자리를 찾는 데 쓴다.
    pub fn parse(rows: &[&str], grid: &Grid) -> Self {
        let (w, h) = (grid.w, grid.h);
        let mut lv = vec![0u8; w * h];
        let mut mark = vec![Mark::Plain; w * h];
        for (y, row) in rows.iter().enumerate().take(h) {
            for (x, ch) in row.chars().enumerate().take(w) {
                let i = y * w + x;
                match ch {
                    '-' => lv[i] = 1,
                    '=' => lv[i] = 2,
                    '/' => mark[i] = Mark::Slope,
                    'v' => mark[i] = Mark::Ledge,
                    _ => {}
                }
            }
        }
        let mut hs = Self {
            w,
            h,
            lv,
            mark,
            drops: Vec::new(),
            rims: Vec::new(),
        };
        hs.settle(grid);
        hs.find_drops(grid);
        hs.find_rims(grid);
        hs
    }

    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h)
            .then(|| y as usize * self.w + x as usize)
    }

    /// 비탈·턱 칸의 단을 곁의 보통 바닥에서 정한다: 비탈은 곁의 가장 낮은 단(그 위 단까지 두 단에 속한다),
    /// 턱은 곁의 가장 높은 단(곁이 다 턱인 모서리 칸은 정해진 곁 턱의 단). 곁에 정해진 칸이 없으면 정해진 곁이 생길 때까지 되풀이한다.
    fn settle(&mut self, grid: &Grid) {
        let floor = |x: i32, y: i32| grid.get_i(x, y) != Cell::Wall;
        let mut known: Vec<bool> = self.mark.iter().map(|m| *m == Mark::Plain).collect();
        for _ in 0..self.w.max(self.h) {
            let mut changed = false;
            for y in 0..self.h as i32 {
                for x in 0..self.w as i32 {
                    let i = self.idx(x, y).unwrap_or(0);
                    if known[i] {
                        continue;
                    }
                    let near: Vec<u8> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .filter_map(|(dx, dy)| {
                            let j = self.idx(x + dx, y + dy)?;
                            // 턱은 이미 정해진 곁의 턱에서도 받는다(끝까지 턱인 줄의 모서리 칸 — 0344).
                            let from = self.mark[j] == Mark::Plain
                                || (self.mark[i] == Mark::Ledge && self.mark[j] == Mark::Ledge);
                            (known[j] && floor(x + dx, y + dy) && from).then_some(self.lv[j])
                        })
                        .collect();
                    let pick = match self.mark[i] {
                        Mark::Slope => near.iter().min().copied(),
                        _ => near.iter().max().copied(),
                    };
                    if let Some(l) = pick {
                        self.lv[i] = l;
                        known[i] = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// 턱 칸마다 네 쪽을 훑어, 옆면(벽 칸) `DROP_SCAN`칸 안쪽 또는 바로 곁에서 더 낮은 단의 보통 바닥을 만나면 그 길.
    fn find_drops(&mut self, grid: &Grid) {
        let mut drops = Vec::new();
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let Some(i) = self.idx(x, y) else { continue };
                if self.mark[i] != Mark::Ledge {
                    continue;
                }
                for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    for k in 1..=DROP_SCAN + 1 {
                        let (cx, cy) = (x + dx * k, y + dy * k);
                        let Some(j) = self.idx(cx, cy) else { break };
                        if grid.get_i(cx, cy) == Cell::Wall {
                            continue;
                        }
                        if self.mark[j] == Mark::Plain && self.lv[j] < self.lv[i] {
                            drops.push(Drop {
                                from: (x, y),
                                dir: vec2(dx as f32, dy as f32),
                                land: cell_center(cx as usize, cy as usize),
                                fall: self.lv[i] - self.lv[j],
                            });
                        }
                        break;
                    }
                }
            }
        }
        self.drops = drops;
    }

    /// 막힌 벼랑 끝: 비탈이 아닌 바닥 칸에서 네 쪽을 턱과 같게 훑어(바로 곁이 벽이어야 — 옆면), 더 낮은 단의 바닥을
    /// 만나는데 그 쪽 뛰어내리기가 없으면 끝. 벽 너머가 비탈이면 오르는 길이 곁에 있으니 빼지 않는다(비탈 둘레는 막힌 끝이다).
    fn find_rims(&mut self, grid: &Grid) {
        let mut rims = Vec::new();
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let Some(i) = self.idx(x, y) else { continue };
                if grid.get_i(x, y) == Cell::Wall || self.mark[i] == Mark::Slope {
                    continue;
                }
                for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
                    if grid.get_i(x + dx, y + dy) != Cell::Wall {
                        continue;
                    }
                    let dir = vec2(dx as f32, dy as f32);
                    if self.drops.iter().any(|d| d.from == (x, y) && d.dir == dir) {
                        continue;
                    }
                    for k in 2..=DROP_SCAN + 1 {
                        let (cx, cy) = (x + dx * k, y + dy * k);
                        let Some(j) = self.idx(cx, cy) else { break };
                        if grid.get_i(cx, cy) == Cell::Wall {
                            continue;
                        }
                        if self.lv[j] < self.lv[i] {
                            rims.push(Rim { at: (x, y), dir });
                        }
                        break;
                    }
                }
            }
        }
        self.rims = rims;
    }

    /// 막힌 벼랑 끝들(그리기).
    pub fn rims(&self) -> &[Rim] {
        &self.rims
    }

    fn cell(p: Vec2) -> (i32, i32) {
        ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
    }

    /// 이 자리의 단(비탈이면 아래 단).
    pub fn level(&self, p: Vec2) -> u8 {
        let (x, y) = Self::cell(p);
        self.idx(x, y).map_or(0, |i| self.lv[i])
    }

    /// 이 자리가 속한 단들(비트): 보통 칸은 하나, 비탈은 아래·위 둘.
    pub fn mask(&self, p: Vec2) -> u8 {
        let (x, y) = Self::cell(p);
        match self.idx(x, y) {
            Some(i) if self.mark[i] == Mark::Slope => 0b11 << self.lv[i],
            Some(i) => 1 << self.lv[i],
            None => 1,
        }
    }

    /// 두 자리가 같은 단인가(비탈은 두 단 다). 타격과 맞기가 이것을 본다.
    pub fn same(&self, a: Vec2, b: Vec2) -> bool {
        self.mask(a) & self.mask(b) != 0
    }

    /// `p`가 턱 칸이고 `dir`(움직이려는 쪽)이 그 턱의 뛰어내리는 쪽이면 그 길. 비스듬히 누르면 더 센 축을 본다.
    pub fn drop_toward(&self, p: Vec2, dir: Vec2) -> Option<Drop> {
        if dir == Vec2::ZERO {
            return None;
        }
        let at = Self::cell(p);
        let axis = if dir.x.abs() >= dir.y.abs() {
            vec2(dir.x.signum(), 0.0)
        } else {
            vec2(0.0, dir.y.signum())
        };
        self.drops
            .iter()
            .find(|d| d.from == at && d.dir == axis)
            .copied()
    }

    /// 턱 칸과 그 뛰어내리는 쪽들(그리기: 턱 끝의 밝은 테).
    pub fn drops(&self) -> &[Drop] {
        &self.drops
    }

    /// 비탈 칸 가운데들(그리기).
    pub fn slopes(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.mark
            .iter()
            .enumerate()
            .filter(|(_, m)| **m == Mark::Slope)
            .map(|(i, _)| cell_center(i % self.w, i / self.w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 위 단(단 1) 아래쪽에 옆면 한 줄, 가운데에 턱 둘, 오른쪽에 비탈 하나.
    const MAP: [&str; 6] = [
        "#########",
        "#.......#",
        "#.......#",
        "####.####",
        "#.......#",
        "#########",
    ];
    const LV: [&str; 6] = [
        "#########",
        "#---vv--#",
        "#-------#",
        "####/####",
        "#.......#",
        "#########",
    ];

    fn hs() -> Heights {
        let g = crate::map::parse(&MAP).grid;
        Heights::parse(&LV, &g)
    }

    #[test]
    fn ledges_take_the_high_side_and_slopes_the_low_side() {
        let h = hs();
        assert_eq!(h.level(cell_center(4, 1)), 1, "턱은 곁의 높은 단");
        assert_eq!(h.level(cell_center(4, 3)), 0, "비탈은 곁의 낮은 단");
        assert_eq!(h.mask(cell_center(4, 3)), 0b11, "비탈은 두 단에 속한다");
        assert!(h.same(cell_center(4, 3), cell_center(4, 4)));
        assert!(h.same(cell_center(4, 3), cell_center(4, 2)));
        assert!(
            !h.same(cell_center(2, 2), cell_center(2, 4)),
            "위 단과 아래 단은 서로 안 맞는다"
        );
    }

    #[test]
    fn a_ledge_drops_only_downward_over_the_face() {
        let h = hs();
        // 턱(5,1)은 아래로: 위 단 바닥(5,2)은 같은 단이라 막히지 않은 길이지만 내려가는 길은 아니다 — 아래로는 아래 단(5,4)이
        // 아니라 같은 단(5,2)을 먼저 만나니 길이 없다.
        assert!(h.drop_toward(cell_center(5, 1), vec2(0.0, 1.0)).is_none());
        // 위쪽 벽(5,0) 너머는 지도 밖이라 길이 없다.
        assert!(h.drop_toward(cell_center(5, 1), vec2(0.0, -1.0)).is_none());
    }

    #[test]
    fn a_rim_over_a_face_lands_on_the_lower_floor() {
        // 턱이 옆면 줄 바로 위에 있으면 옆면을 넘어 아래 단으로.
        let lv = [
            "#########",
            "#-------#",
            "#--vv---#",
            "####/####",
            "#.......#",
            "#########",
        ];
        let g = crate::map::parse(&MAP).grid;
        let h = Heights::parse(&lv, &g);
        let d = h
            .drop_toward(cell_center(3, 2) + vec2(3.0, 2.0), vec2(0.2, 0.9))
            .expect("아래로 뛰어내린다");
        assert_eq!(d.land, cell_center(3, 4));
        assert_eq!(d.fall, 1);
        assert!(
            h.drop_toward(cell_center(3, 4), vec2(0.0, -1.0)).is_none(),
            "아래에서 위로는 못 간다"
        );
    }

    #[test]
    fn rims_mark_the_blocked_edges_beside_the_ledges() {
        // 0350: 옆면 너머로 낮은 바닥을 내려다보는 칸 중 턱이 아닌 곳만 — 비탈 입구 위와 턱 칸은 빠진다.
        let lv = [
            "#########",
            "#-------#",
            "#--vv---#",
            "####/####",
            "#.......#",
            "#########",
        ];
        let g = crate::map::parse(&MAP).grid;
        let h = Heights::parse(&lv, &g);
        let mut at: Vec<_> = h.rims().iter().map(|r| r.at.0).collect();
        at.sort();
        assert_eq!(
            at,
            vec![1, 2, 5, 6, 7],
            "턱(3·4)과 비탈 위(4)는 막힌 끝이 아니다"
        );
        assert!(h
            .rims()
            .iter()
            .all(|r| r.dir == vec2(0.0, 1.0) && r.at.1 == 2));
        assert!(
            h.rims()
                .iter()
                .all(|r| h.drops().iter().all(|d| d.from != r.at || d.dir != r.dir)),
            "같은 칸·같은 쪽이 턱이면서 막힌 끝일 수는 없다"
        );
        // 아래 단에서는 막힌 끝이 없다(내려다볼 더 낮은 곳이 없다).
        assert!(h
            .rims()
            .iter()
            .all(|r| h.level(cell_center(r.at.0 as usize, r.at.1 as usize)) == 1));
    }
}
