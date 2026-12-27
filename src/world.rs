//! 월드 상태와 한 틱의 순서. 모듈들을 엮는 유일한 곳.

use macroquad::prelude::*;

use crate::adventure::{Adventure, Place};
use crate::biome::Biome;
use crate::combat::{dist_to_segment, Feel, Strike};
use crate::enemy::{self, Enemy, Kind, Projectile};
use crate::equipment::Stats;
use crate::i18n::Tr;
use crate::input::Actions;
use crate::items::{Bag, Consumable};
use crate::loot::{self, Loot, LootKind};
use crate::player::{self, Player};
use crate::room::{PropKind, Room};
use crate::sfx;
use crate::tuning as t;

pub mod toss;
pub use camp::CampThing;
pub use toss::Toss;
mod beyond;
mod camp;
mod canopy;
mod cave;
mod chatter;
mod deep;
mod dream;
mod fx;
mod hazards;
mod jay;
mod ledge;
mod lift;
mod lodge;
pub(crate) mod magpie;
mod rewalk;
mod road;
mod story;
mod strike;
mod together;
mod vines;
mod warden;
pub use together::{HAND_GLOW, NUT_SHELL};
mod wild;
pub use deep::*;
pub use fx::*;
pub use hazards::*;
pub use story::*;
use strike::*;

#[derive(Debug, Clone, Copy)]
pub struct Debug {
    pub overlay: bool,
    pub hitboxes: bool,
}

/// 길의 샘(0159). 들어서는 순간이 아니라 발을 담가야 회복한다(말로만 샘이었다).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub pos: Vec2,
    /// 이미 마셨다(한 번만).
    pub drunk: bool,
}

/// 이웃이 누구인가(그림·말).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// 라쿤 포포: 튜토리얼 안내, 쉼터의 가게.
    Popo,
    /// 들쥐 대장 보리: 튜토리얼 보스였다가 돌아온 이웃(docs/decisions/0032).
    Bori,
    /// 누룩 할매: 반쪽 엔딩 뒤 마을에 온다. 실뜨기를 고른다(docs/decisions/0045).
    Halmae,
    /// 돌아온 모모: 마을의 빈 자리에 앉는다(docs/decisions/0046).
    Momo,
    /// 돌아온 도토: 마을 그루터기 밑(docs/decisions/0052).
    Doto,
    /// 땅강아지 장인 수수: 첫 쉼터. 새싹 발톱을 만들어 준다(docs/decisions/0053).
    Susu,
    /// 돌아온 콩이: 마을 위쪽 바위 곁(docs/decisions/0054).
    Kongi,
    /// 돌아온 토끼풀 + 아기 둘(박하·민들레): 마을 모모 자리 곁(0165).
    Clover,
    /// 다른 캐릭터(모모·도토)로 마을을 걸을 때 큰 나무 곁에 남은 Naïl(0249).
    Nail,
}

/// 이웃 NPC: 서 있거나(쉼터) 플레이어 곁으로 걸어온다(튜토리얼의 포포). 막지 않는다.
#[derive(Debug, Clone, Copy)]
pub struct Npc {
    pub who: Who,
    pub pos: Vec2,
    pub prev_pos: Vec2,
    pub face_left: bool,
    /// 따라갈 곳(없으면 제자리).
    pub target: Option<Vec2>,
}

impl Npc {
    /// 제자리에 서 있는 이웃(쉼터).
    pub fn standing(who: Who, pos: Vec2) -> Self {
        Self {
            who,
            pos,
            prev_pos: pos,
            face_left: false,
            target: None,
        }
    }
}

/// 얻은 것(앱이 가방에 넣고 획득 창을 띄운다).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gift {
    /// equipment::WEAPONS 번호.
    Weapon(usize),
    /// equipment::CHARMS 번호.
    Charm(usize),
}

/// 가방에 들지 않는 획득물(사장 2026-11-03: 위 한 줄 알림만으로는 못 보고 지나친다 → 무기·장신구와 같은 획득 창).
/// 월드는 `Juice::found`에 쌓기만 하고, 앱이 꺼내 창으로 보여 준다(그동안 월드는 멈춘다).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// 이웃의 부탁 물건(0273 B, `quests::ALL` 번호).
    Quest(u8),
    /// 뿌리 심장: 최대 체력 +1. 참이면 런을 넘어 남는다(보스 것, `ROOT_HEART_KEEP`까지, 0327 15).
    Heart(bool),
    /// 처음 주운 시든 꽃잎(0164). 둘째부터는 한 줄 알림 그대로.
    Petal,
}

/// 바닥에 놓인 무기·장신구. 닿으면 얻는다(장신구도 상자·엘리트에서 바닥에 떨어진다 — 사장 2026-10-29 "눈으로 봐야 재밌다").
pub struct Pickup {
    pub pos: Vec2,
    pub item: Gift,
    /// 떨어진 뒤 흐른 시간(떨어지는 연출·줍기 대기).
    pub age: f32,
}

impl Pickup {
    pub fn new(pos: Vec2, item: Gift) -> Self {
        Self {
            pos,
            item,
            age: 0.0,
        }
    }
}

/// 런이 들고 다니는 것(0169 R2): 가방·장신구·반딧불·씨앗·뿌리 심장·받을 선물. `suspend::RunSave`가 적는 쪽.
#[derive(Default)]
pub struct Inventory {
    /// 모은 반딧불: 기술을 깨우는 데 쓴다(해금은 나중에). 쓰러지면 조금 잃는다.
    pub glowbugs: u32,
    /// 씨앗: 상점 화폐. 쓰러져도 잃지 않는다.
    pub seeds: u32,
    /// 퀵 아이템(산딸기·쥬시 지렁이).
    pub bag: Bag,
    /// 끼고 있는 장신구(equipment::CHARMS 번호). 바꾸면 `refresh_stats`.
    pub charms: Vec<usize>,
    /// 이번 런에만 먹은 뿌리 심장 수(최대 체력 +1씩) — 가게 것과, 남길 자리가 다 찬 뒤의 보스 것.
    pub root_hearts: i32,
    /// 런을 넘어 남는 뿌리 심장(0327 15): 보스가 떨군 것은 `ROOT_HEART_KEEP`까지 기록에 남는다. 앱이
    /// `seed_run_from_profile`에서 기록 `hearts.kept`로 넣고, 늘면 `save_profile`이 적는다 — 월드는 기록을 모른다.
    pub kept_hearts: i32,
    /// 체력이 깎인 채로 산딸기 없이 지나간 처치 수(불운 보정).
    kills_since_berry: u32,
    /// 이번 틱에 얻은 것. 앱이 가방에 넣고 비운다. 획득물·컷씬·보물 상자 모두 여기로.
    pub gifts: Vec<Gift>,
    /// 지금까지 찾은 장신구(같은 걸 두 번 주지 않게).
    pub charms_found: Vec<usize>,
    /// 상자에서 나올 장신구. 기록이 정하므로 앱이 `seed_run_from_profile`에서 넣는다(0170 R-소) — 월드는 기록을 모른다.
    pub charm_pool: Vec<usize>,
    /// 이 런의 길(상자·가게)에서 찾을 수 있는 무기(그 캐릭터 것 중 아직 없는 것, 0246). 앱이 기록에서 넣는다.
    pub road_weapons: Vec<usize>,
    /// 기록이 더해 주는 장신구 칸(2장 S7b G4 — 수수가 단 주머니, 0412). 앱이 `lore::charm_pockets`로 넣고 `refresh_stats`가 더한다.
    pub pockets: usize,
}

/// 런 통계(0169 R2): 저널 `stat.*`·튜토리얼 단계가 읽는 수. `app/run.rs`가 저장한다.
#[derive(Default)]
pub struct RunStats {
    /// 튜토리얼용 통계: 패링·아이템 먹기·필살기(튀어 나간 수)·솟구침 명중.
    pub parries: u32,
    pub items_used: u32,
    pub drills: u32,
    pub emerge_hits: u32,
    /// 런 통계(저널, 0048): 연 상자, 들른 샘, 드릴 벽 쿵.
    pub chests: u32,
    pub springs: u32,
    pub slams: u32,
    /// 볼링으로 부딪힌 수(0267).
    pub bowls: u32,
    /// 2장 함께 치기를 한 수(저널 0353).
    pub together: u32,
    pub kills: u32,
    /// 솟구침으로 잡은 수(저널용).
    pub emerge_kills: u32,
    /// 콤보 마지막 타가 명중한 수(튜토리얼용).
    pub finisher_hits: u32,
    /// 강공격 명중 수(튜토리얼용, 0161).
    pub heavy_hits: u32,
    /// 굴파기 횟수(튜토리얼용).
    pub burrows: u32,
    /// 부순 것 수(0175).
    pub broken: u32,
}

/// 손맛·연출 상태(0169 R2): 멈춤·흔들림·킥(`feel`), 입자, 소리 큐, 토스트, 거절 표시, 이름 카드, 어둠·음악 끊김.
pub struct Juice {
    pub fx: Vec<Fx>,
    /// 입자 효과 설정(0..=1, 0141). 1보다 작으면 새로 생긴 장식 효과(먼지·흙덩이·불똥·반짝임·실)를 그 비율만 남긴다.
    /// 공격 범위를 보여 주는 고리(Ring)는 놀이 정보라 늘 남긴다.
    pub effects: f32,
    /// 공격 예고 진하기(설정, 0198): 잉크 투명도에 곱한다. 1 = 0196·0197의 값(설정 70%), 기본 설정 50%는 약 0.71.
    pub tells: f32,
    /// `fx` 앞에서부터 이미 남길지 정한 개수(새 효과는 늘 뒤에 붙는다). 줄이는 몫의 누적값.
    fx_checked: usize,
    fx_acc: f32,
    /// 화면 위 한 줄 알림(되살아남, 씨앗)과 남은 시간. 글은 Tr이라 월드는 언어를 모른다.
    pub toast: Option<(Tr, f32)>,
    /// 획득 창으로 보여 줄 것(`Found`): 앱이 프레임마다 꺼낸다.
    pub found: Vec<Found>,
    pub feel: Feel,
    /// 모으는 동안 빨려 드는 먼지의 간격 시계(0168).
    charge_fx_t: f32,
    /// 할 수 없는 행동을 눌렀을 때 HUD가 붉게 떠는 남은 시간(0 = 필살기 게이지, 1 = 퀵 슬롯, 0149).
    pub deny: [f32; 2],
    /// 컷씬 장치(0159). `hush`면 음악을 내린다(보스 곡도 아직). `gloom`은 환경 어둠 위에 덮는 어둠(0~1)과 빛의 자리·반지름.
    /// `boss_card`는 화면 가운데 큰 이름 카드(이름, 설명, 남은 시간). `petals`면 시든 꽃잎이 방을 떠돈다(모모 복선).
    pub hush: bool,
    pub gloom: Gloom,
    /// 컷씬 이펙트가 낸 소리(0159): 앱이 프레임마다 꺼내 튼다(컷씬은 Sfx를 모른다 — 테스트에서 돌릴 수 있게).
    /// 이번 틱에 낼 소리(0169 R1): 앱이 `Sfx::flush`로 비운다. 로직은 오디오 장치를 모른다.
    pub audio: sfx::Queue,
    pub boss_card: Option<(&'static str, Tr, f32)>,
    pub petals: bool,
    /// 이번 틱에 낼 패드 진동 세기(0..1, 0269): 앱이 꺼내 설정 "진동"을 곱해 낸다. 로직은 패드를 모른다(소리와 같다).
    pub rumble: f32,
    /// 발걸음 먼지(0081): 걸은 거리를 모아 한 걸음마다.
    step_dist: f32,
    /// 걸음 수: 두 걸음에 한 번 발소리(0234).
    steps: u32,
}

pub struct World {
    /// 지금 조작하는 캐릭터(게이지 종류 등).
    pub character: crate::equipment::Character,
    pub room: Room,
    pub player: Player,
    pub inv: Inventory,
    pub story: Story,
    pub stats: RunStats,
    pub hazards: Hazards,
    pub juice: Juice,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    /// 도토가 던진 도토리·묻은 도토리(0195). 적의 탄과 따로.
    pub toss: Toss,
    pub pickups: Vec<Pickup>,
    /// 바닥의 반딧불·산딸기.
    pub loot: Vec<Loot>,
    /// 따라다니는 이웃(튜토리얼의 포포).
    pub npc: Option<Npc>,
    /// 제자리의 이웃(쉼터의 포포·보리, 공터에서 돌아온 보리).
    pub neighbors: Vec<Npc>,
    /// 연습: 맞아도 체력이 줄지 않는다(튜토리얼).
    pub no_damage: bool,
    /// 포포의 응원 "쓰러져도 계속"(0041 → 0256). 앱이 넣는다. 쓰러짐이 너그럽다: 실뿌리 없음, 반딧불 30%만 잃는다.
    /// 길의 주인은 그래도 이겨야 지나간다(0256 — 예전에는 주인에게 쓰러지면 그 런은 지나갔다).
    pub assist: bool,
    /// 포포의 응원 "공격 예고 길게"(0256): 적이 깰 때 `windup_mul`에 곱한다. 앱이 넣는다.
    pub tell_mul: f32,
    /// 도감: 만난(깨어 있는 것을 본) 적 종류.
    pub seen: Vec<Kind>,
    /// 모험 구조: 장소·카메라·던전·저장 지점(adventure.rs).
    pub adv: Adventure,
    /// 2장: 따라오는 포포가 밟는 자취(`wild::Trail`). 포포의 몸은 `npc`.
    pub trail: crate::wild::Trail,
    /// 2장 T3: 같이 싸우는 동행(지역의 1장 이웃 — `wild::Companion`)과 맞잡은 손 칸.
    pub companion: Option<crate::wild::Companion>,
    /// 지금 동행은 기록이 불러 세운 것인가(`sync_companion`) — 기록이 더는 부르지 않으면 물러난다(개발 줄이 손으로 세운 동행은 남는다).
    pub companion_lore: bool,
    pub hand: crate::wild::Hand,
    /// 낀 배운 손(0471, `hands::held` — 앱이 기록에서 넣는다)과 지금 달려와 있는 그 이웃.
    pub learned_hand: Option<Who>,
    pub helper: Option<crate::wild::Helper>,
    /// 지키기 동안 처음 함께 치기를 띄웠다 — 차기가 끝나면 `GuardBeat::Together`를 낸다(0347).
    pub(crate) cheer_due: bool,
    /// 이 지역 지도의 전망 자리(P5, `atlas::VANTAGES`): (표시 자리, 지도에 보이게 될 자리). 서면 한 번 알리고 비운다.
    pub vantage: Option<(Vec2, usize)>,
    /// 곁에 선 야영 자리(S1, 0333): 바뀌는 순간 한 번 `AdvEvent::CampReached` — 그 자리를 지도에 "감"으로.
    pub camp_at: Option<usize>,
    /// 꽃 그늘(고르는 일 0354): 꽃 둔덕의 호박벌을 이긴 뒤 그 꽃 자리 — 야영 자리 하나 더(`camps` 끝).
    pub shade: Option<Vec2>,
    /// 지난 틱에 살아 있던 언덕 호박벌의 (꽃 자리, 몸 자리) — 쓰러진 적은 같은 틱에 치워지므로 "있다가 없어짐"으로 잡는다.
    bee_last: Option<(Vec2, Vec2)>,
    /// 지난 틱에 살아 있던 정원 사마귀의 몸 자리(0462 — 호박벌과 같은 "있다가 없어짐").
    mantis_last: Option<Vec2>,
    /// 정원 돌담의 헐거운 칸이 트였나(0462 — 기록이면 지을 때 `apply_errands`, 처음엔 장면의 `Cue::WallGap`).
    pub gap_open: bool,
    /// 물가 숲 생태 조사(0449): 나루 못의 물고기 떼(나루 지도에서만, `fish_tick`이 세운다 — 기록엔 단계만).
    pub school: Option<crate::errands::School>,
    /// 들판에서 들어온 굴(0355) 동안 비켜 둔 것 — 있으면 지금 굴 안이거나 굴에서 쓰러져 어귀에서 깬 참.
    pub cave: Option<cave::CaveAside>,
    /// 동행 수다(0357).
    pub chatter: chatter::Chatter,
    /// 2장 지키기(S4): 이 지도의 지킬 것과 싸움(`wild::Guard`). 털기는 적의 `raid`.
    pub guard: Option<crate::wild::Guard>,
    /// 떠내려가는 배(T4, 0365): 배 바닥과 흐르는 쪽에서 오는 통나무(`wild::Drift`). 그 지역에서만.
    pub drift: Option<crate::wild::Drift>,
    /// 오르는 바구니(T4, 0411): 바구니 바닥과 위에서 쓸고 내려오는 곁가지(`wild::Lift`). 그 지역에서만.
    pub lift: Option<crate::wild::Lift>,
    /// 섬의 솟는 구멍(나루의 밤 셋째 토막, 0366 — `wild::Seeps`). 나루 지도에서만, 열리는 때는 `lore::seeps_open`.
    pub seeps: Option<crate::wild::Seeps>,
    /// 수위(0370 — `wild::Sluices`): 물 칸 묶음과 물목. 찬 묶음의 칸은 막는 자리(`World::wild_walls`).
    pub sluices: Option<crate::wild::Sluices>,
    /// 볕과 자람(0415 — `vines::Vines`): 잊힌 정원의 가림막과 덩굴씨. 막는 덩굴 칸은 `World::wild_walls`.
    pub vines: Option<crate::vines::Vines>,
    /// 세 곳의 씨앗(`trail`, 0417 — `vines::Sowing`): 정원 지도에서만. 끝난 뒤 다시 지으면 다 심은 채(`World::sync_sowing`).
    pub sowing: Option<crate::vines::Sowing>,
    /// 생태 조사(0428): 꺾어 든 엉킨 풀 포기(지도 글자 차례) — 기록에 남기지 않는다(나갔다 오면 다시 꺾는다).
    pub survey_hold: Option<usize>,
    /// 여행자 셋의 짐(0470): 줄에서 풀어 든 짐(여행자 차례 비트) — 기록이 아니라 월드에만, 장소를 떠나면 짐은 줄에 다시 걸려 있다.
    pub packs_held: u8,
    /// 이 월드에서 `GardenArrive`(G-1)를 냈다 · `Fact::Sown`을 냈다(한 번씩).
    pub garden_told: bool,
    /// 뜰 셋(0418): 이 월드에서 막 깨운 화단·끝낸 뜰의 비트 — 앱이 기록에 적기 전에 다시 알리지 않게(`yard_bits`).
    yard_seen: u8,
    /// 씨앗 굴(0419)에서 찾은 꼬리표(비트, 이 월드에서만 — 굴을 나가면 처음부터).
    cellar_found: u8,
    /// 물이 돌아온 개울(0374 — 다루가 풀린 뒤 물가 숲 세 장): 마른 바닥을 덮는 물. 막지 않는다 — 그림만.
    pub creek: Option<crate::wild::Sluices>,
    /// 이 월드에서 구멍을 다 막았다(0366): 날이 샌 뒤에도 장면 동안·나루로 돌아갈 때까지 배가 섬 기슭에 있다 —
    /// 기록(날이 샘)만 보면 배가 선착으로 튄다. 월드를 새로 지으면(돌아가면) 없다.
    pub boat_isle: bool,
    /// 못의 물 지도(T5, 0367): 배 댈 곳(`wild::DOCK_MARK`)이 있는 지도에서만.
    pub pond: Option<crate::wild::Pond>,
    pub docks: Vec<crate::wild::Dock>,
    /// 장대로 모는 나룻배(T5): 나루의 밤이 끝난 뒤 못에 떠 있다(`World::pilot_tick`). 월드를 새로 지으면
    /// 플레이어에게 가장 가까운 댈 곳에서 다시 시작한다 — 기록에 자리를 적지 않는다.
    pub pilot: Option<crate::wild::Pilot>,
    /// 줄을 당겨 부른 배가 지나올 물길 점들(미루의 배웅, 0472 — `world/road.rs`).
    pub boat_glide: Option<Vec<Vec2>>,
    /// 장면 속에서 막 밝힌 2장 등불의 단계(0472) — 기록은 장면 끝에 앱이 적으니 그때까지 그림만 앞선다.
    pub lamp_lit: u8,
    /// 배에 타고 있다: 걷기·공격 입력이 배를 몰고, 적은 닿지 않는다.
    pub aboard: bool,
    /// 수관 마을(0384): 허공에 발이 닿아 떨어지는 중(지난 시간, 초) — `AIR_FALL_SINK` 뒤 아래 층으로.
    pub air_fall: Option<f32>,
    /// 바람 너머(0431): 마지막으로 디딘 바위 칸의 가운데 — 줄·허공에서 떨어지면 여기로 돌아온다(다치지 않는다).
    pub ridge_ledge: Option<Vec2>,
    /// 바람 너머의 사건 알림(B-1 닿음 · 첫 줄 건넘, 0432)을 이 월드에서 이미 냈다 — 앱이 기록을 적기 전에 다시 알리지 않게.
    pub beyond_told: bool,
    /// 줄다리(0440)의 장면 알림을 이 월드에서 몇째까지 냈나(1 = B-7 `BridgeHead`, 2 = B-8 `BridgeEnd`) — `beyond_told`와 따로라
    /// 같은 월드에서 B-7 다음 B-8이 열린다.
    pub bridge_told: u8,
    /// 수관 마을의 사건 알림을 이 월드에서 이미 냈다(밑동 닿음 C-1 · 가지 층에 섬 — 0384). 장소마다 새 월드라 한 번씩.
    pub canopy_told: bool,
    /// 이 월드에서 `CanopyPlaza`를 냈다(C-2, 0406 — 한 번만).
    pub plaza_told: bool,
    /// 길머리 선반 곁의 윗마을 방울(C-8, 0414): 마지막으로 친 때(`World::time` — 흔들림 그림) · 나들이에서 돌아와 칠 때까지 남은 초.
    pub bell_rung: f32,
    pub bell_wait: Option<f32>,
    /// 2장 초록 가장자리: 개미 굴 터(0335). 다 잡으면 비운다.
    pub nest: Option<crate::wild::Nest>,
    /// 2장 들판 지도의 글자 칸(0342): 사람·읽을 것이 서는 자리(`lore.rs`의 글자). 누가 서는지는 `adv.lore`.
    pub wild_marks: Vec<(char, Vec2)>,
    /// 이 들판 지역의 길목 칸(지도 끝의 `<`·`>`·`^`·`v` 등) — 숲 가장자리 나무가 길목을 막아 보이지 않게 비운다(◆4).
    pub way_cells: Vec<(i32, i32)>,
    /// 길목으로 나가는 흙길(굽기의 길 선분, `wild::Region::way_paths`).
    pub way_paths: Vec<(Vec2, Vec2)>,
    /// 포포가 볼 길목과 자리: 지역을 만들 때 셈하고 진행에 따른 막힘은 그때그때 본다.
    way_marks: Vec<(crate::wild::Way, Vec2)>,
    /// 포포가 읽고 있는 것(0342): 곁으로 가서 손을 적시고 만진다 — 다 읽으면 `AdvEvent::Read`.
    pub reading: Option<crate::wild::Reading>,
    /// 2장 P4: 황새 두두의 싸움터(가지·날개 쓸기). 황새가 없는 곳은 None.
    pub yard: Option<crate::wild::Yard>,
    /// 2장 외나무 마루(0349): 이 지도의 주인 자리와 싸움터. 주인이 지금 어떤지는 `adv.lore`(`World::sync_keeper`).
    pub keeper: Option<crate::wild::Perch>,
    /// 물가 숲의 주인 다루네 마당(0373 — `wild::Lodge`): 굴러가는 통나무·쓰러진 나무·차오르는 물. 둑 지도에서만.
    pub lodge: Option<crate::wild::Lodge>,
    /// 잊힌 정원의 주인 어치 토리의 싸움터(0423 — `jay::Grove`): 묻을 자리·떨어지는 도토리·덩굴 벽·싹. 정원 지도에서만.
    pub grove: Option<crate::jay::Grove>,
    /// 바람 너머의 주인 조청 할배의 싸움(0437 — `warden::Pass`): 섬을 잇는 줄 셋·단계·굵은 줄. 바람 고개 지도에서만.
    pub pass: Option<crate::warden::Pass>,
    /// 확인용 개발 줄(0437): 주인이 처음 설 때의 체력(단계 확인 — 한 번 쓰고 비운다).
    pub keeper_hp_once: Option<i32>,
    /// 라미의 판자를 잠시 걷어 둔다(H-8 장면, 0351): 기록은 장면 앞에 적히지만 판자는 장면 속에서 선다(`Cue::Board`).
    pub board_down: bool,
    /// 밤의 짙기(0..1, 0364): 들판은 기록의 함수 `lore::night_at`을 향해 `wild_pre`가 `NIGHT_FADE`초에 걸쳐 옮기고,
    /// 장면은 `Step::Night`로 내린다. 어둠 지도는 지대의 어둠에 이것을 섞는다(`World::darkness`).
    pub night: f32,
    /// 둑 위의 다루가 꼬리로 물을 친 때(`World::time`, W-3 `Cue::TailSlap`) — 그림이 꼬리 들기 → 치기 칸을 고른다.
    pub daru_slap: Option<f32>,
    /// 물벽에 떠밀리는 중(W-3 `Cue::Wash`): 나루에 닿으면 `AdvEvent::Venture(Fact::Washed)`.
    pub washing: bool,
    /// 언덕 굴 끝방의 물구멍으로 드는 중(0453): 건너가면 굴을 끝내고 물가 숲 웅덩이 곁으로.
    pub burrowing: bool,
    /// 물구멍으로 막 나왔다: 들판의 첫 틱에 `AdvEvent::BurrowFound`(굴 완주 장면이 먼저 돌고 난 뒤 — 장면 동안 월드는 멈춘다).
    pub burrow_due: bool,
    pub debug: Debug,
    /// 적을 다 잡으면 다음 웨이브를 자동으로 띄운다. 시나리오는 끌 수 있다.
    pub auto_waves: bool,
    /// 이번 런의 실뜨기(엔딩 뒤 어려움, docs/decisions/0043). 새로 나온 적에 한 번 건다.
    pub knots: crate::knots::Knots,
    /// 실의 꿈(0055): 쓰러진 적이 아무것도 떨어뜨리지 않는다(기록이 공정하게).
    pub dream: bool,
    /// 2장 주인의 꿈(0478)을 두른 실 — 싸움터 밖으로 나가지 못한다(`world/dream.rs`).
    pub dream_pen: Option<Rect>,
    /// 길의 샘(0159): 쉼방 가운데의 맑은 샘. 발을 담그면 한 번 가득 회복.
    pub spring: Option<Spring>,
    /// 가장 깊은 곳의 실매듭 끊기(0162). 있으면 할매·매듭·당기기가 돈다.
    pub deep: Option<Deep>,
    /// 끝방의 출구 자리(0159)와 생긴 뒤 흐른 초: 화면 밖이면 HUD 가장자리 표시가 가리킨다(`EXIT_MARK_DELAY` 뒤).
    /// 장소를 옮기면 없어진다.
    pub exit_at: Option<Vec2>,
    pub exit_age: f32,
    /// 지금 환경. `biome_by_wave`면 웨이브가 깊이를 대신해 바뀐다.
    pub biome: Biome,
    pub biome_by_wave: bool,
    pub wave: u32,
    pub time: f32,
    /// 이 지역에 들어선 시각(`time` 기준, 0390). `take_way`는 시계를 옮기니(그림이 이어지게) "들어선 지"는 이것으로 잰다.
    pub here_since: f32,
    /// 이번 틱의 공격 히트박스(디버그 표시용).
    pub last_strike: Option<Strike>,
    respawn_timer: f32,
    /// 달리며 모으기의 땅울림이 켜져 있나(0215): 켜지고 꺼지는 틱에 소리를 낸다/멈춘다.
    run_rumble: bool,
    /// 볼링 타격 번호(0267, 맞은 적이 같은 부딪힘에 두 번 맞지 않게).
    bowl_id: u32,
    enemy_events: Vec<enemy::Event>,
    /// 문을 넘어 쫓는 적(0321)이 같이 읽는 거리 지도. 쫓는 적이 있을 때만 세고, 플레이어의 칸·문·상자가 바뀔 때만 다시 센다.
    chase: Option<crate::chase::Flow>,
}

impl World {
    /// 지금의 어둠(짙기, 플레이어 둘레 빛 반지름): 지대의 어둠에 밤(0364)을 섞는다. 렌더는 `biome.darkness()` 대신 이것을.
    pub fn darkness(&self) -> (f32, f32) {
        let (d, r) = self.biome.darkness();
        let n = self.night.clamp(0.0, 1.0);
        if n <= 0.0 {
            return (d, r);
        }
        let (nd, nr) = if d > 0.0 {
            (d.max(t::NIGHT_DARK), r.min(t::NIGHT_R))
        } else {
            (t::NIGHT_DARK, t::NIGHT_R)
        };
        let (d, r) = (d + (nd - d) * n, r + (nr - r) * n);
        if self.drift.is_some() {
            // 탁 트인 강 위의 밤은 달빛이 든다(0380 — 어두운 물에 흐름이 안 보였다).
            return (d * t::DRIFT_MOON, r * 1.5);
        }
        (d, r)
    }

    /// 어둠의 색(`Biome::shade`에 밤의 푸른 그늘을 섞는다).
    pub fn shade(&self) -> (f32, f32, f32) {
        let (r, g, b) = self.biome.shade();
        let n = self.night.clamp(0.0, 1.0);
        let (nr, ng, nb) = t::NIGHT_SHADE;
        (r + (nr - r) * n, g + (ng - g) * n, b + (nb - b) * n)
    }

    /// 해가 드는 몫(`Biome::sunlit`): 밤이면 해 그림자가 없다.
    pub fn sunlit(&self) -> f32 {
        self.biome.sunlit() * (1.0 - self.night.clamp(0.0, 1.0))
    }

    /// 싸움이 남긴 것을 치운다(0230 R13 → 0248): 위험물 + 플레이어가 던지고 묻고 깐 것(`toss` — 도토리 탄·묻은 도토리·가시 덤불).
    /// 방에 들어갈 때·쓰러져 일어날 때·꿈의 다음 보스 앞에서. 둘을 따로 부르면 한쪽을 빠뜨린다(쓰러진 자리에 덤불이 남았다).
    pub fn clear_fight(&mut self) {
        self.hazards.clear_fight();
        self.toss.clear();
    }

    /// 장소가 바뀐다(어두운 한가운데): 고치까지 전부.
    pub fn clear_place(&mut self) {
        self.hazards.clear_all();
        self.toss.clear();
    }
}

impl Default for Juice {
    fn default() -> Self {
        Self {
            feel: Feel::default(),
            fx: Vec::new(),
            effects: 1.0,
            tells: 1.0,
            fx_checked: 0,
            fx_acc: 0.0,
            audio: sfx::Queue::default(),
            toast: None,
            found: Vec::new(),
            deny: [0.0; 2],
            boss_card: None,
            hush: false,
            gloom: Gloom::NONE,
            petals: false,
            rumble: 0.0,
            charge_fx_t: 0.0,
            step_dist: 0.0,
            steps: 0,
        }
    }
}

impl World {
    pub fn new() -> Self {
        let room = Room::new();
        let player = Player::new(room.center());
        let mut w = Self {
            character: crate::equipment::Character::Mole,
            room,
            player,
            inv: Inventory::default(),
            story: Story::default(),
            stats: RunStats::default(),
            hazards: Hazards::default(),
            juice: Juice::default(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            toss: Toss::default(),
            pickups: Vec::new(),
            loot: Vec::new(),
            seen: Vec::new(),
            npc: None,
            neighbors: Vec::new(),
            no_damage: false,
            assist: false,
            tell_mul: 1.0,
            adv: Adventure::default(),
            trail: crate::wild::Trail::default(),
            companion: None,
            companion_lore: false,
            hand: crate::wild::Hand::default(),
            learned_hand: None,
            helper: None,
            cheer_due: false,
            vantage: None,
            camp_at: None,
            shade: None,
            bee_last: None,
            mantis_last: None,
            gap_open: false,
            school: None,
            cave: None,
            chatter: Default::default(),
            nest: None,
            wild_marks: Vec::new(),
            way_cells: Vec::new(),
            way_paths: Vec::new(),
            way_marks: Vec::new(),
            reading: None,
            guard: None,
            drift: None,
            lift: None,
            seeps: None,
            sluices: None,
            vines: None,
            sowing: None,
            survey_hold: None,
            packs_held: 0,
            garden_told: false,
            yard_seen: 0,
            cellar_found: 0,
            creek: None,
            boat_isle: false,
            pond: None,
            docks: Vec::new(),
            pilot: None,
            boat_glide: None,
            lamp_lit: 0,
            aboard: false,
            air_fall: None,
            ridge_ledge: None,
            beyond_told: false,
            bridge_told: 0,
            canopy_told: false,
            plaza_told: false,
            bell_rung: f32::NEG_INFINITY,
            bell_wait: None,
            yard: None,
            keeper: None,
            lodge: None,
            grove: None,
            pass: None,
            keeper_hp_once: None,
            board_down: false,
            night: 0.0,
            daru_slap: None,
            washing: false,
            burrowing: false,
            burrow_due: false,
            debug: Debug {
                overlay: false,
                hitboxes: false,
            },
            auto_waves: true,
            knots: crate::knots::Knots::default(),
            dream: false,
            dream_pen: None,
            spring: None,
            deep: None,
            exit_at: None,
            exit_age: 0.0,
            biome: Biome::Meadow,
            biome_by_wave: true,
            wave: 0,
            time: 0.0,
            here_since: 0.0,
            last_strike: None,
            respawn_timer: t::WAVE_RESPAWN_DELAY,
            run_rumble: false,
            bowl_id: 0,
            enemy_events: Vec::new(),
            chase: None,
        };
        w.next_wave();
        w
    }

    /// 적도 웨이브도 없는 방(시나리오·컷씬용).
    pub fn empty() -> Self {
        let mut w = Self::new();
        w.enemies.clear();
        w.wave = 0;
        w.auto_waves = false;
        w.biome = Biome::Meadow;
        w.biome_by_wave = false;
        w
    }

    pub fn spawn_enemy(&mut self, kind: Kind, pos: Vec2) {
        self.enemies.push(Enemy::new(kind, pos));
    }

    pub fn tick(&mut self, a: &Actions) {
        self.step(a);
        self.thin_fx();
    }

    fn step(&mut self, a: &Actions) {
        let dt = t::TICK_DT;
        self.time += dt;
        if self.adventure_pre() {
            // 장소를 바꾸는 중(어두워졌다 밝아짐): 로직은 멈춘다. 흔들림은 잦아든다(0269 B2: 멈춘 오프셋이 남지 않게).
            self.juice.feel.tick(dt);
            self.freeze_interp();
            return;
        }
        let (knots, tells) = (self.knots, self.tell_mul);
        for e in &mut self.enemies {
            e.apply_knots(knots, tells);
        }
        // 문(0094): 열리는 순간 문마다 보라 실이 풀려 흩어지고 흙먼지가 인다.
        if self.room.tick_doors(dt) {
            for p in self.room.door_cells() {
                if (p - self.player.pos).length() < 360.0 {
                    unravel(&mut self.juice.fx, p, 10.0);
                    puff(&mut self.juice.fx, p, 2, self.biome.dust(), 7.0, 0.5);
                }
            }
        }
        self.juice.feel.tick(dt);
        if self.juice.feel.hitstop > 0.0 {
            // 히트스톱: 로직 시계만 멈춘다. 입력은 버퍼에 쌓인다.
            self.juice.feel.hitstop -= dt;
            self.player.buffer(a);
            self.freeze_interp();
            return;
        }

        // 가장 깊은 곳(0162): 감겨 있는 동안은 입력이 닿지 않고 가운데로 끌려간다.
        let still = Actions::default();
        let a = if self.deep.as_ref().is_some_and(|d| d.wrapped > 0.0) {
            &still
        } else {
            a
        };
        // 포포가 읽는 동안(0342)은 곁에 서서 기다린다 — 만지기가 끝나면(말이 열린다) 다시 움직인다.
        // 그 사이 적이 깨어 다가오면 읽기를 그만둔다(0390): 서서 맞지 않게.
        if self.reading.is_some_and(|r| !r.told) && self.threatened() {
            self.reading = None;
            if let Some(n) = self.npc.as_ref() {
                self.trail.rejoin(n.pos);
            }
        }
        let a = if self.reading.is_some_and(|r| !r.told) {
            &still
        } else {
            a
        };
        // 나룻배(T5, 0367): 타고 있으면 걷는 입력이 배를 몬다 — 플레이어는 가만히 서서 배와 함께 간다(`pin_aboard`).
        let a = if self.pilot_tick(a, dt) { &still } else { a };
        // 허공으로 떨어지는 중(0384): 손을 쓸 수 없다.
        let a = if self.air_fall.is_some() { &still } else { a };
        // 2장 T3: 함께 치기가 특기 입력을 먹었으면 그 뒤 모두(플레이어·거절 표시)가 먹은 입력을 본다.
        let together = self.together_press(a);
        let a = together.as_ref().unwrap_or(a);
        // 1. 플레이어 → 아이템·줍기
        let strike = self.tick_player(a, dt);
        self.tick_items(a, dt);
        self.tick_pickups(dt);
        // 2. 적·투사체·장애물. 쓰러진 적은 모았다가 공격 판정 뒤에 떨어뜨린다. 필살기 시동 중에는 멈춘다.
        let frozen = self.player.drill_revving();
        let mut deaths: Vec<(Vec2, Kind)> = Vec::new();
        self.tick_enemies(dt);
        self.tick_companion(dt, &mut deaths);
        self.tick_helper(dt, &mut deaths);
        self.tick_tail(dt);
        // 들판의 것은 들판에서만 — 굴(0355)에 들어간 동안 들판의 지키기·굴 터·마루는 그대로 멈춰 있다.
        if self.adv.place == Place::Wild {
            self.guard_tick(dt);
            self.drift_tick(dt, &mut deaths);
            self.lift_tick(dt, &mut deaths);
            self.seep_tick(dt, &mut deaths);
            self.sluice_tick(dt);
            self.vine_tick(dt);
            self.snare_tick();
            self.sow_tick();
            self.nest_tick();
            self.keeper_tick();
            self.stork_tick(dt);
            self.magpie_tick(dt);
            self.lodge_tick(dt);
            self.grove_tick(dt);
            self.warden_tick(dt);
        }
        self.tick_deaths(&mut deaths);
        self.bowl(&mut deaths);
        self.ledge_falls(&mut deaths);
        self.air_falls(dt);
        self.canopy_tick();
        self.plaza_tick();
        self.garden_tick();
        self.beyond_tick();
        self.yard_tick();
        self.cellar_tick();
        self.ditch_tick();
        self.charge_dust(dt);
        let (summon, bury) = self.enemy_events();
        self.enemy_dirt(dt, frozen);
        let landed = self.rockfall(dt, frozen, &mut deaths);
        self.thorn_pricks(&mut deaths);
        self.summon_mice(summon);
        self.bury_mines(bury);
        let popped = self.tick_mines_and_projectiles(dt, frozen, &mut deaths);
        self.tick_toss(dt, frozen, &mut deaths);
        // 3. 플레이어 공격 → 적·투사체
        self.apply_strike(strike, &mut deaths);
        self.settle_deaths(deaths);
        // 4. 적·투사체·위험물 → 플레이어
        self.hit_player(&landed, &popped);
        // 5. 적끼리 겹침 방지
        self.separate_enemies(dt);
        self.push_enemies_from_player();
        self.dream_hold();
        // 6. 정리
        self.cleanup(dt);
        // 7. 모험(입구·출구·저장, 던전 방, 카메라)
        self.adventure_post();
        // 8. 웨이브(아레나)
        self.tick_waves(dt);
    }

    /// 받아칠 위협이 가까운가(0189): 돌진 중인 적, 다 차 가는 예고, 날아오는 탄이 `PARRY_THREAT_R` 안에.
    fn parry_threat(&self) -> bool {
        let p = self.player.pos;
        let near = |q: Vec2| q.distance_squared(p) < t::PARRY_THREAT_R * t::PARRY_THREAT_R;
        self.enemies.iter().any(|e| {
            e.alive
                && near(e.pos)
                && (e.parryable() || e.telegraph().is_some_and(|k| k >= t::PARRY_THREAT_TELE))
        }) || self
            .projectiles
            .iter()
            .any(|b| b.alive && !b.friendly && near(b.pos) && b.vel.dot(p - b.pos) > 0.0)
            // 할매의 당기기도 받아칠 위협(사장 2026-12-04): 예고가 차 가거나 실이 뻗는 동안은 박자를 기다리지 않는다.
            || self.deep.as_ref().is_some_and(|d| {
                d.pull.is_some_and(|pl| {
                    !pl.judged && pl.time >= pl.windup() * t::PARRY_THREAT_TELE
                })
            })
            || self.log_threat(p)
    }

    /// 받아치기가 볼 쪽(0375, Knellroot 0360을 옮김): 받아칠 수 있는 공격(돌진·혀·날아오는 탄) 가운데 받아치기 창
    /// + `PARRY_AIM_SLACK` 안에 닿는 것, 그중 가장 먼저 닿는 것(같으면 가까운 쪽)의 쪽. 없으면 None — 돌지 않는다.
    pub(crate) fn parry_aim(&self) -> Option<Vec2> {
        let p = self.player.pos;
        let pr = self.player.radius();
        let horizon = self.player.parry_window() + t::PARRY_AIM_SLACK;
        let mut best: Option<(f32, f32, Vec2)> = None;
        let mut take = |eta: f32, at: Vec2| {
            let d = at.distance(p);
            if eta <= horizon && d > 1e-3 && best.is_none_or(|(e, bd, _)| (eta, d) < (e, bd)) {
                best = Some((eta, d, (at - p) / d));
            }
        };
        for e in &self.enemies {
            if let Some(eta) = e.parry_eta(&self.room, p, pr) {
                take(eta, e.pos);
            }
        }
        for b in &self.projectiles {
            let speed = b.vel.length();
            if !b.alive || b.friendly || speed < 1.0 {
                continue;
            }
            let dir = b.vel / speed;
            let to = p - b.pos;
            let along = to.dot(dir);
            let side = (to - dir * along).length();
            if along > 0.0 && side < pr + b.radius() {
                take((along - pr).max(0.0) / speed, b.pos);
            }
        }
        // 다루의 통나무(0373): 앞에서 오는 것은 받아칠 것 — 다루를 겨누지 않고 통나무 쪽으로 돈다.
        for g in self.lodge.iter().flat_map(|l| l.logs.iter()) {
            if !g.back && !g.done && g.coming_at(p, pr, t::BEAVER_LOG_MAX) {
                let along = (p - g.pos).dot(g.dir) - t::BEAVER_LOG_R - pr;
                take(
                    along.max(0.0) / g.speed(),
                    p - g.dir * (pr + t::BEAVER_LOG_R),
                );
            }
        }
        best.map(|(_, _, d)| d)
    }

    /// 1. 플레이어: 입력·공격·먹기, 플레이어 이벤트의 소리·효과. 이번 틱의 공격 판정을 돌려준다.
    fn tick_player(&mut self, a: &Actions, dt: f32) -> Option<Strike> {
        // 1. 플레이어. 드릴 겨누기용으로 맞을 수 있는 적 자리를 넘긴다(0139).
        self.player.targets.clear();
        self.player.targets.extend(
            self.enemies
                .iter()
                .filter(|e| e.alive && e.hittable())
                .map(|e| e.pos),
        );
        self.web_tick();
        self.wild_pre(dt);
        // 나무 속 굴(0456)의 말벌도 번갈아 찌른다 — 들판은 `wild_pre`가 이미 했다.
        if self.adv.place != Place::Wild {
            self.wasp_turns();
        }
        self.player.threat = self.parry_threat();
        self.player.parry_aim = self.parry_aim();
        let strike = self.player.update(a, &self.room, dt);
        self.stream_push_player(dt);
        self.pin_aboard();
        self.wild_post(strike.as_ref(), dt);
        self.last_strike = strike;
        self.deep_tick(dt);
        // 도토의 던지는 손(`Toss`)은 받아치기만 — 매듭·그물·고치·부술 것에는 탄이 닿는다(0195).
        if let Some(s) = strike.filter(|s| s.kind != crate::combat::StrikeKind::Toss) {
            self.touch_world(&s);
        }
        self.take_spawns();
        self.player_rumble(dt);
        self.player_events();
        self.drill_fx();
        strike
    }

    /// 1-1. 땅이 운다: 땅속에서 힘을 모으는 동안(0158)과 달리며 멀리뛰기를 모은 동안(0215). 흔들림·흙알·소리.
    fn player_rumble(&mut self, dt: f32) {
        // 땅속에서 힘을 모으는 동안(0158) 땅이 운다: 힘에 비례해 흔들리고 흙알이 튄다.
        if self.player.is_burrowed() {
            let charge = self.player.burrow_charge();
            if charge > 0.0 {
                self.juice.feel.add_trauma(t::BURROW_RUMBLE_SHAKE * charge);
                if ((self.time / dt).round() as u32).is_multiple_of(t::BURROW_RUMBLE_EVERY) {
                    clods(
                        &mut self.juice.fx,
                        self.player.pos,
                        1 + (2.0 * charge) as usize,
                        DIRT,
                        30.0 + 50.0 * charge,
                    );
                }
            }
        }
        // 달리며 모으기(0215, 사장 "땅파기 모으기처럼 구구구 하는 효과"): 모모·도토가 멀리뛰기를 뛸 수 있게 되면(`RUN_MIN` 뒤)
        // 땅이 울기 시작한다 — 땅파기와 같은 소리·흙 고리, 달리는 동안 흔들림과 발밑 흙알. 뛰거나 멈추면 소리를 끊는다.
        // 콩이도 같다(0491): 굴러 와 펴기가 나갈 만큼 구르면 운다.
        let ready = self.player.run_ready();
        if ready != self.run_rumble {
            self.run_rumble = ready;
            if ready {
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice
                    .fx
                    .push(ring(self.player.pos, 3.0, 10.0, 0.25, DIRT));
            } else {
                self.juice.audio.stop(sfx::Id::Rumble);
            }
        }
        if ready {
            self.juice
                .feel
                .add_trauma(t::BURROW_RUMBLE_SHAKE * t::RUN_RUMBLE);
            if ((self.time / dt).round() as u32).is_multiple_of(t::BURROW_RUMBLE_EVERY) {
                clods(
                    &mut self.juice.fx,
                    self.player.pos + vec2(0.0, 4.0),
                    2,
                    DIRT,
                    55.0,
                );
            }
        }
    }

    /// 1-2. 플레이어 이벤트(휘두름·박자·땅파기·먹기 …) → 소리·효과·월드 일. 다 먹었으면 효과를 건다.
    fn player_events(&mut self) {
        let mut ate = None;
        let mut rose = false;
        let mut parried = false;
        for ev in &self.player.events {
            match ev {
                player::Event::Swing(i) => self.juice.audio.play(sfx::Id::Claw(*i)),
                player::Event::BeatTick => {
                    // 박자가 왔다(0180): 메트로놈 '똑' + 과녁 고리에서 작은 흰 고리가 퍼진다.
                    self.juice.audio.play(sfx::Id::BeatTick);
                    self.juice.fx.push(ring(
                        self.player.pos,
                        t::BEAT_RING_END,
                        t::BEAT_RING_END + 5.0,
                        0.12,
                        Color::new(1.0, 1.0, 1.0, 0.8),
                    ));
                }
                player::Event::Beat(n) => {
                    // 박자에 맞췄다(0167 → 0174): 몸에서 퍼지는 고리 + 연속 수만큼 오르는 음 + 발톱 끝 반짝임.
                    self.juice.audio.play(sfx::Id::Beat(*n));
                    let r1 = 16.0 + 2.0 * (*n).min(4) as f32;
                    self.juice
                        .fx
                        .push(ring(self.player.pos, 6.0, r1, 0.22, WHITE));
                    let p = self.player.pos + self.player.facing * 7.0;
                    self.juice.fx.push(glint(p, WHITE, 0.18));
                }
                player::Event::Heavy => {
                    // 강공격(0161): 마무리 타 소리 + 앞으로 튀는 불똥.
                    self.juice.audio.play(sfx::Id::Claw(2));
                    let p = self.player.pos + self.player.facing * 6.0;
                    spray(&mut self.juice.fx, p, self.player.facing, 6, WHITE, 120.0);
                }
                player::Event::HeavyReady => {
                    // 다 모였다: 발톱이 번쩍 + 짧은 흰 번쩍(0168, 흔들림 설정을 따른다).
                    self.juice.audio.play(sfx::Id::Charge);
                    self.juice.feel.flash = self.juice.feel.flash.max(t::HEAVY_READY_FLASH);
                    let p = self.player.pos + self.player.facing * 7.0;
                    self.juice.fx.push(glint(p, WHITE, 0.35));
                    self.juice.fx.push(ring(p, 2.0, 10.0, 0.2, WHITE));
                }
                player::Event::ChargeStart => self.juice.audio.play(sfx::Id::ChargeUp),
                player::Event::HeavyPerfect => {
                    // 딱 맞춘 강타(0168): 박자 음(가장 높은 것) + 큰 반짝임.
                    self.juice.audio.play(sfx::Id::Beat(4));
                    let p = self.player.pos + self.player.facing * 8.0;
                    self.juice.fx.push(glint(p, WHITE, 0.3));
                    self.juice.fx.push(ring(p, 4.0, 16.0, 0.18, WHITE));
                }
                player::Event::Burrow => {
                    // 파고들기(0160): 흙이 확 튀고 화면이 살짝 — 톡 한 번이 "동작"으로 읽히게.
                    self.stats.burrows += 1;
                    self.juice.audio.play(sfx::Id::Burrow);
                    self.juice.feel.add_trauma(t::BURROW_SHAKE);
                    self.juice
                        .fx
                        .push(ring(self.player.pos, 4.0, 18.0, 0.22, DIRT));
                    clods(&mut self.juice.fx, self.player.pos, 10, DIRT, 85.0);
                    puff(
                        &mut self.juice.fx,
                        self.player.pos,
                        3,
                        self.biome.dust(),
                        6.0,
                        0.4,
                    );
                }
                player::Event::Rumble => {
                    // 힘 모으기 시작(0158): 땅이 울기 시작하는 소리 + 작은 흙 고리.
                    self.juice.audio.play(sfx::Id::Rumble);
                    self.juice
                        .fx
                        .push(ring(self.player.pos, 3.0, 10.0, 0.25, DIRT));
                }
                player::Event::Emerge => {
                    // 땅이 터진다(0090): 맞는 반지름의 밝은 고리 + 밀쳐내는 반지름까지 퍼지는 흙 고리.
                    // 모은 힘(0158)만큼 고리·흙·흔들림이 크고, 다 모았으면 소리도 무겁다.
                    let charge = self.player.burrow_charge();
                    let k = 1.0 + (t::EMERGE_CHARGE_RADIUS - 1.0) * charge;
                    self.juice.audio.stop(sfx::Id::Rumble);
                    self.juice.audio.play(if charge >= 0.5 {
                        sfx::Id::EmergeBig
                    } else {
                        sfx::Id::Emerge
                    });
                    self.juice.fx.push(ring(
                        self.player.pos,
                        6.0,
                        self.player.emerge_radius_for(charge) + 4.0,
                        0.22 + 0.08 * charge,
                        WHITE,
                    ));
                    self.juice.fx.push(ring(
                        self.player.pos,
                        10.0,
                        t::EMERGE_PUSH_RADIUS * k,
                        0.32 + 0.1 * charge,
                        DIRT,
                    ));
                    self.juice
                        .feel
                        .add_trauma(t::EMERGE_BURST_SHAKE * (1.0 + charge));
                    let n = 14 + (12.0 * charge) as usize;
                    let speed = 110.0 * k;
                    burst(&mut self.juice.fx, self.player.pos, n, DIRT, speed);
                    clods(&mut self.juice.fx, self.player.pos, n, DIRT, speed);
                    puff(
                        &mut self.juice.fx,
                        self.player.pos,
                        4 + (4.0 * charge) as usize,
                        self.biome.dust(),
                        8.0 + 4.0 * charge,
                        0.45 + 0.15 * charge,
                    );
                }
                player::Event::DrillRev => {
                    // 부아아…: 소리 하나가 시동부터 돌진 끝까지 간다.
                    self.juice
                        .audio
                        .play(sfx::Id::Drill(self.player.talents.pick[2] as usize));
                    self.juice
                        .fx
                        .push(ring(self.player.pos, 22.0, 3.0, t::DRILL_REV, RAGE));
                }
                player::Event::Drill => {
                    // …아앙: 튀어 나간다.
                    self.stats.drills += 1;
                    let p = self.player.pos;
                    self.juice.fx.push(ring(p, 4.0, 22.0, 0.25, WHITE));
                    burst(&mut self.juice.fx, p, 14, DIRT, 120.0);
                    self.juice.feel.add_trauma(t::DRILL_START_SHAKE);
                }
                player::Event::DrillWall => {
                    self.stats.slams += 1;
                    self.juice
                        .audio
                        .stop(sfx::Id::Drill(self.player.talents.pick[2] as usize));
                    self.juice.audio.play(sfx::Id::DrillWall);
                    let p = self.player.pos + self.player.facing * 6.0;
                    self.juice
                        .fx
                        .push(ring(p, 6.0, t::DRILL_WALL_RADIUS + 10.0, 0.35, WHITE));
                    self.juice
                        .fx
                        .push(ring(p, 4.0, t::DRILL_WALL_RADIUS, 0.3, RAGE));
                    self.juice
                        .fx
                        .push(ring(p, 2.0, t::DRILL_WALL_RADIUS * 0.6, 0.25, DIRT));
                    burst(&mut self.juice.fx, p, 30, DIRT, 170.0);
                    burst(&mut self.juice.fx, p, 10, RAGE, 120.0);
                    clods(&mut self.juice.fx, p, 10, DIRT, 110.0);
                    puff(&mut self.juice.fx, p, 5, self.biome.dust(), 10.0, 0.5);
                    self.juice.feel.flash = t::DRILL_WALL_FLASH;
                }
                player::Event::Ate(c) => ate = Some(*c),
                // 모모(0056): 뛰어오를 때 흙먼지, 내려앉을 때 작은 고리(이어 뛰기는 크게 + 흔들림).
                player::Event::Hop => {
                    self.stats.burrows += 1;
                    self.juice.audio.play(sfx::Id::Dodge);
                    burst(&mut self.juice.fx, self.player.pos, 6, DIRT, 50.0);
                    puff(
                        &mut self.juice.fx,
                        self.player.pos + vec2(0.0, 4.0),
                        2,
                        self.biome.dust(),
                        4.0,
                        0.35,
                    );
                }
                player::Event::Land(big) => {
                    let p = self.player.pos;
                    if *big {
                        let r = self.player.chain_radius();
                        self.juice.audio.play(sfx::Id::WallHit);
                        self.juice.feel.add_trauma(t::CHAIN_LAND_SHAKE);
                        self.juice.fx.push(ring(p, 4.0, r + 4.0, 0.25, PETAL));
                        self.juice.fx.push(ring(p, 2.0, r, 0.2, DIRT));
                        burst(&mut self.juice.fx, p, 12, DIRT, 110.0);
                        burst(&mut self.juice.fx, p, 6, PETAL, 80.0);
                    } else {
                        self.juice.fx.push(ring(p, 2.0, 9.0, 0.15, DIRT));
                    }
                    puff(
                        &mut self.juice.fx,
                        p + vec2(0.0, 4.0),
                        if *big { 5 } else { 2 },
                        self.biome.dust(),
                        5.0,
                        0.4,
                    );
                }
                // 회피의 밀치기(0214): 흙먼지 고리(밀치는 둘레만큼) — 맞힘 소리는 없다.
                player::Event::Shove => {
                    let p = self.player.pos;
                    self.juice
                        .fx
                        .push(ring(p, 3.0, t::SHOVE_RADIUS, 0.16, DIRT));
                    puff(
                        &mut self.juice.fx,
                        p + vec2(0.0, 4.0),
                        3,
                        self.biome.dust(),
                        6.0,
                        0.35,
                    );
                }
                player::Event::Stamp => {
                    let p = self.player.pos;
                    self.juice.audio.play(sfx::Id::Emerge);
                    self.juice.feel.add_trauma(t::STAMP_SHAKE);
                    self.juice
                        .fx
                        .push(ring(p, 2.0, t::TAL_STAMP_RADIUS, 0.18, PETAL));
                    burst(&mut self.juice.fx, p, 5, DIRT, 70.0);
                }
                // 멀리뛰기 착지(0209): 모모는 밟기 고리(반지름 = 타격) + 흔들림, 도토는 흙먼지만.
                player::Event::JumpLand { stomp } => {
                    let p = self.player.pos;
                    if *stomp {
                        let r = self.player.jump_stomp_radius();
                        self.juice.audio.play(sfx::Id::WallHit);
                        self.juice.feel.add_trauma(t::JUMP_STOMP_SHAKE);
                        self.juice.fx.push(ring(p, 3.0, r + 3.0, 0.22, PETAL));
                        self.juice.fx.push(ring(p, 2.0, r, 0.18, DIRT));
                        burst(&mut self.juice.fx, p, 9, DIRT, 95.0);
                    } else {
                        self.juice.fx.push(ring(p, 2.0, 11.0, 0.16, DIRT));
                    }
                    puff(
                        &mut self.juice.fx,
                        p + vec2(0.0, 4.0),
                        4,
                        self.biome.dust(),
                        5.0,
                        0.4,
                    );
                }
                player::Event::LedgeLand => {
                    self.juice.audio.play(sfx::Id::Step);
                    self.juice.feel.add_trauma(t::LEDGE_LAND_SHAKE);
                    puff(
                        &mut self.juice.fx,
                        self.player.pos + vec2(0.0, 5.0),
                        3,
                        self.biome.dust(),
                        7.0,
                        0.45,
                    );
                }
                player::Event::Bury => {
                    // 도토리 묻기(0195): 흙이 튀고 묻는 소리.
                    self.juice.audio.play(sfx::Id::Burrow);
                    let p = self.player.pos + self.player.facing * 10.0;
                    clods(&mut self.juice.fx, p, 8, DIRT, 70.0);
                }
                player::Event::Rose => rose = true,
                player::Event::Parry => parried = true,
                // 콩이(0372): 웅크리면 흙먼지, 풀면 작은 고리, 껍데기에 튕기면 딱 + 흰 고리.
                player::Event::Curl => {
                    self.stats.burrows += 1;
                    self.juice.audio.play(sfx::Id::Dodge);
                    burst(&mut self.juice.fx, self.player.pos, 5, DIRT, 45.0);
                }
                player::Event::Uncurl => {
                    let p = self.player.pos;
                    let r = if self.player.talents.curl_push() {
                        t::TAL_PUSH_RADIUS
                    } else {
                        9.0
                    };
                    self.juice.fx.push(ring(p, 2.0, r, 0.16, DIRT));
                }
                // 굴러 와 펴기(0491): 둘레를 치는 고리 + 쿵 — 모모의 멀리뛰기 밟기와 같은 무게.
                player::Event::Slam => {
                    let p = self.player.pos;
                    let r = self.player.slam_radius();
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::JUMP_STOMP_SHAKE);
                    self.juice.fx.push(ring(p, 3.0, r + 3.0, 0.22, WHITE));
                    self.juice.fx.push(ring(p, 2.0, r, 0.18, DIRT));
                    burst(&mut self.juice.fx, p, 9, DIRT, 95.0);
                }
                player::Event::Roll => {
                    self.stats.drills += 1;
                    let p = self.player.pos;
                    self.juice.audio.play(sfx::Id::Dodge);
                    self.juice.fx.push(ring(p, 4.0, 20.0, 0.22, WHITE));
                    burst(&mut self.juice.fx, p, 10, DIRT, 110.0);
                    self.juice.feel.add_trauma(t::ROLL_SHAKE);
                }
                // 굴러 박기가 벽에 튕김(0395): 몸 가운데가 아니라 벽에 닿은 자리에서, 흙은 벽에서 바깥으로.
                player::Event::RollWall => {
                    self.stats.slams += 1;
                    let n = self.player.wall_normal;
                    let p = self.player.pos - n * self.player.radius();
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::ROLL_WALL_SHAKE);
                    self.juice.fx.push(ring(p, 2.0, 12.0, 0.18, DIRT));
                    spray(&mut self.juice.fx, p, n, 10, DIRT, 120.0);
                    clods(&mut self.juice.fx, p, 4, DIRT, 90.0);
                }
                // 등딱지 튕김은 맞기 판정(플레이어 틱 뒤)에서 월드가 바로 소리·효과를 낸다(`shell_bounce`).
                player::Event::Hurt | player::Event::Die | player::Event::ShellBounce => {}
            }
        }
        if let Some(c) = ate {
            self.finish_eating(c);
        }
        if rose {
            self.worm_rise();
        }
        if parried {
            self.together_on_parry();
        }
    }

    /// 1a. 퀵 아이템·거절 표시·먹기 시작·토스트 시계.
    fn tick_items(&mut self, a: &Actions, dt: f32) {
        // 1a. 퀵 아이템
        self.inv.bag.flash = (self.inv.bag.flash - t::TICK_DT).max(0.0);
        if a.item_prev || a.item_next {
            self.inv.bag.cycle(a.item_next);
        }
        for d in &mut self.juice.deny {
            *d = (*d - dt).max(0.0);
        }
        // 할 수 없는 행동(0149): 눌렀는데 아무 일도 안 일어나면 고장 난 줄 안다(0093과 같은 까닭).
        // "안 돼" 소리 + 그 HUD 칸이 붉게 떤다. 필살기는 발치에 김이 픽 빠진다.
        if self.player.is_alive() && self.player.special_denied(a) {
            self.deny_feedback(0);
            puff(
                &mut self.juice.fx,
                self.player.pos + vec2(0.0, 4.0),
                2,
                GRAY,
                4.0,
                0.3,
            );
        }
        if a.use_item
            && self.player.is_alive()
            && (self.inv.bag.count(self.inv.bag.selected) == 0 || self.player.item_cooling())
        {
            self.deny_feedback(1);
        }
        if self.player.wants_to_eat() {
            self.start_eating();
        }
        if let Some((_, time)) = self.juice.toast.as_mut() {
            *time -= dt;
            if *time <= 0.0 {
                self.juice.toast = None;
            }
        }
        if let Some((_, _, time)) = self.adv.biome_card.as_mut() {
            *time -= dt;
            if *time <= 0.0 {
                self.adv.biome_card = None;
            }
        }
    }

    /// 1b·1c. 획득물(무기)과 떨어진 것(반딧불·씨앗·가방 아이템·뿌리 심장) 줍기.
    fn tick_pickups(&mut self, dt: f32) {
        // 1b. 획득물: 떨어진 것처럼 자석 거리 안이면 끌려온다(0207).
        let ppos = self.player.pos;
        let mut got = Vec::new();
        let pull = t::LOOT_MAGNET_MAX_SPEED * dt;
        // 까치 고리(0412): 끌려오는 거리가 늘어난다.
        let magnet = t::LOOT_MAGNET_RADIUS * self.player.stats.reach;
        let room = &self.room;
        self.pickups.retain_mut(|p| {
            p.age += dt;
            // 막 떨어진 것은 잠깐 줍지 않는다(떨어지는 걸 보게, 떨어진 것과 같은 규칙).
            if p.age < t::LOOT_PICKUP_DELAY {
                return true;
            }
            let to = ppos - p.pos;
            let d = to.length();
            if d < magnet && d > 0.0 {
                // 반딧불처럼 벽에 막힌다(0388) — 전에는 벽을 보지 않고 곧게 끌려와 한 칸 벽 너머의 무기가 벽을 뚫고 주워졌다.
                let from = p.pos;
                p.pos += to / d * pull.min(d);
                room.sweep_circle(from, &mut p.pos, 2.0);
            }
            if (p.pos - ppos).length() <= t::PICKUP_RADIUS {
                got.push((p.pos, p.item));
                false
            } else {
                true
            }
        });
        for (pos, item) in got {
            self.inv.gifts.push(item);
            self.juice.audio.play(sfx::Id::Pickup);
            self.juice.fx.push(ring(pos, 4.0, 18.0, 0.3, WHITE));
            burst(&mut self.juice.fx, pos, 14, PROJECTILE, 80.0);
        }

        // 1c. 반딧불·가방 아이템·씨앗. 땅속에서도 줍는다(굴파기로 지나가며 쓸어 담기).
        let alive = self.player.is_alive();
        let mut bag = std::mem::take(&mut self.inv.bag);
        let (mut bugs, mut items, mut hearts, mut seeds) = (0, 0, 0, 0);
        let mut picked_at = Vec::new();
        let room = &self.room;
        self.loot.retain_mut(|l| {
            let can = alive
                && match l.kind {
                    LootKind::Glowbug | LootKind::Seed | LootKind::RootHeart => true,
                    LootKind::Berry => bag.has_room(Consumable::Berry),
                    LootKind::Worm => bag.has_room(Consumable::Worm),
                };
            if !l.update(dt, ppos, can, magnet, room) {
                return true;
            }
            match l.kind {
                LootKind::Glowbug => bugs += 1,
                LootKind::Seed => seeds += 1,
                LootKind::Berry => {
                    bag.add(Consumable::Berry);
                    items += 1;
                }
                LootKind::Worm => {
                    bag.add(Consumable::Worm);
                    items += 1;
                }
                LootKind::RootHeart => hearts += 1,
            }
            picked_at.push((l.pos, l.kind));
            false
        });
        self.inv.bag = bag;
        self.inv.glowbugs += bugs;
        self.inv.seeds += seeds;
        if bugs > 0 || seeds > 0 {
            self.juice.audio.play(sfx::Id::Glowbug);
        }
        if items > 0 {
            self.juice.audio.play(sfx::Id::Pickup);
        }
        if hearts > 0 {
            // 바닥의 뿌리 심장은 보스가 떨군 것뿐(가게 것은 바로 `root_hearts`) — 남길 자리가 있으면 남는 쪽으로.
            let mut kept = false;
            for _ in 0..hearts {
                if self.inv.kept_hearts < t::ROOT_HEART_KEEP {
                    self.inv.kept_hearts += 1;
                    kept = true;
                } else {
                    self.inv.root_hearts += 1;
                }
            }
            self.refresh_stats();
            self.player.heal(self.player.stats.max_hp);
            self.juice.audio.play(sfx::Id::Heal);
            self.juice.found.push(Found::Heart(kept));
        }
        for (pos, kind) in picked_at {
            match kind {
                LootKind::Glowbug => {
                    self.juice.fx.push(ring(pos, 1.0, 5.0, 0.15, GLOW));
                    self.juice.fx.push(glint(pos + vec2(0.0, -3.0), GLOW, 0.3));
                }
                LootKind::Seed => {
                    self.juice.fx.push(ring(pos, 1.0, 6.0, 0.18, SEED));
                    self.juice
                        .fx
                        .push(glint(pos + vec2(0.0, -3.0), WHITE, 0.25));
                }
                LootKind::Berry | LootKind::Worm => {
                    self.juice.fx.push(ring(pos, 2.0, 10.0, 0.2, WHITE));
                    self.juice.fx.push(glint(pos + vec2(0.0, -4.0), WHITE, 0.3));
                }
                LootKind::RootHeart => {
                    self.juice.fx.push(ring(pos, 4.0, 22.0, 0.4, POISON));
                    burst(&mut self.juice.fx, pos, 16, POISON, 90.0);
                }
            }
        }
    }

    /// 2. 적·이웃 한 틱(필살기 시동 중엔 멈춘다). 깨어 있는 적은 도감에 적는다.
    fn tick_enemies(&mut self, dt: f32) {
        // 2. 적·투사체
        // 호박벌의 꽃가루 구름(M4-3) 안이면 적은 플레이어를 못 본다.
        // 나룻배에 탄 동안(T5, 0367)도 — 물 위라 걷는 것도 헤엄치는 것도 닿지 않는다.
        let targetable = self.player.is_alive()
            && !self.player.is_burrowed()
            && !self.aboard
            && !hazards::in_pollen(&self.hazards.pollen, self.player.pos);
        self.enemy_events.clear();
        // 필살기 시동 중에는 적·투사체가 멈춘다(필살기 정지 연출).
        let frozen = self.player.drill_revving();
        // 문을 넘어 쫓기(0321) → 걷는 적 모두(0327): 플레이어 칸에서 퍼진 거리 지도 한 장을 같이 쓴다 —
        // 기둥·막힌 길·가시덤불을 돌아온다.
        if targetable && !frozen && self.enemies.iter().any(|e| e.chases() || e.walks_paths()) {
            crate::chase::Flow::refresh(&mut self.chase, &self.room, self.player.pos);
        } else {
            self.chase = None;
        }
        let gust = crate::wild::gust(self.time);
        // 2장 지키기: 털기는 플레이어가 아니라 지킬 것으로 걷는다(`wild::Raider::steer`).
        let guard_at = self.guard.as_ref().filter(|g| g.live()).map(|g| g.at);
        for e in self.enemies.iter_mut().filter(|_| !frozen) {
            // 플레이어가 몸 폭으로 곧게 보이면 예전 그대로(다가가고, 예고하고, 친다). 안 보이면 길을 따라 걷는다 —
            // 쫓는 적은 길이 없으면(잠긴 문 너머) 그 자리에서 기다리고, 방 안의 적은 예전처럼 곧게 온다.
            let chaser = e.chases();
            // 2장 T2: 턱 위의 적은 그 턱으로 뛰어내리는 것이 플레이어로 가는 가장 짧은 길이면 뛰어내린다(위에서 떨어지는 등장으로).
            if (chaser || e.walks_paths())
                && targetable
                && e.alive
                && !e.asleep
                && e.wake_delay <= 0.0
                && !e.flying()
                && !e.is_boss()
                && e.raid.is_none_or(|r| r.steer(e.pos, e.pos, 1.0).is_none())
                && matches!(
                    e.state,
                    crate::enemy::State::Approach | crate::enemy::State::Keep
                )
                && !self.room.same_level(e.pos, self.player.pos)
            {
                if let Some(land) = self.chase.as_ref().and_then(|f| f.drop_from(e.pos)) {
                    e.pos = land;
                    e.prev_pos = land;
                    e.vel = Vec2::ZERO;
                    e.arrive(crate::enemy::Entry::Drop, t::LEDGE_DROP_TIME);
                    continue;
                }
            }
            let was_following = e.trail.is_some_and(|v| v != Vec2::ZERO);
            e.trail = self
                .chase
                .as_ref()
                .filter(|_| chaser || e.walks_paths())
                .and_then(|f| {
                    let r = e.radius();
                    if f.clear(e.pos, self.player.pos, r) {
                        return None;
                    }
                    f.steer(e.pos, r).or(chaser.then_some(Vec2::ZERO))
                });
            // 2장 보이는 적: 멀리 끌려갔으면 제 자리로 돌아가 다시 잔다.
            if !e.asleep && e.alive {
                if let Some(l) = e.leash.as_mut() {
                    match l.step(e.pos, e.hp, dt) {
                        crate::wild::LeashStep::Walk(d) => e.trail = Some(d),
                        crate::wild::LeashStep::Home => e.asleep = true,
                        crate::wild::LeashStep::Dig => {
                            e.pos = l.nest;
                            e.prev_pos = l.nest;
                            e.vel = Vec2::ZERO;
                            e.asleep = true;
                            e.arrive(crate::enemy::Entry::Burrow, t::BURROW_ARRIVE);
                        }
                        crate::wild::LeashStep::Stay => {}
                    }
                }
            }
            if let (Some(at), Some(r)) = (guard_at, e.raid) {
                let pace = (t::RAID_SPEED * t::PLAYER_SPEED / e.speed().max(1.0)).min(1.0);
                if let Some(d) = r.steer(e.pos, at, pace) {
                    e.trail = Some(d);
                }
            }
            // 알아챔(0346): 열린 싸움의 적이 처음으로 길을 따라 쫓기 시작하면 머리 위에 "!" 한 번.
            e.alert = (e.alert - dt).max(0.0);
            if chaser && !e.alerted && !was_following && e.trail.is_some_and(|v| v != Vec2::ZERO) {
                e.alerted = true;
                e.alert = t::ALERT_TIME;
            }
            // 흰 실 그물(0165): 걷는 적은 느려진다. 나는 것·보스는 그대로.
            e.webbed = (e.webbed - dt).max(0.0);
            if !self.room.webs.is_empty() && !e.flying() && !e.is_boss() {
                let rr = e.radius() + t::WEB_R - 3.0;
                if self
                    .room
                    .webs
                    .iter()
                    .any(|c| (*c - e.pos).length_squared() <= rr * rr)
                {
                    e.webbed = 0.1;
                }
            }
            e.update(
                self.player.pos,
                targetable,
                &self.room,
                dt,
                &mut self.projectiles,
                &mut self.enemy_events,
            );
            // 2장 맴도는 바람: 걷는 적도 밀린다(나는 것·보스·숨은 것은 그대로).
            if gust > 0.0 && e.alive && e.hittable() && !e.flying() && !e.is_boss() {
                if let Some((d, strength)) = self
                    .room
                    .wind
                    .as_ref()
                    .and_then(|w| w.at(e.pos).map(|d| (d, w.strength)))
                {
                    e.pos += d * strength * gust * dt;
                    let r = e.radius();
                    self.room.resolve_circle(&mut e.pos, r);
                }
            }
            // 물살(0275): 걷는 적도 흐르는 쪽으로(나는 것·보스·숨은 것은 그대로) — 밀어 넣기 전술.
            if !self.room.streams.is_empty()
                && e.alive
                && e.hittable()
                && !e.flying()
                && !e.is_boss()
                // 소금쟁이는 물 위를 미끄러진다(0275 P4).
                && e.sp().behavior != crate::species::Behavior::Skater
            {
                if let Some(d) = self.room.stream_at(e.pos) {
                    e.pos += d * t::STREAM_PUSH * dt;
                    let r = e.radius();
                    self.room.resolve_circle(&mut e.pos, r);
                }
            }
            e.walked += (e.pos - e.prev_pos).length();
        }
        // 이웃: 따라갈 곳이 있으면 천천히 걸어간다(가까우면 멈춤).
        if let Some(n) = self.npc.as_mut() {
            n.prev_pos = n.pos;
            if let Some(to) = n.target {
                let d = to - n.pos;
                if d.length() > 6.0 {
                    let step = d.normalize() * t::NPC_SPEED * dt;
                    n.pos += step;
                    if step.x.abs() > 0.1 {
                        n.face_left = step.x < 0.0;
                    }
                }
            }
            // 2장 들판의 포포는 충돌이 없다(S3 — 플레이어가 밟은 자리를 그대로 밟는다, `tick_tail`).
            if self.adv.place != Place::Wild {
                let r = 5.0;
                self.room.resolve_circle(&mut n.pos, r);
            }
        }
        // 도감: 깨어 있는 적을 처음 보면 적어 둔다.
        for e in &self.enemies {
            if !e.asleep && e.kind != Kind::Dummy && !self.seen.contains(&e.kind) {
                self.seen.push(e.kind);
            }
        }
    }

    /// 적 이벤트의 소리·효과. 대장의 소환과 도토의 묻기는 (소환, 묻을 수)로 돌려줘 장애물 처리 뒤에 한다.
    fn enemy_events(&mut self) -> (bool, usize) {
        let mut summon = false;
        let mut bury = 0;
        let mut thumps = Vec::new();
        let mut ripples: Vec<(Vec2, bool)> = Vec::new();
        let mut slams: Vec<(Vec2, bool)> = Vec::new();
        let mut threads = Vec::new();
        let mut rouse = Vec::new();
        let mut arrived = Vec::new();
        let mut drop_branches = false;
        let mut pushes: Vec<Vec2> = Vec::new();
        let mut logs = Vec::new();
        let mut fells = Vec::new();
        let mut jay: Vec<enemy::Event> = Vec::new();
        let mut stomps: Vec<Vec2> = Vec::new();
        for ev in &self.enemy_events {
            match ev {
                enemy::Event::Arrived(entry, at) => arrived.push((*entry, *at)),
                enemy::Event::Charge => self.juice.audio.play(sfx::Id::Charge),
                enemy::Event::WallHit => {
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::ENEMY_WALL_SHAKE);
                }
                enemy::Event::Shoot => self.juice.audio.play(sfx::Id::Shoot),
                enemy::Event::Leap => self.juice.audio.play(sfx::Id::Charge),
                enemy::Event::Land => {
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
                }
                enemy::Event::Summon => summon = true,
                enemy::Event::Bury(n) => bury = *n,
                enemy::Event::Dig => self.juice.audio.play(sfx::Id::Burrow),
                enemy::Event::Dive(at) => {
                    self.juice.audio.play(sfx::Id::Splash);
                    splash(&mut self.juice.fx, *at, 8, 55.0);
                    self.juice.fx.push(ring(*at, 3.0, 12.0, 0.35, SPLASH));
                }
                enemy::Event::Pop => {
                    self.juice.audio.play(sfx::Id::Emerge);
                    self.juice.feel.add_trauma(t::ENEMY_POP_SHAKE);
                }
                enemy::Event::Tongue => self.juice.audio.play(sfx::Id::Shoot),
                enemy::Event::Spore => self.juice.audio.play(sfx::Id::Burrow),
                enemy::Event::Thump(at) => thumps.push(*at),
                enemy::Event::Ripple(at, wet) => ripples.push((*at, *wet)),
                enemy::Event::Slam(at, double) => slams.push((*at, *double)),
                enemy::Event::Thread(at, dir) => threads.push((*at, *dir)),
                enemy::Event::Rouse(at) => rouse.push(*at),
                enemy::Event::Glint => self.juice.audio.play(sfx::Id::Glint),
                enemy::Event::Sweep(at) => {
                    if let Some(y) = self.yard.as_mut() {
                        y.sweeps.push(*at);
                    }
                    puff(&mut self.juice.fx, *at, 8, FEATHER, 16.0, 0.6);
                    self.juice.audio.play(sfx::Id::Impact);
                    self.juice.feel.add_trauma(t::ENEMY_LAND_SHAKE);
                }
                enemy::Event::Branches => drop_branches = true,
                enemy::Event::Stomp(at) => stomps.push(*at),
                enemy::Event::Push(at) => pushes.push(*at),
                enemy::Event::RollLog(at, dir) => logs.push((*at, *dir)),
                enemy::Event::Fell(at, dir) => fells.push((*at, *dir)),
                enemy::Event::Acorns
                | enemy::Event::Raise
                | enemy::Event::Cache(_)
                | enemy::Event::Pull(_) => jay.push(*ev),
                enemy::Event::Pollen(at) => {
                    self.hazards.pollen.push(hazards::Cloud {
                        pos: *at,
                        time: 0.0,
                    });
                    self.juice.audio.play(sfx::Id::Burrow);
                }
            }
        }
        if drop_branches {
            if self.yard.as_ref().is_some_and(|y| y.junk) {
                self.drop_junk();
            } else {
                self.drop_branches();
            }
        }
        for at in pushes {
            self.magpie_push(at);
        }
        for at in stomps {
            self.warden_stomp(at);
        }
        for (at, dir) in logs {
            self.roll_log(at, dir);
        }
        for (at, dir) in fells {
            self.fell_tree(at, dir);
        }
        // 어치 토리(0423): 떨구기·일으키기·묻기·걷기.
        for ev in jay {
            match ev {
                enemy::Event::Acorns => self.jay_volley(),
                enemy::Event::Raise => self.jay_raise(),
                enemy::Event::Cache(at) => self.jay_cache(at),
                enemy::Event::Pull(at) => self.jay_pull(at),
                _ => {}
            }
        }
        for at in rouse {
            self.rouse_fx(at);
        }
        // 소금쟁이 물결(0275 P4): 고리 + 물방울 몇, 작은 첨벙.
        for (at, wet) in ripples {
            self.hazards.waves.push(Wave::ripple(at, wet));
            puff(&mut self.juice.fx, at, 4, STREAM_SPRAY, 7.0, 0.35);
            self.juice.audio.play(sfx::Id::Burrow);
        }
        // 무무의 꼬리 내리치기(0275 P5): 큰 물결 고리(2단계면 조금 뒤에 하나 더) + 물보라·흔들림.
        for (at, double) in slams {
            self.hazards.waves.push(Wave::slam(at, 0.0));
            if double {
                self.hazards.waves.push(Wave::slam(at, -t::MUMU_WAVE_GAP));
            }
            puff(&mut self.juice.fx, at, 10, STREAM_SPRAY, 14.0, 0.45);
            self.juice.audio.play(sfx::Id::Impact);
            self.juice.feel.add_trauma(t::CLOVER_THUMP_SHAKE);
        }
        // 방에 나타났다(0257): 솟으면 흙덩이가 튀고, 떨어지면 먼지가 퍼지고 땅이 울린다.
        for (entry, at) in arrived {
            match entry {
                enemy::Entry::Burrow => {
                    clods(&mut self.juice.fx, at, 6, DIRT, 55.0);
                    self.juice.audio.play(sfx::Id::Emerge);
                }
                enemy::Entry::Drop => {
                    puff(
                        &mut self.juice.fx,
                        at + vec2(0.0, 4.0),
                        4,
                        self.biome.dust(),
                        9.0,
                        0.45,
                    );
                    self.juice.audio.play(sfx::Id::WallHit);
                    self.juice.feel.add_trauma(t::ENEMY_ARRIVE_SHAKE);
                }
                enemy::Entry::Wake => {}
            }
        }
        for at in thumps {
            self.thump_at(at);
        }
        for (at, dir) in threads {
            self.thread_at(at, dir);
        }
        (summon, bury)
    }

    /// 5. 적끼리 겹치지 않게 민다.
    fn separate_enemies(&mut self, dt: f32) {
        // 5. 적끼리 겹침 방지
        for i in 0..self.enemies.len() {
            for j in (i + 1)..self.enemies.len() {
                let (a, b) = self.enemies.split_at_mut(j);
                let (ea, eb) = (&mut a[i], &mut b[0]);
                let d = eb.pos - ea.pos;
                let min = ea.radius() + eb.radius();
                let dist2 = d.length_squared();
                if dist2 < min * min {
                    let push = if dist2 > 1e-4 {
                        d / dist2.sqrt()
                    } else {
                        vec2(1.0, 0.0)
                    } * t::ENEMY_SEPARATION_SPEED
                        * dt;
                    ea.pos -= push;
                    eb.pos += push;
                    let (ra, rb) = (ea.radius(), eb.radius());
                    self.room.resolve_circle(&mut ea.pos, ra);
                    self.room.resolve_circle(&mut eb.pos, rb);
                }
            }
        }
    }

    /// 5b. 플레이어는 걸어 다니는 적을 통과하지 못한다(0261): 땅 위에 있을 때만, 겹친 만큼 둘이 반반 밀려난다(보스는 고정).
    /// 회피·뛰기·땅속에서는 통과한다. 날아다니는 적과 나타나는 중인 적은 건드리지 않는다.
    fn push_enemies_from_player(&mut self) {
        if !self.player.on_foot() && !matches!(self.player.state, player::State::Eat { .. }) {
            return;
        }
        let mut pp = self.player.pos;
        let pr = self.player.radius();
        for e in &mut self.enemies {
            if !e.alive || e.flying() || !e.hittable() {
                continue;
            }
            let d = e.pos - pp;
            let min = pr + e.radius();
            let dist2 = d.length_squared();
            if dist2 >= min * min {
                continue;
            }
            let dir = if dist2 > 1e-4 {
                d / dist2.sqrt()
            } else {
                vec2(1.0, 0.0)
            };
            // 겹친 만큼을 반반 나눠 밀린다. 보스는 밀리지 않고 플레이어가 막힌다.
            let overlap = min - dist2.sqrt();
            // 보스와 겹치면 플레이어 몫이 한 칸 가까이(몸 반지름 둘의 합까지) 되어, 한 번에 옮기고 밀면 벽 속에 박히거나
            // 한 칸 벽 너머로 나갔다 — 넉백처럼 나눠 옮긴다(`sweep_circle`, 0381과 같은 계열, 0387).
            let share = if e.is_boss() { 0.0 } else { 0.5 };
            let (e_from, p_from) = (e.pos, pp);
            e.pos += dir * overlap * share;
            pp -= dir * overlap * (1.0 - share);
            let r = e.radius();
            self.room.sweep_circle(e_from, &mut e.pos, r);
            self.room.sweep_circle(p_from, &mut pp, pr);
        }
        self.player.pos = pp;
    }

    /// 6. 정리: 쓰러진 것 치우기, 효과 시계, 출구·보스 카드 시계, 발걸음 먼지.
    fn cleanup(&mut self, dt: f32) {
        // 6. 정리
        self.enemies.retain(|e| e.alive);
        self.projectiles.retain(|p| p.alive);
        self.tick_fx(dt);
        if self.exit_at.is_some() {
            self.exit_age += dt;
        }
        if let Some((_, _, left)) = &mut self.juice.boss_card {
            *left -= dt;
            if *left <= 0.0 {
                self.juice.boss_card = None;
            }
        }
        // 발걸음 먼지(0081): 걷는 동안 12px마다 발 뒤에 작은 먼지(효과가 넘치면 건너뛴다), 두 걸음에 한 번 발소리(0234).
        let moved = (self.player.pos - self.player.prev_pos).length();
        if self.player.is_alive() && self.player.on_foot() && moved > 0.2 {
            self.juice.step_dist += moved;
            if self.juice.step_dist > STEP_DUST_EVERY {
                self.juice.step_dist = 0.0;
                self.juice.steps = self.juice.steps.wrapping_add(1);
                if self.juice.steps.is_multiple_of(2) {
                    self.juice.audio.play(sfx::Id::Step);
                }
                if self.juice.fx.len() < FX_SOFT_CAP {
                    let back = -(self.player.pos - self.player.prev_pos).normalize_or_zero();
                    let at = self.player.pos + vec2(0.0, 5.0) + back * 3.0;
                    puff(&mut self.juice.fx, at, 1, self.biome.dust(), 3.0, 0.35);
                }
            }
        } else {
            self.juice.step_dist = STEP_DUST_EVERY * 0.6;
        }
    }

    /// 장신구·씨앗으로 능력치를 다시 계산한다.
    pub fn refresh_stats(&mut self) {
        let mut m = self.player.talents.mods();
        m.charm_slots += self.inv.pockets;
        self.player.set_stats(Stats::compute(
            &self.inv.charms,
            self.inv.root_hearts + self.inv.kept_hearts,
            &m,
        ));
    }

    /// 퀵 슬롯 아이템을 먹기 시작한다. 체력이 가득이거나 슬롯이 비었으면 먹지 않는다(아깝지 않게).
    /// 회복은 다 먹었을 때(`Event::Ate`, docs/decisions/0038).
    fn start_eating(&mut self) {
        let p = &mut self.player;
        let c = self.inv.bag.selected;
        if self.inv.bag.count(c) == 0 {
            return;
        }
        if p.hp >= p.stats.max_hp {
            // 아무 일도 안 일어나면 고장 난 줄 안다(튜토리얼에서 막혔다, 0093): 왜 안 먹는지 알린다.
            p.drop_item_press();
            self.juice.toast = Some((|s| s.toast_eat_full, 1.6));
            self.deny_feedback(1);
            return;
        }
        p.start_eat(c);
    }

    /// 다 먹었다: 가방에서 꺼내 회복. 먹는 사이 체력이 가득 찼으면(샘 등) 꺼내지 않는다.
    fn finish_eating(&mut self, c: Consumable) {
        let p = &mut self.player;
        if p.hp >= p.stats.max_hp || !self.inv.bag.take(c) {
            return;
        }
        match c {
            Consumable::Berry => p.heal(p.talents.berry_heal() + p.stats.berry_heal),
            Consumable::Worm => p.heal(p.stats.max_hp),
        }
        self.juice.audio.play(sfx::Id::Heal);
        self.stats.items_used += 1;
        let pos = p.pos;
        self.juice.fx.push(ring(pos, 3.0, 14.0, 0.3, BERRY));
        burst(&mut self.juice.fx, pos, 8, BERRY, 60.0);
    }

    /// 쥬시 지렁이를 다 먹고 일어났다(`Event::Rose`, 0243): 주변을 밀어내고 빛·소리·한마디.
    fn worm_rise(&mut self) {
        let pos = self.player.pos;
        for e in &mut self.enemies {
            let d = e.pos - pos;
            if d.length() < t::REVIVE_PUSH_RADIUS && e.hittable() {
                e.hurt(0, d.normalize_or_zero(), t::REVIVE_PUSH_KNOCKBACK, 0.5);
            }
        }
        for p in &mut self.projectiles {
            if (p.pos - pos).length() < t::REVIVE_PUSH_RADIUS {
                p.alive = false;
            }
        }
        self.juice.audio.play(sfx::Id::Heal);
        self.juice
            .fx
            .push(ring(pos, 4.0, t::REVIVE_PUSH_RADIUS, 0.4, BERRY));
        self.juice
            .fx
            .push(ring(pos, 2.0, t::REVIVE_PUSH_RADIUS * 0.6, 0.3, WHITE));
        burst(&mut self.juice.fx, pos, 20, BERRY, 120.0);
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.0;
            self.juice
                .fx
                .push(glint(pos + vec2(a.cos(), a.sin()) * 10.0, WHITE, 0.4));
        }
        self.juice.feel.add_trauma(t::WORM_RISE_SHAKE);
        self.juice.feel.add_hitstop(t::WORM_RISE_HITSTOP);
        self.juice.toast = Some((|s| s.toast_revive, 2.5));
    }

    pub fn freeze(&mut self) {
        self.freeze_interp();
    }

    fn freeze_interp(&mut self) {
        self.player.prev_pos = self.player.pos;
        for e in &mut self.enemies {
            e.prev_pos = e.pos;
        }
        for p in &mut self.projectiles {
            p.prev_pos = p.pos;
        }
        for l in &mut self.loot {
            l.prev_pos = l.pos;
        }
        if let Some(h) = self.helper.as_mut() {
            h.c.prev_pos = h.c.pos;
        }
        if let Some(n) = self.npc.as_mut() {
            n.prev_pos = n.pos;
        }
        for n in &mut self.neighbors {
            n.prev_pos = n.pos;
        }
        self.adv.prev_cam = self.adv.cam;
    }

    pub fn next_wave(&mut self) {
        self.wave += 1;
        if self.biome_by_wave {
            self.biome = Biome::for_wave(self.wave);
        }
        let (chargers, shooters) = match self.wave {
            1 => (1, 1),
            2 => (2, 1),
            3 => (2, 2),
            _ => (3, 2),
        };
        let ppos = self.player.pos;
        let mut points: Vec<Vec2> = self
            .room
            .spawn_points
            .iter()
            .copied()
            .filter(|p| (*p - ppos).length() >= t::SPAWN_MIN_DIST)
            .collect();
        // 섞기 (Fisher–Yates)
        for i in (1..points.len()).rev() {
            let j = rand::gen_range(0, i + 1);
            points.swap(i, j);
        }
        let mut it = points.into_iter().cycle();
        let depth = self.wave / 3;
        for _ in 0..(chargers + shooters) {
            if let Some(p) = it.next() {
                let kind = crate::species::roll(rand::gen_range(0.0, 1.0), depth, self.biome);
                self.spawn_mob(kind, p);
            }
        }
    }

    /// 적 하나(생쥐는 떼로 둘러서).
    pub fn spawn_mob(&mut self, kind: Kind, p: Vec2) {
        for off in crate::species::pack_offsets(kind) {
            self.enemies.push(Enemy::new(kind, p + off));
        }
    }
}

// ---- 팔레트(렌더와 공유) ---------------------------------------------------------
pub const MOLE: Color = Color::new(0.90, 0.71, 0.47, 1.0);
pub const DIRT: Color = Color::new(0.55, 0.40, 0.28, 1.0);
/// 물살 물보라(0275).
pub const STREAM_SPRAY: Color = Color::new(0.80, 0.92, 1.0, 0.9);
/// 가시뿌리 덤불(0147)·무너지는 돌.
pub const THORN: Color = Color::new(0.52, 0.34, 0.58, 1.0);
pub const ROCK: Color = Color::new(0.46, 0.42, 0.44, 1.0);
/// 황새의 흰 깃(2장 P4 — 날개 쓸기·주저앉을 때).
pub const FEATHER: Color = Color::new(0.97, 0.96, 0.92, 1.0);
/// 떨어진 가지·나무 부스러기.
pub const BARK: Color = Color::new(0.50, 0.36, 0.24, 1.0);
pub const PROJECTILE: Color = Color::new(1.0, 0.85, 0.30, 1.0);
/// 분노 게이지·드릴 불꽃(주황).
pub const RAGE: Color = Color::new(1.0, 0.55, 0.22, 1.0);
pub const POISON: Color = Color::new(0.55, 0.90, 0.35, 1.0);
/// 반딧불 빛.
pub const GLOW: Color = Color::new(0.85, 1.0, 0.45, 1.0);
/// 씨앗(상점 화폐).
pub const SEED: Color = Color::new(0.86, 0.68, 0.40, 1.0);
/// 산딸기.
pub const BERRY: Color = Color::new(0.93, 0.30, 0.38, 1.0);
/// 모모의 꽃잎(이어 뛰기 착지, 0056).
pub const PETAL: Color = Color::new(1.0, 0.70, 0.82, 1.0);
/// 콩이의 등딱지(튕김·열림 번쩍임, 0054).
pub const SHELL: Color = Color::new(0.75, 0.90, 1.0, 1.0);

pub fn enemy_color(kind: Kind) -> Color {
    kind.species().color
}

/// 밀쳐내기(0090): 솟구치기에 안 맞은 둘레의 잡몹을 피해 없이 바깥으로 민다. 가까울수록 세게. 보스는 버틴다.
/// 같은 공격 번호(`id`)로 맞은 적은 이미 맞았으니 건너뛴다.
/// `radius`: 미는 반지름(모은 힘만큼 넓다, 0158).
impl World {
    /// 엔딩 뒤 마을 땅 위로 튀어나온다(0204, 올라오는 전환의 끝): 흙이 터지는 고리 둘 + 흙덩이 + 쿵.
    pub(crate) fn surface_burst(&mut self) {
        let at = self.player.pos;
        self.juice.audio.play(sfx::Id::EmergeBig);
        self.juice.fx.push(ring(at, 6.0, 24.0, 0.3, WHITE));
        self.juice.fx.push(ring(at, 10.0, 36.0, 0.42, DIRT));
        self.juice.feel.add_trauma(t::EMERGE_BURST_SHAKE * 2.0);
        burst(&mut self.juice.fx, at, 24, DIRT, 130.0);
        clods(&mut self.juice.fx, at, 24, DIRT, 130.0);
    }
}

fn emerge_push(
    enemies: &mut [crate::enemy::Enemy],
    origin: Vec2,
    facing: Vec2,
    id: u32,
    radius: f32,
) {
    for e in enemies {
        if e.last_hit_by == id || e.is_boss() || !e.hittable() || e.flying() {
            continue;
        }
        let d = e.pos - origin;
        let reach = radius + e.radius();
        let dist = d.length();
        if dist >= reach {
            continue;
        }
        let k = 1.0 - (1.0 - t::EMERGE_PUSH_EDGE) * (dist / reach);
        e.last_hit_by = id;
        e.hurt(
            0,
            d.normalize_or(facing),
            t::EMERGE_PUSH_KNOCKBACK * k,
            t::EMERGE_PUSH_STUN,
        );
    }
}

/// 쓰러진 이웃에서 풀려 나오는 실의 보라(물든 털의 실 색).
pub const THREAD: Color = Color::new(0.68, 0.45, 0.92, 1.0);
/// 2단계로 깨어난 보스의 붉은 기운(0233): 깨어날 때 둘째 고리, 그 뒤 발밑 고리.
pub const ROUSE: Color = Color::new(0.95, 0.35, 0.45, 1.0);

#[cfg(test)]
mod tests;
