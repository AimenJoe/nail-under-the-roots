//! 조청 할배(바람 너머의 주인, 0437 — `regions.md` 5 "주인 — 바람길의 파수자"): 바람 고개의 섬 넷을 잇는 줄 셋과 싸움의 단계.
//!
//! 순수 규칙만 — 월드는 `world/warden.rs`가 얹는다(줄 칸을 허공으로·되돌리기, 바람, 굵은 줄을 받기·걸기, 건너오는 이웃).
//! - 1단계 **밀어내기**: 할배는 가운데 섬에서 줄을 쏘고(띠 — 받아친다)·다리로 찍고(원판 — 피한다)·바람을 분다(틈이 있다).
//! - 2단계 **닫기**(체력 ⅔): 섬을 잇는 줄을 하나씩 끊는다(줄이 떤다 `WARDEN_CUT_TIME`). 끊긴 줄은 말뚝 곁의 사람들이
//!   `WARDEN_REHANG`초 뒤에 다시 건다 — 떨어지면 야영 쪽 턱에서 그 안에 돌아온다.
//! - 3단계 **새 줄**(체력 ⅓): 건너편에서 사람들이 끊긴 줄을 다 다시 건다. 줄이 걸릴 때마다 이웃 하나가 건너온다
//!   (`JOINERS` — 모모 → 콩이 → 수수 → 도토, 저마다 함께 치기 한 번). 할배는 그 줄도 끊으러 든다(더 오래 — 가장 큰 빈틈).
//! - 끝 **받아서 건다**: 체력이 다하면 쓰러지지 않고 가장 굵은 줄을 던진다(띠, 느리다 `WARDEN_THROW_TIME`). 받아치면 줄 끝을
//!   잡는다(`held`) → 차례의 말뚝(`lore::POST_MARKS` — 미루 · 수수 · 까치 내외)까지 걸어가 건다. 세 번. 놓치면 줄이 돌아가고
//!   다시 던진다(다치지 않는다).

use crate::tuning as t;
use crate::world::Who;
use macroquad::prelude::*;

/// 할배가 서는 가운데 섬의 자리(바람 고개 지도 글자 — 주인 자리 `wild::STORK_MARK`).
pub const ISLAND_MARK: char = crate::wild::STORK_MARK;

/// 3단계에 줄이 걸릴 때마다 건너오는 이웃의 차례(B-5 "모모: 띄워! / 콩이: 굴려! / 수수: 당겨! / 도토: 쳐!").
pub const JOINERS: [Who; 4] = [Who::Momo, Who::Kongi, Who::Susu, Who::Doto];

/// 받아서 거는 줄의 수(말뚝 셋).
pub const HANGS: u8 = 3;

/// 섬을 잇는 줄 한 가닥.
#[derive(Debug, Clone, PartialEq)]
pub struct Strand {
    /// 줄 칸 한가운데들.
    pub cells: Vec<Vec2>,
    /// (가운데 섬 쪽 끝 밖, 건너편 끝 밖) 바위 칸 한가운데.
    pub ends: (Vec2, Vec2),
    /// 끊긴 지(초). 걸려 있으면 None.
    pub cut: Option<f32>,
}

impl Strand {
    pub fn whole(&self) -> bool {
        self.cut.is_none()
    }
}

/// 굵은 줄 하나를 던지는 동안 일어난 일(`Pass::throw_tick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Throw {
    /// 아무 일 없음(던지는 중이 아니거나 아직 날아오는 중 바깥).
    Idle,
    /// 날아오는 중 — 줄 끝이 닿는 때가 가깝다: 지금 받아치면 잡는다.
    Catchable,
    /// 끝까지 왔는데 못 잡았다 — 줄이 돌아간다.
    Missed,
}

/// 바람 고개의 싸움.
#[derive(Debug, Clone, PartialEq)]
pub struct Pass {
    pub strands: Vec<Strand>,
    /// 지도의 허공·줄 칸(처음 그대로) — 끊긴 줄을 허공으로 바꾸고 되돌릴 때 이것에서 다시 짓는다.
    pub air0: Vec<Vec2>,
    pub bridges0: Vec<Vec2>,
    /// 고개 너머로 놓이는 줄다리 칸(`wild::SPAN_MARK`, 0440) — 다 걸기 전엔 허공, 다 걸면(`calm`) 다리.
    pub span0: Vec<Vec2>,
    /// 지금 단계(1..=3, 4 = 끝 — 받아서 건다). 0이면 아직 싸움 전.
    pub phase: u8,
    /// 다음 줄을 끊으러 가기까지.
    pub cut_cd: f32,
    /// 건너온 이웃의 수(`JOINERS`).
    pub joined: u8,
    /// 끝: 받아서 건 줄의 수.
    pub hung: u8,
    /// 끝: 굵은 줄을 던지는 중이면 던진 지(초).
    pub throw: Option<f32>,
    /// 끝: 다음 굵은 줄까지.
    pub throw_gap: f32,
    /// 끝: Naïl이 줄 끝을 쥐고 있다.
    pub held: bool,
    /// 이번 틱에 다리로 찍은 자리(맞았는지는 `hit_player`가 본다).
    pub stomps: Vec<Vec2>,
    /// 이번 틱에 할배가 끊은 줄 앞 자리(월드가 칸을 허공으로).
    pub cuts: Vec<Vec2>,
    /// 다 걸었다(싸움 끝 — `Fact::KeeperCalm`을 한 번 알렸다).
    pub calm: bool,
}

impl Pass {
    /// 바람 고개 지도에서: 줄 셋을 찾고, 가운데 섬(`ISLAND_MARK`) 쪽 끝을 앞에 둔다. 할배 자리가 없으면 None.
    pub fn parse(rows: &[&str]) -> Option<Self> {
        let island = crate::wild::cells_of(rows, ISLAND_MARK).first().copied()?;
        let strands = crate::wild::rope_runs(rows)
            .into_iter()
            .map(|run| {
                let (a, b) = crate::wild::rope_ends(run);
                let ends = if a.distance(island) <= b.distance(island) {
                    (a, b)
                } else {
                    (b, a)
                };
                let (x, y, n, down) = run;
                let cells = (0..n)
                    .map(|k| {
                        let (cx, cy) = if down { (x, y + k) } else { (x + k, y) };
                        crate::map::cell_center(cx as usize, cy as usize)
                    })
                    .collect();
                Strand {
                    cells,
                    ends,
                    cut: None,
                }
            })
            .collect();
        Some(Pass {
            strands,
            air0: crate::wild::cells_of(rows, crate::wild::AIR_MARK),
            bridges0: crate::wild::cells_of(rows, crate::wild::BRIDGE_MARK),
            span0: crate::wild::cells_of(rows, crate::wild::SPAN_MARK),
            phase: 0,
            cut_cd: t::WARDEN_CUT_FIRST,
            joined: 0,
            hung: 0,
            throw: None,
            throw_gap: t::WARDEN_THROW_FIRST,
            held: false,
            stomps: Vec::new(),
            cuts: Vec::new(),
            calm: false,
        })
    }

    /// 지금 허공·줄 칸: 끊긴 줄의 칸은 허공으로. 줄다리 칸은 다 걸기 전엔 허공, 다 걸면 다리(0440).
    pub fn air_and_bridges(&self) -> (Vec<Vec2>, Vec<Vec2>) {
        let cut: Vec<Vec2> = self
            .strands
            .iter()
            .filter(|s| !s.whole())
            .flat_map(|s| s.cells.iter().copied())
            .collect();
        let mut air = self.air0.clone();
        air.extend(cut.iter().copied());
        let mut bridges: Vec<Vec2> = self
            .bridges0
            .iter()
            .copied()
            .filter(|c| !cut.contains(c))
            .collect();
        if self.calm {
            bridges.extend(self.span0.iter().copied());
        } else {
            air.extend(self.span0.iter().copied());
        }
        (air, bridges)
    }

    /// 다음에 끊으러 갈 줄의 가운데 섬 쪽 끝(2·3단계, 끊을 때가 되었으면): 할배에게서 가장 가까운 걸린 줄.
    pub fn goal(&self, from: Vec2) -> Option<Vec2> {
        if !(2..=3).contains(&self.phase) || self.cut_cd > 0.0 {
            return None;
        }
        self.strands
            .iter()
            .filter(|s| s.whole())
            .map(|s| s.ends.0)
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    /// 할배가 `at`에서 줄을 끊었다: 그 자리에 가장 가까운 걸린 줄을 끊는다. 끊었으면 그 줄 번호.
    pub fn cut_near(&mut self, at: Vec2) -> Option<usize> {
        let i = self
            .strands
            .iter()
            .enumerate()
            .filter(|(_, s)| s.whole())
            .min_by(|(_, a), (_, b)| a.ends.0.distance(at).total_cmp(&b.ends.0.distance(at)))
            .map(|(i, _)| i)?;
        if self.strands[i].ends.0.distance(at) > t::WARDEN_CUT_REACH {
            return None;
        }
        self.strands[i].cut = Some(0.0);
        self.cut_cd = if self.phase >= 3 {
            t::WARDEN_CUT_EVERY_P3
        } else {
            t::WARDEN_CUT_EVERY
        };
        Some(i)
    }

    /// 끊긴 줄을 다시 거는 데 걸리는 시간(단계마다).
    fn rehang_after(&self) -> f32 {
        if self.phase >= 3 {
            t::WARDEN_REHANG_P3
        } else {
            t::WARDEN_REHANG
        }
    }

    /// 한 틱: 끊기까지의 시계, 끊긴 줄을 다시 거는 시계. 이번 틱에 다시 걸린 줄 번호들.
    pub fn tick(&mut self, dt: f32) -> Vec<usize> {
        if (2..=3).contains(&self.phase) {
            self.cut_cd = (self.cut_cd - dt).max(0.0);
        }
        let after = self.rehang_after();
        let mut hung = Vec::new();
        for (i, s) in self.strands.iter_mut().enumerate() {
            if let Some(c) = s.cut.as_mut() {
                *c += dt;
                if *c >= after {
                    s.cut = None;
                    hung.push(i);
                }
            }
        }
        hung
    }

    /// 단계를 `to`로(오를 때만): 3단계가 되면 끊긴 줄을 다 다시 건다(건너편의 사람들 — B-5). 다시 걸린 줄 번호들.
    pub fn enter(&mut self, to: u8) -> Vec<usize> {
        if to <= self.phase {
            return Vec::new();
        }
        self.phase = to;
        let mut hung = Vec::new();
        if to == 3 {
            for (i, s) in self.strands.iter_mut().enumerate() {
                if s.cut.take().is_some() {
                    hung.push(i);
                }
            }
            self.cut_cd = t::WARDEN_CUT_FIRST;
        }
        if to == 2 {
            self.cut_cd = t::WARDEN_CUT_FIRST;
        }
        if to == 4 {
            // 끝: 끊긴 줄은 그대로 걸어 두고(사람들이 다시 건다) 굵은 줄만.
            for s in &mut self.strands {
                s.cut = None;
            }
            self.throw = None;
            self.throw_gap = t::WARDEN_THROW_FIRST;
        }
        hung
    }

    /// 다음에 건너올 이웃(3단계에 줄이 걸릴 때). 넷을 다 건넜으면 None.
    pub fn join_next(&mut self) -> Option<Who> {
        let who = JOINERS.get(self.joined as usize).copied()?;
        self.joined += 1;
        Some(who)
    }

    /// 끝: 굵은 줄 한 틱. 쥐고 있거나 다 걸었으면 던지지 않는다.
    pub fn throw_tick(&mut self, dt: f32) -> Throw {
        if self.phase < 4 || self.held || self.hung >= HANGS {
            self.throw = None;
            return Throw::Idle;
        }
        let Some(time) = self.throw.as_mut() else {
            self.throw_gap -= dt;
            if self.throw_gap <= 0.0 {
                self.throw = Some(0.0);
            }
            return Throw::Idle;
        };
        *time += dt;
        let k = *time;
        if k >= t::WARDEN_THROW_TIME {
            self.throw = None;
            self.throw_gap = t::WARDEN_THROW_GAP;
            return Throw::Missed;
        }
        if k >= t::WARDEN_THROW_TIME - t::WARDEN_CATCH_EARLY {
            Throw::Catchable
        } else {
            Throw::Idle
        }
    }

    /// 던지는 줄이 날아온 몫(0..1 — 그림의 띠 채움).
    pub fn throw_fill(&self) -> Option<f32> {
        self.throw
            .map(|k| crate::enemy::tele_progress(k, t::WARDEN_THROW_TIME))
    }

    /// 받아쳐 줄 끝을 잡았다.
    pub fn catch(&mut self) {
        self.throw = None;
        self.held = true;
    }

    /// 쥔 줄을 놓쳤다(떨어졌다): 줄이 돌아가고 다시 던진다.
    pub fn drop_held(&mut self) {
        if self.held {
            self.held = false;
            self.throw_gap = t::WARDEN_THROW_GAP;
        }
    }

    /// 쥔 줄을 차례의 말뚝에 걸었다. 몇째인지(1..=3).
    pub fn hang(&mut self) -> u8 {
        self.held = false;
        self.hung = (self.hung + 1).min(HANGS);
        self.throw_gap = t::WARDEN_THROW_GAP;
        self.hung
    }
}

/// 체력에서 단계: ⅔ 위 1 · ⅓ 위 2 · 그 아래 3 · 다하면 4(받아서 건다).
pub fn phase_of(hp: i32, max: i32) -> u8 {
    if hp <= 0 {
        4
    } else if hp * 3 > max * 2 {
        1
    } else if hp * 3 > max {
        2
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass() -> Pass {
        Pass::parse(crate::wild::REGIONS[crate::wild::PASS].rows).expect("바람 고개에 할배 자리")
    }

    /// 바람 고개의 줄 셋은 다 가운데 섬에 한끝을 둔다 — 할배가 거기서 끊는다.
    #[test]
    fn the_three_strands_all_reach_the_middle_island() {
        let p = pass();
        assert_eq!(p.strands.len(), 3);
        let rows = crate::wild::REGIONS[crate::wild::PASS].rows;
        let island = crate::wild::cells_of(rows, ISLAND_MARK)[0];
        for s in &p.strands {
            assert!(s.ends.0.distance(island) < s.ends.1.distance(island));
            assert!(s.ends.0.distance(island) < 64.0, "{:?}", s.ends);
            assert!(!s.cells.is_empty());
        }
    }

    #[test]
    fn the_span_is_air_until_the_three_ropes_are_hung() {
        let mut p = pass();
        assert!(p.span0.len() >= 16, "고개 너머로 두 칸 너비 다리");
        let (air, bridges) = p.air_and_bridges();
        assert!(p
            .span0
            .iter()
            .all(|c| air.contains(c) && !bridges.contains(c)));
        p.calm = true;
        let (air, bridges) = p.air_and_bridges();
        assert!(p
            .span0
            .iter()
            .all(|c| bridges.contains(c) && !air.contains(c)));
        // 줄다리는 할배가 끊는 줄이 아니다.
        assert_eq!(p.strands.len(), 3);
        assert!(p
            .strands
            .iter()
            .all(|s| s.cells.iter().all(|c| !p.span0.contains(c))));
    }

    #[test]
    fn phases_follow_thirds_of_the_health() {
        let m = t::WARDEN_HP;
        assert_eq!(phase_of(m, m), 1);
        assert_eq!(phase_of(m * 2 / 3, m), 2);
        assert_eq!(phase_of(m / 3, m), 3);
        assert_eq!(phase_of(0, m), 4);
    }

    /// 2단계: 끊은 줄은 허공이 되고 `WARDEN_REHANG` 뒤 다시 걸린다. 3단계에 들면 끊긴 줄이 다 바로 걸린다.
    #[test]
    fn cut_strands_turn_to_air_and_come_back() {
        let mut p = pass();
        // 줄다리 칸(0440)도 풀리기 전엔 허공.
        let all_air = p.air0.len() + p.span0.len();
        p.enter(1);
        p.enter(2);
        assert!(
            p.goal(p.strands[0].ends.0).is_none(),
            "처음엔 조금 기다린다"
        );
        p.tick(t::WARDEN_CUT_FIRST + 0.01);
        let g = p.goal(p.strands[1].ends.0).expect("끊으러 간다");
        let i = p.cut_near(g).expect("끊는다");
        let (air, bridges) = p.air_and_bridges();
        assert_eq!(air.len(), all_air + p.strands[i].cells.len());
        assert!(p.strands[i].cells.iter().all(|c| !bridges.contains(c)));
        assert!(p.tick(t::WARDEN_REHANG - 0.1).is_empty());
        assert_eq!(p.tick(0.2), vec![i]);
        assert_eq!(p.air_and_bridges().0.len(), all_air);
        // 다시 끊고 3단계로: 바로 걸린다.
        p.tick(t::WARDEN_CUT_EVERY + 0.01);
        let g = p.goal(p.strands[0].ends.0).unwrap();
        let j = p.cut_near(g).unwrap();
        assert_eq!(p.enter(3), vec![j]);
        assert!(p.strands.iter().all(|s| s.whole()));
    }

    /// 끝: 굵은 줄은 늦게 날아와 끝머리에만 잡힌다. 놓치면 돌아가 다시 던지고, 잡으면 셋을 걸 때까지.
    #[test]
    fn the_thick_rope_is_caught_at_its_end_and_hung_three_times() {
        let mut p = pass();
        p.enter(4);
        let mut seen = Vec::new();
        let mut time = 0.0;
        while time < t::WARDEN_THROW_FIRST + t::WARDEN_THROW_TIME + 0.1 {
            let s = p.throw_tick(t::TICK_DT);
            if seen.last() != Some(&s) {
                seen.push(s);
            }
            time += t::TICK_DT;
        }
        assert_eq!(
            seen,
            vec![Throw::Idle, Throw::Catchable, Throw::Missed, Throw::Idle]
        );
        for n in 1..=HANGS {
            while p.throw_tick(t::TICK_DT) != Throw::Catchable {}
            p.catch();
            assert_eq!(p.throw_tick(1.0), Throw::Idle, "쥐고 있으면 던지지 않는다");
            assert_eq!(p.hang(), n);
        }
        assert_eq!(p.throw_tick(10.0), Throw::Idle);
    }

    #[test]
    fn four_neighbours_cross_in_order() {
        let mut p = pass();
        let got: Vec<Who> = std::iter::from_fn(|| p.join_next()).collect();
        assert_eq!(got, JOINERS.to_vec());
    }
}
