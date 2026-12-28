//! y 정렬 그리기: 월드 안의 배우·물건을 발 줄 순서로 한 번에.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum Drawable {
    Pickup(usize),
    Loot(usize),
    Pillar(usize),
    Player,
    Enemy(usize),
    Projectile(usize),
    /// 도토가 던진 도토리(0195).
    Shot(usize),
    Npc,
    /// 2장 T3: 같이 싸우는 동행(`World::companion`).
    Companion,
    /// 배운 손으로 달려온 이웃(0471).
    Helper,
    /// 2장 들판의 사람(0342, `World::folk_here`): 누구·자리.
    Folk(crate::lore::Folk, Vec2),
    /// 라미의 판자(길머리, H-8 뒤, 0351).
    Board(Vec2),
    /// 길머리의 선반과 미루의 조개(0374 — 물가 숲을 푼 뒤).
    Shelf(Vec2),
    /// 잊힌 정원의 참나무(0418)와 남은 덩굴 고리 수.
    Oak(Vec2, u8),
    /// 마을의 어린 참나무(0430 — 텃밭에서 자란 어치의 도토리, 발밑).
    Sapling(Vec2),
    /// 정원의 서 있는 것(`garden.png` 칸, 발밑) — 씨앗 굴의 항아리 줄 · 문 덩굴(0419).
    GardenThing(u32, Vec2),
    /// 둑 밑 한쪽에 걷어 쌓은 가지(0374 — 다루가 풀린 뒤). 둘째: 한 단 줄었나(까치 흥정 뒤, 0413).
    BranchHeap(Vec2, bool),
    /// 다루네 새끼(몇째, 발) — 다루가 꼬리를 내린 뒤 집 앞에.
    Kit(usize, Vec2),
    /// 모모 자리 곁의 방울(고르는 일, 0354).
    Chime(Vec2),
    Neighbor(usize),
    /// 마을(0045): 큰 나무(자리, 잎 단계), 꾸미기(번호, 자리).
    Tree(Vec2, u8),
    Decor(usize, Vec2),
    /// 실 고리(0055).
    DreamLoop(Vec2),
    /// 들어준 부탁의 흔적(0273 B, `quests::ALL` 번호, 자리).
    Trace(usize, Vec2),
    /// 텃밭 칸에 자라는 것(0304 G1)·마을에 옮겨 심은 꽃(번호, 자리).
    Crop(crate::garden::Plot, Vec2),
    Flower(crate::garden::Bloom, usize, Vec2),
    /// 문가의 야광버섯(자리). 몸은 여기서 발 줄로 정렬해 그리고 빛만 빛 패스에 — 빛 패스에 몸까지 그리면 늘 캐릭터 위에 얹혀
    /// 문 곁에 선 캐릭터를 가렸다(사장 2026-12-02).
    Lamp(Vec2),
    /// 2장 큰 풀의 풀 포기 한 줄(칸 x·y, 줄 0·1 — `render/wild.rs`). 발 줄로 정렬돼 풀 안에 선 것의 아래를 가린다.
    Grass(i32, i32, u8),
    /// 못의 갈대 한 줄(T5, 0367 — 칸 x·y, 줄 0·1): 풀처럼 발 줄로 정렬돼 뒤로 지나는 배를 가린다.
    Reed(i32, i32, u8),
    /// 나룻배의 앞쪽(T5, 0367 — 배 한가운데 자리): 탄 이·포포 뒤에 한 번 더 그려 다리를 가린다.
    BoatFront(Vec2),
    /// 수위(0370): 물목(번호) · 같은 빛깔 말뚝(자리, 빛깔 0..3).
    Latch(usize),
    Stake(Vec2, u8),
    /// 볕과 자람(0415): 가림막(번호) · 덩굴 벽(번호).
    Screen(usize),
    VineWall(usize),
    /// 덩굴 덫(0422, `Vines::snares` 번호).
    Snare(usize),
    /// 어치의 묻을 자리에 선 것(0423, `jay::Grove::spots` 번호): 덩굴 벽 · 싹.
    GroveSpot(usize),
    /// 못 바닥의 돌기둥(0374 — 칸 가운데): 키가 커 뒤로 지나는 몸을 가린다.
    StonePillar(Vec2),
    /// 수관 마을의 선 것(M6 — `canopy.png` 칸, 발 자리): 연결 자리 말뚝·옛 승강대 틀.
    CanopyThing(u32, Vec2),
    /// 풀려나 쉬는 여행자(0433 — `World::travelers_here`): 차례, 발 자리, 짐을 돌려받아 일어섰나(0470). 몸이 커서
    /// (받은 그림 18px쯤) 뒤로 지나는 몸을 가린다.
    Traveler(usize, Vec2, bool),
    /// 바람 고개의 말뚝(0488): 칸 한가운데, 줄을 걸었나.
    Post(Vec2, bool),
    /// 윗마을 아이의 그림(0454): 그린 것, 발 자리.
    KidPicture(crate::errands::KidGift, Vec2),
    /// 2장 사람 곁의 등불(0472): 발 자리, 밝힌 수(0 = 빈 등불).
    RoadLamp(Vec2, u8),
    /// 2장 들판의 숲 나무(0344·0345): 밑동 자리, 안쪽 나무인가(조금 어둡게 — 깊이), 좌우 뒤집기.
    EdgeTree(Vec2, bool, bool),
}

/// 그림자 하나: 눕는 벡터(`sun_shear`의 k)와, 굴의 빛 그림자면 도장 채널·진하기.
type Cast = (Vec2, Option<(usize, f32)>);

/// 3/4 시점: 발 위치(y)가 아래인 것이 앞. 그림자는 모두 먼저.
/// `sun`이 있으면 해 그림자 패스(0102): 바닥 것(발밑 그림자·웅덩이·지뢰)은 빼고, 서 있는 것마다 발 줄을 축으로
/// 바닥에 눕혀(`sun_shear`) 그대로 다시 그린다. 색은 버리고 모양만 쓴다(`Renderer::draw_sun_shadows`).
pub(super) fn draw_sorted(art: &Art, w: &World, alpha: f32, shade: Option<Shade>) {
    let ground = shade.is_none();
    SHADOW_PASS.with(|c| c.set(!ground));
    let mut list: Vec<(f32, Drawable)> = Vec::new();
    collect_room(w, alpha, ground, &mut list);
    let pp = lerp(w.player.prev_pos, w.player.pos, alpha);
    // 배에 탔으면(0496) 모는 이는 고물의 동행(몸이 큰 콩이)보다 앞에: 자리의 y가 같아 그리는 차례가 갈리던 것을 정한다.
    let fore = if w.aboard && w.pilot.is_some() {
        1.0
    } else {
        0.0
    };
    list.push((pp.y + 6.0 + fore, Drawable::Player));
    collect_folk(w, alpha, ground, &mut list);
    if let Some(v) = &w.adv.village {
        collect_village(art, w, v, ground, &mut list);
    }
    collect_enemies(w, alpha, ground, &mut list);
    if ground {
        // 풀은 그림자를 드리우지 않는다(낮은 것 — 그림자 패스에는 넣지 않는다).
        super::wild::collect_grass(w, &mut list);
        // 나룻배(0367): 탄 이 뒤에 배의 앞쪽을 한 번 더.
        if let Some(p) = w.pilot.filter(|_| w.aboard) {
            let at = lerp(p.prev, p.pos, alpha);
            list.push((at.y + 8.0, Drawable::BoatFront(at)));
        }
    }
    if art.sunny.is_some() {
        super::wild::collect_edge_trees(w, &mut list);
    }
    draw_ground_hazards(w, alpha, ground);
    collect_shots(w, alpha, ground, &mut list);
    let standing = !matches!(
        w.player.state,
        player::State::Burrow { .. } | player::State::Dead
    );
    if standing && ground {
        draw_ellipse(pp.x, pp.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        draw_player_halo(pp, w.time);
        // 바라보는 쪽(0253): 싸우는 곳에서만 — 마을·쉼터는 고리만.
        let hub = matches!(
            w.adv.place,
            crate::adventure::Place::Village | crate::adventure::Place::Camp
        );
        if !hub {
            draw_facing_mark(pp, w.player.facing, w.time);
        }
    }
    if !ground {
        // 해 그림자: 땅속 플레이어(둔덕)·줍는 것은 그림자를 드리우지 않는다. 모닥불은 돌만(아래).
        // 숲 안쪽 줄의 나무는 그림자를 드리우지 않는다 — 그림자가 어두운 숲바닥·앞줄 나무에 묻혀 안 보이는데, 그림자마다
        // 그리기 묶음이 하나씩 새로 열려(물체마다 눕히는 행렬) 햇볕 언덕이 버벅였다(◆4 사장 — 그리기 묶음이 물가의 두 배 넘게).
        list.retain(|(_, d)| match d {
            Drawable::Player => standing,
            Drawable::Pickup(_) => false,
            Drawable::EdgeTree(_, inner, _) => !inner,
            _ => true,
        });
    }
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (foot, d) in list {
        // 해·모닥불 그림자: 발 줄(foot)을 축으로 눕힌다. 끝에서 되돌린다. 빛이 닿지 않으면 그리지 않는다.
        if let (Some(pass), Drawable::Pillar(i)) = (shade, &d) {
            let p = w.room.props[*i];
            // 굴의 빛 패스: 모닥불은 빛이라 그림자가 없다(돌 그림자는 모닥불 패스가 맡는다).
            if p.kind == PropKind::Campfire && matches!(pass, Shade::Lamps(..)) {
                continue;
            }
            if p.kind == PropKind::Campfire {
                // 모닥불 돌(0105): 불꽃은 빛이라 빼고, 돌만 키워 그려 돌마다 바깥쪽 그림자가 되게 한다.
                // 가로는 불 한가운데를 축으로 양옆으로, 세로는 돌무더기 뒤 끝을 축으로: 3/4 시점에서 뒤(위)로 눕는
                // 그림자는 짧게 줄어 보이므로 뒤쪽 돌은 거의 늘지 않고 앞쪽 돌일수록 앞으로 길어진다.
                let cx = p.rect.center().x;
                let back = p.rect.bottom() + 2.0 - crate::sunny::FIRE_PIT.3 as f32 + 2.0;
                let k = 1.0 + t::FIRE_PIT_SPREAD;
                let m = Mat4::from_cols(
                    vec4(k, 0.0, 0.0, 0.0),
                    vec4(0.0, k, 0.0, 0.0),
                    vec4(0.0, 0.0, 1.0, 0.0),
                    vec4(cx * (1.0 - k), back * (1.0 - k), 0.0, 1.0),
                );
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.push_model_matrix(m);
                draw_campfire_stones(art.sunny.as_ref(), p.rect);
                gl.quad_gl.pop_model_matrix();
                continue;
            }
        }
        // 해 그림자 패스의 몸(플레이어·적·이웃)은 눕힌 그림을 위아래 1px씩 더 찍어 메운다(0208): 세로가 1/3로
        // 납작해지면서 목·꼬리처럼 가는 곳이 1px 줄이나 틈으로 남아 머리·몸·꼬리 그림자가 따로 놀았다(도토).
        // 위로 1px은 거의 몸에 가려지고, 보이는 두께는 아래로 1px만 는다.
        let body = matches!(
            d,
            Drawable::Player
                | Drawable::Enemy(_)
                | Drawable::Npc
                | Drawable::Companion
                | Drawable::Helper
                | Drawable::Neighbor(_)
        );
        let Some(pass) = shade else {
            draw_one(art, w, alpha, d);
            continue;
        };
        // 이 물체의 그림자들: (눕는 벡터, 굴의 빛이면 도장 채널과 진하기). 빛이 닿지 않으면 없다.
        let at = vec2(drawable_x(w, alpha, &d), foot);
        let casts: [Option<Cast>; 3] = match pass {
            Shade::Sun(l) => [
                shadow_dir(at, l.fire, l.bright).map(|k| (k, None)),
                None,
                None,
            ],
            Shade::Lamps(p) => {
                let own = matches!(d, Drawable::Player);
                let c = lamp_casts(p.lights, at, own, p.sunlit);
                [
                    c[0].map(|(a, k)| (k, Some((0, a)))),
                    c[1].map(|(a, k)| (k, Some((1, a)))),
                    sky_cast(p.lights, p.fires, p.sky, p.sunlit, at, own)
                        .map(|a| (crate::shade::sky_dir(), Some((2, a)))),
                ]
            }
        };
        let gl = unsafe { get_internal_gl() };
        for (k, stamp) in casts.into_iter().flatten() {
            if let (Some((channel, a)), Shade::Lamps(p)) = (stamp, pass) {
                // 진하기는 그리기 묶음이 새로 열릴 때 함께 잡힌다 — 아래에서 물체마다 행렬이 바뀌어 묶음이 늘 새로 열린다.
                p.stamps[channel].set_uniform("Strength", a);
                gl_use_material(&p.stamps[channel]);
            }
            for dy in if body {
                &[-1.0, 0.0, 1.0][..]
            } else {
                &[0.0][..]
            } {
                gl.quad_gl.push_model_matrix(
                    Mat4::from_translation(vec3(0.0, *dy, 0.0)) * sun_shear(foot, k),
                );
                draw_one(art, w, alpha, d);
                gl.quad_gl.pop_model_matrix();
            }
        }
    }
    if matches!(shade, Some(Shade::Lamps(..))) {
        gl_use_default_material();
    }
    SHADOW_PASS.with(|c| c.set(false));
}

/// 방의 것(0307 R45 — `draw_sorted`의 단계, 본문 그대로): 기둥·소품, 줍는 것, 떨어진 것. 바닥 그림자는 그 자리에서 바로.
fn collect_room(w: &World, alpha: f32, ground: bool, list: &mut Vec<(f32, Drawable)>) {
    for (i, p) in w.room.props.iter().enumerate() {
        list.push((p.rect.bottom(), Drawable::Pillar(i)));
    }
    // 문가의 야광버섯: 빛나는 것이라 그림자 패스에는 넣지 않는다. 그림(`den.png`)이 없으면 빛 패스의 작은 막대가 대신한다.
    if ground && crate::art::has_den_art() {
        if let Some(g) = &w.room.grid {
            for p in super::lights::doorway_lamp_positions(g, w.adv.cam, 24.0) {
                list.push((p.y + 3.0, Drawable::Lamp(p)));
            }
        }
    }
    for (i, p) in w.pickups.iter().enumerate() {
        list.push((p.pos.y + 4.0, Drawable::Pickup(i)));
        if ground {
            draw_ellipse(p.pos.x, p.pos.y + 4.0, 5.0, 1.8, 0.0, SHADOW_SOFT);
        }
    }
    for (i, l) in w.loot.iter().enumerate() {
        if !ground {
            continue;
        }
        let q = lerp(l.prev_pos, l.pos, alpha);
        list.push((q.y + 2.0, Drawable::Loot(i)));
        let r = if l.kind == loot::LootKind::Berry {
            3.0
        } else {
            2.0
        };
        draw_ellipse(q.x, q.y + 2.0, r, 1.0, 0.0, SHADOW_SOFT);
    }
}

/// 길동무·이웃: 발 줄과 발밑 그림자.
fn collect_folk(w: &World, alpha: f32, ground: bool, list: &mut Vec<(f32, Drawable)>) {
    if let Some(n) = &w.npc {
        let q = lerp(n.prev_pos, n.pos, alpha);
        list.push((q.y + 6.0, Drawable::Npc));
        if ground {
            draw_ellipse(q.x, q.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    if let Some(c) = &w.companion {
        let q = lerp(c.prev_pos, c.pos, alpha);
        list.push((q.y + 6.0, Drawable::Companion));
        if ground {
            draw_ellipse(q.x, q.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    if let Some(h) = &w.helper {
        let q = lerp(h.c.prev_pos, h.c.pos, alpha);
        list.push((q.y + 6.0, Drawable::Helper));
        if ground {
            draw_ellipse(q.x, q.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    // 여행자 셋(0433·0470): 풀린 뒤의 셋과, 지키는 동안 풀려나 앉은 이 — 앉은 몸도 정렬 그리기에 넣어야 그 뒤(위쪽)로
    // 지나는 몸에 덮이지 않는다(`World::travelers_drawn`, 0487).
    // 바람 고개의 말뚝 셋(0488): 발 자리는 칸 한가운데에서 5px 아래(`ridge::draw_post`).
    for (c, tied) in w.pass_posts() {
        list.push((c.y.round() + 5.0, Drawable::Post(c, tied)));
    }
    for (i, at, stood) in w.travelers_drawn() {
        list.push((at.y, Drawable::Traveler(i, at, stood)));
        if ground {
            draw_ellipse(at.x, at.y, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    if let Some(at) = w.board_here() {
        list.push((at.y, Drawable::Board(at)));
    }
    if let Some(at) = w.shelf_here() {
        list.push((at.y + 3.0, Drawable::Shelf(at)));
    }
    if let Some(at) = w.oak_here() {
        list.push((
            at.y + 6.0,
            Drawable::Oak(at + vec2(0.0, 7.0), w.oak_rings()),
        ));
    }
    // 씨앗 굴(0419): 항아리 줄은 늘, 문 덩굴은 막는 동안(세 칸 가운데에 한 장).
    if let Some(at) = w.cellar_shelf() {
        let feet = at + vec2(0.0, 6.0);
        list.push((feet.y, Drawable::GardenThing(crate::art::GARDEN_JARS, feet)));
    }
    let gate = w.cellar_gate();
    if w.cellar_gate_shut() && !gate.is_empty() {
        let mid = gate.iter().copied().sum::<Vec2>() / gate.len() as f32;
        let feet = mid + vec2(0.0, 8.0);
        list.push((feet.y, Drawable::GardenThing(crate::art::GARDEN_GATE, feet)));
    }
    if let Some(at) = w.branch_heap() {
        list.push((at.y + 3.0, Drawable::BranchHeap(at, w.branch_heap_paid())));
    }
    for (k, at) in w.lodge_kits().into_iter().flatten().enumerate() {
        list.push((at.y, Drawable::Kit(k, at)));
        if ground {
            draw_ellipse(at.x, at.y, 5.0, 1.5, 0.0, SHADOW_SOFT);
        }
    }
    if let Some(at) = w.lodge.as_ref().and_then(|l| l.pillar) {
        list.push((at.y + 5.0, Drawable::StonePillar(at)));
    }
    if let Some(s) = &w.sluices {
        for (i, l) in s.latches.iter().enumerate() {
            list.push((l.at.y + 4.0, Drawable::Latch(i)));
        }
        for (at, k) in super::wild::stakes(s) {
            list.push((at.y, Drawable::Stake(at, k)));
        }
    }
    if let Some(v) = &w.vines {
        for (i, s) in v.screens.iter().enumerate() {
            list.push((s.at.y + 6.0, Drawable::Screen(i)));
            if ground {
                draw_ellipse(s.at.x, s.at.y + 6.0, 10.0, 2.0, 0.0, SHADOW_SOFT);
            }
        }
        for (i, vi) in v.vines.iter().enumerate().filter(|(_, vi)| vi.wall) {
            list.push((vi.at.y + 7.0, Drawable::VineWall(i)));
        }
        for (i, sn) in v.snares.iter().enumerate() {
            list.push((sn.at.y + 5.0, Drawable::Snare(i)));
        }
    }
    for (i, s) in w.grove.iter().flat_map(|g| g.spots.iter().enumerate()) {
        if s.wall > 0.0 || s.sprout > 0.0 {
            list.push((s.at.y + 7.0, Drawable::GroveSpot(i)));
        }
    }
    for (frame, feet) in super::canopy::standing_things(w) {
        list.push((feet.y, Drawable::CanopyThing(frame, feet)));
        if ground {
            draw_ellipse(feet.x, feet.y, 7.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    if let Some((g, feet)) = w.kid_picture() {
        list.push((feet.y, Drawable::KidPicture(g, feet)));
        if ground {
            draw_ellipse(feet.x, feet.y, 7.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    if let Some((_, at, lit)) = w.road_lamp() {
        list.push((at.y, Drawable::RoadLamp(at, lit)));
        if ground {
            draw_ellipse(at.x, at.y - 1.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    for (who, at) in w.folk_here() {
        list.push((at.y + 6.0, Drawable::Folk(who, at)));
        if ground {
            draw_ellipse(at.x, at.y + 6.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
        }
    }
    for (i, n) in w.neighbors.iter().enumerate() {
        let big = n.who == world::Who::Bori;
        if n.who == world::Who::Momo {
            // 모모는 빈 자리 그루터기 위에 앉는다: 그루터기(칸 아래 끝) 뒤에 그린다, 그림자 없이.
            list.push((n.pos.y + 9.0, Drawable::Neighbor(i)));
            continue;
        }
        // 보리(32px 그림)는 발이 그림 맨 아래 줄(pos.y + 7)이고 몸이 발보다 넓다: 발밑 그림자를 발 줄에 크게 두어야
        // 몸 밖으로 보인다(y + 6, 가로 12였을 때는 몸에 거의 다 가려 그림자가 없는 것처럼 보였다).
        let (foot, shadow_y, rx, ry): (f32, f32, f32, f32) = if big {
            (7.0, 7.5, 14.0, 3.0)
        } else {
            (6.0, 6.0, 6.0, 2.5)
        };
        list.push((n.pos.y + foot, Drawable::Neighbor(i)));
        if ground {
            draw_ellipse(n.pos.x, n.pos.y + shadow_y, rx, ry, 0.0, SHADOW_SOFT);
        }
    }
}

/// 마을의 것: 텃밭 흙(바닥)과 자라는 것, 화단 꽃, 지도 표지 자리의 큰 나무·샘·실 고리·부탁의 흔적·꾸미기.
/// 마을 물건을 더하면 여기와 `Drawable`·`draw_one`을 연다.
fn collect_village(
    art: &Art,
    w: &World,
    v: &crate::village::State,
    ground: bool,
    list: &mut Vec<(f32, Drawable)>,
) {
    // 텃밭(0304 G1): 흙은 바닥(먼저), 자라는 것은 앞뒤를 가린다. 옮겨 심은 꽃은 정한 자리에 수만큼.
    for (k, at) in w.garden_plots().into_iter().enumerate() {
        if ground {
            let sown = matches!(
                v.plots.get(k),
                Some(crate::garden::Plot::Growing { age: 0, .. })
            );
            draw_plot_soil(art.hub.as_ref(), at, sown);
        }
        if let Some(&p) = v.plots.get(k) {
            if p != crate::garden::Plot::Empty {
                list.push((at.y + 4.0, Drawable::Crop(p, at)));
            }
        }
    }
    for (k, (&(cx, cy), bloom)) in crate::garden::FLOWER_SPOTS.iter().zip(v.blooms).enumerate() {
        if let Some(b) = bloom {
            let at = crate::map::cell_center(cx as usize, cy as usize);
            list.push((at.y + 4.0, Drawable::Flower(b, k, at)));
        }
    }
    if v.oak {
        let (cx, cy) = crate::garden::OAK_SPOT;
        let feet = crate::map::cell_center(cx as usize, cy as usize) + vec2(0.0, 6.0);
        list.push((feet.y, Drawable::Sapling(feet)));
    }
    for (c, at) in &w.adv.marks {
        match c {
            'Y' => {
                list.push((at.y + 8.0, Drawable::Tree(*at, v.growth)));
                if v.traces[crate::quests::DOTO] {
                    let t = *at + TRACE_OFFSET[crate::quests::DOTO];
                    list.push((t.y + 3.0, Drawable::Trace(crate::quests::DOTO, t)));
                }
                // 깨울 재주가 있으면 밑동이 빛난다(그림자처럼 먼저, 0061).
                if v.tree_ready && ground {
                    draw_tree_glow(*at + vec2(0.0, 14.0), w.time);
                }
            }
            // 물웅덩이는 바닥: 맨 먼저. 무무를 풀어 주면(0275 P5) 다시 솟는 샘 — 누구로 걸어도 보인다.
            'W' if ground && v.spring => draw_village_spring(art.hub.as_ref(), *at, w.time),
            'W' if ground && w.character == crate::equipment::Character::Mole => {
                draw_puddle(art.hub.as_ref(), *at, w.time)
            }
            'X' if v.halmae => list.push((at.y + 6.0, Drawable::DreamLoop(*at))),
            // 들어준 부탁의 흔적(0273 B): 그 이웃 자리 곁(이웃이 없어도 — 플레이어가 그 이웃이어도 흔적은 남는다).
            // 모모의 방울(0354): 모모 자리 왼쪽 막대에. 흔적과 같은 자리 'M'이라 먼저 따로.
            'M' if v.chime => {
                let ch = *at + CHIME_OFFSET;
                list.push((ch.y, Drawable::Chime(ch)));
                if v.traces[trace_of('M')] {
                    let at2 = *at + TRACE_OFFSET[trace_of('M')];
                    list.push((at2.y + 3.0, Drawable::Trace(trace_of('M'), at2)));
                }
            }
            'K' | 'b' | 'M' | 'n' | 'g' | 'j' if v.traces[trace_of(*c)] => {
                let i = trace_of(*c);
                let at = *at + TRACE_OFFSET[i];
                list.push((at.y + 3.0, Drawable::Trace(i, at)));
            }
            c if crate::village::slot_decor(*c).is_some() => {
                let i = crate::village::slot_decor(*c).unwrap_or(0);
                if v.decor.get(i).copied().unwrap_or(false) {
                    list.push((at.y + 6.0, Drawable::Decor(i, *at)));
                }
            }
            _ => {}
        }
    }
}

/// 적: 발 줄과 발밑 그림자(땅속이면 둔덕만).
fn collect_enemies(w: &World, alpha: f32, ground: bool, list: &mut Vec<(f32, Drawable)>) {
    for (i, e) in w.enemies.iter().enumerate() {
        let ep = lerp(e.prev_pos, e.pos, alpha);
        // 참나무 가지에 앉은 토리(0424)는 가지 아래 땅의 깊이로 — 참나무 그림 앞에 보인다. 발밑 그림자는 없다(가지 위).
        let perched = e.kind == crate::enemy::Kind::Jay && e.spent;
        if perched {
            if ground {
                list.push((ep.y + e.radius() + t::TORI_TALK_BELOW, Drawable::Enemy(i)));
            }
            continue;
        }
        // 나는 몸(어치 0423)은 안 맞아도 땅속이 아니다 — 서 있는 것들과 같이 정렬한다.
        if !e.hittable() && !e.flying() {
            // 땅속: 그림자 없이 둔덕만.
            if ground {
                list.push((ep.y + e.radius(), Drawable::Enemy(i)));
            }
            continue;
        }
        list.push((ep.y + e.radius(), Drawable::Enemy(i)));
        if !ground {
            continue;
        }
        draw_ellipse(
            ep.x,
            ep.y + e.radius(),
            e.radius() + 1.0,
            2.5,
            0.0,
            SHADOW_SOFT,
        );
    }
}

/// 바닥에 바로 그리는 것(세워 그리는 것들보다 먼저): 묻힌 도토리·덤불·구름·가시·그물·물살·웅덩이. 그림자 패스에는 없다.
fn draw_ground_hazards(w: &World, alpha: f32, ground: bool) {
    // 물살·웅덩이가 먼저 — 그 위에 떠내려가는 배(0366: 배의 몸이 흐르는 물 아래로 비치지 않게), 그 위에 바닥의 것들.
    let baked = w.room.grid.is_some();
    for (c, d) in w.room.streams.iter().filter(|_| ground) {
        let has = |p: Vec2| {
            w.room
                .streams
                .iter()
                .any(|(q, _)| q.distance_squared(p) < 1.0)
        };
        // 굽은 곳(다음 칸이 옆으로 한 칸 비껴 이어짐)도 이어진 것으로 — 끝이 아니다.
        let perp = vec2(d.y.abs(), d.x.abs()) * 16.0;
        let end = |p: Vec2| {
            // 못(0367)의 물살은 둘레의 깊은 물로 이어진다 — 벽 거품을 두르지 않는다.
            if has(p)
                || has(p + perp)
                || has(p - perp)
                || w.pond.as_ref().is_some_and(|pd| pd.sails(p))
            {
                StreamEnd::Open
            } else if w.room.is_solid(p, 1.0) {
                StreamEnd::Wall
            } else {
                StreamEnd::Floor
            }
        };
        draw_stream(
            *c,
            *d,
            w.time,
            end(*c - *d * 16.0),
            end(*c + *d * 16.0),
            baked,
        );
    }
    // 고인 웅덩이(0275): 물결 없이 반짝임만.
    for c in w.room.pools.iter().filter(|_| ground) {
        draw_pool_glint(*c, w.time, baked);
    }
    // 수위(0370): 찬 물 묶음은 굽기의 자갈 위에 물 양만큼 겹쳐 그린다.
    if ground {
        super::wild::draw_basins(w);
        // 숨은 길의 물구멍(0453): 굴 끝방 · 물가 숲 웅덩이 곁 — 다시 흐르는 개울 물 위에(QA 0459, 물 밑에 가렸다).
        super::wild::draw_burrow_holes(w);
        // 숨은 길 가지(0460): 가지 층의 끝 · 언덕의 잎 더미.
        super::canopy::draw_branch_ends(w);
        super::vines::draw_vine_ground(w);
        super::vines::draw_wall_gap(w);
        super::vines::draw_trail(w);
        super::vines::draw_survey(w);
        super::vines::draw_sun_beds(w);
        super::vines::draw_cellar_tags(w);
        super::jay::draw_grove_ground(w);
        super::jay::draw_buried_acorn(w);
        super::wild::draw_lodge_ground(w);
        // 다시 걷기(0465): 지나온 곳의 새 길 — 정원 도랑 덩굴 위에.
        super::rewalk::draw_new_path(w);
    }
    if ground && w.adv.place == crate::adventure::Place::Wild {
        super::wild::draw_drift_deck(w);
        super::wild::draw_pilot_boat(w, alpha);
        super::canopy::draw_canopy_ground(w);
        super::ridge::draw_ridge_ground(w);
        super::warden::draw_warden_ground(w);
    }
    // 묻힌 도토리는 바닥에(세워 그리는 것들보다 먼저).
    for m in w.hazards.mines.iter().filter(|_| ground) {
        draw_mine(m, w.time);
    }
    for b in w.toss.buried.iter().filter(|_| ground) {
        draw_buried(b, w.time);
    }
    for p in w.toss.patches.iter().filter(|_| ground) {
        draw_thorn_patch(p, w.time);
    }
    for c in w.hazards.clouds.iter().filter(|_| ground) {
        draw_cloud(c, w.time);
    }
    for c in w.hazards.pollen.iter().filter(|_| ground) {
        draw_pollen_cloud(c, w.time);
    }
    let pp = lerp(w.player.prev_pos, w.player.pos, alpha);
    for c in w.room.thorns.iter().filter(|_| ground) {
        let near = 1.0 - ((*c - pp).length() - 14.0).clamp(0.0, 30.0) / 30.0;
        draw_thorn(*c, w.time, near);
    }
    // 민달팽이의 자국(0422): 그물처럼 바닥에.
    for sl in w.hazards.slime.iter().filter(|_| ground) {
        super::vines::draw_slime(sl);
    }
    // 끈끈이 덧신의 자국(0463): 민달팽이 자국과 같은 그림을 셋 모아 — 적이 느려지는 것이 같은 끈끈이로 읽힌다.
    for g in w.toss.goo.iter().filter(|_| ground) {
        super::vines::draw_goo(g);
    }
    for c in w.room.webs.iter().filter(|_| ground) {
        let near = 1.0 - ((*c - pp).length() - 14.0).clamp(0.0, 30.0) / 30.0;
        draw_web(*c, w.time, near);
    }
    // 물살(0275): 물 바닥은 지형에 구워 있고, 여기서는 움직이는 물결·반짝임과 물줄기 끝만.
}

/// 날아가는 것: 적의 탄·던진 도토리(바닥 패스만).
fn collect_shots(w: &World, alpha: f32, ground: bool, list: &mut Vec<(f32, Drawable)>) {
    for (i, p) in w.projectiles.iter().enumerate().filter(|_| ground) {
        let q = lerp(p.prev_pos, p.pos, alpha);
        list.push((q.y + 3.0, Drawable::Projectile(i)));
        draw_ellipse(q.x, q.y + 6.0, 2.5, 1.2, 0.0, SHADOW_SOFT);
    }
    for (i, s) in w.toss.shots.iter().enumerate().filter(|_| ground) {
        let q = lerp(s.prev, s.pos, alpha);
        list.push((q.y + 3.0, Drawable::Shot(i)));
        draw_ellipse(q.x, q.y + 6.0, s.radius * 0.8, 1.2, 0.0, SHADOW_SOFT);
    }
}

/// 정렬 그리기 한 개(땅 위 그림, 해 그림자 패스에서는 눕힌 행렬 안에서).
fn draw_one(art: &Art, w: &World, alpha: f32, d: Drawable) {
    match d {
        Drawable::Pillar(i) => {
            let p = w.room.props[i];
            let r = p.rect;
            match p.kind {
                // 들판의 나무(T): 팩이 있으면 흔들리는 둥근 나무. 충돌은 밑동 한 칸 그대로.
                PropKind::Stump
                    if w.biome == crate::biome::Biome::Meadow && art.sunny.is_some() =>
                {
                    if let Some(sunny) = &art.sunny {
                        let (tw, th) = art::SUNNY_TREE;
                        let f = ((w.time * 3.0 + r.x * 0.07) as u32 % 4) as f32;
                        draw_texture_ex(
                            &sunny.tree,
                            (r.center().x - tw / 2.0).round(),
                            (r.bottom() - th + 3.0).round(),
                            WHITE,
                            DrawTextureParams {
                                source: Some(Rect::new(f * tw, 0.0, tw, th)),
                                ..Default::default()
                            },
                        );
                    }
                }
                // 바람 너머(오르막·고개)의 바위 칸은 받은 바람막이 돌(0486) — 자리 해시로 좌우를 뒤집는다.
                PropKind::Rock
                    if w.adv.place == crate::adventure::Place::Wild
                        && crate::wild::is_ridge(w.adv.region)
                        && art.beyond.is_some() =>
                {
                    let foot = vec2(r.center().x, r.bottom() + 2.0);
                    draw_ellipse(foot.x, foot.y - 1.0, 9.0, 2.5, 0.0, SHADOW_SOFT);
                    let flip = (r.x as usize / 16 * 7 + r.y as usize / 16 * 3) % 2 == 1;
                    art::draw_beyond_art(art::BEYOND_ROCK, foot, flip, w.biome.wall_tint());
                }
                // 새 그림(0224 A)이 있으면 그루터기·바위는 그것(마을 들판의 나무는 위에서 팩 나무).
                PropKind::Stump | PropKind::Rock if art.hub.is_some() => {
                    if let Some(hub) = &art.hub {
                        let (frame, rx) = if p.kind == PropKind::Stump {
                            (art::HUB_STUMP, 9.0)
                        } else {
                            (art::HUB_BOULDER, 10.0)
                        };
                        let foot = vec2(r.center().x, r.bottom() + 2.0);
                        draw_ellipse(foot.x, foot.y - 1.0, rx, 2.5, 0.0, SHADOW_SOFT);
                        art::draw_hub(hub, frame, foot, w.biome.wall_tint());
                    }
                }
                // 팩이 있으면 그루터기·바위도 Sunnyside(0066). 바위는 자리 해시로 셋 중 하나.
                PropKind::Stump | PropKind::Rock if art.sunny.is_some() => {
                    if let Some(sunny) = &art.sunny {
                        let pick = (r.x as usize / 16 * 7 + r.y as usize / 16 * 3) % 3;
                        let spr = if p.kind == PropKind::Stump {
                            crate::sunny::STUMPS[pick % 2]
                        } else {
                            crate::sunny::BOULDERS[pick]
                        };
                        let foot = vec2(r.center().x, r.bottom() + 2.0);
                        draw_ellipse(
                            foot.x,
                            foot.y - 1.0,
                            spr.2 as f32 * 0.42,
                            2.5,
                            0.0,
                            SHADOW_SOFT,
                        );
                        crate::sunny::draw_at_foot(&sunny.sheet, spr, foot, w.biome.wall_tint());
                    }
                }
                PropKind::Stump | PropKind::Rock => {
                    let col = if p.kind == PropKind::Stump { 0.0 } else { 16.0 };
                    let src = Rect::new(col, 32.0, 16.0, 32.0);
                    draw_tile(&art.tiles, src, r.x, r.bottom() - 32.0, w.biome.wall_tint());
                }
                PropKind::Chest { opened } => draw_chest(art.props.as_ref(), r, opened, w.time),
                PropKind::Breakable(b) => draw_breakable(art.props.as_ref(), b, r, w.time),
                PropKind::Campfire => match &art.sunny {
                    Some(sunny) => draw_campfire_sunny(sunny, art.hub.as_ref(), r, w.time),
                    None => draw_campfire(r, w.time),
                },
                PropKind::Stall => match (&art.hub, &art.sunny) {
                    (Some(hub), _) => {
                        let foot = vec2(r.center().x.round(), r.bottom().round() + 1.0);
                        draw_ellipse(foot.x, foot.y - 1.0, 18.0, 3.0, 0.0, SHADOW_SOFT);
                        art::draw_hub(hub, art::HUB_STALL, foot, WHITE);
                    }
                    (None, Some(sunny)) => draw_stall_sunny(sunny, r),
                    (None, None) => draw_stall(r),
                },
                PropKind::Seat if art.hub.is_some() => {
                    if let Some(hub) = &art.hub {
                        draw_seat_hub(hub, r, w.story.momo_wins());
                    }
                }
                PropKind::Seat => match &art.sunny {
                    Some(sunny) => draw_seat_sunny(sunny, r, w.story.momo_wins()),
                    None => draw_seat(r, w.story.momo_wins()),
                },
            }
        }
        Drawable::Pickup(i) => draw_pickup(&w.pickups[i], w.time),
        Drawable::Loot(i) => draw_loot(&w.loot[i], alpha, w.time, false),
        Drawable::Player => match w.air_fall {
            // 허공으로 떨어지는 중(0384): 발을 축으로 작아지며 아래로 빠진다.
            Some(t) => {
                let k = (t / t::AIR_FALL_SINK).clamp(0.0, 1.0);
                let foot = lerp(w.player.prev_pos, w.player.pos, alpha) + vec2(0.0, 6.0);
                let s = 1.0 - 0.6 * k * k;
                let m = Mat4::from_translation(vec3(foot.x, foot.y + (14.0 * k * k).round(), 0.0))
                    * Mat4::from_scale(vec3(s, s, 1.0))
                    * Mat4::from_translation(vec3(-foot.x, -foot.y, 0.0));
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.push_model_matrix(m);
                draw_nail(art, &w.player, alpha, w.time);
                gl.quad_gl.pop_model_matrix();
            }
            // 나룻배에 탔다(0496): 앉은 그림으로.
            None if w.aboard && w.pilot.is_some() => {
                super::wild::draw_rider_player(art, w, alpha);
            }
            None => {
                draw_nail(art, &w.player, alpha, w.time);
                // 줄지기 거미의 줄에 묶인 발(0434).
                if w.player.bound > 0.0 && !super::shadow::shadow_pass() {
                    let pp = lerp(w.player.prev_pos, w.player.pos, alpha);
                    super::ridge::draw_bound_feet(pp, w.time);
                }
            }
        },
        Drawable::Enemy(i) => {
            let e = &w.enemies[i];
            draw_enemy(
                Some(art),
                e,
                alpha,
                w.time,
                w.juice.feel.hitstop,
                crate::world::in_pollen(&w.hazards.pollen, e.pos),
            );
        }
        Drawable::Projectile(i) => draw_projectile(&w.projectiles[i], alpha),
        Drawable::Shot(i) => draw_shot(&w.toss.shots[i], alpha),
        Drawable::Npc => {
            if let Some(n) = &w.npc {
                let q = lerp(n.prev_pos, n.pos, alpha);
                let moving = (n.pos - n.prev_pos).length() > 0.05;
                // 2장 들판(`adv.region`)의 포포는 등짐을 졌다(0338) — 1장 튜토리얼의 포포는 그대로.
                // 싸움이 나면 웅크려 숨고 가끔 한 눈으로 엿본다.
                let row = if w.adv.region.is_some() {
                    art::POPO_PACK_ROW
                } else {
                    art::RACCOON_ROW
                };
                let hide = art.critter(
                    if (w.time * 0.4).fract() > 0.75 {
                        art::frame::POPO_PEEK
                    } else {
                        art::frame::POPO_HIDE
                    },
                    art::POPO_PACK_ROW,
                );
                // 읽는 중(0342): 곁에 서면 병의 물로 손을 적시고, 다음엔 쪼그려 만진다(말이 끝날 때까지).
                let read = w.reading.and_then(|r| match r.pose() {
                    crate::wild::ReadPose::Walk => None,
                    crate::wild::ReadPose::Wet => {
                        art.critter(art::frame::POPO_WET, art::POPO_PACK_ROW)
                    }
                    crate::wild::ReadPose::Touch => {
                        art.critter(art::frame::POPO_READ, art::POPO_PACK_ROW)
                    }
                });
                match (hide, read) {
                    // 나룻배에 탔다(0496): 뱃머리 쪽에 앉은 그림.
                    _ if w.aboard
                        && w.pilot.is_some()
                        && super::wild::draw_rider_popo(q, n.face_left) => {}
                    (_, Some(c)) => {
                        let feet = vec2(q.x, (q.y - 9.0).round() + art::CRITTER_FOOT);
                        c.draw(feet, Vec2::ONE, n.face_left, WHITE);
                    }
                    (Some(c), None) if w.trail.hiding => {
                        let feet = vec2(q.x, (q.y - 9.0).round() + art::CRITTER_FOOT);
                        c.draw(feet, Vec2::ONE, n.face_left, WHITE);
                    }
                    _ => draw_critter_at(art, row, q, n.face_left, moving, w.time),
                }
            }
        }
        Drawable::Companion => {
            if let Some(c) = &w.companion {
                crate::render::wild::draw_companion(art, w, c, None, alpha);
            }
        }
        Drawable::Helper => {
            if let Some(h) = &w.helper {
                crate::render::wild::draw_companion(art, w, &h.c, Some(h.height()), alpha);
            }
        }
        Drawable::Board(at) => crate::render::wild::draw_board(
            at,
            w.adv.lore.water_home(),
            std::array::from_fn(|i| w.adv.lore.lamp(i) > 0 || (i == 0 && w.lamp_lit > 0)),
            w.time,
        ),
        Drawable::Oak(at, rings) => super::vines::draw_oak(at, rings),
        Drawable::Sapling(at) => super::vines::draw_sapling(at),
        Drawable::GardenThing(frame, feet) => super::vines::draw_garden_thing(frame, feet),
        Drawable::Shelf(at) => crate::render::wild::draw_shelf(
            at,
            w.time,
            w.bell_here().map(|b| (b, w.time - w.bell_rung)),
            crate::lore::site_of(w.adv.region)
                .is_some_and(|site| crate::lore::acorn_on_shelf(site, &w.adv.lore)),
            crate::lore::site_of(w.adv.region)
                .is_some_and(|site| crate::lore::cord_on_shelf(site, &w.adv.lore)),
            &crate::lore::site_of(w.adv.region)
                .map(|site| crate::lore::smalls_on_shelf(site, &w.adv.lore))
                .unwrap_or_default(),
        ),
        Drawable::BranchHeap(at, paid) => crate::render::wild::draw_branch_heap(at, paid),
        Drawable::Kit(k, at) => crate::render::wild::draw_kit(w, k, at),
        Drawable::Latch(i) => crate::render::wild::draw_latch(w, i),
        Drawable::Stake(at, k) => crate::render::wild::draw_stake(at, k),
        Drawable::Screen(i) => {
            if let Some(v) = &w.vines {
                super::vines::draw_screen(&v.screens[i]);
            }
        }
        Drawable::VineWall(i) => {
            if let Some(v) = &w.vines {
                super::vines::draw_vine_wall(&v.vines[i]);
            }
        }
        Drawable::Snare(i) => {
            if let Some(v) = &w.vines {
                super::vines::draw_snare(&v.snares[i], w.time);
            }
        }
        Drawable::GroveSpot(i) => super::jay::draw_grove_stand(w, i),
        Drawable::StonePillar(at) => crate::render::wild::draw_pillar(w, at),
        Drawable::CanopyThing(frame, feet) => super::canopy::draw_standing_thing(frame, feet),
        Drawable::KidPicture(g, feet) => super::canopy::draw_kid_picture(g, feet),
        Drawable::Traveler(i, feet, stood) => super::ridge::draw_traveler(feet, i, w.time, stood),
        Drawable::Post(c, tied) => super::ridge::draw_post(c.x, c.y, tied),
        // 그림자 패스에는 넣지 않는다(마을의 이웃 등불과 같게 — 빛이 그림자를 드리우면 안 된다).
        Drawable::RoadLamp(at, lit) => {
            if !shadow_pass() {
                match lit {
                    0 => draw_empty_lamp(art.hub.as_ref(), at),
                    n => draw_road_lamp(art.hub.as_ref(), at, w.time, n),
                }
            }
        }
        Drawable::Chime(at) => crate::render::wild::draw_chime(at, w.time),
        Drawable::Folk(who, at) => {
            // 플레이어 쪽을 본다(가까이 오면 돌아본다).
            let left = w.player.pos.x < at.x;
            let row = match who {
                crate::lore::Folk::Rami => art::RAMI_ROW,
                crate::lore::Folk::Momo => art::MOMO_BLOOM_ROW,
                crate::lore::Folk::Bori => {
                    draw_bori_at(art, at, left, false, w.time);
                    return;
                }
                // 황새는 표에 서지 않는다 — 몸은 월드의 주인이 그린다(0352).
                crate::lore::Folk::Dudu => return,
                // 토리도 표에 서지 않는다 — 몸은 참나무 가지의 주인(0424).
                crate::lore::Folk::Tori => return,
                // 빈 역할을 메운 Naïl(0475): 나루에서는 모모의 낚싯대를 빌려 드리운다.
                crate::lore::Folk::Nail => {
                    let rod = w.adv.region == Some(crate::wild::FERRY)
                        && w.character == crate::equipment::Character::Momo;
                    draw_nail_at(art, at, left && !rod, w.time);
                    if rod && !shadow_pass() {
                        crate::render::wild::draw_fishing_rod(at, w.time);
                    }
                    return;
                }
                crate::lore::Folk::Miru => art::MIRU_ROW,
                crate::lore::Folk::Daru => {
                    draw_daru_at(art, at, left, w.time, w.daru_slap);
                    return;
                }
                // 콩이(0371): 나루에선 서 있고, 둑 허리의 마지막 턱에선 몸을 말고 앉아 있다(디딤돌 — 공 칸).
                crate::lore::Folk::Kongi if w.adv.region == Some(crate::wild::DAM) => {
                    // 디딤돌 그림(0382): 곁에 서면 눌린 채 한쪽 눈을 뜬다(밟고 오를 참).
                    let on = w.player.pos.distance(at) < t::KONGI_STEP_NEAR;
                    let frame = if on {
                        art::WATER2_STEP_ON
                    } else {
                        art::WATER2_STEP
                    };
                    if art::draw_water2_art(frame, at + vec2(0.0, 5.0), left, 0) {
                        return;
                    }
                    if let Some(c) = art.critter(art::frame::BALL, art::KONGI_BACK_ROW) {
                        let feet = vec2(at.x, (at.y - 9.0).round() + art::CRITTER_FOOT);
                        c.draw(feet, Vec2::ONE, left, WHITE);
                    }
                    return;
                }
                crate::lore::Folk::Kongi => art::KONGI_BACK_ROW,
                // 하미(C-1, 0384): 받은 그림 `hami.png`(M6). 시트가 없을 때만 코드로 그린 대역.
                crate::lore::Folk::Hami
                    if art.critter(art::frame::IDLE, art::HAMI_ROW).is_some() =>
                {
                    // 밑동(C-1)에서는 넘어진 바구니 곁에서 한숨 — 귀와 꼬리가 처진 칸.
                    if w.adv.region == Some(crate::wild::CANOPY_ROOT) {
                        if let Some(c) = art.critter(art::frame::HAMI_SIGH, art::HAMI_ROW) {
                            let feet = vec2(at.x, (at.y - 9.0).round() + art::CRITTER_FOOT);
                            c.draw(feet, Vec2::ONE, left, WHITE);
                            return;
                        }
                    }
                    art::HAMI_ROW
                }
                crate::lore::Folk::Hami => {
                    // 그림자 패스에도 그린다(몸 모양이 그림자가 된다 — 그림자 없는 자리는 없다, 0312).
                    super::canopy::draw_hami_at(at, left, w.time);
                    return;
                }
                // 윗마을 사람(C-2, 0406): 받은 그림 `upper_*.png`(M7 묶음). 시트가 없을 때만 코드로 그린 대역.
                crate::lore::Folk::Upper(k)
                    if art
                        .critter(art::frame::IDLE, art::UPPER_ROWS[(k as usize).min(3)])
                        .is_some() =>
                {
                    art::UPPER_ROWS[(k as usize).min(3)]
                }
                crate::lore::Folk::Upper(k) => {
                    super::canopy::draw_upper_at(k, at, left, w.time);
                    return;
                }
                // 수달 아이(0448): 받은 그림 `otter_kid.png`(0488) — 목걸이를 돌려받기 전엔 걱정하는 서기, 뒤엔 목걸이를 든 칸.
                // 시트가 없을 때만 코드로 그린 대역.
                crate::lore::Folk::OtterKid
                    if art.critter(art::frame::IDLE, art::OTTER_KID_ROW).is_some() =>
                {
                    if w.adv.lore.shell() >= 3 {
                        let frame = art::frame::OTTER_KID_NECKLACE + ((w.time * 2.0) as u32) % 2;
                        if let Some(c) = art.critter(frame, art::OTTER_KID_ROW) {
                            let feet = vec2(at.x, (at.y - 9.0).round() + art::CRITTER_FOOT);
                            c.draw(feet, Vec2::ONE, left, WHITE);
                            return;
                        }
                    }
                    art::OTTER_KID_ROW
                }
                crate::lore::Folk::OtterKid => {
                    super::canopy::draw_otter_kid_at(at, left, w.time);
                    return;
                }
                crate::lore::Folk::Susu => art::SUSU_ROW,
                // 도토(C-3): 돌아온 모습 줄.
                crate::lore::Folk::Doto => art::DOTO_ROW + 1,
                // 승강대 곁의 까치 내외(풀린 뒤, 0413): 받은 시트의 숨 쉬는 칸.
                crate::lore::Folk::Mari => art::MARI_ROW,
                crate::lore::Folk::Mori => art::MORI_ROW,
            };
            // 물가 숲의 모모(W-1): 마른 바닥 쪽(동쪽)을 보고 낚싯대를 드리운다 — 물이 없어도.
            let fishing = who == crate::lore::Folk::Momo
                && crate::lore::site_of(w.adv.region) == Some(crate::atlas::WATER);
            draw_critter_at(art, row, at, left && !fishing, false, w.time);
            if fishing && !shadow_pass() {
                crate::render::wild::draw_fishing_rod(at, w.time);
            }
        }
        Drawable::Neighbor(i) => {
            let n = &w.neighbors[i];
            let left = (w.player.pos.x < n.pos.x) != n.face_left;
            // 이웃 등불(0304): 등불을 건넨 이웃 곁, 뒤쪽(먼저 그린다). 유리 속 반딧불은 들은 이야기 수만큼. 그림자 패스에는 넣지 않는다.
            let lamp = crate::lanterns::ALL
                .iter()
                .position(|l| l.who == n.who)
                .and_then(|k| w.adv.village.map(|v| v.lamps[k]))
                .unwrap_or(0);
            if lamp > 0 && !shadow_pass() {
                draw_neighbor_lamp(art.hub.as_ref(), n.pos + LAMP_OFFSET, w.time, lamp);
            }
            // 몸은 `draw_neighbor_body` 하나(수첩·등불 아이콘과 같이 쓴다, 0307 R44). 마을에서만 하는 연출은 여기에:
            // 모모는 그루터기 위에 앉고, 토끼풀 곁에는 아기 둘.
            let awake = w.adv.village.is_some_and(|v| v.halmae_awake);
            let at = match n.who {
                world::Who::Momo => n.pos - vec2(0.0, 7.0),
                _ => n.pos,
            };
            draw_neighbor_body(art, n.who, at, left, awake, w.time);
            if n.who == world::Who::Clover {
                // 토끼풀 + 아기 둘(0165): 어미 곁에서 아기들이 번갈아 깡충.
                for (k, off) in [vec2(-13.0, 5.0), vec2(12.0, 7.0)].into_iter().enumerate() {
                    let hop = ((w.time * 2.0 + k as f32 * 1.7).sin() * 2.0)
                        .max(0.0)
                        .round();
                    draw_critter_at(
                        art,
                        art::BABY_ROW,
                        n.pos + off - vec2(0.0, hop),
                        k == 0,
                        false,
                        w.time,
                    );
                }
            }
        }
        Drawable::Tree(at, growth) => {
            // 새 그림(0238)이 있으면 그것, 없으면 예전 그리기(팩 잎 · 코드 줄기).
            match (art.tree.as_ref(), art.sunny.as_ref()) {
                (Some(tex), _) => {
                    let b = at + vec2(0.0, 8.0);
                    // 밑동이 땅에 붙어 보이게(사장 2026-10-29 "밑부분이 어울리지 않는다"): 뿌리 아래 넓은 그늘,
                    // 그리고 뿌리 끝을 덮는 풀 몇 포기(풀밭과 같은 초록).
                    if !shadow_pass() {
                        draw_ellipse(b.x, b.y + 11.0, 56.0, 9.0, 0.0, SHADOW_SOFT);
                        draw_ellipse(b.x, b.y + 9.0, 34.0, 6.0, 0.0, SHADOW_SOFT);
                    }
                    art::draw_tree(tex, growth, b);
                    if !shadow_pass() {
                        draw_root_grass(b);
                    }
                }
                (None, Some(sunny)) if growth > 0 => {
                    draw_great_tree_sunny(sunny, at, growth, w.time)
                }
                _ => draw_great_tree(at, growth, w.time),
            }
            if w.adv.village.is_some_and(|v| v.tree_ready) && !shadow_pass() {
                draw_tree_motes(at + vec2(0.0, 14.0), w.time);
            }
        }
        Drawable::Decor(i, at) => {
            draw_decor_art(Some(art), i, at, w.time);
            // 돌 우물 위의 반딧불: 맡긴 빛의 단계만큼(0269 2.9 A). 그림자 패스에는 넣지 않는다.
            if i == crate::village::EXTRA_FIRST && !shadow_pass() {
                draw_well_fireflies(at, w.time, w.adv.village.map_or(0, |v| v.glow));
            }
        }
        Drawable::DreamLoop(at) => draw_dream_loop(art.hub.as_ref(), at, w.time),
        Drawable::Trace(i, at) => draw_quest_trace(art.hub.as_ref(), i, at, w.time),
        Drawable::Crop(p, at) => draw_crop(
            art.hub.as_ref(),
            art.sunny.as_ref(),
            art.plants.as_ref(),
            p,
            at,
            w.time,
        ),
        Drawable::Flower(b, k, at) => {
            draw_garden_flower(art.sunny.as_ref(), art.plants.as_ref(), b, k, at, w.time)
        }
        Drawable::Lamp(p) => {
            crate::art::draw_den_art(
                crate::art::DEN_LAMP,
                vec2(p.x.round(), p.y.round() + 3.0),
                WHITE,
            );
        }
        Drawable::Grass(cx, cy, row) => super::wild::draw_grass_row(w, cx, cy, row),
        Drawable::Reed(cx, cy, row) => super::wild::draw_reed_row(w, cx, cy, row),
        Drawable::BoatFront(at) => super::wild::draw_boat_front(w, at),
        Drawable::EdgeTree(foot, inner, flip) => {
            if let Some(sunny) = &art.sunny {
                let (tw, th) = art::SUNNY_TREE;
                let f = ((w.time * 3.0 + foot.x * 0.07 + foot.y * 0.05) as u32 % 4) as f32;
                let tint = if inner {
                    Color::new(0.86, 0.88, 0.86, 1.0)
                } else {
                    WHITE
                };
                draw_texture_ex(
                    &sunny.tree,
                    (foot.x - tw / 2.0).round(),
                    (foot.y - th + 3.0).round(),
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(f * tw, 0.0, tw, th)),
                        flip_x: flip,
                        ..Default::default()
                    },
                );
            }
        }
    }
}

/// 부탁 흔적이 붙는 지도 기호 → 부탁 번호(큰 나무 'Y'의 깍정이는 따로).
fn trace_of(c: char) -> usize {
    match c {
        'K' => crate::quests::POPO,
        'b' => crate::quests::BORI,
        'n' => crate::quests::SUSU,
        'g' => crate::quests::KONGI,
        'j' => crate::quests::CLOVER,
        _ => crate::quests::MOMO,
    }
}

/// 흔적 자리: 기호에서 얼마나 떨어져 있나(포포 왼쪽 아래 — 좌판과 사이 · 보리 오른쪽 · 모모 자리 오른쪽 · 큰 나무 밑동 오른쪽).
/// 수수는 마을에 살지 않아 모닥불 곁(Naïl 자리 'n'에서 모닥불 왼쪽 아래), 콩이는 바위 곁, 토끼풀은 가족 자리 오른쪽.
/// 이웃 등불 자리(이웃 발에서): 오른쪽 뒤. 21px는 몸과 겹쳤다(사장 2026-11-27 "너무 캐릭터 가까이").
const LAMP_OFFSET: Vec2 = vec2(27.0, 1.0);

/// 모모의 방울 막대(0354): 모모 자리('M')에서 왼쪽 — 흔적(오른쪽 꽃밭)과 몸을 피한다.
const CHIME_OFFSET: Vec2 = vec2(-20.0, 4.0);

const TRACE_OFFSET: [Vec2; 7] = [
    vec2(-15.0, 15.0),
    vec2(26.0, 9.0),
    vec2(18.0, 7.0),
    vec2(17.0, 24.0),
    crate::village::SUSU_SEAT,
    vec2(25.0, 8.0),
    vec2(2.0, 16.0),
];

/// 이웃 한 명의 몸(0307 R44): 마을에 선 모습. 마을의 정렬 그리기와 마을 창·앨범의 이웃 아이콘이 같이 쓴다 —
/// 이웃의 그림을 바꾸면 여기 한 곳. `awake`는 할매가 눈을 떴나(참 엔딩 뒤, 0270).
pub(super) fn draw_neighbor_body(
    art: &Art,
    who: world::Who,
    pos: Vec2,
    left: bool,
    awake: bool,
    time: f32,
) {
    match who {
        world::Who::Popo => draw_critter_at(art, art::RACCOON_ROW, pos, left, false, time),
        world::Who::Bori => draw_bori_at(art, pos, left, false, time),
        world::Who::Halmae => draw_halmae_at(art, pos, time, awake),
        world::Who::Momo => draw_critter_at(art, art::MOMO_BLOOM_ROW, pos, left, false, time),
        world::Who::Doto => draw_critter_at(art, art::DOTO_BACK_ROW, pos, left, false, time),
        world::Who::Susu => draw_critter_at(art, art::SUSU_ROW, pos, left, false, time),
        world::Who::Kongi => draw_critter_at(art, art::KONGI_BACK_ROW, pos, left, false, time),
        world::Who::Nail => draw_nail_at(art, pos, left, time),
        world::Who::Clover => draw_critter_at(art, art::CLOVER_BACK_ROW, pos, left, false, time),
    }
}

/// 2장 사람의 몸 하나(앨범의 등불 칸, 0472 — `road_lamps::ALL` 번호): 들판에 선 그 모습. 주인 둘은 주저앉은 몸 그대로.
pub(super) fn draw_road_person(art: &Art, i: usize, pos: Vec2, time: f32) {
    use crate::road_lamps as rl;
    let calm = |kind| {
        let mut e = crate::enemy::Enemy::new(kind, pos);
        e.spent = true;
        e.seated = true;
        e
    };
    match i {
        rl::RAMI => draw_critter_at(art, art::RAMI_ROW, pos, false, false, time),
        rl::MIRU => draw_critter_at(art, art::MIRU_ROW, pos, false, false, time),
        rl::HAMI => draw_critter_at(art, art::HAMI_ROW, pos, false, false, time),
        rl::TORI => super::jay::draw_jay(Some(art), &calm(crate::enemy::Kind::Jay), pos, time),
        _ => super::warden::draw_warden(Some(art), &calm(crate::enemy::Kind::Warden), pos, time),
    }
}

/// 정렬 그리기 한 개의 발 x(그림자 패스가 모닥불까지 거리를 잴 때).
pub(super) fn drawable_x(w: &World, alpha: f32, d: &Drawable) -> f32 {
    match *d {
        Drawable::Pillar(i) => w.room.props[i].rect.center().x,
        Drawable::Pickup(i) => w.pickups[i].pos.x,
        Drawable::Loot(i) => lerp(w.loot[i].prev_pos, w.loot[i].pos, alpha).x,
        Drawable::Player => lerp(w.player.prev_pos, w.player.pos, alpha).x,
        Drawable::Enemy(i) => lerp(w.enemies[i].prev_pos, w.enemies[i].pos, alpha).x,
        Drawable::Projectile(i) => lerp(w.projectiles[i].prev_pos, w.projectiles[i].pos, alpha).x,
        Drawable::Shot(i) => lerp(w.toss.shots[i].prev, w.toss.shots[i].pos, alpha).x,
        Drawable::Npc => w
            .npc
            .as_ref()
            .map_or(0.0, |n| lerp(n.prev_pos, n.pos, alpha).x),
        Drawable::Companion => w
            .companion
            .as_ref()
            .map_or(0.0, |c| lerp(c.prev_pos, c.pos, alpha).x),
        Drawable::Helper => w
            .helper
            .as_ref()
            .map_or(0.0, |h| lerp(h.c.prev_pos, h.c.pos, alpha).x),
        Drawable::Neighbor(i) => w.neighbors[i].pos.x,
        Drawable::Tree(at, _)
        | Drawable::Decor(_, at)
        | Drawable::DreamLoop(at)
        | Drawable::Trace(_, at)
        | Drawable::Crop(_, at)
        | Drawable::Flower(_, _, at) => at.x,
        Drawable::Lamp(at)
        | Drawable::Folk(_, at)
        | Drawable::Board(at)
        | Drawable::Shelf(at)
        | Drawable::Oak(at, _)
        | Drawable::Sapling(at)
        | Drawable::GardenThing(_, at)
        | Drawable::BranchHeap(at, _)
        | Drawable::Kit(_, at)
        | Drawable::Stake(at, _)
        | Drawable::StonePillar(at)
        | Drawable::CanopyThing(_, at)
        | Drawable::KidPicture(_, at)
        | Drawable::Traveler(_, at, _)
        | Drawable::Post(at, _)
        | Drawable::RoadLamp(at, _)
        | Drawable::Chime(at)
        | Drawable::EdgeTree(at, ..)
        | Drawable::BoatFront(at) => at.x,
        Drawable::Grass(cx, _, _) | Drawable::Reed(cx, _, _) => cx as f32 * 16.0 + 8.0,
        Drawable::Latch(i) => w.sluices.as_ref().map_or(0.0, |s| s.latches[i].at.x),
        Drawable::Screen(i) => w.vines.as_ref().map_or(0.0, |v| v.screens[i].at.x),
        Drawable::VineWall(i) => w.vines.as_ref().map_or(0.0, |v| v.vines[i].at.x),
        Drawable::Snare(i) => w.vines.as_ref().map_or(0.0, |v| v.snares[i].at.x),
        Drawable::GroveSpot(i) => w.grove.as_ref().map_or(0.0, |g| g.spots[i].at.x),
    }
}

/// 큰 나무 뿌리 끝을 덮는 풀 포기: 뿌리가 풀밭 위에 얹힌 것이 아니라 땅에서 솟은 것처럼.
/// 같은 간격으로 늘어서면 심은 것 같다(사장, 2026-10-29): 뿌리 끝 몇 곳에 덩어리로 모으고, 크기·높이·간격을 다 다르게.
fn draw_root_grass(b: Vec2) {
    let dark = Color::from_rgba(82, 138, 72, 255);
    let mid = Color::from_rgba(96, 156, 80, 255);
    let light = Color::from_rgba(123, 207, 92, 255);
    // (dx, dy, 잎 높이들(왼쪽부터), 왼쪽으로 기울기). 덩어리 셋 + 외톨이 잎 몇.
    let tufts: [(f32, f32, &[f32], bool); 11] = [
        (-55.0, 9.0, &[2.0, 3.0], true),
        (-49.0, 12.0, &[3.0, 5.0, 4.0, 2.0], true),
        (-44.0, 14.0, &[2.0, 3.0], false),
        (-27.0, 16.0, &[2.0], false),
        (-15.0, 15.0, &[3.0, 4.0, 2.0], true),
        (-11.0, 17.0, &[2.0, 3.0], false),
        (6.0, 16.0, &[2.0], true),
        (21.0, 15.0, &[4.0, 6.0, 3.0, 4.0, 2.0], false),
        (27.0, 16.0, &[2.0, 3.0], false),
        (45.0, 13.0, &[3.0, 2.0], false),
        (54.0, 10.0, &[2.0, 4.0, 3.0], false),
    ];
    for (dx, dy, blades, lean_left) in tufts {
        let (x, y) = ((b.x + dx).round(), (b.y + dy).round());
        let n = blades.len() as f32;
        for (k, &h) in blades.iter().enumerate() {
            let bx = x + k as f32 - (n / 2.0).floor();
            // 바깥 잎은 짙게(그늘), 가운데 큰 잎은 밝게.
            let c = if h >= 4.0 {
                light
            } else if k == 0 || k + 1 == blades.len() {
                dark
            } else {
                mid
            };
            draw_rectangle(bx, y - h, 1.0, h, c);
            // 긴 잎 끝은 한 점 옆으로 휜다.
            if h >= 4.0 {
                let tip = if lean_left { -1.0 } else { 1.0 };
                draw_rectangle(bx + tip, y - h - 1.0, 1.0, 1.0, c);
            }
        }
    }
}

/// 들어준 부탁의 흔적(0273 B). 0 샘 그릇(물이 반짝), 1 갈대 피리(가끔 음표가 오른다), 2 꽃밭(분홍·흰 꽃 넷), 3 큰 깍정이,
/// 4 풀 방석, 5 버섯 등(빛), 6 솜털 잠자리. 마을 수첩 그림도 이것(`pub(super)`).
pub(super) fn draw_quest_trace(hub: Option<&Texture2D>, i: usize, at: Vec2, time: f32) {
    let (x, y) = (at.x.round(), at.y.round());
    let px = |dx: f32, dy: f32, w: f32, h: f32, c: Color| draw_rectangle(x + dx, y + dy, w, h, c);
    let dark = Color::new(0.22, 0.15, 0.13, 1.0);
    // 흔적의 그림은 `hub.png`(시트 E, 사장 2026-11-27 — 코드로 찍은 그림이 "성의 없다"). 움직이는 것만 코드가 얹는다:
    // 물 위 반짝임, 오르는 음표, 버섯 등의 빛. 그림이 없는 빌드는 아래 코드 그림.
    let frame = match i {
        0 => Some((art::HUB_BOWL, 8.0)),
        1 => Some((art::HUB_PIPE, 13.0)),
        2 => Some((art::HUB_FLOWERS, 10.0)),
        3 => Some((art::HUB_CAP, 7.0)),
        4 => Some((art::HUB_CUSHION, 8.0)),
        5 => Some((art::HUB_SHROOM, 6.0)),
        6 => Some((art::HUB_NEST, 9.0)),
        _ => None,
    };
    if let (Some(hub), Some((frame, half))) = (hub, frame) {
        let foot = vec2(x, y + 4.0);
        if !shadow_pass() {
            draw_ellipse(foot.x, foot.y - 1.0, half, 2.0, 0.0, SHADOW_SOFT);
            if i == 5 {
                let a = 0.12 + 0.08 * (time * 1.7).sin().abs();
                let c = foot + art::HUB_SHROOM_CAP;
                draw_circle(c.x, c.y, 10.0, Color::new(0.55, 0.85, 1.0, a));
            }
        }
        art::draw_hub(hub, frame, foot, WHITE);
        if shadow_pass() {
            return;
        }
        if i == 0 {
            if (time * 1.3).sin() > 0.4 {
                px(-2.0, -4.0, 2.0, 1.0, Color::new(0.90, 0.97, 1.0, 1.0));
            }
        } else if i == 1 {
            let t = (time * crate::tuning::PIPE_RATE).fract();
            if t < 0.45 {
                let k = t / 0.45;
                let (nx, ny) = (x + 8.0 + (k * 6.0).sin() * 2.0, y - 14.0 - k * 12.0);
                let c = Color::new(0.96, 0.92, 0.80, 1.0 - k);
                draw_rectangle(nx.round(), ny.round(), 2.0, 2.0, c);
                draw_rectangle(nx.round() + 1.0, ny.round() - 4.0, 1.0, 4.0, c);
                draw_rectangle(nx.round() + 2.0, ny.round() - 4.0, 1.0, 1.0, c);
            }
        }
        return;
    }
    if !shadow_pass() {
        draw_ellipse(x, y + 3.0, 6.0, 2.0, 0.0, SHADOW_SOFT);
    }
    match i {
        0 => {
            // 돌 그릇에 담긴 샘물.
            px(-5.0, -2.0, 11.0, 5.0, dark);
            px(-4.0, -1.0, 9.0, 3.0, Color::new(0.60, 0.60, 0.64, 1.0));
            px(-3.0, -1.0, 7.0, 1.0, Color::new(0.45, 0.70, 0.90, 1.0));
            if (time * 1.3).sin() > 0.4 {
                px(-1.0, -1.0, 2.0, 1.0, Color::new(0.85, 0.95, 1.0, 1.0));
            }
        }
        1 => {
            // 통나무에 기대 둔 갈대 피리 + 몇 초마다 오르는 음표 하나.
            px(-1.0, -7.0, 3.0, 10.0, dark);
            px(0.0, -6.0, 1.0, 8.0, Color::new(0.88, 0.76, 0.48, 1.0));
            if shadow_pass() {
                return;
            }
            let t = (time * crate::tuning::PIPE_RATE).fract();
            if t < 0.45 {
                let k = t / 0.45;
                let (nx, ny) = (x + 3.0 + (k * 6.0).sin() * 2.0, y - 10.0 - k * 12.0);
                let a = 1.0 - k;
                let c = Color::new(0.96, 0.92, 0.80, a);
                draw_rectangle(nx.round(), ny.round(), 2.0, 2.0, c);
                draw_rectangle(nx.round() + 1.0, ny.round() - 4.0, 1.0, 4.0, c);
                draw_rectangle(nx.round() + 2.0, ny.round() - 4.0, 1.0, 1.0, c);
            }
        }
        2 => {
            // 갈아 놓은 흙 한 줄 위에 꽃 넷: 분홍·흰 번갈아, 줄기 초록(바닥 꽃 장식과 갈리게 심은 자리).
            px(-7.0, 1.0, 15.0, 3.0, Color::new(0.40, 0.27, 0.18, 1.0));
            px(-6.0, 1.0, 13.0, 1.0, Color::new(0.52, 0.36, 0.24, 1.0));
            let stem = Color::new(0.36, 0.62, 0.34, 1.0);
            let pink = Color::new(0.96, 0.58, 0.74, 1.0);
            let white = Color::new(0.97, 0.95, 0.90, 1.0);
            for (k, (dx, dy)) in [(-5.0, 0.0), (-1.0, -1.0), (3.0, 0.0), (6.0, -1.0)]
                .iter()
                .enumerate()
            {
                let sway = ((time * 1.2 + k as f32).sin() * 0.6).round();
                px(*dx, *dy, 1.0, 3.0, stem);
                let c = if k % 2 == 0 { pink } else { white };
                px(*dx - 1.0 + sway, *dy - 2.0, 3.0, 1.0, c);
                px(*dx + sway, *dy - 3.0, 1.0, 3.0, c);
                px(
                    *dx + sway,
                    *dy - 2.0,
                    1.0,
                    1.0,
                    Color::new(1.0, 0.88, 0.40, 1.0),
                );
            }
        }
        4 => {
            // 풀 방석: 둥글게 엮은 노란 풀 + 엮은 줄.
            px(-6.0, -2.0, 13.0, 5.0, dark);
            px(-5.0, -3.0, 11.0, 1.0, dark);
            let straw = Color::new(0.86, 0.74, 0.42, 1.0);
            px(-5.0, -2.0, 11.0, 4.0, straw);
            let weave = Color::new(0.66, 0.52, 0.28, 1.0);
            for dx in [-4.0, -1.0, 2.0, 5.0] {
                px(dx, -1.0, 1.0, 2.0, weave);
            }
            px(-4.0, -2.0, 9.0, 1.0, Color::new(0.95, 0.86, 0.58, 1.0));
        }
        5 => {
            // 버섯 등: 빛나는 갓을 얹은 작은 돌 받침 + 둥근 빛.
            if !shadow_pass() {
                let a = 0.12 + 0.08 * (time * 1.7).sin().abs();
                draw_circle(x + 0.5, y - 5.0, 10.0, Color::new(0.55, 0.85, 1.0, a));
            }
            px(-3.0, -1.0, 7.0, 4.0, dark);
            px(-2.0, 0.0, 5.0, 2.0, Color::new(0.55, 0.55, 0.60, 1.0));
            px(-4.0, -6.0, 9.0, 5.0, dark);
            px(-3.0, -5.0, 7.0, 3.0, Color::new(0.55, 0.82, 0.95, 1.0));
            px(-2.0, -5.0, 2.0, 1.0, Color::new(0.85, 0.97, 1.0, 1.0));
        }
        6 => {
            // 솜털 잠자리: 흰 솜털을 둥글게 깐 자리.
            px(-7.0, -2.0, 15.0, 5.0, dark);
            let fluff = Color::new(0.97, 0.96, 0.93, 1.0);
            let shade = Color::new(0.84, 0.82, 0.78, 1.0);
            px(-6.0, -2.0, 13.0, 4.0, shade);
            for dx in [-5.0, -2.0, 1.0, 4.0] {
                px(dx, -3.0, 3.0, 3.0, fluff);
            }
        }
        _ => {
            // 큰 깍정이: 뒤집힌 반달 + 비늘 무늬.
            px(-5.0, -2.0, 11.0, 2.0, dark);
            px(-4.0, 0.0, 9.0, 2.0, dark);
            px(-3.0, 2.0, 7.0, 1.0, dark);
            let cup = Color::new(0.60, 0.42, 0.25, 1.0);
            px(-4.0, -1.0, 9.0, 1.0, Color::new(0.72, 0.54, 0.34, 1.0));
            px(-3.0, 0.0, 7.0, 2.0, cup);
            let scale = Color::new(0.42, 0.28, 0.16, 1.0);
            for (dx, dy) in [
                (-3.0, 0.0),
                (-1.0, 0.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (-2.0, 1.0),
                (0.0, 1.0),
                (2.0, 1.0),
            ] {
                px(dx, dy, 1.0, 1.0, scale);
            }
        }
    }
}

/// 둑 위의 다루(M5-2): 늘 일한다 — 숨쉬기 두 칸 사이에 통나무 갉기(칸 9)를 끼운다. 꼬리로 물을 친 때(`World::daru_slap`)부터
/// 잠깐은 꼬리 들기(칸 4) → 치기(칸 5).
fn draw_daru_at(art: &Art, pos: Vec2, face_left: bool, time: f32, slap: Option<f32>) {
    let since = slap.map(|t0| time - t0).filter(|d| (0.0..0.7).contains(d));
    let frame = match since {
        Some(d) if d < 0.22 => art::frame::CROUCH,
        Some(_) => art::frame::STRIKE,
        None => {
            let k = time % 3.2;
            if k > 1.8 && ((k * 5.0) as u32).is_multiple_of(2) {
                art::frame::DARU_GNAW
            } else {
                ((time * 2.0) as u32) % 2
            }
        }
    };
    if let Some(c) = art.critter(frame, art::DARU_ROW) {
        let feet = vec2(pos.x, (pos.y - 9.0).round() + art::CRITTER_FOOT);
        c.draw(feet, Vec2::ONE, face_left, WHITE);
    }
}
