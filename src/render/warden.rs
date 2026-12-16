//! 조청 할배의 싸움 그림(0437 — 코드 대역): 늙은 거미의 몸, 날아오는 굵은 줄의 띠, 쥔 줄·건 줄, 다음 말뚝, 바람 줄기.
//!
//! 할배 그림(시트·초상화)은 아직 없다 — 오면 `draw_warden`을 시트 칸 고르기로 바꾼다(까치 `mari.png`처럼 `art::BIG_SHEETS` 한 줄 +
//! `species::WARDEN.sheet_row`). 색은 다 불투명(KB 픽셀 아트 — 반투명 덧칠은 얼룩이 된다), 테두리는 몸의 가장 어두운 색.

use macroquad::prelude::*;

use super::actors::OUTLINE;
use crate::enemy::{self, Enemy};
use crate::tuning as t;
use crate::world::World;

/// 오래 묵은 조청 같은 호박색 배 · 짙은 등 무늬 · 볕 든 쪽.
const AMBER: Color = Color::new(0.62, 0.40, 0.18, 1.0);
const AMBER_DARK: Color = Color::new(0.42, 0.26, 0.12, 1.0);
const AMBER_LIT: Color = Color::new(0.82, 0.60, 0.30, 1.0);
/// 머리가슴 · 다리(마른 나무 같은 갈색 마디).
const HEAD: Color = Color::new(0.36, 0.25, 0.16, 1.0);
const LEG: Color = Color::new(0.48, 0.34, 0.22, 1.0);
const LEG_LIT: Color = Color::new(0.64, 0.48, 0.32, 1.0);
/// 늙은 털(눈썹·무릎·등의 줄무늬).
const HOARY: Color = Color::new(0.84, 0.82, 0.76, 1.0);
const EYE: Color = Color::new(0.10, 0.08, 0.10, 1.0);
const HURT: Color = Color::new(1.0, 0.58, 0.52, 1.0);
/// 다음 말뚝 표시(빛 알맹이 — 테두리 없이).
const GLOW: Color = Color::new(1.0, 0.92, 0.62, 1.0);

fn px(x: f32, y: f32, c: Color) {
    draw_rectangle(x.round(), y.round(), 1.0, 1.0, c);
}

/// 굵은 선(2px 테두리 + 1px 속) — 다리 한 마디.
fn limb(a: Vec2, b: Vec2, c: Color) {
    let (a, b) = (a.round(), b.round());
    draw_line(a.x, a.y, b.x, b.y, 3.0, OUTLINE);
    draw_line(a.x, a.y, b.x, b.y, 1.0, c);
}

/// 할배의 몸(발 자리 `pos`): 큰 호박색 배 · 작은 머리가슴 · 마디진 다리 여덟. 상태에 따라 앞다리를 든다(바람·찍기),
/// 한 다리를 줄 쪽으로 뻗어 흔든다(끊기), 물러나면 다리를 벌리고 낮게 앉는다.
pub(super) fn draw_warden(e: &Enemy, pos: Vec2, time: f32) {
    use enemy::State as S;
    let hurt = e.flash > 0.0;
    let body_c = if hurt { HURT } else { AMBER };
    let x = pos.x.round();
    let low = if e.spent { 3.0 } else { 0.0 };
    let y = pos.y.round() + low;
    // 숨: 배가 아주 조금 오르내린다.
    let breathe = ((time * 2.0).sin() * 0.6).round();
    // 앞다리 들기(바람 · 찍기 준비) — 찍는 순간 내려친다.
    let raise = match e.state {
        S::Howl { time } => (time / t::WARDEN_GUST_WARN).min(1.0) * 9.0,
        S::Thump { time } => {
            let k = time / e.thump_windup().max(0.01);
            if k < 0.85 {
                k / 0.85 * 11.0
            } else {
                0.0
            }
        }
        _ => 0.0,
    };
    // 줄을 흔드는 앞다리(끊기).
    let reach = match e.state {
        S::Gather { time } if time > 0.0 => Some(e.facing.normalize_or(vec2(1.0, 0.0))),
        _ => None,
    };
    let shiver = (time * 38.0).sin();
    // 다리 여덟: 엉덩이(머리가슴 둘레) → 무릎(높이) → 발.
    for side in [-1.0f32, 1.0] {
        for i in 0..4 {
            let fi = i as f32;
            let hip = vec2(x + side * 3.0, y - 6.0 + fi * 1.5);
            let spread = if e.spent { 3.0 } else { 0.0 };
            let mut knee = vec2(
                x + side * (9.0 + fi * 2.0 + spread),
                y - 13.0 + fi * 2.0 + low,
            );
            let mut foot = vec2(x + side * (12.0 + fi * 2.5 + spread), y + 1.0 + fi);
            if i == 0 && raise > 0.0 {
                knee.y -= raise * 0.6;
                foot = vec2(x + side * 10.0, y - 6.0 - raise);
            }
            if i == 0 && side > 0.0 {
                if let Some(d) = reach {
                    foot = hip + d * 16.0 + vec2(0.0, shiver);
                    knee = hip + d * 8.0 + vec2(0.0, -5.0);
                }
            }
            limb(hip, knee, LEG);
            limb(knee, foot, LEG);
            px(knee.x, knee.y - 1.0, LEG_LIT);
            // 늙은 무릎 털.
            px(knee.x + side, knee.y, HOARY);
        }
    }
    // 배(뒤 — 위쪽): 테두리 · 몸 · 그늘 · 볕 · 늙은 줄무늬.
    let ab = vec2(x, y - 13.0 + breathe);
    draw_ellipse(ab.x, ab.y, 10.0, 8.0, 0.0, OUTLINE);
    draw_ellipse(ab.x, ab.y, 9.0, 7.0, 0.0, body_c);
    draw_ellipse(ab.x + 1.0, ab.y + 2.0, 7.0, 4.0, 0.0, AMBER_DARK);
    draw_ellipse(ab.x - 1.0, ab.y - 1.0, 7.0, 4.0, 0.0, body_c);
    draw_ellipse(ab.x - 3.0, ab.y - 3.0, 3.0, 2.0, 0.0, AMBER_LIT);
    for k in 0..3 {
        let yy = ab.y - 2.0 + k as f32 * 2.5;
        let half = 4.0 - k as f32;
        draw_rectangle(ab.x - half, yy, half * 2.0, 1.0, HOARY);
    }
    // 머리가슴(앞 — 아래쪽): 테두리 · 몸 · 눈 넷(둘은 크게) · 하얗게 센 눈썹.
    let hd = vec2(x, y - 5.0);
    draw_ellipse(hd.x, hd.y, 6.0, 4.5, 0.0, OUTLINE);
    draw_ellipse(hd.x, hd.y, 5.0, 3.5, 0.0, if hurt { HURT } else { HEAD });
    px(hd.x - 2.0, hd.y - 2.0, LEG_LIT);
    if e.spent || e.asleep {
        // 감은 눈.
        draw_rectangle(hd.x - 3.0, hd.y, 2.0, 1.0, EYE);
        draw_rectangle(hd.x + 1.0, hd.y, 2.0, 1.0, EYE);
    } else {
        draw_rectangle(hd.x - 3.0, hd.y - 1.0, 2.0, 2.0, EYE);
        draw_rectangle(hd.x + 1.0, hd.y - 1.0, 2.0, 2.0, EYE);
        px(hd.x - 3.0, hd.y - 1.0, HOARY);
        px(hd.x + 1.0, hd.y - 1.0, HOARY);
        px(hd.x - 1.0, hd.y + 1.0, EYE);
        px(hd.x, hd.y + 1.0, EYE);
    }
    draw_rectangle(hd.x - 4.0, hd.y - 3.0, 3.0, 1.0, HOARY);
    draw_rectangle(hd.x + 1.0, hd.y - 3.0, 3.0, 1.0, HOARY);
    // 물러난 뒤: 곁에 가장 굵은 줄의 타래.
    if e.spent {
        let c = vec2(x + 12.0, y - 1.0);
        draw_ellipse(c.x, c.y, 5.0, 3.0, 0.0, OUTLINE);
        draw_ellipse(c.x, c.y, 4.0, 2.0, 0.0, super::ROPE_CREAM);
        draw_rectangle(c.x - 2.0, c.y - 1.0, 4.0, 1.0, LEG_LIT);
    }
}

/// 바닥 층(줄 위, 배우 밑): 건 굵은 줄(할배 → 말뚝), 쥔 줄(할배 → Naïl), 다음 말뚝의 빛.
pub(super) fn draw_warden_ground(w: &World) {
    let Some(p) = w.pass.as_ref() else { return };
    for (a, b) in w.warden_hung() {
        super::ridge::draw_thick_rope(a - vec2(0.0, 10.0), b - vec2(0.0, 8.0), 2.0);
    }
    if p.held {
        let me = w.player.pos;
        if let Some((from, post)) = w.warden_rope() {
            super::ridge::draw_thick_rope(from - vec2(0.0, 10.0), me - vec2(0.0, 6.0), 4.0);
            if let Some(q) = post {
                // 다음 말뚝: 둘레에서 숨 쉬는 빛 알맹이 넷(테두리 없이).
                let k = ((w.time * 4.0).sin() * 0.5 + 0.5) * 2.0;
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    let at = q + vec2(dx, dy) * (t::WARDEN_POST_R * 0.5 + k) - vec2(0.0, 6.0);
                    draw_rectangle(at.x.round(), at.y.round(), 2.0, 2.0, GLOW);
                }
            }
        }
    }
}

/// 예고 층: 날아오는 굵은 줄(띠 — 받아친다)과 바람 줄기(부는 동안).
pub(super) fn draw_warden_tells(w: &World) {
    let Some(p) = w.pass.as_ref() else { return };
    let Some((from, _)) = w.warden_rope() else {
        draw_gust(w);
        return;
    };
    if let (Some(k), false) = (p.throw_fill(), p.held) {
        let me = w.player.pos;
        let d = (me - from).normalize_or(vec2(0.0, 1.0));
        super::fx::draw_tele_lane(from + d * 10.0, me, 6.0, k);
        // 줄 끝이 날아오는 자리.
        let tip = from + (me - from) * k;
        super::ridge::draw_thick_rope(
            from - vec2(0.0, 10.0),
            tip - vec2(0.0, 6.0),
            6.0 * (1.0 - k),
        );
    }
}

/// 바람이 부는 동안 할배에게서 바깥으로 흘러가는 줄기(불투명 크림 점선 — 밀리는 쪽이 보인다).
fn draw_gust(w: &World) {
    let Some(at) = w.warden_gusting() else { return };
    for i in 0..14 {
        let a = i as f32 * std::f32::consts::TAU / 14.0 + 0.3;
        let r = 14.0 + ((w.time * 90.0 + i as f32 * 23.0) % 70.0);
        let d = vec2(a.cos(), a.sin());
        let p = at - vec2(0.0, 6.0) + d * r;
        for k in 0..4 {
            let q = (p + d * k as f32 * 2.0).round();
            draw_rectangle(q.x, q.y, 1.0, 1.0, super::ROPE_CREAM);
        }
    }
}
