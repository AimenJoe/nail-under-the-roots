//! 안전 영역(0325): 노치·카메라 구멍·둥근 모서리·홈 막대가 가리는 화면 가장자리의 폭. 바탕(월드·지도)은 그 밑까지 그리고,
//! 가장자리에 붙는 HUD(`Ui::pin`)와 터치 버튼만 이만큼 안쪽으로 비킨다(Apple HIG·Android 컷아웃 안내 — 게임 화면은 끝까지,
//! 컨트롤은 안전 영역 안).
//!
//! 값은 왼쪽·위·오른쪽·아래, **논리 px**(macroquad `screen_width()`와 같은 단위)이고 프레임 맨 앞(`Renderer::fit_view`)에서 읽는다.
//! - 웹: `web/nail-host.js`가 숨긴 요소의 `padding: env(safe-area-inset-*)`를 읽은 CSS px 그대로(CSS px = 논리 px —
//!   devicePixelRatio를 곱하면 폰에서 2~3배로 비킨다, KB `reference/web/pwa-install-fullscreen-orientation.md`).
//! - Android: 대상 SDK 35+는 Android 15부터 창이 컷아웃까지 그린다. 패치한 miniquad의 `MainActivity`가 컷아웃 인셋에서
//!   시스템 막대 여백(이미 비킨 것)을 뺀 기기 px를 넘기고, 여기서 dpi로 나눈다.
//! - iOS: 키 창의 `safeAreaInsets`(포인트 = 논리 px).
//! - PC: 없음.
//!
//! 손에 드는 기기는 여기에 더해 네 변 모두 `HANDHELD_EDGE`만큼은 늘 띄운다(둥근 모서리 · 화면 끝).
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static INSET: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// 왼쪽·위·오른쪽·아래(논리 px).
pub fn insets() -> [f32; 4] {
    INSET.each_ref().map(|c| f32::from_bits(c.load(Relaxed)))
}

/// 손에 드는 기기에서 가장자리 UI가 화면 끝에서 늘 띄우는 폭(논리 px ≈ dp · CSS px · pt, 약 2.5mm). 둥근 모서리
/// (반지름 약 54 이하)를 피하고 손가락이 화면 끝을 짚지 않게 — 사장 2026-12-03 "노치 쪽뿐 아니라 둥근 모서리 · 화면 끝
/// 몇 mm도 피한다"(0325 q9). 노치가 이보다 넓으면 노치 폭.
pub const HANDHELD_EDGE: f32 = 16.0;

/// 플랫폼에서 다시 읽는다. 프레임마다 한 번.
pub fn refresh() {
    let edge = if crate::input::handheld() {
        HANDHELD_EDGE
    } else {
        0.0
    };
    let v = read();
    for (cell, x) in INSET.iter().zip(v) {
        cell.store(x.max(edge).to_bits(), Relaxed);
    }
}

#[cfg(target_arch = "wasm32")]
fn read() -> [f32; 4] {
    crate::web::safe_insets()
}

#[cfg(target_os = "android")]
fn read() -> [f32; 4] {
    use macroquad::miniquad;
    let d = miniquad::window::dpi_scale().max(0.01);
    miniquad::native::android::safe_insets().map(|px| px as f32 / d)
}

#[cfg(target_os = "ios")]
fn read() -> [f32; 4] {
    ios::insets()
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn read() -> [f32; 4] {
    [0.0; 4]
}

#[cfg(target_os = "ios")]
mod ios {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    /// UIKit의 `UIEdgeInsets`(위·왼쪽·아래·오른쪽, CGFloat = 64비트에서 f64).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct EdgeInsets {
        top: f64,
        left: f64,
        bottom: f64,
        right: f64,
    }

    // SAFETY: 필드 넷이 모두 double인 C 구조체 — 인코딩 글이 그 꼴과 같다.
    unsafe impl objc::Encode for EdgeInsets {
        fn encode() -> objc::Encoding {
            // SAFETY: 올바른 Objective-C 타입 인코딩 글.
            unsafe { objc::Encoding::from_str("{UIEdgeInsets=dddd}") }
        }
    }

    pub fn insets() -> [f32; 4] {
        // SAFETY: 메인 스레드(그리기 콜백)에서 UIApplication의 키 창을 묻는다. 창이 아직 없으면(nil) 0.
        unsafe {
            let app: *mut Object = msg_send![class!(UIApplication), sharedApplication];
            if app.is_null() {
                return [0.0; 4];
            }
            let win: *mut Object = msg_send![app, keyWindow];
            if win.is_null() {
                return [0.0; 4];
            }
            let e: EdgeInsets = msg_send![win, safeAreaInsets];
            [e.left as f32, e.top as f32, e.right as f32, e.bottom as f32]
        }
    }
}

/// 가장자리에 붙는 UI가 비킬 폭(게임 px, 올림): 시야가 화면에 놓인 자리(논리 px)가 안전 영역 밖으로 얼마나 나가나.
/// 시야가 화면보다 좁아 띠가 남는 쪽(32:9)은 띠가 이미 가렸으니 덜 비킨다. 왼쪽·위·오른쪽·아래.
pub fn push(view: [f32; 4], screen: (f32, f32), inset: [f32; 4], scale: f32) -> [f32; 4] {
    let [x0, y0, x1, y1] = view;
    let [l, t, r, b] = inset;
    // 가린 것이 없는 쪽은 그대로 — 배율 여유(`view::SLACK`)로 시야가 화면 밖에 게임 1px 못 되게 걸친 것은 비킬 일이 아니다.
    let side = |inset: f32, need: f32| if inset > 0.0 { need } else { 0.0 };
    let need = [
        side(l, l - x0),
        side(t, t - y0),
        side(r, x1 - (screen.0 - r)),
        side(b, y1 - (screen.1 - b)),
    ];
    need.map(|n| (n.max(0.0) / scale.max(0.01)).ceil())
}

#[cfg(test)]
mod tests {
    use super::push;

    #[test]
    fn edges_step_in_only_where_the_view_meets_the_notch() {
        // 2400×1080 폰(논리 914×411, 배율 2.29): 왼쪽 노치 30px, 아래 홈 막대 없음.
        let s = 6.0 / 2.625;
        let view = [0.0, 0.0, 400.0 * s, 180.0 * s];
        assert_eq!(
            push(view, (914.3, 411.4), [30.0, 0.0, 0.0, 0.0], s),
            [14.0, 0.0, 0.0, 0.0]
        );
        // 안전 영역이 없으면 그대로.
        assert_eq!(push(view, (914.3, 411.4), [0.0; 4], s), [0.0; 4]);
        // 32:9 띠(시야가 화면 가운데 x 100..1700)가 노치보다 넓으면 비키지 않는다.
        assert_eq!(
            push(
                [100.0, 0.0, 1700.0, 450.0],
                (1800.0, 450.0),
                [40.0, 0.0, 40.0, 0.0],
                4.0
            ),
            [0.0; 4]
        );
        // 아래 홈 막대 21pt, 배율 3: 7 게임 px.
        assert_eq!(
            push(
                [0.0, 0.0, 844.0, 390.0],
                (844.0, 390.0),
                [0.0, 0.0, 0.0, 21.0],
                3.0
            ),
            [0.0, 0.0, 0.0, 7.0]
        );
    }
}
