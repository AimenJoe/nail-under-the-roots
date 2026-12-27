//! 잡몹의 돌격 상태(0169 R5): 다가가기 → 예고 → 돌진 → 쉼, 경직. 본문은 `Enemy::update`에서 그대로 옮겼다.

use super::*;

impl Enemy {
    /// 경직: 끝나면 제자리 상태로.
    pub(super) fn tick_stunned(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let time = time - dt;
        if time <= 0.0 {
            self.state = self.idle_state();
        } else {
            self.state = State::Stunned { time };
        }
    }

    /// 잡몹의 다가가기: 거리 안이면 예고로.
    pub(super) fn tick_approach(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dist = c.dist;
        let dir_to_player = c.dir_to_player;
        let sp = self.sp();
        if player_targetable {
            if self.kind == Kind::Longhorn {
                // 하늘소(0385): 느리게 돌아선다 — 옆·뒤로 돌아 들 틈. 앞을 본 뒤에야 다가와 민다.
                self.facing = turn_toward(self.facing, dir_to_player, t::LONGHORN_TURN * dt);
                if self.facing.dot(dir_to_player) < 0.9 {
                    return;
                }
            } else {
                self.facing = dir_to_player;
            }
            if dist < sp.trigger {
                if sp.behavior == Behavior::Darter {
                    self.chain = t::SHREW_BITES - 1;
                }
                self.state = State::Windup { time: 0.0 };
            } else {
                self.pos += dir_to_player * self.speed() * dt;
            }
        }
    }

    /// 예고: 끝나면 돌진.
    pub(super) fn tick_windup(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dir_to_player = c.dir_to_player;
        let events = &mut *c.events;
        let time = time + dt;
        if player_targetable {
            self.aim_toward(dir_to_player, time, dt);
        }
        // 돌진 띠(2026-11-07): 겨눈 쪽이 바뀌는 동안 몸이 닿는 때를 다시 잰다 — 돌진을 시작하면 그대로 굳는다.
        let (eta, len) = self.lane_eta_to(c.room, c.player_pos);
        self.lane_eta = eta;
        self.lane_len = len;
        if time >= self.windup() {
            self.lane_dir = self.facing;
            self.state = State::Charge {
                time: 0.0,
                dir: self.facing,
            };
            events.push(Event::Charge);
        } else {
            self.state = State::Windup { time };
        }
    }

    /// 돌진: 벽·시간이 다하면 쉼(콩이는 튕김).
    pub(super) fn tick_charge(&mut self, c: &mut Ctx<'_>, time: f32, dir: Vec2) {
        let dt = c.dt;
        let player_pos = c.player_pos;
        let room = c.room;
        let events = &mut *c.events;
        let sp = self.sp();
        let time = time + dt;
        let from = self.pos;
        self.pos += dir * sp.dash_speed * dt;
        let r = self.radius();
        let dur = if sp.behavior == Behavior::Momo {
            t::MOMO_KICK_TIME
        } else {
            sp.dash_time
        };
        let before = self.pos;
        let hit_wall = room.sweep_circle(from, &mut self.pos, r);
        if hit_wall && sp.behavior == Behavior::Kongi && self.chain > 0 {
            // 콩이: 벽에 튕긴다(반사 + 플레이어 쪽으로 조금 꺾기). 다 튕기면 아래처럼 어질어질.
            self.chain -= 1;
            let n = (self.pos - before).normalize_or(-dir);
            let bounced = dir - 2.0 * dir.dot(n) * n;
            let aim = (player_pos - self.pos).normalize_or(bounced);
            let new_dir = (bounced * (1.0 - t::KONGI_BOUNCE_AIM) + aim * t::KONGI_BOUNCE_AIM)
                .normalize_or(bounced);
            self.facing = new_dir;
            events.push(Event::WallHit);
            self.state = State::Charge { time, dir: new_dir };
        } else if hit_wall
            && (matches!(sp.behavior, Behavior::Beetle | Behavior::Bumble)
                || self.kind == Kind::Wasp)
        {
            // 풍뎅이는 벽에 박으면 뒤집히고, 호박벌은 박힌다(M4-3).
            self.state = State::Down {
                time: self.down_time(),
            };
            self.flash = t::HIT_FLASH;
            events.push(Event::WallHit);
        } else if hit_wall {
            self.state = State::Rest { time: sp.wall_rest };
            self.flash = t::HIT_FLASH;
            events.push(Event::WallHit);
        } else if time >= dur
            && matches!(
                sp.behavior,
                Behavior::Darter | Behavior::Clover | Behavior::Mumu
            )
            && self.chain > 0
        {
            // 뒤쥐: 곧바로 다시 겨눠 한 번 더 문다(예고는 짧게). 토끼풀도 둘째 차기(0165).
            self.chain -= 1;
            let skip = if self.kind == Kind::Mantis {
                t::MANTIS_REAIM
            } else if sp.behavior == Behavior::Mumu {
                t::MUMU_SLIDE_REAIM
            } else if sp.behavior == Behavior::Clover {
                t::CLOVER_KICK_REAIM
            } else {
                t::SHREW_REAIM
            };
            self.state = State::Windup {
                time: self.windup() * (1.0 - skip),
            };
        } else if time >= dur && sp.behavior == Behavior::Bumble {
            // 호박벌(M4-3): 돌진 끝에 꽃줄기·풀에 박힌다 — 늘(`regions.md` "돌진 뒤 꽃줄기에 박혀 1.5초 어질").
            self.state = State::Down { time: t::BEE_STUCK };
            events.push(Event::WallHit);
        } else if time >= dur && self.kind == Kind::Mantis {
            // 사마귀(0422): 둘째 베기 뒤 뒷걸음질 — 벤 쪽에서 곧게 물러난다(가재의 꼬리 튀기와 같은 상태, 제 수치).
            self.chain = 0;
            self.state = State::Flip {
                time: 0.0,
                dir: -dir,
            };
        } else if time >= dur {
            self.chain = 0;
            self.state = State::Rest { time: sp.rest };
        } else {
            self.state = State::Charge { time, dir };
        }
    }

    /// 쉼: 끝나면 제자리 상태로.
    pub(super) fn tick_rest(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let sp = self.sp();
        // 2단계 보스(0233)는 쉬는 시간이 빨리 지난다.
        let time = time - dt * if self.roused { t::BOSS_P2_REST } else { 1.0 };
        self.state = if time <= 0.0 {
            idle_of(sp.behavior)
        } else {
            State::Rest { time }
        };
    }

    /// 가재의 꼬리 튀기(0275 P4): `dir`로 곧게 빠르게 물러난다. 벽에 박히면 오래 어질어질 — 벽 쪽으로 몰아 치는 적.
    pub(super) fn tick_flip(&mut self, c: &mut Ctx<'_>, time: f32, dir: Vec2) {
        let dt = c.dt;
        let time = time + dt;
        // 사마귀의 뒷걸음질(0422)도 같은 상태 — 느리고 짧게, 벽 멈칫도 짧게.
        let (speed, dur, rest, stun) = if self.kind == Kind::Mantis {
            (
                t::MANTIS_BACK_SPEED,
                t::MANTIS_BACK_TIME,
                t::MANTIS_BACK_REST,
                t::MANTIS_WALL_STUN,
            )
        } else {
            (
                t::CRAY_FLIP_SPEED,
                t::CRAY_FLIP_TIME,
                t::CRAY_FLIP_REST,
                t::CRAY_WALL_STUN,
            )
        };
        // 처음이 가장 빠르고 끝으로 갈수록 느려진다(물을 한 번 차고 미끄러진다).
        let k = (time / dur).min(1.0);
        self.pos += dir * speed * (1.0 - k * 0.7) * dt;
        let r = self.radius();
        if c.room.resolve_circle(&mut self.pos, r) {
            self.flash = t::HIT_FLASH;
            c.events.push(Event::WallHit);
            self.state = State::Stunned { time: stun };
        } else if time >= dur {
            self.state = State::Rest { time: rest };
        } else {
            self.state = State::Flip { time, dir };
        }
    }

    /// 뒤집힘·박힘(M4-3): 버둥대다 일어난다. 호박벌은 다시 꽃 둘레로(다음 수까지 조금 쉰다).
    pub(super) fn tick_down(&mut self, c: &mut Ctx<'_>, time: f32) {
        let time = time - c.dt;
        if time > 0.0 {
            self.state = State::Down { time };
            return;
        }
        let sp = self.sp();
        self.fire_cd = sp.fire_every;
        self.state = State::Rest { time: sp.rest };
    }
}

/// `from`을 `to` 쪽으로 많아야 `step` 라디안 돌린다(둘 다 단위 벡터, 0이면 `to`).
fn turn_toward(from: Vec2, to: Vec2, step: f32) -> Vec2 {
    if from == Vec2::ZERO {
        return to;
    }
    let a = from.y.atan2(from.x);
    let b = to.y.atan2(to.x);
    let mut d = b - a;
    while d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    while d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    let a = a + d.clamp(-step, step);
    vec2(a.cos(), a.sin())
}
