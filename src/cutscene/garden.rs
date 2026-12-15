//! 2장 잊힌 정원의 장면(M7, `docs/chapter-2/script.md` G-1 — 0417). 대사는 i18n의 `garden*`·`doto_g*` 줄.
//!
//! - `trail_open`: G-1 — 돌담 어귀에 처음 섰다(앱이 `trail`을 먼저 시작해 도토가 돌담 앞에 선다). 풀에 묻힌 정원의 일러스트에서
//!   시작해, 도토가 흙을 알아보고, 카메라가 꼬리표 꽂힌 심는 자리로 갔다 온다.
//! - `sown`: G-1 끝 — 세 곳의 씨앗을 다 심어 돌담 틈의 덩굴이 다 섰다(앱이 `trail`을 끝낸다).
//! - `doto_chat`: 심는 동안 돌담 앞의 도토(들고 있는 씨앗이 있나로 두 줄).
//!
//! 도토·포포의 몸은 월드가 그린다(배우는 말만 한다).

use super::beat::{n, pan, s, scene, Beat};
use super::*;
use crate::illust::Illust;
use crate::lore::Folk;

fn doto_at(w: &World) -> Option<Vec2> {
    w.folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Doto)
        .map(|(_, q)| q)
}

/// 꼬리표 자리 셋의 한가운데(카메라).
fn beds_mid(w: &World) -> Option<Vec2> {
    let beds = w.trail_beds();
    (!beds.is_empty()).then(|| beds.iter().map(|(q, _)| *q).sum::<Vec2>() / beds.len() as f32)
}

/// G-1: 숲 속. 세 곳의 풀이 뒤섞여 자라고, 풀에 묻힌 돌담. 도토가 돌담 앞에 서서 흙을 알아본다.
pub fn trail_open(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Nail, Popo};
    let doto = doto_at(w);
    let beds = beds_mid(w);
    let mut beats: Vec<Beat> = super::cut_to(Some(Illust::GardenBuried))
        .map(Beat::Do)
        .into_iter()
        .chain([n(|s| s.garden1_n1), n(|s| s.garden1_n2)])
        .chain(super::cut_to(None).map(Beat::Do))
        .collect();
    beats.extend([s(Popo, Wo, |s| s.garden1_1), s(Nail, N, |s| s.garden1_2)]);
    if let Some(q) = doto {
        beats.push(pan(Some(q), 0.9));
    }
    beats.extend([
        n(|s| s.garden1_n3),
        s(Doto, N, |s| s.garden1_3),
        s(Doto, N, |s| s.garden1_4),
        s(Popo, Wo, |s| s.garden1_5),
        s(Doto, N, |s| s.garden1_6),
    ]);
    if let Some(q) = beds {
        beats.push(pan(Some(q), 0.9));
    }
    beats.extend([
        n(|s| s.garden1_n4),
        s(Nail, N, |s| s.garden1_7),
        s(Doto, N, |s| s.garden1_8),
        s(Popo, H, |s| s.garden1_9),
        pan(None, 0.8),
    ]);
    scene(w, beats)
}

/// G-1 끝: 돌담 틈의 덩굴이 다 서서 담을 넘는 길이 됐다. 여기는 여러 곳의 씨앗이 모이던 데다.
pub fn sown(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Doto, Popo};
    let gap = w.trail_gap();
    let mut beats = Vec::new();
    if let Some(q) = gap {
        beats.push(pan(Some(q), 0.8));
    }
    beats.extend([
        n(|s| s.garden1_n5),
        s(Doto, H, |s| s.garden1_10),
        s(Popo, H, |s| s.garden1_11),
        s(Doto, N, |s| s.garden1_12),
    ]);
    if gap.is_some() {
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// 심는 동안 돌담 앞의 도토: 아직 든 씨앗이 없으면 무더기를, 들고 있으면 꼬리표를 가리킨다.
pub fn doto_chat(w: &World) -> Cutscene {
    let holding = w
        .sowing
        .is_some_and(|s| s.seeds.contains(&crate::vines::Seed::Carried));
    let text: Tr = if holding {
        |s| s.doto_g1
    } else {
        |s| s.doto_g0
    };
    talk(w, &[(Speaker::Doto, text, Face::Normal)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G-1: 그림에서 시작하고 도토가 말한다.
    #[test]
    fn g1_opens_on_the_buried_garden_and_doto_speaks() {
        let w = World::wild(crate::wild::GARDEN, Some('1'));
        let c = trail_open(&w);
        assert!(c
            .steps
            .iter()
            .take(3)
            .any(|st| matches!(st, Step::Illust(Some(Illust::GardenBuried)))));
        let says = c
            .steps
            .iter()
            .filter(|st| matches!(st, Step::Say { .. }))
            .count();
        assert_eq!(says, 9);
    }
}
