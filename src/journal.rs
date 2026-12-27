//! 저널(docs/decisions/0048): 런을 넘어 남는 목표 목록과 보상(Hades 「작은 예언 목록」).
//!
//! 평소 하는 일(처치·패링·상자·이웃 만나기·이야기)이 목표가 되고, 다 하면 저널에서 "받기"로 보상을 받는다.
//! 앞 목표를 이루면 다음 목표가 보인다(`after`). 진행은 모두 기록(profile)에서 계산한다 — 저널 자체는 받았는지만 적는다.
//! 보상은 쓰는 재화(반딧불·마을 씨앗)와 힘이 아닌 것(저널 전용 꾸미기), 옆으로 넓히는 장신구·무기다(0040).
//! 털빛(0048)은 0272에서 뺐다 — 그 목표 셋은 같은 단계 목표와 맞춘 재화로, 이미 받은 기록에는 `migrate`가 한 번 돌려준다.

use crate::i18n::Tr;
use crate::profile::{key, Profile};

/// 런 통계를 기록에 쌓는 키(앱이 월드의 수를 차이만큼 더한다). 이름은 바꾸지 않는다(0041).
pub mod stat {
    pub const KILLS: &str = "stat.kills";
    pub const EMERGE_KILLS: &str = "stat.emerge_kills";
    pub const PARRIES: &str = "stat.parries";
    pub const DRILLS: &str = "stat.drills";
    pub const SLAMS: &str = "stat.drill_slams";
    pub const FINISHERS: &str = "stat.finishers";
    pub const EATEN: &str = "stat.eaten";
    pub const CHESTS: &str = "stat.chests";
    pub const SPRINGS: &str = "stat.springs";
    /// 마을로 보낸 반딧불 누적(쓴 것과 무관).
    pub const LIGHT: &str = "stat.light";
    // "stat.daily_clears"(오늘의 굴, 0044)는 0272에서 뺐다. 기록에 남은 수는 그대로 두고 키는 다시 쓰지 않는다.
    /// 부순 것(0175, 저널 0272).
    pub const BROKEN: &str = "stat.broken";
    /// 모모의 날려 보내기가 다른 적에 부딪힌 수(0267, 저널 0272).
    pub const BOWLS: &str = "stat.bowls";
    /// 강공격 명중(0168·0173).
    pub const HEAVY: &str = "stat.heavy_hits";
    /// 2장 함께 치기(S11 T3, 저널 0353).
    pub const TOGETHER: &str = "stat.together";
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    Story,
    Fight,
    Explore,
    Neighbors,
    Village,
    /// 2장 들판(0353, S7b G5): 지역마다 서넛 — 한 일을 적는다.
    Wild,
}

impl Cat {
    /// 저널 목록의 갈래 띠 색(0173). 갈래 이름은 자세히 칸에 글로도 나온다(색만으로 가르지 않는다).
    pub fn color(self) -> macroquad::prelude::Color {
        use macroquad::prelude::Color;
        match self {
            Cat::Story => Color::new(0.90, 0.71, 0.47, 1.0),
            Cat::Fight => Color::new(0.85, 0.45, 0.40, 1.0),
            Cat::Explore => Color::new(0.55, 0.75, 0.45, 1.0),
            Cat::Neighbors => Color::new(0.50, 0.70, 0.85, 1.0),
            Cat::Village => Color::new(0.85, 0.55, 0.75, 1.0),
            Cat::Wild => Color::new(0.93, 0.84, 0.42, 1.0),
        }
    }

    pub fn name(self) -> Tr {
        match self {
            Cat::Story => |s| s.cat_story,
            Cat::Fight => |s| s.cat_fight,
            Cat::Explore => |s| s.cat_explore,
            Cat::Neighbors => |s| s.cat_neighbors,
            Cat::Village => |s| s.cat_village,
            Cat::Wild => |s| s.cat_wild,
        }
    }
}

/// 무엇을 세나.
#[derive(Clone, Copy, Debug)]
pub enum Metric {
    Count(&'static str),
    Flag(&'static str),
    /// 도감에서 만난 이웃 수.
    Mobs,
    /// 가게에서 산 꾸미기 수.
    Bought,
    /// 깨운 재주 수.
    Talents,
    /// 깃발 여럿 중 선 것 수(0273 C: 실에 감겼던 이웃 다섯이 다 돌아옴).
    Flags(&'static [&'static str]),
    /// 2장 사건(`ventures` 아이디)이 끝났다(0369 — 하는 중을 반으로 세지 않게).
    Done(&'static str),
    /// 기록 한 칸에 비트로 쌓는 조각 중 모은 것 수(0477: 새김·풀·씨앗·짐·새 길).
    Bits(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reward {
    Light(u32),
    Seeds(u32),
    /// village::DECOR_ALL 번호(저널 전용은 6~8).
    Decor(usize),
    /// equipment::CHARMS 번호(저널로 여는 것은 `Charm::journal`).
    Charm(usize),
    /// equipment::WEAPONS 번호(0246): 그 무기의 기록 깃발을 세운다 — 그 캐릭터의 런마다 가방에.
    Weapon(usize),
    /// tales::ALL 번호(0273 C): 이웃의 옛이야기 한 장. 힘이 아닌 보상, 앨범에서 다시 본다.
    Tale(usize),
}

pub struct Goal {
    /// 기록 키 `journal.<id>`(받았다). 바꾸지 않는다.
    pub id: &'static str,
    pub cat: Cat,
    pub title: Tr,
    pub desc: Tr,
    pub metric: Metric,
    pub goal: u32,
    /// 이 목표를 이뤄야 보인다.
    pub after: Option<&'static str>,
    pub reward: Reward,
}

use Metric::*;
use Reward::*;

macro_rules! goal {
    ($id:literal, $cat:ident, $t:ident, $d:ident, $m:expr, $n:expr, $after:expr, $r:expr) => {
        Goal {
            id: $id,
            cat: Cat::$cat,
            title: |s| s.$t,
            desc: |s| s.$d,
            metric: $m,
            goal: $n,
            after: $after,
            reward: $r,
        }
    };
}

pub const GOALS: &[Goal] = &[
    // 이야기
    goal!(
        "tutorial",
        Story,
        jg_tutorial,
        jg_tutorial_d,
        Flag(key::TUTORIAL),
        1,
        None,
        Light(20)
    ),
    goal!(
        "bori",
        Story,
        jg_bori,
        jg_bori_d,
        Flag(key::BORI_BACK),
        1,
        None,
        Charm(5)
    ),
    goal!(
        "camp",
        Story,
        jg_camp,
        jg_camp_d,
        Count(key::DEEPEST),
        1,
        None,
        Light(20)
    ),
    goal!(
        "deeper",
        Story,
        jg_deeper,
        jg_deeper_d,
        Count(key::DEEPEST),
        2,
        Some("camp"),
        Light(30)
    ),
    goal!(
        "deepest",
        Story,
        jg_deepest,
        jg_deepest_d,
        Flag(key::HALF_ENDING),
        1,
        Some("deeper"),
        Charm(6)
    ),
    goal!(
        "momo1",
        Story,
        jg_momo1,
        jg_momo1_d,
        Count(key::MOMO_WINS),
        1,
        Some("camp"),
        Light(30)
    ),
    goal!(
        "momo3",
        Story,
        jg_momo3,
        jg_momo3_d,
        Flag(key::MOMO_BACK),
        1,
        Some("momo1"),
        Charm(7)
    ),
    // 수수(0053): 첫 쉼터에서 새싹 발톱을 받는다.
    goal!(
        "susu",
        Story,
        jg_susu,
        jg_susu_d,
        Flag(key::SPROUT),
        1,
        Some("camp"),
        Light(20)
    ),
    // 콩이(0054): 셋째 길 끝 문지기.
    goal!(
        "kongi",
        Story,
        jg_kongi,
        jg_kongi_d,
        Flag(key::KONGI_BACK),
        1,
        Some("deeper"),
        Light(40)
    ),
    // 토끼풀 가족(0165): 굴토끼 옛 굴 끝에서 깨운다. 보상은 흰 실 매듭.
    goal!(
        "clover",
        Story,
        jg_clover,
        jg_clover_d,
        Flag(key::CLOVER_BACK),
        1,
        Some("momo3"),
        Charm(crate::equipment::SILK_KNOT)
    ),
    // 실에 감겼던 이웃 다섯(보리·모모·도토·콩이·토끼풀)이 다 돌아옴(0273 C). 보상은 토끼풀의 옛이야기.
    goal!(
        "all_back",
        Story,
        jg_all_back,
        jg_all_back_d,
        Flags(&[
            key::BORI_BACK,
            key::MOMO_BACK,
            key::DOTO_MEMORY,
            key::KONGI_BACK,
            key::CLOVER_BACK
        ]),
        5,
        Some("clover"),
        Tale(crate::tales::CLOVER)
    ),
    // 옆 굴(0275 P7): 엔딩 뒤 셋째 길 끝에서 물길 굴로 → 그 끝의 주인 무무를 풀어 준다. "가장 깊은 곳"을 받은 뒤에야 보인다
    // (엔딩 전 스포일러를 막는다).
    goal!(
        "side",
        Story,
        jg_side,
        jg_side_d,
        Flag(key::SIDE_PATH),
        1,
        Some("deepest"),
        Light(40)
    ),
    goal!(
        "mumu",
        Story,
        jg_mumu,
        jg_mumu_d,
        Flag(key::MUMU_FREED),
        1,
        Some("side"),
        Light(60)
    ),
    // 모모와 가장 깊은 곳(0056): 모모를 골라 끝까지. 보상은 들꽃 화관(0142, 그 전에는 반딧불 40).
    goal!(
        "momo_deep",
        Story,
        jg_momo_deep,
        jg_momo_deep_d,
        Flag(key::MOMO_DEEP),
        1,
        Some("momo3"),
        Charm(crate::equipment::CROWN)
    ),
    // 실의 꿈(0055): 꿈에서 넷을 다 이기기 → 이어서 꾸기.
    goal!(
        "dream",
        Village,
        jg_dream,
        jg_dream_d,
        Count(crate::dream::KEY_WINS),
        4,
        Some("deepest"),
        Light(60)
    ),
    goal!(
        "dream_all",
        Village,
        jg_dream2,
        jg_dream2_d,
        Count("dream.all"),
        1,
        Some("dream"),
        Seeds(30)
    ),
    // 도토와 참 엔딩(0052): 도토가 생기면서 넣었다(닿을 수 없는 목표는 넣지 않는다, 0048).
    goal!(
        "doto",
        Story,
        jg_doto,
        jg_doto_d,
        Flag(key::DOTO_MEMORY),
        1,
        Some("deeper"),
        Light(40)
    ),
    // 도토와 가장 깊은 곳(0195): 도토를 골라 끝까지. 보상은 단풍잎 목도리.
    goal!(
        "doto_deep",
        Story,
        jg_doto_deep,
        jg_doto_deep_d,
        Flag(key::DOTO_DEEP),
        1,
        Some("doto"),
        Charm(crate::equipment::MAPLE_SCARF)
    ),
    // 모모·도토로 가장 깊은 곳에 두 번(0246): 그 캐릭터의 셋째 무기. 기록 키는 `clears.<캐릭터>`(profile::key::clears).
    goal!(
        "momo2",
        Story,
        jg_momo2,
        jg_momo2_d,
        Count("clears.Momo"),
        2,
        Some("momo_deep"),
        Weapon(crate::equipment::PETAL)
    ),
    goal!(
        "doto2",
        Story,
        jg_doto2,
        jg_doto2_d,
        Count("clears.Doto"),
        2,
        Some("doto_deep"),
        Weapon(crate::equipment::CHESTNUT)
    ),
    // 콩이와 가장 깊은 곳(0372): 콩이를 골라 끝까지 — 문지기가 처음으로 문 너머 끝까지 간다.
    goal!(
        "kongi_deep",
        Story,
        jg_kongi_deep,
        jg_kongi_deep_d,
        Flag(key::KONGI_DEEP),
        1,
        Some("kongi"),
        Charm(crate::equipment::BEAN_POD)
    ),
    goal!(
        "kongi2",
        Story,
        jg_kongi2,
        jg_kongi2_d,
        Count("clears.Kongi"),
        2,
        Some("kongi_deep"),
        Weapon(crate::equipment::CAP)
    ),
    // 실의 기억(0273 A): 여섯 조각을 다 봄. 보상은 C의 이야기 조각으로 바꿀 자리 — 지금은 같은 단계 이야기 목표의 씨앗.
    goal!(
        "memory",
        Story,
        jg_memory,
        jg_memory_d,
        Flag(key::MEMORY_LAST),
        1,
        Some("deepest"),
        Tale(crate::tales::KONGI)
    ),
    goal!(
        "true_end",
        Story,
        jg_true,
        jg_true_d,
        Flag(key::TRUE_ENDING),
        1,
        Some("doto"),
        Seeds(20)
    ),
    // 싸움
    goal!(
        "kills",
        Fight,
        jg_kills,
        jg_kills_d,
        Count(stat::KILLS),
        30,
        None,
        Light(20)
    ),
    goal!(
        "kills2",
        Fight,
        jg_kills2,
        jg_kills2_d,
        Count(stat::KILLS),
        200,
        Some("kills"),
        Light(60)
    ),
    goal!(
        "ambush",
        Fight,
        jg_ambush,
        jg_ambush_d,
        Count(stat::EMERGE_KILLS),
        10,
        None,
        Light(30)
    ),
    goal!(
        "ambush2",
        Fight,
        jg_ambush2,
        jg_ambush2_d,
        Count(stat::EMERGE_KILLS),
        50,
        Some("ambush"),
        Light(60)
    ),
    goal!(
        "parry",
        Fight,
        jg_parry,
        jg_parry_d,
        Count(stat::PARRIES),
        10,
        None,
        Light(30)
    ),
    goal!(
        "parry2",
        Fight,
        jg_parry2,
        jg_parry2_d,
        Count(stat::PARRIES),
        60,
        Some("parry"),
        // 털빛 1이었다(0272): 같은 둘째 단계 싸움 목표(kills2·ambush2)와 같은 값.
        Light(60)
    ),
    goal!(
        "drill",
        Fight,
        jg_drill,
        jg_drill_d,
        Count(stat::DRILLS),
        10,
        None,
        Light(30)
    ),
    goal!(
        "slam",
        Fight,
        jg_slam,
        jg_slam_d,
        Count(stat::SLAMS),
        10,
        Some("drill"),
        Seeds(5)
    ),
    goal!(
        "finisher",
        Fight,
        jg_finisher,
        jg_finisher_d,
        Count(stat::FINISHERS),
        100,
        None,
        Seeds(5)
    ),
    // 강공격(0161·0168·0173): 모아서 맞히는 손맛을 목표로.
    goal!(
        "heavy",
        Fight,
        jg_heavy,
        jg_heavy_d,
        Count(stat::HEAVY),
        30,
        None,
        Light(30)
    ),
    goal!(
        "heavy2",
        Fight,
        jg_heavy2,
        jg_heavy2_d,
        Count(stat::HEAVY),
        150,
        Some("heavy"),
        Seeds(10)
    ),
    // 모모의 날려 보내기(0267·0272): 모모가 돌아온 뒤에 보인다. 첫 단계 싸움 목표와 같은 값.
    goal!(
        "bowl",
        Fight,
        jg_bowl,
        jg_bowl_d,
        Count(stat::BOWLS),
        20,
        Some("momo3"),
        Light(30)
    ),
    // 탐험
    goal!(
        "chest",
        Explore,
        jg_chest,
        jg_chest_d,
        Count(stat::CHESTS),
        5,
        None,
        Seeds(5)
    ),
    goal!(
        "chest2",
        Explore,
        jg_chest2,
        jg_chest2_d,
        Count(stat::CHESTS),
        25,
        Some("chest"),
        // 털빛 2였다(0272): 둘째 단계 목표의 마을 씨앗(heavy2)과 같은 값.
        Seeds(10)
    ),
    goal!(
        "spring",
        Explore,
        jg_spring,
        jg_spring_d,
        Count(stat::SPRINGS),
        5,
        None,
        Light(20)
    ),
    goal!(
        "berry",
        Explore,
        jg_berry,
        jg_berry_d,
        Count(stat::EATEN),
        20,
        None,
        Seeds(5)
    ),
    goal!(
        "runs",
        Explore,
        jg_runs,
        jg_runs_d,
        Count(key::RUNS),
        5,
        None,
        Light(30)
    ),
    goal!(
        "falls",
        Explore,
        jg_falls,
        jg_falls_d,
        Count(key::DEATHS),
        10,
        None,
        Seeds(5)
    ),
    // "daily"(오늘의 굴)는 0272에서 뺐다. 아이디는 다시 쓰지 않는다(받은 깃발 `journal.daily`가 남아 있다).
    // 부순 것(0175·0272): 굴의 항아리·버섯·돌무더기. 늘 하는 일이라 첫 단계 탐험 목표와 같은 값.
    goal!(
        "break",
        Explore,
        jg_break,
        jg_break_d,
        Count(stat::BROKEN),
        30,
        None,
        Seeds(5)
    ),
    // 이웃
    // 이웃의 부탁(0273 B): 돌려주면 그 이웃의 옛이야기(이야기 조각, 힘이 아닌 보상).
    goal!(
        "quest_popo",
        Neighbors,
        jg_q_popo,
        jg_q_popo_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::POPO]),
        1,
        Some("tutorial"),
        Tale(crate::tales::POPO)
    ),
    goal!(
        "quest_bori",
        Neighbors,
        jg_q_bori,
        jg_q_bori_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::BORI]),
        1,
        Some("bori"),
        Tale(crate::tales::BORI)
    ),
    goal!(
        "quest_momo",
        Neighbors,
        jg_q_momo,
        jg_q_momo_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::MOMO]),
        1,
        Some("momo3"),
        Tale(crate::tales::MOMO)
    ),
    goal!(
        "quest_doto",
        Neighbors,
        jg_q_doto,
        jg_q_doto_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::DOTO]),
        1,
        Some("doto"),
        Tale(crate::tales::DOTO)
    ),
    goal!(
        "quest_susu",
        Neighbors,
        jg_q_susu,
        jg_q_susu_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::SUSU]),
        1,
        Some("susu"),
        Tale(crate::tales::SUSU)
    ),
    goal!(
        "quest_kongi",
        Neighbors,
        jg_q_kongi,
        jg_q_kongi_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::KONGI]),
        1,
        Some("kongi"),
        Tale(crate::tales::KONGI_BALL)
    ),
    goal!(
        "quest_clover",
        Neighbors,
        jg_q_clover,
        jg_q_clover_d,
        Flag(crate::quests::DONE_KEYS[crate::quests::CLOVER]),
        1,
        Some("clover"),
        Tale(crate::tales::CLOVER_KITS)
    ),
    goal!(
        "mobs",
        Neighbors,
        jg_mobs,
        jg_mobs_d,
        Mobs,
        4,
        None,
        Light(20)
    ),
    goal!(
        "mobs2",
        Neighbors,
        jg_mobs2,
        jg_mobs2_d,
        Mobs,
        10,
        Some("mobs"),
        Decor(7)
    ),
    // 도감은 열다섯 종(0146·0165): 다 적으면 하나 더(0173).
    goal!(
        "mobs3",
        Neighbors,
        jg_mobs3,
        jg_mobs3_d,
        Mobs,
        crate::species::BESTIARY.len() as u32,
        Some("mobs2"),
        Light(60)
    ),
    goal!(
        "light",
        Neighbors,
        jg_light,
        jg_light_d,
        Count(stat::LIGHT),
        300,
        None,
        // 예전 보상 반딧불 병(꾸미기 6)은 지웠다(0269) → 마을 씨앗. 이미 받은 기록은 그대로(병만 그리지 않는다).
        Seeds(15)
    ),
    goal!(
        "talent",
        Neighbors,
        jg_talent,
        jg_talent_d,
        Talents,
        1,
        None,
        Light(20)
    ),
    goal!(
        "talent2",
        Neighbors,
        jg_talent2,
        jg_talent2_d,
        Talents,
        4,
        Some("talent"),
        // 털빛 3이었다(0272): 재주 한 칸(덤 칸 120~495) 값의 일부 — 다음 칸을 앞당기지 않을 만큼.
        Light(40)
    ),
    // 마을
    goal!(
        "decor",
        Village,
        jg_decor,
        jg_decor_d,
        Bought,
        3,
        None,
        Seeds(5)
    ),
    goal!(
        "decor2",
        Village,
        jg_decor2,
        jg_decor2_d,
        Bought,
        6,
        Some("decor"),
        Decor(8)
    ),
    goal!(
        "knot",
        Village,
        jg_knot,
        jg_knot_d,
        Count(KNOTS_OPEN),
        2,
        Some("deepest"),
        Light(50)
    ),
    // 2장 들판(0353, `systems.md` S7b G5 — "같은 것 N번"이 아니라 한 일을 적는다): 문 너머 하나 + 햇볕 언덕 넷
    // (처음 만난 이 · 포포가 읽은 것 · 처음 맞춘 함께 치기 · 풀린 사건). 참 엔딩 뒤에야 보인다. 보상은 재화만.
    goal!(
        "c2_open",
        Wild,
        jg_c2_open,
        jg_c2_open_d,
        Flag(key::C2_OPEN),
        1,
        Some("true_end"),
        Light(20)
    ),
    goal!(
        "c2_rami",
        Wild,
        jg_c2_rami,
        jg_c2_rami_d,
        Count(C2_TRACKS),
        1,
        Some("c2_open"),
        Light(30)
    ),
    goal!(
        "c2_seeds",
        Wild,
        jg_c2_seeds,
        jg_c2_seeds_d,
        Flags(&C2_SEEDS),
        3,
        Some("c2_rami"),
        Seeds(5)
    ),
    goal!(
        "c2_together",
        Wild,
        jg_c2_together,
        jg_c2_together_d,
        Count(stat::TOGETHER),
        1,
        Some("c2_rami"),
        Light(40)
    ),
    goal!(
        "c2_hill",
        Wild,
        jg_c2_hill,
        jg_c2_hill_d,
        Flag(crate::lore::HOME_KEY),
        1,
        Some("c2_rami"),
        Light(60)
    ),
    // 물가 숲(0369): 처음 만난 이 · 포포가 읽은 것 · 지켜 낸 밤 · 배로 다닌 못(언덕 넷과 같은 꼴 — 한 일을 적는다).
    // 지역의 끝(둑·기둥)은 그 사건을 만들 때 하나 더.
    goal!(
        "c2_miru",
        Wild,
        jg_c2_miru,
        jg_c2_miru_d,
        Count(C2_DRY),
        1,
        Some("c2_hill"),
        Light(30)
    ),
    goal!(
        "c2_creek",
        Wild,
        jg_c2_creek,
        jg_c2_creek_d,
        Flags(&C2_CREEK),
        3,
        Some("c2_miru"),
        Seeds(5)
    ),
    goal!(
        "c2_dawn",
        Wild,
        jg_c2_dawn,
        jg_c2_dawn_d,
        Done("ferry"),
        1,
        Some("c2_miru"),
        Light(60)
    ),
    goal!(
        "c2_docks",
        Wild,
        jg_c2_docks,
        jg_c2_docks_d,
        Flags(&crate::lore::DOCK_KEYS),
        5,
        Some("c2_dawn"),
        Light(40)
    ),
    // 물가 숲의 끝(0477) — 0369가 비워 둔 줄.
    goal!(
        "c2_dam",
        Wild,
        jg_c2_dam,
        jg_c2_dam_d,
        Done("pillar"),
        1,
        Some("c2_dawn"),
        Light(60)
    ),
    // 수관 마을(0477): 처음 만난 이 · 풀린 사건 · 포포가 읽은 것 · 고른 일.
    goal!(
        "c2_canopy",
        Wild,
        jg_c2_canopy,
        jg_c2_canopy_d,
        Count(C2_FALL),
        1,
        Some("c2_dam"),
        Light(30)
    ),
    goal!(
        "c2_lift",
        Wild,
        jg_c2_lift,
        jg_c2_lift_d,
        Done("lift"),
        1,
        Some("c2_canopy"),
        Light(60)
    ),
    goal!(
        "c2_rings",
        Wild,
        jg_c2_rings,
        jg_c2_rings_d,
        Bits(crate::errands::RINGS_KEY),
        3,
        Some("c2_canopy"),
        Seeds(5)
    ),
    goal!(
        "c2_kid",
        Wild,
        jg_c2_kid,
        jg_c2_kid_d,
        Count(crate::errands::KID_KEY),
        1,
        Some("c2_canopy"),
        Light(40)
    ),
    // 잊힌 정원(0477).
    goal!(
        "c2_trail",
        Wild,
        jg_c2_trail,
        jg_c2_trail_d,
        Done("trail"),
        1,
        Some("c2_lift"),
        Light(30)
    ),
    goal!(
        "c2_yards",
        Wild,
        jg_c2_yards,
        jg_c2_yards_d,
        Done("yards"),
        1,
        Some("c2_trail"),
        Light(60)
    ),
    goal!(
        "c2_oak",
        Wild,
        jg_c2_oak,
        jg_c2_oak_d,
        Done("handover"),
        1,
        Some("c2_yards"),
        Light(40)
    ),
    goal!(
        "c2_survey",
        Wild,
        jg_c2_survey,
        jg_c2_survey_d,
        Bits(crate::errands::SURVEY_KEY),
        7,
        Some("c2_oak"),
        Seeds(5)
    ),
    // 바람 너머(0477).
    goal!(
        "c2_caught",
        Wild,
        jg_c2_caught,
        jg_c2_caught_d,
        Done("caught"),
        1,
        Some("c2_oak"),
        Light(30)
    ),
    goal!(
        "c2_packs",
        Wild,
        jg_c2_packs,
        jg_c2_packs_d,
        Bits(crate::errands::PACKS_KEY),
        3,
        Some("c2_caught"),
        Light(40)
    ),
    goal!(
        "c2_ropes",
        Wild,
        jg_c2_ropes,
        jg_c2_ropes_d,
        Bits(crate::errands::SEEDS_KEY),
        6,
        Some("c2_caught"),
        Seeds(5)
    ),
    goal!(
        "c2_bridge",
        Wild,
        jg_c2_bridge,
        jg_c2_bridge_d,
        Done("bridge"),
        1,
        Some("c2_caught"),
        Light(60)
    ),
    // 맺음(E-2c, 0447 — `endings.md` 4 "다 보게 하되 강요하지 않는다"): 포포의 물음에 답했다 · 세 답을 다 해 봤다(앨범에서 다시 묻는다).
    goal!(
        "c2_home",
        Wild,
        jg_c2_home,
        jg_c2_home_d,
        Done("home"),
        1,
        Some("c2_bridge"),
        Light(80)
    ),
    goal!(
        "c2_answers",
        Wild,
        jg_c2_answers,
        jg_c2_answers_d,
        Flags(&C2_ANSWERS),
        3,
        Some("c2_home"),
        Light(40)
    ),
    // 다시 걷기(0465) — 지역 하나가 아니라 지나온 네 곳.
    goal!(
        "c2_rewalk",
        Wild,
        jg_c2_rewalk,
        jg_c2_rewalk_d,
        Bits(crate::errands::REWALK_KEY),
        4,
        Some("c2_home"),
        Light(40)
    ),
];

/// 언덕의 첫 사건(`c2.ev.tracks` — `atlas::ev_key("tracks")`와 같은 글, 시험이 본다).
const C2_TRACKS: &str = "c2.ev.tracks";
/// 언덕의 낯선 씨앗 셋(`lore::find_key(READS[SEEDS[i]].id)`와 같은 글, 시험이 본다).
const C2_SEEDS: [&str; 3] = [
    "c2.find.hill.seed.mouth",
    "c2.find.hill.seed.grass",
    "c2.find.hill.seed.edge",
];

/// 물가 숲의 첫 사건(`c2.ev.dry` — 미루를 만나면 시작, 시험이 본다).
const C2_DRY: &str = "c2.ev.dry";
/// 마른 개울의 읽을 것 셋(`lore::DRY` 차례, `find_key`와 같은 글 — 시험이 본다).
const C2_CREEK: [&str; 3] = [
    "c2.find.water.pool",
    "c2.find.water.fish",
    "c2.find.water.rock",
];

/// 수관의 첫 사건(`c2.ev.fall` — 하미를 만나면 시작, 시험이 본다).
const C2_FALL: &str = "c2.ev.fall";

/// 본 답 셋(`endings::seen_key(1..=3)`와 같은 글 — 시험이 본다).
const C2_ANSWERS: [&str; 3] = ["c2.end.seen.1", "c2.end.seen.2", "c2.end.seen.3"];

/// 실뜨기가 열린 단계(2 = 1단계로 깼다). profile::key::knots_open(Mole)와 같은 문자열.
pub const KNOTS_OPEN: &str = "knots.Mole";

pub fn key_claimed(id: &str) -> String {
    format!("journal.{id}")
}
/// 저널로 연 장신구(상자에서 나오기 시작한다).
pub fn key_charm(i: usize) -> String {
    format!("charm.{i}")
}

/// 털빛을 뺀 뒤(0272) 옛 기록을 맞춘다 — 기록을 읽을 때마다 부른다(두 번째부터는 아무 일 없음).
/// - 털빛을 주던 목표를 이미 받은 기록: 지금 그 목표의 보상을 한 번 준다(털빛 깃발 `fur.<n>`이 받았다는 표시).
/// - 오늘의 굴(0044, 0272에서 뺌)의 날짜 기록 `daily.<날짜>`는 지운다(예전에는 지난 날짜만 지웠다).
pub fn migrate(p: &mut Profile) {
    p.drop_counts(|k| k.starts_with("daily."));
    if p.flag(KEY_FUR_REFUNDED) {
        return;
    }
    for (id, n) in FUR_GOALS {
        if p.flag(&format!("fur.{n}")) && p.flag(&key_claimed(id)) {
            if let Some(g) = by_id(id) {
                grant(p, g.reward);
            }
        }
    }
    if !p.is_empty() {
        p.set(KEY_FUR_REFUNDED);
    }
}

/// 털빛을 주던 목표와 그 털빛 번호(0048 → 0272).
const FUR_GOALS: [(&str, u8); 3] = [("parry2", 1), ("chest2", 2), ("talent2", 3)];
const KEY_FUR_REFUNDED: &str = "mig.0272.fur";

impl Goal {
    pub fn progress(&self, p: &Profile) -> u32 {
        let n = match self.metric {
            Count(k) => p.count(k),
            Flag(k) => p.flag(k) as u32,
            Mobs => crate::species::BESTIARY
                .iter()
                .filter(|k| p.flag(&key::mob(**k)))
                .count() as u32,
            Bought => (0..crate::village::DECOR.len())
                .filter(|i| p.flag(&crate::village::key_decor(*i)))
                .count() as u32,
            Talents => crate::talents::all_awake_keys()
                .iter()
                .filter(|k| p.flag(k))
                .count() as u32,
            Flags(ks) => ks.iter().filter(|k| p.flag(k)).count() as u32,
            Done(id) => crate::ventures::done(p, id) as u32,
            Bits(k) => p.count(k).count_ones(),
        };
        n.min(self.goal)
    }

    pub fn done(&self, p: &Profile) -> bool {
        self.progress(p) >= self.goal
    }

    pub fn claimed(&self, p: &Profile) -> bool {
        p.flag(&key_claimed(self.id))
    }

    /// 다 했는데 아직 안 받았다.
    pub fn ready(&self, p: &Profile) -> bool {
        self.done(p) && !self.claimed(p)
    }
}

/// 아이디로 목표(업적 표 `achievements.rs`도 쓴다, 0276).
pub fn goal(id: &str) -> Option<&'static Goal> {
    by_id(id)
}

fn by_id(id: &str) -> Option<&'static Goal> {
    GOALS.iter().find(|g| g.id == id)
}

/// 이 목표가 이웃의 부탁이면 그 번호(`quests::ALL`). 목표 아이디는 `quest_<부탁 아이디>`.
pub fn quest_of(g: &Goal) -> Option<usize> {
    let id = g.id.strip_prefix("quest_")?;
    crate::quests::ALL.iter().position(|q| q.id == id)
}

/// 지금 들어 둔 부탁의 목표인가(들었고 아직 돌려주지 않았다) — 발자국에서 맨 위 가까이, 상태 글과 함께 보인다.
pub fn is_open_quest(g: &Goal, p: &Profile) -> bool {
    quest_of(g).is_some_and(|q| crate::quests::is_open(p, q))
}

/// 지금 보이는 목표(앞 목표를 이룬 것만), 표 순서.
pub fn visible(p: &Profile) -> Vec<&'static Goal> {
    let mut v: Vec<&'static Goal> = GOALS
        .iter()
        .filter(|g| g.after.and_then(by_id).is_none_or(|a| a.done(p)))
        .collect();
    // 받을 것이 맨 위, 들어 둔 부탁이 그다음, 하는 중이 가운데, 받은 것은 아래(같은 묶음 안에서는 표 순서, 0173).
    v.sort_by_key(|g| {
        if g.ready(p) {
            0
        } else if g.claimed(p) {
            3
        } else if is_open_quest(g, p) {
            1
        } else {
            2
        }
    });
    v
}

/// 받을 수 있는 목표 수(알림·표시).
pub fn ready_count(p: &Profile) -> usize {
    visible(p).iter().filter(|g| g.ready(p)).count()
}

/// 받는다: 기록에 보상을 넣고 받았다고 적는다. 받을 수 없으면 None. 저장은 부른 쪽이.
pub fn claim(p: &mut Profile, g: &Goal) -> Option<Reward> {
    if !g.ready(p) {
        return None;
    }
    p.set(&key_claimed(g.id));
    grant(p, g.reward);
    Some(g.reward)
}

/// 보상을 기록에 넣는다(받기·옛 기록 맞추기).
fn grant(p: &mut Profile, r: Reward) {
    match r {
        Light(n) => p.add(crate::talents::KEY_LIGHT, n),
        Seeds(n) => p.add(crate::village::KEY_SEEDS, n),
        Decor(i) => {
            p.set(&crate::village::key_decor(i));
        }
        Charm(i) => {
            p.set(&key_charm(i));
        }
        Weapon(w) => {
            if let Some(k) = crate::equipment::WEAPONS[w].key {
                p.set(k);
            }
        }
        Tale(i) => {
            p.set(&crate::tales::key(i));
        }
    }
}

/// 저널로 받은 장신구인가. 깃발이 없어도 그 장신구를 주는 목표를 이미 받았으면 가진 것으로 친다:
/// 목표의 보상을 나중에 장신구로 바꿔도(momo_deep, 0142) 옛 기록이 그대로 받는다.
/// 2장 주인의 것(0412)은 그 주인 사건이 끝났으면 가졌다(`equipment::OWNER_CHARMS`).
fn has_charm(p: &Profile, i: usize) -> bool {
    p.flag(&key_charm(i))
        || GOALS.iter().any(|g| g.reward == Charm(i) && g.claimed(p))
        || crate::equipment::OWNER_CHARMS
            .iter()
            .any(|&(v, c)| c == i && crate::ventures::done(p, v))
}

/// 저널로 받은 장신구(docs/decisions/0050): 받으면 바로 가방에, 그 뒤 런마다 들고 시작한다. 그 캐릭터가 낄 것만(0142).
pub fn owned_charms(p: &Profile, ch: crate::equipment::Character) -> Vec<usize> {
    use crate::equipment::CHARMS;
    (0..CHARMS.len())
        .filter(|i| CHARMS[*i].journal && CHARMS[*i].fits(ch) && has_charm(p, *i))
        .collect()
}

/// 받은 보상이 어디 있는지(저널 상태 줄).
pub fn reward_place(r: Reward) -> Tr {
    match r {
        Light(_) => |s| s.j_got_light,
        Seeds(_) => |s| s.j_got_seeds,
        Decor(_) => |s| s.j_got_decor,
        Charm(_) | Weapon(_) => |s| s.j_got_charm,
        Tale(_) => |s| s.j_got_tale,
    }
}

/// 상자·가게에서 나올 수 있는 장신구(기본 + 저널로 연 것, 그 캐릭터가 낄 것만, 0142).
pub fn charm_pool(p: &Profile, ch: crate::equipment::Character) -> Vec<usize> {
    use crate::equipment::CHARMS;
    (0..CHARMS.len())
        .filter(|i| CHARMS[*i].fits(ch) && (!CHARMS[*i].journal || has_charm(p, *i)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2장 주인의 것(0412): 그 주인 사건이 끝나야 가졌고(런마다 가방에), 그 전엔 상자·가게에도 없다. 누구나 낀다.
    #[test]
    fn owner_charms_follow_their_keeper() {
        use crate::equipment::{Character, OWNER_CHARMS};
        let mut p = Profile::default();
        for &(v, c) in &OWNER_CHARMS {
            assert!(crate::equipment::CHARMS[c].journal, "{v}: 기록으로 연다");
            for ch in [
                Character::Mole,
                Character::Momo,
                Character::Doto,
                Character::Kongi,
            ] {
                assert!(!owned_charms(&p, ch).contains(&c), "{v}");
                assert!(!charm_pool(&p, ch).contains(&c), "{v}");
            }
            let venture = crate::ventures::get(v).unwrap();
            assert!(venture.keeper, "{v}: 주인 사건");
            crate::ventures::start(&mut p, venture);
            assert!(
                !owned_charms(&p, Character::Mole).contains(&c),
                "{v}: 하는 중엔 아직"
            );
            crate::ventures::finish(&mut p, venture);
            for ch in [
                Character::Mole,
                Character::Momo,
                Character::Doto,
                Character::Kongi,
            ] {
                assert!(owned_charms(&p, ch).contains(&c), "{v}");
            }
        }
    }

    /// 들어 둔 부탁(들었고 아직 안 돌려줌)은 받을 것 바로 다음, 다른 하는 중인 목표보다 위에 온다. 부탁마다 목표가 하나씩 있다.
    #[test]
    fn the_open_quest_floats_above_other_goals_in_progress() {
        use crate::quests;
        for i in 0..quests::ALL.len() {
            let id = format!("quest_{}", quests::ALL[i].id);
            assert_eq!(by_id(&id).and_then(quest_of), Some(i), "{id}");
        }
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        assert!(visible(&p).iter().all(|g| !is_open_quest(g, &p)));
        p.set(&quests::key_of(quests::POPO, quests::ASKED));
        let v = visible(&p);
        let at = v.iter().position(|g| is_open_quest(g, &p)).unwrap();
        assert_eq!(v[at].id, "quest_popo");
        assert!(v[..at].iter().all(|g| g.ready(&p)));
        assert!(v[at + 1..].iter().all(|g| !g.ready(&p)));
        // 돌려주면 더는 "들어 둔 부탁"이 아니다(받을 것이 된다).
        p.set(&quests::key_of(quests::POPO, quests::DONE));
        assert!(visible(&p).iter().all(|g| !is_open_quest(g, &p)));
    }

    #[test]
    fn ids_are_unique_and_prerequisites_exist() {
        for (i, g) in GOALS.iter().enumerate() {
            assert!(GOALS[..i].iter().all(|h| h.id != g.id), "{}", g.id);
            if let Some(a) = g.after {
                assert!(by_id(a).is_some(), "{} → {a}", g.id);
            }
            assert!(g.goal > 0);
        }
        assert_eq!(
            key::knots_open(crate::equipment::Character::Mole),
            KNOTS_OPEN
        );
    }

    /// 이야기 조각(0273 C): 받으면 앨범 깃발이 서고, 재화(반딧불·씨앗)는 그대로다.
    #[test]
    fn tale_rewards_add_no_currency() {
        let mut p = Profile::default();
        p.set(key::HALF_ENDING);
        p.set(key::MEMORY_LAST);
        for f in ["tutorial", "camp", "deeper", "deepest"] {
            p.set(&key_claimed(f));
        }
        let g = by_id("memory").unwrap();
        let before = (
            p.count(crate::talents::KEY_LIGHT),
            p.count(crate::village::KEY_SEEDS),
        );
        assert_eq!(claim(&mut p, g), Some(Tale(crate::tales::KONGI)));
        assert!(crate::tales::owned(&p, crate::tales::KONGI));
        assert_eq!(
            (
                p.count(crate::talents::KEY_LIGHT),
                p.count(crate::village::KEY_SEEDS)
            ),
            before
        );
        let all = by_id("all_back").unwrap();
        for k in [
            key::BORI_BACK,
            key::MOMO_BACK,
            key::DOTO_MEMORY,
            key::KONGI_BACK,
        ] {
            p.set(k);
        }
        assert!(!all.done(&p), "넷이면 아직");
        p.set(key::CLOVER_BACK);
        assert!(all.done(&p));
    }

    #[test]
    fn later_goals_appear_after_earlier_ones_and_claim_once() {
        let mut p = Profile::default();
        let kills2 = by_id("kills2").unwrap();
        assert!(!visible(&p).iter().any(|g| g.id == "kills2"));
        p.add(stat::KILLS, 30);
        assert!(visible(&p).iter().any(|g| g.id == "kills2"));
        let kills = by_id("kills").unwrap();
        assert_eq!(ready_count(&p), 1);
        let light = p.count(crate::talents::KEY_LIGHT);
        assert_eq!(claim(&mut p, kills), Some(Light(20)));
        assert_eq!(p.count(crate::talents::KEY_LIGHT), light + 20);
        assert_eq!(claim(&mut p, kills), None, "두 번 받지 않는다");
        assert_eq!(kills2.progress(&p), 30);
        assert_eq!(ready_count(&p), 0);
    }

    /// 2장 들판 묶음(0353): 참 엔딩 전엔 안 보이고, 키 글은 기록이 쓰는 글과 같다.
    #[test]
    fn wild_goals_follow_the_chapter_two_records() {
        use crate::lore::{find_key, READS, SEEDS};
        assert_eq!(C2_TRACKS, crate::atlas::ev_key("tracks"));
        for (i, k) in SEEDS.iter().enumerate() {
            assert_eq!(C2_SEEDS[i], find_key(READS[*k].id));
        }
        let seen = |p: &Profile, id: &str| visible(p).iter().any(|g| g.id == id);
        let mut p = Profile::default();
        assert!(!seen(&p, "c2_open"), "참 엔딩 전엔 2장이 없다");
        p.set(key::TRUE_ENDING);
        assert!(seen(&p, "c2_open") && !seen(&p, "c2_rami"));
        p.set(key::C2_OPEN);
        assert!(seen(&p, "c2_rami") && !seen(&p, "c2_hill"));
        crate::ventures::start(&mut p, crate::ventures::get("tracks").unwrap());
        assert!(by_id("c2_rami").unwrap().done(&p));
        for g in ["c2_seeds", "c2_together", "c2_hill"] {
            assert!(seen(&p, g) && !by_id(g).unwrap().done(&p));
        }
        p.add(stat::TOGETHER, 1);
        p.set(crate::lore::HOME_KEY);
        assert!(by_id("c2_together").unwrap().done(&p) && by_id("c2_hill").unwrap().done(&p));
        // 물가 숲(0369): 언덕이 끝나야 보이고, 나루의 밤이 끝나야 다섯 말뚝이 보인다.
        assert_eq!(C2_DRY, crate::atlas::ev_key("dry"));
        for (i, k) in C2_ANSWERS.iter().enumerate() {
            assert_eq!(*k, crate::endings::seen_key(i as u8 + 1));
        }
        for (i, k) in crate::lore::DRY.iter().enumerate() {
            assert_eq!(C2_CREEK[i], find_key(READS[*k].id));
        }
        assert!(seen(&p, "c2_miru") && !by_id("c2_miru").unwrap().done(&p));
        assert!(!seen(&p, "c2_creek") && !seen(&p, "c2_docks"));
        crate::ventures::start(&mut p, crate::ventures::get("dry").unwrap());
        assert!(by_id("c2_miru").unwrap().done(&p));
        assert!(seen(&p, "c2_creek") && seen(&p, "c2_dawn") && !seen(&p, "c2_docks"));
        crate::ventures::start(&mut p, crate::ventures::get("ferry").unwrap());
        assert_eq!(
            by_id("c2_dawn").unwrap().progress(&p),
            0,
            "하는 중은 반으로 세지 않는다"
        );
        crate::ventures::finish(&mut p, crate::ventures::get("ferry").unwrap());
        assert!(by_id("c2_dawn").unwrap().done(&p) && seen(&p, "c2_docks"));
        for k in crate::lore::DOCK_KEYS {
            p.set(k);
        }
        assert!(by_id("c2_docks").unwrap().done(&p));
        // 수관·정원·바람 너머(0477): 앞 지역의 끝이 다음 지역을 연다 — 앞질러 이름을 말하지 않는다.
        assert_eq!(C2_FALL, crate::atlas::ev_key("fall"));
        assert!(!seen(&p, "c2_canopy") && !seen(&p, "c2_home"));
        let end = |p: &mut Profile, id: &str| {
            crate::ventures::finish(p, crate::ventures::get(id).unwrap());
        };
        for (ev, shut, open) in [
            ("pillar", "c2_lift", "c2_canopy"),
            ("fall", "c2_trail", "c2_lift"),
            ("lift", "c2_yards", "c2_trail"),
            ("trail", "c2_oak", "c2_yards"),
            ("yards", "c2_caught", "c2_oak"),
            ("handover", "c2_bridge", "c2_caught"),
            ("caught", "c2_home", "c2_bridge"),
            ("bridge", "c2_answers", "c2_home"),
            ("home", "c2_answers", "c2_answers"),
        ] {
            assert!(!seen(&p, shut), "{shut}는 {ev} 전엔 안 보인다");
            end(&mut p, ev);
            assert!(seen(&p, open), "{open}는 {ev} 뒤에 보인다");
        }
    }

    /// 비트로 쌓는 조각(0477): 다 모았을 때 딱 목표 수 — 표의 수와 기록의 `*_ALL`이 어긋나지 않게.
    #[test]
    fn bit_goals_match_their_records() {
        use crate::errands as e;
        for (id, k, all) in [
            ("c2_rings", e::RINGS_KEY, e::RINGS_ALL as u32),
            ("c2_survey", e::SURVEY_KEY, e::SURVEY_ALL as u32),
            ("c2_packs", e::PACKS_KEY, e::PACKS_ALL as u32),
            ("c2_ropes", e::SEEDS_KEY, e::SEEDS_ALL as u32),
            ("c2_rewalk", e::REWALK_KEY, e::REWALK_ALL as u32),
        ] {
            let g = by_id(id).unwrap();
            let mut p = Profile::default();
            assert_eq!(g.goal, all.count_ones(), "{id}");
            p.set_count(k, all & !1);
            assert!(!g.done(&p) && g.progress(&p) == g.goal - 1);
            p.set_count(k, all);
            assert!(g.done(&p));
        }
    }

    /// 옆 굴 목표(0275 P7)는 엔딩 전에는 보이지 않는다 — 스포일러.
    #[test]
    fn side_path_goals_hide_until_the_ending() {
        let mut p = Profile::default();
        let seen = |p: &Profile, id: &str| visible(p).iter().any(|g| g.id == id);
        assert!(!seen(&p, "side") && !seen(&p, "mumu"));
        p.set(key::HALF_ENDING);
        assert!(seen(&p, "side") && !seen(&p, "mumu"));
        p.set(key::SIDE_PATH);
        assert!(seen(&p, "mumu"));
        p.set(key::MUMU_FREED);
        assert!(by_id("mumu").unwrap().done(&p));
    }

    #[test]
    fn rewards_unlock_charm_and_decor() {
        let mut p = Profile::default();
        p.add(stat::CHESTS, 25);
        claim(&mut p, by_id("chest").unwrap());
        assert_eq!(claim(&mut p, by_id("chest2").unwrap()), Some(Seeds(10)));
        let mole = crate::equipment::Character::Mole;
        assert!(!charm_pool(&p, mole).contains(&5));
        p.set(key::BORI_BACK);
        assert!(owned_charms(&p, mole).is_empty());
        claim(&mut p, by_id("bori").unwrap());
        assert!(charm_pool(&p, mole).contains(&5));
        assert_eq!(
            owned_charms(&p, mole),
            vec![5],
            "받은 장신구는 들고 시작한다"
        );
        // "빛을 돌려주기"는 이제 마을 씨앗(0269: 반딧불 병을 지웠다). 어떤 목표도 지운 꾸미기 6을 주지 않는다.
        p.add(stat::LIGHT, 300);
        let seeds = p.count(crate::village::KEY_SEEDS);
        assert_eq!(claim(&mut p, by_id("light").unwrap()), Some(Seeds(15)));
        assert_eq!(p.count(crate::village::KEY_SEEDS), seeds + 15);
        assert!(!GOALS.iter().any(|g| matches!(g.reward, Decor(6))));
    }

    /// 털빛을 뺀 뒤(0272): 털빛 목표를 이미 받은 기록은 새 보상을 한 번만 받고, 오늘의 굴 날짜 기록은 지운다.
    #[test]
    fn migrate_refunds_claimed_fur_goals_once() {
        let mut p = Profile::default();
        p.set(&key_claimed("parry2"));
        p.set("fur.1");
        p.set(&key_claimed("chest2"));
        p.set("fur.2");
        p.set_count("fur", 2);
        p.add("daily.20261027", 3);
        let (light, seeds) = (
            p.count(crate::talents::KEY_LIGHT),
            p.count(crate::village::KEY_SEEDS),
        );
        migrate(&mut p);
        migrate(&mut p);
        assert_eq!(
            p.count(crate::talents::KEY_LIGHT),
            light + 60,
            "받아치기 60번의 새 보상, 한 번"
        );
        assert_eq!(
            p.count(crate::village::KEY_SEEDS),
            seeds + 10,
            "상자 25개의 새 보상, 한 번"
        );
        assert_eq!(p.count("daily.20261027"), 0);
        // 받지 않은 목표는 그대로 받을 수 있다(재주 4칸 = 반딧불 40).
        assert!(!by_id("talent2").unwrap().claimed(&p));
        assert!(
            !GOALS.iter().any(|g| g.id == "daily"),
            "오늘의 굴 목표는 뺐다"
        );
    }

    /// 모모 장신구(0142): 모모 런에서만 상자·가게에 나오고, 화관은 momo_deep을 받으면(옛 기록이 반딧불로 받았어도) 들고 시작한다.
    #[test]
    fn momo_charms_only_in_momo_runs() {
        use crate::equipment::{Character, CHARMS, CROWN};
        let mut p = Profile::default();
        let momo_only: Vec<usize> = (0..CHARMS.len())
            .filter(|i| CHARMS[*i].only == Some(Character::Momo))
            .collect();
        assert_eq!(momo_only.len(), 6, "셋 + 0246의 셋");
        for i in &momo_only {
            assert!(!charm_pool(&p, Character::Mole).contains(i));
        }
        let pool = charm_pool(&p, Character::Momo);
        assert!(pool.contains(&8) && pool.contains(&9) && !pool.contains(&CROWN));
        // 옛 기록: momo_deep을 받은 깃발만 있다(그때 보상은 반딧불).
        p.set(&key_claimed("momo_deep"));
        assert_eq!(owned_charms(&p, Character::Momo), vec![CROWN]);
        assert!(owned_charms(&p, Character::Mole).is_empty());
    }

    /// 도토 장신구(0195): 도토 런에서만, 목도리는 doto_deep을 받으면 들고 시작한다.
    #[test]
    fn doto_charms_only_in_doto_runs() {
        use crate::equipment::{Character, CHARMS, MAPLE_SCARF};
        let mut p = Profile::default();
        let doto_only: Vec<usize> = (0..CHARMS.len())
            .filter(|i| CHARMS[*i].only == Some(Character::Doto))
            .collect();
        assert_eq!(doto_only.len(), 6, "셋 + 0246의 셋");
        for ch in [Character::Mole, Character::Momo] {
            assert!(doto_only.iter().all(|i| !charm_pool(&p, ch).contains(i)));
        }
        let pool = charm_pool(&p, Character::Doto);
        assert!(pool.contains(&12) && pool.contains(&13) && !pool.contains(&MAPLE_SCARF));
        assert!(!pool.contains(&8), "모모 것은 도토 런에 없다");
        p.set(key::DOTO_MEMORY);
        p.set(key::DOTO_DEEP);
        claim(&mut p, by_id("doto").unwrap());
        claim(&mut p, by_id("doto_deep").unwrap());
        assert_eq!(owned_charms(&p, Character::Doto), vec![MAPLE_SCARF]);
        assert!(charm_pool(&p, Character::Doto).contains(&MAPLE_SCARF));
        assert!(owned_charms(&p, Character::Mole).is_empty());
    }

    /// 콩이 장신구 셋(0372): 콩이 런에서만, 콩깍지는 "문 너머로"(kongi_deep)를 받아야 상자·가게에 나온다.
    #[test]
    fn kongi_charms_only_in_kongi_runs() {
        use crate::equipment::{Character, BEAN_POD, CHARMS};
        let mut p = Profile::default();
        let kongi_only: Vec<usize> = (0..CHARMS.len())
            .filter(|i| CHARMS[*i].only == Some(Character::Kongi))
            .collect();
        assert_eq!(kongi_only, vec![BEAN_POD, BEAN_POD + 1, BEAN_POD + 2]);
        for ch in [Character::Mole, Character::Momo, Character::Doto] {
            assert!(kongi_only.iter().all(|i| !charm_pool(&p, ch).contains(i)));
        }
        let pool = charm_pool(&p, Character::Kongi);
        assert!(pool.contains(&(BEAN_POD + 1)) && pool.contains(&(BEAN_POD + 2)));
        assert!(!pool.contains(&BEAN_POD), "콩깍지는 저널 보상");
        p.set(key::KONGI_BACK);
        p.set(key::KONGI_DEEP);
        for id in ["first", "deeper", "kongi", "kongi_deep"] {
            if let Some(g) = by_id(id) {
                claim(&mut p, g);
            }
        }
        assert!(
            by_id("kongi_deep").unwrap().claimed(&p),
            "앞 목표를 다 받았다"
        );
        assert_eq!(owned_charms(&p, Character::Kongi), vec![BEAN_POD]);
        assert!(charm_pool(&p, Character::Kongi).contains(&BEAN_POD));
    }
}
