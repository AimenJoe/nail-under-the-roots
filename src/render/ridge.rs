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

/// 바닥 층(굽기 위, 배우 밑): 바람 너머 지도의 줄들.
pub(super) fn draw_ridge_ground(w: &World) {
    if w.adv.place != crate::adventure::Place::Wild || !wild::is_ridge(w.adv.region) {
        return;
    }
    let Some(r) = w.adv.region else {
        return;
    };
    let gust = wild::gust(w.time);
    // 조청 할배의 싸움(0437): 끊긴 줄은 말뚝과 끊긴 토막만, 끊으러 와서 흔드는 줄은 떤다.
    let shaking = w.warden_shaking();
    for (x, y, n, down) in wild::rope_runs(wild::REGIONS[r].rows) {
        let first = crate::map::cell_center(x as usize, y as usize);
        let strand = w.pass.as_ref().and_then(|p| {
            p.strands
                .iter()
                .position(|s| s.cells.first() == Some(&first))
        });
        let cut = strand
            .and_then(|i| w.pass.as_ref().map(|p| !p.strands[i].whole()))
            .unwrap_or(false);
        if cut {
            draw_cut_rope(x, y, n, down);
            continue;
        }
        let shake = shaking
            .filter(|(i, _)| strand == Some(*i))
            .map_or(0.0, |(_, k)| k);
        draw_rope(
            x,
            y,
            n,
            down,
            gust + shake * (w.time * 41.0).sin() * 1.6,
            w.time,
        );
    }
    // 줄다리(0440): 할배가 풀린 뒤 동쪽 허공에 놓인 판자 다리.
    if let Some(p) = w.pass.as_ref().filter(|p| p.calm) {
        draw_span(&p.span0);
    }
    // 줄에 걸린 것 더미(0486 — 씨앗·깃털·마른 잎이 엉킨 것): 오르막 가로 줄마다 하나, 끝(씨앗 0464)·한가운데(짐 0470)를 피해
    // 번갈아 4분의 1 자리에. 그림이 없으면 그리지 않는다.
    if r == wild::CLIMB {
        let runs = wild::rope_runs(wild::REGIONS[r].rows);
        for (i, run) in runs.into_iter().filter(|run| !run.3).enumerate() {
            let (a, b) = wild::rope_ends(run);
            let at = a.lerp(b, if i % 2 == 0 { 0.27 } else { 0.73 });
            crate::art::draw_beyond_art(
                crate::art::BEYOND_CLUMP,
                vec2(at.x, at.y.round() + 9.0),
                i % 2 == 1,
                WHITE,
            );
        }
    }
    // 여행자 셋의 짐(0470)은 줄 한가운데 매달린다.
    for (k, p) in w.lost_packs() {
        draw_pack(k, p, true);
    }
    // 줄에 걸린 씨앗들(0464): 줄 끝 매듭마다 씨앗 하나. 아직 살피지 않은 것은 가끔 반짝, 맞힌 것은 작은 쪽지가 붙는다.
    for (i, (at, done)) in w.rope_seeds().into_iter().enumerate() {
        draw_rope_seed(at, i, done, w.time);
    }
    // 바람 고개의 말뚝 셋(B-3 0436 — 받은 줄을 걸 자리, B-6): 줄을 건 말뚝(끝의 걸기 `Pass::hung`, 풀린 뒤엔 셋 다)은
    // 줄이 감긴 그림으로.
    if r == wild::PASS {
        let tied = w
            .pass
            .as_ref()
            .map_or(0, |p| if p.calm { crate::warden::HANGS } else { p.hung })
            as usize;
        for (k, m) in crate::lore::POST_MARKS.into_iter().enumerate() {
            for c in wild::cells_of(wild::REGIONS[r].rows, m) {
                draw_post(c.x, c.y, k < tied);
            }
        }
    }
}

/// 판자.
const PLANK: Color = Color::new(0.66, 0.50, 0.33, 1.0);
const PLANK_HI: Color = Color::new(0.78, 0.62, 0.43, 1.0);
const PLANK_LO: Color = Color::new(0.45, 0.33, 0.22, 1.0);

/// 줄다리(0440 — 할배의 세 줄로 엮은 판자 다리): 칸 한가운데들(`Pass::span0`)이 덮는 네모에 가로로 판자를 깔고, 위·아래 가장자리에
/// 굵은 난간 줄 둘, 판자 밑을 받치는 가운데 줄 하나. 판자 사이 틈으로 안개가 보인다. 가운데가 조금 처진다. 다 불투명한 색.
fn draw_span(cells: &[Vec2]) {
    if cells.is_empty() {
        return;
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for c in cells {
        x0 = x0.min(c.x - 8.0);
        x1 = x1.max(c.x + 8.0);
        y0 = y0.min(c.y - 8.0);
        y1 = y1.max(c.y + 8.0);
    }
    // 판자 끝은 양쪽 바위에 4px씩 걸친다.
    let (x0, x1) = (x0 - 4.0, x1 + 4.0);
    let len = x1 - x0;
    let sag = |x: f32| ((x - x0) / len * std::f32::consts::PI).sin() * SAG;
    // 밑 안개의 그림자(다리 아래로 떨어진다).
    let mut x = x0;
    while x < x1 {
        let dy = sag(x).round();
        draw_rectangle(x, y1 + 6.0 + dy, 3.0, 3.0, ROPE_SHADE);
        x += 4.0;
    }
    // 가운데 받침 줄.
    let mid = ((y0 + y1) * 0.5).round();
    draw_thick_rope(vec2(x0, mid + 2.0), vec2(x1, mid + 2.0), SAG);
    // 판자: 3px 너비 + 1px 틈, 둘레 2px 안쪽까지(가장자리는 난간 줄 자리).
    let mut x = x0;
    let mut k = 0;
    while x + 3.0 <= x1 {
        let dy = sag(x).round();
        let (top, h) = (y0 + 2.0 + dy, y1 - y0 - 4.0);
        // 판자마다 길이가 조금씩 다르다.
        let jag = [0.0, 1.0, 0.0, 2.0, 1.0][k % 5];
        draw_rectangle(x, top + jag, 3.0, h - jag, PLANK);
        draw_rectangle(x, top + jag, 3.0, 1.0, PLANK_HI);
        draw_rectangle(x + 2.0, top + jag + 1.0, 1.0, h - jag - 1.0, PLANK_LO);
        draw_rectangle(x, top + h - 1.0, 3.0, 1.0, PLANK_LO);
        x += 4.0;
        k += 1;
    }
    // 난간 줄 둘(위·아래 가장자리)과 양 끝 말뚝.
    for y in [y0 + 1.0, y1 - 2.0] {
        draw_thick_rope(vec2(x0, y), vec2(x1, y), SAG);
        draw_stake(x0, y);
        draw_stake(x1, y);
    }
}

/// 줄을 걸 말뚝(고개): 줄 끝 말뚝보다 굵고 높다, 머리는 비스듬히 깎았고 밑동에 돌 둘. `(x, y)` = 칸 한가운데. 받은 그림(0486)은
/// 빈 말뚝·줄 감은 말뚝(`tied`) 두 칸 — 시트가 없을 때만 아래 코드 그림(빈 말뚝뿐).
pub(super) fn draw_post(x: f32, y: f32, tied: bool) {
    let (cell, dx) = if tied {
        (crate::art::BEYOND_POST_TIED, 1.0)
    } else {
        (crate::art::BEYOND_POST, 0.0)
    };
    if crate::art::draw_beyond_art(cell, vec2(x.round() + dx, y.round() + 5.0), false, WHITE) {
        return;
    }
    let (x, y) = (x.round() - 3.0, y.round() - 10.0);
    // 밑동의 돌과 그늘.
    draw_rectangle(x - 2.0, y + 13.0, 10.0, 2.0, ROPE_SHADE);
    draw_rectangle(x - 2.0, y + 11.0, 3.0, 2.0, STAKE_LO);
    draw_rectangle(x + 5.0, y + 12.0, 3.0, 2.0, STAKE_LO);
    draw_rectangle(x, y + 1.0, 6.0, 13.0, STAKE);
    draw_rectangle(x, y + 1.0, 1.0, 13.0, STAKE_HI);
    draw_rectangle(x + 5.0, y + 1.0, 1.0, 13.0, STAKE_LO);
    // 비스듬히 깎은 머리.
    draw_rectangle(x, y, 4.0, 1.0, STAKE_HI);
    draw_rectangle(x + 4.0, y + 1.0, 2.0, 1.0, STAKE_HI);
    // 나뭇결.
    draw_rectangle(x + 2.0, y + 4.0, 1.0, 3.0, STAKE_LO);
    draw_rectangle(x + 3.0, y + 9.0, 1.0, 2.0, STAKE_LO);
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

/// 끊긴 줄(0437): 양 끝 말뚝에 짧은 토막만 늘어져 있다(밑은 허공).
fn draw_cut_rope(cx: i32, cy: i32, n: i32, down: bool) {
    let len = (n * 16 + 8) as f32;
    let (x0, y0, step) = if down {
        ((cx * 16 + 8) as f32, (cy * 16 - 4) as f32, vec2(0.0, 1.0))
    } else {
        ((cx * 16 - 4) as f32, (cy * 16 + 8) as f32, vec2(1.0, 0.0))
    };
    let a = vec2(x0, y0);
    let b = a + step * (len - 1.0);
    for (end, dir) in [(a, step), (b, -step)] {
        for k in 0..5 {
            // 끊긴 토막은 아래로 늘어진다.
            let p = (end + dir * k as f32 + vec2(0.0, k as f32 * 0.6)).round();
            draw_rectangle(p.x, p.y, 1.0, 1.0, if k == 4 { ROPE_HI } else { ROPE });
            draw_rectangle(p.x, p.y + 1.0, 1.0, 1.0, ROPE_LO);
        }
        draw_stake(end.x, end.y);
    }
}

/// 굵은 줄 한 가닥(0437 — 할배가 꽁무니에서 뽑아 던진 가장 오래된 줄): `a`에서 `b`까지, 꼰 줄보다 한 겹 굵다.
pub(super) fn draw_thick_rope(a: Vec2, b: Vec2, sag: f32) {
    let d = b - a;
    let len = d.length();
    if len < 1.0 {
        return;
    }
    let n = len as i32;
    for k in 0..=n {
        let t = k as f32 / len.max(1.0);
        let p = (a + d * t + vec2(0.0, (t * std::f32::consts::PI).sin() * sag)).round();
        draw_rectangle(p.x, p.y + 5.0, 1.0, 1.0, ROPE_SHADE);
        draw_rectangle(p.x, p.y - 1.0, 1.0, 1.0, ROPE_HI);
        draw_rectangle(p.x, p.y, 1.0, 1.0, ROPE);
        draw_rectangle(p.x, p.y + 1.0, 1.0, 1.0, ROPE);
        draw_rectangle(p.x, p.y + 2.0, 1.0, 1.0, ROPE_LO);
        if k % 3 == 0 {
            draw_rectangle(p.x, p.y + (k % 2) as f32, 1.0, 1.0, ROPE_TWIST);
        }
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

/// 걸려 있던 여행자 셋(B-2, 0433)의 털빛: 겨울잠쥐 살구 · 고슴도치 녹 · 밭쥐 밀. 이름표·말풍선 테두리도 이 색.
const TRAVELER: [Color; 3] = [
    Color::new(0.92, 0.66, 0.44, 1.0),
    Color::new(0.72, 0.36, 0.24, 1.0),
    Color::new(0.88, 0.76, 0.50, 1.0),
];
const TRAVELER_DARK: [Color; 3] = [
    Color::new(0.66, 0.42, 0.26, 1.0),
    Color::new(0.46, 0.21, 0.14, 1.0),
    Color::new(0.62, 0.50, 0.30, 1.0),
];
/// 여행자의 밝은 배·주둥이.
const BELLY: [Color; 3] = [
    Color::new(0.98, 0.88, 0.72, 1.0),
    Color::new(0.90, 0.74, 0.58, 1.0),
    Color::new(0.97, 0.92, 0.76, 1.0),
];
/// 고치(거미줄 감개): 몸 · 그늘 · 감은 띠.
const SILK: Color = Color::new(0.94, 0.91, 0.84, 1.0);
const SILK_LO: Color = Color::new(0.74, 0.71, 0.66, 1.0);
const SILK_BAND: Color = Color::new(0.83, 0.80, 0.74, 1.0);
const SILK_EDGE: Color = Color::new(0.52, 0.49, 0.45, 1.0);
/// 매달린 고치의 땅 그림자(풀 위 — 불투명한 짙은 풀색).
const SILK_SHADOW: Color = Color::new(0.24, 0.42, 0.22, 1.0);
const INK: Color = Color::new(0.16, 0.13, 0.12, 1.0);

/// 여행자 `k`의 털빛(`Speaker::Traveler` 이름표).
pub fn traveler_fur(k: u8) -> Color {
    TRAVELER[(k as usize).min(2)]
}

/// 줄에 걸린 것들(`caught`, 0433): 지킬 것 자리 위에 말뚝 둘 사이로 걸친 줄, 거기 매달린 고치 셋.
/// 시간이 셋으로 나뉠 때마다 하나씩 풀려(`Guard::freed`) 고치 밑에 여행자가 앉는다. 새끼 거미가 닿아
/// 다시 감으면(버팀이 줄면) 줄에 거미줄 가닥이 늘고, 막 감긴 동안(`shaken`) 고치가 떤다. 걸린 몸·앉은 몸은 받은 그림
/// (`beyond.png` — 줄에 감겨 매달린 칸 · 앉아 쉬는 칸), 시트가 없을 때만 코드 그림(고치·`draw_sitting`의 대역).
pub(super) fn draw_cocoons(w: &World, g: &wild::Guard) {
    const XS: [f32; 3] = [-17.0, 0.0, 17.0];
    let c = g.at.round();
    let top = c.y - 26.0;
    let (x0, x1) = (c.x - 29.0, c.x + 29.0);
    // 줄(처지게) + 말뚝 둘.
    for k in 0..=(x1 - x0) as i32 {
        let t = k as f32 / (x1 - x0);
        let y = (top + (t * std::f32::consts::PI).sin() * SAG).round();
        let x = x0 + k as f32;
        draw_rectangle(x, y - 1.0, 1.0, 1.0, ROPE_HI);
        draw_rectangle(x, y, 1.0, 1.0, ROPE);
        if k % 4 == 0 {
            draw_rectangle(x, y, 1.0, 1.0, ROPE_TWIST);
        }
    }
    draw_stake(x0, top + 3.0);
    draw_stake(x1, top + 3.0);
    // 다시 감긴 만큼 줄에 엉킨 거미줄(대각선 가닥).
    let tangled = g.max.saturating_sub(g.sturdy) as i32;
    for j in 0..tangled {
        let x = x0 + 6.0 + j as f32 * 11.0;
        for d in 0..5 {
            draw_rectangle(x + d as f32, top + 1.0 + d as f32, 1.0, 1.0, SILK_LO);
            draw_rectangle(x + 4.0 - d as f32, top + 1.0 + d as f32, 1.0, 1.0, SILK);
        }
    }
    let shake = if g.shaken < 0.4 {
        ((w.time * 40.0).sin() * 1.0).round()
    } else {
        0.0
    };
    let freed = g.freed();
    for (i, dx) in XS.iter().enumerate() {
        let x = c.x + dx;
        let hang = (top + (((dx + 29.0) / 58.0) * std::f32::consts::PI).sin() * SAG).round();
        if i < freed {
            // 끊긴 실 한 토막 + 밑에 앉은 여행자.
            draw_rectangle(x, hang + 1.0, 1.0, 3.0, SILK_LO);
            let seat = c + crate::world::TRAVELER_SEATS[i];
            draw_sitting(seat.x, seat.y, i, w.time, false);
            continue;
        }
        let sway = ((w.time * 1.6 + i as f32 * 2.1).sin() * 1.0).round() + shake;
        let cx = x + sway;
        // 매단 실.
        draw_rectangle(x, hang + 1.0, 1.0, 4.0, SILK_LO);
        // 받은 그림: 줄에 감겨 매달린 몸 — 머리 꼭대기를 실 끝에 맞춘다(칸은 바닥에 앉아 있으니 그림의 키만큼 내린다).
        let cell = crate::art::traveler_cell(i, crate::art::BEYOND_CAUGHT);
        let tall = crate::art::BEYOND_SIZE[cell as usize].1;
        draw_ellipse(cx, c.y + 6.0, 5.0, 2.0, 0.0, SILK_SHADOW);
        if crate::art::draw_beyond_art(cell, vec2(cx, hang + 4.0 + tall), i == 2, WHITE) {
            continue;
        }
        // 고치: 위아래가 가는 실패 꼴 — 줄마다 너비를 재서 테두리 → 몸 → 오른쪽 그늘, 비스듬히 감은 띠, 땅에 그림자.
        let (cy, hw, hh) = (hang + 16.0, 5.0, 11.0);
        let rows = (hh * 2.0) as i32;
        for r in 0..rows {
            let t = (r as f32 + 0.5) / rows as f32;
            let half = (hw * (t * std::f32::consts::PI).sin().powf(0.55))
                .round()
                .max(1.0);
            let y = cy - hh + r as f32;
            draw_rectangle(cx - half - 1.0, y, half * 2.0 + 2.0, 1.0, SILK_EDGE);
            draw_rectangle(cx - half, y, half * 2.0, 1.0, SILK);
            draw_rectangle(cx + half - 2.0, y, 2.0, 1.0, SILK_LO);
            // 비스듬한 감개 띠: 세 줄마다, 줄을 따라 한 점씩 밀린다.
            if r > 3 && r % 3 == 0 {
                draw_rectangle(cx - half, y, half * 2.0 - 2.0, 1.0, SILK_BAND);
                draw_rectangle(
                    cx - half + ((r / 3) % 3) as f32 * 2.0,
                    y - 1.0,
                    2.0,
                    1.0,
                    SILK_BAND,
                );
            }
        }
        draw_rectangle(cx - hw + 1.0, cy - hh - 1.0, hw * 2.0 - 2.0, 1.0, SILK_EDGE);
        let fur = TRAVELER[i];
        draw_rectangle(cx - 3.0, cy - hh + 3.0, 6.0, 4.0, TRAVELER_DARK[i]);
        draw_rectangle(cx - 2.0, cy - hh + 3.0, 4.0, 3.0, fur);
        draw_rectangle(cx - 2.0, cy - hh + 4.0, 1.0, 1.0, INK);
        draw_rectangle(cx + 1.0, cy - hh + 4.0, 1.0, 1.0, INK);
    }
}

/// 풀려난 여행자 하나: 받은 그림(`beyond.png`)의 앉아 쉬는 칸 — 짐을 돌려받았으면(`stood`, 0470) 일어선 칸(짐을 멘 몸이
/// 한 점 들썩인다). 오른쪽 끝 사람은 가운데를 보게 뒤집는다. 시트가 없으면 코드 그림 대역: 둥근 몸 위에 둥근 머리, 귀 둘
/// (고슴도치는 등 가시), 밝은 배와 주둥이, 숨 쉬듯 한 점 오르내린다. `x`·`y` = 발밑 가운데.
fn draw_sitting(x: f32, y: f32, i: usize, time: f32, stood: bool) {
    draw_ellipse(x.round(), y.round(), 6.0, 2.0, 0.0, SILK_SHADOW);
    draw_traveler(vec2(x, y), i, time, stood);
}

/// 여행자 하나의 몸(발밑 그림자 없이 — 정렬 그리기 `Drawable::Traveler`와 `draw_sitting`이 같이 쓴다).
pub(super) fn draw_traveler(feet: Vec2, i: usize, time: f32, stood: bool) {
    let (fur, dark) = (TRAVELER[i], TRAVELER_DARK[i]);
    let belly = BELLY[i];
    let bob = ((time * 2.4 + i as f32).sin() * 0.6).round();
    let (x, y) = (feet.x.round(), feet.y.round());
    let (pose, lift) = if stood {
        (crate::art::BEYOND_STAND, bob.max(0.0))
    } else {
        (crate::art::BEYOND_SIT, 0.0)
    };
    if crate::art::draw_beyond_art(
        crate::art::traveler_cell(i, pose),
        vec2(x, y + 1.0 - lift),
        i == 2,
        WHITE,
    ) {
        return;
    }
    let y = y - bob;
    if i == 1 {
        // 고슴도치: 몸 둘레의 가시(머리 뒤 · 등).
        blob(x, y - 5.0, 7.0, 5.0, INK, INK);
        for k in 0..5 {
            let sx = x - 6.0 + k as f32 * 3.0;
            draw_rectangle(sx, y - 11.0 + (k as f32 - 2.0).abs(), 1.0, 2.0, INK);
        }
    }
    blob(x, y - 4.0, 5.0, 4.0, fur, INK);
    blob(x, y - 3.0, 3.0, 2.0, belly, belly);
    if i != 1 {
        // 귀 둘(둥근 귀, 안쪽은 짙게).
        for ex in [-4.0, 2.0] {
            draw_rectangle(x + ex - 1.0, y - 14.0, 4.0, 3.0, INK);
            draw_rectangle(x + ex, y - 14.0, 2.0, 2.0, fur);
            draw_rectangle(x + ex, y - 13.0, 2.0, 1.0, dark);
        }
    }
    blob(x, y - 10.0, 4.0, 4.0, fur, INK);
    draw_rectangle(x - 2.0, y - 8.0, 4.0, 2.0, belly);
    draw_rectangle(x - 2.0, y - 10.0, 1.0, 2.0, INK);
    draw_rectangle(x + 1.0, y - 10.0, 1.0, 2.0, INK);
    draw_rectangle(x, y - 8.0, 1.0, 1.0, dark);
}

/// 가운데 `(x, cy)`, 반너비 `hw`·반높이 `hh`의 둥근 덩어리 — 줄마다 너비를 재서 칠하고 둘레 한 점은 `edge`.
fn blob(x: f32, cy: f32, hw: f32, hh: f32, fill: Color, edge: Color) {
    let rows = (hh * 2.0) as i32;
    for r in 0..rows {
        let t = (r as f32 + 0.5) / rows as f32 * 2.0 - 1.0;
        let half = (hw * (1.0 - t * t).sqrt()).round().max(1.0);
        let y = cy - hh + r as f32;
        draw_rectangle(x - half - 1.0, y, half * 2.0 + 2.0, 1.0, edge);
        if r > 0 && r < rows - 1 {
            draw_rectangle(x - half, y, half * 2.0, 1.0, fill);
        }
    }
}

/// 여행자 `k`의 짐(0470 · 그림 0486 — 겨울잠쥐 봇짐 · 고슴도치 담요 · 밭쥐 배낭): `hung`이면 줄 `p`에 끈으로 매달리고, 아니면
/// 머리 위(`p` = 옛 보자기의 윗줄)에 얹힌다. 시트가 없으면 옛 보자기 하나.
fn draw_pack(k: usize, p: Vec2, hung: bool) {
    let cell = crate::art::BEYOND_PACK + k.min(crate::errands::PACK_COUNT - 1) as u32;
    let tall = crate::art::BEYOND_SIZE[cell as usize].1;
    let p = p.round();
    let feet = if hung {
        vec2(p.x, p.y + 1.0 + tall)
    } else {
        vec2(p.x, p.y + 10.0)
    };
    if !crate::art::draw_beyond_art(cell, feet, false, WHITE) {
        draw_pack_code(p);
        return;
    }
    if hung {
        draw_rectangle(p.x - 1.0, p.y, 2.0, 2.0, ROPE_LO);
    }
}

/// 옛 코드 그림 봇짐: 줄 `p`에 걸린 끈 → 묶은 매듭의 귀 둘 → 밑이 불룩한 보자기 10×8. 불투명 점만, 빛은 왼쪽 위.
fn draw_pack_code(p: Vec2) {
    let o = p.round() + vec2(-5.0, 0.0);
    let r = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(o.x + x, o.y + y, w, h, c);
    r(4.0, 0.0, 2.0, 3.0, ROPE_LO);
    // 매듭의 귀.
    r(1.0, 2.0, 3.0, 2.0, PACK_EDGE);
    r(6.0, 2.0, 3.0, 2.0, PACK_EDGE);
    r(2.0, 2.0, 2.0, 1.0, PACK_HI);
    r(6.0, 2.0, 2.0, 1.0, PACK);
    r(4.0, 3.0, 2.0, 1.0, PACK_EDGE);
    // 보자기.
    r(2.0, 4.0, 6.0, 1.0, PACK_EDGE);
    r(1.0, 5.0, 8.0, 1.0, PACK_EDGE);
    r(0.0, 6.0, 10.0, 4.0, PACK_EDGE);
    r(1.0, 10.0, 8.0, 1.0, PACK_EDGE);
    r(3.0, 4.0, 4.0, 1.0, PACK);
    r(2.0, 5.0, 6.0, 1.0, PACK);
    r(1.0, 6.0, 8.0, 4.0, PACK);
    r(2.0, 6.0, 3.0, 1.0, PACK_HI);
    r(1.0, 7.0, 2.0, 1.0, PACK_HI);
    // 접힌 주름.
    r(5.0, 5.0, 1.0, 2.0, PACK_EDGE);
    r(6.0, 7.0, 1.0, 2.0, PACK_EDGE);
}

/// 봇짐이 머리에 얹히는 자리: 짐 밑(`draw_pack`의 11줄)이 머리 윗줄을 2px 덮는다 — 띄우면 뒤에 앉은 이의 머리에 인 것처럼
/// 보인다(QA 0470).
const PACK_ON_HEAD: f32 = 9.0;

/// 지금 그림의 머리 꼭대기(몸 자리에서). 네 캐릭터 모두 서면 16px쯤 위다 — 낮아지는 몸짓만 따로 잰다.
fn head_top(p: &crate::player::Player, moving: bool) -> Vec2 {
    use crate::equipment::Character as C;
    use crate::player::State as S;
    let side = if p.face_left { -1.0 } else { 1.0 };
    match p.state {
        // 흙더미 위 · 쓰러진 몸 위 · 말린 공 위.
        S::Burrow { .. } => vec2(0.0, -2.0),
        S::Dead | S::Revive { .. } => vec2(0.0, -9.0),
        S::Curl { .. } | S::Roll { .. } => vec2(0.0, -10.0),
        S::Run { .. } if p.kit == C::Kongi => vec2(0.0, -10.0),
        // 도토는 네 발로 뛴다: 머리가 앞으로 나가며 낮아진다.
        S::Free | S::Run { .. } | S::Jump { .. } | S::Leap { .. }
            if p.kit == C::Doto && (moving || p.height() > 0.0) =>
        {
            vec2(side * 7.0, -9.0)
        }
        _ => vec2(0.0, -16.0),
    }
}

/// 풀어 든 짐(0470)을 머리에 인다: 하나는 한가운데, 둘은 나란히, 셋째는 그 위에. 정렬 그리기 뒤에 그려 몸에 가리지 않고, 뛰면
/// 몸과 같이 뜬다. 허공으로 떨어지는 동안은 그리지 않는다(몸이 작아지며 빠진다).
pub(super) fn draw_held_packs(w: &World, alpha: f32) {
    if w.packs_held == 0 || w.air_fall.is_some() {
        return;
    }
    let p = &w.player;
    let moving = (p.pos - p.prev_pos).length() > 0.05;
    let head = p.prev_pos.lerp(p.pos, alpha) + head_top(p, moving)
        - vec2(0.0, p.height().round() + PACK_ON_HEAD);
    let spots: &[Vec2] = match w.packs_held.count_ones() {
        1 => &[Vec2::ZERO],
        2 => &[vec2(-5.0, 1.0), vec2(5.0, 1.0)],
        _ => &[vec2(-5.0, 1.0), vec2(5.0, 1.0), vec2(0.0, -6.0)],
    };
    let held = (0..crate::errands::PACK_COUNT).filter(|k| w.packs_held & (1 << k) != 0);
    for (k, d) in held.zip(spots) {
        draw_pack(k, head + *d, false);
    }
}

/// 수첩 "여행자 셋의 짐"(0470): 줄 하나에 짐 둘(셋은 칸에 넘친다).
pub(super) fn draw_packs_note(foot: Vec2) {
    let o = (foot + vec2(-12.0, -13.0)).round();
    draw_rectangle(o.x, o.y, 25.0, 1.0, ROPE);
    draw_rectangle(o.x, o.y + 1.0, 25.0, 1.0, ROPE_LO);
    draw_pack(0, o + vec2(6.0, 1.0), true);
    draw_pack(2, o + vec2(19.0, 1.0), true);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 오르막의 줄은 가로 셋, 바람 고개의 줄은 가로 둘·세로 하나 — 이어진 줄 칸이 한 줄로 묶인다.
    #[test]
    fn ropes_group_into_runs() {
        let climb = wild::rope_runs(wild::REGIONS[wild::CLIMB].rows);
        assert_eq!(climb.len(), 3, "{climb:?}");
        assert!(climb.iter().all(|r| !r.3 && r.2 == 7), "{climb:?}");
        let pass = wild::rope_runs(wild::REGIONS[wild::PASS].rows);
        assert_eq!(pass.iter().filter(|r| r.3).count(), 1, "{pass:?}");
        assert_eq!(pass.iter().filter(|r| !r.3).count(), 2, "{pass:?}");
    }
}

/// 줄지기 거미(0434)의 줄 빛: 묶일 때 퍼지는 고리.
pub const ROPE_CREAM: Color = ROPE_HI;

/// 줄지기 거미가 쏜 줄: 꼰 줄 한 가닥이 곧게, 끝엔 작은 올가미 고리.
pub(super) fn draw_shot_rope(start: Vec2, dir: Vec2, len: f32) {
    if len < 1.0 {
        return;
    }
    let side = vec2(-dir.y, dir.x);
    let n = len as i32;
    for k in 0..n {
        let p = (start + dir * k as f32).round();
        let up = (p - side).round();
        let dn = (p + side).round();
        draw_rectangle(up.x, up.y, 1.0, 1.0, ROPE_HI);
        draw_rectangle(dn.x, dn.y, 1.0, 1.0, ROPE_LO);
        let c = if k % 4 == 0 { ROPE_TWIST } else { ROPE };
        draw_rectangle(p.x, p.y, 1.0, 1.0, c);
    }
    // 올가미: 끝에 속이 빈 고리.
    let tip = (start + dir * len).round();
    for (dx, dy) in [
        (-1.0, -2.0),
        (0.0, -2.0),
        (1.0, -2.0),
        (2.0, -1.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
        (-1.0, 2.0),
        (-2.0, 1.0),
        (-2.0, 0.0),
        (-2.0, -1.0),
    ] {
        let c = if dy < 0.0 { ROPE_HI } else { ROPE_LO };
        draw_rectangle(tip.x + dx, tip.y + dy, 1.0, 1.0, c);
    }
}

/// 줄에 발이 묶인 플레이어: 발목을 감은 줄 두 바퀴와 늘어진 끝.
pub(super) fn draw_bound_feet(pos: Vec2, time: f32) {
    let c = pos.round();
    let y = c.y + 4.0;
    for (row, w) in [(0.0, 12.0), (2.0, 10.0)] {
        let x0 = c.x - (w / 2.0f32).floor();
        draw_rectangle(x0, y + row, w, 1.0, ROPE_HI);
        draw_rectangle(x0, y + row + 1.0, w, 1.0, ROPE_LO);
        draw_rectangle(x0 + 2.0, y + row, 1.0, 1.0, ROPE_TWIST);
        draw_rectangle(x0 + w - 3.0, y + row + 1.0, 1.0, 1.0, ROPE_TWIST);
    }
    // 늘어진 끝이 바람에 살짝 흔들린다.
    let flick = ((time * 6.0).sin() > 0.0) as i32 as f32;
    draw_rectangle(c.x + 5.0, y + 1.0, 1.0, 2.0, ROPE);
    draw_rectangle(c.x + 6.0, y + 2.0 + flick, 1.0, 2.0, ROPE_LO);
}

/// 씨앗 여섯의 색(0464 — 줄 끝 차례: 마을 산딸기 씨 · 언덕 갓털 풀씨 · 물가 갈대 솜 · 수관 날개 씨 · 정원 덩굴씨 · 모르는 은빛 씨).
/// (몸, 밝은 쪽, 테두리 — 몸 색을 어둡게 한 선).
const SEED_INKS: [(Color, Color, Color); 6] = [
    (
        Color::new(0.78, 0.25, 0.24, 1.0),
        Color::new(0.95, 0.55, 0.47, 1.0),
        Color::new(0.38, 0.12, 0.14, 1.0),
    ),
    // 언덕 갓털 풀씨: 햇볕 언덕의 금빛 갓털(크림빛은 밧줄과 같은 색이라 바꿨다, 0469) — 여섯 씨앗 가운데 노랑은 이것 하나,
    // 테두리는 짙은 황토 한 색이라 흑백에서도 밧줄과 갈린다.
    (
        Color::new(0.96, 0.78, 0.18, 1.0),
        Color::new(1.0, 0.94, 0.56, 1.0),
        Color::new(0.45, 0.32, 0.07, 1.0),
    ),
    // 물가 갈대 이삭: 막 팬 갈대 이삭의 자줏빛(QA 0464 참고: 갈색 꼬투리로 읽혔다 → 0467 크림색 솜은 밧줄·언덕 갓털과
    // 같은 색이라 모양으로만 갈렸다, 0468) — 여섯 씨앗 가운데 자주는 이것 하나, 밝기도 밧줄보다 한참 어둡다.
    (
        Color::new(0.62, 0.40, 0.55, 1.0),
        Color::new(0.84, 0.66, 0.78, 1.0),
        Color::new(0.30, 0.16, 0.27, 1.0),
    ),
    (
        Color::new(0.80, 0.56, 0.30, 1.0),
        Color::new(0.93, 0.74, 0.47, 1.0),
        Color::new(0.42, 0.27, 0.14, 1.0),
    ),
    (
        Color::new(0.42, 0.62, 0.30, 1.0),
        Color::new(0.64, 0.80, 0.44, 1.0),
        Color::new(0.20, 0.33, 0.16, 1.0),
    ),
    (
        Color::new(0.70, 0.76, 0.86, 1.0),
        Color::new(0.93, 0.96, 1.00, 1.0),
        Color::new(0.33, 0.37, 0.50, 1.0),
    ),
];
/// 여행자의 봇짐 천과 그 테두리(0470).
const PACK_HI: Color = Color::new(0.95, 0.60, 0.36, 1.0);
const PACK: Color = Color::new(0.81, 0.35, 0.17, 1.0);
const PACK_EDGE: Color = Color::new(0.27, 0.15, 0.13, 1.0);
/// 언덕 갓털 풀씨 밑의 씨(언덕 씨앗만).
const HILL_ACHENE: Color = Color::new(0.38, 0.23, 0.10, 1.0);
/// 갈대 이삭의 대(물가 씨앗만).
const REED_STALK: Color = Color::new(0.36, 0.50, 0.30, 1.0);
const SEED_TAG: Color = Color::new(0.94, 0.90, 0.78, 1.0);
const SEED_TAG_LO: Color = Color::new(0.62, 0.55, 0.42, 1.0);

/// 줄 끝 매듭에 걸린 씨앗 하나(0464): 줄 올에 걸린 짧은 가닥 + 씨앗 생김새(종류마다 실루엣이 다르다). 불투명 점만, 빛은 왼쪽 위,
/// 테두리는 몸 색을 어둡게 한 선. 바람이 불면 한 점 흔들린다.
fn draw_rope_seed(at: Vec2, i: usize, done: bool, time: f32) {
    let sway = if (time * 2.3 + i as f32).sin() > 0.6 {
        1.0
    } else {
        0.0
    };
    let o = (at + vec2(-2.0 + sway, -5.0)).round();
    let (body, hi, edge) = SEED_INKS[i.min(SEED_INKS.len() - 1)];
    let r = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(o.x + x, o.y + y, w, h, c);
    // 줄 올에 걸린 가닥(씨앗이 매달린 실).
    r(2.0, -2.0, 1.0, 2.0, ROPE_LO);
    match i {
        // 산딸기 씨: 동그란 알 셋이 붙은 작은 송이.
        0 => {
            r(0.0, 1.0, 5.0, 3.0, edge);
            r(1.0, 0.0, 3.0, 5.0, edge);
            r(1.0, 1.0, 3.0, 3.0, body);
            r(1.0, 1.0, 1.0, 1.0, hi);
            r(3.0, 2.0, 1.0, 1.0, hi);
        }
        // 갓털 풀씨: 살이 벌어진 우산 같은 갓털(살 사이는 비어 뒤가 보인다) → 가는 부리 → 밑의 짙은 씨(7×8).
        1 => {
            r(1.0, 0.0, 5.0, 1.0, edge);
            r(0.0, 1.0, 7.0, 1.0, edge);
            r(1.0, 1.0, 5.0, 1.0, body);
            r(1.0, 1.0, 1.0, 1.0, hi);
            r(3.0, 1.0, 1.0, 1.0, hi);
            r(0.0, 2.0, 1.0, 1.0, edge);
            r(6.0, 2.0, 1.0, 1.0, edge);
            r(1.0, 2.0, 1.0, 1.0, body);
            r(3.0, 2.0, 1.0, 1.0, body);
            r(5.0, 2.0, 1.0, 1.0, body);
            r(2.0, 3.0, 1.0, 1.0, edge);
            r(3.0, 3.0, 1.0, 1.0, body);
            r(4.0, 3.0, 1.0, 1.0, edge);
            r(3.0, 4.0, 1.0, 2.0, edge);
            r(2.0, 6.0, 3.0, 2.0, HILL_ACHENE);
            r(2.0, 6.0, 1.0, 1.0, body);
        }
        // 갈대 이삭: 푸른 대 끝에 한쪽으로 늘어진 자줏빛 이삭(7×8 — 다른 씨앗보다 한 점 크다).
        2 => {
            r(2.0, 0.0, 2.0, 1.0, edge);
            r(1.0, 1.0, 4.0, 1.0, edge);
            r(0.0, 2.0, 6.0, 1.0, edge);
            r(0.0, 3.0, 7.0, 1.0, edge);
            r(1.0, 4.0, 5.0, 1.0, edge);
            r(2.0, 5.0, 3.0, 1.0, edge);
            r(2.0, 1.0, 2.0, 1.0, body);
            r(1.0, 2.0, 4.0, 1.0, body);
            r(1.0, 3.0, 5.0, 1.0, body);
            r(2.0, 4.0, 3.0, 1.0, body);
            r(2.0, 1.0, 1.0, 1.0, hi);
            r(1.0, 2.0, 1.0, 1.0, hi);
            r(3.0, 2.0, 1.0, 1.0, hi);
            r(2.0, 6.0, 1.0, 2.0, REED_STALK);
        }
        // 날개 씨: 동그란 씨 + 한쪽으로 뻗은 날개.
        3 => {
            r(0.0, 3.0, 3.0, 3.0, edge);
            r(1.0, 4.0, 1.0, 1.0, body);
            r(2.0, 0.0, 4.0, 4.0, edge);
            r(3.0, 1.0, 2.0, 2.0, hi);
            r(2.0, 3.0, 1.0, 1.0, body);
        }
        // 덩굴씨: 끝이 말린 씨앗(덩굴손).
        4 => {
            r(0.0, 2.0, 4.0, 4.0, edge);
            r(1.0, 3.0, 2.0, 2.0, body);
            r(1.0, 3.0, 1.0, 1.0, hi);
            r(3.0, 0.0, 1.0, 2.0, edge);
            r(4.0, 0.0, 1.0, 1.0, edge);
        }
        // 모르는 씨: 은빛 별꼴.
        _ => {
            r(1.0, 0.0, 3.0, 5.0, edge);
            r(0.0, 1.0, 5.0, 3.0, edge);
            r(2.0, 1.0, 1.0, 3.0, body);
            r(1.0, 2.0, 3.0, 1.0, body);
            r(2.0, 2.0, 1.0, 1.0, hi);
        }
    }
    if done {
        // 맞힌 씨앗: 곁에 작은 쪽지(포포가 붙인 이름표).
        r(7.0, 1.0, 4.0, 3.0, SEED_TAG_LO);
        r(7.0, 1.0, 3.0, 2.0, SEED_TAG);
    } else if (time * 1.7 + i as f32 * 0.9).fract() < 0.12 {
        // 아직 살피지 않은 씨앗: 가끔 한 점 반짝.
        r(5.0, -1.0, 1.0, 1.0, hi);
    }
}

/// 수첩 쪽(0464): 줄 한 가닥에 매달린 씨앗 여섯.
pub(super) fn draw_seeds_note(foot: Vec2, time: f32) {
    let o = (foot + vec2(-12.0, -12.0)).round();
    draw_rectangle(o.x, o.y, 25.0, 1.0, ROPE);
    draw_rectangle(o.x, o.y + 1.0, 25.0, 1.0, ROPE_LO);
    for i in 0..6 {
        draw_rope_seed(vec2(o.x + 2.0 + i as f32 * 4.0, o.y + 7.0), i, false, time);
    }
}
