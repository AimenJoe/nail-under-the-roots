//! 장소의 것: 바닥·격자 그림, 장식, 뿌리 문, 저장 지점, 출구, 샘, 상자, 모닥불·가게·자리·웅덩이·꿈 고리, 큰 나무, 떨어진 것·획득물, 빛 버섯, 어둠 덮개.

use super::*;

pub(super) fn draw_room(w: &World) {
    for gx in (0..vw()).step_by(16) {
        draw_line(gx as f32, 0.0, gx as f32, crate::view::h(), 1.0, GRID);
    }
    for gy in (0..vh()).step_by(16) {
        draw_line(0.0, gy as f32, crate::view::w(), gy as f32, 1.0, GRID);
    }
    let r = w.room.inner;
    draw_rectangle(0.0, 0.0, crate::view::w(), r.y, WALL_COLOR);
    draw_rectangle(
        0.0,
        r.bottom(),
        crate::view::w(),
        crate::view::h() - r.bottom(),
        WALL_COLOR,
    );
    draw_rectangle(0.0, 0.0, r.x, crate::view::h(), WALL_COLOR);
    draw_rectangle(
        r.right(),
        0.0,
        crate::view::w() - r.right(),
        crate::view::h(),
        WALL_COLOR,
    );
    for p in &w.room.solids {
        draw_rectangle(p.x, p.y, p.w, p.h, WALL_COLOR);
        draw_rectangle(p.x + 2.0, p.y + 2.0, p.w - 4.0, p.h - 4.0, world::DIRT);
    }
}

pub(super) fn tile_src(col: u32, row: u32) -> Rect {
    art::cell(col, row)
}

pub(super) fn draw_tile(tex: &Texture2D, src: Rect, x: f32, y: f32, tint: Color) {
    draw_texture_ex(
        tex,
        x,
        y,
        tint,
        DrawTextureParams {
            source: Some(art::inset(src)),
            dest_size: Some(vec2(src.w.round(), src.h.round())),
            ..Default::default()
        },
    );
}

pub(super) fn decor_src(d: Decor) -> Rect {
    match d {
        Decor::FlowerWhite => tile_src(4, 0),
        Decor::FlowerYellow => tile_src(5, 0),
        Decor::FlowerPink => tile_src(6, 0),
        Decor::Tuft => tile_src(7, 0),
        Decor::Pebble => tile_src(3, 1),
        Decor::Mushroom => tile_src(4, 1),
        Decor::RootVine => tile_src(5, 1),
        Decor::Moss => tile_src(6, 1),
    }
}

/// 바닥 칸마다 (x, y, 장식). 방 그림은 칸 해시로 정해져 프레임마다 같다. 격자 방은 보이는 바닥 칸만.
pub(super) fn floor_decor(w: &World, cam: Vec2) -> Vec<(f32, f32, Decor)> {
    let mut out = Vec::new();
    let den = super::den_floor(w);
    let (cx0, cy0, cx1, cy1) = match &w.room.grid {
        Some(_) => {
            let ((x0, y0), (x1, y1)) = crate::view::cells(cam);
            (x0, y0, x1, y1)
        }
        None => {
            let r = w.room.inner;
            (
                (r.x / 16.0).floor() as i32,
                (r.y / 16.0).floor() as i32,
                (r.right() / 16.0).ceil() as i32,
                (r.bottom() / 16.0).ceil() as i32,
            )
        }
    };
    for cy in cy0..cy1 {
        for cx in cx0..cx1 {
            if let Some(g) = &w.room.grid {
                if g.get_i(cx, cy) != Cell::Floor {
                    continue;
                }
            }
            // 물살 칸(0275)엔 장식이 없다(굽기도 같다).
            let mid = vec2(cx as f32 * 16.0 + 8.0, cy as f32 * 16.0 + 8.0);
            if w.room
                .streams
                .iter()
                .any(|(c, _)| c.distance_squared(mid) < 1.0)
                || w.room.pools.iter().any(|c| c.distance_squared(mid) < 1.0)
            {
                continue;
            }
            // 구운 지도와 같은 자리(무리 밀도·어긋남, terrain.rs).
            if let Some((d, ox, oy)) = crate::terrain::decor_at(w.biome, cx, cy, den) {
                out.push((cx as f32 * 16.0 + ox, cy as f32 * 16.0 + oy, d));
            }
        }
    }
    out
}

/// 잠긴 문: 문을 막고 보라 실 두 가닥이 감는다(이야기의 "실", 0037).
/// 팩이 있으면 팩의 나무 울타리(남북 문은 가로 울타리, 동서 문은 세로 울타리, 0097), 없으면 물든 뿌리 세 줄기(0094).
/// 잠그면 문이 바닥에서 솟고(뿌리는 문틀에서 자라고, `grow` 0→1) 실이 나중에 감긴다. 열면 거꾸로 걷히고 월드가 풀리는 실을 낸다.
/// 무늬는 월드 좌표로 정해 두 칸짜리 문이 이어져 보인다.
/// `glow`면 더하기 빛 패스용: 문은 빼고 실과 문틈 빛만(어두운 심층에서도 문이 보이게).
pub(super) fn draw_root_gate(
    g: &crate::map::Grid,
    cx: i32,
    cy: i32,
    grow: f32,
    time: f32,
    glow: bool,
    sheet: Option<&Texture2D>,
) {
    let blocked = |c: Cell| matches!(c, Cell::Wall | Cell::Door);
    // 좌우가 막혀 있으면 위아래로 지나는 문(남북) → 세로 뿌리.
    let vertical = blocked(g.get_i(cx - 1, cy)) && blocked(g.get_i(cx + 1, cy));
    let (x0, y0) = (cx as f32 * 16.0, cy as f32 * 16.0);
    let root_dark = Color::new(0.30, 0.20, 0.16, 1.0);
    let root = Color::new(0.45, 0.31, 0.22, 1.0);
    let root_hi = Color::new(0.62, 0.46, 0.32, 1.0);
    let th = world::THREAD;
    let pulse = 0.82 + 0.18 * (time * 3.0).sin();
    // (along, across) → 월드 px. along = 뿌리가 뻗는 방향, across = 가로지르는 방향.
    let at = |along: f32, across: f32| -> Vec2 {
        if vertical {
            vec2(x0 + across, y0 + along)
        } else {
            vec2(x0 + along, y0 + across)
        }
    };
    let px = |q: Vec2, c: Color| draw_rectangle(q.x.round(), q.y.round(), 1.0, 1.0, c);
    let (base_along, base_across) = if vertical { (y0, x0) } else { (x0, y0) };
    if glow {
        let c = at(8.0, 8.0);
        draw_circle(
            c.x,
            c.y,
            11.0,
            Color::new(th.r, th.g, th.b, 0.10 * grow * pulse),
        );
    }
    // 문틈 뒤 보라 아지랑이(잠긴 동안 숨 쉰다). 가는 울타리 뒤에서는 네모로 보여 뿌리일 때만.
    if !glow && sheet.is_none() {
        draw_rectangle(
            x0,
            y0,
            16.0,
            16.0,
            Color::new(th.r * 0.5, th.g * 0.3, th.b * 0.6, 0.22 * grow * pulse),
        );
    }
    if let Some(sheet) = sheet {
        // 팩 울타리: 앞쪽 절반 동안 바닥에서 솟는다(윗줄부터 보인다).
        if !glow {
            let rise = (grow / 0.55).clamp(0.0, 1.0);
            let h = (rise * 16.0).round();
            if h > 0.0 {
                // 울타리 두 겹을 엇갈려 쌓는다(뒤 겹부터). 가로는 위아래로, 세로는 좌우로 민다.
                let r = sunny::rect(if vertical {
                    sunny::FENCE_H
                } else {
                    sunny::FENCE_V
                });
                for d in sunny::FENCE_STACK {
                    let (dx, dy) = if vertical { (0.0, d) } else { (d, 0.0) };
                    draw_texture_ex(
                        sheet,
                        x0 + dx,
                        y0 + 16.0 - h + dy,
                        WHITE,
                        DrawTextureParams {
                            source: Some(Rect::new(r.x, r.y, r.w, h)),
                            ..Default::default()
                        },
                    );
                }
            }
        }
    } else {
        let reach = (grow * 16.0).ceil() as i32;
        // 뿌리 세 줄기, 몸 3px(밝은 쪽·몸·그늘) + 외곽선. 빛 패스에서는 밝은 쪽에 흐린 빛만 더한다.
        for lane in [2.0_f32, 7.0, 12.0] {
            for r in 0..reach.min(16) {
                let wa = base_along + r as f32;
                let wob = ((wa * 0.45 + (base_across + lane) * 0.3).sin() * 1.2).round();
                let c = lane + wob;
                let rf = r as f32;
                if glow {
                    px(at(rf, c), Color::new(0.55, 0.35, 0.25, 0.18 * grow));
                    continue;
                }
                px(at(rf, c - 1.0), OUTLINE);
                px(at(rf, c), if (wa as i32) % 3 == 0 { root_hi } else { root });
                px(at(rf, c + 1.0), root);
                px(at(rf, c + 2.0), root_dark);
                px(at(rf, c + 3.0), OUTLINE);
            }
        }
    }
    // 실: 문(뿌리)이 거의 다 선 뒤 감긴다. 실은 문을 가로지르는 방향(across)으로 간다.
    let ta = ((grow - 0.55) / 0.45).clamp(0.0, 1.0);
    if ta > 0.0 {
        // 뿌리: 두 가닥이 따로 물결친다. 울타리: 한 가닥이 가로대를 사선으로 감는다(앞을 지나는 반만 보인다).
        let strands: &[(f32, f32, f32)] = if sheet.is_some() {
            let c = if vertical {
                sunny::FENCE_RAIL_Y
            } else {
                sunny::FENCE_RAIL_X
            };
            &[(c, sunny::FENCE_WRAP, 0.0)]
        } else {
            &[(4.0, 1.1, 4.0), (11.0, 1.1, 11.0)]
        };
        let fence = sheet.is_some();
        let freq = if fence { 0.6 } else { 0.55 };
        for &(lane, amp, phase) in strands {
            for k in 0..16 {
                let wc = base_across + k as f32;
                let ph = wc * freq + time * 2.4 + phase;
                // 울타리를 감는 실은 뒤로 도는 반(cos < 0)이 가로대에 가려진다.
                if fence && ph.cos() < 0.0 {
                    continue;
                }
                let a = lane + (ph.sin() * amp).round();
                let kf = k as f32;
                if glow {
                    px(at(a, kf), Color::new(th.r, th.g, th.b, 0.55 * ta * pulse));
                    px(
                        at(a + 1.0, kf),
                        Color::new(th.r, th.g, th.b, 0.25 * ta * pulse),
                    );
                } else {
                    px(at(a + 1.0, kf), Color::new(0.34, 0.20, 0.46, ta));
                    px(at(a, kf), Color::new(th.r * pulse, th.g * pulse, th.b, ta));
                }
            }
        }
    }
}

/// 격자 방(필드·던전) 그림: 구운 지도(terrain.rs, 0062)의 보이는 부분 + 매 프레임 바뀌는 칸.
/// 특별한 칸: 문(열림 = 바닥, 잠김 = 나무 울타리(팩 없으면 물든 뿌리) + 보라 실, 0094·0097), 굴 입구, 출구, 저장 지점(빛나는 버섯 고리).
/// 지도 밖의 흙: 시야를 덮는 만큼 월드 좌표에 맞춰 깐다(지도는 그 위에 그린다).
pub(super) fn draw_outside(tile: &Texture2D, cam: Vec2) {
    let s = crate::terrain::OUTSIDE_TILE;
    let (x0, y0) = (
        (cam.x / s).floor() as i32 - 1,
        (cam.y / s).floor() as i32 - 1,
    );
    let (nx, ny) = ((rw() / s).ceil() as i32 + 2, (rh() / s).ceil() as i32 + 2);
    for ty in y0..=y0 + ny {
        for tx in x0..=x0 + nx {
            draw_texture(tile, tx as f32 * s, ty as f32 * s, WHITE);
        }
    }
}

pub(super) fn draw_grid_art(
    w: &World,
    cam: Vec2,
    baked: &Texture2D,
    sheet: Option<&Texture2D>,
    hub: Option<&Texture2D>,
) {
    let Some(g) = &w.room.grid else { return };
    let view = Rect::new(
        cam.x.floor() - 1.0,
        cam.y.floor() - 1.0,
        rw() + 3.0,
        rh() + 3.0,
    );
    let bounds = Rect::new(0.0, 0.0, baked.width(), baked.height());
    if let Some(src) = view.intersect(bounds) {
        draw_texture_ex(
            baked,
            src.x,
            src.y,
            WHITE,
            DrawTextureParams {
                source: Some(src),
                ..Default::default()
            },
        );
    }
    // 들판의 것(굴 안 — 들판에서 들어온 굴(0355)에서는 그리지 않는다).
    if w.adv.place == crate::adventure::Place::Wild {
        draw_grass_bed(w, cam);
        super::wild::draw_seeps(w);
        if w.drift.is_none() {
            draw_guard(w);
        }
        draw_herd_home(w);
        draw_yard(w);
        draw_reads(w);
        super::wild::draw_errands(w);
        super::wild::draw_cave_mouth(w);
        super::vines::draw_drains(w);
        super::wild::draw_camp_things(w);
        super::wild::draw_otter_houses(w);
    }
    let ((x0, y0), (x1, y1)) = crate::view::cells(cam);
    // 특별한 칸
    for cy in y0..y1 {
        for cx in x0..x1 {
            let c = g.get_i(cx, cy);
            let p = vec2(cx as f32 * 16.0 + 8.0, cy as f32 * 16.0 + 8.0);
            match c {
                Cell::Door if w.room.door_anim > 0.0 => {
                    draw_root_gate(g, cx, cy, w.room.door_anim, w.time, false, sheet);
                }
                Cell::Entrance => {
                    draw_ellipse(p.x, p.y + 2.0, 12.0, 7.0, 0.0, world::DIRT);
                    draw_ellipse(
                        p.x,
                        p.y + 2.0,
                        9.0,
                        5.0,
                        0.0,
                        Color::new(0.05, 0.03, 0.06, 1.0),
                    );
                    draw_ellipse(
                        p.x,
                        p.y + 3.0,
                        6.0,
                        3.0,
                        0.0,
                        Color::new(0.0, 0.0, 0.0, 1.0),
                    );
                }
                // 출구(0159): 길의 굴에서는 더 깊이 파 내려가는 구멍, 필드의 옛 굴에서는 올라가는 구멍.
                Cell::Exit => draw_exit(p, w.time, w.adv.node.is_some()),
                Cell::Gate => {
                    let pulse = 0.4 + 0.3 * (w.time * 2.0).sin().abs();
                    // 뿌리 길: 그림이 있으면 팻말 + 첫 구멍(hub 칸 5, 0224 — 구멍 가운데가 칸 가운데 아래 3px).
                    if let Some(h) = hub {
                        art::draw_hub(h, art::HUB_GATE, p + vec2(-5.0, 12.0), WHITE);
                        draw_ellipse(
                            p.x,
                            p.y + 3.0,
                            4.0,
                            1.5,
                            0.0,
                            Color::new(0.7, 0.9, 1.0, pulse * 0.4),
                        );
                        continue;
                    }
                    // 그림이 없으면 코드로: 뿌리가 감싼 큰 구멍 + 팻말.
                    let root = Color::new(0.42, 0.30, 0.24, 1.0);
                    draw_ellipse(p.x, p.y + 2.0, 15.0, 8.0, 0.0, OUTLINE);
                    draw_ellipse(p.x, p.y + 2.0, 13.0, 6.5, 0.0, world::DIRT);
                    draw_ellipse(
                        p.x,
                        p.y + 3.0,
                        10.0,
                        4.5,
                        0.0,
                        Color::new(0.03, 0.02, 0.04, 1.0),
                    );
                    for k in 0..4 {
                        let a = std::f32::consts::PI * (0.1 + k as f32 * 0.27);
                        let q = p + vec2(a.cos() * 13.0, 2.0 - a.sin() * 6.5);
                        draw_line(q.x, q.y, q.x + a.cos() * 4.0, q.y - 3.0, 2.0, root);
                    }
                    draw_ellipse(
                        p.x,
                        p.y + 3.0,
                        4.0,
                        1.5,
                        0.0,
                        Color::new(0.7, 0.9, 1.0, pulse * 0.4),
                    );
                    // 팻말(왼쪽 위)
                    let s = p + vec2(-17.0, -10.0);
                    draw_rectangle(s.x, s.y + 4.0, 1.0, 9.0, root);
                    draw_rectangle(s.x - 4.0, s.y - 1.0, 10.0, 6.0, OUTLINE);
                    draw_rectangle(s.x - 3.0, s.y, 8.0, 4.0, Color::new(0.66, 0.50, 0.32, 1.0));
                    draw_triangle(
                        vec2(s.x + 6.0, s.y - 1.0),
                        vec2(s.x + 6.0, s.y + 5.0),
                        vec2(s.x + 9.0, s.y + 2.0),
                        OUTLINE,
                    );
                }
                Cell::Save => draw_save_ring(p, w.time),
                _ => {}
            }
        }
    }
    draw_door_signs(w);
    draw_height_rims(w, cam);
    draw_root_door(w);
}

/// 마을 뒤편 뿌리 문(`wild::ROOT_DOOR`, 그림 `art::ROOT_DOOR_*`, 0341): 벽의 맨 아랫줄에 앉힌다. 닫힌 문은 1장 마을에도
/// 늘 보이고(큰 나무 뒤의 닫힌 문 — 2장의 복선), `c2.open`이면 열림. 장면 속에서 열리면(`Adventure::root_door_opened`)
/// `ROOT_DOOR_SWING`초 동안 열리는 중 칸. 그림이 없으면 옛 코드 그림(열렸을 때만).
fn draw_root_door(w: &World) {
    if w.adv.place != crate::adventure::Place::Village {
        return;
    }
    let open = w.adv.village.is_some_and(|v| v.root_door);
    let (cx, cy) = crate::wild::ROOT_DOOR;
    let feet = vec2(cx as f32 * 16.0 + 8.0, (cy + 1) as f32 * 16.0);
    let frame = match (open, w.adv.root_door_opened) {
        (false, _) => crate::art::ROOT_DOOR_CLOSED,
        (true, Some(at)) if w.time - at < ROOT_DOOR_SWING => crate::art::ROOT_DOOR_OPENING,
        (true, _) => crate::art::ROOT_DOOR_OPEN,
    };
    if crate::art::draw_root_door_art(frame, feet) || !open {
        return;
    }
    draw_root_door_fallback(cx, cy);
}

/// 뿌리 문이 열리는 동안 열리는 중 칸을 보이는 시간(초) — 콩이가 미는 흙먼지(`Cue::RootOpen`)와 같은 길이쯤.
const ROOT_DOOR_SWING: f32 = 0.5;

/// 뿌리 문 그림이 없을 때(옛 코드 대역): 어두운 굴 어귀 + 뿌리 테. 불투명 색만(보통 섞기의 반투명은 풀 위에서 얼룩이 된다 —
/// KB `guides/pixel-art-without-an-artist.md`).
fn draw_root_door_fallback(cx: usize, cy: usize) {
    let (x0, y0) = (cx as f32 * 16.0, cy as f32 * 16.0);
    let dark = Color::new(0.09, 0.07, 0.07, 1.0);
    let root = Color::new(0.47, 0.33, 0.21, 1.0);
    let root_hi = Color::new(0.64, 0.48, 0.31, 1.0);
    // 어귀: 위가 둥근 어둠(아래로 갈수록 넓다).
    for (dy, inset) in [(1.0, 5.0), (2.0, 3.0), (3.0, 2.0)] {
        draw_rectangle(x0 + inset, y0 + dy, 16.0 - inset * 2.0, 1.0, dark);
    }
    draw_rectangle(x0 + 2.0, y0 + 4.0, 12.0, 12.0, dark);
    // 뿌리 테: 양옆 기둥 + 위 아치, 빛 받는 왼쪽·위는 밝게.
    draw_rectangle(x0 + 1.0, y0 + 4.0, 1.0, 12.0, root_hi);
    draw_rectangle(x0 + 14.0, y0 + 4.0, 1.0, 12.0, root);
    draw_rectangle(x0 + 2.0, y0 + 2.0, 1.0, 2.0, root_hi);
    draw_rectangle(x0 + 13.0, y0 + 2.0, 1.0, 2.0, root);
    draw_rectangle(x0 + 3.0, y0 + 1.0, 2.0, 1.0, root_hi);
    draw_rectangle(x0 + 11.0, y0 + 1.0, 2.0, 1.0, root);
    draw_rectangle(x0 + 5.0, y0, 6.0, 1.0, root_hi);
    // 늘어진 잔뿌리 둘.
    draw_rectangle(x0 + 6.0, y0 + 1.0, 1.0, 3.0, root);
    draw_rectangle(x0 + 10.0, y0 + 1.0, 1.0, 2.0, root);
}

/// 2장 T2 높낮이: 턱 칸의 내려서는 쪽 가장자리에 밝은 점선 입술(3점 켜고 1점 끔) + 그 너머 어두운 한 줄(옆면으로 꺾이는 자리),
/// 비탈 칸에는 가로 계단 줄 셋. 불투명색으로(보통 섞기의 반투명은 풀 위에서 얼룩이 된다) — 색만이 아니라 점선 모양으로도
/// 내려설 수 있는 벼랑이 다른 벼랑과 갈린다(KB `guides/pixel-art-without-an-artist.md`). 굽기 그림은 높이를 모르니 위에 그린다
/// (시험 줄 — 본편은 굽기로 옮긴다).
fn draw_height_rims(w: &World, cam: Vec2) {
    let Some(h) = &w.room.heights else { return };
    // 보이는 칸(둘레 한 칸 여유)만 — 전엔 지도 전체의 턱·울타리·비탈을 점 하나씩 프레임마다 그려 햇볕 언덕(96×48)이
    // 버벅였다(◆4 사장 — 한 프레임에 꼭짓점 1.8MB, 물가 숲의 열네 배).
    let ((vx0, vy0), (vx1, vy1)) = crate::view::cells(cam);
    let seen = |x: i32, y: i32| x >= vx0 - 1 && x <= vx1 + 1 && y >= vy0 - 1 && y <= vy1 + 1;
    // 0350 — 턱의 앞면은 막힌 벼랑과 같은 그림이라 점선 한 줄로는 안 읽혔다. "열린 풀 입술 = 뛸 수 있다,
    // 무언가 서 있다 = 못 간다"(KB 높낮이 노트): 뛸 턱은 풀이 앞면 위로 둥글게 늘어지고 덩굴이 내려가며,
    // 막힌 벼랑 끝에는 말뚝 울타리가 선다. 모두 불투명 점(바닥 패스).
    let grass = Color::new(0.38, 0.61, 0.31, 1.0);
    let grass_hi = Color::new(0.50, 0.80, 0.37, 1.0);
    let grass_lo = Color::new(0.27, 0.47, 0.26, 1.0);
    let shade = Color::new(0.17, 0.10, 0.10, 1.0);
    let vine = Color::new(0.22, 0.40, 0.22, 1.0);
    // 가장자리 자리(u: 가장자리를 따라 0..16, v: 바깥쪽으로 0.. — 음수는 칸 안) → 화면 점.
    let at = |x0: f32, y0: f32, dir: Vec2, u: f32, v: f32| match (dir.x as i32, dir.y as i32) {
        (0, 1) => vec2(x0 + u, y0 + 16.0 + v),
        (0, -1) => vec2(x0 + u, y0 - 1.0 - v),
        (1, 0) => vec2(x0 + 16.0 + v, y0 + u),
        _ => vec2(x0 - 1.0 - v, y0 + u),
    };
    // 둥근 풀 자락: 4px마다 3·5·5·3으로 늘어진다(구운 벼랑 위끝의 풀보다 길게 — 아래에서도 "부드러운 턱"으로).
    const TUFT: [i32; 4] = [3, 5, 5, 3];
    for d in h.drops().iter().filter(|d| seen(d.from.0, d.from.1)) {
        let (x0, y0) = (d.from.0 as f32 * 16.0, d.from.1 as f32 * 16.0);
        let px = |u: i32, v: i32, c: Color| {
            let q = at(x0, y0, d.dir, u as f32, v as f32);
            draw_rectangle(q.x, q.y, 1.0, 1.0, c);
        };
        for u in 0..16 {
            let len = TUFT[(u % 4) as usize];
            px(u, -1, grass_hi);
            for v in 0..len {
                px(u, v, if v + 1 == len { grass_lo } else { grass });
            }
            px(u, len, shade);
        }
        // 앞면(아래로 보이는 쪽)에만 덩굴 둘: 칸마다 자리와 길이를 조금씩.
        if d.dir.y > 0.0 {
            let seed = (d.from.0 * 7 + d.from.1 * 3).rem_euclid(4);
            for (u, len) in [(2 + seed, 6 + seed % 2), (10 - seed / 2, 8 - seed % 3)] {
                for v in 5..5 + len {
                    px(u, v, vine);
                }
                px(u - 1, 5 + len / 2, grass);
                px(u + 1, 4 + len, grass);
            }
        }
    }
    // 막힌 벼랑 끝: 말뚝 울타리(말뚝 둘 + 처진 새끼줄). 이웃 칸과 줄이 이어진다.
    let post = Color::new(0.47, 0.31, 0.19, 1.0);
    let post_hi = Color::new(0.66, 0.46, 0.28, 1.0);
    let rope = Color::new(0.86, 0.76, 0.54, 1.0);
    let rope_lo = Color::new(0.62, 0.52, 0.36, 1.0);
    for r in h.rims().iter().filter(|r| seen(r.at.0, r.at.1)) {
        let (x0, y0) = (r.at.0 as f32 * 16.0, r.at.1 as f32 * 16.0);
        if r.dir.y != 0.0 {
            // 가로 가장자리: 말뚝 밑동은 가장자리 줄(남쪽이면 칸 아래끝, 북쪽이면 위끝).
            let base = if r.dir.y > 0.0 { y0 + 15.0 } else { y0 + 1.0 };
            {
                let x = x0 + 7.0;
                draw_rectangle(x - 1.0, base - 5.0, 4.0, 7.0, shade);
                draw_rectangle(x, base - 4.0, 2.0, 5.0, post);
                draw_rectangle(x, base - 4.0, 1.0, 5.0, post_hi);
            }
            for i in 0..16 {
                let x = x0 + i as f32;
                let near = (x - (x0 + 7.5)).abs();
                if near < 2.0 {
                    continue;
                }
                // 말뚝 사이(16px)에서 새끼줄이 한가운데로 갈수록 처진다.
                let y = base - 4.0
                    + if near > 6.0 {
                        2.0
                    } else if near > 3.5 {
                        1.0
                    } else {
                        0.0
                    };
                draw_rectangle(x, y, 1.0, 1.0, rope);
                draw_rectangle(x, y + 1.0, 1.0, 1.0, rope_lo);
            }
        } else {
            // 세로 가장자리: 말뚝이 위아래로 늘어서고 줄은 말뚝 머리를 잇는다.
            let x = if r.dir.x > 0.0 { x0 + 13.0 } else { x0 + 1.0 };
            {
                let base = y0 + 10.0;
                draw_rectangle(x - 1.0, base - 5.0, 4.0, 7.0, shade);
                draw_rectangle(x, base - 4.0, 2.0, 5.0, post);
                draw_rectangle(x, base - 4.0, 1.0, 5.0, post_hi);
            }
            for i in 0..16 {
                let y = y0 + i as f32 - 3.0;
                if (i as f32 - 7.0).abs() < 2.0 {
                    continue;
                }
                draw_rectangle(x + 2.0, y, 1.0, 1.0, rope);
            }
        }
    }
    // 비탈(0344 — 가는 줄 셋은 길로 안 읽혔다): 다져진 흙 디딤 + 통나무 턱. 오르는 쪽이 위아래면 가로 계단(4px마다),
    // 옆이면 세로 계단. 칸이 이어지면 계단도 이어진다. 끝(벽 곁)은 돌로 막는다.
    let tread = Color::new(0.70, 0.56, 0.38, 1.0);
    let tread_hi = Color::new(0.80, 0.67, 0.47, 1.0);
    let log = Color::new(0.47, 0.31, 0.19, 1.0);
    let log_hi = Color::new(0.66, 0.46, 0.28, 1.0);
    let edge = Color::new(0.56, 0.54, 0.50, 1.0);
    let open = |p: Vec2| !w.room.is_solid(p, 0.0);
    for p in h
        .slopes()
        .filter(|p| seen((p.x / 16.0) as i32, (p.y / 16.0) as i32))
    {
        let (x0, y0) = (p.x - 8.0, p.y - 8.0);
        let (l, r) = (p - vec2(16.0, 0.0), p + vec2(16.0, 0.0));
        let slope = |q: Vec2| h.mask(q).count_ones() == 2;
        // 비탈 띠의 놓임으로: 세로로 늘어선 띠는 옆으로 건너고, 가로 띠는 위아래로 오른다. 한 칸짜리는 양옆 단으로.
        let upright = if slope(p - vec2(0.0, 16.0)) || slope(p + vec2(0.0, 16.0)) {
            false
        } else if slope(l) || slope(r) {
            true
        } else {
            !(open(l) && open(r) && h.level(l) != h.level(r))
        };
        draw_rectangle(x0, y0, 16.0, 16.0, tread);
        if upright {
            for k in 0..4 {
                let y = y0 + k as f32 * 4.0;
                draw_rectangle(x0, y, 16.0, 1.0, tread_hi);
                draw_rectangle(x0, y + 2.0, 16.0, 2.0, log);
                draw_rectangle(x0, y + 2.0, 16.0, 1.0, log_hi);
            }
            for (side, dx) in [(-16.0, 0.0), (16.0, 15.0)] {
                if !open(p + vec2(side, 0.0)) {
                    draw_rectangle(x0 + dx, y0, 1.0, 16.0, edge);
                }
            }
        } else {
            for k in 0..4 {
                let x = x0 + k as f32 * 4.0;
                draw_rectangle(x, y0, 1.0, 16.0, tread_hi);
                draw_rectangle(x + 2.0, y0, 2.0, 16.0, log);
                draw_rectangle(x + 2.0, y0, 1.0, 16.0, log_hi);
            }
            for (side, dy) in [(-16.0, 0.0), (16.0, 15.0)] {
                if !open(p + vec2(0.0, side)) {
                    draw_rectangle(x0, y0 + dy, 16.0, 1.0, edge);
                }
            }
        }
    }
}

/// 저장 지점: 빛나는 버섯 고리(버섯만, 빛은 `draw_save_lights`). 고리 자국은 짙게(실제 균환처럼).
pub(super) fn draw_save_ring(p: Vec2, time: f32) {
    let pulse = 0.5 + 0.5 * (time * 2.5).sin();
    let cap = Color::new(1.0, 0.97, 0.80, 1.0);
    let cap_lit = Color::new(0.80, 1.0, 0.62, 1.0);
    let stem = Color::new(0.95, 0.88, 0.70, 1.0);
    draw_ellipse_lines(
        p.x,
        p.y,
        11.0,
        6.0,
        0.0,
        2.0,
        Color::new(0.05, 0.12, 0.06, 0.30),
    );
    // 버섯 일곱: 뒤쪽(위)부터 그려 앞 버섯이 겹친다.
    let mut caps: Vec<Vec2> = (0..7)
        .map(|k| {
            let t = k as f32 / 7.0 * std::f32::consts::TAU + 0.3;
            (p + vec2(t.cos() * 11.0, t.sin() * 6.0)).round()
        })
        .collect();
    caps.sort_by(|u, v| u.y.total_cmp(&v.y));
    for q in caps {
        // 둥근 갓(위 3칸, 아래 5칸) + 짧은 대.
        draw_rectangle(q.x - 1.0, q.y - 5.0, 3.0, 1.0, OUTLINE);
        draw_rectangle(q.x - 2.0, q.y - 4.0, 5.0, 1.0, OUTLINE);
        draw_rectangle(q.x - 3.0, q.y - 3.0, 7.0, 3.0, OUTLINE);
        draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, OUTLINE);
        draw_rectangle(q.x - 1.0, q.y - 4.0, 3.0, 1.0, cap);
        draw_rectangle(q.x - 2.0, q.y - 3.0, 5.0, 1.0, cap);
        let lit = Color::new(cap_lit.r, cap_lit.g, cap_lit.b, 0.6 + 0.4 * pulse);
        draw_rectangle(q.x - 2.0, q.y - 2.0, 5.0, 1.0, lit);
        draw_rectangle(q.x - 1.0, q.y - 4.0, 1.0, 1.0, WHITE);
        draw_rectangle(q.x, q.y - 1.0, 1.0, 2.0, stem);
    }
}

/// 저장 지점의 빛(0076). 사람 피드백 "저장 포인트가 너무 눈에 띄지 않는다": 초록 풀밭에 반투명 초록·금빛을
/// 섞으면 탁해져 묻힌다 → 빛을 더해(밝기 대비) 숨쉬는 후광 + 위로 뜨는 포자(움직임). 아직 저장하지 않은
/// 고리는 빛기둥이 높이 서서 부른다. 어두운 굴에서도 보이게 어둠 위에 그린다.
pub(super) fn draw_save_lights(w: &World, cam: Vec2, light: Option<&Material>) {
    let Some(g) = &w.room.grid else { return };
    let (x0, y0) = (
        (cam.x / 16.0).floor() as i32 - 2,
        (cam.y / 16.0).floor() as i32 - 2,
    );
    let rings: Vec<Vec2> = (y0..y0 + 16)
        .flat_map(|cy| (x0..x0 + 25).map(move |cx| (cx, cy)))
        .filter(|&(cx, cy)| g.get_i(cx, cy) == Cell::Save)
        .map(|(cx, cy)| vec2(cx as f32 * 16.0 + 8.0, cy as f32 * 16.0 + 8.0))
        .collect();
    if rings.is_empty() {
        return;
    }
    if let Some(m) = light {
        gl_use_material(m);
    }
    // 더하기면 바탕이 밝아지고, 보통 섞기(재질 없음)면 덮인다 → 그때는 옅게.
    let k = if light.is_some() { 1.0 } else { 0.6 };
    let pulse = 0.5 + 0.5 * (w.time * 2.5).sin();
    let a = |r: f32, g: f32, b: f32, al: f32| Color::new(r, g, b, al * k);
    for p in rings {
        let active = (w.adv.save_pos - p).length() < 1.0;
        draw_ellipse(
            p.x,
            p.y,
            16.0,
            9.0,
            0.0,
            a(1.0, 0.85, 0.45, 0.10 + 0.08 * pulse),
        );
        draw_ellipse(
            p.x,
            p.y,
            10.0,
            5.5,
            0.0,
            a(1.0, 0.92, 0.60, 0.14 + 0.08 * pulse),
        );
        draw_ellipse(
            p.x,
            p.y,
            5.0,
            2.5,
            0.0,
            a(1.0, 1.0, 0.80, 0.22 + 0.10 * pulse),
        );
        let rise = if active { 3 } else { 8 };
        for i in 0..rise {
            let f = (rise - i) as f32 / rise as f32;
            draw_rectangle(
                p.x - 2.0,
                p.y - 4.0 - i as f32 * 4.0,
                4.0,
                4.0,
                a(1.0, 0.95, 0.70, 0.22 * f * (0.6 + 0.4 * pulse)),
            );
        }
        // 위로 떠오르는 포자 다섯.
        for j in 0..5 {
            let ph = (w.time * 0.45 + j as f32 / 5.0).fract();
            let x = p.x + (w.time * 1.7 + j as f32 * 2.1).sin() * 8.0;
            let y = p.y - 2.0 - ph * 30.0;
            let s = if ph < 0.5 { 2.0 } else { 1.0 };
            draw_rectangle(
                x.round(),
                y.round(),
                s,
                s,
                a(1.0, 0.95, 0.65, 1.0 - ph * 0.8),
            );
        }
    }
    if light.is_some() {
        gl_use_default_material();
    }
}

/// 0..1 해시(환경 입자 자리, 0081). 같은 번호면 같은 값이라 상태 없이 그린다.
/// 입자 효과 설정(0141): 번호 `i`의 입자를 그릴까. `share`(0..=1) 비율만큼 고르게 고른다(0.5면 둘에 하나, 1이면 모두).
pub(super) fn keep_share(i: usize, share: f32) -> bool {
    ((i + 1) as f32 * share).floor() > (i as f32 * share).floor()
}

pub(super) fn hash01(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// 환경 입자(0081): 들판·마을은 떠다니는 꽃가루, 뿌리 지대는 천천히 내리는 포자, 심층은 빛 알갱이(더하기 빛 패스).
/// 상태가 없다. 번호마다 월드에 붙은 자리(카메라 둘레 타일에서 되풀이)와 흐름이 정해져 있다.
/// 분위기 입자는 작고 대비가 낮게(타격 효과보다 눈에 덜 띄게).
/// 끝방 출구(0159). `down`이면 파 내려가는 구멍: 흙 테두리 안이 아래로 갈수록 검고, 빛나는 테두리와 안으로
/// 떨어지는 ⌄ 셋이 "내려간다"를 말한다. 예전엔 위를 가리키는 ▲라 올라가는 것으로 읽혔다(사장 피드백 2026-10-27).
/// `down`이 아니면(필드에서 들어온 옛 굴) 위로 나가는 구멍: 밝은 안쪽 + 떠오르는 ⌃.
pub(super) fn draw_exit(p: Vec2, time: f32, down: bool) {
    let pulse = 0.5 + 0.5 * (time * 3.0).sin();
    let rim = Color::new(0.36, 0.25, 0.18, 1.0);
    draw_ellipse(p.x, p.y + 3.0, 13.0, 7.5, 0.0, rim);
    draw_ellipse(p.x, p.y + 2.0, 12.0, 6.5, 0.0, world::DIRT);
    if down {
        for (k, (rx, ry)) in [(10.0, 5.2), (8.0, 4.0), (6.0, 2.8)]
            .into_iter()
            .enumerate()
        {
            let d = 0.16 - 0.05 * k as f32;
            draw_ellipse(
                p.x,
                p.y + 2.5,
                rx,
                ry,
                0.0,
                Color::new(d, d * 0.7, d * 0.9, 1.0),
            );
        }
        draw_ellipse(
            p.x,
            p.y + 2.5,
            4.0,
            1.8,
            0.0,
            Color::new(0.0, 0.0, 0.0, 1.0),
        );
        // 테두리 빛: 숨 쉬듯.
        draw_ellipse_lines(
            p.x,
            p.y + 2.0,
            11.0,
            5.8,
            0.0,
            1.0,
            Color::new(1.0, 0.92, 0.62, 0.45 + 0.4 * pulse),
        );
        // 떨어지는 ⌄ 셋: 위에서 구멍 속으로, 들어갈수록 옅다.
        for k in 0..3 {
            let ph = (time * 0.9 + k as f32 / 3.0).fract();
            let y = p.y - 14.0 + ph * 16.0;
            let a = (1.0 - ph) * 0.9;
            let c = Color::new(1.0, 0.95, 0.75, a);
            let (x, y) = (p.x.round(), y.round());
            draw_rectangle(x - 3.0, y - 2.0, 2.0, 1.0, c);
            draw_rectangle(x + 2.0, y - 2.0, 2.0, 1.0, c);
            draw_rectangle(x - 2.0, y - 1.0, 2.0, 1.0, c);
            draw_rectangle(x + 1.0, y - 1.0, 2.0, 1.0, c);
            draw_rectangle(x - 1.0, y, 3.0, 1.0, c);
        }
    } else {
        draw_ellipse(
            p.x,
            p.y + 2.0,
            9.0,
            4.8,
            0.0,
            Color::new(0.95, 0.90, 0.62, 0.55 + 0.3 * pulse),
        );
        for k in 0..2 {
            let ph = (time * 0.8 + k as f32 * 0.5).fract();
            let y = p.y + 4.0 - ph * 16.0;
            let a = (1.0 - ph) * 0.9;
            let c = Color::new(1.0, 1.0, 0.85, a);
            let (x, y) = (p.x.round(), y.round());
            draw_rectangle(x - 1.0, y, 3.0, 1.0, c);
            draw_rectangle(x - 2.0, y + 1.0, 2.0, 1.0, c);
            draw_rectangle(x + 1.0, y + 1.0, 2.0, 1.0, c);
            draw_rectangle(x - 3.0, y + 2.0, 2.0, 1.0, c);
            draw_rectangle(x + 2.0, y + 2.0, 2.0, 1.0, c);
        }
    }
}

pub(super) fn draw_spring(hub: Option<&Texture2D>, sp: &world::Spring, time: f32) {
    let (x, y) = (sp.pos.x.round(), sp.pos.y.round() + 2.0);
    let live = if sp.drunk { 0.35 } else { 1.0 };
    // 바탕: `hub.png`의 샘 그림(시트 E6), 없으면 코드 그림(젖은 흙 + 돌 테두리 + 물). 물결과 반짝임은 어느 쪽이든 코드.
    if let Some(hub) = hub {
        art::draw_hub(hub, art::HUB_POOL, vec2(x, y + 12.0), WHITE);
    } else {
        draw_spring_base(x, y);
    }
    draw_spring_ripples(x, y, live, time);
}

fn draw_spring_base(x: f32, y: f32) {
    // 젖은 흙 + 돌 테두리.
    draw_ellipse(
        x,
        y + 1.0,
        22.0,
        12.0,
        0.0,
        Color::new(0.30, 0.24, 0.18, 1.0),
    );
    draw_ellipse(x, y, 20.0, 10.5, 0.0, Color::new(0.52, 0.50, 0.46, 1.0));
    for k in 0..9 {
        let ang = k as f32 / 9.0 * std::f32::consts::TAU + 0.3;
        let (sx, sy) = (x + ang.cos() * 19.0, y + ang.sin() * 9.5);
        let c = if k % 2 == 0 {
            Color::new(0.62, 0.60, 0.56, 1.0)
        } else {
            Color::new(0.42, 0.40, 0.38, 1.0)
        };
        draw_ellipse(sx.round(), sy.round(), 3.0, 2.0, 0.0, c);
    }
    // 물: 깊은 가운데 → 얕은 가장자리.
    draw_ellipse(x, y, 16.0, 8.0, 0.0, Color::new(0.22, 0.42, 0.52, 1.0));
    draw_ellipse(x, y, 12.0, 5.5, 0.0, Color::new(0.30, 0.58, 0.72, 1.0));
    draw_ellipse(
        x - 2.0,
        y - 1.0,
        6.0,
        2.2,
        0.0,
        Color::new(0.55, 0.80, 0.90, 1.0),
    );
}

fn draw_spring_ripples(x: f32, y: f32, live: f32, time: f32) {
    // 물결 고리: 가운데에서 퍼져 옅어진다.
    for k in 0..2 {
        let ph = (time * 0.45 + k as f32 * 0.5).fract();
        let a = (1.0 - ph) * 0.55 * live;
        draw_ellipse_lines(
            x,
            y,
            2.0 + ph * 13.0,
            1.0 + ph * 6.5,
            0.0,
            1.0,
            Color::new(0.80, 0.95, 1.0, a),
        );
    }
    // 떠다니는 반짝임.
    for k in 0..4 {
        let ph = (time * 0.6 + k as f32 * 0.25).fract();
        let ang = k as f32 * 1.7 + time * 0.3;
        let (sx, sy) = (x + ang.cos() * 8.0, y - 2.0 + ang.sin() * 3.0 - ph * 6.0);
        let a = (1.0 - ph) * 0.9 * live;
        draw_rectangle(
            sx.round(),
            sy.round(),
            1.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, a),
        );
    }
}

/// 보물 상자(던전 보물방). 열리면 뚜껑이 젖혀지고 안이 빈다.
/// 보물 상자. 새 그림(`props.png`, 0222)이 있으면 그 칸 + 닫힌 상자의 반짝, 없으면 코드 그림.
pub(super) fn draw_chest(tex: Option<&Texture2D>, r: Rect, opened: bool, time: f32) {
    if let Some(t) = tex {
        let feet = vec2(r.center().x, r.bottom() - 1.0);
        let frame = if opened {
            art::PROP_CHEST_OPEN
        } else {
            art::PROP_CHEST
        };
        art::draw_prop(t, frame, feet);
        if !opened && ((time * 2.0) as i32) % 2 == 0 {
            let (sx, sy) = ((feet.x + 5.0).round(), (feet.y - 15.0).round());
            draw_rectangle(sx, sy, 1.0, 3.0, WHITE);
            draw_rectangle(sx - 1.0, sy + 1.0, 3.0, 1.0, WHITE);
        }
        return;
    }
    let wood = Color::new(0.55, 0.36, 0.22, 1.0);
    let dark = Color::new(0.36, 0.22, 0.14, 1.0);
    let gold = Color::new(0.95, 0.80, 0.35, 1.0);
    let (x, y) = (r.x + 1.0, r.bottom() - 11.0);
    draw_rectangle(x - 1.0, y - 1.0, 16.0, 12.0, OUTLINE);
    draw_rectangle(x, y + 3.0, 14.0, 7.0, wood);
    draw_rectangle(x, y + 8.0, 14.0, 2.0, dark);
    if opened {
        draw_rectangle(x, y - 3.0, 14.0, 3.0, dark);
        draw_rectangle(
            x + 1.0,
            y + 3.0,
            12.0,
            2.0,
            Color::new(0.05, 0.03, 0.05, 1.0),
        );
    } else {
        draw_rectangle(x, y, 14.0, 3.0, wood);
        draw_rectangle(x + 6.0, y + 2.0, 2.0, 3.0, gold);
        if ((time * 2.0) as i32) % 2 == 0 {
            draw_rectangle(x + 11.0, y - 3.0, 1.0, 3.0, WHITE);
            draw_rectangle(x + 10.0, y - 2.0, 3.0, 1.0, WHITE);
        }
    }
}

/// 쉼터 모닥불: 돌 둘레 + 장작 + 흔들리는 불꽃 + 바닥 빛.
/// 모닥불의 돌만(불꽃·빛 없이): 그림자 패스용(0105). 그림 자리는 `draw_campfire_sunny`·`draw_campfire`와 같다.
/// 부술 수 있는 것(0175): 칸 하나(발 사각형 `r`) 위에 지대마다 다른 모양. 바닥 그림자 + 둥근 몸통 + 무늬.
/// 넷이 같은 표시를 나눠 쓴다(0205, 사장 "부술 수 있는 게 티가 안 난다"): 어두운 외곽선(바닥 장식이 아니라 물건),
/// 밝은 금(깨진다), 2.5초마다 반짝(움직임이 먼저 눈에 든다). 한 번 배우면 지대가 바뀌어도 알아본다.
/// 새 그림(`props.png`, 0222 → 0327 다섯 다 우리 그림)이 있으면 그 칸(외곽선·금·틈의 빛이 그림에 있다) + 반짝만 코드로.
pub(super) fn draw_breakable(
    tex: Option<&Texture2D>,
    b: crate::room::Breakable,
    r: Rect,
    time: f32,
) {
    let c = r.center();
    let (cx, foot) = (c.x.round(), (r.bottom() - 2.0).round());
    draw_ellipse(cx, foot + 1.0, 7.0, 2.5, 0.0, SHADOW_SOFT);
    let px = |x: f32, y: f32, col: Color| draw_rectangle(x, y, 1.0, 1.0, col);
    if let Some(t) = tex {
        art::draw_prop(t, prop_frame(b), vec2(cx, foot + 1.0));
    } else {
        draw_breakable_code(b, cx, foot, c, time);
    }
    // 반짝: 2.5초마다 0.25초, 자리마다 어긋나게. 몸통 왼쪽 위에 십자(새 그림은 더 커서 두 칸 위).
    let _ = px;
    break_glint(
        c,
        vec2(cx - 3.0, foot - if tex.is_some() { 12.0 } else { 8.0 }),
        time,
    );
}

/// 부술 수 있다는 약속(0205): 2.5초마다 0.25초 십자 반짝, `seed` 자리마다 어긋나게. 부술 것·흰 실 그물(0346)이 같이 쓴다.
pub(super) fn break_glint(seed: Vec2, at: Vec2, time: f32) {
    let ph = (time / 2.5 + (seed.x * 0.37 + seed.y * 0.61).fract()).fract();
    if ph >= 0.1 {
        return;
    }
    let a = 1.0 - (ph / 0.1 - 0.5).abs() * 2.0;
    let (gx, gy) = (at.x.round(), at.y.round());
    let px =
        |x: f32, y: f32, k: f32| draw_rectangle(x, y, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, a * k));
    px(gx, gy, 1.0);
    px(gx - 1.0, gy, 0.7);
    px(gx + 1.0, gy, 0.7);
    px(gx, gy - 1.0, 0.7);
    px(gx, gy + 1.0, 0.7);
}

/// 부술 수 있는 것의 `props.png` 칸.
fn prop_frame(b: crate::room::Breakable) -> u32 {
    use crate::room::Breakable;
    match b {
        Breakable::Mound => 0,
        Breakable::Gall => 1,
        Breakable::RockPile => 2,
        Breakable::SilkBall => 3,
        Breakable::RiverStone => art::PROP_RIVER_STONE,
        Breakable::Vine => art::PROP_VINE,
    }
}

/// 깨진 소품의 밑동(0327, 사장 2026-12-03 "잠깐동안 깨진 형태로 남아있어야"): 부순 자리에 그림의 아랫부분만
/// 기둥마다 높이를 달리해(들쭉날쭉한 깨진 자리) 조금 어둡게 남기고, 끝의 `WRECK_FADE`초에 기둥이 낮아지며 가라앉는다
/// — 반투명으로 옅게 하면 바닥색과 섞여 탁해진다(KB `guides/pixel-art-without-an-artist.md`). 바닥 높이라 정렬
/// 그리기 전에 — 배우가 그 위를 지나간다. 그림이 없으면(팩 없는 판) 그리지 않는다.
pub(super) fn draw_wrecks(art: &Art, w: &World) {
    let Some(tex) = art.props.as_ref() else {
        return;
    };
    let tint = Color::new(0.8, 0.76, 0.74, 1.0);
    for f in &w.juice.fx {
        let FxKind::Wreck { b } = f.kind else {
            continue;
        };
        let left = ((f.dur - f.time) / t::WRECK_FADE).clamp(0.0, 1.0);
        // `draw_breakable`과 같은 발 자리: 16칸 네모의 가운데 `pos`, 발 = 아래 변 - 2 + 1.
        let feet = vec2(f.pos.x.round(), (f.pos.y + 8.0 - 2.0).round() + 1.0);
        draw_ellipse(
            feet.x,
            feet.y,
            6.0,
            2.0,
            0.0,
            Color {
                a: SHADOW_SOFT.a * left,
                ..SHADOW_SOFT
            },
        );
        let seed = (f.pos.x * 0.37 + f.pos.y * 0.61) as u32;
        let (x0, y0) = (
            (feet.x - art::PROP_CELL / 2.0).round(),
            (feet.y - art::PROP_FOOT).round(),
        );
        let fx0 = prop_frame(b) as f32 * art::PROP_CELL;
        for col in 0..art::PROP_CELL as u32 {
            // 남는 높이 4~8px(발바닥 줄 위), 이웃 기둥끼리 이어지게 두 칸씩 같은 값.
            let h = 4.0 + (((col / 2 + seed).wrapping_mul(2654435761)) >> 30) as f32 * 4.0 / 3.0;
            let h = (h.round() * left).round();
            if h < 1.0 {
                continue;
            }
            let sy = art::PROP_FOOT + 1.0 - h;
            draw_texture_ex(
                tex,
                x0 + col as f32,
                y0 + sy,
                tint,
                DrawTextureParams {
                    source: Some(art::inset(Rect::new(fx0 + col as f32, sy, 1.0, h))),
                    ..Default::default()
                },
            );
        }
    }
}

/// 부술 수 있는 것의 코드 그림(새 그림이 없을 때): 몸통 + 금.
fn draw_breakable_code(b: crate::room::Breakable, cx: f32, foot: f32, c: Vec2, time: f32) {
    use crate::room::Breakable;
    let px = |x: f32, y: f32, col: Color| draw_rectangle(x, y, 1.0, 1.0, col);
    // 몸통 둘레 1px 외곽선: 몸통 타원을 한 px 크게 먼저 칠한다.
    let rim =
        |x: f32, y: f32, rx: f32, ry: f32| draw_ellipse(x, y, rx + 1.0, ry + 1.0, 0.0, OUTLINE);
    match b {
        Breakable::Mound => rim(cx, foot - 3.0, 6.5, 4.5),
        Breakable::Gall | Breakable::Vine => rim(cx, foot - 4.0, 5.7, 5.5),
        Breakable::RockPile | Breakable::RiverStone => {
            rim(cx - 3.0, foot - 2.0, 3.5, 2.5);
            rim(cx + 3.0, foot - 2.0, 3.5, 2.5);
            rim(cx, foot - 5.5, 3.5, 3.0);
        }
        Breakable::SilkBall => rim(cx, foot - 4.5, 5.5, 5.0),
    }
    match b {
        Breakable::Mound => {
            // 흙더미: 갈색 둔덕, 위는 밝고 아래는 어둡다. 조약돌 둘.
            let (lo, hi) = (
                Color::new(0.42, 0.30, 0.20, 1.0),
                Color::new(0.62, 0.47, 0.32, 1.0),
            );
            draw_ellipse(cx, foot - 3.0, 6.5, 4.5, 0.0, lo);
            draw_ellipse(cx - 0.5, foot - 4.5, 5.0, 3.0, 0.0, hi);
            px(cx - 3.0, foot - 2.0, Color::new(0.5, 0.48, 0.5, 1.0));
            px(cx + 2.0, foot - 5.0, Color::new(0.5, 0.48, 0.5, 1.0));
            px(cx + 1.0, foot - 1.0, lo);
        }
        Breakable::Gall | Breakable::Vine => {
            // 뿌리혹(덩굴 마개도 그림이 없으면 이 꼴): 불그죽죽한 혹, 어두운 뿌리 줄이 감겨 있다. 살짝 숨 쉰다.
            let k = 1.0 + 0.04 * (time * 2.0 + c.x * 0.1).sin();
            let (lo, hi) = (
                Color::new(0.40, 0.22, 0.18, 1.0),
                Color::new(0.58, 0.33, 0.26, 1.0),
            );
            draw_ellipse(cx, foot - 4.0, 5.5 * k, 5.5, 0.0, lo);
            draw_ellipse(cx - 1.0, foot - 5.0, 4.0 * k, 3.5, 0.0, hi);
            let root = Color::new(0.28, 0.16, 0.12, 1.0);
            draw_line(cx - 5.0, foot - 2.0, cx + 4.0, foot - 6.0, 1.0, root);
            draw_line(cx - 3.0, foot - 8.0, cx + 5.0, foot - 3.0, 1.0, root);
        }
        Breakable::RockPile | Breakable::RiverStone => {
            // 돌무더기: 회색 돌 셋을 쌓았다.
            let (lo, hi) = (
                Color::new(0.36, 0.33, 0.36, 1.0),
                Color::new(0.58, 0.55, 0.58, 1.0),
            );
            draw_ellipse(cx - 3.0, foot - 2.0, 3.5, 2.5, 0.0, lo);
            draw_ellipse(cx + 3.0, foot - 2.0, 3.5, 2.5, 0.0, lo);
            draw_ellipse(cx, foot - 5.5, 3.5, 3.0, 0.0, hi);
            px(cx - 4.0, foot - 3.0, hi);
            px(cx + 2.0, foot - 3.0, hi);
            px(cx - 1.0, foot - 7.0, WHITE);
        }
        Breakable::SilkBall => {
            // 실뭉치: 희끄무레한 공, 실 줄 몇 가닥. 보랏빛이 돈다.
            let (lo, hi) = (
                Color::new(0.72, 0.68, 0.80, 1.0),
                Color::new(0.92, 0.90, 0.98, 1.0),
            );
            draw_ellipse(cx, foot - 4.5, 5.5, 5.0, 0.0, lo);
            draw_ellipse(cx - 1.0, foot - 5.5, 4.0, 3.5, 0.0, hi);
            let thread = Color::new(0.60, 0.50, 0.75, 0.9);
            draw_line(cx - 5.0, foot - 5.0, cx + 5.0, foot - 4.0, 1.0, thread);
            draw_line(cx - 3.0, foot - 8.0, cx + 2.0, foot - 1.0, 1.0, thread);
            px(cx + 5.0, foot - 2.0, thread);
        }
    }
    // 금: 위에서 아래로 갈지자, 밝은 줄 + 오른쪽 그늘 한 점씩(갈라진 틈).
    let (lit, dark) = (
        Color::new(1.0, 0.95, 0.82, 0.95),
        Color::new(0.12, 0.08, 0.10, 0.75),
    );
    for (dx, dy) in [
        (1.0, -7.0),
        (0.0, -6.0),
        (1.0, -5.0),
        (2.0, -4.0),
        (1.0, -3.0),
    ] {
        px(cx + dx, foot + dy, lit);
        px(cx + dx + 1.0, foot + dy, dark);
    }
}

/// 곁방 보상 표지(0257, Hades의 문 보상): 지금 방의 문마다, 그 너머 방을 비우면 나오는 것을 문 안쪽 바닥에.
/// 물결·버티기 방(더 센 방)은 테가 겹이고 홈이 붉다. 비운 방·보상 없는 방은 표지가 없다.
fn draw_door_signs(w: &World) {
    use crate::dungeon::{Encounter, DIRS};
    let Some(d) = &w.adv.dungeon else { return };
    let here = w.adv.current_room;
    for at in d.group(here) {
        let Some(room) = d.room(at) else { continue };
        for (k, (dx, dy)) in DIRS.iter().enumerate() {
            if !room.links[k] || room.hall.to(k) {
                continue;
            }
            let Some(next) = d.room((at.0 + dx, at.1 + dy)) else {
                continue;
            };
            let Some(b) = next.bounty.filter(|_| !next.cleared) else {
                continue;
            };
            // 문턱에서 방 안쪽으로 조금 들어온 바닥(문이 어디에 났든 그 문 앞, 0317).
            let p = room.door_pos(k)
                + match k {
                    0 => vec2(0.0, 10.0),
                    1 => vec2(-18.0, 0.0),
                    2 => vec2(0.0, -14.0),
                    _ => vec2(18.0, 0.0),
                };
            let hard = matches!(next.encounter, Encounter::Waves | Encounter::Hold);
            draw_floor_sign(p.round(), b, hard, w.time);
        }
    }
}

/// 바닥에 새긴 표지(0259, 사장 "아이템처럼 보이면 안 되고 바닥에 새겨진 것처럼"): 줍는 것의 문법(빛 자리·고리·별·떠다님,
/// `draw_pickup_mark`)을 하나도 쓰지 않는다. 납작한 타원 테를 바닥보다 어두운 홈으로 파고, 가운데 그림은 홈에 색 흙을 메운 것처럼
/// (0263, 사장 "잘 구분이 안 됨" — 색 없는 홈은 종류가 안 갈렸다): 씨앗 초록·반딧불 노랑(숨 쉬듯 밝아짐)·산딸기 빨강·상자 금빛.
/// 홈 아래 가장자리에만 옅은 빛 한 줄. 센 방은 바깥 테가 하나 더(점선)이고 붉다(0257의 붉은 테). 움직이지 않는다.
/// 곁방 보상의 그림(바닥 표지·지도가 같이 쓴다, 0315): 씨앗 둘 · 반딧불 · 산딸기 · 상자.
pub(super) fn bounty_glyph(b: crate::dungeon::Bounty) -> &'static [&'static str] {
    use crate::dungeon::Bounty;
    match b {
        Bounty::Seeds => &["..#...#..", ".###.###.", ".###.###.", "..#...#.."],
        Bounty::Glowbugs => &["#.....#", ".#.#.#.", "..###..", ".#.#.#.", "#.....#"],
        Bounty::Berry => &["...#...", "..###..", ".#####.", ".#####.", "..###.."],
        Bounty::Gift => &["#######", "#######", "#..#..#", "#######"],
    }
}

pub(super) fn draw_floor_sign(p: Vec2, b: crate::dungeon::Bounty, hard: bool, time: f32) {
    use crate::dungeon::Bounty;
    let glyph = bounty_glyph(b);
    let inlay = match b {
        Bounty::Seeds => Color::new(0.50, 0.82, 0.36, 0.85),
        Bounty::Glowbugs => {
            let k = 0.75 + 0.25 * (time * 2.2).sin();
            Color::new(1.0, 0.92 * k + 0.05, 0.45 * k, 0.9)
        }
        Bounty::Berry => Color::new(0.92, 0.30, 0.38, 0.85),
        Bounty::Gift => Color::new(0.96, 0.74, 0.32, 0.85),
    };
    let mut ring: Vec<(i32, i32)> = vec![];
    // 테: 가로 11·세로 7의 타원(3/4 탑다운이라 바닥의 원이 납작하다).
    let oval = |ring: &mut Vec<(i32, i32)>, rx: f32, ry: f32, dash: bool| {
        for y in -(ry as i32) - 1..=(ry as i32) + 1 {
            for x in -(rx as i32) - 1..=(rx as i32) + 1 {
                let d = (x as f32 / rx).powi(2) + (y as f32 / ry).powi(2);
                if (0.82..=1.18).contains(&d) && (!dash || (x + y).rem_euclid(3) != 0) {
                    ring.push((x, y));
                }
            }
        }
    };
    oval(&mut ring, 11.0, 7.0, false);
    let mut outer = vec![];
    if hard {
        oval(&mut outer, 14.0, 9.0, true);
    }
    let mut fill: Vec<(i32, i32)> = vec![];
    let gh = glyph.len() as i32;
    for (j, row) in glyph.iter().enumerate() {
        let gw = row.len() as i32;
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                fill.push((i as i32 - gw / 2, j as i32 - gh / 2));
            }
        }
    }
    let groove = Color::new(0.0, 0.0, 0.0, 0.42);
    let red = Color::new(0.55, 0.06, 0.06, 0.6);
    let lip = Color::new(1.0, 0.94, 0.82, 0.16);
    let px = |x: i32, y: i32, c: Color| draw_rectangle(p.x + x as f32, p.y + y as f32, 1.0, 1.0, c);
    let all: Vec<(i32, i32)> = ring.iter().chain(&outer).chain(&fill).copied().collect();
    for &(x, y) in &ring {
        px(x, y, if hard { red } else { groove });
    }
    for &(x, y) in &outer {
        px(x, y, red);
    }
    // 메운 그림: 테두리 한 줄은 홈(어둡게), 속은 색 흙.
    for &(x, y) in &fill {
        let edge = [(0, -1), (-1, 0), (1, 0)]
            .iter()
            .any(|(dx, dy)| !fill.contains(&(x + dx, y + dy)));
        px(x, y, groove);
        if !edge || fill.len() < 16 {
            px(x, y, inlay);
        } else {
            px(
                x,
                y,
                Color::new(inlay.r * 0.7, inlay.g * 0.7, inlay.b * 0.7, inlay.a),
            );
        }
    }
    for &(x, y) in &all {
        if !all.contains(&(x, y + 1)) {
            px(x, y + 1, lip);
        }
    }
}

/// 산딸기(0178): 작은 알(드루플렛)이 모인 송이 + 초록 꽃받침. `x`·`y`는 송이 가운데, `s`는 픽셀 크기(HUD는 배율),
/// `dim`은 흐리게(가방이 비었을 때). 바닥 아이템과 가방 칸이 같은 그림을 쓴다.
pub(super) fn draw_berry(x: f32, y: f32, s: f32, dim: f32) {
    draw_berry_a(x, y, s, dim, 1.0)
}

/// 불투명도 `a`까지(HUD 퀵 슬롯이 옅어질 때, 0327). 받은 그림이 없을 때의 코드 그림은 늘 불투명.
pub(super) fn draw_berry_a(x: f32, y: f32, s: f32, dim: f32, a: f32) {
    // 받은 그림(`loot.png`, 사장 2026-11-30)이 있으면 그것을, 없으면 아래 코드 그림.
    if art::draw_loot_art(
        art::LOOT_BERRY,
        vec2(x + 0.5 * s, y),
        s,
        Color::new(dim, dim, dim, a),
        false,
    ) {
        return;
    }
    // 9×10 비트맵. O 테두리, r 빨강, R 밝은 알, d 어두운 틈, g 꽃받침, G 밝은 잎, k 꼭지.
    const ROWS: [&str; 10] = [
        "...OkO...",
        ".OGgGgGO.",
        ".OrRrRrO.",
        "ORrRrRrRO",
        "OrRrRrRrO",
        "ORrRrRrRO",
        ".OrdrdrO.",
        ".OdrRrdO.",
        "..OdrdO..",
        "...OOO...",
    ];
    let col = |ch: u8| -> Option<Color> {
        let c = match ch {
            b'O' => OUTLINE,
            b'r' => Color::new(0.86 * dim, 0.22 * dim, 0.34 * dim, 1.0),
            b'R' => Color::new(1.0 * dim, 0.48 * dim, 0.56 * dim, 1.0),
            b'd' => Color::new(0.58 * dim, 0.10 * dim, 0.24 * dim, 1.0),
            b'g' => Color::new(0.36 * dim, 0.62 * dim, 0.28 * dim, 1.0),
            b'G' => Color::new(0.55 * dim, 0.80 * dim, 0.40 * dim, 1.0),
            b'k' => Color::new(0.42 * dim, 0.30 * dim, 0.20 * dim, 1.0),
            _ => return None,
        };
        Some(c)
    };
    let (x0, y0) = (x - 4.0 * s, y - 5.0 * s);
    for (j, row) in ROWS.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if let Some(c) = col(ch) {
                draw_rectangle(x0 + i as f32 * s, y0 + j as f32 * s, s, s, c);
            }
        }
    }
}

pub(super) fn draw_campfire_stones(sunny: Option<&art::Sunny>, r: Rect) {
    if let Some(sunny) = sunny {
        let c = vec2(r.center().x, r.bottom() - 4.0);
        crate::sunny::draw_at_foot(
            &sunny.sheet,
            crate::sunny::FIRE_PIT,
            c + vec2(0.0, 6.0),
            WHITE,
        );
        return;
    }
    let c = vec2(r.center().x, r.bottom() - 5.0);
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        let p = c + vec2(a.cos() * 7.0, a.sin() * 3.0);
        draw_rectangle((p.x - 1.5).round(), (p.y - 1.0).round(), 3.0, 2.0, OUTLINE);
    }
}

pub(super) fn draw_campfire(r: Rect, time: f32) {
    let c = vec2(r.center().x, r.bottom() - 5.0);
    let flick = (time * 9.0).sin() * 0.5 + (time * 13.7).sin() * 0.5;
    draw_circle(
        c.x,
        c.y - 2.0,
        22.0 + flick,
        Color::new(1.0, 0.65, 0.3, 0.07),
    );
    draw_circle(
        c.x,
        c.y - 2.0,
        13.0 + flick * 0.5,
        Color::new(1.0, 0.7, 0.35, 0.08),
    );
    let stone = Color::new(0.45, 0.42, 0.44, 1.0);
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        let p = c + vec2(a.cos() * 7.0, a.sin() * 3.0);
        draw_rectangle((p.x - 1.5).round(), (p.y - 1.0).round(), 3.0, 2.0, OUTLINE);
        draw_rectangle((p.x - 1.0).round(), (p.y - 1.0).round(), 2.0, 1.0, stone);
    }
    let wood = Color::new(0.45, 0.30, 0.20, 1.0);
    draw_line(c.x - 5.0, c.y + 1.0, c.x + 5.0, c.y - 2.0, 2.0, wood);
    draw_line(c.x - 5.0, c.y - 2.0, c.x + 5.0, c.y + 1.0, 2.0, wood);
    let h = 7.0 + flick * 1.5;
    draw_triangle(
        vec2(c.x - 4.0, c.y - 1.0),
        vec2(c.x + 4.0, c.y - 1.0),
        vec2(c.x + flick, c.y - h - 3.0),
        Color::new(0.95, 0.45, 0.2, 1.0),
    );
    draw_triangle(
        vec2(c.x - 2.5, c.y - 1.0),
        vec2(c.x + 2.5, c.y - 1.0),
        vec2(c.x + flick * 0.5, c.y - h),
        Color::new(1.0, 0.85, 0.35, 1.0),
    );
    // 불티
    for k in 0..3 {
        let ph = (time * 0.9 + k as f32 * 0.33).fract();
        let x = c.x + ((k as f32 * 2.1 + time * 2.0).sin() * 4.0);
        draw_rectangle(
            x.round(),
            (c.y - 8.0 - ph * 16.0).round(),
            1.0,
            1.0,
            Color::new(1.0, 0.8, 0.4, 1.0 - ph),
        );
    }
}

/// 모닥불, 팩 그림판(0066): 돌 두른 자리 + 불꽃 4칸 + 따뜻한 빛·불티(직접).
/// 새 화덕 그림(0224 A)이 있으면 팩 돌 자리 대신 그것을(불꽃·빛·불티는 그대로).
pub(super) fn draw_campfire_sunny(sunny: &art::Sunny, hub: Option<&Texture2D>, r: Rect, time: f32) {
    let c = vec2(r.center().x, r.bottom() - 4.0);
    let flick = (time * 9.0).sin() * 0.5 + (time * 13.7).sin() * 0.5;
    draw_circle(
        c.x,
        c.y - 4.0,
        24.0 + flick,
        Color::new(1.0, 0.65, 0.3, 0.07),
    );
    draw_circle(
        c.x,
        c.y - 4.0,
        14.0 + flick * 0.5,
        Color::new(1.0, 0.7, 0.35, 0.08),
    );
    match hub {
        Some(h) => art::draw_hub(h, art::HUB_FIREPIT, c + vec2(0.0, 6.0), WHITE),
        None => crate::sunny::draw_at_foot(
            &sunny.sheet,
            crate::sunny::FIRE_PIT,
            c + vec2(0.0, 6.0),
            WHITE,
        ),
    }
    let (fw, fh) = crate::sunny::FIRE_FRAME;
    let f = ((time * 8.0) as u32 % 4) as f32;
    draw_texture_ex(
        &sunny.fire,
        (c.x - fw / 2.0).round(),
        (c.y - fh + 1.0).round(),
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(f * fw, 0.0, fw, fh)),
            ..Default::default()
        },
    );
    for k in 0..3 {
        let ph = (time * 0.9 + k as f32 * 0.33).fract();
        let x = c.x + ((k as f32 * 2.1 + time * 2.0).sin() * 4.0);
        draw_rectangle(
            x.round(),
            (c.y - 10.0 - ph * 16.0).round(),
            1.0,
            1.0,
            Color::new(1.0, 0.8, 0.4, 1.0 - ph),
        );
    }
}

/// 포포의 가게 좌판: 나무 상자 + 줄무늬 차양 + 산딸기·지렁이 단지.
pub(super) fn draw_stall(r: Rect) {
    let wood = Color::new(0.55, 0.36, 0.22, 1.0);
    let dark = Color::new(0.36, 0.22, 0.14, 1.0);
    let (x, y) = (r.x, r.bottom() - 12.0);
    draw_rectangle(x - 1.0, y - 1.0, 18.0, 13.0, OUTLINE);
    draw_rectangle(x, y, 16.0, 11.0, wood);
    draw_rectangle(x, y + 8.0, 16.0, 3.0, dark);
    // 차양(위로 솟은 막대 둘 + 줄무늬 천)
    draw_rectangle(x, y - 14.0, 1.0, 14.0, dark);
    draw_rectangle(x + 15.0, y - 14.0, 1.0, 14.0, dark);
    for k in 0..4 {
        let c = if k % 2 == 0 {
            Color::new(0.85, 0.35, 0.35, 1.0)
        } else {
            Color::new(0.95, 0.88, 0.75, 1.0)
        };
        draw_rectangle(x - 1.0 + k as f32 * 4.5, y - 17.0, 4.5, 4.0, c);
    }
    draw_rectangle(x - 1.0, y - 13.0, 18.0, 1.0, OUTLINE);
    // 물건
    draw_circle(x + 4.0, y - 1.0, 2.0, world::BERRY);
    draw_circle(x + 7.0, y - 1.0, 2.0, world::BERRY);
    draw_rectangle(x + 10.0, y - 3.0, 4.0, 3.0, world::SEED);
}

/// 가게(팩 장터 가판, 0077): 판대 위에 산딸기·씨앗 자루는 직접 올린다(무엇을 파는지 보이게).
pub(super) fn draw_stall_sunny(sunny: &art::Sunny, r: Rect) {
    use crate::sunny as sn;
    let foot = vec2((r.center().x).round(), r.bottom().round());
    draw_ellipse(foot.x, foot.y - 1.0, 13.0, 3.0, 0.0, SHADOW_SOFT);
    sn::draw_at_foot(&sunny.sheet, sn::STALL, foot, WHITE);
    let top = foot.y - sn::STALL.3 as f32 + sn::STALL_COUNTER;
    let x = foot.x - 7.0;
    draw_circle(x + 3.0, top - 1.0, 2.0, world::BERRY);
    draw_circle(x + 6.0, top - 1.0, 2.0, world::BERRY);
    draw_rectangle(x + 10.0, top - 4.0, 4.0, 4.0, OUTLINE);
    draw_rectangle(x + 10.5, top - 3.5, 3.0, 3.5, world::SEED);
}

/// 빈 자리(0046): 새 통나무 자리 그림(0224 A) + 꽃잎. 꽃잎 규칙은 `draw_seat`와 같다.
pub(super) fn draw_seat_hub(hub: &Texture2D, r: Rect, petals: u8) {
    let foot = vec2((r.center().x).round(), r.bottom().round() + 1.0);
    draw_ellipse(foot.x, foot.y - 1.0, 10.0, 2.0, 0.0, SHADOW_SOFT);
    art::draw_hub(hub, art::HUB_LOG, foot, WHITE);
    let (x, y) = (foot.x - 7.0, foot.y - 13.0);
    seat_petals(x, y, petals);
}

/// 빈 자리(0046): 팩 그루터기 + 꽃잎. 꽃잎 규칙은 `draw_seat`와 같다.
pub(super) fn draw_seat_sunny(sunny: &art::Sunny, r: Rect, petals: u8) {
    use crate::sunny as sn;
    let foot = vec2((r.center().x).round(), r.bottom().round());
    draw_ellipse(foot.x, foot.y - 1.0, 8.0, 2.0, 0.0, SHADOW_SOFT);
    sn::draw_at_foot(&sunny.sheet, sn::STUMPS[1], foot, WHITE);
    let (x, y) = (foot.x - 7.0, foot.y - 12.0);
    seat_petals(x, y, petals);
}

/// 실 고리(0055): 막대 둘에 걸린 흰 실 고리(실뜨기 모양 하나). 둥실 떠오르며 보랏빛으로 숨 쉰다.
/// 막대는 `hub.png`의 그림(흰 실을 묶은 막대, 시트 E4)을 둘 세우고, 그 사이에 뜬 실뜨기와 빛은 코드 — 그림이 없으면 막대도 코드.
pub(super) fn draw_dream_loop(hub: Option<&Texture2D>, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round());
    // 막대 둘: (실이 묶이는 꼭대기 x, y)와 실뜨기가 뜨는 높이.
    let (half, top, mid) = match hub {
        Some(hub) => {
            for dx in [-9.0, 9.0] {
                art::draw_hub(hub, art::HUB_LOOP, vec2(x + dx, y + 4.0), WHITE);
            }
            (
                9.0 + art::HUB_LOOP_TOP.x,
                y + 4.0 + art::HUB_LOOP_TOP.y,
                15.0,
            )
        }
        None => {
            for dx in [-7.0, 7.0] {
                draw_rectangle(x + dx - 1.0, y - 14.0, 2.0, 18.0, OUTLINE);
                draw_rectangle(
                    x + dx - 0.5,
                    y - 13.0,
                    1.0,
                    16.0,
                    Color::new(0.55, 0.40, 0.30, 1.0),
                );
            }
            (7.0, y - 13.0, 12.0)
        }
    };
    let bob = ((time * 1.6).sin() * 1.5).round();
    let glow = 0.35 + 0.25 * (time * 2.2).sin().abs();
    if !shadow_pass() {
        draw_circle(
            x,
            y - mid + bob,
            9.0,
            Color::new(0.72, 0.62, 0.95, glow * 0.35),
        );
    }
    // 실뜨기 마름모 + 가로줄
    let c = Color::new(0.95, 0.93, 1.0, 1.0);
    let (cx, cy) = (x, y - mid + bob);
    let pts = [
        vec2(cx - 6.0, cy),
        vec2(cx, cy - 5.0),
        vec2(cx + 6.0, cy),
        vec2(cx, cy + 5.0),
    ];
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, 1.0, c);
    }
    draw_line(
        cx - 6.0,
        cy,
        cx + 6.0,
        cy,
        1.0,
        Color::new(0.80, 0.72, 1.0, 1.0),
    );
    draw_line(x - half, top, cx - 6.0, cy, 1.0, c);
    draw_line(x + half, top, cx + 6.0, cy, 1.0, c);
    // 떠오르는 빛 알갱이
    for k in (0..2).filter(|_| !shadow_pass()) {
        let ph = (time * 0.7 + k as f32 * 0.5).fract();
        draw_rectangle(
            (cx - 3.0 + k as f32 * 6.0).round(),
            (cy - 4.0 - ph * 10.0).round(),
            1.0,
            1.0,
            Color::new(0.85, 0.80, 1.0, 1.0 - ph),
        );
    }
}

/// 마을 물웅덩이(0048): 파란 타원 + 떠다니는 반짝임 둘.
pub(super) fn draw_puddle(hub: Option<&Texture2D>, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round() + 3.0);
    if let Some(hub) = hub {
        art::draw_hub(hub, art::HUB_PUDDLE, vec2(x, y + 5.0), WHITE);
    } else {
        draw_ellipse(x, y, 11.0, 5.0, 0.0, Color::new(0.20, 0.30, 0.28, 1.0));
        draw_ellipse(x, y, 10.0, 4.0, 0.0, Color::new(0.38, 0.62, 0.78, 1.0));
        draw_ellipse(
            x - 2.0,
            y - 1.0,
            5.0,
            1.5,
            0.0,
            Color::new(0.62, 0.82, 0.92, 1.0),
        );
    }
    for k in 0..2 {
        let ph = (time * 0.7 + k as f32 * 0.5).fract();
        let c = Color::new(1.0, 1.0, 1.0, 0.8 * (1.0 - ph));
        draw_rectangle(
            (x - 5.0 + k as f32 * 7.0 + ph * 3.0).round(),
            y - 1.0 + k as f32,
            1.0,
            1.0,
            c,
        );
    }
}

/// 다시 솟는 샘(0275 P5): 물웅덩이 바탕에 가운데서 물이 솟아 고리가 퍼지고, 물방울이 튀며, 둘레에 젖은 이끼 테.
pub(super) fn draw_village_spring(hub: Option<&Texture2D>, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round() + 3.0);
    if let Some(hub) = hub {
        art::draw_hub(hub, art::HUB_SPRING, vec2(x, y + 7.0), WHITE);
    } else {
        draw_ellipse(
            x,
            y + 1.0,
            13.0,
            6.0,
            0.0,
            Color::new(0.24, 0.42, 0.34, 1.0),
        );
        draw_puddle(None, at, time);
    }
    // 솟는 자리: 밝은 둥근 물 + 퍼지는 고리 둘.
    let bob = (time * 5.0).sin() * 0.5;
    draw_ellipse(
        x,
        y - 0.5,
        3.0 + bob,
        1.4,
        0.0,
        Color::new(0.78, 0.92, 0.98, 1.0),
    );
    for k in 0..2 {
        let ph = (time * 0.9 + k as f32 * 0.5).fract();
        draw_ellipse_lines(
            x,
            y,
            2.0 + ph * 8.0,
            1.0 + ph * 3.5,
            0.0,
            1.0,
            Color::new(0.86, 0.96, 1.0, 0.7 * (1.0 - ph)),
        );
    }
    // 튀는 물방울 셋(포물선).
    for k in 0..3 {
        let ph = (time * 1.3 + k as f32 * 0.33).fract();
        let side = [-1.0, 0.3, 1.0][k];
        let dx = side * ph * 5.0;
        let dy = -6.0 * 4.0 * ph * (1.0 - ph);
        draw_rectangle(
            (x + dx).round(),
            (y - 1.0 + dy).round(),
            1.0,
            1.0,
            Color::new(0.90, 0.98, 1.0, 1.0 - ph * 0.6),
        );
    }
}

/// 빈 자리(모모를 기다리는 그루터기). 꽃잎 셋 가운데 모모를 이긴 만큼 분홍(0046).
pub(super) fn draw_seat(r: Rect, petals: u8) {
    let bark = Color::new(0.42, 0.28, 0.20, 1.0);
    let ring = Color::new(0.75, 0.58, 0.40, 1.0);
    let (x, y) = (r.x + 1.0, r.bottom() - 9.0);
    draw_rectangle(x - 1.0, y - 1.0, 16.0, 10.0, OUTLINE);
    draw_rectangle(x, y + 2.0, 14.0, 6.0, bark);
    draw_ellipse(x + 7.0, y + 2.0, 7.0, 2.5, 0.0, ring);
    draw_ellipse_lines(x + 7.0, y + 2.0, 4.0, 1.2, 0.0, 1.0, bark);
    seat_petals(x, y, petals);
}

/// 의자 위 꽃잎 셋: 모모를 이긴 만큼 분홍, 처음엔 시든 것 하나만.
pub(super) fn seat_petals(x: f32, y: f32, petals: u8) {
    let wilted = Color::new(0.69, 0.50, 0.55, 1.0);
    let pink = Color::new(1.0, 0.66, 0.77, 1.0);
    for (i, dx) in [10.0, 3.0, 7.0].into_iter().enumerate() {
        // 처음엔 시든 꽃잎 하나만 떨어져 있다(seat_1).
        if petals == 0 && i > 0 {
            break;
        }
        let c = if (i as u8) < petals { pink } else { wilted };
        draw_rectangle(x + dx, y + 1.0 + (i % 2) as f32, 2.0, 1.0, c);
    }
}

/// 큰 나무 밑동의 빛(0061), 나무 뒤: 은은한 빛 웅덩이와, 밑동에서 퍼져 나가는 밝은 고리.
pub(super) fn draw_tree_glow(base: Vec2, time: f32) {
    let warm = Color::new(1.0, 0.95, 0.55, 1.0);
    let k = 0.5 + 0.5 * (time * 2.5).sin();
    for (r, a) in [(26.0, 0.14), (16.0, 0.22)] {
        draw_ellipse(
            base.x,
            base.y,
            r + k * 3.0,
            (r + k * 3.0) * 0.4,
            0.0,
            Color::new(warm.r, warm.g, warm.b, a),
        );
    }
    // 고리 둘이 엇갈려 퍼진다(풀밭 초록 위에서도 선으로 읽힌다).
    for off in [0.0, 0.5] {
        let ph = (time * 0.7 + off).fract();
        let r = 8.0 + ph * 26.0;
        let a = (1.0 - ph) * 0.9;
        draw_ellipse_lines(
            base.x,
            base.y,
            r,
            r * 0.4,
            0.0,
            1.0,
            Color::new(1.0, 1.0, 0.7, a),
        );
    }
}

/// 큰 나무 밑동의 빛 알갱이(0061), 나무 앞: 줄기를 따라 떠오른다.
pub(super) fn draw_tree_motes(base: Vec2, time: f32) {
    for i in 0..10 {
        let ph = (time * 0.55 + i as f32 / 10.0).fract();
        let x = base.x + ((i as f32 * 2.4 + time * 1.3).sin()) * 16.0;
        let y = base.y + 2.0 - ph * 44.0;
        let a = (1.0 - ph).min(ph * 4.0);
        let sz = if i % 3 == 0 { 2.0 } else { 1.0 };
        draw_rectangle(x.round(), y.round(), sz, sz, Color::new(0.95, 1.0, 0.6, a));
    }
}

/// 큰 나무(마을), 팩 그림판(0065): 우리 줄기·뿌리 위에 Sunnyside 둥근 나무의 잎을 무더기로 쌓는다.
/// 잎 무더기 수 = 잎 단계(1 → 3, 2 → 7, 3 → 10, 4 → 12). 3부터 꽃. 무더기마다 흔들림이 어긋난다.
pub(super) fn draw_great_tree_sunny(sunny: &art::Sunny, at: Vec2, growth: u8, time: f32) {
    let bark = Color::new(0.45, 0.29, 0.22, 1.0);
    let bark_hi = Color::new(0.58, 0.39, 0.28, 1.0);
    let bark_lo = Color::new(0.32, 0.20, 0.17, 1.0);
    let (x, base) = (at.x.round(), at.y + 8.0);
    // 뿌리: 벼랑 위로 뻗는 굵은 뿌리 넷(바닥에 깔려 그림자 패스에서는 뺀다).
    for (dx, dy) in [(-30.0, 4.0), (-14.0, 6.0), (14.0, 6.0), (30.0, 4.0)]
        .into_iter()
        .filter(|_| !shadow_pass())
    {
        draw_line(x + dx * 0.3, base - 4.0, x + dx, base + dy, 6.0, OUTLINE);
        draw_line(x + dx * 0.3, base - 4.0, x + dx, base + dy, 4.0, bark);
        draw_line(
            x + dx * 0.3,
            base - 5.0,
            x + dx * 0.9,
            base + dy - 1.0,
            1.0,
            bark_hi,
        );
    }
    // 줄기: 아래가 넓다.
    // 마을 지도에서 큰 나무는 위쪽 가장자리 가까이 선다: 잎 꼭대기가 밑동 위 60px 안에 들어와야 화면에 다 보인다.
    let top = base - 22.0;
    draw_triangle(
        vec2(x - 16.0, base),
        vec2(x + 16.0, base),
        vec2(x, base - 12.0),
        OUTLINE,
    );
    draw_rectangle(x - 13.0, top, 26.0, base - top, OUTLINE);
    draw_rectangle(x - 12.0, top, 24.0, base - top, bark);
    draw_rectangle(x - 12.0, top, 5.0, base - top, bark_hi);
    draw_rectangle(x + 7.0, top, 5.0, base - top, bark_lo);
    for k in 0..2 {
        let yy = top + 8.0 + k as f32 * 6.0;
        draw_rectangle(x - 4.0 + (k % 2) as f32 * 6.0, yy, 1.0, 5.0, bark_lo);
    }
    // 잎 무더기(뒤 → 앞). (가운데에서 x, 잎 아래 끝의 줄기 꼭대기 기준 y, 나오는 단계)
    let crowns: [(f32, f32, u8); 12] = [
        (-12.0, -16.0, 4),
        (12.0, -17.0, 4),
        (-26.0, -8.0, 3),
        (0.0, -9.0, 3),
        (26.0, -8.0, 3),
        (-38.0, 1.0, 2),
        (-13.0, 0.0, 2),
        (13.0, 0.0, 2),
        (38.0, 1.0, 2),
        (-25.0, 8.0, 1),
        (0.0, 7.0, 1),
        (25.0, 8.0, 1),
    ];
    let (tw, _) = art::SUNNY_TREE;
    for (i, (dx, dy, need)) in crowns.iter().enumerate() {
        if growth < *need {
            continue;
        }
        let f = ((time * 2.5 + i as f32 * 0.37) as u32 % 4) as f32;
        let (cx, cy) = (
            (x + dx - tw / 2.0).round(),
            (top + dy - art::SUNNY_CROWN_H).round(),
        );
        draw_texture_ex(
            &sunny.tree,
            cx,
            cy,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(f * tw, 0.0, tw, art::SUNNY_CROWN_H)),
                ..Default::default()
            },
        );
        if growth >= 3 && i % 2 == 0 {
            // 꽃(분홍 셋, 직접 찍음).
            for (bx, by) in [(10.0, 6.0), (19.0, 10.0), (14.0, 14.0)] {
                draw_rectangle(cx + bx, cy + by, 2.0, 2.0, Color::new(1.0, 0.76, 0.84, 1.0));
                draw_rectangle(cx + bx, cy + by, 1.0, 1.0, WHITE);
            }
        }
    }
}

/// 큰 나무(마을, 0045): 벼랑 위로 솟은 줄기와 뿌리. 잎은 깬 횟수만큼 돌아온다(0 = 마른 잎 몇 장, 3부터 꽃).
pub(super) fn draw_great_tree(at: Vec2, growth: u8, time: f32) {
    let bark = Color::new(0.40, 0.27, 0.21, 1.0);
    let bark_hi = Color::new(0.52, 0.37, 0.27, 1.0);
    let (x, base) = (at.x.round(), at.y + 8.0);
    // 뿌리(바닥에 깔려 그림자 패스에서는 뺀다)
    for (dx, len) in [(-26.0, 18.0), (-12.0, 10.0), (12.0, 10.0), (26.0, 18.0)]
        .into_iter()
        .filter(|_| !shadow_pass())
    {
        draw_line(
            x + dx * 0.4,
            base - 2.0,
            x + dx,
            base + len * 0.2,
            4.0,
            OUTLINE,
        );
        draw_line(
            x + dx * 0.4,
            base - 2.0,
            x + dx,
            base + len * 0.2,
            2.0,
            bark,
        );
    }
    // 줄기
    let top = base - 44.0;
    draw_rectangle(x - 13.0, top, 26.0, base - top, OUTLINE);
    draw_rectangle(x - 12.0, top, 24.0, base - top, bark);
    draw_rectangle(x - 9.0, top, 4.0, base - top, bark_hi);
    for k in 0..3 {
        draw_rectangle(
            x - 3.0 + k as f32 * 5.0,
            top + 6.0 + k as f32 * 9.0,
            1.0,
            10.0,
            OUTLINE,
        );
    }
    // 잎·꽃: 단계마다 더 많이(위치는 고정된 표에서)
    let spots: [(f32, f32); 15] = [
        (-30.0, -4.0),
        (28.0, -6.0),
        (0.0, -12.0),
        (-16.0, -14.0),
        (16.0, -16.0),
        (-40.0, 4.0),
        (40.0, 2.0),
        (-8.0, -22.0),
        (8.0, -24.0),
        (-26.0, -18.0),
        (26.0, -20.0),
        (0.0, -30.0),
        (-36.0, -10.0),
        (36.0, -12.0),
        (-14.0, -30.0),
    ];
    let n = (3 + growth as usize * 3).min(spots.len());
    for (i, (dx, dy)) in spots.iter().take(n).enumerate() {
        let sway = ((time * 1.2 + i as f32).sin() * 1.0).round();
        let (cx, cy) = (x + dx + sway, top + dy);
        let r = if growth == 0 { 3.0 } else { 7.0 };
        let leaf = if growth == 0 {
            Color::new(0.62, 0.48, 0.30, 1.0)
        } else {
            Color::new(0.36 + 0.03 * (i % 3) as f32, 0.58, 0.32, 1.0)
        };
        draw_circle(cx, cy, r + 1.0, OUTLINE);
        draw_circle(cx, cy, r, leaf);
        if growth >= 3 && i % 2 == 0 {
            draw_circle(cx + 2.0, cy - 2.0, 2.0, Color::new(1.0, 0.78, 0.84, 1.0));
        }
    }
}

/// 마을 꾸미기(0045): 0 꽃밭, 1 반딧불 등, 2 빛나는 버섯, 3 통나무 의자, 4 바람종, 5 깃발 줄.
/// 마을 꾸미기, 팩 그림판(0066): 0 꽃밭 = 열매·꽃 덤불 + 들꽃, 2 빛나는 버섯 = 파란 버섯 셋(움직임).
/// 돌 우물 위를 천천히 떠도는 반딧불(0269 2.9 A): 맡긴 반딧불 단계 `glow`(0..4)마다 둘씩, 빛은 숨 쉬듯.
/// 한 점짜리는 풀밭 위에서 안 보였다(사장 2026-11-27 "우물에 불빛 안 보임") — 두 점 몸에 둥근 빛을 두르고 더 넓게 돈다.
pub(super) fn draw_well_fireflies(at: Vec2, time: f32, glow: u8) {
    let n = glow.min(4) as usize * 2;
    for k in 0..n {
        let ph = k as f32 * 2.399;
        let a = time * (0.35 + 0.05 * (k % 3) as f32) + ph;
        // 우물 테두리보다 위 허공에서(풀 위 점과 섞이지 않게).
        let p = vec2(
            at.x + a.cos() * (8.0 + (k % 2) as f32 * 7.0),
            at.y - 20.0 + (a * 1.7).sin() * 5.0 - (k % 3) as f32 * 5.0,
        )
        .round();
        let on = 0.5 + 0.5 * (time * 2.1 + ph).sin();
        // 낮에도 보이게: 따뜻한 노란 빛 무리(둥글게 두 겹) + 밝은 두 점 몸. 풀의 초록 점과 크기·모양·색이 다르다.
        draw_circle(
            p.x + 1.0,
            p.y + 1.0,
            5.0,
            Color::new(1.0, 0.90, 0.35, 0.16 + 0.16 * on),
        );
        draw_circle(
            p.x + 1.0,
            p.y + 1.0,
            3.0,
            Color::new(1.0, 0.93, 0.45, 0.34 + 0.34 * on),
        );
        draw_rectangle(p.x, p.y, 2.0, 2.0, Color::new(1.0, 1.0, 0.82, 1.0));
    }
}

/// 꾸미기 하나를 가진 그림으로: `hub.png`의 그림(바람종·깃발 줄·실 그네, 시트 E3·E4) → 팩 그림 → 코드 그림 차례.
/// 마을과 마을 창이 같이 쓴다.
pub(super) fn draw_decor_art(art: Option<&art::Art>, i: usize, at: Vec2, time: f32) {
    // (칸, 발밑 그늘의 반폭)
    let frame = match i {
        4 => Some((art::HUB_CHIME, 5.0)),
        5 => Some((art::HUB_BUNTING, 18.0)),
        8 => Some((art::HUB_SWING, 11.0)),
        _ => None,
    };
    if let (Some(hub), Some((frame, half))) = (art.and_then(|a| a.hub.as_ref()), frame) {
        let foot = vec2(at.x.round(), at.y.round() + 6.0);
        if !shadow_pass() {
            draw_ellipse(foot.x, foot.y - 1.0, half, 2.0, 0.0, SHADOW_SOFT);
        }
        art::draw_hub(hub, frame, foot, WHITE);
        return;
    }
    match art.and_then(|a| a.sunny.as_ref()) {
        Some(sunny) if decor_uses_pack(i) => draw_decor_sunny(sunny, i, at, time),
        _ => draw_decor(i, at, time),
    }
}

/// 이 꾸미기를 팩 그림으로 그리나(팩이 있을 때). 아니면 `draw_decor`의 코드 그림.
pub(super) fn decor_uses_pack(i: usize) -> bool {
    matches!(i, 0 | 2 | 3 | 7 | 9 | 10 | 11)
}

pub(super) fn draw_decor_sunny(sunny: &art::Sunny, i: usize, at: Vec2, time: f32) {
    use crate::sunny as sn;
    let foot = vec2(at.x.round(), at.y.round() + 6.0);
    match i {
        0 => {
            draw_ellipse(foot.x, foot.y - 1.0, 16.0, 3.0, 0.0, SHADOW_SOFT);
            sn::draw_at_foot(&sunny.sheet, sn::BUSH_BERRY, foot + vec2(-8.0, 0.0), WHITE);
            sn::draw_at_foot(&sunny.sheet, sn::BUSH_FLOWER, foot + vec2(9.0, 1.0), WHITE);
            for (k, dx) in [-14.0f32, -2.0, 15.0].iter().enumerate() {
                let set = [sn::FLOWERS_WHITE, sn::FLOWERS_RED, sn::FLOWERS_BLUE][k];
                sn::draw_at_foot(&sunny.sheet, set[3], foot + vec2(*dx, 4.0), WHITE);
            }
        }
        3 => {
            draw_ellipse(foot.x, foot.y - 1.0, 12.0, 2.5, 0.0, SHADOW_SOFT);
            sn::draw_at_foot(&sunny.sheet, sn::BENCH, foot, WHITE);
        }
        // 9 돌 우물·10 해바라기·11 작은 소나무(0269, 팩 타일셋).
        // 팩 우물은 위에서 본 동그라미라 3/4 시점(0006)에서 둥둥 떠 보였다(사장): 세로를 줄로 덜어 내 80%로 눌러 그린다
        // (정수 위치·가장 가까운 점 고르기라 돌 모양이 번지지 않는다 — 헤드리스로 높이 22·20·18을 비교해 20).
        9 => {
            let src = sn::rect(sn::WELL);
            let h = (src.h * sn::WELL_SQUASH).round();
            draw_texture_ex(
                &sunny.sheet,
                (foot.x - src.w / 2.0).round(),
                (foot.y - h).round(),
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(src.w, h)),
                    source: Some(src),
                    ..Default::default()
                },
            );
        }
        10 => {
            draw_ellipse(foot.x, foot.y - 1.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
            sn::draw_at_foot(&sunny.sheet, sn::SUNFLOWER, foot, WHITE);
        }
        11 => {
            draw_ellipse(foot.x, foot.y - 1.0, 8.0, 2.5, 0.0, SHADOW_SOFT);
            sn::draw_at_foot(&sunny.sheet, sn::PINE_SMALL, foot, WHITE);
        }
        7 => {
            draw_ellipse(foot.x - 2.0, foot.y - 1.0, 8.0, 2.0, 0.0, SHADOW_SOFT);
            sn::draw_at_foot(
                &sunny.sheet,
                sn::POT_WILDFLOWER,
                foot + vec2(-3.0, 0.0),
                WHITE,
            );
            sn::draw_at_foot(&sunny.sheet, sn::WILDFLOWERS, foot + vec2(6.0, 1.0), WHITE);
        }
        _ => {
            let s = sn::MUSH_FRAME;
            for (k, dx) in [-8.0f32, 0.0, 8.0].iter().enumerate() {
                let pulse = 0.6 + 0.3 * (time * 1.8 + k as f32).sin();
                let f = ((time * 4.0 + k as f32 * 1.3) as u32 % 4) as f32;
                let (x, y) = (
                    (foot.x + dx - s / 2.0).round(),
                    (foot.y - s + (k % 2) as f32 * 2.0).round(),
                );
                if !shadow_pass() {
                    draw_circle(
                        x + 8.0,
                        y + 10.0,
                        7.0,
                        Color::new(0.5, 0.85, 1.0, 0.12 * pulse),
                    );
                }
                draw_texture_ex(
                    &sunny.mush,
                    x,
                    y,
                    WHITE,
                    DrawTextureParams {
                        source: Some(Rect::new(f * s, 0.0, s, s)),
                        ..Default::default()
                    },
                );
            }
        }
    }
}

/// 아직 반딧불이 없는 등불(0472 — 2장 사람 곁의 빈 등불): 막대와 유리만, 빛은 없다.
pub(super) fn draw_empty_lamp(hub: Option<&Texture2D>, at: Vec2) {
    let (x, y) = (at.x.round(), at.y.round());
    if let Some(hub) = hub {
        art::draw_hub(hub, art::HUB_LAMP, vec2(x, y), WHITE);
        return;
    }
    draw_rectangle(x, y - 8.0, 1.0, 8.0, Color::new(0.88, 0.90, 0.86, 1.0));
    draw_ellipse(x, y - 9.0, 3.0, 2.0, 0.0, OUTLINE);
}

/// 이웃 곁에 걸린 등불 하나(0304). 그림은 `hub.png`의 등(막대에 걸린 유리 등, 시트 E1) — 유리 속 반딧불 빛만 코드가 얹는다.
/// 그림이 없으면 예전 코드 그림(막대 + 숨 쉬는 빛). `at` = 막대 발.
pub(super) fn draw_neighbor_lamp(hub: Option<&Texture2D>, at: Vec2, time: f32, bugs: u8) {
    let (x, y) = (at.x.round(), at.y.round());
    // 들은 이야기 수(1~3)만큼 유리 속 반딧불이 늘고 빛도 커진다: 하나는 은은하게, 셋이면 가득.
    let bugs = bugs.clamp(1, 3);
    let full = [0.6, 0.8, 1.0][bugs as usize - 1];
    let pulse = (0.6 + 0.3 * (time * 1.6).sin()) * full;
    let Some(hub) = hub else {
        draw_circle(x, y - 9.0, 6.0, Color::new(0.55, 0.95, 1.0, 0.14 * pulse));
        draw_rectangle(
            x - 0.5,
            y - 8.0,
            1.0,
            8.0,
            Color::new(0.88, 0.90, 0.86, 1.0),
        );
        draw_ellipse(x, y - 9.0, 3.0, 2.0, 0.0, OUTLINE);
        draw_ellipse(
            x,
            y - 9.0,
            2.5,
            1.5,
            0.0,
            Color::new(0.55, 0.95, 1.0, pulse),
        );
        return;
    };
    draw_ellipse(x, y - 1.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
    art::draw_hub(hub, art::HUB_LAMP, vec2(x, y), WHITE);
    // 유리 속 반딧불: 따뜻한 빛 무리 두 겹 + 천천히 도는 밝은 점(우물 위 반딧불과 같은 색) — 점의 수가 들은 이야기 수.
    let g = vec2(x, y) + art::HUB_LAMP_GLASS;
    let glow = (0.8 + 0.2 * (time * 1.6).sin()) * full;
    draw_circle(
        g.x,
        g.y,
        5.0 + 4.0 * full,
        Color::new(1.0, 0.90, 0.35, 0.16 * glow),
    );
    draw_circle(
        g.x,
        g.y,
        3.0 + 2.0 * full,
        Color::new(1.0, 0.93, 0.45, 0.38 * glow),
    );
    draw_circle(g.x, g.y, 2.5, Color::new(1.0, 0.96, 0.60, 0.90 * glow));
    for k in 0..bugs {
        let a = time * 1.3 + k as f32 * std::f32::consts::TAU / bugs as f32;
        let p = (g + vec2(a.cos() * 1.5, (a * 1.7).sin() * 1.5)).round();
        draw_rectangle(p.x, p.y, 1.0, 1.0, Color::new(1.0, 1.0, 0.82, 1.0));
    }
}

/// 2장 사람의 켜진 등불(0472): 유리 속 반딧불은 불투명한 점으로만 — 둘레의 빛은 더하기 패스가 맡는다
/// (`lights::draw_world_lights`). 볕 드는 들판에서 반투명 노랑을 겹치면 올리브색 얼룩이 된다(KB "빛은 더해서").
pub(super) fn draw_road_lamp(hub: Option<&Texture2D>, at: Vec2, time: f32, lit: u8) {
    draw_empty_lamp(hub, at);
    let g = (at.round() + art::HUB_LAMP_GLASS).round();
    let r = if lit >= 2 { 2.0 } else { 1.0 };
    draw_rectangle(
        g.x - r,
        g.y - r,
        r * 2.0 + 1.0,
        r * 2.0 + 1.0,
        Color::new(1.0, 0.86, 0.36, 1.0),
    );
    // 도는 반딧불: 첫 등불 하나, 둘째 등불 셋.
    let bugs = if lit >= 2 { 3 } else { 1 };
    for k in 0..bugs {
        let a = time * 1.3 + k as f32 * std::f32::consts::TAU / bugs as f32;
        let p = (g + vec2(a.cos() * 1.5, (a * 1.7).sin() * 1.5)).round();
        draw_rectangle(p.x, p.y, 1.0, 1.0, Color::new(1.0, 1.0, 0.86, 1.0));
    }
}

/// 마을 꾸미기 `i`(지운 1·6은 아무것도 그리지 않는다, 0269).
pub(super) fn draw_decor(i: usize, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round() + 4.0);
    let wood = Color::new(0.45, 0.31, 0.22, 1.0);
    match i {
        0 => {
            draw_ellipse(x, y, 11.0, 4.0, 0.0, OUTLINE);
            draw_ellipse(x, y, 10.0, 3.0, 0.0, Color::new(0.42, 0.30, 0.22, 1.0));
            let cols = [
                Color::new(1.0, 0.70, 0.78, 1.0),
                Color::new(1.0, 0.92, 0.55, 1.0),
                Color::new(0.80, 0.70, 1.0, 1.0),
            ];
            for k in 0..5 {
                let fx = x - 8.0 + k as f32 * 4.0;
                draw_rectangle(fx, y - 4.0, 1.0, 3.0, Color::new(0.36, 0.58, 0.32, 1.0));
                draw_rectangle(fx - 1.0, y - 6.0, 3.0, 2.0, cols[k % 3]);
            }
        }
        // 1: 옛 반딧불 등 — 지웠다(0269, 큰 나무에 가려 보이지 않았다). 기록 키 자리만.
        1 => {}
        2 => {
            for (k, (dx, h)) in [(-5.0f32, 5.0f32), (0.0, 8.0), (5.0, 4.0)]
                .into_iter()
                .enumerate()
            {
                let pulse = 0.6 + 0.3 * (time * 1.8 + k as f32).sin();
                draw_circle(
                    x + dx,
                    y - h,
                    5.0,
                    Color::new(0.55, 0.95, 1.0, 0.12 * pulse),
                );
                draw_rectangle(
                    x + dx - 0.5,
                    y - h + 1.0,
                    1.0,
                    h,
                    Color::new(0.88, 0.90, 0.86, 1.0),
                );
                draw_ellipse(x + dx, y - h, 3.0, 2.0, 0.0, OUTLINE);
                draw_ellipse(
                    x + dx,
                    y - h,
                    2.5,
                    1.5,
                    0.0,
                    Color::new(0.55, 0.95, 1.0, pulse),
                );
            }
        }
        3 => {
            draw_rectangle(x - 13.0, y - 5.0, 26.0, 7.0, OUTLINE);
            draw_rectangle(x - 12.0, y - 4.0, 24.0, 5.0, wood);
            draw_ellipse(
                x - 12.0,
                y - 1.5,
                2.0,
                2.5,
                0.0,
                Color::new(0.75, 0.58, 0.40, 1.0),
            );
            draw_ellipse(
                x + 12.0,
                y - 1.5,
                2.0,
                2.5,
                0.0,
                Color::new(0.75, 0.58, 0.40, 1.0),
            );
        }
        4 => {
            draw_rectangle(x - 1.0, y - 16.0, 2.0, 18.0, wood);
            draw_rectangle(x - 6.0, y - 16.0, 12.0, 2.0, wood);
            for k in 0..3 {
                let sw = (time * 2.0 + k as f32).sin() * 1.5;
                let cx = x - 4.0 + k as f32 * 4.0;
                draw_line(
                    cx,
                    y - 14.0,
                    cx + sw,
                    y - 9.0,
                    1.0,
                    Color::new(0.85, 0.85, 0.80, 1.0),
                );
                draw_rectangle(
                    cx + sw - 1.0,
                    y - 9.0,
                    2.0,
                    3.0,
                    Color::new(0.70, 0.85, 0.95, 1.0),
                );
            }
        }
        // 6: 옛 반딧불 병 — 지웠다(0269, 사장 "잘 못 그리겠으면 삭제"). 기록 키 자리만 남는다(7·8번 꾸미기 키가 밀리지 않게).
        6 => {}
        // 7 들꽃 화분.
        7 => {
            let pot = Color::new(0.72, 0.42, 0.30, 1.0);
            draw_rectangle(x - 6.0, y - 6.0, 12.0, 8.0, OUTLINE);
            draw_rectangle(x - 5.0, y - 5.0, 10.0, 6.0, pot);
            draw_rectangle(
                x - 5.0,
                y - 5.0,
                10.0,
                1.0,
                Color::new(0.86, 0.56, 0.40, 1.0),
            );
            let cols = [
                Color::new(1.0, 0.66, 0.77, 1.0),
                Color::new(0.80, 0.70, 1.0, 1.0),
                Color::new(1.0, 0.92, 0.55, 1.0),
            ];
            for (k, (dx, h)) in [(-3.0f32, 11.0f32), (0.0, 14.0), (3.0, 10.0)]
                .into_iter()
                .enumerate()
            {
                let sway = (time * 1.5 + k as f32).sin().round();
                draw_line(
                    x + dx,
                    y - 5.0,
                    x + dx + sway,
                    y - h,
                    1.0,
                    Color::new(0.40, 0.65, 0.30, 1.0),
                );
                draw_rectangle(x + dx + sway - 1.0, y - h - 1.0, 3.0, 3.0, cols[k]);
            }
        }
        // 9~11(0269): 팩이 없는 빌드의 대신 그림 — 돌 우물(회색 고리 + 어두운 물), 해바라기(줄기 + 노란 꽃), 작은 소나무(세모 셋).
        9 => {
            draw_ellipse(x, y - 4.0, 9.0, 5.0, 0.0, OUTLINE);
            draw_ellipse(x, y - 4.0, 8.0, 4.0, 0.0, Color::new(0.58, 0.60, 0.64, 1.0));
            draw_ellipse(x, y - 5.0, 5.0, 2.5, 0.0, Color::new(0.16, 0.20, 0.26, 1.0));
        }
        10 => {
            draw_rectangle(x, y - 14.0, 1.0, 14.0, Color::new(0.36, 0.58, 0.32, 1.0));
            draw_circle(x + 0.5, y - 15.0, 4.0, Color::new(0.98, 0.80, 0.25, 1.0));
            draw_circle(x + 0.5, y - 15.0, 1.5, Color::new(0.45, 0.30, 0.18, 1.0));
        }
        11 => {
            let g = Color::new(0.22, 0.48, 0.30, 1.0);
            draw_rectangle(x - 1.0, y - 4.0, 2.0, 4.0, wood);
            for (k, w) in [7.0f32, 5.5, 4.0].into_iter().enumerate() {
                let top = y - 10.0 - k as f32 * 6.0;
                draw_triangle(
                    vec2(x - w, top + 7.0),
                    vec2(x + w, top + 7.0),
                    vec2(x, top),
                    g,
                );
            }
        }
        // 8 실 그네: 두 기둥에 흰 실, 천천히 흔들린다.
        8 => {
            draw_rectangle(x - 9.0, y - 20.0, 2.0, 22.0, wood);
            draw_rectangle(x + 7.0, y - 20.0, 2.0, 22.0, wood);
            draw_rectangle(x - 9.0, y - 21.0, 18.0, 2.0, wood);
            let swing = (time * 1.2).sin() * 2.0;
            let thread = Color::new(0.92, 0.90, 0.96, 1.0);
            draw_line(x - 4.0, y - 19.0, x - 4.0 + swing, y - 6.0, 1.0, thread);
            draw_line(x + 4.0, y - 19.0, x + 4.0 + swing, y - 6.0, 1.0, thread);
            draw_rectangle(
                (x - 5.0 + swing).round(),
                y - 6.0,
                10.0,
                2.0,
                Color::new(0.78, 0.60, 0.38, 1.0),
            );
        }
        _ => {
            draw_rectangle(x - 17.0, y - 16.0, 2.0, 18.0, wood);
            draw_rectangle(x + 15.0, y - 16.0, 2.0, 18.0, wood);
            draw_line(
                x - 16.0,
                y - 15.0,
                x + 16.0,
                y - 15.0,
                1.0,
                Color::new(0.85, 0.80, 0.70, 1.0),
            );
            let cols = [
                Color::new(0.95, 0.45, 0.50, 1.0),
                Color::new(0.98, 0.85, 0.40, 1.0),
                Color::new(0.50, 0.75, 0.95, 1.0),
                Color::new(0.60, 0.85, 0.50, 1.0),
            ];
            for k in 0..6 {
                let fx = x - 13.0 + k as f32 * 5.0;
                let sag = ((k as f32 - 2.5).abs() - 2.5) * -0.6;
                draw_triangle(
                    vec2(fx, y - 15.0 + sag),
                    vec2(fx + 4.0, y - 15.0 + sag),
                    vec2(fx + 2.0, y - 10.0 + sag),
                    cols[k % 4],
                );
            }
        }
    }
}

/// 3/4 방: 바닥(풀·흙) + 장식, 좌·우·아래 벽 윗면, 위쪽은 벽 윗면 + 벼랑 앞면.
pub(super) fn draw_room_art(art: &Art, w: &World) {
    let tex = &art.tiles;
    let r = w.room.inner;
    let ft = w.biome.floor_tint();
    let wt = w.biome.wall_tint();
    // 둔덕(0325 작업 크기): 걷는 자리(320×180 안) 밖은 벽 윗면 땅이 작업 크기(432×256)까지 이어진다 — 어느 비율의 화면에서도
    // 방 둘레가 빈 색이 아니라 땅이다. 색은 벽 윗면 타일(칸 (0,1))의 몸, 그 위에 풀·돌·꽃을 흩뿌린다(걷는 자리와 벼랑은 비운다).
    let work = crate::view::work_rect();
    let g = art.tiles_img.get_pixel(1, 20);
    let ground = Color::new(g.r * wt.r, g.g * wt.g, g.b * wt.b, 1.0);
    draw_rectangle(work.x, work.y, work.w, work.h, ground);
    let keep_out = Rect::new(r.x - 12.0, r.y - 36.0, r.w + 24.0, r.h + 48.0);
    let bits: &[Decor] = if w.biome.dirt_floor() {
        &[Decor::Tuft, Decor::Pebble, Decor::Pebble]
    } else {
        &[
            Decor::Tuft,
            Decor::Tuft,
            Decor::Pebble,
            Decor::FlowerWhite,
            Decor::FlowerYellow,
            Decor::FlowerPink,
        ]
    };
    for cy in (work.y / 16.0).floor() as i32..(work.bottom() / 16.0).ceil() as i32 {
        for cx in (work.x / 16.0).floor() as i32..(work.right() / 16.0).ceil() as i32 {
            let (roll, pick) = biome::hash01(cx, cy, 7);
            if roll > 0.35 {
                continue;
            }
            let x = cx as f32 * 16.0 + ((pick >> 3) % 9) as f32 - 4.0;
            let y = cy as f32 * 16.0 + ((pick >> 7) % 9) as f32 - 4.0;
            if keep_out.overlaps(&Rect::new(x, y, 16.0, 16.0)) {
                continue;
            }
            let d = bits[pick as usize % bits.len()];
            draw_tile(tex, decor_src(d), x, y, wt);
        }
    }
    // 바닥
    let cols = (t::VIEW_W / 16.0) as i32;
    let rows = (t::VIEW_H / 16.0).ceil() as i32;
    let dirt = w.biome.dirt_floor();
    for cy in 0..rows {
        for cx in 0..cols {
            let (_, pick) = biome::hash01(cx, cy, 1);
            let src = if dirt {
                tile_src(3, 0)
            } else {
                tile_src(pick % 3, 0)
            };
            draw_tile(tex, src, cx as f32 * 16.0, cy as f32 * 16.0, ft);
        }
    }
    // 반대 재질 얼룩. 칸 가운데를 반 칸 어긋나게 놓아 격자가 덜 보인다.
    for cy in 0..rows {
        for cx in 0..cols {
            let (roll, pick) = biome::hash01(cx, cy, 2);
            if roll < w.biome.patch_chance() {
                let row = if dirt { 3 } else { 2 };
                let src = tile_src(2 + pick % 2, row);
                let ox = ((pick >> 2) % 9) as f32 - 4.0;
                let oy = ((pick >> 6) % 9) as f32 - 4.0;
                draw_tile(tex, src, cx as f32 * 16.0 + ox, cy as f32 * 16.0 + oy, ft);
            }
        }
    }
    for (x, y, d) in floor_decor(w, Vec2::ZERO) {
        // 빛나는 버섯은 어둠 뒤에 한 번 더 그린다(draw_darkness).
        draw_tile(tex, decor_src(d), x, y, ft);
    }
    // 좌·우·아래 벽: 둘레 둔덕과 같은 땅으로 바닥 가장자리를 덮는다.
    let (vw, vh) = (t::VIEW_W, t::VIEW_H);
    draw_rectangle(0.0, 0.0, r.x, vh, ground);
    draw_rectangle(r.right(), 0.0, vw - r.right(), vh, ground);
    draw_rectangle(0.0, r.bottom(), vw, vh - r.bottom(), ground);
    // 위쪽: 윗면(아래 8px, 풀이 늘어진 가장자리) + 벼랑 앞면 16px
    let face_y = r.y - 16.0;
    for cx in 0..cols {
        let x = cx as f32 * 16.0;
        draw_tile(tex, Rect::new(0.0, 24.0, 16.0, 8.0), x, face_y - 8.0, wt);
        let (roll, _) = biome::hash01(cx, 0, 3);
        let roots = match w.biome {
            crate::biome::Biome::Meadow => roll < 0.15,
            crate::biome::Biome::Roots => roll < 0.55,
            crate::biome::Biome::Deep => roll < 0.8,
            crate::biome::Biome::Silk => roll < 0.6,
            crate::biome::Biome::Water => roll < 0.35,
            crate::biome::Biome::Wood => roll < 0.45,
            crate::biome::Biome::Wall => roll < 0.25,
        };
        let src = if roots {
            tile_src(2, 1)
        } else {
            tile_src(1, 1)
        };
        draw_tile(tex, src, x, face_y, wt);
    }
    // 벼랑 아래 그늘
    draw_rectangle(r.x, r.y, r.w, 2.0, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_rectangle(r.x, r.y + 2.0, r.w, 2.0, Color::new(0.0, 0.0, 0.0, 0.12));
}

/// 반딧불(빛나는 꽁무니 + 날개 깜빡임, 둥실) / 산딸기(빨간 열매 + 잎).
/// `light_only`: 어둠 위에 빛만 다시 그린다(심층에서도 반딧불이 보이게).
/// "주울 수 있다" 표시(사장 판정 9, 2026-10-29: 떨어진 꽃잎·산딸기·쥬시 지렁이가 줍는 물건으로 안 읽힌다).
/// 줍는 것 모두가 같은 말을 쓴다 — 1.2초마다 발밑에서 옅은 고리가 퍼지고(풍경은 이렇게 움직이지 않는다),
/// 1.6초마다 머리 위에 네 갈래 별이 반짝인다. `top`은 물건 윗끝, `feet`는 바닥 점, `seed`는 물건마다 박자를 어긋나게.
/// `glint_only`는 어둠 위 패스(어두운 지대에서 줍는 것이 묻히지 않게 별만 한 번 더).
pub(super) fn draw_pickup_mark(feet: Vec2, top: Vec2, time: f32, seed: f32, glint_only: bool) {
    let mark = Color::new(1.0, 0.95, 0.78, 1.0);
    if !glint_only {
        // 발밑의 옅은 빛 자리(숨 쉬듯) — 풀밭·꽃밭에서도 "놓인 물건" 자리가 먼저 보이게.
        let breathe = 0.5 + 0.5 * ((time + seed) * 3.0).sin();
        draw_ellipse(
            feet.x.round(),
            feet.y.round(),
            6.0,
            2.5,
            0.0,
            Color::new(mark.r, mark.g, mark.b, 0.16 + 0.12 * breathe),
        );
        let k = ((time + seed) / t::PICKUP_RING_EVERY).fract();
        let a = (1.0 - k) * 0.9;
        draw_ellipse_lines(
            feet.x.round(),
            feet.y.round(),
            3.0 + 8.0 * k,
            1.5 + 3.5 * k,
            0.0,
            1.0,
            Color::new(mark.r, mark.g, mark.b, a),
        );
    }
    let k = ((time + seed * 1.7) / t::PICKUP_GLINT_EVERY).fract();
    if k < 0.3 {
        // 피었다 진다: 가운데 점 → 팔 1px → 2px → 1px.
        let a = (1.0 - (k / 0.3 - 0.5).abs() * 2.0).clamp(0.0, 1.0);
        let arm = (a * 3.0).round();
        let (gx, gy) = (top.x.round() + 3.0, top.y.round() - 3.0);
        let col = Color::new(1.0, 1.0, 1.0, 0.6 + 0.4 * a);
        draw_rectangle(gx, gy, 1.0, 1.0, col);
        if arm > 0.0 {
            draw_rectangle(gx, gy - arm, 1.0, arm, col);
            draw_rectangle(gx, gy + 1.0, 1.0, arm, col);
            draw_rectangle(gx - arm, gy, arm, 1.0, col);
            draw_rectangle(gx + 1.0, gy, arm, 1.0, col);
        }
    }
}

/// 씨앗 한 알(몸만): 통통한 갈색 알 + 초록 새싹 한 잎. 바닥 표시 없이 — 마을 창 짐 그림도 이것(사장 2026-11-23).
pub(super) fn draw_seed(p: Vec2) {
    if art::draw_loot_art(art::LOOT_SEED, vec2(p.x, p.y), 1.0, WHITE, false) {
        return;
    }
    draw_rectangle(p.x - 2.0, p.y - 1.0, 4.0, 4.0, OUTLINE);
    draw_rectangle(p.x - 1.0, p.y - 2.0, 2.0, 6.0, OUTLINE);
    draw_rectangle(p.x - 1.0, p.y - 1.0, 2.0, 4.0, world::SEED);
    draw_rectangle(p.x, p.y + 1.0, 1.0, 2.0, Color::new(0.62, 0.44, 0.24, 1.0));
    draw_rectangle(
        p.x - 1.0,
        p.y - 1.0,
        1.0,
        1.0,
        Color::new(1.0, 0.92, 0.72, 1.0),
    );
    draw_rectangle(p.x, p.y - 3.0, 2.0, 1.0, Color::new(0.45, 0.78, 0.35, 1.0));
}

pub(super) fn draw_loot(l: &loot::Loot, alpha: f32, time: f32, light_only: bool) {
    let q = lerp(l.prev_pos, l.pos, alpha);
    let ph = time * 6.0 + l.phase * 10.0;
    match l.kind {
        loot::LootKind::Glowbug => {
            // 바닥에 내려앉지 않고 늘 살짝 떠 있다.
            let hover = 3.0 + (ph * 0.5).sin() * 1.0;
            let p = vec2(q.x.round(), (q.y - l.z - hover).round());
            let pulse = 0.55 + 0.45 * (ph * 0.8).sin().abs();
            let halo = Color::new(world::GLOW.r, world::GLOW.g, world::GLOW.b, 0.18 * pulse);
            // 받은 그림(`loot.png`): 빛은 꽁무니(그림의 왼쪽 아래)에서 난다. 어둠 패스에서는 빛 무리와 꽁무니의 밝은 점만.
            if art::LOOT_READY.with(|r| r.get()) {
                // 떠 있는 빛이라 그림자는 드리우지 않는다(빛 무리가 그림자 패스에 들어가면 둥근 그늘 덩어리가 됐다).
                if shadow_pass() {
                    return;
                }
                // 작은 그림(6×5, 사장 2026-11-30 "좀 더 작고 빛나야"): 꽁무니(테두리 없는 밝은 알맹이)의 가운데가 p + (0, 2).
                let tail = p + vec2(0.0, 2.0);
                if light_only {
                    // 어둠 위에 한 번 더 그리는 패스(밝은 방에서도 그림 위에 돈다): 꽁무니의 밝은 점만.
                    // 빛 무리는 여기서 그리지 않는다 — 반투명 원을 보통 섞기로 덧칠하면 빛이 아니라 올리브색 얼룩이 된다
                    // (렌더 타깃의 알파까지 깎여 화면에서는 어두워진다). 빛은 더하기 재질로 `lights::draw_world_lights`가 그린다.
                    draw_rectangle(
                        tail.x - 1.0,
                        tail.y - 1.0,
                        2.0,
                        2.0,
                        Color::new(1.0, 1.0, 0.88, 0.45 + 0.55 * pulse),
                    );
                    return;
                }
                art::draw_loot_art(art::LOOT_GLOWBUG, p + vec2(2.0, 1.5), 1.0, WHITE, false);
                return;
            }
            draw_circle(p.x + 0.5, p.y + 1.5, 4.0, halo);
            draw_rectangle(
                p.x,
                p.y + 1.0,
                2.0,
                2.0,
                Color::new(1.0, 1.0, 0.7, 0.6 + 0.4 * pulse),
            );
            if light_only {
                return;
            }
            // 몸(짙은 머리) + 날개 깜빡임
            draw_rectangle(p.x, p.y - 1.0, 2.0, 2.0, OUTLINE);
            if (ph as i32) % 2 == 0 {
                draw_rectangle(
                    p.x - 1.0,
                    p.y - 2.0,
                    1.0,
                    1.0,
                    Color::new(0.9, 0.95, 1.0, 0.8),
                );
                draw_rectangle(
                    p.x + 2.0,
                    p.y - 2.0,
                    1.0,
                    1.0,
                    Color::new(0.9, 0.95, 1.0, 0.8),
                );
            }
        }
        loot::LootKind::Worm => {
            let p = vec2(q.x.round(), (q.y - l.z).round() - 2.0);
            draw_pickup_mark(
                vec2(q.x, q.y + 1.0),
                p - vec2(0.0, 3.0),
                time,
                l.phase * 7.0,
                light_only,
            );
            if light_only {
                return;
            }
            draw_worm(p, ph, 1.0);
        }
        loot::LootKind::RootHeart => {
            // 뿌리 심장: 뿌리가 감싼 붉은 심장, 둥실 + 은은한 빛.
            let hover = 2.0 + (ph * 0.4).sin();
            let p = vec2(q.x.round(), (q.y - l.z - hover).round() - 3.0);
            let pulse = 0.6 + 0.4 * (ph * 0.5).sin().abs();
            draw_circle(
                p.x + 0.5,
                p.y + 1.0,
                7.0,
                Color::new(1.0, 0.4, 0.45, 0.15 * pulse),
            );
            draw_pickup_mark(
                vec2(q.x, q.y + 1.0),
                p - vec2(0.0, 4.0),
                time,
                l.phase * 7.0,
                light_only,
            );
            if light_only {
                return;
            }
            if art::draw_loot_art(art::LOOT_HEART, p + vec2(0.5, 0.0), 1.0, WHITE, false) {
                return;
            }
            let red = Color::new(0.90, 0.25, 0.32, 1.0);
            let dark = Color::new(0.60, 0.12, 0.22, 1.0);
            let root = Color::new(0.45, 0.32, 0.22, 1.0);
            // 하트: 위 두 혹 + 아래 뾰족
            draw_rectangle(p.x - 4.0, p.y - 3.0, 9.0, 4.0, OUTLINE);
            draw_rectangle(p.x - 3.0, p.y + 1.0, 7.0, 2.0, OUTLINE);
            draw_rectangle(p.x - 2.0, p.y + 3.0, 5.0, 1.0, OUTLINE);
            draw_rectangle(p.x - 1.0, p.y + 4.0, 3.0, 1.0, OUTLINE);
            draw_rectangle(p.x - 3.0, p.y - 2.0, 3.0, 3.0, red);
            draw_rectangle(p.x + 1.0, p.y - 2.0, 3.0, 3.0, red);
            draw_rectangle(p.x - 2.0, p.y + 1.0, 5.0, 2.0, red);
            draw_rectangle(p.x - 1.0, p.y + 3.0, 3.0, 1.0, dark);
            draw_rectangle(p.x + 2.0, p.y, 2.0, 1.0, dark);
            draw_rectangle(
                p.x - 2.0,
                p.y - 2.0,
                1.0,
                1.0,
                Color::new(1.0, 0.8, 0.8, 1.0),
            );
            // 감싼 뿌리
            draw_rectangle(p.x - 3.0, p.y + 1.0, 1.0, 1.0, root);
            draw_rectangle(p.x - 1.0, p.y - 1.0, 1.0, 3.0, root);
            draw_rectangle(p.x + 1.0, p.y + 2.0, 2.0, 1.0, root);
        }
        loot::LootKind::Seed => {
            // 씨앗: 통통한 갈색 알 + 초록 새싹 한 잎. 살짝 둥실.
            let hover = 1.0 + (ph * 0.7).sin() * 0.5;
            let p = vec2(q.x.round(), (q.y - l.z - hover).round() - 2.0);
            draw_pickup_mark(
                vec2(q.x, q.y + 1.0),
                p - vec2(0.0, 3.0),
                time,
                l.phase * 7.0,
                light_only,
            );
            if light_only {
                return;
            }
            draw_seed(p);
        }
        loot::LootKind::Berry => {
            draw_pickup_mark(
                vec2(q.x, q.y + 1.0),
                vec2(q.x, (q.y - l.z).round() - 8.0),
                time,
                l.phase * 7.0,
                light_only,
            );
            if light_only {
                return;
            }
            // 산딸기(0178): 알이 모인 송이 + 꽃받침. 가방 칸도 같은 그림(`draw_berry`).
            draw_berry(q.x.round(), (q.y - l.z).round() - 4.0, 1.0, 1.0);
        }
    }
}

/// 바닥 무기: 떠오르는 발톱 세 개 + 반짝임. 바닥 장신구: 끈 달린 작은 방울(장신구 색) + 반짝임.
/// 막 떨어진 것은 위에서 떨어져 한 번 튄다(`Pickup::age`).
pub(super) fn draw_pickup(p: &world::Pickup, time: f32) {
    let drop = {
        let k = (p.age / 0.45).clamp(0.0, 1.0);
        // 떨어지기(앞 70%) → 작게 튀기.
        if k < 0.7 {
            (1.0 - k / 0.7).powi(2) * 18.0
        } else {
            ((k - 0.7) / 0.3 * std::f32::consts::PI).sin() * 3.0
        }
    };
    let bob = if p.age < 0.45 {
        -drop.round()
    } else {
        ((time * 3.0).sin() * 1.5).round()
    };
    let base = vec2(p.pos.x.round(), p.pos.y.round() - 6.0 + bob);
    let c = match p.item {
        // 받은 그림(`gear.png`)이 있는 무기는 가방 칸과 같은 그림을 바닥에도.
        world::Gift::Weapon(w) if art::draw_gear_art(w, base + vec2(0.5, 2.0), 1.0, WHITE) => {
            draw_pickup_mark(
                p.pos + vec2(0.0, 3.0),
                base - vec2(-1.0, 1.0),
                time,
                p.pos.x * 0.07,
                false,
            );
            return;
        }
        world::Gift::Weapon(w) => crate::equipment::WEAPONS[w].color,
        world::Gift::Charm(i) => {
            // 받은 그림(`charms.png`)이 있으면 가방 칸과 같은 그림을 바닥에도.
            if !art::draw_charm_art(i, base + vec2(0.5, 2.0), 1.0, WHITE) {
                draw_charm_drop(base, crate::equipment::CHARMS[i].color);
            }
            draw_pickup_mark(
                p.pos + vec2(0.0, 3.0),
                base - vec2(-1.0, 1.0),
                time,
                p.pos.x * 0.07,
                false,
            );
            return;
        }
    };
    let dark = Color::new(c.r * 0.55, c.g * 0.55, c.b * 0.55, 1.0);
    let kind = match p.item {
        world::Gift::Weapon(w) => crate::equipment::WEAPONS[w].kind,
        world::Gift::Charm(_) => crate::equipment::WeaponKind::Claw,
    };
    match kind {
        crate::equipment::WeaponKind::Claw => {
            for k in 0..3 {
                let x = base.x - 4.0 + k as f32 * 3.0;
                let y = base.y + (k % 2) as f32;
                draw_rectangle(x - 0.5, y - 1.0, 3.0, 8.0, OUTLINE);
                draw_rectangle(x, y, 2.0, 6.0, c);
                draw_rectangle(x, y + 5.0, 2.0, 1.0, dark);
            }
        }
        // 뒷발 무기(0246): 바닥에 놓인 발목 띠.
        crate::equipment::WeaponKind::Kick => {
            draw_ellipse(base.x, base.y + 3.0, 5.5, 3.5, 0.0, OUTLINE);
            draw_ellipse(base.x, base.y + 3.0, 4.5, 2.5, 0.0, c);
            draw_ellipse(base.x, base.y + 3.0, 2.5, 1.0, 0.0, dark);
            draw_rectangle(base.x + 3.0, base.y + 5.0, 1.0, 3.0, dark);
        }
        // 던지는 것(0246): 열매 셋 무더기.
        crate::equipment::WeaponKind::Acorn => {
            for (dx, dy) in [(-3.0, 4.0), (3.0, 4.0), (0.0, 0.0)] {
                let q = vec2(base.x + dx, base.y + dy);
                draw_circle(q.x, q.y + 1.0, 3.0, OUTLINE);
                draw_circle(q.x, q.y + 1.0, 2.2, c);
                draw_rectangle(q.x - 2.0, q.y - 2.0, 4.0, 2.0, dark);
            }
        }
        // 머리에 쓰는 것(콩이, 0372): 엎어 둔 둥근 투구.
        crate::equipment::WeaponKind::Bash => {
            draw_ellipse(base.x, base.y + 3.0, 6.0, 4.5, 0.0, OUTLINE);
            draw_ellipse(base.x, base.y + 3.0, 5.0, 3.5, 0.0, c);
            draw_rectangle(base.x - 5.0, base.y + 4.0, 10.0, 2.0, dark);
            draw_rectangle(
                base.x - 2.0,
                base.y + 1.0,
                2.0,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.5),
            );
        }
    }
    draw_pickup_mark(
        p.pos + vec2(0.0, 3.0),
        base - vec2(-1.0, 1.0),
        time,
        p.pos.x * 0.07,
        false,
    );
}

/// 바닥 장신구 한 개: 끈 고리 + 방울(가방 칸 아이콘 `draw_charm_icon`과 같은 꼴을 작게).
fn draw_charm_drop(at: Vec2, c: Color) {
    let dark = Color::new(c.r * 0.6, c.g * 0.6, c.b * 0.6, 1.0);
    let (x, y) = (at.x - 3.0, at.y - 3.0);
    // 끈.
    draw_rectangle(x + 1.0, y - 3.0, 5.0, 1.0, OUTLINE);
    draw_rectangle(x + 3.0, y - 2.0, 1.0, 2.0, OUTLINE);
    // 방울: 어두운 테두리 + 색 + 반짝.
    draw_rectangle(x - 1.0, y - 1.0, 9.0, 9.0, OUTLINE);
    draw_rectangle(x, y, 7.0, 7.0, dark);
    draw_rectangle(x + 1.0, y, 5.0, 6.0, c);
    draw_rectangle(x + 1.0, y + 1.0, 2.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.85));
}

/// 환경 어둠: 플레이어 주변만 밝고 바깥은 어둡다. 빛나는 버섯은 어둠 위에 다시.
pub(super) fn draw_darkness(art: &Art, w: &World, alpha: f32, cam: Vec2) {
    let (dark, radius) = w.darkness();
    if dark <= 0.0 {
        return;
    }
    let c = lerp(w.player.prev_pos, w.player.pos, alpha);
    let s = radius * 2.0;
    let (x0, y0) = (c.x - radius, c.y - radius);
    let col = Color::new(1.0, 1.0, 1.0, dark);
    draw_texture_ex(
        &art.dark,
        x0,
        y0,
        col,
        DrawTextureParams {
            dest_size: Some(vec2(s, s)),
            ..Default::default()
        },
    );
    let black = Color::new(0.0, 0.0, 0.0, dark);
    // 보이는 화면(카메라 기준, 흔들림 여유 8px)에서 빛 원 바깥을 덮는다.
    let (l, tp) = (cam.x - 8.0, cam.y - 8.0);
    let (r, b) = (
        cam.x + crate::view::w() + 8.0,
        cam.y + crate::view::h() + 8.0,
    );
    draw_rectangle(l, tp, r - l, (y0 - tp).max(0.0), black);
    draw_rectangle(l, y0 + s, r - l, (b - (y0 + s)).max(0.0), black);
    draw_rectangle(l, y0, (x0 - l).max(0.0), s, black);
    draw_rectangle(x0 + s, y0, (r - (x0 + s)).max(0.0), s, black);
    draw_dark_extras(art, w, alpha, cam);
}

/// 어둠 위에 한 번 더 그리는 것: 반딧불과 빛나는 버섯(어둠에 묻히지 않게).
pub(super) fn draw_dark_extras(art: &Art, w: &World, alpha: f32, cam: Vec2) {
    for l in &w.loot {
        draw_loot(l, alpha, w.time, true);
    }
    draw_mushrooms(art, w, cam);
}

/// 빛나는 버섯. 어둠 지도(0095)가 있으면 바닥 높이(캐릭터 밑)에 그리고 버섯 빛이 둘레를 밝힌다.
/// 없으면 예전처럼 어둠 위에 한 번 더 그린다(그때는 캐릭터 위에 겹칠 수 있다).
pub(super) fn draw_mushrooms(art: &Art, w: &World, cam: Vec2) {
    let deep = matches!(
        w.biome,
        crate::biome::Biome::Deep | crate::biome::Biome::Silk | crate::biome::Biome::Water
    );
    for (x, y, d) in floor_decor(w, cam) {
        if d == Decor::Mushroom {
            let pulse = 0.65 + 0.25 * ((w.time * 2.0 + x * 0.1).sin());
            if deep {
                draw_mycelium(vec2(x + 8.0, y + 12.0), w.time);
            }
            // 팩이 있으면 파란 버섯 4칸(0066). 굽기에서는 빼 두었다.
            if let Some(sunny) = &art.sunny {
                let s = crate::sunny::MUSH_FRAME;
                let f = ((w.time * 4.0 + x * 0.13) as u32 % 4) as f32;
                for r in [13.0, 9.0, 5.0] {
                    draw_circle(
                        x + 8.0,
                        y + 10.0,
                        r,
                        Color::new(0.5, 0.85, 1.0, 0.035 * pulse),
                    );
                }
                draw_texture_ex(
                    &sunny.mush,
                    x,
                    y,
                    Color::new(1.0, 1.0, 1.0, 0.75 + 0.25 * pulse),
                    DrawTextureParams {
                        source: Some(Rect::new(f * s, 0.0, s, s)),
                        ..Default::default()
                    },
                );
                continue;
            }
            draw_tile(
                &art.tiles,
                decor_src(d),
                x,
                y,
                Color::new(1.0, 1.0, 1.0, pulse),
            );
        }
    }
}

/// 버섯 밑동에서 바닥으로 뻗는 옅은 보라 실(0269 2.1, 사장 D5 "환경 연출은 작게"): 깊은 곳 전에도 "실은 버섯에서
/// 나온다"는 단서를 그림으로만 남긴다(글은 없다). 어두운 심층·흰 실 굴에서만, 버섯 셋 가운데 하나쯤, 아주 옅게.
fn draw_mycelium(base: Vec2, time: f32) {
    let seed = ((base.x * 7.0 + base.y * 13.0) as i32).rem_euclid(997) as u32;
    if hash01(seed, 3) > 0.35 {
        return;
    }
    let a = 0.40 + 0.08 * (time * 1.3 + seed as f32).sin();
    let col = Color::new(0.74, 0.46, 0.92, a);
    for k in 0..2 {
        let ang = hash01(seed, 10 + k) * std::f32::consts::TAU;
        let len = 12.0 + hash01(seed, 20 + k) * 10.0;
        let dir = vec2(ang.cos(), ang.sin() * 0.5);
        let side = vec2(-dir.y, dir.x);
        let mut p = base;
        for i in 1..=5 {
            let t = i as f32 / 5.0;
            let wig = (t * 7.0 + seed as f32 * 0.3).sin() * 1.5;
            let q = base + dir * len * t + side * wig;
            draw_line(p.x.round(), p.y.round(), q.x.round(), q.y.round(), 1.0, col);
            p = q;
        }
    }
}

/// 바닥 위 타원(축 `g` 방향 반지름 `along`, 옆 `across`)을 3/4 시점으로(세로 ×0.5) 눌렀을 때 화면의 (가로 반지름, 세로 반지름, 각도°).
/// 눌린 타원의 공분산 M·Mᵀ(M = 누름 × 돌림 × 반지름)의 고유값·고유벡터(0150).
pub(super) fn ground_ellipse(g: Vec2, along: f32, across: f32) -> (f32, f32, f32) {
    let n = vec2(-g.y, g.x);
    let (u, v) = (vec2(g.x, g.y * 0.5) * along, vec2(n.x, n.y * 0.5) * across);
    let (xx, yy, xy) = (
        u.x * u.x + v.x * v.x,
        u.y * u.y + v.y * v.y,
        u.x * u.y + v.x * v.y,
    );
    let mid = (xx + yy) * 0.5;
    let d = (((xx - yy) * 0.5).powi(2) + xy * xy).sqrt();
    let ang = 0.5 * (2.0 * xy).atan2(xx - yy);
    (
        (mid + d).sqrt(),
        (mid - d).max(0.0).sqrt(),
        ang.to_degrees(),
    )
}

/// 텃밭 칸의 흙(0304 G1): 바닥에 먼저 그린다. 테 + 갈아엎은 흙 + 고랑 두 줄. `at`은 칸 가운데.
/// 텃밭 흙 칸. 그림은 `hub.png`(시트 E5): 빈 칸, 갓 심은 칸(`sown` — 씨앗 둔덕과 표지 막대). 그림이 없으면 코드 그림.
pub(super) fn draw_plot_soil(hub: Option<&Texture2D>, at: Vec2, sown: bool) {
    let (x, y) = (at.x.round(), at.y.round());
    if let Some(hub) = hub {
        let frame = if sown {
            art::HUB_PLOT_SOWN
        } else {
            art::HUB_PLOT
        };
        art::draw_hub(hub, frame, vec2(x, y + 7.0), WHITE);
        return;
    }
    let rim = Color::new(0.28, 0.19, 0.14, 1.0);
    let soil = Color::new(0.47, 0.32, 0.22, 1.0);
    let furrow = Color::new(0.36, 0.24, 0.17, 1.0);
    draw_rectangle(x - 7.0, y - 4.0, 14.0, 10.0, rim);
    draw_rectangle(x - 6.0, y - 3.0, 12.0, 8.0, soil);
    draw_rectangle(x - 5.0, y - 1.0, 10.0, 1.0, furrow);
    draw_rectangle(x - 5.0, y + 2.0, 10.0, 1.0, furrow);
}

/// 텃밭 칸에 자라는 것(0304 G1): 갓 심은 씨앗 → 새싹 → 다 자란 꽃·산딸기 덤불. 팩 칸(`sunny`)·식물 시트(`plants`)가 없으면 점으로.
pub(super) fn draw_crop(
    hub: Option<&Texture2D>,
    sunny: Option<&art::Sunny>,
    plants: Option<&Texture2D>,
    plot: crate::garden::Plot,
    at: Vec2,
    time: f32,
) {
    use crate::garden::{Crop, Plot};
    use crate::sunny as sn;
    let foot = vec2(at.x.round(), at.y.round() + 4.0);
    let sway = ((time * 1.3 + at.x * 0.1).sin() * 0.6).round();
    match plot {
        Plot::Empty => {}
        // 갓 심은 칸: 흙 위에 씨앗 셋. 그림이 있으면 흙 칸 그림(`draw_plot_soil`의 `sown`)에 이미 들어 있다.
        Plot::Growing { age: 0, .. } if hub.is_some() => {}
        Plot::Growing { age: 0, .. } => {
            let seed = Color::new(0.86, 0.74, 0.50, 1.0);
            for dx in [-4.0, 0.0, 4.0] {
                draw_rectangle(foot.x + dx, foot.y - 6.0, 1.0, 1.0, seed);
            }
        }
        Plot::Growing { .. } => match sunny {
            Some(s) => sn::draw_at_foot(&s.sheet, sn::SPROUT, foot + vec2(sway, -1.0), WHITE),
            None => {
                let g = Color::new(0.40, 0.68, 0.30, 1.0);
                draw_rectangle(foot.x, foot.y - 6.0, 1.0, 5.0, g);
                draw_rectangle(foot.x - 2.0 + sway, foot.y - 7.0, 2.0, 1.0, g);
                draw_rectangle(foot.x + 1.0 + sway, foot.y - 8.0, 2.0, 1.0, g);
            }
        },
        // 다 익은 산딸기: 그림이 있으면 열매까지 그려진 덤불 한 장(시트 E5).
        Plot::Ripe(Crop::Berry) if hub.is_some() => {
            if let Some(hub) = hub {
                art::draw_hub(hub, art::HUB_BERRY_BUSH, foot + vec2(sway, 1.0), WHITE);
            }
        }
        Plot::Ripe(Crop::Berry) => {
            match sunny {
                Some(s) => sn::draw_at_foot(&s.sheet, sn::BUSH_SMALL, foot, WHITE),
                None => draw_ellipse(
                    foot.x,
                    foot.y - 6.0,
                    7.0,
                    6.0,
                    0.0,
                    Color::new(0.30, 0.55, 0.28, 1.0),
                ),
            }
            let red = Color::new(0.86, 0.20, 0.24, 1.0);
            let hi = Color::new(1.0, 0.62, 0.60, 1.0);
            for (dx, dy) in [(-4.0, -7.0), (2.0, -10.0), (3.0, -5.0)] {
                draw_rectangle(foot.x + dx, foot.y + dy, 2.0, 2.0, red);
                draw_rectangle(foot.x + dx, foot.y + dy, 1.0, 1.0, hi);
            }
        }
        Plot::Ripe(Crop::Flower(b)) => draw_bloom(sunny, plants, b, 0, foot - vec2(0.0, 1.0), sway),
        // 다 자란 어치의 도토리(0430): 마을로 옮겨 심을 어린 참나무 그대로.
        Plot::Ripe(Crop::Acorn) => super::vines::draw_sapling(foot),
    }
}

/// 화단 꽃 하나(0306): 들꽃은 팩의 작은 꽃 둘(번호 `k`로 색을 돌린다), 나머지는 식물 시트 0줄의 16칸(CC0 Idylwild).
fn draw_bloom(
    sunny: Option<&art::Sunny>,
    plants: Option<&Texture2D>,
    b: crate::garden::Bloom,
    k: usize,
    foot: Vec2,
    sway: f32,
) {
    match (b.sheet(), plants) {
        (Some(i), Some(tex)) => draw_texture_ex(
            tex,
            foot.x - 8.0,
            foot.y - 15.0,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(i as f32 * 16.0, 0.0, 16.0, 16.0)),
                ..Default::default()
            },
        ),
        (Some(i), None) => {
            // 시트가 없는 빌드: 꽃 빛깔만 점으로.
            let c = [
                Color::new(0.30, 0.45, 0.95, 1.0),
                Color::new(0.50, 0.30, 0.80, 1.0),
                Color::new(0.95, 0.40, 0.45, 1.0),
                Color::new(0.72, 0.58, 0.95, 1.0),
                Color::new(0.98, 0.58, 0.18, 1.0),
                Color::new(0.98, 0.85, 0.25, 1.0),
            ][i as usize % 6];
            let g = Color::new(0.36, 0.58, 0.32, 1.0);
            draw_rectangle(foot.x - 5.0, foot.y - 4.0, 10.0, 4.0, g);
            for (dx, dy) in [(-4.0, -7.0), (0.0, -9.0), (3.0, -6.0)] {
                draw_rectangle(foot.x + dx + sway, foot.y + dy, 2.0, 2.0, c);
            }
        }
        (None, _) => draw_flower_tuft(sunny, k, foot, sway),
    }
}

/// 꽃 한 무더기: 팩의 작은 꽃 둘(번호 `k`로 색을 돌린다).
fn draw_flower_tuft(sunny: Option<&art::Sunny>, k: usize, foot: Vec2, sway: f32) {
    use crate::sunny as sn;
    let sets = [sn::FLOWERS_RED, sn::FLOWERS_WHITE, sn::FLOWERS_BLUE];
    let (a, b) = (sets[k % 3], sets[(k + 1) % 3]);
    match sunny {
        Some(s) => {
            sn::draw_at_foot(&s.sheet, a[3], foot + vec2(-3.0 + sway, 0.0), WHITE);
            sn::draw_at_foot(&s.sheet, b[2], foot + vec2(4.0, 1.0), WHITE);
        }
        None => {
            let cols = [
                Color::new(0.90, 0.32, 0.36, 1.0),
                Color::new(0.96, 0.94, 0.88, 1.0),
                Color::new(0.45, 0.60, 0.95, 1.0),
            ];
            let g = Color::new(0.36, 0.58, 0.32, 1.0);
            for (dx, c) in [(-3.0, cols[k % 3]), (3.0, cols[(k + 1) % 3])] {
                draw_rectangle(foot.x + dx, foot.y - 4.0, 1.0, 4.0, g);
                draw_rectangle(foot.x + dx - 1.0 + sway, foot.y - 6.0, 3.0, 2.0, c);
            }
        }
    }
}

/// 마을 화단에 핀 꽃(0304 G1·0306, `garden::FLOWER_SPOTS`의 `k`째 자리). 들꽃은 풀 포기 위 같은 빛깔 셋(구운 작은 들꽃과
/// 구별되게 한 무더기로), 나머지는 그 꽃 그림.
pub(super) fn draw_garden_flower(
    sunny: Option<&art::Sunny>,
    plants: Option<&Texture2D>,
    b: crate::garden::Bloom,
    k: usize,
    at: Vec2,
    time: f32,
) {
    use crate::sunny as sn;
    let foot = vec2(at.x.round(), at.y.round() + 4.0);
    if !shadow_pass() {
        draw_ellipse(foot.x, foot.y, 7.0, 2.0, 0.0, SHADOW_SOFT);
    }
    let sway = ((time * 1.1 + k as f32).sin() * 0.6).round();
    match (b, sunny) {
        (crate::garden::Bloom::Meadow, Some(s)) => {
            let set = [sn::FLOWERS_RED, sn::FLOWERS_WHITE, sn::FLOWERS_BLUE][k % 3];
            sn::draw_at_foot(&s.sheet, sn::GRASS[k % 2], foot + vec2(0.0, 1.0), WHITE);
            sn::draw_at_foot(&s.sheet, set[3], foot + vec2(-4.0 + sway, -1.0), WHITE);
            sn::draw_at_foot(&s.sheet, set[3], foot + vec2(4.0, -2.0), WHITE);
            sn::draw_at_foot(&s.sheet, set[2], foot + vec2(sway, 1.0), WHITE);
        }
        _ => draw_bloom(sunny, plants, b, k + 1, foot, sway),
    }
}
