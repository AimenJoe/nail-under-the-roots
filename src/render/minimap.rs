//! 굴 지도 그림(0315): 화면 미니맵(HUD 오른쪽 위)과 일시정지 지도 탭이 같은 함수로 `Dungeon::chart`를 그린다.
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

/// 지도 탭(0316): 큰 칸 — 방 종류·보상을 그림으로. 굴이 커서 안 들어가면 `TAB_MID`.
pub const TAB_BIG: Style = Style {
    cell: Vec2::new(36.0, 16.0),
    gap: Vec2::new(8.0, 6.0),
};
pub const TAB_MID: Style = Style {
    cell: Vec2::new(28.0, 11.0),
    gap: Vec2::new(6.0, 4.0),
};
/// 5×5 굴에 범례가 세 줄일 때도 들어가는 칸.
pub const TAB_SMALL: Style = Style {
    cell: Vec2::new(22.0, 9.0),
    gap: Vec2::new(5.0, 3.0),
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
    // 지금 방의 칸들: 선 칸에서 튼 벽을 따라(넓은 방 0244·0320).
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
        let ink = Color::new(0.09, 0.06, 0.11, 0.9);
        if let Some(g) = m.kind.and_then(kind_glyph).filter(|_| glyphs) {
            stamp(paint, r.center(), g, ink);
        }
        if let Some((b, _)) = m.bounty {
            let c = r.center();
            if glyphs {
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
            } else {
                let s = (st.cell.y / 2.0).floor().max(2.0);
                paint(
                    Rect::new((c.x - s / 2.0).round(), (c.y - s / 2.0).round(), s, s),
                    bounty_color(b),
                );
            }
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
