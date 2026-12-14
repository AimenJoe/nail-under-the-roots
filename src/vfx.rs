//! 팩 효과 그림(0346): 센 타·쓰러짐·받아치기·어질어질을 한 가지 흰 고리에서 떼어 낸다.
//!
//! 그림은 비공개 에셋 레포(`assets/vendor`, 0010)의 Super Pixel Effects Gigapack 무료판 — Will Tice / unTied Games
//! (크레딧 필수·AI 학습 금지·압축 내용 공개 배포 금지, `assets/LICENSES.md`). 팩의 `spritesheet.png`(칸 격자) 그대로 읽는다.
//! 없으면(팩 없이 빌드) 아무것도 그리지 않고 `draw`가 false — 부르는 쪽의 코드 효과(고리·불똥)는 늘 그대로 남는다.
//! 월드는 어느 효과인지(`Vfx`)만 알고, 그림은 여기서만 읽는다.

use macroquad::prelude::*;

/// 쓰러짐의 연기를 비춰 그리는 세기(0391).
const SMOKE_ALPHA: f32 = 0.45;
/// 받아치기 반짝 터짐의 비침(0394): 처음 두 칸이 꽉 찬 흰 원이라 맞선 두 몸을 다 덮었다.
const PARRY_ALPHA: f32 = 0.55;

/// 팩 폴더(assets 기준). 팩 압축 안의 경로 그대로.
const GIGA: &str = "vendor/gigapack/Super Pixel Effects Gigapack (Free Version)/spritesheet";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vfx {
    /// 마무리·강타·솟구치기의 충격(`directional_impact_001` 작은 판, 29×32 — 오른쪽을 향한다).
    Impact,
    /// 쓰러진 적에게서 피어오르는 연기(`directional_smoke_burst_001`, 20×32 — 위로).
    /// 팩 그대로는 속이 찬 흰 덩어리가 0.7초 — "가격시 먼지 나는게 너무 시야를 가리는데?"(사장 2026-12-12, 0391) →
    /// 반쯤 비치게(`alpha`), 더 빨리(0.47초).
    Smoke,
    /// 받아치기의 차가운 반짝 터짐(`round_sparkle_burst_001`, 32 — 드문 순간에만).
    Parry,
    /// 어질어질: 머리 위를 도는 별(`status_confused_001`, 22×23, 되풀이).
    Dizzy,
    /// 평타에 튀는 뿌리 진액(`directional_splatter_001`, 25×23 가는 방울 — 팩은 빨강, 읽을 때 보라로 바꾼다 `sap_color`).
    /// 처음엔 덩어리진 `_003`이었는데 "보라 먼지처럼 보이는데.. 좀 과한 느낌"(설문 2차) → 가는 방울 두 빛, 짧게.
    /// 빨강은 위험 예고 자리라(0197·0327) 그대로는 쓰지 않는다 — 사장 2026-12-08 "보라(뿌리 진액)로 바꾼 시안을 보고 싶다".
    Sap,
}

pub struct Spec {
    pub path: &'static str,
    /// 칸 크기·한 줄의 칸 수·칸 수.
    pub cell: f32,
    pub cols: u32,
    pub frames: u32,
    /// 초당 칸(팩은 15 — 짧고 센 타는 더 빨리).
    pub fps: f32,
}

impl Vfx {
    pub const ALL: [Vfx; 5] = [Vfx::Impact, Vfx::Smoke, Vfx::Parry, Vfx::Dizzy, Vfx::Sap];

    pub fn spec(self) -> Spec {
        match self {
            Vfx::Impact => Spec {
                path: "Impacts/directional_impact_001/directional_impact_001_small_blue",
                cell: 32.0,
                cols: 7,
                frames: 7,
                fps: 24.0,
            },
            Vfx::Smoke => Spec {
                path: "Smoke Bursts/directional_smoke_burst_001/directional_smoke_burst_001_small_white",
                cell: 32.0,
                cols: 21,
                frames: 21,
                // 30 → 45(0391): 피었다 흩어지는 데까지 0.7초 → 0.47초.
                fps: 45.0,
            },
            Vfx::Parry => Spec {
                path: "Magic Bursts/round_sparkle_burst_001/round_sparkle_burst_001_small_blue",
                cell: 32.0,
                cols: 14,
                // 앞 여덟 칸(터지는 고리)만, 빠르게 — 설문 3차 "패리 성공했을때의 효과는 과한듯"(14칸·0.58초 → 8칸·0.27초,
                // 남아 떠도는 반짝이 무리를 뺐다).
                frames: 8,
                fps: 30.0,
            },
            Vfx::Dizzy => Spec {
                path: "Fantasy Spells/status_confused_001/status_confused_001_small_yellow",
                cell: 24.0,
                cols: 5,
                frames: 16,
                fps: 15.0,
            },
            Vfx::Sap => Spec {
                path: "Splatters/directional_splatter_001/directional_splatter_001_small_red",
                cell: 32.0,
                cols: 8,
                frames: 8,
                fps: 30.0,
            },
        }
    }

    fn index(self) -> usize {
        match self {
            Vfx::Impact => 0,
            Vfx::Smoke => 1,
            Vfx::Parry => 2,
            Vfx::Dizzy => 3,
            Vfx::Sap => 4,
        }
    }

    /// 얼마나 비춰 그리나(0391). 쓰러짐의 연기와 받아치기 터짐(0394)만 반쯤 — 흰 덩어리가 곁의 몸과 바닥을 가렸다.
    pub fn alpha(self) -> f32 {
        match self {
            Vfx::Smoke => SMOKE_ALPHA,
            Vfx::Parry => PARRY_ALPHA,
            _ => 1.0,
        }
    }

    /// 한 번 다 도는 시간(초).
    pub fn dur(self) -> f32 {
        let s = self.spec();
        s.frames as f32 / s.fps
    }

    pub fn file(self) -> String {
        format!("{GIGA}/{}/spritesheet.png", self.spec().path)
    }
}

thread_local! {
    static SHEETS: std::cell::RefCell<[Option<Texture2D>; 5]> = const { std::cell::RefCell::new([None, None, None, None, None]) };
}

/// 시작할 때 받는 파일(`Art::files`에 더한다).
pub fn files() -> Vec<String> {
    Vfx::ALL.iter().map(|v| v.file()).collect()
}

/// 팩의 빨간 진액 네 빛(어두움 → 밝음)을 뿌리 진액 보라 네 빛으로(밝기 차례는 그대로). 가운데 빛은 실 보라 `world::THREAD`.
pub fn sap_color(c: Color) -> Color {
    if c.a <= 0.0 {
        return c;
    }
    let l = 0.30 * c.r + 0.59 * c.g + 0.11 * c.b;
    // 팩의 네 빛은 밝기 0.37·0.53·0.71·0.86쯤 — 그 사이에서 끊는다.
    let (r, g, b) = if l < 0.45 {
        (110, 52, 150)
    } else if l < 0.62 {
        (173, 115, 235)
    } else if l < 0.79 {
        (206, 170, 245)
    } else {
        (236, 222, 252)
    };
    Color::from_rgba(r, g, b, (c.a * 255.0) as u8)
}

pub async fn load() {
    for v in Vfx::ALL {
        let t = match crate::loading::image(&v.file()).await {
            Ok(mut img) => {
                if v == Vfx::Sap {
                    for y in 0..img.height as u32 {
                        for x in 0..img.width as u32 {
                            let c = img.get_pixel(x, y);
                            img.set_pixel(x, y, sap_color(c));
                        }
                    }
                }
                let t = Texture2D::from_image(&img);
                t.set_filter(FilterMode::Nearest);
                Some(t)
            }
            Err(_) => None,
        };
        SHEETS.with(|s| s.borrow_mut()[v.index()] = t);
    }
}

/// 그림을 읽었나(시험·개발 화면).
#[allow(dead_code)]
pub fn loaded(v: Vfx) -> bool {
    SHEETS.with(|s| s.borrow()[v.index()].is_some())
}

/// `t`초째 칸을 칸 한가운데가 `c`에 오게 그린다. `turn`은 시계 방향 4분의 1 바퀴 수(도트가 깨지지 않게 직각만),
/// `flip`은 좌우 뒤집기, `looped`면 되풀이. 그림이 없으면 false.
pub fn draw(v: Vfx, t: f32, c: Vec2, turn: u8, flip: bool, looped: bool, tint: Color) -> bool {
    SHEETS.with(|s| {
        let s = s.borrow();
        let Some(tex) = s[v.index()].as_ref() else {
            return false;
        };
        let sp = v.spec();
        let mut k = (t.max(0.0) * sp.fps) as u32;
        k = if looped {
            k % sp.frames
        } else {
            k.min(sp.frames - 1)
        };
        let src = Rect::new(
            (k % sp.cols) as f32 * sp.cell,
            (k / sp.cols) as f32 * sp.cell,
            sp.cell,
            sp.cell,
        );
        let half = (sp.cell / 2.0).floor();
        draw_texture_ex(
            tex,
            c.x.round() - half,
            c.y.round() - half,
            tint,
            DrawTextureParams {
                source: Some(src),
                rotation: f32::from(turn % 4) * std::f32::consts::FRAC_PI_2,
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 충격 그림(Impact)의 터지는 면(점 동그라미)이 칸 가운데에서 화살 쪽으로 떨어진 거리(px, 32px 칸의 x≈27 — 0400).
pub const IMPACT_FRONT: f32 = 11.0;

/// 방향을 직각 넷 중 가까운 것으로(오른쪽 0, 아래 1, 왼쪽 2, 위 3 — 시계 방향 4분의 1 바퀴 수).
pub fn quarter(dir: Vec2) -> u8 {
    if dir.x.abs() >= dir.y.abs() {
        if dir.x >= 0.0 {
            0
        } else {
            2
        }
    } else if dir.y >= 0.0 {
        1
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_turns_follow_the_push() {
        assert_eq!(quarter(vec2(1.0, 0.2)), 0);
        assert_eq!(quarter(vec2(0.1, 1.0)), 1);
        assert_eq!(quarter(vec2(-1.0, 0.3)), 2);
        assert_eq!(quarter(vec2(0.0, -1.0)), 3);
    }

    /// 진액은 빨강이 남지 않는다(빨강은 위험 예고 자리, 0346): 팩의 네 빛이 모두 보라 쪽(파랑 ≥ 빨강)으로, 밝기 차례는 그대로.
    #[test]
    fn sap_is_never_red() {
        let pack = [
            (212, 42, 65),
            (252, 88, 66),
            (252, 156, 126),
            (253, 205, 190),
        ];
        let mut last = -1.0;
        for (r, g, b) in pack {
            let c = sap_color(Color::from_rgba(r, g, b, 255));
            assert!(c.b >= c.r, "{c:?}");
            let l = 0.30 * c.r + 0.59 * c.g + 0.11 * c.b;
            assert!(l > last);
            last = l;
        }
    }

    /// 효과 그림은 캐릭터(키 23px)보다 크지 않게 — 32px 칸까지, 그보다 큰 것은 줄이지 않고 쓰지 않는다(0346).
    #[test]
    fn effect_cells_stay_small() {
        for v in Vfx::ALL {
            let s = v.spec();
            assert!(s.cell <= 32.0, "{v:?}");
            assert!(s.frames > 0 && s.cols > 0 && s.fps > 0.0);
            assert!(v.dur() <= 1.2, "{v:?} {}", v.dur());
        }
    }

    /// 쓰러짐의 연기는 둘레를 가리지 않는다(0391): 반쯤 비치고, 반 초 안에 흩어진다.
    /// 받아치기 터짐도 반쯤 비친다(0394). 다른 그림은 그대로 짙다.
    #[test]
    fn kill_smoke_is_see_through_and_short() {
        assert!(Vfx::Smoke.alpha() <= 0.5);
        assert!(Vfx::Smoke.dur() <= 0.5, "{}", Vfx::Smoke.dur());
        assert!(Vfx::Parry.alpha() <= 0.6);
        for v in [Vfx::Impact, Vfx::Dizzy, Vfx::Sap] {
            assert_eq!(v.alpha(), 1.0, "{v:?}");
        }
    }
}
