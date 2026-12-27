//! 실의 꿈 — 2장 주인 다섯(0478). 1장의 주인은 빈 방에서 다시 싸우지만(0055), 2장의 주인은 싸움터가 곧 규칙이다
//! (바람막이·물·잡동사니·덩굴 벽·끊기는 줄). 그래서 그 지역의 지도를 그대로 세우고 주인만 남긴다: 이야기는 싸움 바로 앞에서
//! 멈춘 채(`crate::dream::Keeper::story`), 사람·읽을 것·야영·길목은 없고, 실 한 줄(`World::dream_pen`)이 싸움터를 두른다.

use super::*;
use crate::dream::Keeper;

impl World {
    /// 꿈의 싸움터: 그 주인이 사는 지도에 주인만. 기록은 `Keeper::story` 하나로 정해진다 — 진짜 기록은 보지 않는다.
    pub fn dream_keeper(k: &Keeper) -> World {
        let story = k.story();
        let mut w = World::wild(k.region, None);
        w.dream = true;
        // 돌아다니는 적·동행·지킬 것·굴 터는 꿈에 없다.
        w.enemies.clear();
        w.room.webs.clear();
        w.npc = None;
        w.guard = None;
        w.nest = None;
        w.seeps = None;
        w.adv.facts = crate::ventures::facts(&story);
        w.adv.lore = crate::lore::Lore::of(&story);
        w.apply_facts();
        w.companion = None;
        w.companion_lore = false;
        w.sync_keeper();
        if let Some(p) = w.keeper {
            // 고개·꼭대기는 지도 전체가 싸움터다(허공이 두른다) — 실은 한 지도의 한구석인 셋에만.
            if !matches!(k.kind, Kind::Mari | Kind::Warden) {
                let m = t::DREAM_PEN;
                let a = p.arena;
                w.dream_pen = Some(Rect::new(a.x - m, a.y - m, a.w + m * 2.0, a.h + m * 2.0));
            }
            let at = w.dream_start(p.at);
            w.player.pos = at;
            w.player.prev_pos = at;
            w.player.facing = (p.at - at).normalize_or(vec2(0.0, -1.0));
            w.adv.save_pos = at;
        }
        w.snap_cam();
        w
    }

    /// 주인에게서 `DREAM_START` 떨어진 디딜 땅 — 남쪽부터 양옆으로 돌아가며 찾는다(1장의 꿈도 남쪽에서 올려다본다).
    fn dream_start(&self, from: Vec2) -> Vec2 {
        let r = self.player.radius() + 2.0;
        let ok = |q: Vec2| {
            !self.room.is_solid(q, r)
                && !self.room.over_air(q)
                && self.room.same_level(from, q)
                && self.keeper.is_none_or(|k| k.inside(q))
        };
        [t::DREAM_START, t::DREAM_START * 0.75, t::DREAM_START * 0.5]
            .into_iter()
            .flat_map(|d| {
                [
                    0.0_f32,
                    0.5,
                    -0.5,
                    1.0,
                    -1.0,
                    1.57,
                    -1.57,
                    2.2,
                    -2.2,
                    std::f32::consts::PI,
                ]
                .into_iter()
                .map(move |a| from + vec2(a.sin(), a.cos()) * d)
            })
            .find(|q| ok(*q))
            .unwrap_or(from + vec2(0.0, t::DREAM_START))
    }

    /// 꿈의 실: 싸움터 밖으로는 나가지 못한다(다치지 않는다). 주인도 같다 — 밀려나 실 밖에 서지 않게
    /// (나는 동안·물러난 뒤는 놓아준다 — 어치는 실 밖 참나무 가지로 가 앉는다).
    pub(super) fn dream_hold(&mut self) {
        let Some(b) = self.dream_pen else { return };
        let hold = |p: Vec2, r: f32| {
            vec2(
                p.x.clamp(b.x + r, b.right() - r),
                p.y.clamp(b.y + r, b.bottom() - r),
            )
        };
        let r = self.player.radius();
        self.player.pos = hold(self.player.pos, r);
        for e in self
            .enemies
            .iter_mut()
            .filter(|e| e.alive && !e.spent && !e.flying())
        {
            e.pos = hold(e.pos, 0.0);
        }
    }

    /// 꿈의 주인이 물러났나(쓰러지지 않는 2장의 주인 — 앱이 이긴 것을 안다). 어치는 가지에 가 앉아야 사건이 끝나지만
    /// 꿈의 시계는 물러난 순간 멎는다.
    pub fn dream_won(&self) -> bool {
        let jay = self.grove.as_ref().is_some_and(|g| g.calm);
        self.dream && (jay || self.has_fact(crate::ventures::Fact::KeeperCalm))
    }
}
