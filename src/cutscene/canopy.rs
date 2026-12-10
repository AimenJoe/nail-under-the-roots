//! 2장 수관 마을의 장면(M6, `docs/chapter-2/script.md` C-1 — 0384). 대사는 i18n의 `canopy*`·`hami_*` 줄.
//!
//! - `fall`: C-1 — 밑동에서 떨어진 바구니가 보이는 데까지 오면(앱이 `fall`을 먼저 시작해 하미가 바구니 곁에 선다).
//!   카메라가 하미로 갔다가 돌아온다. 끝나면 줄기 속 옛길로 걸어 오른다(가지 층에 서면 `fall` 끝 — `Fact::Boughs`).
//! - `hami_chat`: 그 뒤의 하미(차례로).
//!
//! 하미의 몸은 월드가 그린다(배우는 말만 한다 — 초상화는 아직 없다).

use super::beat::{n, pan, s, scene, Beat};
use super::*;
use crate::lore::Folk;

/// C-1: 큰 나무 밑동. 부서진 바구니, 똬리 진 굵은 줄. 줄기를 타고 하미가 내려온다.
pub fn fall(w: &World) -> Cutscene {
    use Face::{Normal as N, Worried as Wo};
    use Speaker::{Hami, Nail, Popo};
    let hami = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Hami)
        .map(|(_, q)| q);
    let mut beats = Vec::new();
    if let Some(q) = hami {
        beats.push(pan(Some(q), 1.0));
    }
    beats.extend([
        n(|s| s.canopy1_n1),
        Beat::Do(Step::Card {
            name: i18n::s().name_hami,
            sub: |s| s.card_hami,
            secs: 2.2,
        }),
        s(Hami, N, |s| s.canopy1_1),
        s(Nail, N, |s| s.canopy1_2),
        s(Hami, N, |s| s.canopy1_3),
        s(Popo, Wo, |s| s.canopy1_4),
        s(Hami, N, |s| s.canopy1_5),
        s(Nail, N, |s| s.canopy1_6),
        s(Hami, N, |s| s.canopy1_7),
        n(|s| s.canopy1_n2),
        s(Popo, Wo, |s| s.canopy1_8),
        s(Nail, Wo, |s| s.hill7_5),
        s(Popo, Wo, |s| s.canopy1_9),
        s(Nail, Wo, |s| s.hill7_5),
        s(Popo, N, |s| s.canopy1_10),
        s(Hami, N, |s| s.canopy1_11),
    ]);
    if hami.is_some() {
        beats.push(pan(None, 0.8));
    }
    scene(w, beats)
}

/// 밑동의 하미(C-1 뒤): 말 걸 때마다 차례로.
pub fn hami_chat(w: &World, turn: usize) -> Cutscene {
    const LINES: [Tr; 2] = [|s| s.hami_c1, |s| s.hami_c2];
    talk(
        w,
        &[(Speaker::Hami, LINES[turn % LINES.len()], Face::Normal)],
    )
}
