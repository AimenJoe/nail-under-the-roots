//! 음악(docs/decisions/0081): 장소마다 곡 하나, 바뀌면 교차, 대사·메뉴에서는 낮춘다.
//!
//! - 곡 파일은 `assets/music/<이름>.ogg`(데스크톱·Android) / `.mp3`(웹). 웹은 브라우저가 풀고 Safari의 Ogg Vorbis
//!   지원이 버전마다 다르다. 네이티브(quad-snd·audrey)는 mp3를 못 푼다(wav·ogg만) → 둘로 나눠 싣는다.
//! - 네이티브는 곡을 통째로 44.1kHz f32 스테레오로 풀어 둔다(1분 ≈ 21MB). 고리는 짧게, 원본은 44.1kHz로
//!   (다른 샘플레이트는 가장 가까운 점 리샘플이라 거칠어진다).
//! - 곡 파일 이름은 `Track::file` 한 곳(빠뜨리면 컴파일이 안 된다). 시험이 모든 곡의 두 파일을 본다.
//! - 곡은 들어야 할 때 읽고(코루틴), 다 내려가면 놓는다. 네이티브는 읽는 그 프레임에 통째로 풀어 멈칫한다
//!   (이 PC에서 1분 50초 곡이 약 0.2초) → 장소가 바뀌는 검은 화면에서 읽히게 된다. 보스 곡은 미리(`KEEP`).
//! - 소리 크기는 설정의 "음악"(효과음과 따로).

use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::experimental::coroutines::{start_coroutine, Coroutine};

/// 어디의 곡인가. 같은 곡이 여러 장소에 걸릴 수 있다. 장소마다 옛 곡과 사장이 고른 새 곡(0234)을
/// 둘 다 쓴다 — 어떤 때 어느 곡인지는 `choose` 한 곳.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    /// 옛 곡(0154): 서곡 · 마을 · 필드 칩튠 · 눈 오는 쉼터 · 굴 칩튠 · 신비의 사당 · 싸움 2.
    Title,
    Village,
    Field,
    Camp,
    Roots,
    Deep,
    Boss,
    /// 새 곡(0234).
    TitleLight,
    VillageSprings,
    FieldOverworld,
    CampCalm,
    RootsExplorer,
    DeepPool,
    Silk,
    /// 보스 2단계(0233): 깨어나면 이 곡으로 넘어간다.
    BossRise,
    /// 가장 깊은 곳(할매와 매듭).
    Final,
    Ending,
    /// 환경음(음악 밑에 깔리는 고리, `Music::ambience`).
    AmbMeadow,
    AmbCave,
    AmbDeep,
    /// 옆 굴(0275 R40, 사장이 듣기 페이지에서 골랐다): 쉼터 둘·굴 둘(런마다 번갈아) · 주인 1단계 → 깨어나면 2단계 ·
    /// 땅속 물길 환경음.
    SideCamp,
    SideCampAlt,
    SidePath,
    SidePathAlt,
    SideKeeperCalm,
    SideKeeper,
    AmbStream,
    /// 2장 들판(0482): 지역마다 하나, 나루의 밤은 물가 숲의 밤 곡. 길머리·초록 가장자리는 1장 들길 곡 그대로.
    Hill,
    Water,
    WaterNight,
    Canopy,
    Garden,
    Ridge,
}

impl Track {
    /// 파일 이름(`assets/music/<이름>.ogg|mp3`). 파일은 `tools/audio/make_audio.py`가 만든다(출처는 assets/LICENSES.md).
    /// `_` 없이 모두 적는다 — 곡을 더하면 컴파일러가 여기를 묻는다(0235 R19, 예전 `TRACKS` 표는 빠뜨리면 그 장소가 조용히 무음이었다).
    pub fn file(self) -> &'static str {
        match self {
            Track::Title => "title",
            Track::Village => "village",
            Track::Field => "field",
            Track::Camp => "camp",
            Track::Roots => "roots",
            Track::Deep => "deep",
            Track::Boss => "boss",
            Track::TitleLight => "title_light",
            Track::VillageSprings => "village_springs",
            Track::FieldOverworld => "field_overworld",
            Track::CampCalm => "camp_calm",
            Track::RootsExplorer => "roots_explorer",
            Track::DeepPool => "deep_pool",
            Track::Silk => "silk",
            Track::BossRise => "boss_rise",
            Track::Final => "final",
            Track::Ending => "ending",
            Track::AmbMeadow => "amb_meadow",
            Track::AmbCave => "amb_cave",
            Track::AmbDeep => "amb_deep",
            Track::SideCamp => "side_camp",
            Track::SideCampAlt => "side_camp_alt",
            Track::SidePath => "side_path",
            Track::SidePathAlt => "side_path_alt",
            Track::SideKeeperCalm => "side_keeper_calm",
            Track::SideKeeper => "side_keeper",
            Track::AmbStream => "amb_stream",
            Track::Hill => "ch2_hill",
            Track::Water => "ch2_water",
            Track::WaterNight => "ch2_water_night",
            Track::Canopy => "ch2_canopy",
            Track::Garden => "ch2_garden",
            Track::Ridge => "ch2_ridge",
        }
    }

    /// 옆 굴의 곡(이 곡이 들리는 동안은 보스 곡 대신 옆 굴 주인 곡을 미리 쥔다).
    fn is_side(self) -> bool {
        matches!(
            self,
            Track::SideCamp
                | Track::SideCampAlt
                | Track::SidePath
                | Track::SidePathAlt
                | Track::SideKeeperCalm
                | Track::SideKeeper
        )
    }

    /// 타이틀 쪽 곡(이때는 보스 곡을 미리 읽지 않는다).
    fn is_title(self) -> bool {
        matches!(self, Track::Title | Track::TitleLight)
    }
}

/// 곡을 고를 때 보는 것(0235 R21). 앱이 장면·월드·기록에서 한 번 채우고, 고르는 규칙은 `choose` 한 곳(시험이 있다).
#[derive(Clone, Copy, Debug)]
pub struct Listen {
    /// 타이틀 쪽 화면(타이틀·슬롯·앨범·타이틀에서 연 설정 …).
    pub title: bool,
    /// 런마다 번갈아: 지난 런 수가 짝수면 참(새 곡부터).
    pub alt: bool,
    pub place: crate::adventure::Place,
    pub biome: crate::biome::Biome,
    pub stage: u32,
    /// 들판이면 걷는 지도 위의 자리(`atlas::site_of_region`).
    pub site: Option<usize>,
    /// 밤이 반 넘게 내렸다(`World::night` — 나루의 밤, 맺음의 마을 모닥불).
    pub night: bool,
    /// 게임이 아닌 창(대사·일시정지·가게 …)이 떠 있다 → 음악을 낮춘다.
    pub menu: bool,
    /// 컷씬이 음악을 내렸다(`Step::Hush`, 0159).
    pub hushed: bool,
    /// 가장 깊은 곳에서 아직 매듭을 다 끊지 않았다.
    pub deep_fight: bool,
    /// 깨어 있는 보스가 있다(실의 꿈이면 늘).
    pub boss: bool,
    /// 그 보스가 2단계로 깨어났다(0233).
    pub roused: bool,
}

/// 고른 결과: 곡·환경음(`Music::ambience`)·낮출지.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub music: Option<Track>,
    pub ambience: Option<Track>,
    pub ducked: bool,
}

/// 지금 들려야 할 곡·환경음과 낮출지(0081·0234). 타이틀 쪽 화면은 타이틀 곡, 게임은 장소·환경, 보스와 싸우는 동안은
/// 보스 곡(깨어나면 2단계 곡). 대사(컷씬)·일시정지·가게 같은 창이 떠 있으면 음악을 낮춘다.
///
/// 장소마다 옛 곡과 새 곡을 둘 다 쓴다(사장 2026-10-29 "기존 것도 좋으니 둘 다"): 나눌 까닭이 있는 곳은 때로 가르고
/// (필드 길 ↔ 꽃 핀 굴, 쉼터 ↔ 마지막 쉼터, 보스 1단계 ↔ 2단계), 같은 곳은 런마다 번갈아 든다(`alt`, 타이틀·마을·굴).
pub fn choose(l: &Listen) -> Choice {
    use crate::adventure::Place;
    use crate::biome::Biome;
    let pick = |new: Track, old: Track| if l.alt { new } else { old };
    if l.title {
        return Choice {
            music: Some(pick(Track::TitleLight, Track::Title)),
            ambience: None,
            ducked: false,
        };
    }
    // 옆 굴(0275): 쉼터·굴·주인 싸움 모두 제 곡, 밑에는 땅속 물길.
    let side = crate::route::leg(l.stage) == crate::route::Leg::Side;
    let ambience = match l.place {
        Place::Camp | Place::Dungeon if side => Some(Track::AmbStream),
        Place::Village | Place::Field | Place::Wild => Some(Track::AmbMeadow),
        Place::Camp => Some(Track::AmbCave),
        Place::Deep => Some(Track::AmbDeep),
        Place::Dungeon => Some(match l.biome {
            Biome::Meadow => Track::AmbMeadow,
            Biome::Roots | Biome::Silk | Biome::Wood | Biome::Wall => Track::AmbCave,
            Biome::Deep => Track::AmbDeep,
            Biome::Water => Track::AmbStream,
        }),
        Place::Arena => None,
    };
    // 컷씬이 음악을 내렸다(0159): 보스 곡도 아직. 장면이 풀면(Hush(false)) 바로 보스 곡. 환경음은 남는다.
    if l.hushed {
        return Choice {
            music: None,
            ambience,
            ducked: false,
        };
    }
    let music = if l.deep_fight {
        Track::Final
    } else if l.boss && side && l.place == Place::Dungeon {
        // 옆 굴 주인: 1단계 곡 → 깨어나면 2단계 곡(다른 보스와 같은 꼴, 0233).
        if l.roused {
            Track::SideKeeper
        } else {
            Track::SideKeeperCalm
        }
    } else if l.boss {
        if l.roused {
            Track::BossRise
        } else {
            Track::Boss
        }
    } else {
        match l.place {
            Place::Camp if side => pick(Track::SideCamp, Track::SideCampAlt),
            Place::Dungeon if side => pick(Track::SidePath, Track::SidePathAlt),
            // 마을의 밤은 맺음의 모닥불뿐(`cutscene::beyond_home_fire`): 1장의 끝 곡이 다시 든다.
            Place::Village if l.night => Track::Ending,
            Place::Village => pick(Track::VillageSprings, Track::Village),
            Place::Camp if crate::route::leg(l.stage).ends_deep() => Track::Camp,
            Place::Camp => Track::CampCalm,
            // 할매를 놓아준 뒤(엔딩).
            Place::Deep => Track::Ending,
            Place::Field => Track::FieldOverworld,
            Place::Wild => field_track(l.site, l.night),
            Place::Dungeon | Place::Arena => match l.biome {
                Biome::Meadow => Track::Field,
                // 나무 속 굴(0456)·돌담 굴(0461): 제 곡이 생기기 전까지 뿌리 지대 곡.
                Biome::Roots | Biome::Wood | Biome::Wall => {
                    pick(Track::RootsExplorer, Track::Roots)
                }
                Biome::Deep => pick(Track::DeepPool, Track::Deep),
                Biome::Silk => Track::Silk,
                Biome::Water => pick(Track::SidePath, Track::SidePathAlt),
            },
        }
    };
    Choice {
        music: Some(music),
        ambience,
        ducked: l.menu,
    }
}

/// 2장 들판의 곡(0482): 지역마다 하나 — 층이 바뀌어도(수관·물가 숲의 여러 지도) 같은 곡이 이어진다.
/// 길머리·초록 가장자리는 아직 마을 곁이라 1장의 들길 곡, 언덕이 열리면서 처음 곡이 바뀐다.
fn field_track(site: Option<usize>, night: bool) -> Track {
    use crate::atlas;
    match site {
        Some(atlas::HILL) => Track::Hill,
        Some(atlas::WATER) if night => Track::WaterNight,
        Some(atlas::WATER) => Track::Water,
        Some(atlas::CANOPY) => Track::Canopy,
        Some(atlas::GARDEN) => Track::Garden,
        Some(atlas::BEYOND) => Track::Ridge,
        _ => Track::FieldOverworld,
    }
}

/// 모든 곡(시험·패키징이 파일 목록을 만들 때). `file`의 match와 같은 수인지 시험이 본다.
#[cfg(test)]
const ALL: [Track; 33] = [
    Track::Title,
    Track::Village,
    Track::Field,
    Track::Camp,
    Track::Roots,
    Track::Deep,
    Track::Boss,
    Track::TitleLight,
    Track::VillageSprings,
    Track::FieldOverworld,
    Track::CampCalm,
    Track::RootsExplorer,
    Track::DeepPool,
    Track::Silk,
    Track::BossRise,
    Track::Final,
    Track::Ending,
    Track::AmbMeadow,
    Track::AmbCave,
    Track::AmbDeep,
    Track::SideCamp,
    Track::SideCampAlt,
    Track::SidePath,
    Track::SidePathAlt,
    Track::SideKeeperCalm,
    Track::SideKeeper,
    Track::AmbStream,
    Track::Hill,
    Track::Water,
    Track::WaterNight,
    Track::Canopy,
    Track::Garden,
    Track::Ridge,
];

/// 다 내려간 뒤에도 놓지 않는 곡. 보스 곡은 싸움 한가운데서 갑자기 필요하다: 그때 풀면(네이티브는 그 자리에서
/// 통째로 푼다) 화면이 멈춘다 → 보스가 있는 층에 들어설 때(화면이 검을 때) 미리 읽고 그 층에서 쥐고 있는다(0389).
/// 2단계 곡도 싸움 한가운데서 넘어가니 같이 쥔다(0233·0234).
const KEEP: &[Track] = &[Track::Boss, Track::BossRise];
/// 옆 굴에서는 그 주인 곡 둘만 쥔다(보스 곡까지 넷을 다 쥐면 네이티브에서 곡당 수십 MB, 0275).
const SIDE_KEEP: &[Track] = &[Track::SideKeeperCalm, Track::SideKeeper];

/// 교차 시간(초): 새 곡이 올라오고 옛 곡이 내려가는 데 걸리는 시간.
const FADE: f32 = 1.0;
/// 대사·메뉴에서 음악을 이만큼으로(약 −6dB). 귀로 맞춘다(0081 조사).
const DUCK: f32 = 0.5;
/// 음악 전체 크기(효과음 MASTER_VOLUME과 따로 맞춘다).
const MASTER: f32 = 0.6;
/// 환경음 전체 크기(설정의 "효과음"에 곱한다). 음악 밑에 깔릴 만큼 — 귀로 맞춘다.
const AMB_MASTER: f32 = 0.35;

enum Slot {
    Loading(Coroutine<Option<Sound>>),
    Ready(Sound),
    /// 읽거나 풀 수 없었다. 다시 찾지 않는다(콘솔에 한 번만 남는다).
    Failed,
}

pub struct Music {
    /// 읽는 중이거나 읽은 곡. 들을 때 읽고, 다 내려가면 놓는다(네이티브는 1분 ≈ 21MB라 다 쥐고 있지 않는다).
    slots: Vec<(Track, Slot)>,
    /// 지금 곡과 올라온 정도(0..1).
    now: Option<(Track, f32)>,
    /// 내려가는 옛 곡들.
    old: Vec<(Track, f32)>,
    /// 설정의 음악 크기(0..1).
    volume: f32,
    /// 지금 낮춘 정도(1 = 그대로, DUCK = 낮춤). 부드럽게 따라간다.
    duck: f32,
    /// 전체 크기(음악 `MASTER`, 환경음 `AMB_MASTER`).
    master: f32,
    /// 다 내려가도 쥐고 있는 곡(음악은 `KEEP`, 환경음은 없음).
    keep: &'static [Track],
}

impl Music {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            now: None,
            old: Vec::new(),
            volume: 0.7,
            duck: 1.0,
            master: MASTER,
            keep: KEEP,
        }
    }

    /// 환경음 층(0234): 같은 교차·낮추기로 음악 밑에 고리 하나. 크기는 설정의 효과음을 따른다.
    pub fn ambience() -> Self {
        Self {
            master: AMB_MASTER,
            keep: &[],
            ..Self::new()
        }
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 1.0);
    }

    /// 아직 안 읽은 곡이면 읽기 시작한다(웹은 내려받고 브라우저가 푸는 동안 게임이 돈다).
    fn request(&mut self, t: Track) {
        if self.slots.iter().any(|(x, _)| *x == t) {
            return;
        }
        let name = t.file();
        let ext = if cfg!(target_arch = "wasm32") {
            "mp3"
        } else {
            "ogg"
        };
        let path = format!("music/{name}.{ext}");
        let co = start_coroutine(async move {
            match macroquad::file::load_file(&path).await {
                Ok(bytes) => match load_sound_from_bytes(&bytes).await {
                    Ok(s) => Some(s),
                    Err(e) => {
                        eprintln!("음악 {path}: 풀 수 없다({e})");
                        None
                    }
                },
                Err(e) => {
                    eprintln!("음악 {path}: 읽을 수 없다({e})");
                    None
                }
            }
        });
        self.slots.push((t, Slot::Loading(co)));
    }

    fn sound(&self, t: Track) -> Option<&Sound> {
        self.slots.iter().find_map(|(x, s)| match s {
            Slot::Ready(s) if *x == t => Some(s),
            _ => None,
        })
    }

    /// 프레임마다: 들려야 할 곡(`None` = 조용히), 낮출지, 이 층에 보스가 있는지(`boss_here`).
    pub fn update(&mut self, want: Option<Track>, ducked: bool, boss_here: bool, dt: f32) {
        // 쥐고 있을 곡: 음악 층은 옆 굴이면 옆 굴 주인 곡, 아니면 보스 곡(환경음 층은 없음).
        // 보스가 있는 층에서만 쥔다(0389): 보스는 층을 만들 때(검은 화면) 잠든 채 놓이니 그때 읽힌다.
        // 마을·쉼터·필드까지 쥐면 네이티브에서 두 곡 약 78MB가 늘 남아 있었다(3차 QA 폰 메모리).
        let keep: &[Track] = if !boss_here {
            &[]
        } else if !self.keep.is_empty() && want.is_some_and(Track::is_side) {
            SIDE_KEEP
        } else {
            self.keep
        };
        if let Some(t) = want {
            self.request(t);
            if !t.is_title() {
                for k in keep {
                    self.request(*k);
                }
            }
        }
        for (_, slot) in self.slots.iter_mut() {
            if let Slot::Loading(co) = slot {
                if co.is_done() {
                    *slot = match co.retrieve().flatten() {
                        Some(s) => Slot::Ready(s),
                        None => Slot::Failed,
                    };
                }
            }
        }
        // 곡이 없는 장소는 음악을 내린다. 아직 읽는 중이거나 파일이 없는 곡도 "없음"으로 본다
        // (읽는 동안 옛 곡이 내려가고, 다 읽으면 올라온다).
        let want = want.filter(|t| self.sound(*t).is_some());
        if self.now.map(|(t, _)| t) != want {
            if let Some(n) = self.now.take() {
                self.old.retain(|(t, _)| *t != n.0);
                self.old.push(n);
            }
            if let Some(t) = want {
                // 내려가던 같은 곡이면 그 자리에서 다시 올린다(처음부터 다시 틀지 않는다).
                let level = match self.old.iter().position(|(o, _)| *o == t) {
                    Some(i) => self.old.remove(i).1,
                    None => {
                        if let Some(s) = self.sound(t) {
                            play_sound(
                                s,
                                PlaySoundParams {
                                    looped: true,
                                    volume: 0.0,
                                },
                            );
                        }
                        0.0
                    }
                };
                self.now = Some((t, level));
            }
        }
        let step = dt / FADE;
        let target = if ducked { DUCK } else { 1.0 };
        self.duck += (target - self.duck) * (dt * 6.0).min(1.0);
        let gain = self.master * self.volume * self.duck;
        if let Some((t, level)) = self.now.as_mut() {
            *level = (*level + step).min(1.0);
            let (t, level) = (*t, *level);
            if let Some(s) = self.sound(t) {
                set_sound_volume(s, gain * level);
            }
        }
        for (_, level) in self.old.iter_mut() {
            *level -= step;
        }
        for (t, level) in &self.old {
            if let Some(s) = self.sound(*t) {
                if *level <= 0.0 {
                    stop_sound(s);
                } else {
                    set_sound_volume(s, gain * level);
                }
            }
        }
        self.old.retain(|(_, level)| *level > 0.0);
        // 울리지 않는 곡은 놓는다(Sound를 버리면 소리 데이터도 지워진다): 다 내려간 곡, 다 읽었을 때는 이미
        // 다른 곳으로 간 곡. 지금 곡·내려가는 곡·KEEP은 남긴다.
        let now = self.now.map(|(t, _)| t);
        let fading: Vec<Track> = self.old.iter().map(|(t, _)| *t).collect();
        self.slots.retain(|(t, s)| {
            !matches!(s, Slot::Ready(_))
                || Some(*t) == now
                || fading.contains(t)
                || keep.contains(t)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(place: crate::adventure::Place, biome: crate::biome::Biome) -> Listen {
        Listen {
            title: false,
            alt: true,
            place,
            biome,
            stage: 1,
            site: None,
            night: false,
            menu: false,
            hushed: false,
            deep_fight: false,
            boss: false,
            roused: false,
        }
    }

    /// 타이틀·마을·뿌리 굴·심층 굴은 런마다 옛 곡과 새 곡이 번갈아, 타이틀 쪽에는 환경음이 없다(0234).
    #[test]
    fn same_place_alternates_by_run() {
        use crate::adventure::Place;
        use crate::biome::Biome;
        let mut title = game(Place::Village, Biome::Meadow);
        title.title = true;
        assert_eq!(choose(&title).music, Some(Track::TitleLight));
        assert_eq!(choose(&title).ambience, None);
        title.alt = false;
        assert_eq!(choose(&title).music, Some(Track::Title));
        for (place, biome, new, old) in [
            (
                Place::Village,
                Biome::Meadow,
                Track::VillageSprings,
                Track::Village,
            ),
            (
                Place::Dungeon,
                Biome::Roots,
                Track::RootsExplorer,
                Track::Roots,
            ),
            (Place::Dungeon, Biome::Deep, Track::DeepPool, Track::Deep),
        ] {
            let mut l = game(place, biome);
            assert_eq!(choose(&l).music, Some(new));
            l.alt = false;
            assert_eq!(choose(&l).music, Some(old));
        }
    }

    /// 상황으로 가르는 곳: 들길 ↔ 꽃 핀 굴, 첫·둘째 쉼터 ↔ 마지막 쉼터. 번갈아 들지 않는다.
    #[test]
    fn split_places_ignore_alternation() {
        use crate::adventure::Place;
        use crate::biome::Biome;
        for alt in [true, false] {
            let mut l = game(Place::Field, Biome::Meadow);
            l.alt = alt;
            assert_eq!(choose(&l).music, Some(Track::FieldOverworld));
            l.place = Place::Dungeon;
            assert_eq!(choose(&l).music, Some(Track::Field));
            l.place = Place::Camp;
            assert_eq!(choose(&l).music, Some(Track::CampCalm));
            l.stage = crate::tuning::FINAL_STAGE;
            assert_eq!(choose(&l).music, Some(Track::Camp));
        }
    }

    /// 보스: 1단계 곡 → 깨어나면 2단계 곡, 가장 깊은 곳은 제 곡이 이긴다. 컷씬이 내리면 곡은 없고 환경음은 남는다.
    #[test]
    fn boss_phase_and_hush() {
        use crate::adventure::Place;
        use crate::biome::Biome;
        let mut l = game(Place::Dungeon, Biome::Roots);
        l.boss = true;
        assert_eq!(choose(&l).music, Some(Track::Boss));
        l.roused = true;
        assert_eq!(choose(&l).music, Some(Track::BossRise));
        l.hushed = true;
        assert_eq!(
            choose(&l),
            Choice {
                music: None,
                ambience: Some(Track::AmbCave),
                ducked: false
            }
        );
        let mut deep = game(Place::Deep, Biome::Deep);
        deep.deep_fight = true;
        deep.boss = true;
        assert_eq!(choose(&deep).music, Some(Track::Final));
        deep.deep_fight = false;
        deep.boss = false;
        assert_eq!(choose(&deep).music, Some(Track::Ending));
    }

    /// 환경음은 장소·지대를 따르고 실의 꿈(투기장)에는 없다. 창이 떠 있으면 낮춘다.
    #[test]
    fn ambience_and_ducking() {
        use crate::adventure::Place;
        use crate::biome::Biome;
        for (place, biome, amb) in [
            (Place::Village, Biome::Meadow, Some(Track::AmbMeadow)),
            (Place::Field, Biome::Meadow, Some(Track::AmbMeadow)),
            (Place::Camp, Biome::Meadow, Some(Track::AmbCave)),
            (Place::Dungeon, Biome::Meadow, Some(Track::AmbMeadow)),
            (Place::Dungeon, Biome::Silk, Some(Track::AmbCave)),
            (Place::Dungeon, Biome::Deep, Some(Track::AmbDeep)),
            (Place::Deep, Biome::Deep, Some(Track::AmbDeep)),
            (Place::Arena, Biome::Roots, None),
        ] {
            let mut l = game(place, biome);
            assert_eq!(choose(&l).ambience, amb, "{place:?} {biome:?}");
            assert!(!choose(&l).ducked);
            l.menu = true;
            assert!(choose(&l).ducked);
        }
    }

    /// 2장 들판(0482): 지역의 모든 지도가 그 지역 곡, 나루의 밤만 밤 곡, 주인과 싸우면 보스 곡. 마을의 밤은 맺음뿐이라 끝 곡.
    #[test]
    fn each_field_region_has_its_own_song() {
        use crate::adventure::Place;
        use crate::atlas;
        use crate::biome::Biome;
        for region in 0..crate::wild::REGIONS.len() {
            let site = atlas::site_of_region(region);
            let l = Listen {
                site,
                ..game(Place::Wild, Biome::Meadow)
            };
            let want = match site {
                Some(atlas::HILL) => Track::Hill,
                Some(atlas::WATER) => Track::Water,
                Some(atlas::CANOPY) => Track::Canopy,
                Some(atlas::GARDEN) => Track::Garden,
                Some(atlas::BEYOND) => Track::Ridge,
                _ => Track::FieldOverworld,
            };
            assert_eq!(choose(&l).music, Some(want), "지역 {region}");
            let night = choose(&Listen { night: true, ..l }).music;
            let dark = if site == Some(atlas::WATER) {
                Track::WaterNight
            } else {
                want
            };
            assert_eq!(night, Some(dark), "지역 {region}의 밤");
            let fight = choose(&Listen { boss: true, ..l }).music;
            assert_eq!(fight, Some(Track::Boss));
        }
        let mut home = game(Place::Village, Biome::Meadow);
        assert_eq!(choose(&home).music, Some(Track::VillageSprings));
        home.night = true;
        assert_eq!(choose(&home).music, Some(Track::Ending));
    }

    #[test]
    /// 옆 굴(0275 R40): 쉼터·굴·주인 싸움이 제 곡(쉼터·굴은 런마다 번갈아, 주인은 1단계 → 2단계), 밑에는 땅속 물길.
    /// 셋째 길은 그대로(마지막 쉼터 곡·보스 두 단계).
    fn side_path_has_its_own_sounds() {
        use crate::adventure::Place;
        use crate::biome::Biome;
        let side = |place| Listen {
            stage: crate::tuning::SIDE_STAGE,
            ..game(place, Biome::Deep)
        };
        let c = choose(&side(Place::Camp));
        assert_eq!(
            (c.music, c.ambience),
            (Some(Track::SideCamp), Some(Track::AmbStream))
        );
        let c = choose(&side(Place::Dungeon));
        assert_eq!(
            (c.music, c.ambience),
            (Some(Track::SidePath), Some(Track::AmbStream))
        );
        let other_run = Listen {
            alt: false,
            ..side(Place::Dungeon)
        };
        assert_eq!(choose(&other_run).music, Some(Track::SidePathAlt));
        let other_camp = Listen {
            alt: false,
            ..side(Place::Camp)
        };
        assert_eq!(choose(&other_camp).music, Some(Track::SideCampAlt));
        for (roused, want) in [(false, Track::SideKeeperCalm), (true, Track::SideKeeper)] {
            let l = Listen {
                boss: true,
                roused,
                ..side(Place::Dungeon)
            };
            assert_eq!(choose(&l).music, Some(want));
        }
        let last = Listen {
            stage: crate::tuning::FINAL_STAGE,
            ..game(Place::Camp, Biome::Deep)
        };
        assert_eq!(choose(&last).music, Some(Track::Camp));
        let rise = Listen {
            stage: crate::tuning::FINAL_STAGE,
            boss: true,
            roused: true,
            ..game(Place::Dungeon, Biome::Deep)
        };
        assert_eq!(choose(&rise).music, Some(Track::BossRise));
    }

    /// 표의 곡마다 두 파일(웹 mp3·네이티브 ogg)이 있다 — 없으면 웹 콘솔에 404, 네이티브는 조용히 빈다.
    #[test]
    fn every_track_has_both_files() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/music");
        for t in ALL {
            let name = t.file();
            for ext in ["mp3", "ogg"] {
                let p = format!("{dir}/{name}.{ext}");
                assert!(std::path::Path::new(&p).exists(), "{t:?}: {p}");
            }
        }
    }
}
