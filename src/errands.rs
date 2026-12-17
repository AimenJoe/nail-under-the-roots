//! 2장 고르는 일(0354, `docs/chapter-2/regions.md` 햇볕 언덕 "고르는 일"): 본편을 막지 않는 일 넷. 사건 표(`ventures.rs`)에
//! 넣지 않는다 — 넣으면 지도의 "다 봄"과 "지금 할 사건"이 고르는 일을 기다린다. 진행은 기록에서 계산하고(`lore::Lore::of`가
//! 읽는다), 월드는 일어난 일(`AdvEvent::PathSeen`·`BeeDown`·`CharmFound`)만 알린다. 키는 바꾸지 않는다(0041).
//!
//! - 라미의 샛길: 귀환(H-8) 뒤 판자 곁의 라미가 부탁 → 언덕의 표시 막대 셋(`PATH_MARK`)에 닿으면 하나씩 → 셋이면 끝,
//!   그 지역의 야영 자리 사이를 건너다닌다(모닥불 곁 노란 끈 막대 `CampThing::Hop`, 0356).
//! - 씨앗 자람: 읽은 낯선 씨앗마다 나들이에서 돌아올 때 한 단계(`GROW_FULL`에서 꽃) — 꽃은 읽을 것(`lore::BLOOMS`),
//!   셋을 다 읽으면 마을 수첩에 한 쪽.
//! - 숨은 싸움: 꽃 둔덕의 호박벌을 이기면 그 꽃이 쉼 자리(꽃 그늘 — 야영 자리 하나 더)가 되고 씨앗을 떨군다.
//! - 모모의 부탁: 마을의 모모가 바람에 날아간 방울 이야기를 하면(이야기 줄 `CHARM_ASK`) 큰 풀 속에 방울(`CHARM_MARK`) →
//!   주워서 돌아가면 모모가 받는다(`CHARM_THANKS`) → 모모 자리에 방울이 걸린다(마을 흔적).
//!
//! 잊힌 정원(0427, `regions.md` 잊힌 정원 "고르는 일"):
//! - 어치의 씨앗: 건네받은 자리(`handover`) 뒤 토리에게 말을 걸면 자리가 떠오르지 않는 씨앗 하나 이야기(`LOST_ASK`) → 담 안쪽
//!   모퉁이의 싹(`LOST_MARK`)에 닿으면 찾음(`LOST_FOUND`) → 토리에게 알리면 그 자리를 세지 않고 둔다(`LOST_LEFT`) — 수첩 한 쪽,
//!   토리의 한마디가 바뀐다.
//! - 생태 조사(0428): 건네받은 자리 뒤 돌담 어귀에 세 곳의 풀이 엉킨 포기 일곱(`SURVEY_MARK`) — 처음 다가가면 포포가 말을
//!   꺼내고(`SURVEY_ASK`), 하나씩 꺾어 들고 `trail`의 꼬리표 자리 셋 중 그 풀이 온 곳의 무늬에 꽂는다(맞힌 것은 비트
//!   `SURVEY_KEY`). 틀린 꼬리표면 포포가 한 줄 하고 든 채로 둔다. 일곱이면 수첩 한 쪽.
//! - 숨은 길(0429): 정원 도랑 큰 물길의 서쪽 끝 땅속 물길 ↔ 나루 못 남서쪽 기슭(`DRAIN_*`) — 어느 쪽으로든 처음 지나면
//!   `AdvEvent::DrainFound` → 걷는 지도의 길 `c2.path.garden-water.drain`(점선).
//!
//! 물가 숲(0448, `regions.md` 물가 숲 "고르는 일"):
//! - 수달 아이의 조개 목걸이: 물문이 열린 뒤(`beaver` 끝) 아랫마을 집 앞의 수달 아이가 못에 빠뜨린 목걸이 이야기(`SHELL_ASK`) →
//!   둑 밑 지도의 빠진 못가 북서 모퉁이(`Lodge::shell_spot`)에 닿으면 주움(`SHELL_FOUND`) → 돌려주면(`SHELL_BACK`) 아이가 조개
//!   하나를 떼어 준다 — 길머리 선반 앞에 조개 하나 더(`lore::Small::Shell`), 아이의 한마디가 바뀐다.

use crate::profile::{key, Profile};
use crate::vines::Sprig;

/// 라미의 샛길 부탁: 0 아직 · 1 하는 중 · 2 끝.
pub const PATHS_KEY: &str = "c2.errand.hill.paths";
/// 언덕 땅 층의 표시 막대 글자. 지도 글자 차례(위 → 아래, 왼 → 오)가 막대 번호.
pub const PATH_MARK: char = 'I';
pub const PATH_COUNT: usize = 3;
/// 씨앗이 꽃이 되는 단계(나들이 셋).
pub const GROW_FULL: u8 = 3;
/// 꽃 둔덕의 호박벌을 이겼다(꽃 그늘).
pub const BEE_KEY: &str = "c2.find.hill.bee";
/// 큰 풀 속의 방울을 주웠다.
pub const CHARM_KEY: &str = "c2.find.hill.charm";
/// 큰 풀 속 방울의 글자.
pub const CHARM_MARK: char = 't';
/// 모모의 부탁·고마움(이야기 줄 아이디 — 본 기록은 `key::line`).
pub const CHARM_ASK: &str = "c2_momo_ask";
pub const CHARM_THANKS: &str = "c2_momo_thanks";
/// 꽃 그늘에서 떨어지는 씨앗.
pub const BEE_SEEDS: u32 = 5;
/// 언덕의 풀뿌리 굴(0355)을 끝방까지 다 잡고 나온 수(첫 완주에 포포의 한마디 — 지역 무기는 이 기록에 붙인다).
pub const CAVE_KEY: &str = "c2.cave.hill.clears";
/// 어치의 씨앗(0427): 토리가 말했다 · 싹을 찾았다 · 토리가 그 자리를 그냥 둔다.
pub const LOST_ASK: &str = "c2.errand.garden.seed";
pub const LOST_FOUND: &str = "c2.find.garden.seed";
pub const LOST_LEFT: &str = "c2.errand.garden.seed.left";
/// 담 안쪽 모퉁이의 싹 글자 — 정원 지도에서만 읽는다(씨앗 굴의 항아리 줄 `vines::CELLAR_SHELF`와 같은 글자, 지역이 다르다).
pub const LOST_MARK: char = 'J';
/// 수달 아이의 조개 목걸이(0448): 아이가 말했다 · 빠진 못가에서 주웠다 · 돌려주었다.
pub const SHELL_ASK: &str = "c2.errand.water.shell";
pub const SHELL_FOUND: &str = "c2.find.water.shell";
pub const SHELL_BACK: &str = "c2.errand.water.shell.back";
/// 숨은 길(0429): 정원 도랑의 큰 물길 서쪽 끝 땅속 물길(`DRAIN_DITCH`, 도랑 지도에서만 — 물을 빼야 닿는다) ↔ 나루 못 남서쪽
/// 기슭의 어귀(`DRAIN_POND`, 나루 지도에서만). 어느 쪽으로든 처음 지나면 걷는 지도의 길 `c2.path.garden-water.drain`이 열린다.
pub const DRAIN_PATH: &str = "garden-water.drain";
pub const DRAIN_DITCH: char = '<';
pub const DRAIN_DITCH_ARRIVE: char = '6';
pub const DRAIN_POND: char = 'v';
pub const DRAIN_POND_ARRIVE: char = '6';

/// 생태 조사(0428): 포포가 말을 꺼냈다 · 제자리에 꽂은 포기(비트, 지도 글자 차례).
pub const SURVEY_ASK: &str = "c2.errand.garden.survey";
pub const SURVEY_KEY: &str = "c2.find.garden.survey";
/// 엉킨 풀 포기 글자 — 정원 지도에서만 읽는다(씨앗 굴의 꼬리표 `vines::CELLAR_TAG`와 같은 글자, 지역이 다르다).
pub const SURVEY_MARK: char = 'n';
/// 포기마다 온 곳(지도 글자 차례 — 위 → 아래, 왼 → 오). 언덕 셋 · 물가 둘 · 수관 둘.
pub const SURVEY_KINDS: [Sprig; 7] = [
    Sprig::Reed,
    Sprig::Grass,
    Sprig::Vine,
    Sprig::Grass,
    Sprig::Reed,
    Sprig::Vine,
    Sprig::Grass,
];
/// 일곱 다 꽂았다.
pub const SURVEY_ALL: u8 = (1 << SURVEY_KINDS.len()) - 1;

pub fn path_key(i: usize) -> String {
    format!("c2.find.hill.path.{i}")
}

pub fn paths_stage(p: &Profile) -> u8 {
    p.count(PATHS_KEY).min(2) as u8
}

/// 라미가 부탁했다. 바뀌었으면 true.
pub fn ask_paths(p: &mut Profile) -> bool {
    if paths_stage(p) != 0 {
        return false;
    }
    p.set_count(PATHS_KEY, 1);
    true
}

/// 표시 막대 하나에 닿았다: (새로 적었나, 이것으로 셋이 다 찼나).
pub fn see_path(p: &mut Profile, i: usize) -> (bool, bool) {
    if paths_stage(p) != 1 || i >= PATH_COUNT {
        return (false, false);
    }
    let fresh = p.set(&path_key(i));
    let all = (0..PATH_COUNT).all(|k| p.flag(&path_key(k)));
    if all {
        p.set_count(PATHS_KEY, 2);
    }
    (fresh, fresh && all)
}

/// 낯선 씨앗(`lore::READS` 번호)의 자람 기록 키.
pub fn grow_key(read: usize) -> String {
    format!("c2.grow.{}", crate::lore::READS[read].id)
}

pub fn grown(p: &Profile, read: usize) -> u8 {
    p.count(&grow_key(read)).min(GROW_FULL as u32) as u8
}

/// 나들이에서 돌아왔다: 읽은 씨앗마다 한 단계(꽃까지). 바뀌었으면 true.
pub fn grow(p: &mut Profile) -> bool {
    let mut changed = false;
    for &s in &crate::lore::SEEDS {
        if p.flag(&crate::lore::find_key(crate::lore::READS[s].id)) && grown(p, s) < GROW_FULL {
            p.add(&grow_key(s), 1);
            changed = true;
        }
    }
    changed
}

/// 언덕 꽃 셋을 다 읽었다(마을 수첩 한 쪽).
pub fn blooms_read(p: &Profile) -> bool {
    crate::lore::BLOOMS
        .iter()
        .all(|&b| p.flag(&crate::lore::find_key(crate::lore::READS[b].id)))
}

/// 방울: 0 아직 · 1 모모가 말했다(큰 풀 속에 있다) · 2 주웠다 · 3 모모에게 건넸다(마을 흔적).
pub fn charm_stage(p: &Profile) -> u8 {
    if p.flag(&key::line(CHARM_THANKS)) {
        3
    } else if p.flag(CHARM_KEY) {
        2
    } else if p.flag(&key::line(CHARM_ASK)) {
        1
    } else {
        0
    }
}

/// 어치의 씨앗: 0 아직 · 1 토리가 말했다(모퉁이에 싹) · 2 찾았다 · 3 토리에게 알렸다(그 자리를 세지 않는다).
pub fn lost_stage(p: &Profile) -> u8 {
    if p.flag(LOST_LEFT) {
        3
    } else if p.flag(LOST_FOUND) {
        2
    } else if p.flag(LOST_ASK) {
        1
    } else {
        0
    }
}

/// 수달 아이의 조개 목걸이: 0 아직 · 1 아이가 말했다(빠진 못가에 목걸이) · 2 주웠다 · 3 돌려주었다(선반에 조개 하나 더).
pub fn shell_stage(p: &Profile) -> u8 {
    if p.flag(SHELL_BACK) {
        3
    } else if p.flag(SHELL_FOUND) {
        2
    } else if p.flag(SHELL_ASK) {
        1
    } else {
        0
    }
}

/// 생태 조사: 제자리에 꽂은 포기 비트.
pub fn survey_bits(p: &Profile) -> u8 {
    (p.count(SURVEY_KEY) as u8) & SURVEY_ALL
}

/// 포기 `i`를 제자리에 꽂았다고 적는다(새로 적었으면 참).
pub fn sort_plant(p: &mut Profile, i: usize) -> bool {
    if i >= SURVEY_KINDS.len() {
        return false;
    }
    let before = survey_bits(p);
    let after = before | (1 << i);
    if after == before {
        return false;
    }
    p.set_count(SURVEY_KEY, after as u32);
    true
}

/// 이 자리(`atlas::SITES` 번호)에서 야영 자리 사이를 건너다니나: 라미의 샛길이 다 지도에 들어갔다.
pub fn hops_here(site: usize, l: &crate::lore::Lore) -> bool {
    site == crate::atlas::HILL && l.paths() == 2
}

/// 야영 자리의 이름(건너가기 막대의 말풍선): 지역 지도의 모닥불 차례(위 → 아래) + 꽃 그늘.
pub fn camp_name(site: usize, camp: usize) -> Option<crate::i18n::Tr> {
    const HILL_CAMPS: [crate::i18n::Tr; 4] = [
        |s| s.camp_mouth,
        |s| s.camp_ridge,
        |s| s.camp_field,
        |s| s.camp_shade,
    ];
    match site {
        crate::atlas::HILL => HILL_CAMPS.get(camp).copied(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lore::{find_key, READS, SEEDS};

    /// 언덕의 모닥불 셋 + 꽃 그늘 = 이름 넷, 표시 막대는 지도에 셋.
    #[test]
    fn hill_camps_and_markers_match_the_map() {
        let r = crate::wild::HILL_FULL;
        assert_eq!(crate::lore::site_of(Some(r)), Some(crate::atlas::HILL));
        let p = crate::map::parse(crate::wild::REGIONS[r].rows);
        let fires = p
            .props
            .iter()
            .filter(|q| q.kind == crate::room::PropKind::Campfire)
            .count();
        assert!(
            camp_name(crate::atlas::HILL, fires).is_some()
                && camp_name(crate::atlas::HILL, fires + 1).is_none()
        );
        let marks = |c: char| p.marks.iter().filter(|(m, _)| *m == c).count();
        assert_eq!(marks(PATH_MARK), PATH_COUNT);
        assert_eq!(marks(CHARM_MARK), 1);
        assert_eq!(
            p.enemies
                .iter()
                .filter(|e| e.0 == crate::enemy::Kind::Bumblebee)
                .count(),
            1
        );
    }

    #[test]
    fn rami_paths_finish_when_all_three_markers_are_seen() {
        let mut p = Profile::default();
        assert_eq!(see_path(&mut p, 0), (false, false), "부탁 전엔 세지 않는다");
        assert!(ask_paths(&mut p) && !ask_paths(&mut p));
        assert_eq!(see_path(&mut p, 0), (true, false));
        assert_eq!(see_path(&mut p, 0), (false, false), "한 번");
        assert_eq!(see_path(&mut p, 2), (true, false));
        assert_eq!(see_path(&mut p, 1), (true, true));
        assert_eq!(paths_stage(&p), 2);
    }

    #[test]
    fn the_shell_necklace_goes_from_the_kid_to_the_pond_and_back() {
        let mut p = Profile::default();
        assert_eq!(shell_stage(&p), 0);
        p.set(SHELL_ASK);
        assert_eq!(shell_stage(&p), 1);
        p.set(SHELL_FOUND);
        assert_eq!(shell_stage(&p), 2);
        p.set(SHELL_BACK);
        assert_eq!(shell_stage(&p), 3);
        let dam = crate::wild::Lodge::parse(crate::wild::REGIONS[crate::wild::DAM].rows)
            .expect("둑 밑의 마당");
        let at = dam.shell_spot().expect("빠지는 못가에 목걸이 자리");
        assert!(
            dam.ebb
                .as_ref()
                .is_some_and(|e| e.basins.iter().any(|b| b.cells.contains(&at))),
            "목걸이는 물문이 열려야 드러나는 칸에"
        );
    }

    #[test]
    fn read_seeds_grow_one_step_per_outing_up_to_a_flower() {
        let mut p = Profile::default();
        assert!(!grow(&mut p), "읽은 씨앗이 없으면 자라지 않는다");
        p.set(&find_key(READS[SEEDS[0]].id));
        for k in 1..=GROW_FULL {
            assert!(grow(&mut p));
            assert_eq!(grown(&p, SEEDS[0]), k);
        }
        assert!(!grow(&mut p), "꽃에서 멈춘다");
        assert_eq!(grown(&p, SEEDS[1]), 0);
        assert!(!blooms_read(&p));
        for &b in &crate::lore::BLOOMS {
            p.set(&find_key(READS[b].id));
        }
        assert!(blooms_read(&p));
    }

    #[test]
    fn the_lost_seed_goes_from_tori_to_the_corner_and_back() {
        let mut p = Profile::default();
        assert_eq!(lost_stage(&p), 0);
        p.set(LOST_ASK);
        assert_eq!(lost_stage(&p), 1);
        p.set(LOST_FOUND);
        assert_eq!(lost_stage(&p), 2);
        p.set(LOST_LEFT);
        assert_eq!(lost_stage(&p), 3);
        let g = crate::map::parse(crate::wild::REGIONS[crate::wild::GARDEN].rows);
        assert_eq!(
            g.marks.iter().filter(|(m, _)| *m == LOST_MARK).count(),
            1,
            "정원 지도에 싹 하나"
        );
    }

    /// 생태 조사(0428): 지도의 포기는 일곱, 세 곳이 다 있고, 비트는 한 번씩만 — 일곱이면 다.
    /// 숨은 길(0429)의 키는 걷는 지도의 숨은 길 한 줄과 같다(정원 ↔ 물가 숲).
    #[test]
    fn the_drain_is_the_atlas_hidden_path_from_garden_to_water() {
        let p = crate::atlas::PATHS
            .iter()
            .find(|p| p.key == Some(DRAIN_PATH))
            .expect("걷는 지도의 길");
        assert_eq!((p.a, p.b), (crate::atlas::GARDEN, crate::atlas::WATER));
        assert!(DRAIN_PATH.contains('.'), "숨은 길은 점선");
    }

    #[test]
    fn the_survey_sorts_seven_plants_from_three_places() {
        let g = crate::map::parse(crate::wild::REGIONS[crate::wild::GARDEN].rows);
        assert_eq!(
            g.marks.iter().filter(|(m, _)| *m == SURVEY_MARK).count(),
            SURVEY_KINDS.len(),
            "정원 지도에 엉킨 포기 일곱"
        );
        for s in Sprig::ALL {
            assert!(SURVEY_KINDS.contains(&s), "{s:?}의 풀이 섞여 있어야");
        }
        let mut p = Profile::default();
        assert_eq!(survey_bits(&p), 0);
        assert!(sort_plant(&mut p, 2));
        assert!(!sort_plant(&mut p, 2), "같은 포기는 한 번");
        assert!(!sort_plant(&mut p, 7), "없는 포기");
        for i in 0..SURVEY_KINDS.len() {
            sort_plant(&mut p, i);
        }
        assert_eq!(survey_bits(&p), SURVEY_ALL);
    }

    #[test]
    fn the_charm_goes_from_ask_to_grass_to_momo() {
        let mut p = Profile::default();
        assert_eq!(charm_stage(&p), 0);
        p.set(&key::line(CHARM_ASK));
        assert_eq!(charm_stage(&p), 1);
        p.set(CHARM_KEY);
        assert_eq!(charm_stage(&p), 2);
        p.set(&key::line(CHARM_THANKS));
        assert_eq!(charm_stage(&p), 3);
    }
}
