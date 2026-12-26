//! 앨범: 본 일러스트 고르기·크게 보기. 일러스트 뒤에 실의 기억 여섯(0273 A), 그 뒤에 이야기 조각(0273 C) —
//! 칸은 그 조각의 그림, 크게 보면 조각 글(이야기 조각은 제목도). 맨 뒤는 이웃 등불 이야기(0304, 이웃 × 셋) —
//! 칸은 그 이웃, 고르면 마을을 배경으로 그 장면을 대화창으로 다시 튼다. 끝 칸은 2장 맺음(E-2c, 0447) — 고르면 마을 저녁부터
//! 다시 틀고 포포가 다시 묻는다(지금 기록으로 짓는다 — 그 뒤 더 들은 모닥불 이야기가 한마디에 들어간다).

use super::*;

pub(super) const ALBUM_COLS: usize = 5;
/// 앨범에 한 번에 보이는 줄. 그림이 더 많으면 굴린다(0085).
pub(super) const ALBUM_ROWS: usize = 2;
/// 등불 이야기 칸: 이웃 × 셋.
const LAMP_ITEMS: usize = crate::lanterns::ALL.len() * 3;
/// 2장 사람들의 등불 이야기 칸(0472): 사람 × 둘.
const ROAD_ITEMS: usize = crate::road_lamps::COUNT * crate::road_lamps::STAGES;

/// 앨범 칸 하나(0273): 그림, 본·받은 적 있나, 무슨 칸인가.
struct AlbumItem {
    /// 칸 그림(등불 이야기는 없다 — 이웃을 그린다).
    illust: Option<crate::illust::Illust>,
    seen: bool,
    kind: AlbumKind,
}

#[derive(Clone, Copy)]
enum AlbumKind {
    Illust,
    /// 실의 기억(글).
    Memory(Tr),
    /// 이야기 조각(제목, 글).
    Tale(Tr, Tr),
    /// 이웃 등불 이야기(이웃 번호, 단계).
    Lamp(usize, usize),
    /// 2장 사람의 등불 이야기(0472 — `road_lamps::ALL` 번호, 단계).
    Road(usize, usize),
    /// 2장 맺음(E-1b·E-2, 0447): 다시 틀면 다시 묻는다.
    Ending,
}

impl App {
    pub(super) fn album_seen(&self, il: crate::illust::Illust) -> bool {
        self.profile
            .flag(&crate::profile::key::illust(il.spec().file))
    }

    /// 앨범 칸 i: 일러스트 → 실의 기억 → 이야기 조각.
    fn album_item(&self, i: usize) -> AlbumItem {
        use crate::illust::Illust;
        let mems = crate::world::MEMORIES as usize;
        if i < Illust::ALL.len() {
            let il = Illust::ALL[i];
            return AlbumItem {
                illust: Some(il),
                seen: self.album_seen(il),
                kind: AlbumKind::Illust,
            };
        }
        let k = i - Illust::ALL.len();
        if k < mems {
            let n = k as u8 + 1;
            let m = crate::memories::get(n);
            return AlbumItem {
                illust: Some(m.illust),
                seen: crate::memories::seen(&self.profile, n),
                kind: AlbumKind::Memory(m.text),
            };
        }
        let t = k - mems;
        if t < crate::tales::ALL.len() {
            let tale = &crate::tales::ALL[t];
            return AlbumItem {
                illust: Some(tale.illust),
                seen: crate::tales::owned(&self.profile, t),
                kind: AlbumKind::Tale(tale.title, tale.text),
            };
        }
        let l = t - crate::tales::ALL.len();
        let r = l.wrapping_sub(LAMP_ITEMS);
        if r < ROAD_ITEMS {
            let (who, stage) = (r / crate::road_lamps::STAGES, r % crate::road_lamps::STAGES);
            return AlbumItem {
                illust: None,
                seen: crate::road_lamps::level(&self.profile, who) as usize > stage,
                kind: AlbumKind::Road(who, stage),
            };
        }
        if l >= LAMP_ITEMS {
            return AlbumItem {
                illust: Some(Illust::BeyondBridge),
                seen: crate::endings::answers_seen(&self.profile) > 0,
                kind: AlbumKind::Ending,
            };
        }
        let (who, stage) = (l / 3, l % 3);
        AlbumItem {
            illust: None,
            seen: crate::lanterns::level(&self.profile, who) > stage,
            kind: AlbumKind::Lamp(who, stage),
        }
    }

    fn album_len() -> usize {
        crate::illust::Illust::ALL.len()
            + crate::world::MEMORIES as usize
            + crate::tales::ALL.len()
            + LAMP_ITEMS
            + ROAD_ITEMS
            + 1
    }

    /// 들은 등불 이야기를 다시 튼다: 마을(이웃 모두 제자리, Naïl로 걷는 모습)을 배경으로, 끝나면 앨범으로.
    /// 타이틀 위라 월드는 비어 있다 — 이어하기는 기록에서 되살리니 바꿔도 된다(대화 검수와 같게).
    fn replay_lamp(&mut self, who: usize, stage: usize) {
        use crate::lanterns::{lines, ALL};
        // 이웃 모두 제자리: Naïl로 걷는 마을.
        self.world = World::village(crate::village::State::of(&self.profile, Character::Mole));
        self.tally = Tally::of(&self.world);
        self.cutscene = Some(cutscene::lamp_scene(
            &self.world,
            tr(ALL[who].name),
            ALL[who].scenes[stage].title,
            &lines(who, stage),
        ));
        self.after_cutscene = AfterCut::Album;
        self.scene = Scene::Cutscene;
    }

    /// 2장 사람의 등불 이야기를 다시 튼다(0472): 그 사람이 사는 들판을 배경으로, 지금 기록의 모습 그대로.
    fn replay_road_lamp(&mut self, who: usize, stage: usize) {
        use crate::road_lamps::{lines, ALL};
        let (region, at) = ALL[who].stage;
        self.world = World::wild(region, Some(at));
        self.world.adv.lore = crate::lore::Lore::of(&self.profile);
        self.world.apply_facts();
        self.tally = Tally::of(&self.world);
        self.cutscene = Some(cutscene::lamp_scene(
            &self.world,
            tr(ALL[who].name),
            ALL[who].scenes[stage].title,
            &lines(who, stage),
        ));
        self.after_cutscene = AfterCut::Album;
        self.scene = Scene::Cutscene;
    }

    /// 2장 맺음을 다시 튼다(0447): 마을 저녁 모닥불부터 큰 나무 밑 포포의 물음까지 — 지금 기록의 조각으로, 고르면 답을 다시
    /// 적는다(`App::answered` — `home`은 이미 끝나 있어 답과 본 답 깃발만). 등불 이야기처럼 Naïl로 걷는 마을을 배경으로.
    fn replay_ending(&mut self) {
        self.world = World::village(crate::village::State::of(&self.profile, Character::Mole));
        self.tally = Tally::of(&self.world);
        self.cutscene = Some(cutscene::beyond_home_fire(
            &self.world,
            &crate::endings::Epilogue::of(&self.profile),
        ));
        self.after_cutscene = AfterCut::Album;
        self.scene = Scene::Cutscene;
    }

    /// 크게 볼 수 있는 칸인가: 본 그림 칸(등불 이야기는 크게 보지 않고 다시 튼다).
    fn album_viewable(&self, i: usize) -> bool {
        let item = self.album_item(i);
        item.seen
            && !matches!(
                item.kind,
                AlbumKind::Lamp(..) | AlbumKind::Road(..) | AlbumKind::Ending
            )
    }

    /// 앨범: 5×2 칸에서 고르고, 본 그림은 크게(패닝·입자 그대로). 크게 보는 동안 좌우(위아래)로 본 그림을 넘기고(4차 QA),
    /// 뒤로·확인으로 닫는다. 터치는 화면 양옆이 넘기기, 가운데가 닫기.
    pub(super) fn update_album(&mut self, a: &Actions, tap_hit: Option<Hit>, dt: f32) {
        if self.album_view.is_some() {
            let side = a.tap.map(|p| album_tap_side(p.x));
            let flip = if a.left || a.up || side == Some(Some(false)) {
                Some(false)
            } else if a.right || a.down || side == Some(Some(true)) {
                Some(true)
            } else {
                None
            };
            if let Some(fwd) = flip {
                let next = album_next_viewable(Self::album_len(), self.album_cursor, fwd, |i| {
                    self.album_viewable(i)
                });
                if next != self.album_cursor {
                    self.album_cursor = next;
                    self.album_view = Some(0.0);
                }
            } else if a.confirm || a.cancel || side == Some(None) {
                self.album_view = None;
            } else if let Some(t) = self.album_view.as_mut() {
                *t += dt;
            }
            return;
        }
        let n = Self::album_len();
        let c = self.album_cursor;
        if a.left {
            self.album_cursor = (c + n - 1) % n;
        }
        if a.right {
            self.album_cursor = (c + 1) % n;
        }
        // 위아래 = 한 줄. 끝에서 넘어가면 반대쪽 끝 줄의 같은 칸(없으면 그 줄 마지막 칸).
        let rows = n.div_ceil(ALBUM_COLS);
        let step_row = |c: usize, down: bool| {
            let (row, col) = (c / ALBUM_COLS, c % ALBUM_COLS);
            let row = if down {
                (row + 1) % rows
            } else {
                (row + rows - 1) % rows
            };
            (row * ALBUM_COLS + col).min(n - 1)
        };
        if a.up {
            self.album_cursor = step_row(c, false);
        }
        if a.down {
            self.album_cursor = step_row(c, true);
        }
        // 끌기·휠·▲▼(0199, ▲▼는 4차 QA부터 `Hit::Scroll` — 고른 칸만 옮기지 않고 창을 굴린다):
        // 줄 창을 굴리고 고른 칸을 같은 열의 보이는 줄로.
        let mut row = self.album_cursor / ALBUM_COLS;
        if self.album_rows.scroll(self.scroll_in, &mut row, rows) {
            self.album_cursor = (row * ALBUM_COLS + self.album_cursor % ALBUM_COLS).min(n - 1);
        }
        let chosen = if a.confirm {
            Some(self.album_cursor)
        } else if let Some(Hit::AlbumItem(i)) = tap_hit {
            self.album_cursor = i;
            Some(i)
        } else {
            None
        };
        if let Some(i) = chosen {
            let item = self.album_item(i);
            match item.kind {
                AlbumKind::Lamp(who, stage) if item.seen => self.replay_lamp(who, stage),
                AlbumKind::Road(who, stage) if item.seen => self.replay_road_lamp(who, stage),
                AlbumKind::Ending if item.seen => self.replay_ending(),
                _ if item.seen => self.album_view = Some(0.0),
                _ => {}
            }
        }
        if a.cancel || matches!(tap_hit, Some(Hit::Close)) {
            self.scene = Scene::Title;
        }
    }

    pub(super) fn draw_album(&mut self, ui: &Ui) {
        let s = i18n::s();
        if let Some(t) = self.album_view {
            let item = self.album_item(self.album_cursor);
            if let Some(il) = item.illust {
                self.renderer.draw_illust(ui, il, t);
            }
            // 실의 기억·이야기 조각은 그림 아래에 글(컷씬의 내레이션처럼 어두운 띠 위에). 이야기 조각은 제목이 한 줄 위에.
            let (title, text) = match item.kind {
                AlbumKind::Illust
                | AlbumKind::Lamp(..)
                | AlbumKind::Road(..)
                | AlbumKind::Ending => (None, None),
                AlbumKind::Memory(text) => (None, Some(text)),
                AlbumKind::Tale(title, text) => (Some(title), Some(text)),
            };
            if let Some(text) = text {
                let lines = ui::wrap(ui, tr(text), 280.0, FONT_PX);
                let heads = title.is_some() as usize;
                let top = 150.0 - (lines.len() + heads) as f32 * 13.0;
                ui.rect(
                    Rect::new(0.0, top - 6.0, t::VIEW_W, t::VIEW_H - top + 6.0),
                    Color::new(0.03, 0.02, 0.05, 0.66),
                );
                let ui = &ui.with_outline();
                if let Some(title) = title {
                    let head = ui.fit(tr(title), 280.0, FONT_PX);
                    ui.text_center(&head, 160.0, top, FONT_PX, ui::ACCENT);
                }
                for (k, l) in lines.iter().enumerate() {
                    ui.text_center(
                        l,
                        160.0,
                        top + (k + heads) as f32 * 13.0,
                        FONT_PX,
                        Color::new(0.94, 0.90, 0.82, 1.0),
                    );
                }
            }
            let hint = device_hint(
                s.album_close,
                s.album_close_touch,
                &[Verb::Back, Verb::Change],
            );
            let hint = ui.fit(&hint, 312.0, FONT_PX);
            ui.text_center(&hint, 160.0, 166.0, FONT_PX, ui::TEXT_DIM);
            return;
        }
        let panel = Rect::new(16.0, 8.0, 288.0, 150.0);
        ui.panel(panel, Some(s.title_album));
        // 5칸 × 보이는 두 줄(0085). 그림이 늘면 고른 칸이 보이게 줄을 굴린다. 칸은 16:9.
        let (cw, ch, gap) = (52.0, 30.0, 5.0);
        let x0 = panel.x + (panel.w - ALBUM_COLS as f32 * cw - (ALBUM_COLS - 1) as f32 * gap) / 2.0;
        let y0 = panel.y + 38.0;
        let n = Self::album_len();
        let rows = n.div_ceil(ALBUM_COLS);
        let row = self.album_cursor / ALBUM_COLS;
        let top = self
            .album_rows
            .window(row, rows, ALBUM_ROWS, ch + gap + 10.0);
        let seen = (0..n).filter(|i| self.album_item(*i).seen).count();
        for i in 0..n {
            let item = self.album_item(i);
            let r_row = i / ALBUM_COLS;
            if r_row < top || r_row >= top + ALBUM_ROWS {
                continue;
            }
            let r = Rect::new(
                x0 + (i % ALBUM_COLS) as f32 * (cw + gap),
                y0 + (r_row - top) as f32 * (ch + gap + 10.0),
                cw,
                ch,
            );
            // 등불 이야기 칸(마을 이웃 · 2장 사람들): 그림, 몇째 이야기, 모두 몇.
            let lamp = match item.kind {
                AlbumKind::Lamp(who, stage) => Some((
                    crate::render::VillagePic::Neighbor(crate::lanterns::ALL[who].who),
                    stage,
                    3,
                )),
                AlbumKind::Road(who, stage) => Some((
                    crate::render::VillagePic::Road(who),
                    stage,
                    crate::road_lamps::STAGES,
                )),
                _ => None,
            };
            if let (true, Some((pic, stage, of))) = (item.seen, lamp) {
                // 등불 이야기: 마을 풀빛 바탕에 그 이웃, 오른쪽 위에 작은 등불, 아래에 몇째 이야기인지 점.
                ui.rect(r, Color::new(0.20, 0.30, 0.18, 1.0));
                self.renderer.draw_village_pic(
                    ui,
                    pic,
                    Rect::new(
                        r.center().x - (r.h - 2.0) / 2.0 - 4.0,
                        r.y + 1.0,
                        r.h - 2.0,
                        r.h - 2.0,
                    ),
                    get_time() as f32,
                    0.8,
                );
                let (lx, ly) = (r.right() - 9.0, r.y + 4.0);
                ui.rect(Rect::new(lx + 2.0, ly - 2.0, 1.0, 2.0), ui::TEXT_DIM);
                ui.rect(
                    Rect::new(lx, ly, 5.0, 4.0),
                    Color::new(0.10, 0.07, 0.09, 1.0),
                );
                ui.rect(
                    Rect::new(lx + 1.0, ly + 1.0, 3.0, 2.0),
                    Color::new(0.55, 0.95, 1.0, 1.0),
                );
                for k in 0..of {
                    let c = if k <= stage { ui::ACCENT } else { ui::BORDER };
                    ui.rect(
                        Rect::new(
                            r.right() - 16.0 + k as f32 * 5.0,
                            r.bottom() - 5.0,
                            3.0,
                            3.0,
                        ),
                        c,
                    );
                }
            } else if item.seen {
                let il = item.illust.expect("그림 칸");
                self.renderer.draw_illust_thumb(ui, il, r);
                // 그림이 일러스트와 겹치니 모서리 표시: 실의 기억은 흰 실, 이야기 조각은 펼친 책.
                match item.kind {
                    AlbumKind::Illust | AlbumKind::Lamp(..) | AlbumKind::Road(..) => {}
                    // 맺음: 아래에 본 답의 점 셋(등불 이야기의 단계 점과 같은 꼴) + 오른쪽 위 꽃씨 하나.
                    AlbumKind::Ending => {
                        let seen = crate::endings::answers_seen(&self.profile);
                        for k in 0..crate::endings::ANSWERS {
                            let c = if k < seen { ui::ACCENT } else { ui::BORDER };
                            ui.rect(
                                Rect::new(
                                    r.right() - 16.0 + f32::from(k) * 5.0,
                                    r.bottom() - 5.0,
                                    3.0,
                                    3.0,
                                ),
                                c,
                            );
                        }
                        let (fx, fy) = (r.right() - 7.0, r.y + 3.0);
                        ui.rect(Rect::new(fx + 1.0, fy, 1.0, 3.0), ui::TEXT);
                        ui.rect(Rect::new(fx, fy + 1.0, 3.0, 1.0), ui::TEXT);
                        ui.rect(
                            Rect::new(fx + 1.0, fy + 3.0, 1.0, 2.0),
                            Color::new(0.62, 0.48, 0.30, 1.0),
                        );
                    }
                    AlbumKind::Memory(_) => {
                        ui.rect(Rect::new(r.right() - 7.0, r.y + 2.0, 5.0, 3.0), ui::TEXT);
                        ui.rect(
                            Rect::new(r.right() - 3.0, r.y + 5.0, 2.0, 1.0),
                            Color::new(0.70, 0.56, 0.86, 1.0),
                        );
                    }
                    AlbumKind::Tale(..) => {
                        let (bx, by) = (r.right() - 9.0, r.y + 2.0);
                        ui.rect(
                            Rect::new(bx, by, 7.0, 5.0),
                            Color::new(0.55, 0.38, 0.28, 1.0),
                        );
                        let page = Color::new(0.93, 0.88, 0.76, 1.0);
                        ui.rect(Rect::new(bx + 1.0, by, 2.0, 4.0), page);
                        ui.rect(Rect::new(bx + 4.0, by, 2.0, 4.0), page);
                    }
                }
            } else {
                ui.rect(r, ui::PANEL_LIGHT);
                ui.text_center("?", r.center().x, r.y + 12.0, FONT_PX, ui::TEXT_DIM);
            }
            let selected = i == self.album_cursor;
            ui.rect_lines(r, if selected { ui::ACCENT } else { ui::BORDER });
            if selected {
                ui.rect_lines(
                    Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
                    ui::ACCENT,
                );
            }
            self.hits.push((r, Hit::AlbumItem(i)));
        }
        // 위·아래에 더 있으면 ▲▼(누르면 한 줄 굴린다). 칸이 패널 폭을 거의 다 써서 가운데 위·아래에 둔다.
        if top > 0 {
            ui.text_center("▲", 160.0, y0 - 12.0, FONT_PX, ui::ACCENT);
            self.hits
                .push((Rect::new(146.0, y0 - 14.0, 28.0, 13.0), Hit::Scroll(-1)));
        }
        if top + ALBUM_ROWS < rows {
            let yb = y0 + ALBUM_ROWS as f32 * (ch + gap + 10.0) - 8.0;
            ui.text_center("▼", 160.0, yb, FONT_PX, ui::ACCENT);
            self.hits
                .push((Rect::new(146.0, yb - 2.0, 28.0, 13.0), Hit::Scroll(1)));
        }
        let count = fill(s.album_count, &[&seen, &n]);
        ui.text(&count, panel.x + 8.0, panel.y + 21.0, FONT_PX, ui::TEXT_DIM);
        let hint = device_hint(
            s.album_hint,
            s.album_hint_touch,
            &[Verb::Confirm, Verb::Change, Verb::Pick, Verb::Back],
        );
        let hint = ui.fit(&hint, panel.w - 8.0, FONT_PX);
        ui.text_center(&hint, 160.0, panel.bottom() + 4.0, FONT_PX, ui::TEXT_DIM);
        self.close_button(ui, panel);
    }
}

/// 크게 보기의 탭(4차 QA): 화면 왼쪽 ¼은 앞 그림(`Some(false)`), 오른쪽 ¼은 다음 그림(`Some(true)`), 가운데는 닫기(`None`).
fn album_tap_side(x: f32) -> Option<bool> {
    if x < t::VIEW_W * 0.25 {
        Some(false)
    } else if x > t::VIEW_W * 0.75 {
        Some(true)
    } else {
        None
    }
}

/// `from`에서 앞뒤로 다음 볼 수 있는 칸(끝에서 돌아간다). 없으면 `from` 그대로.
fn album_next_viewable(
    n: usize,
    from: usize,
    forward: bool,
    viewable: impl Fn(usize) -> bool,
) -> usize {
    (1..n)
        .map(|k| {
            if forward {
                (from + k) % n
            } else {
                (from + n - k) % n
            }
        })
        .find(|&i| viewable(i))
        .unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4차 QA: 터치일 때 `device_hint`는 둘째 글(터치 글)을 채우지 않고 그대로 낸다 — 앨범 안내 둘 다 터치 글에
    /// 채우지 않은 자리표시자("{1} 고르기")가 없어야 한다.
    #[test]
    fn qa4_album_touch_hints_have_no_placeholders() {
        let src = include_str!("album.rs");
        let code = src.split("#[cfg(test)]").next().unwrap_or(src);
        let touch_args: Vec<&str> = code
            .split("device_hint(")
            .skip(1)
            .filter_map(|call| call.split(',').nth(1).map(str::trim))
            .collect();
        assert_eq!(touch_args, ["s.album_close_touch", "s.album_hint_touch"]);
        for lang in crate::i18n::Lang::ALL {
            let s = lang.strings();
            for text in [s.album_hint_touch, s.album_close_touch] {
                assert!(!text.contains('{'), "{lang:?}: {text:?}");
            }
            // 키·패드 글은 동사 넷(보기·좌우·위아래·뒤로), 크게 보기는 둘(뒤로·넘기기)을 다 쓴다.
            for k in ["{0}", "{1}", "{2}", "{3}"] {
                assert!(s.album_hint.contains(k), "{lang:?} album_hint {k}");
            }
            for k in ["{0}", "{1}"] {
                assert!(s.album_close.contains(k), "{lang:?} album_close {k}");
            }
        }
    }

    /// 크게 보기에서 넘기기: 본 그림만 앞뒤로, 끝에서 돌아가고, 볼 것이 하나뿐이면 그대로.
    #[test]
    fn album_view_flips_through_seen_pictures_only() {
        let seen = [false, true, false, true, true, false];
        let v = |i: usize| seen[i];
        assert_eq!(album_next_viewable(6, 1, true, v), 3);
        assert_eq!(album_next_viewable(6, 4, true, v), 1, "끝에서 처음으로");
        assert_eq!(album_next_viewable(6, 1, false, v), 4, "처음에서 끝으로");
        assert_eq!(album_next_viewable(3, 1, true, |i| i == 1), 1, "하나뿐");
        assert_eq!(album_tap_side(10.0), Some(false));
        assert_eq!(album_tap_side(160.0), None);
        assert_eq!(album_tap_side(310.0), Some(true));
    }
}
