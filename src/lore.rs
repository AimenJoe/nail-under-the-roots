//! 2장 들판의 사람과 읽을 것(0342, `docs/chapter-2/systems.md` S5 "손"·S9 `c2.find.*`): 지역 지도의 글자 칸 한 줄씩.
//! 누가 어디에 서 있고 어느 읽을 것이 아직 남았는지는 **기록의 함수** `Lore::of` — 월드는 기록을 모르고 이 값만 든다
//! (`Adventure::lore`, 마을 모습 `village::State::of`와 같은 꼴). 말을 걸면 무엇을 하는지는 `meet` 한 곳.

use crate::atlas::{self, HILL};
use crate::profile::Profile;
use crate::ventures::{self, Stage, VENTURES};

/// 2장 바깥의 사람(이웃이 아니다 — 마을에 살지 않는다, S10 9). 그림·이름·말은 앱과 렌더가 고른다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folk {
    /// 라미: 보리네 원정대(어린 들쥐, 0337). 언덕 어귀에서 친구들을 기다린다.
    Rami,
    /// 모모: 뿌리 문에서 먼저 뛰어 나가 맴도는 들판에 먼저 와 있다(H-3).
    Momo,
}

/// 읽을 것 하나(S5 "손"): 곁에서 버튼 → 포포가 병의 물로 손을 적시고 만진다(`World::begin_read`).
pub struct Read {
    /// 기록 키 `c2.find.<id>` — 바꾸지 않는다(0041).
    pub id: &'static str,
    /// 지도 위 자리(`atlas::SITES` 번호) — 그 자리의 지도마다 같은 글자 칸에 선다.
    pub site: usize,
    /// 땅 층의 글자.
    pub mark: char,
}

pub const READS: [Read; 4] = [
    // 햇볕 언덕(`tracks`): 낯선 씨앗 셋(어귀·큰 풀밭·들판 가)과 맴도는 발자국.
    Read {
        id: "hill.seed.mouth",
        site: HILL,
        mark: 'x',
    },
    Read {
        id: "hill.seed.grass",
        site: HILL,
        mark: 'y',
    },
    Read {
        id: "hill.seed.edge",
        site: HILL,
        mark: 'z',
    },
    Read {
        id: "hill.circling",
        site: HILL,
        mark: 'V',
    },
];

/// 맴도는 발자국(`READS` 번호): 읽으면 모모가 들판에 와 있다.
pub const CIRCLING: usize = 3;
/// 언덕의 낯선 씨앗 셋(`READS` 번호): 셋을 다 읽은 그 읽기 끝에 포포가 한 줄 더(H-2).
pub const SEEDS: [usize; 3] = [0, 1, 2];

pub fn find_key(id: &str) -> String {
    format!("c2.find.{id}")
}

/// 사람 하나가 서는 자리와 때.
pub struct Stand {
    pub who: Folk,
    pub site: usize,
    pub mark: char,
    pub here: fn(&Lore) -> bool,
}

pub const STANDS: [Stand; 3] = [
    // 라미는 황새 일이 끝날 때까지 어귀에서 기다린다(그 뒤의 자리는 M4 `stork`·`mark`에서).
    Stand {
        who: Folk::Rami,
        site: HILL,
        mark: 'L',
        here: |l| l.stage("stork") < Stage::Done,
    },
    // 모모는 발자국을 읽은 뒤에야 보인다 — 그 전엔 들판 어딘가를 뛰어다닌다. 만나면(`tracks` 끝) 둥지 어귀로 앞서 간다.
    Stand {
        who: Folk::Momo,
        site: HILL,
        mark: 'O',
        here: |l| l.found(CIRCLING) && l.stage("tracks") < Stage::Done,
    },
    // 둥지 어귀(H-4, 0347): 모모가 바람 고리 한가운데에서 갇힌 무리 곁에 있다. 말을 걸면 `herd`가 시작되고 동행이 된다.
    Stand {
        who: Folk::Momo,
        site: HILL,
        mark: 'Q',
        here: |l| l.stage("tracks") == Stage::Done && l.stage("herd") == Stage::NotYet,
    },
];

/// 이 자리의 들판에 함께 걷는 이(S11 T3 "사건이 정한 때부터 그 지역이 풀릴 때까지"): 언덕은 `herd`가 시작되면 모모,
/// 황새 일이 끝나면 떠난다. 월드는 이것으로 동행을 세운다(`World::sync_companion`).
pub fn companion_at(site: usize, l: &Lore) -> Option<crate::world::Who> {
    (site == HILL && l.stage("herd") >= Stage::Doing && l.stage("stork") < Stage::Done)
        .then_some(crate::world::Who::Momo)
}

/// 이 자리의 지키기를 시작해도 되나(0347): 언덕의 갇힌 무리는 모모와 함께(`herd` 시작) 들어섰을 때부터.
/// 사건이 없는 개발 지도는 늘 된다.
pub fn guard_open(site: Option<usize>, l: &Lore) -> bool {
    match site {
        Some(HILL) => l.stage("herd") >= Stage::Doing,
        _ => true,
    }
}

/// 기록이 정하는 2장 들판의 모습: 사건 단계와 읽은 것. 월드가 들고 다닌다(지역을 건너도 그대로).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lore {
    stages: [u8; VENTURES.len()],
    found: u32,
}

impl Lore {
    pub fn of(p: &Profile) -> Lore {
        let mut l = Lore::default();
        for (i, v) in VENTURES.iter().enumerate() {
            l.stages[i] = ventures::stage(p, v.id) as u8;
        }
        for (i, r) in READS.iter().enumerate() {
            if p.flag(&find_key(r.id)) {
                l.found |= 1 << i;
            }
        }
        l
    }

    pub fn stage(&self, id: &str) -> Stage {
        match VENTURES
            .iter()
            .position(|v| v.id == id)
            .map(|i| self.stages[i])
        {
            Some(2) => Stage::Done,
            Some(1) => Stage::Doing,
            _ => Stage::NotYet,
        }
    }

    pub fn found(&self, read: usize) -> bool {
        self.found & (1 << read) != 0
    }
}

/// 말을 걸면 하는 일.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meet {
    /// 라미와 처음(H-1): `tracks`가 시작된다.
    RamiFirst,
    /// 그 뒤의 라미: 짧은 한마디(차례로).
    RamiChat,
    /// 들판의 모모(H-3): `tracks`가 끝난다.
    MomoFirst,
    /// 둥지 어귀의 모모(H-4 처음, 0347): `herd`가 시작된다 — 모모가 동행이 되고 지키기가 열린다.
    MomoHerd,
}

pub fn meet(who: Folk, l: &Lore) -> Meet {
    match who {
        Folk::Rami if l.stage("tracks") == Stage::NotYet => Meet::RamiFirst,
        Folk::Rami => Meet::RamiChat,
        Folk::Momo if l.stage("tracks") < Stage::Done => Meet::MomoFirst,
        Folk::Momo => Meet::MomoHerd,
    }
}

/// 만남이 기록에 남기는 것: 라미와 처음이면 `tracks`를 "하는 중"으로, 들판의 모모를 만나면 `tracks`를 끝내고,
/// 둥지 어귀의 모모를 만나면 `herd`를 "하는 중"으로. 기록이 바뀌었으면 true.
pub fn record_meet(p: &mut Profile, m: Meet) -> bool {
    let (id, start) = match m {
        Meet::RamiFirst => ("tracks", true),
        Meet::RamiChat => return false,
        Meet::MomoFirst => ("tracks", false),
        Meet::MomoHerd => ("herd", true),
    };
    let Some(v) = ventures::get(id) else {
        return false;
    };
    if start {
        ventures::start(p, v)
    } else {
        ventures::finish(p, v)
    }
}

/// 이 자리(`atlas::SITES` 번호)의 지도에 선 사람들: (누구, 글자).
pub fn stands_at(site: usize, l: &Lore) -> impl Iterator<Item = (Folk, char)> + '_ {
    STANDS
        .iter()
        .filter(move |s| s.site == site && (s.here)(l))
        .map(|s| (s.who, s.mark))
}

/// 이 자리의 아직 안 읽은 것: (`READS` 번호, 글자).
pub fn unread_at(site: usize, l: &Lore) -> impl Iterator<Item = (usize, char)> + '_ {
    READS
        .iter()
        .enumerate()
        .filter(move |(i, r)| r.site == site && !l.found(*i))
        .map(|(i, r)| (i, r.mark))
}

/// 지역 지도(`wild::REGIONS` 번호)의 자리.
pub fn site_of(region: Option<usize>) -> Option<usize> {
    region
        .and_then(atlas::site_of_region)
        .filter(|&s| atlas::SITES[s].id.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_marks_sit_on_their_maps() {
        for (i, r) in READS.iter().enumerate() {
            assert!(READS[..i].iter().all(|q| q.id != r.id), "{} 두 번", r.id);
        }
        // 읽을 것·사람의 글자는 그 자리의 지도마다 꼭 한 칸, 땅(벽이 아닌 칸)에 있다.
        let marks: Vec<(usize, char)> = READS
            .iter()
            .map(|r| (r.site, r.mark))
            .chain(STANDS.iter().map(|s| (s.site, s.mark)))
            .collect();
        for (site, mark) in marks {
            let maps: Vec<usize> = (0..crate::wild::REGIONS.len())
                .filter(|&r| site_of(Some(r)) == Some(site))
                .collect();
            assert!(!maps.is_empty(), "{mark}의 자리에 지도가 있다");
            for r in maps {
                let p = crate::map::parse(crate::wild::REGIONS[r].rows);
                let n = p.marks.iter().filter(|(c, _)| *c == mark).count();
                assert_eq!(n, 1, "지도 {r}의 {mark}");
            }
        }
    }

    /// 언덕의 `tracks`: 라미와 처음 → 하는 중, 발자국을 읽으면 모모가 서고, 모모를 만나면 끝(모모는 자리를 뜬다).
    #[test]
    fn tracks_runs_through_rami_the_reads_and_momo() {
        let mut p = Profile::default();
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::Rami, &l), Meet::RamiFirst);
        let here = |p: &Profile| {
            stands_at(HILL, &Lore::of(p))
                .map(|s| s.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(here(&p), vec![Folk::Rami]);
        assert!(record_meet(&mut p, Meet::RamiFirst));
        assert_eq!(ventures::stage(&p, "tracks"), Stage::Doing);
        assert!(!record_meet(&mut p, Meet::RamiFirst), "한 번");
        assert_eq!(meet(Folk::Rami, &Lore::of(&p)), Meet::RamiChat);
        assert_eq!(unread_at(HILL, &Lore::of(&p)).count(), 4);
        p.set(&find_key(READS[CIRCLING].id));
        assert_eq!(unread_at(HILL, &Lore::of(&p)).count(), 3);
        assert_eq!(here(&p), vec![Folk::Rami, Folk::Momo]);
        let m = meet(Folk::Momo, &Lore::of(&p));
        assert!(record_meet(&mut p, m));
        assert!(ventures::done(&p, "tracks"));
        // 둥지 어귀의 모모(H-4): 말을 걸면 `herd`가 시작되고, 자리를 떠나 동행이 된다. 지키기는 그때부터 열린다.
        assert_eq!(here(&p), vec![Folk::Rami, Folk::Momo]);
        assert!(!guard_open(Some(HILL), &Lore::of(&p)));
        assert_eq!(companion_at(HILL, &Lore::of(&p)), None);
        let m = meet(Folk::Momo, &Lore::of(&p));
        assert_eq!(m, Meet::MomoHerd);
        assert!(record_meet(&mut p, m));
        assert_eq!(ventures::stage(&p, "herd"), Stage::Doing);
        assert_eq!(here(&p), vec![Folk::Rami]);
        assert!(guard_open(Some(HILL), &Lore::of(&p)));
        assert!(guard_open(None, &Lore::default()), "사건 없는 개발 지도");
        assert_eq!(
            companion_at(HILL, &Lore::of(&p)),
            Some(crate::world::Who::Momo)
        );
        // 지키기가 끝나도 황새 일이 끝날 때까지 함께 걷는다.
        assert!(ventures::finish(&mut p, ventures::get("herd").unwrap()));
        assert!(companion_at(HILL, &Lore::of(&p)).is_some());
        assert!(ventures::finish(&mut p, ventures::get("stork").unwrap()));
        assert_eq!(companion_at(HILL, &Lore::of(&p)), None);
    }
}
