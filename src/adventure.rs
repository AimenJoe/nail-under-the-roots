//! 모험 구조(docs/decisions/0019): 아레나 / 필드 / 던전 사이를 오가고, 카메라를 움직이고, 저장 지점에서 다시 선다.
//!
//! - 필드: 연속 스크롤. 카메라가 Naïl을 따라가고 지도 끝에서 멈춘다. 적은 자다가 가까이 오면 깬다.
//! - 던전: 굴 입구(D)에 닿으면 어두워졌다가 새로 생성한 던전 시작방으로. 카메라는 지금 방 안에만 있고, 문을 지나면
//!   옆 방으로 미끄러진다. 전투방은 안에 들어서면 문이 닫히고 다 잡으면 열린다. 출구(U)로 필드의 입구 앞에 돌아온다.
//! - 쓰러지고 목숨(지렁이)도 없으면: 앱이 확인을 받으면 마지막 저장 지점(필드)에서 체력 가득으로. 반딧불 30%를 잃는다.
//!   던전은 버린다(다음에 새로). 장신구·씨앗·무기·가방은 남는다.
//! - 아레나: 화면 하나짜리 시험장(웨이브·개발 시나리오). 카메라는 움직이지 않는다.
//!
//! 스테이지 고리(docs/decisions/0030~0032):
//!   필드(튜토리얼) → 남쪽 공터의 들쥐 대장 → 굴 입구 → 쉼터 1 → 길 지도에서 고른 굴 … → 그 길의 보스 → 쉼터 2 → …
//! - 공터: 튜토리얼이 끝나야 문이 열린다. 안으로 들어서면 문이 닫히고 대장이 깨어난다. 이기면 문이 열리고 입구가 산다.
//! - 쉼터: 들어오면 체력 가득, 저장 고리가 다시 설 곳(home)이 된다. 뿌리 길 곁에서 확인 → 길 지도(앱 화면).
//! - 길의 굴: 끝방을 마치면 출구(U). 출구를 밟으면 다음 갈래를 고르고(보스 굴이면 다음 쉼터로) 곧장 내려간다.
//!   쉼터는 맡겨 두고 굴만 바꾼다. 쓰러지면 쉼터로, 길은 새로 짠다(로그라이트).

use macroquad::prelude::*;

use crate::biome::Biome;
use crate::depth;
use crate::dungeon::{self, Bounty, Dungeon, Encounter, Goal, Params, RoomKind};
use crate::enemy::{Enemy, Kind};
use crate::field;
use crate::loot::{Loot, LootKind};
use crate::map::Cell;
use crate::room::{PropKind, Room};
use crate::route::{NodeKind, Route};
use crate::sfx;
use crate::tuning as t;
use crate::world::{clods, puff, ring, Gift, Npc, Spring, Who, World, DIRT};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Place {
    #[default]
    Arena,
    Field,
    Dungeon,
    /// 쉼터(camp.rs).
    Camp,
    /// 큰 나무 아래 마을(village.rs, docs/decisions/0045). 런과 런 사이.
    Village,
    /// 가장 깊은 곳(0162): 할매와 매듭 셋의 한 방. 콩이를 이기고 출구를 밟으면 온다.
    Deep,
    /// 2장의 들판(`docs/chapter-2/plan.md` M2 — 지금은 개발 메뉴 "2장 시험" 줄만): 큰 나무 그늘 밖, 손으로 짠 지도 한 장.
    /// 카메라는 지도 안에서 플레이어를 따른다.
    Wild,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transition {
    ExitDungeon,
    Respawn,
    /// 다음 쉼터로(필드의 굴 입구, 길의 보스를 이긴 뒤).
    EnterCamp,
    /// 길 지도에서 고른 굴로.
    EnterNode,
    /// 가장 깊은 곳으로(마지막 길의 보스 출구, 0162). 내려가는 전환.
    EnterDeep,
    /// 엔딩 뒤 가장 깊은 곳에서 마을로 올라온다(0204). 장소는 이미 마을이라 바꾸지 않고, 단면이 거꾸로 흐른다.
    Ascend,
    /// 2장: 걸어서 이웃한 곳으로(마을 뿌리 문 ↔ 길머리 ↔ 들판, `adv.way`). 땅 위끼리라 그냥 어두워졌다 밝아진다.
    Way,
    /// 2장: 들판의 굴 어귀에서 굴로(0355). 들판 바로 아래라 단면 없이 어두워졌다 밝아진다.
    EnterCave,
    /// 2장 수관 마을(0384): 층 사이 길목(`adv.way`)을 오르내린다 — 검정 대신 줄기 속 단면이 흐른다.
    /// 위로 `1`, 아래로 `-1`, 허공으로 떨어지기 `-2`(잎 사이로 빠르게).
    Climb(i8),
}

impl Transition {
    /// 더 깊이 내려가는 전환: 검정 대신 지층 단면이 흐르고(0156) 조금 더 길다.
    pub fn descends(self) -> bool {
        matches!(
            self,
            Transition::EnterCamp | Transition::EnterNode | Transition::EnterDeep
        )
    }

    /// 검정 대신 지층 단면을 보이는 전환: 내려가기와 올라오기(0204).
    pub fn strata(self) -> bool {
        self.descends() || self == Transition::Ascend
    }

    /// 어두워지는(=밝아지는) 반의 길이. 올라오기는 가장 깊은 곳에서 땅 위까지라 더 길다.
    pub fn half(self) -> f32 {
        if self == Transition::Ascend {
            t::ASCENT_HALF
        } else if matches!(self, Transition::Climb(_)) {
            t::CLIMB_HALF
        } else if self.descends() {
            t::DESCENT_HALF
        } else {
            t::FADE_HALF
        }
    }
}

/// 내려가는 전환의 지금 모습(렌더가 지층 단면을 그린다, 0156).
#[derive(Clone, Copy, Debug)]
pub struct Descent {
    /// 화면에 보일 깊이(m): 떠난 곳 → 닿을 곳.
    pub depth_m: f32,
    /// 단면이 월드를 덮는 정도(0..1). 처음·끝에서 월드와 섞인다.
    pub cover: f32,
    /// 올라오는 중(0204): 판 굴이 아래에 있고, Naïl은 머리가 위.
    pub up: bool,
    /// 이 내려가기에서 우리를 보고 윙크한다(0327 — 런의 첫 내려가기만, 그동안 깊이는 멈춘다 `Fade::hold`).
    pub wink: bool,
}

/// 필드 공터의 보스(들쥐 대장).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BossFight {
    /// 공터 문이 닫혀 있다(튜토리얼 중).
    #[default]
    Locked,
    /// 문이 열렸고 대장이 잔다.
    Waiting,
    Fight,
    Done,
}

/// 쉼터에 들어설 때 시드에 더하는 수(쉼터마다 다른 길 지도). 이어하기가 되돌릴 때도 쓴다.
const CAMP_SEED_STEP: u64 = 0x0051_A7E5;

/// 앱에 알릴 일(컷씬·화면). 앱이 비운다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvEvent {
    BossIntro,
    BossBeaten,
    /// 굴을 끝내고 구멍으로 내려간다(0323·0324): 앱이 반딧불을 맡기고 이어하기를 적은 뒤 길 지도를 연다 —
    /// 다음 칸이 하나뿐이어도 연다(남은 길을 보고 간다).
    RouteOpen,
    /// 쉼터에 처음 닿음(번호).
    CampArrive(u32),
    /// 쓰러져 쉼터·저장 지점에서 다시 섰다(0259): 앱이 이어하기를 다시 적는다(감긴 실뿌리까지).
    Woke,
    /// 마지막 길의 주인을 이기고 출구를 밟았다: 가장 깊은 곳(엔딩은 앱, 0042).
    Deepest,
    /// 셋째 길의 주인을 이기고 출구에서 버튼을 눌렀는데 물길 굴이 열렸다(0275): 앱이 "가장 깊은 곳 / 물길 굴"을 묻는다.
    AskSide,
    /// 길의 주인(`bosses.rs`: 모모 0046·도토 0052·콩이 0054·토끼풀 0165)이 끝 방에 있다 / 이겼다. 장면·기록은 앱.
    KeeperIntro(Kind),
    KeeperBeaten(Kind),
    /// 가장 깊은 곳(0162): 들어섰다(할매의 말) / 매듭 셋을 끊었다(엔딩) / 세 번 감겨 실에 잠겼다(쉼터로).
    DeepIntro,
    DeepDone,
    DeepSleep,
    /// 모모가 남긴 시든 꽃잎을 주웠다(0164): 기록에 남기고 도감 '???' 칸.
    PetalFound,
    /// 실의 기억 한 조각을 주웠다(0273 A, 1..=6): 앱이 기록에 남기고 그 조각의 장면을 튼다.
    MemoryFound(u8),
    /// 이웃의 부탁 물건을 주웠다(0273 B, `quests::ALL` 번호).
    QuestFound(u8),
    /// 굴에서 문이 열린 채 다른 방으로 넘어섰다(0265): 앱이 기록·이어하기를 적는다 — 지난 방에서 주운 것까지.
    RoomEntered,
    /// 싸움방을 비웠다(문이 열렸다, 0265): 앱이 기록·이어하기를 적는다(통계·처음 본 이웃·싸움 뒤 체력).
    RoomCleared,
    /// 2장 지역의 나가는 길을 밟았다(T1, 0332): 앱이 걷는 지도를 그 자리(`atlas::SITES` 번호)에서 연다.
    AtlasOpen(usize),
    /// 뿌리 문으로 들판에 나섰다(0474): 앱이 이 나들이를 이야기 런으로 센다(저장·이어하기·통계).
    OutingBegins,
    /// 2장 나들이에서 마을로 돌아왔다(0333): 반딧불·씨앗을 마을에, 텃밭이 자라고, 이어하기를 지운다.
    OutingHome,
    /// 2장 사건을 끝내는 일이 일어났다(0334) — 앱이 `ventures::finish_on`으로 기록에.
    Venture(crate::ventures::Fact),
    /// 2장 야영 자리 곁에 닿았다(지역 지도 글자 순서의 몇째, 0333): 그 지역이 지도에 "감", 곧장 갈 자리로 적는다.
    CampReached(usize),
    /// 2장 지역의 전망 자리에 섰다(P5): 앱이 그 자리를 지도에 "봄"으로 적는다.
    Vantage(usize),
    /// 포포가 읽을 것을 다 만졌다(0342, `lore::READS` 번호): 앱이 기록(`c2.find.*`)에 남기고 포포의 말을 튼다.
    Read(usize),
    /// 지키기 한가운데의 한 순간(0347, H-4): 앱이 그 사건이 하는 중이면 짧은 말을 튼다.
    GuardBeat(GuardBeat),
    /// 조청 할배 싸움 한가운데의 한 순간(0437, B-5·B-6): 앱이 짧은 말을 튼다.
    WardenBeat(WardenBeat),
    /// 2장 주인 앞에 섰다(0349, H-5): 앱이 그 사건(`stork`)을 시작하고 장면을 튼다. 끝나면 주인이 깬다.
    KeeperNear,
    /// 고르는 일(0354): 라미의 표시 막대(`errands::PATH_MARK` 차례 번호)에 닿았다.
    PathSeen(usize),
    /// 고르는 일(0354): 꽃 둔덕의 호박벌을 이겼다 — 그 꽃이 꽃 그늘(쉼 자리)이 된다.
    BeeDown,
    /// 정원 숨은 싸움(0462): 돌담 굴 뜰의 사마귀를 이겼다 — 앱이 기록하고 장면 속에서 담돌을 민다(`Cue::WallGap`).
    MantisDown,
    /// 들판의 굴(0355)을 끝방까지 다 잡고 나왔다 — 앱이 그 굴이 있는 지역(번호)의 기록(`errands::cave_key`)을 센다.
    /// 지역을 실어 보낸다: 물구멍(0453)으로 나오면 지금 지역은 이미 물가 숲이다.
    CaveCleared(usize),
    /// 동행 수다 하나를 다 했다(0357) — 앱이 기록 `c2.banter.<id>`에.
    Banter(&'static str),
    /// 섬의 솟는 구멍이 열렸다(나루의 밤 셋째 토막, 0366): 앱이 처음이면 포포의 장면을 틀고 토막을 적는다.
    SeepOpen,
    /// 수관 마을 밑동에 닿았다(C-1, 0384 — 물가 숲을 풀었고 `fall`은 아직): 앱이 `fall`을 시작하고 하미의 장면을 튼다.
    CanopyArrive,
    /// 가지 층 광장에 닿았다(C-2, 0406 — `fall`은 끝, `quarrel`은 아직): 앱이 `quarrel`을 시작하고 다투는 마을 장면을 튼다.
    CanopyPlaza,
    /// 잊힌 정원의 돌담 어귀에 처음 섰다(G-1, 0417 — 수관을 다 풀었고 `trail`은 아직): 앱이 `trail`을 시작하고 장면을 튼다.
    GardenArrive,
    /// 바람 너머 오르막의 첫 줄 앞에 섰다(B-1, 0432 — 정원을 다 읽었고 `offmap`은 아직): 앱이 `offmap`을 시작하고 장면을 튼다.
    BeyondArrive,
    /// 첫 줄을 건넌 뒤 가운데 띠의 고치 셋 곁에 섰다(B-2, 0433 — `caught`는 아직): 앱이 `caught`를 시작하고 장면을 튼다.
    BeyondCaught,
    /// 줄다리 한끝에 앉은 할배 곁에 섰다(B-7, 0440 — `bridge` 첫 토막): 앱이 토막을 적고 장면을 튼다.
    BridgeHead,
    /// 줄다리를 건너 맞은편 끝에 섰다(B-8, 0440 — B-7 뒤): 앱이 `bridge`를 끝내고 장면을 튼다.
    BridgeEnd,
    /// 뜰 셋(0418): 볕 드는 뜰의 잠든 화단을 깨웠다·뜰 하나를 끝냈다 — 기록 비트(`vines::YARD_*`·`SUN_BED_BIT + i`).
    /// 앱이 `lore::record_yard`로 적고 한마디·장면을 튼다.
    GardenYard(u8),
    /// 고르는 일(0354): 큰 풀 속의 방울(모모의 부탁)을 주웠다.
    CharmFound,
    /// 어치의 씨앗(0427): 정원 담 안쪽 모퉁이의 싹을 찾았다.
    LostSeed,
    /// 수달 아이의 조개 목걸이(0448): 마른 못가 모퉁이의 목걸이에 닿았다.
    ShellFound,
    /// 물가 숲 생태 조사(0449): 배를 타고 물고기 떼 곁에 처음 갔다 — 앱이 `errands::FISH_SEEN`을 적고 포포가 알아본다.
    FishSeen,
    /// 물고기 떼를 따라 숨은 못에 닿았다 — 앱이 `errands::FISH_FOUND`를 적고 포포의 한마디·수첩 한 쪽.
    FishFound,
    /// 생태 조사(0428): 돌담 어귀의 엉킨 풀 곁에 처음 섰다 — 앱이 `errands::SURVEY_ASK`를 적고 포포가 말을 꺼낸다.
    SurveyOpen,
    /// 수관 생태 조사(0455): 줄기 속 나이테 방에 처음 들어섰다 — 포포가 말을 꺼낸다.
    RingsOpen,
    /// 줄에 걸린 씨앗들(0464): 여행자 셋을 푼 뒤 오르막 줄 끝의 씨앗 곁에 처음 섰다 — 포포가 말을 꺼낸다.
    SeedsOpen,
    /// 다시 걷기(0465): 지나온 곳의 새 길(`errands::NEW_PATHS` 차례)을 처음 밟았다 — 앱이 적고 장면.
    NewPath(u8),
    /// 여행자 셋의 짐(0470): 줄에 걸린 짐을 처음 풀어 들었다 — 포포가 누구 것인지 알아본다.
    PackTaken,
    /// 숨은 길(0429): 정원 도랑 ↔ 나루 못의 땅속 물길로 건너왔다 — 앱이 걷는 지도의 길 `errands::DRAIN_PATH`를 연다(처음이면 포포가 한마디).
    DrainFound,
    /// 숨은 길(0453): 언덕 굴 끝방의 물구멍으로 물가 숲 웅덩이 곁에 나왔다 — 앱이 걷는 지도의 길 `errands::BURROW_PATH`를 연다.
    BurrowFound,
    /// 숨은 길(0460): 수관 가지 층의 끝 가지에서 언덕 북동쪽 잎 더미로 건너뛰었다 — 앱이 걷는 지도의 길 `errands::BRANCH_PATH`를 연다.
    BranchFound,
    /// 나룻배에서 못의 배 댈 곳(`World::docks` 번호)에 내려섰다(0369): 앱이 기록 `lore::DOCK_KEYS`에.
    Docked(usize),
}

/// 조청 할배 싸움의 한 순간(0437 — `docs/chapter-2/script.md` B-5·B-6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WardenBeat {
    /// 2단계(체력 ⅔): 줄을 끊기 시작한다 — "건너오지 마라."
    Close,
    /// 3단계(체력 ⅓): 건너편에서 새 줄이 걸린다 — 수수·할배·미루.
    Rise,
    /// 새 줄로 이웃 하나가 건너왔다(모모 → 콩이 → 수수 → 도토).
    Join(crate::world::Who),
    /// 체력이 다했다: 가장 굵은 줄을 꽁무니에서 뽑아 든다.
    Spent,
    /// 굵은 줄을 처음 받아 잡았다 — 포포 "잡았다! 끊지 마! 걸어!"
    Caught,
    /// 몇째 줄을 말뚝에 걸었다(1·2 — 셋째는 끝 장면).
    Tied(u8),
}

/// 지키기 한가운데의 한 순간(0347).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GuardBeat {
    /// 둘째 물결이 솟았고 동행이 곁에 있다 — 동행이 함께 치기를 가르친다(맞잡은 손 칸이 가득 찬다).
    Teach,
    /// 지키기 동안 처음 함께 치기를 했다 — 숨어 있던 포포가 한마디.
    Together,
    /// 연결 자리의 지키기가 시작됐다(M6 `knots`, C-3) — 수수가 줄을 묶기 시작한다. 몇째 자리인지는 앱이 기록에서.
    Knot,
    /// 오르는 바구니의 첫 오름이 시작됐다(C-6, 0411) — 말벌 떼가 덮친다, 수수의 "하필 지금!".
    Lift,
}

/// 확인 버튼으로 하는 일(쉼터).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interact {
    Talk(Who),
    /// 빈 자리(모모가 돌아올 곳).
    Seat,
    /// 마을의 큰 나무 밑동: 재주 깨우기(0047).
    Tree,
    /// 마을 할매 곁 실 고리: 실의 꿈(0055).
    Dream,
    Gate,
    /// 굴의 닫힌 보물 상자(방 소품 번호): 버튼으로 연다(사장 2026-10-29, 예전엔 닿으면 열렸다).
    Chest(usize),
    /// 굴 출구(내려가는 구멍): 버튼으로 내려간다(사장 2026-10-30, 예전엔 밟으면 내려갔다).
    Exit,
    /// 마을 텃밭 칸(0304 G1, `garden.rs`): 마을 창의 텃밭 탭을 그 칸에 맞춰 연다.
    Garden(usize),
    /// 2장 야영 자리(S1, 0333): 지역 지도의 모닥불(그 지역 안 몇째)과 그 둘레의 물건 하나(0356).
    Camp(usize, crate::world::CampThing),
    /// 2장 들판의 사람(0342): 말 걸기.
    Meet(crate::lore::Folk),
    /// 2장 읽을 것(0342, `lore::READS` 번호): 포포가 읽는다.
    Read(usize),
    /// 2장 들판의 굴 어귀(0355): 들어가기.
    Cave,
    /// 언덕 굴 끝방의 물구멍(숨은 길, 0453): 물가 숲 웅덩이 곁으로 나간다.
    Burrow,
    /// 마을 뒤편 열린 뿌리 문(2장, `wild::ROOT_DOOR`): 버튼으로 나간다 — 밟으면 나가던 것을 바꿈(사장 2026-12-09
    /// "마을 떠날때도 상호작용 버튼이 없네" — 굴 출구·상자처럼 버튼과 말풍선).
    RootDoor,
    /// 나룻배(0365, `lore::boat_trip`): 나루의 배에 오르기 · 떠내려가는 배에서 섬으로 내리기.
    Boat,
    /// 승강 바구니(0411, `lore::lift_trip`): 가지 층의 틀 앞·꼭대기의 바구니에서 타고 오르내린다.
    Lift,
    /// 잊힌 정원의 꼬리표 자리(`trail`, 0417 — `vines::Sprig` 번호): 들고 있는 맞는 씨앗을 심는다.
    Plant(usize),
    /// 생태 조사(0428 — `vines::Sprig` 번호): 든 풀 포기를 이 꼬리표 자리에 꽂아 본다(맞으면 제자리, 틀리면 든 채로).
    Graft(usize),
    /// 생태 조사(0428 — 지도 글자 차례): 엉킨 풀 포기 하나를 꺾어 든다.
    Pluck(usize),
    /// 나이테 방의 벽 새김을 문지른다(0455, 지도 글자 차례).
    Rub(usize),
    /// 오르막 줄 끝에 걸린 씨앗을 살핀다(0464, 줄 끝 차례 — 어디 것인지 고르는 물음).
    Seed(usize),
    /// 든 짐을 앉아 쉬는 주인에게 돌려준다(0470, 여행자 차례).
    Pack(usize),
    /// 2장 사람 곁의 등불(0472, `road_lamps::ALL` 번호): 반딧불을 나눠 줄지 묻는다.
    Lamp(usize),
    /// 댈 곳에 맨 줄(미루의 배웅, 0472 — 댈 곳 번호): 당기면 나룻배가 온다.
    BoatCall(usize),
}

/// 어두워졌다(반) → 장소를 바꾸고 → 밝아진다(반). 그동안 로직은 멈춘다.
#[derive(Clone, Copy, Debug)]
pub struct Fade {
    pub kind: Transition,
    pub t: f32,
    swapped: bool,
    /// 떠난 곳·닿을 곳의 깊이(m, `depth.rs`). 닿을 곳은 장소를 바꾼 뒤 실제 값으로 고친다.
    pub from_m: u32,
    pub to_m: u32,
    /// 다 덮인 뒤 깊이가 흐르기 전에 멈춰 있을 남은 시간(초, 0327): 윙크하는 내려가기만 `DIG_WINK_HOLD`.
    /// 서서 우리를 보는 동안 단면이 흐르면 미끄러지는 엘리베이터처럼 보였다.
    pub hold: f32,
    pub wink: bool,
}

impl Fade {
    /// 단면이 월드를 다 덮기까지(전환 전체에서의 비율). 처음·끝 이만큼 월드와 섞인다.
    pub const COVER_IN: f32 = 0.2;
}

/// 던전에 있는 동안 맡겨 둔 필드·쉼터.
struct Stash {
    room: Room,
    enemies: Vec<Enemy>,
    loot: Vec<Loot>,
    neighbors: Vec<Npc>,
    place: Place,
    biome: Biome,
}

#[derive(Default)]
pub struct Adventure {
    pub place: Place,
    pub dungeon: Option<Dungeon>,
    field: Option<Stash>,
    /// 다시 설 곳(필드 좌표). 저장 지점에 닿으면 바뀐다.
    pub save_pos: Vec2,
    /// 필드의 굴 입구(던전에서 나오면 그 앞).
    pub entrance_pos: Vec2,
    /// 다음에 만들 던전의 깊이. 보스를 잡고 나오면 +1.
    pub depth: u32,
    pub current_room: (i32, i32),
    pub fade: Option<Fade>,
    /// 카메라 왼쪽 위(월드 좌표)와 직전 틱 값(보간).
    pub cam: Vec2,
    pub prev_cam: Vec2,
    /// 컷씬이 카메라를 잡아 둔 자리(0159): 있으면 플레이어 대신 이 점을 가운데에 둔다.
    pub cam_hold: Option<Vec2>,
    boss_cleared: bool,
    pub(crate) seed: u64,
    /// 지금 쉼터의 길 지도를 짠 시드(0259): 이어하기가 쉼터와 길을 다시 세울 때. 굴에 들어가면 `seed`는 굴마다 바뀐다.
    pub camp_seed: u64,
    /// 이 길에서 끝까지 지난 마지막 칸(0259): 굴의 출구를 밟아 길 지도가 열릴 때 적는다. 이어하기가 길을 여기부터 잇는다.
    pub route_done: Option<(usize, usize)>,
    /// 몇 번째 쉼터까지 왔나(0 = 아직 필드).
    pub stage: u32,
    /// 쓰러지면 돌아갈 곳(필드 또는 쉼터). save_pos는 이 장소의 좌표.
    pub home: Place,
    /// 이번 런에 감긴 실뿌리(0210): 쉼터를 지난 뒤 쓰러져 쉼터에서 깨어난 수. `RUN_LIVES`가 다 감긴 뒤 또 쓰러지면 런이 끝난다.
    pub falls: u32,
    /// 지금 쉼터에서 다음 쉼터까지의 길.
    pub route: Option<Route>,
    /// 지금 들어와 있는 길의 칸(없으면 필드에서 들어온 예전 던전).
    pub node: Option<(usize, usize)>,
    pub boss: BossFight,
    /// 공터(던전 방과 같은 20×12칸 사각형)와 대장이 자던 곳·마지막으로 있던 곳.
    pub glade: Option<Rect>,
    boss_home: Vec2,
    pub boss_last: Vec2,
    /// 마지막으로 쓰러진 적의 자리. 끝방 보상은 여기에, 출구는 여기서 떨어진 곳에(0060).
    pub last_kill: Vec2,
    pub events: Vec<AdvEvent>,
    /// 직전 틱에 서 있던 칸(출구를 밟는 순간에만 길 지도를 연다).
    last_cell: Option<Cell>,
    /// 이 쉼터에서 뿌리 심장을 샀나(쉼터마다 하나).
    pub heart_sold: bool,
    /// 이번 런(월드)에서 윙크하는 내려가기를 이미 보였나(0327 — 첫 내려가기만, 되풀이하면 늘어진다).
    pub dig_winked: bool,
    /// 뿌리 문이 이 월드에서 열린 때(`World::time`, 0341) — 열리는 중 칸을 잠깐 보인다. 처음부터 열린 마을은 None.
    pub root_door_opened: Option<f32>,
    /// 마을이면 그 모습(이웃·꾸미기·나무)과 자리 표시(0045).
    pub village: Option<crate::village::State>,
    /// 2장 들판에 나가 있는 동안 돌아갈 마을의 모습(뿌리 문으로 돌아오면 이것으로 마을을 다시 세운다).
    pub left_village: Option<crate::village::State>,
    /// 2장: 끝난 사건이 남긴 일(지역 번호, 일) — 앱이 기록에서 한 번 넣는다(`ventures::facts`, 0334). 지역을 건너도 들고 간다.
    /// 지키기를 끝낸 지역은 지키기가 다시 서지 않고, 주인이 주저앉은 지역은 약한 적이 피해 간다.
    pub facts: Vec<(usize, crate::ventures::Fact)>,
    /// 2장 들판의 모습(0342): 사건 단계와 읽은 것 — 누가 어디 서고 무엇이 아직 읽을 것인가. 앱이 기록에서 넣는다(`lore::Lore::of`).
    pub lore: crate::lore::Lore,
    /// 2장 들판이면 지금 지역(`wild::REGIONS` 번호) — 길목을 찾는다.
    pub region: Option<usize>,
    /// 건너가는 중인 길목(어두운 한가운데에서 장소를 바꾼다, `Transition::Way`).
    pub way: Option<crate::wild::Way>,
    pub marks: Vec<(char, Vec2)>,
    /// 보리 피리(0273 B)의 지난 틱 박자 자리(0..1). 0을 지나면 한 가락 — 그림의 음표(`render::sorted` 흔적)와 같은 주기.
    pipe_phase: f32,
    /// 마을에 들어선 뒤 음표가 오른 횟수(피리 소리는 `PIPE_EVERY`번에 한 번).
    pipe_count: u32,
    /// 이번 런에서 마지막으로 이름 카드를 보인 지대(같은 지대로 내려가면 다시 띄우지 않는다, 0156).
    pub shown_biome: Option<Biome>,
    /// 지대 이름 카드: (지대, 깊이 m, 남은 시간).
    pub biome_card: Option<(Biome, u32, f32)>,
    /// 잠긴 방의 물결·버티기(0257). 방이 열리면 없다. HUD가 남은 물결·시간을 그린다.
    pub fight: Option<Fight>,
}

/// 잠긴 방에서 아직 남은 싸움(0257).
#[derive(Debug, Clone)]
pub struct Fight {
    pub kind: dungeon::Encounter,
    /// 물결: 남은 무리(앞에서부터). 버티기: 첫 줄이 솟아날 무리(다 쓰면 처음부터 다시).
    pub waves: Vec<Vec<(Kind, Vec2)>>,
    /// 처음 물결 수(HUD "2/3").
    pub total: usize,
    /// 버티기: 남은 시간(초)·다음에 솟기까지·솟아날 줄에서 다음 차례.
    pub left: f32,
    pub spawn_cd: f32,
    pub next: usize,
}

impl Fight {
    /// 이 싸움이 문을 붙잡고 있나: 물결이 남았거나 버티기 시간이 남았다.
    pub fn holds(&self) -> bool {
        match self.kind {
            dungeon::Encounter::Waves => !self.waves.is_empty(),
            // 솟아날 줄을 다 쓰고 다 잡았으면 시간 전에도 끝난다(그때는 적이 없어 방이 열린다).
            dungeon::Encounter::Hold => {
                self.left > 0.0 && self.next < self.waves.first().map_or(0, Vec::len)
            }
            _ => false,
        }
    }
}

impl World {
    /// 필드에서 시작하는 모험 월드.
    pub fn field() -> World {
        let p = field::parse();
        let mut w = World::empty();
        let entrance = p.grid.find(Cell::Entrance).first().copied();
        w.room = Room::from_grid(p.grid, p.props, p.spawn_points);
        w.player.pos = p.start;
        w.player.prev_pos = p.start;
        for (kind, pos) in p.enemies {
            for off in crate::species::pack_offsets(kind) {
                let mut e = Enemy::new(kind, pos + off);
                e.asleep = true;
                w.enemies.push(e);
            }
        }
        w.adv.place = Place::Field;
        w.adv.home = Place::Field;
        w.adv.shown_biome = Some(Biome::Meadow);
        w.adv.save_pos = p.start;
        w.adv.entrance_pos = entrance.unwrap_or(p.start);
        w.adv.seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
        // 공터: 문 칸(두 칸 폭)의 왼쪽 위에서 9칸 왼쪽이 방의 왼쪽 벽(던전 방과 같은 모양).
        let doors = w
            .room
            .grid
            .as_ref()
            .map(|g| g.find(Cell::Door))
            .unwrap_or_default();
        if let Some(d) = doors.iter().copied().reduce(|a, b| a.min(b)) {
            let tl = d - vec2(8.0, 8.0);
            w.adv.glade = Some(Rect::new(
                tl.x - 9.0 * 16.0,
                tl.y,
                dungeon::ROOM_W as f32 * 16.0,
                dungeon::ROOM_H as f32 * 16.0,
            ));
        }
        if let Some(c) = w.enemies.iter().find(|e| e.kind == Kind::Chief) {
            w.adv.boss_home = c.pos;
            w.adv.boss_last = c.pos;
        }
        w.adv.boss = BossFight::Locked;
        w.room.set_doors_locked(true);
        w.biome = Biome::Meadow;
        w.snap_cam();
        w
    }

    /// 튜토리얼이 끝났다(또는 튜토리얼 없이 시작): 공터 문을 연다.
    pub fn open_glade(&mut self) {
        if self.adv.boss == BossFight::Locked {
            self.adv.boss = BossFight::Waiting;
            if self.adv.place == Place::Field {
                self.room.set_doors_locked(false);
            }
        }
    }

    /// 보리가 이미 돌아왔다(기록, docs/decisions/0041): 공터는 열려 있고 대장은 없다. 굴 입구도 산다.
    pub fn skip_glade_boss(&mut self) {
        self.enemies.retain(|e| e.kind != Kind::Chief);
        self.adv.boss = BossFight::Done;
        if self.adv.place == Place::Field {
            self.room.set_doors_locked(false);
        }
    }

    /// 지름길(0151): 보리가 돌아온 뒤의 런은 넓은 필드를 다 걷지 않고, 남쪽 공터 굴 입구 바로 위에서 시작한다.
    /// 쓰러지면 돌아올 자리(저장)도 여기. 필드는 첫 런·튜토리얼, 그리고 걸어서 올라가 보고 싶을 때를 위해 그대로 둔다.
    /// 마을 뿌리 길에서 내려온 런(0225): 땅 위 필드를 거치지 않고 첫 쉼터로 곧장 내려간다. 내려가는 전환(지층 단면,
    /// 0156)을 이미 다 덮인 자리부터 틀어 필드는 보이지 않는다 — 마을(0 m)에서 쉼터 깊이까지 단면이 흐른다.
    /// 전에는 공터 굴 입구 위(지름길, 0151)에서 시작해 마을에서 내려왔는데 다시 땅 위 필드였고, 거기서 또 내려갔다.
    pub fn descend_to_first_camp(&mut self) {
        self.start_fade(Transition::EnterCamp);
        if let Some(f) = self.adv.fade.as_mut() {
            f.t = f.kind.half() * 2.0 * Fade::COVER_IN;
        }
    }

    /// 마을 뿌리 길(0259): 내려가기 전에 첫 길 지도를 마을 위에 보인다. `seed`는 새 런이 쓸 모험 시드 —
    /// `descend_to_node`가 같은 값으로 첫 쉼터를 세우면 같은 길이 나온다. 마을 월드는 길을 그리기만 한다.
    pub fn preview_first_route(&mut self, seed: u64, warren: bool) {
        self.adv.route = Some(Route::generate(
            seed.wrapping_add(CAMP_SEED_STEP),
            1,
            warren,
        ));
    }

    /// 마을에서 고른 칸으로 곧장(0259, 사장 "쉼터를 지나지 않고 바로 모험 떠나는 게 더 자연스러움"): 첫 쉼터는 보이지 않게
    /// 세워 두고(쓰러지면 깨어나는 곳·이어하기 자리) 그 칸의 굴로 내려간다. 단면은 마을(0 m)에서 굴 깊이까지 다 덮인 채 흐른다.
    /// 길이 어긋나 그 칸을 못 고르면 false — 앱이 예전처럼 쉼터로 내려간다.
    pub fn descend_to_node(&mut self, seed: u64, at: (usize, usize)) -> bool {
        self.adv.seed = seed;
        // 쉼터는 지나치니 "쉼터에 닿았다" 알림은 걷는다(앞에 있던 알림 — 꾸려 둔 짐 — 은 남긴다).
        let toast = self.juice.toast.take();
        self.enter_camp();
        self.juice.toast = toast;
        if !self.adv.route.as_mut().is_some_and(|r| r.pick(at)) {
            return false;
        }
        self.start_fade(Transition::EnterNode);
        if let Some(f) = self.adv.fade.as_mut() {
            f.t = f.kind.half() * 2.0 * Fade::COVER_IN;
            f.from_m = 0;
        }
        true
    }

    pub fn start_near_entrance(&mut self) {
        let at = self.adv.entrance_pos - vec2(0.0, t::FIELD_SHORTCUT_UP);
        self.player.pos = at;
        self.player.prev_pos = at;
        self.adv.save_pos = at;
        self.snap_cam();
    }

    /// 큰 나무 아래 마을(0045). 이웃·꾸미기·나무는 `v`(앱이 기록에서 만든 것)를 따른다.
    pub fn village(v: crate::village::State) -> World {
        let mut p = crate::village::parse();
        if v.root_door {
            // 2장: 뒤편 뿌리 문(뒤 벽 맨 아랫줄의 한 칸)이 트인다.
            let (x, y) = crate::wild::ROOT_DOOR;
            p.grid.set(x, y, Cell::Floor);
        }
        let mut w = World::empty();
        let brook = if v.spring {
            crate::village::brook(&p)
        } else {
            Vec::new()
        };
        w.room = Room::from_grid(p.grid, p.props, p.spawn_points);
        w.room.streams = brook;
        for (ch, at) in &p.marks {
            match ch {
                'K' => w.neighbors.push(Npc::standing(Who::Popo, *at)),
                'b' if v.bori => w.neighbors.push(Npc::standing(Who::Bori, *at)),
                'H' if v.halmae => w.neighbors.push(Npc::standing(Who::Halmae, *at)),
                'M' if v.momo => w.neighbors.push(Npc::standing(Who::Momo, *at)),
                'd' if v.doto => w.neighbors.push(Npc::standing(Who::Doto, *at)),
                'g' if v.kongi => w.neighbors.push(Npc::standing(Who::Kongi, *at)),
                'j' if v.clover => w.neighbors.push(Npc::standing(Who::Clover, *at)),
                'n' if v.nail => w.neighbors.push(Npc::standing(Who::Nail, *at)),
                _ => {}
            }
            // 수수(0404): 모닥불 곁 방석 자리.
            if *ch == 'n' && v.susu {
                let seat = *at + crate::village::SUSU_SEAT;
                w.neighbors.push(Npc::standing(Who::Susu, seat));
            }
        }
        w.adv.marks = p.marks.clone();
        w.adv.village = Some(v);
        w.sync_village_blockers();
        w.player.pos = p.start;
        w.player.prev_pos = p.start;
        w.adv.place = Place::Village;
        w.adv.home = Place::Village;
        w.adv.save_pos = p.start;
        w.biome = Biome::Meadow;
        w.snap_cam();
        w
    }

    /// 정한 시드로 첫 쉼터에서 시작. 길·굴은 이 시드에서 이어진다 — 시험이 "같은 시드 = 같은 길"을 본다
    /// (오늘의 굴 0044가 쓰던 입구, 0272에서 오늘의 굴은 뺐다).
    pub fn camp_start_seeded(seed: u64) -> World {
        let mut w = World::field();
        w.adv.boss = BossFight::Done;
        w.adv.stage = 0;
        w.adv.seed = seed;
        w.enter_camp();
        w
    }

    /// 쉼터부터 이어하기(0080): 적어 둔 쉼터 번호·시드·깊이로 그 쉼터를 다시 세운다(길 지도도 같다).
    /// `seed`는 쉼터에 들어선 뒤의 값(`adv_seed`). 쉼터 도착 알림은 앱이 버린다(도착 장면을 다시 틀지 않게).
    pub fn resume_camp(&mut self, stage: u32, seed: u64, depth: u32) {
        self.adv.boss = BossFight::Done;
        self.adv.stage = stage.saturating_sub(1);
        self.adv.seed = seed.wrapping_sub(CAMP_SEED_STEP);
        self.adv.depth = depth;
        self.enter_camp();
    }

    /// 이어하기(0259): 길을 적어 둔 칸까지 지난 것으로. 그 칸이 이 길에 없으면(형식이 어긋남) 처음부터.
    /// 길 가운데서 이으면 쉼터에 서지 않고 곧장 길 지도 → 굴이라, `enter_camp`가 단 쉼터 도착 알림("체력이 가득 찼다")은
    /// 걷는다 — 길 지도·내려가는 동안 멈춰 있다가 굴 안에서 떴다(4차 QA, `descend_to_node`와 같은 까닭).
    pub fn resume_route(&mut self, done: (usize, usize)) {
        let Some(r) = self.adv.route.as_mut() else {
            return;
        };
        if r.layers.get(done.0).is_some_and(|l| done.1 < l.len()) {
            r.at = Some(done);
            self.adv.route_done = Some(done);
            self.juice.toast = None;
        }
    }

    /// 이어하기가 적는 시드: 지금 쉼터의 길을 짠 값(쉼터를 다시 세우면 같은 길이 나온다).
    pub fn adv_seed(&self) -> u64 {
        self.adv.camp_seed
    }

    /// 쉼터에서 시작하는 모험 월드(개발 시나리오).
    pub fn camp_start(stage: u32) -> World {
        let mut w = World::field();
        w.adv.boss = BossFight::Done;
        w.adv.stage = stage.saturating_sub(1);
        w.enter_camp();
        w
    }

    /// 개발 시나리오용: 지금 길의 보스 칸 굴로 바로(어두워지는 연출 없이).
    pub fn enter_route_boss_now(&mut self) {
        if let Some(r) = self.adv.route.as_mut() {
            r.at = Some((r.layers.len() - 1, 0));
        }
        self.enter_node();
    }

    /// 개발 시나리오용: 길에서 지금 고른 칸(`Route::at`)의 굴로 바로(어두워지는 연출 없이).
    pub fn enter_route_node_now(&mut self) {
        self.enter_node();
    }

    /// 개발: 굴토끼 옛 굴(0165)로 바로. 길에 그 칸이 없으면 보스 칸.
    pub fn enter_route_warren_now(&mut self) {
        if let Some(r) = self.adv.route.as_mut() {
            let last = r.layers.len() - 1;
            let i = r.layers[last]
                .iter()
                .position(|n| n.kind == NodeKind::Warren)
                .unwrap_or(0);
            r.at = Some((last, i));
        }
        self.enter_node();
    }

    /// 개발: 길의 보통 굴(0244)에서 넓은 방 안으로 바로. 넓은 방이 나올 때까지 굴을 다시 짓는다.
    pub fn enter_route_hall_now(&mut self, cells: usize) {
        if let Some(r) = self.adv.route.as_mut() {
            let i = r.layers[0]
                .iter()
                .position(|n| n.kind == NodeKind::Burrow)
                .unwrap_or(0);
            r.at = Some((0, i));
        }
        for _ in 0..200 {
            self.enter_node();
            let hall = self.adv.dungeon.as_ref().and_then(|d| {
                d.rooms
                    .iter()
                    .find(|r| r.hall.any() && d.group(r.at).len() == cells)
                    .map(|r| r.at)
            });
            if let Some(at) = hall {
                self.adv.current_room = at;
                self.player.pos = dungeon::room_rect(at).center() + vec2(0.0, 8.0);
                self.player.prev_pos = self.player.pos;
                self.snap_cam();
                return;
            }
        }
    }

    /// 개발: 길의 보통 굴에서 잠기지 않는 싸움방(0321)이 있는 굴이 나올 때까지 다시 짓는다. 설 자리는 부르는 쪽이 정한다.
    pub fn enter_route_open_now(&mut self) {
        if let Some(r) = self.adv.route.as_mut() {
            let i = r.layers[0]
                .iter()
                .position(|n| n.kind == NodeKind::Burrow)
                .unwrap_or(0);
            r.at = Some((0, i));
        }
        for _ in 0..200 {
            self.enter_node();
            let found = self
                .adv
                .dungeon
                .as_ref()
                .is_some_and(|d| d.rooms.iter().any(|r| r.open));
            if found {
                return;
            }
        }
    }

    /// 개발: 길의 샘 칸(0159)으로 바로. 샘 칸이 없는 길이면 끝방 앞 층 첫 칸.
    pub fn enter_route_spring_now(&mut self) {
        if let Some(r) = self.adv.route.as_mut() {
            let found = r.layers.iter().enumerate().find_map(|(l, layer)| {
                layer
                    .iter()
                    .position(|n| n.kind == NodeKind::Spring)
                    .map(|i| (l, i))
            });
            r.at = Some(found.unwrap_or((r.layers.len().saturating_sub(2), 0)));
        }
        self.enter_node();
    }

    /// 앱이 부른다: 길 지도에서 칸을 골랐다. 고를 수 있는 칸이면 어두워졌다가 그 굴로.
    pub fn choose_node(&mut self, at: (usize, usize)) -> bool {
        let ok = self.adv.route.as_mut().is_some_and(|r| r.pick(at));
        if ok {
            self.start_fade(Transition::EnterNode);
        }
        ok
    }

    /// 확인 버튼이 지금 할 일(쉼터에서 이웃·빈 자리·뿌리 길 곁, 굴에서는 닫힌 보물 상자 곁).
    pub fn interactable(&self) -> Option<Interact> {
        // 꿈(0055·0478)에서는 싸우기만 한다.
        if self.dream || !self.player.is_alive() || self.adv.fade.is_some() {
            return None;
        }
        // 나룻배 위(T5, 0367)에서는 내리기만.
        if self.aboard {
            return self.boat_near().map(|_| Interact::Boat);
        }
        if let Some(i) = self.chest_near() {
            return Some(Interact::Chest(i));
        }
        if self.burrow_near() {
            return Some(Interact::Burrow);
        }
        if self.exit_near().is_some() {
            return Some(Interact::Exit);
        }
        // 야영 물건(모닥불·좌판·지도 돌·표지·끈 막대)은 싸움 중에 쓰지 않는다(사장 "전부 막기", 0390) — 모닥불이면 끝없는 회복·저장이었다.
        if let Some((i, th)) = self.camp_near() {
            return (!self.threatened()).then_some(Interact::Camp(i, th));
        }
        // 2장 들판(0342): 사람에게 말 걸기, 읽을 것(포포가 읽는 동안은 없다).
        if self.adv.place == Place::Wild {
            let p = self.player.pos;
            let near = |q: Vec2| q.distance(p) < t::INTERACT_RADIUS;
            // 새 사람들의 등불(0472): 그 사람보다 등불이 가까울 때만.
            if let Some(i) = self.lamp_near().filter(|_| !self.guarding()) {
                return Some(Interact::Lamp(i));
            }
            if let Some((who, _, _)) = self.meet_near() {
                return Some(Interact::Meet(who));
            }
            // 싸움 중에는 읽지 않는다(0390): 포포가 다 만질 때까지 손이 묶인다.
            if self.reading.is_none_or(|r| r.told) && !self.threatened() {
                if let Some((i, _)) = self.reads_here().into_iter().find(|(_, q)| near(*q)) {
                    return Some(Interact::Read(i));
                }
            }
            if self.cave_near() {
                return Some(Interact::Cave);
            }
            if self.boat_near().is_some() {
                return Some(Interact::Boat);
            }
            if let Some((i, _)) = self.boat_call_near() {
                return Some(Interact::BoatCall(i));
            }
            if self.lift_near().is_some() {
                return Some(Interact::Lift);
            }
            if let Some(i) = self.bed_near() {
                return Some(Interact::Plant(i));
            }
            if let Some(i) = self.graft_near() {
                return Some(Interact::Graft(i));
            }
            if let Some(i) = self.pluck_near() {
                return Some(Interact::Pluck(i));
            }
            if let Some(i) = self.rub_near() {
                return Some(Interact::Rub(i));
            }
            if let Some(i) = self.seed_near() {
                return Some(Interact::Seed(i));
            }
            if let Some(i) = self.pack_owner_near() {
                return Some(Interact::Pack(i));
            }
            return None;
        }
        let hub = matches!(self.adv.place, Place::Camp | Place::Village);
        if !hub {
            return None;
        }
        let p = self.player.pos;
        let near = |q: Vec2| (q - p).length() < t::INTERACT_RADIUS;
        // 가장 가까운 이웃(모닥불 곁의 Naïl·수수처럼 둘이 가까이 설 때, 0404).
        if let Some(n) = self
            .neighbors
            .iter()
            .filter(|n| near(n.pos))
            .min_by(|a, b| (a.pos - p).length().total_cmp(&(b.pos - p).length()))
        {
            return Some(Interact::Talk(n.who));
        }
        if self
            .room
            .props
            .iter()
            .any(|pr| pr.kind == PropKind::Seat && near(pr.rect.center()))
        {
            return Some(Interact::Seat);
        }
        if self.tree_base().is_some_and(near) {
            return Some(Interact::Tree);
        }
        if self.dream_loop().is_some_and(near) {
            return Some(Interact::Dream);
        }
        if let Some(i) = self.garden_plots().iter().position(|q| near(*q)) {
            return Some(Interact::Garden(i));
        }
        let gates = self
            .room
            .grid
            .as_ref()
            .map(|g| g.find(Cell::Gate))
            .unwrap_or_default();
        if gates.iter().any(|g| near(*g)) {
            return Some(Interact::Gate);
        }
        if self.root_door_near().is_some() {
            return Some(Interact::RootDoor);
        }
        None
    }

    /// 지키는 동안(S4)인가: 그동안은 말을 걸지 않는다(0411) — 지킬 것 곁의 수수(연결 자리·오르는 바구니)를 치려다 말이 열렸다.
    fn guarding(&self) -> bool {
        self.guard.as_ref().is_some_and(|g| g.live())
    }

    /// 곁에서 말을 걸 들판 사람(0342): 닿는 거리 안에서 **가장 가까운** 이 — 누구 · 선 자리 · 말풍선을 띄울 높이.
    /// 전엔 `folk_here`의 차례로 먼저 닿는 이를 골라, 둘이 가까이 선 자리(고개 밑 야영의 까치 내외)에서 모리 앞에 서도
    /// 마리가 열렸다(0493). 마을의 이웃 고르기(0404)와 같은 규칙. 말풍선(`interact_anchor`)도 이 한 곳을 본다.
    /// 풀린 주인(외나무의 두두 · 참나무의 토리)도 같은 줄에 선다 — 그 둘은 지키는 동안에도 말을 건다(전과 같다).
    fn meet_near(&self) -> Option<(crate::lore::Folk, Vec2, f32)> {
        use crate::lore::Folk;
        let p = self.player.pos;
        let mut all: Vec<(Folk, Vec2, f32)> = Vec::new();
        if !self.guarding() {
            all.extend(self.folk_here().into_iter().map(|(who, q)| (who, q, 18.0)));
        }
        if let Some(q) = self.keeper_calm_at() {
            all.push((Folk::Dudu, q, 40.0));
        }
        // 토리(0424): 말 거는 자리는 밑동 앞, 말풍선은 가지 위의 몸 머리 위.
        if let Some(q) = self.tori_calm_at() {
            all.push((Folk::Tori, q, t::TORI_TALK_BELOW + 14.0));
        }
        all.into_iter()
            .filter(|(_, q, _)| q.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
    }

    /// 곁에 있는 닫힌 보물 상자(방 소품 번호).
    fn chest_near(&self) -> Option<usize> {
        let p = self.player.pos;
        self.room.props.iter().position(|pr| {
            matches!(pr.kind, PropKind::Chest { opened: false })
                && (pr.rect.center() - p).length() < t::INTERACT_RADIUS
        })
    }

    /// 마을 큰 나무의 밑동(나무 칸 바로 아래, 걸어서 닿는 곳).
    fn tree_base(&self) -> Option<Vec2> {
        self.adv.village?;
        self.adv
            .marks
            .iter()
            .find(|(c, _)| *c == 'Y')
            .map(|(_, at)| *at + vec2(0.0, 14.0))
    }

    /// 마을 물웅덩이(W).
    /// 마을 실 고리(할매가 온 뒤에만 선다, 0055).
    /// 마을 텃밭 칸 자리(지도 `f`, 왼쪽부터 — `garden::PLOTS`와 같은 수).
    pub fn garden_plots(&self) -> Vec<Vec2> {
        if self.adv.village.is_none() {
            return Vec::new();
        }
        let mut v: Vec<Vec2> = self
            .adv
            .marks
            .iter()
            .filter(|(c, _)| *c == 'f')
            .map(|(_, at)| *at)
            .collect();
        v.sort_by(|a, b| a.x.total_cmp(&b.x));
        v
    }

    pub fn dream_loop(&self) -> Option<Vec2> {
        let v = self.adv.village?;
        if !v.halmae {
            return None;
        }
        self.adv
            .marks
            .iter()
            .find(|(c, _)| *c == 'X')
            .map(|(_, at)| *at)
    }

    /// 확인 말풍선을 띄울 자리(이웃·자리·길 위).
    pub fn interact_anchor(&self) -> Option<Vec2> {
        let p = self.player.pos;
        // 야영 자리의 물건(0356): 그 물건 위에(모닥불은 막혀 있어 조금 넉넉히 — `camp_near`와 같은 거리).
        if let Some((i, th)) = self.camp_near() {
            let at = self
                .camp_things(i)
                .into_iter()
                .find(|(t, _)| *t == th)
                .map_or(self.camps()[i], |(_, q)| q);
            return Some(at - vec2(0.0, 14.0));
        }
        let mut best: Option<(f32, Vec2)> = None;
        let mut consider = |q: Vec2, up: f32| {
            let d = (q - p).length();
            if d < t::INTERACT_RADIUS && best.is_none_or(|b| d < b.0) {
                best = Some((d, q - vec2(0.0, up)));
            }
        };
        for n in &self.neighbors {
            consider(n.pos, if n.who == Who::Bori { 26.0 } else { 16.0 });
        }
        // 들판 사람은 버튼이 잡는 그 사람 하나만(`meet_near` — 끝의 `own` 갈래가 그 머리 위로 굳힌다, 0493).
        if let Some((_, q, up)) = self.meet_near() {
            consider(q, up);
        }
        for (_, q) in self.reads_here() {
            consider(q, 8.0);
        }
        for pr in &self.room.props {
            match pr.kind {
                PropKind::Seat => consider(pr.rect.center(), 12.0),
                PropKind::Chest { opened: false } => consider(pr.rect.center(), 10.0),
                _ => {}
            }
        }
        if let Some(b) = self.tree_base() {
            consider(b, 14.0);
        }
        if let Some(b) = self.dream_loop() {
            consider(b, 18.0);
        }
        for q in self.garden_plots() {
            consider(q, 10.0);
        }
        if let Some(g) = &self.room.grid {
            for q in g.find(Cell::Gate) {
                consider(q, 16.0);
            }
        }
        if let Some(q) = self.exit_near() {
            consider(q, 14.0);
        }
        if let Some(q) = self.burrow_hole() {
            consider(q, 14.0);
        }
        // 굴 어귀·뿌리 문은 닿는 거리가 조금 넉넉하다(`cave_near`·`root_door_near`) — 그 거리 안이면 늘 그 위에.
        // 전엔 여기서 빠져 말풍선이 안 떴다(사장 2026-12-09 "굴에 내려갈때도 상호작용 버튼이 없네").
        if self.cave_near() {
            if let Some(q) = self.cave_mouth() {
                best = Some((0.0, q - vec2(0.0, 18.0)));
            }
        }
        if let Some(q) = self.root_door_near() {
            best = Some((0.0, q - vec2(0.0, 26.0)));
        }
        // 나룻배(0365·0367): 타는 곳은 배 위, 내리는 곳은 내려설 땅 위. 전엔 여기서 빠져 말풍선이 안 떴다.
        if let Some(q) = self.boat_near() {
            if self.aboard || best.is_none() {
                best = Some((0.0, q - vec2(0.0, 16.0)));
            }
        }
        // 제 자리를 따로 아는 것(0457 — QA: 새김·엉킨 풀·꼬리표·바구니는 위 목록에 빠져 말풍선이 안 떴다):
        // 잡힌 것 그 자리 위에. 위 목록의 가장 가까운 것과 어긋나지 않게 `interactable`이 고른 것을 그대로 본다.
        let i = self.interactable()?;
        let own = match i {
            Interact::Plant(k) => self.trail_beds().get(k).map(|b| b.0 - vec2(0.0, 10.0)),
            Interact::Graft(k) => crate::vines::TRAIL_BEDS
                .get(k)
                .map(|&(x, y)| crate::map::cell_center(x, y) - vec2(0.0, 10.0)),
            Interact::Pluck(k) => self.survey_plants().get(k).map(|q| q.0 - vec2(0.0, 10.0)),
            // 새김은 앞 바닥 자리 — 말풍선은 벽 낯의 그림 위에.
            Interact::Rub(k) => self.ring_carvings().get(k).map(|q| q.0 - vec2(0.0, 26.0)),
            Interact::Lift => self.lift_near().map(|q| q - vec2(0.0, 18.0)),
            Interact::Seed(k) => self.rope_seeds().get(k).map(|q| q.0 - vec2(0.0, 12.0)),
            Interact::Pack(k) => self
                .travelers_here()
                .and_then(|a| a.get(k).copied())
                .map(|q| q - vec2(0.0, 18.0)),
            Interact::Lamp(_) => self.road_lamp().map(|(_, q, _)| q - vec2(0.0, 24.0)),
            Interact::BoatCall(_) => self.boat_call_near().map(|(_, q)| q - vec2(0.0, 14.0)),
            // 말을 걸 사람: 읽을 것·자리가 더 가까워도 말풍선은 열릴 그 사람 머리 위에(0493).
            Interact::Meet(_) => self.meet_near().map(|(_, q, up)| q - vec2(0.0, up)),
            _ => None,
        };
        own.or(best.map(|b| b.1))
    }

    /// 틱 앞: 장소를 바꾸는 중이면 진행하고 true(이번 틱 로직은 건너뛴다).
    pub fn adventure_pre(&mut self) -> bool {
        let Some(mut f) = self.adv.fade else {
            return false;
        };
        let half = f.kind.half();
        // 윙크하는 내려가기: 다 덮인 자리(`COVER_IN`)에서 `hold`만큼 멈춘다 — 깊이가 흐르기 전.
        if f.hold > 0.0 && f.t >= half * 2.0 * Fade::COVER_IN {
            f.hold -= t::TICK_DT;
        } else {
            f.t += t::TICK_DT;
        }
        if !f.swapped && f.t >= half {
            self.swap_place(&mut f);
            self.juice.audio.play(sfx::Id::Emerge);
        }
        self.adv.fade = if f.t >= half * 2.0 {
            if f.kind == Transition::Ascend {
                self.surface_burst();
            }
            None
        } else {
            Some(f)
        };
        self.adv.prev_cam = self.adv.cam;
        true
    }

    /// 장소를 바꾼 뒤의 밝아짐이 아직 남았나.
    pub fn arriving(&self) -> bool {
        self.adv.fade.is_some_and(|f| f.swapped)
    }

    /// 장면이 열려 월드가 멈춘 동안에도 밝아짐은 끝까지 흐른다(0473): 장소를 바꾸는 한가운데에서 난 일이 장면을 틀면 검은 덮개가
    /// 장면 내내 남았다. 바꾸기 전의 어두워짐은 건드리지 않는다. true = 아직 흐르는 중(장면은 기다린다).
    pub fn settle_fade(&mut self, dt: f32) -> bool {
        let Some(f) = self.adv.fade.as_mut().filter(|f| f.swapped) else {
            return false;
        };
        f.t += dt;
        if f.t < f.kind.half() * 2.0 {
            return true;
        }
        let up = f.kind == Transition::Ascend;
        self.adv.fade = None;
        if up {
            self.surface_burst();
        }
        false
    }

    /// 어두운 한가운데: 장소를 바꾸고, 닿은 깊이를 적고, 새 지대로 내려왔으면 이름 카드(0156).
    fn swap_place(&mut self, f: &mut Fade) {
        f.swapped = true;
        self.spring = None;
        self.story.clear_petals();
        self.clear_place();
        self.exit_at = None;
        self.exit_age = 0.0;
        self.juice.petals = false;
        match f.kind {
            Transition::ExitDungeon => self.exit_dungeon(),
            Transition::Respawn => self.respawn_at_save(),
            Transition::EnterCamp => self.enter_camp(),
            Transition::EnterNode => self.enter_node(),
            Transition::EnterDeep => self.enter_deep(),
            Transition::Ascend => {}
            Transition::Way => self.take_way(),
            Transition::EnterCave => self.build_cave(),
            Transition::Climb(dir) => {
                self.take_way();
                self.landed(dir);
            }
        }
        f.to_m = self.depth_m();
        if f.kind.descends() && self.adv.shown_biome != Some(self.biome) {
            self.adv.shown_biome = Some(self.biome);
            self.adv.biome_card = Some((self.biome, f.to_m, t::BIOME_CARD_TIME));
        }
    }

    /// 틱 뒤: 칸 위의 것(입구·출구·저장), 던전 방(잠금·클리어·보상), 카메라.
    pub fn adventure_post(&mut self) {
        if self.adv.place == Place::Arena {
            return;
        }
        if self.cell_triggers() {
            self.juice.audio.play(sfx::Id::Heal);
        }
        self.way_trigger();
        if self.spring_tick() {
            self.juice.audio.play(sfx::Id::Heal);
        }
        if self.petal_tick() {
            self.juice.audio.play(sfx::Id::Glowbug);
        }
        if self.memory_tick() || self.quest_tick() {
            self.juice.audio.play(sfx::Id::Glowbug);
        }
        if self.pipe_tick() {
            self.juice.audio.play(sfx::Id::Pipe);
        }
        if self.adv.place == Place::Field {
            if let Some(id) = self.field_boss() {
                self.juice.audio.play(id);
            }
        }
        if self.adv.place == Place::Dungeon {
            self.dungeon_rooms();
        }
        self.update_cam();
    }

    /// 발밑 칸: 저장 지점. 저장 지점을 새로 밟았으면 true(소리). 입구·출구는 확인 버튼(`use_exit`).
    fn cell_triggers(&mut self) -> bool {
        let cell = self.room.cell_at(self.player.pos);
        self.adv.last_cell = cell;
        if self.player.is_alive() && self.adv.fade.is_none() {
            // 굴 입구(공터의 `D`)는 밟아도 내려가지 않는다 — 굴 출구처럼 곁에서 확인 버튼(`exit_near`, 사장 2026-11-03).
            if cell == Some(Cell::Save) {
                return self.touch_save();
            }
        }
        false
    }

    /// 굴 출구(내려가는 구멍) 곁: 밟아도 내려가지 않고 확인 버튼으로 내려간다(사장 2026-10-30).
    /// 필드 공터의 굴 입구(`D`)도 같다 — 대장을 이긴 뒤에만 열린다(사장 2026-11-03, 예전엔 밟으면 내려갔다).
    fn exit_near(&self) -> Option<Vec2> {
        let cell = match self.adv.place {
            Place::Dungeon => Cell::Exit,
            Place::Field if self.adv.boss == BossFight::Done => Cell::Entrance,
            _ => return None,
        };
        let p = self.player.pos;
        self.room
            .grid
            .as_ref()?
            .find(cell)
            .into_iter()
            .find(|q| (*q - p).length() < t::INTERACT_RADIUS)
    }

    /// 지금 곁에 선 구멍이 길 지도를 여는가(0323·0324): 길의 굴(주인의 굴 말고)의 끝. 말풍선이 "길 지도"라고 말한다.
    pub fn exit_opens_route(&self) -> bool {
        let (Place::Dungeon, Some(at), Some(r)) =
            (self.adv.place, self.adv.node, self.adv.route.as_ref())
        else {
            return false;
        };
        self.exit_near().is_some()
            && r.at == Some(at)
            && !matches!(r.node(at).kind, NodeKind::Boss | NodeKind::Warren)
    }

    /// 앱이 부른다(묻는 창에서 "물길 굴", 0275): 셋째 길 끝에서 가장 깊은 곳으로 내려가지 않고 옆 굴 쉼터로.
    /// 쉼터로 가는 전환이 길 번호를 하나 올리니 셋째 다음은 옆 굴(`route::Leg::Side`)이다.
    pub fn take_side_path(&mut self) {
        if self.adv.fade.is_none() && self.adv.stage == t::FINAL_STAGE {
            self.start_fade(Transition::EnterCamp);
        }
    }

    /// 앱이 부른다(`Interact::Exit`): 굴 출구로 내려간다. 길 칸은 길 지도(0323·0324 — 다음 칸이 하나뿐이어도),
    /// 보스 칸은 다음 쉼터·가장 깊은 곳.
    pub fn use_exit(&mut self) {
        if self.exit_near().is_none() || self.adv.fade.is_some() {
            return;
        }
        if self.adv.place == Place::Field {
            // 공터의 굴 입구: 그 아래는 첫 쉼터.
            self.start_fade(Transition::EnterCamp);
            return;
        }
        match self.adv.node {
            None => self.start_fade(Transition::ExitDungeon),
            Some(at) => {
                let route = self.adv.route.as_ref();
                let boss = route
                    .is_some_and(|r| matches!(r.node(at).kind, NodeKind::Boss | NodeKind::Warren));
                let last = route.is_some_and(|r| r.is_final());
                let ask_side = route.is_some_and(|r| r.leg() == crate::route::Leg::Last)
                    && self.story.side_open();
                if boss && last && ask_side {
                    self.adv.events.push(AdvEvent::AskSide);
                } else if boss && last {
                    self.adv.events.push(AdvEvent::Deepest);
                } else if boss {
                    self.start_fade(Transition::EnterCamp);
                } else {
                    self.adv.route_done = Some(at);
                    self.adv.events.push(AdvEvent::RouteOpen);
                }
            }
        }
    }

    /// 공터의 대장: 안으로 들어서면 문을 닫고 깨운다. 쓰러지면 문을 열고 보리가 돌아온다(컷씬은 앱). 낼 소리를 돌려준다.
    fn field_boss(&mut self) -> Option<sfx::Id> {
        let glade = self.adv.glade?;
        let inside = Rect::new(
            glade.x + 24.0,
            glade.y + 40.0,
            glade.w - 48.0,
            glade.h - 64.0,
        );
        match self.adv.boss {
            BossFight::Waiting if inside.contains(self.player.pos) && self.player.is_alive() => {
                self.room.set_doors_locked(true);
                for e in self.enemies.iter_mut().filter(|e| e.kind == Kind::Chief) {
                    e.asleep = false;
                    e.wake_delay = t::ROOM_WAKE_DELAY * 1.5;
                }
                self.adv.boss = BossFight::Fight;
                self.adv.events.push(AdvEvent::BossIntro);
                self.juice.feel.add_trauma(t::BOSS_INTRO_SHAKE);
                return Some(sfx::Id::WallHit);
            }
            BossFight::Fight => {
                match self.enemies.iter().find(|e| e.kind == Kind::Chief) {
                    Some(c) => self.adv.boss_last = c.pos,
                    None => {
                        // 공터에 남은 부하도 정신이 든다(흩어진다).
                        self.enemies.retain(|e| !glade.contains(e.pos));
                        self.room.set_doors_locked(false);
                        self.adv.boss = BossFight::Done;
                        // 대장 보상이 굴 입구 곁에 떨어지면 줍다가 들어가 버린다: 입구에서 떨어진 곳으로 민다(0060).
                        let mut at = self.adv.boss_last;
                        let from = at - self.adv.entrance_pos;
                        if from.length() < t::EXIT_MIN_DIST {
                            at = self.adv.entrance_pos
                                + from.normalize_or(vec2(0.0, -1.0)) * t::EXIT_MIN_DIST;
                            at.x = at.x.clamp(inside.x, inside.right());
                            at.y = at.y.clamp(inside.y, inside.bottom());
                        }
                        self.loot
                            .push(Loot::place(LootKind::RootHeart, at + vec2(0.0, 18.0)));
                        for _ in 0..t::BOSS_SEEDS {
                            self.loot.push(Loot::spawn(LootKind::Seed, at));
                        }
                        self.adv.events.push(AdvEvent::BossBeaten);
                        self.juice.toast = Some((|s| s.toast_chief, 3.0));
                        return Some(sfx::Id::Emerge);
                    }
                }
            }
            _ => {}
        }
        None
    }

    /// 쓰러져서 다시 서면 공터 싸움을 처음부터(대장은 다시 잔다, 부하는 사라진다).
    fn reset_field_boss(&mut self) {
        if self.adv.boss != BossFight::Fight {
            return;
        }
        if let Some(glade) = self.adv.glade {
            self.enemies
                .retain(|e| !glade.contains(e.pos) && e.kind != Kind::Chief);
        }
        let mut c = Enemy::new(Kind::Chief, self.adv.boss_home);
        c.asleep = true;
        self.enemies.push(c);
        self.room.set_doors_locked(false);
        self.adv.boss = BossFight::Waiting;
    }

    pub fn start_fade(&mut self, kind: Transition) {
        if self.adv.fade.is_none() {
            let from_m = self.depth_m();
            let wink = kind.descends() && !self.adv.dig_winked;
            self.adv.dig_winked |= wink;
            self.adv.fade = Some(Fade {
                kind,
                t: 0.0,
                swapped: false,
                from_m,
                to_m: self.next_depth_m(kind).unwrap_or(from_m),
                hold: if wink { t::DIG_WINK_HOLD } else { 0.0 },
                wink,
            });
        }
    }

    /// 지금 있는 곳의 깊이(m, `depth.rs`).
    pub fn depth_m(&self) -> u32 {
        match self.adv.place {
            Place::Arena | Place::Field | Place::Village | Place::Wild => 0,
            Place::Deep => depth::DEEPEST_M,
            Place::Camp => depth::camp(self.adv.stage),
            Place::Dungeon => match (self.adv.node, self.adv.route.as_ref()) {
                (Some((l, _)), Some(r)) => depth::node(r.stage, l, r.layers.len()),
                _ => depth::classic(self.adv.depth),
            },
        }
    }

    /// 전환이 닿을 곳의 깊이(미리 안다: 고른 길 칸, 다음 쉼터).
    fn next_depth_m(&self, kind: Transition) -> Option<u32> {
        match kind {
            Transition::EnterCamp => Some(depth::camp(self.adv.stage + 1)),
            Transition::EnterDeep => Some(depth::DEEPEST_M),
            Transition::EnterNode => {
                let r = self.adv.route.as_ref()?;
                let (l, _) = r.at?;
                Some(depth::node(r.stage, l, r.layers.len()))
            }
            _ => None,
        }
    }

    /// 화면을 덮는 검정(0..1). 렌더가 월드 위에 그린다. 내려가는 전환은 검정 대신 `descent`.
    pub fn fade_alpha(&self) -> f32 {
        match self.adv.fade {
            Some(f) if !f.kind.strata() => {
                let k = f.t / f.kind.half();
                if k < 1.0 {
                    k
                } else {
                    (2.0 - k).max(0.0)
                }
            }
            _ => 0.0,
        }
    }

    /// 내려가는 전환 중이면 지층 단면의 모습(0156).
    pub fn descent(&self) -> Option<Descent> {
        let f = self.adv.fade.filter(|f| f.kind.strata())?;
        let k = (f.t / (f.kind.half() * 2.0)).clamp(0.0, 1.0);
        let up = f.kind == Transition::Ascend;
        // 처음 0.2·끝 0.2 동안 월드와 섞인다. 깊이는 가운데 0.15~0.85에서 떠난 곳 → 닿을 곳.
        // 올라오기는 엔딩의 검정 다음이라 처음부터 다 덮고, 끝에서만 마을과 섞인다.
        let cover = if up {
            ((1.0 - k) / Fade::COVER_IN).clamp(0.0, 1.0)
        } else {
            (k / Fade::COVER_IN)
                .min((1.0 - k) / Fade::COVER_IN)
                .clamp(0.0, 1.0)
        };
        let m = ((k - 0.15) / 0.7).clamp(0.0, 1.0);
        let m = m * m * (3.0 - 2.0 * m);
        Some(Descent {
            depth_m: f.from_m as f32 + (f.to_m as f32 - f.from_m as f32) * m,
            cover,
            up,
            wink: f.wink,
        })
    }

    /// 엔딩 뒤 마을에 들어설 때(0204): 가장 깊은 곳에서 땅 위까지 올라오는 단면을 보이고, 끝나면 뿌리 길 곁에서 튀어나온다.
    pub fn start_ascent(&mut self) {
        self.adv.fade = Some(Fade {
            kind: Transition::Ascend,
            t: 0.0,
            swapped: true,
            from_m: depth::DEEPEST_M,
            to_m: self.depth_m(),
            hold: 0.0,
            wink: false,
        });
    }

    /// 앱이 부른다: 쓰러진 뒤 확인을 누르면 저장 지점으로(모험일 때).
    pub fn begin_respawn(&mut self) {
        self.start_fade(Transition::Respawn);
    }

    /// 쓰러진 채 런을 멈출 때(타이틀로·창 닫기, 0387): 깨어나는 전환 없이 쓰러짐을 바로 치른다 — 실뿌리 하나·길 새로 짜기·
    /// 저장 지점에서 다시 섬. 앱이 그 뒤에 이어하기를 적는다. 전에는 쓰러진 동안 이어하기를 적지 않아(`can_checkpoint`)
    /// 쓰러지기 전 글이 남았다 — 실뿌리가 풀리고, 그 글의 반딧불이 마을로 맡긴 것과 겹쳐 둘이 되었다.
    pub fn settle_fall(&mut self) {
        if self.player.is_alive() {
            return;
        }
        self.adv.fade = None;
        self.respawn_at_save();
    }

    /// 지금 런을 이어하기에 적을 수 있나(0387): 쓰러진 동안은 적지 않는다(앞의 것을 그대로 둔다).
    /// 어느 자리에서 적는지는 앱의 `flow::run_saves_here`가 본다(쉼터·굴, 지역 들판).
    pub fn can_checkpoint(&self) -> bool {
        self.player.is_alive()
    }

    fn touch_save(&mut self) -> bool {
        // 저장 지점 칸 가운데.
        let at = (self.player.pos / 16.0).floor() * 16.0 + vec2(8.0, 8.0);
        if (self.adv.save_pos - at).length() < 1.0 {
            return false;
        }
        self.adv.save_pos = at;
        self.player.heal(self.player.stats.max_hp);
        self.juice.toast = Some((|s| s.toast_save, 2.5));
        true
    }

    /// 개발 시나리오용: 어두워지는 연출 없이 바로 던전으로.
    pub fn enter_dungeon_now(&mut self) {
        self.enter_dungeon();
    }

    /// 개발 시나리오용(0147): 실타래 칸 굴(엘리트 끝방)에 바로. 뿌리 지대 = 가시 덤불, 심층 = 무너지는 천장.
    pub fn enter_tangle_now(&mut self, biome: Biome) {
        let prm = Params {
            rooms: 3,
            goal: dungeon::Goal::Pack,
            elite: true,
            ..Params::new(1)
        };
        self.adv.node = None;
        self.build_dungeon(&prm, biome);
    }

    fn enter_dungeon(&mut self) {
        let prm = Params::classic(self.adv.depth);
        let biome = if self.adv.depth == 0 {
            Biome::Roots
        } else {
            Biome::Deep
        };
        self.adv.node = None;
        self.build_dungeon(&prm, biome);
    }

    /// 길에서 고른 칸의 굴로. 쉼터에서 오면 쉼터를 맡기고, 굴에서 오면 굴만 바꾼다.
    fn enter_node(&mut self) {
        let Some((at, mut prm, biome, stage, kind)) = self.adv.route.as_ref().and_then(|r| {
            r.at.map(|at| (at, r.params(at), r.node(at).biome, r.stage, r.node(at).kind))
        }) else {
            return;
        };
        // 길의 주인(bosses.rs): 그 길 끝 칸을 지킨다 — 아직 안 돌아왔고, 이번 런에 그에게 쓰러지지 않았으면(`Story::fight`).
        // 모모가 지키는 굴에는 복선으로 방마다 시든 꽃잎이 떠돈다(0159).
        for b in &crate::bosses::ALL {
            if self.story.fight(b.kind) && stage == b.stage && kind == b.node {
                prm.boss = Some(b.kind);
                if b.petals {
                    self.juice.petals = true;
                }
            }
        }
        self.adv.node = Some(at);
        self.build_dungeon(&prm, biome);
    }

    pub(crate) fn build_dungeon(&mut self, prm: &Params, biome: Biome) {
        self.sweep_pickups();
        self.adv.seed = self.adv.seed.wrapping_add(0x9E37_79B9);
        let prm = Params { biome, ..*prm };
        let (d, room) = dungeon::generate(self.adv.seed, &prm);
        let old_room = std::mem::replace(&mut self.room, room);
        if self.adv.place != Place::Dungeon {
            self.adv.field = Some(Stash {
                room: old_room,
                enemies: std::mem::take(&mut self.enemies),
                loot: std::mem::take(&mut self.loot),
                neighbors: std::mem::take(&mut self.neighbors),
                place: self.adv.place,
                biome: self.biome,
            });
        } else {
            self.enemies.clear();
            self.loot.clear();
        }
        self.projectiles.clear();
        self.clear_fight();
        self.player.pos = d.start_pos();
        self.player.prev_pos = self.player.pos;
        self.adv.current_room = d.start;
        self.adv.dungeon = Some(d);
        self.adv.place = Place::Dungeon;
        self.adv.boss_cleared = false;
        self.adv.last_cell = None;
        self.biome = biome;
        self.place_story_in_burrow();
        self.snap_cam();
    }

    /// 마을 모습(`adv.village`)에 맞춰 막는 자리를 다시 정한다: 놓인 돌 우물은 지나갈 수 없다.
    /// 마을을 지을 때와 기록이 바뀐 뒤(`App::sync_village`)에 부른다.
    pub fn sync_village_blockers(&mut self) {
        let Some(v) = self.adv.village.as_ref() else {
            return;
        };
        let mut blockers: Vec<_> = self
            .adv
            .marks
            .iter()
            .filter_map(|(c, at)| {
                let i = crate::village::slot_decor(*c)?;
                v.decor
                    .get(i)
                    .copied()
                    .unwrap_or(false)
                    .then(|| crate::village::decor_blocker(i, *at))
                    .flatten()
            })
            .collect();
        if v.oak {
            let (x, y) = crate::garden::OAK_SPOT;
            let at = crate::map::cell_center(x as usize, y as usize);
            blockers.push(crate::village::oak_blocker(at));
        }
        self.room.set_blockers(blockers);
        // 2장 뿌리 문(0336): 기록이 문을 열었으면 칸도 튼다 — 마을을 새로 지을 때(`village`)뿐 아니라 장면 중에 열려도.
        if v.root_door {
            if let Some(g) = self.room.grid.as_mut() {
                let (x, y) = crate::wild::ROOT_DOOR;
                g.set(x, y, Cell::Floor);
            }
        }
    }

    /// 뿌리 문을 연다(프롤로그 P-3의 `Cue::RootOpen`, 건너뛰어도). 마을이 아니면 아무것도 안 한다.
    pub fn open_root_door(&mut self) {
        if let Some(v) = self.adv.village.as_mut() {
            if !v.root_door {
                self.adv.root_door_opened = Some(self.time);
            }
            v.root_door = true;
            self.sync_village_blockers();
        }
    }

    /// 보리의 갈대 피리(0273 B): 부탁을 들어준 마을에서, 보리 바로 곁(`PIPE_HEAR` 안)에 있으면 음표가 `PIPE_EVERY`번
    /// 오를 때마다 한 가락(사장 2026-11-27: 음표마다 불면 배경 음악을 방해했다 — 가까이서만, 드물게, 작게).
    /// 음표의 주기는 그림과 같다(`PIPE_RATE`, 음표가 오르는 첫 순간 = 박자 자리가 0을 지날 때).
    pub fn pipe_tick(&mut self) -> bool {
        let Some(v) = self.adv.village.as_ref() else {
            return false;
        };
        if self.adv.place != Place::Village || !v.traces[crate::quests::BORI] {
            return false;
        }
        let phase = (self.time * t::PIPE_RATE).fract();
        let wrapped = phase < self.adv.pipe_phase;
        self.adv.pipe_phase = phase;
        if wrapped {
            self.adv.pipe_count = self.adv.pipe_count.wrapping_add(1);
        }
        let wrapped = wrapped && self.adv.pipe_count.is_multiple_of(t::PIPE_EVERY);
        let near = self
            .adv
            .marks
            .iter()
            .any(|(c, at)| *c == 'b' && (self.player.pos - *at).length() <= t::PIPE_HEAR);
        wrapped && near
    }

    /// 이야기 물건을 굴에 놓는다 — 고르는 것은 굴 시드로(같은 시드 = 같은 자리), 꿈에서는 놓지 않는다.
    /// - 실의 기억(0273 A): 이번 런의 둘째 굴부터, 조각이 남았으면.
    /// - 이웃의 부탁(0273 B): 찾을 것이 남았고 그 지대의 굴이면 첫 굴부터. 실의 기억과는 다른 방에(방이 하나면 곁에).
    ///
    /// 자리는 조용한 방(쉼·보물 → 곁방 보상이 있는 싸움방 → 싸움방)의 가운데.
    fn place_story_in_burrow(&mut self) {
        if self.dream {
            return;
        }
        let memory = self.story.burrow_entered();
        let quest = self.story.quest_wants(self.biome);
        if !memory && !quest {
            return;
        }
        let Some(d) = self.adv.dungeon.as_ref() else {
            return;
        };
        use dungeon::RoomKind;
        let pick = |want: &dyn Fn(&dungeon::DRoom) -> bool| -> Vec<(i32, i32)> {
            d.rooms
                .iter()
                .filter(|r| r.at != d.start && r.kind != RoomKind::Boss && want(r))
                .map(|r| r.at)
                .collect()
        };
        let quiet = pick(&|r| matches!(r.kind, RoomKind::Rest | RoomKind::Treasure));
        let side = pick(&|r| r.kind == RoomKind::Combat && r.bounty.is_some());
        let any = pick(&|r| r.kind == RoomKind::Combat);
        let Some(list) = [quiet, side, any].into_iter().find(|l| !l.is_empty()) else {
            return;
        };
        let spot = |at: (i32, i32)| dungeon::room_rect(at).center() + vec2(0.0, 6.0);
        let mem_room = list[((self.adv.seed >> 11) % list.len() as u64) as usize];
        let mut mem_at = None;
        if memory {
            let at = self.free_story_spot(spot(mem_room), None);
            self.story.place_memory(at);
            mem_at = Some(at);
        }
        if quest {
            let rest: Vec<_> = list
                .iter()
                .copied()
                .filter(|r| !memory || *r != mem_room)
                .collect();
            let want = if rest.is_empty() {
                spot(mem_room) + vec2(-24.0, 0.0)
            } else {
                spot(rest[((self.adv.seed >> 17) % rest.len() as u64) as usize])
            };
            let at = self.free_story_spot(want, mem_at);
            self.story.place_quest(at);
        }
    }

    /// 이야기 물건을 놓을 빈자리(0327, 사장 2026-12-03 "부탁한 물건이 상자와 겹치는 경우가 있음"): 방 가운데에는 보물 상자·
    /// 부술 것·기둥이 서기도 해서, `want`에서 가까운 자리부터 둘레로 넓혀 가며 막는 것(그림 키만큼 위까지)·덤불·물·다른 이야기 물건을
    /// 피하는 첫 자리. 없으면 `want` 그대로.
    fn free_story_spot(&self, want: Vec2, other: Option<Vec2>) -> Vec2 {
        const STEP: f32 = 6.0;
        const CLEAR: f32 = 12.0;
        let room = &self.room;
        let free = |p: Vec2| {
            if room.is_solid(p, CLEAR) || room.water_at(p) {
                return false;
            }
            // 소품의 그림은 바닥 칸보다 위로 크다(상자 뚜껑·돌무더기) — 위로 늘려 본다.
            let props_clear = room.props.iter().all(|pr| {
                let r = Rect::new(pr.rect.x, pr.rect.y - 12.0, pr.rect.w, pr.rect.h + 12.0);
                let c = vec2(p.x.clamp(r.x, r.right()), p.y.clamp(r.y, r.bottom()));
                (p - c).length() >= CLEAR
            });
            props_clear
                && room
                    .thorns
                    .iter()
                    .all(|t| (*t - p).length() >= t::THORN_R + CLEAR)
                && other.is_none_or(|o| (o - p).length() >= 2.0 * CLEAR)
        };
        for ring in 0..=10 {
            let n = (ring * 8).max(1);
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let p = want + vec2(a.cos(), a.sin()) * ring as f32 * STEP;
                if free(p) {
                    return p;
                }
            }
        }
        want
    }

    /// 맡겨 둔 필드·쉼터로 돌아온다.
    pub(crate) fn restore_field(&mut self) {
        self.sweep_pickups();
        if let Some(s) = self.adv.field.take() {
            self.room = s.room;
            self.enemies = s.enemies;
            self.loot = s.loot;
            self.neighbors = s.neighbors;
            self.adv.place = s.place;
            self.biome = s.biome;
        }
        self.projectiles.clear();
        self.clear_fight();
        self.adv.dungeon = None;
        self.adv.node = None;
    }

    /// 가장 깊은 곳(0162): 굴은 버리고(맡겨 둔 쉼터는 그대로 — 실에 잠기면 거기로 돌아간다) 한 방을 짓는다.
    /// 가운데 할매, 앞쪽 반원에 매듭 셋, 플레이어는 아래 가운데. 들어서면 할매의 말(`DeepIntro`).
    fn enter_deep(&mut self) {
        self.sweep_pickups();
        self.adv.dungeon = None;
        self.adv.node = None;
        self.adv.place = Place::Deep;
        let mut room = Room::new();
        // 기본 방의 기둥 둘은 그림(소품)만 지우면 충돌 사각형이 남아 가운데에 투명벽이 생겼다(사장 2026-10-29). 둘 다 비운다.
        room.props.clear();
        room.solids.clear();
        self.room = room;
        self.enemies.clear();
        self.loot.clear();
        self.projectiles.clear();
        self.clear_fight();
        self.npc = None;
        self.neighbors.clear();
        self.biome = Biome::Deep;
        let center = vec2(t::VIEW_W / 2.0, t::WALL_TOP + 34.0);
        self.deep = Some(crate::world::Deep::new(center));
        self.player.pos = vec2(t::VIEW_W / 2.0, t::VIEW_H - 34.0);
        self.player.prev_pos = self.player.pos;
        self.player.vel = Vec2::ZERO;
        self.juice.toast = None;
        self.snap_cam();
        self.adv.events.push(AdvEvent::DeepIntro);
    }

    /// 길을 같은 시드로 다시 짠다(0165): 개발 시나리오가 쉼터에서 시작한 뒤 `warren_open`을 정했을 때.
    pub fn reroll_route(&mut self) {
        if let Some(r) = self.adv.route.as_ref() {
            let stage = r.stage;
            self.adv.route = Some(Route::generate(
                self.adv.seed,
                stage,
                self.story.warren_open(),
            ));
        }
    }

    /// 개발: 가장 깊은 곳으로 바로(전환 없이).
    pub fn enter_deep_now(&mut self) {
        self.enter_deep();
    }

    /// 다음 쉼터: 필드·굴은 버리고 쉼터를 새로 짓는다. 체력 가득, 저장 고리가 다시 설 곳, 새 길.
    fn enter_camp(&mut self) {
        self.sweep_pickups();
        self.adv.field = None;
        self.adv.dungeon = None;
        self.adv.node = None;
        self.adv.stage += 1;
        let stage = self.adv.stage;
        // 쉼터마다 지도가 다르다(0151).
        let p = crate::camp::parse(stage);
        self.room = Room::from_grid(p.grid, p.props, p.spawn_points);
        self.enemies.clear();
        self.loot.clear();
        self.projectiles.clear();
        self.clear_fight();
        self.npc = None;
        self.neighbors.clear();
        for (ch, at) in &p.marks {
            match ch {
                'K' => self.neighbors.push(Npc::standing(Who::Popo, *at)),
                'b' => self.neighbors.push(Npc::standing(Who::Bori, *at)),
                // 수수는 첫 쉼터(꽃 핀 입구 바로 아래)에만 있다(0053).
                'z' if stage == 1 => self.neighbors.push(Npc::standing(Who::Susu, *at)),
                // 숨은 자리(0151): 반딧불 한 줌과 씨앗 둘(구르지 않게 제자리에).
                '*' => {
                    for k in 0..t::CAMP_NOOK_BUGS {
                        let a = k as f32 * std::f32::consts::TAU / t::CAMP_NOOK_BUGS as f32;
                        self.loot.push(Loot::place(
                            LootKind::Glowbug,
                            *at + Vec2::from_angle(a) * 5.0,
                        ));
                    }
                    for k in 0..t::CAMP_NOOK_SEEDS {
                        self.loot.push(Loot::place(
                            LootKind::Seed,
                            *at + vec2(-4.0 + 8.0 * k as f32, 7.0),
                        ));
                    }
                }
                _ => {}
            }
        }
        self.player.pos = p.start;
        self.player.prev_pos = p.start;
        self.player.hp = self.player.stats.max_hp;
        self.adv.save_pos = self
            .room
            .grid
            .as_ref()
            .and_then(|g| g.find(Cell::Save).first().copied())
            .unwrap_or(p.start);
        self.adv.home = Place::Camp;
        self.adv.place = Place::Camp;
        self.adv.heart_sold = false;
        self.adv.seed = self.adv.seed.wrapping_add(CAMP_SEED_STEP);
        self.adv.camp_seed = self.adv.seed;
        self.adv.route_done = None;
        self.adv.route = Some(Route::generate(
            self.adv.seed,
            stage,
            self.story.warren_open(),
        ));
        self.adv.last_cell = None;
        self.adv.events.push(AdvEvent::CampArrive(stage));
        self.biome = crate::camp::biome(stage);
        self.juice.toast = Some((|s| s.toast_camp, 2.5));
        self.snap_cam();
    }

    pub(crate) fn exit_dungeon(&mut self) {
        if self.adv.boss_cleared {
            self.adv.depth += 1;
        }
        let cleared = self.cave.is_some() && self.cave_cleared();
        self.restore_field();
        self.player.pos = match self.cave.as_ref() {
            Some(c) => self.cave_stand(c.mouth),
            None => self.adv.entrance_pos + vec2(0.0, 22.0),
        };
        self.player.prev_pos = self.player.pos;
        self.leave_cave(true);
        if let Some(r) = self.adv.region.filter(|_| cleared) {
            self.adv.events.push(AdvEvent::CaveCleared(r));
        }
        self.snap_cam();
    }

    /// 이번 쓰러짐으로 실뿌리 셋째가 감긴다(0210 → 0225): 앱이 쉼터로 돌리지 않고 런을 끝낸다. 셋 = 쓰러질 수 있는 수 —
    /// 전에는 "셋이 다 감긴 뒤 또"라 넷째에야 끝나 셋이라는 표시와 어긋났다(사장 피드백 2026-10-28).
    /// 도움 모드·쉼터 전(필드)은 끝없이 깨어난다.
    pub fn run_over(&self) -> bool {
        !self.assist && self.adv.home == Place::Camp && self.adv.falls + 1 >= self.run_lives()
    }

    /// 이번 런의 실뿌리 수: 기본 셋 + 큰 나무 "실뿌리 하나 더"(0246).
    pub fn run_lives(&self) -> u32 {
        t::RUN_LIVES + self.player.stats.lives
    }

    /// 실뿌리를 셀 때인가(쉼터를 지난 런, 도움 모드 아님). HUD가 셋을 그린다.
    pub fn strands_shown(&self) -> bool {
        !self.assist && self.adv.home == Place::Camp
    }

    pub(crate) fn respawn_at_save(&mut self) {
        // 길의 주인에게 쓰러져도 주인은 남는다(0210). 포포의 응원도 주인을 건너뛰게 하지 않는다(0256 — 이야기가 주인을 이겨야 나아간다).
        let strand = self.strands_shown();
        self.clear_fight();
        self.adv.fight = None;
        if self.adv.place == Place::Deep {
            // 실에 잠겼다(0162): 맡겨 둔 쉼터로 돌아간다. 매듭은 다음에 다시.
            self.deep = None;
            // 잠드는 장면(0163)이 남긴 어둠·침묵을 걷는다.
            self.juice.gloom.amount = 0.0;
            self.juice.hush = false;
            self.juice.boss_card = None;
            self.restore_field();
        }
        if self.adv.place == Place::Dungeon {
            self.restore_field();
            self.leave_cave(false);
        }
        if self.adv.place == Place::Field {
            self.reset_field_boss();
        }
        let wild = self.adv.place == Place::Wild;
        if self.adv.home == Place::Camp {
            // 길은 새로 짠다(같은 쉼터에서 다시 고른다).
            let stage = self.adv.stage;
            self.adv.seed = self.adv.seed.wrapping_add(0x7F4A_7C15);
            self.adv.camp_seed = self.adv.seed;
            self.adv.route_done = None;
            self.adv.route = Some(Route::generate(
                self.adv.seed,
                stage,
                self.story.warren_open(),
            ));
        }
        self.player.revive();
        self.player.hp = self.player.stats.max_hp;
        self.player.pos = self.adv.save_pos;
        self.player.prev_pos = self.player.pos;
        if wild {
            // 허공에 가라앉다 쓰러졌으면 그 가라앉기는 끝났다(0390): 쉰 자리에서 깬 뒤 밑동으로 떨어지지 않게.
            self.air_fall = None;
            self.wild_respawn();
        }
        self.cave_woke();
        // 들고 있던 반딧불·씨앗은 그대로(0259, 사장 "런을 끝내기 전에 모인 재화가 없어지는 게 불합리") — 쓰러짐의 대가는
        // 실뿌리(0210 A)와 지나온 굴·길(길을 새로 짠다)이다. 0210 C(맡기지 않은 반딧불은 다 잃는다)는 걷었다.
        self.adv.events.push(AdvEvent::Woke);
        if strand {
            self.adv.falls += 1;
        }
        self.juice.toast = Some(if self.assist {
            (|s| s.toast_respawn, 2.5)
        } else if !strand {
            (|s| s.toast_fall, 3.0)
        } else if self.adv.falls + 1 >= self.run_lives() {
            (|s| s.toast_fall_last, 4.0)
        } else {
            (|s| s.toast_fall_root, 3.5)
        });
        self.snap_cam();
    }

    /// 싸움 중이라 곁의 일(읽기·야영 물건)을 공격 버튼에 주지 않는가(3차 QA, 0390): `fighting`이거나, 깨어난 적이
    /// 쫓아올 거리(`ENEMY_AGGRO_RADIUS`) 안에 있다 — 들판의 적은 방에 갇히지 않아 `fighting`이 모른다.
    pub fn threatened(&self) -> bool {
        let p = self.player.pos;
        self.fighting()
            || self
                .enemies
                .iter()
                .any(|e| e.alive && !e.asleep && e.pos.distance(p) < t::ENEMY_AGGRO_RADIUS)
    }

    /// 싸움 한가운데인가: 문이 잠긴 방이거나, 열린 싸움방(0321)의 적에게 쫓기고 있다. 이어하기 저장은 이때를 피한다.
    pub fn fighting(&self) -> bool {
        self.room.doors_locked()
            || self.adv.dungeon.as_ref().is_some_and(Dungeon::chasing)
            || self.guard.as_ref().is_some_and(crate::wild::Guard::live)
            || self.keeper_awake()
    }

    /// 던전: 방이 바뀌면 들르고, 전투방이면 안에 들어선 순간 잠그고 적을 깨운다. 다 잡으면 열고 보상.
    fn dungeon_rooms(&mut self) {
        if self.room.doors_locked() {
            self.fight_tick();
        } else {
            self.adv.fight = None;
        }
        let at = dungeon::room_at(self.player.pos);
        let nest = self.node_kind() == Some(NodeKind::Nest);
        let burrow_ok = self.burrow_opens();
        let Some(d) = self.adv.dungeon.as_mut() else {
            return;
        };
        if at != self.adv.current_room && d.room(at).is_some() {
            self.adv.current_room = at;
            // 저장 경계(0265): 잠긴 싸움 한가운데가 아니라 방과 방 사이. 열린 싸움(0321)에 쫓기는 동안도 싸움 한가운데다.
            if !self.room.doors_locked() && !d.chasing() {
                self.adv.events.push(AdvEvent::RoomEntered);
            }
        }
        let goal = d.goal;
        let named = d.boss;
        let chased = d.chasing();
        // 넓은 방(0244·0320): 벽을 튼 칸들은 함께 들르고, 그 칸들의 적도 함께 깨어나며, 함께 비워진다.
        let cells = d.group(self.adv.current_room);
        let mates: Vec<(i32, i32)> = cells.iter().copied().skip(1).collect();
        let hall_inside = d.inside(self.adv.current_room, self.player.pos);
        let mut mate_enemies = Vec::new();
        let mut mate_reserves = Vec::new();
        for m in &mates {
            let Some(p) = d.room_mut(*m) else { continue };
            p.visited = true;
            if !p.cleared && !self.room.doors_locked() && hall_inside {
                mate_enemies.append(&mut p.enemies);
                mate_reserves.append(&mut p.reserve);
            }
        }
        if let Some(m) = self
            .enemies
            .iter()
            .find(|e| matches!(e.kind, Kind::Momo | Kind::Doto | Kind::Kongi | Kind::Mumu))
        {
            self.adv.boss_last = m.pos;
        }
        let Some(room) = d.room_mut(self.adv.current_room) else {
            return;
        };
        if !room.visited {
            room.visited = true;
            let c = room.rect().center();
            let spring = room.kind == RoomKind::Rest && goal == Goal::Spring;
            if spring {
                // 길의 샘(0159): 방 가운데에 샘이 있고, 발을 담가야 회복한다(`spring_tick`). 전엔 들어서면 바로였다.
                self.spring = Some(Spring {
                    pos: c,
                    drunk: false,
                });
            }
            // 통로 방(0318): 쉼 자리(가운데 굽이)에 반딧불 몇 마리가 떠 있다 — 싸움 없는 길에도 찾을 것 하나.
            if let Some(nook) = room.nook {
                for k in 0..t::PASSAGE_GLOWBUGS {
                    let side = k as f32 - (t::PASSAGE_GLOWBUGS - 1) as f32 / 2.0;
                    self.loot.push(Loot::place(
                        LootKind::Glowbug,
                        nook + vec2(side * 14.0, 0.0),
                    ));
                }
            }
            if room.kind == RoomKind::Rest {
                // 산딸기는 방 가운데(샘이 있으면 샘 아래)에 놓는다(굴러가지 않으니 묶을 필요 없음).
                let dy = if spring { 24.0 } else { 8.0 };
                for k in 0..3 {
                    self.loot.push(Loot::place(
                        LootKind::Berry,
                        c + vec2(-20.0 + k as f32 * 20.0, dy),
                    ));
                }
            }
        }
        let fights = matches!(room.kind, RoomKind::Combat | RoomKind::Boss);
        // 매복(0257): 빈 방처럼 보이다가 가운데쯤 와야 잠긴다. 다른 방은 안에 들어서면.
        let trigger = if room.encounter == Encounter::Ambush {
            (self.player.pos - room.interior().center()).length() < t::AMBUSH_TRIGGER
        } else {
            hall_inside
        };
        // 잠기지 않는 싸움(0321): 열린 싸움방은 문을 잠그지 않고 깨우기만 한다 — 그 적은 문을 넘어 쫓아온다(`Enemy::home`).
        let open = room.open;
        let mut locked_now = false;
        if fights && !room.cleared && !(open && room.woke) && !self.room.doors_locked() && trigger {
            if open {
                room.woke = true;
            } else {
                self.room.set_doors_locked(true);
                locked_now = true;
            }
            let home = open.then_some(room.at);
            let elite = room.elite;
            let interior = room.interior();
            let encounter = room.encounter;
            let entry = room.entry;
            let mut wake = std::mem::take(&mut room.enemies);
            wake.extend(mate_enemies);
            let mut reserve = std::mem::take(&mut room.reserve);
            reserve.extend(mate_reserves);
            for (n, (kind, pos)) in wake.into_iter().enumerate() {
                for off in crate::species::pack_offsets(kind) {
                    let mut e = Enemy::new(kind, pos + off);
                    arrive(&mut e, entry);
                    e.home = home;
                    if elite && n == 0 {
                        e.make_elite();
                    }
                    // 길의 주인(bosses.rs)이면 자리를 적고 앱에 알린다(만남 장면). 자리 차림은 주인마다.
                    if crate::bosses::of(kind).is_some() {
                        if kind == Kind::Momo {
                            e.level = self.story.momo_wins().saturating_add(1);
                        }
                        if kind == Kind::Clover {
                            // 아기들의 고치 둘은 방 위쪽 가운데(0165). 토끼풀은 그 앞을 지킨다.
                            let c = vec2(interior.center().x, interior.y + 22.0);
                            self.hazards.place_cocoons(c);
                            e.guard = Some(c);
                        }
                        self.adv.boss_last = e.pos;
                        self.adv.events.push(AdvEvent::KeeperIntro(kind));
                    }
                    self.enemies.push(e);
                }
            }
            // 물결·버티기(0257): 남은 무리를 들고, 무엇이 오는지 한 줄로 알린다.
            self.adv.fight = match encounter {
                Encounter::Waves | Encounter::Hold if !reserve.is_empty() => {
                    let hold = encounter == Encounter::Hold;
                    if hold {
                        // 넓은 방이면 칸들의 솟아날 줄을 하나로.
                        let all: Vec<(Kind, Vec2)> = reserve.drain(..).flatten().collect();
                        reserve.push(all);
                    }
                    Some(Fight {
                        kind: encounter,
                        total: reserve.len() + 1,
                        waves: reserve,
                        left: if hold { t::HOLD_TIME } else { 0.0 },
                        spawn_cd: t::HOLD_SPAWN_EVERY,
                        next: 0,
                    })
                }
                _ => None,
            };
            // 열린 싸움(0321)은 알림 없이: 문이 안 닫히는 것이 곧 설명이다(0323, 사장 "굳이 설명을 보여줄 필요없음").
            self.juice.toast = match encounter {
                Encounter::Waves => Some((|s| s.enc_waves, 2.5)),
                Encounter::Ambush => Some((|s| s.enc_ambush, 2.0)),
                Encounter::Hold => Some((|s| s.enc_hold, 3.0)),
                Encounter::Clear => self.juice.toast.take(),
            };
            if !open {
                self.juice.audio.play(sfx::Id::WallHit);
                self.juice.feel.add_trauma(t::ENCOUNTER_SHAKE);
            }
        }
        let mut gift_at = None;
        let mut burrow_at = None;
        let mut hall_cleared = false;
        let mut bounty = None;
        let held = self.adv.fight.as_ref().is_some_and(Fight::holds);
        // 잠긴 싸움은 **이 방 안에 있는 적**으로 센다(0321): 열린 싸움방에서 쫓아오다 문 밖에 남은 적은 이 싸움이 아니다.
        let fighters = self
            .enemies
            .iter()
            .filter(|e| cells.contains(&dungeon::room_at(e.pos)))
            .count();
        if self.room.doors_locked() && fighters == 0 && !held {
            self.room.set_doors_locked(false);
            self.adv.fight = None;
            room.cleared = true;
            // 저장 경계(0265)는 싸움이 다 끝난 자리: 문 밖에 쫓던 적(0321)이 남아 있으면 그 방까지 비운 뒤에.
            if !chased {
                self.adv.events.push(AdvEvent::RoomCleared);
            }
            hall_cleared = true;
            bounty = room.bounty.take().map(|b| (b, room.interior()));
            self.juice.audio.play(sfx::Id::Emerge);
            if room.kind == RoomKind::Boss {
                // 보상은 마지막으로 쓰러진 자리(플레이어 곁)에, 출구는 거기와 플레이어에서 떨어진 바닥 칸에.
                // 예전엔 출구가 방 한가운데라, 가운데서 끝내면 서 있던 칸이 곧 출구가 되어 보상을 못 줍고 나갔다(0060).
                let inside = room.interior();
                let at = vec2(
                    self.adv
                        .last_kill
                        .x
                        .clamp(inside.x + 8.0, inside.right() - 8.0),
                    self.adv
                        .last_kill
                        .y
                        .clamp(inside.y + 8.0, inside.bottom() - 8.0),
                );
                let (ex, ey) = exit_cell(
                    &self.room,
                    inside,
                    room.rect().center(),
                    &[at, self.player.pos],
                );
                if let Some(g) = self.room.grid.as_mut() {
                    g.set(ex, ey, Cell::Exit);
                }
                // 출구가 열린다(0159): 흙이 꺼지며 흙덩이가 튀고 빛 고리. 화면 밖이면 HUD 표시가 가리킨다.
                let ep = vec2(ex as f32 * 16.0 + 8.0, ey as f32 * 16.0 + 8.0);
                self.exit_at = Some(ep);
                self.exit_age = 0.0;
                self.juice
                    .fx
                    .push(ring(ep, 4.0, 24.0, 0.5, Color::new(1.0, 0.92, 0.6, 1.0)));
                clods(&mut self.juice.fx, ep, 10, DIRT, 70.0);
                puff(&mut self.juice.fx, ep, 3, self.biome.dust(), 7.0, 0.5);
                // 언덕 굴의 끝방(숨은 길, 0453): 나가는 구멍과 떨어진 바닥에 물구멍이 하나 더 열린다.
                if burrow_ok {
                    let (bx, by) = exit_cell(
                        &self.room,
                        inside,
                        room.rect().center(),
                        &[at, self.player.pos, ep],
                    );
                    burrow_at = Some(vec2(bx as f32 * 16.0 + 8.0, by as f32 * 16.0 + 8.0));
                }
                if goal == Goal::Boss {
                    self.loot.push(Loot::place(LootKind::RootHeart, at));
                    for _ in 0..t::BOSS_SEEDS {
                        self.loot.push(Loot::spawn(LootKind::Seed, at));
                    }
                    self.adv.boss_cleared = true;
                    // 길의 주인을 이겼다: 장면·기록은 앱(모모는 달아나거나 돌아오고, 도토는 기억해 내고, 콩이는 문을 열고, 토끼풀은 고치가 풀린다).
                    if let Some(k) = named.filter(|k| crate::bosses::of(*k).is_some()) {
                        self.adv.events.push(AdvEvent::KeeperBeaten(k));
                    } else {
                        self.juice.toast = Some((|s| s.toast_boss, 3.0));
                    }
                } else {
                    for _ in 0..t::PACK_SEEDS {
                        self.loot.push(Loot::spawn(LootKind::Seed, at));
                    }
                    // 둥지 칸(0252, 사장 "둥지는 확정"): 끝 무리를 다 잡으면 쥬시 지렁이 하나. 처치 드롭은 1%로 줄였다.
                    if nest {
                        self.loot.push(Loot::spawn(LootKind::Worm, at));
                    }
                    self.juice.toast = Some((|s| s.toast_goal, 2.5));
                    // 실타래 칸(0147): 엘리트를 풀어 주면 상자처럼 장신구 하나(다 있으면 반딧불).
                    if room.elite {
                        gift_at = Some(at);
                    }
                }
            }
        }
        if let Some(p) = burrow_at {
            self.open_burrow(p);
        }
        if hall_cleared {
            for m in &mates {
                let Some(p) = self.adv.dungeon.as_mut().and_then(|d| d.room_mut(*m)) else {
                    continue;
                };
                p.cleared = true;
                bounty = bounty.or(p.bounty.take().map(|b| (b, p.interior())));
            }
        }
        if let Some((b, inside)) = bounty {
            let at = vec2(
                self.adv
                    .last_kill
                    .x
                    .clamp(inside.x + 8.0, inside.right() - 8.0),
                self.adv
                    .last_kill
                    .y
                    .clamp(inside.y + 8.0, inside.bottom() - 8.0),
            );
            self.pay_bounty(b, at);
        }
        if let Some(at) = gift_at {
            self.charm_gift(at);
        }
        if locked_now {
            self.unstick_from_doors();
        }
        self.open_rooms_tick();
    }

    /// 문이 잠기는 순간 문턱에 서 있던 적(0321, 열린 싸움방에서 쫓아오던 것)을 제 쪽 방의 가장 가까운 바닥 칸으로 옮긴다 —
    /// 잠긴 문에 끼어 벽 속에 남으면 그 싸움을 끝낼 수 없다.
    fn unstick_from_doors(&mut self) {
        let Some(g) = self.room.grid.as_ref() else {
            return;
        };
        let floor = |x: i32, y: i32| !matches!(g.get_i(x, y), Cell::Wall | Cell::Door);
        for e in &mut self.enemies {
            let (cx, cy) = (
                (e.pos.x / 16.0).floor() as i32,
                (e.pos.y / 16.0).floor() as i32,
            );
            if floor(cx, cy) {
                continue;
            }
            let home = dungeon::room_at(e.pos);
            let spot = |x: i32, y: i32| vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
            let near = (-3..=3)
                .flat_map(|dy| (-3..=3).map(move |dx| (cx + dx, cy + dy)))
                .filter(|(x, y)| floor(*x, *y))
                .map(|(x, y)| spot(x, y))
                // 제 쪽 방의 칸을 먼저(문턱의 어느 쪽에 서 있었나), 그다음 가까운 칸.
                .min_by(|a, b| {
                    let key = |p: &Vec2| {
                        let away = if dungeon::room_at(*p) == home {
                            0.0
                        } else {
                            1000.0
                        };
                        away + (*p - e.pos).length()
                    };
                    key(a).total_cmp(&key(b))
                });
            if let Some(p) = near {
                e.pos = p;
                e.prev_pos = p;
            }
        }
    }

    /// 잠기지 않는 싸움(0321): 열린 싸움방에서 깨어난 적이 다 쓰러지면 — 어느 방에서 쓰러졌든 — 그 방이 비워진다.
    /// 곁방 보상은 마지막으로 쓰러진 자리(그 자리의 방 안쪽)에.
    fn open_rooms_tick(&mut self) {
        // 잠긴 싸움 한가운데에서는 비우지 않는다(저장 경계 0265) — 문이 열린 다음 틱에.
        if self.room.doors_locked() {
            return;
        }
        let Some(d) = self.adv.dungeon.as_mut() else {
            return;
        };
        let mut done = Vec::new();
        for r in d
            .rooms
            .iter_mut()
            .filter(|r| r.open && r.woke && !r.cleared)
        {
            if self.enemies.iter().any(|e| e.home == Some(r.at)) {
                continue;
            }
            r.cleared = true;
            done.push((r.bounty.take(), r.interior()));
        }
        let last = self.adv.last_kill;
        let fell_in = d.room(dungeon::room_at(last)).map(dungeon::DRoom::interior);
        for (bounty, own) in done {
            self.adv.events.push(AdvEvent::RoomCleared);
            self.juice.audio.play(sfx::Id::Emerge);
            if let Some(b) = bounty {
                let inside = fell_in.unwrap_or(own);
                let at = vec2(
                    last.x.clamp(inside.x + 8.0, inside.right() - 8.0),
                    last.y.clamp(inside.y + 8.0, inside.bottom() - 8.0),
                );
                self.pay_bounty(b, at);
            }
        }
    }

    /// 잠긴 방의 물결·버티기(0257): 물결은 남은 적이 줄면 다음 무리가 솟고, 버티기는 시간 동안 솟다가
    /// 다 되면 남은 것이 무너지는 흙에 흩어진다(아무것도 떨어뜨리지 않는다).
    fn fight_tick(&mut self) {
        // 이 방 안의 적만 센다(0321): 문 밖에 남은 쫓던 적 때문에 다음 물결이 막히지 않게.
        let cells = self
            .adv
            .dungeon
            .as_ref()
            .map(|d| d.group(self.adv.current_room))
            .unwrap_or_default();
        let here = |e: &Enemy| cells.contains(&dungeon::room_at(e.pos));
        let alive = self.enemies.iter().filter(|e| e.alive && here(e)).count();
        let Some(f) = self.adv.fight.as_mut() else {
            return;
        };
        let mut spawn = Vec::new();
        let mut crumble = false;
        match f.kind {
            Encounter::Waves if alive <= t::WAVE_NEXT_AT && !f.waves.is_empty() => {
                spawn = f.waves.remove(0);
                self.juice.toast = Some((|s| s.enc_wave_next, 2.0));
            }
            Encounter::Hold => {
                f.left -= t::TICK_DT;
                f.spawn_cd -= t::TICK_DT;
                let pool = f.waves.first().map_or(&[][..], Vec::as_slice);
                if f.left <= 0.0 {
                    crumble = alive > 0;
                    f.left = 0.0;
                } else if alive < t::HOLD_ALIVE && f.spawn_cd <= 0.0 && f.next < pool.len() {
                    spawn.push(pool[f.next]);
                    f.next += 1;
                    f.spawn_cd = t::HOLD_SPAWN_EVERY;
                }
            }
            _ => {}
        }
        for (kind, pos) in spawn {
            for off in crate::species::pack_offsets(kind) {
                let mut e = Enemy::new(kind, pos + off);
                arrive(&mut e, crate::enemy::Entry::Burrow);
                self.enemies.push(e);
            }
        }
        if crumble {
            // 버텼다: 굴이 무너지며 남은 무리는 흙에 묻혀 흩어진다.
            let (buried, outside): (Vec<Enemy>, Vec<Enemy>) = std::mem::take(&mut self.enemies)
                .into_iter()
                .partition(here);
            self.enemies = outside;
            for e in buried {
                clods(&mut self.juice.fx, e.pos, 6, DIRT, 60.0);
                puff(&mut self.juice.fx, e.pos, 2, self.biome.dust(), 8.0, 0.5);
            }
            self.juice.audio.play(sfx::Id::WallHit);
            self.juice.feel.add_trauma(t::HOLD_BURY_SHAKE);
            self.juice.toast = Some((|s| s.enc_hold_done, 2.5));
        }
    }

    /// 곁방 보상(0257): 문 위 표지로 보이던 것을 방을 비운 자리에.
    fn pay_bounty(&mut self, b: Bounty, at: Vec2) {
        match b {
            Bounty::Seeds => {
                for _ in 0..t::BOUNTY_SEEDS {
                    self.push_loot(Loot::spawn(LootKind::Seed, at));
                }
            }
            Bounty::Glowbugs => {
                for _ in 0..t::BOUNTY_GLOWBUGS {
                    self.push_loot(Loot::spawn(LootKind::Glowbug, at));
                }
            }
            Bounty::Berry => self.push_loot(Loot::place(LootKind::Berry, at)),
            Bounty::Gift => self.chest_gift(true, at),
        }
        self.juice.audio.play(sfx::Id::Chest);
        self.juice
            .fx
            .push(ring(at, 3.0, 18.0, 0.4, Color::new(1.0, 0.92, 0.6, 1.0)));
    }

    /// 보물 상자를 연다(앱이 확인 버튼으로 부른다, `Interact::Chest`) → 씨앗 한 줌 + 아직 없는 장신구 하나(다 있으면 반딧불).
    pub fn open_chest(&mut self, i: usize) {
        let gear = rand::gen_range(0.0, 1.0) < t::CHEST_GEAR;
        self.open_chest_as(i, gear);
    }

    /// `open_chest`의 굴림을 밖에서 정한 판(시험이 둘 다 본다).
    fn open_chest_as(&mut self, i: usize, gear: bool) {
        if !self
            .room
            .props
            .get(i)
            .is_some_and(|p| matches!(p.kind, PropKind::Chest { opened: false }))
        {
            return;
        }
        self.room.open_chest(i);
        self.juice.audio.play(sfx::Id::Chest);
        let at = self.room.props[i].rect.center();
        // 상자가 열리면 반짝임 셋(0081).
        for (k, d) in [vec2(-5.0, -8.0), vec2(4.0, -11.0), vec2(7.0, -5.0)]
            .into_iter()
            .enumerate()
        {
            self.juice.fx.push(crate::world::Fx {
                pos: at + d,
                vel: vec2(0.0, -8.0),
                time: -0.08 * k as f32,
                dur: 0.45,
                kind: crate::world::FxKind::Glint {
                    color: Color::new(1.0, 0.92, 0.55, 1.0),
                },
            });
        }
        for _ in 0..rand::gen_range(t::CHEST_SEEDS.0, t::CHEST_SEEDS.1 + 1) {
            self.push_loot(Loot::spawn(LootKind::Seed, at));
        }
        self.stats.chests += 1;
        // 물건은 상자 앞(아래)에 떨어진다 — 상자 칸은 막혀 있다.
        self.chest_gift(gear, at + vec2(0.0, 16.0));
        self.juice.audio.play(sfx::Id::Emerge);
    }

    /// 지금 들어와 있는 길 지도 칸의 종류(길의 굴이 아니면 None).
    fn node_kind(&self) -> Option<NodeKind> {
        let (at, r) = (self.adv.node?, self.adv.route.as_ref()?);
        Some(r.node(at).kind)
    }

    /// 상자의 물건(0251, 사장 "상자에서 반딧불 90%, 10%가 무기 또는 장신구, 단 해당 무기가 있으면 장신구"):
    /// `gear`면 아직 없는 길 무기 → 없으면 아직 없는 장신구 → 그것도 없으면 반딧불. 아니면 반딧불 한 줌.
    /// 장신구가 확정으로 나오는 곳은 실타래 엘리트 하나와 가게(0250).
    fn chest_gift(&mut self, gear: bool, at: Vec2) {
        if gear && !self.inv.road_weapons.is_empty() {
            let w = self.inv.road_weapons.remove(0);
            self.drop_gift(Gift::Weapon(w), crate::equipment::WEAPONS[w].color, at);
        } else if gear && !self.missing_charms().is_empty() {
            self.charm_gift(at);
        } else {
            for _ in 0..t::CHEST_GLOWBUGS {
                self.push_loot(Loot::spawn(LootKind::Glowbug, at));
            }
        }
    }

    /// 장소를 떠날 때 바닥에 두고 간 장신구·무기는 가방으로 — 잃지 않게(장신구는 떨어질 때 이미 "얻은 것"으로 적힌다).
    fn sweep_pickups(&mut self) {
        let left: Vec<Gift> = self.pickups.drain(..).map(|p| p.item).collect();
        self.inv.gifts.extend(left);
    }

    /// 이 런에서 아직 얻지 않은 장신구(캐릭터에 맞는 것만 든 `charm_pool`에서).
    fn missing_charms(&self) -> Vec<usize> {
        self.inv
            .charm_pool
            .iter()
            .copied()
            .filter(|c| !self.inv.charms_found.contains(c))
            .collect()
    }

    /// 장신구 하나를 `at`에 떨어뜨린다: 빛 고리와 반짝임. 방 안쪽에 묶는다(문 칸·벽 너머로 가지 않게).
    fn drop_charm(&mut self, c: usize, at: Vec2) {
        self.drop_gift(Gift::Charm(c), crate::equipment::CHARMS[c].color, at);
    }

    /// 무기·장신구 하나를 `at`에 떨어뜨린다(0246: 무기도 바닥에).
    fn drop_gift(&mut self, item: Gift, color: Color, at: Vec2) {
        let at = match self.loot_bounds(at) {
            Some(b) => vec2(
                at.x.clamp(b.x + 8.0, b.right() - 8.0),
                at.y.clamp(b.y + 8.0, b.bottom() - 8.0),
            ),
            None => at,
        };
        self.pickups.push(crate::world::Pickup::new(at, item));
        self.juice.fx.push(ring(at, 4.0, 22.0, 0.45, color));
        self.juice.audio.play(sfx::Id::Chest);
    }

    /// 아직 없는 장신구 하나(다 있으면 반딧불 한 줌). 상자·실타래 끝방(0147).
    fn charm_gift(&mut self, at: Vec2) {
        let missing = self.missing_charms();
        if missing.is_empty() {
            for _ in 0..12 {
                self.push_loot(Loot::spawn(LootKind::Glowbug, at));
            }
        } else {
            // 바닥에 떨어뜨린다(사장 2026-10-29): 가방에 바로 넣지 않고 눈앞에 떨어져 주워야 얻는다.
            let c = missing[rand::gen_range(0, missing.len())];
            self.inv.charms_found.push(c);
            self.drop_charm(c, at);
        }
    }

    /// `at`에 떨어진 것이 굴러갈 수 있는 곳: 던전이면 그 방의 안쪽(벽 칸과 문 칸을 뺀 곳), 그 밖은 제한 없음.
    /// ㄱ자 방(0320)은 떨어진 칸과 벽을 튼 이웃까지 — 빈 모서리 칸으로 가지 않는다.
    pub fn loot_bounds(&self, at: Vec2) -> Option<Rect> {
        match (self.adv.place, &self.adv.dungeon) {
            (Place::Dungeon, Some(d)) => {
                let r = d.hold(at);
                Some(Rect::new(r.x + 22.0, r.y + 38.0, r.w - 44.0, r.h - 60.0))
            }
            _ => None,
        }
    }

    pub fn push_loot(&mut self, l: Loot) {
        let b = self.loot_bounds(l.pos);
        self.loot.push(l.within(b));
    }

    /// 카메라가 머무는 사각형.
    pub fn cam_bounds(&self) -> Rect {
        match self.adv.place {
            Place::Arena | Place::Deep => Rect::new(0.0, 0.0, t::VIEW_W, t::VIEW_H),
            Place::Field => match (self.adv.boss, self.adv.glade) {
                // 대장과 싸우는 동안은 공터를 한 방처럼 보여 준다.
                (BossFight::Fight, Some(g)) => g,
                _ => self.room.inner,
            },
            Place::Camp | Place::Village | Place::Wild => self.room.inner,
            // 싸우는 동안만 방에 꼭 묶는다(0313, 사장 2026-12-02 "각 스테이지가 따로따로 방처럼"): 문이 열려 있으면 문이 난 쪽으로
            // 조금 넘겨다본다 — 걸어가는 동안 다음 방이 미리 보여, 방이 "화면 한 장"으로 끊기지 않는다.
            Place::Dungeon if self.room.doors_locked() => self.dungeon_area(),
            Place::Dungeon => match &self.adv.dungeon {
                Some(d) => d.peek_area(self.adv.current_room),
                None => self.dungeon_area(),
            },
        }
    }

    /// 지금 방이 차지하는 사각형(넓은 방이면 칸들을 감싼 것, 0244·0320).
    fn dungeon_area(&self) -> Rect {
        match &self.adv.dungeon {
            Some(d) => d.area(self.adv.current_room),
            None => dungeon::room_rect(self.adv.current_room),
        }
    }

    fn cam_target(&self) -> Vec2 {
        let b = self.cam_bounds();
        let view = crate::view::size();
        let want = self.adv.cam_hold.unwrap_or(self.player.pos) - view / 2.0;
        let axis = |w: f32, lo: f32, size: f32, v: f32| {
            if size <= w {
                lo + (size - w) / 2.0
            } else {
                v.clamp(lo, lo + size - w)
            }
        };
        let p = vec2(
            axis(view.x, b.x, b.w, want.x),
            axis(view.y, b.y, b.h, want.y),
        );
        // ㄱ자 방(0320): 감싼 사각형의 빈 모서리 칸은 비스듬히 비켜 간다.
        let notch = match (self.adv.place, &self.adv.dungeon) {
            (Place::Dungeon, Some(d)) => d.notch(self.adv.current_room),
            _ => None,
        };
        match notch {
            Some(n) => dungeon::skirt(p, view, b, n),
            None => p,
        }
    }

    fn update_cam(&mut self) {
        self.adv.prev_cam = self.adv.cam;
        let target = self.cam_target();
        let k = 1.0 - (-t::CAM_FOLLOW * t::TICK_DT).exp();
        self.adv.cam += (target - self.adv.cam) * k;
        if (target - self.adv.cam).length() < 0.25 {
            self.adv.cam = target;
        }
    }

    pub fn snap_cam(&mut self) {
        self.adv.cam = self.cam_target();
        self.adv.prev_cam = self.adv.cam;
    }

    /// `focus`를 가운데에 둔 카메라 왼쪽 위(장소 경계 안으로, 0159 컷씬 팬).
    pub fn cam_at(&mut self, focus: Vec2) -> Vec2 {
        let hold = self.adv.cam_hold.replace(focus);
        let c = self.cam_target();
        self.adv.cam_hold = hold;
        c
    }
}

/// 방에 나타나는 방법대로 적을 세운다(0257): 그 자리에서 깨기는 예전 `ROOM_WAKE_DELAY`, 솟기·떨어지기는 그 시간.
fn arrive(e: &mut Enemy, entry: crate::enemy::Entry) {
    use crate::enemy::Entry;
    match entry {
        Entry::Wake => e.wake_delay = t::ROOM_WAKE_DELAY,
        Entry::Burrow => e.arrive(entry, t::BURROW_ARRIVE),
        Entry::Drop => e.arrive(entry, t::DROP_ARRIVE),
    }
}

/// 끝방 출구 칸: 방 안쪽의 막히지 않은 바닥 칸 가운데, `avoid`의 모든 점에서 `EXIT_MIN_DIST` 넘게 떨어진 칸 중
/// 방 가운데에 가장 가까운 칸. 그런 칸이 없으면(좁은 방) 가장 멀리 떨어진 칸(0060).
fn exit_cell(
    room: &crate::room::Room,
    inside: Rect,
    center: Vec2,
    avoid: &[Vec2],
) -> (usize, usize) {
    let Some(g) = room.grid.as_ref() else {
        return ((center.x / 16.0) as usize, (center.y / 16.0) as usize);
    };
    let far = |p: Vec2| {
        avoid
            .iter()
            .map(|a| (*a - p).length())
            .fold(f32::MAX, f32::min)
    };
    let mut best: Option<((usize, usize), f32)> = None;
    let mut fallback: Option<((usize, usize), f32)> = None;
    let (x0, x1) = ((inside.x / 16.0) as usize, (inside.right() / 16.0) as usize);
    let (y0, y1) = (
        (inside.y / 16.0) as usize,
        (inside.bottom() / 16.0) as usize,
    );
    for y in y0..y1.min(g.h) {
        for x in x0..x1.min(g.w) {
            let p = vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
            if g.get(x, y) != Cell::Floor || !inside.contains(p) || room.is_solid(p, 7.0) {
                continue;
            }
            let d = far(p);
            if d >= t::EXIT_MIN_DIST {
                let c = (p - center).length();
                if best.is_none_or(|(_, b)| c < b) {
                    best = Some(((x, y), c));
                }
            } else if fallback.is_none_or(|(_, f)| d > f) {
                fallback = Some(((x, y), d));
            }
        }
    }
    best.or(fallback)
        .map(|(c, _)| c)
        .unwrap_or(((center.x / 16.0) as usize, (center.y / 16.0) as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 마을 길 지도(0259): 마을에서 미리 본 길과 새 런이 세운 첫 쉼터의 길이 같고, 고른 칸의 굴로 곧장 내려간다.
    /// 첫 쉼터는 보이지 않게 집이 된다(쓰러지면 거기서 깬다). 단면은 마을(0 m)에서 시작해 처음부터 다 덮여 있다.
    #[test]
    fn village_route_descends_straight_into_the_picked_burrow() {
        let mut v = World::village(crate::village::State::default());
        v.preview_first_route(0x0259, false);
        let shown = v.adv.route.as_ref().unwrap();
        let kinds = |r: &Route| -> Vec<Vec<NodeKind>> {
            r.layers
                .iter()
                .map(|l| l.iter().map(|n| n.kind).collect())
                .collect()
        };
        let shown_kinds = kinds(shown);
        let at = *shown.choices().last().unwrap();
        let mut w = World::field();
        w.open_glade();
        w.skip_glade_boss();
        assert!(w.descend_to_node(0x0259, at));
        assert_eq!(
            kinds(w.adv.route.as_ref().unwrap()),
            shown_kinds,
            "미리 본 길 그대로"
        );
        assert_eq!((w.adv.home, w.adv.stage), (Place::Camp, 1));
        assert!(
            w.adv.events.contains(&AdvEvent::CampArrive(1)),
            "앱이 이어하기를 적게"
        );
        let d = w.descent().expect("단면");
        assert!(d.cover > 0.99, "쉼터는 보이지 않는다");
        assert!(d.depth_m < 1.0, "마을(0 m)에서 내려간다");
        while w.adv.fade.is_some() {
            w.adventure_pre();
        }
        assert_eq!(w.adv.place, Place::Dungeon);
        assert_eq!(w.adv.node, Some(at));
        assert_eq!(
            w.adv_seed(),
            0x0259 + CAMP_SEED_STEP,
            "이어하기는 쉼터의 길 시드를 적는다"
        );
        // 굴 하나를 끝내면 길이 거기까지 적히고, 같은 시드로 다시 세운 쉼터가 그 칸부터 잇는다.
        w.adv.route_done = Some(at);
        let mut back = World::field();
        back.resume_camp(1, w.adv_seed(), w.adv.depth);
        back.resume_route(at);
        assert_eq!(back.adv.route.as_ref().unwrap().at, Some(at));
        assert_eq!(kinds(back.adv.route.as_ref().unwrap()), shown_kinds);
        // 길에 없는 칸이면 무시(처음부터).
        let mut odd = World::field();
        odd.resume_camp(1, w.adv_seed(), 0);
        odd.resume_route((99, 0));
        assert_eq!(odd.adv.route.as_ref().unwrap().at, None);
    }

    /// QA 4차: 길 가운데서 적은 런을 이으면(`App::resume_run`과 같은 순서 — 쉼터를 다시 세우고 지난 칸까지 잇고 그때의 체력)
    /// 곧장 길 지도가 열리고 고른 칸의 굴로 내려간다. `enter_camp`가 단 "뿌리 밑 쉼터. 체력이 가득 찼다." 알림이
    /// 굴 안에서 뜨면 안 된다(체력도 가득이 아니다).
    #[test]
    fn route_resume_does_not_claim_camp_full_hp_inside_the_burrow() {
        let camp = crate::i18n::Lang::Ko.strings().toast_camp;
        let says_camp = |w: &World| {
            w.juice
                .toast
                .is_some_and(|(tr, _)| tr(crate::i18n::Lang::Ko.strings()) == camp)
        };
        let mut w = World::field();
        w.resume_camp(1, 0x0404, 0);
        let first = w.adv.route.as_ref().unwrap().choices()[0];
        let mut back = World::field();
        back.resume_camp(1, w.adv_seed(), 0);
        back.resume_route(first);
        back.player.hp = 1;
        let next = back.adv.route.as_ref().unwrap().choices()[0];
        assert!(back.choose_node(next));
        while back.adv.fade.is_some() {
            back.adventure_pre();
        }
        assert_eq!(back.adv.place, Place::Dungeon, "굴 안에서 시작한다");
        assert!(!says_camp(&back), "굴 안인데 쉼터 도착 알림이 남아 있다");
        // 쉼터에서 잇는 건(길 칸 없음) 그대로 쉼터 — 거기선 체력이 가득이라 알림이 맞다.
        let mut camp_only = World::field();
        camp_only.resume_camp(1, w.adv_seed(), 0);
        assert!(says_camp(&camp_only));
    }

    /// 윙크(0327): 런의 첫 내려가기만 윙크하고, 다 덮인 뒤 `DIG_WINK_HOLD` 동안 깊이가 멈췄다가 흐른다. 둘째부터는 멈추지 않는다.
    #[test]
    fn only_the_first_descent_of_a_run_winks_and_holds_the_depth() {
        let mut w = World::field();
        w.start_fade(Transition::EnterCamp);
        assert!(w.descent().expect("단면").wink);
        let from = w.descent().unwrap().depth_m;
        let mut held = 0;
        while w.adv.fade.is_some_and(|f| f.hold > 0.0) {
            let before = w.adv.fade.unwrap().t;
            w.adventure_pre();
            if w.adv.fade.is_some_and(|f| f.t == before) {
                held += 1;
                let d = w.descent().unwrap();
                assert!(d.cover > 0.99, "다 덮인 뒤에 멈춘다");
                assert!((d.depth_m - from).abs() < 0.5, "멈춘 동안 깊이는 그대로");
            }
        }
        assert_eq!(held, (t::DIG_WINK_HOLD / t::TICK_DT).ceil() as i32);
        while w.adv.fade.is_some() {
            w.adventure_pre();
        }
        w.start_fade(Transition::EnterCamp);
        let f = w.adv.fade.unwrap();
        assert!(!f.wink && f.hold == 0.0, "둘째 내려가기는 윙크 없이");
        // 올라오기는 윙크하지 않는다.
        let mut v = World::village(crate::village::State::default());
        v.start_ascent();
        assert!(!v.descent().unwrap().wink);
    }

    /// 내려가는 전환(0156): 검정 대신 단면이 덮고, 깊이가 쉼터 → 고른 굴로 늘어난다. 새 지대에서만 이름 카드.
    #[test]
    fn ascent_climbs_from_deepest_to_village_and_bursts_out() {
        // 엔딩 뒤 마을(0204): 장소는 그대로, 단면이 가장 깊은 곳 → 땅 위로, 처음부터 다 덮고, 끝에 흙이 터진다.
        let mut w = World::village(crate::village::State::default());
        let start = w.player.pos;
        w.start_ascent();
        let d = w.descent().expect("단면");
        assert!(
            d.up && d.cover > 0.99,
            "엔딩의 검정 다음이라 처음부터 덮는다"
        );
        assert_eq!(d.depth_m, depth::DEEPEST_M as f32);
        assert_eq!(w.fade_alpha(), 0.0, "검정 덮개 대신 단면");
        let mut last = d.depth_m;
        while w.adv.fade.is_some() {
            assert!(w.adventure_pre(), "올라오는 동안 로직은 멈춘다");
            if let Some(d) = w.descent() {
                assert!(d.depth_m <= last + 1e-3, "깊이는 줄기만 한다");
                last = d.depth_m;
            }
        }
        assert_eq!(last, 0.0, "땅 위까지");
        assert_eq!(w.adv.place, Place::Village);
        assert_eq!(w.player.pos, start, "뿌리 길 곁 그 자리로 튀어나온다");
        assert!(!w.juice.fx.is_empty(), "흙이 터진다");
    }

    #[test]
    fn descent_goes_deeper_and_names_new_zones() {
        let mut w = World::camp_start(1);
        w.adv.shown_biome = Some(Biome::Meadow);
        let camp_m = w.depth_m();
        assert_eq!(camp_m, depth::camp(1));
        let first = w.adv.route.as_ref().unwrap().choices()[0];
        assert!(w.choose_node(first));
        let mut f = w.adv.fade.expect("전환");
        assert!(f.kind.descends());
        assert_eq!(w.fade_alpha(), 0.0, "검정 덮개 대신 단면");
        assert!(f.to_m > f.from_m, "고른 굴이 더 깊다");
        w.adv.fade.as_mut().unwrap().t = f.kind.half();
        let mid = w.descent().expect("단면");
        assert!(mid.cover > 0.99 && mid.depth_m > camp_m as f32);
        w.swap_place(&mut f);
        assert_eq!(w.adv.place, Place::Dungeon);
        assert_eq!(f.to_m, w.depth_m());
        let card = w.adv.biome_card.expect("들판에서 뿌리 지대로 = 새 지대");
        assert_eq!(card.0, w.biome);
        // 같은 지대의 다음 굴로는 카드가 다시 뜨지 않는다.
        w.adv.biome_card = None;
        let next = w.adv.route.as_ref().unwrap().choices()[0];
        if w.adv.route.as_ref().unwrap().node(next).biome == w.biome {
            assert!(w.choose_node(next));
            let mut f = w.adv.fade.unwrap();
            w.swap_place(&mut f);
            assert!(w.adv.biome_card.is_none());
        }
        // 나가는 전환은 예전처럼 검정.
        w.adv.fade = None;
        w.start_fade(Transition::Respawn);
        w.adv.fade.as_mut().unwrap().t = t::FADE_HALF;
        assert!(w.descent().is_none() && w.fade_alpha() > 0.99);
    }

    /// 마을에서 내려온 런(0225): 필드를 보이지 않고(처음부터 다 덮인 단면) 첫 쉼터에 닿는다.
    #[test]
    fn village_run_descends_straight_to_first_camp() {
        let mut w = World::field();
        w.open_glade();
        w.skip_glade_boss();
        w.descend_to_first_camp();
        assert!(
            w.descent().is_some_and(|d| d.cover > 0.99),
            "필드는 보이지 않는다"
        );
        for _ in 0..2000 {
            if !w.adventure_pre() {
                break;
            }
        }
        assert!(w.adv.fade.is_none());
        assert_eq!(w.adv.place, Place::Camp);
        assert_eq!(w.adv.stage, 1);
        assert!(w.strands_shown());
    }

    /// 위험물의 수명(0230 R13): 장소를 옮기면 싸움이 남긴 것도 고치도 남지 않는다.
    #[test]
    fn changing_place_leaves_no_hazards() {
        use crate::world::{Cloud, Mine, Rockfall, Wave};
        let mut w = World::field();
        w.open_glade();
        w.skip_glade_boss();
        let p = w.player.pos;
        w.hazards.mines.push(Mine {
            pos: p,
            time: 0.0,
            fuse: 9.0,
        });
        w.hazards.clouds.push(Cloud { pos: p, time: 0.0 });
        w.hazards.rocks.push(Rockfall { pos: p, time: 0.0 });
        w.hazards.waves.push(Wave::thump(p));
        w.hazards.waves.push(Wave::ripple(p, true));
        w.hazards.thread_lash = Some((p, p, 0.0));
        w.hazards.place_cocoons(p);
        // 플레이어가 깐 가시 덤불도(0248).
        w.toss.patches.push(crate::world::toss::Patch {
            pos: p,
            left: 9.0,
            pulse: 0.0,
        });
        w.descend_to_first_camp();
        for _ in 0..2000 {
            if !w.adventure_pre() {
                break;
            }
        }
        assert_eq!(w.adv.place, Place::Camp);
        assert!(w.hazards.is_clear());
        assert!(w.toss.patches.is_empty());
    }

    /// 지름길(0151): 공터 안, 굴 입구 바로 위의 걸을 수 있는 칸에서 시작하고, 저장도 거기.
    #[test]
    fn veteran_shortcut_starts_in_glade_above_entrance() {
        let mut w = World::field();
        w.open_glade();
        w.skip_glade_boss();
        w.start_near_entrance();
        let g = w.adv.glade.expect("공터");
        assert!(g.contains(w.player.pos));
        assert_eq!(w.room.cell_at(w.player.pos), Some(Cell::Floor));
        assert!((w.player.pos - w.adv.entrance_pos).length() < 80.0);
        assert_eq!(w.adv.save_pos, w.player.pos);
    }

    /// 쉼터마다 지도가 다르고(0151), 숨은 자리의 반딧불·씨앗이 놓인다. 마지막 길 앞은 심층.
    #[test]
    fn each_camp_has_its_own_map_and_nook() {
        let mut w = World::camp_start(1);
        let first: Vec<Cell> = (0..26)
            .map(|x| w.room.grid.as_ref().unwrap().get(x, 2))
            .collect();
        let bugs = |w: &World| {
            w.loot
                .iter()
                .filter(|l| l.kind == LootKind::Glowbug)
                .count()
        };
        assert_eq!(bugs(&w), t::CAMP_NOOK_BUGS as usize);
        w = World::camp_start(2);
        let second: Vec<Cell> = (0..26)
            .map(|x| w.room.grid.as_ref().unwrap().get(x, 2))
            .collect();
        assert_ne!(first, second);
        assert_eq!(bugs(&w), t::CAMP_NOOK_BUGS as usize);
        w = World::camp_start(3);
        assert_eq!(w.biome, Biome::Deep);
    }

    /// 쓰러짐의 대가(0210): 쉼터를 지난 뒤 쓰러질 때마다 실뿌리 하나, 셋이 다 감긴 뒤면 런이 끝난다(앱이 본다).
    /// 길의 주인은 쓰러져도 남는다 — 이기지 않고 지나가기는 도움 모드에서만. 도움 모드는 실뿌리도 없다.
    #[test]
    fn falls_wind_rootlets_end_the_run_and_keepers_stay() {
        let mut w = World::camp_start(1);
        assert_eq!(w.adv.home, Place::Camp);
        assert!(w.strands_shown());
        w.story.set_fight(Kind::Momo, true);
        for n in 1..t::RUN_LIVES {
            assert!(!w.run_over());
            let at = w.player.pos + vec2(30.0, 0.0);
            w.spawn_mob(Kind::Momo, at);
            w.inv.glowbugs = 5;
            // 쓰러진 자리에 깐 가시 덤불은 일어날 때 남지 않는다(0248: 전에는 위험물만 치웠다).
            w.toss.patches.push(crate::world::toss::Patch {
                pos: w.player.pos,
                left: 9.0,
                pulse: 0.0,
            });
            w.player.hp = 0;
            w.respawn_at_save();
            assert!(w.toss.patches.is_empty());
            assert_eq!(w.adv.falls, n);
            assert_eq!(w.inv.glowbugs, 5, "쓰러져도 모은 반딧불은 남는다(0259)");
            assert!(w.story.fight(Kind::Momo), "모모에게 쓰러져도 모모는 남는다");
        }
        assert!(w.run_over());
        w.assist = true;
        assert!(!w.run_over() && !w.strands_shown());
        w.spawn_mob(Kind::Momo, w.player.pos + vec2(30.0, 0.0));
        w.player.hp = 0;
        w.respawn_at_save();
        assert!(
            w.story.fight(Kind::Momo),
            "포포의 응원도 주인을 건너뛰게 하지 않는다(0256)"
        );
        assert_eq!(w.adv.falls, t::RUN_LIVES - 1, "도움 모드에서는 세지 않는다");
    }

    /// 쓰러진 채 런을 멈춘다(타이틀로·창 닫기, 2차 QA, 0387): 쓰러진 동안에는 이어하기를 적을 수 없고, `settle_fall`이
    /// 쓰러짐을 치른 뒤(실뿌리 하나, 저장 지점에서 다시 섬)에는 적을 수 있다 — 앱은 그 뒤에 적는다. 다시 서려는 전환이
    /// 시작된 뒤에 나가도 한 번만 센다.
    #[test]
    fn leaving_while_fallen_pays_the_fall_first() {
        let mut w = World::camp_start(1);
        assert!(w.can_checkpoint());
        w.inv.glowbugs = 7;
        w.player.hp = 1;
        w.player.take_damage(w.player.pos + vec2(10.0, 0.0), 5);
        assert!(!w.player.is_alive());
        assert!(!w.can_checkpoint(), "쓰러진 동안은 적지 않는다");
        w.settle_fall();
        assert!(w.player.is_alive());
        assert!(w.can_checkpoint(), "치른 뒤에는 적을 수 있다");
        assert_eq!(w.adv.falls, 1, "실뿌리 하나");
        assert_eq!(
            w.inv.glowbugs, 7,
            "들고 있던 반딧불은 그대로(맡기기는 앱이)"
        );
        assert!(w.adv.fade.is_none());
        // 살아 있으면 아무것도 하지 않는다.
        w.settle_fall();
        assert_eq!(w.adv.falls, 1);
        // 확인을 눌러 깨어나는 전환이 시작된 뒤에 나가도 한 번만.
        w.player.hp = 0;
        w.player.state = crate::player::State::Dead;
        assert!(!w.player.is_alive());
        w.begin_respawn();
        w.settle_fall();
        assert_eq!(w.adv.falls, 2);
        let idle = crate::input::Actions::default();
        for _ in 0..400 {
            w.tick(&idle);
        }
        assert_eq!(w.adv.falls, 2, "전환이 끝나도 다시 세지 않는다");
    }

    /// 쓰러진 뒤 다시 서려고 누른 확인(2차 QA, 0387): 키보드 확인은 공격 키(0280), 패드 확인 A는 기본 회피 버튼이라 같은 틱에
    /// 공격·회피 버퍼에도 들어간다. 쓰러진 동안에도 버퍼에 담고 전환 동안 로직이 멈춰, 깨어난 첫 틱에 휘두르거나 굴렀다.
    fn wake_after_restart_press(attack: bool, dodge: bool) -> Vec<crate::player::State> {
        let mut w = World::field();
        w.enemies.clear();
        w.player.hp = 1;
        w.player.take_damage(w.player.pos + vec2(10.0, 0.0), 5);
        assert!(!w.player.is_alive());
        let idle = crate::input::Actions::default();
        for _ in 0..30 {
            w.tick(&idle);
        }
        // 앱: 잠금이 풀린 뒤 확인을 누른 틱 — 이 입력도 월드 틱에 들어간 뒤 begin_respawn.
        let press = crate::input::Actions {
            attack,
            dodge,
            confirm: true,
            ..Default::default()
        };
        w.tick(&press);
        w.begin_respawn();
        let mut seen = Vec::new();
        for _ in 0..400 {
            w.tick(&idle);
            if w.adv.fade.is_none() && w.player.is_alive() && seen.len() < 30 {
                seen.push(w.player.state);
            }
        }
        assert!(w.player.is_alive());
        seen
    }

    #[test]
    fn restart_press_does_not_swing_or_dodge_after_waking() {
        use crate::player::State;
        let calm = wake_after_restart_press(false, false);
        assert!(calm.iter().all(|s| *s == State::Free), "{calm:?}");
        let kb = wake_after_restart_press(true, false);
        assert!(
            kb.iter().all(|s| *s == State::Free),
            "키보드 확인(공격 키)으로 다시 서면 깨어나자마자 휘두른다: {:?}",
            &kb[..4]
        );
        let pad = wake_after_restart_press(false, true);
        assert!(
            pad.iter().all(|s| *s == State::Free),
            "패드 확인(회피 버튼)으로 다시 서면 깨어나자마자 구른다: {:?}",
            &pad[..4]
        );
    }

    #[test]
    fn dungeon_round_trip_and_respawn() {
        let mut w = World::field();
        assert_eq!(w.adv.place, Place::Field);
        let field_enemies = w.enemies.len();
        assert!(field_enemies > 0 && w.enemies.iter().all(|e| e.asleep));
        w.enter_dungeon_now();
        assert_eq!(w.adv.place, Place::Dungeon);
        assert!(w.enemies.is_empty(), "던전 시작방엔 적이 없다");
        assert_eq!(w.room.cell_at(w.player.pos), Some(Cell::Floor));
        // 쓰러져서 저장 지점으로: 필드가 돌아오고, 체력 가득, 들고 있던 반딧불은 그대로(0259 — 0210 C를 걷음).
        w.inv.glowbugs = 10;
        w.player.hp = 0;
        w.respawn_at_save();
        assert_eq!(w.adv.place, Place::Field);
        assert!(w.adv.dungeon.is_none());
        assert_eq!(w.enemies.len(), field_enemies, "맡겨 둔 필드 적이 돌아온다");
        assert_eq!(w.player.hp, w.player.stats.max_hp);
        assert_eq!(w.player.pos, w.adv.save_pos);
        assert_eq!(w.inv.glowbugs, 10);
        assert_eq!(w.adv.falls, 0, "쉼터 전(필드)에는 실뿌리를 세지 않는다");
        assert!(
            w.adv.events.contains(&AdvEvent::Woke),
            "앱이 이어하기를 다시 적게"
        );
        // 다시 들어갔다 나오면 굴 입구 앞.
        w.enter_dungeon_now();
        w.exit_dungeon();
        assert_eq!(w.adv.place, Place::Field);
        assert!((w.player.pos - w.adv.entrance_pos).length() < 40.0);
        assert_eq!(w.adv.depth, 0, "보스를 안 잡았으면 깊이 그대로");
    }

    /// 굴의 싸움방 하나를 이 짜임으로 고쳐 놓고, 플레이어를 그 방 문 안쪽에 세운다(0257 시험용).
    fn rig_room(w: &mut World, enc: Encounter) -> (i32, i32) {
        w.enter_dungeon_now();
        let d = w.adv.dungeon.as_mut().unwrap();
        let r = d
            .rooms
            .iter_mut()
            .find(|r| r.kind == RoomKind::Combat && !r.hall.any())
            .expect("싸움방");
        let c = r.interior().center();
        r.encounter = enc;
        // 잠기는 싸움을 보는 시험이다 — 그 방이 열린 싸움방(0321)으로 뽑혔으면 표시를 지운다.
        r.open = false;
        r.entry = crate::enemy::Entry::Wake;
        r.bounty = Some(Bounty::Seeds);
        r.enemies = vec![
            (Kind::FieldMouse, c + vec2(-40.0, -20.0)),
            (Kind::FieldMouse, c + vec2(40.0, 20.0)),
        ];
        r.reserve = vec![vec![
            (Kind::SewerRat, c + vec2(-60.0, 0.0)),
            (Kind::FieldMouse, c + vec2(60.0, 0.0)),
        ]];
        let at = r.at;
        let inside = r.interior();
        w.adv.current_room = at;
        // 매복은 가운데, 나머지는 안쪽 가장자리.
        w.player.pos = if enc == Encounter::Ambush {
            vec2(inside.x + 8.0, inside.center().y)
        } else {
            inside.center() + vec2(-60.0, 0.0)
        };
        w.enemies.clear();
        at
    }

    /// 물결(0257): 남은 적이 줄면 뒤 무리가 땅에서 솟고(그동안 안 맞는다), 다 잡아야 열리며 곁방 보상이 나온다.
    #[test]
    fn waves_rise_from_the_ground_then_the_room_pays() {
        let mut w = World::field();
        rig_room(&mut w, Encounter::Waves);
        w.dungeon_rooms();
        assert!(w.room.doors_locked() && w.enemies.len() == 2);
        assert!(w.adv.fight.as_ref().is_some_and(Fight::holds));
        w.enemies.truncate(1);
        w.dungeon_rooms();
        assert_eq!(w.enemies.len(), 3, "하나 남으면 다음 무리");
        assert!(
            w.enemies[1].arriving().is_some() && !w.enemies[1].hittable(),
            "솟는 동안은 안 맞는다"
        );
        w.enemies.clear();
        let seeds = w.loot.len();
        w.dungeon_rooms();
        assert!(!w.room.doors_locked() && w.adv.fight.is_none());
        assert_eq!(w.loot.len(), seeds + t::BOUNTY_SEEDS as usize, "곁방 보상");
    }

    /// 큰 방·ㄱ자 방(0320): 칸이 셋·넷이어도 한 싸움 — 들어서면 칸들의 처음 무리가 함께 깨고, 뒤 물결은 둘까지(덧붙인 칸의 무리가
    /// 앞의 두 물결에 얹힌다), 다 잡으면 칸이 모두 비워지고 곁방 보상은 한 번. ㄱ자 방의 카메라는 빈 모서리 칸을 비켜 간다.
    #[test]
    fn grown_halls_fight_as_one_room() {
        for cells in [3usize, 4] {
            let mut w = World::camp_start_seeded(0x0320);
            w.adv.events.clear();
            w.enter_route_hall_now(cells);
            let d = w.adv.dungeon.as_ref().unwrap();
            let group = d.group(w.adv.current_room);
            assert_eq!(group.len(), cells);
            let rooms: Vec<&dungeon::DRoom> = group.iter().map(|c| d.room(*c).unwrap()).collect();
            let later: usize = rooms.iter().flat_map(|r| &r.reserve).map(Vec::len).sum();
            let woken = rooms.iter().any(|r| !r.enemies.is_empty());
            assert!(woken && later > 0);
            assert_eq!(rooms.iter().filter(|r| r.bounty.is_some()).count(), 1);
            w.dungeon_rooms();
            assert!(w.room.doors_locked() && !w.enemies.is_empty());
            let f = w.adv.fight.as_ref().expect("물결 싸움");
            assert_eq!((f.waves.len(), f.total), (2, 3), "뒤 물결은 둘까지");
            assert_eq!(f.waves.iter().map(Vec::len).sum::<usize>(), later);
            // ㄱ자 방: 싸우는 동안에도 화면이 빈 모서리 칸을 4분의 1 넘게 보이지 않는다.
            if let Some(n) = w.adv.dungeon.as_ref().unwrap().notch(w.adv.current_room) {
                for c in &group {
                    let r = dungeon::room_rect(*c);
                    for (fx, fy) in [(0.2, 0.3), (0.5, 0.5), (0.8, 0.7), (0.9, 0.9), (0.1, 0.1)] {
                        w.adv.current_room = *c;
                        w.player.pos = vec2(r.x + r.w * fx, r.y + r.h * fy);
                        w.snap_cam();
                        let view = Rect::new(w.adv.cam.x, w.adv.cam.y, t::VIEW_W, t::VIEW_H);
                        let over = view.intersect(n).map_or(0.0, |r| r.w * r.h);
                        assert!(over <= t::VIEW_W * t::VIEW_H * 0.27, "{c:?} {over}");
                    }
                }
            }
            for _ in 0..6 {
                w.enemies.clear();
                w.dungeon_rooms();
            }
            assert!(!w.room.doors_locked() && w.adv.fight.is_none());
            let d = w.adv.dungeon.as_ref().unwrap();
            for c in &group {
                let r = d.room(*c).unwrap();
                assert!(r.cleared && r.visited && r.bounty.is_none(), "{c:?}");
            }
        }
    }

    /// 열린 싸움방(0321)이 있는 굴을 짓고, 그 방과 문으로 이어진 보통 싸움방 하나를 고른다: (열린 방, 문 방향, 이웃 방).
    /// 이웃은 생쥐 둘짜리 `enc` 싸움으로 고쳐 놓고, 나머지 방은 비운다.
    fn rig_open(w: &mut World, enc: Encounter) -> ((i32, i32), usize, (i32, i32)) {
        use dungeon::DIRS;
        for _ in 0..80 {
            w.enter_route_open_now();
            let d = w.adv.dungeon.as_mut().unwrap();
            let open = d.rooms.iter().find(|r| r.open).unwrap().clone();
            let next = (0..4).find_map(|k| {
                let at = (open.at.0 + DIRS[k].0, open.at.1 + DIRS[k].1);
                let n = d.room(at).filter(|_| open.links[k])?;
                (n.kind == RoomKind::Combat && !n.hall.any()).then_some((k, at))
            });
            let Some((k, nat)) = next else { continue };
            for r in &mut d.rooms {
                if r.at == open.at {
                    r.bounty = Some(Bounty::Seeds);
                    r.entry = crate::enemy::Entry::Wake;
                } else if r.at == nat {
                    let c = r.interior().center();
                    r.encounter = enc;
                    r.entry = crate::enemy::Entry::Wake;
                    r.bounty = None;
                    r.enemies = vec![
                        (Kind::FieldMouse, c + vec2(-30.0, -10.0)),
                        (Kind::FieldMouse, c + vec2(30.0, 10.0)),
                    ];
                    r.reserve = if enc == Encounter::Waves {
                        vec![vec![(Kind::FieldMouse, c)]]
                    } else {
                        Vec::new()
                    };
                } else {
                    r.enemies.clear();
                    r.reserve.clear();
                    r.cleared = true;
                }
            }
            w.enemies.clear();
            w.adv.events.clear();
            return (open.at, k, nat);
        }
        panic!("열린 싸움방 곁에 보통 싸움방이 있는 굴이 안 나왔다");
    }

    /// 방 `at`의 잠그는 안쪽에서 문 `k`에 가장 가까운 자리.
    fn just_inside(w: &World, at: (i32, i32), k: usize) -> Vec2 {
        let r = w.adv.dungeon.as_ref().unwrap().room(at).unwrap();
        let i = r.interior();
        let p = r.door_pos(k);
        vec2(
            p.x.clamp(i.x + 4.0, i.right() - 4.0),
            p.y.clamp(i.y + 4.0, i.bottom() - 4.0),
        )
    }

    /// 잠기지 않는 싸움(0321): 들어서면 적이 깨어나지만 문은 안 잠긴다. 옆방으로 물러서면 적이 **문을 지나** 쫓아오고,
    /// 쫓기는 동안은 방을 넘어도 저장 경계가 아니다. 어디서든 다 쓰러지면 그 방이 비워지고 곁방 보상이 나온다.
    #[test]
    fn open_fight_keeps_the_doors_open_and_follows_the_player() {
        let mut w = World::camp_start_seeded(0x0321);
        let (at, k, nat) = rig_open(&mut w, Encounter::Clear);
        // 이웃 방은 비워 둔다(쫓기는 것만 본다).
        {
            let n = w.adv.dungeon.as_mut().unwrap().room_mut(nat).unwrap();
            n.enemies.clear();
            n.cleared = true;
        }
        w.adv.current_room = at;
        w.player.pos = just_inside(&w, at, k);
        w.player.hp = 99;
        w.dungeon_rooms();
        assert!(!w.room.doors_locked(), "문이 안 잠긴다");
        assert!(!w.enemies.is_empty() && w.enemies.iter().all(|e| e.home == Some(at)));
        assert!(w.fighting() && w.adv.fight.is_none());
        assert!(w.adv.dungeon.as_ref().unwrap().room(at).unwrap().woke);
        // 다시 불러도 또 깨우지 않는다.
        let n = w.enemies.len();
        w.dungeon_rooms();
        assert_eq!(w.enemies.len(), n);
        // 옆방 한가운데로 물러선다: 적이 문을 지나 따라온다.
        let nr = dungeon::room_rect(nat);
        w.player.pos = nr.center();
        w.player.prev_pos = w.player.pos;
        w.adv.events.clear();
        let mut crossed = false;
        let mut alerts = 0;
        for _ in 0..1200 {
            w.player.hp = 99;
            w.player.pos = nr.center();
            let before: Vec<bool> = w.enemies.iter().map(|e| e.alerted).collect();
            w.tick(&crate::input::Actions::default());
            alerts += w
                .enemies
                .iter()
                .zip(&before)
                .filter(|(e, was)| e.alerted && !**was)
                .count();
            assert!(!w.room.doors_locked());
            if w.enemies.iter().any(|e| dungeon::room_at(e.pos) == nat) {
                crossed = true;
                break;
            }
        }
        assert!(crossed, "20초 안에 문을 넘어 옆방까지 쫓아온다");
        // 알아챔(0346): 쫓기 시작한 적 머리 위에 "!" — 적마다 한 번만.
        assert!(
            alerts > 0 && alerts <= w.enemies.len(),
            "쫓기 시작하면 \"!\" {alerts}"
        );
        assert!(w.enemies.iter().any(|e| e.alerted));
        assert!(
            !w.adv.events.contains(&AdvEvent::RoomEntered),
            "쫓기는 동안은 방을 넘어도 저장 경계가 아니다"
        );
        // 옆방에서 다 쓰러뜨린다: 열린 방이 비워지고 보상은 쓰러진 자리의 방에.
        w.adv.last_kill = nr.center();
        w.enemies.clear();
        w.loot.clear();
        w.dungeon_rooms();
        let d = w.adv.dungeon.as_ref().unwrap();
        assert!(d.room(at).unwrap().cleared && !d.chasing() && !w.fighting());
        assert!(w.adv.events.contains(&AdvEvent::RoomCleared));
        assert!(!w.loot.is_empty() && w.loot.iter().all(|l| nr.contains(l.pos)));
    }

    /// 쫓기는 채로 다른 싸움방에 들어서면(0321) 그 방은 잠기고, **그 방 안의 적**만 그 싸움이다: 문 밖에 남은 쫓던 적은
    /// 다음 물결도 문도 막지 않고, 문턱에 서 있던 적은 벽에 끼지 않는다. 따라 들어온 적은 그 싸움에 든다.
    #[test]
    fn chasers_left_outside_do_not_hold_a_locked_room() {
        let mut w = World::camp_start_seeded(0x0321);
        let (at, k, nat) = rig_open(&mut w, Encounter::Waves);
        w.adv.current_room = at;
        w.player.pos = just_inside(&w, at, k);
        w.dungeon_rooms();
        let chasers = w.enemies.len();
        assert!(chasers >= 2 && !w.room.doors_locked());
        // 하나는 문턱(문 칸)에, 하나는 따라 들어와 옆방 안에, 나머지는 제 방에.
        let (door, back) = {
            let d = w.adv.dungeon.as_ref().unwrap();
            let dir = vec2(dungeon::DIRS[k].0 as f32, dungeon::DIRS[k].1 as f32);
            (d.room(at).unwrap().door_pos(k) + dir * 8.0, (k + 2) % 4)
        };
        w.enemies[0].pos = door;
        let follower = just_inside(&w, nat, back);
        w.enemies[1].pos = follower;
        w.adv.current_room = nat;
        w.player.pos = follower;
        w.dungeon_rooms();
        assert!(w.room.doors_locked(), "보통 싸움방은 잠긴다");
        let g = w.room.grid.as_ref().unwrap();
        for e in &w.enemies {
            let c = g.get((e.pos.x / 16.0) as usize, (e.pos.y / 16.0) as usize);
            assert!(
                !matches!(c, Cell::Wall | Cell::Door),
                "벽·문에 낀 적: {:?}",
                e.pos
            );
        }
        let inside = |e: &Enemy| dungeon::room_at(e.pos) == nat;
        // 방 안: 그 방의 둘 + 따라 들어온 하나(문턱의 적은 제 쪽 방으로).
        assert_eq!(w.enemies.iter().filter(|e| inside(e)).count(), 3);
        assert!(w.adv.fight.as_ref().is_some_and(Fight::holds));
        // 방 안의 적만 치운다: 문 밖의 적이 남아 있어도 다음 물결이 솟는다.
        w.enemies.retain(|e| !inside(e));
        assert!(!w.enemies.is_empty());
        w.dungeon_rooms();
        assert!(w.room.doors_locked());
        assert_eq!(
            w.enemies.iter().filter(|e| inside(e)).count(),
            1,
            "다음 물결"
        );
        // 마지막 물결까지 치우면 열린다 — 문 밖의 적은 그대로, 열린 방은 아직 안 비워졌다.
        w.enemies.retain(|e| !inside(e));
        w.dungeon_rooms();
        w.dungeon_rooms();
        assert!(!w.room.doors_locked());
        let d = w.adv.dungeon.as_ref().unwrap();
        assert!(d.room(nat).unwrap().cleared && !d.room(at).unwrap().cleared);
        assert!(w.fighting() && !w.enemies.is_empty());
        // 남은 것까지 쓰러지면 열린 방도 비워진다.
        w.enemies.clear();
        w.dungeon_rooms();
        assert!(w.adv.dungeon.as_ref().unwrap().room(at).unwrap().cleared && !w.fighting());
    }

    /// 저장 경계(0265): 방을 비우면 `RoomCleared`, 문이 열린 채 다른 방으로 넘어서면 `RoomEntered`. 잠긴 싸움 한가운데에서는
    /// 아무것도 내지 않는다(앱이 싸움 중 체력을 이어하기에 적지 않게).
    #[test]
    fn room_boundaries_are_save_points() {
        let mut w = World::field();
        let at = rig_room(&mut w, Encounter::Clear);
        w.adv.events.clear();
        w.dungeon_rooms();
        assert!(w.room.doors_locked());
        assert!(
            !w.adv.events.contains(&AdvEvent::RoomCleared)
                && !w.adv.events.contains(&AdvEvent::RoomEntered),
            "싸움이 시작될 때는 저장하지 않는다"
        );
        w.enemies.clear();
        w.dungeon_rooms();
        assert!(!w.room.doors_locked());
        assert!(w.adv.events.contains(&AdvEvent::RoomCleared));
        // 다른 방으로 넘어선다(문이 열려 있다).
        w.adv.events.clear();
        let other = w
            .adv
            .dungeon
            .as_ref()
            .unwrap()
            .rooms
            .iter()
            .find(|r| r.at != at && !matches!(r.kind, RoomKind::Combat | RoomKind::Boss))
            .map(|r| r.interior().center())
            .expect("다른 방");
        w.player.pos = other;
        w.dungeon_rooms();
        assert_eq!(
            w.adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::RoomEntered)
                .count(),
            1
        );
        // 같은 방에 머물면 더 내지 않는다.
        w.adv.events.clear();
        w.dungeon_rooms();
        assert!(!w.adv.events.contains(&AdvEvent::RoomEntered));
    }

    /// 버티기(0257): 시간 동안 하나씩 솟고, 시간이 다 되면 남은 적은 흙에 묻혀 사라지며 방이 열린다.
    #[test]
    fn hold_out_spawns_then_caves_in() {
        let mut w = World::field();
        rig_room(&mut w, Encounter::Hold);
        w.dungeon_rooms();
        assert!(w.room.doors_locked());
        w.enemies.truncate(1);
        for _ in 0..((t::HOLD_SPAWN_EVERY / t::TICK_DT) as usize + 2) {
            w.dungeon_rooms();
        }
        assert_eq!(w.enemies.len(), 2, "살아 있는 수가 모자라면 솟는다");
        for _ in 0..((t::HOLD_TIME / t::TICK_DT) as usize + 2) {
            w.dungeon_rooms();
        }
        assert!(w.enemies.is_empty(), "무너져 묻혔다");
        w.dungeon_rooms();
        assert!(!w.room.doors_locked());
    }

    /// 매복(0257): 안에 들어서도 가운데에 오기 전엔 잠기지 않고, 오면 떨어진다.
    #[test]
    fn ambush_waits_for_the_middle() {
        let mut w = World::field();
        let at = rig_room(&mut w, Encounter::Ambush);
        w.dungeon_rooms();
        assert!(
            !w.room.doors_locked() && w.enemies.is_empty(),
            "가장자리에선 조용"
        );
        let d = w.adv.dungeon.as_ref().unwrap();
        let c = d.room(at).unwrap().interior().center();
        w.player.pos = c;
        w.dungeon_rooms();
        assert!(w.room.doors_locked() && w.enemies.len() == 2);
    }

    /// 공터: 튜토리얼 전엔 문이 닫혀 있고, 들어서면 싸움, 대장이 쓰러지면 입구 → 쉼터.
    #[test]
    fn glade_boss_then_camp_then_route() {
        let mut w = World::field();
        let glade = w.adv.glade.expect("공터");
        assert!(w.room.doors_locked() && w.adv.boss == BossFight::Locked);
        w.open_glade();
        assert!(!w.room.doors_locked());
        w.player.pos = glade.center();
        w.field_boss();
        assert_eq!(w.adv.boss, BossFight::Fight);
        assert!(w.room.doors_locked());
        assert!(w.adv.events.contains(&AdvEvent::BossIntro));
        // 쓰러져서 다시 서면 처음부터.
        w.respawn_at_save();
        assert_eq!(w.adv.boss, BossFight::Waiting);
        assert!(!w.room.doors_locked());
        assert_eq!(
            w.enemies.iter().filter(|e| e.kind == Kind::Chief).count(),
            1
        );
        // 다시 들어가 이긴다.
        w.player.pos = glade.center();
        w.field_boss();
        w.enemies.retain(|e| e.kind != Kind::Chief);
        w.field_boss();
        assert_eq!(w.adv.boss, BossFight::Done);
        assert!(w.adv.events.contains(&AdvEvent::BossBeaten));
        assert!(glade.contains(w.adv.boss_last));
        // 입구 → 쉼터.
        w.enter_camp();
        assert_eq!(
            (w.adv.place, w.adv.home, w.adv.stage),
            (Place::Camp, Place::Camp, 1)
        );
        assert!(w.enemies.is_empty());
        assert!(w.neighbors.iter().any(|n| n.who == Who::Popo));
        // 길: 첫 칸을 고르면 굴, 쓰러지면 쉼터로(길은 새로).
        let first = w.adv.route.as_ref().unwrap().choices()[0];
        assert!(w.choose_node(first));
        w.enter_node();
        assert_eq!(w.adv.place, Place::Dungeon);
        assert!(w.neighbors.is_empty(), "이웃은 쉼터에 맡겨 둔다");
        w.player.hp = 0;
        w.respawn_at_save();
        assert_eq!(w.adv.place, Place::Camp);
        assert!(w.adv.route.as_ref().unwrap().at.is_none());
        assert_eq!(w.player.pos, w.adv.save_pos);
        assert!(!w.neighbors.is_empty());
    }

    /// 보리가 이미 돌아왔으면(기록): 대장 없이 공터가 열려 있고, 들어가도 싸움이 시작되지 않는다.
    #[test]
    fn bori_back_skips_the_glade_boss() {
        let mut w = World::field();
        w.skip_glade_boss();
        assert!(!w.room.doors_locked());
        assert!(w.enemies.iter().all(|e| e.kind != Kind::Chief));
        w.player.pos = w.adv.glade.expect("공터").center();
        w.field_boss();
        assert_eq!(w.adv.boss, BossFight::Done);
        assert!(!w.adv.events.contains(&AdvEvent::BossIntro));
    }

    /// 끝방 출구(0060): 마지막으로 쓰러진 자리·플레이어가 방 한가운데여도 출구는 거기서 떨어진 바닥 칸에 생긴다.
    #[test]
    fn boss_exit_appears_away_from_the_last_kill() {
        let mut w = World::camp_start(1);
        let r = w.adv.route.as_mut().unwrap();
        let boss = (r.layers.len() - 1, 0);
        r.at = Some((boss.0 - 1, 0));
        assert!(w.choose_node(boss));
        w.adv.fade = None;
        w.enter_node();
        let d = w.adv.dungeon.as_ref().unwrap();
        let room = d.rooms.iter().find(|r| r.kind == RoomKind::Boss).unwrap();
        let (inside, c) = (room.interior(), room.rect().center());
        for avoid in [vec![c], vec![c + vec2(-40.0, 10.0), c + vec2(30.0, 0.0)]] {
            let (x, y) = exit_cell(&w.room, inside, c, &avoid);
            let p = vec2(x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
            assert_eq!(w.room.grid.as_ref().unwrap().get(x, y), Cell::Floor);
            assert!(inside.contains(p));
            for a in &avoid {
                assert!(
                    (*a - p).length() >= t::EXIT_MIN_DIST,
                    "{p} 가 {a} 에 너무 가깝다"
                );
            }
        }
    }

    /// 공터(0060): 대장이 굴 입구 위에서 쓰러져도 보상은 입구에서 떨어진 곳에, 입구는 서 있던 채로는 안 열린다.
    #[test]
    fn glade_loot_avoids_the_entrance_and_standing_on_it_does_not_enter() {
        let mut w = World::field();
        w.adv.boss = BossFight::Fight;
        w.enemies.retain(|e| e.kind != Kind::Chief);
        w.adv.boss_last = w.adv.entrance_pos;
        w.player.pos = w.adv.entrance_pos;
        w.field_boss();
        assert_eq!(w.adv.boss, BossFight::Done);
        let heart = w
            .loot
            .iter()
            .find(|l| l.kind == LootKind::RootHeart)
            .unwrap();
        assert!((heart.pos - w.adv.entrance_pos).length() >= t::EXIT_MIN_DIST * 0.7);
        // 입구는 밟아도(비켰다가 다시 밟아도) 내려가지 않는다 — 곁에서 확인 버튼(사장 2026-11-03).
        w.adv.last_cell = w.room.cell_at(w.player.pos);
        assert_eq!(w.adv.last_cell, Some(Cell::Entrance));
        w.cell_triggers();
        w.player.pos += vec2(0.0, -32.0);
        w.cell_triggers();
        w.player.pos += vec2(0.0, 32.0);
        w.cell_triggers();
        assert!(w.adv.fade.is_none(), "밟기만 해서는 내려가지 않는다");
        assert_eq!(w.interactable(), Some(Interact::Exit));
        w.use_exit();
        assert_eq!(w.adv.fade.map(|f| f.kind), Some(Transition::EnterCamp));
    }

    /// 공터의 굴 입구는 대장을 이기기 전엔 확인 버튼도 받지 않는다.
    #[test]
    fn glade_entrance_waits_for_the_chief() {
        let mut w = World::field();
        w.player.pos = w.adv.entrance_pos;
        assert_ne!(w.adv.boss, BossFight::Done);
        assert_eq!(w.interactable(), None);
        w.use_exit();
        assert!(w.adv.fade.is_none());
    }

    /// 길의 굴: 출구는 밟아도 안 내려가고 버튼으로. 보스 칸의 출구는 다음 쉼터로.
    #[test]
    fn route_exit_waits_for_the_button_then_boss_exit_goes_to_next_camp() {
        let mut w = World::camp_start(1);
        w.adv.events.clear();
        let first = w.adv.route.as_ref().unwrap().choices()[0];
        assert!(w.choose_node(first));
        w.adv.fade = None;
        w.enter_node();
        // 출구 칸 하나를 시작방에 놓고 밟는다(끝방을 깬 것과 같다).
        let p = w.player.pos;
        if let Some(g) = w.room.grid.as_mut() {
            g.set((p.x / 16.0) as usize, (p.y / 16.0) as usize, Cell::Exit);
        }
        assert!(w.adv.events.is_empty(), "밟아도 안 내려가고 버튼으로");
        assert_eq!(w.interactable(), Some(Interact::Exit));
        w.use_exit();
        assert_eq!(w.adv.events.len(), 1);
        // 보스 칸까지 건너뛰고 출구 → 다음 쉼터.
        let r = w.adv.route.as_mut().unwrap();
        let boss = (r.layers.len() - 1, 0);
        r.at = Some((boss.0 - 1, r.layers[boss.0 - 1].len() - 1));
        assert!(w.choose_node(boss));
        w.adv.fade = None;
        w.enter_node();
        let p = w.player.pos;
        if let Some(g) = w.room.grid.as_mut() {
            g.set((p.x / 16.0) as usize, (p.y / 16.0) as usize, Cell::Exit);
        }
        w.use_exit();
        assert_eq!(w.adv.fade.map(|f| f.kind), Some(Transition::EnterCamp));
        w.enter_camp();
        assert_eq!((w.adv.place, w.adv.stage), (Place::Camp, 2));
    }

    /// 굴 끝의 구멍(0323·0324): 길의 굴이면 다음 칸이 몇이든 길 지도를 연다 — 고르는 것도, 남은 길을 보는 것도 지도에서.
    /// 내려보내는 것은 앱이 맡기고 적은 뒤, 지도에서 고른 칸으로.
    #[test]
    fn den_exit_always_opens_the_route_map() {
        let (mut forked, mut straight) = (0, 0);
        // 길과 굴의 씨앗을 고정한다(같은 빌드 = 같은 시험).
        for (stage, seed) in (1..=3u32).flat_map(|st| (1..=3u64).map(move |s| (st, s))) {
            let mut w = World::camp_start(stage);
            w.adv.route = Some(crate::route::Route::generate(seed, stage, false));
            w.adv.seed = seed.wrapping_mul(0x0323);
            let nodes: Vec<(usize, usize)> = {
                let r = w.adv.route.as_ref().unwrap();
                (0..crate::route::CHOICE_LAYERS)
                    .flat_map(|l| (0..r.layers[l].len()).map(move |i| (l, i)))
                    .collect()
            };
            for at in nodes {
                w.adv.route.as_mut().unwrap().at = Some(at);
                w.enter_node();
                let choices = w.adv.route.as_ref().unwrap().choices();
                if choices.len() >= 2 {
                    forked += 1;
                } else {
                    straight += 1;
                }
                // 끝방을 깬 것처럼 출구 하나를 발밑에.
                let p = w.player.pos;
                if let Some(g) = w.room.grid.as_mut() {
                    assert!(g.find(Cell::Exit).len() <= 1, "굴의 구멍은 하나");
                    g.set((p.x / 16.0) as usize, (p.y / 16.0) as usize, Cell::Exit);
                }
                assert_eq!(w.interactable(), Some(Interact::Exit));
                assert!(w.exit_opens_route());
                w.adv.events.clear();
                w.use_exit();
                assert_eq!(w.adv.events, vec![AdvEvent::RouteOpen], "{stage} {at:?}");
                assert!(w.adv.fade.is_none(), "내려보내는 것은 앱이 적은 뒤에");
                assert_eq!(w.adv.route_done, Some(at));
                // 앱이 하는 일(지도에서 고른 칸): 그 칸으로.
                let to = *choices.last().unwrap();
                assert!(w.choose_node(to));
                assert_eq!(w.adv.fade.map(|f| f.kind), Some(Transition::EnterNode));
                w.adv.fade = None;
            }
        }
        assert!(
            forked >= 12 && straight >= 9,
            "갈리는 굴·곧은 굴을 충분히 봤다({forked}·{straight})"
        );
    }

    /// 마지막 길의 주인을 이기고 출구를 밟으면 쉼터가 아니라 가장 깊은 곳(한 번만).
    #[test]
    fn final_route_boss_exit_reaches_the_deepest_place() {
        let mut w = World::camp_start(t::FINAL_STAGE);
        assert!(w.adv.route.as_ref().unwrap().is_final());
        w.adv.events.clear();
        let r = w.adv.route.as_mut().unwrap();
        let boss = (r.layers.len() - 1, 0);
        r.at = Some((boss.0 - 1, 0));
        assert!(w.choose_node(boss));
        w.adv.fade = None;
        w.enter_node();
        let p = w.player.pos;
        if let Some(g) = w.room.grid.as_mut() {
            g.set((p.x / 16.0) as usize, (p.y / 16.0) as usize, Cell::Exit);
        }
        w.use_exit();
        assert_eq!(w.adv.events, vec![AdvEvent::Deepest]);
        assert!(w.adv.fade.is_none(), "쉼터로 가지 않는다");
    }

    /// 물길 굴(0275): 엔딩을 본 기록이면 셋째 길 주인 방 출구가 묻는다(`AskSide`) — 고르기 전엔 아무 데도 가지 않는다.
    /// "물길 굴"을 고르면 옆 굴 쉼터(넷째, `Leg::Side`)로, 그 길의 주인 방 출구는 묻지 않고 가장 깊은 곳.
    #[test]
    fn side_path_is_asked_at_the_third_exit_and_ends_deep() {
        let boss_exit = |w: &mut World| {
            w.adv.events.clear();
            let r = w.adv.route.as_mut().unwrap();
            let boss = (r.layers.len() - 1, 0);
            r.at = Some((boss.0 - 1, 0));
            assert!(w.choose_node(boss));
            w.adv.fade = None;
            w.enter_node();
            let p = w.player.pos;
            if let Some(g) = w.room.grid.as_mut() {
                g.set((p.x / 16.0) as usize, (p.y / 16.0) as usize, Cell::Exit);
            }
            w.use_exit();
        };
        let mut w = World::camp_start(t::FINAL_STAGE);
        w.story.seed(crate::world::StorySeed {
            side_open: true,
            ..Default::default()
        });
        boss_exit(&mut w);
        assert_eq!(w.adv.events, vec![AdvEvent::AskSide]);
        assert!(w.adv.fade.is_none(), "고르기 전엔 가지 않는다");
        w.take_side_path();
        assert_eq!(w.adv.fade.map(|f| f.kind), Some(Transition::EnterCamp));
        w.adv.fade = None;
        w.enter_camp();
        assert_eq!((w.adv.place, w.adv.stage), (Place::Camp, t::SIDE_STAGE));
        assert_eq!(w.adv.route.as_ref().unwrap().leg(), crate::route::Leg::Side);
        boss_exit(&mut w);
        assert_eq!(
            w.adv.events,
            vec![AdvEvent::Deepest],
            "옆 굴 끝은 묻지 않고 가장 깊은 곳"
        );
    }

    /// 실의 기억(0273 A): 런의 둘째 굴부터 한 자리에 놓이고(같은 시드 = 같은 자리), 밟으면 이벤트 하나 — 이번 런엔 더 없다.
    /// 꿈에서는 놓지 않는다.
    #[test]
    fn memory_lies_in_the_second_burrow_and_is_picked_once() {
        let run = |dream: bool| {
            let mut w = World::camp_start_seeded(7);
            w.dream = dream;
            w.story.seed(crate::world::StorySeed {
                memory_next: Some(3),
                ..Default::default()
            });
            w.enter_dungeon_now();
            assert!(w.story.memory_at().is_none(), "첫 굴엔 없다");
            w.enter_dungeon_now();
            w
        };
        assert!(run(true).story.memory_at().is_none(), "꿈에는 없다");
        let mut w = run(false);
        let at = w.story.memory_at().expect("둘째 굴에 놓인다");
        assert_eq!(
            run(false).story.memory_at(),
            Some(at),
            "같은 시드 = 같은 자리"
        );
        let d = w.adv.dungeon.as_ref().unwrap();
        assert!(
            d.rooms
                .iter()
                .any(|r| r.at != d.start && dungeon::room_rect(r.at).contains(at)),
            "시작 방이 아닌 방 안"
        );
        w.adv.events.clear();
        w.player.pos = at + vec2(40.0, 0.0);
        assert!(!w.memory_tick(), "멀리서는 안 줍는다");
        w.player.pos = at;
        assert!(w.memory_tick());
        assert_eq!(w.adv.events, vec![AdvEvent::MemoryFound(3)]);
        assert!(w.story.memory_next().is_none() && w.story.memory_at().is_none());
        w.enter_dungeon_now();
        assert!(w.story.memory_at().is_none(), "한 런에 하나");
    }

    /// 이웃의 부탁 물건(0273 B): 지대가 맞는 굴에 첫 굴부터, 실의 기억과 다른 자리, 주우면 한 번.
    #[test]
    fn quest_item_lies_in_a_matching_burrow_apart_from_the_memory() {
        let start = |quest: Option<(u8, Option<crate::biome::Biome>)>| {
            let mut w = World::camp_start_seeded(7);
            let mut quests = [None; crate::world::QUEST_SLOTS];
            quests[0] = quest;
            w.story.seed(crate::world::StorySeed {
                memory_next: Some(1),
                quests,
                ..Default::default()
            });
            w.enter_dungeon_now();
            w
        };
        let w = start(Some((2, None)));
        let biome = w.biome;
        let at = w.story.quest_at().expect("어느 굴이든 → 첫 굴에");
        let other = if biome == crate::biome::Biome::Deep {
            crate::biome::Biome::Meadow
        } else {
            crate::biome::Biome::Deep
        };
        assert!(
            start(Some((2, Some(other)))).story.quest_at().is_none(),
            "다른 지대엔 없다"
        );
        assert_eq!(start(Some((2, Some(biome)))).story.quest_at(), Some(at));
        // 둘째 굴: 실의 기억과 겹치지 않는다.
        let mut w = start(Some((2, None)));
        w.enter_dungeon_now();
        let (m, q) = (w.story.memory_at().unwrap(), w.story.quest_at().unwrap());
        assert!((m - q).length() > 12.0, "기억과 부탁 물건은 떨어져 있다");
        w.adv.events.clear();
        w.player.pos = q;
        assert!(w.quest_tick());
        assert_eq!(w.adv.events, vec![AdvEvent::QuestFound(2)]);
        assert_eq!(
            w.juice.found,
            vec![crate::world::Found::Quest(2)],
            "획득 창으로 보여 준다(위 한 줄 알림이 아니라)"
        );
        w.enter_dungeon_now();
        assert!(w.story.quest_at().is_none(), "주운 뒤엔 없다");
    }

    /// 들어 둔 부탁이 여럿이면(0405) 굴마다 그 지대에 맞는 첫 것이 놓인다 — 표에서 앞선, 다른 지대의 부탁이 뒤의 것을 막지 않는다.
    /// 하나 주우면 그 런엔 더 놓지 않는다.
    #[test]
    fn first_request_that_fits_the_burrow_is_placed() {
        use crate::biome::Biome;
        let seeded = |quests: [crate::world::QuestWish; crate::world::QUEST_SLOTS]| {
            let mut w = World::camp_start_seeded(7);
            w.story.seed(crate::world::StorySeed {
                quests,
                ..Default::default()
            });
            w.enter_dungeon_now();
            w
        };
        let biome = seeded([None; crate::world::QUEST_SLOTS]).biome;
        let other = if biome == Biome::Deep {
            Biome::Meadow
        } else {
            Biome::Deep
        };
        let mut q = [None; crate::world::QUEST_SLOTS];
        q[0] = Some((2, Some(other)));
        q[1] = Some((0, None));
        let mut w = seeded(q);
        let at = w
            .story
            .quest_at()
            .expect("앞의 것이 다른 지대여도 뒤의 것이 놓인다");
        assert!(
            w.story
                .pickups()
                .any(|(it, _)| it == crate::world::StoryItem::Quest(0)),
            "어느 굴이든인 뒤의 부탁"
        );
        // 지대가 맞으면 표 차례대로 앞의 것.
        q[0] = Some((2, Some(biome)));
        assert!(
            seeded(q)
                .story
                .pickups()
                .any(|(it, _)| it == crate::world::StoryItem::Quest(2)),
            "지대가 맞으면 앞의 것"
        );
        // 하나 주우면 이번 런엔 더 없다.
        w.player.pos = at;
        assert!(w.quest_tick());
        w.story.clear_petals();
        w.enter_dungeon_now();
        assert!(w.story.quest_at().is_none(), "런마다 하나");
    }

    /// 이야기 물건은 상자·부술 것·기둥과 겹치지 않는다(0327 — 보물 방 가운데의 상자 위에 놓였다). 시드 여럿·굴 셋씩.
    #[test]
    fn story_items_do_not_sit_on_chests_or_props() {
        for seed in 0..24 {
            let mut w = World::camp_start_seeded(seed);
            w.story.seed(crate::world::StorySeed {
                memory_next: Some(1),
                quests: crate::world::StorySeed::one_quest(2, None),
                ..Default::default()
            });
            for _ in 0..3 {
                // 장소를 바꿀 때처럼(`swap_place`) 지난 굴의 물건은 걷고 들어선다.
                w.story.clear_petals();
                w.enter_dungeon_now();
                for (_, p) in w.story.pickups() {
                    assert!(!w.room.is_solid(p, 8.0), "시드 {seed}: {p:?} 벽·소품 안");
                    for pr in &w.room.props {
                        let r = Rect::new(pr.rect.x, pr.rect.y - 10.0, pr.rect.w, pr.rect.h + 10.0);
                        assert!(!r.contains(p), "시드 {seed}: {p:?}가 {:?} 그림 위", pr.kind);
                    }
                }
            }
        }
    }

    /// 같은 시드면 같은 첫 길(이어하기·버그 재현이 기대는 성질).
    #[test]
    fn seeded_camp_start_gives_the_same_route() {
        let a = World::camp_start_seeded(42);
        let b = World::camp_start_seeded(42);
        let kinds = |w: &World| {
            let r = w.adv.route.as_ref().unwrap();
            r.layers
                .iter()
                .map(|l| l.iter().map(|n| n.kind).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        assert_eq!(kinds(&a), kinds(&b));
        assert_eq!((a.adv.place, a.adv.stage), (Place::Camp, 1));
    }

    /// 도토(0052): 둘째 길 끝 굴만 도토가 지키고(싸울 때만), 기억해 낸 뒤엔 마을 그루터기 밑에 있다.
    #[test]
    fn doto_guards_the_second_path_and_then_lives_in_the_village() {
        for (stage, fight, want) in [(2, true, true), (2, false, false), (1, true, false)] {
            let mut w = World::camp_start(stage);
            w.story.set_fight(crate::enemy::Kind::Doto, fight);
            w.enter_route_boss_now();
            let boss = w.adv.dungeon.as_ref().and_then(|d| d.boss);
            assert_eq!(boss == Some(Kind::Doto), want, "길 {stage}, 싸움 {fight}");
        }
        let v = World::village(crate::village::State {
            doto: true,
            ..Default::default()
        });
        assert!(v.neighbors.iter().any(|n| n.who == Who::Doto));
        let v = World::village(crate::village::State::default());
        assert!(!v.neighbors.iter().any(|n| n.who == Who::Doto));
    }

    /// 다른 캐릭터로 마을을 걸으면 Naïl이 큰 나무 곁 이웃으로 서고, 곁에서 말을 걸 수 있다(0249).
    #[test]
    fn nail_stays_in_the_village_when_someone_else_walks() {
        let mut w = World::village(crate::village::State {
            nail: true,
            ..Default::default()
        });
        let at = w.neighbors.iter().find(|n| n.who == Who::Nail).unwrap().pos;
        w.player.pos = at + vec2(0.0, 14.0);
        assert_eq!(w.interactable(), Some(Interact::Talk(Who::Nail)));
        let v = World::village(crate::village::State::default());
        assert!(!v.neighbors.iter().any(|n| n.who == Who::Nail));
    }

    /// 콩이(0054): 마지막 길 끝 굴만 콩이가 지키고(싸울 때만), 이긴 뒤엔 마을에 있다.
    #[test]
    fn kongi_guards_the_last_path_and_then_lives_in_the_village() {
        for (stage, fight, want) in [
            (t::FINAL_STAGE, true, true),
            (t::FINAL_STAGE, false, false),
            (2, true, false),
        ] {
            let mut w = World::camp_start(stage);
            w.story.set_fight(crate::enemy::Kind::Kongi, fight);
            w.enter_route_boss_now();
            let boss = w.adv.dungeon.as_ref().and_then(|d| d.boss);
            assert_eq!(boss == Some(Kind::Kongi), want, "길 {stage}, 싸움 {fight}");
        }
        let v = World::village(crate::village::State {
            kongi: true,
            ..Default::default()
        });
        assert!(v.neighbors.iter().any(|n| n.who == Who::Kongi));
    }

    /// 무무(0275 P5): 넷째 길(옆 굴) 끝 굴만 무무가 지키고(싸울 때만 — 풀어 준 기록이면 없다), 다른 길엔 없다.
    #[test]
    fn mumu_guards_the_side_path_end() {
        for (stage, fight, want) in [
            (t::SIDE_STAGE, true, true),
            (t::SIDE_STAGE, false, false),
            (t::FINAL_STAGE, true, false),
        ] {
            let mut w = World::camp_start(stage);
            w.story.set_fight(crate::enemy::Kind::Mumu, fight);
            w.enter_route_boss_now();
            let boss = w.adv.dungeon.as_ref().and_then(|d| d.boss);
            assert_eq!(boss == Some(Kind::Mumu), want, "길 {stage}, 싸움 {fight}");
        }
    }

    /// 수수(0053)는 첫 쉼터에만 서 있고, 곁에서 말을 걸 수 있다.
    #[test]
    fn susu_stands_only_in_the_first_camp() {
        let w = World::camp_start(1);
        let susu = w
            .neighbors
            .iter()
            .find(|n| n.who == Who::Susu)
            .expect("수수");
        let mut w2 = World::camp_start(1);
        w2.player.pos = susu.pos + vec2(10.0, 0.0);
        assert_eq!(w2.interactable(), Some(Interact::Talk(Who::Susu)));
        let w = World::camp_start(2);
        assert!(!w.neighbors.iter().any(|n| n.who == Who::Susu));
    }

    /// QA 4차(0404): 마을 뿌리 길은 첫 쉼터를 지나쳐(0259) 쓰러지지 않는 런은 첫 쉼터의 수수를 못 만났다.
    /// 부탁할 차례·부탁이 열린 동안 수수는 마을 모닥불 곁에 온다 — 부탁을 듣고, 찾아 온 것을 돌려줄 수 있다.
    #[test]
    fn susu_is_reachable_on_a_run_that_never_falls() {
        use crate::profile::{key, Profile};
        use crate::quests::{self, Step, SUSU};
        // 마을 뿌리 길에서 칸을 골라 내려가면 첫 쉼터에 서지 않는다(전제).
        let mut v = World::village(crate::village::State::default());
        v.preview_first_route(0x5050, false);
        let at = v.adv.route.as_ref().unwrap().choices()[0];
        let mut w = World::field();
        w.open_glade();
        w.skip_glade_boss();
        assert!(w.descend_to_node(0x5050, at));
        while w.adv.fade.is_some() {
            w.adventure_pre();
        }
        assert_eq!(w.adv.place, Place::Dungeon, "첫 쉼터에 서지 않고 굴로 곧장");
        // 기록: 튜토리얼·보리까지 — 수수의 부탁이 아직 없다.
        let mut p = Profile::default();
        p.set(key::TUTORIAL);
        p.set(key::BORI_BACK);
        let village = |p: &Profile| {
            World::village(crate::village::State::of(
                p,
                crate::equipment::Character::Mole,
            ))
        };
        let susu_at = |w: &World| {
            w.neighbors
                .iter()
                .find(|n| n.who == Who::Susu)
                .map(|n| n.pos)
        };
        // 부탁할 차례: 마을 모닥불 곁에 와 있고, 곁에서 말을 걸면 수수(가까이 선 Naïl 자리보다 가까운 쪽).
        let mut w = village(&p);
        let seat = susu_at(&w).expect("부탁할 차례엔 마을에 수수");
        w.player.pos = seat + vec2(6.0, 4.0);
        assert_eq!(w.interactable(), Some(Interact::Talk(Who::Susu)));
        assert_eq!(quests::talk(Who::Susu, &p), Some((SUSU, Step::Ask)));
        quests::advance(&mut p, SUSU, Step::Ask);
        // 열린 동안: 수수는 마을에 남아 돌려받을 수 있고, 다른 이웃도 부탁한다(0405).
        assert_eq!(
            quests::talk(Who::Popo, &p),
            Some((quests::POPO, Step::Ask)),
            "함께 들어 둔다"
        );
        assert!(susu_at(&village(&p)).is_some(), "찾는 동안에도 마을에");
        p.set(&quests::key_of(SUSU, quests::FOUND));
        assert!(
            susu_at(&village(&p)).is_some(),
            "찾아 왔으면 마을에서 돌려준다"
        );
        assert_eq!(quests::talk(Who::Susu, &p), Some((SUSU, Step::Thanks)));
        quests::advance(&mut p, SUSU, Step::Thanks);
        // 돌려준 뒤: 방석만 남고 수수는 첫 쉼터로.
        let after = village(&p);
        assert!(susu_at(&after).is_none(), "돌려준 뒤엔 오지 않는다");
        assert!(after.adv.village.as_ref().unwrap().traces[SUSU], "방석");
    }

    /// 0404·0405: 다른 이웃의 부탁이 열려 있어도 수수는 마을에 와서 부탁한다(부탁은 함께 들어 둔다). 튜토리얼 전에는 없다.
    #[test]
    fn susu_comes_even_while_another_request_is_open() {
        use crate::profile::{key, Profile};
        use crate::quests::{self, Step};
        let mut p = Profile::default();
        assert!(!quests::susu_visits_village(&p), "튜토리얼 전");
        p.set(key::TUTORIAL);
        assert!(quests::susu_visits_village(&p));
        quests::advance(&mut p, quests::POPO, Step::Ask);
        assert!(quests::susu_visits_village(&p), "포포의 부탁이 열려 있어도");
        assert_eq!(quests::talk(Who::Susu, &p), Some((quests::SUSU, Step::Ask)));
        let v = World::village(crate::village::State::of(
            &p,
            crate::equipment::Character::Mole,
        ));
        assert!(v.neighbors.iter().any(|n| n.who == Who::Susu));
    }

    /// 보물 상자는 닿아도 열리지 않고, 곁에서 확인 버튼(`Interact::Chest`)으로 연다. 열린 상자는 다시 묻지 않는다.
    #[test]
    fn chest_opens_with_button_not_by_touch() {
        let mut w = World::new();
        let c = w.player.pos + vec2(14.0, 0.0);
        w.room.props.push(crate::room::Prop {
            rect: Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0),
            kind: PropKind::Chest { opened: false },
        });
        let i = w.room.props.len() - 1;
        for _ in 0..30 {
            w.tick(&crate::input::Actions::default());
        }
        assert_eq!(w.room.props[i].kind, PropKind::Chest { opened: false });
        assert_eq!(w.interactable(), Some(Interact::Chest(i)));
        w.open_chest(i);
        assert_eq!(w.room.props[i].kind, PropKind::Chest { opened: true });
        assert_eq!(w.stats.chests, 1);
        assert_eq!(w.interactable(), None);
        w.open_chest(i);
        assert_eq!(w.stats.chests, 1, "열린 상자는 다시 열리지 않는다");
    }

    /// 상자의 장신구는 가방으로 바로 가지 않고 상자 앞 바닥에 떨어진다(2026-10-29). 다가가 주우면 얻고, 줍지 않고 떠나면 가방으로.
    #[test]
    fn chest_charm_drops_on_the_floor_then_is_picked_up() {
        let mut w = World::new();
        w.inv.charm_pool = vec![0, 1];
        let c = w.player.pos + vec2(40.0, 0.0);
        w.room.props.push(crate::room::Prop {
            rect: Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0),
            kind: PropKind::Chest { opened: false },
        });
        let i = w.room.props.len() - 1;
        w.open_chest_as(i, true);
        assert!(
            !w.inv.gifts.iter().any(|g| matches!(g, Gift::Charm(_))),
            "바로 가방으로 가지 않는다"
        );
        let drop = w
            .pickups
            .iter()
            .find(|p| matches!(p.item, Gift::Charm(_)))
            .map(|p| p.pos)
            .expect("바닥에 떨어진다");
        assert!(drop.y > c.y, "상자 앞(아래)에");
        w.player.pos = drop;
        w.player.prev_pos = drop;
        for _ in 0..60 {
            w.tick(&crate::input::Actions::default());
        }
        assert!(w.pickups.is_empty());
        assert!(w.inv.gifts.iter().any(|g| matches!(g, Gift::Charm(_))));
    }

    /// 둥지 칸(0252): 끝 무리를 다 잡으면 쥬시 지렁이 하나 확정. 보통 굴 끝은 없다.
    #[test]
    fn nest_end_gives_a_juicy_worm() {
        let worms_after_end = |kind: NodeKind| {
            let mut w = World::camp_start(2);
            if let Some(r) = w.adv.route.as_mut() {
                r.layers[1][0].kind = kind;
                r.at = Some((1, 0));
            }
            w.enter_node();
            let end = w
                .adv
                .dungeon
                .as_ref()
                .and_then(|d| d.rooms.iter().find(|r| r.kind == RoomKind::Boss))
                .map(|r| r.at)
                .expect("끝방");
            let c = dungeon::room_rect(end).center();
            w.player.pos = c;
            w.player.prev_pos = c;
            for _ in 0..5 {
                w.tick(&crate::input::Actions::default());
            }
            assert!(w.room.doors_locked(), "끝방에 들어서면 잠긴다");
            w.enemies.clear();
            w.tick(&crate::input::Actions::default());
            w.loot.iter().filter(|l| l.kind == LootKind::Worm).count()
        };
        assert_eq!(worms_after_end(NodeKind::Nest), 1);
        assert_eq!(worms_after_end(NodeKind::Burrow), 0);
    }

    /// 상자(0251): 열에 아홉은 반딧불 한 줌, 하나는 물건 — 길 무기가 아직 없으면 그것, 있으면 장신구, 그것도 다 있으면 반딧불.
    #[test]
    fn chest_gives_glowbugs_or_the_road_weapon_then_a_charm() {
        let open = |gear: bool, road: Vec<usize>, pool: Vec<usize>| {
            let mut w = World::new();
            w.inv.charm_pool = pool;
            w.inv.road_weapons = road;
            let c = w.player.pos + vec2(40.0, 0.0);
            w.room.props.push(crate::room::Prop {
                rect: Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0),
                kind: PropKind::Chest { opened: false },
            });
            let i = w.room.props.len() - 1;
            w.open_chest_as(i, gear);
            let bugs = w
                .loot
                .iter()
                .filter(|l| l.kind == LootKind::Glowbug)
                .count();
            let items: Vec<Gift> = w.pickups.iter().map(|p| p.item).collect();
            (bugs, items)
        };
        let beetle = crate::equipment::BEETLE;
        let (bugs, items) = open(false, vec![beetle], vec![0, 1]);
        assert!(
            bugs >= t::CHEST_GLOWBUGS as usize && items.is_empty(),
            "90%: 반딧불"
        );
        let (_, items) = open(true, vec![beetle], vec![0, 1]);
        assert!(
            matches!(items[..], [Gift::Weapon(w)] if w == beetle),
            "10%: 길 무기 먼저"
        );
        let (_, items) = open(true, vec![], vec![0, 1]);
        assert!(
            matches!(items[..], [Gift::Charm(_)]),
            "무기가 있으면 장신구"
        );
        let (bugs, items) = open(true, vec![], vec![]);
        assert!(
            bugs >= t::CHEST_GLOWBUGS as usize && items.is_empty(),
            "다 있으면 반딧불"
        );
    }

    /// 마을의 큰 나무 밑동에 서면 재주 창(0047), 떨어지면 아니다.
    #[test]
    fn village_tree_base_is_interactable() {
        let mut w = World::village(crate::village::State::default());
        let y = w.adv.marks.iter().find(|(c, _)| *c == 'Y').unwrap().1;
        w.player.pos = y + vec2(0.0, 16.0);
        assert_eq!(w.interactable(), Some(Interact::Tree));
        w.player.pos = y + vec2(0.0, 80.0);
        assert_ne!(w.interactable(), Some(Interact::Tree));
    }

    #[test]
    fn camera_stays_in_bounds() {
        let mut w = World::field();
        for p in [vec2(0.0, 0.0), vec2(10_000.0, 10_000.0), w.room.center()] {
            w.player.pos = p;
            w.snap_cam();
            let b = w.cam_bounds();
            assert!(w.adv.cam.x >= b.x && w.adv.cam.x + t::VIEW_W <= b.right() + 0.01);
            assert!(w.adv.cam.y >= b.y && w.adv.cam.y + t::VIEW_H <= b.bottom() + 0.01);
        }
    }
}

#[cfg(test)]
mod economy_probe {
    use crate::dungeon::{self, Goal};
    use crate::room::PropKind;
    use crate::route::{NodeKind, Route};
    use crate::tuning as t;

    /// 경제 재기(0305): 런 하나(길 셋)를 여러 번 돌려 반딧불·런 씨앗의 기대값과 분포를 낸다.
    /// 처치(물결 남은 무리 다, 버티기 남은 무리는 70% 잡는다고 보고)·길의 주인·끝방 보상·상자(반딧불 90%)·
    /// 곁방 보상·부술 것·통로 방의 반딧불·숨은 자리(마을에서 내려가면 첫 쉼터는 지나치니 둘째·셋째 쉼터만)까지. 실타래 칸의 장신구·가게는 뺀다.
    /// `cargo test economy_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn economy_probe() {
        let n = 200u64;
        let mut runs_b: Vec<f32> = Vec::new();
        let mut runs_s: Vec<f32> = Vec::new();
        let mut road_b = [0.0f32; 3];
        let mut road_s = [0.0f32; 3];
        let (mut chests, mut bounties, mut kills) = (0.0f32, 0.0f32, 0.0f32);
        // 물건(무기·장신구) 기회·산딸기·지렁이(처치 산딸기는 체력에 달려 따로 — 처치 수로 본다).
        let (mut gear, mut berries, mut worms) = (0.0f32, 0.0f32, 0.0f32);
        let (mut gifts, mut elites, mut breaks) = (0.0f32, 0.0f32, 0.0f32);
        for seed in 0..n {
            let (mut b, mut s) = (0.0f32, 0.0f32);
            for stage in 1..=t::FINAL_STAGE {
                let (b0, s0) = (b, s);
                let rs = seed * 7919 + 13 + stage as u64 * 104_729;
                let r = Route::generate(rs, stage, false);
                let mut i = (rs as usize) % r.layers[0].len();
                for l in 0..r.layers.len() {
                    let node = &r.layers[l][i];
                    if node.kind != NodeKind::Spring {
                        let prm = r.params((l, i));
                        let prm = dungeon::Params {
                            biome: node.biome,
                            ..prm
                        };
                        let (d, room) = dungeon::generate(rs * 31 + l as u64, &prm);
                        for dr in &d.rooms {
                            let hold = dr.encounter == dungeon::Encounter::Hold;
                            let main = dr.enemies.iter().map(|e| (e.0, 1.0f32));
                            let rest = dr
                                .reserve
                                .iter()
                                .flatten()
                                .map(|e| (e.0, if hold { 0.7 } else { 1.0 }));
                            for (k, w) in main.chain(rest) {
                                let (lo, hi) = crate::loot::glowbugs_for(k);
                                let keep = if crate::bosses::of(k).is_some() {
                                    1.0
                                } else {
                                    t::KILL_LOOT_KEEP
                                };
                                b += (lo + hi) as f32 / 2.0 * keep * w;
                                worms += t::WORM_CHANCE * w;
                                s += k.species().seed_chance * keep * w;
                                kills += w;
                            }
                            match dr.bounty {
                                Some(dungeon::Bounty::Seeds) => s += t::BOUNTY_SEEDS as f32,
                                Some(dungeon::Bounty::Glowbugs) => b += t::BOUNTY_GLOWBUGS as f32,
                                // 버티기 방의 물건은 굴림 없이 물건(`chest_gift(true)`) — 이 런에 남은 것이 있으면.
                                Some(dungeon::Bounty::Gift) => {
                                    gear += 1.0;
                                    gifts += 1.0;
                                }
                                Some(dungeon::Bounty::Berry) => berries += 1.0,
                                None => {}
                            }
                            bounties += dr.bounty.is_some() as u8 as f32;
                            // 통로 방의 쉼 자리(0318).
                            if dr.nook.is_some() {
                                b += t::PASSAGE_GLOWBUGS as f32;
                            }
                        }
                        if let Some(k) = d.boss {
                            let (lo, hi) = crate::loot::glowbugs_for(k);
                            b += (lo + hi) as f32 / 2.0;
                            s += k.species().seed_chance;
                        }
                        match d.goal {
                            Goal::Boss => s += t::BOSS_SEEDS as f32,
                            Goal::Pack => s += t::PACK_SEEDS as f32,
                            _ => {}
                        }
                        if node.kind == NodeKind::Nest {
                            worms += 1.0;
                        }
                        if d.rooms.iter().any(|r| r.elite) {
                            gear += 1.0;
                            elites += 1.0;
                        }
                        for p in &room.props {
                            match p.kind {
                                PropKind::Chest { .. } => {
                                    s += (t::CHEST_SEEDS.0 + t::CHEST_SEEDS.1) as f32 / 2.0;
                                    b += (1.0 - t::CHEST_GEAR) * t::CHEST_GLOWBUGS as f32;
                                    gear += t::CHEST_GEAR;
                                    chests += 1.0;
                                }
                                PropKind::Breakable(_) => {
                                    s += t::BREAK_SEED;
                                    b += t::BREAK_GLOWBUG;
                                    berries += t::BREAK_BERRY;
                                    worms += t::BREAK_WORM;
                                    breaks += 1.0;
                                }
                                _ => {}
                            }
                        }
                    }
                    if l + 1 < r.layers.len() {
                        i = node.next[(rs as usize + l) % node.next.len()];
                    }
                }
                if stage > 1 {
                    b += t::CAMP_NOOK_BUGS as f32;
                    s += t::CAMP_NOOK_SEEDS as f32;
                }
                road_b[stage as usize - 1] += b - b0;
                road_s[stage as usize - 1] += s - s0;
            }
            runs_b.push(b);
            runs_s.push(s);
        }
        let nf = n as f32;
        for k in 0..3 {
            println!(
                "길 {}: 반딧불 {:.0}, 씨앗 {:.0}",
                k + 1,
                road_b[k] / nf,
                road_s[k] / nf
            );
        }
        let spread = |v: &mut Vec<f32>| {
            v.sort_by(|a, b| a.total_cmp(b));
            let m = v.iter().sum::<f32>() / v.len() as f32;
            format!(
                "평균 {m:.0} (p10 {:.0} · 중앙 {:.0} · p90 {:.0})",
                v[v.len() / 10],
                v[v.len() / 2],
                v[v.len() * 9 / 10]
            )
        };
        println!(
            "한 런(길 셋): 처치 {:.0}, 상자 {:.1}, 곁방 보상 {:.1}",
            kills / nf,
            chests / nf,
            bounties / nf
        );
        println!(
            "물건 기회 {:.2}(상자 {:.2} · 버티기 방 {:.2} · 실타래 {:.2}), 부술 것 {:.0}",
            gear / nf,
            chests / nf * t::CHEST_GEAR,
            gifts / nf,
            elites / nf,
            breaks / nf
        );
        println!(
            "산딸기(처치 말고) {:.1}, 지렁이 {:.1} — 처치 산딸기는 한 칸 깎였을 때 처치마다 {:.0}%",
            berries / nf,
            worms / nf,
            100.0 * (t::BERRY_BASE_CHANCE + t::BERRY_CHANCE_MISSING_ALL / t::PLAYER_HP as f32)
        );
        println!("반딧불 {}", spread(&mut runs_b));
        println!("런 씨앗 {}", spread(&mut runs_s));
    }

    /// 2장 들판의 경제 재기(0480): 지역 지도마다 서 있는 적을 다 잡으면, 발견한 굴 하나를 끝까지 돌면 얼마나 들어오나.
    /// 지키기·주인·읽을 것은 따로 더한다(기록). `cargo test field_economy_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn field_economy_probe() {
        use crate::world::World;
        let worth = |k: crate::enemy::Kind| {
            let (lo, hi) = crate::loot::glowbugs_for(k);
            (
                (lo + hi) as f32 / 2.0 * t::KILL_LOOT_KEEP,
                k.species().seed_chance * t::KILL_LOOT_KEEP,
            )
        };
        for r in 0..crate::wild::REGIONS.len() {
            let mut w = World::wild(r, None);
            let foes: Vec<_> = w.enemies.iter().map(|e| e.kind).collect();
            let (b, s) = foes.iter().fold((0.0, 0.0), |(b, s), k| {
                let (x, y) = worth(*k);
                (b + x, s + y)
            });
            let site = crate::atlas::site_of_region(r).map(|i| crate::atlas::SITES[i].id);
            println!(
                "지도 {r:>2} {site:?}: 적 {:>2} → 반딧불 {b:.0} · 씨앗 {s:.1}",
                foes.len()
            );
            if w.cave_mouth().is_none() {
                continue;
            }
            w.build_cave();
            let Some(d) = w.adv.dungeon.as_ref() else {
                continue;
            };
            let (mut b, mut s, mut n) = (0.0, t::PACK_SEEDS as f32, 0);
            for k in d
                .rooms
                .iter()
                .flat_map(|x| x.enemies.iter().chain(x.reserve.iter().flatten()))
                .map(|e| e.0)
            {
                let (x, y) = worth(k);
                b += x;
                s += y;
                n += 1;
            }
            println!("     굴(상자·부술 것 말고): 적 {n} → 반딧불 {b:.0} · 씨앗 {s:.1}");
        }
    }
}
