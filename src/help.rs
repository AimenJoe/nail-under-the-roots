//! 안내 화면의 주제 표(0178): 일시정지 메뉴의 "안내" 탭. 튜토리얼을 지난 뒤에도 기능을 찾아볼 수 있게.
//! 글은 `i18n`(열한 언어). 새 기능을 넣으면 여기에 한 줄 + 열한 언어 두 키 + 그림(`Pic`·`render/help.rs`).
//!
//! 안내는 조작·규칙·시스템만 쓴다. 마을의 장소·물건·이웃 이야기는 마을 창의 수첩(`village_notes.rs`)에 —
//! 같은 글을 두 곳에 쓰지 않는다(0269 R36, 시험 `help_and_notes_share_no_text`).
//!
//! 잠금(0269 R36): `gate`가 있는 주제는 기록이 그 자리에 닿았을 때만 보인다(엔딩 전 스포일러·처음 보는 사람의
//! 긴 목록을 막는다). 새로 열린 주제에는 "새" 점이 붙고, 한 번 보면 `help.<id>` 깃발이 서서 점이 사라진다.

use crate::i18n::Tr;
use crate::profile::{key, Profile};

pub struct Topic {
    /// 기록 키 `help.<id>`의 이름(바꾸지 않는다, 0041).
    pub id: &'static str,
    pub title: Tr,
    pub body: Tr,
    /// 설명 위의 움직이는 힌트 그림(0180, `render/help.rs`).
    pub pic: Pic,
    /// 보이는 조건. `None`은 처음부터(튜토리얼에서 배우는 것).
    pub gate: Option<fn(&Profile) -> bool>,
}

impl Topic {
    pub fn open(&self, p: &Profile) -> bool {
        self.gate.is_none_or(|g| g(p))
    }

    /// 잠겼다가 열린 주제를 아직 안 봤다: 목록에 "새" 점.
    pub fn fresh(&self, p: &Profile) -> bool {
        self.gate.is_some() && self.open(p) && !p.flag(&seen_key(self.id))
    }
}

pub fn seen_key(id: &str) -> String {
    format!("help.{id}")
}

/// 지금 기록에서 보이는 주제의 번호(표 순서).
pub fn visible(p: &Profile) -> Vec<usize> {
    (0..TOPICS.len()).filter(|&i| TOPICS[i].open(p)).collect()
}

/// 첫 런에 나섰다(튜토리얼 뒤 뿌리 길로 내려가 굴을 만난다).
fn ran(p: &Profile) -> bool {
    p.count(key::RUNS) > 0
}
/// 마을에 와 봤다(튜토리얼을 마치면 마을로 온다).
fn village(p: &Profile) -> bool {
    p.flag(key::TUTORIAL)
}
/// 모모나 도토를 고를 수 있다.
fn runner(p: &Profile) -> bool {
    p.flag(key::MOMO_BACK) || p.flag(key::DOTO_MEMORY)
}
fn doto(p: &Profile) -> bool {
    p.flag(key::DOTO_MEMORY)
}
/// 콩이를 고를 수 있다(0372).
fn kongi(p: &Profile) -> bool {
    p.flag(key::KONGI_BACK)
}
/// 할매가 마을에 왔다(실뜨기·실의 꿈을 고르는 곳, 0269 D10 — 그 전엔 숨긴다).
fn halmae(p: &Profile) -> bool {
    p.flag(key::HALF_ENDING) || p.flag(key::TRUE_ENDING)
}

/// 2장 들판에 나섰다(뿌리 문이 열렸다, 0353).
fn wild(p: &Profile) -> bool {
    p.flag(key::C2_OPEN)
}
/// 둥지 어귀 지키기가 시작됐다(동행·함께 치기·지키기를 처음 만나는 일, 0353).
fn herd(p: &Profile) -> bool {
    p.count(&crate::atlas::ev_key("herd")) > 0
}
/// 물가 숲에 가 봤다(물방개를 처음 만날 곳, 0363).
fn waterside(p: &Profile) -> bool {
    crate::atlas::Know::from_count(p.count(&crate::atlas::place_key("water")))
        >= crate::atlas::Know::Known
}

/// 떠내려가는 배에 올랐다(나루의 밤 첫 토막을 넘겼다 — 통나무를 처음 만날 곳, 0365).
fn drift(p: &Profile) -> bool {
    crate::ventures::part(p, "ferry") >= 1
}

/// 떠내려가는 배가 섬에 닿았다(나루의 밤 둘째 토막을 넘겼다 — 솟는 구멍을 처음 만날 곳, 0366).
fn isle(p: &Profile) -> bool {
    crate::ventures::part(p, "ferry") >= 2
}

/// 나루의 밤이 끝났다(0367): 못의 선착에 배가 매여 있다.
fn pond(p: &Profile) -> bool {
    crate::ventures::done(p, "ferry")
}

/// 수관 마을(0384·0385): 하미를 만나 `fall`이 시작되면 — 하늘소는 가지 층에.
fn canopy(p: &Profile) -> bool {
    crate::ventures::stage(p, "fall") >= crate::ventures::Stage::Doing
}

/// 잊힌 정원(0417·0422): 돌담 어귀에서 `trail`이 시작되면 — 덩굴 덫·민달팽이가 정원에.
fn garden(p: &Profile) -> bool {
    crate::ventures::stage(p, "trail") >= crate::ventures::Stage::Doing
}

/// 어치 토리(0423): 참나무 밑에서 `jay`가 시작되면.
fn jay(p: &Profile) -> bool {
    crate::ventures::stage(p, "jay") >= crate::ventures::Stage::Doing
}

/// 바람 너머(0432): 오르막의 첫 줄 앞에서 `offmap`이 시작되면.
fn beyond(p: &Profile) -> bool {
    crate::ventures::stage(p, "offmap") >= crate::ventures::Stage::Doing
}

/// 조청 할배(0437): 바람 고개에서 `warden`이 시작되면.
fn warden(p: &Profile) -> bool {
    crate::ventures::stage(p, "warden") >= crate::ventures::Stage::Doing
}

/// 둑 허리의 물목(0370·0371): 콩이를 만나 `weir`가 시작되면.
fn weir(p: &Profile) -> bool {
    crate::ventures::stage(p, "weir") >= crate::ventures::Stage::Doing
}

/// 안내 주제의 힌트 그림(0180): 진짜 그림(Naïl·생쥐·소품)으로 그 기능 한 장면을 되풀이한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pic {
    Move,
    Combo,
    Heavy,
    Burrow,
    Parry,
    Special,
    Eat,
    Enemy,
    Loot,
    Camp,
    Gear,
    Break,
    /// 도토로 싸우기(0195): 던지기 셋·부채꼴, 뒤로 뛰기, 묻은 도토리.
    Doto,
    /// 콩이로 싸우기(0372): 생쥐가 웅크린 콩이에 튕기고, 콩이가 굴러 박는다.
    Kongi,
    /// 달리기·멀리뛰기(0209): 모모가 깡충 → 달리기 → 멀리뛰기 착지 밟기.
    Run,
    /// 굴의 방(0257): 땅이 부풀어 무리가 솟는다(물결·버티기).
    Rooms,
    /// 방 표지(0259·0263): 문 안쪽 바닥에 새긴 보상 그림 넷, 붉은 겹테.
    Signs,
    /// 굴 지도(0315): 미니맵 한 장 — 지금 방·가 본 방·문 너머 윤곽·보상 점.
    Map,
    /// 길 위의 것: 샘 · 상자 · 내려가는 구멍.
    Road,
    /// 위험물(0147·0165): 가시뿌리 덤불 · 무너지는 천장의 예고 · 흰 실 그물.
    Hazards,
    /// 길 지도 칸: 이어진 칸들(굴·샘·실타래·길의 주인).
    Nodes,
    /// 큰 나무(예전 `Village`): 반딧불이 나무로 올라간다.
    Tree,
    /// 발자국·짐: 발자국이 찍히고 짐 꾸러미가 쌓인다.
    Journal,
    /// 실뜨기·실의 꿈: 실 고리가 돈다.
    Knot,
    /// 실의 기억(0273 A): 흰 실 타래를 밟아 줍는다.
    Memory,
    /// 이웃의 부탁(0273 B): 굴 바닥의 부탁 물건을 밟아 줍는다(넷이 번갈아).
    Quest,
    /// 물길(0275 P7): 물살 위에서 밀려 내려가는 Naïl · 물 위로 퍼지는 소금쟁이 물결.
    Water,
    /// 텃밭(0304 G1): 씨앗 → 새싹 → 산딸기 덤불·꽃이 칸마다 차례로.
    Garden,
    /// 큰 풀과 바람(2장 0353): 풀을 헤치고 걷는 Naïl · 바람 부스러기가 흐르다 가라앉는다.
    Grass,
    /// 턱(0350·0353): 단 끝의 풀 자락 → 내려앉을 자리 → 뛰어내린다.
    Ledge,
    /// 포포의 읽기(0342·0353): 반짝이는 씨앗을 적시고 만진다.
    Read,
    /// 함께 치기(0331·0353): 손 칸이 차고 → 모모가 둘레를 띄워 한 줄로 찬다.
    Together,
    /// 배운 손(0471): 손 칸이 차고 → 이웃이 뛰어와 차고 돌아간다.
    Hands,
    Walkers,
    /// 2장 사람 곁의 등불(0472).
    RoadLamps,
    /// 지키기(0347·0353): 무리로 가던 적이 한 대 맞고 나를 돌아본다.
    Guard,
    /// 물방개(0363): 그냥 치면 물만 튀고, 강타로 내리치면 끌려 나와 뒤집혀 버둥댄다.
    Diver,
    /// 통나무(0365): 배 판자 위로 띠가 차고 → 굴러오는 통나무를 오는 쪽을 보고 쳐서 쪼갠다.
    Logs,
    Seeps,
    /// 나룻배(0367): 물 위로 배를 몰아 기슭의 말뚝까지 → 내려선다.
    Boat,
    Sluice,
    Longhorn,
    /// 덩굴 덫(0422): 볕 든 덫에 감기고 → 가림막을 쳐 그늘이 지면 덫이 눕는다 → 지나간다.
    Snare,
    /// 어치 토리(0423): 공중에서 떨군 도토리 그림자를 피하고 → 내려앉아 묻는 동안 친다.
    Jay,
    /// 줄 건너기(0431·0432): 바람이 부는 동안 바위 끝에서 기다리고 → 잦아들면 줄을 건넌다.
    Rope,
    /// 줄지기 거미(0434): 날아온 줄에 발이 묶이고 → 다음 줄을 받아치면 거미가 제 줄에 감긴다.
    Ropekeeper,
    Warden,
}

pub const TOPICS: [Topic; 48] = [
    Topic {
        id: "move",
        title: |s| s.h_move,
        body: |s| s.h_move_d,
        pic: Pic::Move,
        gate: None,
    },
    Topic {
        id: "combo",
        title: |s| s.h_combo,
        body: |s| s.h_combo_d,
        pic: Pic::Combo,
        gate: None,
    },
    Topic {
        id: "heavy",
        title: |s| s.h_heavy,
        body: |s| s.h_heavy_d,
        pic: Pic::Heavy,
        gate: None,
    },
    Topic {
        id: "burrow",
        title: |s| s.h_burrow,
        body: |s| s.h_burrow_d,
        pic: Pic::Burrow,
        gate: None,
    },
    Topic {
        id: "parry",
        title: |s| s.h_parry,
        body: |s| s.h_parry_d,
        pic: Pic::Parry,
        gate: None,
    },
    Topic {
        id: "special",
        title: |s| s.h_special,
        body: |s| s.h_special_d,
        pic: Pic::Special,
        gate: None,
    },
    Topic {
        id: "eat",
        title: |s| s.h_eat,
        body: |s| s.h_eat_d,
        pic: Pic::Eat,
        gate: None,
    },
    Topic {
        id: "enemy",
        title: |s| s.h_enemy,
        body: |s| s.h_enemy_d,
        pic: Pic::Enemy,
        gate: None,
    },
    // 모모·도토는 회피를 쥐면 달리고 떼면 멀리 뛴다(0209).
    Topic {
        id: "run",
        title: |s| s.h_run,
        body: |s| s.h_run_d,
        pic: Pic::Run,
        gate: Some(runner),
    },
    // 고를 수 있는 이웃(0195): 도토는 멀리서 싸운다 — 조작이 다른 캐릭터는 안내에 한 주제.
    Topic {
        id: "doto",
        title: |s| s.h_doto,
        body: |s| s.h_doto_d,
        pic: Pic::Doto,
        gate: Some(doto),
    },
    // 콩이로 싸우기(0372): 박치기 · 웅크려 튕기기 · 굴러 박기.
    Topic {
        id: "kongi",
        title: |s| s.h_kongi,
        body: |s| s.h_kongi_d,
        pic: Pic::Kongi,
        gate: Some(kongi),
    },
    // 굴 안(0257 → 0269 2.6): 싸움방 넷 · 바닥 표지 · 길 위의 것 · 위험물 · 길 지도 칸. 같은 말을 두 주제에 쓰지 않는다.
    Topic {
        id: "rooms",
        title: |s| s.h_rooms,
        body: |s| s.h_rooms_d,
        pic: Pic::Rooms,
        gate: Some(ran),
    },
    Topic {
        id: "signs",
        title: |s| s.h_signs,
        body: |s| s.h_signs_d,
        pic: Pic::Signs,
        gate: Some(ran),
    },
    Topic {
        id: "map",
        title: |s| s.h_map,
        body: |s| s.h_map_d,
        pic: Pic::Map,
        gate: Some(ran),
    },
    Topic {
        id: "road",
        title: |s| s.h_road,
        body: |s| s.h_road_d,
        pic: Pic::Road,
        gate: Some(ran),
    },
    Topic {
        id: "break",
        title: |s| s.h_break,
        body: |s| s.h_break_d,
        pic: Pic::Break,
        gate: Some(ran),
    },
    Topic {
        id: "hazards",
        title: |s| s.h_hazards,
        body: |s| s.h_hazards_d,
        pic: Pic::Hazards,
        gate: Some(ran),
    },
    // 물길 굴(0275 P7): 위험물 주제에 있던 물살을 따로 — 옆 굴로 내려간 뒤에만(엔딩 뒤 스포일러).
    Topic {
        id: "water",
        title: |s| s.h_water,
        body: |s| s.h_water_d,
        pic: Pic::Water,
        gate: Some(|p| p.flag(key::SIDE_PATH)),
    },
    Topic {
        id: "nodes",
        title: |s| s.h_nodes,
        body: |s| s.h_nodes_d,
        pic: Pic::Nodes,
        gate: Some(ran),
    },
    Topic {
        id: "camp",
        title: |s| s.h_camp,
        body: |s| s.h_camp_d,
        pic: Pic::Camp,
        gate: Some(ran),
    },
    Topic {
        id: "loot",
        title: |s| s.h_loot,
        body: |s| s.h_loot_d,
        pic: Pic::Loot,
        gate: None,
    },
    Topic {
        id: "gear",
        title: |s| s.h_gear,
        body: |s| s.h_gear_d,
        pic: Pic::Gear,
        gate: None,
    },
    // 마을의 규칙(0269 2.7): 큰 나무 · 발자국과 짐 · 실뜨기와 꿈(할매가 온 뒤). 장소 이야기는 수첩에.
    Topic {
        id: "tree",
        title: |s| s.h_tree,
        body: |s| s.h_tree_d,
        pic: Pic::Tree,
        gate: Some(village),
    },
    Topic {
        id: "journal",
        title: |s| s.h_journal,
        body: |s| s.h_journal_d,
        pic: Pic::Journal,
        gate: Some(village),
    },
    Topic {
        id: "garden",
        title: |s| s.h_garden,
        body: |s| s.h_garden_d,
        pic: Pic::Garden,
        gate: Some(village),
    },
    Topic {
        id: "knot",
        title: |s| s.h_knot,
        body: |s| s.h_knot_d,
        pic: Pic::Knot,
        gate: Some(halmae),
    },
    // 실의 기억(0273 A): 첫 조각을 주운 뒤에 열린다(정체·장면은 말하지 않고 줍는 규칙만).
    Topic {
        id: "memory",
        title: |s| s.h_memory,
        body: |s| s.h_memory_d,
        pic: Pic::Memory,
        gate: Some(|p| p.flag(&key::memory(1))),
    },
    // 이웃의 부탁(0273 B): 처음 부탁을 들은 뒤에 열린다.
    Topic {
        id: "quest",
        title: |s| s.h_quest,
        body: |s| s.h_quest_d,
        pic: Pic::Quest,
        gate: Some(|p| {
            (0..crate::quests::ALL.len())
                .any(|i| p.flag(&crate::quests::key_of(i, crate::quests::ASKED)))
        }),
    },
    // 2장 들판(0353): 뿌리 문이 열리면(`c2.open`) 들판·풀·턱, 라미를 만나면(`tracks` 시작) 읽기, 지키기가
    // 열리면(`herd` 시작) 함께 치기·지키기. 장소·사람 이야기는 쓰지 않는다(조작·규칙만).
    Topic {
        id: "wild",
        title: |s| s.h_wild,
        body: |s| s.h_wild_d,
        pic: Pic::Camp,
        gate: Some(wild),
    },
    Topic {
        id: "grass",
        title: |s| s.h_grass,
        body: |s| s.h_grass_d,
        pic: Pic::Grass,
        gate: Some(wild),
    },
    Topic {
        id: "ledge",
        title: |s| s.h_ledge,
        body: |s| s.h_ledge_d,
        pic: Pic::Ledge,
        gate: Some(wild),
    },
    Topic {
        id: "read",
        title: |s| s.h_read,
        body: |s| s.h_read_d,
        pic: Pic::Read,
        gate: Some(|p| p.count(&crate::atlas::ev_key("tracks")) > 0),
    },
    Topic {
        id: "together",
        title: |s| s.h_together,
        body: |s| s.h_together_d,
        pic: Pic::Together,
        gate: Some(herd),
    },
    Topic {
        id: "hands",
        title: |s| s.h_hands,
        body: |s| s.h_hands_d,
        pic: Pic::Hands,
        gate: Some(crate::hands::any_learned),
    },
    Topic {
        id: "walkers",
        title: |s| s.h_walkers,
        body: |s| s.h_walkers_d,
        pic: Pic::Walkers,
        gate: Some(|p| {
            crate::walkers::choices(crate::atlas::HEAD, &crate::lore::Lore::of(p)).len() > 1
        }),
    },
    Topic {
        id: "road_lamps",
        title: |s| s.h_rlamps,
        body: |s| s.h_rlamps_d,
        pic: Pic::RoadLamps,
        gate: Some(crate::road_lamps::any_open),
    },
    Topic {
        id: "guard",
        title: |s| s.h_guard,
        body: |s| s.h_guard_d,
        pic: Pic::Guard,
        gate: Some(herd),
    },
    // 물가 숲(0363): 물속의 적 — 맞지 않는 때와 끌어내는 타.
    Topic {
        id: "diver",
        title: |s| s.h_diver,
        body: |s| s.h_diver_d,
        pic: Pic::Diver,
        gate: Some(waterside),
    },
    // 떠내려가는 배(0365): 통나무 — 띠를 보고 비키거나 받아친다.
    Topic {
        id: "logs",
        title: |s| s.h_logs,
        body: |s| s.h_logs_d,
        pic: Pic::Logs,
        gate: Some(drift),
    },
    // 섬의 솟는 구멍(0366): 쳐서 흙으로 메운다 — 물기둥은 원판 + X(피한다).
    Topic {
        id: "seeps",
        title: |s| s.h_seeps,
        body: |s| s.h_seeps_d,
        pic: Pic::Seeps,
        gate: Some(isle),
    },
    // 장대로 모는 나룻배(0367): 나루의 밤이 끝나면 못을 배로 다닌다.
    Topic {
        id: "boat",
        title: |s| s.h_boat,
        body: |s| s.h_boat_d,
        pic: Pic::Boat,
        gate: Some(pond),
    },
    // 수위(0370): 물목을 치면 같은 빛깔 말뚝의 물이 바뀐다 — 둑 허리(`weir`, 0371).
    Topic {
        id: "sluice",
        title: |s| s.h_sluice,
        body: |s| s.h_sluice_d,
        pic: Pic::Sluice,
        gate: Some(weir),
    },
    // 하늘소(0385): 들이받아 멀리 밀고, 등은 두 배 — 돌아서 치거나 쉬는 틈에.
    Topic {
        id: "longhorn",
        title: |s| s.h_longhorn,
        body: |s| s.h_longhorn_d,
        pic: Pic::Longhorn,
        gate: Some(canopy),
    },
    // 덩굴 덫·민달팽이(0422): 볕에서만 서고 그늘이면 눕는다, 끈끈한 자국은 느리게.
    Topic {
        id: "snare",
        title: |s| s.h_snare,
        body: |s| s.h_snare_d,
        pic: Pic::Snare,
        gate: Some(garden),
    },
    // 어치 토리(0423): 날 때는 안 맞고 땅에 있을 때만 — 도토리 그림자를 피하고 덩굴 벽은 그늘로 눕힌다.
    Topic {
        id: "jay",
        title: |s| s.h_jay,
        body: |s| s.h_jay_d,
        pic: Pic::Jay,
        gate: Some(jay),
    },
    // 줄 건너기(0431·0432): 바람 너머 오르막의 첫 줄 앞에서(`offmap` 시작).
    Topic {
        id: "rope",
        title: |s| s.h_rope,
        body: |s| s.h_rope_d,
        pic: Pic::Rope,
        gate: Some(beyond),
    },
    // 줄지기 거미(0434): 오르막의 정예 — 바람 너머에 들면.
    Topic {
        id: "ropekeeper",
        title: |s| s.h_ropekeeper,
        body: |s| s.h_ropekeeper_d,
        pic: Pic::Ropekeeper,
        gate: Some(beyond),
    },
    // 조청 할배(0437): 바람 고개의 주인 — 끝에 던지는 굵은 줄을 받아쳐 잡고 말뚝에 건다.
    Topic {
        id: "warden",
        title: |s| s.h_warden,
        body: |s| s.h_warden_d,
        pic: Pic::Warden,
        gate: Some(warden),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;

    /// 물길 안내(0275 P7)는 옆 굴로 내려간 뒤에만 열린다.
    #[test]
    fn water_topic_opens_after_the_side_path() {
        let mut p = Profile::default();
        p.add(key::RUNS, 1);
        let water = TOPICS.iter().find(|t| t.id == "water").unwrap();
        assert!(!water.open(&p));
        p.set(key::SIDE_PATH);
        assert!(water.open(&p) && water.fresh(&p));
    }

    /// 2장 안내(0353): 뿌리 문 → 들판·풀·턱, 라미 → 읽기, 지키기 → 함께 치기·지키기.
    #[test]
    fn wild_topics_open_with_the_chapter_two_records() {
        let mut p = Profile::default();
        p.add(key::RUNS, 1);
        let open = |p: &Profile, id: &str| TOPICS.iter().find(|t| t.id == id).unwrap().open(p);
        for id in ["wild", "grass", "ledge", "read", "together", "guard"] {
            assert!(!open(&p, id), "{id}");
        }
        p.set(key::C2_OPEN);
        assert!(open(&p, "wild") && open(&p, "grass") && open(&p, "ledge"));
        assert!(!open(&p, "read") && !open(&p, "guard"));
        p.add(&crate::atlas::ev_key("tracks"), 1);
        assert!(open(&p, "read") && !open(&p, "together"));
        p.add(&crate::atlas::ev_key("herd"), 1);
        assert!(open(&p, "together") && open(&p, "guard"));
        // 물가 숲은 소문·봄으로는 안 열리고 가 봐야(0363).
        assert!(!open(&p, "diver"));
        p.add(&crate::atlas::place_key("water"), 2);
        assert!(!open(&p, "diver"));
        p.add(&crate::atlas::place_key("water"), 1);
        assert!(open(&p, "diver"));
        // 통나무는 떠내려가는 배에 오를 때(나루의 밤 첫 토막을 넘김, 0365).
        assert!(!open(&p, "logs"));
        crate::ventures::pass_part(&mut p, "ferry", 1);
        assert!(open(&p, "logs"));
        // 솟는 구멍은 섬에 닿을 때(둘째 토막을 넘김, 0366).
        assert!(!open(&p, "seeps"));
        crate::ventures::pass_part(&mut p, "ferry", 2);
        assert!(open(&p, "seeps"));
        // 나룻배는 나루의 밤이 끝난 뒤(0367).
        assert!(!open(&p, "boat"));
        for id in ["dry", "jam", "ferry"] {
            let v = crate::ventures::get(id).unwrap();
            crate::ventures::start(&mut p, v);
            crate::ventures::finish(&mut p, v);
        }
        assert!(open(&p, "boat"));
    }

    #[test]
    fn topic_ids_are_unique() {
        let mut ids: Vec<&str> = TOPICS.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n, "안내 주제 id는 기록 키라 겹치면 안 된다");
    }

    #[test]
    fn gates_follow_progress() {
        let ids = |p: &Profile| -> Vec<&str> { visible(p).iter().map(|&i| TOPICS[i].id).collect() };
        let mut p = Profile::default();
        let first = ids(&p);
        assert!(first.contains(&"move") && first.contains(&"combo"));
        for hidden in ["rooms", "doto", "kongi", "run", "tree", "knot"] {
            assert!(!first.contains(&hidden), "{hidden}는 처음엔 숨는다");
        }
        p.add(key::RUNS, 1);
        p.set(key::TUTORIAL);
        let s = ids(&p);
        assert!(s.contains(&"rooms") && s.contains(&"signs") && s.contains(&"tree"));
        assert!(!s.contains(&"knot"), "실뜨기는 할매가 온 뒤(0269 D10)");
        p.set(key::HALF_ENDING);
        assert!(ids(&p).contains(&"knot"));
        // "새" 점: 잠겼다 열린 주제만, 한 번 보면 사라진다.
        let rooms = TOPICS.iter().find(|t| t.id == "rooms").unwrap();
        assert!(rooms.fresh(&p));
        p.set(&seen_key("rooms"));
        assert!(!rooms.fresh(&p));
        assert!(!TOPICS[0].fresh(&p), "처음부터 보이는 주제엔 점이 없다");
    }

    /// 안내(규칙)와 마을 수첩(장소·이웃)은 같은 글을 쓰지 않는다(0269 R36).
    #[test]
    fn help_and_notes_share_no_text() {
        use crate::village_notes::NOTES;
        for &l in Lang::ALL {
            let s = l.strings();
            let help: Vec<&str> = TOPICS
                .iter()
                .flat_map(|t| [(t.title)(s), (t.body)(s)])
                .collect();
            for n in &NOTES {
                for text in [(n.title)(s), (n.body)(s)] {
                    assert!(
                        !help.contains(&text),
                        "{l:?}: 수첩 글이 안내에도 있다: {text}"
                    );
                }
            }
        }
    }
}
