//! 런 사이의 한마디(docs/decisions/0041). 쓰러졌다 깨어날 때·새 런을 시작할 때 이웃이 한 줄 한다.
//!
//! 고르는 법(KB concepts/roguelite-narrative-delivery.md, Valve 규칙 DB 방식):
//! 조건이 다 맞는 줄 가운데 **조건이 가장 많은(구체적인) 줄**. 같으면 표에서 앞의 것.
//! `once` 줄은 한 번 보면 기록(`line.<id>`)에 남아 다시 안 나온다. 맞는 줄이 없으면 아무 말도 안 한다.
//! 지는 사람도 이야기를 보게 쓰러진 횟수도 조건으로 쓴다.

use crate::cutscene::{Face, Speaker};
use crate::equipment::Character;
use crate::i18n::Tr;
use crate::profile::{key, Profile};
use crate::world::Who;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// 쓰러졌다가 저장 지점·쉼터에서 깨어났다.
    Wake,
    /// 튜토리얼을 마친 뒤 새 런을 시작했다(오프닝을 건너뛸 때).
    RunStart,
    /// 큰 나무 아래 마을에 왔다(0045).
    Village,
    /// 보리·모모에게 말을 걸었다(0051): 진행에 맞는 한 번짜리 줄이 먼저, 없으면 늘 하는 말(도토 줄은 0052).
    TalkBori,
    TalkMomo,
    /// 도토에게 말을 걸었다(0053).
    TalkDoto,
    /// 콩이·토끼풀·수수·집의 Naïl에게 말을 걸었다(0270): 할매를 두고 하는 한 번짜리 줄. 없으면 늘 하는 말.
    TalkKongi,
    TalkClover,
    TalkSusu,
    TalkNail,
}

#[derive(Clone, Copy, Debug)]
pub enum Cond {
    DeathsAtLeast(u32),
    /// 기록의 수가 이만큼 이상(모모를 이긴 수 등).
    CountAtLeast(&'static str, u32),
    /// 지금 걷는 캐릭터가 이것이다 / 아니다(0264). 이웃이 눈앞의 캐릭터를 제삼자로 말하지 않게, 다른 캐릭터의 일을
    /// 제 일처럼 말하지 않게 가른다. 전에는 기록의 고른 번호(`char_pick`)를 봤다(0201) — 지금은 그 런의 캐릭터를 바로.
    As(Character),
    NotAs(Character),
    Flag(&'static str),
    NotFlag(&'static str),
    /// 다른 줄을 이미 봤다(순서 잇기).
    Seen(&'static str),
}

impl Cond {
    /// 대화 검수 화면에 쓰는 짧은 글(개발 화면이라 번역하지 않는다, 0013).
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    pub fn describe(self) -> String {
        match self {
            Cond::DeathsAtLeast(n) => format!("쓰러짐 >= {n}"),
            Cond::CountAtLeast(k, n) => format!("{k} >= {n}"),
            Cond::As(c) => format!("캐릭터 = {c:?}"),
            Cond::NotAs(c) => format!("캐릭터 != {c:?}"),
            Cond::Flag(k) => k.to_string(),
            Cond::NotFlag(k) => format!("!{k}"),
            Cond::Seen(id) => format!("봄 {id}"),
        }
    }

    pub fn holds(self, p: &Profile, ch: Character) -> bool {
        match self {
            Cond::DeathsAtLeast(n) => p.count(key::DEATHS) >= n,
            Cond::CountAtLeast(k, n) => p.count(k) >= n,
            Cond::As(c) => ch == c,
            Cond::NotAs(c) => ch != c,
            Cond::Flag(k) => p.flag(k),
            Cond::NotFlag(k) => !p.flag(k),
            Cond::Seen(id) => p.flag(&key::line(id)),
        }
    }
}

pub struct Line {
    pub id: &'static str,
    pub when: When,
    pub who: Speaker,
    pub text: Tr,
    pub needs: &'static [Cond],
    pub once: bool,
}

impl Line {
    /// 조건이 얼마나 구체적인가. 캐릭터 조건(`As`·`NotAs`)은 누가 듣는지만 거르고 세지 않는다(0264) — 같은 이야기를
    /// 캐릭터마다 갈라 쓴 줄이 다른 줄보다 먼저 나오지 않게(나일이 듣는 순서는 그대로).
    fn specificity(&self) -> usize {
        self.needs
            .iter()
            .filter(|c| !matches!(c, Cond::As(_) | Cond::NotAs(_)))
            .count()
    }
}

use Cond::*;

pub const LINES: &[Line] = &[
    // 깨어날 때: 갈색 뿌리가 데려왔다(0037 2-A) → 나무가 지켜 준다는 의심 → …
    Line {
        id: "first_wake",
        when: When::Wake,
        who: Speaker::Popo,
        text: |s| s.ret_first,
        needs: &[DeathsAtLeast(1)],
        once: true,
    },
    Line {
        id: "bori_fall",
        when: When::Wake,
        who: Speaker::Bori,
        text: |s| s.ret_bori,
        needs: &[DeathsAtLeast(2), Flag(key::BORI_BACK)],
        once: true,
    },
    Line {
        id: "roots_again",
        when: When::Wake,
        who: Speaker::Popo,
        text: |s| s.ret_roots,
        needs: &[DeathsAtLeast(3), Seen("first_wake")],
        once: true,
    },
    // 자주 쓰러지면 도움 모드를 알려 준다(켜져 있으면 안 한다).
    Line {
        id: "assist_hint",
        when: When::Wake,
        who: Speaker::Popo,
        text: |s| s.ret_assist,
        needs: &[DeathsAtLeast(5), NotFlag(key::ASSIST), Seen("first_wake")],
        once: true,
    },
    Line {
        id: "ten",
        when: When::Wake,
        who: Speaker::Popo,
        text: |s| s.ret_ten,
        needs: &[DeathsAtLeast(10), Seen("roots_again")],
        once: true,
    },
    // 마을(0045): 처음 왔을 때, 할매가 처음 왔을 때.
    Line {
        id: "village_intro",
        when: When::Village,
        who: Speaker::Popo,
        text: |s| s.village_intro,
        needs: &[Flag(key::TUTORIAL)],
        once: true,
    },
    Line {
        id: "halmae_arrive",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_arrive,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            Seen("village_intro"),
        ],
        once: true,
    },
    // 토끼풀 가족(0165): 돌아온 뒤 할매가 마을에서, 보리·모모가 말을 걸면 한 번.
    Line {
        id: "halmae_clover",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_clover,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            Flag(key::CLOVER_BACK),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    Line {
        id: "bori_clover",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_clover,
        needs: &[Flag(key::CLOVER_BACK)],
        once: true,
    },
    Line {
        id: "momo_clover",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_v4,
        needs: &[Flag(key::CLOVER_BACK)],
        once: true,
    },
    // 모모(0046): 처음 이긴 뒤 보리가 "그 아이"를 알아본다, 돌아온 뒤 포포가 빈 자리를 본다.
    Line {
        id: "bori_momo",
        when: When::Village,
        who: Speaker::Bori,
        text: |s| s.bori_momo,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::BORI_BACK),
            CountAtLeast(key::MOMO_WINS, 1),
            Seen("village_intro"),
        ],
        once: true,
    },
    Line {
        id: "popo_momo",
        when: When::Village,
        who: Speaker::Popo,
        text: |s| s.popo_momo,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::MOMO_BACK),
            Seen("village_intro"),
        ],
        once: true,
    },
    // 모모가 가장 깊은 곳에서 꽃잎을 가져왔다(0056): 할매가 실 속 굴토끼들 이야기를 한다.
    Line {
        id: "halmae_petal",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_petal,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            Flag(key::MOMO_DEEP),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    // 실의 꿈(0055): 할매가 온 뒤, 이긴 길의 주인이 있으면 실 고리를 알려 준다.
    Line {
        id: "halmae_dream",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_dream,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    // 도토(0052): 씨앗 자리를 기억해 낸 뒤 포포가 마을에 온 도토를 알린다.
    Line {
        id: "popo_doto",
        when: When::Village,
        who: Speaker::Popo,
        text: |s| s.popo_doto,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::DOTO_MEMORY),
            Seen("village_intro"),
        ],
        once: true,
    },
    // 참 엔딩 뒤 처음 마을에 오면 포포가 한마디(0053).
    Line {
        id: "popo_true",
        when: When::Village,
        who: Speaker::Popo,
        text: |s| s.popo_true,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::TRUE_ENDING),
            Seen("village_intro"),
        ],
        once: true,
    },
    // 반딧불을 처음 마을로 보낸 뒤: 큰 나무 재주를 알려 준다(0047).
    Line {
        id: "tree_intro",
        when: When::Village,
        who: Speaker::Popo,
        text: |s| s.tree_intro,
        needs: &[
            Flag(key::TUTORIAL),
            CountAtLeast(crate::talents::KEY_LIGHT, 1),
            Seen("village_intro"),
        ],
        once: true,
    },
    // 말 걸기(0051): 이야기가 진행되면 이웃의 말이 바뀐다(한 번씩).
    Line {
        id: "bori_t_momo",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_momo,
        needs: &[Flag(key::MOMO_BACK), NotAs(Character::Momo)],
        once: true,
    },
    Line {
        id: "bori_t_momo_self",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_momo_self,
        needs: &[Flag(key::MOMO_BACK), As(Character::Momo)],
        once: true,
    },
    Line {
        id: "bori_t_halmae",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_halmae,
        needs: &[Flag(key::HALF_ENDING)],
        once: true,
    },
    Line {
        id: "bori_t_falls",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_falls,
        // "발톱을 휘두르는 첫머리에 맞받으면" — 나일의 손에 맞춘 요령이라 나일에게만(0264).
        needs: &[DeathsAtLeast(5), As(Character::Mole)],
        once: true,
    },
    Line {
        id: "bori_t_tree",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_tree,
        needs: &[Seen("tree_intro")],
        once: true,
    },
    // 0053: 수수·실뜨기·독 발톱·참 엔딩 뒤의 한 번짜리 말.
    Line {
        id: "bori_t_susu",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_susu,
        needs: &[Flag(key::SPROUT)],
        once: true,
    },
    Line {
        id: "bori_t_true",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "momo_t_knot",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_knot,
        needs: &[CountAtLeast(crate::journal::KNOTS_OPEN, 3)],
        once: true,
    },
    Line {
        id: "momo_t_true",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_true,
        needs: &[Flag(key::TRUE_ENDING), NotAs(Character::Doto)],
        once: true,
    },
    // 도토에게는 도토를 "도토가"라 하지 않는다(0264).
    Line {
        id: "momo_t_true_doto",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_true_doto,
        needs: &[Flag(key::TRUE_ENDING), As(Character::Doto)],
        once: true,
    },
    Line {
        id: "doto_t_venom",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_venom,
        // "네 발톱에서 쌉쌀한 냄새" — 독은 나일의 고유 재주(0247)라 나일에게만(0264).
        needs: &[Flag(key::VENOM), As(Character::Mole)],
        once: true,
    },
    // 도토로 가장 깊은 곳에 닿았다(0201): 씨앗은 실이 안고 있다 — 묻어 줄 것은 나일(참 엔딩 true_1).
    // "나일, …네 손"이라 부르는 줄이라 나일에게만, 모모에게는 나일에게 전해 달라고(0264).
    Line {
        id: "doto_t_deep",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_deep,
        needs: &[
            Flag(key::DOTO_DEEP),
            NotFlag(key::TRUE_ENDING),
            As(Character::Mole),
        ],
        once: true,
    },
    Line {
        id: "doto_t_deep_momo",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_deep_momo,
        needs: &[
            Flag(key::DOTO_DEEP),
            NotFlag(key::TRUE_ENDING),
            As(Character::Momo),
        ],
        once: true,
    },
    Line {
        id: "doto_t_true",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_true,
        // "고마워"는 잊힌 씨앗을 할매 곁에 가져다 놓은 나일에게(참 엔딩은 나일의 것, 0056·0201) — 모모에게는 나일에게 전해 달라고(0266).
        // 예전 글은 "나일이 씨앗을 묻었다"였다 — 씨앗을 묻는 건 청설모의 일이라 "찾아 할매 곁에 놓았다"로(사장 2026-11-03).
        needs: &[Flag(key::TRUE_ENDING), As(Character::Mole)],
        once: true,
    },
    Line {
        id: "doto_t_true_momo",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_true_momo,
        needs: &[Flag(key::TRUE_ENDING), As(Character::Momo)],
        once: true,
    },
    Line {
        id: "bori_t_doto",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_doto,
        needs: &[Flag(key::DOTO_MEMORY), NotAs(Character::Doto)],
        once: true,
    },
    // 돌아온 이웃 본인에게는 그 이웃을 제삼자로 말하지 않는다(0264): 도토로 와서 보리·모모에게 말을 걸면
    // "도토가 돌아왔다고?"·"도토가 도토리를 줬어"가 눈앞의 도토에게 나왔다.
    Line {
        id: "bori_t_doto_self",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.bori_t_doto_self,
        needs: &[Flag(key::DOTO_MEMORY), As(Character::Doto)],
        once: true,
    },
    Line {
        id: "momo_t_doto",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_doto,
        needs: &[Flag(key::DOTO_MEMORY), NotAs(Character::Doto)],
        once: true,
    },
    Line {
        id: "momo_t_doto_self",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_doto_self,
        needs: &[Flag(key::DOTO_MEMORY), As(Character::Doto)],
        once: true,
    },
    Line {
        id: "momo_t_deep",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_deep,
        needs: &[Flag(key::HALF_ENDING)],
        once: true,
    },
    Line {
        id: "momo_t_bori",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.momo_t_bori,
        needs: &[Flag(key::BORI_BACK)],
        once: true,
    },
    // 반쪽 엔딩 뒤 첫 런: 할매 이야기(한 번).
    Line {
        id: "after_half",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_after_half,
        // "가장 깊은 곳까지 갔었다며?" — 반쪽 엔딩은 나일의 것(0056)이라 나일 런에(0264). 전에는 다음 런이 모모면
        // 모모에게(배웅 줄과 조건 수가 같아 표에서 앞선 이 줄이 이겼다).
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            NotFlag(key::TRUE_ENDING),
            As(Character::Mole),
        ],
        once: true,
    },
    // 새 런(튜토리얼을 마친 뒤): 매번 짧게.
    Line {
        id: "again",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_again,
        needs: &[Flag(key::TUTORIAL)],
        once: false,
    },
    // 모모와 내려갈 때(0056): 포포가 모모를 배웅한다. again_bori와 조건 수가 같아 표에서 앞선 이 줄이 이긴다.
    Line {
        id: "again_momo",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_momo,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::MOMO_BACK),
            // "고른 번호 1 이상"이면 도토 런에도 모모를 배웅했다(0201) → 이번 런의 캐릭터로(0264).
            As(Character::Momo),
        ],
        once: false,
    },
    // 도토와 내려갈 때(0201): 포포가 도토를 배웅한다.
    Line {
        id: "again_doto",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_doto,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::DOTO_MEMORY),
            As(Character::Doto),
        ],
        once: false,
    },
    // 콩이와 내려갈 때(0372): 포포가 콩이를 배웅한다.
    Line {
        id: "again_kongi",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_kongi,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::KONGI_BACK),
            As(Character::Kongi),
        ],
        once: false,
    },
    Line {
        id: "again_bori",
        when: When::RunStart,
        who: Speaker::Popo,
        text: |s| s.run_again_bori,
        needs: &[Flag(key::TUTORIAL), Flag(key::BORI_BACK)],
        once: false,
    },
    // 놓아준 뒤(0270, 0269 2.10). 반쪽 뒤의 할매는 와 있되 실은 깊은 데 남았다(D7), 참 뒤엔 눈을 뜬다.
    Line {
        id: "halmae_half",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_half,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::HALF_ENDING),
            NotFlag(key::TRUE_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    Line {
        id: "halmae_true",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_true,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::TRUE_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    // 실의 기억(0273 A): 여섯 조각을 다 본 뒤 마을의 할매가 한 번 — 참 엔딩 전·뒤 다르게.
    Line {
        id: "halmae_memory",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_memory,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::MEMORY_LAST),
            NotFlag(key::TRUE_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    Line {
        id: "halmae_memory_true",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.halmae_memory_true,
        needs: &[
            Flag(key::TUTORIAL),
            Flag(key::MEMORY_LAST),
            Flag(key::TRUE_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    // 아직 할매를 말하지 않던 이웃 다섯: 반쪽 뒤 한 번, 참 뒤 한 번.
    Line {
        id: "kongi_t_halmae",
        when: When::TalkKongi,
        who: Speaker::Kongi,
        text: |s| s.kongi_t_halmae,
        needs: &[Flag(key::HALF_ENDING), NotFlag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "kongi_t_halmae_true",
        when: When::TalkKongi,
        who: Speaker::Kongi,
        text: |s| s.kongi_t_halmae_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
    // 2장 햇볕 언덕이 풀린 뒤(0352, `regions.md` "마을: 보리·모모·토끼풀 가족의 한마디"): 원정대 귀환(H-8)을 본 뒤 한 번씩.
    // 참 엔딩 조건을 같이 걸어 할매 줄(조건 하나)보다 먼저 — 다녀온 이야기가 먼저다.
    Line {
        id: "c2_hill_bori",
        when: When::TalkBori,
        who: Speaker::Bori,
        text: |s| s.c2_hill_bori,
        needs: &[Flag(crate::lore::HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "c2_hill_momo",
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.c2_hill_momo,
        needs: &[Flag(crate::lore::HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    // 모모의 방울(고르는 일, 0354): 귀환 한마디를 들은 뒤 부탁 → 큰 풀 속의 방울을 주워 오면 고마움(모모 자리에 걸린다).
    Line {
        id: crate::errands::CHARM_ASK,
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.c2_momo_ask,
        needs: &[
            Seen("c2_hill_momo"),
            Flag(crate::lore::HOME_KEY),
            Flag(key::TRUE_ENDING),
        ],
        once: true,
    },
    Line {
        id: crate::errands::CHARM_THANKS,
        when: When::TalkMomo,
        who: Speaker::Momo,
        text: |s| s.c2_momo_thanks,
        needs: &[
            Seen(crate::errands::CHARM_ASK),
            Flag(crate::errands::CHARM_KEY),
            Flag(crate::lore::HOME_KEY),
            Flag(key::TRUE_ENDING),
        ],
        once: true,
    },
    // 2장 물가 숲이 풀린 뒤(0374, `regions.md` "마을 — 콩이"): 돌아온 길머리(W-9)를 본 뒤 한 번.
    Line {
        id: "c2_water_kongi",
        when: When::TalkKongi,
        who: Speaker::Kongi,
        text: |s| s.c2_water_kongi,
        needs: &[Flag(crate::lore::WATER_HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    // 2장 수관 마을이 풀린 뒤(0414, `regions.md` "마을 — 수수"): 돌아온 길머리(C-8)를 본 뒤 한 번.
    Line {
        id: "c2_canopy_susu",
        when: When::TalkSusu,
        who: Speaker::Susu,
        text: |s| s.c2_canopy_susu,
        needs: &[Flag(crate::lore::CANOPY_HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    // 2장 잊힌 정원이 풀린 뒤(0426, `regions.md` "마을 — 도토, 할매"): 돌아온 길머리(G-7)를 본 뒤 마을에 들면 할매가 한 번
    // (대본 G-7 끝 — 실뜨기를 하다 지도판 쪽을 본다), 도토에게 말을 걸면 한 번.
    Line {
        id: "c2_garden_halmae",
        when: When::Village,
        who: Speaker::Halmae,
        text: |s| s.c2_garden_halmae,
        needs: &[
            Flag(crate::lore::GARDEN_HOME_KEY),
            Flag(key::TRUE_ENDING),
            Seen("halmae_arrive"),
        ],
        once: true,
    },
    Line {
        id: "c2_garden_doto",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.c2_garden_doto,
        needs: &[Flag(crate::lore::GARDEN_HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "c2_hill_clover",
        when: When::TalkClover,
        who: Speaker::Clover,
        text: |s| s.c2_hill_clover,
        needs: &[Flag(crate::lore::HOME_KEY), Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "clover_t_halmae",
        when: When::TalkClover,
        who: Speaker::Clover,
        text: |s| s.clover_t_halmae,
        needs: &[Flag(key::HALF_ENDING), NotFlag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "clover_t_halmae_true",
        when: When::TalkClover,
        who: Speaker::Clover,
        text: |s| s.clover_t_halmae_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "susu_t_halmae",
        when: When::TalkSusu,
        who: Speaker::Susu,
        text: |s| s.susu_t_halmae,
        needs: &[Flag(key::HALF_ENDING), NotFlag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "susu_t_halmae_true",
        when: When::TalkSusu,
        who: Speaker::Susu,
        text: |s| s.susu_t_halmae_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "doto_t_halmae",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_halmae,
        needs: &[Flag(key::HALF_ENDING), NotFlag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "doto_t_halmae_true",
        when: When::TalkDoto,
        who: Speaker::Doto,
        text: |s| s.doto_t_halmae_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "nail_t_halmae",
        when: When::TalkNail,
        who: Speaker::NailHome,
        text: |s| s.nail_t_halmae,
        needs: &[Flag(key::HALF_ENDING), NotFlag(key::TRUE_ENDING)],
        once: true,
    },
    Line {
        id: "nail_t_halmae_true",
        when: When::TalkNail,
        who: Speaker::NailHome,
        text: |s| s.nail_t_halmae_true,
        needs: &[Flag(key::TRUE_ENDING)],
        once: true,
    },
];

/// 이웃의 늘 하는 말(0265): 말 걸 때마다 차례로 셋. 듣는 캐릭터마다 줄이 다르면 캐릭터마다 한 줄씩 둔다 —
/// 요령(무기·회피)이나 겪은 일을 말하는 줄은 그 캐릭터의 것으로(수수의 무기 바꾸기·콩이의 등딱지·Naïl의 배웅).
/// 예전엔 `app/stage.rs`에 이웃마다 배열이 흩어져 있어, Naïl의 요령이 모모·도토에게도 나왔다.
pub struct Chatter {
    pub who: Who,
    /// 누구에게(None = 누구에게나).
    pub to: Option<Character>,
    pub lines: [Tr; 3],
    pub face: Face,
    /// 기록 조건(없으면 늘). 할매는 참 엔딩 전·뒤로 말투가 갈린다(0270).
    pub need: Option<Cond>,
}

pub const CHATTER: &[Chatter] = &[
    Chatter {
        who: Who::Bori,
        to: None,
        lines: [|s| s.bori_1, |s| s.bori_2, |s| s.bori_3],
        face: Face::Normal,
        need: None,
    },
    // 수수의 셋째 줄 "다들 굴 밖에 안 나와"는 참 엔딩 전의 마을이다 — 반쪽 엔딩에도 실은 놓아주지 않았다(half_5).
    // 뒤에는 같은 자리에 손님이 끊이지 않는 말. 첫 줄(캐릭터마다의 무기 요령)과 둘째 줄은 그대로.
    Chatter {
        who: Who::Susu,
        to: Some(Character::Mole),
        lines: [|s| s.susu_v1, |s| s.susu_v2, |s| s.susu_v3],
        face: Face::Happy,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Momo),
        lines: [|s| s.susu_v1_momo, |s| s.susu_v2, |s| s.susu_v3],
        face: Face::Happy,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Doto),
        lines: [|s| s.susu_v1_doto, |s| s.susu_v2, |s| s.susu_v3],
        face: Face::Happy,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Kongi),
        lines: [|s| s.susu_v1_kongi, |s| s.susu_v2, |s| s.susu_v3],
        face: Face::Happy,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Mole),
        lines: [|s| s.susu_v1, |s| s.susu_v2, |s| s.susu_v3_open],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Momo),
        lines: [|s| s.susu_v1_momo, |s| s.susu_v2, |s| s.susu_v3_open],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Doto),
        lines: [|s| s.susu_v1_doto, |s| s.susu_v2, |s| s.susu_v3_open],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Susu,
        to: Some(Character::Kongi),
        lines: [|s| s.susu_v1_kongi, |s| s.susu_v2, |s| s.susu_v3_open],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Kongi,
        to: Some(Character::Mole),
        lines: [|s| s.kongi_v1, |s| s.kongi_v2, |s| s.kongi_v3],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Kongi,
        to: Some(Character::Momo),
        lines: [|s| s.kongi_v1, |s| s.kongi_v2_momo, |s| s.kongi_v3_momo],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Kongi,
        to: Some(Character::Doto),
        lines: [|s| s.kongi_v1, |s| s.kongi_v2_doto, |s| s.kongi_v3_doto],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Clover,
        to: None,
        lines: [|s| s.clover_v1, |s| s.clover_v2, |s| s.clover_v3],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Doto,
        to: None,
        lines: [|s| s.doto_v1, |s| s.doto_v2, |s| s.doto_v3],
        face: Face::Happy,
        need: None,
    },
    // 모모의 가운데 줄 "가족 냄새가 나, 찾으러 가자"는 토끼풀 가족이 돌아오기 전까지만. 뒤에는 같이 사는 아침.
    Chatter {
        who: Who::Momo,
        to: None,
        lines: [|s| s.momo_v1, |s| s.momo_v2, |s| s.momo_v3],
        face: Face::Happy,
        need: Some(NotFlag(key::CLOVER_BACK)),
    },
    Chatter {
        who: Who::Momo,
        to: None,
        lines: [|s| s.momo_v1, |s| s.momo_v2_home, |s| s.momo_v3],
        face: Face::Happy,
        need: Some(Flag(key::CLOVER_BACK)),
    },
    // 마을에 남은 Naïl(0249): 다른 캐릭터로 걸을 때만 서 있다. 가운데 줄은 지금 걷는 이에게.
    Chatter {
        who: Who::Nail,
        to: Some(Character::Momo),
        lines: [|s| s.nail_v1, |s| s.nail_v_momo, |s| s.nail_v2],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Nail,
        to: Some(Character::Doto),
        lines: [|s| s.nail_v1, |s| s.nail_v_doto, |s| s.nail_v2],
        face: Face::Happy,
        need: None,
    },
    Chatter {
        who: Who::Nail,
        to: Some(Character::Kongi),
        lines: [|s| s.nail_v1, |s| s.nail_v_kongi, |s| s.nail_v2],
        face: Face::Happy,
        need: None,
    },
    // 누룩 할매(0270): 한마디 뒤 실뜨기 고르기. 참 엔딩 전엔 실을 깊은 데 남긴 말투, 뒤엔 눈 뜬 말투.
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Mole),
        lines: [|s| s.hc_half_nail, |s| s.hc_half_a, |s| s.hc_half_b],
        face: Face::Normal,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Momo),
        lines: [|s| s.hc_half_momo, |s| s.hc_half_a, |s| s.hc_half_b],
        face: Face::Normal,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Doto),
        lines: [|s| s.hc_half_doto, |s| s.hc_half_a, |s| s.hc_half_b],
        face: Face::Normal,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Kongi),
        lines: [|s| s.hc_half_kongi, |s| s.hc_half_a, |s| s.hc_half_b],
        face: Face::Normal,
        need: Some(NotFlag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Mole),
        lines: [|s| s.hc_true_nail, |s| s.hc_true_a, |s| s.hc_true_b],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Momo),
        lines: [|s| s.hc_true_momo, |s| s.hc_true_a, |s| s.hc_true_b],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Doto),
        lines: [|s| s.hc_true_doto, |s| s.hc_true_a, |s| s.hc_true_b],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
    Chatter {
        who: Who::Halmae,
        to: Some(Character::Kongi),
        lines: [|s| s.hc_true_kongi, |s| s.hc_true_a, |s| s.hc_true_b],
        face: Face::Happy,
        need: Some(Flag(key::TRUE_ENDING)),
    },
];

/// `who`가 `ch`에게 하는 늘 하는 말. 그 캐릭터의 줄이 먼저, 없으면 누구에게나 하는 줄.
pub fn chatter(who: Who, ch: Character, p: &Profile) -> Option<&'static Chatter> {
    let ok = |c: &&Chatter| c.who == who && c.need.is_none_or(|n| n.holds(p, ch));
    CHATTER
        .iter()
        .filter(ok)
        .find(|c| c.to == Some(ch))
        .or_else(|| CHATTER.iter().filter(ok).find(|c| c.to.is_none()))
}

/// 이웃이 지금 걷는 캐릭터 본인에게 주는 무기(0246 → 0265 → 0266): 아직 없으면 말을 걸 때 한 번. 무기는 그 캐릭터 것만.
/// 캐릭터마다 같은 틀(0266): 수수는 가벼운 무기(Naïl 새싹 발톱 — 첫 만남 장면 `susu_meet` · 모모 새싹 짚신 · 도토 해바라기씨),
/// 콩이는 등딱지를 여는 무거운 무기(바위 발톱·조약돌 덧신·호두). 콩이는 길의 주인을 이긴 캐릭터에게 그 자리에서 주고
/// (`cutscene::kongi_returns`), 다른 캐릭터는 마을에서 받는다.
pub struct Gift {
    pub who: Who,
    pub to: Character,
    pub weapon: usize,
    pub line: Tr,
}

pub const GIFTS: &[Gift] = &[
    Gift {
        who: Who::Susu,
        to: Character::Momo,
        weapon: crate::equipment::SANDALS,
        line: |s| s.susu_sandal,
    },
    Gift {
        who: Who::Susu,
        to: Character::Doto,
        weapon: crate::equipment::SEEDS,
        line: |s| s.susu_seeds,
    },
    Gift {
        who: Who::Kongi,
        to: Character::Doto,
        weapon: crate::equipment::WALNUT,
        line: |s| s.kongi_walnut,
    },
    Gift {
        who: Who::Kongi,
        to: Character::Momo,
        weapon: crate::equipment::PEBBLE,
        line: |s| s.kongi_pebble,
    },
    Gift {
        who: Who::Kongi,
        to: Character::Mole,
        weapon: crate::equipment::STONE_CLAW,
        line: |s| s.kongi_stone,
    },
    // 콩이로 걸으면(0372): 수수는 가벼운 머리띠, 무거운 것은 콩이 자신 대신 Naïl이 — 바위 발톱의 답례.
    Gift {
        who: Who::Susu,
        to: Character::Kongi,
        weapon: crate::equipment::BAND,
        line: |s| s.susu_band,
    },
    Gift {
        who: Who::Nail,
        to: Character::Kongi,
        weapon: crate::equipment::HELM,
        line: |s| s.nail_helm,
    },
];

pub fn gift(who: Who, ch: Character) -> Option<&'static Gift> {
    GIFTS.iter().find(|g| g.who == who && g.to == ch)
}

/// 이웃의 화자(대화창 이름·초상화).
pub fn speaker(who: Who) -> Speaker {
    match who {
        Who::Popo => Speaker::Popo,
        Who::Bori => Speaker::Bori,
        Who::Halmae => Speaker::Halmae,
        Who::Momo => Speaker::Momo,
        Who::Doto => Speaker::Doto,
        Who::Susu => Speaker::Susu,
        Who::Kongi => Speaker::Kongi,
        Who::Clover => Speaker::Clover,
        Who::Nail => Speaker::NailHome,
    }
}

/// 한 줄이 지금 왜 나오거나 안 나오는가(0269 R34, 대화 검수): 조건마다 맞는지, 이미 봤는지, 구체성, 골랐는지.
#[cfg_attr(not(feature = "dev"), allow(dead_code))]
pub struct Candidate {
    pub line: &'static Line,
    pub conds: Vec<(Cond, bool)>,
    /// `once`가 아니거나 아직 안 봤다.
    pub fresh: bool,
    pub specificity: usize,
    /// 조건이 다 맞고 fresh.
    pub ok: bool,
    /// 이 줄이 나온다.
    pub chosen: bool,
}

/// `when`의 모든 줄을 기록을 바꾸지 않고 따져 본다. 고르는 규칙은 `pick`과 같다(한 곳).
#[cfg_attr(not(feature = "dev"), allow(dead_code))]
pub fn candidates(p: &Profile, when: When, ch: Character) -> Vec<Candidate> {
    let chosen = pick(p, when, ch).map(|l| l.id);
    LINES
        .iter()
        .filter(|l| l.when == when)
        .map(|l| {
            let conds: Vec<(Cond, bool)> = l.needs.iter().map(|c| (*c, c.holds(p, ch))).collect();
            let fresh = !l.once || !p.flag(&key::line(l.id));
            Candidate {
                line: l,
                ok: fresh && conds.iter().all(|(_, ok)| *ok),
                conds,
                fresh,
                specificity: l.specificity(),
                chosen: chosen == Some(l.id),
            }
        })
        .collect()
}

/// 지금 할 한마디를 고른다(기록은 바꾸지 않는다): 조건이 다 맞는 줄 가운데 가장 구체적인 것, 같으면 표에서 앞의 것.
pub fn pick(p: &Profile, when: When, ch: Character) -> Option<&'static Line> {
    let mut best: Option<&'static Line> = None;
    for l in LINES {
        let fresh = !l.once || !p.flag(&key::line(l.id));
        if l.when == when
            && fresh
            && l.needs.iter().all(|c| c.holds(p, ch))
            && best.is_none_or(|b| l.specificity() > b.specificity())
        {
            best = Some(l);
        }
    }
    best
}

/// 지금 할 한마디. `ch`는 지금 걷는 캐릭터(말을 듣는 이). 고른 `once` 줄은 기록에 남긴다(저장은 부른 쪽이).
pub fn take(p: &mut Profile, when: When, ch: Character) -> Option<&'static Line> {
    let best = pick(p, when, ch);
    if let Some(l) = best.filter(|l| l.once) {
        p.set(&key::line(l.id));
    }
    best
}

/// 이웃에게 말을 걸면 무엇이 일어나는가(0269 R34): 앱의 말 걸기 갈림을 순수 함수 하나로 — 앱은 결과를 실행만 하고,
/// 대화 검수 화면·시험은 같은 함수로 미리 본다. 순서가 곧 우선순위다.
#[derive(Clone, Copy)]
pub enum Talk {
    /// 마을의 포포: 꾸미기·짐 창.
    Decor,
    /// 쉼터의 포포: 가게.
    Shop,
    /// 진행에 맞는 한 번짜리(또는 늘) 한마디(`take`로 실제로 고른다).
    Story(When),
    /// 수수의 첫 만남(나일만, 새싹 발톱).
    SusuMeet,
    /// 이웃이 지금 캐릭터 본인에게 주는 무기.
    Gift(&'static Gift),
    /// 늘 하는 말 하나(차례).
    Chatter(Tr, Face),
    /// 할매(0270): 늘 하는 말 하나 뒤에 실뜨기 고르기.
    ChatterKnots(Tr, Face),
    /// 할매: 실뜨기 고르기.
    KnotPick,
    /// 이웃의 부탁(0273 B): 부탁하기 / 찾아 온 것을 돌려받기(`quests::talk`).
    Quest(usize, crate::quests::Step),
    /// 할 말이 없다.
    Nothing,
}

/// 말 걸기의 상황. `owns`: 그 무기를 이미 가졌나. `turn`: 이 이웃에게 몇 번째로 말 거나(늘 하는 말 차례).
pub struct TalkCtx<'a> {
    pub profile: &'a Profile,
    pub ch: Character,
    pub village: bool,
    pub owns: &'a dyn Fn(usize) -> bool,
    pub turn: u32,
}

pub fn talk_route(who: Who, c: &TalkCtx) -> Talk {
    let story = |w: When| pick(c.profile, w, c.ch).is_some().then_some(Talk::Story(w));
    // 이웃의 부탁(0273 B)은 마을에서만(쉼터에 사는 수수는 쉼터에서). 포포는 말 걸면 늘 마을 창이라 그보다 먼저, 다른 이웃은 진행 한마디 다음.
    let quest = (c.village || crate::quests::talk_anywhere(who))
        .then(|| crate::quests::talk(who, c.profile))
        .flatten()
        .map(|(q, step)| Talk::Quest(q, step));
    if who == Who::Popo {
        if let Some(q) = quest {
            return q;
        }
    }
    let first = match who {
        Who::Popo if c.village => Some(Talk::Decor),
        Who::Popo => Some(Talk::Shop),
        // 보리·모모·도토: 진행에 맞는 말이 있으면 그것부터(0051).
        Who::Bori => story(When::TalkBori),
        Who::Momo => story(When::TalkMomo),
        Who::Doto => story(When::TalkDoto),
        // 수수의 첫 만남은 같은 "파는 손"을 알아보는 장면이라 나일에게만(0264). 발톱이 이미 있으면 건너뛴다.
        Who::Susu
            if c.ch == Character::Mole
                && !c.profile.flag(key::SPROUT)
                && !(c.owns)(crate::equipment::SPROUT_CLAW) =>
        {
            Some(Talk::SusuMeet)
        }
        // 할매를 두고 하는 한 번짜리 줄(0270).
        Who::Susu => story(When::TalkSusu),
        Who::Kongi => story(When::TalkKongi),
        Who::Clover => story(When::TalkClover),
        Who::Nail => story(When::TalkNail),
        _ => None,
    };
    if let Some(t) = first.or(quest) {
        return t;
    }
    if let Some(g) = gift(who, c.ch).filter(|g| !(c.owns)(g.weapon)) {
        return Talk::Gift(g);
    }
    if let Some(ch) = chatter(who, c.ch, c.profile) {
        let line = ch.lines[c.turn as usize % ch.lines.len()];
        if who == Who::Halmae {
            return Talk::ChatterKnots(line, ch.face);
        }
        return Talk::Chatter(line, ch.face);
    }
    match who {
        Who::Halmae => Talk::KnotPick,
        _ => Talk::Nothing,
    }
}

/// 이웃 번호(이웃마다 늘 하는 말 차례를 따로 센다).
pub fn who_index(who: Who) -> usize {
    who as usize
}

/// 이웃 수.
pub const WHO_COUNT: usize = 9;

/// 대화 검수 화면·시험의 미리 짠 기록(0269 R34): 진행 순서대로 쌓인다. 진짜 슬롯과 상관없는 값이다.
#[cfg(any(test, feature = "dev"))]
pub fn presets() -> Vec<(&'static str, Profile)> {
    let mut v = Vec::new();
    let mut p = Profile::default();
    v.push(("처음(튜토리얼 전)", p.clone()));
    p.set(key::TUTORIAL);
    p.set(&key::line("village_intro"));
    v.push(("튜토리얼 뒤", p.clone()));
    p.set(key::BORI_BACK);
    p.add(key::DEATHS, 3);
    v.push(("보리 돌아옴·쓰러짐 3", p.clone()));
    p.add(key::MOMO_WINS, 3);
    p.set(key::MOMO_BACK);
    v.push(("모모 돌아옴", p.clone()));
    p.set(key::DOTO_MEMORY);
    p.set(key::KONGI_BACK);
    v.push(("도토 기억·콩이 돌아옴", p.clone()));
    p.set(key::HALF_ENDING);
    v.push(("반쪽 엔딩", p.clone()));
    p.set(key::TRUE_ENDING);
    v.push(("참 엔딩", p.clone()));
    p.set(key::CLOVER_BACK);
    p.set(key::MOMO_DEEP);
    p.set(key::DOTO_DEEP);
    v.push(("토끼풀 가족·셋 다 끝", p.clone()));
    v
}

/// 쉼터의 빈 자리(0046·0067·0201): 모모를 이긴 만큼 꽃잎이 물들어 있다. 모모로 왔으면 제 자리라 1인칭으로.
pub fn seat_line(ch: Character, momo_wins: u32) -> (Tr, Face) {
    match momo_wins {
        _ if ch == Character::Momo => (|s| s.seat_momo, Face::Happy),
        // 도토(0201): 남의 자리 곁에 도토리 하나 — 잊지 않게 묻는 버릇.
        _ if ch == Character::Doto => (|s| s.seat_doto, Face::Normal),
        // 콩이(0372): 기다리는 자리인 줄 안다 — 문 앞에서 오래 기다려 봤으니까.
        _ if ch == Character::Kongi => (|s| s.seat_kongi, Face::Normal),
        0 => (|s| s.seat_1, Face::Worried),
        1 => (|s| s.seat_p1, Face::Worried),
        2 => (|s| s.seat_p2, Face::Worried),
        _ => (|s| s.seat_p3, Face::Worried),
    }
}

#[cfg(test)]
mod route_tests {
    use super::*;

    fn ctx<'a>(
        p: &'a Profile,
        ch: Character,
        village: bool,
        owns: &'a dyn Fn(usize) -> bool,
        turn: u32,
    ) -> TalkCtx<'a> {
        TalkCtx {
            profile: p,
            ch,
            village,
            owns,
            turn,
        }
    }

    /// 0269 R34: 말 걸기 갈림이 앱에 있던 순서 그대로인지.
    #[test]
    fn talk_route_keeps_the_old_order() {
        let none = |_: usize| false;
        let all = |_: usize| true;
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        // 이웃의 부탁(0273 B): 마을의 포포는 부탁이 먼저(한 번), 들은 뒤엔 늘 마을 창. 쉼터에서는 부탁하지 않는다.
        assert!(matches!(
            talk_route(Who::Popo, &ctx(&p, Character::Mole, true, &none, 0)),
            Talk::Quest(crate::quests::POPO, crate::quests::Step::Ask)
        ));
        crate::quests::advance(&mut p, crate::quests::POPO, crate::quests::Step::Ask);
        assert!(matches!(
            talk_route(Who::Popo, &ctx(&p, Character::Mole, true, &none, 0)),
            Talk::Decor
        ));
        // 쉼터에 사는 수수는 쉼터에서 부탁한다(다른 부탁이 열려 있어도, 0405) — 마을 이웃은 쉼터에서 부탁하지 않는다.
        let mut q = Profile::default();
        q.set(key::TUTORIAL);
        q.set(key::SPROUT);
        assert!(matches!(
            talk_route(Who::Susu, &ctx(&q, Character::Mole, false, &all, 0)),
            Talk::Quest(crate::quests::SUSU, crate::quests::Step::Ask)
        ));
        assert!(matches!(
            talk_route(Who::Popo, &ctx(&p, Character::Mole, false, &none, 0)),
            Talk::Shop
        ));
        // 수수: 나일에게만 첫 만남, 발톱이 있으면 늘 하는 말(부탁은 돌려준 기록에서 — 열려 있으면 부탁이 먼저).
        crate::quests::advance(&mut p, crate::quests::SUSU, crate::quests::Step::Ask);
        crate::quests::advance(&mut p, crate::quests::SUSU, crate::quests::Step::Thanks);
        assert!(matches!(
            talk_route(Who::Susu, &ctx(&p, Character::Mole, false, &none, 0)),
            Talk::SusuMeet
        ));
        assert!(matches!(
            talk_route(Who::Susu, &ctx(&p, Character::Mole, false, &all, 0)),
            Talk::Chatter(..)
        ));
        // 모모로 수수: 새싹 짚신 선물, 가졌으면 늘 하는 말.
        assert!(
            matches!(talk_route(Who::Susu, &ctx(&p, Character::Momo, false, &none, 0)), Talk::Gift(g) if g.weapon == crate::equipment::SANDALS)
        );
        assert!(matches!(
            talk_route(Who::Susu, &ctx(&p, Character::Momo, false, &all, 0)),
            Talk::Chatter(..)
        ));
        // 할매(0270): 한마디 뒤 실뜨기. 참 엔딩 전·뒤로 말이 갈린다.
        let half = talk_route(Who::Halmae, &ctx(&p, Character::Mole, true, &all, 0));
        assert!(matches!(half, Talk::ChatterKnots(..)));
        let mut q = p.clone();
        q.set(key::TRUE_ENDING);
        let after = talk_route(Who::Halmae, &ctx(&q, Character::Mole, true, &all, 0));
        if let (Talk::ChatterKnots(x, _), Talk::ChatterKnots(y, _)) = (half, after) {
            let ko = &crate::i18n::KO;
            assert_ne!(x(ko), y(ko), "참 뒤엔 다른 말투");
        } else {
            panic!("할매는 한마디 뒤 실뜨기");
        }
        // 늘 하는 말은 차례대로 돈다.
        let a = talk_route(Who::Bori, &ctx(&p, Character::Mole, true, &all, 0));
        let b = talk_route(Who::Bori, &ctx(&p, Character::Mole, true, &all, 1));
        if let (Talk::Chatter(x, _), Talk::Chatter(y, _)) = (a, b) {
            let ko = &crate::i18n::KO;
            assert_ne!(x(ko), y(ko));
        }
    }

    /// 0269 R34: 어느 줄도 영영 가려지지 않는다 — 제 조건만 채운 기록에서, 앞을 막는 줄이 `once`면 보고 넘어가며
    /// 언젠가 그 줄이 나와야 한다(늘 하는 줄이 늘 이기면 그 줄은 죽은 글이다).
    #[test]
    fn no_line_is_shadowed_forever() {
        for l in LINES {
            let mut p = Profile::default();
            let mut ch = Character::Mole;
            for c in l.needs {
                match *c {
                    Cond::DeathsAtLeast(n) => p.add(key::DEATHS, n),
                    Cond::CountAtLeast(k, n) => p.add(k, n),
                    Cond::As(c) => ch = c,
                    Cond::Flag(k) => {
                        p.set(k);
                    }
                    Cond::Seen(id) => {
                        p.set(&key::line(id));
                    }
                    Cond::NotAs(_) | Cond::NotFlag(_) => {}
                }
            }
            if l.needs
                .iter()
                .any(|c| matches!(c, Cond::NotAs(x) if *x == ch))
            {
                ch = [Character::Mole, Character::Momo, Character::Doto]
                    .into_iter()
                    .find(|x| {
                        !l.needs
                            .iter()
                            .any(|c| matches!(c, Cond::NotAs(y) if y == x))
                    })
                    .unwrap();
            }
            assert!(
                l.needs.iter().all(|c| c.holds(&p, ch)),
                "{}: 제 조건끼리 어긋난다",
                l.id
            );
            let mut shown = false;
            for _ in 0..LINES.len() {
                match take(&mut p, l.when, ch) {
                    Some(w) if w.id == l.id => {
                        shown = true;
                        break;
                    }
                    Some(w) if w.once => {}
                    other => panic!("{}: {:?}이(가) 늘 먼저 나온다", l.id, other.map(|w| w.id)),
                }
            }
            assert!(shown, "{}: 나오지 않는다", l.id);
        }
    }
}

#[cfg(test)]
mod tests {
    /// 돌아온 길머리(G-7, 0426) 뒤 마을: 들어서면 할매가, 도토에게 말을 걸면 도토가 한 번씩.
    #[test]
    fn after_the_garden_home_halmae_and_doto_speak_once() {
        let mut p = Profile::default();
        for k in [
            key::TUTORIAL,
            key::TRUE_ENDING,
            crate::lore::GARDEN_HOME_KEY,
        ] {
            p.set(k);
        }
        p.set(&key::line("halmae_arrive"));
        let heard = |p: &mut Profile, when: When| {
            let mut ids = Vec::new();
            while let Some(l) = take(p, when, Character::Mole).filter(|l| l.once) {
                ids.push(l.id);
            }
            ids
        };
        assert!(heard(&mut p, When::Village).contains(&"c2_garden_halmae"));
        assert!(heard(&mut p, When::TalkDoto).contains(&"c2_garden_doto"));
        assert!(
            !heard(&mut p, When::Village).contains(&"c2_garden_halmae"),
            "한 번"
        );
    }

    /// 포포의 배웅(0201): 이번 런의 캐릭터마다 제 줄. 예전엔 "char_pick ≥ 1"이라 도토 런에도 모모를 배웅했다.
    #[test]
    fn run_start_line_follows_picked_character() {
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        p.set(key::MOMO_BACK);
        p.set(key::DOTO_MEMORY);
        assert_eq!(
            take(&mut p, When::RunStart, Character::Momo).unwrap().id,
            "again_momo"
        );
        assert_eq!(
            take(&mut p, When::RunStart, Character::Doto).unwrap().id,
            "again_doto"
        );
        let id = take(&mut p, When::RunStart, Character::Mole).unwrap().id;
        assert!(id != "again_momo" && id != "again_doto", "{id}");
        // 도토로 끝까지 닿은 뒤 마을의 도토는 한 번 씨앗 이야기를 한다(참 엔딩 전에만).
        p.set(key::DOTO_DEEP);
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_deep"
        );
    }

    /// 말을 듣는 이(0264): 이웃은 눈앞의 캐릭터를 제삼자로 말하지 않고, 다른 캐릭터의 일을 그에게 하지 않는다.
    /// 도토로 걸으면 보리·모모는 "도토가 …"가 아니라 도토에게 말하고, 나일에게 하던 줄은 나일에게 남는다.
    #[test]
    fn neighbors_speak_to_the_character_in_front_of_them() {
        let doto_run = |p: &mut Profile, when| take(p, when, Character::Doto).map(|l| l.id);
        let mut p = Profile::default();
        p.set(key::DOTO_MEMORY);
        p.set(key::DOTO_DEEP);
        assert_eq!(doto_run(&mut p, When::TalkMomo), Some("momo_t_doto_self"));
        assert_eq!(
            doto_run(&mut p, When::TalkMomo),
            None,
            "도토에게 '도토가 …' 줄은 없다"
        );
        assert_eq!(doto_run(&mut p, When::TalkBori), Some("bori_t_doto_self"));
        // 같은 기록을 나일로: 나일에게 하던 줄은 그대로 남아 있다(한 번씩).
        assert_eq!(
            take(&mut p, When::TalkMomo, Character::Mole).unwrap().id,
            "momo_t_doto"
        );
        assert_eq!(
            take(&mut p, When::TalkBori, Character::Mole).unwrap().id,
            "bori_t_doto"
        );
        // 참 엔딩 뒤 꽃잎 이야기도 도토에게는 "네가 그러랬잖아".
        p.set(key::TRUE_ENDING);
        assert_eq!(doto_run(&mut p, When::TalkMomo), Some("momo_t_true_doto"));
        // 도토의 참 엔딩 뒤 "고마워"는 씨앗을 묻은 나일에게, 모모에게는 "나일한테 전해 줘"(0266).
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Momo).unwrap().id,
            "doto_t_true_momo"
        );
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_true"
        );

        // 모모로: 보리는 모모에게 직접, 도토의 씨앗 이야기는 "나일한테 전해 줄래?", 나일의 독·쓰러짐 요령·반쪽 엔딩 말은 없다.
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        p.set(key::MOMO_BACK);
        p.set(key::DOTO_DEEP);
        p.set(key::VENOM);
        p.set(key::HALF_ENDING);
        p.add(key::DEATHS, 9);
        assert_eq!(
            take(&mut p, When::TalkBori, Character::Momo).unwrap().id,
            "bori_t_momo_self"
        );
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Momo).unwrap().id,
            "doto_t_deep_momo"
        );
        // 반쪽 뒤 할매 이야기(0270)는 누구에게나 — 독 발톱 줄은 나일의 것이라 그다음은 없다.
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Momo).unwrap().id,
            "doto_t_halmae"
        );
        assert!(
            take(&mut p, When::TalkDoto, Character::Momo).is_none(),
            "독 발톱은 나일의 것"
        );
        let bori: Vec<_> = std::iter::from_fn(|| take(&mut p, When::TalkBori, Character::Momo))
            .map(|l| l.id)
            .collect();
        assert!(
            !bori.contains(&"bori_t_falls") && !bori.contains(&"bori_t_momo"),
            "{bori:?}"
        );
        assert_eq!(
            take(&mut p, When::RunStart, Character::Momo).unwrap().id,
            "again_momo"
        );
        assert_eq!(
            take(&mut p, When::RunStart, Character::Mole).unwrap().id,
            "after_half"
        );
        // 나일이 들을 줄은 나일에게 남았다.
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_deep"
        );
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_venom"
        );
        assert_eq!(
            take(&mut p, When::TalkBori, Character::Mole).unwrap().id,
            "bori_t_momo"
        );
    }

    /// 이웃의 늘 하는 말·선물(0265): 표에 줄이 있는 이웃은 캐릭터 셋 모두에게 할 말이 있고(마을의 Naïl은 다른 캐릭터에게만),
    /// 모모·도토가 듣는 줄에는 Naïl의 동사·무기(발톱·굴·솟구치기·두더지)가 없다. 선물은 받는 캐릭터 본인의 무기 종류.
    #[test]
    fn neighbor_talk_is_written_for_each_character() {
        use crate::equipment::WEAPONS;
        let ko = &crate::i18n::KO;
        let naily = ["발톱", "굴로", "솟구", "두더지", "나일이"];
        let neighbors: Vec<Who> = {
            let mut v: Vec<Who> = CHATTER.iter().map(|c| c.who).collect();
            v.dedup();
            v
        };
        for who in neighbors {
            for d in &crate::characters::ALL {
                let ch = d.id;
                // 걷는 캐릭터의 이웃 자리는 빈다(Naïl·콩이, 0249·0372).
                if (who == Who::Nail && ch == Character::Mole)
                    || (who == Who::Kongi && ch == Character::Kongi)
                {
                    continue;
                }
                let c = chatter(who, ch, &Profile::default())
                    .unwrap_or_else(|| panic!("{who:?}이 {ch:?}에게 할 말이 없다"));
                for l in c.lines {
                    let t = l(ko);
                    if ch != Character::Mole {
                        assert!(
                            !naily.iter().any(|w| t.contains(w)),
                            "{who:?} → {ch:?}: Naïl의 말 {t}"
                        );
                    }
                }
            }
        }
        for g in GIFTS {
            assert_eq!(
                WEAPONS[g.weapon].kind,
                g.to.def().weapon_kind,
                "{:?}가 {:?}에게 남의 무기를 준다",
                g.who,
                g.to
            );
        }
        // 캐릭터마다 같은 틀(0266): 콩이는 다른 셋에게 무거운 무기(콩이 자신에게는 Naïl이, 0372), 수수는 가벼운 무기
        // (Naïl은 첫 만남 장면이 따로).
        use crate::equipment::{SPROUT_CLAW, WALNUT};
        let weight = |w: usize| WEAPONS[w].moveset.hits.len();
        for d in &crate::characters::ALL {
            let giver = if d.id == Character::Kongi {
                Who::Nail
            } else {
                Who::Kongi
            };
            let heavy = gift(giver, d.id).expect("무거운 것").weapon;
            let light = match gift(Who::Susu, d.id) {
                Some(g) => g.weapon,
                None => {
                    assert_eq!(d.id, Character::Mole);
                    SPROUT_CLAW
                }
            };
            assert!(
                weight(light) > weight(heavy),
                "{:?}: 수수 것이 가볍다(타가 많다)",
                d.id
            );
            assert!(WEAPONS[heavy].key.is_some() && WEAPONS[light].key.is_some());
        }
        assert_eq!(gift(Who::Kongi, Character::Doto).unwrap().weapon, WALNUT);
    }

    /// 늘 하는 말은 지난 일을 지금처럼 말하지 않는다: 바뀐 칸만 바뀌고, 나머지 줄(요령·성격)은 그대로.
    #[test]
    fn chatter_follows_story_state() {
        let s = &crate::i18n::KO;
        let mut p = Profile::default();
        let momo = |p: &Profile| chatter(Who::Momo, Character::Mole, p).unwrap();
        assert_eq!(momo(&p).lines[1](s), s.momo_v2);
        p.set(key::CLOVER_BACK);
        let home = momo(&p);
        assert_eq!(home.lines[1](s), s.momo_v2_home);
        assert_eq!(home.lines[0](s), s.momo_v1);
        assert_eq!(home.lines[2](s), s.momo_v3);

        let tips = [
            (Character::Mole, s.susu_v1),
            (Character::Momo, s.susu_v1_momo),
            (Character::Doto, s.susu_v1_doto),
        ];
        let mut p = Profile::default();
        p.set(key::HALF_ENDING);
        for (ch, tip) in tips {
            let c = chatter(Who::Susu, ch, &p).unwrap();
            assert_eq!((c.lines[0](s), c.lines[2](s)), (tip, s.susu_v3), "{ch:?}");
        }
        p.set(key::TRUE_ENDING);
        for (ch, tip) in tips {
            let c = chatter(Who::Susu, ch, &p).unwrap();
            assert_eq!(c.lines[0](s), tip, "{ch:?}: 무기 요령은 참 엔딩 뒤에도");
            assert_eq!(c.lines[1](s), s.susu_v2);
            assert_eq!(c.lines[2](s), s.susu_v3_open, "{ch:?}");
        }
    }

    /// 캐릭터로 가른 줄은 나일이 듣는 차례를 바꾸지 않는다: 캐릭터 조건은 구체성에 세지 않는다.
    #[test]
    fn character_conditions_do_not_reorder_lines() {
        let mut p = Profile::default();
        p.set(key::CLOVER_BACK);
        p.set(key::DOTO_MEMORY);
        p.set(key::BORI_BACK);
        let order: Vec<_> = std::iter::from_fn(|| take(&mut p, When::TalkMomo, Character::Mole))
            .map(|l| l.id)
            .collect();
        assert_eq!(order, ["momo_clover", "momo_t_doto", "momo_t_bori"]);
    }

    use super::*;

    fn died(p: &mut Profile, n: u32) {
        p.add(key::DEATHS, n);
    }

    #[test]
    fn most_specific_line_wins_and_once_lines_do_not_repeat() {
        let mut p = Profile::default();
        assert!(
            take(&mut p, When::Wake, Character::Mole).is_none(),
            "쓰러진 적이 없으면 말이 없다"
        );
        died(&mut p, 1);
        assert_eq!(
            take(&mut p, When::Wake, Character::Mole).unwrap().id,
            "first_wake"
        );
        assert!(
            take(&mut p, When::Wake, Character::Mole).is_none(),
            "한 번 본 줄은 다시 안 나온다"
        );
        died(&mut p, 1);
        p.set(key::BORI_BACK);
        assert_eq!(
            take(&mut p, When::Wake, Character::Mole).unwrap().id,
            "bori_fall"
        );
        died(&mut p, 1);
        assert_eq!(
            take(&mut p, When::Wake, Character::Mole).unwrap().id,
            "roots_again"
        );
        died(&mut p, 2);
        assert_eq!(
            take(&mut p, When::Wake, Character::Mole).unwrap().id,
            "assist_hint"
        );
        died(&mut p, 10);
        assert_eq!(take(&mut p, When::Wake, Character::Mole).unwrap().id, "ten");
    }

    #[test]
    fn assist_hint_is_skipped_when_assist_is_on() {
        let mut p = Profile::default();
        died(&mut p, 5);
        p.set(&key::line("first_wake"));
        p.set(&key::line("roots_again"));
        p.set(key::ASSIST);
        assert!(take(&mut p, When::Wake, Character::Mole).is_none());
    }

    #[test]
    fn momo_village_lines_follow_wins() {
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        p.set(key::BORI_BACK);
        assert_eq!(
            take(&mut p, When::Village, Character::Mole).unwrap().id,
            "village_intro"
        );
        assert!(take(&mut p, When::Village, Character::Mole).is_none());
        p.add(key::MOMO_WINS, 1);
        assert_eq!(
            take(&mut p, When::Village, Character::Mole).unwrap().id,
            "bori_momo"
        );
        p.add(key::MOMO_WINS, 2);
        p.set(key::MOMO_BACK);
        assert_eq!(
            take(&mut p, When::Village, Character::Mole).unwrap().id,
            "popo_momo"
        );
        assert!(take(&mut p, When::Village, Character::Mole).is_none());
    }

    #[test]
    fn talk_lines_follow_progress_once_then_fall_back() {
        let mut p = Profile::default();
        assert!(
            take(&mut p, When::TalkBori, Character::Mole).is_none(),
            "진행이 없으면 늘 하는 말"
        );
        p.set(key::HALF_ENDING);
        p.set(key::MOMO_BACK);
        assert_eq!(
            take(&mut p, When::TalkBori, Character::Mole).unwrap().id,
            "bori_t_momo"
        );
        assert_eq!(
            take(&mut p, When::TalkBori, Character::Mole).unwrap().id,
            "bori_t_halmae"
        );
        assert!(take(&mut p, When::TalkBori, Character::Mole).is_none());
        assert_eq!(
            take(&mut p, When::TalkMomo, Character::Mole).unwrap().id,
            "momo_t_deep"
        );
    }

    /// 0053: 도토의 말은 독 발톱·참 엔딩을 따르고, 실뜨기 셋째 단계가 열리면 모모가 한마디.
    #[test]
    fn later_progress_lines_play_once() {
        let mut p = Profile::default();
        assert!(take(&mut p, When::TalkDoto, Character::Mole).is_none());
        p.set(key::VENOM);
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_venom"
        );
        assert!(take(&mut p, When::TalkDoto, Character::Mole).is_none());
        p.add(crate::journal::KNOTS_OPEN, 3);
        assert_eq!(
            take(&mut p, When::TalkMomo, Character::Mole).unwrap().id,
            "momo_t_knot"
        );
        p.set(key::TRUE_ENDING);
        assert_eq!(
            take(&mut p, When::TalkDoto, Character::Mole).unwrap().id,
            "doto_t_true"
        );
    }

    #[test]
    fn run_start_lines_repeat_and_follow_bori() {
        let mut p = Profile::default();
        assert!(
            take(&mut p, When::RunStart, Character::Mole).is_none(),
            "튜토리얼 전엔 오프닝이 한다"
        );
        p.set(key::TUTORIAL);
        assert_eq!(
            take(&mut p, When::RunStart, Character::Mole).unwrap().id,
            "again"
        );
        assert_eq!(
            take(&mut p, When::RunStart, Character::Mole).unwrap().id,
            "again"
        );
        p.set(key::BORI_BACK);
        assert_eq!(
            take(&mut p, When::RunStart, Character::Mole).unwrap().id,
            "again_bori"
        );
    }
}
