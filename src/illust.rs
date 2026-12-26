//! 컷씬 일러스트(docs/decisions/0039). 화면 전체를 덮는 한 장 그림 + 느린 패닝 + 떠다니는 입자.
//!
//! - 그림은 640×360(게임 픽셀 320×180의 2배 밀도, 초상화와 같은 방식). 패닝하는 그림은 그보다 크다.
//! - 지금 그림은 나노바나나 원본을 `tools/art/ai_illust.py`가 만든 것이다(0125~0137). 사람이 그린 그림으로 바꿀 때는
//!   같은 이름의 PNG를 `assets/art/illust/`에 넣는다(사양: docs/art/cutscene-illustrations.md).
//! - 대화창이 아래(보이는 창 y 248부터)를 덮으므로 중요한 것은 위 2/3에 둔다.

use macroquad::prelude::*;

/// 화면에 보이는 원본 크기(px). 게임 화면 320×180의 2배.
pub const VIEW_W: f32 = 640.0;
pub const VIEW_H: f32 = 360.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Illust {
    /// 오프닝: 잎이 거의 없는 큰 나무 → 땅속 뿌리와 보라 실(아래로 패닝).
    GreatTree,
    /// 오프닝: 어미가 Naïl을 굴 밖으로 민다.
    MotherBurrow,
    /// 보리에게서 보라 실이 풀린다.
    BoriFreed,
    /// 모모의 귀 밑동 꽃이 핀다.
    MomoBloom,
    /// 반쪽 엔딩: 가장 깊은 곳의 누룩 할매.
    HalmaeDeep,
    /// 참 엔딩: 큰 나무의 마지막 꽃.
    LastBloom,
    /// 참 엔딩: 흰 실이 새싹을 감싼다.
    Sprout,
    /// 에필로그: 새싹 아래 마을과 새 두더지 둔덕.
    Molehill,
    /// 도토가 기억해 낸다: 아주 오래전, 흰 실 곁에 씨앗을 묻던 날(세피아, 0053).
    DotoMemory,
    /// 모모로 가장 깊은 곳: 실에 걸린 굴토끼 털과 시든 꽃잎(0056).
    MomoDeep,
    /// 콩이가 정신을 차렸다: 깊은 곳의 문, 틈으로 새는 빛 앞에서 말린 몸을 편다(0085, 그림은 역광 테두리 0136).
    KongiDoor,
    /// 굴토끼네 옛 굴 가장 안쪽: 실에 감긴 토끼풀이 아기들의 고치를 품고 잠들어 있다(0165).
    CloverCocoon,
    /// 콩이의 끝(0372): 열린 깊은 문을 등지고 선 콩이가, 뿌리에 매달린 할매의 실(붙잡는 손)을 알아본다.
    KongiBeyond,
    /// 실의 기억 1(0273 A): 아주 오래전 다른 숲, 어린 할매가 뿌리마다 흰 실로 손을 잡고 있다(세피아).
    /// 실의 기억 그림은 앨범의 일러스트 칸이 아니라 기억 칸에 나온다 — `ALL`이 아니라 `LOADED`에만.
    MemForest,
    /// 실의 기억 2: 마른 여름 — 같은 자리, 앙상한 나무와 갈라진 흙, 마르는 뿌리에 닿지 못하는 흰 실.
    MemDrought,
    /// 실의 기억 3: 혼자 — 나무도 뿌리도 거의 없는 빈 땅속, 늘어진 흰 실, 땅 위로 한 가닥만.
    MemAlone,
    /// 실의 기억 4: 잊힌 도토리 — 봄 첫 아침, 땅속 도토리에서 새싹, 할매가 흰 실로 뿌리를 감싼다(청설모는 꼬리만).
    MemFirstSprout,
    /// 실의 기억 6: 실이 물든 날 — 늙은 큰 나무의 뿌리를 꽉 붙잡은 할매, 흰 실이 뿌리 쪽으로 보라로 물든다.
    MemDyedThread,
    /// 2장 프롤로그 P-5(0339): 언덕 마루에서 돌아본 큰 나무 — 손바닥만 한 큰 나무, 등짐 진 포포와 Naïl의 뒷모습.
    /// 2장 앨범은 아직 정하지 않아 `ALL`이 아니라 `LOADED`에만.
    RidgeTree,
    /// 2장 H-6: 제 둥지를 부리로 푸는 황새 두두(0339). 그리는 곳은 M4 `stork` 끝 — 지금은 `LOADED`에만.
    StorkNest,
    /// 2장 W-7(물가 숲 `beaver` 끝): 물문 앞의 수달과 비버 — 다루가 둑에 문을 갉고, 콩이가 물목을 몸으로 막고,
    /// 미루가 판자를 나르고, 새끼 셋이 본다. 그리는 곳은 M5 `beaver` 끝 — 지금은 `LOADED`에만.
    WaterGate,
    /// 2장 G-1(잊힌 정원 `trail` 첫머리, 0416): 풀에 묻힌 돌담 — 언덕의 풀·물가의 부들·수관의 덩굴이 뒤섞여 자라고, 담 밑에
    /// 빈 흙 자리 셋. 사람은 없다(대화는 그림 위에서). 그리는 곳은 M7 `trail` — 지금은 `LOADED`에만.
    GardenBuried,
    /// 2장 B-8(바람 너머 `bridge` 끝, 0444): 줄다리 위의 황새 — 고개 너머 들판과 연기 한 줄, 다리 위를 지나는 두두의 날개
    /// 그림자. 다리 위에 사람은 없다(대화는 그림 위에서).
    BeyondBridge,
    /// 2장 B-2(바람 너머 `caught` 첫머리, 0486): 줄에 걸린 것들 — 바위 사이 줄에 씨앗·깃털·마른 잎이 주렁주렁, 그 사이에
    /// 줄에 감긴 작은 몸 셋. 첫 해설 한 줄만 그림 위에서, 여행자의 첫 말 전에 월드로.
    BeyondCaught,
    /// 2장 E-2 끝(맺음의 첫째 답 「아직 가 보지 못한 곳이 많잖아」, 0488): 다 자란 지도 — 나무 탁자 위에 펼친 포포의 손 지도,
    /// 마을에서 바람 고개까지 다 그려졌고 오른쪽 가장자리의 빈 종이에 작은 바람 한 줄과 꽃씨 하나.
    BeyondMap,
    /// 2장 E-2 끝(맺음의 둘째 답 「일단 집에. 다들 기다려」, 0490): 등불이 켜지는 마을 — 해 진 뒤 큰 나무 둘레의 둔덕 집들,
    /// 나무 가까운 등불부터 하나씩 켜지고 먼 둘은 아직 꺼져 있다. 오른쪽 길머리 문 너머에 손을 흔드는 작은 그림자 하나.
    EndingLanterns,
    /// 2장 E-2 끝(맺음의 셋째 답 「포포가 가고 싶은 데로」, 0490): 빈 종이의 첫 선 — 큰 나무 뿌리 사이, 등불 곁에서 포포가
    /// 빈 종이에 첫 선을 긋고 Naïl이 곁에서 들여다본다. 뿌리 곁에 새싹 하나.
    EndingFirstLine,
    /// 2장 C-7(수관 마을 `lift` 끝, 0484): 꼭대기에서 내려다본 숲 — 언덕이 저기, 물빛이 저기, 숲 한가운데 빛깔이 다른
    /// 둥근 터. 사람은 없다(대화는 그림 위에서), 구석에 까치 둥지 한 귀퉁이.
    CanopyTop,
    /// 2장 G-5(잊힌 정원 `handover`, 0485): 참나무 가지 위에서 한 날개로 자리를 부르는 토리와, 뿌리에 앉아 지도판에 받아
    /// 적는 라미. 지는 볕, 흩어진 쪽지.
    GardenHandover,
}

/// 그림 위에 떠다니는 것.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fx {
    /// 마른 잎이 떨어진다.
    Leaves,
    /// 굴 안 먼지(빛 속에서 천천히).
    Dust,
    /// 풀려난 실이 반짝이며 올라간다.
    Sparkles,
    /// 꽃잎이 떨어진다.
    Petals,
    /// 포자가 빛나며 떠오른다.
    Spores,
}

pub struct Spec {
    /// `assets/art/illust/<file>.png`
    pub file: &'static str,
    /// 패닝: 원본 px 기준 보이는 창의 왼쪽 위(시작, 끝)와 걸리는 시간.
    pub pan: (Vec2, Vec2),
    pub pan_secs: f32,
    pub fx: Fx,
}

impl Illust {
    pub const ALL: [Illust; 13] = [
        Illust::GreatTree,
        Illust::MotherBurrow,
        Illust::BoriFreed,
        Illust::MomoBloom,
        Illust::HalmaeDeep,
        Illust::LastBloom,
        Illust::Sprout,
        Illust::Molehill,
        Illust::DotoMemory,
        Illust::MomoDeep,
        Illust::KongiDoor,
        Illust::CloverCocoon,
        Illust::KongiBeyond,
    ];

    /// 불러오는 그림 전부(앨범 일러스트 칸 `ALL` + 실의 기억 그림). 텍스처는 이 순서로 둔다.
    pub const LOADED: [Illust; 29] = [
        Illust::GreatTree,
        Illust::MotherBurrow,
        Illust::BoriFreed,
        Illust::MomoBloom,
        Illust::HalmaeDeep,
        Illust::LastBloom,
        Illust::Sprout,
        Illust::Molehill,
        Illust::DotoMemory,
        Illust::MomoDeep,
        Illust::KongiDoor,
        Illust::CloverCocoon,
        Illust::KongiBeyond,
        Illust::MemForest,
        Illust::MemDrought,
        Illust::MemAlone,
        Illust::MemFirstSprout,
        Illust::MemDyedThread,
        Illust::RidgeTree,
        Illust::StorkNest,
        Illust::WaterGate,
        Illust::GardenBuried,
        Illust::BeyondBridge,
        Illust::CanopyTop,
        Illust::GardenHandover,
        Illust::BeyondCaught,
        Illust::BeyondMap,
        Illust::EndingLanterns,
        Illust::EndingFirstLine,
    ];

    /// 텍스처 칸 번호(`LOADED` 순서).
    pub fn index(self) -> usize {
        Self::LOADED.iter().position(|i| *i == self).unwrap_or(0)
    }

    pub fn spec(self) -> Spec {
        let still = (Vec2::ZERO, Vec2::ZERO);
        let (file, pan, pan_secs, fx) = match self {
            // 640×560: 하늘·나무에서 시작해 땅속 뿌리로 내려간다.
            Illust::GreatTree => (
                "great_tree",
                (Vec2::ZERO, vec2(0.0, 200.0)),
                9.0,
                Fx::Leaves,
            ),
            Illust::MotherBurrow => ("mother_burrow", still, 1.0, Fx::Dust),
            Illust::BoriFreed => ("bori_freed", still, 1.0, Fx::Sparkles),
            Illust::MomoBloom => ("momo_bloom", still, 1.0, Fx::Petals),
            // 704×360: 옆으로 천천히, 실이 모인 한가운데로.
            Illust::HalmaeDeep => (
                "halmae_deep",
                (Vec2::ZERO, vec2(64.0, 0.0)),
                12.0,
                Fx::Spores,
            ),
            // 640×440: 꽃 핀 가지에서 밑동으로.
            Illust::LastBloom => (
                "last_bloom",
                (Vec2::ZERO, vec2(0.0, 80.0)),
                10.0,
                Fx::Petals,
            ),
            Illust::Sprout => ("sprout", still, 1.0, Fx::Spores),
            Illust::Molehill => ("molehill", still, 1.0, Fx::Petals),
            Illust::DotoMemory => ("doto_memory", still, 1.0, Fx::Dust),
            Illust::MomoDeep => ("momo_deep", (Vec2::ZERO, vec2(64.0, 0.0)), 12.0, Fx::Spores),
            Illust::KongiDoor => ("kongi_door", still, 1.0, Fx::Dust),
            Illust::CloverCocoon => ("clover_cocoon", still, 1.0, Fx::Dust),
            Illust::KongiBeyond => ("kongi_beyond", still, 1.0, Fx::Dust),
            Illust::MemForest => ("mem_forest", still, 1.0, Fx::Sparkles),
            Illust::MemDrought => ("mem_drought", still, 1.0, Fx::Dust),
            Illust::MemAlone => ("mem_alone", still, 1.0, Fx::Spores),
            Illust::MemFirstSprout => ("mem_first_sprout", still, 1.0, Fx::Sparkles),
            Illust::MemDyedThread => ("mem_dyed_thread", still, 1.0, Fx::Leaves),
            Illust::RidgeTree => ("ridge_tree", still, 1.0, Fx::Leaves),
            Illust::StorkNest => ("stork_nest", still, 1.0, Fx::Leaves),
            Illust::WaterGate => ("water_gate", still, 1.0, Fx::Leaves),
            Illust::GardenBuried => ("garden_buried", still, 1.0, Fx::Spores),
            Illust::BeyondBridge => ("beyond_bridge", still, 1.0, Fx::Leaves),
            Illust::CanopyTop => ("canopy_top", still, 1.0, Fx::Leaves),
            Illust::GardenHandover => ("garden_handover", still, 1.0, Fx::Leaves),
            Illust::BeyondCaught => ("beyond_caught", still, 1.0, Fx::Leaves),
            Illust::BeyondMap => ("beyond_map", still, 1.0, Fx::Dust),
            Illust::EndingLanterns => ("ending_lanterns", still, 1.0, Fx::Spores),
            Illust::EndingFirstLine => ("ending_first_line", still, 1.0, Fx::Spores),
        };
        Spec {
            file,
            pan,
            pan_secs,
            fx,
        }
    }
}

/// 보이는 창의 왼쪽 위(원본 px, 정수). 부드럽게 출발해 부드럽게 멈춘다.
pub fn pan_at(spec: &Spec, t: f32) -> Vec2 {
    let k = (t / spec.pan_secs.max(0.01)).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    (spec.pan.0 + (spec.pan.1 - spec.pan.0) * k).round()
}

/// 입자 하나: 원본 px 위치(보이는 창 기준), 크기(원본 px), 색.
pub struct Particle {
    pub pos: Vec2,
    pub size: f32,
    pub color: Color,
}

fn hash(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// 시간 `t`의 입자들. 상태 없이 시간만으로 정한다(건너뛰기·되감기에도 같은 그림).
pub fn particles(fx: Fx, t: f32) -> Vec<Particle> {
    let (n, fall, sway, size, color) = match fx {
        Fx::Leaves => (14, 26.0, 18.0, 4.0, Color::new(0.62, 0.42, 0.24, 1.0)),
        Fx::Dust => (24, -4.0, 6.0, 2.0, Color::new(1.0, 0.92, 0.70, 0.55)),
        Fx::Sparkles => (22, -22.0, 8.0, 2.0, Color::new(0.86, 0.72, 1.0, 0.9)),
        Fx::Petals => (20, 22.0, 22.0, 4.0, Color::new(1.0, 0.80, 0.86, 1.0)),
        Fx::Spores => (26, -10.0, 10.0, 2.0, Color::new(0.88, 1.0, 0.86, 0.8)),
    };
    (0..n)
        .map(|i| {
            let speed = 0.6 + hash(i, 1) * 0.8;
            let x0 = hash(i, 2) * VIEW_W;
            let y0 = hash(i, 3) * VIEW_H;
            let ph = hash(i, 4) * std::f32::consts::TAU;
            let y = (y0 + fall * speed * t).rem_euclid(VIEW_H + 8.0) - 4.0;
            let x = (x0 + (t * 0.8 + ph).sin() * sway).rem_euclid(VIEW_W);
            // 깜빡임: 반짝이·포자·먼지는 숨 쉬듯.
            let a = match fx {
                Fx::Sparkles | Fx::Spores | Fx::Dust => {
                    color.a * (0.55 + 0.45 * (t * 2.0 + ph).sin())
                }
                _ => color.a,
            };
            Particle {
                pos: vec2(x.round(), y.round()),
                size: if hash(i, 5) > 0.7 { size } else { size / 2.0 },
                color: Color { a, ..color },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pan_starts_and_ends_on_whole_pixels() {
        let s = Illust::GreatTree.spec();
        assert_eq!(pan_at(&s, 0.0), s.pan.0);
        assert_eq!(pan_at(&s, s.pan_secs + 5.0), s.pan.1);
        let mid = pan_at(&s, s.pan_secs * 0.37);
        assert_eq!(mid, mid.round());
        assert!(mid.y > s.pan.0.y && mid.y < s.pan.1.y);
    }

    #[test]
    fn every_illustration_has_its_own_file_and_index() {
        for (i, il) in Illust::LOADED.iter().enumerate() {
            assert_eq!(il.index(), i);
            let f = il.spec().file;
            assert!(Illust::LOADED[..i].iter().all(|o| o.spec().file != f));
        }
        // 앨범 칸(ALL)은 LOADED의 앞부분 그대로(텍스처 칸 번호가 같다).
        assert_eq!(&Illust::LOADED[..Illust::ALL.len()], &Illust::ALL[..]);
    }

    #[test]
    fn particles_stay_on_the_picture() {
        for fx in [Fx::Leaves, Fx::Dust, Fx::Sparkles, Fx::Petals, Fx::Spores] {
            for t in [0.0, 1.3, 47.9] {
                for p in particles(fx, t) {
                    assert!(p.pos.x >= 0.0 && p.pos.x <= VIEW_W);
                    assert!(p.pos.y >= -4.0 && p.pos.y <= VIEW_H + 4.0);
                }
            }
        }
    }
}
