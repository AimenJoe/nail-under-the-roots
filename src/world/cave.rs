//! 2장 발견한 굴(S6, 0355): 들판 지도의 굴 어귀(`wild::CAVE_MARK`)에서 들어가는 절차 생성 굴. 같은 월드 안에서
//! `build_dungeon`이 들판을 맡겨 두고(`adv.field`), 나오면(`node`가 없는 굴의 출구) `restore_field`가 들판을 돌려준다.
//! 동행·포포는 굴에 들어오지 않는다(S6 "동행은 없다") — 들어갈 때 곁에 비켜 두고 나올 때 어귀에 다시 세운다.
//! 쓰러지면 어귀에서 깬다(`adv.save_pos`를 어귀로 — 굴의 진행만 잃는다), 그 뒤엔 원래 쉰 자리로 돌린다.

use super::*;
use crate::dungeon::{Goal, Params};

/// 굴에 들어간 동안 비켜 둔 들판의 것.
#[derive(Clone)]
pub struct CaveAside {
    npc: Option<Npc>,
    companion: Option<crate::wild::Companion>,
    /// 들판의 지키기·굴 터·마루 싸움터(굴 안에서는 돌지도 그려지지도 않게 비켜 둔다).
    guard: Option<crate::wild::Guard>,
    nest: Option<crate::wild::Nest>,
    yard: Option<crate::wild::Yard>,
    /// 들어가기 전 쉰 자리(굴을 나오면 돌린다).
    save_pos: Vec2,
    entrance_pos: Vec2,
    /// 굴 어귀(들판 좌표).
    pub mouth: Vec2,
}

impl World {
    /// 이 들판 지도의 굴 어귀(있으면).
    pub fn cave_mouth(&self) -> Option<Vec2> {
        if self.adv.place != Place::Wild {
            return None;
        }
        self.wild_marks
            .iter()
            .find(|(m, _)| *m == crate::wild::CAVE_MARK)
            .map(|(_, q)| *q)
    }

    /// 곁의 굴 어귀(말풍선 "굴로").
    pub fn cave_near(&self) -> bool {
        // 싸움 한가운데(지키기·마루)에는 굴로 빠져나가지 않는다.
        !self.fighting()
            && self
                .cave_mouth()
                .is_some_and(|q| q.distance(self.player.pos) < t::INTERACT_RADIUS + 4.0)
    }

    /// 앱이 부른다: 어귀에서 버튼 → 어두워졌다가 굴로(`Transition::EnterCave`).
    pub fn enter_cave(&mut self) {
        if self.cave_near() {
            self.start_fade(crate::adventure::Transition::EnterCave);
        }
    }

    /// 어두운 한가운데(`swap_place`): 들판의 동행을 비켜 두고, 쓰러지면 어귀에서 깨게 하고, 굴을 짓는다.
    pub(crate) fn build_cave(&mut self) {
        let Some(mouth) = self.cave_mouth() else {
            return;
        };
        self.cave = Some(CaveAside {
            npc: self.npc.take(),
            companion: self.companion.take(),
            guard: self.guard.take(),
            nest: self.nest.take(),
            yard: self.yard.take(),
            save_pos: self.adv.save_pos,
            entrance_pos: self.adv.entrance_pos,
            mouth,
        });
        self.reading = None;
        self.trail = Default::default();
        self.adv.entrance_pos = mouth;
        self.adv.save_pos = mouth + vec2(0.0, 22.0);
        self.adv.node = None;
        let (depth, biome) = Self::cave_kind(self.adv.region);
        let prm = Params {
            rooms: t::CAVE_ROOMS,
            goal: Goal::Pack,
            elite: true,
            start_exit: true,
            treasure: true,
            halls: 1,
            passages: 1,
            ..Params::new(depth)
        };
        self.build_dungeon(&prm, biome);
    }

    /// 지역마다 굴의 깊이(적 뽑기)·지대: 언덕의 풀뿌리 굴은 뿌리 지대 1(0355), 물가 숲의 바위 밑 굴은 물길 지대 2
    /// (1장 옆 굴의 물줄기·웅덩이·가재·소금쟁이 — 둘째 지역이라 한 단 깊게).
    fn cave_kind(region: Option<usize>) -> (u32, Biome) {
        match region.and_then(crate::atlas::site_of_region) {
            Some(crate::atlas::WATER) => (2, Biome::Water),
            _ => (1, Biome::Roots),
        }
    }

    /// 굴에서 들판으로 돌아왔다(`restore_field` 뒤): 포포·동행을 어귀에 다시 세운다. `exit`면 걸어 나온 것 —
    /// 쉰 자리를 들어가기 전으로 돌린다(쓰러져 나왔으면 어귀에서 깬 뒤 `cave_woke`가).
    pub(crate) fn leave_cave(&mut self, exit: bool) {
        let Some(c) = self.cave.as_ref() else {
            return;
        };
        let at = c.mouth + vec2(0.0, 22.0);
        let (npc, companion) = (c.npc, c.companion);
        self.guard = c.guard.clone();
        self.nest = c.nest;
        self.yard = c.yard.clone();
        self.adv.entrance_pos = c.entrance_pos;
        self.npc = npc.map(|mut n| {
            n.pos = at + vec2(-20.0, 4.0);
            n.prev_pos = n.pos;
            n
        });
        self.companion =
            companion.map(|k| crate::wild::Companion::new(k.who, at + vec2(16.0, 4.0)));
        if exit {
            self.adv.save_pos = c.save_pos;
            self.cave = None;
        }
    }

    /// 굴에서 쓰러져 어귀에서 깼다: 다음 쓰러짐은 원래 쉰 자리로.
    pub(crate) fn cave_woke(&mut self) {
        if let Some(c) = self.cave.take() {
            self.adv.save_pos = c.save_pos;
        }
    }

    /// 굴의 끝방(무리)을 다 잡았나 — 끝방에서 열린 구멍으로 나오면 완주(`AdvEvent::CaveCleared`).
    pub(crate) fn cave_cleared(&self) -> bool {
        self.adv.dungeon.as_ref().is_some_and(|d| {
            d.rooms
                .iter()
                .any(|r| r.kind == crate::dungeon::RoomKind::Boss && r.cleared)
        })
    }

    /// 굴 안인가(들판에서 들어온 굴).
    pub fn in_cave(&self) -> bool {
        self.cave.is_some() && self.adv.place == Place::Dungeon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_mouth() -> World {
        let mut w = World::wild(crate::wild::HILL_FULL, Some('6'));
        let m = w.cave_mouth().expect("언덕에 굴 어귀");
        w.player.pos = m + vec2(0.0, 10.0);
        w.player.prev_pos = w.player.pos;
        w
    }

    /// 들어가면 굴(포포·동행 없음), 걸어 나오면 어귀 아래에 들판 그대로 — 포포가 곁에, 쉰 자리는 그대로.
    #[test]
    fn the_cave_keeps_the_hill_while_you_are_inside() {
        let mut w = at_mouth();
        assert!(w.cave_near());
        let save = w.adv.save_pos;
        let had_npc = w.npc.is_some();
        w.build_cave();
        assert!(w.in_cave() && w.adv.place == Place::Dungeon);
        assert!(
            w.npc.is_none() && w.companion.is_none(),
            "굴에는 동행이 없다"
        );
        assert_eq!(w.biome, Biome::Roots);
        let mouth = w.cave.as_ref().unwrap().mouth;
        w.exit_dungeon();
        assert_eq!(w.adv.place, Place::Wild);
        assert!(!w.in_cave() && w.cave.is_none());
        assert!(w.player.pos.distance(mouth) < 30.0, "어귀 아래로");
        assert_eq!(w.npc.is_some(), had_npc);
        assert_eq!(w.adv.save_pos, save);
    }

    /// 끝방을 다 잡고 나오면 완주(앱이 센다), 시작방 구멍으로 그냥 나오면 아니다.
    #[test]
    fn clearing_the_end_room_counts_as_a_clear() {
        for clear in [false, true] {
            let mut w = at_mouth();
            w.build_cave();
            if clear {
                let d = w.adv.dungeon.as_mut().unwrap();
                for r in &mut d.rooms {
                    r.cleared = true;
                }
            }
            w.adv.events.clear();
            w.exit_dungeon();
            let got = w
                .adv
                .events
                .contains(&crate::adventure::AdvEvent::CaveCleared);
            assert_eq!(got, clear);
        }
    }

    /// 굴에서 쓰러지면 어귀에서 깨고, 그 뒤 들판에서 쓰러지면 원래 쉰 자리.
    #[test]
    fn falling_in_the_cave_wakes_at_the_mouth() {
        let mut w = at_mouth();
        let save = w.adv.save_pos;
        w.build_cave();
        let mouth = w.cave.as_ref().unwrap().mouth;
        w.player.hp = 0;
        w.respawn_at_save();
        assert_eq!(w.adv.place, Place::Wild);
        assert!(w.player.pos.distance(mouth) < 30.0, "어귀에서 깬다");
        assert!(w.cave.is_none());
        assert_eq!(w.adv.save_pos, save, "다음엔 원래 쉰 자리");
    }

    /// 물가 숲의 바위 밑 굴: 마른 개울 지도에 어귀가 있고, 들어가면 물길 지대(물줄기가 흐른다), 나오면 들판 그대로.
    /// 완주 기록은 언덕과 따로(`errands::cave_key`).
    #[test]
    fn the_water_cave_is_a_stream_cave_counted_apart() {
        let mut w = World::wild(crate::wild::WATERWOOD, Some('5'));
        let m = w.cave_mouth().expect("마른 개울의 어귀");
        w.player.pos = m + vec2(0.0, 10.0);
        w.player.prev_pos = w.player.pos;
        assert!(w.cave_near());
        w.build_cave();
        assert!(w.in_cave());
        assert_eq!(w.biome, Biome::Water);
        assert!(
            !w.room.streams.is_empty(),
            "물길 굴의 싸움방엔 물줄기가 흐른다"
        );
        w.exit_dungeon();
        assert_eq!(w.adv.place, Place::Wild);
        assert_eq!(w.adv.region, Some(crate::wild::WATERWOOD));
        assert_eq!(
            crate::errands::cave_key(crate::wild::WATERWOOD),
            Some(crate::errands::WATER_CAVE_KEY)
        );
        assert_eq!(
            crate::errands::cave_key(crate::wild::HILL_FULL),
            Some(crate::errands::CAVE_KEY)
        );
        assert_eq!(crate::errands::cave_key(crate::wild::GARDEN), None);
    }
}
