//! 그림자: 해 그림자 행렬, 모닥불 그림자, 실루엣 재질, 그림자 패스 표시.

use super::*;

thread_local! {
    /// 그림자 패스 중인가(0106): 그리기 함수 안의 빛·표시(거품·별·고리·Z·체력 점·빛 알갱이)는 그림자를 드리우지 않는다.
    pub(super) static SHADOW_PASS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 지금 그림자 모양만 모으는 중이면 참. 빛·표시·바닥에 깔린 것은 이때 그리지 않는다.
pub(super) fn shadow_pass() -> bool {
    SHADOW_PASS.with(|c| c.get())
}

/// 그림자 패스의 빛(0103): 가장 가까운 모닥불 자리(불 밑동)와 밝은 곳인지.
#[derive(Clone, Copy)]
pub(super) struct ShadowLight {
    pub(super) fire: Option<Vec2>,
    pub(super) bright: bool,
}

/// 그림자 패스의 갈래: 해·모닥불(한 빛, 한 가지 진하기 — 0102·0103)이거나 굴의 빛들(물체마다 센 빛 둘, 빛마다 진하기 — 도장 둘).
#[derive(Clone, Copy)]
pub(super) enum Shade<'a> {
    Sun(ShadowLight),
    Lamps(&'a LampPass<'a>),
}

/// 굴의 빛 그림자 패스가 보는 것: 그림자를 드리우는 빛들, 모닥불 자리(하늘빛 그림자를 옅게 할 때만), 하늘빛 그림자의 진하기,
/// 도장 셋(채널 0 = 가장 센 빛 · 1 = 둘째 빛 · 2 = 하늘빛).
pub(super) struct LampPass<'a> {
    pub(super) lights: &'a [LightSrc],
    pub(super) fires: &'a [Vec2],
    pub(super) sky: f32,
    /// 해가 얼마나 드는 곳인가(`Biome::sunlit`) — 셀수록 놓인 빛의 그림자가 옅다.
    pub(super) sunlit: f32,
    pub(super) stamps: &'a [Material; 3],
}

/// 장소의 모닥불 자리(불 밑동, 빛 자리와 같다).
pub fn campfires(w: &World) -> Vec<Vec2> {
    w.room
        .props
        .iter()
        .filter(|p| p.kind == PropKind::Campfire)
        .map(|p| vec2(p.rect.center().x, p.rect.bottom() - 6.0))
        .collect()
}

// 해·모닥불 그림자 모델(방향·길이·행렬·색)은 `crate::shade`(0170 R-소: 지도 굽기도 쓰므로 렌더 아래에 둔다).
pub use crate::shade::{shadow_dir, sun_shear};

/// 실루엣 재질(해 그림자, 0102): 그린 자리(알파가 있는 곳)를 모두 같은 그림자 색(`SUN_SHADE`)으로. 진하기는 정점 색 알파.
pub(super) fn silhouette_material() -> Option<Material> {
    const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    varying lowp vec2 uv;
    varying lowp vec4 color;
    uniform mat4 Model;
    uniform mat4 Projection;
    varying highp vec2 world;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
        world = position.xy;
    }"#;
    // Fire = (불 x, 불 y, 닿는 거리, 어두운 곳이면 1): 어두운 곳은 불에서 멀수록 옅게(0103).
    // Fade = 옅어지기 시작·다 사라지는 거리(닿는 거리의 비율, t::FIRE_SHADOW_FADE).
    const FRAGMENT: &str = r#"#version 100
    precision mediump float;
    varying lowp vec4 color;
    varying lowp vec2 uv;
    varying highp vec2 world;
    uniform sampler2D Texture;
    uniform vec4 Fire;
    uniform vec2 Fade;
    void main() {
        // 반투명(빛 원·잔상·옅은 고리)은 그림자를 드리우지 않는다: 반쯤 넘게 채운 점만 모양으로 친다(0106).
        float a = step(0.5, texture2D(Texture, uv).a);
        float d = distance(world, Fire.xy);
        float fade = mix(1.0, 1.0 - smoothstep(Fade.x * Fire.z, Fade.y * Fire.z, d), Fire.w);
        gl_FragColor = vec4(0.10, 0.06, 0.14, a * color.a * fade);
    }"#;
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(macroquad::miniquad::BlendState::new(
                    macroquad::miniquad::Equation::Add,
                    macroquad::miniquad::BlendFactor::Value(
                        macroquad::miniquad::BlendValue::SourceAlpha,
                    ),
                    macroquad::miniquad::BlendFactor::OneMinusValue(
                        macroquad::miniquad::BlendValue::SourceAlpha,
                    ),
                )),
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("Fire", UniformType::Float4),
                UniformDesc::new("Fade", UniformType::Float2),
            ],
            ..Default::default()
        },
    )
    .ok()
}

/// 굴의 빛 그림자 도장(사장 2026-12-02): 눕힌 모양을 렌더 타깃의 한 채널(`channel` 0 = 빨강 · 1 = 초록 · 2 = 파랑)에 그 그림자의 진하기
/// (`Strength`)로 찍는다. 섞지 않고 덮어쓴다 — 한 몸을 여러 번 겹쳐 찍어도(위아래 1px 메우기·몸 + 무기) 더 진해지지 않는다.
/// 채널을 나누는 까닭: 가장 센 빛·둘째 빛·하늘빛의 그림자를 따로 모아야, 얹을 때 서로 겹친 자리만 더 어둡게 할 수 있다.
pub(super) fn stamp_material(channel: usize) -> Option<Material> {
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
    // 반투명(빛 원·잔상·사라지는 몸)은 그림자를 드리우지 않는다: 반쯤 넘게 채운 점만 모양으로 친다(0106).
    const FRAGMENT: &str = r#"#version 100
    precision mediump float;
    varying lowp vec4 color;
    varying lowp vec2 uv;
    uniform sampler2D Texture;
    uniform float Strength;
    void main() {
        if (texture2D(Texture, uv).a * color.a < 0.5) discard;
        gl_FragColor = vec4(Strength);
    }"#;
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: None,
                color_write: (channel == 0, channel == 1, channel == 2, false),
                ..Default::default()
            },
            uniforms: vec![UniformDesc::new("Strength", UniformType::Float1)],
            ..Default::default()
        },
    )
    .ok()
}

/// 도장으로 모은 그림자 지도를 바닥에 얹는 재질: 빨강·초록 = 두 빛의 그림자, 파랑 = 하늘빛의 그림자. 겹친 자리는 그 빛들이 다
/// 가려진 자리라 더 어둡다(1 − (1 − r)(1 − g)(1 − b), `LAMP_SHADE_CAP`까지). 색은 해 그림자와 같다(`SUN_SHADE`).
pub(super) fn lamp_shade_material() -> Option<Material> {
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
    precision mediump float;
    varying lowp vec4 color;
    varying lowp vec2 uv;
    uniform sampler2D Texture;
    uniform float Cap;
    void main() {
        vec4 s = texture2D(Texture, uv);
        float a = min(1.0 - (1.0 - s.r) * (1.0 - s.g) * (1.0 - s.b), Cap);
        gl_FragColor = vec4(0.10, 0.06, 0.14, a * color.a);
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
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            uniforms: vec![UniformDesc::new("Cap", UniformType::Float1)],
            ..Default::default()
        },
    )
    .ok()
}

/// 어둠 빼기 재질(0095): 어둠 지도에서 그린 만큼 알파를 뺀다(결과 = 바탕 − 그림, 0 아래는 0).
pub(super) fn cut_material() -> Option<Material> {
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
    use macroquad::miniquad::{BlendFactor, BlendState, Equation};
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::ReverseSubtract,
                    BlendFactor::One,
                    BlendFactor::One,
                )),
                alpha_blend: Some(BlendState::new(
                    Equation::ReverseSubtract,
                    BlendFactor::One,
                    BlendFactor::One,
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .ok()
}

/// 굴에서 그림자를 드리우는 빛(0095): 화면 둘레의 빛에서, 모양 그림자(`draw_sun_shadows`, 0103)가 따로 맡는 모닥불은 뺀다
/// (`fire_silhouettes`) — 한 빛은 한 방식만. 밝은 곳은 통째로 해 그림자에 맡겨 빈 목록이다(0106: 낮에는 버섯·저장 지점·반딧불
/// 같은 약한 빛이 그림자를 만들지 않는다).
pub(super) fn cast_lights(
    w: &World,
    alpha: f32,
    cam: Vec2,
    fire_silhouettes: bool,
) -> Vec<LightSrc> {
    let (dark, radius) = w.biome.darkness();
    if dark <= 0.0 && fire_silhouettes {
        return Vec::new();
    }
    let fires = if fire_silhouettes {
        campfires(w)
    } else {
        Vec::new()
    };
    let mut lights = light_sources(w, alpha, cam, radius);
    lights.retain(|l| {
        // 밝은 들판에서는 플레이어가 든 빛이 없다(어둠이 없으니 비추는 빛이 아니다).
        !(dark <= 0.0 && l.kind == LightKind::Carried)
            && !fires.iter().any(|f| (l.pos - *f).length() < 0.5)
    });
    lights
}

/// 빛 반대쪽으로 늘어나는 타원 그림자(0095) — 모양 그림자 재질을 못 만들었을 때의 대신. 보통은 `Renderer::draw_lamp_shadows`가
/// 같은 빛으로 스프라이트 모양 그림자를 드리운다. 바닥 위(정렬 그리기 전)에 그려 어둠 지도가 함께 덮는다.
pub(super) fn draw_cast_shadows(w: &World, alpha: f32, lights: &[LightSrc]) {
    let pp = lerp(w.player.prev_pos, w.player.pos, alpha);
    let mut casters: Vec<(Vec2, f32, bool)> = vec![(pp + vec2(0.0, 6.0), 6.0, true)];
    for e in &w.enemies {
        if e.alive {
            let q = lerp(e.prev_pos, e.pos, alpha);
            casters.push((q + vec2(0.0, e.radius() * 0.8), e.radius(), false));
        }
    }
    if let Some(n) = &w.npc {
        let q = lerp(n.prev_pos, n.pos, alpha);
        casters.push((q + vec2(0.0, 6.0), 6.0, false));
    }
    for (foot, size, is_player) in casters {
        // 가장 센 빛 둘만(0149): 버섯이 많은 방에서 빛마다 하나씩 그리면 발밑에서 별처럼 뾰족하게 뻗었다.
        for (k, dir) in lamp_casts(lights, foot, is_player, w.biome.sunlit())
            .into_iter()
            .flatten()
        {
            // 바닥 위 타원을 세로 절반으로 눌러 그린다(0150): 3/4 시점에서 바닥은 세로가 반이다.
            let dir = dir.normalize_or(vec2(1.0, 0.0));
            let g = vec2(dir.x, dir.y * 2.0).normalize_or(vec2(1.0, 0.0));
            let along = size * 0.45 + 4.0 * k + 2.0;
            let across = size * 0.6 + 1.0;
            let (rx, ry, ang) = ground_ellipse(g, along, across);
            let c = foot + vec2(g.x, g.y * 0.5) * (along * 0.8);
            // 가장자리를 한 겹 옅게 둘러 끝이 뾰족하지 않게.
            draw_ellipse(
                c.x.round(),
                c.y.round(),
                rx + 1.5,
                ry + 1.0,
                ang,
                Color::new(0.03, 0.01, 0.05, k * 0.45),
            );
            draw_ellipse(
                c.x.round(),
                c.y.round(),
                rx,
                ry,
                ang,
                Color::new(0.03, 0.01, 0.05, k * 0.6),
            );
        }
    }
}

// ---- 내려가는 전환: 지층 단면(0156) ---------------------------------------
