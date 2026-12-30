//! 2장 들판의 월드 쪽(`src/wild.rs`의 지도·규칙을 얹는다 — `docs/chapter-2/systems.md` S3·S4·S5):
//! 지역 지도로 월드 만들기, 큰 풀(느려짐·숨기·눕기), 맴도는 바람(밀기), 보이는 적이 깨는 거리, 따라오는 포포, 지키기·털기.

use super::*;
use crate::adventure::AdvEvent;
use crate::heights::Heights;
use crate::species::Behavior;
use crate::ventures::Fact;
use crate::wild::{
    self, Branch, Grass, Guard, GuardEnd, Nest, Raider, Wind, GUARD_MARK, NEST_SITE_MARK, REGIONS,
};

/// 지도의 보이는 적: 자는 채로, 제자리 끈을 달고(가까이 가야 깬다).
fn nest_of(p: &crate::map::Parsed) -> Option<Nest> {
    p.marks
        .iter()
        .find(|(m, _)| *m == NEST_SITE_MARK)
        .map(|&(_, at)| Nest { at, woke: false })
}

fn wild_foes(p: &crate::map::Parsed, region: usize) -> Vec<Enemy> {
    // 수관 마을 층이면 그 층의 잡몹 글자(0385)도.
    let canopy: Vec<(Kind, Vec2)> = if wild::layer_of(Some(region)).is_some() {
        p.marks
            .iter()
            .filter_map(|(m, at)| {
                wild::CANOPY_MOBS
                    .iter()
                    .find(|(c, _)| c == m)
                    .map(|&(_, k)| (k, *at))
            })
            .collect()
    } else if wild::is_ridge(Some(region)) {
        // 바람 너머면 줄지기 거미 글자(0434).
        p.marks
            .iter()
            .filter_map(|(m, at)| {
                wild::RIDGE_MOBS
                    .iter()
                    .find(|(c, _)| c == m)
                    .map(|&(_, k)| (k, *at))
            })
            .collect()
    } else if crate::vines::garden_region(region) {
        // 잊힌 정원 자리면 정원 잡몹 글자(0422).
        p.marks
            .iter()
            .filter_map(|(m, at)| {
                crate::vines::GARDEN_MOBS
                    .iter()
                    .find(|(c, _)| c == m)
                    .map(|&(_, k)| (k, *at))
            })
            .collect()
    } else {
        Vec::new()
    };
    p.enemies
        .iter()
        .copied()
        .chain(canopy)
        .map(|(kind, pos)| {
            let mut e = Enemy::new(kind, pos);
            e.asleep = true;
            e.leash = Some(wild::Leash::new(pos, e.hp));
            e
        })
        .collect()
}

/// 지역 지도에서 막는 것: 수달네 집 · 깊은 물 · (`logs`면) 개울 아래의 통나무 더미.
fn wild_blockers(rows: &[&str], logs: bool) -> Vec<Rect> {
    let mut v = wild::house_blockers(rows);
    v.extend(wild::water_blockers(rows, logs));
    // 수관 마을 밑동의 떨어진 바구니(0384).
    v.extend(
        wild::cells_of(rows, wild::BASKET_MARK)
            .into_iter()
            .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0)),
    );
    // 가지 층 광장의 옛 승강대 틀(M6 — `>`는 다른 지도에선 길목이라 가지 층에서만).
    if rows == REGIONS[wild::BOUGHS].rows {
        v.extend(
            wild::cells_of(rows, wild::LIFT_MARK)
                .into_iter()
                .map(|c| Rect::new(c.x - 12.0, c.y - 6.0, 24.0, 12.0)),
        );
    }
    v
}

/// 작은 거미 곁의 줄(M4-3): 거미마다 `SPIDER_WEB_AT`의 세 매듭 — 벽이나 바람 고리 칸에는 걸지 않는다.
fn spider_webs(room: &Room, foes: &[Enemy]) -> Vec<Vec2> {
    foes.iter()
        .filter(|e| e.kind == Kind::Spider)
        .flat_map(|e| {
            t::SPIDER_WEB_AT
                .iter()
                .map(move |&(x, y)| e.pos + vec2(x, y))
        })
        .filter(|p| {
            !room.is_solid(*p, t::WEB_R) && room.wind.as_ref().is_none_or(|w| w.at(*p).is_none())
        })
        .collect()
}

impl World {
    /// 지역 지도 한 장의 월드. `start`가 있으면 그 표시(`'1'`~`'9'`) 자리에서, 없으면 `P`에서 시작한다(개발 줄).
    /// 들쥐는 자는 채로 놓인다(보이는 적 — 가까이 가야 깬다). 포포가 곁에서 따라온다.
    pub fn wild(region: usize, start: Option<char>) -> World {
        let r = &REGIONS[region];
        let p = crate::map::parse(r.rows);
        let heights = Heights::parse(r.levels, &p.grid);
        let at = start
            .and_then(|c| p.marks.iter().find(|(m, _)| *m == c).map(|(_, at)| *at))
            .unwrap_or(p.start);
        let foes = wild_foes(&p, region);
        let nest = nest_of(&p);
        let mut w = World::empty();
        w.room = Room::from_grid(p.grid, p.props, p.spawn_points);
        w.room.heights = Some(heights);
        w.room.cliff = crate::terrain::Cliff::Wild;
        w.room.grass = Grass::parse(r.rows);
        // 바람 너머(0431): 바람은 허공 틈에만 — 고개에서 내리분다.
        w.room.wind = if wild::is_ridge(Some(region)) {
            Wind::gaps(r.rows)
        } else {
            Wind::parse(r.rows)
        };
        w.room.webs = spider_webs(&w.room, &foes);
        w.room.thorns.extend(wild::thorn_cells(r.rows));
        // 웅덩이 칸 밑도 마른 바닥이다(물 가장자리와 자갈 사이에 풀이 비지 않게 — 물이 위에 그려진다).
        // 깊은 물도 물로 굽는다 — 막는 것은 `wild_blockers`(통나무 더미까지, 쓸려 가기 전).
        w.room.pools = wild::cells_of(r.rows, wild::POOL_MARK);
        w.room.pools.extend(wild::cells_of(r.rows, wild::DEEP_MARK));
        w.room
            .pools
            .extend(wild::cells_of(r.rows, wild::DIVER_MARK));
        // 못(T5, 0367): 배 댈 곳·갈대 칸은 고인 물, 물살 칸은 흐르는 물로 굽는다.
        w.room.pools.extend(wild::cells_of(r.rows, wild::DOCK_MARK));
        w.room.pools.extend(wild::cells_of(r.rows, wild::REED_MARK));
        for (mark, dir) in [(wild::FLOW_EAST, 1.0), (wild::FLOW_WEST, -1.0)] {
            w.room.streams.extend(
                wild::cells_of(r.rows, mark)
                    .into_iter()
                    .map(|c| (c, vec2(dir, 0.0))),
            );
        }
        // 깊은 물은 물 가운데 더 어둡게 굽는다(0368 — 걷는 웅덩이와 막는 물을 밝기로 가른다).
        w.room.deep = wild::deep_cells(r.rows);
        w.room.bed = wild::cells_of(r.rows, wild::BED_MARK);
        w.room.bed.extend(w.room.pools.iter().copied());
        // 수위(0370): 물 묶음 칸 밑은 자갈 바닥(빠지면 드러난다) — 물은 그 위에 묶음마다 겹쳐 그린다.
        w.sluices = wild::Sluices::parse(r.rows);
        // 볕과 자람(0415): 정원의 가림막·덩굴씨. 도랑(덩굴 길) 칸 밑도 흙 바닥으로 — 덩굴은 그 위에 그린다.
        w.vines = crate::vines::Vines::parse(region, r.rows);
        if let Some(s) = w.sluices.as_ref() {
            w.room
                .bed
                .extend(s.basins.iter().flat_map(|b| b.cells.iter().copied()));
        }
        // 다루네 마당(0373): 차오르는 물 칸 밑도 자갈 바닥 — 물은 수위와 같은 틀로 겹쳐 그린다.
        w.lodge = wild::Lodge::parse(r.rows);
        // 어치 토리의 싸움터(0423): 묻을 자리 `*`는 정원 지도에서만 읽는다.
        w.grove = (region == wild::GARDEN)
            .then(|| crate::jay::Grove::parse(r.rows))
            .flatten();
        // 조청 할배의 싸움(0437): 바람 고개의 줄 셋.
        w.pass = (region == wild::PASS)
            .then(|| crate::warden::Pass::parse(r.rows))
            .flatten();
        if let Some(l) = w.lodge.as_ref() {
            w.room
                .bed
                .extend(l.flood.basins.iter().flat_map(|b| b.cells.iter().copied()));
            // 물문 뒤 빠지는 못가(0374)도 밑은 진흙 바닥 — 돌기둥 칸까지.
            if let Some(e) = l.ebb.as_ref() {
                w.room
                    .bed
                    .extend(e.basins.iter().flat_map(|b| b.cells.iter().copied()));
            }
            w.room.bed.extend(l.pillar);
        }
        w.room.bed.extend(w.room.streams.iter().map(|(c, _)| *c));
        w.docks = wild::docks(r.rows);
        w.pond = (!w.docks.is_empty()).then(|| wild::Pond::parse(r.rows));
        let mut walls = wild_blockers(r.rows, true);
        walls.extend(w.lodge.iter().flat_map(|l| l.blockers()));
        // 수관 마을(0384): 줄기 속의 막힌 데는 덩굴 마개(부술 것)로 — 쳐서 뚫는다.
        for c in wild::cells_of(r.rows, wild::PLUG_MARK) {
            w.room.add_prop(crate::room::Prop {
                rect: Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0),
                kind: crate::room::PropKind::Breakable(crate::room::Breakable::Vine),
            });
        }
        // 허공·밧줄 다리(벼랑, S5)와 나무껍질 바닥.
        w.room.set_air(
            wild::cells_of(r.rows, wild::AIR_MARK),
            wild::cells_of(r.rows, wild::BRIDGE_MARK),
        );
        // 바람 고개(0437·0440): 끊긴 줄·아직 놓이지 않은 줄다리는 허공.
        w.warden_air();
        w.room.bark = wild::layer_of(Some(region)).is_some_and(|l| l.bark);
        w.room.ridge = wild::is_ridge(Some(region));
        // 줄기 속(옛 속길)의 벽은 숲이 아니라 나무 속 — 1장 굴처럼 그린 벽으로(숲 가장자리 나무도 세우지 않는다).
        if region == wild::TRUNK {
            w.room.cliff = crate::terrain::Cliff::Drawn;
        }
        walls.extend(w.room.bridge_rails());
        // 바람 고개의 말뚝 셋(0488): 밑동만 막는다(`pass_posts` — 다시 지을 땐 `wild_walls`가 같은 네모를).
        if region == wild::PASS {
            for m in crate::lore::POST_MARKS {
                walls.extend(wild::cells_of(r.rows, m).into_iter().map(Self::post_block));
            }
        }
        w.room.set_blockers(walls);
        w.keeper = wild::Perch::parse(r.rows);
        w.enemies = foes;
        w.guard = guard_of(region, &p.marks);
        w.seeps = seeps_of(&p.marks);
        w.drift = (region == wild::DRIFT)
            .then(|| wild::Drift::parse(r.rows))
            .flatten();
        w.lift = (region == wild::LIFT)
            .then(|| wild::Lift::parse(r.rows))
            .flatten();
        // 떠내려가는 배(0365): 둘레의 깊은 물은 흐른다 — 배가 동쪽으로 가니 물은 서쪽으로(물살 그림 `draw_stream`).
        // 배 밖이라 밀 것은 없다(막힌 칸).
        if w.drift.is_some() {
            let deep = wild::cells_of(r.rows, wild::DEEP_MARK);
            w.room.pools.retain(|c| !deep.contains(c));
            w.room.streams = deep.into_iter().map(|c| (c, vec2(-1.0, 0.0))).collect();
        }
        w.nest = nest;
        w.wild_marks = p.marks.clone();
        w.way_paths = r.way_paths();
        w.way_marks = r.way_marks();
        // 땅속 물길(0429)은 흙길을 굽지 않는다 — 큰 물길 바닥을 지나 숨어 있는 길이다.
        // 언덕으로 건너뛰는 끝 가지(0460)도 — 흙길이 가지 끝까지 닳아 있으면 숨은 길이 숨지 않는다.
        if region == wild::BOUGHS {
            let tip = wild::cells_of(r.rows, crate::errands::BRANCH_MARK);
            w.way_paths
                .retain(|(a, _)| tip.iter().all(|c| c.distance(*a) > 40.0));
        }
        if region == wild::DITCH {
            let drain = wild::cells_of(r.rows, crate::errands::DRAIN_DITCH);
            w.way_paths
                .retain(|(a, _)| drain.iter().all(|c| c.distance(*a) > 40.0));
        }
        w.way_cells = r
            .ways
            .iter()
            .flat_map(|way| wild::cells_of(r.rows, way.mark))
            .map(|c| ((c.x / 16.0).floor() as i32, (c.y / 16.0).floor() as i32))
            .collect();
        // 갈대 칸도 수다의 자리(0369 `water_reeds` — 갈대밭 곁에서 한 번). 지도 글자로는 셀 수 없이 많아 여기서만 붙인다.
        w.wild_marks.extend(
            wild::cells_of(r.rows, wild::REED_MARK)
                .into_iter()
                .map(|c| (wild::REED_MARK, c)),
        );
        w.player.pos = at;
        w.player.prev_pos = at;
        w.adv.place = Place::Wild;
        w.adv.home = Place::Wild;
        w.adv.save_pos = at;
        w.adv.entrance_pos = at;
        w.adv.shown_biome = Some(r.biome);
        w.adv.region = Some(region);
        // 찬 물 묶음(0370)까지 막는 자리에 — 지역 번호가 있어야 지도를 읽는다.
        w.wild_walls();
        // 포포의 자리는 지역 번호(섬 기슭의 배 자리)와 막는 자리가 있어야 정한다(0498).
        let side = w.popo_arrive_off(at);
        w.npc = Some(Npc::standing(Who::Popo, at + side));
        w.vantage = crate::atlas::VANTAGES
            .iter()
            .find(|(reg, _, _)| *reg == region)
            .and_then(|&(_, mark, site)| {
                p.marks
                    .iter()
                    .find(|(m, _)| *m == mark)
                    .map(|(_, at)| (*at, site))
            });
        w.biome = r.biome;
        w.snap_cam();
        w
    }

    /// 마을의 열린 뿌리 문 곁이면 문 앞 자리(말풍선·버튼, `Interact::RootDoor`).
    pub fn root_door_near(&self) -> Option<Vec2> {
        if self.adv.place != Place::Village || !self.adv.village.is_some_and(|v| v.root_door) {
            return None;
        }
        let (x, y) = wild::ROOT_DOOR;
        let at = crate::map::cell_center(x, y) + vec2(0.0, 8.0);
        (at.distance(self.player.pos) < t::INTERACT_RADIUS + 6.0).then_some(at)
    }

    /// 앱이 부른다: 뿌리 문 앞에서 버튼 → 어두워졌다가 길머리로(`Transition::Way`).
    pub fn use_root_door(&mut self) {
        if self.adv.fade.is_some() || self.root_door_near().is_none() {
            return;
        }
        self.adv.way = Some(wild::ROOT_DOOR_WAY);
        self.start_fade(crate::adventure::Transition::Way);
    }

    /// 길목을 밟았나(M2 이음): 들판의 지역 표 길목 글자 칸. 밟으면 어두워졌다가 건너간다(마을 뿌리 문은 버튼 — `use_root_door`).
    pub(crate) fn way_trigger(&mut self) {
        // 꿈(0478)에서는 싸움터를 떠나지 않는다.
        if self.dream || self.adv.fade.is_some() || !self.player.is_alive() || self.fighting() {
            return;
        }
        let p = self.player.pos;
        // 조청 할배(0439, QA): 싸움이 이는 동안(끝의 받아서 걸기까지) 고개를 나가는 길목은 닫힌다 — 지역을 나가면 월드를
        // 새로 지어 싸움이 처음부터였다. 고개 전체가 싸움터다(0437).
        // 마을의 뿌리 문은 밟지 않고 버튼으로(`use_root_door`).
        let way = match self.adv.place {
            Place::Wild => self.adv.region.and_then(|r| REGIONS[r].way_at(p)),
            _ => None,
        }
        // 꼭대기로 오르는 줄사다리(0409)는 연결 자리 셋을 다 묶은 뒤에야 내려온다 — 그 전엔 걷어 올려져 있다.
        .filter(|w| self.way_open(w));
        // 아직 안 풀린 지역으로 가는 길목(0475): 다른 이로는 건너가지 않는다 — 까닭을 한 줄.
        let nail_first = way.is_some_and(|w| !self.walker_may_take(&w));
        if nail_first {
            self.juice.toast = Some((|s| s.walk_nail_first, 2.0));
        }
        if let Some(way) = way.filter(|_| !nail_first) {
            let kind = self.way_transition(&way);
            self.adv.way = Some(way);
            self.start_fade(kind);
        }
        // 전망 자리(P5): 서면 다음 자리가 라미의 지도에 흐리게 보인다 — 한 번만.
        if let Some((at, site)) = self.vantage {
            if p.distance(at) < crate::atlas::VANTAGE_R {
                self.vantage = None;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::Vantage(site));
            }
        }
        // 야영 자리에 닿았다(S2 "감"): 곁에 들어선 순간 한 번.
        let near = self.camp_near().map(|(k, _)| k);
        if near != self.camp_at {
            self.camp_at = near;
            if let Some(i) = near {
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::CampReached(i));
            }
        }
    }

    /// 싸움과 걷어 올린 줄사다리는 통행도 포포의 안내도 멈춘다.
    fn way_open(&self, way: &wild::Way) -> bool {
        !self.warden_fighting()
            && (way.to != wild::Spot::Region(wild::TOP) || self.top_ladder_down())
    }

    /// 지금 걷는 이가 이 길목 너머를 걸을 수 있나(0475): 지역 안의 길은 늘, 다른 자리로 넘어가는 길은 그 자리가 풀렸을 때.
    pub(crate) fn walker_may_take(&self, way: &wild::Way) -> bool {
        let wild::Spot::Region(r) = way.to else {
            return true;
        };
        let (here, there) = (
            crate::lore::site_of(self.adv.region),
            crate::atlas::site_of_region(r),
        );
        here == there
            || there.is_none_or(|s| crate::walkers::may_walk(self.character, s, &self.adv.lore))
    }

    /// 가지 층의 줄사다리가 내려와 있나(0409): `knots`가 끝났으면. 그림(`render/canopy.rs draw_top_ladder`)과 길목이 같이 본다.
    pub fn top_ladder_down(&self) -> bool {
        self.adv.lore.stage("knots") == crate::ventures::Stage::Done
    }

    /// 이 지역의 야영 자리들(S1, 0333): 지도 위 자리가 있는 지역의 모닥불, 지도 글자 순서대로. 길머리의 작은 모닥불은 아니다.
    pub fn camps(&self) -> Vec<Vec2> {
        if self.adv.place != Place::Wild || self.dream {
            return Vec::new();
        }
        let named = self
            .adv
            .region
            .and_then(crate::atlas::site_of_region)
            .is_some_and(|s| crate::atlas::SITES[s].id.is_some());
        if !named {
            return Vec::new();
        }
        self.room
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Campfire)
            .map(|p| p.rect.center())
            .chain(self.shade)
            .collect()
    }

    /// 다른 야영 자리로 건너간다(라미의 샛길, 0354): 그 자리 앞에 서고 포포·동행도 곁에.
    pub fn hop_to(&mut self, camp: usize) {
        let Some(c) = self.camps().get(camp).copied() else {
            return;
        };
        let at = c + vec2(0.0, 18.0);
        self.player.pos = at;
        self.player.prev_pos = at;
        self.adv.save_pos = at;
        self.camp_at = Some(camp);
        let popo = at + self.popo_arrive_off(at);
        let comp = self.companion_arrive_at(at, self.npc.is_some().then_some(popo));
        if let Some(npc) = self.npc.as_mut() {
            npc.pos = popo;
            npc.prev_pos = npc.pos;
        }
        if let Some(c) = self.companion.as_mut() {
            *c = wild::Companion::new(c.who, comp);
        }
        self.trail = Default::default();
        self.snap_cam();
    }

    /// 고르는 일(0354)이 이 지역에 남긴 것: 꽃 둔덕의 호박벌을 이겼으면 호박벌은 없고 그 꽃이 꽃 그늘.
    /// 정원의 사마귀를 이겼으면(0462) 사마귀는 없고 돌담의 헐거운 칸이 트여 있다.
    fn apply_errands(&mut self) {
        if self.adv.region == Some(wild::GARDEN) && self.adv.lore.mantis() {
            self.enemies.retain(|e| e.kind != Kind::Mantis);
            self.mantis_last = None;
            if !self.gap_open {
                self.gap_open = true;
                self.wild_walls();
            }
            return;
        }
        if crate::lore::site_of(self.adv.region) != Some(crate::atlas::HILL) || !self.adv.lore.bee()
        {
            return;
        }
        if let Some(at) = self
            .enemies
            .iter()
            .find(|e| e.kind == Kind::Bumblebee)
            .map(|e| e.origin)
        {
            self.shade = Some(at);
        }
        self.enemies.retain(|e| e.kind != Kind::Bumblebee);
    }

    /// 고르는 일의 자리(0354): 부탁받은 표시 막대에 닿으면, 큰 풀 속의 방울을 밟으면, 꽃 둔덕의 호박벌이 쓰러지면 한 번 알린다
    /// (정원은 모퉁이의 싹, 0427).
    /// 그 뒤는 앱이 기록을 고치고 `sync_lore`로 돌려준다(그 전에 또 알리지 않게 그 자리에서 비켜 둔다).
    pub(super) fn errand_tick(&mut self) {
        if !self.player.is_alive() {
            return;
        }
        // 수달 아이의 조개 목걸이(0448): 아이가 말한 뒤 마른 못가 모퉁이에 닿으면.
        if self.adv.lore.shell() == 1
            && self
                .shell_spot()
                .is_some_and(|at| self.player.pos.distance(at) < 12.0)
            && !self.told(AdvEvent::ShellFound)
        {
            self.juice.audio.play(sfx::Id::Pickup);
            self.adv.events.push(AdvEvent::ShellFound);
            return;
        }
        // 다시 걷기(0465): 지나온 네 곳의 새 길을 처음 밟으면.
        self.rewalk_tick();
        // 물가 숲 생태 조사(0449): 나루 못의 물고기 떼.
        if self.adv.region == Some(wild::FERRY) {
            self.fish_tick();
            return;
        }
        // 수관 생태 조사(0455): 줄기 속 나이테 방.
        if self.adv.region == Some(wild::TRUNK) {
            self.rings_tick();
            return;
        }
        // 바람 너머 생태 조사(0464): 오르막 줄 끝의 씨앗.
        if self.adv.region == Some(wild::CLIMB) {
            self.packs_tick();
            self.seeds_tick();
            return;
        }
        // 어치의 씨앗(0427): 토리가 말한 뒤 정원 담 안쪽 모퉁이의 싹에 닿으면.
        if self.adv.region == Some(wild::GARDEN) {
            let p = self.player.pos;
            if self.adv.lore.lost() == 1
                && self
                    .errand_marks(crate::errands::LOST_MARK)
                    .first()
                    .is_some_and(|at| p.distance(*at) < 12.0)
                && !self.told(AdvEvent::LostSeed)
            {
                self.juice.audio.play(sfx::Id::Pickup);
                self.adv.events.push(AdvEvent::LostSeed);
            }
            self.survey_tick();
            self.mantis_tick();
            return;
        }
        if crate::lore::site_of(self.adv.region) != Some(crate::atlas::HILL) {
            return;
        }
        let p = self.player.pos;
        let l = self.adv.lore;
        if l.paths() == 1 {
            let marks = self.errand_marks(crate::errands::PATH_MARK);
            for (i, at) in marks.into_iter().enumerate() {
                if !l.path_seen(i)
                    && p.distance(at) < t::INTERACT_RADIUS
                    && !self.told(AdvEvent::PathSeen(i))
                {
                    self.adv.events.push(AdvEvent::PathSeen(i));
                }
            }
        }
        if l.charm() == 1
            && self
                .errand_marks(crate::errands::CHARM_MARK)
                .first()
                .is_some_and(|at| p.distance(*at) < 12.0)
            && !self.told(AdvEvent::CharmFound)
        {
            self.juice.audio.play(sfx::Id::Pickup);
            self.adv.events.push(AdvEvent::CharmFound);
        }
        let bee = self
            .enemies
            .iter()
            .find(|e| e.kind == Kind::Bumblebee && e.alive)
            .map(|e| (e.origin, e.pos));
        let gone = std::mem::replace(&mut self.bee_last, bee).filter(|_| bee.is_none());
        if self.shade.is_none() && !l.bee() {
            if let Some((flower, at)) = gone {
                self.shade = Some(flower);
                for _ in 0..crate::errands::BEE_SEEDS {
                    self.push_loot(Loot::spawn(LootKind::Seed, at));
                }
                self.adv.events.push(AdvEvent::BeeDown);
            }
        }
    }

    /// 정원 숨은 싸움(0462): 돌담 굴 뜰을 지키던 사마귀가 쓰러지면 한 번 — 씨앗을 떨구고 알린다(호박벌과 같은 틀).
    fn mantis_tick(&mut self) {
        let mantis = self
            .enemies
            .iter()
            .find(|e| e.kind == Kind::Mantis && e.alive)
            .map(|e| e.pos);
        let gone = std::mem::replace(&mut self.mantis_last, mantis).filter(|_| mantis.is_none());
        if let Some(at) = gone {
            if self.adv.lore.mantis() || self.told(AdvEvent::MantisDown) {
                return;
            }
            for _ in 0..crate::errands::MANTIS_SEEDS {
                self.push_loot(Loot::spawn(LootKind::Seed, at));
            }
            self.adv.events.push(AdvEvent::MantisDown);
        }
    }

    /// 정원 돌담의 헐거운 칸(0462 — 정원 지도에서만, 트인 뒤에도 자리는 남는다: 무너진 돌을 그린다).
    pub fn wall_gap(&self) -> Vec<Vec2> {
        if self.adv.region != Some(wild::GARDEN) {
            return Vec::new();
        }
        wild::cells_of(REGIONS[wild::GARDEN].rows, crate::errands::WALL_GAP_MARK)
    }

    /// 담돌을 밀어 틈을 낸다(0462, `Cue::WallGap`): 막는 칸을 다시 잰다. 그 위에 선 몸은 비킨다(`wild_walls`).
    pub fn open_wall_gap(&mut self) {
        if self.gap_open || self.wall_gap().is_empty() {
            return;
        }
        self.gap_open = true;
        self.wild_walls();
    }

    pub(super) fn told(&self, e: AdvEvent) -> bool {
        self.adv.events.contains(&e)
    }

    /// 물가 숲 생태 조사(0449): 나루의 밤이 끝난 나루 못에 물고기 떼 — 찾은 기록이면 숨은 못에서 맴도는 채로 세운다.
    /// 배를 타고 곁에 가면 포포가 알아보고(`AdvEvent::FishSeen`), 그 뒤 떼는 배가 가까울 때만 다음 자리로 헤엄쳐
    /// 갈대밭 미로 속 숨은 못으로 이끈다. 거기서 맴도는 떼 곁에 배가 닿으면 `AdvEvent::FishFound`.
    fn fish_tick(&mut self) {
        let open = self.adv.place == Place::Wild
            && self.adv.lore.stage("ferry") == crate::ventures::Stage::Done;
        if !open {
            self.school = None;
            return;
        }
        let stage = self.adv.lore.fish();
        let school = self.school.get_or_insert_with(|| {
            if stage >= 2 {
                crate::errands::School::home_now()
            } else {
                crate::errands::School::start()
            }
        });
        // 배에 탔으면 배 한가운데에서 잰다 — 모는 이의 자리(`BOAT_SEATS`)가 바뀌어도 알아보는 거리는 그대로(0495).
        let p = match self.pilot {
            Some(boat) if self.aboard => boat.pos,
            _ => self.player.pos,
        };
        school.tick(p, stage == 1 && self.aboard, t::TICK_DT);
        let near = school.pos.distance(p);
        let home = school.home();
        if stage == 0 && self.aboard && near < t::FISH_NOTICE_R && !self.told(AdvEvent::FishSeen) {
            self.adv.events.push(AdvEvent::FishSeen);
        } else if stage == 1
            && home
            && self.aboard
            && near < t::FISH_FOUND_R
            && !self.told(AdvEvent::FishFound)
        {
            self.juice.audio.play(sfx::Id::Pickup);
            self.adv.events.push(AdvEvent::FishFound);
        }
    }

    /// 수달 아이의 조개 목걸이 자리(0448): 둑 밑 지도에서, 빠지는 못가가 그 칸까지 말랐을 때만.
    pub fn shell_spot(&self) -> Option<Vec2> {
        if self.adv.region != Some(wild::DAM) {
            return None;
        }
        let lodge = self.lodge.as_ref()?;
        let at = lodge.shell_spot()?;
        let wet = lodge
            .ebb
            .as_ref()
            .is_some_and(|e| e.full_cells().any(|c| c == at));
        (!wet).then_some(at)
    }

    /// 이 지도의 그 글자 칸들(지도 글자 차례).
    pub fn errand_marks(&self, mark: char) -> Vec<Vec2> {
        self.wild_marks
            .iter()
            .filter(|(m, _)| *m == mark)
            .map(|(_, at)| *at)
            .collect()
    }

    /// 야영 자리에서 쉰다(모닥불, 0333·0356): 체력이 다 차고, 쓰러지면 여기서 깬다(모닥불 앞).
    pub fn rest_at(&mut self, camp: usize) {
        let Some(c) = self.camps().get(camp).copied() else {
            return;
        };
        self.player.hp = self.player.stats.max_hp;
        self.adv.save_pos = c + vec2(0.0, 18.0);
    }

    /// 쓰러져 깰 때(S1 "쓰러짐의 값"): 보이는 적은 다시 잠든 채 제자리에, 지키기는 처음부터, 포포·동행은 곁에.
    pub(crate) fn wild_respawn(&mut self) {
        let Some(region) = self.adv.region else {
            return;
        };
        let p = crate::map::parse(REGIONS[region].rows);
        self.enemies = wild_foes(&p, region);
        self.room.webs = spider_webs(&self.room, &self.enemies);
        self.guard = guard_of(region, &p.marks);
        // 섬의 구멍은 쓰러지면 처음부터(지키기처럼, S1 "쓰러짐의 값") — 메운 흙도 씻겨 나갔다.
        self.seeps = seeps_of(&p.marks);
        if let Some(d) = self.drift.as_mut() {
            d.logs.clear();
            d.clock = 0.0;
            d.sent = 0;
        }
        if let Some(l) = self.lift.as_mut() {
            l.twigs.clear();
            l.clock = 0.0;
            l.sent = 0;
        }
        self.nest = nest_of(&p);
        // 주인은 기록대로 다시 선다(`sync_keeper` — 깎인 체력도 처음부터).
        if let Some(k) = self.keeper.as_mut() {
            k.asked = false;
            self.yard = None;
        }
        // 어치 싸움터(0423)도 처음으로 — 싹·덩굴 벽·도토리·걷힌 가림막이 남은 채 다시 싸우지 않게(QA).
        self.grove_respawn();
        // 바람 고개(0437)도 처음으로 — 끊긴 줄은 다 걸리고 단계도 처음부터.
        self.pass_respawn();
        self.apply_facts();
        self.sync_keeper();
        let at = self.adv.save_pos;
        // 섬 서쪽 기슭에서 깨면 포포는 얹힌 배 위가 아니라 뭍 쪽에(들어설 때와 같은 규칙).
        // 좁은 길목에서는 곁이 덤불·벽·물이다 — 설 수 있는 곁을 찾는다(`arrive_beside`, 0498).
        let popo = at + self.popo_arrive_off(at);
        let comp = self.companion_arrive_at(at, self.npc.is_some().then_some(popo));
        if let Some(npc) = self.npc.as_mut() {
            npc.pos = popo;
            npc.prev_pos = popo;
        }
        if let Some(c) = self.companion.as_mut() {
            *c = wild::Companion::new(c.who, comp);
        }
    }

    /// 이 지역에 이 일이 이미 일어났나(끝난 사건, 0334).
    pub fn has_fact(&self, f: Fact) -> bool {
        self.adv
            .region
            .is_some_and(|r| self.adv.facts.contains(&(r, f)))
    }

    /// 끝난 사건을 이 지역에 얹는다(0334): 지키기를 끝냈으면 지킬 것을 걷는다. 지역을 지을 때·깰 때·앱이 기록을 넣은 뒤.
    pub fn apply_facts(&mut self) {
        self.apply_errands();
        self.apply_rewalk();
        self.sync_sowing();
        // 물 대는 도랑(0420): 도랑 몫이 끝난 기록이면 갈래 셋에 물이 찬 채.
        self.sync_ditch();
        // 씨앗 굴(0419): 굴 몫이 끝난 기록이면 문 덩굴은 처음부터 걷혀 있다.
        if self.adv.region == Some(wild::SEED_CELLAR) {
            self.wild_walls();
        }
        // 떠내려가는 배의 짐은 다 지킨 그대로 섬에 닿는 장면까지 배에 남는다(0365 — 끝난 지키기는 그림만).
        // 오르는 바구니(0411)도 같다 — 꼭대기에 닿는 장면까지 수수는 도르래 곁에.
        let landing = (self.drift.is_some() || self.lift.is_some())
            && self.guard.as_ref().is_some_and(|g| g.end.is_some());
        if self.adv.region == Some(wild::BOUGHS) {
            // 연결 자리(M6): 지킬 것은 묶을 차례의 말뚝 하나 — 기록이 넘어가면 다음 자리로 옮긴다(지키기 끝의 일은 쓰지 않는다).
            self.sync_knot();
        } else if !landing
            && (self.has_fact(Fact::GuardEnded)
                || crate::lore::guard_gone(self.adv.region, &self.adv.lore))
        {
            self.guard = None;
        }
        // 주인이 주저앉은 지역(0349 · `regions.md` 풀린 뒤): 맴돌던 바람 고리가 사라진다.
        if self.has_fact(Fact::KeeperCalm) {
            self.room.wind = None;
            // 다루가 풀린 둑(0374): 물문이 나 있고 서쪽 못가는 빠진 채.
            if let Some(l) = self.lodge.as_mut() {
                if !l.gate_open {
                    l.open_gate(true);
                }
            }
            // 물문으로 내려온 물이 마른 개울을 다시 흐른다(물가 숲 세 장 — 둑 밑·아랫마을·나루).
            self.let_creek_flow();
            self.wild_walls();
        }
        // 다루의 물벽에 둘이 떠내려가며(W-3) 개울 아래의 통나무 더미도 쓸려 갔다 — 아랫마을에서 나루로 걸어 내려간다.
        if self.has_fact(Fact::Washed) {
            self.wild_walls();
        }
        // 둑 허리를 지나 둑 위에 오른 뒤(`weir` 끝, 0371): 물목 셋은 빠진 그대로 — 둑 위에서 뛰어내려 허리 동쪽 끝에 서도
        // 갇히지 않는다(물목은 묶음의 서쪽 곁이다).
        if self.has_fact(Fact::Climbed) {
            if let Some(s) = self.sluices.as_mut() {
                s.set_all(false);
            }
            self.wild_walls();
        }
        // 길머리 선반·방울 기둥(0374·C-8)은 기록이 세운다 — 기록을 넣은 뒤 막는 칸을 다시 짓는다(QA 0459: 걸어서 판 뒤
        // 벼랑 끝까지·작은 것 위로 지나갔다).
        self.refresh_shelf_walls();
        if self.has_fact(Fact::NestCleared) {
            if let Some(n) = self.nest.take() {
                self.enemies
                    .retain(|e| !e.leash.as_ref().is_some_and(|l| n.holds(l.nest)));
            }
        }
    }

    /// 나들이 이어하기(0333): 적어 둔 지역의 깰 자리에 다시 선다. 마을 모습(`home`)은 돌아갈 때 쓴다.
    /// 지역 번호가 표 밖이면(형식이 어긋남) 그대로 둔다.
    pub fn resume_outing(&mut self, region: usize, at: Vec2, home: crate::village::State) {
        if region >= REGIONS.len() {
            return;
        }
        self.adv.village = None;
        self.adv.left_village = Some(home);
        self.adv.way = Some(wild::Way {
            mark: ' ',
            to: wild::Spot::Region(region),
            arrive: None,
        });
        self.take_way();
        if at != Vec2::ZERO {
            self.player.pos = at;
            self.player.prev_pos = at;
            self.adv.save_pos = at;
            self.wild_respawn();
            self.snap_cam();
        }
    }

    /// 걷는 지도에서 자리를 골라 들어간다(T1): 지도가 열린 동안 멈춰 있던 어두운 전환이 이어지며 그곳으로 건너간다.
    /// 전환이 없으면(시험) 바로 건너간다.
    /// 지도 돌에서 연 지도처럼 전환 밖에서 고르면, 어두워졌다가 건너간다.
    pub fn atlas_enter(&mut self, way: wild::Way) {
        self.adv.way = Some(way);
        if self.adv.fade.is_some() {
            self.take_way();
        } else {
            self.start_fade(crate::adventure::Transition::Way);
        }
    }

    /// 어두운 한가운데: 길목 너머의 장소로 월드를 갈아 끼운다. 걷는 이(플레이어·가방·이야기·통계·설정)는 그대로 데려가고,
    /// 장소에 딸린 것(방·적·이웃·풀·바람·지킬 것)은 새것으로. 마을의 모습은 나가 있는 동안 `left_village`에 들고 다닌다.
    pub(crate) fn take_way(&mut self) {
        let Some(way) = self.adv.way.take() else {
            return;
        };
        if let wild::Spot::Atlas(site) = way.to {
            // 지도는 앱의 장면이다: 월드는 그대로 두고, 지도를 닫으면 설 자리(`arrive`)로 비켜 둔다 —
            // 길목 칸 위에 그대로 두면 닫자마자 다시 밟는다.
            let back = way.arrive.zip(self.adv.region).and_then(|(c, r)| {
                crate::map::parse(REGIONS[r].rows)
                    .marks
                    .iter()
                    .find(|(m, _)| *m == c)
                    .map(|(_, at)| *at)
            });
            if let Some(at) = back {
                self.player.pos = at;
                self.player.prev_pos = at;
                self.adv.save_pos = at;
                if let Some(npc) = self.npc.as_mut() {
                    npc.pos = at + vec2(-24.0, 4.0);
                }
                self.snap_cam();
            }
            self.adv
                .events
                .push(crate::adventure::AdvEvent::AtlasOpen(site));
            return;
        }
        // 언덕 굴 끝방의 물구멍(숨은 길, 0453): 먼저 굴을 끝낸다 — 들판을 돌려받아 포포·동행을 되찾고(그래야 함께 건너간다),
        // 끝방을 다 잡았으면 완주로 센다.
        let burrow = std::mem::take(&mut self.burrowing) && self.in_cave();
        let cleared = self.adv.region.filter(|_| burrow && self.cave_cleared());
        if burrow {
            self.restore_field();
            self.leave_cave(true);
        }
        let home = self.adv.village.or(self.adv.left_village);
        let mut next = match way.to {
            wild::Spot::Village => {
                let Some(v) = home else {
                    return;
                };
                let mut n = World::village(v);
                // 나들이가 끝났다(0333): 앱이 재화를 마을에 맡기고 이어하기를 지운다.
                n.adv.events.push(crate::adventure::AdvEvent::OutingHome);
                let (x, y) = wild::ROOT_DOOR;
                let at = crate::map::cell_center(x, y + 1) + vec2(0.0, 4.0);
                n.player.pos = at;
                n.adv.save_pos = at;
                n
            }
            wild::Spot::Region(r) => {
                let mut n = World::wild(r, way.arrive);
                n.adv.left_village = home;
                if self.adv.village.is_some() {
                    n.adv.events.push(crate::adventure::AdvEvent::OutingBegins);
                }
                n
            }
            wild::Spot::Atlas(_) => return,
        };
        // 수관 가지 층 서쪽 끝 가지(숨은 길, 0460): 언덕 쪽으로 건너뛰어 북동쪽 벼랑길의 잎 더미에 내려앉는다 — 언덕 지도의 글자는
        // 다 쓰여 설 자리는 칸으로. 쉰 자리도 거기(쓰러지면 잎 더미 곁에서).
        let branch =
            self.adv.region == Some(wild::BOUGHS) && way.to == wild::Spot::Region(wild::HILL_FULL);
        let at = if burrow {
            let a = crate::errands::burrow_arrive();
            next.adv.save_pos = a;
            a
        } else if branch {
            let a = crate::errands::branch_arrive();
            next.adv.save_pos = a;
            a
        } else {
            next.player.pos
        };
        std::mem::swap(&mut next.player, &mut self.player);
        std::mem::swap(&mut next.inv, &mut self.inv);
        std::mem::swap(&mut next.story, &mut self.story);
        std::mem::swap(&mut next.stats, &mut self.stats);
        std::mem::swap(&mut next.juice, &mut self.juice);
        std::mem::swap(&mut next.seen, &mut self.seen);
        std::mem::swap(&mut next.debug, &mut self.debug);
        next.character = self.character;
        next.no_damage = self.no_damage;
        next.assist = self.assist;
        next.tell_mul = self.tell_mul;
        next.time = self.time;
        next.here_since = self.time;
        next.adv.fade = self.adv.fade;
        next.adv.dig_winked = self.adv.dig_winked;
        next.adv.facts = std::mem::take(&mut self.adv.facts);
        next.adv.lore = self.adv.lore;
        // 한 수다는 건너도 한 수다다(0357·0390): 새 월드의 빈 목록이면 이미 한 수다가 다시 나왔다.
        next.chatter.said = std::mem::take(&mut self.chatter.said);
        // 물벽에 떠밀려 왔다(W-3 `Cue::Wash`): 닿았다고 알린다 — 앱이 `jam`을 끝내고(통나무 더미도 걷힌다) 장면을 튼다.
        if std::mem::take(&mut self.washing) {
            next.adv
                .events
                .push(crate::adventure::AdvEvent::Venture(Fact::Washed));
        }
        // 땅속 물길(숨은 길, 0429)로 건너왔다: 앱이 걷는 지도의 길을 열고(처음이면) 포포가 한마디.
        let drain = match way.to {
            wild::Spot::Region(r) if r == wild::FERRY => {
                way.arrive == Some(crate::errands::DRAIN_POND_ARRIVE)
            }
            wild::Spot::Region(r) if r == wild::DITCH => {
                way.arrive == Some(crate::errands::DRAIN_DITCH_ARRIVE)
            }
            _ => false,
        };
        if drain {
            next.adv.events.push(crate::adventure::AdvEvent::DrainFound);
        }
        if branch {
            next.adv
                .events
                .push(crate::adventure::AdvEvent::BranchFound);
        }
        if let Some(r) = cleared {
            next.adv
                .events
                .push(crate::adventure::AdvEvent::CaveCleared(r));
        }
        next.burrow_due = burrow;
        next.apply_facts();
        // 밤은 들어선 그 자리의 밤으로 바로(0390): 밤에서 밤으로 건너며 낮으로 번쩍이지 않게.
        next.night = if crate::lore::night_at(crate::lore::site_of(next.adv.region), &next.adv.lore)
        {
            1.0
        } else {
            0.0
        };
        next.player.pos = at;
        next.player.prev_pos = at;
        // 건너온 길목: 포포는 그쪽(플레이어 뒤)에서 따라 들어오고, 그 길목으로는 앞서 가지 않는다.
        let behind = next.adv.region.and_then(|r| {
            REGIONS[r]
                .way_centers()
                .into_iter()
                .filter(|c| c.distance(at) < t::TAIL_LEAD_R)
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        });
        next.trail.behind = behind;
        // 포포는 곁에서 함께 건너온다 — 건너온 쪽(뒤)에서. 그 곁이 막혔으면 설 수 있는 곁으로(`arrive_beside`, 0498).
        let popo = match behind {
            Some(b) => {
                next.arrive_beside(at, (b - at).clamp_length_max(20.0) + vec2(0.0, 4.0), None)
            }
            None => at + next.popo_arrive_off(at),
        };
        if let Some(npc) = next.npc.as_mut() {
            npc.pos = popo;
            npc.prev_pos = npc.pos;
        }
        // 동행(T3)과 맞잡은 손 칸도 함께 건너온다(마을에는 동행이 따라 들어오지 않는다).
        next.hand = self.hand;
        next.learned_hand = self.learned_hand;
        // 바람 고개(0437)에서 건너온 이웃은 고개에 남는다(싸움의 동행 — 기록이 세운 것이 아니다).
        let joiner = self.pass.is_some() && !self.companion_lore;
        if matches!(way.to, wild::Spot::Region(_)) && !joiner {
            let comp = next.companion_arrive_at(at, next.npc.is_some().then_some(popo));
            next.companion = self.companion.map(|c| wild::Companion::new(c.who, comp));
            next.companion_lore = self.companion_lore;
        }
        // 나들이에서 길머리로 돌아왔다(C-8 뒤, 0414): 방울이 한 번 운다 — "다녀왔다고".
        let back_home = matches!(way.to, wild::Spot::Region(r) if r == wild::TRAILHEAD)
            && way.arrive == Some('2')
            && crate::lore::bell_rings(&next.adv.lore);
        if back_home {
            next.bell_wait = Some(t::BELL_DELAY);
        }
        // 조청 할배의 배웅(0472): 마을을 나서면 선반의 끈에 매듭 하나, 돌아오면 푼다.
        if crate::road_lamps::send_off(&next.adv.lore, crate::road_lamps::JOCHEONG)
            && matches!(way.to, wild::Spot::Region(r) if r == wild::TRAILHEAD)
        {
            if self.adv.region.is_none() {
                next.juice.toast = Some((|s| s.toast_knot_tied, 4.0));
            } else if way.arrive == Some('2') {
                next.juice.toast = Some((|s| s.toast_knot_untied, 4.0));
            }
        }
        *self = next;
        self.snap_cam();
    }

    /// 플레이어 틱 전: 큰 풀 안이면 느리게, 풀은 일어서고, 보이는 적이 깨는 거리를 정한다(풀 안에 숨으면 절반).
    /// 밤은 기록의 함수(`lore::night_at`, 0364) — 들어선 첫 틱엔 바로, 그 뒤로는 `NIGHT_FADE`초에 걸쳐 옮긴다.
    /// 장면 안에서는 `Step::Night`가 직접 옮긴다(장면이 도는 동안 월드 틱은 멈춘다).
    fn ease_night(&mut self, dt: f32) {
        let goal = if crate::lore::night_at(crate::lore::site_of(self.adv.region), &self.adv.lore) {
            1.0
        } else {
            0.0
        };
        if self.time - self.here_since <= dt * 2.0 {
            self.night = goal;
        } else {
            let step = dt / t::NIGHT_FADE;
            self.night += (goal - self.night).clamp(-step, step);
        }
    }

    pub(super) fn wild_pre(&mut self, dt: f32) {
        self.player.wade = false;
        if self.adv.place != Place::Wild {
            return;
        }
        self.sync_companion();
        self.sync_keeper();
        self.ease_night(dt);
        self.bell_tick(dt);
        let hidden = self
            .room
            .grass
            .as_ref()
            .is_some_and(|g| g.at(self.player.pos));
        self.player.wade = hidden && self.player.on_foot();
        // 풀을 헤치고 걷는다(0344): 걷는 동안 발치에서 풀잎이 한두 장 날린다 — 흔들림만으로는 잘 안 읽혔다.
        let moving = (self.player.pos - self.player.prev_pos).length_squared() > 0.01;
        let beat = |t: f32| (t / t::GRASS_RUSTLE_EVERY).floor();
        if self.player.wade
            && moving
            && beat(self.time) != beat(self.time - dt)
            && self
                .room
                .grass
                .as_ref()
                .is_some_and(|g| g.standing(self.player.pos))
        {
            let dir = (self.player.pos - self.player.prev_pos).normalize_or_zero();
            clippings(
                &mut self.juice.fx,
                self.player.pos - dir * 4.0,
                -dir * 0.5,
                1,
                &GRASS_CLIPS[..2],
            );
        }
        if let Some(g) = self.room.grass.as_mut() {
            g.tick(dt);
        }
        let wake = if hidden {
            t::WILD_WAKE_GRASS
        } else {
            t::WILD_WAKE
        };
        // 주인이 주저앉은 지역(0331·0334): 약한 적은 피해 간다 — 자는 채로 깨지 않는다(치면 깬다).
        let calm = self.has_fact(Fact::KeeperCalm);
        // 작은 거미(M4-3)는 거리로 깨지 않는다 — 줄에 닿은 플레이어가 곁에 오면 깨어 곧바로 웅크린다.
        let pp = self.player.pos;
        let on_web = self.player.slow;
        for e in &mut self.enemies {
            // 주인(황새)도 거리로 깨지 않는다 — 싸움터에 들어서야(`keeper_tick`).
            e.aggro = if matches!(
                e.kind,
                Kind::Spider | Kind::Stork | Kind::Beaver | Kind::Jay | Kind::Warden
            ) || (calm && e.asleep && e.max_hp <= t::WILD_SHY_HP)
            {
                0.0
            } else if e.kind == Kind::Mantis {
                wake.min(t::MANTIS_WAKE)
            } else if e.kind == Kind::Caterpillar {
                // 송충이(0385)는 곁에 와야 떨어진다(매달린 자리 바로 밑을 지날 때).
                t::CATER_DROP_NEAR
            } else {
                wake
            };
            if e.kind == Kind::Spider
                && e.asleep
                && on_web
                && e.pos.distance(pp) < t::SPIDER_SENSE_R
            {
                e.wake_now();
            }
        }
        self.wasp_turns();
    }

    /// 말벌은 번갈아 찌른다(0385, `regions.md` "셋이 번갈아"): 하나가 겨누거나 찌르는 동안 다른 말벌은 겨누지 않고 돈다.
    /// 같은 틱에 둘이 차례가 되면 먼저 센 하나만.
    pub(super) fn wasp_turns(&mut self) {
        use crate::enemy::State;
        // 하나가 깨면 곁의 무리도 깬다.
        let awake: Vec<Vec2> = self
            .enemies
            .iter()
            .filter(|e| e.alive && e.kind == Kind::Wasp && !e.asleep)
            .map(|e| e.pos)
            .collect();
        for e in self
            .enemies
            .iter_mut()
            .filter(|e| e.kind == Kind::Wasp && e.asleep)
        {
            if awake.iter().any(|a| a.distance(e.pos) < t::WASP_RALLY) {
                e.wake_now();
            }
        }
        let mut busy = self.enemies.iter().any(|e| {
            e.alive
                && e.kind == Kind::Wasp
                && matches!(e.state, State::Windup { .. } | State::Charge { .. })
        });
        for e in self
            .enemies
            .iter_mut()
            .filter(|e| e.alive && e.kind == Kind::Wasp && matches!(e.state, State::Keep))
        {
            if busy {
                e.hold_turn(t::WASP_TURN_GAP);
            } else if e.turn_due(t::TICK_DT * 1.5) {
                busy = true;
            }
        }
    }

    /// 플레이어 틱 뒤: 바람이 걷는 플레이어를 밀고(땅속·뛰는 중은 그대로), 휘두른 자리의 풀이 눕는다.
    pub(super) fn wild_post(&mut self, strike: Option<&Strike>, dt: f32) {
        if self.adv.place != Place::Wild {
            return;
        }
        // 물구멍으로 나온 첫 틱(0453): 굴 완주 장면이 있었으면 그것이 다 돈 뒤다(장면 동안 월드는 멈춘다).
        if std::mem::take(&mut self.burrow_due) {
            self.adv
                .events
                .push(crate::adventure::AdvEvent::BurrowFound);
        }
        let gust = wild::gust(self.time);
        if gust > 0.0 && self.player.on_foot() && self.player.is_alive() {
            if let Some((d, w_strength)) = self
                .room
                .wind
                .as_ref()
                .and_then(|w| w.at(self.player.pos).map(|d| (d, w.strength)))
            {
                // 두두의 깃(0412)이면 절반만 밀린다.
                self.player.pos += d * w_strength * gust * self.player.stats.wind * dt;
                let r = self.player.radius();
                self.room.resolve_circle(&mut self.player.pos, r);
            }
        }
        if let (Some(s), Some(g)) = (strike, self.room.grass.as_mut()) {
            // 휘두른 자리: 원이면 한가운데, 부채꼴이면 앞쪽 가운데.
            let at = match s.shape {
                crate::combat::Shape::Circle { center, .. } => center,
                crate::combat::Shape::Sector { origin, dir, r } => origin + dir * r * 0.6,
            };
            let cut = g.flatten(at);
            if cut > 0 {
                let dir = match s.shape {
                    crate::combat::Shape::Sector { dir, .. } => dir,
                    crate::combat::Shape::Circle { .. } => Vec2::ZERO,
                };
                clippings(
                    &mut self.juice.fx,
                    at,
                    dir,
                    cut * t::GRASS_CLIPPINGS,
                    &GRASS_CLIPS,
                );
                self.juice.audio.play(sfx::Id::Snip);
            }
        }
        if self.dream {
            return;
        }
        self.errand_tick();
        self.banter_tick(dt);
    }

    /// 따라오는 포포(S3): 플레이어가 지나온 자리를 `TAIL_GAP` 뒤에서 그대로 밟는다. 막지도 맞지도 않는다.
    /// 깨어 있는 적이 가까우면 그 자리에 웅크리고(큰 풀밭이면 풀이 가려 준다), 조용해지면 다시 따라온다.
    /// 적 틱 뒤에 부른다(이웃의 `prev_pos`를 거기서 남긴다).
    pub(super) fn tick_tail(&mut self, dt: f32) {
        if self.adv.place != Place::Wild {
            return;
        }
        let pp = self.player.pos;
        let sights = self.sights();
        let crew = self.boat_crew();
        let Some(n) = self.npc.as_mut() else { return };
        // 나룻배(T5, 0367): 포포는 뱃머리 쪽에 앉아 함께 간다.
        if self.aboard {
            if let Some(p) = self.pilot {
                // 배가 돌면 뱃머리 쪽으로 옮겨 앉는다 — 배에 붙은 자리(배 기준)를 서서히 옮긴다(튀지 않게).
                let want = wild::Pilot::seat(Vec2::ZERO, p.face_left, crew).1;
                let off = n.pos - p.prev;
                let off = if off.length() > 24.0 {
                    want
                } else {
                    off + (want - off) * (8.0 * dt).min(1.0)
                };
                n.prev_pos = n.pos;
                n.pos = p.pos + off;
                n.face_left = p.face_left;
            }
            return;
        }
        if self.player.on_foot() {
            self.trail.leave(pp);
        }
        // 건너온 길목 곁을 떠났으면 그 길목도 다시 볼거리다(돌아갈 때는 앞서 간다).
        if self
            .trail
            .behind
            .is_some_and(|b| b.distance(pp) > t::TAIL_LEAD_R * 1.5)
        {
            self.trail.behind = None;
        }
        // 읽는 중(0342): 곁으로 가서 적시고 만진다. 말이 끝난 뒤 플레이어가 멀어지면 다시 뒤따른다.
        if let Some(mut r) = self.reading {
            if r.told && pp.distance(r.at) > t::READ_LEAVE_R {
                self.reading = None;
                self.trail.rejoin(n.pos);
            } else {
                let (to, done) = r.step(n.pos, dt);
                let d = to - n.pos;
                if d.x.abs() > 0.05 {
                    n.face_left = d.x < 0.0;
                }
                if r.here.is_some() {
                    n.face_left = false;
                }
                n.pos = to;
                self.reading = Some(r);
                if done {
                    self.adv
                        .events
                        .push(crate::adventure::AdvEvent::Read(r.read));
                }
                return;
            }
        }
        self.trail.hiding = self
            .enemies
            .iter()
            .any(|e| e.alive && !e.asleep && e.pos.distance(pp) < t::TAIL_HIDE_R);
        if self.trail.hiding {
            return;
        }
        // 볼거리 곁이면 먼저 가서 선다(걸어서 — 충돌 없음). 멀어지면 다시 뒤따른다.
        if let Some((s, _)) = self.trail.ahead {
            if s.distance(pp) > t::TAIL_LEAD_R * 1.5 || !sights.contains(&s) {
                self.trail.rejoin(n.pos);
            }
        }
        if self.trail.ahead.is_none() {
            self.trail.ahead = wild::sight_near(&sights, pp).map(|s| (s, wild::lead_spot(s, pp)));
        }
        let to = if let Some((_, spot)) = self.trail.ahead {
            let d = spot - n.pos;
            let step = t::TAIL_SPEED * dt;
            if d.length() <= step {
                spot
            } else {
                n.pos + d / d.length() * step
            }
        } else {
            self.trail
                .follow(n.pos, t::TAIL_SPEED * dt, t::TAIL_RUN * dt)
        };
        let step = to - n.pos;
        if step.length() > t::TAIL_GAP {
            // 한 번에 따라붙었다: 미끄러져 보이지 않게 그 자리에서 다시 선다.
            n.prev_pos = to;
        }
        if step.x.abs() > 0.05 {
            n.face_left = step.x < 0.0;
        }
        n.pos = to;
    }

    /// 포포가 앞서 가는 볼거리: 닫힌 상자와 이 지역의 길목(글자 칸 덩어리의 가운데).
    pub(super) fn sights(&self) -> Vec<Vec2> {
        let mut out: Vec<Vec2> = self
            .room
            .props
            .iter()
            .filter(|p| matches!(p.kind, PropKind::Chest { opened: false }))
            .map(|p| p.rect.center())
            .collect();
        let behind = self.trail.behind;
        // 실제 들어갈 수 있는 길만. 아직 Naïl이 먼저 가야 하는 지역에 다른 이로 걷는 중이면 포포도 앞서지 않는다.
        out.extend(self.way_marks.iter().filter_map(|(way, at)| {
            (Some(*at) != behind && self.way_open(way) && self.walker_may_take(way)).then_some(*at)
        }));
        // 야영 자리(0333): 포포가 먼저 가서 좌판 펼 자리에 선다.
        out.extend(self.camps());
        // 아직 안 읽은 것(0342): 포포가 먼저 가서 곁에 선다 — 말로 알려 주지 않고 몸으로(A4).
        out.extend(self.reads_here().into_iter().map(|(_, q)| q));
        // 세 곳의 풀(0417): 놓인 씨앗 · 들고 있는 씨앗의 꼬리표 자리.
        out.extend(self.sowing_sights());
        out
    }

    /// 이 지도에 선 사람들(0342, `lore::STANDS`): 기록의 모습(`adv.lore`)대로.
    /// 기록이 정한 동행을 세운다(S11 T3, 0347): 그 자리의 사건이 동행을 부르는데 아직 없으면, 그 이가 서 있던 자리
    /// (둥지 어귀의 모모 `Q`)나 플레이어 곁에 선다. 없애지는 않는다 — 떠나는 것은 그 사건의 장면이 한다(개발 줄의 동행도 그대로).
    pub fn sync_companion(&mut self) {
        if self.adv.place != Place::Wild || self.dream {
            return;
        }
        let Some(site) = crate::lore::site_of(self.adv.region) else {
            return;
        };
        let want = crate::lore::companion_at(site, &self.adv.lore);
        // 기록이 불러 세운 동행은 그 일이 끝나면 물러난다(QA 0424 — 뜰 셋 뒤의 도토가 참나무 곁의 도토와 둘이 되었다).
        if let Some(c) = self.companion {
            if self.companion_lore && want != Some(c.who) {
                self.companion = None;
                self.companion_lore = false;
            } else {
                return;
            }
        }
        let Some(who) = want else {
            return;
        };
        let at = crate::lore::STANDS
            .iter()
            .filter(|s| s.site == site && s.who == crate::lore::Folk::Momo && who == Who::Momo)
            .filter_map(|s| self.wild_mark(s.mark))
            .min_by(|a, b| {
                a.distance(self.player.pos)
                    .total_cmp(&b.distance(self.player.pos))
            })
            .filter(|q| q.distance(self.player.pos) < t::TAIL_FAR)
            .or_else(|| (who == Who::Susu).then(|| self.knot_at()).flatten())
            .unwrap_or(self.player.pos + vec2(16.0, 4.0));
        self.companion = Some(wild::Companion::new(who, at));
        self.companion_lore = true;
    }

    pub fn folk_here(&self) -> Vec<(crate::lore::Folk, Vec2)> {
        if self.dream {
            return Vec::new();
        }
        let Some(site) = crate::lore::site_of(self.adv.region) else {
            return Vec::new();
        };
        let isle = self.boat_isle.then(|| self.isle_boat_at()).flatten();
        // 동행 콩이(0378)는 들판의 사람으로 따로 서지 않는다 — 디딤돌 자리에 가 앉았을 때만 그 자리의 말린 콩이로.
        let kongi_walks = self.companion.is_some_and(|c| c.who == Who::Kongi);
        let seated = self.companion_seated();
        let helping = self
            .helper
            .and_then(|h| crate::hands::HANDS.iter().find(|k| k.who == h.c.who))
            .map(|k| k.folk);
        crate::lore::stands_at(site, &self.adv.lore)
            .filter_map(|(who, c)| {
                if who == crate::lore::Folk::Kongi
                    && kongi_walks
                    && !(seated && c == crate::lore::KONGI_STEP)
                {
                    return None;
                }
                // 배운 손으로 달려와 있는 이웃(0471)은 그동안 제자리에 없다 — 둘로 보이지 않게.
                if helping == Some(who) {
                    return None;
                }
                // 다루(0373)는 마당의 적으로 있는 동안(싸움·주저앉은 채) 사람으로 따로 서지 않는다.
                if who == crate::lore::Folk::Daru
                    && self
                        .enemies
                        .iter()
                        .any(|e| e.alive && e.kind == Kind::Beaver)
                {
                    return None;
                }
                // 날이 샌 섬(0366): 나루지기는 젖은 채 섬 기슭의 배에 걸터앉아 있다(W-4 끝) — 나루로 돌아가면 선착 곁 그대로.
                // 앉는 곳은 배 뒤쪽: 뭍에서 버튼이 미루가 아니라 배를 잡게.
                if who == crate::lore::Folk::Miru {
                    if let Some(b) = isle {
                        return Some((who, b + vec2(t::BOAT_ISLE_SEAT.0, t::BOAT_ISLE_SEAT.1)));
                    }
                }
                // 셋을 다 묶은 뒤(C-3 끝): 도토·수수는 옛 승강대 틀 앞에 선다(가지 층의 제자리 글자일 때만 — 오르는 바구니의
                // 수수는 도르래 곁 그대로, 0411).
                if (who == crate::lore::Folk::Doto && c == crate::lore::DOTO_MARK)
                    || (who == crate::lore::Folk::Susu && c == 'W')
                {
                    if let Some(q) = self.lift_side(who == crate::lore::Folk::Susu) {
                        return Some((who, q));
                    }
                }
                // 바람 고개의 말뚝 곁(B-3, 0436): 말뚝은 칸 한가운데, 사람은 곁에.
                if self.adv.region == Some(wild::PASS) && crate::lore::POST_MARKS.contains(&c) {
                    return self
                        .wild_mark(c)
                        .map(|q| (who, q + super::beyond::post_side(who)));
                }
                // 풀린 뒤(0413): 윗마을 세 쪽은 승강대 앞에 줄을 선다.
                if let crate::lore::Folk::Upper(k) = who {
                    if let Some(q) = self.lift_queue(k) {
                        return Some((who, q));
                    }
                }
                self.wild_mark(c).map(|q| (who, q))
            })
            .chain(self.knot_susu().map(|q| (crate::lore::Folk::Susu, q)))
            .chain(self.top_crew())
            .chain(self.lift_magpies())
            .collect()
    }

    /// 묶을 차례의 연결 자리(가지 층, `knots` 하는 중): 그 말뚝의 자리. 셋을 다 묶었으면·하기 전이면 `None`.
    pub fn knot_at(&self) -> Option<Vec2> {
        if self.adv.region != Some(wild::BOUGHS)
            || self.adv.lore.stage("knots") != crate::ventures::Stage::Doing
        {
            return None;
        }
        let mark = *wild::KNOT_MARKS.get(self.adv.lore.knots_part() as usize)?;
        self.wild_mark(mark)
    }

    /// 연결 자리 하나하나의 말뚝(가지 층 — 그림): (자리, 묶였나). 지키는 동안의 수수 곁 자리는 `knot_at`.
    pub fn knot_posts(&self) -> Vec<(Vec2, bool)> {
        if self.adv.region != Some(wild::BOUGHS) {
            return Vec::new();
        }
        let done = self.adv.lore.stage("knots") == crate::ventures::Stage::Done;
        let part = self.adv.lore.knots_part() as usize;
        wild::KNOT_MARKS
            .iter()
            .enumerate()
            .filter_map(|(i, m)| self.wild_mark(*m).map(|q| (q, done || i < part)))
            .collect()
    }

    /// 지킬 것을 묶을 차례의 말뚝에 맞춘다(M6): 자리가 바뀌었으면 새 지키기, 묶을 것이 없으면 걷는다.
    fn sync_knot(&mut self) {
        match self.knot_at() {
            Some(at) if self.guard.as_ref().is_none_or(|g| g.at != at) => {
                self.guard = Some(Guard::knot(at));
            }
            Some(_) => {}
            None => self.guard = None,
        }
    }

    /// 옛 승강대 틀(가지 층 `>`)의 발 자리 — 그림과 C-3 끝 장면이 쓴다.
    pub fn lift_frame_at(&self) -> Option<Vec2> {
        // `>`는 지도의 표시 글자 목록에 없다(다른 지도에선 길목) — 가지 층 지도에서 바로 찾는다.
        (self.adv.region == Some(wild::BOUGHS))
            .then(|| {
                wild::cells_of(wild::REGIONS[wild::BOUGHS].rows, wild::LIFT_MARK)
                    .first()
                    .copied()
            })
            .flatten()
    }

    /// 윗마을 아이의 그림(0454): 보여 준 것을 그린 나무껍질 판이 광장(가지 층)에 선다 — 발 자리.
    pub fn kid_picture(&self) -> Option<(crate::errands::KidGift, Vec2)> {
        if self.adv.region != Some(wild::BOUGHS) {
            return None;
        }
        let g = self.adv.lore.kid()?;
        let (x, y) = crate::errands::KID_PICTURE;
        let tile = crate::map::TILE;
        Some((
            g,
            vec2((x as f32 + 0.5) * tile, (y as f32 + 0.5) * tile + 6.0),
        ))
    }

    /// 셋을 다 묶은 뒤 틀 앞에 선 자리(동쪽 곁 = 수수, 틀 앞 = 도토). 아직이면 없다.
    fn lift_side(&self, east: bool) -> Option<Vec2> {
        if self.adv.lore.stage("knots") != crate::ventures::Stage::Done {
            return None;
        }
        // 서쪽엔 하늘다람쥐네 집(`H`)이 붙어 있어 도토는 틀 바로 앞, 수수는 틀 동쪽 곁.
        let off = if east {
            vec2(24.0, 12.0)
        } else {
            vec2(-2.0, 20.0)
        };
        self.lift_frame_at().map(|q| q + off)
    }

    /// 수수가 연결 자리에서 줄을 묶고 있는 자리(말뚝 곁 — 들판의 사람으로 선다).
    /// 셋째 자리부터는 수수가 동행으로 따라다니니 말뚝 곁에 서지 않는다(0408).
    fn knot_susu(&self) -> Option<Vec2> {
        if self.adv.lore.knots_part() >= 2 {
            return None;
        }
        self.knot_at().map(|q| q + vec2(12.0, 2.0))
    }

    /// 풀린 뒤 둥지를 다시 짓는 황새의 자리(0352) — 말 걸기. 싸움이 끝난 바로 그 자리에서도(주저앉은 채).
    pub fn keeper_calm_at(&self) -> Option<Vec2> {
        let calm = self.yard.as_ref().is_some_and(|y| y.calm);
        self.enemies
            .iter()
            .find(|e| calm && e.alive && e.spent && e.kind == Kind::Stork)
            .map(|e| e.pos)
    }

    /// 풀려난 무리가 사는 자리(0352, `regions.md` 풀린 뒤 "주민들이 여러 갈래로 다닌다"): 지키기도 끝나고 주인도 풀린
    /// 지역의 지킬 것 자리(땅 층 `4`). 무리는 그림만이다 — 거기서 여러 쪽으로 흩어졌다 돌아온다(`render/wild.rs`).
    pub fn herd_home(&self) -> Option<Vec2> {
        let calm = self.yard.as_ref().is_some_and(|y| y.calm);
        (calm && self.has_fact(Fact::GuardEnded))
            .then(|| self.wild_mark('4'))
            .flatten()
    }

    /// 라미의 판자가 선 자리(H-8 뒤, 0351, `lore::board_at`) — 발 자리(칸 아래끝).
    pub fn board_here(&self) -> Option<Vec2> {
        let site = crate::lore::site_of(self.adv.region)?;
        (crate::lore::board_at(site, &self.adv.lore) && !self.board_down)
            .then(|| self.wild_mark(crate::lore::BOARD_MARK))
            .flatten()
            .map(|q| q + vec2(0.0, 7.0))
    }

    /// 이 지도의 아직 안 읽은 것(0342): (`lore::READS` 번호, 자리). 지금 읽고 있는 것도 뺀다.
    pub fn reads_here(&self) -> Vec<(usize, Vec2)> {
        if self.dream {
            return Vec::new();
        }
        let Some(site) = crate::lore::site_of(self.adv.region) else {
            return Vec::new();
        };
        crate::lore::unread_at(site, &self.adv.lore)
            .filter(|(i, _)| self.reading.is_none_or(|r| r.read != *i))
            .filter_map(|(i, c)| self.wild_mark(c).map(|q| (i, q)))
            .collect()
    }

    pub(crate) fn wild_mark(&self, c: char) -> Option<Vec2> {
        self.wild_marks
            .iter()
            .find(|(m, _)| *m == c)
            .map(|(_, q)| *q)
    }

    /// 읽을 것 곁에서 버튼(0342): 포포가 곁으로 가서 읽는다. 다 읽으면 `AdvEvent::Read`. 포포가 없거나 이미 읽는 중이면 아무것도.
    pub fn begin_read(&mut self, read: usize) {
        if self.npc.is_none() || self.reading.is_some_and(|r| !r.told) {
            return;
        }
        let Some(at) = self
            .reads_here()
            .into_iter()
            .find(|(i, _)| *i == read)
            .map(|(_, q)| q)
        else {
            return;
        };
        self.reading = Some(wild::Reading::new(read, at));
        self.trail.ahead = None;
    }

    /// 개미 굴 터(0335) 한 틱 — 적 틱 뒤: 다가가면 굴 터의 개미가 다 깨고, 다 쓰러지면 씨앗을 남기고 끝(`Fact::NestCleared`).
    /// 멀리 달아나면 개미는 제자리로 돌아가 다시 잔다(보이는 적의 끈) — 굴 터는 깬 채로, 남은 개미를 다 잡아야 끝난다.
    pub(super) fn nest_tick(&mut self) {
        let Some(n) = self.nest else { return };
        let mine = |e: &Enemy| e.leash.as_ref().is_some_and(|l| n.holds(l.nest));
        if !n.woke {
            if self.player.is_alive() && self.player.pos.distance(n.at) < t::NEST_WAKE_R {
                for e in self.enemies.iter_mut().filter(|e| mine(e)) {
                    e.asleep = false;
                }
                self.nest = Some(Nest { woke: true, ..n });
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice.feel.add_trauma(t::ENEMY_ARRIVE_SHAKE);
            }
            return;
        }
        if self.enemies.iter().any(|e| e.alive && mine(e)) {
            return;
        }
        self.nest = None;
        for _ in 0..t::NEST_REWARD_SEEDS {
            self.push_loot(Loot::spawn(LootKind::Seed, n.at));
        }
        self.juice.audio.play(sfx::Id::Unbind);
        self.adv
            .events
            .push(crate::adventure::AdvEvent::Venture(Fact::NestCleared));
        if let Some(r) = self.adv.region {
            self.adv.facts.push((r, Fact::NestCleared));
        }
    }

    /// 지키기(S4) 한 틱 — 적 틱 뒤: 다가가면 시작, 제 시각에 물결이 솟고(털기는 절반까지), 털기가 다 파헤치면 버팀 −1.
    /// 끝나면 남은 무리는 흩어진다 — 지켜 냈으면 무리가 씨앗을 내놓고, 털렸으면 빈 자리만 남는다(진행은 된다, 다시 하기 없음).
    pub(super) fn guard_tick(&mut self, dt: f32) {
        // 사건이 있는 지도면 그 사건이 시작된 뒤에만(언덕: 모모와 함께 들어선 뒤, 0347).
        let open = crate::lore::guard_open(self.adv.region, &self.adv.lore);
        let Some(g) = self.guard.as_mut() else { return };
        if g.end.is_some() {
            g.advance(dt, 0);
            return;
        }
        if open && g.begin(self.player.pos) {
            self.juice.audio.play(sfx::Id::Rumble);
            self.juice.feel.add_trauma(t::ENEMY_ARRIVE_SHAKE);
            // 연결 자리(C-3): 수수가 줄을 묶기 시작한다 — 앱이 그 자리의 짧은 장면을 튼다.
            if self.adv.region == Some(wild::BOUGHS) {
                // 셋째 자리(0408): 수수가 "내가 줄을 걸면 네가 당겨" — 손 칸을 채워 바로 해 보게 한다(H-4의 가르침처럼, 0347).
                if self.companion.is_some_and(|c| c.who == Who::Susu) {
                    self.hand.fill = 1.0;
                }
                self.adv.events.push(crate::adventure::AdvEvent::GuardBeat(
                    crate::adventure::GuardBeat::Knot,
                ));
            }
            // 오르는 바구니(C-6, 0411): 바구니가 뜨자마자 말벌 떼 — 수수의 "하필 지금!".
            if self.adv.region == Some(wild::LIFT) {
                self.adv.events.push(crate::adventure::AdvEvent::GuardBeat(
                    crate::adventure::GuardBeat::Lift,
                ));
            }
        }
        if !g.live() {
            return;
        }
        let at = g.at;
        let water = crate::lore::site_of(self.adv.region) == Some(crate::atlas::WATER);
        let canopy = self.adv.region == Some(wild::BOUGHS);
        // 오르는 바구니(0411)도 수관 마을의 무리 — 곁가지에서 실을 타고 떨어지는 송충이가 줄을 갉고, 말벌 떼가 덮친다.
        let canopy_mobs = canopy || self.adv.region == Some(wild::LIFT);
        // 줄에 걸린 것들(B-2, 0433): 새끼 거미 떼가 줄을 타고 내려온다 — 털기도 막아서기도 새끼 거미.
        let spiders = self.adv.region == Some(wild::CLIMB);
        let mut waves = Vec::new();
        while let Some(w) = g.due_wave() {
            waves.push(w);
        }
        let deck = self
            .drift
            .as_ref()
            .map(|d| d.deck)
            .or(self.lift.as_ref().map(|l| l.deck));
        for (n, raid) in waves {
            let turn = self.time * 1.7;
            for i in 0..n {
                let pos = match deck {
                    Some(deck) => boat_spawn(deck, at, i, n, turn.fract()),
                    None => guard_spawn(
                        &self.room,
                        at,
                        turn + i as f32 * std::f32::consts::TAU / n as f32,
                    ),
                };
                // 털러 오는 것은 개미(털기의 기본, 0337), 나머지는 풍뎅이(M4-3 — `regions.md` herd "개미·풍뎅이 물결").
                // 나루의 밤(0364): 물가 숲의 잡몹(`chapter-2.md` 물가 숲 "가재·소금쟁이를 다시 쓰되 땅 위 물가의 것으로") — 가재가 털고 소금쟁이가 막아선다.
                // 연결 자리(C-3 "송충이들이 실을 타고 내려온다"): 송충이가 감은 줄을 갉고, 말벌이 막아선다.
                let (raider, fighter) = if spiders {
                    (Kind::Spiderling, Kind::Spiderling)
                } else if water {
                    (Kind::Crayfish, Kind::Strider)
                } else if canopy_mobs {
                    (Kind::Caterpillar, Kind::Wasp)
                } else {
                    (Kind::Ant, Kind::Beetle)
                };
                let kind = if i < raid { raider } else { fighter };
                let mut e = Enemy::new(kind, pos);
                e.raid = Some(Raider::new(i < raid, e.hp));
                if canopy_mobs || spiders {
                    // 위 가지에서 실을 타고 내려온다(송충이 — 줄기 속의 그 등장, 말벌은 날아든다).
                    e.arrive(crate::enemy::Entry::Drop, t::BURROW_ARRIVE);
                } else if deck.is_some() {
                    // 물에서 배 위로 뛰어오른다(T4 "물가 것들이 뛰어오른다"): 떨어지며 내려앉고, 배 밖 물에 물보라.
                    e.arrive(crate::enemy::Entry::Drop, t::BURROW_ARRIVE);
                    let side = if pos.y < at.y { -1.0 } else { 1.0 };
                    splash(&mut self.juice.fx, pos + vec2(0.0, side * 18.0), 6, 50.0);
                } else {
                    e.arrive(crate::enemy::Entry::Burrow, t::BURROW_ARRIVE);
                }
                self.enemies.push(e);
            }
            let next = self.guard.as_ref().map_or(0, |g| g.next_wave);
            if next > 1 {
                self.juice.toast = Some((|s| s.enc_wave_next, 2.0));
            }
            // 둘째 물결(H-4): 동행이 "아래에서 띄워 봐, 내가 찰게" — 맞잡은 손 칸을 채워 바로 해 보게 한다(0347).
            if next == 2 && self.companion.is_some() {
                self.hand.fill = 1.0;
                self.adv.events.push(crate::adventure::AdvEvent::GuardBeat(
                    crate::adventure::GuardBeat::Teach,
                ));
            }
        }
        // 털기: 파헤치는 자리는 `RAID_DIGGERS`까지(먼저 닿은 차례).
        let mut digging = self
            .enemies
            .iter()
            .filter(|e| e.alive && e.raid.is_some_and(|r| r.digging().is_some()))
            .count();
        let mut broke = 0;
        for e in self.enemies.iter_mut().filter(|e| e.alive) {
            let Some(r) = e.raid.as_mut() else { continue };
            let was = r.digging().is_some() as usize;
            let may_dig = digging - was < t::RAID_DIGGERS;
            if r.step(e.hp, e.pos.distance(at), may_dig, dt) {
                broke += 1;
            }
            digging = digging - was + r.digging().is_some() as usize;
        }
        let alive = self
            .enemies
            .iter()
            .filter(|e| e.alive && e.raid.is_some())
            .count();
        let Some(g) = self.guard.as_mut() else { return };
        for _ in 0..broke {
            g.broke();
        }
        let end = g.advance(dt, alive);
        if broke > 0 {
            clods(&mut self.juice.fx, at, 5, GUARD_GRASS, 50.0);
            self.juice.audio.play(sfx::Id::Break);
            self.juice.feel.add_trauma(t::GUARD_BREAK_SHAKE);
        }
        let Some(end) = end else { return };
        self.adv
            .events
            .push(crate::adventure::AdvEvent::Venture(Fact::GuardEnded));
        // 연결 자리는 셋이라 지역에 "지키기 끝"을 얹지 않는다 — 다음 자리는 기록이 고른다(`sync_knot`).
        if let Some(r) = self.adv.region.filter(|_| !canopy) {
            self.adv.facts.push((r, Fact::GuardEnded));
        }
        // 싸움이 끝났다: 남은 무리는 흙 속으로 흩어진다(아무것도 떨어뜨리지 않는다).
        let (gone, stay): (Vec<Enemy>, Vec<Enemy>) = std::mem::take(&mut self.enemies)
            .into_iter()
            .partition(|e| e.alive && e.raid.is_some());
        self.enemies = stay;
        for e in gone {
            clods(&mut self.juice.fx, e.pos, 6, DIRT, 60.0);
            puff(&mut self.juice.fx, e.pos, 2, self.biome.dust(), 8.0, 0.5);
        }
        match end {
            GuardEnd::Held => {
                if self.drift.is_some() || self.lift.is_some() {
                    // 배는 곧 섬에 얹히고 장면이 넘어간다(0365): 바닥에 흩지 않고 바로 손에 — 짐 위로 반짝임만.
                    self.inv.seeds += t::GUARD_REWARD_SEEDS as u32;
                    self.juice.fx.push(ring(at, 2.0, 16.0, 0.3, SEED));
                    self.juice.audio.play(sfx::Id::Glowbug);
                } else {
                    for _ in 0..t::GUARD_REWARD_SEEDS {
                        self.push_loot(Loot::spawn(LootKind::Seed, at));
                    }
                }
                self.juice.audio.play(sfx::Id::Unbind);
            }
            GuardEnd::Lost => {
                puff(&mut self.juice.fx, at, 6, GUARD_GRASS, 7.0, 0.6);
                self.juice.audio.play(sfx::Id::WallHit);
            }
        }
    }
}

impl World {
    /// 나룻배 곁이면 그 자리(말풍선·버튼, `Interact::Boat`, 0365): 탈 곳이 있을 때만(`lore::boat_trip`) —
    /// 나루는 선착 끝의 배(`BOAT_MARK`), 떠내려가는 배는 뱃머리. 싸움 한가운데에는 없다.
    pub fn boat_near(&self) -> Option<Vec2> {
        // 장대로 모는 배(T5, 0367): 타고 있으면 댈 곳에 닿았을 때 내려설 땅, 아니면 배 곁에서 배.
        if let Some(p) = self.pilot {
            if self.aboard {
                return p.dock(&self.docks).map(|d| d.land);
            }
            if self.fighting() {
                return None;
            }
            return (p.pos.distance(self.player.pos) < t::BOARD_REACH).then_some(p.pos);
        }
        self.boat_dest()?;
        if self.fighting() {
            return None;
        }
        let at = self.boat_at()?;
        (at.distance(self.player.pos) < t::INTERACT_RADIUS + 8.0).then_some(at)
    }

    /// 배에 오르는 자리: 떠내려가는 배의 뱃머리 · 섬 기슭에 얹힌 배(날이 샌 뒤, 0366) · 선착 끝의 배.
    fn boat_at(&self) -> Option<Vec2> {
        if let Some(d) = self.drift.as_ref() {
            return Some(d.bow());
        }
        if self.boat_isle {
            return self.isle_boat_at();
        }
        self.errand_marks(wild::BOAT_MARK).into_iter().next()
    }

    /// 섬 기슭에 얹힌 나룻배의 자리(나루 지도의 `3` 서쪽, 0365) — 그림·말 걸기·배에 오르기가 같이 쓴다.
    pub fn isle_boat_at(&self) -> Option<Vec2> {
        (self.adv.region == Some(wild::FERRY))
            .then(|| self.wild_mark('3'))
            .flatten()
            .map(|q| q + vec2(t::BOAT_ISLE_OFF.0, t::BOAT_ISLE_OFF.1))
    }

    /// 막 들어선(또는 쓰러져 다시 선) 자리 `at`에서 포포가 서는 곁(플레이어 기준 — 늘 서쪽 뒤). 그 자리가 설 수 없는 데면
    /// (`arrive_beside` — 나루 섬 서쪽 기슭의 얹힌 배 위, 덤불·벽·깊은 물·허공) 반대쪽부터 찾는다.
    fn popo_arrive_off(&self, at: Vec2) -> Vec2 {
        self.arrive_beside(at, vec2(-24.0, 4.0), None) - at
    }

    /// 막 들어선(또는 쓰러져 다시 선) 자리 `at`에서 동행이 서는 곁(동쪽 앞). 포포(`popo`)와 겹치지 않게.
    pub(super) fn companion_arrive_at(&self, at: Vec2, popo: Option<Vec2>) -> Vec2 {
        self.arrive_beside(at, vec2(16.0, 4.0), popo)
    }

    /// 들어서거나 다시 서는 자리 `at` 곁에 따라온 이를 세울 자리(0498): 바라는 곁 `want`에 설 수 없으면 — 벽·덤불·깊은 물
    /// (막는 자리 `wild_walls`까지)·허공·다른 단·플레이어와 사이가 막힌 데·섬 기슭에 얹힌 배 위(`isle_boat_at`, 0496)·
    /// 먼저 선 이 `avoid`의 자리 — 반대 옆 · 위아래 · 더 가까운 곁 차례로 찾고, 다 안 되면 `at`(플레이어 자리, 걸으면 따라 나온다).
    /// 전엔 늘 `at + want`라 좁은 길목에서는 덤불 속에 섰고, 따라오는 걸음으로도 못 빠져나오는 자리가 있었다.
    pub(super) fn arrive_beside(&self, at: Vec2, want: Vec2, avoid: Option<Vec2>) -> Vec2 {
        let boat = self.isle_boat_at();
        let free = |q: Vec2| {
            !self.room.is_solid(q, t::ARRIVE_BODY)
                && !self.room.over_air(q)
                && self.room.same_level(at, q)
                && self.room.clear_line(at, q)
                && !boat.is_some_and(|b| {
                    let d = q - b;
                    d.x.abs() < t::BOAT_HALF.0 + 12.0 && d.y.abs() < 12.0
                })
                && !avoid.is_some_and(|a| a.distance(q) < t::ARRIVE_APART)
        };
        let (x, y) = (want.x, want.y);
        let n = x.abs().max(y.abs());
        [
            vec2(x, y),
            vec2(-x, y),
            vec2(x, -y),
            vec2(-x, -y),
            vec2(0.0, n),
            vec2(0.0, -n),
            vec2(x * 0.5, y),
            vec2(-x * 0.5, y),
            vec2(0.0, n * 0.5),
            vec2(0.0, -n * 0.5),
        ]
        .into_iter()
        .map(|off| at + off)
        .find(|q| free(*q))
        .unwrap_or(at)
    }

    /// 배를 타고 갈 곳: 기록이 정한 길(`lore::boat_trip`), 아니면 구멍을 다 막아 날이 샌 섬에서 나루의 선착으로(0366 —
    /// 미루가 장대로 민다. 기록은 이미 "날이 샘"이라 기록만으로는 배가 섬에 있는 줄 모른다).
    fn boat_dest(&self) -> Option<(usize, char)> {
        if self.boat_isle && self.adv.lore.stage("ferry") == crate::ventures::Stage::Done {
            return Some((wild::FERRY, '4'));
        }
        crate::lore::boat_trip(self.adv.region, &self.adv.lore)
    }

    /// 앱이 부른다: 배 곁에서 버튼 → 탄다·내린다.
    pub fn use_boat(&mut self) {
        if self.adv.fade.is_some() || self.boat_near().is_none() {
            return;
        }
        if self.pilot.is_some() {
            self.board_or_land();
        } else {
            self.take_boat();
        }
    }

    /// 못의 나룻배가 있어야 하는가(T5, 0367): 배 댈 곳이 있는 지도 · 나루의 밤이 끝남 · 배가 섬 기슭에 얹혀 있지 않음.
    /// 처음 있어야 할 때 플레이어에게 가장 가까운 댈 곳에 매어 둔다 — 자리는 기록에 적지 않는다.
    fn sync_pilot(&mut self) {
        let want = self.adv.place == Place::Wild
            && self.pond.is_some()
            && !self.boat_isle
            && self.adv.lore.stage("ferry") == crate::ventures::Stage::Done;
        if !want {
            self.pilot = None;
            self.aboard = false;
            return;
        }
        if self.pilot.is_none() {
            let pp = self.player.pos;
            self.pilot = self
                .docks
                .iter()
                .min_by(|a, b| a.land.distance(pp).total_cmp(&b.land.distance(pp)))
                .map(|d| wild::Pilot::at(d.at));
        }
    }

    /// 한 틱(`step`이 플레이어보다 먼저): 타고 있으면 걷는 입력으로 배를 몰고 true — 그 틱의 플레이어 입력은 멈춘다.
    pub(super) fn pilot_tick(&mut self, a: &crate::input::Actions, dt: f32) -> bool {
        self.sync_pilot();
        if self.boat_glide.is_some() {
            self.glide_tick(dt);
        }
        if !self.aboard {
            return false;
        }
        let (Some(p), Some(pond)) = (self.pilot.as_mut(), self.pond.as_ref()) else {
            self.aboard = false;
            return false;
        };
        let bumped = p.steer(a.move_dir, pond, dt);
        let (at, vel) = (p.pos, p.vel);
        if bumped {
            self.juice.audio.play(sfx::Id::WallHit);
            splash(
                &mut self.juice.fx,
                at + vec2(vel.x.signum() * 14.0, 2.0),
                4,
                30.0,
            );
        }
        // 고물 뒤로 이는 물거품(움직일 때만, 빠를수록 자주).
        let speed = vel.length();
        if speed > 12.0 {
            let every = (0.5 - speed / t::BOAT_SPEED * 0.35).max(0.12);
            if (self.time / every).floor() != ((self.time - dt) / every).floor() {
                let back = at - vel.normalize_or_zero() * 15.0 + vec2(0.0, 4.0);
                splash(&mut self.juice.fx, back, 2, 14.0);
            }
        }
        true
    }

    /// 배에 동행이 같이 탔나(0496): 셋이면 모는 이가 가운데로 당겨 앉는다(`Pilot::seats`).
    pub fn boat_crew(&self) -> bool {
        self.companion.is_some()
    }

    /// 탄 이를 배에 붙인다(`tick_player`가 플레이어를 움직인 뒤): 장대를 쥐고 선 자리, 틱 사이는 배와 함께 잇는다.
    pub(super) fn pin_aboard(&mut self) {
        if !self.aboard {
            return;
        }
        let Some(p) = self.pilot else { return };
        let crew = self.boat_crew();
        let (stand, _) = wild::Pilot::seat(p.pos, p.face_left, crew);
        let (was, _) = wild::Pilot::seat(p.prev, p.face_left, crew);
        self.player.pos = stand;
        self.player.prev_pos = was;
        self.player.face_left = p.face_left;
    }

    /// 배에 오르기 · 댈 곳에서 내리기(T5, 0367 — 버튼 `Interact::Boat`).
    fn board_or_land(&mut self) {
        let Some(mut p) = self.pilot else { return };
        if self.aboard {
            let Some(d) = p.dock(&self.docks).copied() else {
                return;
            };
            if let Some(i) = self.docks.iter().position(|q| q.at == d.at) {
                self.adv.events.push(AdvEvent::Docked(i));
            }
            p.moor(d.at);
            self.pilot = Some(p);
            self.aboard = false;
            self.player.pos = d.land;
            self.player.prev_pos = d.land;
            if let Some(n) = self.npc.as_mut() {
                let side = (d.land - d.at).normalize_or_zero();
                let q = d.land + side * 10.0 + vec2(-side.y, side.x) * 12.0;
                let q = if self.room.is_solid(q, 4.0) {
                    d.land
                } else {
                    q
                };
                n.pos = q;
                n.prev_pos = q;
                self.trail.rejoin(q);
            }
            self.juice.audio.play(sfx::Id::Splash);
            splash(&mut self.juice.fx, d.land, 6, 34.0);
        } else {
            p.vel = Vec2::ZERO;
            self.pilot = Some(p);
            self.boat_glide = None;
            self.aboard = true;
            self.pin_aboard();
            self.player.prev_pos = self.player.pos;
            self.juice.audio.play(sfx::Id::Splash);
            splash(&mut self.juice.fx, p.pos, 6, 34.0);
        }
    }

    /// 배로 간다(0365): 기록이 정한 곳(`lore::boat_trip`)으로 어두워졌다가 — 장면(`Cue::Boat`)과 버튼이 같은 길.
    pub(crate) fn take_boat(&mut self) {
        let Some((region, arrive)) = self.boat_dest() else {
            return;
        };
        self.juice.audio.play(sfx::Id::Splash);
        splash(&mut self.juice.fx, self.player.pos, 8, 50.0);
        self.adv.way = Some(wild::Way {
            mark: ' ',
            to: wild::Spot::Region(region),
            arrive: Some(arrive),
        });
        self.start_fade(crate::adventure::Transition::Way);
    }

    /// 둑 위의 물벽에 쓸려 나루로 간다(W-3 끝 `Cue::Wash`, 0360) — 도착한 월드가 `Fact::Washed`. 장면을 건너뛰어도 이것만은 한다.
    pub(crate) fn wash_away(&mut self) {
        self.washing = true;
        self.adv.way = Some(wild::Way {
            mark: ' ',
            to: wild::Spot::Region(wild::FERRY),
            arrive: Some('1'),
        });
        self.start_fade(crate::adventure::Transition::Way);
    }

    /// 지역의 막는 자리를 다시 짓는다: 집·깊은 물·(쓸려 가기 전) 통나무 더미 + 찬 물 묶음 칸(0370).
    /// 개울에 물이 돈다(0374): 이 지도의 마른 바닥을 물로 덮는다(한 번). 다루가 풀린 뒤 짓는 월드와 물문이 열리는 순간.
    pub(crate) fn let_creek_flow(&mut self) {
        if self.creek.is_none() {
            if let Some(r) = self.adv.region {
                self.creek = wild::Sluices::creek(REGIONS[r].rows);
            }
        }
    }

    /// 둑 밑 가지 더미가 한 단 줄었다(0413 — 수관 마을의 흥정 값, `lore::heap_paid`).
    pub fn branch_heap_paid(&self) -> bool {
        crate::lore::heap_paid(&self.adv.lore)
    }

    /// 걸린 가지를 걷어 쌓은 더미(0374 — 풀린 뒤 둑 밑 한쪽, `lore::BRANCHES_MARK`): 발 자리.
    pub fn branch_heap(&self) -> Option<Vec2> {
        if !self.has_fact(Fact::KeeperCalm) {
            return None;
        }
        self.wild_mark(crate::lore::BRANCHES_MARK)
    }

    /// 길머리의 선반(0374 — 물가 숲을 푼 뒤 `pillar`, `lore::shelf_at`): 발 자리.
    pub fn shelf_here(&self) -> Option<Vec2> {
        let site = crate::lore::site_of(self.adv.region)?;
        crate::lore::shelf_at(site, &self.adv.lore)
            .then(|| self.wild_mark(crate::lore::SHELF_MARK))
            .flatten()
    }

    /// 길머리 선반이 선 들판이면 막는 칸을 다시 짓는다(선반·방울 기둥·선반 앞의 작은 것 — `wild_walls`). 들판에서 들어온 굴 안은
    /// 들판의 막는 칸을 쓰지 않으니 건드리지 않는다. 앱이 기록을 넣은 뒤(`sync_lore`)·`apply_facts`가 부른다.
    pub fn refresh_shelf_walls(&mut self) {
        if self.adv.place == crate::adventure::Place::Wild && self.shelf_here().is_some() {
            self.wild_walls();
        }
    }

    /// 길머리 선반 곁의 윗마을 방울(C-8, 0414 — `lore::bell_at`): 방울이 매달린 고리 자리(방울 끈 끝). 선반 오른쪽에 선
    /// 작은 기둥의 팔 끝이다(`render/wild.rs draw_shelf`).
    pub fn bell_here(&self) -> Option<Vec2> {
        let site = crate::lore::site_of(self.adv.region)?;
        if !crate::lore::bell_at(site, &self.adv.lore) {
            return None;
        }
        self.shelf_here().map(|c| c.round() + vec2(22.0, -19.0))
    }

    /// 방울을 친다(C-8 `Cue::Bell` · 나들이에서 돌아온 길머리): 맑은 한 소리와 반짝임, 그림은 `bell_rung`부터 흔들린다.
    pub(crate) fn ring_bell(&mut self) {
        let Some(at) = self.bell_here() else {
            return;
        };
        self.bell_rung = self.time;
        self.juice.audio.play(crate::sfx::Id::Bell);
        for k in 0..2 {
            let mut g = super::fx::glint(
                at + vec2(-3.0 + 7.0 * k as f32, 6.0 - 3.0 * k as f32),
                WHITE,
                0.4,
            );
            g.time = -0.15 * k as f32;
            self.juice.fx.push(g);
        }
    }

    /// 나들이에서 돌아와 `BELL_DELAY` 뒤에 방울이 한 번 운다(C-8 뒤, `take_way`가 세운다).
    fn bell_tick(&mut self, dt: f32) {
        let Some(left) = self.bell_wait.as_mut() else {
            return;
        };
        *left -= dt;
        if *left <= 0.0 {
            self.bell_wait = None;
            self.ring_bell();
        }
    }

    pub(crate) fn wild_walls(&mut self) {
        let Some(r) = self.adv.region else {
            return;
        };
        let mut v = wild_blockers(REGIONS[r].rows, !self.has_fact(Fact::Washed));
        if let Some(s) = self.sluices.as_ref() {
            v.extend(
                s.full_cells()
                    .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0)),
            );
            v.extend(s.latches.iter().map(|l| {
                let (hx, hy) = t::LATCH_HALF;
                Rect::new(l.at.x - hx, l.at.y - hy, hx * 2.0, hy * 2.0)
            }));
        }
        if let Some(l) = self.lodge.as_ref() {
            v.extend(l.blockers());
        }
        v.extend(self.vine_walls());
        v.extend(self.grove_walls());
        if let Some(c) = self.branch_heap() {
            v.push(Rect::new(c.x - 11.0, c.y - 4.0, 22.0, 10.0));
        }
        if let Some(c) = self.shelf_here() {
            v.push(Rect::new(c.x - 10.0, c.y - 2.0, 20.0, 6.0));
            // 선반 앞 땅의 작은 것(E-2c, 0447 — `render/wild.rs draw_shelf`: 판 가운데에서 11px 간격, 발은 판 아래 7~11px)
            // 위에 서지 않게 그 줄도 막는다(QA 0459 — 판 곁을 지나 작은 것 위에 섰다).
            let n = crate::lore::site_of(self.adv.region)
                .map(|site| crate::lore::smalls_on_shelf(site, &self.adv.lore).len())
                .unwrap_or(0);
            if n > 0 {
                let half = 11.0 * (n as f32 - 1.0) / 2.0 + 6.0;
                v.push(Rect::new(c.x - half, c.y + 2.0, half * 2.0, 10.0));
            }
        }
        // 씨앗 굴(0419): 정원의 흙 둔덕(구멍 칸 위 — 앞과 옆으로 들어간다) · 굴 안의 문 덩굴(꼬리표 셋 전)과 항아리 줄.
        // 둔덕 그림은 40×25(0490) — 문 위쪽 둔덕을 그림 너비만큼 막는다.
        if let Some(c) = self.cellar_mouth() {
            v.push(Rect::new(c.x - 18.0, c.y - 18.0, 36.0, 11.0));
        }
        if self.cellar_gate_shut() {
            v.extend(
                self.cellar_gate()
                    .into_iter()
                    .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0)),
            );
        }
        if let Some(c) = self.cellar_shelf() {
            v.push(Rect::new(c.x - 17.0, c.y - 4.0, 34.0, 12.0));
        }
        // 정원 돌담의 헐거운 칸(0462): 사마귀를 이기기 전엔 담 그대로.
        if !self.gap_open {
            v.extend(
                self.wall_gap()
                    .into_iter()
                    .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0)),
            );
        }
        // 참나무(0418): 밑동 둘레만 — 가지 밑은 지나간다.
        if let Some(c) = self.oak_here() {
            v.push(Rect::new(c.x - 10.0, c.y - 2.0, 20.0, 10.0));
        }
        // 방울 기둥(C-8): 선반 오른쪽의 가는 기둥 — 발밑만.
        if let Some(b) = self.bell_here() {
            v.push(Rect::new(b.x - 6.0, b.y + 16.0, 4.0, 4.0));
        }
        // 바람 고개의 말뚝 셋(0488): 밑동만.
        v.extend(
            self.pass_posts()
                .into_iter()
                .map(|(c, _)| Self::post_block(c)),
        );
        // 밧줄 다리의 난간(QA 0465 — 수관의 다리, 다시 걷기의 새 다리 포함).
        v.extend(self.room.bridge_rails());
        // 다시 걷기(0465): 나루의 징검돌·정원 도랑의 디딤돌 칸은 막지 않는다.
        let v = self.carve_new_path(v);
        self.room.set_blockers(v);
    }

    /// 콩이를 디딤돌로 둑 위에 오른다(0371, `Cue::Climb` — 장면 W-5b 끝): 둑 위의 `lore::KONGI_TOP`에 서고 포포·동행도 곁에.
    /// 처음이면 `Fact::Climbed`(`weir` 끝).
    pub fn climb_weir(&mut self) {
        let Some(top) = self.wild_mark(crate::lore::KONGI_TOP) else {
            return;
        };
        self.player.pos = top;
        self.player.prev_pos = top;
        if let Some(n) = self.npc.as_mut() {
            n.pos = top + vec2(-20.0, 2.0);
        }
        if let Some(c) = self.companion.as_mut() {
            c.pos = top + vec2(16.0, 2.0);
        }
        clods(&mut self.juice.fx, top + vec2(0.0, 6.0), 6, DIRT, 50.0);
        self.juice.audio.play(sfx::Id::Step);
        if !self.has_fact(Fact::Climbed) {
            self.adv
                .events
                .push(crate::adventure::AdvEvent::Venture(Fact::Climbed));
        }
    }

    /// 수위(0370): 바뀌는 묶음의 물결(예고)과, 차오르기 시작한 묶음 위의 몸을 마른 칸으로 민다.
    pub(super) fn sluice_tick(&mut self, dt: f32) {
        let Some(s) = self.sluices.as_mut() else {
            return;
        };
        let step = s.tick(dt);
        // 물결이 이는 묶음: 칸 몇에서 잔물결(소리는 친 때 한 번 — `hit_latches`).
        let ripples: Vec<Vec2> = s
            .basins
            .iter()
            .filter(|b| b.rippling())
            .flat_map(|b| b.cells.iter().copied())
            .collect();
        if !step.filled.is_empty() || !step.drained.is_empty() {
            self.wild_walls();
        }
        let tick = (self.time * 60.0) as u32;
        for (k, c) in ripples.into_iter().enumerate() {
            if (tick + k as u32 * 7).is_multiple_of(19) {
                self.juice.fx.push(ring(c, 2.0, 8.0, 0.35, SPLASH));
            }
        }
        for i in step.filled {
            let cells = self
                .sluices
                .as_ref()
                .map(|s| s.basins[i].cells.clone())
                .unwrap_or_default();
            let mid = cells.iter().copied().sum::<Vec2>() / cells.len().max(1) as f32;
            self.juice.audio.play(sfx::Id::Splash);
            splash(&mut self.juice.fx, mid, 10, 70.0);
            let wet = |p: Vec2| cells.iter().any(|c| (p - *c).abs().max_element() < 8.0);
            if wet(self.player.pos) {
                if let Some(to) = self.dry_near(self.player.pos) {
                    self.player.pos = to;
                    self.player.prev_pos = to;
                }
            }
            let outs: Vec<(usize, Vec2)> = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| e.alive && wet(e.pos))
                .filter_map(|(k, e)| self.dry_near(e.pos).map(|to| (k, to)))
                .collect();
            for (k, to) in outs {
                self.enemies[k].pos = to;
            }
            if let Some(c) = self.companion.as_ref().map(|c| c.pos).filter(|p| wet(*p)) {
                if let Some(to) = self.dry_near(c) {
                    if let Some(c) = self.companion.as_mut() {
                        c.pos = to;
                    }
                }
            }
        }
        for i in step.drained {
            let mid = self
                .sluices
                .as_ref()
                .map(|s| {
                    let b = &s.basins[i];
                    b.cells.iter().copied().sum::<Vec2>() / b.cells.len().max(1) as f32
                })
                .unwrap_or_default();
            self.juice.audio.play(sfx::Id::Splash);
            splash(&mut self.juice.fx, mid, 6, 40.0);
        }
    }

    /// `p`에서 가장 가까운 걸을 수 있는 칸 가운데(`SLUICE_PUSH_CELLS` 안, 같은 단 먼저). 없으면 `None`.
    pub(super) fn dry_near(&self, p: Vec2) -> Option<Vec2> {
        let (cx, cy) = ((p.x / 16.0).floor() as i32, (p.y / 16.0).floor() as i32);
        let n = t::SLUICE_PUSH_CELLS;
        let mut best: Option<(f32, Vec2)> = None;
        for dy in -n..=n {
            for dx in -n..=n {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 {
                    continue;
                }
                let c = crate::map::cell_center(x as usize, y as usize);
                if self.room.is_solid(c, 5.0) {
                    continue;
                }
                let same = self.room.same_level(p, c);
                let d = c.distance(p) + if same { 0.0 } else { 1000.0 };
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, c));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// 타 하나가 물목에 닿으면(0370): 그 묶음이 바뀌기 시작한다 — 한 스윙은 한 물목을 한 번. 탄(도토의 씨앗)도 친다.
    pub(crate) fn hit_latches(&mut self, s: &crate::combat::Strike) {
        let Some(sl) = self.sluices.as_mut() else {
            return;
        };
        let mut hit = Vec::new();
        for i in 0..sl.latches.len() {
            let at = sl.latches[i].at;
            if s.shape.overlaps_circle(at, t::LATCH_R) && sl.hit(i, s.sp_key()) {
                hit.push(at);
            }
        }
        for at in hit {
            self.juice.audio.play(sfx::Id::DrillWall);
            self.juice.feel.add_trauma(t::GUARD_BREAK_SHAKE);
            clods(&mut self.juice.fx, at, 6, DIRT, 60.0);
            self.juice.fx.push(ring(at, 3.0, 14.0, 0.25, SPLASH));
        }
    }

    /// 섬의 솟는 구멍(0366): 나루의 밤 셋째 토막(`lore::seeps_open`)에 섬에 들면 열리고(`AdvEvent::SeepOpen` — 앱이 장면),
    /// 열린 구멍마다 물것이 솟고(땅에서 솟기 — 나타나는 동안 안 맞는다) 물기둥이 선다(플레이어는 `hit_player`).
    /// 셋 다 막으면 남은 물것은 물속으로 흩어지고(아무것도 떨어뜨리지 않는다) `Fact::Dawn` — 날이 샌다.
    pub(super) fn seep_tick(&mut self, dt: f32, _deaths: &mut Vec<(Vec2, Kind)>) {
        if !crate::lore::seeps_open(self.adv.region, &self.adv.lore) {
            return;
        }
        let Some(sp) = self.seeps.as_mut() else {
            return;
        };
        if sp.done() {
            return;
        }
        if sp.clock.is_none() {
            if self.adv.fade.is_none() && sp.begin(self.player.pos) {
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice.feel.add_trauma(t::ENEMY_ARRIVE_SHAKE);
                self.adv.events.push(crate::adventure::AdvEvent::SeepOpen);
            }
            return;
        }
        let holes: Vec<Vec2> = sp.holes.iter().map(|h| h.at).collect();
        let foes = self
            .enemies
            .iter()
            .filter(|e| e.alive && holes.contains(&e.origin))
            .count();
        let Some(sp) = self.seeps.as_mut() else {
            return;
        };
        let step = sp.step(dt, foes);
        for (k, at) in step.spawn.into_iter().enumerate() {
            // 물가의 것(나루의 밤 물결과 같은 둘): 가재·소금쟁이를 번갈아.
            let kind = if (self.stats.kills as usize + k).is_multiple_of(2) {
                Kind::Crayfish
            } else {
                Kind::Strider
            };
            let mut e = Enemy::new(kind, at);
            e.origin = at;
            e.arrive(crate::enemy::Entry::Burrow, t::BURROW_ARRIVE);
            splash(&mut self.juice.fx, at, 6, 50.0);
            self.enemies.push(e);
        }
        for at in step.gush {
            splash(&mut self.juice.fx, at, 12, 90.0);
            self.juice
                .fx
                .push(ring(at, 4.0, t::SEEP_GUSH_R, 0.3, SPLASH));
            self.juice.audio.play(sfx::Id::Splash);
        }
    }

    /// 타 하나가 섬의 구멍에 닿으면 흙을 메운다(0366): 한 스윙은 한 구멍을 한 번. 센 타(강타·솟구치기·드릴·발 구르기·
    /// 여는 타)는 흙 둘. 도토의 탄도 메운다(던진 씨앗이 흙을 친다). 셋 다 막히면 끝.
    pub(crate) fn plug_seeps(&mut self, s: &crate::combat::Strike) {
        if !crate::lore::seeps_open(self.adv.region, &self.adv.lore) {
            return;
        }
        let Some(sp) = self.seeps.as_mut() else {
            return;
        };
        if !sp.live() {
            return;
        }
        use crate::combat::StrikeKind as K;
        let heavy = s.crush
            || matches!(
                s.kind,
                K::Heavy | K::Emerge | K::Drill | K::DrillWall | K::Stomp | K::Burst
            );
        // 다루의 이빨 조각(0412): 한 번에 두 배로 메운다.
        let breaker = self.player.stats.breaker >= 2.0;
        let mut filled = Vec::new();
        for i in 0..sp.holes.len() {
            let at = sp.holes[i].at;
            if !s.shape.overlaps_circle(at, t::SEEP_HOLE_R) {
                continue;
            }
            if let Some(shut) = sp.plug(i, s.sp_key(), heavy, breaker) {
                filled.push((at, shut));
            }
        }
        let done = sp.done();
        for (at, shut) in filled {
            clods(
                &mut self.juice.fx,
                at,
                if shut { 12 } else { 6 },
                DIRT,
                80.0,
            );
            if shut {
                self.juice.fx.push(ring(at, 3.0, 18.0, 0.3, DIRT));
                self.juice.audio.play(sfx::Id::DrillWall);
                self.juice.feel.add_trauma(t::GUARD_BREAK_SHAKE);
            } else {
                self.juice.audio.play(sfx::Id::Claw(0));
            }
        }
        if !done {
            return;
        }
        // 다 막았다: 솟은 물것은 물속으로 흩어진다(아무것도 떨어뜨리지 않는다 — KB room-variety "정리된 적").
        let holes: Vec<Vec2> = self
            .seeps
            .as_ref()
            .map(|sp| sp.holes.iter().map(|h| h.at).collect())
            .unwrap_or_default();
        let (gone, stay): (Vec<Enemy>, Vec<Enemy>) = std::mem::take(&mut self.enemies)
            .into_iter()
            .partition(|e| e.alive && holes.contains(&e.origin));
        self.enemies = stay;
        for e in gone {
            splash(&mut self.juice.fx, e.pos, 6, 50.0);
        }
        self.boat_isle = true;
        self.juice.audio.play(sfx::Id::Unbind);
        self.adv
            .events
            .push(crate::adventure::AdvEvent::Venture(Fact::Dawn));
    }

    /// 떠내려가는 배의 통나무(T4, 0365): 짐을 지키는 동안만 흐르는 쪽에서 오고, 배를 가로지르며 걸린 적을 친다 —
    /// 무리를 통나무 줄로 끄는 수. 플레이어에 닿는 것·받아치기는 `hit_player`.
    pub(super) fn drift_tick(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let Some(end) = self.guard.as_ref().filter(|g| g.live()).map(|g| g.time) else {
            return;
        };
        let Some(d) = self.drift.as_mut() else { return };
        if d.step(dt, end) > 0 {
            // 굴러 들어오는 순간: 뱃전에 부딪는 소리·물보라(흐르는 쪽 가장자리).
            if let Some(l) = d
                .logs
                .iter()
                .filter(|l| l.rolling())
                .max_by(|a, b| a.x.total_cmp(&b.x))
            {
                splash(&mut self.juice.fx, vec2(d.deck.1.x, l.y), 8, 60.0);
            }
            self.juice.audio.play(sfx::Id::Splash);
            self.juice.feel.add_trauma(t::GUARD_BREAK_SHAKE * 0.5);
        }
        for l in d.logs.iter().filter(|l| l.rolling()) {
            for e in self.enemies.iter_mut() {
                if !e.alive
                    || !e.hittable()
                    || e.flying()
                    || e.flash > 0.0
                    || !l.touches(e.pos, e.radius())
                {
                    continue;
                }
                // 굴러가는 쪽(서)으로, 줄 밖으로 비켜 밀린다.
                let side = if e.pos.y < l.y { -1.0 } else { 1.0 };
                let away = vec2(-1.0, side).normalize();
                e.hurt(
                    t::LOG_ENEMY_DAMAGE,
                    away,
                    t::LOG_ENEMY_KNOCK,
                    t::LOG_ENEMY_STUN,
                );
                clods(&mut self.juice.fx, e.pos, 4, BARK, 60.0);
                self.juice.audio.play(sfx::Id::WallHit);
                if !e.alive {
                    enemy_down(
                        &mut self.juice.fx,
                        &mut self.juice.audio,
                        &mut self.juice.feel,
                        &mut self.stats.kills,
                        deaths,
                        e,
                        enemy_color(e.kind),
                    );
                }
            }
        }
    }
}

impl World {
    /// 주인(황새)이 기록대로 서 있게 한다(0349, `lore::keeper_at`): 없을 때면 걷고, 있을 때면 자리에 하나 —
    /// 기다리는 동안·싸움 전엔 둥지 앞에서 자고, 풀린 뒤엔 외나무에 주저앉아 있다. 지도에 주인 자리가 없으면 그대로.
    pub fn sync_keeper(&mut self) {
        let Some(k) = self.keeper else { return };
        let kind = self.keeper_kind();
        let state = crate::lore::keeper_at(crate::lore::site_of(self.adv.region), &self.adv.lore);
        // 꼭대기의 까치 내외(0409)는 둘 — `world/magpie.rs`.
        if self.is_duo() {
            self.sync_magpies(state);
            return;
        }
        let have = self.enemies.iter().position(|e| e.kind == kind);
        let calm = state == crate::lore::Keeper::Calm || self.has_fact(Fact::KeeperCalm);
        // 다루(0373)는 풀린 뒤 적이 아니다 — 마당의 사람(`Folk::Daru`)으로 선다. 주저앉은 채의 적은 싸움이 끝난
        // 그 월드에서만 남는다(장면 W-7이 그 자리에서 시작한다).
        if state == crate::lore::Keeper::Away
            || (kind == Kind::Beaver && calm && have.is_none_or(|i| !self.enemies[i].spent))
        {
            if let Some(i) = have {
                self.enemies.remove(i);
            }
            self.yard = None;
            return;
        }
        if have.is_none() {
            let mut e = Enemy::new(kind, k.at);
            e.guard = Some(k.nest);
            e.asleep = true;
            e.facing = vec2(0.0, 1.0);
            e.apply_knots(self.knots, self.tell_mul);
            if let Some(hp) = self.keeper_hp_once.take() {
                e.hp = hp.clamp(1, e.max_hp);
            }
            if calm {
                // 풀린 뒤(0352): 주저앉은 채가 아니라 둥지 앞에서 가지를 다시 끼운다(칸 `STORK_TWIG` — 자는 표시 없음).
                e.hp = 0;
                e.spent = true;
                e.state = crate::enemy::State::Rest { time: 0.0 };
                // 어치(0423)는 참나무 가지(`&`)에 앉아 있다.
                if kind == Kind::Jay {
                    e.pos = k.nest;
                    e.prev_pos = k.nest;
                    if let Some(g) = self.grove.as_mut() {
                        g.calm = true;
                        g.told = true;
                    }
                }
            }
            // 조청 할배(0440)는 줄다리 한끝(`6`)에 앉아 다리 쪽을 본다.
            if calm && kind == Kind::Warden {
                if let Some(at) = self.wild_mark(wild::WARDEN_SEAT) {
                    e.pos = at;
                    e.prev_pos = at;
                    e.facing = vec2(1.0, 0.0);
                    e.seated = true;
                }
            }
            self.enemies.push(e);
        }
        if kind == Kind::Stork && self.yard.is_none() {
            self.yard = Some(wild::Yard {
                calm,
                ..Default::default()
            });
        }
        self.sync_pass(calm);
    }

    /// 주인이 깨어 싸우는 중인가(싸움 한가운데 — 길목·저장을 피한다).
    pub fn keeper_awake(&self) -> bool {
        let kind = self.keeper_kind();
        self.enemies.iter().any(|e| {
            e.alive && (e.kind == kind || super::magpie::is_magpie(e.kind)) && !e.asleep && !e.spent
        })
    }

    /// 이 지도의 주인은 누구인가: 다루네 마당(`wild::Lodge`)이 있으면 비버 다루(0373), 어치의 묻을 자리(`jay::Grove`)가 있으면
    /// 어치 토리(0423), 까치 자리가 둘이면 까치 내외(0409 — 먼저 나서는 마리로 센다), 아니면 황새 두두(0349).
    pub fn keeper_kind(&self) -> Kind {
        if self.lodge.is_some() {
            Kind::Beaver
        } else if self.grove.is_some() {
            Kind::Jay
        } else if self.pass.is_some() {
            Kind::Warden
        } else if self.is_duo() {
            Kind::Mari
        } else {
            Kind::Stork
        }
    }

    /// 외나무 마루(0349) 한 틱: 기다리는 주인 앞(싸움터 안)에 서면 한 번 `KeeperNear`(앱이 H-5를 틀고 `stork`를 시작),
    /// 싸움이면 싸움터에 들어설 때 깨고, 떠나면 둥지로 돌아가 다시 잔다(깎인 체력은 그대로, 떨어진 가지는 치운다).
    pub(super) fn keeper_tick(&mut self) {
        let Some(k) = self.keeper else { return };
        if self.adv.place != Place::Wild || !self.player.is_alive() {
            return;
        }
        // 꿈(0478)의 주인은 1장의 꿈처럼 잠깐 뒤에 깨고, 그 뒤로는 다시 자지 않는다(실이 둘러 있어 떠날 수 없다).
        if self.dream {
            if self.time >= t::DREAM_WAKE {
                let p = self.player.pos;
                for e in self.enemies.iter_mut().filter(|e| e.asleep && !e.spent) {
                    e.wake_now();
                    e.facing = (p - e.pos).normalize_or(vec2(0.0, 1.0));
                }
            }
            return;
        }
        let state = crate::lore::keeper_at(crate::lore::site_of(self.adv.region), &self.adv.lore);
        if self.is_duo() {
            self.magpie_keep(state);
            return;
        }
        if self.pass.is_some() {
            self.warden_keep(state);
            return;
        }
        let p = self.player.pos;
        match state {
            crate::lore::Keeper::Waiting => {
                if k.inside(p) && !k.asked {
                    if let Some(k) = self.keeper.as_mut() {
                        k.asked = true;
                    }
                    self.adv.events.push(crate::adventure::AdvEvent::KeeperNear);
                }
            }
            crate::lore::Keeper::Fighting => {
                let kind = self.keeper_kind();
                let Some(e) = self
                    .enemies
                    .iter_mut()
                    .find(|e| e.alive && e.kind == kind && !e.spent)
                else {
                    return;
                };
                if e.asleep && k.inside(p) {
                    e.wake_now();
                    e.facing = (p - e.pos).normalize_or(vec2(0.0, 1.0));
                } else if !e.asleep && k.left(p) {
                    e.pos = k.at;
                    e.prev_pos = k.at;
                    e.vel = Vec2::ZERO;
                    e.asleep = true;
                    e.facing = vec2(0.0, 1.0);
                    e.state = crate::enemy::State::Rest { time: 0.0 };
                    if let Some(y) = self.yard.as_mut() {
                        y.branches.clear();
                        y.laid = false;
                        y.pricked = false;
                    }
                    self.grove_reset();
                }
            }
            crate::lore::Keeper::Away | crate::lore::Keeper::Calm => {}
        }
    }

    /// 황새 두두(P4) 한 틱 — 지키기 뒤, 적 이벤트 앞: 지난 틱의 쓸기·가지 닿기를 비우고, 가지를 떨어뜨리고, 날갯바람이 바람막이
    /// 밖의 걷는 플레이어를 민다(다치지 않는다 — 가장자리 가시덤불에 닿으면 덤불이 찌른다). 반 아래의 바람은 풀 무더기를 하나 눕힌다.
    /// 황새가 주저앉으면 바람 고리가 그치고 깃이 흩날린다.
    pub(super) fn stork_tick(&mut self, dt: f32) {
        let Some(y) = self.yard.as_mut() else { return };
        y.sweeps.clear();
        y.thuds.clear();
        for b in &mut y.branches {
            if b.lands_within(dt) {
                y.thuds.push(b.pos);
            }
            b.time += dt;
        }
        y.branches.retain(|b| !b.gone());
        let thuds = y.thuds.clone();
        if y.junk {
            for at in thuds {
                self.junk_thud(at);
            }
            return;
        }
        for at in thuds {
            clods(&mut self.juice.fx, at, 5, BARK, 45.0);
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::ENEMY_ARRIVE_SHAKE);
        }
        let Some(s) = self
            .enemies
            .iter()
            .find(|e| e.alive && e.sp().behavior == Behavior::Stork)
        else {
            return;
        };
        let (spent, roused, gust, at) = (s.spent, s.roused, s.gusting(), s.pos);
        let Some(y) = self.yard.as_mut() else { return };
        if spent {
            if !y.calm {
                y.calm = true;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::Venture(Fact::KeeperCalm));
                if let Some(r) = self.adv.region {
                    self.adv.facts.push((r, Fact::KeeperCalm));
                }
                y.branches.clear();
                self.room.wind = None;
                burst(&mut self.juice.fx, at, 14, FEATHER, 60.0);
                self.juice.audio.play(sfx::Id::Unbind);
            }
            return;
        }
        let Some(d) = gust else {
            y.laid = false;
            y.pricked = false;
            return;
        };
        if roused && !y.laid {
            y.laid = true;
            if let Some(c) = self
                .room
                .grass
                .as_mut()
                .and_then(|g| g.lay_nearest(self.player.pos))
            {
                puff(&mut self.juice.fx, c, 6, GRASS_CHAFF, 12.0, 0.6);
            }
        }
        let p = self.player.pos;
        if self.player.on_foot()
            && self.player.is_alive()
            && !y.pricked
            && !wild::sheltered(p, d, self.room.grass.as_ref(), &y.branches)
        {
            let was = self.player.pos;
            let r = self.player.radius();
            self.player.pos += d * t::STORK_GUST_PUSH * self.player.stats.wind * dt;
            if let Some(k) = self.keeper.as_ref().filter(|k| k.inside(was)) {
                self.player.pos = k.hold(self.player.pos, r);
            }
            self.room.resolve_circle(&mut self.player.pos, r);
            let rr = r + t::THORN_R;
            let q = self.player.pos;
            y.pricked = self
                .room
                .thorns
                .iter()
                .any(|c| c.distance_squared(q) <= rr * rr);
        }
    }

    /// 황새가 가지를 떨군다(P4): 플레이어 발밑 하나와 그 둘레 `STORK_BRANCH_SPREAD`에 둘 — 걸을 수 있는 자리만.
    pub fn drop_branches(&mut self) {
        let p = self.player.pos;
        let turn = self.time * 2.3;
        let mut spots = vec![p];
        for i in 1..t::STORK_BRANCHES {
            let a = turn + i as f32 * std::f32::consts::TAU / (t::STORK_BRANCHES - 1).max(1) as f32;
            let q = p + vec2(a.cos(), a.sin()) * t::STORK_BRANCH_SPREAD;
            if !self.room.is_solid(q, t::STORK_BRANCH_R) {
                spots.push(q);
            }
        }
        if let Some(y) = self.yard.as_mut() {
            y.branches.extend(spots.into_iter().map(Branch::new));
        }
        self.juice.audio.play(sfx::Id::Rumble);
    }
}

/// 풀을 쳤을 때 날리는 검불.
/// 벤 풀잎의 색: 잎·밝은 잎·벤 자리(옅은 연두).
const GRASS_CLIPS: [Color; 3] = [
    Color::new(0.42, 0.64, 0.26, 1.0),
    Color::new(0.60, 0.80, 0.36, 1.0),
    Color::new(0.93, 0.95, 0.62, 1.0),
];
pub(super) const GRASS_CHAFF: Color = Color::new(0.62, 0.80, 0.36, 1.0);
/// 몰래 다가간 첫 타의 반짝임(`SNEAK_MUL`).
pub(super) const SNEAK_SPARK: Color = Color::new(1.0, 0.93, 0.55, 1.0);

/// 갇힌 무리 둘레의 검불(버팀이 깎일 때).
const GUARD_GRASS: Color = Color::new(0.74, 0.86, 0.48, 1.0);

/// 물결이 솟는 자리: 지킬 것에서 `GUARD_SPAWN_R`, 각도 `a`부터 돌려 가며 걸을 수 있고 바람이 없고 같은 단인 첫 자리.
/// 지도의 지킬 것(`GUARD_MARK`): 떠내려가는 배 위면 배의 짐(0365), 그 밖엔 땅 위의 것.
/// 섬의 솟는 구멍(0366): 지도의 `SEEP_MARK` 자리들. 없으면 `None`.
fn seeps_of(marks: &[(char, Vec2)]) -> Option<wild::Seeps> {
    let at: Vec<Vec2> = marks
        .iter()
        .filter(|(m, _)| *m == wild::SEEP_MARK)
        .map(|(_, p)| *p)
        .collect();
    (!at.is_empty()).then(|| wild::Seeps::new(&at))
}

fn guard_of(region: usize, marks: &[(char, Vec2)]) -> Option<Guard> {
    let at = marks.iter().find(|(m, _)| *m == GUARD_MARK)?.1;
    Some(match region {
        wild::DRIFT => Guard::boat(at),
        wild::LIFT => Guard::lift(at),
        wild::CLIMB => Guard::caught(at),
        _ => Guard::new(at),
    })
}

/// 배 위로 뛰어오르는 자리(0365): 배 바닥의 위·아래 가장자리를 번갈아, 가로로 고루 — 짐 바로 곁은 빼고.
fn boat_spawn(deck: (Vec2, Vec2), cargo: Vec2, i: usize, n: usize, turn: f32) -> Vec2 {
    let (lo, hi) = deck;
    let y = if i.is_multiple_of(2) {
        lo.y + 10.0
    } else {
        hi.y - 10.0
    };
    let span = hi.x - lo.x - 32.0;
    let k = ((i as f32 + 0.5) / n as f32 + turn).fract();
    let mut x = lo.x + 16.0 + span * k;
    if (x - cargo.x).abs() < 24.0 {
        x = cargo.x + if x < cargo.x { -24.0 } else { 24.0 };
    }
    vec2(x, y)
}

fn guard_spawn(room: &Room, at: Vec2, a: f32) -> Vec2 {
    for k in 0..24 {
        // 바람 고리 한가운데의 무리(0347)는 고리 안쪽에서 솟는다 — 바람 칸에는 솟지 않는다.
        for r in [
            t::GUARD_SPAWN_R,
            t::GUARD_SPAWN_R * 0.7,
            t::GUARD_SPAWN_R * 0.5,
            t::GUARD_SPAWN_R * 0.35,
        ] {
            let ang = a + k as f32 * 0.26;
            let p = at + vec2(ang.cos(), ang.sin()) * r;
            // 수관 마을의 허공 칸은 바닥이라 걸러 낸다(솟자마자 떨어진다).
            if !room.is_solid(p, 7.0)
                && !room.over_air(p)
                && room.wind.as_ref().is_none_or(|w| w.at(p).is_none())
                && room.same_level(p, at)
            {
                return p;
            }
        }
    }
    at
}
