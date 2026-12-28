//! 2장 물가 숲의 장면(M5, `docs/chapter-2/script.md` W-1·W-2). 대사는 i18n의 `water*` 줄, 장면은 여기서 짠다.
//!
//! - `miru_first`: W-1 — 아랫마을 어귀, 누운 배 곁의 나루지기 미루와 처음(`dry`가 시작된다 — 읽을 것 셋이 열린다).
//!   바위 밑 물소리 뒤에 카메라가 물 없는 나룻가의 모모로 갔다가 돌아온다. 그 뒤는 `miru_chat`·`momo_chat`의 한마디.
//! - `reading`: W-2 — 포포의 읽기(웅덩이 · 물고기 · 바위 밑 소리). 몸짓은 월드가 이미 했다(`World::reading`), 여기는 말만.
//!   셋을 다 읽은 그 읽기 끝에 한마디 더(어느 것이 마지막이든) — 그때 `dry`가 끝난다(앱 `read_done`).
//!
//! - `jam`: W-3 — 둑 밑의 걸린 가지 더미를 읽은 뒤(`jam` 시작). 둑 위의 다루가 꼬리로 물을 치고(`Cue::TailSlap`) 이름 카드,
//!   말이 끝나면 물벽(`Cue::Wash`) — 장면이 끝나면 어두워졌다가 나루(②)로 떠밀려 간다.
//! - `washed`: W-3 끝 — 나루에 닿은 뒤(앱이 `jam`을 끝낸다). 떠내려간 내레이션과 포포의 한마디.
//! - `night`: W-4 — 나루의 야영 자리에서 쉰 뒤(앱이 `ferry`를 시작한다). 미루가 둑 얘기에 펄쩍 뛰고, 밤이 내리며(`Step::Night`)
//!   물이 밑에서 차오른다. 카메라가 선착의 짐으로 갔다 온다 — 장면이 끝나면 짐 지키기(첫 토막).
//! - `rope`: W-4b — 짐을 지킨 뒤(첫 토막을 넘겼다, 0364). 밧줄이 풀려 배가 떠내려간다 — 끝에 배에 오른다(`Cue::Boat`, 0365).
//! - `ashore`: 떠내려가는 배의 짐을 지킨 뒤(둘째 토막, 0365). 배가 섬에 얹혀 — 끝에 섬으로 내린다(`Cue::Boat`).
//! - `seeps`: 섬에 내려 구멍이 열렸다(셋째 토막, 0366) — 포포가 솟는 물을 가리킨다.
//! - `dawn`: 구멍을 다 막았다(W-4 끝, 0366) — 날이 새고 미루가 배에 걸터앉는다, 끝에 배로 나루에 돌아간다.
//! - `daru_chat`: 둑 위의 다루(닿지 않는 자리 — 오르는 턱이 열리면 `weir`에서 바뀐다).
//!
//! 미루·모모·다루·포포의 몸은 월드가 그린다(배우는 말만 한다).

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

/// W-3: 둑 밑. 포포가 걸린 가지를 보고, 둑 위의 다루가 꼬리로 물을 친다. 다루의 자리는 둑 위(`World::folk_here`) — 없으면
/// (개발 판) 가지 더미 위쪽.
pub fn jam(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Daru, Nail, Popo};
    let daru = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Daru)
        .map(|(_, q)| q)
        .unwrap_or(w.player.pos - vec2(0.0, 120.0));
    scene(
        w,
        vec![
            s(Popo, H, |s| s.water3_1),
            Beat::Do(Step::Wait(0.8)),
            s(Popo, Wo, |s| s.water3_2),
            s(Nail, N, |s| s.water3_3),
            s(Popo, Wo, |s| s.water3_4),
            // 둑 위에서 납작한 꼬리가 물을 친다 — 카메라가 둑 위로.
            pan(Some(daru), 0.9),
            Beat::Do(Step::Cue {
                cue: Cue::TailSlap,
                at: daru,
            }),
            Beat::Do(Step::Card {
                name: i18n::s().name_daru,
                sub: |s| s.card_daru,
                secs: 2.2,
            }),
            s(Daru, N, |s| s.water3_5),
            s(Nail, D, |s| s.water3_6),
            s(Daru, N, |s| s.water3_7),
            s(Popo, Wo, |s| s.water3_8),
            s(Daru, N, |s| s.water3_9),
            pan(None, 0.5),
            Beat::Do(Step::Cue {
                cue: Cue::Wash,
                at: daru,
            }),
            Beat::Do(Step::Wait(0.6)),
        ],
    )
}

/// W-3 끝: 나루(②)에 떠밀려 닿았다. 젖은 채 기어 나와 — 포포의 한마디.
pub fn washed(w: &World) -> Cutscene {
    use Speaker::Popo;
    scene(
        w,
        vec![n(|s| s.water3_n1), s(Popo, Face::Worried, |s| s.water3_10)],
    )
}

/// W-4: 나루의 밤 앞. 쉬고 난 모닥불 곁에서 미루가 둑 얘기를 듣고 — 밤이 내리고 물이 밑에서 스민다.
/// 끝에 카메라가 선착의 짐(지킬 것)을 비추고 돌아온다. 짐이 없는 지도면(개발 판) 말만.
pub fn night(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Miru, Nail, Popo};
    let cargo = w.guard.as_ref().map(|g| g.at);
    let mut beats = vec![
        s(Miru, D, |s| s.water4_1),
        s(Nail, N, |s| s.water4_2),
        s(Miru, Wo, |s| s.water4_3),
        Beat::Do(Step::Night { to: 1.0, secs: 2.0 }),
        n(|s| s.water4_n1),
        s(Popo, H, |s| s.water4_4),
        s(Miru, D, |s| s.water4_5),
    ];
    if let Some(at) = cargo {
        beats.push(pan(Some(at), 1.0));
        beats.push(Beat::Do(Step::Wait(0.6)));
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// W-4b: 짐을 지켰다(첫 토막 끝, 0364). 밧줄이 풀려 배가 간다 — 나일이 뛰어오르고 포포는 짐 사이로.
pub fn rope(w: &World) -> Cutscene {
    use Face::{Determined as D, Worried as Wo};
    use Speaker::{Miru, Popo};
    scene(
        w,
        vec![
            Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
            s(Miru, Wo, |s| s.water4_6),
            n(|s| s.water4_n2),
            s(Popo, Wo, |s| s.water4_7),
            s(Miru, D, |s| s.water4_8),
            // 배에 오른다(0365): 어두워졌다가 떠내려가는 배 위 — 둘째 토막.
            Beat::Do(Step::Cue {
                cue: Cue::Boat,
                at: w.player.pos,
            }),
            Beat::Do(Step::Wait(0.6)),
        ],
    )
}

/// W-4 둘째 토막 끝(0365): 배가 섬 기슭에 얹힌다 — 어두워졌다가 섬의 서쪽 기슭(나루 지도의 `3`).
pub fn ashore(w: &World) -> Cutscene {
    scene(
        w,
        vec![
            Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
            n(|s| s.water4_n3),
            Beat::Do(Step::Cue {
                cue: Cue::Boat,
                at: w.player.pos,
            }),
            Beat::Do(Step::Wait(0.6)),
        ],
    )
}

/// W-4 셋째 토막(0366): 섬에 내려 구멍이 열렸다 — 포포가 솟는 물을 가리킨다. 카메라가 구멍 하나로 갔다 온다.
pub fn seeps(w: &World) -> Cutscene {
    use Face::{Determined as D, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    let mut beats = Vec::new();
    let hole = w.seeps.as_ref().and_then(|s| s.holes.first()).map(|h| h.at);
    if let Some(at) = hole {
        beats.push(pan(Some(at), 0.8));
    }
    beats.push(s(Popo, Wo, |s| s.water4_9));
    if hole.is_some() {
        beats.push(pan(None, 0.6));
    }
    beats.extend([s(Nail, N, |s| s.water4_10), s(Popo, D, |s| s.water4_11)]);
    scene(w, beats)
}

/// W-4 끝 — 날이 샌다(0366): 구멍을 다 막았다(앱이 `ferry`를 끝냈다 — 밤이 걷힌다). 물이 가라앉고 미루가 젖은 채 섬 기슭의
/// 배에 걸터앉아 있다(`World::folk_here`). 둑 얘기 뒤 끝에 배로 나루의 선착에 돌아간다(`Cue::Boat` → `World::boat_dest`).
pub fn dawn(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Miru, Nail, Popo};
    scene(
        w,
        vec![
            Beat::Do(Step::Night { to: 0.0, secs: 2.4 }),
            n(|s| s.water4_n4),
            s(Miru, H, |s| s.water4_12),
            s(Miru, Wo, |s| s.water4_13),
            s(Popo, N, |s| s.water4_14),
            s(Nail, Wo, |s| s.water4_15),
            s(Miru, D, |s| s.water4_16),
            n(|s| s.water4_n5),
            Beat::Do(Step::Cue {
                cue: Cue::Boat,
                at: w.player.pos,
            }),
            Beat::Do(Step::Wait(0.6)),
        ],
    )
}

/// W-5 콩이가 온다(0371): 나루의 밤이 끝난 아침, 둑길에서 온 콩이. 물이 싫어 둘러 가겠다 — `weir`가 시작된다
/// (앱이 기록을 먼저 적는다). 장면 뒤 콩이는 둑 허리 동쪽 끝의 턱에 가 있다(`lore::KONGI_STEP`).
pub fn kongi(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Kongi, Nail, Popo};
    scene(
        w,
        vec![
            n(|s| s.water5_n1),
            s(Kongi, H, |s| s.water5_1),
            s(Nail, H, |s| s.water5_2),
            s(Kongi, N, |s| s.water5_3),
            s(Popo, N, |s| s.water5_4),
            s(Kongi, D, |s| s.water5_5),
            s(Kongi, Wo, |s| s.water5_6),
            s(Nail, N, |s| s.water5_7),
            s(Kongi, Wo, |s| s.water5_8),
            s(Popo, H, |s| s.water5_9),
            s(Kongi, N, |s| s.water5_10),
        ],
    )
}

/// W-5b 디딤돌(0371): 둑 허리의 마지막 턱에 몸을 말고 앉은 콩이 — 밟고 둑 위로(`Cue::Climb`). 처음(`first` — `weir`
/// 하는 중)이면 내레이션과 두 마디, 그 뒤로는 "…밟아도 돼." 한 마디.
pub fn step(w: &World, first: bool) -> Cutscene {
    use Face::{Happy as H, Worried as Wo};
    use Speaker::Kongi;
    let mut beats = Vec::new();
    if first {
        beats.push(n(|s| s.water5_n2));
        beats.push(s(Kongi, Wo, |s| s.water5_11));
    }
    beats.extend([
        s(Kongi, H, |s| s.water5_12),
        Beat::Do(Step::Cue {
            cue: Cue::Climb,
            at: w.player.pos,
        }),
        Beat::Do(Step::Wait(0.4)),
    ]);
    scene(w, beats)
}

/// 콩이로 걷는 둑 허리 끝(0475): 디딤돌 자리에 Naïl이 — 등을 밟고 둑 위로.
pub fn nail_step(w: &World) -> Cutscene {
    scene(
        w,
        vec![
            s(Speaker::NailHome, Face::Happy, |s| s.walk_nail_step),
            Beat::Do(Step::Cue {
                cue: Cue::Climb,
                at: w.player.pos,
            }),
            Beat::Do(Step::Wait(0.4)),
        ],
    )
}

/// 둑 위의 다루(닿지 않는다 — 오를 턱은 `weir`): 일하며 한마디.
pub fn daru_chat(w: &World) -> Cutscene {
    talk(w, &[(Speaker::Daru, |s| s.water3_9, Face::Normal)])
}

/// W-6 둑 위(0373): 둑마루 끝, 물 위로 불룩한 다루네 마당에 처음 들어섰다 — 카메라가 통나무 집으로 갔다 오고, 다루가
/// 갉다 말고 돌아본다. 앱이 `beaver`를 먼저 시작하고, 장면이 끝나면 다루가 깬다(`World::keeper_tick`).
pub fn beaver_open(w: &World) -> Cutscene {
    use Face::{Determined as D, Normal as N, Worried as Wo};
    use Speaker::{Daru, Kongi, Nail, Popo};
    let house = w
        .lodge
        .as_ref()
        .map_or(w.player.pos, |l| l.door - vec2(0.0, crate::map::TILE));
    let daru = w.keeper.map_or(house, |k| k.at);
    scene(
        w,
        vec![
            Beat::Do(Step::Hush(true)),
            Beat::Do(Step::Face {
                actor: 0,
                dir: house - w.player.pos,
            }),
            pan(Some(house), 1.4),
            n(|s| s.water6_n1),
            s(Popo, N, |s| s.water6_1),
            s(Nail, N, |s| s.water6_2),
            pan(Some(daru), 0.8),
            n(|s| s.water6_n2),
            s(Daru, N, |s| s.water6_3),
            s(Nail, Wo, |s| s.water6_4),
            s(Daru, N, |s| s.water6_5),
            s(Nail, Wo, |s| s.water6_6),
            s(Daru, D, |s| s.water6_7),
            s(Kongi, N, |s| s.water6_8),
            s(Daru, N, |s| s.water6_9),
            Beat::Do(Step::Shake(crate::tuning::CUT_SHAKE_SMALL)),
            n(|s| s.water6_n3),
            s(Kongi, Wo, |s| s.water6_10),
            pan(None, 0.8),
            Beat::Do(Step::Hush(false)),
        ],
    )
}

/// W-7 물문(`beaver` 끝, 0374): 다루가 꼬리를 내리고 새끼 셋이 나온다 → 헐지 않고 문을 내자 → 다들 콩이를 본다 →
/// 물문 앞의 그림(`Illust::WaterGate`) → 둑으로 카메라, 물문이 열린다(`Cue::Gate` — 서쪽 못가의 물이 빠지기 시작한다) →
/// 미루와 다루의 "번갈아" → 아래 나루의 모모. 미루·모모는 둑에 없다 — 말만(대화창의 이름표).
pub fn gate(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Daru, Kongi, Miru, Momo, Nail, Popo};
    let lodge = w.lodge.as_ref();
    let gate = lodge.and_then(|l| l.gate).unwrap_or(w.player.pos);
    let house = lodge.map_or(w.player.pos, |l| l.door - vec2(0.0, crate::map::TILE));
    let mut beats = vec![
        Beat::Do(Step::Hush(true)),
        pan(Some(house), 1.0),
        n(|s| s.water7_n1),
        s(Daru, Wo, |s| s.water7_1),
        s(Nail, N, |s| s.water7_2),
        s(Daru, N, |s| s.water7_3),
        s(Popo, H, |s| s.water7_4),
        n(|s| s.water7_n2),
        s(Daru, N, |s| s.water7_5),
        n(|s| s.water7_n3),
        s(Kongi, Wo, |s| s.water7_6),
        s(Kongi, D, |s| s.water7_7),
    ];
    beats.extend(super::cut_to(Some(Illust::WaterGate)).map(Beat::Do));
    beats.push(n(|s| s.water7_n4));
    beats.extend(super::cut_to(None).map(Beat::Do));
    beats.extend([
        pan(Some(gate), 1.4),
        Beat::Do(Step::Cue {
            cue: Cue::Gate,
            at: gate,
        }),
        n(|s| s.water7_n5),
        s(Miru, N, |s| s.water7_8),
        s(Daru, N, |s| s.water7_9),
        s(Miru, H, |s| s.water7_10),
        s(Daru, N, |s| s.water7_11),
        // 주인의 것(0412): 다루가 갉다 빠진 이빨 조각.
        n(|s| s.water7_tooth_n),
        Beat::Do(Step::GiveCharm(crate::equipment::BEAVER_TOOTH)),
        n(|s| s.water7_n6),
        s(Momo, H, |s| s.water7_12),
        pan(None, 1.0),
        Beat::Do(Step::Hush(false)),
    ]);
    scene(w, beats)
}

/// W-8 못 바닥의 기둥(`pillar`, 0374): 물이 빠진 서쪽 못가의 돌기둥 — 포포가 진흙을 걷어 내니 표지와 같은 무늬, 그런데
/// 금이 위로 간다 → 둘이 고개를 든다(못 너머 북쪽 끝으로 카메라 — 아주 큰 나무들) → 지나가던 다루.
pub fn pillar(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Daru, Nail, Popo};
    let stone = w
        .lodge
        .as_ref()
        .and_then(|l| l.pillar)
        .unwrap_or(w.player.pos);
    let up = vec2(stone.x, crate::map::TILE * 2.0);
    scene(
        w,
        vec![
            n(|s| s.water8_n1),
            s(Popo, N, |s| s.water8_1),
            n(|s| s.water8_n2),
            s(Popo, N, |s| s.water8_2),
            s(Nail, N, |s| s.water8_3),
            s(Popo, Wo, |s| s.water8_4),
            Beat::Do(Step::Face {
                actor: 0,
                dir: vec2(0.0, -1.0),
            }),
            pan(Some(up), 1.8),
            n(|s| s.water8_n3),
            s(Daru, N, |s| s.water8_5),
            s(Nail, N, |s| s.water8_6),
            s(Daru, N, |s| s.water8_7),
            pan(None, 1.2),
        ],
    )
}

/// 풀린 뒤의 미루·다루(0374 — 물문을 번갈아 본다): 말 걸 때마다 차례로. 미루는 물길 끝 길머리의 선반을, 다루는 걷어 쌓은
/// 가지를 말한다(수관의 흥정에 쓰일 것의 복선).
pub fn gate_chat(w: &World, who: Folk, turn: usize) -> Cutscene {
    const MIRU: [(Tr, Face); 2] = [(|s| s.gate_m1, Face::Happy), (|s| s.gate_m2, Face::Normal)];
    const DARU: [(Tr, Face); 2] = [(|s| s.gate_d1, Face::Normal), (|s| s.gate_d2, Face::Normal)];
    let (speaker, lines) = if who == Folk::Daru {
        (Speaker::Daru, &DARU)
    } else {
        (Speaker::Miru, &MIRU)
    };
    let (text, face) = lines[turn % lines.len()];
    talk(w, &[(speaker, text, face)])
}

/// 수달 아이의 조개 목걸이(0448): 처음이면 못에 빠뜨린 목걸이 이야기(물문이 열려 못가가 말랐다 — 서쪽 끝, 깊은 물 바로 앞),
/// 찾는 중이면 다시 그 자리, 주운 뒤면 돌려준다(아이가 조개 하나를 떼어 준다 — 길머리 선반 앞에), 그 뒤엔 한마디.
/// 앱이 장면을 짓고 나서 기록을 적는다(`lore::record_meet`).
pub fn otter_kid(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{OtterKid as Kid, Popo};
    match w.adv.lore.shell() {
        0 => scene(
            w,
            vec![
                n(|s| s.otter_kid_n),
                s(Kid, N, |s| s.otter_kid_1),
                s(Popo, N, |s| s.otter_kid_2),
                s(Kid, H, |s| s.otter_kid_3),
                s(Popo, H, |s| s.otter_kid_4),
            ],
        ),
        1 => talk(w, &[(Kid, |s| s.otter_kid_wait, N)]),
        2 => scene(
            w,
            vec![
                s(Popo, H, |s| s.otter_kid_5),
                n(|s| s.otter_kid_n2),
                s(Kid, H, |s| s.otter_kid_6),
                n(|s| s.otter_kid_n3),
            ],
        ),
        _ => talk(w, &[(Kid, |s| s.otter_kid_chat, H)]),
    }
}

/// 수달 아이의 조개 목걸이(0448): 마른 못가 모퉁이에서 목걸이를 주웠다.
pub fn shell_found(w: &World) -> Cutscene {
    scene(w, vec![s(Speaker::Popo, Face::Happy, |s| s.shell_found_1)])
}

/// 물가 숲 생태 조사(0449): 배를 타고 나루 못의 물고기 떼 곁에 처음 왔다 — 포포가 알아본다.
pub fn fish_seen(w: &World) -> Cutscene {
    let mut beats = Vec::new();
    // 떼가 있는 쪽을 먼저 보여 준다 — 배에서 막 알아본 거리면 말 칸 밑에 가려진다.
    if let Some(school) = w.school {
        beats.push(pan(Some(school.pos.lerp(w.player.pos, 0.35)), 0.8));
    }
    beats.push(s(Speaker::Popo, Face::Happy, |s| s.fish_seen_1));
    beats.push(s(Speaker::Popo, Face::Normal, |s| s.fish_seen_2));
    if w.school.is_some() {
        beats.push(pan(None, 0.6));
    }
    scene(w, beats)
}

/// 물고기 떼를 따라 갈대밭 속 숨은 못에 닿았다 — 무무를 풀어 준 기록이면 포포의 한마디가 하나 더(`regions.md`).
pub fn fish_found(w: &World) -> Cutscene {
    let mut beats = vec![
        n(|s| s.fish_found_n),
        s(Speaker::Popo, Face::Happy, |s| s.fish_found_1),
    ];
    if w.adv.lore.mumu() {
        beats.push(s(Speaker::Popo, Face::Normal, |s| s.fish_found_mumu));
    }
    beats.push(s(Speaker::Popo, Face::Happy, |s| s.fish_found_2));
    scene(w, beats)
}

/// 숨은 길(0453): 언덕 굴 끝방의 물구멍으로 기어 나오니 마른 개울의 웅덩이 곁 — 굴 어귀에서 기다리던 포포는 땅 밑 물소리를
/// 따라 땅 위로 쫓아와 있다. 걷는 지도에 점선.
pub fn burrow_found(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.burrow_n),
            s(Speaker::Popo, H, |s| s.burrow_1),
            // 개울이 다시 흐른 뒤(0374)면 "이 웅덩이만 물이 차 있던 게"가 안 맞는다(QA 0459).
            if w.creek.is_some() {
                s(Speaker::Popo, N, |s| s.burrow_2_flow)
            } else {
                s(Speaker::Popo, N, |s| s.burrow_2)
            },
            s(Speaker::Popo, H, |s| s.burrow_3),
        ],
    )
}

/// W-9 돌아온 길머리(0374): 선반에 조개 하나 — 라미가 물길을 그렸고, 가지 더미도 그린다. 콩이·보리의 한마디 뒤 둘은
/// 마을로 걸어 나간다(월드의 자리는 기록이 비운다 — 장면 끝).
pub fn home(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Bori, Kongi, Nail, Popo, Rami};
    let shelf = w.shelf_here().unwrap_or(w.player.pos);
    let beats = vec![
        Beat::Do(Step::Face {
            actor: 0,
            dir: shelf - w.player.pos,
        }),
        pan(Some(shelf), 0.8),
        n(|s| s.water9_n1),
        pan(None, 0.6),
        s(Rami, H, |s| s.water9_1),
        s(Popo, Wo, |s| s.water9_2),
        s(Nail, N, |s| s.water9_3),
        s(Rami, N, |s| s.water9_4),
        n(|s| s.water9_n2),
        s(Kongi, N, |s| s.water9_5),
        s(Bori, H, |s| s.water9_6),
    ];
    let mut c = scene(w, beats);
    super::hill::walk_out(
        &mut c,
        w,
        &[
            (Folk::Bori, i18n::s().bori_name, Some(Sprite::Bori), 140.0),
            (Folk::Kongi, i18n::s().name_kongi, None, 120.0),
        ],
    );
    c
}
