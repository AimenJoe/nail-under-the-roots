//! 큰 나무(0047 → 0246 → 0247): 재주 칸을 깨우고 끼는 창, 그 칸 그림(일시정지 상태 탭도 같이 쓴다),
//! 그리고 기록 → 이번 런의 재주. 칸마다 그림(덤의 종류), 잠긴 칸을 고르면 거기까지 가는 길·값, 목표 칸(0247).

use macroquad::prelude::*;

use super::{App, Hit, Say, Scene};
use crate::characters::Icon;
use crate::equipment::Character;
use crate::i18n::{self, fill, tr, Tr};
use crate::input::{Actions, Verb};
use crate::talents::{tree, TreeView, BRANCH_COUNT};
use crate::ui::{self, Ui, FONT_PX};

impl App {
    /// 그 캐릭터의 큰 나무(기록으로 본 셈, 0248 R28 — 계산은 `talents::TreeView`, 여기는 그리기·입력만).
    fn tree_view(&self, ch: Character) -> TreeView<'_> {
        TreeView {
            p: &self.profile,
            ch,
        }
    }

    /// 기록 → 이번 런에 낄 재주(지금 캐릭터).
    pub(super) fn talents(&self) -> crate::talents::Talents {
        self.tree_view(self.world.character).talents()
    }

    fn node_awake(&self, ch: Character, branch: usize, depth: usize) -> bool {
        self.tree_view(ch).awake(branch, depth)
    }

    fn node_open(&self, ch: Character, branch: usize, depth: usize) -> bool {
        self.tree_view(ch).open(branch, depth)
    }

    fn tree_cells(branch: usize) -> Vec<(usize, usize)> {
        TreeView::cells(branch)
    }

    /// 그 칸의 값과 이름(같은 덤의 둘째부터 II·III)·설명·깨었나.
    fn tree_node(
        &self,
        ch: Character,
        branch: usize,
        depth: usize,
        side: usize,
    ) -> (u32, String, Tr, bool) {
        let n = self.tree_view(ch).node(branch, depth, side);
        let name = match n.rank {
            0 => tr(n.name).to_string(),
            r => format!("{} {}", tr(n.name), ["II", "III", "IV"][(r - 1).min(2)]),
        };
        (n.cost, name, n.desc, n.awake)
    }

    /// 큰 나무에 탭이 있나: 고를 수 있는 캐릭터가 둘 이상이면 Naïl/모모/도토(0142·0195).
    fn tree_tabs(&self) -> bool {
        crate::characters::available(&self.profile).count() > 1
    }

    /// 큰 나무 탭의 캐릭터들(고를 수 있는 것, 표 순서).
    fn tree_chars(&self) -> Vec<Character> {
        crate::characters::available(&self.profile)
            .map(|d| d.id)
            .collect()
    }

    /// 맡긴 반딧불로 지금 깨울 수 있는 재주 칸이 있나(어느 캐릭터든). 나무 밑동 빛·HUD가 본다(0061).
    pub(super) fn tree_affordable(&self) -> bool {
        crate::talents::any_affordable(&self.profile)
    }

    /// 큰 나무의 줄 수(갈래 셋 — 모든 캐릭터 같은 꼴, 0247).
    pub(super) fn tree_rows(&self) -> usize {
        BRANCH_COUNT
    }

    fn tree_width(row: usize) -> usize {
        TreeView::width(row)
    }

    fn tree_cell_awake(&self, ch: Character, row: usize, cell: usize) -> bool {
        self.tree_view(ch).cell_awake(row, cell)
    }

    pub(super) fn tree_path(&self, ch: Character, row: usize, cell: usize) -> (usize, u32) {
        self.tree_view(ch).path(row, cell)
    }

    fn tree_on_path(&self, ch: Character, row: usize, cell: usize, target: (usize, usize)) -> bool {
        self.tree_view(ch).on_path(row, cell, target)
    }

    /// 큰 나무(0047 → 0246 → 0247): 줄 = 갈래 셋(뿌리·가지·잎, 발톱 캐릭터는 독 발톱 줄 하나 더), 좌우 = 깊이(고르기 칸은 두 칸),
    /// 확인 = 깨우기(반딧불, 앞 칸을 깨워야)·고르기 칸은 끼기·빼기. 아직 못 깨우는 칸은 "안 돼" 소리만 — 왜인지(몇 칸·얼마 모자람)는
    /// 아래 상태 줄에 늘 보인다(목표 정하기 0247은 뺐다, 사장 2026-11-23).
    /// 닫기: 뒤로·✕·바깥. 캐릭터 탭은 LB·RB(0142·0195).
    pub(super) fn update_tree(&mut self, a: &Actions, tap_hit: Option<Hit>, dt: f32) {
        use crate::talents::{key_awake, key_pick, Node, KEY_LIGHT};
        if let Some(m) = self.shop_msg.as_mut() {
            m.secs -= dt;
            if m.secs <= 0.0 {
                self.shop_msg = None;
            }
        }
        if self.tree_tabs() {
            let tab = match tap_hit {
                Some(Hit::TreeTab(i)) => Some(i),
                _ if a.tab_prev || a.tab_next => {
                    // 셋 이상(도토, 0195)이면 방향이 있다: LB = 앞, RB = 뒤.
                    let chars = self.tree_chars();
                    let n = chars.len().max(1);
                    let at = chars.iter().position(|c| *c == self.tree_char).unwrap_or(0);
                    Some(if a.tab_prev {
                        (at + n - 1) % n
                    } else {
                        (at + 1) % n
                    })
                }
                _ => None,
            };
            let chars = self.tree_chars();
            let ch = chars[tab.unwrap_or(0).min(chars.len() - 1)];
            if tab.is_some() && ch != self.tree_char {
                self.tree_char = ch;
                self.tree_open = None;
                self.shop_msg = None;
                self.sfx.play(crate::sfx::Id::UiMove);
            }
        }
        let ch = self.tree_char;
        // 펼친 짝에서 뒤로 = 접기만(창은 그대로).
        let fold = a.cancel && self.tree_open.is_some();
        let nav = Actions {
            cancel: a.cancel && !fold,
            ..*a
        };
        let a = &nav;
        let ((mut row, mut cell), _) = self.tree_nav(ch, self.tree_cursor, a, true, self.tree_open);
        let width = Self::tree_width(row);
        let mut act = a.confirm;
        if let Some(Hit::TreeCell(r, c)) = tap_hit {
            (row, cell) = (r, c);
            act = true;
        }
        cell = cell.min(width - 1);
        // 겹친 고르기 짝에서 누르면(확인·터치·클릭) 먼저 펼치기만 한다 — 고르는 것은 펼친 장을 누를 때(사장 2026-12-04 설문).
        if act && self.tree_open != self.pick_pair_of(ch, row, cell) {
            self.tree_open = self.pick_pair_of(ch, row, cell);
            act = self.tree_open.is_none();
        }
        if fold {
            cell = self.fold_pick(ch, row, cell);
        }
        if (row, cell) != self.tree_cursor {
            self.shop_msg = None;
        }
        self.tree_cursor = (row, cell);
        if self.pick_pair_of(ch, row, cell) != self.tree_open {
            self.tree_open = None;
        }
        if act {
            let (depth, side) = Self::tree_cells(row)[cell];
            let (cost, _, _, awake) = self.tree_node(ch, row, depth, side);
            let have = self.profile.count(KEY_LIGHT);
            match tree(ch)[row].1[depth] {
                // 아직 못 깨우는 칸(앞 칸이 잠들었거나 반딧불이 모자란다): 상태 줄이 길과 모자란 값을 보여 준다.
                _ if !awake && (!self.node_open(ch, row, depth) || have < cost) => {
                    self.sfx.play(crate::sfx::Id::Deny);
                }
                Node::Pick(slot) => {
                    let pick = key_pick(ch, slot);
                    if !awake {
                        self.profile.set_count(KEY_LIGHT, have - cost);
                        self.profile.set(&key_awake(ch, slot, side));
                        self.profile.set_count(&pick, side as u32 + 1);
                        self.shop_msg = Some(Say::plain(|s| s.tree_awake, 2.5));
                        self.sfx.play(crate::sfx::Id::Heal);
                    } else if self.profile.count(&pick) == side as u32 + 1 {
                        self.profile.set_count(&pick, 0);
                        self.shop_msg = Some(Say::plain(|s| s.tree_unequip, 2.0));
                    } else {
                        self.profile.set_count(&pick, side as u32 + 1);
                        self.shop_msg = Some(Say::plain(|s| s.tree_equip, 2.0));
                        self.sfx.play(crate::sfx::Id::Emerge);
                    }
                }
                Node::Plus(_) | Node::Sig if awake => {
                    self.shop_msg = Some(Say::plain(|s| s.tree_always, 1.5));
                }
                Node::Plus(_) | Node::Sig => {
                    self.profile.set_count(KEY_LIGHT, have - cost);
                    if let Some(k) = self.tree_view(ch).key(row, depth) {
                        self.profile.set(&k);
                    }
                    self.shop_msg = Some(Say::plain(|s| s.tree_awake, 2.5));
                    self.sfx.play(crate::sfx::Id::Heal);
                }
            }
            self.write_profile();
            // 반딧불을 썼다: 우물 위 반딧불 단계와 밑동 빛이 바로 따라온다(R41 — 전에는 마을에 다시 들어와야 우물이 줄었다).
            self.sync_village();
            if ch == self.world.character {
                let before = self.world.player.stats.max_hp;
                self.world.player.talents = self.talents();
                self.world.refresh_stats();
                let gained = self.world.player.stats.max_hp - before;
                if gained > 0 {
                    self.world.player.heal(gained);
                }
            }
        }
        if a.cancel || matches!(tap_hit, Some(Hit::Close)) {
            self.shop_msg = None;
            self.scene = Scene::Game;
        }
    }

    /// 큰 나무 칸 사이 옮기기(창·일시정지 재주 탭이 같이 쓴다). 위아래는 같은 깊이를 잇고(칸 번호는 갈래마다 다르다),
    /// 좌우는 줄 안에서. `wrap`이면 줄 끝에서 반대 끝으로, 아니면 그대로 두고 "끝에서 밀었다"(true)를 돌려준다.
    /// 고르기 짝은 한 자리(설문 B): 좌우로 들어오면 앞 장(낀 쪽)에, 위아래로 들어오면 펼친 모양대로 가까운 장에,
    /// 짝 안에서 위아래는 두 장 사이를 옮긴다.
    fn tree_nav(
        &self,
        ch: Character,
        cursor: (usize, usize),
        a: &Actions,
        wrap: bool,
        open: Option<(usize, usize)>,
    ) -> ((usize, usize), bool) {
        let rows = self.tree_rows();
        let (mut row, mut cell) = cursor;
        row = row.min(rows - 1);
        cell = cell.min(Self::tree_width(row) - 1);
        let depth_of = |r: usize, c: usize| -> usize {
            let cells = Self::tree_cells(r);
            cells[c.min(cells.len() - 1)].0
        };
        let cell_at_depth = |r: usize, d: usize| -> usize {
            Self::tree_cells(r)
                .iter()
                .position(|(cd, _)| *cd >= d)
                .unwrap_or(0)
        };
        // 짝의 첫 칸 번호(짝이 아니면 None).
        let pair = |r: usize, c: usize| -> Option<usize> {
            let (d, side) = Self::tree_cells(r)[c];
            matches!(tree(ch)[r].1[d], crate::talents::Node::Pick(_)).then(|| c - side)
        };
        let front = |r: usize, c: usize| -> usize {
            match pair(r, c) {
                Some(c0) => {
                    c0 + self
                        .pick_count(ch, r, depth_of(r, c0))
                        .saturating_sub(1)
                        .min(1)
                }
                None => c,
            }
        };
        if a.up || a.down {
            // 짝 안의 위아래는 펼친 짝에서만(겹친 짝은 한 칸처럼 지나간다).
            let side = pair(row, cell)
                .filter(|&c0| open == Some((row, c0)))
                .map(|c0| cell - c0);
            match side {
                Some(0) if a.down => cell += 1,
                Some(1) if a.up => cell -= 1,
                _ => {
                    let d = depth_of(row, cell);
                    row = if a.up {
                        (row + rows - 1) % rows
                    } else {
                        (row + 1) % rows
                    };
                    // 겹친 짝에 들어오면 앞 장(낀 쪽).
                    cell = front(row, cell_at_depth(row, d));
                }
            }
        }
        let width = Self::tree_width(row);
        let mut pushed = false;
        if a.left {
            let first = pair(row, cell).unwrap_or(cell);
            if first == 0 && !wrap {
                pushed = true;
            } else {
                cell = front(row, (first + width - 1) % width);
            }
        }
        if a.right {
            let last = pair(row, cell).map_or(cell, |c0| c0 + 1);
            if last + 1 == width && !wrap {
                pushed = true;
            } else {
                cell = front(row, (last + 1) % width);
            }
        }
        ((row, cell), pushed)
    }

    /// 일시정지 재주 탭(0247): 칸을 옮겨 보기만 한다 — 깨우기·끼기는 마을 큰 나무에서만. `lr`: 이번 입력 전부터 이 탭에 있었다(들어온 프레임의 좌우는 칸을 옮기지 않는다).
    /// 줄 끝에서 좌우로 밀었으면 true(옆 탭으로).
    pub(super) fn update_pause_tree(
        &mut self,
        a: &Actions,
        tap_hit: Option<Hit>,
        lr: bool,
    ) -> bool {
        let ch = self.world.character;
        let mut nav = *a;
        if !lr {
            nav.left = false;
            nav.right = false;
            self.tree_open = None;
        }
        let (mut cur, pushed) =
            self.tree_nav(ch, self.pause_tree_cursor, &nav, false, self.tree_open);
        if pushed {
            self.tree_open = None;
            return true;
        }
        let mut press = a.confirm;
        if let Some(Hit::TreeCell(r, c)) = tap_hit {
            cur = (r, c);
            press = true;
        }
        // 겹친 짝은 눌러야 펼친다(큰 나무 창과 같다). 펼친 짝에서 확인을 다시 누르면 접는다 — 이 탭은 보기만 한다.
        let pair = self.pick_pair_of(ch, cur.0, cur.1);
        if press && pair.is_some() && tap_hit.is_none() && self.tree_open == pair {
            self.tree_open = None;
            cur.1 = self.fold_pick(ch, cur.0, cur.1);
        } else if press && pair.is_some() {
            self.tree_open = pair;
        }
        if cur != self.pause_tree_cursor {
            self.shop_msg = None;
        }
        self.pause_tree_cursor = cur;
        if self.pick_pair_of(ch, cur.0, cur.1) != self.tree_open {
            self.tree_open = None;
        }
        false
    }

    /// 일시정지 재주 탭 그림: 큰 나무 칸 그대로 + 고른 칸의 이름·설명·상태.
    pub(super) fn draw_pause_tree(&mut self, ui: &Ui, c: Rect) {
        let ch = self.world.character;
        let row_h = CELL + 4.0; // 겹친 짝의 뒤 장이 위로 2px 비어져 나온다(큰 나무 창과 같은 줄 간격).
        let cursor = self.pause_tree_cursor;
        self.draw_tree_grid(ui, ch, (c.x, c.x + 52.0), row_h, Some(cursor), &|y| {
            Some(c.y + y)
        });
        let dy = c.y + self.tree_rows() as f32 * row_h + 3.0;
        ui.rect(Rect::new(c.x - 4.0, dy - 2.0, c.w + 8.0, 1.0), ui::BORDER);
        self.draw_tree_detail(
            ui,
            ch,
            cursor,
            Rect::new(c.x, dy, c.w, c.bottom() - dy),
            false,
        );
    }

    /// 이 칸이 고르기 짝이면 그 짝(줄, 첫 칸).
    fn pick_pair_of(&self, ch: Character, row: usize, cell: usize) -> Option<(usize, usize)> {
        let (d, side) = *Self::tree_cells(row).get(cell)?;
        matches!(tree(ch)[row].1[d], crate::talents::Node::Pick(_)).then_some((row, cell - side))
    }

    /// 짝을 접을 때 커서는 앞 장(낀 쪽)으로.
    fn fold_pick(&self, ch: Character, row: usize, cell: usize) -> usize {
        match self.pick_pair_of(ch, row, cell) {
            Some((_, c0)) => {
                c0 + self
                    .pick_count(ch, row, Self::tree_cells(row)[c0].0)
                    .saturating_sub(1)
                    .min(1)
            }
            None => cell,
        }
    }

    /// 큰 나무 칸 그림(0247): 큰 나무 창과 일시정지 재주 탭이 같이 쓴다. `xs` = (줄 이름 x, 첫 칸 x),
    /// `y_at(줄 위 y)`가 그릴 화면 y(다 안 보이면 None). `cursor`가 있으면 그 칸을 밝히고 누를 자리를 남긴다.
    /// 칸 = 덤의 그림(고르기는 갈림 그림, 고유 재주는 캐릭터마다). 밝기: 켜짐 > 깨었지만 안 낌 > 지금 깨울 수 있음 > 잠김.
    /// 금빛 테두리 = 고른 칸(아직 안 깬)까지 깨워야 할 길.
    pub(super) fn draw_tree_grid(
        &mut self,
        ui: &Ui,
        ch: Character,
        (label_x, x0): (f32, f32),
        row_h: f32,
        cursor: Option<(usize, usize)>,
        y_at: &dyn Fn(f32) -> Option<f32>,
    ) {
        use crate::talents::{Node, KEY_LIGHT};
        // 깊이 칸 사이 6px: 겹친 짝의 뒤 장(`PICK_PEEK`)이 비어져 나와도 잇는 줄이 남는다.
        let (cell_w, gap) = (CELL, 6.0);
        let have = self.profile.count(KEY_LIGHT);
        let target = cursor.filter(|&(r, c)| !self.tree_cell_awake(ch, r, c));
        let label_w = x0 - label_x - 4.0;
        // 펼친 고르기 짝은 다른 칸 위에 그리고, 누를 자리도 먼저 찾게 이 자리에 끼운다(`hit_at`은 먼저 맞는 것).
        let hit_base = self.hits.len();
        // 펼친 짝이 넘치지 않을 위아래 끝(칸 줄 전체 + 1px).
        let rows_n = tree(ch).len() as f32;
        let bounds = (
            y_at(0.0).map(|y| y - 1.0),
            y_at((rows_n - 1.0) * row_h).map(|y| y + cell_w + 1.0),
        );
        // 펼치고 접는 정도는 프레임마다 목표(커서가 짝 위에서 눌러 펼쳤으면 1, 아니면 0)로 다가간다.
        let dt = get_frame_time().min(0.05);
        let mut fan_now: Vec<((Character, usize, usize), f32)> = Vec::new();
        // (줄, 첫 칸, x, y, 펼친 정도, 커서가 짝 위인가)
        let mut fans: Vec<(usize, usize, f32, f32, f32, bool)> = Vec::new();
        for (b, (bname, nodes)) in tree(ch).iter().enumerate() {
            let Some(y) = y_at(b as f32 * row_h) else {
                continue;
            };
            let label = ui.fit(tr(*bname), label_w, FONT_PX);
            ui.text(&label, label_x, y + 2.0, FONT_PX, ui::TEXT_DIM);
            let mut x = x0;
            let mut prev_end: Option<(f32, bool)> = None;
            for (c, (d, side)) in Self::tree_cells(b).into_iter().enumerate() {
                let pick_pair = matches!(nodes[d], Node::Pick(_));
                if side == 1 {
                    // 고르기 짝은 한 자리(사장 설문 2026-12-03 B): 둘째 칸은 첫 칸 자리에서 같이 그린다.
                    continue;
                }
                let cell = Rect::new(x, y, cell_w, cell_w);
                let node_awake = self.node_awake(ch, b, d);
                // 앞 깊이와 잇는 줄(둘 다 깨었으면 밝게).
                if let Some((px, lit)) = prev_end {
                    let col = if lit && node_awake {
                        ui::ACCENT
                    } else {
                        ui::BORDER
                    };
                    ui.rect(Rect::new(px, y + cell_w / 2.0, x - px, 1.0), col);
                }
                let mut end = cell.right();
                // 펼치는 것은 커서가 짝 위에서 눌렀을 때만(`tree_open`, 사장 2026-12-04 설문 "커서가 오고 터치(클릭)하면").
                let here = self.tree_open == Some((b, c))
                    && cursor.is_some_and(|(r, k)| r == b && (k == c || k == c + 1));
                let open = if pick_pair {
                    let was = self
                        .tree_fans
                        .iter()
                        .find(|(k, _)| *k == (ch, b, c))
                        .map_or(0.0, |f| f.1);
                    // 펼침·접힘 모두 빨리 출발해 부드럽게 닿는 곡선(세제곱 ease-out), 정해진 시간에 끝난다.
                    // 펼친 정도에서 곡선 위의 자리를 거꾸로 찾아 이어 가므로 가는 도중에 돌아서도 튀지 않는다.
                    let now = if here {
                        let t = 1.0 - (1.0 - was).cbrt();
                        let t = (t + dt / PICK_OPEN_SECS).min(1.0);
                        1.0 - (1.0 - t).powi(3)
                    } else {
                        let t = 1.0 - was.cbrt();
                        let t = (t + dt / PICK_CLOSE_SECS).min(1.0);
                        // 꼬리(두 장이 1px 안으로 돌아온 뒤)에서 판만 남아 있지 않게 바로 내려놓는다.
                        Some((1.0 - t).powi(3))
                            .filter(|k| *k * PICK_FAN * 2.0 >= 1.0)
                            .unwrap_or(0.0)
                    };
                    if now > 0.0 {
                        fan_now.push(((ch, b, c), now));
                    }
                    now
                } else {
                    0.0
                };
                let picked = self.pick_count(ch, b, d);
                let front = picked.saturating_sub(1).min(1);
                if !pick_pair {
                    if cursor.is_some() {
                        self.hits.push((cell, Hit::TreeCell(b, c)));
                    }
                    let (pic, look) = self.tree_card(ch, b, c, cursor, target, have);
                    draw_cell(ui, cell, pic, look);
                } else if open > 0.0 {
                    // 펼치는 중·펼침·접는 중: 그림은 다른 칸을 다 그린 뒤에(위에 뜬다).
                    fans.push((b, c, x, y, open, here));
                    if !here && cursor.is_some() {
                        // 접히는 중이면 누를 자리는 이미 겹친 앞 장.
                        self.hits.push((cell, Hit::TreeCell(b, c + front)));
                    }
                    end = cell.right() + PICK_PEEK.x;
                } else {
                    // 겹친 두 장: 앞 = 낀 쪽(안 꼈으면 첫째), 뒤 장은 오른쪽 위로 비어져 나와 "뒤에 하나 더"가 보인다.
                    let back =
                        Rect::new(cell.x + PICK_PEEK.x, cell.y + PICK_PEEK.y, cell_w, cell_w);
                    let (pic, look) = self.tree_card(ch, b, c + 1 - front, cursor, target, have);
                    draw_cell(
                        ui,
                        back,
                        pic,
                        Look {
                            focus: false,
                            off: true,
                            ..look
                        },
                    );
                    let (pic, look) = self.tree_card(ch, b, c + front, cursor, target, have);
                    draw_cell(ui, cell, pic, look);
                    if cursor.is_some() {
                        self.hits.push((cell, Hit::TreeCell(b, c + front)));
                    }
                    draw_pick_dots(ui, cell, picked);
                    end = back.right();
                }
                prev_end = Some((end, node_awake));
                x += cell_w + gap;
            }
        }
        // 보이지 않은 짝(다른 캐릭터 탭·다 접힌 것)은 잊는다.
        self.tree_fans = fan_now;
        // 펼친 짝: 위 = 첫째, 아래 = 둘째. 고른 장이 위에 겹친다(사장 "커서를 옮기면 선택한것이 위로 올라오도록").
        // 겹친 자리(앞 장은 제 자리, 뒤 장은 `PICK_PEEK`)에서 위아래 자리로 판이 자라며 두 장이 미끄러져 나간다(사장 2026-12-04).
        for (b, c, x, y, k, here) in fans {
            let d = Self::tree_cells(b)[c].0;
            let front = self.pick_count(ch, b, d).saturating_sub(1).min(1);
            let focus = if here {
                cursor.map_or(0, |(_, cur)| cur - c).min(1)
            } else {
                front
            };
            // 제 자리를 가운데로 위아래로 펼치되, 칸 줄 밖(위의 탭 줄·아래 설명)으로 넘치면 안쪽으로 민다.
            let pad = 2.0;
            let mut top = y - PICK_FAN - pad;
            let h = cell_w + 2.0 * PICK_FAN + 2.0 * pad;
            if let (Some(lo), Some(hi)) = bounds {
                top = top.min(hi - h).max(lo);
            }
            let ys = [top + pad, top + pad + 2.0 * PICK_FAN];
            // 겹쳤을 때의 자리: 앞 장은 칸 그대로, 뒤 장은 오른쪽 위로 비어져 나온 자리.
            let rest = |s: usize| -> Vec2 {
                if s == front {
                    vec2(x, y)
                } else {
                    vec2(x, y) + PICK_PEEK
                }
            };
            let at = |s: usize| -> Rect {
                let p = rest(s).lerp(vec2(x, ys[s]), k);
                Rect::new(p.x.round(), p.y.round(), cell_w, cell_w)
            };
            // 판은 두 장을 감싸는 상자 — 겹친 크기에서 다 펼친 크기로 같이 자란다.
            let (a0, a1) = (at(0), at(1));
            let tray = Rect::new(
                a0.x.min(a1.x) - pad,
                a0.y.min(a1.y) - pad,
                a0.right().max(a1.right()) - a0.x.min(a1.x) + 2.0 * pad,
                a0.bottom().max(a1.bottom()) - a0.y.min(a1.y) + 2.0 * pad,
            );
            // 떠 있는 판: 오른쪽 아래 1px 그늘 + 바탕 + 테두리. 그늘은 판이 뜨는 만큼 진해진다.
            ui.rect(
                Rect::new(tray.x + 1.0, tray.y + 1.0, tray.w, tray.h),
                Color::new(0.0, 0.0, 0.0, 0.5 * k),
            );
            ui.rect(tray, ui::PANEL);
            ui.rect_lines(tray, ui::TEXT_DIM);
            for s in [1 - focus, focus] {
                let (pic, look) = self.tree_card(ch, b, c + s, cursor, target, have);
                // 뒤 장은 반쯤 나오기 전까지 겹친 때처럼 어둡게.
                let off = s != focus && s != front && k < 0.5;
                draw_cell(ui, at(s), pic, Look { off, ..look });
            }
            if here {
                // 누를 자리는 다 펼친 자리(펼치는 동안 눌러도 손가락 아래가 그 장이 된다).
                for (i, s) in [focus, 1 - focus].into_iter().enumerate() {
                    let r = Rect::new(x, ys[s], cell_w, cell_w);
                    self.hits.insert(hit_base + i, (r, Hit::TreeCell(b, c + s)));
                }
            } else if k < 0.5 {
                // 거의 접혔다: 점 ●○가 먼저 돌아온다.
                draw_pick_dots(
                    ui,
                    Rect::new(x, y, cell_w, cell_w),
                    self.pick_count(ch, b, d),
                );
            }
        }
    }

    /// 고르기 칸에 지금 낀 쪽(0 = 안 낌, 1 = 첫째, 2 = 둘째).
    fn pick_count(&self, ch: Character, branch: usize, depth: usize) -> usize {
        match tree(ch)[branch].1[depth] {
            crate::talents::Node::Pick(slot) => {
                self.profile.count(&crate::talents::key_pick(ch, slot)) as usize
            }
            _ => 0,
        }
    }

    /// 칸 하나의 그림과 상태(`draw_tree_grid`).
    fn tree_card(
        &self,
        ch: Character,
        b: usize,
        c: usize,
        cursor: Option<(usize, usize)>,
        target: Option<(usize, usize)>,
        have: u32,
    ) -> (Pic, Look) {
        use crate::talents::Node;
        let (d, side) = Self::tree_cells(b)[c];
        let (cost, _, _, awake) = self.tree_node(ch, b, d, side);
        let open = self.node_open(ch, b, d);
        let node = tree(ch)[b].1[d];
        let on = match node {
            Node::Pick(_) => awake && self.pick_count(ch, b, d) == side + 1,
            Node::Plus(_) | Node::Sig => awake,
        };
        let pic = match node {
            Node::Pick(slot) => pick_pic(ch, slot, side),
            Node::Plus(boon) => boon_pic(boon),
            Node::Sig => Pic::Sig(ch.def().signature),
        };
        let look = Look {
            focus: cursor == Some((b, c)),
            off: false,
            on,
            awake,
            open,
            path: target.is_some_and(|tg| self.tree_on_path(ch, b, c, tg)),
            ready: open && !awake && cost <= have,
        };
        (pic, look)
    }

    /// 고른 칸의 이름 · 값, 설명 두 줄, 상태(깨우지 않은 칸은 거기까지의 길과 값, 0247). 큰 나무 창·일시정지 재주 탭.
    /// `at_tree`: 큰 나무 앞(끼고 빼는 안내), 아니면 일시정지(끼기는 큰 나무에서).
    fn draw_tree_detail(
        &self,
        ui: &Ui,
        ch: Character,
        cursor: (usize, usize),
        r: Rect,
        at_tree: bool,
    ) {
        use crate::talents::{key_pick, Node, KEY_LIGHT};
        let s = i18n::s();
        let have = self.profile.count(KEY_LIGHT);
        let (cur_r, cur_c) = cursor;
        let (path_n, path_cost) = self.tree_path(ch, cur_r, cur_c);
        let path_line = || {
            // 한 칸이면 단수(0389: "1 steps"·"1 Felder").
            let path = if path_n == 1 {
                s.tree_path_one
            } else {
                s.tree_path
            };
            let mut l = fill(path, &[&path_n, &path_cost]);
            if have < path_cost {
                l = format!("{l} · {}", fill(s.tree_short, &[&(path_cost - have)]));
            }
            l
        };
        let mut cost_tag: Option<u32> = None;
        // 고르기 칸이면 짝의 이름(둘 중 하나만 낀다).
        let mut other: Option<String> = None;
        let (name, desc, state) = {
            let cells = Self::tree_cells(cur_r);
            let (d, side) = cells[cur_c.min(cells.len() - 1)];
            let (cost, name, desc, awake) = self.tree_node(ch, cur_r, d, side);
            if !awake {
                cost_tag = Some(cost);
            }
            if matches!(tree(ch)[cur_r].1[d], Node::Pick(_)) {
                other = Some(self.tree_node(ch, cur_r, d, 1 - side).1);
            }
            let state = match (self.shop_msg, tree(ch)[cur_r].1[d]) {
                (Some(m), _) => tr(m.text).to_string(),
                _ if !awake => path_line(),
                (None, Node::Pick(slot))
                    if self.profile.count(&key_pick(ch, slot)) == side as u32 + 1 =>
                {
                    if at_tree { s.tree_on } else { s.tree_on_far }.to_string()
                }
                (None, Node::Pick(_)) => {
                    if at_tree { s.tree_off } else { s.tree_off_far }.to_string()
                }
                (None, Node::Plus(_) | Node::Sig) => s.tree_always.to_string(),
            };
            (name, tr(desc), state)
        };
        let tag = cost_tag.map(|c| c.to_string()).unwrap_or_default();
        let tag_w = if tag.is_empty() {
            0.0
        } else {
            ui.text_w(&tag, FONT_PX) + 8.0
        };
        let name = ui.fit(&name, r.w - tag_w, FONT_PX);
        ui.text(&name, r.x, r.y, FONT_PX, ui::ACCENT);
        if let Some(c) = cost_tag {
            let col = if have >= c { ui::ACCENT } else { ui::TEXT_DIM };
            ui.text_right(&tag, r.right(), r.y, FONT_PX, col);
        }
        // 설명은 칸이 허락하는 만큼(이름 줄·상태 줄을 빼고 2~4줄), 상태 줄은 그 아래 같은 자리.
        // 고르기 칸의 "둘 중 하나 · 옆 칸: 이름"은 설명이 다 들어가고 남는 줄에만(0389: 일시정지 재주 탭은 두 줄뿐이라
        // 이 줄이 설명 한 줄을 가져가 독일어·러시아어 설명이 첫 줄에서 끊겼다 — 짝 칸은 나무에서 바로 옆에 보인다).
        let rows = (((r.h - 13.0 - 14.0) / 12.0).floor() as usize).clamp(2, 4);
        let full = ui::wrap(ui, desc, r.w, FONT_PX);
        let other = other.filter(|_| full.len() < rows);
        let lines = rows - other.is_some() as usize;
        if let Some(o) = &other {
            let l = ui.fit(&fill(s.tree_pick_other, &[o]), r.w, FONT_PX);
            ui.text(
                &l,
                r.x,
                r.y + 13.0 + lines as f32 * 12.0,
                FONT_PX,
                ui::TEXT_DIM,
            );
        }
        for (k, l) in ui::wrap_n(ui, desc, r.w, FONT_PX, lines).iter().enumerate() {
            ui.text(l, r.x, r.y + 13.0 + k as f32 * 12.0, FONT_PX, ui::TEXT);
        }
        let state = ui.fit(&state, r.w, FONT_PX);
        let sy = r.y + 15.0 + rows as f32 * 12.0;
        ui.text(&state, r.x, sy, FONT_PX, ui::ACCENT);
    }

    pub(super) fn draw_tree(&mut self, ui: &Ui) {
        use crate::talents::KEY_LIGHT;
        let s = i18n::s();
        let panel = Rect::new(20.0, 8.0, 280.0, 156.0);
        let have = self.profile.count(KEY_LIGHT);
        let light = fill(s.tree_light, &[&have]);
        // 탭 이름이 제목과 반딧불 수 사이에 다 안 들어가면(캐릭터 셋 + 긴 언어, 0195) 탭이 제목 자리를 쓴다 —
        // 나무 앞에서 연 창이라 제목이 없어도 어디인지 안다.
        let chars = self.tree_chars();
        let tabs_w: f32 = chars
            .iter()
            .map(|c| ui.text_w(c.name(), FONT_PX) + 8.0)
            .sum::<f32>()
            + 2.0 * chars.len().saturating_sub(1) as f32;
        let right = panel.right() - 20.0 - ui.text_w(&light, FONT_PX) - 6.0;
        let titled = !self.tree_tabs()
            || panel.x + 6.0 + ui.text_w(s.tree_title, FONT_PX) + 6.0 + tabs_w <= right;
        ui.panel(panel, titled.then_some(s.tree_title));
        self.close_button(ui, panel);
        ui.text_right(
            &light,
            panel.right() - 20.0,
            panel.y + 3.0,
            FONT_PX,
            ui::TEXT,
        );
        let ch = self.tree_char;
        if self.tree_tabs() {
            // 제목과 반딧불 수 사이 제목 줄에 Naïl/모모/도토 탭(0142).
            let x = if titled {
                panel.x + 6.0 + ui.text_w(s.tree_title, FONT_PX) + 6.0
            } else {
                panel.x + 6.0
            };
            let names: Vec<&str> = chars.iter().map(|c| c.name()).collect();
            let active = chars.iter().position(|c| *c == ch).unwrap_or(0);
            for (i, r) in ui
                .tabs(&names, active, x, panel.y + 1.0, right - x)
                .into_iter()
                .enumerate()
            {
                self.hits.push((r, Hit::TreeTab(i)));
            }
        }
        let rows = self.tree_rows();
        let row_h = CELL + 4.0;
        let y0 = panel.y + 21.0;
        let cursor = self.tree_cursor;
        self.draw_tree_grid(
            ui,
            ch,
            (panel.x + 6.0, panel.x + 58.0),
            row_h,
            Some(cursor),
            &|y| Some(y0 + y),
        );
        // 고른 칸: 이름 · 값, 설명 두 줄, 상태(깨우지 않은 칸은 거기까지의 길과 값, 0247).
        let dy = y0 + rows as f32 * row_h + 2.0;
        ui.rect(
            Rect::new(panel.x + 4.0, dy - 2.0, panel.w - 8.0, 1.0),
            ui::BORDER,
        );
        self.draw_tree_detail(
            ui,
            ch,
            cursor,
            Rect::new(panel.x + 6.0, dy, panel.w - 12.0, panel.bottom() - dy),
            true,
        );
        let mut hint = super::vfill(s.tree_hint, &[Verb::Confirm, Verb::Back]);
        if self.tree_tabs() {
            // 탭 안내를 앞에. 다 안 들어가는 언어(일본어)는 원래 안내만(탭은 제목 줄에 보이고 누를 수 있다).
            let tabs = super::device_hint(s.tab_hint, s.tab_hint_touch, &[Verb::Tabs]);
            let both = format!("{tabs} · {hint}");
            if ui.text_w(&both, FONT_PX) <= panel.w - 8.0 {
                hint = both;
            }
        }
        ui.hint_strip(&hint, panel, panel.w - 8.0);
    }
}

/// 금빛: 고른 칸까지 깨울 길(0247).
pub(super) const GOLD: Color = Color::new(0.98, 0.84, 0.36, 1.0);

/// 칸 하나의 상태(그리기용).
#[derive(Clone, Copy)]
struct Look {
    focus: bool,
    /// 겹친 고르기 짝의 뒤 장(더 어둡게).
    off: bool,
    on: bool,
    awake: bool,
    open: bool,
    path: bool,
    /// 지금 가진 반딧불로 깨울 수 있다.
    ready: bool,
}

/// 칸 속 그림(사장 2026-12-01 "응 그러자"): 재주는 물건이 아니라 **어느 동작이 어떻게 달라지나**라, 터치 버튼에 쓰는 동작 그림
/// (`characters::Icon` — 플레이어가 이미 버튼으로 익힌 그림)에 "바뀌는 것" 표시를 붙인다. 전에는 덤마다 7×7 한 색 기호였고
/// 뜻이 그림으로 읽히지 않았다(화면 판정). 고유 재주만은 물건에 가까워 따로 그림을 둔다.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pic {
    Glyph(Sub, Change),
    Sig(crate::talents::Signature),
}

/// 어느 동작인가.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sub {
    /// 터치 버튼의 동작 그림.
    Touch(Icon),
    /// 받아치기(버튼이 따로 없다): 막대에서 튕겨 나가는 화살.
    Parry,
    /// 걷기·달리기: 내딛는 두 다리.
    Walk,
}

/// 무엇이 바뀌나(5×5 표시, 색으로도 갈린다).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Change {
    Far,
    Wide,
    Fast,
    Hard,
    Long,
    Stun,
    Gauge,
    More,
    Beat,
    Guard,
}

impl Change {
    fn mask(self) -> [&'static str; 5] {
        match self {
            Change::Far => ["..#..", "...#.", "#####", "...#.", "..#.."],
            Change::Wide => [".###.", "#...#", "#...#", "#...#", ".###."],
            Change::Fast => ["#.#..", ".#.#.", "..#.#", ".#.#.", "#.#.."],
            Change::Hard => ["..#..", ".###.", "#####", ".###.", ".###."],
            Change::Long => ["#####", ".###.", "..#..", ".###.", "#####"],
            Change::Stun => ["#.#.#", ".###.", "#####", ".###.", "#.#.#"],
            Change::Gauge => ["..#..", ".###.", "#####", "#####", ".###."],
            Change::More => ["..#..", "..#..", "#####", "..#..", "..#.."],
            Change::Beat => ["..###", "..#.#", "..#..", "###..", "###.."],
            Change::Guard => ["#####", "#####", "#####", ".###.", "..#.."],
        }
    }

    fn color(self) -> Color {
        let (r, g, b) = match self {
            Change::Far => (0.47, 0.78, 1.0),
            Change::Wide => (1.0, 0.78, 0.35),
            Change::Fast => (0.55, 0.92, 0.55),
            Change::Hard => (1.0, 0.47, 0.43),
            Change::Long => (0.78, 0.67, 1.0),
            Change::Stun => (1.0, 0.94, 0.47),
            Change::Gauge => (0.43, 0.90, 0.90),
            Change::More => (1.0, 0.93, 0.70),
            Change::Beat => (1.0, 0.60, 0.80),
            Change::Guard => (0.70, 0.76, 0.88),
        };
        Color::new(r, g, b, 1.0)
    }
}

const PARRY_MASK: [&str; 12] = [
    "..##........",
    "..##...#....",
    "..##...##...",
    "..##....##..",
    "..##.....##.",
    "..##.#######",
    "..##.#######",
    "..##.....##.",
    "..##....##..",
    "..##...##...",
    "..##...#....",
    "..##........",
];
const WALK_MASK: [&str; 12] = [
    "............",
    ".....##.....",
    ".....##.....",
    "....####....",
    "....####....",
    "...##..##...",
    "...##..##...",
    "..##....##..",
    "..##....##..",
    ".##......##.",
    "###......###",
    "............",
];

/// 늘 켜지는 덤 → 동작 × 바뀌는 것. `_` 없이 — 덤을 더하면 여기서 컴파일이 멈춘다.
fn boon_pic(b: crate::talents::Boon) -> Pic {
    use crate::talents::Boon;
    use Change::*;
    let t = Sub::Touch;
    let (sub, ch) = match b {
        // Naïl
        Boon::DeepBreath => (t(Icon::Mound), Long),
        Boon::Quake => (t(Icon::Mound), Wide),
        Boon::Tremor => (t(Icon::Mound), Stun),
        Boon::Aftershock => (t(Icon::Mound), More),
        Boon::EarthClaw => (t(Icon::Mound), Hard),
        Boon::BeatClaw => (t(Icon::Claw), Beat),
        Boon::Edge => (t(Icon::Claw), Hard),
        Boon::DrillEdge => (t(Icon::Drill), Hard),
        Boon::LongBore => (t(Icon::Drill), Far),
        Boon::Ki => (t(Icon::Drill), Gauge),
        Boon::ParryLight => (Sub::Parry, Gauge),
        // 모모
        Boon::FarHop => (t(Icon::Hop), Far),
        Boon::QuickHop => (t(Icon::Hop), Fast),
        Boon::Fleet => (Sub::Walk, Fast),
        Boon::Spring => (Sub::Walk, Far),
        Boon::Haste => (t(Icon::Paw), Fast),
        Boon::Knock => (t(Icon::Paw), Far),
        Boon::Pins => (t(Icon::Paw), Hard),
        Boon::Stomp => (t(Icon::Chain), Wide),
        Boon::Daze => (t(Icon::Chain), Stun),
        Boon::ExtraHop => (t(Icon::Chain), More),
        // 도토
        Boon::Charge => (t(Icon::Acorn), Fast),
        Boon::Heft => (t(Icon::Acorn), Stun),
        Boon::BigNut => (t(Icon::Acorn), Hard),
        Boon::Ricochet => (t(Icon::Acorn), More),
        Boon::Cache => (t(Icon::Bury), More),
        Boon::Blast => (t(Icon::Bury), Wide),
        Boon::Fuse => (t(Icon::Bury), Fast),
        Boon::Bound => (t(Icon::Leap), Far),
        Boon::Nimble => (t(Icon::Leap), Fast),
        Boon::Scamper => (Sub::Walk, Fast),
        // 콩이(0372)
        Boon::Shell => (t(Icon::Curl), Long),
        Boon::Rebound => (t(Icon::Curl), Stun),
        Boon::Grit => (t(Icon::Curl), Gauge),
        Boon::Tuck => (t(Icon::Curl), Fast),
        Boon::Carom => (t(Icon::Roll), More),
        Boon::Ram => (t(Icon::Butt), Hard),
    };
    Pic::Glyph(sub, ch)
}

/// 둘 중 하나 고르기 칸 → 동작(자리마다, 캐릭터의 버튼 그림) × 그 쪽이 바꾸는 것.
fn pick_pic(ch: Character, slot: crate::talents::Slot, side: usize) -> Pic {
    use crate::talents::Slot;
    use Change::*;
    let touch = ch.def().touch;
    let sub = match slot {
        Slot::Burrow => Sub::Touch(touch[1]),
        Slot::Drill => Sub::Touch(touch[2]),
        Slot::Parry => Sub::Parry,
        Slot::Eat => Sub::Touch(Icon::Berry),
    };
    let pair = match (ch, slot) {
        // Naïl: 깊은 굴·얕은 굴 / 되받아치기·빛 모으기 / 긴 드릴·짧은 드릴 / 꼭꼭 씹기·한입에
        (Character::Mole, Slot::Burrow) => [Long, Fast],
        (Character::Mole, Slot::Parry) => [Hard, Gauge],
        (Character::Mole, Slot::Drill) => [Far, Gauge],
        (Character::Mole, Slot::Eat) => [More, Fast],
        // 모모: 먼 깡충·발 구르기 / 깡충 되감기·넘어뜨리기 / 네 번 뛰기·높이 뛰기 / 먹고 깡충·풀잎 숨기
        (Character::Momo, Slot::Burrow) => [Far, Wide],
        (Character::Momo, Slot::Parry) => [Fast, Stun],
        (Character::Momo, Slot::Drill) => [More, Wide],
        (Character::Momo, Slot::Eat) => [Fast, Guard],
        // 도토: 떨구고 뛰기·가벼운 발 / 되던지기·다람쥐 눈 / 한가득 묻기·빨리 터지기 / 까먹기·씨 뱉기
        (Character::Doto, Slot::Burrow) => [More, Fast],
        (Character::Doto, Slot::Parry) => [More, Wide],
        (Character::Doto, Slot::Drill) => [More, Fast],
        (Character::Doto, Slot::Eat) => [Gauge, More],
        // 콩이(0372): 단단한 등딱지·펴며 밀기 / 등딱지 버티기·되받아 굴리기 / 오래 구르기·세게 박기 / 든든한 배·걸으며 먹기
        (Character::Kongi, Slot::Burrow) => [Long, Wide],
        (Character::Kongi, Slot::Parry) => [Guard, Far],
        (Character::Kongi, Slot::Drill) => [More, Hard],
        (Character::Kongi, Slot::Eat) => [Guard, Far],
    };
    Pic::Glyph(sub, pair[side.min(1)])
}

/// 고유 재주의 옛 7×7 그림과 색(그림 `sig.png`가 없을 때 두 배로 찍는다).
fn sig_pattern(sig: crate::talents::Signature) -> ([&'static str; 7], Color) {
    use crate::talents::Signature;
    match sig {
        Signature::Thorns => (
            [
                "#..#..#", ".#.#.#.", "..###..", "###.###", "..###..", ".#.#.#.", "#..#..#",
            ],
            Color::new(0.62, 0.80, 0.40, 1.0),
        ),
        Signature::Split => (
            [
                "..#.#..", ".##.##.", "###.###", "###.###", "###.###", ".##.##.", "..#.#..",
            ],
            Color::new(0.80, 0.58, 0.34, 1.0),
        ),
        Signature::Venom => (
            [
                "...#...", "...#...", "..###..", ".#####.", ".##.##.", ".#####.", "..###..",
            ],
            Color::new(0.52, 0.86, 0.36, 1.0),
        ),
        // 울리는 머리(0372): 머리 방패 아래로 퍼지는 땅울림.
        Signature::Quake => (
            [
                "..###..", ".#####.", ".#####.", "...#...", "#.....#", ".#...#.", "#.###.#",
            ],
            Color::new(0.84, 0.70, 0.52, 1.0),
        ),
    }
}

/// 칸의 한 변(동작 그림 12 + 둘레 3씩).
const CELL: f32 = 18.0;
/// 겹친 고르기 짝(사장 설문 2026-12-03 B): 뒤 장이 앞 장에서 비어져 나오는 만큼, 커서가 오면 위아래로 펼치는 만큼(칸 반보다 작아 고른 장이 위에 겹친다).
const PICK_PEEK: Vec2 = Vec2::new(2.0, -2.0);
const PICK_FAN: f32 = 8.0;
/// 고르기 짝을 펼치는·접는 데 걸리는 시간(초). 나타남은 조금 길게, 사라짐은 짧게
/// (KB 메뉴 노트 — UI 움직임 100~160ms, 사장 2026-12-04 "겹쳐있는걸 선택하면 자연스럽게 펼쳐지는 애니메이션").
const PICK_OPEN_SECS: f32 = 0.16;
const PICK_CLOSE_SECS: f32 = 0.10;

/// 겹친 고르기 짝 아래 테두리에 걸친 점 둘(●○, 가운데 맞춤): 낀 쪽이 찬 점.
fn draw_pick_dots(ui: &Ui, cell: Rect, picked: usize) {
    for k in 0..2 {
        let px = cell.x + (cell.w - 10.0) / 2.0 + k as f32 * 6.0;
        let r = Rect::new(px, cell.bottom() - 2.0, 4.0, 4.0);
        ui.rect(r, ui::PANEL);
        ui.rect_lines(r, ui::TEXT_DIM);
        if picked == k + 1 {
            ui.rect(
                Rect::new(px + 1.0, cell.bottom() - 1.0, 2.0, 2.0),
                ui::ACCENT,
            );
        }
    }
}

/// 칸 하나: 바탕·테두리·그림·표시.
fn draw_cell(ui: &Ui, cell: Rect, pic: Pic, l: Look) {
    ui.rect(cell, if l.focus { ui::PANEL_LIGHT } else { ui::PANEL });
    let edge = if l.focus || l.on {
        ui::ACCENT
    } else if l.path {
        GOLD
    } else if l.open && !l.awake {
        ui::TEXT
    } else {
        ui::BORDER
    };
    ui.rect_lines(cell, edge);
    // 잠긴 칸도 무슨 재주인지는 읽혀야 한다(앞을 보고 모으려면): 전의 0.2는 동작 그림이 거의 안 보였다.
    let alpha = if l.on {
        1.0
    } else if l.off {
        0.35
    } else if l.awake {
        0.7
    } else if l.open {
        0.5
    } else {
        0.3
    };
    let dots = |rows: &[&str], x0: f32, y0: f32, k: f32, col: Color| {
        for (y, line) in rows.iter().enumerate() {
            for (x, ch) in line.bytes().enumerate() {
                if ch == b'#' {
                    ui.rect(Rect::new(x0 + x as f32 * k, y0 + y as f32 * k, k, k), col);
                }
            }
        }
    };
    match pic {
        Pic::Glyph(sub, change) => {
            let ink = Color::new(ui::TEXT.r, ui::TEXT.g, ui::TEXT.b, alpha);
            let mask = match sub {
                Sub::Touch(icon) => crate::render::icon_mask(icon),
                Sub::Parry => PARRY_MASK,
                Sub::Walk => WALK_MASK,
            };
            dots(&mask, cell.x + 2.0, cell.y + 2.0, 1.0, ink);
            // 바뀌는 것: 오른쪽 아래 어두운 칸 위에 색 표시.
            let (bx, by) = (cell.right() - 8.0, cell.bottom() - 8.0);
            ui.rect(Rect::new(bx, by, 7.0, 7.0), ui::PANEL);
            let c = change.color();
            dots(
                &change.mask(),
                bx + 1.0,
                by + 1.0,
                1.0,
                Color::new(c.r, c.g, c.b, (alpha * 1.6).min(1.0)),
            );
        }
        Pic::Sig(sig) => {
            // 받은 그림(`sig.png`)이 있으면 그것을(상태는 투명도로), 없으면 옛 점 그림을 두 배로.
            use crate::talents::Signature;
            let i = match sig {
                Signature::Venom => 0,
                Signature::Thorns => 1,
                Signature::Split => 2,
                Signature::Quake => 3,
            };
            let mid = ui.px(vec2(cell.x + cell.w / 2.0, cell.y + cell.h / 2.0));
            // 색이 있는 그림은 같은 투명도에서 한 색 기호보다 어둡게 가라앉는다 — 잠긴 칸도 무엇인지 보이게 조금 덜 흐리게.
            if crate::art::draw_sig_art(i, mid, ui.scale, Color::new(1.0, 1.0, 1.0, alpha.sqrt())) {
                if l.ready {
                    ui.rect(
                        Rect::new(cell.right() - 3.0, cell.y + 1.0, 2.0, 2.0),
                        ui::ACCENT,
                    );
                }
                return;
            }
            let (rows, col) = sig_pattern(sig);
            dots(
                &rows,
                cell.x + 2.0,
                cell.y + 2.0,
                2.0,
                Color::new(col.r, col.g, col.b, alpha),
            );
        }
    }
    if l.ready {
        // 지금 깨울 수 있다: 오른쪽 위 작은 빛(오른쪽 아래는 "바뀌는 것" 표시 자리).
        ui.rect(
            Rect::new(cell.right() - 3.0, cell.y + 1.0, 2.0, 2.0),
            ui::ACCENT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talents::Node;

    /// 한 캐릭터의 나무 안에서 서로 다른 덤은 그림도 다르고, 고르기 칸의 두 쪽도 서로 다르다 — 같은 그림이 두 덤에 붙으면
    /// 칸만 보고 무슨 재주인지 가를 수 없다. 덤을 더하거나 표(`boon_pic`·`pick_pic`)를 고치다 겹치면 여기서 걸린다.
    #[test]
    fn tree_pics_tell_talents_apart() {
        for ch in [Character::Mole, Character::Momo, Character::Doto] {
            let mut seen: Vec<(crate::talents::Boon, Pic)> = Vec::new();
            for (_, nodes) in tree(ch).iter() {
                for n in nodes.iter() {
                    match *n {
                        Node::Plus(b) => {
                            let p = boon_pic(b);
                            for (other, q) in &seen {
                                assert!(
                                    *other == b || *q != p,
                                    "{ch:?}: {other:?}와 {b:?}의 그림이 같다"
                                );
                            }
                            seen.push((b, p));
                        }
                        Node::Pick(slot) => {
                            assert_ne!(
                                pick_pic(ch, slot, 0),
                                pick_pic(ch, slot, 1),
                                "{ch:?} {slot:?}"
                            );
                        }
                        Node::Sig => {}
                    }
                }
            }
        }
    }
}
