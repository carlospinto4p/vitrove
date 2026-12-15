//! Log lines on stderr, each with the time (UTC) and a level:
//! `2026-11-22 16:05:09Z WARN vitrove: could not show a notification: …`.

use std::time::{SystemTime, UNIX_EPOCH};

/// Something that happened as expected but is worth a line.
pub fn info(message: &str) {
    write("INFO", message);
}

/// Something that failed and was carried on from.
pub fn warn(message: &str) {
    write("WARN", message);
}

fn write(level: &str, message: &str) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    eprintln!("{} {level} vitrove: {message}", utc(secs));
}

/// `secs` after the Unix epoch, as `2026-11-22 16:05:09Z`.
fn utc(secs: u64) -> String {
    let (days, time) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = date(days);
    let (hh, mm, ss) = (time / 3600, time / 60 % 60, time % 60);
    format!("{y:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02}Z")
}

/// The date `days` after 1970-01-01: Howard Hinnant's `civil_from_days`,
/// written from recall and checked by the tests against GNU `date`.
fn date(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_match_gnu_date() {
        // From `date -u -d @<secs> '+%Y-%m-%d %H:%M:%SZ'`, 2026-11-22: the
        // epoch, a leap day, today, and 2100's 28th of February (not a leap
        // year).
        for (secs, want) in [
            (0, "1970-01-01 00:00:00Z"),
            (951_782_400, "2000-02-29 00:00:00Z"),
            (1_795_363_509, "2026-11-22 16:05:09Z"),
            (4_107_542_399, "2100-02-28 23:59:59Z"),
        ] {
            assert_eq!(utc(secs), want, "{secs}");
        }
    }
}
