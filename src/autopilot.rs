//! 공식 페이지 클립 찍기 전용 자동 조종(`--features clip`, 0228 덧붙임). 월드를 보고 `Actions`를 만든다.
//! 전에는 정해 둔 키를 시간대로만 눌러 허공을 치고 벽으로 달렸다(사장 "너무 못하는데"). 배포 빌드에는 들어가지 않는다.
//! - 가장 가까운 적에게 다가가 박자(`BEAT_PERIOD`)마다 친다. 넷째 이음은 강공격(누르고 있다 떼기).
//! - 가까운 적의 예고가 다 차 가면 피한다(나일 = 굴파기로 숨었다 솟구치기, 모모·도토 = 회피).
//! - 모모는 멀면 달리다 떼어 멀리뛰기로 적 위에 내려앉고, 도토는 거리를 두고 던진다. 게이지가 차고 적이 둘 넘으면 필살기.
use macroquad::prelude::*;

use crate::equipment::Character;
use crate::input::Actions;
use crate::tuning as t;
use crate::world::World;

#[derive(Default)]
pub struct Pilot {
    /// 다음 타까지 남은 시간.
    swing: f32,
    combo: u32,
    /// 강공격 모으기로 공격을 누르고 있을 남은 시간.
    charge: f32,
    /// 회피(굴파기·달리기)를 누르고 있을 남은 시간.
    dodge: f32,
    running: bool,
}

impl Pilot {
    pub fn act(&mut self, w: &World, mut a: Actions, dt: f32) -> Actions {
        // 사람이 누르면 사람이 먼저.
        if a.move_dir != Vec2::ZERO || a.attack || a.dodge || a.special {
            return a;
        }
        self.swing -= dt;
        self.charge -= dt;
        self.dodge -= dt;
        let p = &w.player;
        let target = w
            .enemies
            .iter()
            .filter(|e| e.alive && e.hittable())
            .min_by(|x, y| x.pos.distance(p.pos).total_cmp(&y.pos.distance(p.pos)));
        let Some(e) = target else {
            self.running = false;
            // 적이 없으면 굴 안에서 아직 안 비운 싸움방으로 걷는다(문은 방 가운데 줄에 있다).
            a.move_dir = explore(w);
            return a;
        };
        let to = e.pos - p.pos;
        let d = to.length();
        let dir = to.normalize_or_zero();
        a.aim = dir;
        let threat = w.enemies.iter().any(|e| {
            e.alive
                && e.pos.distance(p.pos) < 64.0
                && (e.telegraph().is_some_and(|k| k > 0.55) || e.parryable())
        });
        let crowd = w.enemies.iter().filter(|e| e.alive).count();
        if p.sp_full() && crowd >= 2 && d < 90.0 {
            a.special = true;
            return a;
        }
        match w.character {
            Character::Mole | Character::Kongi => {
                self.melee(&mut a, d, dir, threat, p.burrow_cd <= 0.0)
            }
            Character::Momo => {
                // 멀면 달리다가 멀리뛰기 거리에서 뗀다.
                if self.running {
                    a.move_dir = dir;
                    if d <= t::JUMP_DIST {
                        self.running = false;
                    } else {
                        a.dodge_held = true;
                    }
                    return a;
                }
                if d > t::JUMP_DIST + 30.0 && !threat {
                    self.running = true;
                    a.dodge = true;
                    a.dodge_held = true;
                    a.move_dir = dir;
                    return a;
                }
                self.melee(&mut a, d, dir, threat, true);
            }
            Character::Doto => {
                // 던지는 거리 안(너무 가까우면 물러난다)에서 박자마다 던진다.
                if threat && self.dodge <= -0.8 {
                    a.dodge = true;
                    self.dodge = 0.0;
                } else if d < 44.0 {
                    // 물러나되 벽으로 몰리지 않게 방 가운데 쪽으로 비켜 선다.
                    let mid = (w.room.center() - p.pos).normalize_or_zero();
                    a.move_dir = (-dir + mid * 1.2).normalize_or_zero();
                } else if d > 96.0 {
                    a.move_dir = dir;
                }
                self.strike(&mut a, d < 110.0);
            }
        }
        a
    }

    /// 붙어서 치기(나일·모모·콩이). `burrow` = 굴파기·회피·웅크리기를 쓸 수 있다.
    fn melee(&mut self, a: &mut Actions, d: f32, dir: Vec2, threat: bool, burrow: bool) {
        if self.dodge > 0.0 {
            // 땅속(나일): 적 쪽으로 파고들다 떼면 솟구친다.
            a.dodge_held = true;
            a.move_dir = dir;
            return;
        }
        if threat && burrow && self.dodge <= -0.6 {
            a.dodge = true;
            a.dodge_held = true;
            self.dodge = 0.35;
            return;
        }
        if d > 20.0 {
            a.move_dir = dir;
        }
        self.strike(a, d < 26.0);
    }

    /// 박자마다 한 타, 넷째 이음은 강공격.
    fn strike(&mut self, a: &mut Actions, in_range: bool) {
        if self.charge > 0.0 {
            a.attack_held = true;
            return;
        }
        if !in_range || self.swing > 0.0 {
            return;
        }
        a.attack = true;
        a.attack_held = true;
        self.combo += 1;
        if self.combo.is_multiple_of(4) {
            // 평타 뒤 계속 누르고 있다 뗀다(0161) — 다 모이는 시간 + 조금.
            self.charge = t::HEAVY_CHARGE + 0.2;
            self.swing = t::HEAVY_CHARGE + 0.2 + t::BEAT_PERIOD;
        } else {
            self.swing = t::BEAT_PERIOD;
        }
    }
}

/// 격자 위 너비 우선으로 `to`에 가는 길의 다음 칸 한가운데. 벽만 막는다(소품은 몸이 비껴 간다). 길이 없으면 `None`.
fn step_toward(w: &World, from: Vec2, to: Vec2) -> Option<Vec2> {
    use crate::map::Cell;
    let g = w.room.grid.as_ref()?;
    let cell = |p: Vec2| ((p.x / 16.0).floor() as i32, (p.y / 16.0).floor() as i32);
    let (start, end) = (cell(from), cell(to));
    if start == end {
        return Some(to);
    }
    let at = |x: i32, y: i32| (y.max(0) as usize) * g.w + x.max(0) as usize;
    // 목적지에서 거꾸로 퍼뜨려, 지금 칸의 이웃 가운데 목적지에 가장 가까운 칸으로.
    let mut dist = vec![u32::MAX; g.w * g.h];
    if g.get_i(end.0, end.1) == Cell::Wall {
        return None;
    }
    dist[at(end.0, end.1)] = 0;
    let mut q = std::collections::VecDeque::from([end]);
    while let Some((x, y)) = q.pop_front() {
        if (x, y) == start {
            break;
        }
        for (dx, dy) in crate::dungeon::DIRS {
            let (nx, ny) = (x + dx, y + dy);
            if g.get_i(nx, ny) != Cell::Wall && dist[at(nx, ny)] == u32::MAX {
                dist[at(nx, ny)] = dist[at(x, y)] + 1;
                q.push_back((nx, ny));
            }
        }
    }
    crate::dungeon::DIRS
        .iter()
        .map(|(dx, dy)| (start.0 + dx, start.1 + dy))
        .filter(|&(x, y)| g.get_i(x, y) != Cell::Wall && dist[at(x, y)] != u32::MAX)
        .min_by_key(|&(x, y)| dist[at(x, y)])
        .map(|(x, y)| vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0))
}

/// 굴에서 가장 가까운(방 사이 걸음 수) 안 비운 싸움방 쪽으로 한 걸음. 방 안의 길은 격자에서 찾는다(`step_toward`).
fn explore(w: &World) -> Vec2 {
    use crate::dungeon::{room_rect, RoomKind, DIRS};
    let Some(d) = w.adv.dungeon.as_ref() else {
        return Vec2::ZERO;
    };
    let from = w.adv.current_room;
    let want = |at: (i32, i32)| {
        d.room(at)
            .is_some_and(|r| !r.cleared && matches!(r.kind, RoomKind::Combat | RoomKind::Boss))
    };
    let p = w.player.pos;
    let c = room_rect(from).center() + vec2(0.0, 16.0);
    // 지금 방이 아직 안 비운 방이면(문 안쪽에 막 들어섰다) 가운데로 — 들어서면 잠기고 적이 깬다.
    if want(from) {
        return (c - p).normalize_or_zero();
    }
    // 너비 우선: 첫 걸음을 기억한다.
    let mut seen = vec![from];
    let mut q = std::collections::VecDeque::new();
    if let Some(r) = d.room(from) {
        for (k, (dx, dy)) in DIRS.iter().enumerate() {
            if r.links[k] {
                let n = (from.0 + dx, from.1 + dy);
                seen.push(n);
                q.push_back((n, k));
            }
        }
    }
    let mut first = None;
    while let Some((at, k)) = q.pop_front() {
        if want(at) {
            first = Some(k);
            break;
        }
        if let Some(r) = d.room(at) {
            for (j, (dx, dy)) in DIRS.iter().enumerate() {
                let n = (at.0 + dx, at.1 + dy);
                if r.links[j] && !seen.contains(&n) {
                    seen.push(n);
                    q.push_back((n, k));
                }
            }
        }
    }
    let Some(k) = first else {
        return Vec2::ZERO;
    };
    // 문은 변 어디에나 나고(0317) 통로 방은 굽은 길이라(0318) 격자에서 길을 찾는다: 문을 지나 다음 방 안 두 칸까지.
    let door = d.room(from).map_or(c, |r| r.door_pos(k));
    let through = door + vec2(DIRS[k].0 as f32, DIRS[k].1 as f32) * 56.0;
    let goal = step_toward(w, p, through).unwrap_or(through);
    (goal - p).normalize_or_zero()
}
