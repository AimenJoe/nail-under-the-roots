//! 플레이어블 캐릭터 표(0170 R14). 새 캐릭터 = 여기 한 줄 + 회피·특기의 수(`player/`) + 그림(`render/`) + 글(`i18n/`).
//! 누구인가(`equipment::Character`)는 열거형 그대로 — 기록 키(`clears.<캐릭터>`)·장신구 `only`·재주 표가 그 이름을 쓴다.
//! 회피·특기만 다르고 나머지 틀은 같다(0003·0056).

use crate::art::Portrait;
use crate::equipment::{Character, Gauge, WeaponKind};
use crate::i18n::Tr;
use crate::profile::{key, Profile};
use crate::talents::Talent;

/// 회피 종류: 굴파기(땅속으로, 떼면 솟구친다) / 깡충(공중 무적) / 뒤로 뛰기(공중 무적, 서 있으면 겨눈 쪽 반대로, 0195) /
/// 웅크리기(제자리에 말려 버틴다 — 닿은 공격이 등딱지에 튕긴다, 0372).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dodge {
    Burrow,
    Hop,
    Leap,
    Curl,
}

/// 특기 종류: 드릴(화면 길이 돌진) / 이어 뛰기(세 번 찍기) / 도토리 묻기(앞쪽에 셋, 잠시 뒤 터진다, 0195) /
/// 굴러 박기(공으로 굴러 가며 벽에 튕긴다, 0372).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Special {
    Drill,
    Chain,
    Bury,
    Roll,
}

/// 터치 버튼의 픽토그램(0172). 렌더(`render/hud.rs`)가 선으로 그린다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    /// 발톱 세 줄(공격).
    Claw,
    /// 발자국(모모의 발차기).
    Paw,
    /// 흙더미로 들어가는 화살표(굴파기).
    Mound,
    /// 포물선 화살표(깡충).
    Hop,
    /// 드릴(필살기).
    Drill,
    /// 세 번 뛰기(이어 뛰기).
    Chain,
    /// 도토리(도토의 던지기, 0195).
    Acorn,
    /// 뒤로 굽은 화살표(뒤로 뛰기).
    Leap,
    /// 흙 위 도토리 셋(도토리 묻기).
    Bury,
    /// 머리 방패와 앞으로 화살표(콩이의 박치기, 0372).
    Butt,
    /// 반원 등딱지(웅크리기).
    Curl,
    /// 구르는 공과 튕기는 길(굴러 박기).
    Roll,
    /// 산딸기(아이템).
    Berry,
    /// 쥬시 지렁이(아이템 칸에 지렁이를 골랐을 때, 2026-10-29).
    Worm,
    /// ◀▶(아이템 넘기기).
    Switch,
    /// ≡(메뉴).
    Menu,
}

pub struct CharacterDef {
    pub id: Character,
    /// 이어하기·고르기 기록의 번호(바꾸지 않는다, 0056·0080).
    pub code: u8,
    pub name: Tr,
    /// 고를 수 있는 조건(기록 깃발). None = 처음부터.
    pub unlock: Option<&'static str>,
    /// 이 캐릭터로 가장 깊은 곳에 닿았다는 기록 깃발. None = Naïl(이야기 엔딩 깃발을 쓴다). 다른 캐릭터의 끝은
    /// Naïl의 이야기 엔딩을 대신하지 않는다(0056).
    pub deep_flag: Option<&'static str>,
    pub weapon_kind: WeaponKind,
    pub gauge: Gauge,
    /// 처음 들고 시작하는 무기(`equipment::WEAPONS` 번호).
    pub starting_weapon: usize,
    pub dodge: Dodge,
    pub special: Special,
    /// 큰 나무의 재주 표와 자리 넷의 기록 키 이름(자리 2·4는 캐릭터끼리 같은 키, 0142).
    pub talents: &'static [(Tr, [Talent; 2]); 4],
    /// 큰 나무 가지 갈래의 고유 재주 한 칸(0247): 칸 자리는 모두 같고 내용만 캐릭터마다.
    pub signature: crate::talents::Signature,
    pub talent_keys: [&'static str; 4],
    /// 고르기 창의 초상화와 소개.
    pub portrait: Portrait,
    pub pick_text: Tr,
    /// 회피 동작의 이름(0265): 터치 안내(`input::prompt`)와 조작 설정 줄. 예전엔 모두 "굴파기(회피)"였다.
    pub act_dodge: Tr,
    /// 상태 탭의 회피 대기 이름, 등딱지·덤불·그물에 처음 걸렸을 때의 한마디(캐릭터마다 말투).
    pub stat_dodge_cd: Tr,
    pub toast_shell: Tr,
    pub toast_thorn: Tr,
    pub toast_web: Tr,
    /// 물살에 처음 밀렸을 때(0275): 이 캐릭터가 건너는 법.
    pub toast_stream: Tr,
    /// 가장 깊은 곳에서 실에 처음 감겼을 때의 안내(피하는 동작이 캐릭터마다, 0264).
    pub toast_wrap: Tr,
    /// 상태 탭의 필살기 이름·설명(0264). 전에는 Naïl의 "드릴 돌진"과 그 설명 하나라 모모·도토 런에도 드릴이 나왔다.
    /// 이름은 큰 나무의 특기 칸과 같은 글.
    pub special_name: Tr,
    pub special_desc: Tr,
    /// 가장 굵은 실을 받아쳤을 때 할매의 한마디(0264): 무엇이 따뜻한지(발톱·발·앞발).
    pub deep_warm: Tr,
    /// 파 내려가는 전환(`draw_descent`)의 영상 그림 번호: `art::DIG_SHEETS`·`render/descent.rs DIG_CLIPS`(0327).
    /// `None`이면 영상이 아직 없다 — 흙만 튄다(콩이, 0372: 영상은 사장 설문으로).
    pub dig: Option<usize>,
    /// 터치 버튼 그림: 공격·회피·특기(0172).
    pub touch: [Icon; 3],
    /// 볼링(0267): 마무리 타·강타에 맞은 적이 날아가 다른 적을 치고 벽에 박힌다(모모의 차기).
    pub launch: bool,
}

pub static ALL: [CharacterDef; 4] = [
    CharacterDef {
        id: Character::Mole,
        code: 0,
        name: |s| s.name_nail,
        unlock: None,
        deep_flag: None,
        weapon_kind: WeaponKind::Claw,
        gauge: Gauge::Rage,
        starting_weapon: 1,
        dodge: Dodge::Burrow,
        special: Special::Drill,
        talents: &crate::talents::TABLE,
        signature: crate::talents::Signature::Venom,
        talent_keys: ["burrow", "parry", "drill", "eat"],
        portrait: Portrait::NAIL,
        pick_text: |s| s.pick_nail,
        act_dodge: |s| s.act_dodge,
        stat_dodge_cd: |s| s.stat_dig_cd,
        toast_shell: |s| s.toast_shell,
        toast_thorn: |s| s.toast_thorn,
        toast_web: |s| s.toast_web,
        toast_stream: |s| s.toast_stream,
        toast_wrap: |s| s.deep_wrap,
        special_name: |s| s.special_name,
        special_desc: |s| s.special_desc,
        deep_warm: |s| s.deep_k3,
        dig: Some(0),
        touch: [Icon::Claw, Icon::Mound, Icon::Drill],
        launch: false,
    },
    // 돌아온 모모(0046) → 플레이어블(0056): 발차기 3연타, 깡충, 이어 뛰기(기 게이지). 자리 1·3의 재주는 제 것(0142).
    CharacterDef {
        id: Character::Momo,
        code: 1,
        name: |s| s.name_momo,
        unlock: Some(key::MOMO_BACK),
        deep_flag: Some(key::MOMO_DEEP),
        weapon_kind: WeaponKind::Kick,
        gauge: Gauge::Ki,
        starting_weapon: 4,
        dodge: Dodge::Hop,
        special: Special::Chain,
        talents: &crate::talents::MOMO_TABLE,
        signature: crate::talents::Signature::Thorns,
        talent_keys: ["hop", "momo_parry", "chain", "momo_eat"],
        portrait: Portrait::MOMO,
        pick_text: |s| s.pick_momo,
        act_dodge: |s| s.act_dodge_momo,
        stat_dodge_cd: |s| s.stat_hop_cd,
        toast_shell: |s| s.toast_shell_momo,
        toast_thorn: |s| s.toast_thorn_momo,
        toast_web: |s| s.toast_web_momo,
        toast_stream: |s| s.toast_stream_momo,
        toast_wrap: |s| s.deep_wrap_momo,
        special_name: |s| s.tal_chain,
        special_desc: |s| s.special_desc_momo,
        deep_warm: |s| s.deep_k3_momo,
        dig: Some(1),
        touch: [Icon::Paw, Icon::Hop, Icon::Chain],
        launch: true,
    },
    // 돌아온 도토(0052) → 플레이어블(0195): 도토리 던지기 3타, 뒤로 뛰기, 도토리 묻기. 멀리서 던지고 물러나는 동사.
    CharacterDef {
        id: Character::Doto,
        code: 2,
        name: |s| s.name_doto,
        unlock: Some(key::DOTO_MEMORY),
        deep_flag: Some(key::DOTO_DEEP),
        weapon_kind: WeaponKind::Acorn,
        gauge: Gauge::Acorn,
        starting_weapon: crate::equipment::ACORN,
        dodge: Dodge::Leap,
        special: Special::Bury,
        talents: &crate::talents::DOTO_TABLE,
        signature: crate::talents::Signature::Split,
        talent_keys: ["leap", "doto_parry", "bury", "doto_eat"],
        portrait: Portrait::DOTO,
        pick_text: |s| s.pick_doto,
        act_dodge: |s| s.act_dodge_doto,
        stat_dodge_cd: |s| s.stat_leap_cd,
        toast_shell: |s| s.toast_shell_doto,
        toast_thorn: |s| s.toast_thorn_doto,
        toast_web: |s| s.toast_web_doto,
        toast_stream: |s| s.toast_stream_doto,
        toast_wrap: |s| s.deep_wrap_doto,
        special_name: |s| s.tal_bury,
        special_desc: |s| s.special_desc_doto,
        deep_warm: |s| s.deep_k3_doto,
        dig: Some(2),
        touch: [Icon::Acorn, Icon::Leap, Icon::Bury],
        launch: false,
    },
    // 돌아온 콩이(0054) → 플레이어블(0372): 머리 방패 박치기 3타, 웅크리기(말린 등딱지에 닿은 공격이 튕긴다), 굴러 박기.
    // 막고 버티는 동사 — 보스 콩이의 버티기를 플레이어 손에 돌려준 것.
    CharacterDef {
        id: Character::Kongi,
        code: 3,
        name: |s| s.name_kongi,
        unlock: Some(key::KONGI_BACK),
        deep_flag: Some(key::KONGI_DEEP),
        weapon_kind: WeaponKind::Bash,
        gauge: Gauge::Grit,
        starting_weapon: crate::equipment::BARK,
        dodge: Dodge::Curl,
        special: Special::Roll,
        talents: &crate::talents::KONGI_TABLE,
        signature: crate::talents::Signature::Quake,
        talent_keys: ["curl", "kongi_parry", "roll", "kongi_eat"],
        portrait: Portrait::KONGI,
        pick_text: |s| s.pick_kongi,
        act_dodge: |s| s.act_dodge_kongi,
        stat_dodge_cd: |s| s.stat_curl_cd,
        toast_shell: |s| s.toast_shell_kongi,
        toast_thorn: |s| s.toast_thorn_kongi,
        toast_web: |s| s.toast_web_kongi,
        toast_stream: |s| s.toast_stream_kongi,
        toast_wrap: |s| s.deep_wrap_kongi,
        special_name: |s| s.tal_roll,
        special_desc: |s| s.special_desc_kongi,
        deep_warm: |s| s.deep_k3_kongi,
        dig: Some(3),
        touch: [Icon::Butt, Icon::Curl, Icon::Roll],
        launch: false,
    },
];

impl CharacterDef {
    /// 이 기록으로 고를 수 있나.
    pub fn available(&self, p: &Profile) -> bool {
        self.unlock.is_none_or(|k| p.flag(k))
    }
}

impl Character {
    /// 표의 줄.
    pub fn def(self) -> &'static CharacterDef {
        ALL.iter()
            .find(|d| d.id == self)
            .expect("캐릭터 표에 줄이 있다")
    }

    /// 기록 번호 → 캐릭터(모르는 번호는 Naïl).
    pub fn from_code(code: u8) -> Character {
        ALL.iter()
            .find(|d| d.code == code)
            .map_or(Character::Mole, |d| d.id)
    }
}

/// 이 기록으로 고를 수 있는 캐릭터들(표 순서).
pub fn available(p: &Profile) -> impl Iterator<Item = &'static CharacterDef> + '_ {
    ALL.iter().filter(move |d| d.available(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 표의 번호·키는 기록 형식이라 바꾸지 않는다(0041·0056·0080). 줄마다 제 번호로 돌아온다.
    #[test]
    fn codes_and_keys_are_stable() {
        for d in &ALL {
            assert_eq!(d.id.def().id, d.id);
            assert_eq!(Character::from_code(d.code), d.id);
            assert!(!(d.name)(&crate::i18n::KO).is_empty());
        }
        assert_eq!(Character::from_code(9), Character::Mole);
        assert_eq!(
            Character::Mole.def().talent_keys,
            ["burrow", "parry", "drill", "eat"]
        );
        assert_eq!(
            Character::Momo.def().talent_keys,
            ["hop", "momo_parry", "chain", "momo_eat"]
        );
        assert_eq!(
            Character::Doto.def().talent_keys,
            ["leap", "doto_parry", "bury", "doto_eat"]
        );
        let p = Profile::default();
        assert_eq!(available(&p).count(), 1, "모모·도토는 돌아온 뒤에만");
    }

    /// 상태 탭의 필살기 설명은 캐릭터마다 제 특기(0264): 전에는 Naïl의 드릴 설명 하나라 모모·도토로 걸어도 드릴이었다.
    /// 캐릭터 이름·초상화·회피 이름과 같은 줄에서 읽으니, 고른 캐릭터가 바뀌면 같이 바뀐다.
    #[test]
    fn status_text_follows_the_character() {
        use crate::i18n::Lang;
        for &l in Lang::ALL {
            let s = l.strings();
            for f in [
                |d: &CharacterDef| d.special_desc,
                |d: &CharacterDef| d.special_name,
            ] {
                let v: Vec<&str> = ALL.iter().map(|d| f(d)(s)).collect();
                assert!(
                    v[0] != v[1] && v[1] != v[2] && v[0] != v[2],
                    "{l:?}: 필살기 이름·설명이 겹친다 {v:?}"
                );
            }
            for d in &ALL {
                let other = |f: fn(&CharacterDef) -> Tr| {
                    ALL.iter()
                        .filter(|o| o.id != d.id)
                        .all(|o| f(o)(s) != f(d)(s))
                };
                assert!(
                    other(|d| d.toast_wrap) && other(|d| d.deep_warm),
                    "{l:?} {:?}",
                    d.id
                );
            }
        }
        let ko = &crate::i18n::KO;
        let desc = |c: Character| (c.def().special_desc)(ko);
        assert!(desc(Character::Mole).contains("돌진"));
        assert!(desc(Character::Momo).contains("이어 뛰"));
        assert!(desc(Character::Doto).contains("묻는다"));
        assert!(!desc(Character::Momo).contains("돌진") && !desc(Character::Doto).contains("돌진"));
        let name = |c: Character| (c.def().special_name)(ko);
        assert_eq!(
            [
                name(Character::Mole),
                name(Character::Momo),
                name(Character::Doto)
            ],
            ["드릴 돌진", "이어 뛰기", "도토리 묻기"]
        );
    }
}
