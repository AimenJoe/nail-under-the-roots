//! 화면 채우기(0325): 배율은 정수 그대로 두고, 보이는 넓이만 화면이 정한다 — 시야 = 화면 ÷ 배율.
//! UI는 가운데 320×180 칸에 그대로 둔다(`margin`만큼 안쪽). 시험·로직의 기본값은 320×180.
use crate::tuning as t;
use macroquad::prelude::{vec2, Rect, Vec2};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

static W: AtomicU32 = AtomicU32::new(t::VIEW_W as u32);
static H: AtomicU32 = AtomicU32::new(t::VIEW_H as u32);
/// 시야 맞추기 끄기(F4, 앞뒤 견주기).
static OFF: AtomicBool = AtomicBool::new(false);

/// 가장 넓게·높게 보이는 한도. 16:9 · 16:10 · 4:3 · 휴대폰(19.5:9 · 20:9) · 21:9 화면은 정수 배율의 자투리까지 채우고
/// (2400×1080 → ×6에 400×180, iPhone 2532×1170 → 422×195, 3440×1440 → ×8에 430×180, 1024×768 → ×3에 341×256),
/// 그보다 긴 화면(32:9)만 넘는 만큼 양옆을 비운다(0325). 배율은 **기기 픽셀**로 잰다 — 렌더가 dpi를 곱해 넘긴다.
pub const MAX_W: f32 = 432.0;
pub const MAX_H: f32 = 256.0;

/// 작업 크기(0325, 사장 2026-12-03 "네모 여러 개(해상도 비율별)를 겹치고, 모든 네모를 포함하는 네모가 기본 작업 크기"):
/// 비율마다의 시야를 가운데를 맞춰 겹친 것을 감싸는 네모 = 가장 큰 시야. 크기가 정해진 장면은 이만큼 그린다.
/// 보장 영역 = 모든 네모가 겹치는 곳 = 320×180 — 걷는 자리·적·꼭 보여야 하는 것은 이 안에.
pub fn work_rect() -> Rect {
    let (x, y) = ((t::VIEW_W - MAX_W) / 2.0, (t::VIEW_H - MAX_H) / 2.0);
    Rect::new(x.floor(), y.floor(), MAX_W, MAX_H)
}

/// 비율 틀(개발 키 F5로 화면에 그린다): 이름, 그 비율 화면의 시야(정수 배율 자투리까지 쓴 대표 크기).
pub const FRAMES: [(&str, f32, f32); 6] = [
    ("16:9", 320.0, 180.0),
    ("16:10", 320.0, 200.0),
    ("4:3", 341.0, 256.0),
    ("20:9", 400.0, 180.0),
    ("21:9", 426.0, 180.0),
    ("작업 크기", MAX_W, MAX_H),
];
static FRAMES_ON: AtomicBool = AtomicBool::new(false);
#[cfg(feature = "dev")]
pub fn toggle_frames() {
    FRAMES_ON.fetch_xor(true, Relaxed);
}
pub fn frames() -> bool {
    FRAMES_ON.load(Relaxed)
}

pub fn w() -> f32 {
    W.load(Relaxed) as f32
}
pub fn h() -> f32 {
    H.load(Relaxed) as f32
}
pub fn size() -> Vec2 {
    vec2(w(), h())
}
/// 카메라 왼쪽 위 `cam`에서 보이는 칸(16px)의 범위 — 앞쪽 끝 포함, 뒤쪽 끝 빼고, 둘레 한 칸씩 여유.
/// 시야는 화면 채우기(0325)로 320×180보다 넓거나 높을 수 있다 — 칸 수를 숫자로 박으면 오른쪽·아래 끝이 빠진다
/// (사장 2026-12-09 "화면 경계에 나무가 있으면 갑자기 생기는게 어색해 — 오른쪽/아래 방향").
pub fn cells(cam: Vec2) -> ((i32, i32), (i32, i32)) {
    let s = size();
    let (x0, y0) = (
        (cam.x / 16.0).floor() as i32 - 1,
        (cam.y / 16.0).floor() as i32 - 1,
    );
    let (x1, y1) = (
        ((cam.x + s.x) / 16.0).ceil() as i32 + 1,
        ((cam.y + s.y) / 16.0).ceil() as i32 + 1,
    );
    ((x0, y0), (x1, y1))
}
/// UI 칸(320×180)이 시야 안에서 놓이는 자리(게임 px).
pub fn margin() -> Vec2 {
    ((size() - vec2(t::VIEW_W, t::VIEW_H)) / 2.0).floor()
}
#[cfg(feature = "dev")]
pub fn toggle() {
    OFF.fetch_xor(true, Relaxed);
}

/// 배율을 고를 때 봐주는 기기 px. 브라우저는 캔버스를 CSS px(정수로 반올림) × dpr로 잡아, 2400×1080 폰(dpr 2.625)이
/// 1078이 된다 — 그대로 재면 ×6이 ×5로 떨어져 양옆에 띠가 생겼다(0325). 모자란 만큼(게임 1px보다 작게)은 위아래로 잘린다.
const SLACK: f32 = 4.0;

/// 화면 크기(기기 px) → (정수 배율, 시야 너비, 시야 높이).
pub fn fit(sw: f32, sh: f32) -> (f32, u32, u32) {
    let scale = ((sw + SLACK) / t::VIEW_W)
        .min((sh + SLACK) / t::VIEW_H)
        .floor()
        .max(1.0);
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
            (1536.0, 864.0, (4.0, 384, 216)),
            (1024.0, 768.0, (3.0, 341, 256)),
            (2048.0, 1536.0, (6.0, 341, 256)),
            // 휴대폰(기기 픽셀): Pixel 2400×1080 · iPhone 2532×1170 — 양옆까지 찬다.
            (2400.0, 1080.0, (6.0, 400, 180)),
            (2532.0, 1170.0, (6.0, 422, 195)),
            // 브라우저가 캔버스를 CSS px로 반올림해 몇 px 모자라도(914×411 CSS × 2.625) 배율은 그대로.
            (2399.0, 1078.0, (6.0, 399, 180)),
            (1920.0, 1077.0, (6.0, 320, 180)),
            // 21:9 모니터도 찬다.
            (2560.0, 1080.0, (6.0, 426, 180)),
            (3440.0, 1440.0, (8.0, 430, 180)),
            // 32:9는 넘는 만큼 양옆을 비운다.
            (5120.0, 1440.0, (8.0, 432, 180)),
            (1080.0, 1920.0, (3.0, 360, 256)),
            (300.0, 100.0, (1.0, 320, 180)),
        ] {
            assert_eq!(fit(sw, sh), want, "{sw}×{sh}");
        }
    }

    /// 비율 틀은 모두 작업 크기 안에, 보장 영역(320×180)은 모두를 덮는다.
    #[test]
    fn frames_sit_inside_the_work_size() {
        let work = work_rect();
        assert_eq!((work.w, work.h), (MAX_W, MAX_H));
        for (name, w, h) in FRAMES {
            assert!(w <= MAX_W && h <= MAX_H, "{name}");
            assert!(w >= t::VIEW_W && h >= t::VIEW_H, "{name}");
        }
    }
}
