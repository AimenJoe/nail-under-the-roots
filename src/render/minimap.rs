//! 굴 지도 그림(0315): 화면 미니맵(HUD 오른쪽 위)·지도 탭의 범례·안내 그림이 같은 함수로 `Dungeon::chart`를 그린다.
//! 지도 탭의 굴 지도는 같은 모델을 지형으로(`draw_terrain`, 0322): 가 본 방의 칸을 줄여 그리고 지금 화면을 네모 테로.
//! 가 본 방은 채운 칸(종류마다 색), 지금 방은 밝은 테, 문 너머의 안 가 본 방은 윤곽만. 칸 안의 색 점은 그 방을 비우면 나오는 것
//! (문 앞 바닥 표지와 같은 색, 0263), 센 방(물결·버티기)은 윤곽이 붉다.

use super::*;
use crate::dungeon::{Bounty, Known, Mark, RoomKind, DIRS, ROOM_H, ROOM_W};

/// 칸 크기와 칸 사이(게임 px).
#[derive(Clone, Copy)]
pub struct Style {
    pub cell: Vec2,
    pub gap: Vec2,
}

/// 화면 미니맵: 5×5 굴이 다 보여도 48×33px.
pub const HUD: Style = Style {
    cell: Vec2::new(8.0, 5.0),
    gap: Vec2::new(2.0, 2.0),
};

/// 범례의 본보기 칸.
pub const SWATCH: Style = Style {
    cell: Vec2::new(11.0, 7.0),
    gap: Vec2::new(2.0, 2.0),
};

/// 칸이 이만큼 높으면 색 점 대신 그림(방 종류·보상)을 찍는다.
const GLYPH_MIN_H: f32 = 7.0;

/// 가 본 방의 종류 그림(지도 탭): 샘 = 물방울, 상자, 끝방 = 내려가는 화살, 갈림길 = 갈라지는 길. 시작·싸움방은 없다.
fn kind_glyph(k: RoomKind) -> Option<&'static [&'static str]> {
    match k {
        RoomKind::Rest => Some(&["..#..", ".###.", "#####", "#####", ".###."]),
        RoomKind::Treasure => Some(&["#######", "#.....#", "###.###", "#.....#", "#######"]),
        RoomKind::Boss => Some(&["#######", ".#####.", "..###..", "...#..."]),
        // 갈림길(0319): 두 갈래로 갈라지는 길.
        RoomKind::Fork => Some(&["#.....#", ".#...#.", "..#.#..", "...#...", "...#..."]),
        RoomKind::Start | RoomKind::Combat | RoomKind::Passage => None,
    }
}

/// 점 그림을 `c` 가운데에 찍는다.
fn stamp(paint: &dyn Fn(Rect, Color), c: Vec2, glyph: &[&str], col: Color) {
    let (gw, gh) = (glyph[0].len() as f32, glyph.len() as f32);
    let o = vec2((c.x - gw / 2.0).round(), (c.y - gh / 2.0).round());
    for (j, row) in glyph.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                paint(Rect::new(o.x + i as f32, o.y + j as f32, 1.0, 1.0), col);
            }
        }
    }
}

/// 그릴 방들이 차지하는 칸 범위(왼쪽 위 칸, 가로·세로 칸 수).
pub fn extent(marks: &[Mark]) -> ((i32, i32), (i32, i32)) {
    let xs = marks.iter().map(|m| m.at.0);
    let ys = marks.iter().map(|m| m.at.1);
    let (x0, x1) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
    let (y0, y1) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
    ((x0, y0), (x1 - x0 + 1, y1 - y0 + 1))
}

/// 그림 크기(게임 px).
pub fn size(marks: &[Mark], st: Style) -> Vec2 {
    let (_, (nx, ny)) = extent(marks);
    vec2(
        nx as f32 * (st.cell.x + st.gap.x) - st.gap.x,
        ny as f32 * (st.cell.y + st.gap.y) - st.gap.y,
    )
}

/// 곁방 보상의 색 — 바닥 표지의 색 흙과 같다(`props::draw_floor_sign`).
pub fn bounty_color(b: Bounty) -> Color {
    match b {
        Bounty::Seeds => Color::new(0.50, 0.82, 0.36, 1.0),
        Bounty::Glowbugs => Color::new(1.0, 0.92, 0.45, 1.0),
        Bounty::Berry => Color::new(0.92, 0.30, 0.38, 1.0),
        Bounty::Gift => Color::new(0.96, 0.74, 0.32, 1.0),
    }
}

/// 가 본 방의 칸 색(종류마다 — 밝기도 다르게: 끝방은 어두운 붉은색, 상자는 밝은 금빛, 샘은 가운데 초록).
pub fn kind_color(k: RoomKind) -> Color {
    match k {
        RoomKind::Boss => Color::new(0.62, 0.20, 0.22, 1.0),
        RoomKind::Treasure => Color::new(0.86, 0.70, 0.28, 1.0),
        RoomKind::Rest => Color::new(0.30, 0.62, 0.42, 1.0),
        RoomKind::Fork => Color::new(0.66, 0.50, 0.34, 1.0),
        RoomKind::Start | RoomKind::Combat | RoomKind::Passage => Color::new(0.40, 0.33, 0.44, 1.0),
    }
}

/// 사각형 테(1px)를 채운 사각형 넷으로.
fn frame(paint: &dyn Fn(Rect, Color), r: Rect, c: Color) {
    paint(Rect::new(r.x, r.y, r.w, 1.0), c);
    paint(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c);
    paint(Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), c);
    paint(Rect::new(r.right() - 1.0, r.y + 1.0, 1.0, r.h - 2.0), c);
}

/// 지금 방의 칸들: 선 칸에서 튼 벽을 따라(넓은 방 0244·0320).
fn here_group(marks: &[Mark]) -> Vec<(i32, i32)> {
    let mut mine: Vec<(i32, i32)> = marks
        .iter()
        .filter(|m| m.known == Known::Here)
        .map(|m| m.at)
        .collect();
    let mut k = 0;
    while k < mine.len() {
        let at = mine[k];
        k += 1;
        let Some(m) = marks.iter().find(|m| m.at == at) else {
            continue;
        };
        for (d, (dx, dy)) in DIRS.iter().enumerate() {
            let next = (at.0 + dx, at.1 + dy);
            if m.hall.to(d) && !mine.contains(&next) {
                mine.push(next);
            }
        }
    }
    mine
}

/// 방 한 칸의 그림(가 본 방의 종류 · 비우면 나오는 것)을 `c` 가운데에.
fn stamp_mark(paint: &dyn Fn(Rect, Color), m: &Mark, c: Vec2) {
    let ink = Color::new(0.09, 0.06, 0.11, 0.9);
    if let Some(g) = m.kind.and_then(kind_glyph) {
        stamp(paint, c, g, ink);
    }
    if let Some((b, _)) = m.bounty {
        let g = props::bounty_glyph(b);
        // 가 본 방(채운 칸) 위에서는 어두운 판을 깔아 색 그림이 묻히지 않게.
        if m.kind.is_some() {
            let (gw, gh) = (g[0].len() as f32, g.len() as f32);
            paint(
                Rect::new(
                    (c.x - gw / 2.0).round() - 1.0,
                    (c.y - gh / 2.0).round() - 1.0,
                    gw + 2.0,
                    gh + 2.0,
                ),
                ink,
            );
        }
        stamp(paint, c, g, bounty_color(b));
    }
}

/// HUD·지도 탭용: `Ui`의 게임 px 사각형으로 그린다.
pub fn draw_ui(ui: &Ui, marks: &[Mark], o: Vec2, st: Style, time: f32) {
    draw(&|r, c| ui.rect(r, c), marks, o, st, time);
}

/// `o`를 왼쪽 위로 굴 지도를 그린다. `paint`는 채운 사각형 하나를 그리는 함수(HUD는 `Ui::rect`, 안내 그림은 바로 그리기).
pub fn draw(paint: &dyn Fn(Rect, Color), marks: &[Mark], o: Vec2, st: Style, time: f32) {
    let ((x0, y0), _) = extent(marks);
    let step = st.cell + st.gap;
    let rect = |at: (i32, i32)| {
        Rect::new(
            o.x + (at.0 - x0) as f32 * step.x,
            o.y + (at.1 - y0) as f32 * step.y,
            st.cell.x,
            st.cell.y,
        )
    };
    let door = Color::new(0.62, 0.52, 0.46, 1.0);
    let dim = Color::new(0.56, 0.50, 0.56, 0.95);
    let hard = Color::new(0.86, 0.32, 0.30, 1.0);
    // 문: 칸 사이 틈 한가운데의 짧은 선. 가 본 방의 문만(양쪽에서 겹쳐 그려도 같은 자리).
    let (dw, dh) = (
        (st.cell.y / 2.0).floor().max(2.0),
        (st.cell.x / 3.0).floor().max(2.0),
    );
    for m in marks {
        let r = rect(m.at);
        for (k, (dx, dy)) in DIRS.iter().enumerate() {
            if !m.doors[k] || m.hall.to(k) {
                continue;
            }
            // 문 선은 문이 난 자리에(0317): 변을 따라 같은 비율로, 넓게 튼 문은 그만큼 길게.
            let g = m.gates[k];
            let side = if k.is_multiple_of(2) { ROOM_W } else { ROOM_H } as f32 * 16.0;
            let (span, base) = if k.is_multiple_of(2) {
                (r.w, dh)
            } else {
                (r.h, dw)
            };
            let len = (base * g.len as f32 / 2.0).round().min(span);
            let from = (span * g.center() / side - len / 2.0)
                .round()
                .clamp(0.0, span - len);
            let d = match (dx, dy) {
                (1, 0) => Rect::new(r.right(), r.y + from, st.gap.x, len),
                (-1, 0) => Rect::new(r.x - st.gap.x, r.y + from, st.gap.x, len),
                (0, 1) => Rect::new(r.x + from, r.bottom(), len, st.gap.y),
                _ => Rect::new(r.x + from, r.y - st.gap.y, len, st.gap.y),
            };
            paint(d, door);
        }
    }
    let mut here: Option<Rect> = None;
    // 지금 방에 종류 그림이 있으면(샘·상자·끝방) 흰 점은 왼쪽으로 비킨다.
    let mut here_icon = false;
    let mine = here_group(marks);
    for m in marks {
        let r = rect(m.at);
        match m.kind {
            Some(k) => {
                let c = kind_color(k);
                if k == RoomKind::Passage {
                    // 통로(0318): 칸을 채우지 않고 문에서 가운데로 가는 띠만 — 방이 아니라 길로 읽히게.
                    let (bw, bh) = ((r.w / 3.0).floor().max(2.0), (r.h / 3.0).floor().max(1.0));
                    let (cx, cy) = (
                        (r.x + (r.w - bw) / 2.0).round(),
                        (r.y + (r.h - bh) / 2.0).round(),
                    );
                    paint(Rect::new(cx, cy, bw, bh), c);
                    for (k, open) in m.doors.iter().enumerate() {
                        if !open {
                            continue;
                        }
                        paint(
                            match k {
                                0 => Rect::new(cx, r.y, bw, cy - r.y),
                                1 => Rect::new(cx + bw, cy, r.right() - cx - bw, bh),
                                2 => Rect::new(cx, cy + bh, bw, r.bottom() - cy - bh),
                                _ => Rect::new(r.x, cy, cx - r.x, bh),
                            },
                            c,
                        );
                    }
                } else {
                    paint(r, c);
                }
                // 넓은 방(0244·0320): 벽을 튼 쪽 틈을 같은 색으로 메워 한 방으로(ㄱ자·2×2도 칸마다 오른쪽·아래 틈).
                if m.hall.to(1) {
                    paint(Rect::new(r.right(), r.y, st.gap.x, r.h), c);
                }
                if m.hall.to(2) {
                    paint(Rect::new(r.x, r.bottom(), r.w, st.gap.y), c);
                }
            }
            None => {
                paint(r, Color::new(0.0, 0.0, 0.0, 0.35));
                let edge = if m.bounty.is_some_and(|b| b.1) {
                    hard
                } else {
                    dim
                };
                frame(paint, r, edge);
            }
        }
        let glyphs = st.cell.y >= GLYPH_MIN_H;
        if glyphs {
            stamp_mark(paint, m, r.center());
        } else if let Some((b, _)) = m.bounty {
            let c = r.center();
            let s = (st.cell.y / 2.0).floor().max(2.0);
            paint(
                Rect::new((c.x - s / 2.0).round(), (c.y - s / 2.0).round(), s, s),
                bounty_color(b),
            );
        }
        if m.known == Known::Here {
            here = Some(r);
            here_icon |= glyphs && (m.kind.and_then(kind_glyph).is_some() || m.bounty.is_some());
        }
    }
    // 지금 방: 밝은 테 + 숨 쉬는 흰 점(선 칸에). 넓은 방은 칸들의 바깥 변만 이어 한 테로 — ㄱ자 방은 ㄱ자로.
    for m in marks.iter().filter(|m| mine.contains(&m.at)) {
        let r = rect(m.at);
        let c = crate::ui::ACCENT;
        // 튼 쪽으로는 틈을 건너 이웃 칸의 테와 잇는다.
        let (l, rt) = (
            if m.hall.to(3) { st.gap.x } else { 1.0 },
            if m.hall.to(1) { st.gap.x } else { 1.0 },
        );
        let (u, dn) = (
            if m.hall.to(0) { st.gap.y } else { 1.0 },
            if m.hall.to(2) { st.gap.y } else { 1.0 },
        );
        if !m.hall.to(0) {
            paint(Rect::new(r.x - l, r.y - 1.0, r.w + l + rt, 1.0), c);
        }
        if !m.hall.to(2) {
            paint(Rect::new(r.x - l, r.bottom(), r.w + l + rt, 1.0), c);
        }
        if !m.hall.to(3) {
            paint(Rect::new(r.x - 1.0, r.y - u, 1.0, r.h + u + dn), c);
        }
        if !m.hall.to(1) {
            paint(Rect::new(r.right(), r.y - u, 1.0, r.h + u + dn), c);
        }
    }
    if let Some(h) = here {
        let a = 0.65 + 0.35 * (time * 4.0).sin();
        let s = (st.cell.y / 2.0).floor().max(2.0);
        let s = s.min(4.0);
        let c = if here_icon {
            vec2(h.x + 2.0 + s / 2.0, h.center().y)
        } else {
            h.center()
        };
        paint(
            Rect::new((c.x - s / 2.0).round(), (c.y - s / 2.0).round(), s, s),
            Color::new(1.0, 1.0, 1.0, a),
        );
    }
}

// ── 지형 지도(0322): 지도 탭의 굴 지도 ──────────────────────────────────────────────────────────────────

/// 지형 지도의 한 칸이 이보다 커지지 않는다(게임 px) — 방 하나만 아는 굴에서 지도가 칸 전체로 부풀지 않게.
const TERRAIN_CELL_MAX: f32 = 3.0;

/// 지형 지도의 자리: 아는 방들의 범위를 주어진 칸에 맞춘 왼쪽 위와 지도 칸 하나의 크기(게임 px).
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub o: Vec2,
    pub cell: f32,
    pub size: Vec2,
    /// 그리는 범위의 왼쪽 위 지도 칸.
    cell0: (i32, i32),
}

/// 아는 방들(`marks`)이 `area`에 다 들어가는 가장 큰 칸으로. 칸 크기는 1/4px 눈금 — 칸 경계가 고르게 떨어진다.
pub fn terrain_lay(marks: &[Mark], area: Rect) -> Lay {
    let ((x0, y0), (nx, ny)) = extent(marks);
    let (cw, ch) = ((nx * ROOM_W as i32) as f32, (ny * ROOM_H as i32) as f32);
    let cell = (area.w / cw).min(area.h / ch).min(TERRAIN_CELL_MAX);
    let cell = ((cell * 4.0).floor() / 4.0).max(0.25);
    let size = vec2(cw * cell, ch * cell);
    Lay {
        o: vec2(
            (area.x + (area.w - size.x) / 2.0).round(),
            (area.y + (area.h - size.y) / 2.0).round(),
        ),
        cell,
        size,
        cell0: (x0 * ROOM_W as i32, y0 * ROOM_H as i32),
    }
}

impl Lay {
    /// 지도 칸 묶음(왼쪽 위 칸에서 가로·세로 칸 수) → 그림 사각형.
    fn cells(&self, cx: i32, cy: i32, w: i32, h: i32) -> Rect {
        Rect::new(
            self.o.x + (cx - self.cell0.0) as f32 * self.cell,
            self.o.y + (cy - self.cell0.1) as f32 * self.cell,
            w as f32 * self.cell,
            h as f32 * self.cell,
        )
    }

    /// 월드 px → 그림 px.
    pub fn at(&self, p: Vec2) -> Vec2 {
        self.o + (p / 16.0 - vec2(self.cell0.0 as f32, self.cell0.1 as f32)) * self.cell
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.o.x, self.o.y, self.size.x, self.size.y)
    }
}

/// 지형 지도의 벽 색(가 본 방의 벽 칸).
pub const TERRAIN_WALL: Color = Color::new(0.20, 0.16, 0.19, 1.0);
const TERRAIN_DOOR: Color = Color::new(0.62, 0.52, 0.46, 1.0);
const TERRAIN_HOLE: Color = Color::new(0.02, 0.02, 0.02, 1.0);
const TERRAIN_WATER: Color = Color::new(0.36, 0.62, 0.86, 1.0);
const TERRAIN_THORN: Color = Color::new(0.42, 0.12, 0.22, 1.0);
const TERRAIN_WEB: Color = Color::new(0.88, 0.88, 0.94, 1.0);

/// 지도 칸 하나의 색. 벽은 `None`(방 바탕이 벽 색이다).
fn terrain_cell(c: crate::map::Cell, floor: Color) -> Option<Color> {
    use crate::map::Cell;
    match c {
        Cell::Wall => None,
        Cell::Door => Some(TERRAIN_DOOR),
        Cell::Entrance | Cell::Exit => Some(TERRAIN_HOLE),
        Cell::Save => Some(Color::new(0.45, 0.95, 0.5, 1.0)),
        Cell::Floor | Cell::Gate => Some(floor),
    }
}

/// 굴의 지형 지도(0322): **가 본 방만** 그 방의 칸(벽·바닥·문·물·덤불·그물)을 줄여 그린다 — 바닥은 방 종류의 색(지금 방은 밝게),
/// 문 너머의 안 가 본 방은 윤곽만(`draw`와 같은 뜻), 지금 화면에 보이는 자리는 밝은 네모 테, 나는 숨 쉬는 흰 점.
/// `view`는 카메라가 비추는 월드 사각형, `me`는 플레이어 자리(월드 px).
pub fn draw_terrain(
    paint: &dyn Fn(Rect, Color),
    marks: &[Mark],
    room: &crate::room::Room,
    view: Rect,
    me: Vec2,
    lay: Lay,
    time: f32,
) {
    let Some(grid) = &room.grid else {
        return;
    };
    let (rw, rh) = (ROOM_W as i32, ROOM_H as i32);
    let mine = here_group(marks);
    for m in marks {
        let Some(kind) = m.kind else {
            continue;
        };
        let (bx, by) = (m.at.0 * rw, m.at.1 * rh);
        let k = if mine.contains(&m.at) { 1.0 } else { 0.68 };
        let c = kind_color(kind);
        let floor = Color::new(c.r * k, c.g * k, c.b * k, 1.0);
        paint(lay.cells(bx, by, rw, rh), TERRAIN_WALL);
        // 같은 색이 이어진 칸은 한 사각형으로.
        for y in by..by + rh {
            let at = |x: i32| terrain_cell(grid.get_i(x, y), floor);
            let mut x = bx;
            while x < bx + rw {
                let col = at(x);
                let mut end = x + 1;
                while end < bx + rw && at(end) == col {
                    end += 1;
                }
                if let Some(col) = col {
                    paint(lay.cells(x, y, end - x, 1), col);
                }
                x = end;
            }
        }
    }
    // 방 안의 것: 물 → 덤불 → 그물. 가 본 방의 것만.
    let seen = |p: Vec2| {
        let at = crate::dungeon::room_at(p);
        marks.iter().any(|m| m.at == at && m.kind.is_some())
    };
    let dot = |p: Vec2, col: Color| {
        if seen(p) {
            let (cx, cy) = ((p.x / 16.0).floor() as i32, (p.y / 16.0).floor() as i32);
            paint(lay.cells(cx, cy, 1, 1), col);
        }
    };
    for p in &room.pools {
        dot(*p, TERRAIN_WATER);
    }
    for (p, _) in &room.streams {
        dot(*p, TERRAIN_WATER);
    }
    for p in &room.thorns {
        dot(*p, TERRAIN_THORN);
    }
    for p in &room.webs {
        dot(*p, TERRAIN_WEB);
    }
    // 문 너머: 벽 한 칸 안쪽의 윤곽. 센 방은 붉게.
    for m in marks.iter().filter(|m| m.kind.is_none()) {
        let r = lay.cells(m.at.0 * rw + 1, m.at.1 * rh + 1, rw - 2, rh - 2);
        paint(r, Color::new(0.0, 0.0, 0.0, 0.35));
        let edge = if m.bounty.is_some_and(|b| b.1) {
            Color::new(0.86, 0.32, 0.30, 1.0)
        } else {
            Color::new(0.56, 0.50, 0.56, 0.95)
        };
        frame(paint, r, edge);
    }
    // 방 종류·보상 그림: 방 한 칸이 그림보다 넉넉히 클 때만, 작으면 보상의 색 점.
    let room_h = lay.cell * rh as f32;
    for m in marks {
        let c = lay.cells(m.at.0 * rw, m.at.1 * rh, rw, rh).center();
        if room_h >= GLYPH_MIN_H + 4.0 {
            stamp_mark(paint, m, c);
        } else if let Some((b, _)) = m.bounty {
            paint(
                Rect::new(c.x.round() - 1.0, c.y.round() - 1.0, 2.0, 2.0),
                bounty_color(b),
            );
        }
    }
    // 지금 화면: 지도 범위 안으로 자른 네모 테.
    let whole = lay.rect();
    let (a, b) = (lay.at(view.point()), lay.at(view.point() + view.size()));
    let (x0, y0) = (a.x.round().max(whole.x), a.y.round().max(whole.y));
    let (x1, y1) = (
        b.x.round().min(whole.right()),
        b.y.round().min(whole.bottom()),
    );
    if x1 - x0 >= 3.0 && y1 - y0 >= 3.0 {
        frame(
            paint,
            Rect::new(x0, y0, x1 - x0, y1 - y0),
            crate::ui::ACCENT,
        );
    }
    // 나.
    let p = lay.at(me);
    let s = lay.cell.clamp(2.0, 3.0);
    paint(
        Rect::new((p.x - s / 2.0).round(), (p.y - s / 2.0).round(), s, s),
        Color::new(1.0, 1.0, 1.0, 0.65 + 0.35 * (time * 4.0).sin()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::{self, room_rect, Params};
    use std::cell::RefCell;

    /// 시작방과 그 곁의 한 방만 가 본 굴 + 그 지도.
    fn seen_two() -> (dungeon::Dungeon, crate::room::Room, Vec<Mark>) {
        let (mut d, room) = dungeon::generate(0x0322, &Params::classic(0));
        let start = d.start;
        let next = (0..4)
            .find_map(|k| {
                let r = d.room(start).unwrap();
                r.links[k].then(|| (start.0 + DIRS[k].0, start.1 + DIRS[k].1))
            })
            .unwrap();
        d.room_mut(start).unwrap().visited = true;
        d.room_mut(next).unwrap().visited = true;
        let marks = d.chart(start);
        (d, room, marks)
    }

    fn painted(
        marks: &[Mark],
        room: &crate::room::Room,
        view: Rect,
        me: Vec2,
        lay: Lay,
    ) -> Vec<(Rect, Color)> {
        let log = RefCell::new(Vec::new());
        draw_terrain(
            &|r, c| log.borrow_mut().push((r, c)),
            marks,
            room,
            view,
            me,
            lay,
            0.0,
        );
        log.into_inner()
    }

    /// 지형은 가 본 방에만 그린다 — 문 너머는 윤곽뿐이고, 모르는 방 자리에는 아무것도 없다.
    #[test]
    fn terrain_map_draws_only_the_rooms_you_have_seen() {
        let (d, room, marks) = seen_two();
        let area = Rect::new(10.0, 20.0, 230.0, 90.0);
        let lay = terrain_lay(&marks, area);
        let here = room_rect(d.start);
        // 화면 테와 나는 빼고 본다(지도 밖 멀리 두면 그리지 않는다).
        let far = Rect::new(-9000.0, -9000.0, 320.0, 180.0);
        let got = painted(&marks, &room, far, here.center(), lay);
        let block = |at: (i32, i32)| {
            lay.cells(
                at.0 * ROOM_W as i32,
                at.1 * ROOM_H as i32,
                ROOM_W as i32,
                ROOM_H as i32,
            )
        };
        let grow = |r: Rect| Rect::new(r.x - 0.01, r.y - 0.01, r.w + 0.02, r.h + 0.02);
        let within = |inner: Rect, outer: Rect| {
            let o = grow(outer);
            inner.x >= o.x
                && inner.y >= o.y
                && inner.right() <= o.right()
                && inner.bottom() <= o.bottom()
        };
        // 그린 것은 모두 아는 방 한 칸 안에 있고, 지도 범위(따라서 주어진 칸)를 넘지 않는다.
        for (r, _) in &got {
            assert!(
                marks.iter().any(|m| within(*r, block(m.at))),
                "아는 방 밖에 그렸다: {r:?}"
            );
            assert!(within(*r, area), "칸을 넘었다: {r:?}");
        }
        // 가 본 방에는 벽 바탕과 바닥이, 문 너머 방에는 벽 바탕이 없다.
        for m in &marks {
            let b = block(m.at);
            let walls = got
                .iter()
                .filter(|(r, c)| *c == TERRAIN_WALL && within(*r, b))
                .count();
            assert_eq!(walls, m.kind.is_some() as usize, "{:?}", m.at);
        }
        assert!(
            marks.iter().any(|m| m.kind.is_none()),
            "문 너머 방이 하나는 있어야 시험이 된다"
        );
        // 지형이 실제로 실렸다: 시작방의 문 칸이 문 색으로.
        assert!(got
            .iter()
            .any(|(r, c)| *c == TERRAIN_DOOR && within(*r, block(d.start))));
    }

    /// 지금 화면의 네모는 카메라가 비추는 자리에, 지도 밖으로 나가지 않게 잘린다.
    #[test]
    fn view_frame_follows_the_camera_and_stays_on_the_map() {
        let (d, room, marks) = seen_two();
        let lay = terrain_lay(&marks, Rect::new(0.0, 0.0, 230.0, 90.0));
        let here = room_rect(d.start);
        let accent = crate::ui::ACCENT;
        let frame_of = |view: Rect| -> Rect {
            painted(&marks, &room, view, here.center(), lay)
                .into_iter()
                .filter(|(_, c)| *c == accent)
                .map(|(r, _)| r)
                .reduce(|a, b| a.combine_with(b))
                .expect("화면 테")
        };
        // 방 한가운데를 비추면 테는 그 방 안, 화면 크기(20×11.25칸)만 하다.
        let view = Rect::new(here.x, here.y + 6.0, 320.0, 180.0);
        let f = frame_of(view);
        assert!((f.w - 20.0 * lay.cell).abs() <= 1.0 && (f.h - 11.25 * lay.cell).abs() <= 1.0);
        let c = lay.at(view.center());
        assert!((f.center() - c).length() <= 1.0, "{f:?} {c:?}");
        // 지도 밖으로 반쯤 나간 카메라는 지도 가장자리에서 잘린다.
        let whole = lay.rect();
        let f = frame_of(Rect::new(
            lay_world_left(&marks) - 160.0,
            here.y,
            320.0,
            180.0,
        ));
        assert!(f.x >= whole.x && f.right() <= whole.right());
    }

    /// 그리는 범위의 왼쪽 끝(월드 px).
    fn lay_world_left(marks: &[Mark]) -> f32 {
        let ((x0, _), _) = extent(marks);
        x0 as f32 * ROOM_W as f32 * 16.0
    }

    /// 굴이 5×5로 다 알려져도 지도는 칸 안에 들어가고, 방 하나뿐이어도 부풀지 않는다.
    #[test]
    fn terrain_lay_fits_any_den() {
        let (mut d, _, _) = seen_two();
        let area = Rect::new(7.0, 3.0, 200.0, 70.0);
        for r in &mut d.rooms {
            r.visited = true;
        }
        let all = d.chart(d.start);
        let lay = terrain_lay(&all, area);
        let r = lay.rect();
        assert!(
            r.x >= area.x
                && r.y >= area.y
                && r.right() <= area.right()
                && r.bottom() <= area.bottom()
        );
        assert!(lay.cell >= 0.25);
        let one = [all[0]];
        assert!(terrain_lay(&one, area).cell <= TERRAIN_CELL_MAX);
    }
}
