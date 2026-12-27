//! 그리기. 월드는 320×180 렌더 타깃에, HUD 텍스트는 실제 해상도에.
//! 월드 좌표는 그릴 때 반올림한다. (KB: reference/macroquad/pixel-perfect-rendering.md)

use macroquad::prelude::*;

use crate::art::{self, Art};
use crate::biome::{self, Biome, Decor};
use crate::combat::{Shape, StrikeKind};
use crate::enemy::{self, Enemy};
use crate::input::TouchOverlay;
use crate::loot;
use crate::map::Cell;
use crate::player::{self, Player};
use crate::room::PropKind;
use crate::sunny;
use crate::tuning as t;
use crate::ui::Ui;
use crate::world::{self, FxKind, World};

// 0169 R3: 한 파일 6,976줄을 그리는 것별로 나눴다. 함수 몸은 그대로, 자식은 `use super::*`로 부모의 가져오기를 함께 쓴다.
mod actors;
pub mod atlas;
mod canopy;
pub use canopy::{otter_kid_fur, upper_fur};
pub use ridge::{traveler_fur, ROPE_CREAM};
mod deep;
mod descent;
mod fx;
pub(crate) use fx::quest_item_shape;
pub(crate) use hud::icon_mask;
mod help;
mod hud;
mod jay;
mod lights;
pub mod minimap;
pub mod node_icon;
mod props;
mod rewalk;
mod ridge;
mod shadow;
mod shock;
mod sorted;
mod vines;
mod warden;
mod wild;
pub use actors::*;
use deep::*;
use descent::*;
use fx::*;
pub use hud::*;
pub use lights::*;
use props::*;

/// 마을 창 그림 하나(0269).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VillagePic {
    Decor(usize),
    Pack(crate::village::PackKind),
    /// 마을 수첩의 장소(0269 2.7). 이웃은 그림 칸 대신 초상화(`app/village_menu.rs`) — 여기서는 아무것도 그리지 않는다.
    Spot(crate::village_notes::Spot),
    /// 이웃 아이콘(수첩·등불 탭의 줄, 앨범의 등불 칸 — 사장 2026-11-23): 마을 지도에 선 그 모습 그대로(`draw_neighbor_body`).
    Neighbor(crate::world::Who),
    /// 2장 사람(앨범의 등불 칸, 0472 — `road_lamps::ALL` 번호).
    Road(usize),
    /// 텃밭 칸 하나(0304 G1): 흙 + 자라는 것.
    Plot(crate::garden::Plot),
}
pub use shadow::*;
use sorted::*;
use wild::*;

/// 싸우는 곳의 바닥인가(0346): 길의 굴·가장 깊은 곳의 격자 지도. 굽기와 어둠 뒤 다시 그리는 버섯이 같이 본다.
pub(super) fn den_floor(w: &World) -> bool {
    w.room.grid.is_some()
        && (matches!(
            w.adv.place,
            crate::adventure::Place::Dungeon | crate::adventure::Place::Deep
        ) || w.adv.region == Some(crate::wild::SEED_CELLAR))
}

fn vw() -> u32 {
    crate::view::w() as u32
}
fn vh() -> u32 {
    crate::view::h() as u32
}
/// 렌더 타깃은 화면보다 오른쪽·아래로 1px 크다. 카메라의 소수점 부분은 올릴 때 화면 px로 밀어서 보여 준다
/// (부드러운 스크롤 + 그림은 정수 픽셀 격자 그대로). 아래 `present`.
fn rw() -> f32 {
    crate::view::w() + 1.0
}
fn rh() -> f32 {
    crate::view::h() + 1.0
}

const BG: Color = Color::new(0.12, 0.09, 0.14, 1.0);
const GRID: Color = Color::new(0.16, 0.12, 0.19, 1.0);
const WALL_COLOR: Color = Color::new(0.30, 0.22, 0.20, 1.0);
const SHADOW: Color = Color::new(0.05, 0.03, 0.06, 0.8);

const SHADOW_SOFT: Color = Color::new(0.05, 0.03, 0.08, 0.35);

/// 언어별 폰트(i18n::Lang::font_file). 시작할 때 전부 읽는다(일본어·중국어는 서브셋이라 100KB 안쪽).
pub struct Fonts {
    pub base: Option<Font>,
    pub by_file: Vec<(&'static str, Font)>,
}

impl Fonts {
    fn for_lang(&self, l: crate::i18n::Lang) -> Option<Font> {
        let file = l.font_file();
        self.by_file
            .iter()
            .find(|(f, _)| *f == file)
            .map(|(_, font)| font.clone())
            .or_else(|| self.base.clone())
    }
}

pub struct Renderer {
    rt: RenderTarget,
    cam: Camera2D,
    fonts: Fonts,
    art: Option<Art>,
    /// 입자 효과 설정(0..=1, 0141): 일러스트·타이틀의 입자를 이 비율만 그린다. 앱이 프레임마다 넣는다.
    pub effects: f32,
    /// 굴 미니맵을 그린다(설정, 0315). 앱이 프레임마다 넣는다.
    pub minimap: bool,
    /// 글자를 미리 구운 (언어, 배율, dpi). 바뀌면(언어 전환·창 크기) 다시 굽는다.
    warmed: std::cell::Cell<Option<(crate::i18n::Lang, u32, u32)>>,
    /// 이번 프레임 월드 화면의 왼쪽 위(월드 좌표, 흔들림 포함). 월드 패스 뒤에는 카메라가 화면 고정이라
    /// 컷씬 배우는 이걸 빼서 그린다(`to_view`).
    view_origin: Vec2,
    /// 카메라의 소수점 부분(0..1, 게임 px). 올릴 때 이만큼 화면을 민다.
    subpixel: Vec2,
    /// 구운 지도(terrain.rs, 0062): 열쇠가 같으면 다시 굽지 않는다. 최근 장소 셋을 둔다(돌아가면 바로, 0068).
    terrain: Vec<(u64, Texture2D, std::rc::Rc<crate::terrain::FloorMap>)>,
    /// 지도 밖을 메우는 흙 한 장(지대가 바뀌면 다시 만든다).
    outside: Option<((crate::biome::Biome, bool), Texture2D)>,
    /// 굽는 중인 지도(0068): 프레임마다 `BAKE_BUDGET`만큼 굽고, 그동안 월드 화면은 검정이다.
    baking: Option<(u64, crate::terrain::Baker)>,
    /// 빛 더하기(0076): 바탕에 빛을 더한다. 못 만들면(셰이더 실패) 보통 섞기로 그린다.
    light: Option<Material>,
    /// 어둠 지도(0095): 월드와 같은 크기. 어둠으로 채우고 빛 자리마다 어둠을 뺀 뒤 월드 위에 덮는다.
    dark_rt: RenderTarget,
    /// 어둠 빼기 재질(0095). 못 만들면 예전 방식(플레이어 둘레만 뚫린 막).
    cut: Option<Material>,
    /// 해 그림자(0102): 밝은 곳에서 서 있는 것들의 눕힌 모양을 모으는 렌더 타깃(월드와 같은 크기).
    sun_rt: RenderTarget,
    /// 모은 모양을 한 가지 진하기의 그림자로 얹는 재질. 못 만들면 해 그림자 없이 그린다.
    silhouette: Option<Material>,
    /// 굴의 빛 그림자(사장 2026-12-02): 도장 둘(가장 센 빛·둘째 빛의 채널)과 얹는 재질. 하나라도 못 만들면 예전 타원 그림자.
    lamp_stamps: Option<[Material; 3]>,
    lamp_shade: Option<Material>,
    /// 내려가는 전환(0156)이 시작된 뒤 흐른 실제 시간. 굽는 동안(월드 시계가 멈춘 동안)에도 흙 부스러기가 움직인다.
    descent_clock: f32,
    /// 걷는 지도의 종이(0343): 기록의 지도 모습이 같으면 다시 굽지 않는다.
    atlas_paper: std::cell::RefCell<Option<(crate::atlas::Lore, Texture2D)>>,
    /// 화면을 휘는 충격 고리(0382): 재질과 이번 프레임의 고리들(`begin_world`가 채우고 `present`가 쓴다).
    shock: Option<Material>,
    shocks: [Vec4; shock::SHOCKS],
}

/// 충격 고리 셰이더가 텍스처 좌표의 위아래를 뒤집어 렌더 타깃 점 좌표(위가 0)로 읽는가(`flip_y`로 올리는 타깃).
const SHOCK_FLIP: f32 = 1.0;

/// 한 프레임에 지도를 굽는 시간(초). 굽는 동안 화면은 검정이라 프레임이 조금 길어져도 보이지 않는다.
/// 짧게 자를수록 검정이 길어진다(브라우저 굽기 ≈ 0.15초 → 12ms면 13프레임쯤).
const BAKE_BUDGET: f64 = 0.012;
/// 구운 지도를 몇 장까지 둘까(장소 하나 ≈ 2~6MB 텍스처).
const TERRAIN_KEEP: usize = 3;

impl Renderer {
    pub fn new(fonts: Fonts, art: Option<Art>) -> Self {
        let rt = render_target(vw() + 1, vh() + 1);
        rt.texture.set_filter(FilterMode::Nearest);
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, rw(), rh()));
        cam.render_target = Some(rt.clone());
        Self {
            rt,
            cam,
            fonts,
            art,
            effects: 1.0,
            minimap: true,
            warmed: std::cell::Cell::new(None),
            view_origin: Vec2::ZERO,
            subpixel: Vec2::ZERO,
            terrain: Vec::new(),
            outside: None,
            baking: None,
            light: light_material(),
            dark_rt: {
                let d = render_target(vw() + 1, vh() + 1);
                d.texture.set_filter(FilterMode::Nearest);
                d
            },
            cut: cut_material(),
            sun_rt: {
                let d = render_target(vw() + 1, vh() + 1);
                d.texture.set_filter(FilterMode::Nearest);
                d
            },
            silhouette: silhouette_material(),
            lamp_stamps: match (stamp_material(0), stamp_material(1), stamp_material(2)) {
                (Some(a), Some(b), Some(c)) => Some([a, b, c]),
                _ => None,
            },
            lamp_shade: lamp_shade_material(),
            descent_clock: 0.0,
            atlas_paper: std::cell::RefCell::new(None),
            shock: shock::shock_material(),
            shocks: [Vec4::ZERO; shock::SHOCKS],
        }
    }

    /// 해·모닥불 그림자(0102·0103). 서 있는 것들을 발 줄 축으로 눕혀 `sun_rt`에 모으고, 모양만 남겨 한 번에 얹는다.
    /// 그림자끼리 겹쳐도 더 진해지지 않는다(겹쳐 그린 반투명은 겹친 곳이 진해진다).
    /// 밝은 곳: 해(오른쪽 아래), 모닥불 곁은 모닥불 바깥쪽. 어두운 곳: 모닥불 빛이 닿는 데만, 멀수록 옅게.
    fn draw_sun_shadows(&self, art: &Art, w: &World, alpha: f32) {
        let Some(m) = &self.silhouette else { return };
        let bright = w.darkness().0 <= 0.0;
        let center = self.cam.target;
        let fire = campfires(w)
            .into_iter()
            .filter(|f| (*f - center).length() < rw() + t::FIRE_SHADOW_REACH)
            .min_by(|a, b| (*a - center).length().total_cmp(&(*b - center).length()));
        if !bright && fire.is_none() {
            return;
        }
        let dc = Camera2D {
            target: self.cam.target,
            zoom: self.cam.zoom,
            offset: self.cam.offset,
            rotation: self.cam.rotation,
            render_target: Some(self.sun_rt.clone()),
            viewport: None,
        };
        set_camera(&dc);
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        draw_sorted(
            art,
            w,
            alpha,
            Some(Shade::Sun(ShadowLight { fire, bright })),
        );
        set_camera(&self.cam);
        // 어두운 곳은 모닥불에서 멀수록 옅게(셰이더가 그림자 자리마다 모닥불까지 거리를 잰다).
        let f = fire.unwrap_or_default();
        m.set_uniform(
            "Fire",
            vec4(
                f.x,
                f.y,
                t::FIRE_SHADOW_REACH,
                if bright { 0.0 } else { 1.0 },
            ),
        );
        m.set_uniform("Fade", vec2(t::FIRE_SHADOW_FADE.0, t::FIRE_SHADOW_FADE.1));
        gl_use_material(m);
        let a = if bright {
            t::SUN_SHADOW_ALPHA
        } else {
            t::FIRE_SHADOW_ALPHA
        };
        draw_texture_ex(
            &self.sun_rt.texture,
            self.view_origin.x,
            self.view_origin.y,
            Color::new(1.0, 1.0, 1.0, a),
            DrawTextureParams {
                dest_size: Some(vec2(rw(), rh())),
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    /// 굴의 빛 그림자(사장 2026-12-02 "광원과 여러 광원이 있을 때의 그림자"): 야광버섯·문가 버섯·저장 지점·출구·플레이어가 든
    /// 빛이 곁의 것들(적·이웃·그루터기·돌·플레이어)에 스프라이트 모양 그림자를 드리운다. 물체마다 센 빛 둘까지, 빛마다 진하기가
    /// 달라 `sun_rt`의 두 채널에 도장으로 모은 뒤 한 번에 얹는다(둘이 겹친 자리가 더 어둡다). 예전엔 옅은 타원 둘이었다.
    /// 재질을 못 만들면 그 타원(`draw_cast_shadows`)으로 돌아간다.
    fn draw_lamp_shadows(&self, art: &Art, w: &World, alpha: f32, cam: Vec2) {
        let lights = cast_lights(w, alpha, cam, self.silhouette.is_some());
        // 하늘빛(0312 — "광원은 태양도 포함, 그림자 없는 세계는 없다"): 어두운 곳에서는 곁에 빛이 없는 것도 그림자를 둔다.
        // 밝은 곳은 해 그림자(`draw_sun_shadows`)가 통째로 맡는다.
        let sky = w.biome.sky_shadow();
        if lights.is_empty() && sky <= 0.0 {
            return;
        }
        let (Some(stamps), Some(m)) = (&self.lamp_stamps, &self.lamp_shade) else {
            draw_cast_shadows(w, alpha, &lights);
            return;
        };
        let fires = if self.silhouette.is_some() {
            campfires(w)
        } else {
            Vec::new()
        };
        let pass = LampPass {
            lights: &lights,
            fires: &fires,
            sky,
            sunlit: w.sunlit(),
            stamps,
        };
        let dc = Camera2D {
            target: self.cam.target,
            zoom: self.cam.zoom,
            offset: self.cam.offset,
            rotation: self.cam.rotation,
            render_target: Some(self.sun_rt.clone()),
            viewport: None,
        };
        set_camera(&dc);
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        draw_sorted(art, w, alpha, Some(Shade::Lamps(&pass)));
        set_camera(&self.cam);
        m.set_uniform("Cap", t::LAMP_SHADE_CAP);
        gl_use_material(m);
        draw_texture_ex(
            &self.sun_rt.texture,
            self.view_origin.x,
            self.view_origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rw(), rh())),
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    /// 어둠 지도(0095): 어둠으로 채운 렌더 타깃에 빛 자리(플레이어·야광버섯·모닥불·반딧불·저장 지점·문·출구)마다
    /// 어둠을 빼고, 월드 위에 덮는다. 예전엔 플레이어 둘레 하나만 뚫려 버섯 곁 바닥도 깜깜했다.
    fn draw_light_map(&self, art: &Art, w: &World, alpha: f32, cam: Vec2) {
        let (dark, radius) = w.darkness();
        if dark <= 0.0 {
            return;
        }
        let dc = Camera2D {
            target: self.cam.target,
            zoom: self.cam.zoom,
            offset: self.cam.offset,
            rotation: self.cam.rotation,
            render_target: Some(self.dark_rt.clone()),
            viewport: None,
        };
        set_camera(&dc);
        let (sr, sg, sb) = w.shade();
        clear_background(Color::new(sr, sg, sb, dark));
        if let Some(m) = &self.cut {
            gl_use_material(m);
        }
        let blob = |p: Vec2, r: f32, k: f32| {
            draw_texture_ex(
                &art.light,
                p.x - r,
                p.y - r,
                Color::new(0.0, 0.0, 0.0, k.clamp(0.0, 1.0)),
                DrawTextureParams {
                    dest_size: Some(vec2(r * 2.0, r * 2.0)),
                    ..Default::default()
                },
            );
        };
        for l in light_sources(w, alpha, cam, radius) {
            blob(l.pos, l.radius, l.strength);
        }
        gl_use_default_material();
        set_camera(&self.cam);
        draw_texture_ex(
            &self.dark_rt.texture,
            self.view_origin.x,
            self.view_origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rw(), rh())),
                flip_y: true,
                ..Default::default()
            },
        );
    }

    /// 지도를 굽는 중이다: 앱은 월드 틱을 멈춘다(화면이 검정인 동안 장소 바꾸기가 끝나 버리지 않게, 0068).
    pub fn baking(&self) -> bool {
        self.baking.is_some()
    }

    /// 월드 패스(내부 해상도). `w`가 없으면 타이틀 배경만 그린다.
    /// `alpha`: 마지막 틱 이후 지난 비율(0..1), 위치 보간. `shake_mul`: 설정의 흔들림 배율(흔들림·킥),
    /// `flash_mul`: 설정의 번쩍임 배율(벽 쿵 번쩍임·맞음 테두리, 0269 — 전엔 흔들림 하나가 둘 다였다).
    pub fn begin_world(&mut self, w: Option<&World>, alpha: f32, shake_mul: f32, flash_mul: f32) {
        let center = vec2(rw() / 2.0, rh() / 2.0);
        // 흔들림 + 카메라 킥(0168), 둘 다 설정 배율을 따른다.
        let shake = w
            .map(|w| ((w.juice.feel.shake_offset + w.juice.feel.kick) * shake_mul).round())
            .unwrap_or(Vec2::ZERO);
        // 모험: 카메라 왼쪽 위(보간, 정수 px). 아레나·타이틀은 0.
        // 카메라는 반올림하지 않는다(`lerp`는 그림 위치용으로 반올림한다). 소수점은 아래에서 따로 쓴다.
        let cam = w
            .map(|w| w.adv.prev_cam + (w.adv.cam - w.adv.prev_cam) * alpha)
            .unwrap_or(Vec2::ZERO);
        // 걷는 속도(90px/s = 틱당 1.5px)는 정수 px가 아니라, 카메라를 정수로 굴리면 화면 전체가 1·2px씩
        // 번갈아 걸으며 떨린다(사람 피드백 "화면 전체가 조금 떨려 눈이 피로"). 정수 부분으로 그리고, 소수점 부분은
        // present에서 화면 px 단위로 민다. 그림(타일·스프라이트)은 렌더 타깃의 정수 격자에 그대로 남는다.
        let whole = cam.floor();
        self.subpixel = cam - whole;
        self.cam.target = whole + center + shake;
        self.view_origin = whole + shake;
        self.shocks = w
            .map(|w| shock::collect(w, self.view_origin, shake_mul))
            .unwrap_or([Vec4::ZERO; shock::SHOCKS]);
        set_camera(&self.cam);
        let Some(w) = w else {
            clear_background(BG);
            draw_title_background();
            return;
        };
        let descent = w.descent();
        if descent.is_some() {
            self.descent_clock += get_frame_time().min(0.1);
        } else {
            self.descent_clock = 0.0;
        }
        if let Some(art) = &self.art {
            clear_background(w.biome.clear());
            // 시야가 지도보다 넓은 화면: 지도 밖은 굴의 흙으로 메운다(빈 색 대신).
            let key = (w.biome, w.room.bark);
            if self.outside.as_ref().map(|o| o.0) != Some(key) {
                let tex =
                    Texture2D::from_image(&crate::terrain::outside_tile(w.biome, w.room.bark));
                tex.set_filter(FilterMode::Nearest);
                self.outside = Some((key, tex));
            }
            if let Some((_, tex)) = &self.outside {
                draw_outside(tex, cam);
            }
            if let Some(g) = &w.room.grid {
                let dungeon_paths;
                let paths = match &w.adv.dungeon {
                    Some(d) if w.adv.place == crate::adventure::Place::Dungeon => {
                        dungeon_paths = crate::terrain::dungeon_paths(d);
                        &dungeon_paths
                    }
                    // 들판: 길목으로 나가는 흙길(◆4).
                    _ if w.adv.place == crate::adventure::Place::Wild => w.way_paths.as_slice(),
                    _ => &[],
                };
                let sunny_img = art.sunny.as_ref().map(|s| &s.sheet_img);
                let water = || {
                    w.room
                        .streams
                        .iter()
                        .map(|s| s.0)
                        .chain(w.room.pools.iter().copied())
                };
                let den = den_floor(w);
                // 수관 마을의 허공(0384): 허공 칸 + 다리 칸(다리는 그 위에 판자를 따로 그린다).
                let air = || w.room.air.iter().chain(&w.room.bridges).copied();
                let key = crate::terrain::key(g, w.biome, paths)
                    ^ u64::from(sunny_img.is_some())
                    ^ (u64::from(den) << 2)
                    ^ (u64::from(art.den_img.is_some()) << 3)
                    ^ crate::terrain::water_key(water())
                    ^ crate::terrain::water_key(w.room.bed.iter().copied()).rotate_left(7)
                    ^ crate::terrain::water_key(w.room.deep.iter().copied()).rotate_left(13)
                    ^ (u64::from(art.plants_img.is_some()) << 1)
                    ^ ((w.room.cliff as u64) << 2)
                    ^ crate::terrain::water_key(air()).rotate_left(19)
                    ^ (u64::from(w.room.bark) << 5)
                    ^ (u64::from(w.room.ridge) << 6);
                if let Some(i) = self.terrain.iter().position(|(k, ..)| *k == key) {
                    if i > 0 {
                        let hit = self.terrain.remove(i);
                        self.terrain.insert(0, hit);
                    }
                    self.baking = None;
                } else {
                    if self.baking.as_ref().map(|(k, _)| *k) != Some(key) {
                        let water = water().collect::<Vec<_>>();
                        let air = air().collect::<Vec<_>>();
                        self.baking = Some((
                            key,
                            crate::terrain::Baker::new(g, w.biome, paths, &campfires(w))
                                .in_den(den)
                                .with_den_art(art.den_img.as_ref())
                                .with_water(&water)
                                .with_bed(&w.room.bed)
                                .with_deep(&w.room.deep)
                                .with_wild(art.plants_img.as_ref())
                                .with_cliff(w.room.cliff)
                                .with_air(&air, w.room.bark)
                                .with_ridge(w.room.ridge),
                        ));
                    }
                    let (_, baker) = self.baking.as_mut().unwrap();
                    let t0 = get_time();
                    let done = baker.step(Some(&art.tiles_img), sunny_img, &mut || {
                        get_time() - t0 > BAKE_BUDGET
                    });
                    if !done {
                        // 아직 굽는 중: 화면은 검정(장소 바꾸기의 어두운 한가운데가 조금 길어진다).
                        // 내려가는 전환이면 검정 대신 지층 단면(0156).
                        clear_background(BLACK);
                        if let Some(d) = descent {
                            self.cam.target = center;
                            set_camera(&self.cam);
                            draw_descent(Some(art), w, d, self.descent_clock, 1.0);
                        }
                        return;
                    }
                    let (_, baker) = self.baking.take().unwrap();
                    let (img, floor) = baker.finish_with_floor();
                    let tex = Texture2D::from_image(&img);
                    tex.set_filter(FilterMode::Nearest);
                    self.terrain.insert(0, (key, tex, std::rc::Rc::new(floor)));
                    self.terrain.truncate(TERRAIN_KEEP);
                }
                let sheet = art.sunny.as_ref().map(|s| &s.sheet);
                draw_grid_art(w, cam, &self.terrain[0].1, sheet, art.hub.as_ref());
            } else {
                draw_room_art(art, w);
            }
            if let Some(sp) = &w.spring {
                draw_spring(art.hub.as_ref(), sp, w.time);
            }
            for (item, at) in w.story.pickups() {
                draw_story_pickup(item, at, w.time, false);
            }
            for c in &w.hazards.cocoons {
                draw_cocoon(*c, w.time);
            }
            if let Some(d) = &w.deep {
                draw_deep(art, d, w, alpha);
            }
            self.draw_sun_shadows(art, w, alpha);
            draw_drill_trail(Some(art), &w.player, alpha);
            draw_charge_under(&w.player, alpha);
            // 큰 풀이 있는 곳(2장)에서는 내려앉을 자리도 풀 **위**에(사장 2026-12-09 "착지위치 표시가 풀숲위에서는 가려짐").
            let over_grass = w.room.grass.is_some();
            if !over_grass {
                draw_jump_aim(w, alpha);
                draw_ledge_aim(w);
            }
            draw_chain_aim(w, alpha);
            if self.cut.is_some() {
                draw_mushrooms(art, w, cam);
            }
            self.draw_lamp_shadows(art, w, alpha, cam);
            draw_wrecks(art, w);
            // 예고는 빛 그림자 위에(0326): 그림자 밑에 깔리면 버섯 곁에서 테두리까지 묻혔다. 잉크는 바닥의 보색(0327).
            let floor = w
                .room
                .grid
                .as_ref()
                .and(self.terrain.first())
                .map(|t| t.2.clone());
            // 큰 풀이 있는 곳(2장)에서는 예고를 풀 **위**에 그린다(S5) — 풀 포기는 정렬 그리기라 그 뒤로 미룬다.
            if !over_grass {
                draw_telegraphs(w, alpha, floor.clone());
            }
            draw_deep_final(w);
            draw_sorted(art, w, alpha, None);
            draw_nest(w);
            draw_dream_pen(w, cam);
            vines::draw_held_cutting(w, alpha);
            ridge::draw_held_packs(w, alpha);
            if over_grass {
                draw_telegraphs(w, alpha, floor);
                draw_jump_aim(w, alpha);
                draw_ledge_aim(w);
            }
            draw_player_fx(&w.player, alpha);
            draw_fx(w);
            draw_pollen(w, cam);
            draw_gust(w, cam);
            jay::draw_acorns_air(w);
            draw_falling_rocks(w);
            draw_waves(w);
            draw_ambient(w, cam, false);
            draw_overhead_falls(w, cam);
            if self.cut.is_some() {
                self.draw_light_map(art, w, alpha, cam);
                for l in &w.loot {
                    draw_loot(l, alpha, w.time, true);
                }
            } else {
                draw_darkness(art, w, alpha, cam);
            }
            draw_gloom(art, w, cam);
            // 이야기 물건의 반짝임은 어둠·그늘 위에 한 번 더(0258): 바닥에 그린 몸은 어둠에 묻혀도 "놓인 물건"은 보인다.
            for (item, at) in w.story.pickups() {
                draw_story_pickup(item, at, w.time, true);
            }
            draw_save_lights(w, cam, self.light.as_ref());
            draw_world_lights(
                w,
                cam,
                alpha,
                self.light.as_ref(),
                art.sunny.as_ref().map(|s| &s.sheet),
            );
            if draw_super_dim(w, cam) {
                draw_nail(art, &w.player, alpha, w.time);
                draw_player_fx(&w.player, alpha);
            }
        } else {
            clear_background(BG);
            draw_room(w);
            draw_telegraphs(w, alpha, None);
            for p in &w.projectiles {
                draw_projectile(p, alpha);
            }
            for e in &w.enemies {
                draw_enemy(None, e, alpha, w.time, w.juice.feel.hitstop, false);
            }
            draw_drill_trail(None, &w.player, alpha);
            draw_charge_under(&w.player, alpha);
            draw_jump_aim(w, alpha);
            draw_ledge_aim(w);
            draw_chain_aim(w, alpha);
            draw_player(&w.player, alpha, w.time);
            draw_player_fx(&w.player, alpha);
            draw_fx(w);
            draw_falling_rocks(w);
            draw_waves(w);
            if draw_super_dim(w, cam) {
                draw_player(&w.player, alpha, w.time);
                draw_player_fx(&w.player, alpha);
            }
        }
        if w.debug.hitboxes {
            draw_hitboxes(w, alpha);
        }
        // 화면 전체 덮개는 화면에 고정(흔들림·스크롤 없이). HUD 막대는 화면 패스(draw_hud)에서 — 렌더 타깃에
        // 그리면 소수점 밀기에 같이 흔들린다.
        self.cam.target = center;
        set_camera(&self.cam);
        if crate::view::frames() {
            draw_frames();
        }
        if w.juice.feel.flash > 0.0 {
            // 벽 쿵 번쩍임. 번쩍임 설정을 따른다(0이면 끈다: 눈이 예민한 사람).
            let k = (w.juice.feel.flash / t::DRILL_WALL_FLASH).min(1.0) * flash_mul.min(1.0);
            draw_rectangle(0.0, 0.0, rw(), rh(), Color::new(1.0, 0.97, 0.9, 0.55 * k));
        }
        if w.juice.feel.hurt > 0.0 {
            // 맞음 테두리: 가장자리부터 안으로 옅어지는 붉은 띠. 번쩍임 설정을 따른다(흔들림 0이어도 맞은 건 보이게, 0269).
            let k = (w.juice.feel.hurt / t::PLAYER_HURT_EDGE).min(1.0) * flash_mul.min(1.0);
            for i in 0..8 {
                let a = 0.6 * k * (1.0 - i as f32 / 8.0);
                let inset = i as f32 * 2.0;
                draw_rectangle_lines(
                    inset,
                    inset,
                    rw() - 2.0 * inset,
                    rh() - 2.0 * inset,
                    4.0,
                    Color::new(0.95, 0.12, 0.14, a),
                );
            }
        }
        let fade = w.fade_alpha();
        // 수관 마을의 층 사이(0384): 검정 대신 줄기 속 단면 — 덮개는 검정보다 빨리 찬다.
        let climb = w.adv.fade.and_then(|f| match f.kind {
            crate::adventure::Transition::Climb(dir) => Some((dir, f.t)),
            _ => None,
        });
        if let Some((dir, clock)) = climb {
            canopy::draw_climb(self.art.as_ref(), w, dir, clock, (fade * 1.8).min(1.0));
        } else if fade > 0.0 {
            draw_rectangle(0.0, 0.0, rw(), rh(), Color::new(0.0, 0.0, 0.0, fade));
        }
        if let Some(d) = w.descent() {
            draw_descent(self.art.as_ref(), w, d, self.descent_clock, d.cover);
        }
    }

    /// 화면 패스: 렌더 타깃을 정수 배율 + 레터박스로 올리고, 그 배치를 돌려준다.
    /// 0325: 화면이 바뀌면 시야와 렌더 타깃을 다시 맞춘다. 프레임 맨 앞에서 부른다.
    pub fn fit_view(&mut self) {
        crate::safe_area::refresh();
        let d = miniquad::window::dpi_scale().max(0.01);
        let (_, w, h) = crate::view::fit(screen_width() * d, screen_height() * d);
        if !crate::view::set(w, h) {
            return;
        }
        let mk = || {
            let d = render_target(w + 1, h + 1);
            d.texture.set_filter(FilterMode::Nearest);
            d
        };
        self.rt = mk();
        self.dark_rt = mk();
        self.sun_rt = mk();
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, rw(), rh()));
        cam.render_target = Some(self.rt.clone());
        self.cam = cam;
    }

    pub fn present(&self) -> Ui {
        set_default_camera();
        clear_background(BLACK);
        // 배율은 기기 픽셀로 잰다(0325): 논리 픽셀로 재면 dpi가 2.625인 휴대폰은 논리 ×2(기기 ×5.25 — 점이 고르지 않다)에
        // 양옆이 크게 남았다. 기기 픽셀 정수 배율 `ps`를 논리 좌표로 옮긴 것이 `scale`, 자리도 기기 픽셀에서 내림한다.
        let d = miniquad::window::dpi_scale().max(0.01);
        let (ps, _, _) = crate::view::fit(screen_width() * d, screen_height() * d);
        let scale = ps / d;
        let (pw, ph) = (crate::view::w() * ps, crate::view::h() * ps);
        let (dw, dh) = (pw / d, ph / d);
        let x = ((screen_width() * d - pw) / 2.0).floor() / d;
        let y = ((screen_height() * d - ph) / 2.0).floor() / d;
        // 카메라 소수점만큼 기기 px로 민다(정수 기기 px로 반올림: 배율 4면 게임 px의 1/4 단위로 부드럽게).
        let shift = (self.subpixel * ps).round() / d;
        let bend = self
            .shock
            .as_ref()
            .filter(|_| self.shocks.iter().any(|s| s.w > 0.0));
        if let Some(m) = bend {
            m.set_uniform("Size", vec2(rw(), rh()));
            m.set_uniform("Flip", SHOCK_FLIP);
            m.set_uniform("Width", t::SHOCK_WIDTH);
            for (i, s) in self.shocks.iter().enumerate() {
                m.set_uniform(&format!("S{i}"), *s);
            }
            gl_use_material(m);
        }
        draw_texture_ex(
            &self.rt.texture,
            x - shift.x,
            y - shift.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rw() * scale, rh() * scale)),
                // macroquad 0.4.16: from_display_rect + render_target 조합은 상하가 뒤집혀 나온다(실행 확인 2026-10-24).
                flip_y: true,
                ..Default::default()
            },
        );
        if bend.is_some() {
            gl_use_default_material();
        }
        // 1px 여분이 화면 칸 밖(오른쪽·아래 레터박스)으로 나온 것을 덮는다.
        let (sw, sh) = (screen_width(), screen_height());
        draw_rectangle(x + dw, 0.0, sw - x - dw, sh, BLACK);
        draw_rectangle(0.0, y + dh, sw, sh - y - dh, BLACK);
        let ui = Ui {
            scale,
            // UI는 시야 가운데의 320×180 칸에(0325).
            ox: x + crate::view::margin().x * scale,
            oy: y + crate::view::margin().y * scale,
            font: self.fonts.for_lang(crate::i18n::lang()),
            base: self.fonts.base.clone(),
            outline: false,
            fade: 1.0,
        };
        let key = (
            crate::i18n::lang(),
            scale.to_bits(),
            miniquad::window::dpi_scale().to_bits(),
        );
        if self.warmed.get() != Some(key) {
            self.warmed.set(Some(key));
            ui.warm(&crate::i18n::s().glyphs(), crate::ui::FONT_PX);
            // 두 배 크기 글(타이틀 로고·쓰러짐)도 미리 굽는다. 그리는 도중 아틀라스가 커지면 그 프레임 글이 지워진 텍스처를 본다.
            let big = format!("Naïl{}", crate::i18n::s().dead);
            ui.warm(&big, crate::ui::FONT_PX * 2.0);
            // 개발 화면(시나리오 목록·대화 검수 등)은 번역하지 않는 한국어라(0013) 다른 언어에서는 그 글자가 표 밖이다 —
            // 처음 그릴 때 아틀라스가 넘쳐 "already deleted texture"(KB text-rendering). 개발 판에서만 Galmuri 한글 2,350자를 다 굽는다.
            #[cfg(feature = "dev")]
            ui.with_base_font()
                .warm(include_str!("../dev_hangul.txt"), crate::ui::FONT_PX);
        }
        ui
    }

    /// 월드 좌표 → 이번 프레임 화면 좌표(월드 패스가 끝난 뒤 그리는 컷씬 배우용).
    /// 오프닝은 카메라가 (0, 0)인 첫 화면이라 그냥 써도 맞았지만, 지도 다른 곳의 컷씬(보스 처치)은 화면 밖으로 나갔다.
    pub fn to_view(&self, p: Vec2) -> Vec2 {
        p - self.view_origin
    }

    /// 월드 자리 → UI 칸 좌표(말풍선): 그림이 화면에 놓이는 셈 그대로 — 지난 프레임의 보간 카메라 정수 부분 + 흔들림
    /// (`view_origin`)과 화면에서 민 소수점(`subpixel`, 0034). 전엔 말풍선만 보간 안 한 카메라를 반올림해 썼다 — 카메라가
    /// 움직이면 그림과 1px씩 어긋나 떨려 보였다(◆4 사장 "화면과 같이 움직이면 상호작용 팝업이 떨려 보임").
    pub fn world_to_ui(&self, p: Vec2) -> Vec2 {
        let d = miniquad::window::dpi_scale().max(0.01);
        let (ps, _, _) = crate::view::fit(screen_width() * d, screen_height() * d);
        p.round() - self.view_origin - (self.subpixel * ps).round() / ps - crate::view::margin()
    }

    /// 컷씬 배우(그림이 있는 이웃). 그림이 없으면 색 동그라미.
    pub fn draw_actor_sprite(&self, row: u32, pos: Vec2, facing: Vec2, moving: bool, color: Color) {
        match self.art.as_ref() {
            Some(art) if art.critter(0, row).is_some() => {
                draw_critter_at(art, row, pos, facing.x < 0.0, moving, get_time() as f32)
            }
            _ => draw_actor(pos, facing, color),
        }
    }

    /// 도감 그림: critters `row`줄 `frame`칸(새 그림 시트면 그 시트, `Art::critter`)을 논리 사각형 `r`에 —
    /// 칸이 아니라 몸 자리(`CritterCell::body`)를 가운데에 맞춰 키운다.
    pub fn draw_critter(&self, ui: &Ui, r: Rect, row: u32, frame: u32) {
        let Some(c) = self.art.as_ref().and_then(|a| a.critter(frame, row)) else {
            return;
        };
        draw_body_fit(ui, r, c.tex, c.src, c.size, c.body);
    }

    /// 도감 칸(0481)에서 시트만으로 못 서는 몸: 시트 파일이 없는 주인(토리·조청 할배, 0485)은 싸움과 같은
    /// 코드 그림으로. 그 밖은 `false`(시트로 그린다).
    pub fn draw_dex_stand_in(&self, ui: &Ui, r: Rect, kind: crate::enemy::Kind) -> bool {
        use crate::enemy::{Enemy, Kind};
        // 몸이 차지하는 칸(발 자리 기준): 가운데에 맞추고, 칸을 넘으면 점이 고른 배율까지 줄인다.
        let jay_sheet = self
            .art
            .as_ref()
            .is_some_and(|a| a.critter_is_big(crate::art::JAY_ROW));
        let warden_sheet = self
            .art
            .as_ref()
            .is_some_and(|a| a.critter_is_big(crate::art::WARDEN_ROW));
        let body = match kind {
            Kind::Jay if jay_sheet => return false,
            Kind::Warden if warden_sheet => return false,
            Kind::Jay => Rect::new(-9.0, -13.0, 20.0, 17.0),
            Kind::Warden => Rect::new(-20.0, -22.0, 40.0, 28.0),
            _ => return false,
        };
        let fit = (r.w / body.w).min(r.h / body.h).min(2.0);
        let k = (fit * ui.scale).floor().max(1.0);
        let c = ui.px(vec2(r.x + r.w / 2.0, r.y + r.h / 2.0)) - body.center() * k;
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl
            .push_model_matrix(Mat4::from_scale_rotation_translation(
                vec3(k, k, 1.0),
                Quat::IDENTITY,
                vec3(c.x.round(), c.y.round(), 0.0),
            ));
        let mut e = Enemy::new(kind, Vec2::ZERO);
        e.facing = vec2(1.0, 0.0);
        match kind {
            Kind::Jay => {
                // 가지에 앉은 모습(날개를 접은 칸).
                e.spent = true;
                jay::draw_jay(None, &e, Vec2::ZERO, 0.0);
            }
            _ => warden::draw_warden(None, &e, Vec2::ZERO, 0.0),
        }
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.pop_model_matrix();
        true
    }

    /// 안내 화면의 힌트 그림(0180): 논리 사각형 `r` 안에, 게임 픽셀을 화면 배율 그대로(정수) 찍는다.
    pub fn draw_help_pic(&self, ui: &Ui, pic: crate::help::Pic, r: Rect, t: f32) {
        ui.rect(r, Color::new(0.20, 0.30, 0.18, 1.0));
        let o = ui.px(vec2(r.x, r.y));
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl
            .push_model_matrix(Mat4::from_scale_rotation_translation(
                vec3(ui.scale, ui.scale, 1.0),
                Quat::IDENTITY,
                vec3(o.x.round(), o.y.round(), 0.0),
            ));
        help::draw_pic(self.art.as_ref(), pic, r.w, r.h, t);
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.pop_model_matrix();
        ui.rect_lines(r, crate::ui::BORDER);
    }

    /// 대화창 초상화를 논리 사각형 `r`(44×44) 안에 찍는다. 원본 1px = 게임 픽셀 반(화면 배율의 절반, 정수).
    /// 배율이 홀수면 내림이라 조금 작아지지만 픽셀은 고르게 남는다. 그림이 없으면 false.
    /// 앨범 칸: 일러스트의 첫 화면(패닝 시작 자리)을 줄여서. 그림이 없으면 어두운 칸.
    pub fn draw_illust_thumb(&self, ui: &Ui, il: crate::illust::Illust, r: Rect) {
        use crate::illust::{VIEW_H, VIEW_W};
        let p = ui.px(vec2(r.x, r.y));
        let (w, h) = (r.w * ui.scale, r.h * ui.scale);
        let tex = self
            .art
            .as_ref()
            .and_then(|a| a.illust.get(il.index()))
            .and_then(|t| t.as_ref());
        match tex {
            Some(tex) => draw_texture_ex(
                tex,
                p.x,
                p.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    source: Some(Rect::new(0.0, 0.0, VIEW_W, VIEW_H)),
                    ..Default::default()
                },
            ),
            None => draw_rectangle(p.x, p.y, w, h, Color::new(0.08, 0.06, 0.10, 1.0)),
        }
    }

    /// 타이틀 바탕(docs/decisions/0083): 어둠 속 땅의 단면, 천천히 흐르는 안개 두 겹, 반딧불(굴 방·뿌리 사이),
    /// 물든 뿌리 끝에서 떠오르는 보라 알갱이, 메뉴 뒤 옅은 어둠. 그림이 없으면 아무것도 하지 않는다
    /// (월드 패스의 선 바탕이 남는다). `t`는 초(움직임만, 상태 없음).
    pub fn draw_title_art(&self, ui: &Ui, t: f32) {
        use crate::illust::{VIEW_H, VIEW_W};
        let Some(art) = self.art.as_ref() else {
            return;
        };
        let Some(tex) = art.title.as_ref() else {
            return;
        };
        // 그림 둘레(4:3 · 휴대폰에서 320×180 칸 밖)는 검게 — 사장 2026-12-03 "컷씬이나 메뉴는 배경 화면 넣지 않는 게
        // 다 좋아 보임. 검은 배경으로"(0325). 그림 장면(`draw_illust`)도 둘레가 검다.
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), BLACK);
        let o = ui.px(vec2(0.0, 0.0));
        let k = ui.scale / 2.0;
        draw_texture_ex(
            tex,
            o.x,
            o.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(VIEW_W * k, VIEW_H * k)),
                ..Default::default()
            },
        );
        // 안개: 가로로 이어진 그림을 옆으로 굴린다(두 조각으로 그려 화면 밖으로 넘치지 않게). 게임 1px(원본 2px)씩.
        if let Some(fog) = art.title_fog.as_ref() {
            for (speed, alpha, flip) in [(5.0, 0.8, false), (9.0, 0.45, true)] {
                let off = ((t * speed / 2.0).floor() * 2.0).rem_euclid(VIEW_W);
                let c = Color::new(1.0, 1.0, 1.0, alpha);
                for (sx, sw, dx) in [(off, VIEW_W - off, 0.0), (0.0, off, VIEW_W - off)] {
                    if sw <= 0.0 {
                        continue;
                    }
                    draw_texture_ex(
                        fog,
                        o.x + dx * k,
                        o.y,
                        c,
                        DrawTextureParams {
                            dest_size: Some(vec2(sw * k, VIEW_H * k)),
                            source: Some(Rect::new(sx, 0.0, sw, VIEW_H)),
                            flip_y: flip,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        // 원본 px(640×360) 좌표로 작은 네모 하나.
        let dot = |x: f32, y: f32, size: f32, c: Color| {
            draw_rectangle(
                (o.x + x * k).round(),
                (o.y + y * k).round(),
                (size * k).max(1.0).round(),
                (size * k).max(1.0).round(),
                c,
            );
        };
        // 반딧불: 자리마다 느린 8자 + 깜빡임. 둘은 굴 방 안, 하나는 굴길, 나머지는 뿌리 사이 어둠.
        const FLIES: [(f32, f32, f32); 7] = [
            (126.0, 256.0, 0.0),
            (176.0, 266.0, 1.7),
            (88.0, 176.0, 3.1),
            (330.0, 196.0, 4.4),
            (430.0, 250.0, 2.2),
            (600.0, 220.0, 5.3),
            (270.0, 292.0, 0.9),
        ];
        for (i, &(x, y, ph)) in FLIES.iter().enumerate() {
            if !keep_share(i, self.effects) {
                continue;
            }
            let s = 0.35 + 0.07 * i as f32;
            let px = x + (t * s + ph).sin() * 10.0;
            let py = y + (t * s * 2.0 + ph).sin() * 5.0;
            let a = 0.35 + 0.65 * (t * 2.3 + ph * 1.7).sin().max(0.0);
            dot(
                px - 2.0,
                py - 2.0,
                6.0,
                Color::new(1.0, 0.92, 0.55, 0.16 * a),
            );
            dot(px, py, 2.0, Color::new(1.0, 0.97, 0.75, a));
        }
        // 물든 뿌리 끝(오른쪽 아래)에서 보라 알갱이가 천천히 떠올라 사라진다.
        for i in 0..9 {
            if !keep_share(i, self.effects) {
                continue;
            }
            let f = i as f32;
            let period = 7.0 + (f * 1.37) % 3.0;
            let p = ((t + f * 2.9) / period).fract();
            let x = 470.0 + (f * 53.0) % 160.0 + (p * 6.0 + f).sin() * 6.0;
            let y = 352.0 - p * 120.0;
            let a = (p * 4.0).min(1.0) * (1.0 - p) * 0.8;
            dot(x, y, 2.0, Color::new(0.78, 0.6, 1.0, a));
        }
        // 메뉴 뒤 어둠은 타이틀 화면이 메뉴 줄 수에 맞춰 둥글게 깐다(`draw_soft_shade`, 0152).
        // 예전엔 여기서 크기가 정해진 네모 두 겹(166×98)을 늘 깔아, 줄이 넷뿐이면 아래가 비고 하늘 위에 모서리가 보였다.
    }

    /// 가장자리 없는 둥근 그늘(0152): 빛 얼룩 텍스처(가운데 진하고 바깥으로 부드럽게 0)를 어둡게 `r` 둘레에 깐다.
    /// 그림 위 글 뒤에 네모를 두면 UI 상자가 그림 위에 뜬 것처럼 보인다(사장 "메뉴 뒤쪽 음영 배경 때문에 거슬린다").
    pub fn draw_soft_shade(&self, ui: &Ui, r: Rect, alpha: f32) {
        let Some(art) = self.art.as_ref() else {
            ui.rect(r, Color::new(0.03, 0.02, 0.04, alpha * 0.6));
            return;
        };
        // 얼룩은 가장자리로 갈수록 옅어지니, 글 자리가 진한 안쪽에 들어오게 넉넉히 키운다.
        let (w, h) = (r.w * 1.6 + 24.0, r.h * 1.9 + 24.0);
        let c = r.center();
        let o = ui.px(vec2(c.x - w / 2.0, c.y - h / 2.0));
        draw_texture_ex(
            &art.light,
            o.x,
            o.y,
            Color::new(0.03, 0.02, 0.04, alpha),
            DrawTextureParams {
                dest_size: Some(vec2(w * ui.scale, h * ui.scale)),
                ..Default::default()
            },
        );
    }

    /// 컷씬 일러스트를 게임 화면 전체에(docs/decisions/0039). 원본 1px = 화면 배율/2 px(초상화와 같은 2배 밀도).
    /// 홀수 배율에서는 원본 픽셀이 1.5배처럼 고르지 않게 늘어난다 — 그래서 그림은 2×2 점으로 만들고 1px 디더를 쓰지 않는다.
    /// `t`는 그림이 뜬 뒤 흐른 시간(패닝·입자).
    pub fn draw_illust(&self, ui: &Ui, il: crate::illust::Illust, t: f32) {
        use crate::illust::{self, VIEW_H, VIEW_W};
        let o = ui.px(vec2(0.0, 0.0));
        let k = ui.scale / 2.0;
        let (w, h) = (VIEW_W * k, VIEW_H * k);
        let spec = il.spec();
        let tex = self
            .art
            .as_ref()
            .and_then(|a| a.illust.get(il.index()))
            .and_then(|t| t.as_ref());
        match tex {
            Some(tex) => {
                let pan = illust::pan_at(&spec, t);
                draw_texture_ex(
                    tex,
                    o.x,
                    o.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(w, h)),
                        source: Some(Rect::new(pan.x, pan.y, VIEW_W, VIEW_H)),
                        ..Default::default()
                    },
                );
            }
            None => draw_rectangle(o.x, o.y, w, h, Color::new(0.08, 0.06, 0.10, 1.0)),
        }
        for (i, p) in illust::particles(spec.fx, t).into_iter().enumerate() {
            if !keep_share(i, self.effects) {
                continue;
            }
            draw_rectangle(
                (o.x + p.pos.x * k).round(),
                (o.y + p.pos.y * k).round(),
                (p.size * k).max(1.0).round(),
                (p.size * k).max(1.0).round(),
                p.color,
            );
        }
    }

    /// 이웃의 작은 얼굴을 칸 `r` 한가운데에(가방의 배운 손 줄, 0471). 모르는 손은 검은 그림자로.
    pub fn draw_hand_face(&self, ui: &Ui, r: Rect, who: world::Who, tint: Color) {
        let Some((tex, src)) = self.art.as_ref().and_then(|a| a.hand_face(who)) else {
            return;
        };
        // 낀 표시 "E"(왼쪽 위)를 비켜 오른쪽 아래로 2px.
        let at = r.center() - Vec2::splat(art::FACE_PX / 2.0 - 2.0);
        ui.sprite(tex, src, at.x.round(), at.y.round(), tint);
    }

    pub fn draw_portrait(&self, ui: &Ui, r: Rect, frame: u32) -> bool {
        let Some(tex) = self.art.as_ref().and_then(|a| a.portraits.as_ref()) else {
            return false;
        };
        let size = portrait_px(ui.scale);
        let p = ui.px(vec2(r.x, r.y));
        let (bw, bh) = (r.w * ui.scale, r.h * ui.scale);
        draw_texture_ex(
            tex,
            (p.x + (bw - size) / 2.0).round(),
            (p.y + (bh - size)).round(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(art::inset(Rect::new(
                    (frame % art::PORTRAIT_COLS) as f32 * art::PORTRAIT,
                    (frame / art::PORTRAIT_COLS) as f32 * art::PORTRAIT,
                    art::PORTRAIT,
                    art::PORTRAIT,
                ))),
                ..Default::default()
            },
        );
        true
    }

    /// 화면 가장자리 비네트(컷씬). 게임 화면 위에 타원형으로 덮는다. 그림 에셋이 없으면 생략.
    pub fn draw_vignette(&self, ui: &Ui, amount: f32) {
        let Some(art) = &self.art else { return };
        if amount <= 0.0 {
            return;
        }
        let (w, h) = (crate::view::w() * ui.scale, crate::view::h() * ui.scale);
        let m = crate::view::margin() * ui.scale;
        let ui = &Ui {
            ox: ui.ox - m.x,
            oy: ui.oy - m.y,
            ..ui.clone()
        };
        // 마스크는 가운데 35% 반지름까지 투명. 화면을 조금 넘게 늘려 모서리가 가장 어둡게.
        let (dw, dh) = (w * 1.25, h * 1.45);
        draw_texture_ex(
            &art.dark,
            ui.ox + (w - dw) / 2.0,
            ui.oy + (h - dh) / 2.0,
            Color::new(1.0, 1.0, 1.0, amount),
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    }

    /// 인게임 HUD(실제 해상도): 반딧불 수, 웨이브·처치, 디버그 줄.
    pub fn draw_hud(&self, ui: &Ui, w: &World, gamepad_count: usize) {
        if crate::view::frames() {
            // 비율 틀 범례(개발 전용 글, 0013 예외): 틀은 시야보다 클 수 있어 이름은 보장 영역 안 왼쪽에 모아 쓴다.
            let out = ui.with_outline();
            let cur = format!("이 화면 {}×{}", crate::view::w(), crate::view::h());
            out.text(&cur, 6.0, 22.0, crate::ui::FONT_PX, WHITE);
            for (i, (name, fw, fh)) in crate::view::FRAMES.iter().enumerate() {
                let label = format!("{name} {fw}×{fh}");
                out.text(
                    &label,
                    6.0,
                    32.0 + i as f32 * 10.0,
                    crate::ui::FONT_PX,
                    frame_color(i),
                );
            }
        }
        // 내려가는 전환(0156): 단면이 화면을 덮는 동안은 HUD 대신 깊이 숫자만.
        if let Some(d) = w.descent() {
            if d.cover > 0.5 {
                let a = ((d.cover - 0.5) * 2.0).min(1.0);
                let m = d.depth_m.round() as u32;
                let s = crate::i18n::fill(crate::i18n::s().depth_m, &[&m]);
                let out = ui.with_outline();
                out.text_center(
                    &s,
                    160.0,
                    150.0,
                    crate::ui::FONT_PX,
                    Color::new(0.95, 0.88, 0.72, a),
                );
                return;
            }
        }
        let sheet = self
            .art
            .as_ref()
            .and_then(|a| a.sunny.as_ref())
            .map(|s| &s.sheet);
        // 0325: HUD 조각을 시야의 가장자리에 붙인다.
        let base = ui;
        // HUD 조각은 플레이어가 곁에 오면 옅어진다(0327): 플레이어 몸이 화면의 어디에 있나를 먼저 적어 둔다.
        hud::note_body(base, w);
        let ui = &base.pin(-1, -1);
        // 왼쪽 위 바탕판(0091): 체력·반딧불·씨앗이 밝은 바닥 위에서 묻혔다. 오른쪽 끝은 가운데 이름표가 피한다(0253).
        let left_end = {
            let gx = 3.0 + w.player.stats.max_hp as f32 * hp_step(sheet) + 5.0;
            let sx = gx + 7.0 + ui.text_w(&w.inv.glowbugs.to_string(), crate::ui::FONT_PX) + 6.0;
            let tx = if sheet.is_some() { sx + 9.0 } else { sx + 5.0 };
            let end = tx + ui.text_w(&w.inv.seeds.to_string(), crate::ui::FONT_PX);
            end + 3.0
        };
        // 왼쪽 위 덩어리(바탕판 + 실뿌리 줄)는 한 번에 옅어진다.
        let tl = hud::near_fade(ui, Rect::new(0.0, -1.0, left_end, 22.0));
        let ui = &ui.faded(tl);
        hud_plate(ui, Rect::new(0.0, -1.0, left_end, 13.0));
        draw_hud_bars(base, w, self.art.as_ref(), tl);
        let out = ui.with_outline();
        // 반딧불: 체력 칸 오른쪽. 숫자는 언어 폰트(숫자는 모든 폰트에 있다). 글자 윗부분이 화면 밖으로 잘리지 않게 y ≥ 1.
        let x = 3.0 + w.player.stats.max_hp as f32 * hp_step(sheet) + 5.0;
        let pulse = 0.6 + 0.4 * (w.time * 3.0).sin().abs();
        // 반딧불 아이콘: 숨쉬는 빛 + 밝은 몸 + 머리 한 점(가운데 줄을 그으면 "="로 읽혔다).
        ui.rect(
            Rect::new(x - 1.0, 1.0, 5.0, 5.0),
            Color::new(0.85, 1.0, 0.45, 0.25 * pulse),
        );
        ui.rect(
            Rect::new(x, 2.0, 3.0, 3.0),
            Color::new(0.85, 1.0, 0.45, 0.5 + 0.5 * pulse),
        );
        ui.rect(Rect::new(x + 1.0, 1.0, 1.0, 1.0), OUTLINE);
        out.text(
            &w.inv.glowbugs.to_string(),
            x + 5.0,
            1.0,
            crate::ui::FONT_PX,
            crate::ui::TEXT,
        );
        // 씨앗(상점 화폐): 반딧불 오른쪽. 팩이 있으면 새싹 아이콘(0077).
        let sx = x + 7.0 + ui.text_w(&w.inv.glowbugs.to_string(), crate::ui::FONT_PX) + 6.0;
        let tx = if let Some(sheet) = sheet {
            ui.sprite(
                sheet,
                crate::sunny::rect(crate::sunny::SPROUT),
                sx - 2.0,
                0.0,
                WHITE,
            );
            sx + 9.0
        } else {
            ui.rect(Rect::new(sx, 1.0, 3.0, 4.0), OUTLINE);
            ui.rect(Rect::new(sx + 0.5, 1.5, 2.0, 3.0), world::SEED);
            ui.rect(
                Rect::new(sx + 1.0, 0.0, 2.0, 1.0),
                Color::new(0.45, 0.78, 0.35, 1.0),
            );
            sx + 5.0
        };
        out.text(
            &w.inv.seeds.to_string(),
            tx,
            1.0,
            crate::ui::FONT_PX,
            crate::ui::TEXT,
        );
        draw_quick_slots(&base.pin(-1, 1), w);
        if self.minimap {
            draw_minimap(&base.pin(1, -1), w);
        }
        self.draw_biome_card(base, w);
        self.draw_boss_card(base, w);
        draw_exit_mark(base, w);
        draw_guard_mark(base, w);
        let ui = &base.pin(0, -1);
        if let Some((r, lines, a)) = toast_box(ui, w) {
            let line_h = crate::ui::FONT_PX + 2.0;
            ui.rect(r, Color::new(0.07, 0.05, 0.09, 0.9 * a));
            ui.rect_lines(r, Color::new(0.90, 0.71, 0.47, a));
            for (i, l) in lines.iter().enumerate() {
                ui.text_center(
                    l,
                    160.0,
                    r.y + 3.0 + i as f32 * line_h,
                    crate::ui::FONT_PX,
                    Color::new(0.92, 0.86, 0.76, a),
                );
            }
        }
        draw_boss_bar(ui, w, left_end);
        draw_deep_bar(ui, w, left_end);
        draw_fight_bar(ui, w, left_end);
        draw_guard_bar(ui, w, left_end);
        draw_hud_screen(w, base.scale, base.ox, base.oy, gamepad_count);
    }

    /// 마을 창 그림(0269, 요구 2.5): 꾸미기·짐을 월드에서 그리는 그 함수 그대로 `r` 안에 `zoom`배로(그림 두 벌을 두지 않는다).
    /// 바닥 발 줄은 `r` 아래쪽 4px 위.
    pub fn draw_village_pic(&self, ui: &Ui, pic: VillagePic, r: Rect, t: f32, zoom: f32) {
        let o = ui.px(vec2(r.x, r.y));
        let k = ui.scale * zoom;
        let gl = unsafe { get_internal_gl() };
        // 칸 밖으로 넘치지 않게 자른다(팩 그림·꽃밭은 칸보다 크다). 가위는 실제 화면 픽셀(dpi 배율) 기준.
        let d = miniquad::window::dpi_scale();
        gl.quad_gl.scissor(Some((
            (o.x * d) as i32,
            (o.y * d) as i32,
            (r.w * ui.scale * d).ceil() as i32,
            (r.h * ui.scale * d).ceil() as i32,
        )));
        gl.quad_gl
            .push_model_matrix(Mat4::from_scale_rotation_translation(
                vec3(k, k, 1.0),
                Quat::IDENTITY,
                vec3(o.x.round(), o.y.round(), 0.0),
            ));
        // 그림 좌표(게임 px): 칸 가운데 아래.
        let foot = vec2(r.w / zoom / 2.0, r.h / zoom - 4.0);
        match pic {
            // 마을에 놓이는 그림과 같은 것을 창에도(`draw_decor_art` 한 곳).
            VillagePic::Decor(i) => {
                props::draw_decor_art(self.art.as_ref(), i, foot - vec2(0.0, 4.0), t)
            }
            VillagePic::Pack(crate::village::PackKind::Berry) => {
                draw_berry(foot.x, foot.y - 5.0, 1.0, 1.0)
            }
            VillagePic::Pack(crate::village::PackKind::Worm) => {
                actors::draw_worm(foot - vec2(0.0, 3.0), t * 6.0, 0.9)
            }
            // 씨앗 주머니: 알 셋만. 바닥에 놓인 줍는 것의 표시(빛 자리·퍼지는 고리·별, `draw_pickup_mark`)는 창에서 그리지 않는다 —
            // 셋이 제각각 반짝여 너무 빨랐다(사장 2026-11-23).
            VillagePic::Pack(crate::village::PackKind::Pouch) => {
                for (dx, dy) in [(0.0, -5.0), (-5.0, 0.0), (5.0, 0.0)] {
                    draw_seed((foot + vec2(dx, dy - 5.0)).round());
                }
            }
            VillagePic::Spot(spot) => self.draw_note_spot(spot, foot, t),
            // 아이콘은 몸만(모모의 자리 올림·토끼풀의 아기들은 마을에서만), 할매는 눈을 뜬 모습.
            VillagePic::Neighbor(who) => {
                if let Some(art) = self.art.as_ref() {
                    draw_neighbor_body(art, who, foot, false, true, t);
                }
            }
            VillagePic::Road(i) => {
                if let Some(art) = self.art.as_ref() {
                    draw_road_person(art, i, foot, t);
                }
            }
            VillagePic::Plot(p) => {
                let at = foot - vec2(0.0, 4.0);
                let art = self.art.as_ref();
                let hub = art.and_then(|a| a.hub.as_ref());
                let sown = matches!(p, crate::garden::Plot::Growing { age: 0, .. });
                props::draw_plot_soil(hub, at, sown);
                props::draw_crop(
                    hub,
                    art.and_then(|a| a.sunny.as_ref()),
                    art.and_then(|a| a.plants.as_ref()),
                    p,
                    at,
                    t,
                );
            }
        }
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.pop_model_matrix();
        gl.quad_gl.scissor(None);
    }

    /// 수첩 장소 그림: 마을 지도에서 쓰는 그림 그대로(발밑 `foot`).
    fn draw_note_spot(&self, spot: crate::village_notes::Spot, foot: Vec2, t: f32) {
        use crate::village_notes::Spot;
        let art = self.art.as_ref();
        match spot {
            Spot::Tree => match art.and_then(|a| a.tree.as_ref()) {
                Some(tex) => art::draw_tree(tex, 4, foot),
                None => draw_great_tree(foot - vec2(0.0, 8.0), 4, t),
            },
            Spot::Fire => {
                let r = Rect::new(foot.x - 8.0, foot.y - 14.0, 16.0, 16.0);
                match art.and_then(|a| a.sunny.as_ref()) {
                    Some(sunny) => {
                        draw_campfire_sunny(sunny, art.and_then(|a| a.hub.as_ref()), r, t)
                    }
                    None => draw_campfire(r, t),
                }
            }
            Spot::Gate => match art.and_then(|a| a.hub.as_ref()) {
                Some(h) => art::draw_hub(h, art::HUB_GATE, foot + vec2(-5.0, 4.0), WHITE),
                None => draw_exit(foot - vec2(0.0, 6.0), t, true),
            },
            Spot::Spring => {
                let hub = art.and_then(|a| a.hub.as_ref());
                props::draw_village_spring(hub, foot - vec2(0.0, 6.0), t)
            }
            // 빈 자리: 마을에 놓인 통나무 자리 그림 그대로(전에는 그림이 있어도 대신 그림을 불렀다, 2026-11-27 조사).
            Spot::Seat => {
                let r = Rect::new(foot.x - 8.0, foot.y - 14.0, 16.0, 16.0);
                match art.and_then(|a| a.hub.as_ref()) {
                    Some(hub) => draw_seat_hub(hub, r, 0),
                    None => draw_seat(r, 0),
                }
            }
            Spot::Loop => {
                let hub = art.and_then(|a| a.hub.as_ref());
                draw_dream_loop(hub, foot - vec2(0.0, 2.0), t)
            }
            Spot::Trace(i) => {
                let hub = art.and_then(|a| a.hub.as_ref());
                sorted::draw_quest_trace(hub, i as usize, foot - vec2(0.0, 3.0), t)
            }
            Spot::Lamps => {
                let hub = art.and_then(|a| a.hub.as_ref());
                props::draw_neighbor_lamp(hub, foot + vec2(0.0, 2.0), t, 3)
            }
            Spot::Bloom => {
                for (k, dx) in [-5.0f32, 0.0, 5.0].into_iter().enumerate() {
                    wild::draw_sprout(foot + vec2(dx, -2.0 - (k % 2) as f32 * 2.0), 3, k, t);
                }
            }
            Spot::Chime => wild::draw_chime(foot + vec2(-3.0, 1.0), t),
            Spot::LostSeed => wild::draw_sprout(foot + vec2(0.0, -2.0), 1, 1, t),
            Spot::Survey => vines::draw_survey_note(foot),
            Spot::Fish => wild::draw_school_note(foot, t),
            Spot::Rings => canopy::draw_rings_note(foot),
            Spot::RopeSeeds => ridge::draw_seeds_note(foot, t),
            Spot::Rewalk => rewalk::draw_rewalk_note(foot),
            Spot::Packs => ridge::draw_packs_note(foot),
            _ => {}
        }
    }

    /// 도감 그림(대장): chief.png 물든 대장 줄의 `frame`칸을 `r`에 몸 자리 맞춤으로.
    pub fn draw_chief_icon(&self, ui: &Ui, r: Rect, frame: u32) {
        let Some(art) = self.art.as_ref() else {
            return;
        };
        let Some(c) = art.chief(frame, true, false) else {
            return;
        };
        draw_body_fit(ui, r, c.tex, c.src, c.size, c.body);
    }

    /// 컷씬 배우: 돌아온 보리.
    pub fn draw_bori_actor(&self, pos: Vec2, facing: Vec2, moving: bool) {
        if let Some(art) = &self.art {
            draw_bori_at(art, pos, facing.x < 0.0, moving, get_time() as f32);
        }
    }
}

/// 초상화(원본 88px, 대화창 칸 44 논리 px)를 화면에 찍을 크기(화면 px): 늘 칸에 꼭 맞게.
/// 배율이 짝수면 원본 1px = 화면 배율/2 px로 고르고, 홀수(3, 5…)면 2·3px(배율 5) 또는 1·2px(배율 3)이 번갈아 찍힌다.
/// 예전엔 홀수 배율에서 내림해 점을 고르게 두었는데(0015), 1920×1080 브라우저(배율 5)에서 칸의 80%만 차 둘레가 비어 보였다(사장, 0111).
/// 배율은 `present()`가 1 이상의 정수로 정한다(세로로 든 폰은 1: 원본 2점이 화면 1점).
fn portrait_px(scale: f32) -> f32 {
    art::PORTRAIT * 0.5 * scale.max(1.0).floor()
}

#[cfg(test)]
mod portrait_tests {
    use super::*;

    /// 눌린 그림자 타원(0150): 동서로 눕으면 가로로 길고, 남북으로 눕으면 폭이 줄지 않고 길이가 반이 된다.
    #[test]
    fn ground_shadow_keeps_width_north_south() {
        let (rx, ry, _) = ground_ellipse(vec2(1.0, 0.0), 8.0, 4.0);
        assert!((rx - 8.0).abs() < 1e-3 && (ry - 2.0).abs() < 1e-3);
        let (rx, ry, _) = ground_ellipse(vec2(0.0, 1.0), 8.0, 4.0);
        assert!(
            (rx - 4.0).abs() < 1e-3 && (ry - 4.0).abs() < 1e-3,
            "{rx} {ry}"
        );
    }

    #[test]
    fn portrait_fills_its_box() {
        for s in 1..=8 {
            let scale = s as f32;
            let px = portrait_px(scale);
            assert_eq!(px, 44.0 * scale, "배율 {s}: 칸을 꽉 채우지 않는다");
        }
        assert_eq!(portrait_px(1.0), 44.0);
        assert_eq!(portrait_px(4.0), 176.0);
    }
}

fn lerp(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    (a + (b - a) * t).round()
}

impl Renderer {
    /// 지대 이름 카드(0156): 새 지대로 내려오면 화면 위쪽 가운데에 이름과 깊이가 떴다가 사라진다.
    fn draw_biome_card(&self, ui: &Ui, w: &World) {
        let Some((biome, m, time)) = w.adv.biome_card else {
            return;
        };
        if w.adv.fade.is_some() {
            return;
        }
        let name = crate::i18n::tr(biome.name());
        let depth = crate::i18n::fill(crate::i18n::s().depth_m, &[&m]);
        self.draw_card(ui, name, &depth, t::BIOME_CARD_TIME - time, time, 48.0);
    }

    /// 보스 이름 카드(0159): 컷씬이 띄운다(모모의 '???'). HUD와 컷씬 그리기 둘 다 부른다.
    pub fn draw_boss_card(&self, ui: &Ui, w: &World) {
        let Some((name, sub, left)) = w.juice.boss_card else {
            return;
        };
        // 카메라가 보스를 가운데에 두니 더 위에(건너뛰기 안내 아래).
        self.draw_card(ui, name, crate::i18n::tr(sub), 3.0 - left, left, 30.0);
    }

    /// 화면 위쪽 가운데의 이름 카드: 이름 + 한 줄. `shown`초 동안 보였고 `time`초 남았다. `y`는 이름 줄.
    fn draw_card(&self, ui: &Ui, name: &str, depth: &str, shown: f32, time: f32, y: f32) {
        let a = (shown / 0.6).min(time / 0.8).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let out = ui.with_outline();
        let nw = ui.text_w(name, crate::ui::FONT_PX);
        let dw = ui.text_w(depth, crate::ui::FONT_PX);
        // 밝은 바닥에서도 읽히게 둥근 그늘(0152).
        let bw = nw.max(dw) + 16.0;
        self.draw_soft_shade(ui, Rect::new(160.0 - bw / 2.0, y - 2.0, bw, 28.0), 0.55 * a);
        // 이름 양옆의 가는 줄(흙 띠처럼), 나타날 때 바깥으로 뻗는다.
        let reach = 28.0 * (shown / 0.6).min(1.0);
        let lc = Color::new(0.90, 0.71, 0.47, 0.8 * a);
        let half = nw / 2.0 + 6.0;
        ui.rect(
            Rect::new((160.0 - half - reach).round(), y + 6.0, reach.round(), 1.0),
            lc,
        );
        ui.rect(
            Rect::new((160.0 + half).round(), y + 6.0, reach.round(), 1.0),
            lc,
        );
        out.text_center(
            name,
            160.0,
            y,
            crate::ui::FONT_PX,
            Color::new(1.0, 0.92, 0.72, a),
        );
        out.text_center(
            depth,
            160.0,
            y + 13.0,
            crate::ui::FONT_PX,
            Color::new(0.80, 0.74, 0.66, a),
        );
    }
}

// ---- 방 안의 "위"(0156): 땅속이라는 것이 방에서도 느껴지게 ---------------------

/// 도감 그림 한 칸: 칸(`size`) 안의 몸 자리 `body`가 논리 사각형 `r` 가운데에 오게, 화면 점 정수 배율로(게임 점의 2배까지).
/// 칸 전체로 맞추면 큰 칸(32·40)은 반 배율로 작아지고, 칸 아래쪽에 앉은 몸이 아래로 쏠렸다.
fn draw_body_fit(ui: &Ui, r: Rect, tex: &Texture2D, src: Rect, size: f32, body: Rect) {
    let fit = (r.w / body.w).min(r.h / body.h).min(2.0);
    let k = (fit * ui.scale).floor().max(1.0);
    let p = ui.px(vec2(r.x, r.y));
    let (cx, cy) = (p.x + r.w * ui.scale / 2.0, p.y + r.h * ui.scale / 2.0);
    let x = (cx - (body.x + body.w / 2.0) * k).round();
    let y = (cy - (body.y + body.h / 2.0) * k).round();
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            source: Some(src),
            dest_size: Some(vec2(size, size) * k),
            ..Default::default()
        },
    );
}

/// 개발 키 F5(0325): 비율마다의 시야와 작업 크기를 시야 가운데에 겹쳐 그린다 — 이 화면에서 어디까지 보이고, 다른 화면에서는 어디까지 보이는지.
fn draw_frames() {
    let (vw, vh) = (crate::view::w(), crate::view::h());
    for (i, (_, fw, fh)) in crate::view::FRAMES.iter().enumerate() {
        let x = ((vw - fw) / 2.0).floor();
        let y = ((vh - fh) / 2.0).floor();
        draw_rectangle_lines(x, y, *fw, *fh, 1.0, frame_color(i));
    }
}

fn frame_color(i: usize) -> Color {
    [
        Color::new(1.0, 1.0, 1.0, 0.9),
        Color::new(1.0, 0.85, 0.2, 0.9),
        Color::new(0.3, 0.9, 1.0, 0.9),
        Color::new(1.0, 0.4, 0.8, 0.9),
        Color::new(0.5, 1.0, 0.4, 0.9),
        Color::new(1.0, 0.3, 0.2, 0.9),
    ][i % 6]
}

/// 화면 위 가운데 알림(토스트)의 칸·줄·투명도. `ui`는 위 가운데에 붙인 것(`pin(0, -1)`). 말 걸기 말풍선이 이 칸을 피한다(0327).
pub fn toast_box(ui: &Ui, w: &World) -> Option<(Rect, Vec<String>, f32)> {
    let (text, time) = w.juice.toast?;
    let s = crate::i18n::tr(text);
    let a = (time / 0.4).min(1.0);
    // 긴 알림(물웅덩이 등)이 한 줄로 화면 폭을 넘어 오른쪽 위 HUD(게이지·마을 씨앗)와 겹쳤다(사장 피드백
    // 2026-10-26). 가운데 TOAST_W 안에서 줄을 바꾼다. 양옆 HUD 자리는 비운다.
    const TOAST_W: f32 = 196.0;
    let lines = crate::ui::wrap(ui, s, TOAST_W - 14.0, crate::ui::FONT_PX);
    let tw = lines
        .iter()
        .map(|l| ui.text_w(l, crate::ui::FONT_PX))
        .fold(0.0, f32::max)
        + 14.0;
    let line_h = crate::ui::FONT_PX + 2.0;
    // 마을은 오른쪽 위에 마을 씨앗·맡긴 반딧불 두 줄(y 14~39)이 있어 그 아래로.
    let top = if w.adv.place == crate::adventure::Place::Village {
        44.0
    } else {
        26.0
    };
    let r = Rect::new(
        (160.0 - tw / 2.0).round(),
        top,
        tw.round(),
        lines.len() as f32 * line_h + 4.0,
    );
    Some((r, lines, a))
}
