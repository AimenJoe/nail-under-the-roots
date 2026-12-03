//! 시안(화면 채우기): 배율은 정수 그대로 두고, 보이는 넓이만 화면이 정한다 — 시야 = 화면 ÷ 배율.
//! UI는 가운데 320×180 칸에 그대로 둔다(`margin`만큼 안쪽). 시험·로직의 기본값은 320×180.
use crate::tuning as t;
use macroquad::prelude::{vec2, Vec2};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

static W: AtomicU32 = AtomicU32::new(t::VIEW_W as u32);
static H: AtomicU32 = AtomicU32::new(t::VIEW_H as u32);
/// 시야 맞추기 끄기(F4, 앞뒤 견주기).
static OFF: AtomicBool = AtomicBool::new(false);

/// 가장 넓게·높게 보이는 한도. 16:9 · 16:10 · 4:3 화면은 정수 배율의 자투리까지 채우고(1536×864 → 384×216,
/// 1024×768 → 341×256), 그보다 긴 화면(21:9 · 긴 휴대폰)은 넘는 만큼 양옆을 비워 둔다 — 싸움에서 보이는 넓이가
/// 화면 따라 크게 달라지지 않게.
pub const MAX_W: f32 = 384.0;
pub const MAX_H: f32 = 256.0;

pub fn w() -> f32 {
    W.load(Relaxed) as f32
}
pub fn h() -> f32 {
    H.load(Relaxed) as f32
}
pub fn size() -> Vec2 {
    vec2(w(), h())
}
/// UI 칸(320×180)이 시야 안에서 놓이는 자리(게임 px).
pub fn margin() -> Vec2 {
    ((size() - vec2(t::VIEW_W, t::VIEW_H)) / 2.0).floor()
}
#[cfg(feature = "dev")]
pub fn toggle() {
    OFF.fetch_xor(true, Relaxed);
}

/// 화면 크기 → (정수 배율, 시야 너비, 시야 높이).
pub fn fit(sw: f32, sh: f32) -> (f32, u32, u32) {
    let scale = (sw / t::VIEW_W).min(sh / t::VIEW_H).floor().max(1.0);
    if OFF.load(Relaxed) {
        return (scale, t::VIEW_W as u32, t::VIEW_H as u32);
    }
    let vw = (sw / scale).floor().clamp(t::VIEW_W, MAX_W);
    let vh = (sh / scale).floor().clamp(t::VIEW_H, MAX_H);
    (scale, vw as u32, vh as u32)
}

/// 시야를 바꾼다. 바뀌었으면 참(렌더 타깃을 다시 만든다).
pub fn set(vw: u32, vh: u32) -> bool {
    let old = (W.swap(vw, Relaxed), H.swap(vh, Relaxed));
    old != (vw, vh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_keeps_integer_scale_and_only_grows() {
        for (sw, sh, want) in [
            (1920.0, 1080.0, (6.0, 320, 180)),
            (1920.0, 969.0, (5.0, 384, 193)),
            (1280.0, 800.0, (4.0, 320, 200)),
            (2400.0, 1080.0, (6.0, 384, 180)),
            (1536.0, 864.0, (4.0, 384, 216)),
            (2560.0, 1080.0, (6.0, 384, 180)),
            (2048.0, 1536.0, (6.0, 341, 256)),
            (1024.0, 768.0, (3.0, 341, 256)),
            // 한도를 넘는 긴 화면: 넘는 만큼은 테두리로 남는다.
            (3200.0, 1080.0, (6.0, 384, 180)),
            (1080.0, 1920.0, (3.0, 360, 256)),
            (300.0, 100.0, (1.0, 320, 180)),
        ] {
            assert_eq!(fit(sw, sh), want, "{sw}×{sh}");
        }
    }
}
