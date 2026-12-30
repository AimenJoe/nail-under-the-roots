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
    /// 끝방의 물구멍(숨은 길, 0453 — 언덕 굴에서 끝방을 다 잡으면 열린다, 굴 좌표).
    pub burrow: Option<Vec2>,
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
        // 싸움 한가운데(지키기·마루)나 깨어 있는 적이 곁에 있으면 굴로 빠져나가지 않는다 — 읽기와 같은 위협 규칙
        // (`threatened`). 정원 어귀를 지키는 사마귀가 깨어 곁에 와도 버튼이 "굴로"라 싸우지 않고 들어갔다(QA 0461).
        !self.threatened()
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
        self.helper = None;
        self.cave = Some(CaveAside {
            npc: self.npc.take(),
            companion: self.companion.take(),
            guard: self.guard.take(),
            nest: self.nest.take(),
            yard: self.yard.take(),
            save_pos: self.adv.save_pos,
            entrance_pos: self.adv.entrance_pos,
            mouth,
            burrow: None,
        });
        self.reading = None;
        self.trail = Default::default();
        self.adv.entrance_pos = mouth;
        self.adv.save_pos = self.cave_stand(mouth);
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
    /// (1장 옆 굴의 물줄기·웅덩이·가재·소금쟁이 — 둘째 지역이라 한 단 깊게), 수관 마을의 나무 속 굴은 나무 속 지대 3(0456 —
    /// 송충이·말벌·하늘소).
    fn cave_kind(region: Option<usize>) -> (u32, Biome) {
        match region.and_then(crate::atlas::site_of_region) {
            Some(crate::atlas::WATER) => (2, Biome::Water),
            Some(crate::atlas::CANOPY) => (3, Biome::Wood),
            Some(crate::atlas::GARDEN) => (4, Biome::Wall),
            _ => (1, Biome::Roots),
        }
    }

    /// 어귀 곁에 서는 자리(들판 좌표, 들판 방이 놓인 때 부른다): 아래 → 위 → 옆, 벽·허공이 아닌 첫 곳. 늘 "아래 22px"였는데
    /// 정원의 돌담 굴 어귀는 바로 밑이 돌담이라 굴을 끝내거나 쓰러져 나오면 담 속에 서서 옆으로만 걷고 서쪽으로
    /// 뜰 밖에 빠져나갔다(QA 0461).
    pub(crate) fn cave_stand(&self, mouth: Vec2) -> Vec2 {
        [
            vec2(0.0, 22.0),
            vec2(0.0, -22.0),
            vec2(-22.0, 0.0),
            vec2(22.0, 0.0),
        ]
        .into_iter()
        .map(|d| mouth + d)
        .find(|q| !self.room.over_air(*q) && !self.room.is_solid(*q, t::PLAYER_RADIUS + 1.0))
        .unwrap_or(mouth)
    }

    /// 굴에서 들판으로 돌아왔다(`restore_field` 뒤): 포포·동행을 어귀에 다시 세운다. `exit`면 걸어 나온 것 —
    /// 쉰 자리를 들어가기 전으로 돌린다(쓰러져 나왔으면 어귀에서 깬 뒤 `cave_woke`가).
    pub(crate) fn leave_cave(&mut self, exit: bool) {
        self.helper = None;
        let Some(c) = self.cave.as_ref() else {
            return;
        };
        let at = self.cave_stand(c.mouth);
        let (npc, companion) = (c.npc, c.companion);
        self.guard = c.guard.clone();
        self.nest = c.nest;
        self.yard = c.yard.clone();
        self.adv.entrance_pos = c.entrance_pos;
        // 어귀 곁이 덤불·벽이면 설 수 있는 곁으로(`arrive_beside`, 0498).
        let popo = self.arrive_beside(at, vec2(-20.0, 4.0), None);
        let comp = self.companion_arrive_at(at, npc.is_some().then_some(popo));
        self.npc = npc.map(|mut n| {
            n.pos = popo;
            n.prev_pos = n.pos;
            n
        });
        self.companion = companion.map(|k| crate::wild::Companion::new(k.who, comp));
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

    /// 숨은 길(0453): 이 굴의 끝방에 물구멍이 열리나 — 언덕의 풀뿌리 굴이고, 물가 숲에 이미 닿은 기록.
    pub(crate) fn burrow_opens(&self) -> bool {
        self.in_cave()
            && self.adv.region.and_then(crate::atlas::site_of_region) == Some(crate::atlas::HILL)
            && crate::errands::burrow_open(&self.adv.lore)
    }

    /// 끝방을 다 잡은 자리에서(`dungeon_rooms`): 물구멍을 연다 — 물이 솟는 고리와 젖은 흙.
    pub(crate) fn open_burrow(&mut self, at: Vec2) {
        let Some(c) = self.cave.as_mut() else {
            return;
        };
        c.burrow = Some(at);
        self.juice
            .fx
            .push(ring(at, 4.0, 22.0, 0.6, Color::new(0.62, 0.84, 0.96, 1.0)));
        puff(
            &mut self.juice.fx,
            at,
            4,
            Color::new(0.55, 0.74, 0.86, 1.0),
            8.0,
            0.6,
        );
    }

    /// 끝방의 물구멍(굴 안에서만).
    pub fn burrow_hole(&self) -> Option<Vec2> {
        if !self.in_cave() {
            return None;
        }
        self.cave.as_ref()?.burrow
    }

    /// 곁의 물구멍(말풍선 "물구멍으로").
    pub fn burrow_near(&self) -> bool {
        self.burrow_hole()
            .is_some_and(|q| q.distance(self.player.pos) < t::INTERACT_RADIUS)
    }

    /// 앱이 부른다: 물구멍으로 — 어두워졌다가 물가 숲 마른 개울의 넘치는 웅덩이 곁으로(`take_way`가 굴을 끝낸다).
    pub fn use_burrow(&mut self) {
        if !self.burrow_near() || self.adv.fade.is_some() {
            return;
        }
        let way = crate::wild::Way {
            mark: ' ',
            to: crate::wild::Spot::Region(crate::wild::WATERWOOD),
            arrive: None,
        };
        // 물가 숲이 풀리기 전엔 Naïl만(0475).
        if !self.walker_may_take(&way) {
            self.juice.toast = Some((|s| s.walk_nail_first, 2.0));
            return;
        }
        self.burrowing = true;
        self.adv.way = Some(way);
        self.start_fade(crate::adventure::Transition::Way);
    }

    /// 굴 안인가(들판에서 들어온 굴).
    pub fn in_cave(&self) -> bool {
        self.cave.is_some() && self.adv.place == Place::Dungeon
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::{AdvEvent, Interact};
    use crate::map::Cell;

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
                .iter()
                .any(|e| matches!(e, crate::adventure::AdvEvent::CaveCleared(_)));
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
        assert_eq!(
            crate::errands::cave_key(crate::wild::GARDEN),
            Some(crate::errands::GARDEN_CAVE_KEY)
        );
    }

    /// 수관 마을의 나무 속 굴(0456): 밑동 동쪽 뿌리 틈에 어귀가 있고, 들어가면 나무 속 지대(깊이 3 — 수관의 잡몹이 나온다),
    /// 나오면 밑동 그대로. 완주 기록은 언덕·물가 숲과 따로.
    #[test]
    fn the_tree_cave_is_a_heartwood_cave_with_canopy_mobs() {
        let mut w = World::wild(crate::wild::CANOPY_ROOT, Some('6'));
        let m = w.cave_mouth().expect("밑동의 어귀");
        w.player.pos = m + vec2(0.0, 10.0);
        w.player.prev_pos = w.player.pos;
        assert!(w.cave_near());
        w.build_cave();
        assert!(w.in_cave());
        assert_eq!(w.biome, Biome::Wood);
        assert_eq!(
            World::cave_kind(Some(crate::wild::CANOPY_ROOT)),
            (3, Biome::Wood)
        );
        let kinds: Vec<crate::enemy::Kind> = w
            .adv
            .dungeon
            .as_ref()
            .unwrap()
            .rooms
            .iter()
            .flat_map(|r| {
                r.enemies
                    .iter()
                    .chain(r.reserve.iter().flatten())
                    .map(|e| e.0)
            })
            .collect();
        use crate::enemy::Kind;
        assert!(
            kinds
                .iter()
                .any(|k| matches!(k, Kind::Caterpillar | Kind::Wasp | Kind::Longhorn)),
            "수관의 잡몹이 나온다: {kinds:?}"
        );
        w.exit_dungeon();
        assert_eq!(w.adv.place, Place::Wild);
        assert_eq!(w.adv.region, Some(crate::wild::CANOPY_ROOT));
        assert_eq!(
            crate::errands::cave_key(crate::wild::CANOPY_ROOT),
            Some(crate::errands::CANOPY_CAVE_KEY)
        );
    }

    /// 잊힌 정원의 돌담 굴(0461): 남동쪽 끝 작은 뜰(사마귀가 지킨다)의 돌담 밑에 어귀가 있고, 들어가면 돌담 지대(깊이 4 —
    /// 정원의 잡몹이 나온다), 나오면 정원 그대로. 완주 기록은 다른 지역과 따로.
    #[test]
    fn the_wall_cave_is_a_stone_cave_with_garden_mobs() {
        let mut w = World::wild(crate::wild::GARDEN, Some('u'));
        let m = w.cave_mouth().expect("정원의 어귀");
        let mantis = w
            .enemies
            .iter()
            .filter(|e| e.kind == crate::enemy::Kind::Mantis)
            .map(|e| e.pos.distance(m))
            .fold(f32::MAX, f32::min);
        assert!(mantis < 64.0, "사마귀가 어귀를 지킨다: {mantis}");
        w.player.pos = m + vec2(0.0, -10.0);
        w.player.prev_pos = w.player.pos;
        // 깨어 곁에 온 사마귀를 두고는 들어가지 않는다 — 버튼은 공격으로(QA 0461).
        for e in w
            .enemies
            .iter_mut()
            .filter(|e| e.kind == crate::enemy::Kind::Mantis)
        {
            e.asleep = false;
            e.pos = m + vec2(24.0, -12.0);
        }
        assert!(!w.cave_near(), "깨어 있는 사마귀 곁에서는 굴로 못 든다");
        w.enemies.clear();
        assert!(w.cave_near());
        w.build_cave();
        assert!(w.in_cave());
        assert_eq!(w.biome, Biome::Wall);
        assert_eq!(
            World::cave_kind(Some(crate::wild::GARDEN)),
            (4, Biome::Wall)
        );
        let kinds: Vec<crate::enemy::Kind> = w
            .adv
            .dungeon
            .as_ref()
            .unwrap()
            .rooms
            .iter()
            .flat_map(|r| {
                r.enemies
                    .iter()
                    .chain(r.reserve.iter().flatten())
                    .map(|e| e.0)
            })
            .collect();
        use crate::enemy::Kind;
        assert!(
            kinds.iter().any(|k| matches!(k, Kind::Slug | Kind::Mantis)),
            "정원의 잡몹이 나온다: {kinds:?}"
        );
        w.exit_dungeon();
        assert_eq!(w.adv.place, Place::Wild);
        assert_eq!(w.adv.region, Some(crate::wild::GARDEN));
        // 나오면 어귀 곁 잔디에 선다 — 어귀 바로 밑은 돌담이라 전엔 담 속이었다(QA 0461).
        let stand = |w: &World| {
            let p = w.player.pos;
            assert!(!w.room.is_solid(p, t::PLAYER_RADIUS), "벽 속에 섰다: {p}");
            assert!(p.distance(m) < 30.0, "어귀 곁: {p}");
        };
        stand(&w);
        // 굴에서 쓰러져 깨어도 같은 자리.
        w.player.pos = m + vec2(0.0, -10.0);
        w.build_cave();
        w.respawn_at_save();
        assert_eq!(w.adv.place, Place::Wild);
        stand(&w);
    }

    /// 언덕 굴의 끝방을 실제로 비운다: 끝방 한가운데에 서서 잠긴 채 적이 없으면 `dungeon_rooms`가 열고 구멍을 낸다.
    fn clear_end_room(w: &mut World) {
        let d = w.adv.dungeon.as_mut().unwrap();
        let end = d
            .rooms
            .iter_mut()
            .find(|r| r.kind == crate::dungeon::RoomKind::Boss)
            .unwrap();
        end.visited = true;
        end.enemies.clear();
        end.reserve.clear();
        let (at, mid) = (end.at, end.interior().center());
        w.adv.current_room = at;
        w.player.pos = mid;
        w.player.prev_pos = mid;
        w.enemies.clear();
        w.room.set_doors_locked(true);
        w.adventure_post();
    }

    /// 배운 손(0471, S7b G2): 동행은 굴에 못 들어오지만 낀 이웃은 굴에서도 온다 — 나가면 따라 나오지 않는다.
    #[test]
    fn a_learned_hand_comes_inside_the_cave_too() {
        let mut w = at_mouth();
        w.build_cave();
        w.no_damage = true;
        w.learned_hand = Some(Who::Momo);
        w.hand.fill = 1.0;
        assert_eq!(w.hand_face(), Some(Who::Momo));
        w.tick(&Actions {
            special: true,
            ..Default::default()
        });
        assert!(w.helper.is_some() && w.hand.fill == 0.0);
        w.leave_cave(true);
        assert!(w.helper.is_none());
    }

    /// 숨은 길(0453): 물가 숲에 닿은 기록이면 언덕 굴의 끝방을 비울 때 나가는 구멍과 떨어진 자리에 물구멍이 열리고, 들어가면
    /// 굴을 끝내고 물가 숲 마른 개울의 웅덩이 곁으로 — 완주는 언덕 굴로 세고, 포포가 함께 건너오고, 첫 들판 틱에 찾음.
    /// 물가 숲에 닿기 전엔 열리지 않는다. 물가 숲의 바위 밑 굴에는 없다.
    #[test]
    fn the_end_room_water_hole_comes_out_by_the_waterside_pool() {
        for reached in [false, true] {
            let mut w = at_mouth();
            let mut p = crate::profile::Profile::default();
            if reached {
                crate::ventures::start(&mut p, crate::ventures::get("dry").unwrap());
            }
            w.adv.lore = crate::lore::Lore::of(&p);
            w.build_cave();
            clear_end_room(&mut w);
            // 시작방의 나가기 구멍 + 끝방에 막 열린 구멍(`exit_at`).
            let exits = w.room.grid.as_ref().unwrap().find(Cell::Exit);
            assert_eq!(exits.len(), 2, "끝방의 나가는 구멍은 그대로 열린다");
            let exit = w.exit_at.expect("끝방 구멍");
            assert_eq!(w.burrow_hole().is_some(), reached);
            if !reached {
                continue;
            }
            let hole = w.burrow_hole().unwrap();
            assert!(hole.distance(exit) > 16.0, "나가는 구멍과 떨어져");
            assert!(!w.room.is_solid(hole, 7.0));
            w.player.pos = hole;
            w.player.prev_pos = hole;
            assert_eq!(w.interactable(), Some(Interact::Burrow));
            assert!(w.interact_anchor().is_some(), "말풍선 자리");
            w.adv.events.clear();
            w.use_burrow();
            assert!(w.adv.fade.is_some());
            w.take_way();
            assert_eq!(w.adv.place, Place::Wild);
            assert_eq!(w.adv.region, Some(crate::wild::WATERWOOD));
            assert!(w.cave.is_none() && !w.in_cave());
            assert_eq!(w.player.pos, crate::errands::burrow_arrive());
            assert_eq!(w.adv.save_pos, crate::errands::burrow_arrive());
            assert!(w.npc.is_some(), "포포가 함께");
            assert!(w
                .adv
                .events
                .contains(&AdvEvent::CaveCleared(crate::wild::HILL_FULL)));
            assert!(!w.adv.events.contains(&AdvEvent::BurrowFound));
            w.adv.events.clear();
            w.adv.fade = None;
            w.step(&Actions::default());
            assert!(w.adv.events.contains(&AdvEvent::BurrowFound));
            w.step(&Actions::default());
            assert_eq!(
                w.adv
                    .events
                    .iter()
                    .filter(|e| **e == AdvEvent::BurrowFound)
                    .count(),
                1,
                "한 번만"
            );
        }
        // 물가 숲의 바위 밑 굴은 끝방을 비워도 물구멍이 없다.
        let mut w = World::wild(crate::wild::WATERWOOD, Some('5'));
        let mut p = crate::profile::Profile::default();
        crate::ventures::start(&mut p, crate::ventures::get("dry").unwrap());
        w.adv.lore = crate::lore::Lore::of(&p);
        let m = w.cave_mouth().unwrap();
        w.player.pos = m + vec2(0.0, 10.0);
        w.build_cave();
        clear_end_room(&mut w);
        assert!(w.burrow_hole().is_none());
    }
    /// 2장의 실제 굴 입구와 생성기를 밟되 전투를 흉내 내지 않는 완료 수입 추정.
    /// 물건으로 차는 상자는 반딧불로 셈하지 않는다. 보물·샛길에서 빠뜨린 것은 포함하지 않는다.
    #[test]
    #[ignore]
    fn chapter_two_cave_economy_probe() {
        const RUNS: u64 = 48;
        for (name, region) in [
            ("hill", crate::wild::HILL_FULL),
            ("water", crate::wild::WATERWOOD),
            ("canopy", crate::wild::CANOPY_ROOT),
            ("garden", crate::wild::GARDEN),
        ] {
            let mut rows = Vec::new();
            for seed in 0..RUNS {
                let mut w = World::wild(region, None);
                // 같은 표본을 다시 만들 수 있게 실제 굴 생성에 들어가는 시드를 고정한다.
                w.adv.seed = 13 + seed * 7919;
                w.build_cave();
                let d = w.adv.dungeon.as_ref().expect("굴 어귀가 있는 지도");
                let mut glow = 0.0;
                for r in &d.rooms {
                    let enemies = r.enemies.iter().map(|e| (e.0, 1.0));
                    let reserve = r.reserve.iter().flatten().map(|e| {
                        (
                            e.0,
                            if r.encounter == crate::dungeon::Encounter::Hold {
                                0.7
                            } else {
                                1.0
                            },
                        )
                    });
                    for (kind, weight) in enemies.chain(reserve) {
                        let (lo, hi) = crate::loot::glowbugs_for(kind);
                        glow += (lo + hi) as f32 / 2.0 * crate::tuning::KILL_LOOT_KEEP * weight;
                    }
                    if r.bounty == Some(crate::dungeon::Bounty::Glowbugs) {
                        glow += crate::tuning::BOUNTY_GLOWBUGS as f32;
                    }
                    if r.nook.is_some() {
                        glow += crate::tuning::PASSAGE_GLOWBUGS as f32;
                    }
                }
                rows.push(glow);
            }
            rows.sort_by(f32::total_cmp);
            println!(
                "{name}: {} seeds, mean {:.1}, median {:.1}, p90 {:.1}; lamp {}/{}",
                rows.len(),
                rows.iter().sum::<f32>() / rows.len() as f32,
                rows[rows.len() / 2],
                rows[rows.len() * 9 / 10],
                crate::road_lamps::cost(0).unwrap(),
                crate::road_lamps::cost(1).unwrap(),
            );
        }
    }
}
