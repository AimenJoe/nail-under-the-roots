//! 저장 슬롯(docs/decisions/0078): 기록(프로필)을 셋까지 따로 둔다.
//! 타이틀 "시작하기" → 슬롯 고르기(빈 슬롯은 시작, 기록이 있으면 두 번 눌러 덮어쓰기),
//! "이어하기"(기록이 있을 때만) → 기록이 있는 슬롯 고르기(이어하기 · 두 번 눌러 지우기).

use macroquad::prelude::*;

use super::{App, Hit, Scene};
use crate::i18n::{self, fill, Strings};
use crate::input::{Actions, Verb};
use crate::profile::{self, Profile, SLOTS};
use crate::suspend::RunSave;
use crate::ui::{self, Ui, FONT_PX};

/// 단추가 내려앉아 있는 시간(초, 단추감 0157). 이 동안은 입력을 받지 않고, 끝나면 그 일을 한다.
const SLOT_PRESS: f64 = 0.12;

/// 이어하기에 쓰는 원본은 단추를 눌렀을 때 다시 읽고, 그리는 데에는 자리만 기억한다.
#[derive(Clone, Copy)]
pub(super) enum RunSummary {
    Camp(u32),
    Outing(u32),
}

impl RunSummary {
    fn of(r: &RunSave) -> Self {
        r.outing
            .map_or(Self::Camp(r.stage), |(region, ..)| Self::Outing(region))
    }

    fn text(self, s: &Strings, runs: u32) -> Option<String> {
        match self {
            Self::Camp(stage) => Some(fill(s.slot_resting, &[&stage, &runs])),
            Self::Outing(region) => crate::atlas::region_name(region as usize)
                .map(|name| fill(s.slot_outing, &[&name(s), &runs])),
        }
    }
}

impl App {
    /// 슬롯마다 비었나(타이틀 줄 고르기). 지금 슬롯은 메모리의 기록, 나머지는 읽어 둔 것.
    pub(super) fn slot_filled(&self, i: usize) -> bool {
        if i == profile::slot() {
            !self.profile.is_empty()
        } else {
            self.slot_cache.get(i).is_some_and(|p| !p.is_empty())
        }
    }

    pub(super) fn refresh_slots(&mut self) {
        self.slot_cache = (0..SLOTS).map(profile::load_slot).collect();
        self.slot_run_cache = std::array::from_fn(|i| {
            if !self.slot_filled(i) {
                return None;
            }
            self.slot_run(i).as_ref().map(RunSummary::of)
        });
    }

    /// `load`: 이어하기로 열었나(false = 시작하기).
    pub(super) fn open_slots(&mut self, load: bool) {
        // 지금 기록을 먼저 써 둬야 창의 요약이 맞는다.
        self.write_profile();
        self.refresh_slots();
        let cur = profile::slot();
        self.slots_load = load;
        // 이어하기는 지금(없으면 첫) 기록 있는 슬롯, 시작하기는 첫 빈 슬롯(없으면 지금 슬롯)에서 시작한다.
        self.slots_cursor = if load {
            if self.slot_filled(cur) {
                cur
            } else {
                (0..SLOTS).find(|&i| self.slot_filled(i)).unwrap_or(cur)
            }
        } else {
            (0..SLOTS).find(|&i| !self.slot_filled(i)).unwrap_or(cur)
        };
        self.slots_col = 0;
        self.slots_armed = None;
        self.scene = Scene::Slots;
    }

    /// 슬롯 `i`의 기록으로 이어한다(튜토리얼을 마쳤으면 마을).
    fn continue_slot(&mut self, i: usize) {
        let run = self.slot_run(i);
        profile::set_slot(i);
        self.profile = profile::load_slot(i);
        self.apply_assist();
        // 쉼터에서 쉬던 런이 있으면 그 쉼터로(0080), 없으면 마을(튜토리얼 전이면 오프닝).
        match run {
            Some(r) => self.resume_run(r),
            None => self.begin_run(),
        }
    }

    /// 슬롯 `i`를 비우고 처음부터(오프닝).
    fn new_in_slot(&mut self, i: usize) {
        profile::save_run(i, None);
        profile::set_slot(i);
        self.profile = Profile::default();
        self.write_profile();
        self.refresh_slots();
        self.apply_assist();
        self.begin_run();
    }

    fn erase_slot(&mut self, i: usize) {
        let empty = Profile::default();
        if i == profile::slot() {
            self.profile = empty.clone();
            self.apply_assist();
        }
        profile::save_slot(i, &empty);
        profile::save_run(i, None);
        self.refresh_slots();
        self.sfx.play(crate::sfx::Id::Hurt);
    }

    /// 한 줄의 단추: (글, 탭 칸, 단추 번호). 이어하기 창의 빈 슬롯은 단추가 없다.
    fn slot_buttons(&self, i: usize) -> Vec<(&'static str, Hit, usize)> {
        let s = i18n::s();
        let armed = self.slots_armed == Some(i);
        let filled = self.slot_filled(i);
        match (self.slots_load, filled) {
            (true, true) => vec![
                (s.title_continue, Hit::SlotPlay(i), 0),
                (
                    if armed {
                        s.slot_erase_again
                    } else {
                        s.slot_erase
                    },
                    Hit::SlotErase(i),
                    1,
                ),
            ],
            (true, false) => Vec::new(),
            (false, false) => vec![(s.title_start, Hit::SlotPlay(i), 0)],
            (false, true) => vec![(
                if armed {
                    s.slot_erase_again
                } else {
                    s.slot_overwrite
                },
                Hit::SlotPlay(i),
                0,
            )],
        }
    }

    /// 위아래로 다음 슬롯. 이어하기 창은 기록 있는 슬롯만 지난다.
    fn step_slot(&self, down: bool) -> usize {
        let mut i = self.slots_cursor;
        for _ in 0..SLOTS {
            i = if down {
                (i + 1) % SLOTS
            } else {
                (i + SLOTS - 1) % SLOTS
            };
            if !self.slots_load || self.slot_filled(i) {
                return i;
            }
        }
        self.slots_cursor
    }

    pub(super) fn update_slots(&mut self, a: &Actions, tap_hit: Option<Hit>) {
        if a.up || a.down {
            self.slots_cursor = self.step_slot(a.down);
            self.slots_col = 0;
            self.slots_armed = None;
        }
        let n = self.slot_buttons(self.slots_cursor).len();
        if (a.left || a.right) && n > 1 {
            self.slots_col = 1 - self.slots_col;
            self.slots_armed = None;
        }
        let mut go = a.confirm;
        let tapped = match tap_hit {
            Some(Hit::SlotPlay(i)) => Some((i, 0)),
            Some(Hit::SlotErase(i)) => Some((i, 1)),
            _ => None,
        };
        if let Some((i, col)) = tapped {
            if self.slots_cursor != i || self.slots_col != col {
                self.slots_armed = None;
            }
            self.slots_cursor = i;
            self.slots_col = col;
            go = true;
        }
        // 단추감(0157): 누르면 먼저 단추가 내려앉고(SLOT_PRESS초), 그 뒤에 한다.
        if let Some((i, col, t0)) = self.slots_press {
            if get_time() - t0 < SLOT_PRESS {
                return;
            }
            self.slots_press = None;
            self.slots_cursor = i;
            self.slots_col = col;
            self.slot_action(i);
            return;
        }
        if go {
            self.slots_press = Some((self.slots_cursor, self.slots_col, get_time()));
            return;
        }
        if a.cancel || matches!(tap_hit, Some(Hit::Close)) {
            self.scene = Scene::Title;
        }
    }

    /// 고른 슬롯의 단추가 하는 일(이어하기·새로 시작·지우기·덮어쓰기. 지우기·덮어쓰기는 두 번).
    fn slot_action(&mut self, i: usize) {
        {
            let filled = self.slot_filled(i);
            match (self.slots_load, filled, self.slots_col) {
                (true, true, 0) => self.continue_slot(i),
                (false, false, _) => self.new_in_slot(i),
                // 지우기·덮어쓰기는 두 번 눌러야 한다.
                (true, true, _) | (false, true, _) if self.slots_armed != Some(i) => {
                    self.slots_armed = Some(i);
                }
                (true, true, _) => {
                    self.slots_armed = None;
                    self.slots_col = 0;
                    self.erase_slot(i);
                    // 이어할 슬롯이 없어지면 타이틀로(이어하기 줄도 사라진다).
                    match (0..SLOTS).find(|&k| self.slot_filled(k)) {
                        Some(k) => self.slots_cursor = k,
                        None => self.scene = Scene::Title,
                    }
                }
                (false, true, _) => {
                    self.slots_armed = None;
                    self.new_in_slot(i);
                }
                _ => {}
            }
        }
    }

    pub(super) fn draw_slots(&mut self, ui: &Ui) {
        let s = i18n::s();
        let panel = Rect::new(28.0, 14.0, 264.0, 144.0);
        let title = if self.slots_load {
            s.title_continue
        } else {
            s.title_new
        };
        ui.panel(panel, Some(title));
        let current = profile::slot();
        for i in 0..SLOTS {
            let r = Rect::new(
                panel.x + 6.0,
                panel.y + 22.0 + i as f32 * 38.0,
                panel.w - 12.0,
                34.0,
            );
            let on = self.slots_cursor == i;
            let filled = self.slot_filled(i);
            // 이어하기 창의 빈 슬롯은 고를 수 없다: 흐리게.
            let usable = filled || !self.slots_load;
            ui.rect(r, if on { ui::PANEL_LIGHT } else { ui::PANEL });
            ui.rect_lines(r, if on { ui::ACCENT } else { ui::BORDER });
            let name = fill(s.slot_name, &[&(i + 1)]);
            let name_c = if !usable {
                ui::TEXT_DIM
            } else if i == current && filled {
                ui::ACCENT
            } else {
                ui::TEXT
            };
            ui.text(&name, r.x + 6.0, r.y + 3.0, FONT_PX, name_c);
            let summary = if filled {
                let p = if i == current {
                    &self.profile
                } else {
                    &self.slot_cache[i]
                };
                self.slot_run_cache[i]
                    .and_then(|r| r.text(s, p.count(crate::profile::key::RUNS)))
                    .unwrap_or_else(|| slot_summary(p))
            } else {
                s.slot_empty.to_string()
            };
            // 단추는 첫 줄 오른쪽, 요약은 둘째 줄 전체 폭(요약이 잘리지 않게).
            let line = ui.fit(&summary, r.w - 12.0, FONT_PX);
            ui.text(&line, r.x + 6.0, r.y + 19.0, FONT_PX, ui::TEXT_DIM);
            let bw = 74.0;
            let buttons = self.slot_buttons(i);
            let n = buttons.len() as f32;
            for (k, (label, hit, col)) in buttons.into_iter().enumerate() {
                let b = Rect::new(r.right() - (n - k as f32) * (bw + 4.0), r.y + 2.0, bw, 15.0);
                let sel = on && self.slots_col == col;
                let warn = self.slots_armed == Some(i) && (col == 1 || filled && !self.slots_load);
                let edge = if warn {
                    Color::new(0.95, 0.45, 0.40, 1.0)
                } else if sel {
                    ui::ACCENT
                } else {
                    ui::BORDER
                };
                let pressed = self
                    .slots_press
                    .is_some_and(|(pi, pc, _)| pi == i && pc == col);
                ui.button(b, label, sel, edge, pressed);
                self.hits
                    .push((Rect::new(b.x, b.y - 2.0, b.w, b.h + 4.0), hit));
            }
        }
        self.close_button(ui, panel);
        // 시작하기 창은 슬롯마다 단추가 하나라 좌우 안내가 없다.
        let hint = if self.slots_load {
            super::device_hint(
                s.slots_hint,
                s.title_controls_touch,
                &[Verb::Pick, Verb::Change, Verb::Confirm, Verb::Back],
            )
        } else {
            super::device_hint(
                s.title_controls,
                s.title_controls_touch,
                &[Verb::Pick, Verb::Confirm, Verb::Back],
            )
        };
        let hint = ui.fit(&hint, 312.0, FONT_PX);
        ui.text_center(&hint, 160.0, 162.0, FONT_PX, ui::TEXT_DIM);
    }
}

/// 슬롯 요약 한 줄: 가장 멀리 간 쉼터 · 끝까지 간 수(두 캐릭터 합) · 내려간 수.
fn slot_summary(p: &Profile) -> String {
    use crate::profile::key;
    let s = i18n::s();
    let deepest = p.count(key::DEEPEST);
    if deepest == 0 {
        return fill(s.slot_summary_start, &[&p.count(key::RUNS)]);
    }
    let clears: u32 = crate::characters::ALL
        .iter()
        .map(|d| p.count(&key::clears(d.id)))
        .sum();
    fill(s.slot_summary, &[&deepest, &clears, &p.count(key::RUNS)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continue_summary_distinguishes_camp_outing_and_unknown_regions() {
        let s = i18n::Lang::Ko.strings();
        let r = RunSave {
            stage: 2,
            ..RunSave::default()
        };
        assert_eq!(
            RunSummary::of(&r).text(s, 3).as_deref(),
            Some("쉼터 2에서 쉬는 중 · 모험 3번")
        );
        for (region, site) in [
            (crate::wild::TRAILHEAD, crate::atlas::HEAD),
            (crate::wild::FERRY, crate::atlas::WATER),
            (crate::wild::CANOPY_ROOT, crate::atlas::CANOPY),
            (crate::wild::GARDEN, crate::atlas::GARDEN),
        ] {
            let r = RunSave {
                outing: Some((region as u32, 12, 34)),
                ..r.clone()
            };
            for lang in i18n::Lang::ALL {
                let s = lang.strings();
                let name = (crate::atlas::SITES[site].name)(s);
                let text = RunSummary::of(&r).text(s, 3).unwrap();
                assert!(text.contains(name) && text.contains('3'));
                assert_ne!(Some(text), RunSummary::Camp(r.stage).text(s, 3));
            }
        }
        assert!(RunSummary::Outing(u32::MAX).text(s, 3).is_none());
    }
}
