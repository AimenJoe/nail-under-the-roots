//! 턱에서 뛰어내리기(2장 T2 — `docs/chapter-2/plan.md` "T2 높낮이", `src/heights.rs`).
//! 턱 쪽으로 `LEDGE_HOLD` 누르고 있으면 뛰어내린다(ALttP의 턱 타이머 — 손을 떼거나 쪽을 바꾸면 처음부터).
//! 턱 쪽으로 누른 채 공격하면 기다리지 않고 **뛰어내려 찍기**: 내려앉으며 둘레를 강타로 친다.
//! 달리는 중(모모·도토 `run.rs`)이면 기다리지 않고 바로 뛰어내린다.

use super::*;

impl Player {
    /// 서 있을 때 턱을 본다. 뛰어내리기를 시작했으면 true(이 틱의 다른 일은 하지 않는다).
    pub(super) fn ledge_step(&mut self, c: &Ctx<'_>) -> bool {
        let Some(d) = self.ledge else {
            self.ledge_hold = 0.0;
            return false;
        };
        let plunge = self.armed && self.no_attack <= 0.0 && self.attack_buf > 0.0;
        self.ledge_hold += c.dt;
        if plunge || self.ledge_hold >= t::LEDGE_HOLD {
            self.start_drop(d, plunge);
            return true;
        }
        false
    }

    /// 턱 쪽으로 누르는 동안(0350): (내려앉을 자리, 기다림 0..1). 렌더가 아래 단에 내려앉을 자리를 미리 그린다.
    pub fn ledge_aim(&self) -> Option<(Vec2, f32)> {
        if !matches!(self.state, State::Free) {
            return None;
        }
        let d = self.ledge?;
        Some((
            d.landing(self.pos),
            (self.ledge_hold / t::LEDGE_HOLD).clamp(0.0, 1.0),
        ))
    }

    pub(super) fn start_drop(&mut self, d: crate::heights::Drop, slam: bool) {
        self.ledge_hold = 0.0;
        self.attack_buf = 0.0;
        self.dodge_buf = 0.0;
        self.combo_timer = 0.0;
        self.queued = None;
        self.vel = Vec2::ZERO;
        self.facing = d.dir;
        let to = d.landing(self.pos);
        self.state = State::Drop {
            time: 0.0,
            from: self.pos,
            to,
            slam,
        };
        self.events.push(Event::Hop);
    }

    pub(super) fn tick_drop(
        &mut self,
        c: &Ctx<'_>,
        time: f32,
        from: Vec2,
        to: Vec2,
        slam: bool,
    ) -> Option<Strike> {
        let time = time + c.dt;
        let k = (time / t::LEDGE_DROP_TIME).min(1.0);
        self.pos = from.lerp(to, k);
        if time < t::LEDGE_DROP_TIME {
            self.state = State::Drop {
                time,
                from,
                to,
                slam,
            };
            return None;
        }
        self.state = State::Free;
        self.events.push(Event::JumpLand { stomp: slam });
        slam.then(|| self.plunge_strike())
    }

    /// 뛰어내려 찍기의 타격: 내려앉은 자리 둘레, 강타 판정.
    fn plunge_strike(&mut self) -> Strike {
        self.swing_id += 1;
        Strike {
            id: self.swing_id,
            kind: StrikeKind::Heavy,
            shape: Shape::Circle {
                center: self.pos,
                r: t::PLUNGE_RADIUS,
            },
            damage: t::PLUNGE_DAMAGE + self.stats.damage,
            knockback: t::PLUNGE_KNOCKBACK,
            stun: t::PLUNGE_STUN,
            hitstop: t::PLUNGE_HITSTOP,
            shake: t::PLUNGE_SHAKE,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: true,
            src: 0,
        }
    }
}
