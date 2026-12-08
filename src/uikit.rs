//! HUD 틀(0346): 게이지·빠른 칸·보스 체력·싸움 막대의 판을 검은 네모 + 1px 테에서 Sunnyside UI 조각으로.
//!
//! 팩(이미 쓰는 Sunnyside World V2.1, `assets/LICENSES.md`)의 `UI/` 조각 몇 장을 읽어 한 장(`ATLAS`)으로 붙인다:
//! 나무 틀 9쪽(`9slice_box_white/dt_box_9slice_*`), 막대 틀(`redbar_00` — 빈 막대), 고른 칸 모서리(`selectbox_*`).
//! 틀만 그림이고 안쪽(반투명 어두운 판·막대의 채움)은 우리 색 그대로 — 판 뒤 굴이 비치고, 막대 색의 뜻(0150)은 바뀌지 않는다.
//! 팩이 없으면(공개 빌드 시험) 모든 함수가 false — 부르는 쪽이 옛 네모 그림을 그린다.

use macroquad::prelude::*;

use crate::ui::Ui;

const UI_DIR: &str = "vendor/sunnyside/Sunnyside_World_ASSET_PACK_V2.1/Sunnyside_World_Assets/UI";
const NINE: [&str; 9] = ["tl", "tc", "tr", "lc", "c", "rc", "bl", "bc", "br"];
const CORNERS: [&str; 4] = ["tl", "tr", "bl", "br"];
/// 붙인 한 장: 나무 틀 9쪽은 (0, 0)에 3×3 조각을 제자리대로(9×9), 막대 틀(15×7)은 그 오른쪽, 고른 칸 모서리(8×9) 넷은 그 뒤.
/// 막대 틀: 안쪽은 x 2..13, y 2..4. 틀 두께 왼·오른 2, 위 2, 아래 3.
const BAR: Rect = Rect {
    x: 9.0,
    y: 0.0,
    w: 15.0,
    h: 7.0,
};
const SEL_X: f32 = 24.0;
/// 나무 틀 9쪽(9×9, 테 3px) — 판(`plate`)은 이것.
const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 9.0,
    h: 9.0,
};
/// 얇은 나무 틀(6×6, 테 2px): 9쪽 틀에서 바깥 어두운 선 + 밝은 선만 남기고 가운데 갈색 줄을 뺀 것 — 고른 빠른 칸의 귀
/// (`select`, 0346 설문 2차 "기존 틀은 괜찮았고, 아이템 선택됨 인디케이터가 특히 두꺼웠던거야"). 붙일 때 만든다(`thin_box`).
/// 귀는 둥근 맛을 지키려 한 칸 안쪽에서 딴다.
const BOX2: Rect = Rect {
    x: 56.0,
    y: 0.0,
    w: 6.0,
    h: 6.0,
};

thread_local! {
    static ATLAS: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

fn nine_file(k: &str) -> String {
    format!("{UI_DIR}/9slice_box_white/dt_box_9slice_{k}.png")
}

/// 시작할 때 받는 파일(`Art::files`에 더한다).
pub fn files() -> Vec<String> {
    let mut v: Vec<String> = NINE.iter().map(|k| nine_file(k)).collect();
    v.push(format!("{UI_DIR}/redbar_00.png"));
    v.extend(
        CORNERS
            .iter()
            .map(|k| format!("{UI_DIR}/selectbox_{k}.png")),
    );
    v.push(format!("{UI_DIR}/expression_alerted.png"));
    v
}

pub async fn load() {
    let mut atlas = Image::gen_image_color(66, 9, Color::new(0.0, 0.0, 0.0, 0.0));
    let mut put = |img: &Image, x0: u32, y0: u32| {
        for y in 0..img.height as u32 {
            for x in 0..img.width as u32 {
                atlas.set_pixel(x0 + x, y0 + y, img.get_pixel(x, y));
            }
        }
    };
    let mut ok = true;
    for (i, k) in NINE.iter().enumerate() {
        match crate::loading::image(&nine_file(k)).await {
            Ok(img) => put(&img, (i % 3) as u32 * 3, (i / 3) as u32 * 3),
            Err(_) => ok = false,
        }
    }
    match crate::loading::image(&format!("{UI_DIR}/redbar_00.png")).await {
        Ok(img) => put(&img, BAR.x as u32, BAR.y as u32),
        Err(_) => ok = false,
    }
    for (i, k) in CORNERS.iter().enumerate() {
        match crate::loading::image(&format!("{UI_DIR}/selectbox_{k}.png")).await {
            Ok(img) => put(&img, SEL_X as u32 + i as u32 * 8, 0),
            Err(_) => ok = false,
        }
    }
    match crate::loading::image(&format!("{UI_DIR}/expression_alerted.png")).await {
        Ok(img) => put(&img, ALERT.x as u32, 0),
        Err(_) => ok = false,
    }
    if !ok {
        return;
    }
    thin_box(&mut atlas);
    let t = Texture2D::from_image(&atlas);
    t.set_filter(FilterMode::Nearest);
    ATLAS.with(|a| *a.borrow_mut() = Some(t));
}

/// 9쪽 틀(테 3px: 어두운 선·밝은 선·갈색 줄)에서 테 2px 틀을 만든다. 변은 바깥 두 줄, 귀는 둥근 모서리가 남게
/// 왼쪽 귀는 한 칸 오른쪽에서, 아래 귀는 한 줄 아래에서 딴다(조각마다 바깥 선이 대각으로 들어와 있다).
fn thin_box(atlas: &mut Image) {
    for y in 0..6u32 {
        for x in 0..6u32 {
            let (rx, ry) = (
                [0, 0, 1, 1, 2, 2][x as usize],
                [0, 0, 1, 1, 2, 2][y as usize],
            );
            let (lx, ly) = (x - rx * 2, y - ry * 2);
            let corner = rx != 1 && ry != 1;
            let col = match (rx, corner) {
                (0, true) => 1,
                (2, false) => 1,
                _ => 0,
            };
            let row = u32::from(ry == 2);
            let c = atlas.get_pixel(rx * 3 + col + lx, ry * 3 + row + ly);
            atlas.set_pixel(BOX2.x as u32 + x, y, c);
        }
    }
}

/// 알아챔 "!"(4×9, 팩 `expression_alerted`): 붙인 한 장의 맨 끝.
const ALERT: Rect = Rect {
    x: 62.0,
    y: 0.0,
    w: 4.0,
    h: 9.0,
};

/// 월드 좌표 `c`(가운데 아래)에 알아챔 "!"를 그린다(0346). 그림이 없으면 false.
pub fn draw_alert(c: Vec2) -> bool {
    with(|tex| {
        draw_texture_ex(
            tex,
            (c.x - ALERT.w / 2.0).round(),
            (c.y - ALERT.h).round(),
            WHITE,
            DrawTextureParams {
                source: Some(ALERT),
                ..Default::default()
            },
        );
    })
    .is_some()
}

fn with<R>(f: impl FnOnce(&Texture2D) -> R) -> Option<R> {
    ATLAS.with(|a| a.borrow().as_ref().map(f))
}

/// 9쪽 틀: `src`(조각 넷째 칸까지 왼쪽 위 `o`)의 모서리 `b`px를 `dst`의 네 귀에, 변은 늘린다. 가운데는 그리지 않는다.
fn nine(ui: &Ui, tex: &Texture2D, src: Rect, (l, t, r, b): (f32, f32, f32, f32), dst: Rect) {
    let (mw, mh) = (src.w - l - r, src.h - t - b);
    let (iw, ih) = (dst.w - l - r, dst.h - t - b);
    let cols = [(0.0, l, 0.0, l), (l, mw, l, iw), (l + mw, r, l + iw, r)];
    let rows = [(0.0, t, 0.0, t), (t, mh, t, ih), (t + mh, b, t + ih, b)];
    for (j, &(sy, sh, dy, dh)) in rows.iter().enumerate() {
        for (i, &(sx, sw, dx, dw)) in cols.iter().enumerate() {
            if i == 1 && j == 1 {
                continue;
            }
            ui.sprite_to(
                tex,
                Rect::new(src.x + sx, src.y + sy, sw, sh),
                Rect::new(dst.x + dx, dst.y + dy, dw, dh),
                WHITE,
            );
        }
    }
}

/// HUD 판: 나무 틀(3px) + 안쪽은 반투명 어두운 판. `r`은 판의 바깥 네모.
pub fn plate(ui: &Ui, r: Rect, inside: Color) -> bool {
    with(|tex| {
        ui.rect(
            Rect::new(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0),
            inside,
        );
        nine(ui, tex, BOX, (3.0, 3.0, 3.0, 3.0), r);
    })
    .is_some()
}

/// 막대 틀: 안쪽 네모 `inner`를 둘러 팩의 빈 막대 틀을 늘려 그리고, 안쪽 바탕을 깐다(채움은 부르는 쪽이 위에).
pub fn bar(ui: &Ui, inner: Rect) -> bool {
    with(|tex| {
        let dst = Rect::new(inner.x - 2.0, inner.y - 2.0, inner.w + 4.0, inner.h + 5.0);
        nine(ui, tex, BAR, (2.0, 2.0, 2.0, 3.0), dst);
        ui.rect(
            inner,
            Color::new(62.0 / 255.0, 39.0 / 255.0, 49.0 / 255.0, 1.0),
        );
    })
    .is_some()
}

/// 고른 칸: 네 귀에 얇은 나무 틀(테 2px)의 ㄱ자를 1px 바깥으로(0346 설문 2차 — 팩의 고른 칸 모서리 8×9는 두꺼웠다).
pub fn select(ui: &Ui, r: Rect, tint: Color) -> bool {
    with(|tex| {
        const ARM: f32 = 5.0;
        let o = Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0);
        let piece = |px: f32, py: f32| Rect::new(BOX2.x + px, BOX2.y + py, 2.0, 2.0);
        // (귀 자리, 귀 조각, 가로 팔 조각·자리, 세로 팔 조각·자리)
        let corners = [
            (
                (o.x, o.y),
                piece(0.0, 0.0),
                piece(2.0, 0.0),
                (o.x + 2.0, o.y),
                piece(0.0, 2.0),
                (o.x, o.y + 2.0),
            ),
            (
                (o.right() - 2.0, o.y),
                piece(4.0, 0.0),
                piece(2.0, 0.0),
                (o.right() - 2.0 - ARM, o.y),
                piece(4.0, 2.0),
                (o.right() - 2.0, o.y + 2.0),
            ),
            (
                (o.x, o.bottom() - 2.0),
                piece(0.0, 4.0),
                piece(2.0, 4.0),
                (o.x + 2.0, o.bottom() - 2.0),
                piece(0.0, 2.0),
                (o.x, o.bottom() - 2.0 - ARM),
            ),
            (
                (o.right() - 2.0, o.bottom() - 2.0),
                piece(4.0, 4.0),
                piece(2.0, 4.0),
                (o.right() - 2.0 - ARM, o.bottom() - 2.0),
                piece(4.0, 2.0),
                (o.right() - 2.0, o.bottom() - 2.0 - ARM),
            ),
        ];
        for (c, cs, hs, h, vs, v) in corners {
            ui.sprite_to(tex, cs, Rect::new(c.0, c.1, 2.0, 2.0), tint);
            ui.sprite_to(tex, hs, Rect::new(h.0, h.1, ARM, 2.0), tint);
            ui.sprite_to(tex, vs, Rect::new(v.0, v.1, 2.0, ARM), tint);
        }
    })
    .is_some()
}

/// 그림을 읽었나.
#[allow(dead_code)]
pub fn loaded() -> bool {
    with(|_| ()).is_some()
}
