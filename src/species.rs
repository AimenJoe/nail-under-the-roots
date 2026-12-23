//! 적 종류 표. 적은 뿌리에 물든 땅속 이웃(진짜 동물)이다. 잡몹은 쥐가 주로, 다람쥐·청설모가 섞인다(docs/decisions/0021).
//!
//! 한 종 = 행동 하나(돌격·던지기·뛰어 덮치기) + 수치 + 도감 글. 수치는 이 표 한 곳에(손맛 튜닝은 여기서).
//! 도감은 숫자를 보이지 않는다: `words()`가 수치를 말("튼튼함", "아주 빠름")로 바꾼다.

use macroquad::prelude::Color;

use crate::enemy::Kind;
use crate::i18n::Tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behavior {
    /// 다가가서 떨다가(예고) 곧게 돌진.
    Charger,
    /// 거리를 두고 조준했다가 던진다.
    Shooter,
    /// 웅크렸다가(착지 자리 표시) 뛰어 덮친다. 착지할 때 둘레에 피해.
    Leaper,
    /// 허수아비.
    Dummy,
    /// 뒤쥐(0146): 짧게 떨고 두 번 연달아 문다(돌진 둘). 작고 빠르다.
    Darter,
    /// 고슴도치(0146): 웅크려 공으로 굴러 온다. 말려 있는 동안 발톱은 가시에 튕긴다(콩이와 같은 규칙). 벽에 박으면 어질어질.
    Roller,
    /// 두꺼비(0146): 거리를 두고 겨눴다가 혀를 내민다. 맞으면 끌려간다. 받아치면(패링) 멈칫.
    Tongue,
    /// 박쥐(0146): 날아다니며 옆으로 돌다가 내리꽂는다. 날고 있어 솟구치기가 닿지 않는다.
    Swooper,
    /// 실버섯(0146): 움직이지 않는다. 가까이 오면 부풀었다가 포자 구름을 터뜨린다(쓰러져도). 땅속에선 안 맞는다.
    Spore,
    /// 가재(0275 P4): 다가와 집게로 짧게 찍는다(곧게 오는 띠 — 받아친다). 맞으면 멈칫하는 대신 꼬리를 쳐 맞은 쪽에서
    /// 곧게 멀어진다(실제 가재의 꼬리 치기 탈출, KB animal-behavior). 벽에 박히면 오래 어질어질 — 벽 쪽으로 몰아 친다.
    Pincer,
    /// 소금쟁이(0275 P4): 물 칸(물살·웅덩이) 위에서는 빠르고 땅에서는 느리다. 다리로 물을 두드려 퍼지는 물결 고리
    /// (둘레 — 피한다). 물 위에서 두드리면 고리가 멀리 간다. 실제 소금쟁이는 물결로 신호를 보낸다(KB animal-behavior).
    Skater,
    /// 무무(넷째 길의 주인, 0275 P5): 물줄기 뿜기(점선 — 되받아친다) → 미끄러져 돌진(띠 — 받아친다) → 꼬리로 물 내리치기
    /// (원판 — 큰 물결 고리, 피한다)를 돈다. 2단계면 물줄기 세 갈래·돌진 두 번·물결 두 겹. 눈이 멀어 땅속의 플레이어는 못 찾는다.
    Mumu,
    /// 황새 두두(2장 햇볕 언덕의 주인, P4 시험 줄): 부리 찌르기(띠 — 받아치면 부리가 박혀 `STORK_STUCK` 빈틈) → 날개 쓸기
    /// (원판 — 물러난다) → 날갯바람(싸움터를 미는 바람 — 큰 풀 뒤에 선다, 끝에 찌르기) → 가지 떨구기(X 원 셋)를 돈다.
    /// 반 아래면 수 넷마다 한 번 둥지(`Enemy::guard`)로 가 가지를 붙잡는다 — 그동안은 아무것도 하지 않는다(빈틈).
    Stork,
    /// 비버 다루(2장 물가 숲의 주인, 0373): 통나무 굴리기(띠 — 받아치면 되굴러가 다루가 맞는다, `BEAVER_LOG_*`) → 갉아 돌진
    /// (짧은 띠) → 나무 쓰러뜨리기(갉는 동안 원판 셋 — 비킨다, 쓰러진 나무는 벽 `BEAVER_TRUNKS`까지) → 꼬리 물결(고리 둘)을 돈다.
    /// 통나무는 네 쪽으로만 구르니 먼저 줄을 맞추러 걷는다. 반 아래면 마당에 물이 찬다(월드 `lodge_tick`).
    Beaver,
    /// 까치 내외 마리와 모리(2장 수관 마을의 주인, 0409): 둘이 날아 돌며(거리 두기) 내리꽂기(띠 — 둘이 번갈아, 받아치면 그 까치가
    /// `MAGPIE_FLOP`초 바닥에서 버둥댄다) → 잡동사니 떨구기(X 원 넷 — 떨어진 것은 `MAGPIE_JUNK_KEEP`초 걸림돌) → 내리꽂기 →
    /// 날개로 밀기(원판 — 둥지 쪽에서 바깥으로 민다, 벼랑으로)를 돈다. 몇 번째 내리꽂기마다 둘이 함께(띠 둘이 엇갈린다).
    /// 번갈아·함께·혼자 남으면 `rouse`는 월드가(`World::magpie_tick`). 황새처럼 쓰러지지 않고 물러난다(`Enemy::spent`).
    Magpie,
    /// 어치 토리(2장 잊힌 정원의 주인, 0423): 날아 돌며(거리 두기) 낮은 활강(띠 — 받아치면 `JAY_TUMBLE`초 바닥을 구른다) →
    /// 도토리 떨구기(원판 다섯 차례로 — 떨어진 도토리는 묻을 자리에 박힌다) → 내려앉아 묻기(빈틈) → 덩굴 일으키기(볕 든 묻을 자리마다
    /// 벽 — 그늘이 눕히면 내려앉아 들여다본다) → 가림막 걷기(매달린 동안 땅에) → 내려앉아 묻기를 돈다. 날고 있으면 안 맞는다.
    /// 반 아래면 묻은 도토리가 싹을 틔워 막고, 그 싹에만 내려앉는다. 쓰러지지 않고 참나무 가지에 앉는다(`Enemy::spent`).
    Jay,
    /// 조청 할배(0437): 가운데 섬에서 줄 쏘기(띠)·다리로 찍기(원판)·바람(틈), 2단계부터 줄 끊기(`warden_next`).
    Warden,
    /// 들쥐 대장(튜토리얼 보스): 돌진 ↔ 뛰어 찍기, 체력 반 아래면 생쥐를 부른다. 공격 중엔 안 멈춘다(enemy.rs).
    Chief,
    /// 모모(첫 길의 보스, 0046): 높이 뛰기 ↔ 뒷발 차기, 두 번째부터 굴로 숨었다 튀어나오기, 세 번째엔 이어 뛰기.
    /// 대장처럼 공격 중엔 안 멈춘다. 이길 때마다 한 수씩 는다(`Enemy::level`).
    Momo,
    /// 도토(둘째 길의 보스, 0052): 도토리 부채꼴 던지기(되받아칠 수 있다) → 높이 뛰기 → 도토리 묻기(터지기 전에 비키거나 파낸다).
    /// 거리를 두려 한다. 체력이 반 아래면 던지는 수·묻는 수가 는다.
    Doto,
    /// 콩이(셋째 길의 보스, 0054): 공으로 굴러 벽에 튕기기 ↔ 웅크려 버티기(발톱은 튕긴다, 치면 바로 굴러 온다 — 패링 거울).
    /// 솟구치기·드릴은 등딱지를 뚫고 오래 어질어질하게 한다. 구르기 뒤 어질어질할 때가 틈. 반 아래면 더 많이 튕긴다.
    Kongi,
    /// 토끼풀(굴토끼 옛 굴의 보스, 0165): 늘 고치와 플레이어 사이에 선다. 발 구르기(둘레 충격파 + 실 그물) → 높이 뛰기 →
    /// 가까우면 두 번 차기(첫 발을 받아치면 끊긴다). 반 아래면 한 번 고치로 가 실을 감으며 실 한 가닥을 뻗는다(받아치면 끊김).
    Clover,
    /// 풍뎅이(2장 언덕, M4-3): 짧은 돌진. 앞에서 친 발톱은 등껍질에 튕긴다. 받아치거나 벽에 박으면 `BEETLE_FLIP`초 뒤집힌다
    /// (`State::Down` — 배가 약점, 피해 `BEETLE_BELLY_MUL`배). 솟구치기·강타도 뒤집는다(1장의 등딱지를 여는 손과 같게).
    Beetle,
    /// 작은 거미(2장 언덕, M4-3): 풀 사이 줄(`Room::webs`, 닿으면 느려진다) 곁에 숨어 있다(자는 동안 숨기 칸). 거리로는 깨지
    /// 않고, 줄에 닿은 플레이어가 `SPIDER_SENSE_R` 안이거나 맞으면 깨어 곧바로 웅크려 뛴다(청설모의 웅크림·뛰기 — 원판).
    Lurker,
    /// 호박벌(2장 언덕의 정예, M4-3): 제 꽃(`Enemy::origin`) 둘레를 난다. 다가오면 돌진(띠)과 꽃가루 구름(원판 — 안에서는 서로
    /// 안 보인다, `World::hazards.pollen`)을 번갈아 한다. 돌진 끝에 꽃줄기에 박혀 `BEE_STUCK`초 어질어질(`State::Down` — 그동안은
    /// 땅에 있어 솟구치기도 닿는다).
    Bumble,
    /// 물방개(2장 물가 숲, M5-3 — `regions.md` "물방개"): 얕은 물 칸(`~`)에 잠겨 있다가(`State::Under` — 등과 눈만, 안 맞는다)
    /// 물을 따라 다가와, 가까우면 웅크려(물속 — 원판 예고) 곁의 땅으로 솟아 덮친다(`Leap` — 솟는 동안도 안 맞는다).
    /// 내려앉으면 버둥대다(`Rest`) 느리게 물로 돌아간다(`Keep` → 가장 가까운 물 칸) — 그동안이 틈. 실제 물방개도 숨을 쉬러 솟고 땅에선 서툴다.
    /// 물속을 치면 물만 튀고, 강타·솟구치기로 물을 치면 놀라 튀어나와 뒤집힌다(`Enemy::splash_by`).
    Diver,
}

pub struct Species {
    pub name: Tr,
    /// 도감: 원래 어떤 이웃이었나, 지금은.
    pub lore: Tr,
    /// 도감: 어떻게 공격하나 / 어떻게 상대하나.
    pub attack: Tr,
    pub tip: Tr,
    pub behavior: Behavior,
    pub hp: i32,
    pub radius: f32,
    /// 걷기(거리 맞추기) 속도.
    pub speed: f32,
    pub damage: i32,
    /// 받는 넉백 배율. 무거우면 작다.
    pub knock_mul: f32,
    /// 돌격·뛰기를 시작하는 거리.
    pub trigger: f32,
    /// 예고(떨림·웅크림·조준) 시간.
    pub windup: f32,
    /// 돌진 속도(돌격형).
    pub dash_speed: f32,
    /// 돌진·체공 시간.
    pub dash_time: f32,
    pub rest: f32,
    pub wall_rest: f32,
    /// 던지기: 유지 거리(가까우면 물러나고 멀면 다가간다), 발사 간격, 탄속.
    pub keep: (f32, f32),
    pub fire_every: f32,
    pub shot_speed: f32,
    /// 뛰어 덮치기: 착지 피해 반지름.
    pub land_radius: f32,
    /// 떨어뜨리는 반딧불(최소, 최대)과 씨앗 확률.
    pub glowbugs: (u32, u32),
    pub seed_chance: f32,
    /// 그림이 없을 때 도형 색, 그림 시트(assets/art/critters.png) 줄.
    pub color: Color,
    pub sheet_row: u32,
}

const BASE: Species = Species {
    name: |s| s.mob_field_mouse,
    lore: |s| s.mob_field_mouse_lore,
    attack: |s| s.mob_field_mouse_atk,
    tip: |s| s.mob_field_mouse_tip,
    behavior: Behavior::Charger,
    hp: 3,
    radius: 6.0,
    speed: 38.0,
    damage: 1,
    knock_mul: 1.0,
    trigger: 75.0,
    windup: 0.45,
    dash_speed: 230.0,
    dash_time: 0.35,
    rest: 0.7,
    wall_rest: 1.1,
    keep: (60.0, 110.0),
    fire_every: 1.6,
    shot_speed: 70.0,
    land_radius: 0.0,
    glowbugs: (1, 2),
    seed_chance: 0.04,
    color: Color::new(0.85, 0.30, 0.30, 1.0),
    sheet_row: 0,
};

pub static FIELD_MOUSE: Species = BASE;

pub static HOUSE_MOUSE: Species = Species {
    name: |s| s.mob_house_mouse,
    lore: |s| s.mob_house_mouse_lore,
    attack: |s| s.mob_house_mouse_atk,
    tip: |s| s.mob_house_mouse_tip,
    hp: 1,
    radius: 4.0,
    speed: 62.0,
    trigger: 42.0,
    windup: 0.25,
    dash_speed: 200.0,
    dash_time: 0.22,
    rest: 0.45,
    wall_rest: 0.8,
    glowbugs: (1, 1),
    seed_chance: 0.015,
    color: Color::new(0.80, 0.62, 0.62, 1.0),
    sheet_row: 1,
    ..BASE
};

pub static SEWER_RAT: Species = Species {
    name: |s| s.mob_sewer_rat,
    lore: |s| s.mob_sewer_rat_lore,
    attack: |s| s.mob_sewer_rat_atk,
    tip: |s| s.mob_sewer_rat_tip,
    hp: 7,
    radius: 8.0,
    speed: 30.0,
    damage: 2,
    knock_mul: 0.45,
    trigger: 90.0,
    windup: 0.7,
    dash_speed: 260.0,
    dash_time: 0.55,
    rest: 1.0,
    wall_rest: 1.6,
    glowbugs: (2, 3),
    seed_chance: 0.15,
    color: Color::new(0.55, 0.35, 0.45, 1.0),
    sheet_row: 2,
    ..BASE
};

pub static CHIPMUNK: Species = Species {
    name: |s| s.mob_chipmunk,
    lore: |s| s.mob_chipmunk_lore,
    attack: |s| s.mob_chipmunk_atk,
    tip: |s| s.mob_chipmunk_tip,
    behavior: Behavior::Shooter,
    hp: 2,
    radius: 6.0,
    speed: 42.0,
    windup: 0.4,
    fire_every: 1.7,
    shot_speed: 72.0,
    glowbugs: (2, 2),
    seed_chance: 0.06,
    color: Color::new(0.60, 0.40, 0.85, 1.0),
    sheet_row: 3,
    ..BASE
};

pub static RED_SQUIRREL: Species = Species {
    name: |s| s.mob_red_squirrel,
    lore: |s| s.mob_red_squirrel_lore,
    attack: |s| s.mob_red_squirrel_atk,
    tip: |s| s.mob_red_squirrel_tip,
    behavior: Behavior::Leaper,
    hp: 3,
    radius: 6.0,
    speed: 55.0,
    trigger: 100.0,
    windup: 0.55,
    dash_time: 0.45,
    rest: 0.8,
    keep: (50.0, 90.0),
    land_radius: 15.0,
    glowbugs: (2, 3),
    seed_chance: 0.075,
    color: Color::new(0.75, 0.42, 0.25, 1.0),
    sheet_row: 4,
    ..BASE
};

pub static DUMMY: Species = Species {
    name: |s| s.mob_dummy,
    lore: |s| s.mob_dummy_lore,
    attack: |s| s.mob_dummy_atk,
    tip: |s| s.mob_dummy_tip,
    behavior: Behavior::Dummy,
    hp: 6,
    radius: 7.0,
    speed: 0.0,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.75, 0.62, 0.40, 1.0),
    sheet_row: 5,
    ..BASE
};

/// 뒤쥐(0146): 실제 뒤쥐(북방짧은꼬리뒤쥐·물뒤쥐)는 침샘의 독으로 지렁이·벌레를 마비시켜 산 채로 저장한다.
/// 물든 뒤쥐는 그 버릇대로 짧게 두 번 문다. 체력 낮고 작아 한 번 맞히면 끝나지만, 쫓아가면 피한다.
pub static SHREW: Species = Species {
    name: |s| s.mob_shrew,
    lore: |s| s.mob_shrew_lore,
    attack: |s| s.mob_shrew_atk,
    tip: |s| s.mob_shrew_tip,
    behavior: Behavior::Darter,
    hp: 2,
    radius: 4.5,
    speed: 66.0,
    knock_mul: 1.1,
    trigger: 55.0,
    windup: 0.22,
    dash_speed: 270.0,
    dash_time: 0.16,
    rest: 0.6,
    wall_rest: 0.8,
    glowbugs: (1, 2),
    seed_chance: 0.03,
    color: Color::new(0.48, 0.40, 0.44, 1.0),
    sheet_row: crate::art::SHREW_ROW,
    ..BASE
};

/// 고슴도치(0146): 위협받으면 등의 고리 근육으로 가시를 세우고 공처럼 말린다(실제 습성, 지렁이·딱정벌레를 먹는다).
/// 손맛: 콩이를 작게 만든 졸개. 말린 공에 발톱은 튕기고, 솟구치기·드릴은 연다. 벽에 박은 뒤가 틈.
pub static HEDGEHOG: Species = Species {
    name: |s| s.mob_hedgehog,
    lore: |s| s.mob_hedgehog_lore,
    attack: |s| s.mob_hedgehog_atk,
    tip: |s| s.mob_hedgehog_tip,
    behavior: Behavior::Roller,
    hp: 5,
    radius: 6.5,
    speed: 30.0,
    knock_mul: 0.6,
    trigger: 95.0,
    windup: 0.6,
    dash_speed: 190.0,
    dash_time: 1.1,
    rest: 0.7,
    wall_rest: 1.8,
    glowbugs: (2, 3),
    seed_chance: 0.075,
    color: Color::new(0.52, 0.44, 0.36, 1.0),
    sheet_row: crate::art::HEDGEHOG_ROW,
    ..BASE
};

/// 두꺼비(0146): 밤에 천천히 다가가 끈끈한 혀로 벌레·지렁이를 잡는다(실제 습성). 느리고 단단하다.
pub static TOAD: Species = Species {
    name: |s| s.mob_toad,
    lore: |s| s.mob_toad_lore,
    attack: |s| s.mob_toad_atk,
    tip: |s| s.mob_toad_tip,
    behavior: Behavior::Tongue,
    hp: 4,
    radius: 6.5,
    speed: 22.0,
    knock_mul: 0.5,
    windup: 0.8, // 0254: 0.55 → 0.8 — 혀 겨눔(띠)이 보이는 시간
    rest: 0.9,
    keep: (36.0, 66.0),
    fire_every: 2.0,
    glowbugs: (2, 3),
    seed_chance: 0.075,
    color: Color::new(0.46, 0.52, 0.34, 1.0),
    sheet_row: crate::art::TOAD_ROW,
    ..BASE
};

/// 박쥐(0146): 깊은 굴의 천장에 매달려 사는 이웃. 물든 박쥐는 날며 맴돌다 내리꽂는다.
pub static BAT: Species = Species {
    name: |s| s.mob_bat,
    lore: |s| s.mob_bat_lore,
    attack: |s| s.mob_bat_atk,
    tip: |s| s.mob_bat_tip,
    behavior: Behavior::Swooper,
    hp: 2,
    radius: 5.0,
    speed: 58.0,
    knock_mul: 1.2,
    windup: 0.45,
    dash_speed: 240.0,
    dash_time: 0.4,
    rest: 0.6,
    wall_rest: 0.9,
    keep: (46.0, 84.0),
    fire_every: 1.8,
    glowbugs: (1, 2),
    seed_chance: 0.05,
    color: Color::new(0.42, 0.34, 0.50, 1.0),
    sheet_row: crate::art::BAT_ROW,
    ..BASE
};

/// 실버섯(0146): 이웃이 아니라 할매의 실이 맺은 버섯(뽕나무버섯류처럼 땅속 균사가 솟아 맺는다, KB animal-behavior). 포자를 터뜨린다.
pub static SPORE_CAP: Species = Species {
    name: |s| s.mob_spore,
    lore: |s| s.mob_spore_lore,
    attack: |s| s.mob_spore_atk,
    tip: |s| s.mob_spore_tip,
    behavior: Behavior::Spore,
    hp: 3,
    radius: 6.0,
    speed: 0.0,
    knock_mul: 0.0,
    trigger: 46.0,
    windup: 0.7,
    rest: 0.8,
    keep: (0.0, 0.0),
    fire_every: 2.6,
    glowbugs: (1, 2),
    seed_chance: 0.06,
    color: Color::new(0.80, 0.74, 0.86, 1.0),
    sheet_row: crate::art::SPORE_ROW,
    ..BASE
};

/// 가재(0275 P4): 물길 굴의 돌 밑에 살던 이웃. 물든 가재는 집게를 들고 다가온다. 단단하고 덜 밀린다.
/// 그림은 나노바나나 원본 → `mobs_ai.py` → `crayfish.png`(32칸, `art::CRAYFISH_ROW`).
pub static CRAYFISH: Species = Species {
    name: |s| s.mob_crayfish,
    lore: |s| s.mob_crayfish_lore,
    attack: |s| s.mob_crayfish_atk,
    tip: |s| s.mob_crayfish_tip,
    behavior: Behavior::Pincer,
    hp: 4,
    radius: 6.5,
    speed: 30.0,
    knock_mul: 0.6,
    trigger: 34.0,
    windup: 0.5,
    dash_speed: 170.0,
    dash_time: 0.16,
    rest: 0.6,
    wall_rest: 0.9,
    glowbugs: (1, 3),
    seed_chance: 0.06,
    color: Color::new(0.72, 0.34, 0.26, 1.0),
    sheet_row: crate::art::CRAYFISH_ROW,
    ..BASE
};

/// 소금쟁이(0275 P4): 물길 굴의 물 위를 걷던 이웃. 물든 소금쟁이는 물결로 밀어낸다. 가볍고 약하다.
/// 그림은 나노바나나 원본 → `mobs_ai.py` → `strider.png`(32칸, `art::STRIDER_ROW`).
pub static STRIDER: Species = Species {
    name: |s| s.mob_strider,
    lore: |s| s.mob_strider_lore,
    attack: |s| s.mob_strider_atk,
    tip: |s| s.mob_strider_tip,
    behavior: Behavior::Skater,
    hp: 3,
    radius: 5.5,
    speed: 22.0,
    knock_mul: 1.3,
    windup: 0.7,
    rest: 0.5,
    keep: (40.0, 80.0),
    fire_every: 2.2,
    glowbugs: (1, 2),
    seed_chance: 0.05,
    color: Color::new(0.30, 0.36, 0.46, 1.0),
    sheet_row: crate::art::STRIDER_ROW,
    ..BASE
};

/// 무무(물든 눈먼 늙은 도롱뇽, 0275 P5). 넷째 길(옆 굴) 끝에서 큰 나무로 가는 샘의 물길을 지켜 왔다. 무겁고 느리지만
/// 미끄러지면 빠르다. 그림은 나노바나나 원본이 오기 전까지 두꺼비 줄을 크게·옅게(`render/actors.rs`, 임시).
pub static MUMU: Species = Species {
    name: |s| s.mob_mumu,
    lore: |s| s.mob_mumu_lore,
    attack: |s| s.mob_mumu_atk,
    tip: |s| s.mob_mumu_tip,
    behavior: Behavior::Mumu,
    hp: 50,
    radius: 11.0,
    speed: 30.0,
    damage: 1,
    knock_mul: 0.12,
    trigger: 100.0,
    windup: 0.75,
    dash_speed: 240.0,
    dash_time: 0.55,
    rest: 0.85,
    wall_rest: 1.6,
    keep: (60.0, 130.0),
    shot_speed: 110.0,
    glowbugs: (16, 18),
    seed_chance: 1.0,
    color: Color::new(0.86, 0.72, 0.74, 1.0),
    sheet_row: crate::art::MUMU_ROW,
    ..BASE
};

/// 들쥐 대장(튜토리얼 보스, docs/decisions/0032). 원래는 들쥐 마을의 대장 보리. 뿌리에 물들어 남쪽 공터를 지킨다.
/// 손맛: 예고가 길고(0.75초) 크게 보이는 대신, 맞아도 공격을 멈추지 않는다. 벽에 박으면 2초 넘게 어질어질(때릴 때).
/// 그림은 40×40 따로(assets/art/chief.png, `bori_ai.py`, 0216). `sheet_row`는 쓰지 않는다.
pub static CHIEF: Species = Species {
    name: |s| s.mob_chief,
    lore: |s| s.mob_chief_lore,
    attack: |s| s.mob_chief_atk,
    tip: |s| s.mob_chief_tip,
    behavior: Behavior::Chief,
    hp: 36,
    radius: 11.0,
    speed: 34.0,
    damage: 1,
    knock_mul: 0.15,
    trigger: 120.0,
    windup: 0.75,
    dash_speed: 250.0,
    dash_time: 0.6,
    rest: 0.9,
    wall_rest: 2.2,
    land_radius: 26.0,
    glowbugs: (12, 14),
    seed_chance: 1.0,
    color: Color::new(0.62, 0.45, 0.36, 1.0),
    sheet_row: 0,
    ..BASE
};

/// 모모(물든 굴토끼, 0029·0046). 첫 길 끝의 보스로 세 번 만난다. 대장보다 가볍고 빠르다: 넉백은 조금 받고,
/// 체공(0.5초)이 길어 착지 자리를 보고 피할 수 있다. 차기는 짧고 빠르다(tuning MOMO_KICK_TIME).
pub static MOMO: Species = Species {
    name: |s| s.mob_momo,
    lore: |s| s.mob_momo_lore,
    attack: |s| s.mob_momo_atk,
    tip: |s| s.mob_momo_tip,
    behavior: Behavior::Momo,
    hp: 28,
    radius: 8.0,
    speed: 50.0,
    damage: 1,
    knock_mul: 0.25,
    trigger: 70.0,
    windup: 0.6,
    dash_speed: 320.0,
    dash_time: 0.5,
    rest: 0.85,
    wall_rest: 1.8,
    land_radius: 20.0,
    glowbugs: (9, 12),
    seed_chance: 1.0,
    color: Color::new(0.55, 0.40, 0.56, 1.0),
    sheet_row: crate::art::MOMO_ROW,
    ..BASE
};

/// 도토(물든 청설모, 0037·0052). 둘째 길 "뿌리 엉킨 곳"의 끝에서 한 번 만난다. 무엇이든 묻고 지킨다.
/// 손맛: 멀리서 던지는 보스. 도토리는 패링으로 되받아쳐 맞힐 수 있다(그게 가장 빠른 길). 뛰기는 청설모 졸개보다 넓게 찍는다.
pub static DOTO: Species = Species {
    name: |s| s.mob_doto,
    lore: |s| s.mob_doto_lore,
    attack: |s| s.mob_doto_atk,
    tip: |s| s.mob_doto_tip,
    behavior: Behavior::Doto,
    hp: 34,
    radius: 8.0,
    speed: 46.0,
    damage: 1,
    knock_mul: 0.25,
    trigger: 80.0,
    windup: 0.55,
    dash_time: 0.5,
    rest: 0.8,
    wall_rest: 1.6,
    keep: (50.0, 110.0),
    shot_speed: 80.0,
    land_radius: 18.0,
    glowbugs: (12, 14),
    seed_chance: 1.0,
    color: Color::new(0.70, 0.40, 0.26, 1.0),
    sheet_row: crate::art::DOTO_ROW,
    ..BASE
};

/// 콩이(물든 세띠아르마딜로, 0037·0054). 셋째 길 끝 "깊은 곳의 문"을 지킨다. 아무도 더 내려가지 못하게 몸을 만다.
/// 손맛: 무겁고 느리게 걷지만 구르면 빠르다. 넉백을 거의 안 받는다. 벽에 다 튕기고 나면 길게 어질어질(때릴 때).
pub static KONGI: Species = Species {
    name: |s| s.mob_kongi,
    lore: |s| s.mob_kongi_lore,
    attack: |s| s.mob_kongi_atk,
    tip: |s| s.mob_kongi_tip,
    behavior: Behavior::Kongi,
    hp: 40,
    radius: 9.0,
    speed: 30.0,
    damage: 1,
    knock_mul: 0.12,
    trigger: 130.0,
    windup: 0.7,
    dash_speed: 230.0,
    dash_time: 2.4,
    rest: 0.8,
    wall_rest: 1.8,
    glowbugs: (14, 16),
    seed_chance: 1.0,
    color: Color::new(0.55, 0.50, 0.46, 1.0),
    sheet_row: crate::art::KONGI_ROW,
    ..BASE
};

/// 토끼풀(물든 어미 굴토끼, 0165). 굴토끼 옛 굴의 끝에서 아기들의 고치를 지킨다. 모모보다 크고 무겁다.
pub static CLOVER: Species = Species {
    name: |s| s.mob_clover,
    lore: |s| s.mob_clover_lore,
    attack: |s| s.mob_clover_atk,
    tip: |s| s.mob_clover_tip,
    behavior: Behavior::Clover,
    hp: 44,
    radius: 10.0,
    speed: 36.0,
    damage: 1,
    knock_mul: 0.15,
    trigger: 90.0,
    windup: 0.5,
    dash_speed: 300.0,
    dash_time: 0.22,
    rest: 0.9,
    wall_rest: 1.6,
    land_radius: 22.0,
    glowbugs: (15, 17),
    seed_chance: 1.0,
    color: Color::new(0.58, 0.46, 0.56, 1.0),
    sheet_row: crate::art::CLOVER_ROW,
    ..BASE
};

/// 황새 두두(2장 P4). 2장의 적은 물들지 않았다 — 도감은 들판의 줄(`FIELD_BESTIARY`, 0481). 그림은 `dudu.png`(64칸, 0338) — 칸 고르기는 `render/actors.rs`의 황새 갈래.
pub static STORK: Species = Species {
    name: |s| s.mob_stork,
    lore: |s| s.mob_stork_lore,
    attack: |s| s.mob_stork_atk,
    tip: |s| s.mob_stork_tip,
    behavior: Behavior::Stork,
    hp: 40,
    radius: 12.0,
    speed: 34.0,
    damage: 1,
    knock_mul: 0.1,
    trigger: 70.0,
    windup: 0.6,
    dash_speed: 320.0,
    dash_time: 0.18,
    rest: 0.7,
    wall_rest: 1.2,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.94, 0.93, 0.90, 1.0),
    sheet_row: crate::art::DUDU_ROW,
    ..BASE
};

/// 비버 다루(2장 물가 숲의 주인, 0373). 둑 목수 — 무겁고 느리고 잘 안 밀린다. 그림은 `daru.png`(48칸).
pub static BEAVER: Species = Species {
    name: |s| s.name_daru,
    lore: |s| s.mob_daru_lore,
    attack: |s| s.mob_daru_atk,
    tip: |s| s.mob_daru_tip,
    behavior: Behavior::Beaver,
    hp: 46,
    radius: 12.0,
    speed: 32.0,
    damage: 1,
    knock_mul: 0.1,
    trigger: 84.0,
    windup: 0.65,
    dash_speed: 260.0,
    dash_time: 0.26,
    rest: 0.75,
    wall_rest: 1.4,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.62, 0.42, 0.26, 1.0),
    sheet_row: crate::art::DARU_ROW,
    ..BASE
};

/// 2장 개미(0337, `regions.md` "개미 — 체력 1, 셋~다섯이 줄지어 온다, 물고 늘어진다(짧은 타), 짧은 띠").
/// 생쥐(대역이었다, 0335)와 같은 작은 돌격이되 더 짧게 문다: 다가오는 거리·돌진 시간이 짧고 쉬기도 짧아 자주 문다.
pub static ANT: Species = Species {
    name: |s| s.mob_ant,
    lore: |s| s.mob_ant_lore,
    attack: |s| s.mob_ant_atk,
    tip: |s| s.mob_ant_tip,
    hp: 1,
    radius: 4.0,
    speed: 54.0,
    trigger: 30.0,
    windup: 0.3,
    dash_speed: 170.0,
    dash_time: 0.16,
    rest: 0.35,
    wall_rest: 0.6,
    glowbugs: (1, 1),
    seed_chance: 0.02,
    color: Color::new(0.62, 0.30, 0.20, 1.0),
    sheet_row: crate::art::ANT_ROW,
    ..BASE
};

/// 2장 풍뎅이(M4-3, `regions.md` "풍뎅이 — 체력 4, 짧은 돌진"): 들쥐보다 느리게 걷고 짧게 돌진한다. 무거워 덜 밀린다.
pub static BEETLE: Species = Species {
    name: |s| s.mob_beetle,
    lore: |s| s.mob_beetle_lore,
    attack: |s| s.mob_beetle_atk,
    tip: |s| s.mob_beetle_tip,
    behavior: Behavior::Beetle,
    hp: 4,
    radius: 6.0,
    speed: 30.0,
    knock_mul: 0.6,
    trigger: 64.0,
    windup: 0.5,
    dash_speed: 210.0,
    dash_time: 0.28,
    rest: 0.8,
    wall_rest: 1.0,
    glowbugs: (1, 2),
    seed_chance: 0.06,
    color: Color::new(0.30, 0.55, 0.40, 1.0),
    sheet_row: crate::art::BEETLE_ROW,
    ..BASE
};

/// 2장 작은 거미(M4-3, `regions.md` "작은 거미 — 체력 2"): 숨었다가 뛴다. 한 번 뛴 뒤에는 청설모처럼 거리를 두고 다시 뛴다.
pub static SPIDER: Species = Species {
    name: |s| s.mob_spider,
    lore: |s| s.mob_spider_lore,
    attack: |s| s.mob_spider_atk,
    tip: |s| s.mob_spider_tip,
    behavior: Behavior::Lurker,
    hp: 2,
    radius: 5.0,
    speed: 46.0,
    trigger: 90.0,
    windup: 0.45,
    dash_time: 0.4,
    rest: 0.6,
    keep: (36.0, 80.0),
    fire_every: 1.8,
    land_radius: 12.0,
    glowbugs: (1, 1),
    seed_chance: 0.04,
    color: Color::new(0.45, 0.38, 0.30, 1.0),
    sheet_row: crate::art::SPIDER_ROW,
    ..BASE
};

/// 2장 호박벌(M4-3, `regions.md` "호박벌(정예) — 체력 12"): 꽃 둘레를 돌다 돌진·꽃가루를 번갈아. 돌진은 길고 빠르다.
pub static BUMBLEBEE: Species = Species {
    name: |s| s.mob_bumblebee,
    lore: |s| s.mob_bumblebee_lore,
    attack: |s| s.mob_bumblebee_atk,
    tip: |s| s.mob_bumblebee_tip,
    behavior: Behavior::Bumble,
    hp: 12,
    radius: 7.0,
    speed: 40.0,
    damage: 1,
    knock_mul: 0.5,
    trigger: 96.0,
    windup: 0.6,
    dash_speed: 250.0,
    dash_time: 0.4,
    rest: 0.5,
    wall_rest: 0.5,
    fire_every: 1.4,
    glowbugs: (4, 6),
    seed_chance: 0.5,
    color: Color::new(0.95, 0.78, 0.25, 1.0),
    sheet_row: crate::art::BUMBLEBEE_ROW,
    ..BASE
};

/// 2장 물방개(M5-3, `regions.md` "물방개 — 체력 3"): 물에서는 `DIVER_SWIM_SPEED`로 헤엄치고 땅에서는 느리다(`speed`).
/// 솟아 덮치는 거리는 거미보다 조금 짧고(`trigger`) 내려앉는 둘레는 같다. 내려앉으면 어디든(물 위여도) `rest`만큼
/// 버둥댄다(땅에선 서툴다 — 그림은 맞음 칸) — 그 뒤 물로 기어간다. 물가에 선 플레이어에게도 틈이 남는다.
pub static DIVING_BEETLE: Species = Species {
    name: |s| s.mob_diving_beetle,
    lore: |s| s.mob_diving_beetle_lore,
    attack: |s| s.mob_diving_beetle_atk,
    tip: |s| s.mob_diving_beetle_tip,
    behavior: Behavior::Diver,
    hp: 3,
    radius: 6.0,
    speed: 22.0,
    trigger: 64.0,
    windup: 0.55,
    dash_time: 0.42,
    rest: 1.5,
    land_radius: 12.0,
    glowbugs: (1, 2),
    seed_chance: 0.05,
    color: Color::new(0.22, 0.30, 0.22, 1.0),
    sheet_row: crate::art::DIVING_BEETLE_ROW,
    ..BASE
};

/// 2장 송충이(0385, `regions.md` 수관 마을 "송충이 떼 — 체력 1, 줄기 속 천장에서 실을 타고 내려온다"): 개미처럼 작은 돌격이되
/// 더 느리고 더 짧게 문다. 지도에 놓인 송충이는 천장에 매달려 자다가(그림은 실에 늘어진 칸) 가까이 오면 떨어진다(`Entry::Drop`).
pub static CATERPILLAR: Species = Species {
    name: |s| s.mob_caterpillar,
    lore: |s| s.mob_caterpillar_lore,
    attack: |s| s.mob_caterpillar_atk,
    tip: |s| s.mob_caterpillar_tip,
    hp: 1,
    radius: 4.0,
    speed: 30.0,
    trigger: 26.0,
    windup: 0.4,
    dash_speed: 140.0,
    dash_time: 0.16,
    rest: 0.5,
    wall_rest: 0.6,
    glowbugs: (1, 1),
    seed_chance: 0.03,
    color: Color::new(0.98, 0.72, 0.28, 1.0),
    sheet_row: crate::art::CATERPILLAR_ROW,
    ..BASE
};

/// 2장 말벌(0385, "체력 3, 난다, 침 돌진(띠), 셋이 번갈아"): 박쥐와 같은 날아 도는 손(`Behavior::Swooper`)이되 더 빠르게
/// 곧게 찌른다. 벽에 박으면 침이 껍질에 박혀 `WASP_STUCK`초(그동안 땅에 있다 — 솟구치기도 닿는다). 번갈아는 월드가(`World::wasp_turns`).
pub static WASP: Species = Species {
    name: |s| s.mob_wasp,
    lore: |s| s.mob_wasp_lore,
    attack: |s| s.mob_wasp_atk,
    tip: |s| s.mob_wasp_tip,
    behavior: Behavior::Swooper,
    hp: 3,
    radius: 5.0,
    speed: 64.0,
    knock_mul: 1.0,
    windup: 0.5,
    dash_speed: 270.0,
    dash_time: 0.42,
    rest: 0.5,
    wall_rest: 0.5,
    keep: (44.0, 80.0),
    fire_every: 1.2,
    glowbugs: (1, 2),
    seed_chance: 0.06,
    color: Color::new(0.96, 0.78, 0.22, 1.0),
    sheet_row: crate::art::WASP_ROW,
    ..BASE
};

/// 까치 내외(2장 수관 마을의 주인, 0409 — `regions.md` "체력 28 + 28"): 가볍고 빠르게 날아 돈다. 둘이 같은 수치, 그림·이름만 다르다
/// (마리 = 쇠고리 목걸이 `mari.png`, 모리 = 병뚜껑 모자 `mori.png`).
pub static MARI: Species = Species {
    name: |s| s.name_mari,
    lore: |s| s.mob_magpies_lore,
    attack: |s| s.mob_magpies_atk,
    tip: |s| s.mob_magpies_tip,
    behavior: Behavior::Magpie,
    hp: 28,
    radius: 9.0,
    speed: 58.0,
    damage: 1,
    knock_mul: 0.25,
    trigger: 150.0,
    windup: 0.62,
    dash_speed: 300.0,
    dash_time: 0.42,
    rest: 0.55,
    wall_rest: 0.9,
    keep: (54.0, 96.0),
    fire_every: 1.4,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.16, 0.18, 0.26, 1.0),
    sheet_row: crate::art::MARI_ROW,
    ..BASE
};

pub static MORI: Species = Species {
    name: |s| s.name_mori,
    sheet_row: crate::art::MORI_ROW,
    ..MARI
};

/// 어치 토리(2장 잊힌 정원의 주인, 0423 — `regions.md` "체력 44"): 까치보다 조금 무겁고 느리게 돈다. 몸은 받은 시트
/// `jay.png`(0485) — 칸 고르기는 `render/jay.rs draw_jay`(날 때의 높이·그림자가 제 것이라 따로 그린다).
pub static JAY: Species = Species {
    name: |s| s.name_tori,
    lore: |s| s.mob_tori_lore,
    attack: |s| s.mob_tori_atk,
    tip: |s| s.mob_tori_tip,
    behavior: Behavior::Jay,
    hp: 44,
    radius: 9.0,
    speed: 52.0,
    damage: 1,
    knock_mul: 0.25,
    trigger: 160.0,
    windup: 0.7,
    dash_speed: 280.0,
    dash_time: 0.45,
    rest: 0.6,
    wall_rest: 0.9,
    keep: (56.0, 100.0),
    fire_every: 1.6,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.82, 0.62, 0.52, 1.0),
    sheet_row: crate::art::JAY_ROW,
    ..BASE
};

/// 2장 하늘소(0385, "체력 6, 뿔로 민다 — 맞으면 3칸 밀린다(벼랑으로), 느리다, 뒤가 약점"): 느리게 돌아서고(`LONGHORN_TURN`)
/// 머리로 짧게 밀어 온다. 민 뒤에는 오래 쉬며 뒤를 드러낸다(그림 칸 8) — 뒤에서 친 타는 `LONGHORN_REAR_MUL`배. 무거워 덜 밀린다.
pub static LONGHORN: Species = Species {
    name: |s| s.mob_longhorn,
    lore: |s| s.mob_longhorn_lore,
    attack: |s| s.mob_longhorn_atk,
    tip: |s| s.mob_longhorn_tip,
    hp: 6,
    radius: 7.0,
    speed: 22.0,
    knock_mul: 0.35,
    trigger: 40.0,
    windup: 0.7,
    dash_speed: 190.0,
    dash_time: 0.26,
    rest: 1.6,
    wall_rest: 1.6,
    glowbugs: (2, 3),
    seed_chance: 0.1,
    color: Color::new(0.20, 0.20, 0.24, 1.0),
    sheet_row: crate::art::LONGHORN_ROW,
    ..BASE
};

/// 민달팽이(2장 잊힌 정원 잡몹, 0422): 느리게 기어 와 짧게 뛰어든다. 기어간 자리에 끈끈한 자국을 `SLIME_TIME` 남긴다 —
/// 밟으면 그물처럼 느려진다(`World::slime_tick`). 몸은 무르지만 길다(체력 5).
pub static SLUG: Species = Species {
    name: |s| s.mob_slug,
    lore: |s| s.mob_slug_lore,
    attack: |s| s.mob_slug_atk,
    tip: |s| s.mob_slug_tip,
    hp: 5,
    radius: 6.0,
    speed: 13.0,
    knock_mul: 0.7,
    trigger: 30.0,
    windup: 0.6,
    dash_speed: 120.0,
    dash_time: 0.22,
    rest: 1.0,
    wall_rest: 1.2,
    glowbugs: (1, 2),
    seed_chance: 0.08,
    color: Color::new(0.62, 0.52, 0.42, 1.0),
    sheet_row: crate::art::SLUG_ROW,
    ..BASE
};

/// 사마귀(2장 잊힌 정원 정예, 0422): 낫을 들고 짧게 두 번 벤다 — 띠 둘이 0.4초 사이(`MANTIS_REAIM`, 둘 다 곧게 와 받아친다),
/// 둘째 베기 뒤엔 뒷걸음질(`State::Flip` — 벽에 박히면 멈칫). 뒤쥐의 두 번 물기와 같은 손(`Behavior::Darter`)을 느리고 무겁게.
pub static MANTIS: Species = Species {
    name: |s| s.mob_mantis,
    lore: |s| s.mob_mantis_lore,
    attack: |s| s.mob_mantis_atk,
    tip: |s| s.mob_mantis_tip,
    behavior: Behavior::Darter,
    hp: 14,
    radius: 7.0,
    speed: 30.0,
    knock_mul: 0.5,
    trigger: 44.0,
    windup: 0.56,
    dash_speed: 240.0,
    dash_time: 0.12,
    rest: 0.8,
    wall_rest: 1.2,
    glowbugs: (3, 4),
    seed_chance: 0.2,
    color: Color::new(0.90, 0.84, 0.88, 1.0),
    sheet_row: crate::art::MANTIS_ROW,
    ..BASE
};

/// 새끼 거미(2장 바람 너머, 0433 · `regions.md` "새끼 거미 — 체력 1, 줄을 타고 내려온다. 털기"): 개미처럼 가볍고 빠르다 —
/// 떼로 와서 걸린 것들의 줄을 다시 감는다. 그림은 `spiderling.png`(털공 하나에 눈 — 칸 8은 실에 매달린 몸).
pub static SPIDERLING: Species = Species {
    name: |s| s.mob_spiderling,
    lore: |s| s.mob_spiderling_lore,
    attack: |s| s.mob_spiderling_atk,
    tip: |s| s.mob_spiderling_tip,
    hp: 1,
    radius: 4.0,
    speed: 58.0,
    trigger: 30.0,
    windup: 0.3,
    dash_speed: 170.0,
    dash_time: 0.14,
    rest: 0.35,
    wall_rest: 0.6,
    glowbugs: (1, 1),
    seed_chance: 0.02,
    color: Color::new(0.86, 0.62, 0.28, 1.0),
    sheet_row: crate::art::SPIDERLING_ROW,
    ..BASE
};

/// 줄지기 거미(2장 바람 너머 정예, 0434 · `regions.md` "줄지기 거미 — 체력 5, 줄을 쏘아 3초 묶는다(띠 — 받아치면 되감긴다)"):
/// 두꺼비 혀의 손(`Behavior::Tongue` — 거리 두기 → 겨눔 띠 → 곧게 뻗는 줄)을 더 멀리(`ROPE_REACH`), 맞으면 다치지 않고
/// 발이 묶인다(`Player::bound`). 받아치면 줄이 되감겨 제가 묶인다(`ROPE_SELF_BIND` 멈칫). 그림은
/// `ropekeeper.png`(등의 줄 타래까지 시트에 — 칸 8은 제 줄에 감긴 몸).
/// 조청 할배(2장 바람 너머의 주인, 0437 — `regions.md` "체력 56"): 무겁고 느리다 — 가운데 섬을 떠나지 않는다(`WARDEN_LEASH`).
/// 몸은 받은 시트 `warden.png`(0485) — 칸 고르기는 `render/warden.rs draw_warden`(꽁무니를 돌려 쏘는 칸이 있어 따로 그린다).
pub static WARDEN: Species = Species {
    name: |s| s.name_warden,
    lore: |s| s.mob_warden_lore,
    attack: |s| s.mob_warden_atk,
    tip: |s| s.mob_warden_tip,
    behavior: Behavior::Warden,
    hp: crate::tuning::WARDEN_HP,
    radius: 12.0,
    speed: 30.0,
    damage: 1,
    knock_mul: 0.15,
    trigger: 220.0,
    windup: 0.8,
    dash_speed: 200.0,
    dash_time: 0.4,
    rest: 0.75,
    wall_rest: 0.9,
    keep: (40.0, 120.0),
    fire_every: 1.5,
    glowbugs: (0, 0),
    seed_chance: 0.0,
    color: Color::new(0.52, 0.40, 0.30, 1.0),
    sheet_row: crate::art::WARDEN_ROW,
    ..BASE
};

pub static ROPEKEEPER: Species = Species {
    name: |s| s.mob_ropekeeper,
    lore: |s| s.mob_ropekeeper_lore,
    attack: |s| s.mob_ropekeeper_atk,
    tip: |s| s.mob_ropekeeper_tip,
    behavior: Behavior::Tongue,
    hp: 5,
    radius: 6.0,
    speed: 26.0,
    knock_mul: 0.6,
    windup: 0.85,
    rest: 1.1,
    keep: (48.0, 86.0),
    fire_every: 2.6,
    glowbugs: (3, 4),
    seed_chance: 0.15,
    color: Color::new(0.86, 0.62, 0.28, 1.0),
    sheet_row: crate::art::ROPEKEEPER_ROW,
    ..BASE
};

/// 도감 순서(허수아비는 빼고).
pub const BESTIARY: [Kind; 18] = [
    Kind::FieldMouse,
    Kind::HouseMouse,
    Kind::SewerRat,
    Kind::Chipmunk,
    Kind::RedSquirrel,
    Kind::Shrew,
    Kind::Hedgehog,
    Kind::Toad,
    Kind::Bat,
    Kind::SporeCap,
    Kind::Crayfish,
    Kind::Strider,
    Kind::Chief,
    Kind::Momo,
    Kind::Doto,
    Kind::Kongi,
    Kind::Clover,
    Kind::Mumu,
];

/// 2장 도감(0481): 뿌리 문이 열린 기록에서만 1장 줄 뒤에 붙는다. 지역을 걷는 차례 — 잡몹, 그 지역의 주인. 까치 내외는 한 줄
/// (마리로 센다 — 이름은 `dex_name`). `BESTIARY`와 나눠 둔다: 1장 발자국 "도감"·업적 `ACH_BESTIARY`가 세는 것은 1장의 열여덟이다.
pub const FIELD_BESTIARY: [Kind; 17] = [
    Kind::Ant,
    Kind::Beetle,
    Kind::Spider,
    Kind::Bumblebee,
    Kind::Stork,
    Kind::DivingBeetle,
    Kind::Beaver,
    Kind::Caterpillar,
    Kind::Wasp,
    Kind::Longhorn,
    Kind::Mari,
    Kind::Slug,
    Kind::Mantis,
    Kind::Jay,
    Kind::Spiderling,
    Kind::Ropekeeper,
    Kind::Warden,
];

/// 지금 기록의 도감 줄 수(`field` = 2장이 열렸나).
pub fn dex_len(field: bool) -> usize {
    BESTIARY.len() + if field { FIELD_BESTIARY.len() } else { 0 }
}

/// 도감의 i째 줄: 1장 뒤에 2장.
pub fn dex(i: usize) -> Kind {
    match i.checked_sub(BESTIARY.len()) {
        None => BESTIARY[i],
        Some(j) => FIELD_BESTIARY[j.min(FIELD_BESTIARY.len() - 1)],
    }
}

/// 이긴 뒤에 부르는 이름(꿈 고르기·꿈속의 막대): 까치 내외는 둘을 함께, 황새는 라미가 지어 준 "두두".
pub fn known_name(kind: Kind) -> Tr {
    match kind {
        Kind::Mari => |s| s.name_magpies,
        Kind::Stork => |s| s.name_dudu,
        _ => of(kind).name,
    }
}

/// 도감에 서는 이름. 도감은 만나자마자 열리니 황새는 이름을 지어 주기 전(H-6 전)엔 "황새"로 둔다.
pub fn dex_name(kind: Kind, p: &crate::profile::Profile) -> Tr {
    match kind {
        Kind::Stork if !crate::ventures::done(p, "stork") => of(kind).name,
        _ => known_name(kind),
    }
}

pub fn of(kind: Kind) -> &'static Species {
    match kind {
        Kind::FieldMouse => &FIELD_MOUSE,
        Kind::HouseMouse => &HOUSE_MOUSE,
        Kind::SewerRat => &SEWER_RAT,
        Kind::Chipmunk => &CHIPMUNK,
        Kind::RedSquirrel => &RED_SQUIRREL,
        Kind::Shrew => &SHREW,
        Kind::Hedgehog => &HEDGEHOG,
        Kind::Toad => &TOAD,
        Kind::Bat => &BAT,
        Kind::SporeCap => &SPORE_CAP,
        Kind::Crayfish => &CRAYFISH,
        Kind::Strider => &STRIDER,
        Kind::Dummy => &DUMMY,
        Kind::Chief => &CHIEF,
        Kind::Momo => &MOMO,
        Kind::Doto => &DOTO,
        Kind::Kongi => &KONGI,
        Kind::Clover => &CLOVER,
        Kind::Mumu => &MUMU,
        Kind::Stork => &STORK,
        Kind::Beaver => &BEAVER,
        Kind::Ant => &ANT,
        Kind::Beetle => &BEETLE,
        Kind::Spider => &SPIDER,
        Kind::Bumblebee => &BUMBLEBEE,
        Kind::DivingBeetle => &DIVING_BEETLE,
        Kind::Caterpillar => &CATERPILLAR,
        Kind::Wasp => &WASP,
        Kind::Longhorn => &LONGHORN,
        Kind::Slug => &SLUG,
        Kind::Mantis => &MANTIS,
        Kind::Mari => &MARI,
        Kind::Mori => &MORI,
        Kind::Jay => &JAY,
        Kind::Warden => &WARDEN,
        Kind::Spiderling => &SPIDERLING,
        Kind::Ropekeeper => &ROPEKEEPER,
    }
}

/// 잡몹 뽑기: `r`은 0..1 난수, `depth`가 깊을수록 시궁쥐·청설모가 늘어난다. 쥐가 주로 나온다.
/// 바이옴마다 대표 적이 섞인다(0146): 들판 = 뒤쥐·고슴도치, 뿌리 = 두꺼비(+ 뒤쥐·고슴도치·실버섯 조금), 심층 = 박쥐·실버섯.
pub fn roll(r: f32, depth: u32, biome: crate::biome::Biome) -> Kind {
    use crate::biome::Biome;
    let d = depth.min(4) as f32;
    let table: Vec<(Kind, f32)> = match biome {
        Biome::Meadow => vec![
            (Kind::FieldMouse, 36.0 - d * 4.0),
            (Kind::HouseMouse, 16.0),
            (Kind::SewerRat, 6.0 + d * 3.0),
            (Kind::Chipmunk, 18.0),
            (Kind::RedSquirrel, 9.0 + d * 2.0),
            (Kind::Shrew, 10.0),
            (Kind::Hedgehog, 4.0 + d * 2.0),
        ],
        Biome::Roots => vec![
            (Kind::FieldMouse, 26.0 - d * 2.0),
            (Kind::HouseMouse, 12.0),
            (Kind::SewerRat, 10.0 + d * 3.0),
            (Kind::Chipmunk, 12.0),
            (Kind::RedSquirrel, 9.0 + d * 2.0),
            (Kind::Shrew, 8.0),
            (Kind::Hedgehog, 6.0 + d * 2.0),
            (Kind::Toad, 10.0 + d),
            (Kind::SporeCap, 3.0),
        ],
        Biome::Deep => vec![
            (Kind::FieldMouse, 16.0),
            (Kind::HouseMouse, 8.0),
            (Kind::SewerRat, 14.0 + d * 3.0),
            (Kind::Chipmunk, 6.0),
            (Kind::RedSquirrel, 8.0),
            (Kind::Hedgehog, 4.0),
            (Kind::Toad, 6.0),
            (Kind::Bat, 14.0 + d * 2.0),
            (Kind::SporeCap, 10.0 + d * 2.0),
        ],
        // 흰 실 굴(0165): 새 잡몹 없이 섞는다. 실버섯(할매의 균사)과 박쥐가 대표.
        Biome::Silk => vec![
            (Kind::FieldMouse, 10.0),
            (Kind::SewerRat, 14.0 + d * 3.0),
            (Kind::Shrew, 10.0),
            (Kind::Hedgehog, 6.0),
            (Kind::Toad, 6.0),
            (Kind::Bat, 16.0 + d * 2.0),
            (Kind::SporeCap, 16.0 + d * 2.0),
        ],
        // 물길 굴(0275): 가재·소금쟁이(P4)가 대표, 물가에 사는 두꺼비·시궁쥐·박쥐가 섞인다.
        Biome::Water => vec![
            (Kind::FieldMouse, 8.0),
            (Kind::SewerRat, 10.0 + d * 2.0),
            (Kind::Shrew, 6.0),
            (Kind::Toad, 14.0 + d * 2.0),
            (Kind::Bat, 8.0 + d),
            (Kind::SporeCap, 3.0),
            (Kind::Crayfish, 18.0 + d * 2.0),
            (Kind::Strider, 14.0 + d * 2.0),
        ],
        // 나무 속 굴(0456): 수관의 잡몹 셋(송충이·말벌·하늘소, 0386)이 대표, 나무를 타는 다람쥐·청설모와 줄기 속 박쥐가 섞인다.
        Biome::Wood => vec![
            (Kind::FieldMouse, 8.0),
            (Kind::Chipmunk, 10.0),
            (Kind::RedSquirrel, 10.0 + d),
            (Kind::Bat, 10.0 + d),
            (Kind::Caterpillar, 18.0 + d * 2.0),
            (Kind::Wasp, 12.0 + d * 2.0),
            (Kind::Longhorn, 8.0 + d * 2.0),
        ],
        // 돌담 굴(0461): 정원의 잡몹 둘(민달팽이·사마귀, 0422)이 대표, 돌 틈에 사는 풍뎅이·뒤쥐·고슴도치가 섞인다.
        // 사마귀는 정원에서 정예라 적게, 깊을수록 조금 늘어난다. 작은 거미는 넣지 않는다 — 줄에 닿아야 깨는데 굴엔 줄이 없다.
        Biome::Wall => vec![
            (Kind::FieldMouse, 10.0),
            (Kind::Shrew, 10.0),
            (Kind::Hedgehog, 6.0 + d),
            (Kind::Beetle, 14.0 + d * 2.0),
            (Kind::Slug, 20.0 + d * 2.0),
            (Kind::Mantis, 4.0 + d * 1.5),
        ],
    };
    let total: f32 = table.iter().map(|e| e.1).sum();
    let mut x = r.clamp(0.0, 0.9999) * total;
    for (k, w) in table {
        if x < w {
            return k;
        }
        x -= w;
    }
    Kind::FieldMouse
}

/// 방 하나의 무리(0257, 사장 "방들이 너무 반복되는 느낌"): 한 마리씩 따로 뽑으면 방마다 "쥐 몇 마리"가 되어 먼저 칠 것을
/// 고를 일이 없었다. 지대마다 손으로 짠 무리 — `core`는 꼭 나오고(앞에서부터), 나머지 자리는 `fill`에서(비면 `roll`).
/// 짜임마다 먼저 풀 문제가 하나씩: 두꺼비 진지(혀를 피해 뒷줄로), 가시 성벽(강공격으로 연다), 하늘 습격(솟구치기가 안 닿는다) ….
pub struct Squad {
    /// 나오는 지대.
    pub biomes: &'static [crate::biome::Biome],
    /// 이 깊이(굴 깊이 + 둥지 덤)부터.
    pub min_depth: u32,
    pub weight: f32,
    pub core: &'static [Kind],
    pub fill: &'static [Kind],
}

/// 지대마다의 무리 줄. 지대 표(`roll`)에 없는 종은 그 지대 무리에 넣지 않는다.
pub const SQUADS: &[Squad] = {
    use crate::biome::Biome::{Deep, Meadow, Roots, Silk, Wall, Water, Wood};
    use Kind::*;
    &[
        // 섞인 무리: 예전처럼 한 마리씩 지대 표에서.
        Squad {
            biomes: &[Meadow, Roots, Deep, Silk, Water, Wood, Wall],
            min_depth: 0,
            weight: 2.0,
            core: &[],
            fill: &[],
        },
        // 쥐 떼: 시궁쥐가 앞장서고 들쥐·생쥐가 몰려온다.
        Squad {
            biomes: &[Meadow, Roots, Deep],
            min_depth: 0,
            weight: 3.0,
            core: &[SewerRat],
            fill: &[FieldMouse, HouseMouse],
        },
        // 도토리 진지: 다람쥐 둘이 뒤에서 던지고 앞을 막는다.
        Squad {
            biomes: &[Meadow, Roots],
            min_depth: 0,
            weight: 2.0,
            core: &[Chipmunk, Chipmunk],
            fill: &[FieldMouse, Shrew],
        },
        // 덮치기: 청설모가 뛰어 내려앉는 사이 쥐가 몰려온다.
        Squad {
            biomes: &[Meadow, Roots, Deep],
            min_depth: 0,
            weight: 2.0,
            core: &[RedSquirrel],
            fill: &[FieldMouse, HouseMouse],
        },
        // 가시 성벽: 고슴도치가 굴러 오고 다람쥐가 그 뒤에서 던진다.
        Squad {
            biomes: &[Meadow, Roots, Deep],
            min_depth: 1,
            weight: 1.5,
            core: &[Hedgehog],
            fill: &[Chipmunk, FieldMouse],
        },
        // 뒤쥐 사냥: 빠르게 두 번 무는 뒤쥐 둘.
        Squad {
            biomes: &[Meadow, Roots, Silk, Water],
            min_depth: 0,
            weight: 1.5,
            core: &[Shrew, Shrew],
            fill: &[FieldMouse],
        },
        // 두꺼비 진지: 혀 둘이 뒷줄, 앞은 쥐.
        Squad {
            biomes: &[Roots, Deep, Silk, Water],
            min_depth: 0,
            weight: 2.0,
            core: &[Toad, Toad],
            fill: &[FieldMouse, FieldMouse, SewerRat],
        },
        // 독 안개: 실버섯 둘 사이로 쥐가 몰아넣는다.
        Squad {
            biomes: &[Roots, Deep, Silk],
            min_depth: 1,
            weight: 1.5,
            core: &[SporeCap, SporeCap],
            fill: &[SewerRat, FieldMouse],
        },
        // 하늘 습격: 박쥐 둘(솟구치기가 안 닿는다) + 땅의 쥐.
        Squad {
            biomes: &[Deep, Silk, Water],
            min_depth: 0,
            weight: 2.5,
            core: &[Bat, Bat],
            fill: &[FieldMouse, SewerRat],
        },
        // 시궁쥐 굴: 단단한 시궁쥐 둘, 들쥐나 뒤의 두꺼비.
        Squad {
            biomes: &[Deep, Silk, Water],
            min_depth: 0,
            weight: 2.0,
            core: &[SewerRat, SewerRat],
            fill: &[FieldMouse, Toad],
        },
        // 가재 둑(0275 P4): 가재 둘이 집게를 들고 앞에, 소금쟁이가 물 위에서 물결로 민다 — 물결에 밀려 가재 앞으로.
        Squad {
            biomes: &[Water],
            min_depth: 0,
            weight: 3.0,
            core: &[Crayfish, Crayfish],
            fill: &[Strider, FieldMouse],
        },
        // 물 위의 무리(0275 P4): 소금쟁이 둘이 물결을 엇갈려 보내고, 앞은 시궁쥐가 막는다.
        Squad {
            biomes: &[Water],
            min_depth: 0,
            weight: 2.5,
            core: &[Strider, Strider],
            fill: &[SewerRat, Crayfish],
        },
        // 물가 매복(0275 P4): 두꺼비 혀 + 가재 집게, 둘 다 곧게 온다(받아치기 연습).
        Squad {
            biomes: &[Water],
            min_depth: 1,
            weight: 1.5,
            core: &[Toad, Crayfish],
            fill: &[Crayfish, Shrew],
        },
        // 말벌 둥지(0456): 셋이 번갈아 찌르고(`World::wasp_turns`) 발밑엔 송충이.
        Squad {
            biomes: &[Wood],
            min_depth: 0,
            weight: 2.5,
            core: &[Wasp, Wasp, Wasp],
            fill: &[Caterpillar],
        },
        // 하늘소 앞장(0456): 느리게 돌아 들이받는 하늘소 뒤로 송충이가 따라온다 — 등을 잡으려면 송충이를 먼저.
        Squad {
            biomes: &[Wood],
            min_depth: 0,
            weight: 2.5,
            core: &[Longhorn],
            fill: &[Caterpillar, Caterpillar, FieldMouse],
        },
        // 송충이 떼(0456): 천천히 몰려오는 셋, 위에서 박쥐.
        Squad {
            biomes: &[Wood],
            min_depth: 0,
            weight: 2.0,
            core: &[Caterpillar, Caterpillar, Caterpillar],
            fill: &[Bat],
        },
        // 나무 타는 것들(0456): 청설모가 뛰어 내려앉고 다람쥐가 뒤에서 던진다.
        Squad {
            biomes: &[Wood],
            min_depth: 0,
            weight: 2.0,
            core: &[RedSquirrel, Chipmunk],
            fill: &[Caterpillar, FieldMouse],
        },
        // 위아래로(0456): 박쥐가 내리꽂고 말벌이 찌른다 — 솟구치기가 둘 다 안 닿는다.
        Squad {
            biomes: &[Wood],
            min_depth: 1,
            weight: 1.5,
            core: &[Bat, Wasp],
            fill: &[Caterpillar],
        },
        // 끈끈한 바닥(0461): 민달팽이 둘이 자국을 깔고 풍뎅이가 그 위로 밀고 온다 — 느려진 채 앞을 피해 옆을 잡아야 한다.
        Squad {
            biomes: &[Wall],
            min_depth: 0,
            weight: 2.5,
            core: &[Slug, Slug],
            fill: &[Beetle],
        },
        // 사마귀 매복(0461): 두 칼의 사마귀 하나 곁에 민달팽이 — 자국을 밟으면 둘째 칼을 못 피한다. 자국부터 비켜 선다.
        Squad {
            biomes: &[Wall],
            min_depth: 0,
            weight: 2.0,
            core: &[Mantis],
            fill: &[Slug, Slug],
        },
        // 돌 틈의 성벽(0461): 풍뎅이 둘의 앞은 발톱을 튕긴다 — 뒤집거나 둘러 가고, 뒤쥐가 그 사이로 파고든다.
        Squad {
            biomes: &[Wall],
            min_depth: 0,
            weight: 2.0,
            core: &[Beetle, Beetle],
            fill: &[Shrew],
        },
        // 가시와 껍데기(0461): 고슴도치와 풍뎅이 — 둘 다 그냥 치면 안 되는 몸, 강공격·뒤집기로 연다.
        Squad {
            biomes: &[Wall],
            min_depth: 0,
            weight: 1.5,
            core: &[Hedgehog, Beetle],
            fill: &[FieldMouse, Slug],
        },
        // 칼 둘(0461): 깊은 방에서 사마귀 둘 — 한쪽의 둘째 칼을 받아치는 사이 다른 쪽이 온다.
        Squad {
            biomes: &[Wall],
            min_depth: 2,
            weight: 1.0,
            core: &[Mantis, Mantis],
            fill: &[Slug],
        },
        // 박쥐와 버섯: 위에서 내리꽂고 아래는 포자.
        Squad {
            biomes: &[Deep, Silk],
            min_depth: 1,
            weight: 1.5,
            core: &[Bat, SporeCap],
            fill: &[FieldMouse],
        },
    ]
};

/// 무리 하나를 고른다(`r`은 0..1). 지대·깊이에 맞는 줄 가운데 무게대로.
pub fn squad(r: f32, depth: u32, biome: crate::biome::Biome) -> &'static Squad {
    let ok = |q: &&Squad| q.biomes.contains(&biome) && depth >= q.min_depth;
    let total: f32 = SQUADS.iter().filter(ok).map(|q| q.weight).sum();
    let mut x = r.clamp(0.0, 0.9999) * total;
    for q in SQUADS.iter().filter(ok) {
        if x < q.weight {
            return q;
        }
        x -= q.weight;
    }
    &SQUADS[0]
}

impl Squad {
    /// `n`마리: 앞자리는 `core`, 나머지는 `fill`(비면 지대 표). `roll`은 0..1 난수.
    pub fn members(
        &self,
        n: usize,
        mut roll_unit: impl FnMut() -> f32,
        depth: u32,
        biome: crate::biome::Biome,
    ) -> Vec<Kind> {
        (0..n)
            .map(|i| {
                if let Some(k) = self.core.get(i) {
                    *k
                } else if self.fill.is_empty() {
                    roll(roll_unit(), depth, biome)
                } else {
                    self.fill
                        [((roll_unit() * self.fill.len() as f32) as usize).min(self.fill.len() - 1)]
                }
            })
            .collect()
    }
}

/// 뒷줄에 서는 종(0257): 던지기·혀·포자. 방에 놓을 때 들어오는 문에서 먼 자리를 먼저 차지한다.
pub fn back_row(kind: Kind) -> bool {
    matches!(
        of(kind).behavior,
        Behavior::Shooter | Behavior::Tongue | Behavior::Spore
    )
}

/// 한 자리에 놓을 때의 위치들(생쥐는 셋이 둘러서 떼로).
pub fn pack_offsets(kind: Kind) -> Vec<macroquad::prelude::Vec2> {
    use macroquad::prelude::*;
    if kind == Kind::HouseMouse {
        (0..3)
            .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 3.0) * 10.0)
            .collect()
    } else {
        vec![Vec2::ZERO]
    }
}

/// 도감용 말: (체력, 힘, 빠르기). 숫자를 보이지 않고 종끼리 비교되는 말로.
pub fn words(s: &Species) -> (Tr, Tr, Tr) {
    let hp: Tr = match s.hp {
        ..=1 => |s| s.w_hp_1,
        2..=3 => |s| s.w_hp_2,
        4..=5 => |s| s.w_hp_3,
        _ => |s| s.w_hp_4,
    };
    let power: Tr = match s.damage {
        ..=1 => |s| s.w_pow_1,
        _ => |s| s.w_pow_2,
    };
    // 빠르기: 걷는 속도(쫓아오는 느낌). 돌진·뛰기는 "공격" 글이 말한다.
    let speed: Tr = match s.speed {
        x if x < 35.0 => |s| s.w_spd_1,
        x if x < 45.0 => |s| s.w_spd_2,
        x if x < 60.0 => |s| s.w_spd_3,
        _ => |s| s.w_spd_4,
    };
    (hp, power, speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 황새의 이름은 H-6에서 지어 준다: 싸우는 동안(도감은 만나자마자 열린다)엔 "황새", 사건이 끝나면 "두두".
    #[test]
    fn the_stork_is_called_dudu_only_after_it_is_named() {
        use crate::ventures;
        let ko = &crate::i18n::KO;
        let row = crate::dream::KEEPERS
            .iter()
            .find(|k| k.kind == Kind::Stork)
            .unwrap();
        let mut p = row.story();
        assert_eq!(ventures::stage(&p, "stork"), ventures::Stage::Doing);
        assert_eq!(dex_name(Kind::Stork, &p)(ko), ko.mob_stork);
        ventures::finish(&mut p, ventures::get("stork").unwrap());
        assert_eq!(dex_name(Kind::Stork, &p)(ko), ko.name_dudu);
        assert!(ko.hill6_11.contains(ko.name_dudu), "장면이 지어 주는 이름");
    }

    #[test]
    fn rolls_are_mostly_rats() {
        let n = 1000;
        let rats = (0..n)
            .map(|i| roll(i as f32 / n as f32, 0, crate::biome::Biome::Meadow))
            .filter(|k| matches!(k, Kind::FieldMouse | Kind::HouseMouse | Kind::SewerRat))
            .count();
        assert!(rats * 2 > n, "쥐가 절반을 넘어야 한다: {rats}");
    }

    /// 무리 표(0257): 무리의 종은 모두 그 지대 뽑기 표(`roll`)에 있는 종이고, 지대마다 고를 무리가 셋 넘는다.
    #[test]
    fn squads_use_only_their_biome_mobs() {
        use crate::biome::Biome;
        for b in [
            Biome::Meadow,
            Biome::Roots,
            Biome::Deep,
            Biome::Silk,
            Biome::Water,
            Biome::Wood,
            Biome::Wall,
        ] {
            let table: Vec<Kind> = (0..4000).map(|i| roll(i as f32 / 4000.0, 4, b)).collect();
            let mine: Vec<&Squad> = SQUADS.iter().filter(|q| q.biomes.contains(&b)).collect();
            assert!(mine.len() > 3, "{b:?} 무리 {}", mine.len());
            for q in mine {
                for k in q.core.iter().chain(q.fill) {
                    assert!(table.contains(k), "{b:?}에 없는 {k:?}");
                }
            }
            let picked: std::collections::HashSet<*const Squad> = (0..200)
                .map(|i| squad(i as f32 / 200.0, 2, b) as *const Squad)
                .collect();
            assert!(picked.len() > 3, "{b:?}: 여러 무리가 나온다");
        }
    }

    /// 바이옴마다 대표 적(0146): 들판엔 박쥐·실버섯이 없고, 심층엔 박쥐·실버섯이 나오며 쥐도 남는다.
    #[test]
    fn each_biome_has_its_own_mobs() {
        use crate::biome::Biome;
        let n = 2000;
        let kinds =
            |b: Biome| -> Vec<Kind> { (0..n).map(|i| roll(i as f32 / n as f32, 2, b)).collect() };
        let meadow = kinds(Biome::Meadow);
        assert!(!meadow
            .iter()
            .any(|k| matches!(k, Kind::Bat | Kind::SporeCap | Kind::Toad)));
        assert!(meadow.contains(&Kind::Shrew) && meadow.contains(&Kind::Hedgehog));
        let roots = kinds(Biome::Roots);
        assert!(roots.contains(&Kind::Toad) && !roots.contains(&Kind::Bat));
        let deep = kinds(Biome::Deep);
        assert!(deep.contains(&Kind::Bat) && deep.contains(&Kind::SporeCap));
        let rats = deep
            .iter()
            .filter(|k| matches!(k, Kind::FieldMouse | Kind::HouseMouse | Kind::SewerRat))
            .count();
        assert!(rats * 3 > n, "심층에도 쥐가 남는다: {rats}");
    }

    #[test]
    fn words_tell_species_apart() {
        let tough = words(&SEWER_RAT);
        let weak = words(&HOUSE_MOUSE);
        let s = &crate::i18n::KO;
        assert_ne!((tough.0)(s), (weak.0)(s), "체력 말이 달라야 한다");
        assert_ne!((tough.1)(s), (weak.1)(s), "힘 말이 달라야 한다");
        for k in BESTIARY {
            assert!(of(k).hp > 0 && of(k).radius > 0.0);
        }
    }

    /// 도감(0481): 2장 줄은 제 글을 가졌고(들쥐 글을 물려받지 않는다) 1장 줄과 겹치지 않는다. 1장만 연 기록은 줄 수가 그대로다.
    #[test]
    fn field_bestiary_has_its_own_words() {
        assert_eq!(dex_len(false), BESTIARY.len());
        let s = &crate::i18n::KO;
        let mut lores = std::collections::HashSet::new();
        for i in 0..dex_len(true) {
            let sp = of(dex(i));
            assert!(lores.insert((sp.lore)(s)), "{:?}: 이야기가 겹친다", dex(i));
            if dex(i) != Kind::FieldMouse {
                assert_ne!((sp.attack)(s), (FIELD_MOUSE.attack)(s), "{:?}", dex(i));
                assert_ne!((sp.tip)(s), (FIELD_MOUSE.tip)(s), "{:?}", dex(i));
            }
        }
        assert_eq!(lores.len(), dex_len(true));
    }
}
