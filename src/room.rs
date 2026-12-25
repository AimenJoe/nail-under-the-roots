//! 지금 걷는 곳의 모양: 경계, 충돌 사각형(벽·소품), 그리는 소품, (있으면) 타일 격자.
//!
//! - 아레나(`Room::new`): 화면 하나짜리 방. 웨이브·개발 시나리오의 시험장. 격자 없이 벽은 경계, 기둥 두 개.
//! - 격자 방(`Room::from_grid`): 필드·던전(docs/decisions/0019). 16px 칸, 벽 칸은 줄마다 이어 붙여 사각형으로.
//!   잠긴 문 칸은 `set_doors_locked`로 막았다 연다.
//!
//! 충돌은 원 vs 사각형 하나뿐이다. 다른 모듈은 `resolve_circle`·`is_solid`·`cell_at`만 쓴다.

use macroquad::prelude::*;

use crate::map::{Cell, Grid, TILE};
use crate::tuning;

/// 그리는 소품. 그루터기·바위는 막고, 상자는 막고(열면 비킴), 나머지 칸 종류는 격자에 있다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Stump,
    Rock,
    /// 보물 상자. 닿으면 열린다(던전 보물방).
    Chest {
        opened: bool,
    },
    /// 쉼터의 모닥불(docs/decisions/0030).
    Campfire,
    /// 쉼터 포포의 가게 좌판.
    Stall,
    /// 쉼터의 빈 자리(통나무). 돌아올 이웃의 자리.
    Seat,
    /// 부술 수 있는 것(0175): 발톱·솟구침·드릴이 닿으면 깨지고 운에 따라 소모품이 나온다. 깨지면 소품에서 빠진다.
    Breakable(Breakable),
}

/// 부술 수 있는 것의 생김새(0175): 지대마다 다르다. 흙더미(들판)·뿌리혹(뿌리)·돌무더기(심층)·실뭉치(흰 실 굴)·
/// 젖은 강돌(물길 굴, 0275 — Sunnyside 돌 + 외곽선·이끼, 팩이 없으면 돌무더기 그림).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Breakable {
    Mound,
    Gall,
    RockPile,
    SilkBall,
    RiverStone,
    /// 덩굴 마개(수관 마을 줄기 속의 막힌 데 `{`, M6): 마른 덩굴과 나무 부스러기를 틀어막은 둥근 마개.
    Vine,
}

#[derive(Debug, Clone, Copy)]
pub struct Prop {
    /// 바닥에 닿는 16×16 칸(충돌·정렬 기준). 그림은 위로 더 크다.
    pub rect: Rect,
    pub kind: PropKind,
}

impl Prop {
    pub fn solid(&self) -> bool {
        true
    }
}

// 방 교체와 같은 개수의 장애물 이동도 길찾기 캐시를 무효로 한다.
fn next_block_layout() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub struct Room {
    /// 걸을 수 있는 바깥 경계. 아레나는 벽 안쪽, 격자 방은 지도 전체.
    pub inner: Rect,
    /// 막는 사각형(벽 칸 묶음 + 소품).
    pub solids: Vec<Rect>,
    block_layout: usize,
    pub props: Vec<Prop>,
    pub spawn_points: Vec<Vec2>,
    pub grid: Option<Grid>,
    doors_locked: bool,
    /// 잠긴 문 그림이 얼마나 자랐나(0 = 열림 .. 1 = 다 막힘, 0094). 잠그면 자라고 열면 걷힌다.
    pub door_anim: f32,
    /// 지난 틱에 잠겨 있었나(열리는 순간을 알기 위해).
    door_was_locked: bool,
    /// 가시뿌리 덤불 자리(칸 가운데, 0147). 막지 않는다. 걸어 들어가면 찔린다.
    pub thorns: Vec<Vec2>,
    /// 흰 실 그물 자리(칸 가운데, 0165). 막지 않는다. 걸으면 느려지고, 발톱으로 끊긴다.
    pub webs: Vec<Vec2>,
    /// 물살 칸(0275, 물길 굴): 칸 가운데와 흐르는 쪽(단위 벡터). 막지 않는다. 걷는 것은 흐르는 쪽으로 밀린다.
    pub streams: Vec<(Vec2, Vec2)>,
    /// 고인 물웅덩이 칸(0275, 칸 가운데). 물살처럼 굽지만 흐르지도 밀지도 않는다.
    pub pools: Vec<Vec2>,
    /// 마른 개울 바닥 칸(2장 물가 숲, 칸 가운데). 막지 않는다 — 굽기가 자갈 바닥으로 그린다(`Baker::with_bed`).
    pub bed: Vec<Vec2>,
    /// 깊은 물 칸(2장 물가 숲, 칸 가운데 — `wild::is_deep`, 0368). 막는 것은 막는 자리(`set_blockers`)가 맡고,
    /// 이것은 굽기가 물 가운데 더 어둡게 그리는 데만 쓴다(`Baker::with_deep`). 물 칸(`pools`·`streams`)에도 들어 있다.
    pub deep: Vec<Vec2>,
    /// 허공 칸(2장 수관 마을의 벼랑 — `wild::AIR_MARK`, 칸 가운데, 0384). 막지 않는다(밀려 나갈 수 있게) — 발이 닿으면 떨어진다
    /// (`World::fall_tick`). 굽기는 아득한 아래 숲으로(`Baker::with_air`).
    pub air: Vec<Vec2>,
    /// 밧줄 다리 칸(허공 위의 길, `wild::BRIDGE_MARK`). 걷는 바닥 — 굽기는 허공으로, 판자는 위에 그린다.
    pub bridges: Vec<Vec2>,
    /// 바닥이 나무껍질인가(수관 마을의 줄기 속·가지, `wild::Layer::bark`).
    pub bark: bool,
    /// 바람 너머(0431): 허공 틈의 옆면이 바위, 밑은 안개 낀 골짜기(`Baker::with_ridge`).
    pub ridge: bool,
    /// 허공 칸의 칸마다 표(격자 너비 × 높이, `set_air`가 만든다) — `over_air`가 빨리 본다.
    air_map: Vec<bool>,
    /// 격자·소품 밖에서 막는 자리(마을의 돌 우물처럼 놓은 꾸미기). `set_blockers`로만 바꾼다.
    blockers: Vec<Rect>,
    /// 높낮이(2장 T2): 칸마다 단·비탈·턱. 없으면 모두 한 단(1장의 모든 곳).
    pub heights: Option<crate::heights::Heights>,
    /// 벼랑 앞면 그림(2장 높낮이 시안 — 굽기가 본다). 1장은 늘 `Drawn`.
    pub cliff: crate::terrain::Cliff,
    /// 2장 큰 풀(`wild::Grass`): 칸 종류. 막지 않는다 — 가리고, 느리게 하고, 치면 눕는다.
    pub grass: Option<crate::wild::Grass>,
    /// 2장 맴도는 바람(`wild::Wind`): 칸마다 미는 쪽. 세기의 박자는 `wild::gust(월드 시간)`.
    pub wind: Option<crate::wild::Wind>,
}

impl Room {
    /// 아레나: 화면 하나. 위쪽은 3/4 벼랑(WALL_TOP), 기둥 두 개.
    pub fn new() -> Self {
        let w = tuning::WALL;
        let pillars = [
            Rect::new(104.0, 56.0, 16.0, 16.0),
            Rect::new(200.0, 108.0, 16.0, 16.0),
        ];
        Self {
            inner: Rect::new(
                w,
                tuning::WALL_TOP,
                tuning::VIEW_W - 2.0 * w,
                tuning::VIEW_H - tuning::WALL_TOP - w,
            ),
            solids: pillars.to_vec(),
            block_layout: next_block_layout(),
            props: vec![
                Prop {
                    rect: pillars[0],
                    kind: PropKind::Stump,
                },
                Prop {
                    rect: pillars[1],
                    kind: PropKind::Rock,
                },
            ],
            spawn_points: vec![
                vec2(40.0, 40.0),
                vec2(280.0, 40.0),
                vec2(40.0, 140.0),
                vec2(280.0, 140.0),
                vec2(160.0, 40.0),
                vec2(160.0, 152.0),
            ],
            grid: None,
            doors_locked: false,
            door_anim: 0.0,
            door_was_locked: false,
            thorns: Vec::new(),
            webs: Vec::new(),
            streams: Vec::new(),
            pools: Vec::new(),
            bed: Vec::new(),
            deep: Vec::new(),
            air: Vec::new(),
            bridges: Vec::new(),
            bark: false,
            ridge: false,
            air_map: Vec::new(),
            blockers: Vec::new(),
            heights: None,
            cliff: crate::terrain::Cliff::Drawn,
            grass: None,
            wind: None,
        }
    }

    /// 격자 방(필드·던전).
    pub fn from_grid(grid: Grid, props: Vec<Prop>, spawn_points: Vec<Vec2>) -> Self {
        let inner = Rect::new(0.0, 0.0, grid.w as f32 * TILE, grid.h as f32 * TILE);
        let mut r = Self {
            inner,
            solids: Vec::new(),
            block_layout: 0,
            props,
            spawn_points,
            grid: Some(grid),
            doors_locked: false,
            door_anim: 0.0,
            door_was_locked: false,
            thorns: Vec::new(),
            webs: Vec::new(),
            streams: Vec::new(),
            pools: Vec::new(),
            bed: Vec::new(),
            deep: Vec::new(),
            air: Vec::new(),
            bridges: Vec::new(),
            bark: false,
            ridge: false,
            air_map: Vec::new(),
            blockers: Vec::new(),
            heights: None,
            cliff: crate::terrain::Cliff::Drawn,
            grass: None,
            wind: None,
        };
        r.rebuild_solids();
        r
    }

    /// 벽 칸을 줄마다 이어 붙여 사각형으로. 잠긴 문도 벽처럼.
    fn rebuild_solids(&mut self) {
        let mut solids = Vec::new();
        if let Some(g) = &self.grid {
            for y in 0..g.h {
                let mut x = 0;
                while x < g.w {
                    let blocks =
                        |c: Cell| c == Cell::Wall || (c == Cell::Door && self.doors_locked);
                    if blocks(g.get(x, y)) {
                        let s = x;
                        while x < g.w && blocks(g.get(x, y)) {
                            x += 1;
                        }
                        solids.push(Rect::new(
                            s as f32 * TILE,
                            y as f32 * TILE,
                            (x - s) as f32 * TILE,
                            TILE,
                        ));
                    } else {
                        x += 1;
                    }
                }
            }
        }
        solids.extend(self.props.iter().filter(|p| p.solid()).map(|p| p.rect));
        solids.extend(self.blockers.iter().copied());
        self.solids = solids;
        self.block_layout = next_block_layout();
    }

    pub fn block_layout(&self) -> usize {
        self.block_layout
    }

    /// 격자·소품 밖에서 막는 자리를 정한다(마을의 꾸미기). 같은 목록이면 아무것도 하지 않는다.
    pub fn set_blockers(&mut self, blockers: Vec<Rect>) {
        if self.blockers != blockers {
            self.blockers = blockers;
            self.rebuild_solids();
        }
    }

    /// 이 네모가 막는 자리(`set_blockers`)에 그대로 들어 있나 — 시험이 본다.
    #[cfg(test)]
    pub fn blocked_by(&self, r: Rect) -> bool {
        self.blockers.contains(&r)
    }

    /// 던전 방의 문을 잠그거나 연다(격자 방만).
    /// 문 그림 시계를 한 틱 돌린다. 방금 열렸으면 true(월드가 풀리는 실·흙먼지를 낸다).
    pub fn tick_doors(&mut self, dt: f32) -> bool {
        self.door_anim = if self.doors_locked {
            (self.door_anim + dt / tuning::DOOR_CLOSE_TIME).min(1.0)
        } else {
            (self.door_anim - dt / tuning::DOOR_OPEN_TIME).max(0.0)
        };
        let opened = self.door_was_locked && !self.doors_locked;
        self.door_was_locked = self.doors_locked;
        opened
    }

    /// 문 칸 가운데(월드 좌표). 문이 열릴 때 효과를 낼 자리.
    pub fn door_cells(&self) -> Vec<Vec2> {
        let Some(g) = &self.grid else {
            return Vec::new();
        };
        let mut v = Vec::new();
        for y in 0..g.h {
            for x in 0..g.w {
                if g.get(x, y) == Cell::Door {
                    v.push(vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0));
                }
            }
        }
        v
    }

    pub fn set_doors_locked(&mut self, locked: bool) {
        if self.doors_locked != locked {
            self.doors_locked = locked;
            self.rebuild_solids();
        }
    }

    pub fn doors_locked(&self) -> bool {
        self.doors_locked
    }

    /// 소품을 더한다(개발 방·테스트). 막는 자리도 바로.
    pub fn add_prop(&mut self, p: Prop) {
        self.props.push(p);
        self.rebuild_solids();
    }

    /// 소품을 치운다(부서진 것, 0175). 막던 자리도 풀린다.
    pub fn remove_prop(&mut self, i: usize) {
        if i < self.props.len() {
            self.props.remove(i);
            self.rebuild_solids();
        }
    }

    /// 상자를 연다(그림만 바뀌고 계속 막는다).
    pub fn open_chest(&mut self, i: usize) {
        if let Some(p) = self.props.get_mut(i) {
            p.kind = PropKind::Chest { opened: true };
        }
    }

    pub fn center(&self) -> Vec2 {
        self.inner.center()
    }

    /// 허공 칸과 밧줄 다리 칸을 놓는다(수관 마을, 0384). 격자가 있어야 한다.
    pub fn set_air(&mut self, air: Vec<Vec2>, bridges: Vec<Vec2>) {
        let Some(g) = self.grid.as_ref() else {
            return;
        };
        let mut map = vec![false; g.w * g.h];
        for c in &air {
            let (x, y) = ((c.x / TILE).floor() as usize, (c.y / TILE).floor() as usize);
            if x < g.w && y < g.h {
                map[y * g.w + x] = true;
            }
        }
        self.air_map = map;
        self.air = air;
        self.bridges = bridges;
    }

    /// 밧줄 다리의 난간(QA 0465): 다리 칸 곁(위·아래·왼·오른)의 허공 칸을 막는 네모로. 한 칸 너비 다리를 비스듬히
    /// 걷거나 하늘소에 밀려도 발이 허공으로 나가지 않는다 — 다리 끝의 섬 가장자리는 그대로(떨어질 수 있다).
    /// 바람 너머의 줄(`ridge`)은 바람에 밀려 떨어지는 것이 놀이라 없다.
    pub fn bridge_rails(&self) -> Vec<Rect> {
        if self.ridge || self.air_map.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<Rect> = Vec::new();
        for b in &self.bridges {
            for d in [
                vec2(TILE, 0.0),
                vec2(-TILE, 0.0),
                vec2(0.0, TILE),
                vec2(0.0, -TILE),
            ] {
                let c = *b + d;
                if !self.over_air(c) || self.over_bridge(c) {
                    continue;
                }
                let cell = (c / TILE).floor() * TILE;
                let r = Rect::new(cell.x, cell.y, TILE, TILE);
                if !out.iter().any(|o| o.x == r.x && o.y == r.y) {
                    out.push(r);
                }
            }
        }
        out
    }

    /// 이 자리 발밑이 허공인가(떨어진다).
    pub fn over_air(&self, p: Vec2) -> bool {
        let Some(g) = self.grid.as_ref() else {
            return false;
        };
        if self.air_map.is_empty() || p.x < 0.0 || p.y < 0.0 {
            return false;
        }
        let (x, y) = ((p.x / TILE).floor() as usize, (p.y / TILE).floor() as usize);
        x < g.w && y < g.h && self.air_map[y * g.w + x]
    }

    /// 이 자리 발밑이 밧줄 다리·줄 칸인가.
    pub fn over_bridge(&self, p: Vec2) -> bool {
        let (x, y) = ((p.x / TILE).floor(), (p.y / TILE).floor());
        self.bridges
            .iter()
            .any(|c| (c.x / TILE).floor() == x && (c.y / TILE).floor() == y)
    }

    /// 이 위치의 칸(격자 방만).
    pub fn cell_at(&self, p: Vec2) -> Option<Cell> {
        let g = self.grid.as_ref()?;
        if p.x < 0.0 || p.y < 0.0 {
            return None;
        }
        let (x, y) = ((p.x / TILE) as usize, (p.y / TILE) as usize);
        (x < g.w && y < g.h).then(|| g.get(x, y))
    }

    /// 이 자리(몸 가운데)가 물살 칸 안이면 흐르는 쪽(0275). 칸은 16px 네모 그대로 — 좁히면 이어진 칸 사이에 틈이 생긴다.
    pub fn stream_at(&self, p: Vec2) -> Option<Vec2> {
        let h = TILE * 0.5;
        self.streams
            .iter()
            .find(|(c, _)| (p.x - c.x).abs() <= h && (p.y - c.y).abs() <= h)
            .map(|(_, d)| *d)
    }

    /// 물 칸(물살 + 고인 웅덩이)의 가운데들(0275 P4: 소금쟁이가 미끄러질 자리).
    pub fn water_cells(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.streams
            .iter()
            .map(|(c, _)| *c)
            .chain(self.pools.iter().copied())
    }

    /// 이 자리(몸 가운데)가 물 칸(물살·웅덩이) 안인가.
    pub fn water_at(&self, p: Vec2) -> bool {
        let h = TILE * 0.5;
        self.water_cells()
            .any(|c| (p.x - c.x).abs() <= h && (p.y - c.y).abs() <= h)
    }

    /// 두 자리가 같은 단인가(2장 T2). 높낮이가 없는 곳은 늘 같다. 타격·맞기는 같은 단끼리만.
    pub fn same_level(&self, a: Vec2, b: Vec2) -> bool {
        self.heights.as_ref().is_none_or(|h| h.same(a, b))
    }

    /// `p`에서 `dir`로 움직이려 할 때 뛰어내릴 턱(2장 T2).
    pub fn drop_toward(&self, p: Vec2, dir: Vec2) -> Option<crate::heights::Drop> {
        self.heights.as_ref()?.drop_toward(p, dir)
    }

    /// 원을 벽·기둥 밖으로 밀어낸다. 무언가에 닿았으면 true.
    pub fn resolve_circle(&self, pos: &mut Vec2, r: f32) -> bool {
        let mut hit = false;
        let clamped = vec2(
            pos.x.clamp(self.inner.x + r, self.inner.right() - r),
            pos.y.clamp(self.inner.y + r, self.inner.bottom() - r),
        );
        if clamped != *pos {
            *pos = clamped;
            hit = true;
        }
        for s in &self.solids {
            hit |= push_out_rect(pos, r, *s);
        }
        hit
    }

    /// `from`에서 `*pos`까지 옮긴 원을 벽에서 밀어낸다 — 한 걸음이 반지름의 반을 넘지 않게 나눠 옮긴다.
    /// 강타 넉백(초당 500px 넘게)은 한 틱에 9px 넘게 가서, 한 번에 옮기고 밀면 한 칸 두께 벽을 뚫거나
    /// 벽 네모(가로 줄 단위) 사이로 밀려 박혔다(사장 2026-12-10 "모아서 강공격 했을때 벽에 박혀 버리는 경우").
    /// 걷기처럼 짧게 움직이면 한 걸음이라 `resolve_circle`과 같다.
    pub fn sweep_circle(&self, from: Vec2, pos: &mut Vec2, r: f32) -> bool {
        let delta = *pos - from;
        let step = (r * 0.5).max(1.0);
        let n = ((delta.length() / step).ceil() as usize).clamp(1, 64);
        let mut p = from;
        let mut hit = false;
        for _ in 0..n {
            p += delta / n as f32;
            hit |= self.resolve_circle(&mut p, r);
        }
        *pos = p;
        hit
    }

    /// `from`에서 `dir`(단위 벡터)로 반지름 `r`인 원이 막히지 않고 갈 수 있는 거리(최대 `max`). 공격 예고 길이에 쓴다.
    pub fn ray_len(&self, from: Vec2, dir: Vec2, r: f32, max: f32) -> f32 {
        let step = 2.0;
        let mut d = 0.0;
        while d < max {
            let next = (d + step).min(max);
            if self.is_solid(from + dir * next, r) {
                return d;
            }
            d = next;
        }
        max
    }

    /// `a`에서 `b`까지 곧은 줄이 벽에 막히지 않는가(점 하나 굵기, `ray_len`으로 잰다).
    pub fn clear_line(&self, a: Vec2, b: Vec2) -> bool {
        let d = b - a;
        let len = d.length();
        len < 1.0 || self.ray_len(a, d / len, 0.5, len) >= len
    }

    /// `is_solid`과 같되 `skip`이 참인 막는 네모는 보지 않는다(다루의 통나무는 찬 물 칸 위로 구른다, 0373).
    pub fn is_solid_but(&self, p: Vec2, r: f32, skip: impl Fn(&Rect) -> bool) -> bool {
        if p.x - r < self.inner.x
            || p.x + r > self.inner.right()
            || p.y - r < self.inner.y
            || p.y + r > self.inner.bottom()
        {
            return true;
        }
        self.solids.iter().filter(|rect| !skip(rect)).any(|rect| {
            let c = vec2(
                p.x.clamp(rect.x, rect.right()),
                p.y.clamp(rect.y, rect.bottom()),
            );
            (p - c).length_squared() < r * r
        })
    }

    /// 점이 벽/기둥 안에 있는가(투사체용).
    pub fn is_solid(&self, p: Vec2, r: f32) -> bool {
        if p.x - r < self.inner.x
            || p.x + r > self.inner.right()
            || p.y - r < self.inner.y
            || p.y + r > self.inner.bottom()
        {
            return true;
        }
        self.solids.iter().any(|rect| {
            let c = vec2(
                p.x.clamp(rect.x, rect.right()),
                p.y.clamp(rect.y, rect.bottom()),
            );
            (p - c).length_squared() < r * r
        })
    }
}

/// 원을 사각형 밖으로 민다. 겹쳤으면 true.
fn push_out_rect(pos: &mut Vec2, r: f32, rect: Rect) -> bool {
    let closest = vec2(
        pos.x.clamp(rect.x, rect.right()),
        pos.y.clamp(rect.y, rect.bottom()),
    );
    let d = *pos - closest;
    let dist2 = d.length_squared();
    if dist2 >= r * r {
        return false;
    }
    if dist2 > 1e-6 {
        let dist = dist2.sqrt();
        *pos += d / dist * (r - dist);
    } else {
        // 중심이 사각형 안: 가장 얕은 축으로 밀어낸다.
        let left = pos.x - rect.x;
        let right = rect.right() - pos.x;
        let top = pos.y - rect.y;
        let bottom = rect.bottom() - pos.y;
        let m = left.min(right).min(top).min(bottom);
        if m == left {
            pos.x = rect.x - r;
        } else if m == right {
            pos.x = rect.right() + r;
        } else if m == top {
            pos.y = rect.y - r;
        } else {
            pos.y = rect.bottom() + r;
        }
    }
    true
}

#[cfg(test)]
mod wall_tests {
    use super::*;

    fn pillar_room() -> Room {
        let p = crate::map::parse(&[
            "############",
            "#..........#",
            "#.....#....#",
            "#.....#....#",
            "#.....#....#",
            "#.....#....#",
            "#..........#",
            "############",
        ]);
        Room::from_grid(p.grid, p.props, p.spawn_points)
    }

    /// 강타 넉백(빠른 몸)이 한 칸 두께 벽에 박히거나 뚫지 않는다(사장 2026-12-10 "모아서 강공격 했을때 벽에 박혀 버리는 경우").
    #[test]
    fn fast_knockback_never_lodges_in_a_wall() {
        let room = pillar_room();
        let dt = 1.0 / 60.0;
        let mut bad = Vec::new();
        for r in [4.0f32, 5.0, 6.0, 8.0] {
            for speed in [300.0f32, 560.0, 800.0, 1100.0] {
                for k in 0..64 {
                    let y = 2.0 * 16.0 + k as f32;
                    for angle in [-0.6f32, -0.3, 0.0, 0.3, 0.6] {
                        let mut pos = vec2(4.0 * 16.0, y);
                        let mut vel = vec2(angle.cos(), angle.sin()) * speed;
                        for _ in 0..40 {
                            let from = pos;
                            pos += vel * dt;
                            room.sweep_circle(from, &mut pos, r);
                            crate::combat::apply_friction(&mut vel, dt);
                        }
                        if room.is_solid(pos, r - 0.5)
                            || pos.x > 7.0 * 16.0
                                && y > 2.0 * 16.0 + r
                                && y < 6.0 * 16.0 - r
                                && angle == 0.0
                        {
                            bad.push((r, speed, y, angle, pos));
                        }
                    }
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{} 박힘/뚫음, 예: {:?}",
            bad.len(),
            &bad[..bad.len().min(4)]
        );
    }
}
