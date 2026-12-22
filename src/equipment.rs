//! 장비: 캐릭터마다 쓸 수 있는 무기 종류가 다르다(docs/decisions/0011).
//! 두더지 Naïl은 발톱만, 굴토끼 모모는 뒷발만(docs/decisions/0056). 캐릭터마다 회피·특기도 다르다(player.rs).
//! 다른 캐릭터(보스 → 동료 → 플레이어블, 0003)는 자기 무기 종류를 갖는다.
//!
//! 능력치(docs/decisions/0017): 기본값 + 장신구(2칸, 아무 캐릭터나) + 뿌리 심장(최대 체력 영구 +1).
//! 플레이어 코드는 `Stats`만 본다. 무기는 콤보 모양(moveset), 장신구는 수치 보정.

use macroquad::color::Color;

use crate::i18n::Tr;
use crate::moveset::{self, Moveset};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Character {
    #[default]
    Mole,
    /// 돌아온 모모(0046) → 플레이어블(0056): 발차기 3연타, 회피 = 깡충(공중 무적), 특기 = 이어 뛰기(기 게이지).
    Momo,
    /// 돌아온 도토(0052) → 플레이어블(0195): 도토리 던지기 3타, 회피 = 뒤로 뛰기(공중 무적), 특기 = 도토리 묻기.
    Doto,
    /// 돌아온 콩이(0054) → 플레이어블(0372): 머리 방패 박치기 3타, 회피 = 웅크리기(말린 등딱지에 튕긴다), 특기 = 굴러 박기.
    Kongi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Claw,
    Kick,
    /// 도토의 던지는 도토리(0195).
    Acorn,
    /// 콩이의 머리 방패 박치기(0372): 머리에 쓰는 것(투구·머리띠)이 무기다.
    Bash,
}

impl Character {
    pub fn name(self) -> &'static str {
        (self.def().name)(crate::i18n::s())
    }

    pub fn weapon_kind(self) -> WeaponKind {
        self.def().weapon_kind
    }

    /// 필살기 게이지의 종류. 두더지는 분노(맞히면 찬다), 모모는 기(氣).
    pub fn gauge(self) -> Gauge {
        self.def().gauge
    }

    /// 처음 들고 시작하는 무기(WEAPONS 번호).
    pub fn starting_weapon(self) -> usize {
        self.def().starting_weapon
    }
}

/// 필살기 게이지. 채우는 규칙은 지금 모두 "맞히면 찬다"(tuning SP_*). 이름·색만 다르다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gauge {
    Rage,
    Ki,
    /// 도토(0195): 볼주머니에 모은 도토리.
    Acorn,
    /// 콩이(0372): 버팀 — 맞히면, 그리고 말린 등딱지에 튕겨 내면 찬다.
    Grit,
}

impl Gauge {
    pub fn name(self) -> Tr {
        match self {
            Gauge::Rage => |s| s.gauge_rage,
            Gauge::Ki => |s| s.gauge_ki,
            Gauge::Acorn => |s| s.gauge_acorn,
            Gauge::Grit => |s| s.gauge_grit,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Gauge::Rage => Color::new(1.0, 0.55, 0.22, 1.0),
            Gauge::Ki => Color::new(0.45, 0.80, 1.0, 1.0),
            Gauge::Acorn => Color::new(0.90, 0.66, 0.30, 1.0),
            Gauge::Grit => Color::new(0.62, 0.86, 0.78, 1.0),
        }
    }
}

pub struct Weapon {
    pub name: Tr,
    pub desc: Tr,
    pub kind: WeaponKind,
    pub moveset: &'static Moveset,
    /// 가방 칸 아이콘 색.
    pub color: Color,
    /// 가졌는지 남는 기록 깃발(0246). 있으면 그 캐릭터의 런마다 가방에 들고 간다. None = 처음부터 든 무기.
    pub key: Option<&'static str>,
    /// 길의 상자·쉼터 가게에서 나온다(아직 없으면, 0246).
    pub found_on_road: bool,
}

/// 새싹 발톱(수수가 만들어 준다, 0053). `WEAPONS` 번호.
pub const SPROUT_CLAW: usize = 0;
/// 바위 발톱(콩이가 준다, 0054).
pub const STONE_CLAW: usize = 2;
/// 독 발톱(예전 무기, 0052). 지금은 Naïl의 고유 재주라(0247) 어디서도 주지 않는다 — 번호만 남는다.
/// 개발 판의 "무기 다 주기"·"바닥에 무기 다 놓기"가 이 줄을 건너뛴다.
pub const VENOM_CLAW: usize = 3;
/// 도토의 도토리(0195).
pub const ACORN: usize = 5;
/// 모모 무기(0246 → 0266): 가시덩굴 각반(길에서)·조약돌 덧신(콩이)·꽃잎 발목끈(저널)·새싹 짚신(수수, `SANDALS`).
/// 길에서 찾는 둘(`BRIAR`·`PINECONE`)은 표의 `found_on_road`로 고르니 이름은 시험만 쓴다.
#[cfg_attr(not(test), allow(dead_code))]
pub const BRIAR: usize = 6;
pub const PEBBLE: usize = 7;
pub const PETAL: usize = 8;
/// 도토 무기(0246 → 0266): 솔방울(길에서)·호두(콩이 — 예전엔 수수)·밤송이(저널)·해바라기씨(수수, `SEEDS`).
#[cfg_attr(not(test), allow(dead_code))]
pub const PINECONE: usize = 9;
pub const WALNUT: usize = 10;
pub const CHESTNUT: usize = 11;
/// Naïl의 길 무기(0251): 딱정벌레 발톱. 표의 `found_on_road`로 고르니 이름은 시험만 쓴다.
#[cfg_attr(not(test), allow(dead_code))]
pub const BEETLE: usize = 12;
/// 수수가 주는 가벼운 무기(0266): 모모 새싹 짚신·도토 해바라기씨. Naïl의 새싹 발톱과 같은 자리.
pub const SANDALS: usize = 13;
pub const SEEDS: usize = 14;
/// 콩이의 시작 무기(0372): 나무껍질 투구.
pub const BARK: usize = 15;
/// 콩이 무기(0372, 0266의 틀): 새싹 머리띠(수수)·달팽이 투구(길에서)·돌 투구(Naïl — 바위 발톱의 답례)·버섯갓 투구(저널).
pub const BAND: usize = 16;
#[cfg_attr(not(test), allow(dead_code))]
pub const SNAIL: usize = 17;
pub const HELM: usize = 18;
pub const CAP: usize = 19;

/// 언덕의 무기 셋(0358): 잔가지 발톱·황새 깃 각반·도꼬마리. 주는 곳은 `hill_weapon`.
/// 번호는 1.0.x로 먼저 나가는 콩이 무기(15~19) 뒤 — 2장은 아직 나가지 않아 옮겨도 기록이 깨지지 않는다(0372).
pub const TWIG: usize = 20;
pub const FEATHER: usize = 21;
pub const BURR: usize = 22;
/// 콩이의 언덕 무기(0452): 풀뿌리 투구 — 0358 때 콩이가 플레이어블이 아니라 비어 있던 자리.
pub const ROOTCAP: usize = 23;
/// 물가 숲 굴의 무기 넷(0452): 가재 집게·갈대 각반·물수제비 돌·말조개 투구. 주는 곳은 `water_weapon`.
pub const PINCER: usize = 24;
pub const REED: usize = 25;
pub const SKIP: usize = 26;
pub const MUSSEL: usize = 27;
/// 수관 굴의 무기 넷(0458) — `canopy_weapon`.
pub const STING: usize = 28;
pub const BOUGH: usize = 29;
pub const SAMARA: usize = 30;
pub const HORN: usize = 31;
/// 정원 돌담 굴의 무기 넷(0463) — `garden_weapon`.
pub const SCYTHE: usize = 32;
pub const GOO: usize = 33;
pub const CLOD: usize = 34;
pub const CUP: usize = 35;

pub static WEAPONS: [Weapon; 36] = [
    Weapon {
        name: |s| s.w_sprout,
        desc: |s| s.w_sprout_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::SPROUT,
        color: Color::new(0.62, 0.86, 0.48, 1.0),
        key: Some(crate::profile::key::SPROUT),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_mole,
        desc: |s| s.w_mole_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::CLAWS,
        color: Color::new(0.97, 0.93, 0.85, 1.0),
        key: None,
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_stone,
        desc: |s| s.w_stone_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::STONE,
        color: Color::new(0.66, 0.64, 0.62, 1.0),
        key: Some(crate::profile::key::STONE),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_venom,
        desc: |s| s.w_venom_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::VENOM,
        color: Color::new(0.52, 0.86, 0.36, 1.0),
        // 독 발톱은 Naïl의 고유 재주가 됐다(0247): 기록 깃발(`weapon.venom`)은 그 재주 칸의 키. 이 줄은
        // 예전 저장(가방 번호)을 읽으려고 자리만 남는다 — 어디서도 주지 않는다.
        key: None,
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_kick,
        desc: |s| s.w_kick_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::KICKS,
        color: Color::new(1.0, 0.80, 0.86, 1.0),
        key: None,
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_acorn,
        desc: |s| s.w_acorn_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::ACORNS,
        color: Color::new(0.86, 0.62, 0.32, 1.0),
        key: None,
        found_on_road: false,
    },
    // 모모·도토 무기 셋씩(0246).
    Weapon {
        name: |s| s.w_briar,
        desc: |s| s.w_briar_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::BRIAR,
        color: Color::new(0.56, 0.80, 0.42, 1.0),
        key: Some("weapon.briar"),
        found_on_road: true,
    },
    Weapon {
        name: |s| s.w_pebble,
        desc: |s| s.w_pebble_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::PEBBLE,
        color: Color::new(0.70, 0.68, 0.66, 1.0),
        key: Some("weapon.pebble"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_petal,
        desc: |s| s.w_petal_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::PETAL,
        color: Color::new(1.0, 0.62, 0.78, 1.0),
        key: Some("weapon.petal"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_pine,
        desc: |s| s.w_pine_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::PINECONE,
        color: Color::new(0.60, 0.42, 0.24, 1.0),
        key: Some("weapon.pinecone"),
        found_on_road: true,
    },
    Weapon {
        name: |s| s.w_walnut,
        desc: |s| s.w_walnut_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::WALNUT,
        color: Color::new(0.80, 0.68, 0.48, 1.0),
        key: Some("weapon.walnut"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_chestnut,
        desc: |s| s.w_chestnut_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::CHESTNUT,
        color: Color::new(0.50, 0.30, 0.18, 1.0),
        key: Some("weapon.chestnut"),
        found_on_road: false,
    },
    // Naïl도 길에서 하나(0251, 사장 "나일도 길에서 하나 찾도록"). 번호는 끝에 붙인다(가방 저장이 번호라).
    Weapon {
        name: |s| s.w_beetle,
        desc: |s| s.w_beetle_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::BEETLE,
        color: Color::new(0.40, 0.66, 0.62, 1.0),
        key: Some("weapon.beetle"),
        found_on_road: true,
    },
    // 수수의 가벼운 무기(0266): 캐릭터마다 수수 하나·콩이 하나(무거운 것) — 번호는 끝에 붙인다.
    Weapon {
        name: |s| s.w_sandal,
        desc: |s| s.w_sandal_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::SANDALS,
        color: Color::new(0.62, 0.86, 0.48, 1.0),
        key: Some("weapon.sandals"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_seeds,
        desc: |s| s.w_seeds_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::SEEDS,
        color: Color::new(0.90, 0.84, 0.52, 1.0),
        key: Some("weapon.seeds"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_bark,
        desc: |s| s.w_bark_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::BASH,
        color: Color::new(0.72, 0.56, 0.40, 1.0),
        key: None,
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_band,
        desc: |s| s.w_band_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::BAND,
        color: Color::new(0.62, 0.86, 0.48, 1.0),
        key: Some("weapon.band"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_snail,
        desc: |s| s.w_snail_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::SNAIL,
        color: Color::new(0.74, 0.64, 0.82, 1.0),
        key: Some("weapon.snail"),
        found_on_road: true,
    },
    Weapon {
        name: |s| s.w_helm,
        desc: |s| s.w_helm_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::HELM,
        color: Color::new(0.70, 0.68, 0.66, 1.0),
        key: Some("weapon.helm"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_cap,
        desc: |s| s.w_cap_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::CAP,
        color: Color::new(0.92, 0.56, 0.46, 1.0),
        key: Some("weapon.cap"),
        found_on_road: false,
    },
    // 언덕의 무기 셋(0358): 2장 풀뿌리 굴을 그 캐릭터로 처음 끝까지 — `hill_weapon`. 번호는 끝에 붙인다.
    Weapon {
        name: |s| s.w_twig,
        desc: |s| s.w_twig_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::TWIG,
        color: Color::new(0.78, 0.62, 0.40, 1.0),
        key: Some("weapon.twig"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_feather,
        desc: |s| s.w_feather_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::FEATHER,
        color: Color::new(0.96, 0.96, 0.92, 1.0),
        key: Some("weapon.feather"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_burr,
        desc: |s| s.w_burr_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::BURRS,
        color: Color::new(0.66, 0.62, 0.34, 1.0),
        key: Some("weapon.burr"),
        found_on_road: false,
    },
    // 콩이의 언덕 무기와 물가 숲 굴의 무기 넷(0452) — `hill_weapon`·`water_weapon`. 번호는 끝에 붙인다.
    Weapon {
        name: |s| s.w_rootcap,
        desc: |s| s.w_rootcap_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::ROOTCAP,
        color: Color::new(0.86, 0.70, 0.44, 1.0),
        key: Some("weapon.rootcap"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_pincer,
        desc: |s| s.w_pincer_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::PINCER,
        color: Color::new(0.90, 0.50, 0.26, 1.0),
        key: Some("weapon.pincer"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_reed,
        desc: |s| s.w_reed_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::REED,
        color: Color::new(0.50, 0.76, 0.34, 1.0),
        key: Some("weapon.reed"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_skip,
        desc: |s| s.w_skip_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::SKIP,
        color: Color::new(0.66, 0.70, 0.74, 1.0),
        key: Some("weapon.skip"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_mussel,
        desc: |s| s.w_mussel_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::MUSSEL,
        color: Color::new(0.52, 0.50, 0.32, 1.0),
        key: Some("weapon.mussel"),
        found_on_road: false,
    },
    // 수관 굴의 무기 넷(0458) — `canopy_weapon`. 번호는 끝에 붙인다.
    Weapon {
        name: |s| s.w_sting,
        desc: |s| s.w_sting_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::STING,
        color: Color::new(0.96, 0.80, 0.26, 1.0),
        key: Some("weapon.sting"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_bough,
        desc: |s| s.w_bough_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::BOUGH,
        color: Color::new(0.58, 0.44, 0.28, 1.0),
        key: Some("weapon.bough"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_samara,
        desc: |s| s.w_samara_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::SAMARA,
        color: Color::new(0.90, 0.62, 0.32, 1.0),
        key: Some("weapon.samara"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_horn,
        desc: |s| s.w_horn_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::HORN,
        color: Color::new(0.30, 0.24, 0.22, 1.0),
        key: Some("weapon.horn"),
        found_on_road: false,
    },
    // 정원 돌담 굴의 무기 넷(0463) — `garden_weapon`. 번호는 끝에 붙인다.
    Weapon {
        name: |s| s.w_scythe,
        desc: |s| s.w_scythe_desc,
        kind: WeaponKind::Claw,
        moveset: &moveset::SCYTHE,
        color: Color::new(0.56, 0.78, 0.32, 1.0),
        key: Some("weapon.scythe"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_goo,
        desc: |s| s.w_goo_desc,
        kind: WeaponKind::Kick,
        moveset: &moveset::GOO,
        color: Color::new(0.74, 0.78, 0.84, 1.0),
        key: Some("weapon.goo"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_clod,
        desc: |s| s.w_clod_desc,
        kind: WeaponKind::Acorn,
        moveset: &moveset::CLOD,
        color: Color::new(0.50, 0.36, 0.24, 1.0),
        key: Some("weapon.clod"),
        found_on_road: false,
    },
    Weapon {
        name: |s| s.w_cup,
        desc: |s| s.w_cup_desc,
        kind: WeaponKind::Bash,
        moveset: &moveset::CUP,
        color: Color::new(0.70, 0.52, 0.30, 1.0),
        key: Some("weapon.cup"),
        found_on_road: false,
    },
];

/// 햇볕 언덕의 무기(0358): 풀뿌리 굴(`errands::CAVE_KEY`)을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다.
/// 캐릭터마다 하나 — 무기 종류로 고른다(`_` 없는 match: 새 종류는 여기 한 줄). 콩이(박치기)의 풀뿌리 투구는 0452에 채웠다.
pub fn hill_weapon(kind: WeaponKind) -> Option<usize> {
    Some(match kind {
        WeaponKind::Claw => TWIG,
        WeaponKind::Kick => FEATHER,
        WeaponKind::Acorn => BURR,
        WeaponKind::Bash => ROOTCAP,
    })
}

/// 물가 숲의 무기(0452): 바위 밑 굴(`errands::WATER_CAVE_KEY`)을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다(언덕과 같은 틀).
pub fn water_weapon(kind: WeaponKind) -> usize {
    match kind {
        WeaponKind::Claw => PINCER,
        WeaponKind::Kick => REED,
        WeaponKind::Acorn => SKIP,
        WeaponKind::Bash => MUSSEL,
    }
}

/// 수관의 무기(0458): 나무 속 굴(`errands::CANOPY_CAVE_KEY`)을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다(언덕과 같은 틀).
pub fn canopy_weapon(kind: WeaponKind) -> usize {
    match kind {
        WeaponKind::Claw => STING,
        WeaponKind::Kick => BOUGH,
        WeaponKind::Acorn => SAMARA,
        WeaponKind::Bash => HORN,
    }
}

/// 정원의 무기(0463): 돌담 굴(`errands::GARDEN_CAVE_KEY`)을 그 캐릭터로 처음 끝까지 다녀오면 포포가 건넨다(언덕과 같은 틀).
pub fn garden_weapon(kind: WeaponKind) -> usize {
    match kind {
        WeaponKind::Claw => SCYTHE,
        WeaponKind::Kick => GOO,
        WeaponKind::Acorn => CLOD,
        WeaponKind::Bash => CUP,
    }
}

/// 플레이어가 실제로 쓰는 수치. `Stats::compute`로만 만든다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub max_hp: i32,
    /// 발톱 한 타 피해에 더한다.
    pub damage: i32,
    /// 스윙 시간 배율의 역수(1.2 = 20% 빠름). 활성·캔슬·후딜레이가 같이 줄어든다.
    pub attack_speed: f32,
    /// 굴파기 쿨다운 배율(0.7 = 30% 짧음).
    pub burrow_cd: f32,
    /// SP 차는 배율.
    pub sp_gain: f32,
    /// 마지막 타(콤보 끝) 넉백 배율.
    pub finisher_knockback: f32,
    /// 모모 이어 뛰기 밟기 반지름에 더한다(px).
    pub chain_radius: f32,
    /// 실에 감기는 시간 배율(0165, 흰 실 매듭): 가장 깊은 곳의 당기기·토끼풀의 실.
    pub wrap_mul: f32,
    /// 도토(0195 → B3): 던진 도토리의 사거리 배율, 뒤로 뛰기 거리 배율, 큰 도토리·묻은 도토리가 터지는 둘레 배율.
    pub throw_reach: f32,
    pub leap_mul: f32,
    pub blast: f32,
    /// 0246(장신구 셋씩·큰 나무 재주): 강공격 모으는 시간 배율, 솟구치기 둘레 배율, 드릴 길이 배율, 박자 타의 게이지 배율,
    /// 모모 밟기 피해 더하기, 도토 묻는 도토리 수 더하기, 맞힌 적 경직 더하기(초), 박자 창 배율, 걷는 속도 배율,
    /// 산딸기 회복 더하기, 실뿌리 더하기, 가게 값 배율, 장신구 칸 더하기.
    pub charge: f32,
    pub emerge: f32,
    pub drill: f32,
    pub beat_sp: f32,
    pub stomp: i32,
    pub bury: i32,
    pub stun: f32,
    pub beat: f32,
    pub speed: f32,
    pub berry_heal: i32,
    pub lives: u32,
    pub bargain: f32,
    pub charm_slots: usize,
    /// 2장 주인 장신구(0412): 바람·날갯바람에 밀리는 배율, 부술 것에서 떨어질 확률·구멍 메우기 배율, 떨어진 것을 끄는 거리 배율.
    pub wind: f32,
    pub breaker: f32,
    pub reach: f32,
    /// 어치의 푸른 깃(0423): 위에서 떨어지는 것(무너지는 천장 돌)이 떨어지기까지의 시간 배율.
    pub fall: f32,
    /// 그물·묶는 줄에 안 걸린다(줄 타래, 0476).
    pub untied: bool,
}

impl Stats {
    pub const BASE: Stats = Stats {
        max_hp: crate::tuning::PLAYER_HP,
        damage: 0,
        attack_speed: 1.0,
        burrow_cd: 1.0,
        sp_gain: 1.0,
        finisher_knockback: 1.0,
        chain_radius: 0.0,
        wrap_mul: 1.0,
        throw_reach: 1.0,
        leap_mul: 1.0,
        blast: 1.0,
        charge: 1.0,
        emerge: 1.0,
        drill: 1.0,
        beat_sp: 1.0,
        stomp: 0,
        bury: 0,
        stun: 0.0,
        beat: 1.0,
        speed: 1.0,
        berry_heal: 0,
        lives: 0,
        bargain: 1.0,
        charm_slots: 0,
        wind: 1.0,
        breaker: 1.0,
        reach: 1.0,
        fall: 1.0,
        untied: false,
    };

    /// 기본값에 장신구·큰 나무 재주(`talent`, 0246)·뿌리 심장을 더한다. 배율은 곱, 더하기는 합. 너무 극단으로 가지 않게 묶는다.
    pub fn compute(charms: &[usize], root_hearts: i32, talent: &Mods) -> Stats {
        let mut s = Stats::BASE;
        for m in charms
            .iter()
            .map(|&c| &CHARMS[c].mods)
            .chain(std::iter::once(talent))
        {
            s.max_hp += m.max_hp;
            s.damage += m.damage;
            s.attack_speed *= m.attack_speed;
            s.burrow_cd *= m.burrow_cd;
            s.sp_gain *= m.sp_gain;
            s.finisher_knockback *= m.finisher_knockback;
            s.chain_radius += m.chain_radius;
            s.wrap_mul *= m.wrap_mul;
            s.throw_reach *= m.throw_reach;
            s.leap_mul *= m.leap_mul;
            s.blast *= m.blast;
            s.charge *= m.charge;
            s.emerge *= m.emerge;
            s.drill *= m.drill;
            s.beat_sp *= m.beat_sp;
            s.stomp += m.stomp;
            s.bury += m.bury;
            s.stun += m.stun;
            s.beat *= m.beat;
            s.speed *= m.speed;
            s.berry_heal += m.berry_heal;
            s.lives += m.lives;
            s.bargain *= m.bargain;
            s.charm_slots += m.charm_slots;
            s.wind *= m.wind;
            s.breaker *= m.breaker;
            s.reach *= m.reach;
            s.fall *= m.fall;
            s.untied |= m.untied;
        }
        s.max_hp = (s.max_hp + root_hearts.min(crate::tuning::ROOT_HEART_MAX))
            .clamp(1, crate::tuning::MAX_HP_CAP);
        s.attack_speed = s.attack_speed.clamp(0.6, 1.8);
        s.burrow_cd = s.burrow_cd.clamp(0.3, 2.0);
        s.charge = s.charge.clamp(0.4, 1.5);
        s.speed = s.speed.clamp(0.7, 1.4);
        s.bargain = s.bargain.clamp(0.4, 1.0);
        s
    }

    /// 낄 수 있는 장신구 수(기본 + 큰 나무, 0246).
    pub fn charm_slots(&self) -> usize {
        CHARM_SLOTS + self.charm_slots
    }
}

/// 장신구 하나의 보정. 기본은 "바꾸지 않음".
#[derive(Debug, Clone, Copy)]
pub struct Mods {
    pub max_hp: i32,
    pub damage: i32,
    pub attack_speed: f32,
    pub burrow_cd: f32,
    pub sp_gain: f32,
    pub finisher_knockback: f32,
    pub chain_radius: f32,
    pub wrap_mul: f32,
    pub throw_reach: f32,
    pub leap_mul: f32,
    pub blast: f32,
    /// 0246(장신구 셋씩·큰 나무 재주): 강공격 모으는 시간 배율, 솟구치기 둘레 배율, 드릴 길이 배율, 박자 타의 게이지 배율,
    /// 모모 밟기 피해 더하기, 도토 묻는 도토리 수 더하기, 맞힌 적 경직 더하기(초), 박자 창 배율, 걷는 속도 배율,
    /// 산딸기 회복 더하기, 실뿌리 더하기, 가게 값 배율, 장신구 칸 더하기.
    pub charge: f32,
    pub emerge: f32,
    pub drill: f32,
    pub beat_sp: f32,
    pub stomp: i32,
    pub bury: i32,
    pub stun: f32,
    pub beat: f32,
    pub speed: f32,
    pub berry_heal: i32,
    pub lives: u32,
    pub bargain: f32,
    pub charm_slots: usize,
    /// 2장 주인 장신구(0412): 바람 배율(두두의 깃), 부술 것·구멍 배율(다루의 이빨 조각), 줍는 거리 배율(까치 고리).
    pub wind: f32,
    pub breaker: f32,
    pub reach: f32,
    /// 어치의 푸른 깃(0423): 위에서 떨어지는 것(무너지는 천장 돌)이 떨어지기까지의 시간 배율.
    pub fall: f32,
    /// 줄 타래(0476): 흰 실 그물에 느려지지 않고, 쏘아 묶는 줄에 발이 묶이지 않는다.
    pub untied: bool,
}

pub const NO_MODS: Mods = Mods {
    max_hp: 0,
    damage: 0,
    attack_speed: 1.0,
    burrow_cd: 1.0,
    sp_gain: 1.0,
    finisher_knockback: 1.0,
    chain_radius: 0.0,
    wrap_mul: 1.0,
    throw_reach: 1.0,
    leap_mul: 1.0,
    blast: 1.0,
    charge: 1.0,
    emerge: 1.0,
    drill: 1.0,
    beat_sp: 1.0,
    stomp: 0,
    bury: 0,
    stun: 0.0,
    beat: 1.0,
    speed: 1.0,
    berry_heal: 0,
    lives: 0,
    bargain: 1.0,
    charm_slots: 0,
    wind: 1.0,
    breaker: 1.0,
    reach: 1.0,
    fall: 1.0,
    untied: false,
};

/// 장신구: 2칸. 얻는 곳은 상자·상점(맵 단계)·저널. 대부분 누구나 끼고, 모모 것(0142)·도토 것(0195)은 그 캐릭터 런에서만 나온다.
pub struct Charm {
    pub name: Tr,
    pub desc: Tr,
    pub mods: Mods,
    pub color: Color,
    /// 이 캐릭터의 런에서만 나온다(상자·가게·저널로 받은 것 모두, 0142). None = 누구나.
    pub only: Option<Character>,
    /// 기록으로 연다 — 저널(0048) 또는 2장 주인이 물러난 뒤(`OWNER_CHARMS`, 0412): 받기 전에는 상자·가게에 없고,
    /// 받은 뒤에는 런마다 가방에 들고 시작한다(`journal::owned_charms`).
    pub journal: bool,
}

impl Charm {
    pub fn fits(&self, ch: Character) -> bool {
        self.only.is_none_or(|c| c == ch)
    }
}

/// 동시에 낄 수 있는 장신구 수.
pub const CHARM_SLOTS: usize = 2;
/// 들꽃 화관(저널 momo_deep의 보상).
/// 할매의 실(Naïl의 장신구). 그림(`charms.png`)을 바닥의 "실의 기억"이 같이 쓴다 — 같은 물건이다.
pub const THREAD: usize = 6;
pub const CROWN: usize = 10;
/// 흰 실 매듭(저널 "가족"의 보상, 0165).
pub const SILK_KNOT: usize = 11;
/// 단풍잎 목도리(저널 doto_deep의 보상).
pub const MAPLE_SCARF: usize = 14;
/// 콩깍지(저널 kongi_deep "문 너머로"의 보상, 0372).
pub const BEAN_POD: usize = 24;
/// 2장 주인의 것(0412, systems S7): 두두의 깃(언덕) · 다루의 이빨 조각(물가 숲) · 까치 고리(수관 마을).
pub const STORK_FEATHER: usize = 27;
pub const BEAVER_TOOTH: usize = 28;
pub const MAGPIE_RING: usize = 29;
/// 어치의 푸른 깃(잊힌 정원의 주인 토리, 0423).
pub const JAY_FEATHER: usize = 30;
/// 줄 타래(바람 너머의 조청 할배, 0476).
pub const ROPE_SKEIN: usize = 31;

/// 주인 사건(`ventures`의 `keeper` 줄) → 물러난 뒤 남기는 장신구. 가졌는지는 기록의 함수 — 그 사건이 끝났으면 가졌다
/// (`journal::has_charm`, 새 깃발 없음 — 0307 R41). 건네는 때는 그 주인의 끝 장면(`Step::GiveCharm`).
pub const OWNER_CHARMS: [(&str, usize); 5] = [
    ("stork", STORK_FEATHER),
    ("beaver", BEAVER_TOOTH),
    ("magpie", MAGPIE_RING),
    ("jay", JAY_FEATHER),
    ("warden", ROPE_SKEIN),
];

pub static CHARMS: [Charm; 32] = [
    Charm {
        name: |s| s.c_shell,
        desc: |s| s.c_shell_desc,
        mods: Mods {
            max_hp: 1,
            ..NO_MODS
        },
        color: Color::new(0.80, 0.62, 0.42, 1.0),
        only: None,
        journal: false,
    },
    Charm {
        name: |s| s.c_whisker,
        desc: |s| s.c_whisker_desc,
        mods: Mods {
            attack_speed: 1.2,
            ..NO_MODS
        },
        color: Color::new(0.86, 0.86, 0.92, 1.0),
        only: None,
        journal: false,
    },
    Charm {
        name: |s| s.c_soil,
        desc: |s| s.c_soil_desc,
        mods: Mods {
            burrow_cd: 0.6,
            ..NO_MODS
        },
        color: Color::new(0.50, 0.36, 0.26, 1.0),
        // 굴파기는 Naïl의 회피라 Naïl 런에서만(사장 2026-10-29: 도토에게 굴파기 장신구가 나왔다).
        only: Some(Character::Mole),
        journal: false,
    },
    Charm {
        name: |s| s.c_flint,
        desc: |s| s.c_flint_desc,
        mods: Mods {
            damage: 1,
            attack_speed: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.62, 0.66, 0.74, 1.0),
        only: None,
        journal: false,
    },
    Charm {
        name: |s| s.c_amulet,
        desc: |s| s.c_amulet_desc,
        mods: Mods {
            sp_gain: 1.5,
            ..NO_MODS
        },
        color: Color::new(0.95, 0.80, 0.35, 1.0),
        only: None,
        journal: false,
    },
    // 저널로 연다(0048). 옆으로: 얻는 만큼 잃는다.
    // 들쥐 방울(보리를 되찾으면): 분노가 빨리 차고 발톱이 조금 느리다.
    Charm {
        name: |s| s.c_bell,
        desc: |s| s.c_bell_desc,
        mods: Mods {
            sp_gain: 1.3,
            attack_speed: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.90, 0.74, 0.30, 1.0),
        only: None,
        journal: true,
    },
    // 할매의 실(가장 깊은 곳): 굴을 자주 파지만 분노가 느리다.
    Charm {
        name: |s| s.c_thread,
        desc: |s| s.c_thread_desc,
        mods: Mods {
            burrow_cd: 0.7,
            sp_gain: 0.8,
            ..NO_MODS
        },
        color: Color::new(0.90, 0.88, 0.96, 1.0),
        // 이것도 "굴파기" 장신구라 Naïl 런에서만.
        only: Some(Character::Mole),
        journal: true,
    },
    // 모모의 꽃잎(모모가 돌아오면): 체력 +2, 발톱이 느리다.
    Charm {
        name: |s| s.c_petal,
        desc: |s| s.c_petal_desc,
        mods: Mods {
            max_hp: 2,
            attack_speed: 0.85,
            ..NO_MODS
        },
        color: Color::new(1.0, 0.66, 0.77, 1.0),
        only: None,
        journal: true,
    },
    // 모모 런에서만(0142). 토끼풀 잎: 깡충이 금방 돌아오지만 몸이 약하다.
    Charm {
        name: |s| s.c_clover,
        desc: |s| s.c_clover_desc,
        mods: Mods {
            burrow_cd: 0.7,
            max_hp: -1,
            ..NO_MODS
        },
        color: Color::new(0.52, 0.80, 0.44, 1.0),
        only: Some(Character::Momo),
        journal: false,
    },
    // 솜꼬리: 뒷발 마지막 타가 멀리 날리지만 발차기가 조금 느리다.
    Charm {
        name: |s| s.c_cotton,
        desc: |s| s.c_cotton_desc,
        mods: Mods {
            finisher_knockback: 1.4,
            attack_speed: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.96, 0.95, 0.92, 1.0),
        only: Some(Character::Momo),
        journal: false,
    },
    // 들꽃 화관(저널 "모모와 가장 깊은 곳"): 이어 뛰기 밟기가 넓지만 기가 느리게 찬다.
    Charm {
        name: |s| s.c_crown,
        desc: |s| s.c_crown_desc,
        mods: Mods {
            chain_radius: 8.0,
            sp_gain: 0.85,
            ..NO_MODS
        },
        color: Color::new(0.98, 0.84, 0.48, 1.0),
        only: Some(Character::Momo),
        journal: true,
    },
    Charm {
        name: |s| s.c_knot,
        desc: |s| s.c_knot_desc,
        mods: Mods {
            wrap_mul: 0.5,
            ..NO_MODS
        },
        color: Color::new(0.94, 0.92, 0.99, 1.0),
        only: None,
        journal: true,
    },
    // 도토 런에서만(0195). 솔방울: 도토리가 멀리 날지만 던지기가 조금 느리다.
    Charm {
        name: |s| s.c_pinecone,
        desc: |s| s.c_pinecone_desc,
        mods: Mods {
            throw_reach: 1.3,
            attack_speed: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.58, 0.40, 0.24, 1.0),
        only: Some(Character::Doto),
        journal: false,
    },
    // 도토리 깍정이 모자: 뒤로 뛰기가 멀지만 몸이 약하다.
    Charm {
        name: |s| s.c_acorn_cap,
        desc: |s| s.c_acorn_cap_desc,
        mods: Mods {
            leap_mul: 1.3,
            max_hp: -1,
            ..NO_MODS
        },
        color: Color::new(0.70, 0.56, 0.34, 1.0),
        only: Some(Character::Doto),
        journal: false,
    },
    // 단풍잎 목도리(저널 "도토와 가장 깊은 곳"): 터지는 둘레가 넓지만 도토리 게이지가 느리게 찬다.
    Charm {
        name: |s| s.c_maple,
        desc: |s| s.c_maple_desc,
        mods: Mods {
            blast: 1.35,
            sp_gain: 0.85,
            ..NO_MODS
        },
        color: Color::new(0.92, 0.50, 0.24, 1.0),
        only: Some(Character::Doto),
        journal: true,
    },
    // Naïl 장신구 셋(0246). 흙 묻은 장갑: 강공격을 빨리 모으지만 마무리가 덜 민다.
    Charm {
        name: |s| s.c_glove,
        desc: |s| s.c_glove_desc,
        mods: Mods {
            charge: 0.7,
            finisher_knockback: 0.85,
            ..NO_MODS
        },
        color: Color::new(0.62, 0.46, 0.32, 1.0),
        only: Some(Character::Mole),
        journal: false,
    },
    // 지렁이 굴 지도: 솟구침 둘레가 넓지만 굴파기 대기가 길다.
    Charm {
        name: |s| s.c_wormmap,
        desc: |s| s.c_wormmap_desc,
        mods: Mods {
            emerge: 1.3,
            burrow_cd: 1.15,
            ..NO_MODS
        },
        color: Color::new(0.86, 0.58, 0.56, 1.0),
        only: Some(Character::Mole),
        journal: false,
    },
    // 두더지 앞니: 드릴이 길게 달리지만 분노가 느리게 찬다.
    Charm {
        name: |s| s.c_incisor,
        desc: |s| s.c_incisor_desc,
        mods: Mods {
            drill: 1.35,
            sp_gain: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.96, 0.92, 0.78, 1.0),
        only: Some(Character::Mole),
        journal: false,
    },
    // 모모 장신구 셋(0246). 민들레 솜: 깡충이 멀리 가지만 몸이 약하다.
    Charm {
        name: |s| s.c_dandelion,
        desc: |s| s.c_dandelion_desc,
        mods: Mods {
            leap_mul: 1.2,
            max_hp: -1,
            ..NO_MODS
        },
        color: Color::new(0.98, 0.94, 0.70, 1.0),
        only: Some(Character::Momo),
        journal: false,
    },
    // 아침 이슬: 박자에 맞춘 차기가 기를 두 배로 채우지만 차기가 조금 느리다.
    Charm {
        name: |s| s.c_dew,
        desc: |s| s.c_dew_desc,
        mods: Mods {
            beat_sp: 2.0,
            attack_speed: 0.92,
            ..NO_MODS
        },
        color: Color::new(0.66, 0.86, 0.98, 1.0),
        only: Some(Character::Momo),
        journal: false,
    },
    // 클로버 꽃반지: 이어 뛰기 밟기 피해 +1, 기는 느리게 찬다.
    Charm {
        name: |s| s.c_clover_ring,
        desc: |s| s.c_clover_ring_desc,
        mods: Mods {
            stomp: 1,
            sp_gain: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.60, 0.86, 0.52, 1.0),
        only: Some(Character::Momo),
        journal: false,
    },
    // 도토 장신구 셋(0246). 볼주머니: 도토리를 하나 더 묻지만 게이지가 느리게 찬다.
    Charm {
        name: |s| s.c_cheek,
        desc: |s| s.c_cheek_desc,
        mods: Mods {
            bury: 1,
            sp_gain: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.92, 0.72, 0.52, 1.0),
        only: Some(Character::Doto),
        journal: false,
    },
    // 꼬리털 빗: 뒤로 뛰기가 금방 돌아오지만 짧게 뛴다.
    Charm {
        name: |s| s.c_comb,
        desc: |s| s.c_comb_desc,
        mods: Mods {
            burrow_cd: 0.7,
            leap_mul: 0.85,
            ..NO_MODS
        },
        color: Color::new(0.80, 0.60, 0.42, 1.0),
        only: Some(Character::Doto),
        journal: false,
    },
    // 송진: 맞은 적이 더 오래 멈추지만 도토리가 덜 난다.
    Charm {
        name: |s| s.c_resin,
        desc: |s| s.c_resin_desc,
        mods: Mods {
            stun: 0.15,
            throw_reach: 0.9,
            ..NO_MODS
        },
        color: Color::new(0.96, 0.76, 0.30, 1.0),
        only: Some(Character::Doto),
        journal: false,
    },
    // 콩이 장신구 셋(0372). 콩깍지: 웅크리기가 금방 돌아온다 — "문 너머로"의 보상이라 대가가 없다.
    Charm {
        name: |s| s.c_beanpod,
        desc: |s| s.c_beanpod_desc,
        mods: Mods {
            burrow_cd: 0.7,
            ..NO_MODS
        },
        color: Color::new(0.56, 0.80, 0.40, 1.0),
        only: Some(Character::Kongi),
        journal: true,
    },
    // 나무 바퀴: 굴러 박기가 오래 구르지만 박치기가 조금 느리다.
    Charm {
        name: |s| s.c_wheel,
        desc: |s| s.c_wheel_desc,
        mods: Mods {
            drill: 1.3,
            attack_speed: 0.92,
            ..NO_MODS
        },
        color: Color::new(0.78, 0.60, 0.40, 1.0),
        only: Some(Character::Kongi),
        journal: false,
    },
    // 모래 주머니: 무거워서 강공격을 빨리 모으지만 걸음이 조금 느리다.
    Charm {
        name: |s| s.c_sandbag,
        desc: |s| s.c_sandbag_desc,
        mods: Mods {
            charge: 0.75,
            speed: 0.94,
            ..NO_MODS
        },
        color: Color::new(0.86, 0.76, 0.56, 1.0),
        only: Some(Character::Kongi),
        journal: false,
    },
    // 두두의 깃(0412): 언덕의 주인이 남긴 깃 한 장 — 맴도는 바람·날갯바람에 절반만 밀린다.
    Charm {
        name: |s| s.c_stork,
        desc: |s| s.c_stork_desc,
        mods: Mods {
            wind: 0.5,
            ..NO_MODS
        },
        color: Color::new(0.94, 0.92, 0.86, 1.0),
        only: None,
        journal: true,
    },
    // 다루의 이빨 조각(0412): 부술 것에서 무언가 나올 확률이 두 배, 솟는 구멍을 두 배로 메운다.
    Charm {
        name: |s| s.c_tooth,
        desc: |s| s.c_tooth_desc,
        mods: Mods {
            breaker: 2.0,
            ..NO_MODS
        },
        color: Color::new(0.95, 0.55, 0.18, 1.0),
        only: None,
        journal: true,
    },
    // 까치 고리(0412): 떨어진 것이 두 배 먼 데서 끌려온다.
    Charm {
        name: |s| s.c_magpie,
        desc: |s| s.c_magpie_desc,
        mods: Mods {
            reach: 2.0,
            ..NO_MODS
        },
        color: Color::new(0.72, 0.76, 0.82, 1.0),
        only: None,
        journal: true,
    },
    // 어치의 푸른 깃(0423): 위에서 떨어뜨리던 새의 깃 — 무너지는 천장 돌이 1.5배 천천히 떨어진다(그림자가 일찍 보인다).
    Charm {
        name: |s| s.c_jay,
        desc: |s| s.c_jay_desc,
        mods: Mods {
            fall: 1.5,
            ..NO_MODS
        },
        color: Color::new(0.36, 0.56, 0.90, 1.0),
        only: None,
        journal: true,
    },
    // 줄 타래(0476): 줄을 걸던 이의 줄 — 그물도 묶는 줄도 붙들지 않는다. 감기는 시간을 줄이는 흰 실 매듭과 달리 아예 안 걸린다.
    Charm {
        name: |s| s.c_skein,
        desc: |s| s.c_skein_desc,
        mods: Mods {
            untied: true,
            ..NO_MODS
        },
        color: Color::new(0.80, 0.62, 0.36, 1.0),
        only: None,
        journal: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 규칙(docs/decisions/0009): 모든 무기(발톱·뒷발)의 마지막 타가 가장 세게 밀치고 가장 오래 멈춘다.
    #[test]
    fn finisher_is_strongest_for_every_weapon() {
        for w in &WEAPONS {
            let name = (w.name)(&crate::i18n::KO);
            let hits = w.moveset.hits;
            let last = hits[hits.len() - 1];
            for h in &hits[..hits.len() - 1] {
                assert!(last.knockback > h.knockback, "{name}");
                assert!(last.hitstop >= h.hitstop, "{name}");
            }
        }
    }

    /// 캐릭터마다 길에서 찾는 무기가 하나씩(0251): Naïl 딱정벌레 발톱(모든 타가 등딱지를 연다)·모모 가시덩굴 각반·도토 솔방울.
    #[test]
    fn each_character_finds_one_weapon_on_the_road() {
        for kind in [
            WeaponKind::Claw,
            WeaponKind::Kick,
            WeaponKind::Acorn,
            WeaponKind::Bash,
        ] {
            let road: Vec<usize> = (0..WEAPONS.len())
                .filter(|&w| WEAPONS[w].found_on_road && WEAPONS[w].kind == kind)
                .collect();
            assert_eq!(road.len(), 1, "{kind:?}");
            assert!(WEAPONS[road[0]].key.is_some(), "얻으면 기록에 남는다");
        }
        assert!(WEAPONS[BEETLE].moveset.hits.iter().all(|h| h.crush));
        assert!(WEAPONS[BEETLE].found_on_road);
    }

    /// 독 발톱은 Naïl의 고유 재주가 됐다(0247): 기록 깃발로도, 길에서도 무기를 주지 않는다. 독은 재주가 발톱 타에 건다.
    #[test]
    fn venom_is_a_talent_not_a_weapon() {
        let w = &WEAPONS[VENOM_CLAW];
        assert!(w.key.is_none() && !w.found_on_road);
        let on = crate::talents::Talents {
            sig: true,
            ..Default::default()
        };
        let claw = moveset::CLAWS.hits[0];
        assert!(on.with_signature(claw, false).poison > 0.0);
        assert!(on.with_signature(claw, true).poison > on.with_signature(claw, false).poison);
        assert_eq!(
            crate::talents::Talents::default()
                .with_signature(claw, true)
                .poison,
            claw.poison
        );
    }

    /// 언덕의 무기(0358·0452)와 물가 숲의 무기(0452): 캐릭터마다 지역마다 제 종류 하나, 얻으면 기록에 남고 길·상자에서는 안 나온다.
    /// 도꼬마리는 모든 타가 붙고, 잔가지 발톱은 기본 발톱보다 멀리 닿고, 황새 깃 각반의 첫 차기는 뒷발 기본보다 멀리 민다.
    /// 갈대 각반은 모든 차기가 뒷발 기본보다 멀고, 풀뿌리 투구는 나무껍질 투구보다 덜 밀고 오래 세운다.
    #[test]
    fn region_weapons_one_per_character() {
        let mut seen = std::collections::HashSet::new();
        for d in &crate::characters::ALL {
            for w in [
                hill_weapon(d.weapon_kind).expect("언덕 무기는 넷 다(0452)"),
                water_weapon(d.weapon_kind),
                canopy_weapon(d.weapon_kind),
                garden_weapon(d.weapon_kind),
            ] {
                assert!(seen.insert(w), "지역 무기는 겹치지 않는다");
                let w = &WEAPONS[w];
                assert_eq!(w.kind, d.weapon_kind);
                assert!(w.key.is_some() && !w.found_on_road);
            }
        }
        assert!(moveset::BURRS.hits.iter().all(|h| h.burr > 0.0));
        assert!(moveset::BURRS.heavy().burr > 0.0, "강타 큰 알도 붙는다");
        assert!(moveset::TWIG.hits[0].range > moveset::CLAWS.hits[0].range);
        assert!(moveset::FEATHER.hits[0].knockback > 2.0 * moveset::KICKS.hits[0].knockback);
        for (r, k) in moveset::REED.hits.iter().zip(moveset::KICKS.hits) {
            assert!(r.range > k.range, "갈대 각반은 모든 차기가 멀다");
        }
        for (r, b) in moveset::ROOTCAP.hits.iter().zip(moveset::BASH.hits) {
            assert!(r.knockback < b.knockback && r.stun > b.stun);
        }
        assert_eq!(moveset::PINCER.knack, moveset::Knack::Pull);
        assert_eq!(moveset::SKIP.knack, moveset::Knack::Skip);
        assert_eq!(moveset::MUSSEL.knack, moveset::Knack::Slide);
        // 수관(0458): 솜씨 넷, 가지 각반은 맞고 물러나니 덜 밀고 오래 세운다, 단풍 씨앗은 도토리보다 느리고 짧다.
        assert_eq!(moveset::STING.knack, moveset::Knack::Rear);
        assert_eq!(moveset::BOUGH.knack, moveset::Knack::Rebound);
        assert_eq!(moveset::SAMARA.knack, moveset::Knack::Hover);
        assert_eq!(moveset::HORN.knack, moveset::Knack::Toss);
        for (b, k) in moveset::BOUGH.hits.iter().zip(moveset::KICKS.hits) {
            assert!(b.knockback < k.knockback && b.stun > k.stun);
        }
        assert!(crate::tuning::SAMARA_SPEED < crate::tuning::ACORN_SPEED);
        assert!(crate::tuning::SAMARA_REACH < crate::tuning::ACORN_REACH);
        // 정원(0463): 솜씨 넷, 낫은 둘째 날이 닿게 앞 두 타를 덜 밀고, 진흙 덩이는 모두 터진다(튀김), 끈끈이 마무리는 덜 날린다.
        assert_eq!(moveset::SCYTHE.knack, moveset::Knack::Echo);
        assert_eq!(moveset::GOO.knack, moveset::Knack::Goo);
        assert_eq!(moveset::CLOD.knack, moveset::Knack::Lob);
        assert_eq!(moveset::CUP.knack, moveset::Knack::Ring);
        for (a, b) in moveset::SCYTHE.hits.iter().zip(moveset::CLAWS.hits).take(2) {
            assert!(a.knockback < b.knockback);
        }
        assert!(moveset::GOO.hits[2].knockback < moveset::KICKS.hits[2].knockback);
        assert!(moveset::CLOD
            .hits
            .iter()
            .all(|h| matches!(h.throw, moveset::Throw::Shot { splash, .. } if splash > 0.0)));
    }

    /// 캐릭터의 첫 무기는 그 캐릭터가 쓰는 종류다(0056).
    #[test]
    fn starting_weapon_matches_character() {
        for ch in [Character::Mole, Character::Momo, Character::Doto] {
            assert_eq!(WEAPONS[ch.starting_weapon()].kind, ch.weapon_kind());
        }
    }

    #[test]
    fn stats_combine_and_clamp() {
        assert_eq!(Stats::compute(&[], 0, &NO_MODS), Stats::BASE);
        let s = Stats::compute(&[0, 3], 2, &NO_MODS);
        assert_eq!(s.max_hp, Stats::BASE.max_hp + 1 + 2);
        assert_eq!(s.damage, 1);
        assert!((s.attack_speed - 0.9).abs() < 1e-6);
        // 뿌리 심장은 상한까지만.
        assert_eq!(
            Stats::compute(&[], 99, &NO_MODS).max_hp,
            Stats::BASE.max_hp + crate::tuning::ROOT_HEART_MAX
        );
        // 0253: 시작 3칸, 무엇을 더해도 12칸까지(재주 +3, 뿌리 심장 +5, 굳은 껍질 +1·꽃잎 +2 = 14 → 12).
        assert_eq!(Stats::BASE.max_hp, 3);
        let talent = Mods {
            max_hp: 3,
            ..NO_MODS
        };
        let petal = (0..CHARMS.len())
            .find(|&c| CHARMS[c].mods.max_hp == 2)
            .unwrap();
        let shell = (0..CHARMS.len())
            .find(|&c| CHARMS[c].mods.max_hp == 1)
            .unwrap();
        assert_eq!(Stats::compute(&[shell, petal], 5, &talent).max_hp, 12);
    }

    #[test]
    fn weight_orders_cancel_windows() {
        // 가벼울수록 빨리 끊긴다: 새싹·두더지·독은 언제나, 바위는 휘두른 뒤에.
        assert_eq!(WEAPONS[0].moveset.hits[0].dodge_cancel_after, 0.0);
        assert_eq!(WEAPONS[1].moveset.hits[0].dodge_cancel_after, 0.0);
        assert!(WEAPONS[2].moveset.hits[0].dodge_cancel_after > 0.0);
        assert!(WEAPONS[3].moveset.hits.iter().all(|h| h.poison > 0.0));
    }
}
