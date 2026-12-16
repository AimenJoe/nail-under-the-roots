//! 월드의 연출(0307 R46): 입자·빛·고리(`Fx`·`FxKind`), 충격파 `Wave`, 어둠 `Gloom`, 장면 장치 `Cue`와 그것을 내는 월드 메서드.

use super::*;

#[derive(Debug, Clone, Copy)]
pub enum FxKind {
    Ring {
        r0: f32,
        r1: f32,
        color: Color,
    },
    Spark {
        color: Color,
    },
    /// 먼지·연기(0081): 채운 동그라미가 커지며 옅어진다.
    Puff {
        r0: f32,
        r1: f32,
        color: Color,
    },
    /// 흙덩이(0081): 높이 `z`로 튀어 올랐다가 떨어져 한 번 통 튄다. 바닥엔 그림자.
    Clod {
        color: Color,
        z: f32,
        vz: f32,
    },
    /// 보이지 않는 잠깐의 빛(0398): 그림 없이 둘레만 밝힌다 — 센 타가 충격 그림을 벽 쿵에 넘긴 뒤에도 어두운 굴을 밝히게.
    /// 빛은 `render/lights.rs impact_lights`가 읽는다.
    Flash,
    /// 반짝임(0081): 십자 빛이 커졌다 줄어든다(주운 것·상자).
    Glint {
        color: Color,
    },
    /// 풀려 흩어지는 보라 실(0081): 쓰러진 이웃에서 실이 빠져나가 위로 떠오르며 사라진다(0037 이야기).
    Thread {
        angle: f32,
        len: f32,
    },
    /// 꽃잎(0159): 팔랑이며 천천히 내려앉는다. `phase`는 흔들림의 위상.
    Petal {
        color: Color,
        phase: f32,
    },
    /// 벤 풀잎(0344): 높이 `z`로 튀어 오르며 돌고(`turn` — 잎의 기울기), 팔랑이며 내려앉아 잠깐 누워 있다가 옅어진다.
    Blade {
        color: Color,
        z: f32,
        vz: f32,
        turn: f32,
    },
    /// 깨진 소품의 밑동(0327): 부순 자리에 들쭉날쭉한 아랫부분이 `WRECK_TIME` 남았다가 옅어진다. 바닥 높이라
    /// 정렬 그리기 전에 따로 그린다(`render/props.rs draw_wrecks`), `draw_fx`는 건너뛴다.
    Wreck {
        b: crate::room::Breakable,
    },
    /// 팩 효과 그림 한 번(0346, `vfx.rs`): 센 타의 충격·쓰러짐의 연기·받아치기의 반짝 터짐. 그림이 없으면 안 그린다
    /// (같은 자리의 코드 고리·불똥은 늘 함께 낸다). `turn`은 시계 방향 4분의 1 바퀴 수.
    Sheet {
        vfx: crate::vfx::Vfx,
        turn: u8,
        flip: bool,
    },
    /// 화면을 휘는 충격 고리(0382, PoE의 화면 굽힘): 그림이 아니라 올리는 패스가 `r1`까지 퍼지는 고리 자리의 점을
    /// 통째로 민다(`render::shock`). 월드는 자리만 낸다 — `draw_fx`는 건너뛴다.
    /// 큰 날개 그림자(0440 B-8): 하늘을 지나는 황새의 그림자가 땅을 가로지른다. 그림은 `render/fx.rs draw_wing_shadow`.
    Wing,
    Shock {
        r1: f32,
    },
}

pub struct Fx {
    pub pos: Vec2,
    pub vel: Vec2,
    pub time: f32,
    pub dur: f32,
    pub kind: FxKind,
}

/// 퍼지는 고리(토끼풀의 충격파 0165, 소금쟁이의 물결 0275 P4). 고리가 지나는 순간 한 번 아프다(땅속·깡충은 안 맞는다).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    pub pos: Vec2,
    pub time: f32,
    pub hit: bool,
    /// 다 퍼진 반지름·퍼지는 시간·미는 세기.
    pub r: f32,
    pub dur: f32,
    pub knock: f32,
    /// 물결(소금쟁이): 그림이 물빛이고, 잡몹 피해로 친다.
    pub ripple: bool,
}

impl Wave {
    pub fn thump(pos: Vec2) -> Self {
        Self {
            pos,
            time: 0.0,
            hit: false,
            r: t::CLOVER_WAVE_R,
            dur: t::CLOVER_WAVE_TIME,
            knock: t::CLOVER_WAVE_KNOCK,
            ripple: false,
        }
    }

    pub fn ripple(pos: Vec2, on_water: bool) -> Self {
        Self {
            pos,
            time: 0.0,
            hit: false,
            r: crate::enemy::ripple_radius(on_water),
            dur: t::RIPPLE_TIME,
            knock: t::RIPPLE_KNOCK,
            ripple: true,
        }
    }

    /// 무무의 꼬리 물결(0275 P5): 소금쟁이 것보다 크고 세다(물빛 그림·잡몹 피해가 아니라 보스 피해). `time`이 음수면 그만큼 뒤에 퍼진다.
    pub fn slam(pos: Vec2, time: f32) -> Self {
        Self {
            pos,
            time,
            hit: false,
            r: t::MUMU_WAVE_R,
            dur: t::MUMU_WAVE_TIME,
            knock: t::MUMU_WAVE_KNOCK,
            ripple: true,
        }
    }

    /// 지금 고리의 반지름(아직 안 퍼졌으면 0).
    pub fn radius(&self) -> f32 {
        self.r * (self.time / self.dur).clamp(0.0, 1.0)
    }
}

/// 컷씬이 덮는 어둠(0159): 환경 어둠과 별개로 `at` 둘레 `radius`만 밝고 바깥은 `amount`만큼 검다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gloom {
    pub amount: f32,
    pub at: Vec2,
    pub radius: f32,
}

impl Gloom {
    pub const NONE: Gloom = Gloom {
        amount: 0.0,
        at: Vec2::ZERO,
        radius: 70.0,
    };
}

/// 컷씬에서 부르는 이펙트 묶음(0159). 스크립트는 자리와 이름만 적고, 어떻게 보이는지는 월드가 안다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cue {
    /// 실이 풀린다: 쓰러진 자리에서 보라 실이 한 올씩 빠져나가고 흰 고리·반짝임. 돌아오는 이웃.
    Unbind,
    /// 꽃잎이 흩날린다(모모). `true`면 핀 꽃의 분홍, 아니면 시든 꽃잎.
    Petals(bool),
    /// 물든 것이 일어선다: 보라 고리 + 어두운 먼지 + 땅 울림.
    Rise,
    /// 반짝임 한 줌(돌아온 이웃이 나타날 때).
    Sparkle,
    /// 굴 속으로 사라진다(0163, 모모 도망): 흙 튐 + 어두운 먼지 + 실 몇 올, 파고드는 소리.
    Vanish,
    /// 실에 감겨 잠긴다(0163): 보라 고리가 조여 오고 실이 휘감는다, 땅 울림.
    Wrap,
    /// 어둠 속 눈빛(0164): 보라 빛 두 점이 천천히 깜빡인다(나타나기 전).
    Eyes,
    /// 떠난 자리에 꽃잎이 흩날린다(0164). 주울 꽃잎은 남기지 않는다 — 첫 발톱 바로 옆이라 길의 꽃잎과 겹쳤다(0194).
    Leave,
    /// 길에 시든 꽃잎 하나(0190): 이펙트 없이 `at`에 — 모모가 지나간 자국(보리 공터 앞 길, `field::petal_road`).
    /// 밟으면 토스트 + 도감 '???'. 오프닝의 줍는 꽃잎은 이것 하나(0194).
    Trail,
    /// 아기들의 고치가 풀린다(0165): 고치마다 실이 풀리고 반짝임·분홍 꽃잎, 고치가 없어진다.
    Hatch,
    /// 콩이가 뿌리 문을 밀어 연다(2장 프롤로그 P-3, 0336): 흙먼지·흙덩이·땅 울림, 마을의 뿌리 문 칸이 트인다.
    /// 기록(`c2.open`)은 장면이 시작될 때 앱이 이미 적었다 — 이것은 월드의 마을 모습을 그 기록에 맞출 뿐이다.
    RootOpen,
    /// 휙 — 맴도는 바람 한 줄기(2장 H-2, 0342): 풀 부스러기가 둘레를 돌며 날리고 바람 소리.
    Gust,
    /// 딱딱 — 풀린 뒤의 황새가 부리를 친다(0352): 나무 두드리는 소리 둘과 부리 끝에 작은 흰 점 둘.
    Clack,
    /// 라미의 판자를 걷는다(false)·세운다(true, 흙먼지 조금) — H-8(0351). 기록이 정한 판자를 장면 동안만 가린다.
    Board(bool),
    /// 철썩 — 둑 위의 다루가 납작한 꼬리로 물을 친다(W-3, M5-2): 물방울 한 줌·물 고리·짧은 흔들림, 다루는 꼬리 치기 칸.
    TailSlap,
    /// 물벽(W-3 끝): 둑 위에서 물이 쏟아져 둘을 덮치고 아래로 떠밀어 간다 — 큰 물 고리·물방울·흔들림, 그리고 어두워졌다가
    /// 나루(②)의 떠밀려 닿는 자리 `1`로. 닿으면 `AdvEvent::Venture(Fact::Washed)`(앱이 `jam`을 끝낸다).
    Wash,
    /// 나룻배로 간다(0365): 밧줄이 풀린 배에 뛰어오른다(W-4 첫 토막 뒤) · 배가 섬에 얹힌다(둘째 토막 끝) —
    /// 갈 곳은 기록(`lore::boat_trip`, `World::take_boat`). 장면 앞에서 기록을 먼저 적는다.
    Boat,
    /// 콩이를 디딤돌로 둑 허리의 마지막 턱을 오른다(0371, `World::climb_weir`).
    Climb,
    /// 승강 바구니로 간다(0411): 새 바구니에 올라 첫 오름(C-6) · 꼭대기에 닿는다 — 갈 곳은 기록(`lore::lift_trip`,
    /// `World::take_lift`). 장면 앞에서 기록을 먼저 적는다.
    Lift,
    /// 물문을 낸다(W-7, 0374 — `World::open_gate`): 물소리·물보라, 서쪽 못가의 물이 빠지기 시작한다.
    Gate,
    /// 나무껍질이 안에서부터 뚫린다(C-2, 0406): 줄기 곁에서 나무 부스러기가 튀고 쿵 — 수수가 파고 나온다.
    BarkBurst,
    /// 꼭대기의 까치 둥지에서 뭔가 햇빛에 번쩍(C-2 끝, 0406): 반짝임과 '팅' — `quarrel`을 끝내는 `Fact::NestSeen`.
    NestGlint,
    /// 길머리 선반 곁의 윗마을 방울을 친다(C-8, 0414 — `World::ring_bell`): 맑은 한 소리, 방울이 흔들리고 반짝임 둘.
    Bell,
    /// 풀린 조청 할배가 줄다리 한끝(`6`)에 가 앉는다(B-6 끝 → B-7, 0440 — `World::seat_warden`). 어두워진 동안 부른다.
    WardenSeat,
    /// 큰 날개 그림자가 지나간다(B-8, 0440): 황새 모양 그림자가 `at` 곁을 서쪽에서 동쪽으로 가로지르고, 휙 + 딱 한 번.
    Wings,
}

pub(crate) fn ring(pos: Vec2, r0: f32, r1: f32, dur: f32, color: Color) -> Fx {
    Fx {
        pos,
        vel: Vec2::ZERO,
        time: 0.0,
        dur,
        kind: FxKind::Ring { r0, r1, color },
    }
}

/// 팩 효과 그림 한 번(0346): 길이는 그림의 칸 수 ÷ 초당 칸.
pub(crate) fn sheet(pos: Vec2, vfx: crate::vfx::Vfx, turn: u8, flip: bool) -> Fx {
    Fx {
        pos,
        vel: Vec2::ZERO,
        time: 0.0,
        dur: vfx.dur(),
        kind: FxKind::Sheet { vfx, turn, flip },
    }
}

/// 화면을 휘는 충격 고리 하나(0382).
pub(crate) fn shock(pos: Vec2, r1: f32, dur: f32) -> Fx {
    Fx {
        pos,
        vel: Vec2::ZERO,
        time: 0.0,
        dur,
        kind: FxKind::Shock { r1 },
    }
}

/// 팩 효과 그림의 앞 `frames`칸만(0403): 센 타의 맞는 순간 — 충격 그림의 꽉 찬 흰·파란 터짐(앞 세 칸)만 보이고, 점 동그라미·
/// 흩어지는 조각(뒤 칸)은 벽 쿵 몫으로 남긴다. 길이를 앞 칸까지로 잘라 거기서 끝난다.
pub(crate) fn sheet_head(pos: Vec2, vfx: crate::vfx::Vfx, frames: u32, turn: u8) -> Fx {
    let sp = vfx.spec();
    Fx {
        dur: frames.min(sp.frames) as f32 / sp.fps,
        ..sheet(pos, vfx, turn, false)
    }
}

/// 센 타의 타격 그림 — 맞는 순간에 보이는 충격 그림 칸 수(0403, 7칸 가운데 앞 3 = 0.125초).
pub(crate) const HEAVY_POP_FRAMES: u32 = 3;

/// 잠깐의 빛(0398, `FxKind::Flash`).
pub(super) fn flash(pos: Vec2, dur: f32) -> Fx {
    Fx {
        pos,
        vel: Vec2::ZERO,
        time: 0.0,
        dur,
        kind: FxKind::Flash,
    }
}

/// 효과가 이만큼 넘으면 먼지 같은 꾸밈 효과는 건너뛴다(타격 효과는 그대로).
pub(super) const FX_SOFT_CAP: usize = 300;
pub(super) const STEP_DUST_EVERY: f32 = 12.0;
pub(super) const CLOD_GRAVITY: f32 = 360.0;
/// 먼지·연기 `n`개: `spread` 반경 안 아무 데서, 천천히 퍼진다.
pub(crate) fn puff(fx: &mut Vec<Fx>, pos: Vec2, n: usize, color: Color, size: f32, dur: f32) {
    for _ in 0..n {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        let off = vec2(ang.cos(), ang.sin()) * rand::gen_range(0.0, size);
        fx.push(Fx {
            pos: pos + off,
            vel: off * 2.0 + vec2(0.0, -6.0),
            time: 0.0,
            dur: dur * rand::gen_range(0.8, 1.2),
            kind: FxKind::Puff {
                r0: size * 0.5,
                r1: size * 1.3,
                color,
            },
        });
    }
}

/// 벤 풀잎 `n`개(0344): 벤 쪽(`dir`)으로 치우쳐 튀어 오르고, 팔랑이며 내려앉는다. 색은 `colors`에서 번갈아.
pub(crate) fn clippings(fx: &mut Vec<Fx>, pos: Vec2, dir: Vec2, n: usize, colors: &[Color]) {
    for i in 0..n {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        let spread = vec2(ang.cos(), ang.sin() * 0.6) * rand::gen_range(10.0, 34.0);
        fx.push(Fx {
            pos: pos + vec2(rand::gen_range(-6.0, 6.0), rand::gen_range(-4.0, 4.0)),
            vel: spread + dir * rand::gen_range(14.0, 30.0),
            time: 0.0,
            dur: rand::gen_range(0.9, 1.4),
            kind: FxKind::Blade {
                color: colors[i % colors.len().max(1)],
                z: rand::gen_range(3.0, 8.0),
                vz: rand::gen_range(40.0, 75.0),
                turn: rand::gen_range(0.0, std::f32::consts::TAU),
            },
        });
    }
}

/// 흙덩이 `n`개: 사방으로 튀어 올랐다 떨어진다.
pub(crate) fn clods(fx: &mut Vec<Fx>, pos: Vec2, n: usize, color: Color, speed: f32) {
    for _ in 0..n {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        let sp = rand::gen_range(0.4, 1.0) * speed;
        fx.push(Fx {
            pos,
            vel: vec2(ang.cos(), ang.sin() * 0.6) * sp,
            time: 0.0,
            dur: rand::gen_range(0.45, 0.7),
            kind: FxKind::Clod {
                color,
                z: 2.0,
                vz: rand::gen_range(70.0, 130.0),
            },
        });
    }
}

/// 물 튀김(M5-2): 흙덩이처럼 튀어 올랐다 떨어지는 물방울 `n`개.
pub(crate) fn splash(fx: &mut Vec<Fx>, pos: Vec2, n: usize, speed: f32) {
    clods(fx, pos, n, SPLASH, speed);
}

/// 물 튀김·물 고리의 색: 밝은 물빛(불투명 — 바닥 위에서 탁해지지 않게).
pub(crate) const SPLASH: Color = Color::new(0.80, 0.93, 1.0, 1.0);

/// 벽에서 떨어져 나오는 흙·돌 조각(0397): `clods`처럼 튀어 올랐다 떨어지되, 벽 바깥쪽(`dir`) 반원으로만 날아간다.
pub(super) fn chips(fx: &mut Vec<Fx>, pos: Vec2, dir: Vec2, n: usize, color: Color, speed: f32) {
    let base = dir.y.atan2(dir.x);
    for _ in 0..n {
        let ang = base + rand::gen_range(-1.2, 1.2);
        let sp = rand::gen_range(0.5, 1.0) * speed;
        fx.push(Fx {
            pos,
            vel: vec2(ang.cos(), ang.sin()) * sp,
            time: 0.0,
            dur: rand::gen_range(0.4, 0.6),
            kind: FxKind::Clod {
                color,
                z: 4.0,
                vz: rand::gen_range(60.0, 110.0),
            },
        });
    }
}

/// 맞은 쪽(`dir`)으로 퍼지는 불똥.
pub(super) fn spray(fx: &mut Vec<Fx>, pos: Vec2, dir: Vec2, n: usize, color: Color, speed: f32) {
    let base = dir.y.atan2(dir.x);
    for _ in 0..n {
        let ang = base + rand::gen_range(-0.7, 0.7);
        let sp = rand::gen_range(0.5, 1.0) * speed;
        fx.push(Fx {
            pos,
            vel: vec2(ang.cos(), ang.sin()) * sp,
            time: 0.0,
            dur: rand::gen_range(0.1, 0.22),
            kind: FxKind::Spark { color },
        });
    }
}

pub(super) fn glint(pos: Vec2, color: Color, dur: f32) -> Fx {
    Fx {
        pos,
        vel: Vec2::ZERO,
        time: 0.0,
        dur,
        kind: FxKind::Glint { color },
    }
}

/// 쓰러진 이웃: 연기 조금 + 보라 실이 풀려 위로 흩어진다(0081). 이웃이 실에서 풀려나는 그림.
pub(super) fn unravel(fx: &mut Vec<Fx>, pos: Vec2, radius: f32) {
    puff(
        fx,
        pos,
        4,
        Color::new(0.45, 0.38, 0.50, 1.0),
        radius * 0.6,
        0.45,
    );
    for k in 0..5 {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        fx.push(Fx {
            pos: pos + vec2(ang.cos(), ang.sin()) * radius * 0.5,
            vel: vec2(ang.cos() * 18.0, -rand::gen_range(14.0, 30.0)),
            time: 0.0,
            dur: 0.7 + k as f32 * 0.06,
            kind: FxKind::Thread {
                angle: ang,
                len: rand::gen_range(4.0, 7.0),
            },
        });
    }
}

/// 꽃잎 흩날림(0159): 위로 튀었다가 팔랑이며 내려앉는다.
pub(super) fn petals(fx: &mut Vec<Fx>, pos: Vec2, n: usize, color: Color, speed: f32) {
    for k in 0..n {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        let sp = rand::gen_range(speed * 0.4, speed);
        fx.push(Fx {
            pos: pos + vec2(ang.cos() * 4.0, ang.sin() * 3.0),
            vel: vec2(ang.cos() * sp * 0.6, -sp - rand::gen_range(0.0, 20.0)),
            time: -0.02 * k as f32,
            dur: rand::gen_range(1.6, 2.6),
            kind: FxKind::Petal {
                color,
                phase: rand::gen_range(0.0, 6.0),
            },
        });
    }
}

pub(super) fn burst(fx: &mut Vec<Fx>, pos: Vec2, n: usize, color: Color, speed: f32) {
    for _ in 0..n {
        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
        let sp = rand::gen_range(0.3, 1.0) * speed;
        fx.push(Fx {
            pos,
            vel: vec2(ang.cos(), ang.sin()) * sp,
            time: 0.0,
            dur: rand::gen_range(0.15, 0.35),
            kind: FxKind::Spark { color },
        });
    }
}

impl World {
    /// 입자 효과 설정(0141): 지난번 뒤로 새로 생긴 장식 효과를 `effects` 비율만 남긴다. 난수를 쓰지 않고 몫을 쌓아
    /// 고르게 솎는다(0.5면 둘에 하나). 어디서 효과를 만들든(월드·모험·컷씬) 여기 한 곳에서 거른다.
    pub(super) fn thin_fx(&mut self) {
        let start = self.juice.fx_checked.min(self.juice.fx.len());
        if self.juice.effects < 1.0 {
            let mut i = start;
            while i < self.juice.fx.len() {
                // 고리(위험 표시)와 깨진 밑동(무엇이 깨졌는지)은 솎지 않는다.
                // 센 타·받아치기 그림(0346)도 세기를 알리는 표시라 남긴다.
                if matches!(
                    self.juice.fx[i].kind,
                    FxKind::Ring { .. }
                        | FxKind::Flash
                        | FxKind::Wreck { .. }
                        | FxKind::Shock { .. }
                        | FxKind::Wing
                        | FxKind::Sheet {
                            vfx: crate::vfx::Vfx::Impact | crate::vfx::Vfx::Parry,
                            ..
                        }
                ) {
                    i += 1;
                    continue;
                }
                self.juice.fx_acc += self.juice.effects.max(0.0);
                if self.juice.fx_acc >= 1.0 {
                    self.juice.fx_acc -= 1.0;
                    i += 1;
                } else {
                    self.juice.fx.remove(i);
                }
            }
        }
        self.juice.fx_checked = self.juice.fx.len();
    }

    /// 1-3. 드릴: 시동 중엔 불꽃이 모이고, 돌진 중엔 흙이 튀고 화면이 계속 떨린다.
    pub(super) fn drill_fx(&mut self) {
        // 드릴: 시동 중엔 불꽃이 모이고, 돌진 중엔 흙이 튀고 화면이 계속 떨린다.
        if let player::State::Drill { dir, time, .. } = self.player.state {
            let p = self.player.pos;
            if time < t::DRILL_REV {
                let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                let from = p + Vec2::from_angle(ang) * 20.0;
                self.juice.fx.push(Fx {
                    pos: from,
                    vel: (p - from) / 0.2,
                    time: 0.0,
                    dur: 0.2,
                    kind: FxKind::Spark { color: RAGE },
                });
            } else {
                self.juice.feel.add_trauma(t::DRILL_RIDE_SHAKE);
                let back = p - dir * 6.0;
                let side = vec2(-dir.y, dir.x) * rand::gen_range(-4.0, 4.0);
                self.juice.fx.push(Fx {
                    pos: back + side,
                    vel: -dir * rand::gen_range(40.0, 110.0) + side * 8.0,
                    time: 0.0,
                    dur: 0.3,
                    kind: FxKind::Spark { color: DIRT },
                });
            }
        }
    }

    /// 모으는 동안(0168) 발 쪽으로 빨려 드는 먼지.
    pub(super) fn charge_dust(&mut self, dt: f32) {
        // 모으는 동안(0168): 발 쪽으로 빨려 드는 먼지.
        if let player::State::Charging { .. } = self.player.state {
            self.juice.charge_fx_t += dt;
            while self.juice.charge_fx_t >= t::CHARGE_PULL_EVERY {
                self.juice.charge_fx_t -= t::CHARGE_PULL_EVERY;
                let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                let off = vec2(ang.cos(), ang.sin()) * t::CHARGE_PULL_R;
                let foot = self.player.pos + vec2(0.0, 4.0);
                self.juice.fx.push(Fx {
                    pos: foot + off,
                    vel: -off / 0.2,
                    time: 0.0,
                    dur: 0.2,
                    kind: FxKind::Spark {
                        color: self.biome.dust(),
                    },
                });
            }
        } else {
            self.juice.charge_fx_t = 0.0;
        }
    }

    /// 보스가 2단계로 깨어났다(0233): 멈칫 + 흔들림 + 쿵, 보라 실 고리 둘이 퍼지고 실 부스러기가 튄다.
    pub(super) fn rouse_fx(&mut self, at: Vec2) {
        self.juice.audio.play(sfx::Id::Impact);
        self.juice.audio.play(sfx::Id::Rumble);
        self.juice.feel.add_hitstop(t::BOSS_P2_HITSTOP);
        self.juice.feel.add_trauma(t::BOSS_P2_TRAUMA);
        self.juice.fx.push(ring(at, 6.0, 44.0, 0.45, THREAD));
        self.juice.fx.push(ring(at, 2.0, 26.0, 0.3, ROUSE));
        burst(&mut self.juice.fx, at, 14, THREAD, 120.0);
    }

    /// 모모가 숨는·튀어나오는 자리의 흙, 포자 구름·충격파·실 가닥의 시계.
    pub(super) fn enemy_dirt(&mut self, dt: f32, frozen: bool) {
        // 모모가 숨는·튀어나오는 자리에 흙.
        for e in &self.enemies {
            // 물방개(M5-3)는 흙을 내지 않는다 — 물보라는 `enemy::Event::Dive`가.
            if e.sp().behavior == crate::species::Behavior::Diver {
                continue;
            }
            match e.state {
                enemy::State::Under { time } if time <= dt => {
                    burst(&mut self.juice.fx, e.pos, 10, DIRT, 70.0);
                }
                enemy::State::Pop { time } if time <= dt => {
                    let r = e.contact_radius();
                    self.juice.fx.push(ring(e.pos, 4.0, r, 0.25, DIRT));
                    burst(&mut self.juice.fx, e.pos, 14, DIRT, 110.0);
                }
                enemy::State::Puff { time: 0.0 } => {
                    self.hazards.clouds.push(Cloud {
                        pos: e.pos,
                        time: 0.0,
                    });
                }
                _ => {}
            }
        }
        for c in self.hazards.clouds.iter_mut().filter(|_| !frozen) {
            c.time += dt;
        }
        self.hazards.clouds.retain(|c| c.time < t::SPORE_CLOUD_TIME);
        for c in self.hazards.pollen.iter_mut().filter(|_| !frozen) {
            c.time += dt;
        }
        self.hazards.pollen.retain(|c| c.time < t::POLLEN_TIME);
        // 민달팽이의 자국(0422): 기어가는 민달팽이 밑에 방울을 떨군다(곁에 방울이 없을 때만 — 멈춰 있으면 하나), 오래되면 마른다.
        for s in self.hazards.slime.iter_mut().filter(|_| !frozen) {
            s.age += dt;
        }
        self.hazards.slime.retain(|s| s.age < t::SLIME_TIME);
        let drops: Vec<Vec2> = self
            .enemies
            .iter()
            .filter(|e| e.alive && !e.asleep && e.kind == crate::enemy::Kind::Slug)
            .map(|e| e.pos)
            .filter(|p| {
                !self
                    .hazards
                    .slime
                    .iter()
                    .any(|s| s.pos.distance_squared(*p) < t::SLIME_GAP * t::SLIME_GAP)
            })
            .collect();
        if !frozen {
            self.hazards
                .slime
                .extend(drops.into_iter().map(|pos| Slime { pos, age: 0.0 }));
        }
        for wv in self.hazards.waves.iter_mut().filter(|_| !frozen) {
            wv.time += dt;
        }
        self.hazards.waves.retain(|w| w.time < w.dur + 0.25);
        if let Some((_, _, age)) = self.hazards.thread_lash.as_mut() {
            *age += dt;
        }
        if self
            .hazards
            .thread_lash
            .is_some_and(|(_, _, age)| age > 0.3)
        {
            self.hazards.thread_lash = None;
        }
    }

    /// 보간이 멈춘 화면(일시정지·히트스톱) 위에서 미끄러지지 않게 prev를 현재로 맞춘다.
    /// 입자 효과만 한 틱(컷씬에서도 돈다, 0159). 월드 틱의 6단계.
    pub fn tick_fx(&mut self, dt: f32) {
        for f in &mut self.juice.fx {
            f.time += dt;
            f.pos += f.vel * dt;
            match &mut f.kind {
                // 흙덩이는 공기 저항이 작고 중력으로 떨어진다. 바닥에 닿으면 한 번 작게 튀고 미끄러진다.
                FxKind::Clod { z, vz, .. } => {
                    f.vel *= 0.97;
                    *vz -= CLOD_GRAVITY * dt;
                    *z += *vz * dt;
                    if *z < 0.0 {
                        *z = 0.0;
                        *vz = -*vz * 0.35;
                        f.vel *= 0.5;
                    }
                }
                // 벤 풀잎: 오를 때는 빨리 돌고, 내려올 때는 공기에 걸려 천천히 팔랑인다. 땅에 닿으면 눕는다.
                FxKind::Blade { z, vz, turn, .. } => {
                    if *z > 0.0 {
                        *vz = (*vz - CLOD_GRAVITY * 0.45 * dt).max(-22.0);
                        *z = (*z + *vz * dt).max(0.0);
                        *turn += dt * if *vz > 0.0 { 14.0 } else { 6.0 };
                        f.vel *= 0.94;
                        f.vel.x += turn.sin() * 18.0 * dt;
                    } else {
                        f.vel = Vec2::ZERO;
                    }
                }
                // 실은 천천히 떠오른다.
                FxKind::Thread { angle, .. } => {
                    f.vel *= 0.95;
                    *angle += dt * 1.5;
                }
                // 꽃잎은 팔랑이며 가라앉는다: 옆으로 흔들리고 아래로 천천히.
                FxKind::Petal { phase, .. } => {
                    *phase += dt * 5.0;
                    f.vel.x = f.vel.x * 0.96 + phase.sin() * 14.0 * dt;
                    f.vel.y = (f.vel.y + 40.0 * dt).min(16.0);
                }
                // 날개 그림자(0440)는 곧게 같은 빠르기로 지나간다.
                FxKind::Wing => {}
                _ => f.vel *= 0.9,
            }
        }
        // 끝난 효과를 지운다. 이미 거른 것(앞쪽)이 몇 개 남는지 세어 둔다(thin_fx가 새것만 보게).
        let checked = self.juice.fx_checked;
        let (mut idx, mut kept) = (0, 0);
        self.juice.fx.retain(|f| {
            let keep = f.time < f.dur;
            if idx < checked && keep {
                kept += 1;
            }
            idx += 1;
            keep
        });
        self.juice.fx_checked = kept;
    }

    /// 컷씬 이펙트 묶음(0159)을 `at`에 낸다.
    pub fn cue(&mut self, cue: Cue, at: Vec2) {
        match cue {
            Cue::Unbind => {
                self.juice.audio.play(sfx::Id::Unbind);
                self.juice.feel.add_trauma(t::CUE_UNBIND_SHAKE);
                self.juice.fx.push(ring(at, 4.0, 30.0, 0.5, WHITE));
                self.juice.fx.push(ring(at, 2.0, 18.0, 0.35, THREAD));
                unravel(&mut self.juice.fx, at, 14.0);
                unravel(&mut self.juice.fx, at, 22.0);
                for k in 0..10 {
                    let ang = k as f32 / 10.0 * std::f32::consts::TAU;
                    let r = 6.0 + (k % 3) as f32 * 6.0;
                    let mut g = glint(
                        at + vec2(ang.cos() * r, ang.sin() * r - 4.0),
                        Color::new(1.0, 0.95, 0.85, 1.0),
                        0.6,
                    );
                    g.time = -0.05 * k as f32;
                    self.juice.fx.push(g);
                }
            }
            Cue::Petals(bloom) => {
                let color = if bloom {
                    Color::new(1.0, 0.70, 0.80, 1.0)
                } else {
                    Color::new(0.74, 0.56, 0.60, 1.0)
                };
                petals(&mut self.juice.fx, at, 18, color, 70.0);
            }
            Cue::Rise => {
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice.feel.add_trauma(t::CUE_RISE_SHAKE);
                self.juice.fx.push(ring(at, 26.0, 4.0, 0.5, THREAD));
                self.juice
                    .fx
                    .push(ring(at, 6.0, 40.0, 0.6, Color::new(0.5, 0.3, 0.6, 1.0)));
                puff(
                    &mut self.juice.fx,
                    at,
                    6,
                    Color::new(0.30, 0.22, 0.34, 1.0),
                    10.0,
                    0.7,
                );
                clods(&mut self.juice.fx, at, 8, DIRT, 70.0);
            }
            Cue::Vanish => {
                self.juice.audio.play(sfx::Id::Burrow);
                self.juice.feel.add_trauma(t::CUE_VANISH_SHAKE);
                self.juice.fx.push(ring(at, 16.0, 2.0, 0.35, THREAD));
                puff(
                    &mut self.juice.fx,
                    at,
                    5,
                    Color::new(0.30, 0.22, 0.34, 1.0),
                    8.0,
                    0.6,
                );
                clods(&mut self.juice.fx, at, 6, DIRT, 60.0);
                unravel(&mut self.juice.fx, at, 10.0);
            }
            Cue::Wrap => {
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice.feel.add_trauma(t::CUE_WRAP_SHAKE);
                for (k, r) in [48.0, 36.0, 24.0].into_iter().enumerate() {
                    let mut f = ring(at, r, 3.0, 0.7, THREAD);
                    f.time = -0.18 * k as f32;
                    self.juice.fx.push(f);
                }
                puff(
                    &mut self.juice.fx,
                    at,
                    8,
                    Color::new(0.24, 0.14, 0.34, 1.0),
                    12.0,
                    0.9,
                );
                unravel(&mut self.juice.fx, at, 18.0);
                unravel(&mut self.juice.fx, at, 28.0);
            }
            Cue::Eyes => {
                let violet = Color::new(0.80, 0.45, 1.0, 1.0);
                for (k, dx) in [-4.0, 4.0].into_iter().enumerate() {
                    let mut g = glint(at + vec2(dx, -6.0), violet, 1.6);
                    g.time = -0.1 * k as f32;
                    self.juice.fx.push(g);
                }
            }
            Cue::Trail => self.story.petals.push(at),
            Cue::Leave => {
                petals(
                    &mut self.juice.fx,
                    at,
                    6,
                    Color::new(0.74, 0.56, 0.60, 1.0),
                    30.0,
                );
            }
            Cue::Hatch => {
                self.juice.audio.play(sfx::Id::Unbind);
                let cocoons = std::mem::take(&mut self.hazards.cocoons);
                for (k, c) in cocoons.into_iter().enumerate() {
                    self.juice.fx.push(ring(c, 3.0, 22.0, 0.4, WHITE));
                    unravel(&mut self.juice.fx, c, 12.0);
                    petals(
                        &mut self.juice.fx,
                        c,
                        8,
                        Color::new(1.0, 0.70, 0.80, 1.0),
                        40.0,
                    );
                    for i in 0..5 {
                        let ang = i as f32 / 5.0 * std::f32::consts::TAU + k as f32;
                        let mut g =
                            glint(c + vec2(ang.cos() * 8.0, ang.sin() * 5.0 - 3.0), WHITE, 0.5);
                        g.time = -0.06 * i as f32;
                        self.juice.fx.push(g);
                    }
                }
            }
            Cue::RootOpen => {
                self.juice.audio.play(sfx::Id::Rumble);
                self.juice.feel.add_trauma(t::CUE_VANISH_SHAKE);
                puff(&mut self.juice.fx, at, 7, DIRT, 10.0, 0.9);
                clods(&mut self.juice.fx, at, 8, DIRT, 50.0);
                self.open_root_door();
            }
            Cue::Board(up) => {
                self.board_down = !up;
                if up {
                    self.juice.audio.play(sfx::Id::Step);
                    puff(&mut self.juice.fx, at, 4, DIRT, 6.0, 0.6);
                }
            }
            Cue::TailSlap => {
                self.daru_slap = Some(self.time);
                self.juice.audio.play(sfx::Id::Splash);
                self.juice.feel.add_trauma(t::CUE_VANISH_SHAKE);
                splash(&mut self.juice.fx, at + vec2(10.0, -2.0), 10, 60.0);
                self.juice
                    .fx
                    .push(ring(at + vec2(10.0, 0.0), 4.0, 22.0, 0.4, SPLASH));
            }
            Cue::Wash => {
                self.daru_slap = Some(self.time);
                self.juice.audio.play(sfx::Id::Wash);
                self.juice.feel.add_trauma(t::CUE_RISE_SHAKE);
                // 둑 위에서 쏟아진 물이 둘 쪽으로 밀려든다: 위에서 아래로 쏟아지는 물방울 줄기 + 둘 둘레의 큰 고리.
                let p = self.player.pos;
                for k in 0..5 {
                    let x = p.x + (k as f32 - 2.0) * 14.0;
                    let mut f = ring(vec2(x, p.y - 6.0), 3.0, 18.0, 0.5, SPLASH);
                    f.time = -0.06 * k as f32;
                    self.juice.fx.push(f);
                }
                splash(&mut self.juice.fx, p, 24, 110.0);
                splash(&mut self.juice.fx, at, 10, 70.0);
                self.washing = true;
                self.adv.way = Some(crate::wild::Way {
                    mark: ' ',
                    to: crate::wild::Spot::Region(crate::wild::FERRY),
                    arrive: Some('1'),
                });
                self.start_fade(crate::adventure::Transition::Way);
            }
            Cue::Boat => self.take_boat(),
            Cue::Lift => self.take_lift(),
            Cue::Climb => self.climb_weir(),
            Cue::Gate => self.open_gate(false),
            Cue::BarkBurst => self.bark_burst(at),
            Cue::NestGlint => self.nest_glint(at),
            Cue::Bell => self.ring_bell(),
            Cue::WardenSeat => self.seat_warden(),
            Cue::Wings => {
                self.juice.audio.play(sfx::Id::Dodge);
                self.juice.audio.play(sfx::Id::BeatTick);
                self.juice.fx.push(Fx {
                    pos: at + vec2(-t::WING_SHADOW_RUN, t::WING_SHADOW_RISE),
                    vel: vec2(t::WING_SHADOW_RUN * 2.0, -t::WING_SHADOW_RISE * 2.0)
                        / t::WING_SHADOW_TIME,
                    time: 0.0,
                    dur: t::WING_SHADOW_TIME,
                    kind: FxKind::Wing,
                });
            }
            Cue::Gust => {
                self.juice.audio.play(sfx::Id::Dodge);
                for k in 0..10 {
                    let ang = k as f32 / 10.0 * std::f32::consts::TAU;
                    let off = vec2(ang.cos() * 14.0, ang.sin() * 8.0);
                    // 시계 방향으로 돌며 바깥으로(맴도는 바람과 같은 쪽).
                    let vel = vec2(-ang.sin(), ang.cos()) * 70.0 + off * 1.5;
                    self.juice.fx.push(Fx {
                        pos: at + off - vec2(0.0, 6.0),
                        vel,
                        time: -0.03 * k as f32,
                        dur: 0.6,
                        kind: FxKind::Spark {
                            color: super::wild::GRASS_CHAFF,
                        },
                    });
                }
            }
            Cue::Clack => {
                self.juice.audio.play(sfx::Id::BeatTick);
                self.juice.audio.play(sfx::Id::WallHit);
                // 부리는 몸(발 자리)보다 높이, 바라보는 쪽 — 64칸 황새의 머리 언저리.
                for k in 0..2 {
                    let mut g = glint(
                        at + vec2(10.0 + 3.0 * k as f32, -34.0 - 2.0 * k as f32),
                        WHITE,
                        0.3,
                    );
                    g.time = -0.12 * k as f32;
                    self.juice.fx.push(g);
                }
            }
            Cue::Sparkle => {
                self.juice.audio.play(sfx::Id::Glowbug);
                for k in 0..6 {
                    let ang = k as f32 / 6.0 * std::f32::consts::TAU + 0.4;
                    let mut g = glint(
                        at + vec2(ang.cos() * 9.0, ang.sin() * 6.0 - 3.0),
                        WHITE,
                        0.5,
                    );
                    g.time = -0.06 * k as f32;
                    self.juice.fx.push(g);
                }
            }
        }
    }
}
