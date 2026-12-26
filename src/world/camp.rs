//! 2장 야영 자리의 물건(0356): 쉬기 창(0333)의 줄 하나하나를 모닥불 둘레의 물건으로 — 가서 버튼을 누르면 그 일을 한다.
//! 모닥불 = 쉬기, 포포의 좌판 깔개 = 좌판, 지도 돌 = 지도 펴기, 마을 길 표지 = 마을로, 노란 끈 막대 = 건너가기(라미의
//! 샛길이 다 지도에 들어간 지역만, 0354). 자리는 모닥불에서의 후보 차례 중 걸을 수 있고 같은 단이고 다른 물건·다른
//! 야영 자리와 겹치지 않는 첫 칸 — 지도 글자를 더하지 않는다(모닥불 `F` 하나가 야영 자리 하나).

use super::*;

/// 야영 자리의 물건.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CampThing {
    /// 모닥불(꽃 그늘이면 꽃 덩어리): 쉬기.
    Fire,
    /// 포포의 좌판 깔개: 포포의 좌판.
    Stall,
    /// 지도를 펴 둔 납작한 돌: 걷는 지도.
    Map,
    /// 마을 길 표지: 마을로 돌아가기.
    Sign,
    /// 라미의 노란 끈 막대: 다른 야영 자리로 건너가기.
    Hop,
    /// 친구들의 짐 보따리(0475): 누구로 걸을지 바꾸기 — 고를 이가 둘 이상인 자리에만.
    Pack,
}

/// 모닥불에서 물건까지의 후보 자리(px, 앞이 먼저). 물건끼리 `CAMP_THING_GAP`은 떨어진다.
const CANDIDATES: [(CampThing, &[(f32, f32)]); 5] = [
    // 서쪽·동쪽 곁, 막히면 아래·위로. 남쪽(모닥불 앞)은 비운다 — 쉬고 깨는 자리(`rest_at`)·포포가 서는 자리다.
    (
        CampThing::Stall,
        &[(-32.0, 2.0), (-30.0, 20.0), (-32.0, -14.0), (-14.0, 32.0)],
    ),
    (
        CampThing::Map,
        &[(32.0, 2.0), (30.0, 20.0), (32.0, -14.0), (14.0, 32.0)],
    ),
    // 뒤쪽 두 귀퉁이.
    (
        CampThing::Sign,
        &[(-20.0, -26.0), (20.0, -26.0), (0.0, -30.0), (-14.0, 32.0)],
    ),
    (
        CampThing::Hop,
        &[(20.0, -26.0), (-20.0, -26.0), (0.0, -30.0), (14.0, 32.0)],
    ),
    // 남은 빈 곁: 아래 두 귀퉁이 먼저(좌판·지도 돌의 발치), 막히면 위·바깥.
    (
        CampThing::Pack,
        &[
            (-30.0, 26.0),
            (30.0, 26.0),
            (0.0, -34.0),
            (-50.0, 8.0),
            (50.0, 8.0),
            (-42.0, -24.0),
            (42.0, -24.0),
            (-16.0, 36.0),
            (16.0, 36.0),
        ],
    ),
];

impl World {
    /// 이 야영 자리의 물건과 자리(모닥불이 맨 앞). 건너가기 막대는 샛길이 다 그려진 지역만.
    pub fn camp_things(&self, camp: usize) -> Vec<(CampThing, Vec2)> {
        let camps = self.camps();
        let Some(&c) = camps.get(camp) else {
            return Vec::new();
        };
        let hops = self
            .adv
            .region
            .and_then(crate::atlas::site_of_region)
            .is_some_and(|s| crate::errands::hops_here(s, &self.adv.lore));
        let swaps = crate::lore::site_of(self.adv.region)
            .is_some_and(|s| crate::walkers::choices(s, &self.adv.lore).len() > 1);
        let mut out = vec![(CampThing::Fire, c)];
        for (thing, offs) in CANDIDATES {
            if (thing == CampThing::Hop && !hops) || (thing == CampThing::Pack && !swaps) {
                continue;
            }
            let free = |p: Vec2, out: &[(CampThing, Vec2)]| {
                !self.room.is_solid(p, 5.0)
                    && self.room.same_level(p, c)
                    && out.iter().all(|(_, q)| q.distance(p) >= t::CAMP_THING_GAP)
                    && camps
                        .iter()
                        .enumerate()
                        .all(|(k, q)| k == camp || q.distance(p) >= t::CAMP_THING_GAP + 8.0)
            };
            if let Some(p) = offs
                .iter()
                .map(|&(x, y)| c + vec2(x, y))
                .find(|&p| free(p, &out))
            {
                out.push((thing, p));
            }
        }
        out
    }

    /// 곁의 야영 자리 물건: 닿는 것 중 가장 가까운 것(물건끼리 떨어져 있어 선 자리로 고른다).
    pub(crate) fn camp_near(&self) -> Option<(usize, CampThing)> {
        let p = self.player.pos;
        (0..self.camps().len())
            .flat_map(|k| {
                self.camp_things(k)
                    .into_iter()
                    .map(move |(th, q)| (k, th, q))
            })
            .map(|(k, th, q)| (k, th, q.distance(p)))
            .filter(|&(_, th, d)| {
                d < t::INTERACT_RADIUS + if th == CampThing::Fire { 6.0 } else { 0.0 }
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(k, th, _)| (k, th))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 언덕의 야영 자리마다 물건 넷이 다 놓이고(샛길을 다 그렸으면 다섯), 가서 서면 그 물건이 잡힌다.
    #[test]
    fn every_hill_camp_has_its_things_within_reach() {
        for hops in [false, true] {
            let mut w = World::wild(crate::wild::HILL_FULL, Some('1'));
            if hops {
                let mut p = crate::profile::Profile::default();
                crate::errands::ask_paths(&mut p);
                for i in 0..crate::errands::PATH_COUNT {
                    crate::errands::see_path(&mut p, i);
                }
                w.adv.lore = crate::lore::Lore::of(&p);
            }
            let n = w.camps().len();
            assert!(n >= 3, "언덕의 모닥불 셋");
            for k in 0..n {
                let things = w.camp_things(k);
                assert_eq!(
                    things.len(),
                    if hops { 5 } else { 4 },
                    "자리 {k}: {things:?}"
                );
                for (th, q) in things {
                    w.player.pos = q + vec2(0.0, 8.0);
                    assert_eq!(w.camp_near(), Some((k, th)), "자리 {k}의 {th:?} 곁");
                }
            }
        }
    }
}
