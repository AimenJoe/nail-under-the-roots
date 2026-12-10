//! 발톱(0170 R9): 평타 스윙 → 모으기 → 강타 → 후딜레이와 그 시작 함수들. 본문은 `Player::update`에서 그대로 옮겼다.

use super::*;

impl Player {
    /// 평타 스윙(0167): 활성 구간·박자 이음·연타 페널티, 계속 누르고 있으면 모으기로.
    pub(super) fn tick_attack(
        &mut self,
        c: &Ctx<'_>,
        idx: usize,
        time: f32,
        dir: Vec2,
    ) -> Option<Strike> {
        let a = c.a;
        let dt = c.dt;
        let move_dir = c.move_dir;
        let mut strike = None;
        let ms = self.moveset;
        let hit = self.hit_of(idx);
        let last = ms.last();
        // 공격 속도: 스윙 시계를 빨리(느리게) 돌린다. 활성·캔슬·후딜레이가 함께 줄어든다.
        let sdt = dt * self.stats.attack_speed;
        let time = time + sdt;
        let (a0, a1) = hit.active;
        if time >= a0 && time - sdt < a1 {
            strike = Some(self.claw_strike(idx, dir));
        }
        // 던지는 타(0195): 활성 구간 첫 틱에 탄. 손앞의 판정(`claw_strike`)은 받아치기·탄 베기만.
        if hit.throw != crate::moveset::Throw::None && time >= a0 && time - sdt < a0.max(1e-6) {
            self.throw_shots(hit.throw, dir, self.hit_strike(idx, dir));
        }
        // 가시 덤불을 남기는 차기(가시덩굴 각반 0246·가시 발 0247): 활성 구간 첫 틱에 발 앞에.
        if hit.thorns && time >= a0 && time - sdt < a0.max(1e-6) {
            self.leave_thorns(dir, hit.range);
        }
        // 울리는 머리(콩이 고유 재주, 0372): 활성 구간 첫 틱에 머리 앞의 땅이 울린다.
        if hit.quake && time >= a0 && time - sdt < a0.max(1e-6) {
            self.ring_quake(dir, hit.range);
        }
        self.pos += move_dir * self.speed() * ms.move_factor * dt;
        self.state = State::Attack { idx, time, dir };

        if self.special_ready() && time >= hit.dodge_cancel_after {
            // 필살기도 회피처럼 후딜레이를 끊는다(0263, 사장 "땅파기로 캔슬되듯이"): 같은 캔슬 자리, 눌러 둔 것도 받는다.
            self.start_special(move_dir);
        } else if self.dodge_buf > 0.0 && self.burrow_cd <= 0.0 && time >= hit.dodge_cancel_after {
            // 굴파기(깡충) 캔슬: 후딜레이를 끊고 다음 콤보로 섞는다.
            self.start_dodge(move_dir);
        } else if time >= hit.swing + hit.recovery {
            // 스윙이 끝났다. 박자 창 안에서 눌러 뒀으면 그 자리에서 다음 타(0174; 창이 후딜레이 안에 열리는 마무리 타).
            // 이 스윙을 낸 누름을 아직 쥐고 있으면 강공격 모으기(0161 → 0255: 활성 구간 뒤가 아니라 스윙이 끝난 뒤, 쥔 지
            // `HEAVY_HOLD_START` 넘어서 — 짧게 누른 손은 모으기에 들어서지 않고, 모으다 떼면 늘 무언가 나간다).
            // 아니면 서서 콤보 창을 연다 — 창 전에 눌러 둔 타는 `tick_free`가 박자에 내보낸다. 마지막 타 뒤는 1타부터.
            let next = if idx < last { idx + 1 } else { 0 };
            if self.queue_due() {
                self.start_swing(next, a.aim, self.queued == Some(super::Queued::Beat));
            } else if let Some(time) = self.charge_from_hold(a).filter(|_| self.queued.is_none()) {
                self.start_charging(time, dir, idx + 1);
            } else {
                self.state = State::Free;
                self.combo_next = next;
                self.combo_timer = self.combo_window_after_swing();
            }
        }
        strike
    }

    /// 모으기(0161·0168): 떼면 강타, 다 모이면 번쩍.
    pub(super) fn tick_charging(
        &mut self,
        c: &Ctx<'_>,
        time: f32,
        dir: Vec2,
        after: usize,
    ) -> Option<Strike> {
        let a = c.a;
        let dt = c.dt;
        let move_dir = c.move_dir;
        let was = time;
        let time = time + dt;
        // 모으는 동안은 느리게 걷고, 조준·이동 쪽으로 겨눈다.
        let want = if a.aim != Vec2::ZERO { a.aim } else { move_dir };
        let dir = want.normalize_or(dir);
        self.facing = dir;
        self.pos += move_dir * self.speed() * t::HEAVY_MOVE_FACTOR * dt;
        if was < self.charge_time() && time >= self.charge_time() {
            self.events.push(Event::HeavyReady);
        }
        self.state = State::Charging { time, dir, after };
        if self.special_ready() {
            self.start_special(move_dir);
        } else if self.dodge_buf > 0.0 && self.burrow_cd <= 0.0 {
            self.start_dodge(move_dir);
        } else if !a.attack_held {
            if time >= self.charge_time() {
                self.start_heavy(dir, after, time - self.charge_time() <= t::HEAVY_PERFECT);
            } else {
                // 덜 모으고 뗐다(0253 → 0255): 언제 떼든 다음 평타가 나간다(마지막 타 뒤면 1타) — 모으는 자세를 보였는데
                // 아무것도 안 나가면 입력을 먹은 것처럼 느껴졌다. 모으기는 스윙이 끝난 뒤에만 들어서니 공격 속도도 그대로다.
                let next = if after <= self.moveset.last() {
                    after
                } else {
                    0
                };
                self.start_swing(next, dir, false);
            }
        }
        None
    }

    /// 모으는 자세로(0161·0255). `time`은 모으기 시계(누른 때부터 센 것), `after`는 강타·덜 모은 타 뒤 다음 자리.
    pub(super) fn start_charging(&mut self, time: f32, dir: Vec2, after: usize) {
        self.combo_timer = 0.0;
        self.events.push(Event::ChargeStart);
        self.state = State::Charging { time, dir, after };
    }

    /// 강타(0168): 활성 구간·후딜레이, 딱 맞춘 강타.
    pub(super) fn tick_heavy(
        &mut self,
        c: &Ctx<'_>,
        time: f32,
        dir: Vec2,
        after: usize,
        perfect: bool,
    ) -> Option<Strike> {
        let a = c.a;
        let dt = c.dt;
        let move_dir = c.move_dir;
        let mut strike = None;
        let ms = self.moveset;
        let hit = self.heavy_hit();
        let sdt = dt * self.stats.attack_speed;
        let time = time + sdt;
        let (a0, a1) = hit.active;
        if time >= a0 && time - sdt < a1 {
            strike = Some(self.heavy_strike(dir, perfect));
        }
        // 던지는 무기의 강타 = 큰 도토리(0195).
        if hit.throw != crate::moveset::Throw::None && time >= a0 && time - sdt < a0.max(1e-6) {
            let s = Strike {
                kind: StrikeKind::Heavy,
                ..self.heavy_strike(dir, perfect)
            };
            self.throw_shots(hit.throw, dir, s);
        }
        if hit.thorns
            && hit.throw == crate::moveset::Throw::None
            && time >= a0
            && time - sdt < a0.max(1e-6)
        {
            self.leave_thorns(dir, hit.range);
        }
        if hit.quake && time >= a0 && time - sdt < a0.max(1e-6) {
            self.ring_quake(dir, hit.range);
        }
        self.pos += move_dir * self.speed() * ms.move_factor * dt;
        self.state = State::Heavy {
            time,
            dir,
            after,
            perfect,
        };
        if self.special_ready() && time >= hit.dodge_cancel_after {
            self.start_special(move_dir);
        } else if self.dodge_buf > 0.0 && self.burrow_cd <= 0.0 && time >= hit.dodge_cancel_after {
            self.start_dodge(move_dir);
        } else if time >= hit.swing + hit.recovery {
            // 강공격의 후딜레이는 끊지 못한다(0167: 0161 덧붙임의 0.3초 잠금은 뺐다). 박자 창 안에서 눌러 뒀으면
            // 후딜레이가 끝나는 순간 다음 타, 아니면 서서 콤보 창(창 전에 눌러 둔 타는 박자에, 0174).
            // 강타 중에 다시 눌러 쥐고 있으면 그 누름이 다음 평타를 내고, 그 뒤 모은다(0255 — 누르면 늘 평타가 먼저).
            let next = if after <= ms.last() { after } else { 0 };
            if self.queue_due() {
                self.start_swing(next, a.aim, self.queued == Some(super::Queued::Beat));
            } else {
                self.state = State::Free;
                self.combo_next = next;
                self.combo_timer = self.combo_window_after_swing();
            }
        }
        strike
    }

    /// 후딜레이.
    pub(super) fn tick_recover(&mut self, c: &Ctx<'_>, time: f32) -> Option<Strike> {
        let dt = c.dt;
        if self.special_ready() {
            self.start_special(c.move_dir);
            return None;
        }
        let time = time - dt;
        self.state = if time <= 0.0 {
            State::Free
        } else {
            State::Recover { time }
        };
        None
    }

    pub(super) fn start_swing(&mut self, idx: usize, aim: Vec2, beat: bool) {
        // 받아치기 창이 열리는 휘두르기는 먼저 닿을 받아칠 공격 쪽으로 돈다(0375 — 떼 속에서 겨눈 적과 때리는 적이 다르다).
        // 받을 공격이 창 밖이면 돌지 않는다.
        let parry_turn = self.parry_aim.filter(|_| self.parry_cd <= 0.0);
        let dir = if let Some(d) = parry_turn {
            d
        } else if aim != Vec2::ZERO {
            aim.normalize()
        } else {
            self.facing
        };
        self.facing = dir;
        self.swing_id += 1;
        self.swing_age = 0.0;
        // 패링 창은 대기가 끝났을 때만 열린다. 연타하면 몇 번에 한 번만(docs/decisions/0038).
        self.parry_open = self.parry_cd <= 0.0;
        if self.parry_open {
            self.parry_cd = t::PARRY_COOLDOWN;
        }
        self.vel += dir * self.moveset.hits[idx].lunge;
        self.attack_buf = 0.0;
        self.queued = None;
        self.on_beat = beat;
        self.combo_beats = if idx == 0 {
            0
        } else {
            self.combo_beats + usize::from(beat)
        };
        self.beat_streak = if beat { self.beat_streak + 1 } else { 0 };
        if beat {
            self.beat_show = t::BEAT_PIP_SHOW;
        }
        self.set_beat(self.moveset.hits[idx]);
        self.combo_timer = 0.0;
        self.state = State::Attack {
            idx,
            time: 0.0,
            dir,
        };
        self.events.push(Event::Swing(idx));
        if beat {
            self.events.push(Event::Beat(self.beat_streak));
        }
    }

    /// 스윙이 끝나 설 때 콤보 창(0183): 무기의 `combo_window`와, 박자 창이 다 닫힐 때까지(박자 + 창 두 배) 중 긴 쪽.
    /// 박자가 느려도(0.36초) 늦게 누른 타가 1타로 돌아가지 않게.
    fn combo_window_after_swing(&self) -> f32 {
        let until_beat = (self.beat_at - self.beat_clock) / self.stats.attack_speed.max(0.1);
        self.moveset
            .combo_window
            .max(until_beat + 2.0 * self.beat_window())
    }

    /// 박자 시계를 되감고 다음 타의 박자를 정한다(0174): 스윙 시작부터 `BEAT_PERIOD`, 스윙·후딜레이가 더 길면 그 끝.
    fn set_beat(&mut self, hit: crate::moveset::Hit) {
        self.beat_clock = 0.0;
        self.beat_at = (self.moveset.beat * crate::lab::tun(crate::lab::K::BEAT_SCALE))
            .max(hit.swing + hit.recovery);
    }

    /// 콤보의 이음을 모두 박자에 맞춘 마무리 타인가(0168·0189): 넉백 `FULL_BEAT_KNOCK`배 + 피해 `FULL_BEAT_DAMAGE`.
    pub(super) fn full_beat(&self, idx: usize) -> bool {
        idx == self.moveset.last() && self.combo_beats >= self.moveset.last()
    }

    /// 콤보 `idx`번째 타: 무기 타에 고유 재주를 얹은 것(0248 R27). 수치·탄·덤불은 모두 이것에서.
    pub(super) fn hit_of(&self, idx: usize) -> crate::moveset::Hit {
        self.talents
            .with_signature(self.moveset.hits[idx], idx == self.moveset.last())
    }

    /// 강타: 무기 강타에 고유 재주를 얹은 것.
    pub(super) fn heavy_hit(&self) -> crate::moveset::Hit {
        let mut h = self.talents.with_signature(self.moveset.heavy(), true);
        h.damage += self.talents.heavy_damage_add();
        h
    }

    /// 이번 틱의 손 타격. 던지는 타면 손앞의 짧은 판정(`Toss`: 적은 안 맞고 받아치기·탄 베기만, 0195).
    pub(super) fn claw_strike(&self, idx: usize, dir: Vec2) -> Strike {
        let s = self.hit_strike(idx, dir);
        if self.moveset.hits[idx].throw == crate::moveset::Throw::None {
            s
        } else {
            Strike {
                kind: StrikeKind::Toss,
                ..s
            }
        }
    }

    /// 흙 묻은 발톱(0267): 솟구친 뒤 잠깐 발톱·강타 피해 +1.
    fn earth_edge(&self) -> i32 {
        i32::from(self.earth_claw > 0.0)
    }

    /// 그 타의 수치로 만든 타격(근접 타 그대로, 던지는 타면 탄이 맞힐 때 쓴다).
    pub(super) fn hit_strike(&self, idx: usize, dir: Vec2) -> Strike {
        let h = self.hit_of(idx);
        Strike {
            id: self.swing_id,
            kind: StrikeKind::Claw(idx),
            shape: Shape::Sector {
                origin: self.pos + dir * 2.0,
                dir,
                r: h.range,
            },
            damage: h.damage
                + self.stats.damage
                + self.earth_edge()
                + if self.full_beat(idx) {
                    t::FULL_BEAT_DAMAGE
                } else {
                    0
                },
            knockback: if idx == self.moveset.last() {
                // 콤보의 이음을 모두 박자에 맞췄으면 마무리 타가 더 멀리 민다(0168).
                let full = if self.full_beat(idx) {
                    t::FULL_BEAT_KNOCK
                } else {
                    1.0
                };
                h.knockback * self.stats.finisher_knockback * full
            } else {
                h.knockback
            },
            stun: h.stun + self.stats.stun,
            // 박자에 맞춘 타는 멈춤·흔들림이 조금 더(0168).
            hitstop: h.hitstop
                + if self.on_beat {
                    t::BEAT_HITSTOP_BONUS
                } else {
                    0.0
                },
            shake: h.shake
                + if self.on_beat {
                    t::BEAT_SHAKE_BONUS
                } else {
                    0.0
                },
            finisher: idx == self.moveset.last(),
            poison: h.poison,
            burr: h.burr,
            crush: h.crush,
            src: 0,
        }
    }

    /// 강공격(0161): 다 모으고 뗐다. 받아치기 창은 늘 열린다(모으는 데 0.45초가 들어 연타가 안 된다).
    pub(super) fn start_heavy(&mut self, dir: Vec2, after: usize, perfect: bool) {
        // 늘 창이 열리니 받아치기가 볼 쪽(0375)이 있으면 그쪽으로.
        let dir = self.parry_aim.unwrap_or(dir);
        self.facing = dir;
        self.swing_id += 1;
        self.swing_age = 0.0;
        self.parry_open = true;
        self.parry_cd = t::PARRY_COOLDOWN;
        self.vel += dir * self.moveset.heavy().lunge;
        self.attack_buf = 0.0;
        self.queued = None;
        self.combo_timer = 0.0;
        self.on_beat = false;
        self.set_beat(self.moveset.heavy());
        self.state = State::Heavy {
            time: 0.0,
            dir,
            after,
            perfect,
        };
        self.events.push(Event::Heavy);
        if perfect {
            self.events.push(Event::HeavyPerfect);
        }
    }

    pub(super) fn heavy_strike(&self, dir: Vec2, perfect: bool) -> Strike {
        let h = self.heavy_hit();
        let bonus = if perfect { 1 } else { 0 };
        Strike {
            id: self.swing_id,
            // 던지는 무기의 강타는 손에서 받아치기만, 큰 도토리가 맞힌다(0195).
            kind: if h.throw == crate::moveset::Throw::None {
                StrikeKind::Heavy
            } else {
                StrikeKind::Toss
            },
            shape: Shape::Sector {
                origin: self.pos + dir * 2.0,
                dir,
                r: h.range,
            },
            damage: h.damage
                + self.stats.damage
                + self.earth_edge()
                + bonus * t::HEAVY_PERFECT_DAMAGE,
            knockback: h.knockback * self.stats.finisher_knockback,
            stun: h.stun + self.stats.stun,
            hitstop: h.hitstop + bonus as f32 * t::HEAVY_PERFECT_HITSTOP,
            shake: h.shake,
            finisher: true,
            poison: h.poison,
            burr: h.burr,
            crush: h.crush,
            src: 0,
        }
    }
}
