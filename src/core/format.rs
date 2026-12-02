//! Display formats in the current language: sizes "612,4 MB" / "612.4 MB", speeds, durations "1:12", dates.

use crate::i18n::{self, Lang};

pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut unit = 0;
    while v >= 1024.0 && unit < UNITS.len() - 1 {
        v /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{n} B") } else { format!("{} {}", decimal(v, 1), UNITS[unit]) }
}

pub fn speed(bytes_per_sec: f64) -> String {
    format!("{}/s", bytes(bytes_per_sec.max(0.0) as u64))
}

pub fn duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// `dd/mm/yyyy`, or `yyyy-mm-dd` in English, for a unix timestamp (UTC).
pub fn date(unix: u64) -> String {
    date_in(i18n::lang(), unix)
}

fn date_in(lang: Lang, unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    if lang == Lang::En { format!("{y}-{m:02}-{d:02}") } else { format!("{d:02}/{m:02}/{y}") }
}

fn decimal(v: f64, places: usize) -> String {
    decimal_in(i18n::lang(), v, places)
}

fn decimal_in(lang: Lang, v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    if lang == Lang::En { s } else { s.replace('.', ",") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_use_comma_and_binary_units() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1536), "1,5 KB");
        assert_eq!(bytes(642_150_000), "612,4 MB");
        assert_eq!(bytes(2_254_857_830), "2,1 GB");
    }

    #[test]
    fn speed_and_duration() {
        assert_eq!(speed(6_396_314.0), "6,1 MB/s");
        assert_eq!(speed(-1.0), "0 B/s");
        assert_eq!(duration(72), "1:12");
        assert_eq!(duration(5), "0:05");
        assert_eq!(duration(3723), "1:02:03");
    }

    #[test]
    fn dates() {
        assert_eq!(date(0), "01/01/1970");
        assert_eq!(date(1_796_083_200), "01/12/2026");
        assert_eq!(date(951_782_400), "29/02/2000");
    }

    #[test]
    fn english_uses_a_point_and_iso_dates() {
        assert_eq!(decimal_in(Lang::En, 612.44, 1), "612.4");
        assert_eq!(decimal_in(Lang::Es, 612.44, 1), "612,4");
        assert_eq!(date_in(Lang::En, 1_796_083_200), "2026-12-01");
    }
}
