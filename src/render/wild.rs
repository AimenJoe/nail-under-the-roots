//! 2장 들판의 그림(`src/wild.rs`): 큰 풀(바닥 깔개 + 발 줄로 정렬되는 풀 포기 두 줄)과 맴도는 바람의 꽃가루, 지키기의 갇힌 무리,
//! 황새 싸움터(P4)의 가지와 날갯바람.
//! 시험 줄의 임시 그림이다 — 코드로 찍는다. 불투명색만 쓴다(보통 섞기의 반투명은 풀 위에서 얼룩이 된다,
//! KB `guides/pixel-art-without-an-artist.md`). 본편 그림은 판정 뒤에 타일로 받는다(`docs/chapter-2/plan.md` "사람이 할 일").

use super::sorted::Drawable;
use super::*;

const GRASS_BED: Color = Color::new(0.20, 0.42, 0.24, 1.0);
pub(super) const BLADE_ROOT: Color = Color::new(0.22, 0.46, 0.25, 1.0);
pub(super) const BLADE: Color = Color::new(0.33, 0.60, 0.28, 1.0);
pub(super) const BLADE_TIP: Color = Color::new(0.58, 0.80, 0.36, 1.0);
/// 벤 칸의 깔개(0344): 갓 깎은 풀밭.
const GRASS_MOWN: Color = Color::new(0.34, 0.56, 0.28, 1.0);
/// 벤 자리·새로 자란 잎끝(0344).
const BLADE_CUT: Color = Color::new(0.80, 0.86, 0.50, 1.0);
const POLLEN: Color = Color::new(1.0, 0.93, 0.52, 1.0);
const POLLEN_TAIL: Color = Color::new(0.86, 0.74, 0.34, 1.0);
const POLLEN_DOWN: Color = Color::new(0.72, 0.66, 0.36, 1.0);

/// 화면에 걸친 칸 범위(왼쪽 위 칸, 오른쪽 아래 다음 칸) — 위로 솟은 풀까지 보이게 한 칸씩 넉넉히.
fn view_cells(cam: Vec2) -> ((i32, i32), (i32, i32)) {
    // 아래로 한 줄 더: 칸 아래쪽에 발을 두고 위로 솟는 것(나무·풀)이 시야 아래 끝에서 갑자기 생기지 않게.
    let (a, (x1, y1)) = crate::view::cells(cam);
    (a, (x1, y1 + 1))
}

/// 칸마다 같은 값이 나오는 작은 난수(풀 높이·꽃가루 자리).
fn hash(x: i32, y: i32, k: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73_856_093)
        ^ (y as u32).wrapping_mul(19_349_663)
        ^ (k as u32).wrapping_mul(83_492_791);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// 큰 풀의 바닥 깔개: 풀밭 칸을 짙은 풀색으로 덮는다(구운 바닥의 꽃·흙길이 풀 포기 사이로 비치지 않게).
/// 풀밭 가장자리는 2px 들여 그려 네모 모서리가 풀 포기에 묻히게 한다. 굽기 그림 바로 위, 배우 아래.
pub(super) fn draw_grass_bed(w: &World, cam: Vec2) {
    let Some(g) = &w.room.grass else { return };
    let ((x0, y0), (x1, y1)) = view_cells(cam);
    for cy in y0..y1 {
        for cx in x0..x1 {
            if !g.cell(cx, cy) {
                continue;
            }
            let l = if g.cell(cx - 1, cy) { 0.0 } else { 2.0 };
            let r = if g.cell(cx + 1, cy) { 0.0 } else { 2.0 };
            let u = if g.cell(cx, cy - 1) { 0.0 } else { 3.0 };
            // 벤 칸은 깔개가 밝다(갓 깎은 풀밭) — 다시 자라면 짙어진다.
            let bed = if g.lying(cx, cy) > 0.5 {
                GRASS_MOWN
            } else {
                GRASS_BED
            };
            draw_rectangle(
                cx as f32 * 16.0 + l,
                cy as f32 * 16.0 + u,
                16.0 - l - r,
                16.0 - u,
                bed,
            );
        }
    }
}

/// 풀 포기 줄을 정렬 목록에 넣는다: 칸마다 두 줄(칸 가운데 줄·칸 아래 줄). 줄의 발 줄보다 위에 선 배우는 그 줄에 아래가 가려진다
/// — 풀밭 안에서는 어디에 서도 한두 줄이 몸 아래쪽을 덮는다(S5 "몸 아래 60%").
pub(super) fn collect_grass(w: &World, list: &mut Vec<(f32, Drawable)>) {
    collect_reeds(w, list);
    let Some(g) = &w.room.grass else { return };
    let ((x0, y0), (x1, y1)) = view_cells(w.adv.cam);
    for cy in y0..y1 {
        for cx in x0..x1 {
            if !g.cell(cx, cy) {
                continue;
            }
            for row in 0..2u8 {
                let base = cy as f32 * 16.0 + 8.0 * (row as f32 + 1.0);
                list.push((base, Drawable::Grass(cx, cy, row)));
            }
        }
    }
}

/// 못의 갈대(T5, 0367 — 지도 글자 `wild::REED_MARK`): 칸마다 두 줄. 자리는 지역 지도에서 바로 읽는다.
fn collect_reeds(w: &World, list: &mut Vec<(f32, Drawable)>) {
    if w.pond.is_none() || w.adv.place != crate::adventure::Place::Wild {
        return;
    }
    let Some(r) = w.adv.region else { return };
    let rows = crate::wild::REGIONS[r].rows;
    let ((x0, y0), (x1, y1)) = view_cells(w.adv.cam);
    for cy in y0.max(0)..y1 + 1 {
        let Some(row) = rows.get(cy as usize) else {
            continue;
        };
        for cx in x0.max(0)..x1 {
            if row.as_bytes().get(cx as usize) != Some(&(crate::wild::REED_MARK as u8)) {
                continue;
            }
            for k in 0..2u8 {
                let base = cy as f32 * 16.0 + 8.0 * (k as f32 + 1.0) - 1.0;
                list.push((base, Drawable::Reed(cx, cy, k)));
            }
        }
    }
}

const REED_DARK: Color = Color::new(0.24, 0.40, 0.26, 1.0);
const REED_MID: Color = Color::new(0.36, 0.55, 0.30, 1.0);
const REED_LIT: Color = Color::new(0.56, 0.70, 0.36, 1.0);
const REED_HEAD: Color = Color::new(0.47, 0.30, 0.17, 1.0);
const REED_HEAD_LIT: Color = Color::new(0.62, 0.42, 0.24, 1.0);

/// 갈대 한 줄: 큰 풀보다 높고 곧은 줄기 다섯, 몇은 부들 이삭. 늘 살랑이고, 배가 곁을 지나면 비켜 눕는다.
pub(super) fn draw_reed_row(w: &World, cx: i32, cy: i32, row: u8) {
    let x0 = cx as f32 * 16.0;
    let base = cy as f32 * 16.0 + 8.0 * (row as f32 + 1.0) - 1.0;
    let boat = w.pilot.map(|p| p.pos);
    if draw_reed_clump(w, cx, cy, row, base, boat) {
        return;
    }
    for i in 0..5 {
        let h = hash(cx, cy, 400 + row as i32 * 8 + i);
        let x = x0 + 1.0 + i as f32 * 3.0 + (h & 1) as f32;
        let tall = 14.0 + ((h >> 3) % 7) as f32 + row as f32 * 2.0;
        let mut lean = (w.time * 1.2 + x * 0.3 + cy as f32).sin() * 0.8;
        if let Some(b) = boat {
            let d = vec2(x - b.x, (base - b.y) * 1.5);
            let r = d.length();
            if r < 22.0 {
                lean += d.x.signum() * 4.0 * (1.0 - r / 22.0);
            }
        }
        // 줄기: 밑에서 위로 한 점씩, 위로 갈수록 기운다(불투명 색만).
        let steps = tall as i32;
        for k in 0..steps {
            let f = k as f32 / tall;
            let px = (x + lean * f * f).round();
            let col = if k < 3 {
                REED_DARK
            } else if (i + k) % 5 == 0 {
                REED_LIT
            } else {
                REED_MID
            };
            draw_rectangle(px, base - k as f32, 1.0, 1.0, col);
        }
        // 부들 이삭(셋에 하나 꼴): 꼭대기 아래 세 점.
        if h.is_multiple_of(3) {
            let px = (x + lean).round();
            let top = base - tall;
            draw_rectangle(px - 1.0, top + 2.0, 2.0, 4.0, REED_HEAD);
            draw_rectangle(px - 1.0, top + 2.0, 1.0, 2.0, REED_HEAD_LIT);
        }
    }
}

/// 갈대 포기 그림(`art::WATER2_REED`, 0382): 한 줄에 한 포기, 위로 갈수록 기우는 살랑임·배가 지나면 비켜 눕기는 옛 줄기와
/// 같다 — 그림을 두 줄 띠로 잘라 띠마다 옆으로 민다(점 크기는 그대로). 그림이 없으면 false.
fn draw_reed_clump(w: &World, cx: i32, cy: i32, row: u8, base: f32, boat: Option<Vec2>) -> bool {
    use crate::art::{WATER2_BOX, WATER2_REED as REED};
    let (_, rw, rh) = WATER2_BOX[REED as usize];
    let h = hash(cx, cy, 400 + row as i32 * 8);
    let x = cx as f32 * 16.0 + 8.0 + ((h & 3) as f32 - 1.5) + row as f32 * 2.0 - 1.0;
    let mut lean = (w.time * 1.2 + x * 0.3 + cy as f32).sin() * 0.8;
    if let Some(b) = boat {
        let d = vec2(x - b.x, (base - b.y) * 1.5);
        let r = d.length();
        if r < 22.0 {
            lean += d.x.signum() * 4.0 * (1.0 - r / 22.0);
        }
    }
    let flip = h & 4 != 0;
    let top = base - rh + 1.0;
    let mut y = 0.0;
    while y < rh {
        let band = (y, (y + 2.0).min(rh));
        let f = 1.0 - (y + 1.0) / rh;
        let dx = (lean * 1.5 * f * f).round();
        let at = vec2((x - (rw / 2.0).floor() + dx).round(), top + y);
        if !crate::art::draw_water2_band(REED, band, at, band.1 - band.0, flip) {
            return false;
        }
        y += 2.0;
    }
    draw_waterline(
        w,
        vec2(x, base + 1.0),
        4.0,
        (cx * 7 + cy * 3 + row as i32) as f32,
    );
    true
}

/// 물에 선 것의 밑(0382, PoE의 "접촉 지우기"를 도트로 — KB `reference/rendering/path-of-exile-renderer-sannikov.md`):
/// 그림의 맨 아래 한 줄을 물빛으로 덮어 잠긴 것처럼 하고(물마루 몇 점은 거품), 그 아래에 젖은 어두운 테 한 줄,
/// 양옆엔 찰랑이는 거품 조각. 물에 붙인 스티커처럼 보이던 것(둑 통나무·다리·갈대)을 물에 꽂힌 것으로. 불투명 색만.
/// `feet`는 그림의 아래 가장자리(맨 아래 줄은 `feet.y - 1`), `half`는 덮을 반 너비, `seed`는 물결 위상.
pub(super) fn draw_waterline(w: &World, feet: Vec2, half: f32, seed: f32) {
    let deep = w
        .room
        .deep
        .iter()
        .any(|d| (feet.x - d.x).abs() <= 8.0 && (feet.y - 1.0 - d.y).abs() <= 8.0);
    let (lip, rim) = if deep {
        (WATER_LIP_DEEP, WATER_RIM_DEEP)
    } else {
        (WATER_LIP, WATER_RIM)
    };
    let t = w.time;
    let (fx, fy) = (feet.x.round(), feet.y.round());
    let half = half.round();
    for i in -half as i32..=half as i32 {
        let x = fx + i as f32;
        // 물마루: 천천히 옆으로 흐르는 물결의 꼭대기만 밝다(KB — 물결 마루에만 빛).
        let crest = (x * 0.55 + t * 1.6 + seed).sin() > 0.6;
        draw_rectangle(x, fy - 1.0, 1.0, 1.0, if crest { FOAM } else { lip });
        if i.abs() < half as i32 {
            draw_rectangle(x, fy, 1.0, 1.0, rim);
        }
    }
    // 양옆에서 밀려왔다 물러나는 거품 조각(길이 0..2, 양쪽이 엇갈린다).
    for side in [-1.0f32, 1.0] {
        let lap = ((t * 2.2 + seed + side).sin() * 1.5 + 1.0).round().max(0.0);
        if lap > 0.0 {
            let x0 = if side < 0.0 {
                fx - half - lap
            } else {
                fx + half + 1.0
            };
            draw_rectangle(x0, fy - 1.0, lap, 1.0, FOAM);
        }
    }
}

/// 물에 잠긴 줄의 물빛(굽기 `terrain::water_px`의 얕은 MID·깊은 D_MID)과 그 아래 젖은 테(RIM·D_RIM).
const WATER_LIP: Color = Color::new(46.0 / 255.0, 100.0 / 255.0, 118.0 / 255.0, 1.0);
const WATER_LIP_DEEP: Color = Color::new(26.0 / 255.0, 62.0 / 255.0, 82.0 / 255.0, 1.0);
const WATER_RIM: Color = Color::new(24.0 / 255.0, 44.0 / 255.0, 56.0 / 255.0, 1.0);
const WATER_RIM_DEEP: Color = Color::new(14.0 / 255.0, 30.0 / 255.0, 42.0 / 255.0, 1.0);

/// 숲 가장자리 나무(0344): 들판(2장)의 두꺼운 바깥 벽 중 바닥에 닿은 칸에 팩의 둥근 나무를 드문드문 세운다 —
/// 잎 무늬 벽만으로는 납작했다(사장 ◆1 "디테일이 없음 — 에셋을 더 활용"). 밑동은 벽 칸 안이라 걷는 길을 막지 않는다.
/// 벼랑 옆면(한 칸 두께)에는 세우지 않는다. 자리는 칸 해시로 늘 같다.
/// 숲 가장자리 나무의 잎이 옆 바닥 칸 위로 나가도 되는 너비(px) — 잎 가장자리의 듬성한 몇 점만.
const EDGE_TREE_HANG: f32 = 6.0;

pub(super) fn collect_edge_trees(w: &World, list: &mut Vec<(f32, Drawable)>) {
    // 줄기 속(수관 마을, 0384)·씨앗 굴(0419)은 숲이 아니다.
    if w.adv.place != crate::adventure::Place::Wild
        || matches!(
            w.adv.region,
            Some(crate::wild::TRUNK | crate::wild::SEED_CELLAR)
        )
    {
        return;
    }
    let Some(g) = &w.room.grid else { return };
    let wall = |x: i32, y: i32| g.get_i(x, y) == crate::map::Cell::Wall;
    let ((x0, y0), (x1, y1)) = view_cells(w.adv.cam);
    // 수관 마을의 큰 줄기 칸(`wild::TRUNK_MARK`)은 숲이 아니다 — 줄기 그림(`render/canopy.rs`)이 덮는다(0384).
    let rows = w.adv.region.map(|r| crate::wild::REGIONS[r].rows);
    let trunk = |x: i32, y: i32| {
        x >= 0
            && y >= 0
            && rows.is_some_and(|rs| {
                rs.get(y as usize)
                    .and_then(|r| r.as_bytes().get(x as usize))
                    .is_some_and(|b| *b == crate::wild::TRUNK_MARK as u8)
            })
    };
    // 숲 = 겹겹이 선 나무(0345 — Sunnyside 예제 화면의 숲은 잎 무늬 바탕이 아니라 둥근 나무를 엇갈려 겹쳐 세운 것이다).
    // 벽 칸마다 한 그루, 줄마다 반 칸 엇갈리게. 북쪽 가장자리 줄은 비운다(나무가 길 위로 솟아 걷는 몸을 가린다 —
    // 아래 줄 나무의 잎이 그 칸을 덮는다).
    for cy in y0..y1 + 3 {
        for cx in x0 - 1..x1 + 2 {
            if !wall(cx, cy) || trunk(cx, cy) {
                continue;
            }
            // 바로 아래가 바닥인 칸은 흙 앞면이다(3/4 벼랑) — 나무는 그 뒤 칸, 벼랑 위 풀밭에 선다(예제 화면의 섬 숲처럼
            // 앞면은 트이고 앞줄 밑동은 풀 입술 위).
            if !wall(cx, cy + 1) {
                continue;
            }
            // 길목(지도 끝의 나가는 길) 곁은 비운다: 나무가 서면 길목이 숲에 막혀 "나갈 수 있는 길"로 안 읽혔다(◆4 사장
            // "맵 간 이동 시 뚫려 있지 않아서 길로 보이지 않음"). 나무는 발에서 위로 두 칸쯤 솟으니 그만큼 아래 줄까지 본다.
            if w.way_cells
                .iter()
                .any(|&(x, y)| (x - cx).abs() <= 2 && (cy - 2..=cy + 1).contains(&y))
            {
                continue;
            }
            let h = hash(cx, cy, 300);
            let front = !wall(cx, cy + 2);
            // 두 칸 두께 숲(윗줄 + 앞면)만 윗줄에도 세운다 — 그 밖의 북쪽 가장자리는 아래 줄 잎이 덮는다.
            if !wall(cx, cy - 1) && !front {
                continue;
            }
            // 안쪽은 열에 하나쯤 비워 어두운 숲바닥이 비친다. 앞줄은 다섯에 하나.
            if h.is_multiple_of(if front { 5 } else { 10 }) {
                continue;
            }
            // 옆이 바닥인 칸(좁은 벽 띠의 가장자리): 잎(32px)이 바닥 위로 반쯤 나가 허공에 뜬 것처럼 보였다(◆4 사장
            // "좁은 곳에 나무가 두 그루 있어서 나무 반쪽이 땅을 벗어나서 공중에 떠 있는 것 같은 곳"). 양옆이 다 바닥이면
            // 세우지 않고, 한쪽이면 잎이 그쪽으로 `EDGE_TREE_HANG`까지만 나가게 발을 안쪽으로 당긴다.
            let (open_l, open_r) = (!wall(cx - 1, cy), !wall(cx + 1, cy));
            if open_l && open_r {
                continue;
            }
            let shift = if cy.rem_euclid(2) == 1 { 8.0 } else { 0.0 };
            let jx = (h >> 4 & 7) as f32 - 3.5;
            let jy = (h >> 8 & 3) as f32;
            let x0 = cx as f32 * 16.0;
            let half = crate::art::SUNNY_TREE.0 / 2.0;
            let mut fx = x0 + 4.0 + shift + jx;
            if open_l {
                fx = fx.max(x0 + half - EDGE_TREE_HANG);
            }
            if open_r {
                fx = fx.min(x0 + 16.0 - half + EDGE_TREE_HANG);
            }
            let foot = vec2(fx, cy as f32 * 16.0 + if front { 13.0 } else { 9.0 + jy });
            // 앞줄은 밝게, 그 뒤는 조금 어둡게.
            let inner = !front;
            list.push((foot.y, Drawable::EdgeTree(foot, inner, h >> 12 & 1 == 1)));
        }
    }
}

/// 풀 포기 한 줄(칸 너비, 잎 여덟). 잎은 뿌리·허리·끝 세 마디로 휘어 그린다(0344 — 한 덩어리로 1px 흔들리던 것은 안 읽혔다).
/// 휘는 것 셋: 늘 살랑이는 것, 들판을 가로질러 지나가는 바람결(지나는 자리의 잎끝이 밝아진다), 풀 속의 몸 — 둘레 잎이
/// 몸에서 비켜 갈라지고 움직이면 떤다(숨은 적이 풀로 보인다). 벤 칸은 끝이 옅은 밑동과 떨어진 잎 몇 장, 다시 자랄 때는 자라 오른다.
pub(super) fn draw_grass_row(w: &World, cx: i32, cy: i32, row: u8) {
    let Some(g) = &w.room.grass else { return };
    let x0 = cx as f32 * 16.0;
    let base = cy as f32 * 16.0 + 8.0 * (row as f32 + 1.0);
    let lying = g.lying(cx, cy);
    // 풀 속의 몸: 자리와 움직이나.
    let mut bodies: Vec<(Vec2, bool)> = w
        .enemies
        .iter()
        .filter(|e| e.alive)
        .map(|e| (e.pos, true))
        .collect();
    if w.player.on_foot() {
        let moving = (w.player.pos - w.player.prev_pos).length_squared() > 0.01;
        bodies.push((w.player.pos, moving));
    }
    if let Some(n) = &w.npc {
        bodies.push((n.pos, (n.pos - n.prev_pos).length_squared() > 0.01));
    }
    if let Some(c) = &w.companion {
        bodies.push((c.pos, (c.pos - c.prev_pos).length_squared() > 0.01));
    }
    if let Some(h) = w.helper.filter(|h| h.height() < 4.0) {
        bodies.push((h.c.pos, true));
    }
    bodies.retain(|(p, _)| (p.y - base).abs() < 20.0 && (p.x - x0 - 8.0).abs() < 28.0);
    for i in 0..8 {
        let h = hash(cx, cy, row as i32 * 8 + i);
        let x = x0 + i as f32 * 2.0;
        let tall = 9.0 + (h % 6) as f32;
        let stub = 2.0 + (h >> 4 & 1) as f32;
        let height = (tall + (stub - tall) * lying).round();
        let low = (height * 0.4).floor().max(1.0);
        if lying >= 1.0 {
            // 밑동: 짧게 몇 포기만(줄로 늘어서 보이지 않게 셋에 하나는 비우고 위아래로 흩는다), 벤 끝은 옅다.
            if h.is_multiple_of(3) {
                continue;
            }
            let y = base - (h >> 9 & 3) as f32;
            draw_rectangle(x, y - height, 1.0, height, BLADE_ROOT);
            draw_rectangle(x, y - height, 1.0, 1.0, BLADE_CUT);
            continue;
        }
        // 늘 살랑이는 것(아주 작게) + 지나가는 바람결(왼쪽 위에서 오른쪽 아래로 쓸고 간다, 4초에 한 번).
        let idle = (w.time * 1.6 + x * 0.35 + cy as f32 * 1.3).sin() * 0.7;
        let ph = (w.time * 0.25 - x * 0.0035 - base * 0.0025).rem_euclid(1.0);
        let gust = if ph < 0.16 {
            (ph / 0.16 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let mut lean = idle + gust * 2.6;
        let mut bright = gust > 0.55;
        for (p, moving) in &bodies {
            let d = vec2(x + 1.0 - p.x, (base - p.y) * 1.6);
            let r = d.length();
            if r < 16.0 {
                let k = 1.0 - r / 16.0;
                lean += d.x.signum() * 3.5 * k;
                if *moving {
                    lean += (w.time * 22.0 + i as f32 * 1.7).sin() * 1.2 * k;
                    bright |= k > 0.4;
                }
            }
        }
        let lean = lean * (1.0 - lying);
        let (mid, top) = ((lean * 0.45).round(), lean.round());
        let upper = height - low;
        let half = (upper * 0.5).floor().max(1.0);
        draw_rectangle(x, base - low, 2.0, low, BLADE_ROOT);
        draw_rectangle(x + mid, base - low - half, 2.0, half, BLADE);
        draw_rectangle(x + top, base - height, 2.0, upper - half, BLADE);
        if bright {
            draw_rectangle(x + top, base - height, 2.0, 2.0, BLADE_TIP);
        } else if h & 0x100 != 0 {
            draw_rectangle(x + top, base - height, 1.0, 2.0, BLADE_TIP);
        }
        if lying > 0.0 && h & 0x200 != 0 {
            // 다시 자라는 중: 끝이 아직 옅다.
            draw_rectangle(x + top, base - height, 1.0, 1.0, BLADE_CUT);
        }
    }
    // 벤 칸: 떨어진 잎 두 장(다시 자랄수록 사라진다).
    if lying > 0.5 {
        for k in 0..2 {
            let h = hash(cx, cy, 40 + row as i32 * 2 + k);
            let lx = x0 + 1.0 + (h % 12) as f32;
            let ly = base - 1.0 - (h >> 4 & 3) as f32;
            let c = if h & 0x40 != 0 { BLADE } else { BLADE_TIP };
            draw_rectangle(lx, ly, 3.0 + (h >> 7 & 1) as f32, 1.0, c);
        }
    }
}

/// 맴도는 바람의 꽃가루: 바람 칸마다 셋, 미는 쪽으로 흐르는 짧은 줄기(머리가 밝고 꼬리가 길수록 센 바람 — 점만으로는
/// 쪽이 안 읽혔다). 잦아들기 전에 먼저 줄기가 짧아지며 가라앉고, 잦아든 동안은 바닥에 점으로 내려앉아 있다 —
/// 입자만 보고 틈을 읽는다. 배우 위에 그린다(공중에 뜬 것).
pub(super) fn draw_pollen(w: &World, cam: Vec2) {
    let Some(wind) = &w.room.wind else { return };
    let ((x0, y0), (x1, y1)) = view_cells(cam);
    let blow = t::WIND_PERIOD - t::WIND_LULL;
    let ph = w.time.rem_euclid(t::WIND_PERIOD);
    // 꽃가루가 흘러온 길이: 부는 동안만 는다(잦아들면 그 자리에 멎는다 — 다시 불 때 튀지 않는다).
    let run = t::WIND_STRONG * ((w.time / t::WIND_PERIOD).floor() * blow + ph.min(blow));
    let down = crate::wild::settle(w.time);
    for ((cx, cy), dir) in wind.cells() {
        if cx < x0 || cx >= x1 || cy < y0 || cy >= y1 {
            continue;
        }
        let c = vec2(cx as f32 * 16.0 + 8.0, cy as f32 * 16.0 + 8.0);
        let side = vec2(-dir.y, dir.x);
        for k in 0..3 {
            let h = hash(cx, cy, 100 + k);
            let along = ((run + (h % 480) as f32 * 0.1) % 32.0) - 16.0;
            let across = ((h >> 9) % 13) as f32 - 6.0;
            let lift = (1.0 - down) * (5.0 + ((h >> 14) % 5) as f32);
            let p = c + dir * along + side * across - vec2(0.0, lift);
            let (x, y) = (p.x.round(), p.y.round());
            if down >= 1.0 {
                draw_rectangle(x, y, 1.0, 1.0, POLLEN_DOWN);
            } else {
                // 꼬리: 다 불 때 여섯 점, 가라앉을수록 짧게.
                let len = (6.0 * (1.0 - down)).round() as i32;
                for j in (1..=len).rev() {
                    let q = (p - dir * j as f32).round();
                    draw_rectangle(q.x, q.y, 1.0, 1.0, POLLEN_TAIL);
                }
                draw_rectangle(x, y, 1.0, 1.0, POLLEN);
            }
        }
    }
}

const HERD: Color = Color::new(0.70, 0.86, 0.50, 1.0);
const HERD_LIT: Color = Color::new(0.86, 0.95, 0.64, 1.0);
pub(super) const HERD_EDGE: Color = Color::new(0.24, 0.40, 0.20, 1.0);
const HERD_EYE: Color = Color::new(0.10, 0.08, 0.10, 1.0);
const NEST: Color = Color::new(0.50, 0.40, 0.24, 1.0);
const NEST_DARK: Color = Color::new(0.36, 0.28, 0.17, 1.0);
/// 무리 하나하나의 자리(지킬 것 가운데에서). 버팀 칸 수만큼 앞에서부터 그린다.
const HERD_SPOTS: [(f32, f32); 5] = [
    (-5.0, -2.0),
    (4.0, -3.0),
    (-1.0, 3.0),
    (7.0, 2.0),
    (-8.0, 3.0),
];
/// 어린 들쥐 그림(11px 너비, 0359)일 때의 자리 — 벌레 자리로는 한 덩어리가 되어 몇 마리인지 안 세어진다(스크린숏).
const PUP_SPOTS: [(f32, f32); 5] = [
    (-8.0, -3.0),
    (7.0, -4.0),
    (-1.0, 3.0),
    (10.0, 3.0),
    (-11.0, 5.0),
];

/// 지키기: 털기가 파헤치는 진행 중 가장 많이 찬 것(0..1). 싸움 중이 아니거나 파헤치는 것이 없으면 `None`.
pub(super) fn guard_dig(w: &World) -> Option<f32> {
    w.guard.as_ref().filter(|g| g.live())?;
    w.enemies
        .iter()
        .filter(|e| e.alive)
        .filter_map(|e| e.raid.and_then(|r| r.digging()))
        .reduce(f32::max)
}

/// 갇힌 무리(지키기의 지킬 것): 밟힌 풀 자리 + 버팀 칸 수만큼의 어린 들쥐(`hill.png`, 0359 — 없으면 진딧물 꼴 벌레). 깎이면 잠깐 떨고,
/// 털리면 빈 자리만, 지켜 내면 통통 뛴다. 바닥 다음, 배우 앞(작고 낮아서 정렬하지 않는다).
pub(super) fn draw_guard(w: &World) {
    let Some(g) = w.guard.as_ref() else {
        return;
    };
    if crate::lore::site_of(w.adv.region) == Some(crate::atlas::WATER) {
        draw_cargo(w, g);
        return;
    }
    if w.lift.is_some() {
        super::canopy::draw_lift_crank(w, g);
        return;
    }
    if crate::lore::site_of(w.adv.region) == Some(crate::atlas::CANOPY) {
        draw_knot_rope(w, g);
        return;
    }
    if crate::lore::site_of(w.adv.region) == Some(crate::atlas::BEYOND) {
        super::ridge::draw_cocoons(w, g);
        return;
    }
    let c = g.at.round();
    // 밟힌 풀 자리 — 들쥐 그림이면 넓게(무리가 그 안에 앉는다).
    let k = if crate::art::has_hill_art() { 1.5 } else { 1.0 };
    draw_ellipse(c.x, c.y + 1.0, 13.0 * k, 7.0 * k, 0.0, NEST_DARK);
    draw_ellipse(c.x, c.y + 1.0, 11.0 * k, 5.5 * k, 0.0, NEST);
    for i in 0..7 {
        // 지푸라기(덩어리가 아니라 가닥).
        let a = i as f32 * 0.9 + 0.4;
        let p = c + vec2(a.cos() * 9.0 * k, a.sin() * 4.0 * k + 1.0);
        draw_rectangle(p.x.round(), p.y.round(), 3.0, 1.0, NEST_DARK);
    }
    let shake = if g.shaken < 0.4 {
        ((w.time * 40.0).sin() * 1.5).round()
    } else {
        0.0
    };
    let held = g.end == Some(crate::wild::GuardEnd::Held);
    let pups = crate::art::has_hill_art();
    let mut spots: Vec<(usize, &(f32, f32))> = if pups { &PUP_SPOTS } else { &HERD_SPOTS }
        .iter()
        .take(g.sturdy as usize)
        .enumerate()
        .collect();
    // 뒤(위)에 있는 것부터 — 그림이 서로 겹친다.
    spots.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
    for (i, (dx, dy)) in spots {
        let hop = if held {
            ((w.time * 6.0 + i as f32 * 1.3).sin().max(0.0) * 3.0).round()
        } else {
            ((w.time * 2.0 + i as f32).sin() * 0.6).round().abs()
        };
        let p = vec2((c.x + dx + shake).round(), (c.y + dy - hop).round());
        let pose = if g.shaken < 0.4 {
            crate::art::HILL_PUP_HUDDLE
        } else {
            crate::art::HILL_PUP_SIT
        };
        draw_herd(p, if i % 2 == 0 { 1.0 } else { -2.0 }, pose);
    }
}

/// 연결 자리의 줄(M6 C-3): 말뚝 밑동에 감긴 바퀴 = 버팀(갉히면 하나씩 준다), 수수 쪽으로 늘어진 한 가닥.
/// 송충이가 갉는 동안(`shaken`) 떨린다. 말뚝 몸은 정렬 그리기(`render/canopy.rs standing_things`).
fn draw_knot_rope(w: &World, g: &crate::wild::Guard) {
    let shake = if g.shaken < 0.4 {
        ((w.time * 40.0).sin() * 1.0).round()
    } else {
        0.0
    };
    let c = (g.at + vec2(shake, 5.0)).round();
    for k in 0..g.sturdy as i32 {
        let y = c.y - k as f32 * 2.0;
        draw_rectangle(c.x - 4.0, y, 8.0, 1.0, SACK_EDGE);
        draw_rectangle(c.x - 3.0, y - 1.0, 6.0, 1.0, ROPE);
    }
    // 수수 손으로 가는 가닥(수수는 말뚝 오른쪽 아래 — `World::knot_susu`). 셋째 자리는 수수가 손을 떼고 동행(0408).
    let held = w.adv.lore.knots_part() < 2;
    for i in (0..8).filter(|_| held) {
        let t = i as f32 / 8.0;
        let sag = (t * std::f32::consts::PI).sin() * 2.0;
        draw_rectangle(
            (c.x + 4.0 + t * 8.0).round(),
            (c.y - 1.0 + sag).round(),
            1.0,
            1.0,
            ROPE,
        );
    }
}

const SACK: Color = Color::new(0.74, 0.60, 0.40, 1.0);
const SACK_LIT: Color = Color::new(0.88, 0.78, 0.56, 1.0);
const SACK_EDGE: Color = Color::new(0.32, 0.22, 0.13, 1.0);
const PLANK: Color = Color::new(0.50, 0.34, 0.20, 1.0);
const ROPE: Color = Color::new(0.86, 0.74, 0.46, 1.0);

/// 나루의 짐(0364, W-4 "그게 겨울 양식이야"): 판자 깔개 위 자루 넷 — 버팀 하나에 자루 하나, 털리면 하나씩 준다.
/// 그림 원본이 오기 전의 코드 그림(사장 설문 — 나루 그림). 자루 위로 도토리 둘이 비죽 나와 있다.
fn draw_cargo(w: &World, g: &crate::wild::Guard) {
    const SACKS: [(f32, f32); 4] = [(-6.0, -3.0), (5.0, -4.0), (-1.0, 1.0), (8.0, 2.0)];
    let c = g.at.round();
    // 판자 깔개(가로 판 셋, 틈은 어둡게) — 그림(0382)이 있으면 그림.
    let art = crate::art::draw_water2_art(crate::art::WATER2_PALLET, c + vec2(0.0, 7.0), false, 0);
    if !art {
        draw_rectangle(c.x - 14.0, c.y - 2.0, 28.0, 9.0, SACK_EDGE);
        for i in 0..3 {
            draw_rectangle(c.x - 13.0, c.y - 1.0 + i as f32 * 3.0, 26.0, 2.0, PLANK);
        }
    }
    let shake = if g.shaken < 0.4 {
        ((w.time * 40.0).sin() * 1.5).round()
    } else {
        0.0
    };
    let mut spots: Vec<&(f32, f32)> = SACKS.iter().take(g.sturdy as usize).collect();
    spots.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (dx, dy) in spots {
        let p = vec2((c.x + dx + shake).round(), (c.y + dy).round());
        if art
            && crate::art::draw_water2_art(
                crate::art::WATER2_SACK,
                p + vec2(0.0, 4.0),
                *dx > 0.0,
                0,
            )
        {
            continue;
        }
        // 자루: 테두리 → 몸 → 밝은 어깨 → 묶은 끈 → 끈 위로 비죽 나온 도토리.
        draw_rectangle(p.x - 4.0, p.y - 4.0, 8.0, 8.0, SACK_EDGE);
        draw_rectangle(p.x - 5.0, p.y - 2.0, 10.0, 5.0, SACK_EDGE);
        draw_rectangle(p.x - 3.0, p.y - 3.0, 6.0, 6.0, SACK);
        draw_rectangle(p.x - 4.0, p.y - 1.0, 8.0, 3.0, SACK);
        draw_rectangle(p.x - 3.0, p.y - 3.0, 3.0, 1.0, SACK_LIT);
        draw_rectangle(p.x - 2.0, p.y - 5.0, 4.0, 1.0, ROPE);
        draw_rectangle(p.x - 1.0, p.y - 7.0, 2.0, 2.0, SEED_EDGE);
        draw_rectangle(p.x - 1.0, p.y - 7.0, 1.0, 1.0, SEED);
    }
}

/// 무리 하나: 어린 들쥐 그림(`hill.png`, 0359 — `pose`는 `HILL_PUP_*`, 왼쪽을 보면 뒤집는다), 그림이 없으면 진딧물 꼴
/// 코드 그림. `p`는 몸 가운데(코드 그림의 자리) — 그림은 그 3px 아래에 발을 딛는다.
pub(super) fn draw_herd(p: Vec2, eye: f32, pose: u32) {
    if !crate::art::draw_hill_art(pose, p + vec2(0.0, 3.0), eye < 0.0, WHITE) {
        draw_herd_bug(p, eye);
    }
}

/// 무리 벌레 하나(진딧물 꼴, 6×6 십자 + 빛 점 + 눈). `eye` = 눈의 x 자리(오른쪽 보기 1, 왼쪽 보기 -2).
pub(super) fn draw_herd_bug(p: Vec2, eye: f32) {
    draw_rectangle(p.x - 3.0, p.y - 2.0, 6.0, 4.0, HERD_EDGE);
    draw_rectangle(p.x - 2.0, p.y - 3.0, 4.0, 6.0, HERD_EDGE);
    draw_rectangle(p.x - 2.0, p.y - 2.0, 4.0, 4.0, HERD);
    draw_rectangle(p.x - 2.0, p.y - 2.0, 2.0, 1.0, HERD_LIT);
    draw_rectangle(p.x + eye, p.y - 1.0, 1.0, 1.0, HERD_EYE);
}

/// 풀린 뒤의 무리(0352): 지킬 것 자리에서 여섯이 저마다 다른 쪽으로 걸어 나갔다 돌아온다(갈래마다 박자가 다르다).
/// 길은 그 쪽으로 벽에 닿기 전까지(`HERD_ROAM` 안) — 벽을 넘지 않는다. 그림은 지키기의 벌레 그대로, 걷는 동안 통통.
pub(super) fn draw_herd_home(w: &World) {
    const HERD_ROAM: f32 = 52.0;
    let Some(c) = w.herd_home() else { return };
    for i in 0..6 {
        let a = i as f32 * 1.05 + 0.3;
        let dir = vec2(a.cos(), a.sin() * 0.8).normalize();
        let mut reach = 0.0;
        while reach < HERD_ROAM && !w.room.is_solid(c + dir * (reach + 4.0), 3.0) {
            reach += 4.0;
        }
        let period = 7.0 + i as f32 * 1.3;
        let ph = ((w.time + i as f32 * 2.7) / period).fract();
        // 나가며 걷고(0..0.4) · 잠깐 서고 · 돌아오며 걷고(0.5..0.9) · 잠깐 선다.
        let (k, walking) = match ph {
            p if p < 0.4 => (p / 0.4, true),
            p if p < 0.5 => (1.0, false),
            p if p < 0.9 => (1.0 - (p - 0.5) / 0.4, true),
            _ => (0.0, false),
        };
        let hop = if walking {
            ((w.time * 9.0 + i as f32).sin().abs() * 1.5).round()
        } else {
            0.0
        };
        let p = (c + dir * reach * k).round() - vec2(0.0, hop);
        draw_ellipse(
            p.x,
            p.y + 3.0 + hop,
            4.0,
            1.2,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
        let eye = if dir.x < 0.0 && ph < 0.5 || dir.x >= 0.0 && ph >= 0.5 {
            -2.0
        } else {
            1.0
        };
        let pose = if walking {
            crate::art::HILL_PUP_WALK + ((w.time * 6.0 + i as f32) as u32 % 2)
        } else {
            crate::art::HILL_PUP_SIT
        };
        draw_herd(p, eye, pose);
    }
}

const SEED: Color = Color::new(0.80, 0.56, 0.26, 1.0);
const SEED_LIT: Color = Color::new(0.98, 0.84, 0.52, 1.0);
const SEED_EDGE: Color = Color::new(0.30, 0.18, 0.10, 1.0);
const PAW: Color = Color::new(0.24, 0.16, 0.09, 1.0);

/// 읽을 것(0342, 임시 그림 — 그림이 오면 바꾼다): 바닥 다음, 배우 앞. 낯선 씨앗은 어두운 외곽선 + 밝은 몸의 도토리꼴
/// 알(풀 위에서 명도로 읽힌다, KB "눈에 띄어야 하는 물체" — 들꽃보다 크고 꽃잎이 없다), 맴도는 발자국은 한 바퀴 도는
/// 작은 발 열둘(짙은 발바닥 + 발가락). 아직 안 읽은 것은 1.6초마다 짧은 반짝(자리마다 어긋나게). 줍는 것의 표시
/// (`draw_pickup_mark`의 퍼지는 고리)는 쓰지 않는다 — 줍는 것이 아니라 포포가 읽는 자리다. 씨앗은 읽으면 포포가
/// 챙긴다(없어진다), 발자국은 남는다.
pub(super) fn draw_reads(w: &World) {
    let Some(site) = crate::lore::site_of(w.adv.region) else {
        return;
    };
    let unread: Vec<(usize, Vec2)> = w.reads_here();
    for (i, r) in crate::lore::READS.iter().enumerate() {
        if r.site != site {
            continue;
        }
        let Some(at) = w.wild_marks.iter().find(|(m, _)| *m == r.mark).map(|m| m.1) else {
            continue;
        };
        let c = at.round();
        let open = unread.iter().any(|(k, _)| *k == i);
        let reading = w.reading.is_some_and(|q| q.read == i && !q.told);
        if i == crate::lore::MARK {
            draw_mark_stone(w, c, w.adv.lore.found(i));
        } else if i == crate::lore::CIRCLING {
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                let p = (c + vec2(a.cos() * 15.0, a.sin() * 8.0)).round();
                // 발 하나 = 짙은 발바닥(2×2) + 돌아가는 쪽의 발가락 점 하나.
                draw_rectangle(p.x, p.y, 2.0, 2.0, PAW);
                let d = vec2(-a.sin(), a.cos() * 0.5).normalize_or_zero();
                let q = (p + vec2(0.5, 0.5) + d * 2.5).round();
                draw_rectangle(q.x, q.y, 1.0, 1.0, PAW);
            }
        } else if crate::lore::BLOOMS.contains(&i) {
            // 언덕 꽃(0354): 그림은 씨앗 자리의 자람이 맡는다(아래) — 반짝만.
        } else if i == crate::lore::STONE {
            // 참나무 뿌리 곁의 방울과 돌(G-6, 0425): 받은 그림(`garden.png`) — 읽기 전에도 그 자리에 있다(그냥 돌·풀).
            draw_bell_stone(c);
        } else if i == crate::lore::PILLAR {
            // 못 바닥의 돌기둥(0374): 몸은 정렬 그리기(`Drawable::Pillar`) — 반짝만.
        } else if i == crate::lore::JAM {
            // 둑 밑의 걸린 가지 더미(W-3): 언덕에서 떠내려온 우리 가지 셋이 물목 밑에 엉겨 있다 — 다루가 풀릴 때까지(그 뒤엔
            // 걷어서 둑 한쪽에 쌓았다 — `draw_branch_heap`).
            if w.branch_heap().is_none() {
                draw_branch_pile(c);
            }
        } else if crate::lore::DRY.contains(&i) {
            // 마른 개울(W-2): 웅덩이·바위는 지형이 그린다 — 반짝만. 물고기는 남쪽 웅덩이에 늘 몰려 있다.
            if i == crate::lore::DRY[1] {
                draw_crowded_fish(c, w.time);
            }
        } else if open || reading {
            draw_read_seed(c);
        } else if crate::lore::SEEDS.contains(&i) {
            let g = w.adv.lore.grown(i);
            if g >= crate::errands::GROW_FULL {
                draw_bloom_clump(c, i, w.time);
            } else {
                draw_sprout(c, g, i, w.time);
            }
        }
        if open {
            draw_read_glint(c - vec2(-3.0, 5.0), w.time + i as f32 * 0.53);
        }
    }
}

const FISH: Color = Color::new(0.86, 0.58, 0.30, 1.0);
const FISH_LIT: Color = Color::new(0.99, 0.86, 0.58, 1.0);

/// 마른 나룻가의 낚싯대(W-1): 손에서 동쪽 위로 뻗은 대 + 끝에서 바닥까지 늘어진 줄(느리게 흔들린다).
/// 모두 불투명한 점(KB 픽셀 노트 — 반투명 선은 바닥과 섞여 흐려진다).
pub fn draw_fishing_rod(at: Vec2, t: f32) {
    const ROD: Color = Color::new(0.46, 0.31, 0.18, 1.0);
    const LINE: Color = Color::new(0.82, 0.80, 0.72, 1.0);
    let hand = (at + vec2(4.0, -5.0)).round();
    let tip = (at + vec2(15.0, -13.0)).round();
    draw_line(hand.x, hand.y, tip.x, tip.y, 1.0, ROD);
    let sway = ((t * 1.3).sin() * 1.0).round();
    let end = vec2(tip.x + 1.0 + sway, at.y + 4.0);
    draw_line(tip.x + 0.5, tip.y, end.x + 0.5, end.y, 1.0, LINE);
}

/// 물 없는 쪽(북쪽, 개울 위)으로 머리를 둔 물고기 셋(W-2 "몰려 있는 물고기"): 읽을 것 `y` 곁 웅덩이(두 칸 오른쪽·한 칸 아래)의
/// 물속 그림자. 몸 2×5 + 위쪽 머리의 밝은 점 + 꼬리 지느러미가 느리게 흔들린다. 불투명 색만(KB).
fn draw_crowded_fish(read: Vec2, t: f32) {
    // 위에서 본 물고기 셋, 모두 머리를 북쪽(물이 오던 마른 쪽)으로: 따뜻한 몸 + 밝은 등줄 + 갈라진 꼬리.
    // 물빛 위에서 몸이 밝아야 "물고기"로 읽힌다 — 어두운 점은 가지·돌로 읽혔다(스크린숏).
    let pool = read + vec2(32.0, 14.0);
    for (k, off) in [vec2(-7.0, 1.0), vec2(0.0, -3.0), vec2(7.0, 2.0)]
        .into_iter()
        .enumerate()
    {
        let p = (pool + off).round();
        let sway = ((t * 2.2 + k as f32 * 1.9).sin() * 1.2).round();
        draw_rectangle(p.x, p.y - 4.0, 1.0, 1.0, FISH_LIT);
        draw_rectangle(p.x - 1.0, p.y - 3.0, 3.0, 3.0, FISH);
        draw_rectangle(p.x, p.y - 3.0, 1.0, 3.0, FISH_LIT);
        draw_rectangle(p.x, p.y, 1.0, 1.0, FISH);
        draw_rectangle(p.x - 1.0 + sway, p.y + 1.0, 1.0, 1.0, FISH);
        draw_rectangle(p.x + 1.0 + sway, p.y + 1.0, 1.0, 1.0, FISH);
    }
}

const STEM: Color = Color::new(0.24, 0.48, 0.22, 1.0);
const LEAF: Color = Color::new(0.46, 0.72, 0.30, 1.0);
const BUD: Color = Color::new(0.90, 0.86, 0.56, 1.0);
const FLOWER_EYE: Color = Color::new(0.98, 0.82, 0.30, 1.0);
/// 언덕 꽃 셋의 꽃잎(어귀 · 큰 풀 · 가장자리 — 바람빛 · 해빛 · 물빛)과 그 외곽선.
const PETALS: [(Color, Color); 3] = [
    (
        Color::new(0.86, 0.92, 0.98, 1.0),
        Color::new(0.42, 0.52, 0.66, 1.0),
    ),
    (
        Color::new(0.98, 0.74, 0.40, 1.0),
        Color::new(0.58, 0.32, 0.14, 1.0),
    ),
    (
        Color::new(0.72, 0.66, 0.96, 1.0),
        Color::new(0.34, 0.28, 0.58, 1.0),
    ),
];

/// 읽은 낯선 씨앗이 자라는 모습(0354, 임시 코드 그림): 1 떡잎 · 2 꽃봉오리 · 3 꽃. 불투명한 점만, 꽃은 짙은 외곽선으로
/// 풀 위에서 읽힌다(KB "눈에 띄어야 하는 물체"). 꽃은 바람에 한 점 흔들린다.
pub(super) fn draw_sprout(c: Vec2, stage: u8, seed: usize, t: f32) {
    if stage == 0 {
        return;
    }
    let sway = if stage >= 3 && (t * 1.3 + seed as f32).sin() > 0.6 {
        1.0
    } else {
        0.0
    };
    let frame = [
        crate::art::HILL_SPROUT,
        crate::art::HILL_SPROUT,
        crate::art::HILL_BUD,
        crate::art::HILL_FLOWERS,
    ][stage.min(3) as usize];
    if hill_art(frame, c + vec2(sway, 1.0), !seed.is_multiple_of(2)) {
        return;
    }
    let h = [0.0, 3.0, 5.0, 7.0][stage.min(3) as usize];
    draw_rectangle(c.x - 2.0, c.y + 2.0, 5.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x, c.y + 2.0 - h, 1.0, h, STEM);
    // 떡잎 둘(밑동 곁).
    draw_rectangle(c.x - 2.0, c.y, 2.0, 1.0, LEAF);
    draw_rectangle(c.x + 1.0, c.y - 1.0, 2.0, 1.0, LEAF);
    let top = vec2(c.x + sway, c.y + 1.0 - h);
    match stage {
        1 => {}
        2 => {
            draw_rectangle(top.x - 1.0, top.y - 2.0, 3.0, 3.0, STEM);
            draw_rectangle(top.x, top.y - 2.0, 1.0, 2.0, BUD);
        }
        _ => {
            let (petal, edge) = PETALS[seed % PETALS.len()];
            draw_rectangle(top.x - 3.0, top.y - 2.0, 7.0, 3.0, edge);
            draw_rectangle(top.x - 2.0, top.y - 3.0, 5.0, 5.0, edge);
            draw_rectangle(top.x - 2.0, top.y - 1.0, 5.0, 1.0, petal);
            draw_rectangle(top.x, top.y - 3.0 + 1.0, 1.0, 3.0, petal);
            draw_rectangle(top.x - 1.0, top.y - 2.0, 3.0, 3.0, petal);
            draw_rectangle(top.x, top.y - 1.0, 1.0, 1.0, FLOWER_EYE);
        }
    }
}

/// 다 핀 언덕 꽃(0354): 한 포기가 아니라 세 포기 덩어리 — 둘레의 들꽃(한 송이)과 크기로 갈린다.
pub(super) fn draw_bloom_clump(c: Vec2, seed: usize, t: f32) {
    if crate::art::has_hill_art() {
        // 그림의 꽃은 한 장에 셋 — 뒤에 봉오리 하나, 앞에 꽃 둘(마주 보게).
        hill_art(
            crate::art::HILL_BUD,
            c + vec2(0.0, -2.0),
            seed.is_multiple_of(2),
        );
        let sway = |k: f32| if (t * 1.3 + k).sin() > 0.6 { 1.0 } else { 0.0 };
        hill_art(
            crate::art::HILL_FLOWERS,
            c + vec2(-5.0 + sway(0.0), 1.0),
            true,
        );
        hill_art(
            crate::art::HILL_FLOWERS,
            c + vec2(5.0 + sway(0.9), 1.0),
            false,
        );
        return;
    }
    for (k, (dx, dy)) in [(-5.0f32, 1.0f32), (0.0, -2.0), (5.0, 1.0)]
        .into_iter()
        .enumerate()
    {
        draw_sprout(c + vec2(dx, dy), 3, seed, t + k as f32 * 0.9);
    }
}

const STAKE: Color = Color::new(0.56, 0.40, 0.24, 1.0);
const STAKE_EDGE: Color = Color::new(0.24, 0.15, 0.09, 1.0);
const STRING: Color = Color::new(0.98, 0.86, 0.22, 1.0);
const BELL: Color = Color::new(0.94, 0.78, 0.30, 1.0);
const BELL_LIT: Color = Color::new(1.0, 0.95, 0.70, 1.0);
const BELL_EDGE: Color = Color::new(0.42, 0.28, 0.10, 1.0);
const SHADE: Color = Color::new(0.24, 0.46, 0.24, 1.0);

/// 야영 자리의 것 그림(`camp.png`, 0357 뒤): 발밑 `feet`에 그림 + 바닥 그림자 한 줄. 그림이 없으면 false(코드 그림으로).
fn camp_art(frame: u32, feet: Vec2) -> bool {
    let (w, _) = crate::art::CAMP_SIZE[frame as usize];
    if !crate::art::draw_camp_art(frame, feet) {
        return false;
    }
    let half = ((w - 2.0) / 2.0).floor();
    // 그림 뒤가 아니라 앞(아래)에 한 줄 — 그림이 칸 맨 아랫줄까지 차 있어서.
    draw_rectangle(
        feet.x - half,
        feet.y + 1.0,
        half * 2.0 + 1.0,
        1.0,
        SEED_SHADOW,
    );
    true
}

/// 햇볕 언덕의 것 그림(`hill.png`, 0359): 발밑 `feet`에 그림 + 바닥 그림자 한 줄. 그림이 없으면 false(코드 그림으로).
fn hill_art(frame: u32, feet: Vec2, flip: bool) -> bool {
    let (w, _) = crate::art::HILL_SIZE[frame as usize];
    if !crate::art::draw_hill_art(frame, feet, flip, WHITE) {
        return false;
    }
    let half = ((w - 2.0) / 2.0).floor();
    draw_rectangle(
        feet.x.round() - half,
        feet.y.round() + 1.0,
        half * 2.0 + 1.0,
        1.0,
        SEED_SHADOW,
    );
    true
}

/// 고르는 일의 자리(0354, 임시 코드 그림): 라미의 노란 끈 막대 · 큰 풀 속 모모의 방울 · 꽃 그늘. 바닥 다음, 배우 앞.
/// 노란 끈 막대(라미의 샛길 0354·야영 자리의 건너가기 0356): 막대 3×14 + 외곽선(끝이 뾰족하게 땅에 박혔다),
/// 꼭대기에 맨 노란 끈 두 가닥이 바람에 나부낀다. `c`는 땅에 박힌 자리.
fn draw_ribbon_stake(c: Vec2, t: f32) {
    if camp_art(crate::art::CAMP_STAKE, c + vec2(0.0, 4.0)) {
        return;
    }
    draw_rectangle(c.x - 3.0, c.y + 4.0, 7.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x - 2.0, c.y - 10.0, 5.0, 14.0, STAKE_EDGE);
    draw_rectangle(c.x - 1.0, c.y - 9.0, 3.0, 12.0, STAKE);
    draw_rectangle(c.x - 1.0, c.y - 9.0, 1.0, 12.0, BOARD_LIT);
    draw_rectangle(c.x, c.y + 4.0, 1.0, 1.0, STAKE_EDGE);
    let flap = |ph: f32| ((t * 5.0 + ph).sin() * 1.5).round();
    draw_rectangle(c.x - 2.0, c.y - 7.0, 5.0, 2.0, STRING);
    for (row, ph) in [(0.0, 0.0), (1.0, 1.7)] {
        let f = flap(ph);
        draw_rectangle(c.x + 3.0, c.y - 7.0 + row, 2.0, 1.0, STRING);
        draw_rectangle(
            c.x + 5.0,
            c.y - 7.0 + row + (f * 0.5).round(),
            2.0,
            1.0,
            STRING,
        );
        draw_rectangle(c.x + 7.0, c.y - 7.0 + row + f, 1.0, 1.0, STRING);
    }
}

const RUG: Color = Color::new(0.62, 0.26, 0.22, 1.0);
const RUG_LIT: Color = Color::new(0.84, 0.58, 0.36, 1.0);
const RUG_EDGE: Color = Color::new(0.28, 0.11, 0.10, 1.0);
const BERRY: Color = Color::new(0.86, 0.20, 0.26, 1.0);
const JAR: Color = Color::new(0.70, 0.84, 0.86, 1.0);
const JAR_GLOW: Color = Color::new(1.0, 0.94, 0.46, 1.0);
const MAP_PAPER: Color = Color::new(0.94, 0.86, 0.66, 1.0);
const INK: Color = Color::new(0.44, 0.28, 0.16, 1.0);
const MARK_RED: Color = Color::new(0.82, 0.22, 0.20, 1.0);

/// 야영 자리의 물건(0356 — 그림은 `camp.png`, 없으면 아래의 코드 그림: 모두 불투명한 점, 짙은 외곽선): 포포의 좌판 깔개·지도 돌·마을 길 표지·노란 끈 막대.
/// 모닥불(꽃 그늘)은 원래 그림 그대로.
pub(super) fn draw_camp_things(w: &World) {
    use crate::world::CampThing;
    for k in 0..w.camps().len() {
        for (th, at) in w.camp_things(k) {
            let c = at.round();
            match th {
                CampThing::Fire => {}
                CampThing::Stall => draw_stall(c, w.time),
                CampThing::Map => draw_map_stone(c),
                CampThing::Sign => draw_home_sign(c),
                CampThing::Hop => draw_ribbon_stake(c, w.time + k as f32),
                CampThing::Pack => draw_friends_pack(c),
            }
        }
    }
}

const PACK: Color = Color::new(0.25, 0.47, 0.55, 1.0);
const PACK_LIT: Color = Color::new(0.43, 0.67, 0.72, 1.0);
const PACK_DARK: Color = Color::new(0.16, 0.31, 0.40, 1.0);

/// 친구들의 짐 보따리(0475): 묶은 귀가 둘 선 푸른 보자기와 뒤에 기대 둔 지팡이 — 좌판의 붉은 깔개·지도 돌과
/// 색과 윤곽으로 갈린다. 받은 그림(`art::CAMP_PACK`, 18×13 — 0490), 그림이 없을 때만 아래의 코드 그림.
pub(super) fn draw_friends_pack(c: Vec2) {
    if camp_art(crate::art::CAMP_PACK, c + vec2(0.0, 4.0)) {
        return;
    }
    draw_rectangle(c.x - 7.0, c.y + 4.0, 15.0, 1.0, SEED_SHADOW);
    // 지팡이: 왼쪽 아래에서 오른쪽 위로 비스듬히.
    for i in 0..7 {
        let i = i as f32;
        draw_rectangle(c.x + 1.0 + i, c.y - 4.0 - i, 2.0, 2.0, STAKE_EDGE);
    }
    // 보자기: 외곽선 → 몸 → 왼쪽 위 볕 → 오른쪽 아래 그늘.
    draw_rectangle(c.x - 5.0, c.y - 5.0, 11.0, 9.0, INK);
    draw_rectangle(c.x - 7.0, c.y - 3.0, 15.0, 6.0, INK);
    draw_rectangle(c.x - 6.0, c.y - 4.0, 13.0, 7.0, INK);
    draw_rectangle(c.x - 4.0, c.y - 4.0, 9.0, 7.0, PACK);
    draw_rectangle(c.x - 6.0, c.y - 2.0, 13.0, 4.0, PACK);
    draw_rectangle(c.x - 4.0, c.y - 3.0, 4.0, 1.0, PACK_LIT);
    draw_rectangle(c.x - 5.0, c.y - 2.0, 2.0, 2.0, PACK_LIT);
    draw_rectangle(c.x + 3.0, c.y, 3.0, 2.0, PACK_DARK);
    draw_rectangle(c.x - 3.0, c.y + 2.0, 8.0, 1.0, PACK_DARK);
    // 매듭과 귀 둘.
    draw_rectangle(c.x - 1.0, c.y - 7.0, 3.0, 3.0, INK);
    draw_rectangle(c.x - 4.0, c.y - 9.0, 3.0, 3.0, INK);
    draw_rectangle(c.x + 2.0, c.y - 9.0, 3.0, 3.0, INK);
    draw_rectangle(c.x, c.y - 6.0, 1.0, 2.0, PACK_DARK);
    draw_rectangle(c.x - 3.0, c.y - 8.0, 2.0, 1.0, PACK_LIT);
    draw_rectangle(c.x - 2.0, c.y - 7.0, 1.0, 1.0, PACK);
    draw_rectangle(c.x + 2.0, c.y - 8.0, 2.0, 1.0, PACK_LIT);
    draw_rectangle(c.x + 2.0, c.y - 7.0, 1.0, 1.0, PACK);
}

/// 포포의 좌판: 줄무늬 깔개(17×9) 위에 산딸기 둘·씨앗 주머니·반딧불 병.
fn draw_stall(c: Vec2, t: f32) {
    if camp_art(crate::art::CAMP_STALL, c + vec2(0.0, 4.0)) {
        return;
    }
    draw_rectangle(c.x - 9.0, c.y + 4.0, 19.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x - 9.0, c.y - 5.0, 19.0, 9.0, RUG_EDGE);
    draw_rectangle(c.x - 8.0, c.y - 4.0, 17.0, 7.0, RUG);
    for dy in [-3.0, 1.0] {
        draw_rectangle(c.x - 8.0, c.y + dy, 17.0, 1.0, RUG_LIT);
    }
    // 산딸기 둘.
    for dx in [-6.0, -4.0] {
        draw_rectangle(c.x + dx, c.y - 2.0, 2.0, 2.0, BERRY);
    }
    draw_rectangle(c.x - 5.0, c.y - 3.0, 1.0, 1.0, LEAF);
    // 씨앗 주머니.
    draw_rectangle(c.x - 1.0, c.y - 4.0, 4.0, 5.0, SEED_EDGE);
    draw_rectangle(c.x, c.y - 3.0, 2.0, 3.0, SEED);
    draw_rectangle(c.x, c.y - 5.0, 2.0, 1.0, SEED_EDGE);
    // 반딧불 병: 꽁무니 빛이 천천히 깜박인다(빛은 더하지 않고 두 빛깔만 번갈아).
    draw_rectangle(c.x + 4.0, c.y - 6.0, 5.0, 7.0, BELL_EDGE);
    draw_rectangle(c.x + 5.0, c.y - 5.0, 3.0, 5.0, JAR);
    let lit = (t * 2.0).sin() > -0.3;
    draw_rectangle(
        c.x + 6.0,
        c.y - 3.0,
        1.0,
        2.0,
        if lit { JAR_GLOW } else { BUD },
    );
    draw_rectangle(c.x + 5.0, c.y - 7.0, 3.0, 1.0, STAKE_EDGE);
}

/// 지도 돌: 납작한 돌(15×8) 위에 펴 둔 손 지도 — 길 한 줄과 붉은 표시.
fn draw_map_stone(c: Vec2) {
    if camp_art(crate::art::CAMP_MAP, c + vec2(0.0, 4.0)) {
        return;
    }
    draw_rectangle(c.x - 8.0, c.y + 4.0, 17.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x - 7.0, c.y - 3.0, 15.0, 7.0, STONE_EDGE);
    draw_rectangle(c.x - 8.0, c.y - 2.0, 17.0, 5.0, STONE_EDGE);
    draw_rectangle(c.x - 7.0, c.y - 2.0, 15.0, 5.0, STONE);
    draw_rectangle(c.x - 6.0, c.y - 2.0, 6.0, 1.0, STONE_LIT);
    // 종이(9×6): 외곽선 → 종이 → 길 → 붉은 X.
    draw_rectangle(c.x - 5.0, c.y - 7.0, 11.0, 8.0, INK);
    draw_rectangle(c.x - 4.0, c.y - 6.0, 9.0, 6.0, MAP_PAPER);
    draw_rectangle(c.x - 3.0, c.y - 2.0, 3.0, 1.0, INK);
    draw_rectangle(c.x, c.y - 3.0, 2.0, 1.0, INK);
    draw_rectangle(c.x + 2.0, c.y - 4.0, 1.0, 1.0, INK);
    draw_rectangle(c.x + 2.0, c.y - 5.0, 1.0, 1.0, MARK_RED);
    draw_rectangle(c.x + 3.0, c.y - 4.0, 1.0, 1.0, MARK_RED);
    draw_rectangle(c.x + 1.0, c.y - 6.0, 1.0, 1.0, MARK_RED);
}

/// 마을 길 표지: 막대 위 왼쪽(마을 쪽 — 들판의 서쪽 끝)을 가리키는 화살 판, 판에 작은 지붕 하나.
fn draw_home_sign(c: Vec2) {
    if camp_art(crate::art::CAMP_SIGN, c + vec2(0.0, 4.0)) {
        return;
    }
    draw_rectangle(c.x - 3.0, c.y + 4.0, 7.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x - 1.0, c.y - 10.0, 3.0, 15.0, BOARD_EDGE);
    draw_rectangle(c.x, c.y - 9.0, 1.0, 13.0, BOARD_WOOD);
    // 화살 판(13×6, 왼쪽 끝이 뾰족).
    draw_rectangle(c.x - 6.0, c.y - 15.0, 13.0, 7.0, BOARD_EDGE);
    draw_rectangle(c.x - 8.0, c.y - 13.0, 2.0, 3.0, BOARD_EDGE);
    draw_rectangle(c.x - 9.0, c.y - 12.0, 1.0, 1.0, BOARD_EDGE);
    draw_rectangle(c.x - 5.0, c.y - 14.0, 11.0, 5.0, BOARD_WOOD);
    draw_rectangle(c.x - 7.0, c.y - 12.0, 2.0, 1.0, BOARD_WOOD);
    draw_rectangle(c.x - 5.0, c.y - 14.0, 11.0, 1.0, BOARD_LIT);
    // 지붕 하나(마을).
    draw_rectangle(c.x + 1.0, c.y - 12.0, 3.0, 1.0, BOARD_EDGE);
    draw_rectangle(c.x, c.y - 11.0, 5.0, 1.0, BOARD_EDGE);
    draw_rectangle(c.x + 1.0, c.y - 10.0, 3.0, 1.0, RUG);
}

pub(super) fn draw_errands(w: &World) {
    let l = &w.adv.lore;
    // 수달 아이의 조개 목걸이(0448): 아이가 말한 뒤, 물문이 열려 마른 못가 모퉁이에 — 반짝, 주우면 없다.
    if l.shell() == 1 {
        if let Some(at) = w.shell_spot() {
            let c = at.round();
            draw_shell_necklace(c);
            draw_read_glint(c - vec2(-3.0, 7.0), w.time);
        }
    }
    // 물가 숲 생태 조사(0449): 나루 못의 물고기 떼.
    if let Some(s) = w.school {
        let heading = s
            .moving()
            .then(|| (crate::errands::School::way(s.leg) - s.pos).normalize_or_zero());
        draw_school(s.pos, s.t, heading);
    }
    // 어치의 씨앗(0427): 토리가 말한 뒤 정원 담 안쪽 모퉁이의 싹 — 찾기 전엔 반짝, 그 뒤엔 싹만 남는다.
    if w.adv.region == Some(crate::wild::GARDEN) && l.lost() >= 1 {
        if let Some(at) = w.errand_marks(crate::errands::LOST_MARK).first() {
            let c = at.round();
            draw_sprout(c, 1, 1, w.time);
            if l.lost() == 1 {
                draw_read_glint(c - vec2(-3.0, 8.0), w.time);
            }
        }
    }
    if crate::lore::site_of(w.adv.region) != Some(crate::atlas::HILL) {
        return;
    }
    if l.paths() >= 1 {
        for (i, at) in w.errand_marks(crate::errands::PATH_MARK).iter().enumerate() {
            let c = at.round();
            draw_ribbon_stake(c, w.time + i as f32);
            if l.paths() == 1 && !l.path_seen(i) {
                draw_read_glint(c - vec2(-4.0, 14.0), w.time + i as f32 * 0.53);
            }
        }
    }
    if l.charm() == 1 {
        if let Some(at) = w.errand_marks(crate::errands::CHARM_MARK).first() {
            let c = at.round();
            if !hill_art(crate::art::HILL_BELL, c + vec2(0.0, 3.0), false) {
                draw_rectangle(c.x - 3.0, c.y - 2.0, 7.0, 5.0, BELL_EDGE);
                draw_rectangle(c.x - 2.0, c.y - 3.0, 5.0, 7.0, BELL_EDGE);
                draw_rectangle(c.x - 2.0, c.y - 2.0, 5.0, 4.0, BELL);
                draw_rectangle(c.x - 1.0, c.y - 2.0, 1.0, 2.0, BELL_LIT);
                draw_rectangle(c.x, c.y + 3.0, 1.0, 1.0, BELL_EDGE);
            }
            draw_read_glint(c - vec2(-3.0, 6.0), w.time);
        }
    }
    if let Some(at) = w.shade {
        // 꽃 그늘: 짙은 풀빛 그늘 + 키 큰 꽃 셋(꽃잎은 언덕 꽃 빛).
        let c = at.round();
        for (dx, dy, wd) in [(-8.0, 0.0, 17.0), (-10.0, 1.0, 21.0), (-8.0, 2.0, 17.0)] {
            draw_rectangle(c.x + dx, c.y + 4.0 + dy, wd, 1.0, SHADE);
        }
        for (k, dx) in [-6.0f32, 0.0, 6.0].into_iter().enumerate() {
            draw_bloom_clump(c + vec2(dx * 1.6, 4.0 - (k % 2) as f32 * 3.0), k, w.time);
        }
    }
}

/// 모모의 방울(마을, 0354): 가는 막대 끝 고리에 매단 방울이 바람에 흔들린다(발 자리 기준).
pub(super) fn draw_chime(at: Vec2, t: f32) {
    let b = at.round();
    draw_rectangle(b.x - 1.0, b.y - 16.0, 3.0, 17.0, STAKE_EDGE);
    draw_rectangle(b.x, b.y - 15.0, 1.0, 15.0, STAKE);
    // 팔: 막대 꼭대기에서 오른쪽으로 다섯 칸.
    draw_rectangle(b.x, b.y - 17.0, 7.0, 2.0, STAKE_EDGE);
    draw_rectangle(b.x + 1.0, b.y - 16.0, 5.0, 1.0, STAKE);
    let sway = ((t * 2.2).sin() * 1.4).round();
    let c = vec2(b.x + 5.0 + sway, b.y - 10.0);
    draw_rectangle(b.x + 5.0, b.y - 15.0, 1.0, 2.0, STRING);
    draw_rectangle(c.x, c.y - 3.0, 1.0, 1.0, STRING);
    if crate::art::draw_hill_art(crate::art::HILL_BELL, c + vec2(0.0, 3.0), false, WHITE) {
        return;
    }
    draw_rectangle(c.x - 2.0, c.y - 2.0, 5.0, 5.0, BELL_EDGE);
    draw_rectangle(c.x - 3.0, c.y, 7.0, 3.0, BELL_EDGE);
    draw_rectangle(c.x - 1.0, c.y - 1.0, 3.0, 3.0, BELL);
    draw_rectangle(c.x - 2.0, c.y + 1.0, 5.0, 1.0, BELL);
    draw_rectangle(c.x - 1.0, c.y - 1.0, 1.0, 1.0, BELL_LIT);
}

const MOUND: Color = Color::new(0.46, 0.33, 0.20, 1.0);
const MOUND_LIT: Color = Color::new(0.60, 0.45, 0.28, 1.0);
const MOUND_EDGE: Color = Color::new(0.22, 0.14, 0.08, 1.0);
const HOLE: Color = Color::new(0.07, 0.05, 0.06, 1.0);
const HOLE_IN: Color = Color::new(0.14, 0.10, 0.10, 1.0);
const ROOT: Color = Color::new(0.66, 0.54, 0.36, 1.0);
const ROOT_DARK: Color = Color::new(0.40, 0.30, 0.18, 1.0);

/// 풀뿌리 굴 어귀(0355, 임시 코드 그림): 풀 덮인 둥근 흙 둔덕에 난 어두운 구멍, 위 입술에서 잔뿌리가 늘어져 흔들린다.
/// 줄마다 폭을 정한 둥근 꼴(외곽선 → 흙 → 풀 지붕 → 구멍) — 모두 불투명한 점, 칸 한가운데가 구멍 한가운데.
pub(super) fn draw_cave_mouth(w: &World) {
    if let Some(at) = w.cave_mouth() {
        draw_burrow(at, w.time);
    }
    // 정원의 씨앗 굴 어귀(0419): 밝은 흙 둔덕에 박힌 돌 문틀(받은 그림 `art::GARDEN_CELLAR`, 0490 — 문턱이 구멍 칸의 바닥 줄에
    // 닿는다). 그림이 없을 때만 풀뿌리 굴의 둔덕 구멍.
    if let Some(at) = w.cellar_mouth() {
        let c = at.round();
        if crate::art::draw_garden_art(crate::art::GARDEN_CELLAR, c + vec2(0.0, 7.0), false) {
            draw_rectangle(c.x - 16.0, c.y + 8.0, 31.0, 1.0, SEED_SHADOW);
        } else {
            draw_burrow(at, w.time);
        }
    }
}

/// 숨은 길(0453)의 물구멍 둘: 언덕 굴 끝방에 열린 것(들어간다) · 물가 숲 마른 개울 웅덩이 곁(물이 솟아 나온다). 코드 그림 — 불투명한 점만.
pub(super) fn draw_burrow_holes(w: &World) {
    if let Some(at) = w.burrow_hole() {
        draw_water_hole(at, w.time, false);
    }
    if w.adv.place == crate::adventure::Place::Wild && w.adv.region == Some(crate::wild::WATERWOOD)
    {
        draw_water_hole(crate::errands::burrow_pond(), w.time, true);
    }
}

/// 젖은 돌 테 · 어두운 구멍 · 물낯의 반짝 셋. `spring`이면 물이 솟아 넘쳐 아래(웅덩이 쪽)로 흐르는 줄기, 아니면 물이 빨려
/// 드는 고리(굴 안 — 들어갈 수 있다).
fn draw_water_hole(at: Vec2, time: f32, spring: bool) {
    const STONE_EDGE: Color = Color::new(0.20, 0.18, 0.17, 1.0);
    const STONE: Color = Color::new(0.42, 0.40, 0.37, 1.0);
    const STONE_LIT: Color = Color::new(0.58, 0.56, 0.52, 1.0);
    const DEEP: Color = Color::new(0.04, 0.07, 0.10, 1.0);
    const WATER: Color = Color::new(0.16, 0.30, 0.40, 1.0);
    const GLINT: Color = Color::new(0.70, 0.88, 0.96, 1.0);
    let c = at.round();
    // 젖은 돌 테(바깥 → 안), 왼쪽 위가 밝다.
    draw_ellipse(c.x, c.y + 1.0, 11.0, 7.0, 0.0, STONE_EDGE);
    draw_ellipse(c.x, c.y + 1.0, 10.0, 6.0, 0.0, STONE);
    for (dx, dy, len) in [(-8.0, -2.0, 3.0), (-6.0, -4.0, 4.0), (-2.0, -5.0, 4.0)] {
        draw_rectangle(c.x + dx, c.y + dy, len, 1.0, STONE_LIT);
    }
    draw_ellipse(c.x, c.y + 1.0, 7.0, 4.0, 0.0, DEEP);
    draw_ellipse(c.x, c.y + 2.0, 6.0, 3.0, 0.0, WATER);
    draw_rectangle(c.x - 3.0, c.y + 2.0, 6.0, 1.0, DEEP);
    // 물낯의 반짝: 차례로 하나씩 켜진다.
    let k = (time * 3.0) as usize % 3;
    let (gx, gy) = [(-4.0, 1.0), (1.0, 3.0), (3.0, 1.0)][k];
    draw_rectangle(c.x + gx, c.y + gy, 2.0, 1.0, GLINT);
    if spring {
        // 넘쳐 동쪽 웅덩이로 흐르는 줄기: 테 오른쪽에서 물길 한 줄 + 흘러가는 반짝 셋.
        draw_rectangle(c.x + 9.0, c.y, 7.0, 3.0, WATER);
        for i in 0..3 {
            let ph = (time * 1.2 + i as f32 / 3.0).fract();
            let x = (c.x + 8.0 + ph * 8.0).round();
            draw_rectangle(x, c.y + (i % 2) as f32, 2.0, 1.0, GLINT);
        }
    } else {
        // 빨려 드는 고리: 테에서 구멍으로 좁아지는 물결 하나.
        let ph = 1.0 - (time * 0.8).fract();
        let (rx, ry) = (4.0 + ph * 5.0, 2.0 + ph * 3.0);
        draw_ellipse_lines(c.x, c.y + 1.5, rx.round(), ry.round(), 0.0, 1.0, GLINT);
    }
}

fn draw_burrow(at: Vec2, time: f32) {
    let c = at.round();
    if camp_art(crate::art::CAMP_CAVE, c + vec2(0.0, 6.0)) {
        return;
    }
    let span = |dy: f32, half: f32, col: Color| {
        draw_rectangle(c.x - half, c.y + dy, half * 2.0, 1.0, col);
    };
    // 둔덕의 줄(위 → 아래)과 반폭.
    const MOUND_ROWS: [(f32, f32); 15] = [
        (-10.0, 6.0),
        (-9.0, 9.0),
        (-8.0, 11.0),
        (-7.0, 12.0),
        (-6.0, 13.0),
        (-5.0, 14.0),
        (-4.0, 14.0),
        (-3.0, 15.0),
        (-2.0, 15.0),
        (-1.0, 15.0),
        (0.0, 15.0),
        (1.0, 15.0),
        (2.0, 15.0),
        (3.0, 14.0),
        (4.0, 13.0),
    ];
    // 땅에 드리운 그림자.
    draw_rectangle(c.x - 14.0, c.y + 5.0, 28.0, 2.0, SEED_SHADOW);
    for (dy, half) in MOUND_ROWS {
        span(dy, half + 1.0, MOUND_EDGE);
    }
    span(-11.0, 6.0, MOUND_EDGE);
    for (dy, half) in MOUND_ROWS {
        span(dy, half, MOUND);
    }
    // 왼쪽 위가 밝다.
    for (dy, x0, len) in [(-7.0, -10.0, 5.0), (-5.0, -13.0, 4.0), (-3.0, -14.0, 3.0)] {
        draw_rectangle(c.x + x0, c.y + dy, len, 1.0, MOUND_LIT);
    }
    // 풀 지붕: 위 세 줄을 덮고, 끝이 몇 가닥 솟는다.
    for (dy, half) in &MOUND_ROWS[..3] {
        span(*dy, *half, BLADE);
    }
    span(-8.0, 9.0, BLADE_ROOT);
    for dx in [-7.0, -3.0, 1.0, 5.0] {
        draw_rectangle(c.x + dx, c.y - 12.0, 1.0, 2.0, BLADE_TIP);
    }
    // 구멍: 위가 둥글고 아래가 땅에 열린 반달.
    for (dy, half) in [
        (-5.0, 4.0),
        (-4.0, 6.0),
        (-3.0, 7.0),
        (-2.0, 8.0),
        (-1.0, 8.0),
        (0.0, 9.0),
        (1.0, 9.0),
        (2.0, 9.0),
        (3.0, 9.0),
        (4.0, 9.0),
    ] {
        span(dy, half, HOLE);
    }
    for (dy, half) in [(1.0, 5.0), (2.0, 6.0), (3.0, 6.0), (4.0, 7.0)] {
        span(dy, half, HOLE_IN);
    }
    // 다져진 문턱 흙.
    span(5.0, 9.0, MOUND_LIT);
    draw_rectangle(c.x - 10.0, c.y + 6.0, 20.0, 1.0, MOUND_EDGE);
    // 잔뿌리: 위 입술에서 늘어져 바람에 한 점씩 흔들린다.
    for (k, (dx, len)) in [(-5.0, 3.0), (-2.0, 5.0), (2.0, 4.0), (4.0, 2.0)]
        .into_iter()
        .enumerate()
    {
        let sway = ((time * 1.6 + k as f32 * 1.3).sin() * 0.8).round();
        draw_rectangle(c.x + dx, c.y - 5.0, 1.0, 2.0, ROOT_DARK);
        draw_rectangle(c.x + dx + sway, c.y - 3.0, 1.0, len, ROOT);
    }
}

/// 읽을 씨앗 한 알(7×5): 외곽선 → 몸 → 위 왼쪽 빛 점, 아래에 짧은 그림자.
pub(super) fn draw_read_seed(c: Vec2) {
    if hill_art(crate::art::HILL_SEED, c + vec2(0.0, 2.0), false) {
        return;
    }
    draw_rectangle(c.x - 3.0, c.y + 3.0, 7.0, 1.0, SEED_SHADOW);
    draw_rectangle(c.x - 3.0, c.y - 1.0, 7.0, 3.0, SEED_EDGE);
    draw_rectangle(c.x - 2.0, c.y - 2.0, 5.0, 5.0, SEED_EDGE);
    draw_rectangle(c.x - 2.0, c.y - 1.0, 5.0, 3.0, SEED);
    draw_rectangle(c.x - 1.0, c.y - 1.0, 2.0, 1.0, SEED_LIT);
    draw_rectangle(c.x - 1.0, c.y - 3.0, 3.0, 1.0, SEED_EDGE); // 꼭지
}

const SEED_SHADOW: Color = Color::new(0.20, 0.36, 0.16, 1.0);

const STONE: Color = Color::new(0.62, 0.62, 0.58, 1.0);
const STONE_LIT: Color = Color::new(0.76, 0.76, 0.70, 1.0);
const STONE_EDGE: Color = Color::new(0.30, 0.30, 0.30, 1.0);
const CARVE: Color = Color::new(0.38, 0.38, 0.36, 1.0);
const GROOVE: Color = Color::new(0.30, 0.22, 0.14, 1.0);
const GROOVE_LIT: Color = Color::new(0.58, 0.74, 0.86, 1.0);

/// 바람 아래의 표지(H-7, 0351, 임시 코드 그림): 둥지가 있던 자리 밑의 납작한 돌, 선 셋이 물방울 하나로 모이는 새김.
/// 읽은 뒤엔 돌에서 마루 동쪽 끝(전망 자리 `5`)까지 홈이 드러나고, 홈 바닥에 물빛이 한 점씩 흘러간다. 모두 불투명한 점.
fn draw_mark_stone(w: &World, c: Vec2, read: bool) {
    let frame = if read {
        crate::art::HILL_STONE_READ
    } else {
        crate::art::HILL_STONE
    };
    let art = hill_art(frame, c + vec2(0.0, 5.0), false);
    if !art {
        draw_mark_stone_code(c);
    }
    if !read {
        return;
    }
    let Some(edge) = w.wild_marks.iter().find(|(m, _)| *m == '5').map(|m| m.1) else {
        return;
    };
    // 홈: 돌 오른쪽에서 동쪽으로 곧게, 끝에서 전망 자리로 꺾인다(2px 짙은 홈 + 아랫줄 그림자 없이 — 파인 자국).
    let y = (c.y + 1.0).round();
    let x0 = c.x + if art { 9.0 } else { 7.0 };
    let x1 = edge.x.round();
    let mut x = x0;
    while x < x1 {
        let wob = if ((x / 7.0) as i32) % 3 == 1 {
            1.0
        } else {
            0.0
        };
        draw_rectangle(x, y + wob, 1.0, 2.0, GROOVE);
        x += 1.0;
    }
    let (ya, yb) = (y.min(edge.y.round()), y.max(edge.y.round()));
    draw_rectangle(x1, ya, 2.0, yb - ya + 2.0, GROOVE);
    // 홈 바닥의 물빛 점 셋이 동쪽으로 흐른다(아래로 흐르는 쪽).
    let len = (x1 - x0).max(1.0);
    for k in 0..3 {
        let t = ((w.time * 0.35 + k as f32 / 3.0).fract() * len).floor();
        let px = x0 + t;
        let wob = if ((px / 7.0) as i32) % 3 == 1 {
            1.0
        } else {
            0.0
        };
        draw_rectangle(px, y + wob, 1.0, 1.0, GROOVE_LIT);
    }
}

/// 표지 돌의 옛 코드 그림(13×9, 위 왼쪽이 밝다) — `hill.png`이 없을 때.
fn draw_mark_stone_code(c: Vec2) {
    draw_rectangle(c.x - 6.0, c.y - 3.0, 13.0, 7.0, STONE_EDGE);
    draw_rectangle(c.x - 5.0, c.y - 4.0, 11.0, 9.0, STONE_EDGE);
    draw_rectangle(c.x - 5.0, c.y - 3.0, 11.0, 7.0, STONE);
    draw_rectangle(c.x - 4.0, c.y - 3.0, 6.0, 1.0, STONE_LIT);
    // 새김: 위의 선 셋이 아래 가운데 물방울로.
    for (x0, dx) in [(-3.0, 1.0), (0.0, 0.0), (3.0, -1.0)] {
        draw_rectangle(c.x + x0, c.y - 2.0, 1.0, 1.0, CARVE);
        draw_rectangle(c.x + x0 + dx, c.y - 1.0, 1.0, 1.0, CARVE);
    }
    draw_rectangle(c.x, c.y, 1.0, 1.0, CARVE);
    draw_rectangle(c.x - 1.0, c.y + 1.0, 3.0, 2.0, CARVE);
}

const BOARD_WOOD: Color = Color::new(0.47, 0.31, 0.19, 1.0);
const BOARD_LIT: Color = Color::new(0.66, 0.46, 0.28, 1.0);
const BOARD_EDGE: Color = Color::new(0.20, 0.13, 0.08, 1.0);
const PAPER: Color = Color::new(0.95, 0.91, 0.78, 1.0);
const PAPER_INK: Color = Color::new(0.36, 0.28, 0.22, 1.0);
const PAPER_HILL: Color = Color::new(0.45, 0.66, 0.34, 1.0);
const PAPER_WATER: Color = Color::new(0.35, 0.58, 0.82, 1.0);

/// 라미의 판자(H-8 뒤, 0351, 임시 코드 그림): 말뚝 둘에 판자, 그 위에 붙인 종이 — 포포의 금(가로줄) 옆에 초록 언덕,
/// 모모가 간 데는 점선, 오른쪽 끝은 아직 빈칸(물방울 하나만). 발 자리 `at`(정렬 그리기).
pub(super) fn draw_board(
    at: Vec2,
    branches: bool,
    lamps: [bool; crate::road_lamps::COUNT],
    time: f32,
) {
    let b = at.round();
    draw_board_paper(b, branches);
    // 새 사람들의 등불(0472): 나눠 준 사람마다 판자 윗변에 꽂은 작은 불씨 하나(왼쪽부터 길 차례). 셋째 하나씩 깜박인다.
    for (i, _) in lamps.iter().enumerate().filter(|(_, on)| **on) {
        let q = b + vec2(-9.0 + i as f32 * 4.0, -23.0);
        let on = ((time * 1.6 + i as f32 * 0.7).sin() > -0.6) as u8 as f32;
        draw_rectangle(q.x - 1.0, q.y - 1.0, 4.0, 4.0, BOARD_EDGE);
        draw_rectangle(
            q.x,
            q.y,
            2.0,
            2.0,
            Color::new(1.0, 0.78 + 0.14 * on, 0.36, 1.0),
        );
        draw_rectangle(q.x, q.y, 1.0, 1.0, Color::new(1.0, 0.97, 0.78, 1.0));
    }
}

fn draw_board_paper(b: Vec2, branches: bool) {
    // 돌아온 길머리(W-9, 0374) 뒤: 라미가 판자 아래 오른쪽에 가지 더미를 그려 넣었다(짧은 갈색 획 둘과 잔가지).
    let doodle = |b: Vec2| {
        if branches {
            draw_rectangle(b.x + 2.0, b.y - 12.0, 5.0, 1.0, BRANCH_DARK);
            draw_rectangle(b.x + 3.0, b.y - 13.0, 4.0, 1.0, BRANCH);
            draw_rectangle(b.x + 6.0, b.y - 14.0, 1.0, 1.0, BRANCH_DARK);
        }
    };
    if hill_art(crate::art::HILL_BOARD, b, false) {
        doodle(b);
        return;
    }
    let (l, t) = (b.x - 11.0, b.y - 22.0);
    for x in [b.x - 8.0, b.x + 6.0] {
        draw_rectangle(x - 1.0, b.y - 10.0, 4.0, 11.0, BOARD_EDGE);
        draw_rectangle(x, b.y - 9.0, 2.0, 9.0, BOARD_WOOD);
    }
    draw_rectangle(l - 1.0, t - 1.0, 24.0, 15.0, BOARD_EDGE);
    draw_rectangle(l, t, 22.0, 13.0, BOARD_WOOD);
    draw_rectangle(l, t, 22.0, 1.0, BOARD_LIT);
    // 종이.
    draw_rectangle(l + 2.0, t + 2.0, 18.0, 9.0, PAPER);
    // 포포의 금(오래된 가로줄).
    draw_rectangle(l + 3.0, t + 8.0, 16.0, 1.0, PAPER_INK);
    // 언덕: 금 위의 둥근 초록.
    for (dx, h) in [
        (4.0, 1.0),
        (5.0, 2.0),
        (6.0, 3.0),
        (7.0, 3.0),
        (8.0, 3.0),
        (9.0, 2.0),
        (10.0, 1.0),
    ] {
        draw_rectangle(l + dx, t + 8.0 - h, 1.0, h, PAPER_HILL);
    }
    // 모모의 점선(언덕 왼쪽 위로).
    for dx in [3.0, 5.0, 7.0, 9.0] {
        draw_rectangle(l + dx, t + 3.0 + (dx - 3.0) / 4.0, 1.0, 1.0, PAPER_INK);
    }
    // 빈칸의 물방울(물가 숲 — 아직 모른다).
    draw_rectangle(l + 16.0, t + 4.0, 1.0, 1.0, PAPER_WATER);
    draw_rectangle(l + 15.0, t + 5.0, 3.0, 2.0, PAPER_WATER);
    doodle(b);
}

/// 읽을 것의 짧은 반짝: 1.6초마다 0.35초, 십자가 커졌다 줄어든다.
pub(super) fn draw_read_glint(at: Vec2, t: f32) {
    let k = (t / 1.6).fract() * 1.6;
    if k > 0.35 {
        return;
    }
    let r = (1.0 + 2.0 * (k / 0.35 * std::f32::consts::PI).sin()).round();
    draw_rectangle(at.x - r, at.y, 2.0 * r + 1.0, 1.0, WHITE);
    draw_rectangle(at.x, at.y - r, 1.0, 2.0 * r + 1.0, WHITE);
}

const BRANCH: Color = Color::new(0.48, 0.34, 0.22, 1.0);
const BRANCH_DARK: Color = Color::new(0.32, 0.22, 0.15, 1.0);
const BRANCH_LEAF: Color = Color::new(0.42, 0.64, 0.30, 1.0);
pub(super) const GUST: Color = Color::new(0.95, 0.97, 1.0, 1.0);
pub(super) const GUST_TAIL: Color = Color::new(0.74, 0.82, 0.88, 1.0);

/// 가지 하나(누운 꼴): 굵은 줄기 + 곁가지 둘 + 잎 몇. `lift`만큼 위에(떨어지는 중).
fn draw_branch(at: Vec2, lift: f32, seed: f32) {
    let c = vec2(at.x.round(), (at.y - lift).round());
    let flip = seed.sin() < 0.0;
    let art = if lift > 0.0 {
        crate::art::draw_hill_art(crate::art::HILL_BRANCH, c + vec2(0.0, 3.0), flip, WHITE)
    } else {
        hill_art(crate::art::HILL_BRANCH, c + vec2(0.0, 3.0), flip)
    };
    if art {
        return;
    }
    let a = seed.sin() * 0.5;
    let d = vec2(a.cos(), a.sin() * 0.5);
    let (p0, p1) = (c - d * 9.0, c + d * 9.0);
    draw_line(p0.x, p0.y + 1.0, p1.x, p1.y + 1.0, 2.0, BRANCH_DARK);
    draw_line(p0.x, p0.y, p1.x, p1.y, 2.0, BRANCH);
    for (k, s) in [(-0.3, -1.0), (0.4, 1.0)] {
        let b = c + d * 9.0 * k;
        let tip = b + vec2(d.y * 5.0 * s + d.x * 3.0, -4.0 * s.abs());
        draw_line(b.x, b.y, tip.x, tip.y, 1.0, BRANCH);
        draw_rectangle(tip.x.round(), tip.y.round() - 1.0, 2.0, 2.0, BRANCH_LEAF);
    }
}

/// 걸린 가지 더미(M5-2): 가지 셋을 엇갈려 겹친다(언덕 그림 `HILL_BRANCH` — H-7에 떠내려간 그 가지) + 밑에 엉긴 검불.
fn draw_branch_pile(c: Vec2) {
    for (k, (dx, dy)) in [(-6.0, 2.0), (5.0, 3.0), (0.0, -2.0)]
        .into_iter()
        .enumerate()
    {
        draw_branch(c + vec2(dx, dy), 0.0, k as f32 * 2.1 + 0.4);
    }
    for (dx, dy) in [(-9.0, 6.0), (-3.0, 7.0), (4.0, 7.0), (9.0, 6.0)] {
        draw_rectangle(
            (c.x + dx).round(),
            (c.y + dy).round(),
            3.0,
            1.0,
            BRANCH_DARK,
        );
    }
}

const CLAM: Color = Color::new(0.93, 0.84, 0.74, 1.0);
const CLAM_RIB: Color = Color::new(0.78, 0.60, 0.52, 1.0);
const CLAM_EDGE: Color = Color::new(0.45, 0.30, 0.26, 1.0);

/// 길머리의 선반(0374 — 물가 숲을 푼 뒤, `World::shelf_here`): 판자 곁의 낮은 나무 선반(다리 둘, 판 하나 — 판자와 같은
/// 나무 빛깔)과 그 위의 조개 하나(미루의 선물, `regions.md` "선물 두 가지"). 지역을 풀수록 선반에 하나씩 놓인다 — 지금은
/// 조개뿐. 조개 등에 이따금 반짝.
pub(super) fn draw_shelf(
    feet: Vec2,
    t: f32,
    bell: Option<(Vec2, f32)>,
    acorn: bool,
    cord: bool,
    smalls: &[crate::lore::Small],
) {
    let c = feet.round();
    if let Some((hook, since)) = bell {
        draw_bell(hook, c.y, since);
    }
    let (l, top) = (c.x - 10.0, c.y - 8.0);
    for x in [l + 2.0, l + 16.0] {
        draw_rectangle(x - 1.0, top + 2.0, 4.0, c.y - top - 1.0, BOARD_EDGE);
        draw_rectangle(x, top + 3.0, 2.0, c.y - top - 3.0, BOARD_WOOD);
    }
    draw_rectangle(l - 1.0, top - 1.0, 22.0, 5.0, BOARD_EDGE);
    draw_rectangle(l, top, 20.0, 3.0, BOARD_WOOD);
    draw_rectangle(l, top, 20.0, 1.0, BOARD_LIT);
    // 조개: 받은 그림(수달의 조개, `art::WATER_CLAM`)을 판 위에. 그림이 없으면 9×7 점 그림 — 둥근 등의 부채꼴 + 아래의
    // 작은 귀(경첩), 골 셋이 경첩으로 모인다. `e` 테두리 · `o` 몸 · `r` 골.
    let (x, y) = (l + 3.0, top - 7.0);
    if !crate::art::draw_water_art(
        crate::art::WATER_CLAM,
        vec2(l + 8.0, top - 1.0),
        false,
        WHITE,
    ) {
        const SHELL: [&str; 7] = [
            "..eeeee..",
            ".eoorooe.",
            "eorororoe",
            "eorororoe",
            ".eoorooe.",
            "..eeeee..",
            "...eee...",
        ];
        for (j, row) in SHELL.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                let col = match ch {
                    'e' => CLAM_EDGE,
                    'o' => CLAM,
                    'r' => CLAM_RIB,
                    _ => continue,
                };
                draw_rectangle(x + i as f32, y + j as f32, 1.0, 1.0, col);
            }
        }
    }
    if (t * 0.7).fract() < 0.12 {
        draw_rectangle(x + 3.0, y + 1.0, 1.0, 1.0, WHITE);
    }
    // 어치의 도토리(G-7, 0426 — `lore::acorn_on_shelf`): 조개 오른쪽, 판 끝에 하나. 싸움의 도토리와 같은 점 그림.
    if acorn {
        super::jay::draw_acorn(vec2(l + 17.0, top));
    }
    // 파수자의 매듭 끈(E-1, 0441 — `lore::cord_on_shelf`): 판 앞으로 늘어뜨린 크림색 끈 한 토막, 매듭 셋(넘어간 것을 세던
    // 매듭). 줄다리 밧줄과 같은 빛. 끝 한 가닥은 판 다리 쪽으로 처진다. 받은 그림(0486)이 있으면 그것 — 없을 때만 점 그림.
    if cord
        && !crate::art::draw_beyond_art(
            crate::art::BEYOND_CORD,
            vec2(l + 9.0, top + 9.0),
            false,
            WHITE,
        )
    {
        const CORD: [&str; 6] = [
            "c.....c.", "k.....c.", ".c...k..", "..ckc...", "......c.", "......k.",
        ];
        for (j, row) in CORD.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                let col = match ch {
                    'c' => CORD_CREAM,
                    'k' => CORD_KNOT,
                    _ => continue,
                };
                draw_rectangle(l + 5.0 + i as f32, top + 3.0 + j as f32, 1.0, 1.0, col);
            }
        }
    }
    // 선반 앞 땅의 작은 것(E-2c, 0447 — `lore::smalls_on_shelf`): 판 앞, 끈 끝 바로 아래에 지역 차례로 왼쪽부터, 판 가운데에
    // 맞춰 11px 간격(받은 그림은 가로 10~12px — 셋이면 판 양끝을 조금 넘는다). 왼쪽 다리 바깥엔 라미(`Z`)가, 오른쪽엔 방울
    // 기둥(판 가운데 +22)이 선다. 넷이면 오른쪽 끝 것이 기둥 밑동(+16~+20, 땅 = 판 바닥)에 겹쳤다(QA 0457) — 줄이 기둥
    // 칸에 닿으면 줄째 4px 앞(아래)으로 내어 밑동보다 앞 땅에 둔다(키가 가장 큰 칸 10px도 밑동 끝에 닿지 않게).
    let mid = (smalls.len() as f32 - 1.0) / 2.0;
    let reach = c.x + 11.0 * mid + 6.0;
    let y = if bell.is_some() && reach > c.x + 15.0 {
        c.y + 11.0
    } else {
        c.y + 7.0
    };
    for (k, &small) in smalls.iter().enumerate() {
        draw_shelf_small(small, vec2((c.x + 11.0 * (k as f32 - mid)).round(), y));
    }
}

/// 선반 곁의 작은 것 하나. `feet` = 아래 가운데. 받은 그림(`ending_small.png`, 칸 = `Small` 차례)이 있으면 그 칸, 없거나
/// 칸이 아직 없는 것(나이테 조각)은 코드 대역 — 6×6 안의 불투명한 점 그림, 빛깔은 그 일의 것(프롬프트
/// `docs/art/ch2-beyond-prompts.md` 7·`ch2-waterwood-prompts.md` 8).
fn draw_shelf_small(small: crate::lore::Small, feet: Vec2) {
    use crate::lore::Small;
    if crate::art::draw_ending_small(small as u32, feet) {
        return;
    }
    let foot = feet - vec2(3.0, 0.0);
    const YELLOW: Color = Color::new(0.95, 0.80, 0.27, 1.0);
    const YELLOW_DK: Color = Color::new(0.64, 0.49, 0.14, 1.0);
    const PINK: Color = Color::new(0.95, 0.56, 0.66, 1.0);
    const LEAF: Color = Color::new(0.38, 0.62, 0.27, 1.0);
    const LEAF_DK: Color = Color::new(0.22, 0.42, 0.18, 1.0);
    // 풀밭 위에서도 읽히는 밝은 연두(싹·풀 다발 — 둘레는 짙은 잎빛).
    const SPROUT: Color = Color::new(0.74, 0.91, 0.44, 1.0);
    const PETAL: Color = Color::new(0.98, 0.70, 0.32, 1.0);
    const BRASS: Color = Color::new(0.86, 0.68, 0.30, 1.0);
    const BRASS_DK: Color = Color::new(0.50, 0.36, 0.14, 1.0);
    const RIBBON: Color = Color::new(0.82, 0.30, 0.28, 1.0);
    const ROOT: Color = Color::new(0.55, 0.38, 0.23, 1.0);
    const ROOT_LIT: Color = Color::new(0.74, 0.56, 0.36, 1.0);
    const NUT: Color = Color::new(0.62, 0.42, 0.22, 1.0);
    const NUT_DK: Color = Color::new(0.38, 0.24, 0.12, 1.0);
    const STONE: Color = Color::new(0.52, 0.60, 0.66, 1.0);
    const STONE_LIT: Color = Color::new(0.70, 0.78, 0.82, 1.0);
    // 물고기 비늘: 은빛 도는 푸른 잿빛(풀밭 위의 조약돌보다 밝게).
    const SCALE: Color = Color::new(0.76, 0.85, 0.90, 1.0);
    const SCALE_DK: Color = Color::new(0.44, 0.56, 0.68, 1.0);
    let rows: [&str; 6] = match small {
        Small::YellowCord => ["......", ".yyyy.", "y....y", "y.dd.y", ".yddy.", "..yy.d"],
        Small::Bloom => [".p.p..", "ppcpp.", ".ppp..", "..g...", ".gg.g.", "..ggg."],
        Small::Petal => ["......", "......", ".oo...", "oOo.o.", ".o.oOo", "....o."],
        Small::ChimePair => ["..r...", ".r.r..", "bb.bb.", "bBbbB.", "bbbbbb", ".k..k."],
        Small::RootBit => ["......", "w.....", ".ww...", "..wWww", ".w...w", "w....."],
        Small::Sprout => ["l...l.", "GlGlG.", "..G...", ".nnnn.", "nNNNNn", ".nnnn."],
        Small::Herbs => ["l.G.l.", "GlGlG.", ".GtG..", ".lGl..", "lG.Gl.", "......"],
        Small::Pebble => ["......", "......", ".ssss.", "sSSsss", "ssssss", ".ssss."],
        Small::Shell => ["......", ".hhhh.", "hHhHhH", "hHhHhH", ".hhhh.", "..hh.."],
        Small::Scale => ["......", "..qq..", ".qvqq.", "qQqqQq", ".qQQq.", "..qq.."],
        // 나이테 조각(0455): 둥근 나무 조각에 짙고 밝은 결이 번갈아.
        Small::RingChip => ["......", ".wwww.", "wWwwWw", "wwWWww", "wWwwWw", ".wwww."],
    };
    let top = foot.y - rows.len() as f32;
    for (j, row) in rows.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            let col = match ch {
                'y' => YELLOW,
                'd' => YELLOW_DK,
                'p' => PINK,
                'c' | 'O' => YELLOW,
                'g' => LEAF,
                'l' => SPROUT,
                'G' => LEAF_DK,
                'o' => PETAL,
                'b' => BRASS,
                'B' => BRASS_DK,
                'k' => BRASS_DK,
                'r' => RIBBON,
                'w' => ROOT,
                'W' => ROOT_LIT,
                'n' => NUT_DK,
                'N' => NUT,
                't' => CORD_CREAM,
                's' => STONE,
                'h' => SHELL,
                'H' => SHELL_RIB,
                'q' => SCALE,
                'Q' => SCALE_DK,
                'v' => WHITE,
                'S' => STONE_LIT,
                _ => continue,
            };
            draw_rectangle(foot.x + i as f32, top + j as f32, 1.0, 1.0, col);
        }
    }
    // 조약돌의 반짝.
    if small == Small::Pebble {
        draw_rectangle(foot.x + 2.0, top + 3.0, 1.0, 1.0, WHITE);
    }
}

/// 조개의 빛(선반 앞의 조개·목걸이 — 0448): 바랜 크림과 분홍빛 골.
const SHELL: Color = Color::new(0.95, 0.87, 0.76, 1.0);
const SHELL_RIB: Color = Color::new(0.80, 0.56, 0.50, 1.0);
const NECKLACE_CORD: Color = Color::new(0.42, 0.32, 0.22, 1.0);

/// 마른 못가에 떨어진 조개 목걸이(0448): 끈 고리 하나에 조개 셋.
fn draw_shell_necklace(c: Vec2) {
    for (x, y) in [
        (-3.0, -2.0),
        (-2.0, -3.0),
        (-1.0, -3.0),
        (0.0, -3.0),
        (1.0, -3.0),
        (2.0, -2.0),
        (3.0, -1.0),
        (-4.0, -1.0),
    ] {
        draw_rectangle(c.x + x, c.y + y, 1.0, 1.0, NECKLACE_CORD);
    }
    for (x, y) in [(-4.0, 0.0), (-1.0, 1.0), (2.0, 0.0)] {
        draw_rectangle(c.x + x, c.y + y, 3.0, 2.0, SHELL);
        draw_rectangle(c.x + x + 1.0, c.y + y, 1.0, 2.0, SHELL_RIB);
    }
}

/// 물고기 떼의 빛(0449 — 코드 대역): 깊은 물(짙은 남색) 위에서 읽히게 값(밝기) 대비가 먼저 — 은빛 등 + 한 점 밑의 짙은
/// 그림자(KB "눈에 띄어야 하는 물체"), 떼 둘레의 잔물결.
const FISH_BACK: Color = Color::new(0.84, 0.92, 0.95, 1.0);
const FISH_TAIL: Color = Color::new(0.52, 0.66, 0.74, 1.0);
const FISH_SHADE: Color = Color::new(0.04, 0.10, 0.17, 1.0);
const FISH_FLASH: Color = WHITE;
const FISH_RIPPLE: Color = Color::new(0.70, 0.84, 0.90, 1.0);
const FISH_COUNT: usize = 7;

/// 물고기 떼(0449, 코드 그림 대역): 맴돌 때(`heading` 없음)는 둥글게 돌고, 헤엄칠 때는 가는 쪽으로 줄지어 흔들린다.
/// 물고기 하나 = 은빛 등 셋 + 꼬리 하나, 밑에 짙은 그림자 한 줄. 돌 때마다 하나씩 번쩍(움직임이 크기보다 먼저 보인다),
/// `t`의 1.6초마다 물결 고리 하나.
pub(super) fn draw_school(c: Vec2, t: f32, heading: Option<Vec2>) {
    use std::f32::consts::TAU;
    let fish: Vec<(Vec2, Vec2)> = (0..FISH_COUNT)
        .map(|i| {
            let k = i as f32;
            match heading {
                Some(h) => {
                    let side = vec2(-h.y, h.x);
                    let back = 3.0 + k * 3.0;
                    let sway = (t * 7.0 + k * 1.3).sin() * (1.0 + (i % 2) as f32);
                    (
                        c - h * back + side * ((i % 3) as f32 - 1.0) * 3.0 + side * sway,
                        h,
                    )
                }
                None => {
                    let r = 6.0 + (i % 3) as f32 * 3.0;
                    let a = t * (1.1 + (i % 2) as f32 * 0.4) + k * TAU / FISH_COUNT as f32;
                    let at = c + vec2(a.cos() * r, a.sin() * r * 0.6);
                    (at, vec2(-a.sin(), a.cos() * 0.6).normalize_or_zero())
                }
            }
        })
        .collect();
    let step_of = |dir: Vec2| {
        let st = vec2(
            dir.x.signum() * (dir.x.abs() > 0.4) as i32 as f32,
            dir.y.signum() * (dir.y.abs() > 0.4) as i32 as f32,
        );
        if st == Vec2::ZERO {
            vec2(1.0, 0.0)
        } else {
            st
        }
    };
    // 그림자 먼저(모두), 그 위에 물고기 — 겹쳐도 그림자가 다른 물고기의 등을 덮지 않게.
    for (at, dir) in &fish {
        let (head, st) = (at.round(), step_of(*dir));
        for j in 0..4 {
            let p = head - st * j as f32;
            draw_rectangle(p.x, p.y + 1.0, 1.0, 1.0, FISH_SHADE);
        }
    }
    for (i, (at, dir)) in fish.iter().enumerate() {
        let (head, st) = (at.round(), step_of(*dir));
        let flash = ((t * 0.9 + i as f32 * 0.37).fract()) < 0.08;
        let back = if flash { FISH_FLASH } else { FISH_BACK };
        for j in 0..3 {
            let p = head - st * j as f32;
            draw_rectangle(p.x, p.y, 1.0, 1.0, back);
        }
        let tail = head - st * 3.0;
        draw_rectangle(tail.x, tail.y, 1.0, 1.0, FISH_TAIL);
    }
    let phase = (t / 1.6).fract();
    if phase < 0.5 {
        let r = 8.0 + phase * 18.0;
        for j in 0..14 {
            let a = j as f32 * TAU / 14.0;
            let p = (c + vec2(a.cos() * r, a.sin() * r * 0.6)).round();
            draw_rectangle(p.x, p.y, 1.0, 1.0, FISH_RIPPLE);
        }
    }
}

/// 마을 수첩 "숨은 못"의 그림: 작은 물 웅덩이 위에 맴도는 떼.
pub(super) fn draw_school_note(foot: Vec2, t: f32) {
    const POOL: Color = Color::new(0.20, 0.36, 0.48, 1.0);
    let c = (foot + vec2(0.0, -4.0)).round();
    draw_rectangle(c.x - 9.0, c.y - 4.0, 19.0, 9.0, POOL);
    draw_rectangle(c.x - 11.0, c.y - 2.0, 23.0, 5.0, POOL);
    draw_school(c, t, None);
}

/// 매듭 끈의 빛(줄다리 밧줄 `ridge::ROPE_CREAM`과 같은 크림 + 매듭의 그늘).
const CORD_CREAM: Color = super::ridge::ROPE_CREAM;
const CORD_KNOT: Color = Color::new(0.59, 0.52, 0.39, 1.0);

/// 윗마을의 방울(C-8, 0414 — `World::bell_here`): 선반 오른쪽의 가는 기둥과 팔(판자와 같은 나무), 팔 끝 고리에 받은 방울
/// 그림(`art::CANOPY_BELL`). 친 지 `BELL_SWING`초 동안은 좌우로 흔들리며 잦아든다 — 점 격자를 지키려 정수 px로만 민다.
/// 그림이 없으면 7×6 점 방울.
fn draw_bell(hook: Vec2, ground: f32, since: f32) {
    let post = hook.x - 5.0;
    draw_rectangle(
        post - 1.0,
        hook.y - 2.0,
        4.0,
        ground - hook.y + 2.0,
        BOARD_EDGE,
    );
    draw_rectangle(post, hook.y - 1.0, 2.0, ground - hook.y, BOARD_WOOD);
    draw_rectangle(post, hook.y - 3.0, 7.0, 3.0, BOARD_EDGE);
    draw_rectangle(post + 1.0, hook.y - 2.0, 5.0, 1.0, BOARD_LIT);
    // 한 번도 안 친 방울은 `since`가 무한이다 — sin(∞)은 NaN이라 흔들리는 동안만 셈한다.
    let sway = if since < crate::tuning::BELL_SWING {
        let k = 1.0 - since / crate::tuning::BELL_SWING;
        ((since * 13.0).sin() * crate::tuning::BELL_SWAY * k).round()
    } else {
        0.0
    };
    let (hx, hy) = crate::art::CANOPY_BELL_HOOK;
    let feet = hook + vec2(sway - hx, -hy);
    if !crate::art::draw_canopy_art(crate::art::CANOPY_BELL, feet, false) {
        draw_rectangle(feet.x - 4.0, hook.y + 1.0, 7.0, 5.0, BOARD_EDGE);
        draw_rectangle(feet.x - 3.0, hook.y + 2.0, 5.0, 3.0, BELL_BRASS);
        draw_rectangle(feet.x - 1.0, hook.y + 6.0, 1.0, 1.0, BOARD_EDGE);
    }
}

/// 방울 그림이 없을 때의 놋쇠 빛.
const BELL_BRASS: Color = Color::new(0.85, 0.66, 0.26, 1.0);

/// 다루네 새끼(0373 남은 것 — 받은 `kits_v1`): 집 앞에 서서 저마다 다른 때에 두 팔을 들고 반긴다 — 플레이어가 가까우면
/// 더 자주. 플레이어 쪽을 본다(그림은 오른쪽을 본다). 그림이 없으면 아무것도 그리지 않는다(문틈의 눈은 싸우는 동안만).
pub(super) fn draw_kit(w: &World, k: usize, at: Vec2) {
    let near = w.player.pos.distance(at) < 48.0;
    let period = if near { 1.4 } else { 3.2 };
    let up = ((w.time + k as f32 * 0.9) / period).fract() < if near { 0.45 } else { 0.15 };
    let frame = if up {
        crate::art::WATER_KIT_UP[k % 3]
    } else {
        crate::art::WATER_KIT[k % 3]
    };
    crate::art::draw_water_art(frame, at.round(), w.player.pos.x < at.x, WHITE);
}

/// 걷어 쌓은 가지 더미(0374 — 풀린 뒤 둑 밑 한쪽, `World::branch_heap`): 걸린 가지 셋을 두 단으로 가지런히, 밑에 받침
/// 돌 둘. 수관 마을의 흥정에 쓰였다(`regions.md`) — `paid`면 한 단을 까치 내외에게 줘 밑단 둘만 남는다(0413).
/// 한 단짜리는 받은 더미 그림이 아니라 받은 가지 그림(`HILL_BRANCH` — H-7에 떠내려간 그 가지) 둘을 나란히 놓아 짓는다.
pub(super) fn draw_branch_heap(feet: Vec2, paid: bool) {
    let c = feet.round();
    if !paid && crate::art::draw_water2_art(crate::art::WATER2_HEAP, c + vec2(0.0, 3.0), false, 0) {
        return;
    }
    for dx in [-8.0, 7.0] {
        draw_rectangle(c.x + dx - 2.0, c.y + 1.0, 5.0, 3.0, BRANCH_DARK);
    }
    let tiers: &[(f32, f32)] = if paid {
        &[(-4.0, 0.0), (4.0, 0.0)]
    } else {
        &[(-4.0, 0.0), (4.0, 0.0), (0.0, -4.0)]
    };
    for (k, &(dx, dy)) in tiers.iter().enumerate() {
        draw_branch(c + vec2(dx, dy), 0.0, k as f32 * 0.7 + 0.2);
    }
}

/// 개울 아래를 막은 통나무 더미(M5-2, `wild::LOG_MARK` 칸들): 칸 둘마다 통나무 하나(물가의 것 그림 `WATER_LOG`), 위아래로 엇갈려
/// 쌓는다. 그림이 없으면 굵은 나무 막대(불투명 색).
fn draw_log_jam(cells: &[Vec2]) {
    for (k, pair) in cells.chunks(2).enumerate() {
        let at = pair.iter().copied().sum::<Vec2>() / pair.len() as f32;
        let feet = at + vec2(0.0, if k % 2 == 0 { 6.0 } else { 1.0 });
        if crate::art::draw_water_art(crate::art::WATER_LOG, feet, k % 2 == 1, WHITE) {
            continue;
        }
        let c = feet.round();
        draw_rectangle(c.x - 15.0, c.y - 9.0, 30.0, 9.0, HUT_EDGE);
        draw_rectangle(c.x - 14.0, c.y - 8.0, 28.0, 7.0, HUT_WOOD);
        draw_rectangle(c.x - 14.0, c.y - 8.0, 28.0, 2.0, HUT_WOOD_DARK);
    }
}

/// 외나무 꼭대기의 큰 둥지(0349, 임시 코드 그림): 나무는 지형 굽기가 2×2 벽 칸을 수풀 나무로 그린다 — 둥지만 그 우듬지
/// 위에 얹는다(정렬 그리기 뒤, 배우 위). 불투명한 점만(KB "반투명 섞기는 바탕을 탁하게"). 둥지가 풀리면(`calm`) 왼쪽 반만
/// 남고 뽑힌 가지가 밑동에 흩어진다.
pub(super) fn draw_nest(w: &World) {
    let Some(k) = w.keeper.as_ref() else { return };
    // 다루의 마당(0373)은 둥지가 아니라 통나무 집 — `draw_lodge_house`.
    if w.lodge.is_some() {
        return;
    }
    // 까치 내외의 꼭대기(0409)는 수관의 둥지 — `render/canopy.rs draw_top_nest`.
    if w.is_duo() {
        return;
    }
    // 어치 토리(0423)는 둥지가 아니라 참나무 가지에 앉는다(참나무는 정원 그림 `draw_oak`).
    if w.grove.is_some() {
        return;
    }
    // 조청 할배(0437)의 바람 고개엔 둥지가 없다 — `&`는 주인 틀의 쉬는 자리일 뿐.
    if w.pass.is_some() {
        return;
    }
    let calm = w.yard.as_ref().is_some_and(|y| y.calm);
    let c = k.tree().round();
    // 굽기의 수풀 우듬지는 벽 칸보다 14px 위로 솟고 오른쪽으로 조금 치우친다 — 꼭대기에 얹는다.
    let n = c + vec2(4.0, -25.0);
    if crate::art::has_hill_art() {
        // 그림(0359): 풀리면 오른쪽이 뜯긴 반쪽 — 왼쪽 끝을 온 둥지와 맞춘다(반쪽이 2px 좁다).
        let (frame, dx) = if calm {
            (crate::art::HILL_NEST_HALF, -1.0)
        } else {
            (crate::art::HILL_NEST, 0.0)
        };
        crate::art::draw_hill_art(frame, n + vec2(dx, 8.0), false, WHITE);
        if calm {
            // 밑동의 뽑힌 가지는 가는 코드 선 그대로 — 가지 그림 넷은 배우 곁에서 무겁다(스크린숏).
            draw_dropped_twigs(c);
        }
        return;
    }
    let (cx, rx) = if calm { (n.x - 7.0, 11.0) } else { (n.x, 16.0) };
    draw_ellipse(cx, n.y, rx + 1.0, 7.0, 0.0, BRANCH_DARK);
    draw_ellipse(cx, n.y, rx, 6.0, 0.0, NEST);
    draw_ellipse(cx, n.y - 2.0, rx - 6.0, 2.5, 0.0, NEST_DARK);
    // 삐져나온 가지 — 바깥 테두리에서 밖으로.
    let twigs = if calm { 6 } else { 13 };
    for i in 0..twigs {
        let a = if calm {
            std::f32::consts::PI * (0.55 + i as f32 * 0.17)
        } else {
            i as f32 * 0.483 + 0.2
        };
        let (dx, dy) = (a.cos(), a.sin());
        let p0 = vec2(cx + dx * rx * 0.85, n.y + dy * 5.0);
        let len = 3.0 + (i % 3) as f32 * 2.0;
        let p1 = p0 + vec2(dx, dy * 0.5) * len;
        let col = if i % 2 == 0 { BRANCH } else { BRANCH_DARK };
        draw_line(
            p0.x.round(),
            p0.y.round(),
            p1.x.round(),
            p1.y.round(),
            1.0,
            col,
        );
    }
    if calm {
        draw_dropped_twigs(c);
    }
}

/// 풀린 둥지에서 뽑아 떨어뜨린 가지 — 외나무 밑동(`c`) 둘레의 가는 선 넷.
fn draw_dropped_twigs(c: Vec2) {
    for (dx, dy, a) in [
        (10.0, 22.0, 0.3),
        (22.0, 14.0, -0.5),
        (-16.0, 22.0, 0.9),
        (24.0, 22.0, 0.1),
    ] {
        let p = c + vec2(dx, dy);
        let d = vec2(f32::cos(a), f32::sin(a) * 0.5) * 5.0;
        draw_line(
            p.x - d.x,
            p.y - d.y + 1.0,
            p.x + d.x,
            p.y + d.y + 1.0,
            1.0,
            BRANCH_DARK,
        );
        draw_line(p.x - d.x, p.y - d.y, p.x + d.x, p.y + d.y, 1.0, BRANCH);
    }
}

/// 까치의 잡동사니(0409): 병뚜껑·쇠고리·굽은 철사·단추를 차례로 하나씩(`MAGPIE_JUNK_R` 안) — 받은 그림 넷
/// (`art::CANOPY_JUNK`, 0490 — 한 무더기에 하나, 12px쯤이라 걸림돌의 크기와 같다), 그림이 없을 때만 아래의 코드 그림(둘씩).
/// `lift`는 공중 높이(px).
fn draw_junk(at: Vec2, lift: f32, i: usize) {
    const METAL: Color = Color::new(0.74, 0.76, 0.80, 1.0);
    const METAL_DARK: Color = Color::new(0.36, 0.38, 0.44, 1.0);
    const CAP: Color = Color::new(0.82, 0.30, 0.26, 1.0);
    const BUTTON: Color = Color::new(0.30, 0.52, 0.80, 1.0);
    let p = (at - vec2(0.0, lift)).round();
    if lift <= 0.0 {
        draw_ellipse(
            p.x,
            p.y + 2.0,
            6.0,
            2.0,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
    }
    let kind = i % crate::art::CANOPY_JUNK_SIZE.len();
    let (_, h) = crate::art::CANOPY_JUNK_SIZE[kind];
    // 그림의 가운데가 떨어진 자리에 오게: 발 = 가운데에서 키의 반 아래.
    let feet = p + vec2(0.0, (h / 2.0).floor());
    if crate::art::draw_canopy_art(crate::art::CANOPY_JUNK + kind as u32, feet, false) {
        return;
    }
    // 한 무더기 = 둘씩 — 종류는 차례로 돌린다.
    for (j, off) in [vec2(-2.0, 0.0), vec2(3.0, -1.0)].into_iter().enumerate() {
        let q = p + off;
        match (i + j) % 4 {
            0 => {
                draw_circle(q.x, q.y, 2.5, CAP);
                draw_circle_lines(q.x, q.y, 2.5, 1.0, METAL_DARK);
            }
            1 => draw_circle_lines(q.x, q.y, 2.5, 1.0, METAL),
            2 => {
                draw_line(q.x - 3.0, q.y + 1.0, q.x, q.y - 1.0, 1.0, METAL_DARK);
                draw_line(q.x, q.y - 1.0, q.x + 3.0, q.y + 1.0, 1.0, METAL);
            }
            _ => {
                draw_circle(q.x, q.y, 2.0, BUTTON);
                draw_rectangle(q.x - 1.0, q.y - 1.0, 1.0, 1.0, METAL);
            }
        }
    }
    // 반짝: 위 칸 하나.
    draw_rectangle(p.x - 1.0, p.y - 3.0, 1.0, 1.0, WHITE);
}

/// 꿈속 싸움터를 두른 실(0478, `World::dream_pen`): 여덟 칸마다 살짝 처지는 보랏빛 실 한 줄 — 넘을 수 없는 끝. 화면 안만,
/// 풀 위에 그린다(풀에 묻히면 보이지 않는 벽이 된다).
pub(super) fn draw_dream_pen(w: &World, cam: Vec2) {
    const SILK: Color = Color::new(0.78, 0.62, 0.95, 1.0);
    const SILK_LO: Color = Color::new(0.36, 0.24, 0.48, 1.0);
    let Some(b) = w.dream_pen else { return };
    let view = Rect::new(cam.x - 8.0, cam.y - 8.0, 400.0, 220.0);
    // 실이 숨 쉬듯 1px 흔들린다.
    let sway = |k: f32| ((k * 0.13 + w.time * 1.6).sin() * 1.4).round();
    let dot = |x: f32, y: f32, dw: f32, dh: f32| {
        if view.contains(vec2(x, y)) {
            draw_rectangle(x, y + 1.0, dw, dh, SILK_LO);
            draw_rectangle(x, y, dw, dh, SILK);
        }
    };
    let mut x = b.x.round();
    while x < b.right() {
        for y in [b.y.round(), b.bottom().round()] {
            dot(x, y + sway(x), 3.0, 1.0);
        }
        x += 3.0;
    }
    let mut y = b.y.round();
    while y < b.bottom() {
        for x in [b.x.round(), b.right().round()] {
            dot(x + sway(y), y, 1.0, 3.0);
        }
        y += 3.0;
    }
}

/// 황새 싸움터(P4): 땅에 누운 가지(바람막이) — 바닥 다음, 배우 앞. 사라지기 1초 전부터 깜빡인다.
pub(super) fn draw_yard(w: &World) {
    let Some(y) = w.yard.as_ref() else { return };
    for (i, b) in y.branches.iter().enumerate() {
        if !b.lying() {
            continue;
        }
        let left = t::STORK_BRANCH_FALL + b.keep - b.time;
        if left < 1.0 && (w.time * 10.0) as i32 % 2 == 0 {
            continue;
        }
        if y.junk {
            draw_junk(b.pos, 0.0, i);
        } else {
            draw_branch(b.pos, 0.0, i as f32 * 2.1 + b.pos.x * 0.07);
        }
    }
}

/// 황새 싸움터(P4) 공중: 떨어지는 가지(그림자는 예고와 같이 바닥에) + 날갯바람 무늬. 날개를 드는 동안 옅은 줄이 미리
/// 화면을 지나고(어느 쪽으로 불지), 부는 동안은 짙은 줄이 미는 쪽으로 흐른다. 바람막이 뒤(`wild::sheltered`)는 줄이
/// 끊긴다 — 어디에 서면 되는지가 보인다. 배우 위에 그린다.
pub(super) fn draw_gust(w: &World, cam: Vec2) {
    let Some(y) = w.yard.as_ref() else { return };
    if y.calm {
        draw_breeze(w, cam);
    }
    for (i, b) in y.branches.iter().enumerate() {
        if let Some(k) = b.falling() {
            if y.junk {
                draw_junk(b.pos, (1.0 - k) * 120.0, i);
            } else {
                draw_branch(b.pos, (1.0 - k) * 120.0, i as f32 * 2.1 + b.pos.x * 0.07);
            }
        }
    }
    let Some(s) = w
        .enemies
        .iter()
        .find(|e| e.alive && !e.spent && e.sp().behavior == crate::species::Behavior::Stork)
    else {
        return;
    };
    let crate::enemy::State::Howl { time } = s.state else {
        return;
    };
    let dir = s.facing.normalize_or(vec2(1.0, 0.0));
    let warn = time < t::STORK_GUST_WARN;
    let side = vec2(-dir.y, dir.x);
    let n = if warn { 14 } else { 40 };
    let speed = if warn { 60.0 } else { 260.0 };
    let len = if warn { 4 } else { 10 };
    let span = 360.0;
    let mid = cam + vec2(160.0, 90.0);
    for k in 0..n {
        let h = hash(k, 7, 31) as f32;
        let along = ((time * speed + h % 997.0) % span) - span * 0.5;
        let across = ((h / 997.0) % span) - span * 0.5;
        let p = mid + dir * along + side * across;
        if w.room.is_solid(p, 0.0)
            || crate::wild::sheltered(p, dir, w.room.grass.as_ref(), &y.branches)
        {
            continue;
        }
        for j in (1..=len).rev() {
            let q = (p - dir * j as f32).round();
            draw_rectangle(q.x, q.y, 1.0, 1.0, GUST_TAIL);
        }
        let q = p.round();
        draw_rectangle(q.x, q.y, 1.0, 1.0, GUST);
    }
}

/// 풀린 뒤 마루를 넘는 약한 바람 한 줄(0352, `regions.md`): 주인 자리 높이의 띠(±`BAND`)를 풀 부스러기가 천천히 동쪽으로
/// 흘러간다. 밀지 않는다 — 그림만. 날갯바람(260px/s·꼬리 10)보다 훨씬 느리고 짧게, 수도 적게.
fn draw_breeze(w: &World, cam: Vec2) {
    const BAND: f32 = 28.0;
    let Some(k) = w.keeper.as_ref() else { return };
    let span = 400.0;
    for i in 0..9 {
        let h = hash(i, 11, 53) as f32;
        let x = cam.x - 40.0 + ((w.time * (22.0 + (h % 13.0)) + h % 701.0) % span);
        let y = k.at.y - 20.0 + ((h / 701.0) % (BAND * 2.0)) - BAND
            + (w.time * 1.3 + i as f32).sin() * 3.0;
        let p = vec2(x, y);
        if w.room.is_solid(p, 0.0) {
            continue;
        }
        for j in 1..=3 {
            let q = (p - vec2(j as f32 * 1.5, 0.0)).round();
            draw_rectangle(q.x, q.y, 1.0, 1.0, GUST_TAIL);
        }
        let q = p.round();
        draw_rectangle(q.x, q.y, 1.0, 1.0, GUST);
    }
}

/// 2장 T3 동행: 몸(돌아온 모습 줄)과, 손 칸이 가득할 때 머리 위의 표시 — 곁(함께 치기를 열 수 있는 거리)이면 또렷이 뛰고,
/// 멀면 옅게 서 있다(곁으로 오라는 뜻). 막 찬 동안은 몸이 살짝 뜬다. `hop`이 있으면 달려온 이웃(배운 손, 0471) — 그만큼
/// 떠서 그리고 머리 위 표시는 없다.
pub(super) fn draw_companion(
    art: &Art,
    w: &World,
    c: &crate::wild::Companion,
    hop: Option<f32>,
    alpha: f32,
) {
    // 디딤돌 자리에 앉은 콩이는 들판의 사람(말린 콩이)으로 그린다(0378).
    if hop.is_none() && w.companion_seated() {
        return;
    }
    let riding = hop.is_none() && w.aboard;
    let mut q = lerp(c.prev_pos, c.pos, alpha);
    // 걷기 칸은 틱에 0.3px(초에 18px) 넘게 갈 때만 — 곁 자리에 거의 다 와서 천천히 다가가는 동안은 선 칸(0380).
    // 배에 탄 동안(0496)은 배와 같이 움직일 뿐 걷지 않는다 — 선 칸으로 가만히, 다리가 뱃전에 가려지게 조금 내려.
    let moving = (c.pos - c.prev_pos).length() > 0.3 && !riding;
    if riding {
        q.y += crate::tuning::BOAT_STAND_DROP;
    }
    let lift = if c.pose > 0.0 && c.who != world::Who::Kongi {
        -2.0
    } else {
        0.0
    } - hop.unwrap_or(0.0).round();
    let row = match c.who {
        world::Who::Momo => art::MOMO_BLOOM_ROW,
        world::Who::Doto => art::DOTO_ROW + 1,
        world::Who::Kongi => art::KONGI_BACK_ROW,
        world::Who::Susu => art::SUSU_ROW,
        _ => art::RACCOON_ROW,
    };
    if c.who == world::Who::Kongi && c.kick.is_some() {
        draw_roll_lane(w, c.pos, w.player.facing);
    }
    if let Some(pl) = c.pull {
        draw_pull_rope(q, &pl);
    }
    if let Some(sp) = c.split {
        draw_split(&sp);
    }
    // 도토의 이어 치기(0421): 달려가지 않고 그 자리에서 열매를 던진다 — 맞기까지 작은 열매가 포물선으로 난다.
    if let (world::Who::Doto, Some((at, left))) = (c.who, c.dash) {
        let k = 1.0 - (left / crate::tuning::COMP_FOLLOW_DELAY).clamp(0.0, 1.0);
        let ground = (q + vec2(0.0, -4.0)).lerp(at, k);
        let up = (k * std::f32::consts::PI).sin() * 10.0;
        draw_nut(ground + vec2(0.0, -up), false);
    }
    // 콩이(0378)는 제 몸짓 칸으로: 말기·구르기는 공, 다 굴러 펴는 동안은 반쯤 만 칸, 이어 치기는 박치기.
    let kongi = (c.who == world::Who::Kongi)
        .then(|| {
            use art::frame as F;
            if c.kick.is_some() {
                Some(F::BALL)
            } else if c.roll.is_some() {
                Some(F::BALL + ((w.time * 16.0) as u32) % 2)
            } else if c.unroll > 0.0 {
                Some(F::KONGI_HALF)
            } else if c.pose > 0.0 {
                Some(F::KONGI_BUTT)
            } else {
                None
            }
        })
        .flatten();
    match kongi.and_then(|f| art.critter(f, row)) {
        Some(cell) => {
            let feet = vec2(
                q.x,
                (q.y - 9.0).round() + art::CRITTER_FOOT - hop.unwrap_or(0.0).round(),
            );
            cell.draw(feet, Vec2::ONE, c.face_left, WHITE);
        }
        None => super::actors::draw_critter_at(
            art,
            row,
            q + vec2(0.0, lift),
            c.face_left,
            moving,
            w.time,
        ),
    }
    if let Some(near) = hop.is_none().then(|| w.companion_hand_marker()).flatten() {
        let bob = if near {
            (w.time * 6.0).sin().abs() * -2.0
        } else {
            0.0
        };
        let top = (q + vec2(0.0, -22.0 + bob)).round();
        let glow = world::HAND_GLOW;
        let a = if near { 1.0 } else { 0.45 };
        // 맞잡은 두 손: 작은 마름모 둘이 맞닿는다(글 없이).
        for (dx, col) in [(-2.0, glow), (2.0, WHITE)] {
            let col = Color::new(col.r, col.g, col.b, a);
            draw_rectangle(top.x + dx - 1.0, top.y - 2.0, 2.0, 4.0, col);
            draw_rectangle(top.x + dx - 2.0, top.y - 1.0, 4.0, 2.0, col);
        }
    }
}

/// 쪼개 치기(0421): 던져 올린 큰 열매(땅에는 커지는 그림자 — 어디에 떨어질지)와, 친 뒤 부채꼴로 나는 조각 여섯.
fn draw_split(sp: &crate::wild::Split) {
    if !sp.struck() {
        let (ground, up) = sp.nut();
        let land = sp.at.round();
        let w = 2.0 + (sp.toss * 4.0).round();
        draw_rectangle(
            land.x - w / 2.0,
            land.y + 2.0,
            w,
            2.0,
            Color::new(0.0, 0.0, 0.0, 0.3),
        );
        draw_nut(ground + vec2(0.0, -up), true);
        return;
    }
    for i in 0..crate::wild::SPLIT_FAN.len() {
        if sp.live & (1 << i) == 0 {
            continue;
        }
        let q = sp.shard(i).round();
        // 조각: 어두운 테 + 밝은 속살 2×2, 뒤로 껍질 자국 두 점(불투명 점만 — 반투명 섞기는 올리브색이 된다).
        // 풀 위에서도 읽히게 테를 두른다(KB: 눈에 띄어야 하는 작은 물체는 바깥선).
        for k in [5.0, 3.5] {
            let b = (sp.shard(i) - sp.shard_dir(i) * k).round();
            draw_rectangle(b.x, b.y, 1.0, 1.0, world::NUT_SHELL);
        }
        draw_rectangle(q.x - 2.0, q.y - 1.0, 4.0, 2.0, NUT_RIM);
        draw_rectangle(q.x - 1.0, q.y - 2.0, 2.0, 4.0, NUT_RIM);
        draw_rectangle(q.x - 1.0, q.y - 1.0, 2.0, 2.0, NUT_MEAT);
    }
}

/// 도토리 한 알(코드 그림 — 바깥선·깍정이·껍질·빛 한 점). `big`이면 쪼개 치기의 큰 열매(7×8), 아니면 이어 던지기(4×5).
fn draw_nut(at: Vec2, big: bool) {
    const K: Color = Color::new(0.24, 0.13, 0.07, 1.0);
    const C: Color = Color::new(0.43, 0.29, 0.15, 1.0);
    const B: Color = world::NUT_SHELL;
    const H: Color = Color::new(0.88, 0.66, 0.4, 1.0);
    let rows: &[&[u8]] = if big {
        &[
            b"..KKK..", b".KCCCK.", b"KCCCCCK", b"KBBBBBK", b"KBHBBBK", b"KBHBBBK", b".KBBBK.",
            b"..KKK..",
        ]
    } else {
        &[b".KK.", b"KCCK", b"KBHK", b"KBBK", b".KK."]
    };
    let w = rows[0].len() as f32;
    let o = (at - vec2(w / 2.0, rows.len() as f32 / 2.0)).round();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.iter().enumerate() {
            let col = match ch {
                b'K' => K,
                b'C' => C,
                b'B' => B,
                b'H' => H,
                _ => continue,
            };
            draw_rectangle(o.x + x as f32, o.y + y as f32, 1.0, 1.0, col);
        }
    }
}

/// 쪼갠 열매의 속살 빛·조각의 테.
const NUT_MEAT: Color = Color::new(0.96, 0.84, 0.6, 1.0);
const NUT_RIM: Color = Color::new(0.24, 0.13, 0.07, 1.0);

/// 줄 당기기의 갈고리 줄(0408): 수수 손에서 갈고리까지. 날아가는 동안은 늘어져 출렁이고, 걸려 당기는 동안은 곧게
/// 팽팽하다 — 당긴 뒤엔 Naïl 쪽 끝부터 감겨 짧아진다. 줄은 불투명 점(반투명 섞기는 올리브색이 된다 — KB 픽셀 아트 노트),
/// 갈고리는 쇠빛 3×3.
fn draw_pull_rope(hand: Vec2, pl: &crate::wild::Pull) {
    let hand = hand + vec2(0.0, -6.0);
    let taut = pl.out >= 1.0;
    let end = if taut {
        // 감기는 동안: 갈고리 쪽이 손으로 다가온다.
        let k = (pl.hold / crate::tuning::TOGETHER_PULL_HOLD).clamp(0.0, 1.0);
        hand.lerp(pl.to, k)
    } else {
        pl.hook()
    };
    let d = end - hand;
    let len = d.length();
    let n = (len / 2.0).ceil().max(1.0) as i32;
    let side = vec2(-d.y, d.x).normalize_or_zero();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let sag = if taut {
            0.0
        } else {
            (t * std::f32::consts::PI).sin() * (3.0 + (1.0 - pl.out) * 4.0)
        };
        let q = (hand + d * t + side * sag * 0.3 + vec2(0.0, sag)).round();
        draw_rectangle(q.x, q.y, 1.0, 1.0, ROPE);
    }
    let h = end.round();
    draw_rectangle(h.x - 1.0, h.y - 1.0, 3.0, 3.0, SACK_EDGE);
    draw_rectangle(h.x, h.y - 1.0, 1.0, 2.0, HOOK_LIT);
}

/// 갈고리의 쇠빛.
const HOOK_LIT: Color = Color::new(0.80, 0.82, 0.86, 1.0);

/// 굴려 보내기의 길(0378): 콩이가 몸을 만 동안 굴러 갈 길을 점선으로 — 벽·깊은 물·높이가 다른 곳에서 끊긴다.
/// 띠 예고(받아침)와 헷갈리지 않게 면 없이 손 칸 빛의 점만. 점은 불투명으로(반투명 복숭아색은 풀 위에서 올리브색이 된다 —
/// KB `guides/pixel-art-without-an-artist.md`), 멀어질수록 점 사이를 벌려 옅어 보이게.
fn draw_roll_lane(w: &World, from: Vec2, facing: Vec2) {
    let dir = facing.normalize_or(vec2(1.0, 0.0));
    let mut at = from;
    let mut gone = 0.0;
    let mut next_dot = 8.0;
    while gone < crate::tuning::TOGETHER_ROLL_DIST {
        let next = at + dir * 4.0;
        if w.room.is_solid(next, 4.0) || !w.room.same_level(at, next) {
            break;
        }
        at = next;
        gone += 4.0;
        if gone >= next_dot {
            let q = (at + vec2(0.0, 4.0)).round();
            draw_rectangle(q.x, q.y, 2.0, 1.0, world::HAND_GLOW);
            next_dot += if gone < crate::tuning::TOGETHER_ROLL_DIST * 0.5 {
                8.0
            } else {
                12.0
            };
        }
    }
}

const HULL_EDGE: Color = Color::new(0.20, 0.13, 0.09, 1.0);
const HULL: Color = Color::new(0.42, 0.28, 0.17, 1.0);
const DECK: Color = Color::new(0.60, 0.43, 0.27, 1.0);
const DECK_LIT: Color = Color::new(0.70, 0.52, 0.33, 1.0);
const DECK_SEAM: Color = Color::new(0.36, 0.24, 0.15, 1.0);
/// 떠내려가는 배의 몸 치수(px, 0366): 뱃전 윗면 두께·뱃전 높이(북쪽 안벽)·남쪽 바깥 뱃몸·뱃머리·고물 길이.
const HULL_GW: f32 = 3.0;
const HULL_WALL: f32 = 6.0;
const HULL_SIDE: f32 = 9.0;
const HULL_BOW: f32 = 32.0;
const HULL_STERN: f32 = 9.0;
const GUNWALE: Color = Color::new(0.72, 0.53, 0.32, 1.0);
const GUNWALE_LIT: Color = Color::new(0.86, 0.68, 0.43, 1.0);
const HULL_INNER: Color = Color::new(0.48, 0.33, 0.20, 1.0);
const HULL_WET: Color = Color::new(0.28, 0.19, 0.13, 1.0);
const FOAM: Color = Color::new(0.80, 0.90, 0.91, 1.0);
const BANK: Color = Color::new(0.27, 0.45, 0.25, 1.0);
const BANK_DARK: Color = Color::new(0.19, 0.33, 0.20, 1.0);
const BANK_LIP: Color = Color::new(0.42, 0.32, 0.22, 1.0);
const REED: Color = Color::new(0.52, 0.66, 0.30, 1.0);
const REED_TIP: Color = Color::new(0.70, 0.58, 0.34, 1.0);
pub(super) const LOG_BARK: Color = Color::new(0.45, 0.31, 0.19, 1.0);
pub(super) const LOG_BARK_DARK: Color = Color::new(0.30, 0.20, 0.12, 1.0);
pub(super) const LOG_END: Color = Color::new(0.80, 0.66, 0.44, 1.0);
pub(super) const LOG_RING: Color = Color::new(0.58, 0.44, 0.28, 1.0);

/// 떠내려가는 배의 바닥 층(0366): 강가·배·판자 → 짐. 물살 뒤에 그린다(`sorted::draw_ground_hazards`) —
/// 배의 몸이 흐르는 물 아래로 비치지 않게.
pub(super) fn draw_drift_deck(w: &World) {
    if w.drift.is_some() {
        draw_drift(w);
        draw_guard(w);
    }
}

/// 배 그림의 발밑: 멎으면 살짝 일렁인다.
fn boat_feet(w: &World, p: crate::wild::Pilot, at: Vec2) -> Vec2 {
    let bob = if p.vel.length() > 8.0 {
        0.0
    } else {
        ((w.time * 2.2).sin() * 0.8).round()
    };
    at + vec2(0.0, 7.0 + bob)
}

/// 나룻배의 앞쪽(T5, 0367 → 0496): 가까운 뱃전(`art::BOAT_FRONT`)을 탄 이들 위에 한 번 더 — 3/4에서 가까운 뱃몸이 앉은
/// 엉덩이와 다리를 가린다. 뱃전의 윗선은 휘어 있어(가운데가 낮다) 줄 하나로 자르지 않고 따로 뽑은 칸을 쓴다.
pub(super) fn draw_boat_front(w: &World, at: Vec2) {
    let Some(p) = w.pilot else { return };
    crate::art::draw_boat_art(crate::art::BOAT_FRONT, boat_feet(w, p, at), p.face_left);
}

/// 배에 탄 플레이어(0496): Naïl은 앉은 그림(장대를 쥔 두 발톱), 다른 캐릭터는 앉은 그림이 없어 서 있는 첫 칸으로 가만히 —
/// 배가 움직여도 걷는 칸이 나오지 않게. 다리는 앞 뱃전이 가린다.
pub(super) fn draw_rider_player(art: &Art, w: &World, alpha: f32) {
    let p = &w.player;
    let pos = lerp(p.prev_pos, p.pos, alpha);
    let row = match p.kit {
        crate::equipment::Character::Mole => {
            let feet = vec2(pos.x, pos.y.round() + t::BOAT_SIT_FOOT);
            if !crate::art::draw_boat_art(crate::art::BOAT_NAIL_SIT, feet, p.face_left) {
                super::actors::draw_nail_at(art, pos, p.face_left, w.time);
            }
            return;
        }
        crate::equipment::Character::Momo => art::MOMO_BLOOM_ROW,
        crate::equipment::Character::Doto => art::DOTO_BACK_ROW,
        crate::equipment::Character::Kongi => art::KONGI_BACK_ROW,
    };
    let low = pos + vec2(0.0, t::BOAT_STAND_DROP);
    super::actors::draw_critter_at(art, row, low, p.face_left, false, w.time);
}

/// 배에 탄 포포(0496): 앉은 그림. 그림이 없으면 false(서 있는 그림으로).
pub(super) fn draw_rider_popo(pos: Vec2, face_left: bool) -> bool {
    let feet = vec2(pos.x, pos.y.round() + t::BOAT_SIT_FOOT);
    crate::art::draw_boat_art(crate::art::BOAT_POPO_SIT, feet, face_left)
}

/// 못을 다니는 나룻배(T5, 0367): 물 위의 배 그림(`art::BOAT_HULL`, 0496의 긴 배) — 뱃머리가 가는 쪽, 물에 살짝 일렁인다.
/// 물살 뒤·탄 이 앞에 그린다(`sorted::draw_ground_hazards`).
pub(super) fn draw_pilot_boat(w: &World, alpha: f32) {
    let Some(p) = w.pilot else { return };
    let at = lerp(p.prev, p.pos, alpha);
    let feet = boat_feet(w, p, at);
    let back = if p.face_left { 1.0 } else { -1.0 };
    // 물에 잠긴 테: 배 밑의 짙은 물그림자 한 줄(뱃몸 바닥은 고물 쪽으로 치우쳐 있다) + 옆 물결 점.
    draw_rectangle(
        (at.x + back * 6.0 - 17.0).round(),
        (feet.y - 1.0).round(),
        34.0,
        2.0,
        HULL_WET,
    );
    let moving = p.vel.length() > 12.0;
    if moving {
        for k in 0..3 {
            let ph = (w.time * 6.0 + k as f32).rem_euclid(3.0);
            let x = at.x + back * (28.0 + ph * 3.0 + k as f32 * 3.0);
            draw_rectangle(x.round(), (feet.y - 4.0 + k as f32).round(), 2.0, 1.0, FOAM);
        }
    }
    if !crate::art::draw_boat_art(crate::art::BOAT_HULL, feet, p.face_left) {
        draw_dry_boat(at);
    }
    // 장대(타고 있을 때): 모는 이 손에서 고물 쪽 물로 비스듬히. 탄 이·앞 뱃전 뒤에 그려 거의 가린다(1.1.0과 같다 — 보이게
    // 앞에 그려 보니 뱃몸과 같은 빛이라 안 읽히고 머리 위로 솟은 끝은 더듬이 같았다, 0494 "하지 않은 것").
    if w.aboard {
        let (stand, _) = crate::wild::Pilot::seat(at, p.face_left, w.boat_crew());
        let sway = (w.time * 3.0).sin() * 1.5 * (p.vel.length() / t::BOAT_SPEED).min(1.0);
        let top = stand + vec2(-back * 2.0, -14.0);
        let foot = stand + vec2(back * (12.0 + sway), 6.0);
        let n = (foot - top).length().ceil() as i32;
        for k in 0..=n {
            let q = top.lerp(foot, k as f32 / n as f32).round();
            draw_rectangle(
                q.x,
                q.y,
                1.0,
                1.0,
                if k < 3 { GUNWALE_LIT } else { GUNWALE },
            );
        }
    }
}

/// 떠내려가는 배(T4, 0365): 위아래 강가가 흐르고(배가 동쪽으로 가니 서쪽으로 미끄러진다 — 물살 `draw_stream`과 같은 빠르기),
/// 배 바닥은 판자 + 둘레의 뱃전·동쪽 뱃머리. 불투명 색만(KB — 반투명 섞기는 바닥 위에서 얼룩이 된다).
fn draw_drift(w: &World) {
    let Some(d) = w.drift.as_ref() else { return };
    let speed = t::STREAM_PUSH * 0.9;
    let shift = w.time * speed;
    let width = w.room.grid.as_ref().map_or(320.0, |g| g.w as f32 * 16.0);
    let height = w.room.grid.as_ref().map_or(192.0, |g| g.h as f32 * 16.0);
    // 강가 둘: 위는 아래로 물가(흙 턱이 물 쪽), 아래는 위로 물가.
    for (y0, lip) in [(0.0, 16.0), (height - 16.0, height - 18.0)] {
        draw_rectangle(0.0, y0, width, 16.0, BANK);
        draw_rectangle(0.0, lip, width, 2.0, BANK_LIP);
        // 흐르는 것: 짙은 풀 얼룩 · 갈대 · 돌 — 월드 x에 묶인 격자를 `shift`만큼 서쪽으로 민다.
        let top = y0 < 1.0;
        for k in -1..((width / 12.0) as i32 + 2) {
            let base = k as f32 * 12.0;
            let x = (base - shift.rem_euclid(12.0)).round();
            let n = (k as f32 + (shift / 12.0).floor()) as i32;
            let h = (n.wrapping_mul(2654435761u32 as i32) as u32 >> 7) % 97;
            let yy = if top {
                y0 + 3.0 + (h % 7) as f32
            } else {
                y0 + 4.0 + (h % 7) as f32
            };
            if h.is_multiple_of(3) {
                draw_rectangle(x, yy, 5.0, 2.0, BANK_DARK);
            }
            if h % 5 == 1 {
                // 갈대 셋: 물가 쪽으로 기운다.
                let foot = if top { y0 + 14.0 } else { y0 + 2.0 };
                for (dx, len) in [(0.0, 6.0), (2.0, 8.0), (4.0, 5.0)] {
                    let ty = if top { foot - len } else { foot };
                    draw_rectangle(x + dx, ty, 1.0, len, REED);
                    let tip = if top { ty } else { ty + len - 2.0 };
                    draw_rectangle(x + dx, tip, 1.0, 2.0, REED_TIP);
                }
            } else if h % 7 == 2 {
                let sy = if top { y0 + 11.0 } else { y0 + 2.0 };
                draw_rectangle(x, sy, 5.0, 3.0, HULL_EDGE);
                draw_rectangle(x + 1.0, sy, 3.0, 2.0, STONE);
                draw_rectangle(x + 1.0, sy, 2.0, 1.0, STONE_LIT);
            }
        }
    }
    // 배(0366에서 다시): 3/4로 본 거룻배. 걷는 바닥 `deck`는 판자 그대로 두고, 그 둘레를 높이로 세운다 —
    // 북쪽 뱃전은 윗면 + 보는 쪽을 향한 안벽, 남쪽 뱃전은 윗면 + 물에 잠기는 데까지의 바깥 뱃몸,
    // 동쪽 뱃머리는 둘이 한 점으로 모이고(덮인 이물 갑판) 서쪽 고물은 둥글게 닫힌다. 북쪽 물선은 배 뒤라 안 보인다.
    let (lo, hi) = (d.deck.0.round(), d.deck.1.round());
    draw_drift_water(width, height, shift, w.time);
    draw_drift_wake(lo, hi, shift, w.time);
    draw_hull(lo, hi, shift, w.time);
    // 판자: 가로로 긴 판, 6px마다 이음, 줄마다 이음 자리를 엇갈린다.
    let rows = ((hi.y - lo.y) / 6.0) as i32;
    for r in 0..rows {
        let y = lo.y + r as f32 * 6.0;
        draw_rectangle(lo.x, y, hi.x - lo.x, 6.0, DECK_SEAM);
        draw_rectangle(lo.x, y, hi.x - lo.x, 5.0, DECK);
        draw_rectangle(lo.x, y, hi.x - lo.x, 1.0, DECK_LIT);
        let off = if r % 2 == 0 { 0.0 } else { 23.0 };
        let mut x = lo.x + 17.0 + off;
        while x < hi.x - 2.0 {
            draw_rectangle(x, y, 1.0, 5.0, DECK_SEAM);
            x += 46.0;
        }
    }
    // 배의 흔들림은 그리지 않는다: 싸움터는 멎어 있다(T4). 대신 물이 움직인다(0380).
}

const DRIFT_STREAK: Color = Color::new(0.52, 0.76, 0.86, 1.0);
const DRIFT_LEAF: Color = Color::new(0.46, 0.62, 0.26, 1.0);

/// 떠내려가는 배 둘레의 물(0380, 사장 "애니메이션도 없고 … 뭐가 어떻게 된건지 이해하기 힘듦"): 강가와 같은 빠르기로
/// 서쪽으로 흘러가는 물결 줄(밝은 머리 + 옅은 꼬리)과 떠가는 잎·잔가지. 배가 덮는 곳은 배가 위에 그린다.
/// 자리는 줄마다 강가처럼 `shift`로 민 격자 — 프레임마다 같은 자리에서 같은 것이 흘러간다.
fn draw_drift_water(width: f32, height: f32, shift: f32, time: f32) {
    let mut y = 21.0;
    let mut row = 0u32;
    while y < height - 20.0 {
        let gap = 52.0 + (row % 3) as f32 * 9.0;
        // 줄마다 조금 다른 빠르기 — 가운데 물이 빠르다(물이 한 장으로 미끄러져 보이지 않게).
        let mid = 1.0 - ((y - height * 0.5) / (height * 0.5)).abs();
        let run = shift * (0.9 + 0.35 * mid);
        let base = (row as f32 * 17.0).rem_euclid(gap);
        for k in -1..((width / gap) as i32 + 2) {
            let n = (k as f32 + (run / gap).floor()) as i32;
            let h =
                ((n.wrapping_mul(2654435761u32 as i32) as u32) >> 9).wrapping_add(row * 31) % 61;
            let x = (k as f32 * gap + base - run.rem_euclid(gap) + (h % 13) as f32).round();
            let wob = (((time * 2.0 + n as f32 * 0.7).sin()) * 0.6).round();
            if h % 4 != 3 {
                // 머리(서쪽 끝 — 흘러가는 쪽)는 거품빛, 몸은 물보다 밝은 줄. 둘에 하나는 아래에 짧은 둘째 줄.
                let len = 9.0 + (h % 12) as f32;
                draw_rectangle(x, y + wob, len, 1.0, DRIFT_STREAK);
                draw_rectangle(x, y + wob, 3.0, 1.0, FOAM);
                if h.is_multiple_of(2) {
                    draw_rectangle(
                        x + 3.0,
                        y + wob + 1.0,
                        (len * 0.5).round(),
                        1.0,
                        DRIFT_STREAK,
                    );
                }
            } else if h % 8 == 3 {
                // 잎 하나.
                draw_rectangle(x, y + wob, 3.0, 2.0, DRIFT_LEAF);
                draw_rectangle(x + 1.0, y + wob, 1.0, 1.0, REED_TIP);
            } else {
                // 잔가지 하나.
                draw_rectangle(x, y + wob + 1.0, 6.0, 1.0, LOG_BARK_DARK);
                draw_rectangle(x + 1.0, y + wob, 3.0, 1.0, LOG_BARK);
            }
        }
        y += 7.0 + (row % 2) as f32 * 2.0;
        row += 1;
    }
}

/// 뱃머리가 가르는 물(V자로 벌어지는 두 줄)과 고물 뒤로 길게 남는 물자국(0380) — 배가 동쪽으로 간다는 것을 물이 말한다.
/// 줄은 짧은 토막이 바깥·뒤로 흘러가게 그려 멎은 그림이 아니게 한다.
fn draw_drift_wake(lo: Vec2, hi: Vec2, shift: f32, time: f32) {
    let n_top = lo.y - HULL_WALL - HULL_GW;
    let tip = ((n_top + hi.y) * 0.5).round();
    let stem = hi.x + HULL_BOW - 2.0;
    let water = hi.y + HULL_GW + HULL_SIDE;
    // 뱃머리 물: 이물 끝에서 위·아래 뱃전 바깥으로 비스듬히 뒤로.
    for side in [-1.0f32, 1.0] {
        let edge = if side < 0.0 { n_top - 1.0 } else { water + 1.0 };
        for k in 0..9 {
            let u = ((k as f32 * 4.0 + time * 26.0).rem_euclid(36.0)) / 36.0;
            let x = stem + 2.0 - u * (HULL_BOW + 22.0);
            let y = tip + (edge - tip) * (u * 1.25).min(1.0) + side * u * 6.0;
            let len = if u < 0.5 { 2.0 } else { 3.0 };
            draw_rectangle(
                x.round(),
                y.round(),
                len,
                1.0,
                if u < 0.6 { FOAM } else { DRIFT_STREAK },
            );
        }
    }
    // 고물 뒤 물자국: 위·아래로 조금씩 벌어지며 서쪽으로 길게.
    let stern = lo.x - HULL_STERN;
    for (side, y0) in [(-1.0f32, n_top + 3.0), (1.0, water - 3.0)] {
        for k in 0..8 {
            let u = ((k as f32 * 9.0 + shift * 1.2).rem_euclid(72.0)) / 72.0;
            let x = stern - 2.0 - u * 72.0;
            let y = y0 + side * u * 8.0;
            let len = (5.0 - u * 3.0).round().max(2.0);
            draw_rectangle(
                (x - len).round(),
                y.round(),
                len,
                1.0,
                if u < 0.35 { FOAM } else { DRIFT_STREAK },
            );
        }
    }
}

/// 떠내려가는 배가 덮는 네모(뱃머리·고물·뱃전·바깥 뱃몸까지)에 `c` 둘레 `r`가 닿는가(0366 — 더하기 빛을 거른다).
pub(super) fn under_boat(w: &World, c: Vec2, r: f32) -> bool {
    if let Some(p) = w.pilot {
        if (c.x - p.pos.x).abs() < 28.0 + r && c.y + r > p.pos.y - 20.0 && c.y - r < p.pos.y + 8.0 {
            return true;
        }
    }
    let Some(d) = w.drift.as_ref() else {
        return false;
    };
    let (lo, hi) = (d.deck.0, d.deck.1);
    let (x0, y0) = (lo.x - HULL_STERN - 2.0, lo.y - HULL_WALL - HULL_GW - 2.0);
    let (x1, y1) = (hi.x + HULL_BOW + 1.0, hi.y + HULL_GW + HULL_SIDE + 2.0);
    c.x + r > x0 && c.x - r < x1 && c.y + r > y0 && c.y - r < y1
}

/// 떠내려가는 배의 몸(0366): 기둥(열)마다 뱃전 윗면·안벽·안·남쪽 윗면·바깥 뱃몸의 높이를 재고,
/// 테두리를 먼저(곁 기둥과 이어지게) 깐 뒤 칠한다. `t`는 그 열의 너비(몸통 1, 뱃머리·고물에서 0으로).
fn draw_hull(lo: Vec2, hi: Vec2, shift: f32, time: f32) {
    const GW: f32 = HULL_GW;
    const WALL: f32 = HULL_WALL;
    const SIDE: f32 = HULL_SIDE;
    const BOW: f32 = HULL_BOW;
    const STERN: f32 = HULL_STERN;
    let n_top = lo.y - WALL - GW;
    let tip = ((n_top + hi.y) * 0.5).round();
    let (x0, x1) = ((lo.x - STERN) as i32, (hi.x + BOW) as i32);
    // 열마다: (윗선, 북 윗면 끝, 안벽 끝 = 안 시작, 남 윗면 시작, 물선, 덮인 곳인가)
    let cols: Vec<(f32, f32, f32, f32, f32, bool)> = (x0..x1)
        .map(|xi| {
            let x = xi as f32;
            let (t, lift, covered) = if x < lo.x {
                let u = (lo.x - x) / STERN;
                ((1.0 - u * u).max(0.0).sqrt(), u * 2.0, true)
            } else if x >= hi.x {
                let u = (x - hi.x + 1.0) / BOW;
                (1.0 - u.powf(1.6), u * 4.0, true)
            } else {
                (1.0, 0.0, false)
            };
            let nt = (tip - (tip - n_top) * t).round();
            let sg = (tip + (hi.y - tip) * t).round();
            let gw = GW.min(((sg - nt) * 0.5).floor()).max(0.0);
            let ng = nt + gw;
            let nw = (ng + WALL * t).round().min(sg);
            let hb = (sg + gw + SIDE - lift).round();
            (nt, ng, nw, sg, hb, covered)
        })
        .collect();
    // 테두리: 곁 열의 윗선·물선까지 덮어 비탈에서도 끊기지 않게.
    for (i, c) in cols.iter().enumerate() {
        let x = (x0 + i as i32) as f32;
        let prev = if i > 0 { cols[i - 1] } else { *c };
        let next = cols.get(i + 1).copied().unwrap_or(*c);
        let top = c.0.min(prev.0).min(next.0) - 1.0;
        let bot = c.4.max(prev.4).max(next.4);
        draw_rectangle(x - 1.0, top, 3.0, bot - top + 1.0, HULL_EDGE);
    }
    for (i, &(nt, ng, nw, sg, hb, covered)) in cols.iter().enumerate() {
        let x = (x0 + i as i32) as f32;
        let edge = i == 0 || i + 1 == cols.len();
        if edge || sg - nt < 2.0 {
            continue;
        }
        // 북쪽 뱃전 윗면: 첫 줄은 햇빛.
        draw_rectangle(x, nt, 1.0, ng - nt, GUNWALE);
        draw_rectangle(x, nt, 1.0, 1.0, GUNWALE_LIT);
        // 북쪽 안벽: 뱃전 턱 밑 그늘 한 줄 + 가운데 판자 이음.
        if nw > ng {
            draw_rectangle(x, ng, 1.0, nw - ng, HULL_INNER);
            draw_rectangle(x, ng, 1.0, 1.0, HULL_EDGE);
            if nw - ng > 4.0 {
                draw_rectangle(x, ng + 3.0, 1.0, 1.0, DECK_SEAM);
            }
        }
        // 안: 몸통은 판자가 따로 덮고, 뱃머리·고물은 덮인 갑판(배를 따라 결 하나).
        if covered && sg > nw {
            draw_rectangle(x, nw, 1.0, sg - nw, DECK_LIT);
            let mid = ((nw + sg) * 0.5).floor();
            draw_rectangle(x, mid, 1.0, 1.0, DECK_SEAM);
        }
        // 남쪽 뱃전 윗면.
        let sb = sg + (ng - nt);
        draw_rectangle(x, sg, 1.0, sb - sg, GUNWALE);
        draw_rectangle(x, sg, 1.0, 1.0, GUNWALE_LIT);
        // 바깥 뱃몸: 판자 이음 한 줄, 물에 닿는 두 줄은 젖어 짙다.
        if hb > sb {
            draw_rectangle(x, sb, 1.0, hb - sb, HULL);
            draw_rectangle(x, sb, 1.0, 1.0, HULL_EDGE);
            if hb - sb > 5.0 {
                draw_rectangle(x, sb + 4.0, 1.0, 1.0, DECK_SEAM);
            }
            draw_rectangle(x, (hb - 2.0).max(sb + 1.0), 1.0, 2.0, HULL_WET);
        }
        // 물선의 거품: 물이 서쪽으로 흘러가는 만큼 밀린다.
        if (x + shift).rem_euclid(9.0) < 4.0 {
            // 물이 뱃몸을 친다: 거품이 한 줄 아래위로 들썩인다(0380).
            let slap = if (time * 3.0 + x * 0.15).sin() > 0.4 {
                -1.0
            } else {
                0.0
            };
            draw_rectangle(x, hb + 1.0 + slap, 1.0, 1.0, FOAM);
        }
    }
    // 몸통과 덮인 갑판 사이 턱(뱃머리·고물 쪽 가로대).
    for bx in [lo.x - 1.0, hi.x] {
        draw_rectangle(bx, lo.y, 1.0, hi.y - lo.y, DECK_SEAM);
    }
    // 뱃머리 물보라와 고물 뒤 물결: 이음매 없이 짧은 줄만.
    let stem = x1 as f32 - 2.0;
    let splash = ((time * 6.0) as i32 % 2) as f32;
    let bow_y = cols.last().map_or(tip, |c| c.4) + 1.0;
    draw_rectangle(stem - 3.0, bow_y - 1.0 - splash, 3.0, 1.0, FOAM);
    draw_rectangle(stem - 7.0, bow_y + 1.0, 4.0, 1.0, FOAM);
    let stern_y = cols.first().map_or(tip, |c| c.4);
    for k in 0..3 {
        let run = (shift * 0.6 + k as f32 * 7.0).rem_euclid(21.0);
        let len = (4.0 - run / 6.0).round().max(1.0);
        let y = stern_y - 4.0 + k as f32 * 4.0;
        draw_rectangle(x0 as f32 - 3.0 - run - len, y, len, 1.0, FOAM);
    }
}

/// 통나무 하나(0365): 가로로 누운 둥근 몸 + 양 끝 나이테, 굴러가는 껍질 결은 `spin`(px)만큼 돈다. `c`는 몸 가운데.
/// 오르는 바구니의 곁가지(T4, 0411 — 그림이 오기 전의 코드 그림): 가로로 누운 잔가지 + 잎 셋. 예고 중(`waiting`)이면 바구니
/// 위 가장자리에서 떨며 매달려 있다. 밑에 짙은 그림자 띠(껍질 바닥에 묻히지 않게 — 떠내려가는 배의 통나무와 같은 까닭).
pub(super) fn draw_twig(c: Vec2, time: f32, waiting: bool) {
    let shake = if waiting {
        ((time * 30.0).sin() * 1.0).round()
    } else {
        0.0
    };
    let c = (c + vec2(shake, 0.0)).round();
    let hw = t::TWIG_HALF_W;
    draw_rectangle(c.x - hw, c.y + 2.0, hw * 2.0, 3.0, LOG_BARK_DARK);
    draw_rectangle(c.x - hw, c.y - 1.0, hw * 2.0, 3.0, TWIG_BARK);
    draw_rectangle(c.x - hw, c.y - 1.0, hw * 2.0, 1.0, TWIG_HI);
    draw_rectangle(c.x - 3.0, c.y - 4.0, 1.0, 3.0, TWIG_BARK);
    for (dx, dy, k) in [(-hw + 1.0, -4.0, 0), (-4.0, -6.0, 1), (hw - 4.0, -3.0, 2)] {
        let col = if k == 1 { TWIG_LEAF_HI } else { TWIG_LEAF };
        draw_rectangle(c.x + dx, c.y + dy, 4.0, 3.0, col);
    }
}

const TWIG_BARK: Color = Color::new(0.46, 0.32, 0.20, 1.0);
const TWIG_HI: Color = Color::new(0.64, 0.48, 0.30, 1.0);
const TWIG_LEAF: Color = Color::new(0.40, 0.60, 0.28, 1.0);
const TWIG_LEAF_HI: Color = Color::new(0.58, 0.74, 0.34, 1.0);

pub(super) fn draw_log(c: Vec2, spin: f32) {
    let c = c.round();
    let (hl, ht) = (t::LOG_HALF_LEN, t::LOG_HALF_THICK);
    // 그림(물가의 것 `WATER_LOG` — 둑 밑 더미와 같은 통나무): 갑판 널과 같은 갈색이라 밑에 짙은 그림자 띠를 깔아 떼어 낸다
    // (스크린숏 — 그림자 없이는 널에 묻혔다). 굴러가는 것은 1px 들썩임으로.
    if crate::art::has_water_art() {
        draw_rectangle(
            c.x - hl - 2.0,
            c.y + 2.0,
            hl * 2.0 + 4.0,
            ht + 2.0,
            LOG_BARK_DARK,
        );
        let bob = if spin.rem_euclid(4.0) < 2.0 {
            0.0
        } else {
            -1.0
        };
        crate::art::draw_water_art(
            crate::art::WATER_LOG,
            c + vec2(0.0, 7.0 + bob),
            false,
            WHITE,
        );
        return;
    }
    draw_rectangle(
        c.x - hl,
        c.y - ht - 1.0,
        hl * 2.0,
        ht * 2.0 + 2.0,
        LOG_BARK_DARK,
    );
    draw_rectangle(c.x - hl, c.y - ht, hl * 2.0, ht * 2.0, LOG_BARK);
    // 껍질 결: 굴러가는 쪽으로 돈다(세로 줄이 아래로 넘어간다).
    let ph = spin.rem_euclid(4.0);
    for k in 0..3 {
        let y = c.y - ht + ((k as f32 * 4.0 + ph) % (ht * 2.0)).floor();
        draw_rectangle(c.x - hl + 3.0, y, hl * 2.0 - 6.0, 1.0, LOG_BARK_DARK);
    }
    draw_rectangle(c.x - hl + 2.0, c.y - ht, hl * 2.0 - 4.0, 1.0, LOG_END);
    // 양 끝(나이테): 밝은 단면 + 가운데 고리.
    for x in [c.x - hl - 2.0, c.x + hl - 2.0] {
        draw_rectangle(x, c.y - ht, 4.0, ht * 2.0, LOG_BARK_DARK);
        draw_rectangle(x + 1.0, c.y - ht + 1.0, 2.0, ht * 2.0 - 2.0, LOG_END);
        draw_rectangle(x + 1.0, c.y - 1.0, 2.0, 2.0, LOG_RING);
    }
}

/// 물가 숲 수달 마을의 집(`wild::HOUSE_MARK` = 문 칸, 그 위 3×2 벽 칸이 집, M5): 물가의 것 그림(`water.png`). 그림이 없으면
/// 코드 그림: 짚 지붕을 얹은 나무 오두막 + 둥근 문 + 작은 창. 불투명 색만(KB — 보통 섞기의 반투명은 바닥 위에서 얼룩이 된다).
pub(super) fn draw_otter_houses(w: &World) {
    // 수관 마을(가지 층)의 집은 하늘다람쥐네 나무 구멍 집(`canopy.png`) — 같은 자리(문 칸 + 위 두 칸).
    let tree = crate::wild::layer_of(w.adv.region).is_some();
    for door in w.errand_marks(crate::wild::HOUSE_MARK) {
        if tree
            && crate::art::draw_canopy_art(crate::art::CANOPY_HOUSE, door + vec2(0.0, 7.0), false)
        {
            continue;
        }
        draw_otter_house(door);
    }
    // 배 댈 곳의 말뚝(T5, 0367): 물가 쪽 가장자리에 하나 — 배를 몰다 내릴 곳을 멀리서 알아본다.
    for d in &w.docks {
        let side = (d.land - d.at).normalize_or_zero();
        draw_mooring_post(
            d.at + side * 21.0 + vec2(side.y, -side.x).abs() * 5.0,
            w.time,
        );
    }
    // 개울 아래를 막은 통나무 더미(`jam` 전): 물벽이 쓸어 가면 없다.
    if !w.has_fact(crate::ventures::Fact::Washed) {
        if let Some(r) = w.adv.region {
            let cells = crate::wild::cells_of(crate::wild::REGIONS[r].rows, crate::wild::LOG_MARK);
            draw_log_jam(&cells);
        }
    }
    // 나룻배(0365): 나루의 밤에 밧줄이 풀리면(첫 토막을 넘김) 선착에서 떠나고, 섬에 닿은 뒤엔 섬의 서쪽 기슭(`3`)에 얹혀 있다.
    // 날이 새면(나루의 밤 끝) 다시 선착에.
    let l = &w.adv.lore;
    let night = l.stage("ferry") == crate::ventures::Stage::Doing;
    // 구멍을 다 막아 날이 샌 뒤(0366)에도 이 월드에서는 섬에 있다 — 장면 끝에 미루가 장대로 나루에 민다(`World::boat_isle`).
    let gone = w.adv.region == Some(crate::wild::FERRY) && night && l.ferry_part() >= 1;
    if w.boat_isle || (gone && l.ferry_part() >= 2) {
        if let Some(at) = w.isle_boat_at() {
            draw_dry_boat(at);
        }
    } else if !gone && w.pilot.is_none() {
        // 나루의 밤이 끝난 뒤엔 못을 다니는 배(`draw_pilot_boat`)가 대신한다.
        let rows = w.adv.region.map(|r| crate::wild::REGIONS[r].rows);
        for at in w.errand_marks(crate::wild::BOAT_MARK) {
            // 선착 끝의 배는 물 쪽으로 내어 놓는다(고물이 풀밭을 덮지 않게).
            draw_dry_boat(rows.map_or(at, |rows| crate::wild::moored_boat_at(rows, at)));
        }
    }
}

const SEEP_MUD: Color = Color::new(0.24, 0.17, 0.13, 1.0);
const SEEP_WET: Color = Color::new(0.33, 0.25, 0.19, 1.0);
const SEEP_POOL: Color = Color::new(0.16, 0.30, 0.40, 1.0);
const SEEP_POOL_LIT: Color = Color::new(0.45, 0.70, 0.82, 1.0);
const SEEP_FOAM: Color = Color::new(0.86, 0.95, 0.98, 1.0);
const SEEP_DIRT: Color = Color::new(0.52, 0.37, 0.24, 1.0);
const SEEP_DIRT_LIT: Color = Color::new(0.66, 0.50, 0.33, 1.0);

/// 섬의 솟는 구멍(0366, 임시 코드 그림 — 불투명 점만, KB "반투명 섞기는 바탕을 탁하게"): 젖은 흙 테 안에 물이 끓는
/// 구멍. 흙을 메울수록 둔덕이 물을 덮고, 다 막히면 둔덕만. 물기둥이 서는 동안은 위로 솟는 물줄기.
/// 열리는 때(`lore::seeps_open`)나 이 월드에서 다 막은 뒤에만 보인다 — 그 전엔 그냥 섬.
pub(super) fn draw_seeps(w: &World) {
    let Some(sp) = w.seeps.as_ref() else { return };
    if !(crate::lore::seeps_open(w.adv.region, &w.adv.lore) || sp.done()) {
        return;
    }
    for (i, h) in sp.holes.iter().enumerate() {
        let k = h.fill as f32 / t::SEEP_FILL as f32;
        draw_seep_hole(h.at, k, h.gushed, w.time + i as f32 * 0.23);
    }
}

/// 구멍 하나(안내 그림도 같이): `fill` 메운 몫(0..1, 1 = 막힘), `gushed` 물기둥이 서고 지난 초, `time` 거품 시계.
pub(super) fn draw_seep_hole(at: Vec2, fill: f32, gushed: f32, time: f32) {
    let c = at.round();
    let k = fill.clamp(0.0, 1.0);
    if k >= 1.0 {
        draw_ellipse(c.x, c.y + 1.0, 8.0, 5.0, 0.0, SEEP_MUD);
        draw_ellipse(c.x, c.y, 7.0, 4.0, 0.0, SEEP_DIRT);
        draw_rectangle(c.x - 3.0, c.y - 3.0, 5.0, 1.0, SEEP_DIRT_LIT);
        return;
    }
    draw_ellipse(c.x, c.y + 1.0, 10.0, 6.0, 0.0, SEEP_WET);
    draw_ellipse(c.x, c.y, 8.0, 5.0, 0.0, SEEP_MUD);
    // 메운 만큼 물이 줄어든다.
    let r = 6.0 * (1.0 - k * 0.6);
    draw_ellipse(c.x, c.y, r, r * 0.6, 0.0, SEEP_POOL);
    // 끓는 물: 거품 둘이 번갈아 오른다.
    let ph = (time * 3.0).fract();
    let bx = c.x + if ph < 0.5 { -2.0 } else { 2.0 };
    draw_rectangle(
        bx.round(),
        (c.y - 1.0 - ph * 2.0).round(),
        1.0,
        1.0,
        SEEP_POOL_LIT,
    );
    draw_rectangle(c.x - 3.0, c.y - 2.0, 2.0, 1.0, SEEP_POOL_LIT);
    if k > 0.0 {
        // 흙 둔덕: 구멍의 아래쪽부터 덮는다.
        let dw = 4.0 + 5.0 * k;
        draw_ellipse(c.x, c.y + 2.0, dw, 2.0 + 2.0 * k, 0.0, SEEP_DIRT);
        draw_rectangle(
            (c.x - dw * 0.5).round(),
            c.y + 1.0,
            (dw * 0.6).round(),
            1.0,
            SEEP_DIRT_LIT,
        );
    }
    if gushed < t::SEEP_GUSH_SHOW {
        // 물기둥: 단숨에 솟았다가 가라앉는다.
        let p = gushed / t::SEEP_GUSH_SHOW;
        let tall = (26.0 * (1.0 - p * p)).round();
        draw_rectangle(c.x - 3.0, c.y - tall, 6.0, tall, SEEP_POOL_LIT);
        draw_rectangle(c.x - 1.0, c.y - tall, 2.0, tall, SEEP_FOAM);
        draw_ellipse(c.x, c.y - tall, 5.0, 3.0, 0.0, SEEP_FOAM);
    }
}
const HUT_EDGE: Color = Color::new(0.17, 0.11, 0.16, 1.0);
const HUT_WOOD: Color = Color::new(0.55, 0.38, 0.24, 1.0);
const HUT_WOOD_DARK: Color = Color::new(0.43, 0.29, 0.18, 1.0);
const HUT_THATCH: Color = Color::new(0.78, 0.63, 0.36, 1.0);
const HUT_THATCH_LIT: Color = Color::new(0.88, 0.75, 0.47, 1.0);
const HUT_THATCH_DARK: Color = Color::new(0.60, 0.46, 0.25, 1.0);
const HUT_DOOR: Color = Color::new(0.12, 0.08, 0.08, 1.0);
const HUT_WINDOW: Color = Color::new(0.96, 0.82, 0.48, 1.0);

/// 문 칸 가운데 `door`에서: 집 몸은 문 칸 위 두 칸(32px)에 3칸 너비, 지붕은 그 위로 5px 솟는다.
fn draw_otter_house(door: Vec2) {
    // 그림(`water.png`): 문 칸 아랫변에 발 — 집 몸이 문 칸과 그 위 두 칸을 덮는다.
    if water_art(crate::art::WATER_HOUSE, door + vec2(0.0, 7.0)) {
        return;
    }
    let cx = door.x.round();
    let bottom = (door.y - 8.0).round(); // 문 칸 윗변 = 벽 칸 아랫변
    let (l, r) = (cx - 22.0, cx + 22.0);
    // 몸: 세로 판자(두 빛 번갈아) + 외곽선.
    let body_top = bottom - 18.0;
    draw_rectangle(
        l - 1.0,
        body_top - 1.0,
        r - l + 2.0,
        bottom - body_top + 1.0,
        HUT_EDGE,
    );
    let mut x = l;
    let mut i = 0;
    while x < r {
        let c = if i % 2 == 0 { HUT_WOOD } else { HUT_WOOD_DARK };
        draw_rectangle(x, body_top, 4.0_f32.min(r - x), bottom - body_top, c);
        x += 4.0;
        i += 1;
    }
    // 지붕: 아래로 넓어지는 짚 더미(가장자리가 몸 밖으로 3px 나온다).
    let roof_top = body_top - 17.0;
    for k in 0..19 {
        let y = roof_top + k as f32;
        let half = 8.0 + k as f32 * 1.0 + if k > 14 { 2.0 } else { 0.0 };
        let half = half.min(25.0);
        draw_rectangle(cx - half - 1.0, y, half * 2.0 + 2.0, 1.0, HUT_EDGE);
        let c = if k % 4 == 1 {
            HUT_THATCH_DARK
        } else if k < 4 {
            HUT_THATCH_LIT
        } else {
            HUT_THATCH
        };
        draw_rectangle(cx - half, y, half * 2.0, 1.0, c);
        // 빛은 위 왼쪽에서: 왼쪽 끝 두 점을 밝게.
        draw_rectangle(cx - half, y, 2.0, 1.0, HUT_THATCH_LIT);
    }
    draw_rectangle(cx - 25.0, roof_top + 19.0, 50.0, 1.0, HUT_EDGE);
    // 둥근 문(몸 아래 가운데) — 문 칸 바로 위.
    draw_rectangle(cx - 5.0, bottom - 12.0, 10.0, 12.0, HUT_EDGE);
    draw_rectangle(cx - 4.0, bottom - 11.0, 8.0, 11.0, HUT_DOOR);
    draw_rectangle(cx - 3.0, bottom - 13.0, 6.0, 1.0, HUT_EDGE);
    // 작은 창(왼쪽, 따뜻한 불빛).
    draw_rectangle(l + 5.0, body_top + 4.0, 7.0, 6.0, HUT_EDGE);
    draw_rectangle(l + 6.0, body_top + 5.0, 5.0, 4.0, HUT_WINDOW);
    draw_rectangle(l + 8.0, body_top + 5.0, 1.0, 4.0, HUT_EDGE);
}

/// 물가 숲의 것 그림(`water.png`, M5): 발밑 `feet`에 그림 + 젖은 흙 그림자 한 줄. 그림이 없으면 false(코드 그림으로).
fn water_art(frame: u32, feet: Vec2) -> bool {
    // 발밑 그림자 줄은 그리지 않는다(0379): 그림 칸 너비 그대로라 몸(벽) 밖으로 삐져나와 검은 가로 선으로 읽혔다 —
    // 그림의 외곽선이 이미 땅에 닿아 있다.
    crate::art::draw_water_art(frame, feet, false, WHITE)
}

/// 마른 개울 가에 얹힌 나룻배(`wild::BOAT_MARK`, 대역): 물이 없어 자갈에 비스듬히 박혔다 + 걸쳐 둔 장대.
fn draw_dry_boat(at: Vec2) {
    if crate::art::draw_boat_art(crate::art::BOAT_HULL, at + vec2(0.0, 7.0), false) {
        return;
    }
    let c = at.round() + vec2(0.0, 2.0);
    // 선체: 위가 넓은 배 단면(아래로 좁아진다).
    for (k, half) in [
        (0.0, 13.0),
        (1.0, 13.0),
        (2.0, 12.0),
        (3.0, 11.0),
        (4.0, 9.0),
        (5.0, 7.0),
    ] {
        draw_rectangle(c.x - half - 1.0, c.y + k, half * 2.0 + 2.0, 1.0, HUT_EDGE);
        let col = if k == 0.0 {
            BOARD_LIT
        } else if k < 3.0 {
            BOARD_WOOD
        } else {
            HUT_WOOD_DARK
        };
        draw_rectangle(c.x - half, c.y + k, half * 2.0, 1.0, col);
    }
    draw_rectangle(c.x - 12.0, c.y + 6.0, 24.0, 1.0, HUT_EDGE);
    // 안쪽: 가로 걸침 판 둘.
    for dx in [-6.0, 5.0] {
        draw_rectangle(c.x + dx, c.y - 1.0, 2.0, 3.0, HUT_EDGE);
    }
    // 장대: 배에 비스듬히 기대 왼쪽 위로(굵게 2px).
    for i in 0..14 {
        let (x, y) = (c.x - 4.0 - i as f32, c.y - 1.0 - i as f32 * 0.7);
        draw_rectangle(x.round(), y.round(), 2.0, 2.0, BOARD_EDGE);
        draw_rectangle(x.round(), y.round(), 1.0, 1.0, BOARD_LIT);
    }
}

/// 배 댈 곳의 말뚝(T5, 0367): 물에 박힌 나무 기둥 + 감긴 밧줄 + 밑동의 물결 고리. 불투명 색만.
fn draw_mooring_post(at: Vec2, time: f32) {
    let b = at.round();
    let ring = ((time * 1.5).sin() * 0.5 + 0.5) * 1.0;
    draw_rectangle(b.x - 3.0 - ring, b.y + 1.0, 8.0 + ring * 2.0, 1.0, FOAM);
    draw_rectangle(b.x - 2.0, b.y - 12.0, 5.0, 14.0, HUT_EDGE);
    draw_rectangle(b.x - 1.0, b.y - 11.0, 3.0, 12.0, BOARD_WOOD);
    draw_rectangle(b.x - 1.0, b.y - 11.0, 1.0, 12.0, BOARD_LIT);
    draw_rectangle(b.x - 1.0, b.y - 11.0, 3.0, 1.0, BOARD_LIT);
    // 밧줄 두 바퀴.
    draw_rectangle(b.x - 2.0, b.y - 7.0, 5.0, 1.0, ROPE);
    draw_rectangle(b.x - 2.0, b.y - 5.0, 5.0, 1.0, ROPE);
}

thread_local! {
    /// 수위 물 묶음 그림(0370): (묶음 칸의 열쇠, 그림, 왼쪽 위 월드 좌표). 들판을 오가도 몇 장뿐이라 모아 둔다.
    static BASINS: std::cell::RefCell<Vec<(u64, Texture2D, Vec2)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 수위(0370): 묶음마다 깊은 물 한 장을 물 양(`Basin::level`)만큼 겹쳐 그린다 — 빠진 묶음은 굽기의 자갈이 보인다.
/// 물결이 이는 동안(예고)은 테두리가 깜박인다: 물이 차오를 묶음은 옅게 비치고, 빠질 묶음은 숨 쉬듯 옅어졌다 돌아온다.
pub(super) fn draw_basins(w: &World) {
    // 다루네 마당의 차오르는 물(0373)도 같은 틀(물목 없는 묶음 하나).
    // 물문 뒤 빠지는 서쪽 못가(0374)도.
    let lodge = w.lodge.as_ref();
    for s in w
        .sluices
        .iter()
        .chain(lodge.map(|l| &l.flood))
        .chain(lodge.and_then(|l| l.ebb.as_ref()))
    {
        draw_basin_set(s, true);
    }
    if let Some(c) = &w.creek {
        draw_basin_set(c, false);
        draw_creek_flow(c, w.time);
    }
}

/// 다시 흐르는 개울(0374 — 풀린 뒤): 물 위로 물살 빛 한 점이 칸마다 아래로(개울은 둑에서 나루로, 지도 아래쪽으로 흐른다)
/// 흘러간다. 칸 둘에 하나, 자리·빠르기는 칸마다 다르게. 불투명 색만(KB — 반투명 섞기는 얼룩이 된다).
fn draw_creek_flow(c: &crate::wild::Sluices, t: f32) {
    for b in &c.basins {
        for q in &b.cells {
            let (cx, cy) = ((q.x / 16.0) as i32, (q.y / 16.0) as i32);
            let h = (cx.wrapping_mul(73_856_093) ^ cy.wrapping_mul(19_349_663)).unsigned_abs();
            if h % 2 == 1 {
                continue;
            }
            let speed = 10.0 + (h % 7) as f32;
            let phase = (h % 13) as f32;
            let y = (t * speed + phase) % 12.0;
            let x = (q.x - 8.0 + 3.0 + (h / 7 % 10) as f32).round();
            let top = (q.y - 8.0 + 2.0 + y).round();
            draw_rectangle(x, top, 1.0, 2.0, SPILL_LIT);
            if h % 3 == 0 {
                draw_rectangle(x + 1.0, top + 1.0, 2.0, 1.0, SPILL);
            }
        }
    }
}

fn draw_basin_set(s: &crate::wild::Sluices, deep: bool) {
    for b in &s.basins {
        let mut a = b.level();
        if let Some((t, up)) = b.turn.filter(|_| b.rippling()) {
            let blink = (t * 18.0).sin() * 0.5 + 0.5;
            a = if up { 0.18 * blink } else { 1.0 - 0.18 * blink };
        }
        if a <= 0.01 {
            continue;
        }
        let key = crate::terrain::water_key(b.cells.iter().copied()) ^ u64::from(deep);
        BASINS.with(|c| {
            let mut c = c.borrow_mut();
            if !c.iter().any(|(k, ..)| *k == key) {
                let (img, at) = crate::terrain::basin_image(&b.cells, deep);
                let tex = Texture2D::from_image(&img);
                tex.set_filter(FilterMode::Nearest);
                c.push((key, tex, at));
                if c.len() > 12 {
                    c.remove(0);
                }
            }
            if let Some((_, tex, at)) = c.iter().find(|(k, ..)| *k == key) {
                draw_texture(tex, at.x, at.y, Color::new(1.0, 1.0, 1.0, a));
            }
        });
    }
}

/// 쌍으로 놓는 물목 표지: 맡은 물과 물목 곁에 같은 번호. 네 번째 도랑도 첫째와 겹치지 않는다.
pub(super) fn stakes(s: &crate::wild::Sluices) -> Vec<(Vec2, u8)> {
    let mut v = Vec::new();
    for (i, b) in s.basins.iter().enumerate() {
        if let Some(c) = b.cells.first() {
            v.push((*c + vec2(-3.0, 6.0), i as u8));
        }
    }
    for l in &s.latches {
        v.push((l.at + vec2(13.0, 5.0), l.basin as u8));
    }
    v
}

/// 물목 하나(0370): 묶음이 차 있으면 내린 빗장(`WATER_LATCH`), 빠졌으면 올린 빗장. 바뀌는 동안 흔들린다.
pub(super) fn draw_latch(w: &World, i: usize) {
    let Some(s) = &w.sluices else {
        return;
    };
    let l = s.latches[i];
    let b = &s.basins[l.basin];
    let shut = match b.turn {
        Some((_, up)) => up,
        None => b.full,
    };
    let shake = b
        .turn
        .filter(|(t, _)| *t < crate::tuning::SLUICE_WARN)
        .map_or(0.0, |(t, _)| ((t * 40.0).sin() * 1.0).round());
    let feet = l.at + vec2(shake, 5.0);
    let frame = if shut {
        crate::art::WATER_LATCH
    } else {
        crate::art::WATER_LATCH_OPEN
    };
    if !water_art(frame, feet) {
        // 그림이 없으면 코드 그림: 기둥 둘 + 빗장.
        let c = Color::from_rgba(110, 78, 48, 255);
        draw_rectangle(feet.x - 9.0, feet.y - 14.0, 3.0, 14.0, c);
        draw_rectangle(feet.x + 6.0, feet.y - 14.0, 3.0, 14.0, c);
        let y = if shut { feet.y - 6.0 } else { feet.y - 14.0 };
        draw_rectangle(
            feet.x - 9.0,
            y,
            18.0,
            3.0,
            Color::from_rgba(150, 110, 66, 255),
        );
    }
    if let Some((_, rising)) = b.turn {
        draw_sluice_arrow(feet.round() - vec2(0.0, 20.0), rising);
    }
}

/// 물목 위의 화살표: 오르면 위, 빠지면 아래. 촉 끝에서부터 한 줄씩의 너비 — 아래쪽은 같은 모양을 그대로 뒤집는다
/// (화살대를 한자리에 두고 촉만 뒤집으면 대가 촉 끝을 덮어 깔때기로 보였다).
pub(super) fn draw_sluice_arrow(anchor: Vec2, rising: bool) {
    const ROWS: [f32; 7] = [1.0, 3.0, 5.0, 7.0, 3.0, 3.0, 3.0];
    draw_rectangle(anchor.x - 4.0, anchor.y - 4.0, 9.0, 9.0, LOG_BARK_DARK);
    for (i, w) in ROWS.into_iter().enumerate() {
        let dy = if rising {
            i as f32 - 3.0
        } else {
            3.0 - i as f32
        };
        draw_rectangle(anchor.x - (w - 1.0) / 2.0, anchor.y + dy, w, 1.0, SPILL_LIT);
    }
}

/// 한눈에 짝을 찾도록 말뚝 꼭대기에 색과 독립적인 새김을 얹는다(막대 한·두·세 줄, 마름모).
pub(super) fn draw_stake(at: Vec2, k: u8) {
    let at = at.round();
    if !crate::art::WATER_STAKE
        .get(k as usize)
        .is_some_and(|&frame| crate::art::draw_water_art(frame, at, false, WHITE))
    {
        draw_rectangle(at.x - 1.0, at.y - 16.0, 3.0, 16.0, LOG_BARK_DARK);
    }
    let (x, y) = (at.x, at.y - 16.0);
    draw_rectangle(
        x - 4.0,
        y - 4.0,
        9.0,
        9.0,
        Color::from_rgba(42, 34, 35, 255),
    );
    let mark = Color::from_rgba(255, 238, 187, 255);
    if k >= 3 {
        draw_triangle(vec2(x, y - 3.0), vec2(x + 3.0, y), vec2(x, y + 3.0), mark);
        draw_triangle(vec2(x, y - 3.0), vec2(x, y + 3.0), vec2(x - 3.0, y), mark);
    } else {
        for i in 0..=k {
            let ix = x + f32::from(i) * 2.0 - f32::from(k);
            draw_rectangle(ix, y - 2.0, 1.0, 5.0, mark);
        }
    }
}

#[cfg(test)]
mod sluice_marker_tests {
    #[test]
    fn garden_has_four_distinct_matching_marker_pairs() {
        let s = crate::wild::Sluices::parse(crate::wild::REGIONS[crate::wild::DITCH].rows).unwrap();
        let markers = super::stakes(&s);
        assert_eq!(s.basins.len(), 4);
        for k in 0..4u8 {
            assert_eq!(markers.iter().filter(|(_, no)| *no == k).count(), 2);
        }
    }
}

/// 다루네 마당(0373)의 바닥 것: 통나무 집·통나무 더미·물 위의 다리·쓰러진 나무. 물(`draw_basins`) 위, 배우 밑.
/// 그림이 따로 없어 물가의 통나무 빛깔로 코드 그림 — 불투명 색만(KB: 반투명은 바닥 위에서 얼룩이 된다).
pub(super) fn draw_lodge_ground(w: &World) {
    let Some(l) = w.lodge.as_ref() else {
        return;
    };
    for (c, ew) in &l.bridges {
        draw_bridge(w, *c, *ew);
    }
    draw_piles(w, &l.piles);
    for tr in &l.trunks {
        draw_trunk(tr);
    }
    draw_lodge_house(l.house(), w.time, w.lodge_kits().is_some());
    if let Some(g) = l.gate.filter(|_| l.gate_open) {
        draw_water_gate(g, w.time);
    }
}

const SPILL: Color = Color::new(0.30, 0.56, 0.70, 1.0);
const SPILL_LIT: Color = Color::new(0.72, 0.88, 0.94, 1.0);
const SPILL_DEEP: Color = Color::new(0.17, 0.36, 0.48, 1.0);

/// 물문(W-7, 0374): 둑 옆면에 난 문 — 판자가 들려 있고(`WATER_GATE_OPEN`), 어두운 문 안에서 물이 개울 바닥으로 쏟아진다
/// (불투명 물빛 띠 + 아래로 흐르는 밝은 물결 줄, 바닥에서 튀는 물방울 둘). 그림이 없으면 코드 문틀.
fn draw_water_gate(feet: Vec2, t: f32) {
    let f = feet.round();
    if !water_art(crate::art::WATER_GATE_OPEN, f) {
        draw_rectangle(f.x - 14.0, f.y - 24.0, 28.0, 24.0, LOG_BARK_DARK);
        draw_rectangle(f.x - 12.0, f.y - 22.0, 24.0, 22.0, LOG_BARK);
        draw_rectangle(
            f.x - 7.0,
            f.y - 12.0,
            14.0,
            12.0,
            Color::new(0.12, 0.08, 0.10, 1.0),
        );
    }
    // 문 안(어두운 자리, 그림의 아래 가운데 14×12)에서 쏟아지는 물: 문턱부터 개울 바닥 한 칸 아래까지.
    let (x0, top, bot) = (f.x - 6.0, f.y - 9.0, f.y + 14.0);
    draw_rectangle(x0, top, 12.0, bot - top, SPILL);
    draw_rectangle(x0, top, 1.0, bot - top, SPILL_DEEP);
    draw_rectangle(x0 + 11.0, top, 1.0, bot - top, SPILL_DEEP);
    for k in 0..4 {
        let y = top + ((t * 30.0 + k as f32 * 6.0) % (bot - top)).floor();
        let x = x0 + 2.0 + ((k * 3) % 8) as f32;
        draw_rectangle(x, y, 1.0, 3.0, SPILL_LIT);
    }
    // 떨어지는 자리의 물보라: 양옆으로 번갈아 튀는 점 둘.
    let hop = ((t * 6.0).sin() * 1.5).round();
    draw_rectangle(x0 - 2.0, bot - 2.0 - hop, 2.0, 2.0, SPILL_LIT);
    draw_rectangle(x0 + 12.0, bot - 2.0 + hop, 2.0, 2.0, SPILL_LIT);
}

const PILLAR_STONE: Color = Color::new(0.55, 0.56, 0.52, 1.0);
const PILLAR_LIT: Color = Color::new(0.70, 0.71, 0.65, 1.0);
const PILLAR_DARK: Color = Color::new(0.38, 0.39, 0.37, 1.0);
const PILLAR_EDGE: Color = Color::new(0.22, 0.23, 0.22, 1.0);
const MUD: Color = Color::new(0.33, 0.25, 0.17, 1.0);
const POST: Color = Color::new(0.36, 0.25, 0.15, 1.0);
const POST_DARK: Color = Color::new(0.22, 0.15, 0.09, 1.0);

/// 못 바닥의 돌기둥(W-8, 0374 — 코드 그림, 불투명 색만): 발밑 진흙 자국 위로 선 네모난 돌기둥(왼쪽에서 빛 — 왼 면 밝고
/// 오른 면 어두운 두 면, 테두리는 가장 어두운 돌빛), 앞면에 표지 돌과 같은 새김(선 셋 → 물방울)과 위로 뻗는 금, 곁에
/// 썩은 나무 말뚝 셋(옛 구조물). 읽은 뒤엔 진흙을 걷어 낸 새김이 또렷하다(읽기 전엔 진흙이 아래를 덮는다).
pub(super) fn draw_pillar(w: &World, at: Vec2) {
    let c = at.round() + vec2(0.0, 5.0);
    let read = w.adv.lore.found(crate::lore::PILLAR);
    // 옛 말뚝 셋(기둥보다 먼저 — 뒤쪽 둘·앞 하나는 기둥 뒤에서 그려도 발 줄이 겹치지 않는다).
    for (dx, dy, h) in [(-13.0, -4.0, 9.0), (11.0, -6.0, 12.0), (14.0, 3.0, 6.0)] {
        let p = c + vec2(dx, dy);
        draw_rectangle(p.x - 1.0, p.y - h, 3.0, h, POST_DARK);
        draw_rectangle(p.x - 1.0, p.y - h, 2.0, h - 1.0, POST);
        draw_rectangle(p.x - 2.0, p.y - 1.0, 5.0, 1.0, MUD);
    }
    // 진흙 자국.
    draw_rectangle(c.x - 8.0, c.y - 1.0, 16.0, 3.0, MUD);
    // 몸: 12×24, 왼쪽 7px 밝은 면 + 오른쪽 5px 어두운 면, 머리는 비스듬히 깨진 모서리.
    let (x, top) = (c.x - 6.0, c.y - 24.0);
    draw_rectangle(x - 1.0, top + 1.0, 14.0, 24.0, PILLAR_EDGE);
    draw_rectangle(x, top + 2.0, 7.0, 22.0, PILLAR_STONE);
    draw_rectangle(x + 7.0, top + 1.0, 5.0, 23.0, PILLAR_DARK);
    draw_rectangle(x, top + 2.0, 2.0, 21.0, PILLAR_LIT);
    draw_rectangle(x + 2.0, top + 2.0, 5.0, 1.0, PILLAR_LIT);
    draw_rectangle(x - 1.0, top, 9.0, 2.0, PILLAR_EDGE);
    draw_rectangle(x + 8.0, top - 1.0, 5.0, 2.0, PILLAR_EDGE);
    // 새김: 선 셋이 가운데 물방울로(표지 돌과 같은 꼴 — 0351), 그 위로 금이 꼭대기까지 오른다.
    let (cx, cy) = (x + 4.0, top + 15.0);
    for (x0, dx) in [(-3.0, 1.0), (0.0, 0.0), (3.0, -1.0)] {
        draw_rectangle(cx + x0, cy - 2.0, 1.0, 1.0, PILLAR_EDGE);
        draw_rectangle(cx + x0 + dx, cy - 1.0, 1.0, 1.0, PILLAR_EDGE);
    }
    draw_rectangle(cx, cy, 1.0, 1.0, PILLAR_EDGE);
    draw_rectangle(cx - 1.0, cy + 1.0, 3.0, 2.0, PILLAR_EDGE);
    for (k, ox) in [0.0, 1.0, 1.0, 0.0, -1.0, -1.0, 0.0, 0.0, 1.0, 1.0, 0.0]
        .iter()
        .enumerate()
    {
        draw_rectangle(cx + ox, cy - 4.0 - k as f32, 1.0, 1.0, PILLAR_EDGE);
    }
    if !read {
        // 진흙이 아래 반을 덮는다(포포가 걷어 낸다).
        draw_rectangle(x, top + 16.0, 12.0, 8.0, MUD);
        draw_rectangle(x + 2.0, top + 14.0, 4.0, 2.0, MUD);
        draw_rectangle(x + 8.0, top + 15.0, 3.0, 1.0, MUD);
    }
}

/// 물 위의 다리 한 칸: 구른 쪽을 가로지르는 짧은 통나무 셋(통나무 길처럼 이어진다).
fn draw_bridge(w: &World, c: Vec2, ew: bool) {
    let c = c.round();
    // 그림(0382)은 남북으로 누운 통나무 셋(마구리가 앞) — 동서로 굴렀을 때 그대로, 남북이면 돌려 눕힌다.
    if crate::art::draw_water2_art(
        crate::art::WATER2_BRIDGE,
        c + vec2(0.0, 7.0),
        false,
        u8::from(!ew),
    ) {
        draw_waterline(w, c + vec2(0.0, 7.0), 6.0, c.x * 0.1);
        return;
    }
    for k in 0..3 {
        let o = -6.0 + k as f32 * 5.0;
        if ew {
            // 동서로 굴렀다 — 남북으로 누운 짧은 통나무가 동서로 늘어선다.
            draw_rectangle(c.x + o - 2.0, c.y - 8.0, 5.0, 16.0, LOG_BARK_DARK);
            draw_rectangle(c.x + o - 1.0, c.y - 7.0, 3.0, 14.0, LOG_BARK);
            draw_rectangle(c.x + o - 1.0, c.y - 8.0, 3.0, 2.0, LOG_END);
        } else {
            draw_rectangle(c.x - 8.0, c.y + o - 2.0, 16.0, 5.0, LOG_BARK_DARK);
            draw_rectangle(c.x - 7.0, c.y + o - 2.0, 14.0, 3.0, LOG_BARK);
            draw_rectangle(c.x - 8.0, c.y + o - 2.0, 2.0, 4.0, LOG_END);
        }
    }
}

/// 통나무 더미 칸들: 나란한 두 칸마다 둑 통나무 벽 그림 하나(`art::WATER2_DAM`, 0382), 짝이 없거나 그림이 없으면 칸마다 코드 그림.
fn draw_piles(w: &World, cells: &[Vec2]) {
    let mut left: Vec<Vec2> = cells.to_vec();
    left.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut i = 0;
    while i < left.len() {
        let c = left[i];
        let pair = left
            .get(i + 1)
            .is_some_and(|n| n.y == c.y && (n.x - c.x - 16.0).abs() < 0.5);
        if pair {
            let mid = (c + vec2(8.0, 0.0)).round();
            if crate::art::draw_water2_art(crate::art::WATER2_DAM, mid + vec2(0.0, 7.0), false, 0) {
                if wet_near(w, mid) {
                    draw_waterline(w, mid + vec2(0.0, 7.0), 14.0, mid.x * 0.1);
                }
                i += 2;
                continue;
            }
        }
        draw_pile(c);
        i += 1;
    }
}

/// 이 자리 곁(한 칸 안)에 물이 있는가: 물 칸이거나 다루네 마당의 물이 반 넘게 찼다.
fn wet_near(w: &World, p: Vec2) -> bool {
    let near = |c: &Vec2| (p.x - c.x).abs() <= 17.0 && (p.y - c.y).abs() <= 17.0;
    w.room.water_cells().any(|c| near(&c))
        || w.lodge.as_ref().is_some_and(|l| {
            l.flood
                .basins
                .iter()
                .any(|b| b.level() > 0.5 && b.cells.iter().any(near))
        })
}

/// 통나무 더미 한 칸: 둘 깔고 하나 얹은 짧은 통나무(마구리가 보인다).
fn draw_pile(c: Vec2) {
    let c = c.round();
    for (dx, dy) in [(-4.0, 3.0), (4.0, 3.0), (0.0, -3.0)] {
        let (x, y) = (c.x + dx, c.y + dy);
        draw_rectangle(x - 4.0, y - 4.0, 8.0, 8.0, LOG_BARK_DARK);
        draw_rectangle(x - 3.0, y - 3.0, 6.0, 6.0, LOG_END);
        draw_rectangle(x - 1.0, y - 1.0, 2.0, 2.0, LOG_RING);
    }
}

/// 쓰러진 나무: 밑동 쪽 마구리 + 껍질 줄기 + 끝의 잎 덩어리. 갓 넘어지면 잎이 들썩인다.
fn draw_trunk(tr: &crate::wild::Trunk) {
    let r = tr.rect();
    let ew = tr.dir.x.abs() > 0.5;
    if draw_trunk_art(tr, ew) {
        return;
    }
    draw_rectangle(
        r.x.round(),
        r.y.round(),
        r.w.round(),
        r.h.round(),
        LOG_BARK_DARK,
    );
    draw_rectangle(
        r.x.round() + 1.0,
        r.y.round() + 1.0,
        r.w.round() - 2.0,
        r.h.round() - 3.0,
        LOG_BARK,
    );
    // 껍질 결(줄기 따라 짙은 줄 둘).
    if ew {
        for y in [r.y + 3.0, r.y + 6.0] {
            draw_rectangle(
                r.x.round() + 3.0,
                y.round(),
                r.w.round() - 6.0,
                1.0,
                LOG_BARK_DARK,
            );
        }
    } else {
        for x in [r.x + 3.0, r.x + 6.0] {
            draw_rectangle(
                x.round(),
                r.y.round() + 3.0,
                1.0,
                r.h.round() - 6.0,
                LOG_BARK_DARK,
            );
        }
    }
    // 밑동 쪽 마구리(갉은 자국).
    let base = tr.from + tr.dir * (t::BEAVER_FELL_START - t::BEAVER_FELL_R * 0.6);
    draw_rectangle(
        base.x.round() - 3.0,
        base.y.round() - 3.0,
        6.0,
        6.0,
        LOG_END,
    );
    draw_rectangle(
        base.x.round() - 1.0,
        base.y.round() - 1.0,
        2.0,
        2.0,
        LOG_RING,
    );
    // 끝의 잎 덩어리(불투명 둘 겹).
    let tip = tr.from + tr.dir * (t::BEAVER_FELL_START + 2.0 * t::BEAVER_FELL_STEP + 4.0);
    let bob = if tr.age < 0.3 {
        ((tr.age * 30.0).sin() * 1.5).round()
    } else {
        0.0
    };
    let tip = (tip + vec2(0.0, bob)).round();
    let dark = Color::new(0.22, 0.40, 0.20, 1.0);
    let leaf = Color::new(0.36, 0.58, 0.28, 1.0);
    let lit = Color::new(0.52, 0.72, 0.36, 1.0);
    draw_circle(tip.x, tip.y, 9.0, dark);
    draw_circle(tip.x - 1.0, tip.y - 1.0, 7.0, leaf);
    draw_circle(tip.x - 3.0, tip.y - 3.0, 3.0, lit);
    draw_circle(tip.x + 3.0, tip.y + 1.0, 2.0, lit);
}

/// 쓰러진 나무 그림(`art::WATER2_TREE`, 0382 — 밑동이 왼쪽): 넘어간 쪽으로 돌린다(동 그대로·서 뒤집기·남 시계 방향·북 반대).
/// 밑동 마구리 ~ 잎 끝이 옛 코드 그림의 자리(`Trunk::rect` 앞끝 ~ 잎 덩어리 끝)와 같다. 갓 넘어지면 들썩인다.
fn draw_trunk_art(tr: &crate::wild::Trunk, ew: bool) -> bool {
    use crate::art::{WATER2_BOX, WATER2_TREE};
    let (_, len, tall) = WATER2_BOX[WATER2_TREE as usize];
    let near = t::BEAVER_FELL_START - t::BEAVER_FELL_R * 0.6;
    let mid = tr.from + tr.dir * (near + len * 0.5);
    let (flip, quarter) = match (ew, tr.dir.x > 0.0, tr.dir.y > 0.0) {
        (true, true, _) => (false, 0),
        (true, false, _) => (true, 0),
        (false, _, true) => (false, 1),
        (false, _, false) => (false, 3),
    };
    let bob = if tr.age < 0.3 {
        ((tr.age * 30.0).sin() * 1.5).round()
    } else {
        0.0
    };
    let bh = if ew { tall } else { len };
    let feet = mid + vec2(0.0, (bh / 2.0).floor() + bob);
    crate::art::draw_water2_art(WATER2_TREE, feet, flip, quarter)
}

/// 굴러오는 통나무 앞모습 그림(`art::WATER2_LOG_END`, 0382): 원본은 짧은 통나무라 위 껍질 띠(`LOG_END_BARK` 줄)를 늘여
/// 옛 코드 그림의 길이(남북 `2 × hl + 2`)에 맞춘다 — 아래 마구리는 그대로. 구르는 것은 몇 px마다 좌우로 뒤집기 + 1px 들썩임.
fn draw_log_end_art(c: Vec2, hl: f32, spin: f32) -> bool {
    use crate::art::{WATER2_BOX, WATER2_LOG_END as END};
    /// 위 둥근 끝(0..3) · 늘이는 껍질(3..6) · 마구리(6..) — 그림의 줄.
    const LOG_END_BARK: (f32, f32) = (3.0, 6.0);
    let (_, w, h) = WATER2_BOX[END as usize];
    let flip = (spin * 0.4) as i32 % 2 == 1;
    let bob = if spin.rem_euclid(4.0) < 2.0 {
        0.0
    } else {
        -1.0
    };
    let left = c.x - (w / 2.0).floor();
    let top = c.y - hl - 2.0 + bob;
    let bottom = c.y + hl + bob;
    let cap = LOG_END_BARK.0;
    let end = h - LOG_END_BARK.1;
    let stretch = (bottom - top + 1.0) - cap - end;
    crate::art::draw_water2_band(END, (0.0, cap), vec2(left, top), cap, flip)
        && crate::art::draw_water2_band(END, LOG_END_BARK, vec2(left, top + cap), stretch, flip)
        && crate::art::draw_water2_band(
            END,
            (LOG_END_BARK.1, h),
            vec2(left, top + cap + stretch),
            end,
            flip,
        )
}

/// 비버네 집(3×2 칸): 잔가지·통나무를 쌓은 둥근 언덕 + 가운데 아래 문 구멍. 문틈의 작은 눈 셋은 가끔 깜박인다
/// (새끼 셋 — W-6 "문틈으로 내다본다", 그림이 오면 바꾼다).
fn draw_lodge_house(r: Rect, time: f32, kits_out: bool) {
    let (x, y, w, h) = (r.x.round(), r.y.round(), r.w.round(), r.h.round());
    let cx = x + w * 0.5;
    let base = y + h;
    let dark = LOG_BARK_DARK;
    let mid = LOG_BARK;
    let mud = Color::new(0.38, 0.30, 0.22, 1.0);
    // 둥근 언덕(위로 솟는다 — 칸 위로 한 칸쯤).
    draw_ellipse(cx, base - 12.0, w * 0.52, 22.0, 0.0, dark);
    draw_ellipse(cx, base - 13.0, w * 0.50 - 1.0, 21.0, 0.0, mud);
    // 얹힌 통나무·잔가지(비스듬한 줄).
    for (dx, dy, len, up) in [
        (-18.0, -8.0, 14.0, true),
        (-6.0, -18.0, 16.0, false),
        (6.0, -10.0, 14.0, true),
        (14.0, -22.0, 10.0, false),
        (-14.0, -26.0, 12.0, true),
        (2.0, -30.0, 10.0, true),
    ] {
        let a = vec2(cx + dx, base + dy);
        let b = a + if up { vec2(len, -4.0) } else { vec2(len, 4.0) };
        draw_line(a.x, a.y + 1.0, b.x, b.y + 1.0, 3.0, dark);
        draw_line(a.x, a.y, b.x, b.y, 2.0, mid);
        draw_rectangle(a.x.round() - 1.0, a.y.round() - 1.0, 2.0, 2.0, LOG_END);
    }
    // 문 구멍.
    draw_ellipse(cx, base - 4.0, 7.0, 6.0, 0.0, dark);
    draw_ellipse(
        cx,
        base - 3.0,
        6.0,
        5.0,
        0.0,
        Color::new(0.10, 0.07, 0.05, 1.0),
    );
    // 문틈의 눈 셋(깜박임은 저마다 다른 때) — 새끼들이 나온 뒤(`World::lodge_kits`)엔 빈 문.
    for (k, dx) in [-3.0f32, 0.0, 3.0].iter().enumerate().filter(|_| !kits_out) {
        let ph = (time * 0.7 + k as f32 * 0.37).fract();
        if ph < 0.92 {
            draw_rectangle(
                cx + dx - 0.5,
                base - 5.0,
                1.0,
                1.0,
                Color::new(0.95, 0.90, 0.70, 1.0),
            );
        }
    }
}

/// 다루의 통나무(0373): 예고 띠(띠 = 받아침, 0187)와 굴러가는 몸. 구르는 동안은 남은 길이 다 찬 띠로.
/// 남북으로 구르면 가로로 누운 통나무(`draw_log`), 동서로 구르면 세로로 선 통나무.
pub(super) fn draw_lodge_logs(w: &World) {
    let Some(l) = w.lodge.as_ref() else {
        return;
    };
    for g in l.logs.iter().filter(|g| !g.done) {
        let left = w.log_reach(g.pos, g.dir);
        if left > 4.0 && !g.back {
            super::fx::draw_tele_lane(
                g.pos + g.dir * t::BEAVER_LOG_R,
                g.pos + g.dir * (t::BEAVER_LOG_R + left),
                t::BEAVER_LOG_HALF,
                1.0,
            );
        }
        let spin = g.went / 3.0;
        if g.dir.x.abs() > 0.5 {
            draw_log_upright(g.pos, spin);
        } else {
            draw_log(g.pos, spin);
        }
    }
}

/// 세로로 선 통나무(동서로 구른다): `draw_log`를 돌린 코드 그림 — 위아래 마구리, 껍질 결이 옆으로 넘어간다.
fn draw_log_upright(c: Vec2, spin: f32) {
    let c = c.round();
    let (hl, ht) = (t::BEAVER_LOG_HALF, t::BEAVER_LOG_R - 1.0);
    if draw_log_end_art(c, hl, spin) {
        return;
    }
    draw_rectangle(
        c.x - ht - 1.0,
        c.y - hl + 2.0,
        ht * 2.0 + 2.0,
        hl * 2.0,
        LOG_BARK_DARK,
    );
    draw_rectangle(c.x - ht, c.y - hl, ht * 2.0, hl * 2.0, LOG_BARK);
    let ph = spin.rem_euclid(4.0);
    for k in 0..3 {
        let x = c.x - ht + ((k as f32 * 4.0 + ph) % (ht * 2.0)).floor();
        draw_rectangle(x, c.y - hl + 3.0, 1.0, hl * 2.0 - 6.0, LOG_BARK_DARK);
    }
    // 위 마구리(위에서 내려다본 단면이라 위쪽만 넓게).
    draw_rectangle(c.x - ht, c.y - hl - 2.0, ht * 2.0, 4.0, LOG_BARK_DARK);
    draw_rectangle(c.x - ht + 1.0, c.y - hl - 1.0, ht * 2.0 - 2.0, 2.0, LOG_END);
    draw_rectangle(c.x - 1.0, c.y - hl - 1.0, 2.0, 2.0, LOG_RING);
}

/// 울리지 않는 방울과 긁힌 돌(G-6, 0425): 받은 그림 `art::GARDEN_BELL`(칸 바닥 = 발), 그림이 없으면 코드 대역 — 기운 방울 + 납작한 돌.
/// 읽는 포포는 읽을 자리 서쪽(`READ_SIDE`)에 선다 — 그림을 동쪽으로 밀어 포포가 방울 곁에 서게(몸이 그림을 가리지 않게).
fn draw_bell_stone(c: Vec2) {
    let feet = c + vec2(t::READ_SIDE + 1.0, 6.0);
    if crate::art::draw_garden_art(crate::art::GARDEN_BELL, feet, false) {
        return;
    }
    const BRONZE: Color = Color::new(0.47, 0.55, 0.33, 1.0);
    const STONE: Color = Color::new(0.66, 0.68, 0.70, 1.0);
    const EDGE: Color = Color::new(0.20, 0.15, 0.18, 1.0);
    draw_ellipse(feet.x + 5.0, feet.y - 4.0, 11.0, 5.0, 0.0, EDGE);
    draw_ellipse(feet.x + 5.0, feet.y - 4.0, 10.0, 4.0, 0.0, STONE);
    for k in 0..3 {
        let x = feet.x + 1.0 + k as f32 * 3.0;
        draw_rectangle(x, feet.y - 6.0 + k as f32, 2.0, 1.0, EDGE);
    }
    draw_circle(feet.x - 9.0, feet.y - 5.0, 5.0, EDGE);
    draw_circle(feet.x - 9.0, feet.y - 5.0, 4.0, BRONZE);
}
