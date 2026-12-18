//! 2장 햇볕 언덕의 장면(0342, `docs/chapter-2/script.md` H-1~H-3). 대사는 i18n의 `hill*` 줄, 장면은 여기서 짠다.
//!
//! - `rami_first`: H-1 — 언덕 어귀의 라미와 처음(`tracks`가 시작된다). 그 뒤는 `rami_chat`의 한마디.
//! - `reading`: H-2 — 포포의 읽기. 몸짓(손 적시기·만지기)은 월드가 이미 했다(`World::reading`), 여기는 말만.
//!   낯선 씨앗 셋을 다 읽은 그 읽기 끝에 "다 딴 데서 왔네"(어느 씨앗이 마지막이든).
//! - `momo_first`: H-3 — 맴도는 들판의 모모(`tracks` 끝). 모모는 장면 배우로 보였다가 둥지 어귀 쪽으로 뛰어간다.
//! - `herd_open`·`herd_teach`·`herd_cheer`·`herd_end`: H-4 — 둥지 어귀의 갇힌 무리(`herd`, 0347). 모모는 동행으로
//!   월드가 그린다. 처음(말 걸기) → 둘째 물결에서 함께 치기 가르치기 → 처음 함께 치기 뒤 포포 → 지키기가 끝나면.
//!
//! - `stork_open`·`stork_end`: H-5·H-6 — 외나무 마루의 황새(`stork`, 0349). 황새의 몸은 월드의 주인이다(장면 동안 둥지 앞에서
//!   잔다 — 끝나면 싸움터 안의 플레이어를 보고 깬다). 라미는 기록이 `stork`를 시작한 순간 마루 서쪽 끝(`J`)에 선다.
//!
//! - `mark`·`home`·`rami_board`: H-7·H-8 — 바람 아래의 표지(`mark`, 0351)와 길머리의 원정대 귀환. 표지는 포포의 읽기라
//!   `reading`이 표지 번호면 H-7을 낸다. 귀환은 길머리의 보리·모모·라미 중 누구에게 말을 걸어도.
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

/// 라미의 한마디(H-1 뒤): 말 걸 때마다 차례로. 어디서 무엇을 기다리는지에 따라 줄이 다르다(0352) —
/// 어귀에서 친구들을 기다릴 때 · 마루 끝에서 황새 싸움을 지켜볼 때 · 둥지가 풀린 뒤 표지를 가리킬 때.
pub fn rami_chat(w: &World, turn: usize) -> Cutscene {
    use crate::ventures::Stage;
    const WAIT: [(Tr, Face); 3] = [
        (|s| s.rami_c1, Face::Happy),
        (|s| s.rami_c2, Face::Normal),
        (|s| s.rami_c3, Face::Determined),
    ];
    const WATCH: [(Tr, Face); 2] = [
        (|s| s.rami_s1, Face::Worried),
        (|s| s.rami_s2, Face::Determined),
    ];
    const CALM: [(Tr, Face); 2] = [(|s| s.rami_d1, Face::Worried), (|s| s.rami_d2, Face::Happy)];
    let lines: &[(Tr, Face)] = match w.adv.lore.stage("stork") {
        Stage::NotYet => &WAIT,
        Stage::Doing => &WATCH,
        Stage::Done => &CALM,
    };
    let (text, face) = lines[turn % lines.len()];
    talk(w, &[(Speaker::Rami, text, face)])
}

/// 풀린 뒤의 황새(0352, `regions.md` "말 걸면 딱딱"): 황새는 말하지 않는다 — 부리를 딱딱 치고, 포포가 제멋대로 옮긴다.
/// 말 걸 때마다 차례로.
pub fn dudu_chat(w: &World, turn: usize) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::Popo;
    // 들판은 풀린 뒤 모모·도토로도 걷는다(0330) — 플레이어 배우의 말은 두지 않는다.
    let at = w
        .enemies
        .iter()
        .find(|e| e.kind == crate::enemy::Kind::Stork)
        .map_or(w.player.pos, |e| e.pos);
    let clack = || {
        Beat::Do(Step::Cue {
            cue: Cue::Clack,
            at,
        })
    };
    let beats = match turn % 3 {
        0 => vec![clack(), n(|s| s.dudu_n), s(Popo, H, |s| s.dudu_1)],
        1 => vec![clack(), s(Popo, N, |s| s.dudu_2)],
        _ => vec![clack(), s(Popo, Wo, |s| s.dudu_3), s(Popo, H, |s| s.dudu_4)],
    };
    scene(w, beats)
}

/// H-2: 포포가 읽은 것(`lore::READS` 번호). `set_done`이면 이 읽기로 그 묶음(낯선 씨앗 셋 · 언덕 꽃 셋, 0354)을 다 읽었다.
pub fn reading(w: &World, read: usize, set_done: bool) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    if read == lore::MARK {
        return mark(w);
    }
    let mut beats = match read {
        0 => vec![s(Popo, N, |s| s.hill2_mouth)],
        1 => vec![s(Popo, N, |s| s.hill2_grass)],
        2 => vec![s(Popo, Wo, |s| s.hill2_edge)],
        // 씨앗이 핀 꽃(0354).
        5 => vec![s(Popo, H, |s| s.bloom_0)],
        6 => vec![s(Popo, N, |s| s.bloom_1)],
        7 => vec![s(Popo, N, |s| s.bloom_2)],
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
    if set_done && lore::BLOOMS.contains(&read) {
        beats.push(s(Popo, H, |s| s.bloom_all));
    } else if set_done && read != lore::CIRCLING {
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
    use Face::{Determined as Surprised, Normal as N, Worried as Wo};
    use Speaker::{Momo, Pup};
    let mut beats = Vec::new();
    if !held {
        beats.push(s(Momo, Wo, |s| s.hill4_lost));
    }
    beats.extend([
        s(Pup, N, |s| s.hill4_7),
        s(Momo, N, |s| s.hill4_8),
        // 작은 들쥐의 넷째 표정은 놀람(결의 자리, `Portrait::PUP`).
        s(Pup, Surprised, |s| s.hill4_9),
    ]);
    scene(w, beats)
}

/// H-5: 외나무 마루. 음악이 그치고, 카메라가 둥지로 — 큰 새가 가지를 끼우다 이쪽을 본다. 끝에 이름 카드.
pub fn stork_open(w: &World) -> Cutscene {
    use Face::{Determined as D, Normal as N, Worried as Wo};
    use Speaker::{Momo, Nail, Popo, Rami};
    let nest = w
        .keeper
        .map_or(w.player.pos, |k| k.tree() - vec2(0.0, TILE));
    let beats = vec![
        Beat::Do(Step::Hush(true)),
        Beat::Do(Step::Face {
            actor: 0,
            dir: nest - w.player.pos,
        }),
        pan(Some(nest), 1.4),
        n(|s| s.hill5_n1),
        s(Popo, N, |s| s.hill5_1),
        s(Momo, D, |s| s.hill5_2),
        s(Rami, Wo, |s| s.hill5_3),
        s(Nail, N, |s| s.hill5_4),
        s(Rami, N, |s| s.hill5_5),
        Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
        n(|s| s.hill5_n2),
        s(Popo, Wo, |s| s.hill5_6),
        Beat::Do(Step::Card {
            name: i18n::tr(crate::species::STORK.name),
            sub: |s| s.card_stork,
            secs: 2.2,
        }),
        pan(None, 0.8),
        Beat::Do(Step::Hush(false)),
    ];
    scene(w, beats)
}

/// H-6: 싸움 뒤. 둥지를 푸는 황새(일러스트 0339) — 그림 위에서 내레이션과 첫 말들, 다시 마루에서 나머지.
/// 아래 들판의 무리가 걸어 나오는 것은 내레이션으로(무리의 그림은 아직 임시).
pub fn stork_end(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Momo, Nail, Popo, Rami};
    let beats = super::cut_to(Some(Illust::StorkNest))
        .map(Beat::Do)
        .into_iter()
        .chain([
            n(|s| s.hill6_n1),
            n(|s| s.hill6_n2),
            s(Momo, N, |s| s.hill6_1),
            s(Nail, Wo, |s| s.hill6_2),
            s(Rami, N, |s| s.hill6_3),
        ])
        .chain(super::cut_to(None).map(Beat::Do))
        .chain([
            n(|s| s.hill6_n3),
            s(Popo, N, |s| s.hill6_4),
            s(Rami, N, |s| s.hill6_5),
            n(|s| s.hill6_n4),
            s(Rami, H, |s| s.hill6_6),
            s(Momo, N, |s| s.hill6_7),
            s(Rami, N, |s| s.hill6_8),
            s(Momo, H, |s| s.hill6_9),
            s(Nail, N, |s| s.hill6_10),
            s(Rami, H, |s| s.hill6_11),
            n(|s| s.hill6_n5),
            s(Popo, H, |s| s.hill6_12),
            s(Momo, N, |s| s.hill6_13),
            // 주인의 것(0412): 두두가 남긴 깃 한 장.
            n(|s| s.hill6_feather_n),
            Beat::Do(Step::GiveCharm(crate::equipment::STORK_FEATHER)),
        ])
        .collect();
    scene(w, beats)
}

/// H-7: 둥지가 있던 자리 밑의 표지(`mark`, 0351). 포포가 읽고 → 홈을 따라 마루 동쪽 끝(전망 자리 `5`)으로 카메라 →
/// 물소리 → 바람이 풀려 나온 가지를 굴려 떨어뜨린다(멀리 아래 개울은 화면 밖 — 내레이션으로) → 다시 플레이어에게.
pub fn mark(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    let at = |c: char| w.wild_marks.iter().find(|(m, _)| *m == c).map(|m| m.1);
    let stone = at('N').unwrap_or(w.player.pos);
    let edge = at('5').unwrap_or(stone + vec2(12.0 * TILE, 0.0));
    let beats = vec![
        s(Popo, N, |s| s.hill7_1),
        s(Nail, N, |s| s.hill7_2),
        s(Popo, N, |s| s.hill7_3),
        Beat::Do(Step::Face {
            actor: 0,
            dir: edge - w.player.pos,
        }),
        pan(Some(edge), 1.6),
        s(Nail, N, |s| s.hill7_4),
        Beat::Do(Step::Cue {
            cue: Cue::Gust,
            at: stone,
        }),
        n(|s| s.hill7_n1),
        s(Popo, N, |s| s.hill7_5),
        s(Popo, Wo, |s| s.hill7_6),
        s(Nail, N, |s| s.hill7_7),
        s(Popo, N, |s| s.hill7_8),
        n(|s| s.hill7_n2),
        pan(None, 1.0),
    ];
    scene(w, beats)
}

/// H-8: 길머리의 원정대 귀환(0351). 보리가 맞고, 라미가 판자에 종이를 붙여 언덕을 그린다(판자는 기록이 귀환을 적은 뒤
/// 월드가 세운다 — 장면 끝).
pub fn home(w: &World, by: Folk) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Bori, Momo, Rami};
    let board = w
        .wild_marks
        .iter()
        .find(|(m, _)| *m == lore::BOARD_MARK)
        .map_or(w.player.pos, |m| m.1);
    // 셋 중 누구에게 말을 걸어도 H-8이 열린다 — 모모·라미에게 걸었으면 그이가 먼저 보리를 부른다(◆4 사장 "모모한테 말
    // 걸었는데 보리가 원정대 귀환!이라는데").
    let mut beats = match by {
        Folk::Momo => vec![s(Momo, H, |s| s.hill8_0m)],
        Folk::Rami => vec![s(Rami, H, |s| s.hill8_0r)],
        _ => Vec::new(),
    };
    beats.extend([
        Beat::Do(Step::Cue {
            cue: Cue::Board(false),
            at: board,
        }),
        s(Bori, H, |s| s.hill8_1),
        s(Rami, Wo, |s| s.hill8_2),
        s(Bori, N, |s| s.hill8_3),
        Beat::Do(Step::Cue {
            cue: Cue::Board(true),
            at: board + vec2(0.0, 7.0),
        }),
        n(|s| s.hill8_n1),
        s(Rami, N, |s| s.hill8_4),
        s(Momo, H, |s| s.hill8_5),
        s(Rami, N, |s| s.hill8_6),
    ]);
    let mut c = scene(w, beats);
    // 보리·모모는 장면 배우로 선다(월드의 자리는 기록이 귀환을 적으며 비운다) — 끝에 서쪽 길(마을 쪽)으로 걸어 나간다.
    // 기둥까지 읽고 왔으면(0374) 보리는 남아 콩이와 함께 W-9를 맞는다.
    let stays = w.adv.lore.stage("pillar") == crate::ventures::Stage::Done;
    let mut out = vec![(Folk::Momo, i18n::s().name_momo, None, 230.0)];
    if !stays {
        out.insert(
            0,
            (Folk::Bori, i18n::s().bori_name, Some(Sprite::Bori), 140.0),
        );
    }
    walk_out(&mut c, w, &out);
    c
}

/// 길머리 장면의 끝(H-8 · W-9): 곁에 서 있던 이들을 장면 배우로 세워 서쪽 길(마을 쪽)으로 걸어 나가게 한다(한 사람씩 —
/// 걸음은 차례로 돈다). `(누구, 이름, 그림, 빠르기)` — 그림이 `None`이면 말한 배우의 그림 그대로.
pub(super) fn walk_out(c: &mut Cutscene, w: &World, folk: &[(Folk, &str, Option<Sprite>, f32)]) {
    let here = w.folk_here();
    let at = |who: Folk| here.iter().find(|(f, _)| *f == who).map(|(_, q)| *q);
    let gate = w
        .wild_marks
        .iter()
        .find(|(m, _)| *m == '1')
        .map_or(w.player.pos - vec2(10.0 * TILE, 0.0), |m| {
            m.1 - vec2(2.0 * TILE, 0.0)
        });
    let mut leave = Vec::new();
    for &(who, name, sprite, speed) in folk {
        let (Some(i), Some(q)) = (c.actors.iter().position(|a| a.name == name), at(who)) else {
            continue;
        };
        let a = &mut c.actors[i];
        if sprite.is_some() {
            a.sprite = sprite;
        }
        a.pos = q;
        a.facing = (w.player.pos - q).normalize_or(vec2(-1.0, 0.0));
        a.visible = true;
        leave.push(Step::Move {
            actor: i,
            to: gate,
            speed,
        });
    }
    let hide: Vec<Step> = leave
        .iter()
        .map(|m| match m {
            Step::Move { actor, .. } => Step::Hide { actor: *actor },
            _ => unreachable!(),
        })
        .collect();
    c.push_steps(leave.into_iter().chain(hide));
}

/// 귀환 뒤 판자 곁의 라미: 말 걸 때마다 차례로. 샛길 부탁(0354)을 하는 동안엔 막대 자리를 먼저, 다 그린 뒤엔 고맙다고.
pub fn rami_board(w: &World, turn: usize) -> Cutscene {
    const LINES: [(Tr, Face); 2] = [(|s| s.rami_b1, Face::Happy), (|s| s.rami_b2, Face::Normal)];
    const WAY: [(Tr, Face); 2] = [(|s| s.rami_pw1, Face::Normal), (|s| s.rami_b1, Face::Happy)];
    const DRAWN: [(Tr, Face); 3] = [
        (|s| s.rami_pd1, Face::Happy),
        (|s| s.rami_b1, Face::Happy),
        (|s| s.rami_b2, Face::Normal),
    ];
    let lines: &[(Tr, Face)] = match w.adv.lore.paths() {
        1 => &WAY,
        2 => &DRAWN,
        _ => &LINES,
    };
    let (text, face) = lines[turn % lines.len()];
    talk(w, &[(Speaker::Rami, text, face)])
}

/// 라미의 샛길 부탁(0354): 귀환 뒤 처음 말을 걸면.
pub fn paths_ask(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Popo, Rami};
    let beats = vec![
        s(Rami, H, |s| s.rami_pa1),
        s(Rami, N, |s| s.rami_pa2),
        s(Popo, H, |s| s.paths_popo),
        s(Rami, H, |s| s.rami_pa4),
    ];
    scene(w, beats)
}

/// 표시 막대에 닿았다(0354): 그 자리에서 보이는 것 한 줄 + 지도에 그려 넣었다(셋째면 다 그렸다).
pub fn path_seen(w: &World, i: usize, done: bool) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::Popo;
    const VIEW: [Tr; 3] = [|s| s.path_0, |s| s.path_1, |s| s.path_2];
    let mut beats = vec![s(Popo, N, VIEW[i % VIEW.len()])];
    beats.push(if done {
        s(Popo, H, |s| s.path_done)
    } else {
        s(Popo, H, |s| s.path_drawn)
    });
    scene(w, beats)
}

/// 꽃 둔덕의 호박벌을 이겼다(0354): 꽃 그늘이 쉼 자리가 된다.
pub fn bee_down(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Happy, |s| s.bee_1)])
}

/// 큰 풀 속의 방울을 주웠다(0354).
pub fn charm_found(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Happy, |s| s.charm_1)])
}

/// 풀뿌리 굴(0355)을 처음 끝까지 다녀왔다 — 어귀에서 기다린 포포.
/// 풀뿌리 굴을 다녀왔다(0355): 처음이면 포포의 한마디. 이 캐릭터로 처음이면 언덕의 무기를 건넨다(0358 — `gift`는
/// `equipment::hill_weapon`·`water_weapon`(0452)의 번호, 말은 무기마다).
/// `region`은 굴이 있는 들판 지도 — 첫 완주의 말은 지역마다(물가 숲의 바위 밑 굴은 젖은 털).
pub fn cave_back(w: &World, region: usize, first: bool, gift: Option<usize>) -> Cutscene {
    use crate::equipment as eq;
    let mut beats = Vec::new();
    if first {
        let line: crate::i18n::Tr = match crate::errands::cave_key(region) {
            Some(crate::errands::WATER_CAVE_KEY) => |s| s.cave_water_1,
            Some(crate::errands::CANOPY_CAVE_KEY) => |s| s.cave_wood_1,
            Some(crate::errands::GARDEN_CAVE_KEY) => |s| s.cave_wall_1,
            _ => |s| s.cave_1,
        };
        beats.push(s(Speaker::Popo, Face::Happy, line));
    }
    if let Some(g) = gift {
        let line: crate::i18n::Tr = match g {
            eq::FEATHER => |s| s.cave_gift_feather,
            eq::BURR => |s| s.cave_gift_burr,
            eq::ROOTCAP => |s| s.cave_gift_rootcap,
            eq::PINCER => |s| s.cave_gift_pincer,
            eq::REED => |s| s.cave_gift_reed,
            eq::SKIP => |s| s.cave_gift_skip,
            eq::MUSSEL => |s| s.cave_gift_mussel,
            eq::STING => |s| s.cave_gift_sting,
            eq::BOUGH => |s| s.cave_gift_bough,
            eq::SAMARA => |s| s.cave_gift_samara,
            eq::HORN => |s| s.cave_gift_horn,
            eq::SCYTHE => |s| s.cave_gift_scythe,
            eq::GOO => |s| s.cave_gift_goo,
            eq::CLOD => |s| s.cave_gift_clod,
            eq::CUP => |s| s.cave_gift_cup,
            _ => |s| s.cave_gift_twig,
        };
        beats.push(s(Speaker::Popo, Face::Happy, line));
        beats.push(Beat::Do(Step::Give(g)));
    }
    scene(w, beats)
}

/// 모닥불의 긴 이야기(0357): 수다 표의 `When::Rest` 한 토막을 대화창으로. 걷는 동안의 말풍선과 같은 줄을 쓴다.
pub fn camp_talk(w: &World, b: &crate::banter::Banter) -> Cutscene {
    use crate::banter::Voice;
    let beats = b
        .lines
        .iter()
        .map(|l| match l.who {
            Voice::Me => s(Speaker::Nail, Face::Normal, l.text),
            Voice::Popo => s(Speaker::Popo, Face::Happy, l.text),
            Voice::Momo => s(Speaker::Momo, Face::Happy, l.text),
        })
        .collect();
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

    /// 원정대 귀환(0351): 장면 동안 판자를 걷었다가 내레이션에서 세운다 — 건너뛰어도 판자는 선다.
    #[test]
    fn the_board_goes_up_even_when_skipped() {
        let mut w = World::wild(crate::wild::TRAILHEAD, Some('2'));
        let c = home(&w, lore::Folk::Bori);
        let mut c2 = home(&w, lore::Folk::Bori);
        play(&mut w, c);
        assert!(!w.board_down);
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c2.update(&Actions::default(), 1.0 / 60.0, &mut w);
        assert!(w.board_down, "장면 처음엔 걷혀 있다");
        c2.update(&skip, 1.0 / 60.0, &mut w);
        assert!(c2.is_done() && !w.board_down);
    }

    /// 풀뿌리 굴의 무기(0358): 건넬 것이 있으면 장면 끝에 획득 창으로, 없으면 한마디만.
    #[test]
    fn cave_back_hands_over_the_hill_weapon() {
        let mut w = hill();
        let c = cave_back(&w, crate::wild::HILL_FULL, true, None);
        play(&mut w, c);
        assert!(w.inv.gifts.is_empty());
        let c = cave_back(&w, crate::wild::WATERWOOD, true, None);
        play(&mut w, c);
        assert!(w.inv.gifts.is_empty());
        let c = cave_back(
            &w,
            crate::wild::HILL_FULL,
            false,
            Some(crate::equipment::BURR),
        );
        play(&mut w, c);
        assert_eq!(
            w.inv.gifts,
            vec![crate::world::Gift::Weapon(crate::equipment::BURR)]
        );
        // 물가 숲의 무기(0452)도 같은 장면 — 무기마다 제 말로 건넨다.
        for g in [
            crate::equipment::ROOTCAP,
            crate::equipment::PINCER,
            crate::equipment::REED,
            crate::equipment::SKIP,
            crate::equipment::MUSSEL,
            crate::equipment::STING,
            crate::equipment::BOUGH,
            crate::equipment::SAMARA,
            crate::equipment::HORN,
            crate::equipment::SCYTHE,
            crate::equipment::GOO,
            crate::equipment::CLOD,
            crate::equipment::CUP,
        ] {
            w.inv.gifts.clear();
            let c = cave_back(&w, crate::wild::WATERWOOD, false, Some(g));
            play(&mut w, c);
            assert_eq!(w.inv.gifts, vec![crate::world::Gift::Weapon(g)]);
        }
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
        // 라미의 한마디는 황새 일의 단계마다 다르다, 황새의 딱딱은 셋(0352).
        for stage in ["herd", "stork"] {
            let mut p = crate::profile::Profile::default();
            let v = crate::ventures::get(stage).unwrap();
            crate::ventures::start(&mut p, v);
            if stage == "stork" {
                crate::ventures::finish(&mut p, v);
            } else {
                crate::ventures::start(&mut p, crate::ventures::get("stork").unwrap());
            }
            w.adv.lore = lore::Lore::of(&p);
            for t in 0..2 {
                let c = rami_chat(&w, t);
                play(&mut w, c);
            }
        }
        for t in 0..3 {
            let c = dudu_chat(&w, t);
            play(&mut w, c);
        }
        w.adv.lore = lore::Lore::default();
        for by in [lore::Folk::Bori, lore::Folk::Momo, lore::Folk::Rami] {
            let c = home(&w, by);
            play(&mut w, c);
        }
        for t in 0..2 {
            let c = rami_board(&w, t);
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
            stork_open(&w),
            stork_end(&w),
        ] {
            play(&mut w, c);
        }
    }
}
