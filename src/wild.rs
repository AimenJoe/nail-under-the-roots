//! 2장의 들판(`docs/chapter-2.md` 6장 "지역 지도" · `docs/chapter-2/plan.md`): 지역 표 `REGIONS` 한 줄 = 손으로 짠 지도 한 장
//! (땅 층 + 같은 크기의 높이 층 `heights.rs`). 땅 층의 기호는 `map.rs`의 것에 더해
//! `w` 큰 풀 · `@` 맴도는 바람 · `1`~`9` 개발 줄이 시작하는 자리. 규칙의 정본은 `docs/chapter-2/systems.md` S3·S4·S5.
//!
//! 여기에는 지도와 순수한 규칙만 둔다(큰 풀이 눕는 시간, 바람의 박자, 포포가 밟는 자취).
//! 월드에 얹는 쪽은 `world/wild.rs`, 그림은 `render/wild.rs`.

use std::collections::VecDeque;

use macroquad::prelude::*;

use crate::biome::Biome;
use crate::map::{cell_center, TILE};
use crate::tuning as t;

/// 지역 하나: 땅 층·높이 층·지대.
pub struct Region {
    pub rows: &'static [&'static str],
    pub levels: &'static [&'static str],
    pub biome: Biome,
}

/// 햇볕 언덕 어귀(`REGIONS`의 번호). 2장에서 가장 먼저 만드는 지도 — 개발 "2장 들어가기"가 여기서 시작한다.
pub const HILL: usize = 0;

pub const REGIONS: [Region; 1] = [Region {
    rows: &HILL_ROWS,
    levels: &HILL_LEVELS,
    biome: Biome::Meadow,
}];

// 햇볕 언덕 어귀 48×28칸(`docs/chapter-2/maps.md` "햇볕 언덕"의 왼쪽 절반을 한 칸 = 한 글자로 줄인 첫 조각).
// 왼쪽 어귀(P) → 키 큰 풀밭(w) → 맴도는 바람 고리(@, 안쪽 잔잔한 자리) / 위로는 꽃 둔덕(단 1 — 비탈로 오르고 턱에서 풀밭으로
// 뛰어내린다)과 둥지 어귀 자리(단 1). 들쥐(c)는 풍뎅이·개미 그림이 올 때까지의 대역이다.
#[rustfmt::skip]
const HILL_ROWS: [&str; 28] = [
    "################################################",
    "################################################",
    "############...............#########..........##",
    "############....c..........#########......c...##",
    "############...............#########..........##",
    "############......R........#########..........##",
    "############...............#########..........##",
    "##############.#######################.#########",
    "###..........................................###",
    "##............................................##",
    "#..............wwwww.......R...@@@@@@@.........#",
    "#.....R.....wwwwwwwwwww......@@@@@@@@@@@.....T.#",
    "#..........wwwwwwwwwwwww....@@@@@@@@@@@@@......#",
    "#.........wwwwcwwwwwwwwww...@@@@@...@@@@@......#",
    "#........1wwwwwwwwwwwwwwww.@@@@@.....@@@@@.....#",
    "#..P......wwwwwwwwwwwwwwww.@@@@.......@@@@.....#",
    "#.........wwwwwwwwwwcwwwww2@@@@@.....@@@@@.....#",
    "#..........wwwwwwwwwwwwww...@@@@@...@@@@@......#",
    "#...........wwwwwwwwwwww....@@@@@@@@@@@@@......#",
    "#.............wwwwwwww.......@@@@@@@@@@@.......#",
    "#.......R......................@@@@@@@.........#",
    "#..............................................#",
    "#...T....................T...c..............R..#",
    "##............................................##",
    "###..........................................###",
    "#####......................................#####",
    "################################################",
    "################################################",
];

#[rustfmt::skip]
const HILL_LEVELS: [&str; 28] = [
    "################################################",
    "################################################",
    "############---------------#########----------##",
    "############---------------#########----------##",
    "############---------------#########----------##",
    "############---------------#########----------##",
    "############-------vvvvvv--#########-----vvvv-##",
    "##############/#######################/#########",
    "###..........................................###",
    "##............................................##",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "#..............................................#",
    "##............................................##",
    "###..........................................###",
    "#####......................................#####",
    "################################################",
    "################################################",
];

fn cell_of(p: Vec2) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
}

/// 큰 풀(S5): 칸 종류. 안에서는 몸 아래쪽이 가려지고, 적이 깨는 거리가 절반이고, 걷기가 느리다.
/// 치면 그 칸과 이웃 칸의 풀이 `GRASS_FLAT_TIME` 동안 눕는다(누운 풀은 가리지 않는다 — 규칙은 그대로).
#[derive(Debug, Clone)]
pub struct Grass {
    w: usize,
    h: usize,
    tall: Vec<bool>,
    /// 칸마다 누워 있을 남은 시간.
    flat: Vec<f32>,
}

impl Grass {
    /// 땅 층의 `w` 칸. 하나도 없으면 None.
    pub fn parse(rows: &[&str]) -> Option<Self> {
        let h = rows.len();
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let mut tall = vec![false; w * h];
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                tall[y * w + x] = ch == 'w';
            }
        }
        tall.contains(&true).then(|| Self {
            w,
            h,
            flat: vec![0.0; w * h],
            tall,
        })
    }

    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h)
            .then(|| y as usize * self.w + x as usize)
    }

    /// 이 칸이 큰 풀인가.
    pub fn cell(&self, x: i32, y: i32) -> bool {
        self.idx(x, y).is_some_and(|i| self.tall[i])
    }

    /// 이 자리가 큰 풀 안인가(누워 있어도 — 느려지고 숨는 규칙은 풀밭이면 듣는다).
    pub fn at(&self, p: Vec2) -> bool {
        let (x, y) = cell_of(p);
        self.cell(x, y)
    }

    /// 이 칸의 풀이 얼마나 누웠나(0 = 서 있다 .. 1 = 다 누웠다). 일어설 때는 마지막 0.4초에 걸쳐.
    pub fn lying(&self, x: i32, y: i32) -> f32 {
        self.idx(x, y)
            .map_or(0.0, |i| (self.flat[i] / 0.4).clamp(0.0, 1.0))
    }

    /// `p`가 든 칸과 이웃 여덟 칸의 풀을 눕힌다. 하나라도 눕혔으면 true.
    pub fn flatten(&mut self, p: Vec2) -> bool {
        let (cx, cy) = cell_of(p);
        let mut any = false;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                if let Some(i) = self.idx(x, y).filter(|&i| self.tall[i]) {
                    self.flat[i] = t::GRASS_FLAT_TIME;
                    any = true;
                }
            }
        }
        any
    }

    pub fn tick(&mut self, dt: f32) {
        for f in &mut self.flat {
            *f = (*f - dt).max(0.0);
        }
    }
}

/// 맴도는 바람(S5): 강풍 띠가 고리로 놓인다. 칸마다 미는 쪽 — 고리를 따라 돌며 바깥으로 밀어낸다(안으로 들어가려면 거스른다).
#[derive(Debug, Clone)]
pub struct Wind {
    w: usize,
    h: usize,
    /// 칸마다 미는 쪽(단위 벡터). 바람이 없는 칸은 0.
    dir: Vec<Vec2>,
}

impl Wind {
    /// 땅 층의 `@` 칸. 이어진 덩어리마다 한 고리: 덩어리 한가운데를 축으로 시계 방향 + 바깥쪽.
    pub fn parse(rows: &[&str]) -> Option<Self> {
        let h = rows.len();
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        let mut mark = vec![false; w * h];
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                mark[y * w + x] = ch == '@';
            }
        }
        if !mark.contains(&true) {
            return None;
        }
        let mut dir = vec![Vec2::ZERO; w * h];
        let mut seen = vec![false; w * h];
        for start in 0..w * h {
            if !mark[start] || seen[start] {
                continue;
            }
            // 이어진 덩어리(네 쪽)를 모은다.
            let mut cells = vec![start];
            seen[start] = true;
            let mut k = 0;
            while k < cells.len() {
                let (x, y) = ((cells[k] % w) as i32, (cells[k] / w) as i32);
                k += 1;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                        continue;
                    }
                    let n = ny as usize * w + nx as usize;
                    if mark[n] && !seen[n] {
                        seen[n] = true;
                        cells.push(n);
                    }
                }
            }
            let mid = cells
                .iter()
                .map(|&i| cell_center(i % w, i / w))
                .fold(Vec2::ZERO, |a, b| a + b)
                / cells.len() as f32;
            for &i in &cells {
                let out = (cell_center(i % w, i / w) - mid).normalize_or_zero();
                let around = vec2(-out.y, out.x);
                dir[i] = (around * t::WIND_SWIRL + out * (1.0 - t::WIND_SWIRL)).normalize_or_zero();
            }
        }
        Some(Self { w, h, dir })
    }

    /// 이 자리를 미는 쪽(바람 칸이 아니면 None).
    pub fn at(&self, p: Vec2) -> Option<Vec2> {
        let (x, y) = cell_of(p);
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return None;
        }
        Some(self.dir[y as usize * self.w + x as usize]).filter(|d| *d != Vec2::ZERO)
    }

    /// 바람 칸들(칸 자리, 미는 쪽) — 꽃가루를 그릴 때.
    pub fn cells(&self) -> impl Iterator<Item = ((i32, i32), Vec2)> + '_ {
        self.dir
            .iter()
            .enumerate()
            .filter(|(_, d)| **d != Vec2::ZERO)
            .map(|(i, d)| (((i % self.w) as i32, (i / self.w) as i32), *d))
    }
}

/// 맴도는 바람의 세기(0 = 잦아듦 .. 1 = 다 분다). `WIND_PERIOD`마다 끝의 `WIND_LULL` 동안 잦아든다 — 그 틈에 건넌다.
/// 오르내림은 `WIND_RAMP`에 걸쳐.
pub fn gust(time: f32) -> f32 {
    let ph = time.rem_euclid(t::WIND_PERIOD);
    let blow = t::WIND_PERIOD - t::WIND_LULL;
    if ph < blow {
        (ph / t::WIND_RAMP).min(1.0)
    } else {
        (1.0 - (ph - blow) / t::WIND_RAMP).max(0.0)
    }
}

/// 꽃가루가 얼마나 가라앉았나(0 = 바람에 실려 흐른다 .. 1 = 내려앉았다). 잦아들기 `WIND_WARN` 전부터 가라앉기 시작해
/// 잦아든 동안 내려앉아 있다 — 입자만 보고 틈을 미리 읽는다.
pub fn settle(time: f32) -> f32 {
    let ph = time.rem_euclid(t::WIND_PERIOD);
    let blow = t::WIND_PERIOD - t::WIND_LULL;
    if ph < blow - t::WIND_WARN {
        // 다시 불기 시작하면 금세 떠오른다.
        (1.0 - ph / t::WIND_RAMP).max(0.0)
    } else if ph < blow {
        (ph - (blow - t::WIND_WARN)) / t::WIND_WARN
    } else {
        1.0
    }
}

/// 따라오는 포포(S3)가 밟는 자취: 플레이어가 지나온 자리를 그대로 밟는다(길 찾기 없음 — 벽에 끼지 않는다).
#[derive(Debug, Clone, Default)]
pub struct Trail {
    crumbs: VecDeque<Vec2>,
    /// 싸움이 나서 웅크리고 있다.
    pub hiding: bool,
}

impl Trail {
    /// 플레이어가 선 자리를 남긴다(`TAIL_CRUMB`보다 멀어졌을 때만).
    pub fn leave(&mut self, p: Vec2) {
        if self
            .crumbs
            .back()
            .is_none_or(|b| b.distance(p) >= t::TAIL_CRUMB)
        {
            self.crumbs.push_back(p);
        }
    }

    /// `from`에서 자취를 따라 플레이어까지 남은 길이.
    fn left(&self, from: Vec2) -> f32 {
        let mut at = from;
        let mut len = 0.0;
        for c in &self.crumbs {
            len += at.distance(*c);
            at = *c;
        }
        len
    }

    /// 포포의 한 틱: `from`에서 자취를 따라 `step`만큼 — 플레이어와의 길이가 `TAIL_GAP` 아래면 멈춘다.
    /// 곧은 거리로 `TAIL_FAR` 넘게 벌어졌으면 자취의 `TAIL_GAP` 뒤 자리로 한 번에 따라붙는다(화면 밖에서).
    pub fn follow(&mut self, from: Vec2, player: Vec2, step: f32) -> Vec2 {
        if from.distance(player) > t::TAIL_FAR {
            while self.crumbs.len() > 1 && self.left(self.crumbs[0]) > t::TAIL_GAP {
                self.crumbs.pop_front();
            }
            return self.crumbs.pop_front().unwrap_or(from);
        }
        let mut at = from;
        let mut budget = step.min((self.left(from) - t::TAIL_GAP).max(0.0));
        while budget > 0.0 {
            let Some(&c) = self.crumbs.front() else { break };
            let d = at.distance(c);
            if d <= budget {
                at = c;
                budget -= d;
                self.crumbs.pop_front();
            } else {
                at += (c - at) / d * budget;
                budget = 0.0;
            }
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heights::Heights;

    /// 지역 지도마다: 두 층의 크기가 같고, 시작 자리가 바닥이고, 턱은 모두 낮은 단으로 내려서고, 큰 풀·바람 칸은 바닥이다.
    #[test]
    fn regions_are_well_formed() {
        for (k, r) in REGIONS.iter().enumerate() {
            assert_eq!(r.rows.len(), r.levels.len(), "지역 {k}: 줄 수");
            for (a, b) in r.rows.iter().zip(r.levels) {
                assert_eq!(a.chars().count(), b.chars().count(), "지역 {k}: 줄 길이");
            }
            let p = crate::map::parse(r.rows);
            let (sx, sy) = cell_of(p.start);
            assert_eq!(
                p.grid.get_i(sx, sy),
                crate::map::Cell::Floor,
                "지역 {k}: 시작"
            );
            let h = Heights::parse(r.levels, &p.grid);
            let ledges = r
                .levels
                .iter()
                .map(|l| l.matches('v').count())
                .sum::<usize>();
            assert!(h.drops().len() >= ledges, "지역 {k}: 턱마다 내려서는 길");
            for (y, row) in r.rows.iter().enumerate() {
                for (x, ch) in row.chars().enumerate() {
                    if matches!(ch, 'w' | '@' | '1'..='9') {
                        assert_eq!(
                            p.grid.get(x, y),
                            crate::map::Cell::Floor,
                            "지역 {k}: ({x}, {y}) {ch}"
                        );
                        assert_eq!(h.level(cell_center(x, y)), 0, "풀·바람은 들판에");
                    }
                }
            }
        }
    }

    #[test]
    fn grass_lies_down_where_struck_and_stands_again() {
        let mut g = Grass::parse(&["....", ".ww.", ".ww.", "...."]).unwrap();
        assert!(g.at(cell_center(1, 1)) && !g.at(cell_center(0, 0)));
        assert!(
            !g.flatten(cell_center(3, 3) + vec2(20.0, 20.0)),
            "풀이 없는 곳"
        );
        assert!(g.flatten(cell_center(1, 1)));
        assert_eq!(g.lying(2, 2), 1.0, "이웃 칸도");
        assert_eq!(g.lying(0, 0), 0.0, "풀이 아닌 칸은 그대로");
        assert!(g.at(cell_center(1, 1)), "누워도 풀밭이다");
        for _ in 0..(t::GRASS_FLAT_TIME / t::TICK_DT) as usize + 2 {
            g.tick(t::TICK_DT);
        }
        assert_eq!(g.lying(1, 1), 0.0, "다시 선다");
    }

    #[test]
    fn wind_ring_swirls_and_pushes_outward() {
        let w = Wind::parse(&[".....", ".@@@.", ".@.@.", ".@@@.", "....."]).unwrap();
        assert!(w.at(cell_center(2, 2)).is_none(), "고리 안은 잔잔하다");
        assert!(w.at(cell_center(0, 0)).is_none());
        let mid = cell_center(2, 2);
        for ((x, y), d) in w.cells() {
            let out = (cell_center(x as usize, y as usize) - mid).normalize();
            assert!((d.length() - 1.0).abs() < 1e-4);
            assert!(d.dot(out) > 0.0, "바깥으로 민다");
            assert!(d.perp_dot(out).abs() > 0.1, "고리를 따라 돈다");
        }
        assert_eq!(w.cells().count(), 8);
    }

    #[test]
    fn gust_lulls_at_the_end_of_each_period_and_pollen_warns_first() {
        let blow = t::WIND_PERIOD - t::WIND_LULL;
        assert_eq!(gust(blow * 0.5), 1.0);
        assert_eq!(gust(blow + t::WIND_LULL * 0.5), 0.0, "잦아든 틈");
        assert_eq!(gust(t::WIND_PERIOD + blow * 0.5), 1.0, "되풀이");
        // 꽃가루는 잦아들기 전에 먼저 가라앉는다.
        assert_eq!(settle(blow * 0.5), 0.0);
        let warn = settle(blow - t::WIND_WARN * 0.5);
        assert!(warn > 0.2 && warn < 0.8, "{warn}");
        assert_eq!(
            gust(blow - t::WIND_WARN * 0.5),
            1.0,
            "그때 바람은 아직 분다"
        );
        assert_eq!(settle(blow + 0.5), 1.0);
    }

    #[test]
    fn popo_steps_where_the_player_stepped_and_keeps_a_gap() {
        let mut tr = Trail::default();
        // 플레이어가 ㄱ자로 걷는다: 오른쪽 80, 아래 80.
        let mut p = vec2(0.0, 0.0);
        let mut popo = p;
        let mut seen_corner = false;
        for i in 0..160 {
            p += if i < 80 {
                vec2(1.0, 0.0)
            } else {
                vec2(0.0, 1.0)
            };
            tr.leave(p);
            popo = tr.follow(popo, p, 2.0);
            // 모서리를 질러가지 않는다: 가로 줄(y = 0) 아니면 세로 줄(x = 80) 곁에만 있다(자취 점 간격만큼은 둥글다).
            assert!(
                popo.y.abs() <= t::TAIL_CRUMB || (popo.x - 80.0).abs() <= t::TAIL_CRUMB,
                "{popo:?}"
            );
            seen_corner |= popo.distance(vec2(80.0, 0.0)) <= t::TAIL_CRUMB;
        }
        assert!(seen_corner, "모서리를 밟고 지나간다");
        let gap = tr.left(popo);
        assert!(
            (gap - t::TAIL_GAP).abs() <= t::TAIL_CRUMB + 2.0,
            "뒤따르는 거리 {gap}"
        );
        // 멈춰 서면 더 다가오지 않는다.
        let stay = tr.follow(popo, p, 2.0);
        assert!(stay.distance(popo) < 2.01 && tr.left(stay) >= t::TAIL_GAP - 0.01);
        // 한 번에 멀어지면(뛰어내리기·달리기) 따라붙는다.
        let far = p + vec2(0.0, 300.0);
        tr.leave(far);
        let caught = tr.follow(stay, far, 2.0);
        assert!(caught.distance(far) <= t::TAIL_FAR, "{caught:?}");
    }
}
