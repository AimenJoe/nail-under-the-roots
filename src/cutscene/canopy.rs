//! 2장 수관 마을의 장면(M6, `docs/chapter-2/script.md` C-1 — 0384). 대사는 i18n의 `canopy*`·`hami_*` 줄.
//!
//! - `fall`: C-1 — 밑동에서 떨어진 바구니가 보이는 데까지 오면(앱이 `fall`을 먼저 시작해 하미가 바구니 곁에 선다).
//!   카메라가 하미로 갔다가 돌아온다. 끝나면 줄기 속 옛길로 걸어 오른다(가지 층에 서면 `fall` 끝 — `Fact::Boughs`).
//! - `hami_chat`: 그 뒤의 하미(차례로 — 밑동·광장마다 다른 줄).
//! - `quarrel`: C-2(0406) — 가지 층 광장의 세 쪽과 아이, 모모, 줄기를 파고 온 수수, 쇠고리가 없다, 꼭대기의 번쩍
//!   (`Cue::NestGlint` → `Fact::NestSeen`이 `quarrel`을 끝낸다).
//! - `upper_chat`·`momo_chat`·`susu_chat`: 광장 사람들의 한마디.
//!
//! 하미·윗마을 사람·모모의 몸은 월드가 그린다(배우는 말만 한다 — 하미·윗마을 사람은 초상화가 아직 없다). 수수만은 장면 안에서
//! 줄기를 뚫고 나오는 배우로 선다(`quarrel` 끝에 월드의 수수가 같은 자리에 선다).

use super::beat::{actor_of, n, pan, s, scene, Beat};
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
    let after = w.adv.lore.stage("quarrel") == crate::ventures::Stage::Done;
    let (text, face): (Tr, Face) = match (k, after) {
        (UPPER_FIX, false) => (|s| s.canopy2_1, Face::Worried),
        (UPPER_CUT, false) => (|s| s.canopy2_2, Face::Worried),
        (UPPER_PATH, false) => (|s| s.canopy2_3, Face::Normal),
        (UPPER_FIX, true) => (|s| s.upper_c_fix, Face::Normal),
        (UPPER_CUT, true) => (|s| s.upper_c_cut, Face::Worried),
        (UPPER_PATH, true) => (|s| s.upper_c_path, Face::Normal),
        (_, false) => (|s| s.canopy2_5, Face::Normal),
        (_, true) => (|s| s.upper_c_kid, Face::Happy),
    };
    talk(w, &[(Speaker::Upper(k), text, face)])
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
}
