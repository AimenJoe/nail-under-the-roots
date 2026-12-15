//! 볕과 자람(2장 잊힌 정원 — `docs/chapter-2/systems.md` S5 "볕과 자람", 0415): 가림막을 치면 접히고 펴진다. 펴진 가림막은
//! 오른쪽 아래(해가 왼쪽 위)에 그늘을 드리운다. 볕이 드는 덩굴씨는 `VINE_GROW`에 걸쳐 자라 틈을 메우는 **길**(`PATH_MARK` — 다 자라기
//! 전엔 도랑이라 막는다)이 되거나 **벽**(`WALL_MARK`)이 된다. 그늘이 되면 `VINE_WITHER`에 걸쳐 시든다.
//! 길은 다 자란 때부터 다 시든 때까지 밟히고, 벽은 다 자란 때부터 다 시든 때까지 막는다(끝에서만 넘어간다 — 그늘이 져도 다 시들기 전엔 건넌다).
//!
//! 지도 글자는 정원 지도에서만 이 뜻이다(`wild::GARDEN` — 다른 지도에는 없는 글자). 가림막은 처음에 펴져 있고, 걷힌 채 시작하는 것은
//! 지역마다 표(`ROLLED`)로. 순수 규칙 — 월드는 `world/vines.rs`가 얹고, 그림은 `render/vines.rs`.

use macroquad::prelude::*;

use crate::map::cell_center;
use crate::tuning as t;

/// 덩굴 길이 될 덩굴씨(도랑 칸).
pub const PATH_MARK: char = '"';
/// 덩굴 벽이 될 덩굴씨.
pub const WALL_MARK: char = '/';
/// 가림막(두 기둥과 갈대 발).
pub const SCREEN_MARK: char = '\\';

/// 걷힌 채 시작하는 가림막(지역 번호, 칸).
pub const ROLLED: [(usize, (usize, usize)); 2] = [
    (crate::wild::GARDEN, (57, 3)),
    (crate::wild::GARDEN, (73, 24)),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub cell: (i32, i32),
    pub at: Vec2,
    /// 발이 펴져 그늘을 드리우는가.
    pub hung: bool,
    /// 마지막으로 접거나 편 뒤 지난 초(그림 — `SCREEN_TURN` 동안 몸짓).
    pub since: f32,
    /// 마지막으로 친 스윙 번호(한 스윙은 한 번만).
    pub last: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vine {
    pub cell: (i32, i32),
    pub at: Vec2,
    /// 벽이 되는 덩굴씨인가(아니면 도랑을 메우는 길).
    pub wall: bool,
    /// 자람(0 덩굴씨 .. 1 다 자람).
    pub grow: f32,
    /// 서 있는가: 다 자란 때 서고, 다 시든 때 눕는다.
    pub up: bool,
}

impl Vine {
    /// 막는가: 길은 서기 전, 벽은 선 동안.
    pub fn blocks(&self) -> bool {
        self.up == self.wall
    }
}

impl Screen {
    /// 이 가림막이 `cell`에 그늘을 드리우나(펴졌을 때만).
    pub fn shades(&self, cell: (i32, i32)) -> bool {
        let (x0, x1, y0, y1) = t::SCREEN_SHADE;
        let (dx, dy) = (cell.0 - self.cell.0, cell.1 - self.cell.1);
        self.hung && (x0..=x1).contains(&dx) && (y0..=y1).contains(&dy)
    }
}

/// 이번 틱에 일어난 일(`Vines::vines` 번호).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct VineStep {
    /// 다 자라 섰다.
    pub rose: Vec<usize>,
    /// 다 시들어 누웠다.
    pub fell: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vines {
    pub screens: Vec<Screen>,
    pub vines: Vec<Vine>,
}

fn cells(rows: &[&str], mark: char) -> Vec<(i32, i32)> {
    rows.iter()
        .enumerate()
        .flat_map(|(y, r)| {
            r.chars()
                .enumerate()
                .filter(move |(_, c)| *c == mark)
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect()
}

fn center(c: (i32, i32)) -> Vec2 {
    cell_center(c.0 as usize, c.1 as usize)
}

impl Vines {
    /// 지역 지도에서. 가림막도 덩굴씨도 없으면 `None`. 덩굴은 처음 볕·그늘대로 다 자랐거나 다 시든 채 시작한다.
    pub fn parse(region: usize, rows: &[&str]) -> Option<Vines> {
        let screens: Vec<Screen> = cells(rows, SCREEN_MARK)
            .into_iter()
            .map(|cell| Screen {
                cell,
                at: center(cell),
                hung: !ROLLED
                    .iter()
                    .any(|&(r, (x, y))| r == region && (x as i32, y as i32) == cell),
                since: t::SCREEN_TURN,
                last: 0,
            })
            .collect();
        let mut vines: Vec<Vine> = [(PATH_MARK, false), (WALL_MARK, true)]
            .into_iter()
            .flat_map(|(m, wall)| {
                cells(rows, m).into_iter().map(move |cell| Vine {
                    cell,
                    at: center(cell),
                    wall,
                    grow: 0.0,
                    up: false,
                })
            })
            .collect();
        if screens.is_empty() && vines.is_empty() {
            return None;
        }
        let mut v = Vines {
            screens,
            vines: Vec::new(),
        };
        for vine in vines.iter_mut() {
            let sun = !v.shaded(vine.cell);
            vine.grow = f32::from(u8::from(sun));
            vine.up = sun;
        }
        v.vines = vines;
        Some(v)
    }

    /// 펴진 가림막 하나라도 그늘을 드리우는 칸인가.
    pub fn shaded(&self, cell: (i32, i32)) -> bool {
        self.screens.iter().any(|s| s.shades(cell))
    }

    /// 지금 막는 덩굴 칸(칸 가운데).
    pub fn blocking(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.vines.iter().filter(|v| v.blocks()).map(|v| v.at)
    }

    /// 볕이면 자라고 그늘이면 시든다.
    pub fn tick(&mut self, dt: f32) -> VineStep {
        let mut step = VineStep::default();
        for s in self.screens.iter_mut() {
            s.since += dt;
        }
        let shade: Vec<bool> = self.vines.iter().map(|v| self.shaded(v.cell)).collect();
        for (i, (v, shaded)) in self.vines.iter_mut().zip(shade).enumerate() {
            if shaded {
                v.grow = (v.grow - dt / t::VINE_WITHER).max(0.0);
                if v.up && v.grow <= 0.0 {
                    v.up = false;
                    step.fell.push(i);
                }
            } else {
                v.grow = (v.grow + dt / t::VINE_GROW).min(1.0);
                if !v.up && v.grow >= 1.0 {
                    v.up = true;
                    step.rose.push(i);
                }
            }
        }
        step
    }

    /// 타 하나가 가림막 `i`에 닿았다: 접거나 편다 — 한 스윙은 한 번. 바뀌었으면 true.
    pub fn hit(&mut self, i: usize, key: u32) -> bool {
        let Some(s) = self.screens.get_mut(i) else {
            return false;
        };
        if s.last == key || s.since < t::SCREEN_TURN {
            return false;
        }
        s.last = key;
        s.hung = !s.hung;
        s.since = 0.0;
        true
    }

    /// 가림막의 몸짓(0..1, 접거나 펴는 중) — 다 끝났으면 1.
    pub fn turning(s: &Screen) -> f32 {
        (s.since / t::SCREEN_TURN).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 가림막 `\` 아래(오른쪽 아래 2×3)의 도랑 `"` 둘과, 볕 든 덩굴 벽 `/` 하나.
    const ROWS: [&str; 6] = ["#####", "#\\..#", "#\"\"/#", "#\"\"..", "#....", "#####"];

    #[test]
    fn shade_falls_down_and_right_of_a_hung_screen() {
        let v = Vines::parse(usize::MAX, &ROWS).unwrap();
        assert_eq!(v.screens.len(), 1);
        assert!(v.screens[0].hung, "처음엔 펴져 있다");
        assert!(v.shaded((1, 2)) && v.shaded((3, 4)));
        assert!(!v.shaded((1, 1)), "가림막 칸 자신은 그늘이 아니다");
        assert!(!v.shaded((4, 2)), "오른쪽 셋째 칸부터는 볕");
        assert!(!v.shaded((0, 2)), "왼쪽은 볕");
    }

    #[test]
    fn vines_start_settled_and_grow_or_wither_over_four_seconds() {
        let mut v = Vines::parse(usize::MAX, &ROWS).unwrap();
        // 그늘의 도랑 넷 — 시든 채(막는다). 벽 `/`(3,2)는 그늘 안이라 누운 채(안 막는다).
        let paths: Vec<usize> = (0..v.vines.len()).filter(|&i| !v.vines[i].wall).collect();
        let wall = (0..v.vines.len()).find(|&i| v.vines[i].wall).unwrap();
        assert!(paths.iter().all(|&i| v.vines[i].blocks()));
        assert!(!v.vines[wall].blocks());
        // 가림막을 걷는다 → 볕. 4초가 다 차기 전엔 그대로.
        assert!(v.hit(0, 7));
        assert!(!v.screens[0].hung);
        let mut rose = Vec::new();
        for _ in 0..(t::VINE_GROW * 60.0) as usize - 2 {
            rose.extend(v.tick(1.0 / 60.0).rose);
        }
        assert!(rose.is_empty(), "다 자라기 전엔 서지 않는다");
        assert!(paths.iter().all(|&i| v.vines[i].blocks()));
        for _ in 0..4 {
            rose.extend(v.tick(1.0 / 60.0).rose);
        }
        assert_eq!(rose.len(), v.vines.len(), "다 같이 다 자랐다");
        assert!(paths.iter().all(|&i| !v.vines[i].blocks()), "길이 됐다");
        assert!(v.vines[wall].blocks(), "벽이 섰다");
    }

    #[test]
    fn a_withering_path_still_carries_until_it_is_gone() {
        let mut v = Vines::parse(usize::MAX, &ROWS).unwrap();
        v.hit(0, 1);
        for _ in 0..300 {
            v.tick(1.0 / 60.0);
        }
        let i = (0..v.vines.len()).find(|&i| !v.vines[i].wall).unwrap();
        assert!(!v.vines[i].blocks());
        // 다시 편다 — 그늘. 시드는 동안은 밟힌다.
        v.screens[0].since = t::SCREEN_TURN;
        assert!(v.hit(0, 2));
        let mut fell = Vec::new();
        for _ in 0..(t::VINE_WITHER * 60.0) as usize - 2 {
            fell.extend(v.tick(1.0 / 60.0).fell);
        }
        assert!(
            fell.is_empty() && !v.vines[i].blocks(),
            "시드는 동안 건넌다"
        );
        for _ in 0..4 {
            fell.extend(v.tick(1.0 / 60.0).fell);
        }
        assert!(fell.contains(&i) && v.vines[i].blocks(), "다 시들면 도랑");
    }

    #[test]
    fn one_swing_turns_a_screen_once() {
        let mut v = Vines::parse(usize::MAX, &ROWS).unwrap();
        assert!(v.hit(0, 5));
        v.screens[0].since = t::SCREEN_TURN;
        assert!(!v.hit(0, 5), "같은 스윙");
        assert!(v.hit(0, 6));
        assert!(v.screens[0].hung);
        // 몸짓 중엔 안 바뀐다.
        assert!(!v.hit(0, 9));
    }

    #[test]
    fn rolled_table_starts_those_screens_rolled_in_the_garden() {
        let v = Vines::parse(
            crate::wild::GARDEN,
            crate::wild::REGIONS[crate::wild::GARDEN].rows,
        )
        .unwrap();
        for &(_, (x, y)) in ROLLED.iter() {
            let s = v
                .screens
                .iter()
                .find(|s| s.cell == (x as i32, y as i32))
                .expect("표의 자리에 가림막");
            assert!(!s.hung);
        }
        // 뜰마다 그늘에 든 덩굴씨가 있어야 한다(가림막 하나가 덩굴 한 무리를 맡는다) — 가림막마다 그 그늘에 덩굴이 셋 이상.
        for s in &v.screens {
            let under = v
                .vines
                .iter()
                .filter(|vi| {
                    let mut hung = *s;
                    hung.hung = true;
                    hung.shades(vi.cell)
                })
                .count();
            assert!(under >= 3, "가림막 {:?} 아래 덩굴 {under}", s.cell);
        }
    }
}
