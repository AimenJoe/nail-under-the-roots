//! 2장 동행 수다(0357): 들판을 걷는 동안 머리 위 말풍선으로 나오는 짧은 수다와, 모닥불에서 쉴 때의 긴 이야기.
//!
//! 규칙은 Valve의 규칙 표(Elan Ruskin, GDC 2012)와 같은 꼴이다 — 때(`When`)가 되면 조건(`Need`)이 다 참인 줄 가운데
//! **조건이 가장 많은 줄**이 나가고, 같으면 난수로 고른다. 한 번 한 수다는 기록 `c2.banter.<id>`에 남아 다시 나오지
//! 않는다(같은 농담이 되풀이되지 않게, 0357). 월드는 이 표를 읽어 고르고 말풍선을 띄울 뿐이고, 기록은 앱이 적는다
//! (`AdvEvent::Banter`). 글은 `i18n`의 `bt_*`.

use crate::i18n::Tr;
use crate::lore::Lore;
use crate::ventures::Stage;

/// 누가 말하나. `Me`는 지금 걷는 캐릭터 — Naïl의 말투로 쓴 줄은 `Need::Nail`을 단다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Me,
    Popo,
    Momo,
}

/// 언제 고르나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// 지역에 들어서서 조금 걸은 뒤(한 번 들어설 때 한 번 묻는다).
    Arrive,
    /// 지도 글자 칸 곁(`BANTER_NEAR_R` 안).
    Near(char),
    /// 싸움 없이 한동안 걸었다(`BANTER_IDLE`마다 묻는다).
    Idle,
    /// 깨어 있던 적이 다 쓰러졌다.
    Won,
    /// 체력이 하나 남았다(싸움이 끝난 뒤).
    Hurt,
    /// 모닥불에서 쉬었다 — 말풍선이 아니라 대화창으로(긴 이야기).
    Rest,
}

/// 조건. 셀수록 구체적이다.
#[derive(Clone, Copy, Debug)]
pub enum Need {
    /// 이 지역(`atlas::SITES` 번호).
    Site(usize),
    /// Naïl로 걷고 있다(Naïl의 말이 든 줄).
    Nail,
    /// 모모가 곁에 동행으로 있다.
    Momo,
    /// 사건이 이 단계 이상이다.
    AtLeast(&'static str, Stage),
    /// 사건이 이 단계보다 앞이다.
    Before(&'static str, Stage),
    /// 원정대가 돌아왔다(H-8 뒤).
    Home,
    /// 이 수다를 먼저 했다.
    After(&'static str),
}

/// 고를 때 보는 것. 월드가 채운다.
#[derive(Clone, Copy, Debug)]
pub struct Ctx<'a> {
    pub site: Option<usize>,
    pub nail: bool,
    pub momo: bool,
    pub lore: &'a Lore,
}

impl Need {
    fn holds(self, c: &Ctx, said: &dyn Fn(&str) -> bool) -> bool {
        match self {
            Need::Site(s) => c.site == Some(s),
            Need::Nail => c.nail,
            Need::Momo => c.momo,
            Need::AtLeast(id, st) => c.lore.stage(id) >= st,
            Need::Before(id, st) => c.lore.stage(id) < st,
            Need::Home => c.lore.home(),
            Need::After(id) => said(id),
        }
    }
}

/// 한 마디.
#[derive(Clone, Copy)]
pub struct Line {
    pub who: Voice,
    pub text: Tr,
}

/// 수다 한 토막.
pub struct Banter {
    /// 기록 키 `c2.banter.<id>` — 바꾸지 않는다.
    pub id: &'static str,
    pub when: When,
    pub need: &'static [Need],
    pub lines: &'static [Line],
}

/// 기록 키.
pub fn key(id: &str) -> String {
    format!("c2.banter.{id}")
}

const fn l(who: Voice, text: Tr) -> Line {
    Line { who, text }
}

use crate::atlas::{HILL, WATER};
use Voice::{Me, Momo, Popo};

/// 수다 표. 새 지역 = 그 지역의 줄들. 아이디는 바꾸지 않는다(기록 키).
pub const BANTERS: &[Banter] = &[
    // 햇볕 언덕 — 걷는 동안.
    Banter {
        id: "hill_arrive",
        when: When::Arrive,
        need: &[Need::Site(HILL), Need::Nail],
        lines: &[
            // 코는 두더지 Naïl이, 눈은 너구리 포포가 좋다.
            l(Me, |s| s.bt_hill_arrive_1),
            l(Popo, |s| s.bt_hill_arrive_2),
        ],
    },
    Banter {
        id: "hill_wind",
        when: When::Idle,
        need: &[
            Need::Site(HILL),
            Need::Nail,
            Need::Before("stork", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_hill_wind_1),
            l(Me, |s| s.bt_hill_wind_2),
            l(Popo, |s| s.bt_hill_wind_3),
        ],
    },
    Banter {
        id: "hill_grass",
        when: When::Idle,
        need: &[Need::Site(HILL)],
        lines: &[l(Popo, |s| s.bt_hill_grass_1)],
    },
    Banter {
        id: "hill_won",
        when: When::Won,
        need: &[Need::Site(HILL)],
        lines: &[l(Popo, |s| s.bt_hill_won_1), l(Popo, |s| s.bt_hill_won_2)],
    },
    Banter {
        id: "hill_won_momo",
        when: When::Won,
        need: &[Need::Site(HILL), Need::Momo, Need::Nail],
        lines: &[
            l(Momo, |s| s.bt_hill_wonm_1),
            l(Me, |s| s.bt_hill_wonm_2),
            l(Momo, |s| s.bt_hill_wonm_3),
        ],
    },
    Banter {
        id: "hill_momo_walk",
        when: When::Idle,
        need: &[Need::Site(HILL), Need::Momo],
        lines: &[
            l(Momo, |s| s.bt_hill_mwalk_1),
            l(Popo, |s| s.bt_hill_mwalk_2),
            l(Momo, |s| s.bt_hill_mwalk_3),
        ],
    },
    Banter {
        id: "hill_cave",
        when: When::Near('u'),
        need: &[Need::Site(HILL), Need::Nail],
        lines: &[l(Popo, |s| s.bt_hill_cave_1), l(Me, |s| s.bt_hill_cave_2)],
    },
    Banter {
        id: "hill_clack",
        when: When::Idle,
        need: &[
            Need::Site(HILL),
            Need::Nail,
            Need::AtLeast("stork", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_hill_clack_1),
            l(Me, |s| s.bt_hill_clack_2),
            l(Popo, |s| s.bt_hill_clack_3),
        ],
    },
    Banter {
        id: "hill_quiet",
        when: When::Idle,
        need: &[Need::Site(HILL), Need::Nail, Need::Home],
        lines: &[l(Popo, |s| s.bt_hill_quiet_1), l(Me, |s| s.bt_hill_quiet_2)],
    },
    Banter {
        id: "hill_hurt",
        when: When::Hurt,
        need: &[Need::Site(HILL)],
        lines: &[l(Popo, |s| s.bt_hill_hurt_1)],
    },
    // 햇볕 언덕 — 모닥불에서(긴 이야기, 대화창).
    Banter {
        id: "camp_hill_stall",
        when: When::Rest,
        need: &[Need::Site(HILL), Need::Nail],
        lines: &[
            l(Popo, |s| s.bt_camp_stall_1),
            l(Me, |s| s.bt_camp_stall_2),
            l(Popo, |s| s.bt_camp_stall_3),
            l(Me, |s| s.bt_camp_stall_4),
        ],
    },
    Banter {
        id: "camp_hill_momo",
        when: When::Rest,
        need: &[Need::Site(HILL), Need::Nail, Need::Momo],
        lines: &[
            l(Momo, |s| s.bt_camp_momo_1),
            l(Popo, |s| s.bt_camp_momo_2),
            l(Momo, |s| s.bt_camp_momo_3),
            l(Me, |s| s.bt_camp_momo_4),
            l(Momo, |s| s.bt_camp_momo_5),
        ],
    },
    Banter {
        id: "camp_hill_board",
        when: When::Rest,
        need: &[
            Need::Site(HILL),
            Need::Nail,
            Need::Home,
            Need::After("camp_hill_stall"),
        ],
        lines: &[
            l(Popo, |s| s.bt_camp_board_1),
            l(Me, |s| s.bt_camp_board_2),
            l(Popo, |s| s.bt_camp_board_3),
        ],
    },
    // 물가 숲(0369) — 걷는 동안. 동행(콩이)은 둑 위로(`weir`)부터라 아직 포포와 둘.
    Banter {
        id: "water_arrive",
        when: When::Arrive,
        // 포포의 틀린 읽기(regions "되풀이": 물소리 → "비가 오려나 봐") — 미루가 "비는 왔어"라고 하기 전에만.
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::Before("dry", Stage::Doing),
        ],
        lines: &[
            l(Popo, |s| s.bt_water_arrive_1),
            l(Me, |s| s.bt_water_arrive_2),
        ],
    },
    Banter {
        id: "water_bed",
        when: When::Idle,
        need: &[Need::Site(WATER), Need::Before("jam", Stage::Done)],
        lines: &[l(Popo, |s| s.bt_water_bed_1)],
    },
    Banter {
        id: "water_jam",
        when: When::Idle,
        // "우리 탓 아니지?"(regions "되풀이" — 물가 숲은 가지 더미, 우리 탓).
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::AtLeast("jam", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_water_jam_1),
            l(Me, |s| s.bt_water_jam_2),
            l(Popo, |s| s.bt_water_jam_3),
        ],
    },
    Banter {
        id: "water_pole",
        when: When::Idle,
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::AtLeast("ferry", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_water_pole_1),
            l(Me, |s| s.bt_water_pole_2),
            l(Popo, |s| s.bt_water_pole_3),
        ],
    },
    Banter {
        id: "water_reeds",
        when: When::Near(crate::wild::REED_MARK),
        need: &[Need::Site(WATER)],
        lines: &[l(Popo, |s| s.bt_water_reeds_1)],
    },
    Banter {
        id: "water_won",
        when: When::Won,
        need: &[Need::Site(WATER)],
        lines: &[l(Popo, |s| s.bt_water_won_1), l(Popo, |s| s.bt_water_won_2)],
    },
    Banter {
        id: "water_hurt",
        when: When::Hurt,
        need: &[Need::Site(WATER)],
        lines: &[l(Popo, |s| s.bt_water_hurt_1)],
    },
    // 물가 숲 — 모닥불에서(나루의 첫 쉬기는 나루의 밤 장면이 먼저).
    Banter {
        id: "camp_water_miru",
        when: When::Rest,
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::AtLeast("dry", Stage::Doing),
        ],
        lines: &[
            l(Popo, |s| s.bt_camp_miru_1),
            l(Me, |s| s.bt_camp_miru_2),
            l(Popo, |s| s.bt_camp_miru_3),
            l(Me, |s| s.bt_camp_miru_4),
        ],
    },
    Banter {
        id: "camp_water_daru",
        when: When::Rest,
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::AtLeast("jam", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_camp_daru_1),
            l(Me, |s| s.bt_camp_daru_2),
            l(Popo, |s| s.bt_camp_daru_3),
            l(Me, |s| s.bt_camp_daru_4),
        ],
    },
    Banter {
        id: "camp_water_dawn",
        when: When::Rest,
        need: &[
            Need::Site(WATER),
            Need::Nail,
            Need::AtLeast("ferry", Stage::Done),
        ],
        lines: &[
            l(Popo, |s| s.bt_camp_dawn_1),
            l(Me, |s| s.bt_camp_dawn_2),
            l(Popo, |s| s.bt_camp_dawn_3),
        ],
    },
];

/// 이 때에 나갈 수다: 아직 안 했고 조건이 다 참인 줄 가운데 조건이 가장 많은 것, 같으면 `roll`(0..1)로 고른다.
pub fn pick(
    when: When,
    c: &Ctx,
    said: &dyn Fn(&str) -> bool,
    roll: f32,
) -> Option<&'static Banter> {
    let ok: Vec<&Banter> = BANTERS
        .iter()
        .filter(|b| b.when == when && !said(b.id))
        .filter(|b| b.need.iter().all(|n| n.holds(c, said)))
        .collect();
    let best = ok.iter().map(|b| b.need.len()).max()?;
    let top: Vec<&&Banter> = ok.iter().filter(|b| b.need.len() == best).collect();
    let i = ((roll.clamp(0.0, 0.999)) * top.len() as f32) as usize;
    Some(top[i.min(top.len() - 1)])
}

/// 아이디로 찾기(이어하기·시험).
pub fn by_id(id: &str) -> Option<&'static Banter> {
    BANTERS.iter().find(|b| b.id == id)
}

/// 한 마디가 머리 위에 떠 있는 시간(초): 글이 길수록 길게.
pub fn line_secs(text: &str) -> f32 {
    let n = text.chars().count() as f32;
    (crate::tuning::BANTER_LINE_BASE + n * crate::tuning::BANTER_LINE_PER_CHAR)
        .min(crate::tuning::BANTER_LINE_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(lore: &Lore, momo: bool) -> Ctx<'_> {
        Ctx {
            site: Some(HILL),
            nail: true,
            momo,
            lore,
        }
    }

    #[test]
    fn ids_are_unique_and_every_line_has_text_in_every_language() {
        let mut ids: Vec<&str> = BANTERS.iter().map(|b| b.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), BANTERS.len(), "수다 아이디가 겹친다");
        for lang in crate::i18n::Lang::ALL {
            let s = lang.strings();
            for b in BANTERS {
                assert!(!b.lines.is_empty());
                for ln in b.lines {
                    assert!(!(ln.text)(s).is_empty(), "{} {lang:?}", b.id);
                }
            }
        }
    }

    /// Naïl의 말이 든 줄은 `Need::Nail`을 단다(모모·도토로 걸을 때 Naïl의 말투가 나오지 않게).
    #[test]
    fn lines_spoken_by_me_need_nail() {
        for b in BANTERS {
            if b.lines.iter().any(|l| l.who == Voice::Me) {
                assert!(b.need.iter().any(|n| matches!(n, Need::Nail)), "{}", b.id);
            }
            if b.lines.iter().any(|l| l.who == Voice::Momo) {
                assert!(b.need.iter().any(|n| matches!(n, Need::Momo)), "{}", b.id);
            }
        }
    }

    /// 물가 숲(0369): 미루를 만나기 전의 첫 수다는 포포의 틀린 읽기, 가지 더미 뒤엔 "우리 탓", 나루의 밤 뒤엔 장대.
    /// 갈대 수다는 나루 지도의 갈대 칸 곁에서 고른다.
    #[test]
    fn water_banter_follows_the_ventures() {
        let mut p = crate::profile::Profile::default();
        let none = |_: &str| false;
        let at = |p: &crate::profile::Profile| Lore::of(p);
        let lore = at(&p);
        let c = Ctx {
            site: Some(WATER),
            ..ctx(&lore, false)
        };
        assert_eq!(
            pick(When::Arrive, &c, &none, 0.0).unwrap().id,
            "water_arrive"
        );
        assert_eq!(pick(When::Idle, &c, &none, 0.0).unwrap().id, "water_bed");
        assert!(
            pick(When::Rest, &c, &none, 0.0).is_none(),
            "미루를 만나기 전엔 모닥불 이야기가 없다"
        );
        crate::ventures::start(&mut p, crate::ventures::get("dry").unwrap());
        let lore = at(&p);
        let c = Ctx {
            site: Some(WATER),
            ..ctx(&lore, false)
        };
        assert!(
            pick(When::Arrive, &c, &none, 0.0).is_none(),
            "미루가 '비는 왔어' 한 뒤엔 틀린 읽기가 없다"
        );
        assert_eq!(
            pick(When::Rest, &c, &none, 0.0).unwrap().id,
            "camp_water_miru"
        );
        for id in ["dry", "jam", "ferry"] {
            crate::ventures::finish(&mut p, crate::ventures::get(id).unwrap());
        }
        let lore = at(&p);
        let c = Ctx {
            site: Some(WATER),
            ..ctx(&lore, false)
        };
        let idle: Vec<&str> = (0..8)
            .filter_map(|i| pick(When::Idle, &c, &none, i as f32 / 8.0))
            .map(|b| b.id)
            .collect();
        assert!(idle.contains(&"water_jam") && idle.contains(&"water_pole"));
        assert!(!idle.contains(&"water_bed"));
        assert_eq!(
            pick(When::Near(crate::wild::REED_MARK), &c, &none, 0.0)
                .unwrap()
                .id,
            "water_reeds"
        );
        // 언덕에서는 물가 수다가 없다.
        let hill = ctx(&lore, false);
        assert!(pick(When::Near(crate::wild::REED_MARK), &hill, &none, 0.0).is_none());
    }

    /// 가장 구체적인 줄이 이기고, 한 번 한 것은 다시 안 나온다.
    #[test]
    fn the_most_specific_unsaid_line_wins() {
        let lore = Lore::default();
        let none = |_: &str| false;
        // 모모가 곁에 있으면 모모의 승리 수다(조건 셋)가 포포 혼자의 것(조건 하나)을 이긴다.
        let b = pick(When::Won, &ctx(&lore, true), &none, 0.0).unwrap();
        assert_eq!(b.id, "hill_won_momo");
        let b = pick(When::Won, &ctx(&lore, false), &none, 0.0).unwrap();
        assert_eq!(b.id, "hill_won");
        let said = |id: &str| id == "hill_won";
        assert!(pick(When::Won, &ctx(&lore, false), &said, 0.0).is_none());
        // 다른 지역에서는 언덕 수다가 없다.
        let away = Ctx {
            site: None,
            ..ctx(&lore, false)
        };
        assert!(pick(When::Idle, &away, &none, 0.5).is_none());
    }
}
