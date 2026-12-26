//! 2장 걷는 지도(T1)와 자라는 지도(P5) — `docs/chapter-2/systems.md` S2·S11 T1, 결정 0332.
//!
//! 포포가 그린 지도 한 장(0343 — 등짐 속 손 지도)(960×360px, 화면 여섯 장) 위를 걷는다. **그려진 데만** 걷는다: 열린 길의 띠와 그 끝 자리의 둘레.
//! 지도의 모습은 기록의 함수(`Lore::of`) — 월드에 사본을 두지 않는다(0307 R41의 방식). 자리를 알게 되는 단계
//! (`Know`: 모름·소문·봄·감·다 봄)는 `c2.place.<자리>`, 길은 `c2.path.<a>-<b>`(S9).
//!
//! 여기에는 표와 순수한 규칙(걸을 수 있나·걷기·포포·떠내려가는 가지)만 둔다. 장면은 `app/atlas.rs`, 그림은 `render/atlas.rs`.

use std::collections::VecDeque;

use macroquad::prelude::*;

use crate::i18n::Tr;
use crate::profile::Profile;
use crate::tuning as t;
use crate::wild::{Spot, Way, HILL_FULL, TRAILHEAD};

/// 다 자란 지도의 크기(px).
pub const W: f32 = 960.0;
pub const H: f32 = 360.0;

/// 자리를 아는 정도(S2 "상태가 바뀌는 때"). 기록의 수 0~4 그대로.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Know {
    /// 빈 종이 — 아무것도 없다.
    #[default]
    Blank,
    /// 누가 말했다: 종이 가장자리에 쪽지와 물음표, 자리는 정해지지 않는다.
    Rumor,
    /// 전망 자리에서 봤다: 흐린 윤곽.
    Seen,
    /// 가 봤다: 이름과 그림.
    Known,
    /// 큰 사건을 풀고 고르는 발견을 다 찾았다: 색이 들고 작은 표시 하나(진행을 막지 않는다).
    Done,
}

impl Know {
    pub fn from_count(n: u32) -> Know {
        match n {
            0 => Know::Blank,
            1 => Know::Rumor,
            2 => Know::Seen,
            3 => Know::Known,
            _ => Know::Done,
        }
    }
}

/// 자리 그림의 생김새(지금은 코드 그림 — 지도 그림 원본이 오면 칸 번호로 바꾼다).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Village,
    Head,
    Verge,
    Hill,
    Water,
    Canopy,
    Garden,
    Beyond,
}

/// 지도 위의 자리 하나.
pub struct Site {
    /// 기록 키의 자리 이름(`c2.place.<id>`). `None`이면 처음부터 그려져 있다(마을·길머리).
    pub id: Option<&'static str>,
    pub at: Vec2,
    pub look: Look,
    pub name: Tr,
    /// 들어가면 닿는 곳. 아직 지도(지역)를 만들지 않은 자리는 `None` — 걸어 닿아도 이름만 뜬다.
    pub enter: Option<Way>,
}

/// 길의 종류(S2 표): 그림의 선이 다르다. 걷기 빠르기는 아직 같다(T5 나룻배·T4 바구니를 만들 때 따로).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathKind {
    Walk,
    Boat,
    Basket,
    Rope,
}

/// 두 자리를 잇는 길. 꺾임 점을 따라 그은 띠가 걸을 땅이다.
pub struct Path {
    /// `c2.path.<key>` 깃발이면 열린다. `None`이면 늘 열려 있다(마을–길머리).
    pub key: Option<&'static str>,
    pub a: usize,
    pub b: usize,
    pub kind: PathKind,
    pub bends: &'static [Vec2],
}

pub const VILLAGE: usize = 0;
pub const HEAD: usize = 1;
pub const VERGE: usize = 2;
pub const HILL: usize = 3;
pub const WATER: usize = 4;
pub const CANOPY: usize = 5;
pub const GARDEN: usize = 6;
pub const BEYOND: usize = 7;

/// 자리 표(서쪽 마을에서 동쪽 바람 너머로, `regions.md`의 차례). 좌표는 다 자란 지도 위 px.
pub const SITES: [Site; 8] = [
    Site {
        id: None,
        at: vec2(40.0, 262.0),
        look: Look::Village,
        name: |s| s.site_village,
        enter: Some(Way {
            mark: ' ',
            to: Spot::Village,
            arrive: None,
        }),
    },
    Site {
        id: None,
        at: vec2(112.0, 248.0),
        look: Look::Head,
        name: |s| s.site_head,
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(TRAILHEAD),
            arrive: Some('2'),
        }),
    },
    Site {
        id: Some("verge"),
        at: vec2(270.0, 222.0),
        look: Look::Verge,
        name: |s| s.site_verge,
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(crate::wild::VERGE),
            arrive: Some('1'),
        }),
    },
    Site {
        id: Some("hill"),
        at: vec2(410.0, 140.0),
        look: Look::Hill,
        name: |s| s.site_hill,
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(HILL_FULL),
            arrive: Some('1'),
        }),
    },
    Site {
        id: Some("water"),
        at: vec2(560.0, 266.0),
        look: Look::Water,
        name: |s| s.site_water,
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(crate::wild::WATERWOOD),
            arrive: Some('1'),
        }),
    },
    Site {
        id: Some("canopy"),
        at: vec2(700.0, 110.0),
        look: Look::Canopy,
        name: |s| s.site_canopy,
        // 못을 건너 닿는 큰 나무의 밑동(0384) — 지도를 닫으면 선착 곁 `1`.
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(crate::wild::CANOPY_ROOT),
            arrive: Some('1'),
        }),
    },
    Site {
        id: Some("garden"),
        at: vec2(836.0, 236.0),
        look: Look::Garden,
        name: |s| s.site_garden,
        // 숲 속 길의 끝(0415) — 지도를 닫으면 `1`.
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(crate::wild::GARDEN),
            arrive: Some('1'),
        }),
    },
    Site {
        id: Some("beyond"),
        at: vec2(916.0, 70.0),
        look: Look::Beyond,
        name: |s| s.site_beyond,
        // 씨앗길의 끝(0431) — 오르막의 서쪽 어귀, 지도를 닫으면 `1`.
        enter: Some(Way {
            mark: ' ',
            to: Spot::Region(crate::wild::CLIMB),
            arrive: Some('1'),
        }),
    },
];

/// 길 표(S9의 키). 숨은 길 셋은 따로 열리는 깃발이다.
pub const PATHS: [Path; 10] = [
    Path {
        key: None,
        a: VILLAGE,
        b: HEAD,
        kind: PathKind::Walk,
        bends: &[],
    },
    Path {
        key: Some("head-verge"),
        a: HEAD,
        b: VERGE,
        kind: PathKind::Walk,
        bends: &[vec2(180.0, 260.0)],
    },
    Path {
        key: Some("verge-hill"),
        a: VERGE,
        b: HILL,
        kind: PathKind::Walk,
        bends: &[vec2(330.0, 204.0), vec2(370.0, 162.0)],
    },
    Path {
        key: Some("hill-water"),
        a: HILL,
        b: WATER,
        kind: PathKind::Walk,
        bends: &[vec2(448.0, 190.0), vec2(502.0, 240.0)],
    },
    Path {
        key: Some("water-canopy"),
        a: WATER,
        b: CANOPY,
        kind: PathKind::Boat,
        bends: &[vec2(626.0, 228.0), vec2(660.0, 152.0)],
    },
    Path {
        key: Some("canopy-garden"),
        a: CANOPY,
        b: GARDEN,
        kind: PathKind::Basket,
        bends: &[vec2(758.0, 160.0), vec2(800.0, 214.0)],
    },
    Path {
        key: Some("garden-beyond"),
        a: GARDEN,
        b: BEYOND,
        kind: PathKind::Walk,
        bends: &[vec2(884.0, 170.0)],
    },
    Path {
        key: Some("hill-water.burrow"),
        a: HILL,
        b: WATER,
        kind: PathKind::Walk,
        bends: &[vec2(392.0, 214.0), vec2(470.0, 286.0)],
    },
    Path {
        key: Some("canopy-hill.branch"),
        a: CANOPY,
        b: HILL,
        kind: PathKind::Rope,
        bends: &[vec2(560.0, 96.0)],
    },
    Path {
        key: Some("garden-water.drain"),
        a: GARDEN,
        b: WATER,
        kind: PathKind::Walk,
        bends: &[vec2(700.0, 300.0)],
    },
];

/// 언덕에서 물가로 흐르는 개울(지도 위의 볼 것 — 황새가 푼 가지가 떠내려간다, S11 T1). 언덕 길의 북동쪽 곁을 따라 흐른다.
pub const STREAM: [Vec2; 5] = [
    vec2(438.0, 144.0),
    vec2(470.0, 180.0),
    vec2(520.0, 222.0),
    vec2(548.0, 240.0),
    vec2(580.0, 250.0),
];

/// 전망 자리(S2 "봄"): 지역 지도의 표시 글자 곁에 서면 그 자리가 지도에 흐리게 보인다.
/// (지역, 표시, 보이는 자리). 다음 지역은 늘 앞 지역의 전망 자리에서 처음 보인다.
pub const VANTAGES: [(usize, char, usize); 2] =
    [(crate::wild::VERGE, '5', HILL), (HILL_FULL, '5', WATER)];

/// 전망 표시에서 이 거리(px) 안에 들어서면 본 것으로.
pub const VANTAGE_R: f32 = 24.0;

/// 지역 지도(`wild::REGIONS` 번호)가 지도 위 어느 자리인가.
/// 지역 지도(`wild::REGIONS` 번호)의 자리: 그 자리로 들어가는 지도, 아니면 그 자리의 다른 지도(`wild::PARTS` — 물가 숲 둑 밑·나루).
pub fn site_of_region(region: usize) -> Option<usize> {
    SITES
        .iter()
        .position(|s| s.enter.is_some_and(|w| w.to == Spot::Region(region)))
        .or_else(|| {
            crate::wild::PARTS
                .iter()
                .find(|(r, _)| *r == region)
                .map(|(_, s)| *s)
        })
}

/// 들판의 지도·이어하기가 공유하는 자리 이름(같은 지역의 여러 지도도 같은 이름).
pub fn region_name(region: usize) -> Option<Tr> {
    site_of_region(region).map(|i| SITES[i].name)
}

/// 쉰 적 있는 야영 자리(S9 `c2.camp.<자리>.<몇째>`, 몇째는 1부터).
pub fn camp_key(id: &str, n: usize) -> String {
    format!("c2.camp.{id}.{}", n + 1)
}

pub fn place_key(id: &str) -> String {
    format!("c2.place.{id}")
}

pub fn path_key(key: &str) -> String {
    format!("c2.path.{key}")
}

pub fn ev_key(id: &str) -> String {
    format!("c2.ev.{id}")
}

impl Path {
    /// 끝점까지 넣은 꺾은선.
    pub fn points(&self) -> Vec<Vec2> {
        let mut v = vec![SITES[self.a].at];
        v.extend_from_slice(self.bends);
        v.push(SITES[self.b].at);
        v
    }
}

/// 선분 `a`–`b` 위에서 `p`에 가장 가까운 점.
fn closest_on(a: Vec2, b: Vec2, p: Vec2) -> Vec2 {
    let ab = b - a;
    let len2 = ab.length_squared();
    if len2 <= f32::EPSILON {
        return a;
    }
    a + ab * ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
}

/// 꺾은선 위 거리 `d`의 점(끝을 넘으면 끝).
pub fn along(points: &[Vec2], mut d: f32) -> Vec2 {
    for w in points.windows(2) {
        let len = w[0].distance(w[1]);
        if d <= len {
            return w[0] + (w[1] - w[0]) * (d / len.max(f32::EPSILON));
        }
        d -= len;
    }
    points.last().copied().unwrap_or(Vec2::ZERO)
}

pub fn polyline_len(points: &[Vec2]) -> f32 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// 기록에서 읽은 지도의 모습. 지도를 여는 동안 들고 있고, 기록이 바뀌면 다시 읽는다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lore {
    pub know: [Know; SITES.len()],
    pub open: [bool; PATHS.len()],
    /// 황새 사건을 풀었다: 풀려 나온 가지가 개울을 따라 떠내려간다(사건의 뒤탈, S11 T1).
    pub drift: bool,
    /// 건네받은 자리(G-5 `handover`, 0424)를 봤다: 어치가 부른 씨앗길이 그어져 있다(`SEED_ROADS` → 고개 `SEED_PASS`).
    pub seeds: bool,
    /// 짐을 돌려받은 여행자가 말한 곳(0470, 여행자 차례 비트): 지도 오른쪽 가장자리에 소문 쪽지 한 장씩(`traveler_note`).
    pub packs: u8,
    /// 등불을 나눠 준 사람들(0472, `road_lamps::ALL` 비트): 그 사람이 사는 자리 곁에 불빛 하나.
    pub lamps: u8,
}

impl Lore {
    pub fn of(p: &Profile) -> Lore {
        Lore {
            know: std::array::from_fn(|i| match SITES[i].id {
                None => Know::Known,
                Some(id) => Know::from_count(p.count(&place_key(id))),
            }),
            open: std::array::from_fn(|i| match PATHS[i].key {
                None => true,
                Some(k) => p.flag(&path_key(k)),
            }),
            drift: crate::ventures::done(p, "stork"),
            packs: crate::errands::packs_bits(p),
            lamps: crate::road_lamps::lit_bits(p),
            seeds: crate::ventures::done(p, "handover"),
        }
    }

    /// 자리에 걸어 닿을 수 있나: 열린 길의 끝이다.
    pub fn reachable(&self, site: usize) -> bool {
        PATHS
            .iter()
            .zip(self.open)
            .any(|(p, open)| open && (p.a == site || p.b == site))
    }

    /// 걸을 땅의 조각들: (선분 시작, 끝, 반폭). 자리 둘레는 길이 0인 선분.
    fn shapes(&self) -> impl Iterator<Item = (Vec2, Vec2, f32)> + '_ {
        let bands = PATHS
            .iter()
            .zip(self.open)
            .filter(|(_, open)| *open)
            .flat_map(|(p, _)| {
                p.points()
                    .windows(2)
                    .map(|w| (w[0], w[1], t::ATLAS_BAND))
                    .collect::<Vec<_>>()
            });
        let discs = (0..SITES.len())
            .filter(|&i| self.reachable(i))
            .map(|i| (SITES[i].at, SITES[i].at, t::ATLAS_SITE_R));
        bands.chain(discs)
    }

    /// 그려진 땅 위인가(빈 종이는 벽, S11 T1). 걷기는 `pull_in`으로 하고, 이것은 시험이 본다.
    #[cfg(test)]
    pub fn walkable(&self, p: Vec2) -> bool {
        self.shapes()
            .any(|(a, b, r)| closest_on(a, b, p).distance(p) <= r)
    }

    /// `p`에서 가장 가까운 걸을 수 있는 점 — 띠 밖으로 밀면 띠를 따라 미끄러진다.
    pub fn pull_in(&self, p: Vec2) -> Option<Vec2> {
        let mut best: Option<(f32, Vec2)> = None;
        for (a, b, r) in self.shapes() {
            let c = closest_on(a, b, p);
            let d = c.distance(p);
            let q = if d <= r {
                return Some(p);
            } else {
                c + (p - c) * ((r - 0.01) / d)
            };
            let dq = q.distance(p);
            if best.is_none_or(|(bd, _)| dq < bd) {
                best = Some((dq, q));
            }
        }
        best.map(|(_, q)| q)
    }

    /// `from`에서 자리 `to`까지 열린 길을 따라 걷는 꺾은 점들(터치로 자리를 짚었을 때, 0343). `from`이 걸을 땅이 아니면
    /// 가장 가까운 열린 길 위에서 시작한다. 닿을 수 없으면 `None`.
    pub fn route(&self, from: Vec2, to: usize) -> Option<Vec<Vec2>> {
        if !self.reachable(to) {
            return None;
        }
        // 시작: 자리 둘레 안이면 그 자리, 아니면 가장 가까운 열린 길 위의 점에서 그 길의 두 끝으로.
        let n = SITES.len();
        let mut dist = vec![f32::INFINITY; n];
        let mut prev: Vec<Option<(usize, Vec<Vec2>)>> = vec![None; n];
        let mut lead: Vec<Vec<Vec2>> = vec![Vec::new(); n];
        if let Some(i) = (0..n)
            .filter(|&i| self.reachable(i))
            .find(|&i| SITES[i].at.distance(from) <= t::ATLAS_SITE_R)
        {
            dist[i] = 0.0;
        } else {
            let (k, at, _) = PATHS
                .iter()
                .enumerate()
                .filter(|(k, _)| self.open[*k])
                .map(|(k, p)| {
                    let pts = p.points();
                    let (seg, q) = pts
                        .windows(2)
                        .enumerate()
                        .map(|(j, w)| (j, closest_on(w[0], w[1], from)))
                        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)))
                        .unwrap();
                    (k, (seg, q), q.distance(from))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2))?;
            let pts = PATHS[k].points();
            let (seg, q) = at;
            // 앞 끝(a)으로: q → pts[seg] → … → pts[0]
            let mut to_a = vec![q];
            to_a.extend(pts[..=seg].iter().rev().copied());
            let mut to_b = vec![q];
            to_b.extend(pts[seg + 1..].iter().copied());
            for (site, way) in [(PATHS[k].a, to_a), (PATHS[k].b, to_b)] {
                let len = from.distance(way[0]) + polyline_len(&way);
                if len < dist[site] {
                    dist[site] = len;
                    lead[site] = way;
                }
            }
        }
        // 다익스트라(자리 여덟 — 그냥 고른다).
        let mut done = vec![false; n];
        while let Some(u) = (0..n)
            .filter(|&i| !done[i] && dist[i].is_finite())
            .min_by(|&a, &b| dist[a].total_cmp(&dist[b]))
        {
            done[u] = true;
            if u == to {
                break;
            }
            for (k, p) in PATHS.iter().enumerate() {
                if !self.open[k] || (p.a != u && p.b != u) {
                    continue;
                }
                let mut pts = p.points();
                let v = if p.a == u {
                    p.b
                } else {
                    pts.reverse();
                    p.a
                };
                let d = dist[u] + polyline_len(&pts);
                if d < dist[v] {
                    dist[v] = d;
                    prev[v] = Some((u, pts));
                }
            }
        }
        if !dist[to].is_finite() {
            return None;
        }
        // 거꾸로 모아 잇는다.
        let mut legs: Vec<Vec<Vec2>> = Vec::new();
        let mut at = to;
        while let Some((u, pts)) = prev[at].clone() {
            legs.push(pts);
            at = u;
        }
        let mut out = lead[at].clone();
        for leg in legs.into_iter().rev() {
            out.extend(leg.into_iter().skip(1));
        }
        if out.is_empty() {
            out.push(SITES[to].at);
        }
        Some(out)
    }

    /// 이 자리를 지도에 그리나(소문은 자리 대신 가장자리의 쪽지).
    pub fn drawn(&self, site: usize) -> bool {
        self.know[site] >= Know::Seen
    }
}

/// 소문 쪽지가 붙는 종이 가장자리 자리: 그 자리의 쪽(위·아래 가장자리), 자리 자체는 아직 모른다.
pub fn rumor_note(site: usize) -> Vec2 {
    let at = SITES[site].at;
    let y = if at.y < H / 2.0 { 18.0 } else { H - 18.0 };
    vec2(at.x, y)
}

/// 여행자 `i`가 가려던 곳의 소문 쪽지(0470): 바람 너머 아래 종이 오른쪽 가장자리에 세로로 — 자리 없는 소문이라 길도 자리도 열지
/// 않는다. 위 가장자리는 바람 너머에 서면 "닫기" 안내에 가린다.
pub fn traveler_note(i: usize) -> Vec2 {
    vec2(W - 20.0, 112.0 + i as f32 * 16.0)
}

/// 떠내려가는 가지가 `time`초에 개울 어디에 있나(흘러가는 동안만 `Some`).
pub fn drift_at(time: f32) -> Option<Vec2> {
    let len = polyline_len(&STREAM);
    let run = len / t::ATLAS_DRIFT_SPEED;
    let k = time.rem_euclid(run + t::ATLAS_DRIFT_REST);
    (k < run).then(|| along(&STREAM, k * t::ATLAS_DRIFT_SPEED))
}

/// 지도 위를 걷는 둘(작은 Naïl과 포포).
#[derive(Clone, Debug)]
pub struct Walk {
    pub pos: Vec2,
    /// 서두르기(◆4 사장 "빠르게 걷는 조합 버튼 있었으면 좋겠어. 지도에서 걷는 거 좀 느림"): 확인 버튼을 쥐고 걸으면
    /// `ATLAS_HURRY`배. 앱이 틱마다 넣는다. 짚어 가는 길(터치)은 늘 서두른다 — 손가락에는 쥘 버튼이 없다.
    pub hurry: bool,
    pub prev: Vec2,
    pub face_left: bool,
    pub moving: bool,
    pub popo: Vec2,
    pub popo_prev: Vec2,
    pub popo_left: bool,
    trail: VecDeque<Vec2>,
    /// 들어가기를 묻는 자리(닿아 있는 열린 자리).
    pub near: Option<usize>,
    /// 짚은 자리까지 남은 꺾은 점(터치, 0343). 손으로 방향을 넣으면 버린다.
    pub route: VecDeque<Vec2>,
    /// 짚어서 가는 자리.
    pub heading: Option<usize>,
}

/// 지도 카메라 왼쪽 위: 걷는 이(`at`)를 가운데에 두고 둘러본 만큼(`look`) 비킨 자리, 종이 밖으로는 안 나간다.
/// 반올림하지 않는다 — 그림이 화면 px 단위로 미끄러진다(0034와 같은 까닭, 사장 2026-12-09 "움직일때 화면이 떨리는 느낌").
pub fn cam_at(at: Vec2, look: Vec2, view: Vec2) -> Vec2 {
    let hi = (vec2(W, H) - view).max(Vec2::ZERO);
    (at - view / 2.0 + look).clamp(Vec2::ZERO, hi)
}

impl Walk {
    /// 자리 `site`에 선다(지역의 나가는 길로 나오면 그 자리, S11 T1).
    pub fn at(site: usize) -> Walk {
        let pos = SITES[site].at;
        let popo = pos + vec2(-10.0, 3.0);
        Walk {
            pos,
            hurry: false,
            prev: pos,
            face_left: false,
            moving: false,
            popo,
            popo_prev: popo,
            popo_left: false,
            trail: VecDeque::new(),
            near: Some(site),
            route: VecDeque::new(),
            heading: None,
        }
    }

    /// 한 틱(`dt`): `dir` 쪽으로 걷되 그려진 데를 벗어나지 않는다. 포포는 지나온 자리를 밟아 뒤에 선다.
    pub fn step(&mut self, dir: Vec2, dt: f32, lore: &Lore) {
        self.prev = self.pos;
        self.popo_prev = self.popo;
        let mut dir = dir.clamp_length_max(1.0);
        let routed = dir.length_squared() == 0.0 && !self.route.is_empty();
        let speed = t::ATLAS_SPEED
            * if self.hurry || routed {
                t::ATLAS_HURRY
            } else {
                1.0
            };
        if dir.length_squared() > 0.0 {
            self.route.clear();
            self.heading = None;
        } else {
            // 짚은 길: 다음 꺾은 점 쪽으로(가까우면 다음 점).
            let reach = speed * dt;
            while self
                .route
                .front()
                .is_some_and(|q| q.distance(self.pos) <= reach)
            {
                self.route.pop_front();
            }
            if let Some(q) = self.route.front() {
                dir = (*q - self.pos).normalize_or_zero();
            } else {
                self.heading = None;
            }
        }
        let want = self.pos + dir * speed * dt;
        if dir.length_squared() > 0.0 {
            if let Some(q) = lore.pull_in(want) {
                self.pos = q.clamp(vec2(4.0, 4.0), vec2(W - 4.0, H - 4.0));
            }
        }
        if dir.x.abs() > 0.1 {
            self.face_left = dir.x < 0.0;
        }
        self.moving = self.pos.distance(self.prev) > 0.05;
        if self.moving {
            self.trail.push_front(self.pos);
            self.trail.truncate(96);
        }
        // 지나온 자리에서 POPO_GAP만큼 뒤.
        let mut left = t::ATLAS_POPO_GAP;
        let mut target = self.popo;
        let mut last = self.pos;
        for &c in &self.trail {
            let d = last.distance(c);
            if d >= left {
                target = last + (c - last) * (left / d.max(f32::EPSILON));
                break;
            }
            left -= d;
            last = c;
        }
        let step = speed * 1.15 * dt;
        let to = target - self.popo;
        if to.length() > 0.2 && self.pos.distance(self.popo) > t::ATLAS_POPO_GAP * 0.8 {
            self.popo += to.clamp_length_max(step);
            if to.x.abs() > 0.1 {
                self.popo_left = to.x < 0.0;
            }
        }
        self.near = (0..SITES.len())
            .filter(|&i| lore.reachable(i))
            .filter(|&i| SITES[i].at.distance(self.pos) <= t::ATLAS_SITE_R)
            .min_by(|&a, &b| {
                SITES[a]
                    .at
                    .distance(self.pos)
                    .total_cmp(&SITES[b].at.distance(self.pos))
            });
    }

    /// 자리 `site`로 열린 길을 따라 걸어가기 시작한다(터치로 짚었을 때). 갈 수 없으면 `false`.
    pub fn go_to(&mut self, site: usize, lore: &Lore) -> bool {
        let Some(r) = lore.route(self.pos, site) else {
            return false;
        };
        self.route = r.into();
        self.heading = Some(site);
        true
    }
}

/// 씨앗이 가던 길이 모이는 고개(G-5, 0424 — `regions.md` "씨앗길이 한 고개로 모인다"): 바람 너머(`BEYOND`)의 아래, 아직 그려지지
/// 않은 자리. 씨앗길은 걷는 길이 아니다 — 그림만(종이 `render/atlas/paper.rs`).
pub const SEED_PASS: Vec2 = vec2(888.0, 104.0);

/// 씨앗길 넷: 언덕 · 물가 숲 · 수관 마을 · 잊힌 정원에서 고개로(꺾는 점 — 그리는 쪽이 부드럽게 잇는다).
pub const SEED_ROADS: [&[Vec2]; 4] = [
    &[
        vec2(410.0, 140.0),
        vec2(520.0, 100.0),
        vec2(640.0, 74.0),
        vec2(780.0, 72.0),
        SEED_PASS,
    ],
    &[
        vec2(560.0, 266.0),
        vec2(660.0, 214.0),
        vec2(760.0, 168.0),
        vec2(840.0, 128.0),
        SEED_PASS,
    ],
    &[
        vec2(700.0, 110.0),
        vec2(762.0, 94.0),
        vec2(830.0, 98.0),
        SEED_PASS,
    ],
    &[
        vec2(836.0, 236.0),
        vec2(858.0, 196.0),
        vec2(872.0, 150.0),
        SEED_PASS,
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 여행자의 소문 쪽지(0470)는 종이 안에 있고, 자리의 소문 쪽지와도 저희끼리도 겹치지 않는다(쪽지 10×12).
    #[test]
    fn traveler_notes_fit_and_do_not_overlap() {
        let mine: Vec<Vec2> = (0..crate::errands::PACK_COUNT).map(traveler_note).collect();
        for (i, a) in mine.iter().enumerate() {
            assert!(a.x > 8.0 && a.x < W - 8.0 && a.y > 8.0 && a.y < H - 8.0);
            let others = (0..SITES.len())
                .map(rumor_note)
                .chain(mine.iter().skip(i + 1).copied());
            for b in others {
                assert!(
                    (a.x - b.x).abs() >= 12.0 || (a.y - b.y).abs() >= 14.0,
                    "{a} {b}"
                );
            }
        }
    }

    /// 씨앗길(0424): G-5를 보기 전엔 없고, 본 뒤엔 넷 다 종이 안에서 같은 고개로 모인다.
    #[test]
    fn seed_roads_meet_at_one_pass_after_the_handover() {
        let mut p = Profile::default();
        assert!(!Lore::of(&p).seeds);
        for id in ["trail", "yards", "jay", "handover"] {
            let v = crate::ventures::get(id).unwrap();
            crate::ventures::start(&mut p, v);
            crate::ventures::finish(&mut p, v);
        }
        assert!(Lore::of(&p).seeds);
        assert_eq!(
            Lore::of(&p).know[BEYOND],
            Know::Rumor,
            "바람 너머는 소문으로"
        );
        for r in SEED_ROADS {
            assert_eq!(*r.last().unwrap(), SEED_PASS);
            assert!(r
                .iter()
                .all(|q| q.x > 0.0 && q.y > 0.0 && q.x < W && q.y < H));
        }
        let from: Vec<Vec2> = SEED_ROADS.iter().map(|r| r[0]).collect();
        for site in [HILL, WATER, CANOPY, GARDEN] {
            assert!(from.contains(&SITES[site].at), "자리 {site}에서 시작");
        }
    }

    fn lore_with(sites: &[(usize, Know)], paths: &[&str]) -> Lore {
        let mut p = Profile::default();
        for &(i, k) in sites {
            p.set_count(&place_key(SITES[i].id.unwrap()), k as u32);
        }
        for k in paths {
            p.set(&path_key(k));
        }
        Lore::of(&p)
    }

    /// 터치로 짚으면(0343): 열린 길만 따라 그 자리까지 걸어가 닿는다 — 길 한가운데서 짚어도, 닫힌 길은 넘지 않는다.
    #[test]
    fn tapping_a_site_walks_the_open_paths_to_it() {
        let lore = lore_with(
            &[(VERGE, Know::Known), (HILL, Know::Seen)],
            &["head-verge", "verge-hill"],
        );
        let mut w = Walk::at(VILLAGE);
        assert!(w.go_to(HILL, &lore));
        let mut far_from_paths = 0.0f32;
        for _ in 0..60 * 60 {
            w.step(Vec2::ZERO, t::TICK_DT, &lore);
            far_from_paths =
                far_from_paths.max(lore.pull_in(w.pos).map_or(99.0, |q| q.distance(w.pos)));
            if w.route.is_empty() {
                break;
            }
        }
        assert_eq!(w.near, Some(HILL), "{:?}", w.pos);
        assert!(far_from_paths < 0.5, "길 밖으로 {far_from_paths}");
        // 길 중간에서 짚어도 된다.
        let mut mid = Walk::at(HEAD);
        mid.pos = vec2(180.0, 260.0);
        assert!(mid.go_to(VILLAGE, &lore));
        for _ in 0..60 * 30 {
            mid.step(Vec2::ZERO, t::TICK_DT, &lore);
        }
        assert_eq!(mid.near, Some(VILLAGE));
        // 닫힌 길 너머(물가 숲)는 갈 수 없다.
        assert!(!Walk::at(HILL).go_to(WATER, &lore));
        // 손으로 방향을 넣으면 짚은 길을 버린다.
        let mut w = Walk::at(VILLAGE);
        w.go_to(HILL, &lore);
        w.step(vec2(-1.0, 0.0), t::TICK_DT, &lore);
        assert!(w.route.is_empty() && w.heading.is_none());
    }

    /// 처음엔 마을과 길머리뿐(S2): 길머리에서 동쪽으로 밀어도 빈 종이로 나가지 않는다.
    #[test]
    fn blank_paper_is_a_wall() {
        let lore = Lore::of(&Profile::default());
        assert_eq!(lore.know[VILLAGE], Know::Known);
        assert_eq!(lore.know[HILL], Know::Blank);
        let mut w = Walk::at(HEAD);
        for _ in 0..600 {
            w.step(vec2(1.0, 0.0), t::TICK_DT, &lore);
        }
        assert!(
            w.pos.x < SITES[HEAD].at.x + t::ATLAS_SITE_R + 0.5,
            "{:?}",
            w.pos
        );
        // 마을 쪽으로는 걷는다.
        for _ in 0..600 {
            w.step(vec2(-1.0, 0.0), t::TICK_DT, &lore);
        }
        assert_eq!(w.near, Some(VILLAGE));
    }

    /// 길이 열리면 그 띠를 따라 이웃한 자리로 걸어간다 — 꺾인 길도 한쪽으로만 밀면 띠를 타고 미끄러진다.
    /// 이웃한 자리 사이는 3~8초(S11 T1 "빠르기"의 5~10초를 ◆4 "좀 느림"으로 당겼다, 0379).
    #[test]
    fn open_paths_lead_to_the_next_site_in_five_to_ten_seconds() {
        let lore = lore_with(
            &[(VERGE, Know::Known), (HILL, Know::Seen)],
            &["head-verge", "verge-hill"],
        );
        let mut w = Walk::at(VERGE);
        let mut ticks = 0;
        while w.near != Some(HILL) || w.pos.distance(SITES[HILL].at) > 4.0 {
            let to = (SITES[HILL].at - w.pos).normalize_or_zero();
            // 띠와 어긋나게 비스듬히 밀어도.
            let push = vec2(to.x.signum(), to.y.signum()).normalize();
            w.step(push, t::TICK_DT, &lore);
            assert!(lore.walkable(w.pos), "{:?}", w.pos);
            ticks += 1;
            assert!(ticks < 60 * 20, "언덕에 못 닿았다 {:?}", w.pos);
        }
        let secs = ticks as f32 * t::TICK_DT;
        assert!((3.0..=8.0).contains(&secs), "{secs}초");
        // 물가는 아직 길이 없다.
        assert!(!lore.reachable(WATER));
    }

    /// 포포는 지나온 길을 밟아 뒤에 선다(빈 종이 위로 가로지르지 않는다).
    #[test]
    fn popo_walks_the_drawn_road_behind() {
        let lore = lore_with(&[(VERGE, Know::Known)], &["head-verge"]);
        let mut w = Walk::at(HEAD);
        for _ in 0..360 {
            let to = (SITES[VERGE].at - w.pos).normalize_or_zero();
            w.step(to, t::TICK_DT, &lore);
            assert!(lore.walkable(w.popo) || w.popo.distance(w.pos) < 20.0);
        }
        let gap = w.popo.distance(w.pos);
        assert!((8.0..=24.0).contains(&gap), "{gap}");
    }

    /// 황새를 풀면 가지가 개울을 따라 떠내려가고, 쉬었다가 다시 흐른다.
    #[test]
    fn the_branch_drifts_down_the_stream_and_comes_again() {
        let run = polyline_len(&STREAM) / t::ATLAS_DRIFT_SPEED;
        let a = drift_at(0.5).unwrap();
        let b = drift_at(run * 0.5).unwrap();
        assert!(b.distance(STREAM[STREAM.len() - 1]) < a.distance(STREAM[STREAM.len() - 1]));
        assert!(drift_at(run + t::ATLAS_DRIFT_REST * 0.5).is_none());
        assert!(drift_at(run + t::ATLAS_DRIFT_REST + 0.5).is_some());
        let mut p = Profile::default();
        assert!(!Lore::of(&p).drift);
        p.set_count(&ev_key("stork"), 2);
        assert!(Lore::of(&p).drift);
    }

    /// 자리는 지도 안, 길의 끝은 표 안의 자리, 이웃한 자리 사이 길은 3~8초 거리(숨은 길은 빼고, 0379).
    #[test]
    fn tables_fit_the_paper() {
        for s in &SITES {
            assert!(s.at.x > 16.0 && s.at.x < W - 16.0 && s.at.y > 16.0 && s.at.y < H - 16.0);
        }
        for p in &PATHS {
            assert!(p.a < SITES.len() && p.b < SITES.len() && p.a != p.b);
            let len = polyline_len(&p.points());
            if p.key.is_some_and(|k| !k.contains('.')) {
                let secs = len / t::ATLAS_SPEED;
                assert!((3.0..=8.0).contains(&secs), "{:?} {secs}", p.key);
            }
        }
    }
}
