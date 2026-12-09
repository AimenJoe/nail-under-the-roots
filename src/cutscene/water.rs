//! 2장 물가 숲의 장면(M5, `docs/chapter-2/script.md` W-1·W-2). 대사는 i18n의 `water*` 줄, 장면은 여기서 짠다.
//!
//! - `miru_first`: W-1 — 아랫마을 어귀, 누운 배 곁의 나루지기 미루와 처음(`dry`가 시작된다 — 읽을 것 셋이 열린다).
//!   바위 밑 물소리 뒤에 카메라가 물 없는 나룻가의 모모로 갔다가 돌아온다. 그 뒤는 `miru_chat`·`momo_chat`의 한마디.
//! - `reading`: W-2 — 포포의 읽기(웅덩이 · 물고기 · 바위 밑 소리). 몸짓은 월드가 이미 했다(`World::reading`), 여기는 말만.
//!   셋을 다 읽은 그 읽기 끝에 한마디 더(어느 것이 마지막이든) — 그때 `dry`가 끝난다(앱 `read_done`).
//!
//! 미루·모모·포포의 몸은 월드가 그린다(배우는 말만 한다).

use super::beat::{n, pan, s, scene, Beat};
use super::*;
use crate::lore::{self, Folk};

/// W-1: 마른 개울 가. 미루가 모로 누운 배 밑을 들여다보다가 돌아본다.
pub fn miru_first(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Miru, Momo, Nail, Popo};
    let momo = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Momo)
        .map(|(_, q)| q);
    let mut beats = vec![
        Beat::Do(Step::Card {
            name: i18n::s().name_miru,
            sub: |s| s.card_miru,
            secs: 2.2,
        }),
        s(Miru, Wo, |s| s.water1_1),
        s(Nail, N, |s| s.water1_2),
        s(Miru, D, |s| s.water1_3),
        s(Popo, N, |s| s.water1_4),
        s(Miru, Wo, |s| s.water1_5),
        n(|s| s.water1_n1),
        s(Nail, Wo, |s| s.water1_6),
        s(Miru, D, |s| s.water1_7),
    ];
    // 물 없는 나룻가의 모모(먼저 와 있었다): 카메라가 갔다가 돌아온다. 모모가 없는 기록이면(개발 판) 말만.
    if let Some(q) = momo {
        beats.push(pan(Some(q), 1.2));
    }
    beats.extend([
        n(|s| s.water1_n2),
        s(Momo, H, |s| s.water1_8),
        s(Popo, Wo, |s| s.water1_9),
        s(Momo, N, |s| s.water1_10),
    ]);
    if momo.is_some() {
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// 미루의 한마디(W-1 뒤): 말 걸 때마다 차례로. 셋을 다 읽기 전엔 애를 태우고, 읽은 뒤엔 위를 가리킨다.
pub fn miru_chat(w: &World, turn: usize) -> Cutscene {
    use crate::ventures::Stage;
    const WAIT: [(Tr, Face); 2] = [
        (|s| s.miru_c1, Face::Worried),
        (|s| s.miru_c2, Face::Normal),
    ];
    const UP: [(Tr, Face); 2] = [
        (|s| s.miru_u1, Face::Determined),
        (|s| s.miru_u2, Face::Happy),
    ];
    let lines: &[(Tr, Face)] = if w.adv.lore.stage("dry") == Stage::Done {
        &UP
    } else {
        &WAIT
    };
    let (text, face) = lines[turn % lines.len()];
    talk(w, &[(Speaker::Miru, text, face)])
}

/// 물 없는 나룻가의 모모: 낚싯대를 드리우고 기다린다(차례로).
pub fn momo_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 2] = [(|s| s.momo_w1, Face::Normal), (|s| s.momo_w2, Face::Happy)];
    let (text, face) = LINES[turn % LINES.len()];
    talk(w, &[(Speaker::Momo, text, face)])
}

/// W-2: 포포의 읽기. 바위 밑 소리에서 포포가 한 번 틀리고(비 — 하늘은 맑다) 스스로 고친다.
pub fn reading(w: &World, read: usize, set_done: bool) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    let mut beats = if read == lore::DRY[0] {
        vec![s(Popo, N, |s| s.water2_pool)]
    } else if read == lore::DRY[1] {
        vec![s(Popo, N, |s| s.water2_fish)]
    } else {
        vec![
            s(Popo, H, |s| s.water2_r1),
            s(Nail, N, |s| s.water2_r2),
            s(Popo, Wo, |s| s.water2_r3),
            s(Popo, Wo, |s| s.water2_r4),
        ]
    };
    if set_done {
        beats.push(s(Nail, N, |s| s.water2_done1));
        beats.push(s(Popo, H, |s| s.water2_done2));
    }
    scene(w, beats)
}
