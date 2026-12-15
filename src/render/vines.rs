//! 볕과 자람(잊힌 정원, 0415)의 그림 — 규칙은 `vines.rs`. 받은 그림(`garden.png`·`garden_vine.png`, 0416)이 있으면 그것으로,
//! 없으면 코드 그림(`docs/art/ch2-garden-prompts.md` 4-1·4-3). 덩굴의 모습은 `vine_look` 한 곳 — 길은 자리를 잡은 동안(`up`) 깔개,
//! 시드는 뒤 반은 마른 덩굴(아직 밟힌다 — 곧 꺼진다는 표), 자리를 잡기 전엔 씨앗 → 싹.
//! 바닥(`draw_vine_ground`): 펴진 가림막의 그늘(해 그림자 색 `SUN_SHADE` — 다른 그림자와 같은 쪽·같은 진하기),
//! 길이 될 도랑과 거기 엮여 자라는 덩굴 깔개, 벽이 될 덩굴씨의 흙 자리. 선 것(정렬 그리기): 가림막·덩굴 벽.

use macroquad::prelude::*;

use super::actors::OUTLINE;
use crate::art;
use crate::vines::{Screen, Vine, Vines};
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
