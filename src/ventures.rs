//! 2장 사건 표(S9 `c2.ev.<사건>`, 0334): 사건 = 자리 · 앞 사건 · 끝내는 일 · 끝나면 지도에 드러나는 것 한 줄.
//! 진행은 기록에서 계산한다(`quests.rs`의 방식 — 월드는 기록을 모른다). 월드는 일어난 일(`Fact`)만 알리고,
//! 앱이 `finish_on`으로 기록을 고친다. 아이디는 `docs/chapter-2/regions.md`의 표 — 바꾸지 않는다(0041).

use crate::atlas::{self, Know, BEYOND, CANOPY, GARDEN, HEAD, HILL, VERGE, WATER};
use crate::profile::Profile;

/// 월드가 알리는 일(사건을 끝내는 것). 기록을 모르는 월드가 내고, 어느 사건인지는 표가 고른다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact {
    /// 지키기(S4)가 끝났다 — 지켜 냈든 털렸든 진행은 된다(S4 "다시 하기 없음").
    GuardEnded,
    /// 개미 굴 터의 개미를 다 잡았다(초록 가장자리, 0335).
    NestCleared,
    /// 그 지역의 주인이 주저앉았다(체력이 다해도 쓰러지지 않는 주인, `Enemy::spent`).
    KeeperCalm,
    /// 다루의 물벽에 떠밀려 나루에 닿았다(물가 숲 W-3 끝, M5-2) — 개울 아래의 통나무 더미도 쓸려 갔다.
    Washed,
    /// 섬의 솟는 구멍을 다 막았다 — 날이 샌다(물가 숲 `ferry` 셋째 토막, W-4 끝, 0364).
    Dawn,
    /// 콩이를 디딤돌로 둑 허리의 마지막 턱을 올라 둑 위에 섰다(물가 숲 `weir` 끝, W-5b, 0371).
    Climbed,
    /// 줄기 속 옛길로 올라 가지 층(윗마을)에 섰다(수관 마을 `fall` 끝, C-1, 0384).
    Boughs,
    /// 가지 층 광장에서 다들 위를 올려다봤다 — 꼭대기의 까치 둥지에 뭔가 번쩍(수관 마을 `quarrel` 끝, C-2, 0406).
    NestSeen,
    /// 새 승강 바구니의 첫 오름을 지켜 내고 꼭대기에 닿았다(수관 마을 `lift` 끝, C-7, 0411).
    Summit,
    /// 세 곳의 씨앗을 다 심어 돌담 틈의 덩굴이 담을 넘는 길이 됐다(잊힌 정원 `trail` 끝, G-1, 0417).
    Sown,
    /// 오르막의 첫 줄을 건너 맞은편 바위에 섰다(바람 너머 `offmap` 끝, B-1, 0432).
    Crossed,
    /// 사람들이 모인 뒤 바람 고개에 들어섰다(바람 너머 `gather` 끝, B-3, 0436).
    Pass,
}

/// 사건 한 줄. 앞 사건·주인 표시는 지금은 시험과 `current`·`solved`만 본다 — 실마리 화면(수첩·포포의 한마디, M4)이 쓴다.
#[cfg_attr(not(test), allow(dead_code))]
pub struct Venture {
    pub id: &'static str,
    /// 사건이 일어나는 자리(`atlas::SITES` 번호).
    pub site: usize,
    /// 이 사건 앞에 끝나야 하는 사건(같은 자리 안의 차례). 지금 할 사건(`current`)을 고를 때만 본다.
    pub after: Option<&'static str>,
    /// 끝내는 일. None이면 아직 게임 안에서 끝낼 길이 없다(읽기·장면 — 만들 때 더한다).
    pub ends: Option<Fact>,
    /// 주인과의 사건인가 — 이것이 끝난 지역은 "풀렸다"(0331: 약한 적이 피해 간다).
    pub keeper: bool,
    /// 끝나면 지도에서 올라가는 자리와 그 앎(이미 더 알면 그대로).
    pub reveals: &'static [(usize, Know)],
    /// 끝나면 열리는 길(`atlas::PATHS`의 키).
    pub opens: &'static [&'static str],
}

pub const VENTURES: [Venture; 28] = [
    // 0. 프롤로그와 초록 가장자리
    Venture {
        id: "seed",
        site: HEAD,
        after: None,
        ends: None,
        keeper: false,
        reveals: &[(VERGE, Know::Seen)],
        opens: &["head-verge"],
    },
    Venture {
        id: "runner",
        site: VERGE,
        after: Some("seed"),
        // 굴 터에서 가방과 쪽지를 줍는다 — 언덕으로 가는 길이 그어진다. 언덕이 "봄"이 되는 것은 마루(전망 자리)에서.
        ends: Some(Fact::NestCleared),
        keeper: false,
        reveals: &[(VERGE, Know::Known)],
        opens: &["verge-hill"],
    },
    // 1. 햇볕 언덕
    // 라미와 처음 말하면 시작, 들판의 모모를 만나면 끝 — 둘 다 장면이라 월드의 일이 아니다(`lore::record_meet`, 0342).
    Venture {
        id: "tracks",
        site: HILL,
        after: Some("runner"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    Venture {
        id: "herd",
        site: HILL,
        after: Some("tracks"),
        ends: Some(Fact::GuardEnded),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    Venture {
        id: "stork",
        site: HILL,
        after: Some("herd"),
        ends: Some(Fact::KeeperCalm),
        keeper: true,
        reveals: &[],
        opens: &[],
    },
    Venture {
        id: "mark",
        site: HILL,
        after: Some("stork"),
        ends: None,
        keeper: false,
        reveals: &[(WATER, Know::Seen)],
        opens: &["hill-water"],
    },
    // 2. 물가 숲(M5, `regions.md` "물가 숲"): 마른 개울의 물소리 — 나루지기 미루와 말하면 시작, 읽을 것 셋을 다 읽으면 끝
    // (앱이 `read_done`에서 끝낸다 — 월드가 알리는 일이 아니다).
    Venture {
        id: "dry",
        site: WATER,
        after: Some("mark"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 걸린 가지(W-3, M5-2): 개울을 거슬러 둑 밑 — 걸린 가지 더미를 읽으면 시작(다루가 나오고 물벽), 나루에 떠밀려 닿으면 끝.
    Venture {
        id: "jam",
        site: WATER,
        after: Some("dry"),
        ends: Some(Fact::Washed),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 나루 지키기(W-4, 0364): 나루의 모닥불에서 쉬면 밤이 되며 시작(앱 `use_camp`) — 토막 셋(`part`): ① 선착의 짐 지키기
    // ② 떠내려가는 배 ③ 섬의 솟는 구멍. 셋째를 다 막으면 날이 샌다.
    Venture {
        id: "ferry",
        site: WATER,
        after: Some("jam"),
        ends: Some(Fact::Dawn),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 콩이가 온다(W-5) — 나루에서 콩이를 만나면 시작, 배로 동쪽 기슭 → 둑 허리의 물목 셋(수위, 0370) → 마지막 턱은 콩이가
    // 디딤돌(W-5b). 둑 위에 서면 끝(0371).
    Venture {
        id: "weir",
        site: WATER,
        after: Some("ferry"),
        ends: Some(Fact::Climbed),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 주인 다루(W-6, 0373): 둑 위에서 마당(물 위로 불룩한 둑마루)에 들어서면 시작 — 다루가 꼬리를 내리면(주저앉으면) 끝.
    Venture {
        id: "beaver",
        site: WATER,
        after: Some("weir"),
        ends: Some(Fact::KeeperCalm),
        keeper: true,
        reveals: &[],
        opens: &[],
    },
    // 못 바닥의 기둥(W-8, 0374): 물문이 나 빠진 서쪽 못가의 돌기둥을 읽으면 시작하고 그 자리에서 끝난다(`mark`처럼) —
    // 위를 가리키는 금 → 못 너머의 큰 나무들(수관 마을이 보인다), 뱃길이 열린다.
    Venture {
        id: "pillar",
        site: WATER,
        after: Some("beaver"),
        ends: None,
        keeper: false,
        reveals: &[(CANOPY, Know::Seen)],
        opens: &["water-canopy"],
    },
    // 3. 수관 마을(M6, 0384): 밑동에 닿으면 바구니지기 하미가 내려온다(C-1) → 줄기 속 옛길로 걸어 올라 가지 층에 선다.
    Venture {
        id: "fall",
        site: CANOPY,
        after: Some("pillar"),
        ends: Some(Fact::Boughs),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 다투는 마을(C-2, 0406): 가지 층 광장에 닿으면 세 쪽(고치자 · 끊자 · 새 길)의 말을 듣는다 → 수수가 줄기를 파고 온다 →
    // 쇠고리가 없다 → 다들 꼭대기를 올려다본다(장면의 끝이 `Cue::NestGlint` → `Fact::NestSeen`).
    Venture {
        id: "quarrel",
        site: CANOPY,
        after: Some("fall"),
        ends: Some(Fact::NestSeen),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 연결 자리 셋(C-3): 서쪽 다리 밑의 도토에게 말을 걸면 시작 — 끝 가지 셋을 차례로, 자리마다 수수가 줄을 묶는 동안 지키기.
    // 토막(`c2.ev.knots.part`)이 셋이 되면 앱이 끝낸다(`lore::record_knot`) — 월드가 내는 일은 지키기의 끝뿐이라 `ends`는 없다.
    Venture {
        id: "knots",
        site: CANOPY,
        after: Some("quarrel"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 까치 내외(C-4·C-5, 0410): 셋을 다 묶은 뒤 가지 층의 줄사다리로 꼭대기에 올라 둥지 곁에 서면 시작 — 둘 다 물러나면
    // (주저앉으면) 끝, 포포의 흥정(C-5). 쇠고리는 흥정으로 돌려받는다 — 새 승강대(`lift`)가 쓴다.
    Venture {
        id: "magpie",
        site: CANOPY,
        after: Some("knots"),
        ends: Some(Fact::KeeperCalm),
        keeper: true,
        reveals: &[],
        opens: &[],
    },
    // 새 승강대(C-6·C-7, 0411): 까치 내외가 풀린 뒤 옛 승강대 틀 앞의 수수에게 말을 걸면 시작 — 수수가 새로 짠 바구니의 첫
    // 오름(T4, 토막 `c2.ev.lift.part` 1 = 지켜 냈다) → 꼭대기에 닿으면 끝(`Fact::Summit`). 숲 한가운데의 둥근 터가 보인다.
    Venture {
        id: "lift",
        site: CANOPY,
        after: Some("magpie"),
        ends: Some(Fact::Summit),
        keeper: false,
        reveals: &[(GARDEN, Know::Seen)],
        opens: &["canopy-garden"],
    },
    // 4. 잊힌 정원(M7, 0417): 돌담 어귀에 처음 서면 G-1 — 세 곳의 풀 무더기에서 씨앗을 줍고 꼬리표 자리에 맞게 심으면 돌담
    // 틈에 덩굴 길이 자란다(다 서면 `Fact::Sown`).
    Venture {
        id: "trail",
        site: GARDEN,
        after: Some("lift"),
        ends: Some(Fact::Sown),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 담 안의 뜰 셋(0418): 씨앗 굴 · 도랑 · 볕 드는 뜰을 아무 차례로 — 몫은 기록 비트(`lore::record_yard`가 셋 다면 끝낸다).
    Venture {
        id: "yards",
        site: GARDEN,
        after: Some("trail"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 어치 토리(G-3·G-4, 0423): 뜰 셋 뒤 참나무 밑의 싸움터에 들어서면 시작 — 어치가 물러나 참나무 가지에 앉으면 끝.
    Venture {
        id: "jay",
        site: GARDEN,
        after: Some("yards"),
        ends: Some(Fact::KeeperCalm),
        keeper: true,
        reveals: &[],
        opens: &[],
    },
    // 건네받은 자리(G-5, 0424): 토리가 물러나면 시작 — 참나무 밑의 라미·도토에게 말을 걸면 장면 뒤 끝(앱이 끝낸다).
    // 씨앗이 가던 길이 모이는 고개 = 바람 너머의 소문.
    Venture {
        id: "handover",
        site: GARDEN,
        after: Some("jay"),
        ends: None,
        keeper: false,
        reveals: &[(BEYOND, Know::Rumor)],
        opens: &[],
    },
    // 방울과 돌(G-6, 0425): 건네받은 자리 뒤 참나무 뿌리 곁의 방울과 긁힌 돌을 읽으면 시작하고 그 자리에서 끝난다(`pillar`처럼) —
    // "길은 사라진 게 아니다. 아직 닿지 못했을 뿐이다." 돌담 너머 씨앗길이 모이는 고개가 보이고 정원–바람 너머 길이 열린다.
    Venture {
        id: "stone",
        site: GARDEN,
        after: Some("handover"),
        ends: None,
        keeper: false,
        reveals: &[(BEYOND, Know::Seen)],
        opens: &["garden-beyond"],
    },
    // 5. 바람 너머(M8, 0432): 씨앗길의 끝 — 오르막의 첫 줄 앞에 서면 B-1(포포가 줄을 만진다, 고개 밑의 모모). 첫 줄을 건너면 끝.
    Venture {
        id: "offmap",
        site: BEYOND,
        after: Some("stone"),
        ends: Some(Fact::Crossed),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 줄에 걸린 것들(B-2): 오르막 가운데 줄에 걸린 여행자 셋 곁에 서면 시작 — 푸는 동안 지키기(버팀 4, 새끼 거미 떼).
    // 지켜 냈든 털렸든 셋은 풀린다(S4 "다시 하기 없음").
    Venture {
        id: "caught",
        site: BEYOND,
        after: Some("offmap"),
        ends: Some(Fact::GuardEnded),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 사람들이 온다(B-3, 0436): 고개 밑 야영 자리에서 쉬면 시작(`lore::record_gather`) — 저마다 말뚝 하나씩 맡고, 바람 고개에
    // 들어서면 끝.
    Venture {
        id: "gather",
        site: BEYOND,
        after: Some("caught"),
        ends: Some(Fact::Pass),
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 바람길의 파수자(B-4~B-6, 0437): 모인 뒤 바람 고개 가운데 섬의 조청 할배 곁에 서면 시작 — 끊으려는 줄을 받아 말뚝 셋에
    // 걸면 끝(할배는 쓰러지지 않는다 — `Fact::KeeperCalm`).
    Venture {
        id: "warden",
        site: BEYOND,
        after: Some("gather"),
        ends: Some(Fact::KeeperCalm),
        keeper: true,
        reveals: &[],
        opens: &[],
    },
    // 줄다리(B-7·B-8, 0440): 할배가 풀리면 시작 — 다리 한끝에 앉은 할배에게 다가가면 B-7(토막 1), 다리를 건너 맞은편 끝에
    // 서면 B-8로 끝(앱이 끝낸다 — 끝나는 일이 따로 없다). 마을로 돌아가는 맺음은 E-1.
    Venture {
        id: "bridge",
        site: BEYOND,
        after: Some("warden"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
    // 6. 맺음(E-1·E-2, 0441): 줄다리를 건너면(`bridge` 끝) 앱이 시작 — 길머리에서 보리·라미에게 말을 걸면 E-1 길머리
    // (기록 `lore::BEYOND_HOME_KEY`), 마을에 들면 E-1 모닥불(토막 1), 그 뒤 E-2 꽃씨로 끝(앱이 끝낸다).
    Venture {
        id: "home",
        site: HEAD,
        after: Some("bridge"),
        ends: None,
        keeper: false,
        reveals: &[],
        opens: &[],
    },
];

/// 토막이 여럿인 사건(나루 지키기 0364)에서 몇째 토막까지 넘겼나의 기록 키(`c2.ev.<사건>.part`) — 쓰러지거나 나갔다 와도
/// 넘긴 토막은 다시 하지 않는다.
pub fn part_key(id: &str) -> String {
    format!("{}.part", atlas::ev_key(id))
}

/// 넘긴 토막 수.
pub fn part(p: &Profile, id: &str) -> u8 {
    p.count(&part_key(id)).min(u8::MAX as u32) as u8
}

/// 토막 하나를 넘겼다(`n`째까지). 바뀌었으면 true.
pub fn pass_part(p: &mut Profile, id: &str, n: u8) -> bool {
    p.raise(&part_key(id), n as u32)
}

/// 사건의 단계(S9 `c2.ev.<사건>` 0·1·2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    NotYet = 0,
    Doing = 1,
    Done = 2,
}

pub fn get(id: &str) -> Option<&'static Venture> {
    VENTURES.iter().find(|v| v.id == id)
}

pub fn stage(p: &Profile, id: &str) -> Stage {
    match p.count(&atlas::ev_key(id)) {
        0 => Stage::NotYet,
        1 => Stage::Doing,
        _ => Stage::Done,
    }
}

pub fn done(p: &Profile, id: &str) -> bool {
    stage(p, id) == Stage::Done
}

/// 지금 할 사건: 끝나지 않았고 앞 사건이 끝난 첫 줄(표 차례).
#[cfg_attr(not(test), allow(dead_code))]
pub fn current(p: &Profile) -> Option<&'static Venture> {
    VENTURES
        .iter()
        .find(|v| !done(p, v.id) && v.after.is_none_or(|a| done(p, a)))
}

/// 자리 하나가 풀렸나: 그 자리의 주인 사건이 끝났다(0331 "주인을 이긴 지역").
#[cfg_attr(not(test), allow(dead_code))]
pub fn solved(p: &Profile, site: usize) -> bool {
    VENTURES
        .iter()
        .any(|v| v.site == site && v.keeper && done(p, v.id))
}

/// 끝난 사건이 남긴 일을 지역(`wild::REGIONS` 번호)마다 — 월드에 한 번 넣는다(`Adventure::facts`).
/// 한 자리의 지도가 여럿이면(개발 지도) 그 자리의 지도마다.
pub fn facts(p: &Profile) -> Vec<(usize, Fact)> {
    let mut out = Vec::new();
    for r in 0..crate::wild::REGIONS.len() {
        let Some(site) = atlas::site_of_region(r) else {
            continue;
        };
        for v in VENTURES.iter().filter(|v| v.site == site && done(p, v.id)) {
            if let Some(f) = v.ends {
                out.push((r, f));
            }
        }
    }
    out
}

/// 사건을 시작한다: 단계 0이면 1(하는 중). 바뀌었으면 true.
pub fn start(p: &mut Profile, v: &Venture) -> bool {
    if stage(p, v.id) != Stage::NotYet {
        return false;
    }
    p.set_count(&atlas::ev_key(v.id), Stage::Doing as u32);
    true
}

/// 사건을 끝낸다: 단계 2 + 드러나는 것(자리 앎·길). 자리의 사건이 다 끝나면 그 자리는 "다 봄"(고르는 발견은 아직 없다).
/// 이미 끝났으면 false.
pub fn finish(p: &mut Profile, v: &Venture) -> bool {
    if done(p, v.id) {
        return false;
    }
    p.set_count(&atlas::ev_key(v.id), Stage::Done as u32);
    for &(site, know) in v.reveals {
        if let Some(id) = atlas::SITES[site].id {
            p.raise(&atlas::place_key(id), know as u32);
        }
    }
    for k in v.opens {
        p.set(&atlas::path_key(k));
    }
    if let Some(id) = atlas::SITES[v.site].id {
        if VENTURES
            .iter()
            .filter(|w| w.site == v.site)
            .all(|w| done(p, w.id))
        {
            p.raise(&atlas::place_key(id), Know::Done as u32);
        }
    }
    true
}

/// 월드가 알린 일: 그 자리에서 그 일로 끝나는 사건을 끝낸다. 끝낸 사건(없으면 None).
/// 앞 사건이 안 끝났어도 끝낸다 — 차례는 지도(길목·잠긴 길)가 지키고, 표는 일어난 일을 잃지 않는다.
pub fn finish_on(p: &mut Profile, site: usize, fact: Fact) -> Option<&'static Venture> {
    let v = VENTURES
        .iter()
        .find(|v| v.site == site && v.ends == Some(fact) && !done(p, v.id))?;
    finish(p, v).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_chains_point_back() {
        for (i, v) in VENTURES.iter().enumerate() {
            assert!(VENTURES[..i].iter().all(|w| w.id != v.id), "{} 두 번", v.id);
            if let Some(a) = v.after {
                let j = VENTURES.iter().position(|w| w.id == a).expect(a);
                assert!(j < i, "{}의 앞 사건 {}는 표에서 앞에", v.id, a);
            }
            for k in v.opens {
                assert!(
                    atlas::PATHS.iter().any(|p| p.key == Some(*k)),
                    "{} 길 {}",
                    v.id,
                    k
                );
            }
        }
    }

    #[test]
    fn the_hill_runs_in_order_and_the_stork_solves_it() {
        let mut p = Profile::default();
        assert_eq!(current(&p).map(|v| v.id), Some("seed"));
        for id in ["seed", "runner", "tracks"] {
            assert!(finish(&mut p, get(id).unwrap()));
        }
        assert!(p.flag(&atlas::path_key("verge-hill")));
        assert_eq!(
            p.count(&atlas::place_key("verge")),
            Know::Done as u32,
            "가장자리의 사건은 하나뿐"
        );
        assert_eq!(
            p.count(&atlas::place_key("hill")),
            0,
            "언덕은 마루에서 본다"
        );
        assert_eq!(current(&p).map(|v| v.id), Some("herd"));
        assert_eq!(
            finish_on(&mut p, HILL, Fact::GuardEnded).map(|v| v.id),
            Some("herd")
        );
        assert!(finish_on(&mut p, HILL, Fact::GuardEnded).is_none(), "한 번");
        assert!(!solved(&p, HILL));
        let hill = crate::wild::HILL_FULL;
        assert_eq!(
            facts(&p),
            vec![
                (hill, Fact::GuardEnded),
                (crate::wild::VERGE, Fact::NestCleared)
            ]
        );
        assert_eq!(
            finish_on(&mut p, HILL, Fact::KeeperCalm).map(|v| v.id),
            Some("stork")
        );
        assert!(solved(&p, HILL));
        assert!(facts(&p).contains(&(hill, Fact::KeeperCalm)));
        assert!(
            p.count(&atlas::place_key("hill")) < Know::Done as u32,
            "표지가 남았다"
        );
        assert!(finish(&mut p, get("mark").unwrap()));
        assert_eq!(p.count(&atlas::place_key("hill")), Know::Done as u32);
        assert_eq!(p.count(&atlas::place_key("water")), Know::Seen as u32);
        assert!(p.flag(&atlas::path_key("hill-water")));
        assert_eq!(current(&p).map(|v| v.id), Some("dry"), "다음은 물가 숲");
        assert!(finish(&mut p, get("dry").unwrap()));
        assert!(
            p.count(&atlas::place_key("water")) < Know::Done as u32,
            "물가 숲은 마른 개울 하나로 다 보지 않는다"
        );
        assert_eq!(current(&p).map(|v| v.id), Some("jam"));
    }

    #[test]
    fn a_fact_elsewhere_finishes_nothing() {
        let mut p = Profile::default();
        assert!(finish_on(&mut p, VERGE, Fact::KeeperCalm).is_none());
        assert!(finish_on(&mut p, WATER, Fact::GuardEnded).is_none());
    }
}
