//! 배운 손(2장 S7b G1·G2, 0311 → 0471): 지역이 풀리면 그 지역 이웃의 함께 치기가 **남는다** — 모모 → 콩이 → 수수 → 도토.
//! 하나만 끼고, 손 칸이 가득할 때 특기 버튼을 누르면(동행 곁이 아니면) 그 이웃이 달려와 제 몫을 한 번 하고 돌아간다.
//! 배웠는지는 기록의 함수다(새 깃발 없음) — 저장하는 것은 무엇을 꼈나(`c2.hand`)뿐. 월드 쪽은 `world/together.rs`.

use crate::equipment::Character;
use crate::i18n::Tr;
use crate::lore::Folk;
use crate::profile::Profile;
use crate::ventures::{stage, Stage};
use crate::world::Who;

/// 낀 손의 기록 키(S9). 0 = 고르지 않았다(배운 것 가운데 첫째가 저절로) · 1~4 = `HANDS` 번호 + 1 · `NONE` = 비웠다.
/// 키와 번호의 뜻은 바꾸지 않는다(0041).
pub const KEY: &str = "c2.hand";
const NONE: u32 = 9;

pub struct Hand {
    pub who: Who,
    /// 이 사건이 끝나면 남는다 — 그 이웃이 동행에서 물러나는 때(`lore::companion_at`)와 같거나 그 뒤다.
    pub venture: &'static str,
    /// 걷는 캐릭터 자신의 손은 못 낀다(S6 · 0330).
    pub own: Option<Character>,
    /// 들판에 서 있는 그 사람(`World::folk_here`) — 달려오는 동안 그 자리를 비운다.
    pub folk: Folk,
    pub name: Tr,
    pub desc: Tr,
}

pub const HANDS: [Hand; 4] = [
    Hand {
        who: Who::Momo,
        venture: "stork",
        own: Some(Character::Momo),
        folk: Folk::Momo,
        name: |s| s.name_momo,
        desc: |s| s.hand_momo_d,
    },
    Hand {
        who: Who::Kongi,
        venture: "beaver",
        own: Some(Character::Kongi),
        folk: Folk::Kongi,
        name: |s| s.name_kongi,
        desc: |s| s.hand_kongi_d,
    },
    Hand {
        who: Who::Susu,
        venture: "lift",
        own: None,
        folk: Folk::Susu,
        name: |s| s.name_susu,
        desc: |s| s.hand_susu_d,
    },
    Hand {
        who: Who::Doto,
        venture: "jay",
        own: Some(Character::Doto),
        folk: Folk::Doto,
        name: |s| s.name_doto,
        desc: |s| s.hand_doto_d,
    },
];

/// 이 손을 배웠나.
pub fn learned(p: &Profile, i: usize) -> bool {
    stage(p, HANDS[i].venture) == Stage::Done
}

/// 배운 손의 수.
pub fn count(p: &Profile) -> u32 {
    (0..HANDS.len()).filter(|&i| learned(p, i)).count() as u32
}

pub fn any_learned(p: &Profile) -> bool {
    count(p) > 0
}

/// 배웠고, 걷는 캐릭터 자신의 손이 아니다.
pub fn usable(p: &Profile, i: usize, walker: Character) -> bool {
    learned(p, i) && HANDS[i].own != Some(walker)
}

/// 지금 낀 손(`HANDS` 번호). 고른 것을 못 쓰면(그 캐릭터로 걷는다) 배운 것 가운데 첫째 — 비운 것만 비어 있다.
pub fn held(p: &Profile, walker: Character) -> Option<usize> {
    let k = p.count(KEY);
    if k == NONE {
        return None;
    }
    let first = || (0..HANDS.len()).find(|&i| usable(p, i, walker));
    match k as usize {
        n @ 1..=4 if usable(p, n - 1, walker) => Some(n - 1),
        _ => first(),
    }
}

/// 끼거나(이미 낀 것이면) 뺀다. 못 쓰는 손이면 아무것도 하지 않는다.
pub fn choose(p: &mut Profile, i: usize, walker: Character) -> bool {
    if !usable(p, i, walker) {
        return false;
    }
    let to = if held(p, walker) == Some(i) {
        NONE
    } else {
        i as u32 + 1
    };
    p.set_count(KEY, to);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ventures;

    fn learn(p: &mut Profile, id: &str) {
        let v = ventures::get(id).expect(id);
        ventures::start(p, v);
        ventures::finish(p, v);
    }

    /// 배우는 차례·저절로 끼는 첫 손·고르기·비우기·제 손은 못 끼기.
    #[test]
    fn hands_are_a_function_of_the_record() {
        let mut p = Profile::default();
        assert!(!any_learned(&p) && held(&p, Character::Mole).is_none());
        learn(&mut p, "stork");
        assert_eq!(held(&p, Character::Mole), Some(0), "첫 손은 저절로");
        assert!(!choose(&mut p, 1, Character::Mole), "아직 안 배운 손");
        learn(&mut p, "beaver");
        assert_eq!(
            held(&p, Character::Mole),
            Some(0),
            "새로 배워도 바꾸지 않는다"
        );
        assert!(choose(&mut p, 1, Character::Mole));
        assert_eq!(held(&p, Character::Mole), Some(1));
        // 콩이로 걸으면 콩이의 손은 비고 첫째로 — 기록은 그대로라 Naïl로 돌아오면 다시 콩이.
        assert_eq!(held(&p, Character::Kongi), Some(0));
        assert!(!choose(&mut p, 1, Character::Kongi));
        assert_eq!(held(&p, Character::Mole), Some(1));
        // 낀 것을 한 번 더 누르면 비운다 — 새로 배워도 빈 채.
        assert!(choose(&mut p, 1, Character::Mole));
        assert_eq!(held(&p, Character::Mole), None);
        learn(&mut p, "lift");
        assert_eq!(held(&p, Character::Mole), None);
        // 모모로만 배운 것이 모모뿐이면 낄 것이 없다.
        let mut q = Profile::default();
        learn(&mut q, "stork");
        assert_eq!(held(&q, Character::Momo), None);
    }
}
