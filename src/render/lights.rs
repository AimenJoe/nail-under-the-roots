//! 빛: 더하기 섞기 재질, 빛 목록, 월드 빛 겹.

use super::*;
use crate::map::Grid;

/// 빛 더하기 재질(0076). 섞기만 다르고 셰이더는 macroquad 기본과 같다.
pub(super) fn light_material() -> Option<Material> {
    const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    varying lowp vec2 uv;
    varying lowp vec4 color;
    uniform mat4 Model;
    uniform mat4 Projection;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
    }"#;
    const FRAGMENT: &str = r#"#version 100
    varying lowp vec4 color;
    varying lowp vec2 uv;
    uniform sampler2D Texture;
    void main() {
        gl_FragColor = color * texture2D(Texture, uv);
    }"#;
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::One,
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .ok()
}

/// 더하기 빛(0081): 반딧불(떨어진 것)·모닥불(바닥 빛 + 불티)·빛 버섯·심층 빛 알갱이. 어둠 위에 그린다.
pub(super) fn draw_world_lights(
    w: &World,
    cam: Vec2,
    alpha: f32,
    light: Option<&Material>,
    sheet: Option<&Texture2D>,
) {
    if let Some(m) = light {
        gl_use_material(m);
    }
    let k = if light.is_some() { 1.0 } else { 0.5 };
    let t = w.time;
    // 격자 없는 방(아레나·개발 시험 방)에서는 지도에 붙은 빛(빛줄기·버섯·덤불)은 없고, 떨어진 반딧불의 빛만 그린다.
    let mapped = w.room.grid.is_some();
    if mapped {
        draw_light_shafts(w, cam, k);
    }
    for l in &w.loot {
        if l.kind != loot::LootKind::Glowbug {
            continue;
        }
        let q = lerp(l.prev_pos, l.pos, alpha);
        let pulse = 0.55 + 0.45 * ((t * 6.0 + l.phase * 10.0) * 0.8).sin().abs();
        let g = world::GLOW;
        // 받은 그림(`loot.png`)을 쓰면 작은 몸(6×6)보다 빛이 크다(사장 2026-11-30 "좀 더 작고 빛나야"): 꽁무니를 가운데로 세 겹.
        // 더하기 재질이라 여럿이 뭉치면 더 밝아진다(보통 섞기로 겹치면 얼룩이 됐다).
        if art::LOOT_READY.with(|r| r.get()) {
            let hover = 3.0 + ((t * 6.0 + l.phase * 10.0) * 0.5).sin();
            let c = vec2(q.x.round(), (q.y - l.z - hover).round() + 2.0);
            // 세기는 한 마리 기준으로 은은하게: 적 하나가 열두 마리씩 떨어뜨려 뭉쳐 나오면 겹쳐서 하얗게 타 버린다.
            draw_circle(c.x, c.y, 9.0, Color::new(g.r, g.g, g.b, 0.05 * pulse * k));
            draw_circle(c.x, c.y, 5.5, Color::new(1.0, 0.95, 0.55, 0.09 * pulse * k));
            draw_circle(c.x, c.y, 2.5, Color::new(1.0, 1.0, 0.8, 0.16 * pulse * k));
            continue;
        }
        draw_circle(
            q.x.round(),
            (q.y - l.z - 3.0).round(),
            6.0,
            Color::new(g.r, g.g, g.b, 0.16 * pulse * k),
        );
    }
    // 이야기 물건(실의 기억·부탁 물건)의 빛 무리는 여기서 더해서(사장 2026-12-01 판정): 전에는 몸 밑에 보통 섞기의 반투명 원
    // 하나를 깔아 풀밭에서는 탁한 얼룩, 어두운 굴에서는 회색 원판으로 보였다(반딧불과 같은 일 — KB "빛은 더해서").
    for (item, at) in w.story.pickups() {
        let breathe = 0.5 + 0.5 * (t * 1.6).sin();
        let c = match item {
            world::StoryItem::Memory => Color::new(0.80, 0.70, 1.0, 1.0),
            world::StoryItem::Quest(_) => Color::new(1.0, 0.88, 0.62, 1.0),
            // 시든 꽃잎은 꽃밭에서 "빛 자리"로 읽히게 따로 정한 그림이 있다(0198) — 여기서 더하지 않는다.
            world::StoryItem::Petal => continue,
        };
        soft_glow(
            vec2(at.x.round() + 0.5, at.y.round()),
            11.0,
            c,
            (0.06 + 0.05 * breathe) * k,
        );
    }
    // 2장 사람의 켜진 등불(0472): 유리 둘레의 따뜻한 빛, 둘째 등불이면 조금 크게.
    if let Some((_, at, lit)) = w.road_lamp().filter(|l| l.2 > 0) {
        let breathe = 0.5 + 0.5 * (t * 1.6).sin();
        let big = if lit >= 2 { 1.0 } else { 0.0 };
        soft_glow(
            at.round() + art::HUB_LAMP_GLASS,
            13.0 + 5.0 * big,
            Color::new(1.0, 0.78, 0.36, 1.0),
            (0.30 + 0.08 * big + 0.06 * breathe) * k,
        );
    }
    if !mapped {
        if light.is_some() {
            gl_use_default_material();
        }
        return;
    }
    // 지대 장애물(0149): 어둠이 덮은 뒤에도 보이게. 덤불은 붉은 기운, 떨어질 돌 자리는 붉은 고리가 조여 든다.
    for c in &w.room.thorns {
        let pulse = 0.5 + 0.5 * (t * 3.0 + c.x * 0.1).sin();
        draw_circle(
            c.x.round(),
            c.y.round(),
            8.0,
            Color::new(0.85, 0.15, 0.25, (0.10 + 0.08 * pulse) * k),
        );
    }
    // 흰 실 그물(0165)은 어둠 속에서 희게 비친다.
    for c in &w.room.webs {
        draw_circle(
            c.x.round(),
            c.y.round(),
            t::WEB_R,
            Color::new(0.92, 0.90, 1.0, 0.10 * k),
        );
    }
    // 물살(0275): 어둠 속에서도 물빛이 일렁인다.
    // 떠내려가는 배(0366) 밑의 물은 빛나지 않는다 — 더하기 빛은 배의 몸 위로 비친다.
    for (c, _) in w
        .room
        .streams
        .iter()
        .filter(|(c, _)| !super::wild::under_boat(w, *c, 9.0))
    {
        let pulse = 0.5 + 0.5 * (t * 2.0 + c.x * 0.13 + c.y * 0.07).sin();
        draw_circle(
            c.x.round(),
            (c.y + 1.0).round(),
            9.0,
            Color::new(0.40, 0.70, 0.85, (0.05 + 0.04 * pulse) * k),
        );
    }
    for r in &w.hazards.rocks {
        let q = (r.time / t::ROCK_FALL).clamp(0.0, 1.0);
        let rad = t::ROCK_R * (1.5 - 0.5 * q);
        draw_circle_lines(
            r.pos.x.round(),
            r.pos.y.round(),
            rad,
            1.0,
            Color::new(1.0, 0.35, 0.30, (0.25 + 0.5 * q) * k),
        );
        draw_circle(
            r.pos.x.round(),
            r.pos.y.round(),
            t::ROCK_R * q,
            Color::new(0.9, 0.2, 0.15, 0.12 * q * k),
        );
    }
    // 호박벌의 꽃가루 구름(M4-3): 넓이는 여기서 더해서 — 풀밭 위에 보통 섞기로 칠하면 탁한 갈색 덩어리였다(KB "빛은 더해서").
    // 바닥 패스(`draw_pollen_cloud`)는 불투명한 가루 점만. 한 겹 기준으로 은은하게(둘이 겹쳐도 하얗게 타지 않게).
    for c in &w.hazards.pollen {
        let grow = (c.time / 0.4).min(1.0);
        let fade = 1.0 - ((c.time / t::POLLEN_TIME - 0.7) / 0.3).clamp(0.0, 1.0);
        let r = t::POLLEN_R * (0.5 + 0.5 * grow);
        for i in 0..5 {
            let ang = i as f32 * std::f32::consts::TAU / 5.0 + t * 0.3;
            let p = c.pos + vec2(ang.cos(), ang.sin() * 0.7) * r * 0.45;
            draw_circle(
                p.x.round(),
                p.y.round(),
                r * 0.55,
                Color::new(1.0, 0.85, 0.35, 0.05 * fade * k),
            );
        }
        draw_circle(
            c.pos.x.round(),
            c.pos.y.round(),
            r,
            Color::new(1.0, 0.88, 0.45, 0.07 * fade * k),
        );
    }
    // 포자 구름(0146)은 어둠 속에서도 옅게 빛난다(아플 때만 조금 더).
    for c in w.hazards.clouds.iter().filter(|c| c.time >= 0.0) {
        let fade = 1.0 - ((c.time / t::SPORE_CLOUD_TIME - 0.75) / 0.25).clamp(0.0, 1.0);
        let hot = if c.time < t::SPORE_CLOUD_GRACE {
            0.5
        } else {
            1.0
        };
        draw_circle(
            c.pos.x.round(),
            c.pos.y.round(),
            t::SPORE_CLOUD_R,
            Color::new(0.55, 0.45, 0.80, 0.12 * fade * hot * k),
        );
    }
    for p in &w.room.props {
        if p.kind != PropKind::Campfire {
            continue;
        }
        let c = vec2(p.rect.center().x, p.rect.bottom() - 6.0);
        let flick = 0.5 + 0.25 * (t * 9.0).sin() + 0.25 * (t * 13.7).sin();
        // 바닥 빛: 겹을 여럿 두어 가장자리가 스티커처럼 끊기지 않게(바깥일수록 옅게).
        for (i, (rx, ry, a)) in [
            (40.0, 22.0, 0.03),
            (30.0, 16.0, 0.04),
            (20.0, 11.0, 0.05),
            (11.0, 6.0, 0.06),
        ]
        .into_iter()
        .enumerate()
        {
            let warm = 0.55 + i as f32 * 0.06;
            draw_ellipse(
                c.x,
                c.y + 2.0,
                rx + flick,
                ry + flick * 0.5,
                0.0,
                Color::new(1.0, warm, 0.25 + i as f32 * 0.04, (a + 0.02 * flick) * k),
            );
        }
        // 불티: 넷이 위로 떠오르다 사라진다.
        for i in 0..4u32 {
            let ph = (t * 0.9 + hash01(i, 7)).fract();
            let x = c.x + (t * 3.0 + i as f32 * 1.7).sin() * 3.0 + (hash01(i, 8) - 0.5) * 6.0;
            let y = c.y - 6.0 - ph * 22.0;
            draw_rectangle(
                x.round(),
                y.round(),
                1.0,
                1.0,
                Color::new(1.0, 0.75, 0.35, (1.0 - ph) * k),
            );
        }
    }
    draw_fire_reflections(w, k);
    // 싸움의 빛(0383, PoE "fight light"): 센 타·받아치기의 터짐이 둘레를 잠깐 데운다 — 어둠 지도와 그림자는
    // `light_sources`의 `impact_lights`가 맡고, 여기서는 바닥에 남는 빛의 색만 옅게.
    for (pos, f) in impact_lights(w) {
        soft_glow(pos, 22.0, Color::new(1.0, 0.86, 0.55, 1.0), 0.16 * f * k);
    }
    for (x, y, d) in floor_decor(w, cam) {
        if d == Decor::Mushroom {
            let pulse = 0.6 + 0.4 * ((t * 2.0 + x * 0.1).sin());
            // 동심원 세 겹으로 가장자리를 풀어 은은하게(0100).
            for r in [16.0, 11.0, 6.0] {
                draw_circle(
                    x + 8.0,
                    y + 10.0,
                    r,
                    Color::new(0.35, 0.65, 1.0, 0.035 * pulse * k),
                );
            }
            // 바닥에 번지는 빛 웅덩이(사장 2026-12-02 "빛이 스테이지에도 잘 표현되었으면"): 어둠을 걷는 것만으로는 빛의 색이
            // 바닥에 남지 않는다 — 넓고 옅게 두 겹 더. 3/4 시점의 바닥이라 세로는 납작하게.
            for (rx, a) in [(34.0, 0.016), (24.0, 0.022)] {
                draw_ellipse(
                    x + 8.0,
                    y + 11.0,
                    rx,
                    rx * 0.62,
                    0.0,
                    Color::new(0.30, 0.60, 1.0, a * pulse * k),
                );
            }
        }
    }
    // 잠긴 문의 실과 빛(0094): 어둠 마스크 위에 더해 그려 어두운 심층에서도 막힌 문이 보인다.
    if w.room.door_anim > 0.0 {
        if let Some(g) = &w.room.grid {
            let ((x0, y0), (x1, y1)) = crate::view::cells(cam);
            for cy in y0..y1 {
                for cx in x0..x1 {
                    if g.get_i(cx, cy) == Cell::Door {
                        draw_root_gate(g, cx, cy, w.room.door_anim, t, true, sheet);
                    }
                }
            }
        }
    }
    // 문마다 내부 길가에 작은 야광버섯을 두어, 열린 입구도 어둠 속에서 찾기 쉽게 한다.
    if let Some(g) = &w.room.grid {
        for (i, p) in doorway_lamp_positions(g, cam, 8.0).into_iter().enumerate() {
            let pulse = 0.8 + 0.2 * (t * 3.0 + i as f32).sin();
            soft_glow(
                vec2(p.x.round(), (p.y - 2.0).round()),
                9.0,
                Color::new(0.20, 0.68, 0.95, 1.0),
                0.10 * pulse * k,
            );
            // 받은 그림(`den.png`)이 있으면 버섯 몸은 정렬 그리기(`Drawable::Lamp`)가 발 줄에 맞춰 그린다 — 여기서는 빛만.
            // 몸까지 여기서 그렸을 때는 늘 캐릭터 위에 얹혀 문 곁에 선 캐릭터를 가렸다(사장 2026-12-02).
            if art::has_den_art() {
                continue;
            }
            draw_rectangle(
                (p.x - 0.5).round(),
                (p.y - 1.0).round(),
                1.0,
                3.0,
                Color::new(0.35, 0.76, 0.84, 0.8 * k),
            );
            draw_rectangle(
                (p.x - 2.5).round(),
                (p.y - 3.0).round(),
                5.0,
                2.0,
                Color::new(0.22, 0.76, 0.98, 0.9 * pulse * k),
            );
            draw_rectangle(
                (p.x - 0.5).round(),
                (p.y - 3.0).round(),
                1.0,
                1.0,
                Color::new(0.82, 0.97, 1.0, 0.95 * pulse * k),
            );
        }
    }
    draw_ambient(w, cam, true);
    if light.is_some() {
        gl_use_default_material();
    }
}

/// 가장자리가 풀린 빛 무리: 같은 색 원 세 겹(바깥일수록 옅게). 원 하나를 한 번에 그리면 가장자리가 또렷해 빛이 아니라
/// "원판"으로 읽힌다 — 어두운 바닥 위의 파란 빛 한 겹은 회색 딱지였다(사장 2026-12-01 판정). `a`는 가운데의 세기.
pub(super) fn soft_glow(c: Vec2, r: f32, col: Color, a: f32) {
    for (k, w) in [(1.0, 0.22), (0.66, 0.36), (0.34, 0.60)] {
        draw_circle(c.x, c.y, r * k, Color::new(col.r, col.g, col.b, a * w));
    }
}

/// 이어진 문 칸을 한 입구로 묶고, 입구 안쪽 길가의 야광버섯 자리 하나를 돌려준다.
pub(super) fn doorway_lamp_positions(g: &Grid, cam: Vec2, margin: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    let scan_margin = margin + 16.0;
    let x0 = (((cam.x - scan_margin) / 16.0).floor() as i32).clamp(0, g.w as i32);
    let x1 = (((cam.x + crate::view::w() + scan_margin) / 16.0).ceil() as i32).clamp(0, g.w as i32);
    let y0 = (((cam.y - scan_margin) / 16.0).floor() as i32).clamp(0, g.h as i32);
    let y1 = (((cam.y + crate::view::h() + scan_margin) / 16.0).ceil() as i32).clamp(0, g.h as i32);
    for y in y0..y1 {
        for x in x0..x1 {
            if g.get_i(x, y) != Cell::Door {
                continue;
            }
            let Some((nx, ny)) = [(0, -1), (0, 1), (-1, 0), (1, 0)]
                .into_iter()
                .find(|(dx, dy)| g.get_i(x + dx, y + dy) == Cell::Floor)
            else {
                continue;
            };
            // 문 한 줄(두 칸 문도, 넓게 튼 문도, 0317)에 하나: 줄의 첫 칸에서만 세고, 줄 끝까지 가서 한가운데를 잰다.
            let (tx, ty) = (ny.abs(), nx.abs());
            if g.get_i(x - tx, y - ty) == Cell::Door {
                continue;
            }
            let mut len = 1;
            while g.get_i(x + tx * len, y + ty * len) == Cell::Door {
                len += 1;
            }
            let half = (len - 1) as f32 * 8.0;
            let center = vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0)
                + vec2(tx as f32, ty as f32) * half;
            // 버섯은 문 가장자리에서 5px 안쪽 곁에(두 칸 문이면 한가운데에서 11px), 방 안으로 14px.
            // 어느 곁인지는 예전 그대로: 위 문은 왼쪽, 아래 문은 오른쪽, 왼 문은 아래, 오른 문은 위.
            let side = (nx - ny) as f32;
            let pos = center
                + vec2(nx as f32, ny as f32) * 14.0
                + vec2(tx as f32, ty as f32) * side * (half + 3.0);
            if pos.x >= cam.x - margin
                && pos.x <= cam.x + crate::view::w() + margin
                && pos.y >= cam.y - margin
                && pos.y <= cam.y + crate::view::h() + margin
            {
                out.push(pos);
            }
        }
    }
    out
}

/// 빛 하나(0095): 자리·반지름·세기(0..1, 어둠을 얼마나 빼나).
pub struct LightSrc {
    pub pos: Vec2,
    pub radius: f32,
    pub strength: f32,
    pub kind: LightKind,
}

/// 빛의 갈래: 그림자를 드리우는가.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LightKind {
    /// 자리에 놓인 빛(야광버섯·모닥불·저장 지점·출구 …): 곁의 것들에 그림자를 드리운다.
    Lamp,
    /// 플레이어가 든 빛: 남에게는 그림자를 드리우고 제 몸에는 아니다.
    Carried,
    /// 읽히라고 걷어 주는 어둠(적·이웃의 몸 둘레): 빛이 아니라 그림자를 만들지 않는다.
    Aid,
}

/// 지금 화면 둘레의 빛. 어둠 지도와 그림자(빛 반대쪽으로 늘어남)가 같이 쓴다.
pub fn light_sources(w: &World, alpha: f32, cam: Vec2, player_radius: f32) -> Vec<LightSrc> {
    let t = w.time;
    let mut v = Vec::new();
    // 가장 깊은 곳(0162): 할매의 흰 빛과 매듭의 보라 빛.
    if let Some(d) = &w.deep {
        let rel = d.done_t.map(|x| (x / 1.6).clamp(0.0, 1.0)).unwrap_or(0.0);
        v.push(LightSrc {
            pos: d.center,
            radius: 96.0 + 90.0 * rel,
            strength: 0.9 + 0.6 * rel,
            kind: LightKind::Lamp,
        });
        for k in d.knots.iter().filter(|k| !k.cut) {
            v.push(LightSrc {
                pos: k.pos,
                radius: 36.0,
                strength: 0.55,
                kind: LightKind::Lamp,
            });
        }
    }
    // 아기들의 고치(0165): 흰 빛이 조금.
    for c in &w.hazards.cocoons {
        v.push(LightSrc {
            pos: *c,
            radius: 30.0,
            strength: 0.5,
            kind: LightKind::Lamp,
        });
    }
    // 길의 샘(0159): 어두운 굴에서도 샘이 먼저 보인다.
    if let Some(sp) = &w.spring {
        v.push(LightSrc {
            pos: sp.pos,
            radius: 46.0,
            strength: if sp.drunk { 0.4 } else { 0.65 },
            kind: LightKind::Lamp,
        });
    }
    // 플레이어(예전 어둠 막의 구멍과 같은 크기, 가운데는 거의 다 걷힌다).
    v.push(LightSrc {
        pos: lerp(w.player.prev_pos, w.player.pos, alpha),
        radius: player_radius,
        strength: 1.0,
        kind: LightKind::Carried,
    });
    // 어둠 속의 배우(사장 2026-12-02 "어두운 스테이지는 캐릭터들이 잘 보이지 않는다"): 적·길동무·이웃의 몸 둘레는 어둠을 걷는다.
    // 빛을 켜는 것이 아니라 어둠이 배우를 덮지 않게 하는 것 — 바닥은 어두운 채로 두고, 봐야 할 것만 읽히게 한다.
    // 세기는 그 지대 어둠의 몫: 옅은 어둠(뿌리 지대)에서 다 걷으면 적이 등불을 든 것처럼 바닥에 밝은 원이 생긴다.
    let dark = w.darkness().0;
    let aid = |pos: Vec2, body: f32| LightSrc {
        pos,
        radius: body * 1.3 + t::ACTOR_AID_R,
        strength: dark * t::ACTOR_AID,
        kind: LightKind::Aid,
    };
    for e in w.enemies.iter().filter(|e| e.alive) {
        v.push(aid(lerp(e.prev_pos, e.pos, alpha), e.radius()));
    }
    if let Some(n) = &w.npc {
        v.push(aid(lerp(n.prev_pos, n.pos, alpha), 6.0));
    }
    for n in &w.neighbors {
        v.push(aid(n.pos, 6.0));
    }
    for (x, y, d) in floor_decor(w, cam) {
        if d == Decor::Mushroom {
            let pulse = 0.85 + 0.15 * ((t * 2.0 + x * 0.1).sin());
            v.push(LightSrc {
                pos: vec2(x + 8.0, y + 10.0),
                radius: t::MUSH_LIGHT_R,
                strength: t::MUSH_LIGHT * pulse,
                kind: LightKind::Lamp,
            });
        }
    }
    for p in &w.room.props {
        if p.kind == PropKind::Campfire {
            let flick = 0.9 + 0.1 * (t * 9.0).sin();
            v.push(LightSrc {
                pos: vec2(p.rect.center().x, p.rect.bottom() - 6.0),
                radius: 80.0,
                strength: 0.95 * flick,
                kind: LightKind::Lamp,
            });
        }
    }
    for l in &w.loot {
        if l.kind == loot::LootKind::Glowbug {
            v.push(LightSrc {
                pos: lerp(l.prev_pos, l.pos, alpha),
                radius: 18.0,
                strength: 0.55,
                kind: LightKind::Lamp,
            });
        }
    }
    if let Some(g) = &w.room.grid {
        for pos in doorway_lamp_positions(g, cam, 40.0) {
            v.push(LightSrc {
                pos,
                radius: 38.0,
                strength: 0.65,
                kind: LightKind::Lamp,
            });
        }
        let (x0, y0) = (
            (cam.x / 16.0).floor() as i32 - 2,
            (cam.y / 16.0).floor() as i32 - 2,
        );
        for cy in y0..y0 + 16 {
            for cx in x0..x0 + 25 {
                let c = vec2(cx as f32 * 16.0 + 8.0, cy as f32 * 16.0 + 8.0);
                match g.get_i(cx, cy) {
                    Cell::Save => v.push(LightSrc {
                        pos: c,
                        radius: 44.0,
                        strength: 0.7,
                        kind: LightKind::Lamp,
                    }),
                    Cell::Exit => v.push(LightSrc {
                        pos: c,
                        radius: 34.0,
                        strength: 0.65,
                        kind: LightKind::Lamp,
                    }),
                    Cell::Door if w.room.door_anim > 0.0 => v.push(LightSrc {
                        pos: c,
                        radius: 22.0,
                        strength: 0.4 * w.room.door_anim,
                        kind: LightKind::Lamp,
                    }),
                    _ => {}
                }
            }
        }
    }
    for (pos, f) in impact_lights(w) {
        v.push(LightSrc {
            pos,
            radius: t::IMPACT_LIGHT_R,
            strength: t::IMPACT_LIGHT * f,
            kind: LightKind::Lamp,
        });
    }
    v
}

/// 싸움의 빛(0383): 센 타의 충격·받아치기 터짐(팩 그림 `FxKind::Sheet`)마다 (자리, 남은 세기 0..1).
/// 그림이 없는 판에서도 같은 자리에 같은 빛이 서도록 그림이 아니라 효과 목록을 본다. 짧게(효과 길이) 확 꺼진다.
pub(super) fn impact_lights(w: &World) -> impl Iterator<Item = (Vec2, f32)> + '_ {
    w.juice.fx.iter().filter_map(|f| match f.kind {
        // 센 타의 앞 칸만 쓴 충격 그림(0403)은 빛을 더하지 않는다 — 같은 자리의 `Flash`가 이미 밝힌다.
        world::FxKind::Sheet {
            vfx: v @ (crate::vfx::Vfx::Impact | crate::vfx::Vfx::Parry),
            ..
        } if f.dur >= v.dur() - 1e-3 => {
            let left = (1.0 - f.time / f.dur.max(0.01)).clamp(0.0, 1.0);
            // 받아치기는 센 타의 반만 밝힌다(0394) — 반짝 터짐 위에 빛까지 겹쳐 과했다.
            let k = if v == crate::vfx::Vfx::Parry {
                t::PARRY_LIGHT_MUL
            } else {
                1.0
            };
            Some((f.pos, left * left * k))
        }
        // 센 타의 빛(0398): 충격 그림은 벽 쿵으로 갔고, 센 타는 그림 없는 빛만 둔다.
        world::FxKind::Flash => {
            let left = (1.0 - f.time / f.dur.max(0.01)).clamp(0.0, 1.0);
            Some((f.pos, left * left))
        }
        _ => None,
    })
}

/// 물에 비친 빛(0383, PoE의 물 반사를 도트로 — KB: 반사는 빛의 자리에서 셈하고, 보는 쪽(3/4 시점의 아래)으로 길게,
/// 물결 마루에서만 빛난다). 빛 아래쪽 물 칸 위에 더하기 빛의 짧은 가로 조각을 두 줄마다 — 멀수록 좁고 옅고 많이 흔들린다.
/// 모닥불은 따뜻하게 길게, 야광버섯은 푸르게 짧게. 어둠이 짙을수록 진하다(밝은 낮엔 물빛이 덮는다). 물 칸 밖으로는 넘치지 않는다.
fn draw_fire_reflections(w: &World, k: f32) {
    let dark = w.darkness().0;
    if dark < 0.05 {
        return;
    }
    let mut glows: Vec<(Vec2, f32, Color)> = w
        .room
        .props
        .iter()
        .filter(|p| p.kind == PropKind::Campfire)
        .map(|p| {
            (
                vec2(p.rect.center().x, p.rect.bottom() - 6.0),
                t::FIRE_REFLECT_REACH,
                Color::new(1.0, 0.72, 0.32, t::FIRE_REFLECT),
            )
        })
        .collect();
    let cam = w.adv.cam;
    for (x, y, d) in floor_decor(w, cam) {
        if d == Decor::Mushroom {
            glows.push((
                vec2(x + 8.0, y + 10.0),
                t::FIRE_REFLECT_REACH * 0.5,
                Color::new(0.35, 0.65, 1.0, t::FIRE_REFLECT * 0.6),
            ));
        }
    }
    if glows.is_empty() {
        return;
    }
    let t = w.time;
    for (c, reach, col) in glows {
        for wc in w.room.water_cells() {
            if (wc.x - c.x).abs() > 8.0 + 10.0 || wc.y + 8.0 < c.y + 2.0 || wc.y - 8.0 > c.y + reach
            {
                continue;
            }
            let (cx0, cx1) = (wc.x - 8.0, wc.x + 8.0);
            let mut y = (wc.y - 8.0).max(c.y + 2.0).round();
            if y as i32 % 2 != 0 {
                y += 1.0;
            }
            while y < wc.y + 8.0 {
                let f = 1.0 - (y - c.y) / reach;
                // 물결 마루가 아닌 줄은 쉰다(조각이 흘러가며 깜빡인다).
                if f > 0.0 && (t * 3.0 + y * 1.3).sin() > -0.35 {
                    let half = (1.0 + 5.0 * f) * (0.65 + 0.35 * (t * 2.6 + y * 0.9).sin());
                    let mid = c.x + (t * 1.8 + y * 0.45).sin() * (0.5 + 2.5 * (1.0 - f));
                    let (x0, x1) = ((mid - half).round().max(cx0), (mid + half).round().min(cx1));
                    if x1 > x0 {
                        draw_rectangle(
                            x0,
                            y,
                            x1 - x0,
                            1.0,
                            Color::new(col.r, col.g, col.b, col.a * f * dark * k),
                        );
                    }
                }
                y += 2.0;
            }
        }
    }
}

/// 발이 `foot`인 것에 그림자를 드리우는 빛 둘(센 것부터): (진하기 0..1, 눕는 벡터 — `shade::sun_shear`의 k).
/// `own`: 플레이어 제 몸이면 든 빛은 뺀다. 읽힘용 어둠 걷기(`Aid`)는 빛이 아니라 그림자가 없다.
/// 진하기는 셋째 빛의 세기를 뺀 값이다: 둘째와 셋째가 자리를 바꿀 때 둘 다 0이라 그림자가 튀지 않고,
/// 사방에서 고르게 비추는 자리(버섯 한가운데)는 실제처럼 그림자가 옅어진다.
pub(super) fn lamp_casts(
    lights: &[LightSrc],
    foot: Vec2,
    own: bool,
    sunlit: f32,
) -> [Option<(f32, Vec2)>; 2] {
    // 해가 드는 곳일수록 놓인 빛의 그림자는 옅다(가장 센 빛 = 해의 그림자가 가장 진하게 남는다).
    let dim = 1.0 - sunlit * t::SUNLIT_LAMP_DIM;
    let mut seen: Vec<(f32, Vec2)> = lights
        .iter()
        .filter(|l| match l.kind {
            LightKind::Lamp => true,
            LightKind::Carried => !own,
            LightKind::Aid => false,
        })
        .filter_map(|l| {
            let dist = (foot - l.pos).length();
            let reach = l.radius * t::LAMP_SHADOW_REACH;
            if dist < 3.0 || dist > reach {
                return None;
            }
            let k = (1.0 - dist / reach) * l.strength;
            (k > 0.0).then(|| (k, crate::shade::cast_dir(foot, l.pos, reach)))
        })
        .collect();
    seen.sort_by(|a, b| b.0.total_cmp(&a.0));
    let floor = seen.get(2).map_or(0.0, |s| s.0);
    let pick = |i: usize| {
        seen.get(i).and_then(|&(k, dir)| {
            let a = ((k - floor) * t::LAMP_SHADOW_GAIN).min(t::LAMP_SHADOW_MAX) * dim;
            (a >= 0.03).then_some((a, dir))
        })
    };
    [pick(0), pick(1)]
}

/// 하늘빛 그림자의 진하기(0312): 굴에도 그림자 없는 자리는 없다 — 곁에 빛이 없으면 `sky`(지대의 `Biome::sky_shadow`) 그대로,
/// 센 빛(놓인 빛·모닥불 `fires`·남이 든 빛) 곁일수록 옅어진다(그 빛의 그림자가 맡는다 — 해가 드는 곳 `sunlit`에서는 놓인 빛이 덜 메운다). 방향은 `shade::sky_dir`.
pub(super) fn sky_cast(
    lights: &[LightSrc],
    fires: &[Vec2],
    sky: f32,
    sunlit: f32,
    foot: Vec2,
    own: bool,
) -> Option<f32> {
    if sky <= 0.0 {
        return None;
    }
    let lamps = lights
        .iter()
        .filter(|l| match l.kind {
            LightKind::Lamp => true,
            LightKind::Carried => !own,
            LightKind::Aid => false,
        })
        .map(|l| (1.0 - (foot - l.pos).length() / (l.radius * t::LAMP_SHADOW_REACH)) * l.strength)
        // 해가 드는 곳에서는 버섯 빛이 해의 그림자를 다 메우지 못한다(모닥불은 제 패스가 맡으니 그대로 메운다).
        .map(|k| k * (1.0 - sunlit * t::SUNLIT_FILL_DIM).max(0.0));
    let fires = fires
        .iter()
        .map(|f| 1.0 - (foot - *f).length() / t::FIRE_SHADOW_REACH);
    let fill = lamps.chain(fires).fold(0.0f32, f32::max);
    let a = sky * (1.0 - (fill * t::SKY_SHADOW_FILL).min(1.0));
    (a >= 0.03).then_some(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, y: f32, kind: LightKind) -> LightSrc {
        LightSrc {
            pos: vec2(x, y),
            radius: 60.0,
            strength: 1.0,
            kind,
        }
    }

    #[test]
    fn lamp_shadows_point_away_and_fade_with_distance() {
        let near = lamp_casts(
            &[lamp(0.0, 0.0, LightKind::Lamp)],
            vec2(20.0, 0.0),
            false,
            0.0,
        );
        let far = lamp_casts(
            &[lamp(0.0, 0.0, LightKind::Lamp)],
            vec2(55.0, 0.0),
            false,
            0.0,
        );
        let (a_near, dir) = near[0].unwrap();
        let (a_far, _) = far[0].unwrap();
        assert!(dir.x > 0.0, "빛 반대쪽으로 눕는다");
        assert!(a_near > a_far, "멀수록 옅다");
        assert!(near[1].is_none());
        // 닿는 거리 밖은 그림자가 없다.
        let out = lamp_casts(
            &[lamp(0.0, 0.0, LightKind::Lamp)],
            vec2(200.0, 0.0),
            false,
            0.0,
        );
        assert!(out[0].is_none());
    }

    #[test]
    fn two_lamps_cast_two_shadows_and_even_light_casts_none() {
        let two = [
            lamp(-50.0, 0.0, LightKind::Lamp),
            lamp(60.0, 0.0, LightKind::Lamp),
        ];
        let c = lamp_casts(&two, Vec2::ZERO, false, 0.0);
        let (a0, d0) = c[0].unwrap();
        let (a1, d1) = c[1].unwrap();
        assert!(a0 > a1, "가까운 빛의 그림자가 더 진하다");
        assert!(d0.x > 0.0 && d1.x < 0.0, "빛마다 반대쪽으로");
        // 같은 거리의 빛 셋: 셋째의 세기를 빼면 남는 것이 없다 — 자리 바꿈에서 튀지 않는다.
        let three = [
            lamp(-30.0, 0.0, LightKind::Lamp),
            lamp(30.0, 0.0, LightKind::Lamp),
            lamp(0.0, 30.0, LightKind::Lamp),
        ];
        assert_eq!(lamp_casts(&three, Vec2::ZERO, false, 0.0), [None, None]);
    }

    #[test]
    fn no_spot_is_without_a_shadow() {
        // 곁에 빛이 없으면 하늘빛 그림자가 그대로, 센 빛 곁에서는 옅어지거나 그 빛에 맡긴다.
        assert_eq!(sky_cast(&[], &[], 0.2, 0.0, Vec2::ZERO, false), Some(0.2));
        let l = [lamp(10.0, 0.0, LightKind::Lamp)];
        assert_eq!(sky_cast(&l, &[], 0.2, 0.0, Vec2::ZERO, false), None);
        assert!(lamp_casts(&l, Vec2::ZERO, false, 0.0)[0].is_some());
        let far = sky_cast(&l, &[], 0.2, 0.0, vec2(60.0, 0.0), false).unwrap();
        assert!(far > 0.03 && far < 0.2);
        // 제가 든 빛은 제 하늘빛 그림자를 지우지 않는다. 밝은 곳(0)은 해 그림자가 따로 맡는다.
        let own = [lamp(0.0, 0.0, LightKind::Carried)];
        assert_eq!(sky_cast(&own, &[], 0.2, 0.0, Vec2::ZERO, true), Some(0.2));
        assert_eq!(sky_cast(&[], &[], 0.0, 0.0, Vec2::ZERO, false), None);
    }

    #[test]
    fn the_sun_casts_the_strongest_shadow_where_it_reaches() {
        // 설문 2026-12-02: "태양이 가장 강하니 나머지 그림자는 옅은 식이어야". 해가 드는 지대일수록 버섯 그림자는 옅고
        // 버섯 곁에서도 하늘빛 그림자가 남는다. 해가 닿지 않는 곳(0)은 버섯 그림자가 그대로다.
        use crate::biome::Biome;
        let l = [lamp(25.0, 0.0, LightKind::Lamp)];
        let deep = lamp_casts(&l, Vec2::ZERO, false, Biome::Deep.sunlit())[0]
            .unwrap()
            .0;
        let roots = lamp_casts(&l, Vec2::ZERO, false, Biome::Roots.sunlit())[0]
            .unwrap()
            .0;
        assert!(roots < deep * 0.6);
        let sky = sky_cast(
            &l,
            &[],
            Biome::Roots.sky_shadow(),
            Biome::Roots.sunlit(),
            Vec2::ZERO,
            false,
        )
        .unwrap();
        assert!(
            sky > roots,
            "해가 드는 곳은 하늘빛 그림자가 버섯 그림자보다 진하다"
        );
        // 지대 차례: 해가 셀수록 하늘빛 그림자는 진하고, 겹쳐도 한도를 넘지 않게 버섯 그림자의 천장은 한도 아래.
        assert!(Biome::Roots.sky_shadow() > Biome::Water.sky_shadow());
        assert!(Biome::Water.sky_shadow() > Biome::Deep.sky_shadow());
        assert!(Biome::Deep.sky_shadow() > 0.0);
        assert!(t::LAMP_SHADOW_MAX < t::LAMP_SHADE_CAP);
    }

    #[test]
    fn carried_light_spares_its_carrier_and_aid_casts_nothing() {
        let l = [
            lamp(10.0, 0.0, LightKind::Carried),
            lamp(-10.0, 0.0, LightKind::Aid),
        ];
        assert_eq!(lamp_casts(&l, Vec2::ZERO, true, 0.0), [None, None]);
        let c = lamp_casts(&l, Vec2::ZERO, false, 0.0);
        assert!(c[0].is_some() && c[1].is_none());
    }

    #[test]
    fn doorway_lamps_mark_each_two_tile_entry_once() {
        let mut g = Grid::filled(9, 9, Cell::Wall);
        for y in 1..8 {
            for x in 1..8 {
                g.set(x, y, Cell::Floor);
            }
        }
        for x in 4..=5 {
            g.set(x, 0, Cell::Door);
            g.set(x, 8, Cell::Door);
        }
        for y in 3..=4 {
            g.set(0, y, Cell::Door);
            g.set(8, y, Cell::Door);
        }

        let lamps = doorway_lamp_positions(&g, Vec2::ZERO, 8.0);
        assert_eq!(lamps.len(), 4);
        for expected in [
            vec2(69.0, 22.0),
            vec2(91.0, 122.0),
            vec2(22.0, 75.0),
            vec2(122.0, 53.0),
        ] {
            assert!(lamps.contains(&expected), "missing lamp at {expected:?}");
        }
    }

    #[test]
    fn doorway_lamps_only_include_entries_near_the_camera() {
        let mut g = Grid::filled(100, 60, Cell::Wall);
        for y in 1..59 {
            for x in 1..99 {
                g.set(x, y, Cell::Floor);
            }
        }
        for x in [10, 11, 80, 81] {
            g.set(x, 0, Cell::Door);
        }

        assert_eq!(
            doorway_lamp_positions(&g, Vec2::ZERO, 8.0),
            vec![vec2(165.0, 22.0)]
        );
    }
}
