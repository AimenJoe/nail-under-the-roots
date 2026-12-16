//! 2장 바람 너머의 장면(M8, `docs/chapter-2/script.md` B-1·B-2 — 0432·0433). 대사는 i18n의 `beyond*`·`momo_b*` 줄.
//!
//! - `offmap`: B-1 — 오르막의 첫 줄 앞에 섰다(앱이 `offmap`을 먼저 시작해 모모가 고개 밑에 앉는다). 라미 지도는 여기서
//!   끝나고, 포포가 줄을 만져 본다 — 처음 그 씨앗에 묻어 있던 실. 카메라가 고개 밑 바위에 기댄 모모에게 갔다 온다.
//! - `crossed`: B-1 끝 — 첫 줄을 건넜다(앱이 `offmap`을 끝낸다). 포포의 한마디: 줄 위에선 버티지 말고 잦아들 때.
//! - `momo_chat`: 고개 밑의 모모(차례로).
//! - `caught`: B-2 — 가운데 띠의 고치 셋 곁(앱이 `caught`를 먼저 시작한다). 여행자가 내려 달라 하고, 새끼 거미가 내려온다 —
//!   장면이 닫히면 곧 지키기(0433).
//! - `freed`: B-2 끝 — 셋이 다 풀렸다(앱이 `caught`를 끝낸다). 위의 큰 분은 날마다 물을 갖다줬다.
//!
//! 포포·모모의 몸은 월드가 그린다(배우는 말만 한다).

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
