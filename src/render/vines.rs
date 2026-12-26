//! 볕과 자람(잊힌 정원, 0415)의 그림 — 규칙은 `vines.rs`. 받은 그림(`garden.png`·`garden_vine.png`, 0416)이 있으면 그것으로,
//! 없으면 코드 그림(`docs/art/ch2-garden-prompts.md` 4-1·4-3). 덩굴의 모습은 `vine_look` 한 곳 — 길은 자리를 잡은 동안(`up`) 깔개,
//! 시드는 뒤 반은 마른 덩굴(아직 밟힌다 — 곧 꺼진다는 표), 자리를 잡기 전엔 씨앗 → 싹.
//! 바닥(`draw_vine_ground`): 펴진 가림막의 그늘(해 그림자 색 `SUN_SHADE` — 다른 그림자와 같은 쪽·같은 진하기),
//! 길이 될 도랑과 거기 엮여 자라는 덩굴 깔개, 벽이 될 덩굴씨의 흙 자리. 선 것(정렬 그리기): 가림막·덩굴 벽.
//! 세 곳의 풀(`trail`, 0417 — `draw_trail`): 돌담 어귀의 풀 무더기 셋과 그 한가운데 씨앗, 꼬리표 꽂힌 심는 자리, 무너진 돌담 틈
//! (무너진 돌 — 덩굴이 깨면 그 위로 씨앗 → 싹 → 깔개).
//! 뜰 셋(`yards`, 0418 — `draw_sun_beds`·`draw_oak`): 볕 드는 뜰의 잠든 화단(마른 줄기 → 핀 꽃), 참나무와 줄기를 감은 덩굴 고리.

use macroquad::prelude::*;

use super::actors::OUTLINE;
use crate::art;
use crate::vines::{Screen, Seed, Sprig, Vine, Vines};
use crate::world::World;

const LEAF: Color = Color::new(0.36, 0.62, 0.26, 1.0);
const LEAF_LIT: Color = Color::new(0.55, 0.80, 0.34, 1.0);
const LEAF_DARK: Color = Color::new(0.22, 0.42, 0.20, 1.0);
const STRAW: Color = Color::new(0.74, 0.64, 0.38, 1.0);
const STRAW_DARK: Color = Color::new(0.52, 0.42, 0.24, 1.0);
const TRENCH: Color = Color::new(0.24, 0.17, 0.12, 1.0);
const TRENCH_LIP: Color = Color::new(0.40, 0.30, 0.20, 1.0);
const SOIL: Color = Color::new(0.42, 0.31, 0.20, 1.0);
const POLE: Color = Color::new(0.78, 0.58, 0.30, 1.0);
const POLE_DARK: Color = Color::new(0.58, 0.40, 0.20, 1.0);
const MAT: Color = Color::new(0.92, 0.85, 0.64, 1.0);
const MAT_LINE: Color = Color::new(0.78, 0.68, 0.46, 1.0);
const CORD: Color = Color::new(0.95, 0.78, 0.24, 1.0);
const STONE: Color = Color::new(0.60, 0.57, 0.50, 1.0);
const STONE_LIT: Color = Color::new(0.76, 0.73, 0.64, 1.0);
const STONE_DARK: Color = Color::new(0.40, 0.37, 0.33, 1.0);
const MOSS: Color = Color::new(0.42, 0.56, 0.28, 1.0);
/// 세 곳의 풀: 언덕 띠풀(밝은 연두) · 물가 부들(짙은 초록 잎 + 갈색 이삭) · 수관 덩굴(청록 잎 + 말린 덩굴손).
const GRASS: Color = Color::new(0.66, 0.80, 0.36, 1.0);
const GRASS_TIP: Color = Color::new(0.90, 0.86, 0.52, 1.0);
const REED: Color = Color::new(0.30, 0.52, 0.30, 1.0);
const REED_HEAD: Color = Color::new(0.50, 0.32, 0.18, 1.0);
const IVY: Color = Color::new(0.26, 0.56, 0.46, 1.0);
const IVY_LIT: Color = Color::new(0.44, 0.74, 0.58, 1.0);

/// 덩굴 빛: 자라는 중이면 초록, 선 채 시드는 중이면 자람만큼 짚으로 바랜다.
fn vine_color(v: &Vine, base: Color, dry: Color) -> Color {
    if v.up && v.grow < 1.0 {
        Color::new(
            dry.r + (base.r - dry.r) * v.grow,
            dry.g + (base.g - dry.g) * v.grow,
            dry.b + (base.b - dry.b) * v.grow,
            1.0,
        )
    } else {
        base
    }
}

/// 받은 그림의 덩굴 칸(`art::GARDEN_VINE_*`): 자리를 잡은(`up` — 길은 밟히고 벽은 막는) 동안은 깔개·벽, 시들어 반 아래면
/// 마른 덩굴. 자리를 잡기 전엔 씨앗, 볕을 받아 삼분의 일을 넘으면 싹.
fn vine_look(v: &Vine) -> u32 {
    match (v.up, v.wall) {
        (true, false) if v.grow >= 0.5 => art::GARDEN_VINE_PATH,
        (true, true) => art::GARDEN_VINE_WALL,
        (true, false) => art::GARDEN_VINE_DRY,
        (false, _) if v.grow >= 0.34 => art::GARDEN_VINE_GROW,
        (false, _) => art::GARDEN_VINE_SEED,
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x.round(), y.round(), w.round(), h.round(), c);
}

/// 바닥: 그늘 · 도랑과 덩굴 깔개 · 벽 덩굴씨의 흙 자리.
pub(super) fn draw_vine_ground(w: &World) {
    let Some(v) = w.vines.as_ref() else {
        return;
    };
    for vine in &v.vines {
        let (x, y) = (vine.at.x - 8.0, vine.at.y - 8.0);
        // 무너진 돌담 틈: 돌무더기, 깨면 그 위로 덩굴(도랑이 아니다).
        if vine.gap {
            draw_rubble(vine.at, vine.cell);
            if !vine.asleep {
                let look = vine_look(vine);
                if !art::draw_garden_vine(look, vec2(vine.at.x, vine.at.y + 6.0), 1.0)
                    && vine.grow > 0.0
                {
                    let n = (14.0 * vine.grow).round();
                    rect(
                        vine.at.x - n / 2.0,
                        vine.at.y - n / 2.0,
                        n,
                        n,
                        vine_color(vine, LEAF, STRAW),
                    );
                }
            }
            continue;
        }
        if art::has_garden_vine_art() {
            if !vine.wall {
                rect(x, y, 16.0, 16.0, TRENCH);
                rect(x, y, 16.0, 2.0, TRENCH_LIP);
            }
            // 벽이 선 동안은 선 것(`draw_vine_wall`)이 그린다. 바닥 칸은 칸 아래쪽에 — 깔개는 칸 한가운데보다 두 점 아래.
            let look = vine_look(vine);
            if look != art::GARDEN_VINE_WALL {
                art::draw_garden_vine(look, vec2(vine.at.x, vine.at.y + 6.0), 1.0);
            }
            continue;
        }
        if vine.wall {
            // 흙 자리 + 싹 둘(벽은 선 것으로 따로).
            rect(x + 2.0, y + 9.0, 12.0, 5.0, SOIL);
            if vine.grow <= 0.0 {
                rect(x + 5.0, y + 8.0, 1.0, 2.0, LEAF);
                rect(x + 10.0, y + 9.0, 1.0, 2.0, LEAF);
            }
            continue;
        }
        rect(x, y, 16.0, 16.0, TRENCH);
        rect(x, y, 16.0, 2.0, TRENCH_LIP);
        // 엮인 깔개: 가운데에서 자람만큼 퍼진다(다 자라면 칸을 다 덮어 길).
        let n = (16.0 * vine.grow).round();
        if n < 1.0 {
            continue;
        }
        let o = ((16.0 - n) / 2.0).floor();
        let (mx, my) = (x + o, y + o);
        rect(mx, my, n, n, vine_color(vine, LEAF, STRAW));
        let dark = vine_color(vine, LEAF_DARK, STRAW_DARK);
        let lit = vine_color(vine, LEAF_LIT, STRAW);
        let ni = n as i32;
        // 엇갈려 엮은 가닥: 세 칸마다 어두운 줄, 그 사이에 밝은 마디.
        for k in (1..ni).step_by(3) {
            rect(mx, my + k as f32, n, 1.0, dark);
            for j in (((k / 3) % 2) * 2..ni).step_by(4) {
                rect(mx + j as f32, my + k as f32 - 1.0, 2.0, 1.0, lit);
            }
        }
    }
    draw_shade(v);
}

/// 정원 돌담의 헐거운 칸(0462): 트이기 전엔 엉성하게 쌓인 둥근 담돌 더미(틈마다 어둡게 비치고 담쟁이가 걸쳤다),
/// 트인 뒤엔 잔디 쪽으로 무너진 돌무더기(`draw_rubble`을 비껴 가운데가 길로 남게).
pub(super) fn draw_wall_gap(w: &World) {
    let cells = w.wall_gap();
    if cells.is_empty() {
        return;
    }
    if !w.gap_open {
        draw_loose_stones(&cells);
        return;
    }
    for &c in &cells {
        let cell = ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32);
        // 잔디 쪽(서쪽) 칸의 돌은 잔디로 쏟아지고, 뜰 쪽 칸의 돌은 담 끝으로 밀려 가운데가 길로 남는다.
        let west = cells.iter().any(|q| q.x > c.x + 1.0);
        let top = cells.iter().any(|q| q.y > c.y + 1.0);
        let off = match (west, top) {
            (true, true) => vec2(-12.0, -3.0),
            (true, false) => vec2(-10.0, 4.0),
            (false, true) => vec2(1.0, -6.0),
            (false, false) => vec2(-2.0, 6.0),
        };
        draw_rubble(c + off, cell);
    }
}

/// 엉성하게 쌓인 담돌 더미(헐거운 칸 전체): 어두운 틈 위에 켜마다 엇갈린 둥근 돌 — 크기가 고르지 않고 모서리를 깎았다,
/// 윗변 밝게·아랫변 어둡게, 맨 위 켜엔 담쟁이 잎이 걸쳐 늘어진다.
fn draw_loose_stones(cells: &[Vec2]) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for c in cells {
        x0 = x0.min(c.x - 8.0);
        y0 = y0.min(c.y - 8.0);
        x1 = x1.max(c.x + 8.0);
        y1 = y1.max(c.y + 8.0);
    }
    let (x0, y0, x1, y1) = (x0.round(), y0.round(), x1.round(), y1.round());
    const WIDTHS: [f32; 5] = [10.0, 7.0, 12.0, 8.0, 11.0];
    const SHIFT: [f32; 4] = [3.0, 8.0, 1.0, 6.0];
    let rows = ((y1 - y0) / 8.0).floor() as usize;
    // 켜마다 좌우로 얼마나 비어져 나오나(QA 0463 — 곧은 세로 변이 트인 땅 사이에 기둥처럼 섰다): 위 켜는 안으로 들고
    // 아래로 갈수록 돌이 쏟아져 퍼지는 더미 꼴, 왼쪽·오른쪽이 다르게 들쭉날쭉.
    let spread = |row: usize| -> (f32, f32) {
        let t = if rows > 1 {
            row as f32 / (rows - 1) as f32
        } else {
            1.0
        };
        let base = -2.0 + t * 6.0;
        (
            (base + [0.0f32, 1.0, -1.0, 1.0][row % 4]).round(),
            (base + [1.0f32, -1.0, 1.0, 0.0][row % 4]).round(),
        )
    };
    for row in 0..rows {
        let y = y0 + row as f32 * 8.0;
        let (l, r) = spread(row);
        let (xl, xr) = (x0 - l, x1 + r);
        // 켜의 틈(밑그림) — 켜마다 너비가 달라 옆 변이 계단처럼 무너진다.
        rect(xl, y, xr - xl, 8.0, OUTLINE);
        let mut x = xl - SHIFT[row % SHIFT.len()];
        let mut n = row * 2;
        while x < xr {
            let wd = WIDTHS[n % WIDTHS.len()];
            let (sx, ex) = (x.max(xl) + 1.0, (x + wd).min(xr) - 1.0);
            // 돌 하나: 바깥 1px은 틈(밑그림), 안쪽 네 귀는 깎는다.
            let h = 6.0 + (n % 2) as f32;
            if ex - sx >= 3.0 {
                rect(sx + 1.0, y + 1.0, ex - sx - 2.0, h, STONE);
                rect(sx, y + 2.0, ex - sx, h - 2.0, STONE);
                rect(sx + 1.0, y + 1.0, ex - sx - 2.0, 1.0, STONE_LIT);
                rect(sx, y + 2.0, 1.0, h - 3.0, STONE_LIT);
                rect(sx + 1.0, y + h, ex - sx - 2.0, 1.0, STONE_DARK);
                rect(ex - 1.0, y + 2.0, 1.0, h - 2.0, STONE_DARK);
                if n % 3 == 1 {
                    rect(sx + 2.0, y + 3.0, 2.0, 1.0, MOSS);
                }
            }
            x += wd;
            n += 1;
        }
    }
    // 밑동 양옆으로 굴러 나온 잔돌(더미가 땅에 앉는다).
    let (lb, rb) = spread(rows.saturating_sub(1));
    for (px, py, wd) in [
        (x0 - lb - 5.0, y1 - 3.0, 4.0),
        (x0 - lb - 9.0, y1 - 1.0, 3.0),
        (x1 + rb + 2.0, y1 - 2.0, 4.0),
        (x1 + rb + 7.0, y1, 3.0),
    ] {
        rect(px, py, wd, 3.0, OUTLINE);
        rect(px + 1.0, py, wd - 2.0, 2.0, STONE);
        rect(px + 1.0, py, wd - 2.0, 1.0, STONE_LIT);
    }
    // 위 켜의 옆에는 둔덕의 담쟁이가 걸쳐 내려온다(돌 모서리가 둔덕 밑에서 바로 드러나지 않게).
    let (lt, rt) = spread(0);
    rect(x0 - lt - 2.0, y0, 4.0, 6.0, LEAF_DARK);
    rect(x0 - lt - 1.0, y0 + 1.0, 2.0, 3.0, LEAF);
    rect(x1 + rt - 2.0, y0, 4.0, 7.0, LEAF_DARK);
    rect(x1 + rt - 1.0, y0 + 2.0, 2.0, 3.0, LEAF);
    let leaf = |cx: f32, cy: f32, w: f32| {
        // 둥근 잎 덩이: 네 귀를 깎은 외곽선 + 속.
        rect(cx - w / 2.0, cy - 1.0, w, 6.0, OUTLINE);
        rect(cx - w / 2.0 - 1.0, cy, w + 2.0, 4.0, OUTLINE);
        rect(cx - w / 2.0 + 1.0, cy, w - 2.0, 4.0, LEAF);
        rect(cx - w / 2.0, cy + 1.0, w, 2.0, LEAF);
        rect(cx - w / 2.0 + 1.0, cy, w - 3.0, 1.0, LEAF_LIT);
        rect(cx - w / 2.0, cy + 3.0, w, 1.0, LEAF_DARK);
    };
    let span = x1 - x0;
    let mut dx = 1.0f32;
    let mut k = 0;
    while dx < span - 2.0 {
        let w = [8.0f32, 6.0, 9.0, 7.0][k % 4];
        leaf(
            x0 + dx + w / 2.0,
            y0 - 3.0 + [0.0f32, 1.0, -1.0, 0.0][k % 4],
            w,
        );
        dx += w - 1.0;
        k += 1;
    }
    for (dx, len) in [(6.0f32, 9.0f32), (14.0, 5.0), (22.0, 13.0), (27.0, 7.0)] {
        if x0 + dx < x1 - 1.0 {
            rect(x0 + dx, y0 + 2.0, 1.0, len, IVY);
            rect(x0 + dx - 1.0, y0 + 2.0 + len, 3.0, 2.0, IVY);
            rect(x0 + dx - 1.0, y0 + 2.0 + len, 2.0, 1.0, IVY_LIT);
        }
    }
    let mut gx = x0 - 1.0;
    let mut g = 0;
    while gx < x1 {
        let h = [3.0f32, 5.0, 2.0, 4.0][g % 4];
        rect(gx, y1 - h, 1.0, h, GRASS);
        rect(gx + 2.0, y1 - h + 1.0, 1.0, h - 1.0, MOSS);
        gx += 3.0;
        g += 1;
    }
}

/// 무너진 돌담 틈의 돌무더기(칸 하나): 칸마다 조금씩 다르게 쌓인 둥근 돌 다섯 + 잔돌·이끼·틈의 풀(QA 0462 — 셋은 성겼다).
fn draw_rubble(at: Vec2, cell: (i32, i32)) {
    let k = (cell.0 * 7 + cell.1 * 3).rem_euclid(4) as f32;
    let stones = [
        (at.x - 6.0 + k, at.y - 1.0, 7.0, 6.0),
        (at.x + 1.0 - k * 0.5, at.y + 1.0, 6.0, 5.0),
        (at.x - 3.0, at.y - 6.0 + k * 0.5, 6.0, 5.0),
        (at.x + 4.0, at.y - 4.0 - k * 0.5, 5.0, 4.0),
        (at.x - 9.0 + k * 0.5, at.y + 4.0, 5.0, 4.0),
    ];
    let pebbles = [
        (at.x + 7.0 - k, at.y + 5.0),
        (at.x - 11.0, at.y - 2.0 + k),
        (at.x + 2.0 + k, at.y - 9.0),
    ];
    for &(x, y) in &pebbles {
        rect(x - 1.0, y - 1.0, 4.0, 3.0, OUTLINE);
        rect(x, y, 2.0, 1.0, STONE);
    }
    for &(x, y, w, h) in &stones {
        rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, OUTLINE);
    }
    for &(x, y, w, h) in &stones {
        rect(x, y, w, h, STONE);
        rect(x, y, w - 1.0, 1.0, STONE_LIT);
        rect(x, y + 1.0, 1.0, h - 2.0, STONE_LIT);
        rect(x + 1.0, y + h - 1.0, w - 1.0, 1.0, STONE_DARK);
    }
    rect(stones[0].0 + 1.0, stones[0].1 + 4.0, 2.0, 1.0, MOSS);
    rect(stones[2].0 + 3.0, stones[2].1, 2.0, 1.0, MOSS);
    rect(stones[3].0 + 1.0, stones[3].1 + 2.0, 2.0, 1.0, MOSS);
    // 돌 사이로 고개 내민 풀 두 포기.
    for &(x, y) in &[(at.x - 1.0 + k, at.y + 6.0), (at.x + 9.0, at.y - 1.0)] {
        rect(x, y - 3.0, 1.0, 3.0, GRASS);
        rect(x + 1.0, y - 2.0, 1.0, 2.0, MOSS);
    }
}

/// 세 곳의 풀 무더기 하나(씨앗 자리 `at` 둘레): 그 곳의 풀이 대여섯 포기.
fn draw_tuft(at: Vec2, sprig: Sprig) {
    const SPOTS: [(f32, f32); 6] = [
        (-9.0, -3.0),
        (-4.0, -7.0),
        (5.0, -6.0),
        (9.0, -1.0),
        (-7.0, 4.0),
        (6.0, 5.0),
    ];
    for &(dx, dy) in &SPOTS {
        draw_sprig(at + vec2(dx, dy), sprig);
    }
}

/// 풀 한 포기의 꼴을 한 색으로(외곽선용).
fn draw_sprig_in(at: Vec2, sprig: Sprig, c: Color) {
    let (x, y) = (at.x.round(), at.y.round());
    match sprig {
        Sprig::Grass => {
            rect(x - 2.0, y - 5.0, 1.0, 5.0, c);
            rect(x, y - 7.0, 1.0, 7.0, c);
            rect(x + 2.0, y - 4.0, 1.0, 4.0, c);
        }
        Sprig::Reed => {
            rect(x - 1.0, y - 5.0, 1.0, 5.0, c);
            rect(x + 1.0, y - 8.0, 1.0, 8.0, c);
            rect(x, y - 10.0, 3.0, 4.0, c);
        }
        Sprig::Vine => {
            rect(x - 3.0, y - 3.0, 7.0, 3.0, c);
            rect(x, y - 6.0, 2.0, 3.0, c);
        }
    }
}

/// 세 곳의 풀 한 포기(발밑 `at`) — 무더기·엉킨 풀(0428)·수첩 그림이 같이 쓴다.
pub(super) fn draw_sprig(at: Vec2, sprig: Sprig) {
    {
        let (x, y) = (at.x.round(), at.y.round());
        match sprig {
            // 띠풀: 가는 잎 셋이 부채꼴로, 끝이 바랜다.
            Sprig::Grass => {
                rect(x - 2.0, y - 4.0, 1.0, 4.0, GRASS);
                rect(x, y - 6.0, 1.0, 6.0, GRASS);
                rect(x + 2.0, y - 4.0, 1.0, 4.0, GRASS);
                rect(x, y - 7.0, 1.0, 1.0, GRASS_TIP);
                rect(x - 2.0, y - 5.0, 1.0, 1.0, GRASS_TIP);
            }
            // 부들: 곧은 잎 둘과 갈색 이삭.
            Sprig::Reed => {
                rect(x - 1.0, y - 5.0, 1.0, 5.0, REED);
                rect(x + 1.0, y - 8.0, 1.0, 8.0, REED);
                rect(x, y - 10.0, 3.0, 4.0, OUTLINE);
                rect(x + 1.0, y - 9.0, 1.0, 2.0, REED_HEAD);
            }
            // 덩굴: 바닥을 기는 잎 둘과 말린 덩굴손.
            Sprig::Vine => {
                rect(x - 3.0, y - 2.0, 3.0, 2.0, IVY);
                rect(x + 1.0, y - 3.0, 3.0, 2.0, IVY);
                rect(x - 2.0, y - 2.0, 1.0, 1.0, IVY_LIT);
                rect(x + 2.0, y - 3.0, 1.0, 1.0, IVY_LIT);
                rect(x, y - 5.0, 1.0, 2.0, IVY);
                rect(x + 1.0, y - 6.0, 1.0, 1.0, IVY);
            }
        }
    }
}

/// 세 곳의 풀(`trail`): 풀 무더기 셋(늘), 놓인 씨앗(줍는 것 표시와 함께), 꼬리표 꽂힌 심는 자리(심었으면 싹).
pub(super) fn draw_trail(w: &World) {
    let seeds = w.trail_seeds();
    if seeds.is_empty() {
        return;
    }
    for (k, ((at, st), sprig)) in seeds.iter().zip(Sprig::ALL).enumerate() {
        draw_tuft(*at, sprig);
        if *st != Seed::Lying {
            continue;
        }
        let bob = ((w.time * 2.4 + k as f32).sin() * 1.0).round();
        let feet = *at + vec2(0.0, 4.0);
        super::props::draw_pickup_mark(feet, feet - vec2(0.0, 12.0), w.time, k as f32, false);
        if !art::draw_garden_small(
            art::GARDEN_SMALL_SEED + k as u32,
            feet + vec2(0.0, bob - 2.0),
        ) {
            rect(at.x - 3.0, at.y - 4.0 + bob, 6.0, 5.0, OUTLINE);
            rect(at.x - 2.0, at.y - 3.0 + bob, 4.0, 3.0, GRASS_TIP);
        }
    }
    for (k, (at, st)) in w.trail_beds().iter().enumerate() {
        // 파인 흙(받은 그림의 심는 자리), 그 뒤에 꽂힌 꼬리표.
        if !art::draw_garden_vine(art::GARDEN_VINE_SPOT, *at + vec2(0.0, 6.0), 1.0) {
            rect(at.x - 6.0, at.y + 1.0, 12.0, 5.0, SOIL);
        }
        if *st == Seed::Planted {
            art::draw_garden_vine(art::GARDEN_VINE_SEED, *at + vec2(0.0, 5.0), 1.0);
        }
        let tag = *at + vec2(-5.0, 1.0);
        if !art::draw_garden_small(art::GARDEN_SMALL_TAG + k as u32, tag) {
            rect(tag.x - 4.0, tag.y - 10.0, 8.0, 10.0, OUTLINE);
            rect(tag.x - 3.0, tag.y - 9.0, 6.0, 8.0, MAT);
        }
        // 들고 있는 씨앗의 자리면 꼬리표 위에 반짝임(어디에 심을지).
        if *st == Seed::Carried {
            super::props::draw_pickup_mark(
                *at + vec2(0.0, 4.0),
                tag - vec2(0.0, 16.0),
                w.time,
                k as f32,
                true,
            );
        }
    }
}

/// 생태 조사(0428): 돌담 어귀의 엉킨 풀 포기(아직 제자리가 아닌 것 — 꺾을 수 있으면 줍는 것 표시), 꼬리표 자리 곁에
/// 꽂힌 포기, 포기를 든 동안 꼬리표 셋 위의 반짝임(어느 것이 맞는지는 알려 주지 않는다).
pub(super) fn draw_survey(w: &World) {
    let plants = w.survey_plants();
    if plants.is_empty() {
        return;
    }
    let open = w.adv.lore.survey_asked() && w.survey_hold.is_none();
    let mut at_bed = [0usize; 3];
    for (i, (at, kind, done)) in plants.iter().enumerate() {
        if *done {
            // 꼬리표 자리의 오른쪽에 차례로(한 자리에 많아야 셋).
            let k = Sprig::ALL.iter().position(|s| s == kind).unwrap_or(0);
            let (x, y) = crate::vines::TRAIL_BEDS[k];
            let bed = crate::map::cell_center(x, y);
            draw_sprig_lined(bed + vec2(9.0 + 6.0 * at_bed[k] as f32, 5.0), *kind);
            at_bed[k] += 1;
            continue;
        }
        if w.survey_hold == Some(i) {
            // 꺾인 자리: 흙 한 점.
            rect(at.x.round() - 2.0, at.y.round() + 1.0, 4.0, 2.0, SOIL);
            continue;
        }
        draw_tangle(*at, *kind);
        if open {
            let feet = *at + vec2(0.0, 4.0);
            super::props::draw_pickup_mark(feet, feet - vec2(0.0, 13.0), w.time, i as f32, false);
        }
    }
    if w.survey_hold.is_some() {
        for (k, &(x, y)) in crate::vines::TRAIL_BEDS.iter().enumerate() {
            let at = crate::map::cell_center(x, y);
            let tag = at + vec2(-5.0, 1.0);
            super::props::draw_pickup_mark(
                at + vec2(0.0, 4.0),
                tag - vec2(0.0, 16.0),
                w.time,
                k as f32,
                true,
            );
        }
    }
}

/// 엉킨 풀 한 포기(0428): 파인 흙 둔덕 위에 외곽선 두른 풀 넷 — 풀밭 위의 풀은 같은 명도라 묻혔다(KB "눈에 띄어야 하는
/// 물체": 밝은 것 + 짙은 외곽선, 자리 둘레를 짙게). 불투명 색만.
fn draw_tangle(at: Vec2, kind: Sprig) {
    const CLUMP: [(f32, f32); 4] = [(-5.0, 1.0), (-1.0, -2.0), (3.0, 0.0), (6.0, 2.0)];
    let (x, y) = (at.x.round(), at.y.round());
    rect(x - 9.0, y + 1.0, 18.0, 5.0, OUTLINE);
    rect(x - 8.0, y + 2.0, 16.0, 3.0, SOIL);
    rect(x - 6.0, y + 2.0, 5.0, 1.0, TRENCH_LIP);
    for &(dx, dy) in &CLUMP {
        draw_sprig_lined(vec2(x + dx, y + dy + 2.0), kind);
    }
}

/// 짙은 외곽선을 두른 풀 한 포기 — 풀밭 위에서도 묻히지 않게(엉킨 포기·든 포기·꽂힌 포기가 같이 쓴다).
fn draw_sprig_lined(p: Vec2, kind: Sprig) {
    for o in [vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0)] {
        draw_sprig_in(p + o, kind, OUTLINE);
    }
    draw_sprig(p, kind);
}

/// 생태 조사: 든 포기를 머리 위에(살짝 흔들리며) — 정렬 그리기 뒤에 그려 몸에 가리지 않는다.
pub(crate) fn draw_held_cutting(w: &World, alpha: f32) {
    let Some(i) = w.survey_hold else {
        return;
    };
    let Some(&kind) = crate::errands::SURVEY_KINDS.get(i) else {
        return;
    };
    let bob = (w.time * 3.0).sin().round();
    let at = w.player.prev_pos.lerp(w.player.pos, alpha);
    let (x, y) = (at.x.round(), (at.y - 22.0 + bob).round());
    // 밝은 깔개 한 장 위에(풀밭·덤불 위에서도 "든 것"으로 읽히게 — 같은 명도의 풀만으로는 묻혔다).
    rect(x - 6.0, y - 12.0, 13.0, 15.0, OUTLINE);
    rect(x - 7.0, y - 11.0, 15.0, 13.0, OUTLINE);
    rect(x - 5.0, y - 11.0, 11.0, 13.0, MAT);
    rect(x - 6.0, y - 10.0, 13.0, 11.0, MAT);
    rect(x - 5.0, y, 11.0, 1.0, MAT_LINE);
    draw_sprig(vec2(x, y), kind);
}

/// 수첩 "섞여 자란 풀"(0428): 세 곳의 풀 한 포기씩.
pub(crate) fn draw_survey_note(foot: Vec2) {
    for (k, sprig) in Sprig::ALL.into_iter().enumerate() {
        draw_sprig(foot + vec2(-6.0 + 6.0 * k as f32, 0.0), sprig);
    }
}

/// 씨앗 굴의 꼬리표(0419): 못 찾은 것만 — 줍는 것 표시 위에 그 무늬의 꼬리표(살짝 흔들린다).
pub(super) fn draw_cellar_tags(w: &World) {
    for (k, (at, found)) in w.cellar_tags().into_iter().enumerate() {
        if found {
            continue;
        }
        let feet = at + vec2(0.0, 4.0);
        super::props::draw_pickup_mark(feet, feet - vec2(0.0, 14.0), w.time, k as f32, false);
        let bob = ((w.time * 2.0 + k as f32).sin() * 1.0).round();
        let tag = feet + vec2(0.0, bob - 1.0);
        if !art::draw_garden_small(art::GARDEN_SMALL_TAG + k as u32, tag) {
            rect(tag.x - 4.0, tag.y - 10.0, 8.0, 10.0, OUTLINE);
            rect(tag.x - 3.0, tag.y - 9.0, 6.0, 8.0, MAT);
        }
    }
}

/// 정원의 서 있는 것(받은 그림 `garden.png`의 한 칸 — 씨앗 항아리 줄 · 문 덩굴, 0419). 그림이 없으면 코드 그림.
pub(super) fn draw_garden_thing(frame: u32, feet: Vec2) {
    if art::draw_garden_art(frame, feet, false) {
        return;
    }
    let (w, h) = art::GARDEN_SIZE[frame as usize];
    let col = if frame == art::GARDEN_GATE { IVY } else { SOIL };
    rect(feet.x - w / 2.0, feet.y - h, w, h, OUTLINE);
    rect(
        feet.x - w / 2.0 + 1.0,
        feet.y - h + 1.0,
        w - 2.0,
        h - 2.0,
        col,
    );
}

/// 볕 드는 뜰의 화단(0418): 파인 흙 위에 잠든 동안은 마른 줄기 셋, 깨면 꽃 셋(잎과 함께 살랑).
pub(super) fn draw_sun_beds(w: &World) {
    const PETALS: [Color; 3] = [
        Color::new(1.0, 0.80, 0.34, 1.0),
        Color::new(0.98, 0.56, 0.52, 1.0),
        Color::new(0.94, 0.94, 0.86, 1.0),
    ];
    for (k, (at, woke)) in w.sun_beds().into_iter().enumerate() {
        let feet = at + vec2(0.0, 6.0);
        if !art::draw_garden_vine(art::GARDEN_VINE_SPOT, feet, 1.0) {
            rect(at.x - 6.0, at.y + 1.0, 12.0, 5.0, SOIL);
        }
        for (j, dx) in [-4.0f32, 0.0, 4.0].into_iter().enumerate() {
            let x = (at.x + dx).round();
            let base = at.y + 3.0;
            if woke {
                let sway = ((w.time * 1.8 + (k * 3 + j) as f32).sin() * 0.6).round();
                rect(x, base - 6.0, 1.0, 6.0, LEAF_DARK);
                rect(x - 1.0, base - 3.0, 1.0, 1.0, LEAF);
                rect(x + 1.0, base - 2.0, 1.0, 1.0, LEAF);
                let h = vec2(x + sway, base - 8.0);
                rect(h.x - 1.0, h.y - 1.0, 3.0, 3.0, OUTLINE);
                rect(h.x - 1.0, h.y, 3.0, 1.0, PETALS[j]);
                rect(h.x, h.y - 1.0, 1.0, 3.0, PETALS[j]);
                rect(h.x, h.y, 1.0, 1.0, CORD);
            } else {
                let lean = if j == 0 { -1.0 } else { j as f32 - 1.0 };
                rect(x, base - 4.0, 1.0, 4.0, STRAW_DARK);
                rect(x + lean, base - 6.0, 1.0, 2.0, STRAW);
            }
        }
    }
}

/// 참나무(0418): 받은 그림 위에 남은 덩굴 고리를 줄기 아래부터 겹쳐 감는다(셋 → 뜰 몫마다 한 겹 걷힌다).
pub(super) fn draw_oak(feet: Vec2, rings: u8) {
    if !art::draw_garden_oak(art::GARDEN_OAK_TREE, feet) {
        rect(feet.x - 5.0, feet.y - 24.0, 10.0, 24.0, POLE_DARK);
        draw_circle(feet.x, feet.y - 36.0, 22.0, LEAF);
    }
    for k in 0..rings {
        let at = feet
            - vec2(
                0.0,
                crate::tuning::OAK_RING_LOW + k as f32 * crate::tuning::OAK_RING_STEP,
            );
        if !art::draw_garden_oak(art::GARDEN_OAK_RING, at) {
            rect(at.x - 9.0, at.y - 4.0, 18.0, 3.0, IVY);
        }
    }
}

/// 마을의 어린 참나무(0430): 정원 참나무와 같은 나무를 반 키로(받은 그림의 셋째 칸). 그림이 없으면 줄기와 둥근 잎.
pub(super) fn draw_sapling(feet: Vec2) {
    if !art::draw_garden_oak(art::GARDEN_OAK_SAPLING, feet) {
        rect(feet.x - 2.0, feet.y - 12.0, 4.0, 12.0, POLE_DARK);
        draw_circle(feet.x, feet.y - 18.0, 10.0, LEAF);
    }
}

/// 펴진 가림막의 그늘(칸마다 한 번 — 겹쳐도 진해지지 않는다). 접고 펴는 동안 옅어지거나 짙어진다.
fn draw_shade(v: &Vines) {
    let mut done: Vec<(i32, i32)> = Vec::new();
    let (x0, x1, y0, y1) = crate::tuning::SCREEN_SHADE;
    for s in &v.screens {
        let turn = Vines::turning(s);
        let k = if s.hung { turn } else { 1.0 - turn };
        if k <= 0.0 {
            continue;
        }
        for dy in y0..=y1 {
            for dx in x0..=x1 {
                let c = (s.cell.0 + dx, s.cell.1 + dy);
                if done.contains(&c) {
                    continue;
                }
                done.push(c);
                let mut col = crate::shade::SUN_SHADE;
                col.a *= k;
                rect(c.0 as f32 * 16.0, c.1 as f32 * 16.0, 16.0, 16.0, col);
            }
        }
    }
}

/// 가림막: 기둥 둘과 가로대, 펴졌으면 갈대 발, 걷혔으면 말아 묶은 두루마리.
pub(super) fn draw_screen(s: &Screen) {
    let feet = s.at + vec2(0.0, 6.0);
    // 받은 그림: 접고 펴는 동안 반을 넘으면 그쪽 칸으로(그늘이 짙어지는 것은 바닥이 맡는다).
    let open = if s.hung {
        Vines::turning(s)
    } else {
        1.0 - Vines::turning(s)
    };
    let frame = if open >= 0.5 {
        art::GARDEN_SCREEN_OPEN
    } else {
        art::GARDEN_SCREEN_ROLLED
    };
    if art::draw_garden_art(frame, feet, false) {
        return;
    }
    let (fx, top) = (feet.x.round(), (feet.y - 24.0).round());
    // 외곽선을 먼저(기둥·가로대 둘레 1px).
    for px in [fx - 8.0, fx + 6.0] {
        rect(px - 1.0, top - 1.0, 4.0, 26.0, OUTLINE);
        rect(px, top, 2.0, 24.0, POLE);
        rect(px + 1.0, top, 1.0, 24.0, POLE_DARK);
    }
    rect(fx - 9.0, top - 1.0, 18.0, 4.0, OUTLINE);
    rect(fx - 8.0, top, 16.0, 2.0, POLE);
    let turn = Vines::turning(s);
    let len = if s.hung {
        17.0 * turn
    } else {
        17.0 * (1.0 - turn)
    };
    let len = len.round();
    if len >= 1.0 {
        rect(fx - 7.0, top + 2.0, 14.0, len + 1.0, OUTLINE);
        rect(fx - 6.0, top + 2.0, 12.0, len, MAT);
        let mut y = top + 4.0;
        while y < top + 2.0 + len {
            rect(fx - 6.0, y, 12.0, 1.0, MAT_LINE);
            y += 2.0;
        }
    }
    // 두루마리: 다 걷혔을 때(또는 펴는 중의 위쪽)에 말린 발과 노끈.
    if !s.hung || turn < 1.0 {
        rect(fx - 7.0, top + 1.0, 14.0, 5.0, OUTLINE);
        rect(fx - 6.0, top + 2.0, 12.0, 3.0, MAT);
        rect(fx - 6.0, top + 4.0, 12.0, 1.0, MAT_LINE);
        rect(fx - 4.0, top + 1.0, 1.0, 5.0, CORD);
        rect(fx + 3.0, top + 1.0, 1.0, 5.0, CORD);
    }
}

/// 덩굴 벽: 자람만큼 솟은 생울타리. 선 채 시들면 짚으로 바래고, 다 시들면(자람 0) 흙 자리만 남는다.
pub(super) fn draw_vine_wall(v: &Vine) {
    if art::has_garden_vine_art() {
        // 받은 그림: 막는 동안(`up`)만 선다 — 시드는 동안은 반 키까지 가라앉는다(아직 막는다).
        if v.up {
            art::draw_garden_vine(
                art::GARDEN_VINE_WALL,
                vec2(v.at.x, v.at.y + 7.0),
                0.5 + 0.5 * v.grow,
            );
        }
        return;
    }
    if v.grow <= 0.0 {
        return;
    }
    let base = (v.at.y + 7.0).round();
    let h = (4.0 + 18.0 * v.grow).round();
    let x = (v.at.x - 7.0).round();
    let top = base - h;
    let body = vine_color(v, LEAF, STRAW);
    let dark = vine_color(v, LEAF_DARK, STRAW_DARK);
    let lit = vine_color(v, LEAF_LIT, STRAW);
    rect(x - 1.0, top, 16.0, h + 1.0, OUTLINE);
    rect(x, top + 1.0, 14.0, h - 1.0, body);
    // 들쭉날쭉한 윗자락: 칸 어긋나게 1px 솟은 잎.
    for k in (0..14).step_by(4) {
        rect(x + k as f32 + 1.0, top - 1.0, 2.0, 2.0, OUTLINE);
        rect(x + k as f32 + 1.0, top, 2.0, 2.0, body);
    }
    // 잎 덩어리: 왼쪽 위가 밝고(해) 아래가 어둡다.
    rect(x, base - 3.0, 14.0, 3.0, dark);
    let mut y = top + 2.0;
    let mut row = 0;
    while y < base - 4.0 {
        let mut k = (row % 2) * 3;
        while k < 13 {
            rect(x + k as f32, y, 2.0, 1.0, lit);
            rect(x + k as f32 + 1.0, y + 2.0, 1.0, 1.0, dark);
            k += 6;
        }
        y += 3.0;
        row += 1;
    }
}

/// 덩굴 덫의 몸빛(0422): 정원 덩굴보다 붉은 기 도는 짙은 초록 + 가시(붉은 갈색) — 길·벽 덩굴과 한눈에 갈린다.
const SNARE: Color = Color::new(0.34, 0.50, 0.22, 1.0);
/// 덩굴손의 테두리 — 검은 외곽선이면 울타리 말뚝처럼 검게 읽혀 짙은 풀빛으로.
const SNARE_EDGE: Color = Color::new(0.15, 0.24, 0.11, 1.0);
const SNARE_LIT: Color = Color::new(0.58, 0.70, 0.30, 1.0);
const THORN: Color = Color::new(0.62, 0.26, 0.20, 1.0);

/// 덩굴 덫(0422, 정렬 그리기): 선 동안은 덩굴손 셋이 솟아 끝이 말리고 가시가 돋는다(자람만큼 키), 막 감은 뒤(`rearm`)는 늘어져
/// 옆으로 눕고, 다 누우면 바닥에 말린 고리만. 받은 그림(`snare_art`)이 없을 때의 코드 그림.
pub(super) fn draw_snare(s: &crate::vines::Snare, time: f32) {
    if snare_art(s) {
        return;
    }
    let feet = vec2(s.at.x.round(), (s.at.y + 5.0).round());
    // 바닥의 말린 뿌리 고리 — 늘 보인다(누운 덫도 자리가 읽힌다).
    rect(feet.x - 6.0, feet.y - 1.0, 12.0, 3.0, OUTLINE);
    rect(feet.x - 5.0, feet.y - 1.0, 10.0, 2.0, SNARE);
    rect(feet.x - 3.0, feet.y - 1.0, 2.0, 1.0, SNARE_LIT);
    rect(feet.x + 2.0, feet.y, 2.0, 1.0, THORN);
    if s.grow <= 0.05 {
        return;
    }
    let slack = s.rearm > 0.0;
    let h = (3.0 + 11.0 * s.grow).round();
    // 덩굴손 셋: 가운데가 가장 길다. 늘어지면 옆으로 기운다. 선 채로는 살랑 흔들린다.
    for (k, dx) in [-4.0f32, 0.0, 4.0].into_iter().enumerate() {
        let len = if k == 1 { h } else { (h * 0.75).round() };
        let lean = if slack {
            dx * 0.6 + 4.0
        } else {
            ((time * 2.4 + k as f32 * 1.7 + s.at.x * 0.1).sin() * 0.8).round()
        };
        let steps = len as i32;
        // 굽이: 곧은 막대(울타리)로 읽히지 않게 마디마다 한 점씩 좌우로 — 늘어지면 곧게.
        let wave = |i: i32| -> f32 {
            if slack {
                0.0
            } else {
                ((i as f32 * 0.55 + k as f32 * 2.1).sin() * 1.2).round()
            }
        };
        for i in 0..steps {
            let t01 = i as f32 / steps.max(1) as f32;
            let x = feet.x + dx + (lean * t01 * t01).round() + wave(i);
            let y = feet.y - 1.0 - i as f32 * if slack { 0.5 } else { 1.0 };
            rect(x - 1.0, y - 1.0, 4.0, 3.0, SNARE_EDGE);
        }
        for i in 0..steps {
            let t01 = i as f32 / steps.max(1) as f32;
            let x = feet.x + dx + (lean * t01 * t01).round() + wave(i);
            let y = feet.y - 1.0 - i as f32 * if slack { 0.5 } else { 1.0 };
            // 두 점 굵기: 왼쪽 점이 밝은 결(해는 왼쪽 위) — 1점 몸에 외곽선이면 검게만 읽혔다.
            rect(x, y, 1.0, 1.0, if i % 3 == 1 { SNARE } else { SNARE_LIT });
            rect(x + 1.0, y, 1.0, 1.0, SNARE);
            // 가시: 셋째 마디마다 바깥쪽으로.
            if i % 3 == 2 && !slack {
                let side = if dx < 0.0 { -1.0 } else { 1.0 };
                rect(x + if side > 0.0 { 2.0 } else { -1.0 }, y, 1.0, 1.0, THORN);
            }
        }
        // 끝의 말린 고리(선 동안만): 2×2 고리 + 밝은 속.
        if !slack && s.grow >= 0.9 {
            let x = feet.x + dx + lean + wave(steps - 1);
            let y = feet.y - 1.0 - (steps - 1) as f32;
            let side = if dx < 0.0 { -1.0 } else { 1.0 };
            rect(x + side - 1.0, y - 2.0, 4.0, 3.0, SNARE_EDGE);
            rect(x + side.min(0.0), y - 1.0, 2.0, 1.0, SNARE_LIT);
        }
    }
}

/// 받은 덩굴 그림(`garden_vine.png` 5 선 덫 · 6 누운 덫)으로: 다 누우면 똬리만, 자라는 동안은 똬리 위로 선 덫이 솟고
/// (위에서부터 자람만큼 — 땅에서 올라오는 모습), 막 감은 뒤는 반쯤 주저앉는다. 그림이 없으면 false(코드 그림으로).
fn snare_art(s: &crate::vines::Snare) -> bool {
    let foot = vec2(s.at.x, s.at.y + 6.0);
    if s.grow < 0.35 {
        if !art::draw_garden_vine(art::GARDEN_VINE_TRAP_DOWN, foot, 1.0) {
            return false;
        }
        if s.grow >= 0.05 {
            art::draw_garden_vine(art::GARDEN_VINE_TRAP_UP, foot, s.grow / 0.35 * 0.4);
        }
        return true;
    }
    let show = if s.rearm > 0.0 { 0.55 } else { s.grow };
    art::draw_garden_vine(art::GARDEN_VINE_TRAP_UP, foot, show)
}

/// 민달팽이의 끈끈한 자국(0422, 바닥): 불투명한 은빛 방울 + 1px 반짝(반투명 섞기는 바닥과 섞여 탁해진다 — KB 픽셀 아트 노트).
/// 마를수록 작아진다.
pub(super) fn draw_slime(s: &crate::world::Slime) {
    draw_blob(s.pos, s.age, SLIME_EDGE, SLIME);
}

fn draw_blob(pos: Vec2, age: f32, edge: Color, body: Color) {
    let k = 1.0 - (age / crate::tuning::SLIME_TIME).clamp(0.0, 1.0);
    let r = (1.5 + 3.5 * k).round();
    if r < 2.0 {
        rect(pos.x, pos.y + 2.0, 1.0, 1.0, edge);
        return;
    }
    let (x, y) = (pos.x.round(), (pos.y + 2.0).round());
    rect(x - r, y - 1.0, r * 2.0, 3.0, edge);
    rect(x - r + 1.0, y - 2.0, r * 2.0 - 2.0, 3.0, body);
    rect(x - r + 2.0, y - 2.0, 1.0, 1.0, WHITE);
}

/// 끈끈이 덧신의 자국(0463): 꿀빛 방울 넷을 둘레에, 사이를 늘어진 실로 잇는다 — 마를수록(남은 시간이 줄수록) 작아지고
/// 실이 먼저 끊긴다. 은빛 민달팽이 자국과 같은 꼴이면 옅은 돌처럼 읽혀(QA 0463) 짙은 호박 테 + 꿀빛 몸 + 흰 반짝으로
/// 바꿨다 — 풀밭(초록)·흙(갈색) 어느 쪽과도 밝기가 갈린다.
pub(super) fn draw_goo(g: &crate::world::toss::Goo) {
    let dry = (1.0 - g.left / crate::tuning::GOO_TIME).clamp(0.0, 1.0);
    let t = crate::tuning::SLIME_TIME * dry;
    let r = crate::tuning::GOO_R * 0.55;
    let spots = [
        vec2(-1.0, -0.4),
        vec2(0.9, -0.6),
        vec2(0.6, 0.5),
        vec2(-0.3, 0.7),
    ]
    .map(|d| g.pos + d * r);
    if dry < 0.6 {
        // 늘어진 실(1px, 가운데가 처진다) — 방울 사이를 고리로.
        for i in 0..spots.len() {
            let (a, b) = (spots[i], spots[(i + 1) % spots.len()]);
            let n = ((b - a).length() / 2.0).ceil().max(1.0) as i32;
            for s in 1..n {
                let f = s as f32 / n as f32;
                let sag = (f * std::f32::consts::PI).sin() * 2.0;
                let p = a.lerp(b, f) + vec2(0.0, 2.0 + sag);
                rect(p.x.round(), p.y.round(), 1.0, 1.0, GOO_EDGE);
            }
        }
    }
    for (k, p) in spots.into_iter().enumerate() {
        draw_blob(p, t + k as f32 * 0.3, GOO_EDGE, GOO);
    }
}

const GOO: Color = Color::new(0.96, 0.74, 0.24, 1.0);
const GOO_EDGE: Color = Color::new(0.48, 0.26, 0.08, 1.0);
const SLIME: Color = Color::new(0.74, 0.78, 0.84, 1.0);
const SLIME_EDGE: Color = Color::new(0.50, 0.54, 0.62, 1.0);

/// 땅속 물길 어귀(숨은 길 0429, 임시 코드 그림): 정원 도랑의 큰 물길 서쪽 끝(벽에 판 돌 바닥의 둥근 구멍 — 땅 밑으로)과
/// 나루 못 남서쪽 기슭(남쪽 벽 앞면에 난 돌 아치). 바닥엔 젖은 자국. 불투명 색만.
pub(super) fn draw_drains(w: &World) {
    let Some(r) = w.adv.region else {
        return;
    };
    let rows = crate::wild::REGIONS[r].rows;
    if r == crate::wild::DITCH {
        let cells = crate::wild::cells_of(rows, crate::errands::DRAIN_DITCH);
        if let Some(top) = cells.iter().map(|c| c.y).reduce(f32::min) {
            let bottom = cells.iter().map(|c| c.y).fold(top, f32::max);
            let x = cells[0].x.round();
            let cy = ((top + bottom) / 2.0).round();
            // 물길 끝의 돌 바닥(벽에 판 자리 — 위·아래·서쪽 테두리).
            let (y0, y1) = (top - 8.0, bottom + 8.0);
            rect(x - 9.0, y0 - 1.0, 18.0, y1 - y0 + 2.0, OUTLINE);
            rect(x - 8.0, y0, 17.0, y1 - y0, STONE);
            rect(x - 8.0, y0, 17.0, 1.0, STONE_LIT);
            let mut y = y0 + 5.0;
            while y < y1 - 2.0 {
                rect(x - 8.0, y, 17.0, 1.0, STONE_DARK);
                y += 7.0;
            }
            // 땅 밑으로 내려가는 둥근 구멍(위 안쪽은 그늘, 아래 입술은 밝다).
            const HOLE: [(f32, f32); 12] = [
                (-6.0, 3.0),
                (-5.0, 5.0),
                (-4.0, 6.0),
                (-3.0, 6.0),
                (-2.0, 7.0),
                (-1.0, 7.0),
                (0.0, 7.0),
                (1.0, 7.0),
                (2.0, 6.0),
                (3.0, 6.0),
                (4.0, 5.0),
                (5.0, 3.0),
            ];
            for (dy, half) in HOLE {
                rect(
                    x - half - 1.0,
                    cy + dy - 1.0,
                    half * 2.0 + 2.0,
                    3.0,
                    OUTLINE,
                );
            }
            for (dy, half) in HOLE {
                rect(x - half, cy + dy, half * 2.0, 1.0, DRAIN_DEEP);
            }
            rect(x - 5.0, cy - 5.0, 10.0, 2.0, TRENCH);
            rect(x - 4.0, cy + 6.0, 8.0, 1.0, STONE_LIT);
            // 물길 쪽(동쪽)에서 흘러든 젖은 자국.
            rect(x + 6.0, cy - 1.0, 3.0, 2.0, DRAIN_WET);
        }
    } else if r == crate::wild::FERRY {
        let cells = crate::wild::cells_of(rows, crate::errands::DRAIN_POND);
        if let Some(left) = cells.iter().map(|c| c.x).reduce(f32::min) {
            let right = cells.iter().map(|c| c.x).fold(left, f32::max);
            let y = (cells[0].y + 8.0).round();
            let cx = ((left + right) / 2.0).round();
            // 남쪽 벽의 앞면에 난 둥근 어귀(3/4 — 앞면이 보인다): 돌 아치 + 어두운 속.
            const ARCH: [(f32, f32); 7] = [
                (0.0, 6.0),
                (1.0, 9.0),
                (2.0, 10.0),
                (3.0, 11.0),
                (4.0, 11.0),
                (5.0, 12.0),
                (6.0, 12.0),
            ];
            for (dy, half) in ARCH {
                rect(
                    cx - half - 2.0,
                    y + dy - 2.0,
                    (half + 2.0) * 2.0,
                    1.0,
                    OUTLINE,
                );
                rect(
                    cx - half - 1.0,
                    y + dy - 1.0,
                    (half + 1.0) * 2.0,
                    1.0,
                    STONE,
                );
            }
            rect(cx - 14.0, y + 5.0, 28.0, 6.0, OUTLINE);
            rect(cx - 13.0, y + 5.0, 26.0, 5.0, STONE);
            rect(cx - 7.0, y - 1.0, 14.0, 1.0, STONE_LIT);
            for (dy, half) in ARCH {
                rect(
                    cx - half + 2.0,
                    y + dy + 1.0,
                    (half - 2.0) * 2.0,
                    1.0,
                    TRENCH,
                );
            }
            rect(cx - 6.0, y + 4.0, 12.0, 5.0, TRENCH);
            rect(cx - 4.0, y + 5.0, 8.0, 4.0, DRAIN_DEEP);
            // 어귀에서 흘러나온 젖은 자국(기슭 쪽으로).
            rect(cx - 3.0, y - 3.0, 6.0, 2.0, DRAIN_WET);
            rect(cx - 2.0, y - 6.0, 4.0, 3.0, DRAIN_WET);
        }
    }
}

const DRAIN_DEEP: Color = Color::new(0.10, 0.08, 0.07, 1.0);
const DRAIN_WET: Color = Color::new(0.30, 0.36, 0.30, 1.0);
