//! 타일 격자와 ASCII 지도(docs/decisions/0019). 필드는 손으로 그린 ASCII, 던전은 생성기가 같은 격자를 채운다.
//!
//! 칸 16px. 글자:
//!   `#` 벽(벼랑)  `.` 바닥  `T` 그루터기  `R` 바위  `D` 던전 입구  `U` 출구(위로)  `S` 저장 지점  `+` 문
//!   `P` 시작 위치  `o` 스폰 지점(튜토리얼)  적: `c` 들쥐  `m` 생쥐 떼  `r` 시궁쥐  `s` 다람쥐  `q` 청설모  `B` 들쥐 대장(보스)
//!   쉼터(docs/decisions/0030): `G` 뿌리 길(길 지도)  `F` 모닥불  `k` 가게 좌판  `K` 포포 자리  `b` 보리 자리  `M` 빈 자리(통나무)
//!   마을(docs/decisions/0045): `Y` 큰 나무(벽) `H` 누룩 할매 자리 `1`~`9`·`u`·`h`·`p` 꾸미기 자리(0269 `village::EXTRA_SLOTS`) `W` 물웅덩이 `d` 도토 자리 `g` 콩이 자리(0054) `X` 실 고리(0055) `j` 토끼풀 가족 자리(0165) · 쉼터 `z` 수수 자리(0053)
//!   (마커 칸은 바닥, `Y`만 벽)

use macroquad::prelude::*;

use crate::enemy::Kind;
use crate::room::{Prop, PropKind};

pub const TILE: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Floor,
    Wall,
    /// 던전 방의 문. 잠기면 벽처럼 막는다(Room::set_doors_locked).
    Door,
    /// 필드의 굴 입구 → 던전.
    Entrance,
    /// 던전에서 필드로 올라가는 구멍.
    Exit,
    /// 저장 지점(빛나는 버섯 고리). 닿으면 다시 시작할 곳이 된다.
    Save,
    /// 쉼터의 뿌리 길: 곁에서 확인하면 길 지도가 열린다(밟아도 바닥).
    Gate,
}

#[derive(Debug, Clone)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    cells: Vec<Cell>,
    wall_key: std::sync::OnceLock<u64>,
}

impl Grid {
    pub fn filled(w: usize, h: usize, c: Cell) -> Self {
        Self {
            w,
            h,
            cells: vec![c; w * h],
            wall_key: std::sync::OnceLock::new(),
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        self.cells[y * self.w + x]
    }

    /// 범위 밖은 벽.
    pub fn get_i(&self, x: i32, y: i32) -> Cell {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            Cell::Wall
        } else {
            self.get(x as usize, y as usize)
        }
    }

    pub fn set(&mut self, x: usize, y: usize, c: Cell) {
        if x < self.w && y < self.h {
            let cell = &mut self.cells[y * self.w + x];
            if (*cell == Cell::Wall) != (c == Cell::Wall) {
                self.wall_key.take();
            }
            *cell = c;
        }
    }

    /// 굽는 바닥에는 벽만 들어간다. 문·출구·저장점은 따로 그리므로 벽이 바뀔 때만 다시 센다.
    pub fn wall_key(&self) -> u64 {
        *self.wall_key.get_or_init(|| {
            self.cells.iter().fold(0xcbf2_9ce4_8422_2325, |h, cell| {
                (h ^ u64::from(*cell == Cell::Wall)).wrapping_mul(0x0000_0100_0000_01B3)
            })
        })
    }

    /// 이 종류의 칸 가운데 위치들.
    pub fn find(&self, c: Cell) -> Vec<Vec2> {
        let mut out = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y) == c {
                    out.push(cell_center(x, y));
                }
            }
        }
        out
    }
}

pub fn cell_center(x: usize, y: usize) -> Vec2 {
    vec2((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE)
}

/// ASCII 지도를 읽은 결과.
pub struct Parsed {
    pub grid: Grid,
    pub props: Vec<Prop>,
    pub start: Vec2,
    pub spawn_points: Vec<Vec2>,
    pub enemies: Vec<(Kind, Vec2)>,
    /// 이웃·마을 자리 표시(`K` `b` `M` `H` `Y` `1`~`6`)와 그 칸 가운데.
    pub marks: Vec<(char, Vec2)>,
}

/// 줄 길이가 다르면 짧은 줄은 벽으로 채운다.
pub fn parse(rows: &[&str]) -> Parsed {
    let h = rows.len();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut grid = Grid::filled(w, h, Cell::Wall);
    let mut props = Vec::new();
    let mut start = cell_center(1, 1);
    let mut spawn_points = Vec::new();
    let mut enemies = Vec::new();
    let mut marks = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let at = cell_center(x, y);
            let rect = Rect::new(x as f32 * TILE, y as f32 * TILE, TILE, TILE);
            let cell = match ch {
                '#' => Cell::Wall,
                'D' => Cell::Entrance,
                'U' => Cell::Exit,
                'S' => Cell::Save,
                '+' => Cell::Door,
                'G' => Cell::Gate,
                'Y' => Cell::Wall,
                _ => Cell::Floor,
            };
            grid.set(x, y, cell);
            match ch {
                'T' => props.push(Prop {
                    rect,
                    kind: PropKind::Stump,
                }),
                'R' => props.push(Prop {
                    rect,
                    kind: PropKind::Rock,
                }),
                'P' => start = at,
                'o' => spawn_points.push(at),
                'c' => enemies.push((Kind::FieldMouse, at)),
                'm' => enemies.push((Kind::HouseMouse, at)),
                'a' => enemies.push((Kind::Ant, at)),
                // 2장 언덕 잡몹(M4-3): 풍뎅이 `e` · 작은 거미 `i`(곁에 줄 셋) · 호박벌 `l`(이 자리의 꽃 둘레를 돈다).
                'e' => enemies.push((Kind::Beetle, at)),
                'i' => enemies.push((Kind::Spider, at)),
                'l' => enemies.push((Kind::Bumblebee, at)),
                // 2장 물가 숲 잡몹(M5-3): 물방개 `;` — 그 칸은 얕은 물이다(`wild::DIVER_MARK`).
                ';' => enemies.push((Kind::DivingBeetle, at)),
                'r' => enemies.push((Kind::SewerRat, at)),
                's' => enemies.push((Kind::Chipmunk, at)),
                'q' => enemies.push((Kind::RedSquirrel, at)),
                'B' => enemies.push((Kind::Chief, at)),
                'F' | 'k' | 'M' => props.push(Prop {
                    rect,
                    kind: match ch {
                        'F' => PropKind::Campfire,
                        'k' => PropKind::Stall,
                        _ => PropKind::Seat,
                    },
                }),
                _ => {}
            }
            if matches!(
                ch,
                'K' | 'b'
                    | 'M'
                    | 'H'
                    | 'Y'
                    | 'W'
                    | 'd'
                    | 'g'
                    | 'j'
                    | 'n'
                    | 'z'
                    | 'X'
                    | '*'
                    | 'u'
                    | 'h'
                    | 'p'
                    | 'f'
                    // 2장 들판의 사람·읽을 것(0342, `lore.rs`).
                    | 'L'
                    | 'O'
                    // 둥지 어귀(바람 고리 한가운데)에서 기다리는 모모(0347).
                    | 'Q'
                    // 외나무 마루(0349): 황새 · 둥지 곁 · 지켜보는 라미.
                    | '!'
                    | '&'
                    | 'J'
                    // 바람 아래의 표지 돌 · 길머리의 보리·모모·라미·판자(0351).
                    | 'N'
                    | 'A'
                    | 'C'
                    | 'Z'
                    | 'E'
                    | 'V'
                    // 고르는 일(0354): 라미의 표시 막대 · 큰 풀 속의 방울.
                    | 'I'
                    | 't'
                    | 'x'
                    | 'y'
                    // 물가 숲 둑 밑의 걸린 가지 더미(M5-2).
                    | '?'
                    // 섬의 솟는 구멍(0366, `wild::SEEP_MARK`).
                    | '0'..='9'
            ) {
                marks.push((ch, at));
            }
        }
    }
    Parsed {
        grid,
        props,
        start,
        spawn_points,
        enemies,
        marks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cells_markers_and_props() {
        let p = parse(&["#####", "#P.c#", "#oTD#", "#####"]);
        assert_eq!((p.grid.w, p.grid.h), (5, 4));
        assert_eq!(p.grid.get(0, 0), Cell::Wall);
        assert_eq!(p.grid.get(3, 2), Cell::Entrance);
        assert_eq!(p.grid.get(2, 2), Cell::Floor, "소품 칸은 바닥 + 소품");
        assert_eq!(p.props.len(), 1);
        assert_eq!(p.start, cell_center(1, 1));
        assert_eq!(p.enemies.len(), 1);
        assert_eq!(p.spawn_points.len(), 1);
        assert_eq!(p.grid.get_i(-1, 0), Cell::Wall);
    }
}
