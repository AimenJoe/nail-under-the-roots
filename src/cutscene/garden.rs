//! 2장 잊힌 정원의 장면(M7, `docs/chapter-2/script.md` G-1 — 0417). 대사는 i18n의 `garden*`·`doto_g*` 줄.
//!
//! - `trail_open`: G-1 — 돌담 어귀에 처음 섰다(앱이 `trail`을 먼저 시작해 도토가 돌담 앞에 선다). 풀에 묻힌 정원의 일러스트에서
//!   시작해, 도토가 흙을 알아보고, 카메라가 꼬리표 꽂힌 심는 자리로 갔다 온다.
//! - `sown`: G-1 끝 — 세 곳의 씨앗을 다 심어 돌담 틈의 덩굴이 다 섰다(앱이 `trail`을 끝낸다).
//! - `doto_chat`: 심는 동안 돌담 앞의 도토(들고 있는 씨앗이 있나로 두 줄).
//! - `yard_done`: G-2 — 뜰 하나를 끝냈다(참나무로 카메라, 덩굴 고리가 한 겹 걷혔다). 셋 다면 마지막 덩굴이 걷히고 가지 위의 새(0418).
//!
//! - `jay_open`: G-3 — 뜰 셋 뒤 참나무 밑 싸움터에 처음 섰다(앱이 `jay`를 시작한다). 어치 토리가 도토의 도토리를 낚아채고,
//!   씨앗을 내보내지 않는 까닭을 말하고 날개를 편다(0423).
//! - `jay_end`: G-4 — 토리가 물러나 참나무 가지에 앉았다(앱이 `jay`를 끝낸다). 끝에 어치의 푸른 깃(`JAY_FEATHER`).
//!
//! - `handover`: G-5 — 토리가 물러난 뒤 참나무 곁의 도토·토리에게 말을 걸었다(앱이 `handover`를 끝낸다). 라미가 받아 적고, 지도에
//!   씨앗길이 그어지고, 도토가 제 도토리를 담 밑에 묻는다. 가운데 대목은 일러스트 `garden_handover` 위에서(0485).
//! - `tori_chat`·`rami_chat`: 풀린 뒤 가지 위의 토리(흘끗 보고 한마디)·참나무 동쪽의 라미(0424).
//! - `tori_seed`·`seed_found`: 고르는 일 어치의 씨앗 — 토리의 부탁·모퉁이의 싹·그냥 두기(0427).
//! - `survey_open`·`survey_wrong`·`survey_done`: 고르는 일 생태 조사 — 엉킨 풀 일곱을 꼬리표 자리에 갈라 꽂는다(0428).
//! - `stone`: G-6 — 참나무 뿌리 곁의 방울과 긁힌 돌을 포포가 읽었다(앱이 `stone`을 시작하고 끝낸다). 틀린 읽기를 토리가 바로잡는다(0425).
//! - `mantis_down`: 숨은 싸움의 지름길 — 돌담 굴 뜰의 사마귀를 이겼다. 포포와 안쪽에서 헐거운 담돌을 밀어 잔디 쪽으로 틈(0462).
//! - `home`: G-7 — 돌아온 길머리의 도토·라미에게 말을 걸었다. 선반의 어치의 도토리, 도토는 마을로(0426).
//!
//! 도토·포포·토리의 몸은 월드가 그린다(배우는 말만 한다 — 토리는 월드의 적).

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

/// G-2: 뜰 하나를 끝냈다(`yard` = `vines::YARD_*`) — 씨앗 굴은 도토, 도랑은 포포, 볕 드는 뜰은 나일의 한마디. 카메라는 참나무에
/// (덩굴 고리가 한 겹 줄었다). `all`이면 마지막 덩굴이 걷히고, 가지 위에서 새 한 마리가 아까부터 이쪽을 보고 있다.
pub fn yard_done(w: &World, yard: u8, all: bool) -> Cutscene {
    use Face::Normal as N;
    use Speaker::{Doto, Nail, Popo};
    let line = match yard {
        crate::vines::YARD_SEED => s(Doto, N, |s| s.garden2_seed),
        crate::vines::YARD_DITCH => s(Popo, N, |s| s.garden2_ditch),
        _ => s(Nail, N, |s| s.garden2_sun),
    };
    let oak = w.oak_here().map(|q| q + vec2(0.0, -24.0));
    let mut beats = Vec::new();
    if let Some(q) = oak {
        beats.push(pan(Some(q), 0.9));
    }
    beats.push(line);
    if all {
        beats.extend([n(|s| s.garden2_n1), n(|s| s.garden2_n2)]);
    }
    if oak.is_some() {
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// 토리가 서는 자리 — 싸움 전엔 참나무 밑(오크 둘레 아래쪽), 없으면 주인의 둥지(가지 `&`).
fn oak_foot(w: &World) -> Vec2 {
    w.oak_here()
        .map(|q| q + vec2(0.0, 8.0))
        .or_else(|| w.keeper.map(|k| k.nest))
        .unwrap_or(w.player.pos)
}

/// G-3 어치(`jay` 앞, 0423): 참나무 밑 — 도토가 흙에 대 본 도토리를 위에서 내리꽂힌 어치가 낚아챈다. 이름 카드, 도토와
/// 토리의 말, 셋째 줄 일곱째 자리, 삼천이백. 날개를 펴고 "나가"(장면이 끝나면 `jay`가 하는 중 — 월드가 토리를 깨운다).
pub fn jay_open(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Doto, Nail, Popo, Tori};
    let oak = oak_foot(w);
    scene(
        w,
        vec![
            Beat::Do(Step::Hush(true)),
            Beat::Do(Step::Face {
                actor: 0,
                dir: oak - w.player.pos,
            }),
            pan(Some(oak), 1.1),
            n(|s| s.garden3_n1),
            n(|s| s.garden3_n2),
            Beat::Do(Step::Card {
                name: i18n::s().name_tori,
                sub: |s| s.card_tori,
                secs: 2.2,
            }),
            s(Doto, N, |s| s.garden3_1),
            s(Popo, N, |s| s.garden3_2),
            s(Tori, N, |s| s.garden3_3),
            s(Popo, N, |s| s.garden3_4),
            s(Doto, N, |s| s.garden3_5),
            n(|s| s.garden3_n3),
            s(Tori, N, |s| s.garden3_6),
            s(Tori, N, |s| s.garden3_7),
            s(Nail, N, |s| s.garden3_8),
            s(Tori, Face::Determined, |s| s.garden3_9),
            s(Popo, N, |s| s.garden3_10),
            s(Tori, N, |s| s.garden3_11),
            s(Doto, Wo, |s| s.garden3_12),
            s(Tori, N, |s| s.garden3_13),
            n(|s| s.garden3_n4),
            s(Tori, Face::Determined, |s| s.garden3_14),
            pan(None, 0.8),
            Beat::Do(Step::Hush(false)),
        ],
    )
}

/// G-4 싸움 뒤(`jay` 끝, 0423): 토리가 참나무 가지에 내려앉아 숨을 고른다. 다 잊어서 숲이 된 도토와 못 잊는 토리 → "불러 줘,
/// 적어 갈 애가 있어"(라미의 받아 적기는 G-5 `handover`가 잇는다) → 주인의 것(0412): 토리가 깃 하나를 떨군다.
pub fn jay_end(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Nail, Popo, Tori};
    let branch = w.keeper.map_or_else(|| oak_foot(w), |k| k.nest);
    scene(
        w,
        vec![
            pan(Some(branch), 1.0),
            n(|s| s.garden4_n1),
            s(Doto, N, |s| s.garden4_1),
            s(Tori, Wo, |s| s.garden4_2),
            s(Doto, N, |s| s.garden4_3),
            s(Tori, N, |s| s.garden4_4),
            s(Doto, H, |s| s.garden4_5),
            n(|s| s.garden4_n2),
            s(Tori, Wo, |s| s.garden4_6),
            s(Nail, N, |s| s.garden4_7),
            s(Popo, H, |s| s.garden4_8),
            s(Tori, N, |s| s.garden4_9),
            s(Popo, N, |s| s.garden4_10),
            s(Tori, Wo, |s| s.garden4_11),
            s(Tori, Face::Determined, |s| s.garden4_12),
            n(|s| s.garden4_feather_n),
            Beat::Do(Step::GiveCharm(crate::equipment::JAY_FEATHER)),
            pan(None, 1.0),
        ],
    )
}

/// G-5 건네받은 자리(`handover`, 0424): 참나무 밑 — 라미가 지도판을 메고 숨차게 오고, 토리가 자리를 부르고 라미가 받아 적는다.
/// 지도 위에 씨앗이 가던 길이 그어져 아직 그려지지 않은 고개 하나로 모인다(지도의 씨앗길 `atlas::Lore::seeds`). 도토가 제
/// 도토리를 돌려받아 담 밑에 묻고(`lore::ACORN_MARK`), 토리는 그것도 적어 둔다(장면이 끝나면 앱이 `handover`를 끝낸다).
///
/// 그림(0485): 일러스트 「자리를 부르는 어치와 받아 적는 라미」(`Illust::GardenHandover`) 위에서 n1·n2("새는 불렀고, 들쥐는
/// 적었다…")를 읽고 월드로 돌아온다 — G-1의 `trail_open`과 같은 꼴.
pub fn handover(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Nail, Rami, Tori};
    let oak = oak_foot(w);
    let acorn = w.wild_mark(crate::lore::ACORN_MARK);
    let mut beats = vec![
        Beat::Do(Step::Face {
            actor: 0,
            dir: oak - w.player.pos,
        }),
        pan(Some(oak), 1.0),
        n(|s| s.garden5_n0),
        s(Rami, Wo, |s| s.garden5_1),
        s(Tori, N, |s| s.garden5_2),
        s(Rami, Wo, |s| s.garden5_3),
        s(Tori, N, |s| s.garden5_4),
        s(Rami, N, |s| s.garden5_5),
    ];
    beats.extend(super::cut_to(Some(Illust::GardenHandover)).map(Beat::Do));
    beats.extend([n(|s| s.garden5_n1), n(|s| s.garden5_n2)]);
    beats.extend(super::cut_to(None).map(Beat::Do));
    beats.extend([
        s(Rami, N, |s| s.garden5_6),
        s(Nail, N, |s| s.garden5_7),
        n(|s| s.garden5_n3),
    ]);
    if let Some(q) = acorn {
        beats.push(pan(Some(q), 0.9));
    }
    beats.extend([
        n(|s| s.garden5_n4),
        s(Tori, N, |s| s.garden5_8),
        s(Doto, H, |s| s.garden5_9),
        s(Tori, Face::Happy, |s| s.garden5_10),
        pan(None, 1.0),
    ]);
    scene(w, beats)
}

/// G-6 방울과 돌(`stone`, 0425): 참나무 뿌리 곁 — 포포가 울리지 않는 방울을 건드리고, 곁의 긁힌 돌을 잘못 읽고, 가지 위의 토리가
/// 바로잡고, 다시 읽는다. 끝에 카메라가 돌담 위(북쪽)로 — 씨앗길이 모이는 먼 고개(바람 너머 = 봄). 앱이 읽기 끝에 `stone`을 시작하고
/// 끝낸다. 먼 고개는 그림이 없어 말로만 — 오면 마지막 `pan` 자리에서 `cut_to`(그림 자리).
pub fn stone(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo, Tori};
    let wall = vec2(
        w.wild_mark(crate::vines::STONE_MARK)
            .unwrap_or(w.player.pos)
            .x,
        crate::map::TILE * 2.0,
    );
    scene(
        w,
        vec![
            n(|s| s.garden6_n1),
            s(Popo, Wo, |s| s.garden6_1),
            s(Nail, N, |s| s.garden6_2),
            s(Popo, N, |s| s.garden6_3),
            n(|s| s.garden6_n2),
            s(Popo, N, |s| s.garden6_4),
            s(Popo, Wo, |s| s.garden6_5),
            s(Tori, N, |s| s.garden6_6),
            s(Popo, N, |s| s.garden6_7),
            s(Tori, N, |s| s.garden6_8),
            n(|s| s.garden6_n3),
            s(Popo, N, |s| s.garden6_9),
            s(Popo, H, |s| s.garden6_10),
            s(Nail, N, |s| s.garden6_11),
            s(Tori, N, |s| s.garden6_12),
            Beat::Do(Step::Face {
                actor: 0,
                dir: vec2(0.0, -1.0),
            }),
            // 그림 자리: 돌담 너머의 먼 고개.
            pan(Some(wall), 1.6),
            n(|s| s.garden6_n4),
            pan(None, 1.2),
        ],
    )
}

/// G-7(0426): 돌아온 길머리. 선반에 어치의 도토리, 라미의 지도판은 가는 선으로 빽빽하다 — 라미가 손을 털고, 도토가 "누가
/// 대신 기억해 주는 것도 있더라", 포포와 컵 이야기로 끝난다. 그 뒤 도토는 마을로 걸어 나간다(`hill::walk_out`). 기록
/// (`lore::GARDEN_HOME_KEY`)은 앱이 장면을 지은 뒤 적는다. 마을의 할매 한마디는 `story.rs`의 `c2_garden_halmae`.
pub fn home(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Doto, Popo, Rami};
    let shelf = w.shelf_here().unwrap_or(w.player.pos);
    let beats = vec![
        Beat::Do(Step::Face {
            actor: 0,
            dir: shelf - w.player.pos,
        }),
        pan(Some(shelf), 0.8),
        n(|s| s.garden7_n1),
        pan(None, 0.6),
        s(Rami, Wo, |s| s.garden7_1),
        s(Doto, N, |s| s.garden7_2),
        s(Popo, N, |s| s.garden7_3),
        s(Doto, H, |s| s.garden7_4),
        s(Popo, Wo, |s| s.garden7_5),
    ];
    let mut c = scene(w, beats);
    super::hill::walk_out(&mut c, w, &[(Folk::Doto, i18n::s().name_doto, None, 120.0)]);
    c
}

/// 풀린 뒤 가지 위의 토리(0424): 흘끗 보고 한마디(차례로 — 둘을 번갈아). 어치의 씨앗을 그냥 둔 뒤(0427)엔 둘째 줄이 그 싹 이야기.
pub fn tori_chat(w: &World, turn: usize) -> Cutscene {
    use Face::Normal as N;
    use Speaker::Tori;
    let line: Tr = if turn.is_multiple_of(2) {
        |s| s.tori_chat0
    } else if w.adv.lore.lost() >= 3 {
        |s| s.tori_chat2
    } else {
        |s| s.tori_chat1
    };
    scene(w, vec![n(|s| s.tori_glance_n), s(Tori, N, line)])
}

/// 어치의 씨앗(0427): 건네받은 자리 뒤 처음 말을 건 토리 — 자리가 떠오르지 않는 씨앗 하나(처음이다), 담 안쪽 모퉁이.
/// 싹을 찾은 뒤면 알린다 — 토리는 그 자리를 세지 않고 둔다. 앱이 장면을 짓고 나서 기록을 적는다(`lore::record_meet`).
pub fn tori_seed(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Popo, Tori};
    if w.adv.lore.lost() >= 2 {
        return scene(
            w,
            vec![
                s(Popo, H, |s| s.tori_seed_5),
                n(|s| s.tori_seed_n2),
                s(Tori, Face::Happy, |s| s.tori_seed_6),
                n(|s| s.tori_seed_n3),
            ],
        );
    }
    scene(
        w,
        vec![
            n(|s| s.tori_seed_n),
            s(Tori, Face::Worried, |s| s.tori_seed_1),
            s(Popo, N, |s| s.tori_seed_2),
            s(Tori, N, |s| s.tori_seed_3),
            s(Popo, H, |s| s.tori_seed_4),
        ],
    )
}

/// 어치의 씨앗(0427): 담 안쪽 모퉁이의 싹에 닿았다.
pub fn seed_found(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Happy, |s| s.seed_found_1)])
}

/// 숨은 싸움의 지름길(0462): 돌담 굴 뜰을 지키던 사마귀가 쓰러졌다 — 포포가 담돌이 안쪽에서 헐거운 것을 알아보고, 같이 밀어
/// 잔디 쪽으로 무너뜨린다(`Cue::WallGap`). 기록은 앱이 장면 앞에 적었다.
pub fn mantis_down(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    let mut beats = vec![s(Speaker::Popo, N, |s| s.mantis_1)];
    let gap = w.wall_gap();
    if !gap.is_empty() {
        let at = gap.iter().fold(Vec2::ZERO, |a, c| a + *c) / gap.len() as f32;
        beats.push(s(Speaker::Popo, H, |s| s.mantis_2));
        beats.push(Beat::Do(Step::Cue {
            cue: Cue::WallGap,
            at,
        }));
        beats.push(Beat::Do(Step::Wait(0.8)));
        beats.push(s(Speaker::Popo, H, |s| s.mantis_3));
    }
    scene(w, beats)
}

/// 생태 조사(0428): 돌담 어귀의 엉킨 풀 곁에 처음 섰다 — 포포가 말을 꺼낸다.
pub fn survey_open(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.survey_n),
            s(Speaker::Popo, N, |s| s.survey_1),
            s(Speaker::Popo, H, |s| s.survey_2),
        ],
    )
}

/// 숨은 길(0429): 정원 도랑과 나루 못을 잇는 땅속 물길을 처음 지났다 — 포포가 손 지도에 점선을 긋는다.
pub fn drain_found(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.drain_n),
            s(Speaker::Popo, H, |s| s.drain_1),
            s(Speaker::Popo, N, |s| s.drain_2),
        ],
    )
}

/// 생태 조사: 든 포기를 다른 곳의 꼬리표에 꽂아 보았다 — 포포의 한 줄, 포기는 든 채로.
pub fn survey_wrong(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Normal, |s| s.survey_wrong)])
}

/// 생태 조사: 일곱 다 제자리에 — 포포가 수첩에 적는다.
pub fn survey_done(w: &World) -> Cutscene {
    scene(
        w,
        vec![
            s(Speaker::Popo, Face::Happy, |s| s.survey_done_1),
            n(|s| s.survey_done_n),
        ],
    )
}

/// 건네받은 자리 뒤 참나무 동쪽의 라미(0424): 줄 그은 지도 곁에서(차례로).
pub fn rami_chat(w: &World, turn: usize) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    let line: (Speaker, Tr, Face) = if turn.is_multiple_of(2) {
        (Speaker::Rami, |s| s.rami_g0, N)
    } else {
        (Speaker::Rami, |s| s.rami_g1, H)
    };
    talk(w, &[line])
}

/// 정원의 도토: 심는 동안(`trail`)은 아직 든 씨앗이 없으면 무더기를, 들고 있으면 꼬리표를 가리킨다. G-5 뒤에는 담 밑에
/// 묻은 제 도토리를(0424).
pub fn doto_chat(w: &World) -> Cutscene {
    if crate::lore::acorn_buried(&w.adv.lore) {
        return talk(w, &[(Speaker::Doto, |s| s.doto_g2, Face::Happy)]);
    }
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

    /// G-5(0424): 라미가 오고, 토리가 부르고, 나일이 "다 한 군데로" — 도토리는 도토가 묻고 토리가 적는다. 가운데
    /// 대목("새는 불렀고, 들쥐는 적었다…")은 일러스트 위에서 읽고 씨앗길 말 앞에 월드로 돌아온다(0485).
    #[test]
    fn g5_rami_writes_down_what_tori_calls() {
        let w = World::wild(crate::wild::GARDEN, Some('2'));
        let c = handover(&w);
        let s = i18n::s();
        let who: Vec<&str> = c
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Say { actor, .. } => Some(c.actors[*actor].name),
                _ => None,
            })
            .collect();
        assert_eq!(who.first(), Some(&s.name_rami));
        assert_eq!(who.last(), Some(&s.name_tori));
        assert!(who.contains(&s.name_doto));
        assert!(who.len() >= 10, "{who:?}");
        let at = |f: &dyn Fn(&Step) -> bool| c.steps.iter().position(f);
        let told = |t: Tr| at(&|st| matches!(st, Step::Narrate(n) if i18n::tr(*n) == i18n::tr(t)));
        let open =
            at(&|st| matches!(st, Step::Illust(Some(Illust::GardenHandover)))).expect("그림");
        let close = at(&|st| matches!(st, Step::Illust(None))).expect("월드로");
        let wrote = told(|s| s.garden5_n1).expect("받아 적는다");
        let lines = told(|s| s.garden5_n2).expect("선이 그어진다");
        let meet = told(|s| s.garden5_n3).expect("고개에서 만난다");
        assert!(open < wrote && wrote < lines && lines < close && close < meet);
        assert_eq!(tori_chat(&w, 0).steps.len(), tori_chat(&w, 1).steps.len());
    }

    /// G-6(0425): 포포가 읽고 토리가 바로잡는다 — 처음은 포포, 끝 말은 토리, 마지막엔 카메라가 북쪽 담 위로 갔다 돌아온다.
    #[test]
    fn g6_tori_corrects_popos_reading() {
        let w = World::wild(crate::wild::GARDEN, Some('2'));
        let c = stone(&w);
        let s = i18n::s();
        let who: Vec<&str> = c
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Say { actor, .. } => Some(c.actors[*actor].name),
                _ => None,
            })
            .collect();
        assert_eq!(who.first(), Some(&s.popo_name));
        assert_eq!(who.last(), Some(&s.name_tori));
        assert_eq!(who.iter().filter(|n| **n == s.name_tori).count(), 3);
        let pans: Vec<Option<Vec2>> = c
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Pan { to, .. } => Some(*to),
                _ => None,
            })
            .collect();
        let up = pans[0].expect("담 위로");
        let stone = w.wild_mark(crate::vines::STONE_MARK).unwrap();
        assert!(up.y < stone.y - 100.0, "북쪽으로 {up:?}");
        assert_eq!(pans.last(), Some(&None), "끝엔 플레이어에게");
    }

    /// G-7(0426): 라미가 먼저, 도토와 포포가 주고받고 포포로 끝난다 — 그 뒤 도토는 걸어 나간다.
    #[test]
    fn g7_doto_walks_home_after_the_cup() {
        let mut p = crate::profile::Profile::default();
        for v in crate::ventures::VENTURES.iter() {
            crate::ventures::start(&mut p, v);
            crate::ventures::finish(&mut p, v);
            if v.id == "stone" {
                break;
            }
        }
        for k in [
            crate::lore::HOME_KEY,
            crate::lore::WATER_HOME_KEY,
            crate::lore::CANOPY_HOME_KEY,
        ] {
            p.set(k);
        }
        let mut w = World::wild(crate::wild::TRAILHEAD, Some('2'));
        w.adv.lore = crate::lore::Lore::of(&p);
        let c = home(&w);
        let s = i18n::s();
        let who: Vec<&str> = c
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Say { actor, .. } => Some(c.actors[*actor].name),
                _ => None,
            })
            .collect();
        assert_eq!(who.first(), Some(&s.name_rami));
        assert_eq!(who.last(), Some(&s.popo_name));
        assert_eq!(who.iter().filter(|n| **n == s.name_doto).count(), 2);
        let doto = c.actors.iter().position(|a| a.name == s.name_doto).unwrap();
        assert!(
            c.steps
                .iter()
                .any(|st| matches!(st, Step::Move { actor, .. } if *actor == doto)),
            "도토가 걸어 나간다"
        );
    }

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

    /// G-2: 뜰마다 다른 이가 한마디, 셋 다면 내레이션 둘이 더.
    #[test]
    fn g2_each_yard_has_its_own_speaker_and_the_last_adds_the_bird() {
        let w = World::wild(crate::wild::GARDEN, Some('2'));
        let narr = |c: &Cutscene| {
            c.steps
                .iter()
                .filter(|st| matches!(st, Step::Narrate(_)))
                .count()
        };
        for y in 0..3 {
            let c = yard_done(&w, y, false);
            assert_eq!(narr(&c), 0);
            assert!(c.steps.iter().any(|st| matches!(st, Step::Pan { .. })));
        }
        assert_eq!(narr(&yard_done(&w, crate::vines::YARD_SUN, true)), 2);
    }

    /// G-3: 이름 카드가 있고 토리가 말한다 — 끝에 고요를 푼다. G-4: 끝에 어치의 푸른 깃.
    #[test]
    fn g3_names_tori_and_g4_hands_over_the_feather() {
        let w = World::wild(crate::wild::GARDEN, Some('2'));
        let open = jay_open(&w);
        assert!(open
            .steps
            .iter()
            .any(|st| matches!(st, Step::Card { name, .. } if *name == i18n::s().name_tori)));
        assert!(matches!(open.steps.last(), Some(Step::Hush(false))));
        let end = jay_end(&w);
        assert!(end
            .steps
            .iter()
            .any(|st| matches!(st, Step::GiveCharm(c) if *c == crate::equipment::JAY_FEATHER)));
    }
}
