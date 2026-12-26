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
const LEAF_RIM: Color = Color::new(0.14, 0.24, 0.13, 1.0);
const LEAF_RUST: Color = Color::new(0.64, 0.38, 0.18, 1.0);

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
    if r == wild::BOUGHS {
        if let Some(n) = wild::far_nest(rows) {
            draw_far_nest(n, w.time);
        }
        if let Some(c) = wild::cells_of(rows, TOP_WAY).first() {
            draw_top_ladder(*c, w.top_ladder_down());
        }
    }
    if r == wild::TOP {
        draw_top_nest(w);
        if let Some(q) = w.far_clearing_at() {
            draw_far_clearing(q, w.time);
        }
        if let Some(q) = w.top_basket_at() {
            draw_hanging_basket(q, w.time, true);
        }
    }
    // 하미의 배웅(0472): 새 바구니가 밑동에 내려와 기다린다.
    if let Some(q) = w.root_basket_at() {
        draw_hanging_basket(q, w.time, true);
    }
    if r == wild::LIFT {
        draw_lift(w);
    }
    if r == wild::TRUNK {
        draw_ring_room(w);
    }
    // 새 승강대(0411): 옛 틀에 새 바구니가 걸려 있다(`lift`를 시작한 뒤).
    if let Some(q) = w
        .lift_frame_at()
        .filter(|_| w.adv.lore.stage("lift") >= crate::ventures::Stage::Doing)
    {
        draw_hanging_basket(q + vec2(-1.0, 2.0), w.time, false);
    }
    // 다시 걷기(0465): 가지 층의 새 다리 칸도 같이.
    draw_bridges(rows, &w.new_path_cells());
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

/// 가지 층에 선 것(M6 C-3): 연결 자리 말뚝 셋(묶였으면 줄 감긴 그림)과 광장 동쪽의 옛 승강대 틀 — (칸, 발 자리).
pub(super) fn standing_things(w: &World) -> Vec<(u32, Vec2)> {
    use crate::art::{CANOPY_LIFT_FRAME, CANOPY_POST, CANOPY_POST_TIED};
    let mut v: Vec<(u32, Vec2)> = w
        .knot_posts()
        .into_iter()
        .map(|(q, tied)| {
            let frame = if tied { CANOPY_POST_TIED } else { CANOPY_POST };
            (frame, q + vec2(0.0, 7.0))
        })
        .collect();
    if let Some(q) = w.lift_frame_at() {
        v.push((CANOPY_LIFT_FRAME, q + vec2(0.0, 6.0)));
    }
    v
}

/// 선 것 하나(`standing_things`). 그림이 없으면 코드 그림 — 말뚝은 나무 기둥(묶였으면 줄 세 바퀴), 틀은 기둥 둘과 들보.
pub(super) fn draw_standing_thing(frame: u32, feet: Vec2) {
    if crate::art::draw_canopy_art(frame, feet, false) {
        return;
    }
    let (x, y) = (feet.x.round(), feet.y.round());
    if frame == crate::art::CANOPY_LIFT_FRAME {
        for dx in [-11.0, 9.0] {
            draw_rectangle(x + dx, y - 28.0, 3.0, 28.0, WEAVE_DARK);
            draw_rectangle(x + dx + 1.0, y - 27.0, 1.0, 26.0, WEAVE);
        }
        draw_rectangle(x - 13.0, y - 31.0, 26.0, 3.0, WEAVE_DARK);
        draw_rectangle(x - 12.0, y - 30.0, 24.0, 1.0, WEAVE_HI);
        return;
    }
    draw_rectangle(x - 2.0, y - 14.0, 4.0, 14.0, WEAVE_DARK);
    draw_rectangle(x - 1.0, y - 13.0, 2.0, 12.0, WEAVE);
    if frame == crate::art::CANOPY_POST_TIED {
        for k in 0..3 {
            draw_rectangle(x - 3.0, y - 11.0 + k as f32 * 3.0, 6.0, 1.0, WEAVE_HI);
        }
    }
}

/// 윗마을 아이의 그림(0454): 두 다리로 선 나무껍질 판에 숯과 열매 물감으로 그린 것 — 깃 · 이빨 · 지도. 받은 그림이 오기 전의
/// 코드 대역(불투명 점만, 빛은 왼쪽 위).
pub(super) fn draw_kid_picture(g: crate::errands::KidGift, feet: Vec2) {
    use crate::errands::KidGift;
    const CHAR: Color = Color::new(0.16, 0.12, 0.10, 1.0);
    const SLAB: Color = Color::new(0.86, 0.76, 0.58, 1.0);
    const VANE: Color = Color::new(0.97, 0.96, 0.92, 1.0);
    const EDGE: Color = Color::new(0.56, 0.56, 0.60, 1.0);
    const TOOTH: Color = Color::new(0.93, 0.60, 0.24, 1.0);
    const WATER: Color = Color::new(0.38, 0.58, 0.84, 1.0);
    const MARK: Color = Color::new(0.82, 0.26, 0.22, 1.0);
    let (x, y) = (feet.x.round(), feet.y.round());
    let px = |dx: f32, dy: f32, c: Color| draw_rectangle(x + dx, y + dy, 1.0, 1.0, c);
    // 다리 둘(앞으로 살짝 벌어진다).
    draw_rectangle(x - 6.0, y - 7.0, 2.0, 7.0, WEAVE_DARK);
    draw_rectangle(x + 4.0, y - 7.0, 2.0, 7.0, WEAVE_DARK);
    draw_rectangle(x - 5.0, y - 7.0, 1.0, 6.0, WEAVE);
    // 판: 테두리 · 껍질 바탕 · 위 볕.
    draw_rectangle(x - 8.0, y - 19.0, 16.0, 13.0, PLANK_DARK);
    draw_rectangle(x - 7.0, y - 18.0, 14.0, 11.0, SLAB);
    draw_rectangle(x - 7.0, y - 18.0, 14.0, 1.0, PLANK_HI);
    // 꼭대기의 못 하나(걸어 둔 것).
    px(0.0, -20.0, CHAR);
    match g {
        KidGift::Feather => {
            // 비스듬한 깃대 양쪽으로 흰 깃(바깥은 잿빛 테), 끝은 황새 깃처럼 검다.
            for i in 1..8 {
                let (dx, dy) = (-4.0 + i as f32, -8.0 - i as f32);
                let (vane, edge) = if i >= 6 { (CHAR, CHAR) } else { (VANE, EDGE) };
                for (ax, ay) in [(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0)] {
                    px(dx + ax, dy + ay, vane);
                }
                if (2..7).contains(&i) {
                    px(dx - 1.0, dy - 1.0, edge);
                    px(dx + 1.0, dy + 1.0, edge);
                }
            }
            for i in 0..8 {
                px(
                    -4.0 + i as f32,
                    -8.0 - i as f32,
                    if i >= 6 { VANE } else { CHAR },
                );
            }
        }
        KidGift::Tooth => {
            // 주황 앞니 두 개(숯 테두리, 가운데 틈).
            draw_rectangle(x - 4.0, y - 16.0, 8.0, 8.0, CHAR);
            draw_rectangle(x - 3.0, y - 15.0, 6.0, 6.0, TOOTH);
            draw_rectangle(x, y - 15.0, 1.0, 6.0, CHAR);
            px(-3.0, -15.0, VANE);
        }
        KidGift::Map => {
            // 풀밭 · 물 · 점선 길 · 붉은 X(큰 나무 자리).
            draw_rectangle(x - 6.0, y - 17.0, 5.0, 4.0, LEAF);
            draw_rectangle(x - 5.0, y - 13.0, 3.0, 2.0, LEAF_DARK);
            draw_rectangle(x + 1.0, y - 12.0, 5.0, 4.0, WATER);
            for i in 0..4 {
                px(-3.0 + i as f32 * 2.0, -10.0 - (i % 2) as f32, CHAR);
            }
            for d in 0..3 {
                px(3.0 + d as f32, -17.0 + d as f32, MARK);
                px(5.0 - d as f32, -17.0 + d as f32, MARK);
            }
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

/// 꼭대기의 까치 둥지(가지 층에서 올려다본 것, C-2 0406): 큰 줄기 높이 걸린 삐죽삐죽한 덩어리 — 가지 엮음 세 단(큰 덩어리
/// 하나 + 위로 삐친 가지), 철사 두 가닥, 그리고 가끔 햇빛에 번쩍하는 쇠고리 하나. 꼭대기 지도(까치 내외)가 올 때까지의 그림.
fn draw_far_nest(c: Vec2, time: f32) {
    // 그림(`canopy.png` 둥지, 4-1): 테두리 가운데 `c` → 몸 밑 = c.y + 12. 줄기에 드리운 그늘 위에, 쇠고리(오른쪽 위)가 가끔 번쩍.
    if crate::art::has_canopy_art() {
        let (cx, cy) = (c.x.round(), c.y.round());
        for k in 0..6 {
            let half = (22.0 * (1.0 - (k as f32 / 6.0).powi(2)).sqrt()).round();
            draw_rectangle(
                cx - half + 2.0,
                cy + 9.0 + k as f32,
                half * 2.0,
                1.0,
                Color::new(0.0, 0.0, 0.0, 0.35),
            );
        }
        crate::art::draw_canopy_art(crate::art::CANOPY_NEST, c + vec2(0.0, 12.0), false);
        nest_glint(vec2(cx + 15.0, cy - 8.0), time);
        return;
    }
    // 마른 잔가지는 껍질보다 밝은 짚빛 — 어두운 줄기 위에서 덩어리로 읽힌다.
    const TWIG: Color = Color::new(0.62, 0.50, 0.33, 1.0);
    const TWIG_HI: Color = Color::new(0.82, 0.70, 0.47, 1.0);
    const TWIG_DARK: Color = Color::new(0.42, 0.31, 0.20, 1.0);
    const HOLLOW: Color = Color::new(0.27, 0.19, 0.13, 1.0);
    const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.35);
    const WIRE: Color = Color::new(0.62, 0.64, 0.66, 1.0);
    const RING: Color = Color::new(0.80, 0.78, 0.70, 1.0);
    let (cx, cy) = (c.x.round(), c.y.round());
    // 3/4로 본 그릇: 위는 테두리 타원(안이 어두운 우묵), 밑은 아래로 좁아지는 몸.
    const RX: f32 = 26.0;
    const RY: f32 = 8.0;
    let half_at = |dy: f32| -> f32 { (RX * (1.0 - (dy / RY).powi(2)).max(0.0).sqrt()).round() };
    // 줄기에 드리운 그늘(몸 밑으로 조금 내려서).
    for k in 0..6 {
        let half = (RX * (1.0 - (k as f32 / 6.0).powi(2)).sqrt()).round() - 2.0;
        draw_rectangle(
            cx - half + 2.0,
            cy + 10.0 + k as f32,
            half * 2.0,
            1.0,
            SHADOW,
        );
    }
    // 몸(테두리 가운데 줄부터 아래로 11줄, 밑이 둥글게 좁아진다).
    for k in 0..12 {
        let half = (RX * (1.0 - (k as f32 / 12.0).powi(2)).sqrt()).round();
        let col = if k >= 8 { TWIG_DARK } else { TWIG };
        draw_rectangle(cx - half, cy + k as f32, half * 2.0, 1.0, col);
    }
    // 테두리 타원(위 반쪽).
    for dy in -(RY as i32)..=0 {
        let half = half_at(dy as f32);
        draw_rectangle(cx - half, cy + dy as f32, half * 2.0, 1.0, TWIG);
    }
    // 우묵한 안(테두리 안쪽 타원 — 두꺼운 테를 남긴다: 옆 8px·위아래 4px).
    for dy in -(RY as i32 - 4)..=(RY as i32 - 4) {
        let half = half_at_inv(dy as f32, RY - 4.0, RX - 8.0);
        if half > 0.0 {
            draw_rectangle(cx - half, cy + dy as f32 - 2.0, half * 2.0, 1.0, HOLLOW);
        }
    }
    // 테두리 볕(왼쪽 위 빛)과 앞 자락의 엮은 결.
    for dx in -20..6 {
        let dy = -half_at_inv(dx as f32, RX, RY);
        draw_rectangle(cx + dx as f32, cy + dy, 1.0, 1.0, TWIG_HI);
    }
    for k in 0..10 {
        let x = cx - 22.0 + k as f32 * 5.0;
        let y = cy + 2.0 + (h01(k, 1, 11) * 4.0).floor();
        for d in 0..4 {
            let col = if d == 0 { TWIG_HI } else { TWIG_DARK };
            draw_rectangle(x + d as f32 * 2.0, y + (d / 2) as f32, 2.0, 1.0, col);
        }
    }
    // 사방으로 삐죽삐죽 나온 가지 — 둘레의 열여섯 자리에서 바깥으로.
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU + h01(k, 3, 7) * 0.3;
        let (sx, sy) = (a.cos(), a.sin());
        // 둘레(위는 테두리 타원, 아래는 몸의 둥근 밑).
        let (ox, oy) = if sy < 0.0 {
            (sx * RX, sy * RY)
        } else {
            (sx * RX, sy * 11.0)
        };
        let len = 4.0 + (h01(k, 5, 13) * 6.0).floor();
        for d in 0..len as i32 {
            let px = (cx + ox + sx * d as f32).round();
            let py = (cy + oy + sy * d as f32 * 0.7).round();
            let col = if d + 1 == len as i32 { TWIG_HI } else { TWIG };
            draw_rectangle(px, py, 1.0, 1.0, col);
        }
    }
    // 철사 두 가닥(엮음 사이로 비치는 잿빛).
    draw_rectangle(cx - 17.0, cy + 3.0, 8.0, 1.0, WIRE);
    draw_rectangle(cx + 5.0, cy + 6.0, 7.0, 1.0, WIRE);
    // 쇠고리: 둥지 앞 자락에 반쯤 박힌 둥근 고리(가운데 빈 3×3).
    let (rx, ry) = (cx + 11.0, cy + 1.0);
    draw_rectangle(rx + 1.0, ry, 3.0, 1.0, RING);
    draw_rectangle(rx + 1.0, ry + 4.0, 3.0, 1.0, RING);
    draw_rectangle(rx, ry + 1.0, 1.0, 3.0, RING);
    draw_rectangle(rx + 4.0, ry + 1.0, 1.0, 3.0, RING);
    nest_glint(vec2(rx + 2.0, ry + 2.0), time);
}

/// 가지 층에서 꼭대기로 가는 길목 글자(`wild::REGIONS[BOUGHS].ways`의 `^`).
const TOP_WAY: char = '^';

/// 줄사다리의 단 수: 내려와 있을 때(길목 칸 발치까지) · 걷어 올렸을 때(끝의 뭉치가 머리 위에).
const LADDER_STEPS_DOWN: usize = 12;
const LADDER_STEPS_ROLLED: usize = 5;

/// 꼭대기로 오르는 줄사다리(0409): 길목 칸 `c` 위로 하늘을 향해 밧줄 두 가닥과 가로대. 내려와 있으면 길목 칸 발치까지 닿고,
/// 아직이면(`knots` 전) 위로 걷어 올려 끝이 머리 위에 뭉치로 매달려 있다. 받은 그림의 조각(`art::CANOPY_LADDER_*`, 0490)을
/// 위에서 아래로 쌓는다 — 위 끝 · 한 단 × n · 매듭(내린 것)이나 뭉치(걷은 것). 두 모습의 위 끝은 같은 자리. 그림이 없을 때만
/// 아래의 코드 그림.
fn draw_top_ladder(c: Vec2, down: bool) {
    use crate::art::{
        draw_canopy_ladder, CANOPY_LADDER_CAP, CANOPY_LADDER_KNOTS, CANOPY_LADDER_ROLL,
        CANOPY_LADDER_SIZE, CANOPY_LADDER_STEP,
    };
    let (cx, cy) = (c.x.round(), c.y.round());
    // 위 끝: 내린 사다리의 매듭 끝이 길목 칸 발치(cy + 6)에 닿는 높이.
    let h = |frame: u32| CANOPY_LADDER_SIZE[(frame - CANOPY_LADDER_CAP) as usize].1;
    let full = h(CANOPY_LADDER_CAP)
        + h(CANOPY_LADDER_STEP) * LADDER_STEPS_DOWN as f32
        + h(CANOPY_LADDER_KNOTS);
    let mut y = cy + 6.0 - full;
    if let Some(cap) = draw_canopy_ladder(CANOPY_LADDER_CAP, vec2(cx, y)) {
        y += cap;
        let (steps, end) = if down {
            (LADDER_STEPS_DOWN, CANOPY_LADDER_KNOTS)
        } else {
            (LADDER_STEPS_ROLLED, CANOPY_LADDER_ROLL)
        };
        for _ in 0..steps {
            y += draw_canopy_ladder(CANOPY_LADDER_STEP, vec2(cx, y)).unwrap_or(0.0);
        }
        // 밑의 그림자: 내려와 있으면 발 디딜 자리에 한 줄(매듭 뒤로), 걷어 올렸으면 뭉치 밑 바닥에 옅게 — 떠 있는 것으로 읽힌다.
        if down {
            draw_rectangle(cx - 6.0, cy + 6.0, 13.0, 1.0, UNDER);
        } else {
            let soft = Color::new(0.0, 0.0, 0.0, 0.18);
            draw_rectangle(cx - 5.0, cy + 4.0, 11.0, 3.0, soft);
            draw_rectangle(cx - 7.0, cy + 5.0, 15.0, 1.0, soft);
        }
        draw_canopy_ladder(end, vec2(cx, y));
        return;
    }
    let top = cy - 72.0;
    let bottom = if down { cy + 6.0 } else { cy - 34.0 };
    // 밑의 그림자(내려와 있을 때만 — 발 디딜 자리).
    if down {
        draw_rectangle(cx - 5.0, cy + 6.0, 11.0, 1.0, UNDER);
    }
    for x in [cx - 4.0, cx + 4.0] {
        draw_rectangle(x, top, 1.0, bottom - top, ROPE_DARK);
        draw_rectangle(x + 1.0, top, 1.0, bottom - top, ROPE);
    }
    let mut y = bottom - 2.0;
    while y > top {
        draw_rectangle(cx - 3.0, y, 7.0, 1.0, PLANK);
        draw_rectangle(cx - 3.0, y + 1.0, 7.0, 1.0, PLANK_DARK);
        y -= 6.0;
    }
    if !down {
        // 걷어 올린 똬리: 끝에 감긴 밧줄 뭉치.
        draw_ellipse(cx + 0.5, bottom + 1.0, 6.0, 3.0, 0.0, ROPE_DARK);
        draw_ellipse(cx + 0.5, bottom, 5.0, 2.0, 0.0, ROPE);
    }
}

/// 꼭대기의 까치 둥지(0409): 둥지 벽 3×2칸(`&`이 윗줄 가운데)을 받은 둥지 그림(4-1, 45×32)이 덮는다 — 가지 층에서 올려다본
/// 먼 둥지와 같은 그림·같은 코드 대역(`draw_far_nest`). 꼭대기만의 큰 둥지 그림은 결정 0409에 프롬프트.
fn draw_top_nest(w: &World) {
    let Some(k) = w.keeper.as_ref() else { return };
    // 테두리 가운데 = 둥지 벽 밑(`&` 아래 한 칸 반)에서 12px 위 — 그림의 발이 벽 밑에 닿는다.
    let c = k.nest + vec2(0.0, 16.0 * 1.5 - 12.0);
    draw_far_nest(c, w.time);
}

/// 둥지의 쇠고리가 가끔 번쩍(4초에 한 번, 짧게): `at`(고리 가운데)에 흰 십자.
fn nest_glint(at: Vec2, time: f32) {
    let t = (time / 4.0).fract();
    if t < 0.08 {
        let a = 1.0 - t / 0.08;
        let w = Color::new(1.0, 1.0, 0.94, a);
        draw_rectangle(at.x, at.y - 5.0, 1.0, 11.0, w);
        draw_rectangle(at.x - 5.0, at.y, 11.0, 1.0, w);
    }
}

/// 타원(반지름 `rx`·`ry`)의 위쪽 가장자리가 가로 `dx`에서 가운데 줄보다 몇 px 위인지.
fn half_at_inv(dx: f32, rx: f32, ry: f32) -> f32 {
    (ry * (1.0 - (dx / rx).powi(2)).max(0.0).sqrt()).round()
}

/// 밧줄 다리(지도 글자 `-`): 허공 위 한 칸 너비 — 가로 다리는 세로 판자, 세로 다리는 가로 판자. 양옆 밧줄, 밑의 허공엔 그림자.
fn draw_bridges(rows: &[&str], extra: &[Vec2]) {
    if crate::art::has_canopy_art() {
        draw_bridge_runs(rows, extra);
        return;
    }
    let cell = |c: &Vec2| ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32);
    let added: Vec<(i32, i32)> = extra.iter().map(cell).collect();
    let at = |x: i32, y: i32| -> char {
        if x < 0 || y < 0 {
            return ' ';
        }
        if added.contains(&(x, y)) {
            return wild::BRIDGE_MARK;
        }
        rows.get(y as usize)
            .and_then(|r| r.chars().nth(x as usize))
            .unwrap_or(' ')
    };
    let solid = |c: char| c != wild::AIR_MARK;
    let mut all = wild::cells_of(rows, wild::BRIDGE_MARK);
    all.extend_from_slice(extra);
    for c in all {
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

/// 밧줄 다리 그림(`canopy.png` 조각, 4-2): 가로·세로로 이어진 `-` 칸 한 줄을 다리 한 장으로 — 끝 조각 둘(매듭이 양쪽 바닥에
/// 걸친다) 사이에 가운데 조각(판자 하나 + 틈)을 되풀이하고 마지막 것은 길이에 맞게 자른다. 판자 사이로 허공이 비친다.
fn draw_bridge_runs(rows: &[&str], extra: &[Vec2]) {
    use crate::art::{CANOPY_BRIDGE_H, CANOPY_BRIDGE_V, CANOPY_PIECE};
    let cells: std::collections::HashSet<(i32, i32)> = wild::cells_of(rows, wild::BRIDGE_MARK)
        .iter()
        .chain(extra)
        .map(|c| ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32))
        .collect();
    let has = |x: i32, y: i32| cells.contains(&(x, y));
    // 매듭이 바닥에 걸치는 만큼(양 끝에서 칸 밖으로).
    const OVER: f32 = 6.0;
    let mut runs: Vec<(i32, i32, i32, bool)> = Vec::new();
    for &(x, y) in &cells {
        let across = has(x - 1, y) || has(x + 1, y) || !(has(x, y - 1) || has(x, y + 1));
        if across && !has(x - 1, y) {
            let mut n = 1;
            while has(x + n, y) {
                n += 1;
            }
            runs.push((x, y, n, false));
        } else if !across && !has(x, y - 1) {
            let mut n = 1;
            while has(x, y + n) {
                n += 1;
            }
            runs.push((x, y, n, true));
        }
    }
    for (x, y, n, vertical) in runs {
        type Pick = fn((f32, f32)) -> f32;
        let (frames, along, side): ([u32; 3], Pick, Pick) = if vertical {
            (CANOPY_BRIDGE_V, |p: (f32, f32)| p.1, |p: (f32, f32)| p.0)
        } else {
            (CANOPY_BRIDGE_H, |p: (f32, f32)| p.0, |p: (f32, f32)| p.1)
        };
        let size = |i: usize| CANOPY_PIECE[(frames[i] - CANOPY_BRIDGE_H[0]) as usize];
        let (e1, mid, e2) = (along(size(0)), along(size(1)), along(size(2)));
        let thick = side(size(0));
        let want = n as f32 * 16.0 + OVER * 2.0;
        let middle = (want - e1 - e2).max(0.0);
        let start = (if vertical { y } else { x }) as f32 * 16.0 - OVER;
        // 가로지르는 쪽: 칸 가운데에 다리 가운데.
        let cross = (if vertical { x } else { y }) as f32 * 16.0 + 8.0 - (thick / 2.0).floor();
        let put = |a: f32| {
            if vertical {
                vec2(cross, a)
            } else {
                vec2(a, cross)
            }
        };
        crate::art::draw_canopy_piece(frames[0], put(start), None);
        let mut a = start + e1;
        let end = start + e1 + middle;
        while a < end {
            crate::art::draw_canopy_piece(frames[1], put(a), Some((end - a).min(mid)));
            a += mid;
        }
        crate::art::draw_canopy_piece(frames[2], put(end), None);
    }
}

/// 새 승강 바구니(0411): 엮은 둥근 통 + 두 줄(하나가 가면 하나가 잡는다). `swing`이면 바람에 살짝 흔들린다(꼭대기의 매달린
/// 바구니 — 줄은 화면 위끝까지). 가지 층의 틀 안에서는 줄이 들보까지만.
fn draw_hanging_basket(c: Vec2, time: f32, swing: bool) {
    let sway = if swing {
        ((time * 1.3).sin() * 1.2).round()
    } else {
        0.0
    };
    let (x, y) = ((c.x + sway).round(), c.y.round());
    let top = if swing { y - 120.0 } else { y - 24.0 };
    for dx in [-7.0, -5.0, 5.0, 7.0] {
        draw_rectangle(x + dx, top, 1.0, y - 7.0 - top, ROPE);
    }
    draw_rectangle(x - 9.0, y - 8.0, 18.0, 11.0, WEAVE_DARK);
    draw_rectangle(x - 8.0, y - 7.0, 16.0, 9.0, WEAVE);
    for k in 0..3 {
        let yy = y - 6.0 + k as f32 * 3.0;
        let off = if k % 2 == 0 { 0.0 } else { 2.0 };
        let mut xx = x - 7.0 + off;
        while xx < x + 7.0 {
            draw_rectangle(xx, yy, 2.0, 1.0, WEAVE_HI);
            xx += 4.0;
        }
    }
    draw_rectangle(x - 10.0, y - 9.0, 20.0, 2.0, WEAVE_HI);
    draw_rectangle(x - 10.0, y - 7.0, 20.0, 1.0, WEAVE_DARK);
}

/// 꼭대기에서 내려다본 숲 한가운데의 둥근 터(C-7, 0411 — 그림 `Illust`이 오기 전의 자리): 아득한 숲 위의 빛깔이 다른 둥근
/// 자리 + 둘레의 옅은 돌 고리. 허공 그림(굽기)의 짙은 숲 위에 불투명색으로.
fn draw_far_clearing(c: Vec2, time: f32) {
    const FIELD: Color = Color::new(0.62, 0.66, 0.44, 1.0);
    const FIELD_DARK: Color = Color::new(0.48, 0.54, 0.36, 1.0);
    const STONE: Color = Color::new(0.80, 0.80, 0.72, 1.0);
    let (x, y) = (c.x.round(), c.y.round());
    draw_ellipse(x, y, 15.0, 8.0, 0.0, FIELD_DARK);
    draw_ellipse(x, y, 13.0, 6.5, 0.0, FIELD);
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        let p = vec2(x + a.cos() * 11.0, y + a.sin() * 5.5);
        draw_rectangle(p.x.round(), p.y.round(), 1.0, 1.0, STONE);
    }
    // 가운데의 작은 반짝(멀리서 무언가 빛을 받는다).
    if (time * 0.8).sin() > 0.6 {
        draw_rectangle(x, y - 1.0, 1.0, 1.0, STONE);
    }
}

/// 오르는 바구니(T4, 0411): 바구니는 그 자리에 있고 둘레가 아래로 흐른다 — 서쪽의 큰 줄기(결이 흘러내린다), 바구니 옆을 지나는
/// 곁가지(바닥 칸은 덮지 않는다), 흩날리는 잎, 바구니 네 귀퉁이에서 위로 가는 두 겹 줄, 엮은 테두리. 시계는 싸우는 동안만 간다
/// (`Lift::clock` — 꼭대기에 닿으면 멎는다).
fn draw_lift(w: &World) {
    let Some(l) = w.lift.as_ref() else { return };
    let rise = l.clock * crate::tuning::LIFT_RISE;
    let (lo, hi) = l.deck;
    let height = wild::REGIONS[wild::LIFT].rows.len() as f32 * 16.0;
    let width = wild::REGIONS[wild::LIFT].rows[0].len() as f32 * 16.0;
    // 큰 줄기(서쪽 띠): 볕 쪽·그늘 쪽, 흘러내리는 결과 틈.
    let (tx, tw) = (6.0, 44.0);
    draw_rectangle(tx, -8.0, tw, height + 16.0, BARK);
    draw_rectangle(tx + tw - 8.0, -8.0, 8.0, height + 16.0, BARK_SHADE);
    draw_rectangle(tx + 3.0, -8.0, 3.0, height + 16.0, BARK_HI);
    let mut y = (rise % 24.0) - 24.0;
    let mut k = (rise / 24.0).floor() as i32;
    while y < height + 8.0 {
        let h = h01(k, 3, 11);
        let xx = tx + 8.0 + h * (tw - 18.0);
        draw_rectangle(xx.round(), y.round(), 2.0, 9.0, BARK_RIDGE);
        if h > 0.6 {
            draw_rectangle((xx + 5.0).round(), (y + 6.0).round(), 1.0, 7.0, BARK_CRACK);
        }
        if h < 0.25 {
            draw_rectangle((xx - 4.0).round(), (y + 2.0).round(), 4.0, 3.0, MOSS);
            draw_rectangle((xx - 3.0).round(), (y + 2.0).round(), 2.0, 1.0, MOSS_HI);
        }
        y += 24.0;
        k -= 1;
    }
    // 곁가지: 줄기에서 동쪽으로 뻗어 바구니 둘레를 지나간다(바구니 바닥 칸은 비켜 그린다).
    let gap = 96.0;
    let mut y = (rise % gap) - gap;
    let mut k = (rise / gap).floor() as i32;
    while y < height + gap {
        let yy = y.round();
        let reach = 30.0 + h01(k, 7, 5) * 60.0;
        let end = tx + tw + reach;
        let in_deck = yy + 4.0 > lo.y - 6.0 && yy < hi.y + 6.0;
        let stop = if in_deck { end.min(lo.x - 4.0) } else { end };
        if stop > tx + tw {
            draw_rectangle(tx + tw, yy, stop - tx - tw, 4.0, BARK_SHADE);
            draw_rectangle(tx + tw, yy, stop - tx - tw, 1.0, BARK_RIDGE);
            for j in 0..3 {
                let lx = (tx + tw + (stop - tx - tw) * (0.4 + j as f32 * 0.25)).round();
                draw_rectangle(
                    lx - 2.0,
                    yy - 3.0,
                    4.0,
                    3.0,
                    if j % 2 == 0 { LEAF } else { LEAF_DARK },
                );
            }
        }
        // 동쪽 가장자리에서 들어오는 이웃 나무의 가지 끝.
        let east = width - 18.0 - h01(k, 9, 2) * 40.0;
        let ey = yy + gap * 0.5;
        let east_in_deck = ey + 4.0 > lo.y - 6.0 && ey < hi.y + 6.0;
        let east = if east_in_deck {
            east.max(hi.x + 4.0)
        } else {
            east
        };
        draw_rectangle(east, ey, width - east, 3.0, BARK_SHADE);
        draw_rectangle(east - 3.0, ey - 3.0, 4.0, 3.0, LEAF_GOLD);
        y += gap;
        k -= 1;
    }
    // 흩날리는 잎: 바구니가 오르니 아래로 흘러 지나간다(바구니 위는 비킨다).
    for i in 0..14 {
        let h = h01(i, 1, 23);
        let x = 60.0 + h * (width - 70.0);
        let y = ((rise * (1.1 + h * 0.6) + i as f32 * 37.0) % (height + 20.0)) - 10.0;
        if x > lo.x - 2.0 && x < hi.x + 2.0 && y > lo.y - 2.0 && y < hi.y + 2.0 {
            continue;
        }
        let c = if i % 3 == 0 { LEAF_GOLD } else { LEAF };
        let wob = ((w.time * 2.0 + i as f32).sin() * 2.0).round();
        draw_rectangle((x + wob).round(), y.round(), 2.0, 1.0, c);
    }
    // 두 겹 줄: 네 귀퉁이에서 화면 위끝까지(하나가 가면 하나가 잡는다).
    for x in [lo.x + 3.0, lo.x + 6.0, hi.x - 7.0, hi.x - 4.0] {
        draw_rectangle(x, -8.0, 1.0, lo.y + 8.0, ROPE);
        draw_rectangle(x + 1.0, -8.0, 1.0, lo.y + 8.0, ROPE_DARK);
    }
    // 엮은 테두리(바닥 칸 둘레의 안쪽 2px): 위·아래·양옆.
    draw_rectangle(lo.x, lo.y, hi.x - lo.x, 2.0, WEAVE_HI);
    draw_rectangle(lo.x, hi.y - 3.0, hi.x - lo.x, 3.0, WEAVE_DARK);
    draw_rectangle(lo.x, lo.y, 2.0, hi.y - lo.y, WEAVE);
    draw_rectangle(hi.x - 2.0, lo.y, 2.0, hi.y - lo.y, WEAVE);
    let mut x = lo.x + 2.0;
    while x < hi.x - 2.0 {
        draw_rectangle(x, hi.y - 2.0, 2.0, 1.0, WEAVE);
        x += 4.0;
    }
}

/// 오르는 바구니의 도르래(지키기의 지킬 것, 0411): 수수 곁의 기둥과 바퀴, 감긴 줄 = 버팀(갉히면 한 바퀴씩 준다), 손잡이는
/// 감는 동안 돈다. 송충이가 갉는 동안(`shaken`) 떨린다.
pub(super) fn draw_lift_crank(w: &World, g: &wild::Guard) {
    let shake = if g.shaken < 0.4 {
        ((w.time * 40.0).sin() * 1.0).round()
    } else {
        0.0
    };
    let c = (g.at + vec2(13.0 + shake, 2.0)).round();
    draw_rectangle(c.x - 1.0, c.y - 12.0, 3.0, 14.0, WEAVE_DARK);
    draw_rectangle(c.x, c.y - 11.0, 1.0, 12.0, WEAVE);
    let hub = c + vec2(0.0, -10.0);
    draw_ellipse(hub.x, hub.y, 5.0, 5.0, 0.0, PLANK_DARK);
    draw_ellipse(hub.x, hub.y, 4.0, 4.0, 0.0, PLANK);
    for k in 0..g.sturdy as i32 {
        draw_rectangle(hub.x - 3.0, hub.y - 2.0 + k as f32 * 2.0, 6.0, 1.0, ROPE);
    }
    let a = w.lift.as_ref().map_or(0.0, |l| l.clock * 4.0);
    let tip = hub + vec2(a.cos(), a.sin()) * 6.0;
    draw_rectangle(tip.x.round() - 1.0, tip.y.round() - 1.0, 2.0, 2.0, PLANK_HI);
}

/// 끊어져 떨어진 바구니(밑동): 옆으로 누운 엮은 바구니 + 끊긴 줄 똬리.
fn draw_fallen_basket(c: Vec2) {
    // 그림(`canopy.png`, 4-1): 칸 아랫변에 발, 줄 똬리 쪽(오른쪽)이 칸 밖으로 조금 나온다.
    if crate::art::draw_canopy_art(crate::art::CANOPY_BASKET_FALLEN, c + vec2(2.0, 7.0), false) {
        return;
    }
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
    draw_tree_folk(&HAMI, at, left, time, 0.0, false);
}

/// 나무 위에 사는 이의 털빛(대역 그림, 0384·0406).
struct TreeFur {
    fur: Color,
    dark: Color,
    belly: Color,
}

const HAMI: TreeFur = TreeFur {
    fur: Color::new(0.56, 0.54, 0.50, 1.0),
    dark: Color::new(0.40, 0.38, 0.35, 1.0),
    belly: Color::new(0.90, 0.85, 0.74, 1.0),
};

/// 윗마을 사람의 털빛(`lore::Folk::Upper` 번호 — 고치자 · 끊자 · 새 길 · 아이). 그림이 올 때까지 다람쥐 무리의 대역 —
/// 쪽마다 한눈에 갈리게 붉은 밤색 · 잿빛 · 누런 갈색, 아이는 밝은 밤색.
const UPPER: [TreeFur; 4] = [
    TreeFur {
        fur: Color::new(0.66, 0.38, 0.22, 1.0),
        dark: Color::new(0.46, 0.24, 0.14, 1.0),
        belly: Color::new(0.94, 0.84, 0.68, 1.0),
    },
    TreeFur {
        fur: Color::new(0.42, 0.42, 0.46, 1.0),
        dark: Color::new(0.27, 0.27, 0.31, 1.0),
        belly: Color::new(0.82, 0.80, 0.78, 1.0),
    },
    TreeFur {
        fur: Color::new(0.70, 0.56, 0.32, 1.0),
        dark: Color::new(0.50, 0.38, 0.20, 1.0),
        belly: Color::new(0.95, 0.88, 0.70, 1.0),
    },
    TreeFur {
        fur: Color::new(0.80, 0.54, 0.34, 1.0),
        dark: Color::new(0.58, 0.36, 0.22, 1.0),
        belly: Color::new(0.97, 0.90, 0.76, 1.0),
    },
];

/// 윗마을 사람의 털빛(이름표·말풍선 테두리 — 대역 그림과 같은 색).
/// 수달 아이(0448 — 물가 숲의 고르는 일): 윗마을 아이와 같은 대역 몸에 수달 털빛(미루의 밤색보다 한 단 밝게).
const OTTER_KID: TreeFur = TreeFur {
    fur: Color::new(0.66, 0.46, 0.30, 1.0),
    dark: Color::new(0.44, 0.29, 0.18, 1.0),
    belly: Color::new(0.90, 0.80, 0.64, 1.0),
};

/// 수달 아이의 털빛(이름표·말풍선 테두리).
pub fn otter_kid_fur() -> Color {
    OTTER_KID.fur
}

/// 수달 아이(0448): 코드로 그린 대역 — 받은 시트 `otter_kid.png`(0488)가 없을 때만.
pub(super) fn draw_otter_kid_at(at: Vec2, left: bool, time: f32) {
    draw_tree_folk(&OTTER_KID, at, left, time + 0.4, 3.0, true);
}

pub fn upper_fur(k: u8) -> Color {
    UPPER[(k as usize).min(UPPER.len() - 1)].fur
}

/// 윗마을 사람(C-2, 0406): 대역 그림. 아이(`UPPER_KID`)는 머리·몸이 세 점 낮다. 사람마다 숨 박자를 조금씩 엇갈린다.
pub(super) fn draw_upper_at(k: u8, at: Vec2, left: bool, time: f32) {
    let i = (k as usize).min(UPPER.len() - 1);
    let kid = k == crate::lore::UPPER_KID;
    draw_tree_folk(
        &UPPER[i],
        at,
        left,
        time + k as f32 * 0.9,
        if kid { 3.0 } else { 0.0 },
        kid,
    );
}

/// 나무 위에 사는 이의 몸(하늘다람쥐·윗마을 사람 대역, 코드 그림): `low`만큼 머리·몸을 내려 작게(아이).
fn draw_tree_folk(c: &TreeFur, at: Vec2, left: bool, time: f32, low: f32, kid: bool) {
    const INK: Color = Color::new(0.14, 0.12, 0.12, 1.0);
    const SHINE: Color = Color::new(0.96, 0.96, 0.92, 1.0);
    const NOSE: Color = Color::new(0.74, 0.50, 0.50, 1.0);
    let (fur, dark, belly) = (c.fur, c.dark, c.belly);
    // 숨: 한 점만 위아래로(작은 그림은 반 점을 섞지 않는다). 아이는 깡충 — 한 점 더.
    let bob = if (time * 1.6).sin() > 0.4 { 1.0 } else { 0.0 };
    let bob = if kid { bob * 2.0 } else { bob } - low;
    let base = vec2(at.x.round(), at.y.round());
    let r = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        // x는 바라보는 쪽 기준(오른쪽이 +), 너비만큼 뒤집어 그린다.
        let x0 = if left { -x - w } else { x };
        draw_rectangle(base.x + x0, base.y + y, w, h, c);
    };
    // 몸통 높이: 아이는 `low`만큼 짧다(발은 그대로 땅에).
    let body_h = 8.0 - low;
    // 그림자는 공용 그림자 패스가 그린다. 꼬리(등 뒤, 몸보다 먼저): 넓고 납작하게 위로 말린다.
    r(-8.0, -13.0 - bob, 4.0, 10.0 - low, dark);
    r(-7.0, -14.0 - bob, 3.0, 11.0 - low, fur);
    r(-9.0, -11.0 - bob, 1.0, 6.0 - low.min(3.0), dark);
    // 몸통과 비막 자락(양옆으로 늘어진 얇은 막).
    r(-5.0, -9.0 - bob, 10.0, body_h, fur);
    r(-6.0, -7.0 - bob, 1.0, (5.0 - low).max(2.0), dark);
    r(5.0, -7.0 - bob, 1.0, (5.0 - low).max(2.0), dark);
    r(-2.0, -8.0 - bob, 5.0, (6.0 - low).max(2.0), belly);
    // 발.
    r(-4.0, -1.0, 3.0, 1.0, dark);
    r(1.0, -1.0, 3.0, 1.0, dark);
    // 머리: 몸보다 조금 앞으로, 둥글게.
    r(-3.0, -15.0 - bob, 8.0, 6.0, fur);
    r(-2.0, -16.0 - bob, 6.0, 1.0, fur);
    r(-2.0, -18.0 - bob, 2.0, 2.0, dark);
    r(3.0, -18.0 - bob, 2.0, 2.0, dark);
    r(0.0, -11.0 - bob, 5.0, 2.0, belly);
    // 큰 눈: 까만 점 둘 + 반짝 하나, 깜빡임.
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

/// 나이테 방 바닥의 결(0455): 둥근 방 한가운데 둘레로 껍질 바닥보다 한 단 짙은 금(가끔 한 단 밝은 금)이 겹겹이 돈다 —
/// 3/4 시점이라 위아래로 조금 눌린 둥근 꼴. 바닥 칸 위에만, 불투명 점으로.
const RING_LINE: Color = Color::new(0.42, 0.30, 0.21, 1.0);
const RING_LIT: Color = Color::new(0.52, 0.39, 0.27, 1.0);
/// 벽 새김(0455): 먼지에 덮인 자리 · 드러난 판 · 새긴 금.
const CARVE_DUST: Color = Color::new(0.50, 0.42, 0.34, 1.0);
const CARVE_DUST_HI: Color = Color::new(0.64, 0.56, 0.46, 1.0);
/// 새김 판의 파인 테두리(벽 속살보다 짙게 — 벽에 파 넣은 자리로 읽히게).
const CARVE_RIM: Color = Color::new(0.20, 0.13, 0.09, 1.0);
const CARVE_SLAB: Color = Color::new(0.74, 0.60, 0.42, 1.0);
const CARVE_CUT: Color = Color::new(0.26, 0.17, 0.11, 1.0);

fn draw_ring_room(w: &World) {
    let Some(h) = w.rings_heart() else {
        return;
    };
    let floor = |q: Vec2| matches!(w.room.cell_at(q), Some(crate::map::Cell::Floor));
    for k in 1..=6 {
        let r = 9.0 * k as f32 - 2.0;
        let col = if k == 4 { RING_LIT } else { RING_LINE };
        // 둘레 길이만큼 점을 찍는다(빈틈 없이 — 반올림한 같은 점은 겹칠 뿐).
        let n = (r * 7.0) as i32;
        for i in 0..n {
            // 한 줄의 결이 끊겼다 이어진다(나무의 금은 한 바퀴를 다 돌지 않는다).
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            if (a * 3.0 + k as f32 * 1.7).sin() > 0.82 {
                continue;
            }
            let q = (h + vec2(a.cos() * r, a.sin() * r * 0.8)).round();
            if floor(q) {
                draw_rectangle(q.x, q.y, 1.0, 1.0, col);
            }
        }
    }
    // 한가운데 속심.
    let c = h.round();
    draw_rectangle(c.x - 1.0, c.y - 1.0, 3.0, 2.0, RING_LINE);
    let asked = w.adv.lore.rings_asked();
    for (i, (at, done)) in w.ring_carvings().into_iter().enumerate() {
        draw_carving(i, at, done, asked, w.time);
    }
}

/// 새김 하나: 앞 바닥 칸 바로 위 벽 낯에 15×10 판. 드러내기 전엔 먼지 자국(말을 꺼낸 뒤면 테가 깜박여 "문질러 볼 데"),
/// 드러낸 뒤엔 밝은 판에 짙은 금 — 0 도르래(가지에 걸린 바퀴와 넘어가는 줄) · 1 맞돌(줄 끝의 돌과 내려가는 화살) · 2 바구니(넷이 탄).
fn draw_carving(i: usize, at: Vec2, done: bool, asked: bool, t: f32) {
    let o = (at + vec2(-7.0, -19.0)).round();
    let px = |x: f32, y: f32, c: Color| draw_rectangle(o.x + x, o.y + y, 1.0, 1.0, c);
    let line = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(o.x + x, o.y + y, w, h, c);
    // 파인 테두리(모서리를 둥글게 — 벽에 움푹 파 넣은 판).
    line(1.0, -1.0, 13.0, 1.0, CARVE_RIM);
    line(-1.0, 1.0, 1.0, 8.0, CARVE_RIM);
    line(15.0, 1.0, 1.0, 8.0, CARVE_RIM);
    line(1.0, 10.0, 13.0, 1.0, CARVE_RIM);
    px(0.0, 0.0, CARVE_RIM);
    px(14.0, 0.0, CARVE_RIM);
    px(0.0, 9.0, CARVE_RIM);
    px(14.0, 9.0, CARVE_RIM);
    if !done {
        line(1.0, 0.0, 13.0, 10.0, CARVE_DUST);
        line(0.0, 1.0, 15.0, 8.0, CARVE_DUST);
        for (x, y) in [(3.0, 3.0), (7.0, 5.0), (10.0, 2.0), (12.0, 6.0), (5.0, 7.0)] {
            px(x, y, CARVE_DUST_HI);
        }
        if asked && (t * 2.5 + i as f32).sin() > 0.3 {
            line(1.0, -1.0, 13.0, 1.0, CARVE_DUST_HI);
            line(1.0, 10.0, 13.0, 1.0, CARVE_DUST_HI);
        }
        return;
    }
    line(1.0, 0.0, 13.0, 10.0, CARVE_SLAB);
    line(0.0, 1.0, 15.0, 8.0, CARVE_SLAB);
    match i {
        0 => {
            // 가지 · 바퀴(속이 빈 네모 원) · 양쪽으로 내려가는 줄.
            line(1.0, 2.0, 13.0, 1.0, CARVE_CUT);
            line(6.0, 3.0, 3.0, 1.0, CARVE_CUT);
            line(5.0, 4.0, 1.0, 2.0, CARVE_CUT);
            line(9.0, 4.0, 1.0, 2.0, CARVE_CUT);
            line(6.0, 6.0, 3.0, 1.0, CARVE_CUT);
            px(7.0, 5.0, CARVE_CUT);
            line(4.0, 5.0, 1.0, 4.0, CARVE_CUT);
            line(10.0, 5.0, 1.0, 4.0, CARVE_CUT);
        }
        1 => {
            // 줄 · 매달린 돌 · 아래로 가는 화살.
            line(4.0, 1.0, 1.0, 3.0, CARVE_CUT);
            line(2.0, 4.0, 5.0, 4.0, CARVE_CUT);
            line(11.0, 2.0, 1.0, 5.0, CARVE_CUT);
            line(9.0, 6.0, 5.0, 1.0, CARVE_CUT);
            line(10.0, 7.0, 3.0, 1.0, CARVE_CUT);
            px(11.0, 8.0, CARVE_CUT);
        }
        _ => {
            // 줄 · 바구니 · 탄 넷의 머리.
            line(7.0, 1.0, 1.0, 2.0, CARVE_CUT);
            for x in [4.0, 6.0, 8.0, 10.0] {
                px(x, 3.0, CARVE_CUT);
            }
            line(3.0, 4.0, 9.0, 1.0, CARVE_CUT);
            line(3.0, 5.0, 1.0, 3.0, CARVE_CUT);
            line(11.0, 5.0, 1.0, 3.0, CARVE_CUT);
            line(4.0, 8.0, 7.0, 1.0, CARVE_CUT);
        }
    }
}

/// 마을 수첩 "옛 승강대 그림"(0455): 가지의 도르래 하나, 넘어가는 줄 하나 — 왼끝 바구니, 오른끝 맞돌.
pub(super) fn draw_rings_note(foot: Vec2) {
    let o = (foot + vec2(-11.0, -16.0)).round();
    let r = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(o.x + x, o.y + y, w, h, c);
    r(0.0, 1.0, 23.0, 2.0, BARK);
    r(0.0, 1.0, 23.0, 1.0, BARK_RIDGE);
    r(9.0, 3.0, 5.0, 1.0, PLANK_DARK);
    r(8.0, 4.0, 1.0, 3.0, PLANK_DARK);
    r(14.0, 4.0, 1.0, 3.0, PLANK_DARK);
    r(9.0, 7.0, 5.0, 1.0, PLANK_DARK);
    r(9.0, 4.0, 5.0, 3.0, PLANK_HI);
    r(11.0, 5.0, 1.0, 1.0, PLANK_DARK);
    r(7.0, 5.0, 1.0, 6.0, ROPE);
    r(15.0, 5.0, 1.0, 9.0, ROPE);
    // 바구니(왼쪽, 위로 오른다).
    r(3.0, 11.0, 9.0, 1.0, WEAVE_DARK);
    r(3.0, 12.0, 9.0, 3.0, WEAVE);
    r(4.0, 12.0, 7.0, 1.0, WEAVE_HI);
    r(4.0, 15.0, 7.0, 1.0, WEAVE_DARK);
    // 맞돌(오른쪽, 내려간다).
    r(13.0, 14.0, 5.0, 2.0, BARK_SHADE);
    r(14.0, 13.0, 3.0, 1.0, BARK_SHADE);
    r(14.0, 14.0, 3.0, 1.0, BARK_HI);
}

/// 숨은 길 가지(0460): 가지 층 서쪽 끝 `<`에는 잎 달린 가지 끝, 언덕 북동 마루에는 벽 위로 늘어진 가지 끝과 그 밑의
/// 잎 더미. 불투명 점만, 빛은 왼쪽 위.
pub(super) fn draw_branch_ends(w: &World) {
    if w.adv.place != crate::adventure::Place::Wild {
        return;
    }
    match w.adv.region {
        Some(r) if r == wild::BOUGHS => {
            let tips = wild::cells_of(wild::REGIONS[r].rows, crate::errands::BRANCH_MARK);
            // 지도 끝에서 잘린 가지라 끝 그 자체는 화면 밖 — 끝 가지 칸의 위·아래 가장자리에 잔가지와 잎이 돋는다.
            if let (Some(top), Some(bottom)) = (tips.first(), tips.last()) {
                draw_twig_leaves(*top + vec2(7.0, -9.0), 0, w.time);
                draw_twig_leaves(*bottom + vec2(4.0, 9.0), 1, w.time);
            }
        }
        Some(r) if r == wild::HILL_FULL => {
            let pile = crate::errands::branch_hill();
            draw_fallen_pile(pile, w.time);
            draw_overhang(pile, w.time);
        }
        _ => {}
    }
}

/// 가지 끝의 잎 덩어리 — 잔가지 하나에 둥근 잎 뭉치 셋. 뭉치마다 어두운 테 한 점(풀밭 위에서도 수관 잎으로 따로 읽히게),
/// 빛은 왼쪽 위.
fn draw_twig_leaves(c: Vec2, seed: u32, time: f32) {
    let (x, y) = (c.x.round(), c.y.round());
    draw_rectangle(x - 4.0, y - 1.0, 10.0, 2.0, BARK);
    draw_rectangle(x - 4.0, y - 1.0, 10.0, 1.0, BARK_HI);
    for (dx, dy, fill) in [
        (-8.0, 2.0, LEAF_DARK),
        (-6.0, -3.0, LEAF),
        (-2.0, 3.0, LEAF),
    ] {
        leaf_clump(x + dx, y + dy, fill);
    }
    let sway = ((time * 1.5 + seed as f32).sin() * 1.0).round();
    draw_rectangle(x - 11.0 + sway, y + 1.0, 2.0, 1.0, LEAF_GOLD);
}

/// 둥근 잎 뭉치 하나(가로 7·세로 5, 테까지 9×7).
fn leaf_clump(cx: f32, cy: f32, fill: Color) {
    for (dy, half) in [
        (-3.0, 1.0),
        (-2.0, 2.0),
        (-1.0, 3.0),
        (0.0, 4.0),
        (1.0, 4.0),
        (2.0, 3.0),
        (3.0, 2.0),
    ] {
        draw_rectangle(cx - half, cy + dy, half * 2.0 + 1.0, 1.0, LEAF_RIM);
    }
    for (dy, half) in [(-2.0, 1.0), (-1.0, 2.0), (0.0, 3.0), (1.0, 3.0), (2.0, 2.0)] {
        draw_rectangle(cx - half, cy + dy, half * 2.0 + 1.0, 1.0, fill);
    }
    let hi = if fill == LEAF { MOSS_HI } else { LEAF };
    draw_rectangle(cx - 2.0, cy - 1.0, 2.0, 1.0, hi);
    draw_rectangle(cx - 1.0, cy - 2.0, 1.0, 1.0, hi);
}

/// 언덕 동쪽 숲에서 뻗어 나온 수관 가지: 숲 그늘(뒤에 그리는 나무가 밑동을 덮는다)에서 잎 더미 위로 비스듬히 내려와
/// 잎 덩어리로 끝난다.
fn draw_overhang(pile: Vec2, time: f32) {
    let (x, y) = (pile.x.round(), pile.y.round());
    // 굵은 가지가 동쪽(숲)에서 서쪽 아래로 — 두 점 옆으로 갈 때마다 한 점 내려온다(고른 비탈, 계단이 튀지 않게).
    for i in 0..16 {
        let bx = x + 34.0 - i as f32 * 2.0;
        let by = y - 30.0 + (i / 2) as f32;
        draw_rectangle(bx, by, 2.0, 4.0, BARK);
        draw_rectangle(bx, by, 2.0, 1.0, BARK_HI);
        draw_rectangle(bx, by + 3.0, 2.0, 1.0, BARK_SHADE);
    }
    let tip = vec2(x + 3.0, y - 21.0);
    draw_twig_leaves(tip, 7, time);
    // 늘어진 잎 하나가 바람에 흔들린다.
    let sway = ((time * 1.2).sin() * 1.5).round();
    draw_rectangle(tip.x - 3.0 + sway, tip.y + 8.0, 3.0, 2.0, LEAF);
    draw_rectangle(tip.x - 3.0 + sway, tip.y + 9.0, 3.0, 1.0, LEAF_DARK);
}

/// 언덕에 떨어져 쌓인 수관 잎 더미: 밑동의 것(`draw_leaf_pile`)보다 노랗고 붉게 바랜 잎이 많다 — 언덕 풀밭과 갈리게.
/// 바닥 그늘 줄 · 어두운 잎 · 바랜 잎 · 금빛 점.
fn draw_fallen_pile(c: Vec2, time: f32) {
    let (x, y) = (c.x.round(), c.y.round() + 2.0);
    for (dx, dy, wd, col) in [
        (-16.0, 4.0, 32.0, LEAF_RIM),
        (-15.0, 2.0, 30.0, LEAF_DARK),
        (-12.0, 0.0, 24.0, LEAF_RUST),
        (-8.0, -2.0, 16.0, LEAF_GOLD),
        (-4.0, -3.0, 8.0, LEAF_RUST),
    ] {
        draw_rectangle(x + dx, y + dy, wd, 3.0, col);
    }
    for k in 0..7 {
        let lx = x - 13.0 + (h01(k, 3, 47) * 26.0).floor();
        let ly = y - 1.0 + (h01(k, 4, 47) * 4.0).floor();
        let col = match k % 3 {
            0 => LEAF_GOLD,
            1 => LEAF,
            _ => LEAF_RUST,
        };
        draw_rectangle(lx, ly, 2.0, 1.0, col);
    }
    let sway = ((time * 1.7).sin() * 1.2).round();
    draw_rectangle(x - 9.0 + sway, y - 4.0, 2.0, 1.0, LEAF_GOLD);
}
