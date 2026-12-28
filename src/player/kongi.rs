//! 콩이의 몸(0372): 웅크리기(회피) — 말린 등딱지에 닿은 공격이 튕긴다, 굴러 박기(특기) — 공으로 굴러 가며 벽에 튕긴다.
//! 보스 콩이(0054)의 두 수(버티기·구르기)를 플레이어 손에 돌려준 것. 튕겨 내는 판정은 월드(`World::shell_bounce`)가
//! `Player::shell_up`을 보고 한다 — 여기는 몸의 상태와 굴러 박기의 타격만.

use super::*;

impl Player {
    /// 웅크리기 시작: 제자리에서 몸을 만다. 미끄러지던 것은 멈춘다.
    pub(super) fn start_curl(&mut self) {
        self.dodge_buf = 0.0;
        self.attack_buf = 0.0;
        self.combo_timer = 0.0;
        self.vel = Vec2::ZERO;
        self.curl_back = false;
        self.state = State::Curl { time: 0.0 };
        self.events.push(Event::Curl);
    }

    /// 웅크리기: 톡이면 `CURL_TIME`, 쥐고 있으면 `curl_hold`까지 말린 채 천천히 구른다. 떼거나 다 되면 편다.
    /// 공격을 누르면 바로 펴고 그 자리에서 친다(굴파기의 일찍 솟구치기와 같은 꼴).
    pub(super) fn tick_curl(&mut self, c: &Ctx<'_>, was: f32) -> Option<Strike> {
        let time = was + c.dt;
        self.pos += c.move_dir * self.speed() * t::CURL_MOVE * c.dt;
        // 덜 구르고 떼어 다시 말린 것(`curl_again`)은 톡의 남은 시간만 간다: 회피를 또 눌러도 버티기로 늘어나지 않고
        // 다시 굴러 가지도 않는다 — 말기와 구르기를 번갈아 이어 가며 튕겨 내는 시간을 늘릴 수 없다(0492 보충).
        let held = c.a.dodge_held && !self.curl_back;
        let limit = if held {
            self.talents.curl_hold().max(t::CURL_TIME)
        } else {
            t::CURL_TIME
        };
        let early = self.attack_buf > 0.0 && time > 0.1;
        // 쥔 채 방향을 넣고 있으면 공이 되어 굴러 간다(달리기 `State::Run`의 콩이 갈래 — 버티기는 제자리에서만).
        // 넘어가는 때는 톡 누른 말기(`CURL_TIME`)보다 이르다(`CURL_ROLL_START`, 0492) — 떼었거나 방향이 없으면 보지 않는다.
        if held && c.move_dir != Vec2::ZERO && time >= t::CURL_ROLL_START && !early {
            self.state = State::Run { time: 0.0 };
            return None;
        }
        if time >= limit || early {
            return self.uncurl((time - t::CURL_TIME).max(0.0));
        }
        self.state = State::Curl { time };
        None
    }

    /// 굴러 가기에 든 지 얼마 안 되어 떼었다(0492 보충): 톡 누른 말기(`CURL_TIME`)가 아직 남았으면 그만큼 다시 말려 끝낸다.
    /// `rolled`: 굴러 간 초. 굴러 가기는 누른 지 `CURL_ROLL_START`에 시작하니 지금은 말기 시계로 `CURL_ROLL_START + rolled`.
    /// 방향을 넣고 0.2초 넘게 눌렀다 뗀 "조금 긴 톡"은 그 자리에서 펴져, 튕겨 내는 시간이 0.42초에서 0.2초로 뚝 떨어졌다.
    /// 넉넉히 굴렀으면(`RUN_MIN` — 굴러 와 펴기) 여기 오지 않는다. 다시 말린 뒤에는 `curl_back`이 굴러 가기를 막는다.
    pub(super) fn curl_again(&mut self, rolled: f32) -> bool {
        let time = t::CURL_ROLL_START + rolled;
        if rolled >= t::RUN_MIN || time >= t::CURL_TIME {
            return false;
        }
        self.curl_back = true;
        self.state = State::Curl { time };
        true
    }

    /// 몸을 편다. `held`: 정한 시간보다 더 말고 있던 초 — 그만큼 대기가 는다(등딱지 속에 숨어 지내지는 못한다).
    fn uncurl(&mut self, held: f32) -> Option<Strike> {
        self.burrow_cd = self.burrow_cd_full() + held * t::CURL_HOLD_CD;
        self.no_attack = self.no_attack.max(t::CURL_UNCURL);
        self.state = State::Free;
        self.events.push(Event::Uncurl);
        Some(self.unroll_push())
    }

    /// 펴는 자리의 밀치기(0377): 다른 캐릭터의 회피처럼(0214 — 모모 착지·도토 도약) 피해 없이 곁의 적을 민다.
    /// 재주 펴며 밀기면 그 센 밀기(피해 1·멈칫·더 넓게)가 대신한다(모모 "발 구르기"가 밀치기를 대신하는 것과 같다).
    /// 제자리에서 말았다 펼 때, 덜 구르고 뗄 때(`tick_run`) — 넉넉히 굴렀으면 `roll_slam`.
    pub(super) fn unroll_push(&mut self) -> Strike {
        if !self.talents.curl_push() {
            self.events.push(Event::Shove);
            return self.shove_strike();
        }
        self.push_strike(t::TAL_PUSH_RADIUS, t::TAL_PUSH_DAMAGE)
    }

    /// 굴러 와 펴기의 둘레(0491): 밀치기와 같은 둘레, 재주 펴며 밀기면 그 넓은 둘레. 월드의 고리도 이 값.
    pub fn slam_radius(&self) -> f32 {
        if self.talents.curl_push() {
            t::TAL_PUSH_RADIUS
        } else {
            t::SHOVE_RADIUS
        }
    }

    /// 굴러 와 펴기(0491): 공으로 `RUN_MIN` 넘게 굴러 가다 떼면 펴는 자리 둘레를 친다(`CURL_SLAM_DAMAGE`).
    /// 구르는 동안은 맞는 몸이라(튕겨 내지 못한다) 그 값을 치르고 얻는 타 — 제자리 펴기는 피해 없는 밀치기 그대로(0214).
    /// 재주 펴며 밀기는 둘레를 넓힌다. 피해는 재주의 밀기보다 낮아지지 않는다(재주가 손해가 되지 않게).
    pub(super) fn roll_slam(&mut self) -> Strike {
        let damage = if self.talents.curl_push() {
            t::CURL_SLAM_DAMAGE.max(t::TAL_PUSH_DAMAGE)
        } else {
            t::CURL_SLAM_DAMAGE
        };
        self.events.push(Event::Slam);
        self.push_strike(self.slam_radius(), damage)
    }

    /// 펴며 둘레를 치는 타(재주의 센 밀기·굴러 와 펴기가 같이 쓴다): 밀기·멈칫은 등딱지 튕기기의 것.
    fn push_strike(&mut self, r: f32, damage: i32) -> Strike {
        self.swing_id += 1;
        Strike {
            id: self.swing_id,
            kind: StrikeKind::Stomp,
            shape: Shape::Circle {
                center: self.pos,
                r,
            },
            damage,
            knockback: t::CURL_BOUNCE_KNOCK,
            stun: t::CURL_BOUNCE_STUN * 0.5,
            hitstop: 0.04,
            shake: 0.2,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: false,
            src: 0,
        }
    }

    /// 말린 등딱지가 닿은 것을 튕겨 내는 중인가(0372): 웅크린 동안, 받아친 뒤 버티는 동안(재주 등딱지 버티기).
    pub fn shell_up(&self) -> bool {
        self.is_alive() && (matches!(self.state, State::Curl { .. }) || self.guard > 0.0)
    }

    /// 등딱지에 튕겨 냈다(월드가 알린다): 게이지가 찬다. 같은 틱에 여럿이면 하나만 센다 — 처음이면 참.
    /// 맞기 판정은 플레이어 틱 뒤라 소리·효과는 월드가 바로 낸다(`World::shell_bounce`).
    pub fn on_shell_bounce(&mut self) -> bool {
        if self.events.contains(&Event::ShellBounce) {
            return false;
        }
        self.sp = (self.sp + self.talents.curl_bounce_sp() * self.stats.sp_gain).min(t::SP_MAX);
        self.events.push(Event::ShellBounce);
        true
    }

    /// 울리는 머리(고유 재주, 0372): 머리 앞(`range`만큼)에서 조금 뒤 땅이 울린다 — 둘레 피해, 등딱지도 연다(솟구침과 같은 타).
    pub(super) fn ring_quake(&mut self, dir: Vec2, range: f32) {
        self.spawns.push(super::doto::Spawn::Bury {
            at: self.pos + dir * range,
            fuse: t::SIG_QUAKE_DELAY,
            radius: t::SIG_QUAKE_RADIUS,
            damage: t::SIG_QUAKE_DAMAGE,
            kind: StrikeKind::Emerge,
        });
    }

    /// 굴러 박기 시작: 겨눈 쪽(없으면 바라보는 쪽, 그 둘레의 적이 있으면 그쪽)으로 공이 되어 굴러 간다.
    pub(super) fn start_roll(&mut self, move_dir: Vec2) {
        let dir = move_dir.normalize_or(self.facing);
        let dir = drill_assist(self.pos, dir, &self.targets)
            .and_then(|q| (q - self.pos).try_normalize())
            .unwrap_or(dir);
        self.sp = 0.0;
        self.attack_buf = 0.0;
        self.dodge_buf = 0.0;
        self.combo_timer = 0.0;
        self.vel = Vec2::ZERO;
        self.facing = dir;
        self.swing_id += 1;
        self.state = State::Roll {
            time: 0.0,
            dir,
            left: self.talents.roll_bounces(),
        };
        self.events.push(Event::Roll);
    }

    /// 굴러 박기: 곧게 구르며 입력 쪽으로 조금만 튼다. 몸에 닿는 적을 친다 — 같은 적은 벽에 튕기기 전까지 한 번(스윙 번호가
    /// 튕길 때마다 바뀐다). 벽 튕기기는 `update`의 충돌 뒤(`roll_wall`).
    pub(super) fn tick_roll(
        &mut self,
        c: &Ctx<'_>,
        time: f32,
        dir: Vec2,
        left: u32,
    ) -> Option<Strike> {
        let time = time + c.dt;
        let mut dir = dir;
        if c.move_dir != Vec2::ZERO {
            let want = c.move_dir.normalize();
            let ang = dir.angle_between(want);
            let step = ang.clamp(-t::ROLL_TURN * c.dt, t::ROLL_TURN * c.dt);
            dir = Vec2::from_angle(step).rotate(dir).normalize();
        }
        self.pos += dir * t::ROLL_SPEED * c.dt;
        self.facing = dir;
        if time >= self.talents.roll_time() * self.stats.drill {
            self.state = State::Recover {
                time: t::ROLL_RECOVER,
            };
            self.events.push(Event::Uncurl);
            return None;
        }
        self.state = State::Roll { time, dir, left };
        Some(Strike {
            id: self.swing_id,
            kind: StrikeKind::Roll,
            shape: Shape::Circle {
                center: self.pos + dir * 3.0,
                r: t::ROLL_RADIUS,
            },
            damage: t::ROLL_DAMAGE + self.stats.damage + self.talents.roll_damage_add(),
            knockback: t::ROLL_KNOCKBACK,
            stun: self.talents.roll_stun(),
            hitstop: t::ROLL_HITSTOP,
            shake: t::ROLL_SHAKE,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: true,
            src: 0,
        })
    }

    /// 굴러 박기가 벽에 닿았다(`push`: 충돌이 몸을 밀어낸 만큼 — 벽의 바깥쪽). 남은 튕기기가 있으면 되비쳐 계속 구르고
    /// 같은 적을 다시 칠 수 있다, 없으면 멈춰 어질어질.
    pub(super) fn roll_wall(&mut self, push: Vec2) {
        let State::Roll { time, dir, left } = self.state else {
            return;
        };
        let Some(n) = push.try_normalize() else {
            return;
        };
        if dir.dot(n) >= 0.0 {
            return;
        }
        self.wall_normal = n;
        self.events.push(Event::RollWall);
        if left == 0 {
            self.vel = n * 60.0;
            self.state = State::Recover {
                time: t::ROLL_RECOVER,
            };
            self.events.push(Event::Uncurl);
            return;
        }
        let out = (dir - 2.0 * dir.dot(n) * n).normalize_or(n);
        self.swing_id += 1;
        self.facing = out;
        self.state = State::Roll {
            time,
            dir: out,
            left: left - 1,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::Character;

    fn kongi() -> Player {
        let mut p = Player::new(vec2(160.0, 90.0));
        p.kit = Character::Kongi;
        p.moveset = &moveset::BASH;
        p.talents.who = Character::Kongi;
        p
    }

    fn room() -> Room {
        Room::new()
    }

    fn press_dodge() -> Actions {
        Actions {
            dodge: true,
            dodge_held: true,
            ..Default::default()
        }
    }

    /// 톡 누르면 잠깐 말렸다 편다. 말린 동안은 안 맞고 등딱지가 튕겨 낸다. 쥐고 있으면 더 오래, 대기는 그만큼 길다.
    #[test]
    fn tap_curls_briefly_and_hold_curls_longer() {
        let r = room();
        let mut p = kongi();
        p.update(&press_dodge(), &r, t::TICK_DT);
        assert!(matches!(p.state, State::Curl { .. }));
        assert!(p.is_invulnerable() && p.shell_up());
        let mut n = 0;
        while matches!(p.state, State::Curl { .. }) {
            p.update(&Actions::default(), &r, t::TICK_DT);
            n += 1;
        }
        let tap = n as f32 * t::TICK_DT;
        assert!((tap - t::CURL_TIME).abs() < 0.05, "톡 {tap}");
        assert!(!p.shell_up());
        let cd_tap = p.burrow_cd;

        let mut q = kongi();
        let held = Actions {
            dodge_held: true,
            ..Default::default()
        };
        q.update(&press_dodge(), &r, t::TICK_DT);
        let mut m = 0;
        while matches!(q.state, State::Curl { .. }) {
            q.update(&held, &r, t::TICK_DT);
            m += 1;
        }
        let long = m as f32 * t::TICK_DT;
        assert!(long > tap + 0.5, "쥐면 더 오래 {long}");
        assert!(q.burrow_cd > cd_tap, "오래 말면 대기도 길다");
    }

    /// 쥔 채 방향을 넣으면(사장 판정 2026-12-10) `CURL_ROLL_START` 뒤 공이 되어 걷기보다 빠르게 굴러 간다 — 그동안은 튕기지 않고,
    /// 떼면 펴고 선다(멀리 뛰지 않는다). 제자리에서 쥐면 예전처럼 버틴다(위 시험).
    #[test]
    fn held_curl_with_a_direction_rolls_fast() {
        let r = room();
        let mut p = kongi();
        let go = Actions {
            dodge_held: true,
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        };
        p.update(&press_dodge(), &r, t::TICK_DT);
        for _ in 0..((t::CURL_ROLL_START / t::TICK_DT) as usize + 2) {
            p.update(&go, &r, t::TICK_DT);
        }
        assert!(matches!(p.state, State::Run { .. }), "{:?}", p.state);
        assert!(!p.shell_up() && !p.is_invulnerable());
        assert!(p.jump_aim().is_none(), "콩이는 멀리뛰기 표시가 없다");
        let x0 = p.pos.x;
        for _ in 0..30 {
            p.update(&go, &r, t::TICK_DT);
        }
        let v = (p.pos.x - x0) / (30.0 * t::TICK_DT);
        assert!(v > p.speed() * 1.3, "걷기보다 빠르다 {v} > {}", p.speed());
        p.update(&Actions::default(), &r, t::TICK_DT);
        assert!(matches!(p.state, State::Free), "떼면 선다 {:?}", p.state);
        assert!(p.burrow_cd > 0.0);
    }

    /// 굴러 가기의 초반(0492): 넘어가는 때가 `CURL_ROLL_START`로 이른 것은 **쥔 채 방향을 넣고 있을 때만**.
    /// 톡 누른 말기는 방향을 넣어도 `CURL_TIME`, 제자리에서 쥐고 버티기는 `CURL_HOLD_MAX` 그대로다.
    /// 잰 값: 누른 틱부터 굴러 가기까지, 걷기를 따라잡기까지, 굴러 와 펴기를 칠 수 있기까지.
    #[test]
    fn roll_starts_early_only_while_held_with_a_direction() {
        let r = room();
        let east = vec2(1.0, 0.0);
        let go = Actions {
            dodge_held: true,
            move_dir: east,
            ..Default::default()
        };
        let secs = |ticks: usize| ticks as f32 * t::TICK_DT;

        // 쥔 채 방향: 누른 틱 뒤 `CURL_ROLL_START`쯤에 공이 된다. 그 전까지는 튕겨 내고, 굴러 가면 맞는 몸이다.
        let mut p = kongi();
        p.update(&Actions { dodge: true, ..go }, &r, t::TICK_DT);
        let mut n = 0;
        while matches!(p.state, State::Curl { .. }) {
            assert!(p.shell_up() && p.is_invulnerable());
            p.update(&go, &r, t::TICK_DT);
            n += 1;
        }
        assert!(matches!(p.state, State::Run { .. }), "{:?}", p.state);
        assert!(!p.shell_up() && !p.is_invulnerable());
        let start = secs(n);
        assert!(
            (start - t::CURL_ROLL_START).abs() <= t::TICK_DT * 1.5,
            "굴러 가기까지 {start}"
        );
        assert!(start < t::CURL_TIME - 0.15, "톡 말기보다 이르다 {start}");

        // 톡 누른 말기는 방향을 넣고 있어도 `CURL_TIME` 그대로(떼었으니 굴러 가지 않는다).
        let walk = Actions {
            move_dir: east,
            ..Default::default()
        };
        let mut q = kongi();
        q.update(&Actions { dodge: true, ..go }, &r, t::TICK_DT);
        let mut m = 0;
        while matches!(q.state, State::Curl { .. }) {
            q.update(&walk, &r, t::TICK_DT);
            m += 1;
        }
        assert!(matches!(q.state, State::Free), "{:?}", q.state);
        assert!((secs(m) - t::CURL_TIME).abs() < 0.05, "톡 {}", secs(m));

        // 제자리에서 쥐고 버티기는 `CURL_HOLD_MAX` 그대로(방향이 없으니 굴러 가지 않는다).
        let hold = Actions {
            dodge_held: true,
            ..Default::default()
        };
        let mut h = kongi();
        h.update(&press_dodge(), &r, t::TICK_DT);
        let mut k = 0;
        while matches!(h.state, State::Curl { .. }) {
            assert!(h.shell_up());
            h.update(&hold, &r, t::TICK_DT);
            k += 1;
        }
        assert!(matches!(h.state, State::Free), "{:?}", h.state);
        assert!(
            (secs(k) - t::CURL_HOLD_MAX).abs() < 0.05,
            "버티기 {}",
            secs(k)
        );

        // 걷기를 따라잡는 때: 같은 자리에서 한쪽은 걷고 한쪽은 회피를 쥐고 굴러 간다(누른 틱부터 센다).
        let mut walker = kongi();
        let mut roller = kongi();
        roller.update(&Actions { dodge: true, ..go }, &r, t::TICK_DT);
        walker.update(&walk, &r, t::TICK_DT);
        let mut ticks = 1;
        while roller.pos.x < walker.pos.x {
            roller.update(&go, &r, t::TICK_DT);
            walker.update(&walk, &r, t::TICK_DT);
            ticks += 1;
            assert!(ticks < 200, "따라잡지 못한다");
        }
        let catch = secs(ticks);

        // 칠 수 있는 때: 누른 틱부터 굴러 와 펴기가 나갈 만큼(`run_ready`) 구르기까지.
        let mut s = kongi();
        s.update(&Actions { dodge: true, ..go }, &r, t::TICK_DT);
        let mut ticks = 1;
        while !s.run_ready() {
            s.update(&go, &r, t::TICK_DT);
            ticks += 1;
            assert!(ticks < 200, "칠 수 있게 되지 않는다");
        }
        let ready = secs(ticks);
        let hit = s
            .update(&Actions::default(), &r, t::TICK_DT)
            .expect("떼는 틱에 친다");
        assert_eq!(
            (hit.kind, hit.damage),
            (StrikeKind::Stomp, t::CURL_SLAM_DAMAGE)
        );

        println!(
            "굴러 가기 {start:.3}s · 걷기를 따라잡는 때 {catch:.3}s · 칠 수 있는 때 {ready:.3}s"
        );
        // 0.42초였을 때 같은 시험으로 잰 값은 굴러 가기 0.43초·따라잡기 0.97초·칠 수 있기 0.65초 — 둘 다 반 초 안으로 들어왔다.
        assert!(catch < 0.5, "따라잡는 때 {catch}");
        assert!(
            (ready - (t::CURL_ROLL_START + t::RUN_MIN)).abs() <= t::TICK_DT * 2.5,
            "칠 수 있는 때 {ready}"
        );
    }

    /// 펴는 자리의 밀치기(0377): 톡 말았다 펴도, 덜 구르고 펴도 피해 없는 밀치기(0214와 같은 타). 재주 펴며 밀기면 센 밀기.
    /// 넉넉히 굴렀다 펴는 쪽은 아래 시험(0491).
    #[test]
    fn uncurl_shoves_and_the_push_talent_shoves_harder() {
        let r = room();
        let unroll = |p: &mut Player, act: &Actions| -> Strike {
            for _ in 0..200 {
                if let Some(s) = p.update(act, &r, t::TICK_DT) {
                    return s;
                }
            }
            panic!("펴는 자리의 타가 없다 {:?}", p.state);
        };
        let mut p = kongi();
        p.update(&press_dodge(), &r, t::TICK_DT);
        let s = unroll(&mut p, &Actions::default());
        assert!(matches!(p.state, State::Free));
        assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0));
        assert!(
            matches!(s.shape, Shape::Circle { center, r } if r == t::SHOVE_RADIUS && (center - p.pos).length() < 0.01)
        );
        assert!(p.events.contains(&Event::Shove));

        // 굴러 가기에 들어서자마자 떼도(`RUN_MIN`보다 덜 굴렀다) — 톡의 남은 시간만큼 다시 말렸다가 밀치며 편다(0492 보충).
        let mut q = kongi();
        let roll = Actions {
            dodge_held: true,
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        };
        q.update(&press_dodge(), &r, t::TICK_DT);
        while !matches!(q.state, State::Run { .. }) {
            q.update(&roll, &r, t::TICK_DT);
        }
        let s = unroll(&mut q, &Actions::default());
        assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0));

        // 재주 펴며 밀기(웅크리기 자리 B): 피해 1·더 넓게가 밀치기를 대신한다.
        let mut w = kongi();
        w.talents.pick[crate::talents::Slot::Burrow.index()] = 2;
        w.update(&press_dodge(), &r, t::TICK_DT);
        let s = unroll(&mut w, &Actions::default());
        assert_eq!((s.kind, s.damage), (StrikeKind::Stomp, t::TAL_PUSH_DAMAGE));
        assert!(matches!(s.shape, Shape::Circle { r, .. } if r == t::TAL_PUSH_RADIUS));
        assert!(!w.events.contains(&Event::Shove));
    }

    /// 굴러 와 펴기(0491): 공으로 `RUN_MIN` 넘게 굴러 가다 떼면 펴는 자리 둘레를 친다(피해 `CURL_SLAM_DAMAGE`).
    /// 덜 굴렀거나 제자리에서 말았다 펴면 피해 없는 밀치기 그대로(0214 — 회피 연타가 안전한 공격이 되지 않게).
    /// 재주 펴며 밀기는 둘레를 넓히고, 굴러 와 펴기의 피해를 깎지 않는다.
    #[test]
    fn rolling_then_unrolling_slams_but_a_short_roll_only_shoves() {
        let r = room();
        let roll = Actions {
            dodge_held: true,
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        };
        // 말고 → 공이 되어 `secs`만큼 구르고 → 뗀다. 펴는 틱의 타와 사건을 돌려준다. 넉넉히 굴렀으면 뗀 틱에 펴고,
        // 덜 굴렀으면 톡의 남은 시간만큼 다시 말렸다가(그동안은 튕겨 낸다) 편다(0492 보충).
        let roll_for = |p: &mut Player, secs: f32| -> (Strike, Vec<Event>) {
            p.update(&press_dodge(), &r, t::TICK_DT);
            while !matches!(p.state, State::Run { .. }) {
                p.update(&roll, &r, t::TICK_DT);
            }
            let mut rolled = 0.0;
            while rolled < secs {
                assert!(
                    p.update(&roll, &r, t::TICK_DT).is_none(),
                    "구르는 동안은 타가 없다"
                );
                rolled += t::TICK_DT;
            }
            assert_eq!(
                p.run_ready(),
                rolled >= t::RUN_MIN,
                "땅이 우는 때 = 치는 때"
            );
            let mut out = p.update(&Actions::default(), &r, t::TICK_DT);
            if rolled >= t::RUN_MIN {
                assert!(out.is_some(), "넉넉히 굴렀으면 뗀 틱에 편다");
            } else {
                assert!(out.is_none(), "덜 굴렀으면 뗀 틱에는 펴지 않는다");
                let mut back = 0.0;
                while out.is_none() {
                    assert!(
                        matches!(p.state, State::Curl { .. }) && p.shell_up(),
                        "다시 말린 동안은 튕겨 낸다 {:?}",
                        p.state
                    );
                    out = p.update(&Actions::default(), &r, t::TICK_DT);
                    back += t::TICK_DT;
                }
                let rest = t::CURL_TIME - t::CURL_ROLL_START - rolled;
                assert!(
                    (back - rest).abs() <= t::TICK_DT * 2.5,
                    "다시 말린 시간 {back} — 톡의 남은 시간 {rest}"
                );
            }
            let s = out.expect("펴는 틱에 타가 나간다");
            assert!(matches!(p.state, State::Free) && p.burrow_cd > 0.0);
            (s, p.events.clone())
        };

        // 넉넉히 굴렀다: 둘레를 친다.
        for secs in [t::RUN_MIN, 0.5] {
            let mut p = kongi();
            let (s, ev) = roll_for(&mut p, secs);
            assert_eq!((s.kind, s.damage), (StrikeKind::Stomp, t::CURL_SLAM_DAMAGE));
            assert!(
                matches!(s.shape, Shape::Circle { center, r } if r == t::SHOVE_RADIUS && (center - p.pos).length() < 0.01),
                "펴는 자리 둘레"
            );
            assert!(ev.contains(&Event::Slam) && ev.contains(&Event::Uncurl));
            assert!(!ev.contains(&Event::Shove));
            assert_eq!(p.slam_radius(), t::SHOVE_RADIUS);
        }

        // 덜 굴렀다: 밀치기만.
        let mut p = kongi();
        let (s, ev) = roll_for(&mut p, t::RUN_MIN * 0.5);
        assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0));
        assert!(ev.contains(&Event::Shove) && !ev.contains(&Event::Slam));

        // 제자리에서 오래 쥐었다 펴도 밀치기만(구르지 않았다).
        let mut p = kongi();
        p.update(&press_dodge(), &r, t::TICK_DT);
        let held = Actions {
            dodge_held: true,
            ..Default::default()
        };
        let mut out = None;
        for _ in 0..400 {
            out = p.update(&held, &r, t::TICK_DT);
            if out.is_some() {
                break;
            }
        }
        let s = out.expect("다 버티면 편다");
        assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0));
        assert!(!p.events.contains(&Event::Slam));

        // 재주 펴며 밀기: 굴러 와 펴기는 더 넓고, 피해는 재주의 밀기보다도 재주 없는 쪽보다도 낮지 않다.
        let mut w = kongi();
        w.talents.pick[crate::talents::Slot::Burrow.index()] = 2;
        let (s, ev) = roll_for(&mut w, 0.5);
        assert_eq!(s.kind, StrikeKind::Stomp);
        assert!(s.damage >= t::CURL_SLAM_DAMAGE && s.damage >= t::TAL_PUSH_DAMAGE);
        assert!(matches!(s.shape, Shape::Circle { r, .. } if r == t::TAL_PUSH_RADIUS));
        assert!(ev.contains(&Event::Slam));
        // 재주를 골라도 덜 구르면 제자리 펴기와 같은 센 밀기(피해 1).
        let mut w = kongi();
        w.talents.pick[crate::talents::Slot::Burrow.index()] = 2;
        let (s, ev) = roll_for(&mut w, t::RUN_MIN * 0.5);
        assert_eq!((s.kind, s.damage), (StrikeKind::Stomp, t::TAL_PUSH_DAMAGE));
        assert!(!ev.contains(&Event::Slam));
    }

    /// "조금 긴 톡"(0492 보충): 방향을 넣고 0.2초 넘게 눌렀다 떼면 굴러 가기에 들었다 그 자리에서 펴져, 튕겨 내는 시간이
    /// 톡의 0.42초에서 0.2초로 뚝 떨어졌다. 이제 덜 구르고 떼면 톡의 남은 시간만큼 다시 말린다 — 누른 길이를 한 틱씩 늘려도
    /// 튕겨 내는 시간은 조금씩만 준다(한 틱에 세 틱 0.05초까지 — 전엔 한 틱에 0.23초가 떨어졌다). 넉넉히 구른(`RUN_MIN`)
    /// 굴러 와 펴기는 그대로 뗀 틱에 둘레를 친다.
    #[test]
    fn a_slightly_long_tap_curls_back_for_the_rest_of_the_tap() {
        let r = room();
        let east = vec2(1.0, 0.0);
        let go = Actions {
            dodge_held: true,
            move_dir: east,
            ..Default::default()
        };
        let steer = Actions {
            move_dir: east,
            ..Default::default()
        };
        // 방향을 넣은 채 `press`틱 누르고 뗀다(방향은 그대로). (튕겨 낸 틱 수, 펴는 틱의 타, 굴러 간 틱 수)
        let run = |press: usize| -> (usize, Strike, usize) {
            let mut p = kongi();
            let (mut shell, mut rolled) = (0, 0);
            let mut out = p.update(&Actions { dodge: true, ..go }, &r, t::TICK_DT);
            let mut n = 1;
            while out.is_none() {
                shell += p.shell_up() as usize;
                rolled += matches!(p.state, State::Run { .. }) as usize;
                assert!(n < 200, "펴지 않는다 {:?}", p.state);
                out = p.update(if n < press { &go } else { &steer }, &r, t::TICK_DT);
                n += 1;
            }
            assert!(matches!(p.state, State::Free) && p.burrow_cd > 0.0);
            (shell, out.unwrap(), rolled)
        };
        let secs = |ticks: usize| ticks as f32 * t::TICK_DT;
        let tap = run(3);
        assert!(
            (secs(tap.0) - t::CURL_TIME).abs() < 0.04,
            "톡 {}",
            secs(tap.0)
        );
        let mut was = tap.0;
        for press in 1..=40 {
            let (shell, s, rolled) = run(press);
            assert!(
                shell <= was && was - shell <= 3,
                "누른 {:.3}초: 튕겨 내는 시간이 {:.3} → {:.3}초로 뛴다",
                secs(press),
                secs(was),
                secs(shell)
            );
            was = shell;
            if secs(rolled) >= t::RUN_MIN {
                // 넉넉히 굴렀다: 굴러 와 펴기 — 다시 말리지 않고, 튕겨 낸 것은 굴러 가기 전까지뿐.
                assert_eq!((s.kind, s.damage), (StrikeKind::Stomp, t::CURL_SLAM_DAMAGE));
                assert!((secs(shell) - t::CURL_ROLL_START).abs() < 0.04);
            } else {
                // 덜 굴렀거나 구르지 않았다: 밀치기만 — 튕겨 낸 시간과 굴러 간 시간을 더하면 톡 하나.
                assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0));
                assert!(
                    (secs(shell + rolled) - t::CURL_TIME).abs() < 0.04,
                    "누른 {:.3}초: 말기 {:.3} + 구르기 {:.3}",
                    secs(press),
                    secs(shell),
                    secs(rolled)
                );
            }
        }
        // 잰 값(결정 0492 보충 · PR 글): 누른 길이마다 튕겨 내는 시간.
        for press in [6, 12, 15, 18, 21, 24, 30] {
            let (shell, s, rolled) = run(press);
            println!(
                "누른 {:.2}초 → 튕겨 냄 {:.3}초 · 굴러 감 {:.3}초 · 펴는 타 {:?} {}",
                secs(press),
                secs(shell),
                secs(rolled),
                s.kind,
                s.damage
            );
        }
        let (shell, _, _) = run(18);
        assert!(
            (secs(shell) - 0.33).abs() < 0.03,
            "0.30초 → {}",
            secs(shell)
        );
    }

    /// 다시 말린 동안(0492 보충) 회피를 또 눌러도 말기와 구르기를 번갈아 이어 갈 수 없다: 다시 굴러 가지 않고, 쥐어도 버티기로
    /// 늘어나지 않고, 톡 하나의 시간에 펴져 대기가 돈다 — 튕겨 내는 시간의 합은 톡 하나를 넘지 않는다.
    #[test]
    fn curling_back_cannot_be_chained_into_more_rolls() {
        let r = room();
        let east = vec2(1.0, 0.0);
        let go = Actions {
            dodge_held: true,
            move_dir: east,
            ..Default::default()
        };
        let press = Actions { dodge: true, ..go };
        let steer = Actions {
            move_dir: east,
            ..Default::default()
        };
        // 다시 말린 뒤의 손: 계속 쥐기 · 틱마다 새로 누르기 · 두 틱 쥐고 한 틱 떼기를 되풀이.
        for h in 0..3 {
            let mut p = kongi();
            p.update(&press, &r, t::TICK_DT);
            while !matches!(p.state, State::Run { .. }) {
                p.update(&go, &r, t::TICK_DT);
            }
            let mut shell = (t::CURL_ROLL_START / t::TICK_DT).round() as usize;
            // 굴러 가기에 든 다음 틱에 뗀다 → 다시 말린다.
            assert!(p.update(&steer, &r, t::TICK_DT).is_none());
            assert!(matches!(p.state, State::Curl { .. }), "{:?}", p.state);
            let mut out = None;
            let mut k = 0;
            while out.is_none() {
                assert!(
                    matches!(p.state, State::Curl { .. }),
                    "손 {h}: 다시 굴러 간다 {:?}",
                    p.state
                );
                shell += 1;
                let act = match h {
                    0 => &go,
                    1 => &press,
                    _ if k % 3 == 2 => &steer,
                    _ => &press,
                };
                out = p.update(act, &r, t::TICK_DT);
                k += 1;
                assert!(k < 60, "손 {h}: 버티기로 늘어난다");
            }
            let s = out.unwrap();
            assert_eq!((s.kind, s.damage), (StrikeKind::Shove, 0), "손 {h}");
            assert!(matches!(p.state, State::Free) && p.burrow_cd > 0.0);
            assert!(
                shell as f32 * t::TICK_DT <= t::CURL_TIME + t::TICK_DT,
                "손 {h}: 튕겨 낸 시간 {}",
                shell as f32 * t::TICK_DT
            );
            // 펴진 뒤에는 대기 — 바로 또 눌러도 말리지 않는다.
            for _ in 0..6 {
                p.update(&press, &r, t::TICK_DT);
                assert!(!p.shell_up(), "손 {h}: 대기 중에 다시 말린다");
            }
            // 대기가 돌고 새로 말면 여느 때처럼 굴러 간다(막힘이 남지 않는다).
            for _ in 0..600 {
                p.update(&Actions::default(), &r, t::TICK_DT);
            }
            p.update(&press, &r, t::TICK_DT);
            let mut n = 0;
            while matches!(p.state, State::Curl { .. }) && n < 60 {
                p.update(&go, &r, t::TICK_DT);
                n += 1;
            }
            assert!(
                matches!(p.state, State::Run { .. }),
                "손 {h}: {:?}",
                p.state
            );
        }
    }

    /// 굴러 박기: 게이지가 차면 공으로 굴러 가며 타격을 낸다. 벽에 닿으면 되비쳐 계속 구르고(스윙 번호가 바뀌어 같은 적을 다시
    /// 친다), 튕기기를 다 쓰면 멈춘다. 구르는 동안은 안 맞는다.
    #[test]
    fn roll_bounces_off_walls_then_stops() {
        let r = room();
        let mut p = kongi();
        p.sp = t::SP_MAX;
        let go = Actions {
            special: true,
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        };
        let s = p.update(&go, &r, t::TICK_DT);
        assert!(matches!(p.state, State::Roll { .. }), "{:?}", p.state);
        assert!(p.is_invulnerable());
        let _ = s;
        let first = p.swing_id;
        let mut walls = 0;
        let mut ids = vec![first];
        for _ in 0..400 {
            let s = p.update(&Actions::default(), &r, t::TICK_DT);
            if p.events.contains(&Event::RollWall) {
                walls += 1;
                // 튕긴 벽의 바깥(0395): 단위 벡터, 굴러가던 쪽과 마주한다(월드가 닿은 자리에 흙을 튀긴다).
                assert!((p.wall_normal.length() - 1.0).abs() < 1e-3);
            }
            if let Some(s) = s {
                assert_eq!(s.kind, StrikeKind::Roll);
                if !ids.contains(&s.id) {
                    ids.push(s.id);
                }
            }
            if !matches!(p.state, State::Roll { .. }) {
                break;
            }
        }
        assert!(!matches!(p.state, State::Roll { .. }), "멈춘다");
        assert!(walls >= 1, "벽에 닿았다");
        assert!(ids.len() >= 2, "튕긴 뒤엔 새 스윙 {ids:?}");
        assert!(walls as u32 <= t::ROLL_BOUNCES + 1);
    }
}
