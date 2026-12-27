//! 2장 T3 동행과 함께 치기(`docs/chapter-2/systems.md` S11 T3 · S7b · 0331): 곁에서 걷는 동행, 이어 치기,
//! 맞잡은 손 칸, 함께 치기. 동행은 맞지 않고, 노려지지 않고, 쓰러지지 않는다.
//! 동행은 저마다 제 몸의 수를 쓴다(0378): 모모 — 이어 차기·차올려 받기, 콩이 — 이어 박치기·굴려 보내기
//! (1장에서 플레이어로 쓰는 웅크리기·구르기·박치기와 같은 몸짓), 수수 — 이어 치기·줄 당기기(갈고리 줄을 던져 걸고
//! Naïl과 둘이 당긴다 — 줄 위의 적이 끌려와 뒤집힌다, 0408), 도토 — 이어 열매 던지기·쪼개 치기(Naïl 앞으로 던져 올린
//! 큰 열매를 Naïl이 쳐서 여섯 조각을 부채꼴로 흩는다, 0421).

use super::*;

/// 함께 치기의 빛(맞잡은 손 — 따뜻한 복숭아색).
pub const HAND_GLOW: Color = Color::new(1.0, 0.78, 0.55, 1.0);
/// 쪼개 치기의 열매 껍질 빛(도토리 갈색 — 그림과 튀는 조각이 같이 쓴다).
pub const NUT_SHELL: Color = Color::new(0.66, 0.42, 0.2, 1.0);

/// 손 칸을 쓸 수 있을 때 버튼과 HUD가 고르는 같은 대상.
enum HandTarget {
    Together(Who),
    Call(Who),
}

impl World {
    fn hand_busy(&self) -> bool {
        self.companion.is_some_and(|c| c.busy())
            || self
                .helper
                .is_some_and(|h| h.step == crate::wild::HelpStep::Come)
    }

    fn can_use_hand(&self) -> bool {
        self.player.is_alive()
            && self.player.on_foot()
            && !self.aboard
            && !self.wants_free()
            && !self.hand_busy()
    }

    fn hand_target(&self) -> Option<HandTarget> {
        if !self.can_use_hand() {
            return None;
        }
        self.companion
            .filter(|c| c.beside(self.player.pos) && !self.companion_seated())
            .map(|c| HandTarget::Together(c.who))
            .or_else(|| self.callable().map(HandTarget::Call))
    }

    /// 머리 위 두 손 표시: 실제로 쓸 수 있으면 곁에서 또렷이, 먼 동행은 다가오라는 옅은 표시.
    pub fn companion_hand_marker(&self) -> Option<bool> {
        let c = self.companion.as_ref()?;
        (self.hand.full() && self.can_use_hand() && !self.companion_seated())
            .then(|| c.beside(self.player.pos))
    }

    /// 플레이어 틱 전: 손 칸이 가득할 때 특기를 누르면 — 동행 곁이면 함께 치기, 아니면 낀 배운 손(0471)의 이웃이 달려온다.
    /// 이번 틱의 특기 입력은 먹는다(평소 필살기가 같이 나가지 않게). 둘 다 아니면 아무것도 하지 않는다(평소 필살기).
    pub(super) fn together_press(&mut self, a: &Actions) -> Option<Actions> {
        // 줄에 묶였을 때는 곁에 동행이 있어도 먼저 평소 필살기로 줄을 끊는다.
        if !a.special || self.wants_free() {
            return None;
        }
        // 함께 치기 한가운데·막 부른 참: 같은 누름이 다시 와도 평소 필살기로 새지 않게 먹는다.
        if !self.hand_busy() {
            if !self.hand.full() {
                return None;
            }
            let p = self.player.pos;
            let f = self.player.facing.normalize_or(vec2(1.0, 0.0));
            match self.hand_target()? {
                HandTarget::Together(_) => {
                    let mut c = self.companion?;
                    self.hand.fill = 0.0;
                    self.begin_move(&mut c, p, f, false);
                    self.companion = Some(c);
                    self.note_cheer();
                }
                HandTarget::Call(who) => {
                    self.hand.fill = 0.0;
                    let stand = self.help_stand(who, p);
                    let home = stand.unwrap_or_else(|| self.help_edge(p, f.x >= 0.0));
                    self.helper = Some(crate::wild::Helper::new(who, home, stand.is_some()));
                    self.juice.audio.play(sfx::Id::Dodge);
                    self.juice.fx.push(ring(p, 3.0, 18.0, 0.2, HAND_GLOW));
                }
            }
        }
        let mut a = *a;
        a.special = false;
        Some(a)
    }

    /// 지금 부르면 올 이웃(배운 손, 0471): 들판과 들판의 굴에서만. 그 이웃이 이미 동행이면 부를 것이 없고, 강 위의 배·오르는
    /// 바구니(한 화면 지역 — 둘레가 흐른다)에는 뛰어들 데가 없다.
    pub fn callable(&self) -> Option<Who> {
        if self.adv.place != Place::Wild && self.cave.is_none() {
            return None;
        }
        if matches!(
            self.adv.region,
            Some(crate::wild::DRIFT) | Some(crate::wild::LIFT)
        ) {
            return None;
        }
        self.learned_hand
            .filter(|w| self.helper.is_none() && self.companion.is_none_or(|c| c.who != *w))
    }

    /// 배운 손을 끼고 부를 수 있는 곳에 있다(이웃이 와 있는 동안도 — 그동안 친 것도 손 칸에 찬다).
    fn holds_hand(&self) -> bool {
        self.helper.is_some() || self.callable().is_some()
    }

    /// 손을 쓸 수 없는 순간에도 모아 둔 양은 보여 준다(예: 동행과 떨어져 있음).
    pub fn hand_gauge_visible(&self) -> bool {
        self.companion.is_some() || self.holds_hand()
    }

    /// 지금 조건에서 칸이 가득 차면 나올 얼굴. 기다리는 동행이나 이미 온 이웃은 예고하지 않는다.
    pub fn hand_face(&self) -> Option<Who> {
        self.hand_target().map(|target| match target {
            HandTarget::Together(who) | HandTarget::Call(who) => who,
        })
    }

    /// 줄에 발이 묶였고 필살기가 찼다: 필살기는 묶인 것을 끊는 손이다(0422·0434) — 그때는 이웃이 가로채지 않는다.
    fn wants_free(&self) -> bool {
        self.player.bound > 0.0 && self.player.sp_full()
    }

    /// 달려올 이웃이 이 지도에 서 있고 화면 안이면 그 자리.
    fn help_stand(&self, who: Who, p: Vec2) -> Option<Vec2> {
        if self.adv.place != Place::Wild {
            return None;
        }
        let view = crate::view::size();
        let folk = crate::hands::HANDS.iter().find(|h| h.who == who)?.folk;
        self.folk_here()
            .into_iter()
            .filter(|(k, _)| *k == folk)
            .map(|(_, q)| q)
            .find(|q| (q.x - p.x).abs() < view.x * 0.5 && (q.y - p.y).abs() < view.y * 0.5)
    }

    /// `p` 높이의 화면 밖 자리(왼쪽 | 오른쪽).
    fn help_edge(&self, p: Vec2, left: bool) -> Vec2 {
        let x = if left {
            self.adv.cam.x - 24.0
        } else {
            self.adv.cam.x + crate::view::size().x + 24.0
        };
        vec2(x, p.y - 8.0)
    }

    /// 달려온 이웃 한 틱: 플레이어 곁으로 뛰어들고(그동안 플레이어가 움직이면 따라간다) → 제 몫 → 온 쪽으로 돌아간다.
    pub(super) fn tick_helper(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        use crate::wild::HelpStep;
        let Some(mut h) = self.helper else { return };
        let p = self.player.pos;
        let f = self.player.facing.normalize_or(vec2(1.0, 0.0));
        h.c.prev_pos = h.c.pos;
        match h.step {
            HelpStep::Come => {
                h.t += dt;
                let k = (h.t / t::HELP_COME).min(1.0);
                let to = match h.c.who {
                    Who::Momo => p - f * 14.0,
                    Who::Kongi => p + f * 12.0,
                    _ => self.companion_post(p, f),
                };
                h.c.pos = h.home.lerp(to, k);
                h.c.face_left = to.x < h.home.x;
                if k >= 1.0 {
                    h.step = HelpStep::Act;
                    puff(
                        &mut self.juice.fx,
                        h.c.pos + vec2(0.0, 4.0),
                        3,
                        self.biome.dust(),
                        6.0,
                        0.4,
                    );
                    self.begin_move(&mut h.c, p, f, true);
                }
            }
            HelpStep::Act => {
                h.c.pose = (h.c.pose - dt).max(0.0);
                h.c.unroll = (h.c.unroll - dt).max(0.0);
                let acting = self.tick_move(&mut h.c, f, true, dt, deaths);
                if !acting && h.c.pose <= 0.0 && h.c.unroll <= 0.0 {
                    h.step = HelpStep::Go;
                    h.t = 0.0;
                    h.from = h.c.pos;
                    if !h.stood {
                        // 그새 카메라가 움직였다: 지금 가까운 쪽 화면 밖으로.
                        let mid = self.adv.cam.x + crate::view::size().x * 0.5;
                        h.home = self.help_edge(h.from, h.from.x < mid);
                    }
                }
            }
            HelpStep::Go => {
                h.t += dt;
                let k = (h.t / t::HELP_GO).min(1.0);
                h.c.pos = h.from.lerp(h.home, k);
                h.c.face_left = h.home.x < h.from.x;
                if k >= 1.0 {
                    self.helper = None;
                    return;
                }
            }
        }
        self.helper = Some(h);
    }

    /// 제 수를 연다(함께 치기 = 곁의 동행 · `solo` = 달려온 이웃이 Naïl의 받는 타 없이 혼자).
    fn begin_move(&mut self, c: &mut crate::wild::Companion, p: Vec2, f: Vec2, solo: bool) {
        c.dash = None;
        if c.who == Who::Kongi {
            // 콩이는 Naïl 앞에 뛰어들어 몸을 만다 — Naïl이 그 등딱지를 쳐서 굴려 보낸다(`tick_move`). 혼자면 바로 굴러 간다.
            let front = p + f * 12.0;
            c.pos = if self.room.is_solid(front, 4.0) {
                p
            } else {
                front
            };
            c.prev_pos = c.pos;
            c.face_left = f.x < 0.0;
            c.roll = None;
            c.kick = Some(if solo { 0.06 } else { t::TOGETHER_ROLL_DELAY });
            self.juice.audio.play(sfx::Id::Dodge);
            burst(&mut self.juice.fx, c.pos, 5, DIRT, 45.0);
            self.juice.fx.push(ring(p, 3.0, 18.0, 0.2, HAND_GLOW));
            return;
        }
        if c.who == Who::Susu {
            // 수수(0408): 보는 쪽으로 갈고리 줄을 던진다 — 걸리면 Naïl과 둘이 당긴다(`tick_move`).
            let to = self.pull_reach(p, f, t::TOGETHER_PULL_LEN * reach(solo));
            c.pull = Some(crate::wild::Pull {
                from: p,
                to,
                dir: f,
                out: 0.0,
                hold: 0.0,
            });
            c.face_left = f.x < 0.0;
            c.pose = t::TOGETHER_PULL_OUT;
            self.juice.audio.play(sfx::Id::Dodge);
            self.juice.fx.push(ring(p, 3.0, 18.0, 0.2, HAND_GLOW));
            return;
        }
        if c.who == Who::Doto {
            // 도토(0421): Naïl 앞으로 큰 열매를 던져 올린다 — 떨어지는 순간 Naïl이 쳐서 쪼갠다(`tick_move`). 혼자면
            // 떨어지며 저절로 쪼개진다.
            let front = p + f * t::TOGETHER_SPLIT_FRONT;
            let at = if self.room.is_solid(front, 3.0) {
                p
            } else {
                front
            };
            c.rolls = c.rolls.wrapping_add(1);
            c.split = Some(crate::wild::Split {
                from: c.pos + vec2(0.0, -4.0),
                at,
                dir: f,
                toss: 0.0,
                out: 0.0,
                live: 0b11_1111,
                id: self.move_id(c.rolls, solo) | 0x0800_0000,
            });
            c.face_left = at.x < c.pos.x;
            c.pose = 0.3;
            self.juice.audio.play(sfx::Id::Dodge);
            self.juice.fx.push(ring(p, 3.0, 18.0, 0.2, HAND_GLOW));
            return;
        }
        if solo {
            // 모모 혼자: 띄우지 않고 뛰어든 기세로 바로 찬다.
            c.kick = Some(0.08);
            return;
        }
        // 모모: Naïl이 발밑 흙을 터뜨려 둘레의 적을 띄운다(묶어 둔다) — 차는 것은 모모.
        for e in &mut self.enemies {
            if e.alive
                && e.hittable()
                && !e.is_boss()
                && e.pos.distance(p) < t::TOGETHER_R
                && self.room.same_level(p, e.pos)
            {
                e.hurt(0, Vec2::ZERO, 0.0, t::TOGETHER_LIFT);
                burst(&mut self.juice.fx, e.pos, 4, DIRT, 60.0);
            }
        }
        // 모모는 Naïl의 등 뒤로 뛰어든다.
        c.pos = p - f * 14.0;
        c.kick = Some(t::TOGETHER_KICK_DELAY);
        self.juice
            .fx
            .push(ring(p, 4.0, t::TOGETHER_R, 0.25, HAND_GLOW));
        clods(&mut self.juice.fx, p, 10, DIRT, 110.0);
        self.juice.audio.play(sfx::Id::Emerge);
        self.juice.feel.add_trauma(t::TOGETHER_LIFT_SHAKE);
    }

    /// 굴림·쪼개기의 타 번호(한 적은 한 번 — `Enemy::last_hit_by`). 달려온 이웃은 부를 때마다 새 몸이라 제 셈이 늘 1이다 —
    /// 월드 시계(틱)로 센다. 동행의 셈과 겹치지 않게 한 자리(`0x0400_0000`)를 따로 쓴다.
    fn move_id(&self, rolls: u32, solo: bool) -> u32 {
        let n = if solo {
            0x0400_0000 | ((self.time / t::TICK_DT) as u32 & 0x03FF_FFFF)
        } else {
            rolls & 0x03FF_FFFF
        };
        crate::wild::ROLL_ID_BASE | n
    }

    /// 지키기 동안 처음이면 숨어 있던 포포가 한마디(H-4, 0347) — 함께 친 뒤에 튼다(`together_landed`).
    fn note_cheer(&mut self) {
        if let Some(g) = self.guard.as_mut().filter(|g| g.live() && !g.cheered) {
            g.cheered = true;
            self.cheer_due = true;
        }
    }

    /// 함께 친 순간(모모의 차기·Naïl이 콩이를 친 때): 셈과 포포의 한마디.
    /// 달려온 이웃의 몫(`solo`)은 "함께 친" 셈에 넣지 않는다.
    fn together_landed(&mut self, solo: bool) {
        if solo {
            return;
        }
        self.stats.together += 1;
        if std::mem::take(&mut self.cheer_due) {
            self.adv.events.push(crate::adventure::AdvEvent::GuardBeat(
                crate::adventure::GuardBeat::Together,
            ));
        }
    }

    /// 동행 콩이가 둑 허리 끝의 디딤돌 자리로 가는 때(0378): 플레이어가 같은 높이에서 그 자리 곁에 오면 콩이가 먼저 가서
    /// 몸을 만다 — 오르는 것은 그 자리의 말린 콩이에게 말을 걸어서(`lore::KONGI_STEP`, 0371). 그 자리.
    pub(crate) fn kongi_park(&self) -> Option<Vec2> {
        let c = self.companion.as_ref()?;
        if c.who != Who::Kongi || c.busy() {
            return None;
        }
        let step = self.wild_mark(crate::lore::KONGI_STEP)?;
        let p = self.player.pos;
        (p.distance(step) < t::KONGI_PARK_R && self.room.same_level(p, step)).then_some(step)
    }

    /// 동행이 디딤돌 자리에 앉아 있다 — 그동안은 들판의 사람(말린 콩이)으로 보이고 동행은 그리지 않는다.
    pub fn companion_seated(&self) -> bool {
        match (self.kongi_park(), self.companion.as_ref()) {
            (Some(step), Some(c)) => c.pos.distance(step) < 1.5,
            _ => false,
        }
    }

    /// 플레이어가 맞혔다(손 타격, 탄 빼고): 손 칸이 차고(박자 맞춘 타면 더), 동행이 곁이면 맞은 적을 이어 찬다.
    pub(super) fn together_on_hit(&mut self, at: Vec2, on_beat: bool) {
        let k = t::HAND_HIT + if on_beat { t::HAND_BEAT } else { 0.0 };
        let Some(mut c) = self.companion else {
            // 동행 없이 배운 손만 꼈으면 조금 느리게(0471).
            if self.holds_hand() {
                self.hand.add(k * t::HAND_ALONE);
            }
            return;
        };
        self.hand.add(k);
        if c.follow_cd <= 0.0
            && !c.busy()
            && c.dash.is_none()
            && self.kongi_park().is_none()
            && c.pos.distance(at) < t::COMP_FOLLOW_R
        {
            c.dash = Some((at, t::COMP_FOLLOW_DELAY));
            c.follow_cd = t::COMP_FOLLOW_CD;
            self.companion = Some(c);
        }
    }

    /// 받아쳤다: 손 칸이 크게 찬다(동행이 있거나 배운 손을 꼈을 때만 — 칸은 누군가와 맞잡는 것).
    pub(super) fn together_on_parry(&mut self) {
        if self.companion.is_some() {
            self.hand.add(t::HAND_PARRY);
        } else if self.holds_hand() {
            self.hand.add(t::HAND_PARRY * t::HAND_ALONE);
        }
    }

    /// 적 틱 뒤: 동행이 걷고(곁 자리로), 이어 치러 달려가 차고, 함께 치기의 차기를 한다.
    pub(super) fn tick_companion(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let Some(mut c) = self.companion else { return };
        // 곁에 있기만 해도 손 칸이 조금씩 찬다(0379) — 함께 치는 동안·디딤돌에 앉은 동안은 빼고.
        if !c.busy() && !self.companion_seated() {
            self.hand.add(t::HAND_IDLE * dt);
        }
        c.prev_pos = c.pos;
        c.follow_cd = (c.follow_cd - dt).max(0.0);
        c.pose = (c.pose - dt).max(0.0);
        c.unroll = (c.unroll - dt).max(0.0);
        let p = self.player.pos;
        let facing = self.player.facing.normalize_or(vec2(1.0, 0.0));
        if self.aboard {
            // 나룻배(0367): 동행은 배에 같이 탄다 — 고물 쪽에 앉는다(콩이는 물에 들어가지 않는다).
            if let Some(b) = self.pilot {
                let back = if b.face_left { 9.0 } else { -9.0 };
                let (now, _) = crate::wild::Pilot::seat(b.pos, b.face_left);
                let (was, _) = crate::wild::Pilot::seat(b.prev, b.face_left);
                c.pos = now + vec2(back, -1.0);
                c.prev_pos = was + vec2(back, -1.0);
                c.face_left = b.face_left;
            }
            c.kick = None;
            c.roll = None;
            c.dash = None;
            self.companion = Some(c);
            return;
        }
        if self.tick_move(&mut c, facing, false, dt, deaths) {
            // 함께 치기 한가운데.
        } else if c.unroll > 0.0 {
            // 몸을 펴는 동안은 그 자리.
        } else if let Some((at, left)) = c.dash {
            let d = at - c.pos;
            let step = t::COMP_SPEED * 2.2 * dt;
            // 도토(0421)는 달려가지 않고 그 자리에서 열매를 던진다(systems T3 "도토 = 열매 던지기").
            if d.length() > 10.0 && c.who != Who::Doto {
                c.pos += d.normalize() * step.min(d.length() - 10.0);
            }
            if d.x.abs() > 0.5 {
                c.face_left = d.x < 0.0;
            }
            if left - dt > 0.0 {
                c.dash = Some((at, left - dt));
            } else {
                c.dash = None;
                c.pose = 0.25;
                self.companion_kick(c.pos, at, deaths);
            }
        } else {
            // 걸을 때 서는 자리 — 동행 콩이는 둑 허리 끝에서 디딤돌 자리로 먼저 간다(`kongi_park`).
            let parked = self.kongi_park();
            let post = parked.unwrap_or_else(|| self.companion_post(p, facing));
            let d = post - c.pos;
            if d.length() > t::TAIL_FAR {
                // 멀리 떨어졌다(화면 밖): 곁에 다시 선다.
                c.pos = post;
                c.prev_pos = post;
            } else if d.length() > if parked.is_some() { 0.0 } else { 0.5 } {
                // 가까울수록 느리게(거리에 비례, `COMP_EASE`) — 같은 빠르기로 따라잡고 2px 안에서 섰다 다시 걷던 것이
                // 걷기·서기 칸을 몇 프레임마다 번갈아 떨리듯 보였다(◆4 뒤 사장 "모모 동행할 때 떨리는 것처럼 움직임").
                let v = (d.length() * t::COMP_EASE).min(t::COMP_SPEED);
                let next = c.pos + d.normalize() * (v * dt).min(d.length());
                // 허공 칸(벼랑 밖·끊긴 줄)으로는 걸어 나가지 않는다(0439) — 이미 허공 위면(옮겨 선 직후) 빠져나오기는 한다.
                if !self.room.over_air(next) || self.room.over_air(c.pos) {
                    c.pos = next;
                }
                // 몸 방향은 옆으로 뚜렷이 갈 때만 바꾼다(곁 자리가 플레이어 둘레를 돌 때 좌우로 깜빡이지 않게).
                if d.x.abs() > 4.0 {
                    c.face_left = d.x < 0.0;
                }
            }
        }
        self.companion = Some(c);
    }

    /// 제 수를 한 틱(함께 치기·달려온 이웃이 같이 쓴다). 하는 중이었으면 true.
    fn tick_move(
        &mut self,
        c: &mut crate::wild::Companion,
        facing: Vec2,
        solo: bool,
        dt: f32,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) -> bool {
        if let Some(mut sp) = c.split {
            // 쪼개 치기(0421): 던진 열매가 떨어지면 Naïl이 쳐서 조각 여섯이 부채꼴로 난다.
            if !sp.struck() {
                sp.toss += dt / t::TOGETHER_SPLIT_TOSS;
                if sp.struck() {
                    sp.toss = 1.0;
                    // 치는 순간의 보는 쪽으로(던지는 동안 돌아섰으면 그쪽으로 쪼갠다).
                    sp.dir = facing;
                    self.together_swat(sp.at, facing, solo);
                    burst(&mut self.juice.fx, sp.at, 6, NUT_SHELL, 120.0);
                }
                c.split = Some(sp);
            } else {
                let len = t::TOGETHER_SPLIT_LEN * reach(solo);
                let mut go = t::TOGETHER_SPLIT_SPEED * dt;
                while go > 0.0 && sp.live != 0 && sp.out < len {
                    let s = go.min(4.0).min(len - sp.out);
                    sp.out += s;
                    go -= s;
                    for i in 0..crate::wild::SPLIT_FAN.len() {
                        if sp.live & (1 << i) == 0 {
                            continue;
                        }
                        let q = sp.shard(i);
                        if self.room.is_solid(q, 1.0) || !self.room.same_level(sp.at, q) {
                            sp.live &= !(1 << i);
                            burst(&mut self.juice.fx, q, 2, NUT_SHELL, 50.0);
                            continue;
                        }
                        self.split_hits(q, sp.shard_dir(i), sp.id, solo, deaths);
                    }
                }
                c.split = (sp.live != 0 && sp.out < len).then_some(sp);
            }
        } else if let Some(mut pl) = c.pull {
            // 줄 당기기(0408): 갈고리가 날아가 걸리면 둘이 당긴다 — 줄 위의 적이 Naïl 쪽으로 끌려와 뒤집힌다.
            if pl.out < 1.0 {
                pl.out += dt / t::TOGETHER_PULL_OUT;
                if pl.out >= 1.0 {
                    pl.out = 1.0;
                    pl.hold = t::TOGETHER_PULL_HOLD;
                    c.pose = 0.3;
                    self.pull_hits(pl, solo, deaths);
                }
                c.pull = Some(pl);
            } else if pl.hold - dt > 0.0 {
                pl.hold -= dt;
                c.pull = Some(pl);
            } else {
                c.pull = None;
            }
        } else if let Some(k) = c.kick {
            if k - dt > 0.0 {
                c.kick = Some(k - dt);
            } else {
                c.kick = None;
                c.face_left = facing.x < 0.0;
                if c.who == Who::Kongi {
                    c.rolls = c.rolls.wrapping_add(1);
                    c.roll = Some(crate::wild::Roll {
                        dir: facing,
                        left: t::TOGETHER_ROLL_DIST * reach(solo),
                        id: self.move_id(c.rolls, solo),
                    });
                    self.together_swat(c.pos, facing, solo);
                } else {
                    c.pose = 0.3;
                    self.together_kick(c.pos, facing, solo, deaths);
                }
            }
        } else if let Some(mut r) = c.roll {
            // 굴려 보내기: 4px씩 나아가며(벽을 뚫지 않게) 닿는 적을 한 번씩 민다.
            let mut go = t::TOGETHER_ROLL_SPEED * dt;
            let mut wall = false;
            while go > 0.0 && r.left > 0.0 {
                let s = go.min(4.0).min(r.left);
                let next = c.pos + r.dir * s;
                if self.room.is_solid(next, 4.0) || !self.room.same_level(c.pos, next) {
                    wall = true;
                    break;
                }
                c.pos = next;
                r.left -= s;
                go -= s;
                self.roll_hits(c.pos, r, solo, deaths);
            }
            if r.dir.x.abs() > 0.3 {
                c.face_left = r.dir.x < 0.0;
            }
            if wall || r.left <= 0.0 {
                c.roll = None;
                c.unroll = t::TOGETHER_UNROLL;
                if wall {
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::ROLL_WALL_SHAKE);
                    self.juice.fx.push(ring(c.pos, 3.0, 16.0, 0.2, DIRT));
                    burst(&mut self.juice.fx, c.pos, 8, DIRT, 100.0);
                } else {
                    self.juice.fx.push(ring(c.pos, 2.0, 9.0, 0.16, DIRT));
                }
            } else {
                c.roll = Some(r);
                if ((self.time * 60.0) as u32).is_multiple_of(4) {
                    burst(&mut self.juice.fx, c.pos + vec2(0.0, 4.0), 1, DIRT, 30.0);
                }
            }
        } else {
            return false;
        }
        true
    }

    /// 동행이 걸을 때 서는 자리(0439, QA): 보는 쪽의 비스듬히 뒤(`Companion::post`)가 허공·벽·다른 단이면 반대 옆 ·
    /// 바로 뒤 · 옆 · 플레이어 자리 차례로 — 바람 고개 섬 끝에서 벼랑 밖 허공에 떠 보이던 것.
    pub(super) fn companion_post(&self, p: Vec2, facing: Vec2) -> Vec2 {
        let f = facing.normalize_or(vec2(1.0, 0.0));
        let side = vec2(-f.y, f.x) * t::COMP_SIDE;
        let back = f * 10.0;
        [
            p - back + side,
            p - back - side,
            p - back,
            p + side,
            p - side,
            p + back,
        ]
        .into_iter()
        .find(|q| {
            !self.room.over_air(*q) && !self.room.is_solid(*q, 4.0) && self.room.same_level(p, *q)
        })
        .unwrap_or(p)
    }

    /// 이어 치기: 그 자리 곁의 가장 가까운 적을 한 번 찬다(작게).
    fn companion_kick(&mut self, from: Vec2, at: Vec2, deaths: &mut Vec<(Vec2, Kind)>) {
        let hit = self
            .enemies
            .iter_mut()
            .filter(|e| e.alive && e.hittable() && e.pos.distance(at) < 24.0)
            .min_by(|a, b| a.pos.distance(at).total_cmp(&b.pos.distance(at)));
        let Some(e) = hit else { return };
        let dir = (e.pos - from).normalize_or(vec2(1.0, 0.0));
        e.hurt(t::COMP_FOLLOW_DMG, dir, t::COMP_FOLLOW_KNOCK, 0.15);
        self.hand.add(t::HAND_FOLLOW);
        self.juice.audio.play(sfx::Id::EnemyHit);
        spray(&mut self.juice.fx, e.pos, dir, 4, HAND_GLOW, 90.0);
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

    /// 함께 치기의 차기: 띄워 둔 적들을 보는 쪽으로 한 줄로 날린다(0267의 날리기 — 부딪는 적도 친다).
    /// 벽 너머의 적은 차지 않는다(3차 QA, 0390): 플레이어에서 적까지 곧은 줄이 막히지 않아야 한다.
    pub(super) fn together_kick(
        &mut self,
        from: Vec2,
        dir: Vec2,
        solo: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) {
        let p = self.player.pos;
        let mut any = false;
        let mut hits = Vec::new();
        for e in &mut self.enemies {
            if !(e.alive
                && e.hittable()
                && !e.is_boss()
                && e.pos.distance(p) < t::TOGETHER_R + if solo { 0.0 } else { 16.0 }
                && self.room.same_level(p, e.pos)
                && self.room.clear_line(p, e.pos))
            {
                continue;
            }
            any = true;
            e.hurt(might(solo), dir, t::TOGETHER_KNOCK, 0.3);
            if e.alive {
                e.launched = t::LAUNCH_TIME;
                e.bowl_cd = t::BOWL_CD;
                e.slam = e.slam.max(t::WALL_SLAM_DAMAGE);
            } else {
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
            hits.push(e.pos);
        }
        self.juice.fx.push(ring(from, 3.0, 20.0, 0.2, HAND_GLOW));
        self.juice.audio.play(sfx::Id::Impact);
        self.together_landed(solo);
        for at in &hits {
            together_impact(&mut self.juice, *at, dir, self.biome.dust());
        }
        if any {
            self.juice
                .feel
                .add_hitstop(t::TOGETHER_HITSTOP * feel(solo));
            self.juice
                .feel
                .add_trauma(t::TOGETHER_KICK_SHAKE * feel(solo));
            self.juice.feel.add_kick(dir, t::TOGETHER_KICK);
            self.juice.feel.flash = self.juice.feel.flash.max(t::TOGETHER_FLASH);
        }
    }

    /// 줄 당기기의 줄 끝(0408): 보는 쪽으로 4px씩 — 벽·높이가 다른 곳에서 멎는다. 허공(가지 사이)은 건넌다.
    fn pull_reach(&self, from: Vec2, dir: Vec2, len: f32) -> Vec2 {
        let mut at = from;
        let mut gone = 0.0;
        while gone < len {
            let next = at + dir * 4.0;
            if self.room.is_solid(next, 2.0) || !self.room.same_level(from, next) {
                break;
            }
            at = next;
            gone += 4.0;
        }
        at
    }

    /// 갈고리가 걸렸다(0408): 줄 위의 적을 Naïl 쪽으로 끌어 뒤집는다(`State::Down` — systems T3 "2초"). 주인은 빼고.
    fn pull_hits(&mut self, pl: crate::wild::Pull, solo: bool, deaths: &mut Vec<(Vec2, Kind)>) {
        let mut hits = Vec::new();
        for e in &mut self.enemies {
            if !(e.alive
                && e.hittable()
                && !e.is_boss()
                && pl.on_line(e.pos, t::TOGETHER_PULL_BAND + e.radius())
                && self.room.same_level(pl.from, e.pos))
            {
                continue;
            }
            let dir = -pl.dir;
            e.hurt(might(solo), dir, t::TOGETHER_PULL_KNOCK, 0.3);
            if e.alive {
                e.state = crate::enemy::State::Down {
                    time: if solo {
                        t::HELP_FLIP
                    } else {
                        t::TOGETHER_PULL_FLIP
                    },
                };
            } else {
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
            hits.push(e.pos);
        }
        let dust = self.biome.dust();
        self.juice.fx.push(ring(pl.to, 2.0, 12.0, 0.18, HAND_GLOW));
        burst(&mut self.juice.fx, pl.to, 5, DIRT, 70.0);
        if hits.is_empty() {
            // 아무도 안 걸렸다: 셈만 — 수수의 "봤지?"는 처음 걸린 때로 미룬다.
            self.stats.together += u32::from(!solo);
            self.juice.audio.play(sfx::Id::Impact);
            return;
        }
        self.together_landed(solo);
        for at in &hits {
            together_impact(&mut self.juice, *at, -pl.dir, dust);
        }
        self.juice
            .feel
            .add_hitstop(t::TOGETHER_HITSTOP * feel(solo));
        self.juice
            .feel
            .add_trauma(t::TOGETHER_KICK_SHAKE * feel(solo));
        self.juice.feel.add_kick(-pl.dir, t::TOGETHER_KICK);
        self.juice.feel.flash = self.juice.feel.flash.max(t::TOGETHER_FLASH);
    }

    /// 쪼개 치기의 조각 하나가 닿은 적들(한 쪼개기에 한 적 한 번): 피해 + 조각이 나는 쪽으로 민다. 주인은 빼고.
    fn split_hits(
        &mut self,
        at: Vec2,
        dir: Vec2,
        id: u32,
        solo: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) {
        let mut hits = Vec::new();
        for e in &mut self.enemies {
            if !(e.alive
                && e.hittable()
                && !e.is_boss()
                && e.last_hit_by != id
                && e.pos.distance(at) < t::TOGETHER_SPLIT_R + e.radius()
                && self.room.same_level(at, e.pos))
            {
                continue;
            }
            e.last_hit_by = id;
            e.hurt(might(solo), dir, t::TOGETHER_SPLIT_KNOCK, 0.3);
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
            hits.push(e.pos);
        }
        if hits.is_empty() {
            return;
        }
        for p in &hits {
            together_impact(&mut self.juice, *p, dir, self.biome.dust());
            burst(&mut self.juice.fx, *p, 3, NUT_SHELL, 90.0);
        }
        self.juice
            .feel
            .add_hitstop(t::TOGETHER_ROLL_HITSTOP * feel(solo));
        self.juice
            .feel
            .add_trauma(t::TOGETHER_ROLL_SHAKE * feel(solo));
    }

    /// 굴려 보내기의 첫 타: Naïl이 말린 콩이를 쳐 보낸다(소리·빛·셈 — 미는 것은 굴러 가는 공, `roll_hits`).
    fn together_swat(&mut self, at: Vec2, dir: Vec2, solo: bool) {
        self.juice.audio.play(sfx::Id::Impact);
        self.juice.fx.push(ring(at, 3.0, 20.0, 0.2, HAND_GLOW));
        spray(&mut self.juice.fx, at, dir, 5, HAND_GLOW, 140.0);
        burst(&mut self.juice.fx, at, 8, DIRT, 110.0);
        together_impact(&mut self.juice, at, dir, self.biome.dust());
        self.juice
            .feel
            .add_hitstop(t::TOGETHER_HITSTOP * feel(solo));
        self.juice
            .feel
            .add_trauma(t::TOGETHER_KICK_SHAKE * feel(solo));
        self.juice.feel.add_kick(dir, t::TOGETHER_KICK);
        self.together_landed(solo);
    }

    /// 굴러 가는 공이 닿은 적들(한 굴림에 한 번): 피해 + 굴러 가는 쪽으로 날려 벽에 박는다(0267의 날리기). 주인은 빼고.
    fn roll_hits(
        &mut self,
        at: Vec2,
        r: crate::wild::Roll,
        solo: bool,
        deaths: &mut Vec<(Vec2, Kind)>,
    ) {
        let mut any = false;
        let mut hits = Vec::new();
        for e in &mut self.enemies {
            if !(e.alive
                && e.hittable()
                && !e.is_boss()
                && e.last_hit_by != r.id
                && e.pos.distance(at) < t::TOGETHER_ROLL_R
                && self.room.same_level(at, e.pos)
                && self.room.clear_line(at, e.pos))
            {
                continue;
            }
            any = true;
            e.last_hit_by = r.id;
            // 공의 길에서 옆으로 비켜 있던 적은 조금 옆으로도(줄줄이 같은 자리에 쌓이지 않게).
            let side = e.pos - at;
            let off = vec2(-r.dir.y, r.dir.x);
            let dir = (r.dir + off * off.dot(side).signum() * 0.25).normalize_or(r.dir);
            e.hurt(might(solo), dir, t::TOGETHER_ROLL_KNOCK, 0.3);
            if e.alive {
                e.launched = t::LAUNCH_TIME;
                e.bowl_cd = t::BOWL_CD;
                e.slam = e.slam.max(t::WALL_SLAM_DAMAGE);
            } else {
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
            spray(&mut self.juice.fx, e.pos, dir, 5, HAND_GLOW, 150.0);
            hits.push((e.pos, dir));
        }
        for (p, dir) in &hits {
            together_impact(&mut self.juice, *p, *dir, self.biome.dust());
        }
        if any {
            self.juice.audio.play(sfx::Id::EnemyHit);
            self.juice
                .feel
                .add_hitstop(t::TOGETHER_ROLL_HITSTOP * feel(solo));
            self.juice
                .feel
                .add_trauma(t::TOGETHER_ROLL_SHAKE * feel(solo));
            self.juice.feel.add_kick(r.dir, t::TOGETHER_KICK * 0.6);
        }
    }
}

/// 한 번에 드는 피해: 둘이 맞추면 `TOGETHER_DMG`, 달려온 이웃 혼자면 `HELP_DMG`(S7b G1 "한 단 약하다").
fn might(solo: bool) -> i32 {
    if solo {
        t::HELP_DMG
    } else {
        t::TOGETHER_DMG
    }
}

/// 굴러 가는 거리·줄·조각이 닿는 거리의 몫.
fn reach(solo: bool) -> f32 {
    if solo {
        t::HELP_REACH
    } else {
        1.0
    }
}

/// 멈춤·흔들림의 몫.
fn feel(solo: bool) -> f32 {
    if solo {
        t::HELP_FEEL
    } else {
        1.0
    }
}

/// 함께 치기가 닿은 자리의 손맛(0380 — 사장 "협공은 타격감이 전혀 없네"): 평타의 센 타와 같은 충격 그림(팩 `Vfx::Impact`,
/// 민 쪽으로)·흰 고리·흰 튐·흙덩이·먼지. 복숭아빛 튐만으로는 부드러운 빛이라 "때렸다"로 안 읽혔다.
fn together_impact(juice: &mut Juice, p: Vec2, dir: Vec2, dust: Color) {
    juice.audio.play(sfx::Id::Impact);
    juice.fx.push(ring(p, 3.0, 22.0, 0.2, WHITE));
    juice.fx.push(shock(p, t::SHOCK_R, t::SHOCK_TIME));
    juice.fx.push(sheet(
        p + dir.normalize_or_zero() * 10.0,
        crate::vfx::Vfx::Impact,
        crate::vfx::quarter(dir),
        false,
    ));
    spray(&mut juice.fx, p, dir, 8, WHITE, 200.0);
    clods(&mut juice.fx, p, 6, DIRT, 90.0);
    puff(&mut juice.fx, p, 3, dust, 6.0, 0.4);
}
