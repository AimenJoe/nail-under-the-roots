//! 어치 토리의 싸움터 그림(0423): 묻을 자리·묻힌 도토리·덩굴 벽·싹(정렬 그리기), 떨어지는 도토리, 어치의 몸.
//!
//! 토리의 몸은 받은 시트 `jay.png`(0485 — `art::JAY_ROW`, 칸 `frame::JAY_*`)에서 `draw_jay`가 칸을 고른다. 그림 파일이 없을
//! 때만 옛 코드 그림(`draw_jay_code`). 덩굴 벽은 정원의 덩굴 벽 그림을 그대로 빌린다(`vines::draw_vine_wall`).

use macroquad::prelude::*;

use super::actors::OUTLINE;
use super::shadow::shadow_pass;
use crate::art::{self, Art};
use crate::enemy::{self, Enemy};
use crate::tuning as t;
use crate::world::World;

/// 어치의 깃: 분홍빛 도는 담황 몸 · 날개의 파랑과 검은 줄 · 흰 허리 · 검은 수염 줄.
const BUFF: Color = Color::new(0.84, 0.64, 0.54, 1.0);
const BUFF_DARK: Color = Color::new(0.64, 0.46, 0.40, 1.0);
const BLUE: Color = Color::new(0.30, 0.52, 0.88, 1.0);
const BLUE_LIT: Color = Color::new(0.62, 0.80, 1.0, 1.0);
const INK: Color = Color::new(0.12, 0.11, 0.14, 1.0);
const WHITE_FEATHER: Color = Color::new(0.95, 0.94, 0.90, 1.0);
const HURT: Color = Color::new(1.0, 0.55, 0.55, 1.0);
/// 도토리: 껍질 · 깍정이 · 빛.
const SHELL: Color = Color::new(0.66, 0.44, 0.20, 1.0);
const CAP: Color = Color::new(0.42, 0.30, 0.18, 1.0);
const SHELL_LIT: Color = Color::new(0.88, 0.68, 0.38, 1.0);
/// 묻을 자리의 파헤친 흙.
const SOIL: Color = Color::new(0.36, 0.26, 0.16, 1.0);
const SOIL_LIT: Color = Color::new(0.50, 0.38, 0.24, 1.0);
/// 싹.
const SPROUT: Color = Color::new(0.40, 0.66, 0.26, 1.0);
const SPROUT_LIT: Color = Color::new(0.66, 0.84, 0.38, 1.0);
const STEM: Color = Color::new(0.46, 0.34, 0.20, 1.0);

fn rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    draw_rectangle(x.round(), y.round(), w.round(), h.round(), c);
}

/// 도토리 하나(발 자리 `at`, 5×6).
pub(super) fn draw_acorn(at: Vec2) {
    // 7×8 점 그림, 발밑 가운데가 `at`: 깍정이(납작한 모자 + 꼭지) 아래 둥글게 좁아지는 몸. `o` 테두리 · `c` 깍정이 ·
    // `s` 몸 · `l` 빛 — 네모난 몸은 상자로 읽혔다(0426).
    const ACORN: [&str; 8] = [
        "..ooo..", ".occco.", "occccco", "ooooooo", ".olssso", ".olsso.", "..oso..", "...o...",
    ];
    let (x, y) = (at.x.round() - 3.0, at.y.round() - 8.0);
    for (j, row) in ACORN.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            let col = match ch {
                'o' => OUTLINE,
                'c' => CAP,
                's' => SHELL,
                'l' => SHELL_LIT,
                _ => continue,
            };
            rect(x + i as f32, y + j as f32, 1.0, 1.0, col);
        }
    }
}

/// 도토가 담 밑에 묻은 제 도토리(G-5 끝, 0424): 흙 둔덕 + 삐죽 나온 깍정이. 묻힌 도토리 그림(`den.png`)이 있으면 그것으로 —
/// 싸움의 묻힌 도토리와 같은 꼴이지만 고리·떨림은 없다(터지지 않는다).
pub(super) fn draw_buried_acorn(w: &World) {
    let Some(at) = w.acorn_mound() else { return };
    if crate::art::draw_den_art(crate::art::DEN_MINE, at, WHITE) {
        return;
    }
    let (x, y) = (at.x.round(), at.y.round() - 3.0);
    draw_ellipse(x, y + 1.0, 6.0, 3.0, 0.0, OUTLINE);
    draw_ellipse(x, y, 5.0, 2.0, 0.0, SOIL);
    rect(x - 2.0, y - 1.0, 4.0, 1.0, SOIL_LIT);
    rect(x - 2.0, y - 3.0, 4.0, 2.0, CAP);
    rect(x, y - 4.0, 1.0, 1.0, CAP);
}

/// 바닥: 묻을 자리마다 파헤친 흙(어디에 묻는지 보인다) · 묻힌 도토리의 깍정이 · 덩굴이 일어설 자리(어치가 날개를 드는 동안).
pub(super) fn draw_grove_ground(w: &World) {
    let Some(g) = w.grove.as_ref() else { return };
    let raising = w.enemies.iter().find_map(|e| match e.state {
        enemy::State::Thump { time } if e.kind == enemy::Kind::Jay && e.alive => {
            Some((time / e.thump_windup()).min(1.0))
        }
        _ => None,
    });
    for s in &g.spots {
        let (x, y) = (s.at.x.round(), s.at.y.round());
        draw_ellipse(x, y + 3.0, 6.0, 2.5, 0.0, SOIL);
        rect(x - 3.0, y + 2.0, 2.0, 1.0, SOIL_LIT);
        rect(x + 2.0, y + 3.0, 1.0, 1.0, SOIL_LIT);
        if s.acorn && !s.sprouted() {
            draw_acorn(s.at + vec2(1.0, 4.0));
        }
        // 일어설 자리: 볕 든 자리에 잎 고리가 차오른다(맞는 공격이 아니라 길을 막는 것 — 원판·X 대신 잎빛).
        if let Some(k) = raising.filter(|_| !s.sprouted() && !w.grove_shaded(s.cell)) {
            let n = 8;
            for i in 0..((n as f32 * k).ceil() as i32) {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let p = s.at + vec2(a.cos() * 8.0, a.sin() * 4.0 + 2.0);
                rect(p.x, p.y, 2.0, 2.0, SPROUT);
            }
        }
    }
}

/// 묻을 자리의 선 것(정렬 그리기): 덩굴 벽(정원의 덩굴 벽 그림) · 싹(반 아래 — 키가 자람만큼).
pub(super) fn draw_grove_stand(w: &World, i: usize) {
    let Some(s) = w.grove.as_ref().and_then(|g| g.spots.get(i)) else {
        return;
    };
    if s.wall > 0.0 {
        let v = crate::vines::Vine {
            cell: s.cell,
            at: s.at,
            wall: true,
            grow: s.wall,
            up: true,
            gap: false,
            asleep: false,
        };
        super::vines::draw_vine_wall(&v);
    }
    if s.sprout > 0.0 {
        let h = (4.0 + 12.0 * s.sprout).round();
        let base = s.at.y.round() + 6.0;
        let x = s.at.x.round();
        draw_ellipse(x, base, 6.0, 2.0, 0.0, SOIL);
        rect(x - 1.0, base - h, 3.0, h, OUTLINE);
        rect(x, base - h + 1.0, 1.0, h - 1.0, STEM);
        // 잎 두 장(자라면 넷).
        let leaves: &[(f32, f32)] = if s.sprout >= 0.7 {
            &[(-5.0, 0.0), (2.0, -2.0), (-4.0, 5.0), (2.0, 4.0)]
        } else {
            &[(-5.0, 0.0), (2.0, -2.0)]
        };
        for &(dx, dy) in leaves {
            let (lx, ly) = (x + dx, base - h + dy);
            rect(lx - 1.0, ly - 1.0, 6.0, 4.0, OUTLINE);
            rect(lx, ly, 4.0, 2.0, SPROUT);
            rect(lx, ly, 2.0, 1.0, SPROUT_LIT);
        }
    }
}

/// 떨어지는 도토리(공중 — 배우 위에): 원판(바닥, `draw_telegraphs`)으로 떨어지는 도토리 하나.
pub(super) fn draw_acorns_air(w: &World) {
    let Some(g) = w.grove.as_ref() else { return };
    for a in &g.acorns {
        let Some(k) = a.falling() else { continue };
        let h = (1.0 - k) * (1.0 - k) * 110.0;
        draw_acorn(a.pos - vec2(0.0, h));
    }
}

/// 떨어질 자리의 원판 + 그림자(`draw_telegraphs`가 부른다 — 무너지는 천장·황새의 가지와 같은 피함 원판).
pub(super) fn draw_acorn_tells(w: &World) {
    let Some(g) = w.grove.as_ref() else { return };
    for a in &g.acorns {
        if a.falling().is_none() {
            continue;
        }
        let k = crate::enemy::tele_progress(a.time, t::JAY_ACORN_FALL);
        let rad = t::JAY_ACORN_R;
        draw_ellipse(
            a.pos.x,
            a.pos.y,
            rad * (0.35 + 0.65 * k),
            rad * (0.35 + 0.65 * k) * 0.7,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.18 + 0.27 * k),
        );
        super::fx::draw_tele_disk(a.pos, rad, k);
    }
}

/// 어치 토리의 몸. `pos`는 몸 한가운데(날 때의 높이는 여기서 뺀다) — 시트(`jay.png`, 0485)가 있으면 칸을 고르고, 없으면
/// 옛 코드 그림.
///
/// 칸: 날면 날개 위 ↔ 아래를 오가고(활강 채비는 날개를 든 채 떨고, 활강은 납작하게, 도토리를 떨굴 땐 떨구는 칸), 가림막에
/// 매달리면 줄을 당기고, 묻거나 들여다보러 내려앉으면 깡충 ↔ 서기로 쪼고, 받아쳐 구르면(`Enemy::rolled`) 벌러덩. 물러나
/// 가지에 앉으면 웅크린 칸 — 줄을 세다 가끔(고개를 두 번 돌릴 때마다 한 번) 한 날개로 가리킨다.
pub(super) fn draw_jay(art: Option<&Art>, e: &Enemy, pos: Vec2, time: f32) {
    use crate::art::frame as F;
    use enemy::State as S;
    let Some(a) = art.filter(|a| a.critter_is_big(art::JAY_ROW)) else {
        draw_jay_code(e, pos, time);
        return;
    };
    let flying = e.flying();
    let lift = if flying {
        let low = matches!(e.state, S::Charge { .. });
        (if low { 4.0 } else { 12.0 }) + (time * 5.0 + e.pos.x * 0.02).sin()
    } else {
        0.0
    };
    let mut feet = vec2(pos.x.round(), (pos.y + e.radius() - lift).round());
    if flying && !shadow_pass() {
        draw_ellipse(
            pos.x.round(),
            (pos.y + e.radius()).round(),
            8.0,
            2.5,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
    }
    let shake = |hz: f32| {
        if ((time * hz) as i32) % 2 == 0 {
            1.0
        } else {
            -1.0
        }
    };
    let flap = if ((time * 9.0 + e.pos.x * 0.03) as u32).is_multiple_of(2) {
        F::JAY_UP
    } else {
        F::JAY_FLY
    };
    let frame = match e.state {
        _ if e.spent => {
            let k = (time / (2.0 * t::TORI_COUNT_TURN)).fract();
            if (0.62..0.8).contains(&k) {
                F::JAY_CALL
            } else {
                F::JAY_PERCH
            }
        }
        S::Stunned { .. } => F::HURT,
        S::Guard { .. } => {
            feet.x += shake(14.0);
            F::JAY_PULL
        }
        S::Down { .. } if e.rolled => {
            feet.x += shake(16.0).max(0.0);
            F::DOWN
        }
        S::Down { .. } => F::IDLE + ((time * 5.0) as u32 % 2) * F::WALK,
        S::Windup { .. } => {
            feet.x += shake(60.0);
            F::JAY_UP
        }
        S::Charge { .. } => F::STRIKE,
        S::Howl { .. } => F::JAY_DROP,
        S::Thump { .. } => {
            feet.x += shake(30.0);
            F::JAY_UP
        }
        _ if flying => flap,
        _ => F::IDLE + (time * 2.0) as u32 % 2,
    };
    let flash = e.flash > 0.0;
    let row = art::JAY_ROW + if flash { art::CRITTER_ROWS } else { 0 };
    if let Some(c) = a.critter(frame, row) {
        c.draw(feet, Vec2::ONE, e.facing.x < 0.0, WHITE);
    }
}

/// 옛 코드 그림(0423 — 시트 파일이 없을 때만). `pos`는 발 자리.
fn draw_jay_code(e: &Enemy, pos: Vec2, time: f32) {
    use enemy::State as S;
    let flying = e.flying();
    let hurt = e.flash > 0.0;
    let body_c = if hurt { HURT } else { BUFF };
    let left = e.facing.x < 0.0;
    let fx = if left { -1.0 } else { 1.0 };
    // 날면 떠서(그림자는 바닥에) 날갯짓, 내려앉으면 땅에.
    let lift = if flying {
        let low = matches!(e.state, S::Charge { .. });
        (if low { 4.0 } else { 12.0 }) + (time * 5.0 + e.pos.x * 0.02).sin()
    } else {
        0.0
    };
    if flying && !shadow_pass() {
        draw_ellipse(
            pos.x.round(),
            pos.y.round() + 4.0,
            7.0,
            2.5,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
    }
    let tumble = matches!(e.state, S::Down { .. }) && !e.spent;
    let body = vec2(pos.x.round(), (pos.y - 3.0 - lift).round());
    // 날개: 날 때 펴서 퍼덕이고, 매달리면(가림막) 위로 치켜 퍼덕, 구르면 한쪽이 바닥에 끌린다.
    let (spread, up) = match e.state {
        _ if e.spent => (0.0, 0.0),
        S::Guard { .. } => (0.8, 6.0 + (time * 18.0).sin() * 3.0),
        S::Howl { .. } | S::Thump { .. } => (1.0, 4.0 + (time * 16.0).sin() * 3.0),
        _ if tumble => (0.6, -2.0),
        _ if flying => (0.9, (time * 12.0 + e.pos.y * 0.03).sin() * 4.0),
        _ => (0.0, 0.0),
    };
    if spread > 0.0 {
        for side in [-1.0f32, 1.0] {
            let drag = if tumble && side == fx { 3.0 } else { 0.0 };
            let tip = body + vec2(side * (5.0 + 8.0 * spread), -1.0 - up + drag);
            draw_triangle(body + vec2(0.0, -2.0), body + vec2(0.0, 2.0), tip, OUTLINE);
            draw_triangle(
                body + vec2(0.0, -1.0),
                body + vec2(0.0, 1.0),
                tip - vec2(side, -0.5),
                BLUE,
            );
            let mid = body + (tip - body) * 0.6;
            rect(mid.x, mid.y, 1.0, 1.0, INK);
            rect(mid.x - side, mid.y + 1.0, 1.0, 1.0, BLUE_LIT);
        }
    }
    // 꼬리(검정) · 흰 허리.
    let tail = body + vec2(-fx * 6.0, 1.0);
    rect(tail.x - 2.0, tail.y - 1.0, 4.0, 3.0, INK);
    rect(
        body.x - fx * 4.0 - 1.0,
        body.y - 1.0,
        2.0,
        2.0,
        WHITE_FEATHER,
    );
    // 몸.
    let (rw, rh) = if tumble { (7.0, 4.0) } else { (6.0, 5.0) };
    draw_ellipse(body.x, body.y, rw + 1.0, rh + 1.0, 0.0, OUTLINE);
    draw_ellipse(body.x, body.y, rw, rh, 0.0, body_c);
    draw_ellipse(
        body.x - fx,
        body.y + 2.0,
        rw - 2.0,
        2.0,
        0.0,
        if hurt { HURT } else { BUFF_DARK },
    );
    // 접은 날개의 파란 띠(앉았을 때).
    if spread <= 0.0 {
        rect(body.x - fx * 3.0 - 1.0, body.y - 1.0, 4.0, 2.0, BLUE);
        rect(body.x - fx * 3.0, body.y - 1.0, 1.0, 1.0, BLUE_LIT);
        rect(body.x - fx * 3.0 + 2.0, body.y, 1.0, 1.0, INK);
    }
    // 머리: 앞쪽 위 — 볏 · 흰 목 · 검은 수염 줄 · 눈.
    let head = body + vec2(fx * 4.0, if tumble { 1.0 } else { -4.0 });
    draw_circle(head.x, head.y, 4.0, OUTLINE);
    draw_circle(head.x, head.y, 3.0, body_c);
    rect(head.x - 1.0, head.y - 5.0, 2.0, 2.0, BUFF_DARK);
    rect(
        head.x + fx * 1.0 - 1.0,
        head.y + 1.0,
        2.0,
        2.0,
        WHITE_FEATHER,
    );
    rect(head.x + fx * 1.0, head.y + 1.0, 1.0, 2.0, INK);
    rect(head.x + fx * 1.0, head.y - 1.0, 1.0, 1.0, INK);
    // 부리.
    rect(
        head.x + fx * 3.0 - if left { 1.0 } else { 0.0 },
        head.y,
        2.0,
        1.0,
        INK,
    );
    // 구르는 동안 머리 위 별 대신 깃 하나가 날린다.
    if tumble && !shadow_pass() {
        let ph = (time * 1.4).fract();
        rect(
            body.x + 4.0 - ph * 8.0,
            body.y - 8.0 - ph * 6.0,
            2.0,
            1.0,
            BLUE,
        );
    }
}
