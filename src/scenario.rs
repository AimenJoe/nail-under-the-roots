//! 개발용 시나리오: 원하는 방 구성으로 바로 시작한다. `dev` feature(기본 켬)에서만 타이틀에 보인다.
//! 새 시나리오는 여기 목록에 한 줄 추가. 수치 조정(손맛)은 tuning.rs, 적 구성은 여기.

use macroquad::prelude::*;

use crate::biome::Biome;
use crate::enemy::{Enemy, Kind};
use crate::loot::{Loot, LootKind};
use crate::world::World;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scenario {
    /// 타이틀 "시작": 필드(모험)에서 오프닝 컷씬 → 튜토리얼 → 자유 탐험(docs/decisions/0019).
    Normal,
    /// 필드에서 바로(컷씬·튜토리얼 없이, 발톱 들고).
    Field,
    /// 필드에서 곧장 던전으로.
    Dungeon,
    /// 굴 지도 확인(0315): 굴의 반쯤을 이미 돌아본 채로 시작방에.
    DenMap,
    /// 문 자리 확인(0317): 시작방에 옮겨진 문과 넓게 튼 문이 있는 굴, 방은 모두 비운 채로.
    DenGates,
    /// 통로 방 확인(0318): 시작방 바로 옆이 통로인 굴.
    DenPassage,
    /// 굴 끝의 구멍 확인(0323·0324): 길이 갈리는 굴(참)·다음 굴이 하나뿐인 굴(거짓)의 끝방에서 — 어느 쪽이든 구멍이 길 지도를 연다.
    DenEnd(bool),
    /// 큰 방·ㄱ자 방 확인(0320): 넓은 방이 그 칸 수(3 = ㄱ자, 4 = 2×2)로 자란 굴의 그 방 안에서.
    DenBig(usize),
    /// 잠기지 않는 싸움방(0321)의 문턱: 들어서도 문이 안 잠기고, 물러서면 적이 문을 넘어 쫓아온다.
    DenOpen,
    /// 아레나 웨이브(예전 첫 시작). 손맛 시험장.
    Arena,
    Empty,
    /// 강타 넉백이 벽에 박히지 않는지·어질어질 별(1.0.x, 2026-12-10).
    WallDizzy,
    /// 부술 수 있는 것 다섯(0177·0275): 흙더미·뿌리혹·돌무더기·실뭉치·젖은 강돌이 플레이어 둘레에.
    Breakables,
    Chargers(u32),
    Shooters(u32),
    /// 지정 웨이브부터 자동 웨이브.
    FromWave(u32),
    /// 돌격형 1 + 원거리형 1, 자동 웨이브 없음.
    OneEach,
    /// 오프닝 컷씬만 보고 빈 방.
    CutsceneOnly,
    /// 아직 게임에 자리가 없는 이야기 일러스트 장면(모모·엔딩, docs/decisions/0039).
    StoryPreview,
    /// 마지막 쉼터(길 지도의 보스 칸이 "가장 깊은 곳", docs/decisions/0042).
    LastCamp,
    /// 실의 꿈(마을의 실 고리에서, docs/decisions/0055): 빈 방에서 보스 다시 싸우기. 개발 목록에는 없다.
    Dream,
    /// 큰 나무 아래 마을(모습은 기록에서, docs/decisions/0045).
    Village,
    /// 엔딩 뒤처럼 가장 깊은 곳에서 마을로 올라온다(0204). 앱이 마을로 바꿔 시작한다.
    Ascent,
    /// 개발(0478): 실의 꿈 한 줄(`dream::rows`의 줄 번호)을 바로 꾼다 — 월드는 `Scenario::Dream` 그대로.
    DreamRow(usize),
    /// 가장 깊은 곳에 바로 닿는다: 반쪽 엔딩 → 타이틀(기록은 남기지 않는다).
    Deepest,
    /// 가장 깊은 곳의 마지막 굵은 실(0263 D): 매듭 셋을 끊은 뒤부터(사장 2026-12-04 받아치기 확인).
    DeepFinal,
    /// 컷씬 없이 튜토리얼만.
    Tutorial,
    /// 발톱 4종을 가방에 넣고 웨이브 1부터. 가방에서 바꿔 끼며 비교.
    AllClaws,
    /// 손맛 실험실 연습장(0269): 피격 등급마다 때리는 것 하나씩.
    LabRange,
    /// 대화 검수 화면(0269 R34): 월드가 아니라 화면(`app/dialogue.rs`).
    DialogueCheck,
    /// 손맛 실험실 Lab(0269 R33): 월드가 아니라 화면(`app/lab.rs`).
    LabScreen,
    /// 환경 확인: 지정 환경에서 돌격형 1 + 원거리형 1.
    InBiome(Biome),
    /// 반딧불·산딸기 줍기 확인(docs/decisions/0016).
    Loot,
    /// 장신구·퀵 아이템·필살기 확인(docs/decisions/0017, 0018). 장신구는 앱이 가방에 넣는다.
    Gear,
    /// 적 다섯 종을 한 마리씩(생쥐는 떼). 도감·그림 확인(docs/decisions/0021).
    AllSpecies,
    /// 새 졸개 다섯(0146): 땃쥐·고슴도치·두꺼비·박쥐·포자버섯, 어두운 심층에서.
    NewMobs,
    /// 물길 굴 잡몹(0275 P4): 물줄기·웅덩이 아레나에 가재 둘·소금쟁이 둘·두꺼비 하나.
    WaterMobs,
    /// 도토로 싸우기(0195): 아레나 웨이브, 플레이어는 도토(도토리 들고).
    DotoArena,
    /// 도토로 새 졸개 다섯(0195): 박쥐·고슴도치(등딱지)·두꺼비 혀를 멀리서.
    DotoMobs,
    /// 모모로 싸우기(0208): 아레나 웨이브, 플레이어는 모모. 보통 런은 모모가 돌아온 기록이 있어야 고를 수 있다.
    MomoArena,
    /// 콩이로 싸우기(0372): 아레나 웨이브, 플레이어는 콩이(나무껍질 투구).
    KongiArena,
    /// 실타래 칸 굴(0147): 방 셋, 끝방에 엘리트. 지대가 장애물을 정한다(뿌리 = 가시 덤불, 심층 = 무너지는 천장).
    Tangle(Biome),
    /// 튜토리얼 보스: 필드 공터 앞에서, 문은 열려 있다(docs/decisions/0032).
    Boss,
    /// 첫 쉼터에서 씨앗 40개로(가게·길 지도, docs/decisions/0030, 0031).
    Camp,
    /// 둘째 쉼터(뿌리 동굴 지도, 0151).
    Camp2,
    /// 옆 굴 쉼터(0275): 셋째 길 끝에서 옆으로 난 넷째 길 앞. 길 지도의 끝은 가장 깊은 곳.
    SideCamp,
    /// 셋째 길 끝 출구의 "가장 깊은 곳 / 물길 굴"(0275): 엔딩을 본 기록처럼 열고 묻는 창부터.
    SideAsk,
    /// 첫 쉼터, 실뿌리 둘이 감긴 채 체력 1, 곁에 들쥐(0225): 런이 끝나는 쓰러짐 연출을 바로 본다.
    LastRootlet,
    /// 첫 길 끝 굴(모모가 지킨다)에 바로. 숫자 = 이미 이긴 수(0 → 첫 만남, 2 → 세 번째, docs/decisions/0046).
    Momo(u8),
    /// 둘째 길 끝 굴(도토가 지킨다)에 바로(docs/decisions/0052).
    Doto,
    /// 셋째 길 끝 굴(콩이가 지킨다)에 바로(docs/decisions/0054).
    Kongi,
    /// 굴토끼 옛 굴 끝의 토끼풀(0165).
    Clover,
    /// 길의 샘 칸(0159): 쉼방의 샘 곁에서 시작(체력은 깎인 채).
    Spring,
    /// 실의 기억(0273 A): 던전 시작방, 넷째 조각이 곁 바닥에 — 밟으면 장면.
    Memory,
    /// 이웃의 부탁 물건(0273 B): 던전 시작방, 모모의 꽃씨 주머니가 곁 바닥에 — 밟으면 알림.
    QuestItem,
    /// 출구 확인(0159): 적 없는 한 방짜리 굴 — 들어서면 바로 출구가 열린다.
    Exit(crate::equipment::Character),
    /// 보스 2단계 확인(0233): 빈 방에 보스 하나, 체력 반 — 깨자마자 2단계로 깨어난다.
    BossHalf(Kind),
    /// 무무(0275 P5)를 물길 굴 아레나에서: 처음부터 / 체력 반(2단계).
    MumuArena(bool),
    /// 넷째 길(옆 굴) 끝방의 무무(0275 P5): 만남 장면부터 이김·풀려남 장면까지 실제 길에서.
    Mumu,
    /// 넓은 방(0244): 길의 보통 굴에서 넓은 방 안에 바로(들어서면 두 칸의 적이 함께 깬다). 그 캐릭터로.
    Hall(crate::equipment::Character),
    /// 방 짜임(0257): 시작방 옆 싸움방을 물결(0)·매복(1)·버티기(2)로, 문 곁 표지가 보이는 자리에서.
    Rooms(u8),
    /// 2장 T2 높낮이(`docs/chapter-2/plan.md` M1-1): 단 셋·비탈 둘·턱 셋의 들판, 단마다 들쥐.
    Ch2Heights,
    /// T2 높낮이 지도를 다른 벼랑 그림으로(시안 견주기).
    Ch2HeightsLook(crate::terrain::Cliff),
    /// 2장 들판 지도(`wild::REGIONS`의 햇볕 언덕 어귀)에 들어간다. 글자가 있으면 그 표시 자리에서(P1 줄: `'1'` 풀밭 가, `'2'` 바람 고리 가).
    Ch2Wild(Option<char>),
    /// 2장 P3: 햇볕 언덕 한 장(`wild::HILL_FULL`, 96×48칸)에 들어간다. 글자가 있으면 그 표시 자리에서.
    Ch2Full(Option<char>),
    /// 2장 P4: 황새 두두의 싸움터(참이면 반 아래 — 둥지가 기운 뒤부터).
    Ch2Stork(bool),
    /// 2장 T3: 모모가 동행으로 곁에서 싸운다, 자는 들쥐 넷(참이면 맞잡은 손 칸이 가득 찬 채).
    Ch2Together(bool),
    /// 2장 M5: 둑 밑에 동행 콩이(0378) — 맞잡은 손 칸이 가득 찬 채, 동쪽으로 자는 것 넷이 한 줄로.
    Ch2KongiTogether,
    /// 2장 M6: 둑 밑에 동행 수수(0408, 시험대) — 맞잡은 손 칸이 가득 찬 채, 동쪽으로 자는 것 넷(하나는 줄 밖).
    Ch2SusuTogether,
    /// 쪼개 치기(0421) 시험대.
    Ch2DotoTogether,
    /// 배운 손(0471) 시험대: 동행 없이 손 칸이 가득 찬 채, 단단한 들쥐 여섯.
    Ch2Hands,
    /// 2장 M5: 다루네 마당(0373) — 다루가 반 아래로 깎인 채 깨어 있고, 플레이어는 마당 남쪽 어귀에.
    Ch2DaruHalf,
    /// 2장 M5: 다루가 막 꼬리를 내린 채(0374) — 첫 틱에 `beaver`가 끝나 W-7(물문)이 튼다.
    Ch2DaruGate,
    /// 2장 M5: 물문이 난 둑(0374) — 물이 빠진 서쪽 못가, 돌기둥 앞에.
    Ch2Pillar,
    /// 2장 T1·P5: 길머리의 바깥에서 든 자리(`2`) — 오른쪽으로 한 걸음이면 걷는 지도. 지도의 모습은 줄의 `prep`이 꾸민 기록.
    Ch2Trailhead,
    /// 2장 M3: 초록 가장자리의 길머리 쪽 어귀(`1`) — 개미 굴 터·비탈·언덕 마루(0335).
    Ch2Verge,
    /// 2장 M5: 물가 숲 마른 개울(`wild::WATERWOOD`). 글자가 있으면 그 표시 자리에서.
    Ch2Water(Option<char>),
    /// 2장 M5-2: 물가 숲 ③ 둑 밑(`wild::DAM`) · ② 나루와 못(`wild::FERRY`). 글자가 있으면 그 표시 자리에서.
    Ch2Dam(Option<char>),
    Ch2Ferry(Option<char>),
    /// 2장 M5-4: 떠내려가는 배(`wild::DRIFT`, 나루의 밤 둘째 토막 — 0365).
    Ch2Drift,
    /// 2장 M5-4: 섬의 구멍 셋 가운데 둘은 막혔고 마지막 하나는 한 번만 치면 막힌다 — 날이 샌 섬의 배(0496 붙임) 확인.
    Ch2IsleDawn,
    /// 2장 M6: 수관 마을의 층 지도(`wild::LAYERS`의 지역 번호)와 설 표시 자리(0384).
    Ch2Canopy(usize, Option<char>),
    /// `Ch2Canopy`와 같되 잡몹 없이(길·그림만 볼 줄 — 다시 걷기 0465: 가지 층의 하늘소가 새 다리 곁에서 허공으로 밀어낸다).
    Ch2Quiet(usize, Option<char>),
    /// 2장 M8: 바람 고개 서쪽 섬에서, 조청 할배의 체력을 이만큼으로(0437 — 단계 확인).
    Ch2Warden(i32),
}

/// 개발 목록의 묶음(0269: 53줄 한 목록이 중구난방이라 탭으로 가른다). 화면 위 탭 순서 = 이 순서.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    /// 개발 도구(대화 검수·Lab 등 — 월드가 아니라 화면인 것 포함).
    Tools,
    Story,
    Places,
    Rooms,
    Bosses,
    Combat,
    Items,
    /// 2장 시험 줄(`docs/chapter-2/plan.md` M1 — 사장 판정 전의 시험, 2장 본편이 아니다).
    Ch2,
}

impl Cat {
    pub const ALL: [Cat; 8] = [
        Cat::Tools,
        Cat::Story,
        Cat::Places,
        Cat::Rooms,
        Cat::Bosses,
        Cat::Combat,
        Cat::Items,
        Cat::Ch2,
    ];

    /// 탭 이름(개발 화면이라 번역하지 않는다, 0013).
    pub fn name(self) -> &'static str {
        match self {
            Cat::Tools => "도구",
            Cat::Story => "이야기",
            Cat::Places => "장소",
            Cat::Rooms => "방·환경",
            Cat::Bosses => "보스",
            Cat::Combat => "전투·적",
            Cat::Items => "아이템",
            Cat::Ch2 => "2장 시험",
        }
    }

    /// 이 묶음의 줄(목록 번호).
    pub fn entries(self) -> Vec<usize> {
        LIST.iter()
            .enumerate()
            .filter(|(_, e)| e.cat == self)
            .map(|(i, _)| i)
            .collect()
    }
}

pub struct Entry {
    pub cat: Cat,
    pub name: &'static str,
    pub desc: &'static str,
    pub scenario: Scenario,
    /// 시작하기 전에 개발 판의 기록 사본을 이 줄에 맞게 꾸민다(0307): 확인할 상황을 기록으로 만들어 둔다.
    /// 슬롯에는 쓰지 않는다 — 개발 판은 sandbox고, 타이틀로 돌아오면 슬롯을 다시 읽는다(0269 B3).
    pub prep: Option<fn(&mut crate::profile::Profile)>,
}

pub const LIST: [Entry; 238] = [
    Entry {
        cat: Cat::Tools,
        name: "대화 검수",
        desc: "한마디 표·말 걸기·빈 자리 말을 미리 짠 기록(또는 지금 슬롯 복사본)·캐릭터마다 본다. 왜 나오고 왜 안 나오는지, 확인으로 실제 대화창(복사본에만 봄이 남는다).",
        scenario: Scenario::DialogueCheck,
        prep: None,
    },
    Entry {
        cat: Cat::Tools,
        name: "연구실: 손맛 실험",
        desc: "손맛 수치(흔들림·피격 등급·공격·이동·박자) 37개를 보고 바꾼다. 프리셋 칸 셋(진행 기록과 따로). 게임 중에는 일시정지 메뉴의 \"연구실\"로도 연다.",
        scenario: Scenario::LabScreen,
        prep: None,
    },
    Entry {
        cat: Cat::Tools,
        name: "연구실 연습장",
        desc: "피격 등급 비교(0269): 들쥐(보통·돌진은 센 공격), 두꺼비 혀(센 공격), 포자버섯(구름), 왼쪽 가시 덤불(바닥). 일시정지 연구실에서 값을 바꾸고 다시 맞아 본다.",
        scenario: Scenario::LabRange,
        prep: None,
    },
    Entry {
        cat: Cat::Tools,
        name: "확인: 강타·벽·어질어질",
        desc: "빈 방 위쪽 벽 곁에 들쥐 셋 — 처음엔 머리 위에 별이 돈다(오래 어질어질). 위로 모아 강타(공격을 쥐었다 떼기)해 벽으로 날려 본다. 확인: 들쥐가 벽에 박히거나 벽을 뚫지 않는지, 별이 작고 머리 위를 도는지.",
        scenario: Scenario::WallDizzy,
        prep: None,
    },
    Entry {
        cat: Cat::Tools,
        name: "빈 방",
        desc: "적 없음. 이동·굴파기 손맛만 본다.",
        scenario: Scenario::Empty,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "오프닝 컷씬",
        desc: "컷씬 재생 확인. 끝나면 빈 방.",
        scenario: Scenario::CutsceneOnly,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "튜토리얼",
        desc: "컷씬 없이 플레이 튜토리얼만(이동→3연타→굴파기→솟구침).",
        scenario: Scenario::Tutorial,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "이야기 일러스트",
        desc: "모모가 돌아옴 → 반쪽 엔딩 → 참 엔딩·에필로그. 기록에 반쪽·참 엔딩이 있으면 놓아준 뒤의 장면(다시 내려간 첫 줄·짧은 엔딩·이뤄진 약속, 0270).",
        scenario: Scenario::StoryPreview,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "가장 깊은 곳",
        desc: "런의 끝: 할매와 실매듭 셋(0162). 셋 다 끊으면 반쪽 엔딩을 보고 타이틀로. 세 번 감기면 쉼터로.",
        scenario: Scenario::Deepest,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "확인: 콩이로 가장 깊은 곳",
        desc: "콩이를 골라 둔 기록으로 가장 깊은 곳(0372). 들어설 때의 한마디, 매듭 셋을 끊으면 콩이의 끝 장면(그림 kongi_beyond, kend_1~4).",
        scenario: Scenario::Deepest,
        prep: Some(prep_check_kongi_deep),
    },
    Entry {
        cat: Cat::Story,
        name: "확인: 할매의 마지막 실",
        desc: "가장 깊은 곳, 매듭 셋을 다 끊은 뒤. 굵은 실 끝이 보이게 다가오고, 닿기 조금 전 끝이 번쩍 + '팅' — 할매 쪽을 보고 공격해 받아친다. 못 받아치면 감겼다가 다시.",
        scenario: Scenario::DeepFinal,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "마을로 올라오기",
        desc: "엔딩 뒤처럼 가장 깊은 곳(130m)에서 땅 위까지 올라와 뿌리 길 곁으로 튀어나온다(0204).",
        scenario: Scenario::Ascent,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "실의 기억",
        desc: "던전 시작방 곁 바닥에 실의 기억 넷째 조각. 밟으면 그림 + 내레이션(0273 A).",
        scenario: Scenario::Memory,
        prep: None,
    },
    Entry {
        cat: Cat::Story,
        name: "부탁 물건",
        desc: "던전 시작방 곁 바닥에 모모의 꽃씨 주머니(부탁 물건). 밟으면 누구에게 가져갈지 알림(0273 B).",
        scenario: Scenario::QuestItem,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "필드(모험)",
        desc: "컷씬·튜토리얼 없이 필드에서. 남쪽 굴 입구로 던전, 저장 지점(초록 버섯 고리).",
        scenario: Scenario::Field,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "쉼터",
        desc: "첫 쉼터, 씨앗 40. 포포 가게·보리·빈 자리, 아래 뿌리 길에서 길 지도.",
        scenario: Scenario::Camp,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "쉼터: 둘째",
        desc: "둘째 쉼터 지도(뿌리 동굴). 오른쪽 아래 바위 너머 숨은 자리에 반딧불·씨앗. 셋째는 \"마지막 쉼터\".",
        scenario: Scenario::Camp2,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "마지막 쉼터",
        desc: "마지막 길(길 지도의 끝이 가장 깊은 곳). 씨앗 40.",
        scenario: Scenario::LastCamp,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "쉼터: 옆 굴",
        desc: "옆 굴 쉼터(0275, 넷째 길 앞 — 낮고 긴 굴, 왼쪽 위 좁은 틈에 숨은 자리). 길 지도의 끝은 가장 깊은 곳. 씨앗 40.",
        scenario: Scenario::SideCamp,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "셋째 길 끝: 물길 굴 묻기",
        desc: "엔딩을 본 기록처럼 물길 굴을 열고, 셋째 길 주인을 이긴 뒤 출구의 묻는 창(0275)부터. 가장 깊은 곳 / 물길 굴.",
        scenario: Scenario::SideAsk,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "쉼터: 실뿌리 둘",
        desc: "실뿌리 둘이 감긴 채 체력 1, 곁에 들쥐(0225). 맞으면 셋째가 감기며 런이 끝나는 연출 → 확인으로 마을.",
        scenario: Scenario::LastRootlet,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "마을",
        desc: "큰 나무 아래 마을(지금 기록의 모습).",
        scenario: Scenario::Village,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 우물 반딧불",
        desc: "맡긴 반딧불 400, 돌 우물(왼쪽 아래) 위 불빛 여섯. 큰 나무에서 재주를 깨울 때마다 불빛이 넷 → 둘로 바로 준다(전에는 마을에 다시 들어와야 줄었다). 일시정지 → 발자국에서 반딧불 보상을 받으면 다시 는다.",
        scenario: Scenario::Village,
        prep: Some(prep_check_well),
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 사자마자 마을에",
        desc: "반딧불 450·씨앗 50. 포포에게서 꾸미기를 사고, 등불 탭에서 보리에게 건네고(곁에 등불, 반딧불 150), 텃밭에서 라벤더를 거둔다(화단에 핀다). 창을 닫자마자 마을이 그대로 바뀌어 있어야 한다.",
        scenario: Scenario::Village,
        prep: Some(prep_check_village),
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 콩이 고르기·이웃 말",
        desc: "이웃이 다 있고 참 엔딩까지 본 기록(0372·이웃의 늘 하는 말). 뿌리 길(위쪽)에서 네 칸 고르기 창과 아래 소개 상자. 모모·수수에게 말을 두세 번 걸어 지난 일을 지난 일로 말하는지(모모 가운데 줄·수수 셋째 줄).",
        scenario: Scenario::Village,
        prep: Some(prep_check_kongi_pick),
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 등불 이야기",
        desc: "반딧불 4000, 이웃 여섯이 다 있고 등불은 하나도 건네지 않았다. 포포의 마을 창 → 등불 탭에서 이웃마다 셋씩 차례로 건네며 열여덟 장면의 글을 본다(조건은 다 채워 둠).",
        scenario: Scenario::Village,
        prep: Some(prep_check_lamps),
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 들어 둔 부탁",
        desc: "모모의 부탁을 듣고 아직 못 찾았다. 일시정지 → 발자국: 받을 것 바로 다음 줄에 채운 네모로, 숫자 자리에 \"찾는 중\".",
        scenario: Scenario::Village,
        prep: Some(prep_check_quest_asked),
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 찾은 부탁",
        desc: "모모의 부탁 물건을 찾았고 아직 돌려주지 않았다. 일시정지 → 발자국: 설명 자리에 누구에게 가져갈지. 모모에게 말을 걸면 돌려준다.",
        scenario: Scenario::Village,
        prep: Some(prep_check_quest_found),
    },
    Entry {
        cat: Cat::Places,
        name: "던전 바로",
        desc: "새로 생성한 던전 시작방에서. 전투방은 들어서면 문이 닫힌다. 보스를 잡으면 출구.",
        scenario: Scenario::Dungeon,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 굴 지도",
        desc: "굴의 시작방 — 문 둘 너머까지는 이미 돌아본 것으로(0315). 오른쪽 위 작은 지도: 지금 방(밝은 테)·가 본 방·문 너머 윤곽·보상 색 점. 일시정지 → 지도, 설정 → 작은 지도로 끈다.",
        scenario: Scenario::DenMap,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 문 자리",
        desc: "문이 변 가운데가 아닌 굴(0317) — 시작방 위쪽은 넓게 튼 문, 옆문은 가운데에서 옮겨진 문. 방은 모두 비워 두었으니 걸어 다니며 문 자리·넓은 문 너머로 보이는 옆 방·문 앞 버섯과 바닥 표지를 본다.",
        scenario: Scenario::DenGates,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 통로 방",
        desc: "시작방 바로 옆이 통로 방인 굴(0318) — 싸움 없는 굽은 길, 굽이의 쉼 자리에 반딧불 하나, 길가에 부술 것. 통로를 지나면 싸움방이다. 작은 지도에서 통로는 칸이 아니라 띠로 보인다.",
        scenario: Scenario::DenPassage,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 굴 끝(길이 갈림)",
        desc: "길이 갈리는 굴의 끝방(0323) — 적은 치워 뒀고 구멍이 열려 있다. 구멍 곁에서 공격 버튼을 누르면 길 지도가 열리고 거기서 다음 굴을 고른다. 닫으면 구멍 곁에 그대로 서 있다.",
        scenario: Scenario::DenEnd(true),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 굴 끝(길이 하나)",
        desc: "다음 굴이 하나뿐인 굴의 끝방(0324) — 고를 것이 없어도 구멍에서 길 지도가 열린다: 남은 길을 보고 내려간다.",
        scenario: Scenario::DenEnd(false),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: ㄱ자 방",
        desc: "세 칸짜리 ㄱ자 넓은 방(0320)의 문턱에서 시작한다 — 한 걸음 들어서면 싸움이 걸린다. 모서리를 돌 때 카메라가 튀지 않고 따라오는지, 뒤 물결이 덧붙인 칸 쪽에서 솟는지, 작은 지도·지도 탭에 ㄱ자로 보이는지 본다.",
        scenario: Scenario::DenBig(3),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 큰 방",
        desc: "네 칸(2×2)짜리 큰 방(0320)의 문턱에서 시작한다 — 한 걸음 들어서면 싸움이 걸린다. 화면 네 장 넓이를 카메라가 따라다니고, 한가운데에 바위 기둥이 남는다. 뒤 물결은 처음엔 비어 있던 두 칸에서 솟는다.",
        scenario: Scenario::DenBig(4),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "확인: 열린 싸움",
        desc: "잠기지 않는 싸움방(0321)의 문턱에서 시작한다 — 한 걸음 들어서면 적이 깨어나지만 문은 안 잠긴다. 들어온 문으로 물러서면 적이 문을 넘어 쫓아온다(벽에 비비지 않고 문으로 돌아온다). 어디서든 다 쓰러뜨리면 그 방이 비워진다(작은 지도). 쫓기는 채로 다른 싸움방에 들어서면 문이 잠기고, 밖에 남은 적은 문 밖에서 기다린다.",
        scenario: Scenario::DenOpen,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "길의 샘",
        desc: "길의 샘 칸. 쉼방 가운데 샘에 발을 담그면 가득 회복(0159).",
        scenario: Scenario::Spring,
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "출구",
        desc: "적 없는 한 방 굴. 들어서면 내려가는 출구가 열린다(0159, 화면 밖이면 가장자리 표시).",
        scenario: Scenario::Exit(crate::equipment::Character::Mole),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "출구: 모모",
        desc: "출구 굴을 모모로 — 구멍에서 공격 → 모모의 파 내려가기 영상(0327). 런의 첫 내려가기라 윙크까지 본다.",
        scenario: Scenario::Exit(crate::equipment::Character::Momo),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "출구: 도토",
        desc: "출구 굴을 도토로 — 구멍에서 공격 → 도토의 파 내려가기 영상(0327). 런의 첫 내려가기라 윙크까지 본다.",
        scenario: Scenario::Exit(crate::equipment::Character::Doto),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "출구: 콩이",
        desc: "출구 굴을 콩이로 — 구멍에서 공격 → 콩이의 파 내려가기 영상(0372). 런의 첫 내려가기라 윙크까지 본다.",
        scenario: Scenario::Exit(crate::equipment::Character::Kongi),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "실타래 굴: 뿌리",
        desc: "방 셋, 싸움방마다 가시뿌리 덤불. 끝방에 엘리트 + 졸개 둘, 이기면 장신구.",
        scenario: Scenario::Tangle(Biome::Roots),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "실타래 굴: 심층",
        desc: "방 셋, 싸움하는 동안 천장에서 돌이 떨어진다. 끝방에 엘리트 + 졸개 둘.",
        scenario: Scenario::Tangle(Biome::Deep),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "실타래 굴: 흰 실",
        desc: "흰 실 굴 3방 + 흰 실 그물(걸으면 느림, 발톱으로 끊김).",
        scenario: Scenario::Tangle(Biome::Silk),
        prep: None,
    },
    Entry {
        cat: Cat::Places,
        name: "실타래 굴: 물길",
        desc: "물길 굴 3방 + 물살(0275: 흐르는 칸이 걷는 것을 민다 — 적도).",
        scenario: Scenario::Tangle(Biome::Water),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "넓은 방",
        desc: "둘째 길의 보통 굴, 화면 두 칸짜리 넓은 방 안(0244). 카메라가 방 안을 따라가고 두 칸의 적이 함께 깬다. 방마다 지형(기둥·골짜기·돌밭).",
        scenario: Scenario::Hall(crate::equipment::Character::Mole),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "넓은 방: 모모",
        desc: "넓은 방(0244)을 모모로.",
        scenario: Scenario::Hall(crate::equipment::Character::Momo),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "넓은 방: 도토",
        desc: "넓은 방(0244)을 도토로.",
        scenario: Scenario::Hall(crate::equipment::Character::Doto),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "방 짜임: 물결",
        desc: "시작방 옆 방이 물결(0257): 하나 남으면 다음 무리가 땅에서 솟는다. 문 곁에 씨앗 표지(붉은 테).",
        scenario: Scenario::Rooms(0),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "방 짜임: 매복",
        desc: "시작방 옆 방이 매복(0257): 가운데에 오면 둘레에서 떨어진다. 문 곁에 상자 표지.",
        scenario: Scenario::Rooms(1),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "방 짜임: 버티기",
        desc: "시작방 옆 방이 버티기(0257): 15초 동안 솟고, 다 되면 무너져 묻힌다. 문 곁에 반딧불 표지.",
        scenario: Scenario::Rooms(2),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "환경: 꽃 핀 입구",
        desc: "밝고 꽃이 많은 첫 환경. 돌격형 1 + 원거리형 1.",
        scenario: Scenario::InBiome(Biome::Meadow),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "환경: 뿌리 지대",
        desc: "꽃이 줄고 뿌리가 드러난다. 가장자리가 어두워진다.",
        scenario: Scenario::InBiome(Biome::Roots),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "환경: 어두운 심층",
        desc: "빛은 나일 주변뿐. 이끼와 빛나는 버섯.",
        scenario: Scenario::InBiome(Biome::Deep),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "환경: 흰 실 굴",
        desc: "굴토끼 옛 굴의 지대(0165). 보랏빛 흙에 흰 실 얼룩, 보풀.",
        scenario: Scenario::InBiome(Biome::Silk),
        prep: None,
    },
    Entry {
        cat: Cat::Rooms,
        name: "환경: 물길 굴",
        desc: "옆 굴의 지대(0275). 젖은 청회색 돌, 청록 이끼, 물안개·물방울. 실제 굴처럼 굽는 격자 아레나 — 위 벽 틈에서 솟아 구불구불 내려가는 물줄기, 웅덩이 둘. 가재·소금쟁이·두꺼비.",
        scenario: Scenario::InBiome(Biome::Water),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "튜토리얼 보스",
        desc: "필드 남쪽 공터 앞. 들어서면 문이 닫히고 들쥐 대장이 깬다. 이기면 굴 입구 → 쉼터.",
        scenario: Scenario::Boss,
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "모모 첫 만남",
        desc: "첫 길 끝 굴에서 시작. 끝방의 모모: 높이 뛰기·뒷발 차기. 이기면 달아나는 장면.",
        scenario: Scenario::Momo(0),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "모모 세 번째",
        desc: "굴로 숨기·이어 뛰기까지. 이기면 모모가 돌아오는 장면(기록은 남기지 않는다).",
        scenario: Scenario::Momo(2),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "도토",
        desc: "둘째 길 끝 굴. 끝방의 도토: 도토리 부채꼴·높이 뛰기·도토리 묻기. 이기면 기억해 내는 장면(기록은 남기지 않는다).",
        scenario: Scenario::Doto,
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "콩이",
        desc: "셋째 길 끝 굴. 끝방의 콩이: 굴러 튕기기·웅크려 버티기(발톱은 튕김, 솟구치기·드릴은 뚫음). 이기면 바위 발톱.",
        scenario: Scenario::Kongi,
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "토끼풀",
        desc: "굴토끼 옛 굴(흰 실 굴). 끝방의 토끼풀: 발 구르기(충격파·실 그물)·두 번 차기·내려앉기, 반 아래면 품기(실 한 가닥). 고치는 못 때린다.",
        scenario: Scenario::Clover,
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "넷째 길 끝: 무무",
        desc: "옆 굴(물길 굴) 끝방의 무무(0275 P5): 만남 장면 → 싸움 → 실이 풀리고 무무는 물길에 남는다(마을 샘이 다시 솟는다). 그림은 임시.",
        scenario: Scenario::Mumu,
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "보스 2단계: 대장",
        desc: "빈 방에 들쥐 대장, 체력 반(0233). 깨자마자 2단계 — 붉은 발밑 고리, 빨라진 예고·걸음, 덜 멈칫.",
        scenario: Scenario::BossHalf(Kind::Chief),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "보스 2단계: 모모",
        desc: "첫 만남 모모, 체력 반(0233). 2단계면 첫 만남에도 굴로 숨고 뛰기를 두 번 잇는다.",
        scenario: Scenario::BossHalf(Kind::Momo),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "무무(물길 아레나)",
        desc: "넷째 길의 주인 무무를 물줄기 아레나에서(0275 P5). 물줄기(점선 — 되받아침)·미끄러져 돌진(띠)·꼬리 물결(원판 — 피함). 땅속이면 못 찾는다. 그림은 나노바나나 `mumu.png`(56칸).",
        scenario: Scenario::MumuArena(false),
        prep: None,
    },
    Entry {
        cat: Cat::Bosses,
        name: "보스 2단계: 무무",
        desc: "무무 체력 반 — 물줄기 세 갈래·돌진 두 번·물결 두 겹(0275 P5).",
        scenario: Scenario::MumuArena(true),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "아레나 웨이브",
        desc: "예전 첫 시작: 방 하나에서 웨이브 1부터(손맛 시험장).",
        scenario: Scenario::Arena,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "웨이브 3부터",
        desc: "4마리(종류는 무작위)부터 자동 웨이브.",
        scenario: Scenario::FromWave(3),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "적 다섯 종",
        desc: "들쥐·생쥐 떼·시궁쥐·다람쥐·청설모. 도감 탭에 차례로 적힌다.",
        scenario: Scenario::AllSpecies,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "새 졸개 다섯",
        desc: "땃쥐(두 번 물기)·고슴도치(가시 공)·두꺼비(혀)·박쥐(솟구치기 안 닿음)·포자버섯(구름). 심층에서.",
        scenario: Scenario::NewMobs,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "물길 굴 잡몹",
        desc: "가재 둘(집게 띠 — 받아침, 맞으면 뒤로 튀고 벽에 박히면 어질어질)·소금쟁이 둘(물 위에서 빠름, 물결 고리 — 피함)·두꺼비 하나. 물줄기·웅덩이 아레나(0275 P4).",
        scenario: Scenario::WaterMobs,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "들쥐 1마리",
        desc: "예고→돌진→멈춤 타이밍 확인.",
        scenario: Scenario::Chargers(1),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "다람쥐 1마리",
        desc: "거리 유지·투사체. 솟구침으로 투사체 지우기.",
        scenario: Scenario::Shooters(1),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "들쥐 3마리",
        desc: "판정 2: 위치 선정을 생각하게 되는가.",
        scenario: Scenario::Chargers(3),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "확인: 받아치기 도움",
        desc: "들쥐 다섯(0375). 둘러싸였을 때 등 뒤·옆에서 돌진해 오는 쥐에 맞춰 공격을 누르면 그쪽으로 돌아 받아친다. 곧 닿는 돌진이 없으면 겨눈 쪽 그대로.",
        scenario: Scenario::Chargers(5),
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "1+1",
        desc: "들쥐 1 + 다람쥐 1. 다음 웨이브 없음.",
        scenario: Scenario::OneEach,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "모모: 아레나",
        desc: "모모로 웨이브(0056). 뒷발 차기 콤보·깡충 회피·이어 뛰기(게이지 가득). 기록과 상관없이 바로.",
        scenario: Scenario::MomoArena,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "도토: 아레나",
        desc: "도토로 웨이브(0195). 던지기 3타·강타(큰 도토리)·뒤로 뛰기·묻기(게이지 가득). 받아치기는 던지는 순간.",
        scenario: Scenario::DotoArena,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "콩이: 아레나",
        desc: "콩이로 웨이브(0372). 박치기 3타(셋째는 등딱지를 연다)·웅크리기(누르면 짧게, 쥐면 길게 — 닿는 공격이 튕긴다, 쥔 채 방향이면 공으로 빠르게 굴러 간다)·굴러 박기(게이지 가득, 벽에 튕겨 다시 친다).",
        scenario: Scenario::KongiArena,
        prep: None,
    },
    Entry {
        cat: Cat::Combat,
        name: "도토: 새 졸개",
        desc: "도토로 새 졸개 다섯(어두운 심층). 박쥐도 도토리는 닿는다. 고슴도치 가시는 큰 도토리·묻은 도토리로.",
        scenario: Scenario::DotoMobs,
        prep: None,
    },
    Entry {
        cat: Cat::Items,
        name: "무기 비교",
        desc: "고른 캐릭터의 무기가 다 가방에(Naïl 발톱 여덟, 모모·도토·콩이 아홉씩, 0246·0266·0358·0452·0458·0463), 빈 방에 허수아비 셋. 메뉴 → 가방에서 확인으로 바꿔 낀다. 물가 숲 굴의 무기(0452, 가방 끝에서 셋째): Naïl 가재 집게는 셋째 타·강타에 허수아비가 몸 앞으로 끌려오고, 모모 갈대 각반은 한 발 물러선 자리에서도 닿는다. 수관 굴의 무기(0458, 가방 끝에서 둘째): Naïl 말벌 침 발톱은 허수아비 뒤(오른쪽)로 돌아가 치면 숫자가 두 배(앞에서는 그대로), 모모 휘는 가지 각반은 차는 순간 허수아비에게서 뒤로 튕겨 물러난다(마무리·강타는 더 멀리). 정원 돌담 굴의 무기(0463, 가방 맨 끝): Naïl 사마귀 낫 발톱은 맞힌 허수아비에게 0.2초 뒤 초록 둘째 날이 한 번 더(숫자 1), 모모 끈끈이 덧신은 마무리·강타 자리에 끈끈한 자국이 4초 남는다(그 위의 적만 느려진다 — 플레이어는 그대로).",
        scenario: Scenario::AllClaws,
        prep: None,
    },
    Entry {
        cat: Cat::Items,
        name: "무기 비교: 도토",
        desc: "'무기 비교'를 도토로(고른 캐릭터와 상관없이). 언덕의 도꼬마리(0358, 가방 끝 쪽)를 끼고 허수아비를 맞히면 머리 양옆에 가시 씨가 붙는다 — 붙은 적은 2.5초 동안 느리게 움직인다(허수아비는 원래 안 움직인다). 맨 끝의 단풍 씨앗(수관, 0458)은 허수아비에 닿지 않게 위나 아래로 던지면 날아간 끝에서 빙글빙글 떠 2초쯤 머문다 — 그 자리로 허수아비 쪽을 지나가게 던지면(또는 떠 있는 동안 아주 천천히 흘러) 닿는 순간 맞는다. 정원의 진흙 덩이(0463, 맨 끝)는 포물선으로 날아 앞 허수아비 머리 위를 넘고 날아간 끝에서 철퍽 터진다(셋째는 더 넓게·더 세게) — 허수아비를 줄로 세우면 뒤의 것만 맞는다.",
        scenario: Scenario::AllClaws,
        prep: Some(prep_pick_doto),
    },
    Entry {
        cat: Cat::Items,
        name: "무기 비교: 콩이",
        desc: "'무기 비교'를 콩이로(고른 캐릭터와 상관없이, 0452). 가방 끝의 풀뿌리 투구(언덕)는 허수아비를 거의 밀지 않고 오래 세우고(마무리는 거의 한 박자), 말조개 투구(물가 숲)는 첫 박치기부터 맞은 허수아비가 미끄러져 옆 허수아비를 친다(볼링 — 허수아비 셋이 나란하면 잘 보인다). 맨 끝의 하늘소 뿔 투구(수관, 0458)는 마무리·강타에 맞은 허수아비가 콩이 등 뒤(왼쪽)로 넘어간다. 맨 끝의 도토리 깍정이 투구(정원, 0463)는 마무리·강타가 맞으면 둘레에 '뎅' 고리가 퍼져 그 타에 안 맞은 곁의 허수아비를 바깥으로 밀고 잠깐 세운다(피해는 없다). 도토로 보는 물수제비 돌·단풍 씨앗은 '무기 비교: 도토'.",
        scenario: Scenario::AllClaws,
        prep: Some(prep_pick_kongi),
    },
    Entry {
        cat: Cat::Items,
        name: "떨어지는 것 확인",
        desc: "체력 2/5. 반딧불 12마리와 산딸기 2개가 튀어나온다. 왼쪽엔 산딸기·지렁이·씨앗·뿌리 심장·장신구가 놓여 있다(주울 수 있다 표시). 위쪽 두 줄엔 무기 서른다섯(번호 순서 — 1장 열아홉 + 2장 지역 무기 열여섯: 언덕 넷·물가 숲 넷·수관 넷·정원 넷, 0463), 그 아래 두 줄엔 장신구 스물일곱(끝 셋이 콩이 것).",
        scenario: Scenario::Loot,
        prep: None,
    },
    Entry {
        cat: Cat::Items,
        name: "장신구·필살기 확인",
        desc: "장신구 5개가 가방에, 산딸기 3·지렁이 2, 분노 가득, 뿌리 심장 하나. 들쥐 2마리. L/B 드릴, I/Y 먹기, Q·E/LB·RB 넘기기.",
        scenario: Scenario::Gear,
        prep: None,
    },
    Entry {
        cat: Cat::Items,
        name: "부술 수 있는 것 다섯",
        desc: "흙더미·뿌리혹·돌무더기·실뭉치·젖은 강돌(물길 굴, 0275). 쳐서 깨면 운에 따라 씨앗·산딸기·반딧불·지렁이(0177).",
        scenario: Scenario::Breakables,
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "1장 참 엔딩 뒤부터",
        desc: "이웃이 다 돌아오고 참 엔딩을 본 마을(프롤로그 P-1~P-3은 본 기록 — 장면은 \"M3 프롤로그: 뿌리 문\"). 큰 나무 바로 오른쪽 뒤 벽(콩이 곁)에 뿌리 문이 트여 있다 — 걸어 들어가면 길머리, 오른쪽 끝 → 들판 지도(T1)에서 초록 가장자리로 → 개미 굴 터를 다 잡으면 언덕으로 가는 길이 그어지고, 마루에서 언덕이 보인다 → 오른쪽 끝 → 지도로 언덕까지. 거꾸로도 걸어서 마을로 돌아온다.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_after_ending),
    },
    Entry {
        cat: Cat::Ch2,
        name: "2장 들어가기: 햇볕 언덕 어귀",
        desc: "2장의 첫 지도에 포포와 함께 선다(만드는 대로 여기에 쌓인다). 지금: 어귀 → 키 큰 풀밭 → 맴도는 바람 고리, 위로 꽃 둔덕(비탈로 오르고 턱에서 풀밭으로 뛰어내린다). 들쥐는 풍뎅이의 대역 — 자고 있고 가까이 가야 깬다.",
        scenario: Scenario::Ch2Wild(None),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P1 큰 풀·보이는 적·포포",
        desc: "풀밭 가에서 시작. 풀 안에서는 몸 아래가 가려지고 걷기가 조금 느리다. 풀에 숨어 가면 자는 들쥐가 절반 거리에서야 깬다. 치면 둘레 풀이 3초 눕는다. 포포는 밟은 자리를 따라오고, 싸움이 나면 웅크린다.",
        scenario: Scenario::Ch2Wild(Some('1')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P1 맴도는 바람",
        desc: "바람 고리 가에서 시작. 고리는 돌면서 바깥으로 민다(6초마다 2초 잦아든다). 꽃가루가 흐르는 쪽이 미는 쪽 — 가라앉으면 곧 잦아든다. 그 틈에 안쪽 잔잔한 자리(산딸기)까지 들어가 본다.",
        scenario: Scenario::Ch2Wild(Some('2')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P2 지키기: 갇힌 무리",
        desc: "오른쪽 아래 들판의 갇힌 무리(초록 벌레 넷 = 버팀 4)에 네 칸 안으로 다가가면 싸움이 시작된다. 개미는 나 말고 무리로 걸어가 앞발로 파헤친다(무리 위 원판이 차면 한 마리 털림). 파헤치는 개미를 한 대 치면 끊기고 그 개미는 나를 노린다. 들쥐는 풍뎅이의 대역. 45초 버티거나 물결 셋을 다 잡으면 지켜 낸다(씨앗). 다 털려도 싸움만 끝난다.",
        scenario: Scenario::Ch2Wild(Some('3')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P3 햇볕 언덕 한 장",
        desc: "스케치대로 키운 96×48칸 지도 한 장(어귀 → 큰 풀밭 → 바람 고리, 위로 꽃 둔덕·동쪽 둔덕·북동 마루). 굽기가 견디는지, 카메라가 넓은 들판을 따라가는지, 길을 잃지 않는지 본다. 고리 안쪽에 산딸기, 동쪽 둔덕 둥지 어귀에 갇힌 무리.",
        scenario: Scenario::Ch2Full(None),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P4 황새 두두",
        desc: "24×14 싸움터(가운데 외나무와 둥지, 둘레에 큰 풀 무더기 넷, 가장자리 가시덤불). 수는 넷을 돈다: 부리 찌르기(띠 — 받아치면 부리가 박혀 2초 빈틈) → 날개 쓸기(가까이면 원판, 물러난다) → 날갯바람(날개를 들면 옅은 바람 줄 — 선 풀이나 누운 가지 뒤면 안 밀린다, 밀려 덤불에 닿으면 1, 끝에 찌르기) → 가지 떨구기(X 원 셋, 떨어진 가지는 6초 바람막이). 체력이 다하면 쓰러지지 않고 주저앉고 바람 고리가 그친다. 그림은 두두 시트(박힘·쓸기·바람·가지 칸, 0338).",
        scenario: Scenario::Ch2Stork(false),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "P4 황새 두두: 반 아래",
        desc: "체력 반에서 시작(둥지가 기운 뒤). 날갯바람이 5초로 길고, 바람마다 내게 가장 가까운 풀 무더기가 하나씩 아주 눕는다. 대신 넷째 수마다 황새가 둥지 곁으로 가지를 붙잡으러 간다 — 4초 빈틈. 바람막이가 다 눕기 전에 끝낼 수 있나.",
        scenario: Scenario::Ch2Stork(true),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T2 높낮이",
        desc: "단 셋(들판·둔덕·마루). 비탈로 오르고, 턱(밝은 테) 쪽으로 0.3초 밀면 뛰어내린다 — 밀면서 공격하면 내리꽂기. 다른 단의 적과는 서로 안 맞는다. 둔덕 턱 곁에서 쳐서 날린 들쥐는 떨어져 어질어질.",
        scenario: Scenario::Ch2Heights,
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T2 높낮이: 벼랑 팩 원색",
        desc: "같은 지도, 벼랑을 Sunnyside 팩의 색 그대로(밝은 주황 흙·붉은 입술). 위 줄(무늬는 팩·색은 이 들판)과 견준다.",
        scenario: Scenario::Ch2HeightsLook(crate::terrain::Cliff::SunnyRaw),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T2 높낮이: 벼랑 팩 무늬",
        desc: "같은 지도, 벼랑을 0344의 Sunnyside 팩 무늬(곧은 띠)로 — 2026-12-10부터 들판은 코드 그림 벼랑(0380). 견주기용.",
        scenario: Scenario::Ch2HeightsLook(crate::terrain::Cliff::Sunny),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T3 동행·함께 치기",
        desc: "햇볕 언덕 아래 빈터. 모모가 곁에서 걷고, 내가 맞힌 적을 이어 찬다(드물게, 작게). 박자 맞춘 타·받아치기로 오른쪽 위 SP 판 아래의 복숭아빛 칸(맞잡은 손)이 찬다. 가득 차면 모모 머리 위에 맞잡은 두 손 — 모모 곁에서 특기 버튼이면 차올려 받기(둘레의 적을 띄워 모모가 한 줄로 차 날린다). 곁이 아니면 평소 필살기.",
        scenario: Scenario::Ch2Together(false),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T3 동행: 손 칸 가득",
        desc: "같은 자리, 맞잡은 손 칸이 가득 찬 채로 — 들쥐에게 다가가 모모 곁에서 특기 버튼(차올려 받기).",
        scenario: Scenario::Ch2Together(true),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "T1 걷는 지도: 처음 걷기",
        desc: "길머리 오른쪽 끝에서 시작 — 오른쪽으로 걸으면 들판 지도가 열린다(종이 위를 Naïl과 포포가 걷는다). 그려진 데만 걷는다: 마을·길머리·초록 가장자리, 그리고 흐린 윤곽의 햇볕 언덕까지. 위쪽 가장자리의 물음표 쪽지는 물가 숲의 소문. 언덕에 닿아 확인 → 언덕 서쪽 어귀. 북동 마루 끝(전망 자리)에 서면 물가 숲이 지도에 흐리게 보인다 — 서쪽 끝으로 나와 지도에서 본다. 뒤로 = 지도 닫기.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_atlas_first),
    },
    Entry {
        cat: Cat::Ch2,
        name: "P5 자라는 지도: 언덕을 푼 뒤",
        desc: "같은 자리, 햇볕 언덕을 다 푼 기록(황새·표지 사건 끝). 지도에서 언덕에 색이 들고 작은 별, 언덕에서 물가 숲으로 길이 그어졌다. 개울을 따라 풀린 둥지의 가지가 떠내려간다 — 따라가면 물가 숲(아직 들어갈 수 없다). 위쪽 가장자리에 수관 마을의 소문 쪽지. (길머리에는 귀환을 맞는 보리·모모·라미가 서 있다 — 0351.)",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_atlas_grown),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M3 초록 가장자리",
        desc: "길머리에서 이어지는 옛길의 왼쪽 어귀에서 시작(프롤로그 P-1~P-3은 본 기록). 곧 위 모닥불이 첫 야영 자리. 가운데 개미 굴 터에 다가가면 개미 다섯이 한꺼번에 깬다 — 다 잡으면 씨앗, 지도에 가장자리가 '감'이 되고 언덕으로 가는 길이 그어진다. 오른쪽 비탈로 마루에 올라 끝 곁에 서면 햇볕 언덕이 지도에 보인다. 양 끝은 걷는 지도.",
        scenario: Scenario::Ch2Verge,
        prep: Some(prep_c2_after_ending),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M3 프롤로그: 뿌리 문",
        desc: "참 엔딩 다음 날 아침의 마을(뿌리 문은 아직). 들어서면 프롤로그 P-1~P-3이 돈다 — 큰 나무 앞 새싹의 꽃씨, 나일의 머리에 떨어진 낯선 씨앗, 보리의 원정대, 포포의 등짐, 콩이가 뿌리를 밀어 문이 열린다. 끝나면 문으로 걸어 나가 그대로 이어 간다(개미 굴 터 → P-4 가방, 마루 → P-5).",
        scenario: Scenario::Village,
        prep: Some(prep_c2_prologue),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 사라진 발자국",
        desc: "햇볕 언덕 서쪽 어귀(프롤로그를 다 지난 기록). 바로 오른쪽 위에 서 있는 다람쥐 라미에게 말을 걸면 H-1(원정대 이야기, 사건 tracks 시작). 언덕에 흩어진 낯선 씨앗 셋(작은 갈색 알 — 이따금 흰 반짝)에 다가가 '읽기'면 포포가 곁에 가서 손을 적시고 쪼그려 만진 뒤 한마디(H-2) — 셋째 씨앗 뒤엔 '셋 다 딴 데서 왔네'. 바람 고리 가의 발자국 고리를 읽으면 고리가 휘감기고 '발자국이 바람에 지워졌다'. 그 뒤 고리 서쪽에 모모가 서 있다 — 말을 걸면 H-3, 모모가 동쪽으로 달려가고 tracks 끝. 포포는 아직 안 읽은 자리 쪽으로 앞서 걷는다.",
        scenario: Scenario::Ch2Full(Some('1')),
        prep: Some(prep_c2_hill_arrive),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 사라진 발자국: 고리 가",
        desc: "같은 언덕, 바람 고리 남쪽 가에서(라미는 만난 기록 — tracks 하는 중). 바로 위의 발자국 고리를 '읽기' → H-2의 끝(바람이 휘감아 발자국이 지워진다). 그러면 왼쪽 아래에 모모가 나타난다 — 말을 걸면 H-3: 카메라가 고리 한가운데로 갔다 오고, 모모가 동쪽으로 달려간다.",
        scenario: Scenario::Ch2Full(Some('2')),
        prep: Some(prep_c2_hill_tracking),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 갇힌 무리",
        desc: "같은 언덕, 바람 고리 남서쪽 가에서(H-3까지 본 기록 — tracks 끝). 고리 안 한가운데의 잔잔한 자리에 갇힌 무리(초록 벌레 넷 — 임시 그림)와 모모가 있다. 바람이 잦아드는 틈에 고리를 건너 모모에게 말을 걸면 H-4 처음(작은 들쥐 · 개미 떼 · '왼쪽은 내가 볼게') → 모모가 곁에서 같이 걷고 지키기가 시작된다. 둘째 물결에 모모가 '아래에서 띄워 봐, 내가 찰게' — 손 칸이 가득 찬다, 모모 곁에서 특기 버튼 = 차올려 받기 → 포포 '한 번 더 해 봐!'. 물결이 끝나면 작은 들쥐가 고개 위의 나뭇단 이야기(털렸으면 모모가 한 줄 먼저). 그 뒤로도 모모가 따라 걷는다.",
        scenario: Scenario::Ch2Full(Some('2')),
        prep: Some(prep_c2_hill_herd),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 황새",
        desc: "같은 언덕, 북동 외나무 마루의 서쪽 끝에서(둥지 어귀의 일까지 본 기록 — herd 끝, 모모가 동행). 오른쪽으로 걸어 가시덤불이 두른 싸움터의 서쪽 입구로 들어서면 H-5(딱딱딱 · 배고프대/화났대/길 잃었대요 · 이름 카드 '황새'), 라미가 마루 서쪽 끝에 와 있다. 장면이 끝나면 황새가 깨어 싸움(날갯바람은 큰 풀 무더기 뒤에서, 받아친 부리는 박힌다, 반 아래면 둥지로 가지를 붙잡으러 간다). 싸움터 밖으로 멀리 나가면 황새는 둥지로 돌아간다(깎인 체력은 그대로). 체력이 다하면 주저앉고 바람 고리가 그친다 → H-6(둥지를 푸는 그림 · '두두라고 부를래요').",
        scenario: Scenario::Ch2Full(Some('K')),
        prep: Some(prep_c2_hill_stork),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 황새: 풀린 뒤",
        desc: "같은 자리, 황새 일을 끝낸 기록(stork 끝). 맴돌던 바람 고리가 없고, 외나무 둥지는 왼쪽 반만 남았다(뽑힌 가지가 밑동에). 황새는 외나무 곁 둥지 앞에서 가지를 다시 끼운다(싸우지 않는다) — 곁에서 확인하면 딱딱(포포가 옮긴다: 고맙대 / 둥지를 다시 짓는대 / 방해하지 말래 — 말 걸 때마다 차례로). 마루 높이로 풀 부스러기가 천천히 동쪽으로 흐른다(약한 바람 — 밀지 않는다). 둥지 어귀(4)에서는 풀려난 무리 여섯이 여러 쪽으로 걸어 나갔다 돌아온다. 모모는 이제 따라오지 않는다. 라미는 마루 서쪽 끝에 그대로 — 말을 걸면 둥지 뒤의 돌 이야기. 외나무 밑의 납작한 돌이 반짝인다(표지 — 개발 줄 M4 표지).",
        scenario: Scenario::Ch2Full(Some('K')),
        prep: Some(prep_c2_hill_calm),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 표지",
        desc: "황새 일까지 끝낸 기록, 외나무 밑의 돌 곁에서(H-7). 반짝이는 돌 곁에서 확인 → 포포가 손을 적셔 읽는다(선 셋이 물방울 하나로) → 카메라가 홈을 따라 마루 동쪽 끝으로 → 물소리 · 바람이 가지를 굴려 떨어뜨린다 → '우리 탓 아니지?'. 끝나면 돌에서 동쪽 끝까지 홈이 드러나고 물빛 점이 흘러간다. 기록: 표지 사건 끝(지도에 물가 숲이 보이고 언덕–물가 길). 라미는 마루를 떠나 길머리로 — 서쪽 끝으로 나가 지도에서 길머리로 가면 개발 줄 M4 원정대 귀환과 같은 자리.",
        scenario: Scenario::Ch2Full(Some('N')),
        prep: Some(prep_c2_hill_calm),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 원정대 귀환",
        desc: "표지까지 읽은 기록, 길머리 오른쪽 끝에서(H-8). 보리가 문 밖까지 나와 있고(오른쪽 위), 모모·라미도 와 있다. 셋 중 누구에게 말을 걸어도 '원정대 귀환!' → 라미가 판자에 종이를 붙여 언덕을 그린다. 끝나면 보리·모모는 마을로 가고, 위쪽에 라미의 판자(언덕·점선·빈칸의 물방울)가 서고 라미는 그 곁에 남는다 — 다시 말을 걸면 짧은 한마디 둘(차례로). 왼쪽 끝으로 마을에 들어가 보리·모모·토끼풀에게 말을 걸면 언덕 이야기 한마디씩(한 번).",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_hill_marked),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 라미의 샛길",
        desc: "원정대 귀환까지 본 기록, 길머리에서. 판자 곁의 라미에게 말을 걸면 샛길 부탁(라미 → 포포 '내가 그려 넣을게') — 다시 말을 걸면 막대 자리를 알려 준다. 언덕의 노란 끈 막대 셋(동쪽 둔덕 구석 · 서남쪽 끝 · 남쪽 풀숲 끝)은 개발 줄 M4 고르는 일에서 바로 볼 수 있다.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_hill_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 고르는 일",
        desc: "샛길 부탁 중(막대 하나는 이미 그림) · 낯선 씨앗 셋이 다 꽃 · 모모가 방울 이야기를 한 기록, 언덕 서쪽 어귀에서. 확인: ① 아래(남서쪽 끝)와 남쪽 풀숲 끝의 노란 끈 막대(반짝)에 닿으면 포포의 한마디 + '지도에 그려 넣었어' — 둘째면 '셋 다 그렸다'. ② 그 뒤 야영 자리(모닥불) 뒤쪽에 노란 끈 막대가 선다 — 곁에서 버튼(말풍선 '건너가기: …')이면 다른 야영 자리로 옮겨 간다(쉬어 본 자리만, 차례로). ③ 씨앗 자리 셋(어귀 아래 · 큰 풀밭 · 남쪽 가장자리)에 핀 꽃 — 확인으로 포포가 읽고, 셋째에 '언덕 꽃' 한마디 → 마을 수첩에 '언덕 꽃'. ④ 큰 풀밭 위쪽 가운데의 방울(반짝)을 밟으면 포포의 한마디 → 마을의 모모에게 말을 걸면 고맙다는 한마디 뒤 모모 자리 왼쪽 막대에 방울이 걸리고 수첩에 '모모의 방울'. ⑤ 위 단 꽃 둔덕의 호박벌을 이기면 씨앗 다섯 + '꽃 그늘이 조용해졌어' → 그 꽃 자리가 넷째 야영 자리(꽃 셋 + 그늘). 나들이에서 돌아올 때마다 읽은 씨앗이 한 단계(떡잎 → 봉오리 → 꽃).",
        scenario: Scenario::Ch2Full(Some('1')),
        prep: Some(prep_c2_hill_errands),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 풀뿌리 굴",
        desc: "원정대 귀환까지 본 기록, 언덕 위 단 동쪽(꽃 둔덕 끝)에서. 확인: ① 바로 오른쪽 위의 흙 둔덕 구멍(잔뿌리)에 가면 말풍선 '굴로' → 어두워졌다 뿌리 굴(포포·모모는 어귀에서 기다린다). ② 싸움방 여섯쯤 + 끝방 무리(엘리트), 시작방 구석의 구멍은 '나가기'(언제든 들판으로). ③ 끝방을 다 잡으면 열리는 구멍으로 나오면 어귀 아래 — 처음이면 포포 '끝까지 다녀왔구나!' + 이 캐릭터의 언덕 무기(Naïl 잔가지 발톱 — 획득 창, 0358, 모모·도토는 그 캐릭터로 처음 다녀오면). 새 무기 셋의 손맛은 개발 '무기 비교'(캐릭터를 고르고 가방에서 바꿔 낀다). ④ 굴에서 쓰러지면 어귀에서 깬다(굴은 다음에 새로 뻗는다).",
        scenario: Scenario::Ch2Full(Some('6')),
        prep: Some(prep_c2_hill_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 모모의 방울",
        desc: "언덕 큰 풀 속의 방울을 주워 온 기록, 마을에서. 모모(꽃밭 곁)에게 말을 걸면 '찾아 왔구나!' 한마디 → 모모 자리 왼쪽 막대에 방울이 걸려 흔들린다. 포포의 마을 창 → 수첩 탭에 '모모의 방울'과 '언덕 꽃'(씨앗 꽃 셋을 읽은 기록).",
        scenario: Scenario::Village,
        prep: Some(prep_c2_charm_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 잡몹: 풍뎅이",
        desc: "언덕 서쪽, 큰 풀밭 가에서. 풀밭 안에 풍뎅이 둘이 잔다(초록 등껍질). 앞에서 친 발톱은 튕긴다(옆·뒤로 돌아 치거나 강타·솟구치기). 돌진(띠)을 받아치거나 벽에 박게 하면 뒤집혀 2초 버둥댄다 — 그동안 배는 두 배로 아프다.",
        scenario: Scenario::Ch2Full(Some('9')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 잡몹: 작은 거미",
        desc: "큰 풀밭 아래 가장자리에서. 바로 위 풀 사이에 작은 거미 둘이 숨어 있고, 곁에 흰 줄이 셋씩 걸려 있다. 곁을 지나가도 안 깬다 — 줄을 밟으면 느려지고 거미가 깨어 원판 예고 뒤 뛰어 덮친다. 발톱으로 줄을 끊을 수 있다.",
        scenario: Scenario::Ch2Full(Some('7')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "M4 잡몹: 호박벌",
        desc: "꽃 둔덕(위 단) 서쪽에서. 동쪽 꽃 자리 둘레를 호박벌(정예, 체력 12)이 돈다. 다가가면 돌진(띠 — 받아칠 수 있다)과 꽃가루 구름(원판 — 아프지 않다)을 번갈아 한다. 돌진이 끝나면 늘 꽃줄기에 1.5초 박힌다 = 칠 때. 꽃가루 안에서는 서로 안 보인다(벌이 흐려지고, 내가 들어가면 벌이 나를 놓친다).",
        scenario: Scenario::Ch2Full(Some('8')),
        prep: None,
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 마른 개울",
        desc: "물가 숲 서쪽 어귀(언덕을 다 푼 기록). 수달 마을의 집 다섯과 모닥불, 가운데를 위에서 아래로 지나는 마른 개울 바닥(옅은 잿빛 자갈) — 군데군데 남은 웅덩이만 물빛. 개울 가에 미루(대역)와 바닥에 얹힌 나룻배. 왼쪽 끝은 걷는 지도. 확인: 개울 바닥이 길(갈색)과 갈려 읽히는지, 웅덩이가 바닥 안에 놓였는지.",
        scenario: Scenario::Ch2Water(Some('1')),
        prep: Some(prep_c2_atlas_grown),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 아랫마을",
        desc: "수달 마을 가운데 집 앞에서(언덕을 다 푼 기록). 위로 수달네 집(밀짚 지붕 오두막 그림). 확인: 집이 숲 나무와 갈려 읽히는지, 집 몸(3×2칸)에 부딪히고 문 칸 앞은 걸을 수 있는지.",
        scenario: Scenario::Ch2Water(Some('2')),
        prep: Some(prep_c2_atlas_grown),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 나루 기슭",
        desc: "마른 개울 서쪽 기슭에서(언덕을 다 푼 기록). 곁에 나루지기 미루와 자갈에 얹힌 나룻배, 아래 나룻가에 낚싯대를 드리운 모모. 미루에게 말을 걸면 W-1(이름 카드 · 바위 밑 물소리 · 카메라가 모모에게 갔다 온다) — 그 뒤 읽을 것 셋이 열린다. 확인: 배가 마른 바닥 곁에 놓여 읽히는지, W-1의 말 차례와 카메라.",
        scenario: Scenario::Ch2Water(Some('3')),
        prep: Some(prep_c2_atlas_grown),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 마른 개울 읽기",
        desc: "미루를 만난 뒤(`dry` 하는 중)의 남쪽 물고기 웅덩이 곁에서. 읽을 것 셋(북쪽 넘치는 웅덩이 · 여기 물고기 · 동쪽 바위 밑 소리)이 반짝이고, 웅덩이엔 같은 쪽으로 머리를 둔 물고기 셋. 셋을 다 읽으면 마지막 읽기 끝에 한마디 더 — `dry` 끝. 확인: 물고기가 마른 쪽(위)을 보는지, 바위 밑 소리에서 포포가 틀렸다 고치는 차례.",
        scenario: Scenario::Ch2Water(Some('6')),
        prep: Some(prep_c2_water_dry),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 둑 밑 걸린 가지",
        desc: "마른 개울을 다 읽은 뒤(`dry` 끝)의 둑 밑 어귀에서. 위로 둑 허리·둑 위(두 단의 벼랑)와 그 너머 깊은 못, 둑 위에 일하는 다루(비버). 개울을 거슬러 올라 물목 밑의 가지 더미(반짝)를 읽으면 W-3: 포포 \"우리 탓이네\" → 다루의 꼬리 철썩·이름 카드 → 물벽 → 어두워졌다가 나루에 떠밀려 닿고 한마디, `jam` 끝. 확인: 둑이 두 단으로 읽히는지, 다루가 둑 위에서 일하는지(갉기), 철썩·물벽의 흔들림과 물방울, 나루에 닿은 뒤 아랫마을 개울 아래의 통나무 더미가 없어졌는지.",
        scenario: Scenario::Ch2Dam(Some('1')),
        prep: Some(prep_c2_water_jam),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 나루와 못",
        desc: "떠밀려 닿은 뒤(`jam` 끝)의 나루 기슭에서. 서쪽 기슭에 모닥불(나루)·미루·선착 끝의 나룻배·못가에서 낚시하는 모모, 동쪽은 깊은 못(못 들어간다 — 얕은 가장자리만 걷는다)과 섬 둘. 위 개울을 오르면 아랫마을. 확인: 깊은 물과 얕은 가장자리가 갈려 읽히는지, 깊은 물에 막히는지, 미루·모모의 한마디.",
        scenario: Scenario::Ch2Ferry(Some('1')),
        prep: Some(prep_c2_water_washed),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 나루의 밤",
        desc: "떠밀려 닿은 뒤(`jam` 끝)의 나루 기슭에서. 위쪽 모닥불에서 쉬면 W-4: 미루 \"둑이라고? 그럼 헐어야지!\" → 밤이 내린다(2초에 걸쳐 어두워지고 빛 둘레만 보인다) → 물이 밑에서 스민다 → 카메라가 선착 끝 배 곁의 짐(자루 넷)을 비춘다. 짐 곁으로 가면 지키기: 가재가 자루를 털러 오고 소금쟁이가 막아선다(세 물결, 45초). 끝나면 W-4b — 밧줄이 풀리고, 짐은 배와 함께 떠난다(`ferry` 첫 토막). 확인: 밤이 어둡되 싸울 만큼 보이는지, 짐이 어디 있는지 장면이 알려 주는지, 털기가 읽히는지(자루가 하나씩 준다).",
        scenario: Scenario::Ch2Ferry(Some('P')),
        prep: Some(prep_c2_water_washed),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 나루의 짐 지키기",
        desc: "나루의 밤이 이미 내린 뒤(`ferry` 하는 중, 첫 토막 전)의 짐 곁에서 — 장면 없이 바로 지키기. 확인: 밤의 밝기, 가재·소금쟁이 물결, 끝난 뒤 W-4b와 짐이 사라지는지, 다시 들어와도(개발 줄을 다시) 밤인지.",
        scenario: Scenario::Ch2Ferry(Some('N')),
        prep: Some(prep_c2_water_night),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 떠내려가는 배",
        desc: "밧줄이 풀린 뒤(`ferry` 첫 토막을 넘김)의 나룻배 위에서 — 나루의 선착 끝 배에 오르면 오는 곳. 한 화면에 배(12×6칸)가 멎어 있고 위아래 강가·물이 흐른다(서쪽으로). 짐 곁이라 바로 지키기(버팀 5, 90초 — 무리를 다 잡아도 섬에 닿아야 끝): 가재·소금쟁이가 배 가장자리로 뛰어오르고, 7초 뒤부터 6.5초마다 흐르는 쪽(동) 뱃전에서 띠가 차고 통나무가 굴러온다 — 비키거나, 동쪽을 보고 닿기 직전에 치면 쪼개진다. 통나무는 줄에 선 적도 친다. 끝나면 \"배가 섬 기슭에 얹힌다\" → 나루 지도 섬의 서쪽 기슭(`3`)으로. 안내 탭 끝 「떠내려오는 통나무」. 확인: 흐르는 둘레에 눈이 어지럽지 않은지, 통나무 예고가 읽히는지, 쪼개기가 손에 붙는지, 90초가 길지 않은지.",
        scenario: Scenario::Ch2Drift,
        prep: Some(prep_c2_water_drift),
    },
    Entry {
        cat: Cat::Ch2,
        name: "확인: 밧줄이 풀린 뒤의 선착",
        desc: "밧줄이 풀린 뒤(`ferry` 첫 토막을 넘김) 나루 기슭(`4`)에서 — 밤(0498). 밧줄 장면(W-4b) 도중에 닫고 이어 했거나 떠내려가는 배에서 쓰러져 나루에서 깬 자리다. 선착 끝에 나룻배가 그대로 있고, 곁에서 버튼 「배에 오르기」 → 떠내려가는 배로. 확인: 버튼이 뜨는 자리에 배 그림이 있는지(전엔 빈 물에 버튼만 떴다).",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_water_drift),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 섬의 솟는 구멍",
        desc: "떠내려가는 배가 섬에 닿은 뒤(`ferry` 둘째 토막을 넘김) 나루 지도 섬의 서쪽 기슭(`3`)에서 — 밤. 들어서면 구멍 셋이 열리고 포포가 가리킨다(처음 한 번). 열린 구멍마다 3초 뒤부터 7초마다 가재·소금쟁이가 솟고(한꺼번에 넷까지), 4.8초마다 둘레가 차오르다(원판 + X) 물기둥이 선다(피해 1·밀림). 구멍을 치면 흙이 메워진다 — 평타 셋, 강타·솟구침은 둘 몫. 셋 다 막으면 솟은 것은 흩어지고 날이 샌다 → 미루가 섬 기슭의 배에 걸터앉아 둑 얘기 → 배로 나루의 선착에. 안내 탭 끝 「솟는 구멍」. 확인: 구멍이 \"쳐야 할 것\"으로 읽히는지, 물기둥 예고가 피할 만한지, 막는 손맛, 날이 새는 장면.",
        scenario: Scenario::Ch2Ferry(Some('3')),
        prep: Some(prep_c2_water_isle),
    },
    Entry {
        cat: Cat::Ch2,
        name: "확인: 날이 샌 섬의 배",
        desc: "섬의 구멍을 본 기록(`ferry` 셋째 토막)으로 섬에서 — 구멍 둘은 이미 막혔고, 바로 아래 마지막 구멍은 한 번만 치면 막힌다(2분 동안은 물것도 물기둥도 없다). 치면 날이 새고 미루가 서쪽 기슭의 배(0496 붙임 — 뱃머리만 풀밭 끝에 걸치고 몸은 물 위)에 걸터앉아 둑 얘기 → 장면 끝에 배로 나루의 선착에. 치기 전에 서쪽 기슭을 먼저 본다(밤의 배). 확인: 얹힌 배가 풀밭(내려선 자리·포포)을 덮지 않는지, 날이 샌 뒤 미루가 배에 앉아 보이는지, 장면 끝에 선착으로 건너가는지.",
        scenario: Scenario::Ch2IsleDawn,
        prep: Some(prep_c2_water_isle_seen),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 나룻배 몰기",
        desc: "나루의 밤이 끝난 뒤(`ferry` 끝) 나루 기슭(`4`)에서 — 낮. 선착 끝에 나룻배가 매여 있다(말뚝). 곁에서 버튼 「배에 오르기」 → 걷기 입력이 배를 몬다(걷기의 0.8배, 손을 떼면 조금 미끄러진다), 포포는 뱃머리에. 못 위쪽 물살은 동쪽, 가운데 물살은 서쪽으로 배를 민다. 남동쪽은 갈대밭 미로 — 한가운데 모래톱에 말뚝(댈 곳). 섬 서쪽·동쪽 기슭에도 말뚝. 말뚝 곁에서 「배에서 내리기」. 타고 있는 동안은 적이 닿지 않는다. 안내 탭 끝 「나룻배」. 확인: 몰기가 손에 붙는지(미끄러짐·빠르기), 물살이 읽히는지, 갈대에 걸리는 게 답답하지 않은지, 말뚝이 멀리서 보이는지.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_water_pond),
    },
    Entry {
        cat: Cat::Ch2,
        name: "확인: 셋이 탄 나룻배",
        desc: "둑 위에 오른 기록(`weir` 끝 — 콩이가 동행)으로 나루 기슭(`4`)에서(0494). 선착 끝 긴 나룻배(0496)에 오르면 Naïl이 가운데에 앉고(앉은 그림), 포포는 뱃머리에 앉고, 콩이는 고물에 탄다(앉은 그림이 없어 선 칸을 조금 내려 그린다). 확인: 셋 다 배 안에 앉아 보이는지(발이 배 밑·배 밖 물 위로 나오지 않는다), 왼쪽·오른쪽으로 돌 때 자리가 튀지 않는지, 멎어 일렁일 때도 같은지.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_water_climbed),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 숨은 못의 물고기 떼",
        desc: "나루의 밤이 끝난 기록(`ferry` 끝)으로 나루 기슭(`4`)에서. 선착 끝 나룻배의 남동쪽 트인 물에 물고기 떼(은빛 물고기 일곱이 맴돌고 잔물결 고리)가 있다. 배에 올라 오른쪽 아래로 저어 곁에 가면 포포 \"저기, 물고기 떼야…\"·\"배로 따라가 볼까?\" — 그 뒤 떼는 배가 가까울 때만 다음 자리로 헤엄쳐(배의 3/4 빠르기) 남동쪽 갈대밭 미로의 서쪽 어귀 → 동쪽 물길 → 남쪽으로 꺾어 모래톱 둘레의 숨은 못에서 맴돈다. 거기서 떼 곁에 가면 숨은 못 장면(물길 굴의 무무를 풀어 준 기록이라 포포의 한마디 \"무무가 지키는 물이랑 같은 냄새야.\"가 하나 더) → 마을 수첩 \"숨은 못\". 확인: 떼가 깊은 물 위에서 보이는지, 기다리고 이끄는 게 읽히는지(너무 빠르거나 느리지 않은지), 미로 길잡이가 되는지.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_fish),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 바위 밑 굴",
        desc: "물가 숲을 다 푼 기록(기둥까지)으로 마른 개울 동쪽 기슭에서 — 바로 위 바위 무더기 밑의 흙 둔덕 구멍에 가면 말풍선 '굴로' → 어두워졌다 물길 굴(1장 옆 굴의 지대 — 물줄기·웅덩이·가재·소금쟁이, 언덕 굴보다 한 단 깊게). 확인: ① 포포·동행은 어귀에서 기다린다. ② 싸움방 여섯쯤 + 끝방 무리(엘리트), 시작방 구석 구멍은 '나가기'. ③ 끝방을 다 잡고 나오면 어귀 아래 — 처음이면 포포 '바위 밑 굴 끝까지 다녀왔구나! 털이 홀딱 젖었어…' + 이 캐릭터의 물가 숲 무기(Naïl 가재 집게 — 획득 창, 0452, 모모 갈대 각반·도토 물수제비 돌·콩이 말조개 투구는 그 캐릭터로 처음 다녀오면). ④ 굴에서 쓰러지면 어귀에서 깬다. ⑤ 언덕의 풀뿌리 굴 기록과 따로 센다.",
        scenario: Scenario::Ch2Water(Some('5')),
        prep: Some(prep_c2_water_pillar),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 숨은 길: 언덕 굴 물구멍",
        desc: "물가 숲을 다 푼 기록(숨은 길 `hill-water.burrow`는 아직 못 찾음, 0453)으로 언덕 꽃 둔덕 끝의 풀뿌리 굴 어귀 곁에서. 확인: ① 굴로 들어가 끝방 무리를 다 잡으면 나가는 구멍과 떨어진 바닥에 물구멍(젖은 돌 테·빨려 드는 물결)이 하나 더 열린다 — 말풍선 '물구멍으로'. ② 들어가면 어두워졌다 물가 숲 마른 개울 북쪽 웅덩이 서쪽 기슭(물이 솟아 넘치는 구멍 곁)으로 나온다 — 처음 완주면 포포의 굴 한마디·언덕 무기가 먼저, 그다음 포포 '여기로 나오는구나! … 지도에 점선으로 그려 둘게'. ③ 걷는 지도(모닥불 곁 지도 돌)에 언덕 ↔ 물가 숲 점선. ④ 끝방 구멍으로 나오면 전처럼 언덕 어귀로. 물가 숲에 닿기 전 기록이면 물구멍이 열리지 않는다(시험이 본다).",
        scenario: Scenario::Ch2Full(Some('6')),
        prep: Some(prep_c2_water_pillar),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 콩이가 온다",
        desc: "나루의 밤이 끝난 기록(`ferry` 끝)으로 나루 기슭(`4`)에서 — 아침. 모닥불 곁에 콩이가 와 있다. 말을 걸면 W-5: 콩이 \"찾았다. 둘 다 젖었네.\" … \"물은 싫어. 미끄러워.\" → 포포 \"돌아서 와. 둑 위에서 만나.\" — `weir` 시작, 콩이는 사라진다(둘러 간다). 나룻배로 동쪽 기슭의 말뚝에 내려 오른쪽 끝(둑길)으로 나가면 둑 허리 서쪽 끝. 안내 탭 끝 「물목」이 열린다. 확인: 콩이 말투(\"뛰지 마\"·물이 싫은 것), 동쪽 기슭에서 둑길이 보이는지.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_water_pond),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 둑 허리 물목",
        desc: "콩이를 만난 기록(`weir` 하는 중)으로 둑 허리 서쪽 끝(`5`)에서. 허리를 가로막은 찬 물 묶음 셋(깊은 물빛, 막는다)과 그 서쪽 곁 윗벽 아래의 나무 빗장(물목) 셋, 묶음마다 같은 빛깔 말뚝(주황·노랑·흰 — 물속에 하나, 물목 곁에 하나). 물목을 치면 빗장이 떨리고 물결이 0.5초 인 뒤 1.5초에 걸쳐 물이 빠진다(자갈 바닥이 드러나면 걷는다). 빠진 묶음의 물목을 다시 치면 물결 뒤 곧바로 막히며 차오른다 — 그 위에 서 있으면 가장 가까운 마른 칸으로 밀려난다. 셋을 지나 동쪽 끝에 콩이가 몸을 말고 앉아 있다 — 말을 걸면 W-5b \"밟지 마!\" \"…밟아도 돼.\" → 둑 위로(`weir` 끝). 둑 위 동쪽 끝은 턱 — 허리로 뛰어내리고, 허리 동쪽 끝에서 둑 밑으로. 서쪽 끝 `<`는 나루 동쪽 기슭. 확인: 물목이 \"칠 것\"으로 읽히는지, 어느 물목이 어느 묶음인지 말뚝 빛깔로 읽히는지, 물결(예고)이 보이는지, 2초가 답답하지 않은지, 밀려나는 게 어색하지 않은지, 콩이 디딤돌.",
        scenario: Scenario::Ch2Dam(Some('5')),
        prep: Some(prep_c2_water_weir),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 콩이 디딤돌",
        desc: "콩이를 만난 기록(`weir` 하는 중)으로 둑 허리 동쪽 끝, 말린 콩이 곁(`g`)에서. 말을 걸면 W-5b \"밟지 마!\" \"…밟아도 돼.\" → 흙이 튀며 둑 위로(`weir` 끝 — 둑 위 동쪽 턱으로 허리에, 허리 동쪽 턱으로 둑 밑에 뛰어내린다). 다시 말을 걸면 한 줄만. 확인: 말린 콩이가 디딤돌로 읽히는지, 오르는 순간이 갑작스럽지 않은지, 내려오는 턱이 보이는지.",
        scenario: Scenario::Ch2Dam(Some('g')),
        prep: Some(prep_c2_water_weir),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 콩이와 함께 치기",
        desc: "콩이를 디딤돌로 둑 위에 오른 기록(`weir` 끝)으로 둑 밑(`P`)에서 — 콩이가 동행이다. 맞잡은 손 칸이 가득 찬 채, 동쪽으로 자는 들쥐·가재 넷이 한 줄로(하나는 줄 밖 아래). 콩이 곁에서 필살기 버튼 → 콩이가 Naïl 앞에 뛰어들어 몸을 말고(굴러 갈 길이 점선으로), 0.2초 뒤 Naïl이 쳐서 보는 쪽으로 굴러 간다 — 길 위의 적을 하나씩 밀어 벽에 박고 벽에서 멎어 몸을 편다(그동안 방향을 바꾸면 길도 바뀐다). 혼자서는 내가 친 적에게 달려가 박치기(이어 치기). 위로 올라가 둑 허리 동쪽 끝(디딤돌 자리) 곁에 가면 콩이가 먼저 가서 몸을 말고 앉는다 — 말을 걸면 둑 위로. 안내 탭 「함께 치기」. 확인: 굴려 보내기가 손에 붙는지(누르고 겨누는 0.2초), 점선 길이 읽히는지, 박치기가 모모의 차기와 다르게 보이는지, 디딤돌로 가 앉는 게 자연스러운지.",
        scenario: Scenario::Ch2KongiTogether,
        prep: Some(prep_c2_water_climbed),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 수수와 함께 치기(시험대)",
        desc: "줄 당기기(0408)만 보는 시험대 — 땅은 둑 밑(`P`)을 빌렸다. 수수가 동행이고 맞잡은 손 칸이 가득 찬 채, 동쪽으로 자는 들쥐·하늘소·들쥐가 한 줄, 아래에 하나 더(줄 밖). 수수 곁에서 특기: 수수가 보는 쪽으로 갈고리 줄을 던지고(늘어져 날아간다), 걸리면 팽팽해지며 줄 위의 셋이 Naïl 쪽으로 끌려와 2초 뒤집혀 버둥댄다. 줄 밖의 하나는 그대로. 확인: 갈고리 줄이 읽히는지, 뒤집힌 적이 보이는지, 모모(띄워 차기)·콩이(굴려 보내기)와 다른 맛인지.",
        scenario: Scenario::Ch2SusuTogether,
        prep: Some(prep_c2_canopy_knot3),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 다루네 마당",
        desc: "둑 위에 오른 기록(`weir` 끝)으로 둑 위 동쪽(`j`)에서. 북쪽, 물 위로 불룩한 둑마루 끝에 통나무 집(문틈의 작은 눈 셋)과 통나무 더미 넷, 갉으며 숨 쉬는 다루. 마당(갈색 젖은 바닥)에 들어서면 W-6: \"또 왔어.\" … 콩이 \"얘 말 안 듣네. 나일, 조심해. 통나무는 굴러.\" — `beaver` 시작, 장면이 끝나면 다루가 깬다. 싸움: 줄이 맞으면 통나무를 민다(띠 — 앞에서 받아치면 되굴러가 다루를 친다, 3 + 1.5초 멈칫), 가까우면 돌진(띠)·나무를 갉는다(원판 셋 + X — 피한다, 쓰러진 나무는 벽으로 남는다, 셋까지), 꼬리 내려치기(물결 고리 둘). 반 아래면 물이 차올라 마당이 섬 셋으로 갈린다 — 통나무가 물 위로 굴러가 멎으면 지나온 물 칸이 다리. 꼬리를 내리면(주저앉으면) `beaver` 끝. 떠나면(마당 밖으로) 다루는 집 앞으로 돌아가 다시 갉는다(깎인 체력 그대로, 물·나무·다리는 걷힌다). 확인: 통나무 받아치기가 \"되돌려 보내기\"로 읽히는지, 물이 찰 때 밀려나는 게 어색하지 않은지, 다리가 길로 읽히는지, 나무 원판이 띠와 구별되는지, 싸움 길이.",
        scenario: Scenario::Ch2Dam(Some('j')),
        prep: Some(prep_c2_water_climbed),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 다루 2단계",
        desc: "다루와 싸우는 기록(`beaver` 하는 중)으로 마당 남쪽 어귀(`j` 곁)에서 — 다루의 체력이 반 아래로 깎인 채 깨어 있다. 들어서면 곧 물이 차오른다(물결 0.5초 → 1.5초): 마당이 섬 셋(가운데 집 앞·서·동)으로 갈리고, 물 위에 있던 몸은 가까운 마른 칸으로, 다루는 집 앞 섬으로 헤엄쳐 간다. 확인: 섬 사이를 통나무 다리로 건너는 흐름이 읽히는지, 꼬리 물결이 물 위에서도 보이는지.",
        scenario: Scenario::Ch2DaruHalf,
        prep: Some(prep_c2_water_beaver),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 물문",
        desc: "다루와 싸우는 기록(`beaver` 하는 중)으로, 다루가 막 꼬리를 내린 마당에서 — 첫 틱에 `beaver`가 끝나고 W-7: 새끼 셋이 다루 뒤에 붙는다 → \"헐지 않을게요.\" → 포포 \"문을 내자.\" → 다들 콩이를 본다 → 물문 그림 → 카메라가 둑 밑 개울 머리로, 물문이 열려 물이 쏟아진다 → 미루와 다루 \"번갈아.\" → 나루의 모모 \"왔다!\". 장면이 끝나면 서쪽 못가의 물이 빠진다(물결 0.5초 → 1.5초). 확인: 물문의 자리(개울 머리)가 읽히는지, 빠진 못가로 걸어 들어갈 수 있는지, 건너뛰어도 물문이 나 있는지.",
        scenario: Scenario::Ch2DaruGate,
        prep: Some(prep_c2_water_beaver),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 못 바닥의 기둥",
        desc: "다루가 풀린 기록(`beaver` 끝)으로 물이 빠진 서쪽 못가에서 — 북쪽 바로 위에 진흙을 뒤집어쓴 돌기둥과 썩은 말뚝 셋, 둑 밑 개울 머리엔 열린 물문. 기둥 곁에서 버튼: 포포가 읽고 W-8 — \"여긴 병 필요 없네.\" → 진흙을 걷어 낸다 → \"선 셋, 물방울 하나.\" → \"이건 위를 보고 있어.\" → 카메라가 못 너머 북쪽으로 → 다루 \"잘 지었어.\" `pillar`가 끝나 걷는 지도에 수관 마을이 보이고 물가–수관 뱃길이 열린다(아직 들어갈 수는 없다 — \"나중에\"). 확인: 기둥이 읽을 것으로 보이는지, 새김의 \"위로 오르는 금\"이 보이는지, 걷는 지도에 새 자리.",
        scenario: Scenario::Ch2Pillar,
        prep: Some(prep_c2_water_beaten),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 풀린 개울",
        desc: "기둥까지 읽은 기록(`pillar` 끝)으로 아랫마을 개울 머리(둑 밑으로 오르는 길 곁)에서 — 마른 개울 바닥에 물이 흐른다(물살 빛이 아래로, 얕아서 걸어 건넌다). 개울을 따라 위로 가면 둑 밑: 물문에서 물이 쏟아지고 그 곁에 오늘의 물문지기(나들이마다 미루 ↔ 다루가 바꿔 선다 — 이 판은 미루), 개울 동쪽 기슭에 걷어 쌓은 가지 더미(둑 밑의 걸린 가지는 걷혔다), 말을 걸면 \"번갈아\"·\"길머리 선반에 조개\". 확인: 물이 흐르는 게 읽히는지(웅덩이와 다른지), 물문지기와 가지 더미가 보이는지.",
        scenario: Scenario::Ch2Water(Some('7')),
        prep: Some(prep_c2_water_pillar),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 수달 아이의 목걸이",
        desc: "기둥까지 읽은 기록(`pillar` 끝, 0448 고르는 일)으로 아랫마을 가운데 집 앞에서 — 왼쪽 위(왼쪽으로 일곱 칸, 위로 여덟 칸) 집 앞에 작은 수달이 걱정스러운 얼굴로 서 있다(받은 그림 0488). 말을 걸면 부탁: 못에 빠뜨린 조개 목걸이, 서쪽 끝 깊은 물 바로 앞 구석. 그 뒤 다시 말을 걸면 \"아직 거기 있을까?\". 확인: 아이가 미루와 다른 이로 읽히는지, 어디로 가야 하는지 말만으로 짐작되는지, 장면 글이 창에 들어가는지.",
        scenario: Scenario::Ch2Water(Some('2')),
        prep: Some(prep_c2_water_pillar),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 수달 아이의 목걸이(못가)",
        desc: "수달 아이의 부탁을 들은 기록(0448)으로 둑 위 동쪽 끝에서 — 서쪽으로 끝까지 가서 위로(빠진 못가의 북서 모퉁이, 깊은 물 바로 앞)에 조개 목걸이가 반짝인다. 닿으면 '찰칵' 소리와 포포 \"조개 목걸이. 마른 바닥에 그대로 있었어.\" 그 뒤 반짝임은 없다. 확인: 반짝임이 마른 바닥에서 보이는지, 목걸이 그림이 끈과 조개로 읽히는지.",
        scenario: Scenario::Ch2Dam(Some('j')),
        prep: Some(prep_c2_shell_asked),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 수달 아이의 목걸이(주운 뒤)",
        desc: "목걸이를 주운 기록(0448)으로 아랫마을 가운데 집 앞에서 — 왼쪽 위 집 앞의 수달 아이에게 말을 걸면 돌려준다: 포포 \"이거 맞지?\" → 아이가 조개 하나를 떼어 준다 \"길머리 선반에 둬. 미루가 둔 조개 옆에.\" 그 뒤 아이는 조개 목걸이를 들고 서 있고(받은 그림 0488), 한마디가 \"이제 깊은 데는 안 가. …얕은 데는 가.\"로. 길머리 선반 앞 땅에 조개 하나(「M8 맺음: 선반의 작은 것(E-2c)」에 물가 숲 줄). 확인: 장면 글이 창에 들어가는지.",
        scenario: Scenario::Ch2Water(Some('2')),
        prep: Some(prep_c2_shell_found),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 물가 숲: 돌아온 길머리",
        desc: "물가 숲을 다 푼 기록(`pillar` 끝 · 원정대 귀환은 봄)으로 길머리 바깥 길에서 — 라미의 판자 곁에 낮은 선반이 놓였고 그 위에 조개 하나(미루의 선물), 콩이와 보리가 나와 있다. 콩이·보리·라미 누구에게 말을 걸어도 W-9: 선반의 조개 → 라미 \"물길을 그렸어요 … 이 가지 더미는 뭐예요?\" → 포포 \"그건 안 그려도 돼.\" → \"우리가 흘려보낸 거야.\" → 라미가 가지를 그린다 → 콩이 \"둑은 멀쩡해.\" → 보리 \"원정이 길어지는구나.\" → 보리·콩이는 마을 쪽으로 걸어 나간다. 확인: 선반과 조개가 읽히는지, 장면 뒤 둘이 다시 서 있지 않은지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_water_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관 마을: 밑동",
        desc: "물가 숲을 다 푼 기록으로 수관 마을 밑동 서쪽 어귀에서(걷는 지도에서 수관 마을을 고르면 오는 자리) — 북쪽 가운데에 지도 위끝까지 솟은 큰 줄기와 그 밑의 둥근 문, 줄기 서쪽에 끊어져 떨어진 바구니와 줄 똬리, 서쪽 못가. 문 앞 동쪽 바닥에 잎 더미(가지 층에서 떨어지면 여기 내려앉는다). 동쪽으로 몇 걸음 가 떨어진 바구니가 보이면 C-1 「끊어진 줄」 — 바구니지기 하미(하늘다람쥐, 코드 대역 그림)가 내려와 말한다(`fall` 시작). 확인: 줄기가 '아주 큰 나무'로 읽히는지, 문으로 들어가면 검정 대신 나무 속을 오르는 단면이 흐르는지, C-1의 말이 길머리·포포의 마음과 이어져 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CANOPY_ROOT, Some('1')),
        prep: Some(prep_c2_water_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관 마을: 줄기 속",
        desc: "C-1을 본 기록(`fall` 하는 중), 줄기 속 옛 속길의 아래 끝에서 — 나무껍질 바닥의 굽은 길이 위로 이어지고 막힌 데 셋(덩굴 마개)은 쳐서 깨야 지나간다. 동쪽 곁방(둥근 방)으로 샛길. 위끝 길목으로 나가 가지 층에 서면 `fall`이 끝난다. 확인: 껍질 바닥이 흙·풀 바닥과 갈려 보이는지, 덩굴 마개가 '깨는 것'으로 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::TRUNK, Some('1')),
        prep: Some(prep_c2_canopy_fall),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관 마을: 가지 층",
        desc: "같은 기록, 가지 층(윗마을) 광장의 줄기 문 앞에서 — 둘레는 다 허공(아득한 아래 숲), 큰 가지 위에 집 다섯·모닥불, 가지 끝마다 넓은 자리, 그 사이 밧줄 다리 넷. 가지 끝에서 허공으로 걸어 나가면 0.6초 가라앉다가 잎 사이로 떨어지는 단면 → 밑동의 잎 더미에 폭 내려앉는다(다치지 않는다). 줄기 문으로 들어가면 아래로 내려가는 단면. 확인: 가지 끝(밝은 테)과 허공의 경계가 읽히는지, 다리가 건널 수 있는 길로 보이는지, 떨어지기가 놀랍지 않고 이해되는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_water_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 잡몹: 말벌·하늘소",
        desc: "가지 층 동쪽 가지 끝에서 — 바로 곁에 말벌 셋(하나가 깨면 무리가 함께 깬다). 말벌은 거리를 두고 맴돌다 한 마리씩 차례로(둘이 한꺼번에 덮치지 않는다) 곧게 찌른다(띠 예고 — 받아칠 수 있다). 비켜서 벽·줄기에 박히면 1.4초 침이 박혀 버둥댄다(칠 때). 남서쪽 아래 넓은 가지 끝에 하늘소 하나 — 느리게 돌아서고(빙 돌아 뒤로 가면 따라 못 돈다), 앞에서 밀치기에 맞으면 세 칸 밀려난다(가지 끝이면 허공으로 — 밑동 잎 더미로 떨어진다). 밀친 뒤 쉬는 동안 돌아서 등을 보이고, 등을 치면 두 배. 줄기 속의 송충이는 「M6 수관 마을: 줄기 속」 — 머리 위 실에 매달렸다가 밑을 지나면 내려와 덮친다. 확인: 말벌의 차례가 읽히는지, 박힌 말벌이 '지금 칠 때'로 보이는지, 하늘소 밀치기가 억울하지 않은지(예고 0.7초), 등이 약점으로 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('2')),
        prep: Some(prep_c2_canopy_fall),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 다투는 마을(C-2)",
        desc: "가지 층에 처음 선 기록(`fall` 끝), 줄기 문 앞에서 — 광장에 윗마을 사람 셋이 세 무리로(붉은 밤색 = 고치자 · 잿빛 = 끊자 · 누런 갈색 = 새 길, 코드 대역 그림), 서쪽 구석에 모모와 작은 아이, 줄기 곁에 하미. 1초쯤 서 있으면 C-2 「다투는 마을」: 세 쪽이 다투다 아이의 \"조개 받기로 했는데\"에 멈춘다 → 모모 \"이번에도 내가 먼저네\" → 줄기 껍질이 안에서부터 뚫리고(부스러기·쿵) 수수가 나온다 → \"나무는 파는 게 아니라더라\" → 쇠고리가 없다 → 카메라가 줄기 위로 올라가 큰 둥지에서 뭔가 번쩍(`quarrel` 끝). 확인: 세 쪽이 이름표·털빛으로 갈려 읽히는지, 수수가 뚫고 나오는 순간이 웃긴지, 둥지가 '저기 가야겠다'로 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_canopy_plaza),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 다투는 마을 뒤",
        desc: "C-2를 본 기록(`quarrel` 끝), 줄기 문 앞에서 — 수수가 줄기 곁 뚫은 자리에 서 있다. 말을 걸면: 세 쪽은 저마다 속말(고치자 \"고리만 있으면\" · 끊자 \"겁나서 한 말\" · 새 길 \"길은 많을수록\"), 아이는 조개, 모모·수수·하미는 차례로 두 마디. 줄기 위 둥지는 4초에 한 번 쇠고리가 번쩍. 확인: 다툼이 누구도 틀리지 않게 읽히는지, 다음(연결 자리 셋 · 까치)을 기다리게 되는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_canopy_quarreled),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 윗마을 아이의 부탁",
        desc: "C-2를 본 기록(`quarrel` 끝, 언덕·물가 숲은 다 풂), 광장 한가운데서 — 서쪽 구석 모모 곁의 작은 아이에게 말을 걸면(0454): \"아랫세상 거 하나만 보여 줘!\" → 포포 \"가방에 뭐가 있더라\" → 물음 \"뭐 보여 줄 거야?\" 답 셋(두두의 깃 · 다루의 이빨 조각 · 포포의 지도) — 고른 것마다 아이·포포가 한 마디씩 → \"그려 둘래!\" → 숯으로 그리기 시작. 장면이 끝나면 아이 오른쪽 위에 나무껍질 판이 서고 고른 것이 그려져 있다(코드 대역). 다시 말을 걸면 \"내 그림 봤어?\". 확인: 답 셋이 고르기 쉬운지, 고른 것과 판의 그림이 맞는지, 판이 광장에 어울리는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('P')),
        prep: Some(prep_c2_canopy_quarreled),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 아이의 그림(지도)",
        desc: "윗마을 아이에게 포포의 지도를 보여 준 기록(0454), 광장 한가운데서 — 아이 오른쪽 위 판에 풀밭·물·점선 길·붉은 X. 아이에게 말을 걸면 \"내 그림 봤어?\". 확인: 판 그림이 지도로 읽히는지, 지나다닐 때 판과 몸의 앞뒤가 맞는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('P')),
        prep: Some(prep_c2_canopy_kid_map),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 줄기 속 나이테 방",
        desc: "C-2를 본 기록(`quarrel` 끝), 줄기 속 옛 속길 아래 끝에서(0455) — 위로 조금 올라 동쪽 둥근 방에 들어서면 바닥의 나이테 결 둘레에서 포포가 말을 꺼낸다(\"나이테야!\" → \"벽에 뭐가 새겨져 있어. 셋이야\"). 벽의 먼지 자국 셋(테가 깜박인다) 앞에서 버튼 \"문지르기\" — 하나씩 드러나는 그림(도르래·맞돌·바구니)과 포포의 한마디. 셋째에서 \"옛 승강대는 돌 하나, 줄 하나로\" → \"수수한테 이 그림 얘기 해 줘야겠다\" → 수첩 한 쪽. 확인: 바닥 결이 나이테로 읽히는지, 먼지 자국이 문지를 데로 보이는지, 드러난 그림 셋이 무엇인지 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::TRUNK, Some('P')),
        prep: Some(prep_c2_canopy_quarreled),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 나무 속 굴",
        desc: "수관 마을을 다 푼 기록(새 승강대까지)으로 밑동의 큰 나무 동쪽 뿌리 틈 곁에서(0456) — 바로 위 뿌리 틈의 흙 둔덕 구멍에 가면 말풍선 '굴로' → 어두워졌다 나무 속 굴(새 지대 — 밝은 나뭇결 바닥·껍질빛 벽·톱밥 가루, 물가 숲 굴보다 한 단 깊게). 확인: ① 송충이·말벌·하늘소·청설모·다람쥐·박쥐가 무리로 나온다(말벌 셋 둥지 · 하늘소 앞장에 송충이 · 송충이 떼 · 나무 타는 것들 · 박쥐와 말벌). ② 말벌은 굴에서도 하나씩 번갈아 찌른다. ③ 부술 것은 덩굴 마개. ④ 끝방을 다 잡고 나오면 어귀 아래 — 처음이면 포포 '나무 속 굴 끝까지 다녀왔구나! 온몸이 톱밥투성이야…'. 수관의 무기는 다음 조각이라 아직 없다. ⑤ 언덕·물가 숲 굴 기록과 따로 센다. 볼 것: 바닥·벽이 '나무 속'으로 읽히는지, 어둠이 알맞은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CANOPY_ROOT, Some('6')),
        prep: Some(prep_c2_lift_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 언덕으로 건너뛰는 가지",
        desc: "C-2를 본 기록(`quarrel` 끝)으로 가지 층 북서쪽 넓은 가지 위에서(0460) — 서쪽으로 걸으면 가지가 지도 끝까지 두 칸 너비로 뻗고, 끝에 잎 덩어리가 달려 있다(흙길은 안 닿는다 — 숨은 길). 끝을 밟으면 화면이 넘어가 햇볕 언덕 북동 마루, 황새 가시 고리 동쪽 밖의 잎 더미 곁에 내린다(벽 위로 늘어진 수관 가지). 처음이면 포포 넷(\"여기, 햇볕 언덕이잖아!\" → … → \"지도에 점선으로 그려 둘게\") → 걷는 지도의 수관↔언덕 점선. 언덕에서 가지로 다시 오르는 길목은 없다. 확인: 가지 끝이 '더 갈 수 있는 데'로 읽히는지, 내린 자리의 잎 더미·늘어진 가지가 '위에서 떨어졌다'로 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('3')),
        prep: Some(prep_c2_canopy_quarreled),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 수관: 나이테 방(새 승강대 뒤, 둘 드러냄)",
        desc: "새 승강대(`lift`)까지 끝낸 기록에 포포가 말을 꺼냈고 새김 둘(도르래·맞돌)을 드러낸 채로, 줄기 속 아래 끝에서(0455) — 둥근 방 동쪽의 남은 새김(바구니)을 문지르면 마지막 말이 수수의 두 줄과 견주는 쪽(\"수수 승강대는 줄이 둘이지\")으로 나온다. 마을 수첩 \"옛 승강대 그림\"과 길머리 선반 앞의 나이테 조각도 이 기록 뒤에 보인다. 확인: 끝 말이 새 승강대를 본 사람에게 맞는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::TRUNK, Some('P')),
        prep: Some(prep_c2_canopy_rings_two),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 연결 자리(C-3)",
        desc: "C-2를 본 기록(`quarrel` 끝), 가지 층 서쪽 밧줄 다리 밑 — 도토 곁에서. 도토에게 말을 걸면 C-3 「연결 자리」: 도토가 \"나무 위는 내가 알아\" → 가지 틈에 포포의 컵을 묻는다 → 카메라가 북서 끝 가지를 비춘다. 다리를 건너 북쪽 끝 가지 말뚝에 가면 수수가 줄을 감기 시작하고 지키기(30초, 버팀 셋): 위 가지에서 송충이가 실을 타고 내려와 줄을 갉고, 말벌이 덮친다. 다 지키면(갉혔어도) 수수가 다음 자리(동쪽 끝 가지)를 일러 주고 먼저 간다. 도토에게 다시 말을 걸면 다음 자리. 확인: 말뚝 곁 수수와 감긴 줄 바퀴(= 버팀)가 읽히는지, 송충이가 줄 쪽으로 가는 게 보이는지, 허공 곁 싸움이 억울하지 않은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some(crate::lore::DOTO_MARK)),
        prep: Some(prep_c2_canopy_quarreled),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 연결 자리: 셋째",
        desc: "북·동 끝 가지를 묶은 기록(`knots` 둘째까지), 남쪽 아래 가지에서 — 바로 위 남쪽 끝 가지 말뚝 곁에 수수. 다가가면 수수 \"마지막이야\" → \"이제 나도 손이 남네… 내가 줄을 걸면 네가 당겨\"와 지키기 — 수수는 이번엔 동행으로 곁에 붙고 손 칸이 가득 차 있다. 수수 곁에서 특기: 수수가 보는 쪽으로 갈고리 줄을 던지고, 걸리면 줄 위의 적이 끌려와 2초 뒤집힌다(처음 걸리면 수수 \"봤지?\"). 다 지키면 C-3 끝: 카메라가 광장 동쪽의 옛 승강대 틀로 → 수수 \"줄로 올리던 게 아니네… 나무가 자라는 힘으로\" → 도토 \"그럼 이제 못 써?\"(`knots` 끝). 확인: 줄이 허공을 건너 날아가는 게 읽히는지, 뒤집힌 적이 보이는지, 줄 당기기가 모모·콩이와 다른 맛인지, 끝 장면에서 도토·수수가 틀 앞에 서 있는지, 말뚝 셋이 묶인 그림으로 바뀌는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('6')),
        prep: Some(prep_c2_canopy_knot3),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 연결 자리 뒤",
        desc: "셋을 다 묶은 기록(`knots` 끝), 줄기 문 앞에서 — 광장 동쪽 옛 승강대 틀 앞에 도토(서쪽)·수수(동쪽)가 서 있고, 끝 가지 말뚝 셋은 줄이 감긴 그림. 도토에게 말을 걸면 \"수수가 저 틀 앞을 안 떠나\". 확인: 틀이 '옛 승강대'로 읽히는지, 다음(승강대 T4)을 기다리게 되는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_canopy_knotted),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 꼭대기: 까치 내외(시험대)",
        desc: "싸움만 보는 시험대(0409 — 장면 없이: 까치 일을 하는 중인 기록, 장면은 \"M6 까치 내외(C-4·C-5)\") — 꼭대기 남쪽에서, 둘레는 다 허공(떨어지면 다치지 않고 오른 자리로). 가운데 둥지(벽) 양옆에 마리(서, 쇠고리 목걸이)·모리(동, 병뚜껑 모자)가 깨어 둥지 둘레를 맴돈다. 번갈아 내리꽂기(띠 — 받아치면 그 까치가 바닥에서 1.5초 버둥, 칠 때), 잡동사니 떨구기(X 원 넷 — 떨어진 것은 4초 걸림돌), 가까우면 날갯바람(원판 — 둥지 반대쪽으로 세 칸쯤 밀린다, 피해 없음: 둥지 곁에 붙으면 덜 밀리고 끝에선 허공), 넷째 내리꽂기마다 둘이 함께(엇갈리는 띠 둘). 하나가 물러나면 남은 하나가 깨어난다(잡동사니 여섯). 둘 다 물러나면 끝. 떨어지면 까치들은 제자리에서 쉰다(체력 그대로). 확인: 둘의 차례가 읽히는지, 함께 칠 때 비킬 틈이 있는지, 날갯바람이 억울하지 않은지(가운데가 답으로 읽히는지), 잡동사니가 길을 막는 게 보이는지, 막대 둘.",
        scenario: Scenario::Ch2Canopy(crate::wild::TOP, Some('2')),
        prep: Some(prep_c2_magpie_fight),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 까치 내외(C-4·C-5)",
        desc: "셋을 다 묶은 기록(0410)으로 꼭대기 남쪽에서 — 둘레를 볼 틈(1초쯤) 뒤 C-4: 둥지로 카메라, 이름 카드 \"마리와 모리\", 둘이 번갈아 \"주운 거야\" · \"떨어져 있었어\" … \"둥지 건드리면 쫀다\" → 흔들림, 날아오른다(싸움 시작). 둘 다 물러나면 C-5 흥정: 깃을 고르는 둘 → 포포가 좌판을 펴고 \"가지 한 단\" · \"두 단\" · \"…병뚜껑 둘\" → 귓속말 \"이번엔 우리 덕이야\". 확인: 장면이 싸움 앞뒤로 한 번씩만 나오는지, 마리·모리 초상화와 이름표, 둘의 말이 번갈아 읽히는지, 흥정 뒤 까치가 둥지 곁에 앉은 채인지(다시 싸우지 않는다).",
        scenario: Scenario::Ch2Canopy(crate::wild::TOP, Some('2')),
        prep: Some(prep_c2_canopy_knotted),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 새 승강대(C-6)",
        desc: "까치 내외를 푼 기록(`magpie` 끝, 0411)으로 가지 층 줄기 문 앞에서 — 광장 동쪽 옛 승강대 틀 앞에 수수. 말을 걸면 C-6: 틀로 카메라 → 세 무리가 묻고(\"옛것처럼 고칠 수 있나?\" · \"또 끊기면?\" · \"도는 길은?\") 수수가 답한다(다시 짓기 · 두 줄 · 길은 둘) → \"다 맞았던 거네\" · \"다 틀렸던 거지\" → 새 바구니에 올라 오르는 바구니로(「M6 오르는 바구니(T4)」와 같은 자리). 확인: 윗마을 사람 셋의 이름표가 쪽마다 맞는지, 틀에 새 바구니가 걸린 그림, 장면 끝에 바구니 위로 옮겨 가는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_magpie_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 오르는 바구니(T4)",
        desc: "새 승강대를 짓기 시작한 기록(`lift` 하는 중, 0411) — 오르는 바구니 위에서. 둘레(서쪽 큰 줄기·곁가지·잎)가 아래로 흐르고, 동쪽 도르래 곁의 수수가 감는 60초 동안 지키기: 수수 \"하필 지금! 꼬마, 바구니 흔들지 마!\" — 송충이가 바구니 가장자리에서 내려와 도르래 줄을 갉고(버팀 셋), 말벌이 덮친다(26초에 둘째 물결). 6초부터 5초마다 위에서 곁가지: 바구니 위끝부터 세로 띠가 차고(띠 = 받아침) 다 차면 위에서 아래로 쓸어 간다 — 위를 보고 받아치면 꺾이고, 맞으면 아래로 밀리며 피해, 걸린 적은 쓸려 간다. 수수의 세로줄엔 오지 않는다. 끝나면 \"(눈을 감고) 다 왔나?\" → 꼭대기로(갉혀 털렸으면 \"줄 하나 갔다! …남은 하나가 잡았어\" 먼저). 바구니 밖은 허공 — 떨어지면 오른 자리로. 확인: 오르는 느낌(둘레가 흐르는지), 곁가지 띠가 '위를 보고 친다'로 읽히는지, 적을 가지 줄로 끄는 수가 보이는지, 60초가 길지 않은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::LIFT, Some('P')),
        prep: Some(prep_c2_lift_riding),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 꼭대기의 둥근 터(C-7)",
        desc: "첫 오름을 지켜 낸 기록(`lift` 토막 1, 0411)으로 꼭대기 동쪽 바구니 곁에서 — 곁에 수수·도토·하미. 잠깐 뒤 C-7: 일러스트 「꼭대기에서 내려다본 숲」(0484 — 언덕·물빛·숲 한가운데 빛깔이 다른 둥근 터) 위에서 \"저긴 뭐야?\" · 하미 \"길이 없으니\" → 월드로 돌아와 마리가 떨군 끈 달린 나무 조각 → 포포 \"값표네!\" → 도토 \"…이거, 묻는 자리 표시야\" → 도토가 둥근 터를 볼 때 카메라가 남쪽 아득한 숲 위의 터(옅은 돌 고리)로 갔다 온다(`lift` 끝). 그 뒤 매달린 바구니로 가지 층을 오르내린다(말풍선 \"바구니 타기\"). 확인: 둥근 터가 숲과 다른 자리로 읽히는지, 장면이 한 번만, 바구니가 두 곳에서 다 타지는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::TOP, Some(crate::wild::LIFT_TOP)),
        prep: Some(prep_c2_lift_rode),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 풀린 수관 마을",
        desc: "새 바구니가 오르내리는 기록(`lift` 끝, 0413)으로 가지 층 동쪽 가지에서 — 서쪽으로 몇 걸음이면 승강대 틀. 틀 동쪽 곁에 까치 내외가 앉아 \"떨어진 것\"을 기다리고(말을 걸면 차례로 세 토막: \"떨어지면 우리 거야\" · 병뚜껑 · 바구니를 따라 올라가는 두 고개), 바구니 내리는 자리 남동쪽에 윗마을 어른 셋이 줄을 섰다(누구에게 말을 걸어도 셋이 \"맨 끝에 탈 거야\" 하고 투닥). 아이는 광장의 모모 곁에서 \"할머니가 바구니에 조개를 실어 보냈어!\". 바구니를 타고 꼭대기에 오르면 둥지가 비었다(까치는 아래에, C-7의 셋도 내려갔다). 확인: 까치 둘과 줄 선 셋이 틀·바구니를 가리지 않는지, 둥지가 빈 꼭대기가 이상하지 않은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::BOUGHS, Some('2')),
        prep: Some(prep_c2_lift_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 돌아온 길머리(C-8)",
        desc: "새 바구니가 오르내리는 기록(`lift` 끝)과 물가의 W-9를 본 기록으로 길머리 바깥 길에서 — 라미의 판자·선반 곁, 선반 오른쪽 작은 기둥의 팔 끝에 윗마을의 방울(받은 그림)이 매달렸고, 수수·도토가 나와 있다(수관 가지 층엔 이제 없다). 수수·도토·라미 누구에게 말을 걸어도 C-8: 방울 → 라미 \"이건 뭐예요?\" → \"바구니가 내려갈 때 치던 거래\" → 포포 \"우리가 돌아오면 치자. 다녀왔다고.\" → 맑은 한 소리, 방울이 흔들리다 멎는다 → 수수 \"다시는 안 올라가\" · 도토 \"내일 또 가자\" · 수수 \"…줄 손보러만\" → 둘은 마을 쪽으로 걸어 나간다. 마을의 수수에게 말을 걸면 한 번 \"난 땅이 좋아.\". 확인: 방울이 선반·판자와 겹치지 않고 읽히는지, 소리가 맑은지(너무 높거나 크지 않은지), 장면 뒤 둘이 다시 서 있지 않은지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_canopy_home_due),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 풀린 뒤: 방울이 우는 길머리",
        desc: "C-8까지 본 기록으로 초록 가장자리 서쪽 끝에서 — 서쪽 길목으로 나가 걷는 지도에서 길머리를 고르면, 건너오는 어둠이 걷힌 뒤 선반 곁 방울이 혼자 한 번 운다(\"다녀왔다고\"). 지도를 열었다 그냥 닫거나 마을에서 나올 때는 울지 않는다. 확인: 돌아왔다는 느낌이 드는지, 소리가 늦거나 이르지 않은지.",
        scenario: Scenario::Ch2Verge,
        prep: Some(prep_c2_canopy_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M6 풀린 뒤: 둑 밑 가지 한 단",
        desc: "까치 내외와 흥정한 기록(`magpie` 끝, 0413)으로 물가 숲 둑 밑 남쪽에서 — 개울을 따라 북쪽으로 열 칸쯤 가면 동쪽 기슭의 걷어 쌓은 가지 더미가 두 단에서 한 단(쇠고리 값 \"가지 한 단\")으로 줄어 있다. 확인: 줄어든 것이 「M5 물가 숲: 풀린 개울」의 두 단과 견주어 읽히는지, 받은 가지 그림 둘로 지은 한 단이 받은 더미 그림과 어울리는지.",
        scenario: Scenario::Ch2Dam(Some('1')),
        prep: Some(prep_c2_magpie_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M5 잡몹: 물방개",
        desc: "마른 개울 서쪽 기슭에서(언덕을 다 푼 기록). 동쪽 가운데 작은 웅덩이(오른쪽으로 열 칸쯤)에 물방개가 잠겨 있다 — 등과 눈만, 물결 고리. 다가가면 웅덩이 안에서 따라오다 물속에서 떨며(거품 · 내려앉을 자리 원판) 곁의 땅으로 솟아 덮친다(철썩). 내려앉으면 1.5초 버둥대고(칠 때) 느리게 물로 기어가 다시 잠긴다. 물속을 치면 물만 튀고(피해 없음), 강타·솟구치기로 물을 치면 놀라 튀어나와 뒤집힌다(1.6초 + 버둥). 안내 탭 끝 「물속의 적」도 열려 있다(물가 숲에 가 본 기록). 확인: 잠긴 동안·솟는 동안 안 맞는 게 읽히는지(헛친 게 아니라 물이 튀는지), 틈이 넉넉한지, 끌어내기가 통하는지, 안내 그림이 그 셋을 보여 주는지.",
        scenario: Scenario::Ch2Water(Some('3')),
        prep: Some(prep_c2_water_been),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 정원 잡몹",
        desc: "정원 잡몹 셋(0422) — 수관 마을을 다 푼 기록으로 담 안 잔디 가운데에서. 바로 위(북쪽 세 칸쯤)에 민달팽이(남동쪽 잔디·북서 뜰에도 하나씩): 느리게 기어오며 은빛 끈끈한 자국을 남기고, 가까우면 짧게 몸을 내민다(띠 예고 — 받아침). 내민 뒤엔 웅덩이처럼 퍼져 쉰다. 자국을 밟으면 느려진다(거미줄과 같지만 짧게 붙는다). 북동쪽 위 좁은 길(참나무 북쪽 위, 북동 뜰로 가는 길)에 덩굴 덫 셋 — 볕이라 서 있다: 닿으면 감겨 0.8초 못 움직인다(필살기로 끊는다), 2.2초 뒤 다시 감는다. 그 위의 걷힌 가림막을 쳐서 펴면 그늘이 져 덫이 0.8초 만에 눕는다 — 걷으면 3초에 걸쳐 다시 선다. 사마귀는 동쪽 뜰 끝(남동쪽 화단 곁, 동쪽 뜰의 덩굴 벽 너머)의 정예: 겨누고 두 번 벤다(띠 둘, 0.4초 사이 — 둘 다 받아친다), 첫 칼이 맞아도 둘째가 온다, 벤 뒤 뒤로 훌쩍 물러서고 그때 벽에 부딪히면 1초쯤 어질어질. 안내 탭 끝 「덩굴 덫」. 확인: 덫이 '볕이라 서 있다'로 읽히는지, 그늘 경계와 눕는 순간이 보이는지, 감김이 답답하지 않은지, 사마귀 두 칼의 사이가 받아칠 만한지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('2')),
        prep: Some(prep_c2_trail_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 도토와 함께 치기(시험대)",
        desc: "쪼개 치기(0421)만 보는 시험대 — 땅은 둑 밑(`P`)을 빌렸다. 도토가 동행이고 맞잡은 손 칸이 가득 찬 채, 동쪽으로 자는 들쥐 셋이 부채꼴(앞·위 비스듬히·아래 비스듬히), 등 뒤 서쪽에 하나. 도토 곁에서 특기: 도토가 Naïl 앞으로 큰 도토리를 던져 올리고(땅에 그림자가 커진다), 떨어지는 순간 Naïl이 쳐서 조각 여섯이 보는 쪽 부채꼴로 난다 — 앞의 셋이 한 번씩 맞고 밀린다, 등 뒤의 하나는 그대로(던지는 동안 돌아서면 그쪽으로 쪼갠다). 혼자서는 내가 친 적에게 그 자리에서 작은 도토리를 던진다(이어 치기). 정원의 다른 M7 줄(뜰 셋 하는 중)에서도 도토가 곁에 있다. 안내 탭 「함께 치기」. 확인: 던져 올린 열매·그림자가 \"어디서 칠지\"로 읽히는지, 부채꼴이 모모(한 줄)·콩이(굴림)·수수(줄)와 다른 맛인지, 이어 던지기가 보이는지.",
        scenario: Scenario::Ch2DotoTogether,
        prep: Some(prep_c2_trail_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 볕 드는 뜰",
        desc: "수관 마을을 다 푼 기록(C-8 봄)으로 잊힌 정원 북서쪽 뜰 입구에서 — 위에 기둥 둘과 갈대 발의 가림막, 그 오른쪽 아래(해는 왼쪽 위)로 그늘이 지고 그늘 안의 도랑엔 덩굴이 시들어 건널 수 없다. 가림막을 치면 발이 말려 올라가고(다시 치면 펴진다) 볕이 든 도랑에 덩굴이 4초에 걸쳐 엮여 자라 길이 된다. 다시 펴면 4초 동안 시들어 가다 다 시들면 도랑 — 위에 서 있으면 가까운 땅으로 밀려난다. 북동쪽 뜰은 가림막이 걷힌 채라 덩굴 벽이 길을 막고 있다: 펴서 그늘을 드리우면 시들어 눕는다. 확인: 그늘의 경계가 읽히는지, 자라는 덩굴이 '곧 건널 수 있다'로 읽히는지, 가림막이 '칠 수 있는 것'으로 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('3')),
        prep: Some(prep_c2_trail_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 물 대는 도랑",
        desc: "세 곳의 풀까지 끝낸 기록(뜰 셋 하는 중)으로 정원 잔디 남쪽 돌담의 트인 데 앞에서 — 아래로 걸어 나가면 물 대는 도랑(방 여섯). 큰 마당 북쪽을 큰 물길이 막고 있다: 마당의 물목(말뚝)을 치면 물결 뒤 물이 빠져 건넌다. 북쪽 방 셋에 빠진 갈래 도랑이 하나씩(서쪽 방 · 가운데 방 서쪽 벽 · 동쪽 방), 물목마다 쳐서 물을 댄다. 서쪽 방은 가운데 방 서쪽 벽의 빠진 도랑 바닥으로만 들어가니, 가운데 갈래를 먼저 채우면 못 간다(다시 치면 빠진다). 셋 다 차오르면 포포의 한마디(G-2 '물길이 뜰마다 갈려…'). 확인: 물목이 '칠 것'으로 읽히는지, 빠진 도랑이 '걷는 길'로 읽히는지, 차례를 틀렸을 때 되돌릴 수 있다는 게 보이는지, 포포가 칠 물목으로 앞서 가는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('7')),
        prep: Some(prep_c2_trail_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 씨앗 굴",
        desc: "세 곳의 풀까지 끝낸 기록(뜰 셋 하는 중)으로 정원 잔디 남서쪽의 흙 둔덕 구멍 앞에서 — 위로 걸어 들어가면 씨앗 굴(어둡다, 방 여섯). 든 방 동쪽 긴 방 · 서쪽 ㄴ자 방 · 동쪽 너른 방에 꼬리표가 하나씩(언덕 풀 · 물결 · 잎 무늬) 반짝인다: 닿으면 줍는다. 가운데 큰 방 남쪽은 문 덩굴이 막고 있고, 셋 다 주우면 덩굴이 걷힌다. 그 너머 항아리 방의 씨앗 항아리 줄 앞에 서면 도토의 한마디(G-2 '항아리마다 표가 달렸어…'). 위 끝 흙 계단으로 나오면 둔덕 앞, 참나무 고리가 한 겹 걷혀 있다. 확인: 둔덕 구멍이 '들어가는 곳'으로 읽히는지, 어둠 속 꼬리표가 보이는지, 문 덩굴이 '막혔다 → 걷혔다'로 읽히는지, 포포가 꼬리표 · 항아리로 앞서 가는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('8')),
        prep: Some(prep_c2_trail_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 뜰 셋(참나무)",
        desc: "세 곳의 풀까지 끝내고 씨앗 굴·도랑을 이미 끝낸 기록(뜰 셋 하는 중)으로 담 안 첫 자리에서 — 오른쪽 잔디 한가운데 참나무, 줄기에 덩굴 고리가 한 겹만 남았다(뜰 하나마다 한 겹씩 걷힌다). 볕 드는 뜰 셋(북서 · 북동 · 동쪽)마다 덩굴 다리·눕힌 벽 너머에 마른 줄기가 꽂힌 잠든 화단이 있다: 그 뜰의 가림막을 풀어 닿으면 꽃이 핀다. 셋 다 피면 나일의 한마디(G-2 '가림막이 삭았어…')와 함께 참나무의 마지막 덩굴이 걷히고, 가지 위의 새(내레이션). 확인: 화단이 '닿을 곳'으로 읽히는지, 고리가 줄기를 감은 덩굴로 보이는지, 고리가 걷힌 게 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('2')),
        prep: Some(prep_c2_yards_two),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 세 곳의 풀(G-1)",
        desc: "수관 마을을 다 푼 기록(C-8 봄)으로 잊힌 정원의 숲 속 길 어귀에서 — 잠깐 뒤 G-1(풀에 묻힌 정원의 그림 → 도토가 돌담 앞에서 흙을 알아본다 → 꼬리표 꽂힌 심는 자리). 돌담 어귀엔 세 곳의 풀 무더기(북쪽 띠풀 · 서쪽 야영 자리 곁 부들 · 남쪽 덩굴)가 있고 한가운데 씨앗이 반짝인다: 닿으면 줍는다. 돌담 틈 앞 꼬리표 셋(위에서부터 잎 · 물결 · 풀 무늬)에서 들고 있는 맞는 씨앗만 '심기'가 뜬다. 셋 다 심으면 무너진 돌 위로 덩굴이 4초에 걸쳐 자라 담을 넘는 길이 되고 G-1 끝(여기는 여러 곳의 씨앗이 모이던 데다). 확인: 꼬리표 무늬로 어느 씨앗인지 읽히는지, 돌무더기가 '막혔다'로 읽히는지, 포포가 씨앗·자리로 앞서 가는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('1')),
        prep: Some(prep_c2_canopy_home),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 어치 토리",
        desc: "뜰 셋을 다 끝낸 기록으로 담 안 잔디 서쪽에서 — 동쪽(오른쪽으로 열다섯 칸쯤) 참나무 밑이 어치 토리의 싸움터다(코드 그림 대역, 0423). 처음 들어서면 장면 G-3(이름 카드·도토와 토리)이 먼저 나온다. 참나무 남쪽 잔디에 흙 자리 여섯과 가림막 넷(다 펴져 있다). 들어서면 깬다: 공중에 있는 동안은 안 맞는다 — 낮게 스쳐 지나가고(띠 — 받아치면 굴러떨어져 2초 땅에), 위에서 도토리 다섯을 차례로 떨군다(그림자 원판 — 맞으면 아프고, 흙 자리 곁에 떨어진 것은 박힌다). 내려앉아 흙 자리에 도토리를 묻는 동안(1.4초)이 칠 때다. 날개를 들면 볕 드는 흙 자리마다 덩굴 벽이 솟아 7초 막는다 — 그 자리의 가림막을 치면 그늘이 져 벽이 눕고, 어치가 그걸 보러 내려앉는다(2.2초). 가끔 가림막에 매달려(맞지만 단단하다) 끈을 당겨 걷는다. 체력 반 아래면 묻힌 도토리가 싹터 덩굴로 서고, 그 곁에만 내려앉는다. 다 깎으면 참나무 가지로 날아가 앉고 장면 G-4 — 끝에 어치의 푸른 깃(무너지는 천장 돌이 1.5배 천천히)을 받는다. 확인: 장면 글이 창에 들어가는지, 공중·땅의 차이가 읽히는지, 도토리 그림자가 피할 만한지, 가림막으로 벽을 눕히는 게 보이는지, 틈이 넉넉한지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('2')),
        prep: Some(prep_c2_yards_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 건네받은 자리(G-5)",
        desc: "어치 토리가 물러난 기록(`jay` 끝 · `handover` 하는 중, 0424)으로 담 안 잔디 서쪽에서 — 동쪽(오른쪽으로 스무 칸쯤) 참나무 가지에 토리가 앉아 줄을 센다(좌우로 고개를 돌리고, 곁에 서면 가끔 이쪽을 흘끗). 참나무 서쪽의 도토나 밑동 앞(가지 아래)의 토리에게 말을 걸면 장면 G-5: 라미가 지도판을 메고 와서 토리가 부르는 자리를 받아 적는다(일러스트는 아직 없어 월드 안 카메라). 끝나면 북쪽 담 밑에 도토가 묻은 도토리 둔덕, 참나무 동쪽에 라미가 선다 — 토리·라미·도토에게 다시 말을 걸면 저마다 한마디. 걷는 지도(서쪽 끝 길목 → 지도)에는 언덕·물가·수관·정원에서 동쪽 위 고개로 모이는 풀빛 점선(씨앗길)과 바람 너머의 소문 쪽지. 확인: 장면 글이 창에 들어가는지, 토리의 흘끗이 읽히는지, 말 거는 자리를 찾기 쉬운지, 씨앗길이 \"저기구나\" 싶은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('2')),
        prep: Some(prep_c2_jay_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 방울과 돌(G-6)",
        desc: "라미가 씨앗길을 받아 적은 기록(`handover` 끝, 0425)으로 담 안 잔디 서쪽에서 — 동쪽(오른쪽으로 스무 칸, 조금 아래) 참나무 남서쪽 뿌리 곁에 울리지 않는 방울과 긁힌 돌이 반짝인다. 곁에서 버튼을 누르면 포포가 병의 물로 손을 적셔 짚고 장면 G-6: 포포가 \"길을 잃었다\"로 잘못 읽고, 가지 위의 토리가 바로잡고, 다시 읽는다. 끝에 카메라가 북쪽 담 위로. 걷는 지도(서쪽 끝 길목 → 지도)에는 바람 너머가 '봄'으로 바뀌고 정원 → 바람 너머 길이 그려진다(그 너머는 아직 없다). 확인: 돌이 풀 위에서 읽히는지, 장면 글이 창에 들어가는지, 틀린 읽기 → 바로잡기가 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('2')),
        prep: Some(prep_c2_handover_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 어치의 씨앗",
        desc: "라미가 씨앗길을 받아 적은 기록(`handover` 끝, 0427 고르는 일)으로 참나무 밑에서 — 가지 위의 토리에게 말을 걸면(밑동 오른쪽 앞) 처음 한 번은 부탁: 자리가 떠오르지 않는 씨앗 하나, 담 밑 모퉁이. 그 뒤 담 안 잔디의 북서쪽 안 모퉁이(왼쪽으로 서른 칸, 위로 여섯 칸 — 왼쪽 돌담 틈 위)에 싹이 반짝인다 — 닿으면 포포의 한마디. 토리에게 다시 말을 걸면 알린다: 토리가 \"…하나쯤은.\" 하고 그 자리를 세지 않는다. 그 뒤 토리의 한마디가 바뀌고(둘째 줄), 싹은 반짝임 없이 남고, 마을 수첩에 \"줄 밖의 싹\" 한 쪽. 확인: 반짝임이 잔디에서 멀리서도 보이는지, 모퉁이라는 말로 찾아갈 만한지, 장면 글이 창에 들어가는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('!')),
        prep: Some(prep_c2_handover_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 돌담 굴",
        desc: "정원을 다 푼 기록(방울과 돌까지)으로 동쪽 뜰에서(0461 — 숨은 싸움) — 남쪽(아래로 여덟 칸)의 걷힌 가림막을 쳐서 펴면 그늘 진 덩굴 벽이 시들어 눕는다 → 그 너머 남동쪽 끝 작은 뜰에 사마귀(두 칼)와 남쪽 돌담 밑의 흙 둔덕 구멍. 사마귀가 깨어 곁에 있는 동안은 버튼이 치기라(들판의 위협 규칙) 먼저 쓰러뜨리거나 떼어 놓아야 말풍선 '굴로'. 쓰러뜨리면 처음엔 포포와 담돌을 미는 장면 — 잔디 쪽 돌담이 트인다(0462). 들어가면 돌담 굴(새 지대 — 다져진 흙 바닥·이끼 낀 잿빛 쌓은 돌 벽·볕 속 먼지, 굴 가운데 가장 밝다, 수관 굴보다 한 단 깊게). 확인: ① 민달팽이·사마귀·풍뎅이·고슴도치·뒤쥐가 무리로 나온다(끈끈한 바닥 · 사마귀 매복 · 돌 틈의 성벽 · 가시와 껍데기 · 깊은 방엔 칼 둘). ② 부술 것은 돌무더기. ③ 끝방을 다 잡고 나오면 어귀 아래 — 처음이면 포포 '돌담 굴 끝까지 다녀왔구나! 털에 이끼랑 풀씨가…'. 그 캐릭터로 처음이면 정원의 무기(0463 — Naïl 사마귀 낫 발톱·모모 끈끈이 덧신·도토 진흙 덩이·콩이 도토리 깍정이 투구, 획득 창). ④ 다른 지역 굴 기록과 따로 센다. 볼 것: 바닥·벽이 '돌담 밑'으로 읽히는지, 밝기가 알맞은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('6')),
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 엉성한 담돌(이기기 전)",
        desc: "정원을 다 푼 기록(방울과 돌까지)으로 돌담 굴 어귀에서, 잡몹 없이(QA 0463 뒤). 왼쪽(서쪽) 몇 걸음에 잔디와 뜰 사이를 막은 엉성한 담돌 더미 — 위 켜는 둔덕 밑으로 들고 아래로 갈수록 돌이 쏟아져 퍼진다, 밑동 양옆엔 굴러 나온 잔돌. 확인: 더미가 둔덕 사이에 선 기둥이 아니라 무너진 담으로 읽히는지, 위쪽 잎 덩이·밑 풀 자락과 어울리는지.",
        scenario: Scenario::Ch2Quiet(crate::wild::GARDEN, Some('u')),
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 돌담 틈(사마귀를 이긴 뒤)",
        desc: "돌담 굴 뜰의 사마귀를 이긴 기록(0462 — 숨은 싸움의 지름길)으로 트인 돌담 틈 한가운데에서 — 왼쪽(서쪽)이 담 안 잔디, 오른쪽이 돌담 굴 뜰(사마귀는 없다)과 남쪽 돌담 밑의 굴 어귀. 틈 바닥엔 잔디 쪽으로 무너진 돌무더기. 확인: ① 잔디 ↔ 뜰을 가림막·덩굴 벽 없이 곧장 오간다. ② 어귀에서 바로 '굴로'(사마귀가 없어 위협 규칙이 안 걸린다). 처음 이기는 장면은 \"M7 잊힌 정원: 돌담 굴\" 줄에서 사마귀를 쓰러뜨리면: 씨앗 다섯 → 포포 \"사마귀가 담 너머로 달아났어. …이 담돌, 안쪽에서 보니까 죄다 헐거워.\" → \"같이 밀어 보자\" → 우르르(흙먼지·돌 조각·흔들림) 엉성하게 쌓인 담돌 넷이 무너진다 → \"이제 잔디에서 굴까지 곧장\". 볼 것: 트이기 전 엉성한 담돌이 둘레 담과 어울리는지, 무너진 돌이 길로 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('d')),
        prep: Some(prep_c2_mantis_down),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 어치의 씨앗(찾은 뒤)",
        desc: "모퉁이의 싹을 이미 찾은 기록(0427)으로 참나무 밑에서 — 가지 위의 토리에게 말을 걸면 알리는 장면: 포포 \"줄로 옮겨 심을까?\" → 토리가 고개를 기울이고 \"…하나쯤은.\" → 그 자리를 건너뛰고 다시 줄을 센다. 그 뒤 토리에게 말을 걸면 한마디가 둘을 번갈아(\"셋째 줄 일곱째…\"·\"모퉁이 그건 안 세.\"). 왼쪽 위 모퉁이의 싹은 반짝임 없이 남는다. 확인: 장면 글이 창에 들어가는지, \"…하나쯤은.\"이 무엇에 대한 대답인지 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('!')),
        prep: Some(prep_c2_lost_found),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 생태 조사",
        desc: "라미가 씨앗길을 받아 적은 기록(`handover` 끝, 0428 고르는 일)으로 돌담 어귀 서쪽 끝에서 — 오른쪽 위 몇 걸음에 띠풀·부들·덩굴이 엉킨 포기 일곱. 곁에 서면 포포가 말을 꺼낸다(세 곳 것이 엉켰다 — 하나씩 꺾어 맞는 꼬리표에). 그 뒤 포기 곁에서 버튼(\"꺾기\")으로 하나 꺾어 머리 위에 들고, 돌담 틈 앞(오른쪽)의 꼬리표 자리 셋(위에서부터 잎·물결·풀 무늬) 곁에서 버튼으로 꽂아 본다: 다른 곳의 꼬리표면 포포가 한 줄 하고 든 채로, 맞으면 꼬리표 오른쪽에 꽂힌다. 일곱이면 포포의 한마디와 마을 수첩 \"섞여 자란 풀\". 확인: 포기의 생김새로 어디 것인지 읽히는지, 든 포기가 머리 위에서 보이는지, 꽂힌 포기가 꼬리표 곁에 쌓이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('1')),
        prep: Some(prep_c2_handover_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 생태 조사(여섯 갈랐음)",
        desc: "생태 조사를 시작해 여섯 포기를 가른 기록(0428)으로 돌담 어귀 서쪽 끝에서 — 꼬리표 자리 셋 오른쪽에 꽂힌 포기 둘씩(잎 무늬엔 덩굴, 물결 무늬엔 부들, 풀 무늬엔 띠풀), 어귀엔 띠풀 한 포기만 남았다. 그것을 꺾어(버튼) 맨 아래 풀 무늬 꼬리표에 꽂으면 포포의 \"일곱 다 제자리야!\"와 수첩 장면. 확인: 꽂힌 포기가 꼬리표·서로와 겹치지 않는지, 끝 장면 뒤 마을 창 수첩에 \"섞여 자란 풀\"이 생기는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('1')),
        prep: Some(prep_c2_survey_six),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 잊힌 정원: 도랑 끝 숨은 길",
        desc: "건네받은 자리까지 끝낸 기록(0429 숨은 길 — 아직 못 찾음)으로 물 대는 도랑의 큰 마당에서 — 오른쪽 물목(말뚝)을 쳐서 위의 큰 물길을 빼고, 물길 바닥을 서쪽 끝까지 걸으면 벽에 돌을 두른 땅속 물길. 들어가면 나루 못의 남서쪽 기슭으로 나오고 포포의 한마디(땅 밑으로 이어져 있었다 · 지도에 점선). 그 뒤 걷는 지도(나루 모닥불 곁 지도 돌)에 정원과 물가 숲 사이 점선이 생기고 그 길로 걸어 건널 수 있다. 기슭의 어귀로 다시 들어가면 도랑의 물길 북쪽 둑으로. 확인: 물을 뺀 물길 끝의 어귀가 '들어가는 곳'으로 읽히는지, 기슭 쪽 어귀가 보이는지, 지도의 점선이 걷는 길과 다르게 읽히는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::DITCH, Some('2')),
        prep: Some(prep_c2_handover_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 숨은 길을 찾은 지도",
        desc: "건네받은 자리까지 끝내고 도랑 끝 땅속 물길을 지난 기록(0429)으로 길머리 오른쪽 끝에서 — 오른쪽으로 걸으면 들판 지도. 정원과 물가 숲 사이에 흙빛 띠 없는 성긴 잉크 점선이 생겼고, 그 점선을 따라 정원 ↔ 물가 숲을 걸어 건널 수 있다. 확인: 숨은 길이 걷는 길(띠 + 바늘땀)과 다르게 읽히는지, 다른 길과 겹쳐 헷갈리지 않는지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_drain_found),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 돌아온 길머리(G-7)",
        desc: "방울과 돌을 읽은 기록(`stone` 끝, 0426)으로 길머리 바깥 길에서 — 선반의 조개 오른쪽에 도토리 하나(어치의 도토리), 판자 곁엔 라미, 콩이가 서던 자리엔 도토(정원엔 이제 없다). 도토·라미 누구에게 말을 걸어도 G-7: 선반 → 라미 \"손이 아파요. 그런데 다 적었어요.\" → 도토 \"누가 대신 기억해 주는 것도 있더라\" → 포포와 컵 이야기 → 도토는 마을 쪽으로 걸어 나간다. 그 뒤 뿌리 문으로 마을에 들면 할매가 한 번 \"쥔 손은 펴기가 제일 어렵단다\", 마을의 도토에게 말을 걸면 한 번 \"토리가 아니까\". 확인: 도토리가 선반 위에서 조개·방울과 겹치지 않고 보이는지, 장면 뒤 도토가 다시 서 있지 않은지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 텃밭: 어치의 도토리 심기",
        desc: "돌아온 길머리(G-7)를 본 기록, 마을에서(0430). 텃밭(뿌리 길 오른쪽 아래)에서 말을 걸면 포포가 '선반의 도토리도 여기 심을 수 있어', 빈 칸의 씨앗 맨 앞이 어치의 도토리(씨앗은 안 든다). 심으면 다시 고를 수 없고, 뿌리 문으로 길머리에 나가면 선반의 도토리가 없다. 확인: 자세히 칸의 어린 참나무 그림이 칸 안에 드는지.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_acorn_ready),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M7 텃밭: 어린 참나무",
        desc: "어치의 도토리를 심어 다 자란 기록, 마을에서(0430). 첫 텃밭 칸에 작은 참나무 — 거두면 포포가 '이제 이 나무가 기억해 줄 거야', 텃밭 왼쪽에 정원 참나무를 닮은 어린 참나무가 선다(밑동은 막는다). 확인: 나무 뒤·앞으로 걸을 때 가려짐이 맞는지, 곁의 뿌리 길·꽃 자리와 겹치지 않는지.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_acorn_ripe),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 오르막(줄 건너기)",
        desc: "방울과 돌까지 읽은 기록(G-6 — 바람 너머 = 봄)으로 오르막 아래 띠, 첫 줄 바로 앞에서(0431). 동쪽으로 바위 사이 허공 틈을 한 칸 너비 줄이 건넌다 — 틈에는 고개에서 아래로 바람이 불어(꽃가루 입자가 흐른다), 다 불 때는 줄을 따라 걸으며 버티지 못하고 밀려 떨어진다(다치지 않고 디딘 바위로 돌아온다). 6초마다 2초 잦아든다: 입자가 가라앉으면 곧 틈 — 그때 건넌다. 건너면 동쪽 비탈로 가운데 띠(서쪽으로, 둘째 줄) → 서쪽 비탈로 위 띠(동쪽으로, 셋째 줄) → 고개 바로 밑 야영 자리 → 동쪽 끝 고개 들목으로 바람 고개(섬 넷·줄 셋). 확인: 줄이 '건널 길'로, 틈이 '떨어지는 곳'으로 읽히는지, 바람이 잦아드는 때를 입자로 읽을 수 있는지, 떨어진 뒤 돌아오는 자리가 억울하지 않은지, 줄 그림이 판자 다리와 갈리는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('2')),
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 바람 고개",
        desc: "같은 기록으로 바람 고개 서쪽 섬에서(0431) — 섬 넷(서쪽 턱 · 가운데 · 남쪽 · 동쪽)을 줄 셋이 잇고 둘레는 다 벼랑. 파수자 조청 할배는 아직 없다(다음 조각). 확인: 섬 사이 허공이 안개 낀 골짜기로 읽히는지, 세로 줄(가운데 → 남쪽)을 바람을 따라 건널 때 떨어지지 않는지, 서쪽 끝으로 나가면 오르막의 고개 들목 앞으로 돌아오는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('1')),
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 줄에 걸린 것들",
        desc: "첫 줄을 건넌 기록(offmap 끝)으로 오르막 가운데 띠 서쪽, 고치 셋 바로 곁에서(0433 — 걸어서는 가운데 띠 동쪽 끝에서 둘째 줄을 건너 온다). 말뚝 사이 줄에 매달린 고치 셋 — 서자마자 B-2(걸려 있던 여행자들·포포 '푸는 동안만 버텨!'), 곧 지키기: 새끼 거미가 세 물결로 내려온다(한 대에 쓰러진다). 고치에 닿은 거미는 다시 감아 버팀이 준다. 42초 동안 14초마다 하나씩 풀려 밑에 앉는다 — 버티든 털리든 끝나면 B-2 뒤 장면. 확인: 고치와 풀린 여행자가 읽히는지, 새끼 거미 떼가 억울하지 않은지(내려오는 자리·수), 다시 감기는 것이 줄의 엉킨 가닥으로 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('7')),
        prep: Some(prep_c2_offmap_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 줄지기 거미",
        desc: "첫 줄을 건넌 기록으로 오르막 가운데 띠 동쪽 끝(둘째 줄 앞)에서 — 북동쪽에 줄지기 거미 하나(0434, 위 띠 서쪽에도 하나). 등에 줄 타래를 진 거미가 띠 예고 뒤 줄을 쏜다: 맞으면 안 아프고 발이 3초 묶인다(발목의 줄 두 바퀴 — 걷기·회피 못 함, 휘두르기·받아치기는 됨, 특기로 끊는다). 날아오는 줄을 받아치면 거미가 제 줄에 감겨 2.4초 멎는다. 확인: 묶인 것이 발의 줄로 읽히는지, 3초가 억울하지 않은지, 받아친 뒤 감긴 거미가 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('3')),
        prep: Some(prep_c2_offmap_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 사람들이 온다(B-3)",
        desc: "줄에 걸린 것들까지 끝낸 기록(caught 끝)으로 오르막 위 띠, 고개 들목 앞에서(0436). 서쪽 모닥불(고개 바로 밑 야영 자리)에서 쉬면 B-3: 발소리 — 라미(지도판)·미루·수수·까치 내외가 한마디씩, 푸른 깃이 바람에 실려 오고, 콩이가 셋째 줄 쪽에서 천천히 걸어 올라온다. '왜 다 왔어?' — '네가 우리 데 왔었잖아.' 장면 뒤엔 모닥불 둘레에 일곱이 서 있다(말을 걸면 그 사람이 한 말을 다시). 동쪽 끝 들목으로 바람 고개에 들어서면 끝 — 미루·수수·까치 내외는 섬의 말뚝 곁에. 확인: 모닥불 둘레가 붐비지 않고 야영 물건(좌판·지도 돌·표지)이 가려지지 않는지, 차례로 비추는 카메라가 어지럽지 않은지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('6')),
        prep: Some(prep_c2_caught_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 줄에 걸린 씨앗들",
        desc: "줄에 걸린 것들까지 끝낸 기록(caught 끝)으로 오르막 첫 줄 앞에서(0464). 첫 줄 서쪽 끝 매듭의 씨앗에 다가가면 포포가 말을 꺼낸다(\"씨앗이야!\" → \"어디서 날아왔는지 맞혀 볼까?\"). 줄 끝 여섯(줄 셋 × 양끝)마다 씨앗 하나 — 버튼 \"살펴보기\"로 생김새 한 줄과 물음 \"어디서 온 씨앗일까?\"(다섯 곳 + 모르는 곳). 맞히면 포포가 알아보고 씨앗 곁에 쪽지가 붙는다, 틀리면 실마리 한 줄. 차례는 아래 띠부터 서→동: 마을·언덕·물가·수관·정원·모르는 곳(고개 쪽 끝). 여섯이면 \"넘어오는 것도 있었어\" → 수첩 한 쪽. 확인: 씨앗 여섯이 서로 다른 생김새로 읽히는지, 답 판 여섯 줄이 창에 들어가는지(ru·pt).",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('2')),
        prep: Some(prep_c2_caught_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 여행자 셋의 짐",
        desc: "줄에 걸린 것들까지 끝낸 기록(caught 끝)으로 오르막 가운데 띠, 앉아 쉬는 여행자 셋 곁에서(0470). 줄 셋의 한가운데마다 짐이 하나 걸려 있다 — 동쪽으로 가 줄을 타면 닿는 순간 풀어 들고(머리 위에 짐, 처음엔 포포의 한마디), 여행자들에게 돌아와 그 짐의 주인 곁에서 버튼 \"짐 돌려주기\". 주인이 가려던 곳 한 줄 → 포포가 지도 가장자리에 소문 쪽지. 아래 줄 = 왼쪽, 가운데 줄 = 가운데, 위 줄 = 오른쪽 여행자. 셋이면 포포의 끝 말 → 수첩 한 쪽. 확인: 줄 위의 짐이 '걸린 짐'으로 읽히는지, 든 짐이 머리 위에서 몸을 가리지 않는지, 걷는 지도 오른쪽 가장자리의 쪽지 셋이 안내·이름표와 겹치지 않는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::CLIMB, Some('4')),
        prep: Some(prep_c2_packs),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 배운 손: 부르기·가방에서 바꾸기(시험대)",
        desc: "배운 손(0471)만 보는 시험대 — 땅은 둑 밑(`P`)을 빌렸고, 네 지역 주인을 다 푼 기록이라 모모·콩이·수수·도토의 손을 다 배웠다(처음엔 모모가 저절로 끼여 있다). 동행은 없고 손 칸이 가득. 특기를 누르면 필살기 대신 그 이웃이 화면 왼쪽 밖에서 훌쩍 뛰어와 제 몫을 한 번 하고 돌아간다: 모모 = 둘레를 한 줄로 차기, 콩이 = 굴러 가며 밀기, 수수 = 줄로 끌어와 뒤집기, 도토 = 큰 도토리가 떨어지며 부채꼴. 함께 치기보다 한 단 약하다(피해 1·닿는 거리 7할). 바꾸기: 일시정지 → 가방 → 맨 아랫줄(얼굴 넷)에서 확인 — 낀 것을 한 번 더 누르면 뺀다(그러면 평소 필살기). 손 칸은 맞히고 받아치면 다시 찬다(동행이 있을 때의 6할). 오른쪽 위 손 칸 왼쪽의 작은 얼굴이 지금 나올 이웃. 안내 탭 「배운 손」. 확인: 누가 왔는지 한눈에 읽히는지, 뛰어드는 0.3초가 답답하지 않은지, 필살기 대신 나가는 것이 억울하지 않은지, 얼굴 넷이 작은 칸에서 구별되는지.",
        scenario: Scenario::Ch2Hands,
        prep: Some(prep_c2_stone_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 등불: 라미(길머리)",
        desc: "지역을 다 풀고 고르는 일까지 끝낸 기록 + 반딧불 2,000(0472). 라미 왼쪽 앞에 빈 등불이 서 있다. 라미보다 등불에 가까이 서면 버튼 \"등불 밝히기\" — 포포가 묻고, 오른쪽 답 판 맨 윗줄에 값과 가진 반딧불. \"나눠 준다\"면 그 자리에서 불이 켜지고 이름 카드 + 이야기 다섯 줄, 끝나면 라미의 판자 윗변에 작은 불씨 하나·걷는 지도의 길머리 곁에 불빛. 한 번 들를 때 하나만이라 그 자리에선 버튼이 사라진다 — 나갔다 다시 오면(걷는 지도로) 둘째 이야기 + 배웅(언덕의 일시정지 지도에 못 본 곳이 깜박인다). 확인: 말 걸기와 등불 버튼이 헷갈리지 않는지, 빈 등불이 비어 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::TRAILHEAD, None),
        prep: Some(prep_c2_road_lamps),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 등불: 미루(나루)",
        desc: "지역을 다 풀고 고르는 일까지 끝낸 기록 + 반딧불 2,000(0472). 미루 왼쪽에 빈 등불. 둘째까지 밝히면 배웅 — 배를 타고 다른 댈 곳에 내린 뒤 걸어서 또 다른 댈 곳에 서면(또는 배를 반대편에 두고 돌아오면) 버튼 \"줄 당기기\"로 배가 물길을 따라 온다.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_road_lamps),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 등불: 하미(가지 층)",
        desc: "지역을 다 풀고 고르는 일까지 끝낸 기록 + 반딧불 2,000(0472). 광장 동쪽의 하미 왼쪽에 빈 등불. 둘째까지 밝히면 배웅 — 밑동에 새 바구니가 내려와 기다린다(가지 층으로 바로).",
        scenario: Scenario::Ch2Quiet(crate::wild::BOUGHS, Some('1')),
        prep: Some(prep_c2_road_lamps),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 등불: 토리(정원)",
        desc: "지역을 다 풀고 고르는 일까지 끝낸 기록 + 반딧불 2,000(0472). 참나무 가지 위의 토리, 밑동 오른쪽에 빈 등불. 둘째까지 밝히면 배웅 — 정원의 일시정지 지도에 못 본 곳이 깜박인다.",
        scenario: Scenario::Ch2Quiet(crate::wild::GARDEN, Some('!')),
        prep: Some(prep_c2_road_lamps),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 등불: 조청 할배(바람 고개)",
        desc: "지역을 다 풀고 고르는 일까지 끝낸 기록 + 반딧불 2,000(0472). 다리 한끝에 앉은 할배 왼쪽에 빈 등불. 둘째까지 밝히면 배웅 — 마을에서 길머리로 나설 때 선반의 끈에 매듭 한 줄, 돌아오면 푸는 한 줄.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('8')),
        prep: Some(prep_c2_road_lamps),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 배웅: 못의 줄·밑동 바구니·못 본 곳",
        desc: "등불 다섯을 둘씩 다 밝힌 기록(0472)으로 나루 선착에서 — 배는 처음엔 가장 가까운 댈 곳에 있다. 타고 다른 댈 곳에 내려 보고, 걸어서 닿는 다른 댈 곳에서 \"줄 당기기\". 앨범 끝의 등불 칸 열(2장 사람 다섯 × 둘)도 다 열려 있다. 걷는 지도(M 말고 길머리 밖으로)에 불빛 다섯.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_road_lamps_lit),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 배웅: 밑동의 바구니",
        desc: "등불을 다 밝힌 기록으로 수관 밑동에서(0472). 줄기 왼쪽(떨어진 옛 바구니 곁)에 새 바구니가 내려와 흔들린다 — 곁에서 버튼으로 가지 층까지.",
        scenario: Scenario::Ch2Quiet(crate::wild::CANOPY_ROOT, Some('2')),
        prep: Some(prep_c2_road_lamps_lit),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 배웅: 언덕의 못 본 곳",
        desc: "등불을 다 밝힌 기록으로 햇볕 언덕 어귀에서(0472). 일시정지 → 지도 → 이곳: 못 읽은 것·굴 어귀·꽃 둔덕의 호박벌이 노란 점으로 깜박이고 풀이가 \"깜박이는 점: 아직 못 본 곳\". 확인: 적의 점·나(흰 점)와 헷갈리지 않는지.",
        scenario: Scenario::Ch2Full(None),
        prep: Some(prep_c2_road_lamps_lit),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 걷는 이: 뿌리 문에서 고르기",
        desc: "2장을 다 푼 기록의 마을(0475). 큰 나무 오른쪽 뒤 뿌리 문 앞에서 버튼 — 바로 나가지 않고 고르기 창(\"누구와 나설까?\", 안내 \"나서기\")이 열린다. 모모·도토·콩이를 고르면 그 몸으로 길머리에 선다: 무기·장신구·재주는 1장에서 키운 그대로, 특기 버튼도 그 사람 것. 걷는 지도에서 어느 자리든 들어갈 수 있고, 그 사람이 서 있던 자리(나루의 모모·고개 밑의 모모·말뚝 곁의 도토·콩이)에는 나일이 서서 한마디. 확인: 문에서 창이 한 번 더 뜨는 것이 번거롭지 않은지, 빈자리의 나일이 자연스러운지.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 걷는 이: 모닥불 곁의 짐(나루)",
        desc: "2장을 다 푼 기록으로 나루 선착에서(0475). 모닥불 곁의 푸른 짐 보따리에 서서 버튼 \"짐 바꿔 메기\" — 그 자리에서 다른 이로 바꾼다(체력 가득, 들고 있는 반딧불·씨앗·게이지는 그대로). 모모로 바꾸면 못가에서 낚싯대를 드리운 것이 나일이 된다. 콩이로 바꿔 둑길 → 둑 허리 끝에 가면 디딤돌도 나일(등을 밟고 둑 위로). 확인: 보따리가 좌판·지도 돌·표지와 구별되는지, 바꾼 순간이 읽히는지.",
        scenario: Scenario::Ch2Ferry(Some('4')),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 걷는 이: 언덕까지만 풀린 기록",
        desc: "햇볕 언덕까지 풀고 길머리에 다녀온 기록의 언덕(0475). 모닥불 곁 짐에서 모모로 바꾼 뒤 동쪽 끝으로 나가 걷는 지도에서 물가 숲에 서면 이름 아래 \"여기서부터는 나일이 먼저\" — 확인을 눌러도 들어가지 않는다. 언덕·가장자리·길머리·마을은 들어간다. 큰 풀 속의 방울(모모의 부탁)은 모모로 걷는 동안 보이지 않는다. 확인: 막힌 까닭과 바꾸는 곳(모닥불 곁 짐)이 이어져 읽히는지.",
        scenario: Scenario::Ch2Full(Some('1')),
        prep: Some(prep_c2_walkers_hill),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 도감: 들판의 적과 주인",
        desc: "2장 도감(0481). 모든 적을 만난 기록의 마을 — 일시정지(Esc) → 도감 탭. 1장 열여덟 줄 아래로 들판의 열일곱 줄(개미 … 조청 할배). 확인: 줄마다 그림·이름·능력 말·이야기·공격·요령(확인으로 쪽 넘기기)이 있고 글이 잘리지 않는지, 토리와 할배의 칸이 싸움에서 본 몸인지, 줄지기 거미 등에 줄 타래가 있는지, 황새의 줄이 이름을 지어 준 뒤라 「두두」인지.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_dex),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 꿈: 두두",
        desc: "실의 꿈에서 2장 주인 다시 싸우기(0478). 햇볕 언덕의 외나무 마루에서 황새 두두와(바람막이·가지·날갯바람). 가시 고리 조금 바깥에 보랏빛 실이 둘러 있어 싸움터 밖으로 못 나간다. 1초 뒤 깨어난다. 이기거나 쓰러지면 잠깐 뒤 마을 실 고리에서 깨어나 고르기 창이 다시 열린다. 확인: 싸움이 본편과 같은지, 실이 '여기까지'로 읽히는지.",
        scenario: Scenario::DreamRow(crate::dream::ALL_ROW + 1),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 꿈: 다루",
        desc: "실의 꿈에서 2장 주인 다시 싸우기(0478). 둑 위 마당에서 비버 다루와(통나무·차오르는 물). 1초 뒤 깨어난다. 이기거나 쓰러지면 잠깐 뒤 마을 실 고리에서 깨어나 고르기 창이 다시 열린다. 확인: 싸움이 본편과 같은지, 실이 '여기까지'로 읽히는지.",
        scenario: Scenario::DreamRow(crate::dream::ALL_ROW + 2),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 꿈: 마리와 모리",
        desc: "실의 꿈에서 2장 주인 다시 싸우기(0478). 수관 꼭대기에서 까치 내외와(번갈아 내리꽂기·잡동사니). 허공에 떨어지면 처음 선 자리로. 1초 뒤 깨어난다. 이기거나 쓰러지면 잠깐 뒤 마을 실 고리에서 깨어나 고르기 창이 다시 열린다. 확인: 싸움이 본편과 같은지, 실이 '여기까지'로 읽히는지.",
        scenario: Scenario::DreamRow(crate::dream::ALL_ROW + 3),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 꿈: 토리",
        desc: "실의 꿈에서 2장 주인 다시 싸우기(0478). 정원에서 어치 토리와(도토리·덩굴 벽·가림막). 가림막이 모두 실 안에 있는지. 1초 뒤 깨어난다. 이기거나 쓰러지면 잠깐 뒤 마을 실 고리에서 깨어나 고르기 창이 다시 열린다. 확인: 싸움이 본편과 같은지, 실이 '여기까지'로 읽히는지.",
        scenario: Scenario::DreamRow(crate::dream::ALL_ROW + 4),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M9 꿈: 조청 할배",
        desc: "실의 꿈에서 2장 주인 다시 싸우기(0478). 바람 고개에서 조청 할배와 세 단계(장면 없이 — 줄이 다시 걸리고 이웃이 건너오고, 끝은 굵은 줄을 받아 말뚝 셋에 걸기). 1초 뒤 깨어난다. 이기거나 쓰러지면 잠깐 뒤 마을 실 고리에서 깨어나 고르기 창이 다시 열린다. 확인: 싸움이 본편과 같은지, 실이 '여기까지'로 읽히는지.",
        scenario: Scenario::DreamRow(crate::dream::ALL_ROW + 5),
        prep: Some(prep_c2_walkers),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 다시 걷기: 언덕의 풀길",
        desc: "줄다리를 건넌 기록(bridge 끝)으로 햇볕 언덕 서쪽 풀밭 가에서(0465). 큰 풀 한가운데를 동서로 가르는 두 칸 너비 풀길(줄 24·25) — 들쥐들이 벤 자리라 느려지지도 숨지도 않는다. 양 끝엔 노란 끈을 맨 말뚝. 길에 처음 들어서면 풀이(두 줄 길) → 포포 두 마디. 확인: 풀길이 '누가 낸 길'로 읽히는지(벤 풀 밑동·밟힌 두 줄·끈 말뚝), 풀길 위에서 걸음이 보통 빠르기인지.",
        scenario: Scenario::Ch2Full(Some('1')),
        prep: Some(prep_c2_rewalk),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 다시 걷기: 나루의 징검돌",
        desc: "줄다리를 건넌 기록(bridge 끝)으로 나루 서쪽 기슭에서(0465). 남서쪽 깊은 물(줄 34) 위에 납작한 돌 여섯 — 수달 아이들이 놓은 징검돌로 작은 섬까지 걸어 건넌다. 처음 밟으면 풀이 → 포포 두 마디. 확인: 돌이 깊은 물 위에서 밟을 자리로 읽히는지(둘레 물결), 배로 지나갈 때 겹쳐 보여도 거슬리지 않는지.",
        scenario: Scenario::Ch2Ferry(Some('1')),
        prep: Some(prep_c2_rewalk),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 다시 걷기: 가지 층의 새 다리",
        desc: "줄다리를 건넌 기록(bridge 끝)으로 수관 가지 층 동쪽 섬에서, 잡몹 없이(0465). 북동쪽 섬과 남동쪽 섬 사이 허공(열 70, 줄 15~19)에 새 밧줄 다리 — 다리 그림 그대로 세로로 이어진다. 건너면 풀이 → 포포 두 마디('새 길을 내자'던 사람들). 확인: 새 다리가 옛 다리와 같은 그림으로 이어지는지, 떨어지지 않고 건너지는지.",
        scenario: Scenario::Ch2Quiet(crate::wild::BOUGHS, Some('8')),
        prep: Some(prep_c2_rewalk),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 다시 걷기: 정원 도랑의 디딤돌(넷째)",
        desc: "줄다리를 건넌 기록(bridge 끝)으로 — 새 길 셋은 이미 걸어 본 것으로 — 정원 북서쪽 뜰에서(0465). 덩굴 도랑(줄 5, 열 35·36)에 이끼 낀 디딤돌 둘과 곁에 묻힌 도토리 — 덩굴이 시들어 있어도 건넌다. 밟으면 풀이 → 포포 두 마디 → 넷째라 맺는 한마디('다들 제 길을 내고 있었어') → 수첩 '새 길 넷'. 확인: 디딤돌이 덩굴 위에 보이는지, 수첩 그림이 넷을 한 줄로 보여 주는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::GARDEN, Some('3')),
        prep: Some(prep_c2_rewalk_three),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 고개의 말뚝(B-3 뒤)",
        desc: "사람들이 모인 기록(gather 하는 중)으로 바람 고개 서쪽 섬에서(0436) — 들어서자마자 gather 끝. 섬마다 줄을 걸 말뚝 하나(서쪽 섬 미루 · 남쪽 섬 수수 · 동쪽 섬 까치 내외). 파수자는 아직 없다(다음 조각). 확인: 말뚝이 '줄을 걸 자리'로 읽히는지, 곁의 사람이 누군지 보이는지, 서쪽 끝으로 나가면 야영 둘레엔 라미·도토·콩이·모모만 남아 있는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('1')),
        prep: Some(prep_c2_gather_doing),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 조청 할배(B-4)",
        desc: "고개에 사람들이 모인 기록(gather 끝)으로 바람 고개 서쪽 섬에서(0437) — 동쪽 가운데 섬에 조청 할배(늙은 호박색 거미, 코드 그림 대역). 줄을 건너 가운데 섬에 들면 B-4(이름 카드·'이 고개는 아무나 넘는 데가 아니다') 뒤 싸움. 할배는 가운데 섬을 떠나지 않는다: 줄을 쏘고(띠 — 받아친다, 맞으면 발이 묶인다), 다리로 찍고(X 원판 — 피한다), 바람을 분다(틈이 있다 — 부는 동안 바깥으로 밀려 섬 끝이면 떨어진다, 다치지 않고 디딘 바위로). 체력 ⅔ 아래면 B-5 첫 토막: 섬 사이 줄을 끊으러 가 흔들다 끊는다(말뚝 곁 사람들이 15초 뒤 다시 건다). 확인: 줄을 끊으러 가는 할배가 '지금 칠 때'로 읽히는지, 끊긴 줄 너머에 갇혀도 억울하지 않은지, 바람의 틈이 보이는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('1')),
        prep: Some(prep_c2_gather_done),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 조청 할배 3단계",
        desc: "조청 할배와 싸우는 기록(warden 하는 중)으로 바람 고개 서쪽 섬에서, 할배 체력 ⅓ 아래로(0437). 가운데 섬에 들어 할배가 깨면 B-5 '일어서는' 장면(미루·수수·까치·모모가 말뚝에서 소리친다, 끝에 모모 '띄워!') — 줄이 다 다시 걸리고 모모가 건너와 곁에서 함께 싸운다. 그 뒤 할배가 줄을 끊고 사람들이 다시 걸 때마다 다음 이웃이 건너온다(모모 → 콩이 → 수수 → 도토, 곁에는 하나씩). 끊으러 가는 동안(2.6초) 줄을 흔드는 할배가 가장 큰 틈. 확인: 장면이 하나씩 차례로 나오는지, 건너온 이웃이 줄 끝에서 나타나는지, 손 칸이 차 있어 바로 함께 치기가 되는지.",
        scenario: Scenario::Ch2Warden(18),
        prep: Some(prep_c2_warden_doing),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 조청 할배 끝(받아서 건다)",
        desc: "같은 기록으로 할배 체력 1(0437) — 3단계라 할배가 깨면 B-5 일어서기 장면과 모모 동행이 먼저 온다. 가운데 섬에서 한 대면 할배가 주저앉고 B-6 첫 토막('…이 줄은 내가 처음 건 줄이다'), 곁의 이웃은 말뚝으로 돌아간다. 할배가 가장 굵은 줄을 던진다: 띠가 다 차기 직전에 받아치면 잡힌다(놓치면 다시 던진다). 쥔 채로 서쪽 섬 말뚝(빛 알맹이) → 남쪽 섬 → 동쪽 섬 차례로 걸어가 건다 — 쥔 동안 줄이 할배에게서 따라온다, 떨어지면 놓친다. 셋째를 걸면 바람이 그치고 B-6 끝(까치 내외 한마디). 확인: 잡는 때가 읽히는지, 다음 말뚝을 찾기 쉬운지, 건 줄 셋이 고개를 가로질러 보이는지.",
        scenario: Scenario::Ch2Warden(1),
        prep: Some(prep_c2_warden_doing),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 줄다리 한끝(B-7)",
        desc: "할배가 풀린 기록(warden 끝, bridge 하는 중)으로 바람 고개 동쪽 섬 남쪽 말뚝 곁에서(0440). 섬 동쪽 허공에 판자 다리(줄다리)가 놓여 있고, 그 한끝에 할배가 매듭 끈을 쥐고 앉아 다리 쪽을 본다 — 맞은편엔 라미. 할배 곁에 가면 B-7('내 줄로 길을 내었구나' … 라미 '넘어간 걸 세신 거예요. 이제 넘어온 것도 세면 돼요'). 확인: 다리가 '건널 수 있는 길'로 읽히는지(바람은 안 분다), 할배·라미가 다리 곁에 서 있는지.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('O')),
        prep: Some(prep_c2_bridge_doing),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 바람 너머: 줄다리 위(B-8)",
        desc: "B-7을 본 기록으로 바람 고개 동쪽 섬에서(0440). 줄다리를 건너 맞은편 바위(다리 끝)에 서면 B-8 — 고개 너머의 들과 연기, '오늘은 말고. 보기만 하자', 일러스트 「줄다리 위의 황새」 위에서 큰 날개가 지나가고 딱 한 번(0444), 라미 '…다녀올게요', 콩이 '…이건 뛰어도 돼'. 끝나면 bridge 끝(마을로 가는 맺음 E-1은 다음 조각). 확인: 그림 위 대사 상자가 다리를 많이 가리지 않는지, 다리 끝이 어딘지 찾기 쉬운지.",
        scenario: Scenario::Ch2Canopy(crate::wild::PASS, Some('5')),
        prep: Some(prep_c2_bridge_head),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 다녀왔습니다(E-1 길머리)",
        desc: "줄다리를 건넌 기록(`bridge` 끝 → `home` 시작, 0441)으로 길머리 바깥 길에서 — 선반 앞에 매듭 진 크림색 끈이 늘어져 있고, 보리가 문 밖까지 나와 있다. 보리·라미 누구에게 말을 걸어도 E-1: 방울이 울리고 선반 → 보리 '원정대 — 아니다. 다들 왔구나' → 포포 '이번엔 인정할게' → 라미가 끈을 이어 세겠다고 → 보리는 마을 쪽으로 걸어 나간다. 그 뒤 뿌리 문으로 마을에 들면 저녁 모닥불과 꽃씨(E-1·E-2). 확인: 끈이 조개·도토리와 겹치지 않고 끈으로 읽히는지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_home_doing),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 뿌리 문으로 돌아와 모닥불(E-1b)",
        desc: "E-1 길머리 장면을 본 기록으로 길머리에서 — 왼쪽 마을 길로 걸어 들어가면(실제로 돌아오는 길 그대로) 마을이 밝아지고, 이어 저녁 모닥불 장면. 확인: 장면 내내 화면이 검지 않은지(전환 한가운데에서 장면이 월드를 멈춰 검정이 남던 것, 0473).",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_home_fire),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 저녁 모닥불과 꽃씨(E-1·E-2)",
        desc: "E-1 길머리 장면을 본 기록으로 마을에서(0441·0443) — 들어서자마자 저녁: 모닥불 곁, 이웃들 이야기, 할매의 새 무늬, 포포의 물병(E-1). 이어 큰 나무 밑 새싹 곁: 포포 '이제 어디로 갈 거야?' — 대화창 위 오른쪽에 답 셋(위아래 + 확인, 터치는 줄을 짚는다). 고른 답의 한마디 → 꽃이 지고 꽃씨가 문 너머로(도토 '…잘 가') → 답마다 끝(① 문 위로 카메라 — 다 자란 지도 자리 ② 모닥불·반짝 — 등불 ③ 제자리 — 빈 종이, 그림은 대역). 끝나면 낮으로, 맺음(`home`)이 끝난다. 건너뛰기는 물음에서 멈춘다. 확인: 답 판이 이름표·대사를 가리지 않는지, 셋 다 끝까지 가는지, 다시 마을에 들어도 장면이 다시 나오지 않는지.",
        scenario: Scenario::Village,
        prep: Some(prep_c2_home_fire),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 선반의 작은 것(E-2c)",
        desc: "맺음을 다 본 기록(답 하나)에 고르는 일 셋을 끝낸 기록으로 길머리에서(0447·0448) — 라미의 샛길 셋(언덕)·수달 아이의 목걸이(물가 숲)·나이테 새김 셋(수관)·토리의 씨앗(정원). 선반 판 앞 땅에 노란 끈 고리·조개 하나·나이테 조각·깍정이에 든 싹이 지역 차례로 판 가운데에 맞춰 놓여 있다(끈·싹은 받은 그림 0450, 조개·비늘은 0488 — 나이테 조각만 코드 대역). 지역마다 끝낸 고르는 일 가운데 표에서 앞의 것 하나만. 넷이면 줄이 방울 기둥 밑동보다 조금 앞(아래)으로 나온다(QA 0457). 확인: 넷이 조개·도토리·끈·방울 기둥과 겹치지 않고 따로 읽히는지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_shelf_smalls),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 선반의 비늘(E-2c)",
        desc: "위 줄과 같은 기록에서 물가 숲 줄만 바꿨다 — 수달 아이의 목걸이는 안 돌려주고 숨은 못의 물고기 떼를 따라갔다(0449). 선반 판 앞 땅의 둘째가 조개 대신 비늘 하나: 하늘빛 부채꼴(0489). 확인: 조약돌·조개와 헷갈리지 않는지.",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_shelf_scale),
    },
    Entry {
        cat: Cat::Ch2,
        name: "M8 맺음: 다 자란 지도",
        desc: "맺음까지 본 기록에 모든 자리를 '다 봄'으로, 모든 길(숨은 길 셋 포함)을 연 지도. 길머리 오른쪽 끝에서 시작 — 오른쪽으로 걸으면 들판 지도. 끌기·휠·오른쪽 스틱으로 둘러본다. 일러스트 `beyond_map`(E-2 끝)의 첨부를 찍는 줄이기도 하다(`docs/art/ch2-beyond-prompts.md` 6-3).",
        scenario: Scenario::Ch2Trailhead,
        prep: Some(prep_c2_atlas_full),
    },
];

/// 0307 확인용 마을의 바탕 기록: 이웃이 다 돌아왔고(반쪽 엔딩까지), 들어설 때의 한마디는 이미 들었고, 돌 우물이 놓여 있다.
/// 슬롯 기록과 섞이지 않게 빈 기록에서 시작한다.
fn check_village_base() -> crate::profile::Profile {
    use crate::profile::{key, Profile};
    let mut p = Profile::default();
    for k in [
        key::TUTORIAL,
        key::BORI_BACK,
        key::MOMO_BACK,
        key::DOTO_MEMORY,
        key::KONGI_BACK,
        key::CLOVER_BACK,
        key::HALF_ENDING,
    ] {
        p.set(k);
    }
    for id in ["village_intro", "halmae_arrive"] {
        p.set(&key::line(id));
    }
    p.set(&crate::village::key_decor(crate::village::EXTRA_FIRST));
    p
}

/// 도감 확인(0481): 1장·2장의 적을 다 만난 기록.
fn prep_c2_dex(p: &mut crate::profile::Profile) {
    prep_c2_walkers(p);
    for i in 0..crate::species::dex_len(true) {
        p.set(&crate::profile::key::mob(crate::species::dex(i)));
    }
}

/// 프롤로그 앞(0336): 1장을 다 본 마을, 엔딩 뒤 첫날의 한마디까지 들었고 뿌리 문은 아직 — 들어서면 P-1~P-3.
fn prep_c2_prologue(p: &mut crate::profile::Profile) {
    use crate::profile::key;
    *p = check_village_base();
    p.set(key::TRUE_ENDING);
    hear_village_lines(p);
}

/// 2장 이음 확인: 1장을 다 본 마을 + 프롤로그 P-1~P-3을 본 기록(`c2.open` — 뿌리 문이 열린다).
fn prep_c2_after_ending(p: &mut crate::profile::Profile) {
    use crate::profile::key;
    prep_c2_prologue(p);
    p.set(key::C2_OPEN);
    // 프롤로그 앞 절반(regions.md `seed`): 뿌리 문이 열렸고 초록 가장자리가 지도에 흐리게 — 그 뒤는 걸어서(0335).
    crate::ventures::finish(p, crate::ventures::get("seed").unwrap());
    hear_village_lines(p);
}

/// 프롤로그를 다 지난 기록(`runner` 끝 + 마루에서 언덕을 봄): 걷는 지도로 언덕에 바로 가 보는 줄들의 바탕.
fn prep_c2_prologue_done(p: &mut crate::profile::Profile) {
    use crate::atlas::{place_key, Know};
    prep_c2_after_ending(p);
    crate::ventures::finish(p, crate::ventures::get("runner").unwrap());
    p.raise(&place_key("hill"), Know::Seen as u32);
}

/// M4 사라진 발자국: 프롤로그를 다 지나 가장자리–언덕 길을 걸어 언덕에 처음 든 기록(라미를 아직 안 만남).
fn prep_c2_hill_arrive(p: &mut crate::profile::Profile) {
    use crate::atlas::{path_key, place_key, Know};
    prep_c2_prologue_done(p);
    p.set_count(&place_key("verge"), Know::Done as u32);
    p.set(&path_key("verge-hill"));
}

/// M4 고리 가: 언덕에 든 기록 + 라미를 만나 tracks를 시작한 기록.
fn prep_c2_hill_tracking(p: &mut crate::profile::Profile) {
    prep_c2_hill_arrive(p);
    crate::ventures::start(p, crate::ventures::get("tracks").unwrap());
}

/// M4 갇힌 무리(0347): 라미·발자국·들판의 모모(H-1~H-3)를 다 본 기록 — 모모가 둥지 어귀에서 기다린다.
fn prep_c2_hill_herd(p: &mut crate::profile::Profile) {
    use crate::lore::{find_key, CIRCLING, READS};
    prep_c2_hill_tracking(p);
    p.set(&find_key(READS[CIRCLING].id));
    crate::ventures::finish(p, crate::ventures::get("tracks").unwrap());
}

/// M4 황새(0349): 둥지 어귀의 일까지 끝낸 기록 — 황새가 외나무 마루에서 기다린다(모모가 동행).
fn prep_c2_hill_stork(p: &mut crate::profile::Profile) {
    prep_c2_hill_herd(p);
    let herd = crate::ventures::get("herd").unwrap();
    crate::ventures::start(p, herd);
    crate::ventures::finish(p, herd);
}

/// M4 황새: 풀린 뒤 — 황새 일까지 끝낸 기록.
fn prep_c2_hill_calm(p: &mut crate::profile::Profile) {
    prep_c2_hill_stork(p);
    let stork = crate::ventures::get("stork").unwrap();
    crate::ventures::start(p, stork);
    crate::ventures::finish(p, stork);
}

/// M4 원정대 귀환: 황새 일 + 표지까지(표지를 읽은 기록 · `mark` 끝 — 물가 숲 봄, 언덕–물가 길).
fn prep_c2_hill_marked(p: &mut crate::profile::Profile) {
    use crate::lore::{find_key, MARK, READS};
    prep_c2_hill_calm(p);
    p.set(&find_key(READS[MARK].id));
    let mark = crate::ventures::get("mark").unwrap();
    crate::ventures::start(p, mark);
    crate::ventures::finish(p, mark);
}

/// M4 라미의 샛길: 원정대 귀환까지 본 기록.
/// "무기 비교: 도토"(0358): 도토를 연 기록 + 뿌리 길에서 도토를 고른 것으로.
fn prep_pick_doto(p: &mut crate::profile::Profile) {
    let d = crate::equipment::Character::Doto.def();
    if let Some(k) = d.unlock {
        p.set(k);
    }
    p.set_count(crate::profile::key::CHAR_PICK, d.code as u32);
}

/// "무기 비교: 콩이"(0452): 콩이를 연 기록 + 뿌리 길에서 콩이를 고른 것으로.
fn prep_pick_kongi(p: &mut crate::profile::Profile) {
    let d = crate::equipment::Character::Kongi.def();
    if let Some(k) = d.unlock {
        p.set(k);
    }
    p.set_count(crate::profile::key::CHAR_PICK, d.code as u32);
}

fn prep_c2_hill_home(p: &mut crate::profile::Profile) {
    prep_c2_hill_marked(p);
    p.set(crate::lore::HOME_KEY);
}

/// M4 고르는 일(0354): 샛길 부탁 중(막대 0은 그림), 낯선 씨앗 셋을 읽고 셋 다 꽃, 모모가 방울 이야기를 했다, 언덕의 야영 자리
/// 셋에 닿아 봤다. 마을에서 모모의 귀환 한마디도 들었다(방울의 고마움이 바로 나오게).
fn prep_c2_hill_errands(p: &mut crate::profile::Profile) {
    use crate::errands as er;
    use crate::lore::{find_key, READS, SEEDS};
    prep_c2_hill_home(p);
    er::ask_paths(p);
    er::see_path(p, 0);
    for &k in &SEEDS {
        p.set(&find_key(READS[k].id));
        p.set_count(&er::grow_key(k), er::GROW_FULL as u32);
    }
    p.set(&crate::profile::key::line("c2_hill_momo"));
    p.set(&crate::profile::key::line(er::CHARM_ASK));
    for c in 0..3 {
        p.set(&crate::atlas::camp_key("hill", c));
    }
}

/// M4 모모의 방울: 고르는 일 기록 + 방울을 주웠고 언덕 꽃 셋을 읽었다. 마을의 한 번짜리 한마디는 들은 것으로.
fn prep_c2_charm_home(p: &mut crate::profile::Profile) {
    use crate::lore::{find_key, BLOOMS, READS};
    prep_c2_hill_errands(p);
    p.set(crate::errands::CHARM_KEY);
    for &b in &BLOOMS {
        p.set(&find_key(READS[b].id));
    }
    hear_village_lines(p);
}

/// T1 걷는 지도: 프롤로그를 본 기록 + 물가 숲의 소문(언덕의 쪽지).
fn prep_c2_atlas_first(p: &mut crate::profile::Profile) {
    use crate::atlas::{place_key, Know};
    prep_c2_prologue_done(p);
    p.set_count(&place_key("water"), Know::Rumor as u32);
}

/// P5 자라는 지도: 햇볕 언덕을 다 푼 기록(`stork`·`mark` 끝) — 물가 숲 봄, 언덕–물가 길, 수관 마을 소문.
fn prep_c2_atlas_grown(p: &mut crate::profile::Profile) {
    use crate::atlas::{ev_key, path_key, place_key, Know};
    prep_c2_prologue_done(p);
    p.set_count(&place_key("hill"), Know::Done as u32);
    p.set_count(&place_key("water"), Know::Seen as u32);
    p.set_count(&place_key("canopy"), Know::Rumor as u32);
    p.set_count(&ev_key("stork"), 2);
    p.set_count(&ev_key("mark"), 2);
    p.set(&path_key("hill-water"));
}

/// 물가 숲에 가 본 기록(야영 자리에 닿았다 — 안내 "물속의 적"이 열린다, 0363).
fn prep_c2_water_been(p: &mut crate::profile::Profile) {
    prep_c2_atlas_grown(p);
    p.set_count(
        &crate::atlas::place_key("water"),
        crate::atlas::Know::Known as u32,
    );
}

/// M5 마른 개울 읽기: 언덕을 다 푼 기록 + 미루를 만났다(`dry` 하는 중 — 읽을 것 셋이 열린다).
fn prep_c2_water_dry(p: &mut crate::profile::Profile) {
    prep_c2_atlas_grown(p);
    crate::ventures::start(p, crate::ventures::get("dry").unwrap());
}

/// 마른 개울을 다 읽은 기록(`dry` 끝 — 읽을 것 셋까지): 둑 밑의 걸린 가지가 열린다.
fn prep_c2_water_jam(p: &mut crate::profile::Profile) {
    prep_c2_water_dry(p);
    for &i in &crate::lore::DRY {
        p.set(&crate::lore::find_key(crate::lore::READS[i].id));
    }
    crate::ventures::finish(p, crate::ventures::get("dry").unwrap());
}

/// 떠밀려 나루에 닿은 기록(`jam` 끝): 미루·모모는 나루에, 아랫마을 개울 아래의 통나무 더미는 없다.
fn prep_c2_water_washed(p: &mut crate::profile::Profile) {
    prep_c2_water_jam(p);
    let jam = crate::ventures::get("jam").unwrap();
    crate::ventures::start(p, jam);
    crate::ventures::finish(p, jam);
}

/// 나루의 밤(0364): 떠밀려 닿은 뒤 나루에서 쉬었다 — `ferry` 하는 중, 첫 토막 전.
fn prep_c2_water_night(p: &mut crate::profile::Profile) {
    prep_c2_water_washed(p);
    assert!(crate::lore::record_ferry_night(p));
}

/// 떠내려가는 배(0365): 나루의 짐을 지켜 밧줄이 풀렸다 — `ferry` 첫 토막을 넘김, 배 위의 짐 지키기 전.
fn prep_c2_water_drift(p: &mut crate::profile::Profile) {
    prep_c2_water_night(p);
    assert!(crate::lore::record_ferry_part(p, 1));
}

/// 섬의 솟는 구멍(0366): 떠내려가는 배가 섬에 닿았다 — `ferry` 둘째 토막을 넘김, 구멍은 아직 안 봄.
fn prep_c2_water_isle(p: &mut crate::profile::Profile) {
    prep_c2_water_drift(p);
    assert!(crate::lore::record_ferry_part(p, 2));
}

/// "확인: 날이 샌 섬의 배": 섬의 구멍이 열리는 것까지 봤다(`ferry` 셋째 토막).
fn prep_c2_water_isle_seen(p: &mut crate::profile::Profile) {
    prep_c2_water_isle(p);
    assert!(crate::lore::record_ferry_part(p, 3));
}

/// "M5 물가 숲: 나룻배 몰기": 섬에 닿은 뒤 구멍을 다 막아 나루의 밤이 끝났다(`ferry` 끝, 0367).
fn prep_c2_water_pond(p: &mut crate::profile::Profile) {
    prep_c2_water_isle(p);
    assert!(crate::ventures::finish(
        p,
        crate::ventures::get("ferry").unwrap()
    ));
}

/// 물가 숲 생태 조사(0449) 확인: 나루의 밤 뒤 + 물길 굴의 무무를 풀어 준 기록(숨은 못에서 포포의 한마디가 하나 더).
fn prep_c2_fish(p: &mut crate::profile::Profile) {
    prep_c2_water_pond(p);
    p.set(crate::profile::key::MUMU_FREED);
}

/// "M5 물가 숲: 둑 허리 물목": 나루의 밤 뒤 콩이를 만났다(`weir` 하는 중, 0371).
fn prep_c2_water_weir(p: &mut crate::profile::Profile) {
    prep_c2_water_pond(p);
    assert!(crate::ventures::start(
        p,
        crate::ventures::get("weir").unwrap()
    ));
}

/// "M5 물가 숲: 콩이와 함께 치기": 콩이를 디딤돌로 둑 위에 올랐다(`weir` 끝) — 콩이가 동행(0378).
fn prep_c2_water_climbed(p: &mut crate::profile::Profile) {
    prep_c2_water_weir(p);
    assert!(crate::ventures::finish(
        p,
        crate::ventures::get("weir").unwrap()
    ));
}

/// "M5 물가 숲: 다루 2단계": 다루 앞에 섰다(`beaver` 하는 중, 0373).
fn prep_c2_water_beaver(p: &mut crate::profile::Profile) {
    prep_c2_water_climbed(p);
    assert!(crate::lore::record_keeper_near(
        p,
        Some(crate::atlas::WATER)
    ));
}

/// "M5 물가 숲: 못 바닥의 기둥": 다루가 풀렸다(`beaver` 끝, 0374).
fn prep_c2_water_beaten(p: &mut crate::profile::Profile) {
    prep_c2_water_beaver(p);
    assert!(crate::ventures::finish(
        p,
        crate::ventures::get("beaver").unwrap()
    ));
}

/// 수달 아이의 조개 목걸이(0448) 확인: 아이의 부탁을 들었다 — 빠진 못가 모퉁이에 목걸이.
fn prep_c2_shell_asked(p: &mut crate::profile::Profile) {
    prep_c2_water_pillar(p);
    p.set(crate::errands::SHELL_ASK);
}

/// 수달 아이의 조개 목걸이(0448) 확인: 목걸이를 주웠다 — 아이에게 돌려주기만 남았다.
fn prep_c2_shell_found(p: &mut crate::profile::Profile) {
    prep_c2_shell_asked(p);
    p.set(crate::errands::SHELL_FOUND);
}

/// "M5 물가 숲: 풀린 개울": 기둥까지 읽었다(`pillar` 끝, 0374) — 개울에 물이 돌고 물문지기가 선다.
fn prep_c2_water_pillar(p: &mut crate::profile::Profile) {
    prep_c2_water_beaten(p);
    p.set(&crate::lore::find_key(
        crate::lore::READS[crate::lore::PILLAR].id,
    ));
    let v = crate::ventures::get("pillar").unwrap();
    crate::ventures::start(p, v);
    assert!(crate::ventures::finish(p, v));
}

/// "M5 물가 숲: 돌아온 길머리": 물가 숲을 다 풀었고 원정대 귀환(H-8)은 봤다 — W-9 앞.
fn prep_c2_water_home(p: &mut crate::profile::Profile) {
    prep_c2_water_pillar(p);
    p.set(crate::lore::HOME_KEY);
}

/// "M6 수관 마을: 줄기 속": 밑동에서 C-1을 봤다(`fall` 하는 중) — 가지 층에 서면 끝난다.
fn prep_c2_canopy_fall(p: &mut crate::profile::Profile) {
    prep_c2_water_home(p);
    crate::ventures::start(p, crate::ventures::get("fall").unwrap());
}

/// 가지 층에 처음 선 기록(`fall` 끝, C-2 앞 — 0406).
fn prep_c2_canopy_plaza(p: &mut crate::profile::Profile) {
    prep_c2_canopy_fall(p);
    crate::ventures::finish(p, crate::ventures::get("fall").unwrap());
}

/// C-2를 본 기록(`quarrel` 끝).
fn prep_c2_canopy_quarreled(p: &mut crate::profile::Profile) {
    prep_c2_canopy_plaza(p);
    let q = crate::ventures::get("quarrel").unwrap();
    crate::ventures::start(p, q);
    crate::ventures::finish(p, q);
}

/// "M6 수관: 아이의 그림(지도)": 다툼 뒤 윗마을 아이에게 포포의 지도를 보여 줬다(0454).
fn prep_c2_canopy_kid_map(p: &mut crate::profile::Profile) {
    prep_c2_canopy_quarreled(p);
    p.set_count(crate::errands::KID_KEY, crate::errands::KidGift::Map as u32);
}

/// "M6 수관: 나이테 방(새 승강대 뒤, 둘 드러냄)": 새 승강대까지 끝냈고, 포포가 말을 꺼냈고 새김 0·1을 드러냈다(0455).
fn prep_c2_canopy_rings_two(p: &mut crate::profile::Profile) {
    prep_c2_canopy_quarreled(p);
    for id in ["knots", "magpie", "lift"] {
        let v = crate::ventures::get(id).unwrap();
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
    p.set(crate::errands::RINGS_ASK);
    crate::errands::rub_ring(p, 0);
    crate::errands::rub_ring(p, 1);
}

/// 연결 자리 둘을 묶은 기록(`knots` 하는 중, 토막 2 — 셋째 자리 앞).
fn prep_c2_canopy_knot3(p: &mut crate::profile::Profile) {
    prep_c2_canopy_quarreled(p);
    crate::ventures::start(p, crate::ventures::get("knots").unwrap());
    crate::lore::record_knot(p, 1);
    crate::lore::record_knot(p, 2);
}

/// 셋을 다 묶은 기록(`knots` 끝).
fn prep_c2_canopy_knotted(p: &mut crate::profile::Profile) {
    prep_c2_canopy_knot3(p);
    crate::lore::record_knot(p, 3);
}

/// 까치 내외 싸움만(0409 시험대): 셋을 다 묶고 까치 일을 하는 중(C-4를 본 뒤) — 꼭대기에 서면 바로 싸운다.
fn prep_c2_magpie_fight(p: &mut crate::profile::Profile) {
    prep_c2_canopy_knotted(p);
    crate::lore::record_keeper_near(p, Some(crate::atlas::CANOPY));
}

/// 까치 내외를 푼 기록(`magpie` 끝, C-5까지 — 0411의 C-6 앞).
fn prep_c2_magpie_done(p: &mut crate::profile::Profile) {
    prep_c2_magpie_fight(p);
    crate::ventures::finish(p, crate::ventures::get("magpie").unwrap());
}

/// 새 승강대를 짓기 시작한 기록(`lift` 하는 중, 토막 0 — 첫 오름 앞).
fn prep_c2_lift_riding(p: &mut crate::profile::Profile) {
    prep_c2_magpie_done(p);
    crate::ventures::start(p, crate::ventures::get("lift").unwrap());
}

/// 첫 오름을 지켜 낸 기록(`lift` 토막 1 — 꼭대기에 서면 끝난다).
fn prep_c2_lift_rode(p: &mut crate::profile::Profile) {
    prep_c2_lift_riding(p);
    crate::lore::record_lift_part(p, 1);
}

/// 새 바구니가 오르내리는 기록(`lift` 끝 — 수관 마을 풀린 뒤, 0413).
fn prep_c2_lift_done(p: &mut crate::profile::Profile) {
    prep_c2_lift_rode(p);
    crate::ventures::finish(p, crate::ventures::get("lift").unwrap());
}

/// "M6 돌아온 길머리(C-8)": 승강대가 돌고 물가의 W-9도 봤다 — C-8 앞(0414).
fn prep_c2_canopy_home_due(p: &mut crate::profile::Profile) {
    prep_c2_lift_done(p);
    p.set(crate::lore::WATER_HOME_KEY);
}

/// C-8까지 봤다 — 나들이에서 돌아오면 방울이 운다(0414).
fn prep_c2_canopy_home(p: &mut crate::profile::Profile) {
    prep_c2_canopy_home_due(p);
    p.set(crate::lore::CANOPY_HOME_KEY);
}

/// 정원의 `trail`까지 끝났다 — 돌담 틈의 덩굴 길이 서 있다(0417).
fn prep_c2_trail_done(p: &mut crate::profile::Profile) {
    prep_c2_canopy_home(p);
    if let Some(v) = crate::ventures::get("trail") {
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
    if let Some(v) = crate::ventures::get("yards") {
        crate::ventures::start(p, v);
    }
}

/// 뜰 셋 가운데 씨앗 굴·도랑을 끝낸 기록(0418 — 참나무엔 고리 한 겹, 볕 드는 뜰만 남았다).
fn prep_c2_yards_two(p: &mut crate::profile::Profile) {
    prep_c2_trail_done(p);
    crate::lore::record_yard(p, crate::vines::YARD_SEED);
    crate::lore::record_yard(p, crate::vines::YARD_DITCH);
}

/// 뜰 셋을 다 끝냈다(`yards` 끝 — 어치 토리가 참나무 밑에서 기다린다, 0423).
fn prep_c2_yards_done(p: &mut crate::profile::Profile) {
    prep_c2_yards_two(p);
    crate::lore::record_yard(p, crate::vines::YARD_SUN);
}

/// 건네받은 자리(0424) 확인: 뜰 셋 · 어치 싸움을 다 끝내고 `handover`를 시작한 기록 — 참나무 가지엔 토리, 곁엔 도토.
fn prep_c2_jay_done(p: &mut crate::profile::Profile) {
    prep_c2_yards_done(p);
    for id in ["jay", "handover"] {
        if let Some(v) = crate::ventures::get(id) {
            crate::ventures::start(p, v);
            if id == "jay" {
                crate::ventures::finish(p, v);
            }
        }
    }
}

/// 방울과 돌(0425) 확인: 건네받은 자리까지 다 끝낸 기록 — 참나무 뿌리 곁의 돌이 읽힌다.
fn prep_c2_handover_done(p: &mut crate::profile::Profile) {
    prep_c2_jay_done(p);
    if let Some(v) = crate::ventures::get("handover") {
        crate::ventures::finish(p, v);
    }
}

/// 숨은 길(0429) 확인: 도랑 끝 땅속 물길을 지난 기록 — 걷는 지도에 점선.
fn prep_c2_drain_found(p: &mut crate::profile::Profile) {
    prep_c2_handover_done(p);
    p.set(&crate::atlas::path_key(crate::errands::DRAIN_PATH));
}

/// 생태 조사(0428) 확인: 말을 꺼냈고 일곱 중 여섯(마지막 띠풀 하나만 남김)을 가른 기록.
fn prep_c2_survey_six(p: &mut crate::profile::Profile) {
    prep_c2_handover_done(p);
    p.set(crate::errands::SURVEY_ASK);
    for i in 0..crate::errands::SURVEY_KINDS.len() - 1 {
        crate::errands::sort_plant(p, i);
    }
}

/// 어치의 씨앗(0427) 확인: 토리가 말했고 모퉁이의 싹을 찾은 기록 — 토리에게 알리기만 남았다.
fn prep_c2_lost_found(p: &mut crate::profile::Profile) {
    prep_c2_handover_done(p);
    p.set(crate::errands::LOST_ASK);
    p.set(crate::errands::LOST_FOUND);
}

/// 돌아온 길머리(0426) 확인: 방울과 돌까지 읽은 기록 — 길머리 선반에 어치의 도토리, 도토가 나와 있다.
fn prep_c2_stone_done(p: &mut crate::profile::Profile) {
    prep_c2_handover_done(p);
    if let Some(v) = crate::ventures::get("stone") {
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
}

/// 정원 숨은 싸움의 지름길(0462) 확인: 돌담 굴 뜰의 사마귀를 이긴 기록 — 잔디와 뜰 사이 돌담이 트여 있다.
fn prep_c2_mantis_down(p: &mut crate::profile::Profile) {
    prep_c2_stone_done(p);
    p.set(crate::errands::MANTIS_KEY);
}

/// 줄에 걸린 것들(0433) 확인: 첫 줄을 건넌 기록 — 오르막 가운데 띠의 고치 자리에 닿으면 `caught`가 열린다.
fn prep_c2_offmap_done(p: &mut crate::profile::Profile) {
    prep_c2_stone_done(p);
    if let Some(v) = crate::ventures::get("offmap") {
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
}

/// 여행자 셋의 짐(0470) 확인: 줄에 걸린 것들까지 끝낸 기록.
fn prep_c2_packs(p: &mut crate::profile::Profile) {
    prep_c2_caught_done(p);
    // 줄 끝의 씨앗(0464)은 이미 알아본 채로 — 짐으로 가는 길에 그 장면이 끼지 않게.
    p.set(crate::errands::SEEDS_ASK);
}

/// 사람들이 온다(B-3, 0436) 확인: 줄에 걸린 것들까지 끝낸 기록 — 고개 밑 야영에서 쉬면 `gather`가 시작된다.
fn prep_c2_caught_done(p: &mut crate::profile::Profile) {
    prep_c2_offmap_done(p);
    if let Some(v) = crate::ventures::get("caught") {
        crate::ventures::start(p, v);
        crate::ventures::finish(p, v);
    }
}

/// 고개의 말뚝(B-3 뒤, 0436) 확인: 사람들이 모인 기록(`gather` 하는 중) — 바람 고개에 들어서면 끝난다.
fn prep_c2_gather_doing(p: &mut crate::profile::Profile) {
    prep_c2_caught_done(p);
    crate::lore::record_gather(p);
}

/// 조청 할배(B-4, 0437) 확인: 고개에 사람들이 모인 기록(`gather` 끝) — 가운데 섬에 들면 `warden`이 시작된다.
fn prep_c2_gather_done(p: &mut crate::profile::Profile) {
    prep_c2_gather_doing(p);
    if let Some(v) = crate::ventures::get("gather") {
        crate::ventures::finish(p, v);
    }
}

/// 조청 할배 단계 확인(0437): 할배와 싸우는 기록(`warden` 하는 중) — B-4는 이미 봤다.
fn prep_c2_warden_doing(p: &mut crate::profile::Profile) {
    prep_c2_gather_done(p);
    crate::lore::record_keeper_near(p, Some(crate::atlas::BEYOND));
}

/// 줄다리 한끝(B-7, 0440) 확인: 할배가 풀린 기록 — `bridge` 하는 중, 첫 토막은 아직.
fn prep_c2_bridge_doing(p: &mut crate::profile::Profile) {
    prep_c2_warden_doing(p);
    if let Some(v) = crate::ventures::get("warden") {
        crate::ventures::finish(p, v);
    }
    if let Some(v) = crate::ventures::get("bridge") {
        crate::ventures::start(p, v);
    }
}

/// 줄다리 위(B-8, 0440) 확인: B-7을 본 기록(첫 토막 넘김) — 다리를 건너면 B-8.
fn prep_c2_bridge_head(p: &mut crate::profile::Profile) {
    prep_c2_bridge_doing(p);
    crate::lore::record_bridge_part(p, 1);
}

/// 다녀왔습니다(E-1 길머리, 0441) 확인: 줄다리를 건너 맺음이 시작된 기록. 앞의 돌아온 길머리 셋(H-8·W-9·C-8·G-7)은 본 것으로.
fn prep_c2_home_doing(p: &mut crate::profile::Profile) {
    prep_c2_bridge_head(p);
    if let Some(v) = crate::ventures::get("bridge") {
        crate::ventures::finish(p, v);
    }
    if let Some(v) = crate::ventures::get("home") {
        crate::ventures::start(p, v);
    }
    for k in [
        crate::lore::HOME_KEY,
        crate::lore::WATER_HOME_KEY,
        crate::lore::CANOPY_HOME_KEY,
        crate::lore::GARDEN_HOME_KEY,
    ] {
        p.set(k);
    }
}

/// 새 사람들의 등불(0472) 확인: 다섯이 다 열린 기록(지역마다의 부탁까지 끝) + 반딧불 2,000. 길머리의 돌아온 장면은 본 채로,
/// 미루는 나루에(다루가 물문을 보는 날).
fn prep_c2_road_lamps(p: &mut crate::profile::Profile) {
    use crate::errands as e;
    prep_c2_home_fire(p);
    if let Some(v) = crate::ventures::get("home") {
        crate::ventures::finish(p, v);
    }
    p.set_count(e::PATHS_KEY, 2);
    for k in [e::SHELL_ASK, e::SHELL_FOUND, e::SHELL_BACK] {
        p.set(k);
    }
    for k in [e::LOST_ASK, e::LOST_FOUND, e::LOST_LEFT, e::SEEDS_ASK] {
        p.set(k);
    }
    let lore = crate::lore::Lore::of(p);
    e::show_kid(p, &lore, 0);
    p.set_count(e::PACKS_KEY, e::PACKS_ALL as u32);
    p.set_count(crate::lore::GATE_TURN_KEY, 1);
    p.set_count(crate::talents::KEY_LIGHT, 2_000);
}

/// 걷는 이(0475) 확인: 넷 다 마을로 돌아온 기록 + 2장을 다 푼 뒤.
fn prep_c2_walkers(p: &mut crate::profile::Profile) {
    prep_c2_road_lamps(p);
    // 앞 지역의 확인용 기록은 필요한 일만 끝내 둔다 — 여기선 빠짐없이.
    for v in &crate::ventures::VENTURES {
        crate::ventures::finish(p, v);
    }
    unlock_all_walkers(p);
}

/// 걷는 이(0475) 확인: 언덕까지만 풀린 기록(길머리 H-8을 봤다). 모모의 부탁을 들은 채.
fn prep_c2_walkers_hill(p: &mut crate::profile::Profile) {
    prep_c2_hill_errands(p);
    for id in ["runner", "tracks", "herd", "stork", "mark"] {
        if let Some(v) = crate::ventures::get(id) {
            crate::ventures::finish(p, v);
        }
    }
    unlock_all_walkers(p);
}

fn unlock_all_walkers(p: &mut crate::profile::Profile) {
    for k in crate::characters::ALL.iter().filter_map(|d| d.unlock) {
        p.set(k);
    }
}

/// 배웅(0472) 확인: 등불 다섯을 둘씩 다 밝힌 기록.
fn prep_c2_road_lamps_lit(p: &mut crate::profile::Profile) {
    prep_c2_road_lamps(p);
    for l in &crate::road_lamps::ALL {
        p.set_count(l.key, crate::road_lamps::STAGES as u32);
    }
}

/// 다시 걷기(0465) 확인: 줄다리를 건넌 기록(`bridge` 끝) — 지나온 네 곳에 새 길이 났다.
fn prep_c2_rewalk(p: &mut crate::profile::Profile) {
    prep_c2_home_doing(p);
}

/// 다시 걷기 넷째(0465) 확인: 새 길 셋(언덕·나루·가지 층)은 걸어 본 기록 — 정원 디딤돌을 밟으면 맺는 한마디와 수첩.
fn prep_c2_rewalk_three(p: &mut crate::profile::Profile) {
    prep_c2_rewalk(p);
    for i in 0..3 {
        crate::errands::walk_new_path(p, i);
    }
}

/// 마을의 저녁 모닥불과 꽃씨(E-1·E-2, 0441·0443) 확인: E-1 길머리를 본 기록 — 마을에 들면 모닥불 장면. 마을의 한마디는 들은 것으로.
fn prep_c2_home_fire(p: &mut crate::profile::Profile) {
    use crate::profile::key;
    prep_c2_home_doing(p);
    // 들어서는 마을은 1장을 다 본 마을 — 모닥불 둘레에 이웃이 다 있다.
    for k in [
        key::BORI_BACK,
        key::MOMO_BACK,
        key::DOTO_MEMORY,
        key::KONGI_BACK,
        key::CLOVER_BACK,
        key::HALF_ENDING,
        key::TRUE_ENDING,
    ] {
        p.set(k);
    }
    p.set(crate::lore::BEYOND_HOME_KEY);
    hear_village_lines(p);
}

/// 선반의 작은 것(0447) 확인: 맺음을 본 기록(답 하나) + 라미의 샛길 셋·토리의 씨앗.
fn prep_c2_shelf_smalls(p: &mut crate::profile::Profile) {
    prep_c2_home_fire(p);
    if let Some(v) = crate::ventures::get("home") {
        crate::ventures::finish(p, v);
    }
    crate::endings::record_answer(p, 0);
    p.set_count(crate::errands::PATHS_KEY, 2);
    p.set(crate::errands::SHELL_BACK);
    p.set(crate::errands::LOST_LEFT);
    // 넷째(QA 0457): 나이테 조각까지 — 넷이면 오른쪽 끝이 방울 기둥 곁에 온다.
    p.set_count(crate::errands::RINGS_KEY, crate::errands::RINGS_ALL as u32);
}

/// 선반의 비늘(0489) 확인: 위와 같되 물가 숲 줄이 조개가 아니라 비늘(목걸이는 안 돌려주고 물고기 떼를 따라갔다).
fn prep_c2_shelf_scale(p: &mut crate::profile::Profile) {
    prep_c2_shelf_smalls(p);
    p.unset(crate::errands::SHELL_BACK);
    p.set(crate::errands::FISH_FOUND);
}

/// 다 자란 지도 확인: 맺음까지 본 기록 + 모든 자리 '다 봄' + 모든 길(숨은 길까지).
fn prep_c2_atlas_full(p: &mut crate::profile::Profile) {
    use crate::atlas;
    prep_c2_shelf_smalls(p);
    for id in atlas::SITES.iter().filter_map(|s| s.id) {
        p.set_count(&atlas::place_key(id), atlas::Know::Done as u32);
    }
    for key in atlas::PATHS.iter().filter_map(|l| l.key) {
        p.set(&atlas::path_key(key));
    }
}

/// 어치의 도토리(0430) 확인: 돌아온 길머리(G-7)를 본 기록 — 텃밭에 심을 수 있다.
fn prep_c2_acorn_ready(p: &mut crate::profile::Profile) {
    prep_c2_stone_done(p);
    p.set(crate::lore::GARDEN_HOME_KEY);
    hear_village_lines(p);
}

/// 어린 참나무(0430) 확인: 도토리를 첫 칸에 심어 다 자란 기록 — 거두면 마을에 선다.
fn prep_c2_acorn_ripe(p: &mut crate::profile::Profile) {
    use crate::garden::{grow, plant, Crop, GROW};
    prep_c2_acorn_ready(p);
    let _ = plant(p, 0, Crop::Acorn);
    for _ in 0..GROW {
        grow(p);
    }
}

/// 마을에 들어설 때의 한마디(모두 한 번짜리)는 다 들은 것으로 한다: 확인하러 들어가면 대화 없이 바로 걷는다.
/// 기록을 다 꾸민 뒤에 부른다(부탁·등불 깃발이 새 줄을 열 수 있다).
fn hear_village_lines(p: &mut crate::profile::Profile) {
    for _ in 0..64 {
        match crate::story::take(
            p,
            crate::story::When::Village,
            crate::equipment::Character::Mole,
        ) {
            Some(l) if l.once => {}
            _ => break,
        }
    }
}

/// "확인: 우물 반딧불": 반딧불 400(불빛 단계 3의 맨 아래) — 어느 첫 칸을 깨워도 우물 위 불빛이 한 단계 준다(R41 덧).
fn prep_check_well(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    p.set_count(crate::talents::KEY_LIGHT, 400);
    hear_village_lines(p);
}

/// "확인: 사자마자 마을에": 꾸미기·등불·텃밭을 한 번씩 해 볼 수 있는 기록(R41).
fn prep_check_village(p: &mut crate::profile::Profile) {
    use crate::garden::{self, Bloom, Crop};
    use crate::world::Who;
    *p = check_village_base();
    p.set_count(crate::talents::KEY_LIGHT, 450);
    // 부탁 둘은 들어줬다(흔적 + 보리의 둘째·셋째 등불 이야기 조건). 들음·찾음·돌려줌을 다 적는다 —
    // 돌려줌만 적으면 포포가 부탁을 다시 꺼내려 해 말을 걸어도 마을 창이 안 열렸다.
    for q in [crate::quests::POPO, crate::quests::BORI] {
        for step in [
            crate::quests::ASKED,
            crate::quests::FOUND,
            crate::quests::DONE,
        ] {
            p.set(&crate::quests::key_of(q, step));
        }
    }
    // 등불: 포포는 다 들었고(곁에 등불), 보리는 셋째만 남았다(300), 모모는 하나.
    for (who, level) in [(Who::Popo, 3), (Who::Bori, 2), (Who::Momo, 1)] {
        if let Some(l) = crate::lanterns::ALL.iter().find(|l| l.who == who) {
            p.set_count(l.key, level);
        }
    }
    // 꾸미기 하나는 이미 놓았고(목록의 "놓았다" 줄), 짐에 산딸기 하나.
    p.set(&crate::village::key_decor(0));
    p.set_count(crate::village::key_pack(crate::village::PackKind::Berry), 1);
    // 텃밭: 첫 칸은 다 자란 라벤더, 둘째 칸은 자라는 산딸기. 심는 값을 치르고 남는 씨앗이 50.
    let (flower, berry) = (Crop::Flower(Bloom::Lavender), Crop::Berry);
    p.set_count(
        crate::village::KEY_SEEDS,
        50 + flower.price() + berry.price(),
    );
    let _ = garden::plant(p, 0, flower);
    garden::grow(p);
    let _ = garden::plant(p, 1, berry);
    garden::grow(p);
    hear_village_lines(p);
}

/// "확인: 콩이 고르기·이웃 말": 이웃 모두 + 참 엔딩 — 고르기 창 넷과 모모·수수의 바뀐 늘 하는 말(0372, PR #40).
fn prep_check_kongi_pick(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    p.set(crate::profile::key::TRUE_ENDING);
    hear_village_lines(p);
}

/// "확인: 콩이로 가장 깊은 곳": 콩이를 고른 기록(`char_pick`) — 개발의 가장 깊은 곳은 고른 캐릭터로 걷는다(`flow::character`).
fn prep_check_kongi_deep(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    let kongi = crate::characters::ALL
        .iter()
        .find(|d| d.id == crate::equipment::Character::Kongi)
        .map_or(0, |d| d.code as u32);
    p.set_count(crate::profile::key::CHAR_PICK, kongi);
}

/// "확인: 등불 이야기": 열여덟 장면을 한자리에서 다 들을 수 있는 기록 — 이웃이 다 있고, 짝 조건(부탁·엔딩)이 다 차 있고,
/// 등불은 하나도 건네지 않았고, 반딧불은 다 건네고도 남는다(0304 글 결 확인).
fn prep_check_lamps(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    for q in 0..crate::quests::ALL.len() {
        for step in [
            crate::quests::ASKED,
            crate::quests::FOUND,
            crate::quests::DONE,
        ] {
            p.set(&crate::quests::key_of(q, step));
        }
    }
    p.set_count(crate::talents::KEY_LIGHT, 4000);
    hear_village_lines(p);
}

/// "확인: 들어 둔 부탁": 모모의 부탁을 들었고 아직 못 찾았다(발자국의 "찾는 중").
fn prep_check_quest_asked(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    p.set(&crate::quests::key_of(
        crate::quests::MOMO,
        crate::quests::ASKED,
    ));
    hear_village_lines(p);
}

/// "확인: 찾은 부탁": 모모의 부탁 물건을 찾았고 아직 돌려주지 않았다(발자국에 누구에게 가져갈지).
fn prep_check_quest_found(p: &mut crate::profile::Profile) {
    *p = check_village_base();
    for step in [crate::quests::ASKED, crate::quests::FOUND] {
        p.set(&crate::quests::key_of(crate::quests::MOMO, step));
    }
    hear_village_lines(p);
}

/// 시나리오에 맞는 월드를 만든다.
pub fn build(s: Scenario) -> World {
    match s {
        Scenario::Normal => World::field(),
        Scenario::Field => {
            let mut w = World::field();
            w.open_glade();
            w
        }
        Scenario::Boss => boss_glade(),
        Scenario::Dream => {
            let mut w = World::empty();
            w.biome = crate::biome::Biome::Roots;
            w
        }
        Scenario::DeepFinal => {
            let mut w = World::camp_start(crate::tuning::FINAL_STAGE);
            w.enter_deep_now();
            w.adv.events.clear();
            if let Some(d) = w.deep.as_mut() {
                for k in &mut d.knots {
                    k.cut = true;
                }
                d.last_thread = true;
                d.next_pull = crate::tuning::DEEP_FINAL_DELAY;
            }
            w
        }
        Scenario::LastCamp | Scenario::Deepest => {
            let mut w = World::camp_start(crate::tuning::FINAL_STAGE);
            w.inv.seeds = 40;
            w.adv.events.clear();
            w
        }
        Scenario::Momo(_)
        | Scenario::Doto
        | Scenario::Kongi
        | Scenario::Clover
        | Scenario::Mumu => road_boss(s),
        Scenario::LastRootlet => last_rootlet(),
        Scenario::SideAsk => {
            let mut w = World::camp_start(crate::tuning::FINAL_STAGE);
            w.adv.events.clear();
            w.story.seed(crate::world::StorySeed {
                side_open: true,
                ..Default::default()
            });
            // 앱이 이 이벤트를 받아 묻는 창을 연다(실제로는 길의 주인 방 출구에서 확인 버튼).
            w.adv.events.push(crate::adventure::AdvEvent::AskSide);
            w
        }
        Scenario::SideCamp => {
            let mut w = World::camp_start(crate::tuning::SIDE_STAGE);
            w.inv.seeds = 40;
            w.adv.events.clear();
            w
        }
        Scenario::Camp2 => {
            let mut w = World::camp_start(2);
            w.inv.seeds = 40;
            w.adv.events.clear();
            w
        }
        Scenario::Spring => spring(),
        Scenario::Memory => {
            let mut w = World::field();
            w.enter_dungeon_now();
            w.story.seed(crate::world::StorySeed {
                memory_next: Some(4),
                ..Default::default()
            });
            w.story.place_memory(w.player.pos + vec2(-30.0, 4.0));
            w
        }
        Scenario::QuestItem => {
            let mut w = World::field();
            w.enter_dungeon_now();
            w.story.seed(crate::world::StorySeed {
                quests: crate::world::StorySeed::one_quest(QUEST_ITEM_SHOWN, None),
                ..Default::default()
            });
            w.story.place_quest(w.player.pos + vec2(-30.0, 4.0));
            w
        }
        Scenario::Hall(_) => hall(),
        Scenario::Rooms(i) => rooms(i),
        Scenario::Exit(_) => exit(),
        Scenario::DenMap => den_map(),
        Scenario::DenGates => den_gates(),
        Scenario::DenPassage => den_passage(),
        Scenario::DenEnd(forked) => den_end(forked),
        Scenario::DenBig(cells) => den_big(cells),
        Scenario::DenOpen => den_open(),
        Scenario::Camp => camp(),
        Scenario::Dungeon => {
            let mut w = World::field();
            w.enter_dungeon_now();
            w
        }
        Scenario::Tangle(b) => {
            let mut w = World::field();
            w.enter_tangle_now(b);
            // 물길 굴(0275): 첫 물줄기 곁에서 시작한다(물살을 바로 본다).
            // 방 위쪽 줄의 물줄기를 먼저(아래쪽은 화면 HUD에 가린다).
            let top =
                |c: &Vec2| ((c.y / 16.0) as i32).rem_euclid(crate::dungeon::ROOM_H as i32) <= 4;
            let pick = w
                .room
                .streams
                .iter()
                .find(|(c, _)| top(c))
                .or(w.room.streams.first())
                .copied();
            if let Some((c, _)) = pick {
                w.player.pos = c + vec2(0.0, 40.0);
                w.player.prev_pos = w.player.pos;
                w.snap_cam();
            }
            w
        }
        Scenario::Arena | Scenario::DotoArena | Scenario::MomoArena | Scenario::KongiArena => {
            World::new()
        }
        Scenario::Empty
        | Scenario::CutsceneOnly
        | Scenario::StoryPreview
        | Scenario::Village
        | Scenario::Ascent
        | Scenario::DreamRow(_)
        | Scenario::Tutorial => World::empty(),
        // 무기 비교(0246): 빈 방 + 오른쪽에 허수아비 셋(쓰러지지 않는다) — 탄·가시·조각을 그대로 본다.
        Scenario::AllClaws => all_claws(),
        Scenario::LabRange => lab_range(),
        Scenario::Ch2Heights => ch2_heights(),
        Scenario::Ch2HeightsLook(c) => {
            let mut w = ch2_heights();
            w.room.cliff = c;
            w
        }
        Scenario::Ch2Wild(start) => ch2_wild(start),
        Scenario::Ch2Full(start) => ch2_full(start),
        Scenario::Ch2Water(start) => World::wild(crate::wild::WATERWOOD, start),
        Scenario::Ch2Canopy(region, start) => World::wild(region, start),
        Scenario::Ch2Quiet(region, start) => {
            let mut w = World::wild(region, start);
            w.enemies.clear();
            w
        }
        Scenario::Ch2Warden(hp) => {
            // 할배는 기록을 보고 첫 틱에 선다(`sync_keeper`) — 그때의 체력을 맡겨 둔다.
            let mut w = World::wild(crate::wild::PASS, Some('1'));
            w.keeper_hp_once = Some(hp);
            w
        }
        Scenario::Ch2Dam(start) => {
            let mut w = World::wild(crate::wild::DAM, start);
            // 콩이 디딤돌 줄: 말린 콩이(`g`)와 겹치지 않게 한 칸 서쪽에 선다.
            if start == Some(crate::lore::KONGI_STEP) {
                w.player.pos.x -= 24.0;
                w.player.prev_pos = w.player.pos;
            }
            w
        }
        Scenario::Ch2Ferry(start) => World::wild(crate::wild::FERRY, start),
        Scenario::Ch2Drift => World::wild(crate::wild::DRIFT, None),
        Scenario::Ch2IsleDawn => {
            let mut w = World::wild(crate::wild::FERRY, Some('3'));
            let mut last = None;
            if let Some(sp) = w.seeps.as_mut() {
                let n = sp.holes.len();
                for (i, h) in sp.holes.iter_mut().enumerate() {
                    h.fill = crate::tuning::SEEP_FILL - u8::from(i + 1 == n);
                    // 자리를 보는 줄이다: 남은 구멍도 한동안 조용하다(물것·물기둥 없음).
                    h.spawn_at = 120.0;
                    h.gush_in = 120.0;
                    last = Some(h.at);
                }
                sp.clock = Some(0.0);
            }
            if let Some(at) = last {
                let at = at + vec2(0.0, -14.0);
                w.player.pos = at;
                w.player.prev_pos = at;
                w.player.facing = vec2(0.0, 1.0);
                w.snap_cam();
            }
            w
        }
        Scenario::Ch2Stork(half) => ch2_stork(half),
        Scenario::Ch2Together(full) => ch2_together(full),
        Scenario::Ch2KongiTogether => ch2_kongi_together(),
        Scenario::Ch2SusuTogether => ch2_susu_together(),
        Scenario::Ch2DotoTogether => ch2_doto_together(),
        Scenario::Ch2Hands => ch2_hands(),
        Scenario::Ch2DaruHalf => ch2_daru_half(),
        Scenario::Ch2DaruGate => {
            let mut w = ch2_daru_half();
            for e in w.enemies.iter_mut().filter(|e| e.kind == Kind::Beaver) {
                e.hp = 1;
                e.spent = true;
                e.roused = false;
            }
            w
        }
        Scenario::Ch2Pillar => {
            let mut w = World::wild(crate::wild::DAM, Some('j'));
            let at = crate::map::cell_center(7, 13);
            w.player.pos = at;
            w.player.prev_pos = at;
            w.player.facing = vec2(0.0, -1.0);
            w.snap_cam();
            w
        }
        Scenario::Ch2Trailhead | Scenario::Ch2Verge => {
            let mut w = if s == Scenario::Ch2Verge {
                World::wild(crate::wild::VERGE, Some('1'))
            } else {
                World::wild(crate::wild::TRAILHEAD, Some('2'))
            };
            // 지도에서 마을로 걸어 들어갈 때의 마을 모습(개발 줄은 기록을 모른다 — 뿌리 문만 열린 마을).
            w.adv.left_village = Some(crate::village::State {
                root_door: true,
                ..Default::default()
            });
            w
        }
        Scenario::WallDizzy => wall_dizzy(),
        Scenario::DialogueCheck | Scenario::LabScreen => World::empty(),
        Scenario::Breakables => breakables(),
        Scenario::Gear => gear(),
        Scenario::BossHalf(kind) => boss_half(kind),
        Scenario::MumuArena(half) => mumu_arena(half),
        Scenario::AllSpecies => all_species(),
        Scenario::NewMobs | Scenario::DotoMobs => new_mobs(),
        Scenario::WaterMobs => water_mobs(),
        Scenario::Loot => loot(),
        Scenario::Chargers(n) => chargers(n),
        Scenario::Shooters(n) => shooters(n),
        Scenario::InBiome(Biome::Water) => {
            let mut w = water_arena();
            for (i, k) in [Kind::Crayfish, Kind::Strider, Kind::Toad]
                .into_iter()
                .enumerate()
            {
                let p = spawn_point(&w, i);
                w.spawn_mob(k, p);
            }
            w
        }
        Scenario::InBiome(b) => {
            let mut w = build(Scenario::OneEach);
            w.biome = b;
            w
        }
        Scenario::OneEach => one_each(),
        Scenario::FromWave(n) => from_wave(n),
    }
}

/// 시나리오 `Scenario::Boss`의 월드(0248 R29: `build`의 갈래를 함수로).
fn boss_glade() -> World {
    let mut w = World::field();
    w.open_glade();
    if let Some(g) = w.adv.glade {
        w.player.pos = vec2(g.center().x, g.y - 40.0);
        w.player.prev_pos = w.player.pos;
    }
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Momo(_) | Scenario::Doto | Scenario::Kongi | Scenario::Clover | Scenario::Mumu`의 월드(0248 R29: `build`의 갈래를 함수로).
fn road_boss(s: Scenario) -> World {
    let doto = s == Scenario::Doto;
    let stage = match s {
        Scenario::Doto => 2,
        Scenario::Kongi | Scenario::Clover => crate::tuning::FINAL_STAGE,
        Scenario::Mumu => crate::tuning::SIDE_STAGE,
        _ => 1,
    };
    let mut w = World::camp_start(stage);
    w.inv.seeds = 40;
    w.adv.events.clear();
    w.story.seed(crate::world::StorySeed {
        momo_fight: matches!(s, Scenario::Momo(_)),
        momo_wins: if let Scenario::Momo(wins) = s {
            wins
        } else {
            0
        },
        doto_fight: doto,
        kongi_fight: s == Scenario::Kongi,
        clover_fight: s == Scenario::Clover,
        mumu_fight: s == Scenario::Mumu,
        warren_open: s == Scenario::Clover,
        side_open: s == Scenario::Mumu,
        ..Default::default()
    });
    if s == Scenario::Clover {
        w.reroll_route();
        w.enter_route_warren_now();
    } else {
        w.enter_route_boss_now();
    }
    // 끝방 문 안쪽에 바로 선다(들어서면 잠기고 모모가 말한다).
    let boss = w.adv.dungeon.as_ref().and_then(|d| {
        d.rooms
            .iter()
            .find(|r| r.kind == crate::dungeon::RoomKind::Boss)
            .map(|r| r.interior().center())
    });
    if let Some(c) = boss {
        w.player.pos = c + vec2(0.0, 40.0);
        w.player.prev_pos = w.player.pos;
        w.snap_cam();
    }
    w
}

/// 시나리오 `Scenario::LastRootlet`의 월드(0248 R29: `build`의 갈래를 함수로).
fn last_rootlet() -> World {
    let mut w = World::camp_start(1);
    w.adv.events.clear();
    w.adv.falls = crate::tuning::RUN_LIVES - 1;
    w.player.hp = 1;
    let at = w.player.pos + vec2(26.0, 0.0);
    w.spawn_mob(Kind::FieldMouse, at);
    w
}

/// 개발 "부탁 물건"이 놓는 물건(`quests::ALL` 번호).
const QUEST_ITEM_SHOWN: u8 = crate::quests::MOMO as u8;

/// 시나리오 `Scenario::Spring`의 월드(0248 R29: `build`의 갈래를 함수로).
fn spring() -> World {
    let mut w = World::camp_start(1);
    w.adv.events.clear();
    w.enter_route_spring_now();
    // 샘 방(쉼방) 문 안쪽에, 체력은 반으로.
    let rest = w.adv.dungeon.as_ref().and_then(|d| {
        d.rooms
            .iter()
            .find(|r| r.kind == crate::dungeon::RoomKind::Rest)
            .map(|r| r.interior().center())
    });
    if let Some(c) = rest {
        w.player.pos = c + vec2(0.0, 48.0);
        w.player.prev_pos = w.player.pos;
        w.snap_cam();
    }
    w.player.hp = (w.player.stats.max_hp / 2).max(1);
    w
}

/// 시나리오 `Scenario::Rooms(_)`의 월드(0257): 시작방 옆 싸움방 하나를 그 짜임으로 고치고, 그 문 앞에 선다.
fn rooms(i: u8) -> World {
    use crate::dungeon::{Bounty, Encounter, RoomKind, DIRS};
    let mut w = World::field();
    // 같은 굴로(헤드리스 스크린숏을 다시 찍을 수 있게).
    w.adv.seed = 0x0257;
    w.enter_dungeon_now();
    let (enc, bounty) = [
        (Encounter::Waves, Bounty::Seeds),
        (Encounter::Ambush, Bounty::Gift),
        (Encounter::Hold, Bounty::Glowbugs),
    ][i.min(2) as usize];
    let d = w.adv.dungeon.as_mut().expect("굴");
    let s = d.start;
    let links = d.room(s).map_or([false; 4], |r| r.links);
    let k = (0..4)
        .filter(|&k| links[k])
        .max_by_key(|&k| {
            let at = (s.0 + DIRS[k].0, s.1 + DIRS[k].1);
            d.room(at).is_some_and(|r| r.kind == RoomKind::Combat)
        })
        .unwrap_or(0);
    let at = (s.0 + DIRS[k].0, s.1 + DIRS[k].1);
    if let Some(r) = d.room_mut(at) {
        r.kind = RoomKind::Combat;
        r.encounter = enc;
        r.bounty = Some(bounty);
        if r.reserve.is_empty() {
            r.reserve = vec![r.enemies.clone()];
        }
    }
    let c = crate::dungeon::room_rect(s).center();
    // 옆문은 6·7줄 사이(방 가운데보다 반 칸 아래)라 그 높이에.
    w.player.pos = c
        + vec2(DIRS[k].0 as f32, DIRS[k].1 as f32) * 48.0
        + vec2(0.0, 16.0 * DIRS[k].0.abs() as f32);
    w.player.prev_pos = w.player.pos;
    w
}

/// 시나리오 `Scenario::Hall(_)`의 월드(0248 R29: `build`의 갈래를 함수로).
fn hall() -> World {
    let mut w = World::camp_start(2);
    w.adv.events.clear();
    w.enter_route_hall_now(2);
    w.juice.toast = None;
    w
}

/// 시나리오 `Scenario::DenMap`의 월드(0315): 보통 굴의 시작방, 문 둘 너머까지의 방은 이미 비운 것으로 — 지도에 가 본 방·
/// 문 너머 윤곽·보상 점이 함께 보인다.
fn den_map() -> World {
    use crate::dungeon::DIRS;
    let mut w = World::field();
    w.enter_dungeon_now();
    if let Some(d) = w.adv.dungeon.as_mut() {
        let mut ring = vec![d.start];
        let mut seen = ring.clone();
        for _ in 0..2 {
            let mut next = vec![];
            for at in &ring {
                let links = d.room(*at).map_or([false; 4], |r| r.links);
                for (k, (dx, dy)) in DIRS.iter().enumerate() {
                    let n = (at.0 + dx, at.1 + dy);
                    if links[k] && !seen.contains(&n) {
                        seen.push(n);
                        next.push(n);
                    }
                }
            }
            ring = next;
        }
        for at in seen {
            // 넓은 방은 벽을 튼 칸들도 같이(함께 비워진다).
            for cell in d.group(at) {
                if let Some(r) = d.room_mut(cell) {
                    r.visited = true;
                    r.cleared = true;
                    r.enemies.clear();
                    r.reserve.clear();
                }
            }
        }
    }
    w
}

/// 시나리오 `Scenario::DenGates`의 월드(0317): 시작방에 가운데를 벗어난 두 칸 문과 넓게 튼 문이 다 있는 굴을 찾아 들어간다.
/// 방은 모두 비워 두어(가 본 것은 아니다 — 지도는 걸으며 열린다) 문과 문 너머만 본다.
fn den_gates() -> World {
    use crate::dungeon::{generate, Gate, Params};
    let mut w = World::field();
    let fits = |seed: u64| {
        // `build_dungeon`이 굴을 지을 때 쓰는 씨앗과 같은 값.
        let (d, _) = generate(
            seed.wrapping_add(0x9E37_79B9),
            &Params::classic(w.adv.depth),
        );
        // 위쪽 문은 넓게 튼 것, 옆문 하나는 가운데에서 두 칸 넘게 옮겨진 두 칸 문.
        d.room(d.start).is_some_and(|r| {
            r.links[0]
                && r.gates[0].len > 2
                && [1, 3].iter().any(|&k| {
                    let g = r.gates[k];
                    r.links[k] && g.len == 2 && g.at.abs_diff(Gate::mid(k).at) >= 2
                })
        })
    };
    w.adv.seed = (1..400).find(|&s| fits(s)).unwrap_or(1);
    w.enter_dungeon_now();
    if let Some(d) = w.adv.dungeon.as_mut() {
        for r in &mut d.rooms {
            r.cleared = true;
            r.enemies.clear();
            r.reserve.clear();
        }
    }
    w
}

/// 시나리오 `Scenario::DenPassage`의 월드(0318): 시작방과 맞닿은 방이 통로인 굴을 찾아 들어간다(싸움은 그대로 — 통로 뒤의 박자를 본다).
fn den_passage() -> World {
    use crate::dungeon::{generate, Params, RoomKind, DIRS};
    let mut w = World::field();
    let fits = |seed: u64| {
        let (d, _) = generate(
            seed.wrapping_add(0x9E37_79B9),
            &Params::classic(w.adv.depth),
        );
        d.room(d.start).is_some_and(|r| {
            (0..4).any(|k| {
                r.links[k]
                    && d.room((r.at.0 + DIRS[k].0, r.at.1 + DIRS[k].1))
                        .is_some_and(|n| n.kind == RoomKind::Passage)
            })
        })
    };
    w.adv.seed = (1..400).find(|&s| fits(s)).unwrap_or(1);
    w.enter_dungeon_now();
    w
}

/// 시나리오 `Scenario::DenEnd`의 월드(0323): 길이 갈리는(`forked`)·다음 굴이 하나뿐인 길 칸의 보통 굴로 들어가, 적을 치운 끝방의 문 안쪽에 선다.
fn den_end(forked: bool) -> World {
    use crate::route::{NodeKind, Route, CHOICE_LAYERS};
    let mut w = World::camp_start(1);
    w.adv.events.clear();
    // 같은 빌드는 같은 굴: 길과 굴의 씨앗을 고정한다(그런 칸이 있는 첫 씨앗).
    let pick = |r: &Route| {
        (0..CHOICE_LAYERS)
            .flat_map(|l| (0..r.layers[l].len()).map(move |i| (l, i)))
            .find(|&at| {
                let n = r.node(at);
                n.kind == NodeKind::Burrow && (n.next.len() >= 2) == forked
            })
    };
    let found = (1..200u64)
        .map(|seed| Route::generate(seed, 1, false))
        .find_map(|r| pick(&r).map(|at| (r, at)));
    let Some((mut route, at)) = found else {
        return w;
    };
    route.at = Some(at);
    w.adv.route = Some(route);
    w.adv.seed = 0x0323;
    w.enter_route_node_now();
    if let Some(d) = w.adv.dungeon.as_mut() {
        for r in &mut d.rooms {
            r.enemies.clear();
            r.reserve.clear();
        }
    }
    let spot = w.adv.dungeon.as_ref().and_then(|d| {
        let end = d
            .rooms
            .iter()
            .find(|r| r.kind == crate::dungeon::RoomKind::Boss)?;
        let door = end.door_pos((0..4).find(|&k| end.links[k])?);
        let c = end.rect().center();
        Some((end.at, door + (c - door).normalize_or_zero() * 44.0))
    });
    if let Some((room, p)) = spot {
        w.adv.current_room = room;
        w.player.pos = p;
        w.player.prev_pos = p;
        w.snap_cam();
    }
    w
}

/// 시나리오 `Scenario::DenBig`의 월드(0320): 첫 길의 보통 굴을 넓은 방이 `cells`칸으로 자랄 때까지 다시 지어 그 방 안에 선다.
/// 같은 빌드는 같은 굴(길과 굴의 씨앗을 고정).
fn den_big(cells: usize) -> World {
    use crate::dungeon::DIRS;
    let mut w = World::camp_start_seeded(0x0320);
    w.adv.events.clear();
    w.enter_route_hall_now(cells);
    w.juice.toast = None;
    // 방 한가운데가 아니라 바깥 문턱에서: 걸어 들어가며 방이 열리는 것부터 본다(문턱은 아직 잠그는 안쪽이 아니다).
    let door = w.adv.dungeon.as_ref().and_then(|d| {
        d.group(w.adv.current_room).into_iter().find_map(|c| {
            let r = d.room(c)?;
            let k = (0..4).find(|&k| r.links[k] && !r.hall.to(k))?;
            Some((
                c,
                r.door_pos(k) - vec2(DIRS[k].0 as f32, DIRS[k].1 as f32) * 2.0,
            ))
        })
    });
    if let Some((at, p)) = door {
        w.adv.current_room = at;
        w.player.pos = p;
        w.player.prev_pos = p;
        w.snap_cam();
    }
    w
}

/// 시나리오 `Scenario::DenOpen`의 월드(0321): 첫 길의 보통 굴을 열린 싸움방이 나올 때까지 다시 지어 그 방의 문턱에 선다.
fn den_open() -> World {
    use crate::dungeon::DIRS;
    let mut w = World::camp_start_seeded(0x0321);
    w.adv.events.clear();
    // 쫓아오는 것이 잘 보이는 굴: 열린 싸움방의 무리가 셋 넘고 빨리 걷는 종이 있다.
    for _ in 0..40 {
        w.enter_route_open_now();
        let lively = w.adv.dungeon.as_ref().is_some_and(|d| {
            d.rooms.iter().any(|r| {
                r.open
                    && r.enemies.len() >= 3
                    && r.enemies.iter().any(|(k, _)| k.species().speed >= 45.0)
            })
        });
        if lively {
            break;
        }
    }
    w.juice.toast = None;
    // 시작방 쪽 문(들어온 길 — 그 너머는 이미 비운 방이라 물러서며 쫓기는 것을 본다)의 문턱에서.
    let door = w.adv.dungeon.as_ref().and_then(|d| {
        let r = d.rooms.iter().find(|r| r.open)?;
        let k = (0..4).filter(|&k| r.links[k]).min_by_key(|&k| {
            let n = (r.at.0 + DIRS[k].0, r.at.1 + DIRS[k].1);
            d.room(n).map_or(usize::MAX, |q| q.enemies.len())
        })?;
        Some((
            r.at,
            r.door_pos(k) - vec2(DIRS[k].0 as f32, DIRS[k].1 as f32) * 2.0,
        ))
    });
    if let Some((at, p)) = door {
        w.adv.current_room = at;
        w.player.pos = p;
        w.player.prev_pos = p;
        w.snap_cam();
    }
    w
}

/// 시나리오 `Scenario::Exit`의 월드(0248 R29: `build`의 갈래를 함수로).
fn exit() -> World {
    let mut w = World::camp_start(1);
    w.adv.events.clear();
    w.enter_route_boss_now();
    // 끝방의 적을 비운다: 들어서면 바로 클리어 → 출구.
    if let Some(d) = w.adv.dungeon.as_mut() {
        for r in &mut d.rooms {
            r.enemies.clear();
        }
    }
    let boss = w.adv.dungeon.as_ref().and_then(|d| {
        d.rooms
            .iter()
            .find(|r| r.kind == crate::dungeon::RoomKind::Boss)
            .map(|r| r.interior().center())
    });
    if let Some(c) = boss {
        w.player.pos = c + vec2(0.0, 40.0);
        w.player.prev_pos = w.player.pos;
        w.snap_cam();
    }
    w
}

/// 시나리오 `Scenario::Camp`의 월드(0248 R29: `build`의 갈래를 함수로).
fn camp() -> World {
    let mut w = World::camp_start(1);
    w.inv.seeds = 40;
    // 첫 쉼터 안내 컷씬은 건너뛴다(바로 확인).
    w.adv.events.clear();
    w
}

/// 시나리오 `Scenario::AllClaws`의 월드(0248 R29: `build`의 갈래를 함수로).
fn all_claws() -> World {
    let mut w = World::empty();
    let c = w.room.center();
    for (i, dy) in [-20.0, 0.0, 20.0].into_iter().enumerate() {
        w.spawn_mob(Kind::Dummy, c + vec2(60.0 + i as f32 * 12.0, dy));
    }
    for e in &mut w.enemies {
        e.max_hp = 999;
        e.hp = 999;
    }
    w.player.pos = c - vec2(40.0, 0.0);
    w
}

/// 시나리오 `Scenario::LabRange`(0269): 맞는 근원마다 하나씩 — 같은 상황을 되풀이해 Lab 값을 비교한다.
fn lab_range() -> World {
    let mut w = World::empty();
    w.biome = Biome::Deep;
    let c = w.room.center();
    w.spawn_mob(Kind::FieldMouse, c + vec2(70.0, -30.0));
    w.spawn_mob(Kind::Toad, c + vec2(80.0, 25.0));
    w.spawn_mob(Kind::SporeCap, c + vec2(20.0, 40.0));
    for i in 0..3 {
        w.room.thorns.push(c + vec2(-70.0, -10.0 + i as f32 * 10.0));
    }
    w.player.pos = c - vec2(30.0, 0.0);
    w
}

/// 시나리오 `Scenario::Ch2Wild`: 2장 지역 지도(`wild::HILL`)의 월드 + 바람 고리 안쪽 잔잔한 자리에 산딸기 하나(들어갈 까닭).
fn ch2_wild(start: Option<char>) -> World {
    let mut w = World::wild(crate::wild::HILL, start);
    w.loot.push(Loot::place(
        LootKind::Berry,
        crate::map::cell_center(34, 15),
    ));
    if start != Some('3') {
        w.player.hp = (w.player.hp - 1).max(1); // 산딸기를 주울 수 있게(지키기 줄은 온 체력으로)
    }
    w
}

/// 시나리오 `Scenario::Ch2Full`(2장 P3): 햇볕 언덕 한 장 + 바람 고리 안쪽 잔잔한 자리에 산딸기 하나.
fn ch2_full(start: Option<char>) -> World {
    let mut w = World::wild(crate::wild::HILL_FULL, start);
    w.loot.push(Loot::place(
        LootKind::Berry,
        crate::map::cell_center(66, 29),
    ));
    w
}

/// 시나리오 `Scenario::Ch2Together`(2장 T3): 햇볕 언덕 어귀 아래 빈터, 곁에 모모(동행), 자는 들쥐 넷(다가가면 깬다).
fn ch2_together(full: bool) -> World {
    use crate::map::cell_center;
    let mut w = World::wild(crate::wild::HILL, None);
    w.enemies.clear();
    let at = cell_center(8, 22);
    w.player.pos = at;
    w.player.prev_pos = at;
    w.npc.as_mut().unwrap().pos = at + vec2(-24.0, 4.0);
    w.companion = Some(crate::wild::Companion::new(
        crate::world::Who::Momo,
        crate::wild::Companion::post(at, vec2(1.0, 0.0)),
    ));
    // 들판의 보이는 적처럼 자는 채로(가까이 가면 깬다 — 시작하자마자 덤비지 않게).
    for (x, y) in [(15, 21), (16, 23), (17, 22), (15, 23)] {
        let pos = cell_center(x, y);
        let mut e = Enemy::new(Kind::FieldMouse, pos);
        e.asleep = true;
        e.leash = Some(crate::wild::Leash::new(pos, e.hp));
        w.enemies.push(e);
    }
    if full {
        w.hand.fill = 1.0;
    }
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2KongiTogether`(0378): 둑 밑 `P`, 곁에 콩이(동행), 동쪽으로 자는 것 넷(하나는 줄 밖), 손 칸 가득.
fn ch2_kongi_together() -> World {
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    let at = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(crate::wild::Companion::new(
        crate::world::Who::Kongi,
        crate::wild::Companion::post(at, vec2(1.0, 0.0)),
    ));
    for (d, kind) in [
        (vec2(84.0, 0.0), Kind::FieldMouse),
        (vec2(108.0, 2.0), Kind::Crayfish),
        (vec2(132.0, -2.0), Kind::FieldMouse),
        (vec2(104.0, 40.0), Kind::FieldMouse),
    ] {
        let pos = at + d;
        let mut e = Enemy::new(kind, pos);
        e.asleep = true;
        e.leash = Some(crate::wild::Leash::new(pos, e.hp));
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2SusuTogether`(0408, 시험대): 둑 밑 `P`, 곁에 수수(동행), 동쪽 줄 위에 자는 것 셋 + 줄 밖 하나,
/// 손 칸 가득 — 줄 당기기가 셋을 끌어 뒤집는 것을 한 화면에서.
fn ch2_susu_together() -> World {
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    let at = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(crate::wild::Companion::new(
        crate::world::Who::Susu,
        crate::wild::Companion::post(at, vec2(1.0, 0.0)),
    ));
    for (d, kind) in [
        (vec2(44.0, 0.0), Kind::FieldMouse),
        (vec2(74.0, 3.0), Kind::Longhorn),
        (vec2(104.0, -3.0), Kind::FieldMouse),
        (vec2(74.0, 40.0), Kind::FieldMouse),
    ] {
        let pos = at + d;
        let mut e = Enemy::new(kind, pos);
        e.asleep = true;
        e.leash = Some(crate::wild::Leash::new(pos, e.hp));
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2DotoTogether`(0421, 시험대): 둑 밑 `P`, 곁에 도토(동행), 동쪽 부채꼴에 자는 것 셋 + 등 뒤 하나,
/// 손 칸 가득 — 쪼개 치기의 부채꼴을 한 화면에서.
fn ch2_doto_together() -> World {
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    let at = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    w.companion = Some(crate::wild::Companion::new(
        crate::world::Who::Doto,
        crate::wild::Companion::post(at, vec2(1.0, 0.0)),
    ));
    for d in [
        vec2(48.0, 0.0),
        vec2(56.0, -36.0),
        vec2(56.0, 38.0),
        vec2(-48.0, 0.0),
    ] {
        let pos = at + d;
        let mut e = Enemy::new(Kind::FieldMouse, pos);
        e.asleep = true;
        e.leash = Some(crate::wild::Leash::new(pos, e.hp));
        w.enemies.push(e);
    }
    w.hand.fill = 1.0;
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2Hands`(0471, 시험대): 둑 밑 `P`에 혼자, 손 칸 가득. 둘레와 동쪽 줄에 체력을 올린 자는 들쥐 여섯 —
/// 네 이웃의 손을 가방에서 바꿔 끼며 견준다.
fn ch2_hands() -> World {
    let mut w = World::wild(crate::wild::DAM, Some('P'));
    w.enemies.clear();
    let at = w.player.pos;
    w.player.facing = vec2(1.0, 0.0);
    for d in [
        vec2(36.0, 0.0),
        vec2(56.0, -26.0),
        vec2(56.0, 28.0),
        vec2(76.0, 3.0),
        vec2(104.0, -3.0),
        vec2(-40.0, 0.0),
    ] {
        let pos = at + d;
        let mut e = Enemy::new(Kind::FieldMouse, pos);
        e.hp = 12;
        e.max_hp = 12;
        e.asleep = true;
        e.leash = Some(crate::wild::Leash::new(pos, e.hp));
        w.enemies.push(e);
    }
    // 네 손을 천천히 견주는 자리라 다치지 않는다.
    w.no_damage = true;
    w.hand.fill = 1.0;
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2DaruHalf`(0373): 둑 위 마당 남쪽 어귀(둑마루 서쪽 칸)에 서고, 다루는 집 앞 제 자리에서
/// 반 아래 체력으로 깨어 있다 — 첫 틱에 물이 차오르기 시작한다(`World::lodge_tick`).
fn ch2_daru_half() -> World {
    let mut w = World::wild(crate::wild::DAM, Some('j'));
    let Some(k) = w.keeper else {
        return w;
    };
    w.enemies.retain(|e| e.kind != Kind::Beaver);
    let mut e = Enemy::new(Kind::Beaver, k.at);
    // 매듭을 먼저 건다(나중에 걸리면 체력이 다시 찬다).
    e.apply_knots(w.knots, w.tell_mul);
    e.hp = e.max_hp / 2 - 1;
    e.roused = true;
    e.facing = vec2(0.0, 1.0);
    w.enemies.push(e);
    let at = crate::map::cell_center(15, 16);
    w.player.pos = at;
    w.player.prev_pos = at;
    w.player.facing = vec2(1.0, -1.0).normalize();
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Ch2Stork`(2장 P4): 황새 두두의 싸움터 + 가장자리 가시덤불(벽 안쪽 둘레, 시작 자리 곁은 비운다).
/// 황새는 `7`에 깨어 있는 채로, 둥지 곁 `8`이 가지를 붙잡으러 가는 자리(`Enemy::guard`). `half`면 체력 반에서.
fn ch2_stork(half: bool) -> World {
    use crate::wild::{Yard, NEST_MARK, REGIONS, STORK_MARK, STORK_YARD};
    let mut w = World::wild(STORK_YARD, None);
    w.npc = None;
    // 이 시험 줄은 황새를 손으로 세운다(언덕의 외나무 마루는 기록대로 세운다 — `World::sync_keeper`, 0349).
    w.keeper = None;
    let p = crate::map::parse(REGIONS[STORK_YARD].rows);
    let mark = |m: char| p.marks.iter().find(|(c, _)| *c == m).map(|(_, at)| *at);
    let g = w.room.grid.as_ref().expect("싸움터 격자");
    let (gw, gh) = (g.w, g.h);
    let start = w.player.pos;
    let mut thorns = Vec::new();
    for y in 1..gh - 1 {
        for x in 1..gw - 1 {
            let ring = x == 1 || y == 1 || x == gw - 2 || y == gh - 2;
            let c = crate::map::cell_center(x, y);
            if ring && g.get(x, y) == crate::map::Cell::Floor && c.distance(start) > 40.0 {
                thorns.push(c);
            }
        }
    }
    w.room.thorns = thorns;
    let at = mark(STORK_MARK).expect("황새 자리");
    let mut e = Enemy::new(Kind::Stork, at);
    e.guard = mark(NEST_MARK);
    e.wake_delay = 1.0;
    if half {
        e.knotted = true; // 첫 틱의 매듭 배율이 체력을 다시 채우지 않게(무무의 반 줄과 같다).
        e.hp = e.max_hp / 2;
    }
    w.enemies.push(e);
    w.yard = Some(Yard::default());
    w.player.facing = vec2(0.0, -1.0);
    w
}

/// 시나리오 `Scenario::Ch2Heights`(2장 T2): 단 0 들판(아래)·단 1 둔덕(왼쪽 위)·단 2 마루(가운데 위).
/// 둔덕 남쪽 옆면(9줄) 가운데 비탈 하나, 마루 남쪽 옆면 가운데 비탈 하나. 턱은 둔덕 남쪽(5칸)·동쪽(3칸), 마루 남쪽(3칸).
/// 옆면은 그냥 벽 칸이다 — 굽기가 3/4 벼랑을 그리고 충돌도 그대로(`docs/chapter-2/plan.md` T2).
fn ch2_heights() -> World {
    use crate::adventure::Place;
    use crate::heights::Heights;
    use crate::room::Room;
    #[rustfmt::skip]
    const MAP: [&str; 20] = [
        "##############################",
        "##############################",
        "#..c..........#.....c.##.....#",
        "#.............#.......##.....#",
        "#.............#.......##.....#",
        "#..............##...##.#..c..#",
        "#..........P...........#.....#",
        "#......................#.....#",
        "#......................#.....#",
        "###########...##########.....#",
        "#............................#",
        "#............................#",
        "#...............R........T...#",
        "#.......c....................#",
        "#............................#",
        "#...................c........#",
        "#...R........................#",
        "#............................#",
        "#............................#",
        "##############################",
    ];
    // 높이 층: `-` 단 1, `=` 단 2, `/` 비탈(낮은 쪽 단 + 위 단), `v` 턱(높은 쪽 끝 — 옆면 너머로 내려선다), 그 밖은 단 0.
    #[rustfmt::skip]
    const LV: [&str; 20] = [
        "##############################",
        "##############################",
        "#-------------#=======##.....#",
        "#-------------#=======##.....#",
        "#-------------#=v===v=##.....#",
        "#--------------##///##-#.....#",
        "#---------------------v#.....#",
        "#---------------------v#.....#",
        "#vvvvvvvvv-----vvvvvvvv#.....#",
        "###########///##########.....#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "#............................#",
        "##############################",
    ];
    let p = crate::map::parse(&MAP);
    let heights = Heights::parse(&LV, &p.grid);
    let mut w = World::empty();
    w.room = Room::from_grid(p.grid, p.props, p.spawn_points);
    w.room.heights = Some(heights);
    w.room.cliff = crate::terrain::Cliff::Wild;
    for (kind, pos) in p.enemies {
        let mut e = Enemy::new(kind, pos);
        e.asleep = true;
        w.enemies.push(e);
    }
    w.player.pos = p.start;
    w.player.prev_pos = p.start;
    w.adv.place = Place::Wild;
    w.adv.home = Place::Wild;
    w.adv.save_pos = p.start;
    w.adv.entrance_pos = p.start;
    w.biome = Biome::Meadow;
    w.adv.shown_biome = Some(Biome::Meadow);
    w.snap_cam();
    w
}

/// "확인: 강타·벽·어질어질": 위쪽 벽 곁에 오래 어질어질한 들쥐 셋, 플레이어는 그 아래에서 위를 본다.
fn wall_dizzy() -> World {
    let mut w = World::empty();
    let c = w.room.center();
    let top = w.room.inner.y + 26.0;
    for i in 0..3 {
        let at = vec2(c.x - 40.0 + 40.0 * i as f32, top);
        w.spawn_mob(Kind::FieldMouse, at);
    }
    for e in w.enemies.iter_mut() {
        e.asleep = false;
        e.state = crate::enemy::State::Stunned { time: 30.0 };
    }
    w.player.pos = vec2(c.x, top + 34.0);
    w.player.prev_pos = w.player.pos;
    w.player.facing = vec2(0.0, -1.0);
    w.snap_cam();
    w
}

/// 시나리오 `Scenario::Breakables`의 월드(0248 R29: `build`의 갈래를 함수로).
fn breakables() -> World {
    use crate::room::{Breakable, Prop, PropKind};
    let mut w = World::empty();
    let c = w.player.pos;
    for (i, b) in [
        Breakable::Mound,
        Breakable::Gall,
        Breakable::RockPile,
        Breakable::SilkBall,
        Breakable::RiverStone,
        Breakable::Vine,
    ]
    .into_iter()
    .enumerate()
    {
        // 플레이어 아래 줄(위 줄은 빈 방의 나무가 흙더미를 가렸다).
        let at = c + vec2(-48.0 + 32.0 * i as f32, 36.0);
        w.room.add_prop(Prop {
            rect: Rect::new(at.x - 8.0, at.y - 8.0, 16.0, 16.0),
            kind: PropKind::Breakable(b),
        });
    }
    w
}

/// 시나리오 `Scenario::Gear`의 월드(0248 R29: `build`의 갈래를 함수로).
fn gear() -> World {
    let mut w = build(Scenario::Chargers(2));
    w.inv.bag.berries = 3;
    w.inv.bag.worms = 2;
    w.player.sp = crate::tuning::SP_MAX;
    w.player.hp = 3;
    w.loot.push(Loot::place(
        LootKind::RootHeart,
        w.room.center() + vec2(-40.0, 30.0),
    ));
    w
}

/// 시나리오 `Scenario::BossHalf(kind)`의 월드(0248 R29: `build`의 갈래를 함수로).
fn boss_half(kind: Kind) -> World {
    let mut w = World::empty();
    let c = w.room.center();
    let mut e = Enemy::new(kind, c - vec2(0.0, 30.0));
    e.wake_delay = 1.0;
    e.knotted = true; // 실뜨기가 체력을 다시 채우지 않게(개발 확인용)
    e.hp = e.max_hp / 2;
    w.enemies.push(e);
    w.player.pos = c + vec2(0.0, 44.0);
    w.player.prev_pos = w.player.pos;
    w.player.facing = vec2(0.0, -1.0);
    w
}

/// 물길 굴 아레나(0275): 실제 굴처럼 격자 방이라 지형 굽기가 물가·물빛을 그린다(격자 없는 아레나는 물이 네모 칸으로만 보였다,
/// 사장 2026-11-04 "자연스럽게 할 수 있던 거잖아"). 위 벽 틈에서 솟아 구불구불 내려가는 두 칸 너비 물줄기 하나 +
/// 모양이 고르지 않은 웅덩이 둘 + 바위 둘. 싸움 시나리오(잡몹·무무)가 이 위에 적을 놓는다.
fn water_arena() -> World {
    use crate::map::{cell_center, Cell, Grid};
    let (gw, gh) = (20usize, 12usize);
    let mut g = Grid::filled(gw, gh, Cell::Floor);
    for x in 0..gw {
        g.set(x, 0, Cell::Wall);
        g.set(x, gh - 1, Cell::Wall);
    }
    for y in 0..gh {
        g.set(0, y, Cell::Wall);
        g.set(gw - 1, y, Cell::Wall);
    }
    for (x, y) in [(15, 3), (16, 3), (3, 8)] {
        g.set(x, y, Cell::Wall);
    }
    // 물줄기의 가운데 줄(흐르는 차례). 칸마다 흐르는 쪽 = 다음 칸 쪽, 마지막 칸은 앞 칸의 쪽.
    let path: [(usize, usize); 17] = [
        (6, 1),
        (6, 2),
        (6, 3),
        (7, 3),
        (7, 4),
        (7, 5),
        (8, 5),
        (9, 5),
        (10, 5),
        (10, 6),
        (11, 6),
        (12, 6),
        (12, 7),
        (13, 7),
        (13, 8),
        (13, 9),
        (13, 10),
    ];
    let mut cells: Vec<((usize, usize), Vec2)> = Vec::new();
    for (i, &(x, y)) in path.iter().enumerate() {
        let (nx, ny) = path
            .get(i + 1)
            .copied()
            .unwrap_or_else(|| (2 * x - path[i - 1].0, 2 * y - path[i - 1].1));
        let dir = vec2(nx as f32 - x as f32, ny as f32 - y as f32);
        // 두 칸 너비: 흐름에 수직으로 한 칸(세로 흐름 → 오른쪽, 가로 흐름 → 아래).
        let side = if dir.y != 0.0 { (x + 1, y) } else { (x, y + 1) };
        for c in [(x, y), side] {
            if g.get(c.0, c.1) == Cell::Floor && !cells.iter().any(|(k, _)| *k == c) {
                cells.push((c, dir));
            }
        }
    }
    // 오른쪽 웅덩이는 물줄기와 한 칸 넘게 띄운다(붙으면 한 물로 굽혀 보인다 — 굴의 `pool_patches`와 같은 규칙).
    let pools = [
        (2, 2),
        (3, 2),
        (4, 2),
        (2, 3),
        (3, 3),
        (16, 8),
        (17, 8),
        (16, 9),
        (17, 9),
        (18, 9),
    ];
    let spawns = [(3, 5), (16, 2), (17, 5), (5, 9), (15, 6), (10, 2), (9, 9)];
    let mut w = World::new();
    w.room = crate::room::Room::from_grid(
        g,
        Vec::new(),
        spawns.iter().map(|&(x, y)| cell_center(x, y)).collect(),
    );
    w.biome = Biome::Water;
    w.room.streams = cells
        .into_iter()
        .map(|((x, y), d)| (cell_center(x, y), d))
        .collect();
    w.room.pools = pools.iter().map(|&(x, y)| cell_center(x, y)).collect();
    w.enemies.clear();
    w.player.pos = cell_center(9, 8);
    w.player.prev_pos = w.player.pos;
    w
}

/// 시나리오 `Scenario::MumuArena`의 월드(0275 P5): 물길 굴 아레나에 무무 하나.
fn mumu_arena(half: bool) -> World {
    let mut w = water_arena();
    w.enemies.clear();
    w.auto_waves = false;
    let c = w.room.center();
    let mut e = Enemy::new(Kind::Mumu, c - vec2(0.0, 30.0));
    e.wake_delay = 1.0;
    if half {
        e.knotted = true;
        e.hp = e.max_hp / 2;
    }
    w.enemies.push(e);
    w.player.pos = c + vec2(0.0, 44.0);
    w.player.prev_pos = w.player.pos;
    w.player.facing = vec2(0.0, -1.0);
    w
}

/// 시나리오 `Scenario::AllSpecies`의 월드(0248 R29: `build`의 갈래를 함수로).
fn all_species() -> World {
    let mut w = World::empty();
    let mobs = crate::species::BESTIARY
        .iter()
        .filter(|k| **k != Kind::Chief);
    for (i, k) in mobs.enumerate() {
        let p = spawn_point(&w, i);
        w.spawn_mob(*k, p);
    }
    w
}

/// 시나리오 `Scenario::NewMobs | Scenario::DotoMobs`의 월드(0248 R29: `build`의 갈래를 함수로).
fn new_mobs() -> World {
    let mut w = World::empty();
    w.biome = Biome::Deep;
    let mobs = [
        Kind::Shrew,
        Kind::Hedgehog,
        Kind::Toad,
        Kind::Bat,
        Kind::SporeCap,
    ];
    for (i, k) in mobs.into_iter().enumerate() {
        let p = spawn_point(&w, i);
        w.spawn_mob(k, p);
    }
    w
}

/// 시나리오 `Scenario::WaterMobs`의 월드(0275 P4): "환경: 물길 굴" 아레나 + 웅덩이 둘, 새 둘 + 원래 물가의 두꺼비.
fn water_mobs() -> World {
    let mut w = water_arena();
    w.auto_waves = false;
    // 젖은 강돌 둘(물길 굴의 부술 것) — 물 밖 바닥에.
    for (x, y) in [(4, 6), (16, 6)] {
        let at = vec2(x as f32 * 16.0, y as f32 * 16.0);
        w.room.add_prop(crate::room::Prop {
            rect: Rect::new(at.x, at.y, 16.0, 16.0),
            kind: crate::room::PropKind::Breakable(crate::room::Breakable::RiverStone),
        });
    }
    for (i, k) in [
        Kind::Crayfish,
        Kind::Strider,
        Kind::Toad,
        Kind::Crayfish,
        Kind::Strider,
    ]
    .into_iter()
    .enumerate()
    {
        let p = spawn_point(&w, i);
        w.spawn_mob(k, p);
    }
    w
}

/// 시나리오 `Scenario::Loot`의 월드(0248 R29: `build`의 갈래를 함수로).
fn loot() -> World {
    let mut w = World::empty();
    w.player.hp = 2;
    // 오른쪽 길목(기둥을 피해서). 오른쪽으로 걸어가면 반딧불이 끌려오고 산딸기를 밟는다.
    let c = w.room.center() + vec2(40.0, 0.0);
    for _ in 0..12 {
        w.loot
            .push(Loot::spawn(LootKind::Glowbug, c + vec2(0.0, -30.0)));
    }
    for _ in 0..2 {
        w.loot
            .push(Loot::place(LootKind::Berry, c + vec2(0.0, -2.0)));
    }
    // 왼쪽에 줍는 것 한 줄(판정 9의 "주울 수 있다" 표시를 보려고, 닿지 않는 거리).
    let left = w.room.center() - vec2(90.0, 0.0);
    for (i, k) in [
        LootKind::Berry,
        LootKind::Worm,
        LootKind::Seed,
        LootKind::RootHeart,
    ]
    .into_iter()
    .enumerate()
    {
        w.loot
            .push(Loot::place(k, left + vec2(i as f32 * 18.0, 0.0)));
    }
    // 바닥 장신구(2026-10-29): 같은 줄 앞에(플레이어 자석 거리 밖).
    w.pickups.push(crate::world::Pickup::new(
        left - vec2(20.0, 0.0),
        crate::world::Gift::Charm(0),
    ));
    // 바닥 무기(사장 2026-12-01 무기 그림): 위쪽 줄에 무기 열넷. 독 발톱 줄은 뺀다 — 무기가 아니라 Naïl의 재주가 됐고(0247)
    // 어디서도 주지 않는 자리라, 놓아 두면 "그림이 빠진 발톱"으로 보였다(사장 "발톱은 한 종류가 빠졌나?").
    // 콩이 투구 다섯이 더해져(0372) 열여덟 — 한 줄이 화면 폭을 넘지 않게 16px 간격, 가운데 맞춤.
    let real: Vec<usize> = (0..crate::equipment::WEAPONS.len())
        .filter(|&i| i != crate::equipment::VENOM_CLAW)
        .collect();
    // 2장의 지역 무기까지(0358·0452·0458·0463) 서른다섯 — 열여덟씩 두 줄로(한 줄이면 화면 폭을 넘고, 셋째 줄은 플레이어
    // 서는 자리에 닿아 시작하자마자 주웠다). 열여덟 × 16px = 288px라 320 화면 안.
    const ROW: usize = 18;
    for (row, chunk) in real.chunks(ROW).enumerate() {
        let top =
            w.room.center() + vec2(-(chunk.len() as f32 - 1.0) * 8.0, -60.0 + row as f32 * 16.0);
        for (n, &i) in chunk.iter().enumerate() {
            w.pickups.push(crate::world::Pickup::new(
                top + vec2(n as f32 * 16.0, 0.0),
                crate::world::Gift::Weapon(i),
            ));
        }
    }
    // 바닥 장신구(사장 2026-12-01 장신구 그림, 콩이 셋 0372 — 스물일곱): 아래쪽 두 줄에 번호 순서로.
    // 플레이어가 서 있는 자리에서 저절로 줍지 않게 멀리(가까우면 시작하자마자 획득 창이 뜬다), 왼쪽 아래 HUD도 피해서.
    const PER_ROW: usize = 14;
    let low = w.room.center() + vec2(-64.0, 48.0);
    for i in 0..crate::equipment::CHARMS.len() {
        w.pickups.push(crate::world::Pickup::new(
            low + vec2((i % PER_ROW) as f32 * 16.0, (i / PER_ROW) as f32 * 16.0),
            crate::world::Gift::Charm(i),
        ));
    }
    w
}

/// 시나리오 `Scenario::Chargers(n)`의 월드(0248 R29: `build`의 갈래를 함수로).
fn chargers(n: u32) -> World {
    let mut w = World::empty();
    for i in 0..n {
        let p = spawn_point(&w, i as usize);
        w.spawn_enemy(Kind::FieldMouse, p);
    }
    w
}

/// 시나리오 `Scenario::Shooters(n)`의 월드(0248 R29: `build`의 갈래를 함수로).
fn shooters(n: u32) -> World {
    let mut w = World::empty();
    for i in 0..n {
        let p = spawn_point(&w, i as usize + 1);
        w.spawn_enemy(Kind::Chipmunk, p);
    }
    w
}

/// 시나리오 `Scenario::OneEach`의 월드(0248 R29: `build`의 갈래를 함수로).
fn one_each() -> World {
    let mut w = World::empty();
    let a = spawn_point(&w, 0);
    let b = spawn_point(&w, 3);
    w.spawn_enemy(Kind::FieldMouse, a);
    w.spawn_enemy(Kind::Chipmunk, b);
    w
}

/// 시나리오 `Scenario::FromWave(n)`의 월드(0248 R29: `build`의 갈래를 함수로).
fn from_wave(n: u32) -> World {
    let mut w = World::empty();
    w.auto_waves = true;
    w.wave = n.saturating_sub(1);
    w.next_wave();
    w
}

/// 플레이어에서 먼 스폰 지점을 순서대로.
fn spawn_point(w: &World, i: usize) -> Vec2 {
    let far: Vec<Vec2> = w
        .room
        .spawn_points
        .iter()
        .copied()
        .filter(|p| (*p - w.player.pos).length() >= crate::tuning::SPAWN_MIN_DIST)
        .collect();
    far[i % far.len()]
}

/// 시나리오를 통째로 돌리는 시험(0169 R1): 소리가 큐(`sfx::Queue`)라 월드를 틱 단위로 돌릴 수 있다.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Actions;
    use crate::tuning as t;
    use macroquad::math::Vec2;

    /// 2장 T2 시험 지도(`ch2_heights`)가 설명대로다: 턱 셋 줄이 옆면 너머 낮은 단으로, 비탈 둘, 단마다 들쥐.
    /// 둔덕 남쪽 턱을 밀고 있으면 아래 들판에 내려앉고, 그 뒤로 위 단 적과는 서로 안 맞는다.
    /// 2장 이음(M2): `c2.open`인 마을의 뿌리 문 → 길머리(문에서 든 자리) → 오른쪽 끝 → 햇볕 언덕 한 장의 서쪽 어귀 →
    /// 서쪽 끝 → 길머리(바깥에서 든 자리) → 왼쪽 끝 → 마을 뿌리 문 앞. 건너가도 체력·가방은 그대로, 문이 닫힌 마을엔 문이 없다.
    #[test]
    fn ch2_root_door_walks_to_the_hill_and_back() {
        use crate::adventure::Place;
        use crate::map::cell_center;
        use crate::wild::{HILL_FULL, ROOT_DOOR, TRAILHEAD};
        let mut p = crate::profile::Profile::default();
        prep_c2_after_ending(&mut p);
        let v = crate::village::State::of(&p, crate::equipment::Character::Mole);
        assert!(v.root_door);
        let mut closed = v;
        closed.root_door = false;
        let g = World::village(closed).room.grid.unwrap();
        assert_eq!(
            g.get(ROOT_DOOR.0, ROOT_DOOR.1),
            crate::map::Cell::Wall,
            "닫힌 마을"
        );
        let mut w = World::village(v);
        w.player.hp = 2;
        let walk = |w: &mut World, at: Vec2, dir: Vec2, place: Place, region: Option<usize>| {
            w.player.pos = at;
            w.player.prev_pos = at;
            let a = Actions {
                move_dir: dir,
                ..Default::default()
            };
            for _ in 0..240 {
                w.tick(&a);
                if w.adv.place == place && w.adv.region == region && w.adv.fade.is_none() {
                    return;
                }
            }
            panic!(
                "{place:?} {region:?}에 못 닿았다: {:?} {:?}",
                w.adv.place, w.player.pos
            );
        };
        // 뿌리 문은 밟지 않고 버튼으로: 문 아래에 서서 위로 걸어도 나가지 않고, 말풍선이 뜨고, 누르면 나간다.
        let (dx, dy) = ROOT_DOOR;
        let below = cell_center(dx, dy + 1);
        w.player.pos = below;
        w.player.prev_pos = below;
        let up = Actions {
            move_dir: vec2(0.0, -1.0),
            ..Default::default()
        };
        for _ in 0..60 {
            w.tick(&up);
        }
        assert_eq!(w.adv.place, Place::Village, "밟아도 안 나간다");
        assert!(w.adv.fade.is_none());
        assert_eq!(w.interactable(), Some(crate::adventure::Interact::RootDoor));
        assert!(w.interact_anchor().is_some(), "말풍선 자리");
        w.use_root_door();
        let still = Actions::default();
        for _ in 0..240 {
            if w.adv.place == Place::Wild && w.adv.fade.is_none() {
                break;
            }
            w.tick(&still);
        }
        assert_eq!((w.adv.place, w.adv.region), (Place::Wild, Some(TRAILHEAD)));
        assert_eq!(w.player.hp, 2, "체력은 그대로");
        let th = crate::map::parse(crate::wild::REGIONS[TRAILHEAD].rows);
        let one = th.marks.iter().find(|(c, _)| *c == '1').unwrap().1;
        assert!(
            (w.player.pos - one).length() < 16.0,
            "문에서 든 자리 {:?}",
            w.player.pos
        );
        assert!(w.npc.is_some(), "포포가 따라 나왔다");
        // 바깥 길은 걷는 지도를 연다(T1, 0332): 월드는 그대로, 지도를 닫으면 설 자리(`arrive`)로 비켜 있다.
        let to_atlas = |w: &mut World, dir: Vec2, region: usize, site: usize, back: char| {
            let a = Actions {
                move_dir: dir,
                ..Default::default()
            };
            for _ in 0..240 {
                w.tick(&a);
                if let Some(i) = w
                    .adv
                    .events
                    .iter()
                    .position(|e| matches!(e, AdvEvent::AtlasOpen(_)))
                {
                    assert_eq!(w.adv.events.remove(i), AdvEvent::AtlasOpen(site));
                    assert_eq!(w.adv.region, Some(region), "지역은 그대로");
                    let m = crate::map::parse(crate::wild::REGIONS[region].rows);
                    let back = m.marks.iter().find(|(c, _)| *c == back).unwrap().1;
                    assert!(
                        w.player.pos.distance(back) < 1.0,
                        "닫으면 설 자리 {:?}",
                        w.player.pos
                    );
                    return;
                }
            }
            panic!("지도가 안 열렸다 {:?}", w.player.pos);
        };
        let settle = |w: &mut World| {
            for _ in 0..240 {
                if w.adv.fade.is_none() {
                    return;
                }
                w.tick(&Actions::default());
            }
            panic!("전환이 안 끝났다");
        };
        use crate::adventure::AdvEvent;
        use crate::atlas::{HEAD, HILL, SITES};
        to_atlas(&mut w, vec2(1.0, 0.0), TRAILHEAD, HEAD, '2');
        // 지도에서 언덕에 들어간다(멈춰 있던 어두운 전환이 이어진다).
        w.atlas_enter(SITES[HILL].enter.unwrap());
        settle(&mut w);
        assert_eq!((w.adv.place, w.adv.region), (Place::Wild, Some(HILL_FULL)));
        assert_eq!(w.player.hp, 2, "체력은 그대로");
        let one = crate::map::parse(crate::wild::REGIONS[HILL_FULL].rows)
            .marks
            .iter()
            .find(|(c, _)| *c == '1')
            .unwrap()
            .1;
        assert!(
            w.player.pos.distance(one) < 1.0,
            "언덕 어귀 {:?}",
            w.player.pos
        );
        to_atlas(&mut w, vec2(-1.0, 0.0), HILL_FULL, HILL, '1');
        w.atlas_enter(SITES[HEAD].enter.unwrap());
        settle(&mut w);
        assert_eq!(w.adv.region, Some(TRAILHEAD));
        let two = th.marks.iter().find(|(c, _)| *c == '2').unwrap().1;
        assert!(
            (w.player.pos - two).length() < 16.0,
            "바깥에서 든 자리 {:?}",
            w.player.pos
        );
        let at = w.player.pos;
        walk(&mut w, at, vec2(-1.0, 0.0), Place::Village, None);
        assert!(
            w.adv.village.is_some_and(|v| v.root_door),
            "마을 모습을 들고 돌아왔다"
        );
        assert_eq!(
            (
                (w.player.pos.x / 16.0) as usize,
                (w.player.pos.y / 16.0) as usize
            ),
            (dx, dy + 1),
            "뿌리 문 앞"
        );
    }

    /// 야영 자리(S1, 0333): 햇볕 언덕에 모닥불 셋, 곁에서 버튼이면 쉬기(둘레의 좌판·지도 돌·표지는 0356). 쉬면 체력이 차고, 쓰러지면 그 앞에서 깬다 —
    /// 횟수 제한 없이(실뿌리를 세지 않는다), 보이는 적은 다시 잠든 채 제자리, 주운 것은 그대로. 길머리의 모닥불은 야영 자리가 아니다.
    #[test]
    fn ch2_campfires_are_rest_spots_and_falling_wakes_there() {
        use crate::adventure::Interact;
        let mut w = build(Scenario::Ch2Full(None));
        let camps = w.camps();
        assert_eq!(camps.len(), 3, "어귀·들판 끝·마루 밑");
        w.player.pos = camps[1] + vec2(0.0, 18.0);
        w.player.prev_pos = w.player.pos;
        assert_eq!(
            w.interactable(),
            Some(Interact::Camp(1, crate::world::CampThing::Fire))
        );
        w.tick(&Actions::default());
        assert!(w
            .adv
            .events
            .contains(&crate::adventure::AdvEvent::CampReached(1)));
        w.adv.events.clear();
        w.tick(&Actions::default());
        assert!(w.adv.events.is_empty(), "닿은 순간 한 번");
        w.player.hp = 1;
        w.rest_at(1);
        assert_eq!(w.player.hp, w.player.stats.max_hp);
        let foes = w.enemies.len();
        w.enemies.iter_mut().for_each(|e| e.asleep = false);
        w.enemies.pop();
        w.inv.glowbugs = 4;
        for _ in 0..5 {
            w.player.hp = 0;
            w.respawn_at_save();
            assert!(!w.run_over() && !w.strands_shown());
        }
        assert_eq!(w.adv.falls, 0);
        assert!(w.player.pos.distance(camps[1] + vec2(0.0, 18.0)) < 1.0);
        assert_eq!(w.enemies.len(), foes, "보이는 적은 되살아난다");
        assert!(w.enemies.iter().all(|e| e.asleep));
        assert_eq!(w.inv.glowbugs, 4);
        let th = World::wild(crate::wild::TRAILHEAD, None);
        assert!(th.camps().is_empty(), "길머리의 작은 모닥불");
    }

    /// 나들이 이어하기(0333): 마을에서 시작한 월드가 적어 둔 지역의 쉰 자리에 다시 서고, 마을로 돌아가면 끝을 알린다.
    #[test]
    fn ch2_outing_resumes_at_the_rested_camp_and_ends_at_home() {
        use crate::adventure::{AdvEvent, Place};
        let hill = crate::wild::HILL_FULL;
        let camp = World::wild(hill, None).camps()[2] + vec2(0.0, 18.0);
        let home = crate::village::State {
            root_door: true,
            ..Default::default()
        };
        let mut w = World::village(home);
        w.resume_outing(hill, camp, home);
        assert_eq!(w.adv.place, Place::Wild);
        assert_eq!(w.adv.region, Some(hill));
        assert!(w.player.pos.distance(camp) < 1.0);
        assert!(w.player.pos.distance(w.adv.save_pos) < 1.0);
        assert_eq!(w.adv.left_village, Some(home));
        w.adv.events.clear();
        w.atlas_enter(crate::atlas::SITES[crate::atlas::VILLAGE].enter.unwrap());
        w.take_way();
        assert_eq!(w.adv.place, Place::Village);
        assert!(w.adv.events.contains(&AdvEvent::OutingHome));
    }

    /// 뿌리 문을 나선 것을 앱에 한 번 알린다(0474 — 저장·이어하기가 여기서 켜진다). 들판끼리 건너갈 때는 알리지 않는다.
    #[test]
    fn leaving_by_the_root_door_begins_an_outing_once() {
        use crate::adventure::AdvEvent;
        let home = crate::village::State {
            root_door: true,
            ..Default::default()
        };
        let mut w = World::village(home);
        w.adv.events.clear();
        w.adv.way = Some(crate::wild::ROOT_DOOR_WAY);
        w.take_way();
        assert_eq!(w.adv.region, Some(crate::wild::TRAILHEAD));
        assert!(w.adv.events.contains(&AdvEvent::OutingBegins));
        w.adv.events.clear();
        w.atlas_enter(crate::atlas::SITES[crate::atlas::HILL].enter.unwrap());
        w.take_way();
        assert_eq!(w.adv.region, Some(crate::wild::HILL_FULL));
        assert!(!w.adv.events.contains(&AdvEvent::OutingBegins));
    }

    /// 걷는 이(0475): 다른 이로 걷는 동안 — 그 사람이 서던 자리는 Naïl이 메우고, 걷는 이와 같은 이웃은 어디에도 서지 않으며,
    /// 길머리엔 라미만, 말을 걸어 나오는 장면에 "플레이어 Naïl"의 말이 없다. 모닥불마다 짐 보따리에 가 설 수 있다.
    #[test]
    fn walking_as_a_friend_leaves_no_double_and_no_nail_lines() {
        use crate::equipment::Character;
        use crate::lore::{Folk, Lore, Meet};
        use crate::world::CampThing;
        let mut p = crate::profile::Profile::default();
        prep_c2_walkers(&mut p);
        for (ch, own) in [
            (Character::Momo, Folk::Momo),
            (Character::Doto, Folk::Doto),
            (Character::Kongi, Folk::Kongi),
        ] {
            let mut fills = 0;
            for region in 0..crate::wild::REGIONS.len() {
                let Some(site) = crate::atlas::site_of_region(region) else {
                    continue;
                };
                let mut w = World::wild(region, None);
                w.character = ch;
                w.adv.lore = Lore::of(&p).walked_by(ch);
                w.apply_facts();
                assert!(
                    crate::walkers::may_walk(ch, site, &w.adv.lore),
                    "{ch:?} 자리 {site} 지도 {region}"
                );
                let here = w.folk_here();
                assert!(here.iter().all(|(f, _)| *f != own), "{ch:?} {region}");
                if site == crate::atlas::HEAD {
                    assert!(here.iter().all(|(f, _)| *f == Folk::Rami), "{here:?}");
                }
                for (f, _) in &here {
                    let m = crate::lore::meet(*f, Some(site), &w.adv.lore);
                    if *f == Folk::Nail {
                        fills += 1;
                        assert!(matches!(m, Meet::NailStand | Meet::NailStep));
                    }
                    assert!(
                        !crate::lore::record_meet(&mut p.clone(), m),
                        "{ch:?}: {m:?}는 이야기를 움직인다"
                    );
                }
                for k in 0..w.camps().len() {
                    let things = w.camp_things(k);
                    let pack = things.iter().find(|(t, _)| *t == CampThing::Pack);
                    let Some((_, q)) = pack else {
                        panic!("{region}의 모닥불 {k}에 짐이 없다: {things:?}");
                    };
                    w.player.pos = *q + vec2(0.0, 8.0);
                    assert_eq!(w.camp_near(), Some((k, CampThing::Pack)), "{region} {k}");
                }
            }
            assert!(fills > 0, "{ch:?}의 빈자리를 메우는 Naïl");
        }
    }

    /// 아직 안 풀린 지역(0475): 다른 이로는 길목·물구멍으로도 넘어가지 않고, Naïl은 넘어간다.
    #[test]
    fn a_friend_stops_at_the_edge_of_an_unsettled_region() {
        use crate::equipment::Character;
        let mut p = crate::profile::Profile::default();
        prep_c2_walkers_hill(&mut p);
        for (ch, go) in [(Character::Momo, false), (Character::Mole, true)] {
            let mut w = World::wild(crate::wild::HILL_FULL, None);
            w.character = ch;
            w.adv.lore = crate::lore::Lore::of(&p).walked_by(ch);
            let to = |r: usize| crate::wild::Way {
                mark: ' ',
                to: crate::wild::Spot::Region(r),
                arrive: None,
            };
            assert_eq!(w.walker_may_take(&to(crate::wild::WATERWOOD)), go);
            assert!(w.walker_may_take(&to(crate::wild::VERGE)));
            assert!(w.walker_may_take(&to(crate::wild::HILL_FULL)));
            assert_eq!(
                w.adv.lore.charm() == 1,
                go,
                "모모의 부탁은 모모에게 안 보인다"
            );
        }
    }

    /// 사건이 남긴 일(0334): 지키기를 끝낸 지역은 깨어나도 지킬 것이 다시 서지 않고, 주인이 주저앉은 지역의 약한 적은 곁에 서도 깨지 않는다.
    #[test]
    fn ch2_finished_ventures_stay_finished_and_weak_foes_let_you_pass() {
        use crate::ventures::Fact;
        let hill = crate::wild::HILL_FULL;
        let mut w = build(Scenario::Ch2Full(None));
        assert!(w.guard.is_some());
        w.adv.facts.push((hill, Fact::GuardEnded));
        w.wild_respawn();
        assert!(w.guard.is_none(), "끝낸 지키기는 다시 서지 않는다");
        // 언덕의 약한 적은 작은 거미뿐이고 거미는 거리로 깨지 않는다(M4-3) — 들판의 보이는 적처럼 개미 하나를 둔다.
        let ant_at = w.player.pos + vec2(80.0, 0.0);
        let put_ant = |w: &mut World| {
            let mut a = crate::enemy::Enemy::new(crate::enemy::Kind::Ant, ant_at);
            a.asleep = true;
            a.leash = Some(crate::wild::Leash::new(ant_at, a.hp));
            w.enemies.push(a);
            w.enemies.len() - 1
        };
        let e = put_ant(&mut w);
        assert!(w.enemies[e].max_hp <= t::WILD_SHY_HP);
        let near = |w: &mut World| {
            let at = w.enemies[e].pos + vec2(20.0, 0.0);
            w.player.pos = at;
            w.player.prev_pos = at;
            for _ in 0..10 {
                w.tick(&Actions::default());
            }
            !w.enemies[e].asleep
        };
        assert!(near(&mut w), "풀리기 전엔 깬다");
        w.wild_respawn();
        assert_eq!(put_ant(&mut w), e);
        w.adv.facts.push((hill, Fact::KeeperCalm));
        assert!(!near(&mut w), "주인이 주저앉은 지역에선 피해 간다");
    }

    /// 언덕 잡몹(M4-3): 작은 거미는 곁에 줄 셋을 걸고 숨어 있다 — 곁을 지나가도 깨지 않고, 줄에 닿으면 깨어 웅크린다.
    /// 호박벌의 꽃가루 구름 안이면 적이 플레이어를 못 본다.
    #[test]
    fn ch2_spiders_wait_by_their_webs_and_pollen_hides_you() {
        use crate::enemy::{Kind, State};
        let mut w = build(Scenario::Ch2Full(None));
        let kinds = |k: Kind| w.enemies.iter().filter(|e| e.kind == k).count();
        assert_eq!(
            (
                kinds(Kind::Beetle),
                kinds(Kind::Spider),
                kinds(Kind::Bumblebee)
            ),
            (4, 2, 1)
        );
        assert_eq!(kinds(Kind::FieldMouse), 0, "들쥐 대역은 걷었다");
        let i = w
            .enemies
            .iter()
            .position(|e| e.kind == Kind::Spider)
            .unwrap();
        let sp = w.enemies[i].pos;
        let webs = w
            .room
            .webs
            .iter()
            .filter(|c| c.distance(sp) < t::SPIDER_SENSE_R)
            .count();
        assert_eq!(webs, 3, "거미 곁에 줄 셋");
        let stand = |w: &mut World, at: Vec2, n: usize| {
            for _ in 0..n {
                w.player.pos = at;
                w.player.prev_pos = at;
                w.tick(&Actions::default());
            }
        };
        stand(&mut w, sp + vec2(0.0, -26.0), 30);
        assert!(w.enemies[i].asleep, "곁을 지나가도 숨어 있다");
        let web = sp + vec2(t::SPIDER_WEB_AT[0].0, t::SPIDER_WEB_AT[0].1);
        stand(&mut w, web, 3);
        assert!(w.player.slow, "줄에 닿으면 느려진다");
        assert!(!w.enemies[i].asleep, "줄에 닿으면 깬다");
        assert!(
            matches!(
                w.enemies[i].state,
                State::Crouch { .. } | State::Leap { .. }
            ),
            "곧바로 덮친다: {:?}",
            w.enemies[i].state
        );
        // 꽃가루: 깨어 있는 들쥐가 곁에 있어도 구름 안이면 덤비지 않는다.
        let mut w = build(Scenario::Ch2Full(None));
        let at = w.player.pos;
        w.enemies.clear();
        let mut m = crate::enemy::Enemy::new(Kind::FieldMouse, at + vec2(40.0, 0.0));
        m.asleep = false;
        w.enemies.push(m);
        w.hazards
            .pollen
            .push(crate::world::Cloud { pos: at, time: 0.0 });
        stand(&mut w, at, 30);
        assert_eq!(w.enemies[0].state, State::Approach, "구름 안은 못 본다");
        w.hazards.pollen.clear();
        stand(&mut w, at, 10);
        assert!(
            matches!(
                w.enemies[0].state,
                State::Windup { .. } | State::Charge { .. }
            ),
            "{:?}",
            w.enemies[0].state
        );
    }

    /// 전망 자리(P5, 0332): 햇볕 언덕 북동 마루의 `5` 곁에 서면 한 번 — 물가 숲이 지도에 보이게 된다.
    #[test]
    fn ch2_hill_ridge_is_the_vantage_for_the_waterside() {
        use crate::adventure::AdvEvent;
        let mut w = build(Scenario::Ch2Full(Some('5')));
        let seen = |w: &World| {
            w.adv
                .events
                .iter()
                .filter(|e| matches!(e, AdvEvent::Vantage(_)))
                .count()
        };
        w.tick(&Actions::default());
        assert!(w
            .adv
            .events
            .contains(&AdvEvent::Vantage(crate::atlas::WATER)));
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        assert_eq!(seen(&w), 1, "한 번만");
        let mut far = build(Scenario::Ch2Full(None));
        far.tick(&Actions::default());
        assert_eq!(seen(&far), 0);
    }

    #[test]
    fn ch2_heights_map_drops_and_levels() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Heights);
        let h = w.room.heights.clone().expect("높이 층");
        let lands: Vec<((i32, i32), (i32, i32), u8)> = h
            .drops()
            .iter()
            .map(|d| {
                let l = ((d.land.x / 16.0) as i32, (d.land.y / 16.0) as i32);
                (d.from, l, d.fall)
            })
            .collect();
        // 둔덕 남쪽은 비탈(11~13) 양옆이 다 턱이다(0344 — 뛰어내릴 자리가 적었다).
        for x in (1..=9).chain(15..=22) {
            assert!(lands.contains(&((x, 8), (x, 10), 1)), "둔덕 남쪽 턱 {x}");
        }
        for y in 6..=8 {
            assert!(lands.contains(&((22, y), (24, y), 1)), "둔덕 동쪽 턱 {y}");
        }
        for x in [16, 20] {
            assert!(lands.contains(&((x, 4), (x, 6), 1)), "마루 남쪽 턱 {x}");
        }
        assert_eq!(lands.len(), 22, "턱은 이것뿐: {lands:?}");
        // 비탈은 세 칸 너비(0344 — 한 칸은 좁았다).
        let slopes: Vec<Vec2> = h.slopes().collect();
        let want: Vec<Vec2> = [(17, 5), (18, 5), (19, 5), (11, 9), (12, 9), (13, 9)]
            .iter()
            .map(|&(x, y)| cell_center(x, y))
            .collect();
        assert_eq!(slopes, want);
        let mut levels: Vec<u8> = w.enemies.iter().map(|e| h.level(e.pos)).collect();
        levels.sort();
        assert_eq!(levels, vec![0, 0, 0, 1, 2], "단마다 들쥐");
        assert_eq!(h.level(w.player.pos), 1, "둔덕 위에서 시작");

        // 둔덕 남쪽 턱(7, 8)에서 아래로 밀고 있으면 내려앉는다.
        w.enemies.clear();
        w.player.pos = cell_center(7, 8);
        w.player.prev_pos = w.player.pos;
        let down = Actions {
            move_dir: vec2(0.0, 1.0),
            ..Default::default()
        };
        for _ in 0..90 {
            w.tick(&down);
        }
        assert_eq!(
            h.level(w.player.pos),
            0,
            "들판에 내려섰다: {:?}",
            w.player.pos
        );
        assert!(w.player.pos.y > 10.0 * 16.0);
        // 위 단(둔덕 턱 바로 위)의 적과는 같은 단이 아니다.
        assert!(!w.room.same_level(w.player.pos, cell_center(7, 8)));
        assert!(
            w.room.same_level(w.player.pos, cell_center(12, 9)),
            "비탈은 두 단 다"
        );
        assert!(w.room.same_level(cell_center(12, 8), cell_center(12, 9)));
    }

    /// 2장 들어가기 줄: 햇볕 언덕 어귀에 포포와 함께 서고, 들쥐는 다 자고 있다. P1 줄은 표시 자리에서 시작한다.
    #[test]
    fn ch2_entry_stands_on_the_hill_with_popo() {
        use crate::adventure::Place;
        use crate::map::cell_center;
        let w = build(Scenario::Ch2Wild(None));
        assert_eq!(w.adv.place, Place::Wild);
        assert!(w.room.heights.is_some() && w.room.grass.is_some() && w.room.wind.is_some());
        assert!(w.npc.is_some_and(|n| n.who == crate::world::Who::Popo));
        assert!(!w.enemies.is_empty() && w.enemies.iter().all(|e| e.asleep));
        assert_eq!(w.player.pos, cell_center(3, 15), "어귀");
        assert_eq!(
            build(Scenario::Ch2Wild(Some('1'))).player.pos,
            cell_center(9, 14)
        );
        assert_eq!(
            build(Scenario::Ch2Wild(Some('2'))).player.pos,
            cell_center(26, 16)
        );
        // 개발 목록에서 2장 묶음의 첫 줄은 1장 끝에서 이어 걷기, 둘째 줄이 들판에 바로 들어가기다.
        let ch2 = Cat::Ch2.entries();
        assert_eq!(LIST[ch2[0]].scenario, Scenario::Village);
        assert!(LIST[ch2[0]].prep.is_some());
        assert_eq!(LIST[ch2[1]].scenario, Scenario::Ch2Wild(None));
    }

    /// 큰 풀(S5): 안에서는 걷기가 느리고, 숨어 가면 자는 적이 절반 거리에서야 깬다. 치면 둘레 풀이 눕는다.
    #[test]
    fn ch2_tall_grass_slows_hides_and_lies_down() {
        use crate::map::cell_center;
        let walk = |from: Vec2| {
            let mut w = build(Scenario::Ch2Wild(None));
            w.enemies.clear();
            w.player.pos = from;
            w.player.prev_pos = from;
            let right = Actions {
                move_dir: vec2(1.0, 0.0),
                ..Default::default()
            };
            // 처음 몇 틱은 속도가 붙는 동안이라 뺀다.
            for _ in 0..20 {
                w.tick(&right);
            }
            let a = w.player.pos;
            for _ in 0..30 {
                w.tick(&right);
            }
            (w.player.pos.x - a.x, w.player.wade)
        };
        let (open, wade_open) = walk(cell_center(4, 21));
        let (grass, wade_grass) = walk(cell_center(12, 14));
        assert!(!wade_open && wade_grass);
        assert!(
            (grass / open - t::GRASS_SLOW).abs() < 0.03,
            "풀 안 {grass} / 밖 {open}"
        );
        // 깨는 거리: 40px 떨어진 자는 들쥐 — 풀 밖에서 다가가면 깨고, 풀 안에 서 있으면 안 깬다.
        let wakes = |player: Vec2| {
            let mut w = build(Scenario::Ch2Wild(None));
            w.enemies.clear();
            let mut e = Enemy::new(Kind::FieldMouse, player + vec2(40.0, 0.0));
            e.asleep = true;
            w.enemies.push(e);
            w.player.pos = player;
            w.player.prev_pos = player;
            for _ in 0..10 {
                w.tick(&Actions::default());
            }
            !w.enemies[0].asleep
        };
        assert!(
            wakes(cell_center(4, 21)),
            "들판에서는 {}px 안이면 깬다",
            t::WILD_WAKE
        );
        assert!(!wakes(cell_center(14, 15)), "풀에 숨으면 절반 거리");
        // 치면 눕는다.
        let mut w = build(Scenario::Ch2Wild(None));
        w.enemies.clear();
        w.player.pos = cell_center(14, 15);
        w.player.prev_pos = w.player.pos;
        w.player.facing = vec2(1.0, 0.0);
        w.tick(&Actions {
            attack: true,
            attack_held: true,
            ..Default::default()
        });
        for _ in 0..20 {
            w.tick(&Actions::default());
        }
        let g = w.room.grass.as_ref().unwrap();
        assert!(g.lying(15, 15) > 0.0, "앞 칸의 풀이 누웠다");
        assert_eq!(g.lying(22, 12), 0.0, "먼 칸은 그대로");
    }

    /// 맴도는 바람(S5): 부는 동안 고리 칸에 선 것을 바깥으로 밀고, 잦아든 틈에는 밀지 않는다. 걷는 적도 밀린다.
    #[test]
    fn ch2_swirling_wind_pushes_out_and_lulls() {
        use crate::map::cell_center;
        let at = cell_center(30, 16); // 고리의 왼쪽 띠(가운데 34~35, 15)
        let drift = |time: f32| {
            let mut w = build(Scenario::Ch2Wild(None));
            w.enemies.clear();
            // 고리 건너편 띠의 자는 들쥐(깨는 거리 밖).
            let mut e = Enemy::new(Kind::FieldMouse, cell_center(39, 16));
            e.asleep = true;
            w.enemies.push(e);
            w.time = time;
            w.player.pos = at;
            w.player.prev_pos = at;
            let foe = w.enemies[0].pos;
            for _ in 0..30 {
                w.tick(&Actions::default());
            }
            (w.player.pos - at, w.enemies[0].pos - foe)
        };
        let blow = t::WIND_PERIOD - t::WIND_LULL;
        let (me, foe) = drift(1.0);
        assert!(me.x < -15.0, "바깥(왼쪽)으로 밀린다: {me:?}");
        assert!(me.y.abs() > 3.0, "고리를 따라 돈다: {me:?}");
        assert!(foe.length() > 10.0, "적도 밀린다: {foe:?}");
        let (me, foe) = drift(blow + 0.6);
        assert!(
            me.length() < 0.5 && foe.length() < 0.5,
            "잦아든 틈: {me:?} {foe:?}"
        );
    }

    /// 바람의 세기(◆1 m1-d-wind 사장 답, 0344): 부는 동안에도 거슬러 들어갈 수 있지만 느리고, 잦아든 틈이 더 빠르다.
    #[test]
    fn ch2_wind_slows_walking_in_until_the_lull() {
        use crate::map::cell_center;
        let at = cell_center(30, 16);
        let calm = cell_center(34, 15); // 고리 한가운데 잔잔한 자리(산딸기)
                                        // 한가운데 쪽으로 곧장 걸어 그 둘레 한 칸 안에 닿기까지 몇 틱(3초 안에 못 닿으면 None).
        let ticks = |time: f32| {
            let mut w = build(Scenario::Ch2Wild(None));
            w.enemies.clear();
            w.time = time;
            w.player.pos = at;
            w.player.prev_pos = at;
            (0..180).position(|_| {
                let go = Actions {
                    move_dir: (calm - w.player.pos).normalize_or_zero(),
                    ..Default::default()
                };
                w.tick(&go);
                w.player.pos.distance(calm) < 16.0
            })
        };
        let blow = t::WIND_PERIOD - t::WIND_LULL;
        let (hard, easy) = (ticks(0.5), ticks(blow + 0.1));
        assert!(hard.is_some(), "불 때도 억지로는 들어간다(0344)");
        assert!(easy.is_some(), "잦아든 틈에는 건넌다");
        assert!(hard > easy, "불 때가 더 느리다: {hard:?} {easy:?}");
    }

    /// 포포가 앞서 가기(◆1 m1-r-popo, Claude 2026-12-08): 볼거리(닫힌 상자·길목) 곁에 들면 포포가 먼저 가서 곁에 서고, 멀어지면 다시 뒤따른다.
    #[test]
    fn ch2_popo_goes_ahead_to_sights() {
        use crate::wild::{REGIONS, TRAILHEAD};
        let mut w = World::wild(TRAILHEAD, Some('1'));
        // 길머리 오른쪽 길목(햇볕 언덕으로).
        let exit = REGIONS[TRAILHEAD].way_centers()[1];
        w.player.pos = exit + vec2(-70.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.npc.as_mut().unwrap().pos = w.player.pos + vec2(-30.0, 0.0);
        for _ in 0..90 {
            w.tick(&Actions::default());
        }
        let popo = w.npc.unwrap().pos;
        assert!(
            popo.distance(exit) < 26.0,
            "길목 곁에 먼저 섰다: {popo:?} {exit:?}"
        );
        assert!(w.trail.ahead.is_some());
        // 멀어지면 다시 뒤따른다.
        w.player.pos = exit + vec2(-200.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.tick(&Actions::default());
        assert!(w.trail.ahead.is_none());
    }

    /// 포포(S3): 밟은 자리를 뒤따르고, 깨어 있는 적이 가까우면 그 자리에 웅크렸다가 조용해지면 다시 온다.
    #[test]
    fn ch2_popo_follows_and_hides_from_fights() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Wild(None));
        w.enemies.clear();
        w.player.pos = cell_center(4, 21);
        w.player.prev_pos = w.player.pos;
        w.npc.as_mut().unwrap().pos = w.player.pos - vec2(14.0, 0.0);
        let right = Actions {
            move_dir: vec2(1.0, 0.0),
            ..Default::default()
        };
        for _ in 0..120 {
            w.tick(&right);
        }
        let gap = w.npc.unwrap().pos.distance(w.player.pos);
        assert!(
            gap > t::TAIL_GAP - 8.0 && gap < t::TAIL_GAP + 8.0,
            "뒤따르는 거리 {gap}"
        );
        assert!(!w.npc.unwrap().face_left);
        // 깨어 있는 적이 곁에 오면 멈춘다.
        w.spawn_mob(Kind::Dummy, w.player.pos + vec2(60.0, 0.0));
        let stay = w.npc.unwrap().pos;
        for _ in 0..60 {
            w.tick(&right);
        }
        assert!(w.trail.hiding);
        assert_eq!(w.npc.unwrap().pos, stay, "웅크린 자리 그대로");
        // 조용해지면 다시 따라온다.
        w.enemies.clear();
        for _ in 0..120 {
            w.tick(&Actions::default());
        }
        assert!(!w.trail.hiding);
        assert!(w.npc.unwrap().pos.distance(w.player.pos) < t::TAIL_GAP + 8.0);
    }

    /// 턱 쪽으로 밀며 공격하면 기다리지 않고 뛰어내려 찍는다 — 내려앉는 자리 곁의 적이 강타를 맞는다.
    #[test]
    fn ch2_plunge_strikes_where_it_lands() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Heights);
        w.enemies.clear();
        w.spawn_mob(Kind::FieldMouse, cell_center(7, 10) + vec2(10.0, 6.0));
        let hp = w.enemies[0].hp;
        w.player.pos = cell_center(7, 8);
        w.player.prev_pos = w.player.pos;
        w.tick(&Actions {
            move_dir: vec2(0.0, 1.0),
            attack: true,
            attack_held: true,
            ..Default::default()
        });
        assert!(
            matches!(
                w.player.state,
                crate::player::State::Drop { slam: true, .. }
            ),
            "누르자마자 뛰어내린다: {:?}",
            w.player.state
        );
        for _ in 0..40 {
            w.tick(&Actions::default());
        }
        // 들쥐는 찍기 한 번에 쓰러지기도 한다(쓰러지면 목록에서 빠진다).
        assert!(
            w.enemies
                .first()
                .is_none_or(|e| e.hp <= hp - t::PLUNGE_DAMAGE),
            "찍기가 맞았다"
        );
    }

    /// 둔덕 턱 위의 적을 턱 쪽으로 쳐 내면 옆면을 넘어 들판으로 떨어져 피해를 더 받는다.
    #[test]
    fn ch2_knocked_enemy_falls_off_the_ledge() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Heights);
        w.enemies.clear();
        w.spawn_mob(Kind::FieldMouse, cell_center(7, 8) + vec2(0.0, 2.0));
        w.enemies[0].wake_delay = 0.0;
        let hp = w.enemies[0].hp;
        w.player.pos = cell_center(7, 7) - vec2(0.0, 2.0);
        w.player.prev_pos = w.player.pos;
        w.player.facing = vec2(0.0, 1.0);
        w.tick(&Actions {
            attack: true,
            attack_held: true,
            ..Default::default()
        });
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        let e = &w.enemies[0];
        assert!(e.pos.y > 10.0 * 16.0, "들판으로 떨어졌다: {:?}", e.pos);
        assert!(e.hp < hp - t::FALL_DAMAGE, "맞은 피해 + 떨어진 피해");
    }

    /// 확인용 줄(0307)의 기록이 설명한 상황 그대로다: 우물 줄은 불빛 여섯에서 시작해 어느 첫 칸을 깨워도 한 단계 줄고
    /// 발자국에 받을 반딧불이 있다, 마을 줄은 꾸미기·등불·텃밭을 한 번씩 할 수 있다.
    #[test]
    fn check_entries_prepare_what_they_describe() {
        use crate::equipment::Character;
        use crate::garden::{self, Plot};
        use crate::journal::Reward;
        use crate::lanterns::{self, Next};
        use crate::profile::Profile;
        use crate::talents::{TreeView, BRANCH_COUNT, KEY_LIGHT};
        use crate::village::{State, KEY_SEEDS};
        let prep = |name: &str| {
            let e = LIST.iter().find(|e| e.name == name).expect(name);
            assert_eq!(e.scenario, Scenario::Village);
            // 슬롯 기록이 무엇이든 같은 상황이 된다.
            let mut p = Profile::default();
            p.set_count(KEY_LIGHT, 9999);
            (e.prep.expect("꾸미는 함수"))(&mut p);
            p
        };
        // 우물: 불빛 여섯(단계 3), 밑동이 빛난다. 첫 칸(깊이 0)은 어느 갈래든 살 수 있고, 사고 나면 단계가 내려간다.
        let p = prep("확인: 우물 반딧불");
        let v = State::of(&p, Character::Mole);
        assert!(v.decor[crate::village::EXTRA_FIRST], "돌 우물");
        assert_eq!((v.glow, v.tree_ready), (3, true));
        let have = p.count(KEY_LIGHT);
        let view = TreeView {
            p: &p,
            ch: Character::Mole,
        };
        for b in 0..BRANCH_COUNT {
            let cost = view.node(b, 0, 0).cost;
            assert!(cost <= have, "갈래 {b} 첫 칸 {cost}");
            assert!(
                crate::village::glow_level(have - cost) < v.glow,
                "갈래 {b}: 깨우면 불빛이 준다"
            );
        }
        assert!(
            crate::journal::visible(&p)
                .iter()
                .any(|g| g.ready(&p) && matches!(g.reward, Reward::Light(_))),
            "발자국에 받을 반딧불 보상"
        );
        // 마을: 보리의 셋째 등불을 건넬 수 있고, 첫 칸이 다 자랐고, 씨앗 50.
        let p = prep("확인: 사자마자 마을에");
        let bori = lanterns::ALL
            .iter()
            .position(|l| l.who == crate::world::Who::Bori)
            .unwrap();
        match lanterns::next(&p, bori, Character::Mole) {
            Next::Ready { stage, cost } => {
                assert_eq!(stage, 2);
                assert!(cost <= p.count(KEY_LIGHT));
            }
            _ => panic!("보리의 셋째 이야기가 열려 있어야 한다"),
        }
        assert!(matches!(garden::plot(&p, 0), Plot::Ripe(_)));
        assert!(matches!(garden::plot(&p, 1), Plot::Growing { .. }));
        assert_eq!(p.count(KEY_SEEDS), 50);
        let v = State::of(&p, Character::Mole);
        assert_eq!(
            (v.lamps[0], v.lamps[bori]),
            (3, 2),
            "포포 곁의 등불은 가득, 보리 곁은 둘"
        );
        // 들어설 때의 한마디는 다 들은 것으로 되어 있다: 대화 없이 바로 걷는다(화면 기준선이 대화가 닫히는 때에 기대지 않는다).
        assert!(
            crate::story::candidates(&p, crate::story::When::Village, Character::Mole)
                .iter()
                .all(|c| !c.chosen),
            "마을에 들어설 때 대화가 나오지 않는다"
        );
        // 포포에게 말을 걸면 부탁이 아니라 마을 창이 열린다.
        assert_eq!(
            crate::quests::talk(crate::world::Who::Popo, &p).map(|(q, _)| q),
            None,
            "포포의 부탁은 끝나 있다"
        );
        // 등불: 이웃 여섯의 열여덟 장면을 차례로 다 건넬 수 있고 반딧불이 모자라지 않는다.
        let mut p = prep("확인: 등불 이야기");
        let mut spent = 0;
        for i in 0..lanterns::ALL.len() {
            for stage in 0..3 {
                match lanterns::next(&p, i, Character::Mole) {
                    Next::Ready { stage: s, cost } => {
                        assert_eq!(s, stage, "이웃 {i}");
                        spent += cost;
                        p.set_count(lanterns::ALL[i].key, stage as u32 + 1);
                    }
                    _ => panic!("이웃 {i}의 {stage}째 이야기가 열려 있어야 한다"),
                }
            }
        }
        assert!(spent <= 4000, "반딧불 {spent}");
        assert_eq!(
            crate::quests::talk(crate::world::Who::Popo, &prep("확인: 등불 이야기"))
                .map(|(q, _)| q),
            None,
            "포포에게 말을 걸면 마을 창이 열린다"
        );
        // 부탁: 들어 둔 것은 발자국에서 "하는 중" 가운데 맨 위(받을 것 다음)이고, 찾았는지가 기록대로다.
        for (name, found) in [("확인: 들어 둔 부탁", false), ("확인: 찾은 부탁", true)]
        {
            let p = prep(name);
            assert_eq!(
                crate::quests::open(&p).collect::<Vec<_>>(),
                vec![crate::quests::MOMO],
                "{name}"
            );
            assert_eq!(
                p.flag(&crate::quests::key_of(
                    crate::quests::MOMO,
                    crate::quests::FOUND
                )),
                found,
                "{name}"
            );
            let goals = crate::journal::visible(&p);
            let first_open = goals
                .iter()
                .position(|g| !g.ready(&p))
                .expect("하는 중인 목표");
            assert!(
                crate::journal::is_open_quest(goals[first_open], &p),
                "{name}: 들어 둔 부탁이 받을 것 바로 다음 줄"
            );
        }
    }

    /// 개발 시나리오 전부: 가만히 서서 600틱(10초)을 돌려도 panic이 없고 플레이어가 살아 있거나 쓰러졌거나 둘 중 하나다.
    /// 0269: 개발 목록의 묶음 탭마다 줄이 있고, 이름이 겹치지 않는다(연기 시험이 이름으로 고른다).
    #[test]
    fn dev_list_is_grouped_and_names_are_unique() {
        for c in Cat::ALL {
            assert!(!c.entries().is_empty(), "{c:?} 탭이 비었다");
        }
        let mut names: Vec<&str> = LIST.iter().map(|e| e.name).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "개발 목록에 같은 이름이 있다");
        // 묶음은 목록 안에서 이어져 있다(탭 순서 = 목록 순서, 읽는 사람이 헷갈리지 않게).
        let cats: Vec<Cat> = LIST.iter().map(|e| e.cat).collect();
        let mut order = cats.clone();
        order.dedup();
        assert_eq!(
            order,
            Cat::ALL.to_vec(),
            "목록의 묶음이 탭 순서대로 이어져 있지 않다"
        );
    }

    #[test]
    fn every_dev_scenario_runs_ten_seconds_without_panicking() {
        let idle = Actions::default();
        for e in LIST.iter() {
            let mut w = build(e.scenario);
            for _ in 0..600 {
                w.tick(&idle);
            }
            assert!(w.time > 0.0, "{} 시나리오가 돌았다", e.name);
        }
    }

    /// 들쥐 한 마리 방: 다가가 연타하면 쓰러진다 — 공격·피격·쓰러짐·떨어뜨림·소리가 한 틱 흐름 안에서 이어진다.
    #[test]
    fn mashing_at_a_field_mouse_kills_it_and_queues_the_sounds() {
        let mut w = build(Scenario::Chargers(1));
        w.player.armed = true;
        let mut tick = 0;
        while tick < 60 * 20 && w.stats.kills == 0 && w.player.is_alive() {
            let target = w
                .enemies
                .iter()
                .filter(|e| e.alive)
                .map(|e| e.pos)
                .min_by(|a, b| {
                    (*a - w.player.pos)
                        .length()
                        .total_cmp(&(*b - w.player.pos).length())
                });
            let Some(target) = target else {
                break;
            };
            let to = target - w.player.pos;
            let near = to.length() < 14.0;
            let dir = to.normalize_or(Vec2::X);
            let a = Actions {
                move_dir: if near { Vec2::ZERO } else { dir },
                aim: dir,
                attack: near && tick % 2 == 0,
                ..Default::default()
            };
            w.tick(&a);
            tick += 1;
        }
        assert!(w.stats.kills >= 1, "{}틱 안에 들쥐를 쓰러뜨린다", tick);
        assert!(
            w.juice.audio.played(crate::sfx::Id::EnemyHit)
                || w.juice.audio.played(crate::sfx::Id::EnemyDie)
        );
        assert!(w.time >= t::TICK_DT);
    }

    /// 지키기(S4): 다가가야 시작하고, 털기는 멀리 있는 플레이어가 아니라 무리로 가서 파헤친다 — 그냥 두면 털린다.
    #[test]
    fn ch2_guard_raiders_go_for_the_herd() {
        use crate::wild::GuardEnd;
        let mut w = build(Scenario::Ch2Wild(Some('3')));
        w.enemies.clear();
        w.player.hp = 999;
        let at = w.guard.as_ref().expect("지킬 것").at;
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        assert!(
            w.guard.as_ref().unwrap().clock.is_none(),
            "멀면 시작 안 한다"
        );
        w.player.pos = at - vec2(t::GUARD_START_R - 8.0, 0.0);
        w.tick(&Actions::default());
        assert!(w.guard.as_ref().unwrap().live());
        let (n, raid) = (t::GUARD_WAVES[0].1, t::GUARD_WAVES[0].2);
        assert_eq!(w.enemies.len(), n);
        assert_eq!(
            w.enemies
                .iter()
                .filter(|e| e.raid.is_some_and(|r| r.raids))
                .count(),
            raid
        );
        // 플레이어는 멀리 비켜 선다: 털기는 그래도 무리로 간다.
        w.player.pos = at - vec2(150.0, 0.0);
        let mut dug = false;
        for _ in 0..(8.0 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
            dug |= w.guard.as_ref().unwrap().sturdy < t::GUARD_STURDY;
        }
        assert!(dug, "털기가 무리에 닿아 파헤쳤다");
        for e in w.enemies.iter().filter(|e| e.raid.is_some_and(|r| r.raids)) {
            assert!(
                e.pos.distance(at) < t::RAID_ORBIT_R + 10.0,
                "무리 곁 {:?}",
                e.pos
            );
        }
        let mut end = None;
        for _ in 0..(t::GUARD_TIME / t::TICK_DT) as usize {
            w.tick(&Actions::default());
            end = w.guard.as_ref().unwrap().end;
            if end.is_some() {
                break;
            }
        }
        assert_eq!(end, Some(GuardEnd::Lost), "그냥 두면 털린다");
        assert!(
            w.enemies.iter().all(|e| e.raid.is_none()),
            "남은 무리는 흩어진다"
        );
        assert!(
            w.guard.as_ref().unwrap().clock.is_some(),
            "다시 하기는 없다"
        );
    }

    /// 외나무 마루로 오르는 길(0349): 남쪽 단1 둔덕에서 벼랑에 낸 세 칸 비탈로 올라 벼랑 길(줄 14)에 선다.
    /// 마루 서쪽 발판에는 비탈이 없다 — 비탈 셋이 십자로 만나던 모퉁이를 걷었다.
    #[test]
    fn ch2_ridge_is_climbed_by_the_cliff_stair() {
        use crate::map::TILE;
        let mut w = build(Scenario::Ch2Full(Some('K')));
        let foot = vec2(75.5 * TILE, 16.5 * TILE);
        w.player.pos = foot;
        w.player.prev_pos = foot;
        let up = Actions {
            move_dir: vec2(0.0, -1.0),
            ..Default::default()
        };
        for _ in 0..120 {
            w.tick(&up);
        }
        assert!(
            w.player.pos.y < 14.9 * TILE,
            "비탈로 벼랑 길에 오른다: {:?}",
            w.player.pos / TILE
        );
        // 비탈 옆(벼랑)으로는 못 오른다.
        let cliff = vec2(80.5 * TILE, 16.5 * TILE);
        w.player.pos = cliff;
        w.player.prev_pos = cliff;
        for _ in 0..120 {
            w.tick(&up);
        }
        assert!(w.player.pos.y > 15.5 * TILE, "벼랑은 막힌다");
    }

    /// 지키기: 물결을 다 잡으면 시간 전에도 지켜 낸다 — 무리가 씨앗을 내놓는다.
    #[test]
    fn ch2_guard_held_when_every_wave_falls() {
        use crate::wild::GuardEnd;
        let mut w = build(Scenario::Ch2Wild(Some('3')));
        w.enemies.clear();
        let at = w.guard.as_ref().unwrap().at;
        w.player.pos = at;
        w.player.hp = 999;
        w.tick(&Actions::default());
        // 시작한 뒤 비켜 선다(곁에 서 있으면 씨앗을 바로 줍는다).
        w.player.pos = at - vec2(150.0, 0.0);
        let mut end = None;
        for _ in 0..((t::GUARD_WAVES[2].0 + 2.0) / t::TICK_DT) as usize {
            for e in w.enemies.iter_mut().filter(|e| e.raid.is_some()) {
                e.alive = false;
            }
            w.tick(&Actions::default());
            end = w.guard.as_ref().unwrap().end.or(end);
        }
        assert_eq!(end, Some(GuardEnd::Held));
        assert_eq!(w.guard.as_ref().unwrap().sturdy, t::GUARD_STURDY);
        let seeds = w
            .loot
            .iter()
            .filter(|l| l.kind == LootKind::Seed && l.pos.distance(at) < 40.0)
            .count();
        assert!(seeds >= t::GUARD_REWARD_SEEDS, "씨앗 {seeds}");
    }
    /// 외나무 마루(0349): `herd` 전엔 둥지가 비어 있고, 끝나면 황새가 둥지 앞에서 가지를 끼운다(깨지 않는다).
    /// 싸움터에 들어서면 한 번 `KeeperNear` — 기록이 `stork`를 시작하면 깨어 싸움(싸움 한가운데), 멀리 떠나면 둥지로
    /// 돌아가 다시 기다린다(깎인 체력은 그대로), 다시 들어서면 깬다. 주저앉으면 `Venture(KeeperCalm)`·바람 고리가 그친다.
    /// 끝낸 기록으로 다시 지으면 황새는 외나무 곁에 주저앉아 있고, 바람 고리도 동행도 없다.
    #[test]
    fn ch2_stork_waits_on_the_ridge_then_fights_and_calms() {
        use crate::adventure::AdvEvent;
        use crate::enemy::Kind;
        use crate::lore::{keeper_at, site_of, Keeper, Lore};
        use crate::map::TILE;
        use crate::ventures::{self, Fact};
        /// 황새 하나의 (자나, 자리, 체력, 주저앉았나).
        #[derive(Clone, Copy)]
        struct S {
            asleep: bool,
            pos: Vec2,
            hp: i32,
            spent: bool,
        }
        let stork = |w: &World| {
            w.enemies.iter().find(|e| e.kind == Kind::Stork).map(|e| S {
                asleep: e.asleep,
                pos: e.pos,
                hp: e.hp,
                spent: e.spent,
            })
        };
        let mut p = crate::profile::Profile::default();
        prep_c2_hill_herd(&mut p);
        let mut w = build(Scenario::Ch2Full(Some('K')));
        w.adv.lore = Lore::of(&p);
        w.player.hp = 999;
        let k = w.keeper.expect("외나무 마루");
        assert!(w.room.thorns.len() > 40, "싸움터 둘레의 가시덤불");
        assert!(!k.inside(w.player.pos), "K는 싸움터 밖 발판");
        assert!(w.room.is_solid(k.tree(), 4.0), "외나무와 둥지는 벽");
        w.tick(&Actions::default());
        assert!(stork(&w).is_none(), "둥지 어귀의 일 전에는 비어 있다");
        let herd = ventures::get("herd").unwrap();
        ventures::start(&mut p, herd);
        ventures::finish(&mut p, herd);
        w.adv.lore = Lore::of(&p);
        w.tick(&Actions::default());
        assert_eq!(
            keeper_at(site_of(w.adv.region), &w.adv.lore),
            Keeper::Waiting
        );
        let s = stork(&w).expect("황새가 둥지 앞에");
        assert!(s.asleep && s.pos.distance(k.at) < 1.0);
        assert!(w.yard.is_some() && !w.fighting());
        // 싸움터 한가운데 아래로 들어선다: 한 번 알리고, 장면 전에는 깨지 않는다.
        let inside = k.at + vec2(0.0, 6.0 * TILE);
        assert!(k.inside(inside) && !w.room.is_solid(inside, 6.0));
        w.player.pos = inside;
        w.player.prev_pos = inside;
        w.adv.events.clear();
        for _ in 0..20 {
            w.tick(&Actions::default());
        }
        let asks = w
            .adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::KeeperNear)
            .count();
        assert_eq!(asks, 1);
        assert!(stork(&w).unwrap().asleep, "장면 전에는 기다린다");
        // 앱: 장면을 틀며 기록이 stork를 시작한다 → 깬다.
        assert!(crate::lore::record_keeper_near(
            &mut p,
            Some(crate::atlas::HILL)
        ));
        assert!(
            !crate::lore::record_keeper_near(&mut p, Some(crate::atlas::HILL)),
            "한 번"
        );
        w.adv.lore = Lore::of(&p);
        w.tick(&Actions::default());
        assert!(!stork(&w).unwrap().asleep, "싸움터 안이라 깬다");
        assert!(w.fighting(), "주인과의 싸움은 싸움 한가운데");
        assert!(w.companion.is_some(), "모모는 황새 일이 끝날 때까지 함께");
        // 서쪽 입구에 그냥 서 있어도(쪼기·날갯바람에 밀려도) 싸움은 풀리지 않는다 — 20초.
        {
            let mut v = build(Scenario::Ch2Full(Some('K')));
            v.adv.lore = w.adv.lore.clone();
            v.player.hp = 999;
            let gate = vec2(70.5 * TILE, 12.5 * TILE);
            v.player.pos = gate;
            v.player.prev_pos = gate;
            v.tick(&Actions::default());
            for _ in 0..1200 {
                v.tick(&Actions::default());
                assert!(!stork(&v).unwrap().asleep, "입구에서 밀려도 싸움은 그대로");
            }
        }
        // 떠나면 둥지로(체력은 그대로), 다시 들어서면 깬다.
        let hurt = {
            let e = w
                .enemies
                .iter_mut()
                .find(|e| e.kind == Kind::Stork)
                .unwrap();
            e.hp -= 5;
            e.hp
        };
        let away = w.wild_marks.iter().find(|(c, _)| *c == 'L').unwrap().1;
        assert!(k.left(away));
        w.player.pos = away;
        w.player.prev_pos = away;
        w.tick(&Actions::default());
        let s = stork(&w).unwrap();
        assert!(s.asleep && s.pos.distance(k.at) < 1.0 && s.hp == hurt);
        assert!(!w.fighting());
        w.player.pos = inside;
        w.player.prev_pos = inside;
        w.tick(&Actions::default());
        assert!(!stork(&w).unwrap().asleep);
        // 주저앉으면: 사건의 일 · 바람 고리가 그친다 · 싸움이 끝난다.
        assert!(w.room.wind.is_some());
        w.adv.events.clear();
        {
            let e = w
                .enemies
                .iter_mut()
                .find(|e| e.kind == Kind::Stork)
                .unwrap();
            e.hp = 0;
            e.spent = true;
        }
        w.tick(&Actions::default());
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::KeeperCalm)));
        assert!(w.room.wind.is_none() && !w.fighting());
        // 끝낸 기록으로 다시 지으면: 외나무 곁에 주저앉은 황새, 바람 고리 없음, 동행 없음.
        let site = site_of(w.adv.region).unwrap();
        assert_eq!(
            ventures::finish_on(&mut p, site, Fact::KeeperCalm).map(|v| v.id),
            Some("stork")
        );
        let mut w = build(Scenario::Ch2Full(Some('K')));
        w.adv.facts = ventures::facts(&p);
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        w.tick(&Actions::default());
        let s = stork(&w).expect("풀린 뒤에도 외나무에");
        assert!(s.spent && s.pos.distance(k.at) < 1.0);
        assert!(w.room.wind.is_none() && w.companion.is_none() && !w.fighting());
        assert!(w.yard.as_ref().unwrap().calm);
        w.adv.events.clear();
        w.player.pos = inside;
        w.player.prev_pos = inside;
        for _ in 0..10 {
            w.tick(&Actions::default());
        }
        assert!(w.adv.events.is_empty(), "풀린 뒤엔 아무 일도 없다");
        // 풀린 뒤(0352): 황새는 둥지를 다시 짓고(자는 칸 = 가지 끼우기), 곁에서 말을 걸 수 있다. 무리는 둥지 어귀에서 다닌다.
        assert!(
            stork(&w).unwrap().asleep,
            "다시 와 보면 주저앉은 채가 아니라 가지를 끼운다"
        );
        let at = w.keeper_calm_at().expect("말 걸 자리");
        let near = at + vec2(0.0, 12.0);
        w.player.pos = near;
        w.player.prev_pos = near;
        assert_eq!(
            w.interactable(),
            Some(crate::adventure::Interact::Meet(crate::lore::Folk::Dudu))
        );
        assert_eq!(
            crate::lore::meet(
                crate::lore::Folk::Dudu,
                crate::lore::site_of(w.adv.region),
                &w.adv.lore
            ),
            crate::lore::Meet::DuduChat
        );
        assert!(
            w.herd_home().is_some(),
            "지키기도 주인도 끝난 언덕엔 무리가 다닌다"
        );
    }

    /// 나루의 밤(0364): `ferry` 전엔 짐이 있어도 지키기가 열리지 않고 낮이다. 밤이 되면(기록) 들판 틱이 `NIGHT_FADE`에 걸쳐
    /// 어두워지고, 짐 곁에 서면 가재(털기)·소금쟁이 물결이 솟는다. 다 끝나면 `GuardEnded` — 첫 토막을 넘긴 기록이면 짐은 걷힌다.
    #[test]
    fn ch2_ferry_night_guards_the_cargo_with_water_kinds() {
        use crate::adventure::AdvEvent;
        use crate::enemy::Kind;
        use crate::lore::Lore;
        use crate::ventures::Fact;
        let mut p = crate::profile::Profile::default();
        prep_c2_water_washed(&mut p);
        let mut w = build(Scenario::Ch2Ferry(Some('N')));
        w.adv.lore = Lore::of(&p);
        w.enemies.clear();
        w.player.hp = 999;
        let cargo = w.guard.as_ref().expect("선착의 짐").at;
        w.player.pos = cargo + vec2(-12.0, 0.0);
        w.player.prev_pos = w.player.pos;
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        assert!(
            w.guard.as_ref().unwrap().clock.is_none(),
            "밤 전에는 시작하지 않는다"
        );
        assert_eq!(w.night, 0.0);
        assert_eq!(w.darkness(), w.biome.darkness());
        assert!(crate::lore::record_ferry_night(&mut p));
        w.adv.lore = Lore::of(&p);
        w.tick(&Actions::default());
        assert!(w.guard.as_ref().unwrap().live(), "곁에 있으니 바로 시작");
        assert!(w.night > 0.0 && w.night < 0.1, "밤은 천천히 내린다");
        assert!(w
            .enemies
            .iter()
            .filter(|e| e.raid.is_some())
            .all(|e| matches!(e.kind, Kind::Crayfish | Kind::Strider)));
        assert!(w.enemies.iter().any(|e| e.kind == Kind::Crayfish));
        w.adv.events.clear();
        for _ in 0..((t::GUARD_TIME + 1.0) / t::TICK_DT) as usize {
            for e in w.enemies.iter_mut().filter(|e| e.raid.is_some()) {
                e.alive = false;
            }
            w.tick(&Actions::default());
        }
        assert!((w.night - 1.0).abs() < 1e-4, "다 내렸다");
        assert!(w.darkness().0 >= t::NIGHT_DARK && w.sunlit() == 0.0);
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::GuardEnded)));
        // 앱: 첫 토막을 넘긴다 → 짐은 배에 실려 떠났다(다시 지어도 없다).
        assert!(crate::lore::record_ferry_part(&mut p, 1));
        w.adv.lore = Lore::of(&p);
        w.adv.facts.clear();
        w.guard = Some(crate::wild::Guard::new(cargo));
        w.apply_facts();
        assert!(w.guard.is_none());
    }

    /// 떠내려가는 배(0365): 첫 토막을 넘긴 기록이면 배 위의 짐 곁에서 바로 지키기 — 버팀 5·90초, 무리를 다 잡아도
    /// 섬에 닿아야 끝난다. 뛰어오르는 것은 물가 것이고 배 바닥 안에 선다. 통나무는 짐 줄을 비켜 오고, 맞으면 서쪽으로
    /// 밀리며, 동쪽을 보고 받아치면 쪼개진다(피해 없음). 끝나면 `GuardEnded`, 기록이 둘째 토막을 넘기면 뱃머리에서 섬으로.
    #[test]
    fn ch2_drift_boat_holds_until_the_island() {
        use crate::adventure::{AdvEvent, Interact};
        use crate::enemy::Kind;
        use crate::lore::Lore;
        use crate::ventures::Fact;
        let mut p = crate::profile::Profile::default();
        prep_c2_water_night(&mut p);
        let mut w = build(Scenario::Ch2Drift);
        w.adv.lore = Lore::of(&p);
        w.enemies.clear();
        w.player.hp = 999;
        let d = w.drift.clone().expect("배 바닥");
        let cargo = w.guard.as_ref().expect("배의 짐").at;
        assert!(!w.room.streams.is_empty(), "둘레의 물은 흐른다");
        assert!(d
            .lanes
            .iter()
            .all(|y| (y - cargo.y).abs() > t::LOG_CARGO_CLEAR));
        assert!(d.lanes.len() >= 3);
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        assert!(
            w.guard.as_ref().unwrap().clock.is_none(),
            "밧줄이 풀리기 전엔 아니다"
        );
        assert!(crate::lore::record_ferry_part(&mut p, 1));
        w.adv.lore = Lore::of(&p);
        w.tick(&Actions::default());
        let g = w.guard.as_ref().unwrap();
        assert!(g.live() && g.time == t::BOAT_TIME && g.max == t::BOAT_STURDY);
        let (lo, hi) = d.deck;
        for e in w.enemies.iter().filter(|e| e.raid.is_some()) {
            assert!(matches!(e.kind, Kind::Crayfish | Kind::Strider));
            assert!(
                e.pos.cmpge(lo).all() && e.pos.cmple(hi).all(),
                "배 위에 선다"
            );
        }
        // 통나무 줄에 서 있으면 맞고 서쪽으로 밀린다 — 오는 통나무마다 그 줄 한가운데에 선다.
        let mid = (lo.x + hi.x) * 0.5;
        let (mut hurt, mut split) = (false, false);
        for _ in 0..((t::LOG_FIRST + t::LOG_EVERY * 3.0) / t::TICK_DT) as usize {
            w.enemies.retain(|e| e.raid.is_none());
            let next = w
                .drift
                .as_ref()
                .unwrap()
                .logs
                .iter()
                .filter(|l| l.x > mid)
                .min_by(|a, b| a.x.total_cmp(&b.x))
                .copied();
            if let Some(l) = next {
                w.player.pos = vec2(mid, l.y);
                w.player.prev_pos = w.player.pos;
                w.player.vel = Vec2::ZERO;
            }
            let near = next.is_some_and(|l| l.rolling() && l.x - mid < 26.0);
            if hurt && near && !split {
                w.player.open_parry_for_test(vec2(1.0, 0.0));
            }
            let (hp, n) = (w.player.hp, w.drift.as_ref().unwrap().logs.len());
            w.tick(&Actions::default());
            if w.player.hp < hp {
                assert!(w.player.vel.x < 0.0, "서쪽으로 밀린다");
                hurt = true;
            } else if hurt && near && w.drift.as_ref().unwrap().logs.len() < n {
                split = true;
            }
        }
        assert!(hurt, "통나무에 맞았다");
        assert!(split, "받아쳐 쪼갰다");
        // 무리를 다 잡아도 시간이 남으면 끝나지 않는다.
        w.adv.events.clear();
        let left = w.guard.as_ref().unwrap().left();
        assert!(left > 1.0);
        for _ in 0..((left - 0.5) / t::TICK_DT) as usize {
            w.enemies.retain(|e| e.raid.is_none());
            w.tick(&Actions::default());
        }
        assert!(w.guard.as_ref().unwrap().live(), "섬에 닿기 전");
        for _ in 0..(1.0 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::GuardEnded)));
        assert!(w.boat_near().is_none(), "섬에 닿을 차례 전엔 내리지 않는다");
        // 앱: 둘째 토막을 넘긴다 → 짐은 장면 동안 배에 남고, 뱃머리에서 섬으로 내린다.
        assert!(crate::lore::record_ferry_part(&mut p, 2));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        assert!(w.guard.is_some(), "닿는 장면 동안 짐은 그대로");
        w.player.pos = d.bow();
        assert!(w.boat_near().is_some());
        assert_eq!(w.interactable(), Some(Interact::Boat));
        w.use_boat();
        assert!(w.adv.fade.is_some());
        assert_eq!(
            w.adv.way.map(|wy| (wy.to, wy.arrive)),
            Some((crate::wild::Spot::Region(crate::wild::FERRY), Some('3')))
        );
    }

    /// 둥지 어귀(H-4, 0347): 무리는 바람 고리 한가운데. `herd` 전에는 곁에 서도 지키기가 시작되지 않고, 모모는 `Q`에 선다.
    /// 기록이 `herd`를 시작하면 모모가 그 자리에서 동행이 되고, 지키기가 시작된다. 둘째 물결에 손 칸이 가득 차며
    /// `GuardBeat::Teach`, 처음 함께 치기 뒤 `GuardBeat::Together`(한 번), 물결이 다 끝나면 `Venture(GuardEnded)`.
    #[test]
    fn ch2_herd_starts_with_momo_and_teaches_together() {
        use crate::adventure::{AdvEvent, GuardBeat};
        use crate::lore::{Folk, Lore};
        use crate::ventures::Fact;
        let mut p = crate::profile::Profile::default();
        prep_c2_hill_herd(&mut p);
        let mut w = build(Scenario::Ch2Full(Some('2')));
        w.adv.lore = Lore::of(&p);
        w.enemies.clear();
        w.player.hp = 999;
        let g = w.guard.as_ref().unwrap().at;
        let ring =
            crate::wild::ring_center(crate::wild::REGIONS[crate::wild::HILL_FULL].rows).unwrap();
        assert!(g.distance(ring) < 24.0, "무리는 고리 한가운데");
        assert!(
            w.room.wind.as_ref().unwrap().at(g).is_none(),
            "무리 자리는 잔잔하다"
        );
        let momo = w
            .folk_here()
            .into_iter()
            .find(|(f, _)| *f == Folk::Momo)
            .map(|(_, q)| q)
            .expect("모모가 둥지 어귀에");
        w.player.pos = momo;
        w.player.prev_pos = momo;
        for _ in 0..30 {
            w.tick(&Actions::default());
        }
        assert!(
            w.guard.as_ref().unwrap().clock.is_none(),
            "herd 전에는 시작하지 않는다"
        );
        assert!(w.companion.is_none());
        // 말을 걸었다: 기록이 herd를 시작하고 앱이 Lore를 넣는다(`App::sync_lore`).
        let m = crate::lore::meet(Folk::Momo, crate::lore::site_of(w.adv.region), &w.adv.lore);
        assert!(crate::lore::record_meet(&mut p, m));
        w.adv.lore = Lore::of(&p);
        w.sync_companion();
        let c = w.companion.expect("모모가 동행으로");
        assert!(c.pos.distance(momo) < 1.0, "서 있던 자리에서");
        assert!(w.folk_here().iter().all(|(f, _)| *f != Folk::Momo));
        w.tick(&Actions::default());
        assert!(w.guard.as_ref().unwrap().live(), "곁에 있으니 바로 시작");
        assert!(w.fighting(), "지키기는 싸움 한가운데");
        // 물결은 고리 안쪽(바람 칸이 아닌 곳)에서 솟는다.
        let wind = w.room.wind.clone().unwrap();
        assert!(w
            .enemies
            .iter()
            .filter(|e| e.raid.is_some())
            .all(|e| wind.at(e.pos).is_none() && e.pos.distance(g) > 20.0));
        // 둘째 물결까지: 무리를 잡아 가며.
        w.adv.events.clear();
        let mut taught = false;
        for _ in 0..((t::GUARD_WAVES[1].0 + 0.5) / t::TICK_DT) as usize {
            for e in w.enemies.iter_mut().filter(|e| e.raid.is_some()) {
                e.alive = false;
            }
            w.tick(&Actions::default());
            if w.adv
                .events
                .contains(&AdvEvent::GuardBeat(GuardBeat::Teach))
            {
                taught = true;
                break;
            }
        }
        assert!(taught, "둘째 물결에 가르친다");
        assert!(w.hand.full());
        // 모모 곁에서 특기: 함께 치기 → 차기 뒤에 포포의 한마디(한 번).
        let c = w.companion.unwrap();
        w.player.pos = c.pos + vec2(8.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.adv.events.clear();
        w.tick(&Actions {
            special: true,
            ..Default::default()
        });
        for _ in 0..40 {
            w.tick(&Actions::default());
        }
        let cheers = w
            .adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::GuardBeat(GuardBeat::Together))
            .count();
        assert_eq!(cheers, 1);
        assert!(w.guard.as_ref().unwrap().cheered);
        // 끝까지: 물결을 다 잡으면 끝, 사건이 끝난다.
        for _ in 0..((t::GUARD_TIME + 1.0) / t::TICK_DT) as usize {
            for e in w.enemies.iter_mut().filter(|e| e.raid.is_some()) {
                e.alive = false;
            }
            w.tick(&Actions::default());
            if w.guard.as_ref().unwrap().end.is_some() {
                break;
            }
        }
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::GuardEnded)));
        assert!(!w.fighting());
    }

    /// T2: 달리다 턱 쪽으로 가면 기다리지 않고 바로 뛰어내린다(모모·도토).
    #[test]
    fn ch2_running_drops_off_a_ledge_at_once() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Heights);
        w.enemies.clear();
        w.player.kit = crate::equipment::Character::Momo;
        w.player.moveset = &crate::moveset::KICKS;
        // 턱에서 네 칸 위: 깡충이 내려앉아 달리기로 들어선 뒤에 턱에 닿는다.
        w.player.pos = cell_center(7, 3);
        w.player.prev_pos = w.player.pos;
        let down = |dodge: bool| Actions {
            move_dir: vec2(0.0, 1.0),
            dodge,
            dodge_held: true,
            ..Default::default()
        };
        w.tick(&down(true));
        let mut dropped = false;
        for _ in 0..90 {
            let ran = matches!(w.player.state, crate::player::State::Run { .. });
            w.tick(&down(false));
            if matches!(w.player.state, crate::player::State::Drop { .. }) {
                dropped = ran;
                break;
            }
        }
        assert!(
            dropped,
            "달리던 틱에서 바로 뛰어내린다: {:?}",
            w.player.state
        );
    }

    /// T2 탄의 단: 쏜 단 밖으로 나가면(비탈을 올라가면) 사라지고, 다른 단의 것은 맞히지 않는다.
    #[test]
    fn ch2_shots_keep_to_their_level() {
        use crate::enemy::Projectile;
        let w = build(Scenario::Ch2Heights);
        let h = w.room.heights.as_ref().unwrap();
        let slope = h.slopes().next().expect("비탈");
        let low = h.level(slope);
        // 비탈 아래 칸에서 비탈 쪽으로 쏜다: 비탈 너머 높은 단에 들어서면 사라진다.
        let below = slope + vec2(0.0, 32.0);
        assert_eq!(h.level(below), low, "비탈 아래는 아래 단");
        let mut p = Projectile {
            pos: below,
            prev_pos: below,
            vel: vec2(0.0, -120.0),
            alive: true,
            friendly: false,
            level: 0,
        };
        for _ in 0..90 {
            p.update(&w.room, t::TICK_DT);
            if !p.alive {
                break;
            }
            assert!(
                h.mask(p.pos) & (1 << low) != 0,
                "제 단 안에서만 {:?}",
                p.pos
            );
        }
        assert!(!p.alive, "높은 단에 들어서지 못했다");
        let up = slope - vec2(0.0, 32.0);
        assert!(!p.reaches(&w.room, up) && p.reaches(&w.room, below));
    }

    /// T2 적의 길: 위 단의 적은 비탈로 돌아가지 않고 턱에서 뛰어내려 아래의 플레이어에게 온다.
    #[test]
    fn ch2_walkers_drop_off_ledges_toward_the_player() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Heights);
        w.enemies.clear();
        w.spawn_mob(Kind::FieldMouse, cell_center(7, 7));
        w.enemies[0].asleep = false;
        w.player.pos = cell_center(7, 13);
        w.player.prev_pos = w.player.pos;
        w.player.hp = 99;
        let mut landed = None;
        for n in 0..120 {
            w.tick(&Actions::default());
            let e = &w.enemies[0];
            if w.room.same_level(e.pos, w.player.pos) && e.arriving().is_some() {
                landed = Some(n);
                break;
            }
        }
        let n = landed.expect("턱에서 뛰어내렸다");
        assert!(n < 60, "곧바로 ({n}틱)");
        assert!(
            w.enemies[0].pos.distance(cell_center(7, 10)) < 20.0,
            "턱 아래"
        );
    }
    /// P4 황새: 날갯바람은 바람막이(선 큰 풀) 밖의 플레이어만 민다. 반 아래면 바람 하나에 가장 가까운 풀 무더기 하나가 아주 눕는다.
    #[test]
    fn ch2_stork_gust_pushes_only_the_unsheltered() {
        use crate::enemy::State;
        use crate::map::cell_center;
        let gust_for = |at: Vec2, roused: bool| {
            let mut w = build(Scenario::Ch2Stork(false));
            w.no_damage = true;
            w.room.thorns.clear();
            let e = &mut w.enemies[0];
            e.state = State::Howl {
                time: t::STORK_GUST_WARN + 0.01,
            };
            e.facing = vec2(1.0, 0.0);
            e.wake_delay = 99.0; // 수를 멈춰 둔다(바람만 본다).
            e.roused = roused;
            w.player.pos = at;
            w.player.prev_pos = at;
            for _ in 0..30 {
                w.tick(&Actions::default());
            }
            (w.player.pos.x - at.x, w)
        };
        let (open, _) = gust_for(cell_center(8, 8), false);
        assert!(open > 20.0, "트인 자리는 밀린다 {open}");
        // 왼쪽 아래 무더기(4·5, 9·10)의 바람 아래.
        let (lee, _) = gust_for(cell_center(6, 9), false);
        assert!(lee.abs() < 1.0, "풀 뒤는 그대로 {lee}");
        let (lee, w) = gust_for(cell_center(6, 9), true);
        assert!(lee > 20.0, "반 아래: 곁의 무더기가 눕고 밀린다 {lee}");
        let g = w.room.grass.as_ref().unwrap();
        assert!(!g.standing(cell_center(5, 9)), "곁의 무더기가 누웠다");
        assert!(g.standing(cell_center(19, 3)), "먼 무더기는 그대로");
    }

    /// P4 황새 반 아래 줄: 체력 반에서 시작해 깨어나자마자 둥지가 기운다(2단계).
    #[test]
    fn ch2_stork_half_line_starts_roused() {
        let mut w = build(Scenario::Ch2Stork(true));
        for _ in 0..(1.2 / t::TICK_DT) as usize {
            w.tick(&Actions::default()); // 깨어나는 1초 뒤.
        }
        let e = &w.enemies[0];
        assert!(e.roused && e.hp * 2 <= e.max_hp, "{}/{}", e.hp, e.max_hp);
    }

    /// P4 황새: 외나무 건너편의 플레이어에게 곧게 박히지 않고 나무를 돌아온다.
    #[test]
    fn ch2_stork_walks_around_the_lone_tree() {
        let mut w = build(Scenario::Ch2Stork(false));
        w.no_damage = true;
        let mut near = f32::MAX;
        for _ in 0..(5.0 / t::TICK_DT) as usize {
            w.tick(&Actions::default());
            near = near.min(w.enemies[0].pos.distance(w.player.pos));
        }
        assert!(near < t::STORK_SWEEP_NEAR * 1.5, "다가왔다 {near}");
    }

    /// P4 황새: 날갯바람에 가장자리 덤불까지 밀려도 바람 하나에 한 번만 찔린다(그 뒤로는 밀지 않는다).
    #[test]
    fn ch2_stork_gust_pricks_once_at_the_edge() {
        use crate::enemy::State;
        let mut w = build(Scenario::Ch2Stork(false));
        let e = &mut w.enemies[0];
        e.state = State::Howl {
            time: t::STORK_GUST_WARN,
        };
        e.facing = vec2(1.0, 0.0);
        e.wake_delay = 99.0;
        let at = crate::map::cell_center(16, 8);
        w.player.pos = at;
        w.player.prev_pos = at;
        let hp = w.player.hp;
        for _ in 0..((t::STORK_GUST_TIME / t::TICK_DT) as usize) {
            w.tick(&Actions::default());
        }
        assert!(w.yard.as_ref().unwrap().pricked, "덤불까지 밀렸다");
        assert_eq!(w.player.hp, hp - 1, "한 번만");
    }

    /// P4 황새: 떨군 가지는 닿는 순간 맞고, 누운 동안 바람막이다. 체력이 다하면 주저앉고(치우지 않는다) 싸움이 그친다.
    #[test]
    fn ch2_stork_branches_land_shelter_and_the_stork_sits_down() {
        let mut w = build(Scenario::Ch2Stork(false));
        w.no_damage = true;
        w.room.thorns.clear();
        w.enemies[0].wake_delay = 99.0;
        let at = w.player.pos;
        w.drop_branches();
        assert_eq!(w.yard.as_ref().unwrap().branches.len(), t::STORK_BRANCHES);
        let mut hit = false;
        for _ in 0..((t::STORK_BRANCH_FALL / t::TICK_DT) as usize + 2) {
            let hp = w.player.hp;
            w.player.pos = at;
            w.tick(&Actions::default());
            hit |= w.player.is_invulnerable() && w.player.hp == hp;
        }
        assert!(hit, "발밑의 가지에 맞았다");
        let y = w.yard.as_ref().unwrap();
        assert!(y.branches.iter().all(|b| b.lying()));
        let lee = y.branches[0].pos + vec2(14.0, 0.0);
        assert!(crate::wild::sheltered(
            lee,
            vec2(1.0, 0.0),
            None,
            &y.branches
        ));
        w.enemies[0].hurt(999, vec2(1.0, 0.0), 0.0, 0.0);
        for _ in 0..30 {
            w.tick(&Actions::default()); // 맞은 히트스톱이 남아 있을 수 있다.
        }
        assert_eq!(w.enemies.len(), 1, "치우지 않는다");
        assert!(w.enemies[0].spent);
        let y = w.yard.as_ref().unwrap();
        assert!(y.calm && y.branches.is_empty());
        assert!(w.loot.is_empty(), "아무것도 떨어뜨리지 않는다");
    }

    /// P3 햇볕 언덕 한 장: 표시 자리마다 어귀(P)에서 걸어 닿고, 가장 높은 마루(5)에서 어귀로 돌아올 수 있다.
    #[test]
    fn ch2_waterwood_is_walkable_end_to_end() {
        let w = build(Scenario::Ch2Water(None));
        let start = w.player.pos;
        let g = w.room.grid.as_ref().unwrap();
        assert_eq!((g.w, g.h), (72, 48));
        let rows = crate::wild::REGIONS[crate::wild::WATERWOOD].rows;
        let p = crate::map::parse(rows);
        let to_start = crate::chase::Flow::build(&w.room, start).unwrap();
        for (m, at) in &p.marks {
            assert!(to_start.reaches(*at), "{m}에서 어귀로");
            assert!(!w.room.is_solid(*at, 3.0), "{m} 자리가 막혔다");
        }
        assert_eq!(crate::wild::house_blockers(rows).len(), 5, "집 다섯");
        assert!(!w.room.bed.is_empty() && !w.room.pools.is_empty());
        // 웅덩이는 마른 바닥 안(곁)에 놓인다 — 바닥 밖 풀밭 한가운데의 물은 없다.
        for p in &w.room.pools {
            assert!(
                w.room.bed.iter().any(|b| (*b - *p).length() <= 16.0 * 1.5),
                "웅덩이 {p}가 바닥에서 떨어졌다"
            );
        }
    }

    /// M5-2: 둑 밑·나루도 표시 자리마다 든 자리에서 걸어 닿는다 — 둑 위의 다루(`L`)만 빼고(오르는 턱은 `weir`).
    /// 깊은 물은 물로 굽고 막는다(못 들어간다), 얕은 가장자리는 걷는다.
    #[test]
    fn ch2_dam_and_ferry_are_walkable_but_deep_water_stops() {
        for (sc, region, size) in [
            (Scenario::Ch2Dam(None), crate::wild::DAM, (48, 42)),
            (Scenario::Ch2Ferry(None), crate::wild::FERRY, (64, 48)),
        ] {
            let w = build(sc);
            let g = w.room.grid.as_ref().unwrap();
            assert_eq!((g.w, g.h), size);
            let rows = crate::wild::REGIONS[region].rows;
            let to_start = crate::chase::Flow::build(&w.room, w.player.pos).unwrap();
            for (m, at) in &crate::map::parse(rows).marks {
                // 둑 허리 서쪽(둑길 어귀 `<`·`5`)은 물이 찬 동안 첫 물목 묶음에 끊겨 있다 — 물목을 쳐서 뺀다(0370).
                if region == crate::wild::DAM
                    && *m != '}'
                    && (19..=21).contains(&((at.y / 16.0) as i32))
                    && at.x < 11.0 * 16.0
                {
                    assert!(!to_start.reaches(*at), "허리 서쪽은 찬 물 너머");
                    continue;
                }
                // 서쪽 못가와 돌기둥(0374)은 물문이 나기 전엔 찬 물 너머.
                if region == crate::wild::DAM
                    && matches!(*m, crate::wild::EBB_MARK | crate::wild::PILLAR_MARK)
                {
                    assert!(!to_start.reaches(*at), "못가는 물문 전엔 물 너머");
                    continue;
                }
                // 나루 동쪽 기슭(둑길로 돌아오면 서는 `5`)은 배로만.
                if region == crate::wild::FERRY && *m == '5' {
                    assert!(!to_start.reaches(*at), "동쪽 기슭은 배로만");
                    continue;
                }
                if region == crate::wild::FERRY && matches!(*m, '3' | '0') {
                    assert!(
                        !to_start.reaches(*at),
                        "섬은 배로만(0365) — 섬의 구멍도(0366)"
                    );
                    continue;
                }
                assert!(to_start.reaches(*at), "지도 {region}: {m}에서 든 자리로");
            }
            // 둑 위·허리(0370·0371): 턱으로 뛰어내려 둑 밑까지 걸어 내려오지만(위의 표시들이 든 자리에 닿는다), 거꾸로는 못 오른다 —
            // 허리는 나루 동쪽 기슭의 둑길로 들고, 둑 위는 콩이를 디딤돌로.
            if region == crate::wild::DAM {
                let mark = |c: char| {
                    crate::map::parse(rows)
                        .marks
                        .iter()
                        .find(|(m, _)| *m == c)
                        .unwrap()
                        .1
                };
                let to_top = crate::chase::Flow::build(&w.room, mark('j')).unwrap();
                assert!(!to_top.reaches(w.player.pos), "둑 밑에서 둑 위로 못 오른다");
                assert!(
                    !to_top.reaches(mark('g')),
                    "둑 허리에서 둑 위로 못 오른다(콩이 없이)"
                );
                assert!(
                    to_start.reaches(mark('g')),
                    "허리 동쪽 끝은 턱으로 둑 밑에 내려선다"
                );
                let to_waist = crate::chase::Flow::build(&w.room, mark('5')).unwrap();
                assert!(
                    !to_waist.reaches(w.player.pos),
                    "둑 밑에서 둑 허리로 못 오른다"
                );
            }
            let deep = crate::wild::cells_of(rows, crate::wild::DEEP_MARK);
            assert!(!deep.is_empty());
            // 깊은 물의 모든 글자(T5 — 배 댈 곳·갈대·물살도)는 막고 물로 굽는다.
            for (y, r) in rows.iter().enumerate() {
                for (x, c) in r.chars().enumerate() {
                    if !crate::wild::is_deep(c) {
                        continue;
                    }
                    let d = crate::map::cell_center(x, y);
                    assert!(w.room.is_solid(d, 3.0), "깊은 물 {c} {d}는 막는다");
                    assert!(
                        w.room.pools.contains(&d) || w.room.stream_at(d).is_some(),
                        "깊은 물 {c} {d}도 물로 굽는다"
                    );
                }
            }
            for q in crate::wild::cells_of(rows, crate::wild::POOL_MARK) {
                assert!(!w.room.is_solid(q, 3.0), "얕은 물 {q}는 걷는다");
            }
            // 물방개(M5-3)는 얕은 물 칸에 잠겨 있다 — 그 칸도 물이고 막지 않는다.
            for q in crate::wild::cells_of(rows, crate::wild::DIVER_MARK) {
                assert!(
                    w.room.water_at(q) && !w.room.is_solid(q, 1.0),
                    "물방개 {q}는 얕은 물에"
                );
                assert!(w
                    .enemies
                    .iter()
                    .any(|e| e.kind == crate::enemy::Kind::DivingBeetle && e.pos == q));
            }
            assert_eq!(w.camps().len(), 1, "야영 자리 하나");
            assert_eq!(
                crate::lore::site_of(Some(region)),
                Some(crate::atlas::WATER)
            );
        }
        // 물가 숲 세 장의 야영 자리 번호는 이어 센다(아랫마을 1 · 둑 밑 2 · 나루 3).
        assert_eq!(crate::wild::camp_base(crate::wild::WATERWOOD), 0);
        assert_eq!(crate::wild::camp_base(crate::wild::DAM), 1);
        assert_eq!(crate::wild::camp_base(crate::wild::FERRY), 2);
    }

    /// W-3(M5-2): 물벽(`Cue::Wash`)이 둘을 나루(②)의 떠밀려 닿는 자리로 옮기고 `Fact::Washed`를 알린다.
    /// 아랫마을 개울 아래의 통나무 더미는 그 일이 끝나기 전엔 막고, 끝난 뒤엔 걷힌다 — 나루까지 걸어 내려간다.
    #[test]
    fn ch2_the_water_wall_washes_you_to_the_ferry_and_clears_the_logs() {
        use crate::adventure::AdvEvent;
        use crate::ventures::Fact;
        let mut w = build(Scenario::Ch2Dam(Some('1')));
        w.adv.events.clear();
        let at = w.player.pos;
        w.cue(crate::world::Cue::Wash, at - vec2(0.0, 120.0));
        assert!(w.washing && w.adv.fade.is_some());
        w.take_way();
        assert_eq!(w.adv.region, Some(crate::wild::FERRY));
        let one = crate::map::parse(crate::wild::REGIONS[crate::wild::FERRY].rows)
            .marks
            .into_iter()
            .find(|(m, _)| *m == '1')
            .unwrap()
            .1;
        assert!(w.player.pos.distance(one) < 1.0, "떠밀려 닿는 자리");
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::Washed)));
        assert!(!w.washing);

        let rows = crate::wild::REGIONS[crate::wild::WATERWOOD].rows;
        let logs = crate::wild::cells_of(rows, crate::wild::LOG_MARK);
        let below = crate::map::parse(rows)
            .marks
            .into_iter()
            .find(|(m, _)| *m == '8')
            .unwrap()
            .1;
        let way = crate::wild::cells_of(rows, 'v')[0];
        let mut v = build(Scenario::Ch2Water(None));
        assert!(
            logs.iter().all(|l| v.room.is_solid(*l, 3.0)),
            "통나무 더미가 막는다"
        );
        let flow = crate::chase::Flow::build(&v.room, below).unwrap();
        assert!(!flow.reaches(way), "나루로 가는 길이 막혔다");
        v.adv.facts.push((crate::wild::WATERWOOD, Fact::Washed));
        v.apply_facts();
        assert!(logs.iter().all(|l| !v.room.is_solid(*l, 3.0)), "쓸려 갔다");
        let flow = crate::chase::Flow::build(&v.room, below).unwrap();
        assert!(flow.reaches(way), "나루로 걸어 내려간다");
        assert!(
            crate::wild::house_blockers(rows)
                .iter()
                .all(|h| v.room.is_solid(h.center(), 3.0)),
            "집은 그대로"
        );
    }

    #[test]
    fn ch2_full_hill_is_walkable_end_to_end() {
        let w = build(Scenario::Ch2Full(None));
        let start = w.player.pos;
        let g = w.room.grid.as_ref().unwrap();
        assert_eq!((g.w, g.h), (96, 48));
        let to_start = crate::chase::Flow::build(&w.room, start).unwrap();
        let p = crate::map::parse(crate::wild::REGIONS[crate::wild::HILL_FULL].rows);
        assert!(p.marks.len() >= 6, "표시 여섯");
        for (m, at) in &p.marks {
            assert!(to_start.reaches(*at), "{m}에서 어귀로");
            let from_start = crate::chase::Flow::build(&w.room, *at).unwrap();
            assert!(from_start.reaches(start), "어귀에서 {m}로");
        }
        assert!(w.guard.is_some(), "둥지 어귀의 갇힌 무리");
        assert!(w.room.wind.is_some() && w.room.grass.is_some());
    }

    /// 초록 가장자리(M3, 0335): 길머리 쪽 어귀에서 표시 모두·마루·언덕 쪽 끝까지 걸어 닿고, 굴 터에 다가가면 개미가 다 깨고,
    /// 다 잡으면 씨앗 + `NestCleared` 한 번, 그 뒤로는 깨어나도 굴 터의 개미가 없다. 마루에 서면 언덕이 보인다.
    #[test]
    fn ch2_verge_nest_wakes_together_and_stays_cleared() {
        use crate::adventure::AdvEvent;
        use crate::ventures::Fact;
        use crate::wild::{REGIONS, VERGE};
        let mut w = World::wild(VERGE, Some('1'));
        let start = w.player.pos;
        let p = crate::map::parse(REGIONS[VERGE].rows);
        let to_start = crate::chase::Flow::build(&w.room, start).unwrap();
        for (m, at) in &p.marks {
            assert!(to_start.reaches(*at), "{m}에서 어귀로");
        }
        let exit = REGIONS[VERGE].way_centers()[1];
        assert!(to_start.reaches(exit), "언덕 쪽 끝");
        let n = w.nest.expect("굴 터");
        let ants = |w: &World| {
            w.enemies
                .iter()
                .filter(|e| e.alive && e.leash.as_ref().is_some_and(|l| n.holds(l.nest)))
                .count()
        };
        assert_eq!(ants(&w), 5);
        assert!(w.enemies.iter().all(|e| e.asleep));
        // 굴 터 곁(아직 어느 개미의 깨는 거리 밖)에 서면 다 깬다.
        let near = n.at + vec2(-60.0, 0.0);
        w.player.pos = near;
        w.player.prev_pos = near;
        w.player.hp = 99;
        w.tick(&Actions::default());
        assert!(w.nest.unwrap().woke);
        assert!(w
            .enemies
            .iter()
            .filter(|e| e.leash.as_ref().is_some_and(|l| n.holds(l.nest)))
            .all(|e| !e.asleep));
        // 쓰러졌다 깨면 개미는 잠든 채 되살아나고 굴 터도 처음부터.
        w.wild_respawn();
        assert!(!w.nest.unwrap().woke && ants(&w) == 5);
        for e in w
            .enemies
            .iter_mut()
            .filter(|e| e.leash.as_ref().is_some_and(|l| n.holds(l.nest)))
        {
            e.alive = false;
        }
        w.nest = Some(crate::wild::Nest { woke: true, ..n });
        let seeds = w.loot.len();
        w.adv.events.clear();
        w.tick(&Actions::default());
        assert!(w.adv.events.contains(&AdvEvent::Venture(Fact::NestCleared)));
        assert!(w.nest.is_none());
        assert!(w.loot.len() >= seeds + t::NEST_REWARD_SEEDS, "씨앗");
        w.wild_respawn();
        assert!(
            w.nest.is_none() && ants(&w) == 0,
            "다 잡은 굴 터는 비어 있다"
        );
        // 마루(전망 자리 `5`)에 서면 언덕이 보인다.
        let ridge = p.marks.iter().find(|(m, _)| *m == '5').unwrap().1;
        w.player.pos = ridge;
        w.player.prev_pos = ridge;
        w.adv.events.clear();
        w.tick(&Actions::default());
        assert!(w
            .adv
            .events
            .contains(&AdvEvent::Vantage(crate::atlas::HILL)));
    }

    #[test]
    fn ch2_dragged_enemy_goes_home_to_sleep() {
        use crate::map::cell_center;
        let mut w = build(Scenario::Ch2Wild(None));
        // 아래 들판에서 자는 들쥐(29, 22)를 왼쪽으로 끌고 갔다고 둔다.
        let i = w
            .enemies
            .iter()
            .position(|e| e.pos.distance(cell_center(29, 22)) < 8.0)
            .expect("들판의 들쥐");
        let mut e = w.enemies.swap_remove(i);
        w.enemies = Vec::new();
        let nest = e.pos;
        e.asleep = false;
        e.pos = nest - vec2(150.0, 0.0);
        e.prev_pos = e.pos;
        w.enemies.push(e);
        // 플레이어는 멀리(깨우지 않게).
        w.player.pos = nest - vec2(330.0, 0.0);
        w.player.prev_pos = w.player.pos;
        w.player.hp = 99;
        let mut slept = false;
        // 깬 들쥐는 먼저 플레이어 쪽으로 더 끌려 나왔다가, 5초가 지나면 돌아선다.
        for _ in 0..((t::LEASH_TIME + 20.0) / t::TICK_DT) as usize {
            w.tick(&Actions::default());

            if w.enemies[0].asleep {
                slept = true;
                break;
            }
        }
        assert!(slept, "돌아가 잔다: {:?}", w.enemies[0].pos);
        assert!(w.enemies[0].pos.distance(nest) <= t::LEASH_HOME + 1.0);
    }

    /// 정원 숨은 싸움의 지름길(0462): 돌담 굴 뜰의 사마귀가 쓰러지면 씨앗과 알림 한 번, 장면의 `Cue::WallGap`이 잔디와
    /// 뜰 사이 돌담을 튼다. 기록이 이긴 것을 알면 다시 지은 정원엔 사마귀가 없고 틈은 처음부터 트여 있다.
    #[test]
    fn beating_the_garden_mantis_opens_the_wall() {
        use crate::adventure::AdvEvent;
        use crate::enemy::Kind;
        use crate::lore::Lore;
        use crate::world::World;
        let mut p = crate::profile::Profile::default();
        prep_c2_stone_done(&mut p);
        let mut w = build(Scenario::Ch2Canopy(crate::wild::GARDEN, Some('6')));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        w.no_damage = true;
        let gap = w.wall_gap();
        assert_eq!(gap.len(), 4, "두 칸 담의 헐거운 칸 넷");
        let shut = |w: &World| gap.iter().all(|c| w.room.is_solid(*c, 3.0));
        assert!(shut(&w), "이기기 전엔 담 그대로");
        let m = w
            .enemies
            .iter()
            .position(|e| e.kind == Kind::Mantis)
            .expect("정원의 사마귀");
        w.tick(&Actions::default());
        w.enemies[m].alive = false;
        w.adv.events.clear();
        let seeds = w.loot.len();
        for _ in 0..3 {
            w.tick(&Actions::default());
        }
        assert!(w.loot.len() >= seeds + crate::errands::MANTIS_SEEDS as usize);
        let downs = |w: &World| {
            w.adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::MantisDown)
                .count()
        };
        assert_eq!(downs(&w), 1);
        assert!(shut(&w), "장면 전엔 아직 담");
        // 장면: 포포와 함께 민다.
        p.set(crate::errands::MANTIS_KEY);
        w.adv.lore = Lore::of(&p);
        let mut c = crate::cutscene::garden_mantis_down(&w);
        let skip = Actions {
            cancel: true,
            ..Default::default()
        };
        c.update(&skip, 1.0 / 60.0, &mut w);
        assert!(c.is_done());
        assert!(w.gap_open && !shut(&w), "담이 트였다");
        // 다시 지은 정원: 사마귀가 없고 틈이 트인 채.
        let mut v = build(Scenario::Ch2Canopy(crate::wild::GARDEN, Some('6')));
        v.adv.lore = Lore::of(&p);
        v.apply_facts();
        assert!(v.enemies.iter().all(|e| e.kind != Kind::Mantis));
        assert!(gap.iter().all(|c| !v.room.is_solid(*c, 3.0)));
    }

    /// 새 사람들의 등불(0472)의 월드: 기록 그대로 지역을 세운다.
    fn lamp_world(p: &crate::profile::Profile, region: usize, start: char) -> World {
        let mut w = World::wild(region, Some(start));
        w.adv.lore = crate::lore::Lore::of(p);
        w.apply_facts();
        w.enemies.retain(|e| e.spent);
        w.tick(&Actions::default());
        w
    }

    /// 다섯이 사는 자리(지역, 개발 시작 글자, 표 번호).
    const LAMP_HOMES: [(usize, char, usize); 5] = {
        use crate::road_lamps as rl;
        [
            (crate::wild::TRAILHEAD, 'P', rl::RAMI),
            (crate::wild::FERRY, 'P', rl::MIRU),
            (crate::wild::BOUGHS, 'P', rl::HAMI),
            (crate::wild::GARDEN, 'P', rl::TORI),
            (crate::wild::PASS, 'P', rl::JOCHEONG),
        ]
    };

    /// 등불은 사람마다 제자리에, 디딜 땅에 서고, 사람보다 등불에 가까우면 등불 버튼·사람에 가까우면 말 걸기.
    /// 등불을 다 밝히면 버튼은 없고 등불만 남는다. 부탁이 끝나기 전엔 등불도 없다.
    #[test]
    fn road_lamps_stand_by_their_people() {
        use crate::adventure::Interact;
        use crate::road_lamps as rl;
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        let mut lit = p.clone();
        prep_c2_road_lamps_lit(&mut lit);
        let mut early = crate::profile::Profile::default();
        prep_c2_stone_done(&mut early);
        for (region, at, i) in LAMP_HOMES {
            assert_eq!(rl::level(&p, i), 0);
            let mut w = lamp_world(&p, region, at);
            let (k, q, level) = w.road_lamp().unwrap_or_else(|| panic!("등불 {i}"));
            assert_eq!((k, level), (i, 0));
            assert!(!w.room.is_solid(q, 3.0), "{i}: 등불은 빈 땅에 {q}");
            // 등불 바로 바깥쪽에 서면 등불.
            let out = rl::ALL[i].off.normalize() * 5.0;
            let stand = [q, q + out, q + vec2(0.0, 5.0), q + vec2(out.x, 5.0)]
                .into_iter()
                .find(|s| !w.room.is_solid(*s, 5.0))
                .unwrap_or_else(|| panic!("{i}: 등불 곁에 설 자리"));
            w.player.pos = stand;
            assert_eq!(w.interactable(), Some(Interact::Lamp(i)), "{i}");
            let a = w.interact_anchor().expect("말풍선");
            assert!(a.distance(q) < 40.0);
            // 사람 쪽에 서면 등불이 아니다.
            w.player.pos = q - rl::ALL[i].off + vec2(0.0, 6.0);
            assert_ne!(
                w.interactable(),
                Some(Interact::Lamp(i)),
                "{i}: 말 걸기가 먼저"
            );
            // 다 밝힌 뒤.
            let mut w = lamp_world(&lit, region, at);
            assert_eq!(w.road_lamp().map(|l| l.2), Some(2));
            w.player.pos = stand;
            assert_ne!(w.interactable(), Some(Interact::Lamp(i)));
            assert!(
                lamp_world(&early, region, at).road_lamp().is_none(),
                "{i}: 부탁 전"
            );
        }
    }

    /// 다루가 물문을 보는 날이 아니면 미루는 물문 곁 — 거기서도 등불은 빈 땅에.
    #[test]
    fn mirus_lamp_follows_her_to_the_water_gate() {
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        let found: Vec<bool> = [0, 1]
            .into_iter()
            .map(|n| {
                p.set_count(crate::lore::GATE_TURN_KEY, n);
                let w = lamp_world(&p, crate::wild::DAM, 'P');
                w.road_lamp().is_some_and(|(_, q, _)| {
                    assert!(!w.room.is_solid(q, 3.0), "물문 곁 등불 {q}");
                    true
                })
            })
            .collect();
        assert_eq!(
            found.iter().filter(|f| **f).count(),
            1,
            "하루는 여기, 하루는 나루"
        );
    }

    /// 물음: 넉넉하면 답 둘(나눠 준다·다음에)에 값 한 줄, 모자라면 "다음에"만. 불은 장면이 켠다.
    #[test]
    fn giving_a_lamp_asks_first() {
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        for (region, at, i) in LAMP_HOMES {
            let mut w = lamp_world(&p, region, at);
            let rich = crate::cutscene::road_lamp_ask(&w, i, 500).expect("물음");
            assert!(rich
                .note
                .as_ref()
                .is_some_and(|n| n.contains("120") && n.contains("500")));
            assert!(crate::cutscene::road_lamp_ask(&w, i, 10).is_some());
            // 등불에 붙어 서 있으면 비켜설 자리가 있다.
            w.player.pos = w.road_lamp().expect("등불").1 + vec2(0.0, 2.0);
            assert!(w.lamp_aside().is_some(), "{i}: 비켜설 자리");
            w.light_road_lamp();
            assert_eq!(w.road_lamp().map(|l| l.2), Some(1), "{i}: 켜졌다");
            assert_eq!(w.lamp_near(), None, "{i}: 한 번 들를 때 하나");
            w.light_road_lamp();
            assert_eq!(w.road_lamp().map(|l| l.2), Some(2));
            assert!(crate::cutscene::road_lamp_ask(&w, i, 500).is_none());
        }
    }

    /// 미루의 배웅: 어느 댈 곳에서 당겨도 배가 물 위로만 지나 그 댈 곳에 닿는다. 배웅이 없으면 줄도 없다.
    #[test]
    fn the_boat_comes_to_every_dock() {
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        let none = lamp_world(&p, crate::wild::FERRY, 'P');
        assert!(none.docks.iter().all(|d| {
            let mut w = lamp_world(&p, crate::wild::FERRY, 'P');
            w.player.pos = d.land;
            w.boat_call_near().is_none()
        }));
        prep_c2_road_lamps_lit(&mut p);
        let n = none.docks.len();
        assert!(n >= 3);
        for from in 0..n {
            for to in (0..n).filter(|t| *t != from) {
                let mut w = lamp_world(&p, crate::wild::FERRY, 'P');
                let mut b = w.pilot.expect("배");
                b.moor(w.docks[from].at);
                w.pilot = Some(b);
                w.player.pos = w.docks[to].land;
                w.player.prev_pos = w.player.pos;
                assert_eq!(w.boat_call_near().map(|b| b.0), Some(to), "{from}→{to}");
                assert!(w.interact_anchor().is_some());
                w.call_boat(to);
                assert!(w.boat_glide.is_some(), "{from}→{to}: 물길이 있다");
                let mut ticks = 0;
                while w.boat_glide.is_some() {
                    w.tick(&Actions::default());
                    ticks += 1;
                    assert!(ticks < 240, "{from}→{to}: 4초 안에 온다");
                    let q = w.pilot.expect("배").pos;
                    assert!(
                        w.pond.as_ref().is_some_and(|o| o.sails(q)),
                        "{from}→{to}: 물 위로만 {q}"
                    );
                }
                assert!(w.pilot.expect("배").pos.distance(w.docks[to].at) < 1.0);
                assert!(w.boat_near().is_some(), "{from}→{to}: 바로 탈 수 있다");
            }
        }
    }

    /// 하미의 배웅: 밑동의 바구니 곁은 디딜 땅이고 가지 층 승강대로 오른다. 배웅 전엔 없다.
    #[test]
    fn the_basket_waits_at_the_root() {
        use crate::adventure::Interact;
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        assert!(lamp_world(&p, crate::wild::CANOPY_ROOT, 'P')
            .root_basket_at()
            .is_none());
        prep_c2_road_lamps_lit(&mut p);
        let mut w = lamp_world(&p, crate::wild::CANOPY_ROOT, 'P');
        let q = w.root_basket_at().expect("바구니");
        assert!(!w.room.is_solid(q, 5.0), "바구니 자리는 빈 땅");
        w.player.pos = q + vec2(0.0, 8.0);
        assert_eq!(w.interactable(), Some(Interact::Lift));
        assert_eq!(
            crate::lore::lift_trip(w.adv.region, &w.adv.lore).map(|t| t.0),
            Some(crate::wild::BOUGHS)
        );
    }

    /// 라미·토리의 배웅: 그 지역에서만, 배웅 뒤에만 못 본 곳이 나오고 — 보면 하나씩 준다.
    #[test]
    fn unseen_spots_show_only_after_the_send_off() {
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        for r in [crate::wild::HILL_FULL, crate::wild::GARDEN] {
            assert!(lamp_world(&p, r, 'P').unseen_spots().is_none());
        }
        prep_c2_road_lamps_lit(&mut p);
        assert!(lamp_world(&p, crate::wild::FERRY, 'P')
            .unseen_spots()
            .is_none());
        let spots = |p: &crate::profile::Profile| {
            let mut w = World::wild(crate::wild::HILL_FULL, None);
            w.adv.lore = crate::lore::Lore::of(p);
            w.apply_facts();
            w.unseen_spots().expect("언덕의 배웅").len()
        };
        let before = spots(&p);
        assert!(before > 0);
        p.set_count(crate::errands::CAVE_KEY, 1);
        assert_eq!(spots(&p), before - 1, "굴을 다녀오면 어귀의 점이 꺼진다");
        assert!(lamp_world(&p, crate::wild::GARDEN, 'P')
            .unseen_spots()
            .is_some());
    }

    /// 등불은 문이 아니다: 등불이 하나도 없는 기록과 다 밝힌 기록에서 열린 길·사건·동행이 같다(0472 — 0장 "막지 않는다").
    #[test]
    fn road_lamps_never_gate() {
        let mut p = crate::profile::Profile::default();
        prep_c2_road_lamps(&mut p);
        let mut lit = p.clone();
        prep_c2_road_lamps_lit(&mut lit);
        let (a, b) = (crate::lore::Lore::of(&p), crate::lore::Lore::of(&lit));
        for v in crate::ventures::VENTURES.iter() {
            assert!(a.stage(v.id) == b.stage(v.id), "{}", v.id);
        }
        let ma = crate::atlas::Lore::of(&p);
        let mut mb = crate::atlas::Lore::of(&lit);
        assert_eq!((ma.lamps, mb.lamps), (0, 0b11111));
        mb.lamps = 0;
        assert!(ma == mb, "지도는 불빛만 다르다");
        for (region, at, _) in LAMP_HOMES {
            let (x, y) = (lamp_world(&p, region, at), lamp_world(&lit, region, at));
            assert_eq!(x.room.solids.len(), y.room.solids.len(), "막는 것이 같다");
            assert!(x.companion.is_some() == y.companion.is_some());
        }
    }

    /// 고르는 일(0354): 부탁받은 막대에 닿으면 한 번 알리고, 언덕 호박벌이 쓰러지면 꽃 그늘(넷째 야영 자리) + 씨앗,
    /// 기록이 이긴 것을 알면 다시 지을 때 호박벌은 없고 그늘은 남는다.
    #[test]
    fn ch2_hill_errands_tell_the_app_once() {
        use crate::adventure::AdvEvent;
        use crate::enemy::Kind;
        use crate::lore::Lore;
        let mut p = crate::profile::Profile::default();
        prep_c2_hill_errands(&mut p);
        let mut w = build(Scenario::Ch2Full(Some('1')));
        w.adv.lore = Lore::of(&p);
        w.no_damage = true;
        let camps = w.camps().len();
        let stakes = w.errand_marks(crate::errands::PATH_MARK);
        assert_eq!(stakes.len(), crate::errands::PATH_COUNT);
        // 이미 그린 막대 0에는 알리지 않는다, 막대 1에는 한 번.
        for i in [0, 1] {
            w.player.pos = stakes[i];
            w.player.prev_pos = stakes[i];
            w.adv.events.clear();
            for _ in 0..10 {
                w.tick(&Actions::default());
            }
            let n = w
                .adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::PathSeen(i))
                .count();
            assert_eq!(n, usize::from(i == 1), "막대 {i}");
        }
        // 호박벌을 쓰러뜨린다.
        let bee = w
            .enemies
            .iter()
            .position(|e| e.kind == Kind::Bumblebee)
            .expect("언덕의 호박벌");
        let flower = w.enemies[bee].origin;
        w.tick(&Actions::default());
        w.enemies[bee].alive = false;
        w.adv.events.clear();
        let seeds = w.loot.len();
        for _ in 0..3 {
            w.tick(&Actions::default());
        }
        assert_eq!(w.shade, Some(flower));
        assert_eq!(w.camps().len(), camps + 1, "꽃 그늘이 야영 자리 하나 더");
        assert!(w.loot.len() >= seeds + crate::errands::BEE_SEEDS as usize);
        assert_eq!(
            w.adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::BeeDown)
                .count(),
            1
        );
        // 기록이 이긴 것을 안다 → 다시 지은 언덕에는 호박벌이 없고 그늘이 있다.
        p.set(crate::errands::BEE_KEY);
        let mut v = build(Scenario::Ch2Full(Some('1')));
        v.adv.lore = Lore::of(&p);
        v.apply_facts();
        assert!(v.enemies.iter().all(|e| e.kind != Kind::Bumblebee));
        assert_eq!(v.shade, Some(flower));
    }
}

#[cfg(all(test, feature = "clip"))]
mod pilot_probe {
    use super::*;
    #[test]
    fn hall_autopilot_stays_in_view() {
        for run in 0..6 {
            let mut w = build(Scenario::Hall(crate::equipment::Character::Mole));
            let mut p = crate::autopilot::Pilot::default();
            for n in 0..3600 {
                let a = p.act(&w, crate::input::Actions::default(), crate::tuning::TICK_DT);
                w.tick(&a);
                let d = w.adv.dungeon.as_ref().unwrap();
                let ok = w.adv.cam.is_finite() && d.room(w.adv.current_room).is_some();
                let inside = d.area(w.adv.current_room).contains(w.player.pos);
                if !ok || !inside {
                    panic!("run {run} tick {n}: cam {:?} room {:?} pos {:?} area {:?} place {:?} fade?",
                        w.adv.cam, w.adv.current_room, w.player.pos, d.area(w.adv.current_room), w.adv.place);
                }
            }
        }
    }
}
