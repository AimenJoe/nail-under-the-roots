//! 2장 수관 마을의 장면(M6, `docs/chapter-2/script.md` C-1 — 0384). 대사는 i18n의 `canopy*`·`hami_*` 줄.
//!
//! - `fall`: C-1 — 밑동에서 떨어진 바구니가 보이는 데까지 오면(앱이 `fall`을 먼저 시작해 하미가 바구니 곁에 선다).
//!   카메라가 하미로 갔다가 돌아온다. 끝나면 줄기 속 옛길로 걸어 오른다(가지 층에 서면 `fall` 끝 — `Fact::Boughs`).
//! - `hami_chat`: 그 뒤의 하미(차례로 — 밑동·광장마다 다른 줄).
//! - `quarrel`: C-2(0406) — 가지 층 광장의 세 쪽과 아이, 모모, 줄기를 파고 온 수수, 쇠고리가 없다, 꼭대기의 번쩍
//!   (`Cue::NestGlint` → `Fact::NestSeen`이 `quarrel`을 끝낸다).
//! - `upper_chat`·`momo_chat`·`susu_chat`: 광장 사람들의 한마디.
//! - `knots_open`·`knot_begin`·`knot_tied`·`knots_end`·`doto_chat`: C-3 연결 자리(M6 — 도토가 길을 잡고, 수수가 끝 가지
//!   셋에 줄을 묶는 동안 지킨다, 끝은 옛 승강대 틀).
//!
//! 하미·윗마을 사람·모모의 몸은 월드가 그린다(배우는 말만 한다 — 하미·윗마을 사람은 초상화가 아직 없다). 수수만은 장면 안에서
//! 줄기를 뚫고 나오는 배우로 선다(`quarrel` 끝에 월드의 수수가 같은 자리에 선다).

use super::beat::{actor_of, n, n_bare, pan, s, scene, walk, Beat};
use super::*;
use crate::lore::{Folk, UPPER_CUT, UPPER_FIX, UPPER_KID, UPPER_PATH};

/// C-1: 큰 나무 밑동. 부서진 바구니, 똬리 진 굵은 줄. 줄기를 타고 하미가 내려온다.
pub fn fall(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Hami, Nail, Popo};
    let hami = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Hami)
        .map(|(_, q)| q);
    let mut beats = Vec::new();
    if let Some(q) = hami {
        beats.push(pan(Some(q), 1.0));
    }
    beats.extend([
        n(|s| s.canopy1_n1),
        Beat::Do(Step::Card {
            name: i18n::s().name_hami,
            sub: |s| s.card_hami,
            secs: 2.2,
        }),
        s(Hami, N, |s| s.canopy1_1),
        s(Nail, N, |s| s.canopy1_2),
        s(Hami, N, |s| s.canopy1_3),
        s(Popo, Wo, |s| s.canopy1_4),
        s(Hami, N, |s| s.canopy1_5),
        s(Nail, N, |s| s.canopy1_6),
        s(Hami, N, |s| s.canopy1_7),
        n(|s| s.canopy1_n2),
        s(Popo, Wo, |s| s.canopy1_8),
        s(Nail, Wo, |s| s.hill7_5),
        s(Popo, Wo, |s| s.canopy1_9),
        s(Nail, Wo, |s| s.hill7_5),
        s(Popo, N, |s| s.canopy1_10),
        s(Hami, N, |s| s.canopy1_11),
    ]);
    if hami.is_some() {
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// 하미(C-1 뒤): 말 걸 때마다 차례로 — 밑동에서는 옛길·바구니, 가지 층 광장에서는 다툼·고리.
pub fn hami_chat(w: &World, turn: usize) -> Cutscene {
    const ROOT: [Tr; 2] = [|s| s.hami_c1, |s| s.hami_c2];
    const PLAZA: [Tr; 2] = [|s| s.hami_c3, |s| s.hami_c4];
    let lines: &[Tr] = if w.adv.region == Some(crate::wild::BOUGHS) {
        &PLAZA
    } else {
        &ROOT
    };
    talk(
        w,
        &[(Speaker::Hami, lines[turn % lines.len()], Face::Normal)],
    )
}

/// 그 자리 사람의 자리(월드가 세운 `folk_here`).
fn folk_at(w: &World, who: Folk) -> Option<Vec2> {
    w.folk_here()
        .into_iter()
        .find(|(f, _)| *f == who)
        .map(|(_, q)| q)
}

/// C-2 다투는 마을(0406): 가지 층 광장. 세 무리가 다투고, 구석에서 모모가 아이들에게 뒷발차기를 보여 준다 → 아이의 한마디에
/// 다들 멈춘다 → 줄기 껍질이 안에서부터 뚫리고 수수가 나온다 → 줄은 꼬면 되는데 쇠고리가 없다 → 다들 꼭대기를 올려다본다.
pub fn quarrel(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Hami, Momo, Susu, Upper};
    let fix = Upper(UPPER_FIX);
    let cut = Upper(UPPER_CUT);
    let path = Upper(UPPER_PATH);
    let kid = Upper(UPPER_KID);
    // 수수가 나오는 자리: 줄기 곁의 `W`(뒤에 월드의 수수가 서는 자리) — 그 위 줄기 껍질에서 부스러기가 튄다.
    let susu_at = w
        .wild_marks
        .iter()
        .find(|(m, _)| *m == 'W')
        .map_or(w.player.pos + vec2(-24.0, -8.0), |m| m.1);
    let bark = susu_at - vec2(0.0, 10.0);
    let nest = w.far_nest_at().unwrap_or(w.player.pos - vec2(0.0, 80.0));
    let crowd = folk_at(w, Folk::Upper(UPPER_CUT));
    let mut beats = Vec::new();
    if let Some(q) = crowd {
        beats.push(pan(Some(q), 0.9));
    }
    beats.extend([
        n(|s| s.canopy2_n1),
        s(fix, Wo, |s| s.canopy2_1),
        s(cut, Wo, |s| s.canopy2_2),
        s(path, N, |s| s.canopy2_3),
        s(fix, Wo, |s| s.canopy2_4),
        s(kid, N, |s| s.canopy2_5),
        n(|s| s.canopy2_n2),
        s(cut, N, |s| s.canopy2_6),
        s(Momo, H, |s| s.canopy2_7),
        pan(Some(susu_at), 0.8),
        Beat::Do(Step::Cue {
            cue: Cue::BarkBurst,
            at: bark,
        }),
        Beat::Do(Step::Wait(0.4)),
        // (수수의 배우 번호는 아래에서 채운다 — 말하기 전에 몸이 먼저 선다.)
        Beat::Do(Step::Show {
            actor: usize::MAX,
            at: susu_at,
        }),
        n(|s| s.canopy2_n3),
        s(Susu, H, |s| s.canopy2_8),
        s(Hami, Wo, |s| s.canopy2_9),
        s(Susu, N, |s| s.canopy2_10),
        n(|s| s.canopy2_n4),
        s(Susu, Wo, |s| s.canopy2_11),
        s(Susu, N, |s| s.canopy2_12),
        s(Hami, Wo, |s| s.canopy2_13),
        pan(Some(nest), 1.4),
        Beat::Do(Step::Cue {
            cue: Cue::NestGlint,
            at: nest,
        }),
        n(|s| s.canopy2_n5),
        pan(None, 1.0),
    ]);
    let susu = actor_of(&beats, Susu);
    for b in beats.iter_mut() {
        if let Beat::Do(Step::Show { actor, .. }) = b {
            if *actor == usize::MAX {
                *actor = susu;
            }
        }
    }
    let mut c = scene(w, beats);
    if let Some(a) = c.actors.get_mut(susu) {
        a.sprite = Some(Sprite::Critter(crate::art::SUSU_ROW));
        a.facing = vec2(1.0, 0.0);
    }
    c
}

/// 광장의 윗마을 사람(C-2): 쪽마다 한마디 — 다투기 전(장면 전에 먼저 말을 걸면)은 다투는 말, 뒤는 속말.
pub fn upper_chat(w: &World, k: u8) -> Cutscene {
    // 풀린 뒤(0413): 어른 셋은 승강대 앞에 줄을 서서 — 누구에게 말을 걸어도 셋이 투닥거린다. 아이는 광장에서 조개 이야기.
    if crate::lore::lift_running(&w.adv.lore) {
        use Face::{Happy as H, Normal as N, Worried as Wo};
        use Speaker::Upper;
        if k == UPPER_KID {
            return talk(w, &[(Upper(k), |s| s.upper_l_kid, H)]);
        }
        return talk(
            w,
            &[
                (Upper(UPPER_FIX), |s| s.upper_l_1, N),
                (Upper(UPPER_CUT), |s| s.upper_l_2, Wo),
                (Upper(UPPER_PATH), |s| s.upper_l_3, N),
                (Upper(UPPER_CUT), |s| s.upper_l_4, Wo),
            ],
        );
    }
    let after = w.adv.lore.stage("quarrel") == crate::ventures::Stage::Done;
    let (text, face): (Tr, Face) = match (k, after) {
        (UPPER_FIX, false) => (|s| s.canopy2_1, Face::Worried),
        (UPPER_CUT, false) => (|s| s.canopy2_2, Face::Worried),
        (UPPER_PATH, false) => (|s| s.canopy2_3, Face::Normal),
        (UPPER_FIX, true) => (|s| s.upper_c_fix, Face::Normal),
        (UPPER_CUT, true) => (|s| s.upper_c_cut, Face::Worried),
        (UPPER_PATH, true) => (|s| s.upper_c_path, Face::Normal),
        (_, false) => (|s| s.canopy2_5, Face::Normal),
        // 그림을 건 뒤(0454): 아이는 제 그림 이야기.
        (_, true) if w.adv.lore.kid().is_some() => (|s| s.kid_gift_chat, Face::Happy),
        (_, true) => (|s| s.upper_c_kid, Face::Happy),
    };
    talk(w, &[(Speaker::Upper(k), text, face)])
}

/// 수관 생태 조사(0455): 줄기 속 나이테 방에 처음 들어섰다 — 포포가 나이테를 세다 벽의 새김을 알아본다.
pub fn rings_open(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.rings_n),
            s(Speaker::Popo, H, |s| s.rings_1),
            s(Speaker::Popo, N, |s| s.rings_2),
        ],
    )
}

/// 숨은 길(0460): 수관 가지 층 서쪽 끝 가지에서 건너뛰어 햇볕 언덕 북동쪽 벼랑길의 잎 더미에 내려앉았다 — 포포가 어딘지
/// 알아보고 지도에 점선을 긋는다. 한쪽 길이라는 것(언덕에서는 못 올라간다)도 포포가 말한다.
pub fn branch_found(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.branch_n),
            s(Speaker::Popo, H, |s| s.branch_1),
            s(Speaker::Popo, N, |s| s.branch_2),
            s(Speaker::Popo, H, |s| s.branch_3),
        ],
    )
}

/// 나이테 방의 새김 `i`(도르래·맞돌·바구니)를 문질러 드러냈다. `all`이면 셋을 다 본 것 — 옛 승강대가 어떻게 올랐는지
/// 포포가 이어 말하고 수첩에 옮긴다. 새 승강대(`lift` 끝)를 본 기록이면 수수의 두 줄과 견준다(C-6 "줄을 둘로 걸어").
pub fn ring_carving(w: &World, i: usize, all: bool) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    let (look, say): (Tr, Tr) = match i {
        0 => (|s| s.rings_p0_n, |s| s.rings_p0),
        1 => (|s| s.rings_p1_n, |s| s.rings_p1),
        _ => (|s| s.rings_p2_n, |s| s.rings_p2),
    };
    let mut beats = Vec::new();
    // 한 걸음 물러선다(QA 0457): 새김 판은 앞 바닥 바로 위 벽 낯이라 곁에 선 몸의 머리가 드러난 그림을 가렸다.
    if let Some(back) = carving_step_back(w, i) {
        beats.push(walk(back, 60.0));
    }
    beats.extend([n(look), s(Speaker::Popo, N, say)]);
    if all {
        beats.push(s(Speaker::Popo, H, |s| s.rings_done_1));
        let lift_done = w.adv.lore.stage("lift") == crate::ventures::Stage::Done;
        beats.push(if lift_done {
            s(Speaker::Popo, N, |s| s.rings_done_lift)
        } else {
            s(Speaker::Popo, N, |s| s.rings_done_wait)
        });
        beats.push(n(|s| s.rings_done_n));
    }
    scene(w, beats)
}

/// 새김 `i`의 판이 머리에 가리지 않게 설 자리 — 판 아래 바닥으로(머리 끝이 판 밑보다 아래). 막혔으면 조금 덜, 그래도
/// 막혔거나 이미 그만큼 물러나 있으면 없음(제자리).
fn carving_step_back(w: &World, i: usize) -> Option<Vec2> {
    let &(at, _) = w.ring_carvings().get(i)?;
    if w.player.pos.y >= at.y + crate::tuning::RINGS_LOOK_BACK - 2.0 {
        return None;
    }
    [1.0, 0.75]
        .into_iter()
        .map(|k| vec2(w.player.pos.x, at.y + crate::tuning::RINGS_LOOK_BACK * k))
        .find(|q| !w.room.is_solid(*q, 4.0))
}

/// 윗마을 아이의 부탁(0454, `regions.md` 수관 마을 "고르는 일" 주민의 부탁): 아랫세상 것을 하나 보여 달라 — 지나온 곳에서
/// 받은 것 가운데 하나를 고른다(`errands::kid_gifts`의 차례 = 답 차례). 고른 것은 앱이 적고(`Ask::KidGift`), 아이가 그려
/// 광장에 건다. 플레이어 배우의 말은 두지 않는다 — 다툼 뒤의 광장은 모모·도토로도 걷는다(0330).
pub fn kid_gift(w: &World) -> Cutscene {
    use crate::errands::KidGift;
    use Face::{Happy as H, Normal as N};
    use Speaker::{Popo, Upper};
    let kid = Upper(UPPER_KID);
    let answers = crate::errands::kid_gifts(&w.adv.lore)
        .into_iter()
        .map(|g| -> (Tr, Vec<Beat>) {
            match g {
                KidGift::Feather => (
                    crate::equipment::CHARMS[crate::equipment::STORK_FEATHER].name,
                    vec![
                        n(|s| s.kid_gift_n1),
                        s(kid, H, |s| s.kid_gift_f1),
                        s(Popo, N, |s| s.kid_gift_f2),
                    ],
                ),
                KidGift::Tooth => (
                    crate::equipment::CHARMS[crate::equipment::BEAVER_TOOTH].name,
                    vec![
                        n(|s| s.kid_gift_n1),
                        s(kid, H, |s| s.kid_gift_t1),
                        s(Popo, N, |s| s.kid_gift_t2),
                    ],
                ),
                KidGift::Map => (
                    |s| s.kid_gift_map,
                    vec![
                        n(|s| s.kid_gift_n2),
                        s(kid, H, |s| s.kid_gift_m1),
                        s(Popo, H, |s| s.kid_gift_m2),
                    ],
                ),
            }
        })
        .collect();
    scene(
        w,
        vec![
            s(kid, H, |s| s.kid_gift_1),
            s(Popo, N, |s| s.kid_gift_2),
            Beat::Choose(kid, N, |s| s.kid_gift_ask, answers),
            s(kid, H, |s| s.kid_gift_3),
            n(|s| s.kid_gift_n3),
        ],
    )
    .asking(Ask::KidGift)
}

/// 승강대 곁의 마리·모리(풀린 뒤, 0413): 바구니에서 떨어지는 것을 기다린다(차례로). 플레이어 배우의 말은 두지 않는다 —
/// 들판은 풀린 뒤 모모·도토로도 걷는다(0330).
pub fn magpie_chat(w: &World, turn: usize) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Mari, Mori, Popo};
    let beats = match turn % 3 {
        0 => vec![
            s(Mari, N, |s| s.magpie_l1),
            s(Mori, N, |s| s.magpie_l2),
            s(Popo, Wo, |s| s.magpie_l3),
        ],
        1 => vec![
            s(Mori, H, |s| s.magpie_l4),
            s(Mari, N, |s| s.magpie_l5),
            s(Popo, Wo, |s| s.magpie_l6),
        ],
        _ => vec![
            n(|s| s.magpie_l_n),
            s(Mari, H, |s| s.magpie_l7),
            s(Mori, H, |s| s.magpie_l8),
        ],
    };
    scene(w, beats)
}

/// 광장의 모모(C-2): 아이들과 노는 중(차례로).
pub fn momo_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 2] = [
        (|s| s.momo_canopy1, Face::Happy),
        (|s| s.momo_canopy2, Face::Normal),
    ];
    let (text, face) = LINES[turn % LINES.len()];
    talk(w, &[(Speaker::Momo, text, face)])
}

/// 줄기 곁의 수수(C-2 뒤): 줄을 꼬며(차례로).
pub fn susu_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 2] = [
        (|s| s.susu_canopy1, Face::Normal),
        (|s| s.susu_canopy2, Face::Worried),
    ];
    let (text, face) = LINES[turn % LINES.len()];
    talk(w, &[(Speaker::Susu, text, face)])
}

/// C-3 연결 자리 시작(M6): 서쪽 밧줄 다리 밑의 도토 — 포포의 컵을 가지 틈에 묻고, 줄 걸 끝 가지 셋을 일러 준다.
/// 끝에 카메라가 첫 자리(북서 끝 가지)를 비추고 돌아온다.
pub fn knots_open(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Popo};
    let doto = folk_at(w, Folk::Doto);
    let first = w.wild_mark(crate::wild::KNOT_MARKS[0]);
    let mut beats = Vec::new();
    if let Some(q) = doto {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        n(|s| s.knots1_n1),
        s(Doto, H, |s| s.knots1_1),
        n(|s| s.knots1_n2),
        s(Popo, Wo, |s| s.knots1_2),
        s(Doto, N, |s| s.knots1_3),
        s(Popo, Wo, |s| s.knots1_4),
        s(Doto, H, |s| s.knots1_5),
    ]);
    if let Some(q) = first {
        beats.push(pan(Some(q), 1.2));
    }
    beats.push(s(Doto, N, |s| s.knots1_6));
    beats.push(pan(None, 0.9));
    scene(w, beats)
}

/// 연결 자리의 지키기가 시작될 때(`GuardBeat::Knot`): 몇째 자리인가(`part` 0..3)로 — 첫 자리는 수수가 밑을 안 보려 하는 말과
/// 송충이가 내려오는 내레이션, 둘째·셋째는 한마디.
pub fn knot_begin(w: &World, part: u8) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Susu};
    let beats = match part {
        0 => vec![
            s(Susu, Wo, |s| s.knots2_1),
            s(Nail, N, |s| s.knots2_2),
            s(Susu, Wo, |s| s.knots2_3),
            n(|s| s.knots2_n1),
            s(Susu, Wo, |s| s.knots2_4),
        ],
        1 => vec![s(Susu, H, |s| s.knots3_1)],
        // 셋째 자리(도전 T3, 0408): 수수가 손이 남아 동행 — 줄을 걸면 Naïl이 당긴다.
        _ => vec![s(Susu, N, |s| s.knots3_2), s(Susu, H, |s| s.knots3_3)],
    };
    scene(w, beats)
}

/// 셋째 자리에서 처음 함께 친 뒤(0408 — 언덕의 `herd_cheer`처럼 한 번): 수수의 한마디.
pub fn pull_cheer(w: &World) -> Cutscene {
    use Face::Happy as H;
    scene(w, vec![s(Speaker::Susu, H, |s| s.knots_pulled)])
}

/// 한 자리를 다 지켰다(`n` = 묶은 수 1·2): 갉혔으면(`held`가 아니면) 한 줄 먼저, 그다음 자리를 일러 준다.
pub fn knot_tied(w: &World, n: u8, held: bool) -> Cutscene {
    use Face::{Happy as H, Worried as Wo};
    use Speaker::Susu;
    let mut beats = Vec::new();
    if !held {
        beats.push(s(Susu, Wo, |s| s.knots_frayed));
    }
    beats.push(if n <= 1 {
        s(Susu, H, |s| s.knots_tied1)
    } else {
        s(Susu, H, |s| s.knots_tied2)
    });
    scene(w, beats)
}

/// C-3 끝: 셋을 다 묶었다 — 광장 동쪽 옛 승강대 틀 앞(기록을 적은 뒤에 짓는다 — 도토·수수가 이미 틀 앞에 서 있다).
/// 승강대는 줄이 아니라 나무가 자라는 힘으로 올렸고, 나무가 그만큼 더 자라 버렸다.
pub fn knots_end(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Doto, Susu};
    let mut beats = Vec::new();
    if let Some(q) = w.lift_frame_at() {
        beats.push(pan(Some(q), 1.2));
    }
    beats.extend([
        n(|s| s.knots_end_n),
        s(Susu, Wo, |s| s.knots_end1),
        s(Susu, N, |s| s.knots_end2),
        s(Doto, Wo, |s| s.knots_end3),
        s(Susu, N, |s| s.knots_end4),
        pan(None, 1.0),
    ]);
    scene(w, beats)
}

/// C-4 까치 내외(`magpie` 앞, 0410): 꼭대기 둥지 곁에 처음 서면 — 둥지로 카메라, 이름 카드, 둘이 번갈아 말을 받고
/// "둥지 건드리면 쫀다"에서 날아오른다(장면이 끝나면 `magpie`가 하는 중 — 월드가 둘을 깨운다). 까치는 월드의 적이 선다.
pub fn magpie_open(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Mari, Mori, Nail, Popo};
    let nest = w.keeper.map_or(w.player.pos, |k| k.nest);
    scene(
        w,
        vec![
            Beat::Do(Step::Hush(true)),
            Beat::Do(Step::Face {
                actor: 0,
                dir: nest - w.player.pos,
            }),
            pan(Some(nest), 1.2),
            n(|s| s.canopy4_n1),
            Beat::Do(Step::Card {
                name: i18n::s().name_magpies,
                sub: |s| s.card_magpies,
                secs: 2.2,
            }),
            s(Mari, N, |s| s.canopy4_1),
            s(Mori, N, |s| s.canopy4_2),
            s(Nail, N, |s| s.canopy4_3),
            s(Mari, N, |s| s.canopy4_4),
            s(Mori, N, |s| s.canopy4_5),
            s(Mari, Wo, |s| s.canopy4_6),
            s(Popo, N, |s| s.canopy4_7),
            s(Mori, N, |s| s.canopy4_8),
            s(Mari, N, |s| s.canopy4_9),
            s(Nail, Wo, |s| s.canopy4_10),
            s(Mori, N, |s| s.canopy4_11),
            s(Mari, Wo, |s| s.canopy4_12),
            Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
            n(|s| s.canopy4_n2),
            pan(None, 0.8),
            Beat::Do(Step::Hush(false)),
        ],
    )
}

/// C-5 흥정(`magpie` 끝, 0410): 둘 다 물러난 까치가 둥지 위에서 깃을 고른다 → 포포가 좌판을 펴고 고리 다섯을 흥정한다
/// (물가 둑에 쌓인 가지 한 단과 병뚜껑 둘) → Naïl과 포포의 귓속말. 쇠고리를 돌려받는 일은 새 승강대(`lift`)가 잇는다.
pub fn magpie_bargain(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Mari, Mori, Nail, Popo};
    let nest = w.keeper.map_or(w.player.pos, |k| k.nest);
    scene(
        w,
        vec![
            pan(Some(nest), 1.0),
            n(|s| s.canopy5_n1),
            s(Mari, Wo, |s| s.canopy5_1),
            s(Mori, Wo, |s| s.canopy5_2),
            n(|s| s.canopy5_n2),
            s(Popo, H, |s| s.canopy5_3),
            s(Mari, N, |s| s.canopy5_4),
            s(Popo, N, |s| s.canopy5_5),
            s(Mori, N, |s| s.canopy5_6),
            s(Popo, N, |s| s.canopy5_7),
            n(|s| s.canopy5_n3),
            s(Popo, D, |s| s.canopy5_8),
            s(Mari, N, |s| s.canopy5_9),
            s(Popo, N, |s| s.canopy5_10),
            s(Mori, N, |s| s.canopy5_11),
            s(Popo, H, |s| s.canopy5_12),
            s(Mari, N, |s| s.canopy5_13),
            s(Popo, N, |s| s.canopy5_14),
            s(Mori, Wo, |s| s.canopy5_15),
            n(|s| s.canopy5_n4),
            s(Nail, Wo, |s| s.canopy5_16),
            s(Popo, H, |s| s.canopy5_17),
            // 주인의 것(0412): "떨어진 건 우리 거"의 거꾸로 — 모리가 고리 하나를 떨군다.
            n(|s| s.canopy5_ring_n),
            s(Mori, N, |s| s.canopy5_18),
            Beat::Do(Step::GiveCharm(crate::equipment::MAGPIE_RING)),
            pan(None, 1.0),
        ],
    )
}

/// C-6 새 승강대(`lift` 시작, 0411): 옛 승강대 틀 앞 — 수수가 새 줄과 고리를 놓고 옛 틀을 한 번 더 본다. 세 무리가 저마다
/// 묻고 수수가 하나씩 답한다(다시 짓기·두 줄·도는 길) → "다 맞았던 거네"·"다 틀렸던 거지" → 첫 오름(장면 끝의 `Cue::Lift`가
/// 오르는 바구니 지역으로 데려간다). 윗마을 사람은 광장에서 말만 한다(몸은 월드가 그린다).
pub fn lift_open(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Susu, Upper};
    let fix = Upper(UPPER_FIX);
    let cut = Upper(UPPER_CUT);
    let path = Upper(UPPER_PATH);
    let frame = w.lift_frame_at().unwrap_or(w.player.pos);
    scene(
        w,
        vec![
            pan(Some(frame), 1.0),
            n(|s| s.canopy6_n1),
            s(fix, Wo, |s| s.canopy6_1),
            s(Susu, N, |s| s.canopy6_2),
            s(cut, Wo, |s| s.canopy6_3),
            s(Susu, N, |s| s.canopy6_4),
            s(path, N, |s| s.canopy6_5),
            s(Susu, H, |s| s.canopy6_6),
            n(|s| s.canopy6_n2),
            s(fix, N, |s| s.canopy6_7),
            s(cut, N, |s| s.canopy6_8),
            // 장신구 셋째 칸(S7b G4, 0412): 수수가 가방에 주머니를 단다 — 칸은 기록의 함수(`lore::charm_pockets`).
            s(Susu, N, |s| s.canopy6_pocket),
            n(|s| s.canopy6_pocket_n),
            n(|s| s.canopy6_n3),
            s(Susu, D, |s| s.canopy6_9),
            Beat::Do(Step::Cue {
                cue: Cue::Lift,
                at: frame,
            }),
        ],
    )
}

/// 오르는 바구니의 지키기가 시작될 때(`GuardBeat::Lift`, T4): 말벌 떼 — 수수가 외치고, 위에서 오는 곁가지를 일러 준다.
pub fn lift_wasps(w: &World) -> Cutscene {
    use Face::Worried as Wo;
    scene(
        w,
        vec![
            s(Speaker::Susu, Wo, |s| s.canopy6_10),
            s(Speaker::Susu, Wo, |s| s.canopy6_11),
        ],
    )
}

/// 첫 오름을 지켜 냈다(C-6 끝): 줄 하나가 갉혔으면(`held`가 아니면) 둘째 줄이 잡았다는 말 먼저 → 바구니가 꼭대기에 닿는다 →
/// 수수가 눈을 감고. 장면 끝의 `Cue::Lift`가 꼭대기에 내린다(거기 서면 `Fact::Summit`).
pub fn lift_arrive(w: &World, held: bool) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::Susu;
    let mut beats = Vec::new();
    if !held {
        beats.push(s(Susu, Wo, |s| s.canopy6_frayed));
    }
    beats.extend([
        n(|s| s.canopy6_n4),
        s(Susu, N, |s| s.canopy6_12),
        Beat::Do(Step::Cue {
            cue: Cue::Lift,
            at: w.player.pos,
        }),
    ]);
    scene(w, beats)
}

/// C-7 꼭대기(`lift` 끝, 0411 · 그림 0484): 숲이 발밑에 — 일러스트 「꼭대기에서 내려다본 숲」 위에서 언덕·물빛·빛깔이
/// 다른 둥근 터를 보고("저긴 뭐야?"), 월드로 돌아와 까치가 떨군 끈 달린 나무 조각 — 포포는 값표라 하고 도토는 묻는 자리
/// 표시라 한다. 끝에 도토가 둥근 터를 볼 때 카메라가 월드의 먼 터로 갔다가 돌아온다. 하미·도토·수수는 꼭대기 바구니
/// 곁에 서 있다(`World::top_crew`).
pub fn lift_top(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Hami, Mari, Nail, Popo};
    let mut beats = vec![Beat::Do(Step::Hush(true))];
    beats.extend(super::cut_to(Some(Illust::CanopyTop)).map(Beat::Do));
    beats.extend([
        n(|s| s.canopy7_n1),
        n(|s| s.canopy7_n2),
        s(Nail, N, |s| s.canopy7_1),
        s(Hami, N, |s| s.canopy7_2),
    ]);
    beats.extend(super::cut_to(None).map(Beat::Do));
    beats.extend([
        Beat::Do(Step::Hush(false)),
        n(|s| s.canopy7_n3),
        s(Mari, N, |s| s.canopy7_3),
        n(|s| s.canopy7_n4),
        s(Popo, H, |s| s.canopy7_4),
        n(|s| s.canopy7_n5),
        s(Doto, N, |s| s.canopy7_5),
        s(Popo, Wo, |s| s.canopy7_6),
        s(Doto, N, |s| s.canopy7_7),
        s(Popo, Wo, |s| s.canopy7_8),
    ]);
    // 도토가 둥근 터를 본다 — 월드의 먼 터(`draw_far_clearing`)로 카메라가 갔다 온다. 터는 꼭대기 지도의 아래 끝이라
    // 카메라가 멈춘 화면에서 아래쪽(내레이션 어둠 띠 자리)에 온다 — 이 줄은 띠 없이 글만(0487).
    let far = w.far_clearing_at();
    if let Some(q) = far {
        beats.push(pan(Some(q), 1.6));
    }
    beats.push(if far.is_some() {
        n_bare(|s| s.canopy7_n6)
    } else {
        n(|s| s.canopy7_n6)
    });
    if far.is_some() {
        beats.push(pan(None, 1.2));
    }
    scene(w, beats)
}

/// 길잡이 도토(C-3 뒤): 묶을 차례의 자리를 일러 준다 — 다 묶은 뒤는 틀 앞의 수수 이야기.
pub fn doto_chat(w: &World) -> Cutscene {
    let l = &w.adv.lore;
    let text: Tr = if l.stage("knots") == crate::ventures::Stage::Done {
        |s| s.doto_k3
    } else {
        match l.knots_part() {
            0 => |s| s.doto_k0,
            1 => |s| s.doto_k1,
            _ => |s| s.doto_k2,
        }
    };
    talk(w, &[(Speaker::Doto, text, Face::Normal)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-2(0406): 수수는 말하기 전에 줄기 곁에 선다(그 배우 번호로 — 빈 번호가 남지 않는다), 끝은 둥지의 번쩍.
    #[test]
    fn quarrel_shows_susu_before_she_speaks_and_ends_on_the_nest() {
        let w = World::wild(crate::wild::BOUGHS, Some('1'));
        let c = quarrel(&w);
        let susu = c
            .actors
            .iter()
            .position(|a| a.name == i18n::s().name_susu)
            .expect("수수 배우");
        let show = c
            .steps
            .iter()
            .position(|st| matches!(st, Step::Show { actor, .. } if *actor == susu))
            .expect("수수가 선다");
        let speak = c
            .steps
            .iter()
            .position(|st| matches!(st, Step::Say { actor, .. } if *actor == susu))
            .expect("수수가 말한다");
        assert!(show < speak);
        assert!(c
            .steps
            .iter()
            .all(|st| !matches!(st, Step::Show { actor, .. } if *actor == usize::MAX)));
        assert!(c.steps.iter().any(|st| matches!(
            st,
            Step::Cue {
                cue: Cue::NestGlint,
                ..
            }
        )));
    }

    /// C-3(M6): 장면마다 말이 있고, 시작은 도토가 첫 말뚝을 비추며 일러 준다 · 끝은 옛 승강대 틀로 간다.
    #[test]
    fn knots_scenes_speak_and_pan_to_their_places() {
        let w = World::wild(crate::wild::BOUGHS, Some(crate::lore::DOTO_MARK));
        let says = |c: &Cutscene| {
            c.steps
                .iter()
                .filter(|st| matches!(st, Step::Say { .. }))
                .count()
        };
        let pans_to = |c: &Cutscene, q: Vec2| {
            c.steps
                .iter()
                .any(|st| matches!(st, Step::Pan { to: Some(t), .. } if t.distance(q) < 1.0))
        };
        let open = knots_open(&w);
        assert!(says(&open) >= 6);
        assert!(pans_to(
            &open,
            w.wild_mark(crate::wild::KNOT_MARKS[0]).unwrap()
        ));
        for part in 0..3 {
            assert!(says(&knot_begin(&w, part)) >= 1);
        }
        assert_eq!(says(&knot_tied(&w, 1, true)), 1);
        assert_eq!(says(&knot_tied(&w, 2, false)), 2);
        let end = knots_end(&w);
        assert!(says(&end) >= 4);
        assert!(pans_to(&end, w.lift_frame_at().unwrap()));
        assert_eq!(says(&doto_chat(&w)), 1);
    }

    /// C-4·C-5(0410): 둥지로 카메라, 이름 카드는 내외 한 장, 마리와 모리가 둘 다 말한다(초상화가 있는 화자).
    #[test]
    fn magpie_scenes_card_the_pair_and_both_speak() {
        let w = World::wild(crate::wild::TOP, Some('2'));
        let nest = w.keeper.expect("꼭대기 둥지").nest;
        for c in [magpie_open(&w), magpie_bargain(&w)] {
            assert!(c
                .steps
                .iter()
                .any(|st| matches!(st, Step::Pan { to: Some(t), .. } if t.distance(nest) < 1.0)));
            for name in [i18n::s().name_mari, i18n::s().name_mori] {
                let who = c.actors.iter().position(|a| a.name == name).expect(name);
                assert!(c.actors[who].portrait.is_some());
                assert!(c
                    .steps
                    .iter()
                    .any(|st| matches!(st, Step::Say { actor, .. } if *actor == who)));
            }
        }
        let cards = magpie_open(&w)
            .steps
            .iter()
            .filter(|st| matches!(st, Step::Card { name, .. } if *name == i18n::s().name_magpies))
            .count();
        assert_eq!(cards, 1);
    }

    /// C-7(0484): 일러스트 「꼭대기에서 내려다본 숲」 위에서 둥근 터를 묻고, 까치가 나무 조각을 떨구기 전에 월드로 돌아온다.
    #[test]
    fn lift_top_looks_down_over_the_illustration() {
        let w = World::wild(crate::wild::TOP, Some(crate::wild::LIFT_TOP));
        let c = lift_top(&w);
        let at = |f: &dyn Fn(&Step) -> bool| c.steps.iter().position(f);
        let told = |t: Tr| at(&|s| matches!(s, Step::Narrate(n) if i18n::tr(*n) == i18n::tr(t)));
        let open = at(&|s| matches!(s, Step::Illust(Some(Illust::CanopyTop)))).expect("그림");
        let close = at(&|s| matches!(s, Step::Illust(None))).expect("월드로");
        let seen = told(|s| s.canopy7_n2).expect("둥근 터");
        let drop = told(|s| s.canopy7_n3).expect("나무 조각");
        assert!(open < seen && seen < close && close < drop);
        // 끝줄(0487): 카메라가 화면 아래쪽의 먼 터로 가 있는 동안의 해설은 어둠 띠 없이 — 띠가 터를 덮었다.
        let far =
            at(&|s| matches!(s, Step::NarrateBare(n) if i18n::tr(*n) == i18n::s().canopy7_n6))
                .expect("먼 터를 보는 줄");
        assert!(matches!(c.steps[far - 1], Step::Pan { .. }) && far > drop);
    }

    /// C-6·C-6 끝(0411): 장면은 `Cue::Lift`로 끝난다 — 그 장면이 바구니로 옮긴다(앞에 끝나면 바구니에 못 탄다).
    #[test]
    fn lift_scenes_end_on_the_basket() {
        let w = World::wild(crate::wild::BOUGHS, Some('1'));
        for c in [lift_open(&w), lift_arrive(&w, true), lift_arrive(&w, false)] {
            assert!(matches!(
                c.steps.last(),
                Some(Step::Cue { cue: Cue::Lift, .. })
            ));
        }
    }
}

/// C-8(0414): 돌아온 길머리. 선반 곁 고리에 윗마을의 방울이 걸려 있다 — 라미가 묻고, 포포가 "돌아오면 치자"며 한 번 친다.
/// 수수·도토의 한마디 뒤 둘은 마을로 걸어 나간다(`hill::walk_out`). 기록(`lore::CANOPY_HOME_KEY`)은 앱이 장면을 지은 뒤 적는다.
pub fn home(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Nail, Popo, Rami, Susu};
    let bell = w.bell_here().unwrap_or(w.player.pos);
    let beats = vec![
        Beat::Do(Step::Face {
            actor: 0,
            dir: bell - w.player.pos,
        }),
        pan(Some(bell), 0.8),
        n(|s| s.canopy8_n1),
        s(Rami, N, |s| s.canopy8_1),
        s(Nail, N, |s| s.canopy8_2),
        s(Popo, H, |s| s.canopy8_3),
        Beat::Do(Step::Cue {
            cue: Cue::Bell,
            at: bell,
        }),
        Beat::Do(Step::Wait(0.9)),
        n(|s| s.canopy8_n2),
        pan(None, 0.6),
        s(Susu, Wo, |s| s.canopy8_4),
        s(Doto, H, |s| s.canopy8_5),
        s(Susu, N, |s| s.canopy8_6),
    ];
    let mut c = scene(w, beats);
    super::hill::walk_out(
        &mut c,
        w,
        &[
            (
                Folk::Susu,
                i18n::s().name_susu,
                Some(Sprite::Critter(crate::art::SUSU_ROW)),
                110.0,
            ),
            (Folk::Doto, i18n::s().name_doto, None, 120.0),
        ],
    );
    c
}
