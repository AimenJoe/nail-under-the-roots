//! 배우: Naïl·모모(플레이어), 적, 이웃(보리·할매), 발톱 자국·먹기·지렁이·굴 둔덕·혀·투사체·도토리, 부채꼴.

use super::*;
use crate::art::frame as F;

/// 컷씬 배우(월드 패스 안에서, begin_world 뒤 present 전에).
pub fn draw_actor(pos: Vec2, facing: Vec2, color: Color) {
    let p = pos.round();
    draw_ellipse(p.x, p.y + 6.0, 7.0, 3.0, 0.0, SHADOW);
    draw_rectangle(p.x - 6.0, p.y - 6.0, 12.0, 12.0, color);
    let nose = p + facing * 8.0;
    draw_circle(nose.x.round(), nose.y.round(), 2.0, WHITE);
}

pub(super) fn draw_player(p: &Player, alpha: f32, time: f32) {
    let pos = lerp(p.prev_pos, p.pos, alpha);
    let body = if p.flash > 0.0 { WHITE } else { world::MOLE };
    match p.state {
        player::State::Dead | player::State::Revive { .. } => {
            draw_rectangle(pos.x - 8.0, pos.y - 2.0, 16.0, 5.0, GRAY);
            return;
        }
        player::State::Burrow { time: bt } => {
            // 그림자(흙더미)만. 작게 꿈틀. 힘을 모으면(0158) 더 빨리·크게 들썩이고 더미가 부푼다.
            let charge = p.burrow_charge();
            let wob = ((bt * (40.0 + 40.0 * charge)).sin() * (1.0 + charge)).round();
            let grow = 2.0 * charge;
            draw_ellipse(
                pos.x,
                pos.y + 2.0,
                8.0 + wob + grow,
                4.0 + grow * 0.5,
                0.0,
                SHADOW,
            );
            draw_ellipse(pos.x, pos.y, 6.0 + grow, 3.0 + grow * 0.5, 0.0, world::DIRT);
            return;
        }
        _ => {}
    }
    // 무적 중 깜빡임.
    if p.invuln > 0.0 && ((time * 24.0) as i32) % 2 == 0 && p.flash <= 0.0 {
        draw_rectangle_lines(pos.x - 6.0, pos.y - 6.0, 12.0, 12.0, 1.0, world::MOLE);
    } else {
        draw_rectangle(pos.x - 6.0, pos.y - 6.0, 12.0, 12.0, body);
    }
    let nose = pos + p.facing * 8.0;
    draw_circle(nose.x.round(), nose.y.round(), 2.0, WHITE);
}

/// 공격 이펙트(발톱 자국 세 줄)와 솟구침 고리. 무브셋 수치를 따른다.
pub(super) fn draw_player_fx(p: &Player, alpha: f32) {
    let pos = lerp(p.prev_pos, p.pos, alpha);
    if let Some((item, k)) = p.eat_progress() {
        draw_eating(pos, p.face_left, item, k);
    }
    if let Some(k) = p.revive_progress() {
        draw_reviving(pos, p.face_left, k);
    }
    match p.state {
        player::State::Attack { idx, time: at, dir } => {
            let hit = p.moveset.hits[idx];
            let (a0, a1) = hit.active;
            let origin = pos + dir * 2.0;
            let finisher = idx == p.moveset.last();
            if at >= a0 && at <= a1 + 0.04 {
                let k = ((at - a0) / (a1 - a0 + 0.04)).clamp(0.0, 1.0);
                if finisher {
                    draw_sector(
                        origin,
                        dir,
                        hit.range,
                        Color::new(1.0, 1.0, 1.0, 0.25 * (1.0 - k)),
                    );
                }
                // 자국이 지나가는 쪽 = 친 발(0082): 짝수 타는 위에서 아래로, 홀수 타는 아래에서 위로, 마지막 타는 둘 다(X).
                let mark = p.moveset.mark;
                if finisher {
                    draw_claw_marks(origin, dir, hit.range, k, true, mark, 1.0);
                    draw_claw_marks(origin, dir, hit.range, k, true, mark, -1.0);
                } else {
                    let sweep = if idx % 2 == 0 { 1.0 } else { -1.0 };
                    draw_claw_marks(origin, dir, hit.range, k, false, mark, sweep);
                }
            } else if at < a0 {
                draw_sector_lines(
                    origin,
                    dir,
                    hit.range * 0.5,
                    Color::new(0.6, 0.45, 0.3, 0.6),
                );
            }
        }
        // 강공격 모으기(0161): 발톱 끝에 빛이 모이고, 다 모이면 밝게 맥박친다. 발밑 게이지 고리(0202).
        player::State::Charging { time: ct, dir, .. } => {
            let k = (ct / p.charge_time()).clamp(0.0, 1.0);
            let claw = pos + dir * 7.0;
            let pulse = if k >= 1.0 {
                0.7 + 0.3 * (ct * 20.0).sin()
            } else {
                0.2 + k * 0.6
            };
            draw_circle(
                claw.x.round(),
                claw.y.round(),
                2.0 + 4.0 * k,
                Color::new(1.0, 0.95, 0.8, 0.5 * pulse),
            );
            draw_rectangle(
                claw.x.round(),
                claw.y.round(),
                1.0,
                1.0,
                Color::new(1.0, 1.0, 1.0, pulse),
            );
            if k >= 1.0 {
                draw_sector_lines(
                    pos + dir * 2.0,
                    dir,
                    p.moveset.heavy().range * 0.5,
                    Color::new(1.0, 0.9, 0.6, 0.5),
                );
            }
        }
        player::State::Heavy { time: at, dir, .. } => {
            let hit = p.moveset.heavy();
            let (a0, a1) = hit.active;
            let origin = pos + dir * 2.0;
            if at >= a0 && at <= a1 + 0.04 {
                let k = ((at - a0) / (a1 - a0 + 0.04)).clamp(0.0, 1.0);
                draw_sector(
                    origin,
                    dir,
                    hit.range,
                    Color::new(1.0, 0.95, 0.8, 0.35 * (1.0 - k)),
                );
                let mark = p.moveset.mark;
                draw_claw_marks(origin, dir, hit.range, k, true, mark, 1.0);
                draw_claw_marks(origin, dir, hit.range, k, true, mark, -1.0);
                draw_sector_lines(
                    origin,
                    dir,
                    hit.range,
                    Color::new(1.0, 0.9, 0.6, 0.8 * (1.0 - k)),
                );
            } else if at < a0 {
                draw_sector_lines(
                    origin,
                    dir,
                    hit.range * 0.6,
                    Color::new(1.0, 0.85, 0.5, 0.7),
                );
            }
        }
        player::State::Drill { time: dt, dir, .. } if dt < t::DRILL_REV => {
            // 시동: 몸이 떨리고, 앞에 작은 드릴이 점점 커지며 돈다. 주변에 기운 고리가 조여 든다.
            let k = dt / t::DRILL_REV;
            let side = vec2(-dir.y, dir.x);
            let base = pos + dir * 3.0;
            let tip = pos + dir * (6.0 + 9.0 * k);
            let claw = Color::new(0.97, 0.93, 0.85, 1.0);
            // 받은 그림(`den.png`, 사장 2026-12-01 판정: 흰 세모)이 있으면 드릴은 그것으로: 시동 동안 작게 시작해 커지며 돈다.
            if !crate::art::draw_den_drill(
                pos + dir * (5.0 + 5.0 * k),
                dir.to_angle(),
                0.5 + 0.5 * k,
                ((dt * 30.0) as i32) % 2 == 0,
                WHITE,
            ) {
                draw_triangle(base + side * 5.0, base - side * 5.0, tip, OUTLINE);
                draw_triangle(base + side * 4.0, base - side * 4.0, tip - dir, claw);
            }
            let rage = world::RAGE;
            let spin = dt * 40.0;
            for i in 0..6 {
                let a = spin + i as f32 * std::f32::consts::TAU / 6.0;
                let r = 18.0 * (1.0 - k) + 8.0;
                let q = pos + Vec2::from_angle(a) * r;
                let q2 = pos + Vec2::from_angle(a - 0.5) * (r + 4.0);
                draw_line(
                    q.x,
                    q.y,
                    q2.x,
                    q2.y,
                    1.0,
                    Color::new(rage.r, rage.g, rage.b, 0.5 + 0.5 * k),
                );
            }
            // 겨누기(0139): 나갈 쪽으로 점선, 겨눈 적에는 모서리 표시. 8방향 입력 사이의 적도 맞춘다는 것을 보여 준다.
            let guide = Color::new(rage.r, rage.g, rage.b, 0.35 + 0.45 * k);
            let len = p
                .drill_lock
                .map_or(72.0, |q| ((q - pos).length() - 8.0).clamp(14.0, 240.0));
            let mut d = 14.0;
            while d < len {
                let q = (pos + dir * d).round();
                draw_rectangle(q.x, q.y, 1.0, 1.0, guide);
                d += 6.0;
            }
            if let Some(q) = p.drill_lock {
                let q = q.round();
                let r = 9.0 - 2.0 * k;
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let c = vec2(q.x + sx * r, q.y + sy * r);
                    // 모서리 점에서 안쪽으로 3px씩(그 점 포함 4px).
                    let x0 = if sx < 0.0 { c.x } else { c.x - 3.0 };
                    let y0 = if sy < 0.0 { c.y } else { c.y - 3.0 };
                    draw_rectangle(x0, c.y, 4.0, 1.0, guide);
                    draw_rectangle(c.x, y0, 1.0, 4.0, guide);
                }
            }
        }
        player::State::Drill { time: dt, dir, .. } => {
            // 앞쪽 원뿔 드릴: 줄무늬가 돌아간다.
            let dt = dt - t::DRILL_REV;
            let side = vec2(-dir.y, dir.x);
            let base = pos + dir * 3.0;
            let tip = pos + dir * 17.0;
            let claw = Color::new(0.97, 0.93, 0.85, 1.0);
            let shade = Color::new(0.62, 0.55, 0.48, 1.0);
            // 받은 그림이 있으면 그것을 나아가는 쪽으로 돌리고, 위아래로 번갈아 뒤집어 돌게 한다(홈이 비스듬하다).
            if !crate::art::draw_den_drill(
                pos + dir * 10.0,
                dir.to_angle(),
                1.0,
                ((dt * 30.0) as i32) % 2 == 0,
                WHITE,
            ) {
                draw_triangle(base + side * 7.0, base - side * 7.0, tip, OUTLINE);
                draw_triangle(base + side * 6.0, base - side * 6.0, tip - dir, claw);
                for k in 0..3 {
                    let f = ((dt * 22.0 + k as f32 / 3.0).fract() * 0.9) + 0.05;
                    let a = base + (tip - base) * f;
                    let w = 5.0 * (1.0 - f);
                    draw_line(
                        a.x + side.x * w,
                        a.y + side.y * w,
                        a.x - side.x * w * 0.3,
                        a.y - side.y * w * 0.3,
                        1.0,
                        shade,
                    );
                }
            }
            // 바람 줄: 몸 양옆으로 길게, 깜빡이며.
            for k in 0..4 {
                let off = [8.0, -8.0, 12.0, -12.0][k];
                let len = 10.0 + 8.0 * (((dt * 30.0) as usize + k) % 3) as f32;
                let a = pos + side * off - dir * 2.0;
                let b = a - dir * len;
                draw_line(a.x, a.y, b.x, b.y, 1.0, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            // 화면을 가로지르는 속도선(카메라 둘레에 흩뿌린 고정 무늬가 반대로 흐른다).
            for i in 0..10 {
                let h = (i as f32 * 37.7).sin() * 0.5 + 0.5;
                let lane = (h - 0.5) * 200.0;
                let flow = ((dt * 3.0 + i as f32 * 0.137).fract() - 0.5) * 360.0;
                let a = pos + side * lane - dir * flow;
                let b = a - dir * 24.0;
                draw_line(a.x, a.y, b.x, b.y, 1.0, Color::new(1.0, 1.0, 1.0, 0.25));
            }
        }
        player::State::Burrow { time: bt } if p.burrow_charge() > 0.0 => {
            // 힘 모으기(0158): 솟구칠 반지름까지 자라는 흙빛 고리가 맥박친다. 다 모이면 밝게.
            let charge = p.burrow_charge();
            let r = p.emerge_radius_for(charge);
            let pulse = 0.5 + 0.5 * (bt * 18.0).sin();
            let a = 0.25 + 0.35 * charge + 0.15 * pulse;
            let c = if charge >= 1.0 {
                Color::new(1.0, 0.95, 0.8, a)
            } else {
                Color::new(world::DIRT.r, world::DIRT.g, world::DIRT.b, a)
            };
            draw_circle_lines(pos.x, pos.y, r, 1.0, c);
        }
        player::State::Emerge { time: et, charge } => {
            let p01 = et / t::EMERGE_TIME;
            let r = 6.0 + (p.emerge_radius_for(charge) - 6.0) * p01;
            draw_circle_lines(
                pos.x,
                pos.y,
                r,
                1.5 + charge,
                Color::new(1.0, 1.0, 1.0, 1.0 - p01),
            );
        }
        _ => {}
    }
    draw_beat_cue(p, pos);
}

/// 박자 고리와 음표(0174): 스윙이 시작되면 큰 고리가 과녁 고리로 닫히고, 닿는 순간이 박자. 창 안이면 둘 다 밝게,
/// 창 전에 눌러 기다리는 중이면 호박색. 박자가 지나면 흐려진다. 맞춘 박자 수는 머리 위 음표.
/// 강공격 모으기 게이지(0202): 발밑 타원이 위에서부터 시계 방향으로 찬다. 다 모이면 한 바퀴가 닫히고,
/// "딱 맞춘 강타" 창(`HEAVY_PERFECT`) 동안은 굵은 금빛 + 바깥으로 튀는 점 넷 — 지금 떼라. 창이 지나면 가는 흰 고리로 남는다.
/// 어두운 밑줄을 먼저 깔아 풀밭에서도 어두운 굴에서도 보인다(플레이어 표시라 예고와 달리 밑줄을 둔다).
/// 모양(차오르는 호 → 닫힌 고리 → 굵기)으로도 읽혀 색만으로 가르지 않는다.
/// 고리는 웅크린 발 줄(pos.y + 6~7)에 납작하게 깐다(0208): 예전 자리(가운데 +5, 세로 4.5)는 뒤쪽 호가 발보다 5px 위를
/// 지나 도토 꼬리와 다리 사이·모모 다리 사이 틈으로 비쳐, 몸 아랫도리를 가로로 자른 것처럼 보였다.
fn draw_charge_ring(pos: Vec2, ct: f32, full: f32) {
    let c = vec2(pos.x.round(), (pos.y + 7.0).round());
    let (rx, ry) = (10.0, 3.5);
    let at = |a: f32| c + vec2(a.sin() * rx, -a.cos() * ry);
    const N: usize = 28;
    let k = (ct / full).clamp(0.0, 1.0);
    let over = ct - full;
    let perfect = (0.0..=t::HEAVY_PERFECT).contains(&over);
    let seg = |i: usize, w: f32, col: Color| {
        let a0 = i as f32 / N as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / N as f32 * std::f32::consts::TAU;
        let (p0, p1) = (at(a0), at(a1));
        draw_line(p0.x, p0.y, p1.x, p1.y, w, col);
    };
    let back = Color::new(0.10, 0.06, 0.10, 0.55);
    for i in 0..N {
        seg(i, 2.0, back);
    }
    if k < 1.0 {
        let n = (k * N as f32).floor() as usize;
        for i in 0..n {
            seg(i, 2.0, Color::new(1.0, 0.93, 0.75, 1.0));
        }
    } else if perfect {
        let gold = Color::new(1.0, 0.82, 0.30, 1.0);
        for i in 0..N {
            seg(i, 2.0, gold);
        }
        // 다 찬 순간부터 바깥으로 튀는 점 넷.
        let s = over / t::HEAVY_PERFECT;
        for q in 0..4 {
            let a = q as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
            let p = c + vec2(
                a.sin() * (rx + 2.0 + 4.0 * s),
                -a.cos() * (ry + 1.0 + 2.0 * s),
            );
            draw_rectangle(
                p.x.round(),
                p.y.round(),
                1.0,
                1.0,
                Color::new(1.0, 0.95, 0.7, 1.0 - s * 0.6),
            );
        }
    } else {
        let a = 0.55 + 0.25 * (ct * 8.0).sin();
        for i in 0..N {
            seg(i, 1.0, Color::new(1.0, 1.0, 1.0, a));
        }
    }
}

/// 모으기 게이지는 바닥에(스프라이트 밑에) 그린다 — 몸 뒤쪽 호는 몸에 가리고 발 앞쪽 호가 보인다.
pub(super) fn draw_charge_under(p: &Player, alpha: f32) {
    if let player::State::Charging { time: ct, .. } = p.state {
        draw_charge_ring(lerp(p.prev_pos, p.pos, alpha), ct, p.charge_time());
    }
}

/// 멀리뛰기 조준(0211): 모모·도토가 달리는 동안 내려앉을 자리를 바닥에(스프라이트 밑에). 거리는 `JUMP_DIST`(모모는 앞쪽 적에게 붙으면 그 적까지, 0213),
/// 벽에 막히면 막히는 자리까지. 모모는 밟기 둘레(타격과 같은 반지름), 도토는 작은 고리. 아직 덜 달렸으면(떼도 안 뛴다)
/// 흐린 고리만, 뛸 수 있으면 밝게 숨 쉬고 가는 길에 점. 어두운 밑줄을 깔아 풀밭·굴 어디서나 보인다(모으기 고리와 같은 약속).
pub(super) fn draw_jump_aim(w: &World, alpha: f32) {
    let p = &w.player;
    let Some((to, ready, locked)) = p.jump_aim() else {
        return;
    };
    let from = lerp(p.prev_pos, p.pos, alpha);
    let dir = to.normalize_or(p.facing);
    let reach = w.room.ray_len(from, dir, p.radius(), to.length());
    let to = from + dir * reach;
    let feet = vec2(0.0, 6.0);
    let stomp = w.character == crate::equipment::Character::Momo;
    let r = if stomp { p.jump_stomp_radius() } else { 6.0 };
    let pulse = 0.5 + 0.5 * (w.time * 9.0).sin();
    let a = if ready { 0.7 + 0.3 * pulse } else { 0.3 };
    let col = if stomp {
        Color::new(1.0, 0.78, 0.86, a)
    } else {
        Color::new(1.0, 0.80, 0.42, a)
    };
    let back = Color::new(0.10, 0.06, 0.10, 0.55 * a);
    let c = (to + feet).round();
    draw_circle_lines(c.x, c.y, r, 2.5, back);
    draw_circle_lines(c.x, c.y, r, if locked { 2.0 } else { 1.0 }, col);
    if locked {
        // 적에게 붙었다(0213): 고리 바깥 네 귀퉁이 꺾쇠가 안으로 조여 든다.
        let k = r + 3.0 + 2.0 * (1.0 - pulse);
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let q = c + vec2(sx * k * 0.75, sy * k * 0.75);
            draw_rectangle(
                q.x.round() - if sx < 0.0 { 0.0 } else { 2.0 },
                q.y.round(),
                3.0,
                1.0,
                col,
            );
            draw_rectangle(
                q.x.round(),
                q.y.round() - if sy < 0.0 { 0.0 } else { 2.0 },
                1.0,
                3.0,
                col,
            );
        }
    }
    if !ready {
        return;
    }
    // 가운데 표시와 가는 길의 점(12px마다).
    draw_rectangle(c.x - 1.0, c.y - 1.0, 3.0, 3.0, back);
    draw_rectangle(c.x, c.y, 1.0, 1.0, col);
    let n = (reach / 12.0) as i32;
    for i in 1..n {
        let q = (from + feet + dir * (i as f32 * 12.0)).round();
        draw_rectangle(q.x, q.y, 1.0, 1.0, Color::new(col.r, col.g, col.b, 0.5 * a));
    }
}

/// 턱 쪽으로 누르는 동안 아래 단에 내려앉을 자리(0350 — 한쪽으로만 가는 길은 위에서도 어디로 떨어지는지 보여야 한다):
/// 그림자 타원이 기다림(`LEDGE_HOLD`)만큼 차오르고, 다 차면 뛴다.
pub(super) fn draw_ledge_aim(w: &World) {
    let Some((to, k)) = w.player.ledge_aim() else {
        return;
    };
    let c = (to + vec2(0.0, 6.0)).round();
    // 그림자(몸 그림자와 같은 짙기)가 차오르고, 크림 테는 늘 다 큰 자리에.
    let s = 0.3 + 0.7 * k;
    draw_ellipse(
        c.x,
        c.y,
        6.0 * s,
        3.0 * s,
        0.0,
        Color::new(0.05, 0.04, 0.06, 0.30 + 0.20 * k),
    );
    draw_ellipse_lines(
        c.x,
        c.y,
        7.0,
        3.5,
        0.0,
        1.0,
        Color::new(1.0, 0.92, 0.66, 0.55 + 0.45 * k),
    );
}

/// 모모 이어 뛰기 조준(0261): 첫 내려앉을 자리의 고리와 가는 길의 점, 적에게 붙으면 그 적에 꺾쇠.
pub(super) fn draw_chain_aim(w: &World, alpha: f32) {
    let p = &w.player;
    let Some((dir, lock)) = p.chain_preview() else {
        return;
    };
    let from = lerp(p.prev_pos, p.pos, alpha);
    let distance = chain_aim_distance(p.state, alpha);
    let reach = w.room.ray_len(from, dir, p.radius(), distance);
    let to = from + dir * reach;
    let pulse = 0.5 + 0.5 * (w.time * 9.0).sin();
    let a = 0.7 + 0.3 * pulse;
    let col = Color::new(1.0, 0.78, 0.86, a);
    let back = Color::new(0.10, 0.06, 0.10, 0.55 * a);
    let feet = vec2(0.0, 6.0);
    let c = (to + feet).round();
    let r = p.chain_radius();
    draw_circle_lines(c.x, c.y, r, 2.5, back);
    draw_circle_lines(c.x, c.y, r, if lock.is_some() { 2.0 } else { 1.0 }, col);
    for i in 1..((reach / 12.0) as i32) {
        let q = (from + feet + dir * (i as f32 * 12.0)).round();
        draw_rectangle(q.x, q.y, 1.0, 1.0, Color::new(col.r, col.g, col.b, 0.5 * a));
    }
    if let Some(q) = lock {
        let q = q.round();
        let k = 9.0 + 2.0 * (1.0 - pulse);
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let c = vec2(q.x + sx * k, q.y + sy * k);
            let x0 = if sx < 0.0 { c.x } else { c.x - 3.0 };
            let y0 = if sy < 0.0 { c.y } else { c.y - 3.0 };
            draw_rectangle(x0, c.y, 4.0, 1.0, col);
            draw_rectangle(c.x, y0, 1.0, 4.0, col);
        }
    }
}

fn chain_aim_distance(state: player::State, alpha: f32) -> f32 {
    match state {
        player::State::Chain { time, .. } => {
            let elapsed = (time - t::TICK_DT * (1.0 - alpha)).clamp(0.0, t::CHAIN_HOP_TIME);
            t::CHAIN_HOP_DIST * (1.0 - elapsed / t::CHAIN_HOP_TIME)
        }
        _ => t::CHAIN_HOP_DIST,
    }
}

/// 다 모인 강공격을 쥐고 있는 동안 몸에 얹는 흰 실루엣의 투명도(0202). 딱 맞춘 창 동안 가장 밝다. 아니면 0.
fn charge_glow(p: &Player) -> f32 {
    match p.state {
        player::State::Charging { time: ct, .. } if ct >= p.charge_time() && !shadow_pass() => {
            if ct - p.charge_time() <= t::HEAVY_PERFECT {
                0.6
            } else {
                0.16 + 0.1 * (ct * 8.0).sin()
            }
        }
        _ => 0.0,
    }
}

fn draw_beat_cue(p: &Player, pos: Vec2) {
    let (x, y) = (pos.x.round(), pos.y.round());
    if let Some(c) = p.beat_cue() {
        let k = c.k.min(1.0);
        let r = t::BEAT_RING_START + (t::BEAT_RING_END - t::BEAT_RING_START) * k;
        // 박자가 지난 뒤는 창 하나만큼에 걸쳐 사라진다.
        let fade = if c.k > 1.0 {
            (1.0 - (c.k - 1.0) * p.moveset.beat / (p.beat_window() * 2.0)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (col, w) = if c.window {
            (Color::new(1.0, 1.0, 1.0, 0.95 * fade), 1.5)
        } else if c.waiting {
            (Color::new(1.0, 0.8, 0.35, 0.8 * fade), 1.0)
        } else {
            (Color::new(1.0, 1.0, 1.0, 0.4 * fade), 1.0)
        };
        draw_circle_lines(
            x,
            y,
            t::BEAT_RING_END,
            1.0,
            Color::new(1.0, 1.0, 1.0, 0.3 * fade),
        );
        draw_circle_lines(x, y, r, w, col);
        // 박자 순간(0180): 과녁 고리가 한 번 굵고 하얗게 번쩍인다(박자 앞뒤 반 창 동안). "지금"이 모양으로도 보이게.
        let d = (c.k - 1.0).abs() * p.beat_period();
        if d <= p.beat_window() * 0.5 {
            let a = 1.0 - d / (p.beat_window() * 0.5);
            draw_circle_lines(x, y, t::BEAT_RING_END, 2.5, Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let (n, show) = p.beat_pips();
    if n > 0 && show > 0.0 {
        let a = (show / 0.3).min(1.0);
        let n = n.min(6);
        let x0 = x - 2.0 * (n as f32 - 1.0);
        for i in 0..n {
            let px = x0 + 4.0 * i as f32;
            let py = y - 15.0;
            // 작은 음표: 머리(2×2)와 꼬리(1×3).
            draw_rectangle(px - 1.0, py + 1.0, 2.0, 2.0, Color::new(1.0, 1.0, 1.0, a));
            draw_rectangle(px + 1.0, py - 2.0, 1.0, 4.0, Color::new(1.0, 1.0, 1.0, a));
        }
    }
}

/// 드릴 돌진 잔상: 지나온 길에 분노색 그림자 셋. 그림이 있으면 Naïl 실루엣, 없으면 원.
pub(super) fn draw_drill_trail(art: Option<&Art>, p: &Player, alpha: f32) {
    let player::State::Drill { time, dir, .. } = p.state else {
        return;
    };
    if time < t::DRILL_REV {
        return;
    }
    let pos = lerp(p.prev_pos, p.pos, alpha);
    let rage = world::RAGE;
    for i in 1..4 {
        let q = pos - dir * (i as f32 * 9.0);
        let a = 0.45 - i as f32 * 0.12;
        let c = Color::new(rage.r, rage.g, rage.b, a);
        match art {
            Some(art) => draw_texture_ex(
                &art.nail,
                art::nail_origin(q).x.round(),
                art::nail_origin(q).y.round(),
                c,
                DrawTextureParams {
                    source: Some(art::nail_cell(2, 4)),
                    dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
                    flip_x: p.face_left,
                    ..Default::default()
                },
            ),
            None => draw_circle(q.x, q.y, t::PLAYER_RADIUS, c),
        }
    }
}

/// 발톱 자국: 전방 호를 따라 세 줄. 휘두르는 동안 펼쳐지고 끝에서 옅어진다.
/// `sweep` 1 = 호의 한쪽 끝에서, −1 = 반대쪽 끝에서 펼친다(번갈아 치는 발).
pub(super) fn draw_claw_marks(
    origin: Vec2,
    dir: Vec2,
    r: f32,
    k: f32,
    strong: bool,
    mark: Color,
    sweep: f32,
) {
    let base = dir.y.atan2(dir.x);
    let span = std::f32::consts::FRAC_PI_2 * 0.95;
    let reveal = (k * 1.6).min(1.0);
    let fade = 1.0 - ((k - 0.6) / 0.4).clamp(0.0, 1.0);
    let col = if strong {
        Color::new(
            (mark.r + 1.0) * 0.5,
            (mark.g + 1.0) * 0.5,
            (mark.b + 1.0) * 0.5,
            fade,
        )
    } else {
        Color::new(mark.r, mark.g, mark.b, 0.9 * fade)
    };
    let thick = if strong { 2.0 } else { 1.0 };
    let steps = 10;
    for line in 0..3 {
        let rr = r - line as f32 * 3.0;
        let a_start = base - span * sweep;
        let a_end = a_start + 2.0 * span * reveal * sweep;
        let mut prev = origin + vec2(a_start.cos(), a_start.sin()) * rr;
        for i in 1..=steps {
            let a = a_start + (a_end - a_start) * i as f32 / steps as f32;
            let q = origin + vec2(a.cos(), a.sin()) * rr;
            draw_line(prev.x, prev.y, q.x, q.y, thick, col);
            prev = q;
        }
    }
}

pub(super) fn draw_projectile(p: &enemy::Projectile, alpha: f32) {
    let pos = lerp(p.prev_pos, p.pos, alpha);
    // 되돌린 투사체는 하얗게 + 꼬리.
    let c = if p.friendly { WHITE } else { world::PROJECTILE };
    if p.friendly {
        let tail = pos - p.vel.normalize_or_zero() * 5.0;
        draw_line(
            pos.x,
            pos.y,
            tail.x,
            tail.y,
            2.0,
            Color::new(1.0, 1.0, 1.0, 0.5),
        );
    }
    if !p.friendly {
        // 다람쥐의 도토리. 날아가며 돈다.
        draw_acorn(pos, (pos.x + pos.y) * 0.25);
        return;
    }
    draw_circle(pos.x, pos.y, p.radius(), c);
    draw_circle_lines(pos.x, pos.y, p.radius() + 0.5, 1.0, world::PROJECTILE);
}

/// 도토가 던진 도토리(0195): 적의 도토리와 같은 그림, 큰 도토리는 두 배 크기. 날아가며 돈다.
/// 도꼬마리 한 알(0358): 진한 테두리의 올리브 씨에 갈고리 가시 넷. 날아가는 탄과 적에게 붙은 표시가 같이 쓴다.
fn draw_burr(p: Vec2) {
    let (x, y) = (p.x.round(), p.y.round());
    for (dx, dy) in [(-2.0, -2.0), (1.0, -2.0), (-2.0, 1.0), (1.0, 1.0)] {
        draw_rectangle(x + dx, y + dy, 1.0, 1.0, OUTLINE);
    }
    draw_rectangle(x - 1.0, y - 2.0, 2.0, 4.0, OUTLINE);
    draw_rectangle(x - 2.0, y - 1.0, 4.0, 2.0, OUTLINE);
    draw_rectangle(
        x - 1.0,
        y - 1.0,
        2.0,
        2.0,
        Color::new(0.66, 0.62, 0.34, 1.0),
    );
    draw_rectangle(
        x - 1.0,
        y - 1.0,
        1.0,
        1.0,
        Color::new(0.84, 0.80, 0.50, 1.0),
    );
}

/// 단풍 씨앗(0458): 짙은 갈색 씨 한 알에 날개 하나 — 날개가 씨를 축으로 돈다(맴도는 동안은 천천히 보이게 `spin`으로).
/// 불투명한 점 그림: 테두리 · 씨 · 날개(밝은 살구빛, 끝 한 점 더 밝게).
/// 진흙 덩이(0463): 포물선 — 바닥엔 그림자, 덩이는 날아간 몫만큼 떠오른다(가운데서 가장 높이). 흙빛 덩이에 젖은 빛 하나.
fn draw_clod(pos: Vec2, s: &world::toss::Shot) {
    let k = (1.0 - s.left / s.lob).clamp(0.0, 1.0);
    let h = (std::f32::consts::PI * k).sin() * crate::tuning::CLOD_ARC;
    let g = pos.round();
    draw_ellipse(
        g.x,
        g.y + 1.0,
        3.0,
        1.5,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    let p = vec2(g.x, (pos.y - h).round());
    let r = s.radius.round();
    draw_circle(p.x, p.y, r + 1.0, OUTLINE);
    draw_circle(p.x, p.y, r, Color::new(0.46, 0.34, 0.22, 1.0));
    draw_rectangle(
        p.x - 2.0,
        p.y + 1.0,
        4.0,
        1.0,
        Color::new(0.34, 0.24, 0.16, 1.0),
    );
    draw_rectangle(
        p.x - 1.0,
        p.y - 2.0,
        2.0,
        1.0,
        Color::new(0.70, 0.58, 0.42, 1.0),
    );
}

fn draw_samara(pos: Vec2, spin: f32) {
    let p = pos.round();
    let a = spin * 14.0;
    let d = Vec2::from_angle(a);
    for k in 1..=5 {
        let q = (p + d * k as f32).round();
        let side = (q + vec2(-d.y, d.x)).round();
        draw_rectangle(side.x, side.y, 1.0, 1.0, OUTLINE);
        draw_rectangle(
            q.x,
            q.y,
            1.0,
            1.0,
            if k == 5 { SAMARA_TIP } else { SAMARA_WING },
        );
    }
    draw_circle(p.x, p.y, 2.0, OUTLINE);
    draw_circle(p.x, p.y, 1.2, SAMARA_SEED);
}

const SAMARA_WING: Color = Color::new(0.90, 0.66, 0.36, 1.0);
const SAMARA_TIP: Color = Color::new(0.98, 0.84, 0.56, 1.0);
const SAMARA_SEED: Color = Color::new(0.46, 0.26, 0.14, 1.0);

pub(super) fn draw_shot(s: &world::toss::Shot, alpha: f32) {
    let pos = lerp(s.prev, s.pos, alpha);
    if s.lob > 0.0 {
        draw_clod(pos, s);
        return;
    }
    let spin = (pos.x + pos.y) * 0.25;
    if s.strike.burr > 0.0 && s.splash <= 0.0 {
        draw_burr(pos);
    } else if s.samara {
        draw_samara(pos, s.spin);
    } else if s.stone {
        // 물수제비 돌(0452): 납작한 회색 강돌 — 옆으로 긴 타원에 윗면 빛 한 줄. 돌지 않고 수면을 스치듯 납작하게.
        let p = pos.round();
        draw_ellipse(p.x, p.y, 3.5, 2.5, 0.0, OUTLINE);
        draw_ellipse(p.x, p.y, 2.5, 1.5, 0.0, Color::new(0.60, 0.64, 0.68, 1.0));
        draw_rectangle(
            p.x - 1.0,
            p.y - 1.0,
            2.0,
            1.0,
            Color::new(0.84, 0.88, 0.90, 1.0),
        );
    } else if s.seed {
        // 해바라기씨(0266): 작은 검은 물방울 꼴에 흰 줄 하나, 날아가는 쪽을 향한다.
        let p = pos.round();
        let d = s.vel.normalize_or(vec2(1.0, 0.0));
        let tail = (p - d * 1.5).round();
        draw_circle(p.x, p.y, 2.0, OUTLINE);
        draw_circle(tail.x, tail.y, 1.5, OUTLINE);
        draw_circle(p.x, p.y, 1.2, Color::new(0.24, 0.22, 0.24, 1.0));
        draw_rectangle(p.x, p.y - 1.0, 1.0, 1.0, Color::new(0.92, 0.90, 0.80, 1.0));
    } else if s.splash > 0.0 {
        let p = pos.round();
        draw_circle(p.x, p.y, 4.5, OUTLINE);
        draw_circle(p.x, p.y + 0.5, 3.8, Color::new(0.82, 0.56, 0.30, 1.0));
        let up = Vec2::from_angle(spin - std::f32::consts::FRAC_PI_2);
        let cap = (p + up * 2.5).round();
        draw_rectangle(
            cap.x - 3.0,
            cap.y - 1.5,
            6.0,
            3.0,
            Color::new(0.42, 0.28, 0.18, 1.0),
        );
    } else if s.bounce > 0 || (s.radius < t::ACORN_RADIUS && s.split == 0 && !s.thorns) {
        if s.radius < t::ACORN_RADIUS {
            // 호두 조각(0246): 작은 껍질 부스러기.
            let p = pos.round();
            draw_rectangle(p.x - 1.5, p.y - 1.5, 3.0, 3.0, OUTLINE);
            draw_rectangle(
                p.x - 1.0,
                p.y - 1.0,
                2.0,
                2.0,
                Color::new(0.82, 0.70, 0.50, 1.0),
            );
        } else {
            // 솔방울(0246): 길쭉하고 비늘 줄.
            let p = pos.round();
            let d = Vec2::from_angle(spin);
            for k in -1..=1 {
                let q = (p + d * k as f32 * 1.6).round();
                draw_circle(q.x, q.y, 2.2, OUTLINE);
            }
            for k in -1..=1 {
                let q = (p + d * k as f32 * 1.6).round();
                draw_circle(q.x, q.y, 1.5, Color::new(0.56, 0.38, 0.22, 1.0));
                draw_rectangle(q.x, q.y - 1.0, 1.0, 1.0, Color::new(0.74, 0.54, 0.32, 1.0));
            }
        }
    } else if s.split > 0 {
        // 호두(0246): 크고 둥근 연갈색, 가운데 금.
        let p = pos.round();
        draw_circle(p.x, p.y, s.radius + 0.5, OUTLINE);
        draw_circle(p.x, p.y, s.radius - 0.5, Color::new(0.82, 0.70, 0.50, 1.0));
        let d = Vec2::from_angle(spin);
        draw_line(
            p.x - d.x * 3.0,
            p.y - d.y * 3.0,
            p.x + d.x * 3.0,
            p.y + d.y * 3.0,
            1.0,
            Color::new(0.52, 0.40, 0.26, 1.0),
        );
    } else if s.thorns {
        // 밤송이(0246): 가시 돋친 공.
        let p = pos.round();
        for k in 0..8 {
            let d = Vec2::from_angle(spin + k as f32 * std::f32::consts::FRAC_PI_4);
            let q = (p + d * 3.5).round();
            draw_rectangle(q.x, q.y, 1.0, 1.0, Color::new(0.90, 0.84, 0.50, 1.0));
        }
        draw_circle(p.x, p.y, 3.0, OUTLINE);
        draw_circle(p.x, p.y, 2.2, Color::new(0.50, 0.34, 0.20, 1.0));
    } else {
        draw_acorn(pos, spin);
    }
}

/// 가시 덤불(0246): 바닥의 가시 줄기. 사라질 때 옅어진다. 찌를 때(`pulse`가 막 돌았을 때) 가시 끝이 밝다.
pub(super) fn draw_thorn_patch(p: &world::toss::Patch, time: f32) {
    let fade = (p.left / 0.6).min(1.0);
    let (x, y) = (p.pos.x.round(), p.pos.y.round());
    let r = t::THORN_PATCH_RADIUS;
    draw_ellipse(
        x,
        y + 1.0,
        r,
        r * 0.55,
        0.0,
        Color::new(0.16, 0.24, 0.10, 0.35 * fade),
    );
    let stem = Color::new(0.30, 0.46, 0.22, fade);
    let tip = if p.pulse > t::THORN_PATCH_PERIOD - 0.1 {
        Color::new(1.0, 0.96, 0.80, fade)
    } else {
        Color::new(0.86, 0.90, 0.62, fade)
    };
    let seed = (p.pos.x * 3.0 + p.pos.y * 7.0) as i32;
    for k in 0..6 {
        let a = (seed + k * 61) as f32 * 0.37 + (time * 0.5).sin() * 0.05;
        let d = vec2(a.cos(), a.sin() * 0.55);
        let len = 4.0 + ((seed + k * 13).rem_euclid(4)) as f32;
        let base = vec2(x, y) + d * 2.0;
        let end = (base + d * len).round();
        draw_line(base.x, base.y, end.x, end.y, 1.0, stem);
        draw_rectangle(end.x, end.y - 1.0, 1.0, 1.0, tip);
    }
}

// ---- 그림 에셋 경로 -----------------------------------------------------------

/// 돌아온 보리(chief.png 줄 0, 40칸·발바닥 38, 0216). 발이 `pos.y + 6`.
pub fn draw_bori_at(art: &Art, pos: Vec2, face_left: bool, moving: bool, time: f32) {
    let frame = if moving {
        art.chief_walk(time * 6.0)
    } else {
        F::IDLE + ((time * 1.5) as u32) % 2
    };
    match art.chief(frame, false, false) {
        Some(c) => c.draw(vec2(pos.x, pos.y + 6.0), Vec2::ONE, face_left, WHITE),
        None => draw_circle(pos.x, pos.y, 10.0, Color::new(0.62, 0.45, 0.36, 1.0)),
    }
}

/// 빈 자리: 통나무 의자 + 시든 꽃잎 하나(모모가 돌아올 곳).
/// 모모가 숨은 흙 둔덕(0046): 따라오는 동안은 흙이 튀고, 멈춘 뒤엔 떨며 부풀어 오른다(튀어나올 예고).
pub(super) fn draw_dig_mound(pos: Vec2, ut: f32, windup: f32, time: f32) {
    let hold = ((ut - t::MOMO_DIG_TRACK) / windup.max(0.01)).clamp(0.0, 1.0);
    let shake = if hold > 0.0 && ((time * 50.0) as i32) % 2 == 0 {
        1.0
    } else {
        0.0
    };
    let (x, y) = ((pos.x + shake).round(), pos.y.round() + 4.0);
    let w = 6.0 + hold * 3.0;
    draw_ellipse(x, y + 1.0, w + 1.0, 3.5, 0.0, OUTLINE);
    draw_ellipse(x, y, w, 3.0 + hold, 0.0, world::DIRT);
    draw_ellipse(
        x - 1.0,
        y - 1.0,
        w * 0.5,
        1.2,
        0.0,
        Color::new(0.70, 0.54, 0.38, 1.0),
    );
    // 흙 부스러기
    for k in 0..3 {
        let ph = (time * 3.0 + k as f32 * 0.33).fract();
        let dx = (k as f32 - 1.0) * 4.0;
        let c = Color::new(0.55, 0.40, 0.28, 1.0 - ph);
        draw_rectangle(x + dx, y - 3.0 - ph * 5.0, 1.0, 1.0, c);
    }
    // 떨 때: 착지 고리처럼 둘레를 보여 준다.
    if hold > 0.0 {
        draw_circle_lines(
            x,
            y,
            8.0 + hold * 12.0,
            1.0,
            Color::new(1.0, 0.5, 0.5, 0.35 + 0.4 * hold),
        );
    }
}

/// 누룩 할매(마을, 0045): 흰 실 덩어리 + 버섯 갓 셋 + 감은 눈. 숨 쉰다. 새 그림(0219)이 없으면 코드 그림.
/// 참 엔딩 뒤(`awake`, 0270)엔 눈 뜬 칸 둘(4 놓아주기·5 기쁨)로 숨 쉰다.
pub(super) fn draw_halmae_at(art: &Art, pos: Vec2, time: f32, awake: bool) {
    if let Some(tex) = &art.halmae {
        let breath = ((time * 0.9) as u32) % 2;
        let frame = if awake {
            art::HALMAE_RELEASE + breath
        } else {
            breath
        };
        art::draw_halmae(
            tex,
            frame,
            false,
            vec2(pos.x, (pos.y - 9.0).round() + art::CRITTER_FOOT),
        );
        return;
    }
    let bob = ((time * 1.6).sin() * 1.0).round();
    let (x, y) = (pos.x.round(), pos.y.round() + 2.0 - bob);
    let pale = Color::new(0.86, 0.84, 0.93, 1.0);
    let shade = Color::new(0.66, 0.62, 0.78, 1.0);
    let cap = Color::new(0.78, 0.60, 0.38, 1.0);
    let cap_dark = Color::new(0.52, 0.38, 0.26, 1.0);
    // 바닥에 퍼진 실(바닥에 깔려 그림자 패스에서는 뺀다)
    for k in (0..5).filter(|_| !shadow_pass()) {
        let a = k as f32 * 1.2 + 0.3;
        let (dx, dy) = (a.cos() * 11.0, a.sin().abs() * 3.0 + 4.0);
        draw_line(
            x,
            y + 3.0,
            x + dx,
            y + dy,
            1.0,
            Color::new(0.90, 0.88, 0.96, 0.7),
        );
    }
    draw_ellipse(x, y, 9.0, 7.0, 0.0, OUTLINE);
    draw_ellipse(x, y, 8.0, 6.0, 0.0, shade);
    draw_ellipse(x - 1.0, y - 1.0, 7.0, 5.0, 0.0, pale);
    for (cx, cy, r) in [(-4.0, -6.0, 3.0), (1.0, -8.0, 4.0), (5.0, -5.0, 2.5)] {
        draw_rectangle(x + cx - 0.5, y + cy, 1.0, 3.0, pale);
        draw_ellipse(x + cx, y + cy, r + 0.8, r * 0.6 + 0.8, 0.0, OUTLINE);
        draw_ellipse(x + cx, y + cy, r, r * 0.6, 0.0, cap);
        draw_rectangle(x + cx - r * 0.4, y + cy - r * 0.3, 1.0, 1.0, cap_dark);
    }
    // 감은 눈 + 홍조
    for ex in [-3.0, 2.0] {
        draw_rectangle(x + ex, y - 1.0, 2.0, 1.0, Color::new(0.35, 0.28, 0.45, 1.0));
    }
    draw_rectangle(
        x - 5.0,
        y + 1.0,
        2.0,
        1.0,
        Color::new(0.93, 0.62, 0.70, 1.0),
    );
    draw_rectangle(
        x + 4.0,
        y + 1.0,
        2.0,
        1.0,
        Color::new(0.93, 0.62, 0.70, 1.0),
    );
}

/// 먹는 중: 입 앞에 든 산딸기(베어 물수록 작아진다)·지렁이 + 머리 위 작은 진행 막대.
/// 회복은 다 먹어야 된다는 걸 보여 준다(0038). 맞으면 상태가 바뀌어 사라진다.
pub(super) fn draw_eating(pos: Vec2, face_left: bool, item: crate::items::Consumable, k: f32) {
    let side = if face_left { -1.0 } else { 1.0 };
    let bob = if ((k * 8.0) as i32) % 2 == 0 {
        0.0
    } else {
        1.0
    };
    let m = vec2(pos.x + side * 6.0, pos.y - 1.0 + bob);
    match item {
        crate::items::Consumable::Berry => {
            // 세 입: 3 → 2 → 1칸 너비.
            let wpx = 3.0 - (k * 3.0).floor().min(2.0);
            // 입 쪽부터 베어 문다.
            let x = if face_left {
                m.x - 2.0
            } else {
                m.x - 1.0 + (3.0 - wpx)
            };
            draw_rectangle(x - 1.0, m.y - 2.0, wpx + 2.0, 5.0, OUTLINE);
            draw_rectangle(x, m.y - 1.0, wpx, 3.0, world::BERRY);
        }
        crate::items::Consumable::Worm => {
            draw_worm(m + vec2(side * 1.0, 0.0), k * 20.0, 0.6);
        }
    }
    let (bw, y) = (10.0, pos.y - 14.0);
    draw_rectangle(pos.x - bw / 2.0 - 1.0, y - 1.0, bw + 2.0, 3.0, OUTLINE);
    draw_rectangle(pos.x - bw / 2.0, y, (bw * k).round(), 1.0, world::BERRY);
}

/// 지렁이로 일어나는 중(0243): 누운 몸 위로 쥬시 지렁이가 떨어져 꿈틀대며 입으로 쏙 들어가고(앞 60%),
/// 그 뒤 분홍 빛이 몸으로 모여 든다(닫히는 고리 + 반짝). 다 모이면 월드가 `worm_rise`로 터뜨린다.
fn draw_reviving(pos: Vec2, face_left: bool, k: f32) {
    let side = if face_left { -1.0 } else { 1.0 };
    let mouth = pos + vec2(side * 7.0, 1.0);
    let berry = world::BERRY;
    if k < 0.6 {
        // 위에서 통 떨어져(0~0.2) 입가에서 꿈틀(0.2~0.45) → 줄어들며 쏙(0.45~0.6).
        let fall = (k / 0.2).min(1.0);
        let at = mouth - vec2(0.0, 14.0 * (1.0 - fall * fall) + 3.0);
        let shrink = if k > 0.45 {
            1.0 - (k - 0.45) / 0.15
        } else {
            1.0
        };
        if shrink > 0.05 {
            let at = at + vec2(-side * 3.0 * (1.0 - shrink), 0.0);
            draw_worm(vec2(at.x.round(), at.y.round()), k * 40.0, shrink.max(0.4));
        }
    }
    // 빛이 모인다: 큰 고리가 몸으로 닫히고, 마지막엔 하얀 테두리가 깜박.
    let g = ((k - 0.35) / 0.65).clamp(0.0, 1.0);
    if g > 0.0 {
        let r = 20.0 * (1.0 - g) + 4.0;
        let a = 0.25 + 0.55 * g;
        draw_circle_lines(
            pos.x,
            pos.y - 2.0,
            r,
            1.0,
            Color::new(berry.r, berry.g, berry.b, a),
        );
        for i in 0..4 {
            let ang = i as f32 * std::f32::consts::FRAC_PI_2 + g * 2.0;
            let q = pos + vec2(ang.cos(), ang.sin() * 0.6) * r;
            draw_rectangle(
                q.x.round(),
                (q.y - 2.0).round(),
                1.0,
                1.0,
                Color::new(1.0, 1.0, 1.0, a),
            );
        }
    }
}

/// 쥬시 지렁이: 꿈틀대는 분홍 마디 + 반들거리는 하이라이트. `k`는 크기 배율(1 = 월드, HUD는 더 크게).
pub fn draw_worm(p: Vec2, ph: f32, k: f32) {
    draw_worm_a(p, ph, k, 1.0)
}

/// 불투명도 `a`까지(HUD 퀵 슬롯이 옅어질 때, 0327). 받은 그림이 없을 때의 코드 그림은 늘 불투명.
pub fn draw_worm_a(p: Vec2, ph: f32, k: f32, a: f32) {
    // 받은 그림(`loot.png`, 사장 2026-11-30): 한 칸 그림이라 꿈틀거림은 좌우를 번갈아 뒤집고 한 점 들썩여서.
    let wig = ph.sin();
    if crate::art::draw_loot_art(
        crate::art::LOOT_WORM,
        vec2(p.x, p.y + (wig * 0.5 * k).round()),
        k,
        Color::new(1.0, 1.0, 1.0, a),
        wig > 0.0,
    ) {
        return;
    }
    let body = Color::new(0.95, 0.55, 0.62, 1.0);
    let dark = Color::new(0.70, 0.32, 0.42, 1.0);
    for i in 0..5 {
        let x = p.x + (i as f32 - 2.0) * 1.6 * k;
        let y = p.y + ((ph + i as f32 * 1.2).sin() * 1.0 * k).round();
        draw_rectangle(x - 1.0 * k, y - 1.0 * k, 2.4 * k, 3.0 * k, OUTLINE);
    }
    for i in 0..5 {
        let x = p.x + (i as f32 - 2.0) * 1.6 * k;
        let y = p.y + ((ph + i as f32 * 1.2).sin() * 1.0 * k).round();
        draw_rectangle(
            x - 0.5 * k,
            y - 0.5 * k,
            1.6 * k,
            2.0 * k,
            if i == 4 { dark } else { body },
        );
    }
    // 반들반들(쥬시)
    let y = p.y + (ph.sin() * 1.0 * k).round();
    draw_rectangle(
        p.x - 3.0 * k,
        y - 0.5 * k,
        0.8 * k,
        0.8 * k,
        Color::new(1.0, 0.95, 0.95, 1.0),
    );
}

pub(super) const OUTLINE: Color = Color::new(0.17, 0.11, 0.16, 1.0);

/// Naïl 스프라이트. 상태 → 칸, 좌우 반전, 피격 플래시는 흰 실루엣 줄.
/// 모모·도토를 플레이어로(0056·0195): 돌아온 모습 줄(critters `MOMO_BLOOM_ROW`·`DOTO_BACK_ROW`).
/// 칸 0·1 서기, 2·3 걷기, 4 웅크림, 5 차기·뛰기·던지기, 6 맞음. 모모는 새 그림 시트(0206 C3)라 쓰러짐(7)과
/// 공중 칸(3 뜀)이 따로 있다 — 깡충·뒤로 뛰기·멀리뛰기(0209)는 뜀, 이어 뛰기(공격)는 차기. 달리기는 걷기 칸을 빠르게.
/// 뛸 때는 그림만 높이만큼 위로(그림자는 바닥에 남아 착지 자리를 보인다).
/// 콩이가 말기 시작해 반쯤 만 칸을 보이는 동안(초). 공 칸으로 바로 넘어가면 몸이 툭 사라져 보였다(0372).
const KONGI_HALF_TIME: f32 = 0.08;

/// 콩이 박치기 칸(0372): 맞는 구간(`active`) 전 들기, 구간 안 뻗기, 지난 뒤 박치기 뒤.
fn kongi_butt(at: f32, (a0, a1): (f32, f32), speed: f32) -> u32 {
    if at < a0 {
        F::KONGI_BUTT_UP
    } else if at - crate::tuning::TICK_DT * speed < a1 {
        F::KONGI_BUTT
    } else {
        F::KONGI_BUTT_AFTER
    }
}

pub(super) fn draw_kin_player(art: &Art, p: &Player, row: u32, alpha: f32, time: f32) {
    let big = art.critter_is_big(row);
    let pos = lerp(p.prev_pos, p.pos, alpha) - vec2(0.0, p.height().round());
    let moving = (p.pos - p.prev_pos).length() > 0.05;
    let frame = match p.state {
        player::State::Dead | player::State::Revive { .. } => {
            if big {
                F::DOWN
            } else {
                F::HURT
            }
        }
        player::State::Hop { time: ht, .. } | player::State::Leap { time: ht, .. } => {
            if ht < 0.05 {
                F::CROUCH
            } else if big {
                F::AIR
            } else {
                F::STRIKE
            }
        }
        // 콩이(0372): 말기 첫머리는 반쯤 만 칸, 그다음 공 칸 — 웅크리면 가만히(걸으면 천천히), 굴러 박기는 빠르게 두 칸을 번갈아.
        player::State::Curl { time: ct } if ct < KONGI_HALF_TIME => F::KONGI_HALF,
        player::State::Curl { .. } if moving => F::BALL + ((time * 6.0) as u32) % 2,
        player::State::Curl { .. } => F::BALL,
        player::State::Roll { time: rt, .. } if rt < KONGI_HALF_TIME => F::KONGI_HALF,
        player::State::Roll { .. } => F::BALL + ((time * 16.0) as u32) % 2,
        // 말린 채 굴러 가기(웅크리기를 쥔 채 방향): 걷기보다 빠르게 두 칸을 번갈아, 서면 공 그대로.
        player::State::Run { .. } if p.kit == crate::equipment::Character::Kongi => {
            if moving {
                F::BALL + ((time * 12.0) as u32) % 2
            } else {
                F::BALL
            }
        }
        // 박치기(0372): 맞는 구간 전에는 들기, 맞는 구간은 뻗기, 그 뒤는 박치기 뒤. 모으기는 낮게 버팀.
        player::State::Attack { idx, time: at, .. }
            if p.kit == crate::equipment::Character::Kongi =>
        {
            kongi_butt(at, p.moveset.hits[idx].active, p.stats.attack_speed)
        }
        player::State::Heavy { time: at, .. } if p.kit == crate::equipment::Character::Kongi => {
            kongi_butt(at, p.moveset.heavy().active, p.stats.attack_speed)
        }
        player::State::Charging { .. } if p.kit == crate::equipment::Character::Kongi => {
            F::KONGI_BRACE
        }
        player::State::Recover { .. } if p.kit == crate::equipment::Character::Kongi => F::HURT,
        player::State::Chain { time: ht, .. } => {
            if ht < 0.05 {
                F::CROUCH
            } else {
                F::STRIKE
            }
        }
        // 멀리뛰기(0209): 도토가 공중에서 던졌으면 던지기 칸.
        player::State::Jump { thrown: true, .. } => F::STRIKE,
        // 턱에서 뛰어내리기(2장 T2): 찍기면 치는 칸, 아니면 공중 칸.
        player::State::Drop { time: dt, .. } if dt < t::LEDGE_CROUCH => F::CROUCH,
        player::State::Drop { slam: true, .. } => F::STRIKE,
        player::State::Drop { .. } if big => F::AIR,
        player::State::Drop { .. } => F::STRIKE,
        player::State::Jump { .. } => {
            if big {
                F::AIR
            } else {
                F::STRIKE
            }
        }
        // 달리기: 달리기 네 칸(8~11, 도토 바운드 0226)이 있으면 그것을, 없으면 걷기 두 칸을 빠르게.
        player::State::Run { .. } if moving && art.has_run(row) => art.run(row, time * 7.0),
        player::State::Run { .. } if moving => art.walk(row, time * 16.0),
        player::State::Attack { idx, time: at, .. } => {
            if p.kit == crate::equipment::Character::Momo {
                let (a0, a1) = p.moveset.hits[idx].active;
                if at >= a0 && at - crate::tuning::TICK_DT * p.stats.attack_speed < a1 {
                    F::STRIKE
                } else {
                    F::CROUCH
                }
            } else {
                F::STRIKE
            }
        }
        player::State::Heavy { time: at, .. } => {
            if p.kit == crate::equipment::Character::Momo {
                let (a0, a1) = p.moveset.heavy().active;
                if at >= a0 && at - crate::tuning::TICK_DT * p.stats.attack_speed < a1 {
                    F::STRIKE
                } else {
                    F::CROUCH
                }
            } else {
                F::STRIKE
            }
        }
        player::State::Charging { .. } if p.kit == crate::equipment::Character::Momo => F::CROUCH,
        player::State::Charging { .. } => F::STRIKE,
        player::State::Recover { .. } => F::CROUCH,
        player::State::Free if p.land_squash > 0.0 => F::CROUCH,
        _ if p.knocked && p.invuln > crate::lab::tun(crate::lab::K::PLAYER_HURT_INVULN) - 0.25 => {
            F::HURT
        }
        // 걷기: 도토는 낮은 바운드 네 칸(2026-10-29)이라 달리기(14칸/초)보다 느리게, 모모 깡충은 그대로.
        _ if moving && p.kit == crate::equipment::Character::Doto => art.walk(row, time * 4.5),
        _ if moving => art.walk(row, time * 10.0),
        _ => ((time * 2.0) as u32) % 2,
    };
    let flash = p.flash > 0.0;
    let row = row + if flash { art::CRITTER_ROWS } else { 0 };
    let blink = p.invuln > 0.0 && ((time * 24.0) as i32) % 2 == 0 && !flash;
    let tint = if blink {
        Color::new(1.0, 1.0, 1.0, 0.35)
    } else {
        WHITE
    };
    // 모으는 동안 한 줄 웅크린다(0168, Naïl과 같게 — 0169 R8).
    let crouch = if matches!(p.state, player::State::Charging { .. }) {
        1.0
    } else {
        0.0
    };
    // 발바닥 자리: critters 16칸 시절의 그리기(칸 왼쪽 위 = pos − (8, 9), 발바닥 줄 14)와 같은 점.
    // 달리며 모으기(0215): 뛸 수 있게 되면 몸이 좌우로 1px 떤다(땅파기 모으기·강공격 다 모임과 같은 말).
    // 콩이의 굴러 와 펴기도 같은 신호(0491).
    let tremble = if p.run_ready() {
        ((time * 60.0) as i32 % 2) as f32
    } else {
        0.0
    };
    let feet = vec2(
        pos.x + tremble,
        (pos.y - 9.0).round() + art::CRITTER_FOOT + crouch,
    );
    if let Some(c) = art.critter(frame, row) {
        c.draw(feet, Vec2::ONE, p.face_left, tint);
    }
    // 다 모였다(0202): 흰 실루엣 줄을 반투명으로 겹친다.
    let glow = charge_glow(p);
    if glow > 0.0 && !flash {
        if let Some(c) = art.critter(frame, row + art::CRITTER_ROWS) {
            c.draw(
                feet,
                Vec2::ONE,
                p.face_left,
                Color::new(1.0, 1.0, 1.0, glow),
            );
        }
    }
}

pub(super) fn draw_nail(art: &Art, p: &Player, alpha: f32, time: f32) {
    match p.kit {
        crate::equipment::Character::Momo => {
            return draw_kin_player(art, p, art::MOMO_BLOOM_ROW, alpha, time)
        }
        crate::equipment::Character::Doto => {
            return draw_kin_player(art, p, art::DOTO_BACK_ROW, alpha, time)
        }
        crate::equipment::Character::Kongi => {
            return draw_kin_player(art, p, art::KONGI_BACK_ROW, alpha, time)
        }
        crate::equipment::Character::Mole => {}
    }
    let pos = lerp(p.prev_pos, p.pos, alpha);
    let moving = (p.pos - p.prev_pos).length() > 0.05;
    // 파고들기(0160): 첫 BURROW_DIVE_TIME 동안 서 있는 그림이 땅속으로 가라앉고 흙더미가 솟는다.
    if let player::State::Burrow { time: bt } = p.state {
        if bt < t::BURROW_DIVE_TIME {
            let k = (bt / t::BURROW_DIVE_TIME).clamp(0.0, 1.0);
            let o = art::nail_origin(pos);
            let sink = (art::NAIL_CELL * k).round();
            // 가라앉는 몸은 파고드는 두 칸(0308): 앞으로 숙였다가 머리부터 내려간다.
            let dive = art::nail_cell(
                if k < 0.4 {
                    art::NAIL_DIVE
                } else {
                    art::NAIL_DIVE + 1
                },
                0,
            );
            if sink < art::NAIL_CELL {
                draw_texture_ex(
                    &art.nail,
                    o.x,
                    o.y + sink,
                    WHITE,
                    DrawTextureParams {
                        source: Some(Rect::new(
                            dive.x,
                            dive.y,
                            art::NAIL_CELL,
                            art::NAIL_CELL - sink,
                        )),
                        dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL - sink)),
                        flip_x: p.face_left,
                        ..Default::default()
                    },
                );
            }
            // 흙더미는 아래서부터 올라온다. 흙더미는 칸의 아래 16줄에만 있다(0206).
            let rise = (16.0 * (1.0 - k)).round();
            let top = art::NAIL_CELL - 16.0;
            draw_texture_ex(
                &art.nail,
                o.x,
                o.y + top + rise,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(
                        0.0,
                        art::NAIL_CELL * 2.0 + top,
                        art::NAIL_CELL,
                        16.0 - rise,
                    )),
                    dest_size: Some(vec2(art::NAIL_CELL, 16.0 - rise)),
                    flip_x: p.face_left,
                    ..Default::default()
                },
            );
            return;
        }
    }
    // 솟구치기(0160): 폴짝 튀어 올랐다 내려앉는다.
    let pop = match p.state {
        player::State::Emerge { time: et, .. } => {
            let k = (et / t::EMERGE_TIME).clamp(0.0, 1.0);
            (t::EMERGE_POP_HEIGHT * (k * std::f32::consts::PI).sin()).round()
        }
        // 턱에서 뛰어내리기(2장 T2): 몸만 뜨고 그림자는 땅에(0350 뒤 — 전엔 Naïl만 걷는 칸으로 미끄러졌다).
        player::State::Drop { .. } => p.height().round(),
        _ => 0.0,
    };
    let (col, row) = match p.state {
        player::State::Dead | player::State::Revive { .. } => (4, 1),
        // 힘을 모으면(0158) 흙더미가 더 빨리 들썩인다.
        player::State::Burrow { time: bt } => {
            (((bt * (12.0 + 16.0 * p.burrow_charge())) as u32) % 2, 2)
        }
        player::State::Emerge { .. } => (art::NAIL_BURST, 0),
        // 뛰어내리기: 웅크렸다(숙임) → 두 발을 들고 뛴다 → 찍기면 떨어지며 치는 칸.
        player::State::Drop { time: dt, slam, .. } => {
            if dt < t::LEDGE_CROUCH {
                (art::NAIL_DIVE, 0)
            } else if slam && dt > t::LEDGE_CROUCH + t::LEDGE_DROP_TIME * t::LEDGE_PEAK {
                (2, 1)
            } else {
                (art::NAIL_BURST, 0)
            }
        }
        // 내려앉은 직후 한 번 숙인다(몸이 눌린다).
        player::State::Free if p.land_squash > 0.0 => (art::NAIL_DIVE, 0),
        player::State::Drill { .. } => (2, 1),
        player::State::Recover { .. } => (3, 1),
        // 한 타 = 들기 → 치기 → (마지막 타) 거두기. 1·2타는 가까운 발·먼 발을 번갈아, 마지막 타는 두 발(0082).
        player::State::Attack { idx, time: at, .. } => {
            let (a0, a1) = p.moveset.hits[idx].active;
            let pose = if idx == p.moveset.last() {
                2
            } else {
                (idx % 2) as u32
            };
            let col = if at < a0 {
                5 + pose
            } else if pose == 2 && at > a1 + 0.04 {
                8
            } else {
                pose
            };
            (col, 1)
        }
        // 강공격(0161): 모으는 동안 마지막 타의 "들기" 자세(다 모이면 떨린다), 스윙은 마지막 타 그림.
        player::State::Charging { .. } => (7, 1),
        player::State::Heavy { time: at, .. } => {
            let (a0, a1) = p.moveset.heavy().active;
            let col = if at < a0 {
                7
            } else if at > a1 + 0.04 {
                8
            } else {
                2
            };
            (col, 1)
        }
        _ if p.knocked && p.invuln > crate::lab::tun(crate::lab::K::PLAYER_HURT_INVULN) - 0.25 => {
            (3, 1)
        }
        _ if moving => (2 + ((time * 10.0) as u32) % 4, 0),
        _ => (((time * 2.0) as u32) % 2, 0),
    };
    let flash = p.flash > 0.0 && !matches!(p.state, player::State::Burrow { .. });
    let row = if flash { row + 3 } else { row };
    let blink = p.invuln > 0.0 && ((time * 24.0) as i32) % 2 == 0 && !flash;
    let tint = if blink {
        Color::new(1.0, 1.0, 1.0, 0.35)
    } else {
        WHITE
    };
    if pop > 0.0 {
        draw_ellipse(pos.x, pos.y + 6.0, 7.0 - pop * 0.25, 2.5, 0.0, SHADOW_SOFT);
    }
    // 다 모이면 떨린다(0161).
    let jitter = match p.state {
        player::State::Charging { time: ct, .. } if ct >= p.charge_time() => {
            ((time * 60.0) as i32 % 2) as f32
        }
        _ => 0.0,
    };
    // 모으는 동안·턱에서 내려앉은 직후 한 줄 웅크린다(0168).
    let crouch = if matches!(p.state, player::State::Charging { .. }) || p.land_squash > 0.0 {
        1.0
    } else {
        0.0
    };
    let o = art::nail_origin(pos);
    draw_texture_ex(
        &art.nail,
        o.x + jitter,
        o.y - pop + crouch,
        tint,
        DrawTextureParams {
            source: Some(art::nail_cell(col, row)),
            dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
            flip_x: p.face_left,
            ..Default::default()
        },
    );
    // 다 모였다(0202): 흰 실루엣 줄(칸 줄 + 3)을 반투명으로 겹친다 — 쥐고 있는 내내 "준비됨"이 몸에 보이게.
    let glow = charge_glow(p);
    if glow > 0.0 && !flash {
        draw_texture_ex(
            &art.nail,
            o.x + jitter,
            o.y - pop + crouch,
            Color::new(1.0, 1.0, 1.0, glow),
            DrawTextureParams {
                source: Some(art::nail_cell(col, row + 3)),
                dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
                flip_x: p.face_left,
                ..Default::default()
            },
        );
    }
}

/// 이웃으로 선 Naïl(다른 캐릭터로 마을을 걸을 때, 0249): 서기 두 칸을 숨 쉬듯.
pub(super) fn draw_nail_at(art: &Art, pos: Vec2, face_left: bool, time: f32) {
    let o = art::nail_origin(pos);
    draw_texture_ex(
        &art.nail,
        o.x,
        o.y,
        WHITE,
        DrawTextureParams {
            source: Some(art::nail_cell(((time * 2.0) as u32) % 2, 0)),
            dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
            flip_x: face_left,
            ..Default::default()
        },
    );
}

/// 물속 물방개(M5-3) 둘레의 물결: 고리 둘이 천천히 퍼진다. 물속에서 웅크리면(솟기 전) 빨리, 거품이 오른다.
fn draw_diver_ripples(e: &Enemy, pos: Vec2, time: f32) {
    let crouch = matches!(e.state, enemy::State::Crouch { .. });
    diver_ripples(pos, time + e.pos.x * 0.011, crouch);
}

/// 물방개 물결 그림만(안내 그림도 같이 쓴다). `time`에 몸마다 어긋남을 더해 받는다.
pub(super) fn diver_ripples(pos: Vec2, time: f32, crouch: bool) {
    let rate = if crouch { 2.6 } else { 0.7 };
    let c = crate::world::SPLASH;
    for k in 0..2 {
        let ph = (time * rate + k as f32 * 0.5).fract();
        let w = 5.0 + ph * 7.0;
        draw_ellipse_lines(
            pos.x.round(),
            (pos.y + 2.0).round(),
            w,
            w * 0.45,
            0.0,
            1.0,
            Color::new(c.r, c.g, c.b, 0.55 * (1.0 - ph)),
        );
    }
    if crouch {
        for k in 0..3 {
            let ph = (time * 3.0 + k as f32 * 0.33).fract();
            let x = pos.x + (k as f32 - 1.0) * 3.0 + (ph * 7.0 + k as f32).sin();
            let y = pos.y - 2.0 - ph * 7.0;
            draw_rectangle(
                x.round(),
                y.round(),
                1.0,
                1.0,
                Color::new(c.r, c.g, c.b, 1.0 - ph),
            );
        }
    }
}

/// 적: 그림(critters.png)이 있으면 종류의 줄에서 상태에 맞는 칸, 없으면 색 원.
/// 예고(떨림·웅크림·조준)는 칸 4 + 떨림/밝아짐, 공격은 칸 5, 맞음·경직은 칸 6. 번쩍일 때는 흰 실루엣 줄.
/// `veiled`: 호박벌의 꽃가루 구름 안(M4-3) — 흐리게(안에서는 서로 안 보인다).
pub(super) fn draw_enemy(
    art: Option<&Art>,
    e: &Enemy,
    alpha: f32,
    time: f32,
    stop: f32,
    veiled: bool,
) {
    let sp = e.sp();
    let mut pos = lerp(e.prev_pos, e.pos, alpha);
    let r = e.radius();
    // 맞은 쪽 진동·찌그러짐(0168, 사쿠라이): 히트스톱 동안 맞은 축으로 ±1px(센 타격은 2px) 번갈아,
    // 첫 순간은 맞은 축으로 눌린다. 렌더만, 상태 없음.
    let mut body = vec2(16.0, 16.0);
    if e.flash > 0.0 && stop > 0.0 && !shadow_pass() {
        let axis = e.vel.normalize_or(vec2(1.0, 0.0));
        let amp = if e.vel.length() > 300.0 { 2.0 } else { 1.0 };
        let sign = if ((macroquad::time::get_time() * 30.0) as i64) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        pos += axis * amp * sign;
        if e.flash > t::HIT_FLASH - 0.035 {
            body = if axis.x.abs() >= axis.y.abs() {
                vec2(14.0, 18.0)
            } else {
                vec2(18.0, 14.0)
            };
        }
    }
    // 물방개(M5-3): 물속(잠김·물속 웅크림·자는 동안)이면 등과 눈만(칸 `SPECIAL`) + 물결 — 그림자는 없다.
    let diver = sp.behavior == crate::species::Behavior::Diver;
    let in_water = diver
        && (e.asleep
            || matches!(
                e.state,
                enemy::State::Under { .. } | enemy::State::Crouch { .. }
            ));
    if in_water && shadow_pass() {
        return;
    }
    if in_water {
        draw_diver_ripples(e, pos, time);
    }
    if let (enemy::State::Under { time: ut }, false) = (e.state, diver) {
        draw_dig_mound(pos, ut, e.windup(), time);
        return;
    }
    // 방에 나타나는 중(0257): 솟을 땅이 부풀고 떨리거나, 떨어질 자리에 그림자가 커진다.
    match e.arriving() {
        Some((enemy::Entry::Burrow, k)) => {
            draw_dig_mound(pos, t::MOMO_DIG_TRACK + k, 1.0, time);
            return;
        }
        Some((enemy::Entry::Drop, k)) => {
            if !shadow_pass() {
                let w = (r + 1.0) * (0.3 + 0.7 * k);
                draw_ellipse(
                    pos.x.round(),
                    (pos.y + r).round(),
                    w,
                    w * 0.3,
                    0.0,
                    Color::new(0.0, 0.0, 0.0, 0.2 + 0.25 * k),
                );
            }
            if !e.flying() {
                pos.y -= e.height().round();
            }
        }
        _ => {}
    }
    // 조청 할배(0437 · 시트 0485): 꽁무니를 돌려 쏘는 칸·앉은 뒤의 칸 고르기가 제 것이라 따로 그린다(`render/warden.rs`).
    if e.kind == crate::enemy::Kind::Warden {
        super::warden::draw_warden(art, e, pos, time);
        return;
    }
    // 어치 토리(0423 · 시트 0485): 날 때의 높이·그림자·칸 고르기가 제 것이라 따로 그린다(`render/jay.rs`).
    if e.kind == crate::enemy::Kind::Jay {
        super::jay::draw_jay(art, e, pos, time);
        return;
    }
    // 황새: 두두 시트(0338)가 있으면 아래 칸 고르기로, 그림 파일이 없을 때만 코드 그림(`draw_stork`).
    if e.kind == crate::enemy::Kind::Stork && !art.is_some_and(|a| a.critter_is_big(sp.sheet_row)) {
        draw_stork(e, pos, time);
        return;
    }
    let base = sp.color;
    let mut tint = WHITE;
    // 그림자 패스(0106)에서는 몸만: 거품·별·잔상·고리·Z·체력 점은 빛·표시라 그림자를 드리우지 않는다.
    let marks = !shadow_pass();
    if e.poison > 0.0 && e.flash <= 0.0 {
        // 독: 초록빛이 돌고 거품이 오른다.
        tint = Color::new(0.7, 1.0, 0.6, 1.0);
        for k in (0..2).filter(|_| marks) {
            let ph = (time * 1.6 + k as f32 * 0.5 + e.pos.x * 0.01).fract();
            let bx = pos.x + (k as f32 * 2.0 - 1.0) * (r * 0.5) + (ph * 9.0).sin();
            let by = pos.y - r - 4.0 - ph * 8.0;
            draw_circle(
                bx.round(),
                by.round(),
                1.0,
                Color::new(0.55, 0.9, 0.35, 1.0 - ph),
            );
        }
    }
    if e.burr > 0.0 && e.flash <= 0.0 {
        // 도꼬마리(0358): 붙어 느려진 적은 칙칙한 풀빛이 돌고, 머리 양옆에 가시 씨 둘이 매달려 천천히 흔들린다.
        if e.poison <= 0.0 {
            tint = Color::new(0.86, 0.88, 0.66, 1.0);
        }
        for k in (0..2).filter(|_| marks) {
            let side = k as f32 * 2.0 - 1.0;
            let sway = ((time * 1.2 + k as f32 * 1.7).sin() * 1.0).round();
            let q = vec2(pos.x + side * (r * 0.8 + 2.0), pos.y - r * 1.4 + sway).round();
            draw_burr(q);
        }
    }
    let moving = (e.pos - e.prev_pos).length() > 0.05;
    let walk = (time * 8.0 + e.pos.x * 0.05) as u32 % 2;
    // 걸음 = 걸어온 길 ÷ 보폭(몸 반지름에 비례, 0241). 시계로 넘기면 느린 보스(콩이 30px/s)도 초당 16칸이라 몸만 떨렸다.
    let steps = e.walked / (e.radius() * t::WALK_STEP_PER_RADIUS);
    let mut frame = if moving {
        // 걷기 네 칸이 있는 시트(0229)는 그것을 — 대장은 chief.png, 그 밖은 critters 줄.
        match art {
            Some(a) if e.kind == crate::enemy::Kind::Chief => a.chief_walk(steps),
            Some(a) => a.walk(sp.sheet_row, steps),
            None => F::WALK + walk,
        }
    } else {
        walk.min(1) * ((time * 2.0) as u32 % 2)
    };
    match e.state {
        enemy::State::Windup { time: wt } | enemy::State::Aim { time: wt } => {
            frame = F::CROUCH;
            // 예고: 떨림 + 점점 붉어짐 + 뒤로 젖히기(0326 — 몸을 뒤로 2px까지 당겼다가 튀어 나간다).
            pos.x += if ((time * 60.0) as i32) % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let k = (wt / e.windup()).min(1.0);
            pos -= (e.facing.normalize_or(Vec2::ZERO) * (2.0 * k)).round();
            tint = Color::new(1.0, 1.0 - 0.45 * k, 1.0 - 0.45 * k, 1.0);
            // 다람쥐 새 그림(0221)은 예고 칸이 도토리를 쳐들고 있어 코드 도토리를 그리지 않는다.
            let holds = sp.behavior == crate::species::Behavior::Shooter
                && art.is_some_and(|a| a.critter_is_big(sp.sheet_row));
            if matches!(e.state, enemy::State::Aim { .. })
                && !holds
                && !matches!(
                    sp.behavior,
                    crate::species::Behavior::Tongue | crate::species::Behavior::Spore
                )
            {
                // 도토리를 쳐든다.
                let hand = pos + e.facing * (r + 1.0) - vec2(0.0, 4.0);
                draw_acorn(hand, 0.0);
            }
        }
        enemy::State::Crouch { time: ct, .. } => {
            frame = F::CROUCH;
            let k = (ct / e.windup()).min(1.0);
            tint = Color::new(1.0, 1.0 - 0.4 * k, 1.0 - 0.4 * k, 1.0);
        }
        enemy::State::Leap { .. } => {
            frame = F::STRIKE;
            pos.y -= e.height();
        }
        enemy::State::Pop { time: pt } => {
            // 튀어나옴: 살짝 솟았다가 내려온다.
            frame = F::STRIKE;
            let k = (pt / t::MOMO_POP_TIME).clamp(0.0, 1.0);
            pos.y -= (4.0 * 6.0 * k * (1.0 - k)).round();
        }
        enemy::State::Rest { .. } if sp.behavior != crate::species::Behavior::Dummy => {
            tint = Color::new(0.75, 0.75, 0.75, 1.0);
        }
        enemy::State::Stunned { time: st } => {
            frame = F::HURT;
            // 머리 위를 도는 별 셋(사장 2026-12-10 "기절 표시 조금 큰 느낌.. 별이 움직이지 않으니 심심" —
            // 0346의 팩 그림(24칸, 제자리에서 반짝)을 걷고 몸 너비만 한 고리를 도는 작은 별로).
            if marks {
                draw_dizzy_stars(pos - vec2(0.0, r * 2.0 + 4.0), r, 100.0 - st);
            }
        }
        enemy::State::Charge { dir, .. } => {
            frame = F::STRIKE;
            // 잔상
            for i in (1..4).filter(|_| marks) {
                let back = pos - dir * (i as f32 * 4.0);
                let a = 0.4 - i as f32 * 0.1;
                draw_circle(
                    back.x,
                    back.y,
                    r - i as f32,
                    Color::new(base.r, base.g, base.b, a),
                );
            }
        }
        _ => {}
    }
    if let enemy::State::Howl { time: ht } = e.state {
        if e.kind == crate::enemy::Kind::Doto {
            // 도토: 땅을 판다(웅크린 칸이 떨고, 앞에 흙이 튄다). 울음 고리는 없다.
            frame = F::CROUCH;
            pos.x += if ((time * 30.0) as i32) % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let ph = (ht * 4.0).fract();
            let front = pos + e.facing * (r + 2.0);
            draw_rectangle(
                (front.x + (ph * 7.0).sin() * 3.0).round(),
                (front.y - 2.0 - ph * 6.0).round(),
                1.0,
                1.0,
                world::DIRT,
            );
        } else {
            frame = F::HOWL;
        }
    }
    // 털기(2장 S4): 파헤치는 동안 그 잡몹만의 칸이 있으면 그것(개미 = 앞발로 긁기, 0337).
    if e.raid.is_some_and(|r| r.digging().is_some())
        && art.is_some_and(|a| a.has_special(sp.sheet_row))
    {
        frame = F::SPECIAL;
    }
    // 토끼풀(0165): 발 구르기 예고는 웅크려 떨고(점점 붉게), 품기는 보랏빛으로 실을 감는다.
    match e.state {
        enemy::State::Thump { time: tt } => {
            frame = F::CROUCH;
            pos.x += if ((time * 40.0) as i32) % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let k = (tt / e.thump_windup()).min(1.0);
            tint = Color::new(1.0, 1.0 - 0.45 * k, 1.0 - 0.45 * k, 1.0);
        }
        enemy::State::Gather { .. }
            if matches!(
                e.kind,
                crate::enemy::Kind::Stork | crate::enemy::Kind::Beaver
            ) => {}
        enemy::State::Gather { time: gt } => {
            frame = F::CROUCH;
            tint = Color::new(0.88, 0.82, 1.0, 1.0);
            if marks {
                for k in 0..3 {
                    let ph = (gt * 1.4 + k as f32 / 3.0).fract();
                    draw_circle_lines(
                        pos.x.round(),
                        (pos.y - 2.0).round(),
                        r + 2.0 + ph * 10.0,
                        1.0,
                        Color::new(0.80, 0.62, 0.98, 0.6 * (1.0 - ph)),
                    );
                }
            }
        }
        _ => {}
    }
    // 무무(0275 P5): 입 벌린 칸(예고 칸)은 물줄기 — 돌진 예고는 선 칸으로 떨고, 꼬리 내려치기 예고는 꼬리를 쳐든
    // 미끄러지기 칸(공격 칸, 돌진과 같은 칸).
    if e.kind == crate::enemy::Kind::Mumu {
        match e.state {
            enemy::State::Windup { .. } => frame = F::IDLE,
            enemy::State::Thump { .. } => frame = F::STRIKE,
            _ => {}
        }
    }
    // 황새 두두(0338): 제 칸들 — 박힘·날개 쓸기·날갯바람·가지 물기·부리 딱딱(쉬는 동안), 체력이 다하면 주저앉음.
    // 날갯바람의 바람 줄·가지는 `render/wild.rs`가 그린다(울음 고리는 그리지 않는다).
    let stork = e.kind == crate::enemy::Kind::Stork;
    if stork {
        frame = match e.state {
            // 막 주저앉은 황새만 주저앉은 칸 — 다시 와 보면(기록이 풀림) 둥지를 다시 짓고 있다(0352).
            _ if e.spent && !e.asleep => F::DOWN,
            _ if e.asleep => F::STORK_TWIG,
            enemy::State::Stunned { .. } => F::STORK_STUCK,
            enemy::State::Thump { .. } => F::STORK_SWEEP,
            enemy::State::Howl { .. } => F::STORK_GUST,
            enemy::State::Gather { .. } => F::STORK_TWIG,
            enemy::State::Rest { .. } => F::STORK_CLATTER,
            _ => frame,
        };
    }
    // 다루(0373): 제 칸들 — 꼬리 들기(꼬리 예고)·통나무 밀기(굴리기 예고)·갉기(나무 쓰러뜨리기)·돌진 채비·돌진·팔짱(쉬는 동안),
    // 맞고 멈칫하면 맞음, 꼬리를 내리면 주저앉음. 기다리는 동안은 둑 위처럼 갉으며 숨 쉰다(Z 없음).
    if e.kind == crate::enemy::Kind::Beaver {
        frame = match e.state {
            _ if e.spent => F::DOWN,
            _ if e.asleep => {
                let k = time % 3.2;
                if k > 1.8 && ((k * 5.0) as u32).is_multiple_of(2) {
                    F::DARU_GNAW
                } else {
                    F::IDLE + ((time * 2.0) as u32) % 2
                }
            }
            enemy::State::Stunned { .. } => F::HURT,
            enemy::State::Thump { time: tt } if tt > e.thump_windup() * 0.85 => F::STRIKE,
            enemy::State::Thump { .. } => F::CROUCH,
            enemy::State::Aim { .. } => F::DARU_PUSH,
            enemy::State::Gather { .. } => F::DARU_GNAW,
            enemy::State::Windup { .. } => F::DARU_READY,
            enemy::State::Charge { .. } => F::DARU_CHARGE,
            enemy::State::Rest { .. } => F::DARU_ARMS,
            _ => frame,
        };
    }
    // 마리와 모리(0409): 날며 깡충(걷기 칸) · 내리꽂기 채비·내리꽂기 · 받아쳐지면 바닥에서 버둥(주저앉음 칸을 흔든다) ·
    // 날갯바람 · 잡동사니 나르기. 물러나면 숨 쉬는 칸. 잡동사니·바람 줄은 `render/wild.rs`.
    let magpie = matches!(e.kind, crate::enemy::Kind::Mari | crate::enemy::Kind::Mori);
    if magpie {
        frame = match e.state {
            _ if e.spent || e.asleep => F::IDLE + ((time * 2.0) as u32) % 2,
            enemy::State::Down { .. } => {
                pos.x += if ((time * 18.0) as i32) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                F::DOWN
            }
            enemy::State::Stunned { .. } => F::HURT,
            enemy::State::Windup { .. } => F::CROUCH,
            enemy::State::Charge { .. } => F::STRIKE,
            enemy::State::Thump { .. } => F::MAGPIE_GUST,
            enemy::State::Howl { .. } => F::MAGPIE_CARRY,
            enemy::State::Approach => F::WALK + ((time * 6.0) as u32) % 2,
            _ => F::IDLE + ((time * 2.0) as u32) % 2,
        };
    }
    if let (enemy::State::Howl { time: ht }, false) = (
        e.state,
        e.kind == crate::enemy::Kind::Doto || stork || magpie,
    ) {
        // 울음: 퍼지는 고리 둘.
        for k in (0..2).filter(|_| marks) {
            let ph = ((ht * 2.5) + k as f32 * 0.5).fract();
            draw_circle_lines(
                pos.x,
                pos.y - 4.0,
                r + 4.0 + ph * 22.0,
                1.0,
                Color::new(1.0, 0.85, 0.8, 0.6 * (1.0 - ph)),
            );
        }
    }
    // 콩이(0054): 말려 있으면 공(칸 4·5). 구를 때는 두 칸을 번갈아 띠가 돈다. 버틸 때는 등딱지에 빛이 돈다.
    if e.kind == crate::enemy::Kind::Kongi {
        match e.state {
            enemy::State::Charge { .. } => frame = F::BALL + ((time * 14.0) as u32) % 2,
            enemy::State::Windup { .. } => frame = F::CROUCH,
            enemy::State::Guard { .. } if marks => {
                frame = F::CROUCH;
                let ph = (time * 2.5).fract();
                let a = std::f32::consts::PI * (1.1 + ph * 0.8);
                let g = pos + vec2(a.cos(), a.sin() * 0.8) * (r - 1.0) - vec2(0.0, 2.0);
                draw_rectangle(g.x.round(), g.y.round(), 1.0, 1.0, world::SHELL);
                draw_circle_lines(
                    pos.x.round(),
                    (pos.y - 2.0).round(),
                    r + 3.0,
                    1.0,
                    Color::new(0.75, 0.90, 1.0, 0.35 + 0.25 * (time * 6.0).sin().abs()),
                );
            }
            enemy::State::Guard { .. } => frame = F::CROUCH,
            _ => {}
        }
    }
    // 새 졸개(0146): 고슴도치는 콩이처럼 공(칸 4·5), 혀 내밀기·포자 뿜기는 칸 5.
    match (sp.behavior, e.state) {
        (crate::species::Behavior::Roller, enemy::State::Charge { .. }) => {
            frame = F::BALL + ((time * 14.0) as u32) % 2
        }
        (crate::species::Behavior::Roller, enemy::State::Windup { .. }) => frame = F::CROUCH,
        // 가재(0275 P4): 꼬리 치며 뒤로 튀는 동안은 움츠린 칸.
        (_, enemy::State::Flip { .. }) => frame = F::HURT,
        (_, enemy::State::Lash { .. } | enemy::State::Puff { .. }) => frame = F::STRIKE,
        _ => {}
    }
    // 2장 잡몹만의 칸(M4-3): 풍뎅이 뒤집힘·호박벌 박힘(`State::Down`), 숨은 작은 거미(자는 동안).
    let special = art.is_some_and(|a| a.has_special(sp.sheet_row));
    // 하늘소(0385): 민 뒤 쉬는 동안은 돌아서 뒤를 드러낸 칸 — 약점이 보인다.
    if special
        && e.kind == crate::enemy::Kind::Longhorn
        && matches!(e.state, enemy::State::Rest { .. })
    {
        frame = F::SPECIAL;
    }
    // 정원 잡몹(0422): 민달팽이는 뛰어든 뒤 쉬는 동안 자국 웅덩이에 앉은 칸 · 사마귀는 뒷걸음 칸과 둘째 베기 칸.
    if special && e.kind == crate::enemy::Kind::Slug && matches!(e.state, enemy::State::Rest { .. })
    {
        frame = F::SLUG_PUDDLE;
    }
    if special && e.kind == crate::enemy::Kind::Mantis {
        if matches!(e.state, enemy::State::Flip { .. }) {
            frame = F::MANTIS_BACK;
        } else if e.second_slash() {
            frame = F::MANTIS_SLASH2;
        }
    }
    // 바람 너머 잡몹(0433·0434): 줄지기 거미는 받아쳐 제 줄에 감긴 동안 감긴 칸, 새끼 거미는 줄을 타고 내려오는 동안
    // 거꾸로 매달린 칸 + 위로 뻗은 실 한 가닥(내려앉을수록 옅어진다).
    if special
        && e.kind == crate::enemy::Kind::Ropekeeper
        && matches!(e.state, enemy::State::Stunned { .. })
    {
        frame = F::SPECIAL;
    }
    if special && e.kind == crate::enemy::Kind::Spiderling {
        if let Some((enemy::Entry::Drop, k)) = e.arriving() {
            frame = F::SPECIAL;
            if marks {
                draw_rectangle(
                    pos.x.round(),
                    pos.y - 10.0 - 120.0,
                    1.0,
                    120.0,
                    Color::new(0.96, 0.93, 0.82, 0.85 * (1.0 - k)),
                );
            }
        }
    }
    // 뒤집힘 칸이 없는 적(줄 당기기로 뒤집힌 것 — 0408)·송충이와 바람 너머의 거미 둘(특수 칸이 늘어진·매달린·감긴 칸이다)은
    // 맞음 칸으로 버둥댄다.
    let own_down = special
        && !matches!(
            e.kind,
            crate::enemy::Kind::Caterpillar
                | crate::enemy::Kind::Spiderling
                | crate::enemy::Kind::Ropekeeper
        );
    if !own_down && !diver && matches!(e.state, enemy::State::Down { .. }) {
        frame = F::HURT;
        pos.x += if ((time * 16.0) as i32) % 2 == 0 {
            1.0
        } else {
            0.0
        };
    }
    if own_down && matches!(e.state, enemy::State::Down { .. }) {
        frame = F::SPECIAL;
        // 버둥댄다: 좌우로 1px.
        pos.x += if ((time * 16.0) as i32) % 2 == 0 {
            1.0
        } else {
            0.0
        };
    }
    // 알아챔 "!"(0346): 열린 싸움의 적이 처음 쫓기 시작할 때 머리 위에서 톡 튀어 오른다.
    if marks && e.alert > 0.0 {
        let k = 1.0 - e.alert / t::ALERT_TIME;
        let pop = if k < 0.15 {
            (1.0 - k / 0.15) * 3.0
        } else {
            0.0
        };
        let head = pos - vec2(0.0, r * 2.0 + 7.0 + pop.round());
        if !crate::uikit::draw_alert(head) {
            draw_rectangle(head.x.round() - 1.0, head.y.round() - 4.0, 2.0, 5.0, ORANGE);
            draw_rectangle(head.x.round() - 1.0, head.y.round() + 2.0, 2.0, 2.0, ORANGE);
        }
    }
    if e.flying() {
        // 박쥐: 예고·내리꽂기·맞음이 아니면 늘 날갯짓(칸 0·1). 높이만큼 떠서 살랑인다(그림자는 바닥에 남는다).
        if !matches!(
            e.state,
            enemy::State::Windup { .. }
                | enemy::State::Charge { .. }
                | enemy::State::Stunned { .. }
        ) {
            frame = ((time * 10.0 + e.pos.x * 0.03) as u32) % 2;
        }
        pos.y -= (e.height() + (time * 5.0 + e.pos.x * 0.02).sin()).round();
    }
    if diver {
        // 물방개(M5-3): 물속이면 잠긴 칸(살랑 떠 있다, 웅크리면 떤다). 내려앉아 쉬는 동안은 버둥(맞음 칸),
        // 끌어내져 뒤집힌 동안은 뒤집힘 칸 — 둘 다 좌우로 1px.
        let flail = if ((time * 14.0) as i32) % 2 == 0 {
            1.0
        } else {
            0.0
        };
        if in_water {
            frame = if special { F::SPECIAL } else { F::IDLE };
            pos.y += ((time * 2.2 + e.pos.x * 0.07).sin() * 0.7).round();
            if matches!(e.state, enemy::State::Crouch { .. }) {
                pos.x += if ((time * 30.0) as i32) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
            }
        } else if matches!(e.state, enemy::State::Rest { .. }) {
            frame = F::HURT;
            pos.x += flail;
            tint = WHITE;
        } else if matches!(e.state, enemy::State::Down { .. }) {
            frame = F::DOWN;
            pos.x += flail;
        }
    }
    if diver && e.asleep {
        // 잠긴 물방개는 자는 Z 없이 기다린다(물 위의 등만).
    } else if special
        && e.kind == crate::enemy::Kind::Caterpillar
        && (e.hanging() || matches!(e.arriving(), Some((enemy::Entry::Drop, _))))
    {
        // 송충이(0385): 천장에서 실에 늘어져 있다가 떨어진다 — 늘어진 칸, 실은 화면 위로. 떨어지는 동안 실은 옅어진다.
        frame = F::SPECIAL;
        let (lift, fade) = match e.arriving() {
            Some((_, k)) => (e.height(), 1.0 - k),
            None => (t::CATER_HANG, 1.0),
        };
        if e.hanging() {
            pos.y -= lift.round();
            // 실 끝에서 살랑 흔들린다.
            pos.x += ((time * 1.6 + e.pos.y * 0.05).sin() * 0.8).round();
        }
        if marks && !shadow_pass() {
            let top = pos.y - 18.0;
            draw_rectangle(
                pos.x.round(),
                top - 140.0,
                1.0,
                140.0,
                Color::new(0.96, 0.93, 0.82, 0.85 * fade),
            );
        }
    } else if e.asleep && special && e.kind == crate::enemy::Kind::Spider {
        // 숨은 작은 거미: 줄 곁에 웅크린 칸 — 자는 Z는 없다(숨어 기다린다).
        frame = F::SPECIAL;
    } else if e.asleep
        && matches!(
            e.kind,
            crate::enemy::Kind::Stork
                | crate::enemy::Kind::Beaver
                | crate::enemy::Kind::Mari
                | crate::enemy::Kind::Mori
        )
    {
        // 싸움 전의 황새(0349): 자는 게 아니라 둥지에 가지를 끼우는 중 — Z 없이(칸은 아래 황새 칸에서).
    } else if e.asleep {
        frame = F::IDLE + 1;
        // 자는 중: Z가 떠오른다.
        let ph = (time * 0.8 + e.pos.x * 0.013).fract();
        let z = pos + vec2(4.0 + ph * 3.0, -r - 6.0 - ph * 6.0);
        let c = Color::new(0.9, 0.9, 1.0, 1.0 - ph);
        if marks {
            draw_line(z.x, z.y, z.x + 3.0, z.y, 1.0, c);
            draw_line(z.x + 3.0, z.y, z.x, z.y + 3.0, 1.0, c);
            draw_line(z.x, z.y + 3.0, z.x + 3.0, z.y + 3.0, 1.0, c);
        }
    }
    // 2단계 보스(0233): 발밑에 붉은 고리 두 겹이 빠르게 숨 쉬고, 몸에서 붉은 불씨가 피어오른다(깨어났다는 표시).
    if e.roused && marks && e.shade <= 0.0 {
        let ph = (time * 6.0).sin();
        let c = crate::world::ROUSE;
        for (grow, a) in [(0.0, 0.85), (3.0, 0.45)] {
            draw_ellipse_lines(
                pos.x.round(),
                (pos.y + r * 0.6).round(),
                r + 2.0 + grow + ph,
                (r + 2.0 + grow) * 0.45,
                0.0,
                1.0,
                Color::new(c.r, c.g, c.b, a),
            );
        }
        for i in 0..4 {
            let k = (time * 0.9 + i as f32 * 0.25 + e.pos.x * 0.01).fract();
            let x = pos.x + ((i as f32 * 2.3 + time * 2.0).sin() * r * 0.7);
            let y = pos.y - r * 0.3 - k * (r + 10.0);
            draw_rectangle(
                x.round(),
                y.round(),
                1.0,
                1.0,
                Color::new(1.0, 0.45 + 0.3 * (1.0 - k), 0.5, 1.0 - k),
            );
        }
    }
    // 엘리트(0147): 발밑에 보라 실 고리가 숨 쉬고, 실 매듭 셋이 돈다.
    if e.elite && marks {
        let ph = time * 3.0 + e.pos.x * 0.05;
        draw_circle_lines(
            pos.x.round(),
            (pos.y + r * 0.4).round(),
            r + 3.0 + ph.sin() * 0.8,
            1.0,
            Color::new(0.75, 0.50, 0.95, 0.55),
        );
        for i in 0..3 {
            let a = ph * 0.8 + i as f32 * std::f32::consts::TAU / 3.0;
            let q = pos + vec2(a.cos() * (r + 3.0), a.sin() * (r + 3.0) * 0.6 - 2.0);
            draw_rectangle(
                q.x.round(),
                q.y.round(),
                1.0,
                1.0,
                Color::new(0.85, 0.65, 1.0, 0.9),
            );
        }
    }
    // 실 그림자(0263): 보랏빛 반투명, 풀리기 전에 옅어진다.
    if e.shade > 0.0 {
        let fade = (e.shade / 0.8).min(1.0);
        tint = Color::new(tint.r * 0.80, tint.g * 0.70, tint.b, 0.62 * fade);
    }
    if veiled {
        tint.a *= 0.3;
    }
    let flash = e.flash > 0.0;
    let chief = e.kind == crate::enemy::Kind::Chief;
    // 몸의 번쩍(0326): 맞기 `STRIKE_CUE_LEAD`초 전, 몸 테두리 1px가 따뜻한 흰빛으로 한 번 — 맞은 번쩍(몸 전체가 하양)과는
    // 모양으로 갈린다(테두리만). 실루엣 줄을 네 쪽으로 1px 밀어 찍고 그 위에 몸을 그린다. 처음 60%는 진하게, 끝에서 옅어진다.
    let cue = e
        .strike_cue()
        .filter(|_| marks && !flash)
        .map(|k| Color::new(1.0, 0.97, 0.82, 1.0 - ((k - 0.6) / 0.4).max(0.0) * 0.7));
    let rim = |c: &art::CritterCell<'_>, feet: Vec2, col: Color| {
        for d in [
            vec2(1.0, 0.0),
            vec2(-1.0, 0.0),
            vec2(0.0, 1.0),
            vec2(0.0, -1.0),
        ] {
            c.draw(feet + d, body / 16.0, e.facing.x < 0.0, col);
        }
    };
    if let Some(c) = art
        .filter(|_| chief)
        .and_then(|a| a.chief(frame, true, flash))
    {
        // 대장: 40칸(발바닥 38, 0216). 발은 늘 `pos.y + r` — 찌그러짐(`body`/16배)은 발을 축으로.
        let feet = vec2(pos.x, pos.y + r);
        if let (Some(col), Some(sil)) = (cue, art.and_then(|a| a.chief(frame, true, true))) {
            rim(&sil, feet, col);
        }
        let tint = if flash { WHITE } else { tint };
        c.draw(feet, body / 16.0, e.facing.x < 0.0, tint);
        return;
    }
    let row = sp.sheet_row + if flash { art::CRITTER_ROWS } else { 0 };
    match art.and_then(|a| a.critter(frame, row)) {
        Some(c) => {
            // 발바닥 자리는 16칸 시절(칸 위 = pos.y + r − 15 − 찌그러짐)과 같은 점. 큰 그림 칸(모모)도 같은 배율로 찌그러진다.
            let feet = vec2(
                pos.x,
                (pos.y + r - 15.0 - (body.y - 16.0)).round() + art::CRITTER_FOOT,
            );
            if let (Some(col), Some(sil)) = (
                cue,
                art.and_then(|a| a.critter(frame, sp.sheet_row + art::CRITTER_ROWS)),
            ) {
                rim(&sil, feet, col);
            }
            c.draw(
                feet,
                body / 16.0,
                e.facing.x < 0.0,
                if flash { WHITE } else { tint },
            );
        }
        None => {
            let c = if flash {
                WHITE
            } else {
                Color::new(base.r * tint.r, base.g * tint.g, base.b * tint.b, 1.0)
            };
            draw_circle(pos.x, pos.y, r, c);
            let nose = pos + e.facing * (r + 1.0);
            draw_circle(nose.x.round(), nose.y.round(), 1.5, BLACK);
        }
    }
    // 엘리트는 처음부터 작은 막대(점이 너무 많다).
    if marks && e.elite {
        let (w, y) = (18.0, (pos.y - r - 9.0).round());
        let x = (pos.x - w / 2.0).round();
        draw_rectangle(x - 1.0, y - 1.0, w + 2.0, 4.0, OUTLINE);
        draw_rectangle(x, y, w, 2.0, DARKGRAY);
        let k = (e.hp.max(0) as f32 / e.max_hp.max(1) as f32).clamp(0.0, 1.0);
        draw_rectangle(x, y, (w * k).round(), 2.0, Color::new(0.80, 0.58, 1.0, 1.0));
    }
    // 체력 점(맞은 적만: 처음부터 숫자를 늘어놓지 않는다). 보스는 화면 아래 막대.
    if marks
        && !e.is_boss()
        && !e.elite
        && (e.hp < e.max_hp || sp.behavior == crate::species::Behavior::Dummy)
    {
        let max = e.max_hp;
        for i in 0..max {
            let c = if i < e.hp { WHITE } else { DARKGRAY };
            draw_rectangle(
                (pos.x - max as f32 * 1.5 + i as f32 * 3.0).round(),
                (pos.y - r - 9.0).round(),
                2.0,
                2.0,
                c,
            );
        }
    }
}

/// 이웃 그림 한 칸(발바닥이 `pos.y + 5`). 걸으면 칸 2·3, 서 있으면 0·1. 모모는 새 그림 시트(`Art::critter`).
pub(super) fn draw_critter_at(
    art: &Art,
    row: u32,
    pos: Vec2,
    face_left: bool,
    moving: bool,
    time: f32,
) {
    let frame = if moving {
        art.walk(row, time * 8.0)
    } else {
        ((time * 2.0) as u32) % 2
    };
    if let Some(c) = art.critter(frame, row) {
        let feet = vec2(pos.x, (pos.y - 9.0).round() + art::CRITTER_FOOT);
        c.draw(feet, Vec2::ONE, face_left, WHITE);
    }
}

/// 내 캐릭터 표시: 발밑의 따뜻한 빛 고리(색이 아니라 모양으로도 구별되게). 바닥에 그려 다른 그림을 가리지 않는다.
/// 적이 많을 때 Naïl을 놓치지 않게(사람 피드백 2026-10-25). 아주 천천히 숨 쉬듯 밝아졌다 어두워진다.
pub(super) fn draw_player_halo(p: Vec2, time: f32) {
    let pulse = 0.5 + 0.5 * (time * 2.2).sin();
    let a = 0.45 + 0.2 * pulse;
    draw_ellipse(
        p.x,
        p.y + 6.0,
        9.0,
        3.5,
        0.0,
        Color::new(1.0, 0.92, 0.65, 0.10 + 0.05 * pulse),
    );
    draw_ellipse_lines(
        p.x,
        p.y + 6.0,
        9.0,
        3.5,
        0.0,
        1.0,
        Color::new(1.0, 0.9, 0.6, a),
    );
}

/// 바라보는 쪽(0253, 사장 "어느 방향을 바라보는지 표시가 있어야 그 방향으로 패링·원거리 조준"): 발밑 고리 가장자리의
/// 삼각형. 3/4 시점이라 고리처럼 위아래를 눌러 그린다(끝이 가로 17, 세로 7). 받아치기·던지기·멀리뛰기가 모두 이 쪽이다.
pub(super) fn draw_facing_mark(p: Vec2, facing: Vec2, time: f32) {
    let d = facing.normalize_or(vec2(1.0, 0.0));
    let c = vec2(p.x, p.y + 6.0);
    let squash = |v: Vec2| vec2(v.x, v.y * 0.42);
    let tip = c + squash(d * 17.0);
    let base = c + squash(d * 10.5);
    let side = squash(vec2(-d.y, d.x) * 4.5);
    let a = 0.75 + 0.15 * (time * 2.2).sin();
    let outline = Color::new(0.12, 0.08, 0.06, 0.6 * a);
    let fill = Color::new(1.0, 0.9, 0.6, a);
    draw_triangle(
        tip + d,
        base + side * 1.4 - d * 0.5,
        base - side * 1.4 - d * 0.5,
        outline,
    );
    draw_triangle(tip, base + side, base - side, fill);
}

/// 두꺼비 혀(0146): 뻗었다가 말려 들어간다. 길이는 맞는 판정과 같은 `enemy::tongue_out`(0253).
/// 줄지기 거미(0434)는 같은 길로 꼰 크림 줄 — 끝에 작은 고리(`render/ridge.rs draw_shot_rope`).
pub(super) fn draw_tongue(w: &World, e: &crate::enemy::Enemy, pos: Vec2, dir: Vec2, time: f32) {
    let start = pos + dir * e.radius();
    let reach = w.room.ray_len(start, dir, 1.0, e.lash_reach());
    let len = reach * crate::enemy::tongue_out(time);
    // 조청 할배(0487): 줄은 몸 한가운데가 아니라 꽁무니의 실젖에서 나가 맞는 길의 끝에 닿는다 — 칸 그림의 줄 토막과 게임의
    // 줄이 따로 보이지 않게(그림의 줄은 지웠다). 맞는 판정의 길(몸 가운데에서 `dir`)은 그대로다.
    if e.kind == crate::enemy::Kind::Warden {
        let from = super::warden::spinneret(e, pos);
        let to = start + dir * len - vec2(0.0, 2.0) - from;
        if len >= 1.0 {
            super::ridge::draw_shot_rope(from, to.normalize_or(dir), to.length());
        }
        return;
    }
    if e.kind == crate::enemy::Kind::Ropekeeper {
        super::ridge::draw_shot_rope(start - vec2(0.0, 2.0), dir, len);
        return;
    }
    let (a, b) = (
        (start - vec2(0.0, 2.0)).round(),
        (start + dir * len - vec2(0.0, 2.0)).round(),
    );
    draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(0.94, 0.50, 0.60, 1.0));
    draw_circle(b.x, b.y, 2.0, Color::new(0.98, 0.62, 0.70, 1.0));
}

/// 도토리(다람쥐가 던지는 것): 갈색 열매 + 짙은 모자.
pub(super) fn draw_acorn(p: Vec2, spin: f32) {
    let p = p.round();
    let up = Vec2::from_angle(spin - std::f32::consts::FRAC_PI_2);
    draw_circle(p.x, p.y, 2.5, OUTLINE);
    draw_circle(p.x, p.y + 0.5, 2.0, Color::new(0.78, 0.52, 0.28, 1.0));
    let cap = p + up * 1.5;
    draw_rectangle(
        cap.x - 2.0,
        cap.y - 1.0,
        4.0,
        2.0,
        Color::new(0.42, 0.28, 0.18, 1.0),
    );
    let stem = p + up * 3.0;
    draw_rectangle(
        stem.x,
        stem.y - 1.0,
        1.0,
        1.0,
        Color::new(0.42, 0.28, 0.18, 1.0),
    );
}

/// 전방 반원(채움). 삼각형 부채꼴.
pub(super) fn draw_sector(origin: Vec2, dir: Vec2, r: f32, color: Color) {
    let base = dir.y.atan2(dir.x);
    let steps = 12;
    let half = std::f32::consts::FRAC_PI_2;
    for i in 0..steps {
        let a0 = base - half + (2.0 * half) * i as f32 / steps as f32;
        let a1 = base - half + (2.0 * half) * (i + 1) as f32 / steps as f32;
        draw_triangle(
            origin,
            origin + vec2(a0.cos(), a0.sin()) * r,
            origin + vec2(a1.cos(), a1.sin()) * r,
            color,
        );
    }
}

pub(super) fn draw_sector_lines(origin: Vec2, dir: Vec2, r: f32, color: Color) {
    let base = dir.y.atan2(dir.x);
    let steps = 12;
    let half = std::f32::consts::FRAC_PI_2;
    let mut prev = origin + vec2((base - half).cos(), (base - half).sin()) * r;
    draw_line(origin.x, origin.y, prev.x, prev.y, 1.0, color);
    for i in 1..=steps {
        let a = base - half + (2.0 * half) * i as f32 / steps as f32;
        let p = origin + vec2(a.cos(), a.sin()) * r;
        draw_line(prev.x, prev.y, p.x, p.y, 1.0, color);
        prev = p;
    }
    draw_line(origin.x, origin.y, prev.x, prev.y, 1.0, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_aim_distance_uses_remaining_interpolated_hop_time() {
        let state = player::State::Chain {
            left: 3,
            time: t::CHAIN_HOP_TIME * 0.5,
            dir: vec2(1.0, 0.0),
        };
        let at_tick = t::CHAIN_HOP_DIST * 0.5;
        let before_tick = at_tick + t::CHAIN_HOP_DIST * t::TICK_DT / t::CHAIN_HOP_TIME;
        assert!((chain_aim_distance(state, 1.0) - at_tick).abs() < 1e-4);
        assert!((chain_aim_distance(state, 0.0) - before_tick).abs() < 1e-4);
        assert_eq!(
            chain_aim_distance(player::State::Free, 1.0),
            t::CHAIN_HOP_DIST
        );
    }
}

/// 황새 두두(2장 P4)의 코드 그림 — 시트 `dudu.png`(0338)가 없을 때만(그림 파일 없이 돌리는 시험·옛 빌드).
/// 흰 몸·검은 날개 끝·붉은 부리와 다리. 날개 쓸기 예고는 날개를 펴고, 날갯바람은 날개를 들어 퍼덕이고, 받아친 찌르기는
/// 부리가 땅에 박혀 고개를 숙이고, 주저앉으면 다리를 접고 앉는다.
fn draw_stork(e: &Enemy, pos: Vec2, time: f32) {
    use enemy::State as S;
    let marks = !shadow_pass();
    let white = if e.flash > 0.0 {
        Color::new(1.0, 0.55, 0.55, 1.0)
    } else {
        world::FEATHER
    };
    let black = Color::new(0.16, 0.15, 0.17, 1.0);
    let red = Color::new(0.86, 0.30, 0.22, 1.0);
    let left = e.facing.x < 0.0;
    let fx = if left { -1.0 } else { 1.0 };
    let stuck = matches!(e.state, S::Stunned { .. });
    let sitting = e.spent;
    let (lift, spread, flap) = match e.state {
        S::Howl { time: ht } => {
            let up = (ht / t::STORK_GUST_WARN).min(1.0);
            (
                up,
                1.0,
                if ht >= t::STORK_GUST_WARN {
                    (time * 14.0).sin()
                } else {
                    0.0
                },
            )
        }
        S::Thump { time: tt } => (0.2, (tt / e.thump_windup()).min(1.0), 0.0),
        _ => (0.0, 0.0, 0.0),
    };
    let feet = pos + vec2(0.0, e.radius() * 0.6);
    let leg = if sitting { 0.0 } else { 9.0 };
    let body = feet - vec2(0.0, leg + 6.0);
    // 다리 둘(앉으면 접힌다).
    if leg > 0.0 {
        let step = if (e.pos - e.prev_pos).length() > 0.05 {
            (time * 8.0).sin() * 2.0
        } else {
            0.0
        };
        draw_line(
            body.x - 2.0,
            body.y + 4.0,
            feet.x - 2.0 + step,
            feet.y,
            1.0,
            red,
        );
        draw_line(
            body.x + 2.0,
            body.y + 4.0,
            feet.x + 2.0 - step,
            feet.y,
            1.0,
            red,
        );
    }
    // 날개(편 만큼 옆으로, 든 만큼 위로) — 끝은 검다.
    if spread > 0.0 || lift > 0.0 {
        for side in [-1.0, 1.0] {
            let tip = body
                + vec2(
                    side * (6.0 + 12.0 * spread),
                    -2.0 - 10.0 * lift + flap * 4.0,
                );
            draw_triangle(body + vec2(0.0, -3.0), body + vec2(0.0, 3.0), tip, white);
            draw_circle(tip.x.round(), tip.y.round(), 2.0, black);
        }
    }
    // 몸: 흰 타원 + 꼬리의 검은 깃.
    draw_ellipse(body.x.round(), body.y.round(), 8.0, 5.5, 0.0, white);
    draw_ellipse(
        (body.x - fx * 6.0).round(),
        (body.y + 1.0).round(),
        3.5,
        2.5,
        0.0,
        black,
    );
    // 목과 머리: 박혔으면 고개를 숙여 부리가 땅에 꽂혀 있다.
    let head = if stuck {
        body + vec2(fx * 9.0, 5.0)
    } else if sitting {
        body + vec2(fx * 4.0, -6.0)
    } else {
        body + vec2(fx * 5.0, -11.0)
    };
    draw_line(body.x + fx * 3.0, body.y - 2.0, head.x, head.y, 2.0, white);
    draw_circle(head.x.round(), head.y.round(), 2.5, white);
    let beak = if stuck {
        vec2(fx * 2.0, 7.0)
    } else if matches!(e.state, S::Charge { .. }) {
        vec2(fx * 10.0, 1.0)
    } else {
        vec2(fx * 7.0, 2.0)
    };
    draw_line(head.x, head.y, head.x + beak.x, head.y + beak.y, 1.0, red);
    if !marks {
        return;
    }
    draw_rectangle(
        (head.x + fx * 0.5).round(),
        (head.y - 1.0).round(),
        1.0,
        1.0,
        black,
    );
    if stuck {
        // 박힌 부리 둘레의 흙.
        let tip = head + beak;
        draw_circle_lines(tip.x.round(), tip.y.round(), 3.0, 1.0, world::DIRT);
    }
    if sitting {
        // 주저앉아 숨을 고른다 — 머리 위로 작은 깃 하나가 오르내린다.
        let ph = (time * 0.8).fract();
        draw_rectangle(
            (head.x - fx * 3.0).round(),
            (head.y - 4.0 - ph * 6.0).round(),
            2.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, 1.0 - ph),
        );
    }
}

const DIZZY_STAR: Color = Color::new(1.0, 0.86, 0.30, 1.0);
const DIZZY_CORE: Color = Color::new(1.0, 0.98, 0.84, 1.0);
const DIZZY_BACK: Color = Color::new(0.80, 0.62, 0.20, 1.0);
const DIZZY_EDGE: Color = Color::new(0.24, 0.13, 0.20, 1.0);
/// 어질어질 별 5×5 두 꼴: 다섯 갈래 별 · 반짝(네 갈래 십자). 번갈아 바뀌어 별이 깜박인다.
const DIZZY_SHAPES: [[u8; 5]; 2] = [
    [0b00100, 0b01110, 0b11111, 0b01110, 0b01010],
    [0b00100, 0b00100, 0b11011, 0b00100, 0b00100],
];

/// 어질어질: `head`(머리 위) 둘레의 납작한 고리를 도는 별 셋(0381 → 0382 "별 너무 작은 거 아냐").
/// 앞쪽 반은 5×5 별 + 짙은 테(게임 스프라이트의 외곽선과 같은 색 — 어느 바닥에서도 읽힌다), 가운데 흰빛,
/// 별마다 다른 때에 반짝 꼴로 바뀐다. 뒤쪽 반은 테 없는 작은 십자(어둡게)라 돌아가는 것이 읽힌다. 불투명 색만(KB).
fn draw_dizzy_stars(head: Vec2, r: f32, t: f32) {
    let rx = (r + 3.0).clamp(6.0, 12.0);
    let spots: Vec<(Vec2, bool, usize)> = (0..3)
        .map(|i| {
            let a = t * 4.5 + i as f32 * std::f32::consts::TAU / 3.0;
            let p = (head + vec2(a.cos() * rx, a.sin() * 2.5)).round();
            (p, a.sin() >= 0.0, i)
        })
        .collect();
    // 뒤 → 앞 차례로(앞의 별이 뒤의 별을 덮는다).
    for &(p, _, _) in spots.iter().filter(|s| !s.1) {
        draw_rectangle(p.x - 1.0, p.y, 3.0, 1.0, DIZZY_BACK);
        draw_rectangle(p.x, p.y - 1.0, 1.0, 3.0, DIZZY_BACK);
    }
    for &(p, _, i) in spots.iter().filter(|s| s.1) {
        let twinkle = ((t * 3.0 + i as f32 * 0.37).fract() < 0.25) as usize;
        let shape = &DIZZY_SHAPES[twinkle];
        let on = |x: i32, y: i32| {
            (0..5).contains(&x) && (0..5).contains(&y) && shape[y as usize] >> (4 - x) & 1 == 1
        };
        let o = p - vec2(2.0, 2.0);
        for y in -1..6 {
            for x in -1..6 {
                let col = if on(x, y) {
                    if (x, y) == (2, 2) {
                        DIZZY_CORE
                    } else {
                        DIZZY_STAR
                    }
                } else if on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1) {
                    DIZZY_EDGE
                } else {
                    continue;
                };
                draw_rectangle(o.x + x as f32, o.y + y as f32, 1.0, 1.0, col);
            }
        }
    }
}
