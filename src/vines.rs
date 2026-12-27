//! 볕과 자람(2장 잊힌 정원 — `docs/chapter-2/systems.md` S5 "볕과 자람", 0415): 가림막을 치면 접히고 펴진다. 펴진 가림막은
//! 오른쪽 아래(해가 왼쪽 위)에 그늘을 드리운다. 볕이 드는 덩굴씨는 `VINE_GROW`에 걸쳐 자라 틈을 메우는 **길**(`PATH_MARK` — 다 자라기
//! 전엔 도랑이라 막는다)이 되거나 **벽**(`WALL_MARK`)이 된다. 그늘이 되면 `VINE_WITHER`에 걸쳐 시든다.
//! 길은 다 자란 때부터 다 시든 때까지 밟히고, 벽은 다 자란 때부터 다 시든 때까지 막는다(끝에서만 넘어간다 — 그늘이 져도 다 시들기 전엔 건넌다).
//!
//! 지도 글자는 정원 지도에서만 이 뜻이다(`wild::GARDEN` — 다른 지도에는 없는 글자). 가림막은 처음에 펴져 있고, 걷힌 채 시작하는 것은
//! 지역마다 표(`ROLLED`)로. 순수 규칙 — 월드는 `world/vines.rs`가 얹고, 그림은 `render/vines.rs`.
//!
//! 세 곳의 풀(`trail`, 0417): 돌담 어귀에 언덕 띠풀·물가 부들·수관 덩굴이 돋은 무더기가 있고, 그 한가운데 씨앗(`TRAIL_SEEDS`).
//! 돌담 문 앞의 파인 흙 셋에는 꼬리표가 꽂혀 있다(`TRAIL_BEDS` — 꼬리표의 무늬가 어느 곳의 씨앗인지 말한다, 자리 차례는 무더기와
//! 다르다). 맞는 씨앗을 다 심으면 무너진 돌담 틈(`GAP_MARK` — 정원 지도에서만)의 잠든 덩굴씨가 깨어 볕에서 자라 담을 넘는 길이 된다.

use macroquad::prelude::*;

use crate::map::cell_center;
use crate::tuning as t;

/// 덩굴 길이 될 덩굴씨(도랑 칸).
pub const PATH_MARK: char = '"';
/// 덩굴 벽이 될 덩굴씨.
pub const WALL_MARK: char = '/';
/// 가림막(두 기둥과 갈대 발).
pub const SCREEN_MARK: char = '\\';

/// 방울과 돌(G-6 `stone`, 0425): 참나무 뿌리 곁의 울리지 않는 방울과 긁힌 돌 — 읽을 것(`lore::READS[STONE]`)의 정원 글자.
/// 물가 숲의 돌기둥(`wild::PILLAR_MARK`)과 같은 글자지만 읽을 것은 자리(`site`)로 가른다.
pub const STONE_MARK: char = 'X';

/// 무너진 돌담 틈(정원 지도에서만): 잠든 덩굴씨 — 세 곳의 씨앗을 다 심어야 깨어 자란다(그 전엔 무너진 돌이 막는다).
pub const GAP_MARK: char = 'g';
/// 덩굴 덫(0422, `regions.md` 정원 적 표): 볕 든 칸에서만 서고 그늘이 되면 눕는다 — 선 덫에 닿으면 감긴다. 정원 자리의 지도에서만
/// 읽는다(`V`는 다른 지도에선 다른 뜻의 자리 글자).
pub const SNARE_MARK: char = 'V';
/// 정원 잡몹 글자(0422): 정원 자리의 지도(정원 · 씨앗 굴 · 도랑)에서만 읽는다 — 민달팽이 `E` · 사마귀 `N`.
pub const GARDEN_MOBS: [(char, crate::enemy::Kind); 2] = [
    ('E', crate::enemy::Kind::Slug),
    ('N', crate::enemy::Kind::Mantis),
];

/// 정원 자리의 지역인가(정원 · 씨앗 굴 · 도랑).
pub fn garden_region(region: usize) -> bool {
    [
        crate::wild::GARDEN,
        crate::wild::SEED_CELLAR,
        crate::wild::DITCH,
    ]
    .contains(&region)
}

/// 세 곳의 풀(`trail`): 언덕 띠풀 · 물가 부들 · 수관 덩굴. 번호가 꼬리표·씨앗 그림의 차례(`art::GARDEN_SMALL_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sprig {
    Grass,
    Reed,
    Vine,
}

impl Sprig {
    pub const ALL: [Sprig; 3] = [Sprig::Grass, Sprig::Reed, Sprig::Vine];
}

/// 씨앗이 놓인 무더기의 한가운데(정원 지도 칸, `Sprig` 차례): 띠풀은 북쪽, 부들은 서쪽 야영 자리 곁, 덩굴은 남쪽.
pub const TRAIL_SEEDS: [(usize, usize); 3] = [(5, 11), (4, 24), (15, 30)];
/// 꼬리표가 꽂힌 심는 자리(`Sprig` 차례): 돌담 문 앞 위에서부터 덩굴 · 부들 · 띠풀 — 무더기와 거꾸로라 꼬리표를 읽어야 한다.
pub const TRAIL_BEDS: [(usize, usize); 3] = [(18, 22), (18, 19), (18, 16)];

/// 뜰 셋(`yards`, 0418)의 기록 칸(`c2.ev.yards.part`의 비트): 씨앗 굴 · 도랑 · 볕 드는 뜰은 아무 차례로 끝나고, 하나 끝날 때마다
/// 참나무를 감은 덩굴 고리가 한 겹 걷힌다. 볕 드는 뜰은 그 안의 뜰 셋(`SUN_BEDS`)의 잠든 화단을 다 깨우면 끝난다.
pub const YARD_SEED: u8 = 0;
pub const YARD_DITCH: u8 = 1;
pub const YARD_SUN: u8 = 2;
/// 볕 드는 뜰 셋의 화단 비트는 `SUN_BED_BIT + i`.
pub const SUN_BED_BIT: u8 = 3;
/// 뜰 셋 몫이 다 끝난 비트.
pub const YARDS_ALL: u8 = 0b111;
/// 볕 드는 뜰의 잠든 화단(정원 지도 칸, 뜰 차례 — 북서 · 북동 · 동쪽): 덩굴 다리·눕힌 벽 너머라 그 뜰의 볕을 풀어야 닿는다.
pub const SUN_BEDS: [(usize, usize); 3] = [(41, 5), (63, 5), (73, 28)];
/// 참나무 밑동 자리의 지도 글자(정원에서만, 0418).
pub const OAK_MARK: char = 'O';

/// 씨앗 굴(뜰 셋 — 0419): 정원 잔디 남서쪽의 흙 둔덕 구멍(정원 지도에서만 — 길목, `wild::SEED_CELLAR`로 내려간다).
pub const CELLAR_MOUTH: char = 'v';
/// 씨앗 굴 안의 글자(그 굴에서만): 흩어진 꼬리표 셋(굴 지도의 차례 = `Sprig` 차례 — 언덕 · 물가 · 수관) · 문 덩굴 · 씨앗 항아리 줄.
/// 꼬리표 셋을 다 찾으면 문 덩굴이 걷히고, 항아리 줄 앞에 서면 씨앗 굴 몫(`YARD_SEED`)이 끝난다.
pub const CELLAR_TAG: char = 'n';
pub const CELLAR_GATE: char = 'j';
pub const CELLAR_SHELF: char = 'J';
/// 물 대는 도랑(뜰 셋 — 0420): 정원 잔디 남쪽 돌담의 트인 데(정원 지도에서만 — 길목, `wild::DITCH`로).
pub const DITCH_MOUTH: char = 'y';

/// 물 대는 도랑의 갈래 셋에 물이 다 찼나: 처음에 빠져 있던 묶음(`dry`)이 다 차고 다 오른 때(수위 `wild::Sluices`의 틀 그대로).
pub fn ditches_watered(s: &crate::wild::Sluices, dry: &[usize]) -> bool {
    !dry.is_empty()
        && dry
            .iter()
            .all(|&i| s.basins.get(i).is_some_and(|b| b.full && b.turn.is_none()))
}

/// 뜰 하나를 끝낸 기록 비트를 더한다: 볕 드는 뜰의 화단 셋이 다 차면 볕 드는 뜰 몫도 켠다. 바뀐 비트.
pub fn add_yard(bits: u8, bit: u8) -> u8 {
    let mut b = bits | 1 << bit;
    let beds = 0b111 << SUN_BED_BIT;
    if b & beds == beds {
        b |= 1 << YARD_SUN;
    }
    b
}

/// 참나무에 남은 덩굴 고리(셋에서 끝난 뜰 몫만큼 걷힌다).
pub fn oak_rings(bits: u8) -> u8 {
    3 - (bits & YARDS_ALL).count_ones() as u8
}

/// 씨앗 하나의 자리.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    /// 무더기 속에 놓여 있다.
    Lying,
    /// 주워 들었다.
    Carried,
    /// 맞는 자리에 심었다.
    Planted,
}

/// 세 곳의 씨앗(`trail`): 줍고 심는다. 다 심으면 돌담 틈의 덩굴이 깬다(`Vines::wake_gap`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sowing {
    pub seeds: [Seed; 3],
}

impl Sowing {
    pub fn new() -> Sowing {
        Sowing {
            seeds: [Seed::Lying; 3],
        }
    }

    /// 다 심은 채(`trail`이 끝난 뒤).
    pub fn sown() -> Sowing {
        Sowing {
            seeds: [Seed::Planted; 3],
        }
    }

    /// 놓인 씨앗을 줍는다. 주웠으면 true.
    pub fn take(&mut self, i: usize) -> bool {
        match self.seeds.get_mut(i) {
            Some(s @ Seed::Lying) => {
                *s = Seed::Carried;
                true
            }
            _ => false,
        }
    }

    /// 꼬리표 `i`의 자리에 심는다 — 그 씨앗을 들고 있을 때만. 심었으면 true.
    pub fn plant(&mut self, i: usize) -> bool {
        match self.seeds.get_mut(i) {
            Some(s @ Seed::Carried) => {
                *s = Seed::Planted;
                true
            }
            _ => false,
        }
    }

    /// 셋 다 심었나.
    pub fn done(&self) -> bool {
        self.seeds.iter().all(|s| *s == Seed::Planted)
    }
}

impl Default for Sowing {
    fn default() -> Self {
        Sowing::new()
    }
}

/// 걷힌 채 시작하는 가림막(지역 번호, 칸). 북동 뜰 가는 목의 가림막(52, 9)은 그 밑의 덩굴 덫 셋이 선 채 시작하게(0422 — 쳐서 눕힌다).
pub const ROLLED: [(usize, (usize, usize)); 3] = [
    (crate::wild::GARDEN, (57, 3)),
    (crate::wild::GARDEN, (73, 24)),
    (crate::wild::GARDEN, (52, 9)),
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
    /// 무너진 돌담 틈의 덩굴씨인가(도랑이 아니라 무너진 돌 위 — 그림만 다르다, `GAP_MARK`).
    pub gap: bool,
    /// 잠들어 있나(돌담 틈 — 세 곳의 씨앗을 다 심을 때까지 자라지 않는다).
    pub asleep: bool,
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

/// 덩굴 덫 하나(0422): 덩굴처럼 볕이면 자라 서고 그늘이면 시들어 눕는다 — 막지는 않고, 선 동안 닿은 몸을 감는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snare {
    pub cell: (i32, i32),
    pub at: Vec2,
    pub grow: f32,
    pub up: bool,
    /// 감은 뒤 다시 감기까지 남은 초(그동안은 늘어져 있다 — 그림).
    pub rearm: f32,
}

impl Snare {
    /// 지금 감을 수 있나: 서 있고 다시 감을 때가 됐다.
    pub fn armed(&self) -> bool {
        self.up && self.rearm <= 0.0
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
    pub snares: Vec<Snare>,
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
                    gap: false,
                    asleep: false,
                })
            })
            .collect();
        // 돌담 틈은 정원 지도에서만(`g`는 다른 지도에선 다른 뜻의 자리 글자).
        let gap = if region == crate::wild::GARDEN {
            cells(rows, GAP_MARK)
        } else {
            Vec::new()
        };
        vines.extend(gap.into_iter().map(|cell| Vine {
            cell,
            at: center(cell),
            wall: false,
            grow: 0.0,
            up: false,
            gap: true,
            asleep: true,
        }));
        let snares: Vec<Snare> = if garden_region(region) {
            cells(rows, SNARE_MARK)
                .into_iter()
                .map(|cell| Snare {
                    cell,
                    at: center(cell),
                    grow: 0.0,
                    up: false,
                    rearm: 0.0,
                })
                .collect()
        } else {
            Vec::new()
        };
        if screens.is_empty() && vines.is_empty() && snares.is_empty() {
            return None;
        }
        let mut v = Vines {
            screens,
            vines: Vec::new(),
            snares,
        };
        for vine in vines.iter_mut().filter(|v| !v.asleep) {
            let sun = !v.shaded(vine.cell);
            vine.grow = f32::from(u8::from(sun));
            vine.up = sun;
        }
        v.vines = vines;
        let sun: Vec<bool> = v.snares.iter().map(|s| !v.shaded(s.cell)).collect();
        for (s, sun) in v.snares.iter_mut().zip(sun) {
            s.grow = f32::from(u8::from(sun));
            s.up = sun;
        }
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

    /// 돌담 틈의 잠든 덩굴씨를 깨운다(세 곳의 씨앗을 다 심었다). `grown`이면 다 자란 채(`trail`이 끝난 뒤 다시 지은 정원).
    /// 깨운 게 있으면 true.
    pub fn wake_gap(&mut self, grown: bool) -> bool {
        let mut woke = false;
        for v in self.vines.iter_mut().filter(|v| v.gap && v.asleep) {
            v.asleep = false;
            if grown {
                v.grow = 1.0;
                v.up = true;
            }
            woke = true;
        }
        woke
    }

    /// 돌담 틈의 덩굴이 다 서서 담을 넘는 길이 됐나(틈이 없는 지도는 false).
    pub fn gap_open(&self) -> bool {
        let mut gap = self.vines.iter().filter(|v| v.gap).peekable();
        gap.peek().is_some() && gap.all(|v| v.up)
    }

    /// 볕이면 자라고 그늘이면 시든다(잠든 덩굴씨는 그대로).
    pub fn tick(&mut self, dt: f32) -> VineStep {
        let mut step = VineStep::default();
        for s in self.screens.iter_mut() {
            s.since += dt;
        }
        // 덩굴 덫(0422): 볕이면 `SNARE_RISE`에 걸쳐 서고, 그늘이면 `SNARE_FALL`에 눕는다(덩굴보다 빨리 — 친 가림막이 바로 듣는다).
        let shade: Vec<bool> = self.snares.iter().map(|s| self.shaded(s.cell)).collect();
        for (s, shaded) in self.snares.iter_mut().zip(shade) {
            s.rearm = (s.rearm - dt).max(0.0);
            if shaded {
                s.grow = (s.grow - dt / t::SNARE_FALL).max(0.0);
                s.up = s.up && s.grow > 0.0;
            } else {
                s.grow = (s.grow + dt / t::SNARE_RISE).min(1.0);
                s.up = s.up || s.grow >= 1.0;
            }
        }
        let shade: Vec<bool> = self.vines.iter().map(|v| self.shaded(v.cell)).collect();
        for (i, (v, shaded)) in self.vines.iter_mut().zip(shade).enumerate() {
            if v.asleep {
                continue;
            }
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
    /// 뜰 셋(0418): 화단 셋을 다 깨우면 볕 드는 뜰 몫이 켜지고, 몫마다 고리가 한 겹 걷힌다.
    #[test]
    fn sun_beds_fill_the_sun_yard_and_each_yard_peels_a_ring() {
        let mut b = 0;
        assert_eq!(oak_rings(b), 3);
        b = add_yard(b, SUN_BED_BIT);
        b = add_yard(b, SUN_BED_BIT + 2);
        assert_eq!(b & 1 << YARD_SUN, 0);
        assert_eq!(oak_rings(b), 3);
        b = add_yard(b, SUN_BED_BIT + 1);
        assert_ne!(b & 1 << YARD_SUN, 0);
        assert_eq!(oak_rings(b), 2);
        b = add_yard(add_yard(b, YARD_SEED), YARD_DITCH);
        assert_eq!(b & YARDS_ALL, YARDS_ALL);
        assert_eq!(oak_rings(b), 0);
        // 화단은 담 안 바닥 칸이다.
        let rows = crate::wild::REGIONS[crate::wild::GARDEN].rows;
        for &(x, y) in &SUN_BEDS {
            assert_eq!(rows[y].as_bytes()[x], b'.', "화단 ({x},{y})");
        }
        assert_eq!(crate::wild::cells_of(rows, OAK_MARK).len(), 1);
    }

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
        // 덩굴 덫도 친다(0422 — 북동 뜰 길목의 가림막은 덫 셋을 눕힌다). 어치 싸움터의 가림막 넷(0423)은 묻을 자리 하나씩을 맡는다.
        let grove =
            crate::jay::Grove::parse(crate::wild::REGIONS[crate::wild::GARDEN].rows).unwrap();
        for s in &v.screens {
            let mut hung = *s;
            hung.hung = true;
            if grove.spots.iter().any(|sp| hung.shades(sp.cell)) {
                continue;
            }
            let under = v.vines.iter().filter(|vi| hung.shades(vi.cell)).count()
                + v.snares.iter().filter(|sn| hung.shades(sn.cell)).count();
            assert!(under >= 3, "가림막 {:?} 아래 덩굴 {under}", s.cell);
        }
    }

    /// 세 곳의 풀(0417): 씨앗은 들어야 심고, 다 심어야 돌담 틈이 깬다 — 깨면 볕에서 4초 뒤 길(다 자란 채로도 깬다).
    #[test]
    fn the_wall_gap_sleeps_until_all_three_seeds_are_planted() {
        let rows = crate::wild::REGIONS[crate::wild::GARDEN].rows;
        let mut v = Vines::parse(crate::wild::GARDEN, rows).unwrap();
        let gap: Vec<usize> = (0..v.vines.len()).filter(|&i| v.vines[i].gap).collect();
        assert_eq!(gap.len(), 6, "두 칸 돌담 × 세 줄");
        for _ in 0..600 {
            v.tick(1.0 / 60.0);
        }
        assert!(gap.iter().all(|&i| v.vines[i].blocks()), "잠든 틈은 막는다");
        assert!(!v.gap_open());
        let mut s = Sowing::new();
        assert!(!s.plant(0), "들지 않은 씨앗은 못 심는다");
        assert!(s.take(0) && !s.take(0));
        assert!(s.plant(0) && !s.plant(0));
        for i in 1..3 {
            s.take(i);
            s.plant(i);
        }
        assert!(s.done());
        assert!(v.wake_gap(false) && !v.wake_gap(false));
        let mut rose = 0;
        for _ in 0..(t::VINE_GROW * 60.0) as usize + 4 {
            rose += v.tick(1.0 / 60.0).rose.len();
        }
        assert_eq!(rose, 6);
        assert!(v.gap_open());
        let mut again = Vines::parse(crate::wild::GARDEN, rows).unwrap();
        again.wake_gap(true);
        assert!(again.gap_open(), "끝난 뒤 다시 지은 정원은 다 자란 채");
        // 꼬리표 자리와 무더기는 지도의 바닥 칸이고, 자리 차례는 무더기와 다르다.
        for &(x, y) in TRAIL_SEEDS.iter().chain(TRAIL_BEDS.iter()) {
            assert_eq!(rows[y].as_bytes()[x], b'.', "({x},{y})");
        }
        let order = |t: &[(usize, usize); 3]| {
            let mut k = [0, 1, 2];
            k.sort_by_key(|&i| t[i].1);
            k
        };
        assert_ne!(order(&TRAIL_SEEDS), order(&TRAIL_BEDS));
    }
}
