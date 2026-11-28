//! 작업표시줄 시계와 날짜 팝업이 보여주는 시각/날짜 계산(유닉스 초 → 시:분, 연/월/일).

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

// 유닉스 초(로컬 시간대로 이미 보정한 값) → (년, 월, 일) — 달력 계산(Howard Hinnant 의 civil_from_days).
pub(crate) fn civil_date(unix: i64) -> (i64, u32, u32) {
    let z = unix.div_euclid(86400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::{civil_date, hour_minute};

    #[test]
    fn civil_date_known_values() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(951_782_400), (2000, 2, 29)); // 윤일
        assert_eq!(civil_date(1_759_708_800), (2025, 10, 6));
        assert_eq!(civil_date(-86_400), (1969, 12, 31));
    }

    // 같은 순간이 시간대에 따라 다른 시각/날짜로 보인다 — 한국(+9)과 미국 동부(-5)에서 2025-10-06 23:30 UTC.
    #[test]
    fn the_same_instant_reads_differently_per_timezone() {
        let utc = 1_759_708_800 + 23 * 3600 + 30 * 60; // 2025-10-06 23:30 UTC
        let kst = utc + 9 * 3600;
        let est = utc - 5 * 3600;
        assert_eq!((hour_minute(kst), civil_date(kst)), ((8, 30), (2025, 10, 7)));
        assert_eq!((hour_minute(est), civil_date(est)), ((18, 30), (2025, 10, 6)));
        assert_eq!(hour_minute(-60), (23, 59), "1970 이전에도 시각이 맞다");
    }
}
