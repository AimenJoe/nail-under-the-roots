//! 2장에서 누가 걷나(0330 · 0475): 사건은 Naïl이 처음, 풀린 지역은 마을로 돌아온 누구로든. 기록(`lore::Lore`)만 보는 순수 규칙 —
//! 고르기 창(뿌리 문·모닥불 곁 짐 보따리)·걷는 지도·지역 사이 길목이 모두 여기를 본다.

use crate::atlas::{BEYOND, CANOPY, GARDEN, HEAD, HILL, VERGE, VILLAGE, WATER};
use crate::equipment::Character;
use crate::lore::Lore;
use crate::ventures::{Stage, VENTURES};

/// 자리의 이야기가 다 끝났나: 그 자리의 사건을 다 풀고, 길머리에서 그 지역의 "돌아온 길머리" 장면까지 봤다 — 장면은
/// Naïl의 것이라 그 앞에서 다른 이로 바꾸면 끊긴다.
pub fn settled(site: usize, l: &Lore) -> bool {
    let done = VENTURES
        .iter()
        .filter(|v| v.site == site)
        .all(|v| l.stage(v.id) == Stage::Done);
    match site {
        VILLAGE => true,
        // 길머리: 뿌리 문 밖으로 첫발을 뗀 뒤.
        HEAD | VERGE => l.stage("runner") == Stage::Done && l.stage("tracks") >= Stage::Doing,
        HILL => done && l.home(),
        WATER => done && l.water_home(),
        CANOPY => done && l.canopy_home(),
        GARDEN => done && l.garden_home(),
        BEYOND => done && l.stage("home") == Stage::Done,
        _ => false,
    }
}

/// 이 캐릭터가 이 자리를 걸을 수 있나.
pub fn may_walk(ch: Character, site: usize, l: &Lore) -> bool {
    ch == Character::Mole || (l.unlocked(ch) && settled(site, l))
}

/// 이 자리에서 고를 수 있는 이들(캐릭터 표 차례 — Naïl이 맨 앞).
pub fn choices(site: usize, l: &Lore) -> Vec<Character> {
    crate::characters::ALL
        .iter()
        .map(|d| d.id)
        .filter(|&ch| may_walk(ch, site, l))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::profile::{key, Profile};
    use crate::ventures;

    pub(crate) fn story_until(last: &str) -> Profile {
        let mut p = Profile::default();
        for k in [key::MOMO_BACK, key::DOTO_MEMORY, key::KONGI_BACK] {
            p.set(k);
        }
        for d in &crate::characters::ALL {
            if let Some(k) = d.unlock {
                p.set(k);
            }
        }
        for v in &VENTURES {
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
            if v.id == last {
                break;
            }
        }
        p
    }

    /// 지역의 사건을 다 풀고 돌아온 길머리 장면까지 봐야 다른 이로 걷는다. Naïl은 어디든.
    #[test]
    fn others_walk_only_where_the_story_is_done() {
        let who = Character::Momo;
        let mut p = story_until("mark");
        let l = Lore::of(&p);
        assert!(!may_walk(who, HILL, &l), "길머리 장면(H-8) 전");
        assert!(may_walk(Character::Mole, BEYOND, &l));
        p.set(crate::lore::HOME_KEY);
        let l = Lore::of(&p);
        assert!(may_walk(who, HILL, &l) && may_walk(who, HEAD, &l) && may_walk(who, VERGE, &l));
        assert!(!may_walk(who, WATER, &l));
        assert_eq!(choices(HILL, &l).len(), crate::characters::ALL.len());
        assert_eq!(choices(WATER, &l), vec![Character::Mole]);
    }

    /// 풀린 자리는 앞에서부터 차례로 는다 — 뒤 지역만 풀린 기록은 없다(길목에서 되돌려 세우는 규칙이 이것을 믿는다).
    #[test]
    fn settled_places_grow_from_the_front() {
        let road = [HEAD, VERGE, HILL, WATER, CANOPY, GARDEN, BEYOND];
        for v in &VENTURES {
            let mut p = story_until(v.id);
            for k in [
                crate::lore::HOME_KEY,
                crate::lore::WATER_HOME_KEY,
                crate::lore::CANOPY_HOME_KEY,
                crate::lore::GARDEN_HOME_KEY,
                crate::lore::BEYOND_HOME_KEY,
            ] {
                p.set(k);
            }
            let l = Lore::of(&p);
            let open: Vec<bool> = road.iter().map(|&s| settled(s, &l)).collect();
            assert!(
                open.windows(2).all(|w| w[0] || !w[1]),
                "{} 뒤: {open:?}",
                v.id
            );
        }
        let mut p = story_until("home");
        p.set(crate::lore::HOME_KEY);
        assert!(settled(BEYOND, &Lore::of(&p)));
    }

    /// 아직 마을로 돌아오지 않은 이는 고를 수 없다.
    #[test]
    fn a_friend_not_home_yet_cannot_walk() {
        let mut p = Profile::default();
        for v in &VENTURES {
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        p.set(crate::lore::HOME_KEY);
        assert_eq!(choices(HILL, &Lore::of(&p)), vec![Character::Mole]);
    }
}
