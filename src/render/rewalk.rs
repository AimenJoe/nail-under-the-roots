//! 다시 걷기(0465)의 새 길 그림: 언덕의 풀길(밟힌 두 줄 + 끝의 노란 끈 말뚝) · 나루의 징검돌 · 정원 도랑의 디딤돌.
//! 가지 층의 새 다리는 다리 그림(`canopy::draw_bridges`)이 같이 그린다. 다 불투명한 색, 돌의 테두리는 제 색을 짙게(KB 픽셀 아트).

use macroquad::prelude::*;

use crate::errands::NewPath;
use crate::world::World;

/// 밟힌 흙(풀길의 두 줄).
const TROD: Color = Color::new(0.62, 0.52, 0.36, 1.0);
const TROD_LO: Color = Color::new(0.52, 0.43, 0.29, 1.0);
/// 벤 풀의 밑동.
const STUBBLE: Color = Color::new(0.47, 0.62, 0.31, 1.0);
/// 말뚝과 노란 끈(라미의 샛길 막대와 같은 끈).
const STAKE: Color = Color::new(0.50, 0.37, 0.24, 1.0);
const STAKE_HI: Color = Color::new(0.66, 0.51, 0.34, 1.0);
const CORD: Color = Color::new(0.96, 0.80, 0.26, 1.0);
const CORD_LO: Color = Color::new(0.78, 0.59, 0.16, 1.0);
/// 납작한 강돌(나루) · 이끼 낀 디딤돌(정원).
const STONE: Color = Color::new(0.66, 0.66, 0.62, 1.0);
const STONE_HI: Color = Color::new(0.80, 0.80, 0.75, 1.0);
const STONE_LO: Color = Color::new(0.42, 0.42, 0.40, 1.0);
const MOSS: Color = Color::new(0.45, 0.60, 0.32, 1.0);
/// 돌 둘레의 물결(깊은 물 위).
const RING: Color = Color::new(0.47, 0.62, 0.70, 1.0);

/// 새 길(바닥 층 — 정렬 그리기 전).
pub(super) fn draw_new_path(w: &World) {
    let Some(path) = w.new_path_here() else {
        return;
    };
    let cells = path.cells();
    match path {
        NewPath::Hill => draw_mown_lane(&cells),
        NewPath::Water => {
            for (k, &(x, y)) in cells.iter().enumerate() {
                draw_stone(x, y, k, w.time, false);
            }
        }
        NewPath::Garden => {
            for (k, &(x, y)) in cells.iter().enumerate() {
                draw_stone(x, y, k, w.time, true);
            }
            // 곁에 묻힌 도토리 하나(도토의 표시).
            if let Some(&(x, y)) = cells.last() {
                let (px, py) = (x as f32 * 16.0 + 15.0, y as f32 * 16.0 + 11.0);
                draw_rectangle(px, py, 3.0, 2.0, Color::new(0.48, 0.31, 0.17, 1.0));
                draw_rectangle(px, py - 1.0, 3.0, 1.0, Color::new(0.36, 0.27, 0.18, 1.0));
            }
        }
        NewPath::Canopy => {}
    }
}

/// 풀길: 벤 칸마다 밑동 점 몇 개, 위아래 줄에 밟힌 흙 한 줄씩(두 줄 길), 양 끝엔 노란 끈을 맨 말뚝.
fn draw_mown_lane(cells: &[(i32, i32)]) {
    let Some(&(x0, _)) = cells.iter().min_by_key(|c| c.0) else {
        return;
    };
    let x1 = cells.iter().map(|c| c.0).max().unwrap_or(x0);
    let y0 = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let y1 = cells.iter().map(|c| c.1).max().unwrap_or(y0);
    for &(x, y) in cells {
        let (px, py) = (x as f32 * 16.0, y as f32 * 16.0);
        for k in 0..3 {
            let h = spot(x, y, k);
            let sx = px + (h % 15) as f32;
            let sy = py + ((h >> 4) % 15) as f32;
            draw_rectangle(sx, sy, 1.0, 1.0, STUBBLE);
        }
        // 한 칸 안쪽으로 밟힌 줄: 위 줄은 칸의 아래쪽, 아래 줄은 칸의 위쪽 — 두 줄 사이로 풀 밑동 띠가 남는다.
        let ly = if y == y0 { py + 9.0 } else { py + 3.0 };
        draw_rectangle(px, ly, 16.0, 3.0, TROD);
        draw_rectangle(px, ly + 2.0, 16.0, 1.0, TROD_LO);
        // 줄 가장자리의 흙 부스러기 하나(곧은 금이 아니라 밟힌 자리로 읽히게).
        let h = spot(x, y, 7);
        draw_rectangle(
            px + (h % 14) as f32,
            ly - 1.0 + ((h >> 5) % 2) as f32 * 4.0,
            2.0,
            1.0,
            TROD_LO,
        );
    }
    let top = y0 as f32 * 16.0 + 2.0;
    let bottom = y1 as f32 * 16.0 + 14.0;
    for sx in [x0 as f32 * 16.0 - 2.0, x1 as f32 * 16.0 + 16.0] {
        for sy in [top, bottom] {
            draw_stake(sx, sy);
        }
        // 위아래 말뚝을 잇는 끈(길 어귀 표시).
        draw_rectangle(sx + 1.0, top - 4.0, 1.0, bottom - top, CORD_LO);
    }
}

/// 말뚝 하나(발이 `y`): 몸 + 볕 + 매듭 끈.
fn draw_stake(x: f32, y: f32) {
    draw_rectangle(x, y - 8.0, 3.0, 8.0, STAKE);
    draw_rectangle(x, y - 8.0, 1.0, 8.0, STAKE_HI);
    draw_rectangle(x - 1.0, y - 6.0, 5.0, 2.0, CORD);
    draw_rectangle(x - 1.0, y - 5.0, 5.0, 1.0, CORD_LO);
    draw_rectangle(x + 3.0, y - 4.0, 1.0, 2.0, CORD);
}

/// 돌 하나(칸 가운데쯤, 칸마다 조금씩 비껴): 테두리 · 몸 · 윗볕 — 정원 것은 이끼, 나루 것은 둘레에 물결.
fn draw_stone(x: i32, y: i32, k: usize, time: f32, mossy: bool) {
    let h = spot(x, y, 3);
    let cx = (x as f32 * 16.0 + 8.0 + (h % 3) as f32 - 1.0).round();
    let cy = (y as f32 * 16.0 + 9.0 + ((h >> 3) % 3) as f32 - 1.0).round();
    let (rw, rh) = (5.0 + (h >> 6) as f32 % 2.0, 3.0);
    if !mossy {
        // 물결: 돌마다 박자를 달리해 한 칸 넓어졌다 돌아온다.
        let grow = (((time * 1.4 + k as f32 * 0.7).sin() + 1.0) * 0.5).round();
        let (gw, gh) = (rw + 2.0 + grow, rh + 2.0);
        draw_rectangle(cx - gw, cy - 1.0, 1.0, 3.0, RING);
        draw_rectangle(cx + gw - 1.0, cy - 1.0, 1.0, 3.0, RING);
        draw_rectangle(cx - gw + 2.0, cy + gh - 1.0, gw * 2.0 - 4.0, 1.0, RING);
    }
    // 테두리(짙은 제 색) — 모서리를 한 점씩 깎은 둥근 네모.
    draw_rectangle(cx - rw, cy - rh + 1.0, rw * 2.0, rh * 2.0, STONE_LO);
    draw_rectangle(
        cx - rw + 1.0,
        cy - rh,
        rw * 2.0 - 2.0,
        rh * 2.0 + 2.0,
        STONE_LO,
    );
    // 몸.
    draw_rectangle(
        cx - rw + 1.0,
        cy - rh + 1.0,
        rw * 2.0 - 2.0,
        rh * 2.0,
        STONE,
    );
    // 윗볕 한 줄.
    draw_rectangle(cx - rw + 2.0, cy - rh + 1.0, rw * 2.0 - 4.0, 1.0, STONE_HI);
    if mossy {
        draw_rectangle(cx - rw + 1.0, cy + rh - 1.0, 3.0, 1.0, MOSS);
        draw_rectangle(cx + rw - 3.0, cy - rh + 2.0, 2.0, 1.0, MOSS);
    }
}

/// 칸마다 고정된 작은 수(같은 칸 = 같은 그림).
fn spot(x: i32, y: i32, k: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(2_654_435_761)
        ^ (y as u32).wrapping_mul(40_503)
        ^ (k as u32).wrapping_mul(97);
    h ^= h >> 11;
    h.wrapping_mul(0x2c1b_3c6d)
}

/// 수첩 그림(`Spot::Rewalk`): 새 길 넷을 한 줄로 — 끈 말뚝 · 징검돌 · 다리 판자 · 이끼 디딤돌.
pub(super) fn draw_rewalk_note(foot: Vec2) {
    let o = (foot + vec2(-13.0, -4.0)).round();
    // 밟힌 흙 줄이 넷을 잇는다.
    draw_rectangle(o.x, o.y + 2.0, 27.0, 2.0, TROD);
    draw_rectangle(o.x, o.y + 3.0, 27.0, 1.0, TROD_LO);
    draw_stake(o.x + 1.0, o.y + 3.0);
    for (dx, mossy) in [(8.0, false), (22.0, true)] {
        let c = vec2(o.x + dx, o.y + 1.0);
        draw_rectangle(c.x - 3.0, c.y - 1.0, 6.0, 3.0, STONE_LO);
        draw_rectangle(c.x - 2.0, c.y - 1.0, 4.0, 2.0, STONE);
        draw_rectangle(c.x - 2.0, c.y - 1.0, 4.0, 1.0, STONE_HI);
        if mossy {
            draw_rectangle(c.x - 2.0, c.y + 1.0, 2.0, 1.0, MOSS);
        }
    }
    // 다리 판자 셋 + 양옆 줄.
    let b = vec2(o.x + 13.0, o.y - 4.0);
    for k in 0..3 {
        draw_rectangle(b.x, b.y + k as f32 * 3.0, 5.0, 2.0, STAKE_HI);
        draw_rectangle(b.x, b.y + k as f32 * 3.0 + 1.0, 5.0, 1.0, STAKE);
    }
    draw_rectangle(b.x - 1.0, b.y, 1.0, 9.0, CORD_LO);
    draw_rectangle(b.x + 5.0, b.y, 1.0, 9.0, CORD_LO);
}
