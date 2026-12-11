//! 화면을 휘는 충격 고리(0383 — PoE 렌더러에서 배운 "화면 굽힘", KB `reference/rendering/path-of-exile-renderer-sannikov.md`).
//!
//! 월드를 다 그린 렌더 타깃을 올릴 때, 퍼지는 고리 자리의 점을 고리 바깥쪽으로 민 자리에서 읽는다. 도트 그림이라 두 가지를 지킨다:
//! 미는 양은 **정수 점**으로 끊고(반 점을 밀면 점이 찢기고 번진다), 한 점(텍셀) 안에서는 같은 값을 쓴다(셈을 텍셀 가운데에서) —
//! 그래서 휘는 동안에도 점 격자는 그대로고, 고리 띠의 점들이 한두 점씩 통째로 밀린다. 기울기는 0.6쯤 아래로(`SHOCK_WIDTH`).
//! 설정의 "흔들림" 배율을 따른다(0이면 없다).

use super::*;

/// 한 번에 휘는 고리 수(셰이더의 칸 수와 같다).
pub(super) const SHOCKS: usize = 4;

pub(super) fn shock_material() -> Option<Material> {
    const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;
    varying vec2 uv;
    uniform mat4 Model;
    uniform mat4 Projection;
    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        uv = texcoord;
    }"#;
    // 렌더 타깃 점 좌표 q(위가 0)에서 고리마다 미는 양을 더하고, 정수로 끊어 그 자리에서 읽는다.
    // 모양은 x·e^(-x²)(x = (거리 - 반지름) / 두께): 고리 안쪽은 밖으로, 바깥쪽은 안으로 — 고리에 그림이 모인다.
    // highp는 GLES2 조각 셰이더에서 선택 사항이라, 없는 기기에서는 컴파일이 실패해 효과가 통째로 빠졌다(0389) — 있으면 highp, 없으면 mediump.
    const FRAGMENT: &str = r#"#version 100
    #ifdef GL_FRAGMENT_PRECISION_HIGH
    precision highp float;
    #else
    precision mediump float;
    #endif
    varying vec2 uv;
    uniform sampler2D Texture;
    uniform vec2 Size;
    uniform float Flip;
    uniform float Width;
    uniform vec4 S0;
    uniform vec4 S1;
    uniform vec4 S2;
    uniform vec4 S3;
    vec2 push(vec2 q, vec4 s) {
        if (s.w <= 0.0) return vec2(0.0);
        vec2 d = q - s.xy;
        float l = length(d);
        if (l < 0.5) return vec2(0.0);
        float x = (l - s.z) / Width;
        return d / l * s.w * 2.33 * x * exp(-x * x);
    }
    void main() {
        vec2 p = uv * Size;
        vec2 q = vec2(p.x, mix(p.y, Size.y - p.y, Flip));
        vec2 qc = floor(q) + 0.5;
        vec2 off = push(qc, S0) + push(qc, S1) + push(qc, S2) + push(qc, S3);
        off = floor(off + 0.5);
        vec2 r = q + off;
        vec2 pr = vec2(r.x, mix(r.y, Size.y - r.y, Flip));
        gl_FragColor = texture2D(Texture, pr / Size);
    }"#;
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("Size", UniformType::Float2),
                UniformDesc::new("Flip", UniformType::Float1),
                UniformDesc::new("Width", UniformType::Float1),
                UniformDesc::new("S0", UniformType::Float4),
                UniformDesc::new("S1", UniformType::Float4),
                UniformDesc::new("S2", UniformType::Float4),
                UniformDesc::new("S3", UniformType::Float4),
            ],
            ..Default::default()
        },
    )
    .ok()
}

/// 이번 프레임의 고리들(렌더 타깃 점 좌표 x·y, 반지름, 미는 폭). `origin`은 렌더 타깃 왼쪽 위의 월드 자리.
/// 함께 치기의 충격(`FxKind::Shock`)과 주인의 충격파(토끼풀 발 구르기·무무 꼬리 물결 `Wave`). 센 것부터 넷까지.
pub(super) fn collect(w: &World, origin: Vec2, mul: f32) -> [Vec4; SHOCKS] {
    let mut v: Vec<Vec4> = Vec::new();
    if mul > 0.0 {
        for f in &w.juice.fx {
            if let FxKind::Shock { r1 } = f.kind {
                let p = (f.time / f.dur.max(0.01)).clamp(0.0, 1.0);
                let r = r1 * (1.0 - (1.0 - p) * (1.0 - p));
                let at = f.pos - origin;
                v.push(vec4(at.x, at.y, r, t::SHOCK_AMP * (1.0 - p) * mul));
            }
        }
        // 소금쟁이의 작은 물결은 빼고 주인 것만(토끼풀의 충격파, 무무의 꼬리 물결 — 물결 그림이지만 더 크다).
        for wv in w
            .hazards
            .waves
            .iter()
            .filter(|wv| !wv.ripple || wv.r > t::RIPPLE_R)
        {
            let p = (wv.time / wv.dur.max(0.01)).clamp(0.0, 1.0);
            let at = wv.pos - origin;
            v.push(vec4(
                at.x,
                at.y,
                wv.radius(),
                t::SHOCK_AMP * 0.75 * (1.0 - p) * mul,
            ));
        }
    }
    v.sort_by(|a, b| b.w.total_cmp(&a.w));
    let mut out = [Vec4::ZERO; SHOCKS];
    for (o, s) in out.iter_mut().zip(v) {
        *o = s;
    }
    out
}
