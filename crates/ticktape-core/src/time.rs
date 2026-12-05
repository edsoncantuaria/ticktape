use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};
use chrono_tz::Tz;

use crate::error::{CoreError, Result};
use crate::model::WeekStart;

pub fn parse_tz(name: &str) -> Result<Tz> {
    name.parse::<Tz>()
        .map_err(|_| CoreError::Invalid(format!("unknown timezone: {name}")))
}

pub fn to_local(dt: DateTime<Utc>, tz: Tz) -> DateTime<Tz> {
    dt.with_timezone(&tz)
}

pub fn local_date(dt: DateTime<Utc>, tz: Tz) -> NaiveDate {
    to_local(dt, tz).date_naive()
}

/// Start of local day as UTC instant. Handles DST gaps by picking the first
/// valid local time at or after midnight.
pub fn start_of_local_day(date: NaiveDate, tz: Tz) -> Result<DateTime<Utc>> {
    local_naive_to_utc(date.and_time(NaiveTime::MIN), tz)
}

/// End-exclusive start of next local day.
pub fn start_of_next_local_day(date: NaiveDate, tz: Tz) -> Result<DateTime<Utc>> {
    let next = date
        .succ_opt()
        .ok_or_else(|| CoreError::Time("date overflow".into()))?;
    start_of_local_day(next, tz)
}

/// Converts a local naive datetime to UTC, resolving DST ambiguity/gaps.
/// - Fold/gap: prefer the earliest valid instant at or after the requested time.
pub fn local_naive_to_utc(local: chrono::NaiveDateTime, tz: Tz) -> Result<DateTime<Utc>> {
    use chrono::LocalResult;
    match tz.from_local_datetime(&local) {
        LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
        LocalResult::Ambiguous(earliest, _latest) => Ok(earliest.with_timezone(&Utc)),
        LocalResult::None => {
            // Spring-forward gap: advance minute by minute up to 3 hours to find a valid time.
            let mut cur = local;
            for _ in 0..180 {
                cur += Duration::minutes(1);
                match tz.from_local_datetime(&cur) {
                    LocalResult::Single(dt) => return Ok(dt.with_timezone(&Utc)),
                    LocalResult::Ambiguous(earliest, _) => {
                        return Ok(earliest.with_timezone(&Utc));
                    }
                    LocalResult::None => {}
                }
            }
            Err(CoreError::Time(format!(
                "local time does not exist in timezone: {local}"
            )))
        }
    }
}

pub fn week_start_date(date: NaiveDate, week_start: WeekStart) -> NaiveDate {
    let weekday = date.weekday();
    let days_from_start: i64 = match week_start {
        WeekStart::Monday => i64::from(weekday.num_days_from_monday()),
        WeekStart::Sunday => i64::from(weekday.num_days_from_sunday()),
    };
    date - Duration::days(days_from_start)
}

pub fn week_range(date: NaiveDate, week_start: WeekStart) -> (NaiveDate, NaiveDate) {
    let start = week_start_date(date, week_start);
    let end = start + Duration::days(6);
    (start, end)
}

pub fn previous_week_range(date: NaiveDate, week_start: WeekStart) -> (NaiveDate, NaiveDate) {
    let (start, end) = week_range(date, week_start);
    (start - Duration::days(7), end - Duration::days(7))
}

pub fn format_hms(secs: i64) -> String {
    let secs = secs.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn format_hm(secs: i64) -> String {
    let secs = secs.max(0);
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    format!("{h:02}:{m:02}")
}

pub fn parse_hhmm(s: &str) -> Option<NaiveTime> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    match parts.as_slice() {
        [h, m] => {
            let h: u32 = h.parse().ok()?;
            let m: u32 = m.parse().ok()?;
            NaiveTime::from_hms_opt(h, m, 0)
        }
        [h, m, sec] => {
            let h: u32 = h.parse().ok()?;
            let m: u32 = m.parse().ok()?;
            let sec: u32 = sec.parse().ok()?;
            NaiveTime::from_hms_opt(h, m, sec)
        }
        _ => None,
    }
}

pub fn weekday_short_en(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

/// Seconds of [start, end) that fall within the local day `date` in `tz`.
/// Uses local day boundaries so DST transitions are handled correctly.
pub fn seconds_in_local_day(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    date: NaiveDate,
    tz: Tz,
) -> Result<i64> {
    if end <= start {
        return Ok(0);
    }
    let day_start = start_of_local_day(date, tz)?;
    let day_end = start_of_next_local_day(date, tz)?;
    let s = start.max(day_start);
    let e = end.min(day_end);
    if e <= s {
        Ok(0)
    } else {
        Ok((e - s).num_seconds())
    }
}

/// Splits [start, end) into per-local-day segments (date, seconds).
pub fn split_by_local_days(
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    tz: Tz,
) -> Result<Vec<(NaiveDate, i64)>> {
    if end <= start {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut day = local_date(start, tz);
    let last_day = local_date(end - Duration::nanoseconds(1), tz);
    loop {
        let secs = seconds_in_local_day(start, end, day, tz)?;
        if secs > 0 {
            out.push((day, secs));
        }
        if day >= last_day {
            break;
        }
        day = day
            .succ_opt()
            .ok_or_else(|| CoreError::Time("date overflow".into()))?;
        // safety guard
        if out.len() > 3660 {
            break;
        }
    }
    Ok(out)
}
