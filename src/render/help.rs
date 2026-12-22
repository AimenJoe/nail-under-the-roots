//! 안내 화면의 힌트 그림(0180): 주제마다 진짜 그림(Naïl·생쥐·허수아비·소품)으로 그 기능의 한 장면을 되풀이한다.
//! 좌표는 그림 칸의 게임 픽셀(왼쪽 위 0,0). 칸 밖으로 나가지 않게 그린다(자르지 않는다).
//! 그림이 없으면(art 없음) 색 동그라미로.

use super::*;
use crate::art::frame as F;
use crate::enemy::Kind;
use crate::help::Pic;

/// 발바닥 줄(칸 위에서). 칸 높이 40 기준(`app/help.rs` PIC_H).
const FLOOR: f32 = 30.0;

fn nail(art: Option<&Art>, col: u32, row: u32, at: Vec2, left: bool) {
    draw_ellipse(at.x, at.y + 6.0, 9.0, 2.6, 0.0, SHADOW_SOFT);
    match art {
        Some(a) => draw_texture_ex(
            &a.nail,
            art::nail_origin(at).x.round(),
            art::nail_origin(at).y.round(),
            WHITE,
            DrawTextureParams {
                source: Some(art::nail_cell(col, row)),
                dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
                flip_x: left,
                ..Default::default()
            },
        ),
        None => draw_circle(at.x, at.y, 6.0, Color::new(0.45, 0.33, 0.26, 1.0)),
    }
}

fn critter(art: Option<&Art>, kind: Kind, frame: u32, at: Vec2, left: bool, tint: Color) {
    draw_ellipse(at.x, at.y + 6.0, 5.0, 2.0, 0.0, SHADOW_SOFT);
    match art.and_then(|a| a.critter(frame, kind.species().sheet_row)) {
        Some(c) => c.draw(
            vec2(at.x, (at.y - 8.0).round() + art::CRITTER_FOOT),
            Vec2::ONE,
            left,
            tint,
        ),
        None => draw_circle(at.x, at.y, 5.0, kind.species().color),
    }
}

/// 돌아온 도토(`DOTO_BACK_ROW`, 새 그림 시트 — 칸 0·1 서기, 4 겨누기, 5 던지기). 그림이 없으면 밤색 동그라미.
fn doto(art: Option<&Art>, frame: u32, at: Vec2, lift: f32, left: bool) {
    kin(art, art::DOTO_BACK_ROW, frame, at, lift, left);
}

fn kongi(art: Option<&Art>, frame: u32, at: Vec2, lift: f32, left: bool) {
    kin(art, art::KONGI_BACK_ROW, frame, at, lift, left);
}

fn momo(art: Option<&Art>, frame: u32, at: Vec2, lift: f32, left: bool) {
    kin(art, art::MOMO_BLOOM_ROW, frame, at, lift, left);
}

/// 고를 수 있는 이웃(모모·도토)을 플레이어 그리기와 같은 발 자리로. `lift` = 뛰는 높이(그림자는 바닥에).
fn kin(art: Option<&Art>, row: u32, frame: u32, at: Vec2, lift: f32, left: bool) {
    draw_ellipse(at.x, at.y + 6.0, 5.0, 2.0, 0.0, SHADOW_SOFT);
    match art.and_then(|a| a.critter(frame, row)) {
        Some(c) => c.draw(
            vec2(at.x, (at.y - 9.0 - lift).round() + art::CRITTER_FOOT),
            Vec2::ONE,
            left,
            WHITE,
        ),
        None => draw_circle(at.x, at.y - lift, 5.0, Color::new(0.72, 0.38, 0.20, 1.0)),
    }
}

/// 도토리 한 알(2×3 + 깍정이).
fn acorn(at: Vec2) {
    let (x, y) = (at.x.round(), at.y.round());
    draw_rectangle(x - 1.0, y - 1.0, 3.0, 3.0, OUTLINE);
    draw_rectangle(x, y, 1.0, 1.0, Color::new(0.80, 0.55, 0.28, 1.0));
    draw_rectangle(
        x - 1.0,
        y - 2.0,
        3.0,
        1.0,
        Color::new(0.45, 0.30, 0.18, 1.0),
    );
}

/// 체력 하트 하나(꽉 참·빔).
fn heart(x: f32, y: f32, full: bool) {
    let c = if full {
        Color::new(0.93, 0.30, 0.38, 1.0)
    } else {
        Color::new(0.30, 0.22, 0.26, 1.0)
    };
    draw_rectangle(x - 1.0, y - 1.0, 7.0, 4.0, OUTLINE);
    draw_rectangle(x, y + 3.0, 5.0, 2.0, OUTLINE);
    draw_rectangle(x + 1.0, y + 5.0, 3.0, 1.0, OUTLINE);
    draw_rectangle(x, y, 2.0, 3.0, c);
    draw_rectangle(x + 3.0, y, 2.0, 3.0, c);
    draw_rectangle(x + 1.0, y + 3.0, 3.0, 2.0, c);
}

/// 별 셋이 머리 위를 돈다(어질어질).
fn dizzy(at: Vec2, t: f32) {
    for i in 0..3 {
        let a = t * 6.0 + i as f32 * std::f32::consts::TAU / 3.0;
        let q = at + vec2(a.cos() * 6.0, a.sin() * 2.0 - 10.0);
        draw_rectangle(
            q.x.round(),
            q.y.round(),
            2.0,
            2.0,
            Color::new(1.0, 0.95, 0.6, 1.0),
        );
    }
}

/// 힌트 그림 한 장의 바탕(0230 R18): 칸 크기·시각·바닥 줄·자주 쓰는 색. 주제마다 함수 하나(`pic_*`).
#[derive(Clone, Copy)]
struct PicCtx<'a> {
    art: Option<&'a Art>,
    w: f32,
    time: f32,
    mid: f32,
    y: f32,
    gold: Color,
    mark: Color,
}

pub(super) fn draw_pic(art: Option<&Art>, pic: Pic, w: f32, h: f32, time: f32) {
    let c = PicCtx {
        art,
        w,
        time,
        mid: w * 0.5,
        y: FLOOR.min(h - 10.0),
        gold: Color::new(1.0, 0.88, 0.45, 0.9),
        mark: Color::new(1.0, 0.95, 0.85, 1.0),
    };
    match pic {
        Pic::Move => pic_move(c),
        Pic::Combo => pic_combo(c),
        Pic::Heavy => pic_heavy(c),
        Pic::Burrow => pic_burrow(c),
        Pic::Parry => pic_parry(c),
        Pic::Special => pic_special(c),
        Pic::Eat => pic_eat(c),
        Pic::Enemy => pic_enemy(c),
        Pic::Loot => pic_loot(c),
        Pic::Camp => pic_camp(c),
        Pic::Gear => pic_gear(c),
        Pic::Break => pic_break(c),
        Pic::Doto => pic_doto(c),
        Pic::Kongi => pic_kongi(c),
        Pic::Run => pic_run(c),
        Pic::Rooms => pic_rooms(c),
        Pic::Signs => pic_signs(c),
        Pic::Map => pic_map(c),
        Pic::Road => pic_road(c),
        Pic::Hazards => pic_hazards(c),
        Pic::Water => pic_water(c),
        Pic::Nodes => pic_nodes(c),
        Pic::Tree => pic_tree(c),
        Pic::Journal => pic_journal(c),
        Pic::Garden => pic_garden(c),
        Pic::Knot => pic_knot(c),
        Pic::Grass => pic_grass(c),
        Pic::Ledge => pic_ledge(c),
        Pic::Read => pic_read(c),
        Pic::Together => pic_together(c),
        Pic::Hands => pic_hands(c),
        Pic::Walkers => pic_walkers(c),
        Pic::RoadLamps => pic_road_lamps(c),
        Pic::Guard => pic_guard(c),
        Pic::Diver => pic_diver(c),
        Pic::Logs => pic_logs(c),
        Pic::Seeps => pic_seeps(c),
        Pic::Boat => pic_boat(c),
        Pic::Sluice => pic_sluice(c),
        Pic::Longhorn => pic_longhorn(c),
        Pic::Snare => pic_snare(c),
        Pic::Rope => pic_rope(c),
        Pic::Ropekeeper => pic_ropekeeper(c),
        Pic::Warden => pic_warden(c),
        Pic::Jay => pic_jay(c),
        Pic::Memory => pic_pickup(c, crate::world::StoryItem::Memory),
        Pic::Quest => pic_pickup(
            c,
            crate::world::StoryItem::Quest(((c.time / 3.2) as u32 % 4) as u8),
        ),
    }
}

fn pic_pickup(c: PicCtx, item: crate::world::StoryItem) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 이야기 물건(실의 기억 0273 A·부탁 물건 B): 조용한 방 가운데 물건 하나 → Naïl이 걸어가 밟으면 반짝이며 사라진다 → 처음부터.
    let ph = time % 3.2;
    let at = vec2((w * 0.66).round(), y + 2.0);
    let walk = (ph / 1.6).min(1.0);
    let x = 18.0 + (at.x - 18.0) * walk;
    if ph < 1.6 {
        fx::draw_story_pickup(item, at, time, false);
        nail(art, 2 + ((time * 10.0) as u32) % 4, 0, vec2(x, y), false);
    } else {
        let k = ((ph - 1.6) / 0.8).min(1.0);
        for i in 0..6 {
            let a = i as f32 * 1.047 + time * 2.0;
            let r = 3.0 + 9.0 * k;
            draw_rectangle(
                (at.x + a.cos() * r).round(),
                (at.y - 6.0 + a.sin() * r * 0.6).round(),
                1.0,
                1.0,
                Color::new(0.95, 0.92, 1.0, 1.0 - k),
            );
        }
        nail(art, 0, 0, vec2(x, y), false);
    }
}

fn pic_move(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 좌우로 걷는다. 발밑 먼지.
    let ph = (time / 2.4).fract();
    let k = if ph < 0.5 { ph * 2.0 } else { 2.0 - ph * 2.0 };
    let x = 16.0 + (w - 32.0) * k;
    let left = ph >= 0.5;
    nail(art, 2 + ((time * 10.0) as u32) % 4, 0, vec2(x, y), left);
    for i in 0..3 {
        let d = ((time * 3.0 + i as f32 * 0.33).fract()) * 6.0;
        let px = x + if left { d + 4.0 } else { -d - 4.0 };
        draw_rectangle(
            px.round(),
            y + 5.0 - d * 0.3,
            1.0,
            1.0,
            Color::new(0.75, 0.62, 0.45, 1.0 - d / 6.0),
        );
    }
}

fn pic_combo(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    // 1·2·3타가 박자(`BEAT_PERIOD`)마다, 끝에 쉼 0.5초. 몸의 고리가 과녁으로 닫히고 닿는 순간 번쩍 + 똑, 그때 친다.
    let p = t::BEAT_PERIOD;
    let ph = time % (3.0 * p + 0.5);
    let at = vec2(mid - 10.0, y);
    critter(art, Kind::Dummy, F::IDLE, at + vec2(18.0, 0.0), true, WHITE);
    let i = (ph / p) as usize;
    if i < 3 {
        let k = (ph - i as f32 * p) / p;
        let hit = k < 0.45;
        let col = if hit {
            if i == 2 {
                2
            } else {
                i as u32
            }
        } else {
            5 + i.min(2) as u32
        };
        nail(art, col, 1, at, false);
        if hit {
            let sweep = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            actors::draw_claw_marks(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                14.0,
                k / 0.45,
                i == 2,
                mark,
                sweep,
            );
        }
        // 박자 고리: 다음 박자까지 닫힌다(마지막 타 뒤엔 없음).
        if i < 2 {
            let r = t::BEAT_RING_START + (t::BEAT_RING_END - t::BEAT_RING_START) * k;
            draw_circle_lines(
                at.x,
                at.y,
                t::BEAT_RING_END,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.3),
            );
            draw_circle_lines(
                at.x,
                at.y,
                r,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.45 + 0.5 * k),
            );
        }
        if k < 0.2 && i > 0 {
            draw_circle_lines(
                at.x,
                at.y,
                t::BEAT_RING_END,
                2.5,
                Color::new(1.0, 1.0, 1.0, 1.0 - k / 0.2),
            );
        }
        // 맞춘 박자 수: 머리 위 음표.
        for n in 0..i {
            let px = at.x - 2.0 + n as f32 * 4.0;
            draw_rectangle(px - 1.0, at.y - 14.0, 2.0, 2.0, WHITE);
            draw_rectangle(px + 1.0, at.y - 17.0, 1.0, 4.0, WHITE);
        }
    } else {
        nail(art, ((time * 2.0) as u32) % 2, 0, at, false);
    }
}

fn pic_heavy(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    // 누르고 있으면 발톱에 빛이 모이고, 떼면 강타 → 허수아비가 벽까지 밀려 쿵.
    let ph = time % 2.0;
    let at = vec2(mid - 18.0, y);
    let wall = w - 8.0;
    draw_rectangle(wall, y - 14.0, 4.0, 22.0, Color::new(0.36, 0.27, 0.22, 1.0));
    if ph < 1.0 {
        let k = (ph / 0.8).min(1.0);
        nail(art, 7, 1, at + vec2(0.0, 1.0), false);
        let claw = at + vec2(7.0, 0.0);
        let pulse = if k >= 1.0 {
            0.7 + 0.3 * (time * 20.0).sin()
        } else {
            k * 0.6
        };
        draw_circle(
            claw.x,
            claw.y,
            2.0 + 3.0 * k,
            Color::new(1.0, 0.95, 0.8, 0.35 * pulse),
        );
        draw_rectangle(claw.x, claw.y, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, pulse));
        critter(art, Kind::Dummy, F::IDLE, at + vec2(20.0, 0.0), true, WHITE);
    } else {
        let k = ((ph - 1.0) / 0.25).min(1.0);
        nail(art, if k < 1.0 { 2 } else { 8 }, 1, at, false);
        if k < 1.0 {
            actors::draw_sector(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                18.0,
                Color::new(1.0, 1.0, 1.0, 0.25 * (1.0 - k)),
            );
            actors::draw_claw_marks(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                18.0,
                k,
                true,
                mark,
                1.0,
            );
        }
        let fly = ((ph - 1.05) / 0.25).clamp(0.0, 1.0);
        let dx = at.x + 20.0 + (wall - 6.0 - at.x - 20.0) * fly;
        critter(art, Kind::Dummy, F::HURT, vec2(dx, y), true, WHITE);
        if fly >= 1.0 && ph < 1.6 {
            let r = (ph - 1.3) * 40.0;
            draw_circle_lines(
                wall - 2.0,
                y,
                3.0 + r.max(0.0),
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.8),
            );
        }
    }
}

fn pic_burrow(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 파고들어 흙더미로 다가가고, 누른 만큼 고리가 자라고, 떼면 솟구쳐 생쥐를 밀어낸다.
    let ph = time % 2.4;
    let mouse = vec2(w - 22.0, y);
    if ph < 0.3 {
        nail(art, 0, 0, vec2(16.0, y), false);
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    } else if ph < 1.5 {
        let k = (ph - 0.3) / 1.2;
        let x = 16.0 + (mouse.x - 22.0) * k.min(0.6) / 0.6;
        nail(art, ((time * 14.0) as u32) % 2, 2, vec2(x, y), false);
        if k > 0.6 {
            let c = ((k - 0.6) / 0.4).min(1.0);
            draw_circle_lines(
                x,
                y + 2.0,
                6.0 + 10.0 * c,
                1.0,
                Color::new(0.75, 0.55, 0.38, 0.5 + 0.4 * c),
            );
        }
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    } else {
        let k = ((ph - 1.5) / 0.35).min(1.0);
        let x = 16.0 + (mouse.x - 22.0);
        let pop = (4.0 * (k * std::f32::consts::PI).sin()).round();
        nail(art, 2, 1, vec2(x, y - pop), false);
        draw_circle_lines(
            x,
            y,
            6.0 + 12.0 * k,
            1.5,
            Color::new(1.0, 1.0, 1.0, 1.0 - k),
        );
        let push = (6.0 * k).min(6.0);
        critter(
            art,
            Kind::FieldMouse,
            F::HURT,
            mouse + vec2(push, 0.0),
            true,
            WHITE,
        );
        if ph > 1.7 {
            dizzy(mouse + vec2(push, 0.0), time);
        }
    }
}

fn pic_parry(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        y,
        gold,
        ..
    } = c;
    // 예고 띠가 가운데 줄에서 넓어지고, 다 차기 직전에 치면 튕겨 낸다(불똥 + 어질어질).
    let ph = time % 2.2;
    let at = vec2(18.0, y);
    let start = vec2(w - 18.0, y);
    if ph < 1.0 {
        let k = ph;
        fx::draw_tele_lane(start - vec2(6.0, 0.0), at + vec2(8.0, 0.0), 5.0, k);
        let shake = if ((time * 60.0) as i32) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        critter(
            art,
            Kind::FieldMouse,
            F::CROUCH,
            start + vec2(shake, 0.0),
            true,
            Color::new(1.0, 0.6, 0.6, 1.0),
        );
        nail(art, 0, 0, at, false);
    } else if ph < 1.15 {
        let k = (ph - 1.0) / 0.15;
        critter(
            art,
            Kind::FieldMouse,
            F::STRIKE,
            start + (at + vec2(12.0, 0.0) - start) * k,
            true,
            WHITE,
        );
        nail(art, 5, 1, at, false);
    } else {
        let k = ((ph - 1.15) / 0.3).min(1.0);
        nail(art, if k < 0.5 { 0 } else { 8 }, 1, at, false);
        let hit = at + vec2(10.0, 0.0);
        if k < 1.0 {
            for i in 0..6 {
                let a = i as f32 * 1.05;
                let q = hit + vec2(a.cos(), a.sin()) * (3.0 + 8.0 * k);
                draw_rectangle(q.x.round(), q.y.round(), 1.0, 1.0, gold);
            }
        }
        let back = at + vec2(12.0, 0.0) + vec2(20.0 * k, 0.0);
        critter(art, Kind::FieldMouse, F::HURT, back, true, WHITE);
        dizzy(back, time);
    }
}

fn pic_special(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 게이지가 차면 드릴이 되어 화면을 가로지른다. 생쥐 둘이 튕겨 나간다.
    let ph = time % 2.2;
    let gx = 6.0;
    draw_rectangle(gx - 1.0, 3.0, 32.0, 4.0, OUTLINE);
    let g = (ph / 0.8).min(1.0);
    draw_rectangle(gx, 4.0, 30.0 * g, 2.0, Color::new(1.0, 0.55, 0.25, 1.0));
    let m1 = vec2(mid, y);
    let m2 = vec2(mid + 22.0, y);
    if ph < 0.9 {
        nail(art, 0, 0, vec2(14.0, y), false);
        critter(art, Kind::FieldMouse, F::IDLE, m1, true, WHITE);
        critter(art, Kind::FieldMouse, F::IDLE, m2, true, WHITE);
    } else {
        let k = ((ph - 0.9) / 0.4).min(1.0);
        let x = 14.0 + (w - 28.0) * k;
        for i in 0..4 {
            let ly = y - 4.0 + i as f32 * 3.0;
            draw_line(
                x - 6.0 - i as f32 * 3.0,
                ly,
                x - 16.0 - i as f32 * 3.0,
                ly,
                1.0,
                Color::new(1.0, 1.0, 1.0, 0.6),
            );
        }
        nail(art, 2, 1, vec2(x, y), false);
        for m in [m1, m2] {
            if x > m.x - 4.0 {
                let up = ((x - m.x) * 0.3).min(8.0);
                critter(
                    art,
                    Kind::FieldMouse,
                    F::HURT,
                    m + vec2(4.0, -up),
                    true,
                    WHITE,
                );
            } else {
                critter(art, Kind::FieldMouse, F::IDLE, m, true, WHITE);
            }
        }
    }
}

fn pic_eat(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 산딸기를 세 입에 먹으면 하트가 하나 찬다. 지렁이는 다 채운다.
    let ph = time % 2.4;
    let at = vec2(mid - 14.0, y);
    nail(art, ((time * 2.0) as u32) % 2, 0, at, false);
    let eaten = ((ph - 0.3) / 0.9).clamp(0.0, 1.0);
    if eaten < 1.0 {
        let s = 1.0 - (eaten * 3.0).floor() / 3.0;
        if s > 0.0 {
            props::draw_berry(at.x + 10.0, at.y + 1.0, s.max(0.34), 1.0);
        }
    }
    let full = if eaten >= 1.0 { 3 } else { 2 };
    for i in 0..3 {
        heart(at.x - 10.0 + i as f32 * 8.0, at.y - 18.0, i < full);
    }
    if eaten >= 1.0 && ph < 1.6 {
        let k = (ph - 1.2) / 0.4;
        draw_circle_lines(
            at.x + 9.0,
            at.y - 16.0,
            2.0 + 6.0 * k,
            1.0,
            Color::new(1.0, 1.0, 1.0, 1.0 - k),
        );
    }
    // 오른쪽: 지렁이(들고 있다가 쓰러지면 저절로).
    let wx = w - 24.0;
    let wig = ((time * 4.0).sin() * 1.0).round();
    for i in 0..5 {
        draw_rectangle(
            wx + i as f32 * 3.0,
            y + 2.0 + if i % 2 == 0 { wig } else { -wig },
            3.0,
            2.0,
            Color::new(0.95, 0.62, 0.62, 1.0),
        );
    }
    for i in 0..3 {
        heart(wx - 2.0 + i as f32 * 8.0, y - 10.0, true);
    }
}

fn pic_enemy(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 왼쪽: 돌진할 길의 띠가 넓어져 테두리와 한 덩어리가 되는 순간 돌진(띠 = 받아칠 수 있다).
    // 오른쪽: 내려앉을 자리의 원이 진해져 테두리와 같아지는 순간(진홍 X = 피한다). 둘은 같은 박자로.
    let k = (time % 1.6 / 1.3).min(1.0);
    let m = vec2(12.0, y - 6.0);
    fx::draw_tele_lane(m + vec2(7.0, 0.0), m + vec2(mid - 14.0, 0.0), 4.0, k);
    critter(
        art,
        Kind::FieldMouse,
        F::CROUCH,
        m,
        false,
        Color::new(1.0, 0.6, 0.6, 1.0),
    );
    let at = vec2(w - 22.0, y);
    let r = 10.0;
    fx::draw_tele_disk(at, r, k);
    if k >= 1.0 {
        draw_circle_lines(at.x, at.y, r, 2.0, Color::new(1.0, 1.0, 1.0, 0.9));
    }
}

/// 안내 그림에 놓을 줍는 것. `Loot::place`는 날갯짓·빛·반짝임의 박자(`phase`)를 무작위로 뽑는데, 그림은 프레임마다 새로
/// 만드니 박자가 매 프레임 바뀌어 초당 60번 깜빡였다(사장 "아직도 굉장히 빠르다" — 빠르기를 0.4 → 0.2로 늦춰도 그대로였던
/// 까닭). 박자를 고정한다.
fn still_loot(kind: loot::LootKind, at: Vec2, phase: f32) -> loot::Loot {
    let mut l = loot::Loot::place(kind, at);
    l.phase = phase;
    l
}

fn pic_loot(c: PicCtx) {
    let PicCtx { w, time, y, .. } = c;
    // 반딧불(재주) · 씨앗(가게) · 뿌리 심장(최대 체력).
    let xs = [w * 0.2, w * 0.5, w * 0.8];
    for (i, k) in [
        loot::LootKind::Glowbug,
        loot::LootKind::Seed,
        loot::LootKind::RootHeart,
    ]
    .into_iter()
    .enumerate()
    {
        let l = still_loot(k, vec2(xs[i], y), i as f32 * 0.31);
        props::draw_loot(&l, 1.0, time, false);
    }
}

fn pic_camp(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 모닥불(저장) 옆에서 쉬고, 포포의 좌판에서 산다.
    props::draw_campfire(Rect::new(mid - 8.0, y - 4.0, 16.0, 16.0), time);
    props::draw_stall(Rect::new(w - 30.0, y - 4.0, 16.0, 16.0));
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(18.0, y), false);
}

fn pic_gear(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 상자에 다가가면 열리고 발톱이 나온다.
    let ph = time % 2.6;
    let chest = Rect::new(w - 34.0, y - 4.0, 16.0, 16.0);
    let open = ph > 1.0;
    let x = 14.0 + (chest.x - 24.0) * (ph / 1.0).min(1.0);
    props::draw_chest(art.and_then(|a| a.props.as_ref()), chest, open, time);
    nail(
        art,
        if ph < 1.0 {
            2 + ((time * 10.0) as u32) % 4
        } else {
            0
        },
        0,
        vec2(x, y),
        false,
    );
    if open {
        let rise = ((ph - 1.0) / 0.5).min(1.0) * 12.0;
        props::draw_pickup(
            &world::Pickup {
                pos: vec2(chest.center().x, chest.y - rise + 8.0),
                item: world::Gift::Weapon(1),
                age: 1.0,
            },
            time,
        );
    }
}

fn pic_rooms(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 가운데 Naïl, 오른쪽 땅이 부풀다 들쥐가 솟는다(물결·버티기 — 솟는 동안은 맞지 않는다). 왼쪽 문 안쪽 바닥엔 씨앗 표지.
    let ph = time % 2.4;
    nail(art, 0, 0, vec2(mid, y), false);
    let at = vec2(w - 26.0, y);
    if ph < 1.0 {
        actors::draw_dig_mound(at, t::MOMO_DIG_TRACK + ph, 1.0, time);
    } else {
        let k = ((ph - 1.0) / 0.15).min(1.0);
        critter(
            art,
            Kind::FieldMouse,
            F::IDLE,
            at - vec2(0.0, 4.0 * (1.0 - k)),
            true,
            WHITE,
        );
    }
    // 문 곁 바닥에 새긴 씨앗 표지(0259 — 떠다니지 않는다).
    props::draw_floor_sign(
        vec2(18.0, y - 6.0),
        crate::dungeon::Bounty::Seeds,
        false,
        time,
    );
}

fn pic_break(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    // 흙더미를 치면 깨지고, 운이 좋으면 산딸기가 튀어나온다.
    let ph = time % 2.2;
    let at = vec2(mid - 14.0, y);
    let thing = Rect::new(mid, y - 4.0, 16.0, 16.0);
    let k = ((ph - 0.6) / 0.25).clamp(0.0, 1.0);
    nail(
        art,
        if ph > 0.6 && ph < 0.85 { 1 } else { 0 },
        if ph > 0.6 && ph < 0.85 { 1 } else { 0 },
        at,
        false,
    );
    if ph < 0.6 {
        props::draw_breakable(
            art.and_then(|a| a.props.as_ref()),
            crate::room::Breakable::Mound,
            thing,
            time,
        );
    } else {
        if k < 1.0 {
            actors::draw_claw_marks(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                14.0,
                k,
                false,
                mark,
                1.0,
            );
        }
        let c = thing.center();
        let d = ((ph - 0.6) / 0.4).min(1.0);
        for i in 0..5 {
            let a = -0.4 - i as f32 * 0.55;
            let q = c + vec2(a.cos(), a.sin()) * 10.0 * d + vec2(0.0, 8.0 * d * d);
            if d < 1.0 {
                draw_rectangle(
                    q.x.round(),
                    q.y.round(),
                    2.0,
                    2.0,
                    Color::new(0.55, 0.40, 0.28, 1.0),
                );
            }
        }
        let b = ((ph - 0.7) / 0.4).clamp(0.0, 1.0);
        let hop = (10.0 * (b * std::f32::consts::PI).sin()).round();
        props::draw_berry(c.x + 6.0 * b, c.y + 2.0 - hop, 1.0, 1.0);
    }
}

fn pic_doto(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 셋을 던진다(셋째는 부채꼴) → 생쥐가 달려들면 뒤로 뛰어 물러난다 → 묻어 둔 도토리가 생쥐 밑에서 터진다.
    let ph = time % 3.0;
    let me = vec2(14.0, y);
    let foe_home = vec2(w - 16.0, y);
    if ph < 1.2 {
        let k = (ph % 0.4) / 0.4;
        let n = (ph / 0.4) as usize;
        doto(art, if k < 0.3 { 5 } else { 0 }, me, 0.0, false);
        let target = foe_home;
        let fan: &[f32] = if n == 2 { &[-5.0, 0.0, 5.0] } else { &[0.0] };
        for dy in fan {
            let p = me.lerp(target + vec2(0.0, *dy), k) + vec2(6.0 * (1.0 - k), -4.0);
            if k < 0.9 {
                acorn(p);
            }
        }
        let hit = k > 0.85;
        critter(
            art,
            Kind::FieldMouse,
            if hit { F::HURT } else { F::IDLE },
            foe_home,
            true,
            WHITE,
        );
    } else if ph < 2.0 {
        // 달려든다 — 뒤로 뛴다(겨눈 쪽은 그대로, 몸은 왼쪽으로).
        let k = (ph - 1.2) / 0.8;
        let foe = foe_home.lerp(vec2(mid, y), k.min(1.0));
        critter(
            art,
            Kind::FieldMouse,
            F::WALK + ((time * 10.0) as u32) % 2,
            foe,
            true,
            WHITE,
        );
        let back = (k * 1.6).min(1.0);
        let lift = (back * std::f32::consts::PI).sin() * 7.0;
        doto(
            art,
            if back < 1.0 { 5 } else { 0 },
            me + vec2(-6.0 * back, 0.0),
            lift,
            false,
        );
        // 뛰기 전에 발밑에 묻어 둔 셋.
        for i in 0..3 {
            let b = vec2(mid - 10.0 + i as f32 * 10.0, y + 4.0);
            draw_rectangle(b.x - 2.0, b.y, 4.0, 1.0, Color::new(0.45, 0.30, 0.18, 1.0));
        }
    } else {
        // 터진다: 묻은 자리에서 고리, 생쥐가 튕긴다.
        let k = ((ph - 2.0) / 0.5).min(1.0);
        doto(art, 0, me + vec2(-6.0, 0.0), 0.0, false);
        for i in 0..3 {
            let b = vec2(mid - 10.0 + i as f32 * 10.0, y + 3.0);
            draw_circle_lines(
                b.x,
                b.y,
                2.0 + 7.0 * k,
                1.0,
                Color::new(1.0, 0.75, 0.35, 1.0 - k),
            );
        }
        critter(
            art,
            Kind::FieldMouse,
            F::HURT,
            vec2(mid + 4.0 * k, y - 5.0 * k),
            true,
            WHITE,
        );
    }
}

fn pic_kongi(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 생쥐가 달려든다 → 콩이가 웅크려 받으면 생쥐가 튕겨 어질 → 콩이가 공이 되어 굴러 박는다(0372).
    let ph = time % 3.2;
    let me = vec2(mid - 14.0, y);
    let foe_home = vec2(w - 16.0, y);
    let ring = |at: Vec2, k: f32| {
        draw_circle_lines(
            at.x,
            at.y,
            3.0 + 8.0 * k,
            1.0,
            Color::new(1.0, 1.0, 1.0, 1.0 - k),
        );
    };
    if ph < 1.0 {
        // 달려든다 — 닿기 전에 웅크린다.
        let k = ph / 1.0;
        let foe = foe_home.lerp(me + vec2(10.0, 0.0), k);
        critter(
            art,
            Kind::FieldMouse,
            F::WALK + ((time * 10.0) as u32) % 2,
            foe,
            true,
            WHITE,
        );
        kongi(
            art,
            if k > 0.55 { F::BALL } else { F::IDLE },
            me,
            0.0,
            false,
        );
    } else if ph < 1.8 {
        // 튕긴다: 흰 고리, 생쥐는 뒤로 밀려 어질.
        let k = ((ph - 1.0) / 0.8).min(1.0);
        kongi(art, F::BALL, me, 0.0, false);
        ring(me + vec2(5.0, -3.0), (k * 2.0).min(1.0));
        let back = 1.0 - (1.0 - k) * (1.0 - k);
        critter(
            art,
            Kind::FieldMouse,
            F::HURT,
            me + vec2(10.0 + 18.0 * back, 0.0),
            true,
            WHITE,
        );
    } else {
        // 굴러 박는다: 공 칸을 번갈아 앞으로, 맞은 생쥐는 날아간다.
        let k = ((ph - 1.8) / 1.0).min(1.0);
        let foe = me + vec2(28.0, 0.0);
        let roll_to = foe - vec2(8.0, 0.0);
        let at = me.lerp(roll_to, (k * 2.5).min(1.0));
        let hit = k * 2.5 >= 1.0;
        kongi(art, F::BALL + ((time * 16.0) as u32) % 2, at, 0.0, false);
        if hit {
            let fly = ((k * 2.5 - 1.0) / 1.5).min(1.0);
            ring(foe, fly);
            critter(
                art,
                Kind::FieldMouse,
                F::HURT,
                foe + vec2(16.0 * fly, -6.0 * (fly * std::f32::consts::PI).sin()),
                true,
                WHITE,
            );
        } else {
            critter(art, Kind::FieldMouse, F::HURT, foe, true, WHITE);
        }
    }
}

fn pic_run(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 모모가 깡충 → 쥔 채 달리고(앞 바닥에 내려앉을 자리, 0211) → 떼면 그 자리로 멀리 뛰어 생쥐 곁을 밟는다(0209).
    let ph = time % 2.8;
    let start = 12.0;
    let run_end = mid - 6.0;
    let land = w - 36.0;
    let mouse = vec2(w - 18.0, y);
    let arc = |k: f32, h: f32| (k * std::f32::consts::PI).sin() * h;
    if ph < 0.35 {
        let k = ph / 0.35;
        momo(art, 3, vec2(start + 12.0 * k, y), arc(k, 7.0), false);
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    } else if ph < 1.25 {
        let k = (ph - 0.35) / 0.9;
        let x = start + 12.0 + (run_end - start - 12.0) * k;
        // 달리는 동안 내려앉을 자리(0211): 늘 같은 거리 앞, 밟기 둘레.
        let ahead = land - run_end;
        draw_circle_lines(
            (x + ahead).round(),
            y + 6.0,
            10.0,
            1.0,
            Color::new(1.0, 0.78, 0.86, if k > 0.25 { 0.9 } else { 0.35 }),
        );
        momo(art, 2 + ((time * 16.0) as u32) % 2, vec2(x, y), 0.0, false);
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    } else if ph < 1.75 {
        let k = (ph - 1.25) / 0.5;
        let x = run_end + (land - run_end) * k;
        momo(art, 3, vec2(x, y), arc(k, 12.0), false);
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    } else {
        let k = ((ph - 1.75) / 0.4).min(1.0);
        momo(art, 0, vec2(land, y), 0.0, false);
        draw_circle_lines(
            land,
            y + 3.0,
            4.0 + 14.0 * k,
            1.5,
            Color::new(1.0, 0.85, 0.9, 1.0 - k),
        );
        critter(
            art,
            Kind::FieldMouse,
            F::HURT,
            mouse + vec2(6.0 * k, 0.0),
            true,
            WHITE,
        );
    }
}

fn pic_tree(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 반딧불이 큰 나무로 올라가 재주를 깨운다.
    let tx = w - 28.0;
    let trunk = Color::new(0.40, 0.27, 0.21, 1.0);
    draw_rectangle(tx - 3.0, y - 14.0, 6.0, 20.0, trunk);
    draw_circle(tx, y - 18.0, 10.0, Color::new(0.30, 0.55, 0.30, 1.0));
    draw_circle(tx - 6.0, y - 14.0, 7.0, Color::new(0.36, 0.62, 0.34, 1.0));
    draw_circle(tx + 6.0, y - 13.0, 7.0, Color::new(0.33, 0.58, 0.32, 1.0));
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(18.0, y), false);
    for i in 0..4 {
        let k = (time * 0.6 + i as f32 * 0.25).fract();
        let p = vec2(24.0, y - 4.0)
            + (vec2(tx, y - 18.0) - vec2(24.0, y - 4.0)) * k
            + vec2(0.0, -(k * std::f32::consts::PI).sin() * 8.0);
        let l = still_loot(loot::LootKind::Glowbug, p, i as f32 * 0.23);
        props::draw_loot(&l, 1.0, time, false);
    }
}

fn pic_signs(c: PicCtx) {
    use crate::dungeon::Bounty;
    let PicCtx { w, time, .. } = c;
    // 문 안쪽 바닥에 새긴 표지 넷(0259·0263): 씨앗·반딧불·산딸기·상자. 뒤의 둘은 붉은 겹테(물결·버티기 방).
    // 상자 표지는 버티기 방에만 — 그래서 늘 겹테.
    for (i, (b, hard)) in [
        (Bounty::Seeds, false),
        (Bounty::Glowbugs, false),
        (Bounty::Berry, true),
        (Bounty::Gift, true),
    ]
    .into_iter()
    .enumerate()
    {
        // 겹테(반지름 14)가 서로 닿지 않게 뒤의 둘은 조금 더 벌린다.
        let x = (w * [0.12, 0.34, 0.6, 0.86][i]).round();
        props::draw_floor_sign(vec2(x, 20.0), b, hard, time);
    }
}

/// 굴 지도(0315): 미니맵을 크게 한 장 — 가 본 방 셋(시작·샘·지금 방), 문 너머의 윤곽 둘(씨앗 점·붉은 윤곽의 산딸기 점).
fn pic_map(c: PicCtx) {
    use crate::dungeon::{Bounty, Known, Mark, RoomKind};
    let PicCtx { w, time, y, .. } = c;
    let room = |at, known, kind, bounty, doors| Mark {
        at,
        known,
        kind,
        bounty,
        doors,
        gates: crate::dungeon::MID_GATES,
        hall: crate::dungeon::Hall::NONE,
    };
    let (v, g) = (Known::Visited, Known::Glimpsed);
    let marks = [
        room(
            (0, 0),
            v,
            Some(RoomKind::Start),
            None,
            [false, true, false, false],
        ),
        room(
            (1, 0),
            Known::Here,
            Some(RoomKind::Combat),
            None,
            [false, true, true, true],
        ),
        room((2, 0), g, None, Some((Bounty::Seeds, false)), [false; 4]),
        room(
            (1, 1),
            v,
            Some(RoomKind::Rest),
            None,
            [true, true, false, false],
        ),
        room((2, 1), g, None, Some((Bounty::Berry, true)), [false; 4]),
    ];
    let st = minimap::Style {
        cell: vec2(16.0, 10.0),
        gap: vec2(5.0, 4.0),
    };
    let size = minimap::size(&marks, st);
    let o = vec2(((w - size.x) / 2.0).round(), (y - size.y).round());
    minimap::draw(
        &|r, col| draw_rectangle(r.x, r.y, r.w, r.h, col),
        &marks,
        o,
        st,
        time,
    );
}

fn pic_road(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 샘(밟으면 다 낫는다) · 상자(곁에서 공격 버튼) · 끝방의 내려가는 구멍(곁에서 버튼).
    let ph = time % 3.0;
    let spring = world::Spring {
        pos: vec2(25.0, y - 6.0),
        drunk: false,
    };
    props::draw_spring(art.and_then(|a| a.hub.as_ref()), &spring, time);
    let chest = Rect::new(58.0, y - 12.0, 16.0, 16.0);
    let open = ph > 1.2;
    props::draw_chest(art.and_then(|a| a.props.as_ref()), chest, open, time);
    // Naïl은 상자 오른쪽에서 왼쪽을 보고 친다(열기). 열린 뒤엔 서 있다.
    let hit = (0.8..1.2).contains(&ph);
    nail(art, 0, u32::from(hit), vec2(84.0, y), true);
    props::draw_exit(vec2(w - 18.0, y - 5.0), time, true);
}

fn pic_hazards(c: PicCtx) {
    let PicCtx {
        w, time, mid, y, ..
    } = c;
    // 가시뿌리 덤불 · 무너지는 천장(떨어질 자리가 진해지다 돌) · 흰 실 그물.
    fx::draw_thorn(vec2(20.0, y - 6.0), time, 1.0);
    let k = (time % 1.6 / 1.3).min(1.0);
    let at = vec2(mid, y - 6.0);
    draw_ellipse(
        at.x,
        at.y,
        11.0 * (0.35 + 0.65 * k),
        7.7 * (0.35 + 0.65 * k),
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.18 + 0.27 * k),
    );
    fx::draw_tele_disk(at, 10.0, k);
    if k > 0.6 {
        // 위에서 떨어지는 돌(칸 안에서만).
        let h = ((1.0 - k) / 0.4) * (at.y - 6.0);
        let p = vec2(at.x, at.y - 3.0 - h).round();
        draw_circle(p.x, p.y, 4.0, OUTLINE);
        draw_circle(p.x, p.y, 3.0, Color::new(0.46, 0.42, 0.44, 1.0));
    }
    fx::draw_web(vec2(w - 20.0, y - 6.0), time, 0.6);
}

/// 굴의 물 한 덩어리(그림 전용): 지형 굽기 `terrain::water_px`와 같은 색·같은 층 — 위 물가는 땅이 물로 떨어지는 면 2px +
/// 그늘 3px, 아래 물가는 밝은 물결 1px, 옆은 어두운 테, 가운데는 물빛에 옅은 빛 점.
fn water_patch(x0: f32, y0: f32, w: f32, h: f32) {
    let rgb = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    let row = |y: f32, hh: f32, c: Color| draw_rectangle(x0, y0 + y, w, hh, c);
    row(0.0, h, rgb(46, 100, 118));
    row(0.0, 1.0, rgb(86, 94, 106));
    row(1.0, 1.0, rgb(58, 64, 76));
    row(2.0, 3.0, rgb(30, 70, 88));
    row(h - 2.0, 1.0, rgb(30, 70, 88));
    row(h - 1.0, 1.0, rgb(150, 196, 206));
    draw_rectangle(x0, y0 + 2.0, 1.0, h - 2.0, rgb(24, 44, 56));
    draw_rectangle(x0 + w - 1.0, y0 + 2.0, 1.0, h - 2.0, rgb(24, 44, 56));
    // 빛 그물 대신 띄엄띄엄 밝은 점(잡음 없이 고정 자리).
    let lite = rgb(66, 128, 144);
    let mut k = 0;
    let mut x = 4.0;
    while x < w - 3.0 {
        let yy = 6.0 + ((k * 5) % (h as i32 - 9).max(1)) as f32;
        draw_rectangle(x0 + x, y0 + yy, 2.0, 1.0, lite);
        x += 7.0;
        k += 1;
    }
}

fn pic_water(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 물살 다섯 칸(오른쪽으로 흐른다) 위의 Naïl이 흐르는 쪽으로 밀려 내려간다 · 오른쪽은 고인 웅덩이 위 소금쟁이의 물결.
    // 물 바닥은 굴과 같은 색(`water_patch`), 흐르는 줄은 굴과 같은 `draw_stream`(바닥은 이미 그렸으니 baked).
    let cells = 5;
    let (x0, top, band) = (8.0, y - 13.0, 18.0);
    water_patch(x0, top, cells as f32 * 16.0, band);
    for i in 0..cells {
        let back = if i == 0 {
            fx::StreamEnd::Wall
        } else {
            fx::StreamEnd::Open
        };
        let front = if i == cells - 1 {
            fx::StreamEnd::Floor
        } else {
            fx::StreamEnd::Open
        };
        let at = vec2(x0 + 8.0 + i as f32 * 16.0, top + 9.0);
        fx::draw_stream(at, vec2(1.0, 0.0), time, back, front, true);
    }
    let ph = (time / 2.4).fract();
    nail(art, 0, 0, vec2(x0 + 10.0 + ph * 56.0, y - 4.0), false);
    // 고인 웅덩이(밀지 않는다) — 굴의 `pool_patches`처럼 칸 둘.
    let strider = vec2(w - 26.0, y - 2.0);
    water_patch(strider.x - 16.0, top + 2.0, 32.0, band - 2.0);
    fx::draw_pool_glint(vec2(strider.x - 8.0, top + 10.0), time, true);
    let k = (time / 1.6).fract();
    let r = 3.0 + k * 18.0;
    let fade = 1.0 - k;
    draw_circle_lines(
        strider.x,
        strider.y,
        r,
        2.0,
        Color::new(0.82, 0.94, 1.0, 0.85 * fade),
    );
    if r > 6.0 {
        draw_circle_lines(
            strider.x,
            strider.y,
            r - 5.0,
            1.0,
            Color::new(0.55, 0.78, 0.92, 0.5 * fade),
        );
    }
    critter(art, Kind::Strider, F::STRIKE, strider, true, WHITE);
}

/// 통나무(0365): 배 판자 위로 띠가 오른쪽(흐르는 쪽)에서 차고 → 통나무가 굴러오고 → Naïl이 오는 쪽을 보고 닿기 직전에
/// 쳐서 쪼갠다(나뭇조각이 튄다). 판자·통나무는 게임과 같은 색·꼴(`render/wild.rs`).
fn pic_logs(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        y,
        mark,
        ..
    } = c;
    let (x0, x1) = (6.0, w - 6.0);
    // 판자 셋.
    for r in 0..3 {
        let yy = y - 14.0 + r as f32 * 6.0;
        draw_rectangle(x0, yy, x1 - x0, 6.0, Color::new(0.36, 0.24, 0.15, 1.0));
        draw_rectangle(x0, yy, x1 - x0, 5.0, Color::new(0.60, 0.43, 0.27, 1.0));
        draw_rectangle(x0, yy, x1 - x0, 1.0, Color::new(0.70, 0.52, 0.33, 1.0));
    }
    let at = vec2(x0 + 20.0, y);
    let lane = y - 7.0;
    let ph = time % 3.4;
    let warn = 1.2;
    let hit_x = at.x + 16.0 + t::LOG_HALF_LEN;
    if ph < warn {
        let k = (ph / (warn - t::TELE_FULL_HOLD)).min(1.0);
        fx::draw_tele_lane(vec2(x1 - 2.0, lane), vec2(x0 + 2.0, lane), 5.0, k);
        nail(art, 0, 0, at, false);
        return;
    }
    let roll = ph - warn;
    let lx = x1 - 2.0 - roll * 110.0;
    if lx > hit_x {
        fx::draw_tele_lane(
            vec2(lx - t::LOG_HALF_LEN, lane),
            vec2(x0 + 2.0, lane),
            5.0,
            1.0,
        );
        super::wild::draw_log(vec2(lx, lane), roll * 40.0);
        nail(art, 0, 0, at, false);
        return;
    }
    // 쪼갠다: 치는 칸 → 조각 둘이 위아래로 갈라져 튀고 나뭇조각이 흩어진다.
    let k = ((hit_x - lx) / 60.0).min(1.0);
    let striking = k < 0.3;
    nail(art, if striking { 0 } else { 5 }, 1, at, false);
    if striking {
        actors::draw_claw_marks(
            at + vec2(2.0, 0.0),
            vec2(1.0, 0.0),
            16.0,
            k / 0.3,
            false,
            mark,
            1.0,
        );
    }
    let fade = 1.0 - k;
    if fade > 0.05 {
        let half = |dy: f32, col: Color| {
            let q = vec2(hit_x + 4.0 + k * 10.0, lane + dy * (1.0 + k * 10.0));
            draw_rectangle(q.x.round() - 6.0, q.y.round() - 2.0, 12.0, 4.0, col);
        };
        half(-1.0, super::wild::LOG_BARK);
        half(1.0, super::wild::LOG_BARK_DARK);
        for i in 0..6 {
            let a = i as f32 / 6.0 * std::f32::consts::TAU;
            let q = vec2(hit_x, lane) + vec2(a.cos(), a.sin() * 0.7) * (4.0 + k * 22.0);
            draw_rectangle(q.x.round(), q.y.round(), 2.0, 1.0, super::wild::LOG_END);
        }
    }
}

/// 물방개(0363): 웅덩이 곁의 Naïl이 그냥 두 번 치면 물만 튀고(등과 눈만 보인 채 그대로) → 모아서 강타로
/// 물을 내리치면 끌려 나와 뒤집혀 버둥대고 별이 돈다. 물·물결·물보라는 굴과 같은 색(`water_patch`·`SPLASH`).
fn pic_diver(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    let ph = time % 3.6;
    let at = vec2(mid - 22.0, y);
    let bug = vec2(mid + 6.0, y - 1.0);
    water_patch(bug.x - 15.0, y - 11.0, 30.0, 16.0);
    let drops = |k: f32, n: usize| {
        // 물보라: 튄 점들이 포물선으로 올랐다 떨어진다.
        let sp = crate::world::SPLASH;
        for i in 0..n {
            let a = (i as f32 / n as f32 - 0.5) * 2.2;
            let q = bug + vec2(a * 10.0 * k, -14.0 * k + 18.0 * k * k - 2.0);
            draw_rectangle(
                q.x.round(),
                q.y.round(),
                1.0,
                1.0,
                Color::new(sp.r, sp.g, sp.b, 1.0 - k),
            );
        }
    };
    if ph < 1.6 {
        // 그냥 치기 둘: 물만 튄다.
        let i = if ph < 0.8 { 0 } else { 1 };
        let k = (ph - i as f32 * 0.8) / 0.8;
        let hit = k < 0.4;
        nail(art, if hit { i as u32 } else { 5 + i as u32 }, 1, at, false);
        if hit {
            actors::draw_claw_marks(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                14.0,
                k / 0.4,
                false,
                mark,
                if i == 0 { 1.0 } else { -1.0 },
            );
        }
        actors::diver_ripples(bug, time, false);
        critter(art, Kind::DivingBeetle, F::SPECIAL, bug, true, WHITE);
        if (0.1..0.6).contains(&k) {
            drops((k - 0.1) / 0.5, 5);
        }
    } else if ph < 2.4 {
        // 모으기: 발톱에 빛, 물속은 그대로.
        let k = ((ph - 1.6) / 0.6).min(1.0);
        nail(art, 7, 1, at + vec2(0.0, 1.0), false);
        let claw = at + vec2(7.0, 0.0);
        draw_circle(
            claw.x,
            claw.y,
            2.0 + 3.0 * k,
            Color::new(1.0, 0.95, 0.8, 0.35 * k),
        );
        actors::diver_ripples(bug, time, false);
        critter(art, Kind::DivingBeetle, F::SPECIAL, bug, true, WHITE);
    } else {
        // 강타: 물이 크게 튀고, 물방개가 솟아 뒤집혀 버둥.
        let k = ((ph - 2.4) / 0.25).min(1.0);
        nail(art, if k < 1.0 { 2 } else { 8 }, 1, at, false);
        if k < 1.0 {
            actors::draw_claw_marks(
                at + vec2(2.0, 0.0),
                vec2(1.0, 0.0),
                18.0,
                k,
                true,
                mark,
                1.0,
            );
        }
        let up = ((ph - 2.45) / 0.45).clamp(0.0, 1.0);
        let lift = (up * std::f32::consts::PI).sin() * 10.0;
        let flail = if up >= 1.0 {
            ((time * 18.0).sin() * 1.2).round()
        } else {
            0.0
        };
        critter(
            art,
            Kind::DivingBeetle,
            F::DOWN,
            bug + vec2(flail, -lift),
            true,
            WHITE,
        );
        if up < 1.0 {
            drops(up, 8);
        } else {
            dizzy(bug + vec2(0.0, 2.0), time);
        }
    }
}

/// 하늘소(0385): 앞에서 맞선 Naïl이 들이받혀 밀려나고 → 하늘소가 숨을 고르며 등을 보이는 틈에 다가가 등을 친다
/// (센 발톱 자국 둘 = 두 배) → 하늘소가 느리게 돌아선다.
fn pic_longhorn(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    let ph = time % 4.0;
    let horn = vec2(mid + 8.0, y - 1.0);
    let near = vec2(mid - 14.0, y);
    let far = vec2(mid - 34.0, y);
    if ph < 1.3 {
        // 머리를 낮추고(0.7초) 들이받는다 — Naïl이 멀리 밀려난다.
        let lunge = ((ph - 0.7) / 0.15).clamp(0.0, 1.0);
        let back = ((ph - 0.8) / 0.35).clamp(0.0, 1.0);
        let k = 1.0 - (1.0 - back) * (1.0 - back);
        let frame = if ph < 0.7 { F::CROUCH } else { F::STRIKE };
        critter(
            art,
            Kind::Longhorn,
            frame,
            horn - vec2(6.0 * lunge, 0.0),
            true,
            WHITE,
        );
        nail(
            art,
            if back > 0.0 { 9 } else { 5 },
            1,
            near.lerp(far, k),
            false,
        );
    } else if ph < 2.4 {
        // 숨을 고르며 등을 보인다 — Naïl이 다가간다.
        let k = ((ph - 1.5) / 0.6).clamp(0.0, 1.0);
        critter(art, Kind::Longhorn, F::SPECIAL, horn, true, WHITE);
        nail(art, 5, 1, far.lerp(near, k), false);
    } else if ph < 3.2 {
        // 등을 친다: 센 자국 둘, 하늘소는 맞은 칸.
        let k = ((ph - 2.4) / 0.35).min(1.0);
        let hit = ph < 2.9;
        nail(art, if hit { 0 } else { 5 }, 1, near, false);
        critter(
            art,
            Kind::Longhorn,
            if hit { F::HURT } else { F::SPECIAL },
            horn,
            true,
            WHITE,
        );
        if k < 1.0 {
            for side in [1.0, -1.0] {
                actors::draw_claw_marks(
                    near + vec2(4.0, 0.0),
                    vec2(1.0, 0.0),
                    16.0,
                    k,
                    true,
                    mark,
                    side,
                );
            }
        }
    } else {
        // 느리게 돌아선다.
        critter(art, Kind::Longhorn, F::IDLE, horn, true, WHITE);
        nail(art, 5, 1, near, false);
    }
}

/// 덩굴 덫(0422): 볕 든 풀밭의 덫에 Naïl이 감기고 → 물러나 가림막을 펴면 그늘이 덮여 덫이 눕는다 → 그 위를 지나간다.
fn pic_snare(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    let sun = Color::new(0.47, 0.64, 0.30, 1.0);
    let shade = Color::new(0.27, 0.40, 0.25, 1.0);
    let cloth = Color::new(0.80, 0.70, 0.50, 1.0);
    let post = Color::new(0.42, 0.29, 0.18, 1.0);
    let top = y - 22.0;
    draw_rectangle(6.0, top, w - 12.0, 28.0, sun);
    let ph = time % 6.4;
    let trap = vec2((w * 0.58).round(), top + 13.0);
    // 가림막: 3.0초부터 천이 내려와 그늘이 오른쪽 아래로 번진다(불투명한 짙은 풀빛 — 반투명 섞기는 쓰지 않는다).
    let hung = ((ph - 3.0) / 0.5).clamp(0.0, 1.0);
    let rack = vec2(trap.x - 16.0, top + 2.0);
    if hung > 0.0 {
        let sw = (40.0 * hung).round();
        draw_rectangle(rack.x, top + 1.0, sw.min(w - 6.0 - rack.x), 26.0, shade);
    }
    // 덫: 볕이면 3초에 걸쳐 서고, 그늘이면 0.8초 만에 눕는다. 감은 뒤 잠깐은 늘어진다.
    let grow = if ph < 3.5 {
        1.0
    } else {
        (1.0 - (ph - 3.5) / 0.8).max(0.0)
    };
    let held = (1.2..2.3).contains(&ph);
    let snare = crate::vines::Snare {
        cell: (0, 0),
        at: trap - vec2(0.0, 5.0),
        grow,
        up: ph < 3.5,
        rearm: if (1.2..2.8).contains(&ph) { 1.0 } else { 0.0 },
    };
    super::vines::draw_snare(&snare, time);
    // 기둥 둘과 위의 천(펴지면 아래로 드리운다).
    for dx in [0.0, 14.0] {
        draw_rectangle(rack.x + dx, rack.y, 2.0, 12.0, post);
    }
    let drop = (6.0 * hung).round().max(2.0);
    draw_rectangle(rack.x, rack.y - 1.0, 16.0, drop, cloth);
    // Naïl: 다가가 감기고 → 물러섰다가 → 누운 덫 위를 지나간다.
    let stand = vec2(trap.x - 4.0, trap.y);
    let back = vec2(28.0, trap.y);
    let (at, col) = if ph < 1.2 {
        (back.lerp(stand, ph / 1.2), 5)
    } else if held {
        (stand, 9)
    } else if ph < 2.8 {
        (stand.lerp(back, (ph - 2.3) / 0.5), 5)
    } else if ph < 4.5 {
        (back, 5)
    } else {
        (
            back.lerp(vec2(w - 26.0, trap.y), ((ph - 4.5) / 1.5).min(1.0)),
            5,
        )
    };
    nail(art, col, 1, at, false);
    if held {
        let r = 4.0 + (ph - 1.2) * 10.0 % 6.0;
        draw_circle_lines(
            stand.x,
            stand.y - 4.0,
            r,
            1.0,
            Color::new(0.62, 0.80, 0.36, 1.0),
        );
    }
}

/// 길 지도의 칸 하나(그림 전용, 지도 화면의 `draw_node_icon`과 같은 색).
fn route_dot(p: Vec2, kind: crate::route::NodeKind, time: f32) {
    use crate::route::NodeKind;
    let big = kind == NodeKind::Boss;
    let r = if big { 8.0 } else { 6.0 };
    draw_circle(p.x, p.y, r + 1.0, Color::new(0.17, 0.11, 0.16, 1.0));
    draw_circle(p.x, p.y, r, Color::new(0.30, 0.22, 0.20, 1.0));
    let px = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(p.x + x, p.y + y, w, h, c);
    match kind {
        NodeKind::Spring => {
            let c = Color::new(0.45, 0.75, 1.0, 1.0);
            draw_circle(p.x, p.y + 1.0, 2.5, c);
            px(-1.0, -3.0, 2.0, 2.0, c);
        }
        NodeKind::Elite => {
            let c = Color::new(0.75, 0.50, 0.95, 1.0);
            draw_circle_lines(p.x, p.y, 4.0, 1.0, c);
            for (dx, dy) in [(-3.0, -1.0), (-2.0, 1.0), (1.0, -3.0), (2.0, 2.0)] {
                px(dx, dy, 2.0, 1.0, c);
            }
            px(-1.0, -1.0, 2.0, 2.0, Color::new(1.0, 0.25, 0.4, 1.0));
        }
        NodeKind::Boss => {
            let c = Color::new(0.6, 0.35, 0.7, 1.0);
            for dx in [-4.0, -1.0, 2.0] {
                px(dx, -5.0, 2.0, 3.0, c);
            }
            let blink = 0.7 + 0.3 * (time * 3.0).sin();
            px(-2.0, 0.0, 4.0, 2.0, Color::new(1.0, 0.25 * blink, 0.4, 1.0));
        }
        _ => {
            px(-3.0, -1.0, 6.0, 3.0, Color::new(0.05, 0.03, 0.06, 1.0));
            px(-4.0, 2.0, 8.0, 1.0, Color::new(0.55, 0.40, 0.28, 1.0));
        }
    }
}

fn pic_nodes(c: PicCtx) {
    use crate::route::NodeKind;
    let PicCtx { w, time, .. } = c;
    // 왼쪽 위에서 오른쪽 아래로(0156): 굴 → 샘 · 실타래 갈래 → 길의 주인. 지나간 길이 금빛으로 차오른다.
    let a = vec2(14.0, 10.0);
    let b1 = vec2(w * 0.40, 8.0);
    let b2 = vec2(w * 0.40, 30.0);
    let boss = vec2(w - 18.0, 22.0);
    let line = Color::new(0.55, 0.42, 0.32, 1.0);
    for (p, q) in [(a, b1), (a, b2), (b1, boss), (b2, boss)] {
        draw_line(p.x, p.y, q.x, q.y, 1.0, line);
    }
    // 고른 길(굴 → 실타래)이 차오른다.
    let k = (time % 2.4 / 1.6).min(1.0);
    let q = a + (b2 - a) * k;
    draw_line(a.x, a.y, q.x, q.y, 2.0, c.gold);
    route_dot(a, NodeKind::Burrow, time);
    route_dot(b1, NodeKind::Spring, time);
    route_dot(b2, NodeKind::Elite, time);
    route_dot(boss, NodeKind::Boss, time);
}

fn pic_journal(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 발자국이 하나씩 찍히고(목표), 끝에 짐 꾸러미(산딸기)가 놓인다.
    let ph = time % 3.0;
    let steps = ((ph / 0.3) as usize).min(6);
    let foot = Color::new(0.95, 0.85, 0.65, 0.8);
    for i in 0..steps {
        let x = 30.0 + i as f32 * 11.0;
        let yy = y - 4.0 - if i % 2 == 0 { 0.0 } else { 5.0 };
        draw_ellipse(x, yy, 2.5, 1.6, 0.0, foot);
        for t in 0..3 {
            draw_rectangle(x - 2.0 + t as f32 * 1.5, yy - 3.0, 1.0, 1.0, foot);
        }
    }
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(16.0, y), false);
    // 짐 꾸러미: 자루 + 산딸기.
    let bx = w - 22.0;
    draw_ellipse(bx, y - 4.0, 8.0, 7.0, 0.0, OUTLINE);
    draw_ellipse(
        bx,
        y - 4.0,
        7.0,
        6.0,
        0.0,
        Color::new(0.62, 0.48, 0.32, 1.0),
    );
    draw_rectangle(
        bx - 3.0,
        y - 12.0,
        6.0,
        2.0,
        Color::new(0.48, 0.34, 0.22, 1.0),
    );
    if ph > 1.8 {
        props::draw_berry(bx + 8.0, y - 2.0, 1.0, 1.0);
    }
}

fn pic_knot(c: PicCtx) {
    let PicCtx {
        art, time, mid, y, ..
    } = c;
    // 실 고리 곁에 선다(실뜨기 단계 · 실의 꿈).
    props::draw_dream_loop(art.and_then(|a| a.hub.as_ref()), vec2(mid + 14.0, y), time);
    nail(
        art,
        ((time * 2.0) as u32) % 2,
        0,
        vec2(mid - 18.0, y),
        false,
    );
}

fn pic_garden(c: PicCtx) {
    use crate::garden::{Crop, Plot};
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 텃밭 칸 셋: 한 박자마다 한 단계씩(씨앗 → 새싹 → 다 자람), 오른쪽 칸은 산딸기·꽃이 번갈아. Naïl이 곁에서 본다.
    let sunny = art.and_then(|a| a.sunny.as_ref());
    let step = (time / 1.2) as u32;
    for k in 0..3u32 {
        let at = vec2((w * (0.42 + 0.2 * k as f32)).round(), y - 2.0);
        let stage = (step + k) % 3;
        let hub = art.and_then(|a| a.hub.as_ref());
        props::draw_plot_soil(hub, at, stage == 0);
        let crop = if (step / 3).is_multiple_of(2) {
            Crop::Berry
        } else {
            Crop::Flower(crate::garden::Bloom::Pink)
        };
        let plot = match stage {
            0 => Plot::Growing { crop, age: 0 },
            1 => Plot::Growing { crop, age: 1 },
            _ => Plot::Ripe(crop),
        };
        props::draw_crop(
            hub,
            sunny,
            art.and_then(|a| a.plants.as_ref()),
            plot,
            at,
            time,
        );
    }
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(18.0, y), false);
}

/// 큰 풀 한 포기(2px 줄기, 밑동·가운데·끝 세 마디 — 들판의 `draw_grass_row`와 같은 색·같은 꼴).
fn blade(x: f32, base: f32, height: f32, lean: f32, bright: bool) {
    let low = (height * 0.4).floor().max(1.0);
    let upper = height - low;
    let half = (upper * 0.5).floor().max(1.0);
    let (m, t) = ((lean * 0.45).round(), lean.round());
    draw_rectangle(x, base - low, 2.0, low, wild::BLADE_ROOT);
    draw_rectangle(x + m, base - low - half, 2.0, half, wild::BLADE);
    draw_rectangle(x + t, base - height, 2.0, upper - half, wild::BLADE);
    let tip = if bright { 2.0 } else { 1.0 };
    draw_rectangle(x + t, base - height, tip, 2.0, wild::BLADE_TIP);
}

/// 큰 풀 한 줄: 몸(`body`) 곁은 비켜 눕고, 바람(`gust` 0..1)이 오른쪽으로 쓴다.
fn grass_row(x0: f32, x1: f32, base: f32, body: f32, gust: f32, time: f32) {
    let mut x = x0;
    let mut i = 0;
    while x < x1 {
        let h = 9.0 + ((i * 7 + 3) % 6) as f32;
        let d = x + 1.0 - body;
        let near = (1.0 - d.abs() / 12.0).max(0.0);
        let lean = (time * 1.6 + x * 0.35).sin() * 0.7 + gust * 2.6 + d.signum() * 3.5 * near;
        blade(x.round(), base, h, lean, near > 0.4 || gust > 0.55);
        x += 3.0;
        i += 1;
    }
}

fn pic_grass(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 큰 풀을 헤치고 걷는 Naïl(풀이 비켜 눕고 아래 몸은 풀 뒤) · 위로 바람 부스러기가 오른쪽으로 흐르다(2초)
    // 바닥에 가라앉는다(1초) — 가라앉은 동안이 건널 때.
    let ph = time % 3.0;
    let blowing = ph < 2.0;
    let gust = if blowing {
        (ph / 2.0 * std::f32::consts::PI).sin().max(0.0)
    } else {
        0.0
    };
    let x = 14.0 + (w - 28.0) * ((time / 4.0).fract());
    grass_row(4.0, w - 4.0, y + 1.0, x, gust, time);
    nail(art, 2 + ((time * 8.0) as u32) % 4, 0, vec2(x, y), false);
    grass_row(5.0, w - 4.0, y + 8.0, x, gust, time + 0.7);
    for i in 0..7 {
        let seed = i as f32 * 0.37;
        let gx = 6.0 + (i as f32 * 19.0) % (w - 12.0);
        if blowing {
            // 머리가 밝고 꼬리가 긴 줄기(센 바람일수록 길다).
            let fx = (gx + ph * 40.0 + seed * 30.0) % (w - 8.0) + 4.0;
            let fy = (6.0 + (i as f32 * 5.0) % 14.0 + (time * 3.0 + seed * 9.0).sin()).round();
            let len = (2.0 + 4.0 * gust).round();
            draw_rectangle(fx.round() - len, fy, len, 1.0, wild::GUST_TAIL);
            draw_rectangle(fx.round(), fy, 1.0, 1.0, wild::GUST);
        } else {
            draw_rectangle(
                gx.round(),
                y + 9.0 - (i % 3) as f32,
                1.0,
                1.0,
                wild::GUST_TAIL,
            );
        }
    }
}

fn pic_ledge(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 왼쪽 단: 끝에 풀 자락이 늘어진 턱(뛸 수 있다) — Naïl이 끝까지 걸어가 누르고 있으면 아래에 내려앉을 자리가
    // 차오르고, 뛰어내린다. 오른쪽 단: 끝에 말뚝 울타리(막혔다). 3초에 한 번.
    let top = Color::new(0.47, 0.70, 0.36, 1.0);
    let face = Color::new(0.52, 0.38, 0.27, 1.0);
    let face_lo = Color::new(0.40, 0.28, 0.20, 1.0);
    let grass = Color::new(0.38, 0.61, 0.31, 1.0);
    let grass_lo = Color::new(0.27, 0.47, 0.26, 1.0);
    let shade = Color::new(0.17, 0.10, 0.10, 1.0);
    let lip = y - 6.0; // 높은 단의 앞 끝(그림 칸 40px 안에 위아래 둘 다 들게)
    let drop = 6.0;
    // 높은 단 둘(윗면 + 앞면).
    for (x0, x1) in [(2.0, 58.0), (w - 34.0, w - 2.0)] {
        draw_rectangle(x0, lip - 12.0, x1 - x0, 12.0, top);
        draw_rectangle(x0, lip, x1 - x0, drop, face);
        draw_rectangle(x0, lip + drop - 2.0, x1 - x0, 2.0, face_lo);
    }
    // 뛸 턱: 둥근 풀 자락 + 덩굴.
    const TUFT: [f32; 4] = [3.0, 5.0, 5.0, 3.0];
    for u in 0..56 {
        let len = TUFT[u % 4];
        let x = 2.0 + u as f32;
        draw_rectangle(x, lip, 1.0, len - 1.0, grass);
        draw_rectangle(x, lip + len - 1.0, 1.0, 1.0, grass_lo);
        draw_rectangle(x, lip + len, 1.0, 1.0, shade);
    }
    for vx in [12.0, 37.0] {
        draw_rectangle(vx, lip + 3.0, 1.0, 4.0, Color::new(0.22, 0.40, 0.22, 1.0));
    }
    // 막힌 끝: 말뚝 둘 + 처진 새끼줄.
    let post = Color::new(0.47, 0.31, 0.19, 1.0);
    let rope = Color::new(0.86, 0.76, 0.54, 1.0);
    for px in [w - 28.0, w - 10.0] {
        draw_rectangle(px - 1.0, lip - 6.0, 4.0, 7.0, shade);
        draw_rectangle(px, lip - 5.0, 2.0, 5.0, post);
    }
    for i in 0..15 {
        let x = w - 26.0 + i as f32;
        let sag = if (3..12).contains(&i) { 1.0 } else { 0.0 }
            + if (6..9).contains(&i) { 1.0 } else { 0.0 };
        draw_rectangle(x, lip - 5.0 + sag, 1.0, 1.0, rope);
    }
    // Naïl: 단 위를 걷고 → 끝에서 누르고(자리 차오름) → 뛰어내려 → 아래에 선다.
    let ph = time % 3.0;
    let (high, edge, land) = (lip - 6.0, 50.0, vec2(74.0, y));
    let ring = |k: f32| {
        let s = 0.3 + 0.7 * k;
        draw_ellipse(
            land.x,
            land.y + 6.0,
            6.0 * s,
            3.0 * s,
            0.0,
            Color::new(0.05, 0.04, 0.06, 0.3 + 0.2 * k),
        );
        draw_ellipse_lines(
            land.x,
            land.y + 6.0,
            7.0,
            3.5,
            0.0,
            1.0,
            Color::new(1.0, 0.92, 0.66, 0.55 + 0.45 * k),
        );
    };
    if ph < 1.0 {
        let x = 14.0 + (edge - 14.0) * ph;
        nail(art, 2 + ((time * 10.0) as u32) % 4, 0, vec2(x, high), false);
    } else if ph < 1.7 {
        ring(((ph - 1.0) / 0.6).min(1.0));
        nail(
            art,
            2 + ((time * 6.0) as u32) % 2,
            0,
            vec2(edge, high),
            false,
        );
    } else if ph < 2.1 {
        let k = (ph - 1.7) / 0.4;
        let at = vec2(edge + (land.x - edge) * k, high + (land.y - high) * k)
            - vec2(0.0, (k * std::f32::consts::PI).sin() * 6.0);
        ring(1.0);
        nail(art, 3, 0, at, false);
    } else {
        nail(art, 0, 0, land, false);
    }
}

fn pic_read(c: PicCtx) {
    let PicCtx {
        art, time, mid, y, ..
    } = c;
    // 반짝이는 씨앗 곁에서 포포가 병의 물로 손을 적시고(물방울) → 만지고 읽는다 → 읽은 것이 반짝 퍼진다.
    let seed = vec2((mid + 18.0).round(), y + 4.0);
    let popo = vec2(seed.x - 13.0, y);
    let ph = time % 3.2;
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(18.0, y), false);
    wild::draw_read_seed(seed);
    if ph < 1.2 {
        wild::draw_read_glint(seed + vec2(3.0, -5.0), time);
        kin(art, art::POPO_PACK_ROW, F::POPO_WET, popo, 0.0, false);
        for i in 0..3 {
            let k = ((ph * 1.8 + i as f32 * 0.33).fract()) * 7.0;
            draw_rectangle(
                popo.x + 3.0 + i as f32,
                (popo.y - 4.0 + k).round(),
                1.0,
                1.0,
                Color::new(0.62, 0.84, 1.0, 1.0 - k / 7.0),
            );
        }
    } else if ph < 2.3 {
        kin(art, art::POPO_PACK_ROW, F::POPO_READ, popo, 0.0, false);
    } else {
        let k = ((ph - 2.3) / 0.6).min(1.0);
        kin(art, art::POPO_PACK_ROW, F::IDLE, popo, 0.0, false);
        for i in 0..6 {
            let a = i as f32 * 1.047 + time;
            let r = 2.0 + 9.0 * k;
            draw_rectangle(
                (seed.x + a.cos() * r).round(),
                (seed.y - 3.0 + a.sin() * r * 0.6).round(),
                1.0,
                1.0,
                Color::new(1.0, 0.92, 0.66, 1.0 - k),
            );
        }
    }
}

fn pic_hands(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 손 칸이 찬다(옆에 모모의 얼굴) → 모모가 왼쪽 밖에서 훌쩍 뛰어와 → 생쥐를 차 보내고 → 온 쪽으로 돌아간다.
    let ph = time % 3.6;
    let fill = if ph < 1.2 { (ph / 1.1).min(1.0) } else { 0.0 };
    let bar = Rect::new(22.0, 6.0, 26.0, 3.0);
    draw_rectangle(bar.x - 1.0, bar.y - 1.0, bar.w + 2.0, bar.h + 2.0, OUTLINE);
    draw_rectangle(
        bar.x,
        bar.y,
        (bar.w * fill).round(),
        bar.h,
        world::HAND_GLOW,
    );
    let me = vec2(40.0, y);
    nail(art, ((time * 2.0) as u32) % 2, 0, me, false);
    let kicked = ((ph - 1.7) / 0.5).clamp(0.0, 1.0);
    let mouse = vec2(w - 44.0 + 40.0 * kicked, y);
    if kicked < 1.0 || ph < 1.7 {
        critter(art, Kind::FieldMouse, F::IDLE, mouse, true, WHITE);
    }
    let (from, seat) = (vec2(-14.0, y), vec2(58.0, y));
    let hop = |k: f32| (k * std::f32::consts::PI).sin() * 16.0;
    if (1.2..1.6).contains(&ph) {
        let k = (ph - 1.2) / 0.4;
        momo(art, F::CROUCH, from.lerp(seat, k), hop(k), false);
    } else if (1.6..2.2).contains(&ph) {
        momo(art, F::STRIKE, seat, 0.0, false);
    } else if (2.2..2.7).contains(&ph) {
        let k = (ph - 2.2) / 0.5;
        momo(art, F::CROUCH, seat.lerp(from, k), hop(k), true);
    }
}

fn pic_walkers(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 모닥불 곁의 짐 보따리 앞에서 Naïl이 모모로 바뀌어 오른쪽으로 걸어 나간다 → 다음엔 모모가 돌아와 Naïl로.
    let ph = time % 6.0;
    let turn = ph % 3.0;
    let pack = vec2((w / 2.0 - 26.0).round(), y - 2.0);
    draw_friends_pack(pack);
    let k = ((turn - 1.2) / 1.4).clamp(0.0, 1.0);
    let at = vec2(pack.x + 20.0 + k * (w / 2.0 - 8.0), y);
    let step = ((time * 8.0) as u32) % 2;
    // 바뀌는 순간의 흰 먼지 한 번(불투명 점).
    let first = ph < 3.0;
    let changed = turn >= 0.7;
    if first == changed {
        momo(
            art,
            if k > 0.0 { F::WALK * step } else { F::IDLE },
            at,
            0.0,
            false,
        );
    } else {
        nail(
            art,
            if k > 0.0 {
                step
            } else {
                ((time * 2.0) as u32) % 2
            },
            0,
            at,
            false,
        );
    }
    if (0.62..0.86).contains(&turn) {
        let r = 5.0 + (turn - 0.62) * 34.0;
        for i in 0..8 {
            let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * r;
            let q = (at + vec2(0.0, -8.0) + d).round();
            draw_rectangle(q.x, q.y, 2.0, 2.0, PACK_PUFF);
        }
    }
}

const PACK_PUFF: Color = Color::new(0.93, 0.90, 0.80, 1.0);

fn pic_road_lamps(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        mid,
        y,
        ..
    } = c;
    // 라미 곁의 빈 등불 → 반딧불 셋이 날아 들어가 켜지고 → 오른쪽의 지도 조각에도 불빛 하나.
    let ph = time % 4.0;
    let hub = art.and_then(|a| a.hub.as_ref());
    nail(art, ((time * 2.0) as u32) % 2, 0, vec2(26.0, y), false);
    let lamp = vec2(mid - 8.0, y + 5.0);
    if let Some(c) = art.and_then(|a| a.critter(F::IDLE, art::RAMI_ROW)) {
        let at = vec2(mid + 14.0, y);
        draw_ellipse(at.x, at.y + 6.0, 5.0, 2.0, 0.0, SHADOW_SOFT);
        c.draw(
            vec2(at.x, (at.y - 8.0).round() + art::CRITTER_FOOT),
            Vec2::ONE,
            true,
            WHITE,
        );
    }
    let lit = ph > 1.5;
    if lit {
        props::draw_road_lamp(hub, lamp, time, 2);
    } else {
        props::draw_empty_lamp(hub, lamp);
        for k in 0..3 {
            let t = ((ph - k as f32 * 0.25) / 0.9).clamp(0.0, 1.0);
            let q = vec2(34.0, y - 8.0).lerp(lamp + art::HUB_LAMP_GLASS, t)
                - vec2(0.0, (t * std::f32::consts::PI).sin() * 8.0);
            if t < 1.0 {
                draw_rectangle(
                    q.x.round(),
                    q.y.round(),
                    2.0,
                    2.0,
                    Color::new(1.0, 0.94, 0.5, 1.0),
                );
            }
        }
    }
    // 지도 조각: 종이, 길 한 줄, 불빛.
    let p = vec2(w - 34.0, y - 12.0).round();
    draw_rectangle(p.x - 1.0, p.y - 1.0, 26.0, 18.0, OUTLINE);
    draw_rectangle(p.x, p.y, 24.0, 16.0, Color::new(0.95, 0.91, 0.78, 1.0));
    for k in 0..6 {
        let q = p + vec2(3.0 + k as f32 * 3.0, 12.0 - k as f32 * 1.0);
        draw_rectangle(q.x, q.y, 2.0, 1.0, Color::new(0.55, 0.42, 0.30, 1.0));
    }
    if lit {
        let gold = Color::new(0.96, 0.62, 0.16, 1.0);
        let r = if (time * 1.8).sin() > 0.0 { 3.0 } else { 2.0 };
        let q = p + vec2(18.0, 5.0);
        draw_rectangle(q.x - r, q.y, r * 2.0 + 1.0, 1.0, gold);
        draw_rectangle(q.x, q.y - r, 1.0, r * 2.0 + 1.0, gold);
        draw_rectangle(q.x - 1.0, q.y - 1.0, 3.0, 3.0, gold);
    }
}

fn pic_together(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 손 칸(왼쪽 위)이 찬다 → 모모 머리 위에 맞잡은 손 → 생쥐 둘레가 고리에 들려 뜨고 → 모모가 한 줄로 차 보낸다.
    let ph = time % 3.2;
    let fill = (ph / 1.2).min(1.0);
    let bar = Rect::new(6.0, 3.0, 26.0, 3.0);
    draw_rectangle(bar.x - 1.0, bar.y - 1.0, bar.w + 2.0, bar.h + 2.0, OUTLINE);
    draw_rectangle(
        bar.x,
        bar.y,
        (bar.w * fill).round(),
        bar.h,
        world::HAND_GLOW,
    );
    let me = vec2(18.0, y);
    let mo = vec2(34.0, y);
    let mice = [vec2(w - 44.0, y - 2.0), vec2(w - 28.0, y + 2.0)];
    nail(art, ((time * 2.0) as u32) % 2, 0, me, false);
    if (1.2..2.0).contains(&ph) {
        for (dx, col) in [(-2.0, world::HAND_GLOW), (2.0, WHITE)] {
            let top = mo + vec2(dx, -20.0);
            draw_rectangle(top.x - 1.0, top.y - 2.0, 2.0, 4.0, col);
            draw_rectangle(top.x - 2.0, top.y - 1.0, 4.0, 2.0, col);
        }
    }
    let kick = ph >= 2.0;
    momo(art, if kick { F::STRIKE } else { F::IDLE }, mo, 0.0, false);
    let lift = ((ph - 1.4) / 0.4).clamp(0.0, 1.0) * 6.0;
    if (1.4..2.0).contains(&ph) {
        let k = (ph - 1.4) / 0.6;
        let cx = (mice[0].x + mice[1].x) * 0.5;
        draw_circle_lines(
            cx,
            y + 3.0,
            6.0 + 12.0 * k,
            1.0,
            Color::new(1.0, 0.78, 0.55, 1.0 - k),
        );
    }
    if kick {
        let k = ((ph - 2.0) / 0.6).min(1.0);
        for m in mice {
            let at = m + vec2(30.0 * k, -lift);
            if at.x < w - 6.0 {
                critter(art, Kind::FieldMouse, F::HURT, at, true, WHITE);
            }
        }
        // 차 보낸 한 줄.
        let x0 = mo.x + 8.0;
        draw_rectangle(
            x0,
            y - 3.0,
            (w - 8.0 - x0) * k,
            1.0,
            Color::new(1.0, 0.95, 0.85, 1.0 - k),
        );
    } else {
        for m in mice {
            critter(
                art,
                Kind::FieldMouse,
                F::IDLE,
                m - vec2(0.0, lift),
                true,
                WHITE,
            );
        }
    }
}

fn pic_guard(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    // 왼쪽의 지킬 무리 쪽으로 생쥐가 Naïl을 지나쳐 간다 → Naïl이 뒤에서 한 대 → 생쥐가 돌아서서 Naïl을 노린다.
    let nest = vec2(20.0, y + 2.0);
    draw_ellipse(
        nest.x,
        nest.y,
        13.0,
        6.0,
        0.0,
        Color::new(0.36, 0.28, 0.17, 1.0),
    );
    draw_ellipse(
        nest.x,
        nest.y,
        11.0,
        4.5,
        0.0,
        Color::new(0.50, 0.40, 0.24, 1.0),
    );
    for (i, (dx, dy)) in [(4.0, -2.0), (-5.0, -1.0), (0.0, 2.0)].iter().enumerate() {
        let hop = ((time * 2.0 + i as f32).sin() * 0.6).round().abs();
        wild::draw_herd(
            vec2((nest.x + dx).round(), (nest.y + dy - hop).round()),
            if i == 1 { -2.0 } else { 1.0 },
            art::HILL_PUP_SIT,
        );
    }
    let ph = time % 3.2;
    let stop = 60.0;
    let mouse_x = |t: f32| w - 8.0 - (w - 8.0 - stop) * (t / 1.0).min(1.0);
    let (mx, nx) = if ph < 1.0 {
        (mouse_x(ph), 104.0)
    } else if ph < 1.3 {
        (stop, 104.0 - 24.0 * (ph - 1.0) / 0.3)
    } else {
        (stop, 80.0)
    };
    let m = vec2(mx, y);
    if ph < 1.3 {
        let frame = if ((time * 8.0) as u32).is_multiple_of(2) {
            F::IDLE
        } else {
            F::WALK
        };
        critter(art, Kind::FieldMouse, frame, m, true, WHITE);
        let col = if ph < 1.0 {
            ((time * 2.0) as u32) % 2
        } else {
            2 + ((time * 10.0) as u32) % 4
        };
        nail(art, col, 0, vec2(nx, y), true);
    } else if ph < 1.6 {
        critter(
            art,
            Kind::FieldMouse,
            F::HURT,
            m,
            true,
            Color::new(1.0, 0.6, 0.6, 1.0),
        );
        nail(art, 0, 1, vec2(nx, y), true);
    } else {
        // 돌아섰다: Naïl을 보고 웅크린다 + 머리 위 "!".
        critter(art, Kind::FieldMouse, F::CROUCH, m, false, WHITE);
        let k = ((ph - 1.6) / 0.2).min(1.0);
        let top = vec2(m.x, y - 15.0 - 2.0 * k).round();
        draw_rectangle(top.x - 1.0, top.y - 1.0, 3.0, 7.0, OUTLINE);
        draw_rectangle(top.x, top.y, 1.0, 3.0, WHITE);
        draw_rectangle(top.x, top.y + 4.0, 1.0, 1.0, WHITE);
        nail(art, 0, 0, vec2(nx, y), true);
    }
}

/// 섬의 솟는 구멍(0366): 둘레가 차오르는 동안(원판 + X) 비켜 서 있다가, 물기둥이 가라앉으면 다가가 세 번 친다 —
/// 칠 때마다 흙 둔덕이 자라고 셋째에 막힌다. 막힌 둔덕을 잠깐 보이고 처음부터.
fn pic_seeps(c: PicCtx) {
    let PicCtx {
        art,
        w,
        time,
        y,
        mark,
        ..
    } = c;
    // 섬 바닥.
    draw_rectangle(
        6.0,
        y - 18.0,
        w - 12.0,
        24.0,
        Color::new(0.36, 0.48, 0.26, 1.0),
    );
    draw_rectangle(
        6.0,
        y + 4.0,
        w - 12.0,
        2.0,
        Color::new(0.27, 0.37, 0.20, 1.0),
    );
    let hole = vec2(w * 0.5 + 14.0, y - 6.0);
    let far = vec2(w * 0.5 - 30.0, y);
    let near = vec2(hole.x - 14.0, y);
    let ph = time % 5.0;
    let (warn, gush) = (1.2, 1.2 + t::SEEP_GUSH_SHOW);
    if ph < gush {
        // 둘레가 차오른다 → 솟구친다. 나일은 비켜 서서 본다.
        if ph < warn {
            let k = (ph / (warn - t::TELE_FULL_HOLD)).min(1.0);
            fx::draw_tele_disk(hole, t::SEEP_GUSH_R, k);
            super::wild::draw_seep_hole(hole, 0.0, 99.0, time);
        } else {
            super::wild::draw_seep_hole(hole, 0.0, ph - warn, time);
        }
        nail(art, 0, 0, far, false);
        return;
    }
    // 다가가 세 번 친다(0.55초마다), 그 뒤 막힌 둔덕.
    let q = ph - gush;
    let hits = ((q - 0.35) / 0.55).floor().clamp(-1.0, 3.0) as i32 + 1;
    let fill = (hits as f32 / 3.0).min(1.0);
    super::wild::draw_seep_hole(hole, fill, 99.0, time);
    let walk = (q / 0.35).min(1.0);
    let at = far.lerp(near, walk);
    let striking = walk >= 1.0 && hits < 3 && ((q - 0.35) % 0.55) < 0.2;
    nail(art, 0, if striking { 1 } else { 0 }, at, false);
    if striking {
        actors::draw_claw_marks(
            at + vec2(4.0, -4.0),
            vec2(1.0, 0.0),
            14.0,
            ((q - 0.35) % 0.55) / 0.2,
            false,
            mark,
            1.0,
        );
    }
}

/// 나룻배(0367): 물 위로 배를 몰아 오른쪽 기슭의 말뚝까지 → 내려서서 걷는다 → 처음부터.
fn pic_boat(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    let water = Color::new(0.30, 0.50, 0.60, 1.0);
    let ripple = Color::new(0.55, 0.74, 0.80, 1.0);
    let bank = Color::new(0.36, 0.48, 0.26, 1.0);
    let lip = Color::new(0.27, 0.37, 0.20, 1.0);
    let shore = (w - 44.0).round();
    draw_rectangle(6.0, y - 20.0, shore - 6.0, 26.0, water);
    draw_rectangle(shore, y - 20.0, w - 6.0 - shore, 26.0, bank);
    draw_rectangle(shore, y - 20.0, 2.0, 26.0, lip);
    for k in 0..6 {
        let x = (k as f32 * 23.0 + time * 8.0) % (shore - 18.0) + 8.0;
        let yy = y - 15.0 + (k % 3) as f32 * 7.0;
        draw_rectangle(x.round(), yy, 3.0, 1.0, ripple);
    }
    // 말뚝.
    let post = vec2(shore - 3.0, y - 14.0);
    draw_rectangle(
        post.x - 1.0,
        post.y - 1.0,
        4.0,
        12.0,
        Color::new(0.24, 0.16, 0.10, 1.0),
    );
    draw_rectangle(post.x, post.y, 2.0, 10.0, Color::new(0.62, 0.45, 0.27, 1.0));
    let ph = time % 4.2;
    let (from, dock) = (26.0, shore - 20.0);
    let go = 2.6;
    let k = (ph / go).min(1.0);
    let k = 1.0 - (1.0 - k) * (1.0 - k);
    let x = from + (dock - from) * k;
    let boat = vec2(x.round(), y - 4.0);
    if ph < go {
        // 물거품이 고물 뒤로.
        for i in 0..3 {
            let bx = boat.x - 18.0 - ((time * 6.0 + i as f32) % 3.0) * 3.0 - i as f32 * 3.0;
            draw_rectangle(bx.round(), boat.y + 5.0 + i as f32, 2.0, 1.0, ripple);
        }
    }
    if !crate::art::draw_water_art(crate::art::WATER_BOAT, boat + vec2(0.0, 7.0), false, WHITE) {
        draw_rectangle(
            boat.x - 14.0,
            boat.y - 2.0,
            28.0,
            7.0,
            Color::new(0.62, 0.45, 0.27, 1.0),
        );
    }
    if ph < go + 0.3 {
        nail(art, 0, 0, boat + vec2(-2.0, 1.0), false);
    } else {
        let walk = ((ph - go - 0.3) / 0.8).min(1.0);
        let at = vec2(shore + 8.0 + walk * 18.0, y - 6.0);
        nail(art, 0, 0, at, false);
    }
}

/// 물목(0370): 빗장을 치면 물결이 일고 물이 빠져 자갈 바닥이 드러난다 — 건넌다. 같은 빛깔 말뚝이 짝을 알린다.
fn pic_sluice(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    let grass = Color::new(0.36, 0.52, 0.27, 1.0);
    let gravel = Color::new(0.69, 0.65, 0.56, 1.0);
    let water = Color::new(0.10, 0.25, 0.34, 1.0);
    let lite = Color::new(0.30, 0.50, 0.60, 1.0);
    let top = y - 22.0;
    draw_rectangle(6.0, top, w - 12.0, 28.0, grass);
    let (bx, bw) = ((w * 0.55).round(), 30.0);
    draw_rectangle(bx, top + 1.0, bw, 26.0, gravel);
    let ph = time % 6.0;
    // 0..1.2 다가가 치기 · 1.2..1.7 물결 · 1.7..3.2 빠짐 · 3.2..5 건너기 · 5..6 다시 참.
    let level = if ph < 1.7 {
        1.0
    } else if ph < 3.2 {
        1.0 - (ph - 1.7) / 1.5
    } else if ph < 5.0 {
        0.0
    } else {
        (ph - 5.0).min(1.0)
    };
    if level > 0.0 {
        draw_rectangle(
            bx,
            top + 1.0,
            bw,
            26.0,
            Color::new(water.r, water.g, water.b, level),
        );
        if (1.2..1.7).contains(&ph) {
            for k in 0..3 {
                let r = 3.0 + ((ph - 1.2) * 14.0 + k as f32 * 4.0) % 9.0;
                draw_circle_lines(
                    bx + 8.0 + k as f32 * 7.0,
                    top + 9.0 + (k % 2) as f32 * 9.0,
                    r,
                    1.0,
                    lite,
                );
            }
        }
    }
    // 같은 빛깔 말뚝 둘(물속 하나 · 빗장 곁 하나).
    let latch = vec2(bx - 22.0, top + 14.0);
    for at in [vec2(bx + 3.0, top + 12.0), latch + vec2(12.0, 2.0)] {
        if !crate::art::draw_water_art(crate::art::WATER_STAKE[0], at, false, WHITE) {
            draw_rectangle(
                at.x - 1.0,
                at.y - 14.0,
                3.0,
                14.0,
                Color::new(0.38, 0.27, 0.17, 1.0),
            );
            draw_rectangle(
                at.x - 1.0,
                at.y - 12.0,
                3.0,
                2.0,
                Color::new(0.89, 0.52, 0.20, 1.0),
            );
        }
    }
    let shut = !(1.2..5.0).contains(&ph);
    let frame = if shut {
        crate::art::WATER_LATCH
    } else {
        crate::art::WATER_LATCH_OPEN
    };
    if !crate::art::draw_water_art(frame, latch, false, WHITE) {
        draw_rectangle(
            latch.x - 8.0,
            latch.y - 12.0,
            16.0,
            3.0,
            Color::new(0.59, 0.43, 0.26, 1.0),
        );
    }
    let at = if ph < 1.2 {
        vec2(18.0 + (latch.x - 34.0) * (ph / 1.2).min(1.0), top + 16.0)
    } else if ph < 3.2 {
        vec2(latch.x - 16.0, top + 16.0)
    } else if ph < 5.0 {
        vec2(
            latch.x - 16.0 + (bx + bw + 14.0 - latch.x) * ((ph - 3.2) / 1.8),
            top + 16.0,
        )
    } else {
        vec2(bx + bw - 2.0, top + 16.0)
    };
    let swing = (1.0..1.3).contains(&ph);
    nail(art, if swing { 5 } else { 0 }, u32::from(swing), at, false);
}

/// 어치 토리(0423): 공중의 어치가 도토리를 떨군다(그림자 원판이 차례로 차고 → 툭) → Naïl이 비켜 선다 →
/// 어치가 흙 자리에 내려앉아 묻는 동안 다가가 친다. 날 때는 칠 수 없다는 것을 "공중 · 땅"의 차이로 보인다.
fn pic_jay(c: PicCtx) {
    use crate::enemy::{Enemy, Kind, State};
    let PicCtx {
        art, time, mid, y, ..
    } = c;
    let ph = time % 6.0;
    let spot = vec2(mid + 16.0, y);
    let soil = Color::new(0.36, 0.26, 0.16, 1.0);
    draw_ellipse(spot.x, spot.y + 3.0, 6.0, 2.5, 0.0, soil);
    // 도토리 셋: 0.3초 사이로 원판이 차고 0.9초 뒤 떨어진다 — 첫째는 Naïl이 섰던 자리.
    let drops = [
        vec2(mid - 22.0, y),
        vec2(mid - 4.0, y + 2.0),
        vec2(mid + 6.0, y - 2.0),
    ];
    for (i, at) in drops.iter().enumerate() {
        let t0 = 0.2 + i as f32 * 0.3;
        let k = (ph - t0) / 0.9;
        if (0.0..1.0).contains(&k) {
            super::fx::draw_tele_disk(*at, 8.0, k);
        } else if (1.0..1.5).contains(&k) {
            let p = *at;
            draw_rectangle(
                p.x - 2.0,
                p.y - 5.0,
                5.0,
                5.0,
                Color::new(0.66, 0.44, 0.20, 1.0),
            );
            draw_rectangle(
                p.x - 2.0,
                p.y - 6.0,
                5.0,
                2.0,
                Color::new(0.42, 0.30, 0.18, 1.0),
            );
        }
    }
    // 어치: 위를 돌다(공중 — 안 맞는다) 2.6초에 흙 자리로 내려와 묻는다, 5.2초에 다시 날아오른다.
    let sky = vec2(mid + 4.0 + (time * 1.3).sin() * 10.0, y - 4.0);
    let (pos, state) = if ph < 2.6 {
        (sky, State::Approach)
    } else if ph < 3.0 {
        (sky.lerp(spot, (ph - 2.6) / 0.4), State::Approach)
    } else if ph < 5.2 {
        (spot, State::Down { time: 0.0 })
    } else {
        (spot.lerp(sky, ((ph - 5.2) / 0.5).min(1.0)), State::Approach)
    };
    let mut e = Enemy::new(Kind::Jay, pos);
    e.state = state;
    e.facing = vec2(-1.0, 0.0);
    let hit = (3.9..4.3).contains(&ph);
    if hit {
        e.flash = 0.1;
    }
    super::jay::draw_jay(&e, pos, time);
    // Naïl: 첫 그림자에서 비켜 서고 → 내려앉은 어치에게 다가가 친다 → 물러선다.
    let home = vec2(mid - 22.0, y);
    let aside = vec2(mid - 36.0, y);
    let near = vec2(spot.x - 14.0, y);
    let (at, col) = if ph < 0.6 {
        (home, 5)
    } else if ph < 3.0 {
        (home.lerp(aside, ((ph - 0.6) / 0.3).min(1.0)), 5)
    } else if ph < 3.8 {
        (aside.lerp(near, (ph - 3.0) / 0.8), 5)
    } else if ph < 4.6 {
        (near, if hit { 0 } else { 5 })
    } else {
        (near.lerp(home, ((ph - 4.6) / 1.0).min(1.0)), 5)
    };
    nail(art, col, 1, at, false);
}

/// 줄 건너기(0431·0432): 바위 둘 사이 안개 위의 줄. 바람이 부는 동안(부스러기가 아래로 쓸려 간다) Naïl은 바위 끝에서
/// 기다리고, 잦아들면(부스러기가 가라앉는다) 줄을 건넌다. 한 바퀴 6.4초.
fn pic_rope(c: PicCtx) {
    let PicCtx {
        art, w, time, y, ..
    } = c;
    let rock = Color::new(0.55, 0.52, 0.47, 1.0);
    let rock_hi = Color::new(0.68, 0.65, 0.58, 1.0);
    let haze = Color::new(0.66, 0.74, 0.78, 1.0);
    let streak = Color::new(0.86, 0.90, 0.90, 1.0);
    let top = y - 22.0;
    let gap = (w * 0.34).round();
    let gap_w = 40.0;
    draw_rectangle(6.0, top, w - 12.0, 28.0, haze);
    draw_rectangle(6.0, top, gap - 6.0, 28.0, rock);
    draw_rectangle(gap + gap_w, top, w - 6.0 - gap - gap_w, 28.0, rock);
    draw_rectangle(gap - 2.0, top, 2.0, 28.0, rock_hi);
    draw_rectangle(gap + gap_w, top, 2.0, 28.0, rock_hi);
    let ph = time % 6.4;
    // 0~3.2초 바람, 3.2~6.4 잦아듦.
    let blowing = ph < 3.2;
    // 바람이 부는 동안 틈에 아래로 흐르는 자락.
    if blowing {
        for k in 0..5 {
            let x = gap + 4.0 + k as f32 * 8.0;
            let yy = top + ((time * 40.0 + k as f32 * 11.0) % 26.0);
            draw_rectangle(x.round(), yy.round(), 1.0, 3.0, streak);
        }
    }
    let row = top + 10.0;
    // 줄: 꼰 한 가닥(`render/ridge.rs`와 같은 세 빛), 바람이 불면 더 휜다.
    for k in 0..gap_w as i32 + 4 {
        let x = gap - 2.0 + k as f32;
        let sag = ((k as f32 / (gap_w + 4.0)) * std::f32::consts::PI).sin()
            * if blowing { 2.5 } else { 1.5 };
        let yy = (row + sag).round();
        draw_rectangle(x, yy - 1.0, 1.0, 1.0, Color::new(0.93, 0.89, 0.78, 1.0));
        draw_rectangle(x, yy, 1.0, 1.0, Color::new(0.81, 0.75, 0.60, 1.0));
        draw_rectangle(x, yy + 1.0, 1.0, 1.0, Color::new(0.59, 0.52, 0.39, 1.0));
    }
    // Naïl: 바람 동안 바위 끝에서 기다리고, 잦아들면 건너간다.
    let wait = vec2(gap - 8.0, row);
    let there = vec2(gap + gap_w + 10.0, row);
    let (at, col) = if blowing {
        (wait, 0)
    } else {
        let k = ((ph - 3.2) / 2.4).min(1.0);
        let walk = 2 + ((time * 10.0) as u32) % 4;
        (wait.lerp(there, k), if k < 1.0 { walk } else { 0 })
    };
    nail(art, col, 0, at.round(), false);
}

/// 줄지기 거미(0434): 날아온 줄에 발이 묶여 서 있다가 → 다음 줄을 받아치면 거미가 제 줄에 감긴다.
fn pic_ropekeeper(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    let ph = time % 5.0;
    let keeper = vec2(mid + 30.0, y - 1.0);
    let me = vec2(mid - 26.0, y);
    let dir = vec2(-1.0, 0.0);
    let from = keeper + dir * 7.0 - vec2(0.0, 2.0);
    let span = from.x - me.x - 4.0;
    if ph < 2.2 {
        // 줄이 날아와 발을 묶는다 — 묶인 동안 서 있기만.
        let out = (ph / 0.35).min(1.0);
        let back = ((ph - 0.5) / 0.4).clamp(0.0, 1.0);
        let len = span * out * (1.0 - back);
        critter(
            art,
            Kind::Ropekeeper,
            if ph < 0.9 { F::STRIKE } else { F::IDLE },
            keeper,
            true,
            WHITE,
        );
        super::ridge::draw_keeper_rope(keeper, 6.0, false);
        if len > 0.0 {
            super::ridge::draw_shot_rope(from, dir, len);
        }
        nail(art, 0, 0, me, false);
        if ph >= 0.35 {
            super::ridge::draw_bound_feet(me, time);
        }
    } else if ph < 3.0 {
        // 다음 줄 — 닿기 직전에 휘둘러 받아친다.
        let out = ((ph - 2.2) / 0.35).min(1.0);
        let len = span * out;
        critter(art, Kind::Ropekeeper, F::STRIKE, keeper, true, WHITE);
        super::ridge::draw_keeper_rope(keeper, 6.0, false);
        super::ridge::draw_shot_rope(from, dir, len);
        let swing = ph >= 2.5;
        nail(
            art,
            if swing { 0 } else { 5 },
            if swing { 1 } else { 0 },
            me,
            false,
        );
        if swing && ph < 2.7 {
            let at = (me + vec2(10.0, -2.0)).round();
            draw_rectangle(at.x - 1.0, at.y - 3.0, 2.0, 6.0, mark);
            draw_rectangle(at.x - 3.0, at.y - 1.0, 6.0, 2.0, mark);
        }
    } else {
        // 제 줄에 감긴 거미 — 다가가 친다.
        let k = ((ph - 3.0) / 0.8).clamp(0.0, 1.0);
        let at = me.lerp(keeper - vec2(16.0, 0.0), k);
        critter(art, Kind::Ropekeeper, F::IDLE, keeper, true, WHITE);
        super::ridge::draw_keeper_rope(keeper, 6.0, true);
        let walk = 2 + ((time * 10.0) as u32) % 4;
        let hit = ph > 4.1;
        nail(
            art,
            if hit {
                0
            } else if k < 1.0 {
                walk
            } else {
                5
            },
            if hit { 1 } else { 0 },
            at.round(),
            false,
        );
    }
}

/// 조청 할배(0437): 기운이 빠진 할배가 굵은 줄을 던진다(띠가 찬다) → 닿기 직전에 받아쳐 잡는다 → 쥔 채 말뚝까지 걸어가 건다.
/// 한 바퀴 6초.
fn pic_warden(c: PicCtx) {
    let PicCtx {
        art,
        time,
        mid,
        y,
        mark,
        ..
    } = c;
    use crate::enemy::Enemy;
    let ph = time % 6.0;
    let old = vec2(mid + 34.0, y + 1.0);
    let me0 = vec2(mid - 6.0, y);
    let post = vec2(mid - 44.0, y);
    let mut e = Enemy::new(Kind::Warden, old);
    e.spent = true;
    e.facing = vec2(-1.0, 0.0);
    super::ridge::draw_post(post.x, post.y);
    let hand = |at: Vec2| at - vec2(0.0, 6.0);
    let tail = old - vec2(0.0, 10.0);
    super::warden::draw_warden(&e, old, time);
    if ph < 2.0 {
        // 줄이 날아온다 — 띠가 다 차기 직전에 휘두른다.
        let k = (ph / 1.9).min(1.0);
        super::fx::draw_tele_lane(old - vec2(10.0, 0.0), me0, 6.0, k);
        let tip = old + (me0 - old) * k;
        super::ridge::draw_thick_rope(tail, tip - vec2(0.0, 6.0), 6.0 * (1.0 - k));
        let swing = ph >= 1.6;
        nail(
            art,
            if swing { 0 } else { 5 },
            if swing { 1 } else { 0 },
            me0,
            false,
        );
        if swing && ph < 1.85 {
            let at = (me0 + vec2(10.0, -2.0)).round();
            draw_rectangle(at.x - 1.0, at.y - 3.0, 2.0, 6.0, mark);
            draw_rectangle(at.x - 3.0, at.y - 1.0, 6.0, 2.0, mark);
        }
    } else if ph < 4.6 {
        // 쥔 채 말뚝으로 걸어간다.
        let k = ((ph - 2.2) / 2.0).clamp(0.0, 1.0);
        let at = me0.lerp(post + vec2(10.0, 0.0), k);
        super::ridge::draw_thick_rope(tail, hand(at), 4.0);
        let walk = 2 + ((time * 10.0) as u32) % 4;
        nail(art, if k < 1.0 { walk } else { 0 }, 0, at.round(), true);
    } else {
        // 걸었다 — 줄이 할배에서 말뚝까지 팽팽하다.
        super::ridge::draw_thick_rope(tail, post - vec2(0.0, 8.0), 2.0);
        nail(art, 0, 0, (post + vec2(14.0, 0.0)).round(), false);
    }
}
