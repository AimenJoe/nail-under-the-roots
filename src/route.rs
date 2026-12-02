//! 길 지도(docs/decisions/0031): 쉼터에서 다음 쉼터까지 고르는 뿌리 길. 실제로는 한 줄로 나아가지만
//! 층마다 2~3갈래 중 하나를 고르고, 갈래는 갈라졌다 다시 만난다(Slay the Spire 지도의 축소판).
//!
//! - 층(layer) `CHOICE_LAYERS`개 + 마지막 보스 한 칸. 층마다 1~3칸(1칸 = 좁은 목, 가끔).
//! - 이웃 층 사이 길은 서로 엇갈리지 않는다(위 칸이 위로, 아래 칸이 아래로). 칸마다 다음 층 1~3칸으로.
//! - 칸 종류가 굴(던전)의 모양을 바꾼다: 굴(보통) · 둥지(셈, 보물) · 저장고(작음, 보물) · 샘(쉼, 싸움 없음) · 보스.
//!   규칙: 첫 층엔 둥지·샘이 없다. 샘 다음은 샘이 아니다. 보스 바로 앞 층엔 샘이 하나는 있다. 한 층이 다 같은 종류는 아니다.
//! - 보이는 것(Hades 문처럼 고르기 전에 보상을 안다): 지금 고를 수 있는 다음 층은 종류가 보이고, 그 너머는 "?",
//!   보스는 처음부터 보인다(갈 곳이 보여야 길이 길로 느껴진다).
//!
//! 같은 시드 = 같은 지도(테스트). 그리기는 app.rs, 굴 만들기는 dungeon::Params.

use crate::biome::Biome;
use crate::dungeon::{Goal, Params, Rng};

/// 고르는 층 수(보스 칸은 빼고).
pub const CHOICE_LAYERS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// 보통 굴: 싸움방 넷(넓은 방 하나가 섞이곤 한다, 0244) + 끝방(무리). 씨앗.
    Burrow,
    /// 둥지: 더 센 무리, 끝에 상자(다른 상자와 같이 반딧불 90%·물건 10%, 0251).
    Nest,
    /// 저장고: 작은 굴, 싸움 둘 + 상자.
    Cache,
    /// 샘: 싸움 없음. 체력을 채우고 산딸기.
    Spring,
    /// 실타래: 작은 굴, 끝방에 실에 단단히 감긴 엘리트 하나 + 졸개 둘. 이기면 장신구(0147). 첫 층에는 없다.
    Elite,
    /// 그 길의 보스.
    Boss,
    /// 굴토끼 옛 굴(0165): 셋째 길 보스 층의 둘째 칸. 흰 실 굴(보스 굴과 같은 크기), 끝에 물든 어미 굴토끼. 모모가 돌아온 뒤에만.
    Warren,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    /// 다음 층에서 이어지는 칸(번호, 오름차순).
    pub next: Vec<usize>,
    pub biome: Biome,
    /// 그릴 때 흔들림(-1..1). 줄 맞춘 격자처럼 안 보이게.
    pub jx: f32,
    pub jy: f32,
}

pub struct Route {
    pub layers: Vec<Vec<Node>>,
    /// 지금 있는(마지막으로 고른) 칸. None = 아직 쉼터.
    pub at: Option<(usize, usize)>,
    /// 몇 번째 길인가(1부터). 깊이·환경을 정한다.
    pub stage: u32,
}

/// 몇 번째 길이 어떤 길인가(0275 R38): "셋째 길 = 마지막"을 여기 한 곳에서만 안다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// 첫째·둘째 길: 주인을 이기면 다음 쉼터.
    Main,
    /// 셋째 길: 주인을 이기면 가장 깊은 곳(옆 굴이 열렸으면 고른다, 0275). 굴토끼 옛 굴 갈래(0165)도 여기.
    Last,
    /// 옆 굴(넷째 길, 0275): 셋째 길 끝에서 옆으로. 주인을 이기면 가장 깊은 곳.
    Side,
}

impl Leg {
    /// 이 길의 주인을 이기면 가장 깊은 곳으로 가나(0042).
    pub fn ends_deep(self) -> bool {
        matches!(self, Leg::Last | Leg::Side)
    }
}

/// 길 번호(1부터) → 어떤 길.
pub fn leg(stage: u32) -> Leg {
    use crate::tuning as t;
    if stage >= t::SIDE_STAGE {
        Leg::Side
    } else if stage >= t::FINAL_STAGE {
        Leg::Last
    } else {
        Leg::Main
    }
}

impl Route {
    /// `warren`이면(모모가 돌아온 뒤, 0165) 마지막 길의 보스 층이 둘이 된다: 콩이의 문 / 굴토끼 옛 굴.
    /// 보스 앞 층의 모든 칸이 두 칸으로 다 이어진다(어느 샘에서 와도 고를 수 있게).
    pub fn generate(seed: u64, stage: u32, warren: bool) -> Self {
        let warren = warren && leg(stage) == Leg::Last;
        let mut rng = Rng::new(seed ^ 0x5157_0A7E);
        let mut counts: Vec<usize> = Vec::new();
        for l in 0..CHOICE_LAYERS {
            // 좁은 목(1칸)은 첫 층이 아니고, 연달아 오지 않을 때만.
            let narrow = l > 0 && counts.last() != Some(&1) && rng.chance(0.2);
            counts.push(if narrow { 1 } else { 2 + rng.below(2) as usize });
        }
        counts.push(if warren { 2 } else { 1 }); // 보스(+ 옛 굴)
        let mut layers: Vec<Vec<Node>> = counts
            .iter()
            .map(|&n| {
                (0..n)
                    .map(|_| Node {
                        kind: NodeKind::Burrow,
                        next: Vec::new(),
                        biome: Biome::Roots,
                        jx: rng.unit() * 2.0 - 1.0,
                        jy: rng.unit() * 2.0 - 1.0,
                    })
                    .collect()
            })
            .collect();
        // 길: 위 칸부터 다음 층의 이어진 구간 [lo, hi]. lo·hi가 줄지 않으니 엇갈리지 않는다.
        for l in 0..layers.len() - 1 {
            let (na, nb) = (layers[l].len(), layers[l + 1].len());
            let mut lo = 0;
            for (i, node) in layers[l].iter_mut().enumerate() {
                let last = i == na - 1;
                let mut hi = (lo + rng.below(2) as usize).min(nb - 1);
                // 남은 칸으로 아래쪽을 다 덮을 수 있어야 한다(칸마다 최대 2개 새로 덮는다).
                let left = na - 1 - i;
                if nb - 1 > hi + left * 2 {
                    hi = (nb - 1 - left * 2).min(nb - 1);
                }
                if last {
                    hi = nb - 1;
                }
                node.next = (lo..=hi).collect();
                // 다음 칸은 여기 끝과 겹치거나(합류) 바로 아래에서(갈래) 시작한다.
                lo = if rng.chance(0.4) {
                    hi
                } else {
                    (hi + 1).min(nb - 1)
                };
            }
        }
        // 종류
        let last_choice = CHOICE_LAYERS - 1;
        for l in 0..CHOICE_LAYERS {
            for i in 0..layers[l].len() {
                let parents_spring = l > 0
                    && layers[l - 1]
                        .iter()
                        .any(|p| p.kind == NodeKind::Spring && p.next.contains(&i));
                let r = rng.unit();
                let kind = if l == 0 {
                    if r < 0.7 {
                        NodeKind::Burrow
                    } else {
                        NodeKind::Cache
                    }
                } else if r < 0.36 {
                    NodeKind::Burrow
                } else if r < 0.54 {
                    NodeKind::Nest
                } else if r < 0.66 {
                    NodeKind::Elite
                } else if r < 0.8 {
                    NodeKind::Cache
                } else if parents_spring {
                    NodeKind::Burrow
                } else {
                    NodeKind::Spring
                };
                layers[l][i].kind = kind;
            }
        }
        // 보스 앞 층엔 샘이 하나는 있다. 그 부모가 샘이면 부모를 굴로.
        if !layers[last_choice]
            .iter()
            .any(|x| x.kind == NodeKind::Spring)
        {
            let j = rng.below(layers[last_choice].len() as u64) as usize;
            layers[last_choice][j].kind = NodeKind::Spring;
            if last_choice > 0 {
                for p in layers[last_choice - 1].iter_mut() {
                    if p.kind == NodeKind::Spring && p.next.contains(&j) {
                        p.kind = NodeKind::Burrow;
                    }
                }
            }
        }
        // 한 층이 다 같으면 하나를 바꾼다(고르는 의미가 있게). 샘은 만들지 않으니 샘 규칙은 그대로다.
        for (l, layer) in layers.iter_mut().enumerate().take(CHOICE_LAYERS) {
            let n = layer.len();
            if n > 1 && layer.iter().all(|x| x.kind == layer[0].kind) {
                let j = rng.below(n as u64) as usize;
                layer[j].kind = match layer[0].kind {
                    NodeKind::Burrow if l == 0 => NodeKind::Cache,
                    NodeKind::Burrow => NodeKind::Nest,
                    _ => NodeKind::Burrow,
                };
            }
        }
        let boss = layers.len() - 1;
        layers[boss][0].kind = NodeKind::Boss;
        if warren {
            layers[boss][1].kind = NodeKind::Warren;
            for n in layers[boss - 1].iter_mut() {
                n.next = vec![0, 1];
            }
        }
        // 환경: 첫 길은 뿌리 지대, 둥지·깊은 길은 어두운 심층이 섞인다. 옆 굴(0275)은 모두 물길 굴.
        for layer in layers.iter_mut() {
            for n in layer.iter_mut() {
                if leg(stage) == Leg::Side {
                    n.biome = Biome::Water;
                    continue;
                }
                let deep = match n.kind {
                    NodeKind::Nest | NodeKind::Boss => stage >= 1,
                    _ => stage >= 2 && rng.chance(0.5),
                };
                n.biome = if n.kind == NodeKind::Warren {
                    Biome::Silk
                } else if deep {
                    Biome::Deep
                } else {
                    Biome::Roots
                };
            }
        }
        Self {
            layers,
            at: None,
            stage,
        }
    }

    /// 어떤 길인가(0275 R38).
    pub fn leg(&self) -> Leg {
        leg(self.stage)
    }

    /// 주인을 이기면 쉼터가 아니라 가장 깊은 곳(0042) — 셋째 길과 옆 굴.
    pub fn is_final(&self) -> bool {
        self.leg().ends_deep()
    }

    /// 지금 고를 수 있는 칸(층, 번호).
    pub fn choices(&self) -> Vec<(usize, usize)> {
        match self.at {
            None => (0..self.layers[0].len()).map(|i| (0, i)).collect(),
            Some((l, i)) if l + 1 < self.layers.len() => {
                self.layers[l][i].next.iter().map(|&j| (l + 1, j)).collect()
            }
            Some(_) => Vec::new(),
        }
    }

    pub fn pick(&mut self, at: (usize, usize)) -> bool {
        if self.choices().contains(&at) {
            self.at = Some(at);
            true
        } else {
            false
        }
    }

    pub fn node(&self, at: (usize, usize)) -> &Node {
        &self.layers[at.0][at.1]
    }

    /// 종류가 보이는 칸: 지나온 층, 지금 고를 층, 보스.
    pub fn revealed(&self, layer: usize) -> bool {
        let next = self.at.map(|(l, _)| l + 1).unwrap_or(0);
        layer <= next || layer == self.layers.len() - 1
    }

    /// 굴의 깊이(적 섞기): 길이 깊을수록, 같은 길에서도 뒤 층일수록.
    pub fn depth_at(&self, layer: usize) -> u32 {
        (self.stage.saturating_sub(1)) * 2 + layer as u32 / 2
    }

    /// 이 칸의 굴 모양.
    pub fn params(&self, at: (usize, usize)) -> Params {
        let n = self.node(at);
        let depth = self.depth_at(at.0);
        // 이 굴 끝에서 고를 다음 칸의 수(0319): 둘 넘으면 굴이 갈림길 방을 붙인다. 주인의 굴 다음은 쉼터라 없다.
        let forks = if matches!(n.kind, NodeKind::Boss | NodeKind::Warren) {
            0
        } else {
            n.next.len()
        };
        let prm = match n.kind {
            NodeKind::Burrow => Params {
                rooms: 6,
                goal: Goal::Pack,
                halls: 1,
                sprawl: true,
                passages: 1,
                open: 1,
                ..Params::new(depth)
            },
            NodeKind::Nest => Params {
                rooms: 6,
                goal: Goal::Pack,
                halls: 1,
                sprawl: true,
                passages: 1,
                open: 1,
                tough: 2,
                treasure: true,
                ..Params::new(depth)
            },
            NodeKind::Cache => Params {
                rooms: 4,
                goal: Goal::Treasure,
                ..Params::new(depth)
            },
            NodeKind::Elite => Params {
                rooms: 5,
                goal: Goal::Pack,
                halls: 1,
                sprawl: true,
                passages: 1,
                open: 1,
                elite: true,
                ..Params::new(depth)
            },
            NodeKind::Spring => Params {
                rooms: 2,
                goal: Goal::Spring,
                ..Params::new(depth)
            },
            NodeKind::Boss | NodeKind::Warren => Params {
                rooms: 6,
                goal: Goal::Boss,
                halls: 1,
                sprawl: true,
                passages: 1,
                open: 1,
                ..Params::new(depth + 1)
            },
        };
        Params { forks, ..prm }
    }
}

#[cfg(test)]
mod tests {
    use crate::tuning as t;

    /// "셋째 길 = 마지막"은 `leg` 한 곳(0275 R38): 첫·둘째는 쉼터로, 셋째·옆 굴은 가장 깊은 곳으로.
    /// 굴토끼 옛 굴 갈래(0165)는 셋째 길에만 — 옆 굴에는 없다.
    #[test]
    fn legs_know_which_path_ends_deep() {
        assert_eq!(leg(1), Leg::Main);
        assert_eq!(leg(2), Leg::Main);
        assert_eq!(leg(t::FINAL_STAGE), Leg::Last);
        assert_eq!(leg(t::SIDE_STAGE), Leg::Side);
        assert!(!Route::generate(7, 2, true).is_final());
        assert!(Route::generate(7, t::FINAL_STAGE, true).is_final());
        let side = Route::generate(7, t::SIDE_STAGE, true);
        assert!(side.is_final());
        assert!(side
            .layers
            .iter()
            .flatten()
            .all(|n| n.kind != NodeKind::Warren));
        // 옆 굴은 모두 물길 굴(0275), 다른 길에는 물길 굴이 없다.
        assert!(side
            .layers
            .iter()
            .flatten()
            .all(|n| n.biome == Biome::Water));
        for stage in 0..t::SIDE_STAGE {
            assert!(Route::generate(7, stage, true)
                .layers
                .iter()
                .flatten()
                .all(|n| n.biome != Biome::Water));
        }
        assert!(Route::generate(7, t::FINAL_STAGE, true)
            .layers
            .iter()
            .flatten()
            .any(|n| n.kind == NodeKind::Warren));
    }

    use super::*;

    fn kinds(r: &Route, l: usize) -> Vec<NodeKind> {
        r.layers[l].iter().map(|n| n.kind).collect()
    }

    #[test]
    fn every_node_reachable_and_edges_never_cross() {
        for seed in 1..300 {
            let r = Route::generate(seed, 1, false);
            assert_eq!(r.layers.len(), CHOICE_LAYERS + 1);
            for l in 0..r.layers.len() - 1 {
                let nb = r.layers[l + 1].len();
                let mut hit = vec![false; nb];
                let mut prev_hi = 0;
                let mut prev_lo = 0;
                for n in &r.layers[l] {
                    assert!(!n.next.is_empty(), "seed {seed}: 막다른 칸");
                    assert!(n.next.len() <= 3, "seed {seed}: 길이 너무 많다");
                    let (lo, hi) = (n.next[0], *n.next.last().unwrap());
                    assert!(lo >= prev_lo && hi >= prev_hi, "seed {seed}: 엇갈림");
                    (prev_lo, prev_hi) = (lo, hi);
                    for &j in &n.next {
                        hit[j] = true;
                    }
                }
                assert!(hit.iter().all(|h| *h), "seed {seed}: 갈 수 없는 칸");
            }
        }
    }

    /// 실타래 칸(0147)은 첫 층에 없고, 여러 길 가운데 나온다.
    #[test]
    fn tangle_nodes_appear_after_the_first_layer() {
        let mut seen = 0;
        for seed in 1..300 {
            let r = Route::generate(seed, 2, false);
            assert!(!kinds(&r, 0).contains(&NodeKind::Elite));
            seen += (1..CHOICE_LAYERS)
                .filter(|&l| kinds(&r, l).contains(&NodeKind::Elite))
                .count();
        }
        assert!(seen > 50, "{seen}");
    }

    #[test]
    fn kind_rules_hold() {
        for seed in 1..300 {
            let r = Route::generate(seed, 1, false);
            assert!(!kinds(&r, 0).contains(&NodeKind::Nest));
            assert!(!kinds(&r, 0).contains(&NodeKind::Spring));
            assert!(kinds(&r, CHOICE_LAYERS - 1).contains(&NodeKind::Spring));
            assert_eq!(kinds(&r, CHOICE_LAYERS), vec![NodeKind::Boss]);
            for l in 0..CHOICE_LAYERS {
                let k = kinds(&r, l);
                if k.len() > 1 {
                    assert!(
                        k.iter().any(|x| *x != k[0]),
                        "seed {seed}: 층 {l}이 다 같다"
                    );
                }
                if l > 0 {
                    for p in &r.layers[l - 1] {
                        for &j in &p.next {
                            assert!(
                                !(p.kind == NodeKind::Spring
                                    && r.layers[l][j].kind == NodeKind::Spring),
                                "seed {seed}: 샘 다음 샘"
                            );
                        }
                    }
                }
            }
        }
    }

    /// 굴토끼 옛 굴(0165): 모모가 돌아온 뒤 마지막 길만 보스 층이 둘(콩이의 문·옛 굴), 보스 앞 층의 모든 칸이 둘 다로 이어진다.
    #[test]
    fn warren_branch_only_on_the_final_road_after_momo() {
        for seed in 1..200 {
            let r = Route::generate(seed, 3, true);
            assert_eq!(
                kinds(&r, CHOICE_LAYERS),
                vec![NodeKind::Boss, NodeKind::Warren],
                "seed {seed}"
            );
            assert_eq!(r.layers[CHOICE_LAYERS][1].biome, Biome::Silk);
            for n in &r.layers[CHOICE_LAYERS - 1] {
                assert_eq!(n.next, vec![0, 1], "seed {seed}: 샘에서 둘 다로");
            }
            assert_eq!(
                kinds(&Route::generate(seed, 3, false), CHOICE_LAYERS),
                vec![NodeKind::Boss]
            );
            assert_eq!(
                kinds(&Route::generate(seed, 2, true), CHOICE_LAYERS),
                vec![NodeKind::Boss],
                "셋째 길만"
            );
        }
    }

    #[test]
    fn walking_the_route_reaches_the_boss_and_hides_far_layers() {
        let mut r = Route::generate(42, 1, false);
        assert!(r.revealed(0) && !r.revealed(1) && r.revealed(CHOICE_LAYERS));
        assert!(!r.pick((1, 0)), "건너뛸 수 없다");
        while let Some(&c) = r.choices().first() {
            assert!(r.pick(c));
        }
        assert_eq!(r.node(r.at.unwrap()).kind, NodeKind::Boss);
        let a = Route::generate(9, 2, false);
        let b = Route::generate(9, 2, false);
        assert_eq!(
            (0..a.layers.len())
                .map(|l| kinds(&a, l))
                .collect::<Vec<_>>(),
            (0..b.layers.len())
                .map(|l| kinds(&b, l))
                .collect::<Vec<_>>()
        );
    }
}
