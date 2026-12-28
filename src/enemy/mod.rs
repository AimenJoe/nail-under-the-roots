//! 적: 뿌리에 물든 땅속 이웃. 종류(`Kind`)마다 행동 하나와 수치가 `species.rs` 표에 있다.
//! 행동: 돌격(쥐들), 던지기(다람쥐), 뛰어 덮치기(청설모), 보스 넷(대장·모모·도토·콩이). 플레이어 위치와 `Room`만 본다.

use macroquad::prelude::*;

use crate::combat::{self, Strike, StrikeKind};
use crate::room::Room;
use crate::species::{self, Behavior, Species};
use crate::tuning as t;

// 0169 R5: 상태 함수를 셋으로 나눴다 — 잡몹의 돌격(melee), 거리 두는 적(ranged), 보스의 수(boss). 본문은 그대로.
mod boss;
mod diver;
mod melee;
mod ranged;
pub use ranged::{ripple_radius, tongue_out};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// 들쥐: 기본 돌격.
    FieldMouse,
    /// 생쥐: 작고 빠르고 약하다. 떼로.
    HouseMouse,
    /// 시궁쥐: 크고 단단하고 세게 돌진.
    SewerRat,
    /// 다람쥐: 도토리를 던진다.
    Chipmunk,
    /// 청설모: 뛰어 덮친다.
    RedSquirrel,
    /// 튜토리얼 허수아비. 움직이지도 때리지도 않는다.
    Dummy,
    /// 튜토리얼 보스: 들쥐 대장(보리). 돌진 · 뛰어 찍기 · 부하 부르기(docs/decisions/0032).
    Chief,
    /// 첫 길의 보스: 물든 굴토끼 모모. 세 번 만난다(docs/decisions/0046).
    Momo,
    /// 둘째 길의 보스: 물든 청설모 도토. 던지고, 뛰고, 묻는다(docs/decisions/0052).
    Doto,
    /// 셋째 길의 보스: 물든 세띠아르마딜로 콩이. 굴러 튕기고, 웅크려 버틴다(docs/decisions/0054).
    Kongi,
    /// 굴토끼 옛 굴의 보스: 물든 어미 굴토끼 토끼풀. 발을 구르고, 두 번 차고, 뛰어 내려앉고, 고치에 실을 감는다(0165).
    Clover,
    /// 새 잡몹(0146): 뒤쥐(두 번 물기)·고슴도치(공으로 구르기)·두꺼비(혀)·박쥐(날며 내리꽂기)·실버섯(포자 구름).
    Shrew,
    Hedgehog,
    Toad,
    Bat,
    SporeCap,
    /// 물길 굴 잡몹(0275 P4): 가재(집게 찍기 + 맞으면 꼬리 쳐 뒤로 튀기)·소금쟁이(물 위에서 빠르고 물결 고리).
    Crayfish,
    Strider,
    /// 넷째 길(옆 굴, 0275 P5)의 주인: 물든 눈먼 늙은 도롱뇽 무무. 물줄기·미끄러져 돌진·꼬리로 물 내리치기.
    Mumu,
    /// 2장 햇볕 언덕의 주인(P4 시험 줄, `docs/chapter-2/regions.md` "황새 두두"): 길을 잃고 떠밀려 온 황새.
    /// 부리 찌르기(받아치면 부리가 박힌다)·날개 쓸기·날갯바람·가지 떨구기, 반 아래면 둥지로 가지를 붙잡으러 간다.
    /// 쓰러뜨려도 죽지 않고 주저앉는다(`Enemy::spent`, A3).
    Stork,
    /// 2장 물가 숲의 주인(0373, `regions.md` "주인 — 비버 다루"): 둑 목수 비버 다루. 통나무 굴리기(받아치면 되굴러가 다루를 친다)·
    /// 나무 쓰러뜨리기(쓰러진 나무는 벽)·갉아 돌진·꼬리 물결, 반 아래면 마당에 물이 차 섬 셋이 된다. 황새처럼 주저앉는다.
    Beaver,
    /// 2장 개미(0337, `regions.md` 잡몹 표): 체력 1, 셋~다섯이 줄지어 와 짧게 물고 늘어진다. 털기의 기본.
    Ant,
    /// 2장 언덕 잡몹(M4-3, `regions.md` 잡몹 표): 풍뎅이(앞막이·뒤집힘)·작은 거미(줄 곁에 숨었다 뛴다)·호박벌(정예 — 꽃 둘레·꽃가루·박힘).
    Beetle,
    Spider,
    Bumblebee,
    /// 2장 물가 숲 잡몹(M5-3): 물방개 — 얕은 물에 잠겼다 곁의 땅으로 솟는다(`Behavior::Diver`).
    DivingBeetle,
    /// 2장 수관 마을 잡몹(0385, `regions.md` 수관 마을 적 표): 송충이(천장에서 실을 타고 떨어진다)·말벌(날며 번갈아 침 돌진)·
    /// 하늘소(머리로 3칸 민다 — 벼랑으로, 뒤가 약점).
    Caterpillar,
    Wasp,
    Longhorn,
    /// 2장 잊힌 정원 잡몹(0422, `regions.md` 정원 적 표): 민달팽이(느리다 — 기어간 자리에 느려지는 자국)·사마귀(정예 — 낫 두 번, 뒷걸음).
    Slug,
    Mantis,
    /// 2장 수관 마을의 주인(0409, `regions.md` "까치 내외 마리와 모리"): 꼭대기 둥지의 까치 둘 — 같은 손(`Behavior::Magpie`).
    Mari,
    Mori,
    /// 2장 바람 너머 잡몹(0433, `regions.md` 바람 너머 적 표): 새끼 거미 — 체력 1, 줄을 타고 내려와 지키는 것을 턴다.
    Spiderling,
    /// 줄지기 거미(2장 바람 너머 정예, 0434): 거리를 두고 줄을 쏘아 발을 묶는다 — 두꺼비 혀의 손(`Behavior::Tongue`),
    /// 받아치면 줄이 되감겨 제가 묶인다.
    Ropekeeper,
    /// 2장 잊힌 정원의 주인(0423, `regions.md` "주인 — 어치 토리"): 참나무 밑에 도토리를 묻는 어치 — 날아다니다 내려앉았을 때만 맞는다.
    Jay,
    /// 2장 바람 너머의 주인(0437, `regions.md` "주인 — 바람길의 파수자, 조청 할배"): 바람 고개 가운데 섬의 늙은 거미 —
    /// 줄을 쏘고·다리로 찍고·바람을 불고, 2단계부터 섬을 잇는 줄을 끊는다. 쓰러지지 않는다(`spent` — 그 뒤 굵은 줄을 던진다).
    Warden,
}

/// 벽 쿵이 되는 박힘(0396·0399): 벽을 향한 빠르기가 `WALL_SLAM_SPEED` 넘고, 그 몫이 전체의 `WALL_SLAM_ANGLE`배(약 24°) 넘어야 —
/// 얕게 스치기만 하면 아니다. `out`은 벽이 밀어낸 쪽(벽의 바깥).
fn wall_slams(before: Vec2, out: Vec2) -> bool {
    let into = -before.dot(out);
    into >= t::WALL_SLAM_SPEED && into >= t::WALL_SLAM_ANGLE * before.length()
}

impl Kind {
    pub fn species(self) -> &'static Species {
        species::of(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    /// 돌격형: 플레이어 쪽으로 걷기.
    Approach,
    /// 돌격형: 돌진 예고(멈춰서 떨림).
    Windup { time: f32 },
    /// 돌격형: 돌진. 방향은 시작 시 고정.
    Charge { time: f32, dir: Vec2 },
    /// 돌격형: 돌진 뒤 멈춤(남은 시간).
    Rest { time: f32 },
    /// 원거리형: 거리 유지.
    Keep,
    /// 원거리형: 조준 예고.
    Aim { time: f32 },
    /// 뛰기형: 웅크림(예고). 착지할 자리를 정해 둔다.
    Crouch { time: f32, target: Vec2 },
    /// 뛰기형: 체공. `from`에서 `to`로 포물선.
    Leap { time: f32, from: Vec2, to: Vec2 },
    /// 공통: 경직(남은 시간).
    Stunned { time: f32 },
    /// 대장: 울부짖어 부하를 부른다(예고 뒤 Event::Summon). 도토: 땅을 판다(예고 뒤 Event::Bury).
    Howl { time: f32 },
    /// 모모: 땅속(맞지 않고 닿아도 안 아프다). 흙 둔덕이 플레이어를 따라오다 멈추고 떤다.
    Under { time: f32 },
    /// 모모: 튀어나옴. 첫머리에만 둘레 피해.
    Pop { time: f32 },
    /// 콩이: 웅크려 버티기. 발톱은 등딱지에 튕긴다(`guarding`).
    Guard { time: f32 },
    /// 두꺼비: 혀를 내민 채(시작 틱에 월드가 맞았는지 본다, 0146).
    Lash { time: f32, dir: Vec2 },
    /// 실버섯: 포자를 터뜨림(시작 틱에 월드가 구름을 놓는다, 0146).
    Puff { time: f32 },
    /// 토끼풀(0165): 뒷발 구르기 예고. 끝나면 `Event::Thump`(월드가 충격파와 실 그물을 놓는다).
    Thump { time: f32 },
    /// 토끼풀(0165): 고치로 가 실을 더 감는다(반 아래, 한 번). `CLOVER_THREAD_AT`에 `Event::Thread`(실 한 가닥).
    Gather { time: f32 },
    /// 가재(0275 P4): 꼬리를 쳐 곧게 뒤로 튄다(맞은 쪽에서 멀어지게). 벽에 박히면 오래 어질어질.
    Flip { time: f32, dir: Vec2 },
    /// 2장(M4-3): 손을 못 쓰는 동안 — 풍뎅이는 뒤집혀 버둥대고(배가 약점), 호박벌은 꽃줄기에 박혔다. 그 잡몹만의 칸(`frame::SPECIAL`).
    Down { time: f32 },
}

/// 플레이어의 타격을 받은 결과(0170 R10). 월드는 이것만 보고 연출·통계·소리를 낸다 — 종 규칙은 전부 `Enemy::receive` 안.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Struck {
    /// 닿지 않았다: 이미 이 스윙에 맞았다, 땅속, 모양 밖, 나는 박쥐에 솟구치기(0146).
    Miss,
    /// 등딱지·가시에 튕겼다(콩이·고슴도치, 0054): 발톱만. 플레이어가 밀려난다.
    Deflected,
    /// 맞았다. `dir`은 민 방향. `broke_guard`면 등딱지를 열었다(솟구치기·드릴·강공격, 0168).
    Hit { dir: Vec2, broke_guard: bool },
    /// 밀치기만 닿았다(0214): 피해·경직 없이 `dir`로 밀렸다.
    Shoved { dir: Vec2 },
    /// 물속의 물방개 위를 쳤다(M5-3): 피해 없이 물만 튄다. `flushed`면 놀라 튀어나와 뒤집혔다(강타·솟구치기·여는 타).
    Splashed { flushed: bool },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// 방에 나타나기를 마쳤다(땅에서 솟음 / 천장에서 떨어짐, 0257). 흙·먼지는 월드가.
    Arrived(Entry, Vec2),
    Charge,
    WallHit,
    Shoot,
    /// 뛰기형이 튀어 오름 / 내려앉음.
    Leap,
    Land,
    /// 대장이 부하를 부른다(월드가 생쥐를 둘레에 낳는다).
    Summon,
    /// 모모가 땅속으로 / 밖으로.
    Dig,
    Pop,
    /// 도토가 도토리를 묻었다(월드가 플레이어 발밑·둘레에 묻힌 도토리를 놓는다). 몇 개인지.
    Bury(usize),
    /// 두꺼비가 혀를 내밀었다 / 실버섯이 포자를 터뜨렸다(소리용, 판정은 월드가 상태로 본다).
    Tongue,
    Spore,
    /// 토끼풀이 발을 굴렀다(그 자리) / 실 한 가닥을 뻗었다(자리, 방향). 판정은 월드가(0165).
    Thump(Vec2),
    Thread(Vec2, Vec2),
    /// 소금쟁이가 다리로 물을 두드렸다(자리, 물 위였나, 0275 P4). 월드가 물결 고리를 놓는다.
    Ripple(Vec2, bool),
    /// 무무가 꼬리로 물을 내리쳤다(자리, 두 겹인가 — 2단계, 0275 P5). 월드가 큰 물결 고리를 놓는다.
    Slam(Vec2, bool),
    /// 황새의 날개 쓸기(2장 P4): 둘레 `STORK_SWEEP_R`를 한 번 친다(피함).
    Sweep(Vec2),
    /// 황새가 둥지의 가지를 떨군다(2장 P4): 플레이어 둘레에 `STORK_BRANCHES`개(X 원 — 피함).
    Branches,
    /// 까치의 날개로 밀기(0409): 그 자리 둘레 `MAGPIE_PUSH_R` 안의 플레이어를 둥지에서 바깥으로 민다(다치지 않는다 — 벼랑으로).
    Push(Vec2),
    /// 보스가 체력 반 아래에서 2단계로 깨어났다(그 자리, 0233). 한 싸움에 한 번.
    Rouse(Vec2),
    /// 몸의 번쩍이 켜졌다(0326, `STRIKE_CUE_LEAD`): 소리 '팅'.
    Glint,
    /// 호박벌이 꽃가루 구름을 터뜨렸다(그 자리, M4-3) — 월드가 `hazards.pollen`에 놓는다.
    Pollen(Vec2),
    /// 물방개가 물에 잠겼다 / 물에서 솟았다(그 자리, M5-3): 물보라·고리·'철썩'은 월드가.
    Dive(Vec2),
    /// 다루가 통나무를 밀었다(놓는 자리, 구르는 쪽 — 네 쪽 가운데 하나, 0373). 월드가 굴린다(`wild::Lodge`).
    RollLog(Vec2, Vec2),
    /// 다루가 갉던 나무가 쓰러졌다(밑동, 쓰러지는 쪽, 0373): 원판 셋 자리를 치고 벽으로 남는다.
    Fell(Vec2, Vec2),
    /// 어치가 도토리를 떨군다(0423): 플레이어 자리를 차례로 겨눈 원판 `JAY_ACORNS`개 — 놓는 것은 월드가(`jay::Grove`).
    Acorns,
    /// 어치가 볕 든 묻을 자리에 덩굴 벽을 일으킨다(0423).
    Raise,
    /// 어치가 내려앉아 도토리를 묻었다(그 자리 — 가장 가까운 묻을 자리에, 0423).
    Cache(Vec2),
    /// 어치가 가림막을 걷어 올렸다(가림막 자리, 0423).
    Pull(Vec2),
    /// 조청 할배가 다리로 찍었다(그 자리, 0437): 둘레 `WARDEN_STOMP_R`를 한 번 친다(피함).
    Stomp(Vec2),
}

/// 방에 나타나는 방법(0257): 그 자리에서 깨기 / 땅에서 솟기 / 천장에서 떨어지기.
/// 솟기·떨어지기 동안(`wake_delay`)은 맞지도 때리지도 않고 그림만 — 둔덕이 부풀거나 그림자가 커진다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Wake,
    Burrow,
    Drop,
}

pub struct Enemy {
    pub kind: Kind,
    pub pos: Vec2,
    pub prev_pos: Vec2,
    /// 걸어온 길이(px, 그림 전용): 걷기 칸을 시계가 아니라 걸음으로 넘긴다(0241).
    pub walked: f32,
    pub vel: Vec2,
    pub hp: i32,
    /// 처음 체력(실뜨기가 바꾼다). 막대·반 아래 판정은 이걸 본다.
    pub max_hp: i32,
    /// 예고 시간 배율(실뜨기 2단계)·걷기 배율(실뜨기 6단계).
    pub windup_mul: f32,
    /// 예고 중 겨눈 쪽을 돌리는 지금 빠르기(rad/s, 0254). 예고가 시작되면 0부터.
    pub turn_speed: f32,
    /// 돌진 띠 예고(2026-11-07, Knellroot 0070 10을 옮김): 채움이 예고 끝이 아니라 **몸이 플레이어에 닿는 순간** 다 찬다 —
    /// 거리마다 박자가 달라 헷갈리지 않게. 예고 동안 잰 "돌진 시작 → 닿기"까지의 초(길 밖이면 길 끝까지)·길이(px)·방향,
    /// 그리고 채움이 되돌아가지 않게 붙드는 값(`lane_fill`).
    pub lane_eta: f32,
    pub lane_len: f32,
    pub lane_dir: Vec2,
    pub lane_mem: f32,
    pub speed_mul: f32,
    /// 실뜨기를 이미 걸었나(월드가 새로 나온 적에 한 번).
    pub knotted: bool,
    /// 보스 2단계(0233): 체력 반 아래에서 한 번 깨어났다 — 예고·쉬기·걸음이 빨라지고 덜 멈칫한다.
    pub roused: bool,
    /// 가장 깊은 곳의 실 그림자(0263): 남은 시간(초). 0이면 보통 적.
    pub shade: f32,
    pub state: State,
    pub facing: Vec2,
    pub flash: f32,
    pub alive: bool,
    /// 마지막으로 맞은 스윙 번호. 같은 스윙에 두 번 맞지 않는다.
    pub last_hit_by: u32,
    /// 벽 쿵(0168): 강공격에 맞아 날아가는 동안 벽에 박히면 입을 피해(0 = 없음). 경직이 끝나면 사라진다.
    pub slam: i32,
    /// 이번 틱에 벽에 박혔다(월드가 소리·파편을 낸다).
    pub slammed: bool,
    /// 박힌 벽의 바깥쪽(벽 면에서 몸 쪽, 단위 벡터, 0395). 월드는 `pos - slam_wall × 반지름`(닿은 자리)에서 파편을 낸다.
    pub slam_wall: Vec2,
    /// 볼링(0267): 모모의 마무리 차기·강타에 날려 가는 남은 시간. 이 동안 빠르게 날면 부딪는 적을 친다(`World::bowl`).
    pub launched: f32,
    /// 볼링에 다시 맞기까지(같은 공에 몇 번씩 맞지 않게, 공 자신도 되받지 않게).
    pub bowl_cd: f32,
    /// 가시뿌리 덤불에 다시 찔리기까지(0258): 걷는 적은 덤불 위에 서 있으면 이 간격으로 찔린다.
    pub thorn_cd: f32,
    pub(crate) fire_cd: f32,
    /// 남은 독(초)과 다음 독 피해까지 남은 시간.
    pub poison: f32,
    poison_tick: f32,
    /// 붙은 도꼬마리(남은 초, 0358): 0보다 크면 이 적의 걸음·공격 시계가 `BURR_SLOW`배로 간다.
    pub burr: f32,
    /// 이번 틱에 독으로 쓰러졌다(월드가 처치로 센다).
    pub died_of_poison: bool,
    /// 필드의 적: 플레이어가 가까이 오거나 맞기 전까지 제자리.
    pub asleep: bool,
    /// 2장의 주인이 싸움을 그쳤다(A3 — 죽이지 않는다): 제자리에 주저앉아 움직이지도 맞지도 않는다.
    pub spent: bool,
    /// 어치(0485): 받아쳐져 바닥을 구르는 중(`JAY_TUMBLE`) — 묻거나 들여다보러 내려앉은 `Down`과 그림이 갈린다. 다음 수를
    /// 고를 때 걷힌다(`jay_next`). 규칙은 보지 않는다.
    pub rolled: bool,
    /// 조청 할배(0485): 풀린 뒤 줄다리 한끝에 앉았다(`World::seat_warden`) — 막 주저앉은 몸과 그림이 갈린다(매듭을 센다).
    /// 규칙은 보지 않는다.
    pub seated: bool,
    /// 자다가 깨는 거리. 보통은 `ENEMY_AGGRO_RADIUS`, 2장 들판의 보이는 적은 월드가 틱마다 넣는다(`WILD_WAKE`).
    pub aggro: f32,
    /// 던전 방: 이 시간 동안 제자리(들어온 플레이어가 자리 잡게).
    pub wake_delay: f32,
    /// 나타나는 방법과 그 길이(0257, `arrive`). `Wake`면 그냥 깨기를 기다린다.
    pub entry: Entry,
    entry_time: f32,
    /// 대장·모모: 다음 공격 차례, 대장이 부른 횟수, 모모가 남은 이어 뛰기.
    pub(crate) pattern: u32,
    pub(crate) summons: u32,
    chain: u32,
    /// 보스가 몇 번째 만남인가(모모: 1~3, 한 수씩 는다). 다른 적은 1.
    pub level: u8,
    /// 엘리트(실타래 칸, 0147): 체력 셋 배, 예고가 짧고 덜 밀린다.
    pub elite: bool,
    /// 흰 실 그물(0165)에 걸린 남은 시간. 걷는 속도가 `WEB_SLOW`배(나는 것·보스는 안 걸린다).
    pub webbed: f32,
    /// 토끼풀(0165): 지키는 자리의 가운데(아기들의 고치). 늘 여기와 플레이어 사이에 선다.
    pub guard: Option<Vec2>,
    /// 2장 지키기(S4): 이 싸움에 든 적 — 털기면 지킬 것으로 걷는다(`wild::Raider`, 월드가 `trail`로 걸린다).
    pub raid: Option<crate::wild::Raider>,
    /// 2장 보이는 적(S4): 제 자리 — 멀리 끌려가면 돌아가 다시 잔다(`wild::Leash`).
    pub leash: Option<crate::wild::Leash>,
    /// 잠기지 않는 싸움(0321): 이 적이 깨어난 열린 싸움방(굴의 칸). 문을 넘어 쫓아오고, 그 방은 이 적들이 다 쓰러져야 비워진다.
    pub home: Option<(i32, i32)>,
    /// 문을 넘어 쫓기(0321): 이번 틱에 길을 따라 걸을 쪽 — 플레이어가 안 보일 때만 월드가 준다(0이면 서서 기다린다).
    /// 걷는 동안은 공격을 고르지 않는다. 한 틱 쓰고 비운다.
    pub trail: Option<Vec2>,
    /// 가재(0275 P4): 다음 꼬리 튀기까지(초). 연달아 맞으면 한 번만 튄다.
    pub flip_cd: f32,
    /// 처음 놓인 자리(2장 호박벌의 꽃, M4-3 — 이 둘레를 돈다).
    pub origin: Vec2,
    /// 호박벌이 꽃 둘레를 도는 각(rad).
    pub orbit: f32,
    /// 알아챔 "!"(0346, 사장 2026-12-08): 열린 싸움의 적이 처음 문을 넘어 쫓기 시작하면 머리 위에 남은 시간. 한 번만(`alerted`).
    pub alert: f32,
    pub alerted: bool,
    /// 날아갈 자리(어치 0423): 걷어 올릴 가림막 — 없으면 None. 내려앉을 자리는 `origin`. 둘 다 월드가 틱마다 적는다(`World::grove_aim`).
    pub goal: Option<Vec2>,
}

pub struct Projectile {
    pub pos: Vec2,
    pub prev_pos: Vec2,
    pub vel: Vec2,
    pub alive: bool,
    /// 패링으로 되돌린 것: 적을 때리고 플레이어는 맞지 않는다.
    pub friendly: bool,
    /// 2장 T2 탄의 단: 쏜 자리의 단(비트, `Heights::mask`). 0이면 첫 틱에 정한다. 자기 단 밖(비탈로 올라가거나 턱 너머)으로
    /// 나가면 사라지고, 다른 단의 것은 맞히지 않는다.
    pub level: u8,
}

impl Projectile {
    pub fn radius(&self) -> f32 {
        t::PROJECTILE_RADIUS
    }

    pub fn update(&mut self, room: &Room, dt: f32) {
        self.prev_pos = self.pos;
        self.pos += self.vel * dt;
        if room.is_solid(self.pos, self.radius()) {
            self.alive = false;
        }
        if let Some(h) = room.heights.as_ref() {
            if self.level == 0 {
                self.level = h.mask(self.prev_pos);
            }
            // 비탈(두 단)에서 쏜 것은 들어선 단으로 좁힌다. 어느 단도 겹치지 않으면 땅·옆면에 막혔다.
            let here = h.mask(self.pos) & self.level;
            if here == 0 {
                self.alive = false;
            } else {
                self.level = here;
            }
        }
    }

    /// 이 탄이 `at`의 것에 닿을 수 있나(같은 단 — 높낮이가 없거나 단을 아직 모르면 늘).
    pub fn reaches(&self, room: &Room, at: Vec2) -> bool {
        self.level == 0
            || room
                .heights
                .as_ref()
                .is_none_or(|h| h.mask(at) & self.level != 0)
    }
}

/// 한 틱의 바깥 상황(0169 R5): 상태 함수들이 같은 것을 본다. `events`·`projectiles`는 월드의 것(빌림).
pub(super) struct Ctx<'a> {
    pub player_pos: Vec2,
    /// 플레이어를 노릴 수 있나(살아 있고 땅속이 아니다).
    pub targetable: bool,
    pub room: &'a Room,
    pub dt: f32,
    pub to_player: Vec2,
    pub dist: f32,
    pub dir_to_player: Vec2,
    pub projectiles: &'a mut Vec<Projectile>,
    pub events: &'a mut Vec<Event>,
}

impl Enemy {
    /// 예고 시간(종 수치 × 실뜨기 배율).
    /// 예고 동안 `want` 쪽으로 겨눈다(0254): 한 번에 휙 돌지 않고, 0에서 가속해 최대 빠르기까지만 돈다.
    /// `time`은 그 예고 상태의 지난 시간 — 첫 틱이면 빠르기를 0으로(새 예고).
    pub(super) fn aim_toward(&mut self, want: Vec2, time: f32, dt: f32) {
        if time <= dt * 1.5 {
            self.turn_speed = 0.0;
        }
        let want = want.normalize_or(self.facing);
        let cur = self.facing.normalize_or(want);
        self.turn_speed = (self.turn_speed + t::ENEMY_TURN_ACCEL * dt).min(t::ENEMY_TURN_MAX);
        let diff = cur.perp_dot(want).atan2(cur.dot(want));
        let step = self.turn_speed * dt;
        self.facing = if diff.abs() <= step {
            want
        } else {
            Vec2::from_angle(step * diff.signum()).rotate(cur)
        };
    }

    pub fn windup(&self) -> f32 {
        self.kind.species().windup * self.windup_mul
    }

    /// 실뜨기 매듭을 건다(한 번만): 체력·예고. `tells` = 포포의 응원 "공격 예고 길게"(0256)도 같이.
    pub fn apply_knots(&mut self, k: crate::knots::Knots, tells: f32) {
        if self.knotted {
            return;
        }
        self.knotted = true;
        self.max_hp = (self.max_hp as f32 * k.enemy_hp_mul()).ceil() as i32;
        if self.is_boss() {
            self.max_hp = (self.max_hp as f32 * k.boss_hp_mul()).ceil() as i32;
        }
        self.hp = self.max_hp;
        self.windup_mul *= k.windup_mul() * tells;
        self.speed_mul *= k.enemy_speed_mul();
    }

    /// 문을 넘어 쫓아오는 적인가(0321): 열린 싸움방에서 깨어났고, 걷는 종이다(실버섯처럼 제자리인 것은 방에 남는다).
    pub fn chases(&self) -> bool {
        self.home.is_some() && self.alive && !self.is_boss() && self.kind.species().speed > 0.0
    }

    /// 거리 지도를 따라 걷는 적인가(0327): 깨어 있고, 걷는 종이고, 날지 않는다. 보스는 빈 싸움터라 곧게 온다.
    pub fn walks_paths(&self) -> bool {
        self.alive
            && !self.asleep
            && !self.spent
            // 보스는 곧게 온다 — 황새(2장 P4)만 싸움터 한가운데 외나무를 돌아온다.
            // 다루(0373)는 쓰러진 나무·물 찬 마당을 돌아온다.
            && (!self.is_boss() || matches!(self.sp().behavior, Behavior::Stork | Behavior::Beaver))
            && !self.flying()
            && self.kind.species().speed > 0.0
    }

    /// 걷기(거리 맞추기) 속도(종 수치 × 실뜨기 배율).
    pub fn speed(&self) -> f32 {
        let web = if self.webbed > 0.0 { t::WEB_SLOW } else { 1.0 };
        let p2 = if self.roused { t::BOSS_P2_SPEED } else { 1.0 };
        self.kind.species().speed * self.speed_mul * web * p2
    }

    pub fn new(kind: Kind, pos: Vec2) -> Self {
        let sp = kind.species();
        let hp = sp.hp;
        // 물방개는 잠긴 채 시작한다(물 칸 위에 놓인다). 깨어도 `DIVER_UNDER_MIN`이 지나야 솟는다 — 처음 만날 때 덮치지 않는다.
        let state = if sp.behavior == Behavior::Diver {
            State::Under { time: 0.0 }
        } else {
            idle_of(sp.behavior)
        };
        Self {
            kind,
            pos,
            prev_pos: pos,
            walked: 0.0,
            vel: Vec2::ZERO,
            hp,
            max_hp: hp,
            windup_mul: 1.0,
            turn_speed: 0.0,
            lane_eta: 0.0,
            lane_len: 0.0,
            lane_dir: Vec2::ZERO,
            lane_mem: 0.0,
            speed_mul: 1.0,
            knotted: false,
            roused: false,
            shade: 0.0,
            state,
            facing: vec2(-1.0, 0.0),
            flash: 0.0,
            alive: true,
            last_hit_by: 0,
            fire_cd: sp.fire_every * 0.5,
            poison: 0.0,
            burr: 0.0,
            poison_tick: t::POISON_TICK,
            died_of_poison: false,
            slam: 0,
            slammed: false,
            slam_wall: Vec2::ZERO,
            launched: 0.0,
            bowl_cd: 0.0,
            thorn_cd: 0.0,
            asleep: false,
            spent: false,
            rolled: false,
            seated: false,
            aggro: t::ENEMY_AGGRO_RADIUS,
            wake_delay: 0.0,
            entry: Entry::Wake,
            entry_time: 0.0,
            pattern: 0,
            summons: 0,
            chain: 0,
            level: 1,
            elite: false,
            webbed: 0.0,
            guard: None,
            home: None,
            trail: None,
            raid: None,
            leash: None,
            flip_cd: 0.0,
            origin: pos,
            orbit: 0.0,
            alert: 0.0,
            alerted: false,
            goal: None,
        }
    }

    /// 지금 깨어 곧바로 덮친다(2장 작은 거미가 줄에 닿은 것을 느꼈다, M4-3): 다음 틱에 웅크린다.
    pub fn wake_now(&mut self) {
        self.asleep = false;
        self.wake_delay = 0.0;
        self.fire_cd = 0.0;
    }

    /// 엘리트로(0147). 실뜨기보다 먼저 건다(실뜨기는 배율을 곱한다).
    pub fn make_elite(&mut self) {
        self.elite = true;
        self.max_hp = (self.max_hp as f32 * t::ELITE_HP).ceil() as i32;
        self.hp = self.max_hp;
        self.windup_mul *= t::ELITE_WINDUP;
    }

    pub fn sp(&self) -> &'static Species {
        self.kind.species()
    }

    pub fn radius(&self) -> f32 {
        self.sp().radius
    }

    /// 지금 닿으면 플레이어가 입는 피해.
    pub fn contact_damage(&self) -> Option<i32> {
        match self.state {
            State::Charge { .. } => Some(self.sp().damage),
            // 내려앉기 직전 몇 틱.
            State::Leap { time, .. } if time >= self.sp().dash_time - t::LEAP_LAND_WINDOW => {
                Some(self.sp().damage)
            }
            State::Pop { time } if time < t::MOMO_POP_WINDOW => Some(self.sp().damage),
            _ => None,
        }
    }

    /// 공격 예고의 진행(0176 → 0179): 0 = 예고 시작, 1 = 공격이 나가는 순간. 예고 중이 아니면 None.
    /// 길이는 각 상태가 쓰는 식(`windup()`·배율·`thump_windup()`)과 같아 그림과 판정이 어긋나지 않는다.
    /// 그림은 공격 방향 안내(돌진 띠·조준 점선·내려앉을 자리) 자체가 적 쪽부터 차오른다(`render/fx.rs draw_telegraphs`).
    pub fn telegraph(&self) -> Option<f32> {
        let (time, dur) = match self.state {
            State::Windup { time } | State::Aim { time } | State::Crouch { time, .. } => {
                (time, self.windup())
            }
            // 황새의 날갯바람은 예고 그림 대신 싸움터의 바람 무늬가 알린다(`render/wild.rs`).
            State::Howl { .. } if self.sp().behavior == Behavior::Stork => return None,
            // 까치의 잡동사니 물어 오기(0409): 떨어질 자리 X 원이 따로 예고한다(`Yard::branches`).
            State::Howl { .. } if self.sp().behavior == Behavior::Magpie => return None,
            // 어치(0423): 도토리는 떨어질 자리 원판이, 덩굴은 일어설 자리가 따로 예고한다(`render/jay.rs`).
            State::Howl { .. } | State::Thump { .. } if self.sp().behavior == Behavior::Jay => {
                return None
            }
            // 조청 할배(0437): 바람은 싸움터의 바람 무늬가, 줄 끊기는 떠는 줄이 알린다(`render/warden.rs`).
            State::Howl { .. } if self.sp().behavior == Behavior::Warden => return None,
            // 다루의 갉기(0373): 갉는 동안 쓰러질 자리 원판 셋이 찬다.
            State::Gather { time } if self.sp().behavior == Behavior::Beaver => {
                (time, self.gnaw_time())
            }
            State::Howl { time } => {
                let m = if self.sp().behavior == Behavior::Doto {
                    t::DOTO_BURY_MUL
                } else {
                    t::CHIEF_HOWL_MUL
                };
                (time, self.windup() * m)
            }
            State::Thump { time } => (time, self.thump_windup()),
            _ => return None,
        };
        Some(tele_progress(time, dur))
    }

    /// 공격이 닿기까지 남은 초와 준비 전체의 초(0326, 몸의 번쩍이 본다). 곧게 오는 돌진은 예고 + **몸이 닿는 때**(`lane_eta`,
    /// 길 밖이면 길 끝), 그 밖은 예고 끝(뛰기의 웅크림·던지기의 조준·발 구르기). 준비 중이 아니면 None.
    pub fn strike_clock(&self) -> Option<(f32, f32)> {
        let (time, total) = match self.state {
            State::Windup { time } => (time, self.windup() + self.lane_eta),
            State::Charge { time, dir } if dir == self.lane_dir => {
                (self.windup() + time, self.windup() + self.lane_eta)
            }
            State::Aim { time } | State::Crouch { time, .. } => (time, self.windup()),
            // 울기(부하 부르기·도토리 묻기)는 맞는 공격이 아니라 빼고, 토끼풀의 발 구르기는 넣는다.
            // 어치의 덩굴 일으키기(0423)는 맞는 공격이 아니다.
            State::Thump { .. } if self.sp().behavior == Behavior::Jay => return None,
            State::Thump { time } => (time, self.thump_windup()),
            _ => return None,
        };
        let left = total - time;
        (left > 0.0).then_some((left, total))
    }

    /// 몸의 번쩍(0326): 켜져 있으면 진행 0..1. 닿기 `STRIKE_CUE_LEAD`초 전부터 `STRIKE_CUE_TIME`초 동안
    /// (준비가 짧으면 그 70% 앞에서).
    pub fn strike_cue(&self) -> Option<f32> {
        let (left, total) = self.strike_clock()?;
        let lead = t::STRIKE_CUE_LEAD.min(total * 0.7);
        let k = (lead - left) / t::STRIKE_CUE_TIME;
        (0.0..1.0).contains(&k).then_some(k)
    }

    /// 받아칠 수 있는 공격인가(0160): 곧게 오는 돌진(물기·구르기·내리꽂기도 `Charge`)만. 내려앉기·튀어나오기는
    /// 둘레 공격이라 안 된다. 예고도 띠·점선(황금) ↔ 고리(진홍, ✕)로 갈린다.
    pub fn parryable(&self) -> bool {
        match self.state {
            State::Charge { .. } => true,
            // 두꺼비 혀가 뻗는 동안도 곧게 오는 공격(0258) — 받아칠 위협으로 센다(박자 스냅을 건너뛴다).
            State::Lash { time, .. } => time <= t::TOAD_EXTEND_TIME,
            _ => false,
        }
    }

    /// 받아칠 수 있는 공격이 `player`에 닿기까지 남은 초(0375, Knellroot 0360 `parry_eta`를 옮김): 돌진 예고 중이거나
    /// 돌진 중이고 플레이어가 그 길 위에 있으면 예고 남은 시간 + 달려오는 시간, 혀가 뻗어 오는 줄 위면 0. 그 밖은 None —
    /// 둘레 공격(고리)·던지기 조준은 받아치는 것이 아니다(탄은 월드가 따로 본다).
    pub fn parry_eta(&self, room: &Room, player: Vec2, pr: f32) -> Option<f32> {
        if !self.alive {
            return None;
        }
        let speed = self.sp().dash_speed.max(1.0);
        let on_lane = |dir: Vec2| -> Option<f32> {
            let dir = dir.normalize_or_zero();
            let to = player - self.pos;
            let along = to.dot(dir);
            let side = (to - dir * along).length();
            let touch = self.radius() + pr;
            (along > 0.0 && side < touch)
                .then(|| (along - (touch * touch - side * side).sqrt()).max(0.0) / speed)
        };
        match self.state {
            State::Charge { dir, .. } => on_lane(dir),
            State::Windup { time } => {
                on_lane(self.facing).map(|run| (self.windup() - time).max(0.0) + run)
            }
            State::Lash { .. } if self.parryable() => {
                self.tongue_path(room, player, pr).then_some(0.0)
            }
            _ => None,
        }
    }

    /// 곧게 오는 공격의 방향(돌진·혀, 0258): 닿기 직전 받아치기(`PARRY_REACH`)가 다가오는 것인지 본다.
    pub fn strike_dir(&self) -> Option<Vec2> {
        match self.state {
            State::Charge { dir, .. } => Some(dir),
            State::Lash { dir, time } if time <= t::TOAD_EXTEND_TIME => Some(dir),
            _ => None,
        }
    }

    /// 돌진 띠 예고의 채움(0..1, 그림 전용): 예고 + 달려오는 시간을 한 막대로 채워 **몸이 닿기 `TELE_FULL_HOLD` 전에**
    /// 다 찬다(0285 → 0327: 닿는 순간이 아니라 사람 반응 시간만큼 먼저 — 다 찬 것을 보고 누르면 받아치기 창에 든다). 돌진 중에도 남은 길 동안 이어진다.
    /// 받아칠 위협·박자 스냅이 보는 `telegraph()`(예고 끝 기준)는 그대로다.
    pub fn lane_fill(&self) -> Option<f32> {
        let elapsed = match self.state {
            State::Windup { time } => time,
            State::Charge { time, dir } if dir == self.lane_dir => self.windup() + time,
            _ => return None,
        };
        let total = self.windup() + self.lane_eta;
        Some(tele_progress(elapsed, total).max(self.lane_mem))
    }

    /// 돌진 중 남은 띠의 길이(px). 벽에 튕겨 방향이 바뀌었거나(콩이) 몸 하나 남짓 남았으면 없다.
    pub fn lane_left(&self) -> Option<f32> {
        match self.state {
            State::Charge { time, dir } if dir == self.lane_dir => {
                let left = self.lane_len - time * self.sp().dash_speed;
                (left > self.radius()).then_some(left)
            }
            _ => None,
        }
    }

    /// 지금 겨눈 쪽으로 돌진하면 몸이 `player`에 닿기까지의 초와 길 길이(px). 길 밖이거나 벽이 먼저면 길 끝까지.
    pub(super) fn lane_eta_to(&self, room: &Room, player: Vec2) -> (f32, f32) {
        let sp = self.sp();
        let dir = self.facing.normalize_or(vec2(1.0, 0.0));
        let r = self.radius();
        let len = room.ray_len(self.pos, dir, r, sp.dash_speed * sp.dash_time);
        let to = player - self.pos;
        let along = to.dot(dir);
        let side = (to - dir * along).length();
        let touch = r + t::PLAYER_RADIUS;
        let reach = if along > 0.0 && side < touch {
            (along - (touch * touch - side * side).sqrt()).max(0.0)
        } else {
            f32::INFINITY
        };
        (reach.min(len) / sp.dash_speed.max(1e-3), len)
    }

    /// 피해 판정 반지름(내려앉는·튀어나오는 순간은 둘레까지).
    pub fn contact_radius(&self) -> f32 {
        match self.state {
            State::Leap { .. } | State::Pop { .. } => self.sp().land_radius,
            _ => self.radius(),
        }
    }

    /// 맞을 수 있나(땅속의 모모는 안 맞는다). 물방개는 잠긴 동안·물속 웅크림·솟는 동안도 안 맞는다(M5-3).
    /// 번갈아 찌르는 무리(말벌, 0385): 다음 겨눔을 적어도 `gap`초 미룬다.
    pub fn hold_turn(&mut self, gap: f32) {
        self.fire_cd = self.fire_cd.max(gap);
    }

    /// 이 틱(또는 다음 틱)에 겨누기 시작할 차례다.
    pub fn turn_due(&self, dt: f32) -> bool {
        self.fire_cd <= dt
    }

    /// 사마귀의 둘째 베기(0422 — 두 번 베기의 남은 수가 다 쓰인 돌진): 그림의 둘째 베기 칸.
    pub fn second_slash(&self) -> bool {
        self.kind == Kind::Mantis && self.chain == 0 && matches!(self.state, State::Charge { .. })
    }

    /// 천장에 매달려 자는 송충이(0385): 닿지 않는 높이 — 맞지 않고, 그림은 실에 늘어진 칸.
    pub fn hanging(&self) -> bool {
        self.asleep && self.kind == Kind::Caterpillar
    }

    pub fn hittable(&self) -> bool {
        // 어치(0423): 날고 있으면 발톱이 닿지 않는다 — 내려앉았을 때(묻기·버둥·들여다보기·가림막에 매달림)만.
        if self.sp().behavior == Behavior::Jay && self.flying() {
            return false;
        }
        !self.spent
            && !self.hanging()
            && !matches!(self.state, State::Under { .. })
            && !self.submerged()
            && self.arriving().is_none()
    }

    /// 물속(잠김·물속 웅크림·자는 동안)의 물방개 위를 친 타(M5-3): 피해는 없고 물만 튄다 — 헛친 게 아니라 "지금은 물속"이 보이게.
    /// 강타·솟구치기·등딱지를 여는 타는 물을 크게 쳐 놀라 튀어나와 `DIVER_FLUSHED`초 뒤집힌다(기다리지 않고 끌어내는 길).
    /// 솟는 중(`Leap`)은 물 밖이라 여기 없다 — 그냥 안 맞는다. 닿지 않았으면 None.
    fn splash_by(&mut self, s: &Strike) -> Option<bool> {
        let in_water =
            self.asleep || matches!(self.state, State::Under { .. } | State::Crouch { .. });
        if self.sp().behavior != Behavior::Diver
            || !in_water
            || !self.alive
            || self.arriving().is_some()
            || self.last_hit_by == s.id
            || matches!(
                s.kind,
                StrikeKind::Toss | StrikeKind::Shove | StrikeKind::Prick | StrikeKind::Burst
            )
            || !s
                .shape
                .overlaps_circle(self.pos, self.radius() + t::DIVER_SPLASH_R)
        {
            return None;
        }
        self.last_hit_by = s.id;
        self.asleep = false;
        let flushed = s.crush || matches!(s.kind, StrikeKind::Heavy | StrikeKind::Emerge);
        if flushed {
            self.flash = t::HIT_FLASH * 0.5;
            self.state = State::Down {
                time: t::DIVER_FLUSHED,
            };
        }
        Some(flushed)
    }

    /// 물방개가 물속이거나 솟는 중이다(M5-3): 맞지 않고, 그림은 잠긴 칸, 그림자도 없다.
    pub fn submerged(&self) -> bool {
        self.sp().behavior == Behavior::Diver
            && (self.asleep
                || matches!(
                    self.state,
                    State::Under { .. } | State::Crouch { .. } | State::Leap { .. }
                ))
    }

    /// 방에 나타난다(0257): `time`초 동안 솟거나 떨어지고, 끝나면 `Event::Arrived` 뒤 바로 움직인다.
    pub fn arrive(&mut self, entry: Entry, time: f32) {
        self.entry = entry;
        self.entry_time = time.max(0.01);
        self.wake_delay = time;
    }

    /// 나타나는 중이면 (방법, 진행 0..1).
    pub fn arriving(&self) -> Option<(Entry, f32)> {
        (self.entry != Entry::Wake && self.wake_delay > 0.0)
            .then(|| (self.entry, 1.0 - self.wake_delay / self.entry_time))
    }

    /// 날고 있다(박쥐, 0146): 솟구치기·솟구침 밀어내기가 닿지 않는다. 발톱·드릴은 닿는다.
    pub fn flying(&self) -> bool {
        match self.sp().behavior {
            // 말벌(0385): 침이 껍질에 박힌 동안은 땅에 있다.
            Behavior::Swooper => !matches!(self.state, State::Down { .. }),
            // 호박벌(M4-3): 꽃줄기에 박힌 동안은 땅에 있다.
            Behavior::Bumble => !matches!(self.state, State::Down { .. }),
            // 까치(0409): 받아쳐 바닥에서 버둥대는 동안만 땅에, 물러난 뒤엔 둥지에 앉는다.
            Behavior::Magpie => !matches!(self.state, State::Down { .. }) && !self.spent,
            // 어치(0423): 내려앉은 동안(`Down` — 묻기·버둥·들여다보기)과 가림막에 매달린 동안(`Guard`)만 땅에.
            Behavior::Jay => {
                !matches!(self.state, State::Down { .. } | State::Guard { .. }) && !self.spent
            }
            _ => false,
        }
    }

    /// 체공 높이(그리기용 px). 바닥 = 0. 박쥐는 늘 떠 있고, 내리꽂을 때 낮아진다.
    pub fn height(&self) -> f32 {
        // 천장에서 떨어지는 중(0257): 가만히 놓은 돌처럼 점점 빨리.
        if let Some((Entry::Drop, k)) = self.arriving() {
            let from = if self.kind == Kind::Caterpillar {
                t::CATER_HANG
            } else {
                t::DROP_HEIGHT
            };
            return from * (1.0 - k * k);
        }
        // 천장에 매달려 자는 송충이(0385).
        if self.hanging() {
            return t::CATER_HANG;
        }
        match self.state {
            State::Leap { time, .. } => {
                let k = (time / self.sp().dash_time).clamp(0.0, 1.0);
                4.0 * t::LEAP_HEIGHT * k * (1.0 - k)
            }
            State::Charge { .. } if self.flying() => t::BAT_HEIGHT * 0.4,
            _ if self.flying() => t::BAT_HEIGHT,
            _ => 0.0,
        }
    }

    /// 돌진이 플레이어에게 명중했을 때.
    pub fn on_hit_player(&mut self) {
        // 사마귀(0422): 첫 베기가 닿아도 둘째 베기가 따라온다(명세 "띠 둘") — 둘째가 닿으면 뒷걸음질.
        if let (Kind::Mantis, State::Charge { dir, .. }) = (self.kind, self.state) {
            if self.chain == 0 {
                self.state = State::Flip {
                    time: 0.0,
                    dir: -dir,
                };
            }
            return;
        }
        if matches!(self.state, State::Charge { .. }) {
            self.state = State::Rest {
                time: self.sp().rest,
            };
        }
    }

    pub fn update(
        &mut self,
        player_pos: Vec2,
        player_targetable: bool,
        room: &Room,
        dt: f32,
        projectiles: &mut Vec<Projectile>,
        events: &mut Vec<Event>,
    ) {
        self.prev_pos = self.pos;
        self.flash = (self.flash - dt).max(0.0);
        if self.spent {
            return;
        }
        self.thorn_cd = (self.thorn_cd - dt).max(0.0);
        self.flip_cd = (self.flip_cd - dt).max(0.0);
        self.tick_poison(dt);
        // 도꼬마리(0358): 붙어 있는 동안 이 적의 시간이 느리게 간다(걸음·예고·쉬기 모두 — 예고가 길어질 뿐 짧아지지 않는다).
        // 독·깜빡임은 위에서 제 시간으로 이미 셌다. 길의 주인은 덜 느려진다.
        let dt = if self.burr > 0.0 {
            self.burr = (self.burr - dt).max(0.0);
            dt * if self.is_boss() {
                t::BURR_SLOW_BOSS
            } else {
                t::BURR_SLOW
            }
        } else {
            dt
        };
        let sp = self.sp();
        if sp.behavior == Behavior::Dummy {
            // 허수아비: 넉백만 받고 제자리로 돌아오지 않는다. 경직은 즉시 푼다.
            // 강타 넉백은 한 틱에 몸 반지름보다 멀리 갈 수 있어 나눠 옮긴다(0381) — 안 그러면 벽에 박혔다.
            let from = self.pos;
            self.pos += self.vel * dt;
            combat::apply_friction(&mut self.vel, dt);
            let r = self.radius();
            room.sweep_circle(from, &mut self.pos, r);
            return;
        }
        let to_player = player_pos - self.pos;
        let dist = to_player.length();
        let dir_to_player = to_player.normalize_or_zero();
        // 보스는 가까이 와도 깨지 않는다(공터에 들어서면 모험이 깨운다).
        if self.asleep && player_targetable && dist < self.aggro && !self.is_boss() {
            self.asleep = false;
            // 송충이(0385): 천장에 매달려 자다가 깨면 실을 타고 떨어진다 — 떨어지는 동안은 안 맞고 안 아프다.
            if self.kind == Kind::Caterpillar {
                self.arrive(Entry::Drop, t::CATER_DROP_TIME);
            }
        }
        if self.wake_delay > 0.0 {
            self.wake_delay -= dt;
            if self.wake_delay <= 0.0 && self.entry != Entry::Wake {
                events.push(Event::Arrived(self.entry, self.pos));
                self.entry = Entry::Wake;
            }
        }
        if self.asleep || self.wake_delay > 0.0 {
            // 자는 동안은 넉백만(벽에 박히지 않게 나눠 옮긴다, 0381).
            let from = self.pos;
            self.pos += self.vel * dt;
            combat::apply_friction(&mut self.vel, dt);
            let r = self.radius();
            room.sweep_circle(from, &mut self.pos, r);
            return;
        }
        // 까치 내외(0409)는 반이 아니라 짝이 물러날 때 깬다(`World::magpie_tick` → `rouse_alone`).
        if self.is_boss()
            && !self.roused
            && self.alive
            && self.hurt_half()
            && self.sp().behavior != Behavior::Magpie
        {
            self.rouse(events);
        }

        // 문을 넘어 쫓기(0321): 플레이어가 안 보이면 공격을 고르지 않고 길을 따라 걷는다. 하던 공격·경직은 끝까지 한다.
        let trail = self
            .trail
            .take()
            .filter(|_| player_targetable && matches!(self.state, State::Approach | State::Keep));
        if let Some(dir) = trail {
            if dir != Vec2::ZERO {
                self.facing = dir;
                self.pos += dir * self.speed() * dt;
            }
            self.after_think(room, dt);
            return;
        }
        let mut c = Ctx {
            player_pos,
            targetable: player_targetable,
            room,
            dt,
            to_player,
            dist,
            dir_to_player,
            projectiles,
            events,
        };
        let was_charging = matches!(self.state, State::Charge { .. });
        let cue_before = self.strike_cue().is_some();
        match self.state {
            State::Stunned { time } => self.tick_stunned(&mut c, time),
            State::Approach
                if matches!(
                    sp.behavior,
                    Behavior::Chief
                        | Behavior::Momo
                        | Behavior::Doto
                        | Behavior::Kongi
                        | Behavior::Clover
                        | Behavior::Mumu
                        | Behavior::Stork
                        | Behavior::Beaver
                        | Behavior::Magpie
                        | Behavior::Jay
                        | Behavior::Warden
                ) =>
            {
                self.tick_boss_approach(&mut c)
            }
            State::Thump { time } => self.tick_thump(&mut c, time),
            State::Gather { time } => self.tick_gather(&mut c, time),
            State::Howl { time } => self.tick_howl(&mut c, time),
            State::Approach => self.tick_approach(&mut c),
            State::Windup { time } => self.tick_windup(&mut c, time),
            State::Charge { time, dir } => self.tick_charge(&mut c, time, dir),
            State::Rest { time } => self.tick_rest(&mut c, time),
            State::Keep => self.tick_keep(&mut c),
            State::Crouch { time, target } => self.tick_crouch(&mut c, time, target),
            State::Leap { time, from, to } => self.tick_leap(&mut c, time, from, to),
            State::Under { time } if sp.behavior == Behavior::Diver => self.tick_dive(&mut c, time),
            State::Under { time } => self.tick_under(&mut c, time),
            State::Guard { time } => self.tick_guard(&mut c, time),
            State::Pop { time } => self.tick_pop(&mut c, time),
            State::Lash { time, dir } => self.tick_lash(&mut c, time, dir),
            State::Puff { time } => self.tick_puff(&mut c, time),
            State::Aim { time } => self.tick_aim(&mut c, time),
            State::Flip { time, dir } => self.tick_flip(&mut c, time, dir),
            State::Down { time } => self.tick_down(&mut c, time),
        }
        // 돌진 띠의 채움은 되돌아가지 않는다(플레이어가 물러서 닿는 때가 늦어져도). 다시 겨누는 둘째 물기는 새로.
        if was_charging && matches!(self.state, State::Windup { .. }) {
            self.lane_mem = 0.0;
        }
        self.lane_mem = self.lane_fill().unwrap_or(0.0);
        if !cue_before && self.strike_cue().is_some() {
            c.events.push(Event::Glint);
        }
        self.after_think(room, dt);
    }

    /// 상태를 한 틱 돌린 뒤: 밀려난 속도·마찰·벽, 벽 쿵.
    fn after_think(&mut self, room: &Room, dt: f32) {
        self.launched = (self.launched - dt).max(0.0);
        self.bowl_cd = (self.bowl_cd - dt).max(0.0);
        let before = self.vel;
        let from = self.pos;
        self.pos += self.vel * dt;
        combat::apply_friction(&mut self.vel, dt);
        let r = self.radius();
        let meant = self.pos;
        let hit_wall = room.sweep_circle(from, &mut self.pos, r);
        // 벽 쿵(0168): 강공격 넉백으로 날아가다 벽에 박히면 한 번 더 아프고 튕긴다.
        if self.slam > 0 {
            // 벽이 밀어낸 쪽이 벽의 바깥(0395) — 날아온 쪽(대각선이면 벽과 어긋난다)이 아니라.
            let out = (self.pos - meant).normalize_or_zero();
            // 벽을 향한 빠르기만 센다(0396, 사장 "그냥 강타 맞아도 벽꽝처럼"): 벽을 따라 미끄러지며 스치기만 해도
            // 전체 빠르기로 쿵이 났다(15°로 스쳐도 피해 +1·멈춤·파편).
            // 0399: 빠르기 문턱은 낮추고(넉백이 마찰로 줄어 벽 가까이만 쿵이 났다) 스침은 각도로 거른다.
            if hit_wall && wall_slams(before, out) {
                let dmg = self.slam;
                self.slam = 0;
                self.slammed = true;
                self.slam_wall = out;
                let back = -before.normalize_or_zero();
                let stun = match self.state {
                    State::Stunned { time } => time.max(0.4),
                    _ => 0.4,
                };
                self.hurt(dmg, back, 70.0, stun);
            } else if !matches!(self.state, State::Stunned { .. }) || before.length() < 20.0 {
                self.slam = 0;
            }
        }
    }

    fn idle_state(&self) -> State {
        idle_of(self.sp().behavior)
    }

    /// 쓰러뜨린 센 타의 벽 쿵(0401): 지금 넉백으로 `WALL_SLAM_KILL_TIME`초 안에 벽에 박히면 닿은 몸 자리와 벽의 바깥.
    /// 산 적의 `after_think`와 같은 셈(빠르기·마찰·`wall_slams`)을 미리 돌린다 — 쓰러진 적은 그 틱에 치워져
    /// 날아가지 않으니, 월드가 몸을 벽까지 옮겨 거기서 쓰러뜨린다. 처음 닿는 벽에 곧게 박힐 때만.
    pub fn slam_ahead(&self, room: &Room) -> Option<(Vec2, Vec2)> {
        let r = self.radius();
        let (mut pos, mut vel) = (self.pos, self.vel);
        let mut left = t::WALL_SLAM_KILL_TIME;
        while left > 0.0 && vel.length() >= 20.0 {
            let before = vel;
            let from = pos;
            pos += vel * t::TICK_DT;
            combat::apply_friction(&mut vel, t::TICK_DT);
            let meant = pos;
            if room.sweep_circle(from, &mut pos, r) {
                let out = (pos - meant).normalize_or_zero();
                // 먼저 벽을 스치고 미끄러져 돌아가 박히는 길이면 옮기지 않는다 — 곧게 날아가 박힐 때만(모서리를 돌아
                // 한 번에 옮기면 벽을 건너뛴 것처럼 보인다).
                return wall_slams(before, out).then_some((pos, out));
            }
            left -= t::TICK_DT;
        }
        None
    }

    /// 발 구르기 예고(0165): 반 아래면 짧다. 실뜨기 배율은 그대로. 무무의 꼬리 내리치기(0275 P5)도 같은 상태.
    pub fn thump_windup(&self) -> f32 {
        if self.sp().behavior == Behavior::Mumu {
            return t::MUMU_SLAM_WINDUP * self.windup_mul;
        }
        if self.sp().behavior == Behavior::Beaver {
            return t::BEAVER_TAIL_WINDUP * self.windup_mul;
        }
        if self.sp().behavior == Behavior::Magpie {
            return t::MAGPIE_PUSH_WINDUP * self.windup_mul;
        }
        if self.sp().behavior == Behavior::Jay {
            return t::JAY_RAISE_WINDUP * self.windup_mul;
        }
        if self.sp().behavior == Behavior::Warden {
            return t::WARDEN_STOMP_WINDUP * self.windup_mul;
        }
        let base = if self.hurt_half() {
            t::CLOVER_THUMP_WINDUP_HURT
        } else {
            t::CLOVER_THUMP_WINDUP
        };
        base * self.windup_mul
    }

    /// 콩이·고슴도치가 공으로 말려 있다(웅크림·버티기·구르기): 발톱은 등딱지·가시에 튕긴다.
    pub fn guarding(&self) -> bool {
        matches!(self.sp().behavior, Behavior::Kongi | Behavior::Roller)
            && matches!(
                self.state,
                State::Windup { .. } | State::Charge { .. } | State::Guard { .. }
            )
    }

    /// 발톱이 등딱지에 튕겼다(패링 거울): 버티던 중이면 곧바로 굴러 온다(예고는 짧게).
    pub fn shell_hit(&mut self) {
        self.asleep = false;
        self.wake_delay = 0.0;
        self.flash = t::HIT_FLASH * 0.5;
        if let State::Guard { .. } = self.state {
            self.chain = self.kongi_bounces();
            self.state = State::Windup {
                time: self.windup() * t::KONGI_COUNTER_SKIP,
            };
        }
    }

    /// 솟구치기·드릴이 등딱지를 열었다: 오래 어질어질(피해는 따로 `hurt`).
    pub fn break_guard(&mut self) {
        self.chain = 0;
        self.state = State::Stunned {
            time: t::KONGI_BREAK_STUN,
        };
    }

    /// 패링에 받아쳐졌다: 구르던 콩이는 멈춰 어질어질(다른 보스는 `hurt`가 다룬다).
    pub fn on_parried(&mut self) {
        // 사마귀(0422 → 0438): 받아친 첫 칼도 둘째를 끊지 않는다 — "받아치기 둘"을 연습시킨다.
        // 밀려난 만큼 처음부터 다시 겨눈다(띠가 새로 차오른다). 둘째 칼을 받아치면 여느 멈칫.
        if self.kind == Kind::Mantis && self.chain > 0 {
            self.chain -= 1;
            self.state = State::Windup { time: 0.0 };
            return;
        }
        // 토끼풀(0165): 첫 발을 받아치면 둘째 차기가 끊긴다.
        if self.sp().behavior == Behavior::Clover {
            self.chain = 0;
        }
        // 까치(0409): 받아친 내리꽂기는 바닥에 떨어져 버둥댄다(`MAGPIE_FLOP`).
        if self.sp().behavior == Behavior::Magpie
            && matches!(self.state, State::Charge { .. } | State::Windup { .. })
        {
            self.vel = Vec2::ZERO;
            self.state = State::Down {
                time: t::MAGPIE_FLOP,
            };
            return;
        }
        // 어치(0423): 받아친 낮은 활강은 바닥을 구른다(`JAY_TUMBLE` — 명세 "2초 빈틈").
        if self.sp().behavior == Behavior::Jay
            && matches!(self.state, State::Charge { .. } | State::Windup { .. })
        {
            self.vel = Vec2::ZERO;
            self.rolled = true;
            self.state = State::Down {
                time: t::JAY_TUMBLE,
            };
            return;
        }
        // 황새(2장 P4): 받아친 부리가 땅에 박힌다 — 다리가 빈다.
        if self.sp().behavior == Behavior::Stork {
            self.state = State::Stunned {
                time: t::STORK_STUCK,
            };
            return;
        }
        // 풍뎅이·호박벌(M4-3): 받아친 돌진은 뒤집히고(풍뎅이) 박힌다(호박벌).
        if matches!(self.sp().behavior, Behavior::Beetle | Behavior::Bumble)
            && matches!(self.state, State::Charge { .. })
        {
            self.state = State::Down {
                time: self.down_time(),
            };
            return;
        }
        if matches!(self.sp().behavior, Behavior::Kongi | Behavior::Roller)
            && matches!(self.state, State::Charge { .. })
        {
            self.chain = 0;
            self.state = State::Rest {
                time: self.sp().wall_rest,
            };
        }
    }

    /// 손을 못 쓰는 시간(M4-3): 풍뎅이는 뒤집힘, 호박벌은 꽃줄기에 박힘.
    pub(super) fn down_time(&self) -> f32 {
        if self.sp().behavior == Behavior::Bumble {
            t::BEE_STUCK
        } else if self.sp().behavior == Behavior::Swooper {
            t::WASP_STUCK
        } else if self.sp().behavior == Behavior::Magpie {
            t::MAGPIE_FLOP
        } else {
            t::BEETLE_FLIP
        }
    }

    /// 체력이 반 아래(보스가 한 수 세진다).
    fn hurt_half(&self) -> bool {
        self.hp * 2 <= self.max_hp
    }

    /// 보스 2단계로 깨어난다(0233, 한 번): 예고가 짧아지고(`windup_mul`), 걸음·쉬기·멈칫은 `roused`를 보는 곳에서.
    /// 하던 동작은 그대로 잇는다 — 연출은 월드가 `Event::Rouse`로.
    fn rouse(&mut self, events: &mut Vec<Event>) {
        self.rouse_alone();
        events.push(Event::Rouse(self.pos));
    }

    /// 2단계로 깨어난다 — 연출은 부른 쪽이(까치 내외의 남은 하나, 0409: 월드가 짝이 물러난 것을 보고 부른다).
    pub fn rouse_alone(&mut self) {
        if self.roused {
            return;
        }
        self.roused = true;
        self.windup_mul *= t::BOSS_P2_WINDUP;
        self.flash = t::HIT_FLASH;
    }

    /// 공격 동작 중(예고 포함): 보스는 맞아도 멈추지 않는다(슈퍼아머). 피하고 빈틈에 때리는 보스.
    fn armored(&self) -> bool {
        self.is_boss()
            && matches!(
                self.state,
                State::Windup { .. }
                    | State::Charge { .. }
                    | State::Crouch { .. }
                    | State::Leap { .. }
                    | State::Howl { .. }
                    | State::Pop { .. }
                    | State::Aim { .. }
                    | State::Guard { .. }
                    | State::Thump { .. }
                    | State::Gather { .. }
            )
    }

    /// 보스(체력 막대를 화면에 따로 그린다).
    pub fn is_boss(&self) -> bool {
        matches!(
            self.sp().behavior,
            Behavior::Chief
                | Behavior::Momo
                | Behavior::Doto
                | Behavior::Kongi
                | Behavior::Clover
                | Behavior::Mumu
                | Behavior::Stork
                | Behavior::Beaver
                | Behavior::Magpie
                | Behavior::Jay
                | Behavior::Warden
        )
    }

    /// 플레이어의 타격 `s`를 받는다(0170 R10): 닿나, 튕기나, 맞으면 어느 쪽으로 밀리고 멈추나, 독·벽 쿵까지 — 종 규칙은 여기 한 곳.
    /// `origin`·`facing`은 플레이어 자리·방향(밀 방향을 정한다).
    pub fn receive(&mut self, s: &Strike, origin: Vec2, facing: Vec2) -> Struck {
        if let Some(flushed) = self.splash_by(s) {
            return Struck::Splashed { flushed };
        }
        if self.last_hit_by == s.id
            || !self.hittable()
            || !s.shape.overlaps_circle(self.pos, self.radius())
            // 나는 박쥐에는 솟구치기가 닿지 않는다(0146).
            || (self.flying() && s.kind == StrikeKind::Emerge)
            // 도토의 던지는 손은 적을 때리지 않는다 — 탄이 맞힌다(0195).
            || s.kind == StrikeKind::Toss
            // 나는 박쥐는 바닥 함정(플레이어가 깐 가시 덤불·묻은 도토리)에도 안 닿는다(0258).
            || (self.flying() && matches!(s.kind, StrikeKind::Prick | StrikeKind::Burst))
        {
            return Struck::Miss;
        }
        self.last_hit_by = s.id;
        // 회피의 밀치기(0214): 밀기만 — 피해·번쩍·경직이 없어 하던 동작(예고·돌진)은 그대로 이어진다. 보스는 덜 밀린다.
        if s.kind == StrikeKind::Shove {
            let dir = (self.pos - origin).normalize_or(facing);
            let boss = if self.is_boss() { t::SHOVE_BOSS } else { 1.0 };
            self.vel = dir * s.knockback * self.sp().knock_mul * boss;
            return Struck::Shoved { dir };
        }
        // 콩이의 등딱지(0054): 발톱은 튕긴다(패링 거울). 솟구치기(아래 배)·드릴은 뚫고 연다.
        // 강공격은 튕기지 않고 자세를 깬다(0168: 모으기 = 자세 깨기).
        let guarded = self.guarding();
        if guarded
            && matches!(
                s.kind,
                StrikeKind::Claw(_) | StrikeKind::Prick | StrikeKind::Bowl
            )
            && !s.crush
        {
            self.shell_hit();
            return Struck::Deflected;
        }
        // 풍뎅이(M4-3): 서 있을 때 앞에서 친 발톱은 등껍질에 튕긴다. 뒤집힌 동안은 배라 두 배로 아프다.
        let beetle = self.sp().behavior == Behavior::Beetle;
        let down = matches!(self.state, State::Down { .. });
        if beetle
            && !down
            && matches!(s.kind, StrikeKind::Claw(_) | StrikeKind::Bowl)
            && !s.crush
            && self
                .facing
                .normalize_or_zero()
                .dot((origin - self.pos).normalize_or_zero())
                > t::BEETLE_FRONT_COS
        {
            self.asleep = false;
            self.wake_delay = 0.0;
            self.flash = t::HIT_FLASH * 0.5;
            return Struck::Deflected;
        }
        let dir = (self.pos - origin).normalize_or_zero();
        let dir = if dir == Vec2::ZERO {
            facing
        } else if s.kind == StrikeKind::Drill {
            // 드릴은 앞으로 밀어 데려간다(옆으로 흩지 않는다).
            (facing * 1.6 + dir * 0.4).normalize()
        } else {
            dir
        };
        // 하늘소(0385): 뒤가 약점 — 몸이 보는 쪽의 반대에서 친 타는 세게.
        let rear = self.kind == Kind::Longhorn
            && self
                .facing
                .normalize_or_zero()
                .dot((origin - self.pos).normalize_or_zero())
                < t::LONGHORN_REAR_COS;
        let damage = if beetle && down {
            s.damage * t::BEETLE_BELLY_MUL
        } else if rear {
            s.damage * t::LONGHORN_REAR_MUL
        } else {
            s.damage
        };
        self.hurt(damage, dir, s.knockback, s.stun);
        // 솟구치기(아래에서)·강타·등딱지를 여는 타는 풍뎅이를 뒤집는다(1장의 등딱지를 여는 손과 같게).
        let flipped = beetle
            && !down
            && self.alive
            && (s.crush || matches!(s.kind, StrikeKind::Emerge | StrikeKind::Heavy));
        if flipped {
            self.state = State::Down {
                time: t::BEETLE_FLIP,
            };
        }
        let broke_guard = (guarded || flipped) && self.alive;
        if guarded && self.alive {
            self.break_guard();
        }
        if s.poison > 0.0 && self.alive {
            self.apply_poison(s.poison);
        }
        if s.burr > 0.0 && self.alive {
            self.burr = self.burr.max(s.burr);
        }
        // 벽 쿵(0168): 강공격 넉백으로 벽에 박히면 한 번 더. 콤보 마무리 타도(0402).
        if s.slams_wall() && self.alive {
            self.slam = t::WALL_SLAM_DAMAGE;
        }
        Struck::Hit { dir, broke_guard }
    }

    /// 독을 건다. 이미 걸려 있으면 더 긴 쪽.
    pub fn apply_poison(&mut self, secs: f32) {
        if self.poison <= 0.0 {
            self.poison_tick = t::POISON_TICK;
        }
        self.poison = self.poison.max(secs);
    }

    fn tick_poison(&mut self, dt: f32) {
        if self.poison <= 0.0 || !self.alive {
            return;
        }
        self.poison -= dt;
        self.poison_tick -= dt;
        if self.poison_tick <= 0.0 {
            self.poison_tick += t::POISON_TICK;
            self.hp -= 1;
            self.flash = t::HIT_FLASH * 0.5;
            if self.hp <= 0 && self.fall() {
                self.died_of_poison = true;
            }
        }
        if self.poison < 0.0 {
            self.poison = 0.0;
        }
    }

    /// 피격. 넉백 방향은 단위 벡터. 무거운 종은 덜 밀린다. 체공 중엔 떨어진다(그 자리에서 경직).
    /// 대장: 공격 중엔 멈추지 않고, 아닐 때도 짧게만 멈칫한다. 피해 0(패링·밀어내기)은 그대로 멈춘다 — 패링이 보상.
    /// 가재 집게(0452): `at` 쪽으로 끌려와 몸 사이가 `gap`px 남는 자리에 선다. 속도 = 남은 거리 × 넉백 마찰
    /// (마찰로 서는 거리가 그 거리), `PINCER_PULL_MAX`까지. 무게(`knock_mul`)만큼 덜 끌려오고, 보스는 끌려오지 않는다.
    pub fn pull_toward(&mut self, at: Vec2, gap: f32) {
        if self.is_boss() {
            return;
        }
        // 가재는 맞은 순간 꼬리를 쳐 멀어지려 한다(0275 P4) — 집게에 잡힌 몸은 못 빠져나가고 끌려와 멈칫한다(QA 0459).
        if self.sp().behavior == Behavior::Pincer && matches!(self.state, State::Flip { .. }) {
            self.state = State::Stunned {
                time: t::PINCER_HOLD,
            };
        }
        let to = at - self.pos;
        let far = to.length() - self.radius() - gap;
        if far <= 0.0 {
            self.vel = Vec2::ZERO;
            return;
        }
        let speed =
            (far * t::KNOCKBACK_FRICTION).min(t::PINCER_PULL_MAX) * self.sp().knock_mul.min(1.0);
        self.vel = to.normalize_or_zero() * speed;
    }

    pub fn hurt(&mut self, dmg: i32, knock_dir: Vec2, knockback: f32, stun: f32) {
        self.asleep = false;
        self.wake_delay = 0.0;
        self.hp -= dmg;
        self.flash = t::HIT_FLASH;
        let elite = if self.elite { t::ELITE_KNOCK } else { 1.0 };
        self.vel = knock_dir * knockback * self.sp().knock_mul * elite;
        if self.is_boss() && dmg > 0 {
            let stun = stun * if self.roused { t::BOSS_P2_STUN } else { 1.0 };
            let stuck = matches!(self.state, State::Stunned { time } if self.sp().behavior == Behavior::Stork && time > stun * t::CHIEF_STUN_MUL)
                // 받아쳐 바닥에서 버둥대는 까치(0409)는 맞아도 그 시간을 지킨다.
                || matches!(self.state, State::Down { .. } | State::Guard { .. } if matches!(self.sp().behavior, Behavior::Magpie | Behavior::Jay));
            if !self.armored() && !stuck {
                // 황새의 박힌 부리(2장 P4)는 맞아도 빨리 빠지지 않는다 — 위 `stuck`.
                let left = match self.state {
                    // 벽에 박고 어질어질한 동안은 그 시간을 지킨다(빈틈을 맞아서 줄이지 않는다).
                    State::Rest { time } => time,
                    _ => 0.0,
                };
                self.state = if left > stun * t::CHIEF_STUN_MUL {
                    State::Rest { time: left }
                } else {
                    State::Stunned {
                        time: stun * t::CHIEF_STUN_MUL,
                    }
                };
            }
        } else if self.sp().behavior == Behavior::Pincer && dmg > 0 && self.flip_cd <= 0.0 {
            // 가재(0275 P4): 맞으면 멈칫하지 않고 꼬리를 쳐 맞은 쪽에서 곧게 멀어진다(실제 가재의 꼬리 치기 탈출).
            self.flip_cd = t::CRAY_FLIP_CD;
            self.vel = Vec2::ZERO;
            self.state = State::Flip {
                time: 0.0,
                dir: knock_dir.normalize_or(-self.facing),
            };
        } else if matches!(self.state, State::Down { .. }) {
            // 뒤집힌·박힌 동안(M4-3)은 맞아도 그대로 — 남은 시간을 지킨다(빈틈을 맞아서 줄이지 않는다).
        } else {
            self.state = State::Stunned { time: stun };
        }
        if self.hp <= 0 {
            self.fall();
        }
    }

    /// 체력이 다했다. 보통은 쓰러지고(true), 황새(2장 P4)는 쓰러지지 않고 그 자리에 주저앉는다(`spent` — false):
    /// 이 싸움은 이기는 것이 아니라 바람이 그치는 것이다(`regions.md` "주인 — 황새 두두" 끝).
    fn fall(&mut self) -> bool {
        if matches!(
            self.sp().behavior,
            Behavior::Stork
                | Behavior::Beaver
                | Behavior::Magpie
                | Behavior::Jay
                | Behavior::Warden
        ) {
            self.hp = 0;
            self.spent = true;
            self.vel = Vec2::ZERO;
            self.state = State::Rest { time: 0.0 };
            return false;
        }
        self.alive = false;
        true
    }

    pub fn state_name(&self) -> &'static str {
        match self.state {
            State::Approach => "approach",
            State::Windup { .. } => "windup",
            State::Charge { .. } => "CHARGE",
            State::Rest { .. } => "rest",
            State::Keep => "keep",
            State::Aim { .. } => "aim",
            State::Crouch { .. } => "crouch",
            State::Leap { .. } => "LEAP",
            State::Stunned { .. } => "stunned",
            State::Howl { .. } => "HOWL",
            State::Under { .. } => "under",
            State::Pop { .. } => "POP",
            State::Guard { .. } => "GUARD",
            State::Lash { .. } => "LASH",
            State::Puff { .. } => "PUFF",
            State::Thump { .. } => "THUMP",
            State::Gather { .. } => "gather",
            State::Flip { .. } => "FLIP",
            State::Down { .. } => "DOWN",
        }
    }
}

fn idle_of(b: Behavior) -> State {
    match b {
        Behavior::Charger
        | Behavior::Chief
        | Behavior::Momo
        | Behavior::Doto
        | Behavior::Kongi
        | Behavior::Clover
        | Behavior::Mumu
        | Behavior::Stork
        | Behavior::Beaver
        | Behavior::Magpie
        | Behavior::Jay
        | Behavior::Warden
        | Behavior::Darter
        | Behavior::Roller
        | Behavior::Beetle
        | Behavior::Pincer => State::Approach,
        Behavior::Shooter
        | Behavior::Lurker
        | Behavior::Bumble
        | Behavior::Leaper
        | Behavior::Tongue
        | Behavior::Swooper
        | Behavior::Spore
        | Behavior::Skater
        | Behavior::Diver => State::Keep,
        Behavior::Dummy => State::Rest { time: f32::MAX },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 황새(2장 P4): 받아친 찌르기는 부리가 박혀 `STORK_STUCK` 빈틈 — 그동안 맞아도 빨리 빠지지 않는다.
    #[test]
    fn stork_parried_thrust_sticks_the_beak() {
        let mut e = Enemy::new(Kind::Stork, vec2(100.0, 100.0));
        e.state = State::Charge {
            time: 0.0,
            dir: vec2(1.0, 0.0),
        };
        e.hurt(0, vec2(-1.0, 0.0), t::PARRY_KNOCKBACK, t::PARRY_STUN);
        e.on_parried();
        assert!(matches!(e.state, State::Stunned { time } if time == t::STORK_STUCK));
        e.hurt(1, vec2(-1.0, 0.0), 100.0, t::PARRY_STUN);
        assert!(
            matches!(e.state, State::Stunned { time } if time == t::STORK_STUCK),
            "맞아도 박힌 채"
        );
    }

    /// 반 아래의 황새는 `STORK_GRAB_EVERY`번째 수마다 한 번 둥지로 가지를 붙잡으러 간다(같은 자리에서 두 번은 아니다).
    #[test]
    fn roused_stork_goes_for_the_nest_every_few_moves() {
        let mut e = Enemy::new(Kind::Stork, vec2(100.0, 100.0));
        e.guard = Some(vec2(140.0, 100.0));
        let mut ev = Vec::new();
        e.pattern = t::STORK_GRAB_EVERY;
        assert!(
            !matches!(e.stork_next(10.0, &mut ev), State::Gather { .. }),
            "반 위면 안 간다"
        );
        e.pattern = t::STORK_GRAB_EVERY;
        e.roused = true;
        assert!(matches!(e.stork_next(10.0, &mut ev), State::Gather { .. }));
        assert!(
            !matches!(e.stork_next(10.0, &mut ev), State::Gather { .. }),
            "한 번만"
        );
        // 붙잡기는 걷는 동안도 시계가 간다 — 외나무에 막혀도 빈틈은 `STORK_GRAB_TIME`에서 끝난다.
        e.state = State::Gather { time: 0.0 };
        let room = Room::new();
        let mut shots = Vec::new();
        let mut left = 0;
        while matches!(e.state, State::Gather { .. }) && left < 1000 {
            e.update(
                vec2(60.0, 100.0),
                true,
                &room,
                t::TICK_DT,
                &mut shots,
                &mut ev,
            );
            left += 1;
        }
        let secs = left as f32 * t::TICK_DT;
        assert!((secs - t::STORK_GRAB_TIME).abs() < 0.05, "{secs}");
    }

    /// 웅덩이 네 칸(왼쪽)과 그 곁의 마른 땅 — 물방개 시험의 방.
    fn diver_room() -> Room {
        let mut room = Room::new();
        room.pools = vec![
            vec2(40.0, 100.0),
            vec2(56.0, 100.0),
            vec2(40.0, 116.0),
            vec2(56.0, 116.0),
        ];
        room
    }

    /// 물방개(M5-3): 잠긴 채 시작해 안 맞고, `DIVER_UNDER_MIN` 전에는 솟지 않는다(처음 만날 때 덮치지 않는다).
    /// 솟을 때는 물속 웅크림(원판 예고) → 땅으로 뛰기 — 그동안도 안 맞고, 내려앉아 버둥대는 동안(`Rest`)부터 맞는다.
    /// 그 뒤 가장 가까운 물로 걸어가 다시 잠긴다.
    #[test]
    fn diving_beetle_surfaces_onto_land_and_goes_back() {
        let room = diver_room();
        let mut e = Enemy::new(Kind::DivingBeetle, vec2(48.0, 108.0));
        let player = vec2(100.0, 108.0);
        let (mut shots, mut ev) = (Vec::new(), Vec::new());
        assert!(matches!(e.state, State::Under { .. }) && !e.hittable());
        let mut tick =
            |e: &mut Enemy| e.update(player, true, &room, t::TICK_DT, &mut shots, &mut ev);
        let mut n = 0;
        while matches!(e.state, State::Under { .. }) && n < 600 {
            tick(&mut e);
            n += 1;
        }
        assert!(
            n as f32 * t::TICK_DT >= t::DIVER_UNDER_MIN - 0.05,
            "일찍 솟았다: {n}틱"
        );
        assert!(matches!(e.state, State::Crouch { .. }), "{:?}", e.state);
        assert!(
            !e.hittable() && e.telegraph().is_some(),
            "물속 웅크림은 예고만, 안 맞는다"
        );
        while !matches!(e.state, State::Rest { .. }) && n < 1200 {
            assert!(!e.hittable(), "솟는 동안 안 맞는다: {:?}", e.state);
            tick(&mut e);
            n += 1;
        }
        assert!(
            e.hittable() && !diver::swims_at(&room, e.pos),
            "땅에서 버둥 — 맞는다"
        );
        while !matches!(e.state, State::Under { .. }) && n < 2400 {
            tick(&mut e);
            n += 1;
        }
        assert!(
            matches!(e.state, State::Under { .. }),
            "물로 돌아가 잠긴다: {:?}",
            e.state
        );
        assert!(diver::swims_at(&room, e.pos));
    }

    /// 물방개(M5-3): 물속을 친 발톱은 물만 튄다(피해 없음). 강타·솟구치기는 물을 쳐 끌어내 뒤집는다 — 그때부터 맞는다.
    #[test]
    fn diving_beetle_splash_and_flush() {
        let mut e = Enemy::new(Kind::DivingBeetle, vec2(48.0, 108.0));
        let hp = e.hp;
        let claw = strike(StrikeKind::Claw(0), e.pos, 1);
        assert_eq!(
            e.receive(&claw, vec2(70.0, 108.0), vec2(-1.0, 0.0)),
            Struck::Splashed { flushed: false }
        );
        assert_eq!(e.hp, hp);
        assert!(matches!(e.state, State::Under { .. }));
        let mut heavy = strike(StrikeKind::Heavy, e.pos, 2);
        heavy.id = 8;
        assert_eq!(
            e.receive(&heavy, vec2(70.0, 108.0), vec2(-1.0, 0.0)),
            Struck::Splashed { flushed: true }
        );
        assert_eq!(e.hp, hp, "끌어내는 타는 피해 없이 뒤집기만");
        assert!(matches!(e.state, State::Down { .. }) && e.hittable());
        let mut next = strike(StrikeKind::Claw(0), e.pos, 1);
        next.id = 9;
        assert!(matches!(
            e.receive(&next, vec2(70.0, 108.0), vec2(-1.0, 0.0)),
            Struck::Hit { .. }
        ));
        assert_eq!(e.hp, hp - 1);
    }

    /// 황새는 체력이 다해도 쓰러지지 않고 주저앉는다(살아 있되 맞지 않고 움직이지 않는다).
    #[test]
    fn stork_sits_down_instead_of_falling() {
        let mut e = Enemy::new(Kind::Stork, vec2(100.0, 100.0));
        e.hurt(999, vec2(1.0, 0.0), 100.0, t::PARRY_STUN);
        assert!(e.alive && e.spent && !e.hittable());
        assert!(e.telegraph().is_none() && e.contact_damage().is_none());
    }

    /// 회피의 밀치기(0214): 피해·번쩍·경직 없이 밀리기만 하고, 하던 공격 예고는 그대로 이어진다.
    #[test]
    fn shove_pushes_without_hurting_or_interrupting() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(60.0, 50.0));
        e.asleep = false;
        e.state = State::Windup { time: 0.1 };
        let hp = e.hp;
        let s = Strike {
            id: 7,
            kind: StrikeKind::Shove,
            shape: crate::combat::Shape::Circle {
                center: vec2(50.0, 50.0),
                r: t::SHOVE_RADIUS,
            },
            damage: 0,
            knockback: t::SHOVE_KNOCK,
            stun: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: false,
            src: 0,
        };
        let got = e.receive(&s, vec2(50.0, 50.0), vec2(1.0, 0.0));
        assert!(matches!(got, Struck::Shoved { dir } if dir.x > 0.99));
        assert_eq!(e.hp, hp);
        assert_eq!(e.flash, 0.0);
        assert_eq!(e.state, State::Windup { time: 0.1 }, "예고를 끊지 않는다");
        assert!(e.vel.x > 0.0, "밀린다");
    }

    /// 공격 예고의 진행(0179): 예고 시작 0, 끝 1, 공격 중·서 있을 때는 없음.
    #[test]
    fn telegraph_progress_follows_the_windup() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(50.0, 50.0));
        assert_eq!(e.telegraph(), None);
        e.state = State::Windup { time: 0.0 };
        assert_eq!(e.telegraph(), Some(0.0));
        e.state = State::Windup { time: e.windup() };
        assert_eq!(e.telegraph(), Some(1.0));
        // 다 찬 그림은 공격 `TELE_FULL_HOLD`초 전부터 보인다(0188): 그 직전까진 고르게 차오르고, 그 뒤로는 1.
        let lead = t::TELE_FULL_HOLD.min(e.windup() * t::TELE_FULL_SHARE);
        e.state = State::Crouch {
            time: (e.windup() - lead) * 0.5,
            target: Vec2::ZERO,
        };
        assert!((e.telegraph().unwrap() - 0.5).abs() < 1e-5);
        e.state = State::Windup {
            time: e.windup() - lead * 0.5,
        };
        assert_eq!(e.telegraph(), Some(1.0), "공격 직전엔 다 찬 채로");
        e.state = State::Windup {
            time: e.windup() - lead - 0.02,
        };
        assert!(e.telegraph().unwrap() < 1.0, "그 전엔 아직 덜 찼다");
        e.state = State::Aim { time: 0.0 };
        assert_eq!(e.telegraph(), Some(0.0));
        e.state = State::Charge {
            time: 0.0,
            dir: vec2(1.0, 0.0),
        };
        assert_eq!(e.telegraph(), None, "공격 중엔 예고 없음");
    }

    fn strike(kind: StrikeKind, at: Vec2, damage: i32) -> Strike {
        Strike {
            id: 7,
            kind,
            shape: combat::Shape::Circle {
                center: at,
                r: 12.0,
            },
            damage,
            knockback: 60.0,
            stun: 0.3,
            hitstop: 0.0,
            shake: 0.0,
            finisher: false,
            poison: 0.0,
            burr: 0.0,
            crush: false,
            src: 0,
        }
    }

    /// 조약돌 덧신(0246): `crush`가 붙은 발차기는 등딱지에 튕기지 않고 연다. 가시 덤불(`Prick`)은 튕긴다.
    #[test]
    fn crushing_kicks_open_a_guard_and_pricks_bounce() {
        let at = vec2(100.0, 100.0);
        let mut e = Enemy::new(Kind::Kongi, at);
        e.state = State::Guard { time: 1.0 };
        let s = Strike {
            crush: true,
            ..strike(StrikeKind::Claw(1), at, 3)
        };
        let r = e.receive(&s, at - vec2(10.0, 0.0), vec2(1.0, 0.0));
        assert!(
            matches!(
                r,
                Struck::Hit {
                    broke_guard: true,
                    ..
                }
            ),
            "{r:?}"
        );
        let mut e = Enemy::new(Kind::Kongi, at);
        e.state = State::Guard { time: 1.0 };
        let r = e.receive(
            &strike(StrikeKind::Prick, at, 1),
            at - vec2(10.0, 0.0),
            vec2(1.0, 0.0),
        );
        assert_eq!(r, Struck::Deflected);
    }

    /// 등딱지(0054·0168): 버티는 콩이에게 발톱은 튕기고(피해 없음), 강공격은 자세를 깨고 들어간다(피해 + 긴 경직).
    #[test]
    fn guard_deflects_claws_and_breaks_under_a_heavy() {
        let at = vec2(100.0, 100.0);
        let mut e = Enemy::new(Kind::Kongi, at);
        e.state = State::Guard { time: 1.0 };
        let hp = e.hp;
        let r = e.receive(
            &strike(StrikeKind::Claw(0), at, 2),
            at - vec2(10.0, 0.0),
            vec2(1.0, 0.0),
        );
        assert_eq!(r, Struck::Deflected);
        assert_eq!(e.hp, hp, "튕기면 피해 없음");
        let mut e = Enemy::new(Kind::Kongi, at);
        e.state = State::Guard { time: 1.0 };
        let r = e.receive(
            &strike(StrikeKind::Heavy, at, 3),
            at - vec2(10.0, 0.0),
            vec2(1.0, 0.0),
        );
        assert!(
            matches!(
                r,
                Struck::Hit {
                    broke_guard: true,
                    ..
                }
            ),
            "{r:?}"
        );
        assert_eq!(e.hp, hp - 3);
        assert!(
            matches!(e.state, State::Stunned { .. }),
            "등딱지가 열리면 어질어질"
        );
        assert_eq!(e.slam, t::WALL_SLAM_DAMAGE, "강공격은 벽 쿵을 건다");
    }

    /// 같은 스윙은 같은 적을 두 번 때리지 않고, 민 방향은 플레이어에서 적 쪽이다.
    #[test]
    fn one_swing_hits_once_and_pushes_away_from_the_player() {
        let at = vec2(100.0, 100.0);
        let mut e = Enemy::new(Kind::Kongi, at);
        let s = strike(StrikeKind::Claw(1), at, 1);
        match e.receive(&s, at - vec2(10.0, 0.0), vec2(0.0, 1.0)) {
            Struck::Hit { dir, broke_guard } => {
                assert!(!broke_guard);
                assert!(dir.x > 0.99, "{dir}");
            }
            r => panic!("{r:?}"),
        }
        assert_eq!(e.receive(&s, at, vec2(1.0, 0.0)), Struck::Miss);
    }

    /// 나는 박쥐(0146)에는 솟구치기가 닿지 않고 발톱은 닿는다.
    #[test]
    fn bats_dodge_the_emerge_but_not_claws() {
        let at = vec2(100.0, 100.0);
        let mut e = Enemy::new(Kind::Bat, at);
        assert!(e.flying());
        assert_eq!(
            e.receive(&strike(StrikeKind::Emerge, at, 2), at, vec2(1.0, 0.0)),
            Struck::Miss
        );
        assert!(matches!(
            e.receive(&strike(StrikeKind::Claw(0), at, 1), at, vec2(1.0, 0.0)),
            Struck::Hit { .. }
        ));
    }

    /// 벽 쿵(0168): 강공격 넉백(`slam`)으로 빠르게 날아가다 벽에 박히면 피해 +1·튕김·`slammed`. 느리거나 `slam`이 없으면 그냥 멈춘다.
    #[test]
    fn heavy_knockback_slams_into_the_wall_for_extra_damage() {
        let room = Room::new();
        let mut pr = Vec::new();
        let mut ev = Vec::new();
        let left = vec2(-1.0, 0.0);
        let make = |speed: f32, slam: i32| {
            let mut e = Enemy::new(Kind::FieldMouse, vec2(room.inner.x + 12.0, 100.0));
            e.hurt(0, left, speed, 0.5);
            e.slam = slam;
            e
        };
        let mut e = make(400.0, 1);
        let hp = e.hp;
        for _ in 0..6 {
            e.update(
                vec2(300.0, 100.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert_eq!(e.hp, hp - 1, "벽에 박히면 한 번 더 아프다");
        assert!(
            e.slammed && e.slam == 0,
            "월드가 소리·파편을 낼 표시, 한 번만"
        );
        assert!(e.vel.x > 0.0, "벽에서 튕긴다 {:?}", e.vel);
        assert!(
            e.slam_wall.x > 0.99,
            "왼쪽 벽의 바깥은 오른쪽 {:?}",
            e.slam_wall
        );
        // 대각선으로 날아와 박혀도(0395) 벽의 바깥은 벽에 곧게 — 날아온 쪽이 아니다.
        let mut e = Enemy::new(Kind::FieldMouse, vec2(room.inner.x + 12.0, 100.0));
        e.hurt(0, vec2(-1.0, 0.6).normalize(), 400.0, 0.5);
        e.slam = 1;
        for _ in 0..6 {
            e.update(
                vec2(300.0, 100.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert!(e.slammed, "대각선도 박힌다");
        assert!(e.slam_wall.x > 0.99, "대각선 {:?}", e.slam_wall);
        // 벽 곁에서 벽을 따라·바깥으로·얕게 스치며 날아가면 쿵이 아니다(0396) — 벽을 향한 빠르기가 `WALL_SLAM_SPEED`를 넘어야.
        for (dx, dir, want) in [
            (0.0, vec2(1.0, 0.0), false),
            (0.0, vec2(0.0, -1.0), false),
            (0.0, vec2(-0.27, -0.96), false),
            (3.0, vec2(-0.27, -0.96), false),
            (0.0, vec2(-0.5, -0.87), true),
            (12.0, vec2(-1.0, 0.0), true),
        ] {
            let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, 100.0));
            e.pos.x = room.inner.x + e.radius() + dx;
            e.hurt(0, dir.normalize(), 400.0, 0.5);
            e.slam = 1;
            let mut got = false;
            for _ in 0..20 {
                e.update(
                    vec2(300.0, 100.0),
                    true,
                    &room,
                    t::TICK_DT,
                    &mut pr,
                    &mut ev,
                );
                got |= e.slammed;
                e.slammed = false;
            }
            assert_eq!(got, want, "벽 곁 {dx}px에서 {dir:?}로");
        }
        // 강타 넉백은 마찰로 줄어 벽에 닿을 때 느리다(0399): 0396의 120 문턱으로는 벽에서 25px 안쪽만 쿵이었다.
        // 두더지 강타(마무리 205 × 1.7)로 벽에서 32px 떨어진 적을 곧게·40°로 쳐도 쿵.
        for (gap, deg) in [(32.0f32, 0.0f32), (20.0, 40.0)] {
            let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, 100.0));
            e.pos.x = room.inner.x + e.radius() + gap;
            let a = deg.to_radians();
            e.hurt(0, vec2(-a.cos(), a.sin()), 205.0 * 1.7, 0.85);
            e.slam = 1;
            let mut got = false;
            for _ in 0..60 {
                e.update(
                    vec2(300.0, 100.0),
                    true,
                    &room,
                    t::TICK_DT,
                    &mut pr,
                    &mut ev,
                );
                got |= e.slammed;
                e.slammed = false;
            }
            assert!(got, "벽에서 {gap}px, {deg}°로 친 강타는 벽 쿵");
        }
        let mut e = make(400.0, 0);
        let hp = e.hp;
        for _ in 0..6 {
            e.update(
                vec2(300.0, 100.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert_eq!(e.hp, hp, "평타 넉백은 벽 쿵이 없다");
        let mut e = make(60.0, 1);
        let hp = e.hp;
        for _ in 0..6 {
            e.update(
                vec2(300.0, 100.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert_eq!(e.hp, hp, "느리게 닿으면 쿵이 아니다");
    }

    /// 몸의 번쩍(0326): 돌진하는 들쥐가 몸이 닿기 `STRIKE_CUE_LEAD`초 앞에서 한 번 번쩍(`Event::Glint` 하나)하고,
    /// 그 순간부터 닿기까지가 앞섬과 맞다(한 틱 안).
    #[test]
    fn strike_cue_glints_once_before_the_body_lands() {
        let room = Room::new();
        let mut ev = Vec::new();
        let mut pr = Vec::new();
        let at = room.center();
        let mut e = Enemy::new(Kind::FieldMouse, at);
        let player = at + vec2(60.0, 0.0);
        let mut cue_at = None;
        let mut hit_at = None;
        for n in 0..600 {
            let before = ev.len();
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            if ev[before..].iter().any(|x| matches!(x, Event::Glint)) {
                assert!(cue_at.is_none(), "번쩍은 한 번");
                cue_at = Some(n);
            }
            if (e.pos - player).length() <= e.radius() + 8.0 && hit_at.is_none() {
                hit_at = Some(n);
                break;
            }
        }
        let (c, h) = (cue_at.expect("번쩍"), hit_at.expect("닿는다"));
        let lead = (h - c) as f32 * t::TICK_DT;
        assert!(
            (lead - t::STRIKE_CUE_LEAD).abs() < 0.06,
            "번쩍에서 닿기까지 {lead}초"
        );
    }

    /// 토끼풀(0165): 발 구르기(Thump 이벤트) → 높이 뛰기 → 가까우면 두 번 차기(첫 발을 받아치면 끊김), 반 아래면 한 번 품기
    /// (실 한 가닥 Thread 이벤트). 멀면 고치 앞 자리로 간다.
    #[test]
    fn clover_thumps_leaps_double_kicks_and_gathers_once() {
        let room = Room::new();
        let mut ev = Vec::new();
        let mut pr = Vec::new();
        let cocoon = vec2(160.0, 40.0);
        let mut e = Enemy::new(Kind::Clover, vec2(160.0, 70.0));
        e.guard = Some(cocoon);
        let near = vec2(160.0, 100.0);
        let far = vec2(160.0, 170.0);
        let mut tick = |e: &mut Enemy, p: Vec2, ev: &mut Vec<Event>| {
            e.update(p, true, &room, t::TICK_DT, &mut pr, ev);
        };
        // 1. 발 구르기: 예고 뒤 Thump.
        tick(&mut e, near, &mut ev);
        assert!(matches!(e.state, State::Thump { .. }), "{:?}", e.state);
        for _ in 0..((t::CLOVER_THUMP_WINDUP / t::TICK_DT) as usize + 2) {
            tick(&mut e, near, &mut ev);
        }
        assert!(ev.iter().any(|x| matches!(x, Event::Thump(_))), "쿵");
        while matches!(e.state, State::Rest { .. }) {
            tick(&mut e, near, &mut ev);
        }
        tick(&mut e, near, &mut ev);
        // 2. 높이 뛰기.
        assert!(matches!(e.state, State::Crouch { .. }), "{:?}", e.state);
        let mut n = 0;
        while !matches!(e.state, State::Approach) && n < 400 {
            tick(&mut e, near, &mut ev);
            n += 1;
        }
        // 3. 가까우면 두 번 차기: 첫 차기가 끝나면 둘째 예고로.
        let mut n = 0;
        while !matches!(e.state, State::Windup { .. }) && n < 400 {
            tick(&mut e, near, &mut ev);
            n += 1;
        }
        assert!(
            matches!(e.state, State::Windup { .. }),
            "차기 예고 {:?}",
            e.state
        );
        assert_eq!(e.chain, t::CLOVER_KICKS - 1);
        let mut n = 0;
        while !matches!(e.state, State::Charge { .. }) && n < 100 {
            tick(&mut e, near, &mut ev);
            n += 1;
        }
        assert!(e.parryable(), "차기는 받아칠 수 있다(황금)");
        let mut n = 0;
        while matches!(e.state, State::Charge { .. }) && n < 100 {
            tick(&mut e, near, &mut ev);
            n += 1;
        }
        assert!(
            matches!(e.state, State::Windup { .. }),
            "둘째 차기 {:?}",
            e.state
        );
        assert_eq!(e.chain, 0);
        // 받아치면 남은 차기가 끊긴다.
        e.chain = 1;
        e.on_parried();
        assert_eq!(e.chain, 0);
        // 4. 멀면 고치 앞 자리로(플레이어가 아니라).
        e.state = State::Approach;
        e.pattern = 2;
        let before = e.pos;
        for _ in 0..30 {
            tick(&mut e, far, &mut ev);
        }
        assert!(e.pos != before, "자리로 간다");
        assert!(
            (e.pos - cocoon).length() < (far - cocoon).length(),
            "고치와 플레이어 사이"
        );
        // 5. 반 아래면 한 번 품기: 1초에 실 한 가닥.
        e.hp = e.max_hp / 2;
        e.state = State::Approach;
        ev.clear();
        tick(&mut e, near, &mut ev);
        assert!(matches!(e.state, State::Gather { .. }), "{:?}", e.state);
        for _ in 0..((t::CLOVER_THREAD_AT / t::TICK_DT) as usize + 2) {
            tick(&mut e, near, &mut ev);
        }
        assert!(
            ev.iter().any(|x| matches!(x, Event::Thread(..))),
            "실 한 가닥"
        );
        for _ in 0..((t::CLOVER_GATHER_TIME / t::TICK_DT) as usize + 2) {
            tick(&mut e, near, &mut ev);
        }
        while matches!(e.state, State::Rest { .. }) {
            tick(&mut e, near, &mut ev);
        }
        assert!(!matches!(e.state, State::Gather { .. }), "품기는 한 번");
    }

    /// 받아치기 규칙(0160): 곧게 오는 돌진만, 내려앉기는 안 된다.
    #[test]
    fn only_straight_charges_are_parryable() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(100.0, 100.0));
        e.state = State::Charge {
            time: 0.0,
            dir: vec2(1.0, 0.0),
        };
        assert!(e.parryable());
        let mut l = Enemy::new(Kind::RedSquirrel, vec2(100.0, 100.0));
        l.state = State::Leap {
            time: l.sp().dash_time,
            from: vec2(80.0, 100.0),
            to: vec2(120.0, 100.0),
        };
        assert!(l.contact_damage().is_some(), "내려앉는 순간은 아프다");
        assert!(!l.parryable(), "하지만 받아칠 수는 없다");
    }

    const FIELD_HP: i32 = species::FIELD_MOUSE.hp;

    /// 돌진 띠(2026-11-07, Knellroot 0070 10 → 0327): 채움은 예고 끝이 아니라 몸이 플레이어에 닿기 `TELE_FULL_HOLD` 전에
    /// 다 찬다 — 거리가 달라도(사람이 다 찬 것을 보고 반응할 시간). 채움은 되돌아가지 않고, 닿으면(쉼) 띠가 사라진다.
    #[test]
    fn a_charge_lane_fills_up_a_reaction_before_the_body_reaches_you() {
        let room = Room::new();
        for far in [24.0_f32, 45.0, 70.0] {
            let mut e = Enemy::new(Kind::FieldMouse, room.center());
            let player = room.center() + vec2(far, 0.0);
            e.facing = vec2(1.0, 0.0);
            e.state = State::Windup { time: 0.0 };
            let (mut pr, mut ev) = (Vec::new(), Vec::new());
            let mut last = 0.0;
            let mut full_at = None;
            let mut touched_at = None;
            for tick in 0..120 {
                e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
                if let Some(k) = e.lane_fill() {
                    assert!(
                        k + 1e-5 >= last,
                        "{far}px: 채움은 되돌아가지 않는다 {k} < {last}"
                    );
                    last = k;
                    if k > 0.999 {
                        full_at.get_or_insert(tick);
                    }
                }
                if matches!(e.state, State::Charge { .. })
                    && (e.pos - player).length() <= e.radius() + t::PLAYER_RADIUS
                {
                    touched_at = Some(tick);
                    break;
                }
            }
            let (full, touch) = (full_at.expect("다 찬다"), touched_at.expect("닿는다"));
            let total = e.windup() + (far - e.radius() - t::PLAYER_RADIUS) / e.sp().dash_speed;
            let lead = t::TELE_FULL_HOLD.min(total * t::TELE_FULL_SHARE);
            let gap = (touch - full) as f32 * t::TICK_DT;
            assert!(
                (gap - lead).abs() <= 2.0 * t::TICK_DT,
                "{far}px: 다 찬 뒤 닿기까지 {gap}초, 반응 시간 {lead}초"
            );
            e.on_hit_player();
            assert_eq!(e.lane_fill(), None, "닿으면 띠가 사라진다");
        }
        // 길 밖(옆으로 비켜 섬): 길 끝에서 다 찬다.
        let mut e = Enemy::new(Kind::FieldMouse, room.center());
        e.facing = vec2(1.0, 0.0);
        e.state = State::Windup { time: e.windup() };
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        e.update(
            room.center() + vec2(40.0, 60.0),
            false,
            &room,
            t::TICK_DT,
            &mut pr,
            &mut ev,
        );
        assert!(matches!(e.state, State::Charge { .. }));
        let full = e.lane_eta;
        assert!(
            (full - e.lane_len / e.sp().dash_speed).abs() < 1e-4,
            "길 끝까지의 시간"
        );
    }

    /// 청설모: 웅크렸다가 뛰고, 내려앉는 순간에만 둘레 피해.
    #[test]
    fn squirrel_crouches_leaps_and_lands() {
        let room = Room::new();
        let mut e = Enemy::new(Kind::RedSquirrel, room.center());
        e.fire_cd = 0.0;
        let player = room.center() + vec2(70.0, 0.0);
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut saw = (false, false, false);
        for _ in 0..240 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            match e.state {
                State::Crouch { .. } => saw.0 = true,
                State::Leap { .. } => {
                    saw.1 = true;
                    if e.contact_damage().is_some() {
                        saw.2 = true;
                        assert!(e.contact_radius() > e.radius());
                    }
                }
                _ => assert!(e.contact_damage().is_none()),
            }
        }
        assert!(saw.0 && saw.1 && saw.2, "{saw:?}");
        assert!(ev.contains(&Event::Land));
    }

    /// 대장: 돌진과 뛰어 찍기를 번갈아 하고, 공격 중엔 맞아도 멈추지 않으며, 체력이 반 아래면 부하를 부른다.
    #[test]
    fn chief_alternates_armors_and_summons() {
        let room = Room::new();
        let mut e = Enemy::new(Kind::Chief, room.center());
        let player = room.center() + vec2(60.0, 0.0);
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut saw = (false, false);
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            match e.state {
                State::Windup { .. } => {
                    if !saw.0 {
                        e.hurt(1, vec2(1.0, 0.0), 100.0, 0.3);
                        assert!(
                            matches!(e.state, State::Windup { .. }),
                            "예고 중엔 안 끊긴다"
                        );
                    }
                    saw.0 = true;
                }
                State::Crouch { .. } => saw.1 = true,
                _ => {}
            }
        }
        assert!(saw.0 && saw.1, "{saw:?}");
        assert!(!ev.contains(&Event::Summon), "체력이 많으면 부르지 않는다");
        e.hp = e.sp().hp / 2;
        e.alive = true;
        for _ in 0..1800 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        let n = ev.iter().filter(|x| **x == Event::Summon).count();
        assert!(n >= 1 && n as u32 <= t::CHIEF_SUMMONS, "{n}");
    }

    /// 보스 2단계(0233): 반 아래로 내려간 다음 틱에 한 번 깨어난다 — 예고가 짧아지고, 걸음이 빨라지고, 덜 멈칫한다.
    /// 깨어나는 소식은 한 번만, 잡몹은 깨어나지 않는다.
    #[test]
    fn bosses_rouse_once_below_half() {
        let room = Room::new();
        let player = room.center() + vec2(200.0, 0.0);
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        for kind in [
            Kind::Chief,
            Kind::Momo,
            Kind::Doto,
            Kind::Kongi,
            Kind::Clover,
        ] {
            let mut e = Enemy::new(kind, room.center());
            let (windup, speed) = (e.windup(), e.speed());
            e.hurt(1, vec2(1.0, 0.0), 0.0, 0.3);
            let calm = match e.state {
                State::Stunned { time } => time,
                _ => panic!("{kind:?}: 빈틈에 맞으면 멈칫"),
            };
            ev.clear();
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            assert!(!e.roused && !ev.iter().any(|x| matches!(x, Event::Rouse(_))));
            e.hp = e.max_hp / 2;
            e.state = State::Approach;
            for _ in 0..3 {
                e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            }
            let n = ev.iter().filter(|x| matches!(x, Event::Rouse(_))).count();
            assert_eq!(n, 1, "{kind:?}: 한 번만 깨어난다");
            assert!(
                e.roused && e.windup() < windup && e.speed() > speed,
                "{kind:?}"
            );
            e.state = State::Approach;
            e.hurt(1, vec2(1.0, 0.0), 0.0, 0.3);
            match e.state {
                State::Stunned { time } => assert!(time < calm, "{kind:?}: 덜 멈칫"),
                _ => panic!("{kind:?}"),
            }
        }
        let mut rat = Enemy::new(Kind::FieldMouse, room.center());
        rat.hp = 1;
        rat.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        assert!(!rat.roused, "잡몹은 깨어나지 않는다");
    }

    /// 모모: 1번째는 뛰기·차기만, 2번째부터 굴로 숨는다(숨은 동안 안 맞는다). 3번째는 뛰기를 이어서 한다.
    #[test]
    fn momo_learns_one_move_per_fight() {
        let room = Room::new();
        let player = room.center() + vec2(50.0, 0.0);
        let run = |level: u8| {
            let mut e = Enemy::new(Kind::Momo, room.center());
            e.level = level;
            let (mut pr, mut ev) = (Vec::new(), Vec::new());
            let (mut dug, mut kicked, mut lands) = (false, false, 0);
            for _ in 0..1200 {
                e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
                match e.state {
                    State::Under { .. } => {
                        dug = true;
                        assert!(!e.hittable());
                        assert!(e.contact_damage().is_none());
                    }
                    State::Charge { .. } => kicked = true,
                    _ => {}
                }
            }
            lands += ev.iter().filter(|x| **x == Event::Land).count();
            (dug, kicked, lands, ev.contains(&Event::Pop))
        };
        let (dug, kicked, _, _) = run(1);
        assert!(!dug && kicked);
        let (dug, _, l2, popped) = run(2);
        assert!(dug && popped);
        let (_, _, l3, _) = run(3);
        assert!(l3 > l2, "세 번째는 더 자주 내려앉는다: {l2} → {l3}");
    }

    /// 도토: 던지기(부채꼴 셋) → 뛰기 → 묻기를 돌고, 체력이 반 아래면 다섯을 던지고 넷을 묻는다.
    #[test]
    fn doto_throws_fans_leaps_and_buries() {
        let room = Room::new();
        let player = room.center() + vec2(70.0, 0.0);
        let run = |hp: i32| {
            let mut e = Enemy::new(Kind::Doto, room.center());
            e.hp = hp;
            let (mut pr, mut ev) = (Vec::new(), Vec::new());
            let mut most = 0;
            for _ in 0..900 {
                let before = pr.len();
                e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
                most = most.max(pr.len() - before);
                pr.clear();
            }
            (most, ev)
        };
        let (fan, ev) = run(species::DOTO.hp);
        assert_eq!(fan, t::DOTO_FAN);
        assert!(ev.contains(&Event::Land));
        assert!(ev.contains(&Event::Bury(t::DOTO_MINES)));
        let (fan, ev) = run(species::DOTO.hp / 2);
        assert_eq!(fan, t::DOTO_FAN_HURT);
        assert!(ev.contains(&Event::Bury(t::DOTO_MINES_HURT)));
    }

    /// 콩이: 구르면 벽에 튕기고(튕긴 수만큼 WallHit), 다 튕기면 어질어질. 버티는 동안은 말려 있고, 치면 바로 굴러 온다.
    #[test]
    fn kongi_rolls_bounces_and_guards() {
        let room = Room::new();
        let player = room.center() + vec2(60.0, 0.0);
        let mut e = Enemy::new(Kind::Kongi, room.center());
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let (mut rolled, mut guarded, mut dizzy) = (false, false, false);
        for _ in 0..900 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            match e.state {
                State::Charge { .. } => {
                    rolled = true;
                    assert!(e.guarding() && e.contact_damage().is_some());
                }
                State::Guard { .. } => {
                    guarded = true;
                    assert!(e.guarding() && e.contact_damage().is_none());
                }
                State::Rest { .. } if rolled => {
                    dizzy = true;
                    assert!(!e.guarding(), "어질어질할 때가 틈");
                }
                _ => {}
            }
        }
        assert!(rolled && guarded && dizzy, "{rolled} {guarded} {dizzy}");
        let walls = ev.iter().filter(|x| **x == Event::WallHit).count();
        assert!(walls > t::KONGI_BOUNCES as usize, "튕김 {walls}");
        // 버티는 중에 치면 바로 굴러 올 채비(짧은 예고).
        let mut g = Enemy::new(Kind::Kongi, room.center());
        g.state = State::Guard { time: 0.2 };
        g.shell_hit();
        assert!(matches!(g.state, State::Windup { time } if time > 0.0));
        g.break_guard();
        assert!(matches!(g.state, State::Stunned { .. }) && !g.guarding());
    }

    /// 둘레를 치는 타(`Stomp` — 콩이의 굴러 와 펴기 0491·재주의 센 밀기, 모모의 밟기)는 등딱지에도 풍뎅이의 앞 껍질에도
    /// 튕기지 않는다: 버티는 등딱지는 맞고 열리고, 풍뎅이는 앞에서 맞아도 다친다(뒤집히지는 않는다).
    #[test]
    fn stomp_is_not_deflected_by_a_shell_or_a_beetle_front() {
        let at = vec2(100.0, 100.0);
        let slam = strike(StrikeKind::Stomp, at, t::CURL_SLAM_DAMAGE);
        let mut g = Enemy::new(Kind::Kongi, at);
        g.state = State::Guard { time: 0.2 };
        assert!(g.guarding());
        let hp = g.hp;
        let r = g.receive(&slam, at + vec2(12.0, 0.0), vec2(-1.0, 0.0));
        assert!(
            matches!(
                r,
                Struck::Hit {
                    broke_guard: true,
                    ..
                }
            ),
            "{r:?}"
        );
        assert_eq!(g.hp, hp - t::CURL_SLAM_DAMAGE);
        assert!(!g.guarding(), "등딱지가 열린다");

        let mut b = Enemy::new(Kind::Beetle, at);
        b.facing = vec2(1.0, 0.0);
        let hp = b.hp;
        let r = b.receive(&slam, at + vec2(12.0, 0.0), vec2(-1.0, 0.0));
        assert!(
            matches!(
                r,
                Struck::Hit {
                    broke_guard: false,
                    ..
                }
            ),
            "{r:?}"
        );
        assert_eq!(b.hp, hp - t::CURL_SLAM_DAMAGE);
        assert!(!matches!(b.state, State::Down { .. }), "뒤집지는 않는다");
    }

    /// 엘리트(0147): 체력 셋 배, 예고가 짧고 덜 밀린다. 실뜨기는 그 위에 곱한다.
    #[test]
    fn elite_is_tougher_and_knots_stack() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        let plain = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        e.make_elite();
        assert_eq!(e.max_hp, (plain.max_hp as f32 * t::ELITE_HP).ceil() as i32);
        assert!(e.windup() < plain.windup());
        let before = e.windup();
        e.apply_knots(crate::knots::Knots::new(2), 1.0);
        assert!(
            e.windup() <= before,
            "실뜨기가 엘리트 예고를 덮어쓰지 않는다"
        );
        let mut p = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        let mut q = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        q.make_elite();
        p.hurt(0, vec2(1.0, 0.0), 100.0, 0.1);
        q.hurt(0, vec2(1.0, 0.0), 100.0, 0.1);
        assert!(q.vel.length() < p.vel.length());
    }

    /// 땃쥐(0146): 한 번 떨고 두 번 연달아 돌진한 뒤에야 쉰다.
    #[test]
    fn shrew_bites_twice_then_rests() {
        let room = Room::new();
        let player = room.center() + vec2(40.0, 0.0);
        let mut e = Enemy::new(Kind::Shrew, room.center());
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let (mut dashes, mut was_charging) = (0, false);
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            let charging = matches!(e.state, State::Charge { .. });
            if charging && !was_charging {
                dashes += 1;
            }
            was_charging = charging;
            if matches!(e.state, State::Rest { .. }) && dashes > 0 {
                break;
            }
        }
        assert_eq!(dashes, t::SHREW_BITES as usize);
    }

    /// 고슴도치(0146): 말려 구르는 동안 발톱이 튕기고, 벽에 박으면 어질어질(틈). 패링해도 멈춘다.
    #[test]
    fn hedgehog_rolls_guarded_and_is_dizzy_after_wall() {
        let room = Room::new();
        let player = room.center() + vec2(80.0, 0.0);
        let mut e = Enemy::new(Kind::Hedgehog, room.center());
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let (mut rolled, mut dizzy) = (false, false);
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            match e.state {
                State::Charge { .. } => {
                    rolled = true;
                    assert!(e.guarding());
                }
                State::Rest { .. } if rolled => {
                    dizzy = true;
                    assert!(!e.guarding());
                }
                _ => {}
            }
        }
        assert!(rolled && dizzy && ev.contains(&Event::WallHit));
        let mut g = Enemy::new(Kind::Hedgehog, room.center());
        g.state = State::Charge {
            time: 0.1,
            dir: vec2(1.0, 0.0),
        };
        g.on_parried();
        assert!(matches!(g.state, State::Rest { .. }));
    }

    /// 무무(0275 P5): 물줄기(겨눔 → 한 줄 물방울) → 미끄러져 돌진(띠) → 가까우면 꼬리 내리치기(물결)를 돌고,
    /// 2단계면 물줄기 세 갈래·돌진 두 번·물결 두 겹. 땅속(노릴 수 없음)이면 아무 수도 고르지 않는다.
    #[test]
    fn mumu_cycles_three_moves_and_sharpens_when_roused() {
        let room = Room::new();
        let at = room.center();
        let near = at + vec2(40.0, 0.0);
        let run = |e: &mut Enemy, player: Vec2, targetable: bool, ticks: usize| {
            let (mut pr, mut ev) = (Vec::new(), Vec::new());
            let mut seen = Vec::new();
            for _ in 0..ticks {
                e.update(player, targetable, &room, t::TICK_DT, &mut pr, &mut ev);
                let name = e.state_name();
                if seen.last() != Some(&name) {
                    seen.push(name);
                }
                e.pos = at; // 자리 고정(돌진·걷기로 멀어지지 않게)
            }
            (pr, ev, seen)
        };
        let mut e = Enemy::new(Kind::Mumu, at);
        let (pr, ev, seen) = run(&mut e, near, true, 60 * 8);
        assert!(
            seen.contains(&"aim") && seen.contains(&"CHARGE") && seen.contains(&"THUMP"),
            "{seen:?}"
        );
        assert!(
            pr.len() >= t::MUMU_JET_BEADS,
            "물줄기는 한 줄에 물방울 여럿"
        );
        assert!(
            ev.iter().any(|v| matches!(v, Event::Slam(_, false))),
            "1단계 물결은 한 겹"
        );
        // 땅속: 눈이 멀어 아무 수도 없다.
        let mut blind = Enemy::new(Kind::Mumu, at);
        let (pr, ev, seen) = run(&mut blind, near, false, 60 * 4);
        assert!(
            pr.is_empty() && !ev.iter().any(|v| matches!(v, Event::Slam(..))),
            "{seen:?}"
        );
        // 2단계: 세 갈래(물방울 셋 배)·두 겹 물결.
        let mut r = Enemy::new(Kind::Mumu, at);
        r.roused = true;
        let (pr, ev, _) = run(&mut r, near, true, 60 * 8);
        assert!(pr.len() >= t::MUMU_JET_BEADS * 3, "세 갈래 {}", pr.len());
        assert!(
            ev.iter().any(|v| matches!(v, Event::Slam(_, true))),
            "2단계 물결은 두 겹"
        );
        assert!(r.is_boss());
    }

    /// 가재(0275 P4): 맞으면 멈칫 대신 맞은 쪽에서 곧게 뒤로 튄다. 방 가운데서는 거리만 벌어지고(쉼),
    /// 벽 가까이서 튀면 박혀 오래 어질어질하다. 연달아 맞아도 한 번만 튄다(`CRAY_FLIP_CD`).
    #[test]
    fn crayfish_flips_away_and_bonks_walls() {
        let room = Room::new();
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let player = room.center() - vec2(30.0, 0.0);
        let mut e = Enemy::new(Kind::Crayfish, room.center());
        e.hurt(1, vec2(1.0, 0.0), 120.0, 0.3);
        assert!(matches!(e.state, State::Flip { .. }), "{:?}", e.state);
        let x0 = e.pos.x;
        for _ in 0..30 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        let moved = e.pos.x - x0;
        assert!(moved > 40.0 && moved < 75.0, "곧게 뒤로 {moved}px");
        assert!(!ev.contains(&Event::WallHit), "가운데선 안 박힌다");
        // 다시 튀기 전에 맞으면 보통 멈칫.
        e.hurt(1, vec2(1.0, 0.0), 120.0, 0.3);
        assert!(matches!(e.state, State::Stunned { .. }));
        // 벽 바로 앞에서 맞으면 박혀 어질어질.
        let mut w = Enemy::new(
            Kind::Crayfish,
            vec2(room.inner.right() - 20.0, room.center().y),
        );
        w.hurt(1, vec2(1.0, 0.0), 120.0, 0.3);
        let mut ev = Vec::new();
        for _ in 0..20 {
            w.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        assert!(ev.contains(&Event::WallHit));
        assert!(
            matches!(w.state, State::Stunned { time } if time > 1.0),
            "{:?}",
            w.state
        );
    }

    /// 풍뎅이(M4-3): 앞에서 친 발톱은 튕기고 옆·뒤는 맞는다. 받아치거나 벽에 박거나 솟구치기에 맞으면 뒤집혀
    /// `BEETLE_FLIP`초 버둥대고, 그동안은 배라 두 배로 아프다(맞아도 뒤집힌 채).
    #[test]
    fn beetle_shell_deflects_front_and_flips_onto_its_belly() {
        let at = vec2(100.0, 100.0);
        let mut e = Enemy::new(Kind::Beetle, at);
        e.facing = vec2(1.0, 0.0);
        let front = at + vec2(12.0, 0.0);
        let r = e.receive(&strike(StrikeKind::Claw(1), at, 1), front, vec2(-1.0, 0.0));
        assert_eq!(r, Struck::Deflected, "앞의 발톱은 튕긴다");
        assert_eq!(e.hp, 4);
        let mut s = strike(StrikeKind::Claw(1), at, 1);
        s.id = 8;
        let side = at + vec2(0.0, 12.0);
        assert!(
            matches!(e.receive(&s, side, vec2(0.0, -1.0)), Struck::Hit { .. }),
            "옆은 맞는다"
        );
        assert_eq!(e.hp, 3);
        // 받아친 돌진은 뒤집힌다.
        e.state = State::Charge {
            time: 0.05,
            dir: vec2(1.0, 0.0),
        };
        e.on_parried();
        assert_eq!(
            e.state,
            State::Down {
                time: t::BEETLE_FLIP
            }
        );
        // 뒤집힌 동안: 앞에서 쳐도 튕기지 않고 두 배, 맞아도 뒤집힌 채.
        s.id = 9;
        let r = e.receive(&s, front, vec2(-1.0, 0.0));
        assert!(matches!(r, Struck::Hit { .. }), "{r:?}");
        assert_eq!(e.hp, 3 - t::BEETLE_BELLY_MUL);
        assert!(matches!(e.state, State::Down { .. }), "{:?}", e.state);
        // 다 버둥대면 일어나 쉬었다 다시 온다.
        let room = Room::new();
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut b = Enemy::new(Kind::Beetle, room.center());
        b.state = State::Down { time: 0.05 };
        for _ in 0..5 {
            b.update(
                room.center() + vec2(200.0, 0.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert!(matches!(b.state, State::Rest { .. }), "{:?}", b.state);
        // 솟구치기(아래에서)는 뒤집는다.
        let mut c = Enemy::new(Kind::Beetle, at);
        c.facing = vec2(1.0, 0.0);
        let r = c.receive(&strike(StrikeKind::Emerge, at, 1), front, vec2(-1.0, 0.0));
        assert!(
            matches!(
                r,
                Struck::Hit {
                    broke_guard: true,
                    ..
                }
            ),
            "{r:?}"
        );
        assert!(matches!(c.state, State::Down { .. }));
        // 벽에 박으면 뒤집힌다.
        let mut w = Enemy::new(
            Kind::Beetle,
            vec2(room.inner.right() - 10.0, room.center().y),
        );
        w.state = State::Charge {
            time: 0.0,
            dir: vec2(1.0, 0.0),
        };
        let mut ev = Vec::new();
        for _ in 0..10 {
            w.update(room.center(), true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        assert!(ev.contains(&Event::WallHit));
        assert!(matches!(w.state, State::Down { .. }), "{:?}", w.state);
    }

    /// 호박벌(M4-3): 꽃(`origin`) 둘레를 날고, 플레이어가 가까우면 돌진(띠)과 꽃가루(원판)를 번갈아 한다.
    /// 돌진 끝엔 늘 꽃줄기에 박혀 `BEE_STUCK`초 — 그동안은 땅에 있다(날지 않는다).
    #[test]
    fn bumblebee_circles_its_flower_then_dashes_sticks_and_dusts() {
        let room = Room::new();
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let flower = room.center();
        let mut e = Enemy::new(Kind::Bumblebee, flower);
        assert!(e.flying());
        let far = flower + vec2(150.0, 0.0);
        for _ in 0..120 {
            e.update(far, true, &room, t::TICK_DT, &mut pr, &mut ev);
            assert!(
                e.pos.distance(flower) <= t::BEE_ORBIT_R + 1.0,
                "꽃 곁을 돈다"
            );
        }
        assert_eq!(e.state, State::Keep, "멀면 덤비지 않는다");
        // 가까이 오면: 돌진 → 박힘 → 꽃가루, 차례로.
        let near = flower + vec2(60.0, 0.0);
        let mut seen = Vec::new();
        let mut stuck_ground = false;
        for _ in 0..(60.0 * 8.0) as usize {
            e.update(near, true, &room, t::TICK_DT, &mut pr, &mut ev);
            let tag = e.state_name();
            if seen.last() != Some(&tag) {
                seen.push(tag);
            }
            if matches!(e.state, State::Down { .. }) {
                stuck_ground |= !e.flying();
            }
        }
        let order: Vec<_> = seen
            .iter()
            .filter(|t| matches!(**t, "windup" | "CHARGE" | "DOWN" | "aim"))
            .copied()
            .collect();
        assert!(
            order.starts_with(&["windup", "CHARGE", "DOWN", "aim"]),
            "{seen:?}"
        );
        assert!(stuck_ground, "박힌 동안은 땅에");
        assert!(
            ev.iter().any(|v| matches!(v, Event::Pollen(_))),
            "꽃가루를 터뜨린다"
        );
        // 받아친 돌진도 박힌다.
        e.state = State::Charge {
            time: 0.0,
            dir: vec2(1.0, 0.0),
        };
        e.on_parried();
        assert_eq!(e.state, State::Down { time: t::BEE_STUCK });
    }

    /// 소금쟁이(0275 P4): 물 칸 위에서는 땅보다 훨씬 빨리 미끄러지고, 때가 되면 둘레 예고(Aim) 뒤 물결을 낸다.
    #[test]
    fn strider_skates_fast_on_water_and_ripples() {
        let mut room = Room::new();
        let c = room.center();
        for dx in -6..=6 {
            room.streams
                .push((c + vec2(dx as f32 * 16.0, 0.0), vec2(0.0, 1.0)));
        }
        let player = c + vec2(0.0, 70.0);
        let step = |at: Vec2, room: &Room| {
            let mut e = Enemy::new(Kind::Strider, at);
            e.fire_cd = 99.0;
            let (mut pr, mut ev) = (Vec::new(), Vec::new());
            e.update(player, true, room, t::TICK_DT, &mut pr, &mut ev);
            (e.pos - at).length()
        };
        // 물 위(가운데 줄 끝) vs 같은 자리지만 물 없는 방.
        let wet = step(c + vec2(-90.0, 0.0), &room);
        let dry = step(c + vec2(-90.0, 0.0) + vec2(0.0, -40.0), &room);
        assert!(wet > dry * 3.0, "물 위 {wet} vs 땅 {dry}");
        let mut e = Enemy::new(Kind::Strider, c);
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut aimed = false;
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            aimed |= matches!(e.state, State::Aim { .. }) && e.telegraph().is_some();
            if ev.iter().any(|v| matches!(v, Event::Ripple(..))) {
                break;
            }
        }
        assert!(aimed, "예고가 먼저");
        assert!(
            ev.iter().any(|v| matches!(v, Event::Ripple(_, true))),
            "물 위에서 물결"
        );
        assert!(ripple_radius(true) > ripple_radius(false));
    }

    /// 두꺼비(0146): 거리를 두고 겨누다가 플레이어 쪽으로 혀를 내민다. 혀를 내민 동안은 몸으로 아프지 않다.
    #[test]
    fn toad_lashes_toward_player() {
        let room = Room::new();
        let player = room.center() + vec2(50.0, 0.0);
        let mut e = Enemy::new(Kind::Toad, room.center());
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut lashed = None;
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            if let State::Lash { time: 0.0, dir } = e.state {
                lashed = Some(dir);
                break;
            }
        }
        let dir = lashed.expect("혀를 내민다");
        assert!(dir.dot((player - e.pos).normalize()) > 0.95);
        assert!(ev.contains(&Event::Tongue) && pr.is_empty());
    }

    /// 예고 중 겨누기(0254): 플레이어가 옆으로 확 돌아도 겨눈 쪽은 가속해 따라가고 최대 빠르기를 넘지 않는다.
    #[test]
    fn windup_aim_turns_with_acceleration_and_a_top_speed() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        e.facing = vec2(1.0, 0.0);
        let want = vec2(0.0, 1.0);
        let dt = t::TICK_DT;
        e.aim_toward(want, dt, dt);
        let first = e.facing.y.atan2(e.facing.x);
        assert!(
            first > 0.0 && first < t::ENEMY_TURN_MAX * dt,
            "첫 틱은 아주 조금 {first}"
        );
        let mut time = dt;
        while time < 0.45 {
            time += dt;
            e.aim_toward(want, time, dt);
        }
        let turned = e.facing.y.atan2(e.facing.x);
        let most = t::ENEMY_TURN_MAX * 0.45;
        assert!(
            turned < most && turned > 0.3,
            "0.45초에 {turned} rad(최대 {most})"
        );
        // 충분히 지나면 다다른다.
        for _ in 0..120 {
            time += dt;
            e.aim_toward(want, time, dt);
        }
        assert!(e.facing.dot(want) > 0.999);
    }

    /// 두꺼비 혀(0253): 내민 순간엔 길이 0이라 안 맞고, 혀끝이 자라 닿아야 맞는다. 다 뻗은 뒤 말려 들어갈 때는 안 맞는다.
    #[test]
    fn toad_tongue_hits_only_once_it_has_grown_to_the_player() {
        let room = Room::new();
        let mut e = Enemy::new(Kind::Toad, room.center());
        let dir = vec2(1.0, 0.0);
        let near = e.pos + dir * (e.radius() + 20.0);
        let far = e.pos + dir * (e.radius() + 60.0);
        let at = |e: &mut Enemy, time: f32| e.state = State::Lash { time, dir };
        at(&mut e, 0.0);
        assert!(!e.tongue_reaches(&room, far, 3.0) && !e.tongue_reaches(&room, near, 3.0));
        at(&mut e, t::TOAD_EXTEND_TIME * 0.4);
        assert!(
            e.tongue_reaches(&room, near, 3.0),
            "가까운 데는 먼저 닿는다"
        );
        assert!(!e.tongue_reaches(&room, far, 3.0), "먼 데는 아직");
        at(&mut e, t::TOAD_EXTEND_TIME);
        assert!(e.tongue_reaches(&room, far, 3.0), "다 뻗으면 끝까지");
        at(&mut e, t::TOAD_EXTEND_TIME + t::TOAD_LASH_TIME * 0.3);
        assert!(
            !e.tongue_reaches(&room, near, 3.0),
            "말려 들어갈 때는 안 맞는다"
        );
        assert!(
            tongue_out(t::TOAD_EXTEND_TIME * 0.5) > 0.5 && tongue_out(t::TOAD_EXTEND_TIME) == 1.0
        );
    }

    /// 박쥐(0146): 늘 떠 있고(솟구치기 안 닿음), 내리꽂을 때 낮아진다.
    #[test]
    fn bat_flies_and_dives_lower() {
        let room = Room::new();
        let player = room.center() + vec2(60.0, 0.0);
        let mut e = Enemy::new(Kind::Bat, room.center());
        assert!(e.flying() && e.height() >= t::BAT_HEIGHT);
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut dove = false;
        for _ in 0..600 {
            e.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            if matches!(e.state, State::Charge { .. }) {
                dove = true;
                assert!(e.height() < t::BAT_HEIGHT && e.contact_damage().is_some());
            }
        }
        assert!(dove);
    }

    /// 포자버섯(0146): 멀면 가만히, 가까이 오면 제자리에서 뿜는다. 움직이지 않는다.
    #[test]
    fn spore_cap_puffs_only_when_near() {
        let room = Room::new();
        let at = room.center();
        let (mut pr, mut ev) = (Vec::new(), Vec::new());
        let mut far = Enemy::new(Kind::SporeCap, at);
        for _ in 0..600 {
            far.update(
                at + vec2(120.0, 0.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert!(!ev.contains(&Event::Spore));
        let mut near = Enemy::new(Kind::SporeCap, at);
        for _ in 0..600 {
            near.update(
                at + vec2(30.0, 0.0),
                true,
                &room,
                t::TICK_DT,
                &mut pr,
                &mut ev,
            );
        }
        assert!(ev.contains(&Event::Spore));
        assert!((near.pos - at).length() < 0.5);
    }

    /// 도꼬마리(0358): 붙은 적은 같은 시간에 덜 다가오고(시계가 `BURR_SLOW`배), 붙은 시간이 다하면 떨어진다.
    #[test]
    fn burr_slows_the_enemy_then_falls_off() {
        let room = Room::new();
        let (mut ev, mut pr) = (Vec::new(), Vec::new());
        let at = room.center();
        let player = at + vec2(120.0, 0.0);
        let mut plain = Enemy::new(Kind::FieldMouse, at);
        let mut stuck = Enemy::new(Kind::FieldMouse, at);
        stuck.burr = t::BURR_TIME;
        for _ in 0..40 {
            plain.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
            stuck.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        assert!((stuck.pos - at).length() < (plain.pos - at).length() * 0.8);
        for _ in 0..((t::BURR_TIME / t::TICK_DT) as usize) {
            stuck.update(player, true, &room, t::TICK_DT, &mut pr, &mut ev);
        }
        assert_eq!(stuck.burr, 0.0);
    }

    #[test]
    fn poison_ticks_down_hp_and_kills() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(100.0, 100.0));
        assert_eq!(e.hp, FIELD_HP);
        e.apply_poison(t::VENOM_POISON_FINISHER);
        let dt = t::TICK_DT;
        let mut secs = 0.0;
        while e.alive && secs < 10.0 {
            e.tick_poison(dt);
            secs += dt;
        }
        // 2.5초 독 = 0.8초마다 1 → 3틱, 체력 3인 돌격형은 쓰러진다.
        assert!(!e.alive);
        assert!(e.died_of_poison);
        assert!(secs <= t::VENOM_POISON_FINISHER + dt);
    }

    #[test]
    fn short_poison_deals_one_tick() {
        let mut e = Enemy::new(Kind::FieldMouse, vec2(0.0, 0.0));
        e.apply_poison(t::VENOM_POISON);
        for _ in 0..600 {
            e.tick_poison(t::TICK_DT);
        }
        assert_eq!(e.hp, FIELD_HP - 1);
        assert_eq!(e.poison, 0.0);
        assert!(e.alive);
    }
    /// 허수아비와 자는 적도 강타 넉백에 벽에 박히지 않는다(0381) — 0381은 깬 적의 갈래만 나눠 옮겼고,
    /// 허수아비(r=7)·자는 적 갈래는 한 번에 옮기고 밀어서 비스듬히 맞으면 벽 네모 사이에 박혔다.
    /// 방 셋(기둥·가로 한 칸 벽·들쭉날쭉 덩어리) × 시작 자리 × 16방향 × 속도 넷.
    #[test]
    fn dummy_and_sleeper_knockback_never_lodges() {
        let rooms = [
            [
                "############",
                "#..........#",
                "#.....#....#",
                "#.....#....#",
                "#.....#....#",
                "#.....#....#",
                "#..........#",
                "############",
            ],
            [
                "############",
                "#..........#",
                "#..........#",
                "#..######..#",
                "#..........#",
                "#..........#",
                "#..........#",
                "############",
            ],
            [
                "############",
                "#..........#",
                "#....##....#",
                "#....#.....#",
                "#.....#....#",
                "#....##....#",
                "#..........#",
                "############",
            ],
        ];
        let dt = 1.0 / 60.0;
        let mut bad = Vec::new();
        let mut checked = 0;
        for rows in rooms {
            let p = crate::map::parse(&rows);
            let room = Room::from_grid(p.grid, p.props, p.spawn_points);
            for (kind, asleep) in [(Kind::Dummy, false), (Kind::FieldMouse, true)] {
                for speed in [400.0f32, 560.0, 800.0, 1100.0] {
                    for sx in 0..24 {
                        for sy in 0..24 {
                            let start =
                                vec2(1.5 * 16.0 + sx as f32 * 7.0, 1.5 * 16.0 + sy as f32 * 4.5);
                            let mut e = Enemy::new(kind, start);
                            let r = e.radius();
                            if room.is_solid(start, r) {
                                continue;
                            }
                            for a in 0..16 {
                                let ang = a as f32 * std::f32::consts::TAU / 16.0;
                                e.pos = start;
                                e.asleep = asleep;
                                e.vel = vec2(ang.cos(), ang.sin()) * speed;
                                let (mut pr, mut ev) = (Vec::new(), Vec::new());
                                for _ in 0..40 {
                                    e.update(
                                        vec2(-999.0, -999.0),
                                        false,
                                        &room,
                                        dt,
                                        &mut pr,
                                        &mut ev,
                                    );
                                }
                                checked += 1;
                                if room.is_solid(e.pos, r - 0.5) {
                                    bad.push((kind, speed, start, a, e.pos));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(checked > 0);
        assert!(
            bad.is_empty(),
            "{}/{checked} 벽에 박힘, 처음 몇: {:?}",
            bad.len(),
            &bad[..bad.len().min(5)]
        );
    }
}

/// 예고 진행(0..1): 공격 `TELE_FULL_HOLD`초 전에 1이 되어 그대로 남는다(0188). 적·떨어지는 돌·할매 당기기가 같이 쓴다.
pub fn tele_progress(time: f32, dur: f32) -> f32 {
    let lead = t::TELE_FULL_HOLD.min(dur * t::TELE_FULL_SHARE);
    (time / (dur - lead).max(1e-3)).clamp(0.0, 1.0)
}
