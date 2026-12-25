//! 장면을 짜는 작은 틀(0336·0342): 말(`s`)·내레이션(`n`)·몸짓(`Beat::Do`)을 차례로 늘어놓으면 말하는 이가 나오는 차례대로 배우가 된다.

use super::*;

pub(super) enum Beat {
    Say(Speaker, Face, Tr),
    Do(Step),
    /// 물음과 답(0443): 말하는 이·얼굴·물음, 답마다 (답 글, 고르면 이어지는 장면).
    Choose(Speaker, Face, Tr, Vec<(Tr, Vec<Beat>)>),
}

pub(super) fn s(who: Speaker, face: Face, text: Tr) -> Beat {
    Beat::Say(who, face, text)
}

pub(super) fn n(text: Tr) -> Beat {
    Beat::Do(Step::Narrate(text))
}

/// 어둠 띠 없는 내레이션(`Step::NarrateBare`, 0487) — 카메라가 화면 아래쪽의 무엇을 보여 주는 줄에.
pub(super) fn n_bare(text: Tr) -> Beat {
    Beat::Do(Step::NarrateBare(text))
}

/// 말하는 차례(갈래 안까지): 배우 0은 늘 플레이어.
fn speakers(beats: &[Beat], order: &mut Vec<Speaker>) {
    for b in beats {
        match b {
            Beat::Say(who, ..) | Beat::Choose(who, ..) => {
                if !order.contains(who) {
                    order.push(*who);
                }
            }
            Beat::Do(_) => {}
        }
        if let Beat::Choose(_, _, _, answers) = b {
            for (_, branch) in answers {
                speakers(branch, order);
            }
        }
    }
}

fn order_of(beats: &[Beat]) -> Vec<Speaker> {
    let mut order = vec![Speaker::Nail];
    speakers(beats, &mut order);
    order
}

fn to_steps(beats: Vec<Beat>, order: &[Speaker]) -> Vec<Step> {
    let actor = |who: Speaker| order.iter().position(|s| *s == who).unwrap_or(0);
    beats
        .into_iter()
        .map(|b| match b {
            Beat::Say(who, face, text) => say(actor(who), face, text),
            Beat::Do(step) => step,
            Beat::Choose(who, face, ask, answers) => Step::Choose {
                actor: actor(who),
                face,
                ask,
                answers: answers
                    .into_iter()
                    .map(|(t, branch)| (t, to_steps(branch, order)))
                    .collect(),
            },
        })
        .collect()
}

/// 말하는 이웃은 나오는 차례대로 배우가 된다(`talk`와 같은 틀), 배우 0은 늘 플레이어.
pub(super) fn scene(w: &World, beats: Vec<Beat>) -> Cutscene {
    let order = order_of(&beats);
    let actors = order.iter().map(|s| speaker_actor(w, *s)).collect();
    let steps = to_steps(beats, &order);
    Cutscene::new(actors, steps)
}

/// `scene`이 그 화자에게 줄 배우 번호(배우 0은 플레이어, 나머지는 처음 말하는 차례) — 말하기 전에 몸을 세울 때(`Step::Show`).
pub(super) fn actor_of(beats: &[Beat], who: Speaker) -> usize {
    order_of(beats).iter().position(|s| *s == who).unwrap_or(0)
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
