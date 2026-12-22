//! 누구와 내려갈까(docs/decisions/0056): 마을 뿌리 길에서 고를 수 있는 캐릭터(표 순서)를 고른다. 고른 것은 기록(`char_pick`)에 남는다.
//! 실의 꿈도 들어가기 전에 같은 창을 거친다(`App::pick_for`, 0247) — 제목·안내만 다르다.

use macroquad::prelude::*;

use super::{App, Hit, Scene};
use crate::characters::CharacterDef;
use crate::cutscene::Face;
use crate::equipment::Character;
use crate::i18n::{self, fill};
use crate::input::{Actions, Verb};
use crate::ui::{self, Ui, FONT_PX};

/// 고르기 창을 왜 열었나(고른 뒤 할 일).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pick {
    /// 마을 뿌리 길: 굴로 내려간다(1장 런).
    #[default]
    Run,
    /// 실의 꿈(0247): 꿈 목록의 줄 번호.
    Dream(usize),
    /// 마을 뿌리 문(0475): 들판으로 나선다.
    Door,
    /// 야영 자리의 짐 보따리(0475): 그 자리에서 바꾼다(야영 번호).
    Camp(usize),
}

impl App {
    /// 고르기 창의 칸들: 이 기록으로 고를 수 있는 캐릭터만(잠긴 캐릭터는 칸이 없다).
    /// 2장 들판으로 나설 때·야영 자리에서는 그 자리를 걸을 수 있는 이만(0475).
    pub(super) fn pick_list(&self) -> Vec<&'static CharacterDef> {
        let site = match self.pick_for {
            Pick::Run | Pick::Dream(_) => {
                return crate::characters::available(&self.profile).collect()
            }
            Pick::Door => Some(crate::atlas::HEAD),
            Pick::Camp(_) => crate::lore::site_of(self.world.adv.region),
        };
        let lore = crate::lore::Lore::of(&self.profile);
        site.map(|s| crate::walkers::choices(s, &lore))
            .unwrap_or_default()
            .into_iter()
            .map(|c| c.def())
            .collect()
    }

    /// 고르기 창을 연다.
    pub(super) fn open_pick(&mut self, what: Pick) {
        self.pick_for = what;
        self.char_cursor = self.picked_index();
        self.world.freeze();
        self.scene = Scene::CharPick;
    }

    /// 창의 제목·안내(내려가기 · 꿈 · 나서기).
    fn pick_words(&self) -> (&'static str, &'static str) {
        let s = i18n::s();
        match self.pick_for {
            Pick::Run => (s.pick_title, s.pick_hint),
            Pick::Dream(_) => (s.pick_title_dream, s.dream_hint),
            Pick::Door | Pick::Camp(_) => (s.pick_title_out, s.pick_hint_out),
        }
    }

    /// 들판에서 걷는 이를 바꾼다(0475): 월드는 그대로 두고 몸·재주·가방만 — 장면을 새로 시작하지 않는다(나들이의 재화·
    /// 지역의 모습이 이어진다). 체력은 가득, 들고 있던 재화·기 게이지는 그대로.
    pub(super) fn swap_walker(&mut self, ch: Character) {
        if ch == self.world.character {
            return;
        }
        self.remember_gear();
        self.profile
            .set_count(crate::profile::key::CHAR_PICK, ch.def().code as u32);
        // 이번 나들이에서 주운 장신구는 짐 속에 그대로(기록이 주는 것은 `fill_inventory`가 다시 넣는다).
        let carried: Vec<usize> = (0..crate::equipment::CHARMS.len())
            .filter(|&c| self.inventory.has_charm(c))
            .collect();
        let old = &self.world.player;
        let mut p = crate::player::Player::new(old.pos);
        (p.facing, p.sp, p.kit) = (old.facing, old.sp, ch);
        self.world.player = p;
        self.world.character = ch;
        self.world.inv.charms.clear();
        crate::input::set_dodge_name(ch.def().act_dodge);
        self.apply_assist();
        self.knots_to_player();
        self.world.player.talents = self.talents();
        self.world.inv.charm_pool = crate::journal::charm_pool(&self.profile, ch);
        self.fill_inventory(self.current, ch, ch.starting_weapon(), true);
        for c in carried {
            if !self.inventory.has_charm(c) {
                self.inventory.add_charm(c);
            }
        }
        self.apply_equipped();
        self.world.refresh_stats();
        self.world.player.hp = self.world.player.stats.max_hp;
        self.sync_lore();
        if self.world.adv.village.is_some() {
            self.sync_village();
            self.world.neighbors = crate::world::World::village(self.village_state()).neighbors;
        }
    }

    /// 기록에 남은 캐릭터의 칸 번호.
    pub(super) fn picked_index(&self) -> usize {
        let ch = self.picked();
        self.pick_list()
            .iter()
            .position(|d| d.id == ch)
            .unwrap_or(0)
    }

    pub(super) fn update_char_pick(&mut self, a: &Actions, tap_hit: Option<Hit>) {
        let list = self.pick_list();
        let n = list.len().max(1);
        if a.left {
            self.char_cursor = (self.char_cursor + n - 1) % n;
        } else if a.right {
            self.char_cursor = (self.char_cursor + 1) % n;
        }
        let mut go = a.confirm;
        if let Some(Hit::CharCard(i)) = tap_hit {
            if self.char_cursor == i {
                go = true;
            }
            self.char_cursor = i;
        }
        if go {
            let Some(d) = list.get(self.char_cursor.min(n - 1)) else {
                self.scene = Scene::Game;
                return;
            };
            let what = std::mem::take(&mut self.pick_for);
            if matches!(what, Pick::Door | Pick::Camp(_)) {
                self.swap_walker(d.id);
                self.scene = Scene::Game;
                self.sfx.play(crate::sfx::Id::UiConfirm);
                if let Pick::Camp(k) = what {
                    // 바꾼 자리가 이어하기의 자리다(쉰 것과 같게 — 다음에 켜면 이 사람으로).
                    self.world.rest_at(k);
                    self.save_progress(true);
                } else {
                    self.write_profile();
                    self.world.use_root_door();
                }
                return;
            }
            self.profile
                .set_count(crate::profile::key::CHAR_PICK, d.code as u32);
            self.write_profile();
            match what {
                Pick::Dream(row) => self.begin_dream_run(row),
                _ => self.village_route(),
            }
            return;
        }
        if a.cancel || matches!(tap_hit, Some(Hit::Close)) {
            // 꿈에서 왔으면 꿈 고르기 창으로 돌아간다.
            self.scene = match std::mem::take(&mut self.pick_for) {
                Pick::Dream(_) => Scene::DreamPick,
                _ => Scene::Game,
            };
        }
    }

    pub(super) fn draw_char_pick(&mut self, ui: &Ui) {
        let s = i18n::s();
        // 둘이면 예전 크기, 셋부터 화면 폭 가까이·조금 높게(소개 다섯째 줄까지, 0195).
        let list = self.pick_list();
        let n = list.len().max(1);
        let (w, h) = if n <= 2 {
            (248.0, 150.0)
        } else {
            (316.0, 162.0)
        };
        let panel = Rect::new(160.0 - w / 2.0, if n <= 2 { 10.0 } else { 2.0 }, w, h);
        // (소개 줄 수, 소개 첫 줄, 카드 아래 여백, 끝까지 줄의 아래에서 거리)
        let (lines, desc_y, foot, clears_up) = if n <= 2 {
            (3, 63.0, 26.0, 14.0)
        } else {
            (5, 62.0, 23.0, 12.0)
        };
        // 일본어·중국어는 금칙으로 줄 끝에 매단 구두점(。、)이 한 글자 더 나간다 — 좁은 셋 칸에서는 그만큼 좁게 끊는다.
        let cjk = matches!(
            i18n::lang(),
            i18n::Lang::Ja | i18n::Lang::ZhHans | i18n::Lang::ZhHant
        );
        let hang = if n > 2 && cjk { FONT_PX } else { 0.0 };
        let (title, hint) = self.pick_words();
        if n >= 4 {
            self.draw_char_roster(ui, &list, hang);
            return;
        }
        ui.panel(panel, Some(title));
        self.close_button(ui, panel);
        let cw = (panel.w - 6.0 * (n as f32 + 1.0)) / n as f32;
        for (i, d) in list.iter().enumerate() {
            let r = Rect::new(
                panel.x + 6.0 + i as f32 * (cw + 6.0),
                panel.y + 20.0,
                cw,
                panel.h - foot,
            );
            self.hits.push((r, Hit::CharCard(i)));
            let on = self.char_cursor == i;
            ui.rect(r, if on { ui::PANEL_LIGHT } else { ui::PANEL });
            ui.rect_lines(r, if on { ui::ACCENT } else { ui::BORDER });
            let portrait = d.portrait;
            let face = if on { Face::Happy } else { Face::Normal };
            let pr = Rect::new(r.center().x - 22.0, r.y + 4.0, 44.0, 44.0);
            self.renderer.draw_portrait(ui, pr, portrait.frame(face));
            let name = d.id.name();
            ui.text_center(
                name,
                r.center().x,
                r.y + 49.0,
                FONT_PX,
                if on { ui::ACCENT } else { ui::TEXT },
            );
            let desc = (d.pick_text)(s);
            for (k, l) in ui::wrap_n(ui, desc, r.w - 8.0 - hang, FONT_PX, lines)
                .iter()
                .enumerate()
            {
                ui.text(
                    l,
                    r.x + 4.0,
                    r.y + desc_y + k as f32 * 12.0,
                    FONT_PX,
                    ui::TEXT_DIM,
                );
            }
            let clears = self.profile.count(&crate::profile::key::clears(d.id));
            let c = fill(s.pick_clears, &[&clears]);
            let c = ui.fit(&c, r.w - 8.0, FONT_PX);
            ui.text_center(
                &c,
                r.center().x,
                r.bottom() - clears_up,
                FONT_PX,
                ui::TEXT_DIM,
            );
        }
        let hint = super::vfill(hint, &[Verb::Confirm, Verb::Back]);
        ui.hint_strip(&hint, panel, 300.0);
    }

    /// 넷부터(콩이, 0372): 칸이 좁아 소개가 들어가지 않는다 — 칸에는 초상화·이름·끝까지 횟수만, 고른 캐릭터의 소개는 아래
    /// 넓은 상자 하나에(칸 폭과 상관없이 글이 들어가고, 캐릭터가 더 늘어도 같은 꼴).
    fn draw_char_roster(&mut self, ui: &Ui, list: &[&'static CharacterDef], hang: f32) {
        let s = i18n::s();
        let (title, hint) = self.pick_words();
        let n = list.len();
        let panel = Rect::new(2.0, 2.0, 316.0, 162.0);
        ui.panel(panel, Some(title));
        self.close_button(ui, panel);
        let cw = (panel.w - 6.0 * (n as f32 + 1.0)) / n as f32;
        for (i, d) in list.iter().enumerate() {
            let r = Rect::new(
                panel.x + 6.0 + i as f32 * (cw + 6.0),
                panel.y + 20.0,
                cw,
                62.0,
            );
            self.hits.push((r, Hit::CharCard(i)));
            let on = self.char_cursor == i;
            ui.rect(r, if on { ui::PANEL_LIGHT } else { ui::PANEL });
            ui.rect_lines(r, if on { ui::ACCENT } else { ui::BORDER });
            let face = if on { Face::Happy } else { Face::Normal };
            let pr = Rect::new(r.center().x - 22.0, r.y + 3.0, 44.0, 44.0);
            self.renderer.draw_portrait(ui, pr, d.portrait.frame(face));
            ui.text_center(
                d.id.name(),
                r.center().x,
                r.y + 48.0,
                FONT_PX,
                if on { ui::ACCENT } else { ui::TEXT },
            );
        }
        // 고른 캐릭터의 끝까지 간 수와 소개 — 카드 넷은 좁아 수를 소개 칸 첫 줄로(0372).
        let d = list[self.char_cursor.min(n - 1)];
        let box_r = Rect::new(
            panel.x + 6.0,
            panel.y + 86.0,
            panel.w - 12.0,
            panel.h - 92.0,
        );
        ui.rect(box_r, ui::PANEL_LIGHT);
        ui.rect_lines(box_r, ui::BORDER);
        let clears = self.profile.count(&crate::profile::key::clears(d.id));
        let c = fill(s.pick_clears, &[&clears]);
        ui.text(&c, box_r.x + 4.0, box_r.y + 3.0, FONT_PX, ui::TEXT_DIM);
        let desc = (d.pick_text)(s);
        for (k, l) in ui::wrap_n(ui, desc, box_r.w - 8.0 - hang, FONT_PX, 4)
            .iter()
            .enumerate()
        {
            ui.text(
                l,
                box_r.x + 4.0,
                box_r.y + 16.0 + k as f32 * 12.0,
                FONT_PX,
                ui::TEXT,
            );
        }
        let hint = super::vfill(hint, &[Verb::Confirm, Verb::Back]);
        ui.hint_strip(&hint, panel, 300.0);
    }
}
