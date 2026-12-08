//! 걷는 지도 그림(T1·P5, `atlas.rs` · 0332): 종이 · 열린 길의 띠 · 자리 그림(아는 정도마다) · 소문 쪽지 · 개울과 떠내려가는 가지 ·
//! 걷는 둘. 라미의 그림 조각 원본이 오기 전까지 자리 그림은 코드로 찍는다(선은 1px 점을 찍어 게임 픽셀 그대로).
//! 좌표는 다 자란 지도의 px — 화면 패스에서 게임 픽셀 배율의 행렬을 얹고 그린다(안내 그림 `draw_help_pic`의 방식).

use super::*;
use crate::atlas::{self, Know, Look, Lore, PathKind, Walk, PATHS, SITES};
use crate::equipment::Character;

/// 그리는 데 필요한 것(장면이 들고 있다).
pub struct AtlasView<'a> {
    pub walk: &'a Walk,
    pub lore: &'a Lore,
    pub time: f32,
    pub who: Character,
}

const PAPER: Color = Color::new(0.93, 0.89, 0.78, 1.0);
const GRAIN: Color = Color::new(0.86, 0.81, 0.69, 1.0);
const PENCIL: Color = Color::new(0.55, 0.52, 0.48, 1.0);
const INK: Color = Color::new(0.36, 0.25, 0.17, 1.0);
const ROAD: Color = Color::new(0.83, 0.72, 0.52, 1.0);
const WATER_INK: Color = Color::new(0.33, 0.52, 0.70, 1.0);
const LEAF: Color = Color::new(0.42, 0.62, 0.32, 1.0);
const WASH: Color = Color::new(0.62, 0.80, 0.50, 0.45);

fn dot(p: Vec2, size: f32, c: Color) {
    draw_rectangle(
        (p.x - size / 2.0).round(),
        (p.y - size / 2.0).round(),
        size,
        size,
        c,
    );
}

/// 꺾은선을 따라 1px마다 점을 찍는다. `dash`가 있으면 (켬, 끔) px.
fn stroke(points: &[Vec2], size: f32, c: Color, dash: Option<(f32, f32)>) {
    let len = atlas::polyline_len(points);
    let mut d = 0.0;
    while d <= len {
        let on = dash.is_none_or(|(a, b)| d.rem_euclid(a + b) < a);
        if on {
            dot(atlas::along(points, d), size, c);
        }
        d += 1.0;
    }
}

fn ring(c: Vec2, r: f32, col: Color, dashed: bool) {
    let n = (r * 6.3) as i32;
    for i in 0..n {
        if dashed && (i / 2) % 2 == 1 {
            continue;
        }
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        dot(c + Vec2::from_angle(a) * r, 1.0, col);
    }
}

/// 자리 그림(16px 남짓, 코드 그림). `a`는 진하기(흐린 윤곽은 낮게).
fn site_icon(look: Look, at: Vec2, a: f32, t: f32) {
    let c = |col: Color| Color::new(col.r, col.g, col.b, col.a * a);
    let p = at.round();
    match look {
        Look::Village => {
            draw_rectangle(p.x - 1.0, p.y - 2.0, 3.0, 8.0, c(INK));
            draw_circle(p.x + 0.5, p.y - 6.0, 7.0, c(LEAF));
            draw_circle(p.x - 3.0, p.y - 4.0, 4.0, c(LEAF));
            dot(p + vec2(4.0, 4.0), 3.0, c(INK));
        }
        Look::Head => {
            draw_rectangle(p.x - 1.0, p.y - 7.0, 2.0, 12.0, c(INK));
            draw_rectangle(p.x - 5.0, p.y - 7.0, 10.0, 4.0, c(ROAD));
            draw_rectangle_lines(p.x - 5.0, p.y - 7.0, 10.0, 4.0, 1.0, c(INK));
            let flick = if (t * 6.0) as i32 % 2 == 0 { 0.0 } else { 1.0 };
            dot(
                p + vec2(6.0, 3.0 - flick),
                2.0,
                c(Color::new(0.95, 0.55, 0.2, 1.0)),
            );
        }
        Look::Verge => {
            for k in 0..4 {
                let x = p.x - 6.0 + k as f32 * 4.0;
                draw_rectangle(x, p.y - 3.0 - (k % 2) as f32 * 2.0, 1.0, 6.0, c(LEAF));
                draw_rectangle(x + 1.0, p.y - 1.0, 1.0, 4.0, c(LEAF));
            }
        }
        Look::Hill => {
            draw_circle(p.x - 3.0, p.y + 3.0, 6.0, c(LEAF));
            draw_circle(
                p.x + 4.0,
                p.y + 4.0,
                5.0,
                c(Color::new(0.52, 0.70, 0.38, 1.0)),
            );
            draw_rectangle(p.x - 10.0, p.y + 4.0, 20.0, 5.0, c(PAPER));
            draw_rectangle(p.x - 9.0, p.y + 4.0, 18.0, 1.0, c(INK));
            dot(
                p + vec2(6.0, -7.0),
                3.0,
                c(Color::new(0.95, 0.78, 0.3, 1.0)),
            );
        }
        Look::Water => {
            for k in 0..3 {
                let y = p.y - 3.0 + k as f32 * 3.0;
                for x in 0..12 {
                    let wob = ((x as f32 + t * 4.0 + k as f32 * 2.0) * 0.8).sin().round();
                    dot(vec2(p.x - 6.0 + x as f32, y + wob * 0.5), 1.0, c(WATER_INK));
                }
            }
        }
        Look::Canopy => {
            draw_rectangle(p.x - 1.0, p.y - 4.0, 3.0, 10.0, c(INK));
            draw_circle(p.x + 0.5, p.y - 8.0, 6.0, c(LEAF));
            draw_rectangle(p.x - 3.0, p.y - 3.0, 6.0, 4.0, c(ROAD));
        }
        Look::Garden => {
            ring(p, 6.0, c(INK), false);
            for k in 0..5 {
                let q = p + Vec2::from_angle(k as f32 * 1.256) * 3.0;
                dot(q, 2.0, c(Color::new(0.90, 0.48, 0.55, 1.0)));
            }
        }
        Look::Beyond => {
            for k in 0..3 {
                let r = 3.0 + k as f32 * 2.5;
                let n = (r * 4.0) as i32;
                for i in 0..n {
                    let a = i as f32 / n as f32 * 4.0 + t * 0.6 + k as f32;
                    dot(p + Vec2::from_angle(a) * r, 1.0, c(PENCIL));
                }
            }
        }
    }
}

impl Renderer {
    /// 걷는 지도 한 화면. `ui`의 논리 좌표가 아니라 시야 전체(`view::size`)를 칠한다.
    pub fn draw_atlas(&self, ui: &Ui, v: &AtlasView) {
        let view = crate::view::size();
        let cam = v.walk.cam(view).round();
        let o = ui.px(-crate::view::margin());
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl
            .push_model_matrix(Mat4::from_scale_rotation_translation(
                vec3(ui.scale, ui.scale, 1.0),
                Quat::IDENTITY,
                vec3(
                    o.x.round() - cam.x * ui.scale,
                    o.y.round() - cam.y * ui.scale,
                    0.0,
                ),
            ));
        // 종이(지도 밖은 어두운 책상).
        draw_rectangle(
            cam.x - 2.0,
            cam.y - 2.0,
            view.x + 4.0,
            view.y + 4.0,
            Color::new(0.20, 0.16, 0.13, 1.0),
        );
        draw_rectangle(0.0, 0.0, atlas::W, atlas::H, PAPER);
        let (x0, y0) = ((cam.x / 6.0) as i32, (cam.y / 6.0) as i32);
        for gy in y0..y0 + (view.y / 6.0) as i32 + 2 {
            for gx in x0..x0 + (view.x / 6.0) as i32 + 2 {
                let h = (gx.wrapping_mul(73_856_093) ^ gy.wrapping_mul(19_349_663)) as u32;
                if h.is_multiple_of(3) {
                    let p = vec2(
                        gx as f32 * 6.0 + (h >> 4 & 3) as f32,
                        gy as f32 * 6.0 + (h >> 7 & 3) as f32,
                    );
                    if p.x < atlas::W && p.y < atlas::H {
                        dot(p, 1.0, GRAIN);
                    }
                }
            }
        }
        draw_rectangle_lines(
            0.0,
            0.0,
            atlas::W,
            atlas::H,
            2.0,
            Color::new(0.70, 0.62, 0.48, 1.0),
        );
        let lore = v.lore;
        // 개울: 언덕을 봤으면 연필로, 가 봤으면 물빛으로.
        if lore.know[atlas::HILL] >= Know::Seen {
            // 봄이면 연필 점선(흐린 윤곽과 같은 결), 가 봤으면 물빛 실선.
            if lore.know[atlas::HILL] >= Know::Known {
                stroke(&atlas::STREAM, 2.0, WATER_INK, None);
            } else {
                stroke(&atlas::STREAM, 1.0, PENCIL, Some((2.0, 2.0)));
            }
        }
        // 길: 열린 것만. 띠 + 가운데 잉크 점선(종류마다 결이 다르다).
        for (p, open) in PATHS.iter().zip(lore.open) {
            if !open {
                continue;
            }
            let pts = p.points();
            match p.kind {
                PathKind::Walk => {
                    stroke(
                        &pts,
                        (crate::tuning::ATLAS_BAND * 2.0 - 3.0).max(3.0),
                        ROAD,
                        None,
                    );
                    stroke(&pts, 1.0, INK, Some((3.0, 2.0)));
                }
                PathKind::Boat => {
                    stroke(&pts, 7.0, Color::new(0.68, 0.80, 0.88, 1.0), None);
                    stroke(&pts, 1.0, WATER_INK, Some((4.0, 3.0)));
                }
                PathKind::Basket => {
                    stroke(&pts, 5.0, ROAD, None);
                    stroke(&pts, 2.0, INK, Some((1.0, 4.0)));
                }
                PathKind::Rope => {
                    let n = 2.0;
                    let side: Vec<Vec2> = pts.iter().map(|q| *q + vec2(0.0, -n)).collect();
                    stroke(&pts, 4.0, ROAD, None);
                    stroke(&side, 1.0, INK, None);
                    stroke(&pts, 1.0, INK, None);
                }
            }
        }
        // 자리.
        for (i, s) in SITES.iter().enumerate() {
            match lore.know[i] {
                Know::Blank | Know::Rumor => {}
                Know::Seen => {
                    ring(s.at, 11.0, PENCIL, true);
                    site_icon(s.look, s.at, 0.35, v.time);
                }
                Know::Known | Know::Done => {
                    if lore.know[i] == Know::Done {
                        draw_circle(s.at.x, s.at.y, 15.0, WASH);
                    }
                    site_icon(s.look, s.at, 1.0, v.time);
                    if lore.know[i] == Know::Done {
                        let star = s.at + vec2(10.0, -10.0);
                        dot(star, 1.0, INK);
                        for d in [
                            vec2(1.0, 0.0),
                            vec2(-1.0, 0.0),
                            vec2(0.0, 1.0),
                            vec2(0.0, -1.0),
                        ] {
                            dot(star + d, 1.0, Color::new(0.95, 0.75, 0.25, 1.0));
                        }
                    }
                }
            }
            // 소문: 종이 가장자리의 쪽지와 물음표(자리는 아직 정해지지 않는다).
            if lore.know[i] == Know::Rumor {
                let n = atlas::rumor_note(i).round();
                draw_rectangle(
                    n.x - 5.0,
                    n.y - 6.0,
                    10.0,
                    12.0,
                    Color::new(0.98, 0.96, 0.88, 1.0),
                );
                draw_rectangle_lines(n.x - 5.0, n.y - 6.0, 10.0, 12.0, 1.0, PENCIL);
                dot(n + vec2(0.0, -7.0), 2.0, Color::new(0.80, 0.30, 0.25, 1.0));
                // 물음표 점 그림.
                for q in [
                    (-1.0, -3.0),
                    (0.0, -4.0),
                    (1.0, -3.0),
                    (1.0, -2.0),
                    (0.0, -1.0),
                    (0.0, 0.0),
                    (0.0, 2.0),
                ] {
                    dot(n + vec2(q.0, q.1), 1.0, INK);
                }
            }
        }
        // 사건의 뒤탈: 황새가 푼 가지가 개울을 따라 떠내려간다.
        if lore.drift {
            if let Some(b) = atlas::drift_at(v.time) {
                let b = b.round();
                draw_rectangle(b.x - 3.0, b.y - 1.0, 6.0, 2.0, INK);
                dot(b + vec2(2.0, -2.0), 1.0, LEAF);
                let k = (v.time * 3.0) as i32 % 2;
                dot(b + vec2(-5.0 - k as f32, 1.0), 1.0, WATER_INK);
            }
        }
        // 걷는 둘: 아래에 있는 쪽을 나중에.
        let w = v.walk;
        let mut folk = [(w.popo.y, true), (w.pos.y, false)];
        folk.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, popo) in folk {
            let (at, left, moving) = if popo {
                (w.popo, w.popo_left, w.popo.distance(w.popo_prev) > 0.05)
            } else {
                (w.pos, w.face_left, w.moving)
            };
            let at = at.round();
            draw_ellipse(at.x, at.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
            let Some(art) = self.art.as_ref() else {
                draw_circle(at.x, at.y, 4.0, if popo { PENCIL } else { INK });
                continue;
            };
            if popo {
                actors::draw_critter_at(art, art::POPO_PACK_ROW, at, left, moving, v.time);
                continue;
            }
            match v.who {
                Character::Mole => {
                    let col = if moving {
                        2 + ((v.time * 10.0) as u32) % 4
                    } else {
                        ((v.time * 2.0) as u32) % 2
                    };
                    let o = art::nail_origin(at);
                    draw_texture_ex(
                        &art.nail,
                        o.x.round(),
                        o.y.round(),
                        WHITE,
                        DrawTextureParams {
                            source: Some(art::nail_cell(col, 0)),
                            dest_size: Some(vec2(art::NAIL_CELL, art::NAIL_CELL)),
                            flip_x: left,
                            ..Default::default()
                        },
                    );
                }
                Character::Momo => {
                    actors::draw_critter_at(art, art::MOMO_BLOOM_ROW, at, left, moving, v.time)
                }
                Character::Doto => {
                    actors::draw_critter_at(art, art::DOTO_BACK_ROW, at, left, moving, v.time)
                }
            }
        }
        gl.quad_gl.pop_model_matrix();
    }
}
