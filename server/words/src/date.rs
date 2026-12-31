//! Dates as the app writes them (Figma P0.22: "3 Dec 2026", "Wed 9 Dec 2026"), in
//! each language, with Western digits everywhere. Arabic uses the month names said in
//! Algeria (جانفي, فيفري, ...), as in the design. Days arrive already in Algeria time
//! (the database turns `timestamptz` into a day there).

use crate::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

const EN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const FR_MONTHS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];
const AR_MONTHS: [&str; 12] = [
    "جانفي",
    "فيفري",
    "مارس",
    "أفريل",
    "ماي",
    "جوان",
    "جويلية",
    "أوت",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];
// Monday first.
const EN_DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const FR_DAYS: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const AR_DAYS: [&str; 7] = [
    "الاثنين",
    "الثلاثاء",
    "الأربعاء",
    "الخميس",
    "الجمعة",
    "السبت",
    "الأحد",
];

impl Day {
    /// `2026-12-09`, or the start of a longer ISO text (`2026-12-09T10:00:00Z`).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.get(..10)?;
        let mut it = s.split('-');
        let year = it.next()?.parse().ok()?;
        let month: u8 = it.next()?.parse().ok()?;
        let day: u8 = it.next()?.parse().ok()?;
        ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some(Self { year, month, day })
    }

    /// 0 = Monday … 6 = Sunday (Sakamoto's method).
    pub fn weekday(self) -> usize {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = self.year;
        if self.month < 3 {
            y -= 1;
        }
        let sunday_first =
            (y + y / 4 - y / 100 + y / 400 + T[self.month as usize - 1] + self.day as i32) % 7;
        ((sunday_first + 6) % 7) as usize
    }

    /// "3 Dec 2026", "3 déc. 2026", "3 ديسمبر 2026".
    pub fn format(self, lang: Lang) -> String {
        let m = self.month as usize - 1;
        let month = match lang {
            Lang::En => EN_MONTHS[m],
            Lang::Fr => FR_MONTHS[m],
            Lang::Ar => AR_MONTHS[m],
        };
        format!("{} {month} {}", self.day, self.year)
    }

    /// "Wed 9 Dec 2026", "mer. 9 déc. 2026", "الأربعاء 9 ديسمبر 2026".
    pub fn format_with_weekday(self, lang: Lang) -> String {
        let w = self.weekday();
        let day = match lang {
            Lang::En => EN_DAYS[w],
            Lang::Fr => FR_DAYS[w],
            Lang::Ar => AR_DAYS[w],
        };
        format!("{day} {}", self.format(lang))
    }

    /// "Sun 7 Dec", "dim. 7 déc.", "الأحد 7 ديسمبر": a day of this year (P0.44 "Uploaded").
    pub fn short_with_weekday(self, lang: Lang) -> String {
        let full = self.format_with_weekday(lang);
        full.strip_suffix(&format!(" {}", self.year))
            .unwrap_or(&full)
            .to_string()
    }

    /// "October 2025", "octobre 2025", "أكتوبر 2025" (P0.30 "Member since").
    pub fn month_year(self, lang: Lang) -> String {
        let m = self.month as usize - 1;
        let month = match lang {
            Lang::En => EN_LONG_MONTHS[m],
            Lang::Fr => FR_LONG_MONTHS[m],
            Lang::Ar => AR_MONTHS[m],
        };
        format!("{month} {}", self.year)
    }

    /// "Dec 2026", "déc. 2026", "ديسمبر 2026".
    pub fn short_month_year(self, lang: Lang) -> String {
        let full = self.format(lang);
        full.split_once(' ')
            .map_or(full.clone(), |(_, rest)| rest.to_string())
    }
}

const EN_LONG_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const FR_LONG_MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

impl Day {
    /// `2026-12-13`, as the database takes it.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Days from 1970-01-01 (Howard Hinnant's civil algorithms, and back in `add_days`).
    fn number(self) -> i64 {
        let (y, m, d) = (
            i64::from(self.year) - i64::from(self.month <= 2),
            i64::from(self.month),
            i64::from(self.day),
        );
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe
    }

    /// How many days after `other` this is (negative when before).
    pub fn days_since(self, other: Self) -> i32 {
        (self.number() - other.number()) as i32
    }

    /// The day `n` days later (earlier when negative).
    pub fn add_days(self, n: i32) -> Self {
        let z = self.number() + i64::from(n);
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// The first day of the month after (or before, with -1) this one's.
    pub fn month_shift(self, by: i32) -> Self {
        let m = self.year * 12 + i32::from(self.month) - 1 + by;
        Self {
            year: m.div_euclid(12),
            month: (m.rem_euclid(12) + 1) as u8,
            day: 1,
        }
    }
}

/// How many days a month has.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// A calendar's column heads: the week starts on Saturday (abdallah, 17 Dec).
pub fn week_heads(lang: Lang) -> [&'static str; 7] {
    match lang {
        Lang::En => ["Sat", "Sun", "Mon", "Tue", "Wed", "Thu", "Fri"],
        Lang::Fr => ["Sam.", "Dim.", "Lun.", "Mar.", "Mer.", "Jeu.", "Ven."],
        Lang::Ar => [
            "السبت",
            "الأحد",
            "الإثنين",
            "الثلاثاء",
            "الأربعاء",
            "الخميس",
            "الجمعة",
        ],
    }
}

/// "December", "Décembre", "ديسمبر": a month by itself, in a calendar. 1 is January.
pub fn month_name(month: u8, lang: Lang) -> String {
    let m = usize::from(month.clamp(1, 12)) - 1;
    let name = match lang {
        Lang::En => EN_LONG_MONTHS[m],
        Lang::Fr => FR_LONG_MONTHS[m],
        Lang::Ar => AR_MONTHS[m],
    };
    let mut c = name.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn days_add_across_months_and_years() {
        let d = Day::parse("2026-12-30").unwrap();
        assert_eq!(d.add_days(3).iso(), "2027-01-02");
        assert_eq!(d.add_days(-30).iso(), "2026-11-30");
        assert_eq!(d.add_days(3).days_since(d), 3);
        assert_eq!(Day::parse("2024-02-28").unwrap().days_since(d), -1036);
        assert_eq!(
            Day::parse("2028-02-28").unwrap().add_days(1).iso(),
            "2028-02-29"
        );
        assert_eq!(d.add_days(0), d);
    }

    use super::*;

    #[test]
    fn writes_the_figma_dates() {
        let d = Day::parse("2026-12-09").unwrap();
        assert_eq!(d.format_with_weekday(Lang::En), "Wed 9 Dec 2026");
        assert_eq!(d.format_with_weekday(Lang::Fr), "mer. 9 déc. 2026");
        assert_eq!(d.format_with_weekday(Lang::Ar), "الأربعاء 9 ديسمبر 2026");
        let j = Day::parse("2027-01-03T08:00:00Z").unwrap();
        assert_eq!(j.format(Lang::En), "3 Jan 2027");
        assert_eq!(j.format(Lang::Fr), "3 janv. 2027");
        assert_eq!(j.format(Lang::Ar), "3 جانفي 2027");
    }

    #[test]
    fn writes_month_and_year() {
        let d = Day::parse("2025-10-01").unwrap();
        assert_eq!(d.month_year(Lang::En), "October 2025");
        assert_eq!(d.month_year(Lang::Fr), "octobre 2025");
        assert_eq!(d.month_year(Lang::Ar), "أكتوبر 2025");
    }

    #[test]
    fn knows_the_weekday() {
        assert_eq!(Day::parse("2026-12-12").unwrap().weekday(), 5); // Saturday
        assert_eq!(Day::parse("2024-02-29").unwrap().weekday(), 3); // Thursday
        assert_eq!(Day::parse("2000-01-01").unwrap().weekday(), 5); // Saturday
    }

    #[test]
    fn refuses_what_is_not_a_date() {
        assert_eq!(Day::parse("2026-13-01"), None);
        assert_eq!(Day::parse("soon"), None);
    }

    #[test]
    fn months_shift_and_have_their_days() {
        let d = Day::parse("2026-12-13").unwrap();
        assert_eq!(d.iso(), "2026-12-13");
        assert_eq!(d.month_shift(1).iso(), "2027-01-01");
        assert_eq!(d.month_shift(-12).iso(), "2025-12-01");
        assert_eq!(days_in_month(2028, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(month_name(12, Lang::Fr), "Décembre");
        assert_eq!(month_name(1, Lang::Ar), "جانفي");
    }
}
