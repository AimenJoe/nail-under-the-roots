//! 걷는 지도 장면(T1·P5, `atlas.rs` · 0332): 지역의 나가는 길에서 열리고(`AdvEvent::AtlasOpen`), 지도 위를 걸어 자리에 닿으면
//! 확인으로 들어간다. 뒤로 닫으면 그 지역의 나가는 길 곁으로 돌아온다. 지도의 모습은 기록에서 읽는다(`Lore::of`).
//! 열려 있는 동안 월드는 어두운 전환 한가운데에 멈춰 있다 — 닫거나 들어가면 그 전환이 밝아지며 이어진다.

use super::*;
use crate::atlas::{self, Lore, Walk, SITES};

/// 지도가 열린 동안의 상태.
pub(super) struct AtlasUi {
    walk: Walk,
    lore: Lore,
    acc: f32,
    time: f32,
    /// 아직 들어갈 수 없는 자리에서 확인을 눌렀다: 남은 초.
    later: f32,
}

impl App {
    /// 지도를 `site` 자리에서 연다.
    pub(super) fn open_atlas(&mut self, site: usize) {
        self.atlas = Some(AtlasUi {
            walk: Walk::at(site),
            lore: Lore::of(&self.profile),
            acc: 0.0,
            time: 0.0,
            later: 0.0,
        });
        self.world.freeze();
        self.scene = Scene::Atlas;
    }

    /// 지역의 전망 자리에 섰다(P5): 그 자리를 "봄"으로(이미 더 알면 그대로).
    pub(super) fn atlas_vantage(&mut self, site: usize) {
        let Some(id) = SITES[site].id else {
            return;
        };
        if self
            .profile
            .raise(&atlas::place_key(id), atlas::Know::Seen as u32)
        {
            self.world.juice.toast = Some((|s| s.atlas_seen, 3.0));
            self.sfx.play(crate::sfx::Id::Glowbug);
            self.save_profile();
        }
    }

    pub(super) fn update_atlas(&mut self, a: &Actions, dt: f32) {
        let tapped = a.tap.and_then(|p| self.hit_at(p));
        let Some(ui) = self.atlas.as_mut() else {
            self.scene = Scene::Game;
            return;
        };
        ui.time += dt;
        ui.later = (ui.later - dt).max(0.0);
        ui.acc += dt;
        while ui.acc >= t::TICK_DT {
            ui.acc -= t::TICK_DT;
            ui.walk.step(a.move_dir, t::TICK_DT, &ui.lore);
        }
        if a.cancel || a.menu || tapped == Some(Hit::Close) {
            self.atlas = None;
            self.sfx.play(crate::sfx::Id::UiBack);
            self.scene = Scene::Game;
            return;
        }
        let go = a.confirm || matches!(tapped, Some(Hit::AtlasSite(i)) if ui.walk.near == Some(i));
        let Some(i) = ui.walk.near.filter(|_| go) else {
            return;
        };
        let Some(way) = SITES[i].enter else {
            ui.later = 1.6;
            self.sfx.play(crate::sfx::Id::Deny);
            return;
        };
        // 가 봤다(감): 지금은 그 지역에 들어선 것으로 센다 — 야영 자리가 생기면 첫 야영 자리에 닿을 때로(0332).
        if let Some(id) = SITES[i].id {
            if self
                .profile
                .raise(&atlas::place_key(id), atlas::Know::Known as u32)
            {
                self.save_profile();
            }
        }
        self.atlas = None;
        self.sfx.play(crate::sfx::Id::UiConfirm);
        self.scene = Scene::Game;
        self.world.atlas_enter(way);
    }

    pub(super) fn draw_atlas(&mut self, ui: &Ui) {
        let Some(st) = self.atlas.as_ref() else {
            return;
        };
        let who = self.world.character;
        self.renderer.draw_atlas(
            ui,
            &crate::render::atlas::AtlasView {
                walk: &st.walk,
                lore: &st.lore,
                time: st.time,
                who,
            },
        );
        let s = i18n::s();
        // 제목 쪽지(왼쪽 위)와 닫기(오른쪽 위).
        let title = s.atlas_title;
        let tw = ui.text_w(title, FONT_PX) + 8.0;
        let r = Rect::new(4.0, 4.0, tw, FONT_PX + 4.0);
        ui.rect(r, ui::PANEL);
        ui.rect_lines(r, ui::BORDER);
        ui.text(title, r.x + 4.0, ui::mid_y(r), FONT_PX, ui::TEXT);
        let close = fill(
            s.atlas_close,
            &[&crate::ui::key(input::verb(input::Verb::Back))],
        );
        let cw = ui.text_w(&close, FONT_PX) + 8.0;
        let cr = Rect::new(316.0 - cw, 4.0, cw, FONT_PX + 4.0);
        ui.rect(cr, ui::PANEL);
        ui.rect_lines(cr, ui::BORDER);
        ui.text(&close, cr.x + 4.0, ui::mid_y(cr), FONT_PX, ui::TEXT_DIM);
        self.hits.push((cr, Hit::Close));
        // 닿은 자리: 이름 + 들어가기(또는 아직).
        let cam = st.walk.cam(crate::view::size()).round();
        let margin = crate::view::margin();
        for (i, site) in SITES.iter().enumerate() {
            if !st.lore.drawn(i) {
                continue;
            }
            let p = site.at - cam - margin;
            let near = st.walk.near == Some(i);
            let name = (site.name)(s);
            if !near {
                // 가 본 자리는 이름을 작게 늘 적는다(봄은 이름 없이 윤곽만).
                if st.lore.know[i] >= atlas::Know::Known {
                    ui.text_center(
                        name,
                        p.x,
                        p.y + 10.0,
                        FONT_PX,
                        Color::new(0.30, 0.22, 0.15, 0.9),
                    );
                }
                continue;
            }
            let second = if site.enter.is_none() || st.later > 0.0 {
                s.atlas_later.to_string()
            } else {
                fill(
                    s.atlas_enter,
                    &[&crate::ui::key(input::verb(input::Verb::Confirm))],
                )
            };
            let bw = ui.text_w(name, FONT_PX).max(ui.text_w(&second, FONT_PX)) + 8.0;
            let bh = FONT_PX * 2.0 + 6.0;
            let br = Rect::new(
                (p.x - bw / 2.0).clamp(2.0, 318.0 - bw),
                (p.y - 30.0 - bh).clamp(22.0, 178.0 - bh),
                bw,
                bh,
            );
            ui.rect(br, ui::PANEL);
            ui.rect_lines(br, ui::ACCENT);
            ui.text_center(name, br.center().x, br.y + 2.0, FONT_PX, ui::ACCENT);
            ui.text_center(
                &second,
                br.center().x,
                br.y + 3.0 + FONT_PX,
                FONT_PX,
                ui::TEXT_DIM,
            );
            self.hits.push((br, Hit::AtlasSite(i)));
        }
    }
}
