//! 거리를 두는 적의 상태(0169 R5): 거리 두기 → 겨누기(던지기·혀·포자), 웅크려 뛰어오르기. 본문은 그대로 옮겼다.

use super::*;

/// 혀가 뻗은 정도 0..1(0253): 뻗는 동안 끝이 빠르게 자라다 닿을 때 느려지고(감속), 다 뻗은 뒤 말려 들어간다.
/// 맞는 판정(`tongue_reaches`)과 그림(`render::actors::draw_tongue`)이 같이 쓴다.
pub fn tongue_out(time: f32) -> f32 {
    if time <= t::TOAD_EXTEND_TIME {
        let k = (time / t::TOAD_EXTEND_TIME).clamp(0.0, 1.0);
        1.0 - (1.0 - k) * (1.0 - k)
    } else {
        let k = ((time - t::TOAD_EXTEND_TIME) / t::TOAD_LASH_TIME).clamp(0.0, 1.0);
        1.0 - k * k
    }
}

impl Enemy {
    /// 뻗는 것이 닿는 거리: 두꺼비 혀 `TOAD_TONGUE_REACH`, 줄지기 거미의 줄 `ROPE_REACH`(0434).
    pub fn lash_reach(&self) -> f32 {
        if self.kind == Kind::Ropekeeper {
            t::ROPE_REACH
        } else if self.kind == Kind::Warden {
            t::WARDEN_ROPE_REACH
        } else {
            t::TOAD_TONGUE_REACH
        }
    }

    /// 두꺼비 혀(0146): 지금 뻗은 혀 줄이 `ppos`(반지름 `pr`)에 닿나. 벽에 막히면 거기까지.
    /// 뻗는 동안(`TOAD_EXTEND_TIME`)만 맞힌다 — 혀끝이 닿는 게 보인 뒤에 맞는다(0253). 말려 들어갈 때는 안 맞는다.
    pub fn tongue_reaches(&self, room: &Room, ppos: Vec2, pr: f32) -> bool {
        let State::Lash { time, dir } = self.state else {
            return false;
        };
        if time > t::TOAD_EXTEND_TIME {
            return false;
        }
        let start = self.pos + dir * self.radius();
        let reach = room.ray_len(start, dir, 1.0, self.lash_reach()) * tongue_out(time);
        reach > 0.0
            && combat::dist_to_segment(ppos, start, start + dir * reach)
                <= pr + t::TOAD_TONGUE_WIDTH
    }

    /// 혀가 뻗어 갈 줄(다 뻗은 길이까지, 0258)에 `ppos`가 있나: 혀끝이 닿기 전에도 이 줄에서 받아칠 수 있다.
    pub fn tongue_path(&self, room: &Room, ppos: Vec2, pr: f32) -> bool {
        let State::Lash { time, dir } = self.state else {
            return false;
        };
        if time > t::TOAD_EXTEND_TIME {
            return false;
        }
        let start = self.pos + dir * self.radius();
        let reach = room.ray_len(start, dir, 1.0, self.lash_reach());
        combat::dist_to_segment(ppos, start, start + dir * reach) <= pr + t::TOAD_TONGUE_WIDTH
    }

    /// 거리 두기(던지기·뛰기·혀·포자): 멀면 다가가고 가까우면 물러나며, 때가 되면 겨눈다.
    pub(super) fn tick_keep(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        let player_pos = c.player_pos;
        let player_targetable = c.targetable;
        let dist = c.dist;
        let dir_to_player = c.dir_to_player;
        let sp = self.sp();
        if sp.behavior == Behavior::Skater {
            return self.tick_skate(c);
        }
        if sp.behavior == Behavior::Bumble {
            return self.tick_bumble(c);
        }
        if sp.behavior == Behavior::Diver {
            return self.tick_wade(c);
        }
        if player_targetable {
            self.facing = dir_to_player;
            let (near, far) = sp.keep;
            if dist < near {
                self.pos -= dir_to_player * self.speed() * dt;
            } else if dist > far {
                self.pos += dir_to_player * self.speed() * dt;
            } else if matches!(
                sp.behavior,
                Behavior::Leaper | Behavior::Lurker | Behavior::Swooper
            ) {
                // 청설모·박쥐: 거리 안에서는 옆으로 돈다(가만히 있지 않는다).
                let side = vec2(-dir_to_player.y, dir_to_player.x);
                self.pos += side * self.speed() * 0.6 * dt;
            }
            // 실버섯은 가까이 와야 부푼다. 다른 것은 늘 센다.
            if sp.behavior != Behavior::Spore || dist < sp.trigger {
                self.fire_cd -= dt;
            }
            if self.fire_cd <= 0.0 {
                self.state = match sp.behavior {
                    Behavior::Leaper | Behavior::Lurker => State::Crouch {
                        time: 0.0,
                        target: player_pos,
                    },
                    Behavior::Swooper => State::Windup { time: 0.0 },
                    _ => State::Aim { time: 0.0 },
                };
            }
        }
    }

    /// 웅크리기: 예고 뒤 뛰어오른다.
    pub(super) fn tick_crouch(&mut self, c: &mut Ctx<'_>, time: f32, target: Vec2) {
        let dt = c.dt;
        let events = &mut *c.events;
        let sp = self.sp();
        let time = time + dt;
        self.facing = (target - self.pos).normalize_or(self.facing);
        if time >= self.windup() {
            // 너무 멀면 갈 수 있는 데까지만.
            let reach = (target - self.pos).clamp_length_max(sp.trigger * 1.2);
            self.state = State::Leap {
                time: 0.0,
                from: self.pos,
                to: self.pos + reach,
            };
            events.push(Event::Leap);
            if sp.behavior == Behavior::Diver {
                events.push(Event::Dive(self.pos));
            }
        } else {
            self.state = State::Crouch { time, target };
        }
    }

    /// 뛰어오르기: 내려앉으면 쉼.
    pub(super) fn tick_leap(&mut self, c: &mut Ctx<'_>, time: f32, from: Vec2, to: Vec2) {
        let dt = c.dt;
        let player_pos = c.player_pos;
        let player_targetable = c.targetable;
        let events = &mut *c.events;
        let sp = self.sp();
        let time = time + dt;
        let k = (time / sp.dash_time).min(1.0);
        self.pos = from + (to - from) * k;
        if time >= sp.dash_time {
            events.push(Event::Land);
            self.fire_cd = sp.fire_every;
            self.state = if self.chain > 0 && player_targetable {
                // 모모 세 번째: 내려앉자마자 다시 웅크린다(예고는 짧게).
                self.chain -= 1;
                State::Crouch {
                    time: self.windup() * t::MOMO_CHAIN_SKIP,
                    target: player_pos,
                }
            } else {
                self.chain = 0;
                State::Rest { time: sp.rest }
            };
        } else {
            self.state = State::Leap { time, from, to };
        }
    }

    /// 두꺼비의 혀 내밀기(0146): 뻗고(`TOAD_EXTEND_TIME`) 말려 들어간다(`TOAD_LASH_TIME`).
    pub(super) fn tick_lash(&mut self, c: &mut Ctx<'_>, time: f32, dir: Vec2) {
        let dt = c.dt;
        let sp = self.sp();
        let time = time + dt;
        self.state = if time >= t::TOAD_EXTEND_TIME + t::TOAD_LASH_TIME {
            State::Rest { time: sp.rest }
        } else {
            State::Lash { time, dir }
        };
    }

    /// 포자버섯의 뿜기(0146).
    pub(super) fn tick_puff(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let sp = self.sp();
        let time = time + dt;
        self.state = if time >= t::SPORE_PUFF_TIME {
            State::Rest { time: sp.rest }
        } else {
            State::Puff { time }
        };
    }

    /// 겨누기: 혀·포자·던지기(도토는 부채꼴).
    pub(super) fn tick_aim(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dir_to_player = c.dir_to_player;
        let events = &mut *c.events;
        let projectiles = &mut *c.projectiles;
        let sp = self.sp();
        let time = time + dt;
        if sp.behavior == Behavior::Beaver {
            // 다루(0373): 겨눈 줄은 바꾸지 않는다(네 쪽 — `beaver_next`). 다 밀면 통나무가 구르고, 다루는 굴러가는 것을 지켜본다.
            if time >= self.windup() {
                let at = self.pos + self.facing * (self.radius() + t::BEAVER_LOG_R + 2.0);
                events.push(Event::RollLog(at, self.facing));
                self.state = State::Rest {
                    time: t::BEAVER_LOG_WATCH,
                };
            } else {
                self.state = State::Aim { time };
            }
            return;
        }
        if player_targetable {
            self.aim_toward(dir_to_player, time, dt);
        }
        if time >= self.windup() && matches!(sp.behavior, Behavior::Tongue | Behavior::Warden) {
            // 두꺼비: 겨눈 쪽으로 혀를 내민다(맞았는지는 월드가 이 틱에 본다).
            events.push(Event::Tongue);
            self.fire_cd = sp.fire_every;
            self.state = State::Lash {
                time: 0.0,
                dir: self.facing,
            };
        } else if time >= self.windup() && sp.behavior == Behavior::Skater {
            // 소금쟁이: 제자리에서 물결 고리(월드가 놓는다). 물 위면 크게 퍼진다.
            events.push(Event::Ripple(self.pos, c.room.water_at(self.pos)));
            self.fire_cd = sp.fire_every;
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.windup() && sp.behavior == Behavior::Bumble {
            // 호박벌(M4-3): 제자리에 꽃가루 구름(월드가 놓는다) — 그 안에서는 서로 안 보인다.
            events.push(Event::Pollen(self.pos));
            self.fire_cd = sp.fire_every;
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.windup() && sp.behavior == Behavior::Spore {
            // 포자버섯: 제자리에 포자 구름(월드가 놓는다).
            events.push(Event::Spore);
            self.fire_cd = sp.fire_every;
            self.state = State::Puff { time: 0.0 };
        } else if time >= self.windup() {
            // 도토: 부채꼴로 여럿(가운데가 플레이어 쪽), 던진 뒤 잠깐 쉰다.
            let mumu = sp.behavior == Behavior::Mumu;
            let n = match sp.behavior {
                Behavior::Doto if self.hurt_half() => t::DOTO_FAN_HURT,
                Behavior::Doto => t::DOTO_FAN,
                // 무무(0275 P5): 2단계면 세 갈래.
                Behavior::Mumu if self.roused => 3,
                _ => 1,
            };
            let spread = if mumu {
                t::MUMU_JET_SPREAD
            } else {
                t::DOTO_FAN_SPREAD
            };
            // 무무의 물줄기는 한 줄에 물방울 여럿이 잇달아(뒤의 것은 조금 뒤에서 출발).
            let beads = if mumu { t::MUMU_JET_BEADS } else { 1 };
            for i in 0..n {
                let a = (i as f32 - (n - 1) as f32 * 0.5) * spread;
                let dir = Vec2::from_angle(a).rotate(self.facing);
                for b in 0..beads {
                    let start = self.pos + dir * (self.radius() + t::PROJECTILE_RADIUS + 1.0)
                        - dir * (b as f32 * t::MUMU_JET_GAP);
                    projectiles.push(Projectile {
                        pos: start,
                        prev_pos: start,
                        vel: dir * sp.shot_speed,
                        alive: true,
                        friendly: false,
                        level: 0,
                    });
                }
            }
            events.push(Event::Shoot);
            self.fire_cd = sp.fire_every;
            self.state = if matches!(sp.behavior, Behavior::Doto | Behavior::Mumu) {
                State::Rest { time: sp.rest }
            } else {
                State::Keep
            };
        } else {
            self.state = State::Aim { time };
        }
    }

    /// 소금쟁이(0275 P4): 물 위에서는 빠르고 땅에서는 느리다. 물 칸 가운데 플레이어와 알맞게 떨어진 칸으로 미끄러지고,
    /// 때가 되면(가까우면) 다리를 구르는 예고(`Aim`) 뒤 물결 고리. 방에 물이 없으면 땅에서 거리만 둔다.
    pub(super) fn tick_skate(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        let sp = self.sp();
        if !c.targetable {
            return;
        }
        self.facing = c.dir_to_player;
        let on_water = c.room.water_at(self.pos);
        let speed = self.speed() * if on_water { t::STRIDER_WATER_MUL } else { 1.0 };
        let want = (sp.keep.0 + sp.keep.1) * 0.5;
        let here = self.pos;
        let pp = c.player_pos;
        // 고르는 값: 플레이어와의 거리가 알맞을수록 + 가까운 칸일수록. 플레이어 발밑 칸은 피한다.
        let best = c
            .room
            .water_cells()
            .filter(|w| (*w - pp).length() > sp.keep.0 * 0.6)
            .min_by(|a, b| {
                let score = |w: Vec2| ((w - pp).length() - want).abs() + (w - here).length() * 0.35;
                score(*a).total_cmp(&score(*b))
            });
        let target = match best {
            Some(w) => w,
            None => here - c.dir_to_player * (want - c.dist),
        };
        let to = target - here;
        if to.length() > 2.0 {
            self.pos += to.normalize() * speed.min(to.length() / dt) * dt;
        }
        if c.dist < sp.keep.1 + 20.0 {
            self.fire_cd -= dt;
        }
        if self.fire_cd <= 0.0 {
            self.state = State::Aim { time: 0.0 };
        }
    }

    /// 호박벌(M4-3): 제 꽃(`origin`) 둘레를 돈다. 플레이어가 `trigger` 안이면 때가 될 때마다 돌진(띠)과 꽃가루(원판)를 번갈아.
    /// 꽃에서 너무 멀어지면(쫓다가) 돌아온다.
    pub(super) fn tick_bumble(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        let sp = self.sp();
        self.orbit += t::BEE_ORBIT_SPEED * dt;
        let ring = self.origin + Vec2::from_angle(self.orbit) * t::BEE_ORBIT_R;
        let to = ring - self.pos;
        if to.length() > 1.0 {
            self.pos += to.normalize() * self.speed().min(to.length() / dt) * dt;
        }
        if !c.targetable || c.dist > sp.trigger {
            self.facing = to.normalize_or(self.facing);
            return;
        }
        self.facing = c.dir_to_player;
        self.fire_cd -= dt;
        if self.fire_cd <= 0.0 {
            self.pattern += 1;
            self.state = if self.pattern.is_multiple_of(2) {
                State::Aim { time: 0.0 }
            } else {
                State::Windup { time: 0.0 }
            };
        }
    }
}

/// 소금쟁이 물결 고리의 다 퍼진 반지름(0275 P4): 물 위에서 두드리면 멀리, 땅에서는 짧게. 예고 원판도 이 값.
pub fn ripple_radius(on_water: bool) -> f32 {
    if on_water {
        t::RIPPLE_R
    } else {
        t::RIPPLE_R * t::RIPPLE_LAND_MUL
    }
}
