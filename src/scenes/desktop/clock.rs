//! 작업표시줄 시계가 보여주는 시각 계산(유닉스 초 → 시:분).

// 지금 이 PC 의 로컬 유닉스 초 — 시스템 시간(UTC)에 PC 의 시간대 차이를 더한 값. 플레이어가 Windows 설정에서
// 시계를 돌리면 이 값이 그대로 따라간다.
pub(crate) fn local_unix_now() -> i64 {
    miniquad::date::now() as i64 + crate::platform::timezone::local_utc_offset_secs()
}

// 로컬 유닉스 초 → (시, 분).
pub(crate) fn hour_minute(local_unix: i64) -> (u32, u32) {
    let secs = local_unix.rem_euclid(86_400);
    ((secs / 3600) as u32, (secs / 60 % 60) as u32)
}

#[cfg(test)]
mod tests {
    use super::hour_minute;

    // 같은 순간이 시간대에 따라 다른 시각으로 보인다 — 한국(+9)과 미국 동부(-5)에서 2025-10-06 23:30 UTC.
    #[test]
    fn the_same_instant_reads_differently_per_timezone() {
        let utc = 1_759_708_800 + 23 * 3600 + 30 * 60; // 2025-10-06 23:30 UTC
        assert_eq!(hour_minute(utc + 9 * 3600), (8, 30));
        assert_eq!(hour_minute(utc - 5 * 3600), (18, 30));
        assert_eq!(hour_minute(-60), (23, 59), "1970 이전에도 시각이 맞다");
    }
}
