//! Whole days between ISO 8601 dates, and the current time as ISO 8601 UTC.
//! The queue itself never reads the clock: the moment is part of the snapshot.

/// Days since 1970-01-01 of a proleptic Gregorian date (H. Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The day number of the date at the start of an ISO 8601 text (`YYYY-MM-DD…`).
#[must_use]
pub fn day_of(text: &str) -> Option<i64> {
    let part = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    ((1..=12).contains(&month) && (1..=31).contains(&day)).then(|| days_from_civil(year, month, day))
}

/// Whole days from `since` to `moment`, or None when either is no date.
#[must_use]
pub fn days_between(since: &str, moment: &str) -> Option<i64> {
    Some(day_of(moment)? - day_of(since)?)
}

/// The civil date of a day number (inverse of `days_from_civil`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

/// Seconds since the Unix epoch as ISO 8601 UTC, `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn iso(seconds: i64) -> String {
    let (days, rest) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_across_months_and_leap_years() {
        assert_eq!(day_of("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(day_of("2000-03-01"), Some(11_017));
        assert_eq!(days_between("2026-12-05T23:59:59Z", "2026-12-08T00:00:00Z"), Some(3));
        assert_eq!(days_between("2024-02-28", "2024-03-01"), Some(2));
        assert_eq!(days_between("2023-02-28", "2023-03-01"), Some(1));
        assert_eq!(days_between("2026-12-31", "2027-01-01"), Some(1));
        assert_eq!(day_of("1969-12-31"), Some(-1));
    }

    #[test]
    fn rejects_what_is_no_date() {
        assert_eq!(day_of(""), None);
        assert_eq!(day_of("2026-13-01"), None);
        assert_eq!(day_of("2026-00-01"), None);
        assert_eq!(day_of("2026-12-00"), None);
        assert_eq!(day_of("2026-12-32"), None);
        assert_eq!(day_of("2026-1x-01"), None);
        assert_eq!(days_between("x", "2026-12-08"), None);
        assert_eq!(days_between("2026-12-08", "x"), None);
    }

    #[test]
    fn formats_seconds_as_iso() {
        assert_eq!(iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso(1_796_662_141), "2026-12-07T16:49:01Z");
        assert_eq!(iso(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso(-1), "1969-12-31T23:59:59Z");
        for days in (-150_000..150_000).chain([-800_000, 800_000]) {
            let text = iso(days * 86_400);
            assert_eq!(day_of(&text), Some(days), "{text}");
        }
    }
}
