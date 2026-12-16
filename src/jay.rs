//! 어치 토리의 싸움터(2장 잊힌 정원의 주인, 0423 — `regions.md` "주인 — 어치 토리"): 참나무 밑의 묻을 자리와 그 위에 놓이는 것.
//!
//! 순수 규칙만 — 묻을 자리 `*`(정원 지도에서만 읽는다)마다 묻힌 도토리·덩굴 벽·싹, 그리고 떨어지는 도토리 원판.
//! 어치의 손(활강·떨구기·일으키기·걷기·내려앉기)은 `enemy/boss.rs jay_next`, 월드에 얹는 것은 `world/jay.rs`.
//!
//! - 도토리 떨구기: 원판 `JAY_ACORNS`개가 `JAY_ACORN_GAP`마다 하나씩 그때의 플레이어 자리를 겨누고 `JAY_ACORN_FALL` 뒤 떨어진다
//!   (원판 + X — 피한다). 떨어진 도토리는 `JAY_ACORN_STICK` 안의 묻을 자리에 박힌다.
//! - 덩굴 일으키기: 볕 든 묻을 자리마다 덩굴 벽이 선다(`JAY_WALL_RISE`). 볕에서는 `JAY_WALL_HOLD` 서 있다 눕고, 그늘이 지면
//!   곧 눕는다 — 그늘이 눕힌 벽은 어치가 내려앉아 들여다볼 자리(`Tick::looked`).
//! - 반 아래: 도토리가 묻힌 자리마다 싹이 튼다(`JAY_SPROUT_TIME`) — 싹은 막는다(싸움터가 좁아진다), 어치는 그 싹 곁에만 내려앉는다.

use crate::map::cell_center;
use crate::tuning as t;
use macroquad::prelude::*;

/// 정원 지도의 어치 묻을 자리(0423 — 정원에서만 읽는다).
pub const SPOT_MARK: char = '*';

/// 묻을 자리 하나.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub cell: (i32, i32),
    pub at: Vec2,
    /// 도토리가 묻혀 있다.
    pub acorn: bool,
    /// 덩굴 벽이 일어서 있어야 하나(일어서는 중·서 있음).
    pub up: bool,
    /// 덩굴 벽의 키(0 누움 .. 1 다 섬).
    pub wall: f32,
    /// 일어선 뒤 흐른 시간(볕에서 `JAY_WALL_HOLD`가 되면 눕는다).
    pub held: f32,
    /// 싹의 자람(0 없음 .. 1 다 자람) — 반 아래에서 도토리가 묻힌 자리만.
    pub sprout: f32,
}

impl Spot {
    fn new(x: usize, y: usize) -> Self {
        Self {
            cell: (x as i32, y as i32),
            at: cell_center(x, y),
            acorn: false,
            up: false,
            wall: 0.0,
            held: 0.0,
            sprout: 0.0,
        }
    }

    /// 막는가: 반 넘게 선 덩굴 벽, 반 넘게 자란 싹.
    pub fn blocks(&self) -> bool {
        self.wall >= 0.5 || self.sprout >= 0.5
    }

    /// 싹이 텄나(반 아래의 내려앉을 자리).
    pub fn sprouted(&self) -> bool {
        self.sprout > 0.0
    }
}

/// 떨어지는 도토리 하나: 시간이 0보다 작으면 아직 차례가 안 왔다(그때 겨눈다).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acorn {
    pub pos: Vec2,
    pub time: f32,
}

impl Acorn {
    /// 떨어지는 중이면 진행(0..1). 차례 전·떨어진 뒤엔 None.
    pub fn falling(&self) -> Option<f32> {
        (self.time >= 0.0 && self.time < t::JAY_ACORN_FALL).then(|| self.time / t::JAY_ACORN_FALL)
    }
}

/// 한 틱에 일어난 일.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Tick {
    /// 땅에 떨어진 도토리(맞기는 월드의 `hit_player`).
    pub thuds: Vec<Vec2>,
    /// 그늘이 눕힌 덩굴 벽의 자리 — 어치가 내려앉아 들여다본다.
    pub looked: Option<Vec2>,
    /// 막는 칸이 바뀌었다(월드가 벽을 다시 짓는다).
    pub walls: bool,
}

/// 어치의 싸움터.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Grove {
    pub spots: Vec<Spot>,
    pub acorns: Vec<Acorn>,
    /// 이번 틱에 땅에 떨어진 도토리(월드가 `tick`의 결과로 적는다 — 맞기는 `hit_player`).
    pub thuds: Vec<Vec2>,
    /// 반 아래의 싹을 틔웠다(한 번).
    pub sprouted: bool,
    /// 싸움이 끝났다(어치가 물러났다 — 떨어지는 것·벽은 걷혔다).
    pub calm: bool,
    /// 물러난 어치가 참나무 가지에 가 앉아 `Fact::KeeperCalm`을 냈다(G-4는 그 뒤에 — 빈 가지를 비추지 않게, QA).
    pub told: bool,
}

impl Grove {
    /// 땅 층의 묻을 자리 `*`. 없으면 None.
    pub fn parse(rows: &[&str]) -> Option<Self> {
        let spots: Vec<Spot> = rows
            .iter()
            .enumerate()
            .flat_map(|(y, r)| {
                r.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == SPOT_MARK)
                    .map(move |(x, _)| Spot::new(x, y))
            })
            .collect();
        (!spots.is_empty()).then(|| Grove {
            spots,
            ..Default::default()
        })
    }

    /// 싸움을 처음으로(플레이어가 떠났다): 떨어지는 것·벽·싹을 걷는다. 묻힌 도토리는 남긴다.
    pub fn reset(&mut self) {
        self.acorns.clear();
        self.thuds.clear();
        self.sprouted = false;
        for s in &mut self.spots {
            s.up = false;
            s.wall = 0.0;
            s.held = 0.0;
            s.sprout = 0.0;
        }
    }

    /// 도토리 떨구기를 시작한다: 원판 `JAY_ACORNS`개, `JAY_ACORN_GAP`마다 하나(겨누는 것은 차례가 올 때 — `tick`).
    pub fn volley(&mut self) {
        for i in 0..t::JAY_ACORNS {
            self.acorns.push(Acorn {
                pos: Vec2::ZERO,
                // 첫 원판도 다음 틱에 겨눈다(0을 넘는 순간 그때의 플레이어 자리).
                time: -(i as f32) * t::JAY_ACORN_GAP - 1e-4,
            });
        }
    }

    /// 덩굴 일으키기: 볕 든(`shaded`가 아닌) 묻을 자리마다 벽이 일어선다(싹 튼 자리는 빼고). 일어선 수.
    pub fn raise(&mut self, shaded: impl Fn((i32, i32)) -> bool) -> usize {
        let mut n = 0;
        for s in self
            .spots
            .iter_mut()
            .filter(|s| !s.sprouted() && !shaded(s.cell))
        {
            s.up = true;
            s.held = 0.0;
            n += 1;
        }
        n
    }

    /// 어치가 묻었다: `at`에서 가장 가까운 묻을 자리(`JAY_ACORN_STICK` 안)에 도토리.
    pub fn cache(&mut self, at: Vec2) {
        if let Some(s) = self.nearest_mut(at, t::JAY_ACORN_STICK) {
            s.acorn = true;
        }
    }

    fn nearest_mut(&mut self, at: Vec2, reach: f32) -> Option<&mut Spot> {
        self.spots
            .iter_mut()
            .filter(|s| s.at.distance(at) <= reach)
            .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
    }

    /// 반 아래(0423): 도토리가 묻힌 자리마다 싹이 트기 시작한다(한 번). 묻힌 것이 하나도 없으면 어치에게서 가장 가까운 자리에 하나.
    pub fn sprout(&mut self, jay: Vec2) {
        if self.sprouted {
            return;
        }
        self.sprouted = true;
        if !self.spots.iter().any(|s| s.acorn) {
            if let Some(s) = self.nearest_mut(jay, f32::MAX) {
                s.acorn = true;
            }
        }
        for s in self.spots.iter_mut().filter(|s| s.acorn) {
            s.up = false;
            s.sprout = s.sprout.max(0.01);
        }
    }

    /// 어치가 내려앉을 자리: 반 아래면 싹 곁(싹 칸 바로 아래 — 싹은 막으니), 아니면 `from`에서 가장 가까운 벽 없는 자리.
    pub fn landing(&self, from: Vec2) -> Option<Vec2> {
        let near = |a: &&Spot, b: &&Spot| a.at.distance(from).total_cmp(&b.at.distance(from));
        if self.sprouted {
            if let Some(s) = self.spots.iter().filter(|s| s.sprouted()).min_by(near) {
                return Some(s.at + vec2(0.0, 12.0));
            }
        }
        self.spots
            .iter()
            .filter(|s| !s.up && s.wall <= 0.0)
            .min_by(near)
            .or_else(|| self.spots.iter().min_by(near))
            .map(|s| s.at)
    }

    /// 지금 막는 칸(칸 가운데).
    pub fn blocking(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.spots.iter().filter(|s| s.blocks()).map(|s| s.at)
    }

    /// 한 틱: 도토리를 겨누고 떨어뜨리고(박히는 것까지), 벽을 세우고 눕히고, 싹을 키운다.
    pub fn tick(&mut self, dt: f32, player: Vec2, shaded: impl Fn((i32, i32)) -> bool) -> Tick {
        let mut out = Tick::default();
        let before: Vec<bool> = self.spots.iter().map(|s| s.blocks()).collect();
        for a in &mut self.acorns {
            let was = a.time;
            a.time += dt;
            if was < 0.0 && a.time >= 0.0 {
                a.pos = player;
            }
            if was < t::JAY_ACORN_FALL && a.time >= t::JAY_ACORN_FALL {
                out.thuds.push(a.pos);
            }
        }
        self.acorns.retain(|a| a.time < t::JAY_ACORN_FALL);
        for &p in &out.thuds {
            if let Some(s) = self.nearest_mut(p, t::JAY_ACORN_STICK) {
                if !s.sprouted() {
                    s.acorn = true;
                }
            }
        }
        for s in &mut self.spots {
            if s.up {
                s.held += dt;
                if shaded(s.cell) && s.wall > 0.0 {
                    s.up = false;
                    out.looked.get_or_insert(s.at);
                } else if s.held >= t::JAY_WALL_HOLD {
                    s.up = false;
                }
            }
            s.wall = if s.up {
                (s.wall + dt / t::JAY_WALL_RISE).min(1.0)
            } else {
                (s.wall - dt / t::JAY_WALL_LAY).max(0.0)
            };
            if s.sprout > 0.0 {
                s.sprout = (s.sprout + dt / t::JAY_SPROUT_TIME).min(1.0);
            }
        }
        out.walls = self.spots.iter().zip(before).any(|(s, b)| s.blocks() != b);
        out
    }

    /// 싸움이 끝났다: 떨어지는 것과 벽을 걷는다(싹·묻힌 도토리는 남는다 — 정원에 남는 어린 참나무).
    pub fn settle(&mut self) {
        self.calm = true;
        self.acorns.clear();
        self.thuds.clear();
        for s in &mut self.spots {
            s.up = false;
        }
    }
}

/// 물러나 가지에 앉은 토리가 지금 손님을 흘끗 보나(0424): 곁에 있으면 `TORI_GLANCE_EVERY`마다 `TORI_GLANCE_HOLD` 동안.
pub fn glances(time: f32, near: bool) -> bool {
    near && time.rem_euclid(t::TORI_GLANCE_EVERY) < t::TORI_GLANCE_HOLD
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 흘끗은 곁에 있을 때만, 가끔 — 대부분은 줄을 센다.
    #[test]
    fn tori_glances_only_now_and_then_and_only_when_near() {
        assert!(!glances(0.1, false));
        assert!(glances(0.1, true));
        let looked = (0..900).filter(|k| glances(*k as f32 / 60.0, true)).count();
        assert!(looked > 0 && looked < 900 / 3, "{looked}");
    }

    const ROWS: [&str; 5] = ["#######", "#*...*#", "#.....#", "#*....#", "#######"];

    fn run(
        g: &mut Grove,
        secs: f32,
        player: Vec2,
        shaded: impl Fn((i32, i32)) -> bool + Copy,
    ) -> Tick {
        let mut all = Tick::default();
        let mut k = 0.0;
        while k < secs {
            let tk = g.tick(t::TICK_DT, player, shaded);
            all.thuds.extend(tk.thuds);
            all.looked = all.looked.or(tk.looked);
            all.walls |= tk.walls;
            k += t::TICK_DT;
        }
        all
    }

    #[test]
    fn acorns_fall_in_turn_where_you_stood_and_stick_in_a_spot() {
        let mut g = Grove::parse(&ROWS).unwrap();
        assert_eq!(g.spots.len(), 3);
        g.volley();
        let here = g.spots[0].at + vec2(6.0, 0.0);
        // 첫 원판이 떨어질 때까지: 하나만.
        let tk = run(&mut g, t::JAY_ACORN_FALL + t::TICK_DT, here, |_| false);
        assert_eq!(tk.thuds.len(), 1, "차례로 하나씩");
        assert_eq!(tk.thuds[0], here, "그때 선 자리");
        assert!(g.spots[0].acorn, "곁의 묻을 자리에 박혔다");
        let tk = run(
            &mut g,
            t::JAY_ACORN_GAP * t::JAY_ACORNS as f32,
            here,
            |_| false,
        );
        assert_eq!(tk.thuds.len(), t::JAY_ACORNS - 1, "남은 넷");
        assert!(g.acorns.is_empty());
    }

    #[test]
    fn walls_rise_in_the_sun_and_lie_down_in_the_shade() {
        let mut g = Grove::parse(&ROWS).unwrap();
        let shade_one = |c: (i32, i32)| c == (5, 1);
        assert_eq!(g.raise(shade_one), 2, "그늘 자리는 안 선다");
        let tk = run(&mut g, t::JAY_WALL_RISE + 0.1, Vec2::ZERO, shade_one);
        assert!(tk.walls);
        assert_eq!(g.blocking().count(), 2);
        assert!(tk.looked.is_none());
        // 첫 자리에 그늘이 지면 눕고, 어치가 들여다볼 자리가 된다.
        let shade_first = |c: (i32, i32)| c == (1, 1) || c == (5, 1);
        let tk = run(&mut g, t::JAY_WALL_LAY + 0.1, Vec2::ZERO, shade_first);
        assert_eq!(tk.looked, Some(g.spots[0].at));
        assert_eq!(g.blocking().count(), 1);
        // 볕의 벽은 오래 서 있다 눕는다.
        run(
            &mut g,
            t::JAY_WALL_HOLD + t::JAY_WALL_LAY,
            Vec2::ZERO,
            shade_first,
        );
        assert_eq!(g.blocking().count(), 0);
    }

    #[test]
    fn at_half_buried_acorns_sprout_and_become_the_only_landings() {
        let mut g = Grove::parse(&ROWS).unwrap();
        let far = g.spots[1].at;
        assert_eq!(g.landing(far), Some(far), "반 위는 가장 가까운 자리");
        g.cache(g.spots[2].at);
        g.sprout(Vec2::ZERO);
        run(&mut g, t::JAY_SPROUT_TIME + 0.1, Vec2::ZERO, |_| false);
        assert_eq!(g.blocking().count(), 1, "싹은 막는다");
        assert_eq!(
            g.landing(far),
            Some(g.spots[2].at + vec2(0.0, 12.0)),
            "싹 곁에만"
        );
        // 싹 튼 자리엔 벽이 서지 않는다.
        assert_eq!(g.raise(|_| false), 2);
    }
}
