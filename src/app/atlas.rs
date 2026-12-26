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
    /// 둘러본 만큼 카메라가 걷는 이에게서 비킨 거리(게임 px). 끌기·휠·오른쪽 스틱, 다시 걸으면 0으로 돌아온다.
    look: Vec2,
    /// 이번에 연 동안 한 번이라도 서둘렀나(그러면 서두르기 안내를 거둔다).
    hurried: bool,
}

impl AtlasUi {
    /// 그릴 때의 걷는 이 자리(틱 사이를 이어 — 틱마다 끊겨 보이지 않게)와 카메라.
    fn view(&self) -> (Vec2, Vec2, Vec2) {
        let a = (self.acc / t::TICK_DT).clamp(0.0, 1.0);
        let at = self.walk.prev.lerp(self.walk.pos, a);
        let popo = self.walk.popo_prev.lerp(self.walk.popo, a);
        (at, popo, atlas::cam_at(at, self.look, crate::view::size()))
    }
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
            look: Vec2::ZERO,
            hurried: false,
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
            // 초록 가장자리 마루에서 언덕이 처음 보일 때: 돌아본 큰 나무(프롤로그 P-5, 0336).
            if site == atlas::HILL && self.world.adv.region == Some(crate::wild::VERGE) {
                self.play(crate::cutscene::prologue_ridge(&self.world));
            }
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
            // 서두르기는 확인 버튼을 쥐고 걷는 동안 — 걸음을 멈추면 확인이 다시 "들어가기"다.
            ui.walk.hurry = a.attack_held && a.move_dir.length_squared() > 0.0;
            if ui.walk.hurry {
                ui.hurried = true;
            }
            ui.walk.step(a.move_dir, t::TICK_DT, &ui.lore);
        }
        // 둘러보기: 끈 만큼(화면 논리 px → 게임 px) · 휠 · 오른쪽 스틱. 걷기 시작하면 걷는 이에게로 돌아온다.
        let scale = self.last_ui.0.max(0.01);
        ui.look += a.pan / scale
            + vec2(0.0, a.wheel as f32 * t::ATLAS_LOOK_WHEEL)
            + a.aim * t::ATLAS_LOOK_SPEED * dt;
        if a.move_dir.length_squared() > 0.0 || !ui.walk.route.is_empty() {
            ui.look *= (-t::ATLAS_LOOK_RETURN * dt).exp();
        }
        // 종이 끝에 닿은 만큼은 버린다(반대로 밀면 바로 돌아오게).
        let view = crate::view::size();
        let pos = ui.walk.pos;
        ui.look = atlas::cam_at(pos, ui.look, view) - (pos - view / 2.0);
        if a.cancel || a.menu || tapped == Some(Hit::Close) {
            self.atlas = None;
            self.sfx.play(crate::sfx::Id::UiBack);
            self.scene = Scene::Game;
            return;
        }
        // 터치(0343): 지도의 자리를 짚으면 열린 길을 따라 걸어간다 — 닿아 있는 자리를 짚으면 들어간다.
        // 걸으며 누른 확인은 서두르기다 — 들어가기는 멈춰 서서(지나가다 자리에 빨려 들지 않게).
        let mut go = (a.confirm && a.move_dir.length_squared() == 0.0)
            || matches!(tapped, Some(Hit::AtlasSite(i)) if ui.walk.near == Some(i));
        if let (Some(tap), None) = (a.tap, tapped) {
            let (scale, ox, oy) = self.last_ui;
            let ui_p = vec2((tap.x - ox) / scale, (tap.y - oy) / scale);
            let m = ui_p + ui.view().2 + crate::view::margin();
            let pick = (0..SITES.len())
                .filter(|&i| ui.lore.drawn(i) && ui.lore.reachable(i))
                .filter(|&i| SITES[i].at.distance(m) <= t::ATLAS_TAP_R)
                .min_by(|&x, &y| SITES[x].at.distance(m).total_cmp(&SITES[y].at.distance(m)));
            match pick {
                Some(i) if ui.walk.near == Some(i) => go = true,
                Some(i) if ui.walk.go_to(i, &ui.lore) => self.sfx.play(crate::sfx::Id::UiMove),
                _ => {}
            }
        }
        let Some(i) = ui.walk.near.filter(|_| go) else {
            return;
        };
        // 아직 안 풀린 자리는 Naïl로(0475) — 다른 이는 지도에서 멈춘다.
        let may = crate::walkers::may_walk(self.world.character, i, &self.world.adv.lore);
        let Some(way) = SITES[i].enter.filter(|_| may) else {
            ui.later = 1.6;
            self.sfx.play(crate::sfx::Id::Deny);
            return;
        };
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
        let (at, popo, cam) = st.view();
        self.renderer.draw_atlas(
            ui,
            &crate::render::atlas::AtlasView {
                walk: &st.walk,
                lore: &st.lore,
                time: st.time,
                who,
                at,
                popo,
                cam,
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
        // 아래 안내 한 줄: 터치면 짚어 걷는 법(0343 — 손가락에는 걷는 스틱이 없다), 그 밖은 서두르는 법(한 번 서두르면 거둔다, 0379).
        let hint = if input::device() == input::Device::Touch {
            st.walk.route.is_empty().then(|| s.atlas_tap.to_string())
        } else {
            (!st.hurried).then(|| {
                fill(
                    s.atlas_hurry,
                    &[&crate::ui::key(input::prompt(input::Act::Attack))],
                )
            })
        };
        if let Some(hint) = hint {
            let hint = ui.fit(&hint, 300.0, FONT_PX);
            let w = ui.text_w(&hint, FONT_PX) + 8.0;
            let hr = Rect::new(160.0 - w / 2.0, 176.0 - FONT_PX - 4.0, w, FONT_PX + 4.0);
            ui.rect(hr, ui::PANEL);
            ui.rect_lines(hr, ui::BORDER);
            ui.text(&hint, hr.x + 4.0, ui::mid_y(hr), FONT_PX, ui::TEXT_DIM);
        }
        // 닿은 자리: 이름 + 들어가기(또는 아직).
        let cam = (cam * ui.scale).round() / ui.scale;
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
                        p.y + crate::render::atlas::NAME_BELOW,
                        FONT_PX,
                        Color::new(0.30, 0.22, 0.15, 0.9),
                    );
                }
                continue;
            }
            let second = if site.enter.is_some()
                && !crate::walkers::may_walk(who, i, &self.world.adv.lore)
            {
                s.walk_nail_first.to_string()
            } else if site.enter.is_none() || st.later > 0.0 {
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
