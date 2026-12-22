//! 스테이지 고리의 앱 쪽(docs/decisions/0030~0032): 모험이 알린 일(컷씬·길 지도), 쉼터에서 말 걸기,
//! 길 지도 화면, 포포의 가게 화면. 장면 상태는 app.rs의 `Scene::Route`·`Scene::Shop`.
//!
//! 둘 다 커서 없이 동작한다. 길 지도는 고를 수 있는 칸만 좌우(상하)로 돌고 확인으로 들어간다.
//! 가게는 위아래로 고르고 확인으로 산다. 탭/클릭은 보조.

use macroquad::prelude::*;

use super::{App, Hit, Say, Scene};
use crate::adventure::{AdvEvent, Interact};
use crate::cutscene::{self, Cutscene, Face, Speaker};
use crate::equipment::CHARMS;
use crate::i18n::{self, fill, tr, Tr};
use crate::input::{self, Act, Actions, Verb};
use crate::items::Consumable;
use crate::route::{NodeKind, Route};
use crate::tuning as t;
use crate::ui::{self, Ui, FONT_PX};
use crate::world::CampThing;
use crate::world::{Gift, Who};

/// 가게 물건.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ware {
    Berry,
    Worm,
    /// 뿌리 심장(최대 체력 +1). 쉼터마다 하나.
    Heart,
    /// 아직 없는 장신구 하나(equipment::CHARMS 번호).
    Charm(usize),
    /// 길에서 찾는 무기(0246, WEAPONS 번호): 이 캐릭터 것 중 아직 없는 것.
    Weapon(usize),
}

impl Ware {
    fn price(self) -> u32 {
        match self {
            Ware::Berry => t::PRICE_BERRY,
            Ware::Worm => t::PRICE_WORM,
            Ware::Heart => t::PRICE_HEART,
            Ware::Charm(_) => t::PRICE_CHARM,
            Ware::Weapon(_) => t::PRICE_WEAPON,
        }
    }

    fn name(self) -> Tr {
        match self {
            Ware::Berry => |s| s.it_berry,
            Ware::Worm => |s| s.it_worm,
            Ware::Heart => |s| s.shop_heart,
            Ware::Charm(c) => CHARMS[c].name,
            Ware::Weapon(w) => crate::equipment::WEAPONS[w].name,
        }
    }

    fn desc(self) -> Tr {
        match self {
            Ware::Berry => |s| s.it_berry_desc,
            Ware::Worm => |s| s.it_worm_desc,
            Ware::Heart => |s| s.shop_heart_desc,
            Ware::Charm(c) => CHARMS[c].desc,
            Ware::Weapon(w) => crate::equipment::WEAPONS[w].desc,
        }
    }
}

/// 길 칸 종류의 이름·설명(모르는 칸은 "?").
pub(super) fn node_text(kind: Option<NodeKind>, last: bool) -> (Tr, Tr) {
    match kind {
        Some(NodeKind::Boss) if last => (|s| s.node_deepest, |s| s.node_deepest_desc),
        Some(NodeKind::Burrow) => (|s| s.node_burrow, |s| s.node_burrow_desc),
        Some(NodeKind::Nest) => (|s| s.node_nest, |s| s.node_nest_desc),
        Some(NodeKind::Cache) => (|s| s.node_cache, |s| s.node_cache_desc),
        Some(NodeKind::Spring) => (|s| s.node_spring, |s| s.node_spring_desc),
        Some(NodeKind::Elite) => (|s| s.node_elite, |s| s.node_elite_desc),
        Some(NodeKind::Boss) => (|s| s.node_boss, |s| s.node_boss_desc),
        Some(NodeKind::Warren) => (|s| s.node_warren, |s| s.node_warren_desc),
        None => (|s| s.node_unknown, |s| s.node_unknown_desc),
    }
}

/// 길 지도 칸의 화면 위치(논리 px). 0열 = 쉼터, 1열부터 층.
/// 왼쪽 위(쉼터)에서 오른쪽 아래(보스)로 비스듬히 내려간다(0156): 층의 가운데 높이가 층마다 낮아지고,
/// 같은 층의 칸은 그 둘레에 위아래로 늘어선다.
fn node_pos(r: &Route, area: Rect, layer: usize, i: usize) -> Vec2 {
    let cols = r.layers.len() as f32;
    let f = (layer as f32 + 1.0) / cols;
    let x = area.x + 18.0 + f * (area.w - 36.0);
    let n = r.layers[layer].len() as f32;
    let node = &r.layers[layer][i];
    let mid = area.y + ROUTE_TOP + f * (area.h - ROUTE_TOP - ROUTE_BOTTOM);
    // 층 전체(맨 위 칸 ~ 맨 아래 칸 + 흔들림)가 위아래 여백 안에 들어오게 층의 가운데를 옮긴다.
    // 칸마다 따로 자르면 끝 칸이 가장자리에 붙거나 두 칸이 겹쳤다(사장 피드백 2026-10-27).
    let half = (n - 1.0) / 2.0 * ROUTE_GAP + 4.0;
    let (lo, hi) = (
        area.y + ROUTE_EDGE + half,
        area.bottom() - ROUTE_EDGE - half,
    );
    let mid = if lo <= hi {
        mid.clamp(lo, hi)
    } else {
        area.center().y
    };
    let y = mid + (i as f32 - (n - 1.0) / 2.0) * ROUTE_GAP + node.jy * 4.0;
    vec2((x + node.jx * 6.0).round(), y.round())
}

/// 비스듬한 길 지도: 쉼터 높이(위에서)·보스 높이(아래에서)·같은 층 칸 사이·칸 가운데와 위아래 끝 사이 최소 여백
/// (큰 칸 반지름 8 + 테두리·고른 표시 3).
const ROUTE_TOP: f32 = 14.0;
const ROUTE_BOTTOM: f32 = 16.0;
const ROUTE_GAP: f32 = 22.0;
const ROUTE_EDGE: f32 = 13.0;

fn camp_pos(area: Rect) -> Vec2 {
    vec2(area.x + 18.0, area.y + ROUTE_TOP)
}

/// 길 지도 바탕(0156): 아래로 갈수록 짙어지는 흙 띠와 물결치는 경계. 위가 쉼터, 아래가 다음 깊이.
fn draw_route_strata(ui: &Ui, area: Rect) {
    const BANDS: usize = 6;
    let bh = area.h / BANDS as f32;
    for b in 0..BANDS {
        let k = b as f32 / (BANDS - 1) as f32;
        let c = Color::new(0.30 - 0.19 * k, 0.21 - 0.13 * k, 0.15 - 0.03 * k, 0.55);
        let y0 = area.y + b as f32 * bh;
        ui.rect(Rect::new(area.x, y0.round(), area.w, bh.ceil() + 1.0), c);
        if b > 0 {
            // 경계: 4px마다 1px 위아래로 물결.
            let line = Color::new(0.08, 0.05, 0.06, 0.45);
            let mut x = area.x;
            while x < area.right() {
                let wob = ((x * 0.21 + b as f32 * 1.7).sin() * 1.5).round();
                ui.rect(Rect::new(x, (y0 + wob).round(), 4.0, 1.0), line);
                x += 4.0;
            }
        }
    }
}

/// 길 지도 그림의 읽기만 하는 부분(0316): 흙 띠·뿌리 길·쉼터·깊이 자·칸·지금 자리. 길 지도 창(`draw_route`)과
/// 일시정지 지도 탭의 "이번 길" 층이 같이 쓴다 — 고르는 표시(테·누르는 자리)는 창이 위에 얹는다.
pub(super) fn draw_route_chart(ui: &Ui, r: &Route, area: Rect) {
    let s = i18n::s();
    let root = Color::new(0.55, 0.40, 0.28, 0.55);
    let lit = Color::new(0.90, 0.71, 0.47, 1.0);
    let walked = |l: usize, i: usize| r.at.is_some_and(|(al, ai)| l < al || (l == al && i == ai));
    draw_route_strata(ui, area);
    // 길(뒤에서 앞으로): 쉼터 → 첫 층, 층 → 다음 층.
    for i in 0..r.layers[0].len() {
        let on = r.at.is_none() || walked(0, i);
        dotted(
            ui,
            camp_pos(area),
            node_pos(r, area, 0, i),
            if on { lit } else { root },
        );
    }
    for l in 0..r.layers.len() - 1 {
        for (i, node) in r.layers[l].iter().enumerate() {
            for &j in &node.next {
                let from_here = r.at == Some((l, i));
                let c = if from_here || (walked(l, i) && walked(l + 1, j)) {
                    lit
                } else {
                    root
                };
                dotted(ui, node_pos(r, area, l, i), node_pos(r, area, l + 1, j), c);
            }
        }
    }
    // 쉼터(모닥불)
    let cp = camp_pos(area);
    circle(ui, cp, 6.0, Color::new(0.17, 0.11, 0.16, 1.0));
    circle(ui, cp, 3.0, Color::new(1.0, 0.6, 0.25, 1.0));
    circle(
        ui,
        cp + vec2(0.0, -1.0),
        1.5,
        Color::new(1.0, 0.9, 0.5, 1.0),
    );
    // 깊이(0156): 오른쪽 위(비어 있는 쪽)에 지금 쉼터의 깊이, 보스 위에 길이 끝나는 깊이.
    let label = |m: u32| fill(s.depth_m, &[&m]);
    ui.text_right(
        &label(crate::depth::camp(r.stage)),
        area.right() - 2.0,
        area.y + 2.0,
        FONT_PX,
        ui::TEXT_DIM,
    );
    let last = r.layers.len() - 1;
    let bp = node_pos(r, area, last, 0);
    // 두 깊이 사이 오른쪽 끝에 점선 자(아래로 내려간다).
    let (y0, y1) = (area.y + 14.0, bp.y - 25.0);
    let mut y = y0;
    while y < y1 - 3.0 {
        ui.rect(Rect::new(area.right() - 6.0, y, 1.0, 2.0), ui::TEXT_DIM);
        y += 4.0;
    }
    ui.rect(
        Rect::new(area.right() - 8.0, y1 - 3.0, 5.0, 1.0),
        ui::TEXT_DIM,
    );
    ui.rect(
        Rect::new(area.right() - 7.0, y1 - 2.0, 3.0, 1.0),
        ui::TEXT_DIM,
    );
    ui.rect(
        Rect::new(area.right() - 6.0, y1 - 1.0, 1.0, 1.0),
        ui::TEXT_DIM,
    );
    // 아래쪽은 마지막 층 칸과 가까워 짧은 꼴("48m", 긴 언어에서 칸과 겹쳤다).
    ui.text_right(
        &fill(s.depth_short, &[&crate::depth::stage_end(r.stage)]),
        area.right() - 2.0,
        bp.y - 22.0,
        FONT_PX,
        ui::TEXT_DIM,
    );
    // 칸
    for l in 0..r.layers.len() {
        for (i, node) in r.layers[l].iter().enumerate() {
            let p = node_pos(r, area, l, i);
            let kind = r.revealed(l).then_some(node.kind);
            let passed = r.at.is_some_and(|(al, _)| l <= al) && !walked(l, i);
            draw_node_icon(ui, p, kind, passed);
        }
    }
    // 지금 자리: Naïl 머리(작은 흙빛 동그라미 + 분홍 코).
    let here = match r.at {
        Some((l, i)) => node_pos(r, area, l, i),
        None => cp,
    } + vec2(0.0, -11.0);
    circle(ui, here, 3.5, Color::new(0.17, 0.11, 0.16, 1.0));
    circle(ui, here, 2.5, crate::world::MOLE);
    ui.rect(
        Rect::new(here.x + 1.0, here.y, 1.0, 1.0),
        Color::new(0.94, 0.59, 0.64, 1.0),
    );
}

fn circle(ui: &Ui, p: Vec2, r: f32, c: Color) {
    let q = ui.px(p);
    draw_circle(q.x, q.y, r * ui.scale, c);
}

fn circle_lines(ui: &Ui, p: Vec2, r: f32, c: Color) {
    let q = ui.px(p);
    draw_circle_lines(q.x, q.y, r * ui.scale, ui.scale, c);
}

/// 뿌리처럼 점점이 이은 길.
fn dotted(ui: &Ui, a: Vec2, b: Vec2, c: Color) {
    let len = (b - a).length();
    let dir = (b - a).normalize_or_zero();
    let side = vec2(-dir.y, dir.x);
    let mut d = 7.0;
    while d < len - 7.0 {
        // 살짝 구불구불(뿌리).
        let wob = (d * 0.25 + a.x * 0.1).sin() * 1.2;
        let p = (a + dir * d + side * wob).round();
        ui.rect(Rect::new(p.x, p.y, 2.0, 1.0), c);
        d += 3.5;
    }
}

/// 칸 그림(길 지도): 그림은 `render::node_icon`, 모르는 칸은 "?".
pub(super) fn draw_node_icon(ui: &Ui, p: Vec2, kind: Option<NodeKind>, dim: bool) {
    crate::render::node_icon::draw(
        &crate::render::node_icon::Pen {
            rect: &|r, c| ui.rect(r, c),
            disc: &|q, r, c| circle(ui, q, r, c),
            ring: &|q, r, c| circle_lines(ui, q, r, c),
        },
        p,
        kind,
        dim,
    );
    if kind.is_none() {
        let a = if dim { 0.45 } else { 1.0 };
        ui.text_center(
            "?",
            p.x,
            p.y - 6.0,
            FONT_PX,
            Color::new(0.75, 0.70, 0.66, a),
        );
    }
}

impl App {
    /// 모험이 알린 일(게임 갱신 뒤): 보스·쉼터 컷씬, 길 지도.
    pub(super) fn take_adventure_events(&mut self) {
        let events = std::mem::take(&mut self.world.adv.events);
        // 실의 꿈(0478): 싸움의 장면·기록은 없다 — 이긴 것은 `World::dream_won`이 안다.
        if self.world.dream {
            return;
        }
        for e in events {
            match e {
                AdvEvent::BossIntro => self.play(cutscene::boss_intro(&self.world)),
                AdvEvent::BossBeaten => {
                    if self.recording() {
                        self.profile.set(crate::profile::key::BORI_BACK);
                        self.save_profile();
                    }
                    let (at, ent) = (self.world.adv.boss_last, self.world.adv.entrance_pos);
                    self.play(cutscene::boss_beaten(&self.world, at, ent));
                }
                AdvEvent::CampArrive(n) => {
                    if self.recording() {
                        self.profile.raise(crate::profile::key::DEEPEST, n);
                        self.save_profile();
                    }
                    // 쉼터에 닿으면 들고 온 반딧불은 마을로 간다(쓰러져 잃는 건 그 뒤에 주운 것만, 0047).
                    if self.bank_glowbugs() > 0 {
                        self.world.juice.toast = Some((|s| s.toast_camp_bank, 3.0));
                    }
                    self.checkpoint_run();
                    // 도착 한마디는 내려가는 단면이 다 흐른 뒤에(0225): 가운데서 대화가 뜨면 월드가 멈춰 단면이 중간 깊이에 섰다.
                    self.after.camp(n);
                }
                AdvEvent::RouteOpen => {
                    // 굴 하나를 끝냈다(0259): 반딧불은 마을로, 이어하기는 이 칸까지. 전에는 쉼터에서만 적어 굴 몇 개를 잃었다.
                    if self.bank_glowbugs() > 0 {
                        self.world.juice.toast = Some((|s| s.toast_node_bank, 3.0));
                    }
                    self.save_profile();
                    self.checkpoint_run();
                    // 길 지도에서 고른다(0323, 사장 "갈림길은 기존의 지도에서 선택하는게 더 직관적이야") — 다음 칸이 하나뿐이어도
                    // 연다(0324, "길이 하나여도 지도를 보여줘야 앞으로를 계획하지 않겠어?").
                    self.open_route();
                }
                // 굴의 방 경계(0265): 방을 비웠을 때·문이 열린 채 다음 방으로 넘어설 때. 바뀐 것이 없으면 쓰지 않는다.
                AdvEvent::RoomEntered | AdvEvent::RoomCleared => self.save_progress(true),
                // 2장(0332): 지역의 나가는 길 → 걷는 지도, 전망 자리 → 지도에 흐린 윤곽.
                AdvEvent::AtlasOpen(site) => self.open_atlas(site),
                AdvEvent::OutingBegins => self.outing_begins(),
                AdvEvent::OutingHome => self.outing_home(),
                AdvEvent::Venture(f) => self.venture_fact(f),
                AdvEvent::Read(i) => self.read_done(i),
                AdvEvent::CampReached(i) => self.camp_reached(i),
                AdvEvent::Vantage(site) => self.atlas_vantage(site),
                AdvEvent::GuardBeat(b) => self.guard_beat(b),
                AdvEvent::WardenBeat(b) => self.warden_beat(b),
                AdvEvent::KeeperNear => self.keeper_near(),
                // 고르는 일(0354).
                AdvEvent::PathSeen(i) => self.path_seen(i),
                AdvEvent::BeeDown => {
                    self.errand_found(crate::errands::BEE_KEY, cutscene::hill_bee_down)
                }
                AdvEvent::MantisDown => {
                    self.errand_found(crate::errands::MANTIS_KEY, cutscene::garden_mantis_down)
                }
                AdvEvent::CharmFound => {
                    self.errand_found(crate::errands::CHARM_KEY, cutscene::hill_charm_found)
                }
                AdvEvent::LostSeed => {
                    self.errand_found(crate::errands::LOST_FOUND, cutscene::garden_seed_found)
                }
                AdvEvent::ShellFound => {
                    self.errand_found(crate::errands::SHELL_FOUND, cutscene::water_shell_found)
                }
                AdvEvent::FishSeen => {
                    self.errand_found(crate::errands::FISH_SEEN, cutscene::water_fish_seen)
                }
                AdvEvent::FishFound => {
                    self.errand_found(crate::errands::FISH_FOUND, cutscene::water_fish_found)
                }
                AdvEvent::SurveyOpen => {
                    self.errand_found(crate::errands::SURVEY_ASK, cutscene::garden_survey_open)
                }
                AdvEvent::RingsOpen => {
                    self.errand_found(crate::errands::RINGS_ASK, cutscene::canopy_rings_open)
                }
                AdvEvent::PackTaken => {
                    let c = cutscene::beyond_pack_taken(&self.world);
                    self.play(c);
                }
                AdvEvent::NewPath(i) => self.new_path_walked(i as usize),
                AdvEvent::SeedsOpen => {
                    self.errand_found(crate::errands::SEEDS_ASK, cutscene::beyond_seeds_open)
                }
                AdvEvent::DrainFound => self.errand_found(
                    &crate::atlas::path_key(crate::errands::DRAIN_PATH),
                    cutscene::garden_drain_found,
                ),
                AdvEvent::BurrowFound => self.errand_found(
                    &crate::atlas::path_key(crate::errands::BURROW_PATH),
                    cutscene::water_burrow_found,
                ),
                AdvEvent::BranchFound => self.errand_found(
                    &crate::atlas::path_key(crate::errands::BRANCH_PATH),
                    cutscene::canopy_branch_found,
                ),
                AdvEvent::CaveCleared(region) => self.cave_cleared(region),
                // 동행 수다 한 마당을 다 했다(0357): 기록에 남겨 다시 하지 않는다.
                AdvEvent::Banter(id) => self.banter_said(id),
                AdvEvent::SeepOpen => self.seep_open(),
                AdvEvent::CanopyArrive => self.canopy_arrive(),
                AdvEvent::GardenArrive => self.garden_arrive(),
                AdvEvent::BeyondArrive => self.beyond_arrive(),
                AdvEvent::BeyondCaught => self.beyond_caught(),
                AdvEvent::BridgeHead => self.bridge_head(),
                AdvEvent::BridgeEnd => self.bridge_end(),
                AdvEvent::GardenYard(bit) => self.garden_yard(bit),
                AdvEvent::CanopyPlaza => self.canopy_plaza(),
                // 나룻배로 댈 곳에 내렸다(0369): 발자국 "다섯 말뚝"의 기록.
                AdvEvent::Docked(i) => self.docked(i),
                // 쓰러져 다시 섰다(0259): 감긴 실뿌리까지 이어하기에. 전에는 다음 쉼터까지 옛 글이 남아, 끄고 이으면 실뿌리가 풀렸다.
                AdvEvent::Woke => self.checkpoint_run(),
                // 셋째 길 끝 출구, 물길 굴이 열린 기록(0275): 어디로 갈지 묻는다(커서는 가장 깊은 곳에서).
                AdvEvent::AskSide => self.scene = Scene::SideAsk { deep: true },
                // 가장 깊은 곳의 실매듭 끊기로(0162).
                AdvEvent::Deepest => {
                    self.world
                        .start_fade(crate::adventure::Transition::EnterDeep);
                }
                AdvEvent::DeepIntro => {
                    use crate::profile::key;
                    let released =
                        self.profile.flag(key::HALF_ENDING) || self.profile.flag(key::TRUE_ENDING);
                    self.play(cutscene::halmae_meet(&self.world, released));
                }
                AdvEvent::DeepDone => self.reach_deepest(),
                AdvEvent::PetalFound => {
                    if self.recording() {
                        self.profile.set(crate::profile::key::PETAL);
                        self.save_profile();
                    }
                }
                // 실의 기억(0273 A): 기록에 남기고 그 조각의 장면(그림 + 내레이션). 다시 보기는 앨범.
                AdvEvent::MemoryFound(n) => {
                    if self.recording() {
                        self.profile.set(&crate::profile::key::memory(n));
                        self.save_profile();
                    }
                    self.play(cutscene::memory(&self.world, n));
                }
                // 이웃의 부탁 물건(0273 B): 기록에 "찾음". 누구에게 가져갈지는 획득 창이(`Found::Quest`, take_gifts).
                // 돌려주기는 마을에서 말 걸기로.
                AdvEvent::QuestFound(i) => {
                    if self.recording() {
                        self.profile
                            .set(&crate::quests::key_of(i as usize, crate::quests::FOUND));
                        self.save_profile();
                    }
                }
                AdvEvent::DeepSleep => {
                    // 잠드는 장면(0163) 뒤 맡겨 둔 쉼터로.
                    self.after_cutscene = super::AfterCut::Respawn;
                    self.play(cutscene::deep_sleep(&self.world));
                }
                AdvEvent::KeeperIntro(k) => self.play(cutscene::keeper_meet(k, &self.world)),
                AdvEvent::KeeperBeaten(k) => self.keeper_beaten(k),
            }
        }
    }

    /// 길의 주인을 이겼다(bosses.rs): 이번 런의 이야기에 적고(`Story::beat`), 첫 시작이면 기록에 남기고, 장면을 튼다
    /// (모모는 세 번째에야 돌아오고 그 전엔 달아난다, 0046; 도토는 기억해 내고 0052, 콩이는 문을 열고 바위 발톱을 주고 0054,
    /// 토끼풀은 가족과 돌아온다 0165). 개발 시나리오는 기록 없이 장면만.
    fn keeper_beaten(&mut self, kind: crate::enemy::Kind) {
        let r = self.world.story.beat(kind);
        if self.recording() {
            if let Some(b) = crate::bosses::of(kind) {
                b.record(&mut self.profile, r);
            }
            self.save_profile();
        }
        self.play(cutscene::keeper_beaten(kind, &self.world, r));
    }

    /// 가장 깊은 곳(0042): 클리어를 남기고 엔딩을 튼다. 끝나면 타이틀로(런이 끝났다).
    pub(super) fn reach_deepest(&mut self) {
        use crate::profile::key;
        self.bank_glowbugs();
        // 런이 끝났다: 쉼터 이어하기를 지운다(0080).
        self.clear_run();
        let ch = self.world.character;
        let momo = ch == crate::equipment::Character::Momo;
        let true_end = self.profile.flag(key::MOMO_BACK) && self.profile.flag(key::DOTO_MEMORY);
        // 이번 끝을 적기 전에 이미 본 엔딩(반쪽, 참) — 되풀이면 짧게(0270).
        let seen = (
            self.profile.flag(key::HALF_ENDING),
            self.profile.flag(key::TRUE_ENDING),
        );
        if self.recording() {
            self.profile.add(&key::clears(ch), 1);
            // 실뜨기: 열린 가장 높은 단계로 닿았으면 다음 단계를 연다(첫 클리어가 1단계를 연다, 0043).
            // 캐릭터마다 따로 연다(0056).
            let open_key = key::knots_open(ch);
            let open = self.profile.count(&open_key);
            let level = self.world.knots.level as u32;
            if level >= open && open < crate::knots::MAX_LEVEL as u32 {
                self.profile.add(&open_key, 1);
                self.profile.set(key::KNOT_NEW);
                self.profile
                    .add(crate::village::KEY_SEEDS, t::VILLAGE_SEEDS_KNOT);
            }
            // 남은 씨앗 + 보너스가 마을 씨앗이 된다(0045).
            self.profile.add(
                crate::village::KEY_SEEDS,
                self.world.inv.seeds + t::VILLAGE_SEEDS_CLEAR,
            );
            // 모모·도토의 끝은 Naïl의 이야기 엔딩을 대신하지 않는다(0056).
            // Naïl의 참 엔딩은 반쪽 엔딩을 품는다(0269 B1): 첫 끝이 곧바로 참 엔딩이어도 할매가 마을에 온 뒤의
            // 한마디·저널("가장 깊은 곳")은 반쪽 엔딩 깃발을 본다.
            if let Some(f) = ch.def().deep_flag {
                self.profile.set(f);
            } else {
                self.profile.set(key::HALF_ENDING);
                if true_end {
                    self.profile.set(key::TRUE_ENDING);
                }
            }
            self.save_profile();
        }
        // 이미 본 엔딩은 짧게, 이뤄진 약속은 다른 끝줄로(0270). 깃발은 이번 끝을 적기 전(`seen`)·적은 뒤를 같이 본다.
        let c = if momo {
            cutscene::ending_momo(&self.world, self.profile.flag(key::CLOVER_BACK))
        } else if ch == crate::equipment::Character::Doto {
            // 도토의 끝(0201): 씨앗 자리를 찾지만 실이 안고 있다 — 묻는 것은 나일의 참 엔딩에 남긴다.
            cutscene::ending_doto(&self.world, self.profile.flag(key::TRUE_ENDING))
        } else if ch == crate::equipment::Character::Kongi {
            // 콩이의 끝(0372): 문 너머가 가장 깊은 곳이었다 — 문을 열어 둔 채 올라간다.
            cutscene::ending_kongi(&self.world, self.profile.flag(key::TRUE_ENDING))
        } else if true_end && seen.1 {
            cutscene::ending_true_again(&self.world)
        } else if true_end {
            cutscene::ending_true(&self.world)
        } else if seen.0 {
            cutscene::ending_half_again(&self.world)
        } else {
            cutscene::ending_half(&self.world)
        };
        self.cutscene = Some(c);
        self.scene = Scene::Cutscene;
        // 런이 끝났다: 기록하는 런이면 마을로, 아니면(개발) 타이틀로.
        self.after_cutscene = if self.recording() {
            super::AfterCut::Village
        } else {
            super::AfterCut::Title
        };
    }

    /// 실뜨기 고르기 창(누룩 할매, 0043).
    pub(super) fn open_knot_pick(&mut self) {
        let open = self.knots_open();
        self.knot_level = self.knot_level.min(open);
        self.world.freeze();
        self.scene = Scene::KnotPick;
    }

    pub(super) fn play(&mut self, c: Cutscene) {
        if self.cutscene.is_none() {
            // 달려온 이웃(배운 손, 0471)은 장면에 끼지 않는다 — 같은 이웃이 배우로 설 수 있다.
            self.world.helper = None;
            self.cutscene = Some(c);
            self.scene = Scene::Cutscene;
        }
    }

    /// 쉼터에서 확인 버튼: 이웃에게 말 걸기·가게·빈 자리·뿌리 길.
    pub(super) fn interact(&mut self, i: Interact) {
        let village = self.world.adv.place == crate::adventure::Place::Village;
        match i {
            Interact::Chest(n) => {
                self.world.open_chest(n);
                self.save_progress(true);
            }
            Interact::Exit => self.world.use_exit(),
            // 새 승강대(0411): 가지 층 ↔ 꼭대기.
            Interact::Lift => self.world.use_lift(),
            // 잊힌 정원(0417): 들고 있는 맞는 씨앗을 꼬리표 자리에.
            Interact::Plant(i) => self.world.plant(i),
            Interact::Graft(i) => self.graft(i),
            Interact::Pluck(i) => self.world.pluck(i),
            Interact::Rub(i) => self.rub_ring(i),
            Interact::Pack(i) => self.give_pack(i),
            Interact::Lamp(i) => self.ask_road_lamp(i),
            Interact::BoatCall(i) => self.world.call_boat(i),
            Interact::Seed(i) => {
                let c = cutscene::beyond_rope_seed(&self.world, i);
                self.play(c);
            }
            // 2장 들판(0342): 사람에게 말 걸기 · 포포가 읽을 것을 읽는다(다 만지면 `AdvEvent::Read`).
            Interact::Meet(who) => self.meet_folk(who),
            Interact::Read(i) => self.world.begin_read(i),
            // 빈 자리: 모모를 이긴 만큼 꽃잎이 물들어 있다(0046). 줄은 `story::seat_line`(0269 R34).
            Interact::Seat => {
                let (line, face) = crate::story::seat_line(
                    self.world.character,
                    self.world.story.momo_wins() as u32,
                );
                // Speaker::Nail = 이번 런의 플레이어 배우(모모 런이면 모모).
                self.play(cutscene::talk(&self.world, &[(Speaker::Nail, line, face)]));
            }
            // 이웃에게 말 걸기(0269 R34): 무엇이 일어날지는 `story::talk_route` 한 곳 — 앱은 결과를 실행만 한다.
            Interact::Talk(who) => {
                use crate::story::Talk;
                let n = crate::story::who_index(who);
                let owns = |w: usize| self.owns_weapon(w);
                let route = crate::story::talk_route(
                    who,
                    &crate::story::TalkCtx {
                        profile: &self.profile,
                        ch: self.world.character,
                        village,
                        owns: &owns,
                        turn: self.talk_n[n],
                    },
                );
                match route {
                    // 마을 창(꾸미기·짐, 0269 R35 — app/village_menu.rs).
                    Talk::Decor => self.open_village_menu(),
                    Talk::Shop => {
                        self.shop_cursor = 0;
                        self.shop_ask = None;
                        self.shop_msg = None;
                        self.world.freeze();
                        self.scene = Scene::Shop;
                    }
                    Talk::Story(when) => {
                        self.say_story(when);
                    }
                    // 수수: 처음엔 새싹 발톱을 만들어 준다(0053). 개발 시나리오는 기록 없이 이번 런에만.
                    Talk::SusuMeet => {
                        if self.recording() {
                            self.profile.set(crate::profile::key::SPROUT);
                            self.save_profile();
                        }
                        self.play(cutscene::susu_meet(&self.world));
                    }
                    // 이웃이 지금 걷는 캐릭터 본인에게 주는 무기(표 `story::GIFTS`, 0265). 받은 건 기록에 남는다(`take_gifts`).
                    Talk::Gift(g) => self.play(cutscene::talk_give(
                        &self.world,
                        &[(crate::story::speaker(who), g.line, Face::Happy)],
                        g.weapon,
                    )),
                    // 늘 하는 말(표 `story::CHATTER`, 0265): 이웃마다 차례로 셋.
                    Talk::Chatter(text, face) => {
                        self.talk_n[n] += 1;
                        self.play(cutscene::talk(
                            &self.world,
                            &[(crate::story::speaker(who), text, face)],
                        ));
                    }
                    // 누룩 할매(0270): 한마디 뒤 실뜨기 고르기(컷씬이 끝나면 `AfterCut::KnotPick`).
                    Talk::ChatterKnots(text, face) => {
                        self.talk_n[n] += 1;
                        self.play(cutscene::talk(
                            &self.world,
                            &[(crate::story::speaker(who), text, face)],
                        ));
                        self.after_cutscene = super::AfterCut::KnotPick;
                    }
                    // 누룩 할매: 실뜨기 고르기(마을, 0043·0045).
                    Talk::KnotPick => self.open_knot_pick(),
                    // 이웃의 부탁(0273 B): 부탁 한마디 / 찾아 온 것을 돌려받는 한마디 + 마을의 흔적.
                    Talk::Quest(q, step) => {
                        use crate::quests::{Step, ALL};
                        // 개발 시나리오도 기록 사본에는 적는다(슬롯에는 쓰지 않는다 — sandbox, 0269 B3).
                        crate::quests::advance(&mut self.profile, q, step);
                        if self.recording() {
                            self.save_profile();
                        }
                        let (line, face) = match step {
                            Step::Ask => (ALL[q].ask, Face::Normal),
                            Step::Thanks => (ALL[q].thanks, Face::Happy),
                        };
                        if step == Step::Thanks {
                            self.sync_village();
                            self.journal_ready = crate::journal::ready_count(&self.profile);
                        }
                        self.play(cutscene::talk(
                            &self.world,
                            &[(crate::story::speaker(who), line, face)],
                        ));
                    }
                    // 표에 줄이 없는 이웃: 아무 일도 없다. 시험이 이웃마다 줄이 있는지 본다.
                    Talk::Nothing => {}
                }
            }
            // 실 고리: 실의 꿈 고르기(0055). 물웅덩이(털빛 비춰 보기)는 0272에서 뺐다 — 풍경으로만 남는다.
            Interact::Dream => self.open_dream(),
            // 텃밭(0304 G1): 마을 창의 텃밭 탭.
            Interact::Garden(i) => self.open_garden(i),
            // 야영 자리의 물건(0356).
            Interact::Camp(i, th) => self.use_camp(i, th),
            // 들판의 굴 어귀(0355).
            Interact::Cave => self.world.enter_cave(),
            Interact::Burrow => self.world.use_burrow(),
            // 뿌리 문(0475): 고를 이가 둘 이상이거나 지금 걷는 이가 아직 들판에 나설 수 없으면 누구로 나설지 고른다.
            Interact::RootDoor => {
                let lore = crate::lore::Lore::of(&self.profile);
                let who = crate::walkers::choices(crate::atlas::HEAD, &lore);
                if who.len() > 1 || !who.contains(&self.world.character) {
                    self.open_pick(super::pick::Pick::Door);
                } else {
                    self.world.use_root_door();
                }
            }
            // 나룻배(0365).
            Interact::Boat => self.world.use_boat(),
            // 큰 나무: 반딧불로 재주를 깨운다(0047).
            Interact::Tree => {
                self.tree_cursor = (0, 0);
                self.tree_open = None;
                self.tree_char = self.world.character;
                self.shop_msg = None;
                self.world.freeze();
                self.scene = Scene::Tree;
            }
            // 마을의 뿌리 길: 내려가면 런이 시작된다.
            // 고를 수 있는 캐릭터가 둘 이상이면 누구와 내려갈지 고른다(0056·0195).
            Interact::Gate
                if village && crate::characters::available(&self.profile).count() > 1 =>
            {
                self.open_pick(super::pick::Pick::Run);
            }
            Interact::Gate if village => self.village_route(),
            Interact::Gate => self.open_route(),
        }
    }

    /// 마을 뿌리 길(0259): 첫 길 지도를 마을 위에 연다. 칸을 고르면 새 런이 그 굴로 곧장 내려가고, 닫으면 마을에 그대로.
    pub(super) fn village_route(&mut self) {
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
        let warren = self.profile.flag(crate::profile::key::MOMO_BACK);
        self.world.preview_first_route(seed, warren);
        self.village_pick = Some(seed);
        self.open_route();
    }

    /// 길 지도를 연다: 쉼터·마을의 뿌리 길, 그리고 굴의 끝(0323·0324). 늘 뒤로 닫을 수 있다 —
    /// 굴 끝에서 닫으면 구멍 곁에 그대로 서 있고, 다시 누르면 다시 열린다.
    pub(super) fn open_route(&mut self) {
        if self.world.adv.route.is_none() {
            return;
        }
        self.route_cursor = 0;
        self.world.freeze();
        self.scene = Scene::Route;
    }

    pub(super) fn update_route(&mut self, a: &Actions, tap_hit: Option<Hit>) {
        let choices = self
            .world
            .adv
            .route
            .as_ref()
            .map(|r| r.choices())
            .unwrap_or_default();
        if choices.is_empty() {
            self.scene = Scene::Game;
            return;
        }
        let n = choices.len();
        if a.up || a.left {
            self.route_cursor = (self.route_cursor + n - 1) % n;
        }
        if a.down || a.right {
            self.route_cursor = (self.route_cursor + 1) % n;
        }
        self.route_cursor = self.route_cursor.min(n - 1);
        let mut go = a.confirm;
        if let Some(Hit::RouteNode(i)) = tap_hit {
            go = self.route_cursor == i;
            self.route_cursor = i;
        }
        if go {
            if let Some(seed) = self.village_pick.take() {
                // 마을에서(0259): 고른 칸을 들고 새 런을 시작한다 — 첫 장면이 그 굴로 내려간다.
                self.village_go = Some((seed, choices[self.route_cursor]));
                self.sfx.play(crate::sfx::Id::Burrow);
                self.start(crate::scenario::Scenario::Normal);
                return;
            }
        }
        if go && self.world.choose_node(choices[self.route_cursor]) {
            self.sfx.play(crate::sfx::Id::Burrow);
            self.scene = Scene::Game;
        } else if a.cancel || a.menu || tap_hit == Some(Hit::Close) {
            if self.village_pick.take().is_some() {
                self.world.adv.route = None;
            }
            self.scene = Scene::Game;
        }
    }

    pub(super) fn draw_route(&mut self, ui: &Ui) {
        let Some(r) = self.world.adv.route.as_ref() else {
            return;
        };
        let s = i18n::s();
        let panel = Rect::new(8.0, 4.0, 304.0, 160.0);
        ui.panel(panel, Some(&fill(s.route_title, &[&r.stage])));
        let area = Rect::new(panel.x + 6.0, panel.y + 22.0, panel.w - 12.0, 88.0);
        let choices = r.choices();
        let sel = choices.get(self.route_cursor.min(choices.len().saturating_sub(1)));
        draw_route_chart(ui, r, area);
        // 고를 수 있는 칸: 테와 누르는 자리.
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 5.0).sin();
        for (k, &(l, i)) in choices.iter().enumerate() {
            let p = node_pos(r, area, l, i);
            let rr = if matches!(r.node((l, i)).kind, NodeKind::Boss | NodeKind::Warren) {
                10.0
            } else {
                8.0
            };
            let hit = Rect::new(p.x - rr, p.y - rr, rr * 2.0, rr * 2.0);
            self.hits.push((hit, Hit::RouteNode(k)));
            if sel == Some(&(l, i)) {
                circle_lines(ui, p, rr + 1.0 + pulse, Color::new(1.0, 0.85, 0.5, 1.0));
            } else {
                circle_lines(ui, p, rr, Color::new(0.90, 0.71, 0.47, 0.6));
            }
        }
        // 고른 칸 설명
        let info = Rect::new(panel.x + 6.0, area.bottom() + 4.0, panel.w - 12.0, 40.0);
        ui.rect(info, ui::PANEL_LIGHT);
        ui.rect_lines(info, ui::BORDER);
        if let Some(&at) = sel {
            let (name, desc) = node_text(Some(r.node(at).kind), r.is_final());
            ui.text(tr(name), info.x + 6.0, info.y + 3.0, FONT_PX, ui::ACCENT);
            for (k, l) in ui::wrap_n(ui, tr(desc), info.w - 12.0, FONT_PX, 2)
                .iter()
                .enumerate()
            {
                ui.text(
                    l,
                    info.x + 6.0,
                    info.y + 15.0 + k as f32 * 11.0,
                    FONT_PX,
                    ui::TEXT,
                );
            }
        }
        self.close_button(ui, panel);
        let hint = super::device_hint(
            s.route_hint_back,
            s.route_hint_back_touch,
            &[Verb::Confirm, Verb::Pick, Verb::Back],
        );
        let hint = ui.fit(&hint, panel.w - 8.0, FONT_PX);
        ui.text_right(
            &hint,
            panel.right() - 2.0,
            panel.bottom() + 1.0,
            FONT_PX,
            ui::TEXT_DIM,
        );
    }

    /// 가게 물건(지금 살 수 있는 것만).
    pub(super) fn wares(&self) -> Vec<Ware> {
        let w = &self.world;
        let mut v = vec![Ware::Berry, Ware::Worm];
        if !w.adv.heart_sold && w.inv.root_hearts + w.inv.kept_hearts < t::ROOT_HEART_MAX {
            v.push(Ware::Heart);
        }
        // 장신구는 이 런의 풀에서(캐릭터 전용 `Charm::only`를 거른 것, 상자·실타래와 같다). 전에는 CHARMS 전체라
        // 도토 런에서 모모 장신구를 팔았다(사장 피드백 2026-10-28).
        let missing: Vec<usize> = w
            .inv
            .charm_pool
            .iter()
            .copied()
            .filter(|c| !w.inv.charms_found.contains(c))
            .collect();
        if !missing.is_empty() {
            v.push(Ware::Charm(missing[w.adv.stage as usize % missing.len()]));
        }
        if let Some(&wp) = w.inv.road_weapons.first() {
            v.push(Ware::Weapon(wp));
        }
        v
    }

    pub(super) fn update_shop(&mut self, a: &Actions, tap_hit: Option<Hit>, dt: f32) {
        if let Some(m) = self.shop_msg.as_mut() {
            m.secs -= dt;
            if m.secs <= 0.0 {
                self.shop_msg = None;
            }
        }
        if self.shop_ask.is_some() {
            self.update_shop_ask(a, tap_hit);
            return;
        }
        if a.cancel || a.menu || tap_hit == Some(Hit::Close) {
            self.scene = Scene::Game;
            // 산 것까지 쉼터 이어하기에 남긴다(0080).
            self.checkpoint_run();
            return;
        }
        let wares = self.wares();
        let n = wares.len();
        if a.up {
            self.shop_cursor = (self.shop_cursor + n - 1) % n;
        }
        if a.down {
            self.shop_cursor = (self.shop_cursor + 1) % n;
        }
        self.shop_cursor = self.shop_cursor.min(n - 1);
        let mut pick = a.confirm;
        if let Some(Hit::ShopItem(i)) = tap_hit {
            pick = true;
            self.shop_cursor = i;
        }
        if pick {
            let ware = wares[self.shop_cursor];
            match self.cant_buy(ware) {
                // 살 수 없으면 묻지 않고 바로 포포가 말한다.
                Some(why) => self.shop_msg = Some(Say::plain(why, 2.0)),
                None => self.shop_ask = Some((self.shop_cursor, true)),
            }
        }
    }

    /// 사기 전에 묻는 창: 좌우로 사기/그만두기, 확인으로 고른다. 뒤로·바깥 탭 = 그만두기(가게는 그대로).
    fn update_shop_ask(&mut self, a: &Actions, tap_hit: Option<Hit>) {
        let Some((i, yes)) = self.shop_ask else {
            return;
        };
        let (yes, choice) = super::ask_choice(a, tap_hit, yes);
        self.shop_ask = Some((i, yes));
        if let Some(buy) = choice {
            self.shop_ask = None;
            if buy {
                if let Some(&ware) = self.wares().get(i) {
                    self.buy(ware);
                }
            }
        }
    }

    /// 물건 값: 실뜨기 배율 × 큰 나무 "흥정"(0246).
    fn ware_cost(&self, ware: Ware) -> u32 {
        let p = self.world.knots.price(ware.price());
        ((p as f32 * self.world.player.stats.bargain).round() as u32).max(1)
    }

    /// 지금 이 물건을 살 수 없는 이유(포포의 말). 살 수 있으면 None.
    fn cant_buy(&self, ware: Ware) -> Option<Tr> {
        let w = &self.world;
        if w.inv.seeds < self.ware_cost(ware) {
            return Some(|s| s.shop_poor);
        }
        let full = match ware {
            Ware::Berry => !w.inv.bag.has_room(Consumable::Berry),
            Ware::Worm => !w.inv.bag.has_room(Consumable::Worm),
            Ware::Heart | Ware::Charm(_) | Ware::Weapon(_) => false,
        };
        full.then_some(|s| s.shop_full)
    }

    fn buy(&mut self, ware: Ware) {
        let price = self.ware_cost(ware);
        let w = &mut self.world;
        let msg = if w.inv.seeds < price {
            self.sfx.play(crate::sfx::Id::Deny);
            Say::plain(|s| s.shop_poor, 2.0)
        } else {
            let ok = match ware {
                Ware::Berry => {
                    w.inv.bag.has_room(Consumable::Berry) && {
                        w.inv.bag.add(Consumable::Berry);
                        true
                    }
                }
                Ware::Worm => {
                    w.inv.bag.has_room(Consumable::Worm) && {
                        w.inv.bag.add(Consumable::Worm);
                        true
                    }
                }
                Ware::Heart => {
                    w.inv.root_hearts += 1;
                    w.refresh_stats();
                    w.player.heal(w.player.stats.max_hp);
                    w.adv.heart_sold = true;
                    true
                }
                Ware::Charm(c) => {
                    w.inv.charms_found.push(c);
                    w.inv.gifts.push(Gift::Charm(c));
                    true
                }
                Ware::Weapon(wp) => {
                    w.inv.road_weapons.retain(|&x| x != wp);
                    w.inv.gifts.push(Gift::Weapon(wp));
                    true
                }
            };
            if ok {
                w.inv.seeds -= price;
                self.sfx.play(crate::sfx::Id::Buy);
                Say::thanks(|s| s.shop_thanks, 2.0)
            } else {
                self.sfx.play(crate::sfx::Id::Deny);
                Say::plain(|s| s.shop_full, 2.0)
            }
        };
        self.shop_msg = Some(msg);
    }

    pub(super) fn draw_shop(&mut self, ui: &Ui) {
        let s = i18n::s();
        // 물건 넷 + 설명 두 줄이 창 아래로 넘쳐 HUD와 겹쳤다: 창을 위로 늘리고 줄 간격 15(0089).
        let panel = Rect::new(44.0, 6.0, 232.0, 160.0);
        ui.panel(panel, Some(s.shop_title));
        self.close_button(ui, panel);
        // 가진 씨앗(오른쪽 위, 닫기 단추 왼쪽)
        let seeds = fill(s.shop_seeds, &[&self.world.inv.seeds]);
        ui.text_right(
            &seeds,
            panel.right() - 20.0,
            panel.y + 3.0,
            FONT_PX,
            ui::TEXT,
        );
        // 포포 초상화 + 인사(또는 방금 한 일)
        // 길 무기(0246)까지 물건이 다섯이 되면 넘쳐서 초상화 칸을 44 → 36으로(인사 세 줄 = 36px).
        let face = Rect::new(panel.x + 6.0, panel.y + 22.0, 36.0, 36.0);
        ui.rect(face, ui::PANEL_LIGHT);
        let happy = self.shop_msg.is_some_and(|m| m.happy);
        let frame = cutscene::Portrait::POPO.frame(if happy { Face::Happy } else { Face::Normal });
        // 테두리는 두르지 않는다(마을 창과 같이, 사장 2026-11-27): 초상화가 칸 밖으로 나오게 그려져 있다.
        self.renderer.draw_portrait(ui, face, frame);
        let say = self.shop_msg.map(|m| tr(m.text)).unwrap_or(s.shop_hi);
        let tx = face.right() + 6.0;
        for (k, l) in ui::wrap_n(ui, say, panel.right() - tx - 6.0, FONT_PX, 3)
            .iter()
            .enumerate()
        {
            ui.text(l, tx, face.y + 2.0 + k as f32 * 12.0, FONT_PX, ui::TEXT);
        }
        // 물건 줄: 이름 … 값
        let wares = self.wares();
        let list_y = face.bottom() + 4.0;
        let row_h = if wares.len() > 4 {
            FONT_PX + 2.0
        } else {
            FONT_PX + 3.0
        };
        for (i, ware) in wares.iter().enumerate() {
            let r = Rect::new(
                panel.x + 6.0,
                list_y + i as f32 * row_h,
                panel.w - 12.0,
                row_h,
            );
            self.hits.push((r, Hit::ShopItem(i)));
            let on = i == self.shop_cursor;
            if on {
                ui.rect(r, ui::PANEL_LIGHT);
                ui.text("▶", r.x + 2.0, ui::mid_y(r), FONT_PX, ui::ACCENT);
            }
            let afford = self.world.inv.seeds >= self.ware_cost(*ware);
            let c = match (on, afford) {
                (_, false) => ui::TEXT_DIM,
                (true, true) => ui::TEXT,
                (false, true) => Color::new(0.78, 0.72, 0.64, 1.0),
            };
            let price = fill(s.shop_price, &[&self.ware_cost(*ware)]);
            let pw = ui.text_w(&price, FONT_PX);
            let name = ui.fit(tr(ware.name()), r.w - pw - 26.0, FONT_PX);
            ui.text(&name, r.x + 14.0, ui::mid_y(r), FONT_PX, c);
            ui.text_right(&price, r.right() - 4.0, ui::mid_y(r), FONT_PX, c);
        }
        // 고른 물건 설명
        if let Some(ware) = wares.get(self.shop_cursor) {
            let y = list_y + wares.len() as f32 * row_h + 3.0;
            for (k, l) in ui::wrap_n(ui, tr(ware.desc()), panel.w - 16.0, FONT_PX, 2)
                .iter()
                .enumerate()
            {
                ui.text(l, panel.x + 8.0, y + k as f32 * 11.0, FONT_PX, ui::TEXT_DIM);
            }
        }
        let hint = super::vfill(s.shop_hint, &[Verb::Confirm, Verb::Back]);
        let hint = ui.fit(&hint, panel.w, FONT_PX);
        ui.text_right(
            &hint,
            panel.right() - 2.0,
            panel.bottom() + 1.0,
            FONT_PX,
            ui::TEXT_DIM,
        );
        self.draw_shop_ask(ui, panel);
    }

    /// "가장 깊은 곳 / 물길 굴"(0275): 좌우로 커서, 확인으로 고른다. 뒤로·바깥 탭은 고르지 않고 출구 곁으로 돌아간다
    /// (가게의 묻는 창과 달리 둘째 단추가 "아니오"가 아니라 다른 길이라 `ask_choice`를 쓰지 않는다).
    pub(super) fn update_side_ask(&mut self, a: &Actions, tap_hit: Option<Hit>, deep: bool) {
        let deep = if a.left || a.right { !deep } else { deep };
        self.scene = Scene::SideAsk { deep };
        let go = match tap_hit {
            Some(Hit::AskYes) => Some(true),
            Some(Hit::AskNo) => Some(false),
            Some(Hit::Close) => {
                self.scene = Scene::Game;
                return;
            }
            _ if a.cancel || a.menu => {
                self.scene = Scene::Game;
                return;
            }
            _ if a.confirm => Some(deep),
            _ => None,
        };
        match go {
            Some(true) => {
                self.scene = Scene::Game;
                self.world
                    .start_fade(crate::adventure::Transition::EnterDeep);
            }
            Some(false) => {
                self.scene = Scene::Game;
                if self.recording() && self.profile.set(crate::profile::key::SIDE_PATH) {
                    self.save_profile();
                }
                self.world.take_side_path();
            }
            None => {}
        }
    }

    pub(super) fn draw_side_ask(&mut self, ui: &Ui, deep: bool) {
        let s = i18n::s();
        let panel = Rect::new(12.0, 8.0, 296.0, 156.0);
        self.draw_ask(ui, panel, s.side_ask_q, s.node_deepest, s.biome_water, deep);
    }

    /// 사기 전에 묻는 창(가게 패널 가운데). 열려 있으면 탭은 이 창만 받는다.
    fn draw_shop_ask(&mut self, ui: &Ui, panel: Rect) {
        let Some((i, yes)) = self.shop_ask else {
            return;
        };
        let Some(&ware) = self.wares().get(i) else {
            return;
        };
        let s = i18n::s();
        let q = fill(s.shop_confirm, &[&tr(ware.name()), &self.ware_cost(ware)]);
        self.draw_ask(ui, panel, &q, s.shop_yes, s.shop_no, yes);
    }

    /// 묻는 창(가게 사기·일시정지의 다시 시작·타이틀로): 패널을 어둡게 덮고 가운데 물음 두 줄 + 단추 둘.
    /// 열려 있는 동안 다른 칸은 탭을 받지 않는다(바깥 탭 = `Hit::Close` = 아니오). 입력은 `ask_choice`.
    pub(super) fn draw_ask(
        &mut self,
        ui: &Ui,
        panel: Rect,
        q: &str,
        yes_l: &str,
        no_l: &str,
        yes: bool,
    ) {
        ui.rect(panel, ui::DIM_OVERLAY);
        // 물음은 세 줄까지(긴 언어), 창 높이가 줄 수를 따른다 — 두 줄이면 예전 가게 창과 같은 62px.
        let w = panel.w - 52.0;
        let lines = ui::wrap_n(ui, q, w - 12.0, FONT_PX, 3);
        let n = lines.len().max(1);
        let h = 38.0 + n as f32 * 12.0;
        let b = Rect::new(panel.x + 26.0, panel.center().y - h / 2.0 + 4.0, w, h);
        ui.panel(b, None);
        for (k, l) in lines.iter().enumerate() {
            ui.text_center(
                l,
                b.center().x,
                b.y + 6.0 + k as f32 * 12.0,
                FONT_PX,
                ui::TEXT,
            );
        }
        self.hits.clear();
        let bw = (b.w - 18.0) / 2.0;
        for (k, (label, hit, on)) in [(yes_l, Hit::AskYes, yes), (no_l, Hit::AskNo, !yes)]
            .into_iter()
            .enumerate()
        {
            let r = Rect::new(
                b.x + 6.0 + k as f32 * (bw + 6.0),
                b.bottom() - 22.0,
                bw,
                16.0,
            );
            ui.rect(r, if on { ui::PANEL_LIGHT } else { ui::PANEL });
            ui.rect_lines(r, if on { ui::ACCENT } else { ui::BORDER });
            let label = ui.fit(label, r.w - 4.0, FONT_PX);
            let c = if on { ui::TEXT } else { ui::TEXT_DIM };
            ui.text_center(&label, r.center().x, ui::mid_y(r), FONT_PX, c);
            // 누르는 칸은 위아래로 조금 넉넉히.
            self.hits
                .push((Rect::new(r.x, r.y - 4.0, r.w, r.h + 8.0), hit));
        }
        self.hits
            .push((Rect::new(-2000.0, -2000.0, 4000.0, 4000.0), Hit::Close));
    }

    /// 닫기 단추(패널 오른쪽 위 ✕)와 패널 바깥 탭 = 닫기. 터치에는 뒤로 버튼이 없어서(사람 피드백 2026-10-25).
    /// 그림은 작게(10px), 누르는 칸은 크게(24px = 가로 폰에서 48pt 이상). 패널 안 빈 곳 탭은 닫지 않는다(실수 방지).
    /// 탭 판정은 먼저 넣은 것이 이기므로, 항목 칸을 넣은 뒤에 부른다.
    pub(super) fn close_button(&mut self, ui: &Ui, panel: Rect) {
        let c = vec2(panel.right() - 9.0, panel.y + 9.0);
        let x = Color::new(0.85, 0.78, 0.70, 1.0);
        ui.rect(Rect::new(c.x - 6.0, c.y - 6.0, 12.0, 12.0), ui::PANEL_LIGHT);
        ui.rect_lines(Rect::new(c.x - 6.0, c.y - 6.0, 12.0, 12.0), ui::BORDER);
        ui.line(c + vec2(-3.0, -3.0), c + vec2(3.0, 3.0), x);
        ui.line(c + vec2(-3.0, 3.0), c + vec2(3.0, -3.0), x);
        self.hits
            .push((Rect::new(c.x - 12.0, c.y - 12.0, 24.0, 24.0), Hit::Close));
        // 패널 바깥 네 쪽(화면 밖까지 넉넉히).
        let big = 2000.0;
        for r in [
            Rect::new(-big, -big, big * 3.0, big + panel.y),
            Rect::new(-big, panel.bottom(), big * 3.0, big),
            Rect::new(-big, panel.y, big + panel.x, panel.h),
            Rect::new(panel.right(), panel.y, big, panel.h),
        ] {
            self.hits.push((r, Hit::Close));
        }
    }

    /// 쉼터: 말 걸 수 있는 것 위에 "버튼 + 할 일" 말풍선.
    /// 걷는 동안의 동행 수다(0357): 말하는 이의 머리 위에 꼬리 달린 말풍선. 말 걸기 말풍선이 떠 있으면 그 위로 비킨다.
    pub(super) fn draw_banter_bubble(&self, ui: &Ui) {
        let w = &self.world;
        let Some((who, text)) = w.chatter.now.and_then(|t| t.shown()) else {
            return;
        };
        let Some(at) = w.voice_at(who) else {
            return;
        };
        let text = text(i18n::s());
        let lines = crate::ui::wrap(ui, text, t::BANTER_BUBBLE_W, FONT_PX);
        let lh = FONT_PX + 1.0;
        let tw = lines
            .iter()
            .map(|l| ui.text_w(l, FONT_PX))
            .fold(0.0, f32::max)
            + 8.0;
        let th = lh * lines.len() as f32 + 3.0;
        let head = self.renderer.world_to_ui(at) - vec2(0.0, t::BANTER_HEAD);
        let feet = head + vec2(0.0, t::BANTER_HEAD);
        // 머리 위에 자리가 없으면(말하는 이가 화면 위쪽 · 긴 말) 발밑 아래로 뒤집는다 — 꼬리가 말하는 이를 가리켜야 누가 말하는지 안다.
        let below = head.y - th - 4.0 < t::BANTER_TOP;
        let mut r = Rect::new(
            (head.x - tw / 2.0).clamp(2.0, 318.0 - tw),
            if below {
                feet.y + 4.0
            } else {
                head.y - th - 4.0
            },
            tw,
            th,
        );
        // 말 걸기 말풍선(플레이어 곁)과 겹칠 만하면 그 위로 — 할 수 있는 일이 먼저 보여야 한다.
        if let (false, Some(_), Some(ia)) = (below, w.interactable(), w.interact_anchor()) {
            if at.distance(w.player.pos) < t::BANTER_NEAR_R {
                let top = self.renderer.world_to_ui(ia).y - FONT_PX - 8.0;
                r.y = r.y.min(top - th - 2.0).max(t::BANTER_TOP);
            }
        }
        // 꼬리: 말풍선 가장자리에서 말하는 이 쪽으로(말풍선 안에서만 옆으로 민다).
        let tx = head.x.clamp(r.x + 4.0, r.right() - 4.0);
        let (edge, tip, dir) = if below {
            (r.y + 1.0, (r.y - 3.0).max(feet.y), -1.0)
        } else {
            (r.bottom() - 1.0, (r.bottom() + 3.0).min(head.y), 1.0)
        };
        ui.rect(r, ui::PANEL);
        ui.rect_lines(r, ui::BORDER);
        if (tip - edge) * dir > 1.0 {
            ui.tri(
                vec2(tx - 3.0, edge),
                vec2(tx + 3.0, edge),
                vec2(tx, tip),
                ui::BORDER,
            );
            ui.tri(
                vec2(tx - 2.0, edge),
                vec2(tx + 2.0, edge),
                vec2(tx, tip - 1.5 * dir),
                ui::PANEL,
            );
        }
        for (i, l) in lines.iter().enumerate() {
            ui.text_center(
                l,
                r.center().x,
                r.y + 2.0 + lh * i as f32,
                FONT_PX,
                ui::TEXT,
            );
        }
    }

    pub(super) fn draw_interact_bubble(&self, ui: &Ui) {
        let w = &self.world;
        let (Some(i), Some(anchor)) = (w.interactable(), w.interact_anchor()) else {
            return;
        };
        let s = i18n::s();
        let village = w.adv.place == crate::adventure::Place::Village;
        let verb = match i {
            Interact::Talk(Who::Popo) if village => s.ia_decor,
            Interact::Talk(Who::Popo) => s.ia_shop,
            Interact::Talk(
                Who::Bori
                | Who::Momo
                | Who::Doto
                | Who::Susu
                | Who::Kongi
                | Who::Clover
                | Who::Nail,
            ) => s.ia_talk,
            Interact::Talk(Who::Halmae) => s.ia_knots,
            Interact::Meet(_) => s.ia_talk,
            Interact::Read(_) => s.ia_read,
            Interact::Seat => s.ia_look,
            Interact::Tree => s.ia_tree,
            Interact::Dream => s.ia_dream,
            Interact::Garden(_) => s.ia_garden,
            Interact::Camp(_, CampThing::Fire) => s.ia_rest,
            Interact::Camp(_, CampThing::Stall) => s.ia_stall,
            Interact::Camp(_, CampThing::Map) => s.ia_map,
            Interact::Camp(_, CampThing::Sign) => s.ia_home,
            // 갈 자리가 아직 없으면 막대를 살펴보기(쓰면 알림).
            Interact::Camp(k, CampThing::Hop) if self.hop_target(k).is_some() => s.ia_hop,
            Interact::Camp(_, CampThing::Hop) => s.ia_look,
            Interact::Camp(_, CampThing::Pack) => s.ia_swap,
            Interact::Cave => s.ia_cave,
            Interact::Burrow => s.ia_burrow,
            Interact::RootDoor => s.ia_out,
            Interact::Boat if self.world.drift.is_some() => s.ia_land,
            Interact::Boat if self.world.aboard => s.ia_moor,
            Interact::Boat => s.ia_board,
            Interact::Lift => s.ia_lift,
            Interact::Plant(_) | Interact::Graft(_) => s.ia_plant,
            Interact::Pluck(_) => s.ia_pluck,
            Interact::Rub(_) => s.ia_rub,
            Interact::Seed(_) => s.ia_seed,
            Interact::Pack(_) => s.ia_give,
            Interact::Lamp(_) => s.ia_lamp,
            Interact::BoatCall(_) => s.ia_call,
            Interact::Gate if village => s.ia_descend,
            Interact::Gate => s.ia_route,
            Interact::Chest(_) => s.ia_open,
            // 길의 굴의 끝(0323·0324): 구멍은 길 지도를 연다 — 쉼터의 뿌리 길과 같은 말.
            Interact::Exit if w.exit_opens_route() => s.ia_route,
            // 들판에서 들어온 굴(0355)의 구멍은 들판으로 나간다.
            Interact::Exit if w.in_cave() => s.ia_out,
            Interact::Exit => s.ia_descend,
        };
        // 건너가기 막대는 갈 자리 이름까지(0356 — 없으면 막대만).
        let hop = match i {
            Interact::Camp(k, CampThing::Hop) => self
                .hop_target(k)
                .and_then(|c| {
                    let site = w.adv.region.and_then(crate::atlas::site_of_region)?;
                    crate::errands::camp_name(site, c)
                })
                .map_or(String::new(), |t| t(s).to_string()),
            _ => String::new(),
        };
        let text = fill(verb, &[&crate::ui::key(input::prompt(Act::Attack)), &hop]);
        let p = self.renderer.world_to_ui(anchor);
        let tw = ui.text_w(&text, FONT_PX) + 8.0;
        let mut r = Rect::new(
            (p.x - tw / 2.0).clamp(2.0, 318.0 - tw),
            (p.y - FONT_PX - 8.0).max(2.0),
            tw,
            FONT_PX + 4.0,
        );
        // 마을 오른쪽 위의 숫자 두 줄(y 18~43)과 겹치면 말풍선을 그 왼쪽으로 민다(할매·실 고리 곁, 0089).
        if village && r.y < 44.0 {
            let seeds = fill(
                s.village_seeds,
                &[&self.profile.count(crate::village::KEY_SEEDS)],
            );
            let light = fill(
                s.tree_light,
                &[&self.profile.count(crate::talents::KEY_LIGHT)],
            );
            let hud_x = 316.0
                - ui.text_w(&seeds, FONT_PX)
                    .max(ui.text_w(&light, FONT_PX) + 6.0)
                - 4.0;
            if r.right() > hud_x {
                r.x = (hud_x - tw).max(2.0);
            }
        }
        // 알림(토스트)이 떠 있어도 말풍선은 바로 보인다(0327, 사장 2026-12-03 "인터렉션 말풍선은 바로 보여야 해" — 전에는 알림이
        // 사라질 때까지 숨겼다). 둘이 겹치면 말풍선을 알림 칸 아래로 내린다. 알림은 위 가운데에 붙인 칸이라 이 `ui`로 옮겨 견준다.
        let top = ui.pin(0, -1);
        if let Some((t, _, _)) = crate::render::toast_box(&top, w) {
            let d = vec2(top.ox - ui.ox, top.oy - ui.oy) / ui.scale;
            let t = Rect::new(t.x + d.x, t.y + d.y, t.w, t.h);
            if r.overlaps(&t) {
                r.y = t.bottom() + 2.0;
            }
        }
        ui.rect(r, ui::PANEL);
        ui.rect_lines(r, ui::BORDER);
        ui.text_center(&text, r.center().x, r.y + 2.0, FONT_PX, ui::TEXT);
    }

    /// 마을 가게(마을의 포포, 0045): 탭 둘(0259) — 꾸미기(놓기)·짐 꾸리기(다음 런 가방). 위아래로 고르고 확인, 좌우로 탭.
    /// 닫기: 뒤로·✕·바깥.
    /// 꾸려 둔 짐을 새 런 가방에(0259): 산딸기·지렁이는 가방 한도까지, 씨앗 주머니는 런 씨앗으로. 꺼내면 지운다.
    pub(super) fn unpack(&mut self) {
        use crate::village::{key_pack, PackKind, PACK, PACK_POUCH_SEEDS};
        let mut any = false;
        for p in &PACK {
            let n = self.profile.count(key_pack(p.kind));
            if n == 0 {
                continue;
            }
            any = true;
            let bag = &mut self.world.inv.bag;
            match p.kind {
                PackKind::Berry => {
                    bag.berries = (bag.berries as u32 + n).min(t::BERRY_MAX as u32) as u8
                }
                PackKind::Worm => bag.worms = (bag.worms as u32 + n).min(t::WORM_MAX as u32) as u8,
                PackKind::Pouch => self.world.inv.seeds += n * PACK_POUCH_SEEDS,
            }
            self.profile.set_count(key_pack(p.kind), 0);
        }
        // 텃밭에서 거둔 산딸기(0304 G1): 짐 꾸리기 한도와 따로.
        // 가방이 가득이면 넘치는 것은 텃밭 쪽에 남아 다음 런에 들어온다.
        let room = (t::BERRY_MAX as u32).saturating_sub(self.world.inv.bag.berries as u32);
        let picked = crate::garden::take_berries(&mut self.profile, room);
        if picked > 0 {
            any = true;
            self.world.inv.bag.berries += picked as u8;
        }
        if any {
            self.write_profile();
            self.world.juice.toast = Some((|s| s.toast_pack, 3.5));
        }
    }

    /// 런이 끝날 때(실뿌리가 다 감김·다시 하기, 0259) 모은 재화를 지킨다: 반딧불은 마을로(`bank_glowbugs`), 이야기 런의
    /// 남은 씨앗은 마을 씨앗으로(깬 덤 `VILLAGE_SEEDS_CLEAR`은 없다). 전(0210 C)에는 굴 안에서 끝나면 잃었다.
    pub(super) fn keep_run_currency(&mut self) {
        self.bank_glowbugs();
        if self.recording() && self.current == crate::scenario::Scenario::Normal {
            let n = std::mem::take(&mut self.world.inv.seeds);
            if n > 0 {
                self.profile.add(crate::village::KEY_SEEDS, n);
            }
            // 런을 버리기 전에 이번 런의 기록(통계·처음 본 이웃)까지(0264): 재화가 0이면 저장을 건너뛰던 자리.
            self.save_profile();
        }
    }

    /// 들고 있는 반딧불을 마을(큰 나무)로 보낸다: 쉼터에 닿을 때·런이 끝날 때(0047). 첫 시작만. 보낸 수.
    /// 실뜨기 단계만큼 더 보낸다(0247).
    pub(super) fn bank_glowbugs(&mut self) -> u32 {
        let n = self.world.inv.glowbugs;
        if !self.recording() || n == 0 {
            return 0;
        }
        self.world.inv.glowbugs = 0;
        let n = self.world.knots.glow(n);
        self.profile.add(crate::talents::KEY_LIGHT, n);
        self.profile.add(crate::journal::stat::LIGHT, n);
        self.write_profile();
        n
    }

    /// 런 통계를 기록에 쌓고(첫 시작만), 받을 수 있는 저널 목표가 새로 생기면 알린다(0048). 저장은 다른 저장 때 같이.
    pub(super) fn sync_journal(&mut self, dt: f32) {
        let now = super::Tally::of(&self.world);
        let mut changed = false;
        if self.recording() && now != self.tally {
            for (i, k) in super::Tally::KEYS.iter().enumerate() {
                let d = now.0[i].saturating_sub(self.tally.0[i]);
                if d > 0 {
                    self.profile.add(k, d);
                    changed = true;
                }
            }
        }
        self.tally = now;
        // 쌓은 통계는 이벤트 저장(`App::save_progress`: 방 경계·일시정지·물건, 0265 — 0259의 "바뀐 뒤 10초"를 대신함)이 적는다.
        // 깃발(이야기)로 이루는 목표도 있으니 가끔은 그냥 센다.
        self.journal_check -= dt;
        if changed || self.journal_check <= 0.0 {
            self.journal_check = 1.0;
            let ready = crate::journal::ready_count(&self.profile);
            if ready > self.journal_ready {
                self.world.juice.toast = Some((|s| s.j_toast, 3.0));
                self.sfx.play(crate::sfx::Id::Heal);
            }
            self.journal_ready = ready;
        }
    }

    /// 저널 탭에서 고른 목표의 보상을 받는다. 월드에 바로 보이는 것(꾸미기·장신구 풀)도 고친다.
    pub(super) fn claim_journal(&mut self) {
        use crate::journal::{claim, visible, Reward};
        let Some(g) = visible(&self.profile).get(self.journal_cursor).copied() else {
            return;
        };
        let Some(r) = claim(&mut self.profile, g) else {
            return;
        };
        self.write_profile();
        match r {
            Reward::Decor(_) => {}
            // 장신구는 바로 가방에(0050). 이번 런의 상자에서는 다시 안 나온다.
            Reward::Charm(c) => {
                self.world.inv.charm_pool =
                    crate::journal::charm_pool(&self.profile, self.world.character);
                self.inventory.add_charm(c);
                if !self.world.inv.charms_found.contains(&c) {
                    self.world.inv.charms_found.push(c);
                }
            }
            // 무기는 기록 깃발이 섰으니(claim) 이번 런 가방에도(주인 것만 받는다).
            Reward::Weapon(w) => {
                self.inventory.add(w);
            }
            Reward::Light(_) | Reward::Seeds(_) | Reward::Tale(_) => {}
        }
        // 마을에서 받았으면 마을 모습도 기록대로: 꾸미기가 놓이고, 반딧불을 받았으면 우물 위 반딧불·큰 나무 밑동 빛이 따라온다(R41).
        self.sync_village();
        self.journal_ready = crate::journal::ready_count(&self.profile);
        self.sfx.play(crate::sfx::Id::Heal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 길 지도(0156): 어떤 시드·길이든 칸이 위아래 끝에 붙지 않고, 같은 층 칸끼리 겹치지 않는다.
    #[test]
    fn route_nodes_keep_off_the_edges() {
        let area = Rect::new(14.0, 26.0, 292.0, 88.0);
        for seed in 0..200u64 {
            for stage in 1..=3 {
                let r = Route::generate(seed, stage, seed % 2 == 0);
                for (l, layer) in r.layers.iter().enumerate() {
                    let ys: Vec<f32> = (0..layer.len())
                        .map(|i| node_pos(&r, area, l, i).y)
                        .collect();
                    for y in &ys {
                        assert!(*y - 8.0 >= area.y + 4.0, "위 {seed}/{stage}/{l}: {y}");
                        assert!(
                            *y + 8.0 <= area.bottom() - 4.0,
                            "아래 {seed}/{stage}/{l}: {y}"
                        );
                    }
                    for w in ys.windows(2) {
                        assert!(w[1] - w[0] >= 14.0, "겹침 {seed}/{stage}/{l}: {ys:?}");
                    }
                }
            }
        }
    }
}
