//! 2장 맺음의 조각(`docs/chapter-2/endings.md`, 0443·0445) — 기록의 값으로 고르는 것. 지금은 "대답"과 "동행의 한마디".
//!
//! 포포의 "이제 어디로 갈 거야?"에 고른 답(1·2·3)은 `c2.end.answer`에 마지막 것 하나, 본 답마다 깃발 `c2.end.seen.<n>`
//! (맺음을 다시 보면 다시 묻는다 — 답은 바뀔 수 있고, 본 것은 남는다). 월드는 기록을 모른다: 장면은 `Step::Choose`로 묻고,
//! 앱이 `Cutscene::chosen`을 읽어 여기에 적는다.

use crate::i18n::Tr;
use crate::profile::Profile;

/// 고를 수 있는 답의 수(E-2).
pub const ANSWERS: u8 = 3;

/// 마지막으로 고른 답(1..=3, 0이면 아직).
pub const ANSWER_KEY: &str = "c2.end.answer";

/// 그 답을 한 번이라도 골랐다.
pub fn seen_key(n: u8) -> String {
    format!("c2.end.seen.{n}")
}

/// 고른 답(장면의 갈래 번호 0..3)을 적는다.
pub fn record_answer(p: &mut Profile, pick: u8) {
    let n = pick.min(ANSWERS - 1) + 1;
    p.set_count(ANSWER_KEY, u32::from(n));
    p.set(&seen_key(n));
}

/// 마지막 답(1..=3), 아직이면 None. 맺음의 조각(`Epilogue`, E-2b)이 읽는다.
#[cfg_attr(not(test), allow(dead_code))]
pub fn answer(p: &Profile) -> Option<u8> {
    match p.count(ANSWER_KEY) {
        n @ 1..=3 => Some(n as u8),
        _ => None,
    }
}

/// 본 답의 수 — 앨범의 맺음 칸(본 답의 점, 0447)이 읽는다. 발자국 "세 답을 다 들었다"는 같은 깃발을 `journal::C2_ANSWERS`로 센다.
pub fn answers_seen(p: &Profile) -> u8 {
    (1..=ANSWERS).filter(|n| p.flag(&seen_key(*n))).count() as u8
}

/// 맺음의 마지막 모닥불(E-1b)에서 한 줄씩 하는 이들 — 2장을 함께 걸은 동행과 포포, 말하는 차례대로(0445).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Companion {
    Momo,
    Kongi,
    Susu,
    Doto,
    Popo,
}

impl Companion {
    pub const ORDER: [Companion; 5] = [
        Companion::Momo,
        Companion::Kongi,
        Companion::Susu,
        Companion::Doto,
        Companion::Popo,
    ];
}

/// 한마디의 조건 — 모닥불 이야기(`banter::When::Rest`, 기록 `c2.banter.camp_*`)를 들었나.
#[derive(Clone, Copy, Debug)]
pub enum Heard {
    /// 이 모닥불 이야기를 들었다.
    Talk(&'static str),
    /// 모닥불 이야기를 이만큼 넘게 들었다(어느 것이든).
    AtLeast(u32),
}

/// 한마디 한 줄: 조건이 다 참인 줄 가운데 조건이 가장 많은 줄이 나간다(수다 표와 같은 규칙, 0357) — 같으면 표에서 앞의 것.
/// 조건 없는 줄이 동행마다 하나 있어 늘 무언가는 말한다(적게 들었으면 따뜻한 기본 말, endings.md 2).
pub struct Farewell {
    pub who: Companion,
    pub need: &'static [Heard],
    pub text: Tr,
}

/// 한마디 표(0445). 새 모닥불 이야기를 쓰면 그것을 되짚는 줄을 여기에 더한다.
pub const FAREWELLS: &[Farewell] = &[
    Farewell {
        who: Companion::Momo,
        need: &[],
        text: |s| s.fw_momo,
    },
    Farewell {
        who: Companion::Momo,
        need: &[Heard::Talk("camp_hill_momo")],
        text: |s| s.fw_momo_guide,
    },
    Farewell {
        who: Companion::Kongi,
        need: &[],
        text: |s| s.fw_kongi,
    },
    Farewell {
        who: Companion::Kongi,
        need: &[Heard::Talk("camp_water_dawn")],
        text: |s| s.fw_kongi_dream,
    },
    Farewell {
        who: Companion::Susu,
        need: &[],
        text: |s| s.fw_susu,
    },
    Farewell {
        who: Companion::Susu,
        need: &[Heard::AtLeast(FW_MANY)],
        text: |s| s.fw_susu_long,
    },
    Farewell {
        who: Companion::Doto,
        need: &[],
        text: |s| s.fw_doto,
    },
    Farewell {
        who: Companion::Doto,
        need: &[Heard::Talk("camp_hill_stall")],
        text: |s| s.fw_doto_half,
    },
    Farewell {
        who: Companion::Popo,
        need: &[],
        text: |s| s.fw_popo,
    },
    Farewell {
        who: Companion::Popo,
        need: &[Heard::Talk("camp_hill_stall")],
        text: |s| s.fw_popo_half,
    },
    Farewell {
        who: Companion::Popo,
        need: &[
            Heard::Talk("camp_hill_stall"),
            Heard::Talk("camp_hill_board"),
        ],
        text: |s| s.fw_popo_board,
    },
];

/// "많이 들었다"의 문턱 — 모닥불 이야기 여섯(언덕 셋·물가 숲 셋) 가운데 넷.
const FW_MANY: u32 = 4;

/// 들은 모닥불 이야기의 수.
fn camp_talks_heard(p: &Profile) -> u32 {
    crate::banter::BANTERS
        .iter()
        .filter(|b| b.when == crate::banter::When::Rest && p.flag(&crate::banter::key(b.id)))
        .count() as u32
}

impl Heard {
    fn holds(self, p: &Profile) -> bool {
        match self {
            Heard::Talk(id) => p.flag(&crate::banter::key(id)),
            Heard::AtLeast(n) => camp_talks_heard(p) >= n,
        }
    }
}

/// 그 동행의 한마디(표에 늘 기본 줄이 있다).
pub fn farewell(p: &Profile, who: Companion) -> Tr {
    let mut best: Option<&Farewell> = None;
    for f in FAREWELLS.iter().filter(|f| f.who == who) {
        if f.need.iter().all(|h| h.holds(p)) && best.is_none_or(|b| f.need.len() > b.need.len()) {
            best = Some(f);
        }
    }
    best.map(|f| f.text).unwrap_or(|s| s.fw_popo)
}

/// 맺음 장면에 끼울 조각 — 기록의 함수(`Lore::of`·`village::State::of`처럼). 다시 보기도 지금 기록으로 짓는다(endings.md 4).
/// 선반 물건·다시 묻기는 E-2c에서 더한다.
pub struct Epilogue {
    /// 마지막 모닥불의 한마디, 말하는 차례대로.
    pub farewells: [(Companion, Tr); 5],
}

impl Epilogue {
    pub fn of(p: &Profile) -> Epilogue {
        Epilogue {
            farewells: Companion::ORDER.map(|c| (c, farewell(p, c))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 마지막 답은 바뀌고, 본 답은 남는다(endings.md 3).
    #[test]
    fn the_last_answer_changes_and_the_seen_ones_stay() {
        let mut p = Profile::default();
        assert_eq!(answer(&p), None);
        assert_eq!(answers_seen(&p), 0);
        record_answer(&mut p, 0);
        assert_eq!(answer(&p), Some(1));
        record_answer(&mut p, 2);
        assert_eq!(answer(&p), Some(3));
        assert_eq!(answers_seen(&p), 2);
        record_answer(&mut p, 2);
        assert_eq!(answers_seen(&p), 2, "같은 답은 한 번");
        record_answer(&mut p, 1);
        assert_eq!(answers_seen(&p), ANSWERS);
    }

    /// 동행의 한마디(0445): 아무것도 안 들었으면 기본 말, 들은 이야기가 있으면 그것을 되짚는 말 — 더 구체적인 줄이 이긴다.
    #[test]
    fn farewells_recall_the_campfire_talks_heard() {
        let s = crate::i18n::Lang::Ko.strings();
        let line = |p: &Profile, c| (farewell(p, c))(s);
        let mut p = Profile::default();
        for c in Companion::ORDER {
            let base = FAREWELLS.iter().find(|f| f.who == c && f.need.is_empty());
            assert_eq!(line(&p, c), (base.expect("기본 말").text)(s), "{c:?}");
        }
        p.set(&crate::banter::key("camp_hill_stall"));
        assert_eq!(line(&p, Companion::Popo), s.fw_popo_half);
        assert_eq!(line(&p, Companion::Doto), s.fw_doto_half);
        assert_eq!(line(&p, Companion::Momo), s.fw_momo, "모모 이야기는 아직");
        p.set(&crate::banter::key("camp_hill_board"));
        assert_eq!(
            line(&p, Companion::Popo),
            s.fw_popo_board,
            "조건 둘이 하나를 이긴다"
        );
        assert_eq!(line(&p, Companion::Susu), s.fw_susu);
        for id in ["camp_water_miru", "camp_water_daru"] {
            p.set(&crate::banter::key(id));
        }
        assert_eq!(line(&p, Companion::Susu), s.fw_susu_long, "넷을 들었다");
        // 걷는 동안의 수다는 세지 않는다.
        let mut q = Profile::default();
        for id in [
            "hill_arrive",
            "hill_wind",
            "hill_grass",
            "hill_won",
            "hill_cave",
        ] {
            q.set(&crate::banter::key(id));
        }
        assert_eq!(line(&q, Companion::Susu), s.fw_susu);
        let ep = Epilogue::of(&p);
        assert_eq!(ep.farewells.map(|(c, _)| c), Companion::ORDER);
    }

    /// 표의 조건이 가리키는 이야기는 모두 모닥불 이야기로 있다(아이디를 잘못 쓰면 줄이 영영 안 나온다).
    #[test]
    fn farewell_needs_name_real_campfire_talks() {
        for f in FAREWELLS {
            for h in f.need {
                if let Heard::Talk(id) = h {
                    let b = crate::banter::by_id(id).unwrap_or_else(|| panic!("{id}"));
                    assert_eq!(b.when, crate::banter::When::Rest, "{id}");
                }
                if let Heard::AtLeast(n) = h {
                    let total = crate::banter::BANTERS
                        .iter()
                        .filter(|b| b.when == crate::banter::When::Rest)
                        .count() as u32;
                    assert!(*n <= total);
                }
            }
        }
    }
}
