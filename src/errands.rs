//! 2장 고르는 일(0354, `docs/chapter-2/regions.md` 햇볕 언덕 "고르는 일"): 본편을 막지 않는 일 넷. 사건 표(`ventures.rs`)에
//! 넣지 않는다 — 넣으면 지도의 "다 봄"과 "지금 할 사건"이 고르는 일을 기다린다. 진행은 기록에서 계산하고(`lore::Lore::of`가
//! 읽는다), 월드는 일어난 일(`AdvEvent::PathSeen`·`BeeDown`·`CharmFound`)만 알린다. 키는 바꾸지 않는다(0041).
//!
//! - 라미의 샛길: 귀환(H-8) 뒤 판자 곁의 라미가 부탁 → 언덕의 표시 막대 셋(`PATH_MARK`)에 닿으면 하나씩 → 셋이면 끝,
//!   그 지역의 야영 자리 사이를 건너다닌다(모닥불 곁 노란 끈 막대 `CampThing::Hop`, 0356).
//! - 씨앗 자람: 읽은 낯선 씨앗마다 나들이에서 돌아올 때 한 단계(`GROW_FULL`에서 꽃) — 꽃은 읽을 것(`lore::BLOOMS`),
//!   셋을 다 읽으면 마을 수첩에 한 쪽.
//! - 숨은 싸움: 꽃 둔덕의 호박벌을 이기면 그 꽃이 쉼 자리(꽃 그늘 — 야영 자리 하나 더)가 되고 씨앗을 떨군다.
//! - 모모의 부탁: 마을의 모모가 바람에 날아간 방울 이야기를 하면(이야기 줄 `CHARM_ASK`) 큰 풀 속에 방울(`CHARM_MARK`) →
//!   주워서 돌아가면 모모가 받는다(`CHARM_THANKS`) → 모모 자리에 방울이 걸린다(마을 흔적).
//!
//! 잊힌 정원(0427, `regions.md` 잊힌 정원 "고르는 일"):
//! - 어치의 씨앗: 건네받은 자리(`handover`) 뒤 토리에게 말을 걸면 자리가 떠오르지 않는 씨앗 하나 이야기(`LOST_ASK`) → 담 안쪽
//!   모퉁이의 싹(`LOST_MARK`)에 닿으면 찾음(`LOST_FOUND`) → 토리에게 알리면 그 자리를 세지 않고 둔다(`LOST_LEFT`) — 수첩 한 쪽,
//!   토리의 한마디가 바뀐다.
//! - 생태 조사(0428): 건네받은 자리 뒤 돌담 어귀에 세 곳의 풀이 엉킨 포기 일곱(`SURVEY_MARK`) — 처음 다가가면 포포가 말을
//!   꺼내고(`SURVEY_ASK`), 하나씩 꺾어 들고 `trail`의 꼬리표 자리 셋 중 그 풀이 온 곳의 무늬에 꽂는다(맞힌 것은 비트
//!   `SURVEY_KEY`). 틀린 꼬리표면 포포가 한 줄 하고 든 채로 둔다. 일곱이면 수첩 한 쪽.
//! - 숨은 길(0429): 정원 도랑 큰 물길의 서쪽 끝 땅속 물길 ↔ 나루 못 남서쪽 기슭(`DRAIN_*`) — 어느 쪽으로든 처음 지나면
//!   `AdvEvent::DrainFound` → 걷는 지도의 길 `c2.path.garden-water.drain`(점선).
//!
//! - 숨은 길(0453): 언덕 풀뿌리 굴의 끝방을 다 잡으면 나가는 구멍 곁에 물구멍이 하나 더 열린다(물가 숲에 닿은 기록이면 —
//!   `burrow_open`) → 들어가면 굴을 끝내고 물가 숲 마른 개울의 넘치는 웅덩이 서쪽 기슭(`BURROW_POND`)으로 나온다 →
//!   `AdvEvent::BurrowFound` → 걷는 지도의 길 `c2.path.hill-water.burrow`(점선). 못 쪽 구멍은 물이 솟아 나와 들어가지 못한다.
//!
//! - 숨은 길(0460): 수관 가지 층(`wild::BOUGHS`) 북서 너른 가지의 서쪽 끝 가지(`BRANCH_MARK`)를 따라 걸어 나가면 언덕 쪽으로
//!   건너뛰어 햇볕 언덕 북동쪽 숲 가장자리의 잎 더미(`BRANCH_HILL`)에 내려앉는다 → `AdvEvent::BranchFound` → 걷는 지도의 길
//!   `c2.path.canopy-hill.branch`(점선). 언덕 쪽은 숲에서 뻗어 나온 가지 끝이 보일 뿐 올라가지 못한다.
//!
//! 수관 마을(0454, `regions.md` 수관 마을 "고르는 일"):
//! - 윗마을 아이의 부탁: 다툼(`quarrel`)이 끝난 뒤 광장의 아이에게 말을 걸면 아랫세상 것을 보여 달라고 한다 — 지나온 곳에서
//!   받은 것 가운데 하나를 고른다(컷씬의 물음, `kid_gifts`). 고른 것을 아이가 그려 광장에 건다(`KID_KEY`의 값 = `KidGift`).
//! - 생태 조사(0455): 다툼 뒤 줄기 속(`wild::TRUNK`) 동쪽 둥근 방 — 나이테 방. 처음 들어서면 포포가 말을 꺼내고(`RINGS_ASK`),
//!   벽의 새김 셋(`RINGS_MARK`)을 하나씩 문질러 드러낸다(비트 `RINGS_KEY` — 도르래·맞돌·바구니). 셋이면 옛 승강대가 어떻게
//!   올랐는지의 그림 — 수첩 한 쪽, 길머리 선반 앞에 나이테 조각(`lore::Small::RingChip`).
//!
//! 물가 숲(0448, `regions.md` 물가 숲 "고르는 일"):
//! - 수달 아이의 조개 목걸이: 물문이 열린 뒤(`beaver` 끝) 아랫마을 집 앞의 수달 아이가 못에 빠뜨린 목걸이 이야기(`SHELL_ASK`) →
//!   둑 밑 지도의 빠진 못가 북서 모퉁이(`Lodge::shell_spot`)에 닿으면 주움(`SHELL_FOUND`) → 돌려주면(`SHELL_BACK`) 아이가 조개
//!   하나를 떼어 준다 — 길머리 선반 앞에 조개 하나 더(`lore::Small::Shell`), 아이의 한마디가 바뀐다.
//! - 생태 조사(0449): 나루의 밤 뒤 못에 물고기 떼(`School`) — 배를 타고 곁에 가면 포포가 알아보고(`FISH_SEEN`), 떼는 배가
//!   가까이 있을 때만 다음 자리로 헤엄쳐 갈대밭 미로 속 모래톱 둘레의 숨은 못으로 이끈다(`FISH_WAY`). 거기서 맴도는 떼 곁에
//!   배가 닿으면 찾음(`FISH_FOUND`) — 수첩 한 쪽. 물길 굴의 무무를 풀어 준 기록이면 포포의 한마디가 하나 더.
//!
//! 바람 너머(0464, `regions.md` 바람 너머 "고르는 일"):
//! - 생태 조사 "줄에 걸린 씨앗들": 여행자 셋을 푼 뒤(`caught` 끝) 오르막 줄 여섯 끝마다 씨앗 하나가 걸려 있다. 처음 곁에 서면
//!   포포가 말을 꺼내고(`SEEDS_ASK`), 하나씩 살펴 어디 것인지 고른다(컷씬의 물음 — 답은 `SeedFrom` 차례, 맞는 곳은
//!   `SEED_FROM`). 맞히면 비트(`SEEDS_KEY`), 틀리면 포포가 실마리를 한 줄 — 씨앗은 그대로 남는다. 여섯이면 수첩 한 쪽.
//!   지나온 다섯 곳(마을·언덕·물가 숲·수관·정원)에 모르는 하나 — 고개 너머에서 넘어온 것.

use crate::map::TILE;
use crate::profile::{key, Profile};
use crate::tuning as t;
use crate::vines::Sprig;
use macroquad::prelude::{vec2, Vec2};

/// 라미의 샛길 부탁: 0 아직 · 1 하는 중 · 2 끝.
pub const PATHS_KEY: &str = "c2.errand.hill.paths";
/// 언덕 땅 층의 표시 막대 글자. 지도 글자 차례(위 → 아래, 왼 → 오)가 막대 번호.
pub const PATH_MARK: char = 'I';
pub const PATH_COUNT: usize = 3;
/// 씨앗이 꽃이 되는 단계(나들이 셋).
pub const GROW_FULL: u8 = 3;
/// 꽃 둔덕의 호박벌을 이겼다(꽃 그늘).
pub const BEE_KEY: &str = "c2.find.hill.bee";
/// 큰 풀 속의 방울을 주웠다.
pub const CHARM_KEY: &str = "c2.find.hill.charm";
/// 큰 풀 속 방울의 글자.
pub const CHARM_MARK: char = 't';
/// 모모의 부탁·고마움(이야기 줄 아이디 — 본 기록은 `key::line`).
pub const CHARM_ASK: &str = "c2_momo_ask";
pub const CHARM_THANKS: &str = "c2_momo_thanks";
/// 꽃 그늘에서 떨어지는 씨앗.
pub const BEE_SEEDS: u32 = 5;
/// 언덕의 풀뿌리 굴(0355)을 끝방까지 다 잡고 나온 수(첫 완주에 포포의 한마디 — 지역 무기는 이 기록에 붙인다).
pub const CAVE_KEY: &str = "c2.cave.hill.clears";
/// 물가 숲의 바위 밑 굴(물길, 0450 다음 — 마른 개울 동쪽 기슭 바위 밑)을 끝방까지 다 잡고 나온 수.
pub const WATER_CAVE_KEY: &str = "c2.cave.water.clears";
/// 수관 마을의 나무 속 굴(0456 — 밑동 동쪽 뿌리 틈)을 끝방까지 다 잡고 나온 수.
pub const CANOPY_CAVE_KEY: &str = "c2.cave.canopy.clears";
/// 잊힌 정원의 돌담 굴(0461 — 남동쪽 뜰 끝, 사마귀가 지키는 작은 뜰의 돌담 밑)을 끝방까지 다 잡고 나온 수.
pub const GARDEN_CAVE_KEY: &str = "c2.cave.garden.clears";
/// 정원 숨은 싸움의 지름길(0462): 돌담 굴 뜰을 지키던 사마귀를 이겼다 — 포포와 안쪽에서 헐거운 담돌을 밀어 잔디 쪽으로 틈이 났다.
pub const MANTIS_KEY: &str = "c2.find.garden.mantis";
/// 정원 지도에서만 읽는 글자: 사마귀 뜰과 잔디 사이 두 칸 돌담의 헐거운 칸(`MANTIS_KEY` 전엔 막는다 — `World::wall_gap`).
pub const WALL_GAP_MARK: char = 'd';
/// 사마귀가 쓰러진 자리에 떨어지는 씨앗(꽃 둔덕의 호박벌과 같은 수).
pub const MANTIS_SEEDS: u32 = BEE_SEEDS;

/// 이 들판 지역의 굴 완주 기록 키(굴이 없는 지역은 없음). 굴 어귀 `wild::CAVE_MARK`가 있는 지도마다 한 줄.
pub fn cave_key(region: usize) -> Option<&'static str> {
    match crate::atlas::site_of_region(region)? {
        crate::atlas::HILL => Some(CAVE_KEY),
        crate::atlas::WATER => Some(WATER_CAVE_KEY),
        crate::atlas::CANOPY => Some(CANOPY_CAVE_KEY),
        crate::atlas::GARDEN => Some(GARDEN_CAVE_KEY),
        _ => None,
    }
}
/// 어치의 씨앗(0427): 토리가 말했다 · 싹을 찾았다 · 토리가 그 자리를 그냥 둔다.
pub const LOST_ASK: &str = "c2.errand.garden.seed";
pub const LOST_FOUND: &str = "c2.find.garden.seed";
pub const LOST_LEFT: &str = "c2.errand.garden.seed.left";
/// 담 안쪽 모퉁이의 싹 글자 — 정원 지도에서만 읽는다(씨앗 굴의 항아리 줄 `vines::CELLAR_SHELF`와 같은 글자, 지역이 다르다).
pub const LOST_MARK: char = 'J';
/// 수달 아이의 조개 목걸이(0448): 아이가 말했다 · 빠진 못가에서 주웠다 · 돌려주었다.
pub const SHELL_ASK: &str = "c2.errand.water.shell";
pub const SHELL_FOUND: &str = "c2.find.water.shell";
pub const SHELL_BACK: &str = "c2.errand.water.shell.back";
/// 윗마을 아이에게 보여 준 아랫세상의 것(0454): 0 아직 · 그 밖은 `KidGift`의 번호.
pub const KID_KEY: &str = "c2.errand.canopy.kid";

/// 윗마을 아이에게 보여 줄 수 있는 것 — 지나온 곳에서 받은 것(`regions.md` "지나온 곳의 선물 아무거나").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KidGift {
    /// 두두의 깃(언덕의 주인 장신구 — `stork`가 끝났으면).
    Feather = 1,
    /// 다루의 이빨 조각(물가 숲의 주인 장신구 — `beaver`가 끝났으면).
    Tooth = 2,
    /// 포포가 그린 들판 지도(늘 — 지도는 늘 들고 다닌다).
    Map = 3,
}

impl KidGift {
    pub fn from_id(id: u32) -> Option<KidGift> {
        match id {
            1 => Some(KidGift::Feather),
            2 => Some(KidGift::Tooth),
            3 => Some(KidGift::Map),
            _ => None,
        }
    }
}

/// 아이가 부탁할 때인가: 광장의 다툼(C-2)이 끝났고 아직 아무것도 보여 주지 않았다.
pub fn kid_asks(l: &crate::lore::Lore) -> bool {
    l.stage("quarrel") == crate::ventures::Stage::Done && l.kid().is_none()
}

/// 지금 보여 줄 수 있는 것(물음의 답 차례 그대로): 받은 주인 장신구들, 끝에 늘 지도.
pub fn kid_gifts(l: &crate::lore::Lore) -> Vec<KidGift> {
    use crate::ventures::Stage::Done;
    let mut v = Vec::new();
    if l.stage("stork") == Done {
        v.push(KidGift::Feather);
    }
    if l.stage("beaver") == Done {
        v.push(KidGift::Tooth);
    }
    v.push(KidGift::Map);
    v
}

/// 보여 준 것.
pub fn kid_gift(p: &Profile) -> Option<KidGift> {
    KidGift::from_id(p.count(KID_KEY))
}

/// 물음의 답 `pick`(`kid_gifts`의 차례)을 적는다 — 처음 한 번만. 적었으면 참.
pub fn show_kid(p: &mut Profile, l: &crate::lore::Lore, pick: u8) -> bool {
    if kid_gift(p).is_some() {
        return false;
    }
    let Some(&g) = kid_gifts(l).get(pick as usize) else {
        return false;
    };
    p.set_count(KID_KEY, g as u32);
    true
}

/// 아이의 그림이 걸리는 자리(가지 층 `wild::BOUGHS`의 칸 — 광장 서쪽, 아이 `J` 오른쪽 위의 빈 바닥).
pub const KID_PICTURE: (usize, usize) = (34, 26);

/// 수관 생태 조사(0455): 포포가 말을 꺼냈다 · 문질러 드러낸 새김(비트, 지도 글자 차례 — 도르래·맞돌·바구니).
pub const RINGS_ASK: &str = "c2.errand.canopy.rings";
pub const RINGS_KEY: &str = "c2.find.canopy.carvings";
/// 벽 새김 앞의 바닥 칸 — 줄기 속 지도에서만 읽는다(정원의 엉킨 풀 `SURVEY_MARK`·씨앗 굴의 꼬리표와 같은 글자, 지역이 다르다).
pub const RINGS_MARK: char = 'n';
pub const RINGS_COUNT: usize = 3;
pub const RINGS_ALL: u8 = (1 << RINGS_COUNT) - 1;
/// 나이테의 한가운데(줄기 속 지도의 칸 — 둥근 방의 가운데, 바닥 그림이 이 둘레로 돈다). 들어선 것은 여기서 `RINGS_NOTICE_R`.
pub const RINGS_HEART: (usize, usize) = (24, 36);

/// 나이테 방이 열렸나: 다툼(`quarrel`)이 끝나 옛 승강대가 왜 끊겼는지가 마을의 이야기가 된 뒤.
pub fn rings_open(l: &crate::lore::Lore) -> bool {
    l.stage("quarrel") == crate::ventures::Stage::Done
}

pub fn rings_bits(p: &Profile) -> u8 {
    (p.count(RINGS_KEY) as u8) & RINGS_ALL
}

/// 새김 `i`를 드러냈다 — 처음이면 true.
pub fn rub_ring(p: &mut Profile, i: usize) -> bool {
    if i >= RINGS_COUNT {
        return false;
    }
    let before = rings_bits(p);
    let after = before | (1 << i);
    if after == before {
        return false;
    }
    p.set_count(RINGS_KEY, after as u32);
    true
}

/// 여행자 셋의 짐(0470): 주인에게 돌려준 짐 비트(여행자 차례 = 아래 줄부터).
pub const PACKS_KEY: &str = "c2.errand.beyond.packs";
pub const PACK_COUNT: usize = 3;
pub const PACKS_ALL: u8 = (1 << PACK_COUNT) - 1;

/// 짐을 찾아 줄 수 있나: 줄에 걸린 여행자 셋을 푼 뒤(`caught` 끝) — 줄에 걸린 씨앗들과 같은 때.
pub fn packs_open(l: &crate::lore::Lore) -> bool {
    seeds_open(l)
}

pub fn packs_bits(p: &Profile) -> u8 {
    (p.count(PACKS_KEY) as u8) & PACKS_ALL
}

/// 여행자 `i`에게 짐을 돌려줬다 — 처음이면 적고 true.
pub fn return_pack(p: &mut Profile, i: usize) -> bool {
    let before = packs_bits(p);
    if i >= PACK_COUNT || before & (1 << i) != 0 {
        return false;
    }
    p.set_count(PACKS_KEY, (before | (1 << i)) as u32);
    true
}

/// 줄에 걸린 씨앗들(0464): 포포가 말을 꺼냈나 · 맞힌 씨앗 비트(오르막 줄 끝 차례 — 아래 띠부터, 띠 안에선 서쪽부터).
pub const SEEDS_ASK: &str = "c2.errand.beyond.seeds";
pub const SEEDS_KEY: &str = "c2.find.beyond.ropeseeds";
pub const SEED_COUNT: usize = 6;
pub const SEEDS_ALL: u8 = (1 << SEED_COUNT) - 1;

/// 씨앗이 온 곳 — 물음의 답 차례이기도 하다(`SEED_ANSWERS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedFrom {
    Village,
    Hill,
    Water,
    Canopy,
    Garden,
    Unknown,
}

/// 물음의 답 차례(고른 번호 = 이 표의 자리).
pub const SEED_ANSWERS: [SeedFrom; SEED_COUNT] = [
    SeedFrom::Village,
    SeedFrom::Hill,
    SeedFrom::Water,
    SeedFrom::Canopy,
    SeedFrom::Garden,
    SeedFrom::Unknown,
];

/// 줄 끝 `i`의 씨앗이 온 곳: 오르는 차례가 지나온 차례와 같다 — 맨 아래 줄 서쪽(씨앗길에서 든 곳)이 마을, 맨 위 줄
/// 동쪽(고개 들목 쪽)이 모르는 하나.
pub const SEED_FROM: [SeedFrom; SEED_COUNT] = SEED_ANSWERS;

/// 줄에 걸린 씨앗들이 열렸나: 줄에 걸린 여행자 셋을 푼 뒤(`caught` 끝) — "넘어가려던 것들이 다 여기 걸려 있다".
pub fn seeds_open(l: &crate::lore::Lore) -> bool {
    l.stage("caught") == crate::ventures::Stage::Done
}

pub fn seeds_bits(p: &Profile) -> u8 {
    (p.count(SEEDS_KEY) as u8) & SEEDS_ALL
}

/// 줄 끝 `i`의 씨앗을 `pick`(답 차례)으로 골랐다 — 맞고 처음이면 적고 true.
pub fn sort_seed(p: &mut Profile, i: usize, pick: u8) -> bool {
    if i >= SEED_COUNT || SEED_ANSWERS.get(pick as usize) != Some(&SEED_FROM[i]) {
        return false;
    }
    let before = seeds_bits(p);
    let after = before | (1 << i);
    if after == before {
        return false;
    }
    p.set_count(SEEDS_KEY, after as u32);
    true
}

/// 다시 걷기(0465): 바람 너머를 넘은 뒤(`bridge` 끝) 지나온 네 곳에 사람들이 스스로 낸 새 길 — 언덕 큰 풀 사이 풀길(들쥐들이
/// 베어 냈다), 나루 못 작은 섬까지 징검돌(수달 아이들), 가지 층 두 섬을 잇는 새 밧줄 다리(윗마을의 "새 길을 내자"던 쪽),
/// 정원 볕 드는 뜰 도랑의 디딤돌(도토). 처음 밟으면 그 길의 비트를 켜고, 넷이면 수첩 한 쪽.
pub const REWALK_KEY: &str = "c2.rewalk.seen";
pub const REWALK_COUNT: usize = 4;
pub const REWALK_ALL: u8 = (1 << REWALK_COUNT) - 1;

/// 새 길 넷(차례 = 비트 = 걸어온 지역 차례).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewPath {
    /// 언덕(`wild::HILL_FULL`) 큰 풀 가운데를 동서로 가르는 두 줄 — 풀이 베여 밑동만 남았다(느려지지 않는다).
    Hill,
    /// 나루(`wild::FERRY`) 서쪽 기슭에서 남서쪽 작은 섬까지 깊은 물 위의 징검돌 한 줄.
    Water,
    /// 가지 층(`wild::BOUGHS`) 북동 섬과 남동 섬을 세로로 잇는 밧줄 다리 — 허공이던 칸이 다리 칸이 된다.
    Canopy,
    /// 정원(`wild::GARDEN`) 북서 뜰을 가르는 도랑의 디딤돌 두 칸 — 덩굴이 시들어도 건넌다.
    Garden,
}

pub const NEW_PATHS: [NewPath; REWALK_COUNT] = [
    NewPath::Hill,
    NewPath::Water,
    NewPath::Canopy,
    NewPath::Garden,
];

impl NewPath {
    /// 이 길이 놓인 지역.
    pub fn region(self) -> usize {
        match self {
            NewPath::Hill => crate::wild::HILL_FULL,
            NewPath::Water => crate::wild::FERRY,
            NewPath::Canopy => crate::wild::BOUGHS,
            NewPath::Garden => crate::wild::GARDEN,
        }
    }

    /// 비트 차례.
    pub fn index(self) -> usize {
        NEW_PATHS.iter().position(|p| *p == self).unwrap_or(0)
    }

    /// 길 칸(칸 번호 x, y). 글자를 늘리지 않고 여기서만 — 지도의 그 자리는 막는 칸(큰 풀·깊은 물·허공·도랑)이다.
    pub fn cells(self) -> Vec<(i32, i32)> {
        let span = |x0: i32, x1: i32, y0: i32, y1: i32| {
            (y0..=y1)
                .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
                .collect::<Vec<_>>()
        };
        match self {
            NewPath::Hill => span(18, 53, 24, 25),
            NewPath::Water => span(23, 28, 34, 34),
            NewPath::Canopy => span(70, 70, 15, 19),
            NewPath::Garden => span(35, 36, 5, 5),
        }
    }

    /// 이 지역의 새 길.
    pub fn of(region: Option<usize>) -> Option<NewPath> {
        NEW_PATHS.into_iter().find(|p| Some(p.region()) == region)
    }
}

/// 새 길이 났는가: 줄다리를 건너 고개 너머를 본 뒤(B-8, `bridge` 끝).
pub fn rewalk_open(l: &crate::lore::Lore) -> bool {
    l.stage("bridge") == crate::ventures::Stage::Done
}

pub fn rewalk_bits(p: &Profile) -> u8 {
    (p.count(REWALK_KEY) as u8) & REWALK_ALL
}

/// 새 길 `i`를 처음 밟았다 — 처음이면 적고 true.
pub fn walk_new_path(p: &mut Profile, i: usize) -> bool {
    if i >= REWALK_COUNT {
        return false;
    }
    let before = rewalk_bits(p);
    let after = before | (1 << i);
    if after == before {
        return false;
    }
    p.set_count(REWALK_KEY, after as u32);
    true
}

/// 생태 조사(0449): 포포가 물고기 떼를 알아보았다 · 떼를 따라 숨은 못에 닿았다.
pub const FISH_SEEN: &str = "c2.errand.water.school";
pub const FISH_FOUND: &str = "c2.find.water.school";
/// 떼가 지나는 자리(나루 지도 `wild::FERRY`의 칸 — .5는 칸 가운데): 선착 앞 트인 물(배에 오른 자리에서는 알아봄 거리
/// 밖 — 저어 가야 보인다) → 갈대밭 미로 서쪽 어귀 → 미로 안 동쪽 물길 → 남쪽으로 꺾어 → 모래톱 둘레의 숨은 못. 지도 글자를 두지 않는다 — 깊은 물 칸에 글자를 박으면 배가 못 지난다
/// (`wild::is_sailable`은 글자로 읽는다). 미로의 물길은 그 가운데로(가로 두 칸 물길은 칸 경계 .0, 세로 세 칸 물길은
/// 가운데 칸의 .5 — 0496) — 배 몸(`BOAT_HALF`)이 양쪽 갈대에 걸리지 않게. 이은 선이 배가 지나는 물인지·진짜 배로 따라가 닿는지는 시험이 본다.
pub const FISH_WAY: [(f32, f32); 5] = [
    (31.5, 27.5),
    (38.5, 30.0),
    (50.5, 30.0),
    (50.5, 35.5),
    (45.5, 36.0),
];
/// 숨은 길(0429): 정원 도랑의 큰 물길 서쪽 끝 땅속 물길(`DRAIN_DITCH`, 도랑 지도에서만 — 물을 빼야 닿는다) ↔ 나루 못 남서쪽
/// 기슭의 어귀(`DRAIN_POND`, 나루 지도에서만). 어느 쪽으로든 처음 지나면 걷는 지도의 길 `c2.path.garden-water.drain`이 열린다.
pub const DRAIN_PATH: &str = "garden-water.drain";
pub const DRAIN_DITCH: char = '<';
pub const DRAIN_DITCH_ARRIVE: char = '6';
pub const DRAIN_POND: char = 'v';
pub const DRAIN_POND_ARRIVE: char = '6';

/// 숨은 길(0453): 언덕 굴 끝방의 물구멍 → 물가 숲 마른 개울(`wild::WATERWOOD`)의 넘치는 웅덩이 서쪽 가. 못 쪽 구멍은 지도 글자
/// 없이 칸으로(웅덩이 바로 서쪽의 마른 바닥 — 글자를 박으면 그 칸이 표시가 되어 다른 지도 규칙이 읽는다), 나오는 자리는 그 왼쪽 아래 기슭.
pub const BURROW_PATH: &str = "hill-water.burrow";
pub const BURROW_POND: (usize, usize) = (39, 17);

/// 못 쪽 물구멍(들판 좌표)과 나와 서는 자리.
pub fn burrow_pond() -> Vec2 {
    vec2(
        (BURROW_POND.0 as f32 + 0.5) * TILE,
        (BURROW_POND.1 as f32 + 0.5) * TILE,
    )
}
pub fn burrow_arrive() -> Vec2 {
    burrow_pond() + vec2(-14.0, 14.0)
}

/// 언덕 굴의 끝방에 물구멍이 열리나: 물가 숲에 이미 닿았다(`dry`가 시작됐다) — 그 전엔 걸어서 처음 닿는 길을 앞지르지 않는다.
pub fn burrow_open(l: &crate::lore::Lore) -> bool {
    l.stage("dry") != crate::ventures::Stage::NotYet
}

/// 숨은 길(0460): 수관 가지 층의 서쪽 끝 가지(`BRANCH_MARK`, 가지 층 지도에서만 — 길목) → 햇볕 언덕 한 장(`wild::HILL_FULL`)
/// 북동쪽 동쪽 숲 가장자리의 잎 더미(`BRANCH_HILL`, 황새 가시 고리가 트인 동쪽 어귀 곁 — 글자 없이 칸으로 — 언덕 지도의 글자는 다 쓰였다). 한쪽 길: 언덕 쪽은 올라가지 못한다.
pub const BRANCH_PATH: &str = "canopy-hill.branch";
pub const BRANCH_MARK: char = '<';
pub const BRANCH_HILL: (usize, usize) = (93, 11);

/// 언덕 쪽 잎 더미(들판 좌표)와 내려앉아 서는 자리(더미 아래 두 칸, 가시 고리와 벽 사이 길 한가운데 — 머리가 더미에 닿지 않아
/// 내려앉자마자 더미가 보인다, 전망 자리 `5`에도 닿지 않는다).
pub fn branch_hill() -> Vec2 {
    vec2(
        (BRANCH_HILL.0 as f32 + 0.5) * TILE,
        (BRANCH_HILL.1 as f32 + 0.5) * TILE,
    )
}
pub fn branch_arrive() -> Vec2 {
    branch_hill() + vec2(8.0, 34.0)
}

/// 생태 조사(0428): 포포가 말을 꺼냈다 · 제자리에 꽂은 포기(비트, 지도 글자 차례).
pub const SURVEY_ASK: &str = "c2.errand.garden.survey";
pub const SURVEY_KEY: &str = "c2.find.garden.survey";
/// 엉킨 풀 포기 글자 — 정원 지도에서만 읽는다(씨앗 굴의 꼬리표 `vines::CELLAR_TAG`와 같은 글자, 지역이 다르다).
pub const SURVEY_MARK: char = 'n';
/// 포기마다 온 곳(지도 글자 차례 — 위 → 아래, 왼 → 오). 언덕 셋 · 물가 둘 · 수관 둘.
pub const SURVEY_KINDS: [Sprig; 7] = [
    Sprig::Reed,
    Sprig::Grass,
    Sprig::Vine,
    Sprig::Grass,
    Sprig::Reed,
    Sprig::Vine,
    Sprig::Grass,
];
/// 일곱 다 꽂았다.
pub const SURVEY_ALL: u8 = (1 << SURVEY_KINDS.len()) - 1;

pub fn path_key(i: usize) -> String {
    format!("c2.find.hill.path.{i}")
}

pub fn paths_stage(p: &Profile) -> u8 {
    p.count(PATHS_KEY).min(2) as u8
}

/// 라미가 부탁했다. 바뀌었으면 true.
pub fn ask_paths(p: &mut Profile) -> bool {
    if paths_stage(p) != 0 {
        return false;
    }
    p.set_count(PATHS_KEY, 1);
    true
}

/// 표시 막대 하나에 닿았다: (새로 적었나, 이것으로 셋이 다 찼나).
pub fn see_path(p: &mut Profile, i: usize) -> (bool, bool) {
    if paths_stage(p) != 1 || i >= PATH_COUNT {
        return (false, false);
    }
    let fresh = p.set(&path_key(i));
    let all = (0..PATH_COUNT).all(|k| p.flag(&path_key(k)));
    if all {
        p.set_count(PATHS_KEY, 2);
    }
    (fresh, fresh && all)
}

/// 낯선 씨앗(`lore::READS` 번호)의 자람 기록 키.
pub fn grow_key(read: usize) -> String {
    format!("c2.grow.{}", crate::lore::READS[read].id)
}

pub fn grown(p: &Profile, read: usize) -> u8 {
    p.count(&grow_key(read)).min(GROW_FULL as u32) as u8
}

/// 나들이에서 돌아왔다: 읽은 씨앗마다 한 단계(꽃까지). 바뀌었으면 true.
pub fn grow(p: &mut Profile) -> bool {
    let mut changed = false;
    for &s in &crate::lore::SEEDS {
        if p.flag(&crate::lore::find_key(crate::lore::READS[s].id)) && grown(p, s) < GROW_FULL {
            p.add(&grow_key(s), 1);
            changed = true;
        }
    }
    changed
}

/// 언덕 꽃 셋을 다 읽었다(마을 수첩 한 쪽).
pub fn blooms_read(p: &Profile) -> bool {
    crate::lore::BLOOMS
        .iter()
        .all(|&b| p.flag(&crate::lore::find_key(crate::lore::READS[b].id)))
}

/// 방울: 0 아직 · 1 모모가 말했다(큰 풀 속에 있다) · 2 주웠다 · 3 모모에게 건넸다(마을 흔적).
pub fn charm_stage(p: &Profile) -> u8 {
    if p.flag(&key::line(CHARM_THANKS)) {
        3
    } else if p.flag(CHARM_KEY) {
        2
    } else if p.flag(&key::line(CHARM_ASK)) {
        1
    } else {
        0
    }
}

/// 어치의 씨앗: 0 아직 · 1 토리가 말했다(모퉁이에 싹) · 2 찾았다 · 3 토리에게 알렸다(그 자리를 세지 않는다).
pub fn lost_stage(p: &Profile) -> u8 {
    if p.flag(LOST_LEFT) {
        3
    } else if p.flag(LOST_FOUND) {
        2
    } else if p.flag(LOST_ASK) {
        1
    } else {
        0
    }
}

/// 수달 아이의 조개 목걸이: 0 아직 · 1 아이가 말했다(빠진 못가에 목걸이) · 2 주웠다 · 3 돌려주었다(선반에 조개 하나 더).
pub fn shell_stage(p: &Profile) -> u8 {
    if p.flag(SHELL_BACK) {
        3
    } else if p.flag(SHELL_FOUND) {
        2
    } else if p.flag(SHELL_ASK) {
        1
    } else {
        0
    }
}

/// 생태 조사: 제자리에 꽂은 포기 비트.
pub fn survey_bits(p: &Profile) -> u8 {
    (p.count(SURVEY_KEY) as u8) & SURVEY_ALL
}

/// 포기 `i`를 제자리에 꽂았다고 적는다(새로 적었으면 참).
pub fn sort_plant(p: &mut Profile, i: usize) -> bool {
    if i >= SURVEY_KINDS.len() {
        return false;
    }
    let before = survey_bits(p);
    let after = before | (1 << i);
    if after == before {
        return false;
    }
    p.set_count(SURVEY_KEY, after as u32);
    true
}

/// 이 자리(`atlas::SITES` 번호)에서 야영 자리 사이를 건너다니나: 라미의 샛길이 다 지도에 들어갔다.
pub fn hops_here(site: usize, l: &crate::lore::Lore) -> bool {
    site == crate::atlas::HILL && l.paths() == 2
}

/// 야영 자리의 이름(건너가기 막대의 말풍선): 지역 지도의 모닥불 차례(위 → 아래) + 꽃 그늘.
pub fn camp_name(site: usize, camp: usize) -> Option<crate::i18n::Tr> {
    const HILL_CAMPS: [crate::i18n::Tr; 4] = [
        |s| s.camp_mouth,
        |s| s.camp_ridge,
        |s| s.camp_field,
        |s| s.camp_shade,
    ];
    match site {
        crate::atlas::HILL => HILL_CAMPS.get(camp).copied(),
        _ => None,
    }
}

/// 생태 조사: 0 아직 · 1 포포가 떼를 알아봤다(따라가는 중) · 2 숨은 못에 닿았다(수첩 한 쪽).
pub fn fish_stage(p: &Profile) -> u8 {
    if p.flag(FISH_FOUND) {
        2
    } else if p.flag(FISH_SEEN) {
        1
    } else {
        0
    }
}

/// 물고기 떼(0449)의 순수 규칙: `FISH_WAY`의 자리에서 기다리다 이끄는 것(배)이 `FISH_LEAD_R` 안에 오면 다음 자리로
/// `FISH_SPEED`로 헤엄친다(한 구간을 떠나면 끝까지 간다). 마지막 자리(숨은 못)에 닿으면 거기서 맴돈다.
#[derive(Clone, Copy, Debug)]
pub struct School {
    pub pos: Vec2,
    /// 가고 있는(닿았으면 머무는) `FISH_WAY` 번호.
    pub leg: usize,
    /// 맴돌기·꼬리 흔들기 시계.
    pub t: f32,
}

impl School {
    pub fn way(i: usize) -> Vec2 {
        let (x, y) = FISH_WAY[i.min(FISH_WAY.len() - 1)];
        vec2(x * TILE, y * TILE)
    }

    /// 첫 자리에서(아직 숨은 못에 닿지 않은 기록).
    pub fn start() -> School {
        School {
            pos: School::way(0),
            leg: 0,
            t: 0.0,
        }
    }

    /// 숨은 못에서 맴도는 채로(찾은 기록).
    pub fn home_now() -> School {
        let last = FISH_WAY.len() - 1;
        School {
            pos: School::way(last),
            leg: last,
            t: 0.0,
        }
    }

    fn arrived(&self) -> bool {
        self.pos.distance(School::way(self.leg)) < 0.5
    }

    /// 숨은 못에 닿아 맴도는 중.
    pub fn home(&self) -> bool {
        self.leg == FISH_WAY.len() - 1 && self.arrived()
    }

    /// 헤엄치는 중(그림이 떼를 늘인다).
    pub fn moving(&self) -> bool {
        !self.arrived()
    }

    /// 한 틱. `follow`면 이끄는 것이 `lead`에 있다(포포가 알아보기 전엔 기다리기만).
    pub fn tick(&mut self, lead: Vec2, follow: bool, dt: f32) {
        self.t += dt;
        if self.arrived() {
            if follow && self.leg + 1 < FISH_WAY.len() && lead.distance(self.pos) < t::FISH_LEAD_R {
                self.leg += 1;
            } else {
                return;
            }
        }
        let to = School::way(self.leg) - self.pos;
        let step = t::FISH_SPEED * dt;
        self.pos = if to.length() <= step {
            School::way(self.leg)
        } else {
            self.pos + to.normalize() * step
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lore::{find_key, READS, SEEDS};

    /// 고르는 일의 기록 키는 읽을 것의 "찾음" 키(`c2.find.<id>`)와 겹치지 않는다 — 겹치면 그 글을 읽은 것만으로 일이
    /// 끝난 것이 된다(0449: 마른 개울의 "water.fish"를 읽은 기록이 물고기 떼를 이미 찾은 것으로 보였다).
    #[test]
    fn errand_keys_do_not_shadow_reads() {
        let keys = [
            PATHS_KEY,
            BEE_KEY,
            CHARM_KEY,
            CAVE_KEY,
            WATER_CAVE_KEY,
            CANOPY_CAVE_KEY,
            GARDEN_CAVE_KEY,
            MANTIS_KEY,
            LOST_ASK,
            LOST_FOUND,
            LOST_LEFT,
            SHELL_ASK,
            SHELL_FOUND,
            SHELL_BACK,
            FISH_SEEN,
            FISH_FOUND,
            SURVEY_ASK,
            SURVEY_KEY,
            KID_KEY,
            RINGS_ASK,
            RINGS_KEY,
            SEEDS_ASK,
            REWALK_KEY,
            SEEDS_KEY,
        ];
        for r in READS.iter() {
            let k = find_key(r.id);
            assert!(
                !keys.contains(&k.as_str()),
                "{k}는 읽을 것과 고르는 일이 같이 쓴다"
            );
        }
    }

    /// 나이테 방(0455): 다툼 뒤에 열리고, 새김마다 한 번, 셋이면 다 — 줄기 속 지도의 새김 글자는 셋이고 둥근 방 바닥이다.
    #[test]
    fn the_ring_room_opens_after_the_quarrel_and_counts_three_carvings() {
        use crate::lore::Lore;
        use crate::ventures::{finish, get, start};
        let mut p = Profile::default();
        assert!(!rings_open(&Lore::of(&p)));
        let q = get("quarrel").unwrap();
        start(&mut p, q);
        assert!(!rings_open(&Lore::of(&p)), "다투는 동안엔 아직");
        finish(&mut p, q);
        assert!(rings_open(&Lore::of(&p)));
        assert!(rub_ring(&mut p, 1));
        assert!(!rub_ring(&mut p, 1), "한 번만");
        assert!(!rub_ring(&mut p, RINGS_COUNT));
        assert!(rub_ring(&mut p, 0) && rub_ring(&mut p, 2));
        assert_eq!(rings_bits(&p), RINGS_ALL);
        let rows = crate::wild::REGIONS[crate::wild::TRUNK].rows;
        let marks = crate::wild::cells_of(rows, RINGS_MARK);
        assert_eq!(marks.len(), RINGS_COUNT);
        let heart = crate::map::cell_center(RINGS_HEART.0, RINGS_HEART.1);
        for m in marks {
            assert!(m.distance(heart) < 72.0, "새김은 둥근 방에: {m}");
            let (x, y) = ((m.x / TILE) as usize, (m.y / TILE) as usize);
            let above = rows[y - 1].as_bytes()[x];
            assert_eq!(above, b'#', "새김 앞 칸의 위는 벽(그림이 벽 낯에 선다)");
        }
    }

    /// 윗마을 아이의 부탁(0454): 다툼 뒤에 묻고, 답은 받은 장신구 + 지도 차례 그대로 적히고, 한 번뿐. 그림 자리는 광장 바닥.
    #[test]
    fn the_upper_kid_asks_after_the_quarrel_and_keeps_one_gift() {
        use crate::lore::Lore;
        use crate::ventures::{finish, get, start};
        let mut p = Profile::default();
        assert!(!kid_asks(&Lore::of(&p)), "다툼 전엔 묻지 않는다");
        let q = get("quarrel").unwrap();
        start(&mut p, q);
        finish(&mut p, q);
        let l = Lore::of(&p);
        assert!(kid_asks(&l));
        assert_eq!(kid_gifts(&l), vec![KidGift::Map], "장신구가 없으면 지도만");
        for id in ["stork", "beaver"] {
            let v = get(id).unwrap();
            start(&mut p, v);
            finish(&mut p, v);
        }
        let l = Lore::of(&p);
        assert_eq!(
            kid_gifts(&l),
            vec![KidGift::Feather, KidGift::Tooth, KidGift::Map]
        );
        assert!(!show_kid(&mut p, &l, 3), "없는 답은 적지 않는다");
        assert!(show_kid(&mut p, &l, 1));
        assert_eq!(kid_gift(&p), Some(KidGift::Tooth));
        let l = Lore::of(&p);
        assert!(!show_kid(&mut p, &l, 0), "한 번뿐");
        assert_eq!(kid_gift(&p), Some(KidGift::Tooth));
        assert!(!kid_asks(&Lore::of(&p)));
        let rows = crate::wild::REGIONS[crate::wild::BOUGHS].rows;
        let (x, y) = KID_PICTURE;
        assert_eq!(rows[y].as_bytes()[x], b'.', "그림은 광장 바닥에 선다");
    }

    /// 언덕의 모닥불 셋 + 꽃 그늘 = 이름 넷, 표시 막대는 지도에 셋.
    #[test]
    fn hill_camps_and_markers_match_the_map() {
        let r = crate::wild::HILL_FULL;
        assert_eq!(crate::lore::site_of(Some(r)), Some(crate::atlas::HILL));
        let p = crate::map::parse(crate::wild::REGIONS[r].rows);
        let fires = p
            .props
            .iter()
            .filter(|q| q.kind == crate::room::PropKind::Campfire)
            .count();
        assert!(
            camp_name(crate::atlas::HILL, fires).is_some()
                && camp_name(crate::atlas::HILL, fires + 1).is_none()
        );
        let marks = |c: char| p.marks.iter().filter(|(m, _)| *m == c).count();
        assert_eq!(marks(PATH_MARK), PATH_COUNT);
        assert_eq!(marks(CHARM_MARK), 1);
        assert_eq!(
            p.enemies
                .iter()
                .filter(|e| e.0 == crate::enemy::Kind::Bumblebee)
                .count(),
            1
        );
    }

    #[test]
    fn rami_paths_finish_when_all_three_markers_are_seen() {
        let mut p = Profile::default();
        assert_eq!(see_path(&mut p, 0), (false, false), "부탁 전엔 세지 않는다");
        assert!(ask_paths(&mut p) && !ask_paths(&mut p));
        assert_eq!(see_path(&mut p, 0), (true, false));
        assert_eq!(see_path(&mut p, 0), (false, false), "한 번");
        assert_eq!(see_path(&mut p, 2), (true, false));
        assert_eq!(see_path(&mut p, 1), (true, true));
        assert_eq!(paths_stage(&p), 2);
    }

    #[test]
    fn the_shell_necklace_goes_from_the_kid_to_the_pond_and_back() {
        let mut p = Profile::default();
        assert_eq!(shell_stage(&p), 0);
        p.set(SHELL_ASK);
        assert_eq!(shell_stage(&p), 1);
        p.set(SHELL_FOUND);
        assert_eq!(shell_stage(&p), 2);
        p.set(SHELL_BACK);
        assert_eq!(shell_stage(&p), 3);
        let dam = crate::wild::Lodge::parse(crate::wild::REGIONS[crate::wild::DAM].rows)
            .expect("둑 밑의 마당");
        let at = dam.shell_spot().expect("빠지는 못가에 목걸이 자리");
        assert!(
            dam.ebb
                .as_ref()
                .is_some_and(|e| e.basins.iter().any(|b| b.cells.contains(&at))),
            "목걸이는 물문이 열려야 드러나는 칸에"
        );
    }

    #[test]
    fn the_fish_school_swims_through_open_water_into_the_reed_pocket() {
        let mut p = Profile::default();
        assert_eq!(fish_stage(&p), 0);
        p.set(FISH_SEEN);
        assert_eq!(fish_stage(&p), 1);
        p.set(FISH_FOUND);
        assert_eq!(fish_stage(&p), 2);
        // 이은 선이 모두 배가 지나는 물(갈대·땅·벽을 넘지 않는다).
        let rows = crate::wild::REGIONS[crate::wild::FERRY].rows;
        let sail = |v: Vec2| {
            let (x, y) = ((v.x / TILE) as usize, (v.y / TILE) as usize);
            crate::wild::is_sailable(rows[y].as_bytes()[x] as char)
        };
        for i in 0..FISH_WAY.len() - 1 {
            let (a, b) = (School::way(i), School::way(i + 1));
            for k in 0..=40 {
                let v = a.lerp(b, k as f32 / 40.0);
                assert!(sail(v), "{i}→{} 사이 {v:?}가 배가 못 지나는 칸", i + 1);
            }
        }
        // 마지막 자리는 갈대에 둘러싸인 못(트인 물에서 곧게 닿지 않는다): 바로 위 칸들이 갈대.
        let (lx, ly) = FISH_WAY[FISH_WAY.len() - 1];
        assert_eq!(
            rows[ly as usize - 2].as_bytes()[lx as usize] as char,
            crate::wild::REED_MARK
        );
        // 이끄는 것이 없으면 기다리고, 곁에 있으면 끝까지 이끈다.
        let mut s = School::start();
        for _ in 0..600 {
            s.tick(School::way(0), false, 1.0 / 60.0);
        }
        assert_eq!(s.leg, 0, "알아보기 전엔 첫 자리에서 기다린다");
        for _ in 0..600 {
            s.tick(School::way(0) + vec2(500.0, 0.0), true, 1.0 / 60.0);
        }
        assert_eq!(s.leg, 0, "배가 멀면 기다린다");
        for _ in 0..60 * 60 {
            let lead = s.pos;
            s.tick(lead, true, 1.0 / 60.0);
        }
        assert!(s.home(), "배가 곁에 있으면 숨은 못까지");
    }

    #[test]
    fn read_seeds_grow_one_step_per_outing_up_to_a_flower() {
        let mut p = Profile::default();
        assert!(!grow(&mut p), "읽은 씨앗이 없으면 자라지 않는다");
        p.set(&find_key(READS[SEEDS[0]].id));
        for k in 1..=GROW_FULL {
            assert!(grow(&mut p));
            assert_eq!(grown(&p, SEEDS[0]), k);
        }
        assert!(!grow(&mut p), "꽃에서 멈춘다");
        assert_eq!(grown(&p, SEEDS[1]), 0);
        assert!(!blooms_read(&p));
        for &b in &crate::lore::BLOOMS {
            p.set(&find_key(READS[b].id));
        }
        assert!(blooms_read(&p));
    }

    #[test]
    fn the_lost_seed_goes_from_tori_to_the_corner_and_back() {
        let mut p = Profile::default();
        assert_eq!(lost_stage(&p), 0);
        p.set(LOST_ASK);
        assert_eq!(lost_stage(&p), 1);
        p.set(LOST_FOUND);
        assert_eq!(lost_stage(&p), 2);
        p.set(LOST_LEFT);
        assert_eq!(lost_stage(&p), 3);
        let g = crate::map::parse(crate::wild::REGIONS[crate::wild::GARDEN].rows);
        assert_eq!(
            g.marks.iter().filter(|(m, _)| *m == LOST_MARK).count(),
            1,
            "정원 지도에 싹 하나"
        );
    }

    /// 생태 조사(0428): 지도의 포기는 일곱, 세 곳이 다 있고, 비트는 한 번씩만 — 일곱이면 다.
    /// 숨은 길(0429)의 키는 걷는 지도의 숨은 길 한 줄과 같다(정원 ↔ 물가 숲).
    #[test]
    fn the_drain_is_the_atlas_hidden_path_from_garden_to_water() {
        let p = crate::atlas::PATHS
            .iter()
            .find(|p| p.key == Some(DRAIN_PATH))
            .expect("걷는 지도의 길");
        assert_eq!((p.a, p.b), (crate::atlas::GARDEN, crate::atlas::WATER));
        assert!(DRAIN_PATH.contains('.'), "숨은 길은 점선");
    }

    /// 숨은 길(0453): 키는 걷는 지도의 언덕 ↔ 물가 숲 숨은 길, 못 쪽 구멍은 마른 개울의 넘치는 웅덩이 곁 바닥(글자 없는 칸),
    /// 나와 서는 자리도 바닥이다.
    #[test]
    fn the_burrow_is_the_atlas_hidden_path_from_hill_to_water_pond() {
        let p = crate::atlas::PATHS
            .iter()
            .find(|p| p.key == Some(BURROW_PATH))
            .expect("걷는 지도의 길");
        assert_eq!((p.a, p.b), (crate::atlas::HILL, crate::atlas::WATER));
        assert!(BURROW_PATH.contains('.'), "숨은 길은 점선");
        let rows = crate::wild::REGIONS[crate::wild::WATERWOOD].rows;
        let at = |x: usize, y: usize| rows[y].chars().nth(x).unwrap();
        let (x, y) = BURROW_POND;
        assert!(matches!(at(x, y), '.' | '_'), "구멍 칸은 글자 없는 바닥");
        assert!(
            (x.saturating_sub(2)..=x + 3).any(|xx| (y - 2..=y + 1).any(|yy| at(xx, yy) == '~')),
            "넘치는 웅덩이 곁"
        );
        let a = burrow_arrive();
        assert_eq!(at((a.x / TILE) as usize, (a.y / TILE) as usize), '.');
    }

    /// 숨은 길(0460): 키는 걷는 지도의 수관 ↔ 언덕 숨은 길, 가지 층의 끝 가지는 길목(서쪽 가장자리, 둘레는 허공), 언덕의 잎 더미는
    /// 북동쪽 벼랑길의 글자 없는 바닥이고 황새 싸움터(가시덤불 네모) 밖이다. 내려앉아 서는 자리도 같은 단의 바닥.
    #[test]
    fn the_branch_is_the_atlas_hidden_path_from_canopy_to_hill() {
        let p = crate::atlas::PATHS
            .iter()
            .find(|p| p.key == Some(BRANCH_PATH))
            .expect("걷는 지도의 길");
        assert_eq!((p.a, p.b), (crate::atlas::CANOPY, crate::atlas::HILL));
        assert!(BRANCH_PATH.contains('.'), "숨은 길은 점선");
        let boughs = &crate::wild::REGIONS[crate::wild::BOUGHS];
        let tip = crate::wild::cells_of(boughs.rows, BRANCH_MARK);
        assert!(!tip.is_empty(), "가지 층에 끝 가지");
        assert!(tip.iter().all(|c| c.x < TILE), "서쪽 가장자리");
        let way = boughs.way_at(tip[0]).expect("길목");
        assert_eq!(way.to, crate::wild::Spot::Region(crate::wild::HILL_FULL));
        let rows = crate::wild::REGIONS[crate::wild::HILL_FULL].rows;
        let at = |x: usize, y: usize| rows[y].chars().nth(x).unwrap();
        let (x, y) = BRANCH_HILL;
        assert_eq!(at(x, y), '.', "잎 더미 칸은 글자 없는 바닥");
        let perch = crate::wild::Perch::parse(rows).expect("황새 마루");
        assert!(
            !perch.arena.contains(branch_hill()) && !perch.arena.contains(branch_arrive()),
            "황새 싸움터 밖에 내린다"
        );
        let a = branch_arrive();
        let (ax, ay) = ((a.x / TILE) as usize, (a.y / TILE) as usize);
        assert_eq!(at(ax, ay), '.');
        let lv = crate::wild::REGIONS[crate::wild::HILL_FULL].levels;
        let lvl = |x: usize, y: usize| lv[y].chars().nth(x).unwrap();
        assert_eq!(lvl(x, y), lvl(ax, ay), "같은 단");
        // 서 있는 몸(머리까지 24px 남짓)이 더미(가운데 아래 9px까지)를 가리지 않는다 — 0460 QA.
        assert!(
            a.y - 24.0 >= branch_hill().y + 9.0,
            "내려앉자마자 더미가 보인다"
        );
        for (_, at) in crate::map::parse(rows)
            .marks
            .iter()
            .filter(|(m, _)| *m == '5')
        {
            assert!(
                at.distance(a) > crate::atlas::VANTAGE_R,
                "내리자마자 전망이 겹치지 않게"
            );
        }
    }

    #[test]
    fn the_survey_sorts_seven_plants_from_three_places() {
        let g = crate::map::parse(crate::wild::REGIONS[crate::wild::GARDEN].rows);
        assert_eq!(
            g.marks.iter().filter(|(m, _)| *m == SURVEY_MARK).count(),
            SURVEY_KINDS.len(),
            "정원 지도에 엉킨 포기 일곱"
        );
        for s in Sprig::ALL {
            assert!(SURVEY_KINDS.contains(&s), "{s:?}의 풀이 섞여 있어야");
        }
        let mut p = Profile::default();
        assert_eq!(survey_bits(&p), 0);
        assert!(sort_plant(&mut p, 2));
        assert!(!sort_plant(&mut p, 2), "같은 포기는 한 번");
        assert!(!sort_plant(&mut p, 7), "없는 포기");
        for i in 0..SURVEY_KINDS.len() {
            sort_plant(&mut p, i);
        }
        assert_eq!(survey_bits(&p), SURVEY_ALL);
    }

    #[test]
    fn the_charm_goes_from_ask_to_grass_to_momo() {
        let mut p = Profile::default();
        assert_eq!(charm_stage(&p), 0);
        p.set(&key::line(CHARM_ASK));
        assert_eq!(charm_stage(&p), 1);
        p.set(CHARM_KEY);
        assert_eq!(charm_stage(&p), 2);
        p.set(&key::line(CHARM_THANKS));
        assert_eq!(charm_stage(&p), 3);
    }

    /// 줄에 걸린 씨앗들(0464): 여행자 셋을 푼 뒤에 열리고, 맞는 곳을 고른 씨앗만 한 번 적힌다 — 오르막의 줄은 셋(끝 여섯).
    #[test]
    fn rope_seeds_open_after_caught_and_count_right_answers() {
        use crate::lore::Lore;
        use crate::ventures::{finish, get, start};
        let mut p = Profile::default();
        let c = get("caught").unwrap();
        start(&mut p, c);
        assert!(!seeds_open(&Lore::of(&p)), "지키는 동안엔 아직");
        finish(&mut p, c);
        assert!(seeds_open(&Lore::of(&p)));
        assert!(
            !sort_seed(&mut p, 0, 1),
            "마을 씨앗을 언덕이라 하면 안 적힌다"
        );
        assert!(sort_seed(&mut p, 0, 0));
        assert!(!sort_seed(&mut p, 0, 0), "한 번만");
        assert!(!sort_seed(&mut p, SEED_COUNT, 0));
        for i in 1..SEED_COUNT {
            assert!(sort_seed(&mut p, i, i as u8));
        }
        assert_eq!(seeds_bits(&p), SEEDS_ALL);
        assert_eq!(SEED_FROM[SEED_COUNT - 1], SeedFrom::Unknown);
        let runs = crate::wild::rope_runs(crate::wild::REGIONS[crate::wild::CLIMB].rows);
        assert_eq!(runs.len() * 2, SEED_COUNT);
    }
}
