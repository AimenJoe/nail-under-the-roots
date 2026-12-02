//! 굴 지도 그림(0315): 화면 미니맵(HUD 오른쪽 위)과 일시정지 지도 탭이 같은 함수로 `Dungeon::chart`를 그린다.
//! 가 본 방은 채운 칸(종류마다 색), 지금 방은 밝은 테, 문 너머의 안 가 본 방은 윤곽만. 칸 안의 색 점은 그 방을 비우면 나오는 것
//! (문 앞 바닥 표지와 같은 색, 0263), 센 방(물결·버티기)은 윤곽이 붉다.

use super::*;
use crate::dungeon::{Bounty, Known, Mark, RoomKind, DIRS};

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
        RoomKind::Start | RoomKind::Combat => Color::new(0.40, 0.33, 0.44, 1.0),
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
            if !m.doors[k] || m.hall == Some(k) {
                continue;
            }
            let c = r.center();
            let d = match (dx, dy) {
                (1, 0) => Rect::new(r.right(), (c.y - dw / 2.0).round(), st.gap.x, dw),
                (-1, 0) => Rect::new(r.x - st.gap.x, (c.y - dw / 2.0).round(), st.gap.x, dw),
                (0, 1) => Rect::new((c.x - dh / 2.0).round(), r.bottom(), dh, st.gap.y),
                _ => Rect::new((c.x - dh / 2.0).round(), r.y - st.gap.y, dh, st.gap.y),
            };
            paint(d, door);
        }
    }
    let mut here: Option<Rect> = None;
    for m in marks {
        let r = rect(m.at);
        match m.kind {
            Some(k) => {
                let c = kind_color(k);
                paint(r, c);
                // 넓은 방(0244): 짝 방 쪽 틈을 같은 색으로 메워 한 방으로.
                match m.hall.map(|k| DIRS[k]) {
                    Some((1, 0)) => paint(Rect::new(r.right(), r.y, st.gap.x, r.h), c),
                    Some((0, 1)) => paint(Rect::new(r.x, r.bottom(), r.w, st.gap.y), c),
                    _ => {}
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
        if let Some((b, _)) = m.bounty {
            let c = r.center();
            let s = (st.cell.y / 2.0).floor().max(2.0);
            let pip = Rect::new((c.x - s / 2.0).round(), (c.y - s / 2.0).round(), s, s);
            if st.cell.y >= 8.0 {
                paint(
                    Rect::new(pip.x - 1.0, pip.y - 1.0, pip.w + 2.0, pip.h + 2.0),
                    OUTLINE,
                );
            }
            paint(pip, bounty_color(b));
        }
        if m.known == Known::Here {
            here = Some(here.map_or(r, |h| h.combine_with(r)));
        }
    }
    // 지금 방: 밝은 테(넓은 방은 두 칸을 한 테로) + 숨 쉬는 흰 점.
    if let Some(h) = here {
        frame(
            paint,
            Rect::new(h.x - 1.0, h.y - 1.0, h.w + 2.0, h.h + 2.0),
            crate::ui::ACCENT,
        );
        let a = 0.65 + 0.35 * (time * 4.0).sin();
        let s = (st.cell.y / 2.0).floor().max(2.0);
        let c = h.center();
        paint(
            Rect::new((c.x - s / 2.0).round(), (c.y - s / 2.0).round(), s, s),
            Color::new(1.0, 1.0, 1.0, a),
        );
    }
}
