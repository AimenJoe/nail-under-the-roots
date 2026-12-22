//! 새 사람들의 등불(2장 S7b G3, 0472)의 장면: 빈 등불 곁에서 포포가 묻고 → 나눠 주면 그 자리에서 불이 밝아지고
//! (`Cue::RoadLamp`) 이름 카드와 그 사람의 짧은 이야기. 앨범에서 다시 볼 때는 물음 없이 `lamp_scene`.

use super::beat::{s, scene, walk, Beat};
use super::*;
use crate::road_lamps as rl;

/// 빈 역할을 메운 Naïl의 한마디(0475): 모모·도토·콩이가 맡던 자리마다 하나.
pub fn nail_stand(w: &World) -> Cutscene {
    let line: Tr = match w.adv.region {
        Some(crate::wild::PASS) => |s| s.walk_nail_post,
        r if crate::lore::site_of(r) == Some(crate::atlas::WATER) => |s| s.walk_nail_pond,
        r if crate::lore::site_of(r) == Some(crate::atlas::CANOPY) => |s| s.walk_nail_boughs,
        _ => |s| s.walk_nail_pass,
    };
    talk(w, &[(Speaker::NailHome, line, Face::Normal)])
}

/// 물음: `have` = 지금 낼 수 있는 반딧불(마을에 모은 것 + 들고 있는 것). 모자라면 답이 "다음에" 하나뿐 — 눌러 보고 아는 게
/// 아니라 답 판의 첫 줄(값·가진 것)로 안다.
pub fn road_lamp_ask(w: &World, i: usize, have: u32) -> Option<Cutscene> {
    let (_, at, lit) = w.road_lamp()?;
    let cost = rl::cost(lit)?;
    let r = &rl::ALL[i];
    let stage = lit as usize;
    let mut answers: Vec<(Tr, Vec<Beat>)> = Vec::new();
    if have >= cost {
        let mut story = vec![
            Beat::Do(Step::Cue {
                cue: Cue::RoadLamp,
                at,
            }),
            Beat::Do(Step::Wait(0.6)),
            Beat::Do(Step::Card {
                name: i18n::tr(r.name),
                sub: r.scenes[stage].title,
                secs: 2.0,
            }),
        ];
        story.extend(
            rl::lines(i, stage)
                .into_iter()
                .map(|(who, t, f)| s(who, f, t)),
        );
        answers.push((|s| s.wl_yes, story));
    }
    answers.push((|s| s.wl_no, Vec::new()));
    let ask: Tr = match (have >= cost, stage) {
        (false, _) => |s| s.wl_poor,
        (true, 0) => |s| s.wl_ask1,
        (true, _) => |s| s.wl_ask2,
    };
    // 등불을 가리고 서 있으면 한 걸음 비켜선 뒤에 묻는다 — 불이 켜지는 것이 보이게.
    let mut beats: Vec<Beat> = Vec::new();
    if let Some(q) = w.lamp_aside() {
        beats.push(walk(q, 60.0));
        beats.push(Beat::Do(Step::Wait(0.1)));
    }
    beats.push(Beat::Choose(Speaker::Popo, Face::Normal, ask, answers));
    let mut c = scene(w, beats).asking(Ask::RoadLamp(i as u8));
    c.note = Some(crate::i18n::fill(i18n::s().wl_cost, &[&cost, &have]));
    Some(c)
}
