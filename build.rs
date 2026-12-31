use std::{env, time::{SystemTime, UNIX_EPOCH}};

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

fn format_date(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}.{month:02}.{day:02}")
}

fn parse_date(value: &str) -> Option<(i64, i64, i64)> {
    if value.len() != 10 || !value.is_ascii() {
        return None;
    }
    let bytes = value.as_bytes();
    if bytes[4] != b'.' || bytes[7] != b'.' {
        return None;
    }
    if bytes.iter().enumerate().any(|(index, byte)| {
        index != 4 && index != 7 && !byte.is_ascii_digit()
    }) {
        return None;
    }

    let year = value[0..4].parse().ok()?;
    let month = value[5..7].parse().ok()?;
    let day = value[8..10].parse().ok()?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day < 1 || day > max_day {
        return None;
    }
    Some((year, month, day))
}

fn current_utc_date() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock must be after the Unix epoch")
        .as_secs();
    format_date((seconds / 86_400) as i64)
}

fn main() {
    println!("cargo:rerun-if-env-changed=TUXLOOP_BUILD_DATE");
    println!("cargo:rerun-if-changed=build.rs");

    // CI pins this value to the runner's UTC date, including with cached targets.
    let date = env::var("TUXLOOP_BUILD_DATE").unwrap_or_else(|_| current_utc_date());
    if parse_date(&date).is_none() {
        panic!("TUXLOOP_BUILD_DATE must be a valid date in YYYY.MM.DD format, got {:?}", date);
    }
    println!("cargo:rustc-env=TUXLOOP_BUILD_DATE={date}");
}

#[cfg(test)]
mod tests {
    use super::{format_date, parse_date};

    #[test]
    fn formats_epoch_and_leap_days() {
        assert_eq!(format_date(-1), "1969.12.31");
        assert_eq!(format_date(0), "1970.01.01");
        assert_eq!(format_date(11_016), "2000.02.29");
        assert_eq!(format_date(19_782), "2024.02.29");
    }

    #[test]
    fn validates_calendar_dates_and_shape() {
        assert!(parse_date("2024.02.29").is_some());
        assert!(parse_date("2026.12.31").is_some());
        assert!(parse_date("2026.02.29").is_none());
        assert!(parse_date("2026.13.01").is_none());
        assert!(parse_date("2026.12.32").is_none());
        assert!(parse_date("2026.1.01").is_none());
        assert!(parse_date("2026.12.31x").is_none());
    }
}
