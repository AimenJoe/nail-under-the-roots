use super::*;
use crate::enemy::{Enemy, Kind};

/// 무너지는 천장의 돌은 플레이어가 걸어 닿는 자리에만(사장 2026-12-04): 문이 잠긴 싸움방에서 벽에 붙어 서도
/// 돌이 벽 너머 옆 방·벽 칸에 떨어지지 않는다. 비교 삼아 예전 뽑기(벽 밖으로 밀기만)가 벽 너머에 떨어뜨린 수도 센다.
#[test]
fn falling_rocks_land_only_where_the_player_can_walk() {
    use crate::dungeon::{generate, room_rect, Params, RoomKind};
    use crate::map::{Cell, TILE};
    rand::srand(7);
    let (mut bad_old, mut tried) = (0, 0);
    for seed in 1..12u64 {
        let prm = Params {
            biome: Biome::Deep,
            ..Params::classic(3)
        };
        let (d, mut room) = generate(seed, &prm);
        room.set_doors_locked(true);
        for r in d
            .rooms
            .iter()
            .filter(|r| r.kind == RoomKind::Combat && !r.hall.any())
        {
            let area = room_rect(r.at);
            let g = room.grid.as_ref().unwrap();
            // 방 안의 바닥 칸마다 선다(벽에 붙은 칸이 벽 너머로 새던 자리).
            let mut spots = Vec::new();
            for y in (area.y / TILE) as usize..(area.bottom() / TILE) as usize {
                for x in (area.x / TILE) as usize..(area.right() / TILE) as usize {
                    if g.get(x, y) != Cell::Wall {
                        spots.push(vec2(x as f32 * TILE + 8.0, y as f32 * TILE + 8.0));
                    }
                }
            }
            for me in spots {
                let Some(reach) = crate::chase::Flow::build(&room, me) else {
                    continue;
                };
                if !reach.reaches(me) {
                    continue;
                }
                for _ in 0..4 {
                    tried += 1;
                    if let Some(p) = rock_spot(&room, &reach, me) {
                        let (cx, cy) = ((p.x / TILE) as usize, (p.y / TILE) as usize);
                        assert!(
                            area.contains(p),
                            "seed {seed}: 돌 {p} 이 잠긴 방 {area:?} 밖"
                        );
                        assert_ne!(g.get(cx, cy), Cell::Wall, "seed {seed}: 돌 {p} 이 벽 칸");
                    }
                    let a = rand::gen_range(0.0, std::f32::consts::TAU);
                    let mut p = me + Vec2::from_angle(a) * rand::gen_range(0.0, t::ROCK_SPREAD);
                    room.resolve_circle(&mut p, 6.0);
                    bad_old += usize::from(!reach.reaches(p));
                }
            }
        }
    }
    assert!(tried > 1000);
    // 예전 뽑기는 이런 자리에 실제로 떨어뜨렸다(이 시험이 헛돌지 않는다).
    assert!(
        bad_old > 0,
        "예전 뽑기가 한 번도 새지 않았다 — 시험이 고침을 보지 못한다"
    );
    eprintln!("돌 {tried}번 중 예전 뽑기가 닿지 않는 자리에 {bad_old}번");
}

/// 보스가 떨군 뿌리 심장(0327 15): `ROOT_HEART_KEEP`까지는 런을 넘어 남는 쪽(`kept_hearts`), 그 뒤로는 이번 런만.
/// 어느 쪽이든 최대 체력은 하나씩 는다. 획득 창은 남는지를 안다.
#[test]
fn boss_hearts_are_kept_up_to_the_limit_then_count_for_the_run() {
    let mut w = World::new();
    w.enemies.clear();
    let base = w.player.stats.max_hp;
    for _ in 0..3 {
        w.juice.found.clear();
        let at = w.player.pos;
        w.loot
            .push(crate::loot::Loot::place(LootKind::RootHeart, at));
        for _ in 0..120 {
            w.tick(&crate::input::Actions::default());
        }
        assert!(w.loot.iter().all(|l| l.kind != LootKind::RootHeart));
    }
    assert_eq!(w.inv.kept_hearts, t::ROOT_HEART_KEEP);
    assert_eq!(w.inv.root_hearts, 3 - t::ROOT_HEART_KEEP);
    assert_eq!(w.player.stats.max_hp, base + 3);
    assert_eq!(w.juice.found, vec![Found::Heart(false)]);
}

fn collision_world(player_pos: Vec2) -> World {
    let mut w = World::new();
    w.enemies.clear();
    w.player.pos = player_pos;
    w
}

#[test]
fn player_and_walking_enemy_split_overlap_evenly() {
    let player_pos = vec2(160.0, 88.0);
    let mut w = collision_world(player_pos);
    let mut enemy = Enemy::new(Kind::FieldMouse, player_pos);
    let distance = w.player.radius() + enemy.radius() - 8.0;
    enemy.pos = player_pos + vec2(distance, 0.0);
    let enemy_pos = enemy.pos;
    let half_overlap = 4.0;
    w.enemies.push(enemy);

    w.push_enemies_from_player();

    assert!((w.player.pos.x - (player_pos.x - half_overlap)).abs() < 1e-4);
    assert!((w.enemies[0].pos.x - (enemy_pos.x + half_overlap)).abs() < 1e-4);
    assert!(
        (w.enemies[0].pos.distance(w.player.pos) - w.player.radius() - w.enemies[0].radius()).abs()
            < 1e-4
    );
}

#[test]
fn player_is_pushed_by_boss_but_boss_stays_fixed() {
    let player_pos = vec2(160.0, 88.0);
    let mut w = collision_world(player_pos);
    let mut boss = Enemy::new(Kind::Chief, player_pos);
    let overlap = 8.0;
    boss.pos = player_pos + vec2(w.player.radius() + boss.radius() - overlap, 0.0);
    let boss_pos = boss.pos;
    w.enemies.push(boss);

    w.push_enemies_from_player();

    assert_eq!(w.enemies[0].pos, boss_pos);
    assert!((w.player.pos.x - (player_pos.x - overlap)).abs() < 1e-4);
}

#[test]
fn eating_player_still_collides_with_walking_enemies() {
    let player_pos = vec2(160.0, 88.0);
    let mut w = collision_world(player_pos);
    w.player.state = player::State::Eat {
        item: crate::items::Consumable::Berry,
        time: 0.1,
    };
    let mut enemy = Enemy::new(Kind::FieldMouse, player_pos);
    enemy.pos = player_pos + vec2(w.player.radius() + enemy.radius() - 8.0, 0.0);
    w.enemies.push(enemy);

    w.push_enemies_from_player();

    assert!(w.player.pos.x < player_pos.x);
    assert!(w.enemies[0].pos.x > player_pos.x);
}

#[test]
fn dodging_or_burrowing_player_passes_through_enemies() {
    let player_pos = vec2(160.0, 88.0);
    for state in [
        player::State::Hop {
            time: 0.1,
            dir: vec2(1.0, 0.0),
        },
        player::State::Burrow { time: 0.1 },
    ] {
        let mut w = collision_world(player_pos);
        w.player.state = state;
        let mut enemy = Enemy::new(Kind::FieldMouse, player_pos);
        enemy.pos = player_pos + vec2(2.0, 0.0);
        let enemy_pos = enemy.pos;
        w.enemies.push(enemy);

        w.push_enemies_from_player();

        assert_eq!(w.player.pos, player_pos);
        assert_eq!(w.enemies[0].pos, enemy_pos);
    }
}

#[test]
fn player_passes_flying_burrowed_and_arriving_enemies() {
    let player_pos = vec2(160.0, 88.0);
    let mut w = collision_world(player_pos);
    let bat = Enemy::new(Kind::Bat, player_pos + vec2(2.0, 0.0));
    let mut burrowed = Enemy::new(Kind::Momo, player_pos + vec2(0.0, 2.0));
    burrowed.state = enemy::State::Under { time: 0.1 };
    let mut arriving = Enemy::new(Kind::FieldMouse, player_pos + vec2(-2.0, 0.0));
    arriving.arrive(enemy::Entry::Burrow, 0.5);
    let positions = [bat.pos, burrowed.pos, arriving.pos];
    w.enemies.extend([bat, burrowed, arriving]);

    w.push_enemies_from_player();

    assert_eq!(w.player.pos, player_pos);
    for (enemy, pos) in w.enemies.iter().zip(positions) {
        assert_eq!(enemy.pos, pos);
    }
}

#[test]
fn player_enemy_collision_resolves_against_room_walls() {
    let mut w = collision_world(vec2(160.0, 88.0));
    let r = w.room.inner.right();
    let mut enemy = Enemy::new(Kind::FieldMouse, vec2(r, 88.0));
    enemy.pos.x = r - enemy.radius() - 1.0;
    let overlap = 8.0;
    w.player.pos.x = enemy.pos.x - w.player.radius() - enemy.radius() + overlap;
    let player_pos = w.player.pos;
    w.enemies.push(enemy);

    w.push_enemies_from_player();

    assert!((w.enemies[0].pos.x - (r - w.enemies[0].radius())).abs() < 1e-4);
    assert!((w.player.pos.x - (player_pos.x - overlap / 2.0)).abs() < 1e-4);
    assert!(!w.room.is_solid(w.enemies[0].pos, w.enemies[0].radius()));
    assert!(!w.room.is_solid(w.player.pos, w.player.radius()));
}

/// 토끼풀(0165): 발 구르기는 충격파 + 플레이어 둘레에 실 그물, 고치는 발톱이 튕기며 한마디, 실 한 가닥은 받아치면
/// 쥬시 지렁이(0200): 들고 쓰러지면 그 틱에 먹고 일어난다. 없으면 쓰러진 그대로.
#[test]
fn juicy_worm_revives_on_death() {
    use crate::enemy::Projectile;
    let hit = |w: &mut World| {
        let at = w.player.pos;
        w.projectiles.push(Projectile {
            pos: at,
            prev_pos: at,
            vel: Vec2::ZERO,
            alive: true,
            friendly: false,
            level: 0,
        });
    };
    let mut w = World::new();
    w.enemies.clear();
    w.player.hp = 1;
    w.player.invuln = 0.0;
    assert!(w.inv.bag.add(Consumable::Worm));
    hit(&mut w);
    w.tick(&Actions::default());
    // 바로 일어나지 않고 잠깐 눕는다(0243): 쓰러진 게 보이고, 그동안은 안 맞는다.
    assert!(
        matches!(w.player.state, player::State::Revive { .. }),
        "누워서 지렁이를 먹는다"
    );
    assert!(w.player.is_alive() && w.player.is_invulnerable());
    assert!(w.juice.audio.played(sfx::Id::Die));
    for _ in 0..((t::REVIVE_DOWN_TIME + t::REVIVE_HITSTOP + 0.2) * 60.0) as usize {
        w.tick(&Actions::default());
    }
    assert!(
        matches!(w.player.state, player::State::Free),
        "다 먹고 일어난다"
    );
    assert!(w.player.hp > 1 && w.player.invuln > 0.0);
    assert!(!w.inv.bag.take(Consumable::Worm), "지렁이는 먹었다");
    assert!(w.juice.toast.is_some());
    // 지렁이가 없으면 쓰러진다.
    let mut w = World::new();
    w.enemies.clear();
    w.player.hp = 1;
    w.player.invuln = 0.0;
    hit(&mut w);
    w.tick(&Actions::default());
    assert!(!w.player.is_alive());
}

/// 바닥 함정(0258): 가시뿌리 덤불은 돌진하지 않는 두꺼비도 찌르고(간격을 두고), 나는 박쥐는 덤불·플레이어가 깐
/// 가시 덤불 어느 것에도 안 다친다.
#[test]
fn floor_traps_prick_walkers_not_fliers() {
    use crate::enemy::State;
    let mut w = World::new();
    w.enemies.clear();
    let toad = w.player.pos + vec2(80.0, 0.0);
    let bat = w.player.pos + vec2(-80.0, 0.0);
    w.spawn_mob(Kind::Toad, toad);
    w.spawn_mob(Kind::Bat, bat);
    w.room.thorns = vec![toad, bat];
    for e in &mut w.enemies {
        e.state = State::Rest { time: 5.0 };
    }
    let hp: Vec<i32> = w.enemies.iter().map(|e| e.hp).collect();
    let mut deaths = Vec::new();
    w.thorn_pricks(&mut deaths);
    assert!(w.enemies[0].hp < hp[0], "두꺼비도 덤불 위면 찔린다");
    assert_eq!(w.enemies[1].hp, hp[1], "나는 박쥐는 안 찔린다");
    let after = w.enemies[0].hp;
    w.thorn_pricks(&mut deaths);
    assert_eq!(w.enemies[0].hp, after, "다시 찔리기까지 사이가 있다");
    // 플레이어가 깐 가시 덤불도 박쥐는 그냥 지나간다.
    w.room.thorns.clear();
    w.toss.patches.push(crate::world::toss::Patch {
        pos: w.enemies[1].pos,
        left: 3.0,
        pulse: 0.0,
    });
    w.tick_toss(t::TICK_DT, false, &mut deaths);
    assert_eq!(w.enemies[1].hp, hp[1]);
}

/// 닿기 직전 받아치기(0258): 돌진은 `PARRY_REACH` 안에서 다가오면, 두꺼비 혀는 뻗어 올 줄 위면 — 혀끝·몸이 닿기
/// 전에 받아친다(창이 닿는 순간보다 앞에).
#[test]
fn parry_meets_charges_and_tongues_before_they_land() {
    use crate::enemy::State;
    let mut w = World::new();
    w.enemies.clear();
    let p = w.player.pos;
    let right = vec2(1.0, 0.0);
    let gap = w.player.radius() + 6.0 + t::PARRY_REACH * 0.5;
    w.spawn_mob(Kind::FieldMouse, p + right * gap);
    w.enemies[0].state = State::Charge {
        time: 0.0,
        dir: -right,
    };
    w.player.open_parry_for_test(right);
    w.hit_player(&[], &[]);
    assert!(
        matches!(w.enemies[0].state, State::Stunned { .. }),
        "닿기 전에 받아쳤다 {:?}",
        w.enemies[0].state
    );
    let mut w = World::new();
    w.enemies.clear();
    w.spawn_mob(Kind::Toad, p + right * 60.0);
    w.enemies[0].state = State::Lash {
        time: 0.0,
        dir: -right,
    };
    w.player.open_parry_for_test(right);
    w.hit_player(&[], &[]);
    assert!(
        matches!(w.enemies[0].state, State::Stunned { .. }),
        "혀가 뻗기 시작한 순간에도 받아친다"
    );
}

/// 무무의 두 겹 물결(0275 P5): 둘째 고리는 늦게 퍼지고, 걷는 플레이어는 고리마다 한 번씩 맞을 수 있다.
#[test]
fn mumu_double_slam_rings_follow_each_other() {
    let mut w = World::new();
    w.enemies.clear();
    let at = w.player.pos + vec2(40.0, 0.0);
    w.enemy_events.push(enemy::Event::Slam(at, true));
    w.enemy_events();
    assert_eq!(w.hazards.waves.len(), 2);
    assert!(w.hazards.waves[1].time < 0.0 && w.hazards.waves[1].radius() == 0.0);
    w.player.hp = 9;
    let hp0 = w.player.hp;
    for _ in 0..120 {
        for wv in w.hazards.waves.iter_mut() {
            wv.time += t::TICK_DT;
        }
        w.player.invuln = 0.0;
        w.hit_player(&[], &[]);
    }
    assert_eq!(hp0 - w.player.hp, 2, "고리마다 한 번");
}

/// 소금쟁이 물결(0275 P4): 퍼지는 고리가 걷는 플레이어를 지날 때 한 번 아프고, 땅속이면 지나간다.
#[test]
fn strider_ripple_hits_walkers_once_and_passes_burrowers() {
    let run = |burrow: bool| {
        let mut w = World::new();
        w.enemies.clear();
        if burrow {
            w.player.state = crate::player::State::Burrow { time: 0.0 };
        }
        let at = w.player.pos + vec2(30.0, 0.0);
        w.hazards.waves.push(Wave::ripple(at, true));
        let hp0 = w.player.hp;
        for _ in 0..90 {
            for wv in w.hazards.waves.iter_mut() {
                wv.time += t::TICK_DT;
            }
            w.hit_player(&[], &[]);
        }
        hp0 - w.player.hp
    };
    assert_eq!(run(false), 1, "걸으면 한 번");
    assert_eq!(run(true), 0, "땅속은 지나간다");
}

/// 토끼풀이 멈칫하고 아니면 끌려간다.
#[test]
fn clover_thump_drops_webs_cocoons_bounce_and_thread_pulls_or_parries() {
    use crate::combat::{Shape, StrikeKind};
    let mut w = World::new();
    let at = w.player.pos + vec2(0.0, -60.0);
    w.thump_at(at);
    assert_eq!(w.hazards.waves.len(), 1);
    assert_eq!(w.room.webs.len(), t::CLOVER_WAVE_WEBS, "실 그물이 떨어진다");
    assert!(w.juice.audio.played(sfx::Id::Impact));
    // 고치: 튕기고 한마디.
    let c = w.player.pos + vec2(20.0, 0.0);
    w.hazards.cocoons.push(c);
    w.juice.toast = None;
    w.cocoon_hit(&Strike {
        id: 7,
        kind: StrikeKind::Claw(0),
        shape: Shape::Circle { center: c, r: 4.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    });
    assert!(w.juice.toast.is_some(), "고치는 때릴 수 없다");
    assert!(w.juice.audio.played(sfx::Id::WallHit));
    // 실 한 가닥: 줄 위에 서 있으면 끌려간다.
    let mut e = Enemy::new(Kind::Clover, at);
    e.hp = 10;
    w.enemies.push(e);
    w.thread_at(at, vec2(0.0, 1.0));
    assert!(
        w.player.vel.y < 0.0,
        "토끼풀 쪽(위)으로 끌려간다 {:?}",
        w.player.vel
    );
    assert!(w.hazards.thread_lash.is_some());
    // 받아치면 토끼풀이 멈칫.
    w.player.vel = Vec2::ZERO;
    w.player.open_parry_for_test(vec2(0.0, -1.0));
    let i = w
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Clover)
        .unwrap();
    let hp0 = w.enemies[i].hp;
    w.thread_at(at, vec2(0.0, 1.0));
    assert!(
        matches!(w.enemies[i].state, enemy::State::Stunned { .. }) || w.enemies[i].hp < hp0,
        "받아치기 {:?}",
        w.enemies[i].state
    );
    assert!(w.juice.audio.played(sfx::Id::Parry));
}

/// 흰 실 그물(0165): 그물 위를 걸으면 느리고(처음엔 한마디), 땅속은 안 걸리고, 발톱이 닿으면 끊긴다.
#[test]
fn streams_push_walkers_but_not_the_burrowed_or_flying() {
    // 플레이어: 서 있기만 해도 흐르는 쪽(+x)으로, 땅속이면 그대로. 처음엔 한마디.
    let mut w = World::new();
    let at = w.player.pos;
    for dx in -1..=3 {
        w.room
            .streams
            .push((at + vec2(dx as f32 * 16.0, 0.0), vec2(1.0, 0.0)));
    }
    let x0 = w.player.pos.x;
    for _ in 0..30 {
        w.stream_push_player(t::TICK_DT);
    }
    let moved = w.player.pos.x - x0;
    let want = t::STREAM_PUSH * t::TICK_DT * 30.0;
    assert!((moved - want).abs() < 0.5, "{moved} vs {want}");
    assert!(w.juice.toast.is_some(), "처음엔 한마디");
    w.player.pos = at;
    w.player.state = crate::player::State::Burrow { time: 0.0 };
    w.stream_push_player(t::TICK_DT);
    assert_eq!(w.player.pos, at, "땅속은 물살 밑으로 지나간다");
    // 적: 같은 적을 물살 있는 방·없는 방에서 돌려 흐르는 쪽으로 더 갔는지. 박쥐(나는 것)는 같다.
    for (kind, pushed) in [(Kind::FieldMouse, true), (Kind::Bat, false)] {
        let run = |stream: bool| {
            let mut w = World::new();
            w.player.pos = vec2(40.0, 40.0);
            let e = vec2(150.0, 140.0);
            w.enemies.clear();
            w.spawn_enemy(kind, e);
            if stream {
                for dx in -2..=2 {
                    w.room
                        .streams
                        .push((e + vec2(dx as f32 * 16.0, 0.0), vec2(1.0, 0.0)));
                }
            }
            // 한 틱: 같은 적은 같은 걸음을 하고, 물살이 있으면 그 위에 한 틱만큼 더 밀린다(AI가 섞이지 않게).
            w.tick_enemies(t::TICK_DT);
            w.enemies[0].pos.x
        };
        let gap = run(true) - run(false);
        if pushed {
            let want = t::STREAM_PUSH * t::TICK_DT;
            assert!((gap - want).abs() < 0.01, "{kind:?} 밀림 {gap} vs {want}");
        } else {
            assert!(gap.abs() < 0.01, "{kind:?}는 날아서 안 밀린다 {gap}");
        }
    }
}

/// 줄 타래(0476): 그물에 느려지지 않고, 줄지기 거미의 줄에 발이 묶이지 않는다.
#[test]
fn rope_skein_keeps_feet_free() {
    let mut w = World::new();
    w.enemies.clear();
    w.inv.charms = vec![crate::equipment::ROPE_SKEIN];
    w.refresh_stats();
    let p = w.player.pos;
    w.room.webs.push(p);
    w.web_tick();
    assert!(!w.player.slow, "그물 위에서도 제 걸음");
    let right = vec2(1.0, 0.0);
    w.spawn_mob(Kind::Ropekeeper, p + right * 80.0);
    w.enemies[0].state = crate::enemy::State::Lash {
        time: t::TOAD_EXTEND_TIME,
        dir: -right,
    };
    w.hit_player(&[], &[]);
    assert_eq!(w.player.bound, 0.0, "줄이 미끄러져 떨어진다");
}

#[test]
fn silk_webs_slow_walking_and_are_cut_by_claws() {
    use crate::combat::{Shape, StrikeKind};
    let mut w = World::new();
    let at = w.player.pos + vec2(0.0, -8.0);
    w.room.webs.push(at);
    let walk = Actions {
        move_dir: vec2(0.0, -1.0),
        ..Default::default()
    };
    let room = Room::new();
    let y0 = w.player.pos.y;
    w.web_tick();
    assert!(w.player.slow, "그물 위에서 느리다");
    assert!(w.juice.toast.is_some(), "처음엔 한마디");
    w.player.update(&walk, &room, t::TICK_DT);
    let slowed = y0 - w.player.pos.y;
    // 땅속은 안 걸린다.
    w.player.state = crate::player::State::Burrow { time: 0.0 };
    w.web_tick();
    assert!(!w.player.slow, "땅속은 지나간다");
    w.player.state = crate::player::State::Free;
    // 벗어나도 잠깐은 실이 발에 붙어 느리다(0346).
    w.web_tick();
    w.room.webs[0] = at + vec2(200.0, 0.0);
    w.web_tick();
    assert!(w.player.slow, "벗어난 직후엔 아직 느리다");
    for _ in 0..(t::WEB_STICK / t::TICK_DT) as usize + 2 {
        w.web_tick();
    }
    assert!(!w.player.slow, "조금 뒤엔 풀린다");
    w.room.webs[0] = at;
    // 발톱이 닿으면 끊긴다.
    w.web_cut(&Strike {
        id: 1,
        kind: StrikeKind::Claw(0),
        shape: Shape::Circle { center: at, r: 4.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    });
    assert!(w.room.webs.is_empty(), "발톱이 그물을 끊는다");
    assert!(w.juice.audio.played(sfx::Id::Unbind));
    w.web_tick();
    let y1 = w.player.pos.y;
    w.player.update(&walk, &room, t::TICK_DT);
    let free = y1 - w.player.pos.y;
    assert!(!w.player.slow);
    assert!(
        free > slowed * 1.5,
        "끊기면 다시 빨라진다 {free} vs {slowed}"
    );
}

/// 마지막 굵은 실(사장 2026-12-04 "너무 순식간에 공격해서 패링이 거의 불가능함"): 끝이 다가오다 번쩍·'팅'이 난 뒤
/// 사람 반응 시간(0.12~0.3초) 안에 공격 버튼을 누르면 — 할매 반대쪽을 보고 서 있어도 — 받아쳐 다 풀린다.
/// 아무것도 안 누르면 끝이 닿을 때 감긴다(예고가 끝난 틱이 아니라).
#[test]
fn deep_final_thread_is_parried_by_pressing_after_the_cue() {
    // 받아치기 창은 0.3초쯤(사장 2026-12-04 설문): '팅' 뒤 사람이 보고 누르는 0.25초가 한가운데, 너무 이르거나 늦으면 감긴다.
    for delay in [
        None,
        Some(0.05),
        Some(0.15),
        Some(0.25),
        Some(0.38),
        Some(0.5),
    ] {
        let mut w = World::empty();
        let c = w.player.pos + vec2(0.0, -90.0);
        let mut d = Deep::new(c);
        for k in &mut d.knots {
            k.cut = true;
        }
        d.last_thread = true;
        d.next_pull = 0.2;
        w.deep = Some(d);
        w.player.facing = vec2(0.0, 1.0); // 할매 반대쪽을 본다
        let mut since_cue: Option<f32> = None;
        let mut windup_over = None;
        for _ in 0..(4.0 / t::TICK_DT) as usize {
            let dd = w.deep.as_ref().unwrap();
            if dd.done_t.is_some() || dd.wrapped > 0.0 {
                break;
            }
            if let Some(p) = dd.pull {
                if p.time >= p.windup() && windup_over.is_none() {
                    windup_over = Some(p.time);
                }
                if p.cued && since_cue.is_none() {
                    since_cue = Some(0.0);
                }
            }
            let press = matches!((delay, since_cue), (Some(dl), Some(s)) if (s - dl).abs() < t::TICK_DT / 2.0);
            let a = crate::input::Actions {
                attack: press,
                ..Default::default()
            };
            w.tick(&a);
            if let Some(s) = since_cue.as_mut() {
                *s += t::TICK_DT;
            }
        }
        let dd = w.deep.as_ref().unwrap();
        assert!(windup_over.is_some(), "예고가 끝났다");
        assert!(since_cue.is_some(), "닿기 전에 번쩍·'팅'");
        match delay {
            Some(dl) if !(0.1..=0.4).contains(&dl) => {
                assert!(
                    dd.wrapped > 0.0,
                    "번쩍 {dl}초 뒤면 너무 이르거나 늦어서 감긴다"
                )
            }
            Some(dl) => assert!(dd.done_t.is_some(), "번쩍 {dl}초 뒤에 눌러 받아쳤다"),
            None => assert!(dd.wrapped > 0.0, "안 누르면 끝이 닿을 때 감긴다"),
        }
    }
}

/// 할매 2단계(0233): 매듭이 하나 남으면 당기기 뒤에 곧바로 한 번 더, 그다음은 보통 사이.
#[test]
fn deep_last_knot_pulls_twice() {
    let mut w = World::new();
    let c = w.player.pos + vec2(0.0, -80.0);
    w.player.pos = c + vec2(0.0, t::DEEP_PULL_REACH + 60.0); // 실이 닿지 않는 곳(감기지 않게)
    w.deep = Some(Deep::new(c));
    let ends = |w: &mut World| {
        let d = w.deep.as_mut().unwrap();
        d.next_pull = 0.0;
        w.deep_tick(t::TICK_DT);
        while w.deep.as_ref().unwrap().pull.is_some() {
            w.deep_tick(t::TICK_DT);
        }
        w.deep.as_ref().unwrap().next_pull
    };
    assert!(ends(&mut w) > t::DEEP_ECHO_GAP, "매듭 셋: 보통 사이");
    for k in w.deep.as_mut().unwrap().knots.iter_mut().take(2) {
        k.cut = true;
    }
    assert_eq!(
        ends(&mut w),
        t::DEEP_ECHO_GAP,
        "하나 남으면 곧바로 한 번 더"
    );
    assert!(ends(&mut w) > t::DEEP_ECHO_GAP, "그다음은 보통 사이");
}

/// 가장 깊은 곳(0162): 매듭은 평타 여섯(강공격은 두 배)에 끊기고, 당기기에 세 번 감기면 실에 잠긴다.
/// 감기면 가장 가까운 매듭이 다시 조여진다. 셋 다 끊으면 잠시 뒤 엔딩.
#[test]
fn deep_knots_cut_and_three_wraps_put_you_to_sleep() {
    use crate::adventure::AdvEvent;
    use crate::combat::{Shape, StrikeKind};
    let mut w = World::new();
    let c = w.player.pos + vec2(0.0, -80.0);
    w.deep = Some(Deep::new(c));
    let strike = |id: u32, kind: StrikeKind, at: Vec2, damage: i32| Strike {
        id,
        kind,
        shape: Shape::Circle { center: at, r: 4.0 },
        damage,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    };
    let k1 = w.deep.as_ref().unwrap().knots[1].pos;
    let s0 = strike(1, StrikeKind::Claw(0), k1, 1);
    w.deep_hit(&s0);
    w.deep_hit(&s0);
    assert_eq!(
        w.deep.as_ref().unwrap().knots[1].hp,
        t::DEEP_KNOT_HP - 1,
        "같은 공격 번호는 한 번만"
    );
    for id in 2..=t::DEEP_KNOT_HP as u32 {
        w.deep_hit(&strike(id, StrikeKind::Claw(0), k1, 1));
    }
    assert!(w.deep.as_ref().unwrap().knots[1].cut, "평타 여섯에 끊긴다");
    let k0 = w.deep.as_ref().unwrap().knots[0].pos;
    w.deep_hit(&strike(50, StrikeKind::Heavy, k0, 2));
    assert_eq!(
        w.deep.as_ref().unwrap().knots[0].hp,
        t::DEEP_KNOT_HP - 2 * t::DEEP_HEAVY_MUL,
        "강공격은 두 배"
    );
    // 당기기: 뻗는 틱에 줄 위에 서 있으면 감긴다. 감긴 동안 가장 가까운 매듭(0)이 다시 조여진다.
    for n in 1..=t::DEEP_WRAPS {
        // 매듭 0 쪽에 서서(1은 끊겼고 2는 반대편) 줄에 걸린다.
        w.player.pos = c + (k0 - c).normalize() * 80.0;
        let d = w.deep.as_mut().unwrap();
        let dir = (w.player.pos - c).normalize();
        d.pull = Some(Pull {
            dir,
            len: t::DEEP_PULL_REACH,
            time: t::DEEP_PULL_WINDUP - 0.001,
            fan: false,
            big: false,
            judged: false,
            snapped: false,
            cued: false,
            back: None,
        });
        w.deep_tick(t::TICK_DT);
        assert_eq!(w.deep.as_ref().unwrap().wraps, n, "감겼다");
        if n == 1 {
            assert_eq!(
                w.deep.as_ref().unwrap().knots[0].hp,
                t::DEEP_KNOT_HP,
                "매듭이 다시 조여진다"
            );
        }
        for _ in 0..((t::DEEP_WRAP_TIME / t::TICK_DT) as usize + 2) {
            w.deep_tick(t::TICK_DT);
        }
    }
    assert!(w.deep.as_ref().unwrap().asleep, "세 번이면 실에 잠긴다");
    assert!(w.adv.events.contains(&AdvEvent::DeepSleep));
    // 셋 다 끊으면 잠시 뒤 엔딩.
    let mut w = World::new();
    w.deep = Some(Deep::new(c));
    w.deep.as_mut().unwrap().wraps = t::DEEP_WRAPS - 1; // 매듭 싸움에서 둘 감겼다
    for (i, k) in w.deep.clone().unwrap().knots.iter().enumerate() {
        for id in 0..t::DEEP_KNOT_HP as u32 {
            w.deep_hit(&strike(
                100 + i as u32 * 10 + id,
                StrikeKind::Claw(0),
                k.pos,
                1,
            ));
        }
    }
    assert!(w.deep.as_ref().unwrap().all_cut());
    // 0263: 매듭 둘을 끊는 동안 길의 주인 그림자(도토·콩이)가 나왔다 — 떨어뜨리는 것 없이 시간이 되면 풀린다.
    let shades: Vec<Kind> = w
        .enemies
        .iter()
        .filter(|e| e.shade > 0.0)
        .map(|e| e.kind)
        .collect();
    assert_eq!(shades, vec![Kind::Doto, Kind::Kongi]);
    assert!(!w.room.webs.is_empty(), "첫 매듭 뒤 바닥에 실 그물");
    // 셋째 매듭 뒤에는 바로 풀리지 않는다: 가장 굵은 실을 받아쳐야(0263 D).
    assert!(w.deep.as_ref().unwrap().last_thread);
    assert_eq!(
        w.deep.as_ref().unwrap().wraps,
        0,
        "마지막 실은 감긴 수를 새로 센다"
    );
    for _ in 0..((t::DEEP_DONE_DELAY / t::TICK_DT) as usize + 2) {
        w.deep_tick(t::TICK_DT);
        if w.deep.as_ref().unwrap().wrapped > 0.0 {
            break;
        }
    }
    assert!(
        !w.adv.events.contains(&AdvEvent::DeepDone),
        "피하기만 해서는 안 풀린다"
    );
    let mut w = World::new();
    let mut d = Deep::new(c);
    for k in &mut d.knots {
        k.cut = true;
    }
    d.last_thread = true;
    d.next_pull = 0.0;
    w.deep = Some(d);
    w.player.pos = c + vec2(0.0, 60.0);
    w.deep_tick(t::TICK_DT);
    let p = w.deep.as_ref().unwrap().pull.expect("굵은 실");
    assert!(
        p.big && !p.fan && p.windup() > t::DEEP_PULL_WINDUP,
        "예고가 더 길다"
    );
    // 끝이 눈에 보이게 다가온다(사장 2026-12-04): 예고가 끝난 틱에는 아직 안 닿고, 끝이 몸 앞까지 와야 받아친다.
    let (pp, pr) = (w.player.pos, w.player.radius());
    let eta = |w: &World| {
        let d = w.deep.as_ref().unwrap();
        d.pull.and_then(|p| p.arrival(d.center, pp, pr))
    };
    let mut cued_before = None;
    while eta(&w).is_some_and(|e| e > 0.1) {
        w.deep_tick(t::TICK_DT);
        let p = w.deep.as_ref().unwrap().pull.unwrap();
        if p.cued && cued_before.is_none() {
            cued_before = eta(&w);
        }
        assert_eq!(
            w.deep.as_ref().unwrap().wraps,
            0,
            "끝이 닿기 전에는 안 감긴다"
        );
    }
    let p = w.deep.as_ref().unwrap().pull.unwrap();
    assert!(
        p.time > p.windup() + 0.15,
        "예고 뒤 끝이 다가오는 시간이 보인다"
    );
    assert!(
        cued_before.is_some_and(|e| e > t::PARRY_WINDOW),
        "닿기 전에 번쩍·'팅' — 보고 눌러도 받아치기 창에 든다"
    );
    // 닿기 0.1초 전에 휘두르면 끝이 닿는 틱에 받아친다.
    w.player.open_parry_for_test(vec2(0.0, -1.0));
    // 받아치면 끝이 튕겨 할매에게 되돌아가고(사장 2026-12-04), 할매에 닿으면 다 풀린다.
    let mut back = Vec::new();
    for _ in 0..60 {
        w.deep_tick(t::TICK_DT);
        let d = w.deep.as_ref().unwrap();
        if d.done_t.is_some() || d.wraps > 0 {
            break;
        }
        if let Some(left) = d.pull.and_then(|p| p.back) {
            back.push(left);
        }
    }
    assert!(
        w.deep.as_ref().unwrap().done_t.is_some(),
        "받아치면 다 풀린다"
    );
    assert!(
        back.len() >= 3 && back.windows(2).all(|x| x[1] < x[0]),
        "받아친 끝이 할매 쪽으로 되돌아간 뒤에 풀린다 {back:?}"
    );
    for _ in 0..((t::DEEP_DONE_DELAY / t::TICK_DT) as usize + 2) {
        w.deep_tick(t::TICK_DT);
    }
    assert!(w.adv.events.contains(&AdvEvent::DeepDone));
    assert!(
        w.juice.audio.count(sfx::Id::Unbind) >= 3,
        "놓아주기: 매듭 셋 + 할매의 실이 풀리는 소리가 더 난다(0163) {:?}",
        w.juice.audio
    );
    assert!(
        w.juice
            .fx
            .iter()
            .any(|f| matches!(f.kind, FxKind::Petal { .. })),
        "흰 꽃잎"
    );
}

/// 길의 샘(0159): 들어서는 게 아니라 발을 담가야 가득 회복, 한 번만.
#[test]
fn spring_heals_once_when_stepped_in() {
    let mut w = World::new();
    let c = w.player.pos;
    w.spring = Some(Spring {
        pos: c + vec2(60.0, 0.0),
        drunk: false,
    });
    w.player.hp = 1;
    assert!(!w.spring_tick(), "멀리서는 아무 일 없다");
    assert_eq!(w.player.hp, 1);
    w.player.pos = c + vec2(60.0 + t::SPRING_RADIUS - 1.0, 0.0);
    assert!(w.spring_tick(), "발을 담그면 회복");
    assert_eq!(w.player.hp, w.player.stats.max_hp);
    assert_eq!(w.stats.springs, 1);
    assert!(w.spring.unwrap().drunk);
    w.player.hp = 1;
    assert!(!w.spring_tick(), "한 번만");
    assert_eq!(w.player.hp, 1);
}

/// 입자 효과 설정(0141): 새 장식 효과는 비율만큼 고르게 남고, 공격 범위 고리는 늘 남는다. 한 번 거른 것은 다시 거르지 않는다.
#[test]
fn effects_setting_thins_decorative_fx_but_keeps_rings() {
    let dust = |x: f32| Fx {
        pos: vec2(x, 0.0),
        vel: Vec2::ZERO,
        time: 0.0,
        dur: 1.0,
        kind: FxKind::Puff {
            r0: 1.0,
            r1: 2.0,
            color: WHITE,
        },
    };
    let ring = Fx {
        pos: Vec2::ZERO,
        vel: Vec2::ZERO,
        time: 0.0,
        dur: 1.0,
        kind: FxKind::Ring {
            r0: 1.0,
            r1: 20.0,
            color: WHITE,
        },
    };
    let mut w = World::new();
    w.juice.effects = 0.5;
    w.juice.fx.extend((0..10).map(|i| dust(i as f32)));
    w.juice.fx.push(ring);
    w.thin_fx();
    assert_eq!(w.juice.fx.len(), 6, "먼지 열 중 다섯 + 고리");
    assert!(w
        .juice
        .fx
        .iter()
        .any(|f| matches!(f.kind, FxKind::Ring { .. })));
    // 이미 거른 것은 그대로, 새로 붙은 것만 거른다.
    w.juice.fx.extend((0..4).map(|i| dust(i as f32)));
    w.thin_fx();
    assert_eq!(w.juice.fx.len(), 8);
    // 0이면 장식은 하나도 남지 않는다.
    w.juice.effects = 0.0;
    w.juice.fx.extend((0..5).map(|i| dust(i as f32)));
    w.thin_fx();
    assert_eq!(w.juice.fx.len(), 8);
}

/// 쓰러진 포자버섯의 구름은 예고 뒤에(0254): 그 자리에 서 있어도 `SPORE_DEATH_DELAY` 동안은 아프지 않다.
#[test]
fn spore_cap_death_cloud_waits_for_its_tell() {
    let mut w = World::new();
    let at = w.player.pos;
    w.settle_deaths(vec![(at, Kind::SporeCap)]);
    assert!(
        w.hazards.clouds.iter().all(|c| c.time < 0.0),
        "곧바로 퍼지지 않는다"
    );
    let hp = w.player.hp;
    let ticks = ((t::SPORE_DEATH_DELAY + t::SPORE_CLOUD_GRACE) / t::TICK_DT) as usize - 2;
    for _ in 0..ticks {
        w.tick(&crate::input::Actions::default());
    }
    assert_eq!(w.player.hp, hp, "예고·퍼지는 동안은 안 아프다");
    for _ in 0..30 {
        w.tick(&crate::input::Actions::default());
    }
    assert!(w.player.hp < hp, "그 뒤 구름 안이면 아프다");
}

/// 독구름은 스며드는 피해(0264): 체력은 깎이고 무적이 붙지만, 밀리지 않고(넉백) 로직 시계도 멈추지 않으며(히트스톱)
/// 걷던 걸음·휘두르던 타가 끊기지 않는다. 같은 자리의 가시 덤불(몸으로 받는 위험)은 여전히 밀치고 멈춘다.
#[test]
fn spore_cloud_hurts_without_knockback_or_stagger() {
    use crate::input::Actions;
    let walk = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    let mut w = World::new();
    w.no_damage = false;
    let hp = w.player.hp;
    let at = w.player.pos;
    w.hazards.clouds.push(Cloud {
        pos: at,
        time: t::SPORE_CLOUD_GRACE + 0.05,
    });
    w.tick(&walk);
    assert_eq!(w.player.hp, hp - 1, "구름의 피해는 그대로");
    assert!(
        w.player.invuln > 0.0,
        "구름 속에서 매 틱 맞지 않게 무적은 그대로"
    );
    assert!(
        w.player.vel.length() < 1.0,
        "밀리지 않는다: {:?}",
        w.player.vel
    );
    assert!(w.juice.feel.hitstop <= 0.0, "로직 시계를 멈추지 않는다");
    assert!(!w.player.knocked, "맞은 자세(경직 그림)도 없다");
    let x = w.player.pos.x;
    w.tick(&walk);
    assert!(w.player.pos.x > x, "걸음이 이어진다");

    // 휘두르던 타는 끊기지 않는다.
    let mut w = World::new();
    w.no_damage = false;
    w.tick(&Actions {
        attack: true,
        ..Default::default()
    });
    assert!(matches!(w.player.state, player::State::Attack { .. }));
    let at = w.player.pos;
    w.hazards.clouds.push(Cloud {
        pos: at,
        time: t::SPORE_CLOUD_GRACE + 0.05,
    });
    let hp = w.player.hp;
    w.tick(&Actions::default());
    assert_eq!(w.player.hp, hp - 1);
    assert!(
        matches!(w.player.state, player::State::Attack { .. }),
        "{:?}",
        w.player.state
    );

    // 몸으로 받는 위험(덤불)은 예전대로 밀치고 멈춘다.
    let mut w = World::new();
    w.no_damage = false;
    let at = w.player.pos;
    w.room.thorns.push(at);
    w.tick(&Actions::default());
    assert!(w.player.vel.length() > 100.0, "덤불은 밀친다");
    assert!(w.juice.feel.hitstop > 0.0, "덤불은 멈춘다");
    assert!(w.player.knocked);
}

/// 혀 줄 맞기(0146): 선분까지 거리.
#[test]
fn distance_to_tongue_segment() {
    let (a, b) = (vec2(0.0, 0.0), vec2(10.0, 0.0));
    assert_eq!(dist_to_segment(vec2(5.0, 3.0), a, b), 3.0);
    assert_eq!(dist_to_segment(vec2(-4.0, 0.0), a, b), 4.0);
    assert_eq!(dist_to_segment(vec2(13.0, 4.0), a, b), 5.0);
}

/// 나는 박쥐는 솟구치기에 밀리지 않는다(0146).
#[test]
fn emerge_push_skips_flying_bats() {
    let o = vec2(100.0, 100.0);
    let mut es = vec![Enemy::new(Kind::Bat, o + vec2(20.0, 0.0))];
    emerge_push(&mut es, o, vec2(1.0, 0.0), 3, t::EMERGE_PUSH_RADIUS);
    assert_eq!(es[0].vel, Vec2::ZERO);
}

/// 굴러 와 펴기(0491): 콩이가 공으로 굴러 가다 떼면 곁의 적이 `CURL_SLAM_DAMAGE`를 입고 밀려난다. 둘레 밖은 그대로.
/// 제자리에서 말았다 펴면 곁의 적은 밀리기만 한다(피해 없음, 0214).
#[test]
fn kongi_roll_slam_hurts_what_stands_around_and_a_plain_uncurl_does_not() {
    use crate::equipment::Character;
    let kongi_world = || {
        let mut w = collision_world(vec2(120.0, 88.0));
        w.character = Character::Kongi;
        w.player.kit = Character::Kongi;
        w.player.moveset = &crate::moveset::BASH;
        w.player.talents.who = Character::Kongi;
        w
    };
    let press = Actions {
        dodge: true,
        dodge_held: true,
        ..Default::default()
    };
    let roll = Actions {
        dodge_held: true,
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };

    let mut w = kongi_world();
    w.step(&press);
    while !matches!(w.player.state, player::State::Run { .. }) {
        w.step(&roll);
    }
    while !w.player.run_ready() {
        w.step(&roll);
    }
    let at = w.player.pos;
    let near = at + vec2(w.player.radius() + 9.0, 0.0);
    let far = at + vec2(0.0, t::SHOVE_RADIUS + 40.0);
    w.enemies.push(Enemy::new(Kind::FieldMouse, near));
    w.enemies.push(Enemy::new(Kind::FieldMouse, far));
    let hp = w.enemies[0].hp;
    let sp = w.player.sp;
    w.step(&Actions::default());
    assert_eq!(w.player.state, player::State::Free);
    assert_eq!(w.enemies[0].hp, hp - t::CURL_SLAM_DAMAGE, "곁의 적");
    // 맞힌 적 하나만큼 특기 게이지가 찬다 — 필살기 타격과 같은 통(`gain_special_sp`, 0267).
    assert!(
        (w.player.sp - sp - t::SPECIAL_SP_PER_HIT).abs() < 1e-4,
        "게이지 {} → {}",
        sp,
        w.player.sp
    );
    assert!(w.enemies[0].vel.x > 0.0, "바깥으로 밀린다");
    assert_eq!(w.enemies[1].hp, hp, "둘레 밖");

    let mut w = kongi_world();
    w.step(&press);
    let near = w.player.pos + vec2(w.player.radius() + 9.0, 0.0);
    w.enemies.push(Enemy::new(Kind::FieldMouse, near));
    let hp = w.enemies[0].hp;
    for _ in 0..80 {
        w.step(&Actions::default());
        if w.player.state == player::State::Free {
            break;
        }
    }
    assert_eq!(w.player.state, player::State::Free);
    assert_eq!(w.enemies[0].hp, hp, "제자리 펴기는 피해가 없다");
}

/// 밀쳐내기(0090): 둘레의 잡몹은 피해 없이 바깥으로 밀리고 멈춘다. 가까울수록 세다. 이미 맞은 적·보스·멀리 있는 적은 그대로.
#[test]
fn emerge_pushes_nearby_mobs_outward_without_damage() {
    let o = vec2(100.0, 100.0);
    let mut es = vec![
        Enemy::new(Kind::FieldMouse, o + vec2(30.0, 0.0)),
        Enemy::new(Kind::FieldMouse, o + vec2(0.0, -44.0)),
        Enemy::new(Kind::FieldMouse, o + vec2(90.0, 0.0)),
        Enemy::new(Kind::Chief, o + vec2(-30.0, 0.0)),
        Enemy::new(Kind::FieldMouse, o + vec2(10.0, 0.0)),
    ];
    es[4].last_hit_by = 7; // 솟구치기에 이미 맞은 적
    let hp: Vec<i32> = es.iter().map(|e| e.hp).collect();
    emerge_push(&mut es, o, vec2(1.0, 0.0), 7, t::EMERGE_PUSH_RADIUS);
    assert!(
        es[0].vel.x > 0.0 && es[0].vel.y.abs() < 1e-3,
        "오른쪽 적은 오른쪽으로"
    );
    assert!(es[1].vel.y < 0.0, "위쪽 적은 위로");
    assert!(es[0].vel.length() > es[1].vel.length(), "가까울수록 세게");
    assert_eq!(es[2].vel, Vec2::ZERO, "반지름 밖은 그대로");
    assert_eq!(es[3].vel, Vec2::ZERO, "보스는 버틴다");
    assert_eq!(es[4].vel, Vec2::ZERO, "이미 맞은 적은 또 밀지 않는다");
    for (e, h) in es.iter().zip(hp) {
        assert_eq!(e.hp, h, "밀쳐내기는 피해가 없다");
    }
    assert!(matches!(es[0].state, crate::enemy::State::Stunned { .. }));
}

/// 부술 수 있는 것(0175): 공격이 닿으면 빠지고 막던 자리가 풀리며 소리·흙덩이, 닿지 않으면 그대로. 꿈에서는 빈손.
#[test]
fn breakables_break_on_a_strike_and_stop_blocking() {
    use crate::combat::{Shape, StrikeKind};
    use crate::room::{Breakable, Prop};
    let mut w = World::new();
    let c = w.player.pos + vec2(24.0, 0.0);
    let rect = Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0);
    w.room.add_prop(Prop {
        rect,
        kind: PropKind::Breakable(Breakable::RockPile),
    });
    assert!(w.room.solids.contains(&rect), "소품은 막는다");
    let strike = |at: Vec2| Strike {
        id: 9,
        kind: StrikeKind::Claw(0),
        shape: Shape::Circle { center: at, r: 4.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    };
    let brk = |w: &World| {
        w.room
            .props
            .iter()
            .filter(|p| matches!(p.kind, PropKind::Breakable(_)))
            .count()
    };
    w.prop_break(&strike(c + vec2(40.0, 0.0)));
    assert_eq!(brk(&w), 1, "안 닿으면 그대로");
    let fx_before = w.juice.fx.len();
    w.prop_break(&strike(c + vec2(6.0, 0.0)));
    assert_eq!(brk(&w), 0, "깨졌다");
    assert!(!w.room.solids.contains(&rect), "막던 자리가 풀린다");
    assert!(w.juice.audio.played(sfx::Id::Break));
    assert!(w.juice.fx.len() > fx_before, "흙덩이·먼지");
    assert_eq!(w.stats.broken, 1);
    // 꿈: 빈손. 여러 번 깨도 떨어지는 게 없다(첫 번째 것이 운으로 떨어뜨린 건 치운다).
    w.loot.clear();
    w.dream = true;
    for _ in 0..30 {
        w.room.add_prop(Prop {
            rect,
            kind: PropKind::Breakable(Breakable::Mound),
        });
        w.prop_break(&strike(c));
    }
    assert!(w.loot.is_empty(), "꿈에서는 아무것도 안 나온다");
    // 깨어서는 운에 따라 나온다(서른 번이면 거의 확실히 하나는).
    w.dream = false;
    for _ in 0..30 {
        w.room.add_prop(Prop {
            rect,
            kind: PropKind::Breakable(Breakable::Mound),
        });
        w.prop_break(&strike(c));
    }
    assert!(!w.loot.is_empty(), "운에 따라 소모품");
}

/// 몰래 다가간 첫 타(2장 ◆1 m1-r-sneak): 들판에서 자는 적은 `SNEAK_MUL`배로 맞고, 깨어 있으면 그대로. 1장(들판 밖)은 늘 그대로.
#[test]
fn sneak_hit_on_a_sleeping_foe_in_the_wild_counts_double() {
    use crate::combat::{Shape, StrikeKind};
    let hit = |w: &mut World, asleep: bool| {
        w.enemies.clear();
        let at = w.player.pos + vec2(12.0, 0.0);
        let mut e = Enemy::new(Kind::Dummy, at);
        e.asleep = asleep;
        let hp = e.hp;
        w.enemies.push(e);
        let s = Strike {
            id: 7,
            kind: StrikeKind::Claw(0),
            shape: Shape::Circle { center: at, r: 6.0 },
            damage: 1,
            knockback: 0.0,
            stun: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: false,
            src: 0,
        };
        let mut deaths = Vec::new();
        w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
        hp - w.enemies[0].hp
    };
    let mut w = World::wild(crate::wild::HILL, None);
    assert_eq!(hit(&mut w, true), t::SNEAK_MUL, "들판에서 자는 적");
    assert_eq!(hit(&mut w, false), 1, "깨어 있는 적");
    let mut cave = World::new();
    assert_eq!(hit(&mut cave, true), 1, "1장(들판 밖)은 그대로");
}

/// 2장 T3 동행(0331 m1-r-auto): 혼자서는 플레이어가 맞힌 적을 한 번 이어 찰 뿐이고, 함께 치기는 손 칸이 가득할 때
/// 동행 곁에서 특기 버튼으로만 — 곁이 아니면 특기 입력을 먹지 않는다(평소 필살기).
#[test]
fn companion_follows_up_and_together_needs_the_button_beside() {
    use crate::combat::{Shape, StrikeKind};
    use crate::wild::Companion;
    let setup = |foes: &[Vec2], beside: bool| {
        let mut w = World::wild(crate::wild::HILL, None);
        w.enemies.clear();
        w.no_damage = true;
        let p = crate::map::cell_center(8, 22);
        w.player.pos = p;
        w.player.prev_pos = p;
        w.player.facing = vec2(1.0, 0.0);
        let c_at = if beside {
            Companion::post(p, vec2(1.0, 0.0))
        } else {
            p + vec2(-60.0, 0.0)
        };
        w.companion = Some(Companion::new(Who::Momo, c_at));
        for &f in foes {
            let mut e = Enemy::new(Kind::FieldMouse, p + f);
            e.knotted = true; // 실뜨기가 첫 틱에 체력을 다시 채우지 않게
            w.enemies.push(e);
        }
        w
    };
    let hp0 = Enemy::new(Kind::FieldMouse, Vec2::ZERO).hp;
    // 이어 치기: 내가 1을 맞히면 동행이 곧 1을 더 찬다(한 번 — 다시 하기까지 `COMP_FOLLOW_CD`).
    let mut w = setup(&[vec2(14.0, 0.0)], true);
    let at = w.enemies[0].pos;
    let s = Strike {
        id: 3,
        kind: StrikeKind::Claw(0),
        shape: Shape::Circle { center: at, r: 6.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.6,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    };
    let mut deaths = Vec::new();
    w.resolve_strike(s, w.player.pos, vec2(1.0, 0.0), false, &mut deaths);
    assert_eq!(w.enemies[0].hp, hp0 - 1);
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert_eq!(
        w.enemies[0].hp,
        hp0 - 1 - t::COMP_FOLLOW_DMG,
        "동행의 이어 치기"
    );
    // 박자 밖의 타도·동행의 이어 치기도 손 칸을 조금 채운다(0379), 곁에 있는 동안도 조금씩.
    let want = t::HAND_HIT + t::HAND_FOLLOW;
    assert!(
        w.hand.fill >= want && w.hand.fill < want + t::HAND_IDLE,
        "맞힌 타 + 이어 치기 + 반 초: {}",
        w.hand.fill
    );
    // 받아치기는 손 칸을 크게 채운다.
    for _ in 0..3 {
        w.together_on_parry();
    }
    assert!(w.hand.full());

    // 가만히 있어도 찬다 — 그러나 난사할 만큼은 아니다(0379): 40초엔 아직, 46초엔 가득.
    let mut w = setup(&[], true);
    for _ in 0..(40.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(!w.hand.full() && w.hand.fill > 0.8, "{}", w.hand.fill);
    for _ in 0..(6.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.hand.full());

    // 함께 치기: 곁에서 특기 버튼 → 둘레 적을 띄웠다가 모모가 차 날린다. 손 칸은 비고 특기 입력은 먹힌다.
    let foes = [vec2(20.0, 0.0), vec2(0.0, 24.0), vec2(-18.0, -12.0)];
    let mut w = setup(&foes, true);
    w.hand.fill = 1.0;
    w.player.sp = t::SP_MAX;
    let press = Actions {
        special: true,
        ..Default::default()
    };
    w.tick(&press);
    assert_eq!(w.hand.fill, 0.0);
    assert!(w.player.sp_full(), "평소 필살기는 나가지 않았다");
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    for e in &w.enemies {
        assert_eq!(e.hp, hp0 - t::TOGETHER_DMG, "차올려 받기");
    }

    // 곁이 아니면: 손 칸은 그대로, 적도 그대로(특기 입력은 평소 필살기로 간다).
    let mut w = setup(&foes, false);
    w.hand.fill = 1.0;
    w.tick(&press);
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert!(w.hand.full());
    assert!(w.enemies.iter().all(|e| e.hp == hp0));
}

/// 물가 숲의 동행 콩이(0378): 동행은 제 몸의 수를 쓴다 — 함께 치기는 "굴려 보내기": 곁에서 특기 버튼 → 콩이가 앞에서
/// 몸을 말고, 맞은 공이 보는 쪽으로 굴러 길 위의 적을 한 번씩 밀고 벽에서 멎는다. 길 밖의 적은 그대로.
#[test]
fn kongi_companion_rolls_along_the_lane_once_per_foe() {
    use crate::wild::{Companion, ROLL_ID_BASE};
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    w.no_damage = true;
    let p = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(Companion::new(
        Who::Kongi,
        Companion::post(p, vec2(1.0, 0.0)),
    ));
    for f in [
        vec2(30.0, 0.0),
        vec2(60.0, 3.0),
        vec2(90.0, -3.0),
        vec2(40.0, 36.0),
    ] {
        let mut e = Enemy::new(Kind::FieldMouse, p + f);
        e.knotted = true;
        e.hp = 20;
        e.max_hp = 20;
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.player.sp = t::SP_MAX;
    w.tick(&Actions {
        special: true,
        ..Default::default()
    });
    assert_eq!(w.hand.fill, 0.0);
    assert!(w.player.sp_full(), "평소 필살기는 나가지 않았다");
    assert!(w.companion.unwrap().busy(), "콩이가 몸을 만다");
    let mut far = p.x;
    for _ in 0..90 {
        w.tick(&Actions::default());
        far = far.max(w.companion.unwrap().pos.x);
        if !w.companion.unwrap().busy() {
            break;
        }
    }
    assert!(!w.companion.unwrap().busy(), "벽에서 멎었다");
    assert!(far > p.x + 100.0, "보는 쪽으로 멀리 굴렀다: {}", far - p.x);
    assert_eq!(w.stats.together, 1);
    for (i, e) in w.enemies.iter().enumerate() {
        if i < 3 {
            assert_eq!(
                e.last_hit_by,
                ROLL_ID_BASE | 1,
                "길 위의 적 {i}은 한 번 맞았다"
            );
            assert!(e.hp <= 20 - t::TOGETHER_DMG);
            assert!(
                e.pos.x > p.x + 30.0 + i as f32 * 30.0,
                "굴러 가는 쪽으로 밀렸다"
            );
        } else {
            assert_eq!(e.hp, 20, "길 밖의 적은 그대로");
        }
    }
}

/// 동행 콩이(0378)는 `weir` 끝부터 물가 숲에 — 둑 허리 끝 디딤돌 자리 곁(같은 높이)에 오면 먼저 가서 앉아 들판의 사람(말린
/// 콩이)이 되고(오르기는 그 콩이에게 말을 걸어서, 0371), 멀어지면 다시 동행으로 걷는다 — 콩이가 둘 보이지 않는다.
#[test]
fn kongi_companion_sits_as_the_step_and_never_doubles() {
    use crate::lore::{Folk, Lore};
    use crate::ventures;
    let mut prof = crate::profile::Profile::default();
    for id in ["dry", "jam", "ferry", "weir"] {
        ventures::start(&mut prof, ventures::get(id).unwrap());
        ventures::finish(&mut prof, ventures::get(id).unwrap());
    }
    assert_eq!(
        crate::lore::companion_at(crate::atlas::WATER, &Lore::of(&prof)),
        Some(Who::Kongi)
    );
    let mut w = World::wild(crate::wild::DAM, Some('g'));
    w.adv.lore = Lore::of(&prof);
    w.enemies.clear();
    let step = w.wild_mark(crate::lore::KONGI_STEP).unwrap();
    w.player.pos = step + vec2(-24.0, 0.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    assert_eq!(
        w.companion.map(|c| c.who),
        Some(Who::Kongi),
        "기록대로 선다"
    );
    let kongis = |w: &World| {
        w.folk_here()
            .iter()
            .filter(|(f, _)| *f == Folk::Kongi)
            .count()
    };
    for _ in 0..120 {
        w.tick(&Actions::default());
    }
    assert!(w.companion_seated(), "디딤돌 자리에 앉았다");
    assert_eq!(kongis(&w), 1, "앉은 콩이는 들판의 사람으로 하나");
    // 둑 밑으로 내려가면(다른 높이) 다시 동행 — 디딤돌 자리의 콩이는 없다.
    let below = crate::map::cell_center(30, 20);
    w.player.pos = below;
    w.player.prev_pos = below;
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert!(!w.companion_seated());
    assert_eq!(kongis(&w), 0, "동행으로 걷는 동안은 서 있는 콩이가 없다");
}

/// 나루의 밤 셋째 토막(0366): 섬에 들면 구멍이 열리고(장면 알림), 열린 구멍은 물것을 솟게 하고 물기둥을 쏘며,
/// 한 스윙은 한 구멍을 한 번 메운다. 셋 다 막으면 솟은 것은 흩어지고 날이 샌다 — 그 뒤 섬 기슭의 배는 나루의 선착으로.
/// 기슭(나루 쪽)에 남았으면 밤 동안 선착에서 섬으로 건너간다(갇히지 않게).
#[test]
fn ferry_isle_seeps_open_spawn_gush_and_bring_dawn() {
    use crate::adventure::AdvEvent;
    use crate::combat::{Shape, Strike, StrikeKind};
    use crate::lore::Lore;
    use crate::ventures::{self, Fact};
    let mut p = crate::profile::Profile::default();
    for id in ["dry", "jam"] {
        ventures::start(&mut p, ventures::get(id).unwrap());
    }
    ventures::finish(&mut p, ventures::get("jam").unwrap());
    assert!(crate::lore::record_ferry_night(&mut p));
    assert!(crate::lore::record_ferry_part(&mut p, 1));
    assert!(crate::lore::record_ferry_part(&mut p, 2));
    let mut w = World::wild(crate::wild::FERRY, Some('3'));
    w.adv.lore = Lore::of(&p);
    w.player.hp = 999;
    let holes: Vec<Vec2> = w
        .seeps
        .as_ref()
        .expect("섬의 구멍")
        .holes
        .iter()
        .map(|h| h.at)
        .collect();
    assert_eq!(holes.len(), 3);
    assert!(w.boat_near().is_none(), "밤엔 섬의 배로 못 간다");
    w.adv.events.clear();
    w.tick(&Actions::default());
    assert!(
        w.adv.events.contains(&AdvEvent::SeepOpen),
        "섬에 들면 열린다"
    );
    assert!(w.seeps.as_ref().unwrap().live());
    // 물것이 구멍에서 솟는다(땅에서 솟기 — 나타나는 동안 안 맞는다).
    for _ in 0..((t::SEEP_SPAWN_FIRST + 0.1) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    let born: Vec<&Enemy> = w
        .enemies
        .iter()
        .filter(|e| holes.contains(&e.origin))
        .collect();
    assert!(!born.is_empty(), "구멍에서 솟았다");
    assert!(born
        .iter()
        .all(|e| matches!(e.kind, Kind::Crayfish | Kind::Strider)));
    // 물기둥: 구멍 곁에 서 있으면 솟구칠 때 맞는다.
    let h0 = holes[0];
    let mut hit = false;
    for _ in 0..((t::SEEP_GUSH_EVERY + 1.0) / t::TICK_DT) as usize {
        w.enemies.retain(|e| !holes.contains(&e.origin));
        w.player.pos = h0 + vec2(8.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.tick(&Actions::default());
        if w.player.hp < 999 {
            hit = true;
            break;
        }
    }
    assert!(hit, "물기둥에 맞는다");
    // 메우기: 한 스윙은 한 번만, 센 타는 둘.
    let strike = |id: u32, kind: StrikeKind, at: Vec2| Strike {
        id,
        kind,
        shape: Shape::Circle { center: at, r: 4.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    };
    let fill = |w: &World, i: usize| w.seeps.as_ref().unwrap().holes[i].fill;
    w.plug_seeps(&strike(
        100,
        StrikeKind::Claw(0),
        holes[0] + vec2(40.0, 0.0),
    ));
    assert_eq!(fill(&w, 0), 0, "안 닿으면 그대로");
    w.plug_seeps(&strike(101, StrikeKind::Claw(0), holes[0]));
    w.plug_seeps(&strike(101, StrikeKind::Claw(0), holes[0]));
    assert_eq!(fill(&w, 0), 1, "한 스윙은 한 번");
    w.plug_seeps(&strike(102, StrikeKind::Heavy, holes[0]));
    assert!(w.seeps.as_ref().unwrap().holes[0].plugged(), "강타는 흙 둘");
    w.plug_seeps(&strike(103, StrikeKind::Heavy, holes[1]));
    w.plug_seeps(&strike(104, StrikeKind::Claw(1), holes[1]));
    assert!(!w.seeps.as_ref().unwrap().done());
    w.adv.events.clear();
    for id in 105..108 {
        w.plug_seeps(&strike(id, StrikeKind::Claw(0), holes[2]));
    }
    assert!(w.seeps.as_ref().unwrap().done(), "셋 다 막혔다");
    assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::Dawn)));
    assert!(w.boat_isle);
    assert!(
        w.enemies.iter().all(|e| !holes.contains(&e.origin)),
        "솟은 것은 흩어진다"
    );
    // 날이 샌다(앱이 `ferry`를 끝냄): 섬 기슭의 배로 나루의 선착에.
    assert_eq!(
        ventures::finish_on(&mut p, crate::atlas::WATER, Fact::Dawn).map(|v| v.id),
        Some("ferry")
    );
    w.adv.lore = Lore::of(&p);
    w.enemies.clear();
    let boat = w.isle_boat_at().unwrap();
    // 긴 배(0496)는 물 쪽으로 나가 있다: 배 끝이 내려선 자리(`3`)의 몸에 닿지 않고, 풀밭 끝 칸에 서서 오른다.
    let shore = w.wild_mark('3').unwrap();
    let r = crate::tuning::PLAYER_RADIUS;
    assert!(
        boat.x + crate::tuning::BOAT_HALF.0 + 6.0 <= shore.x - r,
        "배 끝이 내려선 자리를 덮지 않는다"
    );
    let stand = shore + vec2(-crate::map::TILE, 0.0);
    assert!(!w.room.is_solid(stand, r), "풀밭 끝 칸에 설 수 있다");
    w.player.pos = stand;
    assert!(w.boat_near().is_some(), "풀밭 끝에서 배에 닿는다");
    // 버튼이 실제로 배를 잡는다: 배에 닿는 설 수 있는 자리 어디서든 미루(배 뒤쪽에 앉았다)가 아니라 "배에 오르기".
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Boat),
        "풀밭 끝"
    );
    let mut spots = 0;
    for dy in -40..=40 {
        for dx in -80..=40 {
            let q = boat + vec2(dx as f32, dy as f32);
            if w.room.is_solid(q, r) {
                continue;
            }
            w.player.pos = q;
            if w.boat_near().is_some() {
                spots += 1;
                assert_eq!(
                    w.interactable(),
                    Some(crate::adventure::Interact::Boat),
                    "{dx},{dy}"
                );
            }
        }
    }
    assert!(spots > 200, "배에 닿는 자리가 넉넉하다({spots})");
    w.player.pos = boat + vec2(6.0, 0.0);
    assert!(w.boat_near().is_some(), "날이 새면 섬의 배에 오른다");
    w.take_boat();
    let way = w.adv.way.expect("나루로");
    assert_eq!(
        (way.to, way.arrive),
        (crate::wild::Spot::Region(crate::wild::FERRY), Some('4'))
    );
    assert!(
        w.folk_here()
            .iter()
            .any(|(f, q)| *f == crate::lore::Folk::Miru && q.distance(boat) < 24.0),
        "미루가 섬의 배에 걸터앉아 있다"
    );
    // 밤 동안 나루 쪽 기슭에 남았으면(이어하기가 그 앞을 적었다) 선착에서 섬으로 건너간다.
    let mut q = crate::profile::Profile::default();
    for id in ["dry", "jam"] {
        ventures::start(&mut q, ventures::get(id).unwrap());
    }
    ventures::finish(&mut q, ventures::get("jam").unwrap());
    crate::lore::record_ferry_night(&mut q);
    crate::lore::record_ferry_part(&mut q, 2);
    let mut m = World::wild(crate::wild::FERRY, Some('2'));
    m.adv.lore = Lore::of(&q);
    let pier = m.errand_marks(crate::wild::BOAT_MARK)[0];
    m.player.pos = pier + vec2(-6.0, 0.0);
    assert!(m.boat_near().is_some());
    m.take_boat();
    assert_eq!(m.adv.way.and_then(|w| w.arrive), Some('3'));
}

/// 섬 서쪽 기슭에 내려서면(0496 붙임) 포포는 얹힌 배 위가 아니라 뭍 쪽에 선다 — 다른 자리에서는 늘 서쪽 뒤.
#[test]
fn popo_does_not_stand_on_the_isle_boat() {
    let half = crate::tuning::BOAT_HALF.0 + 6.0;
    let w = World::wild(crate::wild::FERRY, Some('3'));
    let boat = w.isle_boat_at().unwrap();
    let n = w.npc.as_ref().unwrap().pos;
    assert!((n.x - boat.x).abs() > half + 6.0, "배 몸 밖에 선다");
    assert!(n.x > w.player.pos.x, "뭍 쪽(동쪽)에");
    assert!(!w.room.is_solid(n, 4.0), "설 수 있는 칸");
    // 배로 건너와도(떠내려가는 배 → 섬) 같다.
    let mut d = World::wild(crate::wild::DRIFT, None);
    d.adv.way = Some(crate::wild::Way {
        mark: ' ',
        to: crate::wild::Spot::Region(crate::wild::FERRY),
        arrive: Some('3'),
    });
    d.take_way();
    let n = d.npc.as_ref().unwrap().pos;
    assert!((n.x - d.isle_boat_at().unwrap().x).abs() > half + 6.0);
    // 섬에서 쓰러져 다시 서도, 그 자리를 이어 해도 같다(`wild_respawn`).
    let shore = d.wild_mark('3').unwrap();
    d.adv.save_pos = shore;
    d.npc.as_mut().unwrap().pos = shore;
    d.wild_respawn();
    let n = d.npc.as_ref().unwrap().pos;
    assert!(
        (n.x - d.isle_boat_at().unwrap().x).abs() > half + 6.0,
        "다시 서도 배 몸 밖"
    );
    assert!(n.x > shore.x, "뭍 쪽(동쪽)에");
    let mut e = World::wild(crate::wild::WATERWOOD, None);
    e.resume_outing(crate::wild::FERRY, shore, crate::village::State::default());
    let n = e.npc.as_ref().unwrap().pos;
    assert_eq!(e.player.pos, shore);
    assert!(
        (n.x - e.isle_boat_at().unwrap().x).abs() > half + 6.0,
        "이어 해도 배 몸 밖"
    );
    // 선착에 내려서면 서쪽 뒤 그대로 — 거기서 다시 서도.
    let mut w = World::wild(crate::wild::FERRY, Some('4'));
    let n = w.npc.as_ref().unwrap().pos;
    assert_eq!(n, w.player.pos + vec2(-24.0, 4.0));
    w.wild_respawn();
    let n = w.npc.as_ref().unwrap().pos;
    assert_eq!(n, w.adv.save_pos + vec2(-24.0, 4.0));
}

/// 장대로 모는 나룻배(T5, 0367): 나루의 밤이 끝나면 못의 선착 곁에 배 — 타고 몰고(포포는 뱃머리에), 댈 곳에서 내린다.
/// 타고 있는 동안은 물결도 적도 닿지 않는다.
#[test]
fn ferry_pond_boat_boards_sails_and_lands() {
    use crate::{lore::Lore, ventures};
    let mut p = crate::profile::Profile::default();
    for id in ["dry", "jam", "ferry"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
    }
    let mut w = World::wild(crate::wild::FERRY, Some('4'));
    w.adv.lore = Lore::of(&p);
    w.enemies.clear();
    w.tick(&Actions::default());
    let boat = w.pilot.expect("날이 샌 뒤 못에 배");
    assert!(!w.aboard);
    let home = *w
        .docks
        .iter()
        .find(|d| d.at == boat.pos)
        .expect("댈 곳에 매여 있다");
    assert!(
        home.land.distance(w.player.pos) <= 5.0 * crate::map::TILE,
        "든 자리 곁"
    );
    // 오르기.
    w.player.pos = home.land;
    assert_eq!(w.interactable(), Some(crate::adventure::Interact::Boat));
    w.use_boat();
    assert!(w.aboard);
    // 동쪽으로 몬다: 플레이어는 배와 함께, 포포는 배 위.
    let right = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    for _ in 0..90 {
        w.tick(&right);
    }
    let p1 = w.pilot.unwrap();
    assert!(p1.pos.x > home.at.x + 60.0, "배가 간다 {}", p1.pos);
    // 둘이 탔으니 모는 이는 고물 쪽 자리(0496).
    let seat = crate::wild::Pilot::seat(p1.pos, p1.face_left, false).0;
    assert!(w.player.pos.distance(seat) < 0.01, "탄 이는 배 위");
    assert!((w.player.pos.x - p1.pos.x).abs() < t::BOAT_HALF.0);
    assert!(
        w.npc.as_ref().unwrap().pos.distance(p1.pos) < 14.0,
        "포포도 배 위"
    );
    // 물결이 와도 닿지 않는다.
    let hp0 = w.player.hp;
    w.hazards
        .waves
        .push(Wave::ripple(w.player.pos + vec2(20.0, 0.0), true));
    for _ in 0..60 {
        w.tick(&Actions::default());
    }
    assert_eq!(w.player.hp, hp0, "배 위엔 닿지 않는다");
    // 댈 곳이 아니면 내릴 수 없다.
    assert!(w.boat_near().is_none());
    // 서쪽으로 돌아와 선착에 댄다.
    let left = Actions {
        move_dir: vec2(-1.0, 0.0),
        ..Default::default()
    };
    for _ in 0..600 {
        if w.boat_near().is_some() {
            break;
        }
        w.tick(&left);
    }
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Boat),
        "댈 곳에서 내린다"
    );
    w.adv.events.clear();
    w.use_boat();
    assert!(!w.aboard);
    let i = w.docks.iter().position(|d| d.at == home.at).unwrap();
    assert!(
        w.adv
            .events
            .contains(&crate::adventure::AdvEvent::Docked(i)),
        "내린 댈 곳을 알린다(발자국 0369)"
    );
    assert_eq!(w.player.pos, home.land);
    assert_eq!(w.pilot.unwrap().pos, home.at, "배는 댈 곳에 매인다");
    w.tick(&Actions::default());
    assert!(w.player.pos.distance(home.land) < 2.0, "걷는 땅에 선다");
}

/// 나들이 이어하기에 쓰는 두 기록(런 + 프로필)을 함께 검증한다. 배운 손·선착은 프로필이 정본이다.
#[test]
fn revisiting_walkers_keep_their_learned_hand_and_dock_record() {
    use crate::{atlas, equipment::Character, hands, lore, profile::Profile, suspend::RunSave};
    let mut profile = crate::walkers::tests::story_until("lift");
    profile.set(crate::profile::key::C2_OPEN);
    profile.set(lore::HOME_KEY);
    profile.set(lore::WATER_HOME_KEY);
    profile.set(lore::DOCK_KEYS[0]);
    profile.set(lore::DOCK_KEYS[3]);
    profile.set_count(hands::KEY, 3); // 수수, 두 걷는 이의 손이 아니다.
    let profile = Profile::decode(&profile.encode()).unwrap();
    for ch in [Character::Momo, Character::Doto] {
        let lore = lore::Lore::of(&profile).walked_by(ch);
        assert!(crate::walkers::may_walk(ch, atlas::WATER, &lore));
        let spot = World::wild(crate::wild::FERRY, Some('4')).player.pos;
        let save = RunSave {
            character: ch.def().code,
            outing: Some((crate::wild::FERRY as u32, spot.x as u32, spot.y as u32)),
            ..RunSave::default()
        };
        let save =
            RunSave::from_profile(&Profile::decode(&save.to_profile().encode()).unwrap()).unwrap();
        let walker = Character::from_code(save.character);
        assert_eq!(walker, ch);
        let mut w = World::new();
        w.character = walker;
        w.player.kit = walker;
        w.adv.lore = lore;
        w.learned_hand = hands::held(&profile, walker).map(|i| hands::HANDS[i].who);
        let (r, x, y) = save.outing.unwrap();
        w.resume_outing(
            r as usize,
            vec2(x as f32, y as f32),
            crate::village::State::of(&profile, walker),
        );
        assert_eq!(w.character, walker);
        assert_eq!(w.player.pos, spot);
        assert_eq!(w.learned_hand, Some(Who::Susu));
        let docks = crate::journal::goal("c2_docks").unwrap();
        assert_eq!(docks.progress(&profile), 2);
        assert!(!docks.done(&profile));
    }
}

#[test]
fn popo_only_leads_to_walkable_exits() {
    use crate::{equipment::Character, lore, profile::Profile, ventures, wild};
    let mark = |w: &World, to| {
        w.way_marks
            .iter()
            .find(|(way, _)| way.to == wild::Spot::Region(to))
            .copied()
            .unwrap()
    };
    // 물가 숲은 풀렸지만 정원은 아직. 다른 걷는 이에게만 숨은 물길이 막힌다.
    let mut record = crate::walkers::tests::story_until("pillar");
    record.set(lore::HOME_KEY);
    record.set(lore::WATER_HOME_KEY);
    let mut pond = World::wild(wild::FERRY, None);
    let (shortcut, at) = mark(&pond, wild::DITCH);
    let (_, up) = mark(&pond, wild::WATERWOOD);
    for walker in [Character::Momo, Character::Doto] {
        pond.character = walker;
        pond.adv.lore = lore::Lore::of(&record).walked_by(walker);
        assert!(!pond.walker_may_take(&shortcut));
        assert!(!pond.sights().contains(&at));
        assert!(pond.sights().contains(&up), "같은 물가 숲의 길은 안내한다");
    }
    pond.character = Character::Mole;
    pond.adv.lore = lore::Lore::of(&record).walked_by(pond.character);
    assert!(pond.walker_may_take(&shortcut));
    assert!(pond.sights().contains(&at));
    pond.trail.behind = Some(at);
    assert!(
        !pond.sights().contains(&at),
        "방금 건너온 길은 앞서 가지 않는다"
    );

    // 수관 사다리는 연결 자리를 다 묶으면서 열린다. 그때 캐시의 자리도 바로 안내한다.
    let mut canopy = World::wild(wild::BOUGHS, None);
    let (_, ladder) = mark(&canopy, wild::TOP);
    assert!(!canopy.sights().contains(&ladder));
    let mut record = Profile::default();
    ventures::finish(&mut record, ventures::get("knots").unwrap());
    canopy.adv.lore = lore::Lore::of(&record);
    assert!(canopy.sights().contains(&ladder));

    let mut pass = World::wild(wild::PASS, None);
    let exits = pass.way_marks.iter().map(|(_, at)| *at).collect::<Vec<_>>();
    assert!(!exits.is_empty() && exits.iter().all(|at| pass.sights().contains(at)));
    pass.pass.as_mut().unwrap().phase = 1;
    assert!(exits.iter().all(|at| !pass.sights().contains(at)));
    pass.pass.as_mut().unwrap().calm = true;
    assert!(exits.iter().all(|at| pass.sights().contains(at)));
}

/// 수위(0370): 둑 허리의 찬 물 묶음은 막고, 물목을 치면 물결 뒤 빠져 걷게 된다. 다시 치면 차오르며
/// 그 위에 선 플레이어를 가장 가까운 마른 칸으로 민다.
#[test]
fn dam_waist_latch_drains_and_refills_the_basin() {
    use crate::combat::{Shape, Strike, StrikeKind};
    let mut w = World::wild(crate::wild::DAM, Some('5'));
    w.player.hp = 999;
    let s = w.sluices.clone().expect("둑 허리에 물 묶음");
    let cell = s.basins[0].cells[4];
    assert!(w.room.is_solid(cell, 2.0), "찬 물은 막는다");
    let strike = |id: u32, at: Vec2| Strike {
        id,
        kind: StrikeKind::Claw(0),
        shape: Shape::Circle { center: at, r: 6.0 },
        damage: 1,
        knockback: 0.0,
        stun: 0.0,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        burr: 0.0,
        crush: false,
        src: 0,
    };
    let latch = s.latches[0].at;
    w.hit_latches(&strike(1, latch));
    let ticks = |w: &mut World, secs: f32| {
        for _ in 0..(secs / t::TICK_DT) as usize {
            w.player.pos = latch + vec2(-20.0, 0.0);
            w.player.prev_pos = w.player.pos;
            w.tick(&Actions::default());
        }
    };
    ticks(&mut w, t::SLUICE_TURN - 0.2);
    assert!(w.room.is_solid(cell, 2.0), "다 빠지기 전엔 막는다");
    ticks(&mut w, 0.4);
    assert!(!w.room.is_solid(cell, 2.0), "빠진 바닥은 걷는다");
    // 다시 친다(새 스윙) — 빠진 묶음 한가운데 서 있으면 물결 뒤 마른 칸으로 밀려난다.
    w.hit_latches(&strike(2, latch));
    for _ in 0..((t::SLUICE_WARN + 0.1) / t::TICK_DT) as usize {
        if w.room.is_solid(cell, 2.0) {
            break;
        }
        w.player.pos = cell;
        w.player.prev_pos = cell;
        w.tick(&Actions::default());
    }
    assert!(
        w.room.is_solid(cell, 2.0),
        "차는 묶음은 물결이 끝나면 막는다"
    );
    assert!(!s.basins[0]
        .cells
        .iter()
        .any(|c| (w.player.pos - *c).abs().max_element() < 8.0));
    assert!(!w.room.is_solid(w.player.pos, 5.0), "밀려난 자리는 마른 칸");
    assert!(w.player.pos.distance(cell) < 48.0, "가까운 곳으로");
}

/// 둑 오르기(0371): 콩이를 디딤돌로 둑 위(`j`)에 오르면 `Fact::Climbed`가 한 번 나가고, 그 사실이 있으면
/// 둑 허리의 물 묶음은 다 빠진 채로 짓는다 — 허리 서쪽(`5`)에서 둑 밑까지 걸어 내려간다.
#[test]
fn climbing_the_weir_reports_once_and_leaves_the_waist_dry() {
    use crate::ventures::Fact;
    let mut w = World::wild(crate::wild::DAM, Some('5'));
    w.climb_weir();
    let top = w.wild_mark(crate::lore::KONGI_TOP).unwrap();
    assert_eq!(w.player.pos, top);
    let climbed = |w: &World| {
        w.adv
            .events
            .iter()
            .filter(|e| matches!(e, crate::adventure::AdvEvent::Venture(Fact::Climbed)))
            .count()
    };
    assert_eq!(climbed(&w), 1);
    let mut w = World::wild(crate::wild::DAM, Some('5'));
    let waist = w.player.pos;
    let bottom = w.wild_mark('1').unwrap();
    let to_bottom = crate::chase::Flow::build(&w.room, bottom).unwrap();
    assert!(
        !to_bottom.reaches(waist),
        "물이 찬 동안 허리 서쪽은 막혀 있다"
    );
    w.adv.facts.push((crate::wild::DAM, Fact::Climbed));
    w.apply_facts();
    assert!(
        w.sluices.as_ref().unwrap().full_cells().next().is_none(),
        "다 빠졌다"
    );
    let to_bottom = crate::chase::Flow::build(&w.room, bottom).unwrap();
    assert!(
        to_bottom.reaches(waist),
        "빠진 허리를 지나 턱으로 둑 밑까지"
    );
    w.climb_weir();
    assert_eq!(climbed(&w), 0, "이미 오른 둑은 다시 알리지 않는다");
}

/// 받아치기는 먼저 닿는 공격 쪽을 본다(0375, Knellroot 0360을 옮김): 등 뒤에서 돌진해 오는 쥐가 창 안에 닿으면 공격을
/// 누른 순간 그쪽으로 돌아 받아친다. 창 밖이면 돌지 않는다. 둘이면 먼저 닿는 쪽.
#[test]
fn parry_turns_to_the_soonest_blow_in_reach() {
    use crate::enemy::State;
    let right = vec2(1.0, 0.0);
    let charge_from = |w: &mut World, dir: Vec2, eta: f32| {
        let p = w.player.pos;
        w.spawn_mob(Kind::FieldMouse, p);
        let e = w.enemies.last_mut().unwrap();
        let gap = w.player.radius() + e.radius() + e.sp().dash_speed * eta;
        e.pos = p + dir * gap;
        e.state = State::Charge {
            time: 0.0,
            dir: -dir,
        };
    };
    let press = Actions {
        attack: true,
        ..Default::default()
    };

    // 등 뒤(왼쪽)에서 곧 닿는 돌진 → 돌아서 받아친다.
    let mut w = World::new();
    w.enemies.clear();
    w.player.facing = right;
    charge_from(&mut w, -right, 0.05);
    w.tick(&press);
    assert!(
        w.player.facing.dot(-right) > 0.99,
        "돌아섰다 {:?}",
        w.player.facing
    );
    for _ in 0..12 {
        w.tick(&Actions::default());
    }
    assert!(
        matches!(w.enemies[0].state, State::Stunned { .. }),
        "받아쳤다 {:?}",
        w.enemies[0].state
    );

    // 아직 먼 돌진(창 밖) → 돌지 않는다.
    let mut w = World::new();
    w.enemies.clear();
    w.player.facing = right;
    charge_from(&mut w, -right, 0.6);
    w.tick(&press);
    assert!(
        w.player.facing.dot(right) > 0.99,
        "창 밖이면 보던 쪽 그대로 {:?}",
        w.player.facing
    );

    // 둘이면 먼저 닿는 쪽(위보다 왼쪽이 먼저).
    let up = vec2(0.0, -1.0);
    let mut w = World::new();
    w.enemies.clear();
    w.player.facing = right;
    charge_from(&mut w, up, 0.15);
    charge_from(&mut w, -right, 0.04);
    w.tick(&press);
    assert!(
        w.player.facing.dot(-right) > 0.99,
        "먼저 닿는 쪽 {:?}",
        w.player.facing
    );

    // 날아오는 탄도 받아칠 공격이다 — 등 뒤에서 오면 돌아서 되돌린다.
    let mut w = World::new();
    w.enemies.clear();
    w.player.facing = right;
    let p = w.player.pos;
    w.spawn_mob(Kind::FieldMouse, p + right * 200.0);
    w.enemies[0].state = State::Rest { time: 5.0 };
    let at = p - right * 14.0;
    w.projectiles.push(crate::enemy::Projectile {
        pos: at,
        prev_pos: at,
        vel: right * 120.0,
        alive: true,
        friendly: false,
        level: 0,
    });
    w.tick(&press);
    assert!(
        w.player.facing.dot(-right) > 0.99,
        "탄 쪽으로 돌았다 {:?}",
        w.player.facing
    );
}

/// 다루네 마당(0373)의 시험 판: 둑 위 마당 남쪽 어귀에서 짓고, 다루를 제 자리(`!`)에 깨워 세운다(쉬는 채 — 움직이지 않게).
fn lodge_yard() -> (World, Vec2) {
    let mut w = World::wild(crate::wild::DAM, Some('j'));
    let k = w.keeper.expect("둑 위 마당의 주인 자리");
    w.enemies.retain(|e| e.kind != Kind::Beaver);
    let mut e = Enemy::new(Kind::Beaver, k.at);
    e.asleep = false;
    e.state = crate::enemy::State::Rest { time: 99.0 };
    w.enemies.push(e);
    w.player.hp = 999;
    (w, k.at)
}

/// 마당의 뼈대(0373): 집(문 위 3×2)·통나무 더미는 막고, 차오르는 바닥은 처음엔 마른 땅이다. 주인은 비버.
#[test]
fn lodge_parses_house_piles_and_a_dry_flood_floor() {
    let w = World::wild(crate::wild::DAM, Some('j'));
    let l = w.lodge.as_ref().expect("둑 지도에 다루네 마당");
    assert_eq!(w.keeper_kind(), Kind::Beaver);
    let h = l.house();
    assert!(
        w.room.is_solid(vec2(h.x + h.w * 0.5, h.y + h.h * 0.5), 2.0),
        "집은 막는다"
    );
    assert!(
        !w.room.is_solid(l.door + vec2(0.0, 4.0), 2.0),
        "문 앞은 걷는다"
    );
    assert_eq!(l.piles.len(), 4);
    for p in &l.piles {
        assert!(w.room.is_solid(*p, 2.0), "통나무 더미 {p}는 막는다");
    }
    assert!(!l.flooded());
    let c = l.flood.basins[0].cells[0];
    assert!(!w.room.is_solid(c, 2.0), "물이 차기 전엔 걷는다");
    assert!(w.keeper.unwrap().inside(w.wild_mark('L').unwrap()));
}

/// 통나무 받아치기(0373): 앞에서 받아치면 되굴러가 다루를 친다 — 3 피해 + 멈칫. 안 받아치면 맞고 구르는 쪽으로 밀린다.
#[test]
fn parried_log_rolls_back_into_the_beaver() {
    let (mut w, at) = lodge_yard();
    let south = vec2(0.0, 1.0);
    w.player.pos = at + south * 56.0;
    w.player.prev_pos = w.player.pos;
    let hp = w.enemies.last().unwrap().hp;
    let log_at = w.player.pos - south * (w.player.radius() + t::BEAVER_LOG_R + 4.0);
    w.roll_log(log_at, south);
    w.player.open_parry_for_test(-south);
    w.hit_player(&[], &[]);
    let l = w.lodge.as_ref().unwrap();
    assert!(l.logs[0].back, "받아친 통나무는 되굴러간다");
    assert_eq!(l.logs[0].dir, -south);
    for _ in 0..60 {
        w.roll_logs(t::TICK_DT);
    }
    let e = w.enemies.last().unwrap();
    assert_eq!(
        e.hp,
        hp - t::BEAVER_LOG_DMG,
        "되굴러간 통나무가 다루를 친다"
    );
    assert!(matches!(e.state, crate::enemy::State::Stunned { .. }));
    assert!(
        w.lodge.as_ref().unwrap().logs.is_empty(),
        "친 통나무는 걷힌다"
    );
    // 받아치지 않으면: 맞고 밀린다, 통나무는 거기서 멎는다.
    let (mut w, at) = lodge_yard();
    w.player.pos = at + south * 56.0;
    w.player.prev_pos = w.player.pos;
    let hp = w.player.hp;
    w.roll_log(w.player.pos - south * 4.0, south);
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp - 1);
    assert!(w.player.vel.y > 0.0, "구르는 쪽으로 밀린다");
    assert!(w.lodge.as_ref().unwrap().logs[0].done);
}

/// 반 아래(0373): 다루가 깨어 2단계가 되면 물이 차올라 마당 바닥을 막는다 — 물 위의 플레이어는 마른 칸으로,
/// 다루는 제 섬으로. 떠나서 다시 자면 물이 빠진다.
#[test]
fn rousing_the_beaver_floods_the_yard_and_sleep_drains_it() {
    let (mut w, at) = lodge_yard();
    // 가운데 섬 바로 서쪽의 물 칸.
    let cell = crate::map::cell_center(20, 8);
    assert!(w.lodge.as_ref().unwrap().flood.basins[0]
        .cells
        .contains(&cell));
    w.player.pos = cell;
    w.player.prev_pos = cell;
    w.enemies.last_mut().unwrap().roused = true;
    w.enemies.last_mut().unwrap().pos = at + vec2(0.0, 40.0);
    for _ in 0..((t::SLUICE_WARN + 0.1) / t::TICK_DT) as usize {
        w.lodge_tick(t::TICK_DT);
    }
    assert!(w.lodge.as_ref().unwrap().flooded());
    assert!(w.room.is_solid(cell, 2.0), "찬 물은 막는다");
    assert!(
        !w.room.is_solid(w.player.pos, 5.0),
        "플레이어는 마른 칸으로"
    );
    assert!(w.player.pos.distance(cell) < 24.0, "곁의 섬으로");
    assert_eq!(w.enemies.last().unwrap().pos, at, "다루는 제 섬으로");
    w.enemies.last_mut().unwrap().asleep = true;
    w.lodge_tick(t::TICK_DT);
    for _ in 0..((t::SLUICE_TURN + 0.2) / t::TICK_DT) as usize {
        w.lodge_tick(t::TICK_DT);
    }
    assert!(
        !w.lodge.as_ref().unwrap().flooded(),
        "떠나면 마당은 처음으로"
    );
    assert!(!w.room.is_solid(cell, 2.0));
}

/// 다리(0373 "받아칠수록 설 자리가 는다"): 찬 물 위로 굴러간 통나무가 멎으면 지나온 물 칸이 걷는 다리가 된다.
#[test]
fn a_log_that_crossed_water_leaves_a_bridge() {
    let (mut w, at) = lodge_yard();
    w.lodge.as_mut().unwrap().flood.set_all(true);
    w.wild_walls();
    // 가운데 섬의 동쪽 끝에서 동쪽(물 세 칸 너머 동쪽 섬)으로.
    let from = at + vec2(48.0, 0.0);
    assert!(!w.room.is_solid(from, 3.0));
    let gap = from + vec2(24.0, 0.0);
    assert!(w.room.is_solid(gap, 2.0), "섬 사이는 찬 물");
    w.roll_log(from, vec2(1.0, 0.0));
    for _ in 0..240 {
        w.roll_logs(t::TICK_DT);
    }
    let l = w.lodge.as_ref().unwrap();
    assert!(l.logs.is_empty(), "멎은 통나무는 걷힌다");
    assert!(l.bridges.len() >= 3, "물 칸 셋이 다리로 {:?}", l.bridges);
    assert!(!w.room.is_solid(gap, 2.0), "다리는 걷는다");
}

/// 나무 쓰러뜨리기(0373): 원판 셋 자리가 그 틱에 치고, 쓰러진 나무는 벽으로 남는다(셋까지).
#[test]
fn a_felled_tree_hits_its_disks_and_stays_as_a_wall() {
    let (mut w, at) = lodge_yard();
    let dir = vec2(0.0, 1.0);
    let spots = crate::wild::fell_spots(at, dir);
    w.player.pos = spots[2] + vec2(0.0, 0.0);
    w.player.prev_pos = w.player.pos;
    let hp = w.player.hp;
    w.fell_tree(at, dir);
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp - 1, "원판 안이면 맞는다");
    assert!(w.room.is_solid(spots[1], 2.0), "쓰러진 나무는 막는다");
    assert!(
        !w.room.is_solid(w.player.pos, 3.0),
        "깔린 몸은 곁의 빈 칸으로"
    );
    for _ in 0..3 {
        w.fell_tree(at + vec2(-40.0, 0.0), dir);
    }
    assert_eq!(w.lodge.as_ref().unwrap().trunks.len(), t::BEAVER_TRUNKS);
}

/// 다루의 일(0373): 둑 위에 오르기(`weir`) 전엔 마당이 비고, 오르면 기다리고, 앞에 서면 `beaver`가 시작되고,
/// 꼬리를 내리면(`Fact::KeeperCalm`) 끝난다.
#[test]
fn the_beaver_venture_follows_the_weir() {
    use crate::lore::{keeper_at, record_keeper_near, Keeper, Lore};
    use crate::ventures::{finish_on, Fact};
    let site = Some(crate::atlas::WATER);
    let mut p = crate::profile::Profile::default();
    for id in [
        "seed", "runner", "tracks", "herd", "stork", "mark", "dry", "jam", "ferry",
    ] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Away);
    assert!(!record_keeper_near(&mut p, site), "둑 위에 오르기 전엔");
    let weir = crate::ventures::get("weir").unwrap();
    crate::ventures::start(&mut p, weir);
    crate::ventures::finish(&mut p, weir);
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Waiting);
    assert!(record_keeper_near(&mut p, site));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Fighting);
    let done = finish_on(&mut p, crate::atlas::WATER, Fact::KeeperCalm);
    assert_eq!(done.map(|v| v.id), Some("beaver"));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Calm);
}

/// 다루가 꼬리를 내리면(0373) 마당이 처음으로 돌아가고 `Fact::KeeperCalm`이 한 번 나간다.
#[test]
fn a_spent_beaver_calms_the_yard_once() {
    let (mut w, _) = lodge_yard();
    w.lodge.as_mut().unwrap().flood.set_all(true);
    {
        let e = w.enemies.last_mut().unwrap();
        e.hp = 0;
        e.spent = true;
    }
    w.lodge_tick(t::TICK_DT);
    w.lodge_tick(t::TICK_DT);
    let calm = w
        .adv
        .events
        .iter()
        .filter(|e| {
            matches!(
                e,
                crate::adventure::AdvEvent::Venture(crate::ventures::Fact::KeeperCalm)
            )
        })
        .count();
    assert_eq!(calm, 1);
    assert!(!w.lodge.as_ref().unwrap().flooded());
}

/// 물문(W-7, 0374): 처음엔 서쪽 못가가 찬 물(막는다)이고 돌기둥이 그 가운데 선다. 물문을 내면 물결 뒤 다 빠져 걷는다 —
/// 기둥은 여전히 막는다. 물문은 둑 밑 개울 머리에.
#[test]
fn the_water_gate_drains_the_west_pond_edge() {
    let mut w = World::wild(crate::wild::DAM, Some('j'));
    let l = w.lodge.as_ref().unwrap();
    let pillar = l.pillar.expect("돌기둥");
    let mud = pillar + vec2(0.0, 3.0 * crate::map::TILE);
    let gate = l.gate.expect("물문 자리");
    assert!(!l.gate_open);
    assert!(w.room.is_solid(mud, 2.0), "물문 전엔 찬 물");
    assert!(
        w.room
            .bed
            .iter()
            .any(|c| (c.y - gate.y - 8.0).abs() < 0.5 && (c.x - gate.x).abs() <= 8.0),
        "물문은 개울 바닥 맨 윗줄 위 끝"
    );
    w.open_gate(false);
    for _ in 0..((t::SLUICE_TURN + 0.2) / t::TICK_DT) as usize {
        w.lodge_tick(t::TICK_DT);
    }
    let l = w.lodge.as_ref().unwrap();
    assert!(l.gate_open);
    assert!(l.ebb.as_ref().unwrap().full_cells().next().is_none());
    assert!(!w.room.is_solid(mud, 2.0), "빠진 못가는 걷는다");
    assert!(w.room.is_solid(pillar, 2.0), "돌기둥은 막는다");
}

/// 다루가 풀린 기록으로 둑을 지으면(0374) 물문이 나 있고 못가는 빠진 채 — 앱이 끝난 사건을 넣은 뒤(`apply_facts`).
#[test]
fn a_calm_dam_is_built_with_the_gate_open() {
    let mut w = World::wild(crate::wild::DAM, Some('j'));
    w.adv
        .facts
        .push((crate::wild::DAM, crate::ventures::Fact::KeeperCalm));
    w.apply_facts();
    let l = w.lodge.as_ref().unwrap();
    assert!(l.gate_open);
    let mud = l.pillar.unwrap() + vec2(0.0, 3.0 * crate::map::TILE);
    assert!(!w.room.is_solid(mud, 2.0));
}

/// 못 바닥의 기둥(W-8, 0374): `beaver`가 끝나야 읽히고, 읽으면 `pillar`가 끝나 수관 마을이 보이고 뱃길이 열린다.
#[test]
fn the_pillar_reads_after_the_beaver_and_shows_the_canopy() {
    use crate::lore::{Lore, PILLAR, READS};
    let mut p = crate::profile::Profile::default();
    for id in [
        "seed", "runner", "tracks", "herd", "stork", "mark", "dry", "jam", "ferry", "weir",
    ] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    assert_eq!(READS[PILLAR].mark, crate::wild::PILLAR_MARK);
    assert!(!(READS[PILLAR].open)(&Lore::of(&p)), "다루가 풀리기 전엔");
    let beaver = crate::ventures::get("beaver").unwrap();
    crate::ventures::start(&mut p, beaver);
    crate::ventures::finish(&mut p, beaver);
    assert!((READS[PILLAR].open)(&Lore::of(&p)));
    let pillar = crate::ventures::get("pillar").unwrap();
    assert_eq!(pillar.after, Some("beaver"));
    crate::ventures::start(&mut p, pillar);
    assert!(crate::ventures::finish(&mut p, pillar));
    let atlas = crate::atlas::Lore::of(&p);
    assert!(atlas.know[crate::atlas::CANOPY] >= crate::atlas::Know::Seen);
    assert!(p.flag(&crate::atlas::path_key("water-canopy")));
}

/// 방울과 돌(G-6, 0425): `handover`가 끝나야 읽히고(참나무 뿌리 곁의 걷는 땅), 읽으면 `stone`이 끝나 바람 너머가 보이고
/// 정원–바람 너머 길이 열린다.
#[test]
fn the_bell_stone_reads_after_the_handover_and_shows_beyond() {
    use crate::lore::{Lore, READS, STONE};
    let mut p = crate::profile::Profile::default();
    for id in ["trail", "yards", "jay"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let handover = crate::ventures::get("handover").unwrap();
    crate::ventures::start(&mut p, handover);
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    w.adv.lore = Lore::of(&p);
    assert_eq!(READS[STONE].site, crate::atlas::GARDEN);
    let at = w.wild_mark(crate::vines::STONE_MARK).expect("정원의 돌");
    assert!(!w.room.is_solid(at, 6.0), "뿌리 곁 걷는 땅");
    let oak = w.wild_mark('O').unwrap();
    assert!(at.distance(oak) < 6.0 * crate::map::TILE, "참나무 곁");
    assert!(!(READS[STONE].open)(&w.adv.lore), "받아 적기 전엔");
    assert!(w.reads_here().iter().all(|(i, _)| *i != STONE));
    crate::ventures::finish(&mut p, handover);
    w.adv.lore = Lore::of(&p);
    assert!(w.reads_here().iter().any(|(i, _)| *i == STONE));
    let stone = crate::ventures::get("stone").unwrap();
    assert_eq!(stone.after, Some("handover"));
    crate::ventures::start(&mut p, stone);
    assert!(crate::ventures::finish(&mut p, stone));
    let atlas = crate::atlas::Lore::of(&p);
    assert!(atlas.know[crate::atlas::BEYOND] >= crate::atlas::Know::Seen);
    assert!(p.flag(&crate::atlas::path_key("garden-beyond")));
}

/// 다루의 수(0373): 기록이 싸움(`beaver` 하는 중)이면 마당에 들어선 플레이어에게 깨어 통나무 밀기·돌진·나무 갉기·
/// 꼬리 내리치기를 다 쓴다(가만히 서 있는 상대에게도 — 줄을 맞추러 걷는다).
#[test]
fn the_beaver_uses_all_its_moves() {
    let mut p = crate::profile::Profile::default();
    for id in [
        "seed", "runner", "tracks", "herd", "stork", "mark", "dry", "jam", "ferry", "weir",
    ] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    assert!(crate::lore::record_keeper_near(
        &mut p,
        Some(crate::atlas::WATER)
    ));
    let mut w = World::wild(crate::wild::DAM, Some('j'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.no_damage = true;
    let k = w.keeper.unwrap();
    let stand = k.at + vec2(-40.0, 56.0);
    // 수를 들어설 때마다 센다(히트스톱 동안은 틱이 멈춰 이벤트가 남는다 — 상태가 바뀐 때로).
    let (mut logs, mut fells, mut slams, mut charges) = (0, 0, 0, 0);
    let mut was = std::mem::discriminant(&crate::enemy::State::Approach);
    for _ in 0..(40.0 / t::TICK_DT) as usize {
        w.player.pos = stand;
        w.player.prev_pos = stand;
        w.player.hp = 99;
        w.tick(&Actions::default());
        let Some(e) = w.enemies.iter().find(|e| e.kind == Kind::Beaver) else {
            continue;
        };
        let now = std::mem::discriminant(&e.state);
        if now != was {
            match e.state {
                crate::enemy::State::Aim { .. } => logs += 1,
                crate::enemy::State::Gather { .. } => fells += 1,
                crate::enemy::State::Thump { .. } => slams += 1,
                crate::enemy::State::Charge { .. } => charges += 1,
                _ => {}
            }
        }
        was = now;
    }
    let e = w.enemies.iter().find(|e| e.kind == Kind::Beaver).unwrap();
    assert!(!e.asleep, "마당 안이면 깬다");
    assert!(
        logs > 0 && fells > 0 && slams > 0 && charges > 0,
        "통나무 {logs} · 나무 {fells} · 꼬리 {slams} · 돌진 {charges}"
    );
}

/// 풀린 뒤(0374): 다루가 풀리면 물가 숲 세 장의 마른 개울에 물이 돈다(막지 않는다), 둑 밑의 걸린 가지는 걷혀 한쪽에
/// 쌓인다(막는다). 풀리기 전엔 둘 다 없다.
#[test]
fn the_creek_flows_again_after_the_beaver() {
    use crate::ventures::Fact;
    for r in [crate::wild::WATERWOOD, crate::wild::DAM, crate::wild::FERRY] {
        let mut w = World::wild(r, None);
        w.apply_facts();
        assert!(w.creek.is_none(), "{r}: 풀리기 전엔 마른 바닥");
        assert!(w.branch_heap().is_none());
        w.adv.facts.push((r, Fact::KeeperCalm));
        w.apply_facts();
        let c = w.creek.as_ref().expect("물이 돈다");
        let cell = c.basins[0].cells[0];
        assert!(!w.room.is_solid(cell, 2.0), "{r}: 얕은 물은 걸어 건넌다");
        if r == crate::wild::DAM {
            let heap = w.branch_heap().expect("가지 더미");
            assert!(w.room.is_solid(heap, 2.0), "더미는 막는다");
        }
    }
}

/// 물문지기(0374): 다루가 풀린 뒤 나들이마다 미루와 다루가 바꿔 선다 — 서지 않는 이는 제 자리에. 둘 다 말을 걸면 물문 한마디.
#[test]
fn miru_and_daru_take_turns_at_the_gate() {
    use crate::lore::{meet, stands_at, Folk, Lore, Meet, GATE_MARK, GATE_TURN_KEY};
    let mut p = crate::profile::Profile::default();
    for id in [
        "seed", "runner", "tracks", "herd", "stork", "mark", "dry", "jam", "ferry", "weir",
    ] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let at_gate = |l: &Lore| -> Vec<Folk> {
        stands_at(crate::atlas::WATER, l)
            .filter(|(_, m)| *m == GATE_MARK)
            .map(|(f, _)| f)
            .collect()
    };
    assert!(
        at_gate(&Lore::of(&p)).is_empty(),
        "다루가 풀리기 전엔 물문이 없다"
    );
    let beaver = crate::ventures::get("beaver").unwrap();
    crate::ventures::start(&mut p, beaver);
    crate::ventures::finish(&mut p, beaver);
    let mut seen = Vec::new();
    for _ in 0..2 {
        let l = Lore::of(&p);
        let keeper = at_gate(&l);
        assert_eq!(keeper.len(), 1);
        let off = if keeper[0] == Folk::Miru {
            Folk::Daru
        } else {
            Folk::Miru
        };
        assert!(
            stands_at(crate::atlas::WATER, &l).any(|(f, m)| f == off && m != GATE_MARK),
            "{off:?}는 제 자리에"
        );
        assert!(!stands_at(crate::atlas::WATER, &l).any(|(f, m)| f == keeper[0] && m != GATE_MARK));
        assert_eq!(
            meet(keeper[0], Some(crate::atlas::WATER), &l),
            Meet::GateChat(keeper[0])
        );
        seen.push(keeper[0]);
        p.add(GATE_TURN_KEY, 1);
    }
    assert_ne!(seen[0], seen[1], "번갈아");
}

/// 돌아온 길머리(W-9, 0374): 기둥을 읽고(`pillar` 끝) 원정대 귀환을 본 뒤 길머리에 콩이·보리가 나와 있고 선반에 조개 —
/// 누구에게 말을 걸어도 W-9, 한 번 본 뒤엔 둘 다 없다(선반은 남는다).
#[test]
fn the_trailhead_welcomes_the_waterside_once() {
    use crate::lore::{meet, record_meet, shelf_at, stands_at, Folk, Lore, Meet, HOME_KEY};
    let mut p = crate::profile::Profile::default();
    for id in [
        "seed", "runner", "tracks", "herd", "stork", "mark", "dry", "jam", "ferry", "weir",
        "beaver", "pillar",
    ] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let head = crate::atlas::HEAD;
    let l = Lore::of(&p);
    assert!(shelf_at(head, &l));
    assert!(
        !stands_at(head, &l).any(|(f, _)| f == Folk::Kongi),
        "원정대 귀환(H-8)이 먼저"
    );
    assert_eq!(meet(Folk::Bori, Some(head), &l), Meet::Home);
    p.set(HOME_KEY);
    let l = Lore::of(&p);
    for who in [Folk::Kongi, Folk::Bori, Folk::Rami] {
        assert!(stands_at(head, &l).any(|(f, _)| f == who), "{who:?}");
        assert_eq!(meet(who, Some(head), &l), Meet::WaterHome, "{who:?}");
    }
    assert!(record_meet(&mut p, Meet::WaterHome));
    assert!(!record_meet(&mut p, Meet::WaterHome), "한 번");
    let l = Lore::of(&p);
    assert!(!stands_at(head, &l).any(|(f, _)| matches!(f, Folk::Kongi | Folk::Bori)));
    assert!(shelf_at(head, &l));
    let mut w = World::wild(crate::wild::TRAILHEAD, None);
    w.adv.lore = l;
    w.wild_walls();
    assert!(w.shelf_here().is_some());
}

/// 수관 마을(0384): 물가 숲을 풀고 밑동에 닿으면 잠깐 뒤 `CanopyArrive`가 한 번(C-1), 풀기 전엔 없다.
/// `fall`을 하는 중에 가지 층에 서면 `Fact::Boughs`가 한 번 — 그 사실이 `fall`을 끝낸다.
#[test]
fn canopy_arrival_and_boughs_report_once() {
    use crate::adventure::AdvEvent;
    use crate::lore::Lore;
    use crate::ventures::{self, Fact, Stage};
    let pillar = |p: &mut crate::profile::Profile| {
        let v = ventures::get("pillar").unwrap();
        ventures::start(p, v);
        assert!(ventures::finish(p, v));
    };
    let count =
        |w: &World, f: &dyn Fn(&AdvEvent) -> bool| w.adv.events.iter().filter(|e| f(e)).count();
    let run = |w: &mut World| {
        for _ in 0..((t::CANOPY_ARRIVE_WAIT + 1.0) / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
    };
    // 풀기 전: 없다.
    let mut w = World::wild(crate::wild::CANOPY_ROOT, Some('1'));
    w.adv.lore = Lore::of(&crate::profile::Profile::default());
    run(&mut w);
    assert_eq!(count(&w, &|e| *e == AdvEvent::CanopyArrive), 0);
    // 푼 뒤: 한 번.
    let mut p = crate::profile::Profile::default();
    pillar(&mut p);
    let mut w = World::wild(crate::wild::CANOPY_ROOT, Some('1'));
    w.adv.lore = Lore::of(&p);
    run(&mut w);
    assert_eq!(count(&w, &|e| *e == AdvEvent::CanopyArrive), 1);
    // 시작하면(앱) 하미가 바구니 곁에 선다.
    ventures::start(&mut p, ventures::get("fall").unwrap());
    w.adv.lore = Lore::of(&p);
    assert!(w
        .folk_here()
        .iter()
        .any(|(f, _)| *f == crate::lore::Folk::Hami));
    // 가지 층에 서면 끝.
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.adv.lore = Lore::of(&p);
    run(&mut w);
    let boughs = |e: &AdvEvent| *e == AdvEvent::Venture(Fact::Boughs);
    assert_eq!(count(&w, &boughs), 1);
    assert!(ventures::finish_on(&mut p, crate::atlas::CANOPY, Fact::Boughs).is_some());
    assert_eq!(Lore::of(&p).stage("fall"), Stage::Done);
}

/// 허공(S5 벼랑, 0384): 가지 층에서 허공 칸에 발이 닿으면 가라앉다가 밑동으로 떨어지는 전환(`Climb(-2)`)이 선다.
#[test]
fn stepping_into_the_air_falls_to_the_root() {
    use crate::adventure::Transition;
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    let air = *w.room.air.first().expect("가지 층엔 허공이 있다");
    w.player.pos = air;
    w.player.prev_pos = air;
    for _ in 0..((t::AIR_FALL_SINK + 0.3) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    let f = w.adv.fade.as_ref().expect("떨어지는 전환");
    assert_eq!(f.kind, Transition::Climb(-2));
    assert_eq!(
        w.adv.way.as_ref().and_then(|w| w.arrive),
        Some('8'),
        "밑동의 잎 더미로"
    );
}

/// 벽 박힘 시험의 작은 방 셋(2차 QA): 가운데 세로벽 · 가로벽 · 한 칸 틈이 있는 꺾인 벽.
const LODGE_ROOMS: [[&str; 8]; 3] = [
    [
        "############",
        "#..........#",
        "#.....#....#",
        "#.....#....#",
        "#.....#....#",
        "#.....#....#",
        "#..........#",
        "############",
    ],
    [
        "############",
        "#..........#",
        "#..........#",
        "#..######..#",
        "#..........#",
        "#..........#",
        "#..........#",
        "############",
    ],
    [
        "############",
        "#..........#",
        "#....##....#",
        "#....#.....#",
        "#.....#....#",
        "#....##....#",
        "#..........#",
        "############",
    ],
];

fn lodge_room(rows: &[&str; 8]) -> crate::room::Room {
    let pm = crate::map::parse(rows);
    crate::room::Room::from_grid(pm.grid, pm.props, pm.spawn_points)
}

/// 보스와 겹친 플레이어(2차 QA, 0387): 보스는 밀리지 않아 플레이어가 겹친 만큼(몸 반지름 둘의 합까지, 모모 11 + 6) 한 번에
/// 밀렸다(`push_enemies_from_player`) — 벽 쪽이면 벽 속에 박히거나 한 칸 벽 너머로 나갔다. 이제 넉백처럼 나눠 옮긴다.
#[test]
fn boss_overlap_push_never_puts_player_in_or_through_a_wall() {
    let mut bad = Vec::new();
    let mut checked = 0;
    for rows in &LODGE_ROOMS {
        let room = lodge_room(rows);
        let mut w = World::new();
        w.room = lodge_room(rows);
        for kind in [Kind::Momo, Kind::Chief, Kind::Mumu] {
            for sx in 0..40 {
                for sy in 0..30 {
                    let pp = vec2(1.5 * 16.0 + sx as f32 * 4.0, 1.5 * 16.0 + sy as f32 * 3.0);
                    if room.is_solid(pp, t::PLAYER_RADIUS) {
                        continue;
                    }
                    for a in 0..16 {
                        for off in [0.5f32, 3.0, 6.0] {
                            let ang = a as f32 * std::f32::consts::TAU / 16.0 + 0.1;
                            w.enemies.clear();
                            w.player.pos = pp;
                            w.player.state = crate::player::State::Free;
                            let mut e = Enemy::new(kind, pp + vec2(ang.cos(), ang.sin()) * off);
                            e.asleep = false;
                            w.enemies.push(e);
                            w.push_enemies_from_player();
                            checked += 1;
                            // 다음 틱의 플레이어 충돌(움직임 0 → resolve 한 번)까지.
                            let mut q = w.player.pos;
                            w.room.resolve_circle(&mut q, t::PLAYER_RADIUS);
                            let crossed = (1..20)
                                .any(|i| w.room.is_solid(pp + (q - pp) * (i as f32 / 20.0), 0.5));
                            if w.room.is_solid(q, t::PLAYER_RADIUS - 0.5) || crossed {
                                bad.push((kind, pp, a, off, q));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 0);
    assert!(
        bad.is_empty(),
        "{}/{checked} 벽 안·너머, 예: {:?}",
        bad.len(),
        &bad[..bad.len().min(6)]
    );
}

/// 같은 겹침 밀기를 실제 굴(보스 방·잠긴 싸움방)에서(2차 QA, 0387): 보스와 겹친 플레이어가 벽 안에 남거나
/// 벽 너머 옆 방·통로로 나가지 않는다. 고치기 전에는 1,737,600번 중 13,264번.
#[test]
fn boss_overlap_push_in_real_dens() {
    use crate::dungeon::{generate, room_rect, Params, RoomKind};
    use crate::map::{Cell, TILE};
    let (mut inwall, mut escaped, mut checked) = (0, 0, 0);
    let mut ex = Vec::new();
    for seed in 1..10u64 {
        for (boss, biome) in [
            (Kind::Momo, Biome::Meadow),
            (Kind::Chief, Biome::Roots),
            (Kind::Mumu, Biome::Water),
        ] {
            let prm = Params {
                boss: Some(boss),
                biome,
                ..Params::classic(3)
            };
            let (d, mut room) = generate(seed, &prm);
            room.set_doors_locked(true);
            let mut w = World::new();
            w.room = room;
            for r in d
                .rooms
                .iter()
                .filter(|r| matches!(r.kind, RoomKind::Boss | RoomKind::Combat))
            {
                let area = room_rect(r.at);
                let g = w.room.grid.as_ref().unwrap();
                let mut spots = Vec::new();
                for y in (area.y / TILE) as usize..(area.bottom() / TILE) as usize {
                    for x in (area.x / TILE) as usize..(area.right() / TILE) as usize {
                        if g.get(x, y) != Cell::Wall {
                            for (fx, fy) in [
                                (4.0, 4.0),
                                (8.0, 8.0),
                                (12.0, 12.0),
                                (4.0, 12.0),
                                (12.0, 4.0),
                            ] {
                                spots.push(vec2(x as f32 * TILE + fx, y as f32 * TILE + fy));
                            }
                        }
                    }
                }
                for pp in spots {
                    if w.room.is_solid(pp, t::PLAYER_RADIUS) {
                        continue;
                    }
                    for a in 0..16 {
                        let ang = a as f32 * std::f32::consts::TAU / 16.0 + 0.1;
                        w.enemies.clear();
                        w.player.pos = pp;
                        w.player.state = crate::player::State::Free;
                        let mut e = Enemy::new(boss, pp + vec2(ang.cos(), ang.sin()) * 0.5);
                        e.asleep = false;
                        w.enemies.push(e);
                        w.push_enemies_from_player();
                        let mut q = w.player.pos;
                        w.room.resolve_circle(&mut q, t::PLAYER_RADIUS);
                        checked += 1;
                        if w.room.is_solid(q, t::PLAYER_RADIUS - 0.5) {
                            inwall += 1;
                            ex.push((seed, boss, pp, q));
                        } else if !area.contains(q)
                            && (1..20)
                                .any(|i| w.room.is_solid(pp + (q - pp) * (i as f32 / 20.0), 0.5))
                        {
                            escaped += 1;
                            ex.push((seed, boss, pp, q));
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000);
    assert!(
        inwall + escaped == 0,
        "{checked}번 중 벽 안 {inwall}·방 밖 {escaped}, 예: {:?}",
        &ex[..ex.len().min(6)]
    );
}

/// 바닥 무기·장신구의 자석(2차 QA, 0388): 자석 거리(44px) 안이어도 벽을 뚫고 끌려오지 않는다 — 반딧불(`Loot`)처럼 벽에 막힌다.
/// 전에는 한 칸 두께 벽 너머의 무기가 벽을 지나 곧게 와서 주워졌다. 같은 쪽의 무기는 그대로 끌려와 주워진다.
#[test]
fn weapon_pickup_is_not_pulled_through_a_wall() {
    let rows = [
        "############",
        "#..........#",
        "#..........#",
        "#..######..#",
        "#..........#",
        "#..........#",
        "#..........#",
        "############",
    ];
    let pm = crate::map::parse(&rows);
    let mut w = World::new();
    w.room = crate::room::Room::from_grid(pm.grid, pm.props, pm.spawn_points);
    w.enemies.clear();
    // 가로벽: y 48..64, x 48..144. 플레이어는 벽 위, 무기는 벽 아래(28px 떨어짐).
    w.player.pos = vec2(96.0, 40.0);
    w.pickups.clear();
    w.pickups
        .push(Pickup::new(vec2(96.0, 68.0), Gift::Charm(0)));
    let before = w.inv.gifts.len();
    for _ in 0..120 {
        w.tick_pickups(t::TICK_DT);
    }
    assert_eq!(
        w.inv.gifts.len(),
        before,
        "벽 너머 무기가 벽을 뚫고 와 주워졌다"
    );
    assert!(
        !w.room.is_solid(w.pickups[0].pos, 1.0),
        "벽 안에 들지 않는다"
    );
    // 같은 쪽이면 끌려와 주워진다.
    w.pickups.clear();
    w.pickups
        .push(Pickup::new(vec2(96.0 + 30.0, 30.0), Gift::Charm(0)));
    for _ in 0..120 {
        w.tick_pickups(t::TICK_DT);
    }
    assert_eq!(w.inv.gifts.len(), before + 1, "같은 쪽 무기는 주워진다");
}

// ---- 3차 QA 2장(0390) ----

/// 3차 QA: 깨어난 적이 붙어 있는데 공격 버튼이 '읽기'가 되어(0342) 포포가 다 만질 때까지 약 2.75초 굳었다.
#[test]
fn qa_reading_does_not_freeze_the_player_in_a_fight() {
    let mut w = World::wild(crate::wild::HILL_FULL, None);
    w.adv.lore = crate::lore::Lore::of(&crate::profile::Profile::default());
    w.enemies.clear();
    let (i, q) = *w.reads_here().first().expect("언덕엔 읽을 것이 있다");
    w.player.pos = q + vec2(0.0, 6.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Read(i)),
        "조용할 때는 읽기가 된다"
    );
    let mut e = Enemy::new(Kind::FieldMouse, w.player.pos + vec2(14.0, 0.0));
    e.asleep = false;
    w.enemies.push(e);
    w.tick(&Actions::default());
    assert_ne!(
        w.interactable(),
        Some(crate::adventure::Interact::Read(i)),
        "깨어난 적이 붙어 있는데 공격 버튼이 '읽기'가 된다"
    );
    // 이미 읽기 시작했어도 맞으면 손을 놓는다.
    w.enemies.clear();
    w.begin_read(i);
    let mut e = Enemy::new(Kind::FieldMouse, w.player.pos + vec2(14.0, 0.0));
    e.asleep = false;
    w.enemies.push(e);
    let from = w.player.pos;
    let left = Actions {
        move_dir: vec2(-1.0, 0.0),
        ..Default::default()
    };
    for _ in 0..60 {
        w.tick(&left);
    }
    let moved = w.player.pos.distance(from);
    assert!(
        moved > 20.0,
        "싸움 중 읽기 동안 1초 내내 움직이지 못했다({moved}px)"
    );
}

/// 3차 QA: 야영 물건(모닥불·좌판·지도 돌·마을 표지, 0356)이 싸움 중에도 공격 버튼으로 쓰였다 — 모닥불이면 무제한 회복·저장.
/// 사장 "전부 막기"(2026-12-11).
#[test]
fn qa_camp_things_are_not_offered_mid_fight() {
    let mut w = World::wild(crate::wild::HILL_FULL, None);
    w.adv.lore = crate::lore::Lore::of(&crate::profile::Profile::default());
    let mut things = Vec::new();
    for k in 0..w.camps().len() {
        for (th, q) in w.camp_things(k) {
            things.push((th, q));
        }
    }
    assert!(
        things.iter().any(|(th, _)| *th == CampThing::Fire),
        "언덕엔 모닥불이 있다"
    );
    for (th, q) in things {
        w.enemies.clear();
        w.player.pos = q + vec2(0.0, 10.0);
        w.player.prev_pos = w.player.pos;
        w.tick(&Actions::default());
        let calm = w.interactable();
        let mut e = Enemy::new(Kind::FieldMouse, w.player.pos + vec2(14.0, 0.0));
        e.asleep = false;
        w.enemies.push(e);
        w.tick(&Actions::default());
        let ia = w.interactable();
        assert!(
            !matches!(ia, Some(crate::adventure::Interact::Camp(..))),
            "{th:?}: 깨어난 적이 붙어 있는데 공격 버튼이 야영 물건 쓰기가 된다: {ia:?} (조용할 때 {calm:?})"
        );
    }
}

/// 3차 QA: 길목을 건너면(`take_way`) 월드를 새로 지으며 이미 한 수다 목록(0357)이 비어 같은 수다가 다시 나왔다.
#[test]
fn qa_said_banter_survives_crossing_a_way() {
    use crate::adventure::AdvEvent;
    let mut w = World::wild(crate::wild::VERGE, None);
    w.adv.lore = crate::lore::Lore::of(&crate::profile::Profile::default());
    w.chatter.said = crate::banter::BANTERS.iter().map(|b| b.id).collect();
    w.adv.way = Some(crate::wild::Way {
        mark: ' ',
        to: crate::wild::Spot::Region(crate::wild::HILL_FULL),
        arrive: Some('1'),
    });
    w.take_way();
    w.enemies.clear();
    let mut replayed = Vec::new();
    for _ in 0..((t::BANTER_ARRIVE + 12.0) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        if let Some(n) = w.chatter.now {
            if !replayed.contains(&n.id) {
                replayed.push(n.id);
            }
        }
        for e in w.adv.events.drain(..) {
            if let AdvEvent::Banter(id) = e {
                if !replayed.contains(&id) {
                    replayed.push(id);
                }
            }
        }
    }
    assert!(
        !w.chatter.said.is_empty(),
        "길목을 건너자 이미 한 수다 목록이 비었다"
    );
    assert!(
        replayed.is_empty(),
        "이미 한 수다가 다시 나왔다: {replayed:?}"
    );
}

/// 3차 QA: `take_way`가 월드 시계를 옮겨, 밑동에 닿은 첫 틱에 C-1이 떴다(1.2초를 기다리지 않음).
#[test]
fn qa_canopy_arrival_waits_after_a_real_crossing() {
    use crate::adventure::AdvEvent;
    let mut p = crate::profile::Profile::default();
    let v = crate::ventures::get("pillar").unwrap();
    crate::ventures::start(&mut p, v);
    assert!(crate::ventures::finish(&mut p, v));
    let mut w = World::wild(crate::wild::TRUNK, Some('1'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.time = 600.0;
    w.adv.way = Some(crate::wild::Way {
        mark: ' ',
        to: crate::wild::Spot::Region(crate::wild::CANOPY_ROOT),
        arrive: Some('3'),
    });
    w.take_way();
    w.tick(&Actions::default());
    assert!(
        !w.adv.events.contains(&AdvEvent::CanopyArrive),
        "닿자마자(첫 틱) C-1이 떴다 — 둘레를 볼 틈 {}초가 없다",
        t::CANOPY_ARRIVE_WAIT
    );
    let mut seen = false;
    for _ in 0..((t::CANOPY_ARRIVE_WAIT + 0.5) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        seen |= w.adv.events.contains(&AdvEvent::CanopyArrive);
    }
    assert!(seen, "기다린 뒤에는 C-1이 뜬다");
}

/// 3차 QA: 밤인 물가 숲 지역끼리 건너면 낮으로 번쩍였다가 다시 어두워졌다.
#[test]
fn qa_night_holds_across_a_way_between_night_regions() {
    let mut p = crate::profile::Profile::default();
    for id in ["dry", "jam"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    crate::ventures::start(&mut p, crate::ventures::get("ferry").unwrap());
    let lore = crate::lore::Lore::of(&p);
    let mut w = World::wild(crate::wild::DAM, None);
    w.adv.lore = lore;
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert!(w.night > 0.99, "나루의 밤: 둑도 밤이다 {}", w.night);
    w.time = 300.0;
    w.adv.way = Some(crate::wild::Way {
        mark: ' ',
        to: crate::wild::Spot::Region(crate::wild::WATERWOOD),
        arrive: Some('7'),
    });
    w.take_way();
    w.tick(&Actions::default());
    assert!(
        w.night > 0.99,
        "밤인 지역에서 밤인 지역으로 건넜는데 밝아졌다 night={}",
        w.night
    );
}

/// 3차 QA: 허공에 가라앉는 동안 쓰러져 다시 서면 가라앉기가 남아, 쉰 자리에서 깬 뒤에도 밑동으로 떨어졌다.
#[test]
fn qa_respawn_clears_a_pending_air_fall() {
    use crate::adventure::Transition;
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    let camp = w.player.pos;
    w.adv.save_pos = camp;
    let air = *w.room.air.first().unwrap();
    w.player.pos = air;
    w.player.prev_pos = air;
    for _ in 0..5 {
        w.tick(&Actions::default());
    }
    assert!(w.air_fall.is_some());
    w.player.hp = 0;
    w.respawn_at_save();
    assert!(w.air_fall.is_none(), "다시 섰는데 가라앉는 중이 남았다");
    for _ in 0..((t::AIR_FALL_SINK + 0.3) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(
        w.adv
            .fade
            .as_ref()
            .is_none_or(|f| f.kind != Transition::Climb(-2)),
        "쉰 자리에서 깬 뒤 밑동으로 떨어졌다"
    );
}

/// 3차 QA: 함께 치기(차기)가 벽 너머의 적도 쳤다.
#[test]
fn qa_together_kick_does_not_reach_through_walls() {
    let mut w = World::wild(crate::wild::HILL, None);
    w.enemies.clear();
    w.no_damage = true;
    // 서 있을 수 있는 자리 곁에 벽이 있고, 벽 너머(같은 단·서 있을 수 있는 자리)가 있는 곳을 찾는다.
    let mut found = None;
    'find: for cy in 2..40 {
        for cx in 2..60 {
            let p = crate::map::cell_center(cx, cy);
            if w.room.is_solid(p, 5.0) {
                continue;
            }
            for k in 0..16 {
                let a = k as f32 / 16.0 * std::f32::consts::TAU;
                let q = p + vec2(a.cos(), a.sin()) * 28.0;
                if !w.room.is_solid(q, 5.0) && w.room.same_level(p, q) && !w.room.clear_line(p, q) {
                    found = Some((p, q));
                    break 'find;
                }
            }
        }
    }
    let (p, q) = found.expect("언덕에는 벽 너머 자리가 있다");
    w.player.pos = p;
    w.player.prev_pos = p;
    let behind = Some(q);
    let q = behind.unwrap();
    let mut e = Enemy::new(Kind::FieldMouse, q);
    e.knotted = true;
    w.enemies.push(e);
    let hp0 = w.enemies[0].hp;
    let mut deaths = Vec::new();
    w.together_kick(p, (q - p).normalize(), false, &mut deaths);
    assert_eq!(w.enemies[0].hp, hp0, "벽 너머 적을 찼다");
}

/// 덜어 낸 받아치기(0394): 성공 한 번에 고리 하나, 불똥 다섯, 반짝 터짐 하나 — 예전엔 고리 둘·불똥 열.
#[test]
fn parry_feedback_is_light() {
    let mut w = World::new();
    w.juice.fx.clear();
    w.parry_feedback();
    let rings = w
        .juice
        .fx
        .iter()
        .filter(|f| matches!(f.kind, FxKind::Ring { .. }))
        .count();
    let sparks = w
        .juice
        .fx
        .iter()
        .filter(|f| matches!(f.kind, FxKind::Spark { .. }))
        .count();
    let sheets = w
        .juice
        .fx
        .iter()
        .filter(|f| matches!(f.kind, FxKind::Sheet { .. }))
        .count();
    assert_eq!((rings, sparks, sheets), (1, 5, 1));
    assert!(t::PARRY_LIGHT_MUL <= 0.5);
    assert!(w.juice.audio.played(sfx::Id::Parry));
}

/// 벽 쿵의 파편은 벽에 닿은 자리에서(0395): 대각선으로 날아와 왼쪽 벽에 박혀도 고리는 벽 면에, 불똥은 벽에서 바깥(오른쪽)으로.
#[test]
fn wall_slam_bursts_where_the_body_meets_the_wall() {
    let mut w = World::new();
    w.enemies.clear();
    let x0 = w.room.inner.x;
    let mut e = Enemy::new(Kind::FieldMouse, vec2(x0 + 12.0, w.player.pos.y));
    e.hurt(0, vec2(-1.0, 0.6).normalize(), 400.0, 0.5);
    e.slam = 1;
    w.enemies.push(e);
    w.juice.fx.clear();
    let mut seen = false;
    for _ in 0..8 {
        w.tick(&Actions::default());
        if w.enemies.iter().any(|e| e.slam_wall != Vec2::ZERO) {
            // 예전 센 타의 충격을 벽에서(0398): 흰 고리·충격 그림이 벽 면에, 그림·불똥은 벽 바깥쪽(오른쪽)으로.
            let ring = w
                .juice
                .fx
                .iter()
                .find(|f| matches!(f.kind, FxKind::Ring { color, .. } if color == WHITE))
                .expect("벽 쿵의 흰 고리");
            assert!(
                ring.pos.x <= x0 + 1.0,
                "고리가 벽 면에 {} (벽 {x0})",
                ring.pos.x
            );
            let sheet = w
                .juice
                .fx
                .iter()
                .find(|f| {
                    matches!(
                        f.kind,
                        FxKind::Sheet {
                            vfx: crate::vfx::Vfx::Impact,
                            ..
                        }
                    )
                })
                .expect("벽 쿵의 충격 그림");
            // 충격 그림은 벽을 향하고(왼쪽 벽이면 화살이 왼쪽 = 2) 터지는 면이 벽 면에 붙는다(0400).
            assert!(
                matches!(sheet.kind, FxKind::Sheet { turn: 2, .. }),
                "충격 그림은 벽을 향한다"
            );
            let front = sheet.pos.x - crate::vfx::IMPACT_FRONT;
            assert!(
                (front - x0).abs() <= 1.5,
                "터지는 면이 벽 면에 {front} (벽 {x0})"
            );
            let sparks: Vec<_> = w
                .juice
                .fx
                .iter()
                .filter(|f| matches!(f.kind, FxKind::Spark { .. }))
                .collect();
            assert!(!sparks.is_empty());
            assert!(
                sparks.iter().all(|s| s.vel.x > 0.0),
                "불똥은 벽에서 바깥으로"
            );
            seen = true;
            break;
        }
    }
    assert!(seen, "벽 쿵이 났다");
}

/// 센 타는 흙 충격(0398): 흙빛 고리와 보이지 않는 빛을 두고, 맞는 순간만 예전처럼 흰 고리 + 충격 그림 앞 세 칸(0403, 방향은 반대).
/// 충격 그림을 끝까지(점 동그라미·흩어지는 조각) 그리는 건 벽 쿵 몫이다.
#[test]
fn heavy_hit_leaves_an_earthy_shock_not_the_wall_slam_burst() {
    let mut w = World::new();
    w.enemies.clear();
    let at = w.player.pos + vec2(14.0, 0.0);
    w.enemies.push(Enemy::new(Kind::FieldMouse, at));
    w.juice.fx.clear();
    let s = crate::combat::Strike {
        id: 7,
        kind: crate::combat::StrikeKind::Heavy,
        shape: crate::combat::Shape::Circle {
            center: at,
            r: 12.0,
        },
        damage: 1,
        knockback: 60.0,
        stun: 0.3,
        hitstop: 0.0,
        shake: 0.0,
        finisher: false,
        poison: 0.0,
        crush: false,
        src: 0,
        burr: 0.0,
    };
    w.apply_strike(Some(s), &mut Vec::new());
    let fx = &w.juice.fx;
    let impact = crate::vfx::Vfx::Impact;
    let heads: Vec<f32> = fx
        .iter()
        .filter(|f| matches!(f.kind, FxKind::Sheet { vfx, .. } if vfx == impact))
        .map(|f| f.dur)
        .collect();
    // 오른쪽으로 민 타: 터지는 면이 내 쪽(왼쪽, 넷째 4분의 1 = 2)을 보고 살은 미는 쪽(오른쪽)으로 뻗는다(0403 "방향이 반전").
    assert!(
        fx.iter()
            .any(|f| matches!(f.kind, FxKind::Sheet { vfx, turn: 2, .. } if vfx == impact)),
        "충격 그림이 미는 쪽으로 뻗는다"
    );
    assert_eq!(heads.len(), 1, "맞는 순간의 충격 그림 하나");
    assert!(
        (heads[0] - HEAVY_POP_FRAMES as f32 / impact.spec().fps).abs() < 1e-4
            && heads[0] < impact.dur(),
        "앞 칸만 — 끝까지는 벽 쿵 몫: {heads:?}"
    );
    assert!(
        fx.iter()
            .any(|f| matches!(f.kind, FxKind::Ring { color, .. } if color == WHITE)),
        "맞는 순간의 흰 고리"
    );
    assert!(
        fx.iter()
            .any(|f| matches!(f.kind, FxKind::Ring { color, .. } if color == DIRT)),
        "흙빛 고리"
    );
    assert!(
        fx.iter().any(|f| matches!(f.kind, FxKind::Flash)),
        "센 타는 여전히 둘레를 밝힌다"
    );
}

/// 쓰러뜨린 강타도 벽 쿵(0401, 사장 "벽꽝 한번도 못봄"): 강타가 잡몹을 한 방에 쓰러뜨려 살아 날아가야 나는 벽 쿵이 안 났다.
/// 콤보 마무리 타도 같다(0402).
/// 벽 곁에서 쓰러뜨리면 몸을 벽까지 옮겨 벽 쿵(충격 그림이 벽 면에)과 함께 쓰러지고, 벽에서 멀면 그 자리에서 그냥 쓰러진다.
#[test]
fn heavy_kill_near_the_wall_still_slams() {
    for (gap, want, kind) in [
        (16.0f32, true, crate::combat::StrikeKind::Heavy),
        (120.0, false, crate::combat::StrikeKind::Heavy),
        // 콤보 마무리 타도(0402).
        (16.0, true, crate::combat::StrikeKind::Claw(2)),
    ] {
        let mut w = World::new();
        w.enemies.clear();
        let x0 = w.room.inner.x;
        let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, w.player.pos.y));
        e.pos.x = x0 + e.radius() + gap;
        let (at, r) = (e.pos, e.radius());
        w.enemies.push(e);
        w.juice.fx.clear();
        let s = crate::combat::Strike {
            id: 7,
            kind,
            shape: crate::combat::Shape::Circle {
                center: at,
                r: 12.0,
            },
            damage: 99,
            knockback: 205.0 * 1.7,
            stun: 0.85,
            hitstop: 0.0,
            shake: 0.0,
            finisher: true,
            poison: 0.0,
            crush: false,
            burr: 0.0,
            src: 0,
        };
        let mut deaths = Vec::new();
        w.resolve_strike(s, at + vec2(10.0, 0.0), vec2(-1.0, 0.0), false, &mut deaths);
        assert_eq!(deaths.len(), 1, "쓰러진다");
        // 벽 쿵의 충격 그림은 끝까지 그린다(맞는 순간의 앞 세 칸, 0403과 구별).
        let sheet = w.juice.fx.iter().find(|f| {
            matches!(
                f.kind,
                FxKind::Sheet {
                    vfx: crate::vfx::Vfx::Impact,
                    ..
                }
            ) && f.dur >= crate::vfx::Vfx::Impact.dur() - 1e-3
        });
        assert_eq!(sheet.is_some(), want, "{kind:?} 벽에서 {gap}px");
        if want {
            assert!(
                (sheet.unwrap().pos.x - crate::vfx::IMPACT_FRONT - x0).abs() < 1.5,
                "충격 그림이 벽 면에"
            );
            assert!(
                (deaths[0].0.x - (x0 + r)).abs() < 1.5,
                "몸이 벽까지 밀려 거기서 쓰러진다 {:?}",
                deaths[0].0
            );
        } else {
            assert_eq!(deaths[0].0, at, "멀면 맞은 자리에서");
        }
    }
}

/// 벽 쿵이 걸린 타(강타·콤보 마무리, 0402)에 벽 곁·구석·기둥 옆에서 어느 쪽으로 맞아도(사장 "벽에 끼이는 버그 다시 발생하지 않도록"):
/// 산 적은 날아가 벽 쿵으로 튕긴 뒤에도 벽 속에 남거나 벽 너머로 나가지 않고, 쓰러뜨린 적을 벽까지 옮길 때(0401)도
/// 옮긴 자리가 벽 밖이고 지나온 길이 벽을 넘지 않는다. 1px 안쪽은 봐준다 — 큰 몸(우두머리)이 강타에 기둥 모서리로
/// 밀리면 몇 틱 1px 못 되게 걸쳤다가 스스로 빠져나온다(벽 쿵 전부터 있던 모서리 밀어내기, 눈에 안 보임).
#[test]
fn slam_strikes_never_put_an_enemy_in_or_through_a_wall() {
    let mut bad = Vec::new();
    let mut checked = 0;
    let mut slams = 0;
    let (mut pr, mut ev) = (Vec::new(), Vec::new());
    for rows in &LODGE_ROOMS {
        let room = lodge_room(rows);
        for kind in [Kind::FieldMouse, Kind::SewerRat, Kind::Chief] {
            for sx in 0..30 {
                for sy in 0..20 {
                    let at = vec2(1.0 * 16.0 + sx as f32 * 5.0, 1.0 * 16.0 + sy as f32 * 5.0);
                    let probe = Enemy::new(kind, at);
                    let r = probe.radius();
                    if room.is_solid(at, r) {
                        continue;
                    }
                    for a in 0..12 {
                        let ang = a as f32 * std::f32::consts::TAU / 12.0 + 0.13;
                        let dir = vec2(ang.cos(), ang.sin());
                        for (claw, knock) in [(false, 400.0f32 * 1.7), (true, 400.0)] {
                            let s = crate::combat::Strike {
                                id: 9,
                                kind: if claw {
                                    crate::combat::StrikeKind::Claw(2)
                                } else {
                                    crate::combat::StrikeKind::Heavy
                                },
                                shape: crate::combat::Shape::Circle { center: at, r: 4.0 },
                                damage: 0,
                                knockback: knock,
                                stun: 0.85,
                                hitstop: 0.0,
                                shake: 0.0,
                                finisher: true,
                                poison: 0.0,
                                burr: 0.0,
                                crush: false,
                                src: 0,
                            };
                            // 산 적: 날아가 박히고 튕긴 뒤까지.
                            let mut e = Enemy::new(kind, at);
                            e.asleep = false;
                            e.receive(&s, at - dir * 6.0, dir);
                            checked += 1;
                            for _ in 0..90 {
                                let from = e.pos;
                                e.update(
                                    at - dir * 40.0,
                                    true,
                                    &room,
                                    t::TICK_DT,
                                    &mut pr,
                                    &mut ev,
                                );
                                slams += i32::from(e.slammed);
                                e.slammed = false;
                                let crossed = (1..10).any(|i| {
                                    room.is_solid(from + (e.pos - from) * (i as f32 / 10.0), 0.5)
                                });
                                if room.is_solid(e.pos, r - 1.0) || crossed {
                                    bad.push(("산", kind, at, a, claw, e.pos));
                                    break;
                                }
                            }
                            pr.clear();
                            ev.clear();
                            // 쓰러뜨린 적: 벽까지 옮길 자리.
                            let mut e = Enemy::new(kind, at);
                            e.hurt(0, dir, knock * e.sp().knock_mul, 0.85);
                            e.vel = dir * knock * e.sp().knock_mul;
                            if let Some((to, _)) = e.slam_ahead(&room) {
                                let crossed = (1..20).any(|i| {
                                    room.is_solid(at + (to - at) * (i as f32 / 20.0), 0.5)
                                });
                                if room.is_solid(to, r - 1.0) || crossed {
                                    bad.push(("쓰러짐", kind, at, a, claw, to));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 0 && slams > 0, "{checked} {slams}");
    assert!(
        bad.is_empty(),
        "{}/{checked} 벽 안·너머, 예: {:?}",
        bad.len(),
        &bad[..bad.len().min(6)]
    );
}

/// 수관 마을 잡몹(0385): 줄기 속엔 송충이가 천장에 매달려(맞지 않는다) 있고, 가지 층엔 말벌 셋·하늘소 셋.
#[test]
fn canopy_mobs_sit_on_their_layers() {
    let trunk = World::wild(crate::wild::TRUNK, Some('1'));
    let cats: Vec<_> = trunk
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Caterpillar)
        .collect();
    assert!(cats.len() >= 6, "송충이 떼");
    assert!(cats.iter().all(|e| e.hanging() && !e.hittable()));
    let boughs = World::wild(crate::wild::BOUGHS, Some('1'));
    let n = |k| boughs.enemies.iter().filter(|e| e.kind == k).count();
    assert_eq!((n(Kind::Wasp), n(Kind::Longhorn)), (3, 3));
    // 다른 지역에서 같은 글자는 잡몹이 아니다(자리 안의 뜻).
    let hill = World::wild(crate::wild::HILL_FULL, None);
    assert!(hill
        .enemies
        .iter()
        .all(|e| !matches!(e.kind, Kind::Caterpillar | Kind::Wasp | Kind::Longhorn)));
}

/// 송충이(0385): 곁에 오면 실을 타고 떨어진다 — 떨어지는 동안은 안 맞고, 내려앉으면 맞는다.
#[test]
fn caterpillar_drops_on_its_thread_when_you_pass_under() {
    let mut w = World::wild(crate::wild::TRUNK, Some('1'));
    w.no_damage = true;
    let i = w
        .enemies
        .iter()
        .position(|e| e.kind == Kind::Caterpillar)
        .unwrap();
    let at = w.enemies[i].pos;
    w.enemies.retain(|e| e.pos == at);
    w.player.pos = at + vec2(t::CATER_DROP_NEAR - 8.0, 0.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    w.tick(&Actions::default());
    let e = &w.enemies[0];
    assert!(!e.hanging(), "깼다");
    assert!(e.arriving().is_some() && !e.hittable(), "떨어지는 중");
    for _ in 0..((t::CATER_DROP_TIME + 0.1) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.enemies[0].hittable(), "내려앉았다");
}

/// 말벌(0385): 셋이 번갈아 — 한 번에 하나만 겨누거나 찌르고, 시간이 지나면 둘 이상이 찔렀다.
#[test]
fn wasps_take_turns() {
    use crate::enemy::State;
    let mut w = World::wild(crate::wild::BOUGHS, Some('2'));
    w.no_damage = true;
    w.enemies.retain(|e| e.kind == Kind::Wasp);
    // 개발 자리 `2`는 둥지에서 열두 칸 서쪽 — 둥지 곁으로 옮겨 깨운다.
    w.player.pos = w.enemies[0].pos + vec2(-40.0, 0.0);
    let mut struck = std::collections::BTreeSet::new();
    for _ in 0..(12.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        let busy: Vec<_> = w
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e.state, State::Windup { .. } | State::Charge { .. }))
            .map(|(i, _)| i)
            .collect();
        assert!(busy.len() <= 1, "한 번에 하나: {busy:?}");
        struck.extend(busy);
    }
    assert!(struck.len() >= 2, "번갈아 찔렀다: {struck:?}");
}

/// 하늘소(0385): 머리로 밀면 3칸쯤 밀려나고, 뒤에서 친 타는 두 배.
#[test]
fn longhorn_shoves_three_cells_and_its_rear_is_soft() {
    use crate::combat::{Shape, StrikeKind};
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.enemies.clear();
    let start = w.player.pos;
    let mut e = Enemy::new(Kind::Longhorn, start + vec2(28.0, 0.0));
    e.facing = vec2(-1.0, 0.0);
    w.enemies.push(e);
    let hp = w.player.hp;
    let mut hit_at = None;
    for _ in 0..(4.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        if hit_at.is_none() && w.player.hp < hp {
            hit_at = Some(w.player.pos);
        }
    }
    let at = hit_at.expect("밀렸다");
    let pushed = at.x - w.player.pos.x;
    assert!(pushed > 36.0, "3칸쯤: {pushed}");
    // 뒤가 약점.
    let blow = |w: &mut World, from: Vec2| {
        w.enemies.clear();
        let mut e = Enemy::new(Kind::Longhorn, w.player.pos + vec2(40.0, 0.0));
        e.facing = vec2(-1.0, 0.0);
        let (at, hp) = (e.pos, e.hp);
        w.enemies.push(e);
        let s = Strike {
            id: 9,
            kind: StrikeKind::Claw(0),
            shape: Shape::Circle { center: at, r: 8.0 },
            damage: 1,
            knockback: 0.0,
            stun: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: false,
            src: 0,
        };
        let mut deaths = Vec::new();
        w.resolve_strike(s, at + from, vec2(1.0, 0.0), false, &mut deaths);
        hp - w.enemies[0].hp
    };
    assert_eq!(blow(&mut w, vec2(-12.0, 0.0)), 1, "앞");
    assert_eq!(blow(&mut w, vec2(12.0, 0.0)), t::LONGHORN_REAR_MUL, "뒤");
}

/// 다투는 마을(C-2, 0406): `fall`이 끝난 기록으로 가지 층 광장 곁에 서면 `CanopyPlaza`가 한 번(그 전엔 없다), 광장엔 세 쪽·아이·
/// 모모·하미가 서고 수수는 아직이다. 둥지의 번쩍(`Cue::NestGlint`)이 `Fact::NestSeen`을 내 `quarrel`을 끝내면 수수가 줄기 곁에 선다.
#[test]
fn plaza_starts_the_quarrel_once_and_the_nest_glint_ends_it() {
    use crate::adventure::AdvEvent;
    use crate::lore::{Folk, Lore};
    use crate::ventures::{self, Fact, Stage};
    let run = |w: &mut World, secs: f32| {
        for _ in 0..(secs / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
    };
    let plaza = |w: &World| {
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::CanopyPlaza)
            .count()
    };
    let mut p = crate::profile::Profile::default();
    for id in ["pillar", "fall"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
    }
    // `fall`을 하는 중(가지 층에 막 선 때): 광장 장면은 아직.
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.adv.lore = Lore::of(&p);
    run(&mut w, t::CANOPY_ARRIVE_WAIT + 1.0);
    assert_eq!(plaza(&w), 0);
    // 끝난 뒤: 한 번.
    for id in ["pillar", "fall"] {
        ventures::finish(&mut p, ventures::get(id).unwrap());
    }
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.adv.lore = Lore::of(&p);
    run(&mut w, t::CANOPY_ARRIVE_WAIT + 2.0);
    assert_eq!(plaza(&w), 1);
    let here: Vec<Folk> = w.folk_here().into_iter().map(|(f, _)| f).collect();
    for f in [
        Folk::Upper(0),
        Folk::Upper(1),
        Folk::Upper(2),
        Folk::Upper(3),
        Folk::Momo,
        Folk::Hami,
    ] {
        assert!(here.contains(&f), "{f:?}가 광장에");
    }
    assert!(!here.contains(&Folk::Susu), "수수는 장면 뒤에");
    // 둥지는 줄기 위, 지도 안(카메라가 갈 수 있는 곳).
    let nest = w.far_nest_at().expect("가지 층엔 둥지가 보인다");
    assert!(nest.y > 0.0 && nest.y < 9.0 * 16.0, "{nest:?}");
    // 앱이 시작하고, 장면 끝의 번쩍이 끝낸다.
    ventures::start(&mut p, ventures::get("quarrel").unwrap());
    w.adv.lore = Lore::of(&p);
    // 장면(C-2)을 건너뛰어도 끝의 번쩍이 `quarrel`을 끝낸다(QA 0440 뒤 — 전엔 영영 안 끝났다).
    w.adv.events.clear();
    skip_scene(crate::cutscene::canopy_quarrel(&w), &mut w);
    assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::NestSeen)));
    w.adv.events.clear();
    w.cue(Cue::NestGlint, nest);
    assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::NestSeen)));
    assert!(ventures::finish_on(&mut p, crate::atlas::CANOPY, Fact::NestSeen).is_some());
    assert_eq!(Lore::of(&p).stage("quarrel"), Stage::Done);
    w.adv.lore = Lore::of(&p);
    assert!(w.folk_here().iter().any(|(f, _)| *f == Folk::Susu));
    // 다른 층(밑동)엔 둥지도 광장 장면도 없다.
    let mut w = World::wild(crate::wild::CANOPY_ROOT, Some('1'));
    w.adv.lore = Lore::of(&p);
    assert!(w.far_nest_at().is_none());
    run(&mut w, t::CANOPY_ARRIVE_WAIT + 1.0);
    assert_eq!(plaza(&w), 0);
}

/// 광장 사람에게 말을 걸면(C-2, 0406): 세 쪽·아이는 저마다, 수관 마을의 모모는 놀이 중 — 언덕의 갈래(원정대 귀환 등)로 새지 않는다.
#[test]
fn plaza_folk_talk_their_own_lines() {
    use crate::lore::{meet, record_meet, Folk, Lore, Meet};
    let mut p = crate::profile::Profile::default();
    for id in ["tracks", "herd", "stork", "mark"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let l = Lore::of(&p);
    let canopy = Some(crate::atlas::CANOPY);
    assert_eq!(meet(Folk::Momo, canopy, &l), Meet::MomoCanopy);
    for k in 0..4 {
        assert_eq!(meet(Folk::Upper(k), canopy, &l), Meet::UpperChat(k));
    }
    assert_eq!(meet(Folk::Susu, canopy, &l), Meet::SusuChat);
    for m in [Meet::MomoCanopy, Meet::UpperChat(0), Meet::SusuChat] {
        assert!(!record_meet(&mut p, m), "{m:?}는 기록을 바꾸지 않는다");
    }
}

/// 연결 자리(C-3, M6): 도토에게 처음 말을 걸면 `knots`가 시작되고 북서 끝 가지 말뚝에 지킬 것이 선다(수수가 곁에).
/// 묶을 때마다 다음 말뚝으로, 셋을 다 묶으면 지키기가 걷히고 도토·수수는 옛 승강대 틀 앞에 선다.
#[test]
fn knots_walk_three_posts_and_end_at_the_lift_frame() {
    use crate::lore::{meet, record_knot, record_meet, Folk, Lore, Meet};
    use crate::ventures::{self, Stage};
    let mut p = crate::profile::Profile::default();
    let q = ventures::get("quarrel").unwrap();
    ventures::start(&mut p, q);
    ventures::finish(&mut p, q);
    let mut w = World::wild(crate::wild::BOUGHS, Some(crate::lore::DOTO_MARK));
    let sync = |w: &mut World, p: &crate::profile::Profile| {
        w.adv.lore = Lore::of(p);
        w.apply_facts();
    };
    sync(&mut w, &p);
    assert!(w.guard.is_none(), "도토와 말하기 전엔 지킬 것이 없다");
    let canopy = Some(crate::atlas::CANOPY);
    assert_eq!(meet(Folk::Doto, canopy, &w.adv.lore), Meet::DotoFirst);
    assert!(record_meet(&mut p, Meet::DotoFirst));
    assert_eq!(ventures::stage(&p, "knots"), Stage::Doing);
    sync(&mut w, &p);
    for (i, mark) in crate::wild::KNOT_MARKS.iter().enumerate() {
        let post = w.wild_mark(*mark).expect("말뚝 자리");
        let g = w.guard.as_ref().expect("지킬 것");
        assert_eq!(g.at, post, "{i}째 말뚝");
        let susu = w
            .folk_here()
            .into_iter()
            .filter(|(f, _)| *f == Folk::Susu)
            .map(|(_, q)| q)
            .collect::<Vec<_>>();
        if i < 2 {
            assert_eq!(susu.len(), 1, "수수는 하나");
            assert!(susu[0].distance(post) < 20.0, "수수는 말뚝 곁");
            assert_eq!(
                crate::lore::companion_at(crate::atlas::CANOPY, &w.adv.lore),
                None
            );
        } else {
            // 셋째 자리(0408): 수수는 손이 남아 동행 — 말뚝 곁의 사람으로 따로 서지 않는다(수수가 둘 보이지 않게).
            assert!(susu.is_empty(), "셋째 자리의 수수는 동행: {susu:?}");
            assert_eq!(
                crate::lore::companion_at(crate::atlas::CANOPY, &w.adv.lore),
                Some(Who::Susu)
            );
            w.sync_companion();
            assert_eq!(w.companion.map(|c| c.who), Some(Who::Susu));
        }
        let tied = w.knot_posts().iter().filter(|(_, t)| *t).count();
        assert_eq!(tied, i);
        assert_eq!(meet(Folk::Doto, canopy, &w.adv.lore), Meet::DotoChat);
        assert!(record_knot(&mut p, i as u8 + 1));
        sync(&mut w, &p);
    }
    assert_eq!(ventures::stage(&p, "knots"), Stage::Done);
    assert!(w.guard.is_none());
    assert!(w.knot_posts().iter().all(|(_, t)| *t));
    let lift = w.lift_frame_at().expect("옛 승강대 틀");
    for who in [Folk::Doto, Folk::Susu] {
        let at = w
            .folk_here()
            .into_iter()
            .find(|(f, _)| *f == who)
            .map(|(_, q)| q)
            .expect("틀 앞에");
        assert!(at.distance(lift) < 32.0, "{who:?} {at:?} {lift:?}");
    }
    // 같은 토막을 두 번 적지 않는다.
    assert!(!record_knot(&mut p, 3));
    // 셋을 다 묶으면 동행은 (이 조각에서는) 끝 — 승강대·까치 내외 조각에서 늘린다.
    assert_eq!(
        crate::lore::companion_at(crate::atlas::CANOPY, &w.adv.lore),
        None
    );
}

/// 수수와 함께 치기 "줄 당기기"(0408): 곁에서 특기 버튼 → 수수가 보는 쪽으로 갈고리 줄을 던지고, 걸리면 줄 위의 적이
/// Naïl 쪽으로 끌려와 2초 뒤집힌다(`State::Down`). 줄 밖의 적은 그대로, 평소 필살기는 나가지 않는다.
#[test]
fn susu_companion_pulls_the_line_and_flips_foes_on_it() {
    use crate::wild::Companion;
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    w.no_damage = true;
    let p = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(Companion::new(
        Who::Susu,
        Companion::post(p, vec2(1.0, 0.0)),
    ));
    let at = [
        vec2(30.0, 0.0),
        vec2(60.0, 4.0),
        vec2(90.0, -4.0),
        vec2(40.0, 36.0),
    ];
    for f in at {
        let mut e = Enemy::new(Kind::FieldMouse, p + f);
        e.knotted = true;
        e.hp = 20;
        e.max_hp = 20;
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.player.sp = t::SP_MAX;
    w.tick(&Actions {
        special: true,
        ..Default::default()
    });
    assert_eq!(w.hand.fill, 0.0);
    assert!(w.player.sp_full(), "평소 필살기는 나가지 않았다");
    let pl = w.companion.unwrap().pull.expect("갈고리 줄을 던졌다");
    assert!(
        pl.to.x > p.x + 100.0,
        "줄은 보는 쪽으로 멀리: {}",
        pl.to.x - p.x
    );
    // 갈고리가 날아가는 동안은 아직 아무도 안 걸렸다.
    assert!(w.enemies.iter().all(|e| e.hp == 20));
    let mut flipped = [false; 4];
    for _ in 0..40 {
        w.tick(&Actions::default());
        for (i, e) in w.enemies.iter().enumerate() {
            flipped[i] |= matches!(e.state, crate::enemy::State::Down { .. });
        }
        if !w.companion.unwrap().busy() {
            break;
        }
    }
    assert!(!w.companion.unwrap().busy(), "당긴 뒤 줄을 거뒀다");
    assert_eq!(w.stats.together, 1);
    for (i, e) in w.enemies.iter().enumerate() {
        if i < 3 {
            assert!(flipped[i], "줄 위의 적 {i}은 뒤집혔다");
            assert!(e.hp <= 20 - t::TOGETHER_DMG);
            assert!(e.pos.x < p.x + at[i].x, "Naïl 쪽으로 끌려왔다 {i}");
        } else {
            assert!(!flipped[i] && e.hp == 20, "줄 밖의 적은 그대로");
        }
    }
}

/// 연결 자리의 지키기(C-3): 다가가면 시작해 수수의 장면을 부르고(`GuardBeat::Knot`), 털러 오는 것은 송충이·막아서는 것은 말벌 —
/// 허공 칸에는 서지 않는다.
#[test]
fn knot_guard_sends_caterpillars_and_wasps_off_the_air() {
    use crate::adventure::{AdvEvent, GuardBeat};
    let mut p = crate::profile::Profile::default();
    let q = crate::ventures::get("quarrel").unwrap();
    crate::ventures::start(&mut p, q);
    crate::ventures::finish(&mut p, q);
    crate::ventures::start(&mut p, crate::ventures::get("knots").unwrap());
    let mut w = World::wild(crate::wild::BOUGHS, Some('3'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.apply_facts();
    w.enemies.clear();
    let post = w.guard.as_ref().unwrap().at;
    w.player.pos = post + vec2(0.0, 12.0);
    let mut kinds = Vec::new();
    for _ in 0..(12.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        for e in &w.enemies {
            if e.alive && !kinds.contains(&e.kind) {
                kinds.push(e.kind);
                assert!(!w.room.over_air(e.pos), "{:?}가 허공에 섰다", e.kind);
            }
        }
    }
    assert!(w.adv.events.contains(&AdvEvent::GuardBeat(GuardBeat::Knot)));
    assert!(kinds.contains(&Kind::Caterpillar), "{kinds:?}");
    assert!(kinds.contains(&Kind::Wasp), "{kinds:?}");
}

/// 꼭대기 시험 월드(0409): 기록이 없으면 까치 내외는 싸움 중 — 둘 다 깨어난다.
fn magpie_world() -> World {
    let mut w = World::wild(crate::wild::TOP, Some('2'));
    // 꼭대기의 주인은 기록대로 선다(0410): 셋을 다 묶었고 까치 일을 하는 중.
    let mut p = crate::profile::Profile::default();
    magpie_ready(&mut p);
    let v = crate::ventures::get("magpie").unwrap();
    crate::ventures::start(&mut p, v);
    w.adv.lore = crate::lore::Lore::of(&p);
    w.no_damage = true;
    w.tick(&Actions::default());
    w
}

/// 까치 일 앞까지의 사건을 다 끝낸 기록(셋을 다 묶었다 — 줄사다리가 내려온다).
fn magpie_ready(p: &mut crate::profile::Profile) {
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "magpie")
    {
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
}

/// 까치 내외의 사건(0410): 셋을 다 묶기 전엔 없고, 묶은 뒤엔 둥지에서 기다리다(곁에 서면 C-4로 시작) 둘 다 물러나면 끝난다.
#[test]
fn the_magpie_venture_follows_the_knots() {
    use crate::lore::{keeper_at, record_keeper_near, Keeper, Lore};
    use crate::ventures::{finish_on, Fact};
    let site = Some(crate::atlas::CANOPY);
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "knots")
    {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Away);
    assert!(!record_keeper_near(&mut p, site), "셋을 다 묶기 전엔");
    let mut w = World::wild(crate::wild::TOP, Some('2'));
    w.adv.lore = Lore::of(&p);
    w.tick(&Actions::default());
    assert!(
        !w.enemies
            .iter()
            .any(|e| crate::world::magpie::is_magpie(e.kind)),
        "묶기 전의 꼭대기는 비었다"
    );
    let mut p = crate::profile::Profile::default();
    magpie_ready(&mut p);
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Waiting);
    assert!(record_keeper_near(&mut p, site));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Fighting);
    let done = finish_on(&mut p, crate::atlas::CANOPY, Fact::KeeperCalm);
    assert_eq!(done.map(|v| v.id), Some("magpie"));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Calm);
}

/// 기다리는 까치(0410): 꼭대기에 올라 둘레를 볼 틈이 지나면 한 번 `KeeperNear`(앱이 C-4를 튼다) — 둘은 아직 자고 있다.
#[test]
fn waiting_magpies_ask_once_when_you_reach_the_top() {
    let mut w = World::wild(crate::wild::TOP, Some('2'));
    let mut p = crate::profile::Profile::default();
    magpie_ready(&mut p);
    w.adv.lore = crate::lore::Lore::of(&p);
    w.no_damage = true;
    let mut asked = 0;
    for _ in 0..(60.0 * (crate::tuning::CANOPY_ARRIVE_WAIT + 1.0)) as usize {
        w.tick(&Actions::default());
        asked += w
            .adv
            .events
            .drain(..)
            .filter(|e| matches!(e, crate::adventure::AdvEvent::KeeperNear))
            .count();
    }
    assert_eq!(asked, 1);
    assert!(w
        .enemies
        .iter()
        .filter(|e| crate::world::magpie::is_magpie(e.kind))
        .all(|e| e.asleep));
}

/// 까치를 쉬게 둔 채 한 틱(꼭대기의 날갯바람·잡동사니만 보는 시험 — 까치는 `sync_keeper`가 늘 다시 세운다).
fn tick_quiet_magpies(w: &mut World) {
    for e in w
        .enemies
        .iter_mut()
        .filter(|e| crate::world::magpie::is_magpie(e.kind))
    {
        e.state = crate::enemy::State::Rest { time: 1.0 };
    }
    w.tick(&Actions::default());
}

/// 까치 내외(0409): 꼭대기에 둘이 서고 깨어난다 — 서쪽이 마리, 동쪽이 모리, 싸움 막대는 둘.
#[test]
fn magpies_stand_on_both_sides_of_the_nest() {
    let w = magpie_world();
    assert!(w.is_duo());
    let mari = w.enemies.iter().find(|e| e.kind == Kind::Mari).unwrap();
    let mori = w.enemies.iter().find(|e| e.kind == Kind::Mori).unwrap();
    assert!(mari.pos.x < mori.pos.x);
    assert!(!mari.asleep && !mori.asleep, "싸움터에 들어서 있다");
    assert!(w.keeper_awake());
}

/// 번갈아 내리꽂고, 넷째마다 둘이 함께(둘 다 겨누는 때가 있다) — 혼자 겨누는 동안 다른 하나는 겨누지 않는다.
#[test]
fn magpies_take_turns_and_dive_together() {
    use crate::enemy::State;
    let mut w = magpie_world();
    let mut together = false;
    let mut solo = std::collections::BTreeSet::new();
    for _ in 0..(40.0 / t::TICK_DT) as usize {
        // 날개에 밀려 허공으로 떨어지지 않게 둥지 남쪽에 붙어 선다.
        let nest = w.keeper.unwrap().nest;
        w.player.pos = nest + vec2(0.0, 40.0);
        w.player.prev_pos = w.player.pos;
        w.tick(&Actions::default());
        let busy: Vec<&Enemy> = w
            .enemies
            .iter()
            .filter(|e| {
                crate::world::magpie::is_magpie(e.kind)
                    && matches!(e.state, State::Windup { .. } | State::Charge { .. })
            })
            .collect();
        match busy.len() {
            2 => {
                assert!(
                    busy.iter().all(|e| e.summons == 1),
                    "둘이 겨누면 함께 겨눈 것"
                );
                together = true;
            }
            1 if busy[0].summons == 0 => {
                solo.insert(busy[0].kind == Kind::Mari);
            }
            _ => {}
        }
    }
    assert!(together, "둘이 함께 내리꽂았다");
    assert_eq!(solo.len(), 2, "둘 다 혼자서도 내리꽂았다: {solo:?}");
}

/// 받아친 내리꽂기: 그 까치가 바닥에서 `MAGPIE_FLOP` 버둥댄다(날지 않는다 — 친다).
#[test]
fn parried_magpie_flops_on_the_ground() {
    use crate::enemy::State;
    let mut e = Enemy::new(Kind::Mari, vec2(100.0, 100.0));
    e.state = State::Charge {
        dir: vec2(1.0, 0.0),
        time: 0.1,
    };
    assert!(e.flying());
    e.on_parried();
    match e.state {
        State::Down { time } => assert!((time - t::MAGPIE_FLOP).abs() < 1e-4),
        s => panic!("주저앉음이 아니다: {s:?}"),
    }
    assert!(!e.flying(), "바닥에 떨어졌다");
}

/// 하나가 물러나면 남은 하나가 깨어나고(잡동사니가 는다), 둘 다 물러나면 `KeeperCalm`.
#[test]
fn one_magpie_spent_rouses_the_other_and_both_end_the_fight() {
    let mut w = magpie_world();
    let i = w.enemies.iter().position(|e| e.kind == Kind::Mari).unwrap();
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    w.tick(&Actions::default());
    let mori = w.enemies.iter().find(|e| e.kind == Kind::Mori).unwrap();
    assert!(mori.roused, "모리가 깼다");
    w.drop_junk();
    let n = w.yard.as_ref().unwrap().branches.len();
    assert!(n > t::MAGPIE_JUNK as usize, "더 많이 떨군다: {n}");
    let j = w.enemies.iter().position(|e| e.kind == Kind::Mori).unwrap();
    w.enemies[j].hp = 0;
    w.enemies[j].spent = true;
    w.adv.events.clear();
    // 깨어나는 연출의 멈춤(히트스톱)이 지나도록.
    for _ in 0..(1.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.yard.as_ref().unwrap().calm);
    assert!(w.adv.events.iter().any(|e| matches!(
        e,
        crate::adventure::AdvEvent::Venture(crate::ventures::Fact::KeeperCalm)
    )));
}

/// 날갯바람: 원판 안의 플레이어를 둥지에서 바깥으로 민다 — 다치지 않는다.
#[test]
fn magpie_wing_pushes_away_from_the_nest() {
    let mut w = magpie_world();
    w.no_damage = false;
    let nest = w.keeper.unwrap().nest;
    w.player.pos = nest + vec2(0.0, 36.0);
    w.player.prev_pos = w.player.pos;
    let (hp, d0) = (w.player.hp, w.player.pos.distance(nest));
    w.magpie_push(w.player.pos + vec2(10.0, 0.0));
    for _ in 0..(t::MAGPIE_PUSH_TIME / t::TICK_DT) as usize + 2 {
        tick_quiet_magpies(&mut w);
    }
    let d1 = w.player.pos.distance(nest);
    assert!(d1 - d0 > 24.0, "둥지에서 멀어졌다: {d0} → {d1}");
    assert_eq!(w.player.hp, hp, "다치지 않는다");
}

/// 두두의 깃(0412): 날갯바람에 절반만 밀린다.
#[test]
fn the_stork_feather_halves_the_wing_push() {
    let push = |feather: bool| {
        let mut w = magpie_world();
        if feather {
            w.inv.charms = vec![crate::equipment::STORK_FEATHER];
            w.refresh_stats();
        }
        let nest = w.keeper.unwrap().nest;
        w.player.pos = nest + vec2(0.0, 36.0);
        w.player.prev_pos = w.player.pos;
        let d0 = w.player.pos.distance(nest);
        w.magpie_push(w.player.pos + vec2(10.0, 0.0));
        for _ in 0..(t::MAGPIE_PUSH_TIME / t::TICK_DT) as usize + 2 {
            tick_quiet_magpies(&mut w);
        }
        w.player.pos.distance(nest) - d0
    };
    let (bare, worn) = (push(false), push(true));
    assert!(bare > 24.0, "깃 없이: {bare}");
    assert!((worn - bare * 0.5).abs() < 4.0, "절반: {bare} → {worn}");
}

/// 수수가 단 주머니(S7b G4, 0412): 기록이 새 승강대를 시작했으면 칸이 셋, 그 전엔 둘 — 낀 것을 빼지 않고 칸만 는다.
#[test]
fn the_pocket_adds_a_third_charm_slot() {
    let mut p = crate::profile::Profile::default();
    assert_eq!(crate::lore::charm_pockets(&p), 0);
    let lift = crate::ventures::get("lift").unwrap();
    crate::ventures::start(&mut p, lift);
    assert_eq!(crate::lore::charm_pockets(&p), 1);
    crate::ventures::finish(&mut p, lift);
    assert_eq!(crate::lore::charm_pockets(&p), 1, "넷째는 없다");
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.refresh_stats();
    assert_eq!(w.player.stats.charm_slots(), crate::equipment::CHARM_SLOTS);
    w.inv.pockets = crate::lore::charm_pockets(&p);
    w.refresh_stats();
    assert_eq!(
        w.player.stats.charm_slots(),
        crate::equipment::CHARM_SLOTS + 1
    );
}

/// 다루의 이빨 조각(0412): 솟는 구멍을 한 번에 두 배로 메운다(센 타면 한 번에 막힌다).
#[test]
fn the_beaver_tooth_plugs_holes_twice_as_fast() {
    let mut sp = crate::wild::Seeps::new(&[vec2(100.0, 100.0)]);
    assert_eq!(sp.plug(0, 1, false, true), Some(false));
    assert_eq!(sp.holes[0].fill, 2);
    let mut sp = crate::wild::Seeps::new(&[vec2(100.0, 100.0)]);
    assert_eq!(sp.plug(0, 1, true, true), Some(true), "센 타 한 번에");
    let mut sp = crate::wild::Seeps::new(&[vec2(100.0, 100.0)]);
    assert_eq!(sp.plug(0, 1, false, false), Some(false));
    assert_eq!(sp.holes[0].fill, 1, "이빨 없이는 한 칸");
}

/// 땅에 닿은 잡동사니는 `MAGPIE_JUNK_KEEP` 동안 걸림돌이고, 그 뒤엔 사라진다.
#[test]
fn magpie_junk_blocks_for_a_while() {
    let mut w = magpie_world();
    let at = w.player.pos + vec2(0.0, -30.0);
    let mut b = crate::wild::Branch::junk(at);
    b.time = t::STORK_BRANCH_FALL;
    w.yard.as_mut().unwrap().branches.push(b);
    w.player.pos = at + vec2(0.0, 2.0);
    w.player.prev_pos = w.player.pos;
    tick_quiet_magpies(&mut w);
    let r = w.player.radius() + t::MAGPIE_JUNK_R;
    assert!(w.player.pos.distance(at) >= r - 0.01, "비켜 섰다");
    for _ in 0..((t::MAGPIE_JUNK_KEEP + 0.2) / t::TICK_DT) as usize {
        tick_quiet_magpies(&mut w);
    }
    assert!(w.yard.as_ref().unwrap().branches.is_empty(), "사라졌다");
}

/// 꼭대기에서 떨어지면 다치지 않고 오른 자리로 — 까치들은 제자리로 가 쉰다(체력은 그대로).
#[test]
fn falling_off_the_top_rests_the_magpies() {
    use crate::enemy::State;
    let mut w = magpie_world();
    let start = w.adv.save_pos;
    let i = w.enemies.iter().position(|e| e.kind == Kind::Mari).unwrap();
    w.enemies[i].hp -= 5;
    w.enemies[i].pos += vec2(30.0, 30.0);
    let hp = w.enemies[i].hp;
    // 남쪽 허공으로 걸어 나간다.
    let mut walk = Actions::default();
    walk.move_dir = vec2(0.0, 1.0);
    for _ in 0..(4.0 / t::TICK_DT) as usize {
        w.tick(&walk);
        if w.player.pos == start && w.air_fall.is_none() {
            break;
        }
    }
    assert_eq!(w.player.pos, start, "오른 자리로 돌아왔다");
    let mari = &w.enemies[i];
    assert_eq!(mari.hp, hp, "체력은 안 찬다");
    assert_eq!(mari.pos, w.magpie_perches()[0]);
    assert!(matches!(mari.state, State::Rest { .. }));
}

/// 꼭대기로 오르는 줄사다리(0409): 연결 자리 셋을 다 묶기 전엔 걷어 올려져 길목을 밟아도 오르지 않는다.
#[test]
fn top_ladder_waits_for_the_knots() {
    let mut p = crate::profile::Profile::default();
    let mut w = World::wild(crate::wild::BOUGHS, Some('V'));
    w.enemies.clear();
    let foot = crate::wild::cells_of(crate::wild::REGIONS[crate::wild::BOUGHS].rows, '^')[0];
    let step = |w: &mut World| {
        w.player.pos = foot;
        w.player.prev_pos = foot;
        w.adv.way = None;
        w.tick(&Actions::default());
        w.adv.way
    };
    assert!(!w.top_ladder_down());
    assert_eq!(step(&mut w), None, "걷어 올린 사다리");
    for id in ["knots"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    w.adv.lore = crate::lore::Lore::of(&p);
    assert!(w.top_ladder_down());
    assert_eq!(
        step(&mut w).map(|w| w.to),
        Some(crate::wild::Spot::Region(crate::wild::TOP))
    );
}

/// 새 승강대의 길(0411, `lore::lift_trip`): 첫 오름 전엔 가지 층 → 오르는 바구니, 바구니 위에선(지키는 동안) 못 내리고,
/// 지켜 낸 뒤엔 꼭대기로, 끝난 뒤엔 가지 층 ↔ 꼭대기를 오르내린다. 시작하기 전엔 탈 것이 없다.
#[test]
fn the_lift_routes_follow_the_record() {
    use crate::lore::{lift_trip, record_lift_part, Lore};
    use crate::wild::{BOUGHS, LIFT, LIFT_BOUGHS, LIFT_TOP, TOP};
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "lift")
    {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let l = Lore::of(&p);
    assert_eq!(lift_trip(Some(BOUGHS), &l), None, "짓기 전");
    assert!(
        !record_lift_part(&mut p, 1),
        "하는 중이 아니면 토막을 적지 않는다"
    );
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    let l = Lore::of(&p);
    assert_eq!(lift_trip(Some(BOUGHS), &l), Some((LIFT, 'P')));
    assert_eq!(
        lift_trip(Some(LIFT), &l),
        None,
        "지키는 동안은 내리지 않는다"
    );
    assert_eq!(lift_trip(Some(TOP), &l), None);
    assert!(record_lift_part(&mut p, 1));
    let l = Lore::of(&p);
    assert_eq!(lift_trip(Some(LIFT), &l), Some((TOP, LIFT_TOP)));
    let done =
        crate::ventures::finish_on(&mut p, crate::atlas::CANOPY, crate::ventures::Fact::Summit);
    assert_eq!(done.map(|v| v.id), Some("lift"));
    let l = Lore::of(&p);
    assert_eq!(lift_trip(Some(BOUGHS), &l), Some((TOP, LIFT_TOP)));
    assert_eq!(lift_trip(Some(TOP), &l), Some((BOUGHS, LIFT_BOUGHS)));
    // 내릴 글자가 지도에 있다.
    for (r, c) in [(LIFT, 'P'), (TOP, LIFT_TOP), (BOUGHS, LIFT_BOUGHS)] {
        assert!(
            !crate::wild::cells_of(crate::wild::REGIONS[r].rows, c).is_empty(),
            "{r} {c}"
        );
    }
}

/// 오르는 바구니의 곁가지(0411, `wild::Lift`): 수수의 세로줄엔 오지 않고, 예고(`TWIG_WARN`) 뒤 위에서 아래로 바구니를 다
/// 지나면 걷힌다. 끝나기 `TWIG_QUIET_END` 전부터는 새 가지가 없다.
#[test]
fn lift_twigs_skip_susu_and_sweep_the_basket_downward() {
    use crate::wild::{Lift, GUARD_MARK, LIFT, REGIONS};
    let rows = REGIONS[LIFT].rows;
    let mut l = Lift::parse(rows).expect("바구니 바닥");
    let susu = crate::wild::cells_of(rows, GUARD_MARK)[0];
    assert!(l
        .cols
        .iter()
        .all(|x| (x - susu.x).abs() > t::TWIG_SUSU_CLEAR));
    assert!(l.cols.len() >= 4);
    let end = t::LIFT_TIME;
    let mut seen_sweep = false;
    let mut t_now = 0.0;
    while t_now < end {
        l.step(t::TICK_DT, end);
        t_now += t::TICK_DT;
        for g in &l.twigs {
            assert!((g.x - susu.x).abs() > t::TWIG_SUSU_CLEAR);
            if g.sweeping() {
                seen_sweep = true;
                assert!(g.y >= l.deck.0.y - t::TWIG_HALF_H - 8.0);
            }
        }
    }
    assert!(seen_sweep);
    let last = t::TWIG_FIRST + (l.sent - 1) as f32 * t::TWIG_EVERY;
    assert!(last + t::TWIG_QUIET_END < end, "끝 무렵엔 새 가지가 없다");
    // 다 지나면 걷힌다.
    for _ in 0..600 {
        l.step(t::TICK_DT, end);
    }
    assert!(l.twigs.is_empty());
}

/// 오르는 바구니 시험 월드(0411): 새 승강대를 짓기 시작한 기록.
fn lift_world() -> World {
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "lift")
    {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    let mut w = World::wild(crate::wild::LIFT, Some('P'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.apply_facts();
    w
}

/// 바구니에 서면 지키기(수수가 감는다)가 시작되고 `GuardBeat::Lift` — 송충이·말벌이 바구니 위에 선다(허공 말고).
#[test]
fn the_lift_ride_is_a_guard_with_caterpillars_and_wasps() {
    use crate::adventure::{AdvEvent, GuardBeat};
    let mut w = lift_world();
    assert!(w.lift.is_some(), "오르는 바구니");
    let g = w.guard.as_ref().expect("수수를 지킨다");
    assert_eq!(g.at, w.wild_mark(crate::wild::GUARD_MARK).unwrap());
    w.no_damage = true;
    let mut kinds = Vec::new();
    for _ in 0..(30.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        for e in &w.enemies {
            if e.alive && !kinds.contains(&e.kind) {
                kinds.push(e.kind);
                assert!(!w.room.over_air(e.pos), "{:?}가 허공에 섰다", e.kind);
            }
        }
    }
    assert!(w.adv.events.contains(&AdvEvent::GuardBeat(GuardBeat::Lift)));
    assert!(kinds.contains(&Kind::Caterpillar), "{kinds:?}");
    assert!(kinds.contains(&Kind::Wasp), "{kinds:?}");
    assert!(w.lift.as_ref().unwrap().clock > 0.0, "지키는 동안 오른다");
    // 지키는 동안 말 걸기·바구니 타기는 없다.
    assert!(w.lift_near().is_none());
}

/// 곁가지(0411): 위를 보고 받아치면 꺾인다(맞지 않는다) — 아니면 맞고 아래로 밀린다. 가지 하나는 한 번.
#[test]
fn parrying_upward_snaps_a_lift_twig() {
    let mut w = lift_world();
    w.enemies.clear();
    let at = w.player.pos;
    let twig = |w: &mut World| {
        let l = w.lift.as_mut().unwrap();
        l.twigs.clear();
        l.twigs.push(crate::wild::Twig {
            x: at.x,
            y: at.y - 8.0,
            warn: 0.0,
            hit: false,
        });
    };
    twig(&mut w);
    let hp = w.player.hp;
    w.player.open_parry_for_test(vec2(0.0, -1.0));
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp, "받아쳤다");
    assert!(w.lift.as_ref().unwrap().twigs.is_empty(), "꺾여 걷힌다");
    let mut w = lift_world();
    w.enemies.clear();
    twig(&mut w);
    let hp = w.player.hp;
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp - 1);
    assert!(w.player.vel.y > 0.0, "아래로 밀린다");
    let hp = w.player.hp;
    w.player.invuln = 0.0;
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp, "가지 하나는 한 번");
}

/// 지켜 낸 뒤 꼭대기에 서면(둘레를 볼 틈 뒤) 한 번 `Fact::Summit` — 곁에 수수·도토·하미, 매달린 바구니.
#[test]
fn reaching_the_top_after_the_ride_tells_summit_once() {
    use crate::adventure::AdvEvent;
    use crate::ventures::Fact;
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "lift")
    {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    crate::lore::record_lift_part(&mut p, 1);
    let mut w = World::wild(crate::wild::TOP, Some(crate::wild::LIFT_TOP));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.apply_facts();
    w.no_damage = true;
    assert!(w.top_basket_at().is_some());
    assert!(w.far_clearing_at().is_some());
    let crew: Vec<_> = w.folk_here().into_iter().map(|(f, _)| f).collect();
    for who in [
        crate::lore::Folk::Susu,
        crate::lore::Folk::Doto,
        crate::lore::Folk::Hami,
    ] {
        assert!(crew.contains(&who), "{who:?} {crew:?}");
    }
    let mut told = 0;
    for _ in 0..(60.0 * (t::CANOPY_ARRIVE_WAIT + 1.0)) as usize {
        w.tick(&Actions::default());
        told += w
            .adv
            .events
            .drain(..)
            .filter(|e| *e == AdvEvent::Venture(Fact::Summit))
            .count();
    }
    assert_eq!(told, 1);
}

/// C-6(0411): 까치를 푼 뒤 틀 앞의 수수에게 말을 걸면 `Meet::LiftBuild`(기록하면 `lift` 시작) — 틀 앞에서 바구니를 탄다
/// (장면이 `Cue::Lift`로 끝나는 것은 `cutscene/canopy.rs` 시험).
#[test]
fn susu_at_the_frame_starts_the_lift_and_the_scene_boards_it() {
    use crate::lore::{meet, record_meet, Folk, Lore, Meet};
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES
        .iter()
        .take_while(|v| v.id != "lift")
    {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let canopy = Some(crate::atlas::CANOPY);
    assert_eq!(meet(Folk::Susu, canopy, &Lore::of(&p)), Meet::LiftBuild);
    assert!(record_meet(&mut p, Meet::LiftBuild));
    assert_eq!(
        crate::ventures::stage(&p, "lift"),
        crate::ventures::Stage::Doing
    );
    let mut w = World::wild(crate::wild::BOUGHS, Some('1'));
    w.adv.lore = Lore::of(&p);
    w.apply_facts();
    let frame = w.lift_frame_at().unwrap();
    w.enemies.clear();
    w.player.pos = frame + vec2(0.0, 14.0);
    assert!(w.lift_near().is_some(), "틀 앞에서 바구니를 탄다");
    assert!(w.interact_anchor().is_some(), "바구니 말풍선 자리(0457)");
    w.take_lift();
    assert!(w.adv.way.is_some());
}

/// 기록을 `id` 사건 앞까지 다 끝낸 것(시험 도우미).
fn profile_done_before(id: &str) -> crate::profile::Profile {
    let mut p = crate::profile::Profile::default();
    for v in crate::ventures::VENTURES.iter().take_while(|v| v.id != id) {
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    p
}

/// 수관 마을 풀린 뒤(0413): 새 바구니가 오르내리면(`lift` 끝) 까치 내외는 가지 층 승강대 곁에 앉아 있고(말을 걸면
/// `MagpieChat`), 윗마을 세 쪽은 광장에서 바구니 내리는 자리 곁으로 줄을 선다(아이는 광장 그대로). 새로 지은 꼭대기에는
/// 까치도, C-7의 셋도 없다. 그 전엔 승강대 곁에 아무도 없다.
#[test]
fn after_the_lift_runs_the_magpies_wait_by_it_and_the_top_empties() {
    use crate::lore::{meet, Folk, Lore, Meet, UPPER_FIX, UPPER_KID};
    use crate::wild::{BOUGHS, LIFT_BOUGHS, TOP};
    let mut p = profile_done_before("lift");
    let before = {
        let mut w = World::wild(BOUGHS, None);
        w.adv.lore = Lore::of(&p);
        w.folk_here()
    };
    assert!(!before
        .iter()
        .any(|(f, _)| matches!(f, Folk::Mari | Folk::Mori)));
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    crate::ventures::finish(&mut p, crate::ventures::get("lift").unwrap());
    let l = Lore::of(&p);
    let mut w = World::wild(BOUGHS, None);
    w.adv.lore = l;
    w.apply_facts();
    let folk = w.folk_here();
    let frame = w.lift_frame_at().expect("틀");
    for who in [Folk::Mari, Folk::Mori] {
        let at = folk.iter().find(|(f, _)| *f == who).expect("까치").1;
        assert!(at.distance(frame) < 64.0, "{who:?} 틀 곁");
        assert!(!w.room.is_solid(at, 4.0), "{who:?} 바닥에");
        assert_eq!(
            meet(who, Some(crate::atlas::CANOPY), &w.adv.lore),
            Meet::MagpieChat
        );
    }
    let landing = w.wild_mark(LIFT_BOUGHS).expect("내린 자리");
    for k in [UPPER_FIX, crate::lore::UPPER_CUT, crate::lore::UPPER_PATH] {
        let at = folk.iter().find(|(f, _)| *f == Folk::Upper(k)).unwrap().1;
        assert!(at.distance(landing) < 64.0, "{k} 승강대 앞에");
        assert!(!w.room.is_solid(at, 4.0), "{k} 바닥에");
    }
    let kid = folk
        .iter()
        .find(|(f, _)| *f == Folk::Upper(UPPER_KID))
        .unwrap()
        .1;
    assert_eq!(Some(kid), w.wild_mark('J'), "아이는 광장");
    // 새로 지은 꼭대기: 둥지는 비고 셋도 내려갔다.
    let mut top = World::wild(TOP, Some(crate::wild::LIFT_TOP));
    top.adv.lore = Lore::of(&p);
    top.apply_facts();
    for _ in 0..5 {
        top.tick(&Actions::default());
    }
    assert!(!top.enemies.iter().any(|e| super::magpie::is_magpie(e.kind)));
    assert!(top.folk_here().is_empty(), "{:?}", top.folk_here());
}

/// 둑 밑 가지 더미(0374)는 까치 흥정(C-5) 뒤 한 단 준다(0413) — 쇠고리 값. 더미 자리·막는 것은 그대로.
#[test]
fn the_branch_heap_pays_one_bundle_for_the_ring() {
    use crate::ventures::Fact;
    let mut p = profile_done_before("magpie");
    let mut w = World::wild(crate::wild::DAM, None);
    w.adv.facts.push((crate::wild::DAM, Fact::KeeperCalm));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.apply_facts();
    assert!(w.branch_heap().is_some());
    assert!(!w.branch_heap_paid(), "흥정 전엔 두 단");
    crate::ventures::start(&mut p, crate::ventures::get("magpie").unwrap());
    crate::ventures::finish(&mut p, crate::ventures::get("magpie").unwrap());
    w.adv.lore = crate::lore::Lore::of(&p);
    assert!(w.branch_heap_paid(), "흥정 뒤엔 한 단");
    assert!(w.branch_heap().is_some(), "더미는 남는다");
}

/// 돌아온 길머리(C-8, 0414): 승강대가 돌고(`lift` 끝) W-9를 본 뒤면 길머리에 수수·도토가 나와 있고(수관 가지 층엔 없다),
/// 선반 곁에 방울이 걸린다 — 셋 중 누구에게 말을 걸어도 `CanopyHome`. 본 뒤엔 둘 다 떠나고 방울만 남는다.
#[test]
fn the_trailhead_bell_hangs_and_susu_and_doto_wait_once() {
    use crate::atlas::{CANOPY, HEAD};
    use crate::lore::{meet, record_meet, Folk, Lore, Meet};
    use crate::wild::{BOUGHS, TRAILHEAD};
    let mut p = profile_done_before("lift");
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    crate::ventures::finish(&mut p, crate::ventures::get("lift").unwrap());
    p.set(crate::lore::HOME_KEY);
    let head = |p: &crate::profile::Profile| {
        let mut w = World::wild(TRAILHEAD, Some('2'));
        w.adv.lore = Lore::of(p);
        w.apply_facts();
        w.wild_walls();
        w
    };
    // W-9 전: 아직 아무도 없다(방울은 이미 걸렸다 — 승강대가 돌았으니).
    let w = head(&p);
    assert!(!w
        .folk_here()
        .iter()
        .any(|(f, _)| matches!(f, Folk::Susu | Folk::Doto)));
    assert!(w.bell_here().is_some());
    p.set(crate::lore::WATER_HOME_KEY);
    let w = head(&p);
    let folk = w.folk_here();
    for who in [Folk::Susu, Folk::Doto, Folk::Rami] {
        let at = folk.iter().find(|(f, _)| *f == who).expect("길머리에").1;
        assert!(!w.room.is_solid(at, 4.0), "{who:?} 바닥에");
        assert_eq!(meet(who, Some(HEAD), &w.adv.lore), Meet::CanopyHome);
    }
    // 방울: 선반 오른쪽, 판자·선반과 떨어져 있고 기둥 발밑은 막힌다.
    let bell = w.bell_here().unwrap();
    let shelf = w.shelf_here().unwrap();
    assert!(bell.x > shelf.x + 11.0, "선반 오른쪽");
    assert!(w.room.is_solid(bell + vec2(-4.0, 18.0), 0.5), "기둥 발밑");
    // 수관 가지 층엔 둘이 없다.
    let mut b = World::wild(BOUGHS, None);
    b.adv.lore = Lore::of(&p);
    assert!(!b
        .folk_here()
        .iter()
        .any(|(f, _)| matches!(f, Folk::Susu | Folk::Doto)));
    assert_ne!(meet(Folk::Susu, Some(CANOPY), &b.adv.lore), Meet::LiftBuild);
    // 본 뒤: 둘은 떠나고 라미는 판자 곁 한마디로.
    assert!(record_meet(&mut p, Meet::CanopyHome));
    let w = head(&p);
    assert!(!w
        .folk_here()
        .iter()
        .any(|(f, _)| matches!(f, Folk::Susu | Folk::Doto)));
    assert_ne!(meet(Folk::Rami, Some(HEAD), &w.adv.lore), Meet::CanopyHome);
    assert!(w.bell_here().is_some());
}

/// 방울은 C-8 뒤 나들이에서 길머리로 돌아올 때만 한 번 운다(`BELL_DELAY` 뒤) — C-8 전이나 지도를 그냥 닫을 때는 울지 않는다.
#[test]
fn the_bell_rings_once_when_an_outing_comes_home() {
    use crate::lore::Lore;
    use crate::wild::{Spot, Way, TRAILHEAD, VERGE};
    let mut p = profile_done_before("lift");
    crate::ventures::start(&mut p, crate::ventures::get("lift").unwrap());
    crate::ventures::finish(&mut p, crate::ventures::get("lift").unwrap());
    p.set(crate::lore::HOME_KEY);
    p.set(crate::lore::WATER_HOME_KEY);
    let come_home = |p: &crate::profile::Profile| {
        let mut w = World::wild(VERGE, Some('1'));
        w.adv.lore = Lore::of(p);
        w.adv.way = Some(Way {
            mark: '<',
            to: Spot::Region(TRAILHEAD),
            arrive: Some('2'),
        });
        w.take_way();
        w
    };
    let w = come_home(&p);
    assert_eq!(w.adv.region, Some(TRAILHEAD));
    assert!(w.bell_wait.is_none(), "C-8 전엔 울지 않는다");
    p.set(crate::lore::CANOPY_HOME_KEY);
    let mut w = come_home(&p);
    assert!(w.bell_wait.is_some());
    w.adv.fade = None;
    w.juice.audio.drain();
    for _ in 0..(crate::tuning::BELL_DELAY * 60.0) as usize + 30 {
        w.tick(&Actions::default());
    }
    assert_eq!(w.juice.audio.count(crate::sfx::Id::Bell), 1, "한 번");
    assert!(w.bell_rung.is_finite());
    // 지도를 열었다 그냥 닫는 길(같은 자리로 비켜 서기)은 울리지 않는다.
    let mut w = World::wild(TRAILHEAD, Some('2'));
    w.adv.lore = Lore::of(&p);
    w.adv.way = Some(Way {
        mark: '>',
        to: Spot::Atlas(crate::atlas::HEAD),
        arrive: Some('2'),
    });
    w.take_way();
    assert!(w.bell_wait.is_none());
}

/// 쪼개 치기(0421): 손 칸이 가득할 때 도토 곁에서 특기 — 도토가 Naïl 앞으로 큰 열매를 던져 올리고, 떨어지는 순간 Naïl이 쳐서
/// 조각 여섯이 보는 쪽 부채꼴로 난다. 앞의 부채꼴 안 적은 한 번씩 맞고, 등 뒤·멀리 있는 적은 그대로. 정원의 뜰 셋 동안 도토가 동행.
#[test]
fn doto_companion_splits_the_nut_into_a_fan_ahead() {
    use crate::wild::Companion;
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    w.no_damage = true;
    let p = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(Companion::new(
        Who::Doto,
        Companion::post(p, vec2(1.0, 0.0)),
    ));
    // 앞으로 곧게 · 비스듬히 위·아래(부채꼴 안) · 등 뒤 · 너무 멀리.
    let at = [
        vec2(40.0, 0.0),
        vec2(50.0, -34.0),
        vec2(50.0, 36.0),
        vec2(-40.0, 0.0),
        vec2(170.0, 0.0),
    ];
    for f in at {
        let mut e = Enemy::new(Kind::FieldMouse, p + f);
        e.knotted = true;
        e.hp = 20;
        e.max_hp = 20;
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.player.sp = t::SP_MAX;
    w.tick(&Actions {
        special: true,
        ..Default::default()
    });
    assert_eq!(w.hand.fill, 0.0);
    assert!(w.player.sp_full(), "평소 필살기는 나가지 않았다");
    let sp = w.companion.unwrap().split.expect("열매를 던져 올렸다");
    assert!(!sp.struck() && sp.at.x > p.x, "Naïl 앞으로");
    assert!(w.enemies.iter().all(|e| e.hp == 20), "떨어지기 전엔 아무도");
    for _ in 0..90 {
        w.tick(&Actions::default());
        if !w.companion.unwrap().busy() {
            break;
        }
    }
    assert!(!w.companion.unwrap().busy(), "조각이 다 날았다");
    assert_eq!(w.stats.together, 1);
    for (i, e) in w.enemies.iter().enumerate() {
        if i < 3 {
            assert_eq!(
                e.hp,
                20 - t::TOGETHER_DMG,
                "부채꼴 안의 적 {i}은 한 번 맞았다"
            );
        } else {
            assert_eq!(e.hp, 20, "등 뒤·멀리의 적 {i}은 그대로");
        }
    }
    // 뜰 셋 동안 정원(과 그 자리의 지도)에서 도토가 동행.
    let mut prof = crate::profile::Profile::default();
    assert_eq!(
        crate::lore::companion_at(crate::atlas::GARDEN, &crate::lore::Lore::of(&prof)),
        None
    );
    use crate::ventures::{finish, get, start};
    start(&mut prof, get("trail").unwrap());
    finish(&mut prof, get("trail").unwrap());
    start(&mut prof, get("yards").unwrap());
    assert_eq!(
        crate::lore::companion_at(crate::atlas::GARDEN, &crate::lore::Lore::of(&prof)),
        Some(Who::Doto)
    );
}

/// 정원 잡몹(0422): 정원 · 씨앗 굴 · 도랑에 민달팽이·사마귀, 북동 뜰 가는 목에 덩굴 덫 셋 — 다른 지역의 같은 글자는 잡몹이 아니다.
#[test]
fn garden_mobs_sit_on_the_garden_maps() {
    let n = |w: &World, k| w.enemies.iter().filter(|e| e.kind == k).count();
    let garden = World::wild(crate::wild::GARDEN, Some('2'));
    assert_eq!((n(&garden, Kind::Slug), n(&garden, Kind::Mantis)), (3, 1));
    assert_eq!(garden.vines.as_ref().map(|v| v.snares.len()), Some(3));
    assert!(
        garden.vines.as_ref().unwrap().snares.iter().all(|s| s.up),
        "목의 가림막은 걷힌 채 — 덫은 선 채로 시작"
    );
    let cellar = World::wild(crate::wild::SEED_CELLAR, Some('1'));
    assert_eq!(n(&cellar, Kind::Slug), 2);
    let ditch = World::wild(crate::wild::DITCH, Some('1'));
    assert_eq!((n(&ditch, Kind::Slug), n(&ditch, Kind::Mantis)), (1, 1));
    let hill = World::wild(crate::wild::HILL_FULL, None);
    assert!(hill
        .enemies
        .iter()
        .all(|e| !matches!(e.kind, Kind::Slug | Kind::Mantis)));
}

/// 민달팽이(0422): 기어간 자리에 자국이 남고(`SLIME_TIME` 뒤 마른다), 밟으면 그물처럼 느려진다.
#[test]
fn slug_leaves_a_slime_trail_that_slows_you() {
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    w.enemies.clear();
    w.no_damage = true;
    let start = w.player.pos;
    let mut e = Enemy::new(Kind::Slug, start + vec2(60.0, 0.0));
    e.asleep = false;
    w.enemies.push(e);
    for _ in 0..(2.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(
        w.hazards.slime.len() >= 2,
        "자국 방울: {}",
        w.hazards.slime.len()
    );
    // 자국 위에 서면 느리다.
    let drop = w.hazards.slime[0].pos;
    w.enemies.clear();
    w.player.pos = drop;
    w.player.prev_pos = drop;
    w.tick(&Actions::default());
    assert!(w.player.slow, "자국 위");
    // 마른다.
    for _ in 0..((t::SLIME_TIME + 0.2) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.hazards.slime.is_empty(), "다 말랐다");
}

/// 사마귀(0422): 낫 두 번 — 두 베기가 0.4초쯤 사이에 나가고(둘째 베기 칸), 그 뒤 뒷걸음질.
#[test]
fn mantis_slashes_twice_then_backs_off() {
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    w.enemies.clear();
    w.no_damage = true;
    let start = w.player.pos;
    let mut e = Enemy::new(Kind::Mantis, start + vec2(36.0, 0.0));
    e.asleep = false;
    e.facing = vec2(-1.0, 0.0);
    w.enemies.push(e);
    let (mut charges, mut second, mut backed) = (Vec::new(), false, false);
    // 로직 시계: 맞힌 순간의 히트스톱은 적의 상태가 그대로 멈춘다 — 그 틱은 세지 않는다.
    let (mut was, mut clock, mut prev) = (false, 0.0f32, None);
    for _ in 0..(3.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        let Some(e) = w.enemies.first() else { break };
        if prev != Some(e.state) {
            clock += t::TICK_DT;
        }
        prev = Some(e.state);
        let now = matches!(e.state, crate::enemy::State::Charge { .. });
        if now && !was {
            charges.push(clock);
        }
        was = now;
        second |= e.second_slash();
        if matches!(e.state, crate::enemy::State::Flip { .. }) {
            backed = true;
            break;
        }
    }
    assert!(charges.len() >= 2, "두 번 벤다: {charges:?}");
    let gap = charges[1] - charges[0];
    assert!((0.33..=0.47).contains(&gap), "두 띠 사이 약 0.4초: {gap}");
    assert!(second && backed, "둘째 베기 칸 · 뒷걸음");
}

/// 사마귀(0422 → 0438, QA): 첫 칼을 받아쳐도 둘째 칼은 온다(다시 겨누고 벤다 — 받아치기 둘 연습). 둘째 칼을 받아치면 멈칫.
#[test]
fn mantis_second_slash_still_comes_after_a_parried_first() {
    use crate::enemy::State;
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    w.enemies.clear();
    w.no_damage = true;
    let p = w.player.pos;
    let right = vec2(1.0, 0.0);
    let gap = w.player.radius() + 6.0 + t::PARRY_REACH * 0.5;
    let mut e = Enemy::new(Kind::Mantis, p + right * 36.0);
    e.asleep = false;
    e.facing = -right;
    w.enemies.push(e);
    // 겨누고 첫 칼을 내민 틱까지 — 그 자리에서 받아친다.
    for _ in 0..(2.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        if matches!(w.enemies[0].state, State::Charge { .. }) {
            break;
        }
    }
    assert!(
        matches!(w.enemies[0].state, State::Charge { .. }) && !w.enemies[0].second_slash(),
        "첫 칼 {:?}",
        w.enemies[0].state
    );
    let e = &mut w.enemies[0];
    e.pos = w.player.pos + right * gap;
    e.state = State::Charge {
        time: 0.0,
        dir: -right,
    };
    w.player.open_parry_for_test(right);
    w.hit_player(&[], &[]);
    assert!(
        matches!(w.enemies[0].state, State::Windup { .. }),
        "받아친 첫 칼 뒤 다시 겨눈다 {:?}",
        w.enemies[0].state
    );
    // 히트스톱이 풀린 뒤 1.5초 안에 둘째 칼.
    let mut second = false;
    for _ in 0..(1.5 / t::TICK_DT) as usize + 30 {
        w.tick(&Actions::default());
        let Some(e) = w.enemies.first() else { break };
        if e.second_slash() {
            second = true;
            break;
        }
    }
    assert!(second, "둘째 칼이 온다: {:?}", w.enemies[0].state);
    // 둘째 칼을 받아치면 여느 멈칫.
    let e = &mut w.enemies[0];
    e.pos = w.player.pos + right * gap;
    e.state = State::Charge {
        time: 0.0,
        dir: -right,
    };
    w.player.open_parry_for_test(right);
    w.hit_player(&[], &[]);
    assert!(
        matches!(w.enemies[0].state, State::Stunned { .. }),
        "둘째 칼은 받아치면 멈칫 {:?}",
        w.enemies[0].state
    );
}

/// 덩굴 덫(0422): 선 덫에 닿으면 감긴다(서서 손을 못 쓴다), 감은 덫은 잠깐 늘어진다. 가림막을 쳐 그늘이 되면 눕고, 누운 덫은 안 감는다.
#[test]
fn snare_grabs_in_the_sun_and_lies_down_in_the_shade() {
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    w.enemies.clear();
    let at = w.vines.as_ref().unwrap().snares[1].at;
    w.player.pos = at + vec2(0.0, 6.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    assert!(
        matches!(w.player.state, crate::player::State::Recover { .. }),
        "감겼다: {:?}",
        w.player.state
    );
    assert!(w.vines.as_ref().unwrap().snares[1].rearm > 0.0, "늘어졌다");
    // 목의 가림막을 친다(편다): 그늘 → 덫이 눕는다.
    let v = w.vines.as_mut().unwrap();
    let si = v
        .screens
        .iter()
        .position(|s| s.cell == (52, 9))
        .expect("목의 가림막");
    assert!(v.hit(si, 77));
    w.player.pos = at + vec2(0.0, 40.0);
    w.player.prev_pos = w.player.pos;
    w.player.state = crate::player::State::Free;
    for _ in 0..((t::SNARE_FALL + t::SNARE_REARM + 0.2) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(
        w.vines.as_ref().unwrap().snares.iter().all(|s| !s.up),
        "그늘에 누웠다"
    );
    w.player.pos = at;
    w.player.prev_pos = at;
    w.tick(&Actions::default());
    assert!(
        !matches!(w.player.state, crate::player::State::Recover { .. }),
        "누운 덫은 안 감는다"
    );
}

/// 어치 토리(0423)의 시험 판: 정원 서쪽에서 짓고, 어치를 제 자리(`!`)에 깨워 세운다(쉬는 채 — 움직이지 않게).
fn jay_grove() -> (World, usize) {
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    // 기록: 뜰 셋을 다 끝냈고 어치 싸움을 하는 중(`sync_keeper`가 어치를 지우지 않게).
    let mut p = crate::profile::Profile::default();
    for id in ["trail", "yards", "jay"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        if id != "jay" {
            crate::ventures::finish(&mut p, v);
        }
    }
    w.adv.lore = crate::lore::Lore::of(&p);
    w.enemies.clear();
    let k = w.keeper.expect("참나무 밑의 주인 자리");
    let mut e = Enemy::new(Kind::Jay, k.at);
    e.asleep = false;
    e.state = crate::enemy::State::Rest { time: 99.0 };
    w.enemies.push(e);
    w.player.hp = 999;
    let i = w.enemies.len() - 1;
    (w, i)
}

/// QA(0424): 뜰 셋 동안 곁에 있던 도토는 어치를 달랜 뒤 동행에서 물러난다 — 참나무 곁의 도토(`A`)와 둘이 되지 않는다.
/// 개발 줄이 손으로 세운 동행은 기록과 상관없이 남는다.
#[test]
fn qa_only_one_doto_after_the_jay() {
    use crate::lore::Folk;
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    let mut p = crate::profile::Profile::default();
    let go = |p: &mut crate::profile::Profile, id: &str, done: bool| {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(p, v);
        if done {
            crate::ventures::finish(p, v);
        }
    };
    go(&mut p, "trail", true);
    go(&mut p, "yards", false);
    w.adv.lore = crate::lore::Lore::of(&p);
    w.sync_companion();
    assert_eq!(
        w.companion.map(|c| c.who),
        Some(Who::Doto),
        "뜰 셋 동안 동행"
    );
    crate::ventures::finish(&mut p, crate::ventures::get("yards").unwrap());
    go(&mut p, "jay", true);
    go(&mut p, "handover", false);
    w.adv.lore = crate::lore::Lore::of(&p);
    w.sync_companion();
    assert!(w.companion.is_none(), "동행에서 물러난다");
    let dotos = w
        .folk_here()
        .iter()
        .filter(|(f, _)| *f == Folk::Doto)
        .count();
    assert_eq!(dotos, 1, "도토는 하나");
    // 손으로 세운 동행은 남는다.
    w.companion = Some(crate::wild::Companion::new(Who::Momo, w.player.pos));
    w.companion_lore = false;
    w.sync_companion();
    assert_eq!(w.companion.map(|c| c.who), Some(Who::Momo));
}

/// 풀린 뒤의 토리(0424): 참나무 가지에 앉아 줄을 센다 — 밑동 앞(걸어 닿는 땅)에서 말을 걸면 토리, 곁에 서 있으면 가끔
/// 손님 쪽으로 고개를 돌린다. 도토리 둔덕은 G-5를 본 뒤에만.
#[test]
fn calm_tori_sits_on_the_oak_and_glances_at_guests() {
    let mut w = World::wild(crate::wild::GARDEN, Some('2'));
    let mut p = crate::profile::Profile::default();
    for id in ["trail", "yards", "jay"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    crate::ventures::start(&mut p, crate::ventures::get("handover").unwrap());
    w.adv.lore = crate::lore::Lore::of(&p);
    w.sync_keeper();
    assert!(w.acorn_mound().is_none(), "G-5 전엔 도토리 둔덕이 없다");
    let at = w.tori_calm_at().expect("가지 위의 토리");
    assert!(!w.room.is_solid(at, 4.0), "말 거는 자리는 걷는 땅");
    w.player.pos = at;
    w.player.prev_pos = at;
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Meet(crate::lore::Folk::Tori))
    );
    // 참나무 서쪽의 도토(`A`)에게도 닿는다.
    let doto = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == crate::lore::Folk::Doto)
        .map(|(_, q)| q)
        .expect("참나무 곁의 도토");
    w.player.pos = doto + vec2(-12.0, 4.0);
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Meet(crate::lore::Folk::Doto))
    );
    w.player.pos = at;
    w.player.prev_pos = at;
    // 곁에 서서 몇 초: 줄을 세며 좌우로 돌다가, 가끔은 손님 쪽(아래 가운데 — 토리와 같은 x면 오른쪽)을 본다.
    let mut sides = std::collections::HashSet::new();
    for _ in 0..(60.0 * t::TORI_GLANCE_EVERY * 2.0) as usize {
        w.tick(&Actions::default());
        let j = w.enemies.iter().find(|e| e.kind == Kind::Jay).unwrap();
        sides.insert(j.facing.x > 0.0);
        assert!(j.facing.y.abs() < 0.01, "옆을 본다: {:?}", j.facing);
    }
    assert_eq!(sides.len(), 2, "좌우를 다 본다");
    let v = crate::ventures::get("handover").unwrap();
    crate::ventures::finish(&mut p, v);
    w.adv.lore = crate::lore::Lore::of(&p);
    let mound = w.acorn_mound().expect("G-5 뒤 담 밑의 도토리");
    assert!(!w.room.is_solid(mound - vec2(0.0, 4.0), 2.0));
}

/// 싸움터의 뼈대(0423): 묻을 자리 여섯이 다 싸움터 안, 도랑으로 돌아오는 자리(`7`)는 밖. 주인은 어치.
#[test]
fn garden_has_a_jay_grove_with_six_spots() {
    let w = World::wild(crate::wild::GARDEN, Some('2'));
    assert_eq!(w.keeper_kind(), Kind::Jay);
    let g = w.grove.as_ref().expect("정원에 어치의 묻을 자리");
    assert_eq!(g.spots.len(), 6);
    let k = w.keeper.expect("싸움터");
    for s in &g.spots {
        assert!(k.inside(s.at), "묻을 자리 {:?}는 싸움터 안", s.cell);
        assert!(!w.room.is_solid(s.at, 2.0), "처음엔 걷는다");
    }
    assert!(
        !k.inside(w.wild_mark('7').unwrap()),
        "도랑에서 돌아오는 자리는 밖"
    );
    assert!(!k.inside(w.wild_mark('2').unwrap()), "시작 자리는 밖");
}

/// 날 때는 안 맞고 내려앉았을 때만 맞는다(0423). 받아친 활강은 바닥을 구른다(`JAY_TUMBLE`).
#[test]
fn jay_is_hittable_only_when_landed() {
    use crate::enemy::State;
    let mut e = Enemy::new(Kind::Jay, vec2(0.0, 0.0));
    e.asleep = false;
    for (s, hit) in [
        (State::Approach, false),
        (State::Howl { time: 0.0 }, false),
        (State::Down { time: 1.0 }, true),
        (State::Guard { time: 0.0 }, true),
    ] {
        e.state = s;
        assert_eq!(e.hittable(), hit, "{s:?}");
    }
    e.state = State::Charge {
        time: 0.1,
        dir: vec2(1.0, 0.0),
    };
    assert!(!e.hittable());
    e.on_parried();
    assert!(
        matches!(e.state, State::Down { time } if time == t::JAY_TUMBLE),
        "받아치면 구른다: {:?}",
        e.state
    );
    assert!(e.hittable());
}

/// 떨군 도토리(0423): 그림자 원판이 플레이어 자리를 겨누고 떨어지면 아프다. 묻을 자리 곁에 떨어진 것은 거기 박힌다.
#[test]
fn falling_acorns_hurt_and_stick_in_the_soil() {
    let (mut w, _) = jay_grove();
    let spot = w.grove.as_ref().unwrap().spots[0].at;
    assert!(!w.grove.as_ref().unwrap().spots[0].acorn);
    w.player.pos = spot + vec2(10.0, 0.0);
    w.player.prev_pos = w.player.pos;
    let hp = w.player.hp;
    w.jay_volley();
    for _ in 0..(1.4 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.player.hp < hp, "도토리에 맞았다");
    assert!(
        w.grove.as_ref().unwrap().spots[0].acorn,
        "곁의 흙 자리에 박혔다"
    );
}

/// 덩굴 벽(0423): 볕 든 자리마다 솟아 막고, 그 자리를 가림막으로 그늘지게 하면 눕는다 — 어치가 들여다보러 내려앉는다.
#[test]
fn shade_lays_a_vine_wall_and_the_jay_comes_to_look() {
    let (mut w, i) = jay_grove();
    // 북서 자리(42,23)를 그늘지게 하는 가림막(41,21)을 걷어 둔다.
    let si = {
        let v = w.vines.as_mut().unwrap();
        let si = v
            .screens
            .iter()
            .position(|s| s.cell == (41, 21))
            .expect("북서 가림막");
        v.screens[si].hung = false;
        si
    };
    let spot = w
        .grove
        .as_ref()
        .unwrap()
        .spots
        .iter()
        .position(|s| s.cell == (42, 23))
        .unwrap();
    let at = w.grove.as_ref().unwrap().spots[spot].at;
    // 플레이어는 싸움터 안(떠나면 싸움터가 처음으로 돌아간다 — `keeper_tick`), 묻을 자리 사이에 선다.
    w.player.pos = vec2(50.0 * 16.0 + 8.0, 27.0 * 16.0 + 8.0);
    w.player.prev_pos = w.player.pos;
    w.jay_raise();
    for _ in 0..(0.8 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(
        w.grove.as_ref().unwrap().spots[spot].blocks(),
        "볕 든 자리에 벽"
    );
    assert!(w.room.is_solid(at, 2.0), "벽은 막는다");
    w.vines.as_mut().unwrap().screens[si].hung = true;
    let mut landed = false;
    for _ in 0..(3.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        let e = &w.enemies[i];
        if matches!(e.state, crate::enemy::State::Down { .. }) && e.pos.distance(at) < 24.0 {
            landed = true;
            break;
        }
    }
    assert!(
        !w.grove.as_ref().unwrap().spots[spot].blocks(),
        "그늘이 벽을 눕혔다"
    );
    assert!(!w.room.is_solid(at, 2.0));
    assert!(
        landed,
        "어치가 그 자리에 내려앉았다: {:?}",
        w.enemies[i].state
    );
    assert!(w.enemies[i].hittable());
}

/// 반 아래(0423): 묻힌 도토리가 싹터 막고, 어치는 제 싹 곁에만 내려앉는다.
#[test]
fn a_roused_jay_sprouts_her_acorns() {
    let (mut w, i) = jay_grove();
    w.grove.as_mut().unwrap().spots[2].acorn = true;
    w.enemies[i].roused = true;
    w.player.pos = vec2(50.0 * 16.0 + 8.0, 27.0 * 16.0 + 8.0);
    w.player.prev_pos = w.player.pos;
    for _ in 0..(1.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    let g = w.grove.as_ref().unwrap();
    assert!(g.sprouted);
    let s = &g.spots[2];
    assert!(s.sprouted() && s.blocks(), "싹이 섰다");
    assert!(w.room.is_solid(s.at, 2.0), "싹은 막는다");
    let land = g.landing(vec2(0.0, 0.0)).unwrap();
    assert!(land.distance(s.at) < 16.0, "싹 곁에 내려앉는다: {land}");
}

/// QA(0423): 쓰러져 다시 서면 어치 싸움도 처음부터 — 싹·덩굴 벽·떨어지는 도토리·어치가 걷은 가림막이 남지 않는다.
#[test]
fn qa_jay_grove_resets_when_you_fall() {
    let (mut w, _) = jay_grove();
    let first: Vec<bool> = w
        .vines
        .as_ref()
        .unwrap()
        .screens
        .iter()
        .map(|s| s.hung)
        .collect();
    let hung_at = w
        .vines
        .as_ref()
        .unwrap()
        .screens
        .iter()
        .find(|s| s.hung)
        .map(|s| s.at)
        .expect("펴진 가림막");
    w.jay_pull(hung_at);
    {
        let g = w.grove.as_mut().unwrap();
        g.volley();
        g.sprouted = true;
        g.spots[0].up = true;
        g.spots[0].wall = 1.0;
        g.spots[1].acorn = true;
        g.spots[1].sprout = 1.0;
    }
    w.wild_walls();
    let now: Vec<bool> = w
        .vines
        .as_ref()
        .unwrap()
        .screens
        .iter()
        .map(|s| s.hung)
        .collect();
    assert_ne!(now, first, "어치가 하나 걷었다");
    w.wild_respawn();
    let g = w.grove.as_ref().unwrap();
    assert!(g.acorns.is_empty() && !g.sprouted, "도토리·싹이 걷혔다");
    assert!(g
        .spots
        .iter()
        .all(|s| !s.up && s.wall == 0.0 && s.sprout == 0.0));
    assert!(g.spots[1].acorn, "묻힌 도토리는 남는다");
    assert!(!w.room.is_solid(g.spots[0].at, 2.0), "벽이 막지 않는다");
    let after: Vec<bool> = w
        .vines
        .as_ref()
        .unwrap()
        .screens
        .iter()
        .map(|s| s.hung)
        .collect();
    assert_eq!(after, first, "가림막은 처음 모습대로");
}

/// QA(G-4): `KeeperCalm`(→ 앱이 G-4를 연다)은 물러난 토리가 참나무 가지에 닿은 틱에 나간다 — 장면이 빈 가지를 비추지 않게.
/// 떨어지는 것·벽은 물러난 순간 걷힌다.
#[test]
fn qa_tori_is_on_the_branch_when_g4_starts() {
    use crate::adventure::AdvEvent;
    use crate::ventures::Fact;
    let (mut w, i) = jay_grove();
    let nest = w.keeper.unwrap().nest;
    assert!(
        w.enemies[i].pos.distance(nest) > 16.0,
        "가지에서 먼 데서 물러난다"
    );
    w.grove.as_mut().unwrap().volley();
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    w.tick(&Actions::default());
    assert!(
        w.grove.as_ref().unwrap().acorns.is_empty(),
        "떨어지는 것은 바로 걷힌다"
    );
    let calm = AdvEvent::Venture(Fact::KeeperCalm);
    let mut told = false;
    for _ in 0..(5.0 / t::TICK_DT) as usize {
        if w.adv.events.contains(&calm) {
            told = true;
            break;
        }
        w.tick(&Actions::default());
    }
    assert!(told, "가 앉으면 나간다");
    assert!(w.enemies[i].pos.distance(nest) < 0.5, "그때 토리는 가지 위");
}

/// QA 재확인(0435): 물러난 토리가 가지로 날아가는 사이(`KeeperCalm` 전)에 쓰러지면 싸움은 끝나지 않은 채로 다시 선다 —
/// 어치는 처음 체력, 싸움터는 "끝남"이 아니다.
#[test]
fn qar_falling_during_the_perch_flight_keeps_the_fight_consistent() {
    let (mut w, i) = jay_grove();
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    for _ in 0..5 {
        w.tick(&Actions::default());
    }
    {
        let g = w.grove.as_ref().unwrap();
        assert!(g.calm && !g.told, "날아가는 중");
    }
    w.wild_respawn();
    let g = w.grove.as_ref().unwrap();
    assert!(!g.calm && !g.told, "싸움은 아직");
    let j = w
        .enemies
        .iter()
        .find(|e| e.kind == Kind::Jay)
        .expect("어치가 다시 섰다");
    assert!(j.hp > 0 && !j.spent, "처음 체력");
}

/// QA 재확인(0435): 날아가는 사이에 쓰러진 뒤 다시 이기면 덩굴 벽이 걷히고 가지에 앉을 때 `KeeperCalm`이 나간다.
#[test]
fn qar_rematch_after_falling_mid_flight_settles_the_grove() {
    use crate::adventure::AdvEvent;
    use crate::ventures::Fact;
    let (mut w, i) = jay_grove();
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    for _ in 0..5 {
        w.tick(&Actions::default());
    }
    w.wild_respawn();
    w.adv.events.clear();
    // 볕 든 자리의 벽(그늘이면 저절로 눕는다).
    let k = (0..w.grove.as_ref().unwrap().spots.len())
        .find(|&k| !w.grove_shaded(w.grove.as_ref().unwrap().spots[k].cell))
        .expect("볕 든 묻을 자리");
    {
        let g = w.grove.as_mut().unwrap();
        g.spots[k].up = true;
        g.spots[k].wall = 1.0;
    }
    w.wild_walls();
    let at = w.grove.as_ref().unwrap().spots[k].at;
    assert!(w.room.is_solid(at, 2.0), "벽이 섰다");
    let j = w.enemies.iter().position(|e| e.kind == Kind::Jay).unwrap();
    w.enemies[j].asleep = false;
    w.enemies[j].hp = 0;
    w.enemies[j].spent = true;
    let calm = AdvEvent::Venture(Fact::KeeperCalm);
    for _ in 0..(5.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
        if w.adv.events.contains(&calm) {
            break;
        }
    }
    assert!(!w.room.is_solid(at, 2.0), "벽이 걷혔다");
    assert!(w.adv.events.contains(&calm), "다시 이기면 끝난다");
    assert!(w.grove.as_ref().unwrap().told);
}

/// 물러나면(0423) 참나무 가지(`&`)로 날아가 앉고, `Fact::KeeperCalm`이 한 번 나간다. 묻힌 도토리·싹은 남는다.
#[test]
fn a_spent_jay_perches_on_the_oak_once() {
    use crate::adventure::AdvEvent;
    use crate::ventures::Fact;
    let (mut w, i) = jay_grove();
    w.grove.as_mut().unwrap().spots[1].acorn = true;
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    for _ in 0..(3.0 / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    let calm = w
        .adv
        .events
        .iter()
        .filter(|e| **e == AdvEvent::Venture(Fact::KeeperCalm))
        .count();
    assert_eq!(calm, 1, "한 번만");
    let nest = w.keeper.unwrap().nest;
    assert!(w.enemies[i].pos.distance(nest) < 1.0, "가지에 앉았다");
    assert!(w.grove.as_ref().unwrap().calm);
    assert!(
        w.grove.as_ref().unwrap().spots[1].acorn,
        "묻힌 도토리는 남는다"
    );
}

/// 사건(0423): 뜰 셋 뒤 참나무 밑에서 기다리고, 들어서면 싸움, 물러나면 끝.
#[test]
fn the_jay_venture_follows_the_yards() {
    use crate::lore::{keeper_at, record_keeper_near, Keeper, Lore};
    use crate::ventures::{finish_on, Fact};
    let site = Some(crate::atlas::GARDEN);
    let mut p = crate::profile::Profile::default();
    let trail = crate::ventures::get("trail").unwrap();
    crate::ventures::start(&mut p, trail);
    crate::ventures::finish(&mut p, trail);
    let yards = crate::ventures::get("yards").unwrap();
    crate::ventures::start(&mut p, yards);
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Away);
    assert!(!record_keeper_near(&mut p, site), "뜰 셋 전엔");
    for b in [
        crate::vines::YARD_SEED,
        crate::vines::YARD_DITCH,
        crate::vines::YARD_SUN,
    ] {
        crate::lore::record_yard(&mut p, b);
    }
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Waiting);
    assert!(record_keeper_near(&mut p, site));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Fighting);
    let done = finish_on(&mut p, crate::atlas::GARDEN, Fact::KeeperCalm);
    assert_eq!(done.map(|v| v.id), Some("jay"));
    assert_eq!(keeper_at(site, &Lore::of(&p)), Keeper::Calm);
}

/// 어치의 씨앗(0427): 토리가 말한 뒤에만 모퉁이의 싹이 알린다 — 한 번, 정원에서만.
#[test]
fn the_lost_seed_tells_once_after_tori_asks() {
    use crate::adventure::AdvEvent;
    use crate::lore::Lore;
    let mut p = profile_done_before("stone");
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::GARDEN, Some('2'));
        w.adv.lore = Lore::of(p);
        w
    };
    let mut w = at(&p);
    let seed = w.errand_marks(crate::errands::LOST_MARK)[0];
    assert!(!w.room.is_solid(seed, 4.0), "싹은 바닥에");
    w.player.pos = seed;
    w.errand_tick();
    assert!(
        !w.adv.events.contains(&AdvEvent::LostSeed),
        "부탁 전엔 아무 일도"
    );
    p.set(crate::errands::LOST_ASK);
    let mut w = at(&p);
    w.player.pos = seed;
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::LostSeed)
            .count(),
        1
    );
    p.set(crate::errands::LOST_FOUND);
    let mut w = at(&p);
    w.player.pos = seed;
    w.errand_tick();
    assert!(
        !w.adv.events.contains(&AdvEvent::LostSeed),
        "찾은 뒤엔 그만"
    );
}

/// 수달 아이의 조개 목걸이(0448): 물문 전엔 목걸이 자리가 물속이라 없다. 물이 빠지면 바닥이고, 부탁 전엔 아무 일도 없다.
/// 부탁을 들은 뒤 닿으면 한 번만 알리고, 주운 뒤엔 그만.
#[test]
fn the_shell_necklace_tells_once_after_the_kid_asks() {
    use crate::adventure::AdvEvent;
    use crate::lore::Lore;
    let mut p = crate::profile::Profile::default();
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::DAM, Some('j'));
        w.adv.lore = Lore::of(p);
        w
    };
    let mut w = at(&p);
    assert!(w.shell_spot().is_none(), "물문이 열리기 전엔 물속");
    w.lodge.as_mut().unwrap().open_gate(true);
    w.wild_walls();
    let spot = w.shell_spot().expect("물이 빠지면 드러난다");
    assert!(!w.room.is_solid(spot, 4.0), "목걸이는 바닥에");
    assert!(
        !w.lodge
            .as_ref()
            .unwrap()
            .blockers()
            .iter()
            .any(|r| r.contains(spot)),
        "마른 못가는 막지 않는다"
    );
    w.player.pos = spot;
    w.errand_tick();
    assert!(
        !w.adv.events.contains(&AdvEvent::ShellFound),
        "부탁 전엔 아무 일도"
    );
    p.set(crate::errands::SHELL_ASK);
    let mut w = at(&p);
    w.lodge.as_mut().unwrap().open_gate(true);
    w.player.pos = spot;
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::ShellFound)
            .count(),
        1
    );
    p.set(crate::errands::SHELL_FOUND);
    let mut w = at(&p);
    w.lodge.as_mut().unwrap().open_gate(true);
    w.player.pos = spot;
    w.errand_tick();
    assert!(
        !w.adv.events.contains(&AdvEvent::ShellFound),
        "주운 뒤엔 그만"
    );
}

/// 생태 조사(0428): 건네받은 자리 뒤에만 엉킨 풀 일곱 — 처음 곁에 서면 한 번 알리고, 말을 꺼낸 뒤엔 버튼으로 꺾어 든다.
/// 다른 곳의 꼬리표엔 들어가지 않고(든 채로), 맞는 꼬리표에 꽂으면 손이 빈다. 다 꽂은 기록이면 더 꺾을 것이 없다.
#[test]
fn the_survey_takes_a_plant_and_only_its_own_tag_keeps_it() {
    use crate::adventure::{AdvEvent, Interact};
    use crate::errands::{SURVEY_ALL, SURVEY_ASK, SURVEY_KEY, SURVEY_KINDS};
    use crate::lore::Lore;
    use crate::vines::{Sprig, TRAIL_BEDS};
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::GARDEN, Some('1'));
        w.adv.lore = Lore::of(p);
        w
    };
    assert!(
        at(&profile_done_before("handover"))
            .survey_plants()
            .is_empty(),
        "건네받은 자리 전엔 없다"
    );
    let mut p = profile_done_before("stone");
    let mut w = at(&p);
    let plants = w.survey_plants();
    assert_eq!(plants.len(), SURVEY_KINDS.len());
    for (q, _, done) in &plants {
        assert!(
            !w.room.is_solid(*q, 4.0) && !done,
            "포기는 바닥에, 아직 제자리가 아니다"
        );
    }
    w.player.pos = plants[0].0;
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::SurveyOpen)
            .count(),
        1,
        "처음 곁에 서면 한 번"
    );
    assert_eq!(w.survey_hold, None, "말을 꺼내기 전엔 꺾지 않는다");
    p.set(SURVEY_ASK);
    let mut w = at(&p);
    w.player.pos = plants[0].0;
    w.errand_tick();
    assert_eq!(w.survey_hold, None, "닿기만으로는 꺾지 않는다");
    assert_eq!(w.interactable(), Some(Interact::Pluck(0)));
    assert!(w.interact_anchor().is_some(), "뽑기 말풍선 자리(0457)");
    w.pluck(0);
    assert_eq!(w.survey_hold, Some(0));
    assert_eq!(w.pluck_near(), None, "든 동안엔 더 꺾지 않는다");
    assert!(!w.adv.events.contains(&AdvEvent::SurveyOpen));
    let home = Sprig::ALL
        .iter()
        .position(|s| *s == SURVEY_KINDS[0])
        .unwrap();
    let wrong = (home + 1) % Sprig::ALL.len();
    let bed = |k: usize| crate::map::cell_center(TRAIL_BEDS[k].0, TRAIL_BEDS[k].1);
    w.player.pos = bed(wrong);
    assert_eq!(
        w.interactable(),
        Some(Interact::Graft(wrong)),
        "어느 꼬리표든 꽂아 볼 수 있다"
    );
    assert!(w.interact_anchor().is_some(), "꽂기 말풍선 자리(0457)");
    assert_eq!(w.graft(wrong), Some((0, false)));
    assert_eq!(w.survey_hold, Some(0), "틀리면 든 채로");
    w.player.pos = bed(home);
    assert_eq!(w.graft(home), Some((0, true)));
    assert_eq!(w.survey_hold, None);
    assert_eq!(w.graft(home), None, "빈손이면 없다");
    p.set_count(SURVEY_KEY, SURVEY_ALL as u32);
    let mut w = at(&p);
    assert!(w.survey_plants().iter().all(|(_, _, d)| *d));
    for (q, _, _) in w.survey_plants() {
        w.player.pos = q;
        assert_eq!(w.pluck_near(), None, "다 꽂은 뒤엔 꺾을 것이 없다");
    }
}

/// 돌아온 길머리(G-7, 0426): 방울과 돌을 읽으면(`stone` 끝, C-8 뒤) 도토는 정원을 떠나 길머리에, 선반엔 어치의 도토리 —
/// 도토·라미 누구에게 말을 걸어도 `GardenHome`. 본 뒤 도토는 떠나고 라미는 정원에도 없다(길머리 판자 곁만), 도토리는 남는다.
#[test]
fn the_trailhead_shelf_gets_the_jays_acorn_and_doto_comes_home_once() {
    use crate::atlas::HEAD;
    use crate::lore::{acorn_on_shelf, meet, record_meet, Folk, Lore, Meet};
    use crate::wild::{GARDEN, TRAILHEAD};
    let mut p = profile_done_before("stone");
    for k in [
        crate::lore::HOME_KEY,
        crate::lore::WATER_HOME_KEY,
        crate::lore::CANOPY_HOME_KEY,
    ] {
        p.set(k);
    }
    let at = |region, p: &crate::profile::Profile| {
        let mut w = World::wild(region, Some('2'));
        w.adv.lore = Lore::of(p);
        w.apply_facts();
        w.wild_walls();
        w
    };
    let has = |w: &World, who: Folk| w.folk_here().iter().any(|(f, _)| *f == who);
    // 읽기 전: 도토는 정원에, 길머리엔 없고 도토리도 없다.
    let w = at(TRAILHEAD, &p);
    assert!(!has(&w, Folk::Doto));
    assert!(!acorn_on_shelf(HEAD, &w.adv.lore));
    assert_ne!(meet(Folk::Rami, Some(HEAD), &w.adv.lore), Meet::GardenHome);
    assert!(has(&at(GARDEN, &p), Folk::Doto));
    let v = crate::ventures::get("stone").unwrap();
    crate::ventures::start(&mut p, v);
    crate::ventures::finish(&mut p, v);
    let w = at(TRAILHEAD, &p);
    assert!(acorn_on_shelf(HEAD, &w.adv.lore));
    assert!(w.shelf_here().is_some());
    let folk = w.folk_here();
    for who in [Folk::Doto, Folk::Rami] {
        let q = folk.iter().find(|(f, _)| *f == who).expect("길머리에").1;
        assert!(!w.room.is_solid(q, 4.0), "{who:?} 바닥에");
        assert_eq!(meet(who, Some(HEAD), &w.adv.lore), Meet::GardenHome);
    }
    assert!(!has(&at(GARDEN, &p), Folk::Doto), "정원을 떠났다");
    assert!(
        has(&at(GARDEN, &p), Folk::Rami),
        "라미는 G-7 전까지 정원에도"
    );
    assert!(record_meet(&mut p, Meet::GardenHome));
    assert!(!record_meet(&mut p, Meet::GardenHome), "한 번");
    let w = at(TRAILHEAD, &p);
    assert!(!has(&w, Folk::Doto));
    assert_ne!(meet(Folk::Rami, Some(HEAD), &w.adv.lore), Meet::GardenHome);
    assert!(acorn_on_shelf(HEAD, &w.adv.lore), "도토리는 남는다");
    assert!(!has(&at(GARDEN, &p), Folk::Rami));
    // 마을 텃밭에 심으면(0430) 선반에서 사라진다.
    crate::garden::plant(&mut p, 0, crate::garden::Crop::Acorn).unwrap();
    assert!(!acorn_on_shelf(HEAD, &at(TRAILHEAD, &p).adv.lore));
}

/// QA(0429): 나루 쪽 숨은 길로 도랑에 나오면 큰 물길이 다시 차 있어도 갇히지 않는다 — 큰 물길의 물목과 아래로 나가는
/// 길목(`yy`)까지 걸어 닿는다(쓰러지거나 이어해도 같은 자리라 갇히면 빠져나갈 수 없었다).
#[test]
fn qa_drain_arrival_in_the_ditch_can_walk_out() {
    use crate::map::{cell_center, TILE};
    use crate::wild::{cells_of, DITCH, FERRY, REGIONS};
    let mut w = World::wild(FERRY, Some('1'));
    w.player.pos = cells_of(REGIONS[FERRY].rows, crate::errands::DRAIN_POND)[0];
    w.way_trigger();
    w.take_way();
    assert_eq!(w.adv.region, Some(DITCH));
    let rows = REGIONS[DITCH].rows;
    assert!(
        w.room.is_solid(cell_center(10, 12), 4.0),
        "큰 물길은 차 있다"
    );
    // 선 자리에서 걸어 닿는 칸(몸 반지름으로 막힘을 본다).
    let (wd, ht) = (rows[0].len(), rows.len());
    let start = (w.player.pos / TILE).floor();
    let mut seen = vec![false; wd * ht];
    let mut todo = vec![(start.x as usize, start.y as usize)];
    while let Some((x, y)) = todo.pop() {
        if seen[y * wd + x] {
            continue;
        }
        seen[y * wd + x] = true;
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx as usize >= wd || ny as usize >= ht {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if !seen[ny * wd + nx] && !w.room.is_solid(cell_center(nx, ny), 4.0) {
                todo.push((nx, ny));
            }
        }
    }
    let reach = |c: Vec2| {
        let q = (c / TILE).floor();
        [(0i32, 0i32), (1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| {
                let (x, y) = (q.x as i32 + dx, q.y as i32 + dy);
                x >= 0 && y >= 0 && seen[y as usize * wd + x as usize]
            })
    };
    let latch = cell_center(22, 15);
    assert_eq!(rows[15].as_bytes()[22], b'}', "큰 물길의 물목");
    assert!(reach(latch), "물목 곁에 닿는다");
    let out = cells_of(rows, crate::vines::DITCH_MOUTH);
    assert!(!out.is_empty());
    assert!(out.iter().any(|c| reach(*c)), "나가는 길목에 닿는다");
}

/// 숨은 길(0429): 도랑 큰 물길 서쪽 끝의 땅속 물길 ↔ 나루 못 남서쪽 기슭 — 어느 쪽으로든 건너면 앱에 한 번 알린다.
/// 도랑 쪽 어귀엔 흙길을 굽지 않는다(물길 바닥에 숨은 길).
#[test]
fn the_drain_joins_the_ditch_and_the_pond_both_ways() {
    use crate::adventure::AdvEvent;
    use crate::errands::{DRAIN_DITCH, DRAIN_DITCH_ARRIVE, DRAIN_POND, DRAIN_POND_ARRIVE};
    use crate::wild::{cells_of, DITCH, FERRY, REGIONS};
    let cross = |from: usize, mark: char| {
        let mut w = World::wild(from, Some('1'));
        let cells = cells_of(REGIONS[from].rows, mark);
        assert_eq!(cells.len(), 2, "어귀는 칸 둘");
        w.player.pos = cells[0];
        w.way_trigger();
        assert!(w.adv.way.is_some(), "어귀를 밟으면 건넌다");
        w.take_way();
        w
    };
    let w = cross(DITCH, DRAIN_DITCH);
    assert_eq!(w.adv.region, Some(FERRY));
    let out = crate::map::parse(REGIONS[FERRY].rows)
        .marks
        .iter()
        .find(|(m, _)| *m == DRAIN_POND_ARRIVE)
        .map(|(_, at)| *at)
        .unwrap();
    assert_eq!(w.player.pos, out);
    assert!(w.adv.events.contains(&AdvEvent::DrainFound));
    let w = cross(FERRY, DRAIN_POND);
    assert_eq!(w.adv.region, Some(DITCH));
    assert!(w.adv.events.contains(&AdvEvent::DrainFound));
    let back = crate::map::parse(REGIONS[DITCH].rows)
        .marks
        .iter()
        .find(|(m, _)| *m == DRAIN_DITCH_ARRIVE)
        .map(|(_, at)| *at)
        .unwrap();
    assert!(!w.room.is_solid(back, 6.0), "도랑으로 나온 자리는 마른 둑");
    let drain = cells_of(REGIONS[DITCH].rows, DRAIN_DITCH);
    assert!(w
        .way_paths
        .iter()
        .all(|(a, _)| drain.iter().all(|c| c.distance(*a) > 40.0)));
    // 다른 길목은 알리지 않는다.
    let mut w = World::wild(DITCH, Some('1'));
    w.player.pos = cells_of(REGIONS[DITCH].rows, crate::vines::DITCH_MOUTH)[0];
    w.way_trigger();
    w.take_way();
    assert!(!w.adv.events.contains(&AdvEvent::DrainFound));
}

/// 바람 너머의 줄(0431): 바람이 다 불 때 줄을 따라 걸으면 밀려 떨어지고, 다치지 않고 디딘 바위 칸으로 돌아온다.
/// 잦아든 틈에 걸으면 끝까지 건넌다.
#[test]
fn ridge_rope_drops_you_in_the_gust_and_carries_you_in_the_lull() {
    use crate::input::Actions;
    use crate::map::cell_center;
    let east = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    let ledge = cell_center(21, 29);
    let fresh = |time: f32| {
        let mut w = World::wild(crate::wild::CLIMB, Some('2'));
        w.player.pos = ledge;
        w.player.prev_pos = ledge;
        w.time = time;
        w
    };
    // 다 부는 동안.
    let mut w = fresh(t::WIND_RAMP);
    let hp = w.player.hp;
    let mut fell = false;
    for _ in 0..(1.5 / t::TICK_DT) as usize {
        w.tick(&east);
        if w.air_fall.is_some() {
            fell = true;
            break;
        }
    }
    assert!(fell, "다 불 때는 줄에서 밀려 떨어진다");
    for _ in 0..((t::AIR_FALL_SINK + 0.1) / t::TICK_DT) as usize {
        w.tick(&Actions::default());
    }
    assert!(w.air_fall.is_none());
    assert_eq!(w.player.pos, ledge, "디딘 바위로 돌아온다");
    assert_eq!(w.player.hp, hp, "다치지 않는다");
    // 잦아든 틈.
    let mut w = fresh(t::WIND_PERIOD - t::WIND_LULL + t::WIND_RAMP);
    for _ in 0..(1.6 / t::TICK_DT) as usize {
        w.tick(&east);
        assert!(w.air_fall.is_none(), "잦아든 틈엔 떨어지지 않는다");
    }
    assert!(
        w.player.pos.x > 29.0 * 16.0,
        "줄 끝 너머까지 {}",
        w.player.pos.x
    );
}

/// QA(0432): 턱(`2`)을 건너뛰고 줄 앞 바위로 바로 오르거나 줄 위에 서도 B-1이 열린다 — 안 열리면 모모·안내·B-2가 다 막힌다.
#[test]
fn qa_first_rope_can_be_crossed_without_opening_offmap() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    use crate::lore::Lore;
    use crate::ventures;
    let mut p = crate::profile::Profile::default();
    let stone = ventures::get("stone").unwrap();
    ventures::start(&mut p, stone);
    ventures::finish(&mut p, stone);
    let mark = World::wild(crate::wild::CLIMB, Some('1'))
        .wild_mark(super::beyond::ROPE_FIRST_MARK)
        .unwrap();
    let (rock, _) = World::wild(crate::wild::CLIMB, Some('1'))
        .first_rope()
        .unwrap();
    let mid = crate::map::cell_center(24, 29);
    for at in [rock, mid] {
        assert!(
            at.distance(mark) > t::BEYOND_ARRIVE_R,
            "턱에서 먼 자리 {at}"
        );
        let mut w = World::wild(crate::wild::CLIMB, Some('1'));
        w.adv.lore = Lore::of(&p);
        w.time = t::WIND_PERIOD - t::WIND_LULL + t::WIND_RAMP;
        w.player.pos = at;
        w.player.prev_pos = at;
        w.tick(&Actions::default());
        let n = w
            .adv
            .events
            .iter()
            .filter(|x| **x == AdvEvent::BeyondArrive)
            .count();
        assert_eq!(n, 1, "{at}에서 B-1");
    }
}

/// 바람 너머 B-1(0432): 정원을 다 읽고 오르막의 첫 줄 앞에 서면 `BeyondArrive` 한 번 → (앱이 `offmap` 시작) 모모가 고개 밑에 →
/// 잦아든 틈에 첫 줄을 건너 맞은편 바위에 서면 `Fact::Crossed` 한 번.
#[test]
fn the_first_rope_opens_beyond_and_crossing_it_ends_offmap() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    use crate::lore::{Folk, Lore};
    use crate::ventures::{self, Fact};
    let mut p = crate::profile::Profile::default();
    let stone = ventures::get("stone").unwrap();
    ventures::start(&mut p, stone);
    ventures::finish(&mut p, stone);
    let mut w = World::wild(crate::wild::CLIMB, Some('1'));
    w.adv.lore = Lore::of(&p);
    let told = |w: &World, e: AdvEvent| w.adv.events.iter().filter(|x| **x == e).count();
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert_eq!(told(&w, AdvEvent::BeyondArrive), 0, "어귀에선 아직");
    let mark = w.wild_mark(super::beyond::ROPE_FIRST_MARK).unwrap();
    w.player.pos = mark;
    w.player.prev_pos = mark;
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert_eq!(told(&w, AdvEvent::BeyondArrive), 1, "한 번");
    // 앱이 `offmap`을 시작한다.
    ventures::start(&mut p, ventures::get("offmap").unwrap());
    w.adv.lore = Lore::of(&p);
    w.beyond_told = false;
    assert!(
        w.folk_here().iter().any(|(f, _)| *f == Folk::Momo),
        "고개 밑의 모모"
    );
    let (near, far) = w.first_rope().expect("첫 줄");
    assert!(near.distance(mark) < far.distance(mark));
    // 잦아든 틈에 건넌다.
    w.player.pos = near;
    w.player.prev_pos = near;
    w.time = t::WIND_PERIOD - t::WIND_LULL + t::WIND_RAMP;
    let east = Actions {
        move_dir: (far - near).normalize(),
        ..Default::default()
    };
    let crossed = AdvEvent::Venture(Fact::Crossed);
    let mut at = None;
    for _ in 0..(1.6 / t::TICK_DT) as usize {
        w.tick(&east);
        assert!(w.air_fall.is_none(), "잦아든 틈엔 떨어지지 않는다");
        if told(&w, crossed) > 0 {
            at = Some(w.player.pos);
            break;
        }
    }
    let at = at.expect("건넜다");
    assert!(
        !w.room.over_bridge(at) && !w.room.over_air(at) && at.distance(far) < at.distance(near),
        "줄 끝 너머 바위에서 {at:?}"
    );
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(told(&w, crossed), 1, "맞은편 바위에서 한 번");
}

/// 줄에 걸린 것들(B-2, 0433): 첫 줄을 건넌 뒤 고치 곁에 서면 장면이 한 번 — `caught`가 시작되면 지키기가 열리고
/// 새끼 거미가 내려온다. 끝나면(`caught` 끝) 다시 지은 월드에 고치가 없다.
#[test]
fn the_cocoons_open_caught_and_spiderlings_come_down() {
    use crate::adventure::AdvEvent;
    use crate::enemy::Kind;
    use crate::input::Actions;
    use crate::lore::Lore;
    use crate::ventures;
    let mut p = crate::profile::Profile::default();
    for id in ["stone", "offmap"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
    }
    let mut w = World::wild(crate::wild::CLIMB, Some('3'));
    w.adv.lore = Lore::of(&p);
    let told = |w: &World| {
        w.adv
            .events
            .iter()
            .filter(|x| **x == AdvEvent::BeyondCaught)
            .count()
    };
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert_eq!(told(&w), 0, "가운데 띠 동쪽 끝에선 아직");
    assert!(
        w.guard.as_ref().is_some_and(|g| g.clock.is_none()),
        "고치는 있지만 지키기 전"
    );
    let at = w.guard.as_ref().unwrap().at;
    let stand = at + vec2(t::BEYOND_CAUGHT_R - 8.0, 0.0);
    w.player.pos = stand;
    w.player.prev_pos = stand;
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    assert_eq!(told(&w), 1, "한 번");
    assert!(
        w.guard.as_ref().unwrap().clock.is_none(),
        "사건이 열리기 전엔 지키기를 시작하지 않는다"
    );
    // 앱이 `caught`를 시작한다 — 장면 뒤 그 자리에서 지키기.
    ventures::start(&mut p, ventures::get("caught").unwrap());
    w.adv.lore = Lore::of(&p);
    for _ in 0..30 {
        w.tick(&Actions::default());
    }
    let g = w.guard.as_ref().unwrap();
    assert!(g.clock.is_some() && g.whole, "버티는 지키기");
    assert!(
        w.enemies.iter().any(|e| e.kind == Kind::Spiderling),
        "새끼 거미가 내려온다"
    );
    // 줄지기 거미(0434)는 지도에 둔 것 — 지키기가 부른 것은 새끼 거미뿐.
    assert!(w
        .enemies
        .iter()
        .filter(|e| e.kind != Kind::Ropekeeper)
        .all(|e| e.kind == Kind::Spiderling && !w.room.over_air(e.pos)));
    assert_eq!(told(&w), 1, "장면은 한 번");
    // 지키는 동안 풀려나 앉은 이는 정렬 그리기에 든다(0487) — 뒤로 지나는 몸에 덮이지 않게. 매달린 이는 아직 아니다.
    assert!(w.travelers_drawn().is_empty(), "처음엔 셋 다 매달려 있다");
    let g = w.guard.as_mut().unwrap();
    g.clock = Some(g.time * 0.4);
    let at = g.at.round();
    assert_eq!(
        w.travelers_drawn(),
        vec![(0, at + super::beyond::TRAVELER_SEATS[0], false)],
        "첫 사람이 풀려 앉았다"
    );
    // 끝난 기록으로 다시 지으면 고치(지킬 것)가 없다.
    ventures::finish(&mut p, ventures::get("caught").unwrap());
    let mut w = World::wild(crate::wild::CLIMB, Some('3'));
    w.adv.lore = Lore::of(&p);
    w.apply_facts();
    assert!(w.guard.is_none(), "풀린 뒤엔 고치가 없다");
    assert_eq!(w.travelers_drawn().len(), 3, "풀린 뒤엔 셋 다 앉아 있다");
}

/// 줄지기 거미(0434): 줄에 맞으면 다치지 않고 발이 묶인다 — 묶인 동안 걷지 못하고, 줄은 한 번 쏘아 한 번(거둬 들인다).
/// 특기는 줄을 끊는다. 날아오는 줄을 받아치면 거미가 제 줄에 감겨 `ROPE_SELF_BIND`만큼 멎는다.
/// QA(0434): 줄 위에서는 묶지 않는다(묶이는 시간이 바람 틈보다 길어 반드시 떨어진다), 떨어지면 감긴 줄도 풀린다.
#[test]
fn qa_ropekeeper_on_rock_ties_you_mid_rope() {
    use crate::enemy::State;
    use crate::map::cell_center;
    let mut w = World::wild(crate::wild::CLIMB, Some('2'));
    w.enemies.clear();
    let mid = cell_center(24, 29);
    assert!(w.room.over_bridge(mid), "첫 줄 위");
    w.player.pos = mid;
    w.player.prev_pos = mid;
    let right = vec2(1.0, 0.0);
    w.spawn_mob(Kind::Ropekeeper, mid - right * 70.0);
    w.enemies[0].state = State::Lash {
        time: t::TOAD_EXTEND_TIME,
        dir: right,
    };
    assert!(
        w.enemies[0].tongue_reaches(&w.room, mid, w.player.radius()),
        "줄은 닿는다"
    );
    w.hit_player(&[], &[]);
    assert_eq!(w.player.bound, 0.0, "줄 위에서는 안 묶인다");
    // 바위에서 묶인 뒤 떨어졌다면(밀려서) 디딘 턱에서는 풀린 채 선다.
    w.enemies.clear();
    w.player.bound = t::ROPE_BIND;
    w.air_fall = Some(t::AIR_FALL_SINK);
    w.tick(&crate::input::Actions::default());
    assert!(w.air_fall.is_none());
    assert_eq!(w.player.bound, 0.0, "떨어지면 줄이 풀린다");
}

#[test]
fn ropekeeper_rope_ties_feet_and_a_parry_ties_the_keeper() {
    use crate::enemy::State;
    use crate::input::Actions;
    let right = vec2(1.0, 0.0);
    let mut w = World::new();
    // 물결이 부른 적이 걷는 플레이어를 때려 밀치면 걸은 거리가 난수에 흔들린다.
    w.auto_waves = false;
    w.enemies.clear();
    let p = w.player.pos;
    w.spawn_mob(Kind::Ropekeeper, p + right * 80.0);
    w.enemies[0].state = State::Lash {
        time: t::TOAD_EXTEND_TIME,
        dir: -right,
    };
    let hp = w.player.hp;
    w.hit_player(&[], &[]);
    assert_eq!(w.player.hp, hp, "다치지 않는다");
    assert!(
        (w.player.bound - t::ROPE_BIND * w.player.stats.wrap_mul).abs() < 1e-4,
        "발이 묶였다 {}",
        w.player.bound
    );
    assert!(
        !w.enemies[0].tongue_reaches(&w.room, w.player.pos, w.player.radius()),
        "줄은 그 자리에서 거둔다"
    );
    // 묶인 동안은 걷지 못한다 — 풀리면 다시 걷는다.
    w.enemies.clear();
    let go = Actions {
        move_dir: right,
        ..Default::default()
    };
    let at = w.player.pos;
    for _ in 0..30 {
        w.tick(&go);
    }
    assert!(w.player.pos.distance(at) < 0.5, "묶인 채로는 제자리");
    for _ in 0..(t::ROPE_BIND / t::TICK_DT) as usize {
        w.tick(&go);
    }
    assert_eq!(w.player.bound, 0.0);
    assert!(w.player.pos.distance(at) > 8.0, "풀리면 걷는다");

    // 특기로 끊는다.
    w.player.bound = t::ROPE_BIND;
    w.player.sp = t::SP_MAX;
    w.tick(&Actions {
        special: true,
        ..Default::default()
    });
    assert_eq!(w.player.bound, 0.0, "특기가 줄을 끊었다");

    // 받아치면 거미가 제 줄에 감긴다(보통 받아치기보다 길게), 플레이어는 안 묶인다.
    let mut w = World::new();
    w.auto_waves = false;
    w.enemies.clear();
    w.spawn_mob(Kind::Ropekeeper, p + right * 60.0);
    w.enemies[0].state = State::Lash {
        time: 0.0,
        dir: -right,
    };
    w.player.open_parry_for_test(right);
    w.hit_player(&[], &[]);
    assert_eq!(w.player.bound, 0.0);
    let State::Stunned { time } = w.enemies[0].state else {
        panic!("받아쳐 멎었다 {:?}", w.enemies[0].state);
    };
    let trip = w.player.talents.parry_stun_mul();
    assert!(time >= t::ROPE_SELF_BIND * trip - 1e-4 && t::ROPE_SELF_BIND > t::PARRY_STUN);
}

/// 줄지기 거미(0434)는 바람 너머 오르막에만 — 같은 글자 `j`가 수관 층에선 송충이다.
#[test]
fn ropekeepers_wait_on_the_climb() {
    let w = World::wild(crate::wild::CLIMB, Some('1'));
    let n = w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Ropekeeper)
        .count();
    assert_eq!(n, 2, "가운데 띠 동쪽·위 띠 서쪽");
    assert!(w
        .enemies
        .iter()
        .filter(|e| e.kind == Kind::Ropekeeper)
        .all(|e| !w.room.over_air(e.pos) && e.asleep));
    let w = World::wild(crate::wild::PASS, None);
    assert!(
        w.enemies.iter().all(|e| e.kind != Kind::Ropekeeper),
        "고개(싸움터)엔 없다"
    );
}

/// 사람들이 온다(B-3, 0436)의 기록: `caught`까지 끝낸 기록이어야 `gather`가 시작된다(고개 밑에서 쉬면 — 한 번).
fn gather_profile(stage: crate::ventures::Stage) -> crate::profile::Profile {
    use crate::ventures::{self, Stage};
    let mut p = crate::profile::Profile::default();
    for id in ["stone", "offmap", "caught"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
    }
    if stage >= Stage::Doing {
        assert!(crate::lore::record_gather(&mut p));
    }
    if stage == Stage::Done {
        ventures::finish(&mut p, ventures::get("gather").unwrap());
    }
    p
}

#[test]
fn gather_starts_only_after_the_cocoons_and_once() {
    use crate::ventures::{self, Stage};
    let mut p = crate::profile::Profile::default();
    for id in ["stone", "offmap"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
    }
    assert!(!crate::lore::record_gather(&mut p), "고치 셋이 먼저");
    let p = gather_profile(Stage::NotYet);
    let mut p2 = p.clone();
    assert!(crate::lore::record_gather(&mut p2));
    assert!(!crate::lore::record_gather(&mut p2), "한 번");
    assert_eq!(ventures::stage(&p2, "gather"), Stage::Doing);
}

/// 모인 사람들(B-3): 하는 중이면 야영 둘레에 일곱 + 모모 — 서로·야영 물건과 겹치지 않고 다 걸을 수 있는 바닥. 끝나면 미루·수수·
/// 까치 내외는 오르막을 떠나 바람 고개의 말뚝 곁에, 라미·도토·콩이·모모는 야영에 남는다.
#[test]
fn gathered_folk_stand_round_the_camp_then_by_the_posts() {
    use crate::lore::{Folk, Lore};
    use crate::ventures::Stage;
    let p = gather_profile(Stage::Doing);
    let mut w = World::wild(crate::wild::CLIMB, Some('6'));
    w.adv.lore = Lore::of(&p);
    let folk = w.folk_here();
    let who: Vec<Folk> = folk.iter().map(|(f, _)| *f).collect();
    for f in [
        Folk::Rami,
        Folk::Miru,
        Folk::Susu,
        Folk::Mari,
        Folk::Mori,
        Folk::Doto,
        Folk::Kongi,
        Folk::Momo,
    ] {
        assert_eq!(who.iter().filter(|x| **x == f).count(), 1, "{f:?} 하나");
    }
    let fire = w.camps()[0];
    let things = w.camp_things(0);
    for (i, (f, q)) in folk.iter().enumerate() {
        assert!(
            !w.room.is_solid(*q, 4.0) && w.room.same_level(*q, fire),
            "{f:?} 바닥"
        );
        assert!(q.distance(fire) < 160.0, "{f:?} 야영 둘레 {q:?} {fire:?}");
        for (th, at) in &things {
            assert!(q.distance(*at) >= 16.0, "{f:?}가 {th:?}를 가리지 않게");
        }
        for (g, r) in &folk[i + 1..] {
            assert!(q.distance(*r) >= 16.0, "{f:?}·{g:?} 겹침");
        }
    }
    // 야영 물건이 대화보다 먼저 잡힌다. 모모 앞에서는 말이, 지도 돌에서는 지도가 열려야 한다.
    let map = things
        .iter()
        .find(|(th, _)| *th == CampThing::Map)
        .unwrap()
        .1;
    w.player.pos = map;
    assert!(matches!(
        w.interactable(),
        Some(crate::adventure::Interact::Camp(0, CampThing::Map))
    ));
    w.player.pos = w.wild_mark(crate::lore::MOMO_PASS_MARK).unwrap();
    assert_eq!(
        w.interactable(),
        Some(crate::adventure::Interact::Meet(Folk::Momo))
    );
    // 장면은 모인 사람을 차례로 비추고, 말을 걸면 그 사람이 한 말을 다시(모모는 고개 밑 한마디 그대로).
    let _ = crate::cutscene::beyond_gather(&w);
    let l = Lore::of(&p);
    assert_eq!(
        crate::lore::meet(Folk::Rami, Some(crate::atlas::BEYOND), &l),
        crate::lore::Meet::Gathered(Folk::Rami)
    );
    assert_eq!(
        crate::lore::meet(Folk::Momo, Some(crate::atlas::BEYOND), &l),
        crate::lore::Meet::MomoPass
    );
    let p = gather_profile(Stage::Done);
    w.adv.lore = Lore::of(&p);
    let mut left: Vec<Folk> = w.folk_here().iter().map(|(f, _)| *f).collect();
    left.sort_by_key(|f| format!("{f:?}"));
    assert_eq!(
        left,
        vec![Folk::Doto, Folk::Kongi, Folk::Momo, Folk::Rami],
        "말뚝을 맡은 넷은 고개로"
    );
    let mut pass = World::wild(crate::wild::PASS, Some('1'));
    pass.adv.lore = Lore::of(&p);
    let at_posts = pass.folk_here();
    assert_eq!(at_posts.len(), 4, "{at_posts:?}");
    for (f, q) in &at_posts {
        let post = crate::lore::POST_MARKS
            .iter()
            .filter_map(|m| pass.wild_mark(*m))
            .min_by(|a, b| a.distance(*q).total_cmp(&b.distance(*q)))
            .unwrap();
        assert!(post.distance(*q) < 16.0, "{f:?} 말뚝 곁");
        assert!(
            !pass.room.is_solid(*q, 3.0) && !pass.room.over_air(*q),
            "{f:?} 섬 위"
        );
    }
}

/// 사람마다 자기 앞에서 자기가 열린다(0493, QA): 고개 밑 야영에서 모리 앞에 서도 마리와 말이 열렸다 — `folk_here`의 차례로
/// 먼저 닿는 이를 골라서. 이제 닿는 거리 안에서 가장 가까운 이가 열리고, 말풍선도 그 사람 머리 위에 뜬다.
/// 모인 여덟(오르막의 야영 둘레)과 말뚝 곁 넷(바람 고개) 모두, 네 쪽 어디에 서든.
#[test]
fn each_of_the_folk_opens_from_right_in_front_of_them() {
    use crate::adventure::Interact;
    use crate::lore::Lore;
    use crate::ventures::Stage;
    let p = gather_profile(Stage::Doing);
    let mut camp = World::wild(crate::wild::CLIMB, Some('6'));
    camp.adv.lore = Lore::of(&p);
    let mut pass = World::wild(crate::wild::PASS, Some('1'));
    pass.adv.lore = Lore::of(&p);
    for (w, want) in [(&mut camp, 8), (&mut pass, 4)] {
        let folk = w.folk_here();
        assert_eq!(folk.len(), want, "{folk:?}");
        // 한 사람 곁(`STEP`)에 서면 다른 사람도 닿는 거리에 드는 자리가 있어야 이 시험이 뜻이 있다(차례로 고르면 틀리는 자리):
        // 야영의 까치 내외는 16px, 말뚝 곁의 내외는 22px 떨어져 선다.
        const STEP: f32 = 6.0;
        assert!(
            folk.iter().enumerate().any(|(i, (_, q))| folk[i + 1..]
                .iter()
                .any(|(_, r)| q.distance(*r) < t::INTERACT_RADIUS + STEP)),
            "가까이 선 둘이 없다"
        );
        for (who, q) in &folk {
            let mut stood = 0;
            for off in [
                vec2(0.0, STEP),
                vec2(0.0, -STEP),
                vec2(STEP, 0.0),
                vec2(-STEP, 0.0),
            ] {
                w.player.pos = *q + off;
                // 야영 물건이 더 가까이 잡히는 쪽은 그 물건이 먼저다(0356) — 그 쪽은 건너뛴다.
                if matches!(w.interactable(), Some(Interact::Camp(..))) {
                    continue;
                }
                stood += 1;
                assert_eq!(
                    w.interactable(),
                    Some(Interact::Meet(*who)),
                    "{who:?} 곁({off:?})에서 다른 것이 열린다"
                );
                assert_eq!(
                    w.interact_anchor(),
                    Some(*q - vec2(0.0, 18.0)),
                    "{who:?}: 말풍선이 열릴 사람 머리 위가 아니다"
                );
            }
            assert!(stood >= 2, "{who:?} 곁에 설 자리가 없다");
        }
    }
}

/// 말뚝 곁 넷(0436 → 0438, QA): `gather` 하는 중에 바람 고개에 들어서면 첫 화면부터 서 있다 — 들어선 틱의 `Fact::Pass`를
/// 기다리지 않는다(밝아진 뒤 0.3초 늦게 튀어나왔다). 모이기 전이면 없다.
#[test]
fn post_folk_are_on_the_pass_from_the_first_frame_of_the_gathering() {
    use crate::lore::{Folk, Lore};
    use crate::ventures::Stage;
    let mut pass = World::wild(crate::wild::PASS, Some('1'));
    pass.adv.lore = Lore::of(&gather_profile(Stage::NotYet));
    assert!(pass.folk_here().is_empty(), "모이기 전엔 없다");
    pass.adv.lore = Lore::of(&gather_profile(Stage::Doing));
    let mut who: Vec<Folk> = pass.folk_here().iter().map(|(f, _)| *f).collect();
    who.sort_by_key(|f| format!("{f:?}"));
    assert_eq!(
        who,
        vec![Folk::Mari, Folk::Miru, Folk::Mori, Folk::Susu],
        "틱 하나 전에도 말뚝 곁 넷"
    );
}

/// 모인 뒤(`gather` 하는 중) 바람 고개에 들어서면 `Fact::Pass`가 한 번 — 그 일이 `gather`를 끝낸다. 하기 전이면 없다.
#[test]
fn entering_the_pass_after_the_gathering_ends_gather() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    use crate::lore::Lore;
    use crate::ventures::{self, Fact, Stage};
    let pass = AdvEvent::Venture(Fact::Pass);
    let count = |w: &World| w.adv.events.iter().filter(|e| **e == pass).count();
    let mut w = World::wild(crate::wild::PASS, Some('1'));
    w.adv.lore = Lore::of(&gather_profile(Stage::NotYet));
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(count(&w), 0, "모이기 전엔 아무 일 없다");
    let mut p = gather_profile(Stage::Doing);
    w.adv.lore = Lore::of(&p);
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(count(&w), 1, "한 번");
    assert!(ventures::finish_on(&mut p, crate::atlas::BEYOND, Fact::Pass).is_some());
    assert_eq!(ventures::stage(&p, "gather"), Stage::Done);
}

/// QA(0433 "그 밖"): 가운데 띠의 아래 끝으로 고치를 비켜 지나가도 B-2가 열린다 — `caught` 없이 위 띠로 가지 않는다.
#[test]
fn qa_skirting_the_cocoons_still_opens_caught() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    use crate::lore::Lore;
    use crate::ventures;
    let mut p = crate::profile::Profile::default();
    for id in ["stone", "offmap"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
    }
    let mut w = World::wild(crate::wild::CLIMB, Some('3'));
    w.adv.lore = Lore::of(&p);
    let at = w.wild_mark(crate::wild::GUARD_MARK).unwrap();
    // 띠의 아래 끝 바닥(고치에서 다섯 줄 아래·한 줄 동쪽 — 둥근 곁 56px 밖).
    let stand = at + vec2(16.0, 72.0);
    assert!(
        !w.room.is_solid(stand, 4.0) && w.room.same_level(stand, at),
        "띠 안 바닥"
    );
    assert!(stand.distance(at) > t::BEYOND_CAUGHT_R);
    w.player.pos = stand;
    w.player.prev_pos = stand;
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::BeyondCaught)
            .count(),
        1
    );
    // 위 띠(여섯 줄 위)는 아니다.
    let mut w2 = World::wild(crate::wild::CLIMB, Some('3'));
    w2.adv.lore = Lore::of(&p);
    let up = at - vec2(0.0, 6.0 * 16.0);
    w2.player.pos = up;
    w2.player.prev_pos = up;
    for _ in 0..10 {
        w2.tick(&Actions::default());
    }
    assert!(
        !w2.adv.events.contains(&AdvEvent::BeyondCaught),
        "위 띠에선 안 열린다"
    );
}

/// 조청 할배(0437)의 기록: 모인 기록(`gather` 끝) — `fight`면 B-4도 본 기록(`warden` 하는 중).
fn warden_world(fight: bool, hp: Option<i32>) -> (World, crate::profile::Profile) {
    use crate::input::Actions;
    let mut p = gather_profile(crate::ventures::Stage::Done);
    if fight {
        assert!(crate::lore::record_keeper_near(
            &mut p,
            Some(crate::atlas::BEYOND)
        ));
    }
    let mut w = World::wild(crate::wild::PASS, Some('1'));
    w.keeper_hp_once = hp;
    w.adv.lore = crate::lore::Lore::of(&p);
    w.tick(&Actions::default());
    (w, p)
}

fn warden_at(w: &World) -> usize {
    w.enemies
        .iter()
        .position(|e| e.kind == Kind::Warden)
        .expect("할배가 가운데 섬에")
}

/// 모이기 전엔 고개가 빈다. 모인 뒤엔 가운데 섬에 할배가 자고, 곁(`WARDEN_NEAR_R`)에 서면 B-4가 한 번.
#[test]
fn warden_waits_on_the_middle_island_and_meets_once() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    let mut early = World::wild(crate::wild::PASS, Some('1'));
    early.adv.lore = crate::lore::Lore::of(&gather_profile(crate::ventures::Stage::Doing));
    early.tick(&Actions::default());
    assert!(early.enemies.iter().all(|e| e.kind != Kind::Warden));

    let (mut w, _) = warden_world(false, None);
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    assert!(w.enemies[i].asleep && !w.room.over_air(at));
    assert!(w.pass.is_some(), "고개의 줄 셋");
    assert_eq!(w.pass.as_ref().unwrap().strands.len(), 3);
    let near = |w: &World| {
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::KeeperNear)
            .count()
    };
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(near(&w), 0, "서쪽 섬은 멀다");
    let stand = at + vec2(0.0, 30.0);
    assert!(!w.room.over_air(stand) && !w.room.is_solid(stand, 4.0));
    w.player.pos = stand;
    w.player.prev_pos = stand;
    for _ in 0..10 {
        w.tick(&Actions::default());
    }
    assert_eq!(near(&w), 1, "한 번");
}

/// 2단계(체력 ⅔ 아래): 할배가 줄을 끊으러 가 흔들다 끊는다 — 그 줄 칸은 허공이 되고, `WARDEN_REHANG` 뒤 다시 걸린다.
#[test]
fn warden_cuts_a_rope_into_air_and_it_is_hung_again() {
    use crate::input::Actions;
    let (mut w, _) = warden_world(true, Some(t::WARDEN_HP / 2));
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    w.player.pos = at + vec2(0.0, 30.0);
    w.player.prev_pos = w.player.pos;
    let mut cut = None;
    for _ in 0..(20.0 / t::TICK_DT) as usize {
        w.player.hp = 3;
        w.tick(&Actions::default());
        let p = w.pass.as_ref().unwrap();
        if let Some(k) = p.strands.iter().position(|s| s.cut.is_some()) {
            cut = Some(k);
            break;
        }
    }
    let k = cut.expect("20초 안에 한 줄을 끊는다");
    assert_eq!(w.pass.as_ref().unwrap().phase, 2);
    let cells = w.pass.as_ref().unwrap().strands[k].cells.clone();
    assert!(cells.iter().all(|c| w.room.over_air(*c)), "끊긴 줄은 허공");
    for _ in 0..((t::WARDEN_REHANG + 0.5) / t::TICK_DT) as usize {
        w.player.hp = 3;
        w.tick(&Actions::default());
        if w.pass.as_ref().unwrap().strands[k].whole() {
            break;
        }
    }
    assert!(w.pass.as_ref().unwrap().strands[k].whole(), "다시 걸렸다");
    assert!(
        cells.iter().all(|c| !w.room.over_air(*c)),
        "다시 건널 수 있다"
    );
}

/// 끝(받아서 건다): 주저앉은 할배가 굵은 줄을 던지고, 받아치면 잡힌다 — 쥔 채 말뚝 셋을 차례로 걸면 바람이 그친다.
#[test]
fn warden_rope_caught_and_hung_three_times_calms_the_pass() {
    use crate::adventure::{AdvEvent, WardenBeat};
    use crate::input::Actions;
    use crate::ventures::Fact;
    let (mut w, _) = warden_world(true, Some(1));
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    w.player.pos = at + vec2(0.0, 40.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    w.tick(&Actions::default());
    assert_eq!(w.pass.as_ref().unwrap().phase, 4);
    assert!(w
        .adv
        .events
        .contains(&AdvEvent::WardenBeat(WardenBeat::Spent)));
    let start = w.player.pos;
    for n in 0..crate::warden::HANGS {
        // 받아칠 때까지(던지는 줄 하나가 다 날아오는 사이에 잡는다).
        let mut held = false;
        for _ in 0..((t::WARDEN_THROW_FIRST.max(t::WARDEN_THROW_GAP) + t::WARDEN_THROW_TIME + 0.5)
            / t::TICK_DT) as usize
        {
            let dir = (w.enemies[i].pos - w.player.pos).normalize();
            w.player.open_parry_for_test(dir);
            w.tick(&Actions::default());
            if w.pass.as_ref().unwrap().held {
                held = true;
                break;
            }
        }
        assert!(held, "{n}째 줄을 잡았다");
        if n == 0 {
            assert!(w
                .adv
                .events
                .contains(&AdvEvent::WardenBeat(WardenBeat::Caught)));
        }
        let post = w
            .wild_mark(crate::lore::POST_MARKS[n as usize])
            .expect("말뚝");
        assert!(
            w.warden_rope().is_some_and(|(_, q)| q == Some(post)),
            "다음 말뚝을 가리킨다"
        );
        w.player.pos = post + vec2(10.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.player.state = crate::player::State::Free;
        // 받아친 멈춤(히트스톱)이 풀리면 건다.
        for _ in 0..30 {
            w.tick(&Actions::default());
            if w.pass.as_ref().unwrap().hung > n {
                break;
            }
        }
        assert_eq!(w.pass.as_ref().unwrap().hung, n + 1);
        w.player.pos = start;
        w.player.prev_pos = start;
    }
    assert!(w.pass.as_ref().unwrap().calm);
    assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::KeeperCalm)));
    assert_eq!(w.warden_hung().len(), 3, "건 줄 셋");
}

/// QA(0437 → 0439): 싸움이 이는 동안 서쪽 길목 `<`으로 오르막에 나가지 못한다 — 나갔다 오면 월드를 새로 지어 싸움이 처음부터였다
/// (끝 단계에 줄을 들고 첫 말뚝을 지나치면 닿았다). 1단계에도 닫히고, 다 건 뒤엔 다시 열린다.
#[test]
fn qab4_leave_and_return_during_the_finale() {
    use crate::input::Actions;
    let way = crate::wild::cells_of(crate::wild::REGIONS[crate::wild::PASS].rows, '<')[1];
    let stand = |w: &mut World, at: Vec2| {
        w.player.pos = at;
        w.player.prev_pos = at;
        w.player.state = crate::player::State::Free;
        for _ in 0..3 {
            w.tick(&Actions::default());
        }
    };
    // 싸움 전: 길목은 열려 있다.
    let (mut w, _) = warden_world(false, None);
    stand(&mut w, way);
    assert!(w.adv.way.is_some(), "싸움 전엔 나간다");
    // 1단계: 할배가 깨면 닫힌다.
    let (mut w, _) = warden_world(true, None);
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    stand(&mut w, at + vec2(0.0, 40.0));
    assert!(!w.enemies[i].asleep && w.warden_fighting(), "깼다");
    stand(&mut w, way);
    assert!(
        w.adv.way.is_none() && w.adv.fade.is_none(),
        "1단계엔 못 나간다"
    );
    // 끝 단계(받아서 건다): 주저앉은 뒤에도 닫혀 있다.
    let (mut w, _) = warden_world(true, Some(1));
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    stand(&mut w, at + vec2(0.0, 40.0));
    for _ in 0..10 {
        w.enemies[i].hp = 0;
        w.enemies[i].spent = true;
        w.tick(&Actions::default());
        if w.pass.as_ref().unwrap().phase == 4 {
            break;
        }
    }
    assert_eq!(w.pass.as_ref().unwrap().phase, 4);
    stand(&mut w, way);
    assert!(
        w.adv.way.is_none() && w.adv.fade.is_none(),
        "끝 단계엔 못 나간다"
    );
    // 다 걸면(풀림) 다시 열린다.
    if let Some(p) = w.pass.as_mut() {
        p.calm = true;
    }
    stand(&mut w, way + vec2(0.0, 2.0));
    assert!(w.adv.way.is_some(), "풀린 뒤엔 나간다");
}

/// QA(0437 → 0439): 3단계에 건너온 이웃은 허공 칸에 서지 않는다 — 플레이어 뒤 자리가 벼랑 밖이면 다른 곁 자리로.
#[test]
fn qab4_joiners_in_phase_three() {
    use crate::input::Actions;
    let (mut w, _) = warden_world(true, Some(18));
    let i = warden_at(&w);
    let at = w.enemies[i].pos;
    w.player.pos = at + vec2(0.0, 40.0);
    w.player.prev_pos = w.player.pos;
    for _ in 0..3 {
        w.tick(&Actions::default());
    }
    assert_eq!(w.pass.as_ref().unwrap().phase, 3);
    assert!(w.companion.is_some(), "건너온 이웃");
    // 가운데 섬의 남쪽 끝(아래가 허공)에서 위를 보고 선다 — 비스듬히 뒤 자리는 벼랑 밖.
    let edge = (0..200)
        .map(|k| at + vec2(0.0, k as f32))
        .take_while(|q| !w.room.over_air(*q))
        .last()
        .unwrap()
        - vec2(0.0, 4.0);
    assert!(
        w.room
            .over_air(crate::wild::Companion::post(edge, vec2(0.0, -1.0))),
        "시험 자리: 뒤 자리가 허공"
    );
    w.enemies.clear();
    for _ in 0..(2.0 / t::TICK_DT) as usize {
        w.player.pos = edge;
        w.player.prev_pos = edge;
        w.player.facing = vec2(0.0, -1.0);
        w.player.state = crate::player::State::Free;
        w.tick(&Actions::default());
    }
    let c = w.companion.expect("이웃");
    assert!(!w.room.over_air(c.pos), "허공에 떠 있지 않다: {:?}", c.pos);
    assert!(c.pos.distance(edge) < 24.0, "곁에 있다");
}

/// 줄다리(0440): 지을 때 다리 칸은 허공이고, 셋째 줄을 거는 순간 밟는 다리가 된다(바람이 불지 않는 칸).
#[test]
fn bridge_span_opens_when_the_third_rope_is_hung() {
    use crate::input::Actions;
    let (mut w, _) = warden_world(true, Some(1));
    let span = w.pass.as_ref().unwrap().span0.clone();
    assert!(span.len() >= 16);
    assert!(span.iter().all(|c| w.room.over_air(*c)), "풀리기 전엔 허공");
    let i = warden_at(&w);
    w.enemies[i].hp = 0;
    w.enemies[i].spent = true;
    w.tick(&Actions::default());
    assert_eq!(w.pass.as_ref().unwrap().phase, 4);
    {
        let p = w.pass.as_mut().unwrap();
        p.hung = crate::warden::HANGS - 1;
        p.held = true;
    }
    let post = w
        .wild_mark(crate::lore::POST_MARKS[(crate::warden::HANGS - 1) as usize])
        .unwrap();
    w.player.pos = post + vec2(10.0, 0.0);
    w.player.prev_pos = w.player.pos;
    w.player.state = crate::player::State::Free;
    for _ in 0..30 {
        w.tick(&Actions::default());
        if w.pass.as_ref().unwrap().calm {
            break;
        }
    }
    assert!(w.pass.as_ref().unwrap().calm);
    assert!(
        span.iter()
            .all(|c| w.room.over_bridge(*c) && !w.room.over_air(*c)),
        "셋째 줄을 걸면 다리"
    );
    // B-6 끝 장면을 건너뛰어도 할배는 다리 한끝에 앉는다(QA 0440 뒤 — 전엔 가운데 섬에 남았다).
    let seat = w.wild_mark(crate::wild::WARDEN_SEAT).unwrap();
    skip_scene(crate::cutscene::beyond_warden_end(&w), &mut w);
    assert_eq!(w.enemies[warden_at(&w)].pos, seat, "건너뛰어도 다리 한끝");
    assert!(
        w.enemies[warden_at(&w)].seated,
        "앉은 뒤엔 매듭 세는 칸(0485)"
    );
}

/// W-3(걸린 가지)을 건너뛰어도 물벽이 나루로 쓸어 간다(QA 0440 뒤 — 전엔 둑 밑에 남아 다시 읽어야 했다).
#[test]
fn skipping_the_jam_scene_still_washes_to_the_ferry() {
    let mut w = World::wild(crate::wild::DAM, None);
    assert!(!w.washing && w.adv.way.is_none());
    skip_scene(crate::cutscene::water_jam(&w), &mut w);
    assert!(w.washing, "쓸려 간다");
    assert_eq!(
        w.adv.way.as_ref().map(|way| way.to),
        Some(crate::wild::Spot::Region(crate::wild::FERRY))
    );
}

/// 장면을 뒤로 버튼으로 끝까지 건너뛴다.
fn skip_scene(mut c: crate::cutscene::Cutscene, w: &mut World) {
    let skip = Actions {
        cancel: true,
        ..Default::default()
    };
    for _ in 0..600 {
        c.update(&skip, t::TICK_DT, w);
        if c.is_done() {
            return;
        }
    }
    panic!("장면이 건너뛰어지지 않았다");
}

/// 줄다리(0440): 풀린 기록으로 지은 고개 — 할배는 다리 한끝(`6`)에 앉아 있고 다리는 놓여 있다. 곁에 서면 B-7이 한 번, 토막을 넘긴
/// 뒤 다리를 걸어 건너도 떨어지지 않고, 맞은편 끝(`7`)에 서면 B-8이 한 번.
#[test]
fn calm_warden_sits_at_the_bridge_head_and_the_bridge_scenes_fire() {
    use crate::adventure::AdvEvent;
    use crate::input::Actions;
    use crate::ventures;
    let mut p = gather_profile(ventures::Stage::Done);
    for id in ["warden", "bridge"] {
        let v = ventures::get(id).unwrap();
        ventures::start(&mut p, v);
        if id == "warden" {
            ventures::finish(&mut p, v);
        }
    }
    let mut w = World::wild(crate::wild::PASS, Some('O'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.tick(&Actions::default());
    let seat = w.wild_mark(crate::wild::WARDEN_SEAT).unwrap();
    let i = warden_at(&w);
    assert_eq!(w.enemies[i].pos, seat, "다리 한끝에 앉았다");
    assert!(w.enemies[i].spent);
    let span = w.pass.as_ref().unwrap().span0.clone();
    assert!(span.iter().all(|c| w.room.over_bridge(*c)), "다리가 놓였다");
    assert!(!w.adv.events.contains(&AdvEvent::BridgeHead), "멀면 아직");
    // B-7.
    w.player.pos = seat + vec2(0.0, 24.0);
    w.player.prev_pos = w.player.pos;
    w.tick(&Actions::default());
    assert!(w.adv.events.contains(&AdvEvent::BridgeHead));
    w.adv.events.clear();
    w.tick(&Actions::default());
    assert!(!w.adv.events.contains(&AdvEvent::BridgeHead), "한 번");
    // 토막을 넘기고(앱) 다리를 건넌다.
    assert!(crate::lore::record_bridge_part(&mut p, 1));
    w.adv.lore = crate::lore::Lore::of(&p);
    let end = w.wild_mark(crate::wild::BRIDGE_END).unwrap();
    let y = span.iter().map(|c| c.y).sum::<f32>() / span.len() as f32;
    let x0 = span.iter().map(|c| c.x).fold(f32::MAX, f32::min);
    w.player.pos = vec2(x0 - 16.0, y);
    w.player.prev_pos = w.player.pos;
    let walk = Actions {
        move_dir: vec2(1.0, 0.0),
        ..Default::default()
    };
    let mut fired = false;
    for _ in 0..(6.0 / t::TICK_DT) as usize {
        w.tick(&walk);
        assert!(
            w.air_fall.is_none(),
            "다리 위에서 떨어지지 않는다: {:?}",
            w.player.pos
        );
        if w.adv.events.contains(&AdvEvent::BridgeEnd) {
            fired = true;
            break;
        }
    }
    assert!(fired, "맞은편 끝에서 B-8 ({:?} → {:?})", w.player.pos, end);
}

/// 맺음 E-1(0441): 줄다리를 건너면 길머리 선반에 매듭 끈이 놓이고 보리가 바닥에 나와 선다 — 장면 둘(길머리·마을 모닥불)이
/// 지어진다(마을 장면의 저녁은 `cutscene/beyond.rs`의 시험).
#[test]
fn the_home_scene_has_bori_by_the_shelf_and_the_village_fire_ends_in_daylight() {
    use crate::atlas::HEAD;
    use crate::lore::{cord_on_shelf, meet, Folk, Lore, Meet};
    use crate::wild::TRAILHEAD;
    let mut p = profile_done_before("home");
    let home = crate::ventures::get("home").unwrap();
    crate::ventures::start(&mut p, home);
    for k in [
        crate::lore::HOME_KEY,
        crate::lore::WATER_HOME_KEY,
        crate::lore::CANOPY_HOME_KEY,
        crate::lore::GARDEN_HOME_KEY,
    ] {
        p.set(k);
    }
    let mut w = World::wild(TRAILHEAD, Some('2'));
    w.adv.lore = Lore::of(&p);
    w.apply_facts();
    w.wild_walls();
    assert!(cord_on_shelf(HEAD, &w.adv.lore));
    assert!(w.shelf_here().is_some());
    let bori = w
        .folk_here()
        .into_iter()
        .find(|(f, _)| *f == Folk::Bori)
        .expect("보리가 길머리에")
        .1;
    assert!(!w.room.is_solid(bori, 4.0));
    assert_eq!(meet(Folk::Bori, Some(HEAD), &w.adv.lore), Meet::BeyondHome);
    let _ = crate::cutscene::beyond_home(&w);
    let v = World::village(crate::village::State::of(
        &p,
        crate::equipment::Character::Mole,
    ));
    let _ = crate::cutscene::beyond_home_fire(
        &v,
        &crate::endings::Epilogue::of(&crate::profile::Profile::default()),
    );
}

/// 물가 숲 생태 조사(0449): 나루의 밤 뒤 못에 물고기 떼 — 배를 타고 곁에 가야 포포가 알아보고, 그 뒤 배가 곁에 있으면
/// 떼가 갈대밭 속 숨은 못까지 이끈다. 닿으면 한 번 알리고, 찾은 기록이면 처음부터 숨은 못에서 맴돈다.
#[test]
fn the_fish_school_leads_the_boat_to_the_hidden_pond() {
    use crate::adventure::AdvEvent;
    use crate::errands::School;
    use crate::lore::Lore;
    let mut p = crate::profile::Profile::default();
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::FERRY, Some('4'));
        w.adv.lore = Lore::of(p);
        w
    };
    let count = |w: &World, e: AdvEvent| w.adv.events.iter().filter(|x| **x == e).count();
    let mut w = at(&p);
    w.errand_tick();
    assert!(w.school.is_none(), "나루의 밤이 끝나기 전엔 떼가 없다");
    let ferry = crate::ventures::get("ferry").unwrap();
    crate::ventures::start(&mut p, ferry);
    crate::ventures::finish(&mut p, ferry);
    let mut w = at(&p);
    w.player.pos = School::way(0);
    w.errand_tick();
    assert!(w.school.is_some(), "나루의 밤 뒤엔 못에 떼");
    assert_eq!(
        count(&w, AdvEvent::FishSeen),
        0,
        "걸어서는(배 밖) 알아보지 않는다"
    );
    w.aboard = true;
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        count(&w, AdvEvent::FishSeen),
        1,
        "배를 타고 곁에 가면 한 번"
    );
    assert_eq!(w.school.unwrap().leg, 0, "알아보기 전엔 이끌지 않는다");
    p.set(crate::errands::FISH_SEEN);
    let mut w = at(&p);
    w.aboard = true;
    for _ in 0..60 * 60 {
        if let Some(s) = w.school {
            w.player.pos = s.pos;
        }
        w.errand_tick();
        if w.school.is_some_and(|s| s.home()) {
            break;
        }
    }
    assert!(w.school.unwrap().home(), "배가 곁에 있으면 숨은 못까지");
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        count(&w, AdvEvent::FishFound),
        1,
        "숨은 못의 떼 곁이면 한 번"
    );
    p.set(crate::errands::FISH_FOUND);
    let mut w = at(&p);
    w.errand_tick();
    assert!(w.school.unwrap().home(), "찾은 기록이면 숨은 못에서 맴돈다");
    w.aboard = true;
    w.player.pos = School::way(crate::errands::FISH_WAY.len() - 1);
    w.errand_tick();
    assert_eq!(count(&w, AdvEvent::FishFound), 0, "찾은 뒤엔 그만");
}

/// 셋이 탄 나룻배(0494): 모는 이·포포·동행(콩이)이 배의 세 자리(`Pilot::seats`)에 앉고, 배가 돌면 자리도 뒤집힌다 —
/// 동행의 자리가 따로 셈해져 뱃몸 밖으로 나가 있던 것을 한 표로 모았다.
#[test]
fn three_aboard_sit_at_the_boat_seats() {
    use crate::wild::Pilot;
    let mut p = crate::profile::Profile::default();
    for id in ["dry", "jam", "ferry", "weir"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(&mut p, v);
        crate::ventures::finish(&mut p, v);
    }
    let mut w = World::wild(crate::wild::FERRY, Some('4'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.enemies.clear();
    w.tick(&Actions::default());
    assert_eq!(
        w.companion.as_ref().map(|c| c.who),
        Some(Who::Kongi),
        "둑 위에 오른 뒤엔 콩이가 동행"
    );
    let boat = w.pilot.expect("나루의 밤 뒤엔 배").pos;
    w.player.pos = boat;
    w.use_boat();
    assert!(w.aboard);
    let sit = |w: &World, left: bool| {
        let b = w.pilot.unwrap();
        assert_eq!(b.face_left, left);
        let s = Pilot::seats(b.pos, left, true);
        assert!(
            w.player.pos.distance(s[0]) < 0.01,
            "모는 이 {}",
            w.player.pos
        );
        let n = w.npc.as_ref().unwrap().pos;
        assert!(n.distance(s[1]) < 1.0, "포포는 뱃머리 자리 {n} {}", s[1]);
        let c = w.companion.as_ref().unwrap().pos;
        assert!(c.distance(s[2]) < 0.01, "동행은 고물 자리 {c} {}", s[2]);
        // 셋 다 배 몸(`BOAT_HALF`) 안: 배 밖 물 위에 서지 않는다.
        for q in [w.player.pos, n, c] {
            assert!(
                (q.x - b.pos.x).abs() < t::BOAT_HALF.0 && (q.y - b.pos.y).abs() <= t::BOAT_HALF.1,
                "배 안 {} (배 {})",
                q,
                b.pos
            );
        }
    };
    for _ in 0..60 {
        w.tick(&Actions::default());
    }
    sit(&w, false);
    let left = Actions {
        move_dir: vec2(-1.0, 0.0),
        ..Default::default()
    };
    for _ in 0..6 {
        w.tick(&left);
    }
    for _ in 0..90 {
        w.tick(&Actions::default());
    }
    sit(&w, true);
}

/// 물고기 떼(0449)를 진짜 배(장대 배의 몰기·갈대에 부딪힘)로 따라가면 갈대밭 미로의 숨은 못에 닿는다 — 배가 미로의
/// 두 칸 물길을 지나는지, 떼가 기다리고 이끄는 자리들이 배로 닿는 자리인지.
#[test]
fn a_boat_following_the_fish_reaches_the_hidden_pond() {
    use crate::adventure::AdvEvent;
    let mut p = crate::profile::Profile::default();
    let ferry = crate::ventures::get("ferry").unwrap();
    crate::ventures::start(&mut p, ferry);
    crate::ventures::finish(&mut p, ferry);
    p.set(crate::errands::FISH_SEEN);
    let mut w = World::wild(crate::wild::FERRY, Some('4'));
    w.adv.lore = crate::lore::Lore::of(&p);
    w.tick(&Actions::default());
    let boat = w.pilot.expect("나루의 밤 뒤엔 배").pos;
    w.player.pos = boat;
    w.use_boat();
    assert!(w.aboard, "배에 오른다");
    let mut found = None;
    for i in 0..60 * 60 {
        let s = w.school.expect("떼");
        let me = w.player.pos;
        // 떼를 쫓는다: 헤엄치는 동안은 떼가, 기다리는 동안은 떼 자리가 겨눌 곳.
        let to = s.pos - me;
        let dir = if to.length() > 6.0 {
            to.normalize()
        } else {
            Vec2::ZERO
        };
        w.tick(&Actions {
            move_dir: dir,
            ..Default::default()
        });
        if w.adv.events.contains(&AdvEvent::FishFound) {
            found = Some(i);
            break;
        }
    }
    let s = w.school.unwrap();
    assert!(
        found.is_some(),
        "숨은 못에 못 닿았다: 배 {:?} 떼 {:?}",
        w.player.pos / crate::map::TILE,
        s
    );
    assert!(s.home(), "닿은 곳은 숨은 못");
}

/// 물고기 떼를 알아보는 거리는 배 한가운데에서 잰다(0495): 모는 이의 자리를 뱃몸 안으로 올린 뒤(0494) 그 5px만큼 판정이 밀려,
/// 선착에서 곧장 동쪽으로만 몰면 장면이 안 떴다(가장 가까울 때 84px, 문턱 80). 앉는 자리가 어디든 판정은 배를 보고,
/// 그 길(가장 가까울 때 꼭 다섯 칸)에서도 알아본다.
#[test]
fn the_fish_are_noticed_from_the_middle_of_the_boat() {
    use crate::adventure::AdvEvent;
    let mut p = crate::profile::Profile::default();
    let ferry = crate::ventures::get("ferry").unwrap();
    crate::ventures::start(&mut p, ferry);
    crate::ventures::finish(&mut p, ferry);
    let fresh = || {
        let mut w = World::wild(crate::wild::FERRY, Some('4'));
        w.adv.lore = crate::lore::Lore::of(&p);
        w.tick(&Actions::default());
        assert!(w.pilot.is_some(), "나루의 밤 뒤엔 배");
        w
    };
    let seen = |w: &World| w.adv.events.contains(&AdvEvent::FishSeen);
    // 재는 곳: 배는 문턱 안, 모는 이는 문턱 밖 → 알아본다. 거꾸로면 아니다.
    let school = crate::errands::School::start().pos;
    let (inside, outside) = (t::FISH_NOTICE_R - 2.0, t::FISH_NOTICE_R + 20.0);
    let mut w = fresh();
    w.aboard = true;
    w.pilot.as_mut().unwrap().pos = school - vec2(inside, 0.0);
    w.player.pos = school - vec2(outside, 0.0);
    w.errand_tick();
    assert!(seen(&w), "배가 문턱 안이면 모는 이의 자리와 상관없이");
    let mut w = fresh();
    w.aboard = true;
    w.pilot.as_mut().unwrap().pos = school - vec2(outside, 0.0);
    w.player.pos = school - vec2(inside, 0.0);
    w.errand_tick();
    assert!(!seen(&w), "배가 문턱 밖이면 아니다");
    // 진짜 배로: 선착에서 타고 동쪽으로만.
    let mut w = fresh();
    w.player.pos = w.pilot.unwrap().pos;
    w.use_boat();
    assert!(w.aboard, "배에 오른다");
    let from = w.pilot.unwrap().pos;
    let mut near = f32::MAX;
    for _ in 0..60 * 20 {
        w.tick(&Actions {
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        });
        near = near.min(w.school.expect("떼").pos.distance(w.pilot.unwrap().pos));
        if seen(&w) {
            break;
        }
    }
    assert!(
        seen(&w),
        "동쪽으로만 몰아도 알아본다: 가장 가까울 때 {near:.1}px, 문턱 {}",
        t::FISH_NOTICE_R
    );
    // 밀자마자는 아니다(0496): 선착을 떠나 좀 저어 나간 뒤에 — 배에서 내리는 말풍선(`DOCK_REACH`)이 걷힌 다음.
    let went = w.pilot.unwrap().pos.distance(from);
    assert!(
        went >= 20.0,
        "장면은 {went:.1}px 저어 나간 뒤에(선착에서 떼까지 {:.1}px)",
        school.distance(from)
    );
}

/// 나이테 방(0455): 다툼 전엔 새김이 없고, 둥근 방에 들어서면 한 번 알리고, 말을 꺼낸 뒤에만 곁에서 문지르고, 드러낸 것은 다시 안 뜬다.
#[test]
fn the_ring_room_carvings_are_rubbed_one_by_one() {
    use crate::adventure::{AdvEvent, Interact};
    use crate::errands::{RINGS_ASK, RINGS_COUNT, RINGS_KEY};
    use crate::lore::Lore;
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::TRUNK, Some('P'));
        w.adv.lore = Lore::of(p);
        w
    };
    assert!(
        at(&profile_done_before("quarrel"))
            .ring_carvings()
            .is_empty(),
        "다툼 전엔 먼지에 묻혀 있다"
    );
    let mut p = profile_done_before("knots");
    let mut w = at(&p);
    let marks = w.ring_carvings();
    assert_eq!(marks.len(), RINGS_COUNT);
    for (q, done) in &marks {
        assert!(!w.room.is_solid(*q, 4.0) && !done, "새김 앞은 바닥");
    }
    w.errand_tick();
    assert!(
        !w.adv.events.contains(&AdvEvent::RingsOpen),
        "방 밖에선 아직"
    );
    w.player.pos = w.rings_heart().unwrap();
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::RingsOpen)
            .count(),
        1,
        "처음 들어서면 한 번"
    );
    w.player.pos = marks[0].0;
    assert_eq!(w.rub_near(), None, "말을 꺼내기 전엔 문지르지 않는다");
    p.set(RINGS_ASK);
    let mut w = at(&p);
    w.player.pos = marks[2].0;
    assert_eq!(w.interactable(), Some(Interact::Rub(2)));
    assert!(w.interact_anchor().is_some(), "문지르기 말풍선 자리(0457)");
    assert!(!w.rub(0), "곁이 아닌 것은 못 문지른다");
    assert!(w.rub(2));
    p.set_count(RINGS_KEY, 0b100);
    let mut w = at(&p);
    w.player.pos = marks[2].0;
    assert_eq!(w.rub_near(), None, "드러낸 것은 다시 뜨지 않는다");
    assert!(w.ring_carvings()[2].1);
}

/// 길머리 선반(QA 0459): 기록을 넣고 `apply_facts`만 해도 판·방울 기둥·판 앞의 작은 것 위로 걸어 지나가지 못한다
/// (전엔 `wild_walls`를 따로 불러야 막혔다 — 판 곁을 지나 벼랑 끝·작은 것 위에 섰다).
#[test]
fn the_trailhead_shelf_blocks_without_a_rebuild() {
    use crate::lore::Lore;
    let mut p = profile_done_before("home");
    p.set(crate::errands::SHELL_FOUND);
    p.set(crate::errands::SHELL_BACK);
    let mut w = World::wild(crate::wild::TRAILHEAD, None);
    let shelf_free = |w: &World| {
        let c = w.wild_mark(crate::lore::SHELF_MARK).unwrap();
        !w.room.is_solid(c, 2.0) && !w.room.is_solid(c + vec2(0.0, 9.0), 2.0)
    };
    assert!(shelf_free(&w), "선반이 서기 전엔 빈 땅");
    w.adv.lore = Lore::of(&p);
    w.apply_facts();
    let c = w.shelf_here().expect("pillar 뒤엔 선반");
    assert!(
        !crate::lore::smalls_on_shelf(crate::atlas::HEAD, &w.adv.lore).is_empty(),
        "작은 것이 놓였다"
    );
    assert!(w.room.is_solid(c, 2.0), "판");
    assert!(w.room.is_solid(c + vec2(0.0, 9.0), 2.0), "판 앞의 작은 것");
}

/// 숨은 길 가지(0460): 가지 층 서쪽 끝 `<`을 밟으면 언덕 북동 마루의 잎 더미 곁에 내리고 찾음을 알린다. 흙길은 끝 가지에
/// 안 닿고(숨은 길), 언덕에서 가지 층으로 오르는 길목은 없다(한쪽 길).
#[test]
fn the_branch_drops_from_the_boughs_onto_the_hill() {
    use crate::adventure::AdvEvent;
    use crate::errands::{branch_arrive, BRANCH_MARK};
    use crate::wild::{cells_of, Spot, BOUGHS, HILL_FULL, REGIONS};
    let mut w = World::wild(BOUGHS, Some('3'));
    let tip = cells_of(REGIONS[BOUGHS].rows, BRANCH_MARK);
    assert!(w
        .way_paths
        .iter()
        .all(|(a, _)| tip.iter().all(|c| c.distance(*a) > 40.0)));
    w.player.pos = tip[0];
    w.way_trigger();
    assert!(w.adv.way.is_some(), "가지 끝을 밟으면 뛰어내린다");
    w.take_way();
    assert_eq!(w.adv.region, Some(HILL_FULL));
    assert_eq!(w.player.pos, branch_arrive());
    assert_eq!(w.adv.save_pos, branch_arrive());
    assert!(!w.room.is_solid(w.player.pos, 6.0), "내린 자리는 바닥");
    assert!(w.adv.events.contains(&AdvEvent::BranchFound));
    assert!(
        REGIONS[HILL_FULL]
            .ways
            .iter()
            .all(|wy| wy.to != Spot::Region(BOUGHS)),
        "언덕에서 가지로 오르지 못한다"
    );
}

/// 줄에 걸린 씨앗들(0464): 여행자를 풀기 전엔 씨앗이 없고, 줄 끝 여섯(아래 띠 서쪽부터)이 땅 위에 있고, 처음 곁에 서면 한 번
/// 알리고, 말을 꺼낸 뒤에만 살피고, 맞힌 것은 다시 안 뜬다.
#[test]
fn the_rope_seeds_open_after_caught_and_hide_once_sorted() {
    use crate::adventure::{AdvEvent, Interact};
    use crate::errands::{SEEDS_ASK, SEEDS_KEY, SEED_COUNT};
    use crate::lore::Lore;
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::CLIMB, Some('2'));
        w.adv.lore = Lore::of(p);
        w.enemies.clear();
        w
    };
    assert!(
        at(&profile_done_before("caught")).rope_seeds().is_empty(),
        "여행자를 풀기 전엔 없다"
    );
    let mut p = profile_done_before("gather");
    let mut w = at(&p);
    let seeds = w.rope_seeds();
    assert_eq!(seeds.len(), SEED_COUNT);
    for (q, done) in &seeds {
        assert!(!w.room.is_solid(*q, 4.0) && !done, "씨앗 곁은 디딜 땅");
    }
    assert!(
        seeds.windows(2).all(|s| s[0].0.y >= s[1].0.y),
        "아래 띠부터"
    );
    assert!(seeds[0].0.x < seeds[1].0.x, "띠 안에선 서쪽부터");
    w.player.pos = seeds[0].0;
    w.errand_tick();
    w.errand_tick();
    assert_eq!(
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::SeedsOpen)
            .count(),
        1,
        "처음 곁에 서면 한 번"
    );
    assert_eq!(w.seed_near(), None, "말을 꺼내기 전엔 살피지 않는다");
    p.set(SEEDS_ASK);
    let mut w = at(&p);
    w.player.pos = seeds[5].0;
    assert_eq!(w.interactable(), Some(Interact::Seed(5)));
    assert!(w.interact_anchor().is_some(), "살피기 말풍선 자리");
    p.set_count(SEEDS_KEY, 1 << 5);
    let mut w = at(&p);
    w.player.pos = seeds[5].0;
    assert_eq!(w.seed_near(), None, "맞힌 것은 다시 뜨지 않는다");
    assert!(w.rope_seeds()[5].1);
}

/// 다시 걷기(0465): 줄다리를 건너기 전엔 지나온 네 곳이 그대로고, 건넌 뒤엔 새 길이 난다 — 언덕은 풀이 걷혀 풀밭이 아니고,
/// 가지 층은 허공이 다리 칸이 되고, 나루·정원은 막던 칸(깊은 물·도랑 덩굴)이 트인다. 처음 밟으면 한 번 알리고, 적은 뒤엔 없다.
#[test]
fn new_paths_open_after_the_bridge_and_tell_once() {
    use crate::adventure::AdvEvent;
    use crate::errands::{walk_new_path, NewPath, NEW_PATHS};
    use crate::lore::Lore;
    let at = |path: NewPath, p: &crate::profile::Profile| {
        let mut w = World::wild(path.region(), None);
        w.adv.lore = Lore::of(p);
        w.apply_facts();
        w.enemies.clear();
        w
    };
    let center = |(x, y): (i32, i32)| crate::map::cell_center(x as usize, y as usize);
    let blocked = |w: &World, c: (i32, i32)| -> bool {
        let q = center(c);
        match NewPath::of(w.adv.region) {
            Some(NewPath::Hill) => w.room.grass.as_ref().is_some_and(|g| g.at(q)),
            Some(NewPath::Canopy) => w.room.over_air(q),
            _ => w.room.is_solid(q, 4.0),
        }
    };
    let before = profile_done_before("bridge");
    let mut after = profile_done_before("home");
    for path in NEW_PATHS {
        let w = at(path, &before);
        assert!(w.new_path_here().is_none(), "{path:?}: 건너기 전엔 없다");
        // 언덕 풀길만 양 끝이 풀밭 밖의 맨땅까지 — 나머지는 다 원래 막는 칸.
        let shut = path.cells().iter().filter(|c| blocked(&w, **c)).count();
        assert!(
            shut * 10 >= path.cells().len() * 9,
            "{path:?}: 그 자리는 원래 막는 칸(큰 풀·허공·깊은 물·도랑) — {shut}/{}",
            path.cells().len()
        );
        let mut w = at(path, &after);
        assert_eq!(w.new_path_here(), Some(path));
        for c in path.cells() {
            assert!(!blocked(&w, c), "{path:?}: {c:?}가 트였다");
        }
        w.player.pos = center(path.cells()[0]);
        w.errand_tick();
        w.errand_tick();
        let told = AdvEvent::NewPath(path.index() as u8);
        assert_eq!(
            w.adv.events.iter().filter(|e| **e == told).count(),
            1,
            "{path:?}: 처음 밟으면 한 번"
        );
        assert!(walk_new_path(&mut after, path.index()));
        assert!(
            !walk_new_path(&mut after, path.index()),
            "두 번 적지 않는다"
        );
        let mut w = at(path, &after);
        w.player.pos = center(path.cells()[0]);
        w.errand_tick();
        assert!(
            !w.adv.events.contains(&told),
            "{path:?}: 걸어 본 길은 다시 알리지 않는다"
        );
    }
    assert_eq!(
        crate::errands::rewalk_bits(&after),
        crate::errands::REWALK_ALL
    );
}

/// 밧줄 다리의 난간(QA 0465): 한 칸 너비 다리(다시 걷기의 새 다리 · 옛 세로 다리) 위에서 옆으로·비스듬히 걸어도
/// 허공으로 나가지 않는다. 배를 탄 채 나루의 징검돌 위를 지나는 것은 밟은 것이 아니다.
#[test]
fn qa_bridges_hold_and_boats_do_not_walk_the_stones() {
    use crate::adventure::AdvEvent;
    use crate::errands::NewPath;
    use crate::input::Actions;
    use crate::lore::Lore;
    use crate::map::cell_center;
    let after = profile_done_before("home");
    let at = |path: NewPath| {
        let mut w = World::wild(path.region(), None);
        w.adv.lore = Lore::of(&after);
        w.apply_facts();
        w.enemies.clear();
        w
    };
    for (cell, dir) in [
        ((70, 17), vec2(1.0, 1.0)),
        ((70, 16), vec2(-1.0, 0.0)),
        ((70, 18), vec2(1.0, 0.0)),
        ((9, 16), vec2(1.0, -1.0)),
        ((9, 17), vec2(-1.0, 0.0)),
    ] {
        let mut w = at(NewPath::Canopy);
        let start = cell_center(cell.0, cell.1);
        w.player.pos = start;
        w.player.prev_pos = start;
        let go = Actions {
            move_dir: dir.normalize(),
            ..Default::default()
        };
        for _ in 0..(1.2 / t::TICK_DT) as usize {
            w.tick(&go);
            assert!(w.air_fall.is_none(), "{cell:?} {dir:?}: 다리에서 떨어졌다");
        }
        assert!(
            (w.player.pos.x - start.x).abs() <= 8.0 || dir.y.abs() > 0.0,
            "{cell:?}: 다리 칸 안에 남는다"
        );
    }
    // 하늘소가 옆에서 들이받아도(밀린 속도) 다리 위에 남는다.
    for (cell, side) in [((70, 16), 1.0), ((70, 19), -1.0), ((9, 15), 1.0)] {
        let mut w = at(NewPath::Canopy);
        let start = cell_center(cell.0, cell.1);
        w.player.pos = start;
        w.player.prev_pos = start;
        w.player.vel = vec2(side * t::LONGHORN_SHOVE, 0.0);
        for _ in 0..(1.0 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
            assert!(w.air_fall.is_none(), "{cell:?}: 밀려 떨어졌다");
        }
    }
    // 바람 너머의 줄엔 난간이 없다(바람에 밀려 떨어지는 놀이 — `ridge_rope_drops_you_in_the_gust_and_carries_you_in_the_lull`이 본다).
    let w = World::wild(crate::wild::CLIMB, Some('2'));
    assert!(w.room.bridge_rails().is_empty());
    // 나루의 징검돌: 배 위에선 알리지 않는다.
    let mut w = at(NewPath::Water);
    w.player.pos = cell_center(
        NewPath::Water.cells()[2].0 as usize,
        NewPath::Water.cells()[2].1 as usize,
    );
    w.aboard = true;
    w.errand_tick();
    w.errand_tick();
    let told = AdvEvent::NewPath(NewPath::Water.index() as u8);
    assert!(
        !w.adv.events.contains(&told),
        "배를 탄 채로는 밟은 게 아니다"
    );
    w.aboard = false;
    w.errand_tick();
    assert!(w.adv.events.contains(&told), "내려서 밟으면 알린다");
}

/// 돌담 굴 뜰의 사마귀는 매복 사냥꾼(QA 0463): 잠든 채 덩굴 길의 서쪽 가장자리로 내려와 어귀에 서면 깨지 않고 들어갈 수
/// 있다(0461의 "몰래 지나가기") — 곁으로 바짝 붙으면 깬다.
#[test]
fn the_yard_mantis_sleeps_through_a_careful_approach() {
    use crate::enemy::Kind;
    let at = |p: Vec2| {
        let mut w = World::wild(crate::wild::GARDEN, Some('u'));
        w.enemies
            .retain(|e| e.kind == Kind::Mantis && e.pos.y > 27.0 * 16.0 && e.pos.x > 70.0 * 16.0);
        assert_eq!(w.enemies.len(), 1, "뜰의 사마귀 하나");
        w.player.pos = p;
        w.player.prev_pos = p;
        for _ in 0..60 {
            w.tick(&crate::input::Actions::default());
        }
        w
    };
    let mouth = World::wild(crate::wild::GARDEN, Some('u'))
        .cave_mouth()
        .expect("어귀");
    // 덩굴 길 서쪽 가장자리(열 73) 줄 27 → 어귀 위.
    for p in [crate::map::cell_center(73, 27), mouth + vec2(0.0, -10.0)] {
        assert!(at(p).enemies[0].asleep, "{p}: 잠든 채");
    }
    assert!(at(mouth).cave_near(), "어귀에서 굴로 들 수 있다");
    let near = at(crate::map::cell_center(75, 27));
    assert!(!near.enemies[0].asleep, "곁으로 붙으면 깬다");
}

/// 여행자 셋의 짐(0470): 여행자를 풀기 전엔 없고, 줄 한가운데의 짐은 닿으면 풀어 들며(처음 하나만 알린다), 그 짐의 주인
/// 곁에서만 돌려줄 수 있다. 돌려준 것은 다시 걸리지 않고, 들기만 하고 떠난 것은 줄에 다시 걸려 있다.
#[test]
fn packs_come_off_the_ropes_and_go_back_to_their_owners() {
    use crate::adventure::{AdvEvent, Interact};
    use crate::errands::{return_pack, PACKS_ALL, PACK_COUNT};
    use crate::lore::Lore;
    let at = |p: &crate::profile::Profile| {
        let mut w = World::wild(crate::wild::CLIMB, Some('2'));
        w.adv.lore = Lore::of(p);
        w.enemies.clear();
        w
    };
    let before = at(&profile_done_before("caught"));
    assert!(before.lost_packs().is_empty() && before.travelers_here().is_none());
    let mut p = profile_done_before("gather");
    let mut w = at(&p);
    let packs = w.lost_packs();
    let seats = w.travelers_here().expect("앉아 쉬는 여행자 셋");
    assert_eq!(packs.len(), PACK_COUNT);
    for (_, q) in &packs {
        assert!(w.room.over_bridge(*q), "짐은 줄 위에");
        assert!(
            w.rope_seeds().iter().all(|(s, _)| s.distance(*q) > 24.0),
            "씨앗과 떨어져 있다"
        );
    }
    for q in seats {
        assert!(!w.room.is_solid(q, 4.0), "여행자 곁은 디딜 땅");
    }
    // 빈손으로 곁에 서면 아무 일도 없다.
    w.player.pos = seats[0];
    assert_eq!(w.pack_owner_near(), None);
    // 위 줄부터 거꾸로 셋을 다 든다 — 알림은 처음 하나.
    for (_, q) in packs.iter().rev() {
        w.player.pos = *q;
        w.errand_tick();
        w.errand_tick();
    }
    assert_eq!(w.packs_held, PACKS_ALL);
    let told = |w: &World| {
        w.adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::PackTaken)
            .count()
    };
    assert_eq!(told(&w), 1, "포포의 한마디는 처음에만");
    assert!(w.lost_packs().is_empty());
    // 들고만 떠나면 기록에는 없다: 새로 지은 월드엔 셋이 다시 걸려 있다.
    assert_eq!(at(&p).lost_packs().len(), PACK_COUNT);
    for (i, q) in seats.into_iter().enumerate() {
        w.player.pos = q;
        assert_eq!(w.interactable(), Some(Interact::Pack(i)), "주인 {i}");
        assert!(w.interact_anchor().is_some(), "건네기 말풍선 자리");
        assert!(w.give_pack(i) && !w.give_pack(i), "한 번만");
        assert!(return_pack(&mut p, i) && !return_pack(&mut p, i));
        w.adv.lore = Lore::of(&p);
        assert!(w.lost_packs().is_empty(), "돌려준 것은 다시 안 걸린다");
        assert_eq!(at(&p).lost_packs().len(), PACK_COUNT - 1 - i);
    }
    assert_eq!(w.packs_held, 0);
    assert_eq!(crate::atlas::Lore::of(&p).packs, PACKS_ALL);
}

/// 장소를 바꾸는 한가운데에서 난 일이 장면을 틀어도 화면은 밝아진다(0473, E-1b 검은 화면): 월드는 멈춰 있고 밝아짐만 흐른다.
/// 바꾸기 전의 어두워짐은 장면이 대신 흘리지 않는다.
#[test]
fn a_scene_opened_mid_transition_still_gets_light() {
    use crate::adventure::{AdvEvent, Transition};
    let mut w = World::wild(crate::wild::TRAILHEAD, Some('1'));
    w.adv.left_village = Some(crate::village::State::default());
    w.adv.way = Some(crate::wild::ROOT_DOOR_WAY);
    w.adv.way.as_mut().unwrap().to = crate::wild::Spot::Village;
    w.start_fade(Transition::Way);
    assert!(!w.settle_fade(1.0) && !w.arriving(), "바꾸기 전");
    assert_eq!(w.adv.region, Some(crate::wild::TRAILHEAD));
    while !w.adv.events.contains(&AdvEvent::OutingHome) {
        w.tick(&Actions::default());
    }
    assert!(
        w.fade_alpha() > 0.8 && w.arriving(),
        "가장 어두울 때 알린다"
    );
    let time = w.time;
    let mut secs = 0.0;
    while w.settle_fade(1.0 / 60.0) {
        secs += 1.0 / 60.0;
        assert!(secs < 2.0);
    }
    assert_eq!(w.fade_alpha(), 0.0);
    assert!(!w.arriving());
    assert_eq!(w.time, time, "월드는 멈춘 채");
}

/// 조청 할배의 배웅(0472): 마을에서 길머리로 나서면 매듭을 매는 한 줄, 들판에서 돌아오면 푸는 한 줄. 배웅 전엔 둘 다 없다.
#[test]
fn a_knot_is_tied_when_leaving_and_untied_when_back() {
    use crate::lore::Lore;
    use crate::wild::{Spot, Way, TRAILHEAD, VERGE};
    let mut p = profile_done_before("lift");
    let line = |p: &crate::profile::Profile, from: Option<usize>, arrive: char| {
        let mut w = match from {
            Some(r) => World::wild(r, Some('1')),
            None => World::field(),
        };
        w.adv.lore = Lore::of(p);
        w.adv.way = Some(Way {
            mark: '<',
            to: Spot::Region(TRAILHEAD),
            arrive: Some(arrive),
        });
        w.take_way();
        assert_eq!(w.adv.region, Some(TRAILHEAD));
        w.juice.toast.map(|t| crate::i18n::tr(t.0))
    };
    assert_eq!(line(&p, None, '1'), None);
    assert_eq!(line(&p, Some(VERGE), '2'), None);
    p.set_count(crate::road_lamps::ALL[crate::road_lamps::JOCHEONG].key, 2);
    let s = crate::i18n::s();
    assert_eq!(line(&p, None, '1'), Some(s.toast_knot_tied));
    assert_eq!(line(&p, Some(VERGE), '2'), Some(s.toast_knot_untied));
}

/// 배운 손(0471)의 자리: 둑 밑, 동행 없이 `who`의 손을 끼고 손 칸 가득. 적은 `foes`(플레이어에서 잰 자리, 체력 20).
fn with_hand(who: Who, foes: &[Vec2]) -> World {
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    w.no_damage = true;
    w.player.facing = vec2(1.0, 0.0);
    for &f in foes {
        let mut e = Enemy::new(Kind::FieldMouse, w.player.pos + f);
        e.knotted = true;
        e.hp = 20;
        e.max_hp = 20;
        w.enemies.push(e);
    }
    w.learned_hand = Some(who);
    w.hand.fill = 1.0;
    w.player.sp = t::SP_MAX;
    w.snap_cam();
    w
}

fn special() -> Actions {
    Actions {
        special: true,
        ..Default::default()
    }
}

/// 배운 손: 특기를 누르면 평소 필살기 대신 그 이웃이 뛰어와 제 몫을 한 번 하고 돌아간다 — 한 적에 피해 1 한 번,
/// "함께 친" 셈에는 넣지 않고, 동행으로 남지도 않는다.
#[test]
fn a_learned_hand_comes_does_its_part_once_and_leaves() {
    let foes = [vec2(34.0, 0.0), vec2(-90.0, 0.0)];
    for who in [Who::Momo, Who::Kongi, Who::Susu, Who::Doto] {
        let mut w = with_hand(who, &foes);
        w.tick(&special());
        assert_eq!(w.hand.fill, 0.0, "{who:?}");
        assert!(w.player.sp_full(), "{who:?}: 평소 필살기는 나가지 않았다");
        assert!(w.helper.is_some_and(|h| h.c.who == who));
        // 뛰어오는 동안 한 번 더 눌러도 평소 필살기로 새지 않는다.
        w.tick(&special());
        assert!(w.player.sp_full(), "{who:?}: 겹친 누름");
        let mut ticks = 0;
        while w.helper.is_some() {
            w.tick(&Actions::default());
            ticks += 1;
            assert!(ticks < 60 * 5, "{who:?}: 돌아가지 않는다");
        }
        assert_eq!(20 - w.enemies[0].hp, t::HELP_DMG, "{who:?}: 앞의 적");
        assert_eq!(w.enemies[1].hp, 20, "{who:?}: 등 뒤 먼 적");
        assert_eq!(w.stats.together, 0, "{who:?}: 함께 친 것이 아니다");
        assert!(w.companion.is_none());
        // 두 번째 부름도 같은 적을 맞힌다(타 번호가 새것).
        w.enemies[0].pos = w.player.pos + foes[0];
        w.enemies[0].prev_pos = w.enemies[0].pos;
        w.hand.fill = 1.0;
        let hp = w.enemies[0].hp;
        w.tick(&special());
        // 깨어난 적이 다가와 조각의 안쪽에 들지 않게 자리를 붙들어 둔다.
        while w.helper.is_some() && w.enemies[0].hp == hp {
            w.enemies[0].pos = w.player.pos + foes[0];
            w.tick(&Actions::default());
        }
        assert!(w.enemies[0].hp < hp, "{who:?}: 두 번째 부름");
    }
}

/// 배운 손이 나오지 않는 때: 끼지 않았거나 덜 찼으면 평소 필살기, 그 이웃이 이미 동행이면 부를 것이 없고, 다른 동행 곁이면
/// 함께 치기가 먼저, 떠내려가는 배엔 뛰어들지 못한다. 줄에 묶였고 필살기가 찼으면 필살기가 먼저 끊는다.
#[test]
fn a_learned_hand_yields_to_the_companion_and_the_cut() {
    use crate::wild::Companion;
    // 안 꼈다 · 덜 찼다 → 평소 필살기.
    for (hand, fill) in [(None, 1.0), (Some(Who::Momo), 0.9)] {
        let mut w = with_hand(Who::Momo, &[]);
        w.learned_hand = hand;
        w.hand.fill = fill;
        w.tick(&special());
        w.tick(&Actions::default());
        assert!(w.helper.is_none() && !w.player.sp_full());
    }
    // 동행이 그 이웃이다.
    let mut w = with_hand(Who::Momo, &[]);
    let post = Companion::post(w.player.pos, vec2(1.0, 0.0));
    w.companion = Some(Companion::new(Who::Momo, post + vec2(-60.0, 0.0)));
    assert!(w.callable().is_none());
    assert!(w.hand_gauge_visible());
    assert_eq!(w.hand_face(), None, "먼 동행이 온다고 표시하지 않는다");
    assert_eq!(w.companion_hand_marker(), Some(false));
    // 다른 동행 곁이면 함께 치기, 멀면 낀 이웃 — HUD의 얼굴도 그대로.
    w.companion = Some(Companion::new(Who::Susu, post));
    assert_eq!(w.hand_face(), Some(Who::Susu));
    w.companion.as_mut().unwrap().pos = w.player.pos + vec2(-90.0, 0.0);
    assert_eq!(w.hand_face(), Some(Who::Momo));
    w.companion.as_mut().unwrap().pos = post;
    w.tick(&special());
    assert!(w.helper.is_none() && w.companion.unwrap().pull.is_some());
    // 움직이는 싸움터에는 배운 손이 못 온다 — 표시도 없고 필살기 입력도 가로채지 않는다.
    for region in [crate::wild::DRIFT, crate::wild::LIFT] {
        let mut w = World::wild(region, None);
        w.learned_hand = Some(Who::Momo);
        w.hand.fill = 1.0;
        w.companion = None;
        assert_eq!(w.hand_face(), None);
        assert!(w.together_press(&special()).is_none() && w.hand.full());
    }
    // 묶였다: 가까운 동행보다도 필살기가 먼저 줄을 끊는다.
    for beside in [false, true] {
        let mut w = with_hand(Who::Momo, &[]);
        if beside {
            let post = Companion::post(w.player.pos, vec2(1.0, 0.0));
            w.companion = Some(Companion::new(Who::Susu, post));
        }
        w.player.bound = 1.0;
        assert_eq!(w.hand_face(), None);
        assert_eq!(w.companion_hand_marker(), None);
        w.tick(&special());
        w.tick(&Actions::default());
        assert!(w.helper.is_none() && w.player.bound <= 0.0 && w.hand.full());
        assert!(w.companion.is_none_or(|c| c.pull.is_none()));
    }
}

/// 동행 없이 배운 손만 꼈으면 손 칸은 맞히고 받아칠 때만, 동행이 있을 때보다 느리게 찬다.
#[test]
fn the_hand_fills_slower_alone_and_never_by_waiting() {
    let mut w = with_hand(Who::Momo, &[]);
    w.hand.fill = 0.0;
    for _ in 0..120 {
        w.tick(&Actions::default());
    }
    assert_eq!(w.hand.fill, 0.0, "가만히 있으면 안 찬다");
    w.together_on_hit(w.player.pos, true);
    let alone = (t::HAND_HIT + t::HAND_BEAT) * t::HAND_ALONE;
    assert!((w.hand.fill - alone).abs() < 1e-5);
    w.together_on_parry();
    assert!((w.hand.fill - alone - t::HAND_PARRY * t::HAND_ALONE).abs() < 1e-5);
    w.hand.fill = 0.0;
    w.learned_hand = None;
    w.together_on_hit(w.player.pos, true);
    w.together_on_parry();
    assert_eq!(w.hand.fill, 0.0, "아무 손도 없으면 칸이 없다");
}

/// 이 지도에 서 있던 이웃을 부르면 그 자리에서 오고, 그동안 제자리는 빈다(둘로 보이지 않는다).
#[test]
fn a_neighbor_standing_here_comes_from_their_place() {
    use crate::lore::{Folk, Lore};
    let mut p = crate::profile::Profile::default();
    p.set(crate::profile::key::C2_OPEN);
    let found = (0..crate::wild::REGIONS.len()).find_map(|r| {
        let mut w = World::wild(r, None);
        for id in ["tracks", "herd", "stork", "mark", "dry", "jam", "ferry"] {
            if let Some(v) = crate::ventures::get(id) {
                crate::ventures::start(&mut p, v);
                crate::ventures::finish(&mut p, v);
            }
        }
        w.adv.lore = Lore::of(&p);
        let k = [(Folk::Kongi, Who::Kongi), (Folk::Momo, Who::Momo)];
        let hit = w
            .folk_here()
            .into_iter()
            .find_map(|(f, q)| k.iter().find(|(g, _)| *g == f).map(|(g, h)| (*g, *h, q)));
        hit.map(|x| (w, x))
    });
    let (mut w, (folk, who, q)) = found.expect("서 있는 이웃");
    w.enemies.clear();
    w.no_damage = true;
    w.companion = None;
    w.player.pos = q + vec2(24.0, 0.0);
    w.player.prev_pos = w.player.pos;
    w.learned_hand = Some(who);
    w.hand.fill = 1.0;
    w.snap_cam();
    w.tick(&special());
    let h = w.helper.expect("불렀다");
    assert!(h.stood && h.home == q);
    assert!(w.folk_here().iter().all(|(f, _)| *f != folk), "둘이 되었다");
    for _ in 0..60 * 3 {
        w.tick(&Actions::default());
    }
    assert!(w.helper.is_none());
    assert!(w.folk_here().iter().any(|(f, _)| *f == folk));
}

/// 2장 주인의 꿈(0478): 저마다 제 싸움터에 그 주인만 서고, 1초 뒤 깨고, 디딜 땅에서 시작한다. 실 안에 싸움에 쓰는 것(가림막)이
/// 다 있고, 사람·읽을 것·길목·버튼은 없다. 주인이 물러나면 이긴 것이 된다.
#[test]
fn dream_keepers_wake_in_their_own_yards_and_yield() {
    use crate::input::Actions;
    for k in &crate::dream::KEEPERS {
        let mut w = World::dream_keeper(k);
        let v = k.venture;
        assert!(w.dream && !w.dream_won(), "{v}");
        assert!(w.enemies.iter().all(|e| e.is_boss()), "{v}: 주인만");
        assert_eq!(w.enemies.len(), if v == "magpie" { 2 } else { 1 }, "{v}");
        let p = w.player.pos;
        assert!(!w.room.is_solid(p, w.player.radius()), "{v}: 디딜 땅");
        assert!(!w.room.over_air(p), "{v}: 허공이 아니다");
        let near = w.enemies[0].pos.distance(p);
        assert!((30.0..140.0).contains(&near), "{v}: 주인 앞 {near}");
        assert!(w.folk_here().is_empty() && w.reads_here().is_empty() && w.camps().is_empty());
        w.no_damage = true;
        for _ in 0..(0.8 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
        assert!(w.enemies.iter().all(|e| e.asleep), "{v}: 아직 잔다");
        for _ in 0..(0.5 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
        assert!(w.enemies.iter().any(|e| !e.asleep), "{v}: 깼다");
        assert!(w.interactable().is_none());
        // 실: 밀려나도 그 안에.
        if let Some(b) = w.dream_pen {
            w.player.pos = vec2(b.x - 40.0, b.y + 30.0);
            w.tick(&Actions::default());
            assert!(b.contains(w.player.pos), "{v}: 실 안");
            assert!(w.enemies.iter().all(|e| !e.asleep), "{v}: 떠난 게 아니다");
            if let (Some(g), Some(vs)) = (w.grove.as_ref(), w.vines.as_ref()) {
                for s in &vs.screens {
                    if g.spots.iter().any(|sp| s.shades(sp.cell)) {
                        assert!(b.contains(s.at + vec2(0.0, 16.0)), "가림막 {:?}", s.at);
                    }
                }
            }
        }
        if v == "warden" {
            // 할배는 받아서 걸기까지 해야 끝난다 — 그 끝은 `warden_rope_caught_…`가 본다.
            w.adv
                .facts
                .push((k.region, crate::ventures::Fact::KeeperCalm));
        } else {
            for e in &mut w.enemies {
                e.hp = 0;
                e.spent = true;
            }
            // 어치는 가지로 날아 앉은 뒤에 끝난다.
            for _ in 0..(6.0 / t::TICK_DT) as usize {
                w.tick(&Actions::default());
            }
        }
        assert!(w.dream_won(), "{v}: 이겼다");
    }
}

/// 바람 고개의 말뚝(QA, 0488): 서 있는 것이라 정렬 그리기에 들어가고(`pass_posts`) 밑동은 막는다 — 말뚝을 뚫고 지나가지 못한다.
/// 줄을 걸 거리(`WARDEN_POST_R`)와 곁에 선 이의 자리는 막힌 네모 밖이다. 다시 지은 벽(`wild_walls`)에도 같은 네모가 남는다.
#[test]
fn the_pass_posts_stand_and_block() {
    let mut w = World::wild(crate::wild::PASS, Some('1'));
    let posts = w.pass_posts();
    assert_eq!(posts.len(), crate::lore::POST_MARKS.len());
    assert!(posts.iter().all(|(_, tied)| !tied), "처음엔 빈 말뚝");
    for round in 0..2 {
        for (c, _) in &posts {
            let b = World::post_block(*c);
            assert!(w.room.blocked_by(b), "{round}: 말뚝 밑동이 막는다");
            assert!(
                c.distance(b.center()) < crate::tuning::WARDEN_POST_R - 8.0,
                "줄을 걸 거리 안"
            );
            for who in [
                crate::lore::Folk::Mari,
                crate::lore::Folk::Mori,
                crate::lore::Folk::Susu,
            ] {
                assert!(
                    !b.contains(*c + super::beyond::post_side(who)),
                    "곁에 선 이는 막힌 자리 밖"
                );
            }
        }
        w.wild_walls();
    }
    // 위에서 아래로 말뚝을 지나 걸어도 밑동을 넘지 못한다.
    let c = posts[0].0;
    w.player.pos = c + vec2(0.0, -12.0);
    w.player.prev_pos = w.player.pos;
    let down = Actions {
        move_dir: vec2(0.0, 1.0),
        ..Default::default()
    };
    for _ in 0..60 {
        w.tick(&down);
    }
    let p = w.player.pos;
    assert!(
        (p.x - c.x).abs() > 3.0 || p.y < c.y + 1.0,
        "말뚝을 뚫고 지나갔다: {p:?} (말뚝 {c:?})"
    );
    // 오르막에는 말뚝이 없다.
    assert!(World::wild(crate::wild::CLIMB, None)
        .pass_posts()
        .is_empty());
}

/// 0498: 짐을 지킨 뒤 밧줄 장면(W-4b) 도중에 닫고 이어 하면(또는 떠내려가는 배에서 쓰러져 나루에서 깨면) 선착 끝에서
/// 배에 오른다 — 그 자리에 배 그림이 있어야 한다. 전엔 첫 토막부터 선착의 배를 그리지 않아 빈 물에 "배에 오르기"만 떴다.
#[test]
fn the_dock_shows_the_boat_while_it_offers_boarding() {
    use crate::lore::Lore;
    use crate::ventures;
    let mut p = crate::profile::Profile::default();
    for id in ["dry", "jam"] {
        ventures::start(&mut p, ventures::get(id).unwrap());
    }
    ventures::finish(&mut p, ventures::get("jam").unwrap());
    assert!(crate::lore::record_ferry_night(&mut p));
    assert!(crate::lore::record_ferry_part(&mut p, 1));
    // 이어하기: 나루의 야영 자리에서 다시 선다.
    let mut w = World::wild(crate::wild::WATERWOOD, None);
    w.adv.lore = Lore::of(&p);
    let camp = World::wild(crate::wild::FERRY, None).camps()[0] + vec2(0.0, 18.0);
    w.resume_outing(crate::wild::FERRY, camp, crate::village::State::default());
    assert_eq!(w.adv.region, Some(crate::wild::FERRY));
    assert_eq!(w.adv.lore.ferry_part(), 1, "기록은 건너와도 그대로");
    let pier = w.errand_marks(crate::wild::BOAT_MARK)[0];
    w.player.pos = pier + vec2(-6.0, 0.0);
    assert_eq!(w.boat_near(), Some(pier), "선착 끝에서 배에 오른다");
    assert!(
        !crate::lore::boat_on_isle(w.adv.region, &w.adv.lore) && !w.boat_isle && w.pilot.is_none(),
        "그 배는 선착 끝에 그려진다(`render/wild.rs`의 나룻배 갈래)"
    );
    w.take_boat();
    assert_eq!(
        w.adv.way.map(|y| y.to),
        Some(crate::wild::Spot::Region(crate::wild::DRIFT)),
        "떠내려가는 배로"
    );
    // 버튼이 떠내려가는 배로 태우는 동안은 언제나 선착에 배가 있다(기록의 어느 토막이든).
    for part in 0..=3 {
        let mut q = crate::profile::Profile::default();
        for id in ["dry", "jam"] {
            ventures::start(&mut q, ventures::get(id).unwrap());
        }
        ventures::finish(&mut q, ventures::get("jam").unwrap());
        crate::lore::record_ferry_night(&mut q);
        for k in 1..=part {
            crate::lore::record_ferry_part(&mut q, k);
        }
        let l = Lore::of(&q);
        let ferry = Some(crate::wild::FERRY);
        if matches!(crate::lore::boat_trip(ferry, &l), Some((r, _)) if r == crate::wild::DRIFT) {
            assert!(!crate::lore::boat_on_isle(ferry, &l), "토막 {part}");
        }
    }
}

/// 0498: 들어서거나 쓰러져 다시 설 때 포포·동행은 설 수 있는 곁에 선다 — 좁은 길목에서 덤불·벽·깊은 물 속에 서지 않는다.
/// 지역마다 내려서는 자리(숫자 글자·시작 자리)와 야영 자리 전부(114자리)를 돈다. 전엔 늘 서쪽 뒤(-24, 4)·동쪽 앞(16, 4)이라
/// 여덟 자리에서 막힌 칸에 섰고, 씨앗 굴 `2`·도랑 `6`·물가 숲 `8`에서는 따라오는 걸음으로도 못 나왔다.
#[test]
fn followers_arrive_beside_the_walker_on_open_ground() {
    use crate::wild::REGIONS;
    let open = |w: &World, q: Vec2| !w.room.is_solid(q, 4.0) && !w.room.over_air(q);
    let check = |w: &World, at: Vec2, what: &str| {
        let n = w.npc.as_ref().expect("포포").pos;
        assert!(open(w, n), "{what}: 포포가 막힌 칸에 섰다 {n:?}");
        assert!(n.distance(at) <= 26.0, "{what}: 포포는 곁에 {n:?}");
        assert!(w.room.clear_line(at, n), "{what}: 포포와 사이가 막혔다");
        if let Some(c) = w.companion.as_ref() {
            assert!(open(w, c.pos), "{what}: 동행이 막힌 칸에 섰다 {:?}", c.pos);
            assert!(c.pos.distance(at) <= 26.0, "{what}: 동행은 곁에");
            assert!(
                c.pos == at || c.pos.distance(n) >= crate::tuning::ARRIVE_APART,
                "{what}: 포포와 겹쳤다"
            );
        }
    };
    let mut spots = 0;
    for region in 0..REGIONS.len() {
        let p = crate::map::parse(REGIONS[region].rows);
        let mut at: Vec<(String, Vec2)> = p
            .marks
            .iter()
            .filter(|(m, _)| m.is_ascii_digit())
            .map(|(m, q)| (m.to_string(), *q))
            .collect();
        at.push(("시작".into(), p.start));
        let w0 = World::wild(region, None);
        for (i, c) in w0.camps().iter().enumerate() {
            at.push((format!("야영 {i}"), *c + vec2(0.0, 18.0)));
        }
        for (name, at) in at {
            spots += 1;
            // 글자가 없는 지도의 기본 시작 자리처럼 설 수 없는 자리는 다시 서는 자리가 아니다.
            if !open(&w0, at) {
                continue;
            }
            let what = format!("지역 {region} {name}");
            // 쓰러져 다시 선다(이어하기도 이 길 — `resume_outing`).
            let mut w = World::wild(region, None);
            w.companion = Some(crate::wild::Companion::new(Who::Kongi, at));
            w.player.pos = at;
            w.adv.save_pos = at;
            w.wild_respawn();
            check(&w, at, &format!("{what} 다시 서기"));
            // 그 글자에서 시작한다(지을 때).
            if let Some(m) = name.chars().next().filter(char::is_ascii_digit) {
                let w = World::wild(region, Some(m));
                check(&w, w.player.pos, &format!("{what} 들어서기"));
            }
        }
    }
    assert!(spots > 100, "자리를 다 돌았다({spots})");
    // 길목으로 건너와도: 지역 사이 길마다, 동행과 함께.
    for from in 0..REGIONS.len() {
        for way in REGIONS[from].ways {
            let crate::wild::Spot::Region(to) = way.to else {
                continue;
            };
            let mut w = World::wild(from, None);
            w.companion = Some(crate::wild::Companion::new(Who::Kongi, w.player.pos));
            w.companion_lore = false;
            w.adv.way = Some(*way);
            w.take_way();
            if w.adv.region != Some(to) || !open(&w, w.player.pos) {
                continue;
            }
            check(&w, w.player.pos, &format!("지역 {from} → {to} 건너오기"));
        }
    }
}

/// 0498: 곁이 다 막힌 외길에서는 플레이어 자리에 겹쳐 선다(걸으면 따라 나온다) — 벽 속보다 낫다.
#[test]
fn followers_fall_back_to_the_walkers_spot_when_boxed_in() {
    let mut w = World::wild(crate::wild::HILL, None);
    let at = w.player.pos;
    // 플레이어 둘레를 막는 네모로 둘러싼다(한 칸만 남기고).
    let mut walls = Vec::new();
    for (dx, dy) in [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ] {
        walls.push(Rect::new(
            at.x - 8.0 + dx as f32 * 16.0,
            at.y - 8.0 + dy as f32 * 16.0,
            16.0,
            16.0,
        ));
    }
    w.room.set_blockers(walls);
    assert!(!w.room.is_solid(at, 4.0), "선 자리는 비었다");
    assert!(
        w.room.is_solid(at + vec2(-24.0, 4.0), 4.0),
        "서쪽 뒤는 막혔다"
    );
    assert_eq!(w.arrive_beside(at, vec2(-24.0, 4.0), None), at, "포포");
    assert_eq!(w.companion_arrive_at(at, Some(at)), at, "동행");
}
