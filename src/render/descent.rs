//! 내려가는 전환(0156): 지층 단면과 파 내려가는 Naïl.

use super::*;

/// 1m가 화면 몇 px인가(단면이 흐르는 빠르기).
pub(super) const DESCENT_PX_PER_M: f32 = 12.0;
/// 파 내려가는 Naïl의 화면 높이(머리 끝).
pub(super) const DESCENT_DIG_Y: f32 = 104.0;

/// 파 내려가기 영상 한 편의 칸 차례(0327). 영상마다 같은 줄거리(파 들어감 → 고개 들어 봄·윙크 → 돌아섬 → 뱅글뱅글 → 가라앉음)지만
/// 칸 번호가 다르다. 가라앉는 칸은 전환이 언제 끝날지 몰라 안 쓴다.
pub(super) struct DigClip {
    /// 파 들어감: 0부터 이 칸까지(모든 내려가기).
    dig: u32,
    /// 윙크하는 내려가기에서만 이어지는 봄·윙크·돌아섬.
    look: &'static [u32],
    /// 돌기 — 다 보인 뒤 되풀이.
    spin: &'static [u32],
}

/// `art::DIG_SHEETS`와 같은 차례(캐릭터 표의 `dig`).
pub(super) const DIG_CLIPS: [DigClip; 3] = [
    // Naïl: 0~9 파 들어감 · 10~17 봄 · 18 윙크 · 19~21 돌아섬 · 22~25 뱅글뱅글 · 26~29 가라앉음.
    DigClip {
        dig: 9,
        look: &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21],
        spin: &[22, 23, 24, 25],
    },
    // 모모: 0~10 · 11 봄 · 12~18 윙크(영상이 길게 감고 있다 — 셋만) · 19~23 돌아서 뜀 · 24~25 회오리 · 26~29 꼬리만.
    DigClip {
        dig: 10,
        look: &[11, 11, 11, 11, 11, 11, 12, 13, 14, 19, 20, 21, 22, 23],
        spin: &[24, 25],
    },
    // 도토: 0~10 · 11~13 봄 · 14~16 윙크 · 17~19 돌아섬 · 20~29 꼬리를 세운 채 뱅글뱅글(뒤로 갈수록 가라앉는다).
    DigClip {
        dig: 10,
        look: &[11, 12, 13, 14, 15, 16, 17, 18, 19],
        spin: &[20, 21, 22, 23],
    },
];

/// 영상의 칸과 "돌고 있나". 초당 `DIG_FPS`칸.
/// - 윙크하는 내려가기(`wink` — 런의 첫 내려가기, 사장 2026-12-03 "그렇게 고쳐보자"): 파 들어감 → 봄·윙크·돌아섬을 한 번, 그 뒤 돌기.
///   그동안 월드는 깊이를 멈춰 둔다(`Fade::hold`·`DIG_WINK_HOLD`) — 서서 우리를 보는 동안 단면이 흐르면 미끄러져 보였다.
/// - 그 밖의 내려가기: 파 들어감만 하고 곧장 돈다 — 한 런에 여러 번 보니 윙크는 처음 한 번만.
/// - 올라올 때(`up`, 0204 — 엔딩 뒤 마을로): 끝까지 돌며 올라온다(사장 "올라가는 게 어색함" — 올라오며 서서 우리를 보던 것을 뺐다).
///   그림은 뒤집지 않는다(앞을 보는 칸이라 뒤집으면 얼굴이 거꾸로). 다 올라와 튀어나오는 것은 마을에서(`surface_burst`).
///
/// 영상은 10fps라 그대로면 3초 — 옛 32칸 그림의 박자(긁기 0.35초 → 보기 0.4초 → 돌기)에 맞춰 28fps.
pub(super) fn dig_frame(clip: &DigClip, clock: f32, up: bool, wink: bool) -> (u32, bool) {
    let n = (clock.max(0.0) * DIG_FPS) as usize;
    let spin = |k: usize| (clip.spin[k % clip.spin.len()], true);
    if up {
        return spin(n);
    }
    let intro = clip.dig as usize + 1;
    if n < intro {
        return (n as u32, false);
    }
    let n = n - intro;
    if !wink {
        return spin(n);
    }
    match clip.look.get(n) {
        Some(&f) => (f, false),
        None => spin(n - clip.look.len()),
    }
}
pub(super) const DIG_FPS: f32 = 28.0;

/// 깊이(m)에 맞는 흙 색: 땅 위 겉흙 → 흙 → 뿌리 흙 → 검은 바위 → 가장 깊은 곳.
pub(super) fn strata_color(m: f32) -> Color {
    const KEYS: [(f32, [f32; 3]); 6] = [
        (0.0, [0.42, 0.29, 0.18]),
        (8.0, [0.37, 0.25, 0.16]),
        (30.0, [0.29, 0.19, 0.13]),
        (55.0, [0.21, 0.15, 0.12]),
        (85.0, [0.14, 0.12, 0.16]),
        (130.0, [0.08, 0.07, 0.11]),
    ];
    let m = m.max(0.0);
    let i = KEYS.iter().rposition(|(k, _)| *k <= m).unwrap_or(0);
    let (a, ca) = KEYS[i];
    let (b, cb) = KEYS[(i + 1).min(KEYS.len() - 1)];
    let f = if b > a {
        ((m - a) / (b - a)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Color::new(
        ca[0] + (cb[0] - ca[0]) * f,
        ca[1] + (cb[1] - ca[1]) * f,
        ca[2] + (cb[2] - ca[2]) * f,
        1.0,
    )
}

pub(super) fn shade(c: Color, k: f32, a: f32) -> Color {
    Color::new(c.r * k, c.g * k, c.b * k, a)
}

/// 지층 단면을 화면(내부 해상도, 화면 고정 카메라)에 그린다. `d.depth_m`이 가운데 깊이, `clock`은 실제 시간
/// (굽는 동안에도 Naïl과 흙 부스러기는 움직인다). `cover`만큼 아래 월드를 덮는다.
pub(super) fn draw_descent(
    art: Option<&Art>,
    w: &World,
    d: crate::adventure::Descent,
    clock: f32,
    cover: f32,
) {
    if cover <= 0.0 {
        return;
    }
    let a = cover;
    let px = DESCENT_PX_PER_M;
    // 파는 자리: 320×180 칸의 가운데(160, `DESCENT_DIG_Y`)를 시야 가운데로 옮긴다(0325 — 넓은·높은 시야에서도 Naïl이 한가운데).
    let m = crate::view::margin();
    let (mid, dig_y) = (160.0 + m.x, DESCENT_DIG_Y + m.y);
    // 판 굴 쪽인가: 내려가면 Naïl 위, 올라오면(0204) Naïl 아래. `m`px만큼 Naïl 쪽으로 넓힌다.
    let up = d.up;
    let dug = |y: f32, m: f32| {
        if up {
            y > dig_y - m
        } else {
            y < dig_y + m
        }
    };
    // 화면 맨 위 줄의 절대 깊이(px). 정수로 굴려 도트가 떨리지 않게.
    let top = (d.depth_m * px - dig_y).round();
    // 지층: 4m 띠마다 색이 조금씩 다르고, 8px 기둥마다 경계가 물결친다. 2px 줄 단위.
    let col_w = 8.0;
    let cols = (rw() / col_w).ceil() as i32;
    let mut y = 0.0;
    while y < rh() {
        let abs_y = top + y;
        for c in 0..cols {
            let x = c as f32 * col_w;
            if abs_y < 0.0 {
                // 땅 위: 저녁 하늘.
                let k = ((abs_y + 120.0) / 120.0).clamp(0.0, 1.0);
                let sky = Color::new(0.36 + 0.30 * k, 0.24 + 0.12 * k, 0.33 - 0.05 * k, a);
                draw_rectangle(x, y, col_w, 2.0, sky);
                continue;
            }
            let wob = (hash01(c as u32, (abs_y / 48.0).floor() as u32 + 7) - 0.5) * 6.0;
            let m = (abs_y + wob) / px;
            let band = (m / 4.0).floor();
            let base = strata_color(band * 4.0);
            let k = 0.92 + 0.16 * hash01(band as u32, 3);
            draw_rectangle(x, y, col_w, 2.0, shade(base, k, a));
        }
        y += 2.0;
    }
    // 지층 경계: 4m마다 어두운 가는 줄(기둥마다 물결).
    for c in 0..cols {
        let x = c as f32 * col_w;
        let b0 = (top / (4.0 * px)).floor() as i32;
        for b in b0..=b0 + (rh() / (4.0 * px)).ceil() as i32 + 1 {
            if b <= 0 {
                continue;
            }
            let wob = (hash01(c as u32, b as u32 + 7) - 0.5) * 6.0;
            let yy = (b as f32 * 4.0 * px - wob - top).round();
            if (0.0..rh()).contains(&yy) {
                let base = strata_color(b as f32 * 4.0);
                draw_rectangle(x, yy, col_w, 1.0, shade(base, 0.72, a));
            }
        }
    }
    // 큰 돌: 32px 칸에 하나쯤, 반지름 3~6px 덩어리(외곽선 + 윗면 밝게).
    let big = 32.0;
    let bfirst = (top / big).floor() as i32;
    for r in 0..=(rh() / big).ceil() as i32 + 1 {
        let by = bfirst + r;
        if by < 0 {
            continue;
        }
        for c in 0..(rw() / big).ceil() as i32 {
            let id = (by as u32).wrapping_mul(131) ^ (c as u32).wrapping_mul(7);
            if hash01(id, 31) > 0.32 {
                continue;
            }
            let cx = c as f32 * big + 6.0 + (hash01(id, 32) * 20.0).floor();
            let cy = by as f32 * big + 6.0 + (hash01(id, 33) * 20.0).floor() - top;
            if (cx - mid).abs() < 16.0 && dug(cy, 8.0) {
                continue;
            }
            let rr = 3.0 + (hash01(id, 34) * 3.0).floor();
            let m = (cy + top) / px;
            let deep = (m / 100.0).clamp(0.0, 1.0);
            let st = Color::new(
                0.50 - 0.22 * deep,
                0.46 - 0.22 * deep,
                0.42 - 0.16 * deep,
                a,
            );
            for dy in -rr as i32..=rr as i32 {
                let half = ((rr * rr - (dy as f32) * (dy as f32)).max(0.0).sqrt() * 1.3).round();
                let y = cy + dy as f32;
                draw_rectangle(
                    cx - half - 1.0,
                    y,
                    half * 2.0 + 2.0,
                    1.0,
                    shade(st, 0.45, a),
                );
                let tone = if dy < -(rr as i32) / 3 {
                    1.18
                } else if dy > (rr as i32) / 3 {
                    0.82
                } else {
                    1.0
                };
                draw_rectangle(cx - half, y, half * 2.0, 1.0, shade(st, tone, a));
            }
        }
    }
    // 긴 뿌리: 24px 줄마다 가끔 옆으로 길게(얕은 곳은 가늘게, 뿌리 지대는 굵게, 심층은 보라 실이 감긴다).
    let lane = 24.0;
    let lfirst = (top / lane).floor() as i32;
    for r in 0..=(rh() / lane).ceil() as i32 + 1 {
        let ly = lfirst + r;
        if ly < 0 {
            continue;
        }
        let id = (ly as u32).wrapping_mul(2654435761);
        let m = ly as f32 * lane / px;
        if hash01(id, 41)
            > if (30.0..90.0).contains(&m) {
                0.55
            } else {
                0.25
            }
        {
            continue;
        }
        let x0 = (hash01(id, 42) * 200.0).floor() - 20.0;
        let len = 60.0 + (hash01(id, 43) * 90.0).floor();
        let thick = if (30.0..90.0).contains(&m) { 2.0 } else { 1.0 };
        let y0 = ly as f32 * lane + (hash01(id, 44) * 12.0).floor() - top;
        let rc = Color::new(0.50, 0.36, 0.25, a);
        let threaded = m > 45.0 && hash01(id, 45) < 0.5;
        let ph = hash01(id, 46) * 6.0;
        let mut x = x0;
        while x < x0 + len {
            if (x - mid).abs() > 7.0 || !dug(y0, 6.0) {
                let yy = (y0 + ((x - x0) * 0.08 + ph).sin() * 3.0).round();
                draw_rectangle(x, yy, 1.0, thick, rc);
                draw_rectangle(x, yy + thick, 1.0, 1.0, shade(rc, 0.6, a));
                if threaded && ((x - x0) as i32) % 9 < 2 {
                    draw_rectangle(x, yy - 1.0, 1.0, 1.0, Color::new(0.70, 0.50, 0.90, a));
                }
            }
            x += 1.0;
        }
    }
    // 풀 줄(땅 위와 흙 사이).
    if top < 0.0 && top > -rh() {
        let gy = -top;
        draw_rectangle(0.0, gy - 3.0, rw(), 3.0, Color::new(0.36, 0.56, 0.26, a));
        draw_rectangle(0.0, gy - 4.0, rw(), 1.0, Color::new(0.52, 0.72, 0.36, a));
    }
    // 장식: 8px 칸 해시. 깊이마다 나오는 것이 다르다(조약돌 늘, 잔뿌리·지렁이는 얕은 곳, 굵은 뿌리·보라 실은 가운데,
    // 빛버섯·수정은 깊은 곳). 칸은 절대 깊이에 붙어 있어 내려가면 위로 흘러간다.
    let cell = 8.0;
    let first = (top / cell).floor() as i32;
    let rows = (rh() / cell).ceil() as i32 + 1;
    for r in 0..rows {
        let cy = first + r;
        if cy < 0 {
            continue;
        }
        let m = cy as f32 * cell / px;
        let y0 = cy as f32 * cell - top;
        for c in 0..cols {
            let x0 = c as f32 * cell;
            // 가운데 굴(파 온 길)에는 장식을 두지 않는다.
            if (x0 + 4.0 - mid).abs() < 16.0 && dug(y0, 0.0) {
                continue;
            }
            let id = (cy as u32).wrapping_mul(97) ^ c as u32;
            let h = hash01(id, 11);
            let ox = (hash01(id, 12) * 5.0).floor();
            let oy = (hash01(id, 13) * 5.0).floor();
            let (x, y) = (x0 + ox, y0 + oy);
            let soil = strata_color(m);
            if h < 0.035 {
                // 조약돌
                let st = Color::new(0.52, 0.47, 0.42, a);
                draw_rectangle(x, y + 1.0, 4.0, 2.0, shade(st, 0.8, a));
                draw_rectangle(x + 1.0, y, 2.0, 1.0, st);
                draw_rectangle(x + 1.0, y + 1.0, 1.0, 1.0, Color::new(0.70, 0.66, 0.60, a));
            } else if h < 0.07 && m < 45.0 {
                // 잔뿌리
                let rc = Color::new(0.55, 0.40, 0.27, a * 0.8);
                for i in 0..6 {
                    let yy = y + ((i as f32 * 0.9 + hash01(id, 14) * 3.0).sin() * 1.5).round();
                    draw_rectangle(x + i as f32, yy, 1.0, 1.0, rc);
                }
            } else if h < 0.082 && (3.0..35.0).contains(&m) {
                // 지렁이
                let pink = Color::new(0.86, 0.52, 0.55, a);
                draw_rectangle(x, y + 1.0, 4.0, 1.0, pink);
                draw_rectangle(x + 4.0, y, 1.0, 1.0, pink);
            } else if h < 0.11 && (35.0..85.0).contains(&m) {
                // 굵은 뿌리
                let rc = Color::new(0.46, 0.33, 0.23, a);
                for i in 0..8 {
                    let yy = y + ((i as f32 * 0.6 + hash01(id, 15) * 6.0).sin() * 2.0).round();
                    draw_rectangle(x + i as f32 - 1.0, yy, 1.0, 2.0, rc);
                }
            } else if h < 0.13 && m > 40.0 {
                // 보라 실(물든 뿌리)
                let th = Color::new(0.66, 0.47, 0.85, a * 0.9);
                for i in 0..4 {
                    draw_rectangle(x + i as f32, y + i as f32 * 0.5, 1.0, 1.0, th);
                }
            } else if h < 0.16 && m > 78.0 {
                // 빛버섯: 갓 + 둘레 빛
                let glow = Color::new(0.35, 0.75, 0.95, a * 0.25);
                draw_rectangle(x - 1.0, y - 1.0, 5.0, 4.0, glow);
                draw_rectangle(x, y, 3.0, 1.0, Color::new(0.45, 0.85, 1.0, a));
                draw_rectangle(x + 1.0, y + 1.0, 1.0, 2.0, Color::new(0.80, 0.85, 0.80, a));
            } else if h < 0.17 && (10.0..60.0).contains(&m) {
                // 옛 조개 화석
                let fc = Color::new(0.80, 0.74, 0.60, a * 0.8);
                draw_rectangle(x, y, 3.0, 1.0, fc);
                draw_rectangle(x, y + 1.0, 1.0, 1.0, fc);
                draw_rectangle(x + 2.0, y + 1.0, 1.0, 1.0, fc);
            } else if h < 0.24 {
                // 흙 얼룩(밝고 어두운 점)
                draw_rectangle(x, y, 2.0, 1.0, shade(soil, 1.25, a * 0.7));
            }
        }
    }
    // 파 온 굴: Naïl 위로(올라오면 아래로) 어두운 기둥, 가장자리 한 줄은 더 어둡다.
    let tw = 18.0;
    let tx = mid - tw / 2.0;
    let ty = if up { dig_y - 4.0 } else { (-top).max(0.0) };
    let bottom = if up { rh() } else { dig_y + 4.0 };
    if ty < bottom {
        let h = bottom - ty;
        let soil = strata_color(d.depth_m);
        draw_rectangle(tx, ty, tw, h, shade(soil, 0.42, a));
        draw_rectangle(tx - 1.0, ty, 1.0, h, shade(soil, 0.65, a));
        draw_rectangle(tx + tw, ty, 1.0, h, shade(soil, 0.65, a));
        // 굴 벽에서 떨어지는 부스러기(위로 흘러간다 = 내려가는 중, 아래로 떨어진다 = 올라오는 중).
        for i in 0..10u32 {
            let ph = (clock * 1.3 + hash01(i, 21)).fract();
            let bx = tx + 1.0 + (hash01(i, 22) * (tw - 2.0)).floor();
            let by = if up {
                dig_y + ph * (rh() - dig_y)
            } else {
                dig_y - ph * (dig_y - ty)
            };
            draw_rectangle(bx, by.round(), 1.0, 1.0, shade(soil, 1.3, a * 0.8));
        }
    }
    // 앞쪽으로 튀는 흙(머리 쪽 — 내려가면 아래, 올라오면 위 — 좌우로).
    let soil = strata_color(d.depth_m + 2.0);
    for i in 0..8u32 {
        let ph = (clock * 2.6 + i as f32 / 8.0).fract();
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let sx = mid + side * (3.0 + ph * (6.0 + 6.0 * hash01(i, 23)));
        let sy = dig_y + 18.0 - ph * 10.0 + ph * ph * 12.0;
        let sy = if up { 2.0 * (dig_y + 6.0) - sy } else { sy };
        draw_rectangle(
            sx.round(),
            sy.round(),
            1.0 + (i % 3 == 0) as u8 as f32,
            1.0,
            shade(soil, 1.35, a * (1.0 - ph)),
        );
    }
    // 캐릭터마다 영상에서 뽑은 30칸(`art::DIG_SHEETS`, `tools/art/dig_ai.py`, 0327).
    // 순서(사장 제안): 파다가 → 고개를 들어 우리를 보고 윙크 → 드릴처럼 뱅글뱅글 돌며 내려간다.
    let which = w.player.kit.def().dig;
    let pick = art.and_then(|a| a.digs.get(which)?.as_ref()).map(|tex| {
        let (f, spin) = dig_frame(&DIG_CLIPS[which], clock, up, d.wink);
        let (cw, ch) = (art::DIG_W, art::DIG_H);
        let m = art::DIG_SHEETS[which].1;
        // 몸 가운데를 옛 32칸 그림의 몸 가운데(dig_y + 3)에.
        let at = vec2(mid - m.x, dig_y + 3.0 - m.y);
        (tex, Rect::new(f as f32 * cw, 0.0, cw, ch), at, spin)
    });
    if let Some((tex, src, at, spinning)) = pick {
        if spinning {
            // 돌며 흙을 나선으로 흩뿌린다(몸 둘레를 돌다 바깥으로).
            let soil = strata_color(d.depth_m + 1.0);
            for i in 0..10u32 {
                let ph = (clock * 2.2 + hash01(i, 71)).fract();
                let ang = -clock * 22.0 + i as f32 * 0.63;
                let r = 10.0 + ph * 14.0;
                let px = mid + ang.cos() * r;
                let py = dig_y + 6.0 + ang.sin() * r * 0.55;
                let wide = 1.0 + f32::from(u8::from(i % 3 == 0));
                draw_rectangle(
                    px.round(),
                    py.round(),
                    wide,
                    1.0,
                    shade(soil, 1.3, a * (1.0 - ph)),
                );
            }
        }
        draw_texture_ex(
            tex,
            at.x.round(),
            at.y.round(),
            Color::new(1.0, 1.0, 1.0, a),
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(src.size()),
                ..Default::default()
            },
        );
    }
    // 깊은 곳은 어둡고 Naïl 둘레만 보인다(어둠 마스크 = 가운데 투명).
    let dark = ((d.depth_m - 35.0) / 80.0).clamp(0.0, 0.85);
    if let (Some(art), true) = (art, dark > 0.0) {
        let size = 260.0;
        let (mx, my) = (mid, dig_y + 6.0);
        draw_texture_ex(
            &art.dark,
            mx - size / 2.0,
            my - size / 2.0,
            Color::new(1.0, 1.0, 1.0, dark * a),
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                ..Default::default()
            },
        );
        let c = Color::new(0.0, 0.0, 0.0, dark * a);
        draw_rectangle(0.0, 0.0, rw(), (my - size / 2.0).max(0.0), c);
        draw_rectangle(0.0, my + size / 2.0, rw(), rh(), c);
        draw_rectangle(0.0, 0.0, (mx - size / 2.0).max(0.0), rh(), c);
        draw_rectangle(mx + size / 2.0, 0.0, rw(), rh(), c);
    }
    // 위아래 가장자리 어둠(깊을수록 더 어둡다).
    let dark = (d.depth_m / 130.0).clamp(0.0, 1.0);
    for i in 0..12 {
        let k = 1.0 - i as f32 / 12.0;
        let c = Color::new(0.0, 0.0, 0.0, a * k * (0.25 + 0.45 * dark));
        draw_rectangle(0.0, i as f32 * 2.0, rw(), 2.0, c);
        draw_rectangle(0.0, rh() - (i as f32 + 1.0) * 2.0, rw(), 2.0, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 영상 차례(0327): Naïl의 윙크하는 내려가기는 0~25를 차례로(윙크 18을 지난다), 그 뒤로는 돌기 넷만 — 가라앉는 칸(26~29)은
    /// 나오지 않는다. 다른 내려가기는 파 들어감 0~9 뒤 곧장 돌기, 올라오기는 처음부터 끝까지 돌기.
    #[test]
    fn dig_video_plays_once_then_keeps_spinning() {
        let nail = &DIG_CLIPS[0];
        let at = |i: usize| i as f32 / DIG_FPS + 0.001;
        let seen: Vec<u32> = (0..200)
            .map(|i| dig_frame(nail, at(i), false, true).0)
            .collect();
        assert_eq!(&seen[..26], &(0..26).collect::<Vec<_>>()[..]);
        assert!(seen[26..].iter().all(|f| nail.spin.contains(f)));
        assert!(seen.contains(&18));
        assert!(!dig_frame(nail, 0.2, false, true).1 && dig_frame(nail, 30.0, false, true).1);
        let plain: Vec<u32> = (0..60)
            .map(|i| dig_frame(nail, at(i), false, false).0)
            .collect();
        assert_eq!(&plain[..10], &(0..10).collect::<Vec<_>>()[..]);
        assert!(plain[10..].iter().all(|f| nail.spin.contains(f)));
        assert!((0..200).all(|i| dig_frame(nail, at(i), true, false).1));
    }

    /// 캐릭터마다 영상 하나(모모·도토 2026-12-03): 그림 표·칸 표·캐릭터 표의 번호가 맞고, 칸은 30칸 안·가라앉는 칸(26~)은 안 쓴다.
    /// 윙크 줄은 파 들어감 뒤에 이어지고 윙크하지 않는 내려가기와 올라오기에는 안 나온다.
    #[test]
    fn every_character_has_a_dig_clip() {
        assert_eq!(DIG_CLIPS.len(), art::DIG_SHEETS.len());
        {
            use crate::equipment::Character;
            for c in [Character::Mole, Character::Momo, Character::Doto] {
                assert!(c.def().dig < DIG_CLIPS.len(), "{c:?}");
            }
        }
        let at = |i: usize| i as f32 / DIG_FPS + 0.001;
        for clip in &DIG_CLIPS {
            let all = clip.look.iter().chain(clip.spin).chain([&clip.dig]);
            assert!(all.into_iter().all(|&f| f < 26));
            let wink: Vec<u32> = (0..300)
                .map(|i| dig_frame(clip, at(i), false, true).0)
                .collect();
            assert!(clip.look.iter().all(|f| wink.contains(f)));
            let plain: Vec<u32> = (0..300)
                .map(|i| dig_frame(clip, at(i), false, false).0)
                .collect();
            let up: Vec<u32> = (0..300)
                .map(|i| dig_frame(clip, at(i), true, false).0)
                .collect();
            for f in clip.look.iter().filter(|f| !clip.spin.contains(f)) {
                assert!(!plain.contains(f) && !up.contains(f));
            }
        }
    }
}
