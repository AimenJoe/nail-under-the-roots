//! 걷는 지도 그림(T1·P5, `atlas.rs` · 0332): 종이 · 열린 길의 띠 · 자리 그림(아는 정도마다) · 소문 쪽지 · 개울과 떠내려가는 가지 ·
//! 걷는 둘. 종이·물감·낙서·길·자리 그림은 `paper.rs`가 기록이 바뀔 때만 한 장으로 굽고(0343), 여기는 움직이는 것만 매 프레임 얹는다.
//! 좌표는 다 자란 지도의 px — 화면 패스에서 게임 픽셀 배율의 행렬을 얹고 그린다(안내 그림 `draw_help_pic`의 방식).

use super::*;
use crate::atlas::{self, Know, Look, Lore, Walk, SITES};
use crate::equipment::Character;

/// 그리는 데 필요한 것(장면이 들고 있다).
pub struct AtlasView<'a> {
    pub walk: &'a Walk,
    pub lore: &'a Lore,
    pub time: f32,
    pub who: Character,
}

mod paper;

/// 자리 이름을 자리 점에서 이만큼 아래에 적는다(그림 아래 끝 밑, 0343).
pub const NAME_BELOW: f32 = paper::ICON_FOOT + 8.0;

const PENCIL: Color = Color::new(0.52, 0.48, 0.44, 1.0);
const INK: Color = Color::new(0.33, 0.22, 0.15, 1.0);
const WATER_INK: Color = Color::new(0.24, 0.42, 0.62, 1.0);
const LEAF: Color = Color::new(0.42, 0.62, 0.32, 1.0);

fn dot(p: Vec2, size: f32, c: Color) {
    draw_rectangle(
        (p.x - size / 2.0).round(),
        (p.y - size / 2.0).round(),
        size,
        size,
        c,
    );
}

/// 구운 종이 위에 매 프레임 얹는 움직이는 것: 물가의 반짝임, 길머리 등불, 바람 너머의 소용돌이.
fn site_life(look: Look, at: Vec2, a: f32, t: f32) {
    let p = at.round();
    let c = |col: Color| Color::new(col.r, col.g, col.b, col.a * a);
    match look {
        Look::Water => {
            for k in 0..2 {
                let ph = ((t * 0.9 + k as f32 * 0.5).fract() * 10.0) as i32;
                if ph < 3 {
                    dot(
                        p + vec2(-4.0 + k as f32 * 7.0, 1.0 + k as f32),
                        1.0,
                        c(WHITE),
                    );
                }
            }
        }
        Look::Head => {
            if (t * 5.0) as i32 % 3 == 0 {
                dot(p + vec2(4.0, -3.0), 1.0, c(Color::new(1.0, 0.95, 0.6, 1.0)));
            }
        }
        Look::Beyond => {
            for k in 0..2 {
                let r = 5.0 + k as f32 * 3.0;
                let n = (r * 3.0) as i32;
                for i in 0..n {
                    let ang = i as f32 / n as f32 * 3.6 + t * 0.6 + k as f32;
                    dot(
                        p + vec2(0.0, -10.0) + Vec2::from_angle(ang) * vec2(r, r * 0.6),
                        1.0,
                        c(PENCIL),
                    );
                }
            }
        }
        _ => {}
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
        // 책상(지도 밖) + 구운 종이(기록이 바뀔 때만 다시 굽는다).
        draw_rectangle(
            cam.x - 2.0,
            cam.y - 2.0,
            view.x + 4.0,
            view.y + 4.0,
            Color::new(0.20, 0.16, 0.13, 1.0),
        );
        let lore = v.lore;
        {
            let mut cache = self.atlas_paper.borrow_mut();
            if cache.as_ref().is_none_or(|(l, _)| l != lore) {
                let tex = Texture2D::from_image(&paper::bake(lore));
                tex.set_filter(FilterMode::Nearest);
                *cache = Some((*lore, tex));
            }
            if let Some((_, tex)) = cache.as_ref() {
                // 종이 그늘(책상 위에 놓인 한 장).
                draw_rectangle(
                    3.0,
                    4.0,
                    atlas::W,
                    atlas::H,
                    Color::new(0.0, 0.0, 0.0, 0.35),
                );
                draw_texture(tex, 0.0, 0.0, WHITE);
            }
        }
        for (i, s) in SITES.iter().enumerate() {
            let a = match lore.know[i] {
                Know::Seen => 0.45,
                Know::Known | Know::Done => 1.0,
                _ => continue,
            };
            site_life(s.look, s.at, a, v.time);
            // 소문: 종이 가장자리의 쪽지와 물음표(자리는 아직 정해지지 않는다).
        }
        for (i, _) in SITES.iter().enumerate() {
            if lore.know[i] != Know::Rumor {
                continue;
            }
            let n = atlas::rumor_note(i).round();
            draw_rectangle(
                n.x - 4.0,
                n.y - 5.0,
                10.0,
                12.0,
                Color::new(0.0, 0.0, 0.0, 0.25),
            );
            draw_rectangle(
                n.x - 5.0,
                n.y - 6.0,
                10.0,
                12.0,
                Color::new(0.98, 0.96, 0.88, 1.0),
            );
            draw_rectangle_lines(n.x - 5.0, n.y - 6.0, 10.0, 12.0, 1.0, PENCIL);
            dot(n + vec2(0.0, -7.0), 2.0, Color::new(0.80, 0.30, 0.25, 1.0));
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
        // 짚어서 가는 자리(터치, 0343): 보물 지도처럼 붉은 X가 숨 쉰다.
        if let Some(h) = v.walk.heading {
            let x = SITES[h].at + vec2(0.0, -4.0);
            let k = ((v.time * 4.0).sin() * 0.5 + 0.5).round();
            let red = Color::new(0.82, 0.24, 0.20, 1.0);
            for d in -(2 + k as i32)..=(2 + k as i32) {
                dot(x + vec2(d as f32, d as f32), 1.0, red);
                dot(x + vec2(d as f32, -d as f32), 1.0, red);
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
