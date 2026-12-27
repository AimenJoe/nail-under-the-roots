//! 마을 수첩(0269 R36, 요구 2.7): 마을의 장소·물건·이웃을 적은 표. 마을 창(`app/village_menu.rs`)의 셋째 탭이 읽는다.
//!
//! 나누는 기준: 안내(`help.rs`)는 조작·규칙·시스템, 수첩은 장소·이웃·분위기. 수첩에는 버튼·수치·규칙을 쓰지 않고,
//! 같은 글을 두 곳에 쓰지 않는다(시험 `help::tests::help_and_notes_share_no_text`).
//!
//! 본 것만 열린다: 이웃은 돌아온 뒤, 부탁의 흔적은 돌려준 뒤(0273 B), 할매와 실 고리는 할매가 마을에 온 뒤(엔딩 전 스포일러를 막는다 — 2.1과 같은 기준,
//! 정체를 말하지 않는 결로). 잠금은 이미 있는 기록 깃발만 쓴다(새 키 없음).

use crate::i18n::Tr;
use crate::profile::{key, Profile};

/// 수첩 한 줄이 가리키는 것. 그림을 고르는 데 쓴다(`render::VillagePic::Spot`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Tree,
    Fire,
    Gate,
    /// 무무를 풀어 준 뒤 물웅덩이 자리(0275 P5).
    Spring,
    Stall,
    Seat,
    Bori,
    Momo,
    Doto,
    Kongi,
    Clover,
    Halmae,
    Loop,
    /// 들어준 부탁의 흔적(0273 B, `quests::ALL` 번호) — 그림은 마을의 흔적 그대로.
    Trace(u8),
    /// 이웃 곁의 등불(0304) — 그림은 걸린 등불 하나.
    Lamps,
    /// 2장 고르는 일(0354): 언덕 꽃 셋을 다 읽었다 · 모모의 방울이 걸렸다.
    Bloom,
    Chime,
    /// 잊힌 정원의 고르는 일(0427): 어치가 자리를 잊은 씨앗 하나 — 그림은 싹.
    LostSeed,
    /// 생태 조사(0428): 엉킨 풀 일곱을 갈라 꽂았다 — 그림은 세 곳의 풀 한 포기씩.
    Survey,
    /// 물가 숲 생태 조사(0449): 갈대밭 속 숨은 못 — 그림은 맴도는 물고기 떼.
    Fish,
    /// 수관 생태 조사(0455): 나이테 방의 새김 셋 — 그림은 옛 승강대(도르래·바구니·맞돌).
    Rings,
    /// 바람 너머 생태 조사(0464): 줄에 걸린 씨앗 여섯이 어디 것인지 다 알아냈다.
    RopeSeeds,
    /// 다시 걷기(0465): 지나온 네 곳에 사람들이 낸 새 길을 다 걸어 보았다.
    Rewalk,
    /// 바람 너머 주민의 부탁(0470): 여행자 셋의 짐을 줄에서 찾아 돌려줬다.
    Packs,
}

impl Spot {
    /// 이 자리의 이웃(0307 R44): 이웃 줄은 그 이웃의 모습을 아이콘으로, 자세히 칸은 초상화로 그린다.
    /// 그림·초상화는 `Who`가 안다(`render::draw_neighbor_body`·`art::Portrait::of`) — 자리마다 따로 고르지 않는다.
    pub fn who(self) -> Option<crate::world::Who> {
        use crate::world::Who;
        match self {
            Spot::Stall => Some(Who::Popo),
            Spot::Bori => Some(Who::Bori),
            Spot::Momo => Some(Who::Momo),
            Spot::Doto => Some(Who::Doto),
            Spot::Kongi => Some(Who::Kongi),
            Spot::Clover => Some(Who::Clover),
            Spot::Halmae => Some(Who::Halmae),
            _ => None,
        }
    }
}

pub struct Note {
    pub spot: Spot,
    pub title: Tr,
    pub body: Tr,
    /// 보이는 조건. `None`은 처음부터.
    pub gate: Option<fn(&Profile) -> bool>,
}

impl Note {
    pub fn open(&self, p: &Profile) -> bool {
        self.gate.is_none_or(|g| g(p))
    }
}

fn halmae(p: &Profile) -> bool {
    p.flag(key::HALF_ENDING) || p.flag(key::TRUE_ENDING)
}

pub const NOTES: [Note; 30] = [
    Note {
        spot: Spot::Tree,
        title: |s| s.vn_tree,
        body: |s| s.vn_tree_d,
        gate: None,
    },
    Note {
        spot: Spot::Fire,
        title: |s| s.vn_fire,
        body: |s| s.vn_fire_d,
        gate: None,
    },
    Note {
        spot: Spot::Gate,
        title: |s| s.vn_gate,
        body: |s| s.vn_gate_d,
        gate: None,
    },
    // 물웅덩이 줄은 뺐다(사장 2026-11-27 — 바닥의 웅덩이 그림은 그대로). 무무를 풀어 주면(0275 P5) 샘 줄이 생긴다.
    Note {
        spot: Spot::Spring,
        title: |s| s.vn_spring,
        body: |s| s.vn_spring_d,
        gate: Some(|p| p.flag(key::MUMU_FREED)),
    },
    Note {
        spot: Spot::Stall,
        title: |s| s.popo_name,
        body: |s| s.vn_popo_d,
        gate: None,
    },
    // 모모를 기다리는 빈 자리: 모모가 돌아오면 그 자리는 모모의 줄이 된다.
    Note {
        spot: Spot::Seat,
        title: |s| s.vn_seat,
        body: |s| s.vn_seat_d,
        gate: Some(|p| !p.flag(key::MOMO_BACK)),
    },
    Note {
        spot: Spot::Bori,
        title: |s| s.bori_name,
        body: |s| s.vn_bori_d,
        gate: Some(|p| p.flag(key::BORI_BACK)),
    },
    Note {
        spot: Spot::Momo,
        title: |s| s.name_momo,
        body: |s| s.vn_momo_d,
        gate: Some(|p| p.flag(key::MOMO_BACK)),
    },
    Note {
        spot: Spot::Doto,
        title: |s| s.name_doto,
        body: |s| s.vn_doto_d,
        gate: Some(|p| p.flag(key::DOTO_MEMORY)),
    },
    Note {
        spot: Spot::Kongi,
        title: |s| s.name_kongi,
        body: |s| s.vn_kongi_d,
        gate: Some(|p| p.flag(key::KONGI_BACK)),
    },
    Note {
        spot: Spot::Clover,
        title: |s| s.name_clover,
        body: |s| s.vn_clover_d,
        gate: Some(|p| p.flag(key::CLOVER_BACK)),
    },
    Note {
        spot: Spot::Halmae,
        title: |s| s.name_halmae,
        body: |s| s.vn_halmae_d,
        gate: Some(halmae),
    },
    Note {
        spot: Spot::Loop,
        title: |s| s.vn_loop,
        body: |s| s.vn_loop_d,
        gate: Some(halmae),
    },
    // 들어준 부탁의 흔적(0273 B): 돌려준 뒤에만.
    Note {
        spot: Spot::Trace(0),
        title: |s| s.vn_tr_popo,
        body: |s| s.vn_tr_popo_d,
        gate: Some(|p| crate::quests::done(p, 0)),
    },
    Note {
        spot: Spot::Trace(1),
        title: |s| s.vn_tr_bori,
        body: |s| s.vn_tr_bori_d,
        gate: Some(|p| crate::quests::done(p, 1)),
    },
    Note {
        spot: Spot::Trace(2),
        title: |s| s.vn_tr_momo,
        body: |s| s.vn_tr_momo_d,
        gate: Some(|p| crate::quests::done(p, 2)),
    },
    Note {
        spot: Spot::Trace(3),
        title: |s| s.vn_tr_doto,
        body: |s| s.vn_tr_doto_d,
        gate: Some(|p| crate::quests::done(p, 3)),
    },
    Note {
        spot: Spot::Trace(4),
        title: |s| s.vn_tr_susu,
        body: |s| s.vn_tr_susu_d,
        gate: Some(|p| crate::quests::done(p, 4)),
    },
    Note {
        spot: Spot::Trace(5),
        title: |s| s.vn_tr_kongi,
        body: |s| s.vn_tr_kongi_d,
        gate: Some(|p| crate::quests::done(p, 5)),
    },
    Note {
        spot: Spot::Trace(6),
        title: |s| s.vn_tr_clover,
        body: |s| s.vn_tr_clover_d,
        gate: Some(|p| crate::quests::done(p, 6)),
    },
    // 이웃 등불(0304): 등불을 건네 곁에 걸린 이웃이 하나라도 있으면(첫 등불부터 걸린다, 사장 2026-11-30).
    Note {
        spot: Spot::Lamps,
        title: |s| s.vn_lamps,
        body: |s| s.vn_lamps_d,
        gate: Some(|p| (0..crate::lanterns::ALL.len()).any(|i| crate::lanterns::level(p, i) >= 1)),
    },
    // 2장 고르는 일(0354): 포포가 씨를 받아 온 언덕 꽃 · 모모 자리 곁의 방울.
    Note {
        spot: Spot::Bloom,
        title: |s| s.vn_bloom,
        body: |s| s.vn_bloom_d,
        gate: Some(crate::errands::blooms_read),
    },
    Note {
        spot: Spot::Chime,
        title: |s| s.vn_chime,
        body: |s| s.vn_chime_d,
        gate: Some(|p| crate::errands::charm_stage(p) == 3),
    },
    // 잊힌 정원의 고르는 일(0427): 토리가 세지 않고 둔 싹.
    Note {
        spot: Spot::LostSeed,
        title: |s| s.vn_lost_seed,
        body: |s| s.vn_lost_seed_d,
        gate: Some(|p| crate::errands::lost_stage(p) == 3),
    },
    // 잊힌 정원의 생태 조사(0428): 일곱 다 제자리에.
    Note {
        spot: Spot::Survey,
        title: |s| s.vn_survey,
        body: |s| s.vn_survey_d,
        gate: Some(|p| crate::errands::survey_bits(p) == crate::errands::SURVEY_ALL),
    },
    // 물가 숲 생태 조사(0449): 물고기 떼를 따라 닿은 숨은 못.
    Note {
        spot: Spot::Fish,
        title: |s| s.vn_fish,
        body: |s| s.vn_fish_d,
        gate: Some(|p| crate::errands::fish_stage(p) == 2),
    },
    // 수관 생태 조사(0455): 나이테 방의 새김 셋을 다 드러냈다.
    Note {
        spot: Spot::Rings,
        title: |s| s.vn_rings,
        body: |s| s.vn_rings_d,
        gate: Some(|p| crate::errands::rings_bits(p) == crate::errands::RINGS_ALL),
    },
    // 바람 너머 생태 조사(0464): 줄에 걸린 씨앗 여섯이 어디 것인지 다 알아냈다.
    Note {
        spot: Spot::RopeSeeds,
        title: |s| s.vn_seeds,
        body: |s| s.vn_seeds_d,
        gate: Some(|p| crate::errands::seeds_bits(p) == crate::errands::SEEDS_ALL),
    },
    // 다시 걷기(0465): 다녀온 뒤에 난 새 길 넷.
    Note {
        spot: Spot::Rewalk,
        title: |s| s.vn_rewalk,
        body: |s| s.vn_rewalk_d,
        gate: Some(|p| crate::errands::rewalk_bits(p) == crate::errands::REWALK_ALL),
    },
    // 여행자 셋의 짐(0470): 셋이 가려던 곳 — 소문만 들은 세 곳.
    Note {
        spot: Spot::Packs,
        title: |s| s.vn_packs,
        body: |s| s.vn_packs_d,
        gate: Some(|p| crate::errands::packs_bits(p) == crate::errands::PACKS_ALL),
    },
];

/// 지금 기록에서 보이는 수첩 줄(표 순서).
pub fn visible(p: &Profile) -> Vec<usize> {
    (0..NOTES.len()).filter(|&i| NOTES[i].open(p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbors_and_halmae_wait_for_their_flags() {
        let mut p = Profile::default();
        let spots =
            |p: &Profile| -> Vec<Spot> { visible(p).iter().map(|&i| NOTES[i].spot).collect() };
        let first = spots(&p);
        assert!(first.contains(&Spot::Tree) && first.contains(&Spot::Seat));
        for hidden in [Spot::Bori, Spot::Momo, Spot::Halmae, Spot::Loop] {
            assert!(!first.contains(&hidden), "{hidden:?}는 처음엔 안 보인다");
        }
        p.set(key::MOMO_BACK);
        let s = spots(&p);
        assert!(
            s.contains(&Spot::Momo) && !s.contains(&Spot::Seat),
            "모모가 오면 빈 자리 대신 모모"
        );
        p.set(key::HALF_ENDING);
        let s = spots(&p);
        assert!(s.contains(&Spot::Halmae) && s.contains(&Spot::Loop));
        assert!(!s.contains(&Spot::Lamps), "등불은 걸린 뒤에");
        p.set_count(crate::lanterns::ALL[0].key, 1);
        assert!(spots(&p).contains(&Spot::Lamps), "첫 등불부터 곁에 걸린다");
    }
}
