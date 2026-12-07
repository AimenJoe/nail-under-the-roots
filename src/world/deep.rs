//! 가장 깊은 곳(0162·0263, 0307 R46): 할매·매듭·당기기(`Deep`·`Pull`·`Sweep`)와 `deep_tick`·`deep_hit`.

use super::*;

/// 가장 깊은 곳의 실매듭(0162): 할매와 실로 이어진 매듭. 발톱으로 끊는다. 감기면 가장 가까운 매듭이 다시 조여진다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knot {
    pub pos: Vec2,
    pub hp: i32,
    pub cut: bool,
    /// 맞은 직후 떨림(초).
    pub shake: f32,
    /// 같은 공격 번호로 두 번 맞지 않게.
    last_hit_by: u32,
}

/// 할매의 당기기 한 번(0162): 가운데에서 `dir`로 실이 뻗는다. 예고(`DEEP_PULL_WINDUP`) 뒤 `DEEP_PULL_TIME` 동안 뻗은 채.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pull {
    pub dir: Vec2,
    pub len: f32,
    pub time: f32,
    /// 부채꼴 세 가닥(0263, 매듭 하나를 끊은 뒤).
    pub fan: bool,
    /// 마지막 굵은 실(0263): 셋째 매듭 뒤, 받아쳐야 풀린다.
    pub big: bool,
    /// 뻗는 틱에 판정을 한 번만.
    pub judged: bool,
    /// 받아쳐 끊겼다(남은 시간 동안 끊긴 실을 그린다).
    pub snapped: bool,
    /// 굵은 실의 끝이 닿기 `STRIKE_CUE_LEAD` 전 번쩍·'팅'을 냈다(한 번만).
    pub cued: bool,
    /// 받아친 굵은 실이 할매에게 되돌아가는 중: 끝의 남은 거리(px, 사장 2026-12-04 "튕기면 되돌아가도록").
    /// 0에 닿으면 다 풀린다.
    pub back: Option<f32>,
}

impl Pull {
    /// 예고 길이: 굵은 실은 더 길게(받아칠 때를 잡게).
    pub fn windup(&self) -> f32 {
        if self.big {
            t::DEEP_FINAL_WINDUP
        } else {
            t::DEEP_PULL_WINDUP
        }
    }

    /// 실의 반폭.
    pub fn width(&self) -> f32 {
        if self.big {
            t::DEEP_FINAL_W
        } else {
            t::DEEP_THREAD_W
        }
    }

    /// 예고 뒤 실이 뻗어 있는 시간. 굵은 실은 끝이 `DEEP_FINAL_SPEED`로 눈에 보이게 다가와 끝까지 간 뒤 잠깐 남는다
    /// (사장 2026-12-04 "실이 실제로 보여야함. 너무 순식간에 공격해서 패링이 거의 불가능함"). 다른 실은 예전대로.
    pub fn span(&self) -> f32 {
        if self.big {
            self.len / t::DEEP_FINAL_SPEED + t::DEEP_PULL_TIME
        } else {
            t::DEEP_PULL_TIME
        }
    }

    /// 실 끝이 할매에서 뻗어 나간 거리(예고 동안 0).
    pub fn reach(&self) -> f32 {
        if let Some(left) = self.back {
            return left;
        }
        let since = (self.time - self.windup()).max(0.0);
        if self.big {
            (since * t::DEEP_FINAL_SPEED).min(self.len)
        } else {
            self.len * (since / t::DEEP_PULL_TIME * 4.0).min(1.0)
        }
    }

    /// 굵은 실의 끝이 `at`(몸 반지름 `r`)에 닿기까지 남은 시간(초, 이미 지났으면 0 아래 — 뻗은 실 몸에 들어선 것).
    /// 줄 밖이면 None.
    pub fn arrival(&self, center: Vec2, at: Vec2, r: f32) -> Option<f32> {
        let to = at - center;
        let along = to.dot(self.dir);
        let side = (to - self.dir * along).length();
        if !self.big || side > r + self.width() || along <= 0.0 || along - r > self.len {
            return None;
        }
        let hit_at = (along - r).max(0.0);
        let left =
            (hit_at - self.reach()) / t::DEEP_FINAL_SPEED + (self.windup() - self.time).max(0.0);
        Some(left)
    }

    /// 가닥들의 방향(부채꼴이면 셋).
    pub fn dirs(&self) -> Vec<Vec2> {
        if self.fan {
            [-t::DEEP_FAN_SPREAD, 0.0, t::DEEP_FAN_SPREAD]
                .iter()
                .map(|a| Vec2::from_angle(*a).rotate(self.dir))
                .collect()
        } else {
            vec![self.dir]
        }
    }
}

/// 둘째 매듭 뒤 할매 둘레를 도는 실(0263): 한쪽 끝은 할매, 바늘처럼 반 바퀴를 쓴다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sweep {
    /// 시작 각(라디안)과 도는 쪽(+1/-1).
    pub from: f32,
    pub turn: f32,
    pub time: f32,
}

impl Sweep {
    /// 지금 각. 예고 동안은 시작 각에 머문다.
    pub fn angle(&self) -> f32 {
        let k = ((self.time - t::DEEP_SWEEP_WINDUP) / t::DEEP_SWEEP_TIME).clamp(0.0, 1.0);
        self.from + self.turn * std::f32::consts::PI * k
    }

    pub fn active(&self) -> bool {
        self.time >= t::DEEP_SWEEP_WINDUP
    }
}

/// 가장 깊은 곳(0162): 할매는 때릴 수 없고, 매듭 셋을 끊으면 놓아준다. 세 번 감기면 실에 잠긴다(쉼터로).
/// 0263(사장 "마지막 누룩할매 전투는 좀 밍밍해"): 매듭마다 단계가 바뀐다 — 첫 매듭 뒤 부채꼴 세 가닥 + 바닥 실 그물 +
/// 길의 주인(도토)의 실 그림자, 둘째 매듭 뒤 둘레를 쓰는 실 + 어둠 + 콩이의 그림자, 셋째 매듭 뒤 가장 굵은 실 하나 —
/// 받아쳐야 풀린다.
#[derive(Debug, Clone, PartialEq)]
pub struct Deep {
    pub center: Vec2,
    pub knots: Vec<Knot>,
    pub time: f32,
    pub pull: Option<Pull>,
    pub next_pull: f32,
    pub wraps: u32,
    /// 감겨 있는 남은 시간(> 0이면 움직이지도 때리지도 못하고 가운데로 끌려간다).
    pub wrapped: f32,
    /// 셋 다 끊은 뒤 흐른 시간(엔딩까지 `DEEP_DONE_DELAY`). None = 아직.
    pub done_t: Option<f32>,
    /// 실에 잠겼다(앱이 쉼터로).
    pub asleep: bool,
    /// 감긴 뒤 한 번 알려 준 힌트.
    hinted: bool,
    /// 방금 당기기가 2단계의 둘째(곧바로 오는) 당기기로 예약됐다(0233).
    echo: bool,
    /// 둘레를 쓰는 실(0263, 둘째 매듭 뒤).
    pub sweep: Option<Sweep>,
    next_sweep: f32,
    /// 셋 다 끊었다 — 마지막 굵은 실을 받아쳐야 풀린다(0263).
    pub last_thread: bool,
}

impl Deep {
    pub fn new(center: Vec2) -> Self {
        // 매듭 셋: 할매 앞쪽(아래) 반원에, 플레이어가 서는 자리를 비워 둔다.
        let knots = [-0.78f32, 0.0, 0.78]
            .iter()
            .map(|a| {
                let ang = std::f32::consts::FRAC_PI_2 + a;
                Knot {
                    pos: center + vec2(ang.cos() * 92.0, ang.sin() * 52.0),
                    hp: t::DEEP_KNOT_HP,
                    cut: false,
                    shake: 0.0,
                    last_hit_by: 0,
                }
            })
            .collect();
        Self {
            center,
            knots,
            time: 0.0,
            pull: None,
            next_pull: t::DEEP_PULL_EVERY,
            wraps: 0,
            wrapped: 0.0,
            done_t: None,
            asleep: false,
            hinted: false,
            echo: false,
            sweep: None,
            next_sweep: t::DEEP_SWEEP_EVERY,
            last_thread: false,
        }
    }

    pub fn cut_count(&self) -> usize {
        self.knots.iter().filter(|k| k.cut).count()
    }

    pub fn all_cut(&self) -> bool {
        self.knots.iter().all(|k| k.cut)
    }

    /// 당기기 사이: 끊은 매듭마다 짧아진다.
    fn pull_every(&self) -> f32 {
        (t::DEEP_PULL_EVERY - t::DEEP_PULL_STEP * self.cut_count() as f32).max(1.2)
    }
}

impl World {
    /// 가장 깊은 곳(0162) 한 틱: 당기기 예고 → 뻗기(판정 한 번) → 감김, 매듭 떨림, 셋 다 끊으면 엔딩, 세 번 감기면 잠.
    pub(super) fn deep_tick(&mut self, dt: f32) {
        let Some(d) = self.deep.as_mut() else {
            return;
        };
        d.time += dt;
        for k in &mut d.knots {
            k.shake = (k.shake - dt).max(0.0);
        }
        if let Some(was) = d.done_t {
            // 놓아주기(0163): 셋 다 끊긴 뒤 할매의 남은 실이 풀리고 흰 꽃잎이 날린다, 빛이 커진다. 그 뒤 엔딩.
            let now = was + dt;
            let fire = was < t::DEEP_DONE_DELAY && now >= t::DEEP_DONE_DELAY;
            d.done_t = Some(if fire { f32::MAX } else { now });
            let c = d.center;
            self.deep_release_fx(c, was, now);
            if fire {
                self.adv.events.push(crate::adventure::AdvEvent::DeepDone);
            }
            return;
        }
        if d.asleep {
            return;
        }
        // 감겨 있다: 가운데로 끌려간다.
        if d.wrapped > 0.0 {
            d.wrapped -= dt;
            let to = d.center + vec2(0.0, 30.0) - self.player.pos;
            if to.length() > 4.0 {
                let step = to.normalize() * t::DEEP_PULL_SPEED * dt;
                self.player.pos += step.clamp_length_max(to.length());
            }
            if d.wrapped <= 0.0 {
                d.wrapped = 0.0;
                if d.wraps >= t::DEEP_WRAPS {
                    d.asleep = true;
                    self.adv.events.push(crate::adventure::AdvEvent::DeepSleep);
                }
            }
            return;
        }
        // 둘째 매듭 뒤(0263): 어둠이 내려앉고(Naïl 둘레만 밝다), 실이 할매 둘레를 쓴다.
        let phase = d.cut_count();
        if phase >= 2 && !d.last_thread {
            self.juice.gloom.amount = (self.juice.gloom.amount + dt * 0.25).min(t::DEEP_GLOOM);
        } else if d.last_thread {
            // 마지막 굵은 실은 할매에서 Naïl까지 보여야 한다(사장 2026-12-04) — 어둠이 걷힌다.
            self.juice.gloom.amount = (self.juice.gloom.amount - dt * 0.5).max(0.0);
        }
        self.juice.gloom.at = self.player.pos;
        self.juice.gloom.radius = t::DEEP_GLOOM_RADIUS;
        let center = d.center;
        let mut caught_by = None;
        if phase >= 2 && !d.last_thread {
            match d.sweep.as_mut() {
                None => {
                    d.next_sweep -= dt;
                    if d.next_sweep <= 0.0 {
                        let to = self.player.pos - center;
                        // Naïl의 조금 옆에서 시작해 Naïl 쪽으로 쓴다 — 예고를 보고 뛰거나 파고들 틈.
                        let turn = if rand::gen_range(0, 2) == 0 {
                            1.0
                        } else {
                            -1.0
                        };
                        d.sweep = Some(Sweep {
                            from: to.y.atan2(to.x) - turn * 0.9,
                            turn,
                            time: 0.0,
                        });
                    }
                }
                Some(sw) => {
                    let before = sw.angle();
                    sw.time += dt;
                    let now = sw.angle();
                    if sw.active() && self.player.is_alive() && !self.player.is_invulnerable() {
                        let to = self.player.pos - center;
                        let dist = to.length();
                        let ang = to.y.atan2(to.x);
                        // 이번 틱에 쓴 각 사이에 Naïl이 있었나(각의 차를 -π..π로).
                        let rel = |x: f32| {
                            (x - before + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                                - std::f32::consts::PI
                        };
                        let swept = now - before;
                        let r = rel(ang);
                        let inside = if swept >= 0.0 {
                            r >= -0.05 && r <= swept + 0.05
                        } else {
                            r <= 0.05 && r >= swept - 0.05
                        };
                        if inside && dist <= t::DEEP_PULL_REACH && dist > 20.0 {
                            caught_by = Some(false);
                        }
                    }
                    if sw.time >= t::DEEP_SWEEP_WINDUP + t::DEEP_SWEEP_TIME {
                        d.sweep = None;
                        d.next_sweep = t::DEEP_SWEEP_EVERY;
                    }
                }
            }
        }
        match d.pull.as_mut() {
            None => {
                d.next_pull -= dt;
                if d.next_pull <= 0.0 {
                    let to = self.player.pos - center;
                    let dir = to.normalize_or(vec2(0.0, 1.0));
                    let big = d.last_thread;
                    d.pull = Some(Pull {
                        dir,
                        len: if big {
                            t::DEEP_PULL_REACH * 1.4
                        } else {
                            (to.length() + 24.0).min(t::DEEP_PULL_REACH)
                        },
                        time: 0.0,
                        fan: phase >= 1 && !big,
                        big,
                        judged: false,
                        snapped: false,
                        cued: false,
                        back: None,
                    });
                }
            }
            Some(p) if p.back.is_some() => {
                // 받아친 굵은 실이 할매에게 튕겨 돌아간다(사장 2026-12-04) — 끝이 할매에 닿으면 다 풀린다.
                p.time += dt;
                let left = p.back.unwrap_or(0.0) - t::DEEP_FINAL_BACK_SPEED * dt;
                if left > 0.0 {
                    p.back = Some(left);
                } else {
                    // 마지막 굵은 실을 받아쳤다(0263 D): 다 풀린다.
                    d.done_t = Some(0.0);
                    d.pull = None;
                    self.juice.gloom.amount = 0.0;
                    self.juice.audio.play(sfx::Id::Unbind);
                    self.juice.feel.add_hitstop(t::DEEP_FINAL_HITSTOP);
                    self.juice.feel.add_trauma(t::DEEP_FINAL_SHAKE);
                    self.juice.fx.push(ring(center, 6.0, 30.0, 0.35, WHITE));
                    unravel(&mut self.juice.fx, center, 16.0);
                    self.juice.toast = Some((self.character.def().deep_warm, 3.5));
                    return;
                }
            }
            Some(p) => {
                p.time += dt;
                // 굵은 실(0263 D → 사장 2026-12-04): 끝이 눈에 보이게 다가오고, 끝이 몸에 닿는 틱에 판정한다.
                // 닿기 `STRIKE_CUE_LEAD` 전 끝이 번쩍 + '팅'(다른 적의 몸 번쩍과 같은 박자), 받아치기는 닿을 때
                // `DEEP_FINAL_PARRY_WINDOW` 안에 휘둘렀거나 닿은 뒤 `DEEP_FINAL_LATE` 안에 휘두르면. 줄 밖이면 끝까지 가고 지나간다.
                let pp = self.player.pos;
                let pr = self.player.radius();
                let big_eta = p.arrival(center, pp, pr);
                if p.big && !p.cued && big_eta.is_some_and(|e| e <= t::STRIKE_CUE_LEAD) {
                    p.cued = true;
                    self.juice.audio.play(sfx::Id::Glint);
                    let tip = center + p.dir * p.reach();
                    self.juice.fx.push(glint(tip, WHITE, 0.35));
                }
                // 굵은 실의 받아치기 창은 넉넉하다(사장 2026-12-04): 닿기 `DEEP_FINAL_PARRY_WINDOW` 안에 휘둘렀으면
                // 받아치고, 닿은 뒤에도 `DEEP_FINAL_LATE` 동안은 늦게 누른 것을 받아 준다(그다음에 감긴다).
                let big_parry = self.player.parry_within(t::DEEP_FINAL_PARRY_WINDOW);
                let big_due = p.big
                    && !p.judged
                    && p.time >= p.windup()
                    && match big_eta {
                        // 끝이 몸에 닿을 때 판정한다(닿기 앞 `PARRY_REACH`에서 미리 받지 않는다 — 창이 그만큼 앞으로 늘어난다).
                        Some(e) => e <= -t::DEEP_FINAL_LATE || (e <= 0.0 && big_parry),
                        None => p.reach() >= p.len,
                    };
                if (!p.big && p.time >= p.windup() && !p.judged) || big_due {
                    p.judged = true;
                    // 뻗는 틱: 실 줄에 걸렸나. 땅속·무적이면 안 걸린다. 받아치면 끊긴다.
                    let caught = self.player.is_alive()
                        && !self.player.is_invulnerable()
                        && if p.big {
                            big_eta.is_some()
                        } else {
                            p.dirs().iter().any(|dir| {
                                dist_to_segment(pp, center, center + *dir * p.len) <= pr + p.width()
                            })
                        };
                    let from = (center - pp).normalize_or_zero();
                    // 굵은 실은 어느 쪽을 보고 휘둘러도 받아친다(사장 2026-12-04 "패링이 거의 불가능함" — 마지막 장면이라
                    // 할매 쪽으로 돌아서 휘두르는 것까지 맞추라고 하지 않는다. 할 일은 "때"뿐).
                    let parried = caught
                        && if p.big {
                            big_parry
                        } else {
                            self.player
                                .parry_dir()
                                .is_some_and(|dir| dir.dot(from) > t::PARRY_FRONT)
                        };
                    if parried {
                        p.snapped = true;
                        self.player.on_parry();
                        self.juice.audio.play(sfx::Id::Parry);
                        self.juice.toast = Some((|s| s.toast_parry, 0.8));
                        self.juice
                            .feel
                            .add_hitstop(crate::lab::tun(crate::lab::K::PARRY_HITSTOP));
                        self.juice.fx.push(ring(pp, 4.0, 18.0, 0.2, WHITE));
                        unravel(&mut self.juice.fx, pp + from * 8.0, 10.0);
                        if p.big {
                            // 마지막 굵은 실을 받아쳤다: 끝이 튕겨 할매에게 되돌아간다(위 갈래가 다 풀기까지 맡는다).
                            p.back = Some(p.reach());
                            self.juice.feel.add_trauma(t::DEEP_SWEEP_SHAKE);
                            return;
                        }
                    } else if caught {
                        caught_by = Some(p.big);
                    } else if p.big {
                        self.juice.toast = Some((|s| s.deep_final_hint, 3.0));
                    }
                }
                if p.time >= p.windup() + p.span() {
                    let big = p.big;
                    d.pull = None;
                    // 2단계(0233): 매듭이 하나 남으면 한 번 더 곧바로.
                    let last = d.cut_count() + 1 >= d.knots.len();
                    d.echo = last && !d.echo && !big;
                    d.next_pull = if big {
                        t::DEEP_FINAL_GAP
                    } else if d.echo {
                        t::DEEP_ECHO_GAP
                    } else {
                        d.pull_every()
                    };
                }
            }
        }
        if let Some(big) = caught_by {
            let pp = self.player.pos;
            let from = (center - pp).normalize_or_zero();
            let d = self.deep.as_mut().expect("deep");
            d.wraps += 1;
            let wrap = t::DEEP_WRAP_TIME * self.player.stats.wrap_mul;
            d.wrapped = wrap;
            d.sweep = None;
            d.next_sweep = t::DEEP_SWEEP_EVERY;
            self.player.recoil(pp - from, 0.0, wrap);
            self.juice.audio.play(sfx::Id::Rumble);
            self.juice.feel.add_trauma(t::DEEP_SWEEP_SHAKE);
            self.juice.fx.push(ring(pp, 6.0, 20.0, 0.3, THREAD));
            // 가장 가까운 안 끊긴 매듭이 다시 조여진다.
            if let Some(k) = d.knots.iter_mut().filter(|k| !k.cut).min_by(|x, y| {
                (x.pos - pp)
                    .length_squared()
                    .total_cmp(&(y.pos - pp).length_squared())
            }) {
                k.hp = t::DEEP_KNOT_HP;
                k.shake = 0.5;
                self.juice.fx.push(ring(k.pos, 16.0, 4.0, 0.4, THREAD));
            }
            if big {
                // 감겼으면 굵은 실은 거둔다(끝이 감긴 Naïl을 지나 계속 뻗어 가던 것, 2026-12-04 화면 확인).
                d.pull = None;
                d.next_pull = t::DEEP_FINAL_GAP;
                self.juice.toast = Some((|s| s.deep_final_hint, 3.0));
            } else if !d.hinted {
                d.hinted = true;
                self.juice.toast = Some((self.character.def().toast_wrap, 3.5));
            }
        }
        self.tick_shades(dt);
    }

    /// 길의 주인의 실 그림자(0263 B): 정해진 시간이 지나면 풀려 사라진다(떨어뜨리는 것 없음).
    pub(super) fn tick_shades(&mut self, dt: f32) {
        for e in self.enemies.iter_mut().filter(|e| e.shade > 0.0) {
            e.shade -= dt;
            if e.shade <= 0.0 && e.alive {
                e.alive = false;
                unravel(&mut self.juice.fx, e.pos, e.radius() + 6.0);
                self.juice.fx.push(ring(e.pos, 4.0, 22.0, 0.4, THREAD));
            }
        }
    }

    /// 매듭이 끊길 때 할매가 붙잡고 있던 길의 주인이 실 그림자로 한 번 나온다(0263 B): 첫 매듭 = 도토, 둘째 = 콩이.
    /// 때릴 수 있고(체력 적음), `DEEP_SHADE_TIME` 뒤엔 저절로 풀린다. 첫 매듭엔 바닥에 실 그물도 떨어진다.
    pub(super) fn deep_phase_up(&mut self, n: usize, at: Vec2) {
        let kind = match n {
            1 => Kind::Doto,
            2 => Kind::Kongi,
            _ => return,
        };
        let c = self.deep.as_ref().map(|d| d.center).unwrap_or(at);
        let pos = at + (at - c).normalize_or(vec2(0.0, 1.0)) * 18.0;
        let mut e = Enemy::new(kind, pos);
        e.shade = t::DEEP_SHADE_TIME;
        e.hp = t::DEEP_SHADE_HP;
        e.max_hp = t::DEEP_SHADE_HP;
        e.roused = true;
        e.wake_delay = 0.6;
        self.juice.fx.push(ring(pos, 4.0, 26.0, 0.5, THREAD));
        unravel(&mut self.juice.fx, pos, 16.0);
        self.enemies.push(e);
        if n == 1 {
            let mut placed = 0;
            for k in 0..20 {
                if placed >= t::DEEP_WEBS {
                    break;
                }
                let ang = k as f32 * 2.4;
                let r = 50.0 + (k % 3) as f32 * 22.0;
                let p = c + vec2(ang.cos() * r * 1.4, ang.sin() * r * 0.8 + 30.0);
                if self.room.is_solid(p, t::WEB_R)
                    || !self.room.inner.contains(p)
                    || (p - self.player.pos).length() < 24.0
                    || self
                        .room
                        .webs
                        .iter()
                        .any(|w| (*w - p).length() < t::WEB_R * 2.0)
                {
                    continue;
                }
                self.room.webs.push(p);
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
    }

    /// 놓아주기 이펙트(0163): `was`→`now` 사이에 지난 박자마다 한 번. 0.4초 실이 풀림, 1.0초 흰 꽃잎, 1.6초 더 큰 풀림,
    /// 2.3초 반짝임과 꽃잎. 그림은 `render::draw_deep`가 `done_t`로 빛·눈을 바꾼다.
    pub(super) fn deep_release_fx(&mut self, c: Vec2, was: f32, now: f32) {
        let crossed = |at: f32| was < at && now >= at;
        let white = Color::new(0.98, 0.96, 1.0, 1.0);
        if crossed(0.4) {
            self.juice.audio.play(sfx::Id::Unbind);
            self.juice.feel.add_trauma(t::DEEP_RELEASE_SHAKE);
            self.juice.fx.push(ring(c, 10.0, 60.0, 0.7, WHITE));
            self.juice.fx.push(ring(c, 6.0, 40.0, 0.5, THREAD));
            for dx in [-30.0, 0.0, 30.0] {
                unravel(&mut self.juice.fx, c + vec2(dx, 4.0), 22.0);
            }
        }
        if crossed(1.0) {
            petals(&mut self.juice.fx, c + vec2(0.0, -10.0), 24, white, 60.0);
        }
        if crossed(1.6) {
            self.juice.audio.play(sfx::Id::Unbind);
            self.juice.feel.add_trauma(t::DEEP_RELEASE_SHAKE_2);
            self.juice.fx.push(ring(c, 20.0, 90.0, 0.9, WHITE));
            unravel(&mut self.juice.fx, c, 46.0);
            unravel(&mut self.juice.fx, c + vec2(0.0, 12.0), 34.0);
        }
        if crossed(2.3) {
            self.juice.audio.play(sfx::Id::Glowbug);
            for k in 0..10 {
                let ang = k as f32 / 10.0 * std::f32::consts::TAU;
                let mut g = glint(c + vec2(ang.cos() * 40.0, ang.sin() * 26.0), white, 0.7);
                g.time = -0.05 * k as f32;
                self.juice.fx.push(g);
            }
            petals(&mut self.juice.fx, c + vec2(0.0, -20.0), 16, white, 50.0);
        }
    }

    /// 플레이어의 공격이 매듭에 닿았나(0162). 평타 1·마무리 2, 강공격은 두 배. 끊기면 실이 풀린다.
    pub(super) fn deep_hit(&mut self, s: &Strike) {
        let Some(d) = self.deep.as_mut() else {
            return;
        };
        if d.done_t.is_some() || d.wrapped > 0.0 || d.last_thread {
            return;
        }
        let mut cut_now = None;
        for (i, k) in d.knots.iter_mut().enumerate() {
            if k.cut || k.last_hit_by == s.id || !s.shape.overlaps_circle(k.pos, t::DEEP_KNOT_R) {
                continue;
            }
            k.last_hit_by = s.id;
            let dmg = if s.kind == crate::combat::StrikeKind::Heavy {
                s.damage * t::DEEP_HEAVY_MUL
            } else {
                s.damage
            };
            k.hp -= dmg;
            k.shake = 0.35;
            self.juice.feel.add_hitstop(s.hitstop.min(0.08));
            self.juice.fx.push(ring(k.pos, 3.0, 12.0, 0.15, WHITE));
            spray(
                &mut self.juice.fx,
                k.pos,
                s.shape_dir_or(self.player.facing),
                4,
                THREAD,
                120.0,
            );
            self.juice.audio.play(sfx::Id::EnemyHit);
            if k.hp <= 0 {
                k.cut = true;
                cut_now = Some(i);
            }
        }
        if let Some(i) = cut_now {
            let at = d.knots[i].pos;
            let n = d.cut_count();
            self.juice.audio.play(sfx::Id::Unbind);
            self.juice.feel.add_trauma(t::DEEP_KNOT_SHAKE);
            self.juice.fx.push(ring(at, 4.0, 30.0, 0.5, WHITE));
            self.juice.fx.push(ring(at, 2.0, 18.0, 0.35, THREAD));
            unravel(&mut self.juice.fx, at, 14.0);
            unravel(&mut self.juice.fx, at, 22.0);
            // 할매의 한마디(0162): 첫 매듭, 둘째 매듭.
            self.juice.toast = Some((
                match n {
                    1 => |s| s.deep_k1,
                    2 => |s| s.deep_k2,
                    _ => |s| s.deep_last,
                },
                3.5,
            ));
            if d.all_cut() {
                // 마지막 굵은 실(0263 D): 바로 풀리지 않는다 — 할매가 마지막 한 가닥을 당기고, 받아쳐야 풀린다.
                d.last_thread = true;
                d.pull = None;
                d.sweep = None;
                d.next_pull = t::DEEP_FINAL_DELAY;
                // 감긴 수는 여기서 새로 센다(사장 2026-12-04): 매듭 싸움에서 둘 감겼어도 마지막 실은 `DEEP_WRAPS`번 해 본다.
                d.wraps = 0;
            }
            let last = d.last_thread;
            if !last {
                self.deep_phase_up(n, at);
            }
        }
    }
}
