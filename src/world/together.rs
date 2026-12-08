//! 2장 T3 동행과 함께 치기(`docs/chapter-2/systems.md` S11 T3 · S7b · 0331): 곁에서 걷는 동행, 이어 치기,
//! 맞잡은 손 칸, 함께 치기(모모 — 차올려 받기). 동행은 맞지 않고, 노려지지 않고, 쓰러지지 않는다.

use super::*;

/// 함께 치기의 빛(맞잡은 손 — 따뜻한 복숭아색).
pub const HAND_GLOW: Color = Color::new(1.0, 0.78, 0.55, 1.0);

impl World {
    /// 플레이어 틱 전: 손 칸이 가득하고 동행 곁에서 특기를 누르면 함께 치기를 연다 — 이번 틱의 특기 입력은 먹는다
    /// (평소 필살기가 같이 나가지 않게). 곁이 아니면 아무것도 하지 않는다(평소 필살기 — 낀 손은 배운 손이 생길 때).
    pub(super) fn together_press(&mut self, a: &Actions) -> Option<Actions> {
        let mut c = self.companion?;
        if a.special && c.kick.is_some() {
            // 함께 치기 한가운데: 한 프레임에 로직이 두 번 돌면 같은 누름이 다시 온다 — 평소 필살기로 새지 않게 먹는다.
            let mut a = *a;
            a.special = false;
            return Some(a);
        }
        if !a.special
            || !self.hand.full()
            || !c.beside(self.player.pos)
            || !self.player.is_alive()
            || !self.player.on_foot()
        {
            return None;
        }
        self.hand.fill = 0.0;
        // Naïl이 발밑 흙을 터뜨려 둘레의 적을 띄운다(묶어 둔다) — 차는 것은 모모.
        let p = self.player.pos;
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
        c.pos = p - self.player.facing.normalize_or(vec2(1.0, 0.0)) * 14.0;
        c.dash = None;
        c.kick = Some(t::TOGETHER_KICK_DELAY);
        self.companion = Some(c);
        self.juice
            .fx
            .push(ring(p, 4.0, t::TOGETHER_R, 0.25, HAND_GLOW));
        clods(&mut self.juice.fx, p, 10, DIRT, 110.0);
        self.juice.audio.play(sfx::Id::Emerge);
        self.juice.feel.add_trauma(t::TOGETHER_LIFT_SHAKE);
        // 지키기 동안 처음이면 숨어 있던 포포가 한마디(H-4, 0347) — 차기가 끝난 뒤에 튼다(`together_kick`).
        if let Some(g) = self.guard.as_mut().filter(|g| g.live() && !g.cheered) {
            g.cheered = true;
            self.cheer_due = true;
        }
        let mut a = *a;
        a.special = false;
        Some(a)
    }

    /// 플레이어가 맞혔다(손 타격, 탄 빼고): 박자 맞춘 타면 손 칸이 차고, 동행이 곁이면 맞은 적을 이어 찬다.
    pub(super) fn together_on_hit(&mut self, at: Vec2, on_beat: bool) {
        let Some(mut c) = self.companion else { return };
        if on_beat {
            self.hand.add(t::HAND_BEAT);
        }
        if c.follow_cd <= 0.0
            && c.kick.is_none()
            && c.dash.is_none()
            && c.pos.distance(at) < t::COMP_FOLLOW_R
        {
            c.dash = Some((at, t::COMP_FOLLOW_DELAY));
            c.follow_cd = t::COMP_FOLLOW_CD;
            self.companion = Some(c);
        }
    }

    /// 받아쳤다: 손 칸이 크게 찬다(동행이 있을 때만 — 칸은 동행과 맞잡는 것).
    pub(super) fn together_on_parry(&mut self) {
        if self.companion.is_some() {
            self.hand.add(t::HAND_PARRY);
        }
    }

    /// 적 틱 뒤: 동행이 걷고(곁 자리로), 이어 치러 달려가 차고, 함께 치기의 차기를 한다.
    pub(super) fn tick_companion(&mut self, dt: f32, deaths: &mut Vec<(Vec2, Kind)>) {
        let Some(mut c) = self.companion else { return };
        c.prev_pos = c.pos;
        c.follow_cd = (c.follow_cd - dt).max(0.0);
        c.pose = (c.pose - dt).max(0.0);
        let p = self.player.pos;
        let facing = self.player.facing.normalize_or(vec2(1.0, 0.0));
        if let Some(k) = c.kick {
            if k - dt > 0.0 {
                c.kick = Some(k - dt);
            } else {
                c.kick = None;
                c.pose = 0.3;
                c.face_left = facing.x < 0.0;
                self.together_kick(c.pos, facing, deaths);
            }
        } else if let Some((at, left)) = c.dash {
            let d = at - c.pos;
            let step = t::COMP_SPEED * 2.2 * dt;
            if d.length() > 10.0 {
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
            let post = crate::wild::Companion::post(p, facing);
            let d = post - c.pos;
            if d.length() > t::TAIL_FAR {
                // 멀리 떨어졌다(화면 밖): 곁에 다시 선다.
                c.pos = post;
                c.prev_pos = post;
            } else if d.length() > 2.0 {
                c.pos += d.normalize() * (t::COMP_SPEED * dt).min(d.length());
                if d.x.abs() > 0.3 {
                    c.face_left = d.x < 0.0;
                }
            }
        }
        self.companion = Some(c);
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
    fn together_kick(&mut self, from: Vec2, dir: Vec2, deaths: &mut Vec<(Vec2, Kind)>) {
        let p = self.player.pos;
        let mut any = false;
        for e in &mut self.enemies {
            if !(e.alive
                && e.hittable()
                && !e.is_boss()
                && e.pos.distance(p) < t::TOGETHER_R + 16.0
                && self.room.same_level(p, e.pos))
            {
                continue;
            }
            any = true;
            e.hurt(t::TOGETHER_DMG, dir, t::TOGETHER_KNOCK, 0.3);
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
        }
        self.juice.fx.push(ring(from, 3.0, 20.0, 0.2, HAND_GLOW));
        self.juice.audio.play(sfx::Id::Impact);
        self.stats.together += 1;
        if std::mem::take(&mut self.cheer_due) {
            self.adv.events.push(crate::adventure::AdvEvent::GuardBeat(
                crate::adventure::GuardBeat::Together,
            ));
        }
        if any {
            self.juice.feel.add_hitstop(t::TOGETHER_HITSTOP);
            self.juice.feel.add_trauma(t::TOGETHER_KICK_SHAKE);
        }
    }
}
