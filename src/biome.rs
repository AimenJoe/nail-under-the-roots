//! 환경(생물군계). 뿌리를 따라 내려갈수록 꽃 핀 입구 → 뿌리 지대 → 어두운 심층으로 바뀐다.
//! 같은 타일에 색조·장식·어둠을 달리 입혀 표현한다(docs/decisions/0010). 층 구조가 생기기 전까지는 웨이브가 깊이를 대신한다.

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Meadow,
    Roots,
    Deep,
    /// 흰 실 굴(0165): 굴토끼 옛 굴. 할매의 흰 실이 흙과 돌에 감겨 있다. 셋째 길 갈래 칸의 굴에만.
    Silk,
    /// 물길 굴(0275): 옆 굴. 지하 냇물이 흐르는 젖은 돌 굴 — 넷째 길(`route::Leg::Side`)에만. 장애물은 물살(`Room::streams`).
    Water,
    /// 나무 속 굴(0456): 2장 수관 마을 밑동의 굴 어귀에서 드는 큰 나무의 속 — 속나무 벽·나뭇결 바닥·송진빛, 송충이·말벌·하늘소.
    /// 1장 길에는 나오지 않는다(발견한 굴 `World::cave_kind`만).
    Wood,
    /// 돌담 굴(0461): 2장 잊힌 정원 남동쪽 뜰 끝, 옛 돌담의 주춧돌 밑으로 난 굴 — 쌓은 잿빛 돌 벽·이끼·돌 틈으로 새는 볕,
    /// 민달팽이·사마귀. 1장 길에는 나오지 않는다(발견한 굴만).
    Wall,
}

/// 장식 타일(tiles.png 칸).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decor {
    FlowerWhite,
    FlowerYellow,
    FlowerPink,
    Tuft,
    Pebble,
    Mushroom,
    RootVine,
    Moss,
}

impl Biome {
    /// 웨이브 → 깊이. 1~2 입구, 3~4 뿌리 지대, 5~ 심층.
    pub fn for_wave(wave: u32) -> Self {
        match wave {
            0..=2 => Biome::Meadow,
            3..=4 => Biome::Roots,
            _ => Biome::Deep,
        }
    }

    pub fn name(self) -> crate::i18n::Tr {
        match self {
            Biome::Meadow => |s| s.biome_meadow,
            Biome::Roots => |s| s.biome_roots,
            Biome::Deep => |s| s.biome_deep,
            Biome::Silk => |s| s.biome_silk,
            Biome::Water => |s| s.biome_water,
            Biome::Wood => |s| s.biome_wood,
            Biome::Wall => |s| s.biome_wall,
        }
    }

    pub fn clear(self) -> Color {
        match self {
            Biome::Meadow => Color::new(0.16, 0.20, 0.14, 1.0),
            Biome::Roots => Color::new(0.13, 0.11, 0.12, 1.0),
            Biome::Deep => Color::new(0.05, 0.04, 0.08, 1.0),
            Biome::Silk => Color::new(0.09, 0.07, 0.12, 1.0),
            Biome::Water => Color::new(0.04, 0.07, 0.09, 1.0),
            Biome::Wood => Color::new(0.12, 0.08, 0.05, 1.0),
            Biome::Wall => Color::new(0.09, 0.11, 0.09, 1.0),
        }
    }

    /// 발밑 먼지 색(0081): 들판은 마른 흙빛, 굴은 어두운 흙, 심층은 차가운 잿빛.
    pub fn dust(self) -> Color {
        match self {
            Biome::Meadow => Color::new(0.80, 0.72, 0.55, 1.0),
            Biome::Roots => Color::new(0.58, 0.46, 0.38, 1.0),
            Biome::Deep => Color::new(0.50, 0.50, 0.62, 1.0),
            Biome::Silk => Color::new(0.80, 0.76, 0.88, 1.0),
            // 물길 굴: 젖은 돌에서 튀는 물보라빛.
            Biome::Water => Color::new(0.62, 0.74, 0.80, 1.0),
            // 나무 속: 갉아 낸 톱밥빛.
            Biome::Wood => Color::new(0.78, 0.62, 0.42, 1.0),
            // 돌담 굴: 돌 부스러기 잿빛.
            Biome::Wall => Color::new(0.70, 0.68, 0.62, 1.0),
        }
    }

    pub fn floor_tint(self) -> Color {
        match self {
            Biome::Meadow => WHITE,
            Biome::Roots => Color::new(0.80, 0.76, 0.80, 1.0),
            Biome::Deep => Color::new(0.48, 0.48, 0.62, 1.0),
            Biome::Silk => Color::new(0.72, 0.68, 0.82, 1.0),
            Biome::Water => Color::new(0.60, 0.70, 0.80, 1.0),
            Biome::Wood => Color::new(0.86, 0.76, 0.66, 1.0),
            Biome::Wall => Color::new(0.84, 0.86, 0.78, 1.0),
        }
    }

    pub fn wall_tint(self) -> Color {
        match self {
            Biome::Meadow => WHITE,
            Biome::Roots => Color::new(0.78, 0.72, 0.76, 1.0),
            Biome::Deep => Color::new(0.42, 0.40, 0.56, 1.0),
            Biome::Silk => Color::new(0.64, 0.60, 0.78, 1.0),
            Biome::Water => Color::new(0.50, 0.60, 0.74, 1.0),
            Biome::Wood => Color::new(0.80, 0.68, 0.58, 1.0),
            Biome::Wall => Color::new(0.78, 0.80, 0.74, 1.0),
        }
    }

    /// 바닥 기본이 흙인가(심층). 아니면 풀.
    pub fn dirt_floor(self) -> bool {
        matches!(
            self,
            Biome::Deep | Biome::Silk | Biome::Water | Biome::Wood | Biome::Wall
        )
    }

    /// 기본 바닥 위에 반대 재질 얼룩(풀 위 흙, 흙 위 풀)을 덮을 확률. 칸 경계가 안 보이게 한다.
    pub fn patch_chance(self) -> f32 {
        match self {
            Biome::Meadow => 0.07,
            Biome::Roots => 0.34,
            Biome::Deep => 0.22,
            Biome::Silk => 0.30,
            Biome::Water => 0.26,
            Biome::Wood => 0.24,
            Biome::Wall => 0.22,
        }
    }

    /// 화면 가장자리 어둠(0 = 없음)과 플레이어 주변 빛 반지름(px).
    pub fn darkness(self) -> (f32, f32) {
        match self {
            Biome::Meadow => (0.0, 0.0),
            Biome::Roots => (0.38, 150.0),
            // 심층 0.78 · 흰 실 0.55 · 물길 0.62였다(사장 2026-12-02 "어두운 스테이지는 너무 어두워서 캐릭터들이 잘 보이지 않는다"):
            // 빛 : 그늘이 4.5배라 빛 밖의 것은 꼴도 안 남았다. 그늘에서도 꼴은 읽히게 3배 안쪽으로(KB 대비 예산 — 2.5배 안팎),
            // 지대의 차례(뿌리 < 흰 실 < 물길 < 심층)는 그대로. 플레이어 둘레 빛도 조금 넓혔다.
            Biome::Deep => (0.66, 100.0),
            Biome::Silk => (0.50, 124.0),
            // 물빛이 조금 밝혀 심층보다는 덜 어둡다.
            Biome::Water => (0.56, 114.0),
            // 나무 속: 껍질 틈으로 빛줄기가 스미는 곳 — 뿌리 지대와 흰 실 사이.
            Biome::Wood => (0.46, 132.0),
            // 돌담 굴: 쌓은 돌 틈마다 볕이 새는 얕은 굴 — 굴 가운데 가장 밝다(정원은 가장 조용한 곳).
            Biome::Wall => (0.34, 156.0),
        }
    }

    /// 굴에 드는 하늘빛이 드리우는 그림자의 진하기(0312, 사장 2026-12-02 "광원은 태양도 포함 — 그림자 없는 세계는 없다").
    /// 들판·마을은 해 그림자(0102)가 따로 맡아 0. 굴은 천장 틈·굴 어귀로 스민 빛이라 해보다 옅고, 깊을수록 더 옅다 —
    /// 그래도 0은 아니다: 곁에 빛이 하나도 없는 자리의 것도 바닥에 그림자를 둔다.
    pub fn sky_shadow(self) -> f32 {
        match self {
            Biome::Meadow => 0.0,
            Biome::Roots => 0.26,
            Biome::Silk | Biome::Water => 0.20,
            Biome::Wood => 0.24,
            Biome::Wall => 0.28,
            Biome::Deep => 0.16,
        }
    }

    /// 해가 얼마나 드는 곳인가(0..1, 사장 2026-12-02 설문 "지형이 야외인지 — 밤인지 낮인지, 해가 잘 드는지 — 구분되어서"):
    /// 들판은 한낮(1), 뿌리 지대는 천장 틈으로 빛줄기가 내리는 곳, 흰 실 굴·물길 굴은 어스름, 심층은 해가 닿지 않는다(0).
    /// 해가 셀수록 놓인 빛(야광버섯 …)의 그림자는 옅고 하늘빛 그림자가 남는다 — 가장 센 빛의 그림자가 가장 진하다.
    pub fn sunlit(self) -> f32 {
        match self {
            Biome::Meadow => 1.0,
            Biome::Roots => 0.6,
            Biome::Silk | Biome::Water => 0.3,
            Biome::Wood => 0.45,
            Biome::Wall => 0.65,
            Biome::Deep => 0.0,
        }
    }

    /// 어둠의 색(어둠 지도를 채우는 색): 새까만 검정이 아니라 지대의 그늘빛. 그늘에 색이 있어야 빛 웅덩이와 한 장면으로 읽힌다.
    pub fn shade(self) -> (f32, f32, f32) {
        match self {
            Biome::Meadow => (0.0, 0.0, 0.0),
            Biome::Roots => (0.020, 0.016, 0.036),
            Biome::Deep => (0.030, 0.018, 0.070),
            Biome::Silk => (0.040, 0.034, 0.062),
            Biome::Water => (0.008, 0.032, 0.066),
            // 송진빛 그늘.
            Biome::Wood => (0.046, 0.026, 0.012),
            // 이끼빛 그늘.
            Biome::Wall => (0.018, 0.030, 0.020),
        }
    }

    /// 칸 해시(0..1)로 장식을 고른다. 누적 확률표.
    pub fn decor(self, roll: f32, pick: u32) -> Option<Decor> {
        let table: &[(f32, &[Decor])] = match self {
            Biome::Meadow => &[
                (
                    0.30,
                    &[Decor::FlowerWhite, Decor::FlowerYellow, Decor::FlowerPink],
                ),
                (0.42, &[Decor::Tuft]),
                (0.45, &[Decor::Pebble]),
            ],
            // 뿌리 지대에도 야광버섯을 드문드문(0095): 어둠 속 길잡이.
            Biome::Roots => &[
                (0.04, &[Decor::Mushroom]),
                (0.08, &[Decor::FlowerWhite, Decor::FlowerPink]),
                (0.16, &[Decor::Tuft]),
                (0.30, &[Decor::RootVine]),
                (0.36, &[Decor::Pebble]),
                (0.40, &[Decor::Moss]),
            ],
            // 심층은 야광버섯을 더 많이(0095, 9% → 14%): 어둠이 짙어 바닥이 안 보였다.
            Biome::Deep => &[
                (0.12, &[Decor::Moss]),
                (0.26, &[Decor::Mushroom]),
                (0.38, &[Decor::RootVine]),
                (0.43, &[Decor::Pebble]),
            ],
            // 흰 실 굴(0165): 바닥은 흰 실 얼룩이 그림이라 장식은 적게. 야광버섯이 길잡이.
            Biome::Silk => &[
                (0.10, &[Decor::Mushroom]),
                (0.18, &[Decor::Pebble]),
                (0.24, &[Decor::Moss]),
            ],
            // 물길 굴(0275): 젖은 돌에 이끼가 많고, 야광버섯이 길잡이(심층보다 조금 적게 — 물빛이 있다).
            Biome::Water => &[
                (0.16, &[Decor::Moss]),
                (0.24, &[Decor::Pebble]),
                (0.30, &[Decor::Mushroom]),
            ],
            // 나무 속 굴(0456): 나뭇결 바닥 위에 이끼·버섯(썩은 속나무)·굵은 덩굴뿌리가 드문드문.
            Biome::Wood => &[
                (0.06, &[Decor::Mushroom]),
                (0.16, &[Decor::Moss]),
                (0.24, &[Decor::RootVine]),
                (0.28, &[Decor::Pebble]),
            ],
            // 돌담 굴(0461): 돌 부스러기·이끼가 많고, 볕 드는 틈에 풀포기와 흰 꽃(정원에서 흘러든 씨앗).
            Biome::Wall => &[
                (0.14, &[Decor::Moss]),
                (0.26, &[Decor::Pebble]),
                (0.32, &[Decor::Tuft]),
                (0.35, &[Decor::FlowerWhite]),
            ],
        };
        for (limit, opts) in table {
            if roll < *limit {
                return Some(opts[pick as usize % opts.len()]);
            }
        }
        None
    }
}

/// 칸 좌표 해시 → 0..1. 방마다 같은 그림이 나온다.
pub fn hash01(x: i32, y: i32, salt: u32) -> (f32, u32) {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    ((h & 0xFFFF) as f32 / 65536.0, h >> 16)
}
