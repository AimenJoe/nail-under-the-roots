//! 일시정지 지도 탭(0316): **층 표** `MAP_LAYERS` — 이곳(굴이면 지형 지도 0322, 그 밖은 지도 전체) · 이번 길(길 지도).
//! 위아래로 층을 바꾼다(좌우는 탭 넘기기 그대로). 새 층 = 표 한 줄 + 그리는 함수 하나 — 2장은 지역·여행 지도를 여기 더한다
//! (docs/chapter-2/systems.md S2·S8).

use super::*;
use crate::dungeon::{Bounty, Known, Mark, RoomKind};
use crate::render::minimap;

/// 지도 탭의 층 하나.
pub(super) struct MapLayer {
    pub name: Tr,
    /// 지금 볼 수 있나(없는 층은 목록에 나오지 않는다).
    pub open: fn(&World) -> bool,
    pub draw: fn(&mut App, &Ui, Rect),
}

/// 층 "들판 지도"의 번호(둘러보기가 있는 층).
const ATLAS_LAYER: usize = 2;

pub(super) const MAP_LAYERS: &[MapLayer] = &[
    MapLayer {
        name: |s| s.map_layer_here,
        open: |_| true,
        draw: |app, ui, r| app.draw_map_here(ui, r),
    },
    // 이번 길: 쉼터를 지난 런에만 길 지도가 있다.
    MapLayer {
        name: |s| s.map_layer_road,
        open: |w| w.adv.route.is_some(),
        draw: |app, ui, r| app.draw_map_road(ui, r),
    },
    // 들판 지도(포포가 그린 손 지도, 0332): 2장 들판·들판의 굴, 그리고 뿌리 문이 열린 마을에서 — 읽기만, 걷기는 지도 돌에서
    // (사장 2026-12-09 "일시정지 메뉴의 지도에서는 포포의 지도를 볼수없는게 이상함").
    MapLayer {
        name: |s| s.map_layer_atlas,
        open: |w| w.adv.region.is_some() || w.adv.village.as_ref().is_some_and(|v| v.root_door),
        draw: |app, ui, r| app.draw_map_atlas(ui, r),
    },
];

/// 지금 열린 층의 번호(표 순서).
pub(super) fn open_layers(w: &World) -> Vec<usize> {
    (0..MAP_LAYERS.len())
        .filter(|&i| (MAP_LAYERS[i].open)(w))
        .collect()
}

/// 층 옮기기: 열린 층 가운데서 `d`만큼(끝에서 멈춘다). 보던 층이 닫혔으면 첫 층.
pub(super) fn step_layer(open: &[usize], at: usize, d: i32) -> usize {
    let Some(k) = open.iter().position(|&i| i == at) else {
        return open.first().copied().unwrap_or(0);
    };
    open[(k as i32 + d).clamp(0, open.len() as i32 - 1) as usize]
}

/// 층 목록의 폭(층이 둘 넘게 열렸을 때만 그린다).
const LIST_W: f32 = 66.0;
/// 범례 한 줄 높이.
const LEGEND_ROW: f32 = FONT_PX + 1.0;

/// 굴 지도의 범례 줄: 본보기 칸 + 이름. 지금 지도에 나온 것만(지금 방·안 가 본 방은 늘).
fn legend(marks: &[Mark]) -> Vec<(Mark, Tr)> {
    let sample = |known, kind, bounty| Mark {
        at: (0, 0),
        known,
        kind,
        bounty,
        doors: [false; 4],
        gates: crate::dungeon::MID_GATES,
        hall: crate::dungeon::Hall::NONE,
    };
    let has_kind = |k: RoomKind| marks.iter().any(|m| m.kind == Some(k));
    let reward = marks.iter().find_map(|m| m.bounty.filter(|b| !b.1));
    let long = marks.iter().find_map(|m| m.bounty.filter(|b| b.1));
    let mut v: Vec<(Mark, Tr)> = vec![
        (sample(Known::Here, Some(RoomKind::Combat), None), |s| {
            s.map_here
        }),
        (sample(Known::Glimpsed, None, None), |s| s.map_unseen),
    ];
    if let Some(b) = reward.or(long.map(|(b, _)| (b, false))) {
        v.push((sample(Known::Glimpsed, None, Some((b.0, false))), |s| {
            s.map_reward
        }));
    }
    if long.is_some() {
        v.push((
            sample(Known::Glimpsed, None, Some((Bounty::Berry, true))),
            |s| s.map_long,
        ));
    }
    for (k, name) in [
        (RoomKind::Rest, (|s| s.node_spring) as Tr),
        (RoomKind::Treasure, |s| s.map_chest),
        (RoomKind::Boss, |s| s.map_end),
    ] {
        if has_kind(k) {
            v.push((sample(Known::Visited, Some(k), None), name));
        }
    }
    v
}

/// 범례를 폭 `w` 안에 왼쪽부터 흘려 놓는다: 줄마다 (칸 x, 줄 번호). 줄 수도 함께.
fn flow(widths: &[f32], w: f32) -> (Vec<(f32, usize)>, usize) {
    let (mut x, mut row) = (0.0, 0);
    let mut out = Vec::with_capacity(widths.len());
    for &ew in widths {
        if x > 0.0 && x + ew > w {
            x = 0.0;
            row += 1;
        }
        out.push((x, row));
        x += ew + 8.0;
    }
    (out, row + 1)
}

impl App {
    /// 지도 탭 입력: 위아래 = 층, 층 이름을 눌러도 된다.
    pub(super) fn update_map_tab(&mut self, a: &Actions, tap_hit: Option<Hit>) {
        let open = open_layers(&self.world);
        let d = a.down as i32 - a.up as i32;
        let was = step_layer(&open, self.map_layer, 0);
        self.map_layer = step_layer(&open, self.map_layer, d);
        if let Some(Hit::MapLayer(i)) = tap_hit {
            if open.contains(&i) {
                self.map_layer = i;
            }
        }
        // 들판 지도는 둘러본다(걷지는 않는다): 끌기·휠·오른쪽 스틱 — 걷는 지도와 같은 손짓. 층을 바꾸면 제자리로.
        if self.map_layer != was {
            self.map_look = Vec2::ZERO;
        } else if self.map_layer == ATLAS_LAYER {
            let scale = self.last_ui.0.max(0.01);
            self.map_look += a.pan / scale
                + vec2(0.0, a.wheel as f32 * t::ATLAS_LOOK_WHEEL)
                + a.aim * t::ATLAS_LOOK_SPEED * get_frame_time().min(0.1);
        }
    }

    pub(super) fn draw_map(&mut self, ui: &Ui, c: Rect) {
        let open = open_layers(&self.world);
        let at = step_layer(&open, self.map_layer, 0);
        // 층이 하나뿐이면(들판·마을·실의 꿈) 목록 없이 칸 전체에.
        let body = if open.len() > 1 {
            let names: Vec<&str> = open.iter().map(|&i| tr(MAP_LAYERS[i].name)).collect();
            let cur = open.iter().position(|&i| i == at).unwrap_or(0);
            let rects = ui.menu_list(&names, cur, c.x, c.y, LIST_W);
            for (k, r) in rects.into_iter().enumerate() {
                self.hits.push((r, Hit::MapLayer(open[k])));
            }
            ui.line(
                vec2(c.x + LIST_W + 3.0, c.y),
                vec2(c.x + LIST_W + 3.0, c.bottom() - 2.0),
                ui::BORDER,
            );
            Rect::new(c.x + LIST_W + 8.0, c.y, c.w - LIST_W - 8.0, c.h)
        } else {
            c
        };
        (MAP_LAYERS[at].draw)(self, ui, body);
    }

    /// 층 "이곳": 굴이면 지형 지도(가 본 방의 칸·문 너머 윤곽·보상·지금 화면의 네모, 0315의 모델 + 0322) + 범례, 그 밖은 지금 지도 전체.
    fn draw_map_here(&mut self, ui: &Ui, c: Rect) {
        use crate::adventure::Place;
        let s = i18n::s();
        let biome = tr(self.world.biome.name());
        let title = match self.world.adv.place {
            // 실의 꿈은 빈 아레나에서 싸운다 — 층이 아니라 꿈의 이름을 적는다.
            Place::Arena if self.world.dream => s.dream_title.to_string(),
            Place::Arena => fill(s.map_floor, &[&biome]),
            Place::Field => fill(s.map_field, &[&biome]),
            Place::Wild => self
                .world
                .adv
                .region
                .and_then(crate::atlas::region_name)
                .map_or_else(|| fill(s.map_field, &[&biome]), |name| name(s).to_owned()),
            Place::Camp => fill(s.map_camp, &[&self.world.adv.stage]),
            Place::Village => s.village_name.to_string(),
            Place::Deep => s.node_deepest.to_string(),
            Place::Dungeon => fill(
                s.map_dungeon,
                &[
                    &(self.world.adv.dungeon.as_ref().map_or(0, |d| d.depth) + 1),
                    &biome,
                ],
            ),
        };
        ui.text(&ui.fit(&title, c.w, FONT_PX), c.x, c.y, FONT_PX, ui::ACCENT);
        if self.world.adv.place == Place::Dungeon {
            self.draw_den_chart(ui, Rect::new(c.x, c.y + 16.0, c.w, c.h - 16.0));
            return;
        }
        let area = Rect::new(c.x, c.y + 16.0, c.w, c.h - 32.0);
        self.draw_room_map(ui, area);
        // 아레나(실의 꿈·개발 방)는 방 하나라 풀이가 없다.
        // 라미·토리의 배웅(0472)이 있는 들판이면 풀이 대신 못 본 곳을 알린다.
        let note = match self.world.unseen_spots() {
            _ if self.world.adv.place == Place::Arena => "",
            Some(v) if v.is_empty() => s.map_all_seen,
            Some(_) => s.map_not_seen,
            None => s.map_legend,
        };
        ui.text(
            &ui.fit(note, c.w, FONT_PX),
            c.x,
            area.bottom() + 3.0,
            FONT_PX,
            ui::TEXT_DIM,
        );
    }

    /// 굴의 지형 지도(0322): 범례를 아래에 흘려 놓고 남은 자리에 아는 방들이 다 들어가는 가장 큰 칸으로.
    fn draw_den_chart(&self, ui: &Ui, area: Rect) {
        let Some(d) = &self.world.adv.dungeon else {
            return;
        };
        let marks = d.chart(self.world.adv.current_room);
        let time = get_time() as f32;
        let entries = legend(&marks);
        let sw = minimap::SWATCH.cell;
        let widths: Vec<f32> = entries
            .iter()
            .map(|(_, name)| sw.x + 4.0 + ui.text_w(tr(*name), FONT_PX))
            .collect();
        let (places, rows) = flow(&widths, area.w);
        let legend_h = rows as f32 * LEGEND_ROW;
        let top = area.bottom() - legend_h;
        for ((mark, name), (x, row)) in entries.iter().zip(places) {
            let y = top + row as f32 * LEGEND_ROW;
            minimap::draw_ui(
                ui,
                std::slice::from_ref(mark),
                vec2(area.x + x, y + ((LEGEND_ROW - sw.y) / 2.0).round()),
                minimap::SWATCH,
                time,
            );
            ui.text(tr(*name), area.x + x + sw.x + 4.0, y, FONT_PX, ui::TEXT_DIM);
        }
        let room = Rect::new(area.x, area.y, area.w, top - 4.0 - area.y);
        let lay = minimap::terrain_lay(&marks, room);
        let w = &self.world;
        let view = Rect::new(w.adv.cam.x, w.adv.cam.y, crate::view::w(), crate::view::h());
        minimap::draw_terrain(
            &|r, c| ui.rect(r, c),
            &marks,
            &w.room,
            view,
            w.player.pos,
            lay,
            time,
        );
    }

    /// 층 "이번 길": 길 지도를 읽기만(길 지도 창과 같은 그림) + 지금 있는 칸의 이름.
    fn draw_map_road(&mut self, ui: &Ui, c: Rect) {
        let Some(r) = self.world.adv.route.as_ref() else {
            return;
        };
        let s = i18n::s();
        let title = fill(s.route_title, &[&r.stage]);
        ui.text(&ui.fit(&title, c.w, FONT_PX), c.x, c.y, FONT_PX, ui::ACCENT);
        let area = Rect::new(c.x, c.y + 16.0, c.w, c.h - 32.0);
        stage::draw_route_chart(ui, r, area);
        if let Some(at) = r.at {
            let (name, _) = stage::node_text(Some(r.node(at).kind), r.is_final());
            ui.text(
                &ui.fit(tr(name), c.w, FONT_PX),
                c.x,
                area.bottom() + 3.0,
                FONT_PX,
                ui::TEXT_DIM,
            );
        }
    }

    /// 층 "들판 지도": 걷는 지도의 종이를 제 크기로, 지금 있는 자리(마을이면 길머리)를 가운데에 + 가 본 자리 이름.
    fn draw_map_atlas(&mut self, ui: &Ui, c: Rect) {
        let s = i18n::s();
        ui.text(
            &ui.fit(s.atlas_title, c.w, FONT_PX),
            c.x,
            c.y,
            FONT_PX,
            ui::ACCENT,
        );
        let lore = crate::atlas::Lore::of(&self.profile);
        let here = crate::lore::site_of(self.world.adv.region).unwrap_or(crate::atlas::HEAD);
        let area = Rect::new(c.x, c.y + 14.0, c.w, c.h - 14.0);
        let cam =
            self.renderer
                .draw_atlas_inset(ui, &lore, area, here, self.map_look, get_time() as f32);
        // 종이 끝에 닿은 만큼은 버린다(반대로 밀면 바로 돌아오게) — 걷는 지도와 같이.
        self.map_look = crate::render::atlas::inset_look(area, here, self.map_look);
        for (i, site) in crate::atlas::SITES.iter().enumerate() {
            if lore.know[i] < crate::atlas::Know::Known {
                continue;
            }
            let p = vec2(area.x, area.y) + site.at - cam;
            let y = p.y + crate::render::atlas::NAME_BELOW;
            let name = (site.name)(s);
            let half = ui.text_w(name, FONT_PX) / 2.0;
            if p.x - half < area.x
                || p.x + half > area.right()
                || y < area.y
                || y + FONT_PX > area.bottom()
            {
                continue;
            }
            ui.text_center(name, p.x, y, FONT_PX, Color::new(0.30, 0.22, 0.15, 0.9));
        }
    }

    /// 아레나·필드: 지금 지도 전체를 칸에 맞게 줄여서. 벽·소품·특별한 칸·적·나.
    pub(super) fn draw_room_map(&self, ui: &Ui, area: Rect) {
        use crate::map::Cell;
        let room = &self.world.room;
        let b = room.inner;
        let (bw, bh) = match &room.grid {
            Some(g) => (g.w as f32 * 16.0, g.h as f32 * 16.0),
            None => (t::VIEW_W, t::VIEW_H),
        };
        let k = (area.w / bw).min(area.h / bh);
        let origin = vec2(
            area.x + (area.w - bw * k) / 2.0,
            area.y + (area.h - bh * k) / 2.0,
        );
        let m = |p: Vec2| origin + p * k;
        let wall = Color::new(0.30, 0.22, 0.20, 1.0);
        let floor = Color::new(0.12, 0.09, 0.14, 1.0);
        ui.rect(Rect::new(origin.x, origin.y, bw * k, bh * k), wall);
        match &room.grid {
            Some(g) => {
                let cell = 16.0 * k;
                for y in 0..g.h {
                    for x in 0..g.w {
                        let col = match g.get(x, y) {
                            Cell::Wall => continue,
                            Cell::Save => Color::new(0.45, 0.95, 0.5, 1.0),
                            Cell::Entrance | Cell::Exit => Color::new(0.02, 0.02, 0.02, 1.0),
                            _ => floor,
                        };
                        let p = m(vec2(x as f32 * 16.0, y as f32 * 16.0));
                        ui.rect(Rect::new(p.x, p.y, cell + 0.05, cell + 0.05), col);
                    }
                }
            }
            None => {
                ui.rect(
                    Rect::new(origin.x + b.x * k, origin.y + b.y * k, b.w * k, b.h * k),
                    floor,
                );
            }
        }
        for p in &room.solids {
            if room.grid.is_none() {
                ui.rect(
                    Rect::new(origin.x + p.x * k, origin.y + p.y * k, p.w * k, p.h * k),
                    wall,
                );
            }
        }
        for e in &self.world.enemies {
            let p = m(e.pos);
            ui.rect(
                Rect::new(p.x - 1.0, p.y - 1.0, 2.0, 2.0),
                crate::world::enemy_color(e.kind),
            );
        }
        // 아직 못 본 곳(0472, 배웅): 숨 쉬는 노란 점 — 적의 점(2)보다 크고, 꺼지는 순간에도 어두운 테가 자리를 지킨다.
        let big = (get_time() * 1.5).fract() < 0.6;
        for q in self.world.unseen_spots().unwrap_or_default() {
            let p = m(q);
            ui.rect(Rect::new(p.x - 2.5, p.y - 2.5, 5.0, 5.0), ui::BORDER);
            let r = if big { 1.5 } else { 0.5 };
            ui.rect(Rect::new(p.x - r, p.y - r, r * 2.0, r * 2.0), ui::ACCENT);
        }
        let p = m(self.world.player.pos);
        ui.rect(Rect::new(p.x - 1.5, p.y - 1.5, 3.0, 3.0), WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 층 옮기기(0316): 끝에서 멈추고, 닫힌 층에 있었으면 첫 층으로.
    #[test]
    fn layers_step_within_the_open_ones() {
        assert_eq!(step_layer(&[0, 1], 0, 1), 1);
        assert_eq!(step_layer(&[0, 1], 1, 1), 1);
        assert_eq!(step_layer(&[0, 1], 0, -1), 0);
        assert_eq!(step_layer(&[0], 1, 0), 0, "길 지도가 없는 곳에서는 이곳");
        assert_eq!(step_layer(&[0, 2, 3], 2, 1), 3, "2장: 층이 늘어도 같은 틀");
        // 첫 층("이곳")은 어디서든 열려 있다.
        assert!((MAP_LAYERS[0].open)(&World::field()));
        // 들판 지도는 1장 필드에서는 닫혀 있다.
        assert!(!(MAP_LAYERS[2].open)(&World::field()));
    }

    /// 범례: 지금 방·안 가 본 방은 늘, 나머지는 지도에 나온 것만. 폭이 모자라면 줄을 바꾼다.
    #[test]
    fn legend_lists_only_what_the_chart_shows() {
        let m = |known, kind, bounty| Mark {
            at: (0, 0),
            known,
            kind,
            bounty,
            doors: [false; 4],
            gates: crate::dungeon::MID_GATES,
            hall: crate::dungeon::Hall::NONE,
        };
        let bare = [m(Known::Here, Some(RoomKind::Start), None)];
        assert_eq!(legend(&bare).len(), 2);
        let full = [
            m(Known::Here, Some(RoomKind::Rest), None),
            m(Known::Visited, Some(RoomKind::Treasure), None),
            m(Known::Visited, Some(RoomKind::Boss), None),
            m(Known::Glimpsed, None, Some((Bounty::Seeds, false))),
            m(Known::Glimpsed, None, Some((Bounty::Gift, true))),
        ];
        assert_eq!(legend(&full).len(), 7);
        let (places, rows) = flow(&[60.0, 60.0, 60.0], 130.0);
        assert_eq!(rows, 2);
        assert_eq!(places, vec![(0.0, 0), (68.0, 0), (0.0, 1)]);
    }
}
