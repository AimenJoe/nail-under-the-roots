//! 2장 나들이의 야영 자리 쉬기 창(S1, 0333): 쉬기 · 포포의 좌판 · 지도 펴기 · 마을로 돌아가기. 뒤로 닫기.
//! 쉬면 체력이 다 차고 쓰러지면 여기서 깬다(`World::rest_at`), 기록에 `c2.camp.<자리>.<몇째>`.

use super::*;
use crate::atlas::{self, SITES};

/// 쉬기 창의 줄(차례 = 화면 차례).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    Rest,
    /// 다른 야영 자리로 건너간다(라미의 샛길, 0354) — 그 자리 번호.
    Hop(usize),
    Shop,
    Map,
    Home,
}

fn label(r: Row, s: &crate::i18n::Strings, site: Option<usize>) -> String {
    match r {
        Row::Rest => s.rest_rest.to_string(),
        Row::Hop(c) => {
            let name = site
                .and_then(|k| crate::errands::camp_name(k, c))
                .map_or("?", |t| t(s));
            crate::i18n::fill(s.rest_hop, &[&name])
        }
        Row::Shop => s.rest_shop.to_string(),
        Row::Map => s.rest_map.to_string(),
        Row::Home => s.rest_home.to_string(),
    }
}

impl App {
    pub(super) fn open_rest(&mut self, camp: usize) {
        self.rest_camp = camp;
        self.world.freeze();
        self.scene = Scene::Rest { row: 0 };
    }

    /// 쉬기 창의 줄: 라미의 샛길이 끝난 지역이면 닿아 본 다음 야영 자리로 건너가는 줄이 쉬기 다음에(0354).
    fn rest_rows(&self) -> Vec<Row> {
        let mut rows = vec![Row::Rest];
        if let Some(c) = self.hop_target() {
            rows.push(Row::Hop(c));
        }
        rows.extend([Row::Shop, Row::Map, Row::Home]);
        rows
    }

    /// 건너갈 야영 자리: 이 지역의 샛길이 다 지도에 들어갔으면, 지금 자리 다음으로 닿아 본 자리(차례로 돈다).
    fn hop_target(&self) -> Option<usize> {
        let site = self.world.adv.region.and_then(atlas::site_of_region)?;
        if !crate::errands::hops_here(site, &self.world.adv.lore) {
            return None;
        }
        let id = SITES[site].id?;
        let n = self.world.camps().len();
        (1..n)
            .map(|k| (self.rest_camp + k) % n)
            .find(|&c| self.profile.flag(&atlas::camp_key(id, c)))
    }

    pub(super) fn update_rest(&mut self, a: &Actions, tap_hit: Option<Hit>, row: usize) {
        let rows = self.rest_rows();
        let n = rows.len();
        let mut row = row;
        if a.up {
            row = (row + n - 1) % n;
        }
        if a.down {
            row = (row + 1) % n;
        }
        let mut go = a.confirm;
        if let Some(Hit::RestRow(i)) = tap_hit {
            go = row == i;
            row = i;
        }
        self.scene = Scene::Rest { row };
        if a.cancel || a.menu || tap_hit == Some(Hit::Close) {
            self.scene = Scene::Game;
            return;
        }
        if !go {
            return;
        }
        let site = self.world.adv.region.and_then(atlas::site_of_region);
        match rows[row.min(n - 1)] {
            Row::Rest => {
                self.world.rest_at(self.rest_camp);
                if let Some(id) = site.and_then(|s| SITES[s].id) {
                    self.profile.set(&atlas::camp_key(id, self.rest_camp));
                }
                // 쉰 자리가 이어하기의 자리다(0333): 기록과 나들이를 함께 적는다.
                self.save_progress(true);
                self.world.juice.toast = Some((|s| s.toast_rested, 3.0));
                self.sfx.play(crate::sfx::Id::Heal);
                self.scene = Scene::Game;
            }
            Row::Hop(c) => {
                // 건너간 자리에서 쉰 것으로(체력·깰 자리) — 건너가기는 쉬기의 한 갈래다.
                self.world.hop_to(c);
                self.rest_camp = c;
                self.world.rest_at(c);
                self.save_progress(true);
                self.sfx.play(crate::sfx::Id::Heal);
                self.scene = Scene::Rest { row: 0 };
            }
            Row::Shop => {
                self.shop_cursor = 0;
                self.shop_ask = None;
                self.shop_msg = None;
                self.scene = Scene::Shop;
            }
            Row::Map => match site {
                Some(s) => self.open_atlas(s),
                None => self.scene = Scene::Game,
            },
            Row::Home => {
                self.scene = Scene::Game;
                if let Some(way) = SITES[atlas::VILLAGE].enter {
                    self.world.atlas_enter(way);
                }
            }
        }
    }

    /// 야영 자리에 닿았다(S2 "감", 0333): 그 지역이 지도에 이름과 그림으로, 그 자리는 곧장 갈 수 있는 자리로 적는다.
    pub(super) fn camp_reached(&mut self, camp: usize) {
        let Some(id) = self
            .world
            .adv
            .region
            .and_then(atlas::site_of_region)
            .and_then(|s| SITES[s].id)
        else {
            return;
        };
        let known = self
            .profile
            .raise(&atlas::place_key(id), atlas::Know::Known as u32);
        let camp = self.profile.set(&atlas::camp_key(id, camp));
        if known || camp {
            self.save_profile();
        }
    }

    /// 사건을 끝내는 일이 일어났다(0334): 지금 지역의 자리에서 그 일로 끝나는 사건을 기록에 끝낸다(드러나는 것까지).
    pub(super) fn venture_fact(&mut self, f: crate::ventures::Fact) {
        let Some(site) = self.world.adv.region.and_then(atlas::site_of_region) else {
            return;
        };
        let Some(v) = crate::ventures::finish_on(&mut self.profile, site, f) else {
            return;
        };
        self.sync_lore();
        if self.recording() {
            self.save_profile();
        }
        // 개미 굴 터를 비우면(`runner`) 떨어뜨린 가방과 쪽지(프롤로그 P-4, 0336).
        if v.id == "runner" {
            self.play(cutscene::prologue_bag(&self.world));
        }
        // 둥지 어귀의 물결이 끝났다(H-4 끝, 0347): 무리 속 작은 들쥐가 바람이 꺾이는 데를 말한다.
        if v.id == "herd" {
            let held = self
                .world
                .guard
                .as_ref()
                .is_none_or(|g| g.end != Some(crate::wild::GuardEnd::Lost));
            self.play(cutscene::herd_end(&self.world, held));
        }
        // 황새가 주저앉았다(H-6, 0349): 제 둥지를 푼다.
        if v.id == "stork" {
            self.play(cutscene::stork_end(&self.world));
        }
    }

    /// 기다리는 주인 앞(싸움터 안)에 섰다(H-5, 0349): 장면을 짓고, `stork`를 시작한다 — 라미가 마루 밑에 서고,
    /// 장면이 끝나면 황새가 깬다(`World::keeper_tick`).
    pub(super) fn keeper_near(&mut self) {
        let c = cutscene::stork_open(&self.world);
        if crate::lore::record_keeper_near(&mut self.profile) {
            self.sync_lore();
            if self.recording() {
                self.save_profile();
            }
        }
        self.play(c);
    }

    /// 지키기 한가운데의 한 순간(H-4, 0347): 그 자리의 `herd`가 하는 중일 때만 말을 튼다(개발 지도의 지키기는 말 없이).
    pub(super) fn guard_beat(&mut self, b: crate::adventure::GuardBeat) {
        use crate::adventure::GuardBeat;
        let doing = crate::lore::site_of(self.world.adv.region).is_some()
            && self.world.adv.lore.stage("herd") == crate::ventures::Stage::Doing;
        if !doing {
            return;
        }
        let c = match b {
            GuardBeat::Teach => cutscene::herd_teach(&self.world),
            GuardBeat::Together => cutscene::herd_cheer(&self.world),
        };
        self.play(c);
    }

    /// 2장 들판의 모습을 기록에 맞춘다(0342): 누가 서 있고 무엇이 아직 읽을 것인가(`lore::Lore::of`).
    pub(super) fn sync_lore(&mut self) {
        self.world.adv.lore = crate::lore::Lore::of(&self.profile);
        // 기록이 동행을 부르면 그 자리에 바로 선다 — 장면이 월드를 얼리는 동안에도 보이게(H-4의 모모, 0347).
        self.world.sync_companion();
    }

    /// 들판의 사람에게 말 걸기(0342): 무엇을 할지는 `lore::meet` 한 곳. 장면은 기록을 고치기 전에 짠다 —
    /// 모모는 `tracks`가 끝나면 월드의 자리를 비우므로, 그 전의 자리에서 장면 배우로 선다.
    pub(super) fn meet_folk(&mut self, who: crate::lore::Folk) {
        use crate::lore::Meet;
        let m = crate::lore::meet(who, &self.world.adv.lore);
        let c = match m {
            Meet::RamiFirst => cutscene::hill_rami(&self.world),
            Meet::RamiChat => {
                self.folk_n += 1;
                cutscene::hill_rami_chat(&self.world, self.folk_n - 1)
            }
            Meet::MomoFirst => cutscene::hill_momo(&self.world),
            Meet::MomoHerd => cutscene::herd_open(&self.world),
            Meet::Home => cutscene::hill_home(&self.world),
            Meet::DuduChat => {
                self.folk_n += 1;
                cutscene::hill_dudu_chat(&self.world, self.folk_n - 1)
            }
            Meet::RamiPaths => cutscene::hill_paths_ask(&self.world),
            Meet::RamiBoard => {
                self.folk_n += 1;
                cutscene::hill_rami_board(&self.world, self.folk_n - 1)
            }
        };
        if crate::lore::record_meet(&mut self.profile, m) {
            self.sync_lore();
            if self.recording() {
                self.save_profile();
            }
        }
        self.play(c);
    }

    /// 표시 막대에 닿았다(라미의 샛길, 0354): 기록에 적고 포포가 그 자리에서 보이는 것을 말한다.
    pub(super) fn path_seen(&mut self, i: usize) {
        let (fresh, done) = crate::errands::see_path(&mut self.profile, i);
        if !fresh {
            return;
        }
        self.sync_lore();
        if self.recording() {
            self.save_profile();
        }
        self.play(cutscene::hill_path_seen(&self.world, i, done));
    }

    /// 꽃 둔덕의 호박벌을 이겼다 · 큰 풀 속의 방울을 주웠다(0354): 기록에 적고 포포의 한마디.
    pub(super) fn errand_found(&mut self, key: &str, bee: bool) {
        if !self.profile.set(key) {
            return;
        }
        self.sync_lore();
        if self.recording() {
            self.save_profile();
        }
        let c = if bee {
            cutscene::hill_bee_down(&self.world)
        } else {
            cutscene::hill_charm_found(&self.world)
        };
        self.play(c);
    }

    /// 들판의 굴(0355)을 끝까지 다 잡고 나왔다: 기록에 세고, 처음이면 어귀에서 기다린 포포의 한마디.
    pub(super) fn cave_cleared(&mut self) {
        let first = self.profile.count(crate::errands::CAVE_KEY) == 0;
        self.profile.add(crate::errands::CAVE_KEY, 1);
        if self.recording() {
            self.save_profile();
        }
        if first {
            let c = cutscene::hill_cave_back(&self.world);
            self.play(c);
        }
    }

    /// 포포가 읽을 것을 다 만졌다(0342): 기록 `c2.find.*`에 남기고 포포의 말을 튼다. 낯선 씨앗 셋을 이 읽기로
    /// 다 읽었으면 끝에 한 줄 더.
    pub(super) fn read_done(&mut self, read: usize) {
        use crate::lore::{find_key, Lore, READS, SEEDS};
        let Some(r) = READS.get(read) else {
            return;
        };
        // 이 읽기가 든 묶음(낯선 씨앗 셋 · 언덕 꽃 셋, 0354)을 이것으로 다 읽었나.
        let set: &[usize] = if crate::lore::BLOOMS.contains(&read) {
            &crate::lore::BLOOMS
        } else {
            &SEEDS
        };
        let seeds = |l: &Lore| set.iter().all(|&k| l.found(k));
        let before = seeds(&self.world.adv.lore);
        let mut fresh = self.profile.set(&find_key(r.id));
        // 바람 아래의 표지(H-7, 0351): 읽으면 `mark`가 시작되고 그 자리에서 끝난다(물가 숲이 보이고 언덕–물가 길이 열린다).
        if read == crate::lore::MARK {
            if let Some(v) = crate::ventures::get("mark") {
                fresh |= crate::ventures::start(&mut self.profile, v);
                fresh |= crate::ventures::finish(&mut self.profile, v);
            }
        }
        self.sync_lore();
        let seeds_done = !before && seeds(&self.world.adv.lore);
        if fresh && self.recording() {
            self.save_profile();
        }
        self.play(cutscene::hill_reading(&self.world, read, seeds_done));
    }

    /// 마을에 들어설 때의 이야기(0336): 프롤로그(P-1~P-3)가 때면 그것, 아니면 늘 하던 한마디.
    /// 기록(뿌리 문 `c2.open` · 사건 `seed` 끝)은 장면을 틀기 전에 적는다 — 장면 도중에 앱이 꺼져도 다음엔 문이 열려 있다.
    /// 월드의 마을 모습은 장면 속 콩이가 뿌리를 밀 때(`Cue::RootOpen`) 기록에 맞춰진다.
    pub(super) fn village_story(&mut self) {
        if !flow::prologue_due(&self.profile, self.world.character) {
            self.say_story(crate::story::When::Village);
            return;
        }
        self.profile.set(crate::profile::key::C2_OPEN);
        if let Some(seed) = crate::ventures::get("seed") {
            crate::ventures::finish(&mut self.profile, seed);
        }
        if self.recording() {
            self.write_profile();
        }
        self.play(cutscene::prologue_root_door(&self.world));
    }

    /// 나들이에서 마을로 돌아왔다(0333): 1장 런이 끝날 때와 같은 셈 — 반딧불·씨앗은 마을에, 텃밭이 한 단계,
    /// 이어하기는 지운다. 마을 모습은 기록에서 다시.
    pub(super) fn outing_home(&mut self) {
        self.keep_run_currency();
        if self.recording() {
            // 텃밭과 언덕의 낯선 씨앗(0354)이 한 단계씩.
            let grew = crate::garden::grow(&mut self.profile);
            if crate::errands::grow(&mut self.profile) || grew {
                self.write_profile();
            }
            self.clear_run();
        }
        self.sync_village();
    }

    pub(super) fn draw_rest(&mut self, ui: &Ui, row: usize) {
        let s = i18n::s();
        let rows = self.rest_rows();
        let site = self.world.adv.region.and_then(atlas::site_of_region);
        let w = rows
            .iter()
            .map(|&r| ui.text_w(&label(r, s, site), FONT_PX))
            .fold(ui.text_w(s.rest_title, FONT_PX), f32::max)
            + 40.0;
        let h = 26.0 + rows.len() as f32 * 16.0;
        let panel = Rect::new(160.0 - w / 2.0, 90.0 - h / 2.0, w, h);
        ui.panel(panel, Some(s.rest_title));
        self.close_button(ui, panel);
        for (i, &r) in rows.iter().enumerate() {
            let rr = Rect::new(
                panel.x + 6.0,
                panel.y + 20.0 + i as f32 * 16.0,
                panel.w - 12.0,
                14.0,
            );
            self.hits.push((rr, Hit::RestRow(i)));
            let on = i == row;
            if on {
                ui.rect(rr, ui::PANEL_LIGHT);
                ui.rect_lines(rr, ui::ACCENT);
            }
            ui.text(
                &label(r, s, site),
                rr.x + 6.0,
                ui::mid_y(rr),
                FONT_PX,
                if on { ui::ACCENT } else { ui::TEXT },
            );
        }
    }
}
