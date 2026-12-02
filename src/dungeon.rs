//! 절차적 던전(docs/decisions/0019). 필드의 굴 입구로 들어갈 때마다 시드로 새로 만든다.
//!
//! - 방 = 20×12칸(320×192, 화면 하나 + 위아래 6px). 5×5 칸에 방을 붙여 놓은 큰 격자 하나가 던전 전체.
//!   카메라는 지금 방 안에만 머물고, 문을 지나면 옆 방으로 미끄러진다(밀기 전환).
//! - 방 그래프: 시작방에서 무작위로 가지를 뻗는다(나무) + 고리 하나. 시작에서 가장 먼 방 = 보스,
//!   막다른 방 하나 = 보물(장신구 상자), 다른 막다른 방 = 휴식(산딸기). 나머지는 전투.
//! - 넓은 방(0244): 이어진 싸움방 둘을 하나로(가로 2칸·세로 2칸). 사이 벽을 터서 카메라가 그 안을 따라 움직인다.
//! - 방 지형(0244): 싸움방마다 `Layout`(굴 그대로·뿌리 기둥·골짜기·돌밭) 하나.
//! - 전투방: 안으로 들어서면 문이 닫히고(Room::set_doors_locked), 다 잡으면 열린다. 보스방을 비우면 출구(U)와 뿌리 심장.
//! - 시작방에는 필드로 돌아가는 출구가 있다.
//!
//! 같은 시드 → 같은 던전(테스트·버그 재현).

use macroquad::prelude::*;

use crate::biome::Biome;
use crate::enemy::{Entry, Kind};
use crate::map::{cell_center, Cell, Grid};
use crate::room::{Prop, PropKind, Room};
use crate::tuning as t;

pub const ROOM_W: usize = 20;
pub const ROOM_H: usize = 12;
const GRID: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Start,
    Combat,
    Treasure,
    Rest,
    Boss,
    /// 통로(0318): 싸움 없는 굽은 길. 문 둘을 잇는다.
    Passage,
    /// 갈림길(0319): 끝방 너머의 작은 방. 다음 굴로 내려가는 구멍이 둘·셋 나 있다(`Dungeon::forks`).
    Fork,
}

/// 문 방향: 위, 오른쪽, 아래, 왼쪽.
pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// 문 하나의 자리(0317): 그 변을 따라 몇째 칸부터 몇 칸 — 위·아래 문은 x칸, 옆문은 y칸(방 칸). 맞닿은 두 방이 같은 값을 든다.
/// 예전에는 모든 문이 변 한가운데 두 칸이었다(`Gate::mid`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub at: u8,
    pub len: u8,
}

impl Gate {
    /// 변 한가운데의 두 칸 문.
    pub const fn mid(dir: usize) -> Self {
        Gate {
            at: if dir.is_multiple_of(2) { 9 } else { 6 },
            len: 2,
        }
    }

    /// 문이 차지하는 칸들(변을 따라).
    pub fn cells(self) -> std::ops::Range<usize> {
        self.at as usize..(self.at + self.len) as usize
    }

    /// 문 한가운데(변을 따라, px).
    pub fn center(self) -> f32 {
        (self.at as f32 + self.len as f32 / 2.0) * 16.0
    }
}

#[derive(Debug, Clone)]
pub struct DRoom {
    pub at: (i32, i32),
    pub kind: RoomKind,
    pub links: [bool; 4],
    /// 문의 자리(0317). `links`가 참인 방향만 뜻이 있다.
    pub gates: [Gate; 4],
    pub cleared: bool,
    pub visited: bool,
    /// 들어설 때 나오는 적(월드 좌표).
    pub enemies: Vec<(Kind, Vec2)>,
    /// 첫 적이 엘리트(실타래 칸의 끝방, 0147).
    pub elite: bool,
    /// 넓은 방(0244·0320)이면 벽을 튼 쪽들(`DIRS` 번호). 튼 벽으로 이어진 칸들은 함께 잠기고 함께 비워진다.
    pub hall: Hall,
    /// 싸움 짜임(0257): 다 잡기 · 물결 · 매복 · 버티기.
    pub encounter: Encounter,
    /// 뒤에 나오는 무리(0257): 물결이면 물결마다 한 줄, 버티기면 첫 줄이 솟아날 무리.
    pub reserve: Vec<Vec<(Kind, Vec2)>>,
    /// 처음 무리가 나타나는 방법(0257).
    pub entry: Entry,
    /// 비우면 나오는 곁방 보상(0257). 옆 방의 문 위 표지로 미리 보인다.
    pub bounty: Option<Bounty>,
    /// 방 지형(0244·0257).
    pub layout: Layout,
    /// 통로 방(0318)의 쉼 자리(가운데 굽이, 월드 px) — 처음 들어서면 여기에 반딧불이 떠 있다.
    pub nook: Option<Vec2>,
    /// 통로 방(0318)의 길(가운데 줄의 꺾이는 점들, 문턱에서 문턱까지, 월드 px) — 흙길이 이 줄을 따라 난다.
    pub trail: Vec<Vec2>,
    /// 잠기지 않는 싸움(0321): 들어서도 문이 안 잠기고, 이 방의 적은 문을 넘어 쫓아온다(`Enemy::home`).
    pub open: bool,
    /// 열린 싸움방의 적이 깨어났다(런타임). 이 방의 적이 다 쓰러지면 `cleared`.
    pub woke: bool,
}

/// 방의 싸움 짜임(0257, 사장 "방들이 너무 반복되는 느낌"): 늘 "들어서면 잠기고 다 잡으면 열림"이던 것을 넷으로.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encounter {
    /// 다 잡기(예전 그대로).
    Clear,
    /// 물결: 남은 적이 `WAVE_NEXT_AT` 아래로 줄면 다음 무리가 땅에서 솟는다.
    Waves,
    /// 매복: 빈 방처럼 보이다가 가운데쯤 오면 잠기고 둘레에서 떨어진다.
    Ambush,
    /// 버티기: `HOLD_TIME` 동안 무리가 계속 솟는다. 시간이 다 되면 남은 것은 무너지는 흙에 흩어진다.
    Hold,
}

/// 곁방 보상(0257): 끝방이 아닌 싸움방에 — 옆 방에서 그 문 위 표지로 보인다(Hades의 문 보상).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bounty {
    Seeds,
    Glowbugs,
    Berry,
    /// 길 무기·장신구(없으면 반딧불). 버티기 방에서만.
    Gift,
}

/// 지도에서 방을 얼마나 아는가(0315).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    /// 지금 서 있는 칸. 넓은 방의 다른 칸들은 `Visited`고, 지도는 튼 벽(`Mark::hall`)을 따라 한 방으로 묶어 그린다.
    Here,
    Visited,
    /// 가 본 방의 문 너머 — 아직 들어가지 않았다.
    Glimpsed,
}

/// 지도의 방 한 칸(`Dungeon::chart`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    pub at: (i32, i32),
    pub known: Known,
    /// 방 종류. 안 가 본 방은 모른다.
    pub kind: Option<RoomKind>,
    /// 아직 안 받은 곁방 보상과 센 방(물결·버티기)인지 — 문 앞 바닥 표지(0259)와 같은 것.
    pub bounty: Option<(Bounty, bool)>,
    /// 문(방향마다). 안 가 본 방의 문은 모른다 — 가 본 쪽에서 난 문만 그려진다.
    pub doors: [bool; 4],
    /// 문의 자리(0317) — 지도의 문 선도 그 자리에, 넓게 튼 문은 길게.
    pub gates: [Gate; 4],
    /// 넓은 방(0244·0320)의 튼 벽. 안 가 본 방은 모른다.
    pub hall: Hall,
}

/// 넓은 방(0244·0320): 이 칸이 어느 쪽 이웃과 벽을 통째로 텄는가(`DIRS` 번호마다). 둘짜리는 한 쪽, ㄱ자의 모서리 칸과
/// 2×2의 칸들은 두 쪽.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hall(pub [bool; 4]);

impl Hall {
    pub const NONE: Hall = Hall([false; 4]);

    /// 넓은 방의 한 칸인가.
    pub fn any(self) -> bool {
        self.0.iter().any(|b| *b)
    }

    /// `dir` 쪽 벽을 텄는가.
    pub fn to(self, dir: usize) -> bool {
        self.0[dir]
    }
}

pub const MID_GATES: [Gate; 4] = [Gate::mid(0), Gate::mid(1), Gate::mid(2), Gate::mid(3)];

impl DRoom {
    /// 아직 아무것도 정하지 않은 싸움방(자리·문은 부르는 쪽이 채운다).
    fn blank(&self) -> DRoom {
        DRoom {
            at: self.at,
            kind: RoomKind::Combat,
            links: [false; 4],
            gates: MID_GATES,
            cleared: false,
            visited: false,
            enemies: Vec::new(),
            elite: false,
            hall: Hall::NONE,
            encounter: Encounter::Clear,
            reserve: Vec::new(),
            entry: Entry::Wake,
            bounty: None,
            layout: Layout::Plain,
            nook: None,
            trail: Vec::new(),
            open: false,
            woke: false,
        }
    }

    /// 이 방의 월드 사각형.
    pub fn rect(&self) -> Rect {
        room_rect(self.at)
    }

    /// 문 `dir`의 문턱 한가운데(월드 px): 벽 줄의 안쪽 가장자리 — 바닥 표지·흙길·자동 조종이 여기서 잰다.
    pub fn door_pos(&self, dir: usize) -> Vec2 {
        let r = self.rect();
        let c = self.gates[dir].center();
        match dir {
            0 => vec2(r.x + c, r.y + 32.0),
            1 => vec2(r.right() - 16.0, r.y + c),
            2 => vec2(r.x + c, r.bottom() - 16.0),
            _ => vec2(r.x + 16.0, r.y + c),
        }
    }

    /// 문에서 가운데 십자 길까지의 접근로인가(방 칸, 0317). 방 모양·소품·덤불이 이 칸을 비운다.
    /// 넓은 방의 짝 쪽은 벽을 통째로 트니 따로 세지 않는다.
    pub fn approach(&self, x: usize, y: usize) -> bool {
        (0..4).any(|d| self.links[d] && !self.hall.to(d) && approach_cell(d, self.gates[d], x, y))
    }

    /// 장애물을 두지 않는 길: 가운데 십자 + 문 접근로 + 넓은 방 이음새.
    fn lane(&self, x: usize, y: usize) -> bool {
        passage_lane(x, y, self.hall) || self.approach(x, y)
    }

    /// 문이 닫히는 안쪽(벽에서 한 칸 들어온 곳). 여기 들어서면 잠근다.
    pub fn interior(&self) -> Rect {
        let r = self.rect();
        Rect::new(r.x + 24.0, r.y + 40.0, r.w - 48.0, r.h - 64.0)
    }
}

/// 문 `dir`(자리 `g`)에서 가운데 십자 길(가로 5~8줄·세로 8~11칸)에 닿기까지의 칸.
fn approach_cell(dir: usize, g: Gate, x: usize, y: usize) -> bool {
    match dir {
        0 => g.cells().contains(&x) && (2..=5).contains(&y),
        1 => g.cells().contains(&y) && (11..=18).contains(&x),
        2 => g.cells().contains(&x) && (8..=10).contains(&y),
        _ => g.cells().contains(&y) && (1..=8).contains(&x),
    }
}

pub fn room_rect(at: (i32, i32)) -> Rect {
    Rect::new(
        at.0 as f32 * ROOM_W as f32 * 16.0,
        at.1 as f32 * ROOM_H as f32 * 16.0,
        ROOM_W as f32 * 16.0,
        ROOM_H as f32 * 16.0,
    )
}

/// ㄱ자 방(0320)의 카메라: 화면(왼쪽 위 `p`, 크기 `view`)이 빈 모서리 칸 `notch`를 가로로 파고든 만큼 u와 세로로 파고든 만큼 v가
/// u/U + v/V ≤ 1 안에 머물게 한다(U·V = 경계 `b` 안에서 파고들 수 있는 끝). 두 팔의 끝에서는 화면이 그 칸에 묶이고(빈 칸이 안
/// 보인다), 모서리 칸을 비스듬히 지날 때만 빈 칸의 귀퉁이가 조금 보인다 — 카메라가 팔 사이에서 튀지 않고 이어진다.
pub fn skirt(p: Vec2, view: Vec2, b: Rect, notch: Rect) -> Vec2 {
    let right = notch.center().x > b.center().x;
    let below = notch.center().y > b.center().y;
    // (지금 파고든 만큼, 가장 많이 파고들 수 있는 만큼)
    let (u, um) = if right {
        (p.x + view.x - notch.x, b.right() - notch.x)
    } else {
        (notch.right() - p.x, notch.right() - b.x)
    };
    let (v, vm) = if below {
        (p.y + view.y - notch.y, b.bottom() - notch.y)
    } else {
        (notch.bottom() - p.y, notch.bottom() - b.y)
    };
    if um <= 0.0 || vm <= 0.0 || u <= 0.0 || v <= 0.0 || u / um + v / vm <= 1.0 {
        return p;
    }
    // 선분 (U, 0) — (0, V) 위의 가장 가까운 점.
    let (a, ab) = (vec2(um, 0.0), vec2(-um, vm));
    let k = ((vec2(u, v) - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    let q = a + ab * k;
    vec2(
        if right {
            q.x + notch.x - view.x
        } else {
            notch.right() - q.x
        },
        if below {
            q.y + notch.y - view.y
        } else {
            notch.bottom() - q.y
        },
    )
}

/// 월드 좌표 → 방 칸.
pub fn room_at(p: Vec2) -> (i32, i32) {
    (
        (p.x / (ROOM_W as f32 * 16.0)).floor() as i32,
        (p.y / (ROOM_H as f32 * 16.0)).floor() as i32,
    )
}

pub struct Dungeon {
    pub rooms: Vec<DRoom>,
    pub start: (i32, i32),
    pub depth: u32,
    pub goal: Goal,
    /// 보스방의 주인(있으면 무리 대신 혼자, 0046).
    pub boss: Option<Kind>,
    /// 갈림길 방(0319)의 구멍들(월드 px, 왼쪽부터 = 길 지도의 위 칸부터). 갈림길 방이 없으면 비어 있다.
    pub forks: Vec<Vec2>,
}

impl Dungeon {
    pub fn room(&self, at: (i32, i32)) -> Option<&DRoom> {
        self.rooms.iter().find(|r| r.at == at)
    }

    pub fn room_mut(&mut self, at: (i32, i32)) -> Option<&mut DRoom> {
        self.rooms.iter_mut().find(|r| r.at == at)
    }

    /// 이 구멍(월드 px)이 갈림길 방(0319)의 몇째 구멍인가. 갈림길 방의 구멍이 아니면(끝방의 하나뿐인 출구) 0.
    pub fn fork_index(&self, hole: Vec2) -> usize {
        self.forks
            .iter()
            .position(|f| (*f - hole).length() < 1.0)
            .unwrap_or(0)
    }

    /// 갈림길 방(0319)으로 가는 문턱(끝방 쪽, 월드 px). 갈림길 방이 없으면 None.
    pub fn fork_door(&self) -> Option<Vec2> {
        let fork = self.rooms.iter().find(|r| r.kind == RoomKind::Fork)?;
        let back = (0..4).find(|&k| fork.links[k])?;
        let end = self.room((fork.at.0 + DIRS[back].0, fork.at.1 + DIRS[back].1))?;
        Some(end.door_pos((back + 2) % 4))
    }

    /// 넓은 방(0244·0320)을 이루는 칸들: 이 칸부터 튼 벽을 따라. 넓은 방이 아니면 이 칸 하나.
    pub fn group(&self, at: (i32, i32)) -> Vec<(i32, i32)> {
        let mut cells = vec![at];
        let mut k = 0;
        while k < cells.len() {
            let c = cells[k];
            k += 1;
            let Some(r) = self.room(c) else { continue };
            for (d, (dx, dy)) in DIRS.iter().enumerate() {
                let next = (c.0 + dx, c.1 + dy);
                if r.hall.to(d) && !cells.contains(&next) {
                    cells.push(next);
                }
            }
        }
        cells
    }

    /// 이 방이 차지하는 월드 사각형(넓은 방이면 칸들을 다 감싼 것). 카메라가 이 안에 머문다. ㄱ자 방은 빈 모서리 칸까지
    /// 감싸니 `notch`를 같이 본다.
    pub fn area(&self, at: (i32, i32)) -> Rect {
        self.group(at)
            .into_iter()
            .map(room_rect)
            .reduce(|a, b| a.combine_with(b))
            .unwrap_or_else(|| room_rect(at))
    }

    /// ㄱ자 방(세 칸, 0320)이 감싼 사각형에서 비어 있는 모서리 칸(월드 사각형). 다른 모양이면 None.
    pub fn notch(&self, at: (i32, i32)) -> Option<Rect> {
        let cells = self.group(at);
        if cells.len() != 3 {
            return None;
        }
        let (x0, y0) = (
            cells.iter().map(|c| c.0).min()?,
            cells.iter().map(|c| c.1).min()?,
        );
        (0..2)
            .flat_map(|dy| (0..2).map(move |dx| (x0 + dx, y0 + dy)))
            .find(|c| !cells.contains(c))
            .map(room_rect)
    }

    /// 열린 싸움(0321)이 벌어지고 있나: 깨어났는데 아직 다 쓰러지지 않은 열린 싸움방이 있다 — 적이 문을 넘어 쫓아오는 중.
    pub fn chasing(&self) -> bool {
        self.rooms.iter().any(|r| r.open && r.woke && !r.cleared)
    }

    /// 떨어진 것이 머무는 사각형(`p`가 있는 칸에서): 넓은 방이면 감싼 사각형, ㄱ자 방은 그 칸과 벽을 튼 이웃 하나까지 —
    /// 빈 모서리 칸으로 굴러가지 않게.
    pub fn hold(&self, p: Vec2) -> Rect {
        let at = room_at(p);
        if self.notch(at).is_none() {
            return self.area(at);
        }
        let mate = self
            .room(at)
            .and_then(|r| (0..4).find(|&d| r.hall.to(d)))
            .map(|d| room_rect((at.0 + DIRS[d].0, at.1 + DIRS[d].1)));
        match mate {
            Some(m) => room_rect(at).combine_with(m),
            None => room_rect(at),
        }
    }

    /// 싸움 밖의 카메라가 머무는 곳(0313): 방의 사각형을 **문이 난 쪽으로만** 조금 넓힌 것 — 문에 다가가면 벽 너머의 다음 방이
    /// 미리 보인다. 문이 없는 쪽은 넓히지 않는다(벽만 화면에 차지 않게). 넓은 방은 칸들의 문을 합쳐서, 칸 사이의 튼 벽은 뺀다.
    pub fn peek_area(&self, at: (i32, i32)) -> Rect {
        let cells = self.group(at);
        let mut open = [false; 4];
        for cell in &cells {
            let Some(r) = self.room(*cell) else { continue };
            for (d, linked) in r.links.iter().enumerate() {
                let next = (cell.0 + DIRS[d].0, cell.1 + DIRS[d].1);
                if *linked && !cells.contains(&next) {
                    open[d] = true;
                }
            }
        }
        let side = |d: usize, by: f32| if open[d] { by } else { 0.0 };
        let (up, right) = (side(0, t::PEEK_Y), side(1, t::PEEK_X));
        let (down, left) = (side(2, t::PEEK_Y), side(3, t::PEEK_X));
        let a = self.area(at);
        Rect::new(a.x - left, a.y - up, a.w + left + right, a.h + up + down)
    }

    /// 잠그는 안쪽에 `p`가 있는가: 방의 안쪽(벽에서 한 칸 들어온 곳), 넓은 방이면 칸마다의 안쪽과 튼 벽 자리까지.
    pub fn inside(&self, at: (i32, i32), p: Vec2) -> bool {
        self.group(at).into_iter().any(|c| {
            let Some(r) = self.room(c) else { return false };
            r.interior().contains(p)
                || (0..4).any(|d| {
                    r.hall.to(d)
                        && self
                            .room((c.0 + DIRS[d].0, c.1 + DIRS[d].1))
                            .is_some_and(|q| r.interior().combine_with(q.interior()).contains(p))
                })
        })
    }

    /// 지도에 그릴 방들(0315): 화면 미니맵과 일시정지 지도 탭이 같은 모델을 본다. 가 본 방 + **가 본 방의 문 너머 방**(윤곽).
    /// 문 너머 방에 대해 아는 것은 문 앞 바닥 표지가 말해 주는 것(비우면 나오는 것·센 방인지)뿐 — 방 종류와 그 방의 다른 문은
    /// 들어가 봐야 안다. 순서는 방 목록 그대로(같은 굴 = 같은 지도).
    pub fn chart(&self, here: (i32, i32)) -> Vec<Mark> {
        let glimpsed = |r: &DRoom| {
            DIRS.iter().enumerate().any(|(k, (dx, dy))| {
                r.links[k]
                    && self
                        .room((r.at.0 + dx, r.at.1 + dy))
                        .is_some_and(|n| n.visited)
            })
        };
        self.rooms
            .iter()
            .filter_map(|r| {
                let known = if r.at == here {
                    Known::Here
                } else if r.visited {
                    Known::Visited
                } else if glimpsed(r) {
                    Known::Glimpsed
                } else {
                    return None;
                };
                let seen = known != Known::Glimpsed;
                Some(Mark {
                    at: r.at,
                    known,
                    kind: seen.then_some(r.kind),
                    bounty: r
                        .bounty
                        .filter(|_| !r.cleared)
                        .map(|b| (b, matches!(r.encounter, Encounter::Waves | Encounter::Hold))),
                    doors: if seen { r.links } else { [false; 4] },
                    gates: r.gates,
                    hall: if seen { r.hall } else { Hall::NONE },
                })
            })
            .collect()
    }

    /// 시작방에서 처음 서는 곳(출구 아래).
    pub fn start_pos(&self) -> Vec2 {
        let r = room_rect(self.start);
        vec2(r.center().x, r.y + 8.5 * 16.0)
    }
}

/// 작은 결정적 난수(xorshift). 전역 rand와 섞이지 않게.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1) ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    /// 0..1.
    pub fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
    pub fn chance(&mut self, p: f32) -> bool {
        (self.next() % 10_000) as f32 / 10_000.0 < p
    }
}

/// 끝방(시작에서 가장 먼 방)이 무엇인가. 끝방을 마치면 출구(U)가 열린다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// 보스방: 큰 무리 + 뿌리 심장 + 씨앗.
    Boss,
    /// 끝 무리: 다 잡으면 씨앗 한 줌(길 지도의 굴·둥지).
    Pack,
    /// 상자방이 끝(저장고). 출구는 처음부터.
    Treasure,
    /// 샘(쉼방)이 끝. 싸움 없이 체력을 채운다. 출구는 처음부터.
    Spring,
}

/// 굴 모양(길 지도의 칸 종류가 정한다, route.rs).
#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub depth: u32,
    /// 방 수(시작방 포함).
    pub rooms: usize,
    pub goal: Goal,
    /// 막다른 방 하나를 보물방으로.
    pub treasure: bool,
    /// 막다른 방 하나를 쉼방으로.
    pub rest: bool,
    /// 적 뽑기에 더하는 깊이(둥지 = 센 무리).
    pub tough: u32,
    /// 시작방에 돌아가는 출구(필드에서 들어온 던전만).
    pub start_exit: bool,
    /// 보스방에 무리 대신 이 보스 혼자(첫 길의 모모, 0046).
    pub boss: Option<Kind>,
    /// 적 뽑기 표를 고르는 지대(0146). 굴을 지을 때 장소가 정한다. 장애물도 정한다(0147).
    pub biome: Biome,
    /// 끝방에 엘리트 하나 + 졸개 둘(실타래 칸, 0147).
    pub elite: bool,
    /// 넓은 방(이어진 싸움방 둘을 하나로, 0244)을 몇 개까지.
    pub halls: usize,
    /// 넓은 방을 ㄱ자(세 칸)·큰 방(2×2)으로 키워도 되는가(0320). 곁의 빈 칸을 덧붙이니 방 배치와 싸움 수는 그대로다.
    pub sprawl: bool,
    /// 통로 방(0318)을 몇 개까지. 싸움방 수는 그대로다(통로가 된 만큼 싸움방을 하나 더 뻗는다).
    pub passages: usize,
    /// 다음에 고를 굴이 몇인가(0319, 길 지도의 칸이 정한다). 둘 넘으면 끝방 너머에 갈림길 방을 붙이고 그 수만큼 구멍을 낸다.
    /// 하나면 끝방의 출구가 곧 그 굴로 가는 구멍이다. 0 = 길이 아닌 굴.
    pub forks: usize,
    /// 잠기지 않는 싸움방(0321)을 몇 개까지(자리마다 `OPEN_ROOM_CHANCE`). 다 잡기 싸움방 가운데서 고른다 — 방의 적·보상은 그대로다.
    pub open: usize,
}

impl Params {
    pub fn new(depth: u32) -> Self {
        Self {
            depth,
            rooms: 4,
            goal: Goal::Pack,
            treasure: false,
            rest: false,
            tough: 0,
            start_exit: false,
            boss: None,
            biome: Biome::Meadow,
            elite: false,
            halls: 0,
            sprawl: false,
            passages: 0,
            forks: 0,
            open: 0,
        }
    }

    /// 필드의 굴 입구로 들어가는 예전 던전(개발 시나리오 "던전 바로").
    pub fn classic(depth: u32) -> Self {
        Self {
            rooms: 7 + depth.min(3) as usize,
            goal: Goal::Boss,
            treasure: true,
            rest: true,
            start_exit: true,
            halls: 1,
            sprawl: true,
            passages: 2,
            open: 1,
            ..Self::new(depth)
        }
    }
}

/// 던전 하나를 만든다: (던전 상태, 그 격자로 지은 Room).
pub fn generate(seed: u64, prm: &Params) -> (Dungeon, Room) {
    let mut rng = Rng::new(seed);
    let start = (GRID / 2, GRID - 1);
    let depth = prm.depth;
    let target = prm.rooms.max(2);
    let mut rooms: Vec<DRoom> = vec![DRoom {
        at: start,
        kind: RoomKind::Start,
        links: [false; 4],
        gates: MID_GATES,
        cleared: true,
        visited: true,
        enemies: Vec::new(),
        elite: false,
        hall: Hall::NONE,
        encounter: Encounter::Clear,
        reserve: Vec::new(),
        entry: Entry::Wake,
        bounty: None,
        layout: Layout::Plain,
        nook: None,
        trail: Vec::new(),
        open: false,
        woke: false,
    }];
    // 가지 뻗기
    let mut guard = 0;
    while rooms.len() < target && guard < 1000 {
        guard += 1;
        let i = rng.below(rooms.len() as u64) as usize;
        let d = rng.below(4) as usize;
        let (dx, dy) = DIRS[d];
        let at = (rooms[i].at.0 + dx, rooms[i].at.1 + dy);
        if at.0 < 0 || at.1 < 0 || at.0 >= GRID || at.1 >= GRID || rooms.iter().any(|r| r.at == at)
        {
            continue;
        }
        rooms[i].links[d] = true;
        let mut links = [false; 4];
        links[(d + 2) % 4] = true;
        rooms.push(DRoom {
            at,
            kind: RoomKind::Combat,
            links,
            gates: MID_GATES,
            cleared: false,
            visited: false,
            enemies: Vec::new(),
            elite: false,
            hall: Hall::NONE,
            encounter: Encounter::Clear,
            reserve: Vec::new(),
            entry: Entry::Wake,
            bounty: None,
            layout: Layout::Plain,
            nook: None,
            trail: Vec::new(),
            open: false,
            woke: false,
        });
    }
    // 고리 하나: 이웃인데 안 이어진 쌍(큰 굴만)
    'outer: for _ in 0..if target >= 5 { 20 } else { 0 } {
        let i = rng.below(rooms.len() as u64) as usize;
        let d = rng.below(4) as usize;
        let (dx, dy) = DIRS[d];
        let at = (rooms[i].at.0 + dx, rooms[i].at.1 + dy);
        if let Some(j) = rooms.iter().position(|r| r.at == at) {
            if !rooms[i].links[d] {
                rooms[i].links[d] = true;
                rooms[j].links[(d + 2) % 4] = true;
                break 'outer;
            }
        }
    }
    // 통로 방(0318): 문이 꼭 둘인 싸움방을 통로로 바꾸고, 그만큼 싸움방을 하나 더 뻗는다(싸움방 수는 그대로).
    // 통로끼리는 맞닿지 않게. 굴 모양 난수와 따로라 통로가 없는 굴은 예전 그대로다.
    let mut prng = Rng::new((seed ^ 0x9A55_0318) | 1);
    for _ in 0..prm.passages {
        let next_to = |rooms: &[DRoom], i: usize, d: usize| {
            let at = (rooms[i].at.0 + DIRS[d].0, rooms[i].at.1 + DIRS[d].1);
            rooms.iter().position(|r| r.at == at)
        };
        let fit: Vec<usize> = (1..rooms.len())
            .filter(|&i| {
                rooms[i].kind == RoomKind::Combat
                    && rooms[i].links.iter().filter(|l| **l).count() == 2
                    && (0..4).all(|d| {
                        !rooms[i].links[d]
                            || next_to(&rooms, i, d)
                                .is_some_and(|j| rooms[j].kind != RoomKind::Passage)
                    })
            })
            .collect();
        if fit.is_empty() {
            break;
        }
        let i = fit[prng.below(fit.len() as u64) as usize];
        rooms[i].kind = RoomKind::Passage;
        rooms[i].cleared = true;
        for _ in 0..400 {
            let j = prng.below(rooms.len() as u64) as usize;
            let d = prng.below(4) as usize;
            let at = (rooms[j].at.0 + DIRS[d].0, rooms[j].at.1 + DIRS[d].1);
            let taken = rooms.iter().any(|r| r.at == at);
            if rooms[j].kind == RoomKind::Passage
                || taken
                || at.0 < 0
                || at.1 < 0
                || at.0 >= GRID
                || at.1 >= GRID
            {
                continue;
            }
            rooms[j].links[d] = true;
            let mut links = [false; 4];
            links[(d + 2) % 4] = true;
            rooms.push(DRoom {
                at,
                links,
                ..rooms[i].blank()
            });
            break;
        }
    }
    // 시작에서의 거리(BFS) → 보스(통로는 끝방이 되지 않는다)
    let dist = distances(&rooms, start);
    let free = |rooms: &[DRoom], i: usize| -> Vec<usize> {
        (0..4)
            .filter(|&d| {
                let at = (rooms[i].at.0 + DIRS[d].0, rooms[i].at.1 + DIRS[d].1);
                at.0 >= 0
                    && at.1 >= 0
                    && at.0 < GRID
                    && at.1 < GRID
                    && !rooms.iter().any(|r| r.at == at)
            })
            .collect()
    };
    // 갈림길 방(0319)을 붙일 굴이면 끝방 곁에 빈 칸이 있어야 한다 — 가장 먼 방이 막혀 있으면 빈 칸이 있는 가장 먼 방.
    let wants_fork = prm.forks >= 2;
    let boss = (0..rooms.len())
        .filter(|&i| rooms[i].kind != RoomKind::Passage)
        .filter(|&i| !wants_fork || (i != 0 && !free(&rooms, i).is_empty()))
        .max_by_key(|&i| dist[i])
        .or_else(|| {
            (0..rooms.len())
                .filter(|&i| rooms[i].kind != RoomKind::Passage)
                .max_by_key(|&i| dist[i])
        })
        .unwrap_or(0);
    // 갈림길 방: 끝방에서 들어온 쪽의 맞은편으로 뻗는다(막혀 있으면 빈 쪽 아무 데나). 굴 모양 난수와 따로.
    if wants_fork {
        let open = free(&rooms, boss);
        let entry = (0..4).find(|&d| rooms[boss].links[d]);
        let ahead = entry.map(|d| (d + 2) % 4).filter(|d| open.contains(d));
        let mut frng = Rng::new((seed ^ 0xF04C_0319) | 1);
        let d = ahead
            .or_else(|| (!open.is_empty()).then(|| open[frng.below(open.len() as u64) as usize]));
        if let Some(d) = d {
            let at = (rooms[boss].at.0 + DIRS[d].0, rooms[boss].at.1 + DIRS[d].1);
            rooms[boss].links[d] = true;
            let mut links = [false; 4];
            links[(d + 2) % 4] = true;
            rooms.push(DRoom {
                at,
                links,
                kind: RoomKind::Fork,
                cleared: true,
                ..rooms[boss].blank()
            });
        }
    }
    let has_fork = rooms.last().is_some_and(|r| r.kind == RoomKind::Fork);
    rooms[boss].kind = match prm.goal {
        Goal::Boss | Goal::Pack => RoomKind::Boss,
        Goal::Treasure => RoomKind::Treasure,
        Goal::Spring => RoomKind::Rest,
    };
    if matches!(prm.goal, Goal::Treasure | Goal::Spring) {
        rooms[boss].cleared = true;
    }
    let leaves: Vec<usize> = (0..rooms.len())
        .filter(|&i| {
            i != boss
                && rooms[i].kind == RoomKind::Combat
                && rooms[i].links.iter().filter(|l| **l).count() == 1
        })
        .collect();
    let mut leaf = leaves.iter().copied();
    if prm.treasure {
        if let Some(t) = leaf.next() {
            rooms[t].kind = RoomKind::Treasure;
            rooms[t].cleared = true;
        }
    }
    if prm.rest {
        if let Some(r) = leaf.next() {
            rooms[r].kind = RoomKind::Rest;
            rooms[r].cleared = true;
        }
    }

    // 넓은 방(0244): 이어진 싸움방 둘(둘 다 아직 짝이 없는)을 하나로. 굴 모양 난수와 따로라 방 배치는 그대로다.
    let mut hrng = Rng::new((seed ^ 0x4A11_5EED) | 1);
    let mut grown: Vec<(usize, usize, usize)> = Vec::new();
    for _ in 0..prm.halls {
        let pairs: Vec<(usize, usize, usize)> = (0..rooms.len())
            .flat_map(|i| (0..4).map(move |d| (i, d)))
            .filter(|&(i, d)| rooms[i].links[d] && rooms[i].kind == RoomKind::Combat)
            .filter_map(|(i, d)| {
                let at = (rooms[i].at.0 + DIRS[d].0, rooms[i].at.1 + DIRS[d].1);
                let j = rooms.iter().position(|r| r.at == at)?;
                (j > i
                    && rooms[j].kind == RoomKind::Combat
                    && !rooms[i].hall.any()
                    && !rooms[j].hall.any())
                .then_some((i, j, d))
            })
            .collect();
        if pairs.is_empty() || !hrng.chance(t::HALL_CHANCE) {
            continue;
        }
        let (i, j, d) = pairs[hrng.below(pairs.len() as u64) as usize];
        rooms[i].hall.0[d] = true;
        rooms[j].hall.0[(d + 2) % 4] = true;
        grown.push((i, j, d));
    }
    // 큰 방·ㄱ자 방(0320): 넓은 방 짝의 곁에 빈 칸이 있으면 덧붙여 키운다 — 두 칸 다 비었으면 2×2, 한 칸이면 ㄱ자.
    // 덧붙인 칸은 싸움방을 대신하지도, 적을 더하지도 않는다(방 배치·싸움 수·적 수는 그대로 — 같은 싸움이 더 넓은 자리에서). 다른 난수.
    let annex_from = rooms.len();
    if prm.sprawl {
        let mut grng = Rng::new((seed ^ 0xB16_0320) | 1);
        for (i, j, d) in grown {
            let sides = [(d + 1) % 4, (d + 3) % 4];
            let empty = |rooms: &[DRoom], k: usize, p: usize| free(rooms, k).contains(&p);
            let squares: Vec<usize> = sides
                .iter()
                .copied()
                .filter(|&p| empty(&rooms, i, p) && empty(&rooms, j, p))
                .collect();
            let bends: Vec<(usize, usize)> = [i, j]
                .iter()
                .flat_map(|&k| sides.iter().map(move |&p| (k, p)))
                .filter(|&(k, p)| empty(&rooms, k, p))
                .collect();
            let add = |rooms: &mut Vec<DRoom>, k: usize, p: usize| -> usize {
                let at = (rooms[k].at.0 + DIRS[p].0, rooms[k].at.1 + DIRS[p].1);
                rooms[k].links[p] = true;
                rooms[k].hall.0[p] = true;
                let mut room = DRoom {
                    at,
                    ..rooms[k].blank()
                };
                room.links[(p + 2) % 4] = true;
                room.hall.0[(p + 2) % 4] = true;
                rooms.push(room);
                rooms.len() - 1
            };
            if !squares.is_empty() && grng.chance(t::HALL_SQUARE) {
                let p = squares[grng.below(squares.len() as u64) as usize];
                let (a, b) = (add(&mut rooms, i, p), add(&mut rooms, j, p));
                rooms[a].links[d] = true;
                rooms[a].hall.0[d] = true;
                rooms[b].links[(d + 2) % 4] = true;
                rooms[b].hall.0[(d + 2) % 4] = true;
            } else if !bends.is_empty() && grng.chance(t::HALL_BEND) {
                let (k, p) = bends[grng.below(bends.len() as u64) as usize];
                add(&mut rooms, k, p);
            }
        }
    }
    let dist = distances(&rooms, start);
    // 넓은 방의 맏칸(가장 위·왼쪽 칸): 곁방 보상은 맏칸 하나에만.
    let eldest: Vec<bool> = (0..rooms.len())
        .map(|i| {
            let mut cells = vec![i];
            let mut k = 0;
            while k < cells.len() {
                for (d, (dx, dy)) in DIRS.iter().enumerate() {
                    let c = cells[k];
                    let at = (rooms[c].at.0 + dx, rooms[c].at.1 + dy);
                    let mate = rooms.iter().position(|r| r.at == at);
                    if let Some(n) = mate.filter(|n| rooms[c].hall.to(d) && !cells.contains(n)) {
                        cells.push(n);
                    }
                }
                k += 1;
            }
            cells
                .iter()
                .min_by_key(|&&c| (rooms[c].at.1, rooms[c].at.0))
                == Some(&i)
        })
        .collect();

    let goal_at = rooms[boss].at;
    // 굴 안 세기 곡선(0257): 시작 바로 옆은 작은 싸움, 끝방 바로 앞(끝방과 이어진 방)은 숨 돌리는 작은 싸움, 넓은 방은 큰 싸움.
    // 들어오는 문 = 시작 쪽 이웃(거리가 하나 적은 방)으로 가는 문. 뒷줄(던지기·혀·포자)은 그 문에서 먼 자리부터.
    let near_goal: Vec<bool> = (0..rooms.len())
        .map(|i| {
            dist[i] + 1 == dist[boss]
                && (0..4).any(|d| {
                    rooms[i].links[d]
                        && (rooms[i].at.0 + DIRS[d].0, rooms[i].at.1 + DIRS[d].1) == goal_at
                })
        })
        .collect();
    let entry_dir: Vec<Option<usize>> = (0..rooms.len())
        .map(|i| {
            (0..4).find(|&d| {
                rooms[i].links[d]
                    && rooms
                        .iter()
                        .position(|r| {
                            r.at == (rooms[i].at.0 + DIRS[d].0, rooms[i].at.1 + DIRS[d].1)
                        })
                        .is_some_and(|j| dist[j] + 1 == dist[i])
            })
        })
        .collect();
    // 방 지형(0244): 싸움방(이름 있는 주인의 방은 빼고)마다 하나. 다른 난수라 굴 모양 난수는 그대로다.
    // 문 자리가 지형을 보고 정해지니 격자보다 먼저 굴린다.
    for room in rooms.iter_mut() {
        room.layout = match room.kind {
            RoomKind::Combat => Layout::roll(&mut rng_at(seed, room.at, 0x1A70_0F17)),
            RoomKind::Boss if prm.boss.is_none() => {
                Layout::roll(&mut rng_at(seed, room.at, 0x1A70_0F17))
            }
            _ => Layout::Plain,
        };
    }
    scatter_gates(&mut rooms, seed, goal_at);
    // 격자
    let mut grid = Grid::filled(GRID as usize * ROOM_W, GRID as usize * ROOM_H, Cell::Wall);
    let mut props = Vec::new();
    let mut thorns = Vec::new();
    let mut webs = Vec::new();
    let mut streams: Vec<(Vec2, Vec2)> = Vec::new();
    let mut pools: Vec<Vec2> = Vec::new();
    let mut forks: Vec<Vec2> = Vec::new();
    for (ri, room) in rooms.iter_mut().enumerate() {
        let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
        for y in 2..ROOM_H - 1 {
            for x in 1..ROOM_W - 1 {
                grid.set(ox + x, oy + y, Cell::Floor);
            }
        }
        for dir in 0..4 {
            if !room.links[dir] {
                continue;
            }
            for k in room.gates[dir].cells() {
                match dir {
                    0 => {
                        grid.set(ox + k, oy, Cell::Door);
                        grid.set(ox + k, oy + 1, Cell::Door);
                    }
                    1 => grid.set(ox + ROOM_W - 1, oy + k, Cell::Door),
                    2 => grid.set(ox + k, oy + ROOM_H - 1, Cell::Door),
                    _ => grid.set(ox, oy + k, Cell::Door),
                }
            }
        }
        let is_goal = room.at == goal_at;
        // 끝방이 상자방·샘이면 출구는 처음부터(구석, 문 앞 길을 막지 않게).
        // 갈림길 방(0319)이 붙은 굴은 끝방에 출구가 없다 — 구멍은 갈림길 방에.
        if is_goal && matches!(prm.goal, Goal::Treasure | Goal::Spring) && !has_fork {
            grid.set(ox + 16, oy + 3, Cell::Exit);
        }
        // 방 모양(0063): 모서리·가장자리 혹·바위 무리. 굴 모양 난수와 따로라 같은 시드면 방 배치·적은 그대로다.
        let layout = room.layout;
        if room.kind == RoomKind::Fork {
            let (holes, trail) = carve_fork(&mut grid, room, prm.forks);
            forks = holes;
            room.trail = trail;
            continue;
        }
        if room.kind == RoomKind::Passage {
            let (path, bend) = carve_passage(&mut grid, room, seed ^ hash_at(room.at));
            room.nook = Some(cell_center(ox + bend.0, oy + bend.1));
            // 흙길: 문턱 → 길의 꺾이는 점들 → 문턱.
            let dirs: Vec<usize> = (0..4).filter(|&d| room.links[d]).collect();
            let turns = (1..path.len().saturating_sub(1))
                .filter(|&k| (path[k].0 == path[k - 1].0) != (path[k + 1].0 == path[k].0));
            room.trail = std::iter::once(room.door_pos(dirs[0]))
                .chain(
                    std::iter::once(0)
                        .chain(turns)
                        .chain(std::iter::once(path.len() - 1))
                        .map(|k| cell_center(ox + path[k].0, oy + path[k].1)),
                )
                .chain(std::iter::once(
                    room.door_pos(*dirs.last().unwrap_or(&dirs[0])),
                ))
                .collect();
            passage_breakables(
                &grid,
                &mut props,
                room,
                &path,
                seed ^ hash_at(room.at) ^ 0xB4EA_4B1E,
                prm.biome,
            );
            continue;
        }
        shape_room(&mut grid, room, seed ^ hash_at(room.at));
        match room.kind {
            RoomKind::Start => {
                if prm.start_exit {
                    grid.set(ox + 3, oy + 3, Cell::Exit);
                }
            }
            RoomKind::Treasure => props.push(Prop {
                rect: cell_rect(ox + 9, oy + 6),
                kind: PropKind::Chest { opened: false },
            }),
            RoomKind::Combat | RoomKind::Boss => {
                // 소품: 문 앞 길(가운데 십자)과 가장자리를 피해서.
                let n_props = 1 + rng.below(3) as usize;
                for _ in 0..n_props {
                    let x = 2 + rng.below(16) as usize;
                    let y = 3 + rng.below(7) as usize;
                    let lane = room.lane(x, y);
                    // 방 모양이 벽으로 만든 칸에는 놓지 않는다(난수는 그대로 써서 뒤의 적 배치가 같다).
                    if !lane && grid.get(ox + x, oy + y) == Cell::Floor {
                        props.push(Prop {
                            rect: cell_rect(ox + x, oy + y),
                            kind: if rng.chance(0.5) {
                                PropKind::Rock
                            } else {
                                PropKind::Stump
                            },
                        });
                    }
                }
                // 무리(0257): 지대 무리 표에서 하나, 몇 마리인지는 굴 안 세기 곡선으로. 다른 난수라 굴 모양·소품은 그대로.
                let mut er = rng_at(seed, room.at, 0x5A0D_0257);
                let goal_room = room.kind == RoomKind::Boss;
                let small = !goal_room && !room.hall.any() && (dist[ri] <= 1 || near_goal[ri]);
                // 덧붙인 칸(0320)은 처음엔 비어 있고, 뒤 물결이 여기서 솟는다 — 싸움이 방의 먼 쪽으로 옮겨 간다.
                // 그 물결은 이 칸을 덧붙인 칸의 물결을 **대신한다**(아래에서 그 칸의 것을 걷는다): 큰 방이라고 적이 늘지 않는다.
                let annex = ri >= annex_from;
                let medium = 2 + depth.min(2) as usize + er.below(2) as usize;
                let count = match (room.kind, prm.goal) {
                    (RoomKind::Boss, Goal::Boss) => 5 + depth as usize,
                    (RoomKind::Boss, _) => 3 + depth.min(2) as usize + prm.tough as usize,
                    _ if small => 2 + depth.min(1) as usize,
                    // 넓은 방(0244)은 둘이 함께 깨어나니 한 방에 하나씩 덜(둘 합쳐 한 방의 1.5배쯤) — 대신 물결이 온다.
                    _ if annex => 0,
                    _ if room.hall.any() => medium.saturating_sub(1).max(2),
                    _ => medium,
                };
                let lvl = depth + prm.tough;
                let squad = crate::species::squad(er.unit(), lvl, prm.biome);
                let spots = room_spots(layout);
                let door = entry_dir[ri].map(|d| (d, room.gates[d]));
                let kinds = squad.members(count, || er.unit(), lvl, prm.biome);
                room.enemies = place(&kinds, &spots, door, &mut er)
                    .into_iter()
                    .map(|(k, (cx, cy))| (k, cell_center(ox + cx, oy + cy)))
                    .collect();
                // 싸움 짜임(0257): 끝방은 다 잡기. 시작 옆·숨 돌리는 방은 다 잡기, 넓은 방은 물결, 나머지는 굴린다.
                room.encounter = if goal_room || small {
                    Encounter::Clear
                } else if room.hall.any() {
                    Encounter::Waves
                } else {
                    let r = er.unit();
                    let [a, b, c] = t::ENCOUNTER_ODDS;
                    if r < a {
                        Encounter::Clear
                    } else if r < b {
                        Encounter::Waves
                    } else if r < c {
                        Encounter::Ambush
                    } else {
                        Encounter::Hold
                    }
                };
                let wave = |n: usize, er: &mut Rng| -> Vec<(Kind, Vec2)> {
                    let kinds = squad.members(n, || er.unit(), lvl, prm.biome);
                    // 뒤 무리는 앞자리(core)를 다시 쓰지 않게 — 무리의 성격(첫 줄)은 처음 무리가 보인다.
                    place(&kinds, &spots, door, er)
                        .into_iter()
                        .map(|(k, (cx, cy))| (k, cell_center(ox + cx, oy + cy)))
                        .collect()
                };
                match room.encounter {
                    Encounter::Waves => {
                        room.reserve = vec![wave(2 + depth.min(1) as usize, &mut er)];
                    }
                    Encounter::Hold => {
                        // 처음엔 `HOLD_ALIVE`까지, 나머지와 덤은 솟아날 줄로.
                        let mut all = std::mem::take(&mut room.enemies);
                        all.extend(wave(t::HOLD_EXTRA + depth.min(2) as usize, &mut er));
                        let rest = all.split_off(t::HOLD_ALIVE.min(all.len()));
                        room.enemies = all;
                        room.reserve = vec![rest];
                    }
                    Encounter::Ambush => {
                        // 둘레에서 떨어진다: 자리를 방 가운데 쪽으로 당긴다.
                        // 당긴 자리가 벽(기둥·틀)이면 제자리 그대로.
                        let c = cell_center(ox + 10, oy + 6) - vec2(8.0, 8.0);
                        for (_, p) in &mut room.enemies {
                            let q = c + (*p - c) * t::AMBUSH_PULL;
                            let (qx, qy) = ((q.x / 16.0) as usize, (q.y / 16.0) as usize);
                            if grid.get(qx, qy) != Cell::Wall {
                                *p = q;
                            }
                        }
                    }
                    Encounter::Clear => {}
                }
                room.entry = match room.encounter {
                    Encounter::Ambush => Entry::Drop,
                    Encounter::Hold => Entry::Burrow,
                    _ if goal_room => Entry::Wake,
                    _ => {
                        let r = er.unit();
                        let [w, b] = if prm.biome == Biome::Meadow {
                            t::ENTRY_ODDS_MEADOW
                        } else {
                            t::ENTRY_ODDS
                        };
                        if r < w {
                            Entry::Wake
                        } else if r < b {
                            Entry::Burrow
                        } else {
                            Entry::Drop
                        }
                    }
                };
                // 곁방 보상(0257): 끝방·시작 옆 작은 방은 없다. 물결·버티기는 늘(버티기는 물건 기회), 나머지는 반쯤.
                // 넓은 방은 칸들 가운데 맏칸(가장 위·왼쪽)에만.
                if !goal_room && !(dist[ri] <= 1 && !room.hall.any()) && eldest[ri] {
                    let mut br = rng_at(seed, room.at, 0xB0_0257);
                    let sure = matches!(room.encounter, Encounter::Waves | Encounter::Hold);
                    if sure || br.chance(t::BOUNTY_CHANCE) {
                        let r = br.unit();
                        room.bounty =
                            Some(if room.encounter == Encounter::Hold && r < t::BOUNTY_GIFT {
                                Bounty::Gift
                            } else {
                                let r = br.unit();
                                let [a, b] = t::BOUNTY_ODDS;
                                if r < a {
                                    Bounty::Seeds
                                } else if r < b {
                                    Bounty::Glowbugs
                                } else {
                                    Bounty::Berry
                                }
                            });
                    }
                }
                // 보스가 정해져 있으면 무리 대신 혼자, 방 가운데 위쪽에. 난수는 위에서 그대로 써서
                // 같은 시드면 굴 모양이 보스가 있든 없든 같다.
                if let (RoomKind::Boss, Some(k)) = (room.kind, prm.boss) {
                    room.enemies = vec![(k, cell_center(ox + 10, oy + 4))];
                }
                // 실타래 칸(0147): 끝방은 엘리트 하나(방 가운데 위) + 무리에서 둘. 생쥐 떼·포자버섯은 엘리트가 되지 않는다.
                if room.kind == RoomKind::Boss && prm.elite && prm.boss.is_none() {
                    let mut k = Kind::FieldMouse;
                    for _ in 0..8 {
                        k = crate::species::roll(rng.unit(), depth + 1, prm.biome);
                        if !matches!(k, Kind::HouseMouse | Kind::SporeCap) {
                            break;
                        }
                    }
                    if matches!(k, Kind::HouseMouse | Kind::SporeCap) {
                        k = Kind::SewerRat;
                    }
                    room.enemies.truncate(t::ELITE_ESCORTS);
                    room.enemies.insert(0, (k, cell_center(ox + 10, oy + 4)));
                    room.elite = true;
                }
                // 적이 서는 자리(뒤 무리까지)에는 덤불·그물·부술 것을 두지 않는다(틀 방은 자리가 `KEEP`과 다르다).
                let spawn_marks: Vec<Vec2> = room
                    .enemies
                    .iter()
                    .chain(room.reserve.iter().flatten())
                    .map(|(_, p)| *p)
                    .collect();
                // 뿌리 지대(0147): 가시뿌리 덤불 무리 1~2개. 굴 모양·적과 다른 난수라 다른 지대의 굴은 그대로다.
                if prm.biome == Biome::Roots && prm.boss.is_none() {
                    thorn_patches(
                        &grid,
                        &props,
                        &spawn_marks,
                        room,
                        seed ^ hash_at(room.at) ^ 0x7407_2A11,
                        &mut thorns,
                    );
                }
                // 흰 실 굴(0165): 흰 실 그물 무리 1~2개. 덤불과 같은 자리 규칙(길·적 자리·소품 밖).
                if prm.biome == Biome::Silk && prm.boss.is_none() {
                    thorn_patches(
                        &grid,
                        &props,
                        &spawn_marks,
                        room,
                        seed ^ hash_at(room.at) ^ 0x5E1C_0B1A,
                        &mut webs,
                    );
                }
                // 물길 굴(0275): 물줄기 1~2개. 덤불과 같은 자리 규칙, 옆으로 흐른다.
                if prm.biome == Biome::Water && prm.boss.is_none() {
                    stream_runs(
                        &grid,
                        &props,
                        &spawn_marks,
                        room,
                        seed ^ hash_at(room.at) ^ 0x57EA_3A11,
                        &mut streams,
                    );
                    pool_patches(
                        &grid,
                        &props,
                        room,
                        seed ^ hash_at(room.at) ^ 0x9001_7E55,
                        &streams,
                        &mut pools,
                    );
                }
            }
            RoomKind::Rest | RoomKind::Passage | RoomKind::Fork => {}
        }
        // 부술 수 있는 것(0175): 싸움방·끝방 1~3개, 쉼방 2~3개, 시작방 1개. 굴 모양·적·덤불과 다른 난수.
        let n_break = match room.kind {
            RoomKind::Combat | RoomKind::Boss => 1 + rng_at(seed, room.at, 0xB4EA_4B1E).below(3),
            RoomKind::Rest => 2 + rng_at(seed, room.at, 0xB4EA_4B1E).below(2),
            RoomKind::Start => 1,
            RoomKind::Treasure | RoomKind::Passage | RoomKind::Fork => 0,
        } as usize;
        let marks: Vec<Vec2> = room
            .enemies
            .iter()
            .chain(room.reserve.iter().flatten())
            .map(|(_, p)| *p)
            .collect();
        breakables(
            &grid,
            &mut props,
            &marks,
            &thorns,
            &webs
                .iter()
                .copied()
                .chain(streams.iter().map(|s| s.0))
                .chain(pools.iter().copied())
                .collect::<Vec<_>>(),
            room,
            seed ^ hash_at(room.at) ^ 0xB4EA_4B1E,
            prm.biome,
            n_break,
        );
    }
    // 덧붙인 칸(0320)의 물결은 그 칸을 덧붙인 칸의 물결을 대신한다 — 싸움의 크기(적 수·물결 수)는 둘짜리 넓은 방 그대로.
    for a in annex_from..rooms.len() {
        let host = (0..4).find_map(|d| {
            let at = (rooms[a].at.0 + DIRS[d].0, rooms[a].at.1 + DIRS[d].1);
            rooms[a]
                .hall
                .to(d)
                .then(|| rooms[..annex_from].iter().position(|r| r.at == at))
                .flatten()
        });
        if let Some(h) = host {
            rooms[h].reserve.clear();
        }
    }
    // 잠기지 않는 싸움(0321): 다 잡기 싸움방 하나는 문이 안 잠긴다. 굴 모양·적·보상을 다 정한 뒤에 다른 난수로 표시만 하니
    // 방들은 예전 그대로다. 넓은 방·끝방·물결·매복·버티기는 빼고, 문이 둘 넘는 방(물러설 길이 있는 방)을 먼저 고른다.
    let mut orng = Rng::new((seed ^ 0x0FE1_0321) | 1);
    for _ in 0..prm.open {
        if !orng.chance(t::OPEN_ROOM_CHANCE) {
            continue;
        }
        let fits = |r: &DRoom| {
            r.kind == RoomKind::Combat
                && !r.open
                && !r.hall.any()
                && !r.elite
                && r.encounter == Encounter::Clear
                && !r.enemies.is_empty()
        };
        let doors = |r: &DRoom| r.links.iter().filter(|l| **l).count();
        let mut picks: Vec<usize> = (0..rooms.len())
            .filter(|i| fits(&rooms[*i]) && doors(&rooms[*i]) >= 2)
            .collect();
        if picks.is_empty() {
            picks = (0..rooms.len()).filter(|i| fits(&rooms[*i])).collect();
        }
        if picks.is_empty() {
            break;
        }
        let i = picks[orng.below(picks.len() as u64) as usize];
        rooms[i].open = true;
    }
    // 넓은 방(0244): 짝 방 사이 벽을 튼다(문 칸도 바닥으로). 방 모양을 다 만든 뒤라 둘 다 제 모양 그대로 이어진다.
    for room in &rooms {
        let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
        // 오른쪽 짝: 이 방 오른쪽 벽 줄 + 짝 방 왼쪽 벽 줄.
        if room.hall.to(1) {
            for y in 2..ROOM_H - 1 {
                grid.set(ox + ROOM_W - 1, oy + y, Cell::Floor);
                grid.set(ox + ROOM_W, oy + y, Cell::Floor);
            }
        }
        // 아래 짝: 이 방 아래 벽 줄 + 짝 방 위 벽 두 줄.
        if room.hall.to(2) {
            for x in 1..ROOM_W - 1 {
                grid.set(ox + x, oy + ROOM_H - 1, Cell::Floor);
                grid.set(ox + x, oy + ROOM_H, Cell::Floor);
                grid.set(ox + x, oy + ROOM_H + 1, Cell::Floor);
            }
        }
    }
    let dungeon = Dungeon {
        rooms,
        start,
        depth,
        goal: prm.goal,
        boss: prm.boss,
        forks,
    };
    let mut room = Room::from_grid(grid, props, Vec::new());
    room.thorns = thorns;
    room.webs = webs;
    room.streams = streams;
    room.pools = pools;
    (dungeon, room)
}

/// 가시뿌리 덤불 무리(0147): 바닥 칸 하나에서 이웃 바닥 칸으로 1~2칸 더. 문 앞 십자 길·`KEEP` 자리·소품 칸은 피한다.
fn thorn_patches(
    grid: &Grid,
    props: &[Prop],
    avoid: &[Vec2],
    room: &DRoom,
    seed: u64,
    out: &mut Vec<Vec2>,
) {
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let mut rng = Rng::new(seed | 1);
    let ok = |x: usize, y: usize, out: &Vec<Vec2>| {
        let c = cell_center(ox + x, oy + y);
        (2..=17).contains(&x)
            && (3..=10).contains(&y)
            && !room.lane(x, y)
            && !KEEP.contains(&(x, y))
            && grid.get(ox + x, oy + y) == Cell::Floor
            && !props.iter().any(|p| p.rect.contains(c))
            && !avoid.iter().any(|a| a.distance(c) < 12.0)
            && !out.contains(&c)
    };
    for _ in 0..1 + rng.below(2) {
        let (mut x, mut y) = (0, 0);
        let mut found = false;
        for _ in 0..12 {
            x = 2 + rng.below(16) as usize;
            y = 3 + rng.below(8) as usize;
            if ok(x, y, out) {
                found = true;
                break;
            }
        }
        if !found {
            continue;
        }
        out.push(cell_center(ox + x, oy + y));
        for _ in 0..1 + rng.below(2) {
            let (dx, dy) = DIRS[rng.below(4) as usize];
            let (nx, ny) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
            if ok(nx, ny, out) {
                out.push(cell_center(ox + nx, oy + ny));
                (x, y) = (nx, ny);
            }
        }
    }
}

/// 물줄기(0275): 방 어디서든 시작해 구불구불 흐른다 — 가로나 세로가 큰 흐름이고, 걸음마다 가끔 옆으로 한 칸 비껴 굽는다.
/// 길이 `STREAM_RUN_MIN`~`MAX`칸, 한 칸이나 두 칸 너비, 방마다 1~2개. 문 바로 앞(문에서 두 칸)만 비우고, 문 앞 길은
/// 가로질러도 된다(건너며 떠밀린다). 적 자리·`KEEP`은 피하지 않는다 — 물에 선 적은 떠밀릴 뿐.
fn stream_runs(
    grid: &Grid,
    props: &[Prop],
    avoid: &[Vec2],
    room: &DRoom,
    seed: u64,
    out: &mut Vec<(Vec2, Vec2)>,
) {
    let _ = avoid;
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let mut rng = Rng::new(seed | 1);
    // 문 바로 앞: 문에서 두 칸(위·아래 문은 줄 2~3 / 9~10, 옆문은 칸 1~2 / 17~18) — 문이 난 자리만(0317).
    let door_front = |x: i32, y: i32| {
        (0..4).any(|d| {
            let g = room.gates[d].cells();
            room.links[d]
                && !room.hall.to(d)
                && match d {
                    0 => g.contains(&(x as usize)) && y <= 3,
                    1 => g.contains(&(y as usize)) && x >= 17,
                    2 => g.contains(&(x as usize)) && y >= 9,
                    _ => g.contains(&(y as usize)) && x <= 2,
                }
        })
    };
    let ok = |x: i32, y: i32, mine: &[(i32, i32)], out: &Vec<(Vec2, Vec2)>| {
        if !(1..=18).contains(&x) || !(2..=10).contains(&y) || door_front(x, y) {
            return false;
        }
        let c = cell_center(ox + x as usize, oy + y as usize);
        grid.get(ox + x as usize, oy + y as usize) == Cell::Floor
            && !props.iter().any(|p| p.rect.contains(c))
            && !mine.contains(&(x, y))
            // 다른 물줄기와는 한 칸 띄운다(합쳐져 덩어리가 되지 않게).
            && !out.iter().any(|(o, _)| (o.x - c.x).abs() <= 16.0 && (o.y - c.y).abs() <= 16.0)
    };
    for _ in 0..1 + rng.below(2) {
        let horiz = rng.chance(0.6);
        let sign = if rng.chance(0.5) { 1 } else { -1 };
        let (step, side) = if horiz {
            ((sign, 0), (0, 1))
        } else {
            ((0, sign), (1, 0))
        };
        let wide = rng.chance(0.6);
        let want = t::STREAM_RUN_MIN
            + rng.below((t::STREAM_RUN_MAX - t::STREAM_RUN_MIN + 1) as u64) as usize;
        let mut best: Vec<(i32, i32)> = Vec::new();
        for _ in 0..10 {
            let (mut x, mut y) = (1 + rng.below(18) as i32, 2 + rng.below(9) as i32);
            let mut cells: Vec<(i32, i32)> = Vec::new();
            let mut cols = 0;
            while cols < want && ok(x, y, &cells, out) {
                cells.push((x, y));
                let (wx, wy) = (x + side.0, y + side.1);
                if wide && ok(wx, wy, &cells, out) {
                    cells.push((wx, wy));
                }
                cols += 1;
                // 굽이: 옆으로 한 칸 비껴 간다(빈틈이 없게 비낀 칸도 채운다).
                if rng.chance(0.3) {
                    let d = if rng.chance(0.5) { 1 } else { -1 };
                    let (bx, by) = (x + side.0 * d, y + side.1 * d);
                    if ok(bx, by, &cells, out) || cells.contains(&(bx, by)) {
                        if !cells.contains(&(bx, by)) {
                            cells.push((bx, by));
                        }
                        (x, y) = (bx, by);
                    }
                }
                (x, y) = (x + step.0, y + step.1);
            }
            if cols
                > best
                    .iter()
                    .map(|c| if horiz { c.0 } else { c.1 })
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            {
                best = cells;
            }
            if cols >= want {
                break;
            }
        }
        let len = best
            .iter()
            .map(|c| if horiz { c.0 } else { c.1 })
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        if len < t::STREAM_RUN_MIN {
            continue;
        }
        let flow = vec2(step.0 as f32, step.1 as f32);
        for (x, y) in best {
            out.push((cell_center(ox + x as usize, oy + y as usize), flow));
        }
    }
}

/// 고인 물웅덩이(0275): 싸움방 빈 자리에 1~2개, 2×2~3×2칸(모서리 하나를 비우기도). 물살과 한 칸 넘게 떨어지고,
/// 문 앞 십자 길·소품 밖. 흐르지 않고 밀지 않는다 — 그림만(물 바닥은 물살과 같이 굽는다).
fn pool_patches(
    grid: &Grid,
    props: &[Prop],
    room: &DRoom,
    seed: u64,
    streams: &[(Vec2, Vec2)],
    out: &mut Vec<Vec2>,
) {
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let mut rng = Rng::new(seed | 1);
    let ok = |x: i32, y: i32, out: &Vec<Vec2>| {
        if !(2..=17).contains(&x) || !(2..=10).contains(&y) {
            return false;
        }
        let (xu, yu) = (x as usize, y as usize);
        let c = cell_center(ox + xu, oy + yu);
        !room.lane(xu, yu)
            && grid.get(ox + xu, oy + yu) == Cell::Floor
            && !props.iter().any(|p| p.rect.contains(c))
            && !streams
                .iter()
                .any(|(s, _)| (s.x - c.x).abs() <= 32.0 && (s.y - c.y).abs() <= 32.0)
            && !out
                .iter()
                .any(|o| (o.x - c.x).abs() <= 32.0 && (o.y - c.y).abs() <= 32.0)
    };
    for _ in 0..1 + rng.below(2) {
        let (w, h) = (2 + rng.below(2) as i32, 2);
        for _ in 0..40 {
            let (x0, y0) = (2 + rng.below(15) as i32, 2 + rng.below(8) as i32);
            let cells: Vec<(i32, i32)> = (0..h)
                .flat_map(|dy| (0..w).map(move |dx| (x0 + dx, y0 + dy)))
                .collect();
            if !cells.iter().all(|&(x, y)| ok(x, y, out)) {
                continue;
            }
            // 모서리 하나를 비워 네모로 안 보이게(3칸 너비일 때만 — 2×2에서 비우면 외톨이가 생긴다).
            let skip =
                (w == 3 && rng.chance(0.6)).then(|| cells[[0, 2, 3, 5][rng.below(4) as usize]]);
            for c in cells.into_iter().filter(|c| Some(*c) != skip) {
                out.push(cell_center(ox + c.0 as usize, oy + c.1 as usize));
            }
            break;
        }
    }
}

/// 문 앞 십자 길과 넓은 방의 열린 이음새까지 잇는 접근로는 장애물 없이 둔다.
fn passage_lane(x: usize, y: usize, hall: Hall) -> bool {
    (8..=11).contains(&x)
        || (5..=8).contains(&y)
        || (hall.to(0) && (3..=4).contains(&y))
        || (hall.to(1) && (15..=17).contains(&x))
        || (hall.to(2) && (9..=10).contains(&y))
        || (hall.to(3) && (2..=4).contains(&x))
}

/// 위·아래 문이 놓일 수 있는 x칸, 옆문이 놓일 수 있는 y칸(문의 모든 칸이 이 안, 0317). 모서리 둘레는 뺀다.
const GATE_X: (u8, u8) = (3, 16);
const GATE_Y: (u8, u8) = (3, 9);

/// 뿌리 기둥(`Layout::Pillars`)의 칸.
const PILLARS: [(usize, usize); 12] = [
    (6, 3),
    (7, 3),
    (6, 4),
    (7, 4),
    (12, 3),
    (13, 3),
    (12, 4),
    (13, 4),
    (6, 9),
    (7, 9),
    (12, 9),
    (13, 9),
];

/// 문 접근로가 지나면 안 되는 칸: 지형이 벽으로 쓰는 칸(틀·기둥·능선)과 시작방 출구 둘레.
/// (출구를 동선 위에 두면 지나가다 밟는다 — KB `adventure-field-and-procedural-dungeon`.)
fn layout_blocks(room: &DRoom, x: usize, y: usize) -> bool {
    let near = |(kx, ky): (usize, usize)| kx.abs_diff(x) <= 1 && ky.abs_diff(y) <= 1;
    (room.kind == RoomKind::Start && near((3, 3)))
        || match room.layout {
            Layout::Template(i, flip) => template_wall(i as usize, flip, x, y),
            Layout::Pillars => PILLARS.contains(&(x, y)),
            Layout::Canyon => [6, 13].contains(&x) && [2, 3, 4, 9, 10].contains(&y),
            Layout::Plain | Layout::Rubble => false,
        }
}

/// 이 방의 `dir` 변에 문 `g`를 내도 되는가: 접근로에 막는 칸이 없다.
fn gate_fits(room: &DRoom, dir: usize, g: Gate) -> bool {
    (2..=10).all(|y| (1..=18).all(|x| !approach_cell(dir, g, x, y) || !layout_blocks(room, x, y)))
}

/// 문 자리 흩기(0317, 사장 "각 스테이지가 너무 따로따로 방처럼"): 이음마다 문을 변 가운데에서 옮기고, 일부는 넓게 튼다
/// (위·아래 4~6칸, 옆 3~4칸). 맞닿은 두 방 모두에서 문 → 가운데 십자 길의 접근로에 지형과 출구 자리가 없는 자리만 고른다 —
/// 가운데는 늘 된다. 끝방으로 가는 이음은 가운데 그대로(주인의 방은 무대다), 넓은 방의 짝 사이는 벽을 통째로 트니 뺀다.
/// 굴 모양·적과 다른 난수라 방 배치·무리는 예전 그대로다. 이음은 왼쪽·위쪽 방이 정한다(오른쪽·아래 문).
fn scatter_gates(rooms: &mut [DRoom], seed: u64, goal_at: (i32, i32)) {
    for i in 0..rooms.len() {
        for d in [1usize, 2] {
            let at = rooms[i].at;
            let next = (at.0 + DIRS[d].0, at.1 + DIRS[d].1);
            if !rooms[i].links[d] || rooms[i].hall.to(d) || at == goal_at || next == goal_at {
                continue;
            }
            let Some(j) = rooms.iter().position(|r| r.at == next) else {
                continue;
            };
            let back = (d + 2) % 4;
            let mut rng = rng_at(seed, at, 0x6A7E_0317 ^ d as u64);
            let (lo, hi) = if d == 2 { GATE_X } else { GATE_Y };
            // 통로(0318)의 두 문이 이웃한 변에 나면 서로 먼 쪽으로: 가까우면 길을 굽혀도 모서리로 질러간다.
            let far = |k: usize, dir: usize, g: Gate| {
                rooms[k].kind != RoomKind::Passage
                    || (0..4).all(|o| {
                        !rooms[k].links[o]
                            || o == dir
                            || o % 2 == dir % 2
                            || match o {
                                0 => g.at >= 6,
                                1 => g.at <= 8,
                                2 => g.at <= 5,
                                _ => g.at >= 10,
                            }
                    })
            };
            let pick = |len: u8, rng: &mut Rng| -> Option<Gate> {
                let fit: Vec<Gate> = (lo..=hi + 1 - len)
                    .map(|at| Gate { at, len })
                    .filter(|g| gate_fits(&rooms[i], d, *g) && gate_fits(&rooms[j], back, *g))
                    .filter(|g| far(i, d, *g) && far(j, back, *g))
                    .collect();
                (!fit.is_empty()).then(|| fit[rng.below(fit.len() as u64) as usize])
            };
            // 통로(0318)에 닿는 문은 두 칸만 — 길이 세 칸 너비다.
            let narrow = [i, j].iter().any(|&k| rooms[k].kind == RoomKind::Passage);
            let wide = rng.chance(t::GATE_WIDE_CHANCE) && !narrow;
            let len = if d == 2 {
                4 + rng.below(3) as u8
            } else {
                3 + rng.below(2) as u8
            };
            let g = wide
                .then(|| pick(len, &mut rng))
                .flatten()
                .or_else(|| pick(2, &mut rng))
                .unwrap_or(Gate::mid(d));
            rooms[i].gates[d] = g;
            rooms[j].gates[back] = g;
        }
    }
}

fn rng_at(seed: u64, at: (i32, i32), salt: u64) -> Rng {
    Rng::new((seed ^ hash_at(at) ^ salt) | 1)
}

/// 그 지대의 부술 수 있는 것.
fn local_breakable(biome: Biome) -> crate::room::Breakable {
    use crate::room::Breakable;
    match biome {
        Biome::Meadow => Breakable::Mound,
        Biome::Roots => Breakable::Gall,
        Biome::Deep => Breakable::RockPile,
        Biome::Silk => Breakable::SilkBall,
        // 물길 굴(0275): 젖은 강돌(사장이 시안 D를 고름, 2026-11-03).
        Biome::Water => Breakable::RiverStone,
    }
}

/// 갈림길 방(0319, 사장 "각 스테이지가 너무 따로따로 방처럼" — 굴과 굴 사이가 메뉴로 끊겼다): 벽으로 찬 칸에 둥근 방 하나를 파고
/// 다음 굴로 내려가는 구멍을 `n`개(둘·셋) 한 줄로 낸다. 구멍 아래 칸은 표지 자리(바닥에 다음 굴의 그림), 그 아래로 문에서 오는 길.
/// 방은 x 2~16 · y 3~8(가운데 x 9에 대칭), 구멍은 y 6(위쪽 가운데의 설명 칸에 가리지 않게). 돌려주는 것: 구멍들(월드 px, 왼쪽부터)과 흙길(문턱 → 갈림목 → 구멍마다).
fn carve_fork(grid: &mut Grid, room: &DRoom, n: usize) -> (Vec<Vec2>, Vec<Vec2>) {
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    for y in 2..ROOM_H - 1 {
        for x in 1..ROOM_W - 1 {
            grid.set(ox + x, oy + y, Cell::Wall);
        }
    }
    for y in 3..=8usize {
        for x in 2..=16usize {
            // 모서리 세 칸씩은 벽으로 남겨 둥글게.
            let corner = x.min(18 - x) - 2 + y.min(11 - y) - 3;
            if corner >= 2 {
                grid.set(ox + x, oy + y, Cell::Floor);
            }
        }
    }
    // 문(가운데 두 칸)에서 방까지.
    let dir = (0..4).find(|&d| room.links[d]).unwrap_or(2);
    for k in room.gates[dir].cells() {
        match dir {
            0 => grid.set(ox + k, oy + 2, Cell::Floor),
            // 옆문은 방의 둥근 모서리를 지나니 방 안 첫 칸까지 튼다.
            1 => (16..=18).for_each(|x| grid.set(ox + x, oy + k, Cell::Floor)),
            2 => (9..=10).for_each(|y| grid.set(ox + k, oy + y, Cell::Floor)),
            _ => (1..=2).for_each(|x| grid.set(ox + x, oy + k, Cell::Floor)),
        }
    }
    let xs: &[usize] = if n >= 3 { &[4, 9, 14] } else { &[6, 12] };
    let fork = cell_center(ox + 9, oy + 8);
    let mut trail = vec![room.door_pos(dir), fork];
    let mut holes = Vec::new();
    for &x in xs {
        grid.set(ox + x, oy + 6, Cell::Exit);
        holes.push(cell_center(ox + x, oy + 6));
        trail.push(cell_center(ox + x, oy + 7));
        trail.push(fork);
    }
    (holes, trail)
}

/// 통로 방(0318, 사장 "각 스테이지가 너무 따로따로 방처럼"): 벽으로 찬 칸에 두 문을 잇는 **굽은 길**(세 칸 너비)을 판다.
/// 문에서는 곧게 들어서고, 굽이 하나(마주 보는 문이면 둘)를 거쳐 다른 문으로 곧게 나간다 — 굽이는 길이 제 몸과 겹치지 않고
/// 걷는 길이가 `PASSAGE_WALK`칸쯤 되는 것 가운데서 고른다. 굽이 둘레는 한 칸 더 넓다(쉼 자리). 돌려주는 것: 길의 가운데 줄(문에서 문까지 차례대로)과 굽이 칸(방 칸).
fn carve_passage(
    grid: &mut Grid,
    room: &DRoom,
    seed: u64,
) -> (Vec<(usize, usize)>, (usize, usize)) {
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    for y in 2..ROOM_H - 1 {
        for x in 1..ROOM_W - 1 {
            grid.set(ox + x, oy + y, Cell::Wall);
        }
    }
    let mut rng = Rng::new((seed ^ 0x9A55_0318) | 1);
    // 문 안쪽 첫 칸(길의 가운데 줄): 세 칸 너비가 두 칸 문을 다 덮는다.
    let mouth = |d: usize| {
        let a = room.gates[d].at as usize;
        match d {
            0 => (a, 3),
            1 => (17, a),
            2 => (a, 9),
            _ => (2, a),
        }
    };
    let dirs: Vec<usize> = (0..4).filter(|&d| room.links[d]).collect();
    let (da, db) = (dirs[0], *dirs.last().unwrap_or(&dirs[0]));
    let (a, b) = (mouth(da), mouth(db));
    // 굽이(들)를 거치는 가운데 줄. 문에서는 벽에 곧게: 위·아래 문은 세로 먼저, 옆문은 가로 먼저 — 나가는 문에도 곧게 닿는다.
    let trace = |via: &[(usize, usize)]| -> Vec<(usize, usize)> {
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut at = a;
        let mut walk =
            |to: (usize, usize), vertical_first: bool, path: &mut Vec<(usize, usize)>| {
                let corner = if vertical_first {
                    (at.0, to.1)
                } else {
                    (to.0, at.1)
                };
                for stop in [corner, to] {
                    while at != stop {
                        path.push(at);
                        at.0 = at.0 + (at.0 < stop.0) as usize - (at.0 > stop.0) as usize;
                        at.1 = at.1 + (at.1 < stop.1) as usize - (at.1 > stop.1) as usize;
                    }
                }
            };
        for (k, &m) in via.iter().enumerate() {
            walk(
                m,
                if k == 0 { da.is_multiple_of(2) } else { false },
                &mut path,
            );
        }
        walk(b, !db.is_multiple_of(2), &mut path);
        path.push(b);
        path
    };
    // 길이 제 몸에 다가붙지 않는가: 길을 따라 여섯 칸 넘게 떨어진 두 칸이 네 칸 안에 있으면(세 칸 너비의 띠 둘이 맞닿는다)
    // 길이 아니라 빈터가 되거나, 갔다가 되돌아오는 막다른 가지가 된다.
    // 곧은 구간은 세 걸음 넘게: 한두 칸 비끼는 굽이는 띠가 겹쳐 굽이로 안 보이고 길만 뚱뚱해진다.
    let clean = |path: &[(usize, usize)]| -> bool {
        let apart = path.iter().enumerate().all(|(i, p)| {
            path.iter()
                .skip(i + 7)
                .all(|q| p.0.abs_diff(q.0).max(p.1.abs_diff(q.1)) >= 4)
        });
        let mut run = 0;
        let mut runs_ok = true;
        for k in 1..path.len() {
            let turn = k >= 2 && (path[k].0 == path[k - 1].0) != (path[k - 1].0 == path[k - 2].0);
            if turn {
                runs_ok &= run >= 3;
                run = 0;
            }
            run += 1;
        }
        apart && runs_ok && run >= 3
    };
    // 후보: 굽이 하나(어디든)와, 같은 줄이나 같은 칸에 놓인 굽이 둘(Z자·옆으로 비껴 갔다 돌아오기). 제 몸에 붙는 길은 `clean`이 거른다.
    let spots: Vec<(usize, usize)> = (3..=9)
        .flat_map(|y| (4..=15).map(move |x| (x, y)))
        .collect();
    let mut cands: Vec<Vec<(usize, usize)>> = spots.iter().map(|m| vec![*m]).collect();
    for &m in &spots {
        for &n in &spots {
            if m != n && (m.0 == n.0 || m.1 == n.1) {
                cands.push(vec![m, n]);
            }
        }
    }
    let want =
        t::PASSAGE_WALK.0 + rng.below((t::PASSAGE_WALK.1 - t::PASSAGE_WALK.0 + 1) as u64) as usize;
    let scored: Vec<(usize, &Vec<(usize, usize)>)> = cands
        .iter()
        .map(|v| (trace(v), v))
        .filter(|(p, _)| clean(p))
        .map(|(p, v)| (p.len().abs_diff(want), v))
        .collect();
    let best = scored.iter().map(|(d, _)| *d).min();
    let close: Vec<&Vec<(usize, usize)>> = scored
        .iter()
        .filter(|(d, _)| Some(*d) == best)
        .map(|(_, v)| *v)
        .collect();
    let via = if close.is_empty() {
        vec![(10, 6)]
    } else {
        close[rng.below(close.len() as u64) as usize].clone()
    };
    let path = trace(&via);
    // 쉼 자리: 굽이(둘이면 그 사이 한가운데).
    let bend = (
        (via[0].0 + via[via.len() - 1].0) / 2,
        (via[0].1 + via[via.len() - 1].1) / 2,
    );
    let mut open = |x: usize, y: usize| {
        if (1..=18).contains(&x) && (2..=10).contains(&y) {
            grid.set(ox + x, oy + y, Cell::Floor);
        }
    };
    for &(x, y) in &path {
        for dy in 0..3 {
            for dx in 0..3 {
                open(x + dx - 1, y + dy - 1);
            }
        }
    }
    // 쉼 자리: 굽이 둘레 5×5(모서리는 뺀다 — 둥글게).
    for dy in 0..5usize {
        for dx in 0..5usize {
            if !(dx % 4 == 0 && dy % 4 == 0) {
                open(bend.0 + dx - 2, bend.1 + dy - 2);
            }
        }
    }
    (path, bend)
}

/// 통로 방의 부술 것(0318) 하나~둘: 길 가장자리(가운데 줄 바로 옆 칸)에, 문 앞 세 칸과 굽이 한가운데는 비운다. 서로 두 칸 넘게 띄운다.
fn passage_breakables(
    grid: &Grid,
    props: &mut Vec<Prop>,
    room: &DRoom,
    path: &[(usize, usize)],
    seed: u64,
    biome: Biome,
) {
    use crate::room::Breakable;
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let mut rng = Rng::new(seed | 1);
    let (Some(&a), Some(&b)) = (path.first(), path.last()) else {
        return;
    };
    let far =
        |c: (usize, usize), p: (usize, usize), n: usize| c.0.abs_diff(p.0) + c.1.abs_diff(p.1) > n;
    let mut edge: Vec<(usize, usize)> = Vec::new();
    for y in 2..=10usize {
        for x in 1..=18usize {
            let on_path = path.contains(&(x, y));
            let beside = path
                .iter()
                .any(|p| p.0.abs_diff(x) <= 1 && p.1.abs_diff(y) <= 1);
            if !on_path
                && beside
                && grid.get(ox + x, oy + y) == Cell::Floor
                && far((x, y), a, 3)
                && far((x, y), b, 3)
            {
                edge.push((x, y));
            }
        }
    }
    let mut put: Vec<(usize, usize)> = Vec::new();
    for _ in 0..1 + rng.below(2) {
        for _ in 0..12 {
            if edge.is_empty() {
                return;
            }
            let c = edge[rng.below(edge.len() as u64) as usize];
            if put.iter().all(|p| far(c, *p, 2)) {
                put.push(c);
                props.push(Prop {
                    rect: cell_rect(ox + c.0, oy + c.1),
                    kind: PropKind::Breakable(if rng.chance(0.25) {
                        Breakable::Mound
                    } else {
                        local_breakable(biome)
                    }),
                });
                break;
            }
        }
    }
}

/// 부술 수 있는 것(0175) `n`개: 문 앞 십자 길·`KEEP` 자리·소품·덤불·그물 칸을 피해 바닥 칸에. 생김새는 지대 것이
/// 대부분, 가끔 흙더미. 소품이라 막고, 깨지면 빠진다(`World::prop_break`).
#[allow(clippy::too_many_arguments)]
fn breakables(
    grid: &Grid,
    props: &mut Vec<Prop>,
    avoid: &[Vec2],
    thorns: &[Vec2],
    webs: &[Vec2],
    room: &DRoom,
    seed: u64,
    biome: Biome,
    n: usize,
) {
    use crate::room::Breakable;
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let mut rng = Rng::new(seed | 1);
    let local = local_breakable(biome);
    for _ in 0..n {
        for _ in 0..12 {
            let x = 2 + rng.below(16) as usize;
            let y = 3 + rng.below(8) as usize;
            let c = cell_center(ox + x, oy + y);
            let free = !room.lane(x, y)
                && !KEEP.contains(&(x, y))
                && grid.get(ox + x, oy + y) == Cell::Floor
                && !props.iter().any(|p| p.rect.contains(c))
                && !thorns.contains(&c)
                && !avoid.iter().any(|a| a.distance(c) < 12.0)
                && !webs.contains(&c);
            if free {
                let kind = if rng.chance(0.25) {
                    Breakable::Mound
                } else {
                    local
                };
                props.push(Prop {
                    rect: cell_rect(ox + x, oy + y),
                    kind: PropKind::Breakable(kind),
                });
                break;
            }
        }
    }
}

/// 방에 적을 놓는 자리(지형이 틀이 아니면, 0257 전부터): 가장자리 쪽 여덟 — 가운데는 들어오는 플레이어 자리.
const SPOTS: [(usize, usize); 8] = [
    (4, 4),
    (15, 4),
    (4, 9),
    (15, 9),
    (10, 3),
    (10, 10),
    (3, 7),
    (16, 7),
];

/// 손으로 짠 방 틀(0257, D): 방 안 18×9(x 1..=18, y 2..=10). `#` 벽, `e` 적 자리, `.` 바닥.
/// 규칙: 문 앞 십자 길 — 가운데 두 열(x 9·10)과 가운데 두 줄(y 6·7) — 은 늘 비우고, 적 자리는 여섯 넘게, 문 곁(두 칸 안)엔 두지 않는다.
/// 좌우로 뒤집어 둘씩 쓴다(시험 `templates_keep_lanes_spots_and_connect`).
pub const TEMPLATES: [[&str; 9]; 6] = [
    // 네 기둥: 큰 기둥 넷 사이로 도는 길.
    [
        "..................",
        ".e..###....###..e.",
        "....###....###....",
        "......e....e......",
        "..................",
        "..................",
        "....###....###....",
        ".e..###....###..e.",
        "..................",
    ],
    // 두 능선: 위아래에서 내려온 능선 사이 좁은 목.
    [
        "......#....#......",
        ".e....#....#....e.",
        "......#....#.e....",
        "..##..........##..",
        "..................",
        "..................",
        "..##..........##..",
        ".e..e.#....#....e.",
        "......#....#......",
    ],
    // 계단 담: 위아래 담장 끝이 꺾여 들어온다.
    [
        "..................",
        ".e.####....####.e.",
        ".......#..#.......",
        "...e..........e...",
        "..................",
        "..................",
        "...e..........e...",
        ".e.####....####.e.",
        "..................",
    ],
    // 네 모서리 비탈: 모서리마다 비스듬한 벽.
    [
        ".#..............#.",
        ".##.e........e.##.",
        "..##..........##..",
        "......e...........",
        "..................",
        "..................",
        "..##.......e..##..",
        ".##.e........e.##.",
        ".#..............#.",
    ],
    // 긴 골짜기: 위·아래 띠가 긴 담으로 갈린다. 가운데로만 오간다.
    [
        "..................",
        ".e....e....e....e.",
        ".######....######.",
        "..................",
        "..................",
        "..................",
        ".######....######.",
        ".e....e....e....e.",
        "..................",
    ],
    // 섬: 작은 바위섬이 흩어진 방.
    [
        "..................",
        "..e..##....##..e..",
        ".#..............#.",
        "....e........e....",
        "..................",
        "..................",
        ".#..e........e..#.",
        "..................",
        "..e..##....##..e..",
    ],
];

/// 틀 `i`의 (x, y) 칸이 벽인가(방 칸, 뒤집기 반영).
fn template_wall(i: usize, flip: bool, x: usize, y: usize) -> bool {
    template_cell(i, flip, x, y) == b'#'
}

fn template_cell(i: usize, flip: bool, x: usize, y: usize) -> u8 {
    if !(1..=18).contains(&x) || !(2..=10).contains(&y) {
        return b'#';
    }
    let x = if flip { 19 - x } else { x };
    TEMPLATES[i][y - 2].as_bytes()[x - 1]
}

/// 그 방 지형의 적 자리(방 칸).
pub fn room_spots(layout: Layout) -> Vec<(usize, usize)> {
    match layout {
        Layout::Template(i, flip) => (2..=10)
            .flat_map(|y| (1..=18).map(move |x| (x, y)))
            .filter(|&(x, y)| template_cell(i as usize, flip, x, y) == b'e')
            .collect(),
        _ => SPOTS.to_vec(),
    }
}

/// 무리를 자리에 놓는다(0257): 뒷줄(던지기·혀·포자, `species::back_row`)은 들어오는 문에서 먼 자리부터, 나머지는 남은 자리를
/// 섞어서. 자리보다 많으면 처음부터 다시(둘이 한 자리에 — 곧 밀려 갈라선다).
fn place(
    kinds: &[Kind],
    spots: &[(usize, usize)],
    door: Option<(usize, Gate)>,
    rng: &mut Rng,
) -> Vec<(Kind, (usize, usize))> {
    // 들어오는 문의 한가운데(방 칸).
    let door_at = door.map(|(d, g)| {
        let c = g.center() / 16.0 - 0.5;
        match d {
            0 => (c, 0.0),
            1 => (19.0, c),
            2 => (c, 11.0),
            _ => (0.0, c),
        }
    });
    let mut order: Vec<usize> = (0..spots.len()).collect();
    for i in (1..order.len()).rev() {
        let j = rng.below(i as u64 + 1) as usize;
        order.swap(i, j);
    }
    let far = |i: usize| {
        door_at.map_or(0.0, |(dx, dy): (f32, f32)| {
            let (x, y) = spots[i];
            (x as f32 - dx).hypot(y as f32 - dy)
        })
    };
    let mut by_far = order.clone();
    by_far.sort_by(|a, b| far(*b).total_cmp(&far(*a)));
    let mut used = vec![false; spots.len()];
    let take = |list: &[usize], used: &mut Vec<bool>| -> usize {
        if used.iter().all(|u| *u) {
            used.iter_mut().for_each(|u| *u = false);
        }
        let i = *list.iter().find(|&&i| !used[i]).unwrap_or(&list[0]);
        used[i] = true;
        i
    };
    let mut out = Vec::new();
    for &k in kinds.iter().filter(|k| crate::species::back_row(**k)) {
        out.push((k, spots[take(&by_far, &mut used)]));
    }
    for &k in kinds.iter().filter(|k| !crate::species::back_row(**k)) {
        out.push((k, spots[take(&order, &mut used)]));
    }
    out
}

/// 적·보스·상자·출구·시작 자리(방 안 칸). 방 모양이 이 칸과 그 둘레 한 칸을 벽으로 만들지 않는다.
const KEEP: [(usize, usize); 14] = [
    (4, 4),
    (15, 4),
    (4, 9),
    (15, 9),
    (10, 3),
    (10, 10),
    (3, 7),
    (16, 7),
    (10, 4),
    (9, 6),
    (16, 3),
    (3, 3),
    (10, 6),
    (10, 8),
];

fn hash_at(at: (i32, i32)) -> u64 {
    (at.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (at.1 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
}

/// 방 지형(0244). 굴 모양(모서리·혹·바위 무리) 위에 얹는다. 모두 문 앞 십자 길과 `KEEP` 자리는 비운다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layout {
    /// 굴 그대로(0063).
    Plain,
    /// 뿌리 기둥: 네 사분면에 2×2 기둥(위)·2×1 기둥(아래). 돌아 들어가며 싸운다.
    Pillars,
    /// 골짜기: 위·아래 벽에서 내려오는 능선 둘(가운데 길에서 끊긴다). 방이 세 갈래로 나뉜다.
    Canyon,
    /// 돌밭: 한 칸짜리 돌 5~8개를 흩는다. 원거리 적의 탄을 막고, 돌진을 끊는다.
    Rubble,
    /// 손으로 짠 방 틀(0257): `TEMPLATES` 번호, 좌우 뒤집기. 굴 모양(모서리·혹·바위)도 틀이 대신한다.
    Template(u8, bool),
}

impl Layout {
    pub fn roll(rng: &mut Rng) -> Self {
        if rng.chance(t::TEMPLATE_CHANCE) {
            return Self::Template(rng.below(TEMPLATES.len() as u64) as u8, rng.chance(0.5));
        }
        let r = rng.unit();
        if r < t::LAYOUT_ODDS[0] {
            Self::Plain
        } else if r < t::LAYOUT_ODDS[1] {
            Self::Pillars
        } else if r < t::LAYOUT_ODDS[2] {
            Self::Canyon
        } else {
            Self::Rubble
        }
    }
}

/// 네모난 방을 굴처럼(0063): 모서리를 메우고, 가장자리에 1~2칸 혹을 내고, 가운데 쪽에 바위 무리를 하나 둔다.
/// 문 앞 십자 길(가로 5~8줄, 세로 8~11칸)과 `KEEP` 자리(둘레 한 칸까지)는 건드리지 않는다.
/// 다 만든 뒤 모든 바닥이 방 가운데에서 이어지는지 보고, 안 이어지면 네모로 되돌린다.
fn shape_room(grid: &mut Grid, room: &DRoom, seed: u64) {
    let (ox, oy) = (room.at.0 as usize * ROOM_W, room.at.1 as usize * ROOM_H);
    let (kind, layout) = (room.kind, room.layout);
    if let Layout::Template(i, flip) = layout {
        // 손으로 짠 틀(0257): 틀이 방 모양 전부. 이어짐은 시험이 본다(`templates_keep_lanes_spots_and_connect`).
        for y in 2..=10 {
            for x in 1..=18 {
                if template_wall(i as usize, flip, x, y) {
                    grid.set(ox + x, oy + y, Cell::Wall);
                }
            }
        }
        return;
    }
    let mut rng = Rng::new(seed | 1);
    // 넓은 방의 이음새 길은 여기서 치지 않는다(예전 그대로 — 튼 벽 곁의 모양은 방 모양이 정한다).
    let lane = |x: usize, y: usize| passage_lane(x, y, Hall::NONE) || room.approach(x, y);
    let kept = |x: usize, y: usize| {
        KEEP.iter()
            .any(|&(kx, ky)| kx.abs_diff(x) <= 1 && ky.abs_diff(y) <= 1)
    };
    let free = |x: usize, y: usize| {
        (1..=18).contains(&x) && (2..=10).contains(&y) && !lane(x, y) && !kept(x, y)
    };
    let before: Vec<Cell> = (0..ROOM_H)
        .flat_map(|y| (0..ROOM_W).map(move |x| (x, y)))
        .map(|(x, y)| grid.get(ox + x, oy + y))
        .collect();
    let mut wall = |x: usize, y: usize| {
        if free(x, y) {
            grid.set(ox + x, oy + y, Cell::Wall);
        }
    };
    // 모서리: 한 칸은 늘, 계단 한 칸 더는 반쯤.
    for (cx, cy, sx, sy) in [
        (1, 2, 1i32, 1i32),
        (18, 2, -1, 1),
        (1, 10, 1, -1),
        (18, 10, -1, -1),
    ] {
        wall(cx, cy);
        if rng.chance(0.6) {
            wall((cx as i32 + sx) as usize, cy);
        }
        if rng.chance(0.6) {
            wall(cx, (cy as i32 + sy) as usize);
        }
    }
    // 가장자리 혹: 위·아래 가장자리는 가로로, 왼·오른쪽은 세로로 2~4칸, 깊이 1(가끔 2).
    for edge in 0..4 {
        let n = 1 + rng.below(3);
        for _ in 0..n {
            let len = 2 + rng.below(3) as usize;
            let deep = if rng.chance(0.3) { 2 } else { 1 };
            match edge {
                0 | 1 => {
                    let x0 = 2 + rng.below(14) as usize;
                    for x in x0..(x0 + len).min(18) {
                        for d in 0..deep {
                            let y = if edge == 0 { 2 + d } else { 10 - d };
                            wall(x, y);
                        }
                    }
                }
                _ => {
                    let y0 = 3 + rng.below(6) as usize;
                    for y in y0..(y0 + len).min(10) {
                        for d in 0..deep {
                            let x = if edge == 2 { 1 + d } else { 18 - d };
                            wall(x, y);
                        }
                    }
                }
            }
        }
    }
    // 바위 무리(싸우는 방·보스방): 사분면 하나에 2~4칸.
    if matches!(kind, RoomKind::Combat | RoomKind::Boss) && rng.chance(0.7) {
        let (qx, qy) = (rng.below(2), rng.below(2));
        let (bx, by) = (
            if qx == 0 { 4 } else { 13 } + rng.below(3) as usize,
            if qy == 0 { 3 } else { 8 } + rng.below(2) as usize,
        );
        wall(bx, by);
        for _ in 0..1 + rng.below(3) {
            let (dx, dy) = DIRS[rng.below(4) as usize];
            wall((bx as i32 + dx) as usize, (by as i32 + dy) as usize);
        }
    }
    // 방 지형(0244).
    match layout {
        Layout::Plain => {}
        Layout::Pillars => {
            for (x, y) in PILLARS {
                wall(x, y);
            }
        }
        Layout::Canyon => {
            for x in [6, 13] {
                for y in [2, 3, 4, 9, 10] {
                    wall(x, y);
                }
            }
        }
        Layout::Template(..) => {}
        Layout::Rubble => {
            let n = 5 + rng.below(4);
            for _ in 0..n {
                for _ in 0..8 {
                    let (x, y) = (2 + rng.below(16) as usize, 3 + rng.below(7) as usize);
                    if free(x, y) {
                        wall(x, y);
                        break;
                    }
                }
            }
        }
    }
    // 모든 바닥이 가운데에서 이어지는가.
    let open = |g: &Grid, x: usize, y: usize| g.get(ox + x, oy + y) != Cell::Wall;
    let mut seen = vec![false; ROOM_W * ROOM_H];
    let mut q = std::collections::VecDeque::from([(10usize, 6usize)]);
    seen[6 * ROOM_W + 10] = true;
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in DIRS {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= ROOM_W as i32 || ny >= ROOM_H as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if !seen[ny * ROOM_W + nx] && open(grid, nx, ny) {
                seen[ny * ROOM_W + nx] = true;
                q.push_back((nx, ny));
            }
        }
    }
    let cut_off =
        (0..ROOM_H).any(|y| (0..ROOM_W).any(|x| open(grid, x, y) && !seen[y * ROOM_W + x]));
    if cut_off {
        for y in 0..ROOM_H {
            for x in 0..ROOM_W {
                grid.set(ox + x, oy + y, before[y * ROOM_W + x]);
            }
        }
    }
}

fn cell_rect(x: usize, y: usize) -> Rect {
    Rect::new(x as f32 * 16.0, y as f32 * 16.0, 16.0, 16.0)
}

fn distances(rooms: &[DRoom], from: (i32, i32)) -> Vec<u32> {
    let mut dist = vec![u32::MAX; rooms.len()];
    let idx = |at: (i32, i32)| rooms.iter().position(|r| r.at == at);
    let Some(s) = idx(from) else { return dist };
    dist[s] = 0;
    let mut q = std::collections::VecDeque::from([s]);
    while let Some(i) = q.pop_front() {
        for (d, (dx, dy)) in DIRS.iter().enumerate() {
            if !rooms[i].links[d] {
                continue;
            }
            if let Some(j) = idx((rooms[i].at.0 + dx, rooms[i].at.1 + dy)) {
                if dist[j] == u32::MAX {
                    dist[j] = dist[i] + 1;
                    q.push_back(j);
                }
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 흰 실 굴에만 흰 실 그물(0165). 덤불과 같은 규칙, 다른 지대엔 없다.
    #[test]
    fn webs_only_in_silk_warrens() {
        let silk = Params {
            biome: Biome::Silk,
            ..Params::new(1)
        };
        let mut any = false;
        for seed in 1..40 {
            let (_, room) = generate(seed, &silk);
            let (_, again) = generate(seed, &silk);
            assert_eq!(room.webs, again.webs, "seed {seed}");
            any |= !room.webs.is_empty();
            assert!(room.thorns.is_empty(), "흰 실 굴엔 덤불이 없다");
            for c in &room.webs {
                let (x, y) = (
                    ((c.x / 16.0) as i32).rem_euclid(ROOM_W as i32),
                    ((c.y / 16.0) as i32).rem_euclid(ROOM_H as i32),
                );
                assert!(
                    !(8..=11).contains(&x) && !(5..=8).contains(&y),
                    "seed {seed}: 길 위"
                );
                assert!(!room.props.iter().any(|p| p.rect.contains(*c)));
            }
            let (_, deep) = generate(
                seed,
                &Params {
                    biome: Biome::Deep,
                    ..silk
                },
            );
            assert!(deep.webs.is_empty());
        }
        assert!(any);
    }

    /// 물길 굴에만 물살(0275): 같은 시드면 같은 자리, 문 앞 길·소품 밖, 옆으로 흐르고 한 줄은 `STREAM_RUN_MIN`칸 넘게 이어진다.
    #[test]
    fn streams_only_in_water_burrows() {
        let water = Params {
            biome: Biome::Water,
            ..Params::new(1)
        };
        let (mut any, mut pools) = (false, false);
        for seed in 1..40 {
            let (dun, room) = generate(seed, &water);
            let (_, again) = generate(seed, &water);
            assert_eq!(room.streams, again.streams, "seed {seed}");
            any |= !room.streams.is_empty();
            assert!(room.thorns.is_empty() && room.webs.is_empty());
            for (c, d) in &room.streams {
                let (x, y) = (
                    ((c.x / 16.0) as i32).rem_euclid(ROOM_W as i32),
                    ((c.y / 16.0) as i32).rem_euclid(ROOM_H as i32),
                );
                // 문이 난 자리 앞 두 칸(문은 변 어디에나 난다, 0317).
                let r = dun.room(room_at(*c)).expect("물살은 방 안");
                let (xu, yu) = (x as usize, y as usize);
                let front = (0..4).any(|k| {
                    let g = r.gates[k].cells();
                    r.links[k]
                        && !r.hall.to(k)
                        && match k {
                            0 => g.contains(&xu) && y <= 3,
                            1 => g.contains(&yu) && x >= 17,
                            2 => g.contains(&xu) && y >= 9,
                            _ => g.contains(&yu) && x <= 2,
                        }
                });
                assert!(!front, "seed {seed}: 문 바로 앞");
                assert!(
                    !room.props.iter().any(|p| p.rect.contains(*c)),
                    "seed {seed}: 소품 위"
                );
                assert_eq!(d.x.abs() + d.y.abs(), 1.0, "가로나 세로로 흐른다");
                // 옆(꺾인 곳은 대각선 포함) 한 칸에 같은 물줄기가 이어진다(외톨이 칸 없음).
                let near = room.streams.iter().any(|(q, e)| {
                    e == d && q != c && (q.x - c.x).abs() <= 16.0 && (q.y - c.y).abs() <= 16.0
                });
                assert!(near, "seed {seed}: 외톨이 물살");
            }
            let (_, deep) = generate(
                seed,
                &Params {
                    biome: Biome::Deep,
                    ..water
                },
            );
            assert!(deep.streams.is_empty() && deep.pools.is_empty());
            // 고인 웅덩이(0275): 같은 시드면 같은 자리, 문 앞 길 밖, 물살과 한 칸 넘게 떨어진다.
            assert_eq!(room.pools, again.pools, "seed {seed}");
            pools |= !room.pools.is_empty();
            for p in &room.pools {
                let (x, y) = (
                    ((p.x / 16.0) as i32).rem_euclid(ROOM_W as i32),
                    ((p.y / 16.0) as i32).rem_euclid(ROOM_H as i32),
                );
                assert!(
                    !(8..=11).contains(&x) && !(5..=8).contains(&y),
                    "seed {seed}: 웅덩이가 길 위"
                );
                assert!(room
                    .streams
                    .iter()
                    .all(|(s, _)| (s.x - p.x).abs() > 32.0 || (s.y - p.y).abs() > 32.0));
            }
        }
        assert!(any && pools, "물살과 웅덩이가 어딘가엔 있다");
    }

    /// 뿌리 지대 굴에만 가시 덤불(0147). 문 앞 길·적 자리·소품 칸은 비우고, 같은 시드면 같은 자리.
    #[test]
    fn thorns_only_in_roots_and_off_the_lanes() {
        let roots = Params {
            biome: Biome::Roots,
            ..Params::new(1)
        };
        let mut any = false;
        for seed in 1..40 {
            let (d, room) = generate(seed, &roots);
            let (_, again) = generate(seed, &roots);
            assert_eq!(room.thorns, again.thorns, "seed {seed}");
            any |= !room.thorns.is_empty();
            for c in &room.thorns {
                let (cx, cy) = ((c.x / 16.0) as i32, (c.y / 16.0) as i32);
                let r = d
                    .rooms
                    .iter()
                    .find(|r| r.rect().contains(*c))
                    .expect("방 안");
                assert!(matches!(r.kind, RoomKind::Combat | RoomKind::Boss));
                let (x, y) = (
                    (cx - r.at.0 * ROOM_W as i32) as usize,
                    (cy - r.at.1 * ROOM_H as i32) as usize,
                );
                assert!(
                    !(8..=11).contains(&x) && !(5..=8).contains(&y),
                    "seed {seed}: 길 위"
                );
                assert!(!KEEP.contains(&(x, y)), "seed {seed}: 적 자리");
                assert!(!room.props.iter().any(|p| p.rect.contains(*c)));
            }
            let (_, deep) = generate(
                seed,
                &Params {
                    biome: Biome::Deep,
                    ..roots
                },
            );
            assert!(deep.thorns.is_empty());
        }
        assert!(any);
    }

    /// 실타래 칸(0147): 끝방 첫 적이 엘리트(생쥐 떼·포자버섯이 아님) + 졸개 둘까지.
    #[test]
    fn tangle_goal_room_starts_with_an_elite() {
        let prm = Params {
            rooms: 3,
            goal: Goal::Pack,
            elite: true,
            biome: Biome::Deep,
            ..Params::new(2)
        };
        for seed in 1..60 {
            let (d, _) = generate(seed, &prm);
            let goal = d.rooms.iter().find(|r| r.kind == RoomKind::Boss).unwrap();
            assert!(goal.elite);
            assert!(goal.enemies.len() <= 1 + t::ELITE_ESCORTS);
            assert!(!matches!(
                goal.enemies[0].0,
                Kind::HouseMouse | Kind::SporeCap
            ));
            assert!(d.rooms.iter().filter(|r| r.elite).count() == 1);
        }
    }

    #[test]
    fn named_boss_replaces_the_pack_and_keeps_the_layout() {
        let prm = Params {
            goal: Goal::Boss,
            ..Params::new(1)
        };
        let named = Params {
            boss: Some(Kind::Momo),
            ..prm
        };
        let (a, _) = generate(7, &prm);
        let (b, _) = generate(7, &named);
        let at = |d: &Dungeon| d.rooms.iter().map(|r| r.at).collect::<Vec<_>>();
        assert_eq!(at(&a), at(&b), "같은 시드 = 같은 굴");
        let boss = b.rooms.iter().find(|r| r.kind == RoomKind::Boss).unwrap();
        assert_eq!(boss.enemies.len(), 1);
        assert_eq!(boss.enemies[0].0, Kind::Momo);
        assert_eq!(b.boss, Some(Kind::Momo));
    }

    /// 지도(0315): 가 본 방과 그 문 너머 방만 — 문 너머 방은 종류·문을 모르고, 바닥 표지가 말하는 보상만 안다.
    #[test]
    fn chart_shows_visited_rooms_and_what_their_doors_lead_to() {
        for seed in 1..40 {
            let (mut d, _) = generate(seed, &Params::classic(1));
            let start = d.start;
            d.room_mut(start).unwrap().visited = true;
            let chart = d.chart(start);
            let links = d.room(start).unwrap().links;
            let doors = links.iter().filter(|l| **l).count();
            assert_eq!(chart.len(), 1 + doors, "seed {seed}: 시작방 + 문 너머 방");
            for m in &chart {
                let r = d.room(m.at).unwrap();
                if m.at == start {
                    assert_eq!(m.known, Known::Here);
                    assert_eq!(m.kind, Some(RoomKind::Start));
                    assert_eq!(m.doors, links);
                } else {
                    assert_eq!(m.known, Known::Glimpsed);
                    assert_eq!(m.kind, None, "안 가 본 방의 종류는 모른다");
                    assert_eq!(m.doors, [false; 4]);
                    assert_eq!(m.hall, Hall::NONE);
                    assert_eq!(m.bounty.map(|b| b.0), r.bounty, "바닥 표지와 같은 것");
                }
            }
            // 다 돌면 모든 방이 보이고, 비운 방의 보상 표시는 사라진다.
            for r in &mut d.rooms {
                r.visited = true;
                r.cleared = true;
            }
            let all = d.chart(start);
            assert_eq!(all.len(), d.rooms.len());
            assert!(all.iter().all(|m| m.bounty.is_none() && m.kind.is_some()));
            assert_eq!(all.iter().filter(|m| m.known == Known::Here).count(), 1);
        }
    }

    #[test]
    fn generates_connected_dungeon_with_one_boss() {
        for seed in 1..40 {
            let (d, room) = generate(seed, &Params::classic(1));
            assert!(d.rooms.len() >= 8, "seed {seed}");
            assert_eq!(
                d.rooms.iter().filter(|r| r.kind == RoomKind::Boss).count(),
                1
            );
            let dist = distances(&d.rooms, d.start);
            assert!(
                dist.iter().all(|x| *x != u32::MAX),
                "모든 방이 이어져야 한다 seed {seed}"
            );
            // 이어진 방 사이에는 문이 있고, 문 칸은 양쪽 방에 붙어 있다.
            let g = room.grid.as_ref().unwrap();
            for r in &d.rooms {
                let (ox, oy) = (r.at.0 as usize * ROOM_W, r.at.1 as usize * ROOM_H);
                if r.links[1] && !r.hall.to(1) {
                    let y = r.gates[1].at as usize;
                    assert_eq!(g.get(ox + ROOM_W - 1, oy + y), Cell::Door);
                    assert_eq!(g.get(ox + ROOM_W, oy + y), Cell::Door, "옆 방 왼쪽 문");
                }
            }
            // 시작 위치는 바닥.
            assert_eq!(room.cell_at(d.start_pos()), Some(Cell::Floor));
        }
    }

    /// 문 자리 흩기(0317): 문은 변 가운데를 벗어나고 일부는 넓게 트이지만, 맞닿은 두 방의 문 칸은 맞물리고, 모든 문 칸은
    /// 방 가운데에서 걸어서 닿는다(지대·깊이·굴 종류마다). 끝방으로 가는 문은 가운데 그대로, 시작방 출구는 문 접근로 밖.
    #[test]
    fn scattered_gates_line_up_and_reach_the_room_center() {
        let (mut moved, mut wide, mut all) = (0, 0, 0);
        let kinds = [
            Params::classic(1),
            Params::classic(3),
            Params::new(1),
            Params::new(2),
            Params {
                biome: Biome::Roots,
                ..Params::new(2)
            },
            Params {
                biome: Biome::Water,
                ..Params::new(3)
            },
        ];
        for seed in 1..80u64 {
            let prm = &kinds[seed as usize % kinds.len()];
            let (d, room) = generate(seed, prm);
            let g = room.grid.as_ref().unwrap();
            let goal = d
                .rooms
                .iter()
                .max_by_key(|r| {
                    distances(&d.rooms, d.start)[d.rooms.iter().position(|q| q.at == r.at).unwrap()]
                })
                .map(|r| r.at)
                .unwrap();
            for r in &d.rooms {
                let (ox, oy) = (r.at.0 as usize * ROOM_W, r.at.1 as usize * ROOM_H);
                // 가운데(통로 방은 쉼 자리)에서 걸어서 닿는 칸(문 칸까지).
                let from = r.nook.map_or((10usize, 6usize), |n| {
                    ((n.x / 16.0) as usize - ox, (n.y / 16.0) as usize - oy)
                });
                let mut seen = vec![false; ROOM_W * ROOM_H];
                let mut q = std::collections::VecDeque::from([from]);
                seen[from.1 * ROOM_W + from.0] = true;
                while let Some((x, y)) = q.pop_front() {
                    for (dx, dy) in DIRS {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= ROOM_W as i32 || ny >= ROOM_H as i32 {
                            continue;
                        }
                        let (nx, ny) = (nx as usize, ny as usize);
                        if !seen[ny * ROOM_W + nx] && g.get(ox + nx, oy + ny) != Cell::Wall {
                            seen[ny * ROOM_W + nx] = true;
                            q.push_back((nx, ny));
                        }
                    }
                }
                for dir in 0..4 {
                    if !r.links[dir] || r.hall.to(dir) {
                        continue;
                    }
                    let gate = r.gates[dir];
                    let next = d
                        .room((r.at.0 + DIRS[dir].0, r.at.1 + DIRS[dir].1))
                        .unwrap();
                    assert_eq!(next.gates[(dir + 2) % 4], gate, "seed {seed} 맞닿은 문");
                    let (lo, hi) = if dir.is_multiple_of(2) {
                        GATE_X
                    } else {
                        GATE_Y
                    };
                    assert!(
                        gate.len >= 2 && gate.at >= lo && gate.at + gate.len - 1 <= hi,
                        "seed {seed} 문 자리 {gate:?}"
                    );
                    if r.at == goal || next.at == goal {
                        assert_eq!(gate, Gate::mid(dir), "seed {seed} 끝방 문은 가운데");
                    }
                    // 문 줄 전체: 문 칸은 문, 그 밖의 벽 줄은 벽.
                    let line = |k: usize| match dir {
                        0 => (k, 1),
                        1 => (ROOM_W - 1, k),
                        2 => (k, ROOM_H - 1),
                        _ => (0, k),
                    };
                    let span = if dir.is_multiple_of(2) {
                        ROOM_W
                    } else {
                        ROOM_H
                    };
                    for k in 0..span {
                        let (x, y) = line(k);
                        let door = g.get(ox + x, oy + y) == Cell::Door;
                        assert_eq!(
                            door,
                            gate.cells().contains(&k),
                            "seed {seed} {:?} {dir}",
                            r.at
                        );
                        if door {
                            assert!(
                                seen[y * ROOM_W + x],
                                "seed {seed} {:?} 문 {dir}에 못 닿는다",
                                r.at
                            );
                        }
                    }
                    if r.kind == RoomKind::Start {
                        assert!(!r.approach(3, 3), "seed {seed} 출구가 문 길 위");
                    }
                    all += 1;
                    moved += (gate != Gate::mid(dir)) as u32;
                    wide += (gate.len > 2) as u32;
                }
            }
        }
        assert!(
            moved * 2 > all,
            "문 대부분은 가운데를 벗어난다: {moved}/{all}"
        );
        assert!(
            wide * 10 > all && wide * 2 < all,
            "넓게 튼 문은 일부: {wide}/{all}"
        );
    }

    /// 갈림길 방(0319): 다음 칸이 둘·셋인 굴은 끝방 곁에 갈림길 방 하나를 붙이고 그 수만큼 구멍을 낸다(왼쪽부터). 끝방에는 구멍이 없다.
    /// 구멍은 모두 문에서 걸어서 닿고, 방에는 싸움·소품이 없다. 갈래가 하나 아래면 갈림길 방이 없고 굴은 예전 그대로다.
    #[test]
    fn fork_rooms_hang_off_the_goal_room_with_a_hole_per_choice() {
        let kinds = [
            Params {
                rooms: 6,
                halls: 1,
                passages: 1,
                ..Params::new(1)
            },
            Params {
                rooms: 4,
                goal: Goal::Treasure,
                ..Params::new(1)
            },
            Params {
                rooms: 2,
                goal: Goal::Spring,
                ..Params::new(1)
            },
        ];
        let mut moved = 0;
        let mut total = 0;
        for base in kinds {
            for seed in 1..80u64 {
                let (plain, pr) = generate(seed, &Params { forks: 1, ..base });
                assert!(plain.forks.is_empty());
                assert!(plain.rooms.iter().all(|r| r.kind != RoomKind::Fork));
                let plain_exits = pr.grid.as_ref().unwrap().find(Cell::Exit).len();
                assert_eq!(
                    plain_exits,
                    usize::from(base.goal != Goal::Pack),
                    "seed {seed} 갈래 하나: 상자·샘 굴은 처음부터 출구 하나, 무리 굴은 비운 뒤"
                );
                for n in 2..=3usize {
                    let (d, room) = generate(seed, &Params { forks: n, ..base });
                    let g = room.grid.as_ref().unwrap();
                    let forks: Vec<&DRoom> = d
                        .rooms
                        .iter()
                        .filter(|r| r.kind == RoomKind::Fork)
                        .collect();
                    assert_eq!(forks.len(), 1, "seed {seed} 갈림길 방 하나");
                    let f = forks[0];
                    assert_eq!(f.links.iter().filter(|l| **l).count(), 1);
                    assert!(f.cleared && f.enemies.is_empty() && f.bounty.is_none());
                    let back = (0..4).find(|&k| f.links[k]).unwrap();
                    let end = d
                        .room((f.at.0 + DIRS[back].0, f.at.1 + DIRS[back].1))
                        .unwrap();
                    assert!(
                        matches!(
                            (end.kind, base.goal),
                            (RoomKind::Boss, Goal::Pack)
                                | (RoomKind::Treasure, Goal::Treasure)
                                | (RoomKind::Rest, Goal::Spring)
                        ),
                        "seed {seed} 갈림길은 끝방 곁({:?})",
                        end.kind
                    );
                    assert_eq!(f.gates[back], Gate::mid(back), "끝방 문은 가운데");
                    assert_eq!(d.fork_door(), Some(end.door_pos((back + 2) % 4)));
                    // 구멍: 수·차례·자리.
                    assert_eq!(d.forks.len(), n);
                    assert!(d
                        .forks
                        .windows(2)
                        .all(|w| w[0].x < w[1].x && w[0].y == w[1].y));
                    let exits = g.find(Cell::Exit);
                    assert_eq!(exits.len(), n, "seed {seed} 구멍은 갈림길 방에만");
                    for (k, h) in d.forks.iter().enumerate() {
                        assert!(f.rect().contains(*h));
                        assert!(exits.iter().any(|e| (*e - *h).length() < 1.0));
                        assert_eq!(d.fork_index(*h), k);
                        // 표지 자리(구멍 아래 칸)는 바닥.
                        assert_eq!(
                            g.get((h.x / 16.0) as usize, (h.y / 16.0) as usize + 1),
                            Cell::Floor
                        );
                    }
                    // 문에서 구멍마다 걸어서 닿는다. 방 안에 소품은 없다.
                    assert!(!room.props.iter().any(|p| f.rect().overlaps(&p.rect)));
                    let (ox, oy) = (f.at.0 as usize * ROOM_W, f.at.1 as usize * ROOM_H);
                    let door = f.door_pos(back);
                    let start = ((door.x / 16.0) as usize, (door.y / 16.0) as usize);
                    let mut seen = vec![start];
                    let mut queue = vec![start];
                    while let Some((x, y)) = queue.pop() {
                        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                            if nx < ox as i32
                                || ny < oy as i32
                                || nx >= (ox + ROOM_W) as i32
                                || ny >= (oy + ROOM_H) as i32
                            {
                                continue;
                            }
                            let c = (nx as usize, ny as usize);
                            if g.get(c.0, c.1) != Cell::Wall && !seen.contains(&c) {
                                seen.push(c);
                                queue.push(c);
                            }
                        }
                    }
                    for h in &d.forks {
                        let c = ((h.x / 16.0) as usize, (h.y / 16.0) as usize);
                        assert!(seen.contains(&c), "seed {seed} 구멍에 닿는다");
                    }
                    // 흙길: 문턱에서 시작해 구멍 아래 칸마다 들른다.
                    assert_eq!(f.trail.first(), Some(&door));
                    for h in &d.forks {
                        assert!(f.trail.iter().any(|t| *t == *h + vec2(0.0, 16.0)));
                    }
                    // 갈림길 방을 뺀 나머지는 갈래 하나인 굴과 같다(끝방이 막혀 다른 방이 끝방이 된 굴만 빼고).
                    total += 1;
                    let same = plain.rooms.len() + 1 == d.rooms.len()
                        && plain
                            .rooms
                            .iter()
                            .zip(&d.rooms)
                            .all(|(a, b)| a.at == b.at && a.kind == b.kind);
                    moved += usize::from(!same);
                }
            }
        }
        assert!(
            moved * 10 < total,
            "끝방이 바뀐 굴은 드물다({moved}/{total})"
        );
    }

    /// 통로 방(0318): 싸움방 수는 그대로고(통로만큼 방이 는다), 통로는 문이 꼭 둘·적 없음·이미 비움·끝방 아님, 통로끼리 맞닿지 않는다.
    /// 길은 두 문을 잇고(문 칸에서 문 칸까지 걸어서 닿는다) 방의 대부분은 벽, 쉼 자리는 바닥, 부술 것은 길 위 바닥에 하나~둘.
    #[test]
    fn passages_wind_between_two_doors_and_keep_the_fight_count() {
        let mut seen = 0;
        for seed in 1..80u64 {
            let with = Params {
                passages: 2,
                rooms: 7,
                halls: 1,
                ..Params::new(1)
            };
            let (d, room) = generate(seed, &with);
            let (plain, _) = generate(
                seed,
                &Params {
                    passages: 0,
                    ..with
                },
            );
            let fights = |d: &Dungeon| {
                d.rooms
                    .iter()
                    .filter(|r| matches!(r.kind, RoomKind::Combat | RoomKind::Boss))
                    .count()
            };
            assert_eq!(fights(&d), fights(&plain), "seed {seed} 싸움방 수");
            let dist = distances(&d.rooms, d.start);
            assert!(dist.iter().all(|x| *x != u32::MAX), "seed {seed} 이어짐");
            let g = room.grid.as_ref().unwrap();
            for r in d.rooms.iter().filter(|r| r.kind == RoomKind::Passage) {
                seen += 1;
                let doors: Vec<usize> = (0..4).filter(|&k| r.links[k]).collect();
                assert_eq!(doors.len(), 2, "seed {seed} 문 둘");
                assert!(r.cleared && r.enemies.is_empty() && r.reserve.is_empty());
                assert!(r.bounty.is_none() && !r.hall.any());
                for &k in &doors {
                    let n = d.room((r.at.0 + DIRS[k].0, r.at.1 + DIRS[k].1)).unwrap();
                    assert_ne!(n.kind, RoomKind::Passage, "seed {seed} 통로끼리 맞닿음");
                    assert_eq!(r.gates[k].len, 2, "seed {seed} 통로 문은 두 칸");
                }
                let (ox, oy) = (r.at.0 as usize * ROOM_W, r.at.1 as usize * ROOM_H);
                let door_cell = |k: usize| {
                    let a = r.gates[k].at as usize;
                    match k {
                        0 => (a, 1),
                        1 => (ROOM_W - 1, a),
                        2 => (a, ROOM_H - 1),
                        _ => (0, a),
                    }
                };
                // 한 문에서 다른 문까지(소품이 막은 칸은 피해서) 걸어서 닿는다.
                let blocked = |x: usize, y: usize| {
                    g.get(ox + x, oy + y) == Cell::Wall
                        || room
                            .props
                            .iter()
                            .any(|p| p.rect.contains(cell_center(ox + x, oy + y)))
                };
                let mut seen_cell = vec![false; ROOM_W * ROOM_H];
                let s = door_cell(doors[0]);
                let mut q = std::collections::VecDeque::from([s]);
                seen_cell[s.1 * ROOM_W + s.0] = true;
                while let Some((x, y)) = q.pop_front() {
                    for (dx, dy) in DIRS {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= ROOM_W as i32 || ny >= ROOM_H as i32 {
                            continue;
                        }
                        let (nx, ny) = (nx as usize, ny as usize);
                        if !seen_cell[ny * ROOM_W + nx] && !blocked(nx, ny) {
                            seen_cell[ny * ROOM_W + nx] = true;
                            q.push_back((nx, ny));
                        }
                    }
                }
                let e = door_cell(doors[1]);
                assert!(
                    seen_cell[e.1 * ROOM_W + e.0],
                    "seed {seed} {:?} 길이 끊김",
                    r.at
                );
                let floor = (2..=10)
                    .flat_map(|y| (1..=18).map(move |x| (x, y)))
                    .filter(|&(x, y)| g.get(ox + x, oy + y) == Cell::Floor)
                    .count();
                assert!((40..=110).contains(&floor), "seed {seed} 길 넓이 {floor}");
                let nook = r.nook.expect("쉼 자리");
                assert_eq!(room.cell_at(nook), Some(Cell::Floor));
                assert!(r.rect().contains(nook));
                let n = room
                    .props
                    .iter()
                    .filter(|p| r.rect().contains(p.rect.center()))
                    .inspect(|p| {
                        assert!(matches!(p.kind, PropKind::Breakable(_)));
                        assert_eq!(room.cell_at(p.rect.center()), Some(Cell::Floor));
                        assert!(
                            p.rect.center().distance(nook) > 12.0,
                            "쉼 자리 한가운데는 비운다"
                        );
                    })
                    .count();
                assert!((1..=2).contains(&n), "seed {seed} 부술 것 {n}");
            }
        }
        assert!(seen > 80, "통로가 대부분의 굴에 있다: {seen}");
    }

    /// 방 모양(0063): 적·상자·출구 자리와 문 앞 길은 바닥이고, 방 안 바닥은 다 이어지며, 대부분 방은 네모가 아니다.
    #[test]
    fn shaped_rooms_keep_spawns_and_stay_connected() {
        let mut shaped = 0;
        let mut total = 0;
        for seed in 1..60 {
            let (d, room) = generate(seed, &Params::classic(2));
            let g = room.grid.as_ref().unwrap();
            for r in &d.rooms {
                let (ox, oy) = (r.at.0 as usize * ROOM_W, r.at.1 as usize * ROOM_H);
                if r.kind == RoomKind::Passage {
                    // 통로 방(0318)은 `passages_wind_between_two_doors_and_keep_the_fight_count`가 본다.
                    continue;
                }
                if let Layout::Template(..) = r.layout {
                    // 틀 방(0257)은 `templates_keep_lanes_spots_and_connect`가 본다. 적은 바닥에.
                    for (_, p) in r.enemies.iter().chain(r.reserve.iter().flatten()) {
                        assert_ne!(room.cell_at(*p), Some(Cell::Wall), "틀 방 적은 바닥에");
                    }
                    total += 1;
                    shaped += 1;
                    continue;
                }
                for &(x, y) in &KEEP {
                    assert_ne!(
                        g.get(ox + x, oy + y),
                        Cell::Wall,
                        "seed {seed} 방 {:?} 자리 ({x}, {y})",
                        r.at
                    );
                }
                for (_, p) in &r.enemies {
                    assert_ne!(room.cell_at(*p), Some(Cell::Wall), "적은 바닥에");
                }
                // 문 앞 십자 길.
                for x in 1..19 {
                    for y in 5..=8 {
                        assert_ne!(g.get(ox + x, oy + y), Cell::Wall, "가로 길 seed {seed}");
                    }
                }
                let walls = (2..=10)
                    .flat_map(|y| (1..=18).map(move |x| (x, y)))
                    .filter(|&(x, y)| g.get(ox + x, oy + y) == Cell::Wall)
                    .count();
                total += 1;
                if walls > 0 {
                    shaped += 1;
                }
            }
        }
        assert!(
            shaped * 10 >= total * 8,
            "대부분 방이 네모가 아니다: {shaped}/{total}"
        );
    }

    /// 부술 수 있는 것(0175): 모든 지대의 굴에 있고, 바닥 칸·길 밖·적 자리 밖에, 다른 소품과 겹치지 않으며,
    /// 같은 시드면 같은 자리. 생김새는 지대 것 아니면 흙더미.
    #[test]
    fn breakables_sit_on_floor_off_the_lanes_in_every_biome() {
        use crate::room::Breakable;
        for (biome, local) in [
            (Biome::Meadow, Breakable::Mound),
            (Biome::Roots, Breakable::Gall),
            (Biome::Deep, Breakable::RockPile),
            (Biome::Silk, Breakable::SilkBall),
            (Biome::Water, Breakable::RiverStone),
        ] {
            let prm = Params {
                biome,
                ..Params::new(1)
            };
            for seed in 1..12 {
                let (d, room) = generate(seed, &prm);
                let (_, again) = generate(seed, &prm);
                let brk = |r: &Room| {
                    r.props
                        .iter()
                        .filter_map(|p| match p.kind {
                            PropKind::Breakable(b) => Some((p.rect, b)),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                };
                let list = brk(&room);
                assert_eq!(list, brk(&again), "seed {seed}");
                assert!(
                    list.len() >= d.rooms.len() / 2,
                    "seed {seed}: 곳곳에 — {}",
                    list.len()
                );
                for (rect, b) in &list {
                    assert!(*b == local || *b == Breakable::Mound);
                    let c = rect.center();
                    let g = room.grid.as_ref().unwrap();
                    assert_eq!(
                        g.get((c.x / 16.0) as usize, (c.y / 16.0) as usize),
                        Cell::Floor
                    );
                    let r = d
                        .rooms
                        .iter()
                        .find(|r| r.rect().contains(c))
                        .expect("방 안");
                    let (x, y) = (
                        ((c.x / 16.0) as i32 - r.at.0 * ROOM_W as i32) as usize,
                        ((c.y / 16.0) as i32 - r.at.1 * ROOM_H as i32) as usize,
                    );
                    assert!(
                        !(8..=11).contains(&x) && !(5..=8).contains(&y),
                        "seed {seed}: 길 위"
                    );
                    assert!(!KEEP.contains(&(x, y)), "seed {seed}: 적 자리");
                    assert_eq!(
                        room.props.iter().filter(|p| p.rect.contains(c)).count(),
                        1,
                        "seed {seed}: 겹침"
                    );
                    assert!(!room.thorns.contains(&c) && !room.webs.contains(&c));
                }
            }
        }
    }

    /// 넓은 방(0244): 짝은 서로를 가리키는 이어진 싸움방 둘이고, 사이 벽이 트여 있으며, 카메라 사각형은 둘을 합친 것.
    /// 길의 굴(방 여섯)이면 대부분 넓은 방이 하나 있다.
    #[test]
    fn camera_peeks_only_towards_doors() {
        for seed in 0..40u64 {
            let (d, _) = generate(seed, &Params::classic(1));
            for r in &d.rooms {
                let (a, p) = (d.area(r.at), d.peek_area(r.at));
                assert!(
                    p.x <= a.x && p.y <= a.y && p.right() >= a.right() && p.bottom() >= a.bottom()
                );
                if r.hall.any() {
                    continue;
                }
                // 넓은 방이 아니면: 문이 난 쪽으로만, 정해진 만큼.
                let grew = [
                    a.y - p.y,
                    p.right() - a.right(),
                    p.bottom() - a.bottom(),
                    a.x - p.x,
                ];
                let by = [t::PEEK_Y, t::PEEK_X, t::PEEK_Y, t::PEEK_X];
                for dir in 0..4 {
                    let want = if r.links[dir] { by[dir] } else { 0.0 };
                    assert_eq!(grew[dir], want, "씨앗 {seed} 방 {:?} 쪽 {dir}", r.at);
                }
            }
        }
    }

    #[test]
    fn halls_pair_two_linked_combat_rooms_with_an_open_seam() {
        let prm = Params {
            rooms: 6,
            halls: 1,
            ..Params::new(1)
        };
        let mut with_hall = 0;
        for seed in 1..60 {
            let (d, room) = generate(seed, &prm);
            let g = room.grid.as_ref().unwrap();
            let halls: Vec<_> = d.rooms.iter().filter(|r| r.hall.any()).collect();
            assert!(halls.len() == 0 || halls.len() == 2, "seed {seed}");
            if halls.is_empty() {
                continue;
            }
            with_hall += 1;
            for r in &halls {
                let k = (0..4).find(|&k| r.hall.to(k)).unwrap();
                assert_eq!(r.hall.0.iter().filter(|b| **b).count(), 1, "짝은 하나");
                assert!(r.links[k], "이어진 쌍");
                assert_eq!(r.kind, RoomKind::Combat);
                let p = d.group(r.at)[1];
                assert_eq!(d.group(p), vec![p, r.at], "서로를 가리킨다");
                let area = d.area(r.at);
                assert!(area.w > room_rect(r.at).w || area.h > room_rect(r.at).h);
                assert!(d.inside(r.at, d.room(p).unwrap().interior().center()));
                assert!(d.notch(r.at).is_none());
            }
            // 사이 벽이 트였다: 한쪽 방 가운데에서 짝 방 가운데까지 바닥으로 걸어갈 수 있다(문 칸 없이).
            let (a, b) = (halls[0].at, d.group(halls[0].at)[1]);
            let cell = |at: (i32, i32)| (at.0 as usize * ROOM_W + 10, at.1 as usize * ROOM_H + 6);
            let (from, to) = (cell(a), cell(b));
            let mut seen = std::collections::HashSet::from([from]);
            let mut q = std::collections::VecDeque::from([from]);
            while let Some((x, y)) = q.pop_front() {
                for (dx, dy) in DIRS {
                    let n = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                    if g.get(n.0, n.1) == Cell::Floor && seen.insert(n) {
                        q.push_back(n);
                    }
                }
            }
            assert!(seen.contains(&to), "seed {seed}: 문 없이 이어진다");
        }
        assert!(with_hall * 10 >= 59 * 6, "넓은 방이 자주: {with_hall}/59");
    }

    /// 잠기지 않는 싸움방(0321): 표시만 한다 — 굴의 방·적·보상·지형은 표시가 없는 굴과 점 하나까지 같다. 고른 방은 넓은 방·끝방이
    /// 아닌 다 잡기 싸움방이고, 문이 둘 넘는 후보가 있으면 그중에서 고른다. 굴마다 하나까지, 반 넘는 굴에 나온다.
    #[test]
    fn open_rooms_only_mark_a_clear_fight_room() {
        let (mut dens, mut with) = (0, 0);
        for biome in [Biome::Meadow, Biome::Roots, Biome::Deep] {
            for seed in 1..200u64 {
                let plain = Params {
                    rooms: 6,
                    halls: 1,
                    sprawl: true,
                    passages: 1,
                    biome,
                    ..Params::new(1)
                };
                let (was, was_room) = generate(seed, &plain);
                let (d, room) = generate(seed, &Params { open: 1, ..plain });
                dens += 1;
                let mut same = d.rooms.clone();
                for r in &mut same {
                    r.open = false;
                }
                assert_eq!(
                    format!("{same:?}"),
                    format!("{:?}", was.rooms),
                    "seed {seed}"
                );
                assert_eq!(room.solids, was_room.solids, "seed {seed}");
                assert!(was.rooms.iter().all(|r| !r.open && !r.woke));
                let open: Vec<&DRoom> = d.rooms.iter().filter(|r| r.open).collect();
                assert!(open.len() <= 1);
                let fits = |r: &DRoom| {
                    r.kind == RoomKind::Combat
                        && !r.hall.any()
                        && !r.elite
                        && r.encounter == Encounter::Clear
                        && !r.enemies.is_empty()
                };
                let doors = |r: &DRoom| r.links.iter().filter(|l| **l).count();
                if let Some(r) = open.first() {
                    with += 1;
                    assert!(fits(r) && r.reserve.is_empty() && !r.woke, "seed {seed}");
                    if d.rooms.iter().any(|q| fits(q) && doors(q) >= 2) {
                        assert!(doors(r) >= 2, "물러설 문이 있는 방을 먼저: seed {seed}");
                    }
                    assert!(!d.chasing());
                }
            }
        }
        assert!(
            with * 2 > dens && with < dens,
            "열린 싸움방이 나온 굴 {with}/{dens}"
        );
    }

    /// 큰 방·ㄱ자 방(0320): 넓은 방 짝이 곁의 빈 칸으로 자란다 — 방 배치와 싸움 수는 그대로, 덧붙인 칸은 바깥 문이 없고
    /// 처음엔 비어 있다가 제 무리가 뒤 물결로 솟는다. ㄱ자는 빈 모서리 칸을 알고, 세 모양이 다 나온다.
    #[test]
    fn halls_grow_into_bends_and_squares_on_spare_cells() {
        let mut shapes = [0usize; 5];
        for biome in [Biome::Meadow, Biome::Roots] {
            for seed in 1..160u64 {
                let plain = Params {
                    rooms: 6,
                    halls: 1,
                    biome,
                    ..Params::new(1)
                };
                let (was, _) = generate(seed, &plain);
                let (d, room) = generate(
                    seed,
                    &Params {
                        sprawl: true,
                        ..plain
                    },
                );
                let g = room.grid.as_ref().unwrap();
                // 방 배치는 그대로: 예전 방들이 같은 자리·같은 종류·같은 처음 무리로 앞에 있다.
                assert!(d.rooms.len() >= was.rooms.len());
                for (a, b) in was.rooms.iter().zip(&d.rooms) {
                    assert_eq!((a.at, a.kind), (b.at, b.kind), "seed {seed}");
                    assert_eq!(a.enemies, b.enemies, "seed {seed} {:?}", a.at);
                    assert_eq!(a.gates, b.gates, "seed {seed} {:?}", a.at);
                }
                let annex = &d.rooms[was.rooms.len()..];
                let Some(first) = d.rooms.iter().find(|r| r.hall.any()) else {
                    assert!(annex.is_empty());
                    continue;
                };
                let cells = d.group(first.at);
                assert_eq!(cells.len(), 2 + annex.len(), "seed {seed}");
                assert!((2..=4).contains(&cells.len()));
                shapes[cells.len()] += 1;
                assert_eq!(
                    d.rooms.iter().filter(|r| r.hall.any()).count(),
                    cells.len(),
                    "넓은 방은 하나"
                );
                for r in annex {
                    assert_eq!(r.kind, RoomKind::Combat);
                    assert_eq!(
                        r.links, r.hall.0,
                        "seed {seed}: 덧붙인 칸에는 바깥 문이 없다"
                    );
                    assert!(r.enemies.is_empty() && r.encounter == Encounter::Waves);
                    assert!(r.reserve.len() == 1 && !r.reserve[0].is_empty());
                    assert!(
                        r.bounty.is_none() || cells.iter().all(|c| (r.at.1, r.at.0) <= (c.1, c.0))
                    );
                }
                // 튼 벽은 서로 맞물리고, 맏칸에만 곁방 보상.
                for c in &cells {
                    let r = d.room(*c).unwrap();
                    for k in 0..4 {
                        if r.hall.to(k) {
                            let n = d.room((c.0 + DIRS[k].0, c.1 + DIRS[k].1)).unwrap();
                            assert!(r.links[k] && n.hall.to((k + 2) % 4));
                        }
                    }
                }
                let with_bounty: Vec<_> = cells
                    .iter()
                    .filter(|c| d.room(**c).unwrap().bounty.is_some())
                    .collect();
                assert_eq!(
                    with_bounty,
                    vec![cells.iter().min_by_key(|c| (c.1, c.0)).unwrap()]
                );
                // 감싼 사각형·빈 모서리·잠그는 안쪽·떨어진 것의 자리.
                let area = d.area(first.at);
                let notch = d.notch(first.at);
                match cells.len() {
                    2 => assert!(notch.is_none()),
                    3 => {
                        let n = notch.expect("ㄱ자는 빈 모서리를 안다");
                        assert_eq!((area.w, area.h), (640.0, 384.0));
                        assert!(area.contains(n.center()));
                        assert!(cells.iter().all(|c| room_rect(*c) != n));
                        for c in &cells {
                            let h = d.hold(room_rect(*c).center());
                            let over = h.intersect(n).map_or(0.0, |r| r.w * r.h);
                            assert!(over < 1.0, "떨어진 것은 빈 칸으로 가지 않는다");
                            assert!(h.contains(room_rect(*c).center()));
                        }
                    }
                    _ => {
                        assert!(notch.is_none());
                        assert_eq!((area.w, area.h), (640.0, 384.0));
                        assert_eq!(d.hold(room_rect(cells[0]).center()), area);
                    }
                }
                for c in &cells {
                    assert_eq!(d.area(*c), area);
                    assert_eq!(d.notch(*c), notch);
                    assert!(d.inside(first.at, d.room(*c).unwrap().interior().center()));
                    // 문 칸(벽 줄)에 서 있는 동안은 아직 안쪽이 아니다.
                    let r = d.room(*c).unwrap();
                    for k in (0..4).filter(|&k| r.links[k] && !r.hall.to(k)) {
                        let out = r.door_pos(k) + vec2(DIRS[k].0 as f32, DIRS[k].1 as f32) * 12.0;
                        assert!(
                            !d.inside(first.at, out),
                            "seed {seed}: 문턱은 안쪽이 아니다"
                        );
                    }
                }
                // 칸 가운데끼리 문 칸 없이 바닥으로 이어진다.
                let cell =
                    |at: (i32, i32)| (at.0 as usize * ROOM_W + 10, at.1 as usize * ROOM_H + 6);
                let from = cell(cells[0]);
                let mut seen = std::collections::HashSet::from([from]);
                let mut q = std::collections::VecDeque::from([from]);
                while let Some((x, y)) = q.pop_front() {
                    for (dx, dy) in DIRS {
                        let n = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                        if g.get(n.0, n.1) == Cell::Floor && seen.insert(n) {
                            q.push_back(n);
                        }
                    }
                }
                for c in &cells {
                    assert!(seen.contains(&cell(*c)), "seed {seed}: {c:?}까지 문 없이");
                }
                // 적 수도 그대로: 덧붙인 칸의 물결은 원래 칸의 물결을 대신한다(뒤 물결은 둘).
                let foes = |d: &Dungeon, at: (i32, i32)| -> (usize, usize) {
                    let rooms: Vec<&DRoom> =
                        d.group(at).iter().map(|c| d.room(*c).unwrap()).collect();
                    (
                        rooms.iter().map(|r| r.enemies.len()).sum(),
                        rooms.iter().flat_map(|r| &r.reserve).count(),
                    )
                };
                let (now, then) = (foes(&d, first.at), foes(&was, first.at));
                assert_eq!(now.0, then.0, "seed {seed}: 처음 무리");
                assert_eq!((now.1, then.1), (2, 2), "seed {seed}: 뒤 물결은 둘");
                let later = |d: &Dungeon| -> usize {
                    d.group(first.at)
                        .iter()
                        .flat_map(|c| &d.room(*c).unwrap().reserve)
                        .map(Vec::len)
                        .sum()
                };
                assert_eq!(later(&d), later(&was), "seed {seed}: 뒤 물결의 적 수");
                // 싸움 수는 그대로: 넓은 방 하나 + 그 밖의 싸움방.
                let fights = |d: &Dungeon| {
                    d.rooms
                        .iter()
                        .filter(|r| matches!(r.kind, RoomKind::Combat | RoomKind::Boss))
                        .filter(|r| !r.hall.any())
                        .count()
                };
                assert_eq!(fights(&was), fights(&d));
            }
        }
        let total: usize = shapes.iter().sum();
        assert!(shapes[2] * 6 >= total, "둘짜리도 남는다: {shapes:?}");
        assert!(shapes[3] * 5 >= total, "ㄱ자가 나온다: {shapes:?}");
        assert!(shapes[4] * 8 >= total, "2×2가 나온다: {shapes:?}");
    }

    /// ㄱ자 방의 카메라(0320): 팔 끝에서는 그 칸에 묶이고, 빈 모서리 칸은 비스듬한 선 너머로 보이지 않으며, 플레이어가 조금
    /// 움직이면 카메라도 조금만 움직인다(팔 사이에서 튀지 않는다).
    #[test]
    fn bent_hall_camera_skirts_the_empty_corner() {
        let view = vec2(t::VIEW_W, t::VIEW_H);
        let b = Rect::new(0.0, 0.0, 640.0, 384.0);
        let clamp = |want: Vec2| {
            vec2(
                want.x.clamp(b.x, b.right() - view.x),
                want.y.clamp(b.y, b.bottom() - view.y),
            )
        };
        for (nx, ny) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let notch = room_rect((nx, ny));
            let shown = |p: Vec2| Rect::new(p.x, p.y, view.x, view.y).intersect(notch);
            // 빈 칸과 가로로 이웃한 칸·세로로 이웃한 칸의 한가운데: 화면이 그 칸에 묶인다.
            for arm in [(1 - nx, ny), (nx, 1 - ny)] {
                let p = skirt(clamp(room_rect(arm).center() - view / 2.0), view, b, notch);
                assert!(shown(p).is_none_or(|r| r.w * r.h < 1.0), "{arm:?} {p:?}");
            }
            let mut worst = 0.0f32;
            let mut prev_row: Vec<Vec2> = Vec::new();
            for y in 0..=96 {
                let mut row: Vec<Vec2> = Vec::new();
                for x in 0..=160 {
                    let want = vec2(x as f32 * 4.0, y as f32 * 4.0) - view / 2.0;
                    let p = skirt(clamp(want), view, b, notch);
                    assert!(p.x >= b.x && p.y >= b.y);
                    assert!(p.x + view.x <= b.right() + 0.01 && p.y + view.y <= b.bottom() + 0.01);
                    worst = worst.max(shown(p).map_or(0.0, |r| r.w * r.h));
                    if let Some(q) = row.last() {
                        assert!((p - *q).length() <= 4.01, "가로로 튄다 {want:?}");
                    }
                    if let Some(q) = prev_row.get(x) {
                        assert!((p - *q).length() <= 4.01, "세로로 튄다 {want:?}");
                    }
                    row.push(p);
                }
                prev_row = row;
            }
            // 빈 칸은 많아야 화면의 4분의 1쯤.
            assert!(worst <= view.x * view.y * 0.27, "{worst}");
            assert!(worst > 0.0);
        }
    }

    /// 넓은 방(0244)의 열린 이음새와 접근로에는 가시·그물·막는 소품이 생기지 않는다.
    #[test]
    fn hall_passages_stay_clear_of_hazards_and_props() {
        let mut hall_rooms = 0;
        let mut hall_thorns = 0;
        let mut hall_webs = 0;
        for biome in [Biome::Roots, Biome::Silk] {
            let prm = Params {
                rooms: 6,
                halls: 1,
                biome,
                ..Params::new(1)
            };
            for seed in 1..100 {
                let (d, room) = generate(seed, &prm);
                for r in d.rooms.iter().filter(|r| r.hall.any()) {
                    hall_rooms += 1;
                    let local = |p: Vec2| {
                        (
                            (p.x / 16.0) as usize - r.at.0 as usize * ROOM_W,
                            (p.y / 16.0) as usize - r.at.1 as usize * ROOM_H,
                        )
                    };
                    for p in &room.thorns {
                        if r.rect().contains(*p) {
                            hall_thorns += 1;
                            let (x, y) = local(*p);
                            assert!(
                                !passage_lane(x, y, r.hall),
                                "seed {seed}: 가시가 넓은 방 통로에 있음 ({x}, {y})"
                            );
                        }
                    }
                    for p in &room.webs {
                        if r.rect().contains(*p) {
                            hall_webs += 1;
                            let (x, y) = local(*p);
                            assert!(
                                !passage_lane(x, y, r.hall),
                                "seed {seed}: 그물이 넓은 방 통로에 있음 ({x}, {y})"
                            );
                        }
                    }
                    for prop in &room.props {
                        let p = prop.rect.center();
                        if r.rect().contains(p) {
                            let (x, y) = local(p);
                            assert!(
                                !passage_lane(x, y, r.hall),
                                "seed {seed}: 소품이 넓은 방 통로에 있음 ({x}, {y})"
                            );
                        }
                    }
                }
            }
        }
        assert!(hall_rooms > 0);
        assert!(hall_thorns > 0);
        assert!(hall_webs > 0);
    }

    /// 방 지형(0244): 네 가지가 다 나오고, 어느 것이든 적 자리·길은 막지 않는다(`shaped_rooms_…`가 본다).
    #[test]
    fn every_layout_appears() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..400 {
            seen.insert(Layout::roll(&mut Rng::new(seed)));
        }
        // 지형 넷 + 틀 여섯 × 좌우 뒤집기(0257).
        assert_eq!(seen.len(), 4 + TEMPLATES.len() * 2);
    }

    /// 손으로 짠 틀(0257): 18×9, 문 앞 십자(가운데 두 열·두 줄)는 비고, 적 자리는 여섯 넘게 바닥에·문 곁 밖에,
    /// 뒤집어도 모든 바닥이 한 덩어리로 이어진다.
    #[test]
    fn templates_keep_lanes_spots_and_connect() {
        for i in 0..TEMPLATES.len() {
            for row in TEMPLATES[i] {
                assert_eq!(row.len(), 18, "틀 {i} 줄 길이");
            }
            for flip in [false, true] {
                for y in 2..=10 {
                    for x in 9..=10 {
                        assert!(!template_wall(i, flip, x, y), "틀 {i} 세로 길 ({x},{y})");
                    }
                }
                for x in 1..=18 {
                    for y in 6..=7 {
                        assert!(!template_wall(i, flip, x, y), "틀 {i} 가로 길 ({x},{y})");
                    }
                }
                let spots = room_spots(Layout::Template(i as u8, flip));
                assert!(spots.len() >= 6, "틀 {i} 자리 {}", spots.len());
                for &(x, y) in &spots {
                    let near_door = ((9..=10).contains(&x) && (y <= 3 || y >= 9))
                        || ((6..=7).contains(&y) && (x <= 2 || x >= 17));
                    assert!(!near_door, "틀 {i} 자리 ({x},{y})는 문 곁");
                }
                let mut seen = std::collections::HashSet::from([(10usize, 6usize)]);
                let mut q = vec![(10usize, 6usize)];
                while let Some((x, y)) = q.pop() {
                    for (dx, dy) in DIRS {
                        let (nx, ny) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                        if !template_wall(i, flip, nx, ny) && seen.insert((nx, ny)) {
                            q.push((nx, ny));
                        }
                    }
                }
                let floor = (2..=10)
                    .flat_map(|y| (1..=18).map(move |x| (x, y)))
                    .filter(|&(x, y)| !template_wall(i, flip, x, y))
                    .count();
                assert_eq!(
                    seen.len(),
                    floor,
                    "틀 {i} 뒤집기 {flip}: 바닥이 다 이어진다"
                );
            }
        }
    }

    /// 방 짜임(0257): 시작 바로 옆·끝방은 다 잡기, 넓은 방은 물결, 물결·버티기는 뒤 무리가 있고 보상이 늘 붙는다,
    /// 끝방엔 보상이 없다. 여러 굴을 지으면 넷이 다 나오고, 무리 표 덕에 한 방에 같은 종이 둘 넘는 방이 흔하다.
    #[test]
    fn encounters_curve_and_bounties() {
        let mut kinds = std::collections::HashSet::new();
        let mut paired = 0;
        let mut fights = 0;
        for seed in 1..80 {
            let prm = Params {
                biome: Biome::Roots,
                ..Params::classic(2)
            };
            let (d, _) = generate(seed, &prm);
            let dist = distances(&d.rooms, d.start);
            for (i, r) in d.rooms.iter().enumerate() {
                match r.kind {
                    RoomKind::Boss => {
                        assert_eq!(r.encounter, Encounter::Clear);
                        assert!(r.bounty.is_none());
                    }
                    RoomKind::Combat => {
                        kinds.insert(r.encounter);
                        if dist[i] <= 1 && !r.hall.any() {
                            assert_eq!(
                                r.encounter,
                                Encounter::Clear,
                                "seed {seed}: 시작 옆은 다 잡기"
                            );
                        }
                        if r.hall.any() {
                            assert_eq!(r.encounter, Encounter::Waves);
                        }
                        if matches!(r.encounter, Encounter::Waves | Encounter::Hold) {
                            // 넓은 방(0320)은 칸들을 합쳐서: 덧붙인 칸의 물결이 원래 칸의 물결을 대신한다.
                            let waves: usize = d
                                .group(r.at)
                                .iter()
                                .map(|c| {
                                    d.room(*c)
                                        .unwrap()
                                        .reserve
                                        .iter()
                                        .map(Vec::len)
                                        .sum::<usize>()
                                })
                                .sum();
                            assert!(waves > 0, "seed {seed}");
                            // 넓은 방은 맏칸(가장 위·왼쪽)에만.
                            let eldest = d.group(r.at).into_iter().min_by_key(|c| (c.1, c.0));
                            assert_eq!(r.bounty.is_some(), eldest == Some(r.at), "seed {seed}");
                        }
                        fights += 1;
                        let mut c = std::collections::HashMap::new();
                        for (k, _) in &r.enemies {
                            *c.entry(*k).or_insert(0) += 1;
                        }
                        if c.values().any(|n| *n >= 2) {
                            paired += 1;
                        }
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(kinds.len(), 4, "{kinds:?}");
        assert!(paired * 3 >= fights, "무리 짜임: {paired}/{fights}");
    }

    #[test]
    fn same_seed_same_dungeon() {
        let (a, _) = generate(7, &Params::classic(2));
        let (b, _) = generate(7, &Params::classic(2));
        let sig = |d: &Dungeon| {
            d.rooms
                .iter()
                .map(|r| (r.at, r.kind, r.links))
                .collect::<Vec<_>>()
        };
        assert_eq!(sig(&a), sig(&b));
    }
}
