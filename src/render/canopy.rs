//! 수관 마을(M6, 0384)의 그림: 큰 나무의 줄기·문, 밧줄 다리, 떨어진 바구니, 내려앉는 잎 더미, 층 사이 전환의 줄기 속 단면.
//! 받을 그림(`docs/art/ch2-canopy-prompts.md` 4-1·4-2)이 오기 전까지의 코드 그림이다. 불투명색만(KB
//! `guides/pixel-art-without-an-artist.md` — 반투명 섞기는 바닥 위에서 얼룩이 된다). 허공·껍질 바닥은 굽기(`Baker::with_air`).

use super::*;
use crate::wild;

const BARK: Color = Color::new(0.40, 0.28, 0.20, 1.0);
const BARK_RIDGE: Color = Color::new(0.52, 0.38, 0.26, 1.0);
const BARK_HI: Color = Color::new(0.64, 0.49, 0.33, 1.0);
const BARK_CRACK: Color = Color::new(0.24, 0.16, 0.12, 1.0);
const BARK_SHADE: Color = Color::new(0.30, 0.21, 0.15, 1.0);
const MOSS: Color = Color::new(0.38, 0.52, 0.27, 1.0);
const MOSS_HI: Color = Color::new(0.52, 0.66, 0.32, 1.0);
const DOOR: Color = Color::new(0.09, 0.06, 0.05, 1.0);
const DOOR_RIM: Color = Color::new(0.72, 0.56, 0.38, 1.0);
const ROPE: Color = Color::new(0.80, 0.70, 0.46, 1.0);
const ROPE_DARK: Color = Color::new(0.56, 0.46, 0.28, 1.0);
const PLANK: Color = Color::new(0.70, 0.52, 0.32, 1.0);
const PLANK_DARK: Color = Color::new(0.52, 0.37, 0.23, 1.0);
const PLANK_HI: Color = Color::new(0.82, 0.66, 0.44, 1.0);
/// 다리 밑 허공에 지는 그림자(허공 그림의 가장 짙은 색과 같은 쪽).
const UNDER: Color = Color::new(0.04, 0.09, 0.08, 1.0);
const WEAVE: Color = Color::new(0.66, 0.50, 0.30, 1.0);
const WEAVE_DARK: Color = Color::new(0.46, 0.33, 0.19, 1.0);
const WEAVE_HI: Color = Color::new(0.82, 0.68, 0.44, 1.0);
const LEAF: Color = Color::new(0.42, 0.60, 0.28, 1.0);
const LEAF_DARK: Color = Color::new(0.28, 0.44, 0.22, 1.0);
const LEAF_GOLD: Color = Color::new(0.76, 0.62, 0.28, 1.0);

/// 칸마다 같은 0..1 값.
fn h01(x: i32, y: i32, k: u32) -> f32 {
    super::props::hash01(
        (x as u32).wrapping_mul(7919) ^ (y as u32).wrapping_mul(104_729),
        k,
    )
}

/// 바닥 층(굽기 위, 배우 밑): 큰 줄기 · 밧줄 다리 · 떨어진 바구니 · 잎 더미.
pub(super) fn draw_canopy_ground(w: &World) {
    let Some(r) = w
        .adv
        .region
        .filter(|_| w.adv.place == crate::adventure::Place::Wild)
    else {
        return;
    };
    if wild::layer_of(Some(r)).is_none() {
        return;
    }
    let rows = wild::REGIONS[r].rows;
    draw_great_trunk(rows);
    draw_bridges(rows);
    for c in wild::cells_of(rows, wild::BASKET_MARK) {
        draw_fallen_basket(c);
    }
    if let Some(l) = wild::LAYERS
        .iter()
        .find_map(|l| l.fall.filter(|f| f.0 == r))
    {
        if let Some(at) = crate::map::parse(rows)
            .marks
            .iter()
            .find(|(m, _)| *m == l.1)
            .map(|(_, at)| *at)
        {
            draw_leaf_pile(at, w.time);
        }
    }
}

/// 큰 나무의 줄기(지도 글자 `Y`): 지도 위끝까지 솟은 둥근 기둥 — 왼쪽 볕, 오른쪽 그늘, 세로 결·갈라진 틈·이끼.
/// 줄기 안의 길목 칸(`^`·`v`)은 둥근 문. 밑동은 뿌리가 바닥으로 퍼진다.
fn draw_great_trunk(rows: &[&str]) {
    let cells = wild::cells_of(rows, wild::TRUNK_MARK);
    if cells.is_empty() {
        return;
    }
    let (mut x0, mut x1, mut y1) = (f32::MAX, f32::MIN, f32::MIN);
    for c in &cells {
        x0 = x0.min(c.x - 8.0);
        x1 = x1.max(c.x + 8.0);
        y1 = y1.max(c.y + 8.0);
    }
    let top = -64.0;
    let wd = x1 - x0;
    // 밑동의 뿌리: 양옆으로 둘씩, 바닥으로 비스듬히 내려가며 가늘어진다(계단처럼 보이지 않게 3px마다 한 점씩 내려간다).
    for side in [-1.0f32, 1.0] {
        let edge = if side < 0.0 { x0 } else { x1 };
        for (k, (len, y)) in [(16.0f32, y1 - 12.0), (10.0, y1 - 5.0)]
            .into_iter()
            .enumerate()
        {
            let mut d = 0.0;
            while d < len {
                let thick = (5.0 - 3.0 * d / len).round();
                let x = if side < 0.0 { edge - d - 2.0 } else { edge + d };
                let yy = y + (d / 3.0).floor() + k as f32;
                draw_rectangle(x, yy, 2.0, thick, BARK);
                draw_rectangle(x, yy, 2.0, 1.0, BARK_RIDGE);
                draw_rectangle(x, yy + thick, 2.0, 1.0, BARK_CRACK);
                d += 2.0;
            }
        }
    }
    draw_rectangle(x0, top, wd, y1 - top, BARK);
    // 세로 결: 6px마다 등(밝은 줄 2px)과 틈(어두운 줄 1px), 줄마다 조금씩 흔들린다(점 격자 그대로 — 4px 마디로 옮긴다).
    let mut x = x0 + 2.0;
    let mut i = 0;
    while x < x1 - 3.0 {
        let mut y = top;
        while y < y1 {
            let jig = (h01(i, (y / 8.0) as i32, 5) * 3.0).floor() - 1.0;
            draw_rectangle(x + jig, y, 2.0, 8.0, BARK_RIDGE);
            if h01(i, (y / 8.0) as i32, 6) < 0.55 {
                draw_rectangle(x + jig + 3.0, y, 1.0, 8.0, BARK_CRACK);
            }
            y += 8.0;
        }
        x += 6.0 + (h01(i, 0, 7) * 2.0).floor();
        i += 1;
    }
    // 둥근 기둥: 왼쪽 볕 띠, 오른쪽 그늘 띠.
    draw_rectangle(x0, top, 2.0, y1 - top, BARK_HI);
    draw_rectangle(x0 + 2.0, top, 1.0, y1 - top, BARK_RIDGE);
    draw_rectangle(x1 - 7.0, top, 7.0, y1 - top, BARK_SHADE);
    draw_rectangle(x1 - 2.0, top, 2.0, y1 - top, BARK_CRACK);
    // 이끼 얼룩(밑동 쪽에 많다).
    for k in 0..7 {
        let fx = x0 + 4.0 + (h01(k, 1, 8) * (wd - 14.0)).floor();
        let fy = y1 - 10.0 - (h01(k, 2, 9) * h01(k, 3, 9) * (y1 - top - 20.0)).floor();
        let fw = 4.0 + (h01(k, 4, 10) * 6.0).floor();
        draw_rectangle(fx, fy, fw, 3.0, MOSS);
        draw_rectangle(fx + 1.0, fy, fw - 2.0, 1.0, MOSS_HI);
    }
    // 밑동이 바닥에 닿는 그늘.
    draw_rectangle(x0 - 2.0, y1, wd + 4.0, 2.0, BARK_CRACK);
    // 문: 줄기 안의 길목 칸들.
    let door: Vec<Vec2> = ['^', 'v']
        .iter()
        .flat_map(|m| wild::cells_of(rows, *m))
        .filter(|c| c.x > x0 && c.x < x1 && c.y < y1)
        .collect();
    if let (Some(l), Some(r)) = (
        door.iter().map(|c| c.x).reduce(f32::min),
        door.iter().map(|c| c.x).reduce(f32::max),
    ) {
        let (dl, dr) = (l - 6.0, r + 6.0);
        let bottom = door.iter().map(|c| c.y + 8.0).fold(f32::MIN, f32::max);
        let dtop = bottom - 22.0;
        // 둥근 윗머리: 위 3줄은 양옆을 들여 깎는다.
        for (k, inset) in [(0.0, 5.0), (1.0, 3.0), (2.0, 1.0)] {
            draw_rectangle(
                dl + inset - 1.0,
                dtop + k - 1.0,
                dr - dl - inset * 2.0 + 2.0,
                1.0,
                DOOR_RIM,
            );
            draw_rectangle(dl + inset, dtop + k, dr - dl - inset * 2.0, 1.0, DOOR);
        }
        draw_rectangle(dl - 1.0, dtop + 2.0, 1.0, bottom - dtop - 2.0, DOOR_RIM);
        draw_rectangle(dr, dtop + 2.0, 1.0, bottom - dtop - 2.0, DOOR_RIM);
        draw_rectangle(dl, dtop + 3.0, dr - dl, bottom - dtop - 3.0, DOOR);
        // 안쪽 디딤 홈(오르는 길이 보인다).
        for k in 0..3 {
            let y = bottom - 4.0 - k as f32 * 5.0;
            draw_rectangle(dl + 3.0, y, dr - dl - 6.0, 1.0, BARK_SHADE);
        }
    }
}

/// 밧줄 다리(지도 글자 `-`): 허공 위 한 칸 너비 — 가로 다리는 세로 판자, 세로 다리는 가로 판자. 양옆 밧줄, 밑의 허공엔 그림자.
fn draw_bridges(rows: &[&str]) {
    let at = |x: i32, y: i32| -> char {
        if x < 0 || y < 0 {
            return ' ';
        }
        rows.get(y as usize)
            .and_then(|r| r.chars().nth(x as usize))
            .unwrap_or(' ')
    };
    let solid = |c: char| c != wild::AIR_MARK;
    for c in wild::cells_of(rows, wild::BRIDGE_MARK) {
        let (cx, cy) = ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32);
        let across = solid(at(cx - 1, cy)) || solid(at(cx + 1, cy));
        let (x, y) = (c.x - 8.0, c.y - 8.0);
        if across {
            // 가로 다리: 판자 셋(4px + 틈), 위아래 밧줄.
            draw_rectangle(x, y + 13.0, 16.0, 4.0, UNDER);
            for k in 0..4 {
                let px = x + k as f32 * 4.0;
                let sag = if k % 2 == 0 { 0.0 } else { 1.0 };
                draw_rectangle(px, y + 3.0 + sag, 3.0, 10.0, PLANK);
                draw_rectangle(px, y + 3.0 + sag, 3.0, 1.0, PLANK_HI);
                draw_rectangle(px + 2.0, y + 4.0 + sag, 1.0, 9.0, PLANK_DARK);
            }
            draw_rectangle(x, y + 2.0, 16.0, 1.0, ROPE);
            draw_rectangle(x, y + 13.0, 16.0, 1.0, ROPE_DARK);
            // 다리가 바닥에 닿는 끝: 말뚝.
            for (dx, nx) in [(-1, x), (1, x + 13.0)] {
                if solid(at(cx + dx, cy)) && at(cx + dx, cy) != wild::BRIDGE_MARK {
                    draw_rectangle(nx, y, 3.0, 5.0, PLANK_DARK);
                    draw_rectangle(nx, y, 3.0, 1.0, PLANK_HI);
                    draw_rectangle(nx, y + 11.0, 3.0, 5.0, PLANK_DARK);
                }
            }
        } else {
            // 세로 다리: 가로 판자, 양옆 밧줄. 그림자는 오른쪽 아래로.
            draw_rectangle(x + 13.0, y, 3.0, 16.0, UNDER);
            for k in 0..4 {
                let py = y + k as f32 * 4.0;
                draw_rectangle(x + 3.0, py, 10.0, 3.0, PLANK);
                draw_rectangle(x + 3.0, py, 10.0, 1.0, PLANK_HI);
                draw_rectangle(x + 3.0, py + 2.0, 10.0, 1.0, PLANK_DARK);
            }
            draw_rectangle(x + 2.0, y, 1.0, 16.0, ROPE);
            draw_rectangle(x + 13.0, y, 1.0, 16.0, ROPE_DARK);
            for (dy, ny) in [(-1, y), (1, y + 13.0)] {
                if solid(at(cx, cy + dy)) && at(cx, cy + dy) != wild::BRIDGE_MARK {
                    draw_rectangle(x, ny, 4.0, 3.0, PLANK_DARK);
                    draw_rectangle(x + 12.0, ny, 4.0, 3.0, PLANK_DARK);
                }
            }
        }
    }
}

/// 끊어져 떨어진 바구니(밑동): 옆으로 누운 엮은 바구니 + 끊긴 줄 똬리.
fn draw_fallen_basket(c: Vec2) {
    let (x, y) = (c.x - 9.0, c.y - 8.0);
    // 몸(옆으로 누운 통): 엮은 줄이 엇갈린다.
    draw_rectangle(x, y + 3.0, 16.0, 12.0, WEAVE_DARK);
    draw_rectangle(x + 1.0, y + 4.0, 14.0, 10.0, WEAVE);
    for k in 0..4 {
        let yy = y + 5.0 + k as f32 * 2.5;
        let off = if k % 2 == 0 { 0.0 } else { 2.0 };
        let mut xx = x + 2.0 + off;
        while xx < x + 14.0 {
            draw_rectangle(xx.round(), yy.round(), 2.0, 1.0, WEAVE_HI);
            xx += 4.0;
        }
    }
    // 아가리(오른쪽, 안이 어둡다).
    draw_rectangle(x + 14.0, y + 4.0, 3.0, 10.0, WEAVE_HI);
    draw_rectangle(x + 15.0, y + 6.0, 2.0, 6.0, DOOR);
    // 끊긴 줄 똬리(왼쪽 아래) + 끊어진 끝.
    for (dx, dy, wd) in [(-6.0, 12.0, 8.0), (-7.0, 14.0, 10.0), (-5.0, 16.0, 7.0)] {
        draw_rectangle(x + dx, y + dy, wd, 1.0, ROPE);
        draw_rectangle(x + dx, y + dy + 1.0, wd, 1.0, ROPE_DARK);
    }
    draw_rectangle(x - 8.0, y + 10.0, 1.0, 3.0, ROPE);
    draw_rectangle(x - 9.0, y + 9.0, 1.0, 1.0, ROPE_DARK);
}

/// 내려앉는 잎 더미(가지 층에서 떨어지면 여기, `Layer::fall`) — 둥근 더미, 바람에 끝 잎이 살랑.
fn draw_leaf_pile(c: Vec2, time: f32) {
    let (x, y) = (c.x, c.y + 2.0);
    // 몸보다 넓게(서 있는 이 발밑으로도 더미가 보이게).
    for (dx, dy, wd, col) in [
        (-17.0, 3.0, 34.0, LEAF_DARK),
        (-15.0, 1.0, 30.0, LEAF),
        (-11.0, -1.0, 22.0, LEAF),
        (-6.0, -3.0, 12.0, LEAF_DARK),
    ] {
        draw_rectangle(x + dx, y + dy, wd, 3.0, col);
    }
    for k in 0..6 {
        let lx = x - 15.0 + (h01(k, 1, 31) * 30.0).floor();
        let ly = y - 2.0 + (h01(k, 2, 31) * 5.0).floor();
        let col = if k % 3 == 0 { LEAF_GOLD } else { LEAF_DARK };
        draw_rectangle(lx, ly, 2.0, 1.0, col);
    }
    let sway = ((time * 1.7).sin() * 1.2).round();
    draw_rectangle(x + 8.0 + sway, y - 4.0, 2.0, 1.0, LEAF_GOLD);
}

/// 층 사이 전환(`Transition::Climb`)의 단면 — 검정 대신 화면을 덮는다. `dir` 위로 1·아래로 -1·떨어지기 -2.
/// `cover`는 덮는 정도(0..1, 처음·끝은 월드와 섞인다), `clock`은 전환이 시작된 뒤의 초.
pub(super) fn draw_climb(art: Option<&Art>, w: &World, dir: i8, clock: f32, cover: f32) {
    if cover <= 0.0 {
        return;
    }
    let a = cover;
    let tint = |c: Color| Color::new(c.r, c.g, c.b, a);
    let (vw, vh) = (rw(), rh());
    let mid = (vw / 2.0).round();
    let cy = (vh / 2.0).round();
    if dir == -2 {
        // 떨어지기: 아득한 숲 속으로 — 잎 덩어리와 가지가 빠르게 위로 지나간다.
        draw_rectangle(0.0, 0.0, vw, vh, tint(Color::new(0.10, 0.20, 0.17, 1.0)));
        let speed = 420.0;
        for i in 0..26u32 {
            let lx = (super::props::hash01(i, 41) * (vw + 40.0) - 20.0).floor();
            let span = vh + 60.0;
            let ly = (super::props::hash01(i, 42) * span
                - clock * speed * (0.6 + super::props::hash01(i, 43)))
            .rem_euclid(span)
                - 30.0;
            let big = 6.0 + (super::props::hash01(i, 44) * 14.0).floor();
            let col = match i % 3 {
                0 => LEAF_DARK,
                1 => LEAF,
                _ => Color::new(0.18, 0.34, 0.24, 1.0),
            };
            draw_rectangle(lx, ly.round(), big, (big * 0.6).round(), tint(col));
        }
        // 지나가는 가지 둘.
        for i in 0..2u32 {
            let span = vh + 80.0;
            let by = ((super::props::hash01(i, 45) * span - clock * speed).rem_euclid(span) - 40.0)
                .round();
            let left = i == 0;
            let bx = if left { 0.0 } else { mid + 30.0 };
            draw_rectangle(bx, by, mid - 30.0, 6.0, tint(BARK));
            draw_rectangle(bx, by, mid - 30.0, 1.0, tint(BARK_HI));
            draw_rectangle(bx, by + 5.0, mid - 30.0, 1.0, tint(BARK_CRACK));
        }
    } else {
        // 줄기 속 옛 속길: 어두운 나무 속, 가운데 밝은 굴 — 홈 계단이 흘러간다(오르면 아래로, 내리면 위로).
        draw_rectangle(0.0, 0.0, vw, vh, tint(Color::new(0.16, 0.10, 0.08, 1.0)));
        let half = 30.0;
        let speed = 70.0 * f32::from(dir);
        let scroll = clock * speed;
        let mut y = -4.0;
        while y < vh + 4.0 {
            let row = ((y - scroll) / 4.0).floor() as i32;
            let jag = |s: u32| (h01(row, 0, s) * 3.0).floor() - 1.0;
            let (l, r) = (mid - half + jag(51), mid + half + jag(52));
            let yy = (y - (scroll.rem_euclid(4.0))).round();
            draw_rectangle(l - 2.0, yy, r - l + 4.0, 4.0, tint(BARK_SHADE));
            draw_rectangle(l, yy, r - l, 4.0, tint(BARK));
            y += 4.0;
        }
        // 세로 결(굴 벽 안쪽).
        for k in 0..9 {
            let gx = mid - half + 4.0 + k as f32 * 7.0;
            draw_rectangle(gx, 0.0, 1.0, vh, tint(BARK_RIDGE));
        }
        // 디딤 홈: 22px마다 밝은 턱 + 그 밑 그늘.
        let step = 22.0;
        let mut k = -1.0;
        while k * step < vh + step {
            let sy = (k * step + scroll.rem_euclid(step)).round();
            draw_rectangle(mid - half + 6.0, sy, half * 2.0 - 12.0, 1.0, tint(BARK_HI));
            draw_rectangle(
                mid - half + 6.0,
                sy + 1.0,
                half * 2.0 - 12.0,
                2.0,
                tint(BARK_CRACK),
            );
            k += 1.0;
        }
        // 위에서 드는 빛(오르는 쪽이 밝다): 위끝 몇 줄을 밝은 껍질색으로.
        let lit = if dir > 0 { 0.0 } else { vh - 10.0 };
        for j in 0..5 {
            let yy = if dir > 0 {
                lit + j as f32 * 2.0
            } else {
                lit + (4 - j) as f32 * 2.0
            };
            let c = if j < 2 { BARK_HI } else { BARK_RIDGE };
            draw_rectangle(mid - half, yy, half * 2.0, 2.0, tint(c));
        }
        // 떠도는 나무 먼지.
        for i in 0..10u32 {
            let ph = (clock * 0.9 + super::props::hash01(i, 53)).fract();
            let px = mid - half + 3.0 + (super::props::hash01(i, 54) * (half * 2.0 - 6.0)).floor();
            let py = if dir > 0 { ph * vh } else { vh - ph * vh };
            draw_rectangle(px, py.round(), 1.0, 1.0, tint(DOOR_RIM));
        }
    }
    // 걷는 이: 화면 한가운데(오를 땐 살짝 들썩, 떨어질 땐 흔들리며). 덮개가 옅은 처음·끝엔 그리지 않는다 —
    // 월드의 몸과 둘이 보인다.
    let Some(art) = art.filter(|_| a > 0.75) else {
        return;
    };
    let bob = if dir == -2 {
        ((clock * 9.0).sin() * 3.0).round()
    } else {
        ((clock * 10.0).sin().abs() * -2.0).round()
    };
    let foot = vec2(mid, cy + 10.0 + bob);
    let pos = w.player.pos;
    let gl = unsafe { get_internal_gl() };
    gl.quad_gl.push_model_matrix(Mat4::from_translation(vec3(
        foot.x - pos.x,
        foot.y - pos.y,
        0.0,
    )));
    super::actors::draw_nail(art, &w.player, 1.0, w.time + clock);
    gl.quad_gl.pop_model_matrix();
}

/// 바구니지기 하미(C-1, 0384)의 대역 몸: 나노바나나 그림이 오기 전까지 코드로 그린 앉은 하늘다람쥐(발밑 `at`).
/// 잿빛 등·크림 배·까만 큰 눈·몸 양옆의 비막 자락·등 뒤로 납작한 꼬리. 색은 모두 불투명(섞기 없음).
pub(super) fn draw_hami_at(at: Vec2, left: bool, time: f32) {
    const FUR: Color = Color::new(0.56, 0.54, 0.50, 1.0);
    const FUR_DARK: Color = Color::new(0.40, 0.38, 0.35, 1.0);
    const BELLY: Color = Color::new(0.90, 0.85, 0.74, 1.0);
    const INK: Color = Color::new(0.14, 0.12, 0.12, 1.0);
    const SHINE: Color = Color::new(0.96, 0.96, 0.92, 1.0);
    const NOSE: Color = Color::new(0.74, 0.50, 0.50, 1.0);
    // 숨: 한 점만 위아래로(작은 그림은 반 점을 섞지 않는다).
    let bob = if (time * 1.6).sin() > 0.4 { 1.0 } else { 0.0 };
    let base = vec2(at.x.round(), at.y.round());
    let r = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        // x는 바라보는 쪽 기준(오른쪽이 +), 너비만큼 뒤집어 그린다.
        let x0 = if left { -x - w } else { x };
        draw_rectangle(base.x + x0, base.y + y, w, h, c);
    };
    // 그림자는 공용 그림자 패스가 그린다. 꼬리(등 뒤, 몸보다 먼저): 넓고 납작하게 위로 말린다.
    r(-8.0, -13.0 - bob, 4.0, 10.0, FUR_DARK);
    r(-7.0, -14.0 - bob, 3.0, 11.0, FUR);
    r(-9.0, -11.0 - bob, 1.0, 6.0, FUR_DARK);
    // 몸통과 비막 자락(양옆으로 늘어진 얇은 막).
    r(-5.0, -9.0 - bob, 10.0, 8.0, FUR);
    r(-6.0, -7.0 - bob, 1.0, 5.0, FUR_DARK);
    r(5.0, -7.0 - bob, 1.0, 5.0, FUR_DARK);
    r(-2.0, -8.0 - bob, 5.0, 6.0, BELLY);
    // 발.
    r(-4.0, -1.0, 3.0, 1.0, FUR_DARK);
    r(1.0, -1.0, 3.0, 1.0, FUR_DARK);
    // 머리: 몸보다 조금 앞으로, 둥글게.
    r(-3.0, -15.0 - bob, 8.0, 6.0, FUR);
    r(-2.0, -16.0 - bob, 6.0, 1.0, FUR);
    r(-2.0, -18.0 - bob, 2.0, 2.0, FUR_DARK);
    r(3.0, -18.0 - bob, 2.0, 2.0, FUR_DARK);
    r(0.0, -11.0 - bob, 5.0, 2.0, BELLY);
    // 큰 눈(밤에 다니는 다람쥐): 까만 점 둘 + 반짝 하나, 깜빡임.
    let blink = (time * 0.7).fract() > 0.96;
    if blink {
        r(0.0, -13.0 - bob, 2.0, 1.0, INK);
        r(3.0, -13.0 - bob, 2.0, 1.0, INK);
    } else {
        r(0.0, -14.0 - bob, 2.0, 2.0, INK);
        r(3.0, -14.0 - bob, 2.0, 2.0, INK);
        r(3.0, -14.0 - bob, 1.0, 1.0, SHINE);
    }
    r(5.0, -12.0 - bob, 1.0, 1.0, NOSE);
}
