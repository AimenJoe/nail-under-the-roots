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
