//! 길 칸의 그림(0319): 길 지도(화면 패스, `app/stage.rs`)와 굴의 구멍 앞 바닥 표지(월드 패스, `render/props.rs`)가 같은 그림을 쓴다 —
//! 바닥에서 본 그림이 지도의 그 칸이다. 그리는 쪽이 붓(`Pen`)을 넘긴다.

use macroquad::prelude::*;

use crate::route::NodeKind;

/// 붓: 사각형·채운 원·원 테. 화면 패스는 `Ui`로, 월드 패스는 macroquad로 바로.
pub struct Pen<'a> {
    pub rect: &'a dyn Fn(Rect, Color),
    pub disc: &'a dyn Fn(Vec2, f32, Color),
    pub ring: &'a dyn Fn(Vec2, f32, Color),
}

/// 칸 그림: 종류마다 다른 작은 기호(글자 없이 읽히게). 모르는 칸(`None`)은 바탕만 — "?"는 부르는 쪽이 쓴다.
pub fn draw(pen: &Pen, p: Vec2, kind: Option<NodeKind>, dim: bool) {
    let a = if dim { 0.45 } else { 1.0 };
    let col = |r: f32, g: f32, b: f32| Color::new(r, g, b, a);
    let big = matches!(kind, Some(NodeKind::Boss | NodeKind::Warren));
    let r = if big { 8.0 } else { 6.0 };
    (pen.disc)(p, r + 1.0, col(0.17, 0.11, 0.16));
    (pen.disc)(p, r, col(0.30, 0.22, 0.20));
    match kind {
        Some(NodeKind::Burrow) => {
            (pen.rect)(
                Rect::new(p.x - 3.0, p.y - 1.0, 6.0, 3.0),
                col(0.05, 0.03, 0.06),
            );
            (pen.rect)(
                Rect::new(p.x - 4.0, p.y + 2.0, 8.0, 1.0),
                col(0.55, 0.40, 0.28),
            );
        }
        Some(NodeKind::Nest) => {
            (pen.rect)(
                Rect::new(p.x - 3.0, p.y - 1.0, 2.0, 2.0),
                col(1.0, 0.25, 0.4),
            );
            (pen.rect)(
                Rect::new(p.x + 1.0, p.y - 1.0, 2.0, 2.0),
                col(1.0, 0.25, 0.4),
            );
            (pen.rect)(
                Rect::new(p.x - 4.0, p.y - 4.0, 2.0, 1.0),
                col(0.6, 0.35, 0.7),
            );
            (pen.rect)(
                Rect::new(p.x + 2.0, p.y - 4.0, 2.0, 1.0),
                col(0.6, 0.35, 0.7),
            );
        }
        Some(NodeKind::Cache) => {
            (pen.rect)(
                Rect::new(p.x - 3.0, p.y - 2.0, 6.0, 5.0),
                col(0.55, 0.36, 0.22),
            );
            (pen.rect)(
                Rect::new(p.x - 3.0, p.y - 2.0, 6.0, 1.0),
                col(0.36, 0.22, 0.14),
            );
            (pen.rect)(Rect::new(p.x - 1.0, p.y, 2.0, 1.0), col(0.95, 0.8, 0.35));
        }
        Some(NodeKind::Spring) => {
            (pen.disc)(p + vec2(0.0, 1.0), 2.5, col(0.45, 0.75, 1.0));
            (pen.rect)(
                Rect::new(p.x - 1.0, p.y - 3.0, 2.0, 2.0),
                col(0.45, 0.75, 1.0),
            );
            (pen.rect)(Rect::new(p.x - 1.0, p.y, 1.0, 1.0), col(0.9, 0.97, 1.0));
        }
        Some(NodeKind::Elite) => {
            // 실타래(0147): 엇갈려 감긴 보라 실 + 가운데 붉은 눈 하나.
            (pen.ring)(p, 4.0, col(0.75, 0.50, 0.95));
            for (dx, dy) in [(-3.0, -1.0), (-2.0, 1.0), (1.0, -3.0), (2.0, 2.0)] {
                (pen.rect)(
                    Rect::new(p.x + dx, p.y + dy, 2.0, 1.0),
                    col(0.75, 0.50, 0.95),
                );
            }
            (pen.rect)(
                Rect::new(p.x - 1.0, p.y - 1.0, 2.0, 2.0),
                col(1.0, 0.25, 0.4),
            );
        }
        Some(NodeKind::Boss) => {
            // 뿌리 왕관 + 붉은 눈.
            for dx in [-4.0, -1.0, 2.0] {
                (pen.rect)(
                    Rect::new(p.x + dx, p.y - 5.0, 2.0, 3.0),
                    col(0.6, 0.35, 0.7),
                );
            }
            (pen.rect)(Rect::new(p.x - 3.0, p.y, 2.0, 2.0), col(1.0, 0.25, 0.4));
            (pen.rect)(Rect::new(p.x + 1.0, p.y, 2.0, 2.0), col(1.0, 0.25, 0.4));
        }
        Some(NodeKind::Warren) => {
            // 흰 실이 감긴 굴 구멍 + 시든 꽃잎 하나(0165).
            (pen.rect)(
                Rect::new(p.x - 4.0, p.y - 2.0, 8.0, 5.0),
                col(0.05, 0.03, 0.06),
            );
            for (dx, dy, w) in [
                (-5.0, -3.0, 4.0),
                (1.0, -4.0, 4.0),
                (-2.0, 3.0, 5.0),
                (3.0, 1.0, 3.0),
            ] {
                (pen.rect)(Rect::new(p.x + dx, p.y + dy, w, 1.0), col(0.94, 0.92, 0.99));
            }
            (pen.rect)(
                Rect::new(p.x - 1.0, p.y - 1.0, 2.0, 1.0),
                col(0.74, 0.56, 0.60),
            );
            (pen.rect)(Rect::new(p.x, p.y - 1.0, 1.0, 1.0), col(0.98, 0.70, 0.78));
        }
        None => {}
    }
}
