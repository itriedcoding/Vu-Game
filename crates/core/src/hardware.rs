//! Machine facts Windows reports that Volt turns into short labels.
//!
//! The Win32 layer only reads raw registry strings and the current display
//! mode; parsing and wording live here so they are covered by tests on every
//! platform.

/// Days since the Unix epoch for a calendar date (Howard Hinnant's
/// `days_from_civil`).
fn civil_days(year: i64, month: u32, day: u32) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month = month as i64;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day = day as i64;
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    Some(era * 146_097 + day_of_era - 719_468)
}

/// Parse the graphics driver release date Windows stores in the display
/// adapter's registry key.
///
/// Vendors write either `M-D-YYYY` (`6-21-2024`) or `YYYY-MM-DD`, so both
/// orders are accepted. Anything else, including a future date, is `None` — Volt
/// never guesses a date.
pub fn driver_date_days(value: &str) -> Option<i64> {
    let numbers: Vec<i64> = value
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect();
    if numbers.len() != 3 {
        return None;
    }

    let (year, month, day) = if numbers[0] >= 1_000 {
        (numbers[0], numbers[1], numbers[2])
    } else {
        (numbers[2], numbers[0], numbers[1])
    };
    if !(1_990..=9_999).contains(&year) {
        return None;
    }

    civil_days(year, month as u32, day as u32)
}

/// Age in days of the reported driver date, if it is a real past date.
pub fn driver_age_days(value: &str, now_unix: u64) -> Option<u64> {
    let date = driver_date_days(value)?;
    let today = (now_unix / 86_400) as i64;
    u64::try_from(today.checked_sub(date)?).ok()
}

/// `today`, `yesterday`, `18 days ago`, `5 months ago`, `2 years ago`.
pub fn age_label(days: u64) -> String {
    if days == 0 {
        return "today".to_owned();
    }
    if days == 1 {
        return "yesterday".to_owned();
    }
    if days < 30 {
        return format!("{days} days ago");
    }
    let months = (days / 30).max(1);
    if days < 365 {
        return format!("{months} month{} ago", plural(months));
    }
    let years = days / 365;
    format!("{years} year{} ago", plural(years))
}

/// `1920 × 1080 at 144 Hz`, a bare resolution when the refresh rate is not
/// reported, or `Not reported`.
pub fn display_label(width: u32, height: u32, hz: u32) -> String {
    if width == 0 || height == 0 {
        return "Not reported".to_owned();
    }
    if hz == 0 {
        return format!("{width} × {height}");
    }
    format!("{width} × {height} at {hz} Hz")
}

fn plural(value: u64) -> &'static str {
    if value == 1 {
        ""
    } else {
        "s"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;

    fn unix_of(year: i64, month: u32, day: u32) -> u64 {
        civil_days(year, month, day).unwrap() as u64 * DAY
    }

    #[test]
    fn converts_known_calendar_days() {
        assert_eq!(civil_days(1970, 1, 1), Some(0));
        assert_eq!(civil_days(2000, 2, 29), Some(11_016));
        assert_eq!(civil_days(2024, 6, 21), Some(19_895));
        assert_eq!(civil_days(2024, 13, 1), None);
        assert_eq!(civil_days(2024, 0, 10), None);
    }

    #[test]
    fn reads_both_driver_date_orders() {
        assert_eq!(driver_date_days("6-21-2024"), Some(19_895));
        assert_eq!(driver_date_days("2024-06-21"), Some(19_895));
        assert_eq!(driver_date_days("2024/06/21"), Some(19_895));
        assert_eq!(driver_date_days(""), None);
        assert_eq!(driver_date_days("recent"), None);
        assert_eq!(driver_date_days("6-21-24"), None);
    }

    #[test]
    fn ages_only_past_dates() {
        let now = unix_of(2024, 6, 21) + 30 * DAY;
        assert_eq!(driver_age_days("6-21-2024", now), Some(30));
        assert_eq!(driver_age_days("2024-06-21", now), Some(30));

        // A day-first date is not a format Windows or a vendor writes, and both
        // swaps would be ambiguous, so it is reported as unreadable.
        assert_eq!(driver_date_days("21-6-2024"), None);

        // 731 days of calendar plus the 30 days above.
        assert_eq!(driver_age_days("6-21-2022", now), Some(761));

        // A date in the future is not an age Volt can report.
        assert_eq!(driver_age_days("6-21-2026", now), None);
        assert_eq!(driver_age_days("not a date", now), None);
    }

    #[test]
    fn describes_ages_in_words() {
        assert_eq!(age_label(0), "today");
        assert_eq!(age_label(1), "yesterday");
        assert_eq!(age_label(18), "18 days ago");
        assert_eq!(age_label(31), "1 month ago");
        assert_eq!(age_label(200), "6 months ago");
        assert_eq!(age_label(365), "1 year ago");
        assert_eq!(age_label(900), "2 years ago");
    }

    #[test]
    fn labels_the_display_mode() {
        assert_eq!(display_label(1920, 1080, 144), "1920 × 1080 at 144 Hz");
        assert_eq!(display_label(2560, 1440, 0), "2560 × 1440");
        assert_eq!(display_label(0, 0, 0), "Not reported");
    }
}
