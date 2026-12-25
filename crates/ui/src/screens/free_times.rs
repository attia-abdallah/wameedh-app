//! The reckoning behind Who's free (P7.11): when everyone, or nearly, is free over some days,
//! and how many are in each part of a week.

use std::collections::BTreeMap;
use wameedh_core::date::Day;
use wameedh_supa::availability::{Busy, BusyTimes};

use crate::screens::timetables::minutes;

/// The hours looked at: 8:00 to 20:00.
pub const OPEN: i32 = 8 * 60;
pub const CLOSE: i32 = 20 * 60;

/// A time some or all are free, and what the others have then.
#[derive(Debug, Clone, PartialEq)]
pub struct Common {
    pub day: Day,
    pub from: i32,
    pub to: i32,
    pub missing: Vec<Busy>,
}

type Spans = Vec<(i32, i32)>;

/// What is left of a stretch once these are taken out.
fn gaps(from: i32, to: i32, mut busy: Spans) -> Spans {
    busy.sort_unstable();
    let mut left = Vec::new();
    let mut at = from;
    for (a, b) in busy {
        if a > at {
            left.push((at, a.min(to)));
        }
        at = at.max(b);
        if at >= to {
            break;
        }
    }
    if at < to {
        left.push((at, to));
    }
    left
}

fn span(b: &Busy) -> (i32, i32) {
    (minutes(&b.from), minutes(&b.to))
}

/// What of theirs is in the way between these, one for each person.
fn in_the_way<'a>(its: &[&'a Busy], from: i32, to: i32) -> Vec<&'a Busy> {
    let mut all: Vec<&Busy> = Vec::new();
    for b in its {
        let (a, z) = span(b);
        if a < to && z > from && !all.iter().any(|x| x.person == b.person) {
            all.push(b);
        }
    }
    all
}

/// Every stretch of at least `long` minutes when all of them are free; then those one of them
/// misses; or, when there are neither, the few times the fewest miss. `now` ends what is past.
pub fn common(
    times: &BusyTimes,
    people: usize,
    days: &[Day],
    now: (Day, i32),
    long: i32,
) -> (Vec<Common>, Vec<Common>) {
    let mut by_day: BTreeMap<&str, Vec<&Busy>> = BTreeMap::new();
    for b in &times.busy {
        by_day.entry(&b.day).or_default().push(b);
    }
    let (mut all, mut most, mut few) = (Vec::new(), Vec::new(), Vec::new());
    for &day in days {
        let open = if day == now.0 {
            OPEN.max((now.1 + 4) / 5 * 5)
        } else {
            OPEN
        };
        if open >= CLOSE {
            continue;
        }
        let its = by_day.get(day.iso().as_str()).cloned().unwrap_or_default();
        let fits = |s: &(i32, i32)| s.1 - s.0 >= long;
        let whole: Spans = gaps(open, CLOSE, its.iter().map(|b| span(b)).collect())
            .into_iter()
            .filter(fits)
            .collect();
        let mut one: Vec<Common> = Vec::new();
        let mut asked: Vec<&str> = its.iter().map(|b| b.person.as_str()).collect();
        asked.sort_unstable();
        asked.dedup();
        if people > 1 {
            for p in asked {
                let others = its.iter().filter(|b| b.person != p).map(|b| span(b));
                for (a, z) in gaps(open, CLOSE, others.collect()) {
                    for (from, to) in gaps(a, z, whole.clone()).into_iter().filter(fits) {
                        let missing = in_the_way(&its, from, to);
                        if !missing.is_empty() {
                            let missing = missing.into_iter().cloned().collect();
                            one.push(Common {
                                day,
                                from,
                                to,
                                missing,
                            });
                        }
                    }
                }
            }
        }
        one.sort_by_key(|c| (c.from, c.to));
        most.extend(one);
        all.extend(whole.into_iter().map(|(from, to)| Common {
            day,
            from,
            to,
            missing: Vec::new(),
        }));
        let mut from = (open + 29) / 30 * 30;
        while from + long <= CLOSE {
            let missing = in_the_way(&its, from, from + long);
            if missing.len() < people {
                few.push(Common {
                    day,
                    from,
                    to: from + long,
                    missing: missing.into_iter().cloned().collect(),
                });
            }
            from += 30;
        }
    }
    if all.is_empty() && most.is_empty() {
        few.sort_by_key(|c| c.missing.len());
        // One for each set of people a day misses: the next half hour says nothing new.
        let mut said: Vec<(Day, Vec<String>)> = Vec::new();
        for c in few {
            let who: Vec<_> = c.missing.iter().map(|b| b.person.clone()).collect();
            if most.len() < 5 && !said.contains(&(c.day, who.clone())) {
                said.push((c.day, who));
                most.push(c);
            }
        }
    }
    (all, most)
}

/// Who has something between these on that day.
pub fn away_then(times: &BusyTimes, day: Day, from: i32, to: i32) -> Vec<&Busy> {
    let iso = day.iso();
    let its: Vec<_> = times.busy.iter().filter(|b| b.day == iso).collect();
    in_the_way(&its, from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        Day::parse(s).expect("a day")
    }
    fn busy(person: &str, day: &str, from: &str, to: &str) -> Busy {
        Busy {
            person: person.into(),
            day: day.into(),
            from: from.into(),
            to: to.into(),
            ..Busy::default()
        }
    }
    fn said(all: &[Common]) -> Vec<String> {
        all.iter()
            .map(|c| {
                let who: String = c.missing.iter().map(|b| b.person.as_str()).collect();
                format!("{} {}-{} {who}", c.day.day, c.from, c.to)
            })
            .collect()
    }

    const PAST: &str = "2026-12-01";

    #[test]
    fn everyone_then_all_but_one() {
        let t = BusyTimes {
            busy: vec![
                busy("a", "2026-12-13", "08:00", "11:10"),
                busy("b", "2026-12-13", "09:00", "10:00"),
                busy("c", "2026-12-13", "11:00", "13:00"),
            ],
            ..BusyTimes::default()
        };
        let (all, most) = common(&t, 3, &[d("2026-12-13")], (d(PAST), 0), 90);
        assert_eq!(said(&all), ["13 780-1200 "]);
        // c misses 11:10 to 13:00; a alone misses 8 to 9, which is too short.
        assert_eq!(said(&most), ["13 670-780 c"]);
    }

    #[test]
    fn a_free_day_is_whole_and_today_starts_now() {
        let t = BusyTimes::default();
        let days = [d("2026-12-13"), d("2026-12-14")];
        let (all, most) = common(&t, 2, &days, (days[0], 14 * 60 + 2), 60);
        assert_eq!(said(&all), ["13 845-1200 ", "14 480-1200 "]);
        assert!(most.is_empty());
        // Late in the evening nothing is left of today.
        assert_eq!(common(&t, 2, &days[..1], (days[0], 1190), 60).0, []);
    }

    #[test]
    fn the_closest_when_nobody_agrees() {
        let t = BusyTimes {
            busy: vec![
                busy("a", "2026-12-13", "08:00", "20:00"),
                busy("b", "2026-12-13", "08:00", "20:00"),
                busy("c", "2026-12-13", "08:00", "12:00"),
            ],
            ..BusyTimes::default()
        };
        let (all, most) = common(&t, 3, &[d("2026-12-13")], (d(PAST), 0), 60);
        assert!(all.is_empty());
        assert_eq!(said(&most), ["13 720-780 ab"]);
        // Nobody at all isn't a time.
        assert_eq!(common(&t, 2, &[d("2026-12-13")], (d(PAST), 0), 1000).1, []);
    }

    #[test]
    fn an_hour_misses_each_person_once() {
        let t = BusyTimes {
            busy: vec![
                busy("a", "2026-12-15", "14:00", "14:30"),
                busy("a", "2026-12-15", "15:00", "15:30"),
                busy("b", "2026-12-15", "16:00", "17:00"),
            ],
            ..BusyTimes::default()
        };
        assert_eq!(away_then(&t, d("2026-12-15"), 14 * 60, 16 * 60).len(), 1);
    }
}
