//! 장면을 짜는 작은 틀(0336·0342): 말(`s`)·내레이션(`n`)·몸짓(`Beat::Do`)을 차례로 늘어놓으면 말하는 이가 나오는 차례대로 배우가 된다.

use super::*;

pub(super) enum Beat {
    Say(Speaker, Face, Tr),
    Do(Step),
}

pub(super) fn s(who: Speaker, face: Face, text: Tr) -> Beat {
    Beat::Say(who, face, text)
}

pub(super) fn n(text: Tr) -> Beat {
    Beat::Do(Step::Narrate(text))
}

/// 말하는 이웃은 나오는 차례대로 배우가 된다(`talk`와 같은 틀), 배우 0은 늘 플레이어.
pub(super) fn scene(w: &World, beats: Vec<Beat>) -> Cutscene {
    let mut order = vec![Speaker::Nail];
    for b in &beats {
        if let Beat::Say(who, ..) = b {
            if !order.contains(who) {
                order.push(*who);
            }
        }
    }
    let actors = order.iter().map(|s| speaker_actor(w, *s)).collect();
    let steps = beats
        .into_iter()
        .map(|b| match b {
            Beat::Say(who, face, text) => say(
                order.iter().position(|s| *s == who).unwrap_or(0),
                face,
                text,
            ),
            Beat::Do(step) => step,
        })
        .collect();
    Cutscene::new(actors, steps)
}

/// 나일을 그 자리로 옮긴다: 어두운 동안이면 순간 이동, 밝으면 걷는다.
pub(super) fn walk(to: Vec2, speed: f32) -> Beat {
    Beat::Do(Step::Move {
        actor: 0,
        to,
        speed,
    })
}

pub(super) fn pan(to: Option<Vec2>, secs: f32) -> Beat {
    Beat::Do(Step::Pan { to, secs })
}
