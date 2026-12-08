//! 2장의 들판(`docs/chapter-2.md` 6장 "지역 지도" · `docs/chapter-2/plan.md`): 지역 표 `REGIONS` 한 줄 = 손으로 짠 지도 한 장
//! (땅 층 + 같은 크기의 높이 층 `heights.rs`). 땅 층의 기호는 `map.rs`의 것에 더해
//! `w` 큰 풀 · `@` 맴도는 바람 · `4` 지킬 것(`GUARD_MARK`, 지키기) · 그 밖의 `1`~`9` 개발 줄이 시작하는 자리. 규칙의 정본은 `docs/chapter-2/systems.md` S3·S4·S5.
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
    /// 걸어 나가는 길목(땅 층의 글자 칸을 밟으면 그곳으로, M2 이음).
    pub ways: &'static [Way],
}

/// 길목이 닿는 곳: 큰 나무 마을(뒤편 뿌리 문 앞) 또는 지역 지도 한 장.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Village,
    Region(usize),
    /// 라미의 걷는 지도(T1, `atlas.rs`) — 그 자리(`atlas::SITES` 번호)에 선다. 지도를 닫으면 `arrive` 표시로 돌아온다.
    Atlas(usize),
}

/// 길목 하나: 땅 층에서 이 글자인 칸을 밟으면 `to`로 건너가 `arrive` 표시(없으면 `P`)에 선다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    pub mark: char,
    pub to: Spot,
    pub arrive: Option<char>,
}

impl Region {
    /// `p` 자리 칸이 길목이면 그 길목.
    /// 길목마다 그 글자 칸 덩어리의 가운데(포포가 앞서 가는 볼거리).
    pub fn way_centers(&self) -> Vec<Vec2> {
        self.ways
            .iter()
            .filter_map(|w| {
                let cells: Vec<Vec2> = self
                    .rows
                    .iter()
                    .enumerate()
                    .flat_map(|(y, row)| {
                        row.chars()
                            .enumerate()
                            .filter(move |(_, c)| *c == w.mark)
                            .map(move |(x, _)| cell_center(x, y))
                    })
                    .collect();
                (!cells.is_empty()).then(|| cells.iter().sum::<Vec2>() / cells.len() as f32)
            })
            .collect()
    }

    pub fn way_at(&self, p: Vec2) -> Option<Way> {
        let (x, y) = ((p.x / 16.0).floor(), (p.y / 16.0).floor());
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let ch = self.rows.get(y as usize)?.chars().nth(x as usize)?;
        self.ways.iter().find(|w| w.mark == ch).copied()
    }
}

/// 마을 뒤편 뿌리 문(2장, `regions.md` "마을"): 뒤 벽 네 줄의 맨 아랫줄, 큰 나무 바로 오른쪽(콩이 곁) — 아래에서 곧게 걸어 닿는다.
/// `c2.open`이면 열린다.
pub const ROOT_DOOR: (usize, usize) = (19, 3);
/// 뿌리 문으로 나가면 닿는 길머리.
pub const ROOT_DOOR_WAY: Way = Way {
    mark: '^',
    to: Spot::Region(TRAILHEAD),
    arrive: Some('1'),
};

/// 햇볕 언덕 어귀(`REGIONS`의 번호). 2장에서 가장 먼저 만드는 지도 — 개발 "2장 들어가기"가 여기서 시작한다.
pub const HILL: usize = 0;

/// 지킬 것의 자리 표시(땅 층). 지역 월드가 여기에 `Guard`를 둔다.
pub const GUARD_MARK: char = '4';

/// 햇볕 언덕 한 장(P3 — 큰 지도 한 장을 굽고 돌아다녀 보는 시험).
pub const HILL_FULL: usize = 1;

/// 황새 두두의 싸움터(P4 — `docs/chapter-2/regions.md` "주인 — 황새 두두"). 외나무 마루의 `!` 자리.
pub const STORK_YARD: usize = 2;

/// 황새가 서는 자리 표시(싸움터의 땅 층).
pub const STORK_MARK: char = '7';

/// 둥지 곁 — 황새가 가지를 붙잡으러 가는 자리 표시.
pub const NEST_MARK: char = '8';

/// 길머리(`systems.md` S1b, `maps.md` "길머리"): 마을 뒤편 뿌리 문 밖의 빈터. 처음엔 작은 모닥불 자리뿐.
pub const TRAILHEAD: usize = 3;

pub const REGIONS: [Region; 4] = [
    Region {
        rows: &HILL_ROWS,
        levels: &HILL_LEVELS,
        biome: Biome::Meadow,
        ways: &[],
    },
    Region {
        rows: &HILL_FULL_ROWS,
        levels: &HILL_FULL_LEVELS,
        biome: Biome::Meadow,
        // 서쪽 끝 `<` → 걷는 지도의 햇볕 언덕 자리(T1, 0332). 지도를 닫으면 어귀 `1`로.
        ways: &[Way {
            mark: '<',
            to: Spot::Atlas(crate::atlas::HILL),
            arrive: Some('1'),
        }],
    },
    Region {
        rows: &STORK_YARD_ROWS,
        levels: &STORK_YARD_LEVELS,
        biome: Biome::Meadow,
        ways: &[],
    },
    Region {
        rows: &TRAILHEAD_ROWS,
        levels: &[],
        biome: Biome::Meadow,
        ways: &[
            Way {
                mark: '<',
                to: Spot::Village,
                arrive: None,
            },
            // 바깥 길 → 걷는 지도의 길머리 자리(T1, 0332). 지도를 닫으면 바깥에서 든 자리 `2`로.
            Way {
                mark: '>',
                to: Spot::Atlas(crate::atlas::HEAD),
                arrive: Some('2'),
            },
        ],
    },
];

// 길머리 24×16(`maps.md`): 왼쪽 `<` 마을의 뿌리 문 · 오른쪽 `>` 바깥 길. `1` 문에서 들어선 자리, `2` 바깥에서 돌아온 자리,
// `F` 작은 모닥불. 지도판·선반·걸상은 그 지역을 풀면 놓인다(아직 없다).
#[rustfmt::skip]
const TRAILHEAD_ROWS: [&str; 16] = [
    "########################",
    "########################",
    "###..............#######",
    "<<..................>>>>",
    "<<..................>>>>",
    "<<1.................2>>>",
    "<<..................>>>>",
    "##..........F.......>>>>",
    "##.........P........####",
    "###.................####",
    "####...............#####",
    "######..........########",
    "########################",
    "########################",
    "########################",
    "########################",
];

// 햇볕 언덕 어귀 48×28칸(`docs/chapter-2/maps.md` "햇볕 언덕"의 왼쪽 절반을 한 칸 = 한 글자로 줄인 첫 조각).
// 왼쪽 어귀(P) → 키 큰 풀밭(w) → 맴도는 바람 고리(@, 안쪽 잔잔한 자리) / 위로는 꽃 둔덕(단 1 — 비탈로 오르고 턱에서 풀밭으로
// 뛰어내린다)과 둥지 어귀 자리(단 1). 오른쪽 아래 `4`는 갇힌 무리(지키기 — 설계로는 바람 고리 한가운데지만, 털기가 먼저
// 읽히는지 보려고 트인 들판에 둔다). 들쥐(c)는 풍뎅이·개미 그림이 올 때까지의 대역이다.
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
    "##......................................4.....##",
    "###................................3.........###",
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

// 햇볕 언덕 한 장 96×48칸(`docs/chapter-2/maps.md` "햇볕 언덕" 스케치의 글자 하나 = 4칸, 아래 네 줄의 벽은 뺐다 — P3).
// 스크립트로 첫 꼴을 만들었다: 스케치의 단을 칸으로 키우고, 높은 단이 낮은 바닥과 닿는 칸을 옆면(벽)으로, 비탈 블록과
// 맞닿은 옆면 가운데 세 칸을 비탈로, `v` 블록 남쪽 옆면 위 세 칸을 턱으로, 바깥 벽은 들쭉날쭉하게.
// 왼쪽 어귀(P·`1`) → 키 큰 풀밭 → 맴도는 바람 고리(`2`, 안쪽 잔잔한 자리) / 위로 꽃 둔덕(단 1 — 서쪽 비탈로 오르고
// 동쪽 끝 턱에서 뛰어내린다, `6`은 풀뿌리 굴 앞) / 동쪽 둔덕(단 1 — 고리 곁 비탈과 남쪽 비탈 `3`으로 오른다, `4` 둥지
// 어귀의 갇힌 무리) / 북동 마루(단 2 — 동쪽 둔덕에서 비탈로, `5` 전망). 들쥐(c)는 대역.
#[rustfmt::skip]
const HILL_FULL_ROWS: [&str; 48] = [
    "################################################################################################",
    "################################################################################################",
    "################################################################################################",
    "################################################################################################",
    "########################....................................####################################",
    "########################....................................####################################",
    "########################......................R.........6...####################################",
    "########################..............c.....................####################################",
    "####################....#...................................####...............................#",
    "####################........................................####...............................#",
    "####################........................................####......T.....................5..#",
    "####################.....##########################################............................#",
    "################..........w.ww..wwww...www.w.wwwww..w.......####................c..............#",
    "################.......w.wwwwwwwwwwwwwwwwwwwwwwwwwww........####...............................#",
    "################......w.wwwwwwwwwwwwwwwwwwwwwwwwwwww..w.....####....#..........................#",
    "###############......w...wwwwwwwwwwwwwwwwwwwwwwwwwww.w.....########.############################",
    "#####...............w.w.wwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.w...####...............................#",
    "####...............wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww...#####...............................#",
    "####..............w.wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww....####....#..........................#",
    "####.................wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.w..####....#..........................#",
    "####................wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.w...#..#....#.c.....................####",
    "####...............wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww....................................####",
    "####..............w.wwwwwwwwwwwwwwcwwwwwwwwwwwwwwwwwwww...............................R.....####",
    "###..................wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.w....@@@@@@.###....................####",
    "#.......F...........wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.......@@@@@@@@@@@@#...................####",
    "#..................wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww...w..@@@@@@@@@@@@@@#.....4.............####",
    "<.........1.......w.wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww.....@@@@@@@@@@@@@@@#...................####",
    "<..P................wwwwwwwwwwwwwwwwwwww..wwww.ww..w.w..@@@@@@@@....@@@@####................####",
    "<...................wwwwwwwwwwwwwwwwwww.w...w...w.......@@@@@@........@@@@@@#.......############",
    "#..................wwwwwwwwwwwwwwwwwwwww...w...w...w....@@@@@@........@@@@@@#.......############",
    "#.................w.wwwwwwcwwwwwwwwwwwww................@@@@@@........@@@@@@#.......############",
    "#...................www.wwwwwwwwwwww.www.w..............@@@@@@........@@@@@@#.......############",
    "####................w....wwwwwwwwww.w...................@@@@@@@@....@@@@@@@@....################",
    "######.................wwwwwwwwwwww....w.................@@@@@@@@@@@@@@@@@@.....################",
    "####........R.........w..wwwwwwwwwww..................2...@@@@@@@@@@@@@@@@......################",
    "####....................wwww.ww.w..w.w......................@@@@@@@@@@@@..F..3..################",
    "#####...................w...w...w.............................@@@@@@@@......####################",
    "####.......................w...w...w........................................####################",
    "####..T.........................................c.....................F.....####################",
    "####........................................................................####################",
    "####................c.............................................T.....########################",
    "####...................................................................#########################",
    "####........#...............................R....................#......########################",
    "####.#......#.#..................................................#.....#########################",
    "################..............T.............................####################################",
    "################............................................####################################",
    "################............................................####################################",
    "################################################################################################",
];

#[rustfmt::skip]
const HILL_FULL_LEVELS: [&str; 48] = [
    "################################################################################################",
    "################################################################################################",
    "################################################################################################",
    "################################################################################################",
    "########################------------------------------------####################################",
    "########################------------------------------------####################################",
    "########################------------------------------------####################################",
    "########################------------------------------------####################################",
    "####################....#-----------------------------------####===============================#",
    "####################..../-----------------------------------####===============================#",
    "####################..../--------------------------------vvv####===============================#",
    "####################..../##########################################/===========================#",
    "################............................................####----/==========================#",
    "################............................................####----/==========================#",
    "################............................................####----#==========================#",
    "###############............................................########/############################",
    "#####.......................................................####..../--------------------------#",
    "####.......................................................#####..../--------------------------#",
    "####........................................................####....#--------------------------#",
    "####........................................................####....#--------------------------#",
    "####........................................................#..#....#-----------------------####",
    "####................................................................/-----------------------####",
    "####................................................................/-----------------------####",
    "###................................................................./###--------------------####",
    "#.......................................................................#-------------------####",
    "#.......................................................................#-------------------####",
    "#.......................................................................#-------------------####",
    "#.......................................................................####----------------####",
    "#...........................................................................#-------############",
    "#...........................................................................#-------############",
    "#...........................................................................#-------############",
    "#...........................................................................#///----############",
    "####............................................................................################",
    "######..........................................................................################",
    "####............................................................................################",
    "####............................................................................################",
    "#####.......................................................................####################",
    "####........................................................................####################",
    "####........................................................................####################",
    "####........................................................................####################",
    "####....................................................................########################",
    "####...................................................................#########################",
    "####........#....................................................#......########################",
    "####.#......#.#..................................................#.....#########################",
    "################............................................####################################",
    "################............................................####################################",
    "################............................................####################################",
    "################################################################################################",
];

// 황새 두두의 싸움터 24×14칸(`regions.md` "주인 — 황새 두두"): 가운데 외나무와 둥지(`##` — 벽), 둘레에 큰 풀 무더기 넷(바람막이).
// `7` 황새가 서는 자리 · `8` 둥지 곁(가지를 붙잡으러 가는 자리). 가장자리의 가시덤불은 월드가 벽 안쪽 둘레에 깐다.
#[rustfmt::skip]
const STORK_YARD_ROWS: [&str; 14] = [
    "########################",
    "#......................#",
    "#......................#",
    "#...ww.....7.......ww..#",
    "#...ww.............ww..#",
    "#..........8...........#",
    "#..........##..........#",
    "#..........##..........#",
    "#......................#",
    "#...ww.............ww..#",
    "#...ww.............ww..#",
    "#..........P...........#",
    "#......................#",
    "########################",
];

#[rustfmt::skip]
const STORK_YARD_LEVELS: [&str; 14] = [
    "########################",
    "#......................#",
    "#......................#",
    "#......................#",
    "#......................#",
    "#......................#",
    "#..........##..........#",
    "#..........##..........#",
    "#......................#",
    "#......................#",
    "#......................#",
    "#......................#",
    "#......................#",
    "########################",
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

    /// 이 자리에 선 큰 풀이 있나(누운 풀은 바람을 막지 못한다).
    pub fn standing(&self, p: Vec2) -> bool {
        let (x, y) = cell_of(p);
        self.idx(x, y)
            .is_some_and(|i| self.tall[i] && self.flat[i] <= 0.0)
    }

    /// 황새의 둥지가 기운 뒤(P4 반 아래): `p`에서 가장 가까운 선 풀 칸과 이웃 여덟 칸을 아주 눕힌다(다시 일어서지 않는다).
    /// 눕힌 칸의 가운데를 돌려준다(선 풀이 하나도 없으면 None).
    pub fn lay_nearest(&mut self, p: Vec2) -> Option<Vec2> {
        let mut best: Option<(f32, usize, usize)> = None;
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                if !self.tall[i] || self.flat[i] > 0.0 {
                    continue;
                }
                let d = cell_center(x, y).distance_squared(p);
                if best.is_none_or(|(b, _, _)| d < b) {
                    best = Some((d, x, y));
                }
            }
        }
        let (_, cx, cy) = best?;
        for y in cy as i32 - 1..=cy as i32 + 1 {
            for x in cx as i32 - 1..=cx as i32 + 1 {
                if let Some(i) = self.idx(x, y).filter(|&i| self.tall[i]) {
                    self.flat[i] = f32::INFINITY;
                }
            }
        }
        Some(cell_center(cx, cy))
    }
}

/// 황새가 떨어뜨린 가지(P4): 예고(X 원)가 차는 동안 떨어지고(`STORK_BRANCH_FALL`), 땅에 닿은 뒤 `STORK_BRANCH_KEEP` 동안
/// 바람막이로 누워 있다.
#[derive(Debug, Clone, Copy)]
pub struct Branch {
    pub pos: Vec2,
    /// 떨어지기 시작한 뒤 흐른 시간.
    pub time: f32,
}

impl Branch {
    pub fn new(pos: Vec2) -> Self {
        Self { pos, time: 0.0 }
    }

    /// 떨어지는 동안의 진행(0..1). 이미 닿았으면 None.
    pub fn falling(&self) -> Option<f32> {
        (self.time < t::STORK_BRANCH_FALL).then(|| self.time / t::STORK_BRANCH_FALL)
    }

    /// 땅에 누워 바람을 막는 중인가.
    pub fn lying(&self) -> bool {
        self.time >= t::STORK_BRANCH_FALL && !self.gone()
    }

    pub fn gone(&self) -> bool {
        self.time >= t::STORK_BRANCH_FALL + t::STORK_BRANCH_KEEP
    }

    /// 이번 틱에 땅에 닿는가(`dt`만큼 흐르기 전의 시간으로 묻는다).
    pub fn lands_within(&self, dt: f32) -> bool {
        self.time < t::STORK_BRANCH_FALL && self.time + dt >= t::STORK_BRANCH_FALL
    }
}

/// 황새 싸움터의 월드 상태(P4): 떨어지는·누운 가지, 이번 틱의 날개 쓸기·가지 닿기 자리(맞기는 월드의 `hit_player`).
#[derive(Debug, Clone, Default)]
pub struct Yard {
    pub branches: Vec<Branch>,
    /// 이번 틱에 날개를 쓴 자리.
    pub sweeps: Vec<Vec2>,
    /// 이번 틱에 땅에 닿은 가지.
    pub thuds: Vec<Vec2>,
    /// 이번 날갯바람에 풀 무더기를 눕혔나(반 아래 — 바람 하나에 무더기 하나).
    pub laid: bool,
    /// 이번 날갯바람에 가장자리 덤불까지 밀렸나 — 그러면 그 바람은 더 밀지 않는다(바람 하나에 찔림 하나, `regions.md`).
    pub pricked: bool,
    /// 바람이 그쳤다(황새가 주저앉았다).
    pub calm: bool,
}

/// 날갯바람(P4)을 막는 것이 바람 위쪽에 있나: 바람이 `dir`로 불 때 `p`에서 바람을 거슬러 `STORK_SHELTER_REACH`까지
/// 선 큰 풀이나 누운 가지가 있으면 바람막이 뒤다(선 풀 안에 서 있어도).
pub fn sheltered(p: Vec2, dir: Vec2, grass: Option<&Grass>, branches: &[Branch]) -> bool {
    let up = -dir.normalize_or_zero();
    let mut k = 0.0;
    while k <= t::STORK_SHELTER_REACH {
        let q = p + up * k;
        if grass.is_some_and(|g| g.standing(q)) {
            return true;
        }
        let rr = t::STORK_BRANCH_R * 1.5;
        if branches
            .iter()
            .any(|b| b.lying() && b.pos.distance_squared(q) <= rr * rr)
        {
            return true;
        }
        k += 4.0;
    }
    false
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
    /// 앞서 가서 기다리는 볼거리(◆1 m1-r-popo — 걸을 때는 뒤, 볼거리 곁에서는 먼저 가서 선다).
    /// (볼거리, 서는 자리).
    pub ahead: Option<(Vec2, Vec2)>,
}

/// 포포가 볼거리 곁에서 서는 자리: 볼거리에서 플레이어 쪽으로 20px, 비스듬히(곧게 가는 길을 비운다).
/// 길목이 지도 끝이어도 늘 지도 안쪽(플레이어 쪽)에 선다.
pub fn lead_spot(sight: Vec2, player: Vec2) -> Vec2 {
    let to_me = (player - sight).normalize_or(vec2(-1.0, 0.0));
    sight + Vec2::from_angle(0.9).rotate(to_me) * 20.0
}

/// 플레이어 곁 `TAIL_LEAD_R` 안의 가장 가까운 볼거리(없으면 None).
pub fn sight_near(sights: &[Vec2], player: Vec2) -> Option<Vec2> {
    sights
        .iter()
        .copied()
        .filter(|s| s.distance(player) < t::TAIL_LEAD_R)
        .min_by(|a, b| a.distance(player).total_cmp(&b.distance(player)))
}

impl Trail {
    /// 앞서 간 자리에서 다시 뒤따르기로 — 그동안 쌓인 자취는 버린다(되돌아 걷지 않게).
    pub fn rejoin(&mut self) {
        self.ahead = None;
        self.crumbs.clear();
    }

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

/// 동행(T3): 지역마다 1장 이웃 하나가 같이 싸운다. **맞지 않고, 노려지지 않고, 쓰러지지 않는다**(S10-11).
/// 혼자서는 이어 치기만 한다 — 플레이어가 맞힌 적을 곁에서 한 번 더 찬다. 판을 바꾸는 큰 재주(함께 치기)는
/// 플레이어가 버튼으로 연다(0331 m1-r-auto: 동행이 혼자 쓰면 플레이어가 한 일이 아니다 — 갓 오브 워 2018).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Companion {
    pub who: crate::world::Who,
    pub pos: Vec2,
    pub prev_pos: Vec2,
    pub face_left: bool,
    /// 이어 치기를 다시 하기까지.
    pub follow_cd: f32,
    /// 이어 치러 가는 자리와 차기까지 남은 시간.
    pub dash: Option<(Vec2, f32)>,
    /// 함께 치기: 띄운 뒤 차기까지 남은 시간.
    pub kick: Option<f32>,
    /// 막 찬 모습을 보이는 시간.
    pub pose: f32,
}

impl Companion {
    pub fn new(who: crate::world::Who, pos: Vec2) -> Self {
        Self {
            who,
            pos,
            prev_pos: pos,
            face_left: false,
            follow_cd: 0.0,
            dash: None,
            kick: None,
            pose: 0.0,
        }
    }

    /// 걸을 때 서는 자리: 플레이어 곁, 보는 쪽의 비스듬히 뒤(포포의 자취와 겹치지 않게 옆으로).
    pub fn post(player: Vec2, facing: Vec2) -> Vec2 {
        let f = facing.normalize_or(vec2(1.0, 0.0));
        player - f * 10.0 + vec2(-f.y, f.x) * t::COMP_SIDE
    }

    /// 함께 치기를 열 수 있는 거리(곁).
    pub fn beside(&self, player: Vec2) -> bool {
        self.pos.distance(player) <= t::COMP_JOIN_R
    }
}

/// 맞잡은 손 칸(T3, HUD 필살 게이지 곁): 박자 맞춘 타·받아치기로 찬다. 가득 차면 동행 곁에서 특기 버튼으로 함께 치기.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hand {
    /// 0..1.
    pub fill: f32,
}

impl Hand {
    pub fn add(&mut self, k: f32) {
        self.fill = (self.fill + k).min(1.0);
    }
    pub fn full(&self) -> bool {
        self.fill >= 1.0
    }
}

/// 보이는 적의 제 자리(S4): 제 자리에서 `LEASH_R` 넘게 끌려가 `LEASH_TIME`이 지나면 돌아가 다시 잔다.
/// 돌아가는 동안은 싸우지 않는다. 맞으면 다시 싸운다(시계도 처음부터).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leash {
    pub nest: Vec2,
    /// 멀리 나가 있은 시간.
    away: f32,
    /// 돌아가는 중.
    pub going: bool,
    /// 지난 틱의 체력 — 줄었으면 맞은 것.
    hp: i32,
    /// 돌아가는 동안 가장 가까웠던 거리와 그 뒤로 지난 시간(막혔나).
    best: f32,
    stuck: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LeashStep {
    /// 할 일 없음(보통 적처럼).
    Stay,
    /// 제 자리로 걷는다(단위 벡터).
    Walk(Vec2),
    /// 닿았다 — 다시 잔다.
    Home,
    /// 길이 막혔다 — 땅을 파고 제 자리에서 솟아 잔다.
    Dig,
}

impl Leash {
    pub fn new(nest: Vec2, hp: i32) -> Self {
        Leash {
            nest,
            away: 0.0,
            going: false,
            hp,
            best: f32::MAX,
            stuck: 0.0,
        }
    }

    /// 깨어 있는 동안 한 틱.
    pub fn step(&mut self, pos: Vec2, hp: i32, dt: f32) -> LeashStep {
        if hp < self.hp {
            self.going = false;
            self.away = 0.0;
        }
        self.hp = hp;
        let d = self.nest - pos;
        let dist = d.length();
        if self.going {
            if dist <= t::LEASH_HOME {
                self.going = false;
                self.away = 0.0;
                return LeashStep::Home;
            }
            if dist < self.best - 1.0 {
                self.best = dist;
                self.stuck = 0.0;
            } else {
                self.stuck += dt;
            }
            if self.stuck >= t::LEASH_STUCK {
                self.going = false;
                self.away = 0.0;
                return LeashStep::Dig;
            }
            return LeashStep::Walk(d / dist);
        }
        self.away = if dist > t::LEASH_R {
            self.away + dt
        } else {
            0.0
        };
        if self.away >= t::LEASH_TIME {
            self.going = true;
            self.best = dist;
            self.stuck = 0.0;
            return LeashStep::Walk(d / dist);
        }
        LeashStep::Stay
    }
}

/// 지키기(S4 "지키기", `regions.md` herd — 햇볕 언덕의 갇힌 무리): 지킬 것 하나, 버팀 칸, 버틸 시간, 물결.
/// 플레이어가 `GUARD_START_R` 안으로 들어서면 시작한다. 버팀이 0이 되면 진다 — 싸움이 끝날 뿐 진행은 된다(다시 하기 없음).
/// 시간을 버티거나 물결을 다 잡으면 이긴다. 적 하나하나의 차례는 `Raider`.
#[derive(Debug, Clone)]
pub struct Guard {
    pub at: Vec2,
    pub sturdy: u8,
    pub max: u8,
    /// 싸움이 시작되고 지난 시간. `None`이면 아직 시작 전.
    pub clock: Option<f32>,
    /// 다음에 솟을 물결(`GUARD_WAVES`의 번호).
    pub next_wave: usize,
    pub end: Option<GuardEnd>,
    /// 마지막으로 버팀이 깎이고 지난 시간(그림의 흔들림).
    pub shaken: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardEnd {
    /// 지켜 냈다(시간을 버텼거나 무리를 다 잡았다).
    Held,
    /// 털렸다(버팀 0).
    Lost,
}

impl Guard {
    pub fn new(at: Vec2) -> Self {
        Guard {
            at,
            sturdy: t::GUARD_STURDY,
            max: t::GUARD_STURDY,
            clock: None,
            next_wave: 0,
            end: None,
            shaken: 99.0,
        }
    }

    /// 싸우는 중이다.
    pub fn live(&self) -> bool {
        self.clock.is_some() && self.end.is_none()
    }

    /// 남은 시간(0..`GUARD_TIME`).
    pub fn left(&self) -> f32 {
        (t::GUARD_TIME - self.clock.unwrap_or(0.0)).max(0.0)
    }

    /// 플레이어가 다가오면 시작한다. 이번에 시작했으면 참.
    pub fn begin(&mut self, player: Vec2) -> bool {
        if self.clock.is_some() || player.distance(self.at) > t::GUARD_START_R {
            return false;
        }
        self.clock = Some(0.0);
        true
    }

    /// 지금 솟을 물결: (몇 마리, 그 가운데 털기 몇).
    pub fn due_wave(&mut self) -> Option<(usize, usize)> {
        let (at, n, raid) = *t::GUARD_WAVES.get(self.next_wave)?;
        if !self.live() || self.clock.unwrap_or(0.0) < at {
            return None;
        }
        self.next_wave += 1;
        Some((n, raid.min(n / 2)))
    }

    /// 털기 하나가 다 파헤쳤다: 버팀 −1.
    pub fn broke(&mut self) {
        self.sturdy = self.sturdy.saturating_sub(1);
        self.shaken = 0.0;
    }

    /// 시계를 돌리고 끝을 정한다. `alive`는 이 싸움의 살아 있는 적 수. 이번에 끝났으면 그 끝.
    pub fn advance(&mut self, dt: f32, alive: usize) -> Option<GuardEnd> {
        self.shaken += dt;
        let clock = self.clock.as_mut().filter(|_| self.end.is_none())?;
        *clock += dt;
        let end = if self.sturdy == 0 {
            GuardEnd::Lost
        } else if *clock >= t::GUARD_TIME || (self.next_wave >= t::GUARD_WAVES.len() && alive == 0)
        {
            GuardEnd::Held
        } else {
            return None;
        };
        self.end = Some(end);
        Some(end)
    }
}

/// 지키기 싸움의 적 하나의 차례(S4): 털기는 플레이어가 아니라 지킬 것으로 걷고, 닿으면 파헤친다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Raid {
    /// 지킬 것으로 걷는다.
    Walk,
    /// 파헤치는 자리가 다 찼다 — 둘레를 돌며 기다린다.
    Circle,
    /// 파헤친다(지난 초). `RAID_DIG`에 다 차면 버팀 −1.
    Dig(f32),
    /// 다 파헤치고 물러난다(남은 초).
    Back(f32),
    /// 맞았다 — 플레이어를 노린다(남은 초). 보통 적처럼 싸운다.
    Angry(f32),
}

/// 지키기 싸움에 든 적(`Enemy::raid`). `raids`가 거짓이면 보통 적처럼 플레이어와 싸운다(이 싸움의 수로만 센다).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Raider {
    pub raids: bool,
    pub phase: Raid,
    /// 지난 틱의 체력 — 줄었으면 맞은 것(끊기).
    hp: i32,
}

impl Raider {
    pub fn new(raids: bool, hp: i32) -> Self {
        Raider {
            raids,
            phase: Raid::Walk,
            hp,
        }
    }

    /// 한 틱. `dist`는 지킬 것까지, `may_dig`는 파헤치는 자리가 남았나(`RAID_DIGGERS`).
    /// 다 파헤쳤으면(버팀 −1) 참.
    pub fn step(&mut self, hp: i32, dist: f32, may_dig: bool, dt: f32) -> bool {
        let hit = hp < self.hp;
        self.hp = hp;
        if !self.raids {
            return false;
        }
        if hit {
            self.phase = Raid::Angry(t::RAID_ANGRY);
            return false;
        }
        self.phase = match self.phase {
            Raid::Walk if dist <= t::RAID_REACH && may_dig => Raid::Dig(0.0),
            Raid::Walk if dist <= t::RAID_ORBIT_R && !may_dig => Raid::Circle,
            Raid::Circle if may_dig => Raid::Walk,
            // 맞지 않고 밀려났다(바람·밀치기): 다시 걸어온다. 찬 것은 버린다.
            Raid::Dig(_) if dist > t::RAID_REACH * 1.5 => Raid::Walk,
            Raid::Dig(k) if k + dt >= t::RAID_DIG => {
                self.phase = Raid::Back(t::RAID_BACK);
                return true;
            }
            Raid::Dig(k) => Raid::Dig(k + dt),
            Raid::Back(k) | Raid::Angry(k) if k - dt <= 0.0 => Raid::Walk,
            Raid::Back(k) => Raid::Back(k - dt),
            Raid::Angry(k) => Raid::Angry(k - dt),
            p => p,
        };
        false
    }

    /// 파헤치는 중이면 진행(0..1).
    pub fn digging(&self) -> Option<f32> {
        match self.phase {
            Raid::Dig(k) if self.raids => Some((k / t::RAID_DIG).clamp(0.0, 1.0)),
            _ => None,
        }
    }

    /// 이번 틱에 걸을 쪽(적의 `trail` — 길이가 걸음 배율). `None`이면 보통 적처럼 플레이어를 노린다.
    /// `pace`는 `RAID_SPEED` 걸음을 그 적의 걸음으로 나눈 값.
    pub fn steer(&self, pos: Vec2, at: Vec2, pace: f32) -> Option<Vec2> {
        if !self.raids {
            return None;
        }
        let d = pos - at;
        let dist = d.length();
        let out = if dist > 1e-3 {
            d / dist
        } else {
            vec2(1.0, 0.0)
        };
        Some(match self.phase {
            Raid::Angry(_) => return None,
            Raid::Dig(_) => Vec2::ZERO,
            Raid::Back(_) => out * pace,
            Raid::Walk => -out * pace,
            // 둘레를 돈다: 옆으로 걷되 `RAID_ORBIT_R`에서 멀어지면 바로잡는다.
            Raid::Circle => {
                let side = vec2(-out.y, out.x);
                let fix = (t::RAID_ORBIT_R - dist) / t::RAID_ORBIT_R;
                (side + out * fix * 2.0).normalize_or_zero() * pace
            }
        })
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
            // 높이 층이 비면 온 지역이 들판 높이(길머리처럼 평지).
            if !r.levels.is_empty() {
                assert_eq!(r.rows.len(), r.levels.len(), "지역 {k}: 줄 수");
            }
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
                    }
                    if matches!(ch, 'w' | '@') {
                        assert_eq!(h.level(cell_center(x, y)), 0, "풀·바람은 들판에");
                    }
                }
            }
        }
    }

    #[test]
    fn stork_gust_is_broken_by_standing_grass_and_lying_branches() {
        let mut g = Grass::parse(&["......", "..ww..", "..ww..", "......"]).unwrap();
        let right = vec2(1.0, 0.0);
        // 풀 무더기 오른쪽 곁: 바람이 오른쪽으로 불면 풀 뒤(바람 아래)다.
        let lee = cell_center(4, 1);
        assert!(sheltered(lee, right, Some(&g), &[]));
        // 왼쪽 곁은 바람 위 — 막아 줄 것이 없다.
        assert!(!sheltered(cell_center(0, 1), right, Some(&g), &[]));
        // 누운 풀은 막지 못한다.
        g.flatten(cell_center(2, 1));
        assert!(!sheltered(lee, right, Some(&g), &[]));
        // 가지는 땅에 닿은 뒤에만, 남는 동안만 막는다.
        let open = cell_center(5, 3);
        let mut b = Branch::new(open - right * 14.0);
        assert!(!sheltered(open, right, None, &[b]));
        b.time = t::STORK_BRANCH_FALL;
        assert!(b.lying() && sheltered(open, right, None, &[b]));
        b.time = t::STORK_BRANCH_FALL + t::STORK_BRANCH_KEEP;
        assert!(b.gone() && !sheltered(open, right, None, &[b]));
    }

    #[test]
    fn roused_stork_lays_the_nearest_clump_for_good() {
        let mut g = Grass::parse(&["ww....ww", "ww....ww"]).unwrap();
        let at = g.lay_nearest(cell_center(7, 0)).unwrap();
        assert!(at.x > cell_center(4, 0).x, "가까운 무더기");
        g.tick(1000.0);
        assert!(!g.standing(cell_center(7, 1)), "다시 일어서지 않는다");
        assert!(g.standing(cell_center(0, 0)), "먼 무더기는 그대로");
        g.lay_nearest(cell_center(7, 0));
        assert!(!g.standing(cell_center(0, 0)));
        assert!(g.lay_nearest(cell_center(0, 0)).is_none());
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

    /// 보이는 적의 제 자리: 멀리 끌려가 5초면 돌아가고, 닿으면 잔다. 돌아가다 맞으면 다시 싸운다.
    #[test]
    fn leashed_enemy_walks_home_and_sleeps() {
        let nest = vec2(0.0, 0.0);
        let mut l = Leash::new(nest, 3);
        let far = vec2(t::LEASH_R + 10.0, 0.0);
        assert_eq!(
            l.step(vec2(40.0, 0.0), 3, 1.0),
            LeashStep::Stay,
            "가까우면 그대로"
        );
        let mut n = 0;
        while l.step(far, 3, t::TICK_DT) == LeashStep::Stay {
            n += 1;
            assert!(n < 1000);
        }
        assert!(
            (n as f32 * t::TICK_DT - t::LEASH_TIME).abs() < 0.05,
            "{n}틱"
        );
        assert!(matches!(l.step(far, 3, t::TICK_DT), LeashStep::Walk(d) if d.x < 0.0));
        // 맞으면 다시 싸운다.
        assert_eq!(l.step(far, 2, t::TICK_DT), LeashStep::Stay);
        assert!(!l.going);
        l.going = true;
        assert_eq!(l.step(vec2(2.0, 0.0), 2, t::TICK_DT), LeashStep::Home);
        assert!(!l.going);
        // 막혀서 가까워지지 못하면 파고 돌아간다.
        let mut l = Leash::new(nest, 3);
        l.going = true;
        let mut last = LeashStep::Stay;
        for _ in 0..((t::LEASH_STUCK + 0.2) / t::TICK_DT) as usize {
            last = l.step(far, 3, t::TICK_DT);
            if last == LeashStep::Dig {
                break;
            }
        }
        assert_eq!(last, LeashStep::Dig);
    }

    /// 지키기의 시계: 다가가야 시작하고, 물결은 제 시각에 하나씩(털기는 절반까지), 버팀 0이면 지고, 시간을 버티면 이긴다.
    #[test]
    fn guard_starts_near_spawns_waves_and_ends() {
        let at = vec2(100.0, 100.0);
        let mut g = Guard::new(at);
        assert!(
            !g.begin(at + vec2(t::GUARD_START_R + 1.0, 0.0)),
            "멀면 아직"
        );
        assert!(g.due_wave().is_none(), "시작 전에는 물결이 없다");
        assert!(g.begin(at + vec2(t::GUARD_START_R - 1.0, 0.0)));
        assert!(!g.begin(at), "한 번만");
        let mut waves = Vec::new();
        let mut end = None;
        for _ in 0..((t::GUARD_TIME + 1.0) / t::TICK_DT) as usize {
            while let Some(w) = g.due_wave() {
                assert!(w.1 * 2 <= w.0, "털기는 절반까지 {w:?}");
                waves.push(w);
            }
            if let Some(e) = g.advance(t::TICK_DT, 1) {
                end = Some(e);
                break;
            }
        }
        assert_eq!(waves.len(), t::GUARD_WAVES.len());
        assert_eq!(end, Some(GuardEnd::Held), "버텼다");
        assert!(
            !g.live() && g.advance(t::TICK_DT, 1).is_none(),
            "끝난 뒤는 그대로"
        );

        let mut g = Guard::new(at);
        g.begin(at);
        for _ in 0..t::GUARD_STURDY {
            assert!(g.advance(t::TICK_DT, 3).is_none());
            g.broke();
        }
        assert_eq!(g.advance(t::TICK_DT, 3), Some(GuardEnd::Lost), "털렸다");

        let mut g = Guard::new(at);
        g.begin(at);
        g.next_wave = t::GUARD_WAVES.len();
        assert_eq!(g.advance(t::TICK_DT, 0), Some(GuardEnd::Held), "다 잡았다");
    }

    /// 털기 하나: 걸어와 파헤치고(다 차면 버팀 −1 → 물러났다 다시), 자리가 차면 둘레를 돌고, 맞으면 플레이어를 노린다.
    #[test]
    fn raider_walks_digs_backs_off_and_turns_when_hit() {
        let at = vec2(0.0, 0.0);
        let mut r = Raider::new(true, 3);
        let far = vec2(60.0, 0.0);
        let s = r.steer(far, at, 0.5).unwrap();
        assert!(
            s.x < 0.0 && (s.length() - 0.5).abs() < 1e-4,
            "지킬 것 쪽으로, 느리게"
        );
        assert!(!r.step(3, 60.0, true, t::TICK_DT));
        assert_eq!(r.phase, Raid::Walk);
        assert!(!r.step(3, t::RAID_REACH - 1.0, true, t::TICK_DT));
        assert!(r.digging().is_some());
        assert_eq!(r.steer(vec2(10.0, 0.0), at, 0.5), Some(Vec2::ZERO), "선다");
        let mut broke = 0;
        for _ in 0..(t::RAID_DIG / t::TICK_DT) as usize + 2 {
            broke += r.step(3, 10.0, true, t::TICK_DT) as usize;
        }
        assert_eq!(broke, 1, "한 번 다 차면 한 칸");
        assert!(matches!(r.phase, Raid::Back(_)));
        assert!(
            r.steer(vec2(10.0, 0.0), at, 0.5).unwrap().x > 0.0,
            "물러난다"
        );
        for _ in 0..(t::RAID_BACK / t::TICK_DT) as usize + 2 {
            r.step(3, 20.0, true, t::TICK_DT);
        }
        assert_eq!(r.phase, Raid::Walk, "다시 온다");

        // 자리가 찼다: 둘레를 돈다 — 옆으로.
        assert!(!r.step(3, t::RAID_ORBIT_R - 1.0, false, t::TICK_DT));
        assert_eq!(r.phase, Raid::Circle);
        let c = r.steer(vec2(t::RAID_ORBIT_R, 0.0), at, 1.0).unwrap();
        assert!(c.y.abs() > c.x.abs(), "옆으로 {c:?}");
        r.step(3, t::RAID_ORBIT_R, true, t::TICK_DT);
        assert_eq!(r.phase, Raid::Walk, "자리가 나면 간다");

        // 파헤치다 맞으면 끊긴다.
        r.step(3, 1.0, true, t::TICK_DT);
        assert!(r.digging().is_some());
        r.step(2, 1.0, true, t::TICK_DT);
        assert!(matches!(r.phase, Raid::Angry(_)) && r.digging().is_none());
        assert_eq!(r.steer(vec2(1.0, 0.0), at, 1.0), None, "플레이어를 노린다");

        // 털기가 아닌 적은 늘 보통 적이다.
        let mut f = Raider::new(false, 3);
        assert!(!f.step(3, 0.0, true, t::TICK_DT));
        assert_eq!(f.steer(vec2(1.0, 0.0), at, 1.0), None);
    }
}
