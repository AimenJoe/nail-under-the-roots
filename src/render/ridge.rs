//! 바람 너머(M8, 0431)의 바닥 층: 허공 틈을 건너는 줄(systems S5 "줄 — 줄은 밝게").
//!
//! 줄은 한 칸 너비의 길이지만 판자가 아니라 꼰 밧줄 한 가닥이다: 양 끝 바위에 박은 말뚝 사이로 팽팽하게, 가운데가 살짝 처지고
//! 바람이 다 불 때는 아래(바람 쪽)로 조금 더 휜다. 밑의 안개에는 줄 그림자. 다 불투명한 색(KB 픽셀 아트).

use macroquad::prelude::*;

use crate::wild;
use crate::world::World;

/// 꼰 줄: 윗볕 · 몸 · 아랫그늘 · 꼰 자국.
const ROPE_HI: Color = Color::new(0.93, 0.89, 0.78, 1.0);
const ROPE: Color = Color::new(0.81, 0.75, 0.60, 1.0);
const ROPE_LO: Color = Color::new(0.59, 0.52, 0.39, 1.0);
const ROPE_TWIST: Color = Color::new(0.67, 0.59, 0.44, 1.0);
/// 줄 그림자(안개 위).
const ROPE_SHADE: Color = Color::new(0.43, 0.50, 0.53, 1.0);
/// 말뚝.
const STAKE: Color = Color::new(0.47, 0.35, 0.24, 1.0);
const STAKE_HI: Color = Color::new(0.62, 0.48, 0.33, 1.0);
const STAKE_LO: Color = Color::new(0.33, 0.24, 0.17, 1.0);
/// 가운데가 처지는 깊이(px)와 다 불 때 더 휘는 만큼.
const SAG: f32 = 2.0;
const SWAY: f32 = 1.5;

/// 줄 칸의 이어진 줄 하나: 첫 칸(격자), 길이(칸), 세로인가.
fn runs(rows: &[&str]) -> Vec<(i32, i32, i32, bool)> {
    let cells: std::collections::HashSet<(i32, i32)> = wild::cells_of(rows, wild::BRIDGE_MARK)
        .iter()
        .map(|c| ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32))
        .collect();
    let has = |x: i32, y: i32| cells.contains(&(x, y));
    let mut out = Vec::new();
    for &(x, y) in &cells {
        let across = has(x - 1, y) || has(x + 1, y) || !(has(x, y - 1) || has(x, y + 1));
        if across && !has(x - 1, y) {
            let n = (0..).take_while(|k| has(x + k, y)).count() as i32;
            out.push((x, y, n, false));
        } else if !across && !has(x, y - 1) {
            let n = (0..).take_while(|k| has(x, y + k)).count() as i32;
            out.push((x, y, n, true));
        }
    }
    out.sort_unstable();
    out
}

/// 바닥 층(굽기 위, 배우 밑): 바람 너머 지도의 줄들.
pub(super) fn draw_ridge_ground(w: &World) {
    if w.adv.place != crate::adventure::Place::Wild || !wild::is_ridge(w.adv.region) {
        return;
    }
    let Some(r) = w.adv.region else {
        return;
    };
    let gust = wild::gust(w.time);
    for (x, y, n, down) in runs(wild::REGIONS[r].rows) {
        draw_rope(x, y, n, down, gust, w.time);
    }
}

fn draw_rope(cx: i32, cy: i32, n: i32, down: bool, gust: f32, time: f32) {
    // 줄은 양 끝 바위 칸 안쪽 4px까지(말뚝 자리).
    let len = (n * 16 + 8) as f32;
    let flutter = (time * 9.0).sin() * 0.5 + 0.5;
    let sway = gust * SWAY * (0.6 + 0.4 * flutter);
    if !down {
        let (x0, y0) = ((cx * 16 - 4) as f32, (cy * 16 + 8) as f32);
        for k in 0..len as i32 {
            let t = k as f32 / len;
            let bend = (t * std::f32::consts::PI).sin();
            let y = (y0 + bend * (SAG + sway)).round();
            let x = x0 + k as f32;
            draw_rectangle(x, y + 7.0, 1.0, 2.0, ROPE_SHADE);
            draw_rectangle(x, y - 1.0, 1.0, 1.0, ROPE_HI);
            draw_rectangle(x, y, 1.0, 1.0, ROPE);
            draw_rectangle(x, y + 1.0, 1.0, 1.0, ROPE_LO);
            if k % 4 == 0 {
                draw_rectangle(x, y, 1.0, 1.0, ROPE_TWIST);
            }
        }
        draw_stake(x0, y0);
        draw_stake(x0 + len - 1.0, y0);
    } else {
        let (x0, y0) = ((cx * 16 + 8) as f32, (cy * 16 - 4) as f32);
        for k in 0..len as i32 {
            let t = k as f32 / len;
            let bend = (t * std::f32::consts::PI).sin();
            // 세로 줄은 바람(아래)을 따라 놓였으니 옆으로 조금만 흔들린다.
            let x = (x0 + bend * sway * 0.5).round();
            let y = y0 + k as f32;
            draw_rectangle(x + 4.0, y + 3.0, 2.0, 1.0, ROPE_SHADE);
            draw_rectangle(x - 1.0, y, 1.0, 1.0, ROPE_HI);
            draw_rectangle(x, y, 1.0, 1.0, ROPE);
            draw_rectangle(x + 1.0, y, 1.0, 1.0, ROPE_LO);
            if k % 4 == 0 {
                draw_rectangle(x, y, 1.0, 1.0, ROPE_TWIST);
            }
        }
        draw_stake(x0, y0);
        draw_stake(x0, y0 + len - 1.0);
    }
}

/// 줄 끝의 말뚝: 바위에 박힌 굵은 나무, 줄이 두 번 감겼다. `at` = 줄이 닿는 점.
fn draw_stake(ax: f32, ay: f32) {
    let (x, y) = (ax.round() - 2.0, ay.round() - 6.0);
    draw_rectangle(x, y, 4.0, 9.0, STAKE);
    draw_rectangle(x, y, 1.0, 9.0, STAKE_HI);
    draw_rectangle(x + 3.0, y, 1.0, 9.0, STAKE_LO);
    draw_rectangle(x, y, 4.0, 1.0, STAKE_HI);
    // 감긴 줄 두 바퀴.
    draw_rectangle(x, y + 5.0, 4.0, 1.0, ROPE_HI);
    draw_rectangle(x, y + 6.0, 4.0, 1.0, ROPE);
    draw_rectangle(x, y + 7.0, 4.0, 1.0, ROPE_LO);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 오르막의 줄은 가로 셋, 바람 고개의 줄은 가로 둘·세로 하나 — 이어진 줄 칸이 한 줄로 묶인다.
    #[test]
    fn ropes_group_into_runs() {
        let climb = runs(wild::REGIONS[wild::CLIMB].rows);
        assert_eq!(climb.len(), 3, "{climb:?}");
        assert!(climb.iter().all(|r| !r.3 && r.2 == 7), "{climb:?}");
        let pass = runs(wild::REGIONS[wild::PASS].rows);
        assert_eq!(pass.iter().filter(|r| r.3).count(), 1, "{pass:?}");
        assert_eq!(pass.iter().filter(|r| !r.3).count(), 2, "{pass:?}");
    }
}
