//! 타격과 맞기(0307 R46): `resolve_strike`(손·탄이 같은 길), 쓰러짐·떨굼, 플레이어가 맞는 `hit_player`.

use super::*;

/// 깍정이 투구가 울리는 고리(0463) — 깍정이의 밤색.
const CUP_RING: Color = Color::new(0.80, 0.60, 0.36, 1.0);
/// 말벌 침이 등을 친 자리의 노란 불똥(0458) — 말벌의 노랑.
const STING_SPARK: Color = Color::new(1.0, 0.86, 0.30, 1.0);

/// 맞혔을 때의 손맛(0168): 멈춤·흔들림, 맞힌 쪽으로 카메라 킥(박자·딱 맞춤이면 조금 더), 강공격은 번쩍.
pub(super) fn strike_feel(feel: &mut Feel, player: &Player, s: &Strike, dir: Vec2) {
    feel.add_hitstop(s.hitstop);
    feel.add_trauma(s.shake);
    let beat = if player.on_beat { t::KICK_BONUS } else { 0.0 };
    let kick = match s.kind {
        crate::combat::StrikeKind::Heavy => {
            crate::lab::tun(crate::lab::K::KICK_HEAVY)
                + if matches!(player.state, player::State::Heavy { perfect: true, .. }) {
                    t::KICK_BONUS
                } else {
                    0.0
                }
        }
        crate::combat::StrikeKind::Claw(_) if s.finisher => {
            crate::lab::tun(crate::lab::K::KICK_FINISHER) + beat
        }
        crate::combat::StrikeKind::Claw(_) => crate::lab::tun(crate::lab::K::KICK_LIGHT) + beat,
        crate::combat::StrikeKind::Emerge => crate::lab::tun(crate::lab::K::KICK_FINISHER),
        _ => 0.0,
    };
    if kick > 0.0 {
        feel.add_kick(dir, kick);
    }
    if s.kind == crate::combat::StrikeKind::Heavy {
        feel.flash = feel.flash.max(t::HEAVY_HIT_FLASH);
    }
}

/// 적이 쓰러졌다(0169 R1): 수·떨어뜨릴 자리·소리·고리·터짐·실 풀림·흔들림을 한 곳에서. 어떤 원인(공격·독·돌·덤불·벽 쿵·
/// 되돌린 투사체)이든 같은 손맛이다. 자기 필드들을 따로 받는 건 `self.enemies`를 도는 중에 부르기 때문(빌림이 겹치지 않게).
/// `ring_color`는 고리 색(보통 그 적의 색, 독이면 초록).
pub(super) fn enemy_down(
    fx: &mut Vec<Fx>,
    audio: &mut sfx::Queue,
    feel: &mut Feel,
    kills: &mut u32,
    deaths: &mut Vec<(Vec2, Kind)>,
    e: &Enemy,
    ring_color: Color,
) {
    *kills += 1;
    deaths.push((e.pos, e.kind));
    audio.play(sfx::Id::EnemyDie);
    feel.add_trauma(crate::lab::tun(crate::lab::K::ENEMY_DIE_SHAKE));
    fx.push(ring(e.pos, e.radius(), e.radius() * 3.0, 0.25, ring_color));
    // 쓰러짐의 연기(0346): 발밑에서 위로 피어오른다 — 맞기(흰 고리)·센 타(충격)와 꼴이 다르다.
    let smoke = e.pos - vec2(0.0, 16.0 - e.radius() * 0.5);
    fx.push(sheet(
        smoke,
        crate::vfx::Vfx::Smoke,
        0,
        e.pos.x as i32 & 1 == 1,
    ));
    burst(fx, e.pos, 12, enemy_color(e.kind), 110.0);
    unravel(fx, e.pos, e.radius());
}

/// 벽 쿵의 연출(0168): `at`은 몸이 벽에 닿은 자리(벽 면), `n`은 벽의 바깥(벽에서 방 안쪽). 소리·멈춤·흔들림과 함께.
/// 닿은 자리(0395, 실기기 "벽에 튕겼을때의 이펙트도 좀 위치가 어색해"): 몸 가운데가 아니라 벽 면에서 터지고,
/// 불똥은 벽에서 바깥으로 튄다. 예전엔 고리가 몸 가운데, 불똥은 튕기는 속도 쪽(무거운 적은 속도가 0이라 늘 오른쪽).
pub(super) fn wall_slam_burst(juice: &mut super::Juice, dust: Color, at: Vec2, n: Vec2) {
    juice.audio.play(sfx::Id::WallHit);
    juice.feel.add_hitstop(t::WALL_SLAM_HITSTOP);
    juice.feel.add_trauma(t::WALL_SLAM_SHAKE);
    // 예전 센 타의 충격을 벽에서(0398, 0397의 흙·돌만을 바꿈): 흰 고리·파란 충격 그림(벽 바깥쪽으로)·흰 불똥·흙·돌 조각·먼지.
    juice.fx.push(ring(at, 3.0, 22.0, 0.2, WHITE));
    // 충격 그림은 화살이 오른쪽, 터지는 면(점 동그라미)이 가운데에서 `IMPACT_FRONT`px 앞이고 조각은 뒤로 튄다(0400,
    // 사장 "벽에 저 동그라미가 붙어서 표시되어야"): 벽을 향해 돌려 동그라미를 벽 면에, 조각은 벽 바깥으로.
    juice.fx.push(sheet(
        at + n * crate::vfx::IMPACT_FRONT,
        crate::vfx::Vfx::Impact,
        crate::vfx::quarter(-n),
        false,
    ));
    spray(&mut juice.fx, at, n, 8, WHITE, 200.0);
    chips(&mut juice.fx, at, n, 4, DIRT, 90.0);
    chips(&mut juice.fx, at, n, 2, ROCK, 80.0);
    puff(&mut juice.fx, at, 3, dust, 6.0, 0.4);
}

/// 쓰러뜨린 센 타의 벽 쿵(0401): 몸이 곧 벽에 박힐 넉백이면 벽까지 옮기고(지나온 길에 먼지) 거기서 벽 쿵.
/// 쓰러뜨리기(`enemy_down`)는 부르는 쪽이 — 옮긴 자리에서 연기가 오른다.
fn carry_to_wall(juice: &mut super::Juice, dust: Color, room: &crate::room::Room, e: &mut Enemy) {
    let Some((to, n)) = e.slam_ahead(room) else {
        return;
    };
    for k in 1..=2 {
        puff(
            &mut juice.fx,
            e.pos.lerp(to, k as f32 / 3.0),
            1,
            dust,
            3.0,
            0.3,
        );
    }
    e.pos = to;
    e.vel = Vec2::ZERO;
    wall_slam_burst(juice, dust, to - n * e.radius(), n);
}

impl World {
    /// 도토리 깍정이 투구(0463): 깍정이가 울려 둘레의 다른 적(이 타격에 안 맞은)을 바깥으로 밀고 잠깐 세운다 — 피해는 없다.
    /// 보스·나는 적은 빼고.
    pub(super) fn cup_ring(&mut self, at: Vec2, src: u32) {
        self.juice.fx.push(ring(at, 4.0, t::RING_R, 0.24, CUP_RING));
        self.juice
            .fx
            .push(ring(at, 2.0, t::RING_R * 0.6, 0.16, WHITE));
        for e in self.enemies.iter_mut().filter(|e| {
            e.alive
                && e.hittable()
                && !e.is_boss()
                && !e.flying()
                && e.last_hit_by != src
                && e.pos.distance(at) <= t::RING_R + e.radius()
        }) {
            let out = (e.pos - at).normalize_or(vec2(1.0, 0.0));
            e.hurt(0, out, t::RING_KNOCK, t::RING_STUN);
        }
    }

    /// 볼링(0267): 날려 보낸 적(`Enemy::launched`)이 빠르게 날다 다른 적에 닿으면 그 적을 친다. 맞은 적도 날아가
    /// 다음 적을 칠 수 있고(공은 `BOWL_KEEP`배로 느려진다), 벽에 박히면 벽 쿵. 타격 규칙은 적이 정한다(`Enemy::receive`).
    pub(super) fn bowl(&mut self, deaths: &mut Vec<(Vec2, Kind)>) {
        let n = self.enemies.len();
        for i in 0..n {
            let ball = &self.enemies[i];
            if !ball.alive || ball.launched <= 0.0 || ball.vel.length() < t::LAUNCH_MIN_SPEED {
                continue;
            }
            let (from, vel, r) = (ball.pos, ball.vel, ball.radius());
            let Some(j) = (0..n).find(|&j| {
                let b = &self.enemies[j];
                j != i
                    && b.alive
                    && b.hittable()
                    && b.bowl_cd <= 0.0
                    && (b.pos - from).length() <= r + b.radius() + 1.0
            }) else {
                continue;
            };
            self.bowl_id = self.bowl_id.wrapping_add(1);
            let at = self.enemies[j].pos;
            let dir = vel.normalize_or_zero();
            let s = Strike {
                id: 0x4000_0000 | (self.bowl_id & 0x3fff_ffff),
                kind: crate::combat::StrikeKind::Bowl,
                shape: crate::combat::Shape::Circle { center: at, r: 1.0 },
                damage: t::BOWL_DAMAGE + self.player.talents.bowl_bonus(),
                knockback: t::BOWL_KNOCK,
                stun: t::BOWL_STUN,
                hitstop: t::BOWL_HITSTOP,
                shake: 0.2,
                finisher: false,
                poison: 0.0,
                burr: 0.0,
                crush: false,
                src: 0,
            };
            // 공 쪽에서 날던 쪽으로 민다(옆으로 흩지 않게 날던 쪽을 섞는다).
            let origin = at - (dir * 2.0 + (at - from).normalize_or(dir)).normalize_or(dir) * 8.0;
            self.enemies[i].bowl_cd = t::BOWL_CD;
            self.enemies[i].vel *= t::BOWL_KEEP;
            let b = &mut self.enemies[j];
            b.bowl_cd = t::BOWL_CD;
            let mid = (from + at) * 0.5;
            match b.receive(&s, origin, dir) {
                enemy::Struck::Hit { .. } => {
                    self.stats.bowls += 1;
                    if b.alive && !b.is_boss() {
                        b.launched = t::LAUNCH_TIME * self.player.talents.launch_mul();
                    }
                    self.juice.audio.play(sfx::Id::Impact);
                    self.juice.feel.add_hitstop(t::BOWL_HITSTOP);
                    self.juice.feel.add_trauma(t::BOWL_SHAKE);
                    self.juice.fx.push(ring(mid, 3.0, 14.0, 0.18, WHITE));
                    spray(&mut self.juice.fx, mid, dir, 5, WHITE, 150.0);
                    if !b.alive {
                        carry_to_wall(&mut self.juice, self.biome.dust(), &self.room, b);
                        enemy_down(
                            &mut self.juice.fx,
                            &mut self.juice.audio,
                            &mut self.juice.feel,
                            &mut self.stats.kills,
                            deaths,
                            b,
                            WHITE,
                        );
                    }
                }
                enemy::Struck::Deflected => {
                    // 등딱지에 튕겼다: 공이 되튄다.
                    self.enemies[i].vel = -self.enemies[i].vel;
                    self.juice.audio.play(sfx::Id::Impact);
                }
                _ => {}
            }
        }
    }

    /// 적 틱 안에서 쓰러진 적(독·벽 쿵). 떨어뜨릴 것은 `deaths`에 모았다가 `settle_deaths`에서.
    pub(super) fn tick_deaths(&mut self, deaths: &mut Vec<(Vec2, Kind)>) {
        // 쓰러진 적(독·공격). 떨어뜨릴 것은 루프가 끝난 뒤에.
        for e in self.enemies.iter_mut().filter(|e| e.died_of_poison) {
            e.died_of_poison = false;
            enemy_down(
                &mut self.juice.fx,
                &mut self.juice.audio,
                &mut self.juice.feel,
                &mut self.stats.kills,
                deaths,
                e,
                POISON,
            );
        }
        // 벽 쿵(0168): 강공격에 날아가다 벽에 박힌 적.
        for e in self.enemies.iter_mut().filter(|e| e.slammed) {
            e.slammed = false;
            wall_slam_burst(
                &mut self.juice,
                self.biome.dust(),
                e.pos - e.slam_wall * e.radius(),
                e.slam_wall,
            );
            if !e.alive {
                enemy_down(
                    &mut self.juice.fx,
                    &mut self.juice.audio,
                    &mut self.juice.feel,
                    &mut self.stats.kills,
                    deaths,
                    e,
                    enemy_color(e.kind),
                );
            }
        }
    }

    /// 3. 플레이어 공격 → 적·투사체·지뢰. 맞힌 확인(킥·멈춤·소리), 등딱지·자세 깨기, 벽 쿵 표시, 패링.
    pub(super) fn apply_strike(&mut self, strike: Option<Strike>, deaths: &mut Vec<(Vec2, Kind)>) {
        // 3. 플레이어 공격 → 적·투사체
        if let Some(s) = strike {
            let (origin, facing) = (self.player.pos, self.player.facing);
            self.resolve_strike(s, origin, facing, false, deaths);
        }
    }

    /// 타격 하나를 적에게(0195로 갈라 냄): `origin`에서 밀어낸다(원형이면 `facing`). `ranged`면 도토의 탄·터짐 —
    /// 플레이어는 튕기거나 멈추지 않고, 손 타격만의 것(받아치기·탄 베기·도토리 파내기)은 없다.
    pub(super) fn resolve_strike(
        &mut self,
        s: Strike,
        origin: Vec2,
        facing: Vec2,
        ranged: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) {
        {
            let mut shell_from = None;
            let mut broke_at = None;
            let mut hit_any = false;
            // 마무리 타·솟구치기가 맞힌 첫 자리(0090): 한 번만 쿵 소리와 충격 고리.
            let mut impact_at = None;
            // 볼링(0267): 모모의 마무리 차기·강타는 맞은 적을 날려 보낸다(보스는 안 날아간다).
            let big = s.kind == crate::combat::StrikeKind::Heavy
                || (s.finisher && matches!(s.kind, crate::combat::StrikeKind::Claw(_)));
            // 무기의 솜씨(0452): 말조개 투구는 모든 박치기가 미끄러뜨리고(볼링과 같은 길), 가재 집게는 마무리·강타가 끌어당긴다.
            let knack = if ranged {
                crate::moveset::Knack::None
            } else {
                self.player.moveset.knack
            };
            let slide = knack == crate::moveset::Knack::Slide
                && matches!(
                    s.kind,
                    crate::combat::StrikeKind::Claw(_) | crate::combat::StrikeKind::Heavy
                );
            let launch = (!ranged && self.character.def().launch && big) || slide;
            let pull = knack == crate::moveset::Knack::Pull && big;
            // 수관 굴의 무기(0458): 하늘소 뿔 투구는 마무리·강타가 등 뒤로 넘기고, 말벌 침 발톱은 등을 친 타가 세다.
            let toss = knack == crate::moveset::Knack::Toss && big;
            let rear_knack = knack == crate::moveset::Knack::Rear;
            // 정원 돌담 굴의 무기(0463): 끈끈이 덧신은 마무리·강타가 맞힌 적 밑에 자국, 깍정이 투구는 마무리·강타가 둘레를 민다,
            // 사마귀 낫은 손 타격이 맞으면 둘째 날을 건다(루프 뒤에서 — 적을 빌린 동안은 월드를 못 고친다).
            let hand = matches!(
                s.kind,
                crate::combat::StrikeKind::Claw(_) | crate::combat::StrikeKind::Heavy
            );
            let goo_knack = knack == crate::moveset::Knack::Goo && big;
            let ring_knack = knack == crate::moveset::Knack::Ring && big;
            let echo_knack = knack == crate::moveset::Knack::Echo && hand;
            let mut goo_at: Vec<Vec2> = Vec::new();
            // 2장 T3: 손 타격이 처음 맞힌 자리 — 곁의 동행이 이어 찬다.
            let mut first_hit: Option<Vec2> = None;
            for e in &mut self.enemies {
                // 같은 단끼리만 맞는다(2장 T2 — 높낮이가 없는 곳은 늘 같다).
                if !self.room.same_level(origin, e.pos) {
                    continue;
                }
                // 몰래 다가간 첫 타(2장, ◆1 m1-r-sneak): 들판에서 자는 적을 치면 피해가 `SNEAK_MUL`배 — 큰 풀이 길이 된다.
                let sneak =
                    self.adv.place == crate::adventure::Place::Wild && e.asleep && !e.is_boss();
                let mut hit = s;
                if sneak {
                    hit.damage *= t::SNEAK_MUL;
                }
                // 말벌 침(0458): 적이 보는 쪽의 반대에서 — 하늘소는 제 뒤 판정이 이미 세게 받으니 겹치지 않게 뺀다.
                let stung = rear_knack
                    && e.kind != Kind::Longhorn
                    && e.facing
                        .normalize_or_zero()
                        .dot((origin - e.pos).normalize_or_zero())
                        < t::LONGHORN_REAR_COS;
                if stung {
                    hit.damage *= t::STING_REAR_MUL;
                }
                // 닿나·튕기나·얼마나 밀리나는 적이 정한다(0170 R10). 월드는 결과로 연출·통계만.
                let dir = match e.receive(&hit, origin, facing) {
                    enemy::Struck::Miss => continue,
                    // 밀치기(0214): 흙먼지만 — 맞힘 연출·소리·게이지·통계는 없다.
                    enemy::Struck::Shoved { dir } => {
                        spray(
                            &mut self.juice.fx,
                            e.pos - dir * e.radius(),
                            dir,
                            3,
                            DIRT,
                            90.0,
                        );
                        continue;
                    }
                    enemy::Struck::Deflected => {
                        shell_from = Some((e.pos, e.kind));
                        continue;
                    }
                    // 물속의 물방개(M5-3): 물만 튄다 — 맞힘 연출·게이지·통계는 없다. 끌어냈으면 물보라가 크다.
                    enemy::Struck::Splashed { flushed } => {
                        let (n, sp) = if flushed { (12, 80.0) } else { (5, 40.0) };
                        splash(&mut self.juice.fx, e.pos, n, sp);
                        self.juice
                            .fx
                            .push(ring(e.pos, 3.0, 9.0 + n as f32, 0.3, SPLASH));
                        self.juice.audio.play(sfx::Id::Splash);
                        if flushed {
                            self.juice.feel.add_hitstop(t::BOWL_HITSTOP);
                        }
                        continue;
                    }
                    enemy::Struck::Hit { dir, broke_guard } => {
                        if broke_guard {
                            broke_at = Some(e.pos);
                        }
                        if !ranged && first_hit.is_none() {
                            first_hit = Some(e.pos);
                        }
                        if sneak {
                            puff(
                                &mut self.juice.fx,
                                e.pos,
                                6,
                                super::wild::SNEAK_SPARK,
                                18.0,
                                0.35,
                            );
                        }
                        if stung {
                            puff(&mut self.juice.fx, e.pos, 5, STING_SPARK, 16.0, 0.3);
                        }
                        dir
                    }
                };
                if matches!(
                    s.kind,
                    crate::combat::StrikeKind::Claw(_) | crate::combat::StrikeKind::Heavy
                ) {
                    self.player.gain_sp(s.finisher, s.sp_key());
                }
                if matches!(
                    s.kind,
                    crate::combat::StrikeKind::Drill
                        | crate::combat::StrikeKind::DrillWall
                        | crate::combat::StrikeKind::Roll
                        | crate::combat::StrikeKind::Stomp
                        | crate::combat::StrikeKind::Burst
                ) {
                    self.player.gain_special_sp();
                }
                if s.kind == crate::combat::StrikeKind::Heavy {
                    self.stats.heavy_hits += 1;
                }
                if launch && e.alive && !e.is_boss() {
                    e.launched = t::LAUNCH_TIME * self.player.talents.launch_mul();
                    e.bowl_cd = t::BOWL_CD;
                    // 미끄러뜨리기(0452)는 가벼운 박치기에도 걸려 벽 쿵은 마무리·강타만.
                    if big {
                        e.slam = e.slam.max(t::WALL_SLAM_DAMAGE);
                    }
                }
                if pull && e.alive {
                    e.pull_toward(origin, t::PLAYER_RADIUS + t::PINCER_STOP);
                }
                // 몸끼리는 지나가지 못하니 머리 너머로 넘긴다: 콩이 등 뒤 바로 곁에 내려놓고 그쪽으로 민다.
                // 등 뒤가 벽이면 넘기지 않는다(그냥 앞으로 밀린다).
                if toss && e.alive && !e.is_boss() {
                    let back = (origin - e.pos).normalize_or(-facing);
                    let land = origin + back * (t::PLAYER_RADIUS + e.radius() + t::HORN_TOSS_GAP);
                    if !self.room.is_solid(land, e.radius()) {
                        puff(&mut self.juice.fx, e.pos, 4, DIRT, 14.0, 0.3);
                        e.pos = land;
                        e.prev_pos = land;
                        e.vel = back * e.vel.length() * t::HORN_TOSS_KEEP;
                        puff(&mut self.juice.fx, land, 4, DIRT, 14.0, 0.3);
                    }
                }
                if goo_knack && !e.flying() {
                    goo_at.push(e.pos);
                }
                if s.finisher {
                    self.stats.finisher_hits += 1;
                }
                if s.kind == crate::combat::StrikeKind::Emerge {
                    self.stats.emerge_hits += 1;
                }
                strike_feel(&mut self.juice.feel, &self.player, &s, dir);
                hit_any = true;
                let hit_point = e.pos - dir * e.radius() * 0.5;
                if (s.finisher
                    || s.kind == crate::combat::StrikeKind::Emerge
                    || s.kind == crate::combat::StrikeKind::Heavy)
                    && impact_at.is_none()
                {
                    impact_at = Some((hit_point, dir));
                }
                self.juice.fx.push(ring(hit_point, 2.0, 9.0, 0.12, WHITE));
                // 평타에는 뿌리 진액이 민 쪽으로 튄다(0346 시안 — 센 타는 충격 그림이 맡는다).
                if !s.finisher && matches!(s.kind, crate::combat::StrikeKind::Claw(_)) {
                    self.juice.fx.push(sheet(
                        hit_point + dir.normalize_or_zero() * 8.0,
                        crate::vfx::Vfx::Sap,
                        crate::vfx::quarter(dir),
                        false,
                    ));
                }
                // 맞은 쪽으로 튀는 불똥(0081): 어디로 밀었는지 보인다.
                spray(&mut self.juice.fx, hit_point, dir, 4, WHITE, 140.0);
                if e.alive {
                    self.juice.audio.play(sfx::Id::EnemyHit);
                    self.juice.audio.play(sfx::Id::HitTick);
                } else {
                    if s.kind == crate::combat::StrikeKind::Emerge {
                        self.stats.emerge_kills += 1;
                    }
                    // 쓰러뜨린 강타·콤보 마무리(0402)·날려 보내기도 벽에 박히면 벽 쿵(0401): 산 적만 나던 벽 쿵이 실제 플레이에선 거의 안 났다.
                    if s.slams_wall() || launch {
                        carry_to_wall(&mut self.juice, self.biome.dust(), &self.room, e);
                    }
                    enemy_down(
                        &mut self.juice.fx,
                        &mut self.juice.audio,
                        &mut self.juice.feel,
                        &mut self.stats.kills,
                        deaths,
                        e,
                        enemy_color(e.kind),
                    );
                }
            }
            if hit_any && !ranged {
                // 맞히면 전진이 멈춘다(0168): 빗나감과 맞힘이 손에서 다르다.
                self.player.vel = Vec2::ZERO;
                // 휘는 가지 각반(0458): 차기가 맞으면 처음 맞은 적의 반대쪽으로 튕겨 물러난다.
                if knack == crate::moveset::Knack::Rebound
                    && matches!(
                        s.kind,
                        crate::combat::StrikeKind::Claw(_) | crate::combat::StrikeKind::Heavy
                    )
                {
                    let away = first_hit.map_or(-facing, |at| (origin - at).normalize_or(-facing));
                    let speed = if big {
                        t::REBOUND_FINISH
                    } else {
                        t::REBOUND_SPEED
                    };
                    self.player.vel = away * speed;
                }
            }
            for at in goo_at {
                self.spread_goo(at);
            }
            if hit_any && echo_knack && !self.toss.nicks.iter().any(|n| n.src == s.id) {
                self.toss.nicks.push(crate::world::toss::Nick {
                    src: s.id,
                    left: t::SCYTHE_ECHO,
                    dir: facing.normalize_or(vec2(1.0, 0.0)),
                });
            }
            if hit_any && ring_knack {
                self.cup_ring(origin, s.id);
            }
            if let Some(at) = first_hit {
                self.together_on_hit(at, self.player.on_beat);
            }
            if let Some((p, dir)) = impact_at {
                self.juice.audio.play(sfx::Id::Impact);
                // 흙 충격(0398, 사장 "강타 이펙트가 벽꽝에 더 어울림.. 강타는 다른 효과"): 파란 충격 그림·흰 고리는 벽 쿵으로 넘기고,
                // 센 타는 흙빛 고리 + 민 쪽으로 흩뿌리는 흙 + 먼지, 불똥은 조금. 빛은 그대로(보이지 않는 `flash`).
                // 타격 그림(0403, 사장 "이건 피격이 아니고, 타격 그림으로 지정" — 맞은 적의 반응이 아니라 내 타가 내는 그림, 맞았을 때만):
                // 맞는 순간은 예전 충격(0403, 사장 "기존 강타, 콤보 마지막타의 효과중 초기부분만 그대로 다시 살릴까? 피격 효과가
                // 지금은 또 잘 안보이네"): 흰 고리와 충격 그림의 앞 세 칸(꽉 찬 터짐, 0.125초). 점 동그라미부터는 벽 쿵만.
                // 방향은 예전과 반대(사장 "방향이 반전되어야해"): 그림의 터지는 면을 맞은 자리에 두고 살이 미는 쪽으로 뻗는다 —
                // 예전엔 살이 치는 쪽(내 쪽)으로 뻗어 날아오는 것처럼 보였다. 벽 쿵(벽 면에 터지는 면)과 같은 놓기.
                let d = dir.normalize_or_zero();
                self.juice.fx.push(ring(p, 3.0, 22.0, 0.2, WHITE));
                self.juice.fx.push(sheet_head(
                    p + d * crate::vfx::IMPACT_FRONT,
                    crate::vfx::Vfx::Impact,
                    HEAVY_POP_FRAMES,
                    crate::vfx::quarter(-d),
                ));
                self.juice.fx.push(flash(p, crate::vfx::Vfx::Impact.dur()));
                self.juice.fx.push(ring(p, 3.0, 18.0, 0.22, DIRT));
                spray(&mut self.juice.fx, p, dir, 5, WHITE, 170.0);
                chips(&mut self.juice.fx, p, dir, 7, DIRT, 120.0);
                puff(&mut self.juice.fx, p, 4, self.biome.dust(), 7.0, 0.45);
            }
            if s.kind == crate::combat::StrikeKind::Emerge {
                let k = 1.0 + (t::EMERGE_CHARGE_RADIUS - 1.0) * self.player.burrow_charge();
                emerge_push(
                    &mut self.enemies,
                    origin,
                    self.player.facing,
                    s.id,
                    t::EMERGE_PUSH_RADIUS * k,
                );
            }
            if let Some((from, kind)) = shell_from {
                if !ranged {
                    self.player
                        .recoil(from, t::KONGI_RECOIL, t::KONGI_RECOIL_LOCK);
                }
                self.juice.audio.play(sfx::Id::WallHit);
                self.juice
                    .feel
                    .add_hitstop(crate::lab::tun(crate::lab::K::PARRY_HITSTOP) * 0.6);
                self.juice.feel.add_trauma(t::GUARD_BOUNCE_SHAKE);
                let p = (self.player.pos + from) * 0.5;
                self.juice.fx.push(ring(p, 2.0, 14.0, 0.2, SHELL));
                burst(&mut self.juice.fx, p, 8, SHELL, 100.0);
                self.juice.toast = Some((
                    if kind == Kind::Hedgehog {
                        |s| s.toast_spines
                    } else {
                        self.character.def().toast_shell
                    },
                    2.0,
                ));
            }
            if let Some(at) = broke_at {
                self.juice.audio.play(sfx::Id::DrillWall);
                self.juice.feel.add_trauma(t::DRILL_BREAK_SHAKE);
                self.juice.fx.push(ring(at, 4.0, 24.0, 0.3, SHELL));
                burst(&mut self.juice.fx, at, 14, SHELL, 130.0);
                self.juice.toast = Some((|s| s.toast_guard_break, 2.0));
            }
            if !ranged {
                self.strike_projectiles(&s);
                self.dig_mines(&s);
            }
            // 섬의 솟는 구멍은 탄으로도 메운다(도토, 0366).
            self.plug_seeps(&s);
            self.hit_latches(&s);
            self.hit_screens(&s);
        }
    }

    /// 타격이 투사체에 닿으면: 스윙 첫머리에 맞받으면 되돌리고(패링), 아니면 베어 없앤다.
    pub(super) fn strike_projectiles(&mut self, s: &Strike) {
        let parry = self.player.parry_dir();
        let mut parried = false;
        for p in &mut self.projectiles {
            if !p.alive || p.friendly || !s.shape.overlaps_circle(p.pos, p.radius()) {
                continue;
            }
            // 스윙 첫머리에 맞받으면 되돌린다(패링), 아니면 베어 없앤다.
            match parry {
                Some(dir) if (-p.vel.normalize_or_zero()).dot(dir) > t::PARRY_FRONT => {
                    p.vel = dir * p.vel.length() * t::PARRY_REFLECT_SPEED;
                    p.friendly = true;
                    parried = true;
                }
                _ => {
                    p.alive = false;
                    self.juice.fx.push(ring(p.pos, 2.0, 8.0, 0.12, PROJECTILE));
                }
            }
        }
        if parried {
            self.parry_feedback();
        }
    }

    /// 발톱이 닿은 묻힌 도토리는 파낸다(터지지 않는다).
    pub(super) fn dig_mines(&mut self, s: &Strike) {
        let before = self.hazards.mines.len();
        let mut dug = Vec::new();
        self.hazards.mines.retain(|m| {
            let hit = s.shape.overlaps_circle(m.pos, 5.0);
            if hit {
                dug.push(m.pos);
            }
            !hit
        });
        if self.hazards.mines.len() < before {
            self.juice.audio.play(sfx::Id::Claw(0));
        }
        for p in dug {
            self.juice.fx.push(ring(p, 2.0, 8.0, 0.15, DIRT));
            burst(&mut self.juice.fx, p, 6, DIRT, 70.0);
        }
    }

    /// 이번 틱에 쓰러진 적이 떨어뜨리는 것(루프 밖에서).
    pub(super) fn settle_deaths(&mut self, deaths: Vec<(Vec2, Kind)>) {
        for (pos, kind) in deaths {
            // 포자버섯은 쓰러지면서도 한 번 뿜는다 — 예고(X 원) 뒤에(0254). 구름 시간이 음수인 동안이 예고.
            if kind == Kind::SporeCap {
                self.hazards.clouds.push(Cloud {
                    pos,
                    time: -t::SPORE_DEATH_DELAY,
                });
            }
            self.adv.last_kill = pos;
            self.drop_loot(pos, kind);
        }
    }

    /// 4. 적·투사체·위험물(구름·돌·충격파·덤불·지뢰) → 플레이어. 받아치기 판정도 여기.
    pub(super) fn hit_player(&mut self, landed: &[Vec2], popped: &[Vec2]) {
        self.shell_bounce();
        // 4. 적·투사체 → 플레이어. 나룻배 위(T5, 0367)에는 닿지 않는다 — 배는 물 위로만 다닌다.
        if self.aboard {
            return;
        }
        if self.player.is_alive() && !self.player.is_invulnerable() {
            let pr = self.player.radius();
            let ppos = self.player.pos;
            let mut hurt_from = None;
            let parry = self.player.parry_dir();
            let mut parried = false;
            let mut shove = None;
            for e in &mut self.enemies {
                // 다른 단의 적은 닿지 않는다(2장 T2).
                if !self.room.same_level(e.pos, ppos) {
                    continue;
                }
                // 닿기 직전 받아치기(0258, 사장 "패링 윈도우가 뒤쪽이 아닌 앞쪽에"): 곧게 오는 것(돌진·혀)이 닿기 전에도
                // 받아치기 창이 열려 있으면 발톱이 먼저 맞받는다 — 돌진은 `PARRY_REACH` 안에서 다가오는 중, 혀는 뻗어 갈 줄 위.
                // 일찍 누른 손이 닿는 순간까지 창을 붙들 필요가 없다(창 0.12초가 닿는 때보다 앞에 놓인다).
                if let (Some(d), Some(sd)) = (parry, e.strike_dir()) {
                    let to = ppos - e.pos;
                    let from = (-to).normalize_or_zero();
                    let coming = if matches!(e.state, crate::enemy::State::Lash { .. }) {
                        e.tongue_path(&self.room, ppos, pr)
                    } else {
                        sd.dot(to) > 0.0 && to.length() <= pr + e.contact_radius() + t::PARRY_REACH
                    };
                    if coming && d.dot(from) > t::PARRY_FRONT {
                        let counter = self.player.talents.parry_counter();
                        let trip = self.player.talents.parry_stun_mul();
                        e.hurt(counter, from, t::PARRY_KNOCKBACK, parry_stun(e) * trip);
                        e.on_parried();
                        launch_parried(e, self.player.talents);
                        parried = true;
                        break;
                    }
                }
                if let Some(dmg) = e.contact_damage() {
                    let rr = pr + e.contact_radius();
                    if (e.pos - ppos).length_squared() <= rr * rr {
                        let from = (e.pos - ppos).normalize_or_zero();
                        // 곧게 오는 것(돌진·물기·구르기·내리꽂기)만 받아친다(0160). 내려앉기·튀어나오기 같은 둘레 공격은
                        // 고리로 예고하고 비켜야 한다 — "띠·점선은 튕겨내고 고리는 피한다".
                        if (e.parryable() || self.player.parry_heavy())
                            && parry.is_some_and(|d| d.dot(from) > t::PARRY_FRONT)
                        {
                            // 패링: 돌진을 받아쳐 크게 멈칫하게 한다. 피해 없음.
                            // 되받아치기(재주, 0047)면 피해도 준다.
                            let counter = self.player.talents.parry_counter();
                            let trip = self.player.talents.parry_stun_mul();
                            e.hurt(counter, from, t::PARRY_KNOCKBACK, t::PARRY_STUN * trip);
                            e.on_parried();
                            launch_parried(e, self.player.talents);
                            parried = true;
                            break;
                        }
                        // 하늘소(0385): 머리로 민다 — 맞으면 민 쪽으로 3칸쯤(벼랑으로 밀려 떨어질 수 있다).
                        if e.kind == crate::enemy::Kind::Longhorn {
                            shove = Some((ppos - e.pos).normalize_or(e.facing) * t::LONGHORN_SHOVE);
                        }
                        e.on_hit_player();
                        let tier = crate::combat::HurtTier::of_contact(
                            e.is_boss() || e.elite,
                            e.strike_dir().is_some(),
                            dmg,
                        );
                        hurt_from = Some((e.pos, dmg, tier));
                        break;
                    }
                }
            }
            // 두꺼비 혀(0146): 내민 틱에 혀 줄에 걸리면 맞고 두꺼비 쪽으로 끌려간다. 받아치면 두꺼비가 멈칫한다.
            let mut pull = shove;
            let mut tied = None;
            // 독구름(포자 구름)은 스며드는 피해(0264): 밀리지도·멈추지도(히트스톱)·하던 것이 끊기지도 않는다.
            let mut seep = false;
            if hurt_from.is_none() && !parried {
                for e in &mut self.enemies {
                    if !e.tongue_reaches(&self.room, ppos, pr) {
                        continue;
                    }
                    let from = (e.pos - ppos).normalize_or_zero();
                    if parry.is_some_and(|d| d.dot(from) > t::PARRY_FRONT) {
                        let counter = self.player.talents.parry_counter();
                        let trip = self.player.talents.parry_stun_mul();
                        e.hurt(counter, from, t::PARRY_KNOCKBACK, parry_stun(e) * trip);
                        launch_parried(e, self.player.talents);
                        parried = true;
                        break;
                    }
                    // 줄지기 거미(0434): 다치지 않고 발이 묶인다 — 줄은 그 자리에서 거둬 들인다(한 번 쏘아 한 번).
                    // 조청 할배(0437)의 줄도 같다.
                    if matches!(
                        e.kind,
                        crate::enemy::Kind::Ropekeeper | crate::enemy::Kind::Warden
                    ) {
                        if let crate::enemy::State::Lash { dir, .. } = e.state {
                            e.state = crate::enemy::State::Lash {
                                time: t::TOAD_EXTEND_TIME + t::TICK_DT,
                                dir,
                            };
                        }
                        tied = Some(e.pos);
                        break;
                    }
                    hurt_from = Some((e.pos, 1, crate::combat::HurtTier::Heavy));
                    pull = Some(from * t::TOAD_PULL);
                    break;
                }
            }
            if parried {
                self.parry_feedback();
            }
            if let Some(at) = tied {
                self.tie_player(at);
            }
            if hurt_from.is_none() && !parried {
                let rr = pr + t::SPORE_CLOUD_R;
                if let Some(c) = self.hazards.clouds.iter().find(|c| {
                    c.time >= t::SPORE_CLOUD_GRACE && (c.pos - ppos).length_squared() <= rr * rr
                }) {
                    hurt_from = Some((c.pos, 1, crate::combat::HurtTier::Seep));
                    seep = true;
                }
            }
            if hurt_from.is_none() && !parried {
                let rr = pr + t::ROCK_R;
                if let Some(p) = landed
                    .iter()
                    .find(|p| (**p - ppos).length_squared() <= rr * rr)
                {
                    hurt_from = Some((*p, 1, crate::combat::HurtTier::Hazard));
                }
            }
            // 떠내려가는 배의 통나무(T4, 0365): 띠로 예고하고 곧게 오는 것 — 흐르는 쪽(동)을 보고 받아치면 쪼개지고
            // (띠 = 받아침, 0187), 아니면 맞고 굴러가는 쪽(서)으로 밀린다. 통나무 하나는 한 번. 땅속·뛰기는 밑·위로 지나간다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let mut smashed = None;
                if let Some(d) = self.drift.as_mut() {
                    let east = vec2(1.0, 0.0);
                    for l in d.logs.iter_mut().filter(|l| l.rolling() && !l.hit) {
                        let lane = (ppos.y - l.y).abs() <= t::LOG_HALF_THICK + pr;
                        if lane
                            && l.x > ppos.x
                            && l.touches(ppos, pr + t::PARRY_REACH)
                            && parry.is_some_and(|d| d.dot(east) > t::PARRY_FRONT)
                        {
                            l.hit = true;
                            smashed = Some(vec2(l.x, l.y));
                            break;
                        }
                        if l.touches(ppos, pr) {
                            l.hit = true;
                            hurt_from = Some((vec2(l.x, l.y), 1, crate::combat::HurtTier::Hazard));
                            pull = Some(vec2(-t::LOG_KNOCK, 0.0));
                            break;
                        }
                    }
                    if let Some(p) = smashed {
                        d.logs.retain(|l| vec2(l.x, l.y) != p);
                    }
                }
                if let Some(p) = smashed {
                    clods(&mut self.juice.fx, p, 10, BARK, 110.0);
                    splash(&mut self.juice.fx, p, 6, 50.0);
                    self.juice.audio.play(sfx::Id::Break);
                    parried = true;
                    self.parry_feedback();
                }
            }
            // 오르는 바구니의 곁가지(T4, 0411): 통나무를 세로로 돌린 꼴 — 위(다가오는 쪽)를 보고 받아치면 꺾이고, 아니면 맞고
            // 아래로 밀린다(바구니 가장자리 너머면 떨어져 다치지 않고 올라온다). 가지 하나는 한 번.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let mut snapped = None;
                if let Some(l) = self.lift.as_mut() {
                    let up = vec2(0.0, -1.0);
                    for g in l.twigs.iter_mut().filter(|g| g.sweeping() && !g.hit) {
                        let lane = (ppos.x - g.x).abs() <= t::TWIG_HALF_W + pr;
                        if lane
                            && g.y < ppos.y
                            && g.touches(ppos, pr + t::PARRY_REACH)
                            && parry.is_some_and(|d| d.dot(up) > t::PARRY_FRONT)
                        {
                            g.hit = true;
                            snapped = Some(vec2(g.x, g.y));
                            break;
                        }
                        if g.touches(ppos, pr) {
                            g.hit = true;
                            hurt_from = Some((vec2(g.x, g.y), 1, crate::combat::HurtTier::Hazard));
                            pull = Some(vec2(0.0, t::TWIG_KNOCK));
                            break;
                        }
                    }
                    if let Some(p) = snapped {
                        l.twigs.retain(|g| vec2(g.x, g.y) != p);
                    }
                }
                if let Some(p) = snapped {
                    clods(&mut self.juice.fx, p, 10, BARK, 110.0);
                    self.juice.audio.play(sfx::Id::Break);
                    parried = true;
                    self.parry_feedback();
                }
            }
            // 섬의 솟는 구멍의 물기둥(0366): 원판 + X로 예고(피한다, 0187) — 솟구친 그 틱에 둘레 안이면 맞고 구멍에서 밀려난다.
            // 땅속·뛰기는 안 맞는다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                if let Some(h) = self.seeps.as_ref().and_then(|sp| {
                    sp.holes.iter().find(|h| {
                        h.gushed < t::TICK_DT * 1.5 && h.at.distance(ppos) <= t::SEEP_GUSH_R + pr
                    })
                }) {
                    hurt_from = Some((h.at, 1, crate::combat::HurtTier::Hazard));
                    pull = Some((ppos - h.at).normalize_or(vec2(0.0, 1.0)) * t::SEEP_GUSH_KNOCK);
                }
            }
            // 황새(2장 P4)의 날개 쓸기는 둘레 원판으로 밀어내고, 떨어진 가지는 닿은 자리에서 한 번. 땅속·뛰기는 안 맞는다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                if let Some(y) = self.yard.as_ref() {
                    let rr = pr + t::STORK_SWEEP_R;
                    let rb = pr + t::STORK_BRANCH_R;
                    if let Some(p) = y
                        .sweeps
                        .iter()
                        .find(|p| (**p - ppos).length_squared() <= rr * rr)
                    {
                        hurt_from = Some((*p, 1, crate::combat::HurtTier::Boss));
                        pull =
                            Some((ppos - *p).normalize_or(vec2(0.0, 1.0)) * t::STORK_SWEEP_KNOCK);
                    } else if let Some(p) = y
                        .thuds
                        .iter()
                        .find(|p| (**p - ppos).length_squared() <= rb * rb)
                    {
                        hurt_from = Some((*p, 1, crate::combat::HurtTier::Hazard));
                    }
                }
            }
            // 조청 할배(0437)의 다리 찍기: 원판(피한다) — 찍은 그 틱에 원판 안이면 맞고 바깥으로 밀린다(섬 끝이면 허공으로).
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let rr = pr + t::WARDEN_STOMP_R;
                if let Some(p) = self
                    .pass
                    .iter()
                    .flat_map(|w| &w.stomps)
                    .find(|p| (**p - ppos).length_squared() <= rr * rr)
                {
                    hurt_from = Some((*p, 1, crate::combat::HurtTier::Boss));
                    pull = Some((ppos - *p).normalize_or(vec2(0.0, 1.0)) * t::WARDEN_STOMP_KNOCK);
                }
            }
            // 어치 토리(0423)의 도토리: 원판 + X(피한다) — 떨어진 그 틱에 원판 안이면 맞는다. 땅속·뛰기는 안 맞는다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let rr = pr + t::JAY_ACORN_R;
                if let Some(p) = self
                    .grove
                    .iter()
                    .flat_map(|g| &g.thuds)
                    .find(|p| (**p - ppos).length_squared() <= rr * rr)
                {
                    hurt_from = Some((*p, 1, crate::combat::HurtTier::Hazard));
                }
            }
            // 다루네 마당(0373): 굴러오는 통나무는 띠로 예고하고 곧게 온다 — 앞에서 받아치면 되굴러가 다루를 친다(띠 =
            // 받아침, 0187), 아니면 맞고 구르는 쪽으로 밀린다(통나무는 거기서 멎는다). 쓰러지는 나무는 원판 + X(피한다) —
            // 넘어진 그 틱에 원판 안이면 맞고 옆으로 밀려난다. 땅속·뛰기는 밑·위로 지나간다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let mut turned = None;
                if let Some(l) = self.lodge.as_mut() {
                    for g in l.logs.iter_mut().filter(|g| !g.back && !g.done) {
                        if g.coming_at(ppos, pr, t::PARRY_REACH)
                            && parry.is_some_and(|d| d.dot(-g.dir) > t::PARRY_FRONT)
                        {
                            g.back = true;
                            g.dir = -g.dir;
                            g.went = 0.0;
                            turned = Some(g.pos);
                            break;
                        }
                        if g.touches(ppos, pr) {
                            g.done = true;
                            hurt_from = Some((g.pos, 1, crate::combat::HurtTier::Boss));
                            pull = Some(g.dir * t::BEAVER_LOG_KNOCK);
                            break;
                        }
                    }
                    if hurt_from.is_none() && turned.is_none() {
                        let rr = pr + t::BEAVER_FELL_R;
                        if let Some((p, dir)) = l
                            .thuds
                            .iter()
                            .find(|(p, _)| (*p - ppos).length_squared() <= rr * rr)
                        {
                            hurt_from = Some((*p, 1, crate::combat::HurtTier::Boss));
                            let side = dir.perp();
                            let side = if (ppos - *p).dot(side) >= 0.0 {
                                side
                            } else {
                                -side
                            };
                            pull = Some(side * t::BEAVER_FELL_KNOCK);
                        }
                    }
                }
                if let Some(p) = turned {
                    clods(&mut self.juice.fx, p, 8, BARK, 90.0);
                    self.juice.audio.play(sfx::Id::Impact);
                    parried = true;
                    self.parry_feedback();
                }
            }
            // 토끼풀의 충격파(0165)·소금쟁이의 물결(0275 P4): 퍼지는 고리가 지나는 순간 한 번, 밀린다. 땅속·깡충·드릴은 안 맞는다.
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                for wv in self.hazards.waves.iter_mut() {
                    if wv.hit || wv.time < 0.0 || (wv.ripple && wv.time > wv.dur) {
                        continue;
                    }
                    let r = wv.radius();
                    let d = (ppos - wv.pos).length();
                    if d <= r + pr && d >= r - 10.0 {
                        wv.hit = true;
                        let tier = if wv.ripple && wv.r < t::MUMU_WAVE_R {
                            crate::combat::HurtTier::Light
                        } else {
                            crate::combat::HurtTier::Boss
                        };
                        hurt_from = Some((wv.pos, 1, tier));
                        pull = Some((ppos - wv.pos).normalize_or(vec2(0.0, 1.0)) * wv.knock);
                        break;
                    }
                }
            }
            // 덤불은 걸어 들어갈 때만(땅속·드릴·깡충은 아래로·위로 지나간다).
            let mut thorned = false;
            if hurt_from.is_none() && !parried && self.player.on_foot() {
                let rr = pr + t::THORN_R;
                if let Some(c) = self
                    .room
                    .thorns
                    .iter()
                    .find(|c| (**c - ppos).length_squared() <= rr * rr)
                {
                    hurt_from = Some((*c, 1, crate::combat::HurtTier::Hazard));
                    thorned = true;
                }
            }
            if hurt_from.is_none() && !parried {
                let rr = pr + t::DOTO_MINE_RADIUS;
                if let Some(p) = popped
                    .iter()
                    .find(|p| (**p - ppos).length_squared() <= rr * rr)
                {
                    hurt_from = Some((*p, 1, crate::combat::HurtTier::Hazard));
                }
            }
            if hurt_from.is_none() && !parried {
                for p in &mut self.projectiles {
                    let rr = pr + p.radius();
                    if p.alive
                        && !p.friendly
                        && (p.pos - ppos).length_squared() <= rr * rr
                        && p.reaches(&self.room, ppos)
                    {
                        p.alive = false;
                        hurt_from =
                            Some((p.pos, t::PROJECTILE_DAMAGE, crate::combat::HurtTier::Light));
                        break;
                    }
                }
            }
            // 콩이의 든든한 배(0372, 개미 핥기 A): 다 먹은 뒤 한 번은 등딱지가 막는다 — 스며드는 구름은 못 막는다.
            if hurt_from.is_some() && !seep && self.player.shield {
                self.player.shield = false;
                self.player.guard = self.player.guard.max(t::TAL_SHIELD_GUARD);
                let p = self.player.pos;
                self.juice.audio.play(sfx::Id::Parry);
                self.juice.fx.push(ring(p, 4.0, 18.0, 0.22, WHITE));
                burst(&mut self.juice.fx, p, 8, WHITE, 100.0);
                hurt_from = None;
                pull = None;
            }
            if let Some((from, dmg, tier)) = hurt_from {
                let dmg = if self.no_damage { 0 } else { dmg };
                let took = if seep {
                    self.player.take_seep(from, dmg)
                } else {
                    self.player.take_damage(from, dmg)
                };
                if took {
                    if let Some(v) = pull {
                        self.player.vel = v;
                    }
                    if thorned && !self.story.thorn_told {
                        self.story.thorn_told = true;
                        self.juice.toast = Some((self.character.def().toast_thorn, 2.5));
                    }
                    // 근원의 등급마다 손맛 한 벌(0269): 히트스톱은 로직 시계를 멈춰 걸음·동작이 끊기고, 킥은 밀친 쪽으로
                    // 화면을 민다(구름엔 둘 다 없다). 흔들림은 더하지 않고 "적어도" — 다른 흔들림과 쌓여 길게 남지 않게.
                    let f = tier.feel();
                    if f.hitstop > 0.0 {
                        self.juice.feel.add_hitstop(f.hitstop);
                    }
                    if f.kick > 0.0 {
                        self.juice.feel.add_kick(ppos - from, f.kick);
                    }
                    self.juice.feel.raise_trauma(f.shake);
                    self.juice.feel.hurt = f.edge;
                    // 패드 진동은 흔들림 세기를 따라 간다(웹·PC, 0269).
                    self.juice.rumble = self.juice.rumble.max(f.shake);
                    self.juice.audio.play(sfx::Id::Ouch);
                    self.juice
                        .fx
                        .push(ring(self.player.pos, 4.0, 14.0, 0.2, RED));
                    if self.player.is_alive() {
                        self.juice.audio.play(sfx::Id::Hurt);
                    } else if self.inv.bag.take(Consumable::Worm) {
                        // 쓰러졌다: 쥬시 지렁이가 있으면 저절로 먹고 일어난다(목숨). 맞은 그 틱에 — 전에는 플레이어 틱
                        // (맞기 전 단계)에서 이번 틱의 Die 이벤트를 찾아서, 다음 틱엔 이벤트가 지워져 한 번도 못 일어났다(0200).
                        // 바로 일어나면 쓰러졌는지 몰랐다(사장, 0243) → 쓰러지는 소리·멈춤과 함께 잠깐 눕고(`State::Revive`),
                        // 지렁이를 다 먹으면 `Event::Rose`로 `worm_rise`.
                        self.player.start_revive();
                        self.juice.audio.play(sfx::Id::Die);
                        self.juice.feel.add_hitstop(t::REVIVE_HITSTOP);
                        burst(&mut self.juice.fx, self.player.pos, 10, MOLE, 70.0);
                    } else {
                        self.juice.audio.play(sfx::Id::Die);
                        burst(&mut self.juice.fx, self.player.pos, 16, MOLE, 90.0);
                    }
                }
            }
        }
    }

    /// 콩이의 등딱지(0372): 말린 동안(또는 받아친 뒤 버티는 동안) 몸에 닿는 공격을 튕겨 낸다 — 피해 없이 밀고 멈칫,
    /// 날아온 탄은 부서지고, 게이지가 찬다. 콩이 보스가 말린 채 발톱을 튕기던 것(0054)을 플레이어 쪽으로 뒤집었다.
    /// 둘레 공격(내려앉기·튀어나오기)도 몸에 닿으면 튕긴다 — 웅크림은 피하기가 아니라 버티기다.
    fn shell_bounce(&mut self) {
        if !self.player.shell_up() {
            return;
        }
        let pr = self.player.radius();
        let ppos = self.player.pos;
        let stun = self.player.talents.curl_bounce_stun();
        let mut hits: Vec<Vec2> = Vec::new();
        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            let touching = e.contact_damage().is_some() && {
                let rr = pr + e.contact_radius() + 2.0;
                (e.pos - ppos).length_squared() <= rr * rr
            };
            if !touching && !e.tongue_reaches(&self.room, ppos, pr) {
                continue;
            }
            let from = (e.pos - ppos).normalize_or(vec2(0.0, 1.0));
            e.hurt(0, from, t::CURL_BOUNCE_KNOCK, stun);
            e.on_parried();
            hits.push((e.pos + ppos) * 0.5);
        }
        for b in &mut self.projectiles {
            let rr = pr + b.radius();
            if b.alive && !b.friendly && (b.pos - ppos).length_squared() <= rr * rr {
                b.alive = false;
                hits.push(b.pos);
            }
        }
        if hits.is_empty() {
            return;
        }
        if self.player.on_shell_bounce() {
            self.stats.parries += 1;
            self.juice.audio.play(sfx::Id::Parry);
            self.juice.feel.raise_trauma(t::CURL_BOUNCE_SHAKE);
            self.juice.fx.push(ring(ppos, 4.0, 16.0, 0.18, WHITE));
        }
        for h in hits {
            burst(&mut self.juice.fx, h, 6, WHITE, 90.0);
        }
    }

    /// 패링 성공 연출: 번쩍, 히트스톱, SP.
    /// 할 수 없는 행동(0149): 소리 하나 + HUD 칸 떨기. 칸이 이미 떨고 있으면 소리를 다시 내지 않는다(연타).
    pub(super) fn deny_feedback(&mut self, k: usize) {
        if self.juice.deny[k] < t::DENY_TIME * 0.5 {
            self.juice.audio.play(sfx::Id::Deny);
        }
        self.juice.deny[k] = t::DENY_TIME;
    }

    pub(super) fn parry_feedback(&mut self) {
        self.stats.parries += 1;
        self.player.on_parry();
        self.juice
            .feel
            .add_hitstop(crate::lab::tun(crate::lab::K::PARRY_HITSTOP));
        self.juice
            .feel
            .add_trauma(crate::lab::tun(crate::lab::K::PARRY_SHAKE));
        let p = self.player.pos + self.player.facing * 8.0;
        // 덜어 낸 받아치기(0394, 실기기 "패링 성공 이펙트도 과해"): 고리 둘 → 하나(18 → 14px), 불똥 10 → 5,
        // 반짝 터짐은 반쯤 비치게(`Vfx::alpha`), 싸움의 빛은 센 타의 반(`render::lights`). 히트스톱·흔들림은 손맛이라 그대로.
        self.juice.fx.push(ring(p, 2.0, 14.0, 0.2, WHITE));
        // 받아치기의 차가운 반짝 터짐(0346): 드문 순간이라 32px 그림.
        self.juice
            .fx
            .push(sheet(p, crate::vfx::Vfx::Parry, 0, false));
        burst(&mut self.juice.fx, p, 5, WHITE, 100.0);
        self.juice.audio.play(sfx::Id::Parry);
        self.juice.toast = Some((|s| s.toast_parry, 0.8));
    }

    /// 쓰러진 적이 떨어뜨린다: 반딧불 몇 마리 + 확률로 산딸기(loot::berry_chance).
    pub(super) fn drop_loot(&mut self, pos: Vec2, kind: Kind) {
        // 꿈(0055)과 가장 깊은 곳의 실 그림자(0263)는 아무것도 떨어뜨리지 않는다.
        if self.dream || self.deep.is_some() {
            return;
        }
        let (lo, hi) = loot::glowbugs_for(kind);
        // 굴이 넓어진 만큼 잡몹의 몫만 덜어 낸다(0244). 길의 주인은 그대로.
        let keep = if crate::bosses::of(kind).is_some() {
            1.0
        } else {
            t::KILL_LOOT_KEEP
        };
        if hi > 0 {
            for _ in 0..rand::gen_range(lo, hi + 1) {
                if rand::gen_range(0.0, 1.0) < keep {
                    self.push_loot(Loot::spawn(LootKind::Glowbug, pos));
                }
            }
        }
        if rand::gen_range(0.0, 1.0) < kind.species().seed_chance * keep {
            self.push_loot(Loot::spawn(LootKind::Seed, pos));
        }
        if kind != Kind::Dummy && rand::gen_range(0.0, 1.0) < t::WORM_CHANCE * self.knots.worm_mul()
        {
            self.push_loot(Loot::spawn(LootKind::Worm, pos));
        }
        let max = self.player.stats.max_hp;
        let missing = self.player.hp < max;
        let mut p = loot::berry_chance(self.player.hp, max, self.inv.kills_since_berry, kind);
        // 실뜨기 3: 덜 떨어진다. 불운 보정(확정)은 그대로 둔다.
        if p < 1.0 {
            p *= self.knots.berry_mul();
        }
        if p > 0.0 && rand::gen_range(0.0, 1.0) < p {
            self.push_loot(Loot::spawn(LootKind::Berry, pos));
            self.inv.kills_since_berry = 0;
        } else if missing && kind != Kind::Dummy {
            self.inv.kills_since_berry += 1;
        }
    }
}

/// 콩이의 되받아 굴리기(0372, 등딱지 받기 B): 받아친 적이 날아가 곁의 적을 친다(모모의 볼링 0267과 같은 길). 보스는 안 날아간다.
fn launch_parried(e: &mut crate::enemy::Enemy, tal: crate::talents::Talents) {
    if tal.parry_launch() && !e.is_boss() {
        e.launched = t::LAUNCH_TIME * tal.launch_mul();
    }
}

/// 받아친 적이 멈칫하는 시간: 줄지기 거미는 되감긴 줄에 제가 묶여 더 길다(0434).
fn parry_stun(e: &crate::enemy::Enemy) -> f32 {
    if e.kind == crate::enemy::Kind::Ropekeeper {
        t::ROPE_SELF_BIND
    } else {
        t::PARRY_STUN
    }
}
