//! Naïl: Under the Roots — 1단계 전투 프로토타입 + 게임 틀.
//!
//! 루프: `App::frame()` = 입력 폴링 → 장면 갱신(게임은 고정 타임스텝 60Hz 틱 N번) → 가변 렌더(보간).
//! 모듈 경계: `input`(Actions) · `player` · `enemy` · `combat` · `room` · `render` · `world`(틱 순서) ·
//! `app`(장면·메뉴) · `ui`(패널 그리기) · `i18n`(언어별 글) · `cutscene`(JRPG식 컷씬) · `loot`(반딧불·산딸기) · `scenario`(개발용 시작 구성) · `sfx` · `tuning`(수치).
//! 범위와 판정 기준: docs/phase-1-combat-prototype.md
#![allow(clippy::new_without_default)]
// Windows 운영판: 콘솔 창을 띄우지 않는다(0240). 디버그 빌드는 eprintln!을 보게 그대로.
#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod achievements;
mod adventure;
mod app;
mod art;
mod assist;
mod atlas;
#[cfg(feature = "clip")]
mod autopilot;
mod banter;
mod biome;
mod bosses;
mod camp;
mod characters;
mod chase;
mod combat;
mod cutscene;
mod depth;
mod dream;
mod dungeon;
mod endings;
mod enemy;
mod epic;
mod equipment;
mod errands;
mod field;
mod garden;
mod hands;
mod heights;
mod help;
mod i18n;
mod illust;
mod input;
mod items;
mod jay;
mod journal;
mod knots;
mod lab;
mod lanterns;
mod loading;
mod loot;
mod lore;
mod map;
mod memories;
mod moveset;
mod music;
mod player;
mod prefs;
mod profile;
mod quests;
mod render;
mod road_lamps;
mod room;
mod route;
mod safe_area;
mod scenario;
mod sfx;
mod shade;
mod species;
mod steam;
mod story;
mod sunny;
mod suspend;
mod talents;
mod tales;
mod terrain;
mod tuning;
mod tutorial;
mod ui;
mod uikit;
mod ventures;
mod vfx;
mod view;
mod village;
mod village_notes;
mod vines;
mod walkers;
mod warden;
mod web;
mod wild;
mod world;

use macroquad::prelude::*;

/// 데스크톱(Windows·macOS·Linux) 빌드인가(0240): 끝내기·전체 화면처럼 PC에만 있는 것을 가른다.
pub const DESKTOP: bool = cfg!(not(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
)));

/// 에셋 폴더(0240). macroquad는 데스크톱에서 "지금 폴더 기준"으로 읽어, 바로가기·Finder로 켜면 그림·소리를 못 찾았다.
/// 실행 파일 옆 `assets`(Windows·Linux 묶음), `.app/Contents/Resources/assets`(macOS), 그다음 지금 폴더(`cargo run`) 순.
fn assets_dir() -> String {
    if DESKTOP {
        if let Some(dir) = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            for c in [dir.join("assets"), dir.join("../Resources/assets")] {
                if c.join("fonts").is_dir() {
                    return c.to_string_lossy().into_owned();
                }
            }
        }
    }
    "assets".to_owned()
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Naïl: Under the Roots".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        // PC 창은 기준 해상도(320×180)보다 작게 줄이지 못한다 — 그보다 작으면 배율 1에서 가운데가 잘린다(0325).
        platform: miniquad::conf::Platform {
            min_window_size: Some((tuning::VIEW_W as i32, tuning::VIEW_H as i32)),
            ..Default::default()
        },
        ..Default::default()
    }
}

async fn load_font(path: &str) -> Option<Font> {
    let font = match loading::bytes(path).await {
        Ok(b) => load_ttf_font_from_bytes(&b),
        Err(e) => Err(e),
    };
    match font {
        Ok(mut f) => {
            f.set_filter(FilterMode::Nearest);
            Some(f)
        }
        Err(e) => {
            eprintln!("폰트 로드 실패 {path}: {e:?}");
            None
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Windows: 입력기(IME)를 창에서 뗀다. miniquad는 창이 포커스를 받을 때마다 입력기를 다시 열어, 한글 상태로 WASD를
    // 누르면 조합 창이 뜰 수 있다. 글자를 넣는 칸이 없으니 잃는 것은 없다(키는 스캔코드로 읽는다, 0483).
    #[cfg(target_os = "windows")]
    macroquad::miniquad::window::set_ime_enabled(false);
    // 웹은 "assets/…", Android는 APK assets 루트, 데스크톱은 실행 파일 기준(`assets_dir`). (macroquad set_pc_assets_folder)
    set_pc_assets_folder(&assets_dir());
    // 기기 언어로 시작한다. 설정에서 바꿀 수 있다(아직 저장하지 않음, docs/decisions/0013).
    i18n::set_lang(i18n::detect());
    // 시작할 때 읽는 파일(폰트·그림·소리)을 한꺼번에 받고(웹 로딩 막대가 파일마다 찬다), 받아 둔 바이트로 만든다(0092).
    // 폰트가 없으면 기본 폰트(한글·한자 없음)로라도 뜨게 한다.
    let mut font_files: Vec<&'static str> = vec![i18n::BASE_FONT];
    for l in i18n::Lang::ALL {
        let f = l.font_file();
        if !font_files.contains(&f) {
            font_files.push(f);
        }
    }
    let mut files: Vec<String> = font_files.iter().map(|f| f.to_string()).collect();
    files.extend(art::Art::files());
    files.extend(vfx::files());
    files.extend(uikit::files());
    files.extend(sfx::Sfx::files());
    // 받은 뒤 남은 단계: 그림 만들기, 소리 풀기.
    loading::prefetch(&files, 2).await;
    let total = files.len() as u32 + 2;
    let mut fonts = render::Fonts {
        base: load_font(i18n::BASE_FONT).await,
        by_file: Vec::new(),
    };
    for file in font_files.iter().skip(1) {
        if let Some(f) = load_font(file).await {
            fonts.by_file.push((file, f));
        }
    }
    let art = art::Art::load().await;
    vfx::load().await;
    uikit::load().await;
    if art.is_none() {
        eprintln!("그림 에셋(assets/art) 로드 실패: 도형으로 그린다");
    }
    loading::step(total - 1, total);
    let sfx = sfx::Sfx::load().await;
    loading::step(total, total);
    let music = music::Music::new();
    let mut app = app::App::new(sfx, music, fonts, art);
    let mut first = true;
    loop {
        app.frame();
        #[cfg(feature = "dev")]
        {
            if is_key_pressed(KeyCode::F3) {
                ui::check::toggle();
            }
            if is_key_pressed(KeyCode::F4) {
                view::toggle();
            }
            if is_key_pressed(KeyCode::F5) {
                view::toggle_frames();
            }
            ui::check::end_frame(tuning::VIEW_W, tuning::VIEW_H);
        }
        next_frame().await;
        if first {
            // 첫 프레임이 화면에 나간 뒤 로딩 화면을 걷는다(그 전에 걷으면 검은 화면이 한 번 보인다).
            first = false;
            loading::ready();
        }
    }
}
