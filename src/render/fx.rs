//! 효과: 입자, 환경 입자, 예고(돌진 띠·고리·받아치기 색), 충격파·고치·실 그물·보풀·꽃잎, 덤불·돌·구름·지뢰, 어둠·빛줄기·떨어지는 것.

use super::*;

/// 필살기 시동: 화면(카메라)을 어둡게 덮는다. 그 위에 플레이어를 다시 그리라고 true.
pub(super) fn draw_super_dim(w: &World, cam: Vec2) -> bool {
    let player::State::Drill { time, .. } = w.player.state else {
        return false;
    };
    if time >= t::DRILL_REV {
        return false;
    }
    let k = (time / 0.08).min(1.0);
    draw_rectangle(
        cam.x - 8.0,
        cam.y - 8.0,
        crate::view::w() + 16.0,
        crate::view::h() + 16.0,
        Color::new(0.04, 0.02, 0.06, 0.55 * k),
    );
    true
}

/// 바닥의 이야기 물건(0258): 몸 + 줍는 것 표시. `glint_only`면 어둠·그늘 위에 한 번 더 — 반짝임과 옅은 빛만
/// (반딧불·산딸기 같은 줍는 것과 같은 규칙, 사장 "시든 꽃잎도 다른 아이템처럼 반짝여야 한다").
pub(super) fn draw_story_pickup(
    item: crate::world::StoryItem,
    at: Vec2,
    time: f32,
    glint_only: bool,
) {
    use crate::world::StoryItem;
    if glint_only {
        let (x, y) = (at.x.round(), at.y.round());
        let bob = ((time * 1.4).sin() * 0.5).round();
        // 빛 무리는 더하기 패스(`lights::draw_world_lights`)가 그린다 — 여기서 보통 섞기로 원을 얹으면 얼룩이 된다.
        draw_pickup_mark(
            vec2(x, y + 2.0),
            vec2(x, y + bob - 3.0),
            time,
            x * 0.07,
            true,
        );
        return;
    }
    match item {
        StoryItem::Petal => draw_left_petal(at, time),
        StoryItem::Memory => draw_memory_thread(at, time),
        StoryItem::Quest(i) => draw_quest_item(i, at, time),
    }
}

/// 실의 기억(0273 A): 바닥에 놓인 흰 실 한 타래 — 끝이 옅은 보라, 숨 쉬듯 빛난다. 할매의 실이 본래 흰빛(0037)이라 흰색이 먼저.
fn draw_memory_thread(at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round());
    let breathe = 0.5 + 0.5 * (time * 1.6).sin();
    let white = Color::new(0.96, 0.94, 0.98, 1.0);
    let lilac = Color::new(0.70, 0.56, 0.86, 1.0);
    let dark = Color::new(0.20, 0.14, 0.24, 1.0);
    // 바닥 장식(버섯·풀)보다 크게(9×7) — 꽃잎처럼 "놓인 물건"으로 읽히게, 숨 쉬듯 한 점씩 떠오른다.
    let bob = ((time * 1.4).sin() * 0.5).round();
    let y = y + bob;
    // 장신구 "할매의 실"의 그림(`charms.png`)이 같은 물건이다(사장 2026-12-01 판정: 줄무늬 알은 성의 없다) — 있으면 그것을.
    if crate::art::draw_charm_art(crate::equipment::THREAD, vec2(x + 0.5, y), 1.0, WHITE) {
        if breathe > 0.85 {
            draw_rectangle(x - 2.0, y - 3.0, 1.0, 1.0, WHITE);
        }
        return;
    }
    // 둥근 실뭉치: 어두운 테두리 위에 흰 공, 감긴 줄은 비스듬히 두 가닥.
    for (dy, half) in [
        (-3.0, 2.0),
        (-2.0, 3.0),
        (-1.0, 4.0),
        (0.0, 4.0),
        (1.0, 4.0),
        (2.0, 3.0),
        (3.0, 2.0),
    ] {
        draw_rectangle(x - half, y + dy, half * 2.0 + 1.0, 1.0, dark);
    }
    for (dy, half) in [(-2.0, 2.0), (-1.0, 3.0), (0.0, 3.0), (1.0, 3.0), (2.0, 2.0)] {
        draw_rectangle(x - half, y + dy, half * 2.0 + 1.0, 1.0, white);
    }
    let line = Color::new(0.76, 0.70, 0.88, 1.0);
    for (dx, dy) in [
        (-2.0, 1.0),
        (-1.0, 0.0),
        (0.0, -1.0),
        (1.0, -2.0),
        (0.0, 2.0),
        (1.0, 1.0),
        (2.0, 0.0),
        (3.0, -1.0),
    ] {
        draw_rectangle(x + dx, y + dy, 1.0, 1.0, line);
    }
    // 풀린 끝이 보라로 흘러나온다.
    draw_rectangle(x + 4.0, y + 2.0, 1.0, 1.0, lilac);
    draw_rectangle(x + 5.0, y + 3.0, 2.0, 1.0, lilac);
    draw_rectangle(x + 7.0, y + 4.0, 2.0, 1.0, lilac);
    if breathe > 0.85 {
        draw_rectangle(x - 2.0, y - 2.0, 1.0, 1.0, WHITE);
    }
}

/// 이웃의 부탁 물건(0273 B, `quests::ALL` 번호): 어두운 테두리 위 작은 물건(실의 기억과 같은 크기 9×7), 숨 쉬듯 떠오른다.
/// 0 젖은 조약돌(물빛 반짝), 1 갈대 피리(구멍 셋), 2 꽃씨 주머니(분홍 꽃 표), 3 오래된 깍정이(비늘 무늬),
/// 4 마른 풀 다발, 5 빛나는 버섯갓, 6 민들레 솜털.
pub(crate) fn draw_quest_item(i: u8, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round());
    let breathe = 0.5 + 0.5 * (time * 1.6).sin();
    let y = y + ((time * 1.4).sin() * 0.5).round();
    // 받은 그림(`quests.png`, 사장 2026-12-01 판정: 네모 상자에 점)이 있으면 그것을.
    if crate::art::draw_quest_art(i as usize, vec2(x + 0.5, y), 1.0, WHITE) {
        return;
    }
    quest_item_shape(i, breathe > 0.6, &mut |dx, dy, w, h, c| {
        draw_rectangle(x + dx, y + dy, w, h, c)
    });
}

/// 부탁 물건의 모양(가운데 기준 점 사각형): 월드 바닥(`draw_quest_item`)과 획득 창 아이콘이 같이 쓴다.
pub(crate) fn quest_item_shape(i: u8, glint: bool, px: &mut dyn FnMut(f32, f32, f32, f32, Color)) {
    let dark = Color::new(0.20, 0.14, 0.12, 1.0);
    match i {
        0 => {
            // 젖은 조약돌: 둥근 회색 돌 + 물빛 줄 + 물방울 하나.
            for (dy, half) in [(-2.0, 2.0), (-1.0, 3.0), (0.0, 4.0), (1.0, 4.0), (2.0, 3.0)] {
                px(-half, dy, half * 2.0 + 1.0, 1.0, dark);
            }
            let stone = Color::new(0.62, 0.64, 0.70, 1.0);
            for (dy, half) in [(-1.0, 2.0), (0.0, 3.0), (1.0, 3.0)] {
                px(-half, dy, half * 2.0 + 1.0, 1.0, stone);
            }
            px(-2.0, -1.0, 2.0, 1.0, Color::new(0.78, 0.90, 1.0, 1.0));
            px(1.0, 1.0, 2.0, 1.0, Color::new(0.48, 0.50, 0.58, 1.0));
            if glint {
                px(4.0, -3.0, 1.0, 2.0, Color::new(0.60, 0.82, 1.0, 1.0));
            }
        }
        1 => {
            // 갈대 피리: 비스듬한 대롱 + 구멍 셋.
            px(-5.0, -1.0, 11.0, 4.0, dark);
            let reed = Color::new(0.86, 0.74, 0.46, 1.0);
            px(-4.0, 0.0, 9.0, 2.0, reed);
            px(-4.0, 0.0, 9.0, 1.0, Color::new(0.95, 0.86, 0.60, 1.0));
            for dx in [-2.0, 0.0, 2.0] {
                px(dx, 1.0, 1.0, 1.0, Color::new(0.40, 0.28, 0.18, 1.0));
            }
            px(4.0, -1.0, 1.0, 1.0, Color::new(0.55, 0.42, 0.25, 1.0));
        }
        2 => {
            // 꽃씨 주머니: 묶은 자루 + 분홍 꽃 표.
            px(-3.0, -3.0, 7.0, 7.0, dark);
            px(-4.0, -1.0, 9.0, 5.0, dark);
            let sack = Color::new(0.76, 0.60, 0.42, 1.0);
            px(-3.0, -1.0, 7.0, 4.0, sack);
            px(-2.0, -2.0, 5.0, 1.0, Color::new(0.62, 0.46, 0.30, 1.0));
            px(-1.0, -3.0, 3.0, 1.0, sack);
            let pink = Color::new(0.95, 0.56, 0.72, 1.0);
            px(0.0, 0.0, 1.0, 1.0, pink);
            px(-1.0, 1.0, 3.0, 1.0, pink);
            px(0.0, 2.0, 1.0, 1.0, pink);
            px(0.0, 1.0, 1.0, 1.0, Color::new(1.0, 0.90, 0.45, 1.0));
        }
        4 => {
            // 마른 풀 다발: 가운데를 묶은 노란 풀 줄기.
            px(-4.0, -3.0, 9.0, 7.0, dark);
            let straw = Color::new(0.88, 0.78, 0.45, 1.0);
            let shade = Color::new(0.70, 0.58, 0.30, 1.0);
            for dx in [-3.0, -1.0, 1.0, 3.0] {
                px(dx, -2.0, 1.0, 5.0, straw);
            }
            for dx in [-2.0, 0.0, 2.0] {
                px(dx, -2.0, 1.0, 5.0, shade);
            }
            px(-3.0, 0.0, 7.0, 1.0, Color::new(0.55, 0.38, 0.24, 1.0));
        }
        5 => {
            // 빛나는 버섯갓: 푸른빛이 도는 둥근 갓(빛 자리는 바닥 그림 쪽의 숨 쉬는 원).
            if glint {
                px(-5.0, -3.0, 11.0, 7.0, Color::new(0.55, 0.85, 1.0, 0.25));
            }
            px(-4.0, -2.0, 9.0, 4.0, dark);
            px(-3.0, -3.0, 7.0, 1.0, dark);
            let cap = Color::new(0.55, 0.82, 0.95, 1.0);
            px(-3.0, -2.0, 7.0, 3.0, cap);
            px(-2.0, -2.0, 2.0, 1.0, Color::new(0.85, 0.97, 1.0, 1.0));
            px(-1.0, 1.0, 3.0, 2.0, Color::new(0.88, 0.84, 0.74, 1.0));
        }
        6 => {
            // 민들레 솜털 한 줌: 흰 솜 공 셋 + 가는 꼭지.
            for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0)] {
                px(dx - 2.0, dy - 2.0, 5.0, 5.0, dark);
            }
            let fluff = Color::new(0.98, 0.97, 0.94, 1.0);
            for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0)] {
                px(dx - 1.0, dy - 1.0, 3.0, 3.0, fluff);
            }
            px(0.0, 2.0, 1.0, 2.0, Color::new(0.55, 0.62, 0.36, 1.0));
            if glint {
                px(1.0, -3.0, 1.0, 1.0, WHITE);
            }
        }
        _ => {
            // 오래된 깍정이: 뒤집힌 반달 + 비늘 무늬.
            for (dy, half) in [(-2.0, 4.0), (-1.0, 4.0), (0.0, 4.0), (1.0, 3.0), (2.0, 2.0)] {
                px(-half, dy, half * 2.0 + 1.0, 1.0, dark);
            }
            let cup = Color::new(0.58, 0.40, 0.24, 1.0);
            px(-3.0, -1.0, 7.0, 1.0, Color::new(0.70, 0.52, 0.32, 1.0));
            px(-3.0, 0.0, 7.0, 1.0, cup);
            px(-2.0, 1.0, 5.0, 1.0, cup);
            let scale = Color::new(0.42, 0.28, 0.16, 1.0);
            for (dx, dy) in [(-2.0, 0.0), (0.0, 0.0), (2.0, 0.0), (-1.0, 1.0), (1.0, 1.0)] {
                px(dx, dy, 1.0, 1.0, scale);
            }
            px(0.0, -3.0, 1.0, 1.0, dark);
        }
    }
}

/// 모모가 남긴 시든 꽃잎(0164): 바닥에 놓인 작은 꽃잎, 분홍빛이 조금 남아 가끔 반짝인다.
fn draw_left_petal(at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round());
    let bob = ((time * 1.4).sin() * 0.5).round();
    // 꽃밭 한가운데라 꽃과 섞였다(사장, 0198): 숨 쉬듯 밝아지는 옅은 빛 자리 위에, 둘레 꽃보다 큰 꽃잎 + 어두운
    // 테두리 — 꽃(무늬)이 아니라 "놓인 물건"으로 읽히게. 시든 빛(회분홍)보다 읽히는 것이 먼저라 조금 밝게 둔다.
    let breathe = 0.5 + 0.5 * (time * 2.0).sin();
    draw_ellipse(
        x,
        y + 1.0,
        8.0,
        4.0,
        0.0,
        Color::new(1.0, 0.90, 0.82, 0.10 + 0.14 * breathe),
    );
    draw_ellipse(
        x,
        y + 1.0,
        5.0,
        2.5,
        0.0,
        Color::new(1.0, 0.92, 0.86, 0.12 + 0.14 * breathe),
    );
    draw_ellipse(x, y + 2.0, 4.0, 1.5, 0.0, SHADOW_SOFT);
    let edge = Color::new(0.40, 0.18, 0.26, 1.0);
    let c = Color::new(0.94, 0.62, 0.72, 1.0);
    let pink = Color::new(1.0, 0.86, 0.90, 1.0);
    let y0 = y + bob;
    // 테두리(한 칸 바깥) → 몸 → 밝은 점.
    draw_rectangle(x - 3.0, y0 - 1.0, 7.0, 2.0, edge);
    draw_rectangle(x - 2.0, y0 - 2.0, 5.0, 4.0, edge);
    draw_rectangle(x - 1.0, y0 - 3.0, 3.0, 1.0, edge);
    draw_rectangle(x - 1.0, y0 + 2.0, 2.0, 1.0, edge);
    draw_rectangle(x - 2.0, y0 - 1.0, 5.0, 2.0, c);
    draw_rectangle(x - 1.0, y0 - 2.0, 3.0, 1.0, c);
    draw_rectangle(x - 1.0, y0 + 1.0, 2.0, 1.0, c);
    draw_rectangle(x, y0 - 1.0, 1.0, 1.0, pink);
    // 줍는 것 모두와 같은 "주울 수 있다" 표시(퍼지는 고리 + 반짝이는 별, 사장 판정 9).
    draw_pickup_mark(vec2(x, y + 2.0), vec2(x, y0 - 3.0), time, x * 0.07, false);
    let tw = (time * 2.3).sin();
    if tw > 0.6 {
        let a = (tw - 0.6) / 0.4;
        draw_rectangle(
            x - 4.0,
            y - 3.0,
            1.0,
            1.0,
            Color::new(1.0, 0.85, 0.9, a * 0.7),
        );
    }
}

/// 컷씬의 어둠(0159): `gloom.at` 둘레 `radius`만 밝고 바깥은 `amount`만큼 보랏빛 검정. 환경 어둠 위에 한 번 더.
pub(super) fn draw_gloom(art: &Art, w: &World, cam: Vec2) {
    let g = w.juice.gloom;
    if g.amount <= 0.0 {
        return;
    }
    let c = g.at;
    let s = g.radius * 2.0;
    let (x0, y0) = (c.x - g.radius, c.y - g.radius);
    let (l, tp) = (cam.x - 8.0, cam.y - 8.0);
    let (r, b) = (
        cam.x + crate::view::w() + 8.0,
        cam.y + crate::view::h() + 8.0,
    );
    // 보랏빛 장막을 먼저 옅게 깔고(빛 안도 조금 물든다), 그 위에 검은 어둠 마스크. 마스크 그림이 검정이라
    // 바깥 네모도 검정이어야 네모 경계가 안 보인다.
    draw_rectangle(
        l,
        tp,
        r - l,
        b - tp,
        Color::new(0.30, 0.12, 0.45, 0.22 * g.amount),
    );
    let col = Color::new(0.0, 0.0, 0.0, g.amount);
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
    draw_rectangle(l, tp, r - l, (y0 - tp).max(0.0), col);
    draw_rectangle(l, y0 + s, r - l, (b - (y0 + s)).max(0.0), col);
    draw_rectangle(l, y0, (x0 - l).max(0.0), s, col);
    draw_rectangle(x0 + s, y0, (r - (x0 + s)).max(0.0), s, col);
}

pub(super) fn draw_ambient(w: &World, cam: Vec2, glow: bool) {
    let deep = w.biome == Biome::Deep;
    if glow != deep || w.room.grid.is_none() {
        return;
    }
    if w.biome == Biome::Silk {
        draw_silk_fluff(w, cam);
        return;
    }
    if w.juice.petals && !glow {
        draw_wilted_petals(w, cam);
    }
    let (tw, th) = (rw() + 48.0, rh() + 48.0);
    let n = if deep { 18 } else { 22 };
    for i in 0..n {
        // 입자 효과 설정(0141): 그 비율만.
        if !keep_share(i as usize, w.juice.effects) {
            continue;
        }
        let (hx, hy, hs) = (hash01(i, 1), hash01(i, 2), hash01(i, 3));
        let t = w.time;
        let (drift, color, size) = match w.biome {
            // 꽃가루: 바람 따라 옆으로, 위아래로 살랑.
            Biome::Meadow => (
                vec2(6.0 + hs * 6.0, (t * (0.8 + hs) + hs * 6.0).sin() * 3.0),
                Color::new(1.0, 0.97, 0.85, 0.55),
                1.0,
            ),
            // 포자: 천천히 내리며 좌우로 흔들.
            Biome::Roots => (
                vec2((t * (0.6 + hs) + hs * 9.0).sin() * 4.0, 5.0 + hs * 4.0),
                Color::new(0.90, 0.85, 0.72, 0.45),
                1.0,
            ),
            // 흰 실 굴은 위에서 따로 그렸다(`draw_silk_fluff`).
            Biome::Silk => return,
            // 물안개: 물살 따라 옆으로 천천히, 위아래로 살짝(0275).
            Biome::Water => (
                vec2(4.0 + hs * 4.0, (t * (0.5 + hs) + hs * 7.0).sin() * 2.0),
                Color::new(0.78, 0.90, 0.96, 0.30),
                1.0,
            ),
            // 빛 알갱이: 아주 천천히 떠오른다.
            Biome::Deep => (
                vec2((t * 0.5 + hs * 7.0).sin() * 5.0, -3.0 - hs * 3.0),
                Color::new(
                    0.55,
                    0.80,
                    1.0,
                    0.35 + 0.25 * (t * 2.0 + hs * 9.0).sin().abs(),
                ),
                if hs > 0.7 { 2.0 } else { 1.0 },
            ),
        };
        // 꽃가루는 옆으로 흘러가고, 포자·빛 알갱이는 위아래로 흐른다(나머지 축은 살랑임).
        let flow = if matches!(w.biome, Biome::Meadow | Biome::Water) {
            vec2(drift.x * t, drift.y)
        } else {
            vec2(drift.x, drift.y * t)
        };
        let x = cam.x - 24.0 + (hx * tw + flow.x - cam.x).rem_euclid(tw);
        let y = cam.y - 24.0 + (hy * th + flow.y - cam.y).rem_euclid(th);
        if deep {
            // 빛 알갱이의 무리도 세 겹으로 풀어서(한 겹은 어두운 바닥에서 회색 원판으로 보였다).
            super::lights::soft_glow(vec2(x.round(), y.round()), 4.5, color, color.a * 0.22);
        }
        draw_rectangle(x.round(), y.round(), size, size, color);
    }
}

/// 토끼풀의 충격파(0165): 퍼지는 두꺼운 흰 고리 + 안쪽 옅은 빛, 다 퍼지면 옅어진다. 뻗은 실 한 가닥도 여기서.
pub(super) fn draw_waves(w: &World) {
    for wv in &w.hazards.waves {
        let r = wv.radius();
        if r <= 0.0 {
            continue;
        }
        let fade = 1.0 - ((wv.time - wv.dur) / 0.25).clamp(0.0, 1.0);
        let (x, y) = (wv.pos.x.round(), wv.pos.y.round());
        if wv.ripple {
            // 소금쟁이 물결(0275 P4): 물빛 고리 두 겹(앞이 밝고 뒤가 옅다) — 땅 위에서도 물기가 번진 것처럼.
            draw_circle_lines(x, y, r, 2.0, Color::new(0.82, 0.94, 1.0, 0.85 * fade));
            if r > 6.0 {
                draw_circle_lines(x, y, r - 5.0, 1.0, Color::new(0.55, 0.78, 0.92, 0.5 * fade));
            }
            continue;
        }
        draw_circle(x, y, r, Color::new(0.92, 0.88, 1.0, 0.10 * fade));
        draw_circle_lines(x, y, r, 3.0, Color::new(0.96, 0.94, 1.0, 0.85 * fade));
        draw_circle_lines(x, y, r - 3.0, 1.0, Color::new(0.70, 0.55, 0.95, 0.6 * fade));
    }
    if let Some((a, b, age)) = w.hazards.thread_lash {
        let k = 1.0 - (age / 0.3).clamp(0.0, 1.0);
        draw_line(
            a.x,
            a.y,
            b.x,
            b.y,
            3.0,
            Color::new(0.30, 0.15, 0.45, 0.5 * k),
        );
        draw_line(
            a.x,
            a.y,
            b.x,
            b.y,
            1.0,
            Color::new(0.96, 0.92, 1.0, 0.9 * k),
        );
    }
}

/// 아기들의 고치(0165): 흰 실에 감긴 타원, 숨 쉬듯 부풀고 분홍빛이 조금 비친다. 위에 작은 Z.
pub(super) fn draw_cocoon(c: Vec2, time: f32) {
    let (x, y) = (c.x.round(), c.y.round());
    let br = 1.0 + 0.04 * (time * 1.2 + c.x * 0.1).sin();
    draw_ellipse(x, y + 5.0, 10.0, 4.0, 0.0, SHADOW_SOFT);
    draw_ellipse(x, y, 10.0 * br, 8.0 * br, 0.0, OUTLINE);
    draw_ellipse(
        x,
        y,
        9.0 * br,
        7.0 * br,
        0.0,
        Color::new(0.90, 0.88, 0.96, 1.0),
    );
    draw_ellipse(
        x - 2.0,
        y - 2.0,
        5.0,
        3.0,
        0.0,
        Color::new(0.97, 0.95, 0.99, 1.0),
    );
    draw_ellipse(
        x + 1.0,
        y + 1.0,
        4.0,
        2.5,
        0.0,
        Color::new(0.98, 0.78, 0.84, 0.55),
    );
    for i in 0..3 {
        let ang = i as f32 * 1.1 + 0.4;
        draw_ellipse_lines(
            x + ang.cos() * 1.5,
            y + ang.sin(),
            7.5,
            4.0,
            ang * 57.3,
            1.0,
            Color::new(0.74, 0.66, 0.86, 0.8),
        );
    }
    if !shadow_pass() {
        let ph = (time * 0.7 + c.x * 0.01).fract();
        let z = vec2(x + 6.0 + ph * 3.0, y - 9.0 - ph * 6.0);
        let col = Color::new(0.95, 0.9, 1.0, 1.0 - ph);
        draw_line(z.x, z.y, z.x + 2.0, z.y, 1.0, col);
        draw_line(z.x + 2.0, z.y, z.x, z.y + 2.0, 1.0, col);
        draw_line(z.x, z.y + 2.0, z.x + 2.0, z.y + 2.0, 1.0, col);
    }
}

/// 흰 실 굴의 보풀(0165): 흰 실 보풀이 아주 천천히 떠오르며 옆으로 흔들린다.
pub(super) fn draw_silk_fluff(w: &World, cam: Vec2) {
    let (tw, th) = (rw() + 48.0, rh() + 48.0);
    let t = w.time;
    for i in 0..20u32 {
        if !keep_share(i as usize, w.juice.effects) {
            continue;
        }
        let (hx, hy, hs) = (hash01(i, 21), hash01(i, 22), hash01(i, 23));
        let flow = vec2(
            (t * (0.4 + hs * 0.5) + hs * 8.0).sin() * 5.0,
            -(2.0 + hs * 2.0) * t,
        );
        let x = (cam.x - 24.0 + (hx * tw + flow.x - cam.x).rem_euclid(tw)).round();
        let y = (cam.y - 24.0 + (hy * th + flow.y - cam.y).rem_euclid(th)).round();
        let a = 0.35 + 0.25 * (t * 1.5 + hs * 9.0).sin().abs();
        let c = Color::new(0.95, 0.92, 1.0, a);
        if hs > 0.6 {
            draw_rectangle(x - 1.0, y, 3.0, 1.0, c);
            draw_rectangle(x, y - 1.0, 1.0, 3.0, c);
        } else {
            draw_rectangle(x, y, 1.0, 1.0, c);
        }
    }
}

/// 흰 실 그물(0165): 바닥에 깔린 흰 실 — 가운데 매듭에서 뻗는 가닥 몇 개와 작은 고리. 가까우면 조금 밝다.
pub(super) fn draw_web(c: Vec2, time: f32, near: f32) {
    let seed = ((c.x * 11.0 + c.y * 7.0) as i32).rem_euclid(89) as f32;
    let (x, y) = (c.x.round(), c.y.round());
    let a = 0.55 + 0.25 * near;
    let silk = Color::new(0.94, 0.92, 0.99, a);
    let dim = Color::new(0.70, 0.64, 0.82, a * 0.7);
    draw_ellipse(
        x,
        y + 1.0,
        t::WEB_R + 1.0,
        (t::WEB_R + 1.0) * 0.6,
        0.0,
        Color::new(0.80, 0.74, 0.92, 0.12 + 0.08 * near),
    );
    // 부술 수 있다는 약속(0205)을 실 그물에도(0346 설문 3차 "이걸 부셔야 하는지 잘 인지되지 않음"): 부술 것과 같은 십자 반짝.
    // 바닥에 구운 옅은 실 그물 무늬(`terrain::WEB_FLOOR_*`)는 반짝이지 않는다 — 걸리는 것과 무늬가 갈린다. 반짝은 그물 위에.
    // 받은 그림(`den.png`, 사장 2026-12-01 판정: 흐린 원판에 Y자)이 있으면 실 그물은 그것으로 — 바닥에 깔린 것이라 조금 비친다.
    if crate::art::draw_den_art(
        crate::art::DEN_WEB,
        vec2(
            x,
            y + (crate::art::DEN_H[crate::art::DEN_WEB as usize] / 2.0).floor(),
        ),
        Color::new(1.0, 1.0, 1.0, 0.70 + 0.25 * near),
    ) {
        super::props::break_glint(c, vec2(x - 3.0, y - 4.0), time);
        return;
    }
    for i in 0..6 {
        let ang = i as f32 * 1.05 + seed * 0.1 + (time * 0.7 + i as f32).sin() * 0.05;
        let len = t::WEB_R - 1.0 + ((seed + i as f32 * 5.0) % 3.0);
        let (ex, ey) = (x + ang.cos() * len, y + ang.sin() * len * 0.6);
        draw_line(x, y, ex, ey, 1.0, if i % 2 == 0 { silk } else { dim });
        draw_rectangle(ex.round(), ey.round(), 1.0, 1.0, silk);
    }
    draw_ellipse_lines(x, y, 5.0, 3.0, 0.0, 1.0, dim);
    draw_circle(x, y, 1.5, silk);
    super::props::break_glint(c, vec2(x - 3.0, y - 4.0), time);
}

/// 물이 들고 나는 곳(0275): 물줄기 끝 너머가 벽이면 벽 틈에서 솟는 물(물보라 줄), 바닥이면 그냥 둥글게 닫힌다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StreamEnd {
    /// 물줄기가 이어진다(끝이 아니다).
    Open,
    /// 끝 너머가 벽.
    Wall,
    /// 끝 너머가 바닥.
    Floor,
}

/// 물살 칸 하나(0275). 물 바닥·물가는 지형 굽기(`terrain::water_px`)가 그리고, 여기서는 움직이는 것만:
/// 흐르는 쪽으로 미끄러지는 옅은 물결 줄 둘, 드문 반짝임, 물줄기 끝(`back` 들어오는 곳·`front` 나가는 곳).
/// `baked`가 아니면(격자 없는 아레나) 물빛 바닥도 여기서 칠한다.
pub(super) fn draw_stream(
    c: Vec2,
    dir: Vec2,
    time: f32,
    back: StreamEnd,
    front: StreamEnd,
    baked: bool,
) {
    let (x0, y0) = ((c.x - 8.0).round(), (c.y - 8.0).round());
    if !baked {
        draw_rectangle(x0, y0, 16.0, 16.0, Color::new(0.18, 0.40, 0.48, 0.9));
    }
    // 칸 안 좌표: u = 흐르는 쪽(0..16), v = 가로지르는 쪽(0..16). 가로 물줄기면 (x, y), 세로면 (y, x).
    let horiz = dir.x != 0.0;
    let s = if horiz {
        dir.x.signum()
    } else {
        dir.y.signum()
    };
    let world_u = if horiz { c.x } else { c.y };
    let put = |u: f32, v: f32, lu: f32, lv: f32, col: Color| {
        let (x, y, w, h) = if horiz {
            (u, v, lu, lv)
        } else {
            (v, u, lv, lu)
        };
        draw_rectangle(
            (x0 + x).round(),
            (y0 + y).round(),
            w.round().max(1.0),
            h.round().max(1.0),
            col,
        );
    };
    let seed = ((c.x * 7.0 + c.y * 13.0) as i32).rem_euclid(97) as f32;
    // 물결 줄 셋(0275, "방향을 알 수 있어?" → 뚜렷하게): 머리 2px는 밝고 꼬리 5px는 옅게 — 머리가 흐르는 쪽.
    let head_c = Color::new(0.80, 0.94, 0.98, 0.85);
    let tail_c = Color::new(0.62, 0.84, 0.92, 0.45);
    for i in 0..3 {
        let v = if horiz {
            5.0 + i as f32 * 3.5
        } else {
            3.0 + i as f32 * 4.5
        } + (seed + i as f32 * 3.0) % 2.0;
        let ph = (world_u * s + time * t::STREAM_PUSH * 0.9 + seed * 3.0 + i as f32 * 6.0)
            .rem_euclid(16.0);
        let head = if s >= 0.0 { ph } else { 16.0 - ph };
        for k in 0..7 {
            let u = head - s * k as f32;
            if (1.0..15.0).contains(&u) {
                put(u, v, 1.0, 1.0, if k < 2 { head_c } else { tail_c });
            }
        }
    }
    // 떠내려가는 것: 잎(갈색·초록)·거품 조각이 미는 빠르기 그대로 흘러간다. 자리는 월드 좌표의 격자라 칸을 넘어 이어진다.
    let world_v = if horiz { c.y } else { c.x };
    for lane in 0..2 {
        let v = 4.0 + lane as f32 * 7.0;
        let lane_seed = ((world_v + v) * 0.37).floor().rem_euclid(13.0);
        let spacing = 34.0 + lane_seed * 3.0;
        let off = lane_seed * 11.0 + time * t::STREAM_PUSH * s;
        let lo = world_u - 8.0;
        let n0 = ((lo - off) / spacing).ceil() as i32;
        let mut n = n0;
        loop {
            let pu = off + n as f32 * spacing;
            if pu >= lo + 16.0 {
                break;
            }
            let u = pu - lo;
            let bob = ((time * 3.0 + n as f32 * 1.3).sin() * 0.8).round();
            let kind = (n + lane * 7 + lane_seed as i32).rem_euclid(3);
            match kind {
                0 => {
                    put(u, v + bob, 2.0, 1.0, Color::new(0.52, 0.40, 0.22, 0.95));
                    put(
                        u + s,
                        v + bob - 1.0,
                        1.0,
                        1.0,
                        Color::new(0.62, 0.50, 0.28, 0.95),
                    );
                }
                1 => {
                    put(u, v + bob, 2.0, 1.0, Color::new(0.34, 0.56, 0.32, 0.95));
                    put(
                        u - s,
                        v + bob + 1.0,
                        1.0,
                        1.0,
                        Color::new(0.28, 0.46, 0.26, 0.95),
                    );
                }
                _ => {
                    put(u, v + bob, 1.0, 1.0, Color::new(0.92, 0.98, 1.0, 0.9));
                    put(u - s, v + bob, 1.0, 1.0, Color::new(0.80, 0.92, 0.96, 0.6));
                }
            }
            n += 1;
        }
    }
    // 물 밖으로 솟은 작은 돌(칸의 ¼쯤, 물줄기 끝 칸은 빼고): 위쪽에 부딪는 물거품, 아래쪽으로 V자로 갈라지는 물결.
    let stone = (seed as i32 % 4 == 0) && back == StreamEnd::Open && front == StreamEnd::Open;
    if stone {
        let (su, sv) = (8.0, 6.0 + seed % 3.0);
        put(
            su - 1.0,
            sv - 1.0,
            3.0,
            3.0,
            Color::new(0.20, 0.24, 0.30, 1.0),
        );
        put(
            su - 1.0,
            sv - 1.0,
            2.0,
            1.0,
            Color::new(0.46, 0.52, 0.60, 1.0),
        );
        let foam = Color::new(0.90, 0.97, 1.0, 0.9);
        let up = su - s * 2.0;
        put(up, sv - 1.0, 1.0, 3.0, foam);
        put(
            up - s,
            sv - 2.0 + f32::from(u8::from((time * 7.0 + seed).sin() > 0.0)),
            1.0,
            1.0,
            foam,
        );
        for k in 1..6 {
            let a = 0.75 * (1.0 - k as f32 / 6.0);
            let wake = Color::new(0.80, 0.94, 0.98, a);
            let u = su + s * (1.0 + k as f32);
            let spread = (k as f32 * 0.6).round() + 1.0;
            put(u, sv - spread, 1.0, 1.0, wake);
            put(u, sv + 1.0 + spread, 1.0, 1.0, wake);
        }
    }
    // 반짝임(✦): 칸마다 가끔 한 번.
    let tw = (time * 1.3 + seed * 0.37).rem_euclid(3.0);
    if tw < 0.35 {
        let (gx, gy) = (
            x0 + 3.0 + (seed * 5.0) % 10.0,
            y0 + 7.0 + (seed * 3.0) % 6.0,
        );
        let a = 0.9 * (1.0 - (tw / 0.35 - 0.5).abs() * 2.0);
        let g = Color::new(0.92, 0.98, 1.0, a);
        draw_rectangle(gx, gy, 1.0, 1.0, g);
        if a > 0.5 {
            draw_rectangle(gx - 1.0, gy, 3.0, 1.0, Color::new(0.92, 0.98, 1.0, a * 0.5));
            draw_rectangle(gx, gy - 1.0, 1.0, 3.0, Color::new(0.92, 0.98, 1.0, a * 0.5));
        }
    }
    // 끝 너머가 벽이면 벽 틈에서 솟는/드는 물: 물가를 따라 흔들리는 물보라 줄. 바닥이면 그리지 않는다.
    let foam = Color::new(0.86, 0.95, 0.98, 0.85);
    let dim = Color::new(0.7, 0.86, 0.92, 0.6);
    // 흐름이 바닥 물가에 닿는 끝(아래쪽): 부딪혀 쌓이는 물거품 띠가 들썩인다.
    if front == StreamEnd::Floor {
        let eu = if s > 0.0 { 13.0 } else { 2.0 };
        for j in 0..5 {
            let v = 2.0 + j as f32 * 3.0;
            let lift = ((time * 5.0 + j as f32 * 1.9 + seed).sin() * 1.0).round();
            put(eu + s * lift.abs(), v, 1.0, 2.0, foam);
            put(eu - s, v + 1.0, 1.0, 1.0, dim);
        }
    }
    for (end, side) in [(back, -s), (front, s)] {
        if end != StreamEnd::Wall {
            continue;
        }
        let eu = if side > 0.0 { 15.0 } else { 0.0 };
        for j in 0..4 {
            let v = 3.0 + j as f32 * 3.0;
            let off = ((time * 6.0 + j as f32 * 1.7 + seed).sin()).round().abs();
            put(eu - side * off, v, 1.0, 2.0, foam);
            put(eu - side * (1.0 + off), v + 1.0, 1.0, 1.0, dim);
        }
    }
}

/// 고인 웅덩이 한 칸(0275): 물은 지형에 구워 있고, 여기서는 가끔 반짝임과 천천히 퍼지는 물결 고리 하나(물방울이 떨어진 듯).
pub(super) fn draw_pool_glint(c: Vec2, time: f32, baked: bool) {
    let (x0, y0) = ((c.x - 8.0).round(), (c.y - 8.0).round());
    if !baked {
        draw_rectangle(x0, y0, 16.0, 16.0, Color::new(0.18, 0.40, 0.48, 0.9));
    }
    let seed = ((c.x * 5.0 + c.y * 11.0) as i32).rem_euclid(89) as f32;
    let tw = (time * 0.9 + seed * 0.29).rem_euclid(4.0);
    if tw < 1.2 {
        let k = tw / 1.2;
        let (cx, cy) = (x0 + 5.0 + (seed * 7.0) % 6.0, y0 + 7.0 + (seed * 3.0) % 4.0);
        draw_ellipse_lines(
            cx,
            cy,
            1.0 + 4.0 * k,
            0.6 + 2.4 * k,
            0.0,
            1.0,
            Color::new(0.75, 0.9, 0.95, 0.5 * (1.0 - k)),
        );
    }
    let g = (time * 1.1 + seed * 0.41).rem_euclid(3.5);
    if g < 0.3 {
        let a = 0.9 * (1.0 - (g / 0.3 - 0.5).abs() * 2.0);
        draw_rectangle(
            x0 + 3.0 + (seed * 3.0) % 9.0,
            y0 + 6.0 + (seed * 5.0) % 5.0,
            1.0,
            1.0,
            Color::new(0.92, 0.98, 1.0, a),
        );
    }
}

/// 시든 꽃잎(0159): 모모가 지키는 굴에서 방마다 떠도는 복선. 마을 빈 자리의 시든 꽃잎과 같은 색.
/// 옆으로 흘러가며 위아래로 팔랑이고, 흔들림에 따라 가로·세로로 바뀐다.
pub(super) fn draw_wilted_petals(w: &World, cam: Vec2) {
    let (tw, th) = (rw() + 48.0, rh() + 48.0);
    let t = w.time;
    let c = Color::new(0.74, 0.56, 0.60, 0.9);
    for i in 0..9u32 {
        if !keep_share(i as usize, w.juice.effects) {
            continue;
        }
        let (hx, hy, hs) = (hash01(i, 11), hash01(i, 12), hash01(i, 13));
        let ph = t * (1.6 + hs) + hs * 7.0;
        let flow = vec2(t * (7.0 + hs * 5.0), ph.sin() * 4.0 + t * 2.0);
        let x = (cam.x - 24.0 + (hx * tw + flow.x - cam.x).rem_euclid(tw)).round();
        let y = (cam.y - 24.0 + (hy * th + flow.y - cam.y).rem_euclid(th)).round();
        if ph.cos() > 0.0 {
            draw_rectangle(x - 1.0, y, 3.0, 1.0, c);
            draw_rectangle(x, y - 1.0, 1.0, 1.0, c);
        } else {
            draw_rectangle(x, y - 1.0, 1.0, 3.0, c);
            draw_rectangle(x - 1.0, y, 1.0, 1.0, c);
        }
    }
}

/// 도토가 묻은 도토리(0052): 흙 둔덕 + 삐죽 나온 갓. 터질 둘레를 고리로 보이고, 고리가 좁혀 오다 끝에선 깜박인다.
pub(super) fn draw_mine(m: &world::Mine, time: f32) {
    draw_buried_at(m.pos, m.time, m.fuse, t::DOTO_MINE_RADIUS, false, time);
}

/// 플레이어 도토가 묻은 도토리(0195): 같은 그림, 고리는 따뜻한 금빛(적의 붉은 것과 다르다 — 내 것은 안 아프다).
pub(super) fn draw_buried(b: &world::toss::Buried, time: f32) {
    if b.kind == crate::combat::StrikeKind::Emerge {
        // 여진(0267): 도토리 없이 땅에 번지는 금 — 닫히는 고리가 다 닫히면 울린다.
        let k = (b.time / b.fuse.max(0.01)).clamp(0.0, 1.0);
        let c = Color::new(0.86, 0.70, 0.46, 0.25 + 0.4 * k);
        let (x, y) = (b.pos.x.round(), b.pos.y.round());
        draw_circle_lines(x, y, b.radius, 1.0, c);
        draw_circle_lines(x, y, (b.radius * (1.0 - k)).max(2.0), 1.0, c);
        return;
    }
    draw_buried_at(b.pos, b.time, b.fuse, b.radius, true, time);
}

fn draw_buried_at(pos: Vec2, age: f32, fuse: f32, r: f32, ours: bool, time: f32) {
    let k = (age / fuse.max(0.01)).clamp(0.0, 1.0);
    let (x, y) = (pos.x.round(), pos.y.round());
    let late = k > 0.7 && ((time * 16.0) as i32) % 2 == 0;
    let c = match (ours, late) {
        (false, true) => Color::new(1.0, 0.85, 0.4, 0.85),
        (false, false) => Color::new(1.0, 0.55, 0.4, 0.3 + 0.4 * k),
        (true, true) => Color::new(1.0, 0.95, 0.7, 0.8),
        (true, false) => Color::new(0.95, 0.78, 0.42, 0.25 + 0.35 * k),
    };
    draw_circle_lines(x, y, r, 1.0, c);
    draw_circle_lines(x, y, (r * (1.0 - k)).max(2.0), 1.0, c);
    let swell = (k * 2.0).round();
    let shake = if k > 0.5 && ((time * 40.0) as i32) % 2 == 0 {
        1.0
    } else {
        0.0
    };
    // 받은 그림(`den.png`, 사장 2026-12-01 판정: 어두운 뾰족 덩어리)이 있으면 흙 둔덕 + 삐죽 나온 도토리를 그것으로 — 터질 때가
    // 가까우면 좌우로 떨고 한 점 솟는다.
    if crate::art::draw_den_art(
        crate::art::DEN_MINE,
        vec2(x + shake, y + 4.0 - swell.min(1.0)),
        WHITE,
    ) {
        return;
    }
    draw_ellipse(x, y + 1.0, 5.0 + swell, 2.5, 0.0, OUTLINE);
    draw_ellipse(x, y, 4.0 + swell, 2.0, 0.0, world::DIRT);
    // 갓(도토리 머리)
    draw_rectangle(
        x - 2.0 + shake,
        y - 2.0 - swell,
        4.0,
        2.0,
        Color::new(0.42, 0.28, 0.18, 1.0),
    );
    draw_rectangle(
        x + shake,
        y - 3.0 - swell,
        1.0,
        1.0,
        Color::new(0.42, 0.28, 0.18, 1.0),
    );
}

/// 공격 예고(0183 → 0184 → 0185 → 0186): 맞을 자리를 **면**으로. 면 전체는 옅게(`TeleInk::base_a`) 깔리고, 테두리(`TELE_RING`
/// 폭의 띠)와 그 안에서 자라는 채움은 **같은 색·같은 투명도**(`TeleInk::a`)라 채움이 테두리 안쪽에 닿으면 한 덩어리가 된다 —
/// **그 순간이 공격**. 원은 가운데부터 바깥으로, 띠는 끝까지 깔린 가운데 줄에서 양옆으로 폭이 넓어진다(0185).
/// 테두리와 채움은 겹쳐 그리지 않는다(반투명이 겹치면 그 자리만 진해져 다른 색으로 보인다, 0186): 테두리는 겹치지 않는
/// 삼각형으로 짓고, 채움은 테두리 안쪽까지만. 어두운 밑띠도 뺐다 — 그게 "외곽선"으로 읽혀 채움과 색이 달라 보였다(사장, 0186).
/// 색은 붉은 계열 하나(0187). 못 받아치는 것(둘레)은 가운데 X(0160, X만 어두운 같은 색).
/// 투명도는 은은하게(0192 → 0196). 밝은 바닥(들판·뿌리)에서만 짙은 빨강으로 바꾼다(0197): 밝은 빨강을 얹으면 풀밭과
/// 밝기가 같아져 흑백·색약 화면에서 사라졌다(대비 1.03~1.10). 짙은 빨강은 바닥을 살짝 어둡게 해 1.26~1.40.
/// 어두운 바닥(심층·흰 실 굴)은 원래 빨강 그대로 — 이미 1.4쯤이고, 더 밝은 분홍은 색 차이(ΔE)가 반으로 줄어 더 흐렸다.
///
/// 테두리만 진하게(0326, 사장 2026-12-03 "바닥 색깔에 따라 공격예고가 잘 안보임"): 같은 투명도(0186)의 0.14는 풀밭에서
/// 짙은 빨강이 풀색과 섞여 갈색이 되어 **그림자처럼** 읽혔다(KB 도트 노트 "반투명 섞기는 올리브색"). 면을 진하게 하면
/// "너무 찐하다"(2026-12-01)로 돌아가니, 넓은 면은 옅은 그대로 두고 **1px 테두리**만 `edge_a`로 — 가는 선은 덮는 넓이가 작아
/// 은은하면서도 어느 바닥에서나 모양이 선다(그림자에는 선이 없다). 채움은 테두리와 겹치지 않는 것(0186)은 그대로이고,
/// 다 찬 순간이 "한 덩어리"가 되는 타이머 노릇은 내려놓는다 — "언제"는 몸의 번쩍(`STRIKE_CUE_LEAD`)이 맡는다(KB 적 공격의 박자).
#[derive(Clone, Copy)]
pub(super) struct TeleInk {
    pub rgb: (f32, f32, f32),
    /// 1px 테두리(0326).
    pub edge_a: f32,
    /// 다 찬 채움.
    pub a: f32,
    /// 빈 안쪽.
    pub base_a: f32,
    /// 가운데 X(0160).
    pub mark_a: f32,
}
/// 밝은 바닥: 짙은 빨강.
/// 진하기(0310 뒤, 사장 2026-12-01 "공격 예고가 너무 찐해 — 뚜렷하게 보이면 안 되고 안내의 뜻이니 투명도가 있었으면"):
/// 0.25 → 0.14, 가운데 X 0.5 → 0.3. 설정 기본값(50%)에서 0.18 → 0.10. 풀밭에서 다 찬 띠가 짙은 그늘 띠로 보였다.
/// 더 또렷하게 보고 싶은 사람은 설정 "공격 예고"를 올린다(100%면 0.20 — 전의 기본값보다 조금 진하다).
pub(super) const TELE_INK_SHADE: TeleInk = TeleInk {
    rgb: (0.55, 0.10, 0.12),
    edge_a: 0.55,
    a: 0.14,
    base_a: 0.02,
    mark_a: 0.3,
};
/// 어두운 바닥: 원래 빨강(0196, 안내 그림의 어두운 판에도).
pub(super) const TELE_INK_GLOW: TeleInk = TeleInk {
    rgb: (1.0, 0.32, 0.36),
    edge_a: 0.5,
    a: 0.14,
    base_a: 0.02,
    mark_a: 0.3,
};
thread_local! {
    /// 이번 그리기의 잉크. 안내 그림은 원래 빨강(`TELE_INK_GLOW`), 월드의 예고는 `draw_telegraphs` 동안 그 자리 바닥의
    /// 보색(`TELE_FLOOR` — 띠·원판을 그릴 때마다 가운데 바닥에서 다시 고른다).
    static TELE_INK: std::cell::Cell<TeleInk> = const { std::cell::Cell::new(TELE_INK_GLOW) };
    /// 월드 예고를 그리는 동안: (바닥색 지도 — 격자 없는 방은 없음, 지대 대표색, 설정 진하기).
    static TELE_FLOOR: std::cell::RefCell<Option<TeleFloor>> = const { std::cell::RefCell::new(None) };
}
struct TeleFloor {
    map: Option<std::rc::Rc<crate::terrain::FloorMap>>,
    mean: Color,
    tells: f32,
}

/// 보색 잉크의 채도와 고를 밝기(HSL). 밝기는 이 가운데 테두리가 바닥과 밝기 대비가 가장 큰 것 — 흑백·색약에서도 남게(0150).
/// 0.4 아래는 그림자처럼 읽혔고(0326), 0.7 위는 흰빛에 가까워 색이 바랜다.
const TELE_INK_SAT: f32 = 0.85;
const TELE_INK_LIGHT: [f32; 7] = [0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.70];
/// 보색 잉크의 1px 테두리·채움(설정 진하기를 곱하기 전, 기본 50% = 5/7배). 테두리 1.0은 "외곽선 보색도 너무 진하니
/// 투명도 필요"(사장 2026-12-03) → 0.6, 채움은 "채우는 색도 투명도가 있는 보색으로" → 0.2. 보색을 옅게 얹으면 바닥과
/// 섞여 채도가 빠진다(보색 혼합은 회색 쪽) — 그만큼 은은하다.
const TELE_EDGE_A: f32 = 0.7;
const TELE_FILL_A: f32 = 0.25;

/// 바닥색 → 잉크(0327, 사장 2026-12-03 "문제는 색깔 자체. 그릴때 보색으로 그릴수있나? 바닥색과 계산해서"): 색상은 바닥의
/// 반대편(HSL 색상 + ½), 채도 `TELE_INK_SAT`, 밝기는 `TELE_INK_LIGHT` 가운데 `edge_a`로 얹은 테두리가 바닥과 WCAG 밝기
/// 대비가 가장 큰 것. 넓은 면(채움·바탕)은 0326의 옅은 투명도 그대로 — 진하게 하면 "너무 찐하다"(2026-12-01).
pub(super) fn tele_ink_on(floor: Color, edge_a: f32) -> TeleInk {
    let (h, _, _) = macroquad::color::rgb_to_hsl(floor);
    let hue = (h + 0.5).fract();
    let mut best = (0.0, Color::new(1.0, 0.32, 0.36, 1.0));
    for l in TELE_INK_LIGHT {
        let ink = macroquad::color::hsl_to_rgb(hue, TELE_INK_SAT, l);
        let over = Color::new(
            ink.r * edge_a + floor.r * (1.0 - edge_a),
            ink.g * edge_a + floor.g * (1.0 - edge_a),
            ink.b * edge_a + floor.b * (1.0 - edge_a),
            1.0,
        );
        let c = contrast(over, floor);
        if c > best.0 {
            best = (c, ink);
        }
    }
    TeleInk {
        rgb: (best.1.r, best.1.g, best.1.b),
        edge_a,
        a: TELE_FILL_A,
        ..TELE_INK_SHADE
    }
}

/// WCAG 밝기 대비(1~21).
fn contrast(a: Color, b: Color) -> f32 {
    let lin = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let y = |c: Color| 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
    let (ya, yb) = (y(a), y(b));
    (ya.max(yb) + 0.05) / (ya.min(yb) + 0.05)
}

/// 월드 예고를 그리는 중이면 `at`의 바닥으로 잉크를 다시 고른다(띠·원판마다 — 한 방 안에서도 풀밭·흙길이 다르다).
fn retint(at: Vec2) {
    TELE_FLOOR.with(|f| {
        let f = f.borrow();
        let Some(f) = f.as_ref() else {
            return;
        };
        let floor = f.map.as_ref().map_or(f.mean, |m| m.at(at));
        let k = f.tells;
        let mut ink = tele_ink_on(floor, (TELE_EDGE_A * k).min(0.95));
        ink.a *= k;
        ink.base_a *= k;
        ink.mark_a *= k;
        TELE_INK.with(|c| c.set(ink));
    });
}

/// 테두리 띠의 폭(px). 2 → 1(0326): 진한 선은 가늘게.
const TELE_RING: f32 = 1.0;
const TELE_MARK_SHADE: f32 = 0.42;

/// 테두리·채움·바탕의 색(0326: 테두리만 진하다).
fn tele_colors() -> (Color, Color, Color) {
    let ink = TELE_INK.with(|c| c.get());
    let c = |a| Color::new(ink.rgb.0, ink.rgb.1, ink.rgb.2, a);
    (c(ink.edge_a), c(ink.a), c(ink.base_a))
}

/// 띠의 바깥 둘레(뒤 왼쪽 → 앞 왼쪽 → 화살촉 → 앞 오른쪽 → 뒤 오른쪽). 반폭 `half`, 뒤끝을 `back`만큼 앞으로,
/// 화살촉 끝을 `nose`만큼 뒤로 당길 수 있다(안쪽 둘레용).
fn lane_outline(a: Vec2, b: Vec2, half: f32, tip_len: f32, back: f32, nose: f32) -> [Vec2; 5] {
    let dir = (b - a).normalize_or(vec2(1.0, 0.0));
    let side = vec2(-dir.y, dir.x) * half;
    let a = a + dir * back;
    let tip = b + dir * (tip_len - nose);
    [a + side, b + side, tip, b - side, a - side]
}

/// 볼록 다각형을 부채꼴 삼각형으로(겹침 없음).
fn fill_poly(p: &[Vec2], col: Color) {
    for i in 1..p.len() - 1 {
        draw_triangle(p[0], p[i], p[i + 1], col);
    }
}

/// 바깥 둘레 `o`와 안쪽 둘레 `n` 사이(닫힌 띠)를 겹치지 않는 사각형으로.
fn fill_ring(o: &[Vec2], n: &[Vec2], col: Color) {
    let m = o.len();
    for i in 0..m {
        let j = (i + 1) % m;
        draw_triangle(o[i], o[j], n[j], col);
        draw_triangle(o[i], n[j], n[i], col);
    }
}

/// 곧게 오는 공격의 면(0183 → 0186): `a`에서 `b`까지 반폭 `half`의 띠 + 끝의 화살촉. 채움은 끝까지 깔린 가운데 줄에서
/// 양옆으로 폭이 넓어져 테두리 안쪽에 닿으면(테두리와 한 덩어리) 공격. 돌진 띠·던지기·혀·실 가닥·할매 당기기.
pub(super) fn draw_tele_lane(a: Vec2, b: Vec2, half: f32, k: f32) {
    retint((a + b) * 0.5);
    let (edge, fill, base) = tele_colors();
    let tip_len = half + 2.0;
    let ring = TELE_RING.min(half * 0.5);
    // 화살촉 비스듬한 변을 `ring`만큼 들이려면 끝점을 축 방향으로 ring / sin(반각)만큼 당긴다.
    let nose = ring * (half * half + tip_len * tip_len).sqrt() / half;
    let outer = lane_outline(a, b, half, tip_len, 0.0, 0.0);
    let inner_half = half - ring;
    let inner = lane_outline(a, b, inner_half, tip_len - ring, ring, nose - ring);
    fill_poly(&outer, base);
    fill_ring(&outer, &inner, edge);
    let w = inner_half * k.clamp(0.0, 1.0);
    if w > 0.25 {
        fill_poly(
            &lane_outline(a, b, w, tip_len - ring, ring, nose - ring),
            fill,
        );
    }
}

/// 원 둘레 점(바깥·안쪽 띠를 같은 각도로 나눠 겹치지 않게).
fn circle_pts(at: Vec2, r: f32, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            at + vec2(t.cos(), t.sin()) * r
        })
        .collect()
}

/// 둘레 공격의 면(0183 → 0186): 반지름 `r` 원 + 테두리 + 가운데 X(못 받아친다). 테두리와 같은 색의 원이 가운데부터 자라
/// 테두리 안쪽에 닿으면 공격. 내려앉기·포자·발 구르기·떨어지는 돌.
pub(super) fn draw_tele_disk(at: Vec2, r: f32, k: f32) {
    retint(at);
    let (edge, fill, base) = tele_colors();
    let n = ((r * 3.0) as usize).clamp(24, 96);
    let outer = circle_pts(at, r, n);
    let inner_r = (r - TELE_RING).max(0.5);
    let inner = circle_pts(at, inner_r, n);
    fill_poly(&outer, base);
    fill_ring(&outer, &inner, edge);
    let g = inner_r * k.clamp(0.0, 1.0);
    if g > 0.5 {
        if k >= 1.0 {
            fill_poly(&inner, fill);
        } else {
            fill_poly(&circle_pts(at, g, n), fill);
        }
    }
    draw_no_parry_mark(at, edge);
}

/// 못 튕겨내는 둘레 공격의 X(0160): 가운데, 테두리와 같은 색의 어두운 톤 2px(점을 겹치지 않게 한 번씩).
pub(super) fn draw_no_parry_mark(at: Vec2, edge: Color) {
    let (x, y) = (at.x.round() as i32, at.y.round() as i32);
    let k = TELE_MARK_SHADE;
    let mark_a = TELE_INK.with(|c| c.get()).mark_a;
    let col = Color::new(edge.r * k, edge.g * k, edge.b * k, mark_a);
    let mut pts: Vec<(i32, i32)> = Vec::with_capacity(40);
    for d in -4..=4 {
        for (px, py) in [(d, d), (d + 1, d), (d, -d), (d + 1, -d)] {
            if !pts.contains(&(px, py)) {
                pts.push((px, py));
            }
        }
    }
    for (px, py) in pts {
        draw_rectangle((x + px) as f32, (y + py) as f32, 1.0, 1.0, col);
    }
}

/// 던지기·혀·실 가닥의 띠(0183): 적 앞에서 `reach`까지(벽에서 끊김), 탄 폭만큼. 받아칠 수 있다(띠 모양).
fn draw_aim_lane(w: &World, pos: Vec2, facing: Vec2, radius: f32, reach: f32, k: f32) {
    let dir = facing.normalize_or(vec2(1.0, 0.0));
    let start = pos + dir * (radius + 2.0);
    let len = w.room.ray_len(start, dir, t::PROJECTILE_RADIUS, reach);
    draw_tele_lane(start, start + dir * len, t::PROJECTILE_RADIUS + 1.5, k);
}

/// 공격 예고(바닥, 적·플레이어보다 먼저 그린다): 맞을 자리를 면으로, 안쪽이 진해져 테두리와 같아지는 순간 공격(0183).
/// - 돌격형(떨기): 돌진할 길(몸 폭 × 돌진 거리, 벽에서 끊김). 방향은 지금 보는 쪽(떨기 끝에 굳는다).
/// - 던지기(조준)·혀·실 가닥: 날아갈 길의 좁은 띠.
/// - 뛰기(웅크림·체공)·포자·발 구르기·돌: 내려앉을·덮을 자리의 원, 체공 중엔 가득.
pub(super) fn draw_telegraphs(
    w: &World,
    alpha: f32,
    floor: Option<std::rc::Rc<crate::terrain::FloorMap>>,
) {
    use crate::species::Behavior;
    // 잉크는 띠·원판마다 그 자리 바닥의 보색(`retint`, 0327). 진하기 설정(0198)은 투명도·X에 곱한다.
    TELE_FLOOR.with(|f| {
        *f.borrow_mut() = Some(TeleFloor {
            map: floor,
            mean: crate::terrain::floor_mean(w.biome),
            tells: w.juice.tells.clamp(0.1, 1.6),
        })
    });
    // 무너지는 천장(0147): 떨어질 자리에 그림자가 커지고, 원 안쪽이 진해진다.
    for r in &w.hazards.rocks {
        let k = crate::enemy::tele_progress(r.time, t::ROCK_FALL);
        let rad = t::ROCK_R;
        draw_ellipse(
            r.pos.x,
            r.pos.y,
            rad * (0.35 + 0.65 * k),
            rad * (0.35 + 0.65 * k) * 0.7,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.18 + 0.27 * k),
        );
        draw_tele_disk(r.pos, rad, k);
    }
    // 섬의 솟는 구멍의 물기둥(0366): 둘레가 차오르면 솟는다 — 원판 + X(피한다, 0187).
    if let Some(sp) = w.seeps.as_ref() {
        for h in &sp.holes {
            if let Some(k) = h.tele() {
                draw_tele_disk(h.at, t::SEEP_GUSH_R, k);
            }
        }
    }
    // 떠내려가는 배의 통나무(T4, 0365): 흐르는 쪽(동) 뱃전에서 서쪽 끝까지 띠가 차고(띠 = 받아침, 0187), 굴러오는 동안은
    // 남은 길만 다 찬 띠로 — 몸은 그 위에(배우보다 먼저 그려진다, 낮은 것).
    if let Some(d) = w.drift.as_ref() {
        let (left, right) = (d.deck.0.x + 2.0, d.deck.1.x - 2.0);
        for l in &d.logs {
            if l.rolling() {
                if l.x - t::LOG_HALF_LEN > left + 8.0 {
                    draw_tele_lane(
                        vec2(l.x - t::LOG_HALF_LEN, l.y),
                        vec2(left, l.y),
                        t::LOG_HALF_THICK + 1.0,
                        1.0,
                    );
                }
                super::wild::draw_log(vec2(l.x, l.y), w.time * t::LOG_SPEED / 3.0);
            } else {
                draw_tele_lane(
                    vec2(right, l.y),
                    vec2(left, l.y),
                    t::LOG_HALF_THICK + 1.0,
                    l.tele(),
                );
            }
        }
    }
    // 오르는 바구니의 곁가지(T4, 0411): 바구니 위끝에서 아래끝까지 세로 띠가 차고(띠 = 받아침 — 위를 보고 친다), 쓸고
    // 내려오는 동안은 남은 길만 다 찬 띠로 — 몸(잎 달린 가지)은 그 위에.
    if let Some(l) = w.lift.as_ref() {
        let (top, bottom) = (l.deck.0.y + 2.0, l.deck.1.y - 2.0);
        for g in &l.twigs {
            if g.sweeping() {
                if g.y + t::TWIG_HALF_H < bottom - 8.0 {
                    draw_tele_lane(
                        vec2(g.x, g.y + t::TWIG_HALF_H),
                        vec2(g.x, bottom),
                        t::TWIG_HALF_W + 1.0,
                        1.0,
                    );
                }
            } else {
                draw_tele_lane(
                    vec2(g.x, top),
                    vec2(g.x, bottom),
                    t::TWIG_HALF_W + 1.0,
                    g.tele(),
                );
            }
            super::wild::draw_twig(vec2(g.x, g.y), w.time, !g.sweeping());
        }
    }
    // 다루의 굴러가는 통나무(0373): 남은 길 띠 + 몸(낮은 것이라 배우보다 먼저).
    super::wild::draw_lodge_logs(w);
    // 쓰러진 포자버섯의 구름(0254): 퍼지기 전까지 그 자리에 둘레 예고.
    for c in w.hazards.clouds.iter().filter(|c| c.time < 0.0) {
        let k = crate::enemy::tele_progress(c.time + t::SPORE_DEATH_DELAY, t::SPORE_DEATH_DELAY);
        draw_tele_disk(c.pos, t::SPORE_CLOUD_R, k);
    }
    // 2장 지키기(S4): 털기가 파헤치는 동안 지킬 것 위에 원판이 찬다 — 가장 많이 찬 것 하나(다 차면 버팀 −1).
    if let Some(k) = super::wild::guard_dig(w) {
        draw_tele_disk(
            w.guard.as_ref().map_or(Vec2::ZERO, |g| g.at),
            t::GUARD_DISK_R,
            k,
        );
    }
    // 황새가 떨군 가지(2장 P4): 무너지는 천장과 같은 그림자 + 원판(피함).
    for b in w.yard.iter().flat_map(|y| &y.branches) {
        let Some(_) = b.falling() else { continue };
        let k = crate::enemy::tele_progress(b.time, t::STORK_BRANCH_FALL);
        let rad = t::STORK_BRANCH_R;
        draw_ellipse(
            b.pos.x,
            b.pos.y,
            rad * (0.35 + 0.65 * k),
            rad * (0.35 + 0.65 * k) * 0.7,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.18 + 0.27 * k),
        );
        draw_tele_disk(b.pos, rad, k);
    }
    // 어치의 도토리(0423): 같은 피함 원판.
    super::jay::draw_acorn_tells(w);
    // 조청 할배(0437): 날아오는 굵은 줄(띠 — 받아친다)·바람 줄기.
    super::warden::draw_warden_tells(w);
    for e in w.enemies.iter().filter(|e| e.alive && !e.asleep) {
        let sp = e.sp();
        let pos = lerp(e.prev_pos, e.pos, alpha);
        // 진행은 적이 쓰는 식 그대로(`Enemy::telegraph`) — 그림과 판정이 어긋나지 않게. 체공 중엔 가득.
        let k = e.telegraph().unwrap_or(1.0);
        match e.state {
            enemy::State::Windup { .. }
                if matches!(
                    sp.behavior,
                    Behavior::Charger
                        | Behavior::Chief
                        | Behavior::Kongi
                        | Behavior::Darter
                        | Behavior::Roller
                        | Behavior::Swooper
                        | Behavior::Pincer
                        | Behavior::Mumu
                        | Behavior::Stork
                        | Behavior::Beaver
                        | Behavior::Magpie
                        | Behavior::Jay
                        | Behavior::Beetle
                        | Behavior::Bumble
                ) =>
            {
                // 채움은 몸이 닿는 순간 다 찬다(`Enemy::lane_fill`, 2026-11-07) — 예고 끝(돌진 시작)이 아니라.
                let dir = e.facing.normalize_or(vec2(1.0, 0.0));
                let r = e.radius();
                let len = w.room.ray_len(pos, dir, r, sp.dash_speed * sp.dash_time);
                draw_tele_lane(
                    pos + dir * r,
                    pos + dir * (len + r),
                    r,
                    e.lane_fill().unwrap_or(k),
                );
            }
            // 돌진하는 동안은 남은 길만, 닿거나(쉼으로 바뀐다) 길 끝이면 사라진다.
            enemy::State::Charge { dir, .. }
                if matches!(
                    sp.behavior,
                    Behavior::Charger
                        | Behavior::Chief
                        | Behavior::Kongi
                        | Behavior::Darter
                        | Behavior::Roller
                        | Behavior::Swooper
                        | Behavior::Pincer
                        | Behavior::Mumu
                        | Behavior::Stork
                        | Behavior::Beaver
                        | Behavior::Magpie
                        | Behavior::Jay
                        | Behavior::Beetle
                        | Behavior::Bumble
                ) =>
            {
                if let (Some(left), Some(fill)) = (e.lane_left(), e.lane_fill()) {
                    let r = e.radius();
                    draw_tele_lane(pos + dir * r, pos + dir * (left + r), r, fill);
                }
            }
            enemy::State::Lash { time, dir } => {
                actors::draw_tongue(w, e, pos, dir, time);
            }
            enemy::State::Aim { .. } if sp.behavior == Behavior::Skater => {
                // 소금쟁이(0275 P4): 물결 고리가 다 퍼질 둘레(물 위면 크다) — 둘레 공격이라 원판(피함).
                draw_tele_disk(pos, crate::enemy::ripple_radius(w.room.water_at(e.pos)), k);
            }
            enemy::State::Aim { .. } if sp.behavior == Behavior::Bumble => {
                // 호박벌(M4-3): 꽃가루 구름이 덮을 자리 — 둘레(원판).
                draw_tele_disk(pos, t::POLLEN_R, k);
            }
            enemy::State::Aim { .. } if sp.behavior == Behavior::Spore => {
                // 포자버섯: 구름이 덮을 자리.
                draw_tele_disk(pos, t::SPORE_CLOUD_R, k);
            }
            enemy::State::Aim { .. } if sp.behavior == Behavior::Mumu => {
                // 무무의 물줄기(0275 P5): 2단계면 세 갈래를 다 보인다.
                let n = if e.roused { 3 } else { 1 };
                for i in 0..n {
                    let a = (i as f32 - (n - 1) as f32 * 0.5) * t::MUMU_JET_SPREAD;
                    let dir = Vec2::from_angle(a).rotate(e.facing);
                    draw_aim_lane(w, pos, dir, e.radius(), t::MUMU_JET_RANGE, k);
                }
            }
            enemy::State::Aim { .. } if sp.behavior == Behavior::Beaver => {
                // 다루의 통나무(0373): 밀어 놓을 자리에서 굴러갈 데까지 — 곧게 오는 것이라 띠(받아침).
                let dir = e.facing.normalize_or(vec2(0.0, 1.0));
                let at = e.pos + dir * (e.radius() + t::BEAVER_LOG_R + 2.0);
                let reach = w.log_reach(at, dir);
                draw_tele_lane(
                    at + dir * t::BEAVER_LOG_R,
                    at + dir * (t::BEAVER_LOG_R + reach),
                    t::BEAVER_LOG_HALF,
                    k,
                );
            }
            enemy::State::Aim { .. } => {
                // 두꺼비 혀는 닿는 데까지만, 도토리는 멀리.
                let reach = if matches!(sp.behavior, Behavior::Tongue | Behavior::Warden) {
                    e.lash_reach()
                } else {
                    150.0
                };
                draw_aim_lane(w, pos, e.facing, e.radius(), reach, k);
            }
            // 어치의 덩굴 일으키기(0423)는 일어설 자리가 따로 알린다(`render/jay.rs draw_grove_ground`).
            enemy::State::Thump { .. } if sp.behavior == Behavior::Jay => {}
            enemy::State::Thump { .. } => {
                // 토끼풀 발 구르기(0165)·무무의 꼬리 내리치기(0275 P5): 고리가 닿을 둘레.
                // 황새의 날개 쓸기(2장 P4)는 날개가 닿는 둘레.
                let r = match sp.behavior {
                    Behavior::Mumu | Behavior::Beaver => t::MUMU_WAVE_R,
                    Behavior::Stork => t::STORK_SWEEP_R,
                    // 까치의 날갯바람(0409): 바람이 닿는 둘레 — 둥지 쪽(가운데)에 붙어 있으면 덜 밀린다.
                    Behavior::Magpie => t::MAGPIE_PUSH_R,
                    // 조청 할배(0437)의 다리 찍기.
                    Behavior::Warden => t::WARDEN_STOMP_R,
                    _ => t::CLOVER_WAVE_R,
                };
                draw_tele_disk(pos, r, k);
            }
            enemy::State::Gather { .. } if sp.behavior == Behavior::Beaver => {
                // 다루가 갉는 나무가 쓰러질 원판 셋(0373) — 둘레 공격이라 원판 + X(피한다).
                let dir = e.facing.normalize_or(vec2(0.0, 1.0));
                for at in crate::wild::fell_spots(e.pos, dir) {
                    draw_tele_disk(at, t::BEAVER_FELL_R, k);
                }
            }
            enemy::State::Gather { time }
                if time < t::CLOVER_THREAD_AT
                    && !matches!(sp.behavior, Behavior::Stork | Behavior::Warden) =>
            {
                let k = (time / t::CLOVER_THREAD_AT).min(1.0);
                draw_aim_lane(w, pos, e.facing, e.radius(), 150.0, k);
            }
            enemy::State::Crouch { target, .. } => {
                let at = e.pos + (target - e.pos).clamp_length_max(sp.trigger * 1.2);
                draw_tele_disk(at, sp.land_radius, k);
            }
            enemy::State::Leap { to, .. } => {
                draw_tele_disk(to, sp.land_radius, 1.0);
            }
            _ => {}
        }
    }
    // 가장 깊은 곳(0162): 할매의 당기기 예고 — 받아칠 수 있으니 띠.
    // 마지막 굵은 실은 끝이 다가오는 동안에도 띠가 남고, 채움은 끝이 몸에 닿기 `TELE_FULL_HOLD` 전에 다 찬다(사장 2026-12-04).
    if let Some((c, p, eta)) = w.deep.as_ref().and_then(|d| {
        d.pull
            .map(|p| {
                (
                    d.center,
                    p,
                    p.arrival(d.center, w.player.pos, w.player.radius()),
                )
            })
            .filter(|(_, p, eta)| {
                !p.snapped && (p.time < p.windup() || eta.is_some_and(|e| e >= 0.0))
            })
    }) {
        // 부채꼴이면 세 가닥, 마지막 굵은 실은 넓은 띠(0263).
        let k = match eta {
            Some(e) if p.big => crate::enemy::tele_progress(p.time, p.time + e),
            _ => crate::enemy::tele_progress(p.time, p.windup()),
        };
        for dir in p.dirs() {
            draw_tele_lane(c, c + dir * p.len, if p.big { 5.0 } else { 2.5 }, k);
        }
    }
    // 둘레를 쓰는 실(0263): 예고 동안 시작 자리에 띠 + 쓸어 갈 쪽으로 옅은 부채.
    if let Some((c, sw)) = w
        .deep
        .as_ref()
        .and_then(|d| d.sweep.filter(|s| !s.active()).map(|s| (d.center, s)))
    {
        let k = crate::enemy::tele_progress(sw.time, t::DEEP_SWEEP_WINDUP);
        let dir = Vec2::from_angle(sw.from);
        draw_tele_lane(c, c + dir * t::DEEP_PULL_REACH, 2.5, k);
        for i in 1..=4 {
            let a = sw.from + sw.turn * 0.35 * i as f32;
            let q = c + Vec2::from_angle(a) * t::DEEP_PULL_REACH * 0.92;
            draw_circle(q.x.round(), q.y.round(), 1.5, {
                let ink = TELE_INK.with(|c| c.get()).rgb;
                Color::new(ink.0, ink.1, ink.2, 0.5 * k * (1.0 - i as f32 * 0.18))
            });
        }
    }
    TELE_FLOOR.with(|f| *f.borrow_mut() = None);
    TELE_INK.with(|c| c.set(TELE_INK_GLOW));
}

/// 가시뿌리 덤불(0147·0149): 칸 가운데 낮은 덤불, 붉게 물든 가시가 사방으로 뻗는다. 발밑에 어두운 핏빛 얼룩이 숨 쉬고,
/// Naïl이 다가오면(`near` 0..1) 가시가 곤두서 길어진다. 끝이 가끔 하얗게 번득인다.
/// 예전(보라 가시 2px)은 "눈에 잘 띄지 않고 위험한 느낌이 없어"(사장).
pub(super) fn draw_thorn(c: Vec2, time: f32, near: f32) {
    let seed = ((c.x * 7.0 + c.y * 13.0) as i32).rem_euclid(97) as f32;
    let pulse = 0.5 + 0.5 * (time * 3.0 + seed).sin();
    draw_ellipse(
        c.x.round(),
        (c.y + 1.0).round(),
        9.0,
        6.0,
        0.0,
        Color::new(0.30, 0.02, 0.08, 0.30 + 0.15 * pulse + 0.15 * near),
    );
    // 받은 그림(`den.png`, 사장 2026-12-01 판정: 낙서 같은 막대)이 있으면 덤불 몸은 그것으로. 가까이 가면 한 점 들썩인다.
    let lift = if near > 0.5 && (time * 8.0 + seed).sin() > 0.0 {
        1.0
    } else {
        0.0
    };
    if crate::art::draw_den_art(
        crate::art::DEN_THORN,
        vec2(c.x.round(), c.y.round() + 7.0 - lift),
        WHITE,
    ) {
        return;
    }
    let dark = Color::new(0.16, 0.05, 0.10, 1.0);
    let body = Color::new(0.34, 0.12, 0.20, 1.0);
    // 가시는 밝게(0150): 색약 시뮬레이션(1·2형)에서 붉은 가시가 몸과 같은 어둠으로 묻혔다. 밝기 차로 "뾰족한 것"이 읽히게.
    let spike = Color::new(1.0, 0.80, 0.84, 1.0);
    for (i, (dx, dy)) in [
        (-3.0, 1.0),
        (3.0, 1.5),
        (0.0, -1.5),
        (-1.0, 3.0),
        (2.0, -3.0),
    ]
    .into_iter()
    .enumerate()
    {
        let r = 2.5 + ((seed + i as f32 * 3.0) % 3.0) * 0.5;
        draw_circle((c.x + dx).round(), (c.y + dy).round(), r + 1.0, dark);
        draw_circle((c.x + dx).round(), (c.y + dy - 0.5).round(), r, body);
    }
    let grow = 3.0 + 2.0 * near;
    for i in 0..10 {
        let a = (seed * 0.37 + i as f32 * 0.63) % std::f32::consts::TAU;
        let d = Vec2::from_angle(a);
        let p = (c + vec2(d.x * 4.0, d.y * 3.0 - 1.0)).round();
        let q = (p + vec2(d.x, d.y * 0.8 - 0.4) * grow).round();
        draw_line(p.x, p.y, q.x, q.y, 1.0, spike);
        // 끝 번득임: 가시마다 차례로 잠깐.
        if (time * 2.0 + i as f32 * 0.31 + seed * 0.1).fract() < 0.08 {
            draw_rectangle(q.x, q.y, 1.0, 1.0, WHITE);
        }
    }
}

/// 무너지는 돌(0147): 떨어지기 전 반쯤부터 위에서 내려오는 돌(땅 그림자·고리는 `draw_telegraphs`).
pub(super) fn draw_falling_rocks(w: &World) {
    for r in &w.hazards.rocks {
        let k = (r.time / t::ROCK_FALL).clamp(0.0, 1.0);
        if k < 0.45 {
            continue;
        }
        let h = (1.0 - k) * (1.0 - k) * 150.0;
        let p = vec2(r.pos.x, r.pos.y - 4.0 - h).round();
        draw_circle(p.x, p.y, 5.0, OUTLINE);
        draw_circle(p.x, p.y, 4.0, Color::new(0.46, 0.42, 0.44, 1.0));
        draw_rectangle(
            p.x - 2.0,
            p.y - 2.0,
            2.0,
            1.0,
            Color::new(0.68, 0.64, 0.64, 1.0),
        );
    }
}

/// 포자 구름(0146): 처음 잠깐(아프지 않을 때)은 옅게 부풀고, 끝에 흐려진다. 안의 점들이 천천히 돈다.
/// 호박벌의 꽃가루 구름(M4-3): 바닥 패스는 **불투명한 가루 점만** — 구름의 넓이(노란 빛)는 더하기 빛 패스(`lights.rs`)가 맡는다.
/// 반투명 노랑을 풀밭에 보통 섞기로 칠하면 탁한 갈색 덩어리가 된다(KB "빛은 더해서"). 포자 구름(보라·테두리)과 색·모양으로 갈린다.
pub(super) fn draw_pollen_cloud(c: &world::Cloud, time: f32) {
    let grow = (c.time / 0.4).min(1.0);
    let k = c.time / t::POLLEN_TIME;
    // 끝으로 갈수록 가루 수가 준다(반투명으로 흐리지 않는다).
    let left = 1.0 - ((k - 0.6) / 0.4).clamp(0.0, 1.0);
    let r = t::POLLEN_R * (0.5 + 0.5 * grow);
    let n = (28.0 * left) as usize;
    for i in 0..n {
        let ph = (time * 0.25 + i as f32 * 0.137).fract();
        let ang = i as f32 * 2.399 + time * 0.5;
        let d = (i as f32 * 0.61).fract().sqrt();
        let p = c.pos + vec2(ang.cos(), ang.sin() * 0.7) * r * d;
        let col = if i % 3 == 0 {
            Color::new(1.0, 0.97, 0.72, 1.0)
        } else {
            Color::new(0.98, 0.82, 0.30, 1.0)
        };
        draw_rectangle(p.x.round(), (p.y - ph * 3.0).round(), 1.0, 1.0, col);
    }
}

pub(super) fn draw_cloud(c: &world::Cloud, time: f32) {
    // 아직 예고 중(쓰러진 포자버섯, 0254): 그림은 `draw_telegraphs`의 원판.
    if c.time < 0.0 {
        return;
    }
    let grow = (c.time / t::SPORE_CLOUD_GRACE).min(1.0);
    let k = c.time / t::SPORE_CLOUD_TIME;
    let fade = 1.0 - ((k - 0.75) / 0.25).clamp(0.0, 1.0);
    let a = fade
        * if c.time < t::SPORE_CLOUD_GRACE {
            0.5
        } else {
            1.0
        };
    let r = t::SPORE_CLOUD_R * (0.55 + 0.45 * grow);
    for i in 0..5 {
        let ang = i as f32 * std::f32::consts::TAU / 5.0 + time * 0.5;
        let p = c.pos + vec2(ang.cos(), ang.sin() * 0.7) * r * 0.45;
        draw_circle(p.x, p.y, r * 0.55, Color::new(0.66, 0.56, 0.84, 0.16 * a));
    }
    draw_circle_lines(
        c.pos.x,
        c.pos.y,
        r,
        1.0,
        Color::new(0.85, 0.75, 1.0, 0.7 * a),
    );
    for i in 0..8 {
        let ph = (time * 0.4 + i as f32 * 0.37).fract();
        let ang = i as f32 * 2.4 + time * 0.8;
        let p = c.pos + vec2(ang.cos(), ang.sin() * 0.7) * r * (0.2 + 0.7 * ph);
        draw_rectangle(
            p.x.round(),
            (p.y - ph * 4.0).round(),
            1.0,
            1.0,
            Color::new(0.90, 0.85, 1.0, 0.7 * a * (1.0 - ph)),
        );
    }
}

/// B-8의 큰 날개 그림자(0440): 동쪽으로 나는 황새를 땅에서 본 꼴 — 곧게 뻗은 목·부리, 위아래로 편 날개, 뒤로 뻗은 다리.
/// 한 칸 = `WING_CELL`px. 반투명 그림자가 겹쳐 짙어지지 않게 줄마다 이어진 칸을 네모 하나로 그린다.
const WING_SHADOW: [&str; 15] = [
    "      #               ",
    "      ##              ",
    "      ###             ",
    "      ####            ",
    "      #####           ",
    "     ######           ",
    "     #######          ",
    "############ #########",
    "     #######          ",
    "     ######           ",
    "      #####           ",
    "      ####            ",
    "      ###             ",
    "      ##              ",
    "      #               ",
];

const WING_CELL: f32 = 3.0;

fn draw_wing_shadow(pos: Vec2, p: f32) {
    // 나타나고 사라질 때만 옅게 — 땅 그림자는 다른 그림자와 같은 색.
    let a = (p / 0.15).min((1.0 - p) / 0.15).clamp(0.0, 1.0);
    let c = Color::new(
        SHADOW_SOFT.r,
        SHADOW_SOFT.g,
        SHADOW_SOFT.b,
        SHADOW_SOFT.a * a,
    );
    // 날갯짓: 날개 끝 두 줄이 번갈아 접힌다.
    let fold = (p * 6.0).fract() > 0.5;
    let h = WING_SHADOW.len() as f32;
    for (y, row) in WING_SHADOW.iter().enumerate() {
        if fold && (y < 2 || y + 2 >= WING_SHADOW.len()) {
            continue;
        }
        let b = row.as_bytes();
        let mut x = 0;
        while x < b.len() {
            if b[x] != b'#' {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < b.len() && b[x] == b'#' {
                x += 1;
            }
            draw_rectangle(
                pos.x + (x0 as f32 - 11.0) * WING_CELL,
                pos.y + (y as f32 - h / 2.0) * WING_CELL,
                (x - x0) as f32 * WING_CELL,
                WING_CELL,
                c,
            );
        }
    }
}

pub(super) fn draw_fx(w: &World) {
    for f in &w.juice.fx {
        let p = (f.time / f.dur).clamp(0.0, 1.0);
        let pos = f.pos.round();
        match f.kind {
            FxKind::Ring { r0, r1, color } => {
                let r = r0 + (r1 - r0) * p;
                draw_circle_lines(
                    pos.x,
                    pos.y,
                    r,
                    1.0,
                    Color::new(color.r, color.g, color.b, 1.0 - p),
                );
            }
            // 팩 효과 그림(0346): 칸 차례대로 한 번. 그림이 없으면 같은 자리의 코드 고리·불똥만 남는다.
            // 연기는 반쯤 비친다(0391).
            FxKind::Sheet { vfx, turn, flip } => {
                let tint = Color::new(1.0, 1.0, 1.0, vfx.alpha());
                crate::vfx::draw(vfx, f.time, pos, turn, flip, false, tint);
            }
            FxKind::Spark { color } => {
                let s = if p < 0.5 { 2.0 } else { 1.0 };
                draw_rectangle(
                    pos.x,
                    pos.y,
                    s,
                    s,
                    Color::new(color.r, color.g, color.b, 1.0 - p),
                );
            }
            // 먼지·연기: 정수 반지름, 천천히 옅어진다(분위기 효과는 대비를 낮게, 0081).
            FxKind::Puff { r0, r1, color } => {
                let r = (r0 + (r1 - r0) * p).round().max(1.0);
                let a = 0.55 * (1.0 - p) * (1.0 - p);
                draw_circle(pos.x, pos.y, r, Color::new(color.r, color.g, color.b, a));
            }
            // 흙덩이: 바닥 그림자 + 높이만큼 떠 있는 2px 덩이(아래 한 점 어둡게).
            FxKind::Clod { color, z, .. } => {
                let a = if p > 0.8 { (1.0 - p) * 5.0 } else { 1.0 };
                draw_rectangle(
                    pos.x,
                    pos.y + 1.0,
                    2.0,
                    1.0,
                    Color::new(0.0, 0.0, 0.0, 0.25 * a),
                );
                let y = (pos.y - z).round();
                draw_rectangle(pos.x, y, 2.0, 2.0, Color::new(color.r, color.g, color.b, a));
                draw_rectangle(
                    pos.x,
                    y + 1.0,
                    2.0,
                    1.0,
                    Color::new(color.r * 0.6, color.g * 0.6, color.b * 0.6, a),
                );
            }
            // 반짝임: 십자가 커졌다 줄어든다(팔 길이 0→2→0, 가운데는 흰 점).
            FxKind::Flash => {}
            FxKind::Glint { color } => {
                if f.time < 0.0 {
                    continue;
                }
                let arm = ((1.0 - (p * 2.0 - 1.0).abs()) * 2.5).round();
                let c = Color::new(color.r, color.g, color.b, 1.0 - p * 0.5);
                if arm > 0.0 {
                    draw_rectangle(pos.x - arm, pos.y, arm * 2.0 + 1.0, 1.0, c);
                    draw_rectangle(pos.x, pos.y - arm, 1.0, arm * 2.0 + 1.0, c);
                }
                draw_rectangle(pos.x, pos.y, 1.0, 1.0, WHITE);
            }
            // 깨진 밑동은 바닥 높이 — 정렬 그리기 전에 `draw_wrecks`가 그렸다.
            FxKind::Wreck { .. } => {}
            // 화면 굽힘은 올리는 패스가(`render/shock.rs`).
            FxKind::Shock { .. } => {}
            FxKind::Wing => draw_wing_shadow(pos, p),
            // 벤 풀잎: 길쭉한 세 점이 돈다(눕기·비스듬·서기). 땅에 닿으면 누운 채 옅어진다. 바닥엔 작은 그림자.
            FxKind::Blade { color, z, turn, .. } => {
                let a = if p > 0.7 { (1.0 - p) / 0.3 } else { 1.0 };
                let c = Color::new(color.r, color.g, color.b, a);
                if z > 0.5 {
                    draw_rectangle(
                        pos.x,
                        pos.y + 1.0,
                        2.0,
                        1.0,
                        Color::new(0.0, 0.0, 0.0, 0.18 * a),
                    );
                }
                let y = (pos.y - z).round();
                let x = pos.x.round();
                let k = if z <= 0.0 {
                    0
                } else {
                    ((turn.rem_euclid(std::f32::consts::PI)) / (std::f32::consts::PI / 4.0)) as i32
                };
                match k {
                    1 => {
                        draw_rectangle(x - 1.0, y + 1.0, 1.0, 1.0, c);
                        draw_rectangle(x, y, 1.0, 1.0, c);
                        draw_rectangle(x + 1.0, y - 1.0, 1.0, 1.0, c);
                    }
                    2 => draw_rectangle(x, y - 1.0, 1.0, 3.0, c),
                    3 => {
                        draw_rectangle(x - 1.0, y - 1.0, 1.0, 1.0, c);
                        draw_rectangle(x, y, 1.0, 1.0, c);
                        draw_rectangle(x + 1.0, y + 1.0, 1.0, 1.0, c);
                    }
                    _ => draw_rectangle(x - 1.0, y, 3.0, 1.0, c),
                }
            }
            // 꽃잎(0159): 2×2 점 둘이 흔들림에 따라 가로·세로로 바뀌며 팔랑인다.
            FxKind::Petal { color, phase } => {
                if f.time < 0.0 {
                    continue;
                }
                let a = (1.0 - p).min(1.0) * (0.5 + 0.5 * (p * 6.0).min(1.0));
                let c = Color::new(color.r, color.g, color.b, a);
                if phase.sin() > 0.0 {
                    draw_rectangle(pos.x - 1.0, pos.y, 3.0, 1.0, c);
                    draw_rectangle(pos.x, pos.y - 1.0, 1.0, 1.0, c);
                } else {
                    draw_rectangle(pos.x, pos.y - 1.0, 1.0, 3.0, c);
                    draw_rectangle(pos.x - 1.0, pos.y, 1.0, 1.0, c);
                }
            }
            // 풀려 흩어지는 실: 짧은 물결 선(점 몇 개), 끝으로 갈수록 옅다.
            FxKind::Thread { angle, len } => {
                let c = crate::world::THREAD;
                let d = vec2(angle.cos(), angle.sin());
                let n = vec2(-d.y, d.x);
                let n_px = len.round() as i32;
                for i in 0..n_px {
                    let t = i as f32;
                    let wave = (t * 0.9 + f.time * 9.0).sin() * 1.2;
                    let q = (pos + d * t + n * wave).round();
                    let a = (1.0 - p) * (1.0 - t / len * 0.6);
                    draw_rectangle(q.x, q.y, 1.0, 1.0, Color::new(c.r, c.g, c.b, a));
                }
            }
        }
    }
}

/// 뿌리 지대: 천장 틈으로 비스듬히 내려오는 빛줄기(더하기 빛)와 그 안의 먼지. 월드 칸(112px)에 붙어 있어
/// 카메라가 움직여도 제자리다. 벽 칸에는 내리지 않는다.
pub(super) fn draw_light_shafts(w: &World, cam: Vec2, k: f32) {
    if w.biome != Biome::Roots || w.juice.effects <= 0.0 {
        return;
    }
    const CELL: f32 = 112.0;
    let t = w.time;
    let (x0, y0) = (
        (cam.x / CELL).floor() as i32 - 1,
        (cam.y / CELL).floor() as i32 - 1,
    );
    for cy in y0..=y0 + (rh() / CELL).ceil() as i32 + 2 {
        for cx in x0..=x0 + (rw() / CELL).ceil() as i32 + 2 {
            let id = (cx as u32).wrapping_mul(73_856_093) ^ (cy as u32).wrapping_mul(19_349_663);
            if hash01(id, 51) > 0.38 {
                continue;
            }
            let p = vec2(
                cx as f32 * CELL + 16.0 + hash01(id, 52) * (CELL - 32.0),
                cy as f32 * CELL + 16.0 + hash01(id, 53) * (CELL - 32.0),
            )
            .round();
            if w.room.is_solid(p, 6.0) {
                continue;
            }
            // 위(왼쪽 위 천장 틈)에서 바닥 p로: 위는 좁고 아래는 넓은 사다리꼴. 아주 천천히 숨쉰다.
            let breathe = 0.75 + 0.25 * (t * 0.6 + hash01(id, 54) * 6.0).sin();
            let a = 0.11 * breathe * k * w.juice.effects.min(1.0);
            let top = p + vec2(-30.0, -78.0);
            let (tw, bw) = (4.0, 12.0);
            let warm = Color::new(1.0, 0.88, 0.62, a);
            draw_triangle(
                top - vec2(tw, 0.0),
                top + vec2(tw, 0.0),
                p + vec2(bw, 0.0),
                warm,
            );
            draw_triangle(
                top - vec2(tw, 0.0),
                p + vec2(bw, 0.0),
                p - vec2(bw, 0.0),
                warm,
            );
            // 안쪽 심(조금 더 밝게).
            let core = Color::new(1.0, 0.92, 0.70, a * 0.8);
            draw_triangle(
                top - vec2(1.5, 0.0),
                top + vec2(1.5, 0.0),
                p + vec2(5.0, 0.0),
                core,
            );
            draw_triangle(
                top - vec2(1.5, 0.0),
                p + vec2(5.0, 0.0),
                p - vec2(5.0, 0.0),
                core,
            );
            // 바닥에 닿은 빛 웅덩이(납작한 타원 = 원 둘을 겹쳐).
            let pool = Color::new(1.0, 0.86, 0.58, a * 1.6);
            draw_ellipse(p.x, p.y, 15.0, 5.0, 0.0, pool);
            // 빛줄기 안을 천천히 내려오는 먼지.
            for m in 0..4u32 {
                let ph = (t * (0.08 + 0.04 * hash01(id ^ m, 55)) + hash01(id ^ m, 56)).fract();
                let q = top + (p - top) * ph + vec2(((t * 0.9 + m as f32 * 2.1).sin()) * 2.0, 0.0);
                let tw = 0.5 + 0.5 * (t * 3.0 + m as f32).sin();
                draw_rectangle(
                    q.x.round(),
                    q.y.round(),
                    1.0,
                    1.0,
                    Color::new(1.0, 0.95, 0.80, (0.25 + 0.35 * tw) * k),
                );
            }
        }
    }
}

/// 위에서 떨어지는 것: 뿌리 지대는 흙 알갱이, 심층은 물방울. 바닥 그림자가 커지다 닿으면 부서지거나 퍼진다.
/// 상태 없이 시간으로 정한다(같은 칸·같은 주기 = 같은 자리). 자리는 월드 칸(`FALL_CELL`)에 붙는다 — 화면 기준으로
/// 뽑았을 때는 떨어지는 0.8초 동안 카메라가 움직이면 물방울이 화면에 붙어 따라다녔다(빛줄기·떠다니는 입자처럼 월드에).
pub(super) fn draw_overhead_falls(w: &World, cam: Vec2) {
    let drip = match w.biome {
        Biome::Roots | Biome::Silk => false,
        Biome::Deep | Biome::Water => true,
        Biome::Meadow => return,
    };
    if w.room.grid.is_none() {
        return;
    }
    for (p, since) in overhead_falls(w.time, cam, w.juice.effects) {
        if w.room.is_solid(p, 3.0) {
            continue;
        }
        if since < FALL {
            let f = since / FALL;
            let h = FALL_HEIGHT * (1.0 - f * f);
            // 그림자: 떨어질수록 진하고 크다.
            draw_ellipse(
                p.x,
                p.y,
                1.0 + 2.0 * f,
                0.5 + 0.8 * f,
                0.0,
                Color::new(0.0, 0.0, 0.0, 0.25 * f),
            );
            let c = if drip {
                Color::new(0.70, 0.88, 1.0, 0.85)
            } else {
                Color::new(0.55, 0.42, 0.30, 0.9)
            };
            draw_rectangle(p.x, (p.y - h).round(), 1.0, if drip { 2.0 } else { 1.0 }, c);
        } else {
            let f = (since - FALL) / LAND;
            if drip {
                // 물방울이 퍼지는 고리.
                draw_ellipse_lines(
                    p.x,
                    p.y,
                    1.0 + 4.0 * f,
                    0.5 + 1.6 * f,
                    0.0,
                    1.0,
                    Color::new(0.70, 0.88, 1.0, 0.6 * (1.0 - f)),
                );
            } else {
                // 흙 알갱이가 두 조각으로 튄다.
                let c = Color::new(0.55, 0.42, 0.30, 0.8 * (1.0 - f));
                let dx = (1.0 + 3.0 * f).round();
                let dy = (-2.0 * f + 3.0 * f * f).round();
                draw_rectangle(p.x - dx, p.y + dy - 1.0, 1.0, 1.0, c);
                draw_rectangle(p.x + dx, p.y + dy - 1.0, 1.0, 1.0, c);
            }
        }
    }
}

/// 떨어지는 것 하나가 머무는 월드 칸(px). 화면(320×180)에 칸 여섯쯤 — 예전 화면당 여섯 줄기와 같은 밀도.
const FALL_CELL: f32 = 96.0;
/// 떨어지는 시간·바닥에서 퍼지는 시간(초).
const FALL: f32 = 0.45;
const LAND: f32 = 0.35;
/// 떨어지기 시작하는 높이(px). 화면 아래 끝 밖의 자리도 이만큼은 위에서 보인다.
const FALL_HEIGHT: f32 = 46.0;

/// 지금 보이는 떨어지는 것들: (바닥 자리 — 월드 좌표, 이번 주기에 떨어지기 시작한 뒤 지난 초). 카메라는 어느 칸을
/// 볼지만 정하고 자리·때는 칸과 시간만으로 정한다. 입자 효과 설정(0141)만큼 칸을 남긴다.
pub(super) fn overhead_falls(time: f32, cam: Vec2, effects: f32) -> Vec<(Vec2, f32)> {
    let mut out = Vec::new();
    if effects <= 0.0 {
        return out;
    }
    let cell = |v: f32| (v / FALL_CELL).floor() as i32;
    for cy in cell(cam.y)..=cell(cam.y + rh() + FALL_HEIGHT) {
        for cx in cell(cam.x)..=cell(cam.x + rw()) {
            let id = (cx as u32).wrapping_mul(73_856_093) ^ (cy as u32).wrapping_mul(19_349_663);
            if hash01(id, 60) > effects {
                continue;
            }
            let period = 2.4 + hash01(id, 61) * 2.2;
            let tt = time + hash01(id, 62) * period;
            let cyc = (tt / period).floor() as u32;
            let since = tt - cyc as f32 * period;
            if since > FALL + LAND {
                continue;
            }
            // 주기마다 칸 안의 다른 자리(같은 데만 계속 떨어지지 않게).
            let p = vec2(
                cx as f32 * FALL_CELL
                    + 8.0
                    + hash01(id ^ cyc.wrapping_mul(7919), 63) * (FALL_CELL - 16.0),
                cy as f32 * FALL_CELL
                    + 8.0
                    + hash01(id ^ cyc.wrapping_mul(104_729), 64) * (FALL_CELL - 16.0),
            )
            .round();
            out.push((p, since));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 공격 예고 잉크는 바닥의 보색(0327): 지대마다 대표 바닥에서 색상이 반대편이고, 기본 진하기(설정 50% = 5/7)의
    /// 테두리가 흑백에서도 바닥과 갈린다(밝기 대비 1.4 넘게 — 0197 때 짙은 빨강은 1.26~1.40).
    #[test]
    fn telegraph_ink_is_the_floor_complement_and_stands_out() {
        use crate::biome::Biome;
        let edge = TELE_EDGE_A * 5.0 / 7.0;
        for b in [
            Biome::Meadow,
            Biome::Roots,
            Biome::Deep,
            Biome::Silk,
            Biome::Water,
        ] {
            let floor = crate::terrain::floor_mean(b);
            let ink = tele_ink_on(floor, edge);
            let rgb = Color::new(ink.rgb.0, ink.rgb.1, ink.rgb.2, 1.0);
            let (hf, ..) = macroquad::color::rgb_to_hsl(floor);
            let (hi, ..) = macroquad::color::rgb_to_hsl(rgb);
            let d = (hf - hi).rem_euclid(1.0);
            assert!((d - 0.5).abs() < 0.02, "{b:?}: 색상 차 {d}");
            let over = Color::new(
                rgb.r * edge + floor.r * (1.0 - edge),
                rgb.g * edge + floor.g * (1.0 - edge),
                rgb.b * edge + floor.b * (1.0 - edge),
                1.0,
            );
            let c = contrast(over, floor);
            assert!(c > 1.4, "{b:?}: 밝기 대비 {c}");
        }
    }

    /// 떨어지는 것은 월드에 붙는다: 카메라가 움직여도 같은 때의 같은 물방울은 같은 월드 자리(화면 기준이면 카메라를
    /// 따라 옮겨 갔다). 두 화면이 겹치는 곳에서는 같은 것을 같은 자리에 본다.
    #[test]
    fn overhead_falls_stay_in_the_world_when_the_camera_moves() {
        let mut seen = 0;
        for i in 0..400 {
            let time = i as f32 * 0.05;
            let a = overhead_falls(time, vec2(0.0, 0.0), 1.0);
            // 떨어지는 동안 카메라가 오른쪽 아래로 40·24px 옮겨 갔다.
            let b = overhead_falls(time, vec2(40.0, 24.0), 1.0);
            for &(p, since) in &a {
                let in_b = p.x >= 40.0 && p.x <= 40.0 + rw() && p.y >= 24.0 && p.y <= 24.0 + rh();
                if in_b {
                    assert!(
                        b.contains(&(p, since)),
                        "t={time}: {p:?}가 카메라를 따라 움직였다"
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 50, "겹치는 곳에서 본 것: {seen}");
        // 입자 효과 0이면 없다(0141). 화면에 한꺼번에 보이는 것은 몇 개뿐(예전 밀도: 여섯 줄기 중 일부).
        assert!(overhead_falls(1.0, Vec2::ZERO, 0.0).is_empty());
        let most = (0..400)
            .map(|i| overhead_falls(i as f32 * 0.05, Vec2::ZERO, 1.0).len())
            .max()
            .unwrap();
        assert!((1..=8).contains(&most), "{most}");
    }
}
