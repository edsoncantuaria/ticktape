use super::Lang;
use chrono::Datelike;

/// Formats a decimal number with locale-friendly separator.
pub fn format_number(lang: Lang, value: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, value);
    match lang {
        Lang::En => s,
        Lang::PtBr | Lang::Es => s.replace('.', ","),
    }
}

/// Formats cents as a currency-like decimal without symbol (neutral).
pub fn format_cents(lang: Lang, cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    let whole = abs / 100;
    let frac = abs % 100;
    let num = format!("{whole}.{frac:02}");
    let num = match lang {
        Lang::En => num,
        Lang::PtBr | Lang::Es => num.replace('.', ","),
    };
    format!("{sign}{num}")
}

pub fn weekday_short(lang: Lang, weekday: chrono::Weekday) -> &'static str {
    use chrono::Weekday::*;
    match (lang, weekday) {
        (Lang::En, Mon) => "Mon",
        (Lang::En, Tue) => "Tue",
        (Lang::En, Wed) => "Wed",
        (Lang::En, Thu) => "Thu",
        (Lang::En, Fri) => "Fri",
        (Lang::En, Sat) => "Sat",
        (Lang::En, Sun) => "Sun",
        (Lang::PtBr, Mon) => "seg",
        (Lang::PtBr, Tue) => "ter",
        (Lang::PtBr, Wed) => "qua",
        (Lang::PtBr, Thu) => "qui",
        (Lang::PtBr, Fri) => "sex",
        (Lang::PtBr, Sat) => "sáb",
        (Lang::PtBr, Sun) => "dom",
        (Lang::Es, Mon) => "lun",
        (Lang::Es, Tue) => "mar",
        (Lang::Es, Wed) => "mié",
        (Lang::Es, Thu) => "jue",
        (Lang::Es, Fri) => "vie",
        (Lang::Es, Sat) => "sáb",
        (Lang::Es, Sun) => "dom",
    }
}

pub fn month_short(lang: Lang, month: u32) -> &'static str {
    match (lang, month) {
        (Lang::En, 1) => "Jan",
        (Lang::En, 2) => "Feb",
        (Lang::En, 3) => "Mar",
        (Lang::En, 4) => "Apr",
        (Lang::En, 5) => "May",
        (Lang::En, 6) => "Jun",
        (Lang::En, 7) => "Jul",
        (Lang::En, 8) => "Aug",
        (Lang::En, 9) => "Sep",
        (Lang::En, 10) => "Oct",
        (Lang::En, 11) => "Nov",
        (Lang::En, 12) => "Dec",
        (Lang::PtBr, 1) => "jan",
        (Lang::PtBr, 2) => "fev",
        (Lang::PtBr, 3) => "mar",
        (Lang::PtBr, 4) => "abr",
        (Lang::PtBr, 5) => "mai",
        (Lang::PtBr, 6) => "jun",
        (Lang::PtBr, 7) => "jul",
        (Lang::PtBr, 8) => "ago",
        (Lang::PtBr, 9) => "set",
        (Lang::PtBr, 10) => "out",
        (Lang::PtBr, 11) => "nov",
        (Lang::PtBr, 12) => "dez",
        (Lang::Es, 1) => "ene",
        (Lang::Es, 2) => "feb",
        (Lang::Es, 3) => "mar",
        (Lang::Es, 4) => "abr",
        (Lang::Es, 5) => "may",
        (Lang::Es, 6) => "jun",
        (Lang::Es, 7) => "jul",
        (Lang::Es, 8) => "ago",
        (Lang::Es, 9) => "sep",
        (Lang::Es, 10) => "oct",
        (Lang::Es, 11) => "nov",
        (Lang::Es, 12) => "dic",
        _ => "---",
    }
}

/// Localized short date like "Dec 5" / "5 dez" / "5 dic".
pub fn format_day_month(lang: Lang, date: chrono::NaiveDate) -> String {
    let day = date.day();
    let month = month_short(lang, date.month());
    match lang {
        Lang::En => format!("{month} {day}"),
        Lang::PtBr | Lang::Es => format!("{day} {month}"),
    }
}

/// Localized weekday + day + month like "Fri, Dec 5" / "sex, 5 dez" / "vie, 5 dic".
pub fn format_weekday_day_month(lang: Lang, date: chrono::NaiveDate) -> String {
    let wd = weekday_short(lang, date.weekday());
    let dm = format_day_month(lang, date);
    format!("{wd}, {dm}")
}

/// Localized week range like "Nov 30 – Dec 6, 2026" / "30 nov – 6 dez 2026".
pub fn format_week_range(lang: Lang, start: chrono::NaiveDate, end: chrono::NaiveDate) -> String {
    let s_day = start.day();
    let e_day = end.day();
    let s_month = month_short(lang, start.month());
    let e_month = month_short(lang, end.month());
    let s_year = start.year();
    let e_year = end.year();
    match lang {
        Lang::En => {
            if s_year == e_year {
                if start.month() == end.month() {
                    format!("{s_month} {s_day} – {e_day}, {e_year}")
                } else {
                    format!("{s_month} {s_day} – {e_month} {e_day}, {e_year}")
                }
            } else {
                format!("{s_month} {s_day}, {s_year} – {e_month} {e_day}, {e_year}")
            }
        }
        Lang::PtBr | Lang::Es => {
            if s_year == e_year {
                if start.month() == end.month() {
                    format!("{s_day} – {e_day} {e_month} {e_year}")
                } else {
                    format!("{s_day} {s_month} – {e_day} {e_month} {e_year}")
                }
            } else {
                format!("{s_day} {s_month} {s_year} – {e_day} {e_month} {e_year}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, Weekday};

    #[test]
    fn weekday_month_parity_all_langs() {
        let days = [
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ];
        for lang in Lang::all() {
            for d in days {
                let s = weekday_short(lang, d);
                assert!(!s.is_empty(), "{:?} {:?}", lang, d);
            }
            for m in 1..=12 {
                let s = month_short(lang, m);
                assert!(!s.is_empty() && s != "---", "{:?} {}", lang, m);
            }
        }
    }

    #[test]
    fn format_weekday_day_month_examples() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap(); // Saturday? 2026-12-05 is a Saturday
        // The user examples: en: Fri, Dec 5; pt-BR: sex, 5 dez; es: vie, 5 dic
        let fri = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        assert_eq!(weekday_short(Lang::En, Weekday::Fri), "Fri");
        assert_eq!(weekday_short(Lang::PtBr, Weekday::Fri), "sex");
        assert_eq!(weekday_short(Lang::Es, Weekday::Fri), "vie");
        assert_eq!(format_weekday_day_month(Lang::En, fri), "Fri, Dec 4");
        // user-given examples (Dec 5)
        let dec5 = NaiveDate::from_ymd_opt(2025, 12, 5).unwrap();
        assert_eq!(format_weekday_day_month(Lang::En, dec5), "Fri, Dec 5");
        assert_eq!(format_weekday_day_month(Lang::PtBr, dec5), "sex, 5 dez");
        assert_eq!(format_weekday_day_month(Lang::Es, dec5), "vie, 5 dic");
        // ensure Saturday also localizes
        let sat = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        assert_eq!(format_weekday_day_month(Lang::PtBr, sat), "sáb, 5 dez");
        let _ = d;
    }

    #[test]
    fn format_week_range_localized() {
        let start = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        assert_eq!(
            format_week_range(Lang::PtBr, start, end),
            "30 nov – 6 dez 2026"
        );
        assert_eq!(
            format_week_range(Lang::Es, start, end),
            "30 nov – 6 dic 2026"
        );
        let en = format_week_range(Lang::En, start, end);
        assert!(en.contains("Nov") && en.contains("Dec") && en.contains("2026"));
        assert!(!en.contains("2026-"));
    }
}
