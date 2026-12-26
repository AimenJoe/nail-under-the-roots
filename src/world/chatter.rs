//! 2장 동행 수다의 월드 쪽(0357): 때를 보고 `banter::pick`으로 고르고, 한 줄씩 머리 위에 띄운다.
//! 한 줄이 끝날 때마다 다음 줄로 — 그 사이 싸움이 나면(깨어난 적·지키기·마루, 포포가 읽는 중) 멈추고, 한동안 조용하면
//! "아까 하던 얘기" 한 줄로 다시 잇는다(God of War·Veilguard). 다 하면 `AdvEvent::Banter`로 앱이 기록에 적는다.
//! 모닥불의 긴 이야기(`When::Rest`)는 앱이 쉬기에서 고른다 — 여기는 걷는 동안의 것만.

use super::*;
use crate::banter::{self, Banter, Ctx, Voice, When};

/// 떠 있는 수다.
#[derive(Clone, Copy, Debug)]
pub struct Talk {
    pub id: &'static str,
    /// 지금 줄(번호).
    pub line: usize,
    /// 이 줄을 띄운 지(초).
    pub t: f32,
    /// 싸움으로 멈췄다(말풍선을 숨긴다).
    pub held: bool,
    /// 멈췄다 다시 이은 참: 이 줄 앞에 "아까 하던 얘기"를 먼저.
    pub resume: bool,
}

/// 수다의 때를 재는 것.
#[derive(Clone, Debug, Default)]
pub struct Chatter {
    /// 한 수다(기록에서 앱이 채우고, 다 하면 더한다).
    pub said: Vec<&'static str>,
    pub now: Option<Talk>,
    /// 다음 수다까지 쉬는 시간.
    gap: f32,
    /// 싸움 없이 걸은 시간(`When::Idle`).
    idle: f32,
    /// 싸움이 없은 지.
    calm: f32,
    /// 들어선 지역과 그 지역에서 아직 "들어섬"을 묻지 않았나.
    region: Option<usize>,
    arrive: Option<f32>,
    /// 지난 틱에 깨어 있던 적이 있었나(`When::Won`).
    foes: bool,
    /// 이미 물어본 지도 글자(지역마다).
    near: Vec<char>,
    /// 난수(고르기 동률).
    roll: u32,
}

impl Talk {
    /// 지금 보일 (누가, 글) — 멈춘 동안은 없다.
    pub fn shown(&self) -> Option<(Voice, crate::i18n::Tr)> {
        if self.held {
            return None;
        }
        let b = banter::by_id(self.id)?;
        let ln = b.lines.get(self.line)?;
        Some(if self.resume {
            (ln.who, resume_line(ln.who))
        } else {
            (ln.who, ln.text)
        })
    }
}

fn resume_line(v: Voice) -> crate::i18n::Tr {
    match v {
        Voice::Me => |s| s.bt_resume_me,
        Voice::Popo => |s| s.bt_resume_popo,
        Voice::Momo => |s| s.bt_resume_momo,
    }
}

impl World {
    /// 수다의 말하는 이가 지금 서 있는 자리(없으면 그 줄은 건너뛴다).
    pub fn voice_at(&self, v: Voice) -> Option<Vec2> {
        match v {
            Voice::Me => Some(self.player.pos),
            Voice::Popo => self.npc.as_ref().map(|n| n.pos),
            Voice::Momo => self
                .companion
                .as_ref()
                .filter(|c| c.who == Who::Momo)
                .map(|c| c.pos),
        }
    }

    fn banter_ctx(&self) -> (Option<usize>, bool, bool) {
        let site = self.adv.region.and_then(crate::atlas::site_of_region);
        let nail = self.character == crate::equipment::Character::Mole;
        let momo = self.companion.as_ref().is_some_and(|c| c.who == Who::Momo);
        (site, nail, momo)
    }

    /// 싸움 한가운데인가(수다를 멈춘다): 곁의 깨어난 적, 지키기·마루, 포포가 읽는 중, 쓰러짐.
    fn banter_danger(&self) -> bool {
        let p = self.player.pos;
        !self.player.is_alive()
            || self.fighting()
            || self.reading.is_some()
            || self
                .enemies
                .iter()
                .any(|e| e.alive && !e.asleep && e.pos.distance(p) < t::BANTER_DANGER_R)
    }

    /// 들판의 한 틱(`wild_post`에서).
    pub(super) fn banter_tick(&mut self, dt: f32) {
        let danger = self.banter_danger();
        let foes = self.enemies.iter().any(|e| e.alive && !e.asleep);
        let won = self.chatter.foes && !foes && self.player.is_alive();
        self.chatter.foes = foes;
        if danger {
            self.chatter.calm = 0.0;
            self.chatter.idle = 0.0;
        } else {
            self.chatter.calm += dt;
            self.chatter.idle += dt;
        }
        if self.chatter.region != self.adv.region {
            self.chatter.region = self.adv.region;
            self.chatter.arrive = Some(t::BANTER_ARRIVE);
            self.chatter.near.clear();
        }
        if let Some(mut talk) = self.chatter.now {
            self.chatter.now = self.talk_step(&mut talk, danger, dt).then_some(talk);
            if self.chatter.now.is_none() {
                self.chatter.said.push(talk.id);
                self.chatter.gap = t::BANTER_GAP;
                self.chatter.idle = 0.0;
                self.adv
                    .events
                    .push(crate::adventure::AdvEvent::Banter(talk.id));
            }
            return;
        }
        self.chatter.gap = (self.chatter.gap - dt).max(0.0);
        if let Some(a) = self.chatter.arrive.as_mut() {
            if !danger {
                *a -= dt;
            }
        }
        // 이긴 순간과 체력이 하나 남은 것은 쉬는 시간을 기다리지 않는다(그때 말해야 뜻이 있다).
        let when = if won && self.player.hp <= 1 {
            Some(When::Hurt)
        } else if won {
            Some(When::Won)
        } else if danger || self.chatter.gap > 0.0 {
            None
        } else if self.chatter.arrive.is_some_and(|a| a <= 0.0) {
            self.chatter.arrive = None;
            Some(When::Arrive)
        } else if let Some(c) = self.banter_near() {
            self.chatter.near.push(c);
            Some(When::Near(c))
        } else if self.chatter.idle >= t::BANTER_IDLE {
            self.chatter.idle = 0.0;
            Some(When::Idle)
        } else {
            None
        };
        if let Some(when) = when {
            if let Some(b) = self.banter_pick(when) {
                self.start_talk(b);
            }
        }
    }

    /// 곁의 지도 글자 중 아직 묻지 않은, 수다가 걸린 것.
    fn banter_near(&self) -> Option<char> {
        let p = self.player.pos;
        self.wild_marks
            .iter()
            .filter(|(c, _)| !self.chatter.near.contains(c))
            .filter(|(c, _)| banter::BANTERS.iter().any(|b| b.when == When::Near(*c)))
            .find(|(_, q)| q.distance(p) < t::BANTER_NEAR_R)
            .map(|(c, _)| *c)
    }

    /// 이 때의 수다(규칙 표에서). 말하는 이가 다 곁에 있어야 한다.
    pub fn banter_pick(&mut self, when: When) -> Option<&'static Banter> {
        let (site, nail, momo) = self.banter_ctx();
        let lore = self.adv.lore;
        let c = Ctx {
            site,
            nail,
            momo,
            lore: &lore,
        };
        self.chatter.roll = self
            .chatter
            .roll
            .wrapping_mul(1_103_515_245)
            .wrapping_add(12_345);
        let roll = (self.chatter.roll >> 8) as f32 / (1u32 << 24) as f32;
        let said = self.chatter.said.clone();
        let b = banter::pick(when, &c, &|id| said.contains(&id), roll)?;
        b.lines
            .iter()
            .all(|l| self.voice_at(l.who).is_some())
            .then_some(b)
    }

    fn start_talk(&mut self, b: &'static Banter) {
        self.chatter.now = Some(Talk {
            id: b.id,
            line: 0,
            t: 0.0,
            held: false,
            resume: false,
        });
    }

    /// 한 틱: 멈추기·다시 잇기·다음 줄. 다 했으면 false.
    fn talk_step(&mut self, talk: &mut Talk, danger: bool, dt: f32) -> bool {
        let Some(b) = banter::by_id(talk.id) else {
            return false;
        };
        if danger {
            if !talk.held {
                talk.held = true;
            }
            return true;
        }
        if talk.held {
            if self.chatter.calm < t::BANTER_RESUME {
                return true;
            }
            talk.held = false;
            talk.resume = true;
            talk.t = 0.0;
        }
        talk.t += dt;
        let s = crate::i18n::s();
        let text = if talk.resume {
            resume_line(b.lines[talk.line].who)(s)
        } else {
            (b.lines[talk.line].text)(s)
        };
        if talk.t < banter::line_secs(text) {
            return true;
        }
        talk.t = 0.0;
        if talk.resume {
            talk.resume = false;
            return true;
        }
        talk.line += 1;
        talk.line < b.lines.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut World, secs: f32) {
        let n = (secs * 60.0) as usize;
        for _ in 0..n {
            w.banter_tick(1.0 / 60.0);
        }
    }

    /// 언덕에 들어서 조금 걸으면 들어섬 수다가 한 줄씩 나오고, 다 하면 앱에 알리고 다시 나오지 않는다.
    #[test]
    fn arriving_on_the_hill_starts_a_talk_that_ends_once() {
        let mut w = World::wild(crate::wild::HILL_FULL, Some('1'));
        w.enemies.clear();
        w.adv.events.clear();
        run(&mut w, t::BANTER_ARRIVE + 0.1);
        let talk = w.chatter.now.expect("들어섬 수다");
        assert_eq!(talk.id, "hill_arrive");
        assert!(talk.shown().is_some());
        run(&mut w, 20.0);
        assert!(w
            .adv
            .events
            .contains(&crate::adventure::AdvEvent::Banter("hill_arrive")));
        assert!(w.chatter.said.contains(&"hill_arrive"));
    }

    /// 수다 중에 적이 깨어나면 멈추고(말풍선 없음), 조용해지면 "아까 하던 얘기"로 다시 잇는다.
    #[test]
    fn a_fight_holds_the_talk_and_calm_resumes_it() {
        let mut w = World::wild(crate::wild::HILL_FULL, Some('1'));
        w.enemies.clear();
        run(&mut w, t::BANTER_ARRIVE + 0.1);
        assert!(w.chatter.now.is_some());
        let mut e = crate::enemy::Enemy::new(Kind::Beetle, w.player.pos + vec2(30.0, 0.0));
        e.asleep = false;
        w.enemies.push(e);
        run(&mut w, 0.5);
        let talk = w.chatter.now.expect("멈춰 있다");
        assert!(talk.held && talk.shown().is_none());
        w.enemies.clear();
        run(&mut w, t::BANTER_RESUME + 0.1);
        let talk = w.chatter.now.expect("다시 잇는다");
        assert!(talk.resume && !talk.held);
    }

    /// 모닥불의 긴 이야기는 차례가 있다: 좌판 이야기를 먼저 하고, 한 것은 다시 고르지 않는다.
    #[test]
    fn campfire_talks_come_in_order_and_once() {
        let mut w = World::wild(crate::wild::HILL_FULL, Some('1'));
        let b = w.banter_pick(When::Rest).expect("첫 모닥불 이야기");
        assert_eq!(b.id, "camp_hill_stall");
        w.chatter.said.push(b.id);
        assert!(w
            .banter_pick(When::Rest)
            .is_none_or(|b| b.id != "camp_hill_stall"));
    }
}
