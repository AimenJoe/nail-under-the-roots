//! 볕과 자람(잊힌 정원, 0415)의 월드 쪽: 가림막을 치면 접히고 펴지고, 덩굴은 볕·그늘대로 자라고 시든다(규칙 `vines.rs`).
//! 덩굴이 서거나 누워 막는 칸이 바뀌면 막는 자리를 다시 짓고(`wild_walls`), 새로 막힌 칸 위의 몸은 가까운 땅으로 민다
//! (`systems.md` S5 "위에 선 것은 가까운 땅으로").

use super::*;

/// 자라난 덩굴 잎 부스러기·시든 덩굴의 마른 짚.
const LEAF: Color = Color::new(0.62, 0.86, 0.38, 1.0);
const STRAW: Color = Color::new(0.86, 0.76, 0.46, 1.0);

impl World {
    /// 한 틱: 자라고 시들고, 막는 칸이 바뀌면 그 칸 위의 것을 민다.
    pub(super) fn vine_tick(&mut self, dt: f32) {
        let Some(v) = self.vines.as_mut() else {
            return;
        };
        let step = v.tick(dt);
        if step.rose.is_empty() && step.fell.is_empty() {
            return;
        }
        // 새로 막는 칸: 선 벽 · 누운 길(도랑).
        let closed: Vec<Vec2> = step
            .rose
            .iter()
            .filter(|&&i| v.vines[i].wall)
            .chain(step.fell.iter().filter(|&&i| !v.vines[i].wall))
            .map(|&i| v.vines[i].at)
            .collect();
        let rose: Vec<Vec2> = step.rose.iter().map(|&i| v.vines[i].at).collect();
        let fell: Vec<Vec2> = step.fell.iter().map(|&i| v.vines[i].at).collect();
        self.wild_walls();
        for at in &rose {
            clods(&mut self.juice.fx, *at, 2, LEAF, 40.0);
        }
        for at in &fell {
            clods(&mut self.juice.fx, *at, 2, STRAW, 30.0);
        }
        if !rose.is_empty() {
            self.juice.audio.play(sfx::Id::Step);
        }
        if !fell.is_empty() {
            self.juice.audio.play(sfx::Id::Snip);
        }
        if closed.is_empty() {
            return;
        }
        let on = |p: Vec2| closed.iter().any(|c| (p - *c).abs().max_element() < 8.0);
        if on(self.player.pos) {
            if let Some(to) = self.dry_near(self.player.pos) {
                self.player.pos = to;
                self.player.prev_pos = to;
            }
        }
        let outs: Vec<(usize, Vec2)> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && on(e.pos))
            .filter_map(|(k, e)| self.dry_near(e.pos).map(|to| (k, to)))
            .collect();
        for (k, to) in outs {
            self.enemies[k].pos = to;
        }
        if let Some(p) = self.companion.as_ref().map(|c| c.pos).filter(|p| on(*p)) {
            if let (Some(to), Some(c)) = (self.dry_near(p), self.companion.as_mut()) {
                c.pos = to;
            }
        }
        if let Some(p) = self.npc.as_ref().map(|n| n.pos).filter(|p| on(*p)) {
            if let (Some(to), Some(n)) = (self.dry_near(p), self.npc.as_mut()) {
                n.pos = to;
            }
        }
    }

    /// 타 하나가 가림막에 닿으면 접거나 편다 — 한 스윙은 한 가림막을 한 번. 탄(도토의 씨앗)도 친다.
    pub(crate) fn hit_screens(&mut self, s: &Strike) {
        let Some(v) = self.vines.as_mut() else {
            return;
        };
        let mut hit = Vec::new();
        for i in 0..v.screens.len() {
            let at = v.screens[i].at;
            if s.shape.overlaps_circle(at, t::SCREEN_R) && v.hit(i, s.sp_key()) {
                hit.push(at);
            }
        }
        for at in hit {
            self.juice.audio.play(sfx::Id::Dodge);
            clods(&mut self.juice.fx, at + vec2(0.0, -6.0), 3, STRAW, 40.0);
        }
    }

    /// 막는 자리(`wild_walls`): 막는 덩굴 칸 + 가림막의 두 기둥 발.
    pub(super) fn vine_walls(&self) -> Vec<Rect> {
        let Some(v) = self.vines.as_ref() else {
            return Vec::new();
        };
        let (hx, hy) = t::SCREEN_HALF;
        v.blocking()
            .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0))
            .chain(
                v.screens
                    .iter()
                    .map(|s| Rect::new(s.at.x - hx, s.at.y + 4.0 - hy, hx * 2.0, hy * 2.0)),
            )
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut World, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            w.vine_tick(1.0 / 60.0);
        }
    }

    #[test]
    fn rolling_a_screen_grows_a_path_and_hanging_it_pushes_off_whoever_stands_there() {
        let mut w = World::wild(crate::wild::GARDEN, Some('3'));
        let v = w.vines.as_ref().expect("정원엔 볕과 자람");
        let si = v.screens.iter().position(|s| s.cell == (34, 3)).unwrap();
        let path: Vec<Vec2> = v
            .vines
            .iter()
            .filter(|vi| !vi.wall && v.screens[si].shades(vi.cell))
            .map(|vi| vi.at)
            .collect();
        assert!(path.len() >= 3);
        assert!(
            path.iter().all(|p| w.room.is_solid(*p, 5.0)),
            "그늘의 도랑은 막는다"
        );
        // 걷는다 → 4초 뒤 길.
        assert!(w.vines.as_mut().unwrap().hit(si, 1));
        run(&mut w, crate::tuning::VINE_GROW + 0.1);
        assert!(
            path.iter().all(|p| !w.room.is_solid(*p, 5.0)),
            "다 자라면 건넌다"
        );
        // 길 위에 서서 다시 편다 → 다 시들면 가까운 땅으로.
        w.player.pos = path[0];
        assert!(w.vines.as_mut().unwrap().hit(si, 2));
        run(&mut w, crate::tuning::VINE_WITHER - 0.2);
        assert_eq!(w.player.pos, path[0], "시드는 동안은 그대로");
        run(&mut w, 0.4);
        assert_ne!(w.player.pos, path[0]);
        assert!(!w.room.is_solid(w.player.pos, 5.0), "밀려난 자리는 땅");
    }
}
