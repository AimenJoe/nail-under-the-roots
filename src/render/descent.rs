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
    /// 돌기 칸이 머리를 아래로 박고 꼬리를 세운 그림인가(도토·콩이). 올라올 때는 위아래를 뒤집는다(`dig_flip`, 0404).
    head_down_spin: bool,
    /// 가라앉는 칸(안 쓴다 — 시험이 본다)과 시트의 칸 수. 시험만 읽는다.
    #[cfg_attr(not(test), allow(dead_code))]
    sink: std::ops::Range<u32>,
    #[cfg_attr(not(test), allow(dead_code))]
    cells: u32,
}

/// `art::DIG_SHEETS`와 같은 차례(캐릭터 표의 `dig`).
pub(super) const DIG_CLIPS: [DigClip; 4] = [
    // Naïl: 0~9 파 들어감 · 10~17 봄 · 18 윙크 · 19~21 돌아섬 · 22~25 뱅글뱅글 · 26~29 가라앉음.
    DigClip {
        dig: 9,
        look: &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21],
        spin: &[22, 23, 24, 25],
        head_down_spin: false,
        sink: 26..30,
        cells: 30,
    },
    // 모모(영상 둘을 이었다 — `dig_ai.py TAKES`, 사장 2026-12-03 "이거랑 우리꺼랑 조합 가능?"): 다시 받은 v2의 0~9 파 들어감 ·
    // 10~11 고개 듦 · 12~19 윙크 · 20~22 뒤돌아 머리부터 파고듦 · 23~29 꼬리만 남아 가라앉음 + 첫 영상 v1의 회오리 두 칸(30·31).
    // 회오리는 두 칸뿐이라 칸마다 둘씩 — 28fps로 번갈면 떨려 보인다(다른 둘의 네 칸 돌기와 같은 빠르기).
    DigClip {
        dig: 9,
        look: &[10, 11, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22],
        spin: &[30, 30, 31, 31],
        head_down_spin: false,
        sink: 23..30,
        cells: 32,
    },
    // 도토: 0~10 · 11~13 봄 · 14~16 윙크 · 17~19 돌아섬 · 20~29 꼬리를 세운 채 뱅글뱅글(뒤로 갈수록 가라앉는다).
    DigClip {
        dig: 10,
        look: &[11, 12, 13, 14, 15, 16, 17, 18, 19],
        spin: &[20, 21, 22, 23],
        head_down_spin: true,
        sink: 24..30,
        cells: 30,
    },
    // 콩이(0372): 0~9 파 들어감 · 10 고개 듦 · 11~17 보며 윙크 · 18~22 머리부터 파고들며 돈다 · 23~27 회오리 · 28~29 꼬리만.
    DigClip {
        dig: 9,
        look: &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22],
        spin: &[23, 24, 25, 26],
        head_down_spin: true,
        sink: 27..30,
        cells: 30,
    },
];

/// 영상의 칸과 "돌고 있나". 초당 `DIG_FPS`칸.
/// - 윙크하는 내려가기(`wink` — 런의 첫 내려가기, 사장 2026-12-03 "그렇게 고쳐보자"): 파 들어감 → 봄·윙크·돌아섬을 한 번, 그 뒤 돌기.
///   그동안 월드는 깊이를 멈춰 둔다(`Fade::hold`·`DIG_WINK_HOLD`) — 서서 우리를 보는 동안 단면이 흐르면 미끄러져 보였다.
/// - 그 밖의 내려가기: 파 들어감만 하고 곧장 돈다 — 한 런에 여러 번 보니 윙크는 처음 한 번만.
/// - 올라올 때(`up`, 0204 — 엔딩 뒤 마을로): 끝까지 돌며 올라온다(사장 "올라가는 게 어색함" — 올라오며 서서 우리를 보던 것을 뺐다).
///   둥근 회오리(Naïl·모모)는 그대로 둔다. 머리를 박고 꼬리를 세운 돌기(도토·콩이)만 뒤집어 머리부터 올라오게(`dig_flip`, 4차 QA·0404).
///   다 올라와 튀어나오는 것은 마을에서(`surface_burst`).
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

/// 올라올 때 그림을 위아래로 뒤집나(0404). 머리를 아래로 박고 도는 칸이면 올라올 땐 머리가 위로 가야 한다.
pub(super) fn dig_flip(clip: &DigClip, up: bool) -> bool {
    up && clip.head_down_spin
}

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

/// 무늬 `strata.png`의 줄: 절대 깊이(px, 0 = 풀 밑)를 그림의 줄로. 땅 위 띠보다 위면 없음, 무늬보다 깊으면 마지막 무늬를
/// `STRATA_TILE`씩 되풀이(무늬는 깊이 0부터 그 키로 이어 붙게 구웠다 — `strata_ai.py`).
pub(super) fn strata_row(abs: f32, tex_h: f32) -> Option<f32> {
    let deep = tex_h - art::STRATA_SKY;
    if abs < -art::STRATA_SKY {
        return None;
    }
    let abs = if abs >= deep {
        abs - art::STRATA_TILE * ((abs - deep + 1.0) / art::STRATA_TILE).ceil()
    } else {
        abs
    };
    Some(abs + art::STRATA_SKY)
}

/// 무늬를 화면 칸 `xs`(왼쪽, 오른쪽) × `ys`(위, 아래)에 깐다. 화면 맨 위 줄의 절대 깊이 `top`, 무늬 한 장이 시작하는 화면 x `x0`
/// (좌우로 되풀이). 그림 끝에서 되감는 곳·무늬 경계에서 나눠 그린다.
fn strata_band(tex: &Texture2D, xs: (f32, f32), ys: (f32, f32), top: f32, x0: f32, tint: Color) {
    let (w, tex_h) = (art::STRATA_W, tex.height());
    let mut y = ys.0;
    while y < ys.1 {
        let Some(sy) = strata_row(top + y, tex_h) else {
            y = (-art::STRATA_SKY - top).max(y + 1.0);
            continue;
        };
        let h = (ys.1 - y).min(tex_h - sy);
        let mut xs0 = x0 + ((xs.0 - x0) / w).floor() * w;
        while xs0 < xs.1 {
            let (a, b) = (xs.0.max(xs0), xs.1.min(xs0 + w));
            if b > a {
                draw_texture_ex(
                    tex,
                    a,
                    y,
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(a - xs0, sy, b - a, h)),
                        dest_size: Some(vec2(b - a, h)),
                        ..Default::default()
                    },
                );
            }
            xs0 += w;
        }
        y += h;
    }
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
    // 판 굴 쪽: 내려가면 Naïl 위, 올라오면(0204) Naïl 아래.
    let up = d.up;
    // 화면 맨 위 줄의 절대 깊이(px). 정수로 굴려 도트가 떨리지 않게.
    let top = (d.depth_m * px - dig_y).round();
    // 땅 위: 저녁 하늘. 무늬(`strata.png`)의 땅 위 띠는 풀 위가 투명해 이 위에 얹힌다.
    let mut y = 0.0;
    while y < (-top).min(rh()) {
        let k = ((top + y + 120.0) / 120.0).clamp(0.0, 1.0);
        let sky = Color::new(0.36 + 0.30 * k, 0.24 + 0.12 * k, 0.33 - 0.05 * k, a);
        draw_rectangle(0.0, y, rw(), 2.0, sky);
        y += 2.0;
    }
    // 흙·바위: 나노바나나 무늬 한 장(0327 17 — 지대 사이의 들쭉날쭉한 넘어감도 그림에 구워져 있다). 무늬는 판 굴 한가운데에 맞춘다.
    let tex = art.and_then(|a| a.strata.as_ref());
    let x0 = (mid - art::STRATA_W / 2.0).round();
    match tex {
        Some(t) => strata_band(
            t,
            (0.0, rw()),
            (0.0, rh()),
            top,
            x0,
            Color::new(1.0, 1.0, 1.0, a),
        ),
        None => {
            // 그림이 없으면 깊이 색 띠만.
            let mut y = (-top).max(0.0);
            while y < rh() {
                draw_rectangle(
                    0.0,
                    y,
                    rw(),
                    2.0,
                    shade(strata_color((top + y) / px), 1.0, a),
                );
                y += 2.0;
            }
        }
    }
    // 파 온 굴: Naïl 위로(올라오면 아래로) 같은 무늬를 어둡게, 가장자리 한 줄은 덜 어둡게 — 벽은 4px 줄마다 들쭉날쭉.
    let ty = if up { dig_y - 4.0 } else { (-top).max(0.0) };
    let bottom = if up { rh() } else { dig_y + 4.0 };
    let half = 9.0;
    let mut y = ty.floor();
    while y < bottom {
        let row = ((top + y) / 4.0).floor() as i32 as u32;
        let jag = |s: u32| (hash01(row, s) * 3.0).floor() - 1.0;
        let (l, r) = (mid - half + jag(61), mid + half + jag(62));
        let h = 2.0f32.min(bottom - y);
        let rows = (y, y + h);
        match tex {
            Some(t) => {
                let dim = |k: f32| Color::new(k, k, k, a);
                strata_band(t, (l, r), rows, top, x0, dim(0.4));
                strata_band(t, (l - 1.0, l), rows, top, x0, dim(0.62));
                strata_band(t, (r, r + 1.0), rows, top, x0, dim(0.62));
            }
            None => {
                let soil = strata_color((top + y) / px);
                draw_rectangle(l - 1.0, y, r - l + 2.0, h, shade(soil, 0.65, a));
                draw_rectangle(l, y, r - l, h, shade(soil, 0.42, a));
            }
        }
        y += 2.0;
    }
    if ty < bottom {
        // 굴 벽에서 떨어지는 부스러기(위로 흘러간다 = 내려가는 중, 아래로 떨어진다 = 올라오는 중).
        let soil = strata_color(d.depth_m);
        let tx = mid - half;
        for i in 0..10u32 {
            let ph = (clock * 1.3 + hash01(i, 21)).fract();
            let bx = tx + 1.0 + (hash01(i, 22) * (half * 2.0 - 2.0)).floor();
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
    let pick = which.zip(art).and_then(|(which, a)| {
        let tex = a.digs.get(which)?.as_ref()?;
        let clip = &DIG_CLIPS[which];
        let (f, spin) = dig_frame(clip, clock, up, d.wink);
        let flip = dig_flip(clip, up);
        let (cw, ch) = (art::DIG_W, art::DIG_H);
        let m = art::DIG_SHEETS[which].1;
        // 몸 가운데를 옛 32칸 그림의 몸 가운데(dig_y + 3)에. 뒤집으면 몸 가운데도 칸 안에서 위아래가 바뀐다.
        let my = if flip { ch - m.y } else { m.y };
        let at = vec2(mid - m.x, dig_y + 3.0 - my);
        Some((tex, Rect::new(f as f32 * cw, 0.0, cw, ch), at, spin, flip))
    });
    if let Some((tex, src, at, spinning, flip)) = pick {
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
                flip_y: flip,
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

    /// 4차 QA(0404): 도토·콩이는 돌기 칸이 머리를 박고 꼬리를 세운 그림이라, 올라올 때 뒤집어야 머리부터 올라온다.
    /// Naïl·모모(둥근 회오리)와 모든 내려가기는 그대로.
    #[test]
    fn qa4_doto_rises_head_up() {
        use crate::equipment::Character;
        let clip = |c: Character| &DIG_CLIPS[c.def().dig.expect("파 내려가기 영상")];
        for c in [Character::Doto, Character::Kongi] {
            assert!(dig_flip(clip(c), true), "{c:?} 올라오기는 뒤집는다");
            assert!(!dig_flip(clip(c), false), "{c:?} 내려가기는 그대로");
        }
        for c in [Character::Mole, Character::Momo] {
            assert!(
                !dig_flip(clip(c), true) && !dig_flip(clip(c), false),
                "{c:?}는 뒤집지 않는다"
            );
        }
    }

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
    /// 무늬보다 깊으면 마지막 무늬를 같은 결로 되풀이한다: 그림 안의 줄이고, 무늬 한 장 안의 자리는 깊이 그대로.
    #[test]
    fn strata_rows_repeat_the_deepest_tile_below_the_sheet() {
        let tex_h = art::STRATA_SKY + 150.0 * DESCENT_PX_PER_M;
        assert_eq!(strata_row(-art::STRATA_SKY - 1.0, tex_h), None);
        assert_eq!(strata_row(0.0, tex_h), Some(art::STRATA_SKY));
        for abs in [1799.0, 1800.0, 1900.0, 2500.0, 4000.0] {
            let row = strata_row(abs, tex_h).unwrap();
            assert!(
                row < tex_h && row - art::STRATA_SKY >= 130.0 * DESCENT_PX_PER_M,
                "{abs} → {row}"
            );
            assert_eq!(
                (row - art::STRATA_SKY) % art::STRATA_TILE,
                abs % art::STRATA_TILE,
                "{abs}"
            );
        }
    }

    #[test]
    fn every_character_has_a_dig_clip() {
        assert_eq!(DIG_CLIPS.len(), art::DIG_SHEETS.len());
        {
            use crate::equipment::Character;
            for c in [
                Character::Mole,
                Character::Momo,
                Character::Doto,
                Character::Kongi,
            ] {
                assert!(c.def().dig.is_some_and(|d| d < DIG_CLIPS.len()), "{c:?}");
            }
        }
        let at = |i: usize| i as f32 / DIG_FPS + 0.001;
        for clip in &DIG_CLIPS {
            let all = clip.look.iter().chain(clip.spin).chain([&clip.dig]);
            assert!(all
                .into_iter()
                .all(|f| *f < clip.cells && !clip.sink.contains(f)));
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
