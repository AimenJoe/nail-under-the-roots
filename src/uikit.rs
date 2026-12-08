//! 알아챔 "!"(0346): 열린 싸움의 적이 처음 문을 넘어 쫓기 시작할 때 머리 위에 띄우는 Sunnyside UI 조각(`UI/expression_alerted`, 4×9).
//!
//! 팩(이미 쓰는 Sunnyside World V2.1, `assets/LICENSES.md`)의 파일 한 장. HUD 틀(나무 틀·막대 틀·고른 칸 모서리)도 이 팩으로
//! 해 봤다가 사장 판정으로 원래 그림으로 돌렸다(2026-12-08 "나머지 HUD는 원래대로 돌려줘", 0346 "설문 3차 뒤").
//! 팩이 없으면(공개 빌드 시험) `draw_alert`가 false — 부르는 쪽이 코드 그림을 그린다.

use macroquad::prelude::*;

const ALERT_FILE: &str =
    "vendor/sunnyside/Sunnyside_World_ASSET_PACK_V2.1/Sunnyside_World_Assets/UI/expression_alerted.png";

thread_local! {
    static ALERT: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

/// 시작할 때 받는 파일(`Art::files`에 더한다).
pub fn files() -> Vec<String> {
    vec![ALERT_FILE.to_string()]
}

pub async fn load() {
    let t = crate::loading::texture(ALERT_FILE).await.ok();
    if let Some(t) = &t {
        t.set_filter(FilterMode::Nearest);
    }
    ALERT.with(|a| *a.borrow_mut() = t);
}

/// 월드 좌표 `c`(가운데 아래)에 알아챔 "!"를 그린다(0346). 그림이 없으면 false.
pub fn draw_alert(c: Vec2) -> bool {
    ALERT.with(|a| {
        let a = a.borrow();
        let Some(tex) = a.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (c.x - tex.width() / 2.0).round(),
            (c.y - tex.height()).round(),
            WHITE,
            DrawTextureParams::default(),
        );
        true
    })
}
