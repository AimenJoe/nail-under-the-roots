//! 2장 프롤로그(0336, `docs/chapter-2/script.md` P-1~P-5). 대사는 i18n의 `pro*` 줄, 장면은 여기서 짠다.
//!
//! - `root_door`: P-1(나가는 씨)·P-2(원정대)·P-3(뿌리 문) — 참 엔딩 뒤 마을에 다시 들어설 때 한 번(`flow::prologue_due`).
//!   마을 이웃은 월드가 그린다(배우는 말만 한다). 걷는 것은 나일뿐 — 큰 나무 앞 → 모닥불 곁 → 뿌리 문 앞.
//! - `bag`: P-4 — 초록 가장자리의 개미 굴 터를 비운 뒤(`runner`가 끝나는 순간).
//! - `ridge`: P-5 — 초록 가장자리 마루(전망 자리)에서 언덕이 처음 보일 때. 첫 내레이션 뒤 일러스트 `Illust::RidgeTree`
//!   (언덕 마루에서 돌아본 큰 나무, 0339) 위에서 둘이 말하고, 지도의 첫 줄은 월드로 돌아와서.
//!
//! 그림이 없는 몸짓(꽃이 지는 것, 씨가 머리에 떨어지는 것, 포포가 손을 적시는 것)은 짧은 내레이션으로 말한다.

use super::*;
use crate::map::{cell_center, TILE};

enum Beat {
    Say(Speaker, Face, Tr),
    Do(Step),
}

fn s(who: Speaker, face: Face, text: Tr) -> Beat {
    Beat::Say(who, face, text)
}

fn n(text: Tr) -> Beat {
    Beat::Do(Step::Narrate(text))
}

/// 말하는 이웃은 나오는 차례대로 배우가 된다(`talk`와 같은 틀), 배우 0은 늘 플레이어.
fn scene(w: &World, beats: Vec<Beat>) -> Cutscene {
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
fn walk(to: Vec2, speed: f32) -> Beat {
    Beat::Do(Step::Move {
        actor: 0,
        to,
        speed,
    })
}

fn pan(to: Option<Vec2>, secs: f32) -> Beat {
    Beat::Do(Step::Pan { to, secs })
}

/// 마을 지도의 자리들(`village::ROWS`): 큰 나무('Y'), 모닥불(소품), 뿌리 문(`wild::ROOT_DOOR`).
struct VillageSpots {
    tree: Vec2,
    fire: Vec2,
    door: Vec2,
}

fn village_spots() -> VillageSpots {
    let p = crate::village::parse();
    let tree = p
        .marks
        .iter()
        .find(|(c, _)| *c == 'Y')
        .map(|m| m.1)
        .unwrap_or(p.start);
    let fire = p
        .props
        .iter()
        .find(|pr| pr.kind == crate::room::PropKind::Campfire)
        .map(|pr| pr.rect.center())
        .unwrap_or(p.start);
    let (x, y) = crate::wild::ROOT_DOOR;
    VillageSpots {
        tree,
        fire,
        door: cell_center(x, y),
    }
}

/// P-1~P-3: 참 엔딩 뒤의 아침, 마을. 끝나면 뿌리 문이 열려 있다(`Cue::RootOpen`).
pub fn root_door(w: &World) -> Cutscene {
    use Face::{Determined as D, Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Bori, Doto, Halmae, Kongi, Nail, Popo};
    let at = village_spots();
    // 선 자리: 큰 나무 앞(새싹 곁) — 왼쪽 아래 칸, 모닥불 오른쪽 아래, 뿌리 문 두 칸 아래.
    let by_tree = at.tree + vec2(-TILE, 2.0 * TILE);
    let by_fire = at.fire + vec2(TILE, TILE);
    let by_door = at.door + vec2(0.0, 2.0 * TILE);
    let beats = vec![
        // 다음 날 아침: 어두워졌다가 나무 앞에서 밝아진다.
        Beat::Do(Step::Fade {
            to_clear: false,
            secs: 0.6,
        }),
        walk(by_tree, 100_000.0),
        Beat::Do(Step::Face {
            actor: 0,
            dir: vec2(0.0, -1.0),
        }),
        pan(Some(at.tree + vec2(0.0, TILE)), 0.01),
        Beat::Do(Step::Fade {
            to_clear: true,
            secs: 1.0,
        }),
        // P-1 나가는 씨, 들어오는 씨
        n(|s| s.pro1_n1),
        s(Doto, H, |s| s.pro1_1),
        s(Halmae, H, |s| s.pro1_2),
        n(|s| s.pro1_n2),
        Beat::Do(Step::Cue {
            cue: Cue::Petals(true),
            at: at.tree + vec2(0.0, TILE),
        }),
        s(Doto, Wo, |s| s.pro1_3),
        s(Halmae, N, |s| s.pro1_4),
        s(Nail, Wo, |s| s.pro1_5),
        s(Halmae, H, |s| s.pro1_6),
        n(|s| s.pro1_n3),
        Beat::Do(Step::Cue {
            cue: Cue::Sparkle,
            at: by_tree - vec2(0.0, TILE),
        }),
        s(Nail, Wo, |s| s.pro1_7),
        s(Popo, N, |s| s.pro1_8),
        n(|s| s.pro1_n4),
        Beat::Do(Step::Hush(true)),
        s(Popo, N, |s| s.pro1_9),
        s(Doto, N, |s| s.pro1_10),
        s(Popo, N, |s| s.pro1_11),
        n(|s| s.pro1_n5),
        pan(Some(at.door), 1.6),
        s(Popo, D, |s| s.pro1_12),
        s(Nail, Wo, |s| s.pro1_13),
        s(Popo, D, |s| s.pro1_14),
        Beat::Do(Step::Hush(false)),
        // P-2 원정대가 귀환하지 않았다 — 모닥불 곁으로.
        pan(None, 0.8),
        walk(by_fire, 60.0),
        pan(Some(at.fire), 0.6),
        s(Bori, N, |s| s.pro2_1),
        s(Bori, Wo, |s| s.pro2_2),
        s(Nail, Wo, |s| s.pro2_3),
        s(Bori, Wo, |s| s.pro2_4),
        s(Popo, N, |s| s.pro2_5),
        pan(Some(at.door), 1.2),
        s(Nail, N, |s| s.pro2_6),
        s(Bori, N, |s| s.pro2_7),
        s(Popo, N, |s| s.pro2_8),
        s(Nail, D, |s| s.pro2_9),
        s(Bori, H, |s| s.pro2_10),
        s(Popo, H, |s| s.pro2_11),
        // P-3 뿌리 문 — 포포가 좌판을 지고, 콩이가 뿌리를 민다.
        pan(None, 0.6),
        walk(by_door, 60.0),
        Beat::Do(Step::Face {
            actor: 0,
            dir: vec2(0.0, -1.0),
        }),
        pan(Some(at.door + vec2(0.0, TILE)), 0.6),
        n(|s| s.pro3_n1),
        s(Nail, N, |s| s.pro3_1),
        s(Popo, H, |s| s.pro3_2),
        s(Kongi, N, |s| s.pro3_3),
        s(Kongi, D, |s| s.pro3_4),
        Beat::Do(Step::Cue {
            cue: Cue::RootOpen,
            at: at.door + vec2(0.0, TILE * 0.5),
        }),
        Beat::Do(Step::Wait(0.8)),
        s(Kongi, H, |s| s.pro3_5),
        // 나일이 뛰어나가려다 — 콩이가 부른다.
        walk(by_door - vec2(0.0, TILE * 0.75), 140.0),
        s(Kongi, Wo, |s| s.pro3_6),
        s(Kongi, H, |s| s.pro3_7),
        n(|s| s.pro3_n2),
        pan(None, 0.8),
    ];
    scene(w, beats)
}

/// P-4: 개미 굴 터를 비운 뒤 — 떨어뜨린 가방과 쪽지.
pub fn bag(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N, Worried as Wo};
    use Speaker::{Nail, Popo};
    let beats = vec![
        Beat::Do(Step::Wait(0.6)),
        n(|s| s.pro4_n1),
        s(Popo, H, |s| s.pro4_1),
        s(Nail, Wo, |s| s.pro4_2),
        n(|s| s.pro4_n2),
        s(Popo, Wo, |s| s.pro4_3),
        s(Nail, Wo, |s| s.pro4_4),
        s(Popo, N, |s| s.pro4_5),
        s(Popo, N, |s| s.pro4_6),
    ];
    scene(w, beats)
}

/// P-5: 초록 가장자리 마루에서 돌아본다. 마을은 왼쪽(서쪽) 멀리.
pub fn ridge(w: &World) -> Cutscene {
    use Face::{Happy as H, Normal as N};
    use Speaker::{Nail, Popo};
    let back = w.player.pos - vec2(6.0 * TILE, 0.0);
    let beats = vec![
        Beat::Do(Step::Face {
            actor: 0,
            dir: vec2(-1.0, 0.0),
        }),
        n(|s| s.pro5_n1),
        pan(Some(back), 1.6),
    ];
    // 돌아본 큰 나무(0339): 그림이 들어서고, 둘의 말은 그림 위에서. 지도의 첫 줄은 다시 월드에서.
    let beats = beats
        .into_iter()
        .chain(super::cut_to(Some(Illust::RidgeTree)).map(Beat::Do))
        .chain([
            n(|s| s.pro5_n2),
            s(Nail, N, |s| s.pro5_1),
            s(Popo, H, |s| s.pro5_2),
            s(Nail, H, |s| s.pro5_3),
            s(Popo, H, |s| s.pro5_4),
        ])
        .chain(super::cut_to(None).map(Beat::Do))
        .chain([n(|s| s.pro5_n3), pan(None, 1.0)])
        .collect();
    scene(w, beats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::Character;
    use crate::map::Cell;

    /// 프롤로그 앞의 마을: 참 엔딩을 봤고 뿌리 문은 아직(기록에는 장면 직전에 열어 둔다 — 앱이 그렇게 한다).
    fn village_before() -> World {
        let mut p = crate::profile::Profile::default();
        for k in [
            crate::profile::key::TUTORIAL,
            crate::profile::key::BORI_BACK,
            crate::profile::key::MOMO_BACK,
            crate::profile::key::DOTO_MEMORY,
            crate::profile::key::KONGI_BACK,
            crate::profile::key::HALF_ENDING,
            crate::profile::key::TRUE_ENDING,
        ] {
            p.set(k);
        }
        World::village(crate::village::State::of(&p, Character::Mole))
    }

    fn door_open(w: &World) -> bool {
        let (x, y) = crate::wild::ROOT_DOOR;
        w.adv.village.is_some_and(|v| v.root_door)
            && w.room
                .grid
                .as_ref()
                .is_some_and(|g| g.get(x, y) == Cell::Floor)
    }

    /// 끝까지 보면: 콩이가 뿌리를 밀어 문 칸이 트이고, 나일은 문 앞에 서 있다(곧장 걸어 나갈 수 있게).
    #[test]
    fn root_door_scene_opens_the_door_and_leaves_nail_before_it() {
        let mut w = village_before();
        assert!(!door_open(&w));
        let mut c = root_door(&w);
        let mut f = 0;
        while !c.is_done() && f < 60 * 600 {
            let a = Actions {
                confirm: f % 20 == 0,
                ..Default::default()
            };
            c.update(&a, 1.0 / 60.0, &mut w);
            f += 1;
        }
        assert!(c.is_done(), "장면이 끝난다");
        assert!(door_open(&w), "콩이가 문을 열었다");
        let door = village_spots().door;
        assert!(
            w.player.pos.distance(door) < 2.5 * TILE,
            "나일은 문 앞: {:?}",
            w.player.pos
        );
        // 선 자리는 다 바닥(벽 속에 서지 않는다).
        let g = w.room.grid.as_ref().unwrap();
        let cell = (w.player.pos / TILE).floor();
        assert_ne!(g.get(cell.x as usize, cell.y as usize), Cell::Wall);
    }

    /// 건너뛰어도 문은 열린다(기록은 이미 열려 있다).
    #[test]
    fn skipping_still_opens_the_door() {
        let mut w = village_before();
        let mut c = root_door(&w);
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert!(c.is_done());
        assert!(door_open(&w));
    }

    /// 나일이 걷는 자리(나무 앞·모닥불 곁·문 앞)는 마을의 바닥 칸이다.
    #[test]
    fn standing_spots_are_floor() {
        let at = village_spots();
        let g = crate::village::parse().grid;
        for p in [
            at.tree + vec2(-TILE, 2.0 * TILE),
            at.fire + vec2(TILE, TILE),
            at.door + vec2(0.0, 2.0 * TILE),
            at.door + vec2(0.0, 1.25 * TILE),
        ] {
            let c = (p / TILE).floor();
            assert_eq!(g.get(c.x as usize, c.y as usize), Cell::Floor, "{p:?}");
        }
    }

    /// P-4·P-5는 들판(초록 가장자리)에서 끝까지 돈다 — 카메라는 플레이어에게 돌아온다.
    #[test]
    fn verge_scenes_play_through() {
        for make in [bag as fn(&World) -> Cutscene, ridge] {
            let mut w = World::wild(crate::wild::VERGE, Some('1'));
            let mut c = make(&w);
            let mut f = 0;
            while !c.is_done() && f < 60 * 300 {
                let a = Actions {
                    confirm: f % 20 == 0,
                    ..Default::default()
                };
                c.update(&a, 1.0 / 60.0, &mut w);
                f += 1;
            }
            assert!(c.is_done());
            assert_eq!(w.adv.cam_hold, None, "카메라는 플레이어에게");
        }
    }
}
