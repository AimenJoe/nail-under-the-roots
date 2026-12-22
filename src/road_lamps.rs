//! 새 사람들의 등불(2장 S7b G3, 0472): 2장에서 만난 다섯(라미·미루·하미·토리·조청 할배)이 **사는 자리**에 등불을 나눠 준다.
//! 마을의 이웃 등불(`lanterns.rs`, 0304)과 같은 모양 — 모은 반딧불을 내면 그 사람의 짧은 이야기가 하나 열린다. 다른 것:
//!
//! - 사람마다 **둘**(지난날이 아니라 요즘 어떻게 지내는가). 값은 마을 등불의 첫·둘째 값 그대로(`lanterns::COST`).
//! - 창이 아니라 자리에서 건넨다: 그 사람의 일이 다 끝나면(`open`) 곁에 **빈 등불**이 선다(`World::road_lamp`) — 말 걸기와
//!   따로라 말만 하고 지나갈 수 있다.
//! - 첫 등불은 지도에 불빛 하나(걷는 지도 `atlas::Lore::lamps`·라미의 판자), 둘째 등불은 **배웅** — 다니기가 조금 편해진다.
//!   싸움의 수치는 하나도 바꾸지 않고, 등불이 없어도 못 가는 곳은 없다(시험 `road_lamps_never_gate`).
//!
//! 기록은 수 `c2.lamp.<사람>`(0..=2) — 키 이름은 바꾸지 않는다(0041).

use crate::art::Face;
use crate::cutscene::Speaker;
use crate::i18n::Tr;
use crate::lanterns::COST;
use crate::lore::{Folk, Lore};
use crate::profile::Profile;
use crate::talents::KEY_LIGHT;
use crate::ventures::Stage;
use macroquad::prelude::*;

/// 표의 차례(번호).
pub const RAMI: usize = 0;
pub const MIRU: usize = 1;
pub const HAMI: usize = 2;
pub const TORI: usize = 3;
pub const JOCHEONG: usize = 4;
pub const COUNT: usize = 5;
/// 사람마다 이야기 수.
pub const STAGES: usize = 2;

/// 이야기의 한 줄: 말하는 이(그 사람 · 포포)·글·얼굴. 플레이어 배우의 말은 두지 않는다 — 풀린 뒤의 들판은 모모·도토로도 걷는다(0330).
#[derive(Clone, Copy)]
pub enum Line {
    Them(Tr, Face),
    Popo(Tr, Face),
}

pub struct Scene {
    pub title: Tr,
    pub lines: &'static [Line],
}

pub struct RoadLamp {
    pub name: Tr,
    pub speaker: Speaker,
    /// 들판에 서는 사람(`World::folk_here`). 토리·조청 할배는 풀린 주인의 몸이라 `World::road_lamp`이 따로 찾는다.
    pub folk: Option<Folk>,
    pub key: &'static str,
    /// 걷는 지도의 자리(`atlas::SITES`) — 거기 서 있을 때만 건넨다(먼 데 나와 있으면 등불도 없다).
    pub site: usize,
    /// 앨범에서 다시 틀 때의 배경(지역, 설 글자).
    pub stage: (usize, char),
    /// 그 사람의 자리에서 등불 발까지(px).
    pub off: Vec2,
    pub open: fn(&Lore) -> bool,
    pub scenes: [Scene; STAGES],
}

use Line::{Popo as P, Them as T};

pub const ALL: [RoadLamp; COUNT] = [
    RoadLamp {
        name: |s| s.name_rami,
        speaker: Speaker::Rami,
        folk: Some(Folk::Rami),
        key: "c2.lamp.rami",
        site: crate::atlas::HEAD,
        stage: (crate::wild::TRAILHEAD, 'P'),
        off: vec2(-22.0, 16.0),
        // 샛길을 다 알려 준 뒤(그 부탁을 가리지 않게).
        open: |l| l.paths() == 2,
        scenes: [
            Scene {
                title: |s| s.wl_rami1_t,
                lines: &[
                    T(|s| s.wl_rami1_1, Face::Happy),
                    T(|s| s.wl_rami1_2, Face::Normal),
                    P(|s| s.wl_rami1_3, Face::Normal),
                    T(|s| s.wl_rami1_4, Face::Happy),
                    T(|s| s.wl_rami1_5, Face::Normal),
                ],
            },
            Scene {
                title: |s| s.wl_rami2_t,
                lines: &[
                    T(|s| s.wl_rami2_1, Face::Normal),
                    P(|s| s.wl_rami2_2, Face::Worried),
                    T(|s| s.wl_rami2_3, Face::Normal),
                    T(|s| s.wl_rami2_4, Face::Happy),
                    P(|s| s.wl_rami2_5, Face::Normal),
                    T(|s| s.wl_rami2_6, Face::Happy),
                ],
            },
        ],
    },
    RoadLamp {
        name: |s| s.name_miru,
        speaker: Speaker::Miru,
        folk: Some(Folk::Miru),
        key: "c2.lamp.miru",
        site: crate::atlas::WATER,
        stage: (crate::wild::FERRY, 'P'),
        off: vec2(-20.0, 5.0),
        // 수달 아이의 조개를 돌려준 뒤.
        open: |l| l.shell() == 3,
        scenes: [
            Scene {
                title: |s| s.wl_miru1_t,
                lines: &[
                    T(|s| s.wl_miru1_1, Face::Happy),
                    P(|s| s.wl_miru1_2, Face::Normal),
                    T(|s| s.wl_miru1_3, Face::Happy),
                    T(|s| s.wl_miru1_4, Face::Normal),
                    T(|s| s.wl_miru1_5, Face::Happy),
                    P(|s| s.wl_miru1_6, Face::Normal),
                    T(|s| s.wl_miru1_7, Face::Happy),
                ],
            },
            Scene {
                title: |s| s.wl_miru2_t,
                lines: &[
                    T(|s| s.wl_miru2_1, Face::Worried),
                    P(|s| s.wl_miru2_2, Face::Normal),
                    T(|s| s.wl_miru2_3, Face::Normal),
                    T(|s| s.wl_miru2_4, Face::Happy),
                    P(|s| s.wl_miru2_5, Face::Happy),
                    T(|s| s.wl_miru2_6, Face::Happy),
                ],
            },
        ],
    },
    RoadLamp {
        name: |s| s.name_hami,
        speaker: Speaker::Hami,
        folk: Some(Folk::Hami),
        key: "c2.lamp.hami",
        site: crate::atlas::CANOPY,
        stage: (crate::wild::BOUGHS, 'P'),
        off: vec2(-20.0, 5.0),
        // 새 바구니가 돌고, 윗마을 아이의 그림이 걸린 뒤.
        open: |l| l.kid().is_some() && l.stage("lift") == Stage::Done,
        scenes: [
            Scene {
                title: |s| s.wl_hami1_t,
                lines: &[
                    T(|s| s.wl_hami1_1, Face::Happy),
                    T(|s| s.wl_hami1_2, Face::Normal),
                    P(|s| s.wl_hami1_3, Face::Worried),
                    T(|s| s.wl_hami1_4, Face::Normal),
                    T(|s| s.wl_hami1_5, Face::Happy),
                ],
            },
            Scene {
                title: |s| s.wl_hami2_t,
                lines: &[
                    T(|s| s.wl_hami2_1, Face::Normal),
                    P(|s| s.wl_hami2_2, Face::Normal),
                    T(|s| s.wl_hami2_3, Face::Happy),
                    T(|s| s.wl_hami2_4, Face::Normal),
                    T(|s| s.wl_hami2_5, Face::Happy),
                ],
            },
        ],
    },
    RoadLamp {
        name: |s| s.name_tori,
        speaker: Speaker::Tori,
        folk: None,
        key: "c2.lamp.tori",
        site: crate::atlas::GARDEN,
        stage: (crate::wild::GARDEN, 'P'),
        off: vec2(24.0, 4.0),
        // 못 기억하던 씨앗을 그냥 두기로 한 뒤.
        open: |l| l.lost() == 3,
        scenes: [
            Scene {
                title: |s| s.wl_tori1_t,
                lines: &[
                    T(|s| s.wl_tori1_1, Face::Normal),
                    P(|s| s.wl_tori1_2, Face::Happy),
                    T(|s| s.wl_tori1_3, Face::Normal),
                    P(|s| s.wl_tori1_4, Face::Normal),
                    T(|s| s.wl_tori1_5, Face::Normal),
                ],
            },
            Scene {
                title: |s| s.wl_tori2_t,
                lines: &[
                    T(|s| s.wl_tori2_1, Face::Normal),
                    P(|s| s.wl_tori2_2, Face::Worried),
                    T(|s| s.wl_tori2_3, Face::Normal),
                    T(|s| s.wl_tori2_4, Face::Normal),
                    P(|s| s.wl_tori2_5, Face::Normal),
                    T(|s| s.wl_tori2_6, Face::Normal),
                ],
            },
        ],
    },
    RoadLamp {
        name: |s| s.name_warden,
        speaker: Speaker::Warden,
        folk: None,
        key: "c2.lamp.jocheong",
        site: crate::atlas::BEYOND,
        stage: (crate::wild::PASS, 'P'),
        off: vec2(-33.0, 8.0),
        // 줄다리가 놓이고, 걸렸던 여행자 셋의 짐을 다 돌려준 뒤.
        open: |l| l.packs() == crate::errands::PACKS_ALL && l.stage("bridge") == Stage::Done,
        scenes: [
            Scene {
                title: |s| s.wl_warden1_t,
                lines: &[
                    T(|s| s.wl_warden1_1, Face::Normal),
                    P(|s| s.wl_warden1_2, Face::Happy),
                    T(|s| s.wl_warden1_3, Face::Normal),
                    P(|s| s.wl_warden1_4, Face::Normal),
                    T(|s| s.wl_warden1_5, Face::Normal),
                    T(|s| s.wl_warden1_6, Face::Normal),
                ],
            },
            Scene {
                title: |s| s.wl_warden2_t,
                lines: &[
                    T(|s| s.wl_warden2_1, Face::Normal),
                    P(|s| s.wl_warden2_2, Face::Worried),
                    T(|s| s.wl_warden2_3, Face::Normal),
                    T(|s| s.wl_warden2_4, Face::Normal),
                    P(|s| s.wl_warden2_5, Face::Normal),
                    T(|s| s.wl_warden2_6, Face::Normal),
                ],
            },
        ],
    },
];

/// 장면 `stage`의 대사(말하는 이까지).
pub fn lines(i: usize, stage: usize) -> Vec<(Speaker, Tr, Face)> {
    ALL[i].scenes[stage]
        .lines
        .iter()
        .map(|l| match *l {
            Line::Them(t, f) => (ALL[i].speaker, t, f),
            Line::Popo(t, f) => (Speaker::Popo, t, f),
        })
        .collect()
}

/// 들은 이야기 수(0..=2).
pub fn level(p: &Profile, i: usize) -> u8 {
    p.count(ALL[i].key).min(STAGES as u32) as u8
}

/// 다음 등불의 값(다 밝혔으면 `None`).
pub fn cost(level: u8) -> Option<u32> {
    ((level as usize) < STAGES).then(|| COST[level as usize])
}

/// 나눠 준다: 모은 반딧불을 내고 한 단계. 열리지 않았거나 다 밝혔거나 모자라면 아무것도(`None`). 돌려주는 값은 연 이야기 번호.
pub fn give(p: &mut Profile, i: usize) -> Option<usize> {
    let l = Lore::of(p);
    let lv = level(p, i);
    let cost = cost(lv).filter(|_| (ALL[i].open)(&l))?;
    let have = p.count(KEY_LIGHT);
    if have < cost {
        return None;
    }
    p.set_count(KEY_LIGHT, have - cost);
    p.set_count(ALL[i].key, lv as u32 + 1);
    Some(lv as usize)
}

/// 등불을 한 번이라도 볼 수 있게 됐나(안내 주제의 문).
pub fn any_open(p: &Profile) -> bool {
    let l = Lore::of(p);
    (0..COUNT).any(|i| level(p, i) > 0 || (ALL[i].open)(&l))
}

/// 불이 켜진 자리들(비트 = 표 번호) — 걷는 지도·라미의 판자.
pub fn lit_bits(p: &Profile) -> u8 {
    (0..COUNT)
        .filter(|&i| level(p, i) > 0)
        .fold(0, |b, i| b | 1 << i)
}

/// 배웅이 있는가(둘째 등불까지).
pub fn send_off(l: &Lore, i: usize) -> bool {
    l.lamp(i) as usize >= STAGES
}

/// 등불을 나눠 준 뒤의 한 줄(번호, 연 이야기).
pub fn toast(i: usize, stage: usize) -> Tr {
    if stage == 0 {
        return |s| s.toast_wl_light;
    }
    match i {
        RAMI | TORI => |s| s.toast_wl_marks,
        MIRU => |s| s.toast_wl_boat,
        HAMI => |s| s.toast_wl_basket,
        _ => |s| s.toast_wl_knot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 키는 저장된 이름이라 얼려 둔다(S9 표).
    #[test]
    fn lamp_keys_are_frozen() {
        assert_eq!(
            ALL.map(|l| l.key),
            [
                "c2.lamp.rami",
                "c2.lamp.miru",
                "c2.lamp.hami",
                "c2.lamp.tori",
                "c2.lamp.jocheong"
            ]
        );
    }

    /// 열리기 전엔 받지 않고, 열리면 차례로 둘, 값만큼 빠지고, 모자라면 그대로.
    #[test]
    fn road_lamps_open_with_the_errands_and_go_in_order() {
        let mut p = Profile::default();
        p.set_count(KEY_LIGHT, 1_000);
        assert!(!any_open(&p));
        assert_eq!(give(&mut p, RAMI), None, "샛길 부탁 전");
        p.set_count(crate::errands::PATHS_KEY, 2);
        assert!(any_open(&p));
        assert_eq!(give(&mut p, RAMI), Some(0));
        assert_eq!(p.count(KEY_LIGHT), 1_000 - COST[0]);
        assert_eq!((level(&p, RAMI), lit_bits(&p)), (1, 1));
        assert!(!send_off(&Lore::of(&p), RAMI), "배웅은 둘째부터");
        assert_eq!(give(&mut p, RAMI), Some(1));
        assert!(send_off(&Lore::of(&p), RAMI));
        assert_eq!(p.count(KEY_LIGHT), 1_000 - COST[0] - COST[1]);
        assert_eq!(give(&mut p, RAMI), None, "다 밝혔다");
        p.set_count(ALL[RAMI].key, 0);
        p.set_count(KEY_LIGHT, COST[0] - 1);
        assert_eq!(give(&mut p, RAMI), None, "모자라다");
        assert_eq!(p.count(KEY_LIGHT), COST[0] - 1);
    }

    /// 말하는 이는 그 사람과 포포뿐 — 플레이어 배우(`Nail`)가 끼면 모모·도토로 걸을 때 남의 말을 한다(0330).
    #[test]
    fn stories_are_told_by_the_person_and_popo() {
        for i in 0..COUNT {
            for k in 0..STAGES {
                let v = lines(i, k);
                assert!((5..=7).contains(&v.len()), "{i}-{k}: {}", v.len());
                assert!(v
                    .iter()
                    .all(|(w, ..)| *w == ALL[i].speaker || *w == Speaker::Popo));
                assert!(v.iter().any(|(w, ..)| *w == Speaker::Popo));
            }
        }
    }
}
