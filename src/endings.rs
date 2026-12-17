//! 2장 맺음의 조각(`docs/chapter-2/endings.md`, 0443) — 기록의 값으로 고르는 것. 지금은 "대답"뿐이다.
//!
//! 포포의 "이제 어디로 갈 거야?"에 고른 답(1·2·3)은 `c2.end.answer`에 마지막 것 하나, 본 답마다 깃발 `c2.end.seen.<n>`
//! (맺음을 다시 보면 다시 묻는다 — 답은 바뀔 수 있고, 본 것은 남는다). 월드는 기록을 모른다: 장면은 `Step::Choose`로 묻고,
//! 앱이 `Cutscene::chosen`을 읽어 여기에 적는다.

use crate::profile::Profile;

/// 고를 수 있는 답의 수(E-2).
pub const ANSWERS: u8 = 3;

/// 마지막으로 고른 답(1..=3, 0이면 아직).
pub const ANSWER_KEY: &str = "c2.end.answer";

/// 그 답을 한 번이라도 골랐다.
pub fn seen_key(n: u8) -> String {
    format!("c2.end.seen.{n}")
}

/// 고른 답(장면의 갈래 번호 0..3)을 적는다.
pub fn record_answer(p: &mut Profile, pick: u8) {
    let n = pick.min(ANSWERS - 1) + 1;
    p.set_count(ANSWER_KEY, u32::from(n));
    p.set(&seen_key(n));
}

/// 마지막 답(1..=3), 아직이면 None. 맺음의 조각(`Epilogue`, E-2b)이 읽는다.
#[cfg_attr(not(test), allow(dead_code))]
pub fn answer(p: &Profile) -> Option<u8> {
    match p.count(ANSWER_KEY) {
        n @ 1..=3 => Some(n as u8),
        _ => None,
    }
}

/// 본 답의 수. 발자국 "세 답을 다 들었다"(E-2c)가 읽는다.
#[cfg_attr(not(test), allow(dead_code))]
pub fn answers_seen(p: &Profile) -> u8 {
    (1..=ANSWERS).filter(|n| p.flag(&seen_key(*n))).count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 마지막 답은 바뀌고, 본 답은 남는다(endings.md 3).
    #[test]
    fn the_last_answer_changes_and_the_seen_ones_stay() {
        let mut p = Profile::default();
        assert_eq!(answer(&p), None);
        assert_eq!(answers_seen(&p), 0);
        record_answer(&mut p, 0);
        assert_eq!(answer(&p), Some(1));
        record_answer(&mut p, 2);
        assert_eq!(answer(&p), Some(3));
        assert_eq!(answers_seen(&p), 2);
        record_answer(&mut p, 2);
        assert_eq!(answers_seen(&p), 2, "같은 답은 한 번");
        record_answer(&mut p, 1);
        assert_eq!(answers_seen(&p), ANSWERS);
    }
}
