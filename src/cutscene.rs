//! JRPG식 컷씬: 배우가 걷고, 아래 대화창에 글자가 타자처럼 찍히고, 확인으로 넘긴다.
//!
//! 컷씬은 월드 위에서 재생된다(월드 로직은 멈춤). 배우 0번은 플레이어(월드의 위치를 직접 움직인다),
//! 나머지는 컷씬이 들고 있는 임시 배우다. 뒤로(Esc/B)로 건너뛰면 남은 이동·등장·페이드를 즉시 적용한다.
//! 스크립트는 `Step` 목록이다. 데이터 파일로 옮기는 것은 내용이 쌓인 뒤에.

use macroquad::prelude::*;

use crate::i18n::{self, Tr};
use crate::illust::Illust;
use crate::input::{Act, Actions};
use crate::world::{Cue, World};

mod beat;
mod beyond;
mod canopy;
mod garden;
mod hill;
mod prologue;
mod road;
mod water;
pub use beyond::{
    bridge_end as beyond_bridge_end, bridge_head as beyond_bridge_head, caught as beyond_caught,
    crossed as beyond_crossed, freed as beyond_freed, gather as beyond_gather,
    gathered as beyond_gathered, home as beyond_home, home_fire as beyond_home_fire,
    momo_chat as beyond_momo_chat, new_path as beyond_new_path, offmap as beyond_offmap,
    pack_returned as beyond_pack_returned, pack_taken as beyond_pack_taken,
    rope_seed as beyond_rope_seed, seeds_open as beyond_seeds_open,
    warden_beat as beyond_warden_beat, warden_end as beyond_warden_end,
    warden_open as beyond_warden_open,
};
pub use canopy::{
    branch_found as canopy_branch_found, doto_chat as canopy_doto_chat, fall as canopy_fall,
    hami_chat as canopy_hami_chat, home as canopy_home, kid_gift as canopy_kid_gift,
    knot_begin as canopy_knot_begin, knot_tied as canopy_knot_tied, knots_end as canopy_knots_end,
    knots_open as canopy_knots_open, lift_arrive as canopy_lift_arrive,
    lift_open as canopy_lift_open, lift_top as canopy_lift_top, lift_wasps as canopy_lift_wasps,
    magpie_bargain as canopy_magpie_bargain, magpie_chat as canopy_magpie_chat,
    magpie_open as canopy_magpie_open, momo_chat as canopy_momo_chat,
    pull_cheer as canopy_pull_cheer, quarrel as canopy_quarrel,
    ring_carving as canopy_ring_carving, rings_open as canopy_rings_open,
    susu_chat as canopy_susu_chat, upper_chat as canopy_upper_chat,
};
pub use garden::{
    doto_chat as garden_doto_chat, drain_found as garden_drain_found, handover as garden_handover,
    home as garden_home, jay_end as garden_jay_end, jay_open as garden_jay_open,
    mantis_down as garden_mantis_down, rami_chat as garden_rami_chat,
    seed_found as garden_seed_found, sown as garden_sown, stone as garden_stone,
    survey_done as garden_survey_done, survey_open as garden_survey_open,
    survey_wrong as garden_survey_wrong, tori_chat as garden_tori_chat,
    tori_seed as garden_tori_seed, trail_open as garden_trail, yard_done as garden_yard,
};
pub use hill::{
    bee_down as hill_bee_down, camp_talk as hill_camp_talk, cave_back as hill_cave_back,
    charm_found as hill_charm_found, dudu_chat as hill_dudu_chat, herd_cheer, herd_end, herd_open,
    herd_teach, home as hill_home, momo_first as hill_momo, path_seen as hill_path_seen,
    paths_ask as hill_paths_ask, rami_board as hill_rami_board, rami_chat as hill_rami_chat,
    rami_first as hill_rami, reading as hill_reading, stork_end, stork_open,
};
pub use prologue::{bag as prologue_bag, ridge as prologue_ridge, root_door as prologue_root_door};
pub use road::{nail_stand, road_lamp_ask};
pub use water::{
    ashore as water_ashore, beaver_open as water_beaver_open, burrow_found as water_burrow_found,
    daru_chat as water_daru_chat, dawn as water_dawn, fish_found as water_fish_found,
    fish_seen as water_fish_seen, gate as water_gate, gate_chat as water_gate_chat,
    home as water_home, jam as water_jam, kongi as water_kongi, miru_chat as water_miru_chat,
    miru_first as water_miru, momo_chat as water_momo_chat, nail_step as water_nail_step,
    night as water_night, otter_kid as water_otter_kid, pillar as water_pillar,
    reading as water_reading, rope as water_rope, seeps as water_seeps,
    shell_found as water_shell_found, step as water_step, washed as water_washed,
};

/// 글자가 찍히는 속도(초당 글자 수).
const CHARS_PER_SEC: f32 = 40.0;
/// 대화창 한 장의 줄 수. 넘는 글은 "▼" 다음 장으로 이어진다(2026-11-03 사장 "장 넘김으로").
pub const LINES_PER_PAGE: usize = 3;

/// 줄 나눈 글(그리는 쪽이 글꼴로 나눈 것)을 장으로 묶어, 장마다 끝나는 글자 수(앞에서부터 센 누적)를 낸다.
/// 글자 수는 줄의 글자로 센다 — 줄바꿈에서 빠진 띄어쓰기는 세지 않는다(그리는 쪽이 줄 글자로 찍는다).
pub fn page_ends(lines: &[String]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut n = 0;
    for page in lines.chunks(LINES_PER_PAGE) {
        n += page.iter().map(|l| l.chars().count()).sum::<usize>();
        ends.push(n);
    }
    ends
}
/// 컷씬이 시작되고 이 시간 동안은 확인을 버린다. 싸우다 바로 이어지는 장면(보스 처치)에서
/// 공격 연타가 대사를 다 넘겨 버리지 않게(헤드리스 확인에서 실제로 그랬다).
const START_GUARD: f32 = 1.0;
/// 대사 한 줄이 뜨고 이 시간 안의 확인도 버린다(연타로 줄을 건너뛰지 않게).
const LINE_GUARD: f32 = 0.3;
/// 물음이 다 찍힌 뒤 답을 받기까지(0443): 대사를 눌러 넘기던 손이 첫 답을 그냥 고르지 않게.
const CHOICE_GUARD: f32 = 0.4;

// 초상화 칸 번호는 그림 표(`art.rs`)에(0170 R14: 캐릭터 표가 쓴다).
pub use crate::art::{Face, Portrait};

#[cfg(test)]
mod device_tests {
    use super::*;

    /// 장 넘김(2026-11-03): 세 줄이 넘는 대사는 "▼"마다 다음 장 — 마지막 장을 넘겨야 다음 스텝.
    /// 다 찍히기 전 누름은 그 장만 다 보이고(다음 장 글자는 안 나온다), 장이 바뀌면 그 장의 첫 글자부터 찍는다.
    #[test]
    fn long_lines_turn_pages_before_the_next_step() {
        let lines: Vec<String> = ["가나다", "라마", "바사아", "자차"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(page_ends(&lines), vec![8, 10], "셋 + 하나 = 두 장");
        assert_eq!(page_ends(&lines[..3]), vec![8], "세 줄이면 한 장");

        let mut w = World::empty();
        let mut c = Cutscene::new(vec![], vec![Step::Narrate(|s| s.half_1), Step::Wait(9.0)]);
        let dt = 1.0 / 60.0;
        let quiet = Actions::default();
        let press = Actions {
            confirm: true,
            ..Default::default()
        };
        // 시작 보호 시간이 지나도록 기다리며 그리는 쪽처럼 장 경계를 알려 준다.
        for _ in 0..70 {
            c.set_pages(vec![8, 10]);
            c.update(&quiet, dt, &mut w);
        }
        let d = c.dialogue().unwrap();
        assert_eq!(
            (d.page, d.shown_chars, d.complete),
            (0, 8, true),
            "첫 장 끝에서 멈춘다"
        );
        c.update(&press, dt, &mut w);
        let d = c.dialogue().expect("넘겨도 같은 대사의 둘째 장");
        assert_eq!(d.page, 1);
        assert!(!d.complete, "둘째 장은 새로 찍힌다");
        // 줄 보호 시간 안의 누름은 버린다 → 기다렸다 누르면 둘째 장 전부, 한 번 더면 다음 스텝.
        for _ in 0..20 {
            c.update(&quiet, dt, &mut w);
        }
        c.set_pages(vec![8, 10]);
        let d = c.dialogue().unwrap();
        assert_eq!((d.page, d.shown_chars, d.complete), (1, 10, true));
        c.update(&press, dt, &mut w);
        assert!(
            c.dialogue().is_none(),
            "마지막 장을 넘기면 다음 스텝(기다리기)"
        );
    }

    /// 모모 등장 장치(0159): 음악을 내리고 어둠을 덮고 카메라를 모모에게 옮긴 뒤, 끝나면(건너뛰어도) 모두 제자리.
    #[test]
    fn momo_intro_restores_music_light_and_camera_when_skipped() {
        let mut w = World::new();
        let at = w.player.pos + vec2(120.0, 0.0);
        let mut c = momo_meet(&w, 1, at);
        let quiet = Actions::default();
        // 어둠 → 팬 → 꽃잎·일어섬 → 카드 → 말(확인을 기다린다): 5초면 말 차례.
        for _ in 0..300 {
            c.update(&quiet, 1.0 / 60.0, &mut w);
        }
        assert!(w.juice.hush, "말하기 전엔 음악이 내려가 있다");
        assert!(
            w.juice.gloom.amount > 0.5,
            "어둠이 덮인다 {}",
            w.juice.gloom.amount
        );
        assert!(
            w.juice.audio.played(crate::sfx::Id::Rumble)
                || w.juice
                    .fx
                    .iter()
                    .any(|f| matches!(f.kind, crate::world::FxKind::Petal { .. })),
            "꽃잎·울림"
        );
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert!(c.is_done());
        assert!(!w.juice.hush, "끝나면 음악(보스 곡)");
        assert_eq!(w.juice.gloom.amount, 0.0, "어둠은 걷힌다");
        assert!(w.adv.cam_hold.is_none(), "카메라는 플레이어에게");
    }

    /// 물든 것의 등장 셋(0163): 대장·도토·콩이도 모모처럼 음악이 내려가고 어둠·카드가 뜨며, 끝나면 제자리.
    #[test]
    fn tainted_intros_are_staged_like_momo() {
        let w = World::new();
        for (name, c) in [
            ("boss", boss_intro(&w)),
            ("doto", doto_meet(&w)),
            ("kongi", kongi_meet(&w)),
        ] {
            let steps = &c.steps;
            assert!(
                matches!(steps.first(), Some(Step::Hush(true))),
                "{name}: 음악부터"
            );
            assert!(
                steps
                    .iter()
                    .any(|s| matches!(s, Step::Card { name: "???", .. })),
                "{name}: ??? 카드"
            );
            assert!(
                steps
                    .iter()
                    .any(|s| matches!(s, Step::Cue { cue: Cue::Rise, .. })),
                "{name}: 일어선다"
            );
            assert!(
                matches!(steps.last(), Some(Step::Hush(false))),
                "{name}: 끝나면 음악"
            );
            assert!(
                steps
                    .iter()
                    .filter(|s| matches!(s, Step::Say { .. }))
                    .count()
                    == 2,
                "{name}: 말 두 줄은 그대로"
            );
        }
        // 잠드는 장면: 어둠이 1.0까지 닫히고 검게 끝난다. 되살아날 때 걷는 것은 adventure가 한다.
        let mut w = World::new();
        let mut c = deep_sleep(&w);
        let quiet = Actions::default();
        for _ in 0..200 {
            c.update(&quiet, 1.0 / 60.0, &mut w);
        }
        assert!(w.juice.hush);
        assert!(w.juice.gloom.amount > 0.95, "{}", w.juice.gloom.amount);
        assert!(
            w.juice.audio.played(crate::sfx::Id::Rumble),
            "실이 휘감는 울림"
        );
        // 도망(0163): 사라지는 자리에 흙·실.
        let at = w.player.pos + vec2(60.0, 0.0);
        let c = momo_flee(&w, at, 1);
        assert!(c.steps.iter().any(|s| matches!(
            s,
            Step::Cue {
                cue: Cue::Vanish,
                ..
            }
        )));
    }

    /// 오프닝의 첫 걸음: 걷는 동안 플레이어 그림이 걷기 칸을 고르도록 `pos - prev_pos`가 남고(렌더의 걷기 판정),
    /// 다 걸으면 얼어 서 있는 칸으로 돌아간다. 컷씬이 매 프레임 월드를 얼려 Naïl이 서 있는 칸으로 미끄러졌다.
    #[test]
    fn player_walks_in_cutscene_move() {
        let mut w = World::field();
        w.player.pos = vec2(40.0, 90.0);
        w.snap_cam();
        let mut c = opening(&w);
        let mut walked = 0;
        let mut was_walking = false;
        for f in 0..3000 {
            let walking = matches!(c.steps.get(c.idx), Some(Step::Move { actor: 0, speed, .. }) if *speed < 100.0);
            let a = Actions {
                confirm: f % 40 == 0,
                ..Default::default()
            };
            c.update(&a, 1.0 / 60.0, &mut w);
            let moving = (w.player.pos - w.player.prev_pos).length() > 0.05;
            if walking && c.moving(0) {
                assert!(moving, "f{f}: 걷는 중인데 그림은 서 있다");
                walked += 1;
            }
            if was_walking && !c.moving(0) {
                assert!(!moving, "다 걸으면 선다");
                assert_eq!(w.player.pos, vec2(110.0, 90.0));
                break;
            }
            was_walking = walking;
        }
        assert!(walked > 30, "첫 걸음 약 70px를 60px/s로: {walked}프레임");
    }

    /// 오프닝의 모모(0164): 눈빛 → 등장 → 카드 → 덮침(Naïl이 밀려남) → 멈춤·착각 → 사라지며 시든 꽃잎을 남긴다
    /// → 포포가 굳는다. 끝까지 돌리면 꽃잎이 바닥에 있고, 밟으면 줍는다.
    #[test]
    fn opening_momo_lunges_and_leaves_a_petal() {
        let mut w = World::new();
        let c = opening(&w);
        let steps = &c.steps;
        let pos = |f: &dyn Fn(&Step) -> bool| steps.iter().position(f);
        let eyes = pos(&|s| matches!(s, Step::Cue { cue: Cue::Eyes, .. })).expect("눈빛");
        let card = pos(&|s| matches!(s, Step::Card { name: "???", .. })).expect("카드");
        let lunge = pos(&|s| matches!(s, Step::Move { actor: 1, speed, .. } if *speed > 200.0))
            .expect("덮침");
        let recoil = pos(&|s| matches!(s, Step::Move { actor: 0, speed, .. } if *speed > 150.0))
            .expect("밀려남");
        let leave = pos(&|s| {
            matches!(
                s,
                Step::Cue {
                    cue: Cue::Leave,
                    ..
                }
            )
        })
        .expect("꽃잎");
        let popo = pos(&|s| matches!(s, Step::Say { actor: 2, .. })).expect("포포");
        assert!(eyes < card && card < lunge && lunge < recoil && recoil < leave && leave < popo);
        // 포포의 첫마디는 굳은 말(Worried)이고, 그다음이 인사.
        assert!(matches!(
            steps[popo],
            Step::Say {
                face: Face::Worried,
                ..
            }
        ));
        // 건너뛰기는 모모 앞에서 멈춘다(덧붙임): 한 번 누르면 일러스트·내레이션만 넘기고 모모는 아직 안 나왔다.
        let mut c = c;
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert!(!c.is_done(), "한 번 건너뛰면 모모 등장은 남는다");
        assert!(c.illust.is_none() && !c.actors[1].visible && !w.juice.hush);
        // 그대로 두면 모모가 나온다(어둠·음악 끊김).
        let go = Actions::default();
        for _ in 0..240 {
            c.update(&go, 1.0 / 60.0, &mut w);
            if c.actors[1].visible {
                break;
            }
        }
        assert!(
            c.actors[1].visible && w.juice.hush,
            "멈춘 자리부터 재생돼 모모가 걸어 나온다"
        );
        // 한 번 더 건너뛰면 끝까지, 자리에 꽃잎이 남는다.
        for _ in 0..400 {
            c.update(&skip, 1.0 / 60.0, &mut w);
            if c.is_done() {
                break;
            }
        }
        assert!(c.is_done());
        // 줍는 꽃잎은 보리 공터 앞 길의 하나뿐(0194): 모모가 선 자리(첫 발톱 옆)에는 흩날리기만 한다.
        assert_eq!(w.story.petals(), &[crate::field::petal_road()][..]);
        assert!(!w.petal_tick(), "멀리서는 안 줍는다");
        w.player.pos = crate::field::petal_road();
        assert!(w.petal_tick(), "길에서 밟으면 줍는다");
        assert!(w.story.petal_found() && w.story.petals().is_empty());
        assert!(w
            .adv
            .events
            .contains(&crate::adventure::AdvEvent::PetalFound));
    }

    /// 토끼풀 가족(0165): 실이 풀린 뒤 고치가 풀려(월드의 고치가 없어지고 꽃잎) 아기 둘이 나타나고, 셋이 떠난다.
    #[test]
    fn clover_family_hatches_after_unbind_and_leaves() {
        let mut w = World::new();
        let at = w.player.pos + vec2(0.0, -40.0);
        w.hazards.cocoons = vec![at + vec2(-13.0, -10.0), at + vec2(13.0, -8.0)];
        let mut c = clover_returns(&w, at);
        assert!(!c.actors[2].visible && !c.actors[3].visible);
        let go = Actions {
            confirm: true,
            ..Default::default()
        };
        let mut seen_babies = false;
        let mut saw_petals = false;
        for _ in 0..1200 {
            c.update(&go, 1.0 / 60.0, &mut w);
            saw_petals |= w
                .juice
                .fx
                .iter()
                .any(|f| matches!(f.kind, crate::world::FxKind::Petal { .. }));
            if c.actors[2].visible && c.actors[3].visible {
                seen_babies = true;
                assert!(
                    w.hazards.cocoons.is_empty(),
                    "아기들이 보이면 고치는 풀렸다"
                );
            }
            if c.is_done() {
                break;
            }
        }
        assert!(c.is_done() && seen_babies);
        assert!(
            !c.actors[1].visible && !c.actors[2].visible,
            "가족이 먼저 떠난다"
        );
        assert!(saw_petals, "고치가 풀릴 때 분홍 꽃잎");
    }

    /// 돌아오는 장면(0159): 실이 풀리는 이펙트가 먼저 나고, 그 뒤에야 배우가 보인다.
    #[test]
    fn returning_neighbor_appears_after_threads_unbind() {
        let mut w = World::new();
        let at = w.player.pos + vec2(60.0, 0.0);
        let mut c = doto_returns(&w, at);
        assert!(!c.actors[1].visible, "처음엔 안 보인다");
        let quiet = Actions::default();
        let mut unbound_at = None;
        for i in 0..200 {
            c.update(&quiet, 1.0 / 60.0, &mut w);
            if unbound_at.is_none()
                && w.juice
                    .fx
                    .iter()
                    .any(|f| matches!(f.kind, crate::world::FxKind::Thread { .. }))
            {
                unbound_at = Some(i);
            }
            if c.actors[1].visible {
                assert!(unbound_at.is_some_and(|u| u < i), "실이 풀린 뒤에 나타난다");
                return;
            }
        }
        panic!("배우가 나타나지 않는다");
    }
}

#[cfg(test)]
mod portrait_tests {
    use super::*;

    #[test]
    fn momo_faces_map_to_her_two_frames() {
        assert_eq!(Portrait::MOMO_TAINTED.frame(Face::Normal), 7);
        assert_eq!(Portrait::MOMO_TAINTED.frame(Face::Worried), 8);
        assert_eq!(Portrait::POPO.frame(Face::Happy), 6);
        assert_eq!(Portrait::NAIL.frame(Face::Determined), 3);
        assert_eq!(Portrait::NAIL.frame(Face::Happy), 1);
        assert_eq!(Portrait::CHIEF.frame(Face::Worried), 9);
        assert_eq!(Portrait::BORI.frame(Face::Happy), 11);
        assert_eq!(Portrait::MOMO.frame(Face::Worried), 14);
        assert_eq!(Portrait::HALMAE.frame(Face::Worried), 15);
        assert_eq!(Portrait::CLOVER_TAINTED.frame(Face::Worried), 38);
        assert_eq!(Portrait::CLOVER.frame(Face::Happy), 40);
        assert_eq!(Portrait::CLOVER.frame(Face::Worried), 39);
        assert_eq!(Portrait::MOM.frame(Face::Happy), 17);
    }
}

/// 배우의 월드 그림.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sprite {
    /// critters.png의 줄.
    Critter(u32),
    /// chief.png의 돌아온 보리.
    Bori,
}

#[derive(Clone)]
pub struct Actor {
    pub name: &'static str,
    /// 월드 그림(없으면 색 동그라미).
    pub sprite: Option<Sprite>,
    pub color: Color,
    pub portrait: Option<Portrait>,
    pub pos: Vec2,
    pub facing: Vec2,
    pub visible: bool,
}

#[derive(Clone)]
pub enum Step {
    /// 대화. 확인으로 넘긴다. 다 찍히기 전에 확인하면 전부 보여 준다.
    /// `arg`가 있으면 글의 `{0}`을 그 동작의 지금 버튼 이름으로 채운다.
    Say {
        actor: usize,
        face: Face,
        text: Tr,
        arg: Option<Act>,
    },
    /// 배우를 목표까지 걷게 한다(px/s).
    Move {
        actor: usize,
        to: Vec2,
        speed: f32,
    },
    Face {
        actor: usize,
        dir: Vec2,
    },
    Wait(f32),
    /// 건너뛰기가 멈추는 자리: 앞을 건너뛰면 여기서 다시 재생한다(한 번 더 건너뛰면 그다음까지). 오프닝의 모모 등장 앞(0164 덧붙임).
    Checkpoint,
    /// 무기를 준다(equipment::WEAPONS 번호). 스토리 보상. 앱이 가방에 넣고 획득 창을 띄운다.
    /// 첫 사용처는 2단계 보스 처치 컷씬(docs/decisions/0012). 그때까지 쓰는 스크립트가 없다.
    #[allow(dead_code)]
    Give(usize),
    /// 장신구를 준다(equipment::CHARMS 번호) — 2장 주인이 물러난 뒤 남기는 것(0412). 앱이 가방에 넣고 획득 창을 띄운다.
    /// 가졌는지는 기록의 함수(`journal::has_charm`)라 여기서는 창만.
    GiveCharm(usize),
    Show {
        actor: usize,
        at: Vec2,
    },
    Hide {
        actor: usize,
    },
    /// 검은 화면에서 밝아짐(true) / 어두워짐(false), 초.
    Fade {
        to_clear: bool,
        secs: f32,
    },
    Shake(f32),
    /// 카메라를 `to`가 가운데 오도록 `secs` 동안 옮긴다(0159). `None`이면 플레이어에게 돌아가고 잡아 둔 것을 푼다.
    Pan {
        to: Option<Vec2>,
        secs: f32,
    },
    /// 어둠(0159): `secs` 동안 `to`(0~1)까지. 빛의 자리는 `actor`(0 = 플레이어), 반지름 `radius`.
    Gloom {
        to: f32,
        actor: usize,
        radius: f32,
        secs: f32,
    },
    /// 밤(0364): `secs` 동안 `World::night`를 `to`(0 = 낮, 1 = 밤)까지. 장면이 끝나면 들판 틱이 기록의 밤(`lore::night_at`)으로 이어 옮긴다.
    Night {
        to: f32,
        secs: f32,
    },
    /// 음악을 내린다/올린다(0159). 내린 동안은 보스 곡도 아직.
    Hush(bool),
    /// 월드 이펙트 묶음(0159)을 `at`에.
    Cue {
        cue: Cue,
        at: Vec2,
    },
    /// 화면 가운데 큰 이름 카드(0159): 이름, 한 줄 설명, 초.
    Card {
        name: &'static str,
        sub: Tr,
        secs: f32,
    },
    /// 화면 전체 일러스트를 띄운다(`None`이면 내린다). 대화·내레이션은 그 위에 뜬다(docs/decisions/0039).
    /// 바꾸는 순간은 보통 `Fade`로 가린다.
    Illust(Option<Illust>),
    /// 내레이션: 이름·초상화 없이 아래에 글만. 넘기기는 대화와 같다.
    Narrate(Tr),
    /// 어둠 띠 없는 내레이션(0487): 글만(테두리로 읽힌다) — 카메라가 화면 아래쪽의 무엇을 보여 주는 줄에. 보통 내레이션의
    /// 아래 어둠은 화면 아래 3분의 1을 덮어, C-7의 먼 둥근 터가 그 밑에 묻혔다.
    NarrateBare(Tr),
    /// 물음과 답(0443, `docs/chapter-2/endings.md` 3): 말하는 이의 대화창에 물음이 다 찍히면 그 위에 답 줄 — 위아래 + 확인
    /// (터치는 줄을 짚는다). 고른 답의 스텝이 바로 뒤에 끼어들고, 고른 번호는 `Cutscene::chosen`으로 앱이 읽는다(월드는 기록을 모른다).
    /// 건너뛰기는 여기서 멈춘다 — 답은 플레이어가 고른다.
    Choose {
        actor: usize,
        face: Face,
        ask: Tr,
        answers: Vec<(Tr, Vec<Step>)>,
    },
}

pub struct Cutscene {
    pub actors: Vec<Actor>,
    steps: Vec<Step>,
    idx: usize,
    /// 현재 스텝 안에서 흐른 시간.
    t: f32,
    /// 대화: 지금까지 보인 글자 수(장 경계를 알면 줄 글자로 센다).
    shown: f32,
    /// 대화: 지금 장(0부터)과 장마다 끝나는 글자 수(`page_ends`). 그리는 쪽이 글꼴로 나눠 `set_pages`로 알려 준다 —
    /// 로직은 글꼴을 모른다. 비어 있으면(그 대사의 첫 프레임) 한 장으로 본다.
    page: usize,
    page_ends: Vec<usize>,
    /// 검은 화면 알파(0 = 안 보임).
    pub fade: f32,
    done: bool,
    /// 컷씬이 시작되고 흐른 시간.
    age: f32,
    /// 지금 떠 있는 일러스트와 뜬 뒤 흐른 시간(패닝·입자).
    pub illust: Option<Illust>,
    pub illust_t: f32,
    /// 지금 스텝이 이번 프레임에 시작했나(팬·어둠의 출발값을 잡는다).
    fresh: bool,
    /// 팬·어둠의 출발값.
    pan_from: Vec2,
    gloom_from: f32,
    /// 밤의 출발값(0364).
    night_from: f32,
    /// 빛이 떠나는 자리·반지름(0190): 새 자리로 미끄러지듯 옮긴다(한 번에 뛰면 어색했다, 사장).
    gloom_at0: Vec2,
    gloom_r0: f32,
    /// 물음(`Step::Choose`): 답 줄의 커서, 물음이 다 찍힌 뒤 흐른 시간(눌러 넘기던 손이 바로 답을 고르지 않게), 고른 답.
    cursor: usize,
    choice_wait: f32,
    chosen: Option<u8>,
    /// 고른 답을 앱이 어디에 적나(0454).
    ask: Ask,
    /// 답 판 맨 위의 한 줄(0472: 등불 값과 가진 반딧불).
    pub note: Option<String>,
}

/// 물음(`Step::Choose`)의 답을 앱이 어디에 적나(0454): 맺음의 대답(E-2, 0443) · 윗마을 아이에게 보여 준 것.
/// 월드·장면은 기록을 모르니 장면은 꼬리표만 단다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ask {
    #[default]
    Ending,
    KidGift,
    /// 줄에 걸린 씨앗(0464): 줄 끝 번호 — 답은 `errands::SEED_ANSWERS` 차례.
    RopeSeed(u8),
    /// 2장 사람의 등불(0472, `road_lamps::ALL` 번호): 첫 답이 "나눠 준다".
    RoadLamp(u8),
}

/// 렌더용: 지금 열린 대화창.
pub struct Dialogue {
    pub name: &'static str,
    pub color: Color,
    /// 초상화 시트 칸. 없으면 색 네모.
    pub portrait: Option<u32>,
    pub text: String,
    /// 앞에서부터 보인 글자 수(장 경계를 알면 줄 글자로, 앞 장들 포함).
    pub shown_chars: usize,
    /// 지금 장이 다 찍혔다(▼).
    pub complete: bool,
    /// 내레이션(이름표·초상화 없음).
    pub narration: bool,
    /// 내레이션의 아래 어둠 띠를 그리지 않는다(`Step::NarrateBare`).
    pub bare: bool,
    /// 지금 장(0부터, `LINES_PER_PAGE`줄씩). 다음 장이 있어도 다 찍히면 같은 ▼(누르면 다음 장).
    pub page: usize,
}

impl Cutscene {
    pub fn new(actors: Vec<Actor>, steps: Vec<Step>) -> Self {
        // 첫 그림을 정하는 스텝 뒤에 밝아지기가 오면 검은 화면에서 시작한다.
        let fade = match steps.iter().find(|s| !matches!(s, Step::Illust(_))) {
            Some(Step::Fade { to_clear: true, .. }) => 1.0,
            _ => 0.0,
        };
        Self {
            actors,
            steps,
            idx: 0,
            t: 0.0,
            shown: 0.0,
            page: 0,
            page_ends: Vec::new(),
            fade,
            done: false,
            age: 0.0,
            illust: None,
            illust_t: 0.0,
            fresh: true,
            pan_from: Vec2::ZERO,
            gloom_from: 0.0,
            night_from: 0.0,
            gloom_at0: Vec2::ZERO,
            gloom_r0: 0.0,
            cursor: 0,
            choice_wait: 0.0,
            chosen: None,
            ask: Ask::Ending,
            note: None,
        }
    }

    /// 물음의 쓰임새를 단다(기본은 맺음의 대답).
    pub(crate) fn asking(mut self, ask: Ask) -> Self {
        self.ask = ask;
        self
    }

    pub fn ask(&self) -> Ask {
        self.ask
    }

    /// 짠 장면 끝에 걸음을 더 붙인다(배우를 장면 뒤에 고친 다음 — `hill::momo_first`).
    pub(crate) fn push_steps(&mut self, steps: impl IntoIterator<Item = Step>) {
        self.steps.extend(steps);
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    /// 고른 답(`Step::Choose`, 0443) — 고르기 전이면 `None`. 한 장면에 물음은 하나.
    pub fn chosen(&self) -> Option<u8> {
        self.chosen
    }

    /// 지금 열린 답 줄(물음이 다 찍힌 뒤): 답 글과 커서.
    pub fn choice(&self) -> Option<(Vec<&'static str>, usize)> {
        let Step::Choose { ask, answers, .. } = self.steps.get(self.idx)? else {
            return None;
        };
        let (_, end, _) = self.page_bounds(i18n::tr(*ask).chars().count());
        if (self.shown as usize) < end {
            return None;
        }
        Some((
            answers.iter().map(|(t, _)| i18n::tr(*t)).collect(),
            self.cursor,
        ))
    }

    /// 손가락이 답 줄을 짚었다: 커서를 거기로(고르기는 같은 프레임의 확인으로).
    pub fn point_choice(&mut self, i: usize) {
        if let Some(Step::Choose { answers, .. }) = self.steps.get(self.idx) {
            if i < answers.len() {
                self.cursor = i;
                self.choice_wait = self.choice_wait.max(CHOICE_GUARD);
            }
        }
    }

    /// 지금 대사의 장 경계(`page_ends`). 그리는 쪽이 매 프레임 알려 준다(같은 글·같은 언어면 같은 값).
    pub fn set_pages(&mut self, ends: Vec<usize>) {
        self.page_ends = ends;
    }

    /// 지금 장의 (시작, 끝) 글자 수와 마지막 장인지. 장 경계를 모르면 글 전체가 한 장.
    fn page_bounds(&self, total: usize) -> (usize, usize, bool) {
        match self.page_ends.get(self.page) {
            Some(&end) => {
                let start = if self.page == 0 {
                    0
                } else {
                    self.page_ends[self.page - 1]
                };
                (start, end, self.page + 1 >= self.page_ends.len())
            }
            None => (0, total, true),
        }
    }

    /// 다음 스텝(또는 멈춤 자리)으로: 글·장을 처음부터.
    fn reset_text(&mut self) {
        self.t = 0.0;
        self.shown = 0.0;
        self.cursor = 0;
        self.choice_wait = 0.0;
        self.page = 0;
        self.page_ends.clear();
        self.fresh = true;
    }

    /// 이 배우가 지금 걷는 중인가(그림 칸 고르기).
    pub fn moving(&self, actor: usize) -> bool {
        matches!(self.steps.get(self.idx), Some(Step::Move { actor: a, .. }) if *a == actor)
    }

    fn actor_pos<'a>(&'a mut self, w: &'a mut World, i: usize) -> &'a mut Vec2 {
        if i == 0 {
            &mut w.player.pos
        } else {
            &mut self.actors[i].pos
        }
    }

    /// 한 프레임. 건너뛰기면 남은 효과를 즉시 적용하고 끝낸다.
    pub fn update(&mut self, a: &Actions, dt: f32, w: &mut World) {
        if self.done {
            return;
        }
        if a.cancel || a.menu {
            self.finish_fast(w);
            return;
        }
        // 입자 효과(실·꽃잎·반짝임)와 이름 카드는 컷씬 동안에도 흐른다(0159). 로직은 멈춘다.
        w.tick_fx(dt);
        // 흔들림·킥·번쩍임 시계도(0269 B2): `Step::Shake`가 컷씬 동안 흔들리고, 끝난 뒤 한꺼번에 몰아 흔들리지 않게.
        // `Feel::tick`은 히트스톱을 건드리지 않는다.
        w.juice.feel.tick(dt);
        w.time += dt;
        if let Some((_, _, left)) = &mut w.juice.boss_card {
            *left -= dt;
            if *left <= 0.0 {
                w.juice.boss_card = None;
            }
        }
        let Some(step) = self.steps.get(self.idx).cloned() else {
            self.done = true;
            return;
        };
        let fresh = std::mem::replace(&mut self.fresh, false);
        let before = w.player.pos;
        self.t += dt;
        self.age += dt;
        self.illust_t += dt;
        let advance = match step {
            Step::Say { text, arg, .. } => self.type_text(&say_text(text, arg), a, dt),
            Step::Narrate(text) | Step::NarrateBare(text) => self.type_text(i18n::tr(text), a, dt),
            Step::Illust(il) => {
                self.illust = il;
                self.illust_t = 0.0;
                true
            }
            Step::Move { actor, to, speed } => {
                let p = self.actor_pos(w, actor);
                let d = to - *p;
                let step_len = speed * dt;
                if d.length() <= step_len {
                    *p = to;
                    true
                } else {
                    let dir = d.normalize();
                    *p += dir * step_len;
                    self.set_facing(w, actor, dir);
                    false
                }
            }
            Step::Face { actor, dir } => {
                self.set_facing(w, actor, dir);
                true
            }
            Step::Wait(secs) => self.t >= secs,
            Step::Checkpoint => true,
            Step::Give(i) => {
                w.inv.gifts.push(crate::world::Gift::Weapon(i));
                true
            }
            Step::GiveCharm(i) => {
                w.inv.gifts.push(crate::world::Gift::Charm(i));
                true
            }
            Step::Show { actor, at } => {
                self.actors[actor].pos = at;
                self.actors[actor].visible = true;
                true
            }
            Step::Hide { actor } => {
                self.actors[actor].visible = false;
                true
            }
            Step::Fade { to_clear, secs } => {
                let p = (self.t / secs.max(0.01)).min(1.0);
                self.fade = if to_clear { 1.0 - p } else { p };
                p >= 1.0
            }
            Step::Shake(amount) => {
                w.juice.feel.add_trauma(amount);
                true
            }
            Step::Pan { to, secs } => {
                if fresh {
                    self.pan_from = w.adv.cam;
                }
                let focus = to.unwrap_or(w.player.pos);
                let target = w.cam_at(focus);
                let p = (self.t / secs.max(0.01)).min(1.0);
                let k = p * p * (3.0 - 2.0 * p);
                w.adv.cam = self.pan_from + (target - self.pan_from) * k;
                w.adv.prev_cam = w.adv.cam;
                if p >= 1.0 {
                    w.adv.cam_hold = to;
                    true
                } else {
                    false
                }
            }
            Step::Gloom {
                to,
                actor,
                radius,
                secs,
            } => {
                let p = (self.t / secs.max(0.01)).min(1.0);
                let target = if actor == 0 {
                    w.player.pos
                } else {
                    self.actors[actor].pos
                };
                if fresh {
                    self.gloom_from = w.juice.gloom.amount;
                    // 어둠이 아직 없으면 빛은 처음부터 그 자리에(어디서 미끄러져 올 데가 없다).
                    let (at0, r0) = if w.juice.gloom.amount < 0.05 {
                        (target, radius)
                    } else {
                        (w.juice.gloom.at, w.juice.gloom.radius)
                    };
                    self.gloom_at0 = at0;
                    self.gloom_r0 = r0;
                }
                // 빛의 자리·크기는 부드럽게(처음·끝이 느린 곡선) 옮긴다 — Naïl에서 보리로 빛이 건너간다(0190).
                let e = p * p * (3.0 - 2.0 * p);
                w.juice.gloom = crate::world::Gloom {
                    amount: self.gloom_from + (to - self.gloom_from) * p,
                    at: self.gloom_at0.lerp(target, e),
                    radius: self.gloom_r0 + (radius - self.gloom_r0) * e,
                };
                p >= 1.0
            }
            Step::Night { to, secs } => {
                if fresh {
                    self.night_from = w.night;
                }
                let p = (self.t / secs.max(0.01)).min(1.0);
                w.night = self.night_from + (to - self.night_from) * p;
                p >= 1.0
            }
            Step::Hush(on) => {
                w.juice.hush = on;
                true
            }
            Step::Cue { cue, at } => {
                w.cue(cue, at);
                true
            }
            Step::Card { name, sub, secs } => {
                w.juice.boss_card = Some((name, sub, secs));
                true
            }
            Step::Choose {
                ask, ref answers, ..
            } => {
                let text = i18n::tr(ask);
                let (_, end, _) = self.page_bounds(text.chars().count());
                if self.shown < end as f32 {
                    self.type_text(text, a, dt);
                    false
                } else {
                    // 가드는 "누르지 않은 시간"을 센다 — 대사를 넘기던 연타가 가드 동안 이어지면 처음부터 다시(QA 0446).
                    if (a.confirm || a.attack) && self.choice_wait < CHOICE_GUARD {
                        self.choice_wait = 0.0;
                    } else {
                        self.choice_wait += dt;
                    }
                    let n = answers.len();
                    if a.up && self.cursor > 0 {
                        self.cursor -= 1;
                        w.juice.audio.play(crate::sfx::Id::UiMove);
                    }
                    if a.down && self.cursor + 1 < n {
                        self.cursor += 1;
                        w.juice.audio.play(crate::sfx::Id::UiMove);
                    }
                    if (a.confirm || a.attack) && self.choice_wait >= CHOICE_GUARD && n > 0 {
                        let pick = self.cursor.min(n - 1);
                        let branch = answers[pick].1.clone();
                        let at = self.idx + 1;
                        self.steps.splice(at..at, branch);
                        self.chosen = Some(pick as u8);
                        w.juice.audio.play(crate::sfx::Id::UiConfirm);
                        true
                    } else {
                        false
                    }
                }
            }
        };
        let walked_from = match step {
            Step::Move { actor: 0, .. } if !advance => Some(before),
            _ => None,
        };
        if advance {
            self.idx += 1;
            self.reset_text();
            if self.idx >= self.steps.len() {
                self.done = true;
            }
        }
        w.freeze();
        // 플레이어(배우 0)는 월드의 그림을 쓰고, 그 그림은 `pos - prev_pos`로 걷는지 고른다. 다 얼리면 걷는 동안에도
        // 서 있는 칸으로 미끄러졌다(오프닝의 첫 걸음). 걷는 중이면 이번 프레임에 온 자리를 남긴다 — 컷씬은 보간을
        // 쓰지 않아(alpha 1) 그리는 자리는 그대로고, 걷기가 끝나는 프레임에는 얼린다.
        if let Some(p) = walked_from {
            w.player.prev_pos = p;
        }
    }

    /// 글이 한 자씩 찍힌다. 다 찍히기 전에 누르면 그 장을 전부, 다 찍힌 뒤 누르면 다음 장 — 마지막 장이면 다음 스텝(true).
    fn type_text(&mut self, text: &str, a: &Actions, dt: f32) -> bool {
        let (start, end, last) = self.page_bounds(text.chars().count());
        let (start, end) = (start as f32, end as f32);
        self.shown = self.shown.clamp(start, end);
        let complete = self.shown >= end;
        let pressed = a.confirm || a.attack || a.tap.is_some();
        if pressed && self.age >= START_GUARD && self.t >= LINE_GUARD {
            if !complete {
                self.shown = end;
                false
            } else if last {
                true
            } else {
                // 다음 장: 그 장의 첫 글자부터 다시 찍는다. 넘기자마자 또 눌려 건너뛰지 않게 줄 보호 시간도 다시.
                self.page += 1;
                self.t = 0.0;
                false
            }
        } else {
            self.shown = (self.shown + CHARS_PER_SEC * dt).min(end);
            false
        }
    }

    fn set_facing(&mut self, w: &mut World, actor: usize, dir: Vec2) {
        if dir == Vec2::ZERO {
            return;
        }
        if actor == 0 {
            w.player.facing = dir.normalize();
        } else {
            self.actors[actor].facing = dir.normalize();
        }
    }

    fn finish_fast(&mut self, w: &mut World) {
        // 이미 물음에 서 있으면 물음 글만 다 찍는다 — 글을 처음부터·커서를 첫 답으로 돌리지 않는다(QA 0446).
        if let Some(Step::Choose { ask, .. }) = self.steps.get(self.idx) {
            let total = i18n::tr(*ask).chars().count();
            let (_, end, _) = self.page_bounds(total);
            self.shown = self.shown.max(end as f32);
            return;
        }
        // 다음 멈춤 자리(Checkpoint)까지만, 없으면 끝까지. 멈춤 자리가 있으면 거기서 다시 재생한다.
        // 물음(`Step::Choose`)에서도 멈춘다 — 물음 앞까지만 건너뛰고 답은 플레이어가 고른다.
        let stop = self.steps[self.idx..]
            .iter()
            .position(|s| matches!(s, Step::Checkpoint | Step::Choose { .. }));
        let end = stop.map_or(self.steps.len(), |k| {
            let at = self.idx + k;
            if matches!(self.steps[at], Step::Choose { .. }) {
                at
            } else {
                at + 1
            }
        });
        let rest: Vec<Step> = self.steps.drain(self.idx..end).collect();
        if stop.is_some() {
            self.reset_text();
        }
        for step in rest {
            match step {
                Step::Move { actor, to, .. } => *self.actor_pos(w, actor) = to,
                Step::Face { actor, dir } => self.set_facing(w, actor, dir),
                Step::Show { actor, at } => {
                    self.actors[actor].pos = at;
                    self.actors[actor].visible = true;
                }
                Step::Hide { actor } => self.actors[actor].visible = false,
                Step::Give(i) => w.inv.gifts.push(crate::world::Gift::Weapon(i)),
                Step::GiveCharm(i) => w.inv.gifts.push(crate::world::Gift::Charm(i)),
                Step::Fade { to_clear, .. } => self.fade = if to_clear { 0.0 } else { 1.0 },
                Step::Illust(il) => self.illust = il,
                // 장치(0159)는 끝값만: 카메라는 잡아 둔 자리(또는 플레이어)로, 어둠은 그 값으로, 음악은 그대로.
                Step::Pan { to, .. } => {
                    w.adv.cam_hold = to;
                    w.snap_cam();
                }
                Step::Gloom {
                    to, actor, radius, ..
                } => {
                    w.juice.gloom = crate::world::Gloom {
                        amount: to,
                        at: if actor == 0 {
                            w.player.pos
                        } else {
                            self.actors[actor].pos
                        },
                        radius,
                    };
                }
                Step::Night { to, .. } => w.night = to,
                Step::Hush(on) => w.juice.hush = on,
                // 남는 것(0164): 건너뛰어도 길의 시든 꽃잎은 둔다(이펙트는 없이). 선 자리(`Leave`)는 흩날리기뿐이라 없다(0194).
                Step::Cue {
                    cue: Cue::Trail,
                    at,
                } => w.story.add_petal(at),
                // 건너뛰어도 뿌리 문은 열린다(0336) — 기록은 이미 열려 있다.
                Step::Cue {
                    cue: Cue::RootOpen, ..
                } => w.open_root_door(),
                // 판자(0351)는 마지막 값으로 — 건너뛰어도 판자는 선다.
                Step::Cue {
                    cue: Cue::Board(up),
                    ..
                } => w.board_down = !up,
                // 배에 오르기·내리기(0365·0366)도 건너뛰면 한다 — 안 그러면 장면 끝의 자리에 남아 버튼으로 다시 타야 했다.
                Step::Cue { cue: Cue::Boat, .. } => w.take_boat(),
                Step::Cue { cue: Cue::Lift, .. } => w.take_lift(),
                Step::Cue {
                    cue: Cue::Climb, ..
                } => w.climb_weir(),
                // 물문(0374)도 건너뛰면 난 채로 — 못가는 바로 빠진다.
                Step::Cue { cue: Cue::Gate, .. } => w.open_gate(true),
                // 정원 돌담의 틈(0462)도 건너뛰면 트인 채 — 기록은 이미 적혔다.
                Step::Cue {
                    cue: Cue::WallGap, ..
                } => w.open_wall_gap(),
                // 등불(0472)도 건너뛰면 켜진 채 — 답은 이미 골랐다.
                Step::Cue {
                    cue: Cue::RoadLamp, ..
                } => w.light_road_lamp(),
                // 건너뛰어도 남아야 하는 것(QA 0440 뒤): 풀린 할배는 다리 한끝에 앉고, 둥지의 번쩍은 `quarrel`을 끝내고,
                // 물벽은 나루로 쓸어 간다 — 안 그러면 할배가 가운데 섬에 남고, `quarrel`이 영영 안 끝나고, 걸린 가지를 다시 읽어야 했다.
                Step::Cue {
                    cue: Cue::WardenSeat,
                    ..
                } => w.seat_warden(),
                Step::Cue {
                    cue: Cue::NestGlint,
                    ..
                } => w.nest_seen(),
                Step::Cue { cue: Cue::Wash, .. } => w.wash_away(),
                _ => {}
            }
        }
        if stop.is_none() {
            self.done = true;
            w.freeze();
        }
    }

    /// 지금 보여 줄 대화창.
    pub fn dialogue(&self) -> Option<Dialogue> {
        match self.steps.get(self.idx)? {
            Step::Say {
                actor,
                face,
                text,
                arg,
            } => {
                let text = say_text(*text, *arg);
                let (_, end, _) = self.page_bounds(text.chars().count());
                let shown = (self.shown as usize).min(end);
                let a = &self.actors[*actor];
                Some(Dialogue {
                    name: a.name,
                    color: a.color,
                    portrait: a.portrait.map(|p| p.frame(*face)),
                    text,
                    shown_chars: shown,
                    complete: shown >= end,
                    narration: false,
                    bare: false,
                    page: self.page,
                })
            }
            Step::Narrate(text) | Step::NarrateBare(text) => {
                let text = i18n::tr(*text).to_string();
                let (_, end, _) = self.page_bounds(text.chars().count());
                let shown = (self.shown as usize).min(end);
                Some(Dialogue {
                    name: "",
                    color: WHITE,
                    portrait: None,
                    text,
                    shown_chars: shown,
                    complete: shown >= end,
                    narration: true,
                    bare: matches!(self.steps.get(self.idx), Some(Step::NarrateBare(_))),
                    page: self.page,
                })
            }
            // 물음은 말하는 이의 대화창 — ▼ 대신 답 줄(`choice`)이 뜬다.
            Step::Choose {
                actor, face, ask, ..
            } => {
                let text = i18n::tr(*ask).to_string();
                let (_, end, _) = self.page_bounds(text.chars().count());
                let shown = (self.shown as usize).min(end);
                let a = &self.actors[*actor];
                Some(Dialogue {
                    name: a.name,
                    color: a.color,
                    portrait: a.portrait.map(|p| p.frame(*face)),
                    text,
                    shown_chars: shown,
                    complete: false,
                    narration: false,
                    bare: false,
                    page: self.page,
                })
            }
            _ => None,
        }
    }
}

/// 대사 글: 자리표시자가 있으면 지금 버튼 이름으로.
fn say_text(text: Tr, arg: Option<Act>) -> String {
    let t = i18n::tr(text);
    match arg {
        Some(a) => i18n::fill(t, &[&crate::ui::key(crate::input::prompt(a))]),
        None => t.to_string(),
    }
}

fn say(actor: usize, face: Face, text: Tr) -> Step {
    Step::Say {
        actor,
        face,
        text,
        arg: None,
    }
}

/// 포포 배우(배우 1번). 월드 그림은 critters.png 라쿤 줄.
fn popo_actor(pos: Vec2, visible: bool) -> Actor {
    Actor {
        name: i18n::s().popo_name,
        sprite: Some(Sprite::Critter(crate::art::RACCOON_ROW)),
        color: Color::new(0.55, 0.55, 0.60, 1.0),
        portrait: Some(Portrait::POPO),
        pos,
        facing: vec2(-1.0, 0.0),
        visible,
    }
}

/// 플레이어 배우: 이번 런에 내려간 캐릭터(Naïl 또는 모모, 0056). 몸은 월드가 그린다.
/// 플레이어 배우: 이 런의 캐릭터(Naïl·모모·도토)의 이름·색·초상화(`characters.rs` 표). 엔딩도 고른 캐릭터로 말한다.
fn nail_actor(w: &World) -> Actor {
    use crate::equipment::Character;
    Actor {
        name: w.character.name(),
        sprite: None,
        color: match w.character {
            Character::Mole => crate::world::MOLE,
            Character::Momo => MOMO_PETAL,
            Character::Doto => DOTO_FUR,
            Character::Kongi => KONGI_SHELL,
        },
        portrait: Some(w.character.def().portrait),
        pos: w.player.pos,
        facing: w.player.facing,
        visible: true,
    }
}

/// 튜토리얼 한마디: 포포(월드의 npc 자리)가 말한다. 줄마다 (글, 표정, 버튼 자리표시자).
pub fn popo_talk(w: &World, lines: &[(Tr, Face, Option<Act>)]) -> Cutscene {
    let at = w
        .npc
        .map(|n| n.pos)
        .unwrap_or(w.player.pos + vec2(24.0, 0.0));
    let actors = vec![nail_actor(w), popo_actor(at, false)];
    let steps = lines
        .iter()
        .map(|(text, face, arg)| Step::Say {
            actor: 1,
            face: *face,
            text: *text,
            arg: *arg,
        })
        .collect();
    Cutscene::new(actors, steps)
}

/// 대화에 나오는 이(쉼터·보스 장면). 배우는 보이지 않고 말만 한다(월드가 그 이웃을 그린다).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Nail,
    Popo,
    /// 물든 들쥐 대장(이름표 "들쥐 대장").
    Chief,
    Bori,
    /// 누룩 할매(마을, 0045). 초상화 칸 15~16(0049).
    Halmae,
    /// 돌아온 모모(마을). 초상화 칸 12~14(0049).
    Momo,
    /// 물든 도토(둘째 길의 보스, 이름표 "???") / 돌아온 도토(마을, 0052).
    DotoTainted,
    Doto,
    /// 땅강아지 장인 수수(첫 쉼터, 0053).
    Susu,
    /// 물든 콩이(셋째 길의 보스, 이름표 "???") / 돌아온 콩이(마을, 0054).
    KongiTainted,
    Kongi,
    /// 물든 토끼풀(굴토끼 옛 굴의 보스, 이름표 "???") / 돌아온 토끼풀(0165). 초상화는 아직 없다(색 네모).
    CloverTainted,
    Clover,
    /// 물든 무무(넷째 길의 주인, 이름표 "???", 0275 P5). 그림·초상화는 아직 없다(월드의 적이 선다).
    MumuTainted,
    /// 마을에 남은 Naïl(다른 캐릭터로 걸을 때의 이웃, 0249). `Nail`은 늘 이번 런의 플레이어다.
    NailHome,
    /// 라미(2장 언덕의 원정대 들쥐, 0342). 몸은 월드가 그린다(`World::folk_here`), 초상화 칸 43~46.
    Rami,
    /// 둥지 어귀의 갇힌 무리 가운데 작은 들쥐(H-4, 0347). 초상화·그림은 아직 없다(색 네모 — 몸은 지킬 것의 그림).
    Pup,
    /// 미루(2장 물가 숲의 나루지기 수달, M5). 몸은 월드가 그린다(`World::folk_here`), 초상화 칸 51~54.
    Miru,
    /// 다루(2장 물가 숲의 둑 목수 비버, M5-2). 몸은 월드가 그린다(둑 위 — `World::folk_here`).
    Daru,
    /// 하미(2장 수관 마을의 바구니지기 하늘다람쥐, M6 C-1 — 0384). 몸은 월드가 그린다, 초상화는 아직 없다(색 네모).
    Hami,
    /// 까치 내외(2장 수관 마을의 주인, C-4·C-5 — 0410): 몸은 월드의 적이 선다(꼭대기 둥지 양옆), 초상화 칸 63~65·66~68.
    Mari,
    Mori,
    /// 토리(2장 잊힌 정원의 주인 어치, G-3·G-4 — 0423): 몸은 월드의 적이 선다(참나무 밑·가지 위), 초상화는 아직 없다(색 네모).
    Tori,
    /// 윗마을 사람(C-2, 0406 — `lore::Folk::Upper`와 같은 번호): 몸은 월드가 그린다(대역), 초상화는 없다(색 네모).
    Upper(u8),
    /// 조청 할배(2장 바람 너머의 주인, B-4~B-6 — 0437): 몸은 월드의 적이 선다(가운데 섬), 초상화는 아직 없다(색 네모).
    Warden,
    /// 줄에 걸려 있던 여행자(B-2, 0433 — 0 겨울잠쥐·1 고슴도치·2 들쥐): 몸은 월드가 그린다(고치·코드 그림 대역), 초상화는 없다(색 네모).
    Traveler(u8),
    /// 아랫마을의 수달 아이(0448 — 물가 숲의 고르는 일): 몸은 월드가 그린다(대역), 초상화는 없다(색 네모).
    OtterKid,
}

fn speaker_actor(w: &World, who: Speaker) -> Actor {
    let hidden = |name, portrait, color| Actor {
        name,
        sprite: None,
        color,
        portrait: Some(portrait),
        pos: w.player.pos,
        facing: vec2(1.0, 0.0),
        visible: false,
    };
    let fur = Color::new(0.62, 0.45, 0.36, 1.0);
    match who {
        Speaker::Nail => nail_actor(w),
        Speaker::Popo => popo_actor(w.player.pos, false),
        Speaker::Chief => hidden(i18n::tr(crate::species::CHIEF.name), Portrait::CHIEF, fur),
        Speaker::Bori => hidden(i18n::s().bori_name, Portrait::BORI, fur),
        Speaker::Halmae => halmae_actor(),
        Speaker::Momo => momo_actor(),
        Speaker::DotoTainted => Actor {
            name: "???",
            sprite: Some(Sprite::Critter(crate::art::DOTO_ROW)),
            portrait: Some(Portrait::DOTO_TAINTED),
            pos: w.player.pos,
            ..story_actor("???", DOTO_FUR)
        },
        Speaker::Doto => doto_actor(w.player.pos),
        Speaker::Susu => susu_actor(w.player.pos),
        Speaker::KongiTainted => Actor {
            sprite: Some(Sprite::Critter(crate::art::KONGI_ROW)),
            portrait: Some(Portrait::KONGI_TAINTED),
            pos: w.player.pos,
            ..story_actor("???", KONGI_SHELL)
        },
        Speaker::Kongi => kongi_actor(w.player.pos),
        Speaker::CloverTainted => Actor {
            sprite: Some(Sprite::Critter(crate::art::CLOVER_ROW)),
            portrait: Some(Portrait::CLOVER_TAINTED),
            pos: w.player.pos,
            ..story_actor("???", CLOVER_FUR)
        },
        Speaker::Clover => clover_actor(w.player.pos),
        Speaker::MumuTainted => Actor {
            sprite: Some(Sprite::Critter(crate::art::MUMU_ROW)),
            portrait: Some(Portrait::MUMU_TAINTED),
            pos: w.player.pos,
            ..story_actor("???", MUMU_SKIN)
        },
        Speaker::Rami => hidden(i18n::s().name_rami, Portrait::RAMI, RAMI_FUR),
        Speaker::Pup => hidden(i18n::s().name_pup, Portrait::PUP, RAMI_FUR),
        Speaker::Miru => hidden(i18n::s().name_miru, Portrait::MIRU, MIRU_FUR),
        Speaker::Daru => hidden(i18n::s().name_daru, Portrait::DARU, DARU_FUR),
        Speaker::Hami => hidden(i18n::s().name_hami, Portrait::HAMI, HAMI_FUR),
        Speaker::Mari => hidden(i18n::s().name_mari, Portrait::MARI, MAGPIE_INK),
        Speaker::Mori => hidden(i18n::s().name_mori, Portrait::MORI, MAGPIE_INK),
        Speaker::Tori => hidden(i18n::s().name_tori, Portrait::TORI, JAY_BUFF),
        Speaker::Warden => hidden(i18n::s().name_warden, Portrait::WARDEN, WARDEN_AMBER),
        Speaker::Traveler(k) => {
            story_actor(i18n::s().name_traveler, crate::render::traveler_fur(k))
        }
        Speaker::OtterKid => story_actor(i18n::s().name_otter_kid, crate::render::otter_kid_fur()),
        Speaker::Upper(k) => {
            let s = i18n::s();
            let name = match k {
                crate::lore::UPPER_FIX => s.name_upper_fix,
                crate::lore::UPPER_CUT => s.name_upper_cut,
                crate::lore::UPPER_PATH => s.name_upper_path,
                _ => s.name_upper_kid,
            };
            story_actor(name, crate::render::upper_fur(k))
        }
        Speaker::NailHome => {
            let mole = crate::equipment::Character::Mole;
            Actor {
                portrait: Some(mole.def().portrait),
                ..story_actor(mole.name(), crate::world::MOLE)
            }
        }
    }
}

/// 조청 할배의 빛(이름표·말풍선 테두리, 0437): 오래 묵은 조청 같은 짙은 호박색.
const WARDEN_AMBER: Color = Color::new(0.66, 0.42, 0.18, 1.0);

/// 라미의 털빛(이름표·말풍선 테두리, 0342): 볕에 그은 들쥐의 밝은 갈색.
const RAMI_FUR: Color = Color::new(0.78, 0.58, 0.40, 1.0);

/// 미루의 털빛(이름표·말풍선 테두리, M5): 윤기 나는 밤색 수달 털.
const MIRU_FUR: Color = Color::new(0.60, 0.40, 0.26, 1.0);

/// 다루의 털빛(이름표·말풍선 테두리, M5-2): 젖은 진갈색 비버 털.
const DARU_FUR: Color = Color::new(0.50, 0.33, 0.20, 1.0);

/// 하미의 털빛(이름표·말풍선 테두리, M6): 잿빛 하늘다람쥐 등털.
const HAMI_FUR: Color = Color::new(0.62, 0.60, 0.56, 1.0);
/// 까치 내외의 깃(초상화가 없을 때의 색 네모 — 검푸른 깃).
const MAGPIE_INK: Color = Color::new(0.16, 0.20, 0.30, 1.0);
/// 어치의 몸빛(분홍 섞인 담갈색) — 초상화가 오기 전 대화창의 색 네모.
const JAY_BUFF: Color = Color::new(0.84, 0.64, 0.54, 1.0);

/// 무무의 살빛(이름표·말풍선 테두리, 0275 P5): 동굴도롱뇽의 옅은 분홍.
const MUMU_SKIN: Color = Color::new(0.86, 0.72, 0.74, 1.0);

/// 넷째 길(옆 굴) 끝 방에 무무가 있다(0275 P5): 눈이 멀어 물소리로 누가 왔는지 안다.
pub fn mumu_meet(w: &World) -> Cutscene {
    let at = w.adv.boss_last;
    let actors = vec![nail_actor(w), tainted_actor(w, Speaker::MumuTainted, at)];
    let lines = vec![
        say(1, Face::Normal, |s| s.mumu_meet_1),
        say(0, Face::Determined, |s| s.mumu_meet_1b),
    ];
    Cutscene::new(actors, tainted_meet_steps(w, at, |s| s.mob_mumu, lines))
}

/// 무무를 이겼다(0275 P5): 실이 풀리고, 무무가 이름을 말한다. 마을로 오자는 말에 물길을 지키겠다며 남는다 —
/// 대신 마을의 샘이 다시 솟는다(`key::MUMU_FREED` → `village::State::spring`). 초상화는 칸 42(풀린 무무), 월드 그림은 `mumu_freed.png`(`art::MUMU_FREED_ROW`).
pub fn mumu_freed(w: &World, at: Vec2) -> Cutscene {
    let mut mumu = Actor {
        sprite: Some(Sprite::Critter(crate::art::MUMU_FREED_ROW)),
        portrait: Some(Portrait::MUMU),
        ..story_actor(i18n::s().name_mumu, MUMU_SKIN)
    };
    mumu.pos = at;
    mumu.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let actors = vec![nail_actor(w), mumu];
    // 실이 풀리면 그 자리에 풀린 무무가 선다(`unbind_steps`의 Show + 반짝임). 첫마디 뒤 플레이어 곁으로 기어 온다 —
    // 제자리에 있으면 이긴 자리에 떨어진 뿌리 심장(빛나는 줍는 것)을 몸으로 덮는다(콩이와 같은 걸음).
    let side = if at.x >= w.player.pos.x { 34.0 } else { -34.0 };
    let near = w.player.pos + vec2(side, 0.0);
    let mut steps = unbind_steps(at, 1, false);
    steps.extend([
        Step::Face {
            actor: 0,
            dir: at - w.player.pos,
        },
        say(1, Face::Normal, |s| s.mumu_b1),
        Step::Move {
            actor: 1,
            to: near,
            speed: 30.0,
        },
        Step::Face {
            actor: 1,
            dir: vec2(-side, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(side, 0.0),
        },
        say(1, Face::Normal, |s| s.mumu_b2),
        say(0, Face::Normal, |s| s.mumu_b3),
        say(1, Face::Normal, |s| s.mumu_b4),
        say(0, Face::Happy, |s| s.mumu_b5),
        Step::Wait(0.4),
    ]);
    Cutscene::new(actors, steps)
}

/// 토끼풀의 색(이름표·말풍선 테두리, 0165).
const CLOVER_FUR: Color = Color::new(0.62, 0.52, 0.48, 1.0);

/// 돌아온 토끼풀 배우(월드 그림 = 맑은 눈, 초상화 칸 39~40).
fn clover_actor(pos: Vec2) -> Actor {
    Actor {
        sprite: Some(Sprite::Critter(crate::art::CLOVER_BACK_ROW)),
        portrait: Some(Portrait::CLOVER),
        pos,
        ..story_actor(i18n::s().name_clover, CLOVER_FUR)
    }
}

/// 굴토끼 옛 굴 끝 방에 토끼풀이 있다(0165). 모모 런이면 서로 알아보지 못하는 모녀의 말.
pub fn clover_meet(w: &World) -> Cutscene {
    let at = w.adv.boss_last;
    let actors = vec![nail_actor(w), tainted_actor(w, Speaker::CloverTainted, at)];
    let momo = w.character == crate::equipment::Character::Momo;
    let lines = if momo {
        vec![
            say(1, Face::Normal, |s| s.clover_meet_momo_1),
            say(0, Face::Worried, |s| s.clover_meet_momo_1b),
        ]
    } else {
        vec![
            say(1, Face::Normal, |s| s.clover_meet_1),
            say(0, Face::Determined, |s| s.clover_meet_1b),
        ]
    };
    Cutscene::new(actors, tainted_meet_steps(w, at, |s| s.mob_clover, lines))
}

/// 토끼풀을 이겼다(0165): 실이 풀리고 맑은 눈으로 돌아온다 → "…막내는?" → 고치가 풀려 아기 둘이 나타난다 →
/// 모모가 마을에서 기다린다고(모모 런이면 "엄마… 나 여기 있어") → 가족이 먼저 마을로.
/// 배우: 0 Naïl, 1 토끼풀, 2·3 아기(박하·민들레, 고치 자리에서 나타난다).
pub fn clover_returns(w: &World, at: Vec2) -> Cutscene {
    let mut clover = clover_actor(at);
    clover.visible = false;
    clover.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let baby = |pos: Vec2| Actor {
        sprite: Some(Sprite::Critter(crate::art::BABY_ROW)),
        pos,
        ..story_actor("", CLOVER_FUR)
    };
    let c0 = w
        .hazards
        .cocoons
        .first()
        .copied()
        .unwrap_or(at + vec2(-14.0, -10.0));
    let c1 = w
        .hazards
        .cocoons
        .get(1)
        .copied()
        .unwrap_or(at + vec2(14.0, -8.0));
    let actors = vec![nail_actor(w), clover, baby(c0), baby(c1)];
    let momo = w.character == crate::equipment::Character::Momo;
    let side = if at.x >= w.player.pos.x { 22.0 } else { -22.0 };
    let near = w.player.pos + vec2(side, 0.0);
    let away = (at - w.player.pos).normalize_or(vec2(0.0, -1.0));
    let mut steps = unbind_steps(at, 1, false);
    // 실이 풀린 뒤, 그동안의 모습 한 장(0165): 실에 감긴 채 아기들의 고치를 품고 잠들어 있던 어미. 내레이션 한 줄.
    steps.extend(cut_to(Some(Illust::CloverCocoon)));
    steps.push(Step::Narrate(|s| s.clover_cocoon));
    steps.extend(cut_to(None));
    steps.extend([
        say(1, Face::Normal, |s| s.clover_b1),
        Step::Move {
            actor: 1,
            to: near,
            speed: 35.0,
        },
        Step::Face {
            actor: 1,
            dir: vec2(-side, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(side, 0.0),
        },
        if momo {
            say(0, Face::Happy, |s| s.clover_b2_momo)
        } else {
            say(0, Face::Happy, |s| s.clover_b2)
        },
        // 고치가 풀린다: 실·반짝임·분홍 꽃잎, 아기 둘이 나타난다.
        Step::Cue {
            cue: Cue::Hatch,
            at: c0,
        },
        Step::Shake(crate::tuning::CUT_SHAKE_SMALL),
        Step::Wait(0.6),
        Step::Show { actor: 2, at: c0 },
        Step::Show { actor: 3, at: c1 },
        Step::Cue {
            cue: Cue::Sparkle,
            at: c0,
        },
        Step::Cue {
            cue: Cue::Sparkle,
            at: c1,
        },
        Step::Wait(0.6),
        // 고맙다는 말은 눈앞의 아이에게(0264): 도토 런에 "두더지야"라고 했다.
        if momo {
            say(1, Face::Happy, |s| s.clover_b3_momo)
        } else if w.character == crate::equipment::Character::Doto {
            say(1, Face::Happy, |s| s.clover_b3_doto)
        } else if w.character == crate::equipment::Character::Kongi {
            say(1, Face::Happy, |s| s.clover_b3_kongi)
        } else {
            say(1, Face::Happy, |s| s.clover_b3)
        },
        // 아기들이 어미 곁으로 깡충, 그리고 셋이 먼저 떠난다.
        Step::Move {
            actor: 2,
            to: near + vec2(-10.0, 6.0),
            speed: 70.0,
        },
        Step::Move {
            actor: 3,
            to: near + vec2(10.0, 7.0),
            speed: 70.0,
        },
        Step::Wait(0.4),
        Step::Move {
            actor: 1,
            to: near + away * 150.0,
            speed: 80.0,
        },
        Step::Move {
            actor: 2,
            to: near + away * 150.0 + vec2(-10.0, 6.0),
            speed: 80.0,
        },
        Step::Move {
            actor: 3,
            to: near + away * 150.0 + vec2(10.0, 7.0),
            speed: 80.0,
        },
        Step::Hide { actor: 1 },
        Step::Hide { actor: 2 },
        Step::Hide { actor: 3 },
    ]);
    Cutscene::new(actors, steps)
}

/// 콩이의 색(초상화를 못 읽었을 때 이름표 옆 네모).
const KONGI_SHELL: Color = Color::new(0.62, 0.56, 0.50, 1.0);

/// 돌아온 콩이 배우(월드 그림 = 맑은 눈, 초상화 칸 36~37).
fn kongi_actor(pos: Vec2) -> Actor {
    Actor {
        sprite: Some(Sprite::Critter(crate::art::KONGI_BACK_ROW)),
        portrait: Some(Portrait::KONGI),
        pos,
        ..story_actor(i18n::s().name_kongi, KONGI_SHELL)
    }
}

/// 셋째 길 끝 방에 콩이가 있다(0054): 깊은 곳의 문을 막는다. "아무도 떠나지 마"(0037)의 문지기판.
pub fn kongi_meet(w: &World) -> Cutscene {
    let at = w.adv.boss_last;
    let actors = vec![nail_actor(w), tainted_actor(w, Speaker::KongiTainted, at)];
    let lines = vec![
        say(1, Face::Normal, |s| s.kongi_meet_1),
        say(0, Face::Determined, |s| s.kongi_meet_1b),
    ];
    Cutscene::new(actors, tainted_meet_steps(w, at, |s| s.mob_kongi, lines))
}

/// 콩이를 이겼다(0054): 맑은 눈으로 돌아와 이름을 말하고, 붙잡는 것만이 지키는 게 아니었다며 선물을 준다. 먼저 마을로 간다.
/// 선물은 이긴 캐릭터 본인의 무거운 무기(0265): Naïl 바위 발톱·모모 조약돌 덧신·도토 호두. 다른 캐릭터는 마을에서(`story::GIFTS`).
pub fn kongi_returns(w: &World, at: Vec2) -> Cutscene {
    use crate::equipment::Character;
    let (gift_line, gift): (Tr, usize) = match w.character {
        Character::Mole => (|s| s.kongi_b4, crate::equipment::STONE_CLAW),
        Character::Momo => (|s| s.kongi_b4_momo, crate::equipment::PEBBLE),
        Character::Doto => (|s| s.kongi_b4_doto, crate::equipment::WALNUT),
        // 콩이 런에는 콩이 싸움이 없다(0372, 같은 인물이 보스·플레이어로 동시에 나오지 않게) — 닿지 않는 줄.
        Character::Kongi => (|s| s.kongi_b4, crate::equipment::STONE_CLAW),
    };
    let mut kongi = kongi_actor(at);
    kongi.visible = false;
    kongi.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let actors = vec![nail_actor(w), kongi];
    let side = if at.x >= w.player.pos.x { 22.0 } else { -22.0 };
    let near = w.player.pos + vec2(side, 0.0);
    let away = (at - w.player.pos).normalize_or(vec2(0.0, -1.0));
    let mut steps = unbind_steps(at, 1, false);
    steps.extend([
        say(1, Face::Normal, |s| s.kongi_b1),
        Step::Move {
            actor: 1,
            to: near,
            speed: 35.0,
        },
        Step::Face {
            actor: 1,
            dir: vec2(-side, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(side, 0.0),
        },
        say(0, Face::Worried, |s| s.kongi_b2),
    ]);
    // 깊은 곳의 문(0085): 콩이가 지키던 문, 틈으로 빛이 샌다. 그림 위에서 내레이션 + 콩이의 말, 그리고 돌아온다.
    steps.extend(cut_to(Some(Illust::KongiDoor)));
    steps.extend([
        Step::Narrate(|s| s.kongi_door),
        say(1, Face::Normal, |s| s.kongi_b3),
        say(1, Face::Normal, gift_line),
    ]);
    steps.extend(cut_to(None));
    steps.extend([
        Step::Give(gift),
        say(0, Face::Happy, |s| s.kongi_b5),
        say(1, Face::Happy, |s| s.kongi_b6),
        Step::Move {
            actor: 1,
            to: near + away * 150.0,
            speed: 90.0,
        },
        Step::Hide { actor: 1 },
    ]);
    Cutscene::new(actors, steps)
}

/// 수수 배우(초상화 칸 33~34). 쉼터의 월드 그림이 서 있으니 배우는 말만 한다.
fn susu_actor(pos: Vec2) -> Actor {
    Actor {
        portrait: Some(Portrait::SUSU),
        pos,
        ..story_actor(i18n::s().name_susu, Color::new(0.52, 0.38, 0.28, 1.0))
    }
}

/// 수수를 처음 만났다(0053): 같은 "파는 손"을 알아보고 새싹 발톱을 만들어 준다(획득 창).
pub fn susu_meet(w: &World) -> Cutscene {
    let actors = vec![nail_actor(w), susu_actor(w.player.pos)];
    let steps = vec![
        say(1, Face::Happy, |s| s.susu_1),
        say(0, Face::Normal, |s| s.susu_2),
        say(1, Face::Normal, |s| s.susu_3),
        say(1, Face::Happy, |s| s.susu_4),
        Step::Give(crate::equipment::SPROUT_CLAW),
        say(0, Face::Happy, |s| s.susu_5),
    ];
    Cutscene::new(actors, steps)
}

/// 도토의 색(초상화를 못 읽었을 때 이름표 옆 네모).
const DOTO_FUR: Color = Color::new(0.70, 0.42, 0.28, 1.0);

/// 돌아온 도토 배우(월드 그림 = 맑은 눈, 초상화 칸 31~32).
fn doto_actor(pos: Vec2) -> Actor {
    Actor {
        sprite: Some(Sprite::Critter(crate::art::DOTO_BACK_ROW)),
        portrait: Some(Portrait::DOTO),
        pos,
        ..story_actor(i18n::s().name_doto, DOTO_FUR)
    }
}

/// 돌아온 모모의 색(초상화를 못 읽었을 때 이름표 옆 네모).
const MOMO_PETAL: Color = Color::new(0.80, 0.62, 0.66, 1.0);

/// 돌아온 모모 배우(월드 그림 = 꽃 핀 모습, 초상화 칸 12~14).
fn momo_actor() -> Actor {
    Actor {
        sprite: Some(Sprite::Critter(crate::art::MOMO_BLOOM_ROW)),
        portrait: Some(Portrait::MOMO),
        ..story_actor(i18n::s().name_momo, MOMO_PETAL)
    }
}

/// 누룩 할매 배우(초상화 칸 15~16).
fn halmae_actor() -> Actor {
    Actor {
        portrait: Some(Portrait::HALMAE),
        ..story_actor(i18n::s().name_halmae, Color::new(0.86, 0.84, 0.92, 1.0))
    }
}

/// 물든 모모 배우: 이름은 아직 "???"(이름은 돌아올 때 스스로 말한다, 0027).
fn momo_tainted_actor(pos: Vec2) -> Actor {
    Actor {
        name: "???",
        sprite: Some(Sprite::Critter(crate::art::MOMO_ROW)),
        color: Color::new(0.45, 0.35, 0.50, 1.0),
        portrait: Some(Portrait::MOMO_TAINTED),
        pos,
        facing: vec2(-1.0, 0.0),
        visible: false,
    }
}

/// 여러 이웃이 번갈아 말하는 짧은 대화(쉼터·보스 장면). 배우 순서 = `Speaker` 순서.
pub fn talk(w: &World, lines: &[(Speaker, Tr, Face)]) -> Cutscene {
    // 배우 0은 늘 플레이어, 나머지는 말하는 차례대로. 고정 순서 표였을 때 표에 없던 토끼풀(0165)의 말이 플레이어 이름으로 나왔다(0249).
    let mut order = vec![Speaker::Nail];
    for (who, _, _) in lines {
        if !order.contains(who) {
            order.push(*who);
        }
    }
    let actors = order.iter().map(|s| speaker_actor(w, *s)).collect();
    let steps = lines
        .iter()
        .map(|(who, text, face)| {
            say(
                order.iter().position(|s| s == who).unwrap_or(0),
                *face,
                *text,
            )
        })
        .collect();
    Cutscene::new(actors, steps)
}

/// 이웃 등불 이야기(0304): 이름 카드(이웃 이름 · 장면 제목) 뒤에 이웃의 말. 등불을 건넬 때와 앨범에서 다시 볼 때가 같이 쓴다.
pub fn lamp_scene(
    w: &World,
    name: &'static str,
    title: Tr,
    lines: &[(Speaker, Tr, Face)],
) -> Cutscene {
    let mut c = talk(w, lines);
    c.steps.insert(
        0,
        Step::Card {
            name,
            sub: title,
            secs: 2.0,
        },
    );
    c
}

/// 이웃의 말 + 무기 하나(획득 창, 0246: 콩이가 모모에게 조약돌 덧신, 수수가 도토에게 호두).
pub fn talk_give(w: &World, lines: &[(Speaker, Tr, Face)], weapon: usize) -> Cutscene {
    let mut c = talk(w, lines);
    c.steps.push(Step::Give(weapon));
    c
}

/// 물든 것의 등장(0163): 음악이 끊기고 어둠이 Naïl 둘레만 남긴 채 내려앉는다 → 빛·카메라가 `at`으로 →
/// 보라 울림으로 일어선다 → '???' 카드(도감 이름) → 말 → 빛·카메라가 돌아오고 보스 곡.
/// 모모의 두 번째 만남과 같은 길이(짧은 판). 배우 0 = Naïl, 1 = 물든 것(월드의 적을 그대로 그린다).
fn tainted_meet_steps(w: &World, at: Vec2, sub: Tr, lines: Vec<Step>) -> Vec<Step> {
    let mut steps = vec![
        Step::Hush(true),
        Step::Gloom {
            to: 0.88,
            actor: 0,
            radius: 64.0,
            secs: 0.5,
        },
        Step::Wait(0.2),
        Step::Face {
            actor: 0,
            dir: at - w.player.pos,
        },
        Step::Pan {
            to: Some(at),
            secs: 0.9,
        },
        // 빛이 Naïl에서 물든 것으로 건너간다(0190, 한 번에 뛰지 않고).
        Step::Gloom {
            to: 0.88,
            actor: 1,
            radius: 58.0,
            secs: 0.9,
        },
        Step::Cue { cue: Cue::Rise, at },
        Step::Shake(crate::tuning::CUT_SHAKE),
        Step::Wait(0.6),
        Step::Card {
            name: "???",
            sub,
            secs: 3.0,
        },
    ];
    steps.extend(lines);
    steps.extend([
        Step::Pan {
            to: None,
            secs: 0.7,
        },
        Step::Gloom {
            to: 0.0,
            actor: 1,
            radius: 58.0,
            secs: 0.6,
        },
        Step::Hush(false),
    ]);
    steps
}

/// 물든 것의 배우: 말풍선·초상화만, 자리는 `at`(어둠의 빛이 거기 선다). 그림은 월드의 적.
fn tainted_actor(w: &World, who: Speaker, at: Vec2) -> Actor {
    let mut a = speaker_actor(w, who);
    a.pos = at;
    a.visible = false;
    a.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    a
}

/// 공터에 들어섰다: 대장이 깨어나 길을 막는다(등장 연출 0163).
pub fn boss_intro(w: &World) -> Cutscene {
    let at = w
        .enemies
        .iter()
        .find(|e| e.kind == crate::enemy::Kind::Chief)
        .map(|e| e.pos)
        .unwrap_or(w.player.pos + vec2(0.0, -40.0));
    let actors = vec![nail_actor(w), tainted_actor(w, Speaker::Chief, at)];
    let lines = vec![
        say(1, Face::Normal, |s| s.chief_intro_1),
        say(0, Face::Determined, |s| s.chief_intro_2),
    ];
    Cutscene::new(actors, tainted_meet_steps(w, at, |s| s.mob_chief, lines))
}

/// 대장을 이겼다: 보리로 돌아와 고맙다 하고, 굴 입구로 먼저 내려간다.
pub fn boss_beaten(w: &World, at: Vec2, entrance: Vec2) -> Cutscene {
    let mut actors: Vec<Actor> = [Speaker::Nail, Speaker::Bori]
        .iter()
        .map(|s| speaker_actor(w, *s))
        .collect();
    actors[1].sprite = Some(Sprite::Bori);
    actors[1].pos = at;
    actors[1].visible = false;
    actors[1].facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    // 보리가 Naïl 곁으로 걸어온다(카메라는 Naïl을 따르니, 멀리 쓰러지면 대화창 뒤에 가려진다).
    let side = if at.x >= w.player.pos.x { 26.0 } else { -26.0 };
    let near = w.player.pos + vec2(side, 0.0);
    // 쓰러진 자리에서 실이 풀린다(월드 이펙트, 0159) → 일러스트(0039) → 월드로 돌아와 보리가 걸어온다.
    let mut steps = unbind_steps(at, 1, false);
    steps.extend(cut_to(Some(Illust::BoriFreed)));
    steps.extend([Step::Narrate(|s| s.bori_free)]);
    steps.extend(cut_to(None));
    steps.extend([
        Step::Move {
            actor: 1,
            to: near,
            speed: 45.0,
        },
        Step::Face {
            actor: 1,
            dir: vec2(-side, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(side, 0.0),
        },
        say(1, Face::Normal, |s| s.chief_beaten_1),
        say(0, Face::Worried, |s| s.chief_beaten_2),
        say(1, Face::Happy, |s| s.chief_beaten_3),
        say(1, Face::Normal, |s| s.chief_beaten_4),
        Step::Move {
            actor: 1,
            to: entrance,
            speed: 50.0,
        },
        Step::Hide { actor: 1 },
        say(0, Face::Determined, |s| s.chief_beaten_5),
    ]);
    Cutscene::new(actors, steps)
}

/// 길의 주인을 만나는 장면(0170 R12, 표는 `bosses.rs`): 주인마다 하나. 새 보스는 여기 가지 하나.
pub fn keeper_meet(kind: crate::enemy::Kind, w: &World) -> Cutscene {
    use crate::enemy::Kind;
    match kind {
        Kind::Momo => momo_meet(w, w.story.momo_wins().saturating_add(1), w.adv.boss_last),
        Kind::Doto => doto_meet(w),
        Kind::Kongi => kongi_meet(w),
        Kind::Clover => clover_meet(w),
        Kind::Mumu => mumu_meet(w),
        other => unreachable!("길의 주인이 아니다: {other:?}"),
    }
}

/// 길의 주인을 이긴 뒤의 장면: 모모는 돌아오거나(세 번째) 달아나고, 나머지는 돌아온다.
pub fn keeper_beaten(kind: crate::enemy::Kind, w: &World, r: crate::world::BossBeaten) -> Cutscene {
    use crate::enemy::Kind;
    let at = w.adv.boss_last;
    match kind {
        Kind::Momo if r.back => momo_returns(w, at),
        Kind::Momo => momo_flee(w, at, r.wins as u32),
        Kind::Doto => doto_returns(w, at),
        Kind::Kongi => kongi_returns(w, at),
        Kind::Clover => clover_returns(w, at),
        Kind::Mumu => mumu_freed(w, at),
        other => unreachable!("길의 주인이 아니다: {other:?}"),
    }
}

#[cfg(test)]
mod keeper_tests {
    use super::*;

    /// 대사 검수(0264): 모모·도토로 갈 수 있는 이야기 장면을 다 만들어, 플레이어 배우(0)가 나일 이름을 대거나 발톱을
    /// 말하지 않고, 누구도 눈앞의 아이를 "두더지"라 부르지 않는지 본다(한국어 표). 나일로는 원래 줄 그대로.
    #[test]
    fn story_scenes_speak_as_and_to_the_current_character() {
        use crate::enemy::Kind;
        use crate::equipment::Character;
        use crate::world::BossBeaten;
        let ko = &crate::i18n::KO;
        let lines_of = |c: &Cutscene| -> Vec<(usize, &'static str)> {
            c.steps
                .iter()
                .filter_map(|s| match s {
                    Step::Say { actor, text, .. } => Some((*actor, text(ko))),
                    _ => None,
                })
                .collect()
        };
        let scenes = |w: &World, ch: Character| -> Vec<(String, Cutscene)> {
            let won = |back| BossBeaten { wins: 3, back };
            let mut v = vec![
                ("kongi_meet".into(), keeper_meet(Kind::Kongi, w)),
                (
                    "kongi_back".into(),
                    keeper_beaten(Kind::Kongi, w, won(true)),
                ),
                ("mumu_meet".into(), keeper_meet(Kind::Mumu, w)),
                ("mumu_freed".into(), keeper_beaten(Kind::Mumu, w, won(true))),
                ("clover_meet".into(), keeper_meet(Kind::Clover, w)),
                (
                    "clover_back".into(),
                    keeper_beaten(Kind::Clover, w, won(true)),
                ),
                ("halmae".into(), halmae_meet(w, false)),
                ("halmae_again".into(), halmae_meet(w, true)),
                ("camp1".into(), camp_arrive(w, 1)),
                ("camp2".into(), camp_arrive(w, 2)),
            ];
            // 모모 런에는 모모 보스가 없고(0056), 도토 런에는 도토 보스가 없다(0201).
            if ch != Character::Momo {
                for level in 1..=3 {
                    v.push((
                        format!("momo_meet{level}"),
                        momo_meet(w, level, w.player.pos),
                    ));
                }
                v.push(("momo_flee".into(), momo_flee(w, w.player.pos, 1)));
                v.push(("momo_back".into(), keeper_beaten(Kind::Momo, w, won(true))));
            }
            if ch != Character::Doto {
                v.push(("doto_meet".into(), keeper_meet(Kind::Doto, w)));
                v.push(("doto_back".into(), keeper_beaten(Kind::Doto, w, won(true))));
            }
            // 약속이 이뤄진 뒤의 끝(0270).
            match ch {
                Character::Momo => {
                    v.push(("momo_end".into(), ending_momo(w, false)));
                    v.push(("momo_end_done".into(), ending_momo(w, true)));
                }
                Character::Doto => {
                    v.push(("doto_end".into(), ending_doto(w, false)));
                    v.push(("doto_end_done".into(), ending_doto(w, true)));
                }
                Character::Kongi => {
                    v.push(("kongi_end".into(), ending_kongi(w, false)));
                    v.push(("kongi_end_done".into(), ending_kongi(w, true)));
                }
                _ => {}
            }
            v
        };
        for ch in [Character::Momo, Character::Doto, Character::Kongi] {
            let mut w = World::new();
            w.character = ch;
            w.player.kit = ch;
            for (name, c) in scenes(&w, ch) {
                // 콩이 런에는 콩이와의 싸움이 없다(0372).
                if ch == Character::Kongi && name.starts_with("kongi_") && !name.contains("end") {
                    continue;
                }
                for (actor, text) in lines_of(&c) {
                    assert!(!text.contains("두더지"), "{ch:?} {name}: {text}");
                    if actor == 0 {
                        assert!(
                            !text.contains("나일이야") && !text.contains("발톱"),
                            "{ch:?} {name}: 플레이어가 나일의 말을 한다: {text}"
                        );
                    }
                }
            }
        }
        // 도토로 모모를 만나면 첫 만남의 "돌아가라고 했잖아"(오프닝에서 나일이 들은 말)는 없고, 답은 도토의 말.
        let mut w = World::new();
        w.character = Character::Doto;
        let first = lines_of(&momo_meet(&w, 1, w.player.pos));
        assert_eq!(first[0].1, ko.momo_meet_1_doto);
        assert_eq!(first[1].1, ko.momo_meet_1b_doto);
        let back = lines_of(&keeper_beaten(
            Kind::Momo,
            &w,
            BossBeaten {
                wins: 3,
                back: true,
            },
        ));
        assert!(back.iter().any(|(a, t)| *a == 0 && *t == ko.momo_r3_doto));
        // 나일로는 원래 줄.
        let w = World::new();
        let first = lines_of(&momo_meet(&w, 1, w.player.pos));
        assert_eq!((first[0].1, first[1].1), (ko.momo_meet_1, ko.momo_meet_1b));
        let back = lines_of(&keeper_beaten(
            Kind::Momo,
            &w,
            BossBeaten {
                wins: 3,
                back: true,
            },
        ));
        assert!(back.iter().any(|(a, t)| *a == 0 && *t == ko.momo_r3));
        let clover = lines_of(&keeper_beaten(
            Kind::Clover,
            &w,
            BossBeaten {
                wins: 1,
                back: true,
            },
        ));
        assert!(clover.iter().any(|(_, t)| *t == ko.clover_b3));
    }

    /// 콩이의 선물은 이긴 캐릭터 본인의 무기(0265): 바위 발톱·조약돌 덧신·호두. 예전엔 누가 이겨도 Naïl의 바위 발톱이었다.
    #[test]
    fn kongi_gives_the_winner_their_own_weapon() {
        use crate::enemy::Kind;
        use crate::equipment::WEAPONS;
        use crate::world::BossBeaten;
        // 콩이 런에는 콩이와의 싸움이 없다(0372).
        for d in crate::characters::ALL
            .iter()
            .filter(|d| d.id != crate::equipment::Character::Kongi)
        {
            let mut w = World::new();
            w.character = d.id;
            w.player.kit = d.id;
            let c = keeper_beaten(
                Kind::Kongi,
                &w,
                BossBeaten {
                    wins: 1,
                    back: true,
                },
            );
            let given: Vec<usize> = c
                .steps
                .iter()
                .filter_map(|s| match s {
                    Step::Give(i) => Some(*i),
                    _ => None,
                })
                .collect();
            assert_eq!(given.len(), 1, "{:?}", d.id);
            assert_eq!(WEAPONS[given[0]].kind, d.weapon_kind, "{:?}", d.id);
        }
    }

    /// 보리의 등장(0190): 빛은 한 번에 뛰지 않고 Naïl에서 보리로 건너간다 — 가운데쯤엔 둘 사이에 있다.
    #[test]
    fn the_light_slides_from_nail_to_bori() {
        let mut w = World::new();
        let mut c = boss_intro(&w);
        let from = w.player.pos;
        let bori = c.actors[1].pos;
        let gap = (bori - from).length();
        assert!(gap > 20.0, "시험이 되려면 둘이 떨어져 있어야 한다: {gap}");
        let go = Actions::default();
        let mut seen_between = false;
        for _ in 0..600 {
            c.update(&go, 1.0 / 60.0, &mut w);
            let g = w.juice.gloom;
            let (d0, d1) = ((g.at - from).length(), (g.at - bori).length());
            if g.amount > 0.5 && d0 > gap * 0.25 && d1 > gap * 0.25 {
                seen_between = true;
            }
            if d1 < 1.0 {
                break;
            }
        }
        assert!(seen_between, "빛이 둘 사이를 지나간다");
        assert!((w.juice.gloom.at - bori).length() < 1.0, "끝에는 보리에게");
    }

    /// 놓아준 뒤(0270): 깊은 곳의 할매는 "남은 실" — 첫 장면만 바뀌고, 캐릭터마다 제 말. 이미 본 엔딩은 짧다.
    #[test]
    fn after_release_the_deep_meeting_and_repeat_endings_change() {
        use crate::equipment::Character;
        let ko = &crate::i18n::KO;
        let says = |c: &Cutscene| -> Vec<&'static str> {
            c.steps
                .iter()
                .filter_map(|s| match s {
                    Step::Say { text, .. } | Step::Narrate(text) => Some(text(ko)),
                    _ => None,
                })
                .collect()
        };
        let mut w = World::new();
        let first = says(&halmae_meet(&w, false));
        assert!(first.contains(&ko.half_2) && !first.contains(&ko.half_2_again));
        let again = says(&halmae_meet(&w, true));
        assert!(again.contains(&ko.half_1_again) && again.contains(&ko.half_2_again));
        assert!(
            again.contains(&ko.deep_1_again) && again.contains(&ko.deep_goal),
            "할 일 안내는 남는다"
        );
        w.character = Character::Momo;
        assert!(says(&halmae_meet(&w, true)).contains(&ko.deep_1_again_momo));
        let long = says(&ending_true(&w)).len();
        let short = says(&ending_true_again(&w)).len();
        assert!(short < long && short == 2);
        assert_eq!(says(&ending_half_again(&w)), vec![ko.rep_half]);
        assert!(says(&ending_momo(&w, true)).contains(&ko.mend_3_done));
        assert!(says(&ending_doto(&w, true)).contains(&ko.dend_4_done));
    }

    /// 보스 표(bosses.rs)의 주인마다 만남·이긴 뒤 장면이 있다(표에 줄을 더하고 가지를 빼먹으면 여기서 터진다).
    #[test]
    fn every_keeper_has_its_scenes() {
        let mut w = World::camp_start(1);
        w.adv.boss_last = w.player.pos;
        for b in &crate::bosses::ALL {
            let _ = keeper_meet(b.kind, &w);
            for back in [false, true] {
                let _ = keeper_beaten(b.kind, &w, crate::world::BossBeaten { wins: 1, back });
            }
        }
    }
}

/// 첫 길 끝 방에 모모가 있다(0046). 만날 때마다 말이 조금씩 무너진다: 막기 → 사라진 가족 → 걱정.
/// 등장(0159): 음악이 끊기고 어둠이 Naïl 둘레만 남긴 채 내려앉는다 → 빛이 천천히 모모 쪽으로 옮겨 가며
/// 시든 꽃잎이 흩날리고 모모가 일어선다(땅 울림) → '???' 카드 → 말 → 빛과 카메라가 돌아오고 보스 곡.
/// `at`은 모모가 선 자리(월드의 적을 그대로 그린다, 배우는 안 보인다).
pub fn momo_meet(w: &World, level: u8, at: Vec2) -> Cutscene {
    // 도토로 내려가도 모모가 아직 안 돌아왔으면 첫 길 끝에서 만난다(모모 런만 모모 보스가 없다, 0056). 답은 도토의 말로,
    // 첫 만남의 "또 너야. 돌아가라고 했잖아."는 오프닝에서 그 말을 들은 나일에게만(0264). 이긴 수는 기록 하나라 둘째·셋째
    // 만남의 모모 말(아래엔 아무도 없어·그 목소리가 데려갈 거야)은 누구에게나 그대로.
    // 콩이(0372)도 도토처럼 첫 만남은 제 말로 — 모모는 깊은 문의 문지기를 알아본다.
    let lines: [(Tr, Tr); 3] = match w.character {
        crate::equipment::Character::Doto => [
            (|s| s.momo_meet_1_doto, |s| s.momo_meet_1b_doto),
            (|s| s.momo_meet_2, |s| s.momo_meet_2b_doto),
            (|s| s.momo_meet_3, |s| s.momo_meet_3b_doto),
        ],
        crate::equipment::Character::Kongi => [
            (|s| s.momo_meet_1_kongi, |s| s.momo_meet_1b_kongi),
            (|s| s.momo_meet_2, |s| s.momo_meet_2b_kongi),
            (|s| s.momo_meet_3, |s| s.momo_meet_3b_kongi),
        ],
        _ => [
            (|s| s.momo_meet_1, |s| s.momo_meet_1b),
            (|s| s.momo_meet_2, |s| s.momo_meet_2b),
            (|s| s.momo_meet_3, |s| s.momo_meet_3b),
        ],
    };
    let (momo, nail) = lines[(level.max(1) as usize - 1).min(2)];
    let face = if level >= 3 {
        Face::Worried
    } else {
        Face::Normal
    };
    let mut m = momo_tainted_actor(at);
    m.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let actors = vec![nail_actor(w), m];
    let first = level <= 1;
    let mut steps = vec![
        Step::Hush(true),
        Step::Gloom {
            to: 0.88,
            actor: 0,
            radius: 64.0,
            secs: if first { 0.9 } else { 0.5 },
        },
        Step::Wait(if first { 0.5 } else { 0.2 }),
        Step::Face {
            actor: 0,
            dir: at - w.player.pos,
        },
        Step::Pan {
            to: Some(at),
            secs: if first { 1.6 } else { 0.9 },
        },
        Step::Gloom {
            to: 0.88,
            actor: 1,
            radius: 58.0,
            secs: if first { 1.2 } else { 0.6 },
        },
        Step::Cue {
            cue: Cue::Petals(false),
            at,
        },
        Step::Wait(0.5),
        Step::Cue { cue: Cue::Rise, at },
        Step::Shake(crate::tuning::CUT_SHAKE),
        Step::Wait(0.6),
        Step::Card {
            name: "???",
            sub: |s| s.mob_momo,
            secs: 3.0,
        },
        say(1, face, momo),
        say(0, Face::Determined, nail),
        Step::Pan {
            to: None,
            secs: 0.7,
        },
        Step::Gloom {
            to: 0.0,
            actor: 1,
            radius: 58.0,
            secs: 0.6,
        },
        Step::Hush(false),
    ];
    if !first {
        // 다시 만날 때는 짧게: 꽃잎 없이 일어서고, 카드도 짧게.
        steps.retain(|s| {
            !matches!(
                s,
                Step::Cue {
                    cue: Cue::Petals(_),
                    ..
                }
            )
        });
    }
    Cutscene::new(actors, steps)
}

/// 돌아오는 이웃의 첫 스텝(0159): 쓰러진 자리에서 실이 풀리고(흰 고리·반짝임), 잠시 뒤 제 모습으로 나타난다.
/// `actor`가 0이면 배우를 내보이지 않는다(일러스트로 이어지는 모모). `bloom`이면 분홍 꽃잎도.
fn unbind_steps(at: Vec2, actor: usize, bloom: bool) -> Vec<Step> {
    let mut v = vec![
        Step::Wait(0.5),
        Step::Cue {
            cue: Cue::Unbind,
            at,
        },
        Step::Shake(crate::tuning::CUT_SHAKE_SMALL),
        Step::Wait(0.7),
    ];
    if bloom {
        v.push(Step::Cue {
            cue: Cue::Petals(true),
            at,
        });
    }
    if actor > 0 {
        v.push(Step::Show { actor, at });
        v.push(Step::Cue {
            cue: Cue::Sparkle,
            at,
        });
    }
    v.push(Step::Wait(if bloom { 0.9 } else { 0.5 }));
    v
}

/// 모모를 이겼다(첫 번째·두 번째): 한마디 하고 굴 속으로 달아난다. 마을 빈 자리의 꽃잎이 하나 물든다.
pub fn momo_flee(w: &World, at: Vec2, wins: u32) -> Cutscene {
    let mut momo = momo_tainted_actor(at);
    momo.visible = true;
    momo.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let actors = vec![nail_actor(w), momo];
    let line: Tr = if wins <= 1 {
        |s| s.momo_flee_1
    } else {
        |s| s.momo_flee_2
    };
    // 플레이어 반대쪽으로 뛰어 사라진다.
    let away = (at - w.player.pos).normalize_or(vec2(0.0, -1.0));
    // 달아나기(0163): 시든 꽃잎이 흩날리며 뛰어가고, 굴 속으로 파고들어 사라진다.
    let hole = at + away * 140.0;
    let steps = vec![
        Step::Wait(0.5),
        say(1, Face::Worried, line),
        Step::Cue {
            cue: Cue::Petals(false),
            at,
        },
        Step::Shake(crate::tuning::CUT_SHAKE_SMALL),
        Step::Move {
            actor: 1,
            to: hole,
            speed: 170.0,
        },
        Step::Cue {
            cue: Cue::Vanish,
            at: hole,
        },
        Step::Hide { actor: 1 },
        Step::Wait(0.4),
        say(0, Face::Worried, |s| s.momo_flee_wait),
        Step::Narrate(|s| s.momo_petal),
    ];
    Cutscene::new(actors, steps)
}

/// 둘째 길 끝 방에 도토가 있다(0052): 묻은 것을 지키려 길을 막는다.
pub fn doto_meet(w: &World) -> Cutscene {
    let at = w.adv.boss_last;
    let actors = vec![nail_actor(w), tainted_actor(w, Speaker::DotoTainted, at)];
    let lines = vec![
        say(1, Face::Normal, |s| s.doto_meet_1),
        say(0, Face::Determined, |s| s.doto_meet_1b),
    ];
    Cutscene::new(actors, tainted_meet_steps(w, at, |s| s.mob_doto, lines))
}

/// 도토를 이겼다(0052): 맑은 눈으로 돌아와 이름을 말하고, 오래전 가장 깊은 곳에 묻은 씨앗을 기억해 낸다(참 엔딩 조건).
/// 그리고 먼저 마을로 간다.
pub fn doto_returns(w: &World, at: Vec2) -> Cutscene {
    let mut doto = doto_actor(at);
    doto.visible = false;
    doto.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
    let actors = vec![nail_actor(w), doto];
    let side = if at.x >= w.player.pos.x { 22.0 } else { -22.0 };
    let near = w.player.pos + vec2(side, 0.0);
    let away = (at - w.player.pos).normalize_or(vec2(0.0, -1.0));
    let mut steps = unbind_steps(at, 1, false);
    steps.extend([
        say(1, Face::Normal, |s| s.doto_b1),
        Step::Move {
            actor: 1,
            to: near,
            speed: 45.0,
        },
        Step::Face {
            actor: 1,
            dir: vec2(-side, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(side, 0.0),
        },
        say(0, Face::Worried, |s| s.doto_b2),
        say(1, Face::Happy, |s| s.doto_b3),
    ]);
    // 기억 속 장면(0053): 오래전 흰 실 곁에 씨앗을 묻던 날. 그림 위에서 말하고, 내레이션으로 맺는다.
    steps.extend(cut_to(Some(Illust::DotoMemory)));
    steps.extend([
        say(1, Face::Normal, |s| s.doto_b4),
        Step::Narrate(|s| s.doto_memory),
    ]);
    steps.extend(cut_to(None));
    steps.extend([
        say(0, Face::Determined, |s| s.doto_b5),
        say(1, Face::Happy, |s| s.doto_b6),
        Step::Move {
            actor: 1,
            to: near + away * 150.0,
            speed: 120.0,
        },
        Step::Hide { actor: 1 },
    ]);
    Cutscene::new(actors, steps)
}

/// 쉼터에 닿았다. 첫 쉼터는 포포·보리가 쉼터를 알려 주고, 그 뒤로는 보리 한마디.
pub fn camp_arrive(w: &World, stage: u32) -> Cutscene {
    if stage <= 1 {
        talk(
            w,
            &[
                (Speaker::Popo, |s| s.camp_1, Face::Happy),
                (Speaker::Popo, |s| s.camp_2, Face::Normal),
                (Speaker::Bori, |s| s.camp_3, Face::Normal),
            ],
        )
    } else {
        talk(w, &[(Speaker::Bori, |s| s.camp_again, Face::Happy)])
    }
}

// ---- 스크립트 ---------------------------------------------------------------

/// 오프닝: Naïl이 첫 방에 들어서고, 물든 이웃(모모, 아직 이름 모름)이 길을 막는다.
pub fn opening(w: &World) -> Cutscene {
    let neighbor = Color::new(0.45, 0.35, 0.50, 1.0);
    let mut nail = nail_actor(w);
    nail.facing = vec2(1.0, 0.0);
    let actors = vec![
        nail,
        Actor {
            name: "???",
            sprite: Some(Sprite::Critter(crate::art::MOMO_ROW)),
            color: neighbor,
            portrait: Some(Portrait::MOMO_TAINTED),
            pos: vec2(280.0, 90.0),
            facing: vec2(-1.0, 0.0),
            visible: false,
        },
        popo_actor(vec2(150.0, 150.0), false),
        Actor {
            portrait: Some(Portrait::MOM),
            ..story_actor(i18n::s().name_mom, Color::new(0.48, 0.34, 0.30, 1.0))
        },
    ];
    let mut steps = vec![
        // 일러스트(0037·0039): 시드는 큰 나무 → 땅속의 보라 실 → 어미가 Naïl을 굴 밖으로.
        Step::Illust(Some(Illust::GreatTree)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.op_n1),
        Step::Narrate(|s| s.op_n2),
    ];
    steps.extend(cut_to(Some(Illust::MotherBurrow)));
    steps.extend([
        Step::Narrate(|s| s.op_n3),
        say(3, Face::Normal, |s| s.op_mom_1),
        say(0, Face::Determined, |s| s.op_mom_2),
    ]);
    steps.extend(cut_to(None));
    steps.extend([
        Step::Move {
            actor: 0,
            to: vec2(110.0, 90.0),
            speed: 60.0,
        },
        Step::Wait(0.3),
        say(0, Face::Worried, |s| s.op_1),
        // 건너뛰기는 여기서 멈춘다: 일러스트·내레이션을 넘겨도 모모의 등장은 본다(한 번 더 건너뛰면 그것도 넘긴다).
        Step::Checkpoint,
        // 모모의 첫 등장(0159 → 0164, 사장 "아직도 임팩트 없지? 궁금해하는 게 없나"): 음악이 끊기고 시든 꽃잎이
        // 날아들며 대낮에 어둠이 Naïl 둘레만 남긴다. 어둠 속에 보라 눈빛 두 점 → 모모가 걸어 나와 빛 가장자리에 선다
        // → '???' 카드 → 순간에 덮쳐 한 방(피해 없음, Naïl이 밀려난다) → 스스로 멈춘다("…아니야.") → Naïl을
        // 다른 누군가로 착각하고 이상한 한마디만 남긴다 → 보라 울림·꽃잎과 함께 사라지고 자리에 시든 꽃잎 하나 →
        // 1초의 침묵 → 어둠이 걷힌다 → Naïl "지금… 뭐라고 한 거지?" → 포포가 뛰어오다 굳는다.
        Step::Hush(true),
        Step::Cue {
            cue: Cue::Petals(false),
            at: vec2(230.0, 80.0),
        },
        Step::Wait(0.5),
        Step::Shake(crate::tuning::CUT_SHAKE_SMALL),
        Step::Gloom {
            to: 0.8,
            actor: 0,
            radius: 84.0,
            secs: 1.0,
        },
        Step::Wait(0.3),
        Step::Cue {
            cue: Cue::Eyes,
            at: vec2(262.0, 90.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(1.0, 0.0),
        },
        Step::Wait(1.2),
        Step::Show {
            actor: 1,
            at: vec2(290.0, 90.0),
        },
        Step::Move {
            actor: 1,
            to: vec2(188.0, 90.0),
            speed: 40.0,
        },
        Step::Cue {
            cue: Cue::Rise,
            at: vec2(188.0, 90.0),
        },
        Step::Wait(0.5),
        Step::Card {
            name: "???",
            sub: |s| s.mob_momo,
            secs: 3.0,
        },
        Step::Wait(1.0),
        // 덮친다: 한 번에 Naïl 앞까지, Naïl은 밀려난다.
        Step::Move {
            actor: 1,
            to: vec2(128.0, 90.0),
            speed: 320.0,
        },
        Step::Cue {
            cue: Cue::Rise,
            at: vec2(118.0, 90.0),
        },
        Step::Shake(crate::tuning::CUT_SHAKE_BIG),
        Step::Move {
            actor: 0,
            to: vec2(92.0, 90.0),
            speed: 220.0,
        },
        Step::Wait(0.6),
        say(1, Face::Worried, |s| s.op_stop),
        say(1, Face::Normal, |s| s.op_2),
        say(1, Face::Worried, |s| s.op_3),
        Step::Cue {
            cue: Cue::Rise,
            at: vec2(128.0, 90.0),
        },
        Step::Cue {
            cue: Cue::Petals(false),
            at: vec2(128.0, 90.0),
        },
        Step::Shake(crate::tuning::CUT_SHAKE_HUGE),
        Step::Hide { actor: 1 },
        Step::Cue {
            cue: Cue::Leave,
            at: vec2(136.0, 96.0),
        },
        // 하나 더, 보리 공터 앞 길에(0190): 걸어 내려가다 밟으면 "이 길로 갔다".
        Step::Cue {
            cue: Cue::Trail,
            at: crate::field::petal_road(),
        },
        // 침묵: 꽃잎만 떨어진다.
        Step::Wait(1.0),
        Step::Gloom {
            to: 0.0,
            actor: 0,
            radius: 84.0,
            secs: 0.9,
        },
        say(0, Face::Worried, |s| s.op_4),
        Step::Wait(0.4),
        Step::Hush(false),
        // 라쿤 포포가 뛰어오다 모모가 선 자리를 보고 굳는다 → 그다음에야 안내.
        Step::Show {
            actor: 2,
            at: vec2(150.0, 150.0),
        },
        Step::Move {
            actor: 2,
            to: vec2(120.0, 104.0),
            speed: 70.0,
        },
        Step::Face {
            actor: 2,
            dir: vec2(1.0, 0.0),
        },
        Step::Wait(0.5),
        say(2, Face::Worried, |s| s.popo_hi0),
        Step::Face {
            actor: 2,
            dir: vec2(-1.0, 0.0),
        },
        Step::Face {
            actor: 0,
            dir: vec2(1.0, 0.0),
        },
        say(2, Face::Happy, |s| s.popo_hi),
        say(2, Face::Normal, |s| s.popo_hi2),
    ]);
    Cutscene::new(actors, steps)
}

/// 장면 전환: 어두워졌다가 그림을 바꾸고(`None`이면 월드로) 밝아진다.
fn cut_to(il: Option<Illust>) -> [Step; 3] {
    [
        Step::Fade {
            to_clear: false,
            secs: 0.5,
        },
        Step::Illust(il),
        Step::Fade {
            to_clear: true,
            secs: 0.6,
        },
    ]
}

/// 월드에 그림이 없는 배우의 바탕(이름 + 색). 초상화는 부르는 쪽이 얹는다(엄마·모모·할매, 0049).
fn story_actor(name: &'static str, color: Color) -> Actor {
    Actor {
        name,
        sprite: None,
        color,
        portrait: None,
        pos: Vec2::ZERO,
        facing: vec2(1.0, 0.0),
        visible: false,
    }
}

/// 모모·엔딩 장면의 배우: 0 Naïl, 1 모모, 2 누룩 할매.
fn story_actors(w: &World) -> Vec<Actor> {
    vec![nail_actor(w), momo_actor(), halmae_actor()]
}

/// 모모가 돌아온다: 세 번째 승리 뒤(0037). 꽃이 피고 이름을 말한다. 플레이어 배우는 이번 런의 캐릭터라
/// 제 이름을 댄다 — 도토 런에서도 "나는 나일이야"라고 했다(0264).
fn momo_steps(ch: crate::equipment::Character) -> Vec<Step> {
    let me: Tr = match ch {
        crate::equipment::Character::Doto => |s| s.momo_r3_doto,
        crate::equipment::Character::Kongi => |s| s.momo_r3_kongi,
        _ => |s| s.momo_r3,
    };
    let mut v = vec![
        Step::Illust(Some(Illust::MomoBloom)),
        Step::Fade {
            to_clear: true,
            secs: 0.8,
        },
        Step::Narrate(|s| s.momo_r1),
        say(1, Face::Normal, |s| s.momo_r2),
        say(0, Face::Worried, me),
        say(1, Face::Normal, |s| s.momo_r4),
        say(1, Face::Happy, |s| s.momo_r5),
        say(0, Face::Happy, |s| s.momo_r6),
        say(1, Face::Happy, |s| s.momo_r7),
    ];
    v.extend(cut_to(None));
    v
}

/// 반쪽 엔딩: 가장 깊은 곳에 처음 닿았다. 할매는 실을 거두지만 놓지 않는다.
/// 가장 깊은 곳에 들어섰다(0162): 이름 카드 + 할매의 말. 그 뒤 실매듭 끊기(월드). 반쪽 엔딩의 첫 두 줄이 여기로 왔다.
/// 이름 카드의 부제(0269 2.1, 사장 D5): 처음엔 자리 이름("가장 깊은 곳")만 — 무엇인지는 보고 짐작한다.
/// 한 번 놓아준 뒤(`released`, 반쪽·참 엔딩)에야 "오래된 균사"로 확인된다.
pub fn halmae_meet(w: &World, released: bool) -> Cutscene {
    use crate::equipment::Character;
    let sub: Tr = if released {
        |s| s.deep_sub
    } else {
        |s| s.node_deepest
    };
    let steps = vec![
        Step::Wait(0.4),
        Step::Card {
            name: i18n::s().name_halmae,
            sub,
            secs: 3.2,
        },
    ];
    // 놓아준 뒤(0270, 사장 D6 "남은 실·기억"): 깊은 곳의 할매는 할매가 두고 간 실이다 — 첫 장면만 바뀐다.
    let (narr, halmae, own): (Tr, Tr, Tr) = if released {
        (
            |s| s.half_1_again,
            |s| s.half_2_again,
            match w.character {
                Character::Momo => |s| s.deep_1_again_momo,
                Character::Doto => |s| s.deep_1_again_doto,
                Character::Kongi => |s| s.deep_1_again_kongi,
                _ => |s| s.deep_1_again,
            },
        )
    } else {
        (|s| s.half_1, |s| s.half_2, |s| s.deep_1)
    };
    let mut steps = steps;
    steps.extend([
        Step::Narrate(narr),
        say(2, Face::Normal, halmae),
        say(0, Face::Determined, own),
        // 무엇을 칠지(사장 2026-10-29 "불명확"): 매듭 셋만 끊는다. 싸우는 동안은 매듭 위 표시(`draw_knot_mark`).
        Step::Narrate(|s| s.deep_goal),
    ]);
    Cutscene::new(story_actors(w), steps)
}

/// 실에 잠긴다(0163): 세 번 감긴 뒤. 음악이 끊기고 보라 어둠이 조여 오며 실이 휘감는다 → 한 줄 → 검게.
/// 끝나면 앱이 맡겨 둔 쉼터로 되살린다(`AfterCut::Respawn`), 되살아날 때 어둠·침묵을 걷는다.
pub fn deep_sleep(w: &World) -> Cutscene {
    let at = w.player.pos;
    let steps = vec![
        Step::Hush(true),
        Step::Gloom {
            to: 0.9,
            actor: 0,
            radius: 46.0,
            secs: 0.9,
        },
        Step::Cue { cue: Cue::Wrap, at },
        Step::Shake(crate::tuning::CUT_SHAKE),
        Step::Wait(0.5),
        Step::Gloom {
            to: 1.0,
            actor: 0,
            radius: 14.0,
            secs: 1.1,
        },
        Step::Wait(0.3),
        Step::Narrate(|s| s.deep_sleep),
        Step::Fade {
            to_clear: false,
            secs: 0.8,
        },
    ];
    Cutscene::new(vec![nail_actor(w)], steps)
}

fn half_ending_steps() -> Vec<Step> {
    vec![
        Step::Illust(Some(Illust::HalmaeDeep)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        // 첫 두 줄(장소·"왔구나")은 들어설 때 했다(`halmae_meet`, 0162).
        say(0, Face::Worried, |s| s.half_3),
        say(2, Face::Normal, |s| s.half_4),
        Step::Narrate(|s| s.half_5),
        Step::Fade {
            to_clear: false,
            secs: 1.0,
        },
    ]
}

/// 참 엔딩 + 에필로그: 씨앗을 심고, 큰 나무의 마지막 꽃, 흰 실과 새싹, 새 두더지 둔덕.
fn true_ending_steps(family: bool) -> Vec<Step> {
    let mut v = vec![
        Step::Illust(Some(Illust::HalmaeDeep)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.true_1),
    ];
    v.extend(cut_to(Some(Illust::LastBloom)));
    v.extend([
        Step::Narrate(|s| s.true_2),
        say(2, Face::Normal, |s| s.true_3),
    ]);
    v.extend(cut_to(Some(Illust::Sprout)));
    v.push(Step::Narrate(|s| s.true_4));
    v.extend(cut_to(Some(Illust::Molehill)));
    v.extend([Step::Narrate(|s| s.epi_1), Step::Narrate(|s| s.epi_2)]);
    if family {
        // 토끼풀 가족이 돌아왔으면(0165) 한 줄 더.
        v.push(Step::Narrate(|s| s.epi_clover));
    }
    v.push(Step::Fade {
        to_clear: false,
        secs: 1.5,
    });
    v
}

/// 모모가 돌아오는 장면: 세 번째 승리 뒤(0046).
pub fn momo_returns(w: &World, at: Vec2) -> Cutscene {
    // 쓰러진 자리에서 실이 풀리고 분홍 꽃잎이 흩날린 뒤(0159) 꽃이 피는 일러스트로.
    let mut steps = unbind_steps(at, 0, true);
    steps.push(Step::Fade {
        to_clear: false,
        secs: 0.5,
    });
    steps.extend(momo_steps(w.character));
    Cutscene::new(story_actors(w), steps)
}

/// 반쪽 엔딩: 마지막 길의 주인을 이기고 처음(또는 참 엔딩 조건 없이) 가장 깊은 곳에 닿았을 때(0042).
pub fn ending_half(w: &World) -> Cutscene {
    Cutscene::new(story_actors(w), half_ending_steps())
}

/// 이미 본 엔딩을 또(0270): 그림 하나 + 내레이션만. 처음 보는 엔딩은 그대로 길게.
fn short_ending(il: Illust, lines: &[Tr]) -> Vec<Step> {
    let mut v = vec![
        Step::Illust(Some(il)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
    ];
    v.extend(lines.iter().map(|&t| Step::Narrate(t)));
    v.push(Step::Fade {
        to_clear: false,
        secs: 1.0,
    });
    v
}

/// 반쪽 엔딩을 또(참 엔딩 전): 남은 실은 또 물러났고, 할매는 마을에서 기다린다.
pub fn ending_half_again(w: &World) -> Cutscene {
    Cutscene::new(
        story_actors(w),
        short_ending(Illust::HalmaeDeep, &[|s| s.rep_half]),
    )
}

/// 참 엔딩을 또: 남은 실이 흙으로 스며들고 새싹이 조금 더 큰다.
pub fn ending_true_again(w: &World) -> Cutscene {
    Cutscene::new(
        story_actors(w),
        short_ending(Illust::Sprout, &[|s| s.rep_true_1, |s| s.rep_true_2]),
    )
}

/// 참 엔딩 + 에필로그: 참 엔딩 조건(모모·도토)이 다 섰을 때.
pub fn ending_true(w: &World) -> Cutscene {
    Cutscene::new(story_actors(w), true_ending_steps(w.story.clover_back()))
}

/// 모모로 가장 깊은 곳에 닿았다(0056): 흰 실 속의 굴토끼 털과 시든 꽃잎. 모모는 꽃잎을 마을로 가져간다.
/// 약속이 이뤄진 뒤(0270): 토끼풀 가족이 돌아왔으면(`done`) 끝 두 줄이 바뀐다 — 꽃잎은 할매 몫으로 두고 간다.
pub fn ending_momo(w: &World, done: bool) -> Cutscene {
    let (say3, end): (Tr, Tr) = if done {
        (|s| s.mend_3_done, |s| s.mend_4_done)
    } else {
        (|s| s.mend_3, |s| s.mend_4)
    };
    let steps = vec![
        Step::Illust(Some(Illust::MomoDeep)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.mend_1),
        say(0, Face::Worried, |s| s.mend_2),
        say(0, Face::Normal, say3),
        Step::Narrate(end),
        Step::Fade {
            to_clear: false,
            secs: 1.0,
        },
    ];
    Cutscene::new(vec![nail_actor(w)], steps)
}

/// 도토로 가장 깊은 곳(0201): 오래전에 묻은 씨앗을 흰 실이 안고 있다. 도토는 곁에 표시를 묻고 돌아간다.
/// 씨앗을 할매 곁에 묻는 것은 나일의 참 엔딩(true_1)이라 여기서는 하지 않는다(0056: 다른 캐릭터의 끝은 대신하지 않는다).
/// 그림은 도토의 기억(같은 자리, 오래전) — 새 일러스트가 오면 바꾼다(0191 C).
/// 참 엔딩 뒤(`done`, 0270): 싹이 텄으니 이번엔 일부러 자리를 잊는다.
pub fn ending_doto(w: &World, done: bool) -> Cutscene {
    let (say3, end): (Tr, Tr) = if done {
        (|s| s.dend_3_done, |s| s.dend_4_done)
    } else {
        (|s| s.dend_3, |s| s.dend_4)
    };
    let steps = vec![
        Step::Illust(Some(Illust::DotoMemory)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.dend_1),
        say(0, Face::Worried, |s| s.dend_2),
        say(0, Face::Normal, say3),
        Step::Narrate(end),
        Step::Fade {
            to_clear: false,
            secs: 1.0,
        },
    ];
    Cutscene::new(vec![nail_actor(w)], steps)
}

/// 콩이의 끝(0372): 오래 등지고 앉아 있던 문의 너머가 가장 깊은 곳이었다 — 붙잡는 마음을 알아보고 문을 열어 둔다.
/// 다 푸는 것은 도토처럼 나일의 참 엔딩에 남긴다. 그림은 열린 문 앞의 콩이와 매달린 실(`KongiBeyond`, 2026-12-10).
pub fn ending_kongi(w: &World, done: bool) -> Cutscene {
    let (say3, end): (Tr, Tr) = if done {
        (|s| s.kend_3_done, |s| s.kend_4_done)
    } else {
        (|s| s.kend_3, |s| s.kend_4)
    };
    let steps = vec![
        Step::Illust(Some(Illust::KongiBeyond)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.kend_1),
        say(0, Face::Worried, |s| s.kend_2),
        say(0, Face::Normal, say3),
        Step::Narrate(end),
        Step::Fade {
            to_clear: false,
            secs: 1.0,
        },
    ];
    Cutscene::new(vec![nail_actor(w)], steps)
}

/// 실의 기억(0273 A): 주운 조각 하나 — 검게 → 그 조각의 그림 → 내레이션 → 굴로 돌아온다. 글·그림은 `memories` 표.
pub fn memory(w: &World, n: u8) -> Cutscene {
    let m = crate::memories::get(n);
    let mut steps = vec![Step::Hush(true)];
    steps.extend(cut_to(Some(m.illust)));
    steps.push(Step::Narrate(m.text));
    steps.extend(cut_to(None));
    steps.push(Step::Hush(false));
    Cutscene::new(vec![nail_actor(w)], steps)
}

/// 개발: 놓아준 뒤(0270)의 장면을 이어서 — 다시 내려간 깊은 곳의 첫 세 줄, 되풀이 엔딩 둘(짧은 판), 약속이 이뤄진 뒤의
/// 모모·도토 끝줄. 싸움을 끝까지 하지 않고 글·그림을 본다(`story_preview`가 기록에 반쪽·참 엔딩이 있으면 이것을 튼다).
/// 배우 0은 이번 캐릭터라 모모·도토 끝줄의 초상화는 그 캐릭터로 걸어야 맞다.
pub fn release_preview(w: &World) -> Cutscene {
    let mut steps = vec![
        Step::Illust(Some(Illust::HalmaeDeep)),
        Step::Fade {
            to_clear: true,
            secs: 1.0,
        },
        Step::Narrate(|s| s.half_1_again),
        say(2, Face::Normal, |s| s.half_2_again),
        say(0, Face::Determined, |s| s.deep_1_again),
        say(0, Face::Determined, |s| s.deep_1_again_momo),
        say(0, Face::Determined, |s| s.deep_1_again_doto),
        say(0, Face::Determined, |s| s.deep_1_again_kongi),
        Step::Fade {
            to_clear: false,
            secs: 1.0,
        },
    ];
    steps.extend(short_ending(Illust::HalmaeDeep, &[|s| s.rep_half]));
    steps.extend(short_ending(
        Illust::Sprout,
        &[|s| s.rep_true_1, |s| s.rep_true_2],
    ));
    for (il, line, end) in [
        (
            Illust::MomoDeep,
            (|s| s.mend_3_done) as Tr,
            (|s| s.mend_4_done) as Tr,
        ),
        (Illust::DotoMemory, |s| s.dend_3_done, |s| s.dend_4_done),
        (Illust::KongiBeyond, |s| s.kend_3_done, |s| s.kend_4_done),
    ] {
        steps.extend([
            Step::Illust(Some(il)),
            Step::Fade {
                to_clear: true,
                secs: 1.0,
            },
            say(0, Face::Normal, line),
            Step::Narrate(end),
            Step::Fade {
                to_clear: false,
                secs: 1.0,
            },
        ]);
    }
    Cutscene::new(story_actors(w), steps)
}

/// 개발: 아직 게임에 자리가 없는 이야기 장면을 이어서(모모 → 반쪽 엔딩 → 참 엔딩·에필로그).
pub fn story_preview(w: &World) -> Cutscene {
    let mut steps = momo_steps(w.character);
    steps.extend(half_ending_steps());
    steps.extend(true_ending_steps(true));
    Cutscene::new(story_actors(w), steps)
}

#[cfg(test)]
mod owner_charm_tests {
    use super::*;

    fn charms_given(c: &Cutscene) -> Vec<usize> {
        c.steps
            .iter()
            .filter_map(|s| match s {
                Step::GiveCharm(i) => Some(*i),
                _ => None,
            })
            .collect()
    }

    /// 윗마을 아이의 부탁(0454): 물음의 답은 보여 줄 수 있는 것과 같은 수·같은 차례, 장면은 아이 꼬리표를 단다
    /// (맺음의 대답으로 적히지 않게). 다툼 뒤 아이에게 말을 걸면 이 장면, 보여 준 뒤엔 한마디.
    #[test]
    fn the_upper_kid_scene_asks_with_one_answer_per_gift() {
        use crate::lore::{meet, Folk, Lore, Meet, UPPER_KID};
        let mut p = crate::profile::Profile::default();
        for id in ["stork", "beaver", "fall", "quarrel"] {
            let v = crate::ventures::get(id).unwrap();
            crate::ventures::start(&mut p, v);
            crate::ventures::finish(&mut p, v);
        }
        let mut w = World::wild(crate::wild::BOUGHS, Some('P'));
        w.adv.lore = Lore::of(&p);
        let kid = Folk::Upper(UPPER_KID);
        let site = Some(crate::atlas::CANOPY);
        assert_eq!(meet(kid, site, &w.adv.lore), Meet::KidGift);
        let c = canopy::kid_gift(&w);
        assert_eq!(c.ask(), Ask::KidGift);
        let answers = c
            .steps
            .iter()
            .find_map(|st| match st {
                Step::Choose { answers, .. } => Some(answers.len()),
                _ => None,
            })
            .expect("물음이 있다");
        assert_eq!(answers, crate::errands::kid_gifts(&w.adv.lore).len());
        assert_eq!(canopy::upper_chat(&w, UPPER_KID).ask(), Ask::Ending);
        let l = w.adv.lore;
        assert!(crate::errands::show_kid(&mut p, &l, 2));
        w.adv.lore = Lore::of(&p);
        assert_eq!(meet(kid, site, &w.adv.lore), Meet::UpperChat(UPPER_KID));
        assert_eq!(
            w.kid_picture().map(|(g, _)| g),
            Some(crate::errands::KidGift::Map)
        );
    }

    /// 줄에 걸린 씨앗들(0464): 씨앗마다 물음 하나에 답 여섯(다섯 곳 + 모르는 곳, `SEED_ANSWERS` 차례), 장면은 씨앗 꼬리표를 단다
    /// (맺음의 대답으로 적히지 않게). 앱이 적는 쪽은 맞는 답만 비트를 켠다.
    #[test]
    fn each_rope_seed_asks_six_places() {
        use crate::errands::{seeds_bits, sort_seed, SEED_ANSWERS, SEED_COUNT, SEED_FROM};
        let w = World::wild(crate::wild::CLIMB, Some('2'));
        for i in 0..SEED_COUNT {
            let c = beyond::rope_seed(&w, i);
            assert_eq!(c.ask(), Ask::RopeSeed(i as u8));
            let n = c
                .steps
                .iter()
                .find_map(|st| match st {
                    Step::Choose { answers, .. } => Some(answers.len()),
                    _ => None,
                })
                .expect("물음이 있다");
            assert_eq!(n, SEED_ANSWERS.len());
        }
        let mut p = crate::profile::Profile::default();
        let right = SEED_ANSWERS
            .iter()
            .position(|a| *a == SEED_FROM[3])
            .unwrap();
        assert!(!sort_seed(
            &mut p,
            3,
            ((right + 1) % SEED_ANSWERS.len()) as u8
        ));
        assert_eq!(seeds_bits(&p), 0);
        assert!(sort_seed(&mut p, 3, right as u8));
        assert_eq!(seeds_bits(&p), 1 << 3);
    }

    /// 주인이 물러난 뒤의 장면(0412)이 그 주인의 장신구 하나를 건넨다 — 표(`OWNER_CHARMS`)와 같은 짝.
    #[test]
    fn keeper_end_scenes_hand_over_their_charm() {
        use crate::equipment::{
            BEAVER_TOOTH, JAY_FEATHER, MAGPIE_RING, OWNER_CHARMS, ROPE_SKEIN, STORK_FEATHER,
        };
        let w = World::wild(crate::wild::BOUGHS, Some('1'));
        for (id, c) in [
            ("stork", hill::stork_end(&w)),
            ("beaver", water::gate(&w)),
            ("magpie", canopy::magpie_bargain(&w)),
            ("jay", garden::jay_end(&w)),
            ("warden", beyond::warden_end(&w)),
        ] {
            let want = OWNER_CHARMS.iter().find(|(v, _)| *v == id).unwrap().1;
            assert_eq!(charms_given(&c), vec![want], "{id}");
        }
        assert_eq!(
            [
                STORK_FEATHER,
                BEAVER_TOOTH,
                MAGPIE_RING,
                JAY_FEATHER,
                ROPE_SKEIN
            ],
            OWNER_CHARMS.map(|(_, c)| c)
        );
    }
}

#[cfg(test)]
mod choose_tests {
    use super::*;

    fn says(steps: &[Step]) -> Vec<&'static str> {
        steps
            .iter()
            .filter_map(|s| match s {
                Step::Say { text, .. } => Some(i18n::tr(*text)),
                Step::Narrate(text) => Some(i18n::tr(*text)),
                _ => None,
            })
            .collect()
    }

    /// 물음(0443): 건너뛰기는 물음 앞에서 멈추고, 답 줄은 물음이 다 찍힌 뒤에 — 아래로 둘 내려 고르면 그 갈래가 이어지고
    /// 고른 번호가 남는다. 다른 갈래는 나오지 않는다.
    #[test]
    fn choosing_splices_the_picked_branch_and_skip_stops_at_the_question() {
        let mut w = World::village(crate::village::State::default());
        let mut c = beyond::home_fire(
            &w,
            &crate::endings::Epilogue::of(&crate::profile::Profile::default()),
        );
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert!(!c.is_done(), "물음에서 멈춘다");
        assert!(matches!(c.steps[c.idx], Step::Choose { .. }));
        assert_eq!(c.chosen(), None);
        // 물음이 다 찍히기 전엔 답 줄이 없다.
        assert!(c.choice().is_none());
        let idle = Actions::default();
        for _ in 0..600 {
            c.update(&idle, 1.0 / 60.0, &mut w);
            if c.choice().is_some() {
                break;
            }
        }
        let (answers, cursor) = c.choice().expect("답 줄");
        assert_eq!(answers.len(), 3);
        assert_eq!(cursor, 0);
        let down = Actions {
            down: true,
            ..Default::default()
        };
        for _ in 0..2 {
            c.update(&down, 1.0 / 60.0, &mut w);
            c.update(&idle, 1.0 / 60.0, &mut w);
        }
        assert_eq!(c.choice().unwrap().1, 2);
        for _ in 0..60 {
            c.update(&idle, 1.0 / 60.0, &mut w);
        }
        let ok = Actions {
            confirm: true,
            ..Default::default()
        };
        c.update(&ok, 1.0 / 60.0, &mut w);
        assert_eq!(c.chosen(), Some(2));
        let s = i18n::s();
        let rest = says(&c.steps[c.idx..]);
        assert!(
            rest.contains(&s.home2_3a) && rest.contains(&s.home2_e3),
            "셋째 갈래"
        );
        assert!(rest.contains(&s.home2_n4), "세 답이 다 지나는 꽃씨");
        assert!(!rest.contains(&s.home2_1a) && !rest.contains(&s.home2_e2));
        // 고른 뒤엔 건너뛰기가 끝까지 간다.
        for _ in 0..10 {
            c.update(&skip, 1.0 / 60.0, &mut w);
        }
        assert!(c.is_done());
        assert_eq!(c.chosen(), Some(2));
    }

    /// QA 0446: 대사를 넘기던 연타가 답 판까지 이어져도 첫 답이 저절로 골라지지 않는다(가드는 누르지 않은 시간을 센다),
    /// 물음에서 다시 건너뛰기를 눌러도 커서가 첫 답으로 돌아가지 않는다.
    #[test]
    fn mashing_through_the_lines_never_picks_an_answer() {
        let mut w = World::village(crate::village::State::default());
        let mut c = beyond::home_fire(
            &w,
            &crate::endings::Epilogue::of(&crate::profile::Profile::default()),
        );
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        let ok = Actions {
            confirm: true,
            ..Default::default()
        };
        let idle = Actions::default();
        // 다섯 틱마다 한 번씩 3초 동안 연타.
        for i in 0..180 {
            c.update(if i % 5 == 0 { &ok } else { &idle }, 1.0 / 60.0, &mut w);
        }
        assert!(c.choice().is_some(), "답 판이 떠 있다");
        assert_eq!(c.chosen(), None, "연타로는 고르지 않는다");
        let down = Actions {
            down: true,
            ..Default::default()
        };
        c.update(&down, 1.0 / 60.0, &mut w);
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert_eq!(
            c.choice().map(|(_, k)| k),
            Some(1),
            "건너뛰기가 커서를 되돌리지 않는다"
        );
        for _ in 0..40 {
            c.update(&idle, 1.0 / 60.0, &mut w);
        }
        c.update(&ok, 1.0 / 60.0, &mut w);
        assert_eq!(c.chosen(), Some(1), "가드가 지나면 고른다");
    }

    /// 세 답 모두 한마디 뒤 같은 꽃씨 장면을 지나 제 끝 그림 자리로 — 포포는 셋 다 기뻐한다(endings.md 3, A14).
    #[test]
    fn every_answer_reaches_the_seed_and_its_own_end() {
        let w = World::village(crate::village::State::default());
        let c = beyond::home_fire(
            &w,
            &crate::endings::Epilogue::of(&crate::profile::Profile::default()),
        );
        let s = i18n::s();
        let Some(Step::Choose { answers, .. }) =
            c.steps.iter().find(|st| matches!(st, Step::Choose { .. }))
        else {
            panic!("물음");
        };
        let ends = [s.home2_e1, s.home2_e2, s.home2_e3];
        for (k, (_, branch)) in answers.iter().enumerate() {
            let lines = says(branch);
            assert!(
                lines.contains(&s.home2_n2) && lines.contains(&s.home2_d),
                "{k}"
            );
            assert_eq!(lines.last(), Some(&ends[k]), "{k}");
            let popo_sad = branch.iter().any(|st| {
                matches!(st, Step::Say { actor, face, .. } if c.actors[*actor].name == s.popo_name && *face == Face::Worried)
            });
            assert!(!popo_sad, "{k}");
        }
    }
}
