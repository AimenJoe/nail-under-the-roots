//! 2장 햇볕 언덕의 장면(0342, `docs/chapter-2/script.md` H-1~H-3). 대사는 i18n의 `hill*` 줄, 장면은 여기서 짠다.
//!
//! - `rami_first`: H-1 — 언덕 어귀의 라미와 처음(`tracks`가 시작된다). 그 뒤는 `rami_chat`의 한마디.
//! - `reading`: H-2 — 포포의 읽기. 몸짓(손 적시기·만지기)은 월드가 이미 했다(`World::reading`), 여기는 말만.
//!   낯선 씨앗 셋을 다 읽은 그 읽기 끝에 "다 딴 데서 왔네"(어느 씨앗이 마지막이든).
//! - `momo_first`: H-3 — 맴도는 들판의 모모(`tracks` 끝). 모모는 장면 배우로 보였다가 둥지 어귀 쪽으로 뛰어간다.
//! - `herd_open`·`herd_teach`·`herd_cheer`·`herd_end`: H-4 — 둥지 어귀의 갇힌 무리(`herd`, 0347). 모모는 동행으로
//!   월드가 그린다. 처음(말 걸기) → 둘째 물결에서 함께 치기 가르치기 → 처음 함께 치기 뒤 포포 → 지키기가 끝나면.
//!
//! 라미·포포의 몸은 월드가 그린다(배우는 말만 한다). 모모만 장면 안에서 움직인다.

use super::beat::{n, pan, s, scene, Beat};
use super::*;
use crate::lore::{self, Folk};
use crate::map::TILE;

/// H-1: 언덕 어귀. 라미가 풀 끝에서 들판 쪽을 보고 있다가 돌아본다.
pub fn rami_first(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo, Rami};
    let beats = vec![
        Beat::Do(Step::Card {
            name: i18n::s().name_rami,
            sub: |s| s.card_rami,
            secs: 2.2,
        }),
        s(Rami, Wo, |s| s.hill1_1),
        s(Nail, N, |s| s.hill1_2),
        s(Rami, D, |s| s.hill1_3),
        s(Popo, H, |s| s.hill1_4),
        s(Rami, H, |s| s.hill1_5),
        s(Nail, N, |s| s.hill1_6),
        s(Rami, N, |s| s.hill1_7),
        s(Rami, Wo, |s| s.hill1_8),
        s(Rami, Wo, |s| s.hill1_9),
        s(Popo, N, |s| s.hill1_10),
        s(Rami, Wo, |s| s.hill1_11),
        s(Rami, N, |s| s.hill1_12),
    ];
    scene(w, beats)
}

/// 라미의 한마디(H-1 뒤): 말 걸 때마다 차례로.
pub fn rami_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 3] = [
        (|s| s.rami_c1, Face::Happy),
        (|s| s.rami_c2, Face::Normal),
        (|s| s.rami_c3, Face::Determined),
    ];
    let (text, face) = LINES[turn % LINES.len()];
    talk(w, &[(Speaker::Rami, text, face)])
}

/// H-2: 포포가 읽은 것(`lore::READS` 번호). `seeds_done`이면 이 읽기로 낯선 씨앗 셋을 다 읽었다.
pub fn reading(w: &World, read: usize, seeds_done: bool) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    let mut beats = match read {
        0 => vec![s(Popo, N, |s| s.hill2_mouth)],
        1 => vec![s(Popo, N, |s| s.hill2_grass)],
        2 => vec![s(Popo, Wo, |s| s.hill2_edge)],
        _ => {
            // 맴도는 발자국: 포포가 한 번 틀린다(S5 "틀리기") — 바람이 등짐을 돌려 세우고서야 스스로 고친다.
            let at = w.npc.map_or(w.player.pos, |n| n.pos);
            vec![
                s(Popo, N, |s| s.hill2_c1),
                s(Nail, Wo, |s| s.hill2_c2),
                s(Popo, H, |s| s.hill2_c3),
                Beat::Do(Step::Cue { cue: Cue::Gust, at }),
                Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
                n(|s| s.hill2_cn),
                s(Popo, Wo, |s| s.hill2_c4),
                s(Nail, N, |s| s.hill2_c5),
                s(Popo, N, |s| s.hill2_c6),
                s(Popo, Wo, |s| s.hill2_c7),
            ]
        }
    };
    if seeds_done && read != lore::CIRCLING {
        beats.push(s(Popo, N, |s| s.hill2_seeds));
    }
    scene(w, beats)
}

/// H-3: 맴도는 들판의 모모. 바람 고리 안쪽을 가리킨 뒤, 둥지 어귀 쪽으로 먼저 뛰어간다.
pub fn momo_first(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Momo, Nail, Popo};
    let at = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Momo)
        .map_or(w.player.pos + vec2(2.0 * TILE, 0.0), |(_, q)| q);
    let ring = w
        .adv
        .region
        .and_then(|r| crate::wild::ring_center(crate::wild::REGIONS[r].rows))
        .unwrap_or(at + vec2(10.0 * TILE, -4.0 * TILE));
    let beats = vec![
        s(Momo, H, |s| s.hill3_1),
        s(Nail, Wo, |s| s.hill3_2),
        s(Momo, N, |s| s.hill3_3),
        s(Popo, N, |s| s.hill3_4),
        s(Momo, N, |s| s.hill3_5),
        Beat::Do(Step::Face {
            actor: 0,
            dir: ring - w.player.pos,
        }),
        pan(Some(ring), 1.2),
        n(|s| s.hill3_n1),
        s(Momo, Wo, |s| s.hill3_6),
        s(Momo, N, |s| s.hill3_7),
        pan(None, 0.8),
        s(Nail, D, |s| s.hill3_8),
        s(Momo, N, |s| s.hill3_9),
        s(Momo, H, |s| s.hill3_10),
        s(Popo, Wo, |s| s.hill3_11),
    ];
    let mut c = scene(w, beats);
    // 모모는 장면 배우로 선다(월드의 자리는 기록이 `tracks`를 끝내며 비운다) — 끝에 고리 바깥을 돌아 동쪽으로 뛰어간다.
    if let Some(i) = c.actors.iter().position(|a| a.name == i18n::s().name_momo) {
        let a = &mut c.actors[i];
        a.pos = at;
        a.facing = (w.player.pos - at).normalize_or(vec2(-1.0, 0.0));
        a.visible = true;
        c.push_steps([
            Step::Move {
                actor: i,
                to: at + vec2(3.0 * TILE, 2.0 * TILE),
                speed: 150.0,
            },
            Step::Move {
                actor: i,
                to: at + vec2(14.0 * TILE, 2.5 * TILE),
                speed: 150.0,
            },
            Step::Hide { actor: i },
        ]);
    }
    c
}

/// H-4 처음: 둥지 어귀의 모모에게 말을 걸었다. 끝나면 지키기가 시작된다(모모와 함께 들어섰으니 — `lore::guard_open`).
pub fn herd_open(w: &World) -> Cutscene {
    use Face::{Determined as D, Worried as Wo};
    use Speaker::{Momo, Popo, Pup};
    let beats = vec![
        s(Pup, Wo, |s| s.hill4_1),
        s(Momo, D, |s| s.hill4_2),
        Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
        n(|s| s.hill4_n1),
        s(Popo, Wo, |s| s.hill4_3),
        s(Momo, D, |s| s.hill4_4),
    ];
    scene(w, beats)
}

/// H-4 둘째 물결: 모모가 함께 치기를 가르친다(월드가 맞잡은 손 칸을 채웠다).
pub fn herd_teach(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Momo, Face::Determined, |s| s.hill4_5)])
}

/// H-4 처음 함께 치기 뒤: 풀숲에 숨은 포포.
pub fn herd_cheer(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Happy, |s| s.hill4_6)])
}

/// H-4 끝: 물결이 끝났다. 털렸으면(`held` 아님) 모모가 먼저 한 줄 — 무리는 다 땅속으로 숨었다.
pub fn herd_end(w: &World, held: bool) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Momo, Pup};
    let mut beats = Vec::new();
    if !held {
        beats.push(s(Momo, Wo, |s| s.hill4_lost));
    }
    beats.extend([
        s(Pup, N, |s| s.hill4_7),
        s(Momo, N, |s| s.hill4_8),
        s(Pup, Wo, |s| s.hill4_9),
    ]);
    scene(w, beats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hill() -> World {
        World::wild(crate::wild::HILL_FULL, Some('1'))
    }

    fn play(w: &mut World, mut c: Cutscene) {
        let mut f = 0;
        while !c.is_done() && f < 60 * 300 {
            let a = Actions {
                confirm: f % 20 == 0,
                ..Default::default()
            };
            c.update(&a, 1.0 / 60.0, w);
            f += 1;
        }
        assert!(c.is_done());
        assert_eq!(w.adv.cam_hold, None, "카메라는 플레이어에게");
    }

    /// 언덕의 장면은 다 끝까지 돈다(읽기 넷 × 씨앗을 다 읽었나).
    #[test]
    fn hill_scenes_play_through() {
        let mut w = hill();
        let c = rami_first(&w);
        play(&mut w, c);
        for t in 0..3 {
            let c = rami_chat(&w, t);
            play(&mut w, c);
        }
        for i in 0..lore::READS.len() {
            for all in [false, true] {
                let c = reading(&w, i, all);
                play(&mut w, c);
            }
        }
        // 모모가 선 지도(발자국을 읽은 뒤).
        let mut p = crate::profile::Profile::default();
        p.set(&lore::find_key(lore::READS[lore::CIRCLING].id));
        w.adv.lore = lore::Lore::of(&p);
        assert!(w.folk_here().iter().any(|(f, _)| *f == Folk::Momo));
        let c = momo_first(&w);
        assert!(c
            .actors
            .iter()
            .any(|a| a.visible && a.name == i18n::s().name_momo));
        play(&mut w, c);
        // 둥지 어귀(H-4).
        for c in [
            herd_open(&w),
            herd_teach(&w),
            herd_cheer(&w),
            herd_end(&w, true),
            herd_end(&w, false),
        ] {
            play(&mut w, c);
        }
    }
}
