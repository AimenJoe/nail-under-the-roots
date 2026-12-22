//! 다국어(docs/decisions/0013, 0014). 플레이어가 보는 글은 전부 여기 언어별 표 한 곳에 있다.
//!
//! - 키는 `Strings`의 필드 이름. 한 언어에 필드가 빠지면 컴파일이 안 된다.
//! - 숫자가 들어가는 글은 `{0}`, `{1}` 자리표시자 + `fill()`. 언어마다 어순이 달라도 된다. 문장을 조각으로 잇지 않는다.
//! - 다른 모듈은 글 대신 `Tr`(표에서 글을 고르는 함수)을 들고 있다가, 그릴 때 `tr()`로 꺼낸다.
//!   월드 로직은 지금 언어를 모른다.
//! - 언어마다 폰트가 다르다(`Lang::font_file`). 한국어·영어·브라질 포르투갈어·프랑스어·스페인어·독일어·러시아어·폴란드어는 Galmuri, 일본어·중국어(간체·번체)는 Ark Pixel에서 만든 서브셋
//!   (tools/fonts/build_cjk.py — 표를 고치면 다시 돌린다).
//! - 개발 전용 화면(시나리오 목록, 디버그 오버레이)은 번역하지 않고 기본 폰트로 찍는다.
//! - 개발 빌드에는 가짜 언어 "Pseudo"(영어를 악센트 + 40% 늘림)가 있다. 넘치는 칸·번역 안 된 글을 미리 찾는다.
//! - 테스트: 모든 언어의 모든 글이 그 언어 폰트에 있는 글자로만 되어 있는지, 자리표시자가 언어끼리 같은지.

// 0169 R6: 언어 표는 한 파일에 하나씩. `Lang::strings()`가 고른다.
mod de;
mod en;
mod es;
mod fr;
mod ja;
mod ko;
mod pl;
mod pt_br;
mod ru;
mod zh_hans;
mod zh_hant;

pub use de::DE;
pub use en::EN;
pub use es::ES;
pub use fr::FR;
pub use ja::JA;
pub use ko::KO;
pub use pl::PL;
pub use pt_br::PT_BR;
pub use ru::RU;
pub use zh_hans::ZH_HANS;
pub use zh_hant::ZH_HANT;

use std::sync::atomic::{AtomicU8, Ordering};

/// 표에서 글 하나를 고르는 함수. 데이터 표(무기·퀘스트·컷씬)가 글 대신 이걸 든다.
pub type Tr = fn(&Strings) -> &'static str;

/// 한국어·영어 폰트(그리고 개발 화면·가짜 언어).
pub const BASE_FONT: &str = "fonts/Galmuri11-Condensed.ttf";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ko,
    En,
    Ja,
    ZhHans,
    /// 브라질 포르투갈어(docs/decisions/0033). 폰트는 한국어와 같은 Galmuri(라틴 악센트가 다 있다).
    PtBr,
    /// 프랑스어(docs/decisions/0084). Galmuri(œ Œ Ÿ를 서브셋에 더했다).
    Fr,
    /// 스페인어(docs/decisions/0084, 중립 스페인어). Galmuri.
    Es,
    /// 독일어(docs/decisions/0085). Galmuri(Latin-1 + „ “).
    De,
    /// 러시아어(docs/decisions/0085). Galmuri(키릴을 서브셋에 더했다).
    Ru,
    /// 중국어 번체(대만 표준, docs/decisions/0144). 대만·홍콩·마카오. 폰트는 Ark Pixel 번체 모양 서브셋.
    ZhHant,
    /// 폴란드어(docs/decisions/0144). Galmuri(라틴 확장 A를 서브셋에 더했다).
    Pl,
    #[cfg(feature = "dev")]
    Pseudo,
}

impl Lang {
    /// 설정에서 넘기는 순서.
    #[cfg(not(feature = "dev"))]
    pub const ALL: &'static [Lang] = &[
        Lang::Ko,
        Lang::En,
        Lang::Ja,
        Lang::ZhHans,
        Lang::ZhHant,
        Lang::PtBr,
        Lang::Fr,
        Lang::Es,
        Lang::De,
        Lang::Ru,
        Lang::Pl,
    ];
    #[cfg(feature = "dev")]
    pub const ALL: &'static [Lang] = &[
        Lang::Ko,
        Lang::En,
        Lang::Ja,
        Lang::ZhHans,
        Lang::ZhHant,
        Lang::PtBr,
        Lang::Fr,
        Lang::Es,
        Lang::De,
        Lang::Ru,
        Lang::Pl,
        Lang::Pseudo,
    ];

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Ko => &KO,
            Lang::En => &EN,
            Lang::Ja => &JA,
            Lang::ZhHans => &ZH_HANS,
            Lang::PtBr => &PT_BR,
            Lang::Fr => &FR,
            Lang::Es => &ES,
            Lang::De => &DE,
            Lang::Ru => &RU,
            Lang::ZhHant => &ZH_HANT,
            Lang::Pl => &PL,
            #[cfg(feature = "dev")]
            Lang::Pseudo => pseudo(),
        }
    }

    /// 이 언어를 찍는 폰트(assets 기준 경로).
    pub fn font_file(self) -> &'static str {
        match self {
            Lang::Ja => "fonts/NailCJK-ja.ttf",
            Lang::ZhHans => "fonts/NailCJK-zh-Hans.ttf",
            Lang::ZhHant => "fonts/NailCJK-zh-Hant.ttf",
            _ => BASE_FONT,
        }
    }

    /// BCP 47 태그("ko-KR", "en-US", "zh-Hans-CN", "en_US.UTF-8")가 우리가 가진 언어면 그 언어.
    /// 중국어는 번체(zh-Hant, zh-TW·HK·MO)와 간체(그 밖)를 가른다. 글자 체계가 달라 서로 바꾸지 않는다(0144).
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let lower = tag.to_ascii_lowercase();
        let mut parts = lower.split(['-', '_', '.', '@']);
        let primary = parts.next().unwrap_or("");
        let rest: Vec<&str> = parts.collect();
        match primary {
            "ko" => Some(Lang::Ko),
            // 개발 빌드: 가짜 언어의 표준 태그 en-XA(Android·Chrome의 pseudolocale)면 Pseudo — 스크린숏 도구가
            // `LOCALES=en-XA`로 넘침을 본다(설정 화면을 몰지 않고).
            #[cfg(feature = "dev")]
            "en" if rest.first() == Some(&"xa") => Some(Lang::Pseudo),
            "en" => Some(Lang::En),
            "ja" => Some(Lang::Ja),
            // zh-Hans-HK처럼 문자 표시가 있으면 그것이 먼저.
            "zh" if rest.contains(&"hans") => Some(Lang::ZhHans),
            "zh" if rest
                .iter()
                .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo")) =>
            {
                Some(Lang::ZhHant)
            }
            "zh" => Some(Lang::ZhHans),
            // 포르투갈(pt-PT)도 브라질 포르투갈어로: 글자는 같고 낱말·존댓말이 조금 다르다(영어보다는 가깝다).
            "pt" => Some(Lang::PtBr),
            // 캐나다·벨기에·스위스 프랑스어도, 스페인·중남미 스페인어도 하나씩(0084).
            "fr" => Some(Lang::Fr),
            "es" => Some(Lang::Es),
            // 오스트리아·스위스 독일어도 하나로(0085).
            "de" => Some(Lang::De),
            "ru" => Some(Lang::Ru),
            "pl" => Some(Lang::Pl),
            _ => None,
        }
    }

    /// 기기의 선호 언어 목록(앞이 우선)에서 우리가 가진 첫 언어. 하나도 없으면 영어.
    pub fn pick<S: AsRef<str>>(preferred: impl IntoIterator<Item = S>) -> Lang {
        preferred
            .into_iter()
            .find_map(|t| Lang::from_tag(t.as_ref()))
            .unwrap_or(Lang::En)
    }

    /// 설정에서 좌우로 넘긴다.
    pub fn cycle(self, d: i8) -> Lang {
        let n = Self::ALL.len() as i32;
        let i = Self::ALL.iter().position(|l| *l == self).unwrap_or(0) as i32;
        Self::ALL[(i + d as i32).rem_euclid(n) as usize]
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn lang() -> Lang {
    Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize % Lang::ALL.len()]
}

pub fn set_lang(l: Lang) {
    let i = Lang::ALL.iter().position(|x| *x == l).unwrap_or(0);
    CURRENT.store(i as u8, Ordering::Relaxed);
}

/// 지금 언어의 표.
pub fn s() -> &'static Strings {
    lang().strings()
}

/// `Tr`을 지금 언어로.
pub fn tr(f: Tr) -> &'static str {
    f(s())
}

/// `{0}`, `{1}` …을 차례로 채운다. 숫자 모양(소수점 자리 등)은 부르는 쪽이 정한다.
pub fn fill(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = template.to_string();
    for (i, a) in args.iter().enumerate() {
        out = out.replace(&format!("{{{i}}}"), &a.to_string());
    }
    out
}

/// 가짜 언어: 영어를 악센트 글자로 바꾸고 40% 늘린다. 자리표시자는 그대로.
/// 늘어난 글이 칸을 넘치면 실제 번역(독일어 등 +30~40%)에서도 넘친다. 악센트가 없는 글은 표를 거치지 않은 글이다.
#[cfg(any(test, feature = "dev"))]
pub fn pseudo_text(s: &str) -> String {
    let mut out = String::from("[");
    let mut in_ph = false;
    for c in s.chars() {
        in_ph = match c {
            '{' => true,
            '}' => false,
            _ => in_ph,
        };
        out.push(if in_ph {
            c
        } else {
            match c {
                'a' => 'à',
                'e' => 'é',
                'i' => 'î',
                'o' => 'ö',
                'u' => 'ü',
                'y' => 'ý',
                'c' => 'ç',
                'n' => 'ñ',
                'A' => 'Å',
                'E' => 'É',
                'I' => 'Î',
                'O' => 'Ö',
                'U' => 'Ü',
                'C' => 'Ç',
                'N' => 'Ñ',
                _ => c,
            }
        });
    }
    let pad = (s.chars().count() * 2).div_ceil(5);
    out.extend(std::iter::repeat_n('~', pad));
    out.push(']');
    out
}

#[cfg(feature = "dev")]
fn pseudo() -> &'static Strings {
    static P: std::sync::OnceLock<Strings> = std::sync::OnceLock::new();
    P.get_or_init(|| {
        let mut p = EN.map(|s| Box::leak(pseudo_text(s).into_boxed_str()));
        p.lang_name = "Pseudo";
        p
    })
}

/// 기기 언어로 시작 언어를 고른다: 선호 목록에서 우리가 가진 첫 언어, 없으면 영어.
/// 웹은 브라우저의 navigator.languages(index.html의 nail_locale 플러그인), 그 밖은 OS 선호 언어(sys-locale).
pub fn detect() -> Lang {
    Lang::pick(preferred_tags())
}

/// 웹: JS가 i번째 선호 언어 태그의 k번째 네 글자를 u32 하나로 접어 준다(문자열 대신 정수, ASCII만).
/// 0이면 끝. 없으면(옛 index.html) miniquad가 빈 함수를 끼워 넣어 0이 된다.
#[cfg(target_arch = "wasm32")]
fn preferred_tags() -> Vec<String> {
    extern "C" {
        fn nail_locale(i: u32, k: u32) -> u32;
    }
    let mut tags = Vec::new();
    for i in 0..8 {
        let mut tag = Vec::new();
        for k in 0..6 {
            // SAFETY: 정수 둘을 받고 정수를 돌려주는 JS 함수(web/index.html).
            let word = unsafe { nail_locale(i, k) };
            if word == 0 {
                break;
            }
            tag.extend(word.to_be_bytes().into_iter().filter(|b| *b != 0));
        }
        if tag.is_empty() {
            break;
        }
        tags.push(String::from_utf8_lossy(&tag).into_owned());
    }
    tags
}

/// miniquad가 플러그인 버전을 맞춰 보는 함수(mq_js_bundle.js의 init_plugins).
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn nail_locale_crate_version() -> u32 {
    2
}

#[cfg(not(target_arch = "wasm32"))]
fn preferred_tags() -> Vec<String> {
    sys_locale::get_locales().collect()
}

macro_rules! strings {
    ($($key:ident),* $(,)?) => {
        /// 언어 하나의 글 전부.
        // 배포 빌드(dev 끔)에서는 개발 메뉴 이름(title_dev)을 쓰지 않는다.
        #[cfg_attr(not(feature = "dev"), allow(dead_code))]
        pub struct Strings {
            $(pub $key: &'static str,)*
        }

        impl Strings {
            /// (키, 글) 전부. 테스트용.
            #[cfg(test)]
            pub fn all(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($key), self.$key)),*]
            }

            /// 이 언어가 쓰는 글자 전부(겹침 없이). 글자 아틀라스를 미리 굽는 데 쓴다(ui::Ui::warm).
            pub fn glyphs(&self) -> String {
                let mut v: Vec<char> = [$(self.$key),*].concat().chars().collect();
                v.extend("·…▶▼▲→←♥♡ï".chars());
                // 표 밖에서 찍는 라틴 글자(버튼 이름 "Enter"·"J", 타이틀 "Naïl", 개발 화면). 빠지면 첫 프레임에 아틀라스가 커진다.
                v.extend((' '..='~').filter(|c| !c.is_whitespace()));
                v.sort_unstable();
                v.dedup();
                v.into_iter().filter(|c| !c.is_whitespace()).collect()
            }

            /// 모든 글을 바꾼 새 표(가짜 언어용).
            #[cfg(feature = "dev")]
            fn map(&self, f: impl Fn(&'static str) -> &'static str) -> Strings {
                Strings { $($key: f(self.$key),)* }
            }
        }
    };
}

strings! {
    lang_name,
    // 인트로·타이틀
    intro_1, intro_2, intro_3, skip_hint,
    title_start, title_settings, title_dev, title_controls, title_pick, version, copyright,
    // 저장 슬롯(docs/decisions/0078)
    title_continue, title_new, slot_overwrite, slot_name, slot_empty, slot_summary, slot_summary_start, slot_resting, slot_erase, slot_erase_again, slots_hint,
    // 나들이 이어하기(0474)
    slot_outing,
    // 설정
    settings, set_sound, set_music, set_shake, set_flash, set_rumble, set_home, set_home_d, set_effects, set_debug, set_language, set_back, on, off, settings_hint, settings_hint_web,
    // 일시정지
    tab_menu, tab_status, tab_talents, tab_bag, tab_journal, tab_map, tab_hint,
    pm_resume, pm_restart, pm_settings, pm_title, pm_restart_ask, pm_title_ask, ask_cancel,
    // 상태
    hp, bare_hands,
    burrow, special, glowbugs,
    // 가방
    bag_combo, equipped, equip_hint, empty_slot, empty_slot_desc, slots,
    // 지도
    map_floor,
    // 저널
    // 환경
    biome_meadow, biome_roots, biome_deep, biome_silk, biome_water, biome_wood, biome_wall, side_ask_q, depth_m, depth_short,
    // 무기
    w_sprout, w_sprout_desc, w_mole, w_mole_desc, w_stone, w_stone_desc, w_venom, w_venom_desc,
    gift_title,
    // 튜토리얼
    tut_move, tut_pickup, tut_attack, tut_burrow, tut_emerge, tut_outro,
    // 컷씬
    cut_skip, op_1, op_2, op_3, op_4,
    // 사망
    dead, dead_hint, dead_final, dead_final_hint,
    // 장신구·가방·필살기(docs/decisions/0017, 0018)
    c_shell, c_shell_desc, c_whisker, c_whisker_desc, c_soil, c_soil_desc, c_flint, c_flint_desc, c_amulet, c_amulet_desc, it_berry, it_berry_desc, it_worm, it_worm_desc, heart_desc, heart_kept_desc, toast_revive, quick_hint, special_name, special_desc, charms_label, charms_none, charm_equip, charm_unequip, bag_items, charm_slots,
    // 모험(docs/decisions/0019)
    toast_save, toast_respawn, toast_fall, toast_fall_root, toast_fall_last, toast_run_lost, toast_boss, gift_charm, gift_elsewhere, map_field, map_dungeon, map_legend, toast_parry,
    // 적 종류·도감·게이지(docs/decisions/0021)
    gauge_rage, gauge_ki, mob_field_mouse, mob_field_mouse_lore, mob_field_mouse_atk, mob_field_mouse_tip, mob_house_mouse, mob_house_mouse_lore, mob_house_mouse_atk, mob_house_mouse_tip, mob_sewer_rat, mob_sewer_rat_lore, mob_sewer_rat_atk, mob_sewer_rat_tip, mob_chipmunk, mob_chipmunk_lore, mob_chipmunk_atk, mob_chipmunk_tip, mob_red_squirrel, mob_red_squirrel_lore, mob_red_squirrel_atk, mob_red_squirrel_tip, mob_shrew, mob_shrew_lore, mob_shrew_atk, mob_shrew_tip, mob_hedgehog, mob_hedgehog_lore, mob_hedgehog_atk, mob_hedgehog_tip, mob_toad, mob_toad_lore, mob_toad_atk, mob_toad_tip, mob_bat, mob_bat_lore, mob_bat_atk, mob_bat_tip, mob_spore, mob_spore_lore, mob_spore_atk, mob_spore_tip, mob_crayfish, mob_crayfish_lore, mob_crayfish_atk, mob_crayfish_tip, mob_strider, mob_strider_lore, mob_strider_atk, mob_strider_tip, mob_mumu, mob_mumu_lore, mob_mumu_atk, mob_mumu_tip, mob_stork, mob_ant, mob_beetle, mob_spider, mob_bumblebee, mob_diving_beetle, mob_caterpillar, mob_wasp, mob_longhorn, mob_slug, mob_mantis, name_mumu, mumu_meet_1, mumu_meet_1b, mumu_b1, mumu_b2, mumu_b3, mumu_b4, mumu_b5, vn_spring, vn_spring_d, jg_side, jg_side_d, jg_mumu, jg_mumu_d, h_water, h_water_d, mob_dummy, mob_dummy_lore, mob_dummy_atk, mob_dummy_tip, w_hp_1, w_hp_2, w_hp_3, w_hp_4, w_pow_1, w_pow_2, w_spd_1, w_spd_2, w_spd_3, w_spd_4,
    // 2장 도감 글(0481): 잡몹 열둘·주인 다섯 — 이야기·공격·요령
    mob_ant_lore, mob_ant_atk, mob_ant_tip, mob_beetle_lore, mob_beetle_atk, mob_beetle_tip, mob_spider_lore, mob_spider_atk, mob_spider_tip, mob_bumblebee_lore, mob_bumblebee_atk, mob_bumblebee_tip, mob_diving_beetle_lore, mob_diving_beetle_atk, mob_diving_beetle_tip, mob_caterpillar_lore, mob_caterpillar_atk, mob_caterpillar_tip, mob_wasp_lore, mob_wasp_atk, mob_wasp_tip, mob_longhorn_lore, mob_longhorn_atk, mob_longhorn_tip, mob_slug_lore, mob_slug_atk, mob_slug_tip, mob_mantis_lore, mob_mantis_atk, mob_mantis_tip, mob_spiderling_lore, mob_spiderling_atk, mob_spiderling_tip, mob_ropekeeper_lore, mob_ropekeeper_atk, mob_ropekeeper_tip, mob_stork_lore, mob_stork_atk, mob_stork_tip, mob_daru_lore, mob_daru_atk, mob_daru_tip, mob_magpies_lore, mob_magpies_atk, mob_magpies_tip, mob_tori_lore, mob_tori_atk, mob_tori_tip, mob_warden_lore, mob_warden_atk, mob_warden_tip,
    // 상태 탭·도감 탭
    tab_bestiary, stat_power, stat_aspd, stat_dig_cd, stat_gauge, stat_weapon, seeds, fmt_secs, fmt_pct, fmt_hp, wallet_note, best_unknown, best_unseen, best_hp, best_pow, best_spd, best_atk, best_tip, best_count,
    // 조작 설정(docs/decisions/0022)
    set_controls, set_licenses, set_fullscreen, title_quit, licenses_hint, act_attack, act_dodge, act_special, act_use_item, act_item_prev, act_item_next, act_map, act_move, ctl_key, ctl_pad, ctl_reset, ctl_wait, ctl_hint, ctl_fixed,
    // 튜토리얼: 라쿤 포포(docs/decisions/0023)
    popo_name, popo_hi, popo_hi2, popo_hi0, op_stop, petal_desc, toast_petal_trail, best_petal, popo_pickup, popo_combo, popo_heavy, popo_burrow, popo_emerge, popo_parry, popo_parry_skip, popo_special, popo_item, popo_item2, popo_menu, popo_save, popo_bye, tut_step, tut_heavy, tut_parry, tut_special, tut_item,
    // 스테이지 고리: 튜토리얼 보스·쉼터·길 지도·가게 (docs/decisions/0030~0032)
    mob_chief, mob_chief_lore, mob_chief_atk, mob_chief_tip, toast_chief, toast_camp, toast_spring, toast_eat_full, toast_goal, tut_boss, popo_glade, bori_name, chief_intro_1, chief_intro_2, chief_beaten_1, chief_beaten_2, chief_beaten_3, chief_beaten_4, chief_beaten_5, camp_1, camp_2, camp_3, camp_again, bori_1, bori_2, bori_3, seat_1, node_burrow, node_burrow_desc, node_nest, node_nest_desc, node_cache, node_cache_desc, node_spring, node_spring_desc, node_elite, node_elite_desc, node_boss, node_boss_desc, node_warren, node_warren_desc, node_unknown, node_unknown_desc, route_title, route_hint_back, shop_title, shop_seeds, shop_hi, shop_poor, shop_full, shop_thanks, shop_price, shop_heart, shop_heart_desc, shop_hint, ia_shop, ia_talk, ia_look, ia_open, ia_route, map_camp,
    // 가게: 사기 전에 묻기
    shop_confirm, shop_yes, shop_no,
    // 장치별 안내(키보드·패드·터치)
    v_touch, v_touch_out, v_touch_here, v_drag, v_stick, title_controls_touch, tab_hint_touch, route_hint_back_touch,
    // 이야기 컷씬: 오프닝·보리·모모·엔딩(docs/decisions/0037, 0039)
    name_mom, name_halmae, name_momo, op_n1, op_n2, op_n3, op_mom_1, op_mom_2, bori_free, momo_r1, momo_r2, momo_r3, momo_r4, momo_r5, half_1, half_2, half_3, half_4, half_5, true_1, true_2, true_3, true_4, epi_1, epi_2, epi_clover,
    // 다회차: 앨범·도움 모드·기록 지우기·깨어날 때 한마디(docs/decisions/0041)
    title_album, album_count, album_hint, album_close, album_hint_touch, album_close_touch, set_assist, ast_resist, ast_resist_d, ast_scaling, ast_go_on, ast_go_on_d, ast_tells, ast_tells_d, ast_parry, ast_parry_d, set_erase, set_erase_confirm, ret_first, ret_roots, ret_bori, ret_assist, ret_ten, run_again, run_again_bori,
    // 런의 끝(docs/decisions/0042)
    node_deepest, node_deepest_desc, run_after_half, deep_sub, deep_1, deep_goal, deep_k1, deep_k2, deep_k3, deep_last, deep_final_hint, deep_wrap, deep_sleep,
    // 실뜨기(docs/decisions/0043)
    knot_title, knot_intro, knot_level, knot_bonus, knot_none, knot_locked, knot_hint, knot_1, knot_2, knot_3, knot_4, knot_5, knot_6, knot_7, knot_8, knot_9, knot_10, toast_knot_open,
    // 오늘의 굴(docs/decisions/0044)
    // 마을(docs/decisions/0045)
    village_name, village_seeds, decor_owned, decor_hi, decor_poor, decor_thanks, decor_hint, decor_tab, pack_tab, pack_pouch, pack_berry_d, pack_worm_d, pack_pouch_d, pack_full, pack_thanks, toast_pack, toast_node_bank, decor_1, decor_2, decor_3, decor_4, decor_5, decor_6, decor_1_d, decor_2_d, decor_3_d, decor_4_d, decor_5_d, decor_6_d, decor_8_d, decor_9_d, decor_10, decor_10_d, decor_11, decor_11_d, decor_12, decor_12_d, decor_journal, decor_journal_d, pack_hint, pack_back, tap_again, pack_now, village_intro, halmae_arrive, ia_decor, ia_descend, ia_knots,
    // 모모(docs/decisions/0046)
    mob_momo, mob_momo_lore, mob_momo_atk, mob_momo_tip, momo_meet_1, momo_meet_1b, momo_meet_2, momo_meet_2b, momo_meet_3, momo_meet_3b, momo_flee_1, momo_flee_2, momo_flee_wait, momo_petal, momo_r6, momo_r7, seat_p1, seat_p2, seat_p3, momo_v1, momo_v2, momo_v3, bori_momo, popo_momo, momo_v4, momo_v2_home, bori_clover, halmae_clover,
    // 큰 나무의 재주(docs/decisions/0047)
    tal_burrow, tal_burrow_a, tal_burrow_a_desc, tal_burrow_b, tal_burrow_b_desc, tal_parry, tal_parry_a, tal_parry_a_desc, tal_parry_b, tal_parry_b_desc, tal_drill, tal_drill_a, tal_drill_a_desc, tal_drill_b, tal_drill_b_desc, tal_eat, tal_eat_a, tal_eat_a_desc, tal_eat_b, tal_eat_b_desc, tal_parry_momo, tal_parry_momo_a, tal_parry_momo_a_desc, tal_parry_momo_b, tal_parry_momo_b_desc, tal_eat_momo, tal_eat_momo_a, tal_eat_momo_a_desc, tal_eat_momo_b, tal_eat_momo_b_desc, tal_parry_doto, tal_parry_doto_a, tal_parry_doto_a_desc, tal_parry_doto_b, tal_parry_doto_b_desc, tal_eat_doto, tal_eat_doto_a, tal_eat_doto_a_desc, tal_eat_doto_b, tal_eat_doto_b_desc, tal_hop, tal_hop_a, tal_hop_a_desc, tal_hop_b, tal_hop_b_desc, tal_chain, tal_chain_a, tal_chain_a_desc, tal_chain_b, tal_chain_b_desc, c_clover, c_clover_desc, c_cotton, c_cotton_desc, c_crown, c_crown_desc, c_knot, c_knot_desc, tree_title, tree_light, tree_awake, tree_equip, tree_unequip, tree_on, tree_off, tree_hint, ia_tree, toast_camp_bank, tree_intro,
    // 저널(docs/decisions/0048)
    cat_story, cat_fight, cat_explore, cat_neighbors, cat_village, j_reward, j_claim, j_progress, j_toast, r_light, r_decor, r_charm, decor_7, decor_8, decor_9, c_bell, c_bell_desc, c_thread, c_thread_desc, c_petal, c_petal_desc, jg_tutorial, jg_tutorial_d, jg_bori, jg_bori_d, jg_camp, jg_camp_d, jg_deeper, jg_deeper_d, jg_deepest, jg_deepest_d, jg_momo1, jg_momo1_d, jg_momo3, jg_momo3_d, jg_kills, jg_kills_d, jg_kills2, jg_kills2_d, jg_ambush, jg_ambush_d, jg_ambush2, jg_ambush2_d, jg_parry, jg_parry_d, jg_parry2, jg_parry2_d, jg_drill, jg_drill_d, jg_slam, jg_slam_d, jg_finisher, jg_finisher_d, jg_chest, jg_chest_d, jg_chest2, jg_chest2_d, jg_spring, jg_spring_d, jg_berry, jg_berry_d, jg_runs, jg_runs_d, jg_falls, jg_falls_d, jg_mobs, jg_mobs_d, jg_mobs2, jg_mobs2_d, jg_light, jg_light_d, jg_talent, jg_talent_d, jg_talent2, jg_talent2_d, jg_decor, jg_decor_d, jg_decor2, jg_decor2_d, jg_knot, jg_knot_d, jg_mobs3, jg_mobs3_d, jg_heavy, jg_heavy_d, jg_heavy2, jg_heavy2_d, jg_bowl, jg_bowl_d, jg_break, jg_break_d, j_done, j_waiting, j_quest_seek,
    // 저널 보상이 어디 있나(docs/decisions/0050)
    j_got_light, j_got_seeds, j_got_decor, j_got_charm,
    // 상태 탭의 재주(docs/decisions/0047)
    stat_talents, tal_none,
    // 도감 설명 쪽(docs/decisions/0051)
    best_lore,
    // 이웃 말 걸기(docs/decisions/0051)
    bori_t_momo, bori_t_halmae, bori_t_falls, bori_t_tree, momo_t_deep, momo_t_bori,
    // 도토(docs/decisions/0052)
    mob_doto, mob_doto_lore, mob_doto_atk, mob_doto_tip, name_doto, doto_meet_1, doto_meet_1b, doto_b1, doto_b2, doto_b3, doto_b4, doto_b5, doto_b6, doto_memory, doto_v1, doto_v2, doto_v3, bori_t_doto, momo_t_doto, popo_doto, sig_venom_d, sig_venom, sig_thorns, sig_thorns_d, sig_split, sig_split_d, tree_path, tree_path_one, tree_short, tree_pick_other, tree_always, tree_on_far, tree_off_far, jg_doto, jg_doto_d, jg_true, jg_true_d,
    // 수수(docs/decisions/0053)
    name_susu, susu_1, susu_2, susu_3, susu_4, susu_5, susu_v1, susu_v2, susu_v3, susu_v3_open, jg_susu, jg_susu_d,
    // 진행을 따르는 이웃 말 더(docs/decisions/0053)
    bori_t_susu, bori_t_true, momo_t_knot, momo_t_true, doto_t_venom, doto_t_true, popo_true,
    // 콩이(docs/decisions/0054)
    mob_kongi, mob_kongi_lore, mob_kongi_atk, mob_kongi_tip, name_kongi, mob_clover, mob_clover_lore, mob_clover_atk, mob_clover_tip, name_clover, clover_meet_1, clover_meet_1b, clover_meet_momo_1, clover_meet_momo_1b, clover_b1, clover_cocoon, toast_cocoon, kongi_meet_1, kongi_meet_1b, kongi_b1, kongi_b2, kongi_b3, kongi_b4, kongi_b5, kongi_b6, kongi_door, kongi_v1, kongi_v2, kongi_v3, clover_b2, clover_b3, clover_b2_momo, clover_b3_momo, clover_v1, clover_v2, clover_v3, toast_shell, toast_spines, toast_thorn, toast_thorn_momo, toast_web, toast_web_momo, toast_guard_break, jg_kongi, jg_kongi_d, jg_clover, jg_clover_d,
    // 실의 꿈(docs/decisions/0055)
    dream_title, dream_intro, dream_locked, dream_all, dream_none, dream_legend, dream_hint, toast_dream_in, toast_dream_next, toast_dream_win, toast_dream_best, toast_dream_wake, ia_dream, halmae_dream, jg_dream, jg_dream_d, jg_dream2, jg_dream2_d,
    // 주인공 이름(한국어는 나일, docs/decisions/0057)
    name_nail,
    // 모모와 내려가기(docs/decisions/0056)
    w_kick, w_kick_desc, toast_shell_momo, stat_hop_cd, pick_title, pick_title_dream, pick_nail, pick_momo, pick_clears, pick_hint, mend_1, mend_2, mend_3, mend_4, run_momo, seat_momo, halmae_petal, jg_momo_deep, jg_momo_deep_d,
    // 모모·도토로 풀린 지역 걷기(0475)
    pick_title_out, pick_hint_out, ia_swap, walk_nail_first, pm_restart_ask_out, walk_nail_pond, walk_nail_boughs, walk_nail_pass, walk_nail_post, walk_nail_step, h_walkers, h_walkers_d,
    // 안내 화면(docs/decisions/0178)
    pm_help, h_move, h_move_d, h_combo, h_combo_d, h_heavy, h_heavy_d, h_burrow, h_burrow_d, h_parry, h_parry_d, h_special, h_special_d, h_eat, h_eat_d, h_enemy, h_enemy_d, h_loot, h_loot_d, h_camp, h_camp_d, h_gear, h_gear_d, h_break, h_break_d,
    // 플레이어블 도토(0195)
    pick_doto, stat_leap_cd, toast_shell_doto, toast_thorn_doto, toast_web_doto, toast_stream, toast_stream_momo, toast_stream_doto, gauge_acorn, w_acorn, w_acorn_desc, w_briar, w_briar_desc, w_pebble, w_pebble_desc, w_petal, w_petal_desc, w_pine, w_pine_desc, w_walnut, w_walnut_desc, w_chestnut, w_chestnut_desc, w_beetle, w_beetle_desc, gift_weapon, r_weapon, jg_momo2, jg_momo2_d, jg_doto2, jg_doto2_d, kongi_pebble, tal_leap, tal_leap_a, tal_leap_a_desc, tal_leap_b, tal_leap_b_desc, tal_bury, tal_bury_a, tal_bury_a_desc, tal_bury_b, tal_bury_b_desc, tb_root, tb_branch, tb_leaf,     bn_stun, bn_stun_d,   bn_knock, bn_knock_d, bn_haste, bn_haste_d, bn_beat, bn_beat_d, bn_charge, bn_charge_d, bn_ki, bn_ki_d, bn_edge, bn_edge_d, bn_deep_breath, bn_deep_breath_d, bn_quake, bn_quake_d, bn_tremor, bn_tremor_d, bn_drill_edge, bn_drill_edge_d, bn_long_bore, bn_long_bore_d, bn_parry_light, bn_parry_light_d, bn_far_hop, bn_far_hop_d, bn_quick_hop, bn_quick_hop_d, bn_stomp, bn_stomp_d, bn_daze, bn_daze_d, bn_extra_hop, bn_extra_hop_d, bn_spring, bn_spring_d, bn_big_nut, bn_big_nut_d, bn_cache, bn_cache_d, bn_blast, bn_blast_d, bn_fuse, bn_fuse_d, bn_bound, bn_bound_d, bn_nimble, bn_nimble_d, bn_scamper, bn_scamper_d, bn_aftershock, bn_aftershock_d, bn_earth_claw, bn_earth_claw_d, bn_pins, bn_pins_d, bn_ricochet, bn_ricochet_d, bn_speed, bn_speed_d,
    c_pinecone, c_pinecone_desc, c_acorn_cap, c_acorn_cap_desc, c_maple, c_maple_desc, c_glove, c_glove_desc, c_wormmap, c_wormmap_desc, c_incisor, c_incisor_desc, c_dandelion, c_dandelion_desc, c_dew, c_dew_desc, c_clover_ring, c_clover_ring_desc, c_cheek, c_cheek_desc, c_comb, c_comb_desc, c_resin, c_resin_desc, c_beanpod, c_beanpod_desc, c_wheel, c_wheel_desc, c_sandbag, c_sandbag_desc, jg_doto_deep, jg_doto_deep_d,
    set_tells,
    // 굴 미니맵·지도(0315)
    set_minimap, h_map, h_map_d,
    // 지도 탭의 층·범례(0316)
    map_layer_here, map_layer_road, map_layer_atlas, map_here, map_unseen, map_reward, map_long, map_chest, map_end,
    // 안내 나누기·마을 수첩(0269 2.6·2.7)
    h_signs, h_signs_d, h_road, h_road_d, h_hazards, h_hazards_d, h_nodes, h_nodes_d, h_tree, h_tree_d, h_journal, h_journal_d, h_knot, h_knot_d, notes_tab, vn_tree, vn_tree_d, vn_fire, vn_fire_d, vn_gate, vn_gate_d, vn_popo_d, vn_seat, vn_seat_d, vn_bori_d, vn_momo_d, vn_doto_d, vn_kongi_d, vn_clover_d, vn_halmae_d, vn_loop, vn_loop_d,
    h_doto, h_doto_d, h_kongi, h_kongi_d, h_run, h_run_d, h_rooms, h_rooms_d, enc_waves, enc_wave_next, enc_ambush, enc_hold, enc_hold_done, enc_hold_hud, enc_waves_hud,
    // 놓아준 뒤의 이야기(0270)
    halmae_half, halmae_true, hc_half_nail, hc_half_momo, hc_half_doto, hc_half_a, hc_half_b, hc_true_nail, hc_true_momo, hc_true_doto, hc_true_a, hc_true_b, kongi_t_halmae, kongi_t_halmae_true, clover_t_halmae, clover_t_halmae_true, susu_t_halmae, susu_t_halmae_true, doto_t_halmae, doto_t_halmae_true, nail_t_halmae, nail_t_halmae_true, half_1_again, half_2_again, deep_1_again, deep_1_again_momo, deep_1_again_doto, rep_half, rep_true_1, rep_true_2, mend_3_done, mend_4_done, dend_3_done, dend_4_done, mem_1, mem_2, mem_3, mem_4, mem_5, mem_6, halmae_memory, halmae_memory_true, jg_memory, jg_memory_d, h_memory, h_memory_d, tale_popo_t, tale_popo, tale_bori_t, tale_bori, tale_momo_t, tale_momo, tale_doto_t, tale_doto, tale_kongi_t, tale_kongi, tale_clover_t, tale_clover, r_tale, j_got_tale, jg_all_back, jg_all_back_d, q_popo_ask, q_popo_found, q_popo_thanks, q_bori_ask, q_bori_found, q_bori_thanks, q_momo_ask, q_momo_found, q_momo_thanks, q_doto_ask, q_doto_found, q_doto_thanks, jg_q_popo, jg_q_popo_d, jg_q_bori, jg_q_bori_d, jg_q_momo, jg_q_momo_d, jg_q_doto, jg_q_doto_d, h_quest, h_quest_d, gift_quest, gift_heart, gift_found, petal_name, q_popo_item, q_bori_item, q_momo_item, q_doto_item, q_susu_ask, q_susu_item, q_susu_found, q_susu_thanks, q_kongi_ask, q_kongi_item, q_kongi_found, q_kongi_thanks, q_clover_ask, q_clover_item, q_clover_found, q_clover_thanks, jg_q_susu, jg_q_susu_d, jg_q_kongi, jg_q_kongi_d, jg_q_clover, jg_q_clover_d, tale_susu_t, tale_susu, tale_kongi_ball_t, tale_kongi_ball, tale_clover_kits_t, tale_clover_kits, vn_tr_popo, vn_tr_popo_d, vn_tr_bori, vn_tr_bori_d, vn_tr_momo, vn_tr_momo_d, vn_tr_doto, vn_tr_doto_d, vn_tr_susu, vn_tr_susu_d, vn_tr_kongi, vn_tr_kongi_d, vn_tr_clover, vn_tr_clover_d, vn_lamps, vn_lamps_d, ia_garden, garden_tab, garden_say, garden_flower, garden_berry, garden_empty, garden_ripe, garden_plant, garden_growing, garden_ripe_berry, garden_ripe_flower, garden_planted, garden_wait, garden_picked, garden_moved, garden_replant, garden_acorn, garden_sapling, garden_say_acorn, garden_plant_acorn, garden_ripe_oak, garden_oak_moved, bloom_blue, bloom_violet, bloom_pink, bloom_lavender, bloom_marigold, bloom_yellow, garden_stock, h_garden, h_garden_d, garden_hint,
    run_doto, seat_doto, nail_v1, nail_v2, nail_v_momo, nail_v_doto, dend_1, dend_2, dend_3, dend_4, doto_t_deep,
    // 캐릭터마다 다른 필살기 설명·대사(0264)
    special_desc_momo, special_desc_doto, momo_meet_1_doto, momo_meet_1b_doto, momo_meet_2b_doto, momo_meet_3b_doto, momo_r3_doto, clover_b3_doto, deep_k3_momo, deep_k3_doto, deep_wrap_momo, deep_wrap_doto, momo_t_doto_self, momo_t_true_doto, bori_t_doto_self, bori_t_momo_self, doto_t_deep_momo, toast_save_failed,
    // 이웃이 캐릭터마다 하는 말·주는 것, 물웅덩이, 회피 이름(0265)
    susu_v1_momo, susu_v1_doto, kongi_v2_momo, kongi_v2_doto, kongi_v3_momo, kongi_v3_doto, kongi_b4_momo, kongi_b4_doto, kongi_stone, act_dodge_momo, act_dodge_doto,
    // 무기 다시 짜기: 수수의 가벼운 무기·콩이의 호두(0266)
    w_sandal, w_sandal_desc, w_seeds, w_seeds_desc, susu_sandal, susu_seeds, kongi_walnut,
    doto_t_true_momo,
    lamp_tab,
    lamp_say,
    lamp_next,
    lamp_done,
    lamp_later,
    lamp_other,
    lamp_poor,
    lamp_popo_1_t,
    lamp_popo_1_1,
    lamp_popo_1_2,
    lamp_popo_1_3,
    lamp_popo_1_4,
    lamp_popo_1_5,
    lamp_popo_2_t,
    lamp_popo_2_1,
    lamp_popo_2_2,
    lamp_popo_2_3,
    lamp_popo_2_4,
    lamp_popo_3_t,
    lamp_popo_3_1,
    lamp_popo_3_2,
    lamp_popo_3_3,
    lamp_popo_3_4,
    lamp_popo_3_5,
    lamp_bori_1_t,
    lamp_bori_1_1,
    lamp_bori_1_2,
    lamp_bori_1_3,
    lamp_bori_1_4,
    lamp_bori_1_5,
    lamp_bori_2_t,
    lamp_bori_2_1,
    lamp_bori_2_2,
    lamp_bori_2_3,
    lamp_bori_2_4,
    lamp_bori_2_5,
    lamp_bori_3_t,
    lamp_bori_3_1,
    lamp_bori_3_2,
    lamp_bori_3_3,
    lamp_bori_3_4,
    lamp_bori_3_5,
    lamp_momo_1_t,
    lamp_momo_1_1,
    lamp_momo_1_2,
    lamp_momo_1_3,
    lamp_momo_1_4,
    lamp_momo_1_5,
    lamp_momo_2_t,
    lamp_momo_2_1,
    lamp_momo_2_2,
    lamp_momo_2_3,
    lamp_momo_2_4,
    lamp_momo_3_t,
    lamp_momo_3_1,
    lamp_momo_3_2,
    lamp_momo_3_3,
    lamp_momo_3_4,
    lamp_momo_3_5,
    lamp_doto_1_t,
    lamp_doto_1_1,
    lamp_doto_1_2,
    lamp_doto_1_3,
    lamp_doto_1_4,
    lamp_doto_1_5,
    lamp_doto_2_t,
    lamp_doto_2_1,
    lamp_doto_2_2,
    lamp_doto_2_3,
    lamp_doto_2_4,
    lamp_doto_2_5,
    lamp_doto_3_t,
    lamp_doto_3_1,
    lamp_doto_3_2,
    lamp_doto_3_3,
    lamp_doto_3_4,
    lamp_doto_3_5,
    lamp_kongi_1_t,
    lamp_kongi_1_1,
    lamp_kongi_1_2,
    lamp_kongi_1_3,
    lamp_kongi_1_4,
    lamp_kongi_1_5,
    lamp_kongi_2_t,
    lamp_kongi_2_1,
    lamp_kongi_2_2,
    lamp_kongi_2_3,
    lamp_kongi_2_4,
    lamp_kongi_2_5,
    lamp_kongi_3_t,
    lamp_kongi_3_1,
    lamp_kongi_3_2,
    lamp_kongi_3_3,
    lamp_kongi_3_4,
    lamp_kongi_3_5,
    lamp_clover_1_t,
    lamp_clover_1_1,
    lamp_clover_1_2,
    lamp_clover_1_3,
    lamp_clover_1_4,
    lamp_clover_1_5,
    lamp_clover_2_t,
    lamp_clover_2_1,
    lamp_clover_2_2,
    lamp_clover_2_3,
    lamp_clover_2_4,
    lamp_clover_2_5,
    lamp_clover_3_t,
    lamp_clover_3_1,
    lamp_clover_3_2,
    lamp_clover_3_3,
    lamp_clover_3_4,
    lamp_clover_3_5,
    // 2장 걷는 지도(0332)
    atlas_title, atlas_enter, atlas_later, atlas_seen, atlas_close, atlas_tap, atlas_hurry, site_village, site_head, site_verge, site_hill, site_water, site_canopy, site_garden, site_beyond,
    // 2장 야영 자리(0333)
    ia_rest, ia_stall, ia_map, ia_home, toast_rested,
    // 2장 프롤로그(0336, script.md P-1~P-5): pro<장면>_<차례>, 내레이션은 _n
    pro1_n1, pro1_1, pro1_2, pro1_n2, pro1_3, pro1_4, pro1_5, pro1_6, pro1_n3, pro1_7, pro1_8, pro1_n4, pro1_9, pro1_10, pro1_11, pro1_n5, pro1_12, pro1_13, pro1_14, pro2_1, pro2_2, pro2_3, pro2_4, pro2_5, pro2_6, pro2_7, pro2_8, pro2_9, pro2_10, pro2_11, pro3_n1, pro3_1, pro3_2, pro3_3, pro3_4, pro3_5, pro3_6, pro3_7, pro3_n2, pro4_n1, pro4_1, pro4_2, pro4_n2, pro4_3, pro4_4, pro4_5, pro4_6, pro5_n1, pro5_n2, pro5_1, pro5_2, pro5_3, pro5_4, pro5_n3,
    // 2장 햇볕 언덕(0342, script.md H-1~H-3): hill<장면>_<차례>, 라미의 한마디 rami_c*
    name_rami, card_rami, ia_read, hill1_1, hill1_2, hill1_3, hill1_4, hill1_5, hill1_6, hill1_7, hill1_8, hill1_9, hill1_10, hill1_11, hill1_12, rami_c1, rami_c2, rami_c3, hill2_mouth, hill2_grass, hill2_edge, hill2_seeds, hill2_c1, hill2_c2, hill2_c3, hill2_cn, hill2_c4, hill2_c5, hill2_c6, hill2_c7, hill3_1, hill3_2, hill3_3, hill3_4, hill3_5, hill3_n1, hill3_6, hill3_7, hill3_8, hill3_9, hill3_10, hill3_11,
    // 둥지 어귀(0347, script.md H-4): 작은 들쥐 name_pup, hill4_*
    name_pup, hill4_1, hill4_2, hill4_n1, hill4_3, hill4_4, hill4_5, hill4_6, hill4_lost, hill4_7, hill4_8, hill4_9,
    // 외나무 마루(0349, script.md H-5·H-6): 황새의 이름 카드 card_stork, hill5_*·hill6_*
    card_stork, hill5_n1, hill5_1, hill5_2, hill5_3, hill5_4, hill5_5, hill5_n2, hill5_6, hill6_n1, hill6_n2, hill6_1, hill6_2, hill6_3, hill6_n3, hill6_4, hill6_5, hill6_n4, hill6_6, hill6_7, hill6_8, hill6_9, hill6_10, hill6_11, hill6_n5, hill6_12, hill6_13,
    // 바람 아래의 표지·원정대 귀환(0351, script.md H-7·H-8): hill7_*·hill8_*, 판자 곁 라미 rami_b*
    hill7_1, hill7_2, hill7_3, hill7_4, hill7_n1, hill7_5, hill7_6, hill7_7, hill7_8, hill7_n2, hill8_1, hill8_2, hill8_3, hill8_n1, hill8_4, hill8_5, hill8_6, hill8_0m, hill8_0r, rami_b1, rami_b2, rami_s1, rami_s2, rami_d1, rami_d2, dudu_n, dudu_1, dudu_2, dudu_3, dudu_4, c2_hill_bori, c2_hill_momo, c2_hill_clover, cat_wild, jg_c2_open, jg_c2_open_d, jg_c2_rami, jg_c2_rami_d, jg_c2_seeds, jg_c2_seeds_d, jg_c2_together, jg_c2_together_d, jg_c2_hill, jg_c2_hill_d, h_wild, h_wild_d, h_grass, h_grass_d, h_ledge, h_ledge_d, h_read, h_read_d, h_together, h_together_d, h_guard, h_guard_d, h_diver, h_diver_d, rami_pa1, rami_pa2, paths_popo, rami_pa4, rami_pw1, rami_pd1, path_0, path_1, path_2, path_drawn, path_done, bloom_0, bloom_1, bloom_2, bloom_all, bee_1, charm_1, ia_cave, ia_out, cave_1, cave_water_1, cave_wood_1, cave_wall_1, mantis_1, mantis_2, mantis_3, bt_hill_arrive_1, bt_hill_arrive_2, bt_hill_wind_1, bt_hill_wind_2, bt_hill_wind_3, bt_hill_grass_1, bt_hill_won_1, bt_hill_won_2, bt_hill_wonm_1, bt_hill_wonm_2, bt_hill_wonm_3, bt_hill_mwalk_1, bt_hill_mwalk_2, bt_hill_mwalk_3, bt_hill_cave_1, bt_hill_cave_2, bt_hill_clack_1, bt_hill_clack_2, bt_hill_clack_3, bt_hill_quiet_1, bt_hill_quiet_2, bt_hill_hurt_1, bt_camp_stall_1, bt_camp_stall_2, bt_camp_stall_3, bt_camp_stall_4, bt_camp_momo_1, bt_camp_momo_2, bt_camp_momo_3, bt_camp_momo_4, bt_camp_momo_5, bt_camp_board_1, bt_camp_board_2, bt_camp_board_3, bt_resume_me, bt_resume_popo, bt_resume_momo, c2_momo_ask, c2_momo_thanks, ia_hop, toast_no_hop, h_hands, h_hands_d, toast_hand, hand_momo_d, hand_kongi_d, hand_susu_d, hand_doto_d, hand_unknown, hand_self, camp_mouth, camp_ridge, camp_field, camp_shade, vn_bloom, vn_bloom_d, vn_chime, vn_chime_d,
    // 새 사람들의 등불(0472)
    ia_lamp, ia_call, wl_ask1, wl_ask2, wl_poor, wl_yes, wl_no, wl_cost, toast_wl_light, toast_wl_marks, toast_wl_boat, toast_wl_basket, toast_wl_knot, toast_knot_tied, toast_knot_untied, map_not_seen, map_all_seen, h_rlamps, h_rlamps_d, wl_rami1_t, wl_rami1_1, wl_rami1_2, wl_rami1_3, wl_rami1_4, wl_rami1_5, wl_rami2_t, wl_rami2_1, wl_rami2_2, wl_rami2_3, wl_rami2_4, wl_rami2_5, wl_rami2_6, wl_miru1_t, wl_miru1_1, wl_miru1_2, wl_miru1_3, wl_miru1_4, wl_miru1_5, wl_miru1_6, wl_miru1_7, wl_miru2_t, wl_miru2_1, wl_miru2_2, wl_miru2_3, wl_miru2_4, wl_miru2_5, wl_miru2_6, wl_hami1_t, wl_hami1_1, wl_hami1_2, wl_hami1_3, wl_hami1_4, wl_hami1_5, wl_hami2_t, wl_hami2_1, wl_hami2_2, wl_hami2_3, wl_hami2_4, wl_hami2_5, wl_tori1_t, wl_tori1_1, wl_tori1_2, wl_tori1_3, wl_tori1_4, wl_tori1_5, wl_tori2_t, wl_tori2_1, wl_tori2_2, wl_tori2_3, wl_tori2_4, wl_tori2_5, wl_tori2_6, wl_warden1_t, wl_warden1_1, wl_warden1_2, wl_warden1_3, wl_warden1_4, wl_warden1_5, wl_warden1_6, wl_warden2_t, wl_warden2_1, wl_warden2_2, wl_warden2_3, wl_warden2_4, wl_warden2_5, wl_warden2_6,
    // 2장 물가 숲(M5, script.md W-1·W-2): 나루지기 미루 name_miru, water<장면>_<차례>, 미루·모모의 한마디 miru_c*·miru_u*·momo_w*
    name_miru, card_miru, water1_1, water1_2, water1_3, water1_4, water1_5, water1_n1, water1_6, water1_7, water1_n2, water1_8, water1_9, water1_10, miru_c1, miru_c2, miru_u1, miru_u2, momo_w1, momo_w2, water2_pool, water2_fish, water2_r1, water2_r2, water2_r3, water2_r4, water2_done1, water2_done2,
    // 황새 두두의 이름 name_dudu: H-6에서 지어 준 뒤의 도감·꿈(그 전엔 mob_stork)
    name_dudu,
    // 2장 물가 숲 W-3(M5-2, `jam`): 둑 목수 다루 name_daru·card_daru, 걸린 가지·물벽 water3_*
    name_daru, card_daru, water3_1, water3_2, water3_3, water3_4, water3_5, water3_6, water3_7, water3_8, water3_9, water3_n1, water3_10,
    water4_1, water4_2, water4_3, water4_n1, water4_4, water4_5, water4_6, water4_n2, water4_7, water4_8,
    // 나루의 밤 둘째 토막(0365): 떠내려가는 배·섬에 닿음·통나무 안내
    water4_n3, ia_board, ia_land, h_logs, h_logs_d,
    // 나루의 밤 셋째 토막·날이 샘(0366): 섬의 솟는 구멍·W-4 끝·안내
    water4_9, water4_10, water4_11, water4_n4, water4_12, water4_13, water4_14, water4_15, water4_16, water4_n5, h_seeps, h_seeps_d, h_boat, h_boat_d, ia_moor, water5_n1, water5_1, water5_2, water5_3, water5_4, water5_5, water5_6, water5_7, water5_8, water5_9, water5_10, water5_n2, water5_11, water5_12, water6_n1, water6_1, water6_2, water6_n2, water6_3, water6_4, water6_5, water6_6, water6_7, water6_8, water6_9, water6_n3, water6_10, water7_n1, water7_1, water7_2, water7_3, water7_4, water7_n2, water7_5, water7_n3, water7_6, water7_7, water7_n4, water7_n5, water7_8, water7_9, water7_10, water7_11, water7_n6, water7_12, water8_n1, water8_1, water8_n2, water8_2, water8_3, water8_4, water8_n3, water8_5, water8_6, water8_7, gate_m1, gate_m2, gate_d1, gate_d2, otter_kid_n, otter_kid_1, otter_kid_2, otter_kid_3, otter_kid_4, otter_kid_wait, shell_found_1, otter_kid_5, otter_kid_n2, otter_kid_6, otter_kid_n3, otter_kid_chat, fish_seen_1, fish_seen_2, fish_found_n, fish_found_1, fish_found_mumu, fish_found_2, vn_fish, vn_fish_d, water9_n1, water9_1, water9_2, water9_3, water9_4, water9_n2, water9_5, water9_6, c2_water_kongi, h_sluice, h_sluice_d, h_longhorn, h_longhorn_d, h_snare, h_snare_d, h_jay, h_jay_d, jg_c2_miru, jg_c2_miru_d, jg_c2_creek, jg_c2_creek_d, jg_c2_dawn, jg_c2_dawn_d, jg_c2_docks, jg_c2_docks_d, jg_c2_home, jg_c2_home_d, jg_c2_answers, jg_c2_answers_d, bt_water_arrive_1, bt_water_arrive_2, bt_water_bed_1, bt_water_jam_1, bt_water_jam_2, bt_water_jam_3, bt_water_won_1, bt_water_won_2, bt_water_hurt_1, bt_water_reeds_1, bt_water_pole_1, bt_water_pole_2, bt_water_pole_3, bt_camp_miru_1, bt_camp_miru_2, bt_camp_miru_3, bt_camp_miru_4, bt_camp_daru_1, bt_camp_daru_2, bt_camp_daru_3, bt_camp_daru_4, bt_camp_dawn_1, bt_camp_dawn_2, bt_camp_dawn_3,
    // 발자국: 물가의 끝·수관·정원·바람 너머·다시 걷기(0477)
    jg_c2_dam, jg_c2_dam_d, jg_c2_canopy, jg_c2_canopy_d, jg_c2_lift, jg_c2_lift_d, jg_c2_rings, jg_c2_rings_d, jg_c2_kid, jg_c2_kid_d, jg_c2_trail, jg_c2_trail_d, jg_c2_yards, jg_c2_yards_d, jg_c2_survey, jg_c2_survey_d, jg_c2_oak, jg_c2_oak_d, jg_c2_caught, jg_c2_caught_d, jg_c2_packs, jg_c2_packs_d, jg_c2_ropes, jg_c2_ropes_d, jg_c2_bridge, jg_c2_bridge_d, jg_c2_rewalk, jg_c2_rewalk_d,
    // 언덕의 무기 셋(0358)
    w_twig, w_twig_desc, w_feather, w_feather_desc, w_burr, w_burr_desc, cave_gift_twig, cave_gift_feather, cave_gift_burr,
    w_rootcap, w_rootcap_desc, w_pincer, w_pincer_desc, w_reed, w_reed_desc, w_skip, w_skip_desc, w_mussel, w_mussel_desc,
    w_sting, w_sting_desc, w_bough, w_bough_desc, w_samara, w_samara_desc, w_horn, w_horn_desc,
    cave_gift_rootcap, cave_gift_pincer, cave_gift_reed, cave_gift_skip, cave_gift_mussel,
    cave_gift_sting, cave_gift_bough, cave_gift_samara, cave_gift_horn,
    w_scythe, w_scythe_desc, w_goo, w_goo_desc, w_clod, w_clod_desc, w_cup, w_cup_desc,
    cave_gift_scythe, cave_gift_goo, cave_gift_clod, cave_gift_cup,
    // 콩이 플레이어블(0372)
    pick_kongi,
    act_dodge_kongi,
    stat_curl_cd,
    toast_shell_kongi,
    toast_thorn_kongi,
    toast_web_kongi,
    toast_stream_kongi,
    deep_wrap_kongi,
    tal_roll,
    special_desc_kongi,
    deep_k3_kongi,
    gauge_grit,
    w_bark,
    w_bark_desc,
    tal_parry_kongi,
    tal_parry_kongi_a,
    tal_parry_kongi_a_desc,
    tal_parry_kongi_b,
    tal_parry_kongi_b_desc,
    tal_eat_kongi,
    tal_eat_kongi_a,
    tal_eat_kongi_a_desc,
    tal_eat_kongi_b,
    tal_eat_kongi_b_desc,
    tal_curl,
    tal_curl_a,
    tal_curl_a_desc,
    tal_curl_b,
    tal_curl_b_desc,
    tal_roll_a,
    tal_roll_a_desc,
    tal_roll_b,
    tal_roll_b_desc,
    sig_quake,
    sig_quake_d,
    bn_shell,
    bn_shell_d,
    bn_rebound,
    bn_rebound_d,
    bn_carom,
    bn_carom_d,
    bn_ram,
    bn_ram_d,
    bn_grit,
    bn_grit_d,
    bn_tuck,
    bn_tuck_d,
    // 콩이 무기·이웃 말(0372)
    w_band,
    w_band_desc,
    w_snail,
    w_snail_desc,
    w_helm,
    w_helm_desc,
    w_cap,
    w_cap_desc,
    susu_band,
    nail_helm,
    susu_v1_kongi,
    nail_v_kongi,
    hc_half_kongi,
    hc_true_kongi,
    jg_kongi2,
    jg_kongi2_d,
    // 콩이 저널(0372)
    jg_kongi_deep,
    jg_kongi_deep_d,
    // 콩이 이야기(0372)
    run_kongi,
    seat_kongi,
    momo_meet_1_kongi,
    momo_meet_1b_kongi,
    momo_meet_2b_kongi,
    momo_meet_3b_kongi,
    momo_r3_kongi,
    clover_b3_kongi,
    deep_1_again_kongi,
    kend_1,
    kend_2,
    kend_3,
    kend_4,
    kend_3_done,
    kend_4_done,
    // 2장 수관 마을 C-1(M6, `fall`, 0384): 바구니지기 하미 name_hami·card_hami, 끊어진 줄 canopy1_*, 그 뒤 hami_c*
    name_hami, name_mari, name_mori, name_magpies, name_tori,
    card_hami,
    canopy1_n1,
    canopy1_1,
    canopy1_2,
    canopy1_3,
    canopy1_4,
    canopy1_5,
    canopy1_6,
    canopy1_7,
    canopy1_n2,
    canopy1_8,
    canopy1_9,
    canopy1_10,
    canopy1_11,
    hami_c1,
    hami_c2,
    // 2장 수관 마을 C-2(M6, `quarrel`, 0405): 윗마을의 세 쪽과 아이 name_upper_*, 다투는 마을 canopy2_*, 광장의 한마디
    // hami_c3·4 · upper_c_* · momo_canopy* · susu_canopy*
    name_upper_fix,
    name_upper_cut,
    name_upper_path,
    name_upper_kid, name_otter_kid,
    canopy2_n1,
    canopy2_1,
    canopy2_2,
    canopy2_3,
    canopy2_4,
    canopy2_5,
    canopy2_n2,
    canopy2_6,
    canopy2_7,
    canopy2_n3,
    canopy2_8,
    canopy2_9,
    canopy2_10,
    canopy2_n4,
    canopy2_11,
    canopy2_12,
    canopy2_13,
    canopy2_n5,
    hami_c3,
    hami_c4,
    upper_c_fix,
    upper_c_cut,
    upper_c_path,
    upper_c_kid,
    momo_canopy1,
    momo_canopy2,
    susu_canopy1,
    susu_canopy2,
    knots1_n1,
    knots1_1,
    knots1_n2,
    knots1_2,
    knots1_3,
    knots1_4,
    knots1_5,
    knots1_6,
    knots2_1,
    knots2_2,
    knots2_3,
    knots2_n1,
    knots2_4,
    knots3_1,
    knots3_2,
    knots3_3,
    knots_pulled,
    knots_tied1,
    knots_tied2,
    knots_frayed,
    knots_end_n,
    knots_end1,
    knots_end2,
    knots_end3,
    knots_end4,
    doto_k0,
    doto_k1,
    doto_k2,
    doto_k3,
    // 까치 내외(C-4·C-5, 0410): 이름 카드 card_magpies, 꼭대기에서 canopy4_*, 흥정 canopy5_*
    card_magpies,
    canopy4_n1,
    canopy4_1,
    canopy4_2,
    canopy4_3,
    canopy4_4,
    canopy4_5,
    canopy4_6,
    canopy4_7,
    canopy4_8,
    canopy4_9,
    canopy4_10,
    canopy4_11,
    canopy4_12,
    canopy4_n2,
    canopy5_n1,
    canopy5_1,
    canopy5_2,
    canopy5_n2,
    canopy5_3,
    canopy5_4,
    canopy5_5,
    canopy5_6,
    canopy5_7,
    canopy5_n3,
    canopy5_8,
    canopy5_9,
    canopy5_10,
    canopy5_11,
    canopy5_12,
    canopy5_13,
    canopy5_14,
    canopy5_15,
    canopy5_n4,
    canopy5_16,
    canopy5_17,
    // 새 승강대(C-6·C-7, 0411): 틀 앞 canopy6_*, 오르는 바구니 canopy6_10·11·frayed, 꼭대기 canopy7_*, 말풍선 ia_lift
    canopy6_n1,
    canopy6_1,
    canopy6_2,
    canopy6_3,
    canopy6_4,
    canopy6_5,
    canopy6_6,
    canopy6_n2,
    canopy6_7,
    canopy6_8,
    canopy6_n3,
    canopy6_9,
    canopy6_10,
    canopy6_11,
    canopy6_frayed,
    canopy6_n4,
    canopy6_12,
    canopy7_n1,
    canopy7_n2,
    canopy7_1,
    canopy7_2,
    canopy7_n3,
    canopy7_3,
    canopy7_n4,
    canopy7_4,
    canopy7_n5,
    canopy7_5,
    canopy7_6,
    canopy7_7,
    canopy7_8,
    canopy7_n6,
    ia_lift,
    // 주인 장신구 셋과 건네는 줄, 수수의 주머니(0412)
    c_stork,
    c_stork_desc,
    c_tooth,
    c_tooth_desc,
    c_magpie,
    c_magpie_desc,
    c_jay,
    c_jay_desc,
    // 조청 할배의 줄 타래(0476)
    c_skein, c_skein_desc, warden_skein_n, warden_skein,
    // 어치 토리(G-3·G-4, 0423): 이름 카드 card_tori, 싸움 앞 garden3_*, 싸움 뒤 garden4_*
    card_tori,
    garden3_n1,
    garden3_n2,
    garden3_1,
    garden3_2,
    garden3_3,
    garden3_4,
    garden3_5,
    garden3_n3,
    garden3_6,
    garden3_7,
    garden3_8,
    garden3_9,
    garden3_10,
    garden3_11,
    garden3_12,
    garden3_13,
    garden3_n4,
    garden3_14,
    garden4_n1,
    garden4_1,
    garden4_2,
    garden4_3,
    garden4_4,
    garden4_5,
    garden4_n2,
    garden4_6,
    garden4_7,
    garden4_8,
    garden4_9,
    garden4_10,
    garden4_11,
    garden4_12,
    garden4_feather_n, garden5_n0, garden5_1, garden5_2, garden5_3, garden5_4, garden5_5, garden5_n1, garden5_n2, garden5_6, garden5_7, garden5_n3, garden5_n4, garden5_8, garden5_9, garden5_10, tori_chat0, tori_chat1, tori_glance_n, tori_seed_n, tori_seed_1, tori_seed_2, tori_seed_3, tori_seed_4, seed_found_1, tori_seed_5, tori_seed_n2, tori_seed_6, tori_seed_n3, tori_chat2, vn_lost_seed, vn_lost_seed_d, survey_n, survey_1, survey_2, survey_wrong, survey_done_1, survey_done_n, drain_n, drain_1, drain_2, ia_burrow, burrow_n, burrow_1, burrow_2, burrow_2_flow, burrow_3, branch_n, branch_1, branch_2, branch_3, kid_gift_1, kid_gift_2, kid_gift_ask, kid_gift_map, kid_gift_n1, kid_gift_f1, kid_gift_f2, kid_gift_t1, kid_gift_t2, kid_gift_n2, kid_gift_m1, kid_gift_m2, kid_gift_3, kid_gift_n3, kid_gift_chat, ia_rub, rings_n, rings_1, rings_2, rings_p0_n, rings_p0, rings_p1_n, rings_p1, rings_p2_n, rings_p2, rings_done_1, rings_done_lift, rings_done_wait, rings_done_n, vn_rings, vn_rings_d, seeds_n, seeds_1, seeds_2, seeds_ask, seeds_unknown, seed_look_0, seed_look_1, seed_look_2, seed_look_3, seed_look_4, seed_look_5, seed_right_0, seed_right_1, seed_right_2, seed_right_3, seed_right_4, seed_right_5, seed_wrong_0, seed_wrong_1, seed_wrong_2, seed_wrong_3, seed_wrong_4, seed_wrong_5, seeds_done_1, seeds_done_n, vn_seeds, vn_seeds_d, ia_seed, pack_n, pack_1, pack_a, pack_b, pack_c, pack_note_n, pack_done, vn_packs, vn_packs_d, ia_give, rewalk_n_0, rewalk_0, rewalk_b_0, rewalk_n_1, rewalk_1, rewalk_b_1, rewalk_n_2, rewalk_2, rewalk_b_2, rewalk_n_3, rewalk_3, rewalk_b_3, rewalk_done_1, rewalk_done_n, vn_rewalk, vn_rewalk_d, vn_survey, vn_survey_d, rami_g0, rami_g1, doto_g2, garden6_n1, garden6_1, garden6_2, garden6_3, garden6_n2, garden6_4, garden6_5, garden6_6, garden6_7, garden6_8, garden6_n3, garden6_9, garden6_10, garden6_11, garden6_12, garden6_n4, garden7_n1, garden7_1, garden7_2, garden7_3, garden7_4, garden7_5, c2_garden_halmae, c2_garden_doto,
    hill6_feather_n,
    water7_tooth_n,
    canopy5_ring_n,
    canopy5_18,
    canopy6_pocket,
    canopy6_pocket_n,
    // 수관 마을 풀린 뒤: 승강대 앞의 세 쪽·아이·까치 내외(0413)
    upper_l_1,
    upper_l_2,
    upper_l_3,
    upper_l_4,
    upper_l_kid,
    magpie_l1,
    magpie_l2,
    magpie_l3,
    magpie_l4,
    magpie_l5,
    magpie_l6,
    magpie_l_n,
    magpie_l7,
    magpie_l8,
    // 돌아온 길머리: 윗마을의 방울(C-8, 0414) · 마을의 수수 한마디
    canopy8_n1,
    canopy8_1,
    canopy8_2,
    canopy8_3,
    canopy8_n2,
    canopy8_4,
    canopy8_5,
    canopy8_6,
    c2_canopy_susu,
    // 잊힌 정원 G-1(0417): 돌담 앞 garden1_*, 담을 넘는 길 garden1_n5·10~12, 정원의 도토 doto_g*, 말풍선 ia_plant
    garden1_n1,
    garden1_n2,
    garden1_1,
    garden1_2,
    garden1_n3,
    garden1_3,
    garden1_4,
    garden1_5,
    garden1_6,
    garden1_n4,
    garden1_7,
    garden1_8,
    garden1_9,
    garden1_n5,
    garden1_10,
    garden1_11,
    garden1_12,
    doto_g0,
    doto_g1,
    // 뜰 셋 G-2(0418): 뜰마다 한마디 · 마지막 덩굴과 가지 위의 새.
    garden2_seed,
    garden2_ditch,
    garden2_sun,
    garden2_n1,
    garden2_n2,
    ia_plant, ia_pluck, beyond1_n1, beyond1_1, beyond1_n2, beyond1_2, beyond1_3, beyond1_4, beyond1_5, beyond1_6, beyond1_n3, beyond1_7, beyond_cross, momo_b1, momo_b2, h_rope, h_rope_d, mob_spiderling, name_traveler, caught1_n1, caught1_1, caught1_2, caught1_3, caught1_n2, caught1_4, caught2_n1, caught2_1, caught2_2, caught2_3, mob_ropekeeper, h_ropekeeper, h_ropekeeper_d, gather_n1, gather_1, gather_2, gather_3, gather_4, gather_5, gather_6, gather_n2, gather_7, gather_n3, gather_8, gather_9, gather_10, gather_11, gather_12, name_warden, warden_n1, warden_1, warden_2, warden_3, warden_4, warden_n2, warden_5, warden_6, warden_7, warden_8, warden_9, warden_n3, warden_close, warden_rise1, warden_rise2, warden_rise3, warden_momo, warden_kongi, warden_susu, warden_doto, warden_spent_n, warden_spent, warden_caught, warden_tie1, warden_tie2, warden_tie3, warden_tie4, warden_end_n, h_warden, h_warden_d, bridge_n1, bridge_1, bridge_2, bridge_3, bridge_4, bridge_5, bridge_n2, bridge_6, bridge_n3, bridge_7, bridge_8, bridge_9, bridge_10, bridge_end_n1, bridge_end_1, bridge_end_2, bridge_end_n2, bridge_end_3, bridge_end_4, bridge_end_5, bridge_end_6, bridge_end_7, bridge_end_n3, bridge_end_8, bridge_end_9, bridge_end_10, home1_n1, home1_1, home1_2, home1_3, home1_n2, home1_n3, home1_4, home1_n4, home1_5, home2_n1, home2_ask, home2_a1, home2_a2, home2_a3, home2_1a, home2_1b, home2_1c, home2_1d, home2_2a, home2_2b, home2_3a, home2_3b, home2_n2, home2_n3, home2_d, home2_n4, home2_e1, home2_e2, home2_e3, home1_nf, fw_momo, fw_momo_guide, fw_kongi, fw_kongi_dream, fw_susu, fw_susu_long, fw_doto, fw_doto_half, fw_popo, fw_popo_half, fw_popo_board, card_warden,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(s: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = s;
        while let Some(i) = rest.find('{') {
            let Some(j) = rest[i..].find('}') else { break };
            out.insert(rest[i..i + j + 1].to_string());
            rest = &rest[i + j + 1..];
        }
        out
    }

    #[test]
    fn placeholders_match_across_languages() {
        let ko = KO.all();
        for &l in Lang::ALL {
            for ((key, a), (_, b)) in ko.iter().zip(l.strings().all()) {
                assert_eq!(placeholders(a), placeholders(b), "{l:?} {key}");
            }
        }
    }

    #[test]
    fn no_empty_strings() {
        for &l in Lang::ALL {
            for (key, v) in l.strings().all() {
                assert!(!v.trim().is_empty(), "{l:?} {key}");
            }
        }
    }

    /// 폰트는 서브셋이라(CLAUDE.md) 표의 글자가 그 언어 폰트에 없으면 빈칸으로 나온다. TTF cmap을 직접 읽어 확인한다.
    /// 일본어·중국어 표를 고쳐서 여기서 깨지면 tools/fonts/build_cjk.py를 다시 돌린다.
    /// 표의 글은 모두 어딘가에서 쓴다(0248): 화면을 고치며 안 쓰게 된 키가 열한 언어 표에 남아 번역·글꼴 일만 늘린다.
    /// 키 이름이 `src/`(i18n 밖)의 어느 파일에 낱말로 나오면 쓰는 것으로 친다(`goal!` 같은 매크로 인자도).
    #[test]
    fn every_key_is_used_somewhere() {
        fn walk(dir: &std::path::Path, out: &mut String) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    if !p.ends_with("i18n") {
                        walk(&p, out);
                    }
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push_str(&std::fs::read_to_string(&p).unwrap());
                }
            }
        }
        let mut code = String::new();
        walk(std::path::Path::new("src"), &mut code);
        let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let used = |key: &str| {
            code.match_indices(key).any(|(i, _)| {
                let before = code[..i].chars().next_back().is_none_or(|c| !is_word(c));
                let after = code[i + key.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !is_word(c));
                before && after
            })
        };
        let unused: Vec<&str> = KO
            .all()
            .into_iter()
            .map(|(k, _)| k)
            .filter(|k| !used(k))
            .collect();
        assert!(unused.is_empty(), "아무 데서도 안 쓰는 글: {unused:?}");
    }

    #[test]
    fn every_glyph_is_in_the_font() {
        for &l in Lang::ALL {
            let path = format!("assets/{}", l.font_file());
            let cmap = font_cmap(&std::fs::read(&path).expect("font"));
            for (key, v) in l.strings().all() {
                for c in v.chars() {
                    assert!(
                        cmap.contains(&(c as u32)),
                        "{l:?} {key}: {path}에 없는 글자 {c:?} (U+{:04X})",
                        c as u32
                    );
                }
            }
        }
    }

    /// 라이선스 창(설정)은 제3자 고지 글을 한국어·라틴 글꼴(Galmuri)로 찍는다: 글의 모든 글자가 그 글꼴에 있어야 한다.
    #[test]
    fn license_text_fits_the_base_font() {
        let cmap = font_cmap(&std::fs::read(format!("assets/{}", Lang::Ko.font_file())).unwrap());
        let text = std::fs::read_to_string("assets/THIRD_PARTY_LICENSES.txt").unwrap();
        for (n, line) in text.lines().enumerate() {
            for c in line.chars().filter(|c| *c != '\t') {
                assert!(
                    cmap.contains(&(c as u32)),
                    "THIRD_PARTY_LICENSES.txt {}줄: 글꼴에 없는 글자 {c:?} (U+{:04X}) — tools/licenses.py를 고친다",
                    n + 1,
                    c as u32
                );
            }
        }
    }

    #[test]
    fn pseudo_keeps_placeholders_and_grows() {
        let p = pseudo_text("{0}-hit combo");
        assert!(p.contains("{0}"));
        assert!(p.chars().count() as f32 >= "{0}-hit combo".len() as f32 * 1.4);
        assert!(p.contains('ö'));
    }

    #[test]
    fn fill_reorders() {
        assert_eq!(fill("{1} then {0}", &[&1, &"a"]), "a then 1");
        assert_eq!(Lang::from_tag("ko-KR"), Some(Lang::Ko));
        assert_eq!(Lang::from_tag("en_US.UTF-8"), Some(Lang::En));
        assert_eq!(Lang::from_tag("ja"), Some(Lang::Ja));
        assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_tag("zh-Hans-SG"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_tag("pt-BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_tag("pt-PT"), Some(Lang::PtBr));
        assert_eq!(Lang::pick(["pt-BR", "en-US"]), Lang::PtBr);
        assert_eq!(Lang::from_tag("zh-TW"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_tag("zh-Hant-HK"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_tag("zh_HK"), Some(Lang::ZhHant));
        assert_eq!(Lang::from_tag("zh-Hans-HK"), Some(Lang::ZhHans));
        assert_eq!(Lang::from_tag("pl-PL"), Some(Lang::Pl));
        assert_eq!(Lang::from_tag("fr-CA"), Some(Lang::Fr));
        assert_eq!(Lang::from_tag("es-419"), Some(Lang::Es));
        assert_eq!(Lang::from_tag("de-AT"), Some(Lang::De));
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("it"), None);
        #[cfg(feature = "dev")]
        assert_eq!(Lang::from_tag("en-XA"), Some(Lang::Pseudo));
        // 선호 목록에서 가진 첫 언어. 없으면 영어.
        assert_eq!(Lang::pick(["it-IT", "ko-KR", "en"]), Lang::Ko);
        assert_eq!(Lang::pick(["it-IT", "en-GB", "ko"]), Lang::En);
        assert_eq!(Lang::pick(["fr-FR", "en"]), Lang::Fr);
        assert_eq!(Lang::pick(["zh-TW", "ja"]), Lang::ZhHant);
        assert_eq!(Lang::pick(["it", "nl"]), Lang::En);
        assert_eq!(Lang::pick(Vec::<String>::new()), Lang::En);
        assert_eq!(Lang::Ko.cycle(1), Lang::En);
        assert_eq!(Lang::Ko.cycle(-1), *Lang::ALL.last().unwrap());
    }

    /// TTF cmap 형식 4(BMP)와 12에서 코드 포인트 집합을 읽는다. 테스트 전용 최소 파서.
    fn font_cmap(f: &[u8]) -> BTreeSet<u32> {
        let u16_at = |o: usize| u16::from_be_bytes([f[o], f[o + 1]]) as usize;
        let u32_at = |o: usize| u32::from_be_bytes([f[o], f[o + 1], f[o + 2], f[o + 3]]) as usize;
        let num_tables = u16_at(4);
        let cmap = (0..num_tables)
            .map(|i| 12 + i * 16)
            .find(|&r| &f[r..r + 4] == b"cmap")
            .map(|r| u32_at(r + 8))
            .expect("cmap table");
        let mut out = BTreeSet::new();
        for i in 0..u16_at(cmap + 2) {
            let sub = cmap + u32_at(cmap + 4 + i * 8 + 4);
            match u16_at(sub) {
                4 => {
                    let segs = u16_at(sub + 6) / 2;
                    let ends = sub + 14;
                    let starts = ends + segs * 2 + 2;
                    let deltas = starts + segs * 2;
                    let ranges = deltas + segs * 2;
                    for s in 0..segs {
                        let (start, end) = (u16_at(starts + s * 2), u16_at(ends + s * 2));
                        let delta = u16_at(deltas + s * 2);
                        let ro = u16_at(ranges + s * 2);
                        for c in start..=end.min(0xFFFE) {
                            let glyph = if ro == 0 {
                                (c + delta) & 0xFFFF
                            } else {
                                let at = ranges + s * 2 + ro + (c - start) * 2;
                                let g = u16_at(at);
                                if g == 0 {
                                    0
                                } else {
                                    (g + delta) & 0xFFFF
                                }
                            };
                            if glyph != 0 {
                                out.insert(c as u32);
                            }
                        }
                    }
                }
                12 => {
                    let groups = u32_at(sub + 12);
                    for g in 0..groups {
                        let o = sub + 16 + g * 12;
                        for c in u32_at(o)..=u32_at(o + 4) {
                            out.insert(c as u32);
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }
}
