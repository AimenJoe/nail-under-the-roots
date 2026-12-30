//! 그림 에셋. 지금은 직접 그린 그림(tools/art/*.py가 원본)만. Sunnyside World 팩은 레포 밖에서 들어온다(docs/decisions/0010).
//! 파일이 없으면 `None`이고 렌더는 도형 그리기로 돌아간다.

use macroquad::prelude::*;

pub struct Art {
    /// Naïl 시트: 16×16 칸, 줄 0 idle·walk, 줄 1 attack·hurt·dead, 줄 2 흙더미·그림자, 줄 3~5 흰 실루엣.
    pub nail: Texture2D,
    /// 대체 타일셋(tools/art/tiles.py).
    pub tiles: Texture2D,
    /// 같은 타일셋의 CPU 쪽 그림: 지도 굽기(terrain.rs)가 장식을 찍는다.
    pub tiles_img: Image,
    /// Sunnyside World(레포 밖 `assets/vendor/`, 0010·0064). 없으면(공개 CI 빌드) 직접 그린 그림으로.
    pub sunny: Option<Sunny>,
    /// 어둠 마스크(가운데 투명, 바깥 검정). 코드로 만든다.
    pub dark: Texture2D,
    /// 빛 구멍(0095): 가운데 불투명 → 가장자리 투명. 어둠 지도에서 이만큼 어둠을 뺀다.
    pub light: Texture2D,
    /// 적·이웃(tools/art/critters.py): 16×16, 줄 = species.rs의 sheet_row, 줄 6 라쿤, 줄 7 모모, 줄 8 돌아온 모모, 줄 9 도토, 줄 10 돌아온 도토, 줄 11 수수, 줄 12 콩이, 줄 13 돌아온 콩이, 줄 14~18 땃쥐·고슴도치·두꺼비·박쥐·포자버섯(0146). 아래 CRITTER_ROWS줄은 흰 실루엣.
    pub critters: Option<Texture2D>,
    /// 새 그림 시트(`BIG_SHEETS` 순서, 0206 C3): 모모(momo_ai.py)·도토(doto_ai.py)·콩이(kongi_ai.py, 0217)·토끼풀(clover_ai.py, 0218)·이웃 포포·수수(neighbors_ai.py, 0220)·잡몹(mobs_ai.py, 0221). 줄 0 돌아온 모습, 줄 1 물든 모습,
    /// 줄 2·3 흰 실루엣. critters의 그 두 줄 대신 쓴다(`Art::critter`). 없으면 critters 16칸.
    pub big: Vec<Option<Texture2D>>,
    /// 큰 시트마다 줄 0·1의 몸 자리(칸 안, 서기 두 칸 0·1의 불투명 범위를 합친 것). 도감 그림이 칸이 아니라 몸을
    /// 가운데에 맞춰 키운다 — 칸은 가장 길게 뻗는 동작에 맞춰 커서(32·40칸) 서기 몸은 칸 아래쪽에 작게 앉아 있다.
    pub big_body: Vec<[Rect; 2]>,
    /// 대화창 초상화: 88×88 칸, 한 줄 12칸(tools/art/portraits.py). 게임 픽셀의 2배 밀도. 없으면 색 네모.
    pub portraits: Option<Texture2D>,
    /// 들쥐 대장·보리(tools/art/bori_ai.py, 0216): 40×40(발바닥 38), 줄 0 돌아온 보리, 줄 1 물든 대장, 줄 2·3 흰 실루엣.
    pub chief: Option<Texture2D>,
    /// chief.png 물든 대장 줄의 몸 자리(`big_body`와 같은 뜻).
    pub chief_body: Rect,
    /// 누룩 할매(tools/art/halmae_ai.py, 0219): 줄 0 가장 깊은 곳 96칸, 줄 1 마을 40칸. 없으면 코드 그림.
    pub halmae: Option<Texture2D>,
    /// 소품(tools/art/props_ai.py, 0222·0327): 24칸 일곱(`PROP_*`) — 부술 수 있는 것 다섯 + 상자 닫힘·열림. 없으면 코드 그림.
    pub props: Option<Texture2D>,
    /// CC0 식물(tools/art/plants_cc0.py, 0306): 0줄 마을 화단 꽃 여섯(16칸, `garden::Bloom`), 1줄 바탕 들꽃 열여섯(12×24, 굽기).
    /// 굽기가 CPU 그림을 쓰니 그림도 둔다. 없으면 화단은 코드 그림, 바탕 들꽃은 없음.
    pub plants: Option<Texture2D>,
    pub plants_img: Option<Image>,
    /// 마을·쉼터 공용 물건(tools/art/hub_ai.py, 0224 A): 48칸(`HUB_*`) — 좌판·화덕·그루터기·바위·통나무 자리·뿌리 길 입구 + 이웃 등불·샘 그릇·갈대 피리(시트 E1)·큰 깍정이·풀 방석·버섯 등(시트 E2)·솜털 잠자리·꽃밭·바람종(E3)·텃밭 셋(E5)·물 셋(E6)·깃발 줄·실 그네·실 고리 막대(E4). 없으면 팩·코드 그림.
    pub hub: Option<Texture2D>,
    /// 굴에서 줍는 것 다섯(tools/art/loot_ai.py, 사장 2026-11-30): 16칸(`LOOT_*`) — 반딧불·씨앗·뿌리 심장·산딸기·쥬시 지렁이.
    /// 그리는 곳이 많아(바닥·HUD·안내·마을 창·먹는 동작) 인자로 넘기지 않고 `draw_loot_art`가 읽는다. 없으면 코드 그림.
    /// 이 칸은 읽지 않는다 — 그림을 쥐고만 있다(약한 손잡이 `LOOT`가 가리키는 그림의 주인).
    #[allow(dead_code)]
    pub loot: Option<Texture2D>,
    /// 무기 그림(tools/art/gear_ai.py, 사장 2026-12-01): 16칸, 칸 번호 = 무기 번호. `draw_gear_art`가 읽는다(가방·획득 창·바닥).
    /// 줍는 것처럼 이 칸은 그림을 쥐고만 있다.
    #[allow(dead_code)]
    pub gear: Option<Texture2D>,
    /// 장신구 그림(tools/art/charms_ai.py, 사장 2026-12-01): 16칸, 칸 번호 = 장신구 번호. `draw_charm_art`가 읽는다.
    #[allow(dead_code)]
    pub charms: Option<Texture2D>,
    /// 부탁 물건 일곱(tools/art/quests_ai.py, 사장 2026-12-01): 16칸, 칸 번호 = 부탁 번호. `draw_quest_art`가 읽는다.
    #[allow(dead_code)]
    pub quests: Option<Texture2D>,
    /// 굴의 것 다섯(tools/art/den_ai.py, 사장 2026-12-01): 24칸(`DEN_*`) — 문가의 야광버섯·가시뿌리 덤불·묻힌 도토리·바닥의 실 그물·Naïl의 드릴.
    #[allow(dead_code)]
    pub den: Option<Texture2D>,
    /// 야영 자리의 것(`camp.png`) — 전역 칸(`CAMP`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub camp: Option<Texture2D>,
    /// 햇볕 언덕의 것(`hill.png`, 0359) — 전역 칸(`HILL`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub hill: Option<Texture2D>,
    /// 바람 너머의 것(`beyond.png`, M8) — 전역 칸(`BEYOND`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub beyond: Option<Texture2D>,
    /// 물가 숲의 것(`water.png`, M5) — 전역 칸(`WATER`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub water: Option<Texture2D>,
    /// 물가 숲에 남은 것(`water2.png`, 0382) — 전역 칸(`WATER2`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub water2: Option<Texture2D>,
    /// 못의 나룻배와 앉은 둘(`boat.png`, 0496) — 전역 칸(`BOAT`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub boat: Option<Texture2D>,
    /// 수관 마을의 것(`canopy.png`, M6) — 전역 칸(`CANOPY`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub canopy: Option<Texture2D>,
    /// 잊힌 정원의 것(`garden.png`·`garden_vine.png`, M7) — 전역 칸(`GARDEN`·`GARDEN_VINE`)은 약한 사본이라 여기서 붙잡는다.
    #[allow(dead_code)]
    pub garden: Option<Texture2D>,
    #[allow(dead_code)]
    pub garden_vine: Option<Texture2D>,
    #[allow(dead_code)]
    pub garden_small: Option<Texture2D>,
    #[allow(dead_code)]
    pub ending_small: Option<Texture2D>,
    #[allow(dead_code)]
    pub garden_oak: Option<Texture2D>,
    /// 마을 뒤편 뿌리 문(tools/art/root_door_ai.py, 0341): 44칸 셋 — 닫힘·열리는 중·열림(`ROOT_DOOR_*`).
    #[allow(dead_code)]
    pub root_door: Option<Texture2D>,
    /// 같은 그림의 CPU 사본: 흰 실 굴 바닥에 실 그물을 옅게 굽는다(0346).
    pub den_img: Option<Image>,
    /// 고유 재주 셋(tools/art/sig_ai.py, 사장 2026-12-01): 16칸 — 독 발톱·가시 발·갈라지는 열매. `draw_sig_art`가 읽는다(재주 나무 칸).
    #[allow(dead_code)]
    pub sig: Option<Texture2D>,
    /// 큰 나무 잎 단계 다섯 칸(tree.png, `tools/art/tree_ai.py`, 0238).
    pub tree: Option<Texture2D>,
    /// 파 내려가기 영상 30칸(tools/art/dig_ai.py, 0327): `DIG_SHEETS` 차례(캐릭터 표의 `dig`), 장마다 `DIG_W`×`DIG_H` 한 줄.
    /// 땅 단면 전환에서만. 없으면 그 캐릭터는 안 그린다(흙만 튄다).
    pub digs: Vec<Option<Texture2D>>,
    /// 땅 단면 무늬 한 장(tools/art/strata_ai.py, 0327 17): 폭 `STRATA_W`(좌우로 이어짐), 줄 `STRATA_SKY`가 깊이 0.
    /// 없으면 단면은 깊이 색 띠로만.
    pub strata: Option<Texture2D>,
    /// 컷씬 일러스트(illust::Illust::LOADED 순서, docs/decisions/0039). 없으면 그 장면은 어두운 바탕.
    pub illust: Vec<Option<Texture2D>>,
    /// 타이틀 바탕 640×360(2배 밀도, `tools/art/illust.py` title, 0083). 없으면 예전 선 바탕.
    pub title: Option<Texture2D>,
    /// 타이틀 위를 흐르는 안개 640×360 RGBA(가로로 이어짐, 0083).
    pub title_fog: Option<Texture2D>,
}

/// chief.png 한 칸.
/// Sunnyside 팩에서 쓰는 그림. 팩 원본은 공개 레포에 넣지 않는다(0010).
pub struct Sunny {
    /// 둥근 나무 4칸(32×34, 바람에 흔들림).
    pub tree: Texture2D,
    /// 16px 타일셋(1024×1024). 자리는 `sunny.rs` 표.
    pub sheet: Texture2D,
    /// 같은 타일셋의 CPU 쪽 그림: 지도 굽기가 꽃·풀·조약돌을 찍는다.
    pub sheet_img: Image,
    /// 불꽃 4칸, 파란 버섯 4칸.
    pub fire: Texture2D,
    pub mush: Texture2D,
}

/// 팩 폴더(assets 기준).
const SUNNY: &str = "vendor/sunnyside/Sunnyside_World_ASSET_PACK_V2.1/Sunnyside_World_Assets";
/// 팩에서 읽는 파일(`SUNNY` 기준): 나무·타일셋·불꽃·버섯.
const SUNNY_FILES: [&str; 4] = [
    "Elements/Plants/spr_deco_tree_01_strip4.png",
    "Tileset/spr_tileset_sunnysideworld_16px.png",
    "Elements/VFX/Fire/spr_deco_fire_02_strip4.png",
    "Elements/Plants/spr_deco_mushroom_blue_01_strip4.png",
];
/// 둥근 나무 한 칸 크기와 잎(윗부분) 높이.
pub const SUNNY_TREE: (f32, f32) = (32.0, 34.0);
pub const SUNNY_CROWN_H: f32 = 22.0;

async fn load_sunny() -> Option<Sunny> {
    let tree = crate::loading::texture(&format!("{SUNNY}/{}", SUNNY_FILES[0]))
        .await
        .ok()?;
    let sheet_img = crate::loading::image(&format!("{SUNNY}/{}", SUNNY_FILES[1]))
        .await
        .ok()?;
    let sheet = Texture2D::from_image(&sheet_img);
    let fire = crate::loading::texture(&format!("{SUNNY}/{}", SUNNY_FILES[2]))
        .await
        .ok()?;
    let mush = crate::loading::texture(&format!("{SUNNY}/{}", SUNNY_FILES[3]))
        .await
        .ok()?;
    for t in [&tree, &sheet, &fire, &mush] {
        t.set_filter(FilterMode::Nearest);
    }
    Some(Sunny {
        tree,
        sheet,
        sheet_img,
        fire,
        mush,
    })
}

/// 보리·대장 시트(chief.png, 0216 새 그림): 40×40, 발바닥 줄 38. 칸 0·1 서기, 2·3 걷기, 4 웅크림, 5 돌진, 6 맞음,
/// 7 부르기(`frame::HOWL`), 8 기뻐하기, 9 쓰러짐, 10~13 걷기 네 칸(`bori_walk_v1.png`, 0229).
/// 줄 0 돌아온 보리, 줄 1 물든 대장(보리 줄의 색을 바꾼 것), 실루엣은 + 2.
/// `BIG_SHEETS`와 같은 꼴이지만 표 밖에 둔다(0230 R16): 표의 `back`·`tainted`는 critters 줄 번호(critters.png의 실루엣
/// 줄과 묶여 있다)인데 대장은 critters 줄이 없다. 여기서 `back`·`tainted`는 chief.png 안의 줄.
pub const CHIEF: BigSheet = BigSheet {
    file: "art/chief.png",
    back: 0,
    tainted: Some(1),
    cell: 40.0,
    foot: 38.0,
    walk4: 10,
    run4: 0,
};

/// halmae.png(0219): 원본 한 장을 두 크기로. 줄 0(y 0~95) 96×96 칸 여섯 — 가장 깊은 곳, 줄 1(y 96~135) 40×40 칸
/// 여섯 — 마을 이웃. 칸 뜻은 두 줄이 같다.
pub const HALMAE_BIG: f32 = 96.0;
pub const HALMAE_BIG_FOOT: f32 = 94.0;
pub const HALMAE_SMALL: f32 = 40.0;
pub const HALMAE_SMALL_FOOT: f32 = 38.0;
/// 칸: 0·1 숨(들숨·날숨), 2 당기기, 3 움찔(매듭이 깎일 때), 4 놓아주기(눈을 뜬다), 5 기쁨.
pub const HALMAE_PULL: u32 = 2;
pub const HALMAE_FLINCH: u32 = 3;
pub const HALMAE_RELEASE: u32 = 4;
pub const HALMAE_HAPPY: u32 = 5;

/// 할매 한 칸을 발바닥 `feet`(가운데)에 그린다. `big`이면 가장 깊은 곳 크기, 아니면 마을 크기.
pub fn draw_halmae(tex: &Texture2D, frame: u32, big: bool, feet: Vec2) {
    let (cell, foot, y) = if big {
        (HALMAE_BIG, HALMAE_BIG_FOOT, 0.0)
    } else {
        (HALMAE_SMALL, HALMAE_SMALL_FOOT, HALMAE_BIG)
    };
    draw_texture_ex(
        tex,
        (feet.x - cell / 2.0).round(),
        (feet.y - foot).round(),
        WHITE,
        DrawTextureParams {
            source: Some(inset(Rect::new(frame as f32 * cell, y, cell, cell))),
            ..Default::default()
        },
    );
}

/// props.png(0222·0327): 24×24 칸 한 줄, 발바닥 22. 칸: 0 흙더미, 1 뿌리혹, 2 돌무더기, 3 실뭉치, 4 상자, 5 열린 상자, 6 젖은 강돌, 7 덩굴 마개.
pub const PROP_CELL: f32 = 24.0;
pub const PROP_FOOT: f32 = 22.0;
pub const PROP_CHEST: u32 = 4;
pub const PROP_CHEST_OPEN: u32 = 5;
pub const PROP_RIVER_STONE: u32 = 6;
/// 덩굴 마개(수관 마을 줄기 속, `canopy_rope_v1.png`의 다섯째).
pub const PROP_VINE: u32 = 7;

/// 파 내려가기 영상 그림(0327): 캐릭터 표의 `dig` 번호 차례 — (파일, 칸 안 몸의 가운데). 영상에서 뽑은 30칸 한 줄,
/// 몸의 가운데를 옛 32칸 그림의 몸 가운데 자리에 맞춘다. 도토는 꼬리가 높아 원본 창을 20px 올려 잘랐다(`dig_ai.py CLIPS`) —
/// 그만큼(× 배율 0.19 ≈ 4) 몸이 칸 아래에 있다. 칸 차례는 `render/descent.rs DIG_CLIPS`.
pub const DIG_SHEETS: [(&str, Vec2); 4] = [
    ("art/dig_nail.png", vec2(36.0, 32.0)),
    ("art/dig_momo.png", vec2(36.0, 32.0)),
    ("art/dig_doto.png", vec2(36.0, 36.0)),
    ("art/dig_kongi.png", vec2(34.0, 33.0)),
];
pub const DIG_W: f32 = 73.0;
/// 땅 단면 무늬(`strata.png`, 0327 17): 폭(좌우 한 바퀴)·깊이 0 줄(그 위는 땅 위 띠 — 풀과 투명한 하늘)·되풀이 한 장의 키.
/// 무늬보다 깊으면 마지막 무늬(가장 깊은 곳)를 `STRATA_TILE`만큼씩 되풀이한다. 변환기 `strata_ai.py`의 `TILE_W`·`soil0`과 같아야 한다.
pub const STRATA_W: f32 = 184.0;
pub const STRATA_SKY: f32 = 82.0;
pub const STRATA_TILE: f32 = 184.0;
pub const DIG_H: f32 = 61.0;
pub const HUB_CELL: f32 = 48.0;
pub const HUB_FOOT: f32 = 46.0;
pub const HUB_STALL: u32 = 0;
pub const HUB_FIREPIT: u32 = 1;
pub const HUB_STUMP: u32 = 2;
pub const HUB_BOULDER: u32 = 3;
pub const HUB_LOG: u32 = 4;
/// 뿌리 길 입구(팻말 + 첫 구멍). 구멍 가운데 = 발 + (5, -9).
pub const HUB_GATE: u32 = 5;
/// 시트 E1(사장 2026-11-27): 이웃 등불(막대에 걸린 유리 등 — 유리 가운데 = 발 + `HUB_LAMP_GLASS`, 빛은 코드가 얹는다),
/// 샘 그릇(포포의 부탁 흔적), 통나무에 기댄 갈대 피리(보리의 부탁 흔적).
pub const HUB_LAMP: u32 = 6;
pub const HUB_LAMP_GLASS: Vec2 = Vec2::new(2.0, -6.0);
pub const HUB_BOWL: u32 = 7;
pub const HUB_PIPE: u32 = 8;
/// 시트 E2: 큰 깍정이(도토)·풀 방석(수수)·버섯 등(콩이 — 갓 가운데 = 발 + `HUB_SHROOM_CAP`, 빛은 코드가 얹는다).
pub const HUB_CAP: u32 = 9;
pub const HUB_CUSHION: u32 = 10;
pub const HUB_SHROOM: u32 = 11;
pub const HUB_SHROOM_CAP: Vec2 = Vec2::new(0.0, -9.0);
/// 시트 E3: 솜털 잠자리(토끼풀)·모모의 꽃밭·바람종(꾸미기 4).
pub const HUB_NEST: u32 = 12;
pub const HUB_FLOWERS: u32 = 13;
pub const HUB_CHIME: u32 = 14;
/// 시트 E5(텃밭): 빈 흙 칸·갓 심은 칸(씨앗 둔덕 + 표지 막대)·다 익은 산딸기 덤불.
pub const HUB_PLOT: u32 = 15;
pub const HUB_PLOT_SOWN: u32 = 16;
pub const HUB_BERRY_BUSH: u32 = 17;
/// 시트 E6(물, 세로로 눌러 넣음): 마을 물웅덩이·다시 솟는 샘·길의 샘. 물결·반짝임·솟는 물방울은 코드가 얹는다.
pub const HUB_PUDDLE: u32 = 18;
pub const HUB_SPRING: u32 = 19;
pub const HUB_POOL: u32 = 20;
/// 시트 E4: 깃발 줄(꾸미기 5)·실 그네(꾸미기 8)·실 고리의 막대(흰 실을 묶은 막대 — 막대 꼭대기 = 발 + `HUB_LOOP_TOP`).
pub const HUB_BUNTING: u32 = 21;
pub const HUB_SWING: u32 = 22;
pub const HUB_LOOP: u32 = 23;
pub const HUB_LOOP_TOP: Vec2 = Vec2::new(-1.0, -21.0);

/// 큰 나무 칸(tree.png, 0238): 잎 단계 0~4 다섯 칸 한 줄. 밑동(줄기 아래 가운데)이 칸의 (W/2, `TREE_BASE`).
pub const TREE_W: f32 = 128.0;
pub const TREE_H: f32 = 112.0;
pub const TREE_BASE: f32 = 96.0;

/// 큰 나무 잎 단계 `growth`(0~4)를 밑동 `base`에 그린다.
pub fn draw_tree(tex: &Texture2D, growth: u8, base: Vec2) {
    draw_texture_ex(
        tex,
        (base.x - TREE_W / 2.0).round(),
        (base.y - TREE_BASE).round(),
        WHITE,
        DrawTextureParams {
            source: Some(inset(Rect::new(
                growth.min(4) as f32 * TREE_W,
                0.0,
                TREE_W,
                TREE_H,
            ))),
            ..Default::default()
        },
    );
}

/// 굴에서 줍는 것(`assets/art/loot.png`, `tools/art/loot_ai.py`): 16칸 한 줄, 그림은 칸 아래 가운데에 앉아 있다.
pub const LOOT_CELL: f32 = 16.0;
pub const LOOT_GLOWBUG: u32 = 0;
pub const LOOT_SEED: u32 = 1;
pub const LOOT_HEART: u32 = 2;
pub const LOOT_BERRY: u32 = 3;
pub const LOOT_WORM: u32 = 4;
/// 칸마다 그림의 키(외곽선 포함) — 가운데를 맞춰 그릴 때 쓴다(`loot_cells_match_the_sheet`가 시트와 견준다).
pub const LOOT_H: [f32; 5] = [5.0, 11.0, 14.0, 11.0, 8.0];

/// 무기 그림(`assets/art/gear.png`, `tools/art/gear_ai.py`, 사장 2026-12-01): 16칸 한 줄, **칸 번호 = 무기 번호**
/// (`equipment::WEAPONS`의 자리). 전에는 종류마다 한 꼴(막대 셋·띠·열매)에 색만 달랐다.
pub const GEAR_CELL: f32 = 16.0;
/// 칸마다 그림의 키(외곽선 포함). **0 = 아직 그림이 없는 무기** — `draw_gear_art`가 false를 돌려주고 부르는 쪽이 옛 코드 그림을 그린다
/// (독 발톱 — 자리만 남은 줄). `gear_cells_match_the_sheet`가 시트와 견준다.
pub const GEAR_H: [f32; 36] = [
    14.0, 14.0, 14.0, 0.0, 13.0, 14.0, 14.0, 11.0, 12.0, 14.0, 14.0, 14.0, 14.0, 12.0, 14.0, 10.0,
    13.0, 11.0, 13.0, 10.0, 16.0, 16.0, 16.0, 13.0, 14.0, 13.0, 10.0, 11.0, 13.0, 12.0, 14.0, 12.0,
    14.0, 10.0, 8.0, 12.0,
];

/// 장신구 그림(`assets/art/charms.png`, `tools/art/charms_ai.py`, 사장 2026-12-01): 무기와 같은 틀 — 16칸 한 줄,
/// **칸 번호 = 장신구 번호**(`equipment::CHARMS`의 자리). 전에는 스물넷이 "끈에 매단 둥근 돌" 한 꼴에 색만 달랐다.
/// 칸마다 그림의 키(외곽선 포함), 0 = 그림 없음(지금은 없다). `charm_cells_match_the_sheet`가 시트와 견준다.
pub const CHARM_H: [f32; 32] = [
    10.0, 11.0, 14.0, 14.0, 13.0, 14.0, 13.0, 13.0, 14.0, 13.0, 14.0, 13.0, 14.0, 12.0, 13.0, 14.0,
    13.0, 14.0, 14.0, 14.0, 14.0, 14.0, 10.0, 14.0, 13.0, 14.0, 14.0, 14.0, 14.0, 12.0, 14.0, 13.0,
];

/// 부탁 물건 그림(`assets/art/quests.png`, `tools/art/quests_ai.py`): 무기·장신구와 같은 틀 — 16칸, 칸 번호 = 부탁 번호(`quests::ALL`).
/// 전에는 네모 상자에 점 몇 개였다(사장 2026-12-01 화면 판정).
pub const QUEST_H: [f32; 7] = [11.0, 9.0, 14.0, 11.0, 11.0, 14.0, 14.0];

/// 굴의 것(`assets/art/den.png`, `tools/art/den_ai.py`): 24칸 한 줄. 앞 넷은 칸 바닥에 앉아 있고(키 `DEN_H`), 드릴은 칸 한가운데
/// (게임이 나아가는 쪽으로 돌린다).
pub const DEN_CELL: f32 = 24.0;
pub const DEN_LAMP: u32 = 0;
pub const DEN_THORN: u32 = 1;
pub const DEN_MINE: u32 = 2;
pub const DEN_WEB: u32 = 3;
pub const DEN_DRILL: u32 = 4;
/// 앞 네 칸 그림의 키(외곽선 포함). `den_cells_match_the_sheet`가 시트와 견준다.
pub const DEN_H: [f32; 4] = [10.0, 14.0, 9.0, 13.0];

/// 야영 자리의 물건 넷(0356) + 풀뿌리 굴 어귀(0355) + 친구들의 짐 보따리(0475 — 그림은 0490)(`assets/art/camp.png`,
/// `tools/art/camp_ai.py`): 32칸 한 줄, 모두 칸 바닥에 앉는다.
pub const CAMP_CELL: f32 = 32.0;
pub const CAMP_STALL: u32 = 0;
pub const CAMP_MAP: u32 = 1;
pub const CAMP_SIGN: u32 = 2;
pub const CAMP_STAKE: u32 = 3;
pub const CAMP_CAVE: u32 = 4;
pub const CAMP_PACK: u32 = 5;
/// 칸마다 그림의 너비·키(외곽선 포함). `camp_cells_match_the_sheet`가 시트와 견준다 — 바닥 그림자 너비에 쓴다.
pub const CAMP_SIZE: [(f32, f32); 6] = [
    (22.0, 12.0),
    (17.0, 11.0),
    (15.0, 19.0),
    (10.0, 14.0),
    (30.0, 19.0),
    (18.0, 13.0),
];

/// 바람 너머의 것(M8, `assets/art/beyond.png`, `tools/art/beyond_ai.py`): 32칸 한 줄, 모두 칸 바닥에 앉는다. 줄에 걸린 여행자
/// 셋(0433 — 겨울잠쥐·고슴도치·밭쥐): 여행자 `k`의 칸 = `k * 3` + 몸짓(`BEYOND_CAUGHT` 줄에 감겨 매달림 · `BEYOND_STAND` 섬 ·
/// `BEYOND_SIT` 앉아 쉼).
pub const BEYOND_CELL: f32 = 32.0;
pub const BEYOND_CAUGHT: u32 = 0;
pub const BEYOND_STAND: u32 = 1;
pub const BEYOND_SIT: u32 = 2;
/// 여행자 `k`의 몸짓 `pose`(`BEYOND_*`) 칸.
pub const fn traveler_cell(k: usize, pose: u32) -> u32 {
    k as u32 * 3 + pose
}
/// 여행자 뒤의 칸(0486): 고개의 말뚝 둘(빈 것 · 줄 감은 것, 같은 배율) · 줄에 걸린 것 더미 · 바람막이 돌 · 선반의 매듭 끈 · 여행자 짐
/// `BEYOND_PACK + k`(봇짐 · 만 담요 · 엮은 배낭). 줄 끝 씨앗(0464)은 코드 그림 그대로다 — 받은 갓털·날개 씨는 게임 크기에서
/// 흰 공·금빛 막대로 읽혔고, 색으로 가르게 고친 것(0467~0469)을 되돌린다.
pub const BEYOND_POST: u32 = 9;
pub const BEYOND_POST_TIED: u32 = 10;
pub const BEYOND_CLUMP: u32 = 11;
pub const BEYOND_ROCK: u32 = 12;
pub const BEYOND_CORD: u32 = 13;
pub const BEYOND_PACK: u32 = 14;
/// 칸마다 그림의 너비·키(외곽선 포함). `beyond_cells_match_the_sheet`가 시트와 견준다 — 매달린 칸의 머리 자리·그림자에 쓴다.
pub const BEYOND_SIZE: [(f32, f32); 17] = [
    (15.0, 23.0),
    (21.0, 19.0),
    (20.0, 18.0),
    (16.0, 20.0),
    (19.0, 19.0),
    (16.0, 17.0),
    (13.0, 23.0),
    (19.0, 19.0),
    (18.0, 17.0),
    (13.0, 19.0),
    (15.0, 19.0),
    (22.0, 14.0),
    (17.0, 14.0),
    (10.0, 9.0),
    (13.0, 11.0),
    (13.0, 9.0),
    (10.0, 11.0),
];
/// 햇볕 언덕의 남은 코드 그림(0359, `assets/art/hill.png`, `tools/art/hill_ai.py`): 32칸 한 줄, 모두 칸 바닥에 앉는다.
pub const HILL_CELL: f32 = 32.0;
/// 어린 들쥐(갇힌 무리) — 앉음·웅크림·걷기 둘.
pub const HILL_PUP_SIT: u32 = 0;
pub const HILL_PUP_HUDDLE: u32 = 1;
pub const HILL_PUP_WALK: u32 = 2;
pub const HILL_SEED: u32 = 4;
pub const HILL_SPROUT: u32 = 5;
pub const HILL_BUD: u32 = 6;
pub const HILL_FLOWERS: u32 = 7;
pub const HILL_BELL: u32 = 8;
pub const HILL_BRANCH: u32 = 9;
pub const HILL_NEST: u32 = 10;
pub const HILL_NEST_HALF: u32 = 11;
pub const HILL_STONE: u32 = 12;
pub const HILL_STONE_READ: u32 = 13;
pub const HILL_BOARD: u32 = 14;
/// 칸마다 그림의 너비·키(외곽선 포함). `hill_cells_match_the_sheet`가 시트와 견준다 — 그림자·자리 맞추기에 쓴다.
pub const HILL_SIZE: [(f32, f32); 15] = [
    (11.0, 12.0),
    (11.0, 11.0),
    (11.0, 13.0),
    (11.0, 13.0),
    (8.0, 6.0),
    (10.0, 6.0),
    (8.0, 9.0),
    (11.0, 10.0),
    (9.0, 8.0),
    (14.0, 10.0),
    (28.0, 18.0),
    (26.0, 18.0),
    (18.0, 10.0),
    (18.0, 10.0),
    (25.0, 23.0),
];

/// 물가 숲의 것(M5, `assets/art/water.png`, `tools/art/water_ai.py`): 48칸 한 줄, 모두 칸 바닥에 앉는다.
pub const WATER_CELL: f32 = 48.0;
/// 수달네 집(문 칸 아래 가운데에 발).
pub const WATER_HOUSE: u32 = 0;
// 칸 1은 옛 나룻배(두 칸 너비) — 0496에서 긴 배(`boat.png`, `BOAT_*`)로 바꿔 쓰지 않는다. 칸 번호를 지키려고 시트에는 남긴다.
/// 통나무: 아랫마을 개울 아래를 막은 더미(M5-2 `jam` 전) · 떠내려오는 통나무(`ferry` ②).
pub const WATER_LOG: u32 = 2;
/// 물문 닫힘·열림(`beaver` 끝, 아직 쓰지 않는다).
#[allow(dead_code)]
pub const WATER_GATE: u32 = 3;
#[allow(dead_code)]
pub const WATER_GATE_OPEN: u32 = 4;
/// 물목 닫힘·열림과 같은 빛깔 말뚝 셋(띠 1·2·3 — 수위, 0370).
pub const WATER_LATCH: u32 = 5;
pub const WATER_LATCH_OPEN: u32 = 6;
pub const WATER_STAKE: [u32; 3] = [7, 8, 9];
/// 수달의 조개(미루의 선물 — 길머리 선반, 0374).
pub const WATER_CLAM: u32 = 10;
/// 다루네 새끼 셋: 서기·반기기(같은 차례, 다루가 꼬리를 내린 뒤 집 앞에).
pub const WATER_KIT: [u32; 3] = [11, 12, 13];
pub const WATER_KIT_UP: [u32; 3] = [14, 15, 16];
/// 칸마다 그림의 너비·키(외곽선 포함). `water_cells_match_the_sheet`가 시트와 견준다.
#[cfg_attr(not(test), allow(dead_code))]
pub const WATER_SIZE: [(f32, f32); 17] = [
    (43.0, 45.0),
    (32.0, 18.0),
    (35.0, 19.0),
    (43.0, 27.0),
    (43.0, 31.0),
    (24.0, 17.0),
    (26.0, 22.0),
    (10.0, 21.0),
    (10.0, 21.0),
    (10.0, 22.0),
    (10.0, 8.0),
    (19.0, 19.0),
    (22.0, 20.0),
    (22.0, 19.0),
    (20.0, 20.0),
    (23.0, 21.0),
    (22.0, 20.0),
];

/// 수관 마을의 것(M6, `assets/art/canopy.png`, `tools/art/canopy_ai.py`): 48칸 한 줄. 0~6·13~17은 칸 바닥에 앉고(발 = 칸 아래
/// 가운데), 7~12의 다리 조각과 18~21의 줄사다리 조각은 칸 왼쪽 위에 붙는다(`CANOPY_PIECE`·`CANOPY_LADDER_SIZE`).
pub const CANOPY_CELL: f32 = 48.0;
/// 하늘다람쥐네 나무 구멍 집(가지 층 `H` — 문 칸 아래 가운데에 발).
pub const CANOPY_HOUSE: u32 = 0;
/// 넘어진 바구니와 줄 똬리(밑동 `]`).
pub const CANOPY_BASKET_FALLEN: u32 = 1;
/// 옛 승강대 틀(가지 층 `>` — C-3 끝) · 새 승강 바구니(T4 `lift`, 아직 쓰지 않는다).
pub const CANOPY_LIFT_FRAME: u32 = 2;
#[allow(dead_code)]
pub const CANOPY_BASKET_NEW: u32 = 3;
/// 까치 둥지(가지 층에서 올려다보는 먼 둥지 — 꼭대기 지도가 오면 거기서도).
pub const CANOPY_NEST: u32 = 4;
/// 연결 자리 말뚝 풀림·묶임(`knots` — 가지 층 `7`·`8`·`5`).
pub const CANOPY_POST: u32 = 5;
pub const CANOPY_POST_TIED: u32 = 6;
/// 밧줄 다리 조각: 가로 왼끝·가운데·오른끝, 세로 위끝·가운데·아래끝 — 끝 둘 사이에 가운데를 되풀이한다(`draw_canopy_piece`).
pub const CANOPY_BRIDGE_H: [u32; 3] = [7, 8, 9];
pub const CANOPY_BRIDGE_V: [u32; 3] = [10, 11, 12];
/// 윗마을의 방울(C-8, 0414 — 길머리 선반 곁 고리에 매단다): 다리 조각 뒤에 붙여 앞 칸 번호를 지켰다. 끈 끝(매다는 자리)은
/// 발 자리에서 오른쪽 위 `CANOPY_BELL_HOOK`.
pub const CANOPY_BELL: u32 = 13;
pub const CANOPY_BELL_HOOK: (f32, f32) = (2.0, -13.0);
/// 칸 13의 그림 너비·키.
#[cfg_attr(not(test), allow(dead_code))]
pub const CANOPY_BELL_SIZE: (f32, f32) = (15.0, 13.0);
/// 까치 잡동사니 넷(0409 — 그림은 0490): 병뚜껑 · 쇠고리 · 굽은 철사 · 단추, 칸 14부터 차례로. 원본의 한 점이 게임의 한 점.
pub const CANOPY_JUNK: u32 = 14;
/// 잡동사니 넷의 그림 너비·키.
pub const CANOPY_JUNK_SIZE: [(f32, f32); 4] =
    [(12.0, 9.0), (12.0, 10.0), (10.0, 11.0), (12.0, 9.0)];
/// 꼭대기로 오르는 줄사다리 조각(0409 — 그림은 0490): 위 끝 · 한 단(가로대 + 빈 두 줄 — 이것만 되풀이해 가로대가 고르다) ·
/// 아래 매듭 · 걷어 올린 뭉치. 칸 왼쪽 위에, 모두 같은 너비의 띠 안에 밧줄을 가운데 두고 — 위에서 아래로 쌓는다
/// (`draw_canopy_ladder`).
pub const CANOPY_LADDER_CAP: u32 = 18;
pub const CANOPY_LADDER_STEP: u32 = 19;
pub const CANOPY_LADDER_KNOTS: u32 = 20;
pub const CANOPY_LADDER_ROLL: u32 = 21;
/// 줄사다리 조각 넷(칸 18~21)의 너비·키(`canopy_ai.py --table`이 찍는다).
pub const CANOPY_LADDER_SIZE: [(f32, f32); 4] =
    [(18.0, 4.0), (18.0, 6.0), (18.0, 4.0), (18.0, 12.0)];
/// 앉는 칸 0~6의 그림 너비·키(외곽선 포함). `canopy_cells_match_the_sheet`가 시트와 견준다.
#[cfg_attr(not(test), allow(dead_code))]
pub const CANOPY_SIZE: [(f32, f32); 7] = [
    (44.0, 43.0),
    (24.0, 16.0),
    (31.0, 37.0),
    (22.0, 29.0),
    (45.0, 32.0),
    (14.0, 16.0),
    (11.0, 15.0),
];
/// 다리 조각 여섯(칸 7~12)의 너비·키 — 칸 왼쪽 위부터 이만큼을 잘라 쓴다(`canopy_ai.py --table`이 찍는다).
pub const CANOPY_PIECE: [(f32, f32); 6] = [
    (15.0, 18.0),
    (6.0, 18.0),
    (13.0, 18.0),
    (17.0, 14.0),
    (17.0, 6.0),
    (17.0, 12.0),
];

/// 잊힌 정원의 것(M7, `assets/art/garden.png`, `tools/art/garden_ai.py`): 48칸 한 줄, 모두 칸 바닥에 앉는다(발 = 칸 아래 가운데).
pub const GARDEN_CELL: f32 = 48.0;
/// 가림막(볕과 자람의 손잡이, 0415): 펴짐 · 걷힘(같은 기둥 — 같은 배율).
pub const GARDEN_SCREEN_OPEN: u32 = 0;
pub const GARDEN_SCREEN_ROLLED: u32 = 1;
/// 씨앗 항아리 줄 · 문 덩굴(씨앗 굴 — 0419) · 울리지 않는 방울과 긁힌 돌(G-6, 0425 — 읽을 것 `lore::STONE`).
pub const GARDEN_JARS: u32 = 2;
pub const GARDEN_GATE: u32 = 3;
pub const GARDEN_BELL: u32 = 4;
/// 씨앗 굴 어귀(0419 — 그림은 0490): 밝은 흙 둔덕에 박힌 돌 문틀, 짚 지붕과 문 위의 꼬리표. 발 = 문턱 아래 가운데.
pub const GARDEN_CELLAR: u32 = 5;
/// 칸마다 그림의 너비·키(외곽선 포함, `garden_ai.py`가 찍는다). `garden_cells_match_the_sheet`가 시트와 견준다.
pub const GARDEN_SIZE: [(f32, f32); 6] = [
    (27.0, 27.0),
    (28.0, 27.0),
    (36.0, 23.0),
    (45.0, 31.0),
    (36.0, 17.0),
    (40.0, 25.0),
];
/// 정원의 덩굴(`garden_vine.png`): 24칸 한 줄, 칸 바닥에 앉는다. 길·벽은 너비가 지도 칸 하나(16)쯤.
pub const GARDEN_VINE_CELL: f32 = 24.0;
pub const GARDEN_VINE_SEED: u32 = 0;
pub const GARDEN_VINE_GROW: u32 = 1;
pub const GARDEN_VINE_PATH: u32 = 2;
pub const GARDEN_VINE_WALL: u32 = 3;
pub const GARDEN_VINE_DRY: u32 = 4;
/// 덩굴 덫(섬 · 누움, 0422) · 심는 자리.
pub const GARDEN_VINE_TRAP_UP: u32 = 5;
pub const GARDEN_VINE_TRAP_DOWN: u32 = 6;
pub const GARDEN_VINE_SPOT: u32 = 7;
pub const GARDEN_VINE_SIZE: [(f32, f32); 8] = [
    (17.0, 9.0),
    (16.0, 13.0),
    (16.0, 12.0),
    (15.0, 21.0),
    (16.0, 9.0),
    (15.0, 17.0),
    (15.0, 9.0),
    (17.0, 9.0),
];

/// 정원의 작은 것(`garden_small.png`, 0417): 16칸 한 줄, 칸 바닥에 앉는다. 꼬리표 셋(`vines::Sprig` 차례 — 언덕 풀 · 물결 · 잎 무늬),
/// 씨앗 셋(같은 차례 — 띠풀 씨 · 부들 솜 · 덩굴 꼬투리), 어치의 도토리 · 푸른 깃.
pub const GARDEN_SMALL_CELL: f32 = 16.0;
pub const GARDEN_SMALL_TAG: u32 = 0;
pub const GARDEN_SMALL_SEED: u32 = 3;
/// 어치의 도토리(선물) · 푸른 깃(장신구) — 그 조각에서 붙인다.
#[allow(dead_code)]
pub const GARDEN_SMALL_ACORN: u32 = 6;
#[allow(dead_code)]
pub const GARDEN_SMALL_FEATHER: u32 = 7;
/// 2장 맺음: 길머리 선반 앞 땅의 작은 것(`ending_small.png`, E-2c 0447 — `tools/art/ending_small_ai.py`): 16칸 한 줄, 칸 바닥에
/// 앉는다. 칸 번호 = `lore::Small` 차례(노란 끈 · 핀 꽃 · 꽃잎 · 방울 짝 · 뿌리 조각 · 깍정이의 싹 · 풀 다발 · 조약돌 · 조개 · 비늘 — 조개는
/// 따로 받은 한 장 0488, 비늘은 변환기의 점 그림 0489). 나이테 조각은 그림이 오기 전이라 칸이 없다(코드 그림).
pub const ENDING_SMALL_CELL: f32 = 16.0;
#[cfg_attr(not(test), allow(dead_code))]
pub const ENDING_SMALL_SIZE: [(f32, f32); 10] = [
    (12.0, 9.0),
    (11.0, 9.0),
    (12.0, 8.0),
    (12.0, 9.0),
    (11.0, 10.0),
    (10.0, 10.0),
    (10.0, 10.0),
    (10.0, 7.0),
    (11.0, 9.0),
    (12.0, 11.0),
];
/// 정원의 참나무(`garden_oak.png`, 0418): 64칸 한 줄, 칸 바닥(발 = 칸 아래 가운데 = 밑동 자리)에 앉는다. 0 참나무 · 1 감은 덩굴 고리
/// (줄기에 겹쳐 그린다 — 가운데 구멍으로 줄기가 비친다) · 2 어린 참나무(마을 텃밭에서 자란 어치의 도토리, 0430 — 같은 나무를 반 키로).
pub const GARDEN_OAK_CELL: f32 = 64.0;
pub const GARDEN_OAK_TREE: u32 = 0;
pub const GARDEN_OAK_RING: u32 = 1;
pub const GARDEN_OAK_SAPLING: u32 = 2;
#[cfg_attr(not(test), allow(dead_code))]
pub const GARDEN_OAK_SIZE: [(f32, f32); 3] = [(52.0, 57.0), (38.0, 25.0), (27.0, 29.0)];
#[cfg_attr(not(test), allow(dead_code))]
pub const GARDEN_SMALL_SIZE: [(f32, f32); 8] = [
    (14.0, 16.0),
    (14.0, 16.0),
    (14.0, 16.0),
    (12.0, 13.0),
    (13.0, 13.0),
    (12.0, 11.0),
    (11.0, 11.0),
    (13.0, 13.0),
];

/// 물가 숲에 남은 코드 그림을 바꾼 것(0382, `assets/art/water2.png`, `tools/art/water2_ai.py`): 64칸 한 줄, 모두 칸 바닥에 앉는다.
pub const WATER2_CELL: f32 = 64.0;
/// 쓰러진 나무(밑동이 왼쪽 — 다루가 넘긴 나무 `Trunk`).
pub const WATER2_TREE: u32 = 0;
/// 둑 통나무 벽(통나무 더미 `[` 두 칸).
pub const WATER2_DAM: u32 = 1;
/// 걷어 쌓은 가지 더미(풀린 뒤 둑 밑).
pub const WATER2_HEAP: u32 = 2;
/// 짐 자루·짐 깔개(나루의 짐 지키기).
pub const WATER2_SACK: u32 = 3;
pub const WATER2_PALLET: u32 = 4;
/// 갈대 포기(못의 `|` 칸).
pub const WATER2_REED: u32 = 5;
/// 굴러오는 통나무 앞모습(남북으로 누워 동서로 구른다): 위 껍질 `WATER2_LOG_BARK` 줄을 늘여 길이를 맞춘다.
pub const WATER2_LOG_END: u32 = 6;
/// 통나무 다리(찬 물 한 칸).
pub const WATER2_BRIDGE: u32 = 7;
/// 디딤돌 콩이: 말린 채 · 밟혀 눌린 채(둑 허리 끝).
pub const WATER2_STEP: u32 = 8;
pub const WATER2_STEP_ON: u32 = 9;
/// 칸마다 그림의 왼쪽 끝·너비·키(외곽선 포함, 칸 안 px). `water2_cells_match_the_sheet`가 시트와 견준다.
pub const WATER2_BOX: [(f32, f32, f32); 10] = [
    (2.0, 61.0, 26.0),
    (16.0, 31.0, 15.0),
    (21.0, 22.0, 14.0),
    (26.0, 12.0, 11.0),
    (18.0, 27.0, 11.0),
    (25.0, 13.0, 20.0),
    (26.0, 12.0, 14.0),
    (24.0, 15.0, 14.0),
    (22.0, 19.0, 17.0),
    (22.0, 19.0, 16.0),
];

/// 마을 뒤편 뿌리 문(`assets/art/root_door.png`, `tools/art/root_door_ai.py`, 0341): 44칸 한 줄, 칸 바닥에 앉아 있다.
pub const ROOT_DOOR_CELL: f32 = 44.0;
pub const ROOT_DOOR_CLOSED: u32 = 0;
pub const ROOT_DOOR_OPENING: u32 = 1;
pub const ROOT_DOOR_OPEN: u32 = 2;

/// 고유 재주 그림(`assets/art/sig.png`, `tools/art/sig_ai.py`): 16칸 넷 — 0 독 발톱(Naïl)·1 가시 발(모모)·2 갈라지는 열매(도토)·3 울리는 머리(콩이, 0372).
/// 재주 나무의 다른 칸은 동작 그림 × 바뀌는 것으로 그리고(`app/tree.rs`), 고유 재주만 물건에 가까워 그림이다.
pub const SIG_H: [f32; 4] = [15.0, 15.0, 12.0, 12.0];

thread_local! {
    /// 고유 재주 그림의 약한 손잡이(주인은 `Art::sig`).
    static SIG: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

/// 고유 재주 `i`의 그림을 그림의 가운데가 `c`에 오게 `k`배로(없으면 false — 부르는 쪽이 옛 점 그림).
pub fn draw_sig_art(i: usize, c: Vec2, k: f32, tint: Color) -> bool {
    let h = SIG_H.get(i).copied().unwrap_or(0.0);
    SIG.with(|t| draw_item_cell(t.borrow().as_ref(), i, h, c, k, tint))
}

thread_local! {
    /// 부탁 물건 그림의 약한 손잡이(주인은 `Art::quests`).
    static QUEST: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 굴의 것 그림의 약한 손잡이(주인은 `Art::den`).
    static DEN: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static CAMP: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 햇볕 언덕의 것 그림의 약한 손잡이(주인은 `Art::hill`).
    static HILL: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 바람 너머의 것 그림의 약한 손잡이(주인은 `Art::beyond`).
    static BEYOND: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static WATER: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 못의 나룻배 그림의 약한 손잡이(주인은 `Art::boat`).
    static BOAT: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 물가 숲에 남은 것 그림의 약한 손잡이(주인은 `Art::water2`).
    static WATER2: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 수관 마을의 것 그림의 약한 손잡이(주인은 `Art::canopy`).
    static CANOPY: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 잊힌 정원의 것 그림의 약한 손잡이(주인은 `Art::garden`·`Art::garden_vine`).
    static GARDEN: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static GARDEN_VINE: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static GARDEN_SMALL: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static ENDING_SMALL: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    static GARDEN_OAK: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 뿌리 문 그림의 약한 손잡이(주인은 `Art::root_door`).
    static ROOT_DOOR: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

/// 뿌리 문 한 칸(`ROOT_DOOR_*`)을 **발밑** `feet`(가운데, 그림의 맨 아랫줄 바로 아래)에 그린다. 없으면 false.
pub fn draw_root_door_art(frame: u32, feet: Vec2) -> bool {
    ROOT_DOOR.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - ROOT_DOOR_CELL / 2.0).round(),
            (feet.y - ROOT_DOOR_CELL).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * ROOT_DOOR_CELL,
                    0.0,
                    ROOT_DOOR_CELL,
                    ROOT_DOOR_CELL,
                ))),
                ..Default::default()
            },
        );
        true
    })
}

/// 부탁 물건 `i`의 그림을 그림의 가운데가 `c`에 오게 `k`배로(없으면 false — 부르는 쪽이 옛 코드 그림).
pub fn draw_quest_art(i: usize, c: Vec2, k: f32, tint: Color) -> bool {
    let h = QUEST_H.get(i).copied().unwrap_or(0.0);
    QUEST.with(|t| draw_item_cell(t.borrow().as_ref(), i, h, c, k, tint))
}

/// 야영 자리의 것 한 칸을 **발밑** `feet`(가운데, 그림의 맨 아랫줄)에 그린다. 없으면 false — 코드 그림으로.
pub fn draw_camp_art(frame: u32, feet: Vec2) -> bool {
    CAMP.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - CAMP_CELL / 2.0).round(),
            (feet.y - (CAMP_CELL - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * CAMP_CELL,
                    0.0,
                    CAMP_CELL,
                    CAMP_CELL,
                ))),
                ..Default::default()
            },
        );
        true
    })
}

/// 바람 너머의 것 한 칸(`traveler_cell`·`BEYOND_POST`~)을 **발밑** `feet`(가운데, 그림의 맨 아랫줄)에 그린다. 없으면 false — 부르는 쪽이
/// 코드 그림으로.
pub fn draw_beyond_art(frame: u32, feet: Vec2, flip: bool, tint: Color) -> bool {
    BEYOND.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - BEYOND_CELL / 2.0).round(),
            (feet.y - (BEYOND_CELL - 1.0)).round(),
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * BEYOND_CELL,
                    0.0,
                    BEYOND_CELL,
                    BEYOND_CELL,
                ))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 햇볕 언덕의 것 한 칸(`HILL_*`)을 **발밑** `feet`(가운데, 그림의 맨 아랫줄)에 그린다. `flip`이면 좌우로 뒤집는다.
/// 없으면 false — 부르는 쪽이 코드 그림으로.
pub fn draw_hill_art(frame: u32, feet: Vec2, flip: bool, tint: Color) -> bool {
    HILL.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - HILL_CELL / 2.0).round(),
            (feet.y - (HILL_CELL - 1.0)).round(),
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * HILL_CELL,
                    0.0,
                    HILL_CELL,
                    HILL_CELL,
                ))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 물가 숲의 것 그림(`water.png`, M5): 발밑 `feet`(칸 아래 가운데)에. 그림이 없으면 false(코드 그림으로).
pub fn draw_water_art(frame: u32, feet: Vec2, flip: bool, tint: Color) -> bool {
    WATER.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - WATER_CELL / 2.0).round(),
            (feet.y - (WATER_CELL - 1.0)).round(),
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * WATER_CELL,
                    0.0,
                    WATER_CELL,
                    WATER_CELL,
                ))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 못의 나룻배와 배에 앉은 둘(0496, `assets/art/boat.png`, `tools/art/boat_ai.py`): 64×48 칸 한 줄, 모두 칸 바닥·가운데에 앉는다.
/// 뱃머리·얼굴이 오른쪽 — 왼쪽을 보면 뒤집는다.
pub const BOAT_CELL: (f32, f32) = (64.0, 48.0);
/// 배(빈 긴 배).
pub const BOAT_HULL: u32 = 0;
/// 배의 앞 뱃전(가까운 뱃몸): 탄 이들 위에 한 번 더 그려 앉은 엉덩이·다리를 가린다.
pub const BOAT_FRONT: u32 = 1;
/// 배에 앉은 Naïl(두 발톱을 앞으로 — 장대를 쥔 손)·앉은 포포.
pub const BOAT_NAIL_SIT: u32 = 2;
pub const BOAT_POPO_SIT: u32 = 3;

/// 나룻배 시트의 칸 하나: 발밑 `feet`(칸 아래 가운데)에. 그림이 없으면 false(코드 그림으로).
pub fn draw_boat_art(frame: u32, feet: Vec2, flip: bool) -> bool {
    BOAT.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let (cw, ch) = BOAT_CELL;
        draw_texture_ex(
            tex,
            (feet.x - cw / 2.0).round(),
            (feet.y - (ch - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * cw, 0.0, cw, ch))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 햇볕 언덕의 것 그림(`hill.png`)을 읽었나.
pub fn has_hill_art() -> bool {
    HILL.with(|t| t.borrow().is_some())
}

/// 물가 숲의 것 그림(`water.png`)을 읽었나.
pub fn has_water_art() -> bool {
    WATER.with(|t| t.borrow().is_some())
}

/// 수관 마을의 것 그림(`canopy.png`)을 읽었나.
pub fn has_canopy_art() -> bool {
    CANOPY.with(|t| t.borrow().is_some())
}

/// 수관 마을의 것 그림(`canopy.png`, M6): 앉는 칸(0~6·13~17)을 발밑 `feet`(칸 아래 가운데)에. 그림이 없으면 false(코드 그림으로).
pub fn draw_canopy_art(frame: u32, feet: Vec2, flip: bool) -> bool {
    CANOPY.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - CANOPY_CELL / 2.0).round(),
            (feet.y - (CANOPY_CELL - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * CANOPY_CELL,
                    0.0,
                    CANOPY_CELL,
                    CANOPY_CELL,
                ))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 정원의 덩굴 그림(`garden_vine.png`)을 읽었나.
pub fn has_garden_vine_art() -> bool {
    GARDEN_VINE.with(|t| t.borrow().is_some())
}

/// 잊힌 정원의 것 그림(`garden.png`, M7): 칸 하나를 발밑 `feet`(칸 아래 가운데)에. 그림이 없으면 false(코드 그림으로).
pub fn draw_garden_art(frame: u32, feet: Vec2, flip: bool) -> bool {
    GARDEN.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - GARDEN_CELL / 2.0).round(),
            (feet.y - (GARDEN_CELL - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * GARDEN_CELL,
                    0.0,
                    GARDEN_CELL,
                    GARDEN_CELL,
                ))),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 정원의 덩굴(`garden_vine.png`): 칸 하나를 발밑 `feet`에, 그림 키의 `show`(0..1)만큼 — 위에서부터 그만큼을 잘라 발밑에
/// 세운다(땅에서 솟는 벽·가라앉는 벽). 그림이 없으면 false.
pub fn draw_garden_vine(frame: u32, feet: Vec2, show: f32) -> bool {
    GARDEN_VINE.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let h = GARDEN_VINE_SIZE[frame as usize].1;
        let shown = (h * show.clamp(0.0, 1.0)).round();
        if shown < 1.0 {
            return true;
        }
        let c = GARDEN_VINE_CELL;
        draw_texture_ex(
            tex,
            (feet.x - c / 2.0).round(),
            (feet.y - shown).round() + 1.0,
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * c, c - h, c, shown))),
                ..Default::default()
            },
        );
        true
    })
}

/// 정원의 참나무(`garden_oak.png`, 0418): 칸 하나를 발밑 `feet`에. 그림이 없으면 false.
pub fn draw_garden_oak(frame: u32, feet: Vec2) -> bool {
    GARDEN_OAK.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let c = GARDEN_OAK_CELL;
        draw_texture_ex(
            tex,
            (feet.x - c / 2.0).round(),
            (feet.y - (c - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * c, 0.0, c, c))),
                ..Default::default()
            },
        );
        true
    })
}

/// 선반 앞의 작은 것(`ending_small.png`, 0447): 칸 하나를 발밑 `feet`(칸 아래 가운데)에. 그림이 없거나 칸이 없으면 false(코드 그림으로).
pub fn draw_ending_small(frame: u32, feet: Vec2) -> bool {
    if frame as usize >= ENDING_SMALL_SIZE.len() {
        return false;
    }
    ENDING_SMALL.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let c = ENDING_SMALL_CELL;
        draw_texture_ex(
            tex,
            (feet.x - c / 2.0).round(),
            (feet.y - (c - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * c, 0.0, c, c))),
                ..Default::default()
            },
        );
        true
    })
}

/// 정원의 작은 것(`garden_small.png`, 0417): 칸 하나를 발밑 `feet`에. 그림이 없으면 false(코드 그림으로).
pub fn draw_garden_small(frame: u32, feet: Vec2) -> bool {
    GARDEN_SMALL.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let c = GARDEN_SMALL_CELL;
        draw_texture_ex(
            tex,
            (feet.x - c / 2.0).round(),
            (feet.y - (c - 1.0)).round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * c, 0.0, c, c))),
                ..Default::default()
            },
        );
        true
    })
}

/// 수관 마을의 다리 조각(칸 7~12)을 왼쪽 위 `at`에. `len`이 있으면 그 길이만(가로 조각은 너비, 세로 조각은 키 — 마지막
/// 가운데 조각을 자른다). 그림이 없으면 false.
pub fn draw_canopy_piece(frame: u32, at: Vec2, len: Option<f32>) -> bool {
    CANOPY.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let (w, h) = CANOPY_PIECE[(frame - CANOPY_BRIDGE_H[0]) as usize];
        let vertical = CANOPY_BRIDGE_V.contains(&frame);
        let (w, h) = match (len, vertical) {
            (Some(l), false) => (l.min(w), h),
            (Some(l), true) => (w, l.min(h)),
            (None, _) => (w, h),
        };
        draw_texture_ex(
            tex,
            at.x.round(),
            at.y.round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * CANOPY_CELL, 0.0, w, h))),
                ..Default::default()
            },
        );
        true
    })
}

/// 줄사다리 조각(칸 18~21)을 띠의 위 가운데 `top`에 그리고 그 키를 돌려준다(다음 조각은 그만큼 아래에). 그림이 없으면 None.
pub fn draw_canopy_ladder(frame: u32, top: Vec2) -> Option<f32> {
    CANOPY.with(|t| {
        let t = t.borrow();
        let tex = t.as_ref()?;
        let (w, h) = CANOPY_LADDER_SIZE[(frame - CANOPY_LADDER_CAP) as usize];
        draw_texture_ex(
            tex,
            (top.x - w / 2.0).round(),
            top.y.round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(Rect::new(frame as f32 * CANOPY_CELL, 0.0, w, h))),
                ..Default::default()
            },
        );
        Some(h)
    })
}

/// 물가 숲에 남은 것 그림(`water2.png`, 0382)의 한 칸 중 그림이 든 네모(시트 좌표) — `WATER2_BOX`로.
fn water2_rect(frame: u32) -> Rect {
    let (left, w, h) = WATER2_BOX[frame as usize];
    Rect::new(frame as f32 * WATER2_CELL + left, WATER2_CELL - h, w, h)
}

/// 물가 숲에 남은 것 그림(`water2.png`, 0382): 발밑 `feet`(그림 아래 가운데)에, `quarter`번 90° 돌려(1 = 시계 방향).
/// 돌릴 때도 가운데는 그대로 — 돈 그림의 아래 가운데가 `feet`. 그림이 없으면 false(코드 그림으로).
pub fn draw_water2_art(frame: u32, feet: Vec2, flip: bool, quarter: u8) -> bool {
    WATER2.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let r = water2_rect(frame);
        let turned = quarter % 2 == 1;
        let (bw, bh) = if turned { (r.h, r.w) } else { (r.w, r.h) };
        // 돌아간 그림의 왼쪽 위(정수) → 돌리기 전 네모의 왼쪽 위(가운데가 같다).
        let left = (feet.x - (bw / 2.0).floor()).round();
        let top = (feet.y - bh + 1.0).round();
        let cx = left + bw / 2.0;
        let cy = top + bh / 2.0;
        draw_texture_ex(
            tex,
            cx - r.w / 2.0,
            cy - r.h / 2.0,
            WHITE,
            DrawTextureParams {
                source: Some(inset(r)),
                flip_x: flip,
                rotation: quarter as f32 * std::f32::consts::FRAC_PI_2,
                ..Default::default()
            },
        );
        true
    })
}

/// `draw_water2_art`의 한 띠: 칸 그림의 `rows`(그림 위에서부터 줄) 띠를 `at`(왼쪽 위)에 `h` 높이로 늘여 그린다 — 구르는 통나무의
/// 껍질을 길이만큼 늘이고(앞모습 원본은 짧다), 갈대를 줄마다 기울인다.
pub fn draw_water2_band(frame: u32, rows: (f32, f32), at: Vec2, h: f32, flip: bool) -> bool {
    WATER2.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        let r = water2_rect(frame);
        let src = Rect::new(r.x, r.y + rows.0, r.w, rows.1 - rows.0);
        draw_texture_ex(
            tex,
            at.x.round(),
            at.y.round(),
            WHITE,
            DrawTextureParams {
                source: Some(inset(src)),
                dest_size: Some(vec2(r.w, h)),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 굴의 것 그림(`den.png`)을 읽었나.
pub fn has_den_art() -> bool {
    DEN.with(|t| t.borrow().is_some())
}

/// 굴의 것 한 칸(드릴 빼고)을 **발밑** `feet`(가운데)에 그린다. 없으면 false.
pub fn draw_den_art(frame: u32, feet: Vec2, tint: Color) -> bool {
    DEN.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            (feet.x - DEN_CELL / 2.0).round(),
            (feet.y - (DEN_CELL - 1.0)).round(),
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * DEN_CELL,
                    0.0,
                    DEN_CELL,
                    DEN_CELL,
                ))),
                ..Default::default()
            },
        );
        true
    })
}

/// Naïl의 드릴을 가운데 `c`에, `angle`(라디안, 오른쪽 = 0)로 돌려 `k`배로. `flip`이면 위아래를 뒤집는다 —
/// 홈이 비스듬해서 번갈아 뒤집으면 도는 것처럼 보인다. 없으면 false.
pub fn draw_den_drill(c: Vec2, angle: f32, k: f32, flip: bool, tint: Color) -> bool {
    DEN.with(|t| {
        let t = t.borrow();
        let Some(tex) = t.as_ref() else {
            return false;
        };
        draw_texture_ex(
            tex,
            c.x - DEN_CELL / 2.0 * k,
            c.y - DEN_CELL / 2.0 * k,
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    DEN_DRILL as f32 * DEN_CELL,
                    0.0,
                    DEN_CELL,
                    DEN_CELL,
                ))),
                dest_size: Some(vec2(DEN_CELL * k, DEN_CELL * k)),
                rotation: angle,
                flip_y: flip,
                ..Default::default()
            },
        );
        true
    })
}

thread_local! {
    /// 무기 그림의 약한 손잡이(주인은 `Art::gear`).
    static GEAR: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 장신구 그림의 약한 손잡이(주인은 `Art::charms`).
    static CHARM: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
}

/// 장신구 `i`의 그림을 그림의 가운데가 `c`에 오게 `k`배로(`draw_gear_art`와 같은 약속 — 없으면 false).
pub fn draw_charm_art(i: usize, c: Vec2, k: f32, tint: Color) -> bool {
    let h = CHARM_H.get(i).copied().unwrap_or(0.0);
    CHARM.with(|t| draw_item_cell(t.borrow().as_ref(), i, h, c, k, tint))
}

/// 16칸 한 줄 시트(무기·장신구)의 칸 `i`를 그림의 가운데가 `c`에 오게 `k`배로. 키 `h`가 0이거나 시트가 없으면 false.
fn draw_item_cell(tex: Option<&Texture2D>, i: usize, h: f32, c: Vec2, k: f32, tint: Color) -> bool {
    let Some(tex) = tex else {
        return false;
    };
    if h <= 0.0 {
        return false;
    }
    draw_texture_ex(
        tex,
        (c.x - GEAR_CELL / 2.0 * k).round(),
        (c.y - (GEAR_CELL - h / 2.0) * k).round(),
        tint,
        DrawTextureParams {
            source: Some(inset(Rect::new(
                i as f32 * GEAR_CELL,
                0.0,
                GEAR_CELL,
                GEAR_CELL,
            ))),
            dest_size: Some(vec2(GEAR_CELL * k, GEAR_CELL * k)),
            ..Default::default()
        },
    );
    true
}

/// 무기 `w`의 그림을 **그림의 가운데**가 `c`에 오게 `k`배로 그린다. 그림이 없으면(시트가 없거나 그 무기의 칸이 비었으면)
/// 아무것도 안 그리고 false — 부르는 쪽이 코드 그림으로 대신한다.
pub fn draw_gear_art(w: usize, c: Vec2, k: f32, tint: Color) -> bool {
    let h = GEAR_H.get(w).copied().unwrap_or(0.0);
    GEAR.with(|t| draw_item_cell(t.borrow().as_ref(), w, h, c, k, tint))
}

thread_local! {
    /// 줍는 것 그림의 약한 손잡이(주인은 `Art::loot`). 그리는 함수가 열다섯 곳에서 불려 인자로 넘기지 않는다.
    static LOOT: std::cell::RefCell<Option<Texture2D>> = const { std::cell::RefCell::new(None) };
    /// 줍는 것 그림을 읽었나(그리기 전에 갈래를 정해야 하는 곳 — 반딧불의 빛 자리 — 이 본다).
    pub static LOOT_READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 줍는 것 한 칸을 **그림의 가운데**가 `c`에 오게 `k`배로 그린다(`flip` = 좌우 뒤집기). 그림이 없으면 아무것도 안 그리고 false —
/// 부르는 쪽이 코드 그림으로 대신한다.
pub fn draw_loot_art(frame: u32, c: Vec2, k: f32, tint: Color, flip: bool) -> bool {
    LOOT.with(|l| {
        let l = l.borrow();
        let Some(tex) = l.as_ref() else {
            return false;
        };
        let h = LOOT_H[frame as usize];
        draw_texture_ex(
            tex,
            (c.x - LOOT_CELL / 2.0 * k).round(),
            (c.y - (LOOT_CELL - h / 2.0) * k).round(),
            tint,
            DrawTextureParams {
                source: Some(inset(Rect::new(
                    frame as f32 * LOOT_CELL,
                    0.0,
                    LOOT_CELL,
                    LOOT_CELL,
                ))),
                dest_size: Some(vec2(LOOT_CELL * k, LOOT_CELL * k)),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    })
}

/// 마을·쉼터 물건 한 칸을 발바닥 `feet`(가운데)에 그린다.
pub fn draw_hub(tex: &Texture2D, frame: u32, feet: Vec2, tint: Color) {
    draw_texture_ex(
        tex,
        (feet.x - HUB_CELL / 2.0).round(),
        (feet.y - HUB_FOOT).round(),
        tint,
        DrawTextureParams {
            source: Some(inset(Rect::new(
                frame as f32 * HUB_CELL,
                0.0,
                HUB_CELL,
                HUB_CELL,
            ))),
            ..Default::default()
        },
    );
}

/// 소품 한 칸을 발바닥 `feet`(가운데)에 그린다.
pub fn draw_prop(tex: &Texture2D, frame: u32, feet: Vec2) {
    draw_texture_ex(
        tex,
        (feet.x - PROP_CELL / 2.0).round(),
        (feet.y - PROP_FOOT).round(),
        WHITE,
        DrawTextureParams {
            source: Some(inset(Rect::new(
                frame as f32 * PROP_CELL,
                0.0,
                PROP_CELL,
                PROP_CELL,
            ))),
            ..Default::default()
        },
    );
}

/// 초상화 한 칸(원본 px).
pub const PORTRAIT: f32 = 88.0;
/// 초상화 시트 한 줄의 칸 수. 칸이 늘어 한 줄이면 2,048px를 넘는다(오래된 폰의 텍스처 한도) → 12칸씩 줄을 바꾼다.
pub const PORTRAIT_COLS: u32 = 12;

pub const CELL: f32 = 16.0;
/// Naïl 시트(nail.png)의 칸: 32×32(몸 키 23px + 뻗은 발톱·날리는 목도리, 0308 — 0238의 28칸은 v5의 치기 칸이 가장자리에 닿았다),
/// 발바닥 줄 `NAIL_FOOT`(칸 위에서). 다른 시트는 `CELL`.
pub const NAIL_CELL: f32 = 32.0;
pub const NAIL_FOOT: f32 = 30.0;
/// 줄 0에서 파고드는 두 칸(숙임·머리부터)의 첫 열 — 걷기 넷(열 2~5) 다음(0308).
pub const NAIL_DIVE: u32 = 6;
/// 줄 0의 솟구치는 칸(두 발을 머리 곁으로 들고 뛰어오른다, 0308).
pub const NAIL_BURST: u32 = 8;

/// critters.png에서 실루엣 줄까지의 거리(그림 줄 수).
pub const CRITTER_ROWS: u32 = 22;
/// critters.png의 라쿤 줄.
pub const RACCOON_ROW: u32 = 6;
/// critters.png의 모모(물든 굴토끼) 줄(docs/decisions/0029).
pub const MOMO_ROW: u32 = 7;
/// 돌아온 모모(꽃이 핀 모습, docs/decisions/0046).
pub const MOMO_BLOOM_ROW: u32 = 8;
/// 도토(물든 청설모, 둘째 길 보스)와 돌아온 도토(docs/decisions/0052).
pub const DOTO_ROW: u32 = 9;
pub const DOTO_BACK_ROW: u32 = 10;
/// 땅강아지 수수(첫 쉼터의 장인, docs/decisions/0053).
pub const SUSU_ROW: u32 = 11;
/// 콩이(물든 세띠아르마딜로, 셋째 길 보스)와 돌아온 콩이(docs/decisions/0054).
pub const KONGI_ROW: u32 = 12;
pub const KONGI_BACK_ROW: u32 = 13;
/// 새 잡몹(0146): 뒤쥐·고슴도치(칸 4·5 = 공)·두꺼비(칸 5 = 혀 내밀기)·박쥐(칸 0~3 날갯짓, 5 내리꽂기)·실버섯(칸 4 = 부풂).
pub const SHREW_ROW: u32 = 14;
pub const HEDGEHOG_ROW: u32 = 15;
pub const TOAD_ROW: u32 = 16;
pub const BAT_ROW: u32 = 17;
pub const SPORE_ROW: u32 = 18;
/// 토끼풀(물든 어미 굴토끼, 0165)과 돌아온 토끼풀, 아기 굴토끼(박하·민들레, 깨어난 모습).
pub const CLOVER_ROW: u32 = 19;
pub const CLOVER_BACK_ROW: u32 = 20;
pub const BABY_ROW: u32 = 21;
/// critters 줄(0..`CRITTER_ROWS`)이 다 찬 뒤의 큰 시트 번호(0275 P4): 이 값부터는 critters.png에 줄이 없고 `BIG_SHEETS`에만 있다.
/// 번쩍임(흰 실루엣)은 다른 줄처럼 `+ CRITTER_ROWS`.
pub const BIG_ONLY: u32 = 100;
/// 가재·소금쟁이(0275 P4, `mobs_ai.py` → `crayfish.png`·`strider.png` 32칸).
pub const CRAYFISH_ROW: u32 = BIG_ONLY;
pub const STRIDER_ROW: u32 = BIG_ONLY + 1;
/// 무무(넷째 길의 주인, 0275 P5, `mobs_ai.py` → `mumu.png` 56칸 — 몸이 길다).
pub const MUMU_ROW: u32 = BIG_ONLY + 2;
/// 풀린 무무(0275, `mumu_freed.png` — 싸움 시트를 고쳐 그린 판): 풀려남 컷씬의 배우.
pub const MUMU_FREED_ROW: u32 = BIG_ONLY + 3;
/// 2장 개미(0337, `mobs_ai.py` → `ant.png` 24칸 — 칸 8 = 파헤치기 `frame::SPECIAL`).
pub const ANT_ROW: u32 = BIG_ONLY + 4;
/// 등짐 진 포포(2장 마을 밖, 0338, `neighbors_ai.py` → `popo_pack.png` 32칸 — 칸 12·13 웅크려 숨기·엿보기).
pub const POPO_PACK_ROW: u32 = BIG_ONLY + 5;
/// 황새 두두(2장 햇볕 언덕의 주인, 0338, `mobs_ai.py` → `dudu.png` 64칸 — 칸 8~12 `frame::STORK_*`).
pub const DUDU_ROW: u32 = BIG_ONLY + 6;
/// 라미(2장 언덕의 원정대 들쥐, 0337·0342, `neighbors_ai.py` → `rami.png` 32칸 — 칸 4 길 가리키기·5 기쁨·6~9 걷기·10 지도 그리기·11 시무룩).
pub const RAMI_ROW: u32 = BIG_ONLY + 7;
/// 2장 언덕 잡몹(0337 시트, M4-3에서 게임에): 풍뎅이·작은 거미 24칸, 호박벌 32칸(박힘 칸의 꽃줄기·날개). 칸 8 = `frame::SPECIAL`.
pub const BEETLE_ROW: u32 = BIG_ONLY + 8;
pub const SPIDER_ROW: u32 = BIG_ONLY + 9;
pub const BUMBLEBEE_ROW: u32 = BIG_ONLY + 10;
/// 미루(2장 물가 숲의 나루지기 수달, M5, `neighbors_ai.py` → `miru.png` 32칸 — 칸 4 빠른 말·5 기쁨·6~9 걷기·10 장대 밀기·11 걱정).
pub const MIRU_ROW: u32 = BIG_ONLY + 11;
/// 다루(2장 물가 숲의 주인, 둑 목수 비버, M5, `mobs_ai.py` → `daru.png` 48칸 — 칸 4 꼬리 들기·5 꼬리 치기·6 맞음·7 주저앉음,
/// 칸 8~12 통나무 밀기·갉기·돌진 준비·돌진·팔짱). 싸움은 M5 뒤 — 지금은 그림만.
pub const DARU_ROW: u32 = BIG_ONLY + 12;
/// 물방개(2장 물가 숲 잡몹, M5-3, `mobs_ai.py` → `diving_beetle.png` 24칸 — 칸 8 = `frame::SPECIAL` 잠김: 등과 눈만).
pub const DIVING_BEETLE_ROW: u32 = BIG_ONLY + 13;
/// 2장 수관 마을 잡몹(0385, `mobs_ai.py`): 송충이 24칸(칸 8 = 실에 늘어진 몸)·말벌 32칸(칸 8 = 침이 껍질에 박힘)·
/// 하늘소 32칸(칸 8 = 돌아서 드러난 뒤 — 약점).
pub const CATERPILLAR_ROW: u32 = BIG_ONLY + 14;
pub const WASP_ROW: u32 = BIG_ONLY + 15;
pub const LONGHORN_ROW: u32 = BIG_ONLY + 16;
/// 하미(2장 수관 마을의 바구니지기 하늘다람쥐, M6, `neighbors_ai.py` → `hami.png` 32칸 — 칸 4·5 말하기·6~9 걷기·
/// 10 한숨·11 놀람·12 활공 `frame::HAMI_*`).
pub const HAMI_ROW: u32 = BIG_ONLY + 17;
/// 마리와 모리(2장 수관 마을의 주인 까치 내외, M6, `mobs_ai.py` → `mari.png`·`mori.png` 48칸 — 마리는 목에 쇠고리, 모리는 머리에
/// 병뚜껑. 칸 0 서기·1 날숨·2 깡충(걷기)·4 내리꽂기 채비·5 내리꽂기·6 맞음·7 벌러덩(어질어질 — 틈), 8 날갯바람·9 고리 나르기
/// `frame::MAGPIE_*`). 싸움은 꼭대기 지도와 함께 — 지금은 그림만.
pub const MARI_ROW: u32 = BIG_ONLY + 18;
pub const MORI_ROW: u32 = BIG_ONLY + 19;
/// 2장 잊힌 정원 잡몹(M7, `mobs_ai.py`): 민달팽이 24칸(칸 8 = 끈끈한 자국 웅덩이에 앉음)·사마귀(정예) 32칸(칸 8 = 뒷걸음,
/// 9 = 둘째 베기). 싸움은 뜰과 함께 — 지금은 그림만.
pub const SLUG_ROW: u32 = BIG_ONLY + 20;
pub const MANTIS_ROW: u32 = BIG_ONLY + 21;
/// 큰 시트 둘째 묶음(M7): 첫 묶음(`BIG_ONLY` + 0..`CRITTER_ROWS`)이 다 차서 그 실루엣 줄 뒤에서 다시 센다 — 번쩍임은 여기도
/// `+ CRITTER_ROWS`(`row_base`가 묶음마다 나눈다).
pub const BIG_MORE: u32 = BIG_ONLY + 2 * CRITTER_ROWS;
/// 윗마을 사람 넷(2장 수관 마을 C-2, 0406, `neighbors_ai.py` → `upper_fix.png`·`upper_cut.png`·`upper_path.png`·
/// `upper_kid.png` 32칸 — 칸 0·1 서기, 4·5 말하기): `lore::Folk::Upper` 번호 차례(고치자 · 끊자 · 새 길 · 아이).
pub const UPPER_ROWS: [u32; 4] = [BIG_MORE, BIG_MORE + 1, BIG_MORE + 2, BIG_MORE + 3];
/// 2장 바람 너머 잡몹(0433·0434, `mobs_ai.py` → `spiderling.png`·`ropekeeper.png` 24칸): 새끼 거미(칸 8 = 실에 거꾸로
/// 매달림 — 떨어져 내려오는 동안)·줄지기 거미(등에 줄 타래, 칸 8 = 제 줄에 감김 — 받아쳐 되감긴 동안).
pub const SPIDERLING_ROW: u32 = BIG_MORE + 4;
pub const ROPEKEEPER_ROW: u32 = BIG_MORE + 5;
/// 토리(2장 잊힌 정원의 주인 어치, 0485, `mobs_ai.py` → `jay.png` 40칸 — 칸 0 서기·1 날숨·2 깡충·4 날개 위(활강 채비)·5 낮은
/// 활강·6 맞음·7 벌러덩, 8 날개 아래·9 도토리 떨구기·10 줄 당기기·11 웅크려 앉음·12 자리 부르기 `frame::JAY_*`).
pub const JAY_ROW: u32 = BIG_MORE + 6;
/// 조청 할배(2장 바람 너머의 주인, 0485, `mobs_ai.py` → `warden.png` 56칸 — 칸 0 서기·1 날숨·2·3 걷기·4 앞다리 들기·5 찍기·
/// 6 맞음(눈이 보인다)·7 지쳐 앉음, 8 겨누기·9 줄 쏘기(꽁무니에서 뒤로)·10 줄 뜯기·11 매듭 세기 `frame::WARDEN_*`).
pub const WARDEN_ROW: u32 = BIG_MORE + 7;
/// 수달 아이(2장 물가 숲의 고르는 일 ① 조개 목걸이, 0448 — 그림 0488, `neighbors_ai.py` → `otter_kid.png` 32칸 — 칸 0·1 걱정하는
/// 서기, 4·5 조개 목걸이를 든 칸 `frame::OTTER_KID_NECKLACE`(돌려받은 뒤), 6·7 웃는 서기(예비)).
pub const OTTER_KID_ROW: u32 = BIG_MORE + 8;

/// 시트 줄 번호 → (실루엣을 뺀 줄, 흰 실루엣인가).
fn row_base(row: u32) -> (u32, bool) {
    if row >= BIG_ONLY {
        // 묶음(그림 줄 `CRITTER_ROWS` + 실루엣 줄 `CRITTER_ROWS`)마다 나눈다 — 첫 묶음은 옛 번호 그대로.
        let k = row - BIG_ONLY;
        let band = BIG_ONLY + k / (2 * CRITTER_ROWS) * (2 * CRITTER_ROWS);
        let within = k % (2 * CRITTER_ROWS);
        (band + within % CRITTER_ROWS, within >= CRITTER_ROWS)
    } else {
        (row % CRITTER_ROWS, row >= CRITTER_ROWS)
    }
}

impl Art {
    /// 시작할 때 읽는 그림 파일(assets 기준). main이 `loading::prefetch`로 한꺼번에 받는다(0092).
    /// `load`의 경로와 같아야 한다(다르면 그 파일만 따로 받는다 — 느릴 뿐 틀리지 않는다).
    pub fn files() -> Vec<String> {
        let mut v: Vec<String> = ["art/nail.png", "art/tiles.png"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        v.extend(
            [
                "art/portraits.png",
                "art/critters.png",
                "art/chief.png",
                "art/halmae.png",
                "art/props.png",
                "art/plants.png",
                "art/hub.png",
                "art/loot.png",
                "art/gear.png",
                "art/charms.png",
                "art/quests.png",
                "art/den.png",
                "art/camp.png",
                "art/hill.png",
                "art/beyond.png",
                "art/water.png",
                "art/water2.png",
                "art/boat.png",
                "art/canopy.png",
                "art/garden.png",
                "art/garden_vine.png",
                "art/garden_small.png",
                "art/ending_small.png",
                "art/garden_oak.png",
                "art/root_door.png",
                "art/sig.png",
                "art/tree.png",
                "art/strata.png",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        v.extend(DIG_SHEETS.iter().map(|(f, _)| f.to_string()));
        v.extend(BIG_SHEETS.iter().map(|b| b.file.to_string()));
        v.extend(
            crate::illust::Illust::LOADED
                .iter()
                .map(|il| format!("art/illust/{}.png", il.spec().file)),
        );
        v.push("art/illust/title.png".into());
        v.push("art/illust/title_fog.png".into());
        v.extend(SUNNY_FILES.iter().map(|f| format!("{SUNNY}/{f}")));
        v
    }

    pub async fn load() -> Option<Self> {
        let nail = crate::loading::texture("art/nail.png").await.ok()?;
        let tiles_img = crate::loading::image("art/tiles.png").await.ok()?;
        let tiles = Texture2D::from_image(&tiles_img);
        nail.set_filter(FilterMode::Nearest);
        tiles.set_filter(FilterMode::Nearest);
        let portraits = crate::loading::texture("art/portraits.png").await.ok();
        if let Some(p) = &portraits {
            p.set_filter(FilterMode::Nearest);
        }
        let critters = crate::loading::texture("art/critters.png").await.ok();
        if let Some(c) = &critters {
            c.set_filter(FilterMode::Nearest);
        }
        let (chief, chief_body) = match crate::loading::image("art/chief.png").await {
            Ok(img) => {
                let body = body_box(&img, CHIEF.cell, 1);
                let t = Texture2D::from_image(&img);
                t.set_filter(FilterMode::Nearest);
                (Some(t), body)
            }
            Err(_) => (None, Rect::new(0.0, 0.0, CHIEF.cell, CHIEF.cell)),
        };
        let props = crate::loading::texture("art/props.png").await.ok();
        if let Some(p) = &props {
            p.set_filter(FilterMode::Nearest);
        }
        let plants_img = crate::loading::image("art/plants.png").await.ok();
        let plants = plants_img.as_ref().map(|img| {
            let t = Texture2D::from_image(img);
            t.set_filter(FilterMode::Nearest);
            t
        });
        let hub = crate::loading::texture("art/hub.png").await.ok();
        if let Some(h) = &hub {
            h.set_filter(FilterMode::Nearest);
        }
        let loot = crate::loading::texture("art/loot.png").await.ok();
        if let Some(l) = &loot {
            l.set_filter(FilterMode::Nearest);
        }
        LOOT.with(|c| *c.borrow_mut() = loot.as_ref().map(|l| l.weak_clone()));
        LOOT_READY.with(|r| r.set(loot.is_some()));
        let gear = crate::loading::texture("art/gear.png").await.ok();
        if let Some(g) = &gear {
            g.set_filter(FilterMode::Nearest);
        }
        GEAR.with(|c| *c.borrow_mut() = gear.as_ref().map(|g| g.weak_clone()));
        let charms = crate::loading::texture("art/charms.png").await.ok();
        if let Some(c) = &charms {
            c.set_filter(FilterMode::Nearest);
        }
        CHARM.with(|c| *c.borrow_mut() = charms.as_ref().map(|t| t.weak_clone()));
        let quests = crate::loading::texture("art/quests.png").await.ok();
        if let Some(q) = &quests {
            q.set_filter(FilterMode::Nearest);
        }
        QUEST.with(|c| *c.borrow_mut() = quests.as_ref().map(|t| t.weak_clone()));
        let den_img = crate::loading::image("art/den.png").await.ok();
        let den = den_img.as_ref().map(|img| {
            let t = Texture2D::from_image(img);
            t.set_filter(FilterMode::Nearest);
            t
        });
        DEN.with(|c| *c.borrow_mut() = den.as_ref().map(|t| t.weak_clone()));
        let camp = crate::loading::texture("art/camp.png").await.ok();
        if let Some(c) = &camp {
            c.set_filter(FilterMode::Nearest);
        }
        CAMP.with(|c| *c.borrow_mut() = camp.as_ref().map(|t| t.weak_clone()));
        let hill = crate::loading::texture("art/hill.png").await.ok();
        if let Some(h) = &hill {
            h.set_filter(FilterMode::Nearest);
        }
        HILL.with(|c| *c.borrow_mut() = hill.as_ref().map(|t| t.weak_clone()));
        let beyond = crate::loading::texture("art/beyond.png").await.ok();
        if let Some(h) = &beyond {
            h.set_filter(FilterMode::Nearest);
        }
        BEYOND.with(|c| *c.borrow_mut() = beyond.as_ref().map(|t| t.weak_clone()));
        let water = crate::loading::texture("art/water.png").await.ok();
        if let Some(h) = &water {
            h.set_filter(FilterMode::Nearest);
        }
        WATER.with(|c| *c.borrow_mut() = water.as_ref().map(|t| t.weak_clone()));
        let water2 = crate::loading::texture("art/water2.png").await.ok();
        if let Some(h) = &water2 {
            h.set_filter(FilterMode::Nearest);
        }
        WATER2.with(|c| *c.borrow_mut() = water2.as_ref().map(|t| t.weak_clone()));
        let boat = crate::loading::texture("art/boat.png").await.ok();
        if let Some(h) = &boat {
            h.set_filter(FilterMode::Nearest);
        }
        BOAT.with(|c| *c.borrow_mut() = boat.as_ref().map(|t| t.weak_clone()));
        let canopy = crate::loading::texture("art/canopy.png").await.ok();
        if let Some(h) = &canopy {
            h.set_filter(FilterMode::Nearest);
        }
        CANOPY.with(|c| *c.borrow_mut() = canopy.as_ref().map(|t| t.weak_clone()));
        let garden = crate::loading::texture("art/garden.png").await.ok();
        if let Some(h) = &garden {
            h.set_filter(FilterMode::Nearest);
        }
        GARDEN.with(|c| *c.borrow_mut() = garden.as_ref().map(|t| t.weak_clone()));
        let garden_vine = crate::loading::texture("art/garden_vine.png").await.ok();
        if let Some(h) = &garden_vine {
            h.set_filter(FilterMode::Nearest);
        }
        GARDEN_VINE.with(|c| *c.borrow_mut() = garden_vine.as_ref().map(|t| t.weak_clone()));
        let garden_small = crate::loading::texture("art/garden_small.png").await.ok();
        if let Some(h) = &garden_small {
            h.set_filter(FilterMode::Nearest);
        }
        GARDEN_SMALL.with(|c| *c.borrow_mut() = garden_small.as_ref().map(|t| t.weak_clone()));
        let ending_small = crate::loading::texture("art/ending_small.png").await.ok();
        if let Some(h) = &ending_small {
            h.set_filter(FilterMode::Nearest);
        }
        ENDING_SMALL.with(|c| *c.borrow_mut() = ending_small.as_ref().map(|t| t.weak_clone()));
        let garden_oak = crate::loading::texture("art/garden_oak.png").await.ok();
        if let Some(h) = &garden_oak {
            h.set_filter(FilterMode::Nearest);
        }
        GARDEN_OAK.with(|c| *c.borrow_mut() = garden_oak.as_ref().map(|t| t.weak_clone()));
        let root_door = crate::loading::texture("art/root_door.png").await.ok();
        if let Some(d) = &root_door {
            d.set_filter(FilterMode::Nearest);
        }
        ROOT_DOOR.with(|c| *c.borrow_mut() = root_door.as_ref().map(|t| t.weak_clone()));
        let sig = crate::loading::texture("art/sig.png").await.ok();
        if let Some(s) = &sig {
            s.set_filter(FilterMode::Nearest);
        }
        SIG.with(|c| *c.borrow_mut() = sig.as_ref().map(|t| t.weak_clone()));
        let tree = crate::loading::texture("art/tree.png").await.ok();
        if let Some(t) = &tree {
            t.set_filter(FilterMode::Nearest);
        }
        let halmae = crate::loading::texture("art/halmae.png").await.ok();
        if let Some(h) = &halmae {
            h.set_filter(FilterMode::Nearest);
        }
        let mut big = Vec::new();
        let mut big_body = Vec::new();
        for b in BIG_SHEETS {
            let full = Rect::new(0.0, 0.0, b.cell, b.cell);
            match crate::loading::image(b.file).await {
                Ok(img) => {
                    big_body.push([body_box(&img, b.cell, 0), body_box(&img, b.cell, 1)]);
                    let t = Texture2D::from_image(&img);
                    t.set_filter(FilterMode::Nearest);
                    big.push(Some(t));
                }
                Err(_) => {
                    big_body.push([full, full]);
                    big.push(None);
                }
            }
        }
        let mut digs = Vec::new();
        for (file, _) in DIG_SHEETS {
            let t = crate::loading::texture(file).await.ok();
            if let Some(d) = &t {
                d.set_filter(FilterMode::Nearest);
            }
            digs.push(t);
        }
        let strata = crate::loading::texture("art/strata.png").await.ok();
        if let Some(t) = &strata {
            t.set_filter(FilterMode::Nearest);
        }
        let mut illust = Vec::new();
        for il in crate::illust::Illust::LOADED {
            let t = crate::loading::texture(&format!("art/illust/{}.png", il.spec().file))
                .await
                .ok();
            if let Some(t) = &t {
                t.set_filter(FilterMode::Nearest);
            }
            illust.push(t);
        }
        // 타이틀 바탕(0083). 컷씬 그림이 아니라 앨범 목록(`Illust::ALL`)에 넣지 않는다.
        let title = crate::loading::texture("art/illust/title.png").await.ok();
        if let Some(t) = &title {
            t.set_filter(FilterMode::Nearest);
        }
        let title_fog = crate::loading::texture("art/illust/title_fog.png")
            .await
            .ok();
        if let Some(t) = &title_fog {
            t.set_filter(FilterMode::Nearest);
        }
        Some(Self {
            title,
            title_fog,
            nail,
            tiles,
            tiles_img,
            sunny: load_sunny().await,
            dark: dark_mask(),
            light: light_blob(),
            critters,
            big,
            big_body,
            portraits,
            chief,
            chief_body,
            halmae,
            props,
            plants,
            plants_img,
            hub,
            loot,
            gear,
            charms,
            quests,
            den,
            camp,
            hill,
            beyond,
            water,
            water2,
            boat,
            canopy,
            garden,
            garden_vine,
            garden_small,
            ending_small,
            garden_oak,
            root_door,
            den_img,
            sig,
            tree,
            digs,
            strata,
            illust,
        })
    }
}

/// 시트 `row`줄 서기 두 칸(0·1)의 불투명 범위를 합친 사각형(칸 왼쪽 위 기준). 비었으면 칸 전체.
pub fn body_box(img: &Image, cell: f32, row: u32) -> Rect {
    let (w, h, c) = (img.width as usize, img.height as usize, cell as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for f in 0..2 {
        for y in 0..c {
            let py = row as usize * c + y;
            for x in 0..c {
                let px = f * c + x;
                if px >= w || py >= h || img.bytes[(py * w + px) * 4 + 3] == 0 {
                    continue;
                }
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x0 > x1 {
        return Rect::new(0.0, 0.0, cell, cell);
    }
    Rect::new(x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32)
}

/// 64×64 원형 어둠 마스크. 가운데는 투명, 가장자리로 갈수록 검정. 부드러운 빛이라 Linear로 늘린다.
fn dark_mask() -> Texture2D {
    let n = 64u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt();
            let t = ((d - 0.35) / 0.65).clamp(0.0, 1.0);
            let a = t * t * (3.0 - 2.0 * t);
            img.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.0, a));
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

/// 64×64 빛 구멍(0095). 가운데부터 부드럽게 옅어진다(가장자리 0). 어둠 지도에 뺄셈으로 찍는다.
fn light_blob() -> Texture2D {
    let n = 64u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt().min(1.0);
            let t = 1.0 - d;
            let a = t * t * (3.0 - 2.0 * t);
            img.set_pixel(x as u32, y as u32, Color::new(0.0, 0.0, 0.0, a));
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

/// 시트의 칸 사각형.
/// Naïl 시트의 칸(0206).
pub fn nail_cell(col: u32, row: u32) -> Rect {
    inset(Rect::new(
        col as f32 * NAIL_CELL,
        row as f32 * NAIL_CELL,
        NAIL_CELL,
        NAIL_CELL,
    ))
}

/// Naïl 칸을 그릴 왼쪽 위(월드): 발바닥이 몸 자리 + 6(16칸 시절과 같은 발 자리)에 오게.
pub fn nail_origin(pos: macroquad::math::Vec2) -> macroquad::math::Vec2 {
    macroquad::math::vec2(pos.x - NAIL_CELL / 2.0, pos.y + 6.0 - NAIL_FOOT)
}

/// 새 그림 시트 하나(0206 C3): critters의 돌아온·물든 두 줄을 대신한다. 몸은 Naïl과 같은 크기, 칸은 가장 길게
/// 뻗는 칸이 들어가게(모모 차기·쓰러짐 28px → 32칸, 도토 달리기·쓰러짐은 꼬리까지 37px → 40칸, 콩이는 길의 주인이라
/// 키 20px·옆으로 긴 몸 → 32칸, 0217 — 플레이어 박치기가 몸을 37px로 뻗어 40칸, 0372, 토끼풀은 모모보다 크고 덮치기가 36px → 40칸, 0218).
pub struct BigSheet {
    pub file: &'static str,
    pub back: u32,
    /// 물든 모습 줄(시트 줄 1). 이웃(포포·수수, 0220)은 없다.
    pub tainted: Option<u32>,
    pub cell: f32,
    /// 발바닥 줄(칸 위에서).
    pub foot: f32,
    /// 걷기 네 칸의 첫 칸(따로 받은 걷기 시트를 줄 끝에 붙인 것, 0229). 0이면 없다 — 걷기 칸 2·3을 오간다.
    /// 시트가 아직 옛것(칸이 모자라면)이어도 걷기 두 칸으로 돌아간다(`Art::walk`).
    pub walk4: u32,
    /// 플레이어로 달릴 때 네 칸의 첫 칸(도토 바운드 0226, 모모는 깡충 = 걷기 네 칸). 0이면 걷기를 빠르게(`Art::run`).
    pub run4: u32,
}

/// 칸 번호의 뜻(0230 R16): critters 줄과 큰 시트가 같은 자리를 쓴다. 렌더는 숫자 대신 이 이름으로 고른다.
/// 걷기·달리기 네 칸은 시트마다 자리가 달라 표(`BigSheet::walk4`·`run4`)에 있다. Naïl(`nail.png`)은 따로(`draw_nail`).
pub mod frame {
    /// 서기 0·1(숨쉬기 두 칸).
    pub const IDLE: u32 = 0;
    /// 걷기 2·3(옛 두 칸).
    pub const WALK: u32 = 2;
    /// 큰 시트의 공중(뜀) 칸 = 걷기 둘째 칸.
    pub const AIR: u32 = 3;
    /// 웅크림·겨누기·시동.
    pub const CROUCH: u32 = 4;
    /// 말린 공(콩이·고슴도치): 4·5를 번갈아 구른다.
    pub const BALL: u32 = 4;
    /// 공격·차기·던지기·뛰어들기.
    pub const STRIKE: u32 = 5;
    pub const HURT: u32 = 6;
    /// 수달 아이(`otter_kid.png`, 0488): 조개 목걸이를 든 두 칸(숨) — 돌려받은 뒤의 서기.
    pub const OTTER_KID_NECKLACE: u32 = 4;
    /// 큰 시트의 쓰러짐(옛 critters 줄은 없어 맞음 칸으로).
    pub const DOWN: u32 = 7;
    /// 울기·부르기(대장 chief.png 칸 7, 0216). 큰 시트에서는 쓰러짐과 같은 자리라 대장만 쓴다.
    pub const HOWL: u32 = 7;
    /// 2장 잡몹만의 칸(0337, 원본의 일곱째 칸): 개미 파헤치기 · 풍뎅이 뒤집힘 · 거미 숨기 · 호박벌 박힘. 있는지는 `Art::has_special`.
    pub const SPECIAL: u32 = 8;
    /// 황새 두두(0338): 부리 박힘 · 날개 쓸기 · 날갯바람 · 가지 물기 · 부리 딱딱.
    pub const STORK_STUCK: u32 = 8;
    pub const STORK_SWEEP: u32 = 9;
    pub const STORK_GUST: u32 = 10;
    pub const STORK_TWIG: u32 = 11;
    pub const STORK_CLATTER: u32 = 12;
    /// 다루(0373, `daru.png`): 통나무 밀기·갉기(줄기 낀 칸)·돌진 채비·돌진·팔짱.
    pub const DARU_PUSH: u32 = 8;
    pub const DARU_GNAW: u32 = 9;
    pub const DARU_READY: u32 = 10;
    pub const DARU_CHARGE: u32 = 11;
    pub const DARU_ARMS: u32 = 12;
    /// 등짐 진 포포(0338): 손 적시기 · 흔적 읽기(읽을 것, 0342) · 웅크려 숨기 · 한 눈으로 엿보기.
    pub const POPO_WET: u32 = 10;
    pub const POPO_READ: u32 = 11;
    pub const POPO_HIDE: u32 = 12;
    pub const POPO_PEEK: u32 = 13;
    /// 콩이 플레이어 칸(kongi.png 12~16, 0372): 박치기 들기·박치기·박치기 뒤, 모으기(버팀), 반쯤 말기.
    pub const KONGI_BUTT_UP: u32 = 12;
    pub const KONGI_BUTT: u32 = 13;
    pub const KONGI_BUTT_AFTER: u32 = 14;
    pub const KONGI_BRACE: u32 = 15;
    pub const KONGI_HALF: u32 = 16;
    /// 하미(M6, hami.png 10~12): 한숨(귀·꼬리 처짐 — 밑동에서) · 놀람(비막이 펼쳐짐) · 활공(네 다리 쭉).
    /// 놀람·활공은 장면이 하미 배우를 직접 그릴 때(새 승강대 `lift`·꼭대기) 쓴다 — 지금은 시트에만.
    pub const HAMI_SIGH: u32 = 10;
    #[allow(dead_code)]
    pub const HAMI_SURPRISED: u32 = 11;
    #[allow(dead_code)]
    pub const HAMI_GLIDE: u32 = 12;
    /// 마리와 모리(M6, mari.png·mori.png 8·9): 날갯바람(날개를 앞으로 크게 한 번) · 나르기(마리는 쇠고리, 모리는 병뚜껑을 발에).
    pub const MAGPIE_GUST: u32 = 8;
    pub const MAGPIE_CARRY: u32 = 9;
    /// 민달팽이(0422, `slug.png` 칸 8): 끈끈한 자국 웅덩이에 앉음 · 사마귀(`mantis.png` 칸 8·9): 뒷걸음 · 둘째 베기.
    pub const SLUG_PUDDLE: u32 = 8;
    /// 토리(0485, `jay.png`): 날개 위(= 활강 채비 칸 — 날갯짓은 이 칸과 `JAY_FLY`를 오간다) · 날개 아래 · 도토리 떨구기 ·
    /// 가림막 줄 당기기 · 가지에 웅크려 앉음 · 자리 부르기(한 날개로 가리킨다).
    pub const JAY_UP: u32 = 4;
    pub const JAY_FLY: u32 = 8;
    pub const JAY_DROP: u32 = 9;
    pub const JAY_PULL: u32 = 10;
    pub const JAY_PERCH: u32 = 11;
    pub const JAY_CALL: u32 = 12;
    /// 조청 할배(0485, `warden.png`): 겨누기 · 줄 쏘기(둘 다 꽁무니가 겨눈 쪽 — 줄이 꽁무니에서 나간다) · 줄 뜯기(한 다리를
    /// 뻗는다) · 매듭 세기(풀린 뒤 다리 한끝에 앉아).
    pub const WARDEN_AIM: u32 = 8;
    pub const WARDEN_SHOOT: u32 = 9;
    pub const WARDEN_PLUCK: u32 = 10;
    pub const WARDEN_PEACE: u32 = 11;
    pub const MANTIS_BACK: u32 = 8;
    pub const MANTIS_SLASH2: u32 = 9;
}

pub const BIG_SHEETS: [BigSheet; 47] = [
    BigSheet {
        file: "art/momo.png",
        back: MOMO_BLOOM_ROW,
        tainted: Some(MOMO_ROW),
        cell: 32.0,
        walk4: 8,
        run4: 8,
        foot: 30.0,
    },
    BigSheet {
        file: "art/doto.png",
        back: DOTO_BACK_ROW,
        tainted: Some(DOTO_ROW),
        cell: 40.0,
        // 걷기 = 낮게 뛰는 바운드 네 칸(2026-10-29, doto_ai.py).
        walk4: 12,
        run4: 8,
        foot: 38.0,
    },
    BigSheet {
        file: "art/kongi.png",
        back: KONGI_BACK_ROW,
        tainted: Some(KONGI_ROW),
        cell: 40.0,
        walk4: 8,
        run4: 0,
        foot: 38.0,
    },
    BigSheet {
        file: "art/clover.png",
        back: CLOVER_BACK_ROW,
        tainted: Some(CLOVER_ROW),
        cell: 40.0,
        walk4: 8,
        run4: 0,
        foot: 38.0,
    },
    BigSheet {
        file: "art/popo.png",
        back: RACCOON_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/susu.png",
        back: SUSU_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    // 잡몹(0221): 24칸(박쥐만 날개 때문에 32), 물든 모습 하나. critters 줄 0 들쥐·1 생쥐·2 시궁쥐·3 다람쥐·4 청설모·
    // 땃쥐·고슴도치·두꺼비·박쥐·포자버섯(species.rs `sheet_row`).
    BigSheet {
        file: "art/field_mouse.png",
        back: 0,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/house_mouse.png",
        back: 1,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/sewer_rat.png",
        back: 2,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/chipmunk.png",
        back: 3,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/red_squirrel.png",
        back: 4,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/shrew.png",
        back: SHREW_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/hedgehog.png",
        back: HEDGEHOG_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/toad.png",
        back: TOAD_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/bat.png",
        back: BAT_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/spore.png",
        back: SPORE_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    // 가재(0275 P4): 몸이 길어(꼬리 + 집게) 박쥐처럼 32칸. critters 줄이 없어 `BIG_ONLY` 번호.
    BigSheet {
        file: "art/crayfish.png",
        back: CRAYFISH_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    // 소금쟁이(0275 P4): 다리를 벌리면 24칸을 넘는다.
    BigSheet {
        file: "art/strider.png",
        back: STRIDER_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    // 무무(0275 P5): 키 15에 몸 길이가 2.6배쯤(꼬리) — 56칸.
    BigSheet {
        file: "art/mumu.png",
        back: MUMU_ROW,
        tainted: None,
        cell: 56.0,
        walk4: 0,
        run4: 0,
        foot: 54.0,
    },
    // 풀린 무무(0275): 같은 칸·같은 자세, 실·붉은 빛만 없다.
    BigSheet {
        file: "art/mumu_freed.png",
        back: MUMU_FREED_ROW,
        tainted: None,
        cell: 56.0,
        walk4: 0,
        run4: 0,
        foot: 54.0,
    },
    // 2장 개미(0337): 가장자리 굴 터·털기. 물든 모습이 없다(2장의 적은 물들지 않았다).
    BigSheet {
        file: "art/ant.png",
        back: ANT_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    // 등짐 진 포포(0338): 걷기 넷(칸 6~9)은 아직 걷기 둘·서기로 채워 둔 자리 — 받으면 그 자리에 들어간다.
    BigSheet {
        file: "art/popo_pack.png",
        back: POPO_PACK_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    // 황새 두두(0338): 외곽선까지 키 56.
    BigSheet {
        file: "art/dudu.png",
        back: DUDU_ROW,
        tainted: None,
        cell: 64.0,
        walk4: 0,
        run4: 0,
        foot: 62.0,
    },
    // 라미(0337·0342): 이웃 칸(포포·수수와 같은 꼴), 걷기 넷은 영상에서.
    BigSheet {
        file: "art/rami.png",
        back: RAMI_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    // 2장 언덕 잡몹(0337 → M4-3): 개미와 같은 꼴, 물든 모습이 없다.
    BigSheet {
        file: "art/beetle.png",
        back: BEETLE_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/spider.png",
        back: SPIDER_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/bumblebee.png",
        back: BUMBLEBEE_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/diving_beetle.png",
        back: DIVING_BEETLE_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    // 다루(M5): 외곽선까지 키 46.
    BigSheet {
        file: "art/daru.png",
        back: DARU_ROW,
        tainted: None,
        cell: 48.0,
        walk4: 0,
        run4: 0,
        foot: 46.0,
    },
    // 미루(M5): 라미와 같은 이웃 칸, 걷기 넷은 영상에서.
    BigSheet {
        file: "art/miru.png",
        back: MIRU_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    // 수관 마을 잡몹(0385): 언덕 잡몹과 같은 꼴, 물든 모습이 없다.
    BigSheet {
        file: "art/caterpillar.png",
        back: CATERPILLAR_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/wasp.png",
        back: WASP_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/longhorn.png",
        back: LONGHORN_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    // 하미(M6): 미루와 같은 이웃 칸, 걷기 넷은 영상에서.
    BigSheet {
        file: "art/hami.png",
        back: HAMI_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 6,
        run4: 0,
        foot: 30.0,
    },
    // 마리와 모리(M6): 외곽선까지 키 36, 다루와 같은 주인 칸.
    BigSheet {
        file: "art/mari.png",
        back: MARI_ROW,
        tainted: None,
        cell: 48.0,
        walk4: 0,
        run4: 0,
        foot: 46.0,
    },
    BigSheet {
        file: "art/mori.png",
        back: MORI_ROW,
        tainted: None,
        cell: 48.0,
        walk4: 0,
        run4: 0,
        foot: 46.0,
    },
    // 민달팽이·사마귀(M7): 1장 잡몹 칸 · 하늘소와 같은 32칸.
    BigSheet {
        file: "art/slug.png",
        back: SLUG_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/mantis.png",
        back: MANTIS_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/upper_fix.png",
        back: UPPER_ROWS[0],
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/upper_cut.png",
        back: UPPER_ROWS[1],
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/upper_path.png",
        back: UPPER_ROWS[2],
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    BigSheet {
        file: "art/upper_kid.png",
        back: UPPER_ROWS[3],
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
    // 2장 바람 너머 잡몹(0433·0434): 언덕 잡몹과 같은 꼴, 물든 모습이 없다.
    BigSheet {
        file: "art/spiderling.png",
        back: SPIDERLING_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    BigSheet {
        file: "art/ropekeeper.png",
        back: ROPEKEEPER_ROW,
        tainted: None,
        cell: 24.0,
        walk4: 0,
        run4: 0,
        foot: 22.0,
    },
    // 토리(0485): 외곽선까지 키 32 — 포포보다 조금 크다.
    BigSheet {
        file: "art/jay.png",
        back: JAY_ROW,
        tainted: None,
        cell: 40.0,
        walk4: 0,
        run4: 0,
        foot: 38.0,
    },
    // 조청 할배(0485): 외곽선까지 키 36·너비 약 43 — 2장에서 가장 큰 몸.
    BigSheet {
        file: "art/warden.png",
        back: WARDEN_ROW,
        tainted: None,
        cell: 56.0,
        walk4: 0,
        run4: 0,
        foot: 54.0,
    },
    // 수달 아이(0488): 윗마을 사람과 같은 32칸, 걷지 않는다.
    BigSheet {
        file: "art/otter_kid.png",
        back: OTTER_KID_ROW,
        tainted: None,
        cell: 32.0,
        walk4: 0,
        run4: 0,
        foot: 30.0,
    },
];
/// critters 16칸의 발바닥 줄(critters.py "발바닥 y=14").
pub const CRITTER_FOOT: f32 = 14.0;

/// critters 줄·칸 하나를 그릴 시트·칸 자리·칸 크기·발바닥 줄.
pub struct CritterCell<'a> {
    pub tex: &'a Texture2D,
    pub src: Rect,
    pub size: f32,
    pub foot: f32,
    /// 칸 안의 몸 자리(서기 두 칸, `Art::big_body`). 옛 16칸 시트는 칸 전체.
    pub body: Rect,
}

/// 작은 얼굴의 변(`Art::hand_face`).
pub const FACE_PX: f32 = 14.0;

impl CritterCell<'_> {
    /// 발바닥이 `feet`(화면 점, 가로는 가운데)에 오게 `scale`배로 그린다.
    pub fn draw(&self, feet: Vec2, scale: Vec2, flip_x: bool, tint: Color) {
        let size = vec2(self.size, self.size) * scale;
        draw_texture_ex(
            self.tex,
            (feet.x - size.x / 2.0).round(),
            (feet.y - self.foot * scale.y).round(),
            tint,
            DrawTextureParams {
                source: Some(self.src),
                dest_size: Some(size),
                flip_x,
                ..Default::default()
            },
        );
    }
}

impl Art {
    /// 이 critters 줄을 대신하는 새 그림 시트와 그 안의 줄(0 돌아온, 1 물든).
    /// 그 줄의 큰 시트에 그 잡몹만의 칸(`frame::SPECIAL`)이 있나 — 2장 잡몹(0337). 그림이 없으면 거짓.
    pub fn has_special(&self, row: u32) -> bool {
        self.big_sheet(row_base(row).0)
            .is_some_and(|(_, b, tex, _)| tex.width() >= (frame::SPECIAL + 1) as f32 * b.cell)
    }

    fn big_sheet(&self, base: u32) -> Option<(usize, &BigSheet, &Texture2D, u32)> {
        BIG_SHEETS
            .iter()
            .zip(&self.big)
            .enumerate()
            .find_map(|(i, (b, t))| {
                let r = if base == b.back {
                    0
                } else if Some(base) == b.tainted {
                    1
                } else {
                    return None;
                };
                t.as_ref().map(|t| (i, b, t, r))
            })
    }

    /// critters `row`줄 `frame`칸(`row`에 `CRITTER_ROWS`를 더하면 흰 실루엣). 새 그림으로 옮긴 줄(모모·도토, 0206 C3)은
    /// 그 시트로 — 칸 번호의 뜻은 같다(0·1 서기, 2·3 걷기·깡충, 4 웅크림·겨누기, 5 공격, 6 맞음; 큰 시트는 7 쓰러짐도).
    pub fn critter(&self, frame: u32, row: u32) -> Option<CritterCell<'_>> {
        let (base, sil) = row_base(row);
        if let Some((i, b, tex, r)) = self.big_sheet(base) {
            let body = self
                .big_body
                .get(i)
                .map_or(Rect::new(0.0, 0.0, b.cell, b.cell), |bb| bb[r as usize]);
            let r = r + if sil { 2 } else { 0 };
            return Some(CritterCell {
                tex,
                src: inset(Rect::new(
                    frame as f32 * b.cell,
                    r as f32 * b.cell,
                    b.cell,
                    b.cell,
                )),
                size: b.cell,
                foot: b.foot,
                body,
            });
        }
        if base >= BIG_ONLY {
            return None;
        }
        self.critters.as_ref().map(|tex| CritterCell {
            tex,
            src: cell(frame.min(6), row),
            size: CELL,
            foot: CRITTER_FOOT,
            body: Rect::new(0.0, 0.0, CELL, CELL),
        })
    }

    /// 이웃의 작은 얼굴(배운 손 0471, 14×14): 돌아온 모습 서기 칸에서 얼굴 자리만 잘라 쓴다 — 새 그림이 아니다.
    pub fn hand_face(&self, who: crate::world::Who) -> Option<(&Texture2D, Rect)> {
        use crate::world::Who;
        let (row, at) = match who {
            Who::Momo => (MOMO_BLOOM_ROW, vec2(11.0, 8.0)),
            Who::Kongi => (KONGI_BACK_ROW, vec2(21.0, 17.0)),
            Who::Susu => (SUSU_ROW, vec2(12.0, 13.0)),
            Who::Doto => (DOTO_ROW + 1, vec2(18.0, 18.0)),
            _ => return None,
        };
        let c = self.critter(0, row).filter(|_| self.critter_is_big(row))?;
        let src = Rect::new(
            c.src.x + at.x,
            c.src.y + at.y,
            FACE_PX - 0.02,
            FACE_PX - 0.02,
        );
        Some((c.tex, src))
    }

    /// 이 줄에 달리기 네 칸이 있나(`BigSheet::run4`, 시트가 그 칸까지 있어야).
    pub fn has_run(&self, row: u32) -> bool {
        match self.big_sheet(row_base(row).0) {
            Some((_, b, tex, _)) => b.run4 > 0 && (tex.width() / b.cell) as u32 >= b.run4 + 4,
            None => false,
        }
    }

    /// 달리는 칸(`has_run`일 때): 한 걸음에 두 칸.
    pub fn run(&self, row: u32, steps: f32) -> u32 {
        match self.big_sheet(row_base(row).0) {
            Some((_, b, _, _)) => b.run4 + (steps * 2.0) as u32 % 4,
            None => self.walk(row, steps),
        }
    }

    /// 걷는 칸: `steps`는 걸음 수(옛 두 칸 시절 `time × 빠르기`, 한 칸 = 한 걸음). 걷기 네 칸이 있으면(`BigSheet::walk4`, 0229)
    /// 한 걸음에 두 칸(디딤·지나감)을 돌아 걸음 박자는 그대로, 없으면 칸 2·3.
    pub fn walk(&self, row: u32, steps: f32) -> u32 {
        match self.big_sheet(row_base(row).0) {
            Some((_, b, tex, _)) => walk_frame(b, tex, steps),
            None => frame::WALK + steps as u32 % 2,
        }
    }

    /// 보리·대장(chief.png)의 걷는 칸(`walk`와 같은 뜻).
    pub fn chief_walk(&self, steps: f32) -> u32 {
        match &self.chief {
            Some(t) => walk_frame(&CHIEF, t, steps),
            None => frame::WALK + steps as u32 % 2,
        }
    }

    /// chief.png 한 칸: `tainted`면 물든 대장 줄(아니면 돌아온 보리), `sil`이면 흰 실루엣 줄.
    pub fn chief(&self, frame: u32, tainted: bool, sil: bool) -> Option<CritterCell<'_>> {
        let tex = self.chief.as_ref()?;
        let b = &CHIEF;
        let row = if tainted { 1 } else { b.back } + if sil { 2 } else { 0 };
        Some(CritterCell {
            tex,
            src: inset(Rect::new(
                frame as f32 * b.cell,
                row as f32 * b.cell,
                b.cell,
                b.cell,
            )),
            size: b.cell,
            foot: b.foot,
            body: if tainted {
                self.chief_body
            } else {
                Rect::new(0.0, 0.0, b.cell, b.cell)
            },
        })
    }

    /// 이 줄이 새 그림 시트에 있나(쓰러짐 칸 7이 있다).
    pub fn critter_is_big(&self, row: u32) -> bool {
        self.big_sheet(row_base(row).0).is_some()
    }
}

/// 걷기 네 칸이 있으면(`walk4`, 시트가 그 칸까지 있어야) 한 걸음에 두 칸, 없으면 걷기 두 칸.
fn walk_frame(b: &BigSheet, tex: &Texture2D, steps: f32) -> u32 {
    if b.walk4 > 0 && (tex.width() / b.cell) as u32 >= b.walk4 + 4 {
        b.walk4 + (steps * 2.0) as u32 % 4
    } else {
        frame::WALK + steps as u32 % 2
    }
}

pub fn cell(col: u32, row: u32) -> Rect {
    inset(Rect::new(col as f32 * CELL, row as f32 * CELL, CELL, CELL))
}

/// 시트에서 칸을 잘라 쓸 때 가장자리를 아주 조금(0.01px) 안으로(예방). 카메라·배율의 소수점 오차로
/// 칸 경계를 표본하면 이웃 칸의 한 줄이 묻어 나올 수 있다. Nearest라 그려지는 픽셀은 같다.
/// (바위 위 "얼룩"의 실제 원인은 이게 아니라 tiles.py의 벽 앞면이 칸 밖으로 한 줄 넘친 것이었다.)
pub fn inset(r: Rect) -> Rect {
    const E: f32 = 0.01;
    Rect::new(r.x + E, r.y + E, r.w - 2.0 * E, r.h - 2.0 * E)
}
/// 대화 표정. 초상화 시트(assets/art/portraits.png, tools/art/portraits.py)의 칸을 고른다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Normal,
    /// 아직 쓰는 대사가 없다(첫 사용처: 보상·재회 컷씬). 그림은 있다.
    #[allow(dead_code)]
    Happy,
    Worried,
    Determined,
}

/// 배우의 초상화: 시트의 첫 칸과 표정 칸 수(보통·기쁨·걱정·결의 순서, 없는 표정은 보통).
#[derive(Clone, Copy, Debug)]
pub struct Portrait {
    pub first: u32,
    pub faces: u32,
}

impl Portrait {
    /// 이웃의 초상화(0307 R44): 마을 창의 수첩처럼 이웃을 `Who`로 아는 화면이 쓴다(대화창은 화자 `Speaker`의 배우가 정한다).
    pub fn of(who: crate::world::Who) -> Portrait {
        use crate::world::Who;
        match who {
            Who::Popo => Portrait::POPO,
            Who::Bori => Portrait::BORI,
            Who::Halmae => Portrait::HALMAE,
            Who::Momo => Portrait::MOMO,
            Who::Doto => Portrait::DOTO,
            Who::Susu => Portrait::SUSU,
            Who::Kongi => Portrait::KONGI,
            Who::Clover => Portrait::CLOVER,
            Who::Nail => Portrait::NAIL,
        }
    }

    /// Naïl: 칸 0~3(보통·기쁨·걱정·결의). 칸 18~29는 옛 털빛 셋(0048 → 0272에서 뺐다) — 칸 번호가 밀리지 않게 시트에 남긴다.
    pub const NAIL: Portrait = Portrait { first: 0, faces: 4 };
    /// 물든 모모(굴토끼, 히로인): 칸 7 차가움(보통), 칸 8 괴로움(걱정). 이름은 나중에 밝혀진다 — 그때까지 "???"
    /// (docs/decisions/0027, 0029). 칸 4(그림자 + 빛나는 눈)는 시트에 남겨 두었다(정체를 숨길 장면용).
    pub const MOMO_TAINTED: Portrait = Portrait { first: 7, faces: 2 };
    /// 라쿤 포포: 칸 5~6(보통·기쁨).
    pub const POPO: Portrait = Portrait { first: 5, faces: 2 };
    /// 물든 들쥐 대장: 칸 9 하나(노려봄).
    pub const CHIEF: Portrait = Portrait { first: 9, faces: 1 };
    /// 돌아온 보리: 칸 10~11(보통·기쁨).
    pub const BORI: Portrait = Portrait {
        first: 10,
        faces: 2,
    };
    /// 돌아온 모모: 칸 12~14(보통·기쁨·걱정, docs/decisions/0049).
    pub const MOMO: Portrait = Portrait {
        first: 12,
        faces: 3,
    };
    /// 누룩 할매: 칸 15~16(보통·기쁨).
    pub const HALMAE: Portrait = Portrait {
        first: 15,
        faces: 2,
    };
    /// 엄마 두더지: 칸 17 하나.
    pub const MOM: Portrait = Portrait {
        first: 17,
        faces: 1,
    };
    /// 물든 도토: 칸 30 하나(노려봄). 돌아온 도토: 칸 31~32(보통·기쁨, docs/decisions/0052).
    pub const DOTO_TAINTED: Portrait = Portrait {
        first: 30,
        faces: 1,
    };
    pub const DOTO: Portrait = Portrait {
        first: 31,
        faces: 2,
    };
    /// 땅강아지 수수: 칸 33~34(보통·기쁨, docs/decisions/0053).
    pub const SUSU: Portrait = Portrait {
        first: 33,
        faces: 2,
    };
    /// 물든 콩이: 칸 35 하나. 돌아온 콩이: 칸 36~37(보통·기쁨, docs/decisions/0054).
    pub const KONGI_TAINTED: Portrait = Portrait {
        first: 35,
        faces: 1,
    };
    pub const KONGI: Portrait = Portrait {
        first: 36,
        faces: 2,
    };
    /// 물든 토끼풀: 칸 38 하나. 돌아온 토끼풀: 칸 39~40(보통·기쁨, docs/decisions/0165).
    pub const CLOVER_TAINTED: Portrait = Portrait {
        first: 38,
        faces: 1,
    };
    pub const CLOVER: Portrait = Portrait {
        first: 39,
        faces: 2,
    };
    /// 물든 무무(0275): 칸 41 하나(차가움 — 피부 밑 붉은 빛). 풀린 무무: 칸 42 하나(보통).
    pub const MUMU_TAINTED: Portrait = Portrait {
        first: 41,
        faces: 1,
    };
    pub const MUMU: Portrait = Portrait {
        first: 42,
        faces: 1,
    };
    /// 라미(0338): 칸 43~46(보통·기쁨·걱정·뿌듯함 — 뿌듯함은 결의 자리).
    pub const RAMI: Portrait = Portrait {
        first: 43,
        faces: 4,
    };
    /// 작은 들쥐(H-4): 칸 47~50(궁금함·기쁨·걱정·놀람 — 놀람은 결의 자리).
    pub const PUP: Portrait = Portrait {
        first: 47,
        faces: 4,
    };
    /// 미루(M5): 칸 51~54(조금 불안한 보통·기쁨·걱정·뿌듯함 — 뿌듯함은 결의 자리).
    pub const MIRU: Portrait = Portrait {
        first: 51,
        faces: 4,
    };
    /// 다루(M5): 칸 55~58(고집·뿌듯한 웃음·걱정·다정함 — 고집이 보통 자리, 다정함은 결의 자리).
    #[allow(dead_code)]
    pub const DARU: Portrait = Portrait {
        first: 55,
        faces: 4,
    };
    /// 하미(M6): 칸 59~62(점잖은 보통·흐뭇함·한숨·놀람 — 한숨은 걱정 자리, 놀람은 결의 자리).
    pub const HAMI: Portrait = Portrait {
        first: 59,
        faces: 4,
    };
    /// 마리(63~65 — 뻔뻔·뻔뻔·뿔남)·모리(66~68 — 값 부르기·값 부르기·삐침): 표정이 둘이라 보통·기쁨이 같은 얼굴, 걱정 자리가 둘째.
    pub const MARI: Portrait = Portrait {
        first: 63,
        faces: 3,
    };
    pub const MORI: Portrait = Portrait {
        first: 66,
        faces: 3,
    };
    /// 토리(M7, 0485): 칸 69~72(바로잡는 보통·뿌듯함·지침·고집 — 지침은 걱정 자리, 고집은 결의 자리).
    pub const TORI: Portrait = Portrait {
        first: 69,
        faces: 4,
    };
    /// 조청 할배(M8, 0485): 칸 73~76(엄함·풀림·지침·놀람 — 풀림은 기쁨 자리, 놀람은 결의 자리).
    pub const WARDEN: Portrait = Portrait {
        first: 73,
        faces: 4,
    };

    pub fn frame(self, face: Face) -> u32 {
        // 모모는 칸이 둘(차가움·괴로움)뿐이라 걱정 = 둘째 칸.
        if self.first == Portrait::MOMO_TAINTED.first {
            return self.first + u32::from(face == Face::Worried);
        }
        let i = match face {
            Face::Normal => 0,
            Face::Happy => 1,
            Face::Worried => 2,
            Face::Determined => 3,
        };
        self.first + if i < self.faces { i } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 큰 시트 둘째 묶음(M7): 번쩍임(`+ CRITTER_ROWS`)이 첫 묶음 줄과 겹치지 않는다.
    #[test]
    fn big_sheet_bands_keep_their_silhouette_rows_apart() {
        assert_eq!(row_base(MORI_ROW), (MORI_ROW, false));
        assert_eq!(row_base(MORI_ROW + CRITTER_ROWS), (MORI_ROW, true));
        assert_eq!(row_base(MANTIS_ROW + CRITTER_ROWS), (MANTIS_ROW, true));
        for r in UPPER_ROWS {
            assert_eq!(row_base(r), (r, false));
            assert_eq!(row_base(r + CRITTER_ROWS), (r, true));
        }
        let mut backs: Vec<u32> = BIG_SHEETS.iter().map(|b| b.back).collect();
        backs.sort();
        backs.dedup();
        assert_eq!(backs.len(), BIG_SHEETS.len());
        for b in BIG_SHEETS {
            let (base, sil) = row_base(b.back);
            assert!(base == b.back && !sil, "{}", b.file);
        }
    }

    /// 줍는 것 시트(`loot.png`)가 표와 맞다: 다섯 칸, 그림은 칸 아래(외곽선이 맨 아랫줄)·가운데에 앉아 있고 키가 `LOOT_H` 그대로다.
    /// 가운데 맞춰 그리기(`draw_loot_art`)가 이 키에 기댄다 — 그림을 다시 만들어 키가 바뀌면 여기서 걸린다.
    #[test]
    fn loot_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/loot.png"), None).unwrap();
        let cell = LOOT_CELL as u32;
        assert_eq!(
            (img.width() as u32, img.height() as u32),
            (cell * LOOT_H.len() as u32, cell)
        );
        for (f, h) in LOOT_H.iter().enumerate() {
            let solid = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell)
                .filter(|&y| (0..cell).any(|x| solid(x, y)))
                .collect();
            let cols: Vec<u32> = (0..cell)
                .filter(|&x| (0..cell).any(|y| solid(x, y)))
                .collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(
                (rows.len() as f32, rows[0]),
                (*h, cell - *h as u32),
                "칸 {f}의 키"
            );
            let (l, r) = (cols[0], cell - 1 - *cols.last().unwrap());
            assert!(l.abs_diff(r) <= 2, "칸 {f}: 가운데({l}·{r})");
        }
    }

    /// 나룻배 시트(`boat.png`, 0496): 네 칸 다 칸 바닥에 앉고, 배는 몸(`BOAT_HALF`)보다 조금 길고(뱃머리·고물 끝만 몸 밖),
    /// 앞 뱃전 칸은 배 칸의 아래쪽 조각이다(같은 점). 앉은 둘은 서 있는 그림보다 크지 않다.
    #[test]
    fn boat_cells_fit() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/boat.png"), None).unwrap();
        let (cw, ch) = (BOAT_CELL.0 as u32, BOAT_CELL.1 as u32);
        assert_eq!((img.width() as u32, img.height() as u32), (cw * 4, ch));
        let on = |f: u32, x: u32, y: u32| img.get_pixel(f * cw + x, y).a > 0.5;
        let size = |f: u32| {
            let rows: Vec<u32> = (0..ch).filter(|&y| (0..cw).any(|x| on(f, x, y))).collect();
            let cols: Vec<u32> = (0..cw).filter(|&x| (0..ch).any(|y| on(f, x, y))).collect();
            assert_eq!(*rows.last().unwrap(), ch - 1, "칸 {f}: 맨 아랫줄에 앉는다");
            let (l, r) = (cols[0], cw - 1 - *cols.last().unwrap());
            assert!(l.abs_diff(r) <= 2, "칸 {f}: 가운데({l}·{r})");
            (cols.len() as f32, rows.len() as f32)
        };
        let (bw, bh) = size(BOAT_HULL);
        let half = crate::tuning::BOAT_HALF.0;
        assert!(
            bw / 2.0 > half && bw / 2.0 - half <= 8.0,
            "배 그림 너비 {bw} · 몸 반 너비 {half}"
        );
        assert!(bh <= 28.0, "배 그림 키 {bh}");
        size(BOAT_FRONT);
        for x in 0..cw {
            for y in 0..ch {
                if on(BOAT_FRONT, x, y) {
                    assert_eq!(
                        img.get_pixel(BOAT_FRONT * cw + x, y),
                        img.get_pixel(BOAT_HULL * cw + x, y),
                        "앞 뱃전 ({x}, {y})"
                    );
                }
            }
        }
        for f in [BOAT_NAIL_SIT, BOAT_POPO_SIT] {
            let (w, h) = size(f);
            assert!(
                (16.0..=22.0).contains(&w) && (20.0..=25.0).contains(&h),
                "칸 {f}: {w}×{h}"
            );
        }
    }

    /// 나룻배에 탄 이들(0494 → 0496): 자리마다 몸 그림의 발밑 줄이 앞 뱃전(`BOAT_FRONT`)에 가려지고(뱃전 윗선에서 한두 줄
    /// 아래 — 엉덩이가 배 안에 든다), 그 바로 위는 뱃전 위로 드러난다(파묻히지 않는다). 둘이 탄 자리·셋이 탄 자리 다.
    /// 배 그림을 다시 받거나 자리를 고치면 이 시험이 먼저 본다.
    #[test]
    fn boat_riders_sit_inside_the_hull() {
        use crate::tuning as t;
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/boat.png"), None).unwrap();
        let (cw, ch) = (BOAT_CELL.0 as i32, BOAT_CELL.1 as i32);
        let cell = |f: u32, x: i32, y: i32| {
            (0..cw).contains(&x)
                && (0..ch).contains(&y)
                && img.get_pixel((f as i32 * cw + x) as u32, y as u32).a > 0.5
        };
        // 배 그림의 발밑(`at + (0, 7)`)이 칸 맨 아랫줄이니, 자리 (x, y)의 몸 발밑 줄은 칸의 (cw/2 + x, ch - 1 - 7 + y + BOAT_SIT_FOOT).
        let foot = |(x, y): (f32, f32)| {
            (
                cw / 2 + x as i32,
                ch - 1 - 7 + (y + t::BOAT_SIT_FOOT) as i32,
            )
        };
        let check = |name: &str, seat: (f32, f32)| {
            let (col, row) = foot(seat);
            for bob in -1..=1 {
                let r = row - bob;
                for c in col - 3..=col + 3 {
                    assert!(cell(BOAT_HULL, c, r), "{name} {seat:?}: 발밑이 뱃몸 밖");
                }
                assert!(
                    cell(BOAT_FRONT, col, r),
                    "{name} {seat:?}: 발밑 줄을 앞 뱃전이 가린다"
                );
                assert!(
                    !cell(BOAT_FRONT, col, r - 4),
                    "{name} {seat:?}: 뱃전에 파묻혔다"
                );
            }
        };
        for (k, seat) in t::BOAT_SEATS.iter().enumerate() {
            check(&format!("셋 자리 {k}"), *seat);
        }
        for (k, seat) in t::BOAT_SEATS_PAIR.iter().enumerate() {
            check(&format!("둘 자리 {k}"), *seat);
        }
        // 가장자리 자리의 몸(반 너비 9)도 배 그림의 좌우 끝 안.
        let cols: Vec<i32> = (0..cw)
            .filter(|&x| (0..ch).any(|y| cell(BOAT_HULL, x, y)))
            .collect();
        for seat in t::BOAT_SEATS.iter().chain(&t::BOAT_SEATS_PAIR) {
            let (col, _) = foot(*seat);
            assert!(
                col - 9 >= cols[0] - 3 && col + 9 <= *cols.last().unwrap(),
                "{seat:?}: 몸이 배 밖"
            );
        }
    }

    /// 무기 시트(`gear.png`)가 표와 맞다: 칸 수 = 무기 수(`WEAPONS`), `GEAR_H`가 0인 칸은 비어 있고 나머지는 칸 아래·가운데에
    /// 앉아 키가 표 그대로다. 무기를 더하거나 그림을 다시 만들어 어긋나면 여기서 걸린다.
    #[test]
    fn gear_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/gear.png"), None).unwrap();
        assert_eq!(GEAR_H.len(), crate::equipment::WEAPONS.len());
        item_cells_match(&img, &GEAR_H);
    }

    /// 장신구 시트(`charms.png`)도 같은 약속: 칸 수 = 장신구 수(`CHARMS`), 키는 `CHARM_H` 그대로.
    #[test]
    fn charm_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/charms.png"), None).unwrap();
        assert_eq!(CHARM_H.len(), crate::equipment::CHARMS.len());
        item_cells_match(&img, &CHARM_H);
    }

    /// 부탁 물건 시트(`quests.png`): 칸 수 = 부탁 수(`quests::ALL`), 키는 `QUEST_H` 그대로.
    #[test]
    fn quest_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/quests.png"), None).unwrap();
        assert_eq!(QUEST_H.len(), crate::quests::ALL.len());
        item_cells_match(&img, &QUEST_H);
    }

    /// 고유 재주 시트(`sig.png`): 네 칸, 키는 `SIG_H` 그대로.
    #[test]
    fn sig_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/sig.png"), None).unwrap();
        item_cells_match(&img, &SIG_H);
    }

    /// 굴의 것 시트(`den.png`): 다섯 칸, 앞 넷은 칸 바닥에 앉아 키가 `DEN_H` 그대로, 드릴은 칸 한가운데(위아래 여백 차 1 이하).
    #[test]
    fn den_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/den.png"), None).unwrap();
        let cell = DEN_CELL as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * 5, cell));
        let rows = |f: u32| -> Vec<u32> {
            (0..cell)
                .filter(|&y| (0..cell).any(|x| img.get_pixel(f * cell + x, y).a > 0.5))
                .collect()
        };
        for (f, h) in DEN_H.iter().enumerate() {
            let r = rows(f as u32);
            assert_eq!(*r.last().unwrap(), cell - 1, "칸 {f}: 맨 아랫줄에 앉는다");
            assert_eq!(r.len() as f32, *h, "칸 {f}의 키");
        }
        let r = rows(DEN_DRILL);
        let (top, bottom) = (r[0], cell - 1 - *r.last().unwrap());
        assert!(top.abs_diff(bottom) <= 1, "드릴은 한가운데({top}·{bottom})");
    }

    /// 야영 자리의 것 시트(`camp.png`): 여섯 칸, 모두 칸 맨 아랫줄에 앉고 너비·키가 `CAMP_SIZE` 그대로.
    #[test]
    fn camp_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/camp.png"), None).unwrap();
        let cell = CAMP_CELL as u32;
        let n = CAMP_SIZE.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        for (f, (w, h)) in CAMP_SIZE.iter().enumerate() {
            let on = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(rows.len() as f32, *h, "칸 {f}의 키");
            assert_eq!(cols.len() as f32, *w, "칸 {f}의 너비");
        }
    }

    /// 햇볕 언덕의 것 시트(`hill.png`): 열다섯 칸, 모두 칸 맨 아랫줄에 앉고 너비·키가 `HILL_SIZE` 그대로.
    #[test]
    fn hill_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/hill.png"), None).unwrap();
        let cell = HILL_CELL as u32;
        let n = HILL_SIZE.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        for (f, (w, h)) in HILL_SIZE.iter().enumerate() {
            let on = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(rows.len() as f32, *h, "칸 {f}의 키");
            assert_eq!(cols.len() as f32, *w, "칸 {f}의 너비");
        }
    }

    /// 바람 너머의 것 시트(`beyond.png`): 여행자 아홉 칸(셋 × 몸짓 셋) + 큰 것·작은 것 여덟 칸(0486), 모두 칸 맨 아랫줄에 앉고 너비·키가 `BEYOND_SIZE` 그대로.
    #[test]
    fn beyond_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/beyond.png"), None).unwrap();
        let cell = BEYOND_CELL as u32;
        let n = BEYOND_SIZE.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        assert_eq!(
            traveler_cell(crate::errands::PACK_COUNT - 1, BEYOND_SIT) + 1,
            BEYOND_POST
        );
        assert_eq!(BEYOND_PACK + crate::errands::PACK_COUNT as u32, n);
        for (f, (w, h)) in BEYOND_SIZE.iter().enumerate() {
            let on = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(rows.len() as f32, *h, "칸 {f}의 키");
            assert_eq!(cols.len() as f32, *w, "칸 {f}의 너비");
        }
    }

    /// 물가 숲의 것 시트(`water.png`): 열일곱 칸, 모두 칸 맨 아랫줄에 앉고 너비·키가 `WATER_SIZE` 그대로.
    #[test]
    fn water_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/water.png"), None).unwrap();
        let cell = WATER_CELL as u32;
        let n = WATER_SIZE.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        for (f, (w, h)) in WATER_SIZE.iter().enumerate() {
            let on = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(rows.len() as f32, *h, "칸 {f}의 키");
            assert_eq!(cols.len() as f32, *w, "칸 {f}의 너비");
        }
    }

    /// 수관 마을의 것 시트(`canopy.png`): 앉는 칸(0~6·방울·잡동사니 넷)은 맨 아랫줄에 앉고 너비·키가 표 그대로, 다리 조각 여섯은
    /// 칸 왼쪽 위의 `CANOPY_PIECE` 네모 안에만 있고 그 네모의 위·왼 끝에 닿는다(잘라 이어 붙일 자리). 줄사다리 조각 넷은
    /// `CANOPY_LADDER_SIZE` 네모의 첫 줄부터 끝 줄까지 차 있다(위아래로 쌓을 자리).
    #[test]
    fn canopy_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/canopy.png"), None).unwrap();
        let cell = CANOPY_CELL as u32;
        let pieces = (CANOPY_SIZE.len() + CANOPY_PIECE.len()) as u32;
        assert_eq!(CANOPY_BELL, pieces);
        assert_eq!(CANOPY_JUNK, CANOPY_BELL + 1);
        assert_eq!(
            CANOPY_LADDER_CAP,
            CANOPY_JUNK + CANOPY_JUNK_SIZE.len() as u32
        );
        assert_eq!(CANOPY_LADDER_ROLL, CANOPY_LADDER_CAP + 3);
        let n = CANOPY_LADDER_CAP + CANOPY_LADDER_SIZE.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        for f in 0..n {
            let on = |x: u32, y: u32| img.get_pixel(f * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            let seated = CANOPY_SIZE
                .get(f as usize)
                .or((f == CANOPY_BELL).then_some(&CANOPY_BELL_SIZE))
                .or(f
                    .checked_sub(CANOPY_JUNK)
                    .and_then(|i| CANOPY_JUNK_SIZE.get(i as usize)));
            if let Some((w, h)) = seated {
                assert_eq!(
                    *rows.last().unwrap(),
                    cell - 1,
                    "칸 {f}: 맨 아랫줄에 앉는다"
                );
                assert_eq!(rows.len() as f32, *h, "칸 {f}의 키");
                assert_eq!(cols.len() as f32, *w, "칸 {f}의 너비");
            } else if f >= CANOPY_LADDER_CAP {
                let (w, h) = CANOPY_LADDER_SIZE[(f - CANOPY_LADDER_CAP) as usize];
                assert_eq!(rows[0], 0, "칸 {f}: 첫 줄부터");
                assert_eq!(rows.len() as f32, h, "칸 {f}: 끝 줄까지 빈 줄 없이");
                assert!((*cols.last().unwrap() as f32) < w, "칸 {f}의 너비");
            } else {
                let (w, h) = CANOPY_PIECE[f as usize - CANOPY_SIZE.len()];
                assert!((*rows.last().unwrap() as f32) < h, "칸 {f}의 키");
                assert!((*cols.last().unwrap() as f32) < w, "칸 {f}의 너비");
            }
        }
    }

    /// 잊힌 정원의 것 시트(`garden.png`·`garden_vine.png`, M7): 칸마다 맨 아랫줄에 앉고 너비·키가 표 그대로.
    #[test]
    fn garden_cells_match_the_sheet() {
        for (bytes, cell, sizes) in [
            (
                &include_bytes!("../assets/art/garden.png")[..],
                GARDEN_CELL as u32,
                &GARDEN_SIZE[..],
            ),
            (
                &include_bytes!("../assets/art/garden_vine.png")[..],
                GARDEN_VINE_CELL as u32,
                &GARDEN_VINE_SIZE[..],
            ),
            (
                &include_bytes!("../assets/art/garden_small.png")[..],
                GARDEN_SMALL_CELL as u32,
                &GARDEN_SMALL_SIZE[..],
            ),
            (
                &include_bytes!("../assets/art/ending_small.png")[..],
                ENDING_SMALL_CELL as u32,
                &ENDING_SMALL_SIZE[..],
            ),
            (
                &include_bytes!("../assets/art/garden_oak.png")[..],
                GARDEN_OAK_CELL as u32,
                &GARDEN_OAK_SIZE[..],
            ),
        ] {
            let img = Image::from_file_with_format(bytes, None).unwrap();
            let n = sizes.len() as u32;
            assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
            for f in 0..n {
                let on = |x: u32, y: u32| img.get_pixel(f * cell + x, y).a > 0.5;
                let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
                let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
                let (w, h) = sizes[f as usize];
                assert_eq!(
                    *rows.last().unwrap(),
                    cell - 1,
                    "칸 {f}: 맨 아랫줄에 앉는다"
                );
                assert_eq!(rows.len() as f32, h, "칸 {f}의 키");
                assert_eq!(cols.len() as f32, w, "칸 {f}의 너비");
            }
        }
    }

    /// 물가 숲에 남은 것 시트(`water2.png`, 0382): 열 칸, 모두 칸 맨 아랫줄에 앉고 자리·너비·키가 `WATER2_BOX` 그대로
    /// (그리는 쪽 `water2_rect`가 이 자리를 잘라 쓴다).
    #[test]
    fn water2_cells_match_the_sheet() {
        let img =
            Image::from_file_with_format(include_bytes!("../assets/art/water2.png"), None).unwrap();
        let cell = WATER2_CELL as u32;
        let n = WATER2_BOX.len() as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * n, cell));
        for f in 0..WATER2_BOX.len() {
            let on = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell).filter(|&y| (0..cell).any(|x| on(x, y))).collect();
            let cols: Vec<u32> = (0..cell).filter(|&x| (0..cell).any(|y| on(x, y))).collect();
            let r = water2_rect(f as u32);
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(rows[0] as f32, r.y, "칸 {f}의 키");
            assert_eq!(rows.len() as f32, r.h, "칸 {f}의 키");
            assert_eq!(
                cols[0] as f32,
                r.x - f as f32 * WATER2_CELL,
                "칸 {f}의 왼쪽"
            );
            assert_eq!(cols.len() as f32, r.w, "칸 {f}의 너비");
        }
    }

    /// 뿌리 문 시트(`root_door.png`): 세 칸, 모두 칸 맨 아랫줄에 앉는다(벽의 아랫줄에 맞춰 그린다).
    #[test]
    fn root_door_cells_sit_on_the_floor() {
        let img = Image::from_file_with_format(include_bytes!("../assets/art/root_door.png"), None)
            .unwrap();
        let cell = ROOT_DOOR_CELL as u32;
        assert_eq!((img.width() as u32, img.height() as u32), (cell * 3, cell));
        for f in [ROOT_DOOR_CLOSED, ROOT_DOOR_OPENING, ROOT_DOOR_OPEN] {
            assert!(
                (0..cell).any(|x| img.get_pixel(f * cell + x, cell - 1).a > 0.5),
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
        }
    }

    fn item_cells_match(img: &Image, heights: &[f32]) {
        let cell = GEAR_CELL as u32;
        assert_eq!(
            (img.width() as u32, img.height() as u32),
            (cell * heights.len() as u32, cell)
        );
        for (f, h) in heights.iter().enumerate() {
            let solid = |x: u32, y: u32| img.get_pixel(f as u32 * cell + x, y).a > 0.5;
            let rows: Vec<u32> = (0..cell)
                .filter(|&y| (0..cell).any(|x| solid(x, y)))
                .collect();
            if *h == 0.0 {
                assert!(rows.is_empty(), "칸 {f}: 표는 빈 칸인데 그림이 있다");
                continue;
            }
            let cols: Vec<u32> = (0..cell)
                .filter(|&x| (0..cell).any(|y| solid(x, y)))
                .collect();
            assert_eq!(
                *rows.last().unwrap(),
                cell - 1,
                "칸 {f}: 맨 아랫줄에 앉는다"
            );
            assert_eq!(
                (rows.len() as f32, rows[0]),
                (*h, cell - *h as u32),
                "칸 {f}의 키"
            );
            let (l, r) = (cols[0], cell - 1 - *cols.last().unwrap());
            assert!(l.abs_diff(r) <= 2, "칸 {f}: 가운데({l}·{r})");
        }
    }

    /// PNG 머리의 가로·세로(IHDR).
    fn png_size(file: &str) -> (u32, u32) {
        let b = std::fs::read(format!("assets/{file}")).expect(file);
        let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        (n(16), n(20))
    }

    /// 칸 표(0230 R16)가 실제 시트와 맞는다: 줄 넷(돌아온·물든 + 실루엣 둘), 걷기·달리기 네 칸이 시트 안에.
    #[test]
    fn sheet_table_matches_png_sizes() {
        for b in BIG_SHEETS.iter().chain([&CHIEF]) {
            let (w, h) = png_size(b.file);
            let cell = b.cell as u32;
            assert_eq!(w % cell, 0, "{} 가로", b.file);
            assert_eq!(h / cell, 4, "{} 줄 수", b.file);
            let cols = w / cell;
            assert!(cols > frame::HURT, "{} 맞음 칸", b.file);
            for first in [b.walk4, b.run4].into_iter().filter(|&f| f > 0) {
                assert!(cols >= first + 4, "{}: 칸 {first}부터 넷", b.file);
            }
            assert!(b.foot < b.cell, "{} 발바닥", b.file);
        }
    }
}
