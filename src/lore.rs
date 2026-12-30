//! 2장 들판의 사람과 읽을 것(0342, `docs/chapter-2/systems.md` S5 "손"·S9 `c2.find.*`): 지역 지도의 글자 칸 한 줄씩.
//! 누가 어디에 서 있고 어느 읽을 것이 아직 남았는지는 **기록의 함수** `Lore::of` — 월드는 기록을 모르고 이 값만 든다
//! (`Adventure::lore`, 마을 모습 `village::State::of`와 같은 꼴). 말을 걸면 무엇을 하는지는 `meet` 한 곳.

use crate::atlas::{self, BEYOND, CANOPY, GARDEN, HEAD, HILL, WATER};
use crate::equipment::Character;
use crate::profile::Profile;
use crate::ventures::{self, Stage, VENTURES};
use crate::wild;

/// 2장 바깥의 사람(이웃이 아니다 — 마을에 살지 않는다, S10 9). 그림·이름·말은 앱과 렌더가 고른다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folk {
    /// 라미: 보리네 원정대(어린 들쥐, 0337). 언덕 어귀에서 친구들을 기다린다.
    Rami,
    /// 모모: 뿌리 문에서 먼저 뛰어 나가 맴도는 들판에 먼저 와 있다(H-3).
    Momo,
    /// 보리(들쥐 대장, 이웃): 언덕이 풀리면 원정대를 맞으러 길머리까지 나와 있다(H-8, 0350 — 귀환을 본 뒤엔 마을로).
    Bori,
    /// 황새 두두(0352): 둥지를 푼 뒤 외나무 아래에서 둥지를 다시 짓는다. 말을 걸면 부리를 딱딱 — 포포가 옮긴다.
    /// 서 있는 자리는 표(`STANDS`)가 아니라 월드의 주인(`World::keeper_calm_at`).
    Dudu,
    /// 미루: 물가 숲 아랫마을의 나루지기 수달(M5). 마른 개울 가 누운 배 곁에서 애를 태운다(W-1). `jam` 뒤엔 나루(②)에.
    Miru,
    /// 다루: 물가 숲 둑 목수 비버(M5-2). 둑 위에서 일한다 — 둑 밑에선 닿지 않는다(오르는 턱은 `weir`).
    Daru,
    /// 콩이(0371, W-5): 나루의 밤이 끝나면 둑길로 나루에 온다. 물은 싫어 둘러 가서 둑 허리의 마지막 턱에 몸을 말고 앉는다
    /// (디딤돌 — 말을 걸면 둑 위로 오른다).
    Kongi,
    /// 하미(M6 수관 마을, C-1 — 0384): 바구니지기 하늘다람쥐. 밑동에 닿으면 줄기를 타고 내려와 끊어진 줄을 말한다.
    Hami,
    /// 윗마을 사람(C-2 `quarrel`, 0406 — 이름 없이 한두 마디): 0 고치자 쪽 · 1 끊자 쪽 · 2 새 길 쪽 · 3 아이.
    /// 그림이 오기 전까지 코드로 그린 대역(`render/canopy.rs draw_upper_at`).
    Upper(u8),
    /// 수수(C-2, 0406): 줄기 껍질을 안에서부터 파고 가지 층 광장에 올라왔다(`quarrel` 뒤 줄기 곁에). 줄은 꼬지만 쇠고리가 없다.
    /// 연결 자리를 묶는 동안(`knots`)은 그 자리의 말뚝 곁에 — 서는 자리는 표가 아니라 월드의 지키기(`World::folk_here`).
    Susu,
    /// 도토(C-3, M6): 나무 위는 제가 안다며 서쪽 다리 밑에서 길을 잡는다 — 말을 걸면 `knots` 시작, 그 뒤엔 다음 자리를 가리킨다.
    Doto,
    /// 마리와 모리(풀린 뒤, 0413): 새 승강대가 오르내리면(`lift` 끝) 꼭대기 둥지를 비우고 가지 층 승강대 곁에 앉아 "떨어진 것"을
    /// 기다린다. 서는 자리는 표가 아니라 월드(`World::lift_magpies` — 틀 곁).
    Mari,
    Mori,
    /// 수달 아이(0448 — 물가 숲의 고르는 일, 이름 없이): 물문이 열린 뒤 아랫마을 집 앞에서 못 쪽을 돌아본다. 못에 빠뜨린
    /// 조개 목걸이. 몸은 받은 시트 `otter_kid.png`(0488 — 없을 때만 코드 대역 `render/canopy.rs draw_otter_kid_at`).
    OtterKid,
    /// 어치 토리(풀린 뒤, 0424): 참나무 가지에 앉아 줄을 센다. 말을 걸면 한마디(`handover` 하는 중이면 G-5). 서는 자리는
    /// 표가 아니라 월드의 주인(`World::tori_calm_at` — 가지 아래 밑동 앞에서 말을 건다).
    Tori,
    /// Naïl(0475): 모모·도토·콩이로 걷는 동안 그 사람이 맡던 자리를 메운다(0330 4 — 마을 모닥불 곁의 Naïl과 같은 꼴, 0249).
    Nail,
}

/// 수달 아이가 서는 아랫마을 지도 글자(0448 — 길머리의 보리·정원의 도토와 같은 글자, 자리가 다르다).
pub const OTTER_KID_MARK: char = 'A';

/// 윗마을의 세 쪽과 아이(`Folk::Upper`의 번호).
pub const UPPER_FIX: u8 = 0;
pub const UPPER_CUT: u8 = 1;
pub const UPPER_PATH: u8 = 2;
pub const UPPER_KID: u8 = 3;

/// 읽을 것 하나(S5 "손"): 곁에서 버튼 → 포포가 병의 물로 손을 적시고 만진다(`World::begin_read`).
pub struct Read {
    /// 기록 키 `c2.find.<id>` — 바꾸지 않는다(0041).
    pub id: &'static str,
    /// 지도 위 자리(`atlas::SITES` 번호) — 그 자리의 지도마다 같은 글자 칸에 선다.
    pub site: usize,
    /// 땅 층의 글자.
    pub mark: char,
    /// 읽을 수 있게 되는 때(그 전엔 그냥 돌·풀).
    pub open: fn(&Lore) -> bool,
}

pub const READS: [Read; 14] = [
    // 햇볕 언덕(`tracks`): 낯선 씨앗 셋(어귀·큰 풀밭·들판 가)과 맴도는 발자국.
    Read {
        id: "hill.seed.mouth",
        site: HILL,
        mark: 'x',
        open: |_| true,
    },
    Read {
        id: "hill.seed.grass",
        site: HILL,
        mark: 'y',
        open: |_| true,
    },
    Read {
        id: "hill.seed.edge",
        site: HILL,
        mark: 'z',
        open: |_| true,
    },
    Read {
        id: "hill.circling",
        site: HILL,
        mark: 'V',
        open: |_| true,
    },
    // 둥지가 있던 자리 밑의 오래된 돌(H-7 `mark`, 0351): 황새가 둥지를 푼 뒤에야 드러난다.
    Read {
        id: "hill.mark",
        site: HILL,
        mark: 'N',
        open: |l| l.stage("stork") == Stage::Done,
    },
    // 씨앗 자람(고르는 일, 0354): 읽은 낯선 씨앗이 나들이마다 한 단계 자라 꽃이 되면 다시 읽을 것 — 같은 글자 칸.
    Read {
        id: "hill.bloom.mouth",
        site: HILL,
        mark: 'x',
        open: |l| l.grown(0) >= crate::errands::GROW_FULL,
    },
    Read {
        id: "hill.bloom.grass",
        site: HILL,
        mark: 'y',
        open: |l| l.grown(1) >= crate::errands::GROW_FULL,
    },
    Read {
        id: "hill.bloom.edge",
        site: HILL,
        mark: 'z',
        open: |l| l.grown(2) >= crate::errands::GROW_FULL,
    },
    // 물가 숲 마른 개울(`dry`, W-2): 넘치는 웅덩이 · 물 없는 쪽으로 몰린 물고기 · 바위 밑 물소리. 미루와 말한 뒤에야 읽힌다.
    Read {
        id: "water.pool",
        site: WATER,
        mark: 'x',
        open: |l| l.stage("dry") >= Stage::Doing,
    },
    Read {
        id: "water.fish",
        site: WATER,
        mark: 'y',
        open: |l| l.stage("dry") >= Stage::Doing,
    },
    Read {
        id: "water.rock",
        site: WATER,
        mark: 'z',
        open: |l| l.stage("dry") >= Stage::Doing,
    },
    // 둑 밑의 걸린 가지 더미(`jam`, W-3): 읽으면 다루가 나오고 물벽에 떠밀려 나루로. 끝날 때까지 열려 있다 —
    // 장면이나 떠내려가는 길에 꺼져도 다시 읽으면 처음부터(앱은 이것을 읽은 것으로 적지 않는다).
    Read {
        id: "water.jam",
        site: WATER,
        mark: '?',
        open: |l| l.stage("dry") == Stage::Done && l.stage("jam") < Stage::Done,
    },
    // 못 바닥의 돌기둥(`pillar`, W-8 — 0374): 다루가 풀려 물문이 나고 서쪽 못가의 물이 빠진 뒤에 읽힌다.
    Read {
        id: "water.pillar",
        site: WATER,
        mark: crate::wild::PILLAR_MARK,
        open: |l| l.stage("beaver") == Stage::Done,
    },
    // 참나무 뿌리 곁의 방울과 돌(`stone`, G-6 — 0425): 라미가 씨앗길을 받아 적은 뒤(`handover` 끝)에 읽힌다.
    Read {
        id: "garden.stone",
        site: GARDEN,
        mark: crate::vines::STONE_MARK,
        open: |l| l.stage("handover") == Stage::Done,
    },
];

/// 맴도는 발자국(`READS` 번호): 읽으면 모모가 들판에 와 있다.
pub const CIRCLING: usize = 3;
/// 바람 아래의 표지(`READS` 번호): 읽으면 `mark`가 시작되고 끝난다(H-7).
pub const MARK: usize = 4;
/// 원정대 귀환(H-8)을 본 기록 — 보리·모모는 길머리를 떠나고 라미는 판자 곁에 남는다. 키는 바꾸지 않는다(0041).
pub const HOME_KEY: &str = "c2.met.hill.home";
/// 나룻배로 내려 본 못의 배 댈 곳(0369 발자국 "다섯 말뚝"): 나루 지도 `$` 글자 차례(위 → 아래, 왼 → 오, `wild::docks`).
/// 키는 바꾸지 않는다(0041) — 지도의 댈 곳 차례를 바꾸면 이 표도 같이 본다(`wild::tests::ferry_pond_docks_are_reachable_by_boat`).
pub const DOCK_KEYS: [&str; 5] = [
    "c2.find.water.dock.0",
    "c2.find.water.dock.1",
    "c2.find.water.dock.2",
    "c2.find.water.dock.3",
    "c2.find.water.dock.4",
];
/// 언덕의 낯선 씨앗 셋(`READS` 번호): 셋을 다 읽은 그 읽기 끝에 포포가 한 줄 더(H-2).
pub const SEEDS: [usize; 3] = [0, 1, 2];
/// 씨앗 자리에 핀 언덕 꽃 셋(`READS` 번호, `SEEDS`와 같은 차례 — 고르는 일 0354).
pub const BLOOMS: [usize; 3] = [5, 6, 7];
/// 마른 개울의 읽을 것 셋(`READS` 번호): 웅덩이 · 물고기 · 바위 밑 소리. 셋을 다 읽으면 `dry`가 끝난다.
pub const DRY: [usize; 3] = [8, 9, 10];
/// 둑 밑의 걸린 가지 더미(`READS` 번호): 읽으면 W-3(`jam`).
pub const JAM: usize = 11;
/// 못 바닥의 돌기둥(`READS` 번호): 읽으면 `pillar`가 시작되고 끝난다(W-8 — 수관 마을이 보이고 물가–수관 뱃길이 열린다).
pub const PILLAR: usize = 12;
/// 참나무 뿌리 곁의 방울과 돌(`READS` 번호): 읽으면 `stone`이 시작되고 끝난다(G-6 — 바람 너머가 보이고 정원–바람 너머 길이 열린다).
pub const STONE: usize = 13;

pub fn find_key(id: &str) -> String {
    format!("c2.find.{id}")
}

/// 사람 하나가 서는 자리와 때.
pub struct Stand {
    pub who: Folk,
    pub site: usize,
    pub mark: char,
    pub here: fn(&Lore) -> bool,
}

pub const STANDS: [Stand; 47] = [
    // 라미는 황새 일이 시작될 때까지 어귀에서 기다린다.
    Stand {
        who: Folk::Rami,
        site: HILL,
        mark: 'L',
        here: |l| l.stage("stork") == Stage::NotYet,
    },
    // 황새 앞(H-5, 0349): 뒤따라와 외나무 마루 서쪽 끝(덤불 고리 밖)에서 지켜본다. 둥지가 풀린 뒤에도 표지를 읽을 때까지 거기에
    // (그 뒤의 자리는 M4 `mark`에서).
    Stand {
        who: Folk::Rami,
        site: HILL,
        mark: 'J',
        here: |l| l.stage("stork") >= Stage::Doing && l.stage("mark") < Stage::Done,
    },
    // 모모는 발자국을 읽은 뒤에야 보인다 — 그 전엔 들판 어딘가를 뛰어다닌다. 만나면(`tracks` 끝) 둥지 어귀로 앞서 간다.
    Stand {
        who: Folk::Momo,
        site: HILL,
        mark: 'O',
        here: |l| l.found(CIRCLING) && l.stage("tracks") < Stage::Done,
    },
    // 둥지 어귀(H-4, 0347): 모모가 바람 고리 한가운데에서 갇힌 무리 곁에 있다. 말을 걸면 `herd`가 시작되고 동행이 된다.
    Stand {
        who: Folk::Momo,
        site: HILL,
        mark: 'Q',
        here: |l| l.stage("tracks") == Stage::Done && l.stage("herd") == Stage::NotYet,
    },
    // 원정대 귀환(H-8, 0351): 표지를 읽고(`mark` 끝) 길머리로 오면 보리가 문 밖까지 나와 있고, 모모·라미가 먼저 와 있다.
    // 셋 중 누구에게 말을 걸어도 H-8. 본 뒤엔 보리·모모는 마을로, 라미는 판자 곁에 남는다.
    Stand {
        who: Folk::Bori,
        site: HEAD,
        mark: 'A',
        here: |l| {
            (l.stage("mark") == Stage::Done && !l.home()) || water_home_due(l) || beyond_home_due(l)
        },
    },
    // 돌아온 길머리(W-9, 0374): 못 바닥의 기둥을 읽고(`pillar` 끝) 오면 콩이가 나와 있다(보리도 다시). 누구에게 말을 걸어도 W-9 —
    // 본 뒤엔 둘 다 마을로. 원정대 귀환(H-8)을 먼저 본 뒤에만(보리가 둘을 한 번에 맞지 않게).
    Stand {
        who: Folk::Kongi,
        site: HEAD,
        mark: 'K',
        here: water_home_due,
    },
    Stand {
        who: Folk::Momo,
        site: HEAD,
        mark: 'C',
        here: |l| l.stage("mark") == Stage::Done && !l.home(),
    },
    Stand {
        who: Folk::Rami,
        site: HEAD,
        mark: 'Z',
        here: |l| l.stage("mark") == Stage::Done,
    },
    // 물가 숲(M5): 나루지기 미루는 누운 배 곁에(W-1). 모모는 물 없는 나룻가에 앉아 기다린다(먼저 와 있었다).
    // 둘이 떠밀려 나루에 닿은 뒤(`jam` 끝)엔 둘 다 나루(②)에 — 미루는 나루를 지키고(W-4), 모모는 못가에서 낚시.
    Stand {
        who: Folk::Miru,
        site: WATER,
        mark: 'W',
        here: |l| l.stage("jam") < Stage::Done,
    },
    Stand {
        who: Folk::Momo,
        site: WATER,
        mark: 'O',
        here: |l| l.stage("jam") < Stage::Done,
    },
    Stand {
        who: Folk::Miru,
        site: WATER,
        mark: 'N',
        here: |l| l.stage("jam") == Stage::Done && !(gate_kept(l) && !l.daru_turn()),
    },
    Stand {
        who: Folk::Momo,
        site: WATER,
        mark: 'Q',
        here: |l| l.stage("jam") == Stage::Done,
    },
    // 둑 위의 다루(M5-2): 마른 개울을 다 읽은 뒤부터 늘 일하고 있다.
    Stand {
        who: Folk::Daru,
        site: WATER,
        mark: 'L',
        here: |l| l.stage("dry") == Stage::Done && !(gate_kept(l) && l.daru_turn()),
    },
    // 수달 아이(0448 — 고르는 일): 물문이 열려 못가가 마른 뒤(`beaver` 끝) 아랫마을 가운데 집 앞에.
    Stand {
        who: Folk::OtterKid,
        site: WATER,
        mark: OTTER_KID_MARK,
        here: |l| l.stage("beaver") == Stage::Done,
    },
    // 물문지기(0374 — 풀린 뒤, "번갈아"): 나들이마다 미루와 다루가 바꿔 선다(`GATE_TURN_KEY`). 서지 않는 이는 제 자리(나루·마당)에.
    Stand {
        who: Folk::Miru,
        site: WATER,
        mark: GATE_MARK,
        here: |l| gate_kept(l) && !l.daru_turn(),
    },
    Stand {
        who: Folk::Daru,
        site: WATER,
        mark: GATE_MARK,
        here: |l| gate_kept(l) && l.daru_turn(),
    },
    // 콩이(0371): 나루의 밤이 끝나면(`ferry` 끝) 나루에 와 있다(W-5). 말을 걸면 `weir` 시작 — 물이 싫어 둘러 가서
    // 둑 허리의 동쪽 끝, 둑 위로 오르는 마지막 턱에 앉는다(`KONGI_STEP` — 디딤돌, 그 뒤로도 오를 때마다).
    Stand {
        who: Folk::Kongi,
        site: WATER,
        mark: 'K',
        here: |l| l.stage("ferry") == Stage::Done && l.stage("weir") == Stage::NotYet,
    },
    Stand {
        who: Folk::Kongi,
        site: WATER,
        mark: KONGI_STEP,
        here: |l| l.stage("weir") >= Stage::Doing,
    },
    // 하미(C-1, 0384): 밑동에 닿아 `fall`이 시작되면 줄기를 타고 내려와 떨어진 바구니 곁에 선다. 가지 층에 오르면(`fall` 끝)
    // 먼저 올라가 광장의 줄기 곁에(C-2, 0406).
    Stand {
        who: Folk::Hami,
        site: CANOPY,
        mark: 'A',
        here: |l| l.stage("fall") == Stage::Doing,
    },
    Stand {
        who: Folk::Hami,
        site: CANOPY,
        mark: 'Z',
        here: |l| l.stage("fall") == Stage::Done,
    },
    // 가지 층 광장(C-2, 0406): 세 쪽이 다투고, 서쪽 구석에서 모모가 아이에게 뒷발차기를 보여 준다. 다툰 뒤에도 그 자리
    // (`regions.md` "세 쪽은 여전히 투닥거리지만" — 풀린 뒤의 모습은 `lift`에서).
    Stand {
        who: Folk::Upper(UPPER_FIX),
        site: CANOPY,
        mark: 'L',
        here: |l| l.stage("fall") == Stage::Done,
    },
    Stand {
        who: Folk::Upper(UPPER_CUT),
        site: CANOPY,
        mark: 'O',
        here: |l| l.stage("fall") == Stage::Done,
    },
    Stand {
        who: Folk::Upper(UPPER_PATH),
        site: CANOPY,
        mark: 'Q',
        here: |l| l.stage("fall") == Stage::Done,
    },
    Stand {
        who: Folk::Upper(UPPER_KID),
        site: CANOPY,
        mark: 'J',
        here: |l| l.stage("fall") == Stage::Done,
    },
    Stand {
        who: Folk::Momo,
        site: CANOPY,
        mark: 'C',
        here: |l| l.stage("fall") == Stage::Done,
    },
    // 수수(C-2 뒤): 뚫고 나온 줄기 곁에서 줄을 꼰다 — 연결 자리를 묶는 동안은 그 말뚝 곁에, 다 묶은 뒤는 승강대 틀 앞에
    // (월드가 세운다).
    Stand {
        who: Folk::Susu,
        site: CANOPY,
        mark: 'W',
        here: |l| {
            l.stage("quarrel") == Stage::Done
                && l.stage("knots") != Stage::Doing
                && l.stage("lift") != Stage::Done
        },
    },
    // 도토(C-3): 다툰 뒤 서쪽 밧줄 다리 밑에서 가지 위를 올려다본다. 셋을 다 묶으면 수수와 함께 광장 동쪽 옛 승강대 틀
    // 앞으로(월드가 옮긴다 — `World::folk_here`, 그 뒤는 `lift`에서). 승강대가 돌면(`lift` 끝) 둘 다 길머리 쪽으로(C-8, 0414).
    Stand {
        who: Folk::Doto,
        site: CANOPY,
        mark: DOTO_MARK,
        here: |l| l.stage("quarrel") == Stage::Done && l.stage("lift") != Stage::Done,
    },
    // 오르는 바구니(C-6, 0411): 수수가 도르래 곁에 웅크려 줄을 감는다 — 지킬 것(`wild::GUARD_MARK`)이 수수다.
    // (가지 층 지도엔 이 글자가 없다.)
    Stand {
        who: Folk::Susu,
        site: CANOPY,
        mark: wild::GUARD_MARK,
        here: |l| l.stage("lift") == Stage::Doing,
    },
    // 돌아온 길머리(C-8, 0414): 승강대가 돌면 수수·도토가 길머리에 나와 있다 — 셋 중 누구에게 말을 걸어도(라미 포함) C-8,
    // 본 뒤엔 둘 다 마을로. 물가의 W-9를 본 뒤에만이라 그때는 비어 있는 모모(`C`)·콩이(`K`)의 자리를 빌려 쓴다.
    Stand {
        who: Folk::Susu,
        site: HEAD,
        mark: 'C',
        here: canopy_home_due,
    },
    Stand {
        who: Folk::Doto,
        site: HEAD,
        mark: 'K',
        here: canopy_home_due,
    },
    // 잊힌 정원(G-1, 0417): 도토가 돌담 앞에서 흙을 본다 — 세 곳의 씨앗을 심는 동안(뒤의 자리는 뜰 셋 `yards`에서).
    Stand {
        who: Folk::Doto,
        site: GARDEN,
        mark: 'K',
        here: |l| l.stage("trail") == Stage::Doing,
    },
    // 건네받은 자리(G-5, 0424): 토리가 물러나면 도토가 참나무 곁에서 제 도토리를 기다린다(말을 걸면 G-5 — 라미가 온다).
    // 끝난 뒤엔 라미가 참나무 동쪽에서 줄 그은 지도에 이름을 단다 — 길머리에서 G-7을 볼 때까지(그 뒤 라미는 길머리에만).
    Stand {
        who: Folk::Doto,
        site: GARDEN,
        mark: 'A',
        here: |l| l.stage("handover") >= Stage::Doing && l.stage("stone") != Stage::Done,
    },
    Stand {
        who: Folk::Rami,
        site: GARDEN,
        mark: 'C',
        here: |l| l.stage("handover") == Stage::Done && !l.garden_home(),
    },
    // 돌아온 길머리(G-7, 0426): 방울과 돌을 읽으면 도토가 정원을 떠나 길머리에(제 도토리는 담 밑, 어치의 도토리는 선반에).
    // 라미는 판자 곁 늘 서는 자리 그대로. 누구에게 말을 걸어도 G-7, 본 뒤 도토는 마을로. C-8을 본 뒤라 콩이 자리(`K`)가 비어 있다.
    Stand {
        who: Folk::Doto,
        site: HEAD,
        mark: 'K',
        here: garden_home_due,
    },
    // 바람 너머(B-1, 0432): 모모가 먼저 와 고개 밑 바위에 기대앉아 있다 — "여기서부턴 못 가겠더라". 사람들이 모인 뒤에도(B-3 "난 걸었어") 거기.
    Stand {
        who: Folk::Momo,
        site: BEYOND,
        mark: MOMO_PASS_MARK,
        here: |l| l.stage("offmap") >= Stage::Doing,
    },
    // 사람들이 온다(B-3, 0436): 고개 밑 야영에서 쉬면 하나씩 올라와 모닥불 둘레에 선다. 라미(지도판)·도토(어치의 깃)·콩이는
    // 야영에 남고, 미루·수수·까치 내외는 바람 고개로 먼저 가 말뚝 하나씩 맡는다(고개에 들어서면 — `gather` 끝).
    Stand {
        who: Folk::Rami,
        site: BEYOND,
        mark: 'L',
        here: |l| l.stage("gather") >= Stage::Doing && l.stage("warden") != Stage::Done,
    },
    // 줄다리(B-7, 0440): 할배가 풀리면 라미는 지도판을 들고 바람 고개의 다리 곁(`8`)으로 — 할배 맞은편.
    Stand {
        who: Folk::Rami,
        site: BEYOND,
        mark: BRIDGE_RAMI_MARK,
        here: |l| l.stage("warden") == Stage::Done,
    },
    Stand {
        who: Folk::Doto,
        site: BEYOND,
        mark: 'N',
        here: |l| l.stage("gather") >= Stage::Doing,
    },
    Stand {
        who: Folk::Kongi,
        site: BEYOND,
        mark: 'E',
        here: |l| l.stage("gather") >= Stage::Doing,
    },
    Stand {
        who: Folk::Miru,
        site: BEYOND,
        mark: 'A',
        here: |l| l.stage("gather") == Stage::Doing,
    },
    Stand {
        who: Folk::Susu,
        site: BEYOND,
        mark: 'C',
        here: |l| l.stage("gather") == Stage::Doing,
    },
    Stand {
        who: Folk::Mari,
        site: BEYOND,
        mark: 'J',
        here: |l| l.stage("gather") == Stage::Doing,
    },
    Stand {
        who: Folk::Mori,
        site: BEYOND,
        mark: 'Z',
        here: |l| l.stage("gather") == Stage::Doing,
    },
    // 말뚝 셋(바람 고개, `POST_MARKS`): 서쪽 섬 = 미루 · 남쪽 섬 = 수수 · 동쪽 섬(고개 너머 쪽) = 까치 내외. 서는 자리는 말뚝 곁
    // (`World::folk_here` — `world::post_side`). `gather` 중부터 선다 — 고개에 들어선 첫 화면에 이미 있다(그 틱의 `Fact::Pass`를
    // 기다리면 화면이 밝아진 뒤 늦게 튀어나왔다, QA 0438).
    Stand {
        who: Folk::Miru,
        site: BEYOND,
        mark: POST_MARKS[0],
        here: |l| l.stage("gather") >= Stage::Doing,
    },
    Stand {
        who: Folk::Susu,
        site: BEYOND,
        mark: POST_MARKS[1],
        here: |l| l.stage("gather") >= Stage::Doing,
    },
    Stand {
        who: Folk::Mari,
        site: BEYOND,
        mark: POST_MARKS[2],
        here: |l| l.stage("gather") >= Stage::Doing,
    },
    Stand {
        who: Folk::Mori,
        site: BEYOND,
        mark: POST_MARKS[2],
        here: |l| l.stage("gather") >= Stage::Doing,
    },
];

/// 바람 고개의 말뚝 셋(고개 지도 글자, B-3 0436 — 받은 줄을 거는 자리, B-6): 서쪽 섬 · 남쪽 섬 · 동쪽 섬.
pub const POST_MARKS: [char; 3] = ['W', 'V', 'O'];

/// 고개 밑 야영 자리에서 쉬었다(B-3 앞, 0436): 줄에 걸린 것들(`caught`)이 끝났으면 `gather`를 시작한다 — 사람들이 온다.
/// 기록이 바뀌었으면 true(한 번).
pub fn record_gather(p: &mut Profile) -> bool {
    if ventures::stage(p, "caught") != Stage::Done {
        return false;
    }
    ventures::get("gather").is_some_and(|v| ventures::start(p, v))
}

/// 고개 밑 바위 앞의 모모(오르막 지도 글자, 0432).
pub const MOMO_PASS_MARK: char = 'Q';

/// 도토가 담 밑 빈자리에 묻은 제 도토리(G-5 끝, 0424 — 정원 지도의 땅 층 글자). `acorn_buried`면 흙 둔덕이 선다.
pub const ACORN_MARK: char = 'Z';

/// 도토가 제 도토리를 묻었나(G-5를 봤다).
pub fn acorn_buried(l: &Lore) -> bool {
    l.stage("handover") == Stage::Done
}

/// 길을 잡는 도토의 자리(가지 층 서쪽 다리 밑, C-3).
pub const DOTO_MARK: char = 'K';

/// 둑 허리 동쪽 끝의 마지막 턱(0371): 콩이가 디딤돌로 앉는 자리(둑 밑 지도의 땅 층 글자). 오르면 둑 위의 `KONGI_TOP`.
pub const KONGI_STEP: char = 'g';
pub const KONGI_TOP: char = 'j';

/// 물문 곁(둑 밑 지도, 0374): 풀린 뒤 미루와 다루가 번갈아 선다.
pub const GATE_MARK: char = 'n';
/// 걸린 가지를 걷어 쌓은 더미(둑 밑 지도 한쪽, 0374 — `regions.md` "수관의 흥정에 쓴다"). 다루가 풀린 뒤.
pub const BRANCHES_MARK: char = 'p';
/// 길머리의 선반(0374): 물가 숲을 풀면(`pillar` 끝) 미루가 물길을 따라 내려와 조개 하나를 두고 간다.
pub const SHELF_MARK: char = 'h';
/// 돌아온 길머리(W-9)를 본 기록. 키는 바꾸지 않는다(0041).
pub const WATER_HOME_KEY: &str = "c2.met.water.home";
/// 돌아온 길머리(C-8, 0414 — 윗마을의 방울)를 본 기록. 키는 바꾸지 않는다(0041).
pub const CANOPY_HOME_KEY: &str = "c2.met.canopy.home";
/// 돌아온 길머리(G-7, 0426 — 어치의 도토리)를 본 기록. 키는 바꾸지 않는다(0041).
pub const GARDEN_HOME_KEY: &str = "c2.met.garden.home";
/// 다녀왔습니다(E-1 길머리, 0441 — 선반의 매듭 끈)를 본 기록. 키는 바꾸지 않는다(0041).
pub const BEYOND_HOME_KEY: &str = "c2.met.beyond.home";
/// 물문지기 차례(수): 다루가 풀린 뒤 나들이에서 마을로 돌아올 때마다 하나씩 — 홀수면 다루, 짝수면 미루. 키는 바꾸지 않는다.
pub const GATE_TURN_KEY: &str = "c2.water.gate_turn";

/// 물문을 누가 지키고 있나 — 다루가 풀린 뒤(`beaver` 끝)부터.
fn gate_kept(l: &Lore) -> bool {
    l.stage("beaver") == Stage::Done
}

/// 돌아온 길머리(W-9)를 볼 때인가: 기둥을 읽었고(`pillar` 끝) 원정대 귀환을 본 뒤, 아직 안 봤다.
pub fn water_home_due(l: &Lore) -> bool {
    nail_walks(l) && l.stage("pillar") == Stage::Done && l.home() && !l.water_home()
}

/// 돌아온 길머리(C-8)를 볼 때인가: 승강대가 돌고(`lift` 끝) 물가의 W-9를 본 뒤, 아직 안 봤다.
pub fn canopy_home_due(l: &Lore) -> bool {
    nail_walks(l) && l.stage("lift") == Stage::Done && l.water_home() && !l.canopy_home()
}

/// 돌아온 길머리(G-7)를 볼 때인가: 방울과 돌을 읽었고(`stone` 끝) 수관의 C-8을 본 뒤, 아직 안 봤다.
pub fn garden_home_due(l: &Lore) -> bool {
    nail_walks(l) && l.stage("stone") == Stage::Done && l.canopy_home() && !l.garden_home()
}

/// 다녀왔습니다(E-1 길머리)를 볼 때인가: 줄다리를 건너 맺음이 시작됐고(`home`) 아직 안 봤다. 보리가 문 밖까지 나와 있다
/// (H-8·W-9와 같은 자리). 앞의 "돌아온 길머리"(W-9·C-8·G-7)와 달리 앞 것을 보지 않아도 된다 — 맺음은 본편이라 막지 않는다.
/// 아직 안 본 앞 것이 있으면 그 사람에게 말을 걸 때 그것이 먼저 나온다(`meet`의 차례).
pub fn beyond_home_due(l: &Lore) -> bool {
    nail_walks(l) && l.stage("home") == Stage::Doing && !l.beyond_home()
}

/// 길머리 선반에 파수자의 매듭 끈이 놓였나(E-1, 0441 — 줄다리를 건너면 할배가 라미 편에 보낸 끈 한 토막).
pub fn cord_on_shelf(site: usize, l: &Lore) -> bool {
    shelf_at(site, l) && l.stage("bridge") == Stage::Done
}

/// 길머리 선반에 어치의 도토리가 놓였나(G-7 — 방울과 돌을 읽으면 토리가 도토 편에 보낸다, 0426). 마을 텃밭에 심으면 사라진다(0430).
pub fn acorn_on_shelf(site: usize, l: &Lore) -> bool {
    shelf_at(site, l) && l.stage("stone") == Stage::Done && !l.acorn_planted
}

/// 길머리 선반 곁에 윗마을의 방울이 걸려 있나(C-8 — 승강대가 돌면 수수·도토가 들고 내려와 건다, 0414).
pub fn bell_at(site: usize, l: &Lore) -> bool {
    shelf_at(site, l) && l.stage("lift") == Stage::Done
}

/// 나들이에서 길머리로 돌아오면 방울이 울리나: C-8에서 포포가 "돌아오면 치자"고 한 뒤.
pub fn bell_rings(l: &Lore) -> bool {
    l.stage("lift") == Stage::Done && l.canopy_home()
}

/// 길머리에 선반(과 미루의 조개)이 있나.
pub fn shelf_at(site: usize, l: &Lore) -> bool {
    site == HEAD && l.stage("pillar") == Stage::Done
}

/// 선반 곁 땅에 놓인 작은 것(E-2c, 0447 — `docs/chapter-2/endings.md` 2 "선반"): 지역마다 끝낸 고르는 일(0354) 하나에 하나.
/// 그림은 받은 시트 `ending_small.png`의 칸 = 이 차례(`art::draw_ending_small` — 나이테 조각만 아직 코드 대역 `render/wild.rs draw_shelf_small`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Small {
    /// 언덕: 라미의 노란 끈(샛길 셋).
    YellowCord,
    /// 언덕: 읽은 씨앗에서 핀 꽃 한 송이.
    Bloom,
    /// 언덕: 호박벌 꽃 그늘의 꽃잎.
    Petal,
    /// 언덕: 모모의 방울 짝.
    ChimePair,
    /// 언덕: 풀뿌리 굴에서 주운 뿌리 조각.
    RootBit,
    /// 정원: 토리에게 맡긴 씨앗 — 도토리 깍정이에 든 싹.
    Sprout,
    /// 정원: 생태 조사 일곱 포기를 묶은 풀 다발.
    Herbs,
    /// 정원: 숨은 물길(도랑 → 못)의 매끈한 조약돌.
    Pebble,
    /// 물가 숲: 수달 아이가 목걸이에서 떼어 준 조개 하나(0448).
    Shell,
    /// 물가 숲: 숨은 못의 물고기 떼가 남긴 은빛 비늘 하나(생태 조사, 0449).
    Scale,
    /// 수관: 나이테 방 바닥에서 주운 나이테 조각(생태 조사, 0455).
    RingChip,
}

/// 선반 곁의 작은 것들(지역 차례 — 언덕·물가 숲·수관·정원). 지역마다 끝낸 고르는 일 가운데 **표에서 앞의 것** 하나만(endings.md 2
/// "지역마다 고른 일 하나에 작은 것 하나"). 바람 너머는 고르는 일을 만들 때 줄을 더한다(수관은 나이테 방, 0455). 선반이 서기 전엔 없다.
pub fn smalls_on_shelf(site: usize, l: &Lore) -> Vec<Small> {
    if !shelf_at(site, l) {
        return Vec::new();
    }
    let hill = [
        (l.paths >= 2, Small::YellowCord),
        (
            l.grow.iter().any(|&g| g >= crate::errands::GROW_FULL),
            Small::Bloom,
        ),
        (l.bee, Small::Petal),
        (l.charm >= 3, Small::ChimePair),
        (l.cave, Small::RootBit),
    ];
    let water = [(l.shell >= 3, Small::Shell), (l.fish >= 2, Small::Scale)];
    let canopy = [(l.rings == crate::errands::RINGS_ALL, Small::RingChip)];
    let garden = [
        (l.lost >= 3, Small::Sprout),
        (l.survey == crate::errands::SURVEY_ALL, Small::Herbs),
        (l.drain, Small::Pebble),
    ];
    [&hill[..], &water[..], &canopy[..], &garden[..]]
        .iter()
        .filter_map(|region| region.iter().find(|(done, _)| *done).map(|(_, k)| *k))
        .collect()
}

/// 라미의 판자(H-8 뒤): 길머리의 땅 층 글자 `E`에 선다.
pub const BOARD_MARK: char = 'E';

/// 이 자리에 라미의 판자가 서 있나(원정대 귀환을 본 뒤의 길머리).
pub fn board_at(site: usize, l: &Lore) -> bool {
    site == HEAD && l.home()
}

/// 이 자리의 들판에 함께 걷는 이(S11 T3 "사건이 정한 때부터 그 지역이 풀릴 때까지"): 언덕은 `herd`가 시작되면 모모,
/// 황새 일이 끝나면 떠난다. 물가 숲은 콩이를 디딤돌로 둑 위에 오르면(`weir` 끝, `regions.md` "콩이가 동행이 된다")
/// 콩이, 둑 목수 일이 끝나면(`beaver` 끝) 떠난다(0378). 월드는 이것으로 동행을 세운다(`World::sync_companion`).
pub fn companion_at(site: usize, l: &Lore) -> Option<crate::world::Who> {
    use crate::world::Who;
    match site {
        HILL if l.stage("herd") >= Stage::Doing && l.stage("stork") < Stage::Done => {
            Some(Who::Momo)
        }
        WATER if l.stage("weir") == Stage::Done && l.stage("beaver") < Stage::Done => {
            Some(Who::Kongi)
        }
        // 수관(0408): 셋째 연결 자리부터 수수가 손이 남는다(C-3 "이제 나도 손이 남네") — 셋을 다 묶을 때까지.
        // 그 뒤(승강대·까치 내외)의 동행은 그 조각에서 늘린다.
        CANOPY if l.stage("knots") == Stage::Doing && l.knots_part() >= 2 => Some(Who::Susu),
        // 잊힌 정원(0421): 돌담을 넘은 뒤 뜰 셋을 도는 동안 도토가 곁에 — 씨앗 굴·도랑·뜰(같은 자리의 지도 모두).
        GARDEN if l.stage("yards") == Stage::Doing => Some(Who::Doto),
        _ => None,
    }
}

/// 이 자리의 주인(황새)이 지금 어떤가(0349) — 월드가 이것으로 주인을 세운다(`World::sync_keeper`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeper {
    /// 아직 없다(언덕: 둥지 어귀의 일이 끝나기 전 — 둥지는 비어 있다).
    Away,
    /// 둥지에서 가지를 끼우고 있다. 싸움터에 들어서면 H-5가 시작된다(`AdvEvent::KeeperNear`).
    Waiting,
    /// 싸움(`stork` 하는 중): 싸움터에 들어서면 깬다. 나가면 둥지로 돌아간다.
    Fighting,
    /// 둥지를 풀고 외나무에 앉아 있다(`stork` 끝 — 풀린 뒤).
    Calm,
}

/// 이 자리의 주인. 사건이 없는 지도(개발 줄의 싸움터)는 늘 싸움.
pub fn keeper_at(site: Option<usize>, l: &Lore) -> Keeper {
    match site {
        Some(HILL) if l.stage("herd") < Stage::Done => Keeper::Away,
        Some(HILL) => match l.stage("stork") {
            Stage::NotYet => Keeper::Waiting,
            Stage::Doing => Keeper::Fighting,
            Stage::Done => Keeper::Calm,
        },
        // 다루(0373): 둑 위에 올라선 뒤(`weir` 끝)부터 마당에서 기다린다.
        Some(WATER) if l.stage("weir") < Stage::Done => Keeper::Away,
        Some(WATER) => match l.stage("beaver") {
            Stage::NotYet => Keeper::Waiting,
            Stage::Doing => Keeper::Fighting,
            Stage::Done => Keeper::Calm,
        },
        // 까치 내외(0410): 셋을 다 묶은 뒤(`knots` 끝 — 줄사다리가 내려온다)부터 꼭대기 둥지에서 기다린다.
        Some(CANOPY) if l.stage("knots") < Stage::Done => Keeper::Away,
        Some(CANOPY) => match l.stage("magpie") {
            Stage::NotYet => Keeper::Waiting,
            Stage::Doing => Keeper::Fighting,
            Stage::Done => Keeper::Calm,
        },
        // 어치 토리(0423): 담 안의 뜰 셋을 다 돌본 뒤(`yards` 끝)부터 참나무 밑에서 기다린다.
        Some(GARDEN) if l.stage("yards") < Stage::Done => Keeper::Away,
        Some(GARDEN) => match l.stage("jay") {
            Stage::NotYet => Keeper::Waiting,
            Stage::Doing => Keeper::Fighting,
            Stage::Done => Keeper::Calm,
        },
        // 조청 할배(0437): 사람들이 모여 바람 고개에 든 뒤(`gather` 끝)부터 가운데 섬에서 기다린다.
        Some(BEYOND) if l.stage("gather") < Stage::Done => Keeper::Away,
        Some(BEYOND) => match l.stage("warden") {
            Stage::NotYet => Keeper::Waiting,
            Stage::Doing => Keeper::Fighting,
            Stage::Done => Keeper::Calm,
        },
        _ => Keeper::Fighting,
    }
}

/// 주인 앞에 섰다: 언덕이면 황새(H-5) — `stork`를 "하는 중"으로(둥지 어귀의 일이 끝났을 때만), 물가 숲이면 다루(W-6,
/// 0373) — `beaver`를(둑 위에 오른 뒤만), 수관 마을이면 까치 내외(C-4, 0410) — `magpie`를(셋을 다 묶은 뒤만), 잊힌 정원이면
/// 어치 토리(G-3, 0423) — `jay`를(뜰 셋을 다 돌본 뒤만), 바람 너머면 조청 할배(B-4, 0437) — `warden`을(모인 뒤만).
/// 기록이 바뀌었으면 true.
pub fn record_keeper_near(p: &mut Profile, site: Option<usize>) -> bool {
    let (before, id) = match site {
        Some(WATER) => ("weir", "beaver"),
        Some(CANOPY) => ("knots", "magpie"),
        Some(GARDEN) => ("yards", "jay"),
        Some(BEYOND) => ("gather", "warden"),
        _ => ("herd", "stork"),
    };
    if ventures::stage(p, before) != Stage::Done {
        return false;
    }
    ventures::get(id).is_some_and(|v| ventures::start(p, v))
}

/// 나루의 야영 자리에서 쉬었다(W-4 밤 앞, 0364): 둑 밑의 일(`jam`)이 끝났으면 `ferry`를 시작한다 — 밤이 된다.
/// 기록이 바뀌었으면 true(한 번).
pub fn record_ferry_night(p: &mut Profile) -> bool {
    if ventures::stage(p, "jam") != Stage::Done {
        return false;
    }
    ventures::get("ferry").is_some_and(|v| ventures::start(p, v))
}

/// 나루의 밤 한 토막을 넘겼다(0364): `n`째까지(1 = 선착의 짐을 지켰다 — 밧줄이 풀린다). `ferry`를 하는 중일 때만.
pub fn record_ferry_part(p: &mut Profile, n: u8) -> bool {
    ventures::stage(p, "ferry") == Stage::Doing && ventures::pass_part(p, "ferry", n)
}

/// 이 지역의 지키기를 시작해도 되나(0347): 언덕의 갇힌 무리는 모모와 함께(`herd` 시작) 들어섰을 때부터.
/// 수관 마을은 도토가 길을 잡은 뒤(`knots` 하는 중) — 연결 자리마다(M6).
/// 사건이 없는 개발 지도는 늘 된다.
/// 물가 숲은 나루의 밤(`ferry` 하는 중)의 토막마다 — 나루는 첫 토막(선착의 짐, 0364), 떠내려가는 배는 둘째(0365).
pub fn guard_open(region: Option<usize>, l: &Lore) -> bool {
    let night = l.stage("ferry") == Stage::Doing;
    match (region, site_of(region)) {
        (Some(wild::DRIFT), _) => night && l.ferry_part() == 1,
        // 오르는 바구니(0411): 첫 오름 동안만.
        (Some(wild::LIFT), _) => l.stage("lift") == Stage::Doing && l.lift_part() == 0,
        (_, Some(HILL)) => l.stage("herd") >= Stage::Doing,
        (_, Some(WATER)) => night && l.ferry_part() == 0,
        (_, Some(CANOPY)) => l.stage("knots") == Stage::Doing,
        // 줄에 걸린 것들(B-2, 0433): 고치 셋 곁의 장면 뒤에.
        (_, Some(BEYOND)) => l.stage("caught") == Stage::Doing,
        _ => true,
    }
}

/// 이 지역의 지킬 것이 이미 떠났나(0364): 나루의 짐은 첫 토막을 지나면 배에 실려 떠내려갔다 — 날이 샌 뒤에도 선착에 없다.
/// 떠내려가는 배의 짐은 섬에 닿으면(둘째 토막을 넘기면) 내렸다(0365).
/// (언덕의 무리는 사건의 끝 `Fact::GuardEnded`가 걷는다.)
pub fn guard_gone(region: Option<usize>, l: &Lore) -> bool {
    let done = l.stage("ferry") == Stage::Done;
    match (region, site_of(region)) {
        (Some(wild::DRIFT), _) => done || l.ferry_part() >= 2,
        (Some(wild::LIFT), _) => l.stage("lift") == Stage::Done || l.lift_part() >= 1,
        (_, Some(WATER)) => done || l.ferry_part() >= 1,
        (_, Some(CANOPY)) => l.stage("knots") == Stage::Done,
        // 풀려난 여행자 셋은 고치 자리를 떠났다(0433).
        (_, Some(BEYOND)) => l.stage("caught") == Stage::Done,
        _ => false,
    }
}

/// 연결 자리 하나를 묶었다(M6 `knots`): `n`째까지. 셋이면 `knots`를 끝낸다. 하는 중일 때만. 기록이 바뀌었으면 true.
pub fn record_knot(p: &mut Profile, n: u8) -> bool {
    if ventures::stage(p, "knots") != Stage::Doing || !ventures::pass_part(p, "knots", n) {
        return false;
    }
    if n as usize >= crate::wild::KNOT_MARKS.len() {
        if let Some(v) = ventures::get("knots") {
            ventures::finish(p, v);
        }
    }
    true
}

/// 뜰 하나(또는 볕 드는 뜰의 화단 하나)를 끝냈다(0418, `yards` 하는 중일 때만): 비트를 더하고, 셋 다면 `yards`를 끝낸다.
/// 기록이 바뀌었으면 true.
pub fn record_yard(p: &mut Profile, bit: u8) -> bool {
    use crate::vines::{add_yard, YARDS_ALL};
    if ventures::stage(p, "yards") != Stage::Doing {
        return false;
    }
    let before = ventures::part(p, "yards");
    let after = add_yard(before, bit);
    if after == before {
        return false;
    }
    p.set_count(&ventures::part_key("yards"), after as u32);
    if after & YARDS_ALL == YARDS_ALL {
        if let Some(v) = ventures::get("yards") {
            ventures::finish(p, v);
        }
    }
    true
}

/// 새 승강대의 첫 오름을 지켜 냈다(0411, `lift` 토막 1): 하는 중일 때만. 기록이 바뀌었으면 true.
pub fn record_lift_part(p: &mut Profile, n: u8) -> bool {
    ventures::stage(p, "lift") == Stage::Doing && ventures::pass_part(p, "lift", n)
}

/// 바람 고개의 줄다리 곁에 선 라미의 자리(0440, 바람 고개 지도에만 있다).
pub const BRIDGE_RAMI_MARK: char = '8';

/// 줄다리(0440)의 토막을 적는다 — `bridge`를 하는 중일 때만(B-7을 보면 1).
pub fn record_bridge_part(p: &mut Profile, n: u8) -> bool {
    ventures::stage(p, "bridge") == Stage::Doing && ventures::pass_part(p, "bridge", n)
}

/// 새 승강대가 오르내리나(`lift` 끝 — `regions.md` 수관 마을 "풀린 뒤"): 그 뒤 까치 내외는 꼭대기 둥지를 비우고 가지 층
/// 승강대 곁에, 윗마을의 세 쪽은 광장에서 승강대 앞으로 옮겨 같이 바구니를 기다린다(0413).
pub fn lift_running(l: &Lore) -> bool {
    l.stage("lift") == Stage::Done
}

/// 물가 둑의 걷어 쌓은 가지(0374)가 한 단 줄었나: 까치 내외와의 흥정(C-5, 0410)에서 쇠고리 값으로 "가지 한 단"을 줬다 —
/// `magpie`가 끝나면 둑 밑 더미는 두 단에서 한 단(0413).
pub fn heap_paid(l: &Lore) -> bool {
    l.stage("magpie") == Stage::Done
}

/// 장신구 칸을 더해 주는 주머니(S7b G4, 0412): 수수가 새 승강대를 짓기 시작하는 장면(C-6)에서 가방에 단다 — 한 번,
/// 조건 없이, 넷째는 없다. 기록의 함수라 1장의 런·실의 꿈에서도 셋이다(가방은 하나). 앱이 `World::inv.pockets`에 넣는다.
pub fn charm_pockets(p: &Profile) -> usize {
    usize::from(crate::ventures::stage(p, "lift") != crate::ventures::Stage::NotYet)
}

/// 승강 바구니를 타고 갈 곳(0411 — `boat_trip`의 틀): 가지 층의 틀 앞에서 · 오르는 바구니에서 · 꼭대기의 바구니에서.
/// 첫 오름(`lift` 하는 중, 토막 0)은 오르는 바구니(T4)로, 지켜 낸 뒤(토막 1)는 꼭대기로. `lift`가 끝나면 바구니가
/// 가지 층과 꼭대기를 오르내린다(`regions.md` 풀린 뒤 "새 바구니가 오르내린다").
pub fn lift_trip(region: Option<usize>, l: &Lore) -> Option<(usize, char)> {
    let stage = l.stage("lift");
    match region {
        Some(wild::BOUGHS) if stage == Stage::Doing && l.lift_part() == 0 => {
            Some((wild::LIFT, 'P'))
        }
        Some(wild::BOUGHS) if stage == Stage::Done => Some((wild::TOP, wild::LIFT_TOP)),
        Some(wild::LIFT) if stage == Stage::Doing && l.lift_part() == 0 => None,
        Some(wild::LIFT) if stage == Stage::Doing => Some((wild::TOP, wild::LIFT_TOP)),
        // 이어하기·개발 줄로 바구니에 서 있는데 탈 일이 없으면 가지 층으로 내린다.
        Some(wild::LIFT) => Some((wild::BOUGHS, wild::LIFT_BOUGHS)),
        Some(wild::TOP) if stage == Stage::Done => Some((wild::BOUGHS, wild::LIFT_BOUGHS)),
        // 하미의 배웅(0472): 빈 바구니가 밑동에 내려와 기다린다 — 줄기 속을 돌지 않고 가지 층으로.
        Some(wild::CANOPY_ROOT)
            if stage == Stage::Done && crate::road_lamps::send_off(l, crate::road_lamps::HAMI) =>
        {
            Some((wild::BOUGHS, wild::LIFT_BOUGHS))
        }
        _ => None,
    }
}

/// 나룻배를 타고 갈 곳(0365): 지금 지역에서 배(나루의 `BOAT_MARK`·떠내려가는 배의 뱃머리)에 오르면 어느 지역의 어느 글자로.
/// 나루 — 밧줄이 풀린 뒤(첫 토막을 넘김) 아직 배에 안 올랐으면 떠내려가는 배로. 떠내려가는 배 — 섬에 닿을 차례가
/// 아니면(둘째 토막을 넘겼거나 나루의 밤이 아니면) 섬의 서쪽 기슭(`3`)으로 내린다. 그 밖엔 `None`(배는 그림만).
/// 장면이 배에 태울 때(`Cue::Boat`)와 쓰러진 뒤·이어하기의 길이 같다.
pub fn boat_trip(region: Option<usize>, l: &Lore) -> Option<(usize, char)> {
    let doing = l.stage("ferry") == Stage::Doing;
    match region {
        Some(wild::FERRY) if doing && l.ferry_part() == 1 => Some((wild::DRIFT, 'P')),
        Some(wild::DRIFT) if !(doing && l.ferry_part() == 1) => Some((wild::FERRY, '3')),
        // 섬에 내린 뒤(셋째 토막) 기슭에 있으면(이어하기가 그 앞을 적었다) 선착에서 섬으로 건너간다 — 배는 섬에 있으니
        // 미루가 태워 준 셈(그림은 없다, 0366 "다르게 한 것"). 섬에 갇혀 날이 새지 않는 일이 없게.
        Some(wild::FERRY) if doing && l.ferry_part() >= 2 => Some((wild::FERRY, '3')),
        _ => None,
    }
}

/// 나루 지도의 나룻배 그림이 섬 서쪽 기슭에 얹혀 있는가(0365·0498) — 나루의 밤에 떠내려가는 배가 섬에 닿은 뒤(둘째 토막을
/// 넘김)부터 날이 샐 때까지. 그 밖엔 선착 끝에 있다. 밧줄이 풀린 뒤(첫 토막) 아직 배에 오르지 않은 동안도 선착이다 —
/// 그때 선착 끝에서 배에 오르니(`boat_trip`) 버튼이 뜨는 자리에 배가 보여야 한다. 전엔 첫 토막부터 선착의 배를 그리지 않아,
/// 밧줄 장면(W-4b) 도중에 닫고 이어 하거나 떠내려가는 배에서 쓰러져 돌아오면 빈 물에 "배에 오르기"만 떴다.
pub fn boat_on_isle(region: Option<usize>, l: &Lore) -> bool {
    region == Some(wild::FERRY) && l.stage("ferry") == Stage::Doing && l.ferry_part() >= 2
}

/// 섬의 솟는 구멍이 열리는가(0366): 나루의 밤에 떠내려가는 배가 섬에 닿은 뒤(둘째 토막을 넘김)부터 날이 샐 때까지.
pub fn seeps_open(region: Option<usize>, l: &Lore) -> bool {
    region == Some(wild::FERRY) && l.stage("ferry") == Stage::Doing && l.ferry_part() >= 2
}

/// 이 자리가 밤인가(0364): 물가 숲은 나루에서 쉬고 나서(`ferry` 시작) 날이 샐 때(`ferry` 끝)까지 — 세 장 모두.
pub fn night_at(site: Option<usize>, l: &Lore) -> bool {
    site == Some(WATER) && l.stage("ferry") == Stage::Doing
}

/// 기록이 정하는 2장 들판의 모습: 사건 단계와 읽은 것. 월드가 들고 다닌다(지역을 건너도 그대로).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lore {
    /// 지금 걷는 이(0475) — 앱이 기록을 읽을 때 붙인다(`walked_by`). 빈 역할을 Naïl이 메우고, 장면이 Naïl의 것인 자리를 비운다.
    walker: Character,
    /// 고를 수 있는 이들(`characters::ALL` 차례 비트).
    cast: u8,
    stages: [u8; VENTURES.len()],
    found: u32,
    home: bool,
    /// 고르는 일(0354, `errands.rs`): 라미의 샛길 단계 · 닿은 표시 막대 · 씨앗마다 자람 · 꽃 그늘 · 방울 단계.
    paths: u8,
    path_seen: u8,
    grow: [u8; 3],
    bee: bool,
    /// 정원의 사마귀를 이겼다(돌담 틈, 0462).
    mantis: bool,
    charm: u8,
    /// 어치의 씨앗(0427, `errands::lost_stage`).
    lost: u8,
    /// 수달 아이의 조개 목걸이(0448, `errands::shell_stage`).
    shell: u8,
    /// 윗마을 아이에게 보여 준 것(0454, `errands::kid_gift`).
    kid: Option<crate::errands::KidGift>,
    /// 물가 숲 생태 조사(0449, `errands::fish_stage`).
    fish: u8,
    /// 물길 굴의 무무를 풀어 주었다(`key::MUMU_FREED` — 숨은 못에서 포포의 한마디가 하나 더).
    mumu: bool,
    /// 생태 조사(0428): 포포가 말을 꺼냈나 · 제자리에 꽂은 포기 비트(`errands::survey_bits`).
    survey_asked: bool,
    survey: u8,
    /// 수관 생태 조사(0455): 포포가 나이테 방 이야기를 꺼냈나 · 드러낸 새김 비트(`errands::rings_bits`).
    rings_asked: bool,
    rings: u8,
    /// 바람 너머 생태 조사(0464): 포포가 줄에 걸린 씨앗 이야기를 꺼냈나 · 맞힌 씨앗 비트(`errands::seeds_bits`).
    seeds_asked: bool,
    seeds: u8,
    rewalk: u8,
    packs: u8,
    /// 나루 지키기(0364)에서 넘긴 토막 수(`ventures::part`).
    ferry: u8,
    /// 묶은 연결 자리 수(M6 `knots`).
    knots: u8,
    /// 뜰 셋(M7 `yards`, 0418)의 기록 비트(`vines::YARD_*`·`SUN_BED_BIT`).
    yards: u8,
    /// 새 승강대(M6 `lift`, 0411)에서 넘긴 토막 수 — 1이면 첫 오름을 지켜 냈다(꼭대기로).
    lift: u8,
    /// 줄다리(M8 `bridge`, 0440)에서 넘긴 토막 수 — 1이면 다리 한끝의 B-7을 봤다.
    bridge: u8,
    /// 돌아온 길머리(W-9, 0374)를 봤다 · 오늘 물문지기가 다루다.
    water_home: bool,
    /// 돌아온 길머리(C-8, 0414)를 봤다.
    canopy_home: bool,
    garden_home: bool,
    beyond_home: bool,
    /// 어치의 도토리를 마을 텃밭에 심었다(0430 — 선반에서 사라진다).
    acorn_planted: bool,
    /// 풀뿌리 굴을 한 번이라도 끝까지(`errands::CAVE_KEY`) · 숨은 물길을 찾았다(`errands::DRAIN_PATH`) — 선반의 작은 것(0447).
    cave: bool,
    /// 정원의 돌담 굴을 한 번이라도 끝까지(배웅의 "못 본 곳", 0472).
    garden_cave: bool,
    drain: bool,
    daru_turn: bool,
    /// 새 사람들의 등불(0472, `road_lamps::ALL` 차례 — 0..=2).
    lamps: [u8; crate::road_lamps::COUNT],
}

impl Lore {
    pub fn of(p: &Profile) -> Lore {
        let mut l = Lore::default();
        for (i, d) in crate::characters::ALL.iter().enumerate() {
            if d.available(p) {
                l.cast |= 1 << i;
            }
        }
        for (i, v) in VENTURES.iter().enumerate() {
            l.stages[i] = ventures::stage(p, v.id) as u8;
        }
        for (i, r) in READS.iter().enumerate() {
            if p.flag(&find_key(r.id)) {
                l.found |= 1 << i;
            }
        }
        l.home = p.flag(HOME_KEY);
        l.paths = crate::errands::paths_stage(p);
        for i in 0..crate::errands::PATH_COUNT {
            if p.flag(&crate::errands::path_key(i)) {
                l.path_seen |= 1 << i;
            }
        }
        for (k, &s) in SEEDS.iter().enumerate() {
            l.grow[k] = crate::errands::grown(p, s);
        }
        l.bee = p.flag(crate::errands::BEE_KEY);
        l.mantis = p.flag(crate::errands::MANTIS_KEY);
        l.charm = crate::errands::charm_stage(p);
        l.lost = crate::errands::lost_stage(p);
        l.shell = crate::errands::shell_stage(p);
        l.kid = crate::errands::kid_gift(p);
        l.fish = crate::errands::fish_stage(p);
        l.mumu = p.flag(crate::profile::key::MUMU_FREED);
        l.survey_asked = p.flag(crate::errands::SURVEY_ASK);
        l.survey = crate::errands::survey_bits(p);
        l.rings_asked = p.flag(crate::errands::RINGS_ASK);
        l.rings = crate::errands::rings_bits(p);
        l.seeds_asked = p.flag(crate::errands::SEEDS_ASK);
        l.seeds = crate::errands::seeds_bits(p);
        l.packs = crate::errands::packs_bits(p);
        l.rewalk = crate::errands::rewalk_bits(p);
        l.ferry = ventures::part(p, "ferry");
        l.knots = ventures::part(p, "knots");
        l.yards = ventures::part(p, "yards");
        l.lift = ventures::part(p, "lift");
        l.bridge = ventures::part(p, "bridge");
        l.water_home = p.flag(WATER_HOME_KEY);
        l.canopy_home = p.flag(CANOPY_HOME_KEY);
        l.garden_home = p.flag(GARDEN_HOME_KEY);
        l.beyond_home = p.flag(BEYOND_HOME_KEY);
        l.acorn_planted = p.flag(crate::garden::KEY_ACORN);
        l.cave = p.count(crate::errands::CAVE_KEY) > 0;
        l.garden_cave = p.count(crate::errands::GARDEN_CAVE_KEY) > 0;
        l.lamps = std::array::from_fn(|i| crate::road_lamps::level(p, i));
        l.drain = p.flag(&crate::atlas::path_key(crate::errands::DRAIN_PATH));
        l.daru_turn = p.count(GATE_TURN_KEY) % 2 == 1;
        l
    }

    /// 걷는 이를 붙인다(0475).
    pub fn walked_by(mut self, ch: Character) -> Lore {
        self.walker = ch;
        self
    }

    pub fn walker(&self) -> Character {
        self.walker
    }

    /// 마을로 돌아와 고를 수 있는 이인가(0475).
    pub fn unlocked(&self, ch: Character) -> bool {
        crate::characters::ALL
            .iter()
            .position(|d| d.id == ch)
            .is_some_and(|i| self.cast & (1 << i) != 0)
    }

    /// 2장 사람에게 나눠 준 등불의 단계(0472).
    pub fn lamp(&self, i: usize) -> u8 {
        self.lamps[i]
    }

    /// 이 자리의 발견한 굴을 끝까지 가 봤나(언덕·정원 — 배웅이 있는 두 곳만 안다).
    pub fn cave_done(&self, site: usize) -> bool {
        match site {
            crate::atlas::GARDEN => self.garden_cave,
            _ => self.cave,
        }
    }

    /// 돌아온 길머리(W-9)를 봤다.
    pub fn water_home(&self) -> bool {
        self.water_home
    }

    /// 돌아온 길머리(C-8)를 봤다.
    pub fn canopy_home(&self) -> bool {
        self.canopy_home
    }

    /// 돌아온 길머리(G-7)를 봤다.
    pub fn garden_home(&self) -> bool {
        self.garden_home
    }

    /// 다녀왔습니다(E-1 길머리)를 봤나.
    pub fn beyond_home(&self) -> bool {
        self.beyond_home
    }

    /// 오늘 물문 곁에 선 이가 다루다(아니면 미루, 0374).
    pub fn daru_turn(&self) -> bool {
        self.daru_turn
    }

    /// 묶은 연결 자리 수(0..3, M6 `knots`) — 다음에 묶을 자리는 `wild::KNOT_MARKS`의 이 번호.
    /// 뜰 셋(0418)의 기록 비트 — 끝난 뜰 몫·깨운 화단.
    pub fn yard_bits(&self) -> u8 {
        self.yards
    }

    pub fn knots_part(&self) -> u8 {
        self.knots
    }

    /// 새 승강대에서 넘긴 토막 수(0 = 바구니에 오르기 전, 1 = 첫 오름을 지켜 냈다 — 꼭대기로, 0411).
    pub fn lift_part(&self) -> u8 {
        self.lift
    }

    /// 줄다리에서 넘긴 토막 수(0 = 다리 한끝의 할배에게 아직, 1 = B-7을 봤다 — 건너가면 B-8, 0440).
    pub fn bridge_part(&self) -> u8 {
        self.bridge
    }

    /// 나루 지키기에서 넘긴 토막 수(0 = 선착의 짐부터, 1 = 떠내려가는 배부터, 2 = 섬의 구멍부터).
    pub fn ferry_part(&self) -> u8 {
        self.ferry
    }

    /// 라미의 샛길: 0 아직 · 1 하는 중 · 2 끝(야영 자리 사이를 건너다닌다).
    pub fn paths(&self) -> u8 {
        self.paths
    }

    /// 표시 막대 `i`에 닿았다.
    pub fn path_seen(&self, i: usize) -> bool {
        self.path_seen & (1 << i) != 0
    }

    /// 낯선 씨앗 `k`(`SEEDS` 차례)의 자람 단계(0 = 아직 싹 안 남, `GROW_FULL` = 꽃).
    pub fn grown(&self, k: usize) -> u8 {
        self.grow.get(k).copied().unwrap_or(0)
    }

    /// 꽃 둔덕의 호박벌을 이겼다(꽃 그늘).
    pub fn bee(&self) -> bool {
        self.bee
    }

    /// 정원 돌담 굴 뜰의 사마귀를 이겼다 — 잔디와 뜰 사이 돌담에 틈(0462).
    pub fn mantis(&self) -> bool {
        self.mantis
    }

    /// 모모의 방울: 0 아직 · 1 큰 풀 속에 · 2 주웠다 · 3 건넸다.
    /// 모모로 걷는 동안은 제 부탁을 제게 하지 않는다 — 큰 풀 속의 방울이 보이지 않는다(0330 4).
    pub fn charm(&self) -> u8 {
        if self.charm == 1 && self.walker == Character::Momo {
            0
        } else {
            self.charm
        }
    }

    /// 어치의 씨앗 단계(0427): 0 아직 · 1 찾는 중 · 2 찾았다 · 3 토리가 그냥 둔다.
    pub fn lost(&self) -> u8 {
        self.lost
    }

    /// 수달 아이의 조개 목걸이 단계(0448): 0 아직 · 1 찾는 중 · 2 주웠다 · 3 돌려주었다.
    pub fn shell(&self) -> u8 {
        self.shell
    }

    /// 윗마을 아이에게 보여 준 것(0454) — 그림이 광장에 걸려 있다.
    pub fn kid(&self) -> Option<crate::errands::KidGift> {
        self.kid
    }

    /// 물가 숲 생태 조사 단계(0449): 0 아직 · 1 떼를 따라가는 중 · 2 숨은 못에 닿았다.
    pub fn fish(&self) -> u8 {
        self.fish
    }

    /// 물길 굴의 무무를 풀어 주었나(0449 숨은 못의 한마디).
    pub fn mumu(&self) -> bool {
        self.mumu
    }

    /// 생태 조사(0428): 포포가 말을 꺼냈나.
    pub fn survey_asked(&self) -> bool {
        self.survey_asked
    }

    /// 생태 조사: 제자리에 꽂은 포기 비트(지도 글자 차례).
    pub fn survey(&self) -> u8 {
        self.survey
    }

    /// 수관 생태 조사(0455): 포포가 나이테 방 이야기를 꺼냈나.
    pub fn rings_asked(&self) -> bool {
        self.rings_asked
    }

    /// 나이테 방: 드러낸 새김 비트(지도 글자 차례).
    pub fn rings(&self) -> u8 {
        self.rings
    }

    pub fn seeds_asked(&self) -> bool {
        self.seeds_asked
    }

    pub fn seeds(&self) -> u8 {
        self.seeds
    }

    /// 다시 걷기(0465): 밟아 본 새 길의 비트.
    pub fn packs(&self) -> u8 {
        self.packs
    }

    pub fn rewalk(&self) -> u8 {
        self.rewalk
    }

    pub fn stage(&self, id: &str) -> Stage {
        match VENTURES
            .iter()
            .position(|v| v.id == id)
            .map(|i| self.stages[i])
        {
            Some(2) => Stage::Done,
            Some(1) => Stage::Doing,
            _ => Stage::NotYet,
        }
    }

    pub fn found(&self, read: usize) -> bool {
        self.found & (1 << read) != 0
    }

    /// 원정대 귀환(H-8)을 봤다.
    pub fn home(&self) -> bool {
        self.home
    }
}

/// 말을 걸면 하는 일.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meet {
    /// 라미와 처음(H-1): `tracks`가 시작된다.
    RamiFirst,
    /// 그 뒤의 라미: 짧은 한마디(차례로).
    RamiChat,
    /// 들판의 모모(H-3): `tracks`가 끝난다.
    MomoFirst,
    /// 둥지 어귀의 모모(H-4 처음, 0347): `herd`가 시작된다 — 모모가 동행이 되고 지키기가 열린다.
    MomoHerd,
    /// 길머리의 보리·모모·라미(H-8, 0351): 원정대 귀환. 기록 `HOME_KEY`.
    Home,
    /// 귀환 뒤 판자 곁의 라미가 처음: 샛길 셋을 부탁한다(고르는 일, 0354).
    RamiPaths,
    /// 귀환 뒤 판자 곁의 라미: 짧은 한마디(차례로 — 샛길 부탁의 단계에 따라).
    RamiBoard,
    /// 풀린 뒤의 황새(0352): 딱딱(차례로).
    DuduChat,
    /// 나루지기 미루와 처음(W-1): `dry`가 시작된다 — 읽을 것 셋이 열린다.
    MiruFirst,
    /// 그 뒤의 미루: 짧은 한마디(차례로).
    MiruChat,
    /// 물가 숲 나룻가의 모모: 기다리는 중(차례로).
    MomoWait,
    /// 둑 위의 다루(M5-2): "바빠. 가." — 둑 위에 오를 수 있게 되면(`weir`) 바뀐다.
    DaruChat,
    /// 나루에 온 콩이(W-5, 0371): `weir`가 시작된다.
    KongiCome,
    /// 둑 허리 마지막 턱의 콩이(W-5b): 디딤돌로 둑 위에 오른다(처음이면 `weir`가 끝난다 — 월드의 `Fact::Climbed`).
    KongiStep,
    /// 다루가 풀린 뒤의 미루·다루(0374 — 물문을 번갈아 본다): 짧은 한마디(차례로).
    GateChat(Folk),
    /// 길머리의 콩이·보리·라미(W-9, 0374): 돌아온 길머리. 기록 `WATER_HOME_KEY`.
    WaterHome,
    /// 밑동의 하미(C-1 뒤, 0384)·광장의 하미(C-2 뒤, 0406): 짧은 한마디(차례로 — 자리마다 다른 줄).
    HamiChat,
    /// 광장의 윗마을 사람(C-2, 0406): 저마다 한마디(쪽마다 — 다투기 전이면 다투는 말, 뒤면 속말).
    UpperChat(u8),
    /// 윗마을 아이의 부탁(0454): 아랫세상 것을 보여 달라 — 물음으로 고른다.
    KidGift,
    /// 광장의 모모(C-2, 0406): 아이들과 노는 중(차례로).
    MomoCanopy,
    /// 줄기 곁의 수수(C-2 뒤, 0406): 줄을 꼬며(차례로).
    SusuChat,
    /// 서쪽 다리 밑의 도토(C-3, M6)가 처음: `knots`가 시작된다.
    DotoFirst,
    /// 그 뒤의 도토: 다음 연결 자리를 가리킨다(묶은 수에 따라).
    DotoChat,
    /// 까치 내외가 풀린 뒤 옛 승강대 틀 앞의 수수(C-6, 0411): `lift`가 시작된다 — 새 바구니를 짜 첫 오름.
    LiftBuild,
    /// 승강대 곁의 마리·모리(풀린 뒤, 0413): 떨어진 것을 기다리며(차례로).
    MagpieChat,
    /// 길머리의 수수·도토·라미(C-8, 0414): 윗마을의 방울. 기록 `CANOPY_HOME_KEY`.
    CanopyHome,
    /// 길머리의 도토·라미(G-7, 0426): 선반의 어치의 도토리. 기록 `GARDEN_HOME_KEY`.
    GardenHome,
    /// 길머리의 보리·라미(E-1, 0441): 다녀왔습니다 — 선반의 넷째 것 매듭 끈. 기록 `BEYOND_HOME_KEY`.
    BeyondHome,
    /// 토리가 물러난 뒤 참나무 곁의 도토·토리(G-5, 0424): 라미가 지도판을 메고 오고, 토리가 자리를 부른다 — `handover`가 끝난다.
    Handover,
    /// 풀린 뒤 가지 위의 토리(0424): 흘끗 보고 한마디(차례로).
    ToriChat,
    /// 건네받은 자리 뒤의 토리(0427 어치의 씨앗): 처음이면 자리가 떠오르지 않는 씨앗 하나 이야기, 싹을 찾은 뒤면 알린다.
    ToriSeed,
    /// 아랫마을 집 앞의 수달 아이(0448): 처음이면 못에 빠뜨린 목걸이 이야기, 주운 뒤면 돌려준다, 그 밖엔 한마디(단계로).
    OtterKid,
    /// 건네받은 자리 뒤 정원의 라미(0424): 줄 그은 지도 곁에서(차례로).
    RamiGarden,
    /// 바람 너머 고개 밑의 모모(B-1 뒤, 0432): 기다리는 중(차례로).
    MomoPass,
    /// 바람 너머에 모인 사람(B-3 뒤, 0436): 그 사람이 올라와서 한 말을 다시(까치 내외는 셋의 흥정, 콩이는 모모와 투닥).
    Gathered(Folk),
    /// 빈 역할을 메운 Naïl(0475): 그 자리의 한마디.
    NailStand,
    /// 콩이로 걷는 동안 둑 허리 끝에서 디딤돌이 되어 주는 Naïl(0475): 등을 밟고 둑 위로.
    NailStep,
}

/// `site`는 말을 건 자리(`atlas::SITES` 번호) — 같은 사람이 자리마다 다른 일을 한다(모모: 언덕 · 물가).
pub fn meet(who: Folk, site: Option<usize>, l: &Lore) -> Meet {
    if who == Folk::Nail {
        return if site == Some(WATER) && l.walker() == Character::Kongi {
            Meet::NailStep
        } else {
            Meet::NailStand
        };
    }
    if site == Some(HEAD)
        && water_home_due(l)
        && matches!(who, Folk::Kongi | Folk::Bori | Folk::Rami)
    {
        return Meet::WaterHome;
    }
    if site == Some(HEAD)
        && canopy_home_due(l)
        && matches!(who, Folk::Susu | Folk::Doto | Folk::Rami)
    {
        return Meet::CanopyHome;
    }
    if site == Some(HEAD) && garden_home_due(l) && matches!(who, Folk::Doto | Folk::Rami) {
        return Meet::GardenHome;
    }
    if site == Some(HEAD) && beyond_home_due(l) && matches!(who, Folk::Bori | Folk::Rami) {
        return Meet::BeyondHome;
    }
    if matches!(who, Folk::Miru | Folk::Daru) && gate_kept(l) {
        return Meet::GateChat(who);
    }
    if who == Folk::OtterKid {
        return Meet::OtterKid;
    }
    if site == Some(GARDEN) {
        match who {
            Folk::Doto | Folk::Tori if l.stage("handover") == Stage::Doing => {
                return Meet::Handover
            }
            Folk::Tori if l.stage("handover") == Stage::Done && matches!(l.lost(), 0 | 2) => {
                return Meet::ToriSeed
            }
            Folk::Tori => return Meet::ToriChat,
            Folk::Doto => return Meet::DotoChat,
            Folk::Rami => return Meet::RamiGarden,
            _ => {}
        }
    }
    if site == Some(BEYOND) {
        return if who == Folk::Momo {
            Meet::MomoPass
        } else {
            Meet::Gathered(who)
        };
    }
    if site == Some(WATER) {
        match who {
            Folk::Miru if l.stage("dry") == Stage::NotYet => return Meet::MiruFirst,
            Folk::Miru => return Meet::MiruChat,
            Folk::Momo => return Meet::MomoWait,
            Folk::Kongi if l.stage("weir") == Stage::NotYet => return Meet::KongiCome,
            _ => {}
        }
    }
    if who == Folk::Daru {
        return Meet::DaruChat;
    }
    if who == Folk::Hami {
        return Meet::HamiChat;
    }
    if matches!(who, Folk::Mari | Folk::Mori) {
        return Meet::MagpieChat;
    }
    if who == Folk::Doto {
        return if l.stage("knots") == Stage::NotYet {
            Meet::DotoFirst
        } else {
            Meet::DotoChat
        };
    }
    match who {
        // 윗마을 아이의 부탁(0454): 다툼 뒤 아직 아무것도 안 보여 줬으면 — 보여 준 것은 물음의 답으로 적는다(`App::answered`).
        Folk::Upper(UPPER_KID) if crate::errands::kid_asks(l) => return Meet::KidGift,
        Folk::Upper(k) => return Meet::UpperChat(k),
        Folk::Susu
            if site == Some(CANOPY)
                && l.stage("magpie") == Stage::Done
                && l.stage("lift") == Stage::NotYet =>
        {
            return Meet::LiftBuild
        }
        Folk::Susu => return Meet::SusuChat,
        Folk::Momo if site == Some(CANOPY) => return Meet::MomoCanopy,
        _ => {}
    }
    let back = l.stage("mark") == Stage::Done;
    match who {
        Folk::Nail => Meet::NailStand,
        Folk::Miru => Meet::MiruChat,
        Folk::Daru => Meet::DaruChat,
        Folk::Hami => Meet::HamiChat,
        Folk::Upper(k) => Meet::UpperChat(k),
        Folk::Susu => Meet::SusuChat,
        Folk::Doto => Meet::DotoChat,
        Folk::Mari | Folk::Mori => Meet::MagpieChat,
        Folk::Kongi => Meet::KongiStep,
        Folk::Bori => Meet::Home,
        Folk::Dudu => Meet::DuduChat,
        Folk::Tori => Meet::ToriChat,
        Folk::OtterKid => Meet::OtterKid,
        Folk::Rami if back && l.home() && l.paths == 0 => Meet::RamiPaths,
        Folk::Rami if back && l.home() => Meet::RamiBoard,
        Folk::Rami | Folk::Momo if back => Meet::Home,
        Folk::Rami if l.stage("tracks") == Stage::NotYet => Meet::RamiFirst,
        Folk::Rami => Meet::RamiChat,
        Folk::Momo if l.stage("tracks") < Stage::Done => Meet::MomoFirst,
        Folk::Momo => Meet::MomoHerd,
    }
}

/// 만남이 기록에 남기는 것: 라미와 처음이면 `tracks`를 "하는 중"으로, 들판의 모모를 만나면 `tracks`를 끝내고,
/// 둥지 어귀의 모모를 만나면 `herd`를 "하는 중"으로. 기록이 바뀌었으면 true.
pub fn record_meet(p: &mut Profile, m: Meet) -> bool {
    let (id, start) = match m {
        Meet::RamiFirst => ("tracks", true),
        Meet::RamiChat
        | Meet::RamiBoard
        | Meet::DuduChat
        | Meet::MiruChat
        | Meet::MomoWait
        | Meet::DaruChat
        | Meet::GateChat(_)
        | Meet::HamiChat
        | Meet::UpperChat(_)
        | Meet::KidGift
        | Meet::MomoCanopy
        | Meet::SusuChat
        | Meet::DotoChat
        | Meet::MagpieChat
        | Meet::NailStand
        | Meet::NailStep
        | Meet::ToriChat
        | Meet::RamiGarden
        | Meet::MomoPass
        | Meet::Gathered(_)
        | Meet::KongiStep => return false,
        Meet::Handover => ("handover", false),
        Meet::DotoFirst => ("knots", true),
        Meet::LiftBuild => ("lift", true),
        Meet::WaterHome => return p.set(WATER_HOME_KEY),
        Meet::CanopyHome => return p.set(CANOPY_HOME_KEY),
        Meet::GardenHome => return p.set(GARDEN_HOME_KEY),
        Meet::BeyondHome => return p.set(BEYOND_HOME_KEY),
        Meet::MiruFirst => ("dry", true),
        Meet::KongiCome => ("weir", true),
        Meet::Home => return p.set(HOME_KEY),
        Meet::RamiPaths => return crate::errands::ask_paths(p),
        Meet::OtterKid => {
            return match crate::errands::shell_stage(p) {
                0 => p.set(crate::errands::SHELL_ASK),
                2 => p.set(crate::errands::SHELL_BACK),
                _ => false,
            }
        }
        Meet::ToriSeed => {
            return match crate::errands::lost_stage(p) {
                0 => p.set(crate::errands::LOST_ASK),
                2 => p.set(crate::errands::LOST_LEFT),
                _ => false,
            }
        }
        Meet::MomoFirst => ("tracks", false),
        Meet::MomoHerd => ("herd", true),
    };
    let Some(v) = ventures::get(id) else {
        return false;
    };
    if start {
        ventures::start(p, v)
    } else {
        ventures::finish(p, v)
    }
}

/// 이 자리(`atlas::SITES` 번호)의 지도에 선 사람들: (누구, 글자).
pub fn stands_at(site: usize, l: &Lore) -> impl Iterator<Item = (Folk, char)> + '_ {
    STANDS
        .iter()
        .filter(move |s| s.site == site && (s.here)(l))
        // 다른 이로 걷는 길머리에는 판자 곁의 라미만(0475): 돌아온 길머리의 장면들은 Naïl의 것이다.
        .filter(move |s| nail_walks(l) || site != HEAD || (s.who == Folk::Rami && l.home()))
        // 걷는 이가 맡던 자리는 Naïl이 메운다(0330 4).
        .map(move |s| {
            let who = if walks_as(s.who) == Some(l.walker()) {
                Folk::Nail
            } else {
                s.who
            };
            (who, s.mark)
        })
}

/// 들판의 사람 가운데 플레이어로도 걷는 이.
fn walks_as(who: Folk) -> Option<Character> {
    match who {
        Folk::Momo => Some(Character::Momo),
        Folk::Doto => Some(Character::Doto),
        Folk::Kongi => Some(Character::Kongi),
        _ => None,
    }
}

/// Naïl로 걷고 있나(이야기의 장면은 Naïl의 것, 0330).
fn nail_walks(l: &Lore) -> bool {
    l.walker() == Character::Mole
}

/// 이 자리의 아직 안 읽은 것: (`READS` 번호, 글자).
pub fn unread_at(site: usize, l: &Lore) -> impl Iterator<Item = (usize, char)> + '_ {
    READS
        .iter()
        .enumerate()
        .filter(move |(i, r)| r.site == site && !l.found(*i) && (r.open)(l))
        .map(|(i, r)| (i, r.mark))
}

/// 지역 지도(`wild::REGIONS` 번호)의 자리.
pub fn site_of(region: Option<usize>) -> Option<usize> {
    // 길머리(`HEAD`)처럼 사건이 없는 자리도 — 사람이 설 수 있다(H-8, 0351).
    region.and_then(atlas::site_of_region)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 바람 너머(B-1, 0432): `offmap`이 시작되면 모모가 고개 밑(`MOMO_PASS_MARK`)에 — 말을 걸면 기다리는 한마디(기록은 그대로).
    #[test]
    fn momo_waits_below_the_pass_from_offmap() {
        let mut p = Profile::default();
        let at = |p: &Profile| {
            let l = Lore::of(p);
            STANDS.iter().any(|s| {
                s.site == BEYOND && s.who == Folk::Momo && s.mark == MOMO_PASS_MARK && (s.here)(&l)
            })
        };
        assert!(!at(&p));
        ventures::start(&mut p, ventures::get("offmap").unwrap());
        assert!(at(&p));
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::Momo, Some(BEYOND), &l), Meet::MomoPass);
        assert!(!record_meet(&mut p, Meet::MomoPass));
    }

    /// 건네받은 자리(0424): 토리가 물러나 `handover`가 시작되면 도토가 참나무 곁(`A`)에 — 도토·토리 누구에게 말을 걸어도
    /// G-5(`handover` 끝). 그 뒤 라미가 참나무 동쪽(`C`)에 서고, 도토리가 묻히고, 토리·라미·도토는 한마디.
    #[test]
    fn the_otter_kid_asks_after_the_gate_and_gives_a_shell_back() {
        let mut p = Profile::default();
        let kid = |p: &Profile| {
            stands_at(WATER, &Lore::of(p)).any(|s| s == (Folk::OtterKid, OTTER_KID_MARK))
        };
        assert!(!kid(&p), "물문 전엔 없다");
        for id in ["dry", "jam", "ferry", "weir", "beaver"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        assert!(kid(&p), "물문이 열린 뒤 집 앞에");
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::OtterKid, Some(WATER), &l), Meet::OtterKid);
        assert!(record_meet(&mut p, Meet::OtterKid));
        assert_eq!(Lore::of(&p).shell(), 1);
        assert!(!record_meet(&mut p, Meet::OtterKid), "줍기 전엔 그대로");
        p.set(crate::errands::SHELL_FOUND);
        assert!(record_meet(&mut p, Meet::OtterKid));
        assert_eq!(Lore::of(&p).shell(), 3);
        assert!(!record_meet(&mut p, Meet::OtterKid), "돌려준 뒤엔 한마디만");
        // 선반 앞의 조개: 선반이 선 뒤(`pillar` 끝)에, 물가 숲 줄로.
        assert!(
            smalls_on_shelf(HEAD, &Lore::of(&p)).is_empty(),
            "선반 전엔 없다"
        );
        let v = ventures::get("pillar").unwrap();
        ventures::start(&mut p, v);
        ventures::finish(&mut p, v);
        assert_eq!(smalls_on_shelf(HEAD, &Lore::of(&p)), vec![Small::Shell]);
        // 숨은 못(생태 조사, 0449)도 찾았으면 표에서 앞의 것(조개) 하나만 — 조개 없이 숨은 못만이면 비늘.
        p.set(crate::errands::FISH_FOUND);
        assert_eq!(smalls_on_shelf(HEAD, &Lore::of(&p)), vec![Small::Shell]);
        let mut q = p.clone();
        q.unset(crate::errands::SHELL_BACK);
        assert_eq!(smalls_on_shelf(HEAD, &Lore::of(&q)), vec![Small::Scale]);
    }

    #[test]
    fn the_handover_follows_the_jay_and_ends_on_a_word() {
        let mut p = Profile::default();
        for id in ["trail", "yards", "jay"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        let folk = |p: &Profile| stands_at(GARDEN, &Lore::of(p)).collect::<Vec<_>>();
        assert!(folk(&p).is_empty(), "시작 전엔 아무도");
        ventures::start(&mut p, ventures::get("handover").unwrap());
        assert_eq!(folk(&p), vec![(Folk::Doto, 'A')]);
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::Doto, Some(GARDEN), &l), Meet::Handover);
        assert_eq!(meet(Folk::Tori, Some(GARDEN), &l), Meet::Handover);
        assert!(!acorn_buried(&l));
        assert!(record_meet(&mut p, Meet::Handover));
        assert!(ventures::done(&p, "handover"));
        assert!(!record_meet(&mut p, Meet::Handover), "한 번");
        let l = Lore::of(&p);
        assert!(acorn_buried(&l));
        assert_eq!(folk(&p), vec![(Folk::Doto, 'A'), (Folk::Rami, 'C')]);
        assert_eq!(meet(Folk::Rami, Some(GARDEN), &l), Meet::RamiGarden);
        assert_eq!(meet(Folk::Doto, Some(GARDEN), &l), Meet::DotoChat);
        assert!(!record_meet(&mut p, Meet::ToriChat));
        // 어치의 씨앗(0427): 풀린 뒤 토리의 첫 말은 부탁, 찾는 동안은 한마디, 싹을 찾았으면 알린다 → 그 뒤엔 한마디.
        assert_eq!(meet(Folk::Tori, Some(GARDEN), &l), Meet::ToriSeed);
        assert!(record_meet(&mut p, Meet::ToriSeed));
        assert_eq!(Lore::of(&p).lost(), 1);
        assert_eq!(
            meet(Folk::Tori, Some(GARDEN), &Lore::of(&p)),
            Meet::ToriChat
        );
        assert!(!record_meet(&mut p, Meet::ToriSeed), "찾기 전엔 그대로");
        p.set(crate::errands::LOST_FOUND);
        assert_eq!(
            meet(Folk::Tori, Some(GARDEN), &Lore::of(&p)),
            Meet::ToriSeed
        );
        assert!(record_meet(&mut p, Meet::ToriSeed));
        assert_eq!(Lore::of(&p).lost(), 3);
        assert_eq!(
            meet(Folk::Tori, Some(GARDEN), &Lore::of(&p)),
            Meet::ToriChat
        );
    }

    #[test]
    fn ids_are_unique_and_marks_sit_on_their_maps() {
        for (i, r) in READS.iter().enumerate() {
            assert!(READS[..i].iter().all(|q| q.id != r.id), "{} 두 번", r.id);
        }
        // 읽을 것·사람의 글자는 그 자리의 지도들 가운데 꼭 한 칸, 땅(벽이 아닌 칸)에 있다 — 한 자리의 지도가 여럿이면
        // (물가 숲 아랫마을·둑 밑·나루) 셋이 글자를 나눠 쓴다. 개발 지도(자리 밖)는 세지 않는다.
        let marks: Vec<(usize, char)> = READS
            .iter()
            .map(|r| (r.site, r.mark))
            .chain(STANDS.iter().map(|s| (s.site, s.mark)))
            .collect();
        for (site, mark) in marks {
            let maps: Vec<usize> = (0..crate::wild::REGIONS.len())
                .filter(|&r| site_of(Some(r)) == Some(site))
                .collect();
            assert!(!maps.is_empty(), "{mark}의 자리에 지도가 있다");
            let n: usize = maps
                .iter()
                .map(|&r| {
                    let p = crate::map::parse(crate::wild::REGIONS[r].rows);
                    p.marks.iter().filter(|(c, _)| *c == mark).count()
                })
                .sum();
            assert_eq!(n, 1, "자리 {site}의 {mark}");
        }
    }

    /// 걸린 가지(M5-2): 마른 개울을 다 읽어야 가지 더미가 읽을 것이 되고(다루도 그때부터 둑 위에), `jam`이 끝날 때까지
    /// 열려 있다(하는 중에도 — 꺼졌다 켜도 다시 읽는다). 끝나면 미루·모모는 아랫마을에서 나루로 옮긴다.
    #[test]
    fn the_jam_opens_after_the_dry_creek_and_folk_move_to_the_ferry() {
        let mut p = Profile::default();
        for id in ["tracks", "herd", "stork", "mark"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        let unread = |p: &Profile| unread_at(WATER, &Lore::of(p)).any(|(i, _)| i == JAM);
        let folk = |p: &Profile| stands_at(WATER, &Lore::of(p)).collect::<Vec<_>>();
        let dry = ventures::get("dry").unwrap();
        ventures::start(&mut p, dry);
        assert!(!unread(&p), "마른 개울이 먼저");
        assert!(folk(&p).iter().all(|(f, _)| *f != Folk::Daru));
        ventures::finish(&mut p, dry);
        assert!(unread(&p));
        assert!(folk(&p).contains(&(Folk::Daru, 'L')));
        assert_eq!(meet(Folk::Daru, Some(WATER), &Lore::of(&p)), Meet::DaruChat);
        let jam = ventures::get("jam").unwrap();
        ventures::start(&mut p, jam);
        assert!(unread(&p), "하는 중에도 다시 읽는다");
        assert!(folk(&p).contains(&(Folk::Miru, 'W')));
        assert_eq!(
            ventures::finish_on(&mut p, WATER, ventures::Fact::Washed).map(|v| v.id),
            Some("jam")
        );
        assert!(!unread(&p));
        let f = folk(&p);
        assert!(f.contains(&(Folk::Miru, 'N')) && f.contains(&(Folk::Momo, 'Q')));
        assert!(!f.contains(&(Folk::Miru, 'W')) && !f.contains(&(Folk::Momo, 'O')));
    }

    /// 둑 오르기(0371): 나루의 일(`ferry`)이 끝나면 콩이가 나루(`K`)에 와 있고, 말을 걸면 `weir`가 시작된다 —
    /// 그 뒤로 콩이는 둑 허리 동쪽 끝(`g`)에서 몸을 말고 디딤돌이 된다(말 걸 때마다 오르기, 기록은 안 바뀐다).
    #[test]
    fn kongi_comes_after_the_ferry_and_waits_as_a_step() {
        let mut p = Profile::default();
        for id in ["dry", "jam", "ferry"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
        }
        let kongi = |p: &Profile| -> Vec<char> {
            stands_at(WATER, &Lore::of(p))
                .filter(|(f, _)| *f == Folk::Kongi)
                .map(|(_, c)| c)
                .collect()
        };
        assert!(kongi(&p).is_empty(), "나루의 밤 동안엔 없다");
        ventures::finish(&mut p, ventures::get("ferry").unwrap());
        assert_eq!(kongi(&p), vec!['K']);
        let m = meet(Folk::Kongi, Some(WATER), &Lore::of(&p));
        assert_eq!(m, Meet::KongiCome);
        assert!(record_meet(&mut p, m));
        assert_eq!(Lore::of(&p).stage("weir"), ventures::Stage::Doing);
        assert_eq!(kongi(&p), vec![KONGI_STEP]);
        let m = meet(Folk::Kongi, Some(WATER), &Lore::of(&p));
        assert_eq!(m, Meet::KongiStep);
        assert!(!record_meet(&mut p, m), "디딤돌은 기록을 바꾸지 않는다");
        assert_eq!(
            ventures::finish_on(&mut p, WATER, ventures::Fact::Climbed).map(|v| v.id),
            Some("weir")
        );
        assert_eq!(kongi(&p), vec![KONGI_STEP], "다 오른 뒤에도 디딤돌");
    }

    /// 나루의 밤(0364): 둑 밑의 일(`jam`) 뒤 나루에서 쉬면 `ferry`가 시작되고 물가 숲 세 장이 밤이 된다. 짐 지키기는 첫 토막에만
    /// 열리고, 첫 토막을 넘기면 짐은 떠났다(다시 들어와도 없다). 언덕엔 밤이 없다.
    #[test]
    fn the_ferry_night_follows_the_record() {
        let mut p = Profile::default();
        for id in ["dry", "jam"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
        }
        let l = |p: &Profile| Lore::of(p);
        let (ferry, drift) = (Some(wild::FERRY), Some(wild::DRIFT));
        assert!(!record_ferry_night(&mut p), "둑 밑의 일이 먼저");
        ventures::finish(&mut p, ventures::get("jam").unwrap());
        assert!(!night_at(Some(WATER), &l(&p)) && !guard_open(ferry, &l(&p)));
        assert!(!record_ferry_part(&mut p, 1), "밤 전엔 토막도 없다");
        assert_eq!(boat_trip(ferry, &l(&p)), None, "배는 그림만");
        assert!(record_ferry_night(&mut p));
        assert!(!record_ferry_night(&mut p), "한 번");
        assert!(night_at(Some(WATER), &l(&p)) && !night_at(Some(HILL), &l(&p)));
        assert!(guard_open(ferry, &l(&p)) && !guard_gone(ferry, &l(&p)));
        assert!(!guard_open(drift, &l(&p)), "배의 짐은 둘째 토막");
        assert_eq!(boat_trip(ferry, &l(&p)), None, "밧줄이 풀리기 전");
        assert!(record_ferry_part(&mut p, 1));
        assert!(!record_ferry_part(&mut p, 1), "한 번");
        assert_eq!(l(&p).ferry_part(), 1);
        assert!(!guard_open(ferry, &l(&p)) && guard_gone(ferry, &l(&p)));
        // 둘째 토막(0365): 나루의 배에 오르면 떠내려가는 배 — 거기서는 짐을 지킨다, 내릴 곳은 아직 없다.
        assert_eq!(boat_trip(ferry, &l(&p)), Some((wild::DRIFT, 'P')));
        assert!(
            !boat_on_isle(ferry, &l(&p)),
            "오를 배는 선착에 보인다(0498)"
        );
        assert!(guard_open(drift, &l(&p)) && !guard_gone(drift, &l(&p)));
        assert_eq!(boat_trip(drift, &l(&p)), None);
        assert!(night_at(Some(WATER), &l(&p)), "날이 새기 전까지 밤");
        assert!(record_ferry_part(&mut p, 2));
        assert!(!guard_open(drift, &l(&p)) && guard_gone(drift, &l(&p)));
        assert_eq!(
            boat_trip(drift, &l(&p)),
            Some((wild::FERRY, '3')),
            "섬에 내린다"
        );
        // 셋째 토막(0366): 섬의 구멍이 열린다 — 기슭에 있으면 선착에서 섬으로(갇히지 않게).
        assert!(seeps_open(ferry, &l(&p)) && !seeps_open(drift, &l(&p)));
        assert_eq!(boat_trip(ferry, &l(&p)), Some((wild::FERRY, '3')));
        assert!(boat_on_isle(ferry, &l(&p)) && !boat_on_isle(drift, &l(&p)));
        assert!(record_ferry_part(&mut p, 3));
        assert!(boat_on_isle(ferry, &l(&p)), "날이 샐 때까지 섬에");
        assert!(seeps_open(ferry, &l(&p)), "구멍을 본 뒤에도");
        assert_eq!(
            ventures::finish_on(&mut p, WATER, ventures::Fact::Dawn).map(|v| v.id),
            Some("ferry")
        );
        assert!(!night_at(Some(WATER), &l(&p)) && guard_gone(ferry, &l(&p)));
        assert!(guard_gone(drift, &l(&p)));
        assert!(!seeps_open(ferry, &l(&p)), "날이 새면 닫힌다");
        assert_eq!(boat_trip(ferry, &l(&p)), None);
        assert!(!boat_on_isle(ferry, &l(&p)), "날이 새면 선착으로");
    }

    /// 언덕의 주인(0349): 둥지 어귀의 일 전엔 없고, 그 뒤 기다림 → 앞에 서면(`record_keeper_near`) 싸움 → 끝나면 풀림.
    /// 라미는 황새 일이 시작되면 어귀에서 마루 서쪽 끝으로 옮긴다. 사건이 없는 지도는 늘 싸움.
    #[test]
    fn the_hill_keeper_follows_the_record() {
        let mut p = Profile::default();
        let at = |p: &Profile| keeper_at(Some(HILL), &Lore::of(p));
        let rami = |p: &Profile| {
            stands_at(HILL, &Lore::of(p))
                .filter(|s| s.0 == Folk::Rami)
                .map(|s| s.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(at(&p), Keeper::Away);
        assert!(
            !record_keeper_near(&mut p, Some(HILL)),
            "둥지 어귀의 일이 먼저"
        );
        assert_eq!(rami(&p), vec!['L']);
        for id in ["tracks", "herd"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        assert_eq!(at(&p), Keeper::Waiting);
        assert!(record_keeper_near(&mut p, Some(HILL)));
        assert_eq!(at(&p), Keeper::Fighting);
        assert_eq!(rami(&p), vec!['J']);
        assert!(companion_at(HILL, &Lore::of(&p)).is_some());
        assert!(ventures::finish(&mut p, ventures::get("stork").unwrap()));
        assert_eq!(at(&p), Keeper::Calm);
        assert_eq!(rami(&p), vec!['J']);
        assert!(companion_at(HILL, &Lore::of(&p)).is_none());
        assert_eq!(keeper_at(None, &Lore::default()), Keeper::Fighting);
    }

    /// 바람 아래의 표지(0351): 황새 일이 끝나야 읽을 것이 되고, 표지 사건이 끝나면 라미는 마루를 떠나 길머리로 —
    /// 보리·모모와 함께 맞는다(누구에게 말을 걸어도 귀환). 귀환을 본 뒤엔 라미만 판자 곁에 남는다.
    #[test]
    fn the_mark_opens_after_the_stork_and_the_expedition_comes_home() {
        let mut p = Profile::default();
        for id in ["tracks", "herd", "stork"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            if id == "stork" {
                assert!(
                    unread_at(HILL, &Lore::of(&p)).all(|(i, _)| i != MARK),
                    "황새와 싸우는 동안엔 그냥 돌"
                );
            }
            ventures::finish(&mut p, v);
        }
        for i in 0..MARK {
            p.set(&find_key(READS[i].id));
        }
        assert_eq!(
            unread_at(HILL, &Lore::of(&p)).collect::<Vec<_>>(),
            vec![(MARK, 'N')]
        );
        let at = |p: &Profile, site| stands_at(site, &Lore::of(p)).collect::<Vec<_>>();
        assert!(at(&p, HEAD).is_empty(), "표지 전엔 길머리에 아무도");
        let mark = ventures::get("mark").unwrap();
        ventures::start(&mut p, mark);
        ventures::finish(&mut p, mark);
        assert!(
            at(&p, HILL).iter().all(|s| s.0 != Folk::Rami),
            "라미는 마루를 떠났다"
        );
        assert_eq!(
            at(&p, HEAD),
            vec![(Folk::Bori, 'A'), (Folk::Momo, 'C'), (Folk::Rami, 'Z')]
        );
        let l = Lore::of(&p);
        for who in [Folk::Bori, Folk::Momo, Folk::Rami] {
            assert_eq!(meet(who, None, &l), Meet::Home, "{who:?}");
        }
        assert!(!board_at(HEAD, &l));
        assert!(record_meet(&mut p, Meet::Home));
        assert!(!record_meet(&mut p, Meet::Home), "한 번");
        let l = Lore::of(&p);
        assert_eq!(at(&p, HEAD), vec![(Folk::Rami, 'Z')]);
        assert_eq!(
            meet(Folk::Rami, None, &l),
            Meet::RamiPaths,
            "귀환 뒤 처음엔 샛길 부탁"
        );
        assert!(record_meet(&mut p, Meet::RamiPaths));
        let l = Lore::of(&p);
        assert_eq!(
            (meet(Folk::Rami, None, &l), l.paths()),
            (Meet::RamiBoard, 1)
        );
        assert!(board_at(HEAD, &l) && !board_at(HILL, &l));
    }

    /// 언덕의 `tracks`: 라미와 처음 → 하는 중, 발자국을 읽으면 모모가 서고, 모모를 만나면 끝(모모는 자리를 뜬다).
    #[test]
    fn tracks_runs_through_rami_the_reads_and_momo() {
        let mut p = Profile::default();
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::Rami, None, &l), Meet::RamiFirst);
        let here = |p: &Profile| {
            stands_at(HILL, &Lore::of(p))
                .map(|s| s.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(here(&p), vec![Folk::Rami]);
        assert!(record_meet(&mut p, Meet::RamiFirst));
        assert_eq!(ventures::stage(&p, "tracks"), Stage::Doing);
        assert!(!record_meet(&mut p, Meet::RamiFirst), "한 번");
        assert_eq!(meet(Folk::Rami, None, &Lore::of(&p)), Meet::RamiChat);
        assert_eq!(unread_at(HILL, &Lore::of(&p)).count(), 4);
        p.set(&find_key(READS[CIRCLING].id));
        assert_eq!(unread_at(HILL, &Lore::of(&p)).count(), 3);
        assert_eq!(here(&p), vec![Folk::Rami, Folk::Momo]);
        let m = meet(Folk::Momo, None, &Lore::of(&p));
        assert!(record_meet(&mut p, m));
        assert!(ventures::done(&p, "tracks"));
        // 둥지 어귀의 모모(H-4): 말을 걸면 `herd`가 시작되고, 자리를 떠나 동행이 된다. 지키기는 그때부터 열린다.
        assert_eq!(here(&p), vec![Folk::Rami, Folk::Momo]);
        assert!(!guard_open(Some(wild::HILL_FULL), &Lore::of(&p)));
        assert_eq!(companion_at(HILL, &Lore::of(&p)), None);
        let m = meet(Folk::Momo, None, &Lore::of(&p));
        assert_eq!(m, Meet::MomoHerd);
        assert!(record_meet(&mut p, m));
        assert_eq!(ventures::stage(&p, "herd"), Stage::Doing);
        assert_eq!(here(&p), vec![Folk::Rami]);
        assert!(guard_open(Some(wild::HILL_FULL), &Lore::of(&p)));
        assert!(guard_open(None, &Lore::default()), "사건 없는 개발 지도");
        assert_eq!(
            companion_at(HILL, &Lore::of(&p)),
            Some(crate::world::Who::Momo)
        );
        // 지키기가 끝나도 황새 일이 끝날 때까지 함께 걷는다.
        assert!(ventures::finish(&mut p, ventures::get("herd").unwrap()));
        assert!(companion_at(HILL, &Lore::of(&p)).is_some());
        assert!(ventures::finish(&mut p, ventures::get("stork").unwrap()));
        assert_eq!(companion_at(HILL, &Lore::of(&p)), None);
    }

    /// 물가 숲 W-1·W-2(M5): 미루와 처음 말하면 `dry`가 시작되고 읽을 것 셋이 열린다.
    /// 모모는 언덕과 달리 물가에선 기다리기만 한다 — 같은 사람, 자리마다 다른 일.
    #[test]
    fn dry_opens_with_miru_and_momo_waits() {
        let mut p = Profile::default();
        for v in VENTURES.iter().take_while(|v| v.id != "dry") {
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        let l = Lore::of(&p);
        assert_eq!(ventures::current(&p).map(|v| v.id), Some("dry"));
        assert_eq!(
            unread_at(WATER, &l).count(),
            0,
            "미루를 만나기 전엔 닫혀 있다"
        );
        let folk: Vec<_> = stands_at(WATER, &l).map(|(f, _)| f).collect();
        assert_eq!(folk, vec![Folk::Miru, Folk::Momo]);
        assert_eq!(meet(Folk::Momo, Some(WATER), &l), Meet::MomoWait);
        assert!(!record_meet(&mut p, Meet::MomoWait));
        let m = meet(Folk::Miru, Some(WATER), &l);
        assert_eq!(m, Meet::MiruFirst);
        assert!(record_meet(&mut p, m));
        assert_eq!(ventures::stage(&p, "dry"), Stage::Doing);
        let l = Lore::of(&p);
        assert_eq!(meet(Folk::Miru, Some(WATER), &l), Meet::MiruChat);
        let open: Vec<usize> = unread_at(WATER, &l).map(|(i, _)| i).collect();
        assert_eq!(open, DRY.to_vec());
    }

    /// 줄다리(0440): `bridge`는 `warden` 뒤 — 할배가 풀리면 라미가 야영(`L`)을 떠나 다리 곁(`8`)에 선다. 토막은 하는 중에만 적힌다.
    #[test]
    fn the_bridge_follows_the_warden_and_rami_moves_to_it() {
        let mut p = Profile::default();
        for id in ["stone", "offmap", "caught", "gather"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        let rami = |p: &Profile| {
            stands_at(BEYOND, &Lore::of(p))
                .filter(|s| s.0 == Folk::Rami)
                .map(|s| s.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(rami(&p), vec!['L']);
        let bridge = ventures::get("bridge").unwrap();
        assert_eq!(bridge.after, Some("warden"));
        assert!(!record_bridge_part(&mut p, 1), "시작 전엔 안 적힌다");
        let warden = ventures::get("warden").unwrap();
        ventures::start(&mut p, warden);
        ventures::finish(&mut p, warden);
        assert_eq!(rami(&p), vec![BRIDGE_RAMI_MARK], "다리 곁으로");
        assert!(ventures::start(&mut p, bridge));
        assert_eq!(Lore::of(&p).bridge_part(), 0);
        assert!(record_bridge_part(&mut p, 1));
        assert!(!record_bridge_part(&mut p, 1), "한 번");
        assert_eq!(Lore::of(&p).bridge_part(), 1);
    }

    /// 선반의 작은 것(E-2c, 0447): 선반이 선 뒤에만, 지역마다 끝낸 고르는 일 가운데 표에서 앞의 것 하나 — 언덕 다음 정원 차례.
    #[test]
    fn the_shelf_gets_one_small_thing_per_region_errand() {
        let mut p = Profile::default();
        p.add(crate::errands::CAVE_KEY, 1);
        p.set(crate::errands::BEE_KEY);
        assert!(smalls_on_shelf(HEAD, &Lore::of(&p)).is_empty(), "선반 전");
        let pillar = ventures::get("pillar").unwrap();
        ventures::start(&mut p, pillar);
        ventures::finish(&mut p, pillar);
        assert_eq!(
            smalls_on_shelf(HEAD, &Lore::of(&p)),
            vec![Small::Petal],
            "꽃잎이 뿌리 조각보다 앞"
        );
        assert!(
            smalls_on_shelf(BEYOND, &Lore::of(&p)).is_empty(),
            "선반은 길머리에만"
        );
        p.set(&crate::atlas::path_key(crate::errands::DRAIN_PATH));
        assert_eq!(
            smalls_on_shelf(HEAD, &Lore::of(&p)),
            vec![Small::Petal, Small::Pebble]
        );
        p.set(crate::errands::LOST_LEFT);
        assert_eq!(
            smalls_on_shelf(HEAD, &Lore::of(&p)),
            vec![Small::Petal, Small::Sprout],
            "정원도 하나만"
        );
    }

    /// 맺음(E-1, 0441): 줄다리를 건너면 `home`이 시작되고, 길머리에 보리가 나와 선반엔 매듭 끈 — 보리·라미 누구든 E-1,
    /// 본 뒤엔 보리가 들어간다. 앞의 돌아온 길머리(G-7)를 안 봤어도 열린다(라미에겐 G-7이 먼저).
    #[test]
    fn the_home_follows_the_bridge_and_bori_waits_at_the_trailhead() {
        let mut p = Profile::default();
        for id in [
            "mark", "pillar", "lift", "stone", "offmap", "caught", "gather", "warden",
        ] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        for k in [HOME_KEY, WATER_HOME_KEY, CANOPY_HOME_KEY] {
            p.set(k);
        }
        let bori = |p: &Profile| stands_at(HEAD, &Lore::of(p)).any(|s| s == (Folk::Bori, 'A'));
        assert!(!cord_on_shelf(HEAD, &Lore::of(&p)), "다리 전엔 끈이 없다");
        let bridge = ventures::get("bridge").unwrap();
        ventures::start(&mut p, bridge);
        ventures::finish(&mut p, bridge);
        assert!(cord_on_shelf(HEAD, &Lore::of(&p)));
        assert!(!cord_on_shelf(BEYOND, &Lore::of(&p)), "선반은 길머리에만");
        assert!(!bori(&p), "맺음 전");
        let home = ventures::get("home").unwrap();
        assert_eq!(home.after, Some("bridge"));
        assert_eq!(home.site, HEAD);
        assert!(ventures::start(&mut p, home));
        let l = Lore::of(&p);
        assert!(beyond_home_due(&l));
        assert!(bori(&p));
        assert_eq!(
            meet(Folk::Rami, Some(HEAD), &l),
            Meet::GardenHome,
            "안 본 G-7이 먼저"
        );
        assert_eq!(meet(Folk::Bori, Some(HEAD), &l), Meet::BeyondHome);
        assert!(record_meet(&mut p, Meet::GardenHome));
        assert_eq!(
            meet(Folk::Rami, Some(HEAD), &Lore::of(&p)),
            Meet::BeyondHome
        );
        assert!(record_meet(&mut p, Meet::BeyondHome));
        let l = Lore::of(&p);
        assert!(l.beyond_home() && !beyond_home_due(&l));
        assert!(!bori(&p), "본 뒤 보리는 마을로");
        assert!(cord_on_shelf(HEAD, &l), "끈은 남는다");
    }
}
