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
    /// 그릴 자리(틱 사이를 이은 것): 걷는 이·포포, 카메라 왼쪽 위(반올림하지 않는다).
    pub at: Vec2,
    pub popo: Vec2,
    pub cam: Vec2,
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

/// 등불을 나눠 준 사람이 사는 자리의 불빛 하나(0472): 자리 그림 왼쪽 위에 불투명한 불씨 — 종이가 밝아 반투명 빛은 얼룩이 된다.
fn lamp_light(lore: &atlas::Lore, site: usize, t: f32) {
    let lit = crate::road_lamps::ALL
        .iter()
        .enumerate()
        .any(|(i, r)| r.site == site && lore.lamps & (1 << i) != 0);
    if !lit {
        return;
    }
    let p = (SITES[site].at + vec2(-11.0, -9.0)).round();
    let wide = (t * 1.8 + site as f32).sin() > 0.0;
    let gold = Color::new(0.96, 0.66, 0.20, 1.0);
    let r = if wide { 3.0 } else { 2.0 };
    draw_rectangle(p.x - r, p.y, r * 2.0 + 1.0, 1.0, gold);
    draw_rectangle(p.x, p.y - r, 1.0, r * 2.0 + 1.0, gold);
    draw_rectangle(p.x - 1.0, p.y - 1.0, 3.0, 3.0, gold);
    draw_rectangle(p.x, p.y, 1.0, 1.0, Color::new(1.0, 0.98, 0.84, 1.0));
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

/// 일시정지 지도의 핀이 칸 안에 그려지려면 핀 자리에서 칸 끝까지 이만큼(머리 4 + 숨 1.5 + 다리 5).
const PIN_REACH: f32 = 7.0;

/// 일시정지 지도 탭의 들판 지도 카메라(왼쪽 위, 게임 px): 지금 자리를 가운데에 두고 둘러본 만큼(`look`) 비킨다,
/// 종이 밖으로는 안 나간다.
pub fn inset_cam(r: Rect, here: usize, look: Vec2) -> Vec2 {
    inset_raw(r, here, look).round()
}

fn inset_raw(r: Rect, here: usize, look: Vec2) -> Vec2 {
    let size = vec2(r.w, r.h).min(vec2(atlas::W, atlas::H));
    (SITES[here].at - size / 2.0 + look).clamp(Vec2::ZERO, vec2(atlas::W, atlas::H) - size)
}

/// 종이 끝에 막힌 만큼을 버린 둘러보기(반올림하지 않는다 — 천천히 끈 소수점이 남아야 움직인다).
pub fn inset_look(r: Rect, here: usize, look: Vec2) -> Vec2 {
    let size = vec2(r.w, r.h).min(vec2(atlas::W, atlas::H));
    inset_raw(r, here, look) - (SITES[here].at - size / 2.0)
}

impl Renderer {
    /// 구운 종이(기록이 바뀔 때만 다시 굽는다).
    fn atlas_paper_for(&self, lore: &Lore) -> std::cell::Ref<'_, Option<(Lore, Texture2D)>> {
        {
            let mut cache = self.atlas_paper.borrow_mut();
            if cache.as_ref().is_none_or(|(l, _)| l != lore) {
                let tex = Texture2D::from_image(&paper::bake(lore));
                tex.set_filter(FilterMode::Nearest);
                *cache = Some((*lore, tex));
            }
        }
        self.atlas_paper.borrow()
    }

    /// 일시정지 지도 탭의 들판 지도(읽기만): 종이를 제 크기로 칸 `r`(UI 논리 좌표 = 게임 px)에 오려 붙이고, 자리 `here`를
    /// 가운데에 + 그 자리에 붉은 핀. 돌려주는 값은 종이의 왼쪽 위(칸 왼쪽 위가 종이의 어디인가) — 이름은 앱이 적는다.
    pub fn draw_atlas_inset(
        &self,
        ui: &Ui,
        lore: &Lore,
        r: Rect,
        here: usize,
        look: Vec2,
        time: f32,
    ) -> Vec2 {
        let size = vec2(r.w, r.h).min(vec2(atlas::W, atlas::H));
        let focus = SITES[here].at;
        let cam = inset_cam(r, here, look);
        let at = vec2(r.x, r.y);
        let paper = self.atlas_paper_for(lore);
        let Some((_, tex)) = paper.as_ref() else {
            return cam;
        };
        let o = ui.px(at);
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
        draw_texture_ex(
            tex,
            cam.x,
            cam.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(cam.x, cam.y, size.x, size.y)),
                dest_size: Some(size),
                ..Default::default()
            },
        );
        let inside = |p: Vec2, m: f32| {
            p.x > cam.x + m
                && p.y > cam.y + m
                && p.x < cam.x + size.x - m
                && p.y < cam.y + size.y - m
        };
        for (i, s) in SITES.iter().enumerate() {
            let a = match lore.know[i] {
                Know::Seen => 0.45,
                Know::Known | Know::Done => 1.0,
                _ => continue,
            };
            if inside(s.at, 16.0) {
                site_life(s.look, s.at, a, time);
                lamp_light(lore, i, time);
            }
        }
        // 여기: 붉은 핀이 숨 쉰다(걷는 지도의 짚은 자리 X와 같은 빨강). 끌어서 핀이 칸 밖으로 나가면 그리지 않는다 —
        // 칸 밖엔 탭 줄·목록이 있다(QA 0446). 머리 반지름 4 + 숨 1.5 + 다리 5를 다 품을 때만.
        let pin = focus + vec2(0.0, -paper::ICON_FOOT - 6.0);
        if inside(pin, PIN_REACH) {
            let bob = ((time * 3.0).sin() * 1.5).round();
            let red = Color::new(0.82, 0.24, 0.20, 1.0);
            dot(pin + vec2(0.0, bob), 4.0, red);
            dot(
                pin + vec2(-1.0, bob - 1.0),
                1.0,
                Color::new(1.0, 0.75, 0.70, 1.0),
            );
            draw_line(pin.x, pin.y + bob + 2.0, pin.x, pin.y + bob + 5.0, 1.0, INK);
        }
        drop(paper);
        gl.quad_gl.pop_model_matrix();
        cam
    }

    /// 걷는 지도 한 화면. `ui`의 논리 좌표가 아니라 시야 전체(`view::size`)를 칠한다.
    pub fn draw_atlas(&self, ui: &Ui, v: &AtlasView) {
        let view = crate::view::size();
        // 카메라는 화면 px 단위로(게임 px로 반올림하면 걸을 때 종이 전체가 한 게임 px씩 툭툭 걷는다).
        let shift = (v.cam * ui.scale).round();
        let cam = shift / ui.scale;
        let o = ui.px(-crate::view::margin());
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl
            .push_model_matrix(Mat4::from_scale_rotation_translation(
                vec3(ui.scale, ui.scale, 1.0),
                Quat::IDENTITY,
                vec3(o.x.round() - shift.x, o.y.round() - shift.y, 0.0),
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
            let cache = self.atlas_paper_for(lore);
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
            lamp_light(lore, i, v.time);
            // 소문: 종이 가장자리의 쪽지와 물음표(자리는 아직 정해지지 않는다).
        }
        let known = SITES
            .iter()
            .enumerate()
            .filter(|(i, _)| lore.know[*i] == Know::Rumor)
            .map(|(i, _)| atlas::rumor_note(i));
        // 여행자 셋이 가려던 곳(0470).
        let travelers = (0..crate::errands::PACK_COUNT)
            .filter(|i| lore.packs & (1 << i) != 0)
            .map(atlas::traveler_note);
        for n in known.chain(travelers) {
            let n = n.round();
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
        let mut folk = [(v.popo.y, true), (v.at.y, false)];
        folk.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, popo) in folk {
            let (exact, left, moving) = if popo {
                (v.popo, w.popo_left, w.popo.distance(w.popo_prev) > 0.05)
            } else {
                (v.at, w.face_left, w.moving)
            };
            // 몸은 게임 px 격자에 그리고, 남는 소수점은 화면 px로 민다 — 카메라와 같이 미끄러져 몸이 떨지 않는다.
            let at = exact.floor();
            let sub = ((exact - at) * ui.scale).round() / ui.scale;
            gl.quad_gl
                .push_model_matrix(Mat4::from_translation(vec3(sub.x, sub.y, 0.0)));
            self.draw_atlas_walker(v, at, left, moving, popo);
            gl.quad_gl.pop_model_matrix();
        }
        gl.quad_gl.pop_model_matrix();
    }

    /// 걷는 둘 중 하나(발밑 `at`, 게임 px 정수).
    fn draw_atlas_walker(&self, v: &AtlasView, at: Vec2, left: bool, moving: bool, popo: bool) {
        draw_ellipse(at.x, at.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        let Some(art) = self.art.as_ref() else {
            draw_circle(at.x, at.y, 4.0, if popo { PENCIL } else { INK });
            return;
        };
        if popo {
            actors::draw_critter_at(art, art::POPO_PACK_ROW, at, left, moving, v.time);
            return;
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
            Character::Kongi => {
                actors::draw_critter_at(art, art::KONGI_BACK_ROW, at, left, moving, v.time)
            }
        }
    }
}
