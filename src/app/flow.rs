//! 런의 갈림길 결정(0230 R15 ②): 런을 어디서 어떻게 시작하나, 쓰러지면 어디로 가나.
//!
//! 앱(`App::start`·`enter_first_scene`·쓰러짐)은 소리·그림·월드를 들고 있어 단위 시험으로 못 띄운다.
//! 그래서 "무엇을 할지"만 여기서 순수 함수로 정하고(사실 몇 개 → 결정 하나), 앱은 결정을 그대로 한다.
//! 최근 고친 흐름 버그(마을에서 곧장 길로 0226, 쉼터 이어하기)가 다 이 갈림길이었다.

use crate::equipment::Character;
use crate::scenario::Scenario;

/// 이 런의 캐릭터(0056): 런(첫 시작)과 개발의 가장 깊은 곳은 뿌리 길에서 고른 캐릭터,
/// 개발의 도토·모모 시험장은 그 캐릭터, 그 밖(실의 꿈·개발)은 Naïl. 실의 꿈은 Naïl만: 꿈 목록에 모모가 있다.
/// 마을도 고른 캐릭터로 걷는다(사장 2026-10-29: 도토로 고르면 엔딩 뒤 올라오는 길·마을까지 도토) — 그 이웃은 자리에서 빠진다.
pub fn character(s: Scenario, picked: Character) -> Character {
    match s {
        // 실의 꿈도 고른 캐릭터로(꿈 고르기 창에서 바꾼다).
        Scenario::Normal | Scenario::Deepest | Scenario::Village | Scenario::Dream => picked,
        // 개발: 도토로 싸워 보기(0195).
        Scenario::DotoArena | Scenario::DotoMobs => Character::Doto,
        Scenario::MomoArena => Character::Momo,
        Scenario::KongiArena => Character::Kongi,
        Scenario::Hall(c) | Scenario::Exit(c) => c,
        // 개발 "무기 비교"(0246): 고른 캐릭터의 무기를 다 들고.
        Scenario::AllClaws => picked,
        _ => Character::Mole,
    }
}

/// 튜토리얼을 마친 기록이 있는 첫 시작: 오프닝·튜토리얼을 건너뛰고 발톱을 든 채 시작한다(0041).
pub fn veteran(s: Scenario, tutorial_done: bool) -> bool {
    s == Scenario::Normal && tutorial_done
}

/// 런의 첫 장면.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// 마을(엔딩 뒤 올라오는 길이 아니면 들어설 때 한마디).
    Village,
    /// 마을 뿌리 길에서 첫 쉼터로 곧장 내려간다(0225). 닿으면 런 첫 한마디, 그다음 길 지도(0226).
    Descend,
    /// 들판에서(보리를 아직 못 깨웠거나, 쉼터 이어하기). `skip_boss`: 공터 보스는 이미 돌아왔다.
    /// `near_entrance`: 쉼터 이어하기는 곧바로 그 쉼터를 다시 세운다(`resume_run`). `say`: 런 첫 한마디.
    Field {
        skip_boss: bool,
        near_entrance: bool,
        say: bool,
    },
    /// 오프닝 컷씬. `tutorial`: 끝나면 플레이 튜토리얼(첫 시작), 아니면 빈 방(개발 "컷씬만").
    Opening { tutorial: bool },
    /// 가장 깊은 곳(0162)에 바로.
    Deepest,
    /// 실의 꿈(0055).
    Dream,
    /// 이야기 일러스트 미리 보기(개발).
    StoryPreview,
    /// 곧장 싸움(개발 시나리오). `tutorial`: 컷씬 없이 튜토리얼만.
    Play { tutorial: bool },
}

pub fn first(s: Scenario, veteran: bool, bori_back: bool, resuming: bool) -> First {
    if s == Scenario::Village {
        return First::Village;
    }
    if veteran {
        if bori_back && !resuming {
            return First::Descend;
        }
        return First::Field {
            skip_boss: bori_back,
            near_entrance: bori_back,
            say: !resuming,
        };
    }
    match s {
        Scenario::Normal => First::Opening { tutorial: true },
        Scenario::CutsceneOnly => First::Opening { tutorial: false },
        Scenario::Deepest => First::Deepest,
        Scenario::Dream => First::Dream,
        Scenario::StoryPreview => First::StoryPreview,
        Scenario::Tutorial => First::Play { tutorial: true },
        _ => First::Play { tutorial: false },
    }
}

/// 쓰러진 뒤 다시 하기를 눌렀다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall {
    /// 모험(필드·던전)에서는 저장 지점에서 깨어난다. `wake_line`: 깨어난 뒤 이웃의 한마디(기록이 남는 런만).
    Respawn { wake_line: bool },
    /// 실뿌리가 다 감긴 뒤 또 쓰러졌다(0210): 런이 끝난다. 이야기 런은 마을로, 그 밖(개발 시나리오)은 타이틀로.
    RunLost { to_village: bool },
    /// 아레나·개발 시나리오는 처음부터(같은 시나리오를 다시). 개발 굴은 필드 지도 위에 지은 것이라, 저장 지점에서
    /// 깨면 튜토리얼 필드로 가 버렸다(사장 2026-11-03 "너무 불편함").
    Restart,
}

/// "다시 시작"이 여는 장면: 같은 것을 처음부터 — 2장 나들이는 마을에서 나선 것이라 마을로(0474, 굴 런이 아니다).
pub fn again(s: Scenario, in_field: bool) -> Scenario {
    match s {
        Scenario::Normal if in_field => Scenario::Village,
        s => s,
    }
}

/// 런이 끝나면 마을로 돌아가나(이야기 런). 아니면 타이틀로(개발).
pub fn back_to_village(s: Scenario) -> bool {
    s == Scenario::Normal
}

pub fn fall(s: Scenario, in_arena: bool, alive: bool, run_over: bool) -> Fall {
    // 이야기 런(새 런·마을에서 나선 런·튜토리얼)만 저장 지점에서 깬다.
    // 2장 들판의 개발 줄(언덕 한 장·길머리)도 깬다 — 야영 자리 규칙(0333)을 해 볼 수 있게.
    let story = matches!(
        s,
        Scenario::Normal
            | Scenario::Village
            | Scenario::Tutorial
            | Scenario::Ch2Full(_)
            | Scenario::Ch2Trailhead
            | Scenario::Ch2Verge
            | Scenario::Ch2Water(_)
            | Scenario::Ch2Canopy(..)
            | Scenario::Ch2Warden(_)
    );
    if in_arena || alive {
        Fall::Restart
    } else if run_over {
        // 실뿌리가 다 감긴 끝은 개발 시나리오(쉼터: 실뿌리 둘)에서도 그 연출을 본다.
        Fall::RunLost {
            to_village: back_to_village(s),
        }
    } else if story {
        Fall::Respawn {
            wake_line: s == Scenario::Normal,
        }
    } else {
        Fall::Restart
    }
}

/// 2장 프롤로그(0336, P-1~P-3)를 지금 마을에 들어서며 틀까(순수 함수 — 시험이 본다): 참 엔딩을 봤고, 뿌리 문은
/// 아직이고, 엔딩 뒤 처음 온 날의 포포 한마디(`popo_true`)는 이미 들은 뒤 — 엔딩에서 올라온 그날이 아니라 그다음
/// 아침이다. 2장의 풀리지 않은 맨 앞 사건은 Naïl이 처음 걷는다(0330) — 모모·도토로 걸으면 기다린다.
pub fn prologue_due(p: &crate::profile::Profile, ch: Character) -> bool {
    use crate::profile::key;
    ch == Character::Mole
        && p.flag(key::TRUE_ENDING)
        && !p.flag(key::C2_OPEN)
        && p.flag(&key::line("popo_true"))
}

/// 다녀왔습니다·꽃씨(E-1·E-2, 0441·0443)의 마을 장면을 틀 때인가: 맺음(`home`)이 도는 중이고 길머리 장면을 봤다.
/// 장면 끝의 물음에 답하면 `home`이 끝나 다시 틀지 않는다(답 전에 꺼지면 다음 마을에서 처음부터).
pub fn home_fire_due(p: &crate::profile::Profile, who: Character) -> bool {
    use crate::ventures::{stage, Stage};
    // 맺음은 Naïl로 걸을 때(0475 — 다른 이로 마을에 들었으면 다음 Naïl의 귀가에서).
    who == Character::Mole
        && stage(p, "home") == Stage::Doing
        && p.flag(crate::lore::BEYOND_HOME_KEY)
}

/// 이어하기를 적는 자리인가(0259 · 2장 0333): 1장 런은 쉼터를 지난 뒤의 쉼터·굴, 2장 나들이는 들판(지역 지도·길머리) 어디서나.
/// 마을·필드(쉼터 전)·가장 깊은 곳은 적지 않는다.
pub fn run_saves_here(
    home: crate::adventure::Place,
    place: crate::adventure::Place,
    region: bool,
) -> bool {
    use crate::adventure::Place;
    match place {
        Place::Camp => home == Place::Camp,
        // 들판에서 들어간 굴도(어귀에서 잇는다, 0474).
        Place::Dungeon => home == Place::Camp || region,
        Place::Wild => region,
        Place::Arena | Place::Field | Place::Village | Place::Deep => false,
    }
}

/// 엔딩을 하나라도 본 기록인가(0275 물길 굴의 여는 조건, 사장 2026-11-03 "엔딩 하나라도"):
/// Naïl의 반쪽·참 엔딩, 모모·도토의 끝(캐릭터 표의 `deep_flag`) 가운데 하나라도.
pub fn seen_an_ending(p: &crate::profile::Profile) -> bool {
    use crate::profile::key;
    p.flag(key::HALF_ENDING)
        || p.flag(key::TRUE_ENDING)
        || crate::characters::ALL
            .iter()
            .filter_map(|d| d.deep_flag)
            .any(|f| p.flag(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 이어하기를 적는 자리(0333): 2장 나들이는 들판 어디서나, 1장은 쉼터를 지난 런의 쉼터·굴만.
    /// 프롤로그(0336): 참 엔딩 뒤 다음 날(포포의 엔딩 뒤 한마디를 들은 뒤), Naïl로, 뿌리 문이 아직일 때만.
    #[test]
    fn prologue_waits_for_the_morning_after_and_for_nail() {
        use crate::profile::{key, Profile};
        let mut p = Profile::default();
        assert!(!prologue_due(&p, Character::Mole), "1장 중");
        p.set(key::TRUE_ENDING);
        assert!(!prologue_due(&p, Character::Mole), "엔딩에서 올라온 그날");
        p.set(&key::line("popo_true"));
        assert!(prologue_due(&p, Character::Mole));
        assert!(!prologue_due(&p, Character::Momo), "모모·도토는 기다린다");
        assert!(!prologue_due(&p, Character::Doto));
        p.set(key::C2_OPEN);
        assert!(!prologue_due(&p, Character::Mole), "한 번만");
    }

    /// E-1·E-2 마을 장면(0441·0443): 맺음이 돌고 길머리 장면을 본 뒤, 물음에 답해 맺음이 끝나기 전까지.
    #[test]
    fn the_home_fire_waits_for_the_trailhead_scene_and_plays_once() {
        use crate::ventures;
        let mut p = crate::profile::Profile::default();
        assert!(!home_fire_due(&p, Character::Mole));
        let home = ventures::get("home").unwrap();
        ventures::start(&mut p, home);
        assert!(!home_fire_due(&p, Character::Mole), "길머리 장면 전");
        p.set(crate::lore::BEYOND_HOME_KEY);
        assert!(home_fire_due(&p, Character::Mole));
        assert!(
            !home_fire_due(&p, Character::Momo),
            "맺음은 Naïl로 걸을 때(0475)"
        );
        ventures::pass_part(&mut p, "home", 1);
        assert!(
            home_fire_due(&p, Character::Mole),
            "토막은 보지 않는다 — 답 전에 꺼지면 다시"
        );
        ventures::finish(&mut p, home);
        assert!(!home_fire_due(&p, Character::Mole), "답하면 끝");
    }

    #[test]
    fn outings_save_in_the_wild_and_chapter_one_runs_after_the_camp() {
        use crate::adventure::Place;
        assert!(run_saves_here(Place::Wild, Place::Wild, true));
        assert!(!run_saves_here(Place::Wild, Place::Wild, false));
        assert!(run_saves_here(Place::Camp, Place::Dungeon, false));
        assert!(!run_saves_here(Place::Field, Place::Dungeon, false));
        assert!(
            run_saves_here(Place::Wild, Place::Dungeon, true),
            "들판의 굴"
        );
        assert!(!run_saves_here(Place::Wild, Place::Village, false));
        assert!(!run_saves_here(Place::Camp, Place::Deep, false));
    }

    /// 2장 들판의 개발 줄은 쓰러지면 깬다(야영 자리를 해 보게), 다른 개발 줄은 다시 시작.
    #[test]
    fn wild_dev_lines_wake_at_the_campfire() {
        assert!(matches!(
            fall(Scenario::Ch2Full(None), false, false, false),
            Fall::Respawn { wake_line: false }
        ));
        assert_eq!(
            fall(Scenario::Ch2Stork(false), false, false, false),
            Fall::Restart
        );
    }

    /// 물길 굴(0275): 처음 하는 기록은 닫혀 있고, 어느 캐릭터의 끝이든 하나면 열린다.
    #[test]
    fn side_path_opens_after_any_ending() {
        use crate::profile::{key, Profile};
        assert!(!seen_an_ending(&Profile::default()));
        for f in [
            key::HALF_ENDING,
            key::TRUE_ENDING,
            key::MOMO_DEEP,
            key::DOTO_DEEP,
        ] {
            let mut p = Profile::default();
            p.set(f);
            assert!(seen_an_ending(&p), "{f}");
        }
    }

    #[test]
    fn first_run_plays_opening_then_tutorial() {
        assert!(!veteran(Scenario::Normal, false));
        assert_eq!(
            first(Scenario::Normal, false, false, false),
            First::Opening { tutorial: true }
        );
        assert_eq!(
            first(Scenario::CutsceneOnly, false, false, false),
            First::Opening { tutorial: false }
        );
        assert_eq!(
            first(Scenario::Tutorial, false, false, false),
            First::Play { tutorial: true }
        );
    }

    #[test]
    fn veteran_run_descends_from_village_once_bori_is_back() {
        assert!(veteran(Scenario::Normal, true));
        assert!(
            !veteran(Scenario::Deepest, true),
            "개발 시나리오는 늘 제 길"
        );
        assert_eq!(first(Scenario::Normal, true, true, false), First::Descend);
        // 보리를 아직 못 깨웠으면 들판의 공터 싸움부터, 런 첫 한마디.
        assert_eq!(
            first(Scenario::Normal, true, false, false),
            First::Field {
                skip_boss: false,
                near_entrance: false,
                say: true
            }
        );
    }

    #[test]
    fn resuming_rebuilds_the_camp_without_lines() {
        assert_eq!(
            first(Scenario::Normal, true, true, true),
            First::Field {
                skip_boss: true,
                near_entrance: true,
                say: false
            }
        );
        assert_eq!(
            first(Scenario::Normal, true, false, true),
            First::Field {
                skip_boss: false,
                near_entrance: false,
                say: false
            }
        );
    }

    #[test]
    fn village_and_dev_entries() {
        assert_eq!(first(Scenario::Village, false, true, false), First::Village);
        assert_eq!(
            first(Scenario::Deepest, false, false, false),
            First::Deepest
        );
        assert_eq!(first(Scenario::Dream, false, false, false), First::Dream);
        assert_eq!(
            first(Scenario::StoryPreview, false, false, false),
            First::StoryPreview
        );
        assert_eq!(
            first(Scenario::Arena, false, false, false),
            First::Play { tutorial: false }
        );
    }

    #[test]
    fn starting_an_outing_over_goes_back_to_the_village() {
        assert_eq!(again(Scenario::Normal, true), Scenario::Village);
        assert_eq!(again(Scenario::Normal, false), Scenario::Normal);
        let dev = Scenario::Ch2Trailhead;
        assert_eq!(again(dev, true), dev, "개발 줄은 그 줄 그대로");
    }

    #[test]
    fn characters_follow_the_pick_only_on_runs() {
        for s in [Scenario::Normal, Scenario::Deepest] {
            assert_eq!(character(s, Character::Momo), Character::Momo);
        }
        assert_eq!(character(Scenario::Dream, Character::Momo), Character::Momo);
        assert_eq!(
            character(Scenario::Village, Character::Doto),
            Character::Doto
        );
        assert_eq!(
            character(Scenario::DotoArena, Character::Mole),
            Character::Doto
        );
    }

    #[test]
    fn falling_respawns_until_the_threads_run_out() {
        assert_eq!(
            fall(Scenario::Normal, false, false, false),
            Fall::Respawn { wake_line: true }
        );
        // 개발 시나리오(굴·가장 깊은 곳 …)는 저장 지점이 아니라 같은 시나리오를 처음부터.
        assert_eq!(fall(Scenario::Deepest, false, false, false), Fall::Restart);
        assert_eq!(
            fall(
                Scenario::Tangle(crate::biome::Biome::Water),
                false,
                false,
                false
            ),
            Fall::Restart
        );
        assert_eq!(
            fall(Scenario::Village, false, false, false),
            Fall::Respawn { wake_line: false }
        );
        assert_eq!(
            fall(Scenario::Normal, false, false, true),
            Fall::RunLost { to_village: true }
        );
        assert_eq!(
            fall(Scenario::Deepest, false, false, true),
            Fall::RunLost { to_village: false }
        );
        assert_eq!(fall(Scenario::Arena, true, false, false), Fall::Restart);
    }
}
