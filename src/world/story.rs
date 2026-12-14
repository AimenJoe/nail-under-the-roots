//! 런 안의 이야기 상태(0170 R11, 0307 R46): `Story`·`StorySeed`·`StoryItem`과 꽃잎·실의 기억·부탁·샘의 틱.

use super::*;

/// 런의 이야기 깃발(0169 R2): 어떤 보스와 싸우는 중인지·이겼는지, 길이 열렸는지, 한 번만 알리는 토스트를 알렸는지.
#[derive(Default)]
pub struct Story {
    // 0170 R11: 필드는 모두 비공개. 바깥은 아래 메서드로만 읽고 바꾼다 — 이야기 깃발의 진실은 기록(profile)이고, 여기는 이번 런의 상태.
    /// 모모(0046): 첫 길 끝에서 싸우나(앱이 기록에서 정하고, 모모에게 쓰러지면 이번 런엔 끈다), 지금까지 이긴 수(빈 자리의 꽃잎).
    momo_fight: bool,
    /// 굴토끼 옛 굴(0165)이 길 지도에 열렸나(모모가 돌아온 뒤). 길을 짤 때 본다.
    warren_open: bool,
    /// 물길 굴(0275, 옆 굴)이 열렸나: 엔딩을 하나라도 본 기록. 셋째 길 끝 출구에서 묻는다.
    side_open: bool,
    momo_wins: u8,
    /// 도토(0052): 둘째 길 끝에서 싸우나(돌아오기 전까지, 쓰러지면 이번 런엔 끈다). 묻힌 도토리.
    doto_fight: bool,
    /// 이번 런에 덤불에 찔린 적이 있나(처음 한 번만 알려 준다, 0149).
    pub(super) thorn_told: bool,
    /// 흰 실 그물(0165)에 처음 걸렸을 때 한 번 알려 줬나.
    pub(super) web_told: bool,
    /// 물살 한마디(0275)를 이 런에 했나.
    pub(super) stream_told: bool,
    /// 콩이(0054): 셋째 길 끝에서 싸우나(돌아오기 전까지, 쓰러지면 이번 런엔 끈다).
    kongi_fight: bool,
    /// 토끼풀(0165): 굴토끼 옛 굴 끝에서 싸우나(돌아오기 전까지, 쓰러지면 이번 런엔 끈다).
    clover_fight: bool,
    /// 무무(0275 P5): 넷째 길 끝에서 싸우나(풀려나기 전까지, 쓰러지면 이번 런엔 끈다).
    mumu_fight: bool,
    /// 토끼풀 가족이 마을에 돌아왔다(기록 `CLOVER_BACK`): 참 엔딩 에필로그에 한 줄 더.
    clover_back: bool,
    /// 고치를 쳤을 때 한 번 알려 줬나 / 마지막으로 튕긴 공격 번호.
    pub(super) cocoon_told: bool,
    /// 모모가 떠난 자리의 시든 꽃잎(0164). 밟으면 줍는다(`petal_tick`).
    pub(super) petals: Vec<Vec2>,
    /// 시든 꽃잎을 주웠다(기록 `key::PETAL`): 모모를 만나기 전에도 도감에 '???' 칸이 선다.
    petal_found: bool,
    /// 실의 기억(0273 A): 이번 런에 주울 다음 조각(1..=6). 주우면 None — 한 런에 하나.
    memory_next: Option<u8>,
    /// 굴 바닥에 놓인 실의 기억 자리. 굴을 떠나면 치운다(`clear_pickups`) — 다음 굴에 다시 놓인다.
    memory_at: Option<Vec2>,
    /// 이번 런에 들어선 굴 수(실의 기억은 둘째 굴부터).
    burrows: u32,
    /// 이웃의 부탁(0273 B, 0405): 이번 런에 찾을 수 있는 것들(표 차례). 하나 주우면 모두 비운다 — 런마다 하나.
    quest_wish: [QuestWish; QUEST_SLOTS],
    /// 지금 굴에 놓인(놓일) 부탁: `quests::ALL` 번호와 그것이 놓이는 지대(None = 어느 굴이든). 주우면 None.
    quest_next: QuestWish,
    /// 굴 바닥에 놓인 부탁 물건 자리. 굴을 떠나면 치우고 다음 맞는 굴에 다시 놓는다.
    quest_at: Option<Vec2>,
}

/// 기록(profile)이 새 런의 이야기에 주는 것(0170 R11). 앱이 기록에서 만들어 `Story::seed`에 넣는다. 월드는 기록을 모른다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StorySeed {
    pub momo_wins: u8,
    pub momo_fight: bool,
    pub doto_fight: bool,
    pub kongi_fight: bool,
    pub clover_fight: bool,
    pub mumu_fight: bool,
    pub clover_back: bool,
    pub warren_open: bool,
    /// 물길 굴(0275): 엔딩을 하나라도 본 기록이면 셋째 길 끝 출구에서 "가장 깊은 곳 / 물길 굴"을 묻는다.
    pub side_open: bool,
    /// 실의 기억(0273 A): 이번 런에 놓을 다음 조각. 반쪽 엔딩을 본 기록의 첫 시작에서만.
    pub memory_next: Option<u8>,
    /// 이웃의 부탁(0273 B, 0405): 이번 런에 굴에서 찾을 수 있는 것들(번호, 지대 — 표 차례로 앞에서부터 채운다).
    /// 들은 부탁을 아직 못 찾은 기록의 첫 시작에서만. 굴마다 지대가 맞는 첫 것이 놓인다.
    pub quests: [QuestWish; QUEST_SLOTS],
}

/// 부탁 하나(번호, 놓이는 지대 — None = 어느 굴이든). 빈칸은 None.
pub type QuestWish = Option<(u8, Option<crate::biome::Biome>)>;
/// 런에 넣을 수 있는 부탁 칸 수 = 이웃 수(`quests::ALL`).
pub const QUEST_SLOTS: usize = 7;

impl StorySeed {
    /// 부탁 하나만 넣은 씨앗(시험·개발 시나리오).
    pub fn one_quest(i: u8, biome: Option<crate::biome::Biome>) -> [QuestWish; QUEST_SLOTS] {
        let mut q = [None; QUEST_SLOTS];
        q[0] = Some((i, biome));
        q
    }
}

/// 보스를 이긴 결과: 이긴 수와 돌아왔나(모모만 세 번).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossBeaten {
    pub wins: u8,
    pub back: bool,
}

impl Story {
    pub fn seed(&mut self, s: StorySeed) {
        self.momo_wins = s.momo_wins;
        self.momo_fight = s.momo_fight;
        self.doto_fight = s.doto_fight;
        self.kongi_fight = s.kongi_fight;
        self.clover_fight = s.clover_fight;
        self.mumu_fight = s.mumu_fight;
        self.clover_back = s.clover_back;
        self.warren_open = s.warren_open;
        self.side_open = s.side_open;
        self.memory_next = s.memory_next;
        self.memory_at = None;
        self.burrows = 0;
        self.quest_wish = s.quests;
        self.quest_next = s.quests.iter().flatten().copied().next();
        self.quest_at = None;
    }

    /// 이번 런에 그 보스와 길 끝에서 싸우나.
    pub fn fight(&self, k: Kind) -> bool {
        match k {
            Kind::Momo => self.momo_fight,
            Kind::Doto => self.doto_fight,
            Kind::Kongi => self.kongi_fight,
            Kind::Clover => self.clover_fight,
            Kind::Mumu => self.mumu_fight,
            _ => false,
        }
    }

    /// 싸움을 켜고 끈다(쓰러지면 이번 런엔 끈다, 이어하기 복원).
    pub fn set_fight(&mut self, k: Kind, on: bool) {
        match k {
            Kind::Momo => self.momo_fight = on,
            Kind::Doto => self.doto_fight = on,
            Kind::Kongi => self.kongi_fight = on,
            Kind::Clover => self.clover_fight = on,
            Kind::Mumu => self.mumu_fight = on,
            _ => {}
        }
    }

    /// 보스를 이겼다: 이번 런엔 다시 안 싸운다. 모모(0046)는 이긴 수를 세고 세 번째에야 돌아온다.
    pub fn beat(&mut self, k: Kind) -> BossBeaten {
        if k == Kind::Momo {
            let wins = self.momo_wins.saturating_add(1);
            self.momo_wins = wins;
            let back = wins as u32 >= t::MOMO_FIGHTS;
            if back {
                self.momo_fight = false;
            }
            BossBeaten { wins, back }
        } else {
            self.set_fight(k, false);
            BossBeaten {
                wins: 1,
                back: true,
            }
        }
    }

    pub fn momo_wins(&self) -> u8 {
        self.momo_wins
    }
    pub fn warren_open(&self) -> bool {
        self.warren_open
    }
    /// 물길 굴(0275)이 열렸나.
    pub fn side_open(&self) -> bool {
        self.side_open
    }
    pub fn clover_back(&self) -> bool {
        self.clover_back
    }
    pub fn petal_found(&self) -> bool {
        self.petal_found
    }
    pub fn set_petal_found(&mut self, on: bool) {
        self.petal_found = on;
    }
    /// 바닥에 남은 시든 꽃잎들(0164·0190). 그리기는 `pickups`.
    #[cfg(test)]
    pub fn petals(&self) -> &[Vec2] {
        &self.petals
    }
    pub fn add_petal(&mut self, at: Vec2) {
        self.petals.push(at);
    }
    pub fn clear_petals(&mut self) {
        self.petals.clear();
        self.memory_at = None;
        self.quest_at = None;
    }

    /// 이번 런에 주울 실의 기억(0273 A). 주웠으면 None.
    #[cfg(test)]
    pub fn memory_next(&self) -> Option<u8> {
        self.memory_next
    }
    #[cfg(test)]
    pub fn memory_at(&self) -> Option<Vec2> {
        self.memory_at
    }

    /// 굴에 들어섰다(0273 A): 둘째 굴부터, 이번 런의 조각이 남았으면 그 굴의 놓을 자리를 돌려준다(놓기는 부르는 쪽이 `place_memory`로).
    pub fn burrow_entered(&mut self) -> bool {
        self.burrows += 1;
        self.memory_next.is_some() && self.burrows >= MEMORY_FROM_BURROW
    }
    pub fn place_memory(&mut self, at: Vec2) {
        self.memory_at = Some(at);
    }

    /// 이 지대의 굴에 부탁 물건을 놓을까(0273 B): 이번 런에 찾을 것들 가운데 지대가 맞는 첫 것을 고른다(0405 —
    /// 지대가 정해진 부탁이 표에서 앞에 있어도, 그 지대가 없는 런에서 뒤의 부탁을 막지 않는다). 고른 것은 `place_quest`가 놓는다.
    pub fn quest_wants(&mut self, biome: crate::biome::Biome) -> bool {
        if self.quest_at.is_some() {
            return false;
        }
        self.quest_next = self
            .quest_wish
            .iter()
            .flatten()
            .copied()
            .find(|(_, b)| b.is_none_or(|b| b == biome));
        self.quest_next.is_some()
    }
    pub fn place_quest(&mut self, at: Vec2) {
        self.quest_at = Some(at);
    }
    #[cfg(test)]
    pub fn quest_at(&self) -> Option<Vec2> {
        self.quest_at
    }

    /// 바닥에 놓인 이야기 물건 전부(0258): 렌더는 이것 하나만 돌며 줍는 것 표시(`draw_pickup_mark`)를 붙인다 —
    /// 어둠·그늘 위에도 반짝임이 남는다. 새 이야기 물건은 `StoryItem`에 한 줄 + 여기에 한 줄.
    pub fn pickups(&self) -> impl Iterator<Item = (StoryItem, Vec2)> + '_ {
        self.petals
            .iter()
            .map(|p| (StoryItem::Petal, *p))
            .chain(self.memory_at.map(|p| (StoryItem::Memory, p)))
            .chain(
                self.quest_at
                    .zip(self.quest_next)
                    .map(|(p, (i, _))| (StoryItem::Quest(i), p)),
            )
    }
}

/// 실의 기억은 런의 몇째 굴부터 놓이나(0273 A: 둘째 — 보스를 못 이겨도 이야기가 나아간다).
pub const MEMORY_FROM_BURROW: u32 = 2;
/// 실의 기억 조각 수(0273 A).
pub const MEMORIES: u8 = 6;

/// 바닥에 놓이는 이야기 물건(0258). 그림은 `render::fx::draw_story_pickup`이 고른다(`_` 없는 match라 새 줄을 빠뜨리면 컴파일이 안 된다).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoryItem {
    /// 모모가 남긴 시든 꽃잎(0164·0190).
    Petal,
    /// 실의 기억(0273 A): 할매의 지난날 한 조각. 흰 실 한 타래.
    Memory,
    /// 이웃의 부탁 물건(0273 B, `quests::ALL` 번호): 젖은 조약돌·갈대 피리·꽃씨 주머니·오래된 깍정이.
    Quest(u8),
}

impl World {
    /// 시든 꽃잎(0164): 밟으면 줍는다 — 토스트, 분홍 반짝임, 도감 '???'. 앱이 기록에 남긴다(`AdvEvent::PetalFound`).
    pub fn petal_tick(&mut self) -> bool {
        if !self.player.is_alive() || !self.player.on_foot() {
            return false;
        }
        let p = self.player.pos;
        let Some(i) = self
            .story
            .petals
            .iter()
            .position(|q| (p - *q).length() <= 10.0)
        else {
            return false;
        };
        let at = self.story.petals.remove(i);
        // 처음 주운 꽃잎은 "분홍빛 + 이 길로 갔다", 예전에 주운 적이 있으면 "또 … 이 길로"(0190 → 0194).
        let first = !self.story.petal_found;
        self.story.petal_found = true;
        if first {
            self.juice.found.push(Found::Petal);
        } else {
            self.juice.toast = Some((|s| s.toast_petal_trail, 3.0));
        }
        self.juice.fx.push(glint(
            at + vec2(0.0, -4.0),
            Color::new(1.0, 0.72, 0.80, 1.0),
            0.6,
        ));
        petals(
            &mut self.juice.fx,
            at,
            4,
            Color::new(0.74, 0.56, 0.60, 1.0),
            24.0,
        );
        self.adv.events.push(crate::adventure::AdvEvent::PetalFound);
        true
    }

    /// 실의 기억(0273 A): 밟으면 줍는다 — 흰 실이 풀리는 반짝임. 그림·글은 앱이 컷씬으로(`AdvEvent::MemoryFound`), 기록도 앱이.
    pub fn memory_tick(&mut self) -> bool {
        if !self.player.is_alive() || !self.player.on_foot() {
            return false;
        }
        let (Some(at), Some(n)) = (self.story.memory_at, self.story.memory_next) else {
            return false;
        };
        if (self.player.pos - at).length() > 10.0 {
            return false;
        }
        self.story.memory_at = None;
        self.story.memory_next = None;
        self.juice.fx.push(glint(
            at + vec2(0.0, -4.0),
            Color::new(0.95, 0.92, 1.0, 1.0),
            0.7,
        ));
        self.adv
            .events
            .push(crate::adventure::AdvEvent::MemoryFound(n));
        true
    }

    /// 부탁 물건 줍기(0273 B): 실의 기억과 같은 거리. 주우면 이번 런엔 더 놓지 않는다.
    pub fn quest_tick(&mut self) -> bool {
        if !self.player.is_alive() || !self.player.on_foot() {
            return false;
        }
        let (Some(at), Some((i, _))) = (self.story.quest_at, self.story.quest_next) else {
            return false;
        };
        if (self.player.pos - at).length() > 10.0 {
            return false;
        }
        self.story.quest_at = None;
        self.story.quest_next = None;
        self.story.quest_wish = [None; QUEST_SLOTS];
        self.juice.found.push(Found::Quest(i));
        self.juice.fx.push(glint(
            at + vec2(0.0, -4.0),
            Color::new(1.0, 0.95, 0.80, 1.0),
            0.7,
        ));
        self.adv
            .events
            .push(crate::adventure::AdvEvent::QuestFound(i));
        true
    }

    pub fn spring_tick(&mut self) -> bool {
        let Some(sp) = &mut self.spring else {
            return false;
        };
        if sp.drunk || !self.player.is_alive() || !self.player.on_foot() {
            return false;
        }
        if (self.player.pos - sp.pos).length() > t::SPRING_RADIUS {
            return false;
        }
        sp.drunk = true;
        let at = sp.pos;
        self.player.heal(self.player.stats.max_hp);
        self.stats.springs += 1;
        self.juice.toast = Some((|s| s.toast_spring, 2.5));
        self.juice
            .fx
            .push(ring(at, 6.0, 26.0, 0.5, Color::new(0.75, 0.92, 1.0, 1.0)));
        for k in 0..8 {
            let ang = k as f32 / 8.0 * std::f32::consts::TAU;
            let mut g = glint(
                at + vec2(ang.cos() * 12.0, ang.sin() * 6.0),
                Color::new(0.85, 0.97, 1.0, 1.0),
                0.7,
            );
            g.vel = vec2(0.0, -14.0);
            g.time = -0.07 * k as f32;
            self.juice.fx.push(g);
        }
        true
    }
}
