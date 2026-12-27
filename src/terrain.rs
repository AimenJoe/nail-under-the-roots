//! 지도 굽기(docs/decisions/0062): 격자 지도(필드·마을·쉼터·던전)를 장소가 바뀔 때 한 장의 그림(월드 1px = 1px)으로 굽는다.
//!
//! 충돌은 그대로 16px 칸이다. 그림만 칸에서 벗어난다.
//! - 벽 윤곽: 칸 가운데 값(벽 1, 바닥 0)을 겹선형으로 잇고 잡음을 더해 0.5에서 자른다. 곧은 벽은 칸 경계를 따라 물결치고,
//!   모서리는 둥글어진다. 바닥 칸 가운데는 늘 바닥이라 걷는 곳을 가리지 않는다.
//! - 3/4 벼랑: 벽 아래쪽 16px(바로 아래가 바닥)은 흙 앞면, 그 위는 윗면(덤불·뿌리·돌).
//! - 바닥: 큰 잡음 띠(밝고 어두운 풀), 반대 재질 얼룩(흙·이끼), 던전은 문에서 방 가운데로 난 흙길.
//! - 그늘: 벼랑 앞면 아래로 몇 px, 옆벽 곁 1~2px.
//! - 장식: 칸 해시 + 저주파 밀도(무리 지어 핀 꽃, 비어 있는 풀밭).
//!
//! 잠긴 문·출구·저장 지점처럼 바뀌는 칸은 굽지 않고 매 프레임 위에 그린다(바닥으로 굽는다).

use macroquad::prelude::*;

use crate::biome::{self, Biome, Decor};
use crate::map::{Cell, Grid};

const T: i32 = 16;
/// 벼랑 앞면 높이(px). 예전 그림의 벽 앞면 한 칸과 같다.
const FACE: u16 = 16;

type Rgb = (u8, u8, u8);

struct Palette {
    floor: [Rgb; 4],
    soil: [Rgb; 3],
    /// 반대 재질 얼룩이 흙인가(아니면 이끼).
    patch_is_soil: bool,
    patch_at: f32,
    path: [Rgb; 2],
    top: [Rgb; 4],
    face: [Rgb; 4],
    roots_on_face: f32,
    roots_on_top: bool,
    stone_top: bool,
}

const OUT: Rgb = (43, 29, 42);
/// 벼랑 처마 아래의 옅은 선·옆면에 박힌 돌(밝은 윗면·그늘), 0344.
const OUT_SOFT: Rgb = (74, 52, 40);
const STONE: [Rgb; 2] = [(176, 170, 156), (120, 114, 106)];
const ROOT: [Rgb; 2] = [(170, 130, 92), (120, 86, 60)];

fn palette(b: Biome) -> Palette {
    let grass = [
        (96, 156, 80),
        (112, 172, 88),
        (82, 138, 72),
        (136, 192, 100),
    ];
    let soil = [(150, 110, 78), (128, 92, 64), (172, 132, 94)];
    let face = [(118, 84, 62), (98, 70, 52), (142, 104, 74), (78, 56, 44)];
    match b {
        Biome::Meadow => Palette {
            floor: grass,
            soil,
            patch_is_soil: true,
            patch_at: 0.75,
            path: [(166, 128, 90), (146, 108, 76)],
            top: [(62, 112, 62), (80, 136, 72), (46, 86, 52), (106, 162, 90)],
            face,
            roots_on_face: 0.12,
            roots_on_top: false,
            stone_top: false,
        },
        Biome::Roots => Palette {
            floor: grass,
            soil,
            patch_is_soil: true,
            patch_at: 0.66,
            path: [(160, 120, 86), (138, 100, 70)],
            top: [(70, 104, 62), (88, 124, 70), (54, 80, 52), (108, 142, 82)],
            face,
            roots_on_face: 0.45,
            roots_on_top: true,
            stone_top: false,
        },
        Biome::Deep => Palette {
            floor: [(128, 94, 70), (140, 104, 78), (110, 80, 60), (156, 118, 88)],
            soil: [(74, 112, 80), (60, 94, 68), (92, 132, 92)],
            patch_is_soil: false,
            patch_at: 0.66,
            path: [(150, 116, 86), (128, 96, 70)],
            top: [
                (96, 90, 104),
                (114, 108, 120),
                (72, 66, 80),
                (136, 130, 140),
            ],
            face,
            roots_on_face: 0.7,
            roots_on_top: true,
            stone_top: true,
        },
        // 흰 실 굴(0165): 보랏빛 흙 위에 흰 실 얼룩(얼룩이 흙이 아니라 실), 연보라 돌 윗면에 뿌리.
        Biome::Silk => Palette {
            floor: [
                (118, 92, 106),
                (130, 104, 118),
                (100, 78, 92),
                (146, 118, 132),
            ],
            soil: [(226, 218, 236), (206, 196, 222), (240, 236, 246)],
            patch_is_soil: false,
            patch_at: 0.60,
            path: [(160, 136, 160), (138, 114, 140)],
            top: [
                (132, 118, 150),
                (150, 138, 168),
                (104, 92, 122),
                (176, 166, 192),
            ],
            face,
            roots_on_face: 0.5,
            roots_on_top: true,
            stone_top: true,
        },
        // 물길 굴(0275): 젖은 청회색 돌 바닥에 청록 이끼 얼룩, 물에 닳은 둥근 돌 윗면. 뿌리는 적게(물이 깎았다).
        Biome::Water => Palette {
            floor: [
                (92, 102, 112),
                (104, 116, 126),
                (80, 90, 100),
                (120, 132, 142),
            ],
            soil: [(64, 108, 98), (54, 92, 86), (82, 124, 110)],
            patch_is_soil: false,
            patch_at: 0.62,
            path: [(128, 140, 148), (110, 122, 132)],
            top: [
                (88, 104, 118),
                (106, 122, 136),
                (68, 82, 96),
                (128, 144, 156),
            ],
            // 벼랑도 흙빛이 아니라 젖은 돌빛.
            face: [(86, 94, 106), (72, 80, 92), (102, 112, 124), (58, 64, 76)],
            roots_on_face: 0.3,
            roots_on_top: false,
            stone_top: true,
        },
        // 나무 속 굴(0456): 갉아 낸 속나무 바닥(밝은 나뭇결)에 짙은 송진 얼룩, 벽 윗면은 껍질빛(줄기 속 `BARK_GRAIN` 결),
        // 옆면은 속나무 결. 굵은 뿌리 대신 덩굴뿌리가 조금.
        Biome::Wood => Palette {
            floor: [
                (176, 132, 90),
                (188, 144, 100),
                (160, 118, 80),
                (204, 162, 116),
            ],
            soil: [(122, 84, 54), (106, 72, 46), (138, 98, 64)],
            patch_is_soil: false,
            patch_at: 0.64,
            path: [(196, 156, 110), (174, 134, 92)],
            top: [(118, 88, 64), (134, 102, 74), (98, 72, 54), (152, 118, 86)],
            face: [(140, 100, 66), (118, 84, 56), (164, 122, 82), (96, 66, 44)],
            roots_on_face: 0.25,
            roots_on_top: false,
            stone_top: false,
        },
        // 돌담 굴(0461): 다져진 흙 바닥에 이끼 얼룩, 벽 윗면은 이끼 낀 잿빛 쌓은 돌, 옆면도 돌빛 — 뿌리는 돌 틈으로 조금.
        Biome::Wall => Palette {
            floor: [
                (138, 120, 96),
                (150, 132, 106),
                (124, 108, 86),
                (164, 146, 118),
            ],
            soil: [(96, 128, 78), (82, 112, 68), (112, 142, 90)],
            patch_is_soil: false,
            patch_at: 0.66,
            path: [(170, 154, 128), (150, 134, 110)],
            top: [
                (128, 132, 120),
                (146, 150, 136),
                (104, 110, 100),
                (110, 140, 92),
            ],
            face: [(118, 116, 106), (98, 96, 88), (140, 138, 126), (78, 76, 70)],
            roots_on_face: 0.2,
            roots_on_top: false,
            stone_top: true,
        },
    }
}

fn hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn rnd(x: i32, y: i32, salt: u32) -> f32 {
    (hash(x, y, salt) & 0xFFFF) as f32 / 65536.0
}

/// 값 잡음(0..1): 격자 `scale` px마다 무작위 값, 사이는 부드럽게.
fn vnoise(x: f32, y: f32, scale: f32, salt: u32) -> f32 {
    let (u, v) = (x / scale, y / scale);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let (fu, fv) = (u - i as f32, v - j as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (su, sv) = (s(fu), s(fv));
    let a = rnd(i, j, salt);
    let b = rnd(i + 1, j, salt);
    let c = rnd(i, j + 1, salt);
    let d = rnd(i + 1, j + 1, salt);
    let top = a + (b - a) * su;
    let bot = c + (d - c) * su;
    top + (bot - top) * sv
}

/// 주기 `period` px로 되풀이되는 값 잡음(먼 벽을 채우는 무늬가 이음새 없이 이어지게). period는 scale의 배수.
fn vnoise_wrap(x: f32, y: f32, scale: f32, salt: u32, period: i32) -> f32 {
    let n = period / scale as i32;
    let (u, v) = (x / scale, y / scale);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let (fu, fv) = (u - i as f32, v - j as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (su, sv) = (s(fu), s(fv));
    let r = |a: i32, b: i32| rnd(a.rem_euclid(n), b.rem_euclid(n), salt);
    let top = r(i, j) + (r(i + 1, j) - r(i, j)) * su;
    let bot = r(i, j + 1) + (r(i + 1, j + 1) - r(i, j + 1)) * su;
    top + (bot - top) * sv
}

/// 먼 벽(둘레에 바닥이 없는 칸)을 채우는 64×64 무늬: 윗면과 같은 덤불·돌을 테두리 없이.
const PAT: i32 = 64;
/// 지도 밖을 메우는 흙(먼 벽 무늬 한 장, `PAT`px 정사각 — 월드 좌표에 맞춰 깔면 지도 안의 먼 벽과 이어진다).
/// 시야가 방보다 넓을 때 방 밖이 빈 색이 아니라 굴의 흙으로 보이게. `bark`(나무 속, 0384)면 속나무 무늬.
pub fn outside_tile(b: Biome, bark: bool) -> Image {
    let mut img = Image::gen_image_color(PAT as u16, PAT as u16, BLACK);
    let pat = if bark {
        heartwood_pattern()
    } else {
        far_pattern(&palette(b))
    };
    for (i, c) in pat.into_iter().enumerate() {
        let [r, g, bl, a] = tint_px(c, b.wall_tint());
        img.set_pixel(
            i as u32 % PAT as u32,
            i as u32 / PAT as u32,
            Color::from_rgba(r, g, bl, a),
        );
    }
    img
}
pub const OUTSIDE_TILE: f32 = PAT as f32;

/// 먼 벽의 속나무 무늬(줄기 속, 0384): `heartwood_px`의 나이테·얼룩을 이음매 없는 한 장으로.
fn heartwood_pattern() -> Vec<Rgb> {
    let mut out = Vec::with_capacity((PAT * PAT) as usize);
    for y in 0..PAT {
        for x in 0..PAT {
            let (xf, yf) = (x as f32, y as f32);
            let v = vnoise_wrap(xf, yf, 16.0, 71, PAT) * 9.0;
            let ring = (v - v.floor() - 0.5).abs();
            let k = vnoise_wrap(xf, yf, 8.0, 72, PAT);
            out.push(if ring < 0.05 {
                HEART_RING
            } else if k < 0.38 {
                HEART[0]
            } else if k < 0.7 {
                HEART[1]
            } else {
                HEART[2]
            });
        }
    }
    out
}

fn far_pattern(p: &Palette) -> Vec<Rgb> {
    let mut out = Vec::with_capacity((PAT * PAT) as usize);
    for y in 0..PAT {
        for x in 0..PAT {
            let (xf, yf) = (x as f32, y as f32);
            let c = if p.stone_top {
                let q = vnoise_wrap(xf, yf, 8.0, 42, PAT);
                let crack = (vnoise_wrap(xf, yf, 16.0, 43, PAT) - 0.5).abs() < 0.02;
                if crack {
                    p.top[2]
                } else if q > 0.6 {
                    p.top[1]
                } else {
                    p.top[0]
                }
            } else {
                let q = vnoise_wrap(xf, yf, 4.0, 45, PAT);
                let q2 = vnoise_wrap(xf + 2.0, yf + 2.0, 4.0, 45, PAT);
                let shade = q - q2;
                if shade > 0.09 {
                    p.top[3]
                } else if shade < -0.09 {
                    p.top[2]
                } else if q > 0.55 {
                    p.top[1]
                } else {
                    p.top[0]
                }
            };
            out.push(c);
        }
    }
    out
}

fn solid_cell(g: &Grid, cx: i32, cy: i32) -> bool {
    g.get_i(cx, cy) == Cell::Wall
}

/// 칸마다 바닥의 평균색(구운 그림에서 잰다, 0327): 공격 예고의 잉크를 그 자리 바닥의 보색으로 고를 때 쓴다.
/// 벽 칸은 `None` — 장소 전체 바닥의 평균 `mean`으로 메운다.
pub struct FloorMap {
    w: usize,
    h: usize,
    cells: Vec<Option<Color>>,
    pub mean: Color,
}

impl FloorMap {
    pub fn of(img: &Image, g: &Grid, b: Biome) -> Self {
        let iw = img.width as usize;
        let mut cells = Vec::with_capacity(g.w * g.h);
        let mut sum = [0.0f32; 3];
        let mut n = 0.0;
        for cy in 0..g.h {
            for cx in 0..g.w {
                if solid_cell(g, cx as i32, cy as i32) {
                    cells.push(None);
                    continue;
                }
                let mut c = [0.0f32; 3];
                for y in cy * T as usize..(cy + 1) * T as usize {
                    for x in cx * T as usize..(cx + 1) * T as usize {
                        let i = (y * iw + x) * 4;
                        for (k, v) in c.iter_mut().enumerate() {
                            *v += img.bytes[i + k] as f32;
                        }
                    }
                }
                let px = (T * T) as f32 * 255.0;
                let col = Color::new(c[0] / px, c[1] / px, c[2] / px, 1.0);
                for (k, v) in sum.iter_mut().enumerate() {
                    *v += c[k] / px;
                }
                n += 1.0;
                cells.push(Some(col));
            }
        }
        let mean = if n > 0.0 {
            Color::new(sum[0] / n, sum[1] / n, sum[2] / n, 1.0)
        } else {
            floor_mean(b)
        };
        Self {
            w: g.w,
            h: g.h,
            cells,
            mean,
        }
    }

    /// 월드 좌표의 바닥색(벽·지도 밖이면 장소 평균).
    pub fn at(&self, p: Vec2) -> Color {
        let (cx, cy) = ((p.x / T as f32).floor(), (p.y / T as f32).floor());
        if cx < 0.0 || cy < 0.0 || cx as usize >= self.w || cy as usize >= self.h {
            return self.mean;
        }
        self.cells[cy as usize * self.w + cx as usize].unwrap_or(self.mean)
    }
}

/// 지대 바닥의 대표색(구운 그림이 없을 때 — 격자 없는 방): 색표 바닥 넷의 평균 × 바닥 색조.
pub fn floor_mean(b: Biome) -> Color {
    let pal = palette(b);
    let t = b.floor_tint();
    let avg = |k: fn(&Rgb) -> u8| pal.floor.iter().map(|c| k(c) as f32).sum::<f32>() / 4.0 / 255.0;
    Color::new(
        avg(|c| c.0) * t.r,
        avg(|c| c.1) * t.g,
        avg(|c| c.2) * t.b,
        1.0,
    )
}

/// 지도가 바뀌었는지 알기 위한 열쇠. 매 프레임 나오는 칸(문·출구·저장 지점)은 바닥으로 셈한다.
pub fn key(g: &Grid, b: Biome, paths: &[(Vec2, Vec2)]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    };
    eat(g.w as u64);
    eat(g.h as u64);
    eat(b as u64);
    eat(g.wall_key());
    for (a, c) in paths {
        eat(a.x as u64 ^ ((a.y as u64) << 16) ^ ((c.x as u64) << 32) ^ ((c.y as u64) << 48));
    }
    h
}

/// 싸우는 바닥을 조용하게(0346 — 0345의 "차분한 들판"을 1장 굴에): 바닥이 바쁘면 적과 공격 예고가 묻힌다.
/// 길의 굴·가장 깊은 곳만(`Baker::in_den`). 마을·쉼터·필드는 그대로(`LOUD`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Calm {
    /// 바닥 잔 점(1px 밝고 어두운 풀)의 몫.
    pub speck: f32,
    /// 반대 재질 얼룩 안의 잔 점(흙·이끼·실의 결)의 몫.
    pub grain: f32,
    /// 얼룩 모양에 섞는 잔 잡음의 몫 — 작을수록 가장자리가 덜 들쭉날쭉하다.
    pub ragged: f32,
    /// 장식을 여섯에 몇 남기나: 빛나는 버섯(길잡이), 그 밖(꽃·풀포기·조약돌·뿌리·이끼).
    pub glow: u32,
    pub bits: u32,
    /// 꽃 둘레에 더 피는 송이의 최대(0이면 무리 없이 한 포기).
    pub cluster: u32,
}

/// 흰 실 굴 바닥에 실 그물을 굽는 칸의 몫과 진하기(0346 — 아홉 장 중 가장 밋밋하던 바닥).
const WEB_FLOOR_CHANCE: f32 = 0.10;
/// 설문 3차 "느려지는 녀석이랑 느려지지 않는 녀석이랑 구분이 필요한가?" → 0.40에서 0.28로 — 얼룩으로만 읽히게(걸리는 그물은 밝고 반짝인다).
const WEB_FLOOR_A: f32 = 0.28;

/// 예전 그대로(마을·쉼터·필드).
pub const LOUD: Calm = Calm {
    speck: 1.0,
    grain: 1.0,
    ragged: 0.25,
    glow: 6,
    bits: 6,
    cluster: 2,
};

/// 지대마다 굴 바닥의 조용함. 빛나는 버섯은 어두운 지대일수록 많이 남긴다(길잡이, 0095).
pub fn calm(b: Biome, den: bool) -> Calm {
    if !den {
        return LOUD;
    }
    let base = Calm {
        speck: 0.35,
        grain: 0.4,
        ragged: 0.12,
        glow: 2,
        bits: 2,
        cluster: 1,
    };
    match b {
        Biome::Meadow | Biome::Roots | Biome::Water | Biome::Wood | Biome::Wall => base,
        Biome::Deep => Calm { glow: 3, ..base },
        // 흰 실 굴은 바닥 무늬를 실 그물이 맡는다(0346 2) — 얼룩의 결은 더 줄인다.
        Biome::Silk => Calm {
            grain: 0.25,
            ragged: 0.08,
            ..base
        },
    }
}

/// 칸의 장식(해시 + 무리 밀도). 굽기와 어둠 뒤 다시 그리기(빛나는 버섯)가 같은 것을 쓴다. (장식, 칸 안 x·y 어긋남)
/// `den`이면 `calm`대로 덜어 낸다(0346).
pub fn decor_at(b: Biome, cx: i32, cy: i32, den: bool) -> Option<(Decor, f32, f32)> {
    let (roll, pick) = biome::hash01(cx, cy, 7);
    // 무리: 저주파 밀도 0.15~1.85배(꽃밭·빈 풀밭).
    let dens = 0.15 + 1.7 * vnoise(cx as f32, cy as f32, 4.5, 77);
    let d = b.decor((roll / dens).min(0.999), pick)?;
    let c = calm(b, den);
    let keep = if d == Decor::Mushroom { c.glow } else { c.bits };
    if hash(cx, cy, 93) % 6 >= keep {
        return None;
    }
    let ox = ((pick >> 4) % 9) as f32 - 4.0;
    let oy = ((pick >> 8) % 7) as f32 - 3.0;
    Some((d, ox, oy))
}

/// 바탕 들꽃 시트의 칸(`assets/art/plants.png` 1줄, `tools/art/plants_cc0.py`의 `WILD`와 같은 수·크기).
pub const WILD_PLANTS: u32 = 16;
const WILD_W: u16 = 12;
const WILD_H: u16 = 24;
const WILD_Y: u16 = 16;

/// 장식 타일의 칸(tiles.png). render.rs의 decor_src와 같은 표.
pub fn decor_cell(d: Decor) -> (u32, u32) {
    match d {
        Decor::FlowerWhite => (4, 0),
        Decor::FlowerYellow => (5, 0),
        Decor::FlowerPink => (6, 0),
        Decor::Tuft => (7, 0),
        Decor::Pebble => (3, 1),
        Decor::Mushroom => (4, 1),
        Decor::RootVine => (5, 1),
        Decor::Moss => (6, 1),
    }
}

/// 던전 흙길: 문턱 → 가운데 십자 길 → 방 가운데. (시작, 끝) 월드 px. 문이 변 가운데가 아니면(0317) 십자 길에서 한 번 꺾는다.
pub fn dungeon_paths(d: &crate::dungeon::Dungeon) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    for r in &d.rooms {
        // 통로 방(0318)은 굽은 길을 따라.
        if !r.trail.is_empty() {
            out.extend(r.trail.windows(2).map(|w| (w[0], w[1])));
            continue;
        }
        let c = r.rect().center() + vec2(0.0, 8.0);
        for (i, linked) in r.links.iter().enumerate() {
            if !*linked {
                continue;
            }
            let door = r.door_pos(i);
            // 가운데 문은 예전 그대로 곧게.
            if r.gates[i] == crate::dungeon::Gate::mid(i) {
                out.push((door, c));
                continue;
            }
            let bend = if i.is_multiple_of(2) {
                vec2(door.x, c.y)
            } else {
                vec2(c.x, door.y)
            };
            out.push((door, bend));
            out.push((bend, c));
        }
    }
    out
}

/// 1px마다 벽인가(그림의 모양). 칸 가운데 값을 겹선형으로 잇고 잡음을 더해 0.5에서 자른다.
/// 잡음 폭(±0.23)이 0.5보다 작아 칸 가운데는 늘 제 칸 쪽이다.
#[cfg(test)]
fn shape(g: &Grid) -> Vec<bool> {
    let w = g.w as i32 * T;
    let uniform = shape_uniform(g);
    let mut solid = vec![false; (w * g.h as i32 * T) as usize];
    for y in 0..g.h as i32 * T {
        shape_row(g, &uniform, &[], y, &mut solid);
    }
    solid
}

/// 칸마다: 둘레 3×3 칸이 다 같으면(경계가 없으면) 그 값, 아니면 None(1px마다 잰다).
fn shape_uniform(g: &Grid) -> Vec<Option<bool>> {
    (0..g.h as i32)
        .flat_map(|cy| (0..g.w as i32).map(move |cx| (cx, cy)))
        .map(|(cx, cy)| {
            let me = solid_cell(g, cx, cy);
            let same = (-1..=1).all(|dy| (-1..=1).all(|dx| solid_cell(g, cx + dx, cy + dy) == me));
            same.then_some(me)
        })
        .collect()
}

/// 모양 한 줄(y).
fn shape_row(g: &Grid, uniform: &[Option<bool>], side: &[bool], y: i32, solid: &mut [bool]) {
    let w = g.w as i32 * T;
    for x in 0..w {
        let (cx, cy) = (x / T, y / T);
        let i = (y * w + x) as usize;
        // 단의 옆면(팩 무늬 벼랑): 옆면 칸은 칸 그대로 벽, 옆면 칸만 곁에 둔 바닥 칸은 칸 그대로 바닥 — 곧은 띠.
        if !side.is_empty() {
            // 지도 밖은 옆면이 아니다(막힌 칸) — 가장자리 칸이 바닥·물이어도 밖을 읽지 않는다(0365: 배 지도는 좌우 끝이 물 칸이라
            // 여기서 지도 밖 번호를 읽어 웹 빌드가 멈췄다. 전에는 "지역 지도의 맨 아래 줄은 벽"으로 피해 갔다).
            let is_side = |cx: i32, cy: i32| {
                (0..g.w as i32).contains(&cx)
                    && (0..g.h as i32).contains(&cy)
                    && side[cy as usize * g.w + cx as usize]
            };
            if is_side(cx, cy) {
                solid[i] = true;
                continue;
            }
            let only_sides = !solid_cell(g, cx, cy)
                && (-1..=1).all(|dy| {
                    (-1..=1).all(|dx| {
                        let (nx, ny) = (cx + dx, cy + dy);
                        !solid_cell(g, nx, ny) || is_side(nx, ny)
                    })
                });
            if only_sides {
                solid[i] = false;
                continue;
            }
        }
        if let Some(me) = uniform[cy as usize * g.w + cx as usize] {
            solid[i] = me;
            continue;
        }
        let u = (x as f32 + 0.5) / T as f32 - 0.5;
        let v = (y as f32 + 0.5) / T as f32 - 0.5;
        let (ci, cj) = (u.floor() as i32, v.floor() as i32);
        let (fu, fv) = (u - ci as f32, v - cj as f32);
        let s = |cx: i32, cy: i32| f32::from(u8::from(solid_cell(g, cx, cy)));
        let top = s(ci, cj) + (s(ci + 1, cj) - s(ci, cj)) * fu;
        let bot = s(ci, cj + 1) + (s(ci + 1, cj + 1) - s(ci, cj + 1)) * fu;
        let f = top + (bot - top) * fv;
        let n = (vnoise(x as f32, y as f32, 9.0, 1) - 0.5) * 0.34
            + (vnoise(x as f32, y as f32, 3.5, 2) - 0.5) * 0.12;
        solid[i] = f + n > 0.5;
    }
}

/// 굽기. `tiles`가 있으면 장식을 찍는다(시험에서는 없이). 한 번에 끝까지 굽는다(시험용, 게임은 `Baker`로 나눠 굽는다).
#[cfg(test)]
pub fn bake(
    g: &Grid,
    b: Biome,
    paths: &[(Vec2, Vec2)],
    tiles: Option<&Image>,
    sunny: Option<&Image>,
) -> Image {
    let mut k = Baker::new(g, b, paths, &[]);
    k.step(tiles, sunny, &mut || false);
    k.finish()
}

/// 벼랑 앞면의 그림(2장 높낮이 시안, 사장 2026-12-07 "높낮이는 에셋을 이용해서 구현할 수도 있는 거고").
/// `Sunny`·`SunnyRaw`는 굽는 동안 Sunnyside 타일셋에서 무늬를 읽는다(흙 옆면 물결 줄·끝의 빗금·풀 끝 붉은 입술) —
/// 팩 그림은 레포 밖이라 점을 코드에 옮겨 적지 않는다. 팩이 없으면 `Drawn`으로 굽는다.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cliff {
    /// 지금까지의 코드 그림(1장 모든 곳).
    #[default]
    Drawn,
    /// 무늬는 팩, 색은 이 지대의 팔레트(풀·흙)로 옮긴다.
    Sunny,
    /// 팩 색 그대로(밝은 주황 흙·붉은 입술).
    SunnyRaw,
    /// 2장 들판(0380): 벼랑 앞면은 코드 그림(둥근 끝·고르지 않은 입술 — 지도의 굽은 벼랑을 따라간다), 바닥은 팩 벼랑의
    /// 들판처럼 차분하게(0345). 사장 2026-12-10 "높낮이 벼랑은 불규칙한 곡면이 있어서 그런지 옛 그림이 더 괜찮아 보임" —
    /// 팩 무늬는 곧은 띠라 굽은 벼랑의 끝이 잘려 보였다.
    Wild,
}

impl Cliff {
    /// 앞면을 팩 무늬로 굽나.
    fn pack_faces(self) -> bool {
        matches!(self, Cliff::Sunny | Cliff::SunnyRaw)
    }
}

/// 팩 타일셋의 칸(16px 칸 번호): 흙 옆면 가운데·왼끝·오른끝. 처마·잔뿌리·돌·명암은 굽기가 얹는다(0344).
const CLIFF_FACE: (u32, u32) = (2, 31);
const CLIFF_FACE_L: (u32, u32) = (1, 31);
const CLIFF_FACE_R: (u32, u32) = (3, 31);

/// 단의 옆면 칸: 위·아래가 다 바닥인 벽 칸(한 칸 두께의 옆면). 바깥 큰 벽은 아니다.
fn side_cells(g: &Grid) -> Vec<bool> {
    (0..g.h as i32)
        .flat_map(|cy| (0..g.w as i32).map(move |cx| (cx, cy)))
        .map(|(cx, cy)| {
            solid_cell(g, cx, cy) && !solid_cell(g, cx, cy - 1) && !solid_cell(g, cx, cy + 1)
        })
        .collect()
}

fn sheet_px(img: &Image, (tx, ty): (u32, u32), x: i32, y: i32) -> [u8; 4] {
    let (px, py) = (tx as i32 * T + x, ty as i32 * T + y);
    let i = (py as usize * img.width() + px as usize) * 4;
    img.bytes
        .get(i..i + 4)
        .map_or([0; 4], |b| [b[0], b[1], b[2], b[3]])
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |u: u8, v: u8| (u as f32 + (v as f32 - u as f32) * t) as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// 팩의 흙 옆면·입술 색을 지대 팔레트로(밝기 차례를 지킨다). 풀색이면 None — 그 자리는 위 단 바닥색으로 칠한다.
fn sunny_to_palette(p: &Palette, c: [u8; 4]) -> Option<Rgb> {
    let rgb = (c[0], c[1], c[2]);
    // 풀: 초록이 가장 센 색.
    if c[1] > c[0] && c[1] > c[2] {
        return None;
    }
    Some(match rgb {
        // 붉은 입술과 그 그늘.
        (190, 74, 47) | (171, 53, 32) => (138, 66, 46),
        (115, 62, 57) => (70, 40, 38),
        // 가운데 옆면 물결 줄: 어두운 · 가운데 · 밝은.
        (183, 97, 69) | (184, 111, 80) => p.face[0],
        (189, 108, 82) | (190, 124, 95) => mix(p.face[0], p.face[2], 0.5),
        (193, 117, 90) | (194, 133, 105) => p.face[2],
        // 끝의 빗금: 밝은 · 어두운 · 사이.
        (172, 103, 77) => p.face[0],
        (157, 87, 63) => p.face[1],
        _ => mix(p.face[0], p.face[1], 0.5),
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Shape,
    Depth,
    Noise,
    Color,
    Decor,
    Done,
}

/// 나눠 굽기(0068): 단계마다 줄 단위로 나아가고, `out()`이 참이면 멈췄다가 다음 `step`에서 이어 간다.
/// 한 프레임에 다 구우면 브라우저에서 0.15초 멈춘다. 프레임마다 몇 ms씩 굽고 그동안 화면은 어둡게 둔다.
pub struct Baker {
    g: Grid,
    b: Biome,
    paths: Vec<(Vec2, Vec2)>,
    /// 모닥불 자리(0103): 곁의 장식 그림자는 불에서 바깥쪽으로.
    fires: Vec<Vec2>,
    w: i32,
    h: i32,
    pal: Palette,
    stage: Stage,
    row: i32,
    uniform: Vec<Option<bool>>,
    solid: Vec<bool>,
    depth: Vec<u16>,
    path: Vec<bool>,
    near: Vec<bool>,
    far: Vec<[u8; 4]>,
    band_n: Vec<f32>,
    patch_n: Vec<f32>,
    /// 물살 칸(0275, 칸 좌표)과 1px마다 물인가. 물은 바닥보다 낮다: 위 물가는 땅이 떨어지는 면, 그 아래 그늘.
    water_cells: Vec<(i32, i32)>,
    water: Vec<bool>,
    /// 마른 개울 바닥 칸(2장 물가 숲, `Room::bed`)과 1px마다 바닥인가. 물이 빠진 자갈 바닥 — 둘레 땅보다 낮다.
    bed_cells: Vec<(i32, i32)>,
    bed: Vec<bool>,
    /// 깊은 물 칸(2장 물가 숲, `Room::deep` — 막는 물, 0368)과 1px마다 깊은가. 물 칸 가운데 더 어둡게 굽는다.
    deep_cells: Vec<(i32, i32)>,
    deep: Vec<bool>,
    /// 허공 칸(2장 수관 마을의 벼랑, `Room::air` + 밧줄 다리 칸 — 0384): 칸마다 참이면 아득한 아래 숲으로 굽는다.
    air: Vec<bool>,
    /// 바닥이 나무껍질(수관 마을의 줄기 속·가지).
    bark: bool,
    /// 바람 너머(0431): 허공의 옆면은 바위, 밑은 안개 낀 골짜기.
    ridge: bool,
    /// 바탕에 섞어 굽는 작은 들꽃 시트(`art::Art::plants_img`, 0306). 들판(`Biome::Meadow`)에서만 찍는다.
    wild: Option<Image>,
    /// 벼랑 앞면 그림(2장 높낮이 시안).
    cliff: Cliff,
    /// 단의 옆면 칸(`side_cells`) — 팩 무늬 벼랑일 때만, 아니면 비었다.
    side: Vec<bool>,
    /// 싸우는 곳(길의 굴·가장 깊은 곳)이면 바닥을 조용하게(0346).
    den: bool,
    calm: Calm,
    /// 굴의 것 그림(`den.png`)의 CPU 사본 — 흰 실 굴 바닥의 옅은 실 그물(0346).
    den_art: Option<Image>,
    img: Image,
}

fn tint_px(c: Rgb, t: Color) -> [u8; 4] {
    [
        (c.0 as f32 * t.r) as u8,
        (c.1 as f32 * t.g) as u8,
        (c.2 as f32 * t.b) as u8,
        255,
    ]
}

impl Baker {
    pub fn new(g: &Grid, b: Biome, paths: &[(Vec2, Vec2)], fires: &[Vec2]) -> Self {
        let (w, h) = (g.w as i32 * T, g.h as i32 * T);
        let (wu, hu) = (w as usize, h as usize);
        let pal = palette(b);
        // 둘레 두 칸 안에 바닥이 없는 벽 칸은 화면에 나오지 않는다(카메라는 방 안): 한 색으로 빨리 채운다.
        let near: Vec<bool> = (0..g.h as i32)
            .flat_map(|cy| (0..g.w as i32).map(move |cx| (cx, cy)))
            .map(|(cx, cy)| (-2..=2).any(|dy| (-2..=2).any(|dx| !solid_cell(g, cx + dx, cy + dy))))
            .collect();
        let far = far_pattern(&pal)
            .into_iter()
            .map(|c| tint_px(c, b.wall_tint()))
            .collect();
        let (hw, hh) = (wu.div_ceil(2), hu.div_ceil(2));
        Self {
            g: g.clone(),
            b,
            paths: paths.to_vec(),
            fires: fires.to_vec(),
            w,
            h,
            pal,
            stage: Stage::Shape,
            row: 0,
            uniform: shape_uniform(g),
            solid: vec![false; wu * hu],
            depth: vec![u16::MAX; wu * hu],
            path: vec![false; wu * hu],
            near,
            far,
            band_n: vec![0.0; hw * hh],
            patch_n: vec![0.0; hw * hh],
            water_cells: Vec::new(),
            water: Vec::new(),
            bed_cells: Vec::new(),
            bed: Vec::new(),
            deep_cells: Vec::new(),
            deep: Vec::new(),
            air: Vec::new(),
            bark: false,
            ridge: false,
            wild: None,
            cliff: Cliff::Drawn,
            side: Vec::new(),
            den: false,
            calm: LOUD,
            den_art: None,
            img: Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 1.0)),
        }
    }

    /// 바탕 들꽃 시트(0306, `assets/art/plants.png` 1줄 — CC0 SpiderDave). 없으면 찍지 않는다. 열쇠는 부르는 쪽이 섞는다.
    pub fn with_wild(mut self, plants: Option<&Image>) -> Self {
        self.wild = plants.cloned();
        self
    }

    /// 벼랑 앞면 그림(2장 높낮이). 열쇠는 부르는 쪽이 섞는다.
    pub fn with_cliff(mut self, cliff: Cliff) -> Self {
        self.cliff = cliff;
        self.side = if !cliff.pack_faces() {
            Vec::new()
        } else {
            side_cells(&self.g)
        };
        self
    }

    /// 싸우는 곳의 바닥(0346): 잔 점·얼룩의 결·장식을 덜어 낸다. 열쇠는 부르는 쪽이 섞는다.
    pub fn in_den(mut self, den: bool) -> Self {
        self.den = den;
        self.calm = calm(self.b, den);
        self
    }

    /// 굴의 것 그림(`den.png`, 0346): 흰 실 굴(싸우는 곳) 바닥에 실 그물 칸을 성기고 옅게 굽는다. 열쇠는 부르는 쪽이 섞는다.
    pub fn with_den_art(mut self, den: Option<&Image>) -> Self {
        self.den_art = den.cloned();
        self
    }

    /// 물살 칸(칸 가운데 월드 좌표, `Room::streams`)을 바닥에 굽는다(0275). 열쇠는 `water_key`로.
    pub fn with_water(mut self, cells: &[Vec2]) -> Self {
        self.water_cells = cell_coords(cells);
        self
    }

    /// 마른 개울 바닥 칸(`Room::bed`)을 자갈 바닥으로 굽는다. 열쇠는 `water_key(bed)`를 비틀어 섞는다.
    pub fn with_bed(mut self, cells: &[Vec2]) -> Self {
        self.bed_cells = cell_coords(cells);
        self
    }

    /// 깊은 물 칸(`Room::deep`, 0368)을 물 가운데 더 어둡게 굽는다 — 걷는 웅덩이와 막는 물이 색으로 갈린다.
    /// 물 칸(`with_water`)에도 들어 있어야 한다. 열쇠는 `water_key(deep)`를 비틀어 섞는다.
    pub fn with_deep(mut self, cells: &[Vec2]) -> Self {
        self.deep_cells = cell_coords(cells);
        self
    }

    /// 허공 칸(`Room::air`·`Room::bridges`, 0384)과 나무껍질 바닥. 허공은 칸 그대로(둥글리지 않는다 — 떨어지는 자리가
    /// 그림과 같아야 한다). 열쇠는 `water_key(air)`를 비틀어 섞고 `bark`도 섞는다.
    pub fn with_air(mut self, cells: &[Vec2], bark: bool) -> Self {
        self.bark = bark;
        if bark {
            // 먼 벽도 속나무(지대의 이끼 낀 흙 대신).
            let t = self.b.wall_tint();
            self.far = heartwood_pattern()
                .into_iter()
                .map(|c| tint_px(c, t))
                .collect();
        }
        if cells.is_empty() {
            return self;
        }
        let (gw, gh) = (self.g.w, self.g.h);
        let mut m = vec![false; gw * gh];
        for (x, y) in cell_coords(cells) {
            if x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh {
                m[y as usize * gw + x as usize] = true;
            }
        }
        self.air = m;
        self
    }

    /// 바람 너머의 허공(0431): 옆면이 바위, 밑은 안개 낀 골짜기(`air_px_ridge`). 열쇠는 `Room::ridge`를 섞는다.
    pub fn with_ridge(mut self, ridge: bool) -> Self {
        self.ridge = ridge;
        self
    }

    #[cfg(test)]
    pub fn finish(self) -> Image {
        self.img
    }

    /// 다 구운 그림 + 칸마다 바닥의 평균색(0327 공격 예고 잉크 — 사장 2026-12-03 "바닥색과 계산해서").
    pub fn finish_with_floor(self) -> (Image, FloorMap) {
        let floor = FloorMap::of(&self.img, &self.g, self.b);
        (self.img, floor)
    }

    /// 조금 굽는다. 다 구웠으면 true. `out()`은 한 줄마다 묻는다(참이면 이번엔 그만).
    pub fn step(
        &mut self,
        tiles: Option<&Image>,
        sunny: Option<&Image>,
        out: &mut dyn FnMut() -> bool,
    ) -> bool {
        loop {
            let (stage, rows) = match self.stage {
                Stage::Shape => (Stage::Depth, self.h),
                Stage::Depth => (Stage::Noise, 1),
                Stage::Noise => (Stage::Color, (self.h as usize).div_ceil(2) as i32),
                Stage::Color => (Stage::Decor, self.h),
                Stage::Decor if tiles.is_some() => (Stage::Done, self.g.h as i32),
                Stage::Decor => (Stage::Done, 0),
                Stage::Done => return true,
            };
            if self.row >= rows {
                self.stage = stage;
                self.row = 0;
                continue;
            }
            let y = self.row;
            match self.stage {
                Stage::Shape => {
                    if y == 0 && sunny.is_none() && self.cliff.pack_faces() {
                        // 팩이 없으면 코드 그림 벼랑.
                        self.cliff = Cliff::Drawn;
                        self.side.clear();
                    }
                    shape_row(&self.g, &self.uniform, &self.side, y, &mut self.solid)
                }
                Stage::Depth => {
                    self.depth_and_paths();
                    self.water_mask();
                }
                Stage::Noise => self.noise_row(y as usize),
                Stage::Color => self.color_row(y, sunny),
                Stage::Decor => self.decor_row(y, tiles.unwrap(), sunny),
                Stage::Done => {}
            }
            self.row += 1;
            if out() {
                return false;
            }
        }
    }

    /// 2. 벼랑 앞면(아래가 바닥인 벽의 아래쪽 FACE px, depth = 바닥 위로 몇 번째 줄) + 3. 흙길.
    fn depth_and_paths(&mut self) {
        let (w, h) = (self.w, self.h);
        let idx = |x: i32, y: i32| y as usize * w as usize + x as usize;
        for x in 0..w {
            let mut run: u16 = 0;
            let mut floor_below = false;
            for y in (0..h).rev() {
                if !self.solid[idx(x, y)] {
                    run = 0;
                    floor_below = true;
                    continue;
                }
                if floor_below && run < FACE {
                    self.depth[idx(x, y)] = run;
                }
                run = run.saturating_add(1);
            }
        }
        for (a, c) in &self.paths {
            let len = (*c - *a).length().max(1.0);
            let steps = len as i32;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let p = *a + (*c - *a) * t;
                let r = 4.0 + 3.0 * vnoise(p.x, p.y, 14.0, 21);
                let wob = (vnoise(p.x, p.y, 30.0, 22) - 0.5) * 10.0;
                let q = p + vec2(wob, wob * 0.5);
                let ri = r.ceil() as i32;
                for dy in -ri..=ri {
                    for dx in -ri..=ri {
                        if (dx * dx + dy * dy) as f32 <= r * r {
                            let (x, y) = (q.x as i32 + dx, q.y as i32 + dy);
                            if x >= 0 && y >= 0 && x < w && y < h {
                                self.path[idx(x, y)] = true;
                            }
                        }
                    }
                }
            }
        }
    }

    /// 물 모양(0275): 칸 가운데 값을 겹선형으로 잇고 잡음을 더해 0.5에서 자른다 — 벽 윤곽(`shape_row`)과 같은 법이라
    /// 물가가 벽처럼 비스듬히 깎이고 들쭉날쭉하다. 벽 위에는 물이 없다.
    fn water_mask(&mut self) {
        self.water = self.blob_mask(&self.water_cells, 61);
        self.bed = self.blob_mask(&self.bed_cells, 67);
        self.deep = self.blob_mask(&self.deep_cells, 71);
    }

    /// 칸 목록을 1px 덩어리로: 칸 가운데를 이은 쌍선형 보간 + 잔 잡음이 반을 넘는 점(모서리가 둥글고 가장자리가 들쭉날쭉).
    /// 칸이 없으면 빈 목록(색칠이 `is_empty`로 건너뛴다).
    fn blob_mask(&self, cells: &[(i32, i32)], seed: u32) -> Vec<bool> {
        if cells.is_empty() {
            return Vec::new();
        }
        let (w, h) = (self.w, self.h);
        let mut out = vec![false; (w * h) as usize];
        let m = |cx: i32, cy: i32| f32::from(u8::from(cells.contains(&(cx, cy))));
        for &(cx, cy) in cells {
            for y in (cy - 1) * T..(cy + 2) * T {
                for x in (cx - 1) * T..(cx + 2) * T {
                    if x < 0 || y < 0 || x >= w || y >= h || self.solid[(y * w + x) as usize] {
                        continue;
                    }
                    let u = (x as f32 + 0.5) / T as f32 - 0.5;
                    let v = (y as f32 + 0.5) / T as f32 - 0.5;
                    let (ci, cj) = (u.floor() as i32, v.floor() as i32);
                    let (fu, fv) = (u - ci as f32, v - cj as f32);
                    let top = m(ci, cj) + (m(ci + 1, cj) - m(ci, cj)) * fu;
                    let bot = m(ci, cj + 1) + (m(ci + 1, cj + 1) - m(ci, cj + 1)) * fu;
                    let f = top + (bot - top) * fv;
                    let n = (vnoise(x as f32, y as f32, 7.0, seed) - 0.5) * 0.26;
                    if f + n > 0.5 {
                        out[(y * w + x) as usize] = true;
                    }
                }
            }
        }
        out
    }

    /// 바닥 큰 잡음(띠·얼룩)은 2×2 px마다 한 번만(도트 덩어리, 굽기 시간 ¼). 보이는 칸만.
    fn noise_row(&mut self, by: usize) {
        let hw = (self.w as usize).div_ceil(2);
        for bx in 0..hw {
            let (x, y) = (bx as i32 * 2, by as i32 * 2);
            if !self.near[(y / T) as usize * self.g.w + (x / T) as usize] {
                continue;
            }
            let (xf, yf) = (x as f32, y as f32);
            self.band_n[by * hw + bx] =
                vnoise(xf, yf, 56.0, 3) * 0.7 + vnoise(xf, yf, 17.0, 4) * 0.3;
            let rag = self.calm.ragged;
            self.patch_n[by * hw + bx] =
                vnoise(xf, yf, 36.0, 6) * (1.0 - rag) + vnoise(xf, yf, 9.0, 7) * rag;
        }
    }

    /// 4. 색 한 줄.
    fn color_row(&mut self, y: i32, sunny: Option<&Image>) {
        let Baker {
            g,
            b,
            w,
            h,
            pal,
            solid,
            depth,
            path,
            near,
            far,
            band_n,
            patch_n,
            water,
            bed,
            deep,
            air,
            bark,
            ridge,
            img,
            cliff,
            side,
            calm,
            ..
        } = self;
        let bark = *bark;
        let ridge = *ridge;
        // 팩 무늬로 그리는 벼랑(팩이 없으면 코드 그림).
        let sheet = sunny.filter(|_| cliff.pack_faces());
        let raw = *cliff == Cliff::SunnyRaw;
        // 2장 들판의 풀은 잔 점을 덜(0345 — 예제 화면의 풀밭은 거의 한 빛에 큰 얼룩만 있다). 1장 굴은 지대마다(0346).
        let Calm { grain, .. } = *calm;
        let speck = if *cliff != Cliff::Drawn {
            0.35
        } else {
            calm.speck
        };
        let (w, h) = (*w, *h);
        let wu = w as usize;
        let is_water = |x: i32, y: i32| {
            !water.is_empty()
                && x >= 0
                && y >= 0
                && x < w
                && y < h
                && water[y as usize * wu + x as usize]
        };
        // 깊은 물(0368): 물이면서 깊은 칸 덩어리 안.
        let is_deep = |x: i32, y: i32| {
            !deep.is_empty() && is_water(x, y) && deep[y as usize * wu + x as usize]
        };
        let hw = wu.div_ceil(2);
        let idx = |x: i32, y: i32| y as usize * wu + x as usize;
        let is_solid = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w || y >= h {
                true
            } else {
                solid[idx(x, y)]
            }
        };
        let is_face =
            |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && depth[idx(x, y)] != u16::MAX;
        let gw = g.w;
        let is_air = |x: i32, y: i32| {
            !air.is_empty()
                && x >= 0
                && y >= 0
                && x < w
                && y < h
                && air[(y / T) as usize * gw + (x / T) as usize]
        };
        let (ft, wt) = (b.floor_tint(), b.wall_tint());
        let checker = |x: i32, y: i32| (x + y) & 1 == 0;
        for x in 0..w {
            if !near[(y / T) as usize * g.w + (x / T) as usize] {
                let i = idx(x, y) * 4;
                let px = far[(y.rem_euclid(PAT) * PAT + x.rem_euclid(PAT)) as usize];
                img.bytes[i..i + 4].copy_from_slice(&px);
                continue;
            }
            if is_water(x, y) {
                let px = water_px(pal, x, y, &is_water, &is_deep);
                let i = idx(x, y) * 4;
                img.bytes[i..i + 4].copy_from_slice(&[px.0, px.1, px.2, 255]);
                continue;
            }
            // 허공(수관 마을, 0384): 아득한 아래 숲 + 바로 위가 가지 바닥이면 가지의 옆면.
            if is_air(x, y) {
                let floor = |x, y| !is_air(x, y) && !is_solid(x, y);
                let px = if ridge {
                    air_px_ridge(x, y, &floor)
                } else {
                    air_px(x, y, &floor)
                };
                let i = idx(x, y) * 4;
                img.bytes[i..i + 4].copy_from_slice(&[px.0, px.1, px.2, 255]);
                continue;
            }
            // 팩 무늬 벼랑(2장 높낮이): 옆면 칸 = 팩의 흙 옆면(끝 칸은 빗금), 그 위 바닥 칸의 아래 세 줄 = 풀 끝 입술.
            let sunny_c: Option<Rgb> = sheet.and_then(|img| {
                let (cx, cy) = (x / T, y / T);
                let is_side = |cx: i32, cy: i32| {
                    cx >= 0
                        && cy >= 0
                        && (cx as usize) < g.w
                        && (cy as usize) < g.h
                        && side[cy as usize * g.w + cx as usize]
                };
                let (mx, my) = (x.rem_euclid(T), y.rem_euclid(T));
                let to = |c: [u8; 4]| {
                    if raw && !(c[1] > c[0] && c[1] > c[2]) {
                        Some((c[0], c[1], c[2]))
                    } else {
                        sunny_to_palette(pal, c)
                    }
                };
                if is_side(cx, cy) {
                    let open = |cx: i32| !solid_cell(g, cx, cy);
                    let tile = if open(cx - 1) {
                        CLIFF_FACE_L
                    } else if open(cx + 1) {
                        CLIFF_FACE_R
                    } else {
                        CLIFF_FACE
                    };
                    // 위 단의 풀이 옆면 위로 1~3px 늘어진다(처마) — 팩의 붉은 입술 점줄 대신(0344, "에셋으로 그린 게 이 정도?").
                    let hang =
                        1 + (rnd(x, cy, 21) * 2.6) as i32 + i32::from(rnd(x / 3, cy, 22) < 0.3);
                    if my < hang {
                        return Some(if my + 1 == hang {
                            pal.floor[2]
                        } else {
                            pal.floor[0]
                        });
                    }
                    if my == hang {
                        return Some(OUT_SOFT);
                    }
                    // 늘어진 잔뿌리(칸마다 0~2가닥) · 박힌 돌(칸마다 하나쯤).
                    for k in 0..2 {
                        let rx = (rnd(cx, cy, 30 + k) * 13.0) as i32 + 1;
                        let len = 3 + (rnd(cx, cy, 32 + k) * 6.0) as i32;
                        if rnd(cx, cy, 34 + k) < 0.55 && mx == rx && my > hang && my <= hang + len {
                            return Some(if my == hang + len { ROOT[1] } else { ROOT[0] });
                        }
                    }
                    let (sx, sy) = (
                        2 + (rnd(cx, cy, 40) * 10.0) as i32,
                        7 + (rnd(cx, cy, 41) * 4.0) as i32,
                    );
                    if rnd(cx, cy, 42) < 0.45
                        && (0..3).contains(&(mx - sx))
                        && (0..2).contains(&(my - sy))
                    {
                        return Some(if my == sy { STONE[0] } else { STONE[1] });
                    }
                    // 명암: 위는 볕을 받아 밝고 아래로 갈수록 어둡다, 맨 아래 한 줄은 그늘 선.
                    let base = to(sheet_px(img, tile, mx, my)).unwrap_or(pal.face[0]);
                    let k = match my {
                        15 => 0.62,
                        13 | 14 => 0.80,
                        10..=12 => 0.90,
                        _ if my <= hang + 2 => 1.10,
                        _ => 1.0,
                    };
                    let f = |v: u8| (v as f32 * k).min(255.0) as u8;
                    return Some((f(base.0), f(base.1), f(base.2)));
                }
                // 위 단 바닥의 끝 줄: 볕 받은 풀 테(옆면으로 꺾이는 자리가 밝다).
                if my == T - 1 && !solid_cell(g, cx, cy) && is_side(cx, cy + 1) {
                    return Some(pal.floor[3]);
                }
                None
            });
            let c: Rgb = if let Some(c) = sunny_c {
                c
            } else if is_solid(x, y) {
                if is_face(x, y) {
                    face_px(pal, x, y, depth[idx(x, y)], &is_solid, &is_face)
                } else if self.bark {
                    heartwood_px(pal, x, y, &is_solid, &is_face)
                } else {
                    top_px(pal, x, y, &is_solid, &is_face)
                }
            } else {
                // 바닥: 큰 띠(밝음·어두움, 경계는 바둑판으로 섞음).
                let hb = (y as usize / 2) * hw + x as usize / 2;
                let t = band_n[hb];
                let band = |th: f32| t < th - 0.015 || (t < th + 0.015 && checker(x, y));
                let mut c = if band(0.36) {
                    pal.floor[2]
                } else if !band(0.66) {
                    pal.floor[1]
                } else {
                    pal.floor[0]
                };
                let r = rnd(x, y, 5);
                if r < 0.055 * speck {
                    c = pal.floor[2];
                } else if r < 0.075 * speck {
                    c = pal.floor[3];
                } else if r > 1.0 - 0.06 * speck && !is_solid(x, y - 1) && rnd(x, y + 1, 5) < 0.055
                {
                    c = pal.floor[1];
                }
                // 반대 재질 얼룩.
                let p = patch_n[hb];
                let edge = (p - pal.patch_at).abs() < 0.012;
                if p > pal.patch_at && !(edge && checker(x, y)) {
                    let r = rnd(x, y, 8);
                    c = if r < 0.18 * grain {
                        pal.soil[1]
                    } else if r < 0.26 * grain {
                        pal.soil[2]
                    } else {
                        pal.soil[0]
                    };
                    if !pal.patch_is_soil && r > 1.0 - 0.03 * grain {
                        c = pal.floor[3];
                    }
                }
                // 마른 개울 바닥: 옅은 잿빛 자갈 + 굵은 조약돌 점, 가장자리 2px는 낮은 둑의 그늘.
                let in_bed = |x: i32, y: i32| {
                    !bed.is_empty() && x >= 0 && y >= 0 && x < w && y < h && bed[idx(x, y)]
                };
                if in_bed(x, y) {
                    let r = rnd(x, y, 21);
                    c = if r < 0.08 {
                        BED_PEBBLE_LIGHT
                    } else if r < 0.15 {
                        BED_PEBBLE_DARK
                    } else if patch_n[hb] > 0.55 {
                        BED_GRAVEL[1]
                    } else {
                        BED_GRAVEL[0]
                    };
                    // 위쪽 둑(바닥이 낮다 — 빛이 위에서 와서 윗가장자리가 그늘).
                    if !in_bed(x, y - 1) || !in_bed(x, y - 2) {
                        c = shade(c, 0.8);
                    }
                } else if (-1..=1).any(|d| in_bed(x + d, y) || in_bed(x, y + d)) {
                    // 바닥 둘레의 마른 흙 테 1px.
                    c = pal.soil[0];
                }
                if path[idx(x, y)] {
                    c = if rnd(x, y, 9) < 0.2 {
                        pal.path[1]
                    } else {
                        pal.path[0]
                    };
                    // 길 가장자리 조약돌.
                    let edge = !path[idx((x + 1).min(w - 1), y)] || !path[idx((x - 1).max(0), y)];
                    if edge && rnd(x, y, 10) < 0.2 {
                        c = (150, 146, 140);
                    }
                }
                // 나무껍질 바닥(수관 마을): 결을 따라 줄진 꿀빛 껍질 + 이끼 얼룩, 허공 쪽 끝은 볕 받은 테·어두운 테.
                if bark {
                    c = bark_px(x, y, band_n[hb], patch_n[hb], &is_air);
                }
                // 그늘: 벼랑 앞면 아래로 5px, 옆벽 곁 2px.
                let mut k = 1.0;
                for (d, m) in [(1, 0.60), (2, 0.70), (3, 0.79), (4, 0.87), (5, 0.93)] {
                    if is_face(x, y - d) {
                        k = m;
                        break;
                    }
                }
                // 물가의 젖은 흙(0275): 물에서 2px 안은 어둡게.
                if (-2..=2).any(|d| is_water(x + d, y) || is_water(x, y + d)) {
                    k *= 0.76;
                }
                if k == 1.0 {
                    if is_solid(x - 1, y) || is_solid(x + 1, y) {
                        k = 0.82;
                    } else if is_solid(x - 2, y) || is_solid(x + 2, y) || is_solid(x, y + 1) {
                        k = 0.92;
                    }
                }
                (
                    (c.0 as f32 * k) as u8,
                    (c.1 as f32 * k) as u8,
                    (c.2 as f32 * k) as u8,
                )
            };
            let t = if is_solid(x, y) { wt } else { ft };
            let px = tint_px(c, t);
            let i = idx(x, y) * 4;
            img.bytes[i..i + 4].copy_from_slice(&px);
        }
    }

    /// 5. 장식 한 칸 줄(바닥 칸만, 벽 그림 위에는 찍지 않는다).
    fn decor_row(&mut self, cy: i32, tiles: &Image, sunny: Option<&Image>) {
        let Baker {
            g,
            b,
            w,
            h,
            solid,
            img,
            fires,
            wild,
            cliff,
            den,
            calm: quiet,
            den_art,
            ..
        } = self;
        let (w, h, b, den, quiet) = (*w, *h, *b, *den, *quiet);
        // 2장 들판(팩 벼랑을 쓰는 곳)은 바닥을 차분하게(0345 — Sunnyside 예제 화면의 풀밭은 넓게 비고, 풀포기·조약돌이
        // 드문드문, 꽃은 가끔 한 무리다). 꽃은 셋에 하나만, 둘레 꽃은 하나까지, 바탕 들꽃은 반.
        let calm = *cliff != Cliff::Drawn;
        // 흰 실 굴 바닥의 옅은 실 그물(0346): 밟으면 느려지는 실 그물(`Room::webs`, 밝고 둥근 빛)과 헷갈리지 않게 바닥에 스민 빛깔로만.
        let floor_web = den_art.as_ref().filter(|_| den && b == Biome::Silk);
        let bright = b.darkness().0 <= 0.0;
        // 장식 그림자(0102·0103): 발 자리에서 방향을 정하고, 바닥에 붙은 것일수록(꽃 < 조약돌 < 풀포기) 짧게.
        let shadow_for = |foot: Vec2, lift: f32| -> Option<crate::sunny::StampShadow> {
            let fire = fires
                .iter()
                .copied()
                .min_by(|a, c| (*a - foot).length().total_cmp(&(*c - foot).length()));
            let Some(k) = crate::shade::shadow_dir(foot, fire, bright) else {
                // 굴(0312): 모닥불 빛이 닿지 않는 장식도 하늘빛 그림자를 둔다 — 서 있는 것들의 그림자와 같은 쪽·같은 진하기.
                let sky = b.sky_shadow();
                return (sky > 0.0).then(|| crate::sunny::StampShadow {
                    k: crate::shade::sky_dir() * lift,
                    alpha: sky,
                    fade: None,
                });
            };
            Some(crate::sunny::StampShadow {
                k: k * lift,
                alpha: if bright {
                    crate::tuning::SUN_SHADOW_ALPHA
                } else {
                    crate::tuning::FIRE_SHADOW_ALPHA
                },
                fade: fire
                    .filter(|_| !bright)
                    .map(|f| (f, crate::tuning::FIRE_SHADOW_REACH)),
            })
        };
        let idx = |x: i32, y: i32| y as usize * w as usize + x as usize;
        let is_solid = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w || y >= h {
                true
            } else {
                solid[idx(x, y)]
            }
        };
        let ft = b.floor_tint();
        let wet = &self.water_cells;
        let bed = &self.bed_cells;
        let air = &self.air;
        let bark = self.bark;
        for cx in 0..g.w as i32 {
            if g.get_i(cx, cy) != Cell::Floor || wet.contains(&(cx, cy)) {
                continue;
            }
            // 허공·나무껍질 바닥에는 풀·꽃을 찍지 않는다(수관 마을 — 이끼는 바닥 빛깔에 들어 있다).
            if bark
                || air
                    .get(cy as usize * g.w + cx as usize)
                    .copied()
                    .unwrap_or(false)
            {
                continue;
            }
            // 마른 개울 바닥에는 풀·꽃이 없다 — 조약돌만.
            let on_bed = bed.contains(&(cx, cy));
            if let Some(sheet) = floor_web {
                if hash(cx, cy, 95) % 1000 < (WEB_FLOOR_CHANCE * 1000.0) as u32 {
                    let q = hash(cx, cy, 96);
                    let (x0, y0) = (
                        cx * T - 4 + (q % 9) as i32,
                        cy * T - 6 + ((q >> 4) % 7) as i32,
                    );
                    let flip = (q >> 8) & 1 == 1;
                    let cell = (crate::art::DEN_WEB * crate::art::DEN_CELL as u32) as i32;
                    let n = crate::art::DEN_CELL as i32;
                    for sy in 0..n {
                        for sx in 0..n {
                            let tx = if flip { n - 1 - sx } else { sx };
                            let s = sheet.get_pixel((cell + tx) as u32, sy as u32);
                            let (x, y) = (x0 + sx, y0 + sy);
                            if s.a < 0.5 || x < 0 || y < 0 || x >= w || y >= h || is_solid(x, y) {
                                continue;
                            }
                            let i = idx(x, y) * 4;
                            let mix = |d: u8, v: f32, t: f32| {
                                (d as f32 * (1.0 - WEB_FLOOR_A) + v * t * 255.0 * WEB_FLOOR_A) as u8
                            };
                            img.bytes[i] = mix(img.bytes[i], s.r, ft.r);
                            img.bytes[i + 1] = mix(img.bytes[i + 1], s.g, ft.g);
                            img.bytes[i + 2] = mix(img.bytes[i + 2], s.b, ft.b);
                        }
                    }
                }
            }
            let decor = decor_at(b, cx, cy, den).filter(|(d, ..)| !on_bed || *d == Decor::Pebble);
            let Some((d, ox, oy)) = decor else {
                if on_bed {
                    continue;
                }
                // 빈 풀밭 칸에 가끔 작은 들꽃 한 포기(0306): 팩 꽃 무리와 섞여 들판이 덜 한결같게.
                if let (Some(sheet), Biome::Meadow) = (wild.as_ref(), b) {
                    let roll = hash(cx, cy, 71);
                    let chance = crate::tuning::WILD_PLANT_CHANCE * if calm { 0.5 } else { 1.0 };
                    if (roll % 1000) as f32 / 1000.0 < chance {
                        let k = (hash(cx, cy, 72) % WILD_PLANTS) as u16;
                        let r = (k * WILD_W, WILD_Y, WILD_W, WILD_H);
                        let ox = (hash(cx, cy, 73) % 7) as i32 - 3;
                        let (fx, fy) = (cx * T + 2 + ox, cy * T + 14 - WILD_H as i32);
                        let foot =
                            vec2((fx + WILD_W as i32 / 2) as f32, (fy + WILD_H as i32) as f32);
                        if let Some(sh) = shadow_for(foot, crate::tuning::DECOR_LIFT_FLOWER) {
                            crate::sunny::stamp_sun_shadow(img, sheet, r, (fx, fy), &sh, is_solid);
                        }
                        crate::sunny::stamp(img, sheet, r, fx, fy, ft, is_solid);
                    }
                }
                continue;
            };
            // 팩이 있으면 꽃·풀·조약돌은 Sunnyside 그림으로(0066). 칸 가운데 아래에 발을 둔다.
            // 빛나는 버섯은 굽지 않는다: 어둠 뒤에 팩의 파란 버섯(움직임)으로 그린다.
            if sunny.is_some() && d == Decor::Mushroom {
                continue;
            }
            let flower = matches!(
                d,
                Decor::FlowerWhite | Decor::FlowerYellow | Decor::FlowerPink
            );
            if calm && flower && !hash(cx, cy, 91).is_multiple_of(3) {
                continue;
            }
            if let Some(sheet) = sunny {
                let pick = hash(cx, cy, 51) as usize;
                let r = match d {
                    Decor::FlowerWhite => Some(crate::sunny::FLOWERS_WHITE[pick % 4]),
                    Decor::FlowerYellow => Some(crate::sunny::FLOWERS_BLUE[pick % 4]),
                    Decor::FlowerPink => Some(crate::sunny::FLOWERS_RED[pick % 4]),
                    Decor::Tuft => Some(crate::sunny::GRASS[pick % 8]),
                    Decor::Pebble => Some(crate::sunny::PEBBLES[pick % 3]),
                    _ => None,
                };
                if let Some(r) = r {
                    let fx = cx * T + 8 + ox as i32 - r.2 as i32 / 2;
                    let fy = cy * T + 12 + oy as i32 - r.3 as i32;
                    // 해·모닥불 그림자를 먼저(0102·0103). 바닥에 깔린 것은 높이 비율만큼 짧다.
                    let lift = match d {
                        Decor::Tuft => crate::tuning::DECOR_LIFT_TUFT,
                        Decor::Pebble => crate::tuning::DECOR_LIFT_PEBBLE,
                        _ => crate::tuning::DECOR_LIFT_FLOWER,
                    };
                    let foot = vec2((fx + r.2 as i32 / 2) as f32, (fy + r.3 as i32) as f32);
                    if let Some(sh) = shadow_for(foot, lift) {
                        crate::sunny::stamp_sun_shadow(img, sheet, r, (fx, fy), &sh, is_solid);
                    }
                    crate::sunny::stamp(img, sheet, r, fx, fy, ft, is_solid);
                    // 꽃은 무리로: 둘레에 한두 송이 더.
                    if matches!(
                        d,
                        Decor::FlowerWhite | Decor::FlowerYellow | Decor::FlowerPink
                    ) {
                        // 둘레 송이: 2장 들판(0345)은 하나까지, 1장 굴은 지대마다(0346).
                        let more = if calm { 1 } else { quiet.cluster };
                        for k in 0..(pick >> 3) % (more + 1) as usize {
                            let set = match d {
                                Decor::FlowerWhite => crate::sunny::FLOWERS_WHITE,
                                Decor::FlowerYellow => crate::sunny::FLOWERS_BLUE,
                                _ => crate::sunny::FLOWERS_RED,
                            };
                            let q = hash(cx, cy, 52 + k as u32) as i32;
                            let rr = set[(q as usize >> 4) % 2];
                            let (dx, dy) = ((q % 11) - 5, ((q >> 8) % 7) - 3);
                            let (qx, qy) = (fx + dx + 3, fy + dy + 2);
                            let foot =
                                vec2((qx + rr.2 as i32 / 2) as f32, (qy + rr.3 as i32) as f32);
                            if let Some(sh) = shadow_for(foot, crate::tuning::DECOR_LIFT_FLOWER) {
                                crate::sunny::stamp_sun_shadow(
                                    img,
                                    sheet,
                                    rr,
                                    (qx, qy),
                                    &sh,
                                    is_solid,
                                );
                            }
                            crate::sunny::stamp(
                                img,
                                sheet,
                                rr,
                                fx + dx + 3,
                                fy + dy + 2,
                                ft,
                                is_solid,
                            );
                        }
                    }
                    continue;
                }
            }
            let (col, row) = decor_cell(d);
            let (bx, by) = (cx * T + ox as i32, cy * T + oy as i32);
            for sy in 0..T {
                for sx in 0..T {
                    let s = tiles.get_pixel(col * T as u32 + sx as u32, row * T as u32 + sy as u32);
                    if s.a < 0.5 {
                        continue;
                    }
                    let (x, y) = (bx + sx, by + sy);
                    if x < 0 || y < 0 || x >= w || y >= h || is_solid(x, y) {
                        continue;
                    }
                    let px = [
                        (s.r * ft.r * 255.0) as u8,
                        (s.g * ft.g * 255.0) as u8,
                        (s.b * ft.b * 255.0) as u8,
                        255,
                    ];
                    let i = idx(x, y) * 4;
                    img.bytes[i..i + 4].copy_from_slice(&px);
                }
            }
        }
    }
}

/// 물 한 px(0275, Sunnyside 물을 굴 빛으로): 물은 바닥보다 낮다. 위 물가는 땅이 물로 떨어지는 짧은 면(벼랑 면 색 2px) +
/// 그 아래 그늘 3px, 아래 물가는 밝은 물결 1px, 옆 물가는 어두운 테. 가운데는 거의 한 색에 옅은 빛 그물(두 겹 잡음).
/// 깊은 물(`is_deep`, 0368 — 2장의 막는 물)은 같은 꼴을 한 단 어두운 색으로, 얕은 물에서 깊은 물로 내려가는 자리는
/// 바닥이 꺼지는 그늘 띠(위)·어두운 테(옆)·밝은 턱 1px(아래)로 — 걷는 웅덩이와 막는 물이 밝기로 갈린다.
fn water_px(
    p: &Palette,
    x: i32,
    y: i32,
    is_water: &impl Fn(i32, i32) -> bool,
    is_deep: &impl Fn(i32, i32) -> bool,
) -> Rgb {
    const DEEP: Rgb = (30, 70, 88);
    const MID: Rgb = (46, 100, 118);
    const LITE: Rgb = (66, 128, 144);
    const FOAM: Rgb = (150, 196, 206);
    const RIM: Rgb = (24, 44, 56);
    // 깊은 물: 한 단 아래(밝기 ~0.6, 색조는 조금 더 파랑 — 어두운 단은 파랑 쪽으로, KB 코드 그림 v2).
    const D_SHADE: Rgb = (12, 32, 48);
    const D_DEEP: Rgb = (18, 44, 62);
    const D_MID: Rgb = (26, 62, 82);
    const D_LITE: Rgb = (42, 88, 110);
    const D_RIM: Rgb = (14, 30, 42);
    let up = (1..=5).find(|d| !is_water(x, y - d)).unwrap_or(9);
    if up == 1 {
        return p.face[0];
    }
    if up == 2 {
        return p.face[3];
    }
    let deep = is_deep(x, y);
    if !is_water(x - 1, y) || !is_water(x + 1, y) {
        return if deep { D_RIM } else { RIM };
    }
    if !is_water(x, y + 1) {
        return FOAM;
    }
    let (dark, mid, lite) = if deep {
        (D_DEEP, D_MID, D_LITE)
    } else {
        (DEEP, MID, LITE)
    };
    if up <= 5 {
        return dark;
    }
    if deep {
        // 얕은 물 → 깊은 물: 위로 얕은 물이 가까우면 꺼지는 그늘, 옆이 얕으면 테, 아래가 얕으면 밝은 턱.
        let shelf = (1..=4).find(|d| !is_deep(x, y - d)).unwrap_or(9);
        if shelf <= 3 {
            return D_SHADE;
        }
        if !is_deep(x - 1, y) || !is_deep(x + 1, y) {
            return D_RIM;
        }
        if !is_deep(x, y + 1) {
            return LITE;
        }
    }
    // 빛 그물: 잡음 두 겹의 등고선이 가늘게 겹치는 곳만 밝다(Sunnyside 물 무늬의 꼴).
    let (xf, yf) = (x as f32, y as f32);
    let a = (vnoise(xf, yf, 9.0, 71) - 0.5).abs();
    let b = (vnoise(xf + 3.0, yf, 5.0, 72) - 0.5).abs();
    if a < 0.03 || (b < 0.02 && rnd(x, y, 73) < 0.6) {
        lite
    } else if !is_water(x, y + 2) {
        dark
    } else {
        mid
    }
}

/// 마른 개울 자갈(2장 물가 숲): 물빛도 길빛도 아닌 옅은 잿빛 베이지 — 길(`pal.path`)과 갈려야 한다.
/// 허공 아래 아득한 숲(0384): 짙은 잎 덩어리 셋 + 드문 볕 든 잎, 사이사이 더 깊은 틈.
const AIR_LEAF: [Rgb; 4] = [(22, 46, 38), (32, 64, 46), (46, 84, 54), (70, 108, 64)];
const AIR_GAP: Rgb = (14, 28, 26);
/// 가지의 옆면(허공 위로 드리운 두께) — 위는 볕, 아래로 갈수록 그늘.
const BOUGH_SIDE: [Rgb; 3] = [(150, 112, 78), (118, 86, 62), (86, 62, 48)];
/// 나무껍질 바닥: 바탕 둘 · 결 · 밝은 테 · 이끼 둘.
const BARK: [Rgb; 2] = [(178, 144, 104), (164, 130, 94)];
const BARK_GRAIN: Rgb = (134, 102, 74);
const BARK_LIP: Rgb = (214, 184, 140);
const BARK_EDGE: Rgb = (110, 82, 60);
const BARK_MOSS: [Rgb; 2] = [(112, 140, 76), (94, 122, 66)];
/// 가지 옆면의 두께(px) — 허공 칸 위쪽에 드리운다.
const BOUGH_THICK: i32 = 5;

/// 허공 한 점: 바로 위 `BOUGH_THICK` px 안에 가지 바닥이 있으면 가지의 옆면, 아니면 아래 숲.
fn air_px(x: i32, y: i32, floor: &dyn Fn(i32, i32) -> bool) -> Rgb {
    if let Some(d) = (1..=BOUGH_THICK).find(|d| floor(x, y - d)) {
        // 옆면의 결: 세로 줄이 드문드문(나무껍질의 갈라진 틈).
        let crack = rnd(x, 0, 61) < 0.18;
        let k = if d == BOUGH_THICK {
            2
        } else if d >= 3 {
            1
        } else {
            0
        };
        return if crack && d > 1 {
            BOUGH_SIDE[2]
        } else {
            BOUGH_SIDE[k]
        };
    }
    let n =
        vnoise(x as f32, y as f32, 13.0, 91) * 0.65 + vnoise(x as f32, y as f32, 5.0, 92) * 0.35;
    if n < 0.30 {
        AIR_GAP
    } else if n < 0.48 {
        AIR_LEAF[0]
    } else if n < 0.66 {
        AIR_LEAF[1]
    } else if n < 0.80 || rnd(x, y, 93) < 0.7 {
        AIR_LEAF[2]
    } else {
        AIR_LEAF[3]
    }
}

/// 바람 너머의 허공(0431): 위가 바위 띠면 바위의 옆면(볕 → 그늘, 세로 금), 아니면 아득한 아래 골짜기 — 옅은 안개 바탕에
/// 먼 숲 얼룩과 더 밝은 구름 자락. 다 불투명한 색(KB 픽셀 아트 — 반투명 섞기는 얼룩이 된다).
const RIDGE_SIDE: [Rgb; 3] = [(152, 142, 124), (120, 112, 100), (90, 84, 76)];
const RIDGE_CRACK: Rgb = (74, 68, 62);
const RIDGE_HAZE: [Rgb; 2] = [(158, 176, 182), (142, 162, 170)];
const RIDGE_FAR: [Rgb; 2] = [(108, 134, 128), (90, 116, 112)];
const RIDGE_CLOUD: Rgb = (204, 214, 218);
/// 바위 옆면의 두께(px).
const RIDGE_THICK: i32 = 8;

fn air_px_ridge(x: i32, y: i32, floor: &dyn Fn(i32, i32) -> bool) -> Rgb {
    if let Some(d) = (1..=RIDGE_THICK).find(|d| floor(x, y - d)) {
        let crack = rnd(x, 0, 67) < 0.14;
        if crack && d > 2 {
            return RIDGE_CRACK;
        }
        return RIDGE_SIDE[((d - 1) * 3 / RIDGE_THICK) as usize];
    }
    // 틈의 옆 가장자리: 바위 테 두 줄(풀이 칼로 자른 듯 끝나지 않게).
    if floor(x - 1, y) || floor(x + 1, y) {
        return RIDGE_SIDE[2];
    }
    if floor(x - 2, y) || floor(x + 2, y) {
        return RIDGE_SIDE[1];
    }
    let (xf, yf) = (x as f32, y as f32);
    // 구름 자락: 가로로 길게 늘인 얼룩.
    if vnoise(xf * 0.3, yf, 14.0, 94) > 0.80 {
        return RIDGE_CLOUD;
    }
    // 먼 숲: 큰 덩어리 안에서만 나무 머리가 모인다.
    if vnoise(xf, yf, 40.0, 95) > 0.58 && vnoise(xf, yf, 6.0, 96) > 0.5 {
        return RIDGE_FAR[usize::from(vnoise(xf, yf, 3.0, 98) > 0.6)];
    }
    RIDGE_HAZE[usize::from(vnoise(xf * 0.4, yf, 30.0, 97) > 0.55)]
}

/// 나무껍질 바닥 한 점(0384): 가로 결(가지를 따라) + 이끼 얼룩 + 허공 쪽 끝의 테.
fn bark_px(x: i32, y: i32, band: f32, patch: f32, air: &dyn Fn(i32, i32) -> bool) -> Rgb {
    if air(x, y + 1) {
        return BARK_LIP;
    }
    if air(x - 1, y) || air(x + 1, y) || air(x, y - 1) {
        return BARK_EDGE;
    }
    // 이끼는 얼룩 한가운데에만 듬성듬성(넓게 덮으면 풀밭으로 읽혔다).
    if patch > 0.80 && rnd(x, y, 64) < 0.55 {
        return if rnd(x, y, 65) < 0.3 {
            BARK_MOSS[1]
        } else {
            BARK_MOSS[0]
        };
    }
    let grain = vnoise(x as f32 * 0.12, y as f32, 4.0, 62);
    if grain > 0.74 {
        return BARK_GRAIN;
    }
    if band < 0.45 {
        BARK[1]
    } else {
        BARK[0]
    }
}

/// 나무 속(줄기 속 옛길, 0384)의 벽 윗면: 바닥 껍질보다 진한 속나무 + 나이테 결. 지대(뿌리 지대)의 이끼 낀 윗면 대신.
const HEART: [Rgb; 3] = [(92, 62, 44), (106, 72, 50), (120, 84, 58)];
const HEART_RING: Rgb = (78, 52, 38);
const HEART_LIP: Rgb = (146, 108, 76);

fn heartwood_px(
    p: &Palette,
    x: i32,
    y: i32,
    is_solid: &impl Fn(i32, i32) -> bool,
    is_face: &impl Fn(i32, i32) -> bool,
) -> Rgb {
    let top = top_px(p, x, y, is_solid, is_face);
    // 테두리 선(OUT)은 그대로 — 윗면의 모양은 다른 굽기와 같다.
    if top == OUT {
        return OUT;
    }
    if top == p.top[3] {
        return HEART_LIP;
    }
    // 나이테: 느린 잡음의 등고선(둥글게 굽은 줄).
    let (xf, yf) = (x as f32, y as f32);
    let v = vnoise(xf, yf, 22.0, 71) * 9.0;
    let ring = (v - v.floor() - 0.5).abs();
    if ring < 0.05 {
        return HEART_RING;
    }
    let k = vnoise(xf, yf, 6.0, 72);
    HEART[if k < 0.38 {
        0
    } else if k < 0.7 {
        1
    } else {
        2
    }]
}

const BED_GRAVEL: [Rgb; 2] = [(176, 166, 142), (164, 154, 132)];
const BED_PEBBLE_LIGHT: Rgb = (204, 196, 176);
const BED_PEBBLE_DARK: Rgb = (128, 118, 102);

fn shade(c: Rgb, k: f32) -> Rgb {
    (
        (c.0 as f32 * k) as u8,
        (c.1 as f32 * k) as u8,
        (c.2 as f32 * k) as u8,
    )
}

/// 칸 가운데 월드 좌표 → 칸 좌표.
fn cell_coords(cells: &[Vec2]) -> Vec<(i32, i32)> {
    cells
        .iter()
        .map(|c| {
            (
                (c.x / T as f32).floor() as i32,
                (c.y / T as f32).floor() as i32,
            )
        })
        .collect()
}

/// 수위의 물 묶음 한 장(0370): 찬 물일 때 칸들 위에 겹쳐 그리는 깊은 물(막는 물이라 `water_px`의 깊은 색).
/// 굽기의 물가와 같은 법(칸 가운데 쌍선형 + 잔 잡음)으로 모서리가 둥글다. 반환: (그림, 그림 왼쪽 위 월드 좌표).
/// 그림 밖은 투명 — 빠진 바닥(굽기의 자갈)이 그 밑에 있다. 앱은 물 양(`Basin::level`)을 투명도로 곱한다.
pub fn basin_image(cells: &[Vec2], deep: bool) -> (Image, Vec2) {
    let cs = cell_coords(cells);
    let x0 = cs.iter().map(|c| c.0).min().unwrap_or(0) - 1;
    let y0 = cs.iter().map(|c| c.1).min().unwrap_or(0) - 1;
    let x1 = cs.iter().map(|c| c.0).max().unwrap_or(0) + 2;
    let y1 = cs.iter().map(|c| c.1).max().unwrap_or(0) + 2;
    let (w, h) = ((x1 - x0) * T, (y1 - y0) * T);
    let m = |cx: i32, cy: i32| f32::from(u8::from(cs.contains(&(cx, cy))));
    let mut mask = vec![false; (w * h) as usize];
    for py in 0..h {
        for px in 0..w {
            let (x, y) = (px + x0 * T, py + y0 * T);
            let u = (x as f32 + 0.5) / T as f32 - 0.5;
            let v = (y as f32 + 0.5) / T as f32 - 0.5;
            let (ci, cj) = (u.floor() as i32, v.floor() as i32);
            let (fu, fv) = (u - ci as f32, v - cj as f32);
            let top = m(ci, cj) + (m(ci + 1, cj) - m(ci, cj)) * fu;
            let bot = m(ci, cj + 1) + (m(ci + 1, cj + 1) - m(ci, cj + 1)) * fu;
            let f = top + (bot - top) * fv;
            let n = (vnoise(x as f32, y as f32, 7.0, 79) - 0.5) * 0.26;
            mask[(py * w + px) as usize] = f + n > 0.5;
        }
    }
    let is_water = |x: i32, y: i32| {
        let (px, py) = (x - x0 * T, y - y0 * T);
        px >= 0 && py >= 0 && px < w && py < h && mask[(py * w + px) as usize]
    };
    let pal = palette(Biome::Meadow);
    let mut img = Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    for py in 0..h {
        for px in 0..w {
            if !mask[(py * w + px) as usize] {
                continue;
            }
            let (x, y) = (px + x0 * T, py + y0 * T);
            // 막는 물(수위·마당의 물)은 깊은 물의 한 단 어두운 빛, 걸어 건너는 개울(0374)은 웅덩이와 같은 얕은 빛.
            let c = water_px(&pal, x, y, &is_water, &|x, y| deep && is_water(x, y));
            img.set_pixel(px as u32, py as u32, Color::from_rgba(c.0, c.1, c.2, 255));
        }
    }
    (img, vec2((x0 * T) as f32, (y0 * T) as f32))
}

/// 물살 칸의 굽기 열쇠(0275): `key`와 XOR한다.
pub fn water_key(cells: impl IntoIterator<Item = Vec2>) -> u64 {
    cells.into_iter().fold(0x0057_4311_u64, |h, c| {
        (h ^ (c.x as u64 ^ ((c.y as u64) << 20))).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

/// 벼랑 앞면 한 px: 흙 지층·박힌 돌·늘어진 뿌리, 맨 아래 그늘, 옆 가장자리 테두리.
fn face_px(
    p: &Palette,
    x: i32,
    y: i32,
    depth: u16,
    is_solid: &impl Fn(i32, i32) -> bool,
    is_face: &impl Fn(i32, i32) -> bool,
) -> Rgb {
    // 옆이 바닥이면 테두리.
    if !is_solid(x - 1, y) || !is_solid(x + 1, y) {
        return OUT;
    }
    if depth == 0 {
        return p.face[3];
    }
    // 윗면에서 내려온 잎·풀(1~3px, 들쭉날쭉).
    let from_top = FACE - 1 - depth;
    let above_top = is_solid(x, y - 1 - from_top as i32) && !is_face(x, y - 1 - from_top as i32);
    if above_top {
        let drip = 1 + (hash(x, 0, 31) % 3) as u16;
        if from_top < drip {
            return if from_top + 1 == drip {
                p.top[2]
            } else {
                p.top[0]
            };
        }
        if from_top == drip {
            return p.face[3];
        }
    }
    // 늘어진 뿌리.
    let col = x.div_euclid(7);
    if rnd(col, 0, 33) < p.roots_on_face {
        let x0 = col as f32 * 7.0 + 3.0 + ((y as f32) * 0.45 + col as f32).sin() * 1.2;
        let dx = x as f32 - x0;
        let len = 6 + (hash(col, 0, 34) % 10) as u16;
        if from_top < len && (0.0..1.0).contains(&dx) {
            return ROOT[0];
        }
        if from_top < len && (1.0..2.0).contains(&dx) {
            return ROOT[1];
        }
    }
    if depth == 1 {
        return p.face[1];
    }
    // 지층(물결치는 가로 줄)과 박힌 돌.
    let band = (y as f32 + (vnoise(x as f32, 0.0, 6.0, 35) - 0.5) * 4.0) / 5.0;
    if band.fract() < 0.2 {
        return p.face[1];
    }
    let (bx, by) = (x.div_euclid(3), y.div_euclid(2));
    if rnd(bx, by, 36) < 0.07 {
        return if y.rem_euclid(2) == 0 {
            p.face[2]
        } else {
            p.face[3]
        };
    }
    p.face[0]
}

/// 벽 윗면 한 px: 덤불(빛·그늘이 있는 잎 뭉치) 또는 돌, 뿌리 줄, 바닥과 닿는 테두리.
fn top_px(
    p: &Palette,
    x: i32,
    y: i32,
    is_solid: &impl Fn(i32, i32) -> bool,
    is_face: &impl Fn(i32, i32) -> bool,
) -> Rgb {
    let open = |x: i32, y: i32| !is_solid(x, y);
    if open(x - 1, y) || open(x + 1, y) || open(x, y - 1) || (open(x, y + 1) && !is_face(x, y + 1))
    {
        return OUT;
    }
    // 위가 열린 가장자리 바로 안쪽: 밝은 줄(빛 받는 쪽).
    if open(x, y - 2) || open(x - 2, y) {
        return p.top[3];
    }
    let (xf, yf) = (x as f32, y as f32);
    if p.roots_on_top {
        let ridge = (vnoise(xf, yf, 13.0, 41) - 0.5).abs();
        if ridge < 0.022 {
            return ROOT[0];
        }
        if ridge < 0.034 {
            return ROOT[1];
        }
    }
    if p.stone_top {
        // 돌: 큰 덩어리 + 금.
        let q = vnoise(xf, yf, 7.0, 42);
        let crack = (vnoise(xf, yf, 11.0, 43) - 0.5).abs() < 0.02;
        if crack {
            return p.top[2];
        }
        if rnd(x, y, 44) < 0.03 {
            return (88, 128, 90);
        }
        return if q > 0.6 { p.top[1] } else { p.top[0] };
    }
    // 덤불: 잎 뭉치의 밝기 차(왼쪽 위가 빛).
    let q = vnoise(xf, yf, 4.0, 45);
    let shade = q - vnoise(xf + 1.6, yf + 1.6, 4.0, 45);
    if shade > 0.09 {
        p.top[3]
    } else if shade < -0.09 {
        p.top[2]
    } else if q > 0.55 {
        p.top[1]
    } else {
        p.top[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> Grid {
        let mut g = Grid::filled(20, 12, Cell::Wall);
        for y in 2..11 {
            for x in 1..19 {
                g.set(x, y, Cell::Floor);
            }
        }
        g
    }

    /// 칸 가운데 ±4px는 늘 제 칸 쪽이다(벽 그림이 걷는 곳을 가리지 않고, 벽은 벽으로 보인다).
    #[test]
    fn cell_centers_keep_their_side() {
        let g = room();
        let solid = shape(&g);
        let w = g.w * 16;
        for cy in 0..g.h {
            for cx in 0..g.w {
                let wall = g.get(cx, cy) == Cell::Wall;
                for (dx, dy) in [(0, 0), (-4, 0), (4, 0), (0, -4), (0, 4)] {
                    let (x, y) = ((cx * 16 + 8) as i32 + dx, (cy * 16 + 8) as i32 + dy);
                    assert_eq!(solid[y as usize * w + x as usize], wall, "칸 ({cx}, {cy})");
                }
            }
        }
        for b in [
            Biome::Meadow,
            Biome::Roots,
            Biome::Deep,
            Biome::Silk,
            Biome::Water,
        ] {
            let img = bake(
                &g,
                b,
                &[(vec2(160.0, 40.0), vec2(160.0, 100.0))],
                None,
                None,
            );
            assert_eq!(
                (img.width as usize, img.height as usize),
                (g.w * 16, g.h * 16)
            );
        }
    }

    /// 나눠 구워도(한 줄마다 멈춰도) 한 번에 구운 것과 같은 그림이다(0068).
    /// 굴 바닥 조용히(0346): 싸우는 곳이 아니면 예전 그대로, 굴이면 장식은 예전 것의 부분집합(자리·종류는 같고 덜어 낼 뿐).
    #[test]
    fn calm_dens_only_thin_the_floor() {
        for b in [
            Biome::Meadow,
            Biome::Roots,
            Biome::Deep,
            Biome::Silk,
            Biome::Water,
        ] {
            assert_eq!(calm(b, false), LOUD);
            let c = calm(b, true);
            assert!(c.speck < 1.0 && c.grain < 1.0 && c.glow <= 6 && c.bits < 6);
            let (mut loud, mut quiet) = (0, 0);
            for cy in 0..40 {
                for cx in 0..40 {
                    let a = decor_at(b, cx, cy, false);
                    if let Some(q) = decor_at(b, cx, cy, true) {
                        assert_eq!(Some(q), a, "{b:?} {cx},{cy}");
                        quiet += 1;
                    }
                    loud += usize::from(a.is_some());
                }
            }
            assert!(quiet * 2 <= loud + 40, "{b:?}: {quiet} / {loud}");
        }
    }

    #[test]
    fn baking_in_steps_matches_one_go() {
        let g = room();
        let tiles = Image::gen_image_color(512, 512, Color::new(0.5, 0.6, 0.4, 1.0));
        let paths = [(vec2(40.0, 60.0), vec2(250.0, 150.0))];
        let whole = bake(&g, Biome::Meadow, &paths, Some(&tiles), None);
        let mut k = Baker::new(&g, Biome::Meadow, &paths, &[]);
        let mut steps = 0;
        while !k.step(Some(&tiles), None, &mut || true) {
            steps += 1;
        }
        assert!(steps > 100, "멈춘 횟수 {steps}");
        assert_eq!(k.finish().bytes, whole.bytes);
        // 물살 칸을 구워도 같다(0275), 물이 바닥 그림을 바꾼다.
        let water = [vec2(40.0, 56.0), vec2(56.0, 56.0), vec2(72.0, 56.0)];
        let mut one = Baker::new(&g, Biome::Water, &paths, &[]).with_water(&water);
        one.step(Some(&tiles), None, &mut || false);
        let one = one.finish();
        let mut k = Baker::new(&g, Biome::Water, &paths, &[]).with_water(&water);
        while !k.step(Some(&tiles), None, &mut || true) {}
        assert_eq!(k.finish().bytes, one.bytes);
        let dry = bake(&g, Biome::Water, &paths, Some(&tiles), None);
        assert_ne!(dry.bytes, one.bytes);
    }

    /// 깊은 물(0368): 같은 물 덩어리 안에서 깊은 칸 가운데가 얕은 칸 가운데보다 어둡고, 깊은 칸이 없으면
    /// 굽기가 그대로다(1장 물길 굴·마을 물길은 점 하나 안 바뀐다). 나눠 구워도 같다.
    #[test]
    fn deep_water_bakes_darker_than_pools() {
        let g = room();
        let tiles = Image::gen_image_color(512, 512, Color::new(0.5, 0.6, 0.4, 1.0));
        let cell = |x: i32, y: i32| crate::map::cell_center(x as usize, y as usize);
        let mut water = Vec::new();
        let mut deep = Vec::new();
        for y in 3..10 {
            for x in 2..18 {
                water.push(cell(x, y));
                if x >= 10 {
                    deep.push(cell(x, y));
                }
            }
        }
        let plain = {
            let mut k = Baker::new(&g, Biome::Meadow, &[], &[]).with_water(&water);
            k.step(Some(&tiles), None, &mut || false);
            k.finish()
        };
        let none = {
            let mut k = Baker::new(&g, Biome::Meadow, &[], &[])
                .with_water(&water)
                .with_deep(&[]);
            k.step(Some(&tiles), None, &mut || false);
            k.finish()
        };
        assert_eq!(plain.bytes, none.bytes);
        let one = {
            let mut k = Baker::new(&g, Biome::Meadow, &[], &[])
                .with_water(&water)
                .with_deep(&deep);
            k.step(Some(&tiles), None, &mut || false);
            k.finish()
        };
        let mut k = Baker::new(&g, Biome::Meadow, &[], &[])
            .with_water(&water)
            .with_deep(&deep);
        while !k.step(Some(&tiles), None, &mut || true) {}
        assert_eq!(k.finish().bytes, one.bytes);
        // 칸 한가운데 둘레 8×8 px의 평균 밝기.
        let lum = |img: &Image, cx: i32, cy: i32| {
            let mut sum = 0u32;
            for y in cy * T + 4..cy * T + 12 {
                for x in cx * T + 4..cx * T + 12 {
                    let i = (y as usize * img.width as usize + x as usize) * 4;
                    sum += u32::from(img.bytes[i])
                        + u32::from(img.bytes[i + 1])
                        + u32::from(img.bytes[i + 2]);
                }
            }
            sum / 64
        };
        let (shallow, deep_c) = (lum(&one, 5, 6), lum(&one, 14, 6));
        assert!(deep_c * 10 < shallow * 8, "깊은 {deep_c} · 얕은 {shallow}");
        assert_eq!(lum(&one, 5, 6), lum(&plain, 5, 6), "얕은 물은 그대로");
    }

    /// 팩 무늬 벼랑(2장 높낮이 시안): 한 칸 두께 벽만 단의 옆면이고, 팩이 없으면 코드 그림과 점 하나까지 같고,
    /// 팩이 있으면 옆면 칸은 칸 그대로 곧은 띠(들쭉날쭉하지 않다)로 굽는다.
    #[test]
    fn sunny_cliffs_are_straight_side_cells() {
        #[rustfmt::skip]
        let g = crate::map::parse(&[
            "##########",
            "#........#",
            "#........#",
            "#.######.#",
            "#........#",
            "#........#",
            "##########",
        ])
        .grid;
        let side = side_cells(&g);
        let at = |x: usize, y: usize| side[y * g.w + x];
        assert!((2..=7).all(|x| at(x, 3)), "가운데 줄은 옆면");
        assert!(
            !at(0, 3) && !at(4, 0) && !at(4, 6),
            "바깥 벽은 옆면이 아니다"
        );
        let drawn = bake(&g, Biome::Meadow, &[], None, None);
        let mut k = Baker::new(&g, Biome::Meadow, &[], &[]).with_cliff(Cliff::Sunny);
        k.step(None, None, &mut || false);
        assert_eq!(k.finish().bytes, drawn.bytes, "팩이 없으면 그대로");
        // 팩 대신 흙색 한 장: 옆면 칸(3줄)은 위 처마(풀, 4px 안) 아래로 다 흙빛(붉은 쪽이 초록보다 세다 — 박힌 돌·잔뿌리도),
        // 그 위아래 칸은 풀빛 바닥(곧은 띠).
        let sheet = Image::gen_image_color(1024, 1024, Color::from_rgba(183, 97, 69, 255));
        let mut k = Baker::new(&g, Biome::Meadow, &[], &[]).with_cliff(Cliff::Sunny);
        k.step(None, Some(&sheet), &mut || false);
        let img = k.finish();
        let px = |x: u32, y: u32| img.get_pixel(x, y);
        let soil = |c: Color| c.r > c.g;
        for x in 3 * 16..7 * 16 {
            for y in 3 * 16 + 5..4 * 16 {
                assert!(soil(px(x, y)), "옆면 칸 ({x},{y})");
            }
            assert!(!soil(px(x, 3 * 16)), "옆면 맨 윗줄은 늘어진 풀 ({x})");
            assert!(!soil(px(x, 3 * 16 - 4)), "위 칸은 바닥 ({x})");
            assert!(!soil(px(x, 4 * 16 + 1)), "아래 칸은 바닥 ({x})");
        }
    }

    /// 지도 가장자리가 바닥·물이어도(벽으로 두르지 않은 지도 — 떠내려가는 배, 0365) 팩 무늬 벼랑 굽기가 지도 밖을 읽지 않는다.
    /// 전에는 옆면 칸 곁을 살피다 지도 밖 번호를 읽어 웹 빌드가 멈췄다("지역 지도의 맨 아래 줄은 벽"으로 피해 가던 것).
    #[test]
    fn sunny_cliffs_bake_maps_with_open_edges() {
        #[rustfmt::skip]
        let g = crate::map::parse(&[
            "..........",
            "..######..",
            "..........",
            "..........",
        ])
        .grid;
        let sheet = Image::gen_image_color(1024, 1024, Color::from_rgba(183, 97, 69, 255));
        let mut k = Baker::new(&g, Biome::Meadow, &[], &[]).with_cliff(Cliff::Sunny);
        k.step(None, Some(&sheet), &mut || false);
        let img = k.finish();
        assert_eq!(img.width as usize, g.w * 16);
    }

    /// 물길 굴(0275) 굽기 미리 보기: `NAIL_WATER_PREVIEW=<경로>`면 물살 있는 첫 방을 RGBA 날것(폭·높이 머리 8바이트)으로 쓴다.
    /// `NAIL_WATER_PREVIEW=/tmp/w.rgba cargo test water_bake_preview -- --ignored`.
    #[test]
    #[ignore]
    fn water_bake_preview() {
        let Ok(out) = std::env::var("NAIL_WATER_PREVIEW") else {
            return;
        };
        let prm = crate::dungeon::Params {
            biome: Biome::Water,
            ..crate::dungeon::Params::new(1)
        };
        let seed: u64 = std::env::var("NAIL_WATER_SEED")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        let (_, room) = crate::dungeon::generate(seed, &prm);
        let g = room.grid.clone().unwrap();
        let tiles =
            Image::from_file_with_format(include_bytes!("../assets/art/tiles.png"), None).unwrap();
        let water: Vec<Vec2> = room
            .streams
            .iter()
            .map(|s| s.0)
            .chain(room.pools.iter().copied())
            .collect();
        let mut k = Baker::new(&g, Biome::Water, &[], &[]).with_water(&water);
        k.step(Some(&tiles), None, &mut || false);
        let img = k.finish();
        let c = water[0];
        let (rw, rh) = (
            crate::dungeon::ROOM_W as i32 * T,
            crate::dungeon::ROOM_H as i32 * T,
        );
        let (rx, ry) = ((c.x as i32 / rw) * rw, (c.y as i32 / rh) * rh);
        let mut bytes = Vec::new();
        bytes.extend((rw as u32).to_le_bytes());
        bytes.extend((rh as u32).to_le_bytes());
        for y in ry..ry + rh {
            let i = (y as usize * img.width as usize + rx as usize) * 4;
            bytes.extend_from_slice(&img.bytes[i..i + rw as usize * 4]);
        }
        std::fs::write(out, bytes).unwrap();
    }

    /// 던전 크기(100×60칸) 굽기 시간. `cargo test --release bake_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bake_speed() {
        let mut g = Grid::filled(100, 60, Cell::Wall);
        for (ox, oy) in [(0, 0), (20, 0), (40, 12), (20, 12), (60, 24), (40, 24)] {
            for y in 2..11 {
                for x in 1..19 {
                    g.set(ox + x, oy + y, Cell::Floor);
                }
            }
        }
        let t = std::time::Instant::now();
        let _ = bake(&g, Biome::Roots, &[], None, None);
        println!("bake 100×60: {:?}", t.elapsed());
    }

    #[test]
    fn baked_wall_key_updates_on_live_edits_and_reuses_revisited_layout() {
        let mut g = room();
        let before = key(&g, Biome::Meadow, &[]);
        // 같은 격자를 쓰는 살아 있는 방에서 저장점·문·출구를 바꾸어도 바닥은 같다.
        for cell in [Cell::Save, Cell::Door, Cell::Exit] {
            g.set(5, 5, cell);
            assert_eq!(key(&g, Biome::Meadow, &[]), before);
        }
        g.set(5, 5, Cell::Wall);
        assert_ne!(key(&g, Biome::Meadow, &[]), before);
        g.set(5, 5, Cell::Floor);
        assert_eq!(key(&g, Biome::Meadow, &[]), before);
        let path = [(vec2(24.0, 24.0), vec2(64.0, 24.0))];
        assert_ne!(key(&g, Biome::Meadow, &path), before);
    }

    /// 같은 지도면 같은 열쇠, 벽 하나가 바뀌면 다른 열쇠. 출구가 생겨도(바닥 → 출구) 열쇠는 같다.
    #[test]
    fn key_ignores_dynamic_cells() {
        let g = room();
        let k = key(&g, Biome::Meadow, &[]);
        let mut e = g.clone();
        e.set(5, 5, Cell::Exit);
        assert_eq!(key(&e, Biome::Meadow, &[]), k);
        let mut wl = g.clone();
        wl.set(5, 5, Cell::Wall);
        assert_ne!(key(&wl, Biome::Meadow, &[]), k);
        assert_ne!(key(&g, Biome::Deep, &[]), k);
    }
}
