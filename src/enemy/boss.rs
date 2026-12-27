//! 보스의 상태와 다음 수(0169 R5): 대장(울부짖기)·모모(땅속·튀어나오기)·도토·콩이(버티기)·토끼풀(발 구르기·품기), 다음 수 고르기 `*_next`. 본문은 그대로 옮겼다.

use super::*;

impl Enemy {
    /// 보스의 다가가기: 다음 수를 고르고(`*_next`), 걸어갈 때는 종마다 다르게.
    pub(super) fn tick_boss_approach(&mut self, c: &mut Ctx<'_>) {
        let dt = c.dt;
        let player_pos = c.player_pos;
        let player_targetable = c.targetable;
        let dist = c.dist;
        let dir_to_player = c.dir_to_player;
        let events = &mut *c.events;
        let sp = self.sp();
        if player_targetable {
            self.facing = dir_to_player;
            self.state = match sp.behavior {
                Behavior::Chief => self.chief_next(dist, player_pos),
                Behavior::Momo => self.momo_next(dist, player_pos, events),
                Behavior::Kongi => self.kongi_next(dist),
                Behavior::Clover => self.clover_next(dist, player_pos),
                Behavior::Mumu => self.mumu_next(dist),
                Behavior::Stork => self.stork_next(dist, events),
                Behavior::Beaver => self.beaver_next(dist, c.to_player),
                Behavior::Magpie => self.magpie_next(dist),
                Behavior::Jay => self.jay_next(dist),
                Behavior::Warden => self.warden_next(dist),
                _ => self.doto_next(dist, player_pos),
            };
            if matches!(self.state, State::Approach) {
                if matches!(sp.behavior, Behavior::Magpie | Behavior::Jay) {
                    // 까치(0409): 날아 돌며 거리를 둔다(멀면 다가오고 가까우면 물러나고, 그 사이에선 옆으로 돈다).
                    // 내리꽂기 차례는 시계 `fire_cd`가 — 짝과 번갈아(`World::magpie_tick`이 미룬다).
                    let (near, far) = sp.keep;
                    let side = vec2(-dir_to_player.y, dir_to_player.x) * self.orbit_sign();
                    let dir = if dist < near {
                        -dir_to_player + side * 0.5
                    } else if dist > far {
                        dir_to_player + side * 0.3
                    } else {
                        side
                    };
                    self.pos += dir.normalize_or_zero() * self.speed() * dt;
                    self.fire_cd -= dt;
                } else if sp.behavior == Behavior::Beaver {
                    // 다루(0373): 통나무를 굴릴 차례면 먼저 줄을 맞춘다 — 짧은 축으로 걸어 플레이어와 같은 줄·칸에 선다.
                    let tp = c.to_player;
                    let dir = if self.pattern.is_multiple_of(4) && !beaver_aligned(tp) {
                        if tp.x.abs() <= tp.y.abs() {
                            vec2(tp.x.signum(), 0.0)
                        } else {
                            vec2(0.0, tp.y.signum())
                        }
                    } else {
                        dir_to_player
                    };
                    self.pos += dir * self.speed() * dt;
                } else if sp.behavior == Behavior::Clover {
                    // 토끼풀(0165): 플레이어가 아니라 "고치 앞 자리"로 간다.
                    let to = self.clover_post(player_pos) - self.pos;
                    if to.length() > 3.0 {
                        self.pos += to.normalize() * self.speed() * dt;
                    }
                } else {
                    // 도토는 너무 가까우면 물러난다(던지는 보스).
                    let away = sp.behavior == Behavior::Doto && dist < sp.keep.0;
                    let dir = if away { -dir_to_player } else { dir_to_player };
                    self.pos += dir * self.speed() * dt;
                }
            }
        }
    }

    /// 토끼풀의 발 구르기(0165).
    pub(super) fn tick_thump(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dir_to_player = c.dir_to_player;
        let events = &mut *c.events;
        let sp = self.sp();
        let time = time + dt;
        if player_targetable {
            self.facing = dir_to_player;
        }
        if time >= self.thump_windup() && sp.behavior == Behavior::Beaver {
            // 다루(0373): 꼬리로 물을 친다 — 늘 두 겹(고리 사이에 선다).
            events.push(Event::Slam(self.pos, true));
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() && sp.behavior == Behavior::Warden {
            // 조청 할배(0437): 다리로 찍는다 — 맞는지는 월드가(`warden::Pass::stomps`).
            events.push(Event::Stomp(self.pos));
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() && sp.behavior == Behavior::Jay {
            // 어치(0423): 날개를 털어 볕 든 묻을 자리마다 덩굴 벽을 일으킨다 — 서는 것·눕는 것은 월드가(`jay::Grove`).
            events.push(Event::Raise);
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() && sp.behavior == Behavior::Magpie {
            // 까치(0409): 날개로 한 번 크게 민다 — 미는 쪽은 월드가(둥지에서 바깥으로).
            events.push(Event::Push(self.pos));
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() && sp.behavior == Behavior::Stork {
            // 황새(2장 P4): 날개로 둘레를 쓴다.
            events.push(Event::Sweep(self.pos));
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() && sp.behavior == Behavior::Mumu {
            // 무무(0275 P5): 꼬리로 물을 내리친다 — 2단계면 두 겹.
            events.push(Event::Slam(self.pos, self.roused));
            self.state = State::Rest { time: sp.rest };
        } else if time >= self.thump_windup() {
            events.push(Event::Thump(self.pos));
            self.state = State::Rest { time: sp.rest };
        } else {
            self.state = State::Thump { time };
        }
    }

    /// 토끼풀의 품기(0165).
    pub(super) fn tick_gather(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dir_to_player = c.dir_to_player;
        let events = &mut *c.events;
        let sp = self.sp();
        if sp.behavior == Behavior::Jay {
            self.tick_jay_flit(c, time);
            return;
        }
        if sp.behavior == Behavior::Warden {
            // 조청 할배(0437): 끊을 줄 앞(`goal` — 월드가 `warden::Pass::goal`로 정한다)으로 걸어가 줄을 흔든다. 닿기 전엔 시계가
            // 0에 머문다 — 흔든 시간이 다 차면 끊는 것은 월드가(`world/warden.rs`). 줄이 없어지면(다시 걸렸다·끊겼다) 쉰다.
            let Some(g) = self.goal else {
                self.state = State::Rest { time: sp.rest };
                return;
            };
            let to = g - self.pos;
            self.state = if to.length() > t::WARDEN_CUT_REACH * 0.5 {
                self.facing = to.normalize();
                self.pos += self.facing * self.speed() * 1.5 * dt;
                State::Gather { time: 0.0 }
            } else {
                State::Gather { time: time + dt }
            };
            return;
        }
        if sp.behavior == Behavior::Beaver {
            // 다루의 나무 쓰러뜨리기(0373): 그 자리에 서서 곁의 나무를 갉는다(빈틈 — 맞아도 멈추지 않는다, `armored`).
            // 다 갉으면 겨눈 쪽(네 쪽 가운데 하나)으로 쓰러진다 — 원판 셋 자리를 치고 벽으로 남는 것은 월드가.
            let time = time + dt;
            self.state = if time >= self.gnaw_time() {
                events.push(Event::Fell(self.pos, self.facing));
                State::Rest { time: sp.rest }
            } else {
                State::Gather { time }
            };
            return;
        }
        if sp.behavior == Behavior::Stork {
            // 황새(2장 P4): 둥지로 걸어가 가지를 붙잡는다. 걷는 동안도 붙잡는 동안도 아무것도 하지 않는다 — 빈틈 하나.
            // (외나무에 막혀 못 닿아도 시계는 간다 — 빈틈이 끝없이 길어지지 않게.)
            let to = self.guard.unwrap_or(self.pos) - self.pos;
            if to.length() > 4.0 {
                self.facing = to.normalize();
                self.pos += self.facing * self.speed() * 2.0 * dt;
            }
            let time = time + dt;
            self.state = if time >= t::STORK_GRAB_TIME {
                State::Rest { time: sp.rest }
            } else {
                State::Gather { time }
            };
            return;
        }
        let was = time;
        let time = time + dt;
        // 고치 쪽으로 가서 실을 감는다. 그동안 플레이어를 본다(실을 뻗을 쪽).
        if let Some(g) = self.guard {
            let to = g + vec2(0.0, 14.0) - self.pos;
            if to.length() > 3.0 {
                self.pos += to.normalize() * self.speed() * 1.5 * dt;
            }
        }
        if player_targetable && time < t::CLOVER_THREAD_AT {
            self.aim_toward(dir_to_player, time, dt);
        }
        if was < t::CLOVER_THREAD_AT && time >= t::CLOVER_THREAD_AT {
            events.push(Event::Thread(self.pos, self.facing));
        }
        self.state = if time >= t::CLOVER_GATHER_TIME {
            State::Rest {
                time: sp.rest * 0.5,
            }
        } else {
            State::Gather { time }
        };
    }

    /// 대장의 울부짖기(소환) / 도토의 묻기.
    pub(super) fn tick_howl(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let events = &mut *c.events;
        let sp = self.sp();
        let was = time;
        let time = time + dt;
        if sp.behavior == Behavior::Jay {
            // 어치의 도토리 떨구기(0423): 날아오르자마자 원판 다섯을 차례로 놓고(월드가 — `Event::Acorns`) 다 떨어질 때까지 맴돈다.
            if was <= 0.0 {
                events.push(Event::Acorns);
            }
            let dur = t::JAY_ACORN_GAP * t::JAY_ACORNS as f32;
            self.state = if time >= dur {
                State::Rest { time: sp.rest }
            } else {
                State::Howl { time }
            };
            return;
        }
        if sp.behavior == Behavior::Warden {
            // 조청 할배의 바람(0437): 앞다리를 들고(`WARDEN_GUST_WARN`) 분다 — 미는 것(틈이 있다)은 월드가 이 상태를 보고.
            self.state = if time >= t::WARDEN_GUST_WARN + t::WARDEN_GUST_TIME {
                State::Rest { time: sp.rest }
            } else {
                State::Howl { time }
            };
            return;
        }
        if sp.behavior == Behavior::Magpie {
            // 까치의 잡동사니(0409): 둥지에서 물어 와(`MAGPIE_CARRY_TIME`) 플레이어 둘레에 떨군다 — 떨어질 자리 X 원은 월드가.
            self.state = if time >= t::MAGPIE_CARRY_TIME * self.windup_mul {
                events.push(Event::Branches);
                State::Rest { time: sp.rest }
            } else {
                State::Howl { time }
            };
            return;
        }
        if sp.behavior == Behavior::Stork {
            // 황새의 날갯바람(2장 P4): 날개를 들고(`STORK_GUST_WARN`) 분다 — 미는 것은 월드가 이 상태를 보고(`World::stork_tick`).
            // 바람 끝에 곧장 찌르기.
            self.state = if time >= self.gust_end() {
                State::Windup { time: 0.0 }
            } else {
                State::Howl { time }
            };
            return;
        }
        let doto = sp.behavior == Behavior::Doto;
        let dur = self.windup()
            * if doto {
                t::DOTO_BURY_MUL
            } else {
                t::CHIEF_HOWL_MUL
            };
        if time >= dur {
            if doto {
                events.push(Event::Bury(if self.hurt_half() {
                    t::DOTO_MINES_HURT
                } else {
                    t::DOTO_MINES
                }));
            } else {
                self.summons += 1;
                events.push(Event::Summon);
            }
            self.state = State::Rest { time: sp.rest };
        } else {
            self.state = State::Howl { time };
        }
    }

    /// 모모의 땅속(0046).
    pub(super) fn tick_under(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let to_player = c.to_player;
        let events = &mut *c.events;
        let time = time + dt;
        if time < t::MOMO_DIG_TRACK {
            // 둔덕이 플레이어를 따라온다(걸음보다 느리게).
            if player_targetable {
                let step = t::MOMO_DIG_SPEED * dt;
                self.pos += to_player.clamp_length_max(step);
            }
            self.state = State::Under { time };
        } else if time >= t::MOMO_DIG_TRACK + self.windup() {
            events.push(Event::Pop);
            self.state = State::Pop { time: 0.0 };
        } else {
            self.state = State::Under { time };
        }
    }

    /// 콩이의 버티기(0054).
    pub(super) fn tick_guard(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let player_targetable = c.targetable;
        let dir_to_player = c.dir_to_player;
        let sp = self.sp();
        let time = time + dt;
        if sp.behavior == Behavior::Jay {
            // 어치(0423): 가림막에 매달려 걷어 올린다 — 맞아도 놓지 않는다(`armored`). 다 걷으면 `Event::Pull`.
            self.state = if time >= t::JAY_PULL_TIME * self.windup_mul {
                c.events.push(Event::Pull(self.goal.unwrap_or(self.pos)));
                State::Rest { time: sp.rest }
            } else {
                State::Guard { time }
            };
            return;
        }
        if player_targetable {
            self.facing = dir_to_player;
        }
        self.state = if time >= t::KONGI_GUARD_TIME {
            State::Rest {
                time: sp.rest * 0.5,
            }
        } else {
            State::Guard { time }
        };
    }

    /// 모모의 튀어나오기.
    pub(super) fn tick_pop(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let sp = self.sp();
        let time = time + dt;
        self.state = if time >= t::MOMO_POP_TIME {
            State::Rest { time: sp.rest }
        } else {
            State::Pop { time }
        };
    }

    /// 대장의 다음 수: 체력이 반 아래면 세 번에 한 번 부하를 부르고(두 번까지), 아니면 돌진과 뛰어 찍기를 번갈아.
    /// 멀면 걸어서 다가간다(Approach 그대로).
    pub(super) fn chief_next(&mut self, dist: f32, player_pos: Vec2) -> State {
        let sp = self.sp();
        let hurt = self.hp * 2 <= self.max_hp;
        if hurt && self.summons < t::CHIEF_SUMMONS && self.pattern % 3 == 2 {
            self.pattern += 1;
            return State::Howl { time: 0.0 };
        }
        if self.pattern.is_multiple_of(2) {
            if dist < sp.trigger {
                self.pattern += 1;
                return State::Windup { time: 0.0 };
            }
        } else if dist < sp.trigger * 1.3 {
            self.pattern += 1;
            return State::Crouch {
                time: 0.0,
                target: player_pos,
            };
        }
        State::Approach
    }

    /// 모모의 다음 수(0046). 만날수록 한 수씩 는다:
    /// 1번째 높이 뛰기 ↔ 뒷발 차기, 2번째 + 굴로 숨기, 3번째 + 뛰기를 세 번 이어서.
    /// 2단계(0233)에서는 한 수 앞당긴다: 1번째도 굴로 숨고, 뛰기를 두 번 잇는다(3번째는 그대로 세 번).
    /// 차기는 가까워야, 뛰기는 조금 멀어도 된다. 안 닿으면 걸어서 다가간다.
    pub(super) fn momo_next(
        &mut self,
        dist: f32,
        player_pos: Vec2,
        events: &mut Vec<Event>,
    ) -> State {
        let sp = self.sp();
        let moves = if self.level >= 2 || self.roused { 3 } else { 2 };
        match self.pattern % moves {
            0 if dist < sp.trigger * 1.5 => {
                self.pattern += 1;
                self.chain = if self.level >= 3 {
                    t::MOMO_HOP_CHAIN - 1
                } else if self.roused {
                    1
                } else {
                    0
                };
                State::Crouch {
                    time: 0.0,
                    target: player_pos,
                }
            }
            1 if dist < sp.trigger => {
                self.pattern += 1;
                State::Windup { time: 0.0 }
            }
            2 => {
                self.pattern += 1;
                events.push(Event::Dig);
                State::Under { time: 0.0 }
            }
            _ => State::Approach,
        }
    }

    /// 도토의 다음 수(0052): 부채꼴 던지기 → 높이 뛰기 → 도토리 묻기를 돈다.
    /// 던지기는 멀어도(유지 거리 끝까지), 뛰기는 조금 멀어도 된다. 묻기는 거리와 상관없이. 안 되면 거리를 맞춘다.
    pub(super) fn doto_next(&mut self, dist: f32, player_pos: Vec2) -> State {
        let sp = self.sp();
        match self.pattern % 3 {
            0 if dist < sp.keep.1 * 1.3 => {
                self.pattern += 1;
                State::Aim { time: 0.0 }
            }
            1 if dist < sp.trigger * 1.5 => {
                self.pattern += 1;
                State::Crouch {
                    time: 0.0,
                    target: player_pos,
                }
            }
            2 => {
                self.pattern += 1;
                State::Howl { time: 0.0 }
            }
            _ => State::Approach,
        }
    }

    /// 콩이의 다음 수(0054): 구르기 ↔ 웅크려 버티기. 구르기는 거리 안에서, 버티기는 가까이 걸어온 뒤. 아니면 걸어온다.
    pub(super) fn kongi_next(&mut self, dist: f32) -> State {
        let sp = self.sp();
        match self.pattern % 2 {
            0 if dist < sp.trigger => {
                self.pattern += 1;
                self.chain = self.kongi_bounces();
                State::Windup { time: 0.0 }
            }
            1 if dist < t::KONGI_GUARD_NEAR => {
                self.pattern += 1;
                State::Guard { time: 0.0 }
            }
            _ => State::Approach,
        }
    }

    pub(super) fn kongi_bounces(&self) -> u32 {
        if self.hurt_half() {
            t::KONGI_BOUNCES_HURT
        } else {
            t::KONGI_BOUNCES
        }
    }

    /// 토끼풀의 다음 수(0165): 반 아래면 한 번 품기. 아니면 발 구르기 → 높이 뛰기(조금 멀어도) → 가까우면 두 번 차기를 돈다.
    /// 수가 안 되면 고치 앞 자리로 간다.
    pub(super) fn clover_next(&mut self, dist: f32, player_pos: Vec2) -> State {
        let sp = self.sp();
        if self.hurt_half() && self.summons == 0 {
            self.summons = 1;
            return State::Gather { time: 0.0 };
        }
        match self.pattern % 3 {
            0 => {
                self.pattern += 1;
                State::Thump { time: 0.0 }
            }
            1 if dist < sp.trigger * 1.5 => {
                self.pattern += 1;
                State::Crouch {
                    time: 0.0,
                    target: player_pos,
                }
            }
            2 => {
                self.pattern += 1;
                if dist < t::CLOVER_KICK_NEAR * 1.5 {
                    self.chain = t::CLOVER_KICKS - 1;
                    State::Windup { time: 0.0 }
                } else {
                    State::Approach
                }
            }
            _ => State::Approach,
        }
    }

    /// 토끼풀이 서려는 자리: 고치 가운데에서 플레이어 쪽으로 `CLOVER_GUARD_DIST`. 고치가 없으면 플레이어 쪽.
    pub(super) fn clover_post(&self, player_pos: Vec2) -> Vec2 {
        match self.guard {
            Some(g) => g + (player_pos - g).normalize_or(vec2(0.0, 1.0)) * t::CLOVER_GUARD_DIST,
            None => player_pos,
        }
    }

    /// 황새의 날갯바람이 끝나는 때(날개 들기 + 불기, 반 아래면 길다).
    pub fn gust_end(&self) -> f32 {
        t::STORK_GUST_WARN
            + if self.roused {
                t::STORK_GUST_TIME_ROUSED
            } else {
                t::STORK_GUST_TIME
            }
    }

    /// 황새가 지금 바람을 부는 중이면 미는 쪽(날갯바람 — 날개를 다 든 뒤부터).
    pub fn gusting(&self) -> Option<Vec2> {
        match self.state {
            State::Howl { time }
                if self.sp().behavior == Behavior::Stork && time >= t::STORK_GUST_WARN =>
            {
                Some(self.facing.normalize_or(vec2(1.0, 0.0)))
            }
            _ => None,
        }
    }

    /// 황새의 다음 수(2장 P4): 부리 찌르기(가까이) → 날개 쓸기(더 가까이) → 날갯바람(어디서든, 끝에 찌르기) → 가지 떨구기를 돈다.
    /// 반 아래면 `STORK_GRAB_EVERY`번마다 둥지로 가지를 붙잡으러 간다(한 수로 센다). 수가 안 되면 걸어온다.
    pub(super) fn stork_next(&mut self, dist: f32, events: &mut Vec<Event>) -> State {
        let sp = self.sp();
        // 둥지 붙잡기는 수를 `STORK_GRAB_EVERY`번 낸 자리마다 한 번(`summons` = 붙잡으러 간 때의 수 번호).
        if self.roused
            && self.guard.is_some()
            && self.pattern > 0
            && self.pattern.is_multiple_of(t::STORK_GRAB_EVERY)
            && self.summons != self.pattern
        {
            self.summons = self.pattern;
            return State::Gather { time: 0.0 };
        }
        match self.pattern % 4 {
            0 if dist < sp.trigger * 1.4 => {
                self.pattern += 1;
                State::Windup { time: 0.0 }
            }
            1 if dist < t::STORK_SWEEP_NEAR => {
                self.pattern += 1;
                State::Thump { time: 0.0 }
            }
            1 if dist >= t::STORK_SWEEP_NEAR * 2.0 => {
                // 멀리 물러나 있으면 쓸기는 건너뛴다(쫓아가 쓸지 않는다).
                self.pattern += 1;
                State::Approach
            }
            2 => {
                self.pattern += 1;
                State::Howl { time: 0.0 }
            }
            3 => {
                self.pattern += 1;
                events.push(Event::Branches);
                State::Rest { time: sp.rest }
            }
            _ => State::Approach,
        }
    }

    /// 조청 할배의 다음 수(0437): 끊을 줄이 정해졌으면(`goal`) 끊으러 가고, 아니면 줄 쏘기 → 찍기(가까울 때) → 줄 쏘기 → 바람을 돈다.
    /// 줄은 멀어도 닿는 데까지(`WARDEN_ROPE_REACH`), 찍기는 가까워야 — 멀면 건너뛴다(쫓아가 찍지 않는다).
    pub(super) fn warden_next(&mut self, dist: f32) -> State {
        if self.goal.is_some() {
            return State::Gather { time: 0.0 };
        }
        let near = t::WARDEN_STOMP_R * 1.5;
        let step = self.pattern % 4;
        self.pattern += 1;
        match step {
            1 if dist < near => State::Thump { time: 0.0 },
            3 => State::Howl { time: 0.0 },
            _ if dist < t::WARDEN_ROPE_REACH => State::Aim { time: 0.0 },
            _ => State::Approach,
        }
    }

    /// 까치의 다음 수(0409): 내리꽂기 → 잡동사니 떨구기 → 내리꽂기 → 날개로 밀기(가까이)를 돈다. 내리꽂기는 제 차례
    /// (`fire_cd`가 다 됐을 때 — 짝과 번갈아, 월드가 미룬다)에만, 아니면 날아 돌며 기다린다. 둘이 함께는 월드가 둘을 한꺼번에
    /// 겨누게 한다(`World::magpie_tick`).
    pub(super) fn magpie_next(&mut self, dist: f32) -> State {
        let sp = self.sp();
        match self.pattern % 4 {
            0 | 2 if self.fire_cd <= 0.0 && dist < sp.trigger => {
                self.pattern += 1;
                self.fire_cd = sp.fire_every;
                State::Windup { time: 0.0 }
            }
            1 => {
                self.pattern += 1;
                State::Howl { time: 0.0 }
            }
            3 if dist < t::MAGPIE_PUSH_NEAR => {
                self.pattern += 1;
                State::Thump { time: 0.0 }
            }
            3 if dist >= t::MAGPIE_PUSH_NEAR * 1.8 => {
                // 멀리 있으면 밀기는 건너뛴다(쫓아가 밀지 않는다).
                self.pattern += 1;
                State::Approach
            }
            _ => State::Approach,
        }
    }

    /// 어치의 다음 수(0423): 낮은 활강 → 도토리 떨구기 → 내려앉아 묻기 → 덩굴 일으키기 → 가림막 걷기 → 내려앉아 묻기를 돈다.
    /// 활강은 제 시계(`fire_cd`)가 됐을 때만, 아니면 날아 돌며 기다린다. 걷을 가림막(`goal` — 월드가 적는다)이 없으면 걷기는
    /// 건너뛴다. 내려앉을 자리(`origin`)도 월드가 적는다 — 반 아래면 싹 튼 자리만(`World::grove_aim`).
    pub(super) fn jay_next(&mut self, dist: f32) -> State {
        let sp = self.sp();
        self.rolled = false;
        match self.pattern % 6 {
            0 if self.fire_cd <= 0.0 && dist < sp.trigger => {
                self.pattern += 1;
                self.fire_cd = sp.fire_every;
                State::Windup { time: 0.0 }
            }
            1 => {
                self.pattern += 1;
                State::Howl { time: 0.0 }
            }
            2 | 5 => {
                self.pattern += 1;
                self.chain = 0;
                State::Gather { time: 0.0 }
            }
            3 => {
                self.pattern += 1;
                State::Thump { time: 0.0 }
            }
            4 if self.goal.is_some() => {
                self.pattern += 1;
                self.chain = 1;
                State::Gather { time: 0.0 }
            }
            4 => {
                self.pattern += 1;
                State::Approach
            }
            _ => State::Approach,
        }
    }

    /// 어치가 그늘이 눕힌 덩굴을 들여다보러 `at`으로 날아 내려온다(0423, `World::jay_look` — 닿으면 `JAY_LAND_LOOK` 빈틈).
    pub fn jay_look(&mut self, at: Vec2) {
        self.origin = at;
        self.chain = 2;
        self.rolled = false;
        self.state = State::Gather { time: 0.0 };
    }

    /// 어치가 날아간다(0423, `State::Gather`): `chain` 0이면 내려앉을 자리(`origin`)로 — 닿으면 묻고(`Event::Cache`) 내려앉는다
    /// (`JAY_PERCH` 빈틈), 1이면 걷을 가림막(`goal`)으로 — 닿으면 매달린다(`State::Guard`), 2면 그늘이 눕힌 덩굴(`origin`)로 —
    /// 내려앉아 들여다본다(`JAY_LAND_LOOK`). `JAY_FLIT_MAX`초 안에 못 닿으면 그 자리에서.
    fn tick_jay_flit(&mut self, c: &mut Ctx<'_>, time: f32) {
        let dt = c.dt;
        let pull = self.chain == 1;
        let to = if pull {
            self.goal.unwrap_or(self.origin)
        } else {
            self.origin
        };
        let d = to - self.pos;
        let step = self.speed() * t::JAY_FLIT_MUL * dt;
        if d.length() > step {
            self.facing = d.normalize();
            self.pos += self.facing * step;
        } else {
            self.pos = to;
        }
        let time = time + dt;
        let there = self.pos.distance(to) <= t::JAY_ARRIVE;
        if !there && time < t::JAY_FLIT_MAX {
            self.state = State::Gather { time };
            return;
        }
        self.vel = Vec2::ZERO;
        self.state = match self.chain {
            1 => State::Guard { time: 0.0 },
            // 그늘이 눕힌 덩굴을 들여다본다(`World::jay_look`) — 묻지 않는다.
            2 => State::Down {
                time: t::JAY_LAND_LOOK,
            },
            _ => {
                c.events.push(Event::Cache(self.pos));
                State::Down { time: t::JAY_PERCH }
            }
        };
        self.chain = 0;
    }

    /// 날아 도는 쪽(+1 시계 반대, -1 시계) — 둘이 같은 쪽으로 겹쳐 돌지 않게 종마다 반대로.
    fn orbit_sign(&self) -> f32 {
        if self.kind == Kind::Mori {
            -1.0
        } else {
            1.0
        }
    }

    /// 다루가 나무를 갉는 시간(0373 — 빈틈, 반 아래면 짧다).
    pub fn gnaw_time(&self) -> f32 {
        t::BEAVER_GNAW * self.windup_mul
    }

    /// 다루의 다음 수(0373): 통나무 굴리기(같은 줄·칸에 서야 — 못 맞추면 걷는다) → 갉아 돌진(가까이) → 나무 쓰러뜨리기
    /// (가까이) → 꼬리 물결(어디서든)을 돈다. 수를 낼 자리를 `BEAVER_SEEK`초 못 찾으면 건너뛴다(물 찬 마당에서 줄이 안 맞을 때).
    /// 굴리기·쓰러뜨리기는 네 쪽 가운데 플레이어 쪽으로(`beaver_axis`).
    pub(super) fn beaver_next(&mut self, dist: f32, to_player: Vec2) -> State {
        let sp = self.sp();
        self.summons += 1;
        let axis = beaver_axis(to_player);
        let next = match self.pattern % 4 {
            0 if beaver_aligned(to_player) && dist < t::BEAVER_ROLL_RANGE => {
                self.facing = axis;
                Some(State::Aim { time: 0.0 })
            }
            1 if dist < sp.trigger => Some(State::Windup { time: 0.0 }),
            2 if dist < t::BEAVER_FELL_NEAR => {
                self.facing = axis;
                Some(State::Gather { time: 0.0 })
            }
            3 => Some(State::Thump { time: 0.0 }),
            _ => None,
        };
        match next {
            Some(st) => {
                self.pattern += 1;
                self.summons = 0;
                st
            }
            None => {
                if self.summons as f32 * t::TICK_DT > t::BEAVER_SEEK {
                    self.pattern += 1;
                    self.summons = 0;
                }
                State::Approach
            }
        }
    }

    /// 무무의 다음 수(0275 P5): 물줄기 뿜기(멀어도) → 미끄러져 돌진(조금 멀어도) → 꼬리로 물 내리치기(가까이 와서)를 돈다.
    /// 2단계면 물줄기가 세 갈래(`tick_aim`), 돌진이 두 번(`chain`), 물결이 두 겹(`tick_thump`). 눈이 멀어 땅속의 플레이어는
    /// 못 찾는다 — `tick_boss_approach`가 노릴 수 없으면 아무것도 고르지 않는다.
    pub(super) fn mumu_next(&mut self, dist: f32) -> State {
        let sp = self.sp();
        match self.pattern % 3 {
            0 if dist < t::MUMU_JET_RANGE => {
                self.pattern += 1;
                State::Aim { time: 0.0 }
            }
            1 if dist < sp.trigger * 1.6 => {
                self.pattern += 1;
                self.chain = if self.roused { 1 } else { 0 };
                State::Windup { time: 0.0 }
            }
            2 if dist < t::MUMU_SLAM_NEAR => {
                self.pattern += 1;
                State::Thump { time: 0.0 }
            }
            _ => State::Approach,
        }
    }
}

/// 네 쪽 가운데 `v`에 가장 가까운 쪽(다루의 통나무·나무는 곧은 줄로만, 0373).
pub fn beaver_axis(v: Vec2) -> Vec2 {
    if v.x.abs() >= v.y.abs() {
        vec2(v.x.signum(), 0.0)
    } else {
        vec2(0.0, v.y.signum())
    }
}

/// 같은 줄·칸에 섰나(통나무가 닿는다).
pub fn beaver_aligned(v: Vec2) -> bool {
    v.x.abs().min(v.y.abs()) < t::BEAVER_ALIGN
}
