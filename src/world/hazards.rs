//! 위험물(0307 R46): 묻은 도토리·무너지는 천장·포자 구름(`Hazards`), 덤불·그물·물살·고치·부술 것의 월드 메서드.

use super::*;

/// 도토가 묻은 도토리(0052): 흙이 부풀다가 터진다. 터지는 순간 둘레에 있으면 다친다. 발톱으로 미리 파낼 수 있다.
pub struct Mine {
    pub pos: Vec2,
    pub time: f32,
    pub fuse: f32,
}

/// 심층 싸움방에서 무너지는 천장 돌(0147). `time`이 `ROCK_FALL`이 되면 떨어진다.
pub struct Rockfall {
    pub pos: Vec2,
    pub time: f32,
}

/// 포자버섯이 뿜은 포자 구름(0146). 잠깐 뒤부터 안에 서 있으면 아프다(땅속은 괜찮다).
pub struct Cloud {
    pub pos: Vec2,
    pub time: f32,
}

/// 싸움 중 바닥의 위험물(0169 R2): 도토리 지뢰·포자 구름·떨어지는 돌·고치·충격파·실 가닥.
pub struct Hazards {
    pub mines: Vec<Mine>,
    pub clouds: Vec<Cloud>,
    pub rocks: Vec<Rockfall>,
    /// 다음 돌까지(초).
    rock_cd: f32,
    /// 아기들의 고치(0165): 토끼풀의 끝방에 둘. 때릴 수 없다(발톱이 튕긴다). 장소를 옮기면 없어진다.
    pub cocoons: Vec<Vec2>,
    /// 토끼풀의 충격파(0165).
    pub waves: Vec<Wave>,
    /// 뻗은 실 한 가닥(0165): 시작·끝·흐른 초. 잠깐 그린다.
    pub thread_lash: Option<(Vec2, Vec2, f32)>,
    pub(super) cocoon_bounce_id: u32,
    /// 호박벌의 꽃가루 구름(M4-3): 아프지 않다 — 안에 있으면 적은 플레이어를 못 보고, 안의 적은 흐리게 보인다. 시간은 `Cloud::time`.
    pub pollen: Vec<Cloud>,
    /// 민달팽이의 끈끈한 자국(0422): 방울마다 자리·지난 초. `SLIME_TIME`이 지나면 마른다. 밟으면 느려진다(`web_tick`).
    pub slime: Vec<Slime>,
}

/// 끈끈한 자국 한 방울(0422).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slime {
    pub pos: Vec2,
    pub age: f32,
}

/// `at`이 끈끈한 자국 위인가(몸 반지름 `r`).
pub fn on_slime(slime: &[Slime], at: Vec2, r: f32) -> bool {
    let rr = r + t::SLIME_R - 2.0;
    slime.iter().any(|s| s.pos.distance_squared(at) <= rr * rr)
}

impl Default for Hazards {
    fn default() -> Self {
        Self {
            mines: Vec::new(),
            clouds: Vec::new(),
            rocks: Vec::new(),
            rock_cd: t::ROCK_EVERY.1,
            cocoons: Vec::new(),
            waves: Vec::new(),
            thread_lash: None,
            cocoon_bounce_id: 0,
            pollen: Vec::new(),
            slime: Vec::new(),
        }
    }
}

/// `at`이 꽃가루 구름 안인가(M4-3).
pub fn in_pollen(pollen: &[Cloud], at: Vec2) -> bool {
    pollen
        .iter()
        .any(|c| c.pos.distance_squared(at) <= t::POLLEN_R * t::POLLEN_R)
}

/// 위험물의 수명(0230 R13). 충돌 규칙은 종류마다 다르게 `World`의 틱에 있고, 언제 치우는지만 여기 한 곳.
impl Hazards {
    /// 싸움이 남긴 것을 치운다: 지뢰·포자 구름·떨어지는 돌·충격파·실 가닥. 고치는 방의 일부라 남긴다.
    /// 다시 깨어날 때, 굴·쉼터·가장 깊은 곳·들판에 들어설 때, 실의 꿈에서 보스 사이에.
    pub fn clear_fight(&mut self) {
        self.mines.clear();
        self.clouds.clear();
        self.rocks.clear();
        self.waves.clear();
        self.thread_lash = None;
        self.pollen.clear();
        self.slime.clear();
    }

    /// 장소가 바뀐다(어두운 한가운데, `swap_place`): 고치까지 전부.
    pub fn clear_all(&mut self) {
        self.clear_fight();
        self.cocoons.clear();
    }

    /// 아기들의 고치 둘(0165): `c`는 둘 사이 가운데. 토끼풀은 그 앞을 지킨다.
    pub fn place_cocoons(&mut self, c: Vec2) {
        self.cocoons = vec![c + vec2(-13.0, 0.0), c + vec2(13.0, 2.0)];
    }

    #[cfg(test)]
    pub fn is_clear(&self) -> bool {
        self.mines.is_empty()
            && self.clouds.is_empty()
            && self.rocks.is_empty()
            && self.cocoons.is_empty()
            && self.waves.is_empty()
            && self.thread_lash.is_none()
            && self.pollen.is_empty()
            && self.slime.is_empty()
    }
}

/// 무너지는 천장의 돌 하나가 떨어질 자리: `base` 둘레(`ROCK_SPREAD` 안)에서 몇 번 뽑아, 벽 밖으로 민 자리가
/// 플레이어에게서 걸어 닿는 칸(`reach`)이면 그 자리. 다 못 찾으면 `None`(이번 돌은 건너뛴다).
pub(super) fn rock_spot(room: &Room, reach: &crate::chase::Flow, base: Vec2) -> Option<Vec2> {
    (0..t::ROCK_TRIES).find_map(|_| {
        let a = rand::gen_range(0.0, std::f32::consts::TAU);
        let mut p = base + Vec2::from_angle(a) * rand::gen_range(0.0, t::ROCK_SPREAD);
        room.resolve_circle(&mut p, 6.0);
        reach.reaches(p).then_some(p)
    })
}

impl World {
    /// 무너지는 천장(0147): 돌을 떨어뜨리고, 이번 틱에 떨어진 자리를 돌려준다(적은 여기서 맞고, 플레이어는 `hit_player`에서).
    pub(super) fn rockfall(
        &mut self,
        dt: f32,
        frozen: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) -> Vec<Vec2> {
        // 무너지는 천장(0147): 심층 싸움방에서 문이 잠긴 동안(보스·꿈은 빼고) 몇 초마다 돌 하나.
        // 플레이어 둘레가 많고, 가끔 적 둘레에 떨어져 적도 맞는다. 땅속은 괜찮다.
        let quake = self.adv.place == Place::Dungeon
            && self.biome == Biome::Deep
            && self.room.doors_locked()
            && !self.dream
            && !self.enemies.iter().any(|e| e.is_boss());
        if !quake {
            self.hazards.rock_cd = self.hazards.rock_cd.max(t::ROCK_EVERY.0);
        } else if !frozen {
            self.hazards.rock_cd -= dt;
            if self.hazards.rock_cd <= 0.0 {
                self.hazards.rock_cd = rand::gen_range(t::ROCK_EVERY.0, t::ROCK_EVERY.1);
                let foes: Vec<Vec2> = self
                    .enemies
                    .iter()
                    .filter(|e| e.alive && !e.asleep && !e.flying())
                    .map(|e| e.pos)
                    .collect();
                let foe = (!foes.is_empty() && rand::gen_range(0.0, 1.0) < 0.4)
                    .then(|| foes[rand::gen_range(0, foes.len())]);
                // 돌은 플레이어가 걸어서 닿는 칸에만(사장 2026-12-04 "실제 갈 수 있는 지형에서만") — 벽 너머 옆 방·
                // 기둥 사이·잠긴 문 밖에는 떨어지지 않는다. 닿는 칸은 적 길찾기와 같은 거리 지도(플레이어 칸에서 퍼진 것).
                if !self
                    .chase
                    .as_ref()
                    .is_some_and(|f| f.fresh(&self.room, self.player.pos))
                {
                    self.chase = crate::chase::Flow::build(&self.room, self.player.pos);
                }
                let spot = self.chase.as_ref().and_then(|reach| {
                    foe.and_then(|b| rock_spot(&self.room, reach, b))
                        .or_else(|| rock_spot(&self.room, reach, self.player.pos))
                });
                if let Some(p) = spot {
                    self.hazards.rocks.push(Rockfall { pos: p, time: 0.0 });
                }
            }
        }
        let mut landed = Vec::new();
        // 어치의 푸른 깃(0423): 떨어지기까지가 길다.
        let fall = self.player.stats.fall.max(0.1);
        for r in self.hazards.rocks.iter_mut().filter(|_| !frozen) {
            r.time += dt / fall;
            if r.time >= t::ROCK_FALL {
                landed.push(r.pos);
            }
        }
        self.hazards.rocks.retain(|r| r.time < t::ROCK_FALL);
        for &p in &landed {
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::ROCK_LAND_SHAKE);
            self.juice
                .fx
                .push(ring(p, 3.0, t::ROCK_R + 3.0, 0.25, DIRT));
            clods(&mut self.juice.fx, p, 8, ROCK, 100.0);
            puff(&mut self.juice.fx, p, 3, self.biome.dust(), 7.0, 0.5);
            for e in self.enemies.iter_mut().filter(|e| e.alive && e.hittable()) {
                let rr = t::ROCK_R + e.radius();
                if (e.pos - p).length_squared() > rr * rr {
                    continue;
                }
                let away = (e.pos - p).normalize_or(vec2(1.0, 0.0));
                e.hurt(t::ROCK_ENEMY_DAMAGE, away, 140.0, 0.8);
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
        landed
    }

    /// 가시뿌리 덤불(0147 → 0258): 돌진하던 적은 박혀 멈추고, 걷거나 서 있는 적도 덤불 위면 `THORN_ENEMY_PERIOD`마다 찔린다.
    pub(super) fn thorn_pricks(&mut self, deaths: &mut Vec<(Vec2, Kind)>) {
        // 나는 박쥐·말린 고슴도치·보스는 그대로 지나간다(바닥 함정). 나타나는 중(솟기·떨어지기)인 적도.
        // 예전엔 돌진하던 적만 찔려, 돌진하지 않는 두꺼비·버섯·다람쥐는 덤불 위에 서 있어도 멀쩡했다(사장).
        if !self.room.thorns.is_empty() {
            for e in self.enemies.iter_mut() {
                if !e.alive || e.flying() || e.guarding() || e.is_boss() || !e.hittable() {
                    continue;
                }
                let rr = e.radius() + t::THORN_R - 2.0;
                let Some(c) = self
                    .room
                    .thorns
                    .iter()
                    .find(|c| (**c - e.pos).length_squared() <= rr * rr)
                    .copied()
                else {
                    continue;
                };
                if let enemy::State::Charge { dir, .. } = e.state {
                    e.hurt(t::THORN_ENEMY_DAMAGE, -dir, 60.0, t::THORN_STUN);
                } else if e.thorn_cd <= 0.0 {
                    let away = (e.pos - c).normalize_or(vec2(0.0, 1.0));
                    e.hurt(t::THORN_ENEMY_DAMAGE, away, 50.0, t::THORN_STAND_STUN);
                } else {
                    continue;
                }
                e.thorn_cd = t::THORN_ENEMY_PERIOD;
                self.juice.audio.play(sfx::Id::EnemyHit);
                self.juice.fx.push(ring(e.pos, 2.0, 10.0, 0.15, THORN));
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
    }

    /// 대장이 울부짖으면 양옆에 생쥐 떼.
    pub(super) fn summon_mice(&mut self, summon: bool) {
        // 대장이 울부짖으면 양옆에 생쥐 떼(셋).
        if summon {
            self.juice.audio.play(sfx::Id::Shoot);
            self.juice.feel.add_trauma(t::SUMMON_SHAKE);
            let chief: Vec<Vec2> = self
                .enemies
                .iter()
                .filter(|e| e.is_boss())
                .map(|e| e.pos)
                .collect();
            for c in chief {
                let side = if self.player.pos.x > c.x { -1.0 } else { 1.0 };
                let mut p = c + vec2(side * 34.0, 0.0);
                self.room.resolve_circle(&mut p, 8.0);
                for off in crate::species::pack_offsets(Kind::HouseMouse) {
                    let mut e = Enemy::new(Kind::HouseMouse, p + off);
                    e.wake_delay = 0.4;
                    self.enemies.push(e);
                }
                self.juice.fx.push(ring(p, 4.0, 18.0, 0.3, DIRT));
                burst(&mut self.juice.fx, p, 10, DIRT, 70.0);
            }
        }
    }

    /// 도토가 묻는 도토리 지뢰(0052).
    pub(super) fn bury_mines(&mut self, bury: usize) {
        // 도토가 묻으면: 하나는 플레이어 발밑, 나머지는 둘레에 고르게(바닥 안으로).
        if bury > 0 {
            self.juice.audio.play(sfx::Id::Burrow);
            let fuse = t::DOTO_MINE_FUSE
                * self
                    .enemies
                    .iter()
                    .find(|e| e.kind == Kind::Doto)
                    .map_or(1.0, |e| e.windup_mul);
            let base = rand::gen_range(0.0, std::f32::consts::TAU);
            for i in 0..bury {
                let mut p = self.player.pos;
                if i > 0 {
                    let a = base + i as f32 * std::f32::consts::TAU / (bury - 1) as f32;
                    p += Vec2::from_angle(a) * t::DOTO_MINE_SPREAD;
                }
                self.room.resolve_circle(&mut p, 6.0);
                self.hazards.mines.push(Mine {
                    pos: p,
                    time: 0.0,
                    fuse,
                });
                burst(&mut self.juice.fx, p, 6, DIRT, 50.0);
            }
        }
    }

    /// 묻힌 도토리의 터짐(터진 자리를 돌려준다), 투사체 한 틱, 되돌린 투사체 → 적.
    pub(super) fn tick_mines_and_projectiles(
        &mut self,
        dt: f32,
        frozen: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) -> Vec<Vec2> {
        // 묻힌 도토리가 터진다(필살기 시동 중엔 멈춘다). 도토가 없으면 다 사라진다.
        let mut popped = Vec::new();
        if !self.enemies.iter().any(|e| e.kind == Kind::Doto) {
            self.hazards.mines.clear();
        }
        for m in self.hazards.mines.iter_mut().filter(|_| !frozen) {
            m.time += dt;
            if m.time >= m.fuse {
                popped.push(m.pos);
            }
        }
        self.hazards.mines.retain(|m| m.time < m.fuse);
        for &p in &popped {
            self.juice.audio.play(sfx::Id::Emerge);
            self.juice.feel.add_trauma(t::MINE_POP_SHAKE);
            self.juice
                .fx
                .push(ring(p, 3.0, t::DOTO_MINE_RADIUS + 2.0, 0.25, PROJECTILE));
            burst(&mut self.juice.fx, p, 12, DIRT, 110.0);
        }
        for p in self.projectiles.iter_mut().filter(|_| !frozen) {
            p.update(&self.room, dt);
            if !p.alive {
                self.juice.fx.push(ring(p.pos, 2.0, 6.0, 0.12, PROJECTILE));
            }
        }
        // 되돌린 투사체 → 적
        for p in self
            .projectiles
            .iter_mut()
            .filter(|p| p.alive && p.friendly)
        {
            for e in self.enemies.iter_mut().filter(|e| e.alive && e.hittable()) {
                let rr = p.radius() + e.radius();
                if (e.pos - p.pos).length_squared() <= rr * rr && p.reaches(&self.room, e.pos) {
                    e.hurt(
                        t::PARRY_REFLECT_DAMAGE,
                        p.vel.normalize_or_zero(),
                        160.0,
                        0.4,
                    );
                    p.alive = false;
                    self.juice.audio.play(sfx::Id::EnemyHit);
                    self.juice.fx.push(ring(p.pos, 3.0, 12.0, 0.18, WHITE));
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
                    break;
                }
            }
        }
        popped
    }

    /// 8. 웨이브(아레나).
    pub(super) fn tick_waves(&mut self, dt: f32) {
        // 8. 웨이브(아레나)
        if self.auto_waves
            && self.adv.place == Place::Arena
            && self.player.is_alive()
            && self.enemies.is_empty()
        {
            self.respawn_timer -= dt;
            if self.respawn_timer <= 0.0 {
                self.next_wave();
                self.respawn_timer = t::WAVE_RESPAWN_DELAY;
            }
        }
    }

    /// 길의 샘(0159): 발을 담그면 가득 회복. 한 번만. 회복했으면 true(소리는 부르는 쪽).
    /// 흰 실 그물(0165): 걸어 들어가면 느려진다(땅속·깡충·드릴은 지나간다). 처음엔 한마디. 플레이어 틱 전에.
    pub(super) fn web_tick(&mut self) {
        self.player.slow = false;
        if !self.player.on_foot() {
            // 땅속·뛰기·드릴은 실을 떨쳐 낸다.
            self.player.web_stick = 0.0;
            return;
        }
        // 벗어난 뒤에도 잠깐 실이 발에 붙어 있다(0346).
        if self.player.web_stick > 0.0 {
            self.player.web_stick = (self.player.web_stick - t::TICK_DT).max(0.0);
            self.player.slow = true;
        }
        // 민달팽이의 자국(0422): 그물처럼 느려지고, 벗어나도 잠깐 발에 붙는다(그물보다 짧게).
        if on_slime(&self.hazards.slime, self.player.pos, self.player.radius()) {
            self.player.slow = true;
            self.player.web_stick = self.player.web_stick.max(t::SLIME_STICK);
        }
        // 줄 타래(0476)를 끼면 실이 발에 붙지 않는다(곁의 작은 거미도 모른다).
        if self.room.webs.is_empty() || self.player.stats.untied {
            return;
        }
        let pp = self.player.pos;
        let rr = self.player.radius() + t::WEB_R - 3.0;
        if !self
            .room
            .webs
            .iter()
            .any(|c| (*c - pp).length_squared() <= rr * rr)
        {
            return;
        }
        self.player.slow = true;
        self.player.web_stick = t::WEB_STICK;
        if !self.story.web_told {
            self.story.web_told = true;
            self.juice.toast = Some((self.character.def().toast_web, 2.5));
        }
    }

    /// 물살(0275): 걸어서 물살 칸에 있으면 흐르는 쪽으로 민다(땅속·깡충·멀리뛰기는 지나간다). 처음엔 한마디.
    /// 플레이어가 움직인 뒤에 밀어 보간(`prev_pos`)에 들어간다. 가끔 발밑에 물보라.
    pub(super) fn stream_push_player(&mut self, dt: f32) {
        // 마을의 물길(0275, 우물 곁)은 그림만 — 쉬는 곳이라 밀지 않는다.
        if self.room.streams.is_empty()
            || self.aboard
            || !self.player.on_foot()
            || !self.player.is_alive()
            || self.adv.place == crate::adventure::Place::Village
        {
            return;
        }
        let Some(d) = self.room.stream_at(self.player.pos) else {
            return;
        };
        self.player.pos += d * t::STREAM_PUSH * dt;
        let r = self.player.radius();
        self.room.resolve_circle(&mut self.player.pos, r);
        if ((self.time / dt).round() as u32).is_multiple_of(12) {
            puff(
                &mut self.juice.fx,
                self.player.pos + vec2(0.0, 4.0),
                1,
                STREAM_SPRAY,
                6.0,
                0.35,
            );
        }
        if !self.story.stream_told {
            self.story.stream_told = true;
            self.juice.toast = Some((self.character.def().toast_stream, 2.5));
        }
    }

    /// 토끼풀이 발을 굴렀다(0165): 충격파 고리 + 흙·흔들림, 플레이어 둘레에 흰 실 그물이 몇 개 떨어진다.
    pub(super) fn thump_at(&mut self, at: Vec2) {
        self.juice.audio.play(sfx::Id::Impact);
        self.juice.feel.add_trauma(t::CLOVER_THUMP_SHAKE);
        self.juice.feel.add_hitstop(t::CLOVER_THUMP_HITSTOP);
        self.hazards.waves.push(Wave::thump(at));
        clods(&mut self.juice.fx, at, 10, DIRT, 90.0);
        self.juice.fx.push(ring(at, 6.0, 20.0, 0.2, DIRT));
        let pp = self.player.pos;
        let mut placed = 0;
        for k in 0..12 {
            if placed >= t::CLOVER_WAVE_WEBS {
                break;
            }
            let ang = rand::gen_range(0.0, std::f32::consts::TAU) + k as f32;
            let d = rand::gen_range(22.0, 56.0);
            let p = pp + vec2(ang.cos() * d, ang.sin() * d);
            if self.room.is_solid(p, t::WEB_R) || !self.room.inner.contains(p) {
                continue;
            }
            if self
                .room
                .webs
                .iter()
                .any(|c| (*c - p).length() < t::WEB_R * 2.0)
            {
                continue;
            }
            self.room.webs.push(p);
            // 천장에서 떨어진 실뭉치: 흰 보풀.
            puff(
                &mut self.juice.fx,
                p,
                4,
                Color::new(0.92, 0.90, 0.98, 1.0),
                6.0,
                0.5,
            );
            placed += 1;
        }
    }

    /// 토끼풀이 실 한 가닥을 뻗었다(0165): 줄 위에 서 있으면 받아치거나(끊김·토끼풀 멈칫) 감겨 끌려간다(피해 없음).
    /// 땅속·깡충·무적이면 안 걸린다.
    pub(super) fn thread_at(&mut self, at: Vec2, dir: Vec2) {
        let dir = dir.normalize_or(vec2(0.0, 1.0));
        let reach = self.room.ray_len(at, dir, 1.0, t::CLOVER_THREAD_REACH);
        let end = at + dir * reach;
        self.hazards.thread_lash = Some((at, end, 0.0));
        self.juice.audio.play(sfx::Id::Shoot);
        let ppos = self.player.pos;
        let pr = self.player.radius();
        if !self.player.is_alive() || !self.player.on_foot() || self.player.is_invulnerable() {
            return;
        }
        if dist_to_segment(ppos, at, end) > pr + t::CLOVER_THREAD_WIDTH {
            return;
        }
        let from = (at - ppos).normalize_or_zero();
        if self
            .player
            .parry_dir()
            .is_some_and(|d| d.dot(from) > t::PARRY_FRONT)
        {
            let counter = self.player.talents.parry_counter();
            let trip = self.player.talents.parry_stun_mul();
            if let Some(e) = self.enemies.iter_mut().find(|e| e.kind == Kind::Clover) {
                e.hurt(counter, from, t::PARRY_KNOCKBACK, t::PARRY_STUN * trip);
                e.on_parried();
            }
            self.hazards.thread_lash = Some((at, ppos, 0.1));
            self.player.on_parry();
            self.juice.audio.play(sfx::Id::Parry);
            self.juice.toast = Some((|s| s.toast_parry, 0.8));
            self.juice
                .feel
                .add_hitstop(crate::lab::tun(crate::lab::K::PARRY_HITSTOP));
            self.juice.fx.push(ring(ppos, 4.0, 18.0, 0.2, WHITE));
            unravel(&mut self.juice.fx, ppos + from * 8.0, 10.0);
            return;
        }
        // 감긴다: 토끼풀 쪽으로 끌려가고 잠깐 손을 못 쓴다.
        self.player.recoil(
            ppos - from,
            0.0,
            t::CLOVER_PULL_LOCK * self.player.stats.wrap_mul,
        );
        self.player.vel = from * t::CLOVER_PULL;
        self.juice.audio.play(sfx::Id::Rumble);
        self.juice.feel.add_trauma(t::CLOVER_PULL_SHAKE);
        self.juice.fx.push(ring(ppos, 6.0, 18.0, 0.3, THREAD));
    }

    /// 아기들의 고치(0165): 발톱이 닿으면 튕긴다(피해 없음). 처음엔 한마디.
    pub(super) fn cocoon_hit(&mut self, s: &Strike) {
        if self.hazards.cocoon_bounce_id == s.id {
            return;
        }
        let Some(c) = self
            .hazards
            .cocoons
            .iter()
            .copied()
            .find(|c| s.shape.overlaps_circle(*c, t::COCOON_R))
        else {
            return;
        };
        self.hazards.cocoon_bounce_id = s.id;
        self.juice.audio.play(sfx::Id::WallHit);
        self.juice.feel.add_hitstop(t::COCOON_BOUNCE_HITSTOP);
        self.juice.fx.push(ring(c, 4.0, 14.0, 0.2, WHITE));
        puff(
            &mut self.juice.fx,
            c,
            3,
            Color::new(0.92, 0.90, 0.98, 1.0),
            5.0,
            0.4,
        );
        if !self.story.cocoon_told {
            self.story.cocoon_told = true;
            self.juice.toast = Some((|s| s.toast_cocoon, 2.5));
        }
    }

    /// 흰 실 그물(0165): 플레이어의 공격(발톱·솟구침·드릴)이 닿으면 끊긴다 — 흰 고리·보풀, 실 풀리는 소리.
    pub(super) fn web_cut(&mut self, s: &Strike) {
        let mut cut = Vec::new();
        self.room.webs.retain(|c| {
            if s.shape.overlaps_circle(*c, t::WEB_R) {
                cut.push(*c);
                false
            } else {
                true
            }
        });
        if !cut.is_empty() {
            // 끊으면 발에 붙은 실도 풀린다.
            self.player.web_stick = 0.0;
        }
        for c in cut {
            self.juice.audio.play(sfx::Id::Unbind);
            self.juice.fx.push(ring(c, 3.0, 16.0, 0.3, WHITE));
            puff(
                &mut self.juice.fx,
                c,
                5,
                Color::new(0.92, 0.90, 0.98, 1.0),
                6.0,
                0.5,
            );
            unravel(&mut self.juice.fx, c, 8.0);
        }
    }

    /// 부술 수 있는 것(0175): 플레이어의 공격이 닿으면 깨진다 — 흙덩이·먼지·퍽 소리, 운에 따라 소모품(`BREAK_*`). 꿈에서는 빈손.
    pub(super) fn prop_break(&mut self, s: &Strike) {
        let mut broken = Vec::new();
        let mut i = 0;
        while i < self.room.props.len() {
            let p = self.room.props[i];
            if let PropKind::Breakable(b) = p.kind {
                if s.shape.overlaps_circle(p.rect.center(), t::BREAK_R) {
                    broken.push((p.rect.center(), b));
                    self.room.remove_prop(i);
                    continue;
                }
            }
            i += 1;
        }
        for (at, b) in broken {
            self.stats.broken += 1;
            self.juice.audio.play(sfx::Id::Break);
            let (chunk, dust) = match b {
                crate::room::Breakable::Mound => (DIRT, Color::new(0.6, 0.48, 0.34, 1.0)),
                crate::room::Breakable::Gall => (
                    Color::new(0.45, 0.28, 0.2, 1.0),
                    Color::new(0.5, 0.36, 0.26, 1.0),
                ),
                crate::room::Breakable::RockPile => (ROCK, Color::new(0.55, 0.52, 0.52, 1.0)),
                // 젖은 강돌(0275): 청회색 조각 + 물방울빛 먼지.
                crate::room::Breakable::RiverStone => {
                    (Color::new(0.42, 0.48, 0.56, 1.0), STREAM_SPRAY)
                }
                // 덩굴 마개: 마른 덩굴빛 조각 + 나무 부스러기 먼지.
                crate::room::Breakable::Vine => (
                    Color::new(0.74, 0.62, 0.40, 1.0),
                    Color::new(0.62, 0.50, 0.34, 1.0),
                ),
                crate::room::Breakable::SilkBall => (
                    Color::new(0.92, 0.90, 0.98, 1.0),
                    Color::new(0.85, 0.82, 0.92, 1.0),
                ),
            };
            self.juice.fx.push(Fx {
                pos: at,
                vel: Vec2::ZERO,
                time: 0.0,
                dur: t::WRECK_TIME,
                kind: FxKind::Wreck { b },
            });
            clods(&mut self.juice.fx, at, 5, chunk, 70.0);
            puff(&mut self.juice.fx, at, 4, dust, 5.0, 0.45);
            self.juice.feel.add_trauma(t::PROP_BREAK_SHAKE);
            if self.dream {
                continue;
            }
            // 다루의 이빨 조각(0412): 무언가 나올 확률이 두 배(종류 비율은 그대로).
            let roll = rand::gen_range(0.0, 1.0) / self.player.stats.breaker;
            let kind = if roll < t::BREAK_SEED {
                Some(LootKind::Seed)
            } else if roll < t::BREAK_SEED + t::BREAK_BERRY {
                Some(LootKind::Berry)
            } else if roll < t::BREAK_SEED + t::BREAK_BERRY + t::BREAK_GLOWBUG {
                Some(LootKind::Glowbug)
            } else if roll < t::BREAK_SEED + t::BREAK_BERRY + t::BREAK_GLOWBUG + t::BREAK_WORM {
                Some(LootKind::Worm)
            } else {
                None
            };
            if let Some(k) = kind {
                self.push_loot(Loot::spawn(k, at));
            }
        }
    }
}
