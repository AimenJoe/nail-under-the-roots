//! 다시 걷기(0465): 바람 너머를 넘은 뒤(`bridge` 끝) 지나온 네 곳에 사람들이 스스로 낸 새 길(`errands::NewPath`).
//! 길 칸은 지도 글자가 아니라 `NewPath::cells` — 언덕은 큰 풀을 걷고, 가지 층은 허공을 다리 칸으로, 나루·정원은
//! 막는 칸(깊은 물·도랑 덩굴)에서 그 칸만 뺀다(`wild_walls`). 처음 밟으면 알리고(`AdvEvent::NewPath`), 적는 것은 앱이 한다.

use super::*;
use crate::adventure::AdvEvent;
use crate::errands::NewPath;
use crate::wild;

impl World {
    /// 이 지역에 난 새 길(기록이 열었을 때만).
    pub fn new_path_here(&self) -> Option<NewPath> {
        if self.adv.place != Place::Wild || !crate::errands::rewalk_open(&self.adv.lore) {
            return None;
        }
        NewPath::of(self.adv.region)
    }

    /// 새 길 칸의 가운데(그림·시험).
    pub fn new_path_cells(&self) -> Vec<Vec2> {
        self.new_path_here()
            .map(|p| {
                p.cells()
                    .into_iter()
                    .map(|(x, y)| crate::map::cell_center(x as usize, y as usize))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 기록대로 새 길을 놓는다(`apply_facts` — 여러 번 불러도 같다): 언덕은 풀을 걷고, 가지 층은 허공에서 빼 다리 칸으로.
    pub(super) fn apply_rewalk(&mut self) {
        let Some(path) = self.new_path_here() else {
            return;
        };
        match path {
            NewPath::Hill => {
                if let Some(g) = self.room.grass.as_mut() {
                    for (x, y) in path.cells() {
                        g.mow(x, y);
                    }
                }
            }
            NewPath::Canopy => {
                let Some(r) = self.adv.region else { return };
                let rows = wild::REGIONS[r].rows;
                let cells = self.new_path_cells();
                let air: Vec<Vec2> = wild::cells_of(rows, wild::AIR_MARK)
                    .into_iter()
                    .filter(|c| !cells.iter().any(|p| p.distance(*c) < 1.0))
                    .collect();
                let mut bridges = wild::cells_of(rows, wild::BRIDGE_MARK);
                bridges.extend(cells);
                self.room.set_air(air, bridges);
                // 새 다리의 난간(QA 0465)까지 막는 자리를 다시.
                self.wild_walls();
            }
            NewPath::Water | NewPath::Garden => self.wild_walls(),
        }
    }

    /// 막는 네모에서 새 길 칸을 도려낸다(`wild_walls`의 끝 — 깊은 물 줄 네모·도랑 덩굴 칸).
    pub(super) fn carve_new_path(&self, walls: Vec<Rect>) -> Vec<Rect> {
        let Some(path) = self.new_path_here() else {
            return walls;
        };
        if !matches!(path, NewPath::Water | NewPath::Garden) {
            return walls;
        }
        let holes: Vec<Rect> = path
            .cells()
            .into_iter()
            .map(|(x, y)| Rect::new(x as f32 * 16.0, y as f32 * 16.0, 16.0, 16.0))
            .collect();
        let mut out = walls;
        for h in &holes {
            out = out.into_iter().flat_map(|r| carve(r, *h)).collect();
        }
        out
    }

    /// 다시 걷기 한 틱(`errand_tick`): 아직 밟지 않은 새 길 칸에 처음 서면 한 번 알린다. 싸움 중엔 없다.
    pub(super) fn rewalk_tick(&mut self) {
        let Some(path) = self.new_path_here() else {
            return;
        };
        let i = path.index();
        // 배를 탄 채 징검돌 위를 지나는 것은 밟은 게 아니다(QA 0465 — 나루의 돌은 못 가운데라 배로도 지난다).
        if self.adv.lore.rewalk() & (1 << i) != 0 || self.threatened() || self.aboard {
            return;
        }
        let e = AdvEvent::NewPath(i as u8);
        if self.told(e) {
            return;
        }
        let p = self.player.pos;
        let (cx, cy) = ((p.x / 16.0).floor() as i32, (p.y / 16.0).floor() as i32);
        if path.cells().contains(&(cx, cy)) {
            self.adv.events.push(e);
        }
    }
}

/// 네모 `r`에서 `h`를 뺀 나머지(위·아래·왼·오른 조각, 많아야 넷).
fn carve(r: Rect, h: Rect) -> Vec<Rect> {
    if !r.overlaps(&h) {
        return vec![r];
    }
    let (rx1, ry1) = (r.x + r.w, r.y + r.h);
    let (hx1, hy1) = (h.x + h.w, h.y + h.h);
    let mut out = Vec::new();
    if h.y > r.y {
        out.push(Rect::new(r.x, r.y, r.w, h.y - r.y));
    }
    if hy1 < ry1 {
        out.push(Rect::new(r.x, hy1, r.w, ry1 - hy1));
    }
    let (my0, my1) = (h.y.max(r.y), hy1.min(ry1));
    if h.x > r.x {
        out.push(Rect::new(r.x, my0, h.x - r.x, my1 - my0));
    }
    if hx1 < rx1 {
        out.push(Rect::new(hx1, my0, rx1 - hx1, my1 - my0));
    }
    out.retain(|q| q.w > 0.0 && q.h > 0.0);
    out
}

#[cfg(test)]
mod carve_tests {
    use super::*;

    #[test]
    fn carving_a_cell_out_of_a_water_run_leaves_both_ends() {
        let run = Rect::new(0.0, 32.0, 96.0, 16.0);
        let hole = Rect::new(32.0, 32.0, 16.0, 16.0);
        let out = carve(run, hole);
        assert_eq!(out.len(), 2);
        // 맞닿기만 한 것은 겹침이 아니다(`Rect::overlaps`는 변이 닿아도 참).
        let shared = |q: &Rect| {
            (q.right().min(hole.right()) - q.x.max(hole.x)).max(0.0)
                * (q.bottom().min(hole.bottom()) - q.y.max(hole.y)).max(0.0)
        };
        assert!(out.iter().all(|q| shared(q) == 0.0));
        let area: f32 = out.iter().map(|q| q.w * q.h).sum();
        assert_eq!(area, 80.0 * 16.0);
        assert_eq!(carve(run, Rect::new(200.0, 0.0, 16.0, 16.0)), vec![run]);
    }
}
