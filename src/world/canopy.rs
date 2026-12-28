//! 수관 마을(M6, 0384): 허공(벼랑 — systems S5)으로 떨어지기와 층 사이 오르내리기.
//!
//! 층마다 지도 한 장(`wild::LAYERS`). 층 사이 길목은 검정 대신 줄기 속 단면이 흐르는 전환(`Transition::Climb`)으로 건넌다.
//! 허공 칸은 바닥 칸이라 몸이 밀려 나갈 수 있고, 발이 닿으면 떨어진다 — 다치지 않고 `AIR_FALL_SINK` 뒤 아래 층의 정한 자리.
//! 적도 떨어진다(사건 싸움에서는 잡은 것으로 센다 — 월드에서 빠지니 남은 적 수에서 빠진다).

use super::*;
use crate::adventure::Transition;
use crate::wild;

/// 떨어질 때 흩날리는 잎.
const LEAF: Color = Color::new(0.42, 0.62, 0.30, 1.0);
const LEAF_DARK: Color = Color::new(0.28, 0.46, 0.24, 1.0);
/// 뚫린 나무껍질의 부스러기와 먼지(C-2).
const BARK: Color = Color::new(0.48, 0.34, 0.22, 1.0);
const BARK_DUST: Color = Color::new(0.70, 0.60, 0.46, 1.0);

impl World {
    /// 나이테 방(0455)이 열린 줄기 속인가.
    fn rings_now(&self) -> bool {
        self.adv.region == Some(wild::TRUNK) && crate::errands::rings_open(&self.adv.lore)
    }

    /// 나이테 방 한가운데(줄기 속에서만).
    pub fn rings_heart(&self) -> Option<Vec2> {
        (self.adv.region == Some(wild::TRUNK)).then(|| {
            let (x, y) = crate::errands::RINGS_HEART;
            crate::map::cell_center(x, y)
        })
    }

    /// 벽 새김 셋(지도 글자 차례): 앞 바닥 자리 · 드러냈나. 다툼 전엔 아직 먼지에 묻혀 있다(없다).
    pub fn ring_carvings(&self) -> Vec<(Vec2, bool)> {
        if !self.rings_now() {
            return Vec::new();
        }
        let done = self.adv.lore.rings();
        self.errand_marks(crate::errands::RINGS_MARK)
            .into_iter()
            .take(crate::errands::RINGS_COUNT)
            .enumerate()
            .map(|(i, at)| (at, done & (1 << i) != 0))
            .collect()
    }

    /// 생태 조사의 한 틱(`errand_tick`의 줄기 속 갈래): 처음 둥근 방에 들어서면 알린다.
    pub(super) fn rings_tick(&mut self) {
        if !self.rings_now() || self.adv.lore.rings_asked() {
            return;
        }
        if self
            .rings_heart()
            .is_some_and(|h| h.distance(self.player.pos) < t::RINGS_NOTICE_R)
            && !self.told(crate::adventure::AdvEvent::RingsOpen)
        {
            self.adv.events.push(crate::adventure::AdvEvent::RingsOpen);
        }
    }

    /// 문지를 새김 곁이면 그 번호(말풍선·버튼 `Interact::Rub`) — 포포가 말을 꺼낸 뒤, 아직 드러내지 않은 것.
    pub fn rub_near(&self) -> Option<usize> {
        if !self.adv.lore.rings_asked() {
            return None;
        }
        let p = self.player.pos;
        self.ring_carvings()
            .into_iter()
            .enumerate()
            .filter(|(_, (at, done))| !*done && at.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1 .0.distance(p).total_cmp(&b.1 .0.distance(p)))
            .map(|(i, _)| i)
    }

    /// 새김 `i`를 문질러 먼지를 턴다 — 기록은 앱이(`errands::rub_ring`). 곁이 아니면 false.
    pub fn rub(&mut self, i: usize) -> bool {
        if self.rub_near() != Some(i) {
            return false;
        }
        let Some(&(at, _)) = self.ring_carvings().get(i) else {
            return false;
        };
        let wall = at + vec2(0.0, -14.0);
        self.juice.audio.play(sfx::Id::Snip);
        super::fx::petals(&mut self.juice.fx, wall, 6, BARK_DUST, 22.0);
        self.juice.fx.push(super::fx::glint(wall, BARK_DUST, 0.5));
        true
    }

    /// 길목이 수관 마을의 층 사이면 오르내리는 전환, 아니면 그냥 어두워졌다 밝아지는 전환.
    pub(crate) fn way_transition(&self, way: &wild::Way) -> Transition {
        let wild::Spot::Region(to) = way.to else {
            return Transition::Way;
        };
        match (wild::layer_of(self.adv.region), wild::layer_of(Some(to))) {
            (Some(a), Some(b)) if a.up != b.up => {
                Transition::Climb(if b.up > a.up { 1 } else { -1 })
            }
            _ => Transition::Way,
        }
    }

    /// 수관 마을의 사건(0384): 물가 숲을 풀고(`pillar` 끝) 밑동에 닿으면 `CanopyArrive`(C-1 —
    /// 앱이 `fall`을 시작하고 하미가 내려온다), `fall`을 하는 중에 가지 층에 서면 `Fact::Boughs`(`fall` 끝).
    pub(super) fn canopy_tick(&mut self) {
        use crate::ventures::Stage;
        if self.canopy_told || self.adv.place != Place::Wild || self.adv.fade.is_some() {
            return;
        }
        let fall = self.adv.lore.stage("fall");
        match self.adv.region {
            Some(wild::CANOPY_ROOT)
                if fall == Stage::NotYet && self.adv.lore.stage("pillar") == Stage::Done =>
            {
                // 닿자마자가 아니라 둘레를 한 번 볼 틈을 두고(밝아진 뒤 잠깐).
                let near = self.time - self.here_since > t::CANOPY_ARRIVE_WAIT;
                if near {
                    self.canopy_told = true;
                    self.adv
                        .events
                        .push(crate::adventure::AdvEvent::CanopyArrive);
                }
            }
            Some(wild::BOUGHS) if fall == Stage::Doing => {
                self.canopy_told = true;
                self.adv.events.push(crate::adventure::AdvEvent::Venture(
                    crate::ventures::Fact::Boughs,
                ));
            }
            // 새 바구니의 첫 오름을 지켜 내고 꼭대기에 닿았다(C-7, 0411): 둘레를 한 번 볼 틈 뒤 `lift` 끝.
            Some(wild::TOP)
                if self.adv.lore.stage("lift") == Stage::Doing
                    && self.lift_rode()
                    && self.time - self.here_since > t::CANOPY_ARRIVE_WAIT =>
            {
                self.canopy_told = true;
                self.adv.events.push(crate::adventure::AdvEvent::Venture(
                    crate::ventures::Fact::Summit,
                ));
            }
            _ => {}
        }
    }

    /// 다투는 마을(C-2, 0406): `fall`이 끝났고 `quarrel`은 아직인데 가지 층 광장(세 무리가 선 곳 — 지도의 `P`) 곁에
    /// 둘레를 볼 틈만큼 서 있으면 `CanopyPlaza` 한 번(앱이 `quarrel`을 시작하고 장면을 튼다).
    pub(super) fn plaza_tick(&mut self) {
        use crate::ventures::Stage;
        if self.plaza_told
            || self.adv.place != Place::Wild
            || self.adv.fade.is_some()
            || self.adv.region != Some(wild::BOUGHS)
            || self.adv.lore.stage("fall") != Stage::Done
            || self.adv.lore.stage("quarrel") != Stage::NotYet
            || self.time - self.here_since <= t::CANOPY_ARRIVE_WAIT
        {
            return;
        }
        let Some(plaza) = self.plaza_at() else {
            return;
        };
        if self.player.pos.distance(plaza) < t::PLAZA_NEAR {
            self.plaza_told = true;
            self.adv
                .events
                .push(crate::adventure::AdvEvent::CanopyPlaza);
        }
    }

    /// 가지 층 광장 한가운데(지도의 `P` — 들어선 자리로도 쓰는 글자라 `wild_marks`에는 없다, 가지 층에서만).
    pub(crate) fn plaza_at(&self) -> Option<Vec2> {
        if self.adv.region != Some(wild::BOUGHS) {
            return None;
        }
        wild::cells_of(wild::REGIONS[wild::BOUGHS].rows, 'P')
            .first()
            .copied()
    }

    /// 꼭대기의 까치 둥지가 보이는 자리(가지 층에서만): 큰 줄기 윗끝 가운데에서 `NEST_RISE` 위 — 그림
    /// (`render/canopy.rs draw_far_nest`)과 C-2의 카메라·반짝임이 같이 쓴다.
    pub(crate) fn far_nest_at(&self) -> Option<Vec2> {
        if self.adv.region != Some(wild::BOUGHS) {
            return None;
        }
        wild::far_nest(wild::REGIONS[wild::BOUGHS].rows)
    }

    /// 나무껍질이 안에서부터 뚫린다(`Cue::BarkBurst`, C-2): 나무 부스러기·쿵.
    pub(super) fn bark_burst(&mut self, at: Vec2) {
        self.juice.audio.play(sfx::Id::Burrow);
        self.juice.audio.play(sfx::Id::Rumble);
        self.juice.feel.add_trauma(t::CUE_VANISH_SHAKE);
        clods(&mut self.juice.fx, at, 10, BARK, 70.0);
        puff(&mut self.juice.fx, at, 5, BARK_DUST, 8.0, 0.7);
    }

    /// 꼭대기의 둥지에서 뭔가 번쩍(`Cue::NestGlint`, C-2 끝): 반짝임 + '팅', 그리고 `quarrel`을 끝내는 `Fact::NestSeen`.
    pub(super) fn nest_glint(&mut self, at: Vec2) {
        self.juice.audio.play(sfx::Id::Glint);
        for k in 0..5 {
            let ang = k as f32 / 5.0 * std::f32::consts::TAU;
            let mut g = glint(at + vec2(ang.cos() * 6.0, ang.sin() * 4.0), WHITE, 0.6);
            g.time = -0.08 * k as f32;
            self.juice.fx.push(g);
        }
        self.nest_seen();
    }

    /// 둥지를 다들 올려다봤다 — `quarrel`을 끝내는 `Fact::NestSeen`(C-2 끝). 장면을 건너뛰어도 낸다.
    pub(crate) fn nest_seen(&mut self) {
        self.adv.events.push(crate::adventure::AdvEvent::Venture(
            crate::ventures::Fact::NestSeen,
        ));
    }

    /// 몸이 공중에 떠 있는 동작(뛰기·내려앉기) 중이면 허공을 건너도 떨어지지 않는다.
    fn airborne(p: &Player) -> bool {
        matches!(
            p.state,
            crate::player::State::Hop { .. }
                | crate::player::State::Leap { .. }
                | crate::player::State::Jump { .. }
                | crate::player::State::Drop { .. }
        )
    }

    /// 틱마다(적이 움직인 뒤): 허공 위의 적은 떨어지고, 플레이어는 발이 닿으면 가라앉다가 아래 층으로.
    pub(super) fn air_falls(&mut self, dt: f32) {
        if self.room.air.is_empty() || self.adv.place != Place::Wild {
            return;
        }
        for e in self.enemies.iter_mut() {
            if !e.alive || e.flying() || e.is_boss() || !e.hittable() {
                continue;
            }
            if !self.room.over_air(e.pos) {
                continue;
            }
            e.alive = false;
            self.stats.kills += 1;
            self.juice.audio.play(sfx::Id::Dodge);
            fall_leaves(&mut self.juice.fx, e.pos, 8);
        }
        if let Some(t) = self.air_fall.as_mut() {
            *t += dt;
            // 가라앉는 동안 제자리(아래로 떨어지는 그림은 렌더가 `air_fall`로).
            self.player.prev_pos = self.player.pos;
            if *t >= t::AIR_FALL_SINK && self.adv.fade.is_none() {
                self.start_air_fall();
            }
            return;
        }
        // 바람 너머(0431): 마지막으로 디딘 바위 칸 — 떨어지면 거기로.
        if self.room.ridge
            && self.player.on_foot()
            && !self.room.over_air(self.player.pos)
            && !self.room.over_bridge(self.player.pos)
        {
            let c = (self.player.pos / crate::map::TILE).floor();
            self.ridge_ledge = Some(crate::map::cell_center(c.x as usize, c.y as usize));
        }
        if self.adv.fade.is_some()
            || self.aboard
            || !self.player.is_alive()
            || Self::airborne(&self.player)
            || !self.room.over_air(self.player.pos)
        {
            return;
        }
        self.air_fall = Some(0.0);
        self.player.vel = Vec2::ZERO;
        self.juice.audio.play(sfx::Id::Dodge);
        fall_leaves(&mut self.juice.fx, self.player.pos, 10);
    }

    /// 떨어진 몸을 아래 층의 정한 자리로(지역 표 `Layer::fall`). 정한 곳이 없는 층이면(시험) 들어선 자리로 되돌린다.
    fn start_air_fall(&mut self) {
        let fall = wild::layer_of(self.adv.region).and_then(|l| l.fall);
        match fall {
            Some((region, mark)) => {
                self.adv.way = Some(wild::Way {
                    mark: ' ',
                    to: wild::Spot::Region(region),
                    arrive: Some(mark),
                });
                self.start_fade(Transition::Climb(-2));
            }
            None => {
                // 꼭대기(0409): 오른 자리로 되돌아오는 동안 까치들은 제자리에서 쉰다.
                if self.is_duo() {
                    self.magpie_fall();
                }
                self.air_fall = None;
                // 떨어지면 발에 감긴 줄도 풀린다(0434) — 디딘 턱에서 묶인 채 다시 서지 않게.
                self.player.bound = 0.0;
                // 바람 너머(0431): 디딘 턱으로 — 들어선 자리까지 되돌리면 줄 하나 놓친 값이 너무 크다.
                let at = if self.room.ridge {
                    self.ridge_ledge.unwrap_or(self.adv.save_pos)
                } else {
                    self.adv.save_pos
                };
                self.player.pos = at;
                self.player.prev_pos = at;
                self.snap_cam();
            }
        }
    }

    /// 층을 건너온 뒤(전환의 어두운 한가운데): 떨어졌으면 잎 더미에 폭 내려앉는다.
    pub(crate) fn landed(&mut self, dir: i8) {
        self.air_fall = None;
        if dir == -2 {
            let at = self.player.pos;
            fall_leaves(&mut self.juice.fx, at, 14);
            puff(
                &mut self.juice.fx,
                at + vec2(0.0, 4.0),
                4,
                LEAF_DARK,
                6.0,
                0.5,
            );
            self.juice.audio.play(sfx::Id::Burrow);
            self.juice.feel.add_trauma(t::WALL_SLAM_SHAKE);
        }
    }
}

/// 잎이 흩날린다(떨어지는 자리·내려앉는 자리).
fn fall_leaves(fx: &mut Vec<Fx>, at: Vec2, n: usize) {
    burst(fx, at, n / 2, LEAF, 70.0);
    burst(fx, at, n - n / 2, LEAF_DARK, 50.0);
}
