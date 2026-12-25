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
//! - `warden_open`: B-4 — 바람 고개 가운데 섬의 조청 할배 곁에 섰다(앱이 `warden`을 시작한다, 0437). 줄이 하늘을 덮었다.
//!   "넘어간 것은 돌아오지 않았다. 나는 세었다." — "닫아 두면 길이 아니잖아." 장면이 닫히면 할배가 깬다.
//! - `warden_beat`: B-5·B-6 싸움 한가운데의 한마디(단계·건너오는 이웃·굵은 줄·말뚝).
//! - `warden_end`: B-6 끝 — 셋째 줄을 걸었다(앱이 `warden`을 끝낸다). 까치 내외 "셋." "이건 덤이야." 줄이 다리가 된다.
//!
//! - `home`: E-1 길머리 — 줄다리를 건넌 뒤 길머리의 보리·라미에게 말을 걸었다(0441). 방울, 선반의 매듭 끈, "다들 왔구나" —
//!   보리는 마을로 걸어 나간다.
//! - `home_fire`: E-1·E-2 마을 — 그 뒤 마을에 처음 들었다. 저녁 모닥불, 할매의 새 무늬, 포포의 물병(E-1b), 이어 큰 나무
//!   밑에서 포포가 묻는다 "이제 어디로 갈 거야?" — 세 답(`Step::Choose`), 꽃씨가 문 너머로, 답마다 끝 그림(E-2, 0443).
//!
//! - `seeds_open`·`rope_seed`: 생태 조사 "줄에 걸린 씨앗들"(0464) — 여행자 셋을 푼 뒤 줄 끝의 씨앗 곁에서 포포가 말을 꺼내고,
//!   하나씩 살펴 어디 것인지 고른다(물음 — 맞으면 포포가 그곳을 알아보고, 틀리면 실마리 한 줄).
//!
//! 포포·모모와 모인 사람들의 몸은 월드가 그린다(배우는 말만 한다).

use super::beat::{n, pan, s, scene, Beat};
use super::*;
use crate::endings::{Companion, Epilogue};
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
    // 일러스트 「줄에 걸린 것들」(0486) 위에서 첫 줄 — 줄에 걸린 것을 한눈에 보이고, 여행자의 첫 말부터는 월드.
    beats.extend(super::cut_to(Some(Illust::BeyondCaught)).map(Beat::Do));
    beats.push(n(|s| s.caught1_n1));
    beats.extend(super::cut_to(None).map(Beat::Do));
    beats.extend([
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

/// 바람 고개의 할배 자리(없으면 플레이어 곁).
fn warden_at(w: &World) -> Vec2 {
    w.enemies
        .iter()
        .find(|e| e.alive && e.kind == crate::enemy::Kind::Warden)
        .map_or(w.player.pos, |e| e.pos)
}

/// B-4: 바람 고개. 줄이 하늘을 덮었다. 한가운데 늙은 거미가 매듭 진 끈을 훑고 있다 — 조청 할배.
pub fn warden_open(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Kongi, Nail, Popo, Warden};
    let at = warden_at(w);
    scene(
        w,
        vec![
            Beat::Do(Step::Hush(true)),
            Beat::Do(Step::Face {
                actor: 0,
                dir: at - w.player.pos,
            }),
            pan(Some(at), 1.1),
            n(|s| s.warden_n1),
            Beat::Do(Step::Card {
                name: i18n::s().name_warden,
                sub: |s| s.card_warden,
                secs: 2.2,
            }),
            s(Warden, N, |s| s.warden_1),
            s(Nail, N, |s| s.warden_2),
            s(Warden, N, |s| s.warden_3),
            s(Warden, N, |s| s.warden_4),
            n(|s| s.warden_n2),
            s(Warden, N, |s| s.warden_5),
            s(Warden, Wo, |s| s.warden_6),
            s(Popo, Wo, |s| s.warden_7),
            s(Warden, N, |s| s.warden_8),
            s(Kongi, Wo, |s| s.warden_9),
            n(|s| s.warden_n3),
            pan(None, 0.8),
            Beat::Do(Step::Hush(false)),
        ],
    )
}

/// B-5·B-6 싸움 한가운데의 한마디.
pub fn warden_beat(w: &World, b: crate::adventure::WardenBeat) -> Cutscene {
    use crate::adventure::WardenBeat as B;
    use crate::world::Who;
    use Face::{Happy as H, Worried as Wo};
    use Speaker::{Doto, Kongi, Miru, Momo, Popo, Susu, Warden};
    let beats = match b {
        B::Close => vec![s(Warden, Wo, |s| s.warden_close)],
        B::Rise => vec![
            s(Susu, H, |s| s.warden_rise1),
            s(Warden, Face::Determined, |s| s.warden_rise2),
            s(Miru, H, |s| s.warden_rise3),
            s(Momo, H, |s| s.warden_momo),
        ],
        B::Join(Who::Kongi) => vec![s(Kongi, H, |s| s.warden_kongi)],
        B::Join(Who::Susu) => vec![s(Susu, H, |s| s.warden_susu)],
        B::Join(Who::Doto) => vec![s(Doto, H, |s| s.warden_doto)],
        B::Join(_) => vec![s(Momo, H, |s| s.warden_momo)],
        B::Spent => {
            let at = warden_at(w);
            vec![
                pan(Some(at), 0.8),
                n(|s| s.warden_spent_n),
                s(Warden, Face::Worried, |s| s.warden_spent),
                pan(None, 0.6),
            ]
        }
        B::Caught => vec![s(Popo, H, |s| s.warden_caught)],
        B::Tied(1) => vec![s(Miru, H, |s| s.warden_tie1)],
        B::Tied(_) => vec![s(Susu, H, |s| s.warden_tie2)],
    };
    scene(w, beats)
}

/// B-6 끝: 셋째 줄. 가장 높은 말뚝. 까치 내외가 줄 끝을 물고 올라간다 — 세 가닥이 팽팽해지고 줄이 다리가 된다.
pub fn warden_end(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Mari, Mori};
    let at = warden_at(w);
    scene(
        w,
        vec![
            s(Mari, N, |s| s.warden_tie3),
            s(Mori, H, |s| s.warden_tie4),
            pan(Some(at), 1.2),
            n(|s| s.warden_end_n),
            // 줄다리(0440): 어두워진 동안 할배가 다리 한끝으로 가 앉는다 — 밝아지면 세 줄이 다리가 되어 있다.
            Beat::Do(Step::Fade {
                to_clear: false,
                secs: 0.6,
            }),
            Beat::Do(Step::Cue {
                cue: Cue::WardenSeat,
                at,
            }),
            pan(Some(bridge_mid(w).unwrap_or(at)), 0.01),
            Beat::Do(Step::Fade {
                to_clear: true,
                secs: 0.8,
            }),
            Beat::Do(Step::Wait(0.6)),
            // 주인의 것(0412): 줄을 걸던 이가 남은 줄을 건넨다 — 줄 타래(0476).
            n(|s| s.warden_skein_n),
            s(Speaker::Warden, Face::Happy, |s| s.warden_skein),
            Beat::Do(Step::GiveCharm(crate::equipment::ROPE_SKEIN)),
            pan(None, 1.0),
        ],
    )
}

/// 줄다리 한가운데(다리 한끝 `6`과 맞은편 끝 `7` 사이 — 없으면 `None`).
fn bridge_mid(w: &World) -> Option<Vec2> {
    let a = w.wild_mark(crate::wild::WARDEN_SEAT)?;
    let b = w.wild_mark(crate::wild::BRIDGE_END)?;
    Some((a + b) * 0.5)
}

/// B-7(0440): 줄다리 한끝. 파수자가 매듭 끈을 쥐고 앉아 있다 — "넘어간 걸 세신 거예요. 이제 넘어온 것도 세면 돼요."
pub fn bridge_head(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Rami, Warden};
    let at = warden_at(w);
    let far = w
        .wild_mark(crate::wild::BRIDGE_END)
        .unwrap_or(at + vec2(160.0, 0.0));
    scene(
        w,
        vec![
            Beat::Do(Step::Face {
                actor: 0,
                dir: at - w.player.pos,
            }),
            pan(Some(at), 0.9),
            n(|s| s.bridge_n1),
            s(Warden, N, |s| s.bridge_1),
            s(Nail, N, |s| s.bridge_2),
            s(Warden, N, |s| s.bridge_3),
            // 고개 너머(동쪽)를 본다.
            Beat::Do(Step::Face {
                actor: 0,
                dir: vec2(1.0, 0.0),
            }),
            pan(Some(far), 1.3),
            Beat::Do(Step::Wait(0.7)),
            s(Nail, N, |s| s.bridge_4),
            s(Nail, N, |s| s.bridge_5),
            pan(Some(at), 0.9),
            n(|s| s.bridge_n2),
            s(Warden, Wo, |s| s.bridge_6),
            n(|s| s.bridge_n3),
            s(Rami, N, |s| s.bridge_7),
            s(Rami, H, |s| s.bridge_8),
            s(Warden, Face::Happy, |s| s.bridge_9),
            s(Rami, H, |s| s.bridge_10),
            pan(None, 0.8),
        ],
    )
}

/// B-8(0440 · 그림 0444): 줄다리 위. 일러스트 「줄다리 위의 황새」 — 고개 너머가 보이고, 큰 날개가 지나가고 딱, 한 번.
/// "다녀올게". 콩이가 다리 앞에서 망설이는 데부터 다시 월드.
pub fn bridge_end(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Kongi, Momo, Nail, Popo, Rami};
    // 일러스트 「줄다리 위의 황새」(0444) 위에서 고개 너머와 날개 — 그림이 날개 그림자를 그리고, 소리만 월드 큐로.
    // 콩이가 다리 앞에서 망설이는 데부터는 다시 월드.
    let p = w.player.pos;
    let beats = [Beat::Do(Step::Face {
        actor: 0,
        dir: vec2(1.0, 0.0),
    })]
    .into_iter()
    .chain(super::cut_to(Some(Illust::BeyondBridge)).map(Beat::Do))
    .chain([
        n(|s| s.bridge_end_n1),
        s(Nail, N, |s| s.bridge_end_1),
        s(Popo, N, |s| s.bridge_end_2),
        Beat::Do(Step::Cue {
            cue: Cue::Wings,
            at: p,
        }),
        n(|s| s.bridge_end_n2),
        s(Momo, N, |s| s.bridge_end_3),
        s(Rami, H, |s| s.bridge_end_4),
        s(Popo, Wo, |s| s.bridge_end_5),
        s(Rami, H, |s| s.bridge_end_6),
        s(Popo, H, |s| s.bridge_end_7),
    ])
    .chain(super::cut_to(None).map(Beat::Do))
    .chain([
        n(|s| s.bridge_end_n3),
        s(Kongi, H, |s| s.bridge_end_8),
        s(Popo, H, |s| s.bridge_end_9),
        s(Nail, H, |s| s.bridge_end_10),
    ])
    .collect();
    scene(w, beats)
}

/// E-1 다녀왔습니다 — 길머리(0441): 방울이 울리고, 선반에 매듭 끈 한 토막이 더해져 있다. 보리 "원정대 — 아니다. 다들
/// 왔구나", 포포 "이번엔 인정할게", 라미가 끈을 잇겠다고. 그 뒤 보리는 마을로 걸어 나간다. 기록(`lore::BEYOND_HOME_KEY`)은
/// 앱이 장면을 지은 뒤 적는다.
pub fn home(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Bori, Popo, Rami};
    let shelf = w.shelf_here().unwrap_or(w.player.pos);
    let mut beats = vec![Beat::Do(Step::Face {
        actor: 0,
        dir: shelf - w.player.pos,
    })];
    if let Some(bell) = w.bell_here() {
        beats.push(Beat::Do(Step::Cue {
            cue: Cue::Bell,
            at: bell,
        }));
        beats.push(Beat::Do(Step::Wait(0.6)));
    }
    beats.extend([
        pan(Some(shelf), 0.8),
        n(|s| s.home1_n1),
        pan(None, 0.6),
        s(Bori, H, |s| s.home1_1),
        s(Popo, H, |s| s.home1_2),
        s(Rami, N, |s| s.home1_3),
    ]);
    let mut c = scene(w, beats);
    super::hill::walk_out(
        &mut c,
        w,
        &[(Folk::Bori, i18n::s().bori_name, Some(Sprite::Bori), 140.0)],
    );
    c
}

/// E-1 다녀왔습니다 — 마을의 저녁 모닥불(0441): 이웃들의 이야기가 겹치고, 할매가 다섯 가지를 보고 새 무늬를 건다(선 셋이 한
/// 점에서), 포포가 아이들과 실뜨기를 하다 물병을 내민다. 이어 E-2(0443): 큰 나무 밑 새싹 곁에서 포포의 물음과 세 답 — 고른
/// 답을 앱이 `Cutscene::chosen`으로 읽어 적고 `home`을 끝낸다. 건너뛰기는 물음에서 멈춘다. 걷는 것은 배우 0뿐. 저녁은
/// `Step::Night`로 내렸다가 장면 끝에 걷는다(마을엔 밤을 옮기는 틱이 없다). 그림이 없는 몸짓은 내레이션으로(프롤로그와 같다).
pub fn home_fire(w: &World, ep: &Epilogue) -> Cutscene {
    use crate::map::TILE;
    use Face::{Happy as H, Normal as N};
    use Speaker::{Doto, Halmae, Nail, Popo};
    let at = super::prologue::village_spots();
    let by_fire = at.fire + vec2(TILE, TILE);
    // 새싹 곁(프롤로그 P-1과 같은 자리) — 꽃이 지고 씨앗이 바람을 탄다.
    let by_tree = at.tree + vec2(-TILE, 2.0 * TILE);
    let sprout = at.tree + vec2(0.0, TILE);
    let fade = |to_clear: bool, secs: f32| Beat::Do(Step::Fade { to_clear, secs });
    // 세 답이 다 지나는 한가운데(E-2 "공통"): 꽃이 지고, 도토가 일어서다 앉고, 꽃씨가 문 너머로.
    let common = || {
        vec![
            n(|s| s.home2_n2),
            Beat::Do(Step::Cue {
                cue: Cue::Petals(true),
                at: sprout,
            }),
            n(|s| s.home2_n3),
            s(Doto, N, |s| s.home2_d),
            pan(Some(at.door), 1.6),
            n(|s| s.home2_n4),
        ]
    };
    // 끝 그림 셋(`docs/chapter-2/endings.md` E-2): 첫째 답은 일러스트 「다 자란 지도」(0488) 위에서 끝줄을 읽는다. 둘째·셋째는
    // 그림이 아직 없어 카메라로 대신한다 — 오면 `cut_to`로.
    let end = |reply: Vec<Beat>, tail: Vec<Beat>| {
        let mut v = reply;
        v.extend(common());
        v.extend(tail);
        v.push(Beat::Do(Step::Wait(0.6)));
        v
    };
    let mut beats = vec![
        fade(false, 0.6),
        super::beat::walk(by_fire, 100_000.0),
        Beat::Do(Step::Face {
            actor: 0,
            dir: at.fire - by_fire,
        }),
        Beat::Do(Step::Night {
            to: HOME_DUSK,
            secs: 0.01,
        }),
        pan(Some(at.fire), 0.01),
        fade(true, 1.0),
        // E-1b 마을 저녁
        n(|s| s.home1_n2),
        n(|s| s.home1_nf),
    ];
    // 동행의 한마디(E-2b, 0445): 들은 모닥불 이야기를 되짚는 줄, 적게 들었으면 따뜻한 기본 말 — 기록이 고른다.
    beats.extend(
        ep.farewells
            .map(|(who, text)| s(farewell_speaker(who), H, text)),
    );
    beats.extend(vec![
        n(|s| s.home1_n3),
        s(Halmae, H, |s| s.home1_4),
        n(|s| s.home1_n4),
        s(Popo, N, |s| s.home1_5),
        // E-2 큰 나무 밑 — 이제 어디로?
        fade(false, 0.8),
        super::beat::walk(by_tree, 100_000.0),
        Beat::Do(Step::Face {
            actor: 0,
            dir: vec2(0.0, -1.0),
        }),
        pan(Some(sprout), 0.01),
        fade(true, 1.0),
        n(|s| s.home2_n1),
        Beat::Choose(
            Popo,
            N,
            |s| s.home2_ask,
            vec![
                (
                    |s| s.home2_a1,
                    end(
                        vec![
                            s(Popo, H, |s| s.home2_1a),
                            s(Nail, N, |s| s.home2_1b),
                            s(Popo, H, |s| s.home2_1c),
                            s(Nail, H, |s| s.home2_1d),
                        ],
                        // 다 자란 지도(일러스트 `Illust::BeyondMap`) — 화면이 물러나 지도, 가장자리의 작은 바람.
                        super::cut_to(Some(Illust::BeyondMap))
                            .map(Beat::Do)
                            .into_iter()
                            .chain([n(|s| s.home2_e1)])
                            .collect(),
                    ),
                ),
                (
                    |s| s.home2_a2,
                    end(
                        vec![s(Popo, H, |s| s.home2_2a), s(Nail, H, |s| s.home2_2b)],
                        // 그림 자리: 등불이 켜지는 마을
                        vec![
                            pan(Some(at.fire), 1.2),
                            Beat::Do(Step::Cue {
                                cue: Cue::Sparkle,
                                at: at.fire - vec2(0.0, TILE),
                            }),
                            n(|s| s.home2_e2),
                        ],
                    ),
                ),
                (
                    |s| s.home2_a3,
                    end(
                        vec![s(Popo, H, |s| s.home2_3a), s(Nail, H, |s| s.home2_3b)],
                        // 그림 자리: 빈 종이의 첫 선
                        vec![pan(None, 1.0), n(|s| s.home2_e3)],
                    ),
                ),
            ],
        ),
        fade(false, 0.8),
        // 첫째 답의 끝 그림을 걷는다(다른 답에는 그림이 없어 아무 일도 없다).
        Beat::Do(Step::Illust(None)),
        Beat::Do(Step::Night {
            to: 0.0,
            secs: 0.01,
        }),
        pan(None, 0.01),
        fade(true, 0.8),
    ]);
    scene(w, beats)
}

/// 맺음의 한마디를 하는 이의 대화창 이름표.
fn farewell_speaker(who: Companion) -> Speaker {
    match who {
        Companion::Momo => Speaker::Momo,
        Companion::Kongi => Speaker::Kongi,
        Companion::Susu => Speaker::Susu,
        Companion::Doto => Speaker::Doto,
        Companion::Popo => Speaker::Popo,
    }
}

/// E-1 마을 장면의 저녁(밤 0..1 가운데 — 모닥불 빛이 살 만큼만).
const HOME_DUSK: f32 = 0.55;

#[cfg(test)]
mod tests {
    use super::*;

    /// B-8(0444): 일러스트 「줄다리 위의 황새」 위에서 고개 너머와 날개 소리, 콩이 대목 전에 월드로 돌아온다.
    #[test]
    fn bridge_end_plays_over_the_bridge_illustration() {
        let w = World::wild(crate::wild::PASS, None);
        let c = bridge_end(&w);
        let at = |f: &dyn Fn(&Step) -> bool| c.steps.iter().position(f);
        let open = at(&|s| matches!(s, Step::Illust(Some(Illust::BeyondBridge)))).expect("그림");
        let wings = at(&|s| {
            matches!(
                s,
                Step::Cue {
                    cue: Cue::Wings,
                    ..
                }
            )
        })
        .expect("날개 소리");
        let close = at(&|s| matches!(s, Step::Illust(None))).expect("월드로");
        let kongi =
            at(&|s| matches!(s, Step::Narrate(t) if i18n::tr(*t) == i18n::s().bridge_end_n3))
                .expect("콩이 대목");
        assert!(open < wings && wings < close && close < kongi);
    }

    /// B-2(0486): 첫 줄은 일러스트 「줄에 걸린 것들」 위에서, 여행자의 첫 말 전에 월드로 돌아온다.
    #[test]
    fn caught_opens_over_the_illustration() {
        let w = World::wild(crate::wild::CLIMB, None);
        let c = caught(&w);
        let at = |f: &dyn Fn(&Step) -> bool| c.steps.iter().position(f);
        let open = at(&|s| matches!(s, Step::Illust(Some(Illust::BeyondCaught)))).expect("그림");
        let line = at(&|s| matches!(s, Step::Narrate(t) if i18n::tr(*t) == i18n::s().caught1_n1))
            .expect("첫 줄");
        let close = at(&|s| matches!(s, Step::Illust(None))).expect("월드로");
        let later = at(&|s| matches!(s, Step::Narrate(t) if i18n::tr(*t) == i18n::s().caught1_n2))
            .expect("줄을 푸는 대목");
        assert!(open < line && line < close && close < later);
    }

    /// E-1 마을(0441): 저녁으로 내렸다가 끝엔 낮으로 — 마을엔 밤을 옮기는 틱이 없어 장면이 걷지 않으면 밤이 남는다.
    #[test]
    fn home_fire_ends_in_daylight() {
        let w = World::village(crate::village::State::default());
        let nights: Vec<f32> = home_fire(&w, &Epilogue::of(&crate::profile::Profile::default()))
            .steps
            .iter()
            .filter_map(|st| match st {
                Step::Night { to, .. } => Some(*to),
                _ => None,
            })
            .collect();
        assert!(
            nights.first().is_some_and(|n| *n > 0.0),
            "저녁으로 {nights:?}"
        );
        assert_eq!(nights.last(), Some(&0.0), "끝엔 낮으로");
    }

    /// E-2 끝(0488): 첫째 답만 일러스트 「다 자란 지도」 위에서 끝줄을 읽고, 장면은 어느 답이든 그림을 걷고 끝난다.
    #[test]
    fn the_first_answer_ends_over_the_grown_map() {
        let w = World::village(crate::village::State::default());
        let c = home_fire(&w, &Epilogue::of(&crate::profile::Profile::default()));
        let k = crate::i18n::Lang::Ko.strings();
        let ask = c
            .steps
            .iter()
            .position(|st| matches!(st, Step::Choose { .. }))
            .expect("물음");
        let Step::Choose { answers, .. } = &c.steps[ask] else {
            unreachable!()
        };
        let shows_map = |v: &[Step]| {
            let map = v
                .iter()
                .position(|st| matches!(st, Step::Illust(Some(Illust::BeyondMap))));
            let line = v
                .iter()
                .position(|st| matches!(st, Step::Narrate(t) if t(k) == k.home2_e1));
            matches!((map, line), (Some(m), Some(l)) if m < l)
        };
        assert!(shows_map(&answers[0].1), "첫째 답의 끝줄은 지도 위에서");
        for (_, steps) in &answers[1..] {
            assert!(
                !steps.iter().any(|st| matches!(st, Step::Illust(Some(_)))),
                "다른 답은 아직 카메라로"
            );
        }
        assert!(
            c.steps[ask..]
                .iter()
                .any(|st| matches!(st, Step::Illust(None))),
            "끝엔 그림을 걷는다"
        );
    }

    /// E-2b(0445): 마을 모닥불에서 동행 다섯이 한 줄씩, 할매의 무늬 앞에 — 들은 이야기가 바뀌면 줄도 바뀐다.
    #[test]
    fn home_fire_gives_each_companion_a_farewell() {
        let w = World::village(crate::village::State::default());
        let k = crate::i18n::Lang::Ko.strings();
        let lines = |p: &crate::profile::Profile| -> Vec<&'static str> {
            home_fire(&w, &Epilogue::of(p))
                .steps
                .iter()
                .filter_map(|st| match st {
                    Step::Say { text, .. } => Some(text(k)),
                    _ => None,
                })
                .collect()
        };
        let mut p = crate::profile::Profile::default();
        let base = lines(&p);
        let at = |v: &[&str], t: &str| v.iter().position(|x| *x == t);
        let first = at(&base, k.fw_momo).expect("모모의 한마디");
        assert_eq!(
            base[first..first + 5],
            [k.fw_momo, k.fw_kongi, k.fw_susu, k.fw_doto, k.fw_popo]
        );
        assert!(first < at(&base, k.home1_4).unwrap(), "할매의 무늬 앞에");
        p.set(&crate::banter::key("camp_hill_stall"));
        let heard = lines(&p);
        assert!(at(&heard, k.fw_popo_half).is_some() && at(&heard, k.fw_popo).is_none());
    }
}

/// 줄에 걸린 씨앗들(0464): 여행자 셋을 푼 뒤 오르막 줄 끝의 씨앗 곁에 처음 섰다 — 포포가 알아보고 맞혀 보자고 한다.
/// 플레이어 배우의 말은 두지 않는다 — 풀린 오르막은 모모·도토로도 걷는다(0330).
pub fn seeds_open(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    scene(
        w,
        vec![
            n(|s| s.seeds_n),
            s(Speaker::Popo, H, |s| s.seeds_1),
            s(Speaker::Popo, N, |s| s.seeds_2),
        ],
    )
}

/// 줄 끝 `i`의 씨앗을 살핀다(0464): 생김새 한 줄 → 포포의 물음(답 = `errands::SEED_ANSWERS` 차례). 맞는 곳을 고르면 포포가
/// 그곳을 알아보고(이것으로 여섯이 다 차면 맺는 두 줄), 틀리면 실마리 한 줄 — 기록은 앱이(`Ask::RopeSeed`, `errands::sort_seed`).
pub fn rope_seed(w: &World, i: usize) -> Cutscene {
    use crate::errands::{SeedFrom, SEEDS_ALL, SEED_ANSWERS, SEED_FROM};
    use Face::{Happy as H, Normal as N, Worried as Wo};
    let i = i.min(SEED_FROM.len() - 1);
    let (look, right, wrong): (Tr, Tr, Tr) = match i {
        0 => (|s| s.seed_look_0, |s| s.seed_right_0, |s| s.seed_wrong_0),
        1 => (|s| s.seed_look_1, |s| s.seed_right_1, |s| s.seed_wrong_1),
        2 => (|s| s.seed_look_2, |s| s.seed_right_2, |s| s.seed_wrong_2),
        3 => (|s| s.seed_look_3, |s| s.seed_right_3, |s| s.seed_wrong_3),
        4 => (|s| s.seed_look_4, |s| s.seed_right_4, |s| s.seed_wrong_4),
        _ => (|s| s.seed_look_5, |s| s.seed_right_5, |s| s.seed_wrong_5),
    };
    let finishes = (w.adv.lore.seeds() | (1 << i)) == SEEDS_ALL;
    let answers = SEED_ANSWERS
        .iter()
        .map(|&from| -> (Tr, Vec<Beat>) {
            let label: Tr = match from {
                SeedFrom::Village => |s| s.site_village,
                SeedFrom::Hill => |s| s.site_hill,
                SeedFrom::Water => |s| s.site_water,
                SeedFrom::Canopy => |s| s.site_canopy,
                SeedFrom::Garden => |s| s.site_garden,
                SeedFrom::Unknown => |s| s.seeds_unknown,
            };
            let beats = if from == SEED_FROM[i] {
                let mut b = vec![s(Speaker::Popo, H, right)];
                if finishes {
                    b.push(s(Speaker::Popo, N, |s| s.seeds_done_1));
                    b.push(n(|s| s.seeds_done_n));
                }
                b
            } else {
                vec![s(Speaker::Popo, Wo, wrong)]
            };
            (label, beats)
        })
        .collect();
    scene(
        w,
        vec![
            n(look),
            Beat::Choose(Speaker::Popo, N, |s| s.seeds_ask, answers),
        ],
    )
    .asking(Ask::RopeSeed(i as u8))
}

/// 다시 걷기(0465): 지나온 곳의 새 길 `i`(`errands::NEW_PATHS` 차례)를 처음 밟았다 — 풀이 한 줄(누가 냈나) · 포포 둘.
/// 넷째면(기록을 적은 뒤에 짓는다) 포포의 끝 말 · 수첩 한 쪽.
pub fn new_path(w: &World, i: usize) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    let (look, first, second): (Tr, Tr, Tr) = match i {
        0 => (|s| s.rewalk_n_0, |s| s.rewalk_0, |s| s.rewalk_b_0),
        1 => (|s| s.rewalk_n_1, |s| s.rewalk_1, |s| s.rewalk_b_1),
        2 => (|s| s.rewalk_n_2, |s| s.rewalk_2, |s| s.rewalk_b_2),
        _ => (|s| s.rewalk_n_3, |s| s.rewalk_3, |s| s.rewalk_b_3),
    };
    let mut beats = vec![
        n(look),
        s(Speaker::Popo, H, first),
        s(Speaker::Popo, N, second),
    ];
    if w.adv.lore.rewalk() == crate::errands::REWALK_ALL {
        beats.push(s(Speaker::Popo, N, |s| s.rewalk_done_1));
        beats.push(n(|s| s.rewalk_done_n));
    }
    scene(w, beats)
}

/// 여행자 셋의 짐(0470): 줄에 걸린 짐을 처음 풀었다 — 포포가 누구 것인지 알아본다.
pub fn pack_taken(w: &World) -> Cutscene {
    scene(
        w,
        vec![n(|s| s.pack_n), s(Speaker::Popo, Face::Happy, |s| s.pack_1)],
    )
}

/// 여행자 `i`에게 짐을 돌려줬다(0470 — 기록을 적은 뒤에 짓는다): 가려던 곳 한 줄 → 포포가 지도 가장자리에 소문 쪽지.
/// 셋을 다 돌려줬으면 포포의 끝 말 · 수첩 한 쪽.
pub fn pack_returned(w: &World, i: usize) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    let place: Tr = match i {
        0 => |s| s.pack_a,
        1 => |s| s.pack_b,
        _ => |s| s.pack_c,
    };
    let mut beats = vec![
        s(Speaker::Traveler(i as u8), N, place),
        n(|s| s.pack_note_n),
    ];
    if w.adv.lore.packs() == crate::errands::PACKS_ALL {
        beats.push(s(Speaker::Popo, H, |s| s.pack_done));
    }
    scene(w, beats)
}
