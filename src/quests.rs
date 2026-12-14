//! 이웃의 부탁(0273 B): 부탁 → 찾기 → 돌려주기 → 마을의 흔적. 표 한 곳, 진행은 모두 기록(profile)에서.
//!
//! - **부탁**: 마을에서 그 이웃에게 말을 걸면 한 번(`talk` → `Step::Ask`). 여러 이웃의 부탁을 함께 들어 둘 수 있다
//!   (0405, 사장 "수수꺼 다끝내야 다음걸 받는다면.. 문제있다" — 0273의 한 번에 하나를 바꿈).
//! - **찾기**: 들은 뒤의 첫 시작 런마다, 열린 부탁 가운데 아직 못 찾은 것 하나(표 차례)를 맞는 지대의 굴(표 `biome`, 없으면 어느 굴이든)의
//!   조용한 방에(`StoryItem::Quest`, 월드는 기록을 모른다 — 앱이 `StorySeed::quests`로 넣는다). 주우면 `found`.
//!   부탁한 이웃 자신으로 걷는 런에는 그 이웃의 물건을 놓지 않는다(`seek`, 0405 — 사장 "동일 캐릭터의 미션을 해당 캐릭터가 하러 가는것도 좀 이상한 느낌").
//! - **돌려주기**: 주운 뒤 그 이웃에게 말을 걸면 고맙다는 한마디(`Step::Thanks`) → `done`, 마을에 흔적(`village::State::traces`).
//! - **보상**: 저널 목표 `quest_<id>`(이야기 조각 `tales`). 힘이 아닌 것.
//!
//! 기록 키 `quest.<id>.asked|found|done` — 아이디는 바꾸지 않는다.

use crate::biome::Biome;
use crate::equipment::Character;
use crate::i18n::Tr;
use crate::profile::{key, Profile};
use crate::world::Who;

pub struct Quest {
    pub id: &'static str,
    pub who: Who,
    /// 이 깃발이 서야 부탁한다(그 이웃이 마을에 있다).
    pub opens: &'static str,
    /// 찾을 것이 놓이는 지대(None = 어느 굴이든).
    pub biome: Option<Biome>,
    pub ask: Tr,
    /// 찾을 것의 이름(획득 창).
    pub item: Tr,
    /// 주웠을 때 획득 창의 설명(누구에게 가져갈지).
    pub found: Tr,
    pub thanks: Tr,
}

pub const POPO: usize = 0;
pub const BORI: usize = 1;
pub const MOMO: usize = 2;
pub const DOTO: usize = 3;
pub const SUSU: usize = 4;
pub const KONGI: usize = 5;
pub const CLOVER: usize = 6;

pub const ALL: [Quest; 7] = [
    Quest {
        id: "popo",
        who: Who::Popo,
        opens: key::TUTORIAL,
        biome: None,
        ask: |s| s.q_popo_ask,
        item: |s| s.q_popo_item,
        found: |s| s.q_popo_found,
        thanks: |s| s.q_popo_thanks,
    },
    Quest {
        id: "bori",
        who: Who::Bori,
        opens: key::BORI_BACK,
        biome: None,
        ask: |s| s.q_bori_ask,
        item: |s| s.q_bori_item,
        found: |s| s.q_bori_found,
        thanks: |s| s.q_bori_thanks,
    },
    Quest {
        id: "momo",
        who: Who::Momo,
        opens: key::MOMO_BACK,
        biome: Some(Biome::Meadow),
        ask: |s| s.q_momo_ask,
        item: |s| s.q_momo_item,
        found: |s| s.q_momo_found,
        thanks: |s| s.q_momo_thanks,
    },
    Quest {
        id: "doto",
        who: Who::Doto,
        opens: key::DOTO_MEMORY,
        biome: Some(Biome::Roots),
        ask: |s| s.q_doto_ask,
        item: |s| s.q_doto_item,
        found: |s| s.q_doto_found,
        thanks: |s| s.q_doto_thanks,
    },
    // 수수는 마을이 아니라 첫 쉼터에 산다 — 부탁·돌려주기는 쉼터에서(`talk_anywhere`), 흔적은 마을 모닥불 곁.
    Quest {
        id: "susu",
        who: Who::Susu,
        opens: key::TUTORIAL,
        biome: None,
        ask: |s| s.q_susu_ask,
        item: |s| s.q_susu_item,
        found: |s| s.q_susu_found,
        thanks: |s| s.q_susu_thanks,
    },
    Quest {
        id: "kongi",
        who: Who::Kongi,
        opens: key::KONGI_BACK,
        biome: Some(Biome::Deep),
        ask: |s| s.q_kongi_ask,
        item: |s| s.q_kongi_item,
        found: |s| s.q_kongi_found,
        thanks: |s| s.q_kongi_thanks,
    },
    Quest {
        id: "clover",
        who: Who::Clover,
        opens: key::CLOVER_BACK,
        biome: Some(Biome::Meadow),
        ask: |s| s.q_clover_ask,
        item: |s| s.q_clover_item,
        found: |s| s.q_clover_found,
        thanks: |s| s.q_clover_thanks,
    },
];
const _: () = assert!(ALL.len() == crate::world::QUEST_SLOTS);

/// 마을 밖에서도 부탁하는 이웃(마을에 살지 않는다): 수수(첫 쉼터).
pub fn talk_anywhere(who: Who) -> bool {
    who == Who::Susu
}

/// 수수가 마을 모닥불 곁에 와 있나(0404): 부탁할 차례이거나 부탁이 열려 있는 동안. 마을 뿌리 길은 첫 쉼터를 지나쳐
/// (0259) 쓰러지지 않는 런은 첫 쉼터의 수수를 못 만난다 — 부탁을 듣고 돌려주는 일이 보통 런에서도 되게.
/// 다른 이웃의 부탁과 함께 열려 있어도 온다(0405). 돌려준 뒤엔 방석만 남는다.
pub fn susu_visits_village(p: &Profile) -> bool {
    p.flag(ALL[SUSU].opens) && !done(p, SUSU)
}

/// 부탁 한 단계의 기록 키.
pub fn key_of(i: usize, step: &str) -> String {
    format!("quest.{}.{step}", ALL[i].id)
}
pub const ASKED: &str = "asked";
pub const FOUND: &str = "found";
pub const DONE: &str = "done";

/// 저널 목표가 보는 깃발(`quest.<id>.done`) — 문자열 상수라 표에 쓴다.
pub const DONE_KEYS: [&str; 7] = [
    "quest.popo.done",
    "quest.bori.done",
    "quest.momo.done",
    "quest.doto.done",
    "quest.susu.done",
    "quest.kongi.done",
    "quest.clover.done",
];

pub fn done(p: &Profile, i: usize) -> bool {
    p.flag(&key_of(i, DONE))
}

/// 이 부탁을 들었고 아직 돌려주지 않았나(여럿이 함께 열릴 수 있다, 0405).
pub fn is_open(p: &Profile, i: usize) -> bool {
    p.flag(&key_of(i, ASKED)) && !done(p, i)
}

/// 들었고 아직 돌려주지 않은 부탁들, 표 차례.
pub fn open(p: &Profile) -> impl Iterator<Item = usize> + '_ {
    (0..ALL.len()).filter(move |&i| is_open(p, i))
}

/// 걷는 캐릭터가 곧 그 이웃인가(모모·도토·콩이). 그 캐릭터의 런엔 자기 부탁 물건이 놓이지 않는다(0405).
pub fn is_self(i: usize, walking: Character) -> bool {
    match walking {
        Character::Mole => false,
        Character::Momo => ALL[i].who == Who::Momo,
        Character::Doto => ALL[i].who == Who::Doto,
        Character::Kongi => ALL[i].who == Who::Kongi,
    }
}

/// 이번 런에 굴에 놓일 수 있는 것: 열린 부탁 중 아직 못 찾은 것(표 차례). 걷는 캐릭터 자신의 부탁은 건너뛴다(0405).
/// 굴마다 이 가운데 그 지대에 맞는 첫 것이 놓인다(`Story::quest_wants`) — 지대가 정해진 부탁이 앞에 있어도 뒤의 것을 막지 않는다.
pub fn seekable(p: &Profile, walking: Character) -> impl Iterator<Item = usize> + '_ {
    open(p).filter(move |&i| !p.flag(&key_of(i, FOUND)) && !is_self(i, walking))
}

/// `seekable`의 첫 것(지대를 따지지 않을 때 — 시험용).
#[cfg(test)]
pub fn seek(p: &Profile, walking: Character) -> Option<usize> {
    seekable(p, walking).next()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Ask,
    Thanks,
}

/// 마을에서 그 이웃에게 말을 걸 때 부탁의 차례가 있나. 그 이웃의 부탁이 열려 있으면 찾아 왔을 때만(고맙다),
/// 아니면 그 이웃의 아직 안 들은 부탁(그 이웃이 마을에 있을 때). 다른 이웃의 열린 부탁은 막지 않는다(0405).
pub fn talk(who: Who, p: &Profile) -> Option<(usize, Step)> {
    let i = (0..ALL.len()).find(|&i| ALL[i].who == who)?;
    if is_open(p, i) {
        return p.flag(&key_of(i, FOUND)).then_some((i, Step::Thanks));
    }
    (p.flag(ALL[i].opens) && !p.flag(&key_of(i, ASKED))).then_some((i, Step::Ask))
}

/// 부탁 한 단계를 기록에 적는다(`Ask` → 들음, `Thanks` → 돌려줌).
pub fn advance(p: &mut Profile, i: usize, step: Step) {
    let k = match step {
        Step::Ask => key_of(i, ASKED),
        Step::Thanks => key_of(i, DONE),
    };
    p.set(&k);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn done_keys_match_the_table() {
        for (i, k) in DONE_KEYS.iter().enumerate() {
            assert_eq!(key_of(i, DONE), *k);
        }
        assert_eq!(ALL[POPO].who, Who::Popo);
        assert_eq!(ALL[BORI].who, Who::Bori);
        assert_eq!(ALL[MOMO].who, Who::Momo);
        assert_eq!(ALL[DOTO].who, Who::Doto);
        assert_eq!(ALL[SUSU].who, Who::Susu);
        assert_eq!(ALL[KONGI].who, Who::Kongi);
        assert_eq!(ALL[CLOVER].who, Who::Clover);
        // 이웃마다 부탁은 하나(`talk`는 이웃으로 그 부탁을 찾는다).
        for (i, q) in ALL.iter().enumerate() {
            assert!(
                ALL[..i].iter().all(|o| o.who != q.who && o.id != q.id),
                "{}",
                q.id
            );
        }
    }

    /// 부탁 → 찾기 → 돌려주기. 여러 이웃의 부탁을 함께 들어 둔다(0405): 한 부탁이 열려 있어도 다른 이웃은 부탁한다.
    #[test]
    fn requests_run_side_by_side_from_ask_to_thanks() {
        let mut p = Profile::default();
        assert_eq!(talk(Who::Popo, &p), None, "튜토리얼 전에는 없다");
        p.set(key::TUTORIAL);
        p.set(key::BORI_BACK);
        assert_eq!(talk(Who::Popo, &p), Some((POPO, Step::Ask)));
        advance(&mut p, POPO, Step::Ask);
        assert_eq!(seek(&p, Character::Mole), Some(POPO));
        assert_eq!(talk(Who::Popo, &p), None, "아직 못 찾았다");
        assert_eq!(
            talk(Who::Bori, &p),
            Some((BORI, Step::Ask)),
            "포포의 부탁이 열려 있어도"
        );
        advance(&mut p, BORI, Step::Ask);
        assert_eq!(open(&p).collect::<Vec<_>>(), vec![POPO, BORI]);
        p.set(&key_of(POPO, FOUND));
        assert_eq!(
            seek(&p, Character::Mole),
            Some(BORI),
            "찾은 것은 건너뛰고 다음 것"
        );
        assert_eq!(talk(Who::Popo, &p), Some((POPO, Step::Thanks)));
        advance(&mut p, POPO, Step::Thanks);
        assert!(done(&p, POPO));
        assert_eq!(talk(Who::Popo, &p), None, "한 번뿐");
        assert_eq!(open(&p).collect::<Vec<_>>(), vec![BORI]);
        assert_eq!(talk(Who::Momo, &p), None, "모모가 아직 안 돌아왔다");
    }

    /// 부탁한 이웃 자신으로 걷는 런엔 그 물건이 굴에 없다(0405) — 다른 캐릭터의 런에서 찾는다.
    #[test]
    fn own_request_is_never_in_your_own_burrow() {
        let mut p = Profile::default();
        for (q, who) in [
            (MOMO, Character::Momo),
            (DOTO, Character::Doto),
            (KONGI, Character::Kongi),
        ] {
            advance(&mut p, q, Step::Ask);
            assert_eq!(seek(&p, who), None, "{}", ALL[q].id);
            assert_eq!(seek(&p, Character::Mole), Some(q), "{}", ALL[q].id);
            p.set(&key_of(q, DONE));
        }
        advance(&mut p, MOMO, Step::Ask);
        p.unset(&key_of(MOMO, DONE));
        advance(&mut p, DOTO, Step::Ask);
        p.unset(&key_of(DOTO, DONE));
        assert_eq!(
            seek(&p, Character::Momo),
            Some(DOTO),
            "모모로 걸으면 도토의 것"
        );
        assert_eq!(
            seek(&p, Character::Doto),
            Some(MOMO),
            "도토로 걸으면 모모의 것"
        );
    }
}
