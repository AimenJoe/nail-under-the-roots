//! 런을 넘어 남는 기록(프로필, docs/decisions/0041). 다회차의 바닥(0040).
//!
//! - 내용은 깃발(있다/없다)과 수(센 것) 두 가지뿐이다. 이름은 안정된 문자열 키라 칸을 늘려도 옛 저장을 그대로 읽는다.
//!   모르는 키도 버리지 않고 다시 쓴다(새 버전이 쓴 것을 옛 버전이 지우지 않게).
//! - 형식: 첫 줄 `nail-profile 1`, 그 뒤 한 줄에 하나 `flag <키>` / `count <키> <수>`. 사람이 읽을 수 있다.
//! - 저장소: 웹은 localStorage(web/index.html의 nail_save 플러그인, wasm 메모리로 바이트를 주고받는다),
//!   데스크톱은 사용자 데이터 폴더의 파일, Android는 앱 전용 폴더의 파일.
//! - 저장 슬롯 셋(0078). 칸 번호 0 = 마지막으로 쓴 슬롯 번호, 1~3 = 슬롯. 슬롯 1은 예전 한 칸 저장과 같은 자리라
//!   옛 기록이 그대로 슬롯 1이 된다. 칸 4~6 = 슬롯마다 진행 중인 런(쉼터부터 이어하기, `suspend.rs`, 0080).

use std::collections::{BTreeMap, BTreeSet};

const HEADER: &str = "nail-profile 1";

/// 기록 키. 바꾸면 옛 저장과 끊기니 이름은 바꾸지 않는다.
pub mod key {
    /// 튜토리얼을 마쳤다 → 다음 런부터 오프닝·튜토리얼을 건너뛴다.
    pub const TUTORIAL: &str = "tutorial";
    /// 들쥐 대장을 이겨 보리가 돌아왔다 → 공터는 열려 있고 대장은 없다.
    pub const BORI_BACK: &str = "bori";
    /// 새 런을 시작한 수.
    pub const RUNS: &str = "runs";
    /// 쓰러진 수(이야기 조건·도움 모드).
    pub const DEATHS: &str = "deaths";
    /// 실뿌리가 다 감겨 끝난 런 수(0210).
    pub const RUNS_LOST: &str = "runs_lost";
    /// 도움 모드 "포포의 응원"(0040): 예전에는 한 줄 켜기, 지금은 "쓰러져도 계속"(0256, `assist::Assist`).
    pub const ASSIST: &str = "assist";
    /// "쓰러질수록"을 켠 채 쓰러진 수(받는 피해가 이만큼 더 준다).
    pub const ASSIST_DEATHS: &str = "assist_deaths";
    /// 포포의 응원 항목(0256): 받는 피해 단계 + 1, 공격 예고 단계, 받아치기 창 단계.
    pub const ASSIST_RESIST: &str = "assist_resist";
    pub const ASSIST_TELLS: &str = "assist_tells";
    pub const ASSIST_PARRY: &str = "assist_parry";
    /// 가장 멀리 간 쉼터 번호.
    pub const DEEPEST: &str = "deepest";
    /// 가장 깊은 곳에 닿아 반쪽 엔딩을 봤다 / 참 엔딩을 봤다(0042).
    pub const HALF_ENDING: &str = "half_ending";
    pub const TRUE_ENDING: &str = "true_ending";
    /// 2장(`docs/chapter-2/systems.md` S9): 프롤로그를 봤다 — 마을 뒤편 뿌리 문이 열려 있다.
    pub const C2_OPEN: &str = "c2.open";
    /// 실의 기억 마지막 조각(0273 A) — `memory(6)`과 같은 키(시험이 본다). 다 봤다는 뜻(차례대로 줍는다).
    pub const MEMORY_LAST: &str = "memory.6";
    /// 참 엔딩 조건(0037): 모모가 돌아옴(세 번 이기면, 0046), 도토가 씨앗 자리를 기억해 냄(도토를 이기면, 0052).
    pub const MOMO_BACK: &str = "momo";
    pub const DOTO_MEMORY: &str = "doto_memory";
    /// 모모를 이긴 수(빈 자리의 꽃잎, 0046).
    pub const MOMO_WINS: &str = "momo_wins";
    /// 큰 나무에서 독 발톱을 깨웠다(도토 뒤, 0037 8-A·0052): 런마다 가방에 들고 시작한다.
    pub const VENOM: &str = "weapon.venom";
    /// 수수가 새싹 발톱을 만들어 줬다(첫 쉼터, 0053): 런마다 가방에 들고 시작한다.
    pub const SPROUT: &str = "weapon.sprout";
    /// 콩이를 이겼다(셋째 길, 0054): 마을에 온다. 그때 받은 바위 발톱은 런마다 가방에.
    pub const KONGI_BACK: &str = "kongi";
    /// 토끼풀(어미 굴토끼)이 아기들과 마을로 돌아왔다(0165).
    pub const CLOVER_BACK: &str = "clover";
    /// 무무(넷째 길의 주인, 0275 P5)의 실을 풀었다: 마을 물웅덩이가 다시 솟는 샘이 된다. 무무는 물길 굴에 남는다(이웃이 아니다).
    pub const MUMU_FREED: &str = "mumu";
    /// 셋째 길 끝 출구에서 옆 굴(물길 굴)로 내려간 적이 있다(0275 P7: 저널 "옆 굴"·안내 "물길"이 열린다).
    pub const SIDE_PATH: &str = "side_path";
    pub const STONE: &str = "weapon.stone";
    /// 마을 뿌리 길에서 마지막으로 고른 캐릭터(0 = Naïl, 1 = 모모, 0056). 모모로 가장 깊은 곳에 닿았다.
    pub const CHAR_PICK: &str = "char_pick";
    pub const MOMO_DEEP: &str = "momo_deep";
    /// 도토로 가장 깊은 곳에 닿았다(0195).
    pub const DOTO_DEEP: &str = "doto_deep";
    /// 콩이로 가장 깊은 곳에 닿았다(0372).
    pub const KONGI_DEEP: &str = "kongi_deep";
    /// 오프닝에서 모모가 남긴 시든 꽃잎을 주웠다(0164): 도감에 '???' 칸.
    pub const PETAL: &str = "petal";
    /// 런을 넘어 남는 뿌리 심장 수(보스가 떨군 것, `tuning::ROOT_HEART_KEEP`까지, 0327 15).
    pub const HEARTS_KEPT: &str = "hearts.kept";

    /// 실뜨기: 고를 수 있는 가장 높은 단계(캐릭터별), 마지막으로 고른 단계, 새 단계가 열렸다는 표시(0043).
    pub fn knots_open(character: impl std::fmt::Debug) -> String {
        format!("knots.{character:?}")
    }
    pub const KNOT_PICK: &str = "knot_pick";
    pub const KNOT_NEW: &str = "knot_new";

    /// 캐릭터마다 마지막으로 낀 무기(WEAPONS 번호 + 1, 0 = 없음)와 낀 장신구(CHARMS 번호 비트, 0327):
    /// 다음 런 시작 때 가방에 있으면 다시 낀다(사장 2026-12-03 "장비했던 무기랑 장신구도 런마다 초기화 되네?").
    pub fn gear_weapon(character: impl std::fmt::Debug) -> String {
        format!("gear.{character:?}.weapon")
    }
    pub fn gear_charms(character: impl std::fmt::Debug) -> String {
        format!("gear.{character:?}.charms")
    }

    /// 캐릭터별 클리어 수.
    pub fn clears(character: impl std::fmt::Debug) -> String {
        format!("clears.{character:?}")
    }

    pub fn mob(kind: impl std::fmt::Debug) -> String {
        format!("mob.{kind:?}")
    }
    pub fn illust(file: &str) -> String {
        format!("illust.{file}")
    }
    pub fn line(id: &str) -> String {
        format!("line.{id}")
    }
    /// 실의 기억 n번째 조각을 봤다(0273 A, 1..=6).
    pub fn memory(n: u8) -> String {
        format!("memory.{n}")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    flags: BTreeSet<String>,
    counts: BTreeMap<String, u32>,
}

/// 키에 쓸 수 있는 글자: 공백·줄바꿈이 없으면 된다(한 줄 한 칸).
fn valid_key(k: &str) -> bool {
    !k.is_empty() && k.chars().all(|c| c.is_ascii_graphic())
}

impl Profile {
    pub fn flag(&self, k: &str) -> bool {
        self.flags.contains(k)
    }

    /// 깃발을 세운다. 처음 세웠으면 true(저장할 일이 생겼다).
    pub fn set(&mut self, k: &str) -> bool {
        debug_assert!(valid_key(k));
        self.flags.insert(k.to_string())
    }

    pub fn unset(&mut self, k: &str) -> bool {
        self.flags.remove(k)
    }

    /// 조건에 맞는 수를 지운다(옛 오늘의 굴 기록 등, `journal::migrate`).
    pub fn drop_counts(&mut self, f: impl Fn(&str) -> bool) {
        self.counts.retain(|k, _| !f(k));
    }

    pub fn count(&self, k: &str) -> u32 {
        self.counts.get(k).copied().unwrap_or(0)
    }

    /// 수 칸이 있나(0이어도 있으면 true).
    pub fn has_count(&self, k: &str) -> bool {
        self.counts.contains_key(k)
    }

    /// 모든 수 칸(키 순서).
    /// 선 깃발들(대화 검수 화면, 0269 R34).
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    pub fn flags(&self) -> impl Iterator<Item = &str> {
        self.flags.iter().map(|k| k.as_str())
    }

    pub fn counts(&self) -> impl Iterator<Item = (&str, u32)> {
        self.counts.iter().map(|(k, v)| (k.as_str(), *v))
    }

    pub fn add(&mut self, k: &str, n: u32) {
        debug_assert!(valid_key(k));
        let v = self.counts.entry(k.to_string()).or_insert(0);
        *v = v.saturating_add(n);
    }

    /// 수를 그대로 정한다(마지막으로 고른 것 등).
    pub fn set_count(&mut self, k: &str, n: u32) {
        debug_assert!(valid_key(k));
        self.counts.insert(k.to_string(), n);
    }

    /// 더 크면 바꾼다(최고 기록). 바뀌었으면 true.
    pub fn raise(&mut self, k: &str, n: u32) -> bool {
        if n > self.count(k) {
            self.counts.insert(k.to_string(), n);
            true
        } else {
            false
        }
    }

    /// 아무 기록도 없다(빈 슬롯).
    pub fn is_empty(&self) -> bool {
        self.flags.is_empty() && self.counts.is_empty()
    }

    pub fn encode(&self) -> String {
        let mut s = String::from(HEADER);
        s.push('\n');
        for f in &self.flags {
            s.push_str("flag ");
            s.push_str(f);
            s.push('\n');
        }
        for (k, v) in &self.counts {
            s.push_str(&format!("count {k} {v}\n"));
        }
        s
    }

    /// 머리줄이 다르면(남의 데이터, 다른 형식) None. 줄 하나가 깨졌으면 그 줄만 버린다.
    pub fn decode(s: &str) -> Option<Profile> {
        let mut lines = s.lines();
        if lines.next()?.trim() != HEADER {
            return None;
        }
        let mut p = Profile::default();
        for l in lines {
            let mut it = l.split_whitespace();
            match (it.next(), it.next(), it.next(), it.next()) {
                (Some("flag"), Some(k), None, None) if valid_key(k) => {
                    p.flags.insert(k.to_string());
                }
                (Some("count"), Some(k), Some(v), None) if valid_key(k) => {
                    if let Ok(v) = v.parse() {
                        p.counts.insert(k.to_string(), v);
                    }
                }
                _ => {}
            }
        }
        Some(p)
    }
}

// ---- 저장소 ----------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod store {
    extern "C" {
        fn nail_save_len(cell: u32) -> u32;
        fn nail_save_read(cell: u32, ptr: *mut u8, len: u32);
        fn nail_save_write(cell: u32, ptr: *const u8, len: u32);
    }

    /// `cell`: 0 = 마지막 슬롯 번호, 1~3 = 슬롯(JS 쪽 열쇠 이름은 web/index.html).
    pub fn read(cell: u32) -> Option<String> {
        // SAFETY: JS가 저장된 글의 UTF-8 바이트 수를 돌려주고(없으면 0, 플러그인이 없어도 0),
        // 우리가 잡은 그만큼의 버퍼에 그대로 써 준다(web/index.html nail_save).
        let n = unsafe { nail_save_len(cell) } as usize;
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n];
        unsafe { nail_save_read(cell, buf.as_mut_ptr(), n as u32) };
        String::from_utf8(buf).ok()
    }

    /// 쓰고 되읽어 같은지 본다(0264): localStorage는 칸이 차면(QuotaExceededError) 쓰기를 버리는데 JS가 예외를 삼켜
    /// 실패를 몰랐다. 되읽기는 같은 플러그인으로 — index.html을 바꾸지 않아 캐시된 옛 페이지와도 맞는다.
    pub fn write(cell: u32, s: &str) -> bool {
        // SAFETY: JS는 이 호출 동안만 그 범위를 읽는다.
        unsafe { nail_save_write(cell, s.as_ptr(), s.len() as u32) }
        read(cell).unwrap_or_default() == s
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// Steam 판은 계정마다 하위 폴더(0276 S3, `steam-<계정 번호>`). 기록을 처음 읽기 전에 한 번 정한다.
    static SCOPE: OnceLock<String> = OnceLock::new();

    #[cfg(feature = "steam")]
    pub fn set_scope(scope: String) {
        let _ = SCOPE.set(scope);
    }

    /// 기록 파일 폴더 = 앱 폴더(`data_dir`) 또는 그 아래 계정 폴더. 설정(`prefs.txt`)은 늘 앱 폴더 — 기기마다의 것이다.
    pub fn save_dir() -> Option<PathBuf> {
        let base = data_dir()?;
        Some(match SCOPE.get() {
            Some(s) => base.join(s),
            None => base,
        })
    }

    /// 칸 → 파일 이름. 슬롯 1은 예전 한 칸 저장의 이름 그대로.
    pub fn file_name(cell: u32) -> String {
        match cell {
            0 => "slot.txt".to_string(),
            1 => "profile.txt".to_string(),
            n if n <= super::SLOTS as u32 => format!("profile-{n}.txt"),
            n if n <= 2 * super::SLOTS as u32 => format!("run-{}.txt", n - super::SLOTS as u32),
            // Lab 프리셋 칸(0269, 개발판만 쓴다).
            n => format!("lab-{}.txt", n - 2 * super::SLOTS as u32),
        }
    }

    /// 저장 파일 자리. `NAIL_SAVE_DIR`이 있으면 그곳(테스트·휴대용).
    fn path(cell: u32) -> Option<PathBuf> {
        Some(save_dir()?.join(file_name(cell)))
    }

    /// 기록·설정 파일을 두는 앱 전용 폴더(설정 파일 `prefs.txt`도 여기, 0175).
    pub fn data_dir() -> Option<PathBuf> {
        let dir = if let Some(d) = std::env::var_os("NAIL_SAVE_DIR") {
            PathBuf::from(d)
        } else if cfg!(target_os = "android") {
            // 앱 전용 내부 폴더(다른 앱은 못 본다). 패키지 이름은 Cargo.toml [package.metadata.android]이지만,
            // 개발판은 CI가 `io.github.aimenjoe.dev.nail`로 바꿔 짓는다(0193 → 0286) — 그래서 프로세스 이름(= 패키지 이름)에서 읽는다.
            let cmdline = std::fs::read_to_string("/proc/self/cmdline").unwrap_or_default();
            PathBuf::from(format!(
                "/data/data/{}/files",
                super::android_package(&cmdline)
            ))
        } else if cfg!(target_os = "windows") {
            PathBuf::from(std::env::var_os("APPDATA")?).join("nail")
        } else if cfg!(any(target_os = "macos", target_os = "ios")) {
            // iOS: HOME은 앱 샌드박스. 쓸 수 있는 곳은 Documents·Library·tmp 아래뿐이라 Library/Application Support에(0086).
            PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/nail")
        } else {
            match std::env::var_os("XDG_DATA_HOME") {
                Some(d) => PathBuf::from(d).join("nail"),
                None => PathBuf::from(std::env::var_os("HOME")?).join(".local/share/nail"),
            }
        };
        Some(dir)
    }

    pub fn read(cell: u32) -> Option<String> {
        std::fs::read_to_string(path(cell)?).ok()
    }

    /// 임시 파일에 쓰고 이름을 바꾼다(쓰다 꺼져도 옛 저장이 남는다). 어느 단계든 실패하면 false — 전에는 결과를
    /// 버려서 실패를 성공처럼 지나갔다(0264). 폴더를 못 찾으면(HOME 없음 등) 저장소가 없는 것이라 실패다.
    pub fn write(cell: u32, s: &str) -> bool {
        let Some(p) = path(cell) else { return false };
        let result = (|| {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, s)?;
            std::fs::rename(&tmp, &p)
        })();
        if let Err(e) = &result {
            eprintln!("저장 실패 {}: {e}", p.display());
        }
        result.is_ok()
    }
}

/// 앱 폴더(데스크톱·Android·iOS) — 설정 `prefs.txt`가 여기. 기록은 Steam 판이면 그 아래 계정 폴더(`scope_saves`).
/// 웹은 localStorage라 없다.
#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> Option<std::path::PathBuf> {
    store::data_dir()
}

/// 바깥 폴더에 남기는 표: 옛 기록을 가져간 Steam 계정 폴더 이름.
#[cfg(all(not(target_arch = "wasm32"), any(feature = "steam", test)))]
const CLAIMED: &str = "steam-claimed.txt";

/// Steam 판(0276 S3): 기록을 Steam 계정마다 `<앱 폴더>/<scope>`에 둔다 — 한 PC의 두 Steam 계정이 같은 슬롯을 덮지 않게
/// (Steamworks Cloud 문서: 저장 경로는 Steam 사용자마다 갈리게). 기록을 처음 읽기 전에 한 번 부른다.
/// 그 계정 폴더가 비어 있으면 바깥의 옛 기록(Steam 전·직접 받은 판)을 가져온다 — `adopt_saves`.
#[cfg(feature = "steam")]
pub fn scope_saves(scope: &str) {
    if let Some(base) = store::data_dir() {
        match adopt_saves(&base, scope) {
            Ok(true) => eprintln!("기록: 옛 기록을 {scope}로 가져왔다"),
            Ok(false) => {}
            Err(e) => eprintln!("기록: 옛 기록을 가져오지 못했다 ({e})"),
        }
    }
    store::set_scope(scope.to_string());
}

/// 계정 폴더에 기록이 하나도 없고, 바깥 폴더에 기록이 있고, 아직 아무 계정도 가져가지 않았으면 복사한다(옮기지 않는다 —
/// 직접 받은 판은 바깥 기록을 계속 쓴다). 가져간 계정은 `steam-claimed.txt`에 남겨 둘째 계정은 새로 시작한다
/// (같은 진행을 두 계정에 나눠 주지 않는다). 가져왔으면 true.
#[cfg(all(not(target_arch = "wasm32"), any(feature = "steam", test)))]
fn adopt_saves(base: &std::path::Path, scope: &str) -> std::io::Result<bool> {
    let dir = base.join(scope);
    let names: Vec<String> = (0..CELLS as u32).map(store::file_name).collect();
    let has = |d: &std::path::Path| names.iter().any(|n| d.join(n).is_file());
    if has(&dir) || !has(base) || base.join(CLAIMED).exists() {
        return Ok(false);
    }
    std::fs::create_dir_all(&dir)?;
    for n in &names {
        let from = base.join(n);
        if from.is_file() {
            std::fs::copy(&from, dir.join(n))?;
        }
    }
    std::fs::write(base.join(CLAIMED), scope)?;
    Ok(true)
}

/// miniquad가 플러그인 버전을 맞춰 보는 함수(mq_js_bundle.js의 init_plugins).
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn nail_save_crate_version() -> u32 {
    2
}

/// 저장 슬롯 수(0078).
pub const SLOTS: usize = 3;

/// 저장 칸 수: 0 = 마지막 슬롯 번호, 1~3 = 슬롯, 4~6 = 슬롯마다 진행 중인 런.
const CELLS: usize = 1 + 2 * SLOTS;

/// 칸마다 저장소에 있다고 아는 글(0264): 읽거나 쓰는 데 성공한 글. 같은 글을 다시 쓰라고 하면 건너뛴다 —
/// 저장을 부르는 곳이 많아도(이야기 사건·방 경계·일시정지, 0265) 바뀐 것이 없으면 디스크·localStorage를 건드리지 않게. 쓰기에 실패하면 비워
/// 다음 저장 때 다시 쓴다(대기 중이라는 이유로 잃지 않게).
static KNOWN: std::sync::Mutex<[Option<String>; CELLS]> =
    std::sync::Mutex::new([const { None }; CELLS]);

/// 쓰기 상태(0264): 0 = 마지막 쓰기 성공, 1 = 실패했고 아직 안 알림, 2 = 실패를 알림. 실패가 이어지는 동안은 한 번만
/// 알리고(저장할 때마다 알림이 뜨지 않게), 한 번 성공하면 다시 0.
static FAILED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// 칸을 읽고 그 글을 기억한다.
fn get(cell: u32) -> Option<String> {
    let text = store::read(cell);
    if let Ok(mut k) = KNOWN.lock() {
        k[cell as usize] = Some(text.clone().unwrap_or_default());
    }
    text
}

/// 개발 메뉴에서 연 판(0269 B3): 켜져 있으면 어떤 칸에도 쓰지 않는다. 개발 시나리오(마을·컷씬·한마디 …)가
/// 진짜 슬롯의 씨앗·꾸미기·`once` 한마디를 바꾸지 않게. 기록은 메모리에서만 바뀌고, 타이틀로 돌아오면 앱이 슬롯을 다시 읽는다.
static SANDBOX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 개발 판을 켜고 끈다(`App`: 개발 메뉴에서 시나리오를 열 때 켜고, 타이틀로 돌아오면 끈다).
pub fn set_sandbox(on: bool) {
    SANDBOX.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn sandbox() -> bool {
    SANDBOX.load(std::sync::atomic::Ordering::Relaxed)
}

/// 칸에 쓴다. 이미 같은 글이면 쓰지 않는다. 실패하면 false, 앱이 `take_failure`로 알린다. 개발 판이면 쓰지 않고 true.
fn put(cell: u32, text: &str) -> bool {
    if sandbox() {
        return true;
    }
    let Ok(mut k) = KNOWN.lock() else {
        return store::write(cell, text);
    };
    let known = &mut k[cell as usize];
    if known.as_deref() == Some(text) {
        return true;
    }
    let ok = store::write(cell, text);
    *known = ok.then(|| text.to_string());
    use std::sync::atomic::Ordering::Relaxed;
    if ok {
        FAILED.store(0, Relaxed);
    } else {
        let _ = FAILED.compare_exchange(0, 1, Relaxed, Relaxed);
    }
    ok
}

/// 저장이 막 실패하기 시작했으면 한 번 true(알릴 차례). 실패가 이어져도 다음 성공 전까지는 다시 true가 아니다.
pub fn take_failure() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    FAILED.compare_exchange(1, 2, Relaxed, Relaxed).is_ok()
}

/// 지금 쓰는 슬롯(0부터). 처음 물을 때 저장된 "마지막 슬롯"을 읽는다.
static SLOT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

pub fn slot() -> usize {
    use std::sync::atomic::Ordering;
    let s = SLOT.load(Ordering::Relaxed);
    if s != usize::MAX {
        return s;
    }
    let s = get(0)
        .and_then(|t| t.trim().parse::<usize>().ok())
        .filter(|n| (1..=SLOTS).contains(n))
        .map_or(0, |n| n - 1);
    SLOT.store(s, Ordering::Relaxed);
    s
}

/// 지금 슬롯을 바꾸고 "마지막 슬롯"으로 적어 둔다(다음에 켜면 이어하기가 이 슬롯).
pub fn set_slot(i: usize) {
    let i = i.min(SLOTS - 1);
    SLOT.store(i, std::sync::atomic::Ordering::Relaxed);
    put(0, &(i + 1).to_string());
}

/// 참 엔딩은 반쪽 엔딩을 품는다(0269 B1). v0.6.21까지는 첫 끝이 곧바로 참 엔딩이면 반쪽 엔딩 깃발이 서지 않아
/// 할매의 마을 한마디·저널 "가장 깊은 곳"이 영영 열리지 않았다 — 그런 기록을 읽을 때 메운다(몇 번을 해도 같다).
pub fn migrate_endings(p: &mut Profile) {
    if p.flag(key::TRUE_ENDING) && !p.flag(key::HALF_ENDING) {
        p.set(key::HALF_ENDING);
    }
}

/// 슬롯 하나의 기록. 비었거나 읽을 수 없으면 빈 기록.
pub fn load_slot(i: usize) -> Profile {
    get(i as u32 + 1)
        .and_then(|s| Profile::decode(&s))
        .map(|mut p| {
            // 옛 기록을 지금 꼴로(빈 슬롯은 건드리지 않는다 — 빈 칸으로 보여야 한다).
            crate::talents::migrate(&mut p);
            migrate_endings(&mut p);
            crate::village::migrate_removed_decor(&mut p);
            crate::journal::migrate(&mut p);
            p
        })
        .unwrap_or_default()
}

/// 지금 슬롯의 기록.
pub fn load() -> Profile {
    load_slot(slot())
}

/// 지금 슬롯에 쓴다. 바뀐 것이 없으면 쓰지 않는다. 실패하면 false.
pub fn save(p: &Profile) -> bool {
    save_slot(slot(), p)
}

pub fn save_slot(i: usize, p: &Profile) -> bool {
    put(i.min(SLOTS - 1) as u32 + 1, &p.encode())
}

/// 슬롯 `i`의 진행 중인 런 칸(0080).
fn run_cell(i: usize) -> u32 {
    (SLOTS + i.min(SLOTS - 1)) as u32 + 1
}

/// 슬롯 `i`에 진행 중인 런이 있으면 그 글(깃발 + 수).
pub fn load_run(i: usize) -> Option<Profile> {
    get(run_cell(i))
        .and_then(|s| Profile::decode(&s))
        .filter(|p| !p.is_empty())
}

/// Lab 프리셋 칸 수(0269 R33). 진행 기록·설정과 따로: 웹 `nail.lab.N`, 네이티브 `lab-N.txt`.
#[cfg(feature = "dev")]
pub const LAB_SLOTS: usize = 3;

/// Lab 프리셋 칸 `n`(0부터)을 읽는다. 진행 기록 칸이 아니라 "아는 글"·개발 판 막기를 거치지 않는다.
#[cfg(feature = "dev")]
pub fn lab_read(n: usize) -> String {
    store::read((CELLS + n.min(LAB_SLOTS - 1)) as u32).unwrap_or_default()
}

/// Lab 프리셋 칸 `n`에 쓴다. 실패하면 false.
#[cfg(feature = "dev")]
pub fn lab_write(n: usize, text: &str) -> bool {
    store::write((CELLS + n.min(LAB_SLOTS - 1)) as u32, text)
}

/// 진행 중인 런을 쓰거나(Some) 지운다(None = 빈 글). 바뀐 것이 없으면 쓰지 않는다. 실패하면 false.
pub fn save_run(i: usize, p: Option<&Profile>) -> bool {
    put(run_cell(i), &p.map(|p| p.encode()).unwrap_or_default())
}

/// Android 앱의 패키지 이름. `/proc/self/cmdline`의 첫 칸이 프로세스 이름이고, 앱 프로세스는 패키지 이름을 쓴다.
/// 우리 패키지(운영 `io.github.aimenjoe.nail`, 개발판 `io.github.aimenjoe.dev.nail`, 0193 → 0286)가 아니면 운영 이름으로
/// — 남의 폴더(쓸 권한이 없다)에 쓰려다 저장이 실패하지 않게. 옛 개발판 이름 `….nail.dev`는 받지 않는다: 그 판은
/// 네이티브 라이브러리를 못 찾아(`libdev.so`) Rust 코드가 돌기 전에 죽었으니 이 함수에 닿은 적이 없다(0286).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn android_package(cmdline: &str) -> String {
    const BASE: &str = "io.github.aimenjoe.nail";
    const DEV: &str = "io.github.aimenjoe.dev.nail";
    let name = cmdline.split('\0').next().unwrap_or("").trim();
    if name == BASE || name == DEV {
        name
    } else {
        BASE
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn android_save_dir_follows_the_package() {
        use super::android_package as pkg;
        assert_eq!(pkg("io.github.aimenjoe.nail\0"), "io.github.aimenjoe.nail");
        // 개발판(0286): 패키지 이름의 마지막 조각이 네이티브 라이브러리 이름이라 `nail`로 끝난다.
        assert_eq!(
            pkg("io.github.aimenjoe.dev.nail\0\0"),
            "io.github.aimenjoe.dev.nail"
        );
        // 옛 개발판 이름은 켜지지도 않던 것 — 받지 않는다.
        assert_eq!(
            pkg("io.github.aimenjoe.nail.dev\0"),
            "io.github.aimenjoe.nail"
        );
        // 읽지 못했거나 남의 이름이면 운영 이름.
        assert_eq!(pkg(""), "io.github.aimenjoe.nail");
        assert_eq!(pkg("io.github.aimenjoe.nailx"), "io.github.aimenjoe.nail");
        assert_eq!(pkg("../../etc\0"), "io.github.aimenjoe.nail");
    }

    use super::*;

    /// Steam 계정 폴더(0276 S3): 첫 계정만 옛 기록을 복사해 가고(바깥은 그대로), 둘째 계정은 새로 시작하며,
    /// 이미 기록이 있는 계정 폴더는 덮지 않는다.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn first_steam_account_adopts_old_saves_once() {
        let base = std::env::temp_dir().join(format!("nail-adopt-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        // 기록이 없으면 가져올 것도 없다.
        assert!(!adopt_saves(&base, "steam-1").unwrap());
        std::fs::write(base.join("profile.txt"), "old").unwrap();
        std::fs::write(base.join("prefs.txt"), "1 2 3").unwrap();
        assert!(adopt_saves(&base, "steam-1").unwrap());
        assert_eq!(
            std::fs::read_to_string(base.join("steam-1/profile.txt")).unwrap(),
            "old"
        );
        assert!(
            !base.join("steam-1/prefs.txt").exists(),
            "설정은 기기마다 — 앱 폴더에 남는다"
        );
        assert!(
            base.join("profile.txt").exists(),
            "옮기지 않고 복사한다(직접 받은 판이 계속 쓴다)"
        );
        // 같은 계정은 다시 가져오지 않는다(이미 기록이 있다).
        std::fs::write(base.join("steam-1/profile.txt"), "new").unwrap();
        assert!(!adopt_saves(&base, "steam-1").unwrap());
        assert_eq!(
            std::fs::read_to_string(base.join("steam-1/profile.txt")).unwrap(),
            "new"
        );
        // 둘째 계정은 새로 시작한다.
        assert!(!adopt_saves(&base, "steam-2").unwrap());
        assert!(!base.join("steam-2").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// v0.3.8이 쓴 기록 글의 고정 샘플(0169 R8): 형식이 바뀌어도 옛 저장을 같은 값으로 읽어야 한다.
    /// 모르는 줄·빈 줄은 버리고, 다시 쓰면 키 순서로 정렬된 같은 형식이다.
    #[test]
    fn reads_a_fixed_v0_3_sample() {
        let text = "nail-profile 1\nflag tutorial\nflag bori\nflag line.village_intro\ncount clears.Mole 4\ncount momo_wins 3\ncount glowbugs_banked 300\ncount daily.20261027 95\nbogus line here\n\n";
        let p = Profile::decode(text).unwrap();
        assert!(p.flag("tutorial") && p.flag("bori") && p.flag("line.village_intro"));
        assert!(!p.flag("momo"));
        assert_eq!(p.count("clears.Mole"), 4);
        assert_eq!(p.count("momo_wins"), 3);
        assert_eq!(p.count("glowbugs_banked"), 300);
        assert_eq!(p.count("daily.20261027"), 95);
        assert_eq!(p.count("nothing"), 0);
        assert_eq!(
            p.encode(),
            "nail-profile 1\nflag bori\nflag line.village_intro\nflag tutorial\ncount clears.Mole 4\ncount daily.20261027 95\ncount glowbugs_banked 300\ncount momo_wins 3\n"
        );
    }

    /// 슬롯 1은 예전 한 칸 저장 파일 그대로(업데이트해도 기록이 슬롯 1로 남는다, 0078).
    #[test]
    fn slot_one_keeps_old_save_file() {
        assert_eq!(store::file_name(1), "profile.txt");
        assert_eq!(store::file_name(2), "profile-2.txt");
        assert_eq!(store::file_name(0), "slot.txt");
        assert_eq!(store::file_name(4), "run-1.txt");
        assert_eq!(store::file_name(6), "run-3.txt");
        assert!(Profile::default().is_empty());
        let mut p = Profile::default();
        p.add(key::RUNS, 1);
        assert!(!p.is_empty());
    }

    #[test]
    fn round_trip_keeps_flags_and_counts() {
        let mut p = Profile::default();
        assert!(p.set(key::TUTORIAL));
        assert!(!p.set(key::TUTORIAL), "두 번째는 새로 세운 게 아니다");
        p.add(key::DEATHS, 3);
        p.add(key::DEATHS, 2);
        p.set(&key::illust("great_tree"));
        assert!(p.raise(key::DEEPEST, 2));
        assert!(!p.raise(key::DEEPEST, 1));
        let q = Profile::decode(&p.encode()).unwrap();
        assert_eq!(p, q);
        assert_eq!(q.count(key::DEATHS), 5);
        assert!(q.flag(&key::illust("great_tree")));
    }

    #[test]
    fn rejects_foreign_data_and_skips_broken_lines() {
        assert_eq!(Profile::decode(""), None);
        assert_eq!(Profile::decode("hello\nflag x\n"), None);
        let p = Profile::decode(
            "nail-profile 1\nflag ok\ncount n notanumber\nwhat is this\ncount m 7\n",
        )
        .unwrap();
        assert!(p.flag("ok"));
        assert_eq!(p.count("n"), 0);
        assert_eq!(p.count("m"), 7);
    }

    #[test]
    fn unknown_keys_survive_a_round_trip() {
        // 새 버전이 쓴 키를 옛 버전이 읽고 다시 써도 남는다.
        let s = "nail-profile 1\nflag future.thing\ncount future.n 9\n";
        let p = Profile::decode(s).unwrap();
        let q = Profile::decode(&p.encode()).unwrap();
        assert!(q.flag("future.thing"));
        assert_eq!(q.count("future.n"), 9);
    }

    #[test]
    fn true_ending_alone_also_counts_as_the_half_ending() {
        // 0269 B1: 참 엔딩만 적힌 옛 기록 → 반쪽 엔딩도. 없으면 그대로.
        let mut p = Profile::default();
        p.set(key::TRUE_ENDING);
        migrate_endings(&mut p);
        assert!(p.flag(key::HALF_ENDING));
        let mut q = Profile::default();
        migrate_endings(&mut q);
        assert!(q.is_empty());
        // 그 기록에서 할매가 마을에 온 첫 한마디가 나온다.
        p.set(key::TUTORIAL);
        p.set(&key::line("village_intro"));
        let l = crate::story::take(
            &mut p,
            crate::story::When::Village,
            crate::equipment::Character::Mole,
        );
        assert_eq!(l.map(|l| l.id), Some("halmae_arrive"));
    }

    #[test]
    fn file_store_writes_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("nail-save-test-{}", std::process::id()));
        std::env::set_var("NAIL_SAVE_DIR", &dir);
        let mut p = Profile::default();
        p.set(key::BORI_BACK);
        p.add(key::RUNS, 4);
        // 읽을 때 옛 기록을 지금 꼴로 옮긴다(0263·0269 — 한 번 했다는 깃발이 붙는다).
        crate::talents::migrate(&mut p);
        crate::village::migrate_removed_decor(&mut p);
        crate::journal::migrate(&mut p);
        assert!(save(&p));
        assert_eq!(load(), p);
        // 같은 글은 다시 쓰지 않는다(0264): 파일을 지운 뒤 같은 기록을 저장해도 저장소를 건드리지 않는다(주기 저장의 바탕).
        let file = dir.join("profile.txt");
        std::fs::remove_file(&file).unwrap();
        assert!(save(&p));
        assert!(!file.exists(), "바뀐 것이 없으면 쓰지 않는다");
        // 바뀌면 쓴다. 임시 파일은 남지 않는다(임시 파일 → 이름 바꾸기).
        p.add(key::RUNS, 1);
        assert!(save(&p));
        assert_eq!(load(), p);
        assert!(!dir.join("profile.tmp").exists());
        // 실패는 실패로(0264): 폴더 자리에 파일이 있으면 못 쓴다 → false, 알림은 한 번.
        let blocked = dir.join("blocked");
        std::fs::write(&blocked, "x").unwrap();
        std::env::set_var("NAIL_SAVE_DIR", blocked.join("sub"));
        p.add(key::RUNS, 1);
        assert!(!save(&p));
        assert!(take_failure());
        assert!(!save(&p), "이어지는 실패");
        assert!(!take_failure(), "실패가 이어지는 동안은 한 번만 알린다");
        // 저장소가 돌아오면 같은 글도 다시 쓴다: 실패한 글을 써 둔 것으로 치지 않았다.
        std::env::set_var("NAIL_SAVE_DIR", &dir);
        assert!(save(&p));
        assert_eq!(load(), p);
        assert!(!take_failure());
        // 이어하기 칸도 같은 길(쓰기·지우기, 0080).
        assert!(save_run(0, Some(&p)));
        assert_eq!(load_run(0).as_ref(), Some(&p));
        assert!(save_run(0, None));
        assert!(load_run(0).is_none());
        let _ = std::fs::remove_dir_all(&dir);
        std::env::remove_var("NAIL_SAVE_DIR");
    }
}
