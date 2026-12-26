//! 바람 너머(M8)의 사건 자리(0432): 씨앗길의 끝에서 첫 줄을 만난다(B-1 `offmap`) · 첫 줄을 건넌다 ·
//! 가운데 띠에서 줄에 걸린 여행자 셋을 만난다(B-2 `caught`, 0433 — 지키기는 `guard_tick`) · 줄지기 거미의 줄에 발이 묶인다(0434) ·
//! 고개 밑 야영에 사람들이 모인 뒤 바람 고개에 들어선다(B-3 `gather`, 0436 — 시작은 쉬기, 앱의 `use_camp`).
//!
//! 월드는 기록을 모른다 — 알리기만 하고(`BeyondArrive`·`Fact::Crossed`), 시작·끝은 앱이 적는다.

use super::*;
use crate::wild;

/// 첫 줄 앞 턱(오르막 지도 글자): 여기 다가가면 B-1.
pub const ROPE_FIRST_MARK: char = '2';

/// 말뚝(`lore::POST_MARKS`, B-3 0436) 곁에 선 이의 자리(말뚝 칸 한가운데에서, px): 까치 내외는 말뚝 양옆, 나머지는 동쪽 곁.
pub fn post_side(who: crate::lore::Folk) -> Vec2 {
    use crate::lore::Folk;
    match who {
        Folk::Mari => vec2(-11.0, 4.0),
        Folk::Mori => vec2(11.0, 4.0),
        _ => vec2(12.0, 2.0),
    }
}

impl World {
    /// 오르막의 첫 줄(`ROPE_FIRST_MARK`에 가장 가까운 줄): 그 줄의 (가까운 끝 밖, 먼 끝 밖) 바위 칸 한가운데.
    pub fn first_rope(&self) -> Option<(Vec2, Vec2)> {
        let r = self.adv.region.filter(|r| *r == wild::CLIMB)?;
        let at = self.wild_mark(ROPE_FIRST_MARK)?;
        wild::rope_runs(wild::REGIONS[r].rows)
            .into_iter()
            .map(wild::rope_ends)
            .map(|(a, b)| {
                if a.distance(at) <= b.distance(at) {
                    (a, b)
                } else {
                    (b, a)
                }
            })
            .min_by(|x, y| x.0.distance(at).total_cmp(&y.0.distance(at)))
    }

    /// 바람 너머 한 틱(0432): 정원을 다 읽고(`stone` 끝) 오르막의 첫 줄 앞(턱·줄 앞 바위·줄 위)에 서면 `BeyondArrive` 한 번(B-1 — 앱이 `offmap`을
    /// 시작한다), `offmap`을 하는 중에 첫 줄을 건너 맞은편 바위에 서면 `Fact::Crossed`, 그 뒤 고치 셋 곁에 서면 `BeyondCaught`,
    /// `gather`를 하는 중에 바람 고개에 들어서면 `Fact::Pass`.
    pub(super) fn beyond_tick(&mut self) {
        use crate::ventures::Stage;
        self.bridge_tick();
        if self.beyond_told
            || self.adv.place != Place::Wild
            || self.adv.fade.is_some()
            || !self.player.is_alive()
        {
            return;
        }
        // 사람들이 온다(B-3, 0436): 모인 뒤(`gather` 하는 중) 바람 고개에 들어서면 `Fact::Pass` — `gather` 끝.
        if self.adv.region == Some(wild::PASS) {
            if self.adv.lore.stage("gather") == Stage::Doing {
                self.beyond_told = true;
                self.adv.events.push(crate::adventure::AdvEvent::Venture(
                    crate::ventures::Fact::Pass,
                ));
                self.adv
                    .facts
                    .push((wild::PASS, crate::ventures::Fact::Pass));
            }
            return;
        }
        if self.adv.region != Some(wild::CLIMB) {
            return;
        }
        let l = &self.adv.lore;
        let (offmap, stone) = (l.stage("offmap"), l.stage("stone"));
        let p = self.player.pos;
        if offmap == Stage::NotYet && stone == Stage::Done {
            // 턱(`2`)을 건너뛰고 줄 앞 바위나 줄 위로 바로 올라도 열린다(QA 0432).
            let near = self
                .wild_mark(ROPE_FIRST_MARK)
                .is_some_and(|q| q.distance(p) < t::BEYOND_ARRIVE_R)
                || self
                    .first_rope()
                    .is_some_and(|(rock, _)| rock.distance(p) < t::BEYOND_ARRIVE_R)
                || self.room.over_bridge(p);
            if near {
                self.beyond_told = true;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::BeyondArrive);
            }
            return;
        }
        // 줄에 걸린 것들(B-2, 0433): 첫 줄을 건넌 뒤 고치 셋(`GUARD_MARK`) 곁에 처음 서면 `BeyondCaught` — 앱이 `caught`를 시작한다.
        if offmap == Stage::Done {
            // 띠의 위아래 끝으로 비켜 지나가도 열린다(QA 0433 "그 밖" — 둥근 곁만 보면 56px 밖으로 돌아 `caught` 없이 위 띠로 갔다):
            // 고치의 세로줄을 가로지르는 띠 전체.
            let near = l.stage("caught") == Stage::NotYet
                && self.wild_mark(wild::GUARD_MARK).is_some_and(|q| {
                    (q.x - p.x).abs() < t::BEYOND_CAUGHT_R
                        && (q.y - p.y).abs() < t::BEYOND_CAUGHT_BAND
                });
            if near {
                self.beyond_told = true;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::BeyondCaught);
            }
            return;
        }
        if offmap != Stage::Doing {
            return;
        }
        let on_rock = self.player.on_foot() && !self.room.over_air(p) && !self.room.over_bridge(p);
        let across = self
            .first_rope()
            .is_some_and(|(_, far)| on_rock && far.distance(p) < t::BEYOND_ACROSS_R);
        if across {
            self.beyond_told = true;
            self.adv.events.push(crate::adventure::AdvEvent::Venture(
                crate::ventures::Fact::Crossed,
            ));
            if let Some(r) = self.adv.region {
                self.adv.facts.push((r, crate::ventures::Fact::Crossed));
            }
        }
    }
}

impl World {
    /// 줄다리(0440): 할배가 풀린 뒤(`bridge` 하는 중) 다리 한끝에 앉은 할배 곁에 서면 `BridgeHead`(B-7), B-7 뒤 다리를 건너
    /// 맞은편 끝에 발로 서면 `BridgeEnd`(B-8). 이 월드에서 한 번씩.
    fn bridge_tick(&mut self) {
        use crate::ventures::Stage;
        if self.adv.region != Some(wild::PASS)
            || self.adv.place != Place::Wild
            || self.adv.fade.is_some()
            || !self.player.is_alive()
            || self.adv.lore.stage("bridge") != Stage::Doing
        {
            return;
        }
        let p = self.player.pos;
        let part = self.adv.lore.bridge_part();
        if part == 0 && self.bridge_told == 0 {
            let near = self
                .wild_mark(wild::WARDEN_SEAT)
                .is_some_and(|q| q.distance(p) < t::BRIDGE_HEAD_R);
            if near {
                self.bridge_told = 1;
                self.adv.events.push(crate::adventure::AdvEvent::BridgeHead);
            }
        } else if part >= 1 && self.bridge_told < 2 && self.player.on_foot() {
            let near = self
                .wild_mark(wild::BRIDGE_END)
                .is_some_and(|q| q.distance(p) < t::BRIDGE_END_R);
            if near {
                self.bridge_told = 2;
                self.adv.events.push(crate::adventure::AdvEvent::BridgeEnd);
            }
        }
    }

    /// 줄지기 거미의 줄에 맞았다(0434): 다치지 않고 `ROPE_BIND` 동안 발이 묶인다(흰 실 매듭이 줄인다) — 걷지도 피하지도
    /// 못하고 휘두르기·받아치기는 된다, 특기로 끊는다(`Player::start_special`). 이미 묶였으면 다시 묶지 않는다.
    /// 줄 다리·허공 위에서는 묶지 않는다 — 묶이는 시간이 바람 틈보다 길어 반드시 떨어지기 때문이다(줄은 튕겨 나가기만).
    pub(super) fn tie_player(&mut self, from: Vec2) {
        let p = self.player.pos;
        if self.player.bound > 0.0 || self.room.over_bridge(p) || self.room.over_air(p) {
            return;
        }
        // 줄 타래(0476)를 끼면 줄이 미끄러져 떨어진다 — 소리와 고리만.
        if !self.player.stats.untied {
            self.player.bound = t::ROPE_BIND * self.player.stats.wrap_mul;
        }
        self.player.recoil(from, 0.0, 0.0);
        let pp = self.player.pos;
        self.juice.audio.play(sfx::Id::Snip);
        self.juice.feel.add_trauma(t::SNARE_TRAUMA);
        self.juice
            .fx
            .push(ring(pp, 4.0, 14.0, 0.25, crate::render::ROPE_CREAM));
    }
}

/// 줄에 걸린 씨앗(0464)이 줄 끝 바위 칸 한가운데에서 줄 쪽으로 든 거리(px): 줄을 매어 둔 자리 — 줄을 오가는 길 한가운데를
/// 비켜 끝 매듭에 걸려 있다.
const SEED_INSET: f32 = 7.0;

impl World {
    /// 오르막 줄 끝에 걸린 씨앗 여섯(0464 — 줄 끝 차례: 아래 띠부터, 띠 안에선 서쪽부터): 자리 · 맞혔나.
    /// 여행자 셋을 풀기 전(`caught` 끝 전)엔 없다.
    pub fn rope_seeds(&self) -> Vec<(Vec2, bool)> {
        if self.adv.region != Some(wild::CLIMB) || !crate::errands::seeds_open(&self.adv.lore) {
            return Vec::new();
        }
        let mut ends: Vec<Vec2> = Vec::new();
        for run in wild::rope_runs(wild::REGIONS[wild::CLIMB].rows) {
            let (a, b) = wild::rope_ends(run);
            let dir = (b - a).normalize_or_zero();
            ends.push(a + dir * SEED_INSET);
            ends.push(b - dir * SEED_INSET);
        }
        ends.sort_by(|p, q| q.y.total_cmp(&p.y).then(p.x.total_cmp(&q.x)));
        let done = self.adv.lore.seeds();
        ends.into_iter()
            .take(crate::errands::SEED_COUNT)
            .enumerate()
            .map(|(i, at)| (at, done & (1 << i) != 0))
            .collect()
    }

    /// 생태 조사의 한 틱(`errand_tick`의 오르막 갈래): 아직 말을 꺼내지 않았고 씨앗 하나 곁에 처음 서면 알린다.
    pub(super) fn seeds_tick(&mut self) {
        if self.adv.lore.seeds_asked() || self.threatened() {
            return;
        }
        let p = self.player.pos;
        if self
            .rope_seeds()
            .iter()
            .any(|(at, _)| at.distance(p) < t::SEEDS_NOTICE_R)
            && !self.told(crate::adventure::AdvEvent::SeedsOpen)
        {
            self.adv.events.push(crate::adventure::AdvEvent::SeedsOpen);
        }
    }

    /// 살필 씨앗 곁이면 그 번호(말풍선·버튼 `Interact::Seed`) — 포포가 말을 꺼낸 뒤, 아직 맞히지 않은 것. 싸움 중엔 없다.
    pub fn seed_near(&self) -> Option<usize> {
        if !self.adv.lore.seeds_asked() || self.threatened() {
            return None;
        }
        let p = self.player.pos;
        self.rope_seeds()
            .into_iter()
            .enumerate()
            .filter(|(_, (at, done))| !*done && at.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1 .0.distance(p).total_cmp(&b.1 .0.distance(p)))
            .map(|(i, _)| i)
    }
}

/// 줄 한가운데의 짐에 닿는 거리(px): 줄을 타고 지나면 몸이 짐 위를 지난다.
const PACK_REACH: f32 = 10.0;
/// 앉아 쉬는 여행자 셋이 고치 자리(`GUARD_MARK`)에서 떨어진 자리 — 지키는 동안 풀려난 이도 여기 앉는다(`render/ridge.rs draw_cocoons`).
pub const TRAVELER_SEATS: [Vec2; crate::errands::PACK_COUNT] =
    [vec2(-19.0, 6.0), vec2(0.0, 9.0), vec2(19.0, 6.0)];

impl World {
    /// 풀린 뒤(`caught` 끝, 0433) 고치 자리에 앉아 쉬는 여행자 셋의 자리 — 그림도 짐 건네기(0470)도 여기서 읽는다.
    pub fn travelers_here(&self) -> Option<[Vec2; crate::errands::PACK_COUNT]> {
        if self.adv.place != crate::adventure::Place::Wild
            || self.adv.region != Some(wild::CLIMB)
            || !crate::errands::packs_open(&self.adv.lore)
        {
            return None;
        }
        let at = self.wild_mark(wild::GUARD_MARK)?;
        Some(TRAVELER_SEATS.map(|d| at + d))
    }

    /// 바람 고개의 말뚝 셋(B-3 0436 — 받은 줄을 걸 자리, B-6): (칸 한가운데, 줄을 걸었나 — 끝의 걸기 `Pass::hung`, 풀린 뒤엔
    /// 셋 다). 서 있는 것이라 정렬 그리기에 넣고(`Drawable::Post`) 밑동은 막는다(`wild_walls`) — 바닥 층에 그렸을 땐 말뚝 뒤에
    /// 선 몸이 말뚝을 덮고 말뚝을 뚫고 지나갔다(QA, 0488).
    pub fn pass_posts(&self) -> Vec<(Vec2, bool)> {
        if self.adv.place != crate::adventure::Place::Wild || self.adv.region != Some(wild::PASS) {
            return Vec::new();
        }
        let tied = self
            .pass
            .as_ref()
            .map_or(0, |p| if p.calm { crate::warden::HANGS } else { p.hung })
            as usize;
        crate::lore::POST_MARKS
            .into_iter()
            .enumerate()
            .filter_map(|(k, m)| self.wild_mark(m).map(|c| (c, k < tied)))
            .collect()
    }

    /// 말뚝 밑동이 막는 네모(발 자리 `c + (0, 5)` 위의 좁은 자리 — 줄을 걸 거리 `WARDEN_POST_R`·곁에 선 이 `post_side`는 그 밖).
    pub fn post_block(c: Vec2) -> Rect {
        Rect::new(c.x.round() - 3.0, c.y.round() + 1.0, 6.0, 4.0)
    }

    /// 정렬 그리기에 넣을 여행자(0487): (차례, 발 자리, 짐을 돌려받아 섰나). 지키는 동안(0433)엔 풀려나 앉은 이만 — 줄에
    /// 매달린 이는 바닥 층 그림(`render/ridge.rs draw_cocoons`) — 풀린 뒤엔 셋 다. 앉은 몸을 바닥 층에 그리면 그 뒤(위쪽)로
    /// 지나는 Naïl·동행이 그 위에 그려졌다(QA).
    pub fn travelers_drawn(&self) -> Vec<(usize, Vec2, bool)> {
        if let Some(g) = self.guard.as_ref() {
            if self.adv.place != crate::adventure::Place::Wild
                || self.adv.region != Some(wild::CLIMB)
            {
                return Vec::new();
            }
            return TRAVELER_SEATS
                .iter()
                .enumerate()
                .take(g.freed())
                .map(|(i, seat)| (i, g.at.round() + *seat, false))
                .collect();
        }
        let back = self.adv.lore.packs();
        self.travelers_here()
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(i, at)| (i, at, back & (1 << i) != 0))
            .collect()
    }

    /// 줄에 아직 걸려 있는 짐(0470): (여행자 차례, 자리). 줄 셋의 한가운데 — 아래 줄부터, 양 끝의 씨앗(0464)과 자리를
    /// 나누지 않는다. 풀어 든 것과 돌려준 것은 없다.
    pub fn lost_packs(&self) -> Vec<(usize, Vec2)> {
        if self.adv.region != Some(wild::CLIMB) || !crate::errands::packs_open(&self.adv.lore) {
            return Vec::new();
        }
        let gone = self.adv.lore.packs() | self.packs_held;
        if gone == crate::errands::PACKS_ALL {
            return Vec::new();
        }
        let mut mids: Vec<Vec2> = wild::rope_runs(wild::REGIONS[wild::CLIMB].rows)
            .into_iter()
            .map(|run| {
                let (a, b) = wild::rope_ends(run);
                (a + b) * 0.5
            })
            .collect();
        mids.sort_by(|a, b| b.y.total_cmp(&a.y));
        mids.into_iter()
            .take(crate::errands::PACK_COUNT)
            .enumerate()
            .filter(|(i, _)| gone & (1 << i) == 0)
            .collect()
    }

    /// 짐의 한 틱(`errand_tick`의 오르막 갈래): 줄을 타다 짐에 닿으면 풀어 든다 — 바람 틈의 줄 위라 버튼을 기다리지 않는다.
    /// 처음 하나만 알린다(포포의 한마디), 나머지는 소리와 머리 위의 짐으로.
    pub(super) fn packs_tick(&mut self) {
        if self.threatened() {
            return;
        }
        let p = self.player.pos;
        let Some((i, at)) = self
            .lost_packs()
            .into_iter()
            .find(|(_, q)| q.distance(p) <= PACK_REACH)
        else {
            return;
        };
        if self.packs_held | self.adv.lore.packs() == 0 {
            self.adv.events.push(crate::adventure::AdvEvent::PackTaken);
        }
        self.packs_held |= 1 << i;
        self.juice.audio.play(sfx::Id::Snip);
        self.juice
            .fx
            .push(super::fx::glint(at, crate::render::ROPE_CREAM, 0.5));
    }

    /// 든 짐의 주인 곁이면 그 번호(말풍선·버튼 `Interact::Pack`) — 여럿을 들었으면 가장 가까운 주인. 싸움 중엔 없다.
    pub fn pack_owner_near(&self) -> Option<usize> {
        if self.packs_held == 0 || self.threatened() {
            return None;
        }
        let p = self.player.pos;
        self.travelers_here()?
            .into_iter()
            .enumerate()
            .filter(|(i, q)| self.packs_held & (1 << i) != 0 && q.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
            .map(|(i, _)| i)
    }

    /// 주인 `i`에게 건넨다: 들고 있었으면 손에서 내려놓고 true — 기록은 앱이(`errands::return_pack`).
    pub fn give_pack(&mut self, i: usize) -> bool {
        if self.pack_owner_near() != Some(i) {
            return false;
        }
        self.packs_held &= !(1 << i);
        true
    }
}
