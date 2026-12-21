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
        self.player.bound = t::ROPE_BIND * self.player.stats.wrap_mul;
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

impl World {
    /// 아래 줄부터 한 짐씩. 양 끝의 씨앗과 자리를 나누지 않는다.
    pub fn lost_packs(&self) -> Vec<(usize, Vec2)> {
        if self.adv.region != Some(wild::CLIMB)
            || self.adv.lore.packs == 7
            || !crate::errands::seeds_open(&self.adv.lore)
        {
            return vec![];
        }
        static CENTERS: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
        let centers = CENTERS.get_or_init(|| {
            let mut points: Vec<_> = wild::rope_runs(wild::REGIONS[wild::CLIMB].rows)
                .into_iter()
                .map(|run| {
                    let (a, b) = wild::rope_ends(run);
                    (a + b) * 0.5
                })
                .collect();
            points.sort_by(|a, b| b.y.total_cmp(&a.y));
            points
        });
        centers
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| self.adv.lore.packs & (1 << i) == 0)
            .collect()
    }
    pub(super) fn packs_tick(&mut self) {
        if self.threatened() {
            return;
        }
        for (i, at) in self.lost_packs() {
            if at.distance(self.player.pos) <= 10.0 {
                let event = crate::adventure::AdvEvent::LostPack(i as u8);
                if !self.told(event) {
                    self.adv.events.push(event);
                }
                break;
            }
        }
    }
}
