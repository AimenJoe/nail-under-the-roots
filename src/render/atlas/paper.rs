//! 포포가 그린 들판 지도의 종이 한 장(0343): 기록이 바뀔 때만 한 번 굽는다(`Lore`가 열쇠).
//!
//! 임시 코드 그림이지만 "직선 찍찍"이 아니라 너구리가 공들여 그린 손 지도로 읽히게 — 결이 있는 종이, 접힌 자국,
//! 찢어 낸 듯 들쭉날쭉한 가장자리와 잉크 테, 가 본 자리 둘레의 수채 물감(가장자리가 진해지는 번짐), 그 안의 작은 낙서
//! (나무·덤불·풀포기·꽃·돌), 살짝 떨리는 곡선 길과 바늘땀 점선, 자리마다 테두리를 두른 작은 그림, 나침반과 발자국 서명.
//! 섞기는 굽는 동안 CPU에서 색을 직접 계산한다(KB: 반투명을 화면에서 겹치면 올리브 얼룩이 된다).
//! 움직이는 것(물결 반짝·등불·바람 너머의 소용돌이·떠내려가는 가지·걷는 둘)은 `super`가 매 프레임 위에 그린다.

use macroquad::prelude::*;

use crate::atlas::{self, Know, Look, Lore, PathKind, PATHS, SITES};

const W: usize = atlas::W as usize;
const H: usize = atlas::H as usize;

pub(super) const PAPER: [f32; 3] = [0.93, 0.88, 0.76];
pub(super) const INK: [f32; 3] = [0.33, 0.22, 0.15];
const PENCIL: [f32; 3] = [0.52, 0.48, 0.44];
const ROAD: [f32; 3] = [0.82, 0.68, 0.46];
const WATER: [f32; 3] = [0.40, 0.62, 0.78];
const WATER_DEEP: [f32; 3] = [0.24, 0.42, 0.62];
const EDGE: [f32; 3] = [0.70, 0.58, 0.40];
/// 씨앗길(0424): 풀빛 잉크 · 씨앗 점.
const SEED_INK: [f32; 3] = [0.34, 0.52, 0.22];
const SEED_DOT: [f32; 3] = [0.56, 0.40, 0.20];

/// 그리는 판: 색(0..1)과 알파.
struct Canvas {
    px: Vec<[f32; 4]>,
}

impl Canvas {
    fn new() -> Canvas {
        Canvas {
            px: vec![[PAPER[0], PAPER[1], PAPER[2], 1.0]; W * H],
        }
    }

    fn ok(x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H
    }

    /// `c`를 `a`만큼 섞는다(불투명한 종이 위라 결과도 불투명).
    fn mix(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if !Self::ok(x, y) || a <= 0.0 {
            return;
        }
        let p = &mut self.px[y as usize * W + x as usize];
        let a = a.min(1.0);
        for k in 0..3 {
            p[k] += (c[k] - p[k]) * a;
        }
    }

    fn put(&mut self, x: i32, y: i32, c: [f32; 3]) {
        self.mix(x, y, c, 1.0);
    }

    /// 밝기를 곱한다(접힌 자국·그늘).
    fn shade(&mut self, x: i32, y: i32, k: f32) {
        if !Self::ok(x, y) {
            return;
        }
        let p = &mut self.px[y as usize * W + x as usize];
        for v in p.iter_mut().take(3) {
            *v = (*v * k).clamp(0.0, 1.0);
        }
    }

    fn image(&self) -> Image {
        let mut bytes = Vec::with_capacity(W * H * 4);
        for p in &self.px {
            for v in p {
                bytes.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        Image {
            bytes,
            width: W as u16,
            height: H as u16,
        }
    }
}

fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ s.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

fn rnd(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) & 0xffff) as f32 / 65535.0
}

/// 값 잡음(0..1, 부드럽게 이은 격자).
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = rnd(x0, y0, s);
    let b = rnd(x0 + 1, y0, s);
    let c = rnd(x0, y0 + 1, s);
    let d = rnd(x0 + 1, y0 + 1, s);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

fn fbm(x: f32, y: f32, s: u32) -> f32 {
    (noise(x, y, s) * 0.55
        + noise(x * 2.1, y * 2.1, s + 1) * 0.3
        + noise(x * 4.3, y * 4.3, s + 2) * 0.15)
        .clamp(0.0, 1.0)
}

/// 꺾은 점들을 지나는 부드러운 곡선(캣멀-롬) 위의 점들 — 0.5px 남짓 간격.
fn smooth(points: &[Vec2]) -> Vec<Vec2> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let mut ext = vec![points[0] * 2.0 - points[1]];
    ext.extend_from_slice(points);
    let n = points.len();
    ext.push(points[n - 1] * 2.0 - points[n - 2]);
    let mut out = Vec::new();
    for i in 1..ext.len() - 2 {
        let (p0, p1, p2, p3) = (ext[i - 1], ext[i], ext[i + 1], ext[i + 2]);
        let steps = (p1.distance(p2) * 2.0).ceil().max(1.0) as i32;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            out.push(
                0.5 * ((2.0 * p1)
                    + (-p0 + p2) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(points[n - 1]);
    out
}

/// 곡선을 손 떨림만큼 흔든다(법선 쪽으로 ±`amp`px, 끝은 제자리).
fn wobble(curve: &[Vec2], amp: f32, s: u32) -> Vec<Vec2> {
    let n = curve.len();
    let mut d = 0.0;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        if i > 0 {
            d += curve[i].distance(curve[i - 1]);
        }
        let a = curve[i.saturating_sub(1)];
        let b = curve[(i + 1).min(n - 1)];
        let nrm = (b - a).normalize_or_zero().perp();
        let edge = (i.min(n - 1 - i) as f32 / 12.0).min(1.0);
        out.push(curve[i] + nrm * (noise(d * 0.07, 0.5, s) - 0.5) * 2.0 * amp * edge);
    }
    out
}

/// 곡선을 따라 지름 `r`의 띠를 칠한다(겹쳐도 한 번만 — 가장 진한 몫만 남긴다).
fn band(cv: &mut Canvas, curve: &[Vec2], r: f32, c: [f32; 3], a: f32, rough: u32) {
    let mut mask = std::collections::HashMap::<(i32, i32), f32>::new();
    for p in curve {
        let ri = r.ceil() as i32 + 1;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (x, y) = (p.x.round() as i32 + dx, p.y.round() as i32 + dy);
                let d = vec2(x as f32, y as f32).distance(*p);
                let edge = r + (noise(x as f32 * 0.3, y as f32 * 0.3, rough) - 0.5) * 1.6;
                if d <= edge {
                    let m = mask.entry((x, y)).or_insert(0.0);
                    // 띠 가장자리는 물감이 고여 조금 진하다.
                    let k = if d > edge - 1.0 { 1.25 } else { 1.0 };
                    *m = m.max(a * k);
                }
            }
        }
    }
    for ((x, y), m) in mask {
        cv.mix(x, y, c, m);
    }
}

/// 곡선 위에 점선(켬 `on` px · 끔 `off` px)으로 1px 잉크를 찍는다.
fn dashes(cv: &mut Canvas, curve: &[Vec2], on: f32, off: f32, c: [f32; 3], a: f32) {
    let mut d = 0.0;
    let mut last: Option<(i32, i32)> = None;
    for i in 0..curve.len() {
        if i > 0 {
            d += curve[i].distance(curve[i - 1]);
        }
        if d.rem_euclid(on + off) < on {
            let q = (curve[i].x.round() as i32, curve[i].y.round() as i32);
            if last != Some(q) {
                cv.mix(q.0, q.1, c, a);
                last = Some(q);
            }
        }
    }
}

/// 문자 격자 그림 하나를 찍는다. 아래 가운데가 `at`. `pencil`이면 연필 밑그림(외곽선만 + 바둑판 채움).
fn sprite(cv: &mut Canvas, rows: &[&str], at: Vec2, pencil: bool) {
    let h = rows.len() as i32;
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
    let (x0, y0) = (at.x.round() as i32 - w / 2, at.y.round() as i32 - h + 1);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let Some(c) = palette(ch) else {
                continue;
            };
            let (px, py) = (x0 + x as i32, y0 + y as i32);
            if pencil {
                if ch == 'k' {
                    cv.mix(px, py, PENCIL, 0.75);
                } else if (px + py).rem_euclid(2) == 0 {
                    cv.mix(px, py, PENCIL, 0.25);
                }
            } else {
                cv.put(px, py, c);
            }
        }
    }
}

fn palette(ch: char) -> Option<[f32; 3]> {
    Some(match ch {
        'k' => INK,
        'G' => [0.27, 0.48, 0.25],
        'g' => [0.42, 0.66, 0.32],
        'l' => [0.62, 0.80, 0.42],
        'b' => [0.52, 0.34, 0.20],
        'B' => WATER,
        'D' => WATER_DEEP,
        'c' => [0.70, 0.86, 0.92],
        'r' => [0.80, 0.36, 0.28],
        'w' => [0.97, 0.93, 0.82],
        'y' => [0.98, 0.80, 0.30],
        'o' => [0.95, 0.56, 0.22],
        'p' => [0.92, 0.52, 0.62],
        's' => [0.66, 0.64, 0.60],
        'S' => [0.48, 0.46, 0.44],
        'n' => [0.88, 0.76, 0.52],
        'v' => [0.70, 0.62, 0.86],
        _ => return None,
    })
}

const ICON_VILLAGE: [&str; 20] = [
    ".........kkkkkk.........",
    ".......kkGGGgggkk.......",
    ".....kkGgggllgggGkk.....",
    "....kGggglllllggggGk....",
    "...kGgggglllgggggggGk...",
    "...kGggggggggggGgggGk...",
    "..kGGgggGgggggggggGGGk..",
    "..kGgggggggggGgggggGGk..",
    "..kGGggggggggggggGGGGk..",
    "...kGGGGggggGGGGGGGGk...",
    "....kkGGGGkbbkGGGGkk....",
    "......kkkkkbbkkkkk......",
    "..........kbbk..........",
    ".kkk......kbbk......kkk.",
    "krrrk.....kbbk.....krrrk",
    "kwwwk....kbkkbk....kwwwk",
    "kwbwk...kbbkkbbk...kwbwk",
    "kwbwk..kbbbbbbbbk..kwbwk",
    "kkkkk..............kkkkk",
    "........................",
];

const ICON_HEAD: [&str; 14] = [
    "..kkkkkkkkkkk...",
    "..knnnnnnnnnnk..",
    "..knkknkkknnnnk.",
    "..knnnnnnnnnnk..",
    "..kkkkkbkkkkk...",
    "......kbk..kk...",
    "......kbk.kyyk..",
    "......kbk.koyk..",
    "......kbk..kk...",
    "......kbk.......",
    "......kbk.......",
    "....kkkbkkk.....",
    "...kGglllgGk....",
    "................",
];

const ICON_VERGE: [&str; 11] = [
    "..G.......G...G...",
    ".Gl...G...Gl..Gl..",
    ".Gl..Gl..GGl..Gl..",
    ".Gl..Gl...kkkGl...",
    "..G.Gl...kbnbk.G..",
    "...kkk..kbbnbbk...",
    "..kbnbkkbbbkbbbk..",
    ".kbbbbbbbbbbbbbbk.",
    "kbbnbbbkbbbbbnbbbk",
    "kkkkkkkkkkkkkkkkkk",
    "..................",
];

const ICON_HILL: [&str; 13] = [
    "...............kkk......",
    "..............kyyyk.....",
    "..............kyyyk.....",
    "...............kkk......",
    ".........kkkk...........",
    ".......kkllllkk.........",
    ".....kkllllllllkk.kkkk..",
    "....klllllllllllkkGGGGk.",
    "...kllllgllllllgkGGgGGGk",
    "..klllllllllllllkGGGGGGk",
    ".kllllllllglllllkGGGGgGk",
    "kllllglllllllllllkGGGGGk",
    "kkkkkkkkkkkkkkkkkkkkkkkk",
];

const ICON_WATER: [&str; 10] = [
    "......G...G.......",
    ".....Gl..Gl.......",
    ".....Gl.kGlkkk....",
    "...kkGlkkGlccckk..",
    "..kcccBccBBccccck.",
    ".kccBBBBBBBBBcccck",
    ".kcBBBDDBBBBBBBcck",
    ".kccBBBBBBDDBBccck",
    "..kkcccBBBBBccckk.",
    "....kkkkkkkkkkk...",
];

const ICON_CANOPY: [&str; 15] = [
    "......kkkkkk......",
    "....kkGGGGGGkk....",
    "...kGGllgggggGk...",
    "..kGglllggGGgGGk..",
    "..kGggggggggGGGk..",
    "..kGGgggkkkkgGGk..",
    "...kGGgkwrwkGGk...",
    "....kkkkwwwkkk....",
    ".......kbbk.......",
    ".......kbbk.y.....",
    ".......kbbk.y.....",
    ".......kbbk.y.....",
    "......kbbbbk......",
    ".....kbbkkbbk.....",
    "..................",
];

const ICON_GARDEN: [&str; 9] = [
    "..p....y....v...",
    ".ppp..yyy..vvv..",
    "..p.G..y..G.v...",
    "..G.G..G..G.G...",
    "..G.G..G..G.G...",
    ".kkkkkkkkkkkkkk.",
    ".kbbbnbbbbnbbbk.",
    ".kkkkkkkkkkkkkk.",
    "................",
];

const ICON_BEYOND: [&str; 9] = [
    "....kkkk........",
    "..kkwwwwkk..kk..",
    ".kwwwwwwwwkkwwk.",
    "kwwwwwwwwwwwwwwk",
    "kwwwwcwwwwwwcwwk",
    ".kkwwwwwwwwwwkk.",
    "...kkkkkkkkkk...",
    "................",
    "................",
];

fn icon_of(look: Look) -> &'static [&'static str] {
    match look {
        Look::Village => &ICON_VILLAGE,
        Look::Head => &ICON_HEAD,
        Look::Verge => &ICON_VERGE,
        Look::Hill => &ICON_HILL,
        Look::Water => &ICON_WATER,
        Look::Canopy => &ICON_CANOPY,
        Look::Garden => &ICON_GARDEN,
        Look::Beyond => &ICON_BEYOND,
    }
}

/// 자리 그림의 아래 끝(자리 점에서 이만큼 아래) — 이름은 그 밑에 적는다.
pub(super) const ICON_FOOT: f32 = 5.0;

const D_TREE: [&str; 8] = [
    "..kkk..", ".kGgGk.", "kGglgGk", "kGgggGk", ".kGGGk.", "..kbk..", "..kbk..", "...k...",
];
const D_PINE: [&str; 8] = [
    "...k...", "..kGk..", "..kgk..", ".kGgGk.", ".kggGk.", "kGgggGk", "kkkbkkk", "...b...",
];
const D_BUSH: [&str; 4] = [".kkkk.", "kGlgGk", "kGGgGk", ".kkkk."];
const D_TUFT: [&str; 4] = ["G...G", "Gl.lG", ".GlG.", "..G.."];
const D_FLOWER: [&str; 4] = [".p.", "pyp", ".p.", ".G."];
const D_FLOWER2: [&str; 4] = [".y.", "yoy", ".y.", ".G."];
const D_ROCK: [&str; 3] = [".kkk.", "ksssk", ".kkk."];
const D_REEDS: [&str; 5] = [".G..G", ".G.GG", "GG.G.", ".G.G.", ".G.G."];
const D_WAVE: [&str; 2] = [".DD...", "D..DD."];
const D_BUMP: [&str; 3] = ["...kkk...", ".kkllgkk.", "kllllllgk"];

/// 자리 둘레 물감의 색(지역의 결).
fn wash_of(look: Look) -> [f32; 3] {
    match look {
        Look::Village => [0.58, 0.78, 0.46],
        Look::Head => [0.70, 0.78, 0.50],
        Look::Verge => [0.54, 0.76, 0.44],
        Look::Hill => [0.78, 0.84, 0.46],
        Look::Water => [0.52, 0.74, 0.82],
        Look::Canopy => [0.44, 0.66, 0.40],
        Look::Garden => [0.88, 0.70, 0.76],
        Look::Beyond => [0.78, 0.78, 0.88],
    }
}

/// 자리 둘레 물감의 크기(px).
const WASH_R: f32 = 62.0;

/// 자리 `i`의 물감이 (x, y)에 얼마나 드나(0 = 밖). 잡음으로 테두리를 흔든다.
fn wash_mask(i: usize, x: f32, y: f32) -> f32 {
    let d = SITES[i].at.distance(vec2(x, y));
    if d > WASH_R * 1.4 {
        return 0.0;
    }
    1.0 - d / WASH_R + (fbm(x * 0.035, y * 0.035, 40 + i as u32) - 0.5) * 0.9
}

/// 길 띠(그리는 곡선)에서 가장 가까운 거리.
fn near_paths(curves: &[Vec<Vec2>], p: Vec2) -> f32 {
    curves
        .iter()
        .flat_map(|c| c.iter())
        .map(|q| q.distance(p))
        .fold(f32::INFINITY, f32::min)
}

/// 지도 한 장을 굽는다.
pub(super) fn bake(lore: &Lore) -> Image {
    let mut cv = Canvas::new();
    // 1. 종이: 낮은 잡음으로 얼룩진 바탕 + 섬유 티 + 옅은 물 자국 몇.
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            let n = fbm(fx * 0.012, fy * 0.012, 1);
            let k = 0.965 + n * 0.06;
            cv.shade(x as i32, y as i32, k);
            let r = hash(x as i32, y as i32, 7);
            if r.is_multiple_of(97) {
                cv.shade(x as i32, y as i32, 0.93);
            } else if r.is_multiple_of(131) {
                cv.shade(x as i32, y as i32, 1.03);
            }
        }
    }
    for (cx, cy, r) in [
        (210.0, 90.0, 26.0),
        (610.0, 300.0, 34.0),
        (860.0, 140.0, 22.0),
    ] {
        // 찻잔 자국: 가는 고리(가장자리만 조금 짙다).
        for a in 0..720 {
            let t = a as f32 / 720.0 * std::f32::consts::TAU;
            let rr = r + (noise(t * 3.0, 0.0, 9) - 0.5) * 3.0;
            let p = vec2(cx, cy) + Vec2::from_angle(t) * rr;
            cv.shade(p.x as i32, p.y as i32, 0.95);
        }
    }
    // 2. 접힌 자국(등짐에 넣으려고 셋으로 접었다).
    for fx in [320, 640] {
        for y in 0..H as i32 {
            cv.shade(fx, y, 1.04);
            cv.shade(fx + 1, y, 0.94);
        }
    }
    for x in 0..W as i32 {
        if !hash(x, 0, 3).is_multiple_of(5) {
            cv.shade(x, 180, 0.97);
        }
    }

    let open_curves: Vec<(usize, Vec<Vec2>)> = PATHS
        .iter()
        .enumerate()
        .filter(|(k, _)| lore.open[*k])
        .map(|(k, p)| (k, wobble(&smooth(&p.points()), 1.4, 100 + k as u32)))
        .collect();
    let curves: Vec<Vec<Vec2>> = open_curves.iter().map(|(_, c)| c.clone()).collect();

    // 3. 가 본 자리 둘레 물감(수채: 가장자리가 진하다), 본 자리는 연필 빗금.
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            for (i, s) in SITES.iter().enumerate() {
                let know = lore.know[i];
                if know < Know::Seen {
                    continue;
                }
                let m = wash_mask(i, fx, fy);
                if m <= 0.22 {
                    continue;
                }
                if know == Know::Seen {
                    if m > 0.38
                        && (x + y).is_multiple_of(4)
                        && !hash(x as i32, y as i32, 5).is_multiple_of(3)
                    {
                        cv.mix(x as i32, y as i32, PENCIL, 0.30);
                    }
                    continue;
                }
                let base = if know == Know::Done { 0.55 } else { 0.38 };
                let rim = if m < 0.28 { 0.22 } else { 0.0 };
                let grain = (rnd(x as i32, y as i32, 11) - 0.5) * 0.06;
                cv.mix(x as i32, y as i32, wash_of(s.look), base + rim + grain);
            }
        }
    }
    // 4. 개울(언덕을 봤으면): 연필 점선 → 가 봤으면 물빛 띠 + 양쪽 잉크.
    if lore.know[atlas::HILL] >= Know::Seen {
        let c = wobble(&smooth(&atlas::STREAM), 1.2, 77);
        if lore.know[atlas::HILL] >= Know::Known {
            band(&mut cv, &c, 2.5, WATER, 0.75, 78);
            dashes(&mut cv, &c, 3.0, 4.0, [0.85, 0.94, 0.98], 0.9);
            let side = |o: f32| -> Vec<Vec2> {
                c.iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let a = c[i.saturating_sub(1)];
                        let b = c[(i + 1).min(c.len() - 1)];
                        *p + (b - a).normalize_or_zero().perp() * o
                    })
                    .collect()
            };
            dashes(&mut cv, &side(3.5), 6.0, 1.0, WATER_DEEP, 0.8);
            dashes(&mut cv, &side(-3.5), 6.0, 1.0, WATER_DEEP, 0.8);
        } else {
            dashes(&mut cv, &c, 2.0, 2.0, PENCIL, 0.8);
        }
    }
    // 5. 낙서: 물감 안의 빈 데에 작은 나무·덤불·풀포기·꽃·돌(길과 자리 그림은 피한다).
    let cell = 13;
    for gy in 0..(H as i32 / cell + 1) {
        for gx in 0..(W as i32 / cell + 1) {
            let h = hash(gx, gy, 21);
            let p = vec2(
                (gx * cell) as f32 + (h % 9) as f32,
                (gy * cell) as f32 + (h >> 4 & 7) as f32,
            );
            let Some((i, m)) = (0..SITES.len())
                .filter(|&i| lore.know[i] >= Know::Known)
                .map(|i| (i, wash_mask(i, p.x, p.y)))
                .max_by(|a, b| a.1.total_cmp(&b.1))
            else {
                continue;
            };
            if m < 0.34 || h % 100 > 58 {
                continue;
            }
            if SITES.iter().any(|s| s.at.distance(p) < 24.0) || near_paths(&curves, p) < 9.0 {
                continue;
            }
            let pick = (h >> 9) % 8;
            let d: &[&str] = match SITES[i].look {
                Look::Water => [
                    &D_REEDS[..],
                    &D_WAVE,
                    &D_REEDS,
                    &D_WAVE,
                    &D_TUFT,
                    &D_WAVE,
                    &D_ROCK,
                    &D_REEDS,
                ][pick as usize],
                Look::Hill => [
                    &D_TUFT[..],
                    &D_BUMP,
                    &D_FLOWER2,
                    &D_TUFT,
                    &D_BUMP,
                    &D_FLOWER,
                    &D_ROCK,
                    &D_BUSH,
                ][pick as usize],
                Look::Canopy => [
                    &D_TREE[..],
                    &D_PINE,
                    &D_TREE,
                    &D_BUSH,
                    &D_PINE,
                    &D_TREE,
                    &D_TUFT,
                    &D_PINE,
                ][pick as usize],
                Look::Garden => [
                    &D_FLOWER[..],
                    &D_FLOWER2,
                    &D_FLOWER,
                    &D_BUSH,
                    &D_FLOWER2,
                    &D_TUFT,
                    &D_FLOWER,
                    &D_FLOWER2,
                ][pick as usize],
                _ => [
                    &D_TREE[..],
                    &D_TUFT,
                    &D_BUSH,
                    &D_FLOWER,
                    &D_TUFT,
                    &D_PINE,
                    &D_ROCK,
                    &D_FLOWER2,
                ][pick as usize],
            };
            sprite(&mut cv, d, p, false);
        }
    }
    // 6. 길: 흙빛 띠(물감) + 가운데 바늘땀 점선. 종류마다 결이 다르다.
    for (k, c) in &open_curves {
        let p = &PATHS[*k];
        // 숨은 길(키에 `.` — `maps.md` "찾으면 점선으로 그려진다", 0429): 띠 없이 잉크 점선만, 걷는 길보다 성기게.
        if p.key.is_some_and(|k| k.contains('.')) {
            dashes(&mut cv, c, 2.0, 3.0, INK, 0.9);
            continue;
        }
        match p.kind {
            PathKind::Walk => {
                band(&mut cv, c, 3.6, ROAD, 0.62, 200 + *k as u32);
                dashes(&mut cv, c, 3.0, 3.0, INK, 0.85);
            }
            PathKind::Boat => {
                band(&mut cv, c, 3.6, WATER, 0.55, 200 + *k as u32);
                dashes(&mut cv, c, 2.0, 4.0, WATER_DEEP, 0.95);
            }
            PathKind::Basket => {
                band(&mut cv, c, 3.0, ROAD, 0.55, 200 + *k as u32);
                dashes(&mut cv, c, 1.0, 4.0, INK, 1.0);
            }
            PathKind::Rope => {
                let up: Vec<Vec2> = c.iter().map(|q| *q + vec2(0.0, -2.0)).collect();
                dashes(&mut cv, c, 9.0, 1.0, INK, 0.9);
                dashes(&mut cv, &up, 9.0, 1.0, INK, 0.6);
                dashes(&mut cv, c, 1.0, 9.0, [0.98, 0.80, 0.30], 1.0);
            }
        }
    }
    // 6½. 씨앗길(G-5, 0424): 어치가 부른 자리를 라미가 이은 가는 풀빛 점선 — 언덕·물가·수관·정원에서 아직 그려지지 않은
    // 고개 하나로 모인다. 걷는 길이 아니라 띠 없이 잉크만, 몇 땀마다 씨앗 점. 모이는 고개엔 작은 동그라미.
    if lore.seeds {
        for (k, road) in atlas::SEED_ROADS.iter().enumerate() {
            let c = wobble(&smooth(road), 1.4, 400 + k as u32);
            dashes(&mut cv, &c, 2.0, 2.0, SEED_INK, 0.9);
            let mut d = 0.0;
            let mut next = 9.0;
            for i in 1..c.len() {
                d += c[i].distance(c[i - 1]);
                if d >= next {
                    next += 18.0;
                    let (x, y) = (c[i].x.round() as i32, c[i].y.round() as i32 + 2);
                    cv.mix(x, y, SEED_DOT, 1.0);
                    cv.mix(x + 1, y, SEED_DOT, 0.7);
                }
            }
        }
        for a in 0..48 {
            let t = a as f32 / 48.0 * std::f32::consts::TAU;
            let q = atlas::SEED_PASS + Vec2::from_angle(t) * 4.0;
            cv.mix(q.x.round() as i32, q.y.round() as i32, SEED_INK, 0.9);
        }
    }
    // 7. 자리 그림: 가 봤으면 칠한 그림, 봤으면 연필 밑그림(+ 점선 동그라미).
    for (i, s) in SITES.iter().enumerate() {
        let foot = s.at + vec2(0.0, ICON_FOOT);
        match lore.know[i] {
            Know::Blank | Know::Rumor => {}
            Know::Seen => {
                for a in 0..72 {
                    if a % 4 >= 2 {
                        continue;
                    }
                    let t = a as f32 / 72.0 * std::f32::consts::TAU;
                    let q = s.at + Vec2::from_angle(t) * vec2(15.0, 12.0);
                    cv.mix(q.x.round() as i32, q.y.round() as i32, PENCIL, 0.8);
                }
                sprite(&mut cv, icon_of(s.look), foot, true);
            }
            Know::Known | Know::Done => {
                // 그림 밑의 옅은 그늘(종이에 얹힌 그림이 아니라 땅에 앉은 자리처럼).
                for dx in -9..=9 {
                    for dy in 0..2 {
                        cv.shade(foot.x as i32 + dx, foot.y as i32 + dy, 0.92);
                    }
                }
                sprite(&mut cv, icon_of(s.look), foot, false);
                if lore.know[i] == Know::Done {
                    let st = s.at + vec2(14.0, -14.0);
                    for (dx, dy) in [
                        (0, 0),
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                        (0, -2),
                        (0, 2),
                        (2, 0),
                        (-2, 0),
                    ] {
                        let c = if dx == 0 && dy == 0 {
                            [1.0, 0.98, 0.85]
                        } else {
                            [0.95, 0.72, 0.22]
                        };
                        cv.put(st.x as i32 + dx, st.y as i32 + dy, c);
                    }
                }
            }
        }
    }
    // 8. 나침반(오른쪽 아래)과 포포의 발자국 서명(왼쪽 아래).
    let cc = vec2(926.0, 322.0);
    for r in [10.0f32, 11.0] {
        for a in 0..96 {
            if a % 3 == 2 {
                continue;
            }
            let q = cc + Vec2::from_angle(a as f32 / 96.0 * std::f32::consts::TAU) * r;
            cv.mix(q.x.round() as i32, q.y.round() as i32, INK, 0.6);
        }
    }
    for (dir, len, col) in [
        (vec2(0.0, -1.0), 15.0, [0.80, 0.30, 0.25]),
        (vec2(0.0, 1.0), 13.0, INK),
        (vec2(1.0, 0.0), 13.0, INK),
        (vec2(-1.0, 0.0), 13.0, INK),
    ] {
        for k in 0..len as i32 {
            let w = ((len as i32 - k) / 5).max(0);
            for o in -w..=w {
                let q = cc + dir * k as f32 + dir.perp() * o as f32;
                cv.put(q.x as i32, q.y as i32, col);
            }
        }
    }
    for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        for k in 2..7 {
            cv.put(cc.x as i32 + dx * k, cc.y as i32 + dy * k, PENCIL);
        }
    }
    // 북쪽 표시 N(3×5).
    for (x, y) in [
        (0, 0),
        (0, 1),
        (0, 2),
        (0, 3),
        (0, 4),
        (1, 1),
        (1, 2),
        (2, 2),
        (2, 3),
        (3, 0),
        (3, 1),
        (3, 2),
        (3, 3),
        (3, 4),
    ] {
        cv.put(cc.x as i32 - 1 + x, cc.y as i32 - 23 + y, INK);
    }
    let paw = vec2(26.0, 334.0);
    for (dx, dy, r) in [
        (0.0f32, 3.0f32, 3.0f32),
        (-4.0, -2.0, 1.4),
        (-1.5, -4.0, 1.4),
        (1.5, -4.0, 1.4),
        (4.0, -2.0, 1.4),
    ] {
        let c = paw + vec2(dx, dy);
        let ri = r.ceil() as i32;
        for y in -ri..=ri {
            for x in -ri..=ri {
                if vec2(x as f32, y as f32).length() <= r {
                    cv.mix(c.x as i32 + x, c.y as i32 + y, INK, 0.8);
                }
            }
        }
    }
    // 9. 잉크 테(두 겹, 살짝 떨림) + 모서리 잎 장식 + 찢어 낸 듯한 가장자리.
    for inset in [9.0f32, 12.0] {
        let a = if inset < 10.0 { 0.85 } else { 0.45 };
        let wob = |t: f32, s: u32| (noise(t * 0.05, 0.0, s) - 0.5) * 1.2;
        for x in (inset as i32)..=(W as i32 - inset as i32) {
            cv.mix(x, (inset + wob(x as f32, 51)).round() as i32, INK, a);
            cv.mix(
                x,
                (H as f32 - 1.0 - inset + wob(x as f32, 52)).round() as i32,
                INK,
                a,
            );
        }
        for y in (inset as i32)..=(H as i32 - inset as i32) {
            cv.mix((inset + wob(y as f32, 53)).round() as i32, y, INK, a);
            cv.mix(
                (W as f32 - 1.0 - inset + wob(y as f32, 54)).round() as i32,
                y,
                INK,
                a,
            );
        }
    }
    for (cx, cy, fx, fy) in [
        (12.0, 12.0, 1.0, 1.0),
        (W as f32 - 13.0, 12.0, -1.0, 1.0),
        (12.0, H as f32 - 13.0, 1.0, -1.0),
        (W as f32 - 13.0, H as f32 - 13.0, -1.0, -1.0),
    ] {
        for (dx, dy, c) in [
            (2, 2, 'G'),
            (3, 2, 'g'),
            (2, 3, 'g'),
            (4, 3, 'g'),
            (3, 4, 'g'),
            (4, 4, 'l'),
            (5, 5, 'G'),
            (6, 3, 'p'),
            (3, 6, 'p'),
        ] {
            cv.put(
                (cx + fx * dx as f32) as i32,
                (cy + fy * dy as f32) as i32,
                palette(c).unwrap(),
            );
        }
    }
    for y in 0..H {
        for x in 0..W {
            let e = x.min(y).min(W - 1 - x).min(H - 1 - y) as f32;
            if e > 8.0 {
                continue;
            }
            let t = 1.5
                + fbm(
                    x as f32 * 0.09 + y as f32 * 0.09,
                    (x + y) as f32 * 0.013,
                    60,
                ) * 4.5;
            let p = &mut cv.px[y * W + x];
            if e < t {
                p[3] = 0.0;
            } else if e < t + 1.6 {
                for k in 0..3 {
                    p[k] += (EDGE[k] - p[k]) * 0.7;
                }
            }
        }
    }
    cv.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 그림 격자는 팔레트에 있는 글자만 쓰고, 줄 길이가 같다(빠진 글자는 구멍이 된다).
    #[test]
    fn atlas_sprites_use_known_colors() {
        let all: [&[&str]; 18] = [
            &ICON_VILLAGE,
            &ICON_HEAD,
            &ICON_VERGE,
            &ICON_HILL,
            &ICON_WATER,
            &ICON_CANOPY,
            &ICON_GARDEN,
            &ICON_BEYOND,
            &D_TREE,
            &D_PINE,
            &D_BUSH,
            &D_TUFT,
            &D_FLOWER,
            &D_FLOWER2,
            &D_ROCK,
            &D_REEDS,
            &D_WAVE,
            &D_BUMP,
        ];
        for rows in all {
            let w = rows[0].len();
            for r in rows {
                assert_eq!(r.len(), w, "{rows:?}");
                for ch in r.chars() {
                    assert!(ch == '.' || palette(ch).is_some(), "{ch} in {rows:?}");
                }
            }
        }
    }

    /// 굽기는 같은 기록에 같은 그림(잡음은 좌표로만 정해진다).
    #[test]
    fn atlas_paper_is_deterministic() {
        let lore = Lore::of(&crate::profile::Profile::default());
        assert_eq!(bake(&lore).bytes, bake(&lore).bytes);
    }
}
