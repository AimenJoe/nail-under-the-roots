//! 2장 바람 너머의 장면(M8, `docs/chapter-2/script.md` B-1·B-2 — 0432·0433). 대사는 i18n의 `beyond*`·`momo_b*` 줄.
//!
//! - `offmap`: B-1 — 오르막의 첫 줄 앞에 섰다(앱이 `offmap`을 먼저 시작해 모모가 고개 밑에 앉는다). 라미 지도는 여기서
//!   끝나고, 포포가 줄을 만져 본다 — 처음 그 씨앗에 묻어 있던 실. 카메라가 고개 밑 바위에 기댄 모모에게 갔다 온다.
//! - `crossed`: B-1 끝 — 첫 줄을 건넜다(앱이 `offmap`을 끝낸다). 포포의 한마디: 줄 위에선 버티지 말고 잦아들 때.
//! - `momo_chat`: 고개 밑의 모모(차례로).
//! - `caught`: B-2 — 가운데 띠의 고치 셋 곁(앱이 `caught`를 먼저 시작한다). 여행자가 내려 달라 하고, 새끼 거미가 내려온다 —
//!   장면이 닫히면 곧 지키기(0433).
//! - `freed`: B-2 끝 — 셋이 다 풀렸다(앱이 `caught`를 끝낸다). 위의 큰 분은 날마다 물을 갖다줬다.
//! - `gather`: B-3 — 고개 밑 야영에서 쉬었다(앱이 `gather`를 먼저 시작해 모닥불 둘레에 사람들이 선다, 0436). 라미·미루·수수·
//!   까치 내외가 차례로 한마디, 푸른 깃이 바람에 실려 오고, 콩이가 걸어 올라온다. "왜 다 왔어?" — "네가 우리 데 왔었잖아."
//! - `gathered`: B-3 뒤 모인 사람에게 말을 걸면, 올라와서 한 말을 다시(까치 내외는 셋의 흥정, 콩이는 모모와 투닥).
//!
//! 포포·모모와 모인 사람들의 몸은 월드가 그린다(배우는 말만 한다).

use super::beat::{n, pan, s, scene};
use super::*;
use crate::lore::Folk;

fn momo_at(w: &World) -> Option<Vec2> {
    w.folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Momo)
        .map(|(_, q)| q)
}

/// B-1: 오르막. 바람이 세다. 바위와 바위 사이에 팽팽한 줄. 포포가 줄을 만지고 — 막는 실이다. 고개 밑엔 모모.
pub fn offmap(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Momo, Nail, Popo};
    let rope = w.first_rope().map(|(a, b)| (a + b) / 2.0);
    let mut beats = Vec::new();
    if let Some(q) = rope {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        n(|s| s.beyond1_n1),
        s(Popo, Wo, |s| s.beyond1_1),
        n(|s| s.beyond1_n2),
        s(Popo, N, |s| s.beyond1_2),
        s(Nail, N, |s| s.beyond1_3),
        s(Popo, N, |s| s.beyond1_4),
        s(Nail, N, |s| s.beyond1_5),
        s(Popo, Wo, |s| s.beyond1_6),
    ]);
    if let Some(q) = momo_at(w) {
        beats.push(pan(Some(q), 1.6));
        beats.push(n(|s| s.beyond1_n3));
        beats.push(s(Momo, H, |s| s.beyond1_7));
    }
    beats.push(pan(None, 1.2));
    scene(w, beats)
}

/// B-1 끝: 첫 줄을 건넜다.
pub fn crossed(w: &World) -> Cutscene {
    use Face::Happy as H;
    use Speaker::Popo;
    scene(w, vec![s(Popo, H, |s| s.beyond_cross)])
}

/// 고개 밑 바위에 기대앉은 모모(차례로).
pub fn momo_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 2] = [(|s| s.momo_b1, Face::Normal), (|s| s.momo_b2, Face::Happy)];
    let (text, face) = LINES[turn % LINES.len()];
    talk(w, &[(Speaker::Momo, text, face)])
}

/// B-2: 오르막 가운데. 줄마다 씨앗·깃털·마른 잎, 고치처럼 매달린 작은 것 셋 — 여행자가 내려 달라 한다. 새끼 거미가 내려온다.
pub fn caught(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo, Traveler};
    let mut beats = Vec::new();
    if let Some(q) = w.wild_mark(crate::wild::GUARD_MARK) {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        n(|s| s.caught1_n1),
        s(Traveler(0), Wo, |s| s.caught1_1),
        s(Nail, N, |s| s.caught1_2),
        s(Traveler(1), Wo, |s| s.caught1_3),
        n(|s| s.caught1_n2),
        s(Popo, Wo, |s| s.caught1_4),
        pan(None, 0.6),
    ]);
    scene(w, beats)
}

/// B-2 끝: 셋이 다 풀렸다 — 위의 큰 분이 묶으면서 "넘어가면 못 돌아온다"고, 날마다 물을 갖다줬다.
pub fn freed(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Popo, Traveler};
    let mut beats = Vec::new();
    if let Some(q) = w.wild_mark(crate::wild::GUARD_MARK) {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        n(|s| s.caught2_n1),
        s(Traveler(2), N, |s| s.caught2_1),
        s(Popo, Wo, |s| s.caught2_2),
        s(Traveler(0), Wo, |s| s.caught2_3),
        pan(None, 0.6),
    ]);
    scene(w, beats)
}

fn folk_at(w: &World, who: Folk) -> Option<Vec2> {
    w.folk_here()
        .into_iter()
        .find(|(f, _)| *f == who)
        .map(|(_, q)| q)
}

/// B-3: 고개 밑 야영 자리. 쉬고 나면 발소리 — 하나씩 올라와 모닥불 둘레에 선다(서는 자리는 기록이 정한다, `lore::STANDS`).
pub fn gather(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Kongi, Mari, Miru, Momo, Mori, Nail, Popo, Rami, Susu};
    let mut beats = vec![n(|s| s.gather_n1)];
    if let Some(q) = folk_at(w, Folk::Rami) {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        s(Rami, N, |s| s.gather_1),
        s(Miru, H, |s| s.gather_2),
        s(Susu, Wo, |s| s.gather_3),
    ]);
    if let Some(q) = folk_at(w, Folk::Mari) {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        s(Mari, N, |s| s.gather_4),
        s(Popo, N, |s| s.gather_5),
        s(Mori, N, |s| s.gather_6),
        n(|s| s.gather_n2),
    ]);
    if let Some(q) = folk_at(w, Folk::Doto) {
        beats.push(pan(Some(q), 0.8));
    }
    beats.push(s(Doto, H, |s| s.gather_7));
    if let Some(q) = folk_at(w, Folk::Kongi) {
        beats.push(pan(Some(q), 1.0));
    }
    beats.extend([
        n(|s| s.gather_n3),
        s(Kongi, N, |s| s.gather_8),
        s(Momo, H, |s| s.gather_9),
        s(Kongi, N, |s| s.gather_10),
        pan(None, 0.8),
        s(Nail, Wo, |s| s.gather_11),
        s(Miru, H, |s| s.gather_12),
    ]);
    scene(w, beats)
}

/// B-3 뒤 모인 사람(바람 너머 — 야영 둘레·고개의 말뚝 곁): 올라와서 한 말을 다시.
pub fn gathered(w: &World, who: Folk) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Kongi, Mari, Miru, Momo, Mori, Popo, Rami, Susu};
    let lines: &[(Speaker, Tr, Face)] = match who {
        Folk::Rami => &[(Rami, |s| s.gather_1, N)],
        Folk::Miru => &[(Miru, |s| s.gather_2, H)],
        Folk::Susu => &[(Susu, |s| s.gather_3, Wo)],
        Folk::Mari | Folk::Mori => &[
            (Mari, |s| s.gather_4, N),
            (Popo, |s| s.gather_5, N),
            (Mori, |s| s.gather_6, N),
        ],
        Folk::Doto => &[(Doto, |s| s.gather_7, H)],
        Folk::Kongi => &[
            (Kongi, |s| s.gather_8, N),
            (Momo, |s| s.gather_9, H),
            (Kongi, |s| s.gather_10, N),
        ],
        _ => &[(Miru, |s| s.gather_12, H)],
    };
    talk(w, lines)
}
