//! 새 사람들의 등불(2장 S7b G3, 0472)의 월드 쪽: 곁에 서는 등불 · 등불이 밝아지는 순간 · 배웅(지도의 못 본 곳 · 못의 배 부르기 ·
//! 밑동의 바구니). 표와 규칙은 `road_lamps.rs`, 무엇을 냈는지는 기록 → `lore::Lore::lamp`.

use super::*;
use crate::road_lamps as rl;
use crate::wild;

impl World {
    /// 이 지도에 서 있는 2장 사람의 등불: (표 번호, 발 자리, 밝힌 수 0..=2). 그 사람의 일이 끝나 열렸을 때만 —
    /// 0이면 빈 등불. 한 지도에 많아야 하나다(다섯이 다 다른 자리에 산다).
    pub fn road_lamp(&self) -> Option<(usize, Vec2, u8)> {
        if self.adv.place != Place::Wild {
            return None;
        }
        let site = crate::lore::site_of(self.adv.region)?;
        let l = &self.adv.lore;
        let i = rl::ALL.iter().position(|r| r.site == site)?;
        let r = &rl::ALL[i];
        let lit = l.lamp(i).max(self.lamp_lit);
        if lit == 0 && !(r.open)(l) {
            return None;
        }
        let at = match r.folk {
            // 수관의 하미는 가지 층의 제자리에서만(꼭대기에 잠깐 올라와 있을 때는 아니다).
            Some(f) if self.adv.region != Some(wild::TOP) => self
                .folk_here()
                .into_iter()
                .find(|(w, _)| *w == f)
                .map(|(_, q)| q),
            Some(_) => None,
            None if i == rl::TORI => self.tori_calm_at(),
            None => self
                .enemies
                .iter()
                .find(|e| e.alive && e.spent && e.kind == Kind::Warden)
                .map(|e| e.pos)
                .filter(|q| self.wild_mark(wild::WARDEN_SEAT) == Some(*q)),
        }?;
        Some((i, at + r.off, lit))
    }

    /// 버튼을 받을 등불(`Interact::Lamp`): 아직 더 밝힐 수 있고, 그 사람보다 가까울 때만 — 말 걸기를 가로채지 않는다.
    /// 한 번 들를 때 하나만(`lamp_lit`): 이야기를 버튼으로 넘기던 손이 곧바로 다음 등불 값을 내지 않게, 지도에 불이 켜졌다는
    /// 한 줄도 읽히게. 둘째 이야기는 다음에 들렀을 때.
    pub(crate) fn lamp_near(&self) -> Option<usize> {
        if self.lamp_lit > 0 {
            return None;
        }
        let (i, at, lit) = self.road_lamp()?;
        let p = self.player.pos;
        let d = at.distance(p);
        let person = at - rl::ALL[i].off;
        (rl::cost(lit).is_some()
            && d < t::INTERACT_RADIUS
            && d < person.distance(p)
            && !self.threatened())
        .then_some(i)
    }

    /// 묻는 동안 설 자리: 등불을 몸으로 가리지 않게 한 걸음 비켜선다(사람 반대쪽 → 앞 → 뒤). 이미 비켜서 있으면 `None`.
    pub(crate) fn lamp_aside(&self) -> Option<Vec2> {
        let (i, at, _) = self.road_lamp()?;
        let p = self.player.pos;
        let clear = |q: Vec2| (q.x - at.x).abs() >= 13.0 || q.y - at.y >= 21.0;
        if clear(p) {
            return None;
        }
        let out = rl::ALL[i].off.x.signum();
        [
            vec2(out * 16.0, 4.0),
            vec2(0.0, 23.0),
            vec2(out * 16.0, 12.0),
            vec2(-out * 16.0, 14.0),
        ]
        .into_iter()
        .map(|d| at + d)
        .find(|q| {
            clear(*q)
                && !self.room.is_solid(*q, 5.0)
                && [vec2(-5.0, 0.0), vec2(5.0, 0.0), vec2(0.0, 5.0)]
                    .iter()
                    .all(|d| !self.room.over_air(*q + *d))
        })
    }

    /// 장면의 `Cue::RoadLamp`: 반딧불이 유리 속으로 들어가 불이 한 단 밝아진다. 기록은 장면 끝에 앱이 적는다.
    pub(crate) fn light_road_lamp(&mut self) {
        let Some((_, at, lit)) = self.road_lamp() else {
            return;
        };
        self.lamp_lit = (lit + 1).min(rl::STAGES as u8);
        self.juice.audio.play(sfx::Id::Pickup);
        self.juice.fx.push(ring(
            at - vec2(0.0, 12.0),
            2.0,
            18.0,
            0.5,
            Color::new(1.0, 0.92, 0.55, 0.8),
        ));
    }

    /// 배웅 — 라미·토리: 이 지도에서 아직 못 본 곳(일시정지 지도 "이곳"에 깜박이는 점). 배웅이 없는 곳이면 `None`,
    /// 다 봤으면 빈 목록. 지금 가면 되는 것만 — 아직 열리지 않은 것은 알리지 않는다(문이 잠긴 표시가 되지 않게).
    pub fn unseen_spots(&self) -> Option<Vec<Vec2>> {
        if self.adv.place != Place::Wild {
            return None;
        }
        let l = &self.adv.lore;
        let site = crate::lore::site_of(self.adv.region)?;
        let hill = site == crate::atlas::HILL && rl::send_off(l, rl::RAMI);
        let garden = site == crate::atlas::GARDEN && rl::send_off(l, rl::TORI);
        if !hill && !garden {
            return None;
        }
        let mut v: Vec<Vec2> = self.reads_here().into_iter().map(|(_, q)| q).collect();
        if !l.cave_done(site) {
            v.extend(self.cave_mouth());
        }
        // 숨은 싸움(언덕의 호박벌 · 정원의 사마귀): 아직 이기지 않았으면.
        let beaten = if hill { l.bee() } else { l.mantis() };
        let kind = if hill { Kind::Bumblebee } else { Kind::Mantis };
        if !beaten {
            v.extend(
                self.enemies
                    .iter()
                    .filter(|e| e.alive && e.kind == kind)
                    .map(|e| e.origin),
            );
        }
        if hill && l.charm() == 1 {
            v.extend(self.errand_marks(crate::errands::CHARM_MARK));
        }
        if garden {
            v.extend(
                self.survey_plants()
                    .into_iter()
                    .filter(|(_, _, done)| !done)
                    .map(|(q, ..)| q),
            );
        }
        Some(v)
    }

    /// 배웅 — 미루: 댈 곳마다 맨 줄. 배가 다른 데 있을 때 댈 곳에 서면 (댈 곳 번호, 말풍선 자리).
    pub(crate) fn boat_call_near(&self) -> Option<(usize, Vec2)> {
        let p = self.pilot?;
        if self.aboard
            || self.boat_glide.is_some()
            || self.fighting()
            || !rl::send_off(&self.adv.lore, rl::MIRU)
        {
            return None;
        }
        let at = self.player.pos;
        self.docks
            .iter()
            .enumerate()
            .filter(|(_, d)| d.at.distance(p.pos) > t::BOARD_REACH)
            .map(|(i, d)| (i, d.land))
            .filter(|(_, q)| q.distance(at) < t::INTERACT_RADIUS + 4.0)
            .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)))
    }

    /// 줄을 당긴다(`Interact::BoatCall`): 배가 물길을 따라 이 댈 곳으로 온다. 먼 길은 화면 밖에서 시작한다 —
    /// 못을 다 건너오는 것을 기다리게 하지 않는다.
    pub(crate) fn call_boat(&mut self, dock: usize) {
        let (Some(p), Some(pond), Some(d)) = (
            self.pilot,
            self.pond.as_ref(),
            self.docks.get(dock).copied(),
        ) else {
            return;
        };
        self.juice.audio.play(sfx::Id::Splash);
        let route = pond.route(p.pos, d.at);
        let mut pilot = p;
        if route.is_empty() {
            pilot.moor(d.at);
            self.pilot = Some(pilot);
            return;
        }
        // 끝에서부터 거꾸로 `BOAT_CALL_FAR`만큼만 남긴다.
        let mut from = route.len() - 1;
        let mut left = t::BOAT_CALL_FAR;
        while from > 0 && left > 0.0 {
            left -= route[from].distance(route[from - 1]);
            from -= 1;
        }
        if from > 0 {
            pilot.moor(route[from]);
        }
        self.pilot = Some(pilot);
        self.boat_glide = Some(route[from..].to_vec());
    }

    /// 부른 배의 한 틱(`pilot_tick`): 물길 점을 차례로 지나 댈 곳에서 멈춘다.
    pub(super) fn glide_tick(&mut self, dt: f32) {
        let (Some(way), Some(p)) = (self.boat_glide.as_mut(), self.pilot.as_mut()) else {
            self.boat_glide = None;
            return;
        };
        p.prev = p.pos;
        let mut go = t::BOAT_CALL_SPEED * dt;
        while go > 0.0 {
            let Some(next) = way.first().copied() else {
                break;
            };
            let d = next - p.pos;
            if d.x.abs() > 0.5 {
                p.face_left = d.x < 0.0;
            }
            if d.length() <= go {
                go -= d.length();
                p.pos = next;
                way.remove(0);
            } else {
                p.pos += d.normalize() * go;
                go = 0.0;
            }
        }
        if way.is_empty() {
            let at = p.pos;
            p.moor(at);
            self.boat_glide = None;
            self.juice.audio.play(sfx::Id::Splash);
        }
    }

    /// 배웅 — 하미: 밑동에 내려와 기다리는 바구니(가지 층으로 오른다, `lore::lift_trip`).
    pub fn root_basket_at(&self) -> Option<Vec2> {
        (self.adv.place == Place::Wild
            && self.adv.region == Some(wild::CANOPY_ROOT)
            && crate::lore::lift_trip(self.adv.region, &self.adv.lore).is_some())
        .then(|| {
            let (x, y) = wild::ROOT_BASKET;
            crate::map::cell_center(x, y)
        })
    }
}
