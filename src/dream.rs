//! 실의 꿈(docs/decisions/0055): 누룩 할매의 실이 기억하는 물든 모습들과 꿈속에서 다시 싸운다(Hollow Knight Godhome 자리).
//!
//! 마을 할매 곁 실 고리(`X`)에서 고른다. 이긴 길의 주인만 열린다. 앞의 넷을 다 이기면 넷을 이어서 꾸는 줄이 열린다
//! (넷째 길의 무무(0275 P5)는 따로 한 줄 — 옆 굴은 고르는 길이라 이어서 꾸기에 넣지 않는다).
//! 2장의 주인 다섯(0478)은 그 뒤에 — 저마다 제 싸움터에서(`KEEPERS`, 월드는 `World::dream_keeper`), 2장이 열린 기록에만 보인다.
//! 기록은 가장 빠른 시간(0.1초)과 안 맞고 이김(★)만 남는다. 이야기·통계·반딧불은 남기지 않는다(꿈이니까).

use crate::enemy::Kind;
use crate::profile::{key, Profile};
use crate::{ventures, wild};

/// 꿈의 길의 주인(나오는 순서 = 이어서 꾸기 순서).
pub const BOSSES: [Kind; 5] = [Kind::Chief, Kind::Momo, Kind::Doto, Kind::Kongi, Kind::Mumu];
/// 이어서 꾸기에 드는 앞의 보스 수.
pub const RUSH: usize = 4;
/// 이어서 꾸기의 줄 번호. 그 뒤는 2장의 주인(`KEEPERS`).
pub const ALL_ROW: usize = BOSSES.len();

/// 2장의 주인 한 줄(0478): 누구를, 어느 사건에서 만났고, 어느 지도에서 싸우나.
pub struct Keeper {
    pub kind: Kind,
    /// 주인의 사건(`ventures`) — 끝났으면 꿀 수 있다.
    pub venture: &'static str,
    pub region: usize,
}

/// 2장의 주인(만나는 순서). 까치 내외는 둘이 한 줄이다(마리로 센다).
pub const KEEPERS: [Keeper; 5] = [
    Keeper {
        kind: Kind::Stork,
        venture: "stork",
        region: wild::HILL_FULL,
    },
    Keeper {
        kind: Kind::Beaver,
        venture: "beaver",
        region: wild::DAM,
    },
    Keeper {
        kind: Kind::Mari,
        venture: "magpie",
        region: wild::TOP,
    },
    Keeper {
        kind: Kind::Jay,
        venture: "jay",
        region: wild::GARDEN,
    },
    Keeper {
        kind: Kind::Warden,
        venture: "warden",
        region: wild::PASS,
    },
];

impl Keeper {
    /// 꿈속의 이야기: 이 주인의 사건 앞은 다 끝났고 이 사건은 하는 중 — 월드가 싸움 바로 앞의 모습으로 선다.
    pub fn story(&self) -> Profile {
        let mut p = Profile::default();
        p.set(key::C2_OPEN);
        for v in ventures::VENTURES.iter() {
            ventures::start(&mut p, v);
            if v.id == self.venture {
                break;
            }
            ventures::finish(&mut p, v);
        }
        p
    }
}

/// 그 줄이 2장의 주인이면 그 주인.
pub fn keeper(row: usize) -> Option<&'static Keeper> {
    row.checked_sub(ALL_ROW + 1).and_then(|i| KEEPERS.get(i))
}

/// 고르기 창에 보이는 줄(차례대로): 1장의 것은 늘, 2장의 주인은 2장이 열린 기록에만(그 전엔 "???"로도 알리지 않는다).
pub fn rows(p: &Profile) -> Vec<usize> {
    let more = if p.flag(key::C2_OPEN) {
        KEEPERS.len()
    } else {
        0
    };
    (0..=ALL_ROW + more).collect()
}
/// 꿈의 모모는 세 번째 모습(한 수씩 다 배운).
pub const MOMO_LEVEL: u8 = 3;
/// 이어서 꾸기에서 보스 사이에 돌아오는 체력.
pub const RUSH_HEAL: i32 = 2;
/// 꿈에서 이긴 서로 다른 길의 주인 수(저널·업적 — 1장의 주인만 센다, 0478).
pub const KEY_WINS: &str = "dream.wins";

/// 이 줄을 꿀 수 있나(그 보스를 한 번이라도 이겼나, 이어서 꾸기는 넷 다).
pub fn unlocked(p: &Profile, row: usize) -> bool {
    if let Some(k) = keeper(row) {
        return ventures::stage(p, k.venture) == ventures::Stage::Done;
    }
    match BOSSES.get(row) {
        Some(Kind::Chief) => p.flag(key::BORI_BACK),
        Some(Kind::Momo) => p.count(key::MOMO_WINS) >= 1,
        Some(Kind::Doto) => p.flag(key::DOTO_MEMORY),
        Some(Kind::Kongi) => p.flag(key::KONGI_BACK),
        Some(Kind::Mumu) => p.flag(key::MUMU_FREED),
        Some(_) => false,
        None => (0..RUSH).all(|r| unlocked(p, r)),
    }
}

/// 이 줄에서 싸울 보스들.
pub fn queue(row: usize) -> Vec<Kind> {
    if let Some(k) = keeper(row) {
        return vec![k.kind];
    }
    match BOSSES.get(row) {
        Some(k) => vec![*k],
        None => BOSSES[..RUSH].to_vec(),
    }
}

/// 기록 키(바꾸지 않는다, 0041): 가장 빠른 시간(0.1초, 0 = 아직), 안 맞고 이김.
pub fn key_best(row: usize) -> String {
    if let Some(k) = keeper(row) {
        return format!("dream.{:?}", k.kind);
    }
    match BOSSES.get(row) {
        Some(k) => format!("dream.{k:?}"),
        None => "dream.all".to_string(),
    }
}
pub fn key_clean(row: usize) -> String {
    format!("{}.nohit", key_best(row))
}

/// 이겼다: 더 빠르면 시간을 바꾸고, 안 맞았으면 ★. 더 빨랐으면 true.
pub fn record(p: &mut Profile, row: usize, secs: f32, clean: bool) -> bool {
    let tenths = ((secs * 10.0).round() as u32).max(1);
    let k = key_best(row);
    let old = p.count(&k);
    let better = old == 0 || tenths < old;
    if better {
        p.set_count(&k, tenths);
    }
    if clean {
        p.set(&key_clean(row));
    }
    let wins = (0..BOSSES.len())
        .filter(|r| p.count(&key_best(*r)) > 0)
        .count() as u32;
    p.set_count(KEY_WINS, wins);
    better
}

/// 0.1초 단위 → "1:23.4".
pub fn fmt_time(tenths: u32) -> String {
    format!("{}:{:02}.{}", tenths / 600, (tenths / 10) % 60, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_open_with_story_and_rush_needs_all() {
        let mut p = Profile::default();
        assert!(!rows(&p).into_iter().any(|r| unlocked(&p, r)));
        p.set(key::BORI_BACK);
        p.add(key::MOMO_WINS, 1);
        assert!(unlocked(&p, 0) && unlocked(&p, 1) && !unlocked(&p, 2));
        p.set(key::DOTO_MEMORY);
        p.set(key::KONGI_BACK);
        assert!(unlocked(&p, BOSSES.len()), "넷 다 이기면 이어서 꾸기");
        assert_eq!(queue(BOSSES.len()).len(), 4);
        assert_eq!(queue(2), vec![Kind::Doto]);
        assert!(!unlocked(&p, 4), "무무는 풀어 준 뒤에");
        p.set(key::MUMU_FREED);
        assert!(unlocked(&p, 4) && queue(4) == vec![Kind::Mumu]);
    }

    #[test]
    fn record_keeps_the_fastest_and_counts_bosses() {
        let mut p = Profile::default();
        assert!(record(&mut p, 1, 42.34, false));
        assert_eq!(p.count(&key_best(1)), 423);
        assert!(!record(&mut p, 1, 50.0, true), "느리면 시간은 그대로");
        assert_eq!(p.count(&key_best(1)), 423);
        assert!(p.flag(&key_clean(1)), "안 맞고 이긴 건 남는다");
        assert!(record(&mut p, 1, 30.0, false));
        assert_eq!(p.count(KEY_WINS), 1);
        record(&mut p, 3, 61.0, false);
        assert_eq!(p.count(KEY_WINS), 2);
        record(&mut p, BOSSES.len(), 200.0, false);
        assert_eq!(p.count(KEY_WINS), 2, "이어서 꾸기는 보스 수에 안 센다");
        assert_eq!(fmt_time(845), "1:24.5");
    }

    /// 2장의 주인(0478): 2장이 열린 기록에만 줄이 보이고, 그 주인의 사건이 끝나야 꾼다. 저널·업적이 세는 수는 1장의 것만.
    #[test]
    fn keeper_rows_open_after_their_venture() {
        let mut p = Profile::default();
        assert_eq!(rows(&p).len(), ALL_ROW + 1);
        p.set(key::C2_OPEN);
        assert_eq!(rows(&p).len(), ALL_ROW + 1 + KEEPERS.len());
        let mut keys: Vec<String> = rows(&p).into_iter().map(key_best).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(
            keys.len(),
            ALL_ROW + 1 + KEEPERS.len(),
            "기록 키는 저마다 하나"
        );
        for (i, k) in KEEPERS.iter().enumerate() {
            let row = ALL_ROW + 1 + i;
            let mut q = k.story();
            assert!(!unlocked(&q, row), "{} — 싸우는 중", k.venture);
            ventures::finish(&mut q, ventures::get(k.venture).unwrap());
            assert!(unlocked(&q, row));
            assert_eq!(queue(row), vec![k.kind]);
            record(&mut q, row, 60.0, true);
            assert_eq!(q.count(KEY_WINS), 0);
        }
    }
}
