//! What a stock sheet would add, worked out before anything is (P9.10, R112, R113): its new
//! items, what goes to items that are there, and the rows with a problem. It only adds.

use std::collections::{HashMap, HashSet};

use wameedh_core::Lang;
use wameedh_supa::logistics::{Inventory, Item};
use wameedh_supa::stock_files::{NewCategory, StockRow};

use crate::i18n::t;
use crate::screens::search::plain;
use crate::shared::sheet::Table;

/// The most the database takes at once.
pub const ROWS: usize = 5000;
const MOST: u32 = 1_000_000;

/// The columns, in the template's order; the words that name them are the export's.
pub const COLUMNS: [&str; 6] = [
    "inv-code",
    "inv-name",
    "inv-category",
    "inv-how-many",
    "inv-description",
    "inv-photo",
];
const NAME: usize = 1;

/// A photo for an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Photo {
    /// One of the files that came with the sheet, by its place.
    File(usize),
    Link(String),
}

/// Something to know about a row that is added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    NewCategory(String),
    NoPhotoFile(String),
    /// The item keeps this name.
    KeepsName(String),
    FillsDescription,
    FillsPhoto,
    FillsBoth,
    /// It goes to the item of this row.
    WithRow(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRow {
    pub at: u32,
    pub code: String,
    pub name: String,
    pub category: String,
    pub n: u32,
    pub photo: Option<Photo>,
    pub notes: Vec<Note>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToRow {
    pub at: u32,
    /// In the file; empty when it has none.
    pub code: String,
    pub name: String,
    pub n: u32,
    /// The item it goes to.
    pub to: Item,
    /// The file's, when the item has none.
    pub photo: Option<Photo>,
    pub notes: Vec<Note>,
    /// No code and the same name: which one it is, is asked. The code it gets as a new item,
    /// once that was the answer.
    pub asks: Option<Option<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    NoName,
    NoNumber,
    NotANumber,
    /// 0 of something that is there, and has everything already.
    Nothing,
    /// The column, and the most letters it takes.
    TooLong(&'static str, u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutRow {
    pub at: u32,
    pub code: String,
    pub name: String,
    pub category: String,
    pub many: String,
    pub why: Why,
    /// As it was in the sheet, to download it.
    pub cells: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Check {
    pub heads: Vec<String>,
    pub new: Vec<NewRow>,
    pub to: Vec<ToRow>,
    pub out: Vec<OutRow>,
    /// What is sent: each item once, with its photo.
    pub send: Vec<(StockRow, Option<Photo>)>,
    pub categories: Vec<NewCategory>,
}

impl Check {
    /// How many rows are added.
    pub fn rows(&self) -> u32 {
        (self.new.len() + self.to.len()) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotASheet {
    NoName,
    TooMany,
}

/// Capitals, accents and spaces say nothing.
fn fold(s: &str) -> String {
    plain(s).split_whitespace().collect()
}

/// Other words people head the number's column with.
const HOW_MANY: [&str; 6] = ["quantity", "qty", "count", "combien", "nombre", "كم"];

/// Where each column is, by its name in any of the app's languages.
fn places(heads: &[String]) -> [Option<usize>; 6] {
    COLUMNS.map(|key| {
        let names = [Lang::En, Lang::Fr, Lang::Ar].map(|l| fold(&t(l, key, None)));
        let other = |h: &str| key == "inv-how-many" && HOW_MANY.contains(&h);
        heads.iter().position(|h| {
            let h = fold(h);
            names.contains(&h) || other(&h)
        })
    })
}

/// "5", "1 000", "5.0" as Excel may keep it, "٥".
fn number(s: &str) -> Option<u32> {
    let s: String = s
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            c => c,
        })
        .collect();
    let whole = match s.split_once(['.', ',']) {
        Some((w, rest)) if !rest.is_empty() && rest.bytes().all(|b| b == b'0') => {
            // "1,000" is a thousand, "5.0" and "5,00" are five.
            if s.contains(',') && rest.len() == 3 {
                format!("{w}{rest}")
            } else {
                w.to_string()
            }
        }
        _ => s,
    };
    let digits = !whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit());
    digits
        .then(|| whole.parse().ok())
        .flatten()
        .filter(|n| *n <= MOST)
}

/// The letters a new category's codes start with: its first three, or the nearest that are free.
fn letters(name: &str, taken: &HashSet<String>) -> String {
    let all: Vec<char> = plain(name)
        .to_uppercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let mut tries: Vec<String> = Vec::new();
    if let [a, b, rest @ ..] = &all[..] {
        tries.extend(rest.iter().map(|c| [*a, *b, *c].iter().collect()));
        tries.push([*a, *b].iter().collect());
        tries.extend((2..10).map(|n| format!("{a}{b}{n}")));
    }
    // A name in Arabic has none of them.
    tries.extend(std::iter::once("CAT".to_string()));
    tries.extend((2..1000).map(|n| format!("C{n}")));
    tries
        .into_iter()
        .find(|c| c.bytes().any(|b| b.is_ascii_uppercase()) && !taken.contains(c))
        .unwrap_or_default()
}

/// The next codes, past those there are and those the sheet gives.
struct Codes {
    used: HashSet<String>,
    last: HashMap<String, u32>,
}

impl Codes {
    fn new(inv: &Inventory, in_file: impl Iterator<Item = String>) -> Self {
        let used: HashSet<String> = inv
            .items
            .iter()
            .map(|i| i.code.to_uppercase())
            .chain(in_file)
            .collect();
        let mut last = HashMap::new();
        for c in &used {
            if let Some((l, n)) = c.rsplit_once('-')
                && n.len() <= 8
                && let Ok(n) = n.parse::<u32>()
            {
                let most = last.entry(l.to_string()).or_insert(0);
                *most = n.max(*most);
            }
        }
        Self { used, last }
    }
    fn next(&mut self, letters: &str) -> String {
        let n = self.last.entry(letters.to_string()).or_insert(0);
        loop {
            *n += 1;
            let code = format!("{letters}-{n:03}");
            if self.used.insert(code.clone()) {
                return code;
            }
        }
    }
}

/// The photo a row names, or the one named after its code.
fn photo_of(said: &str, code: &str, photos: &[String]) -> (Option<Photo>, Option<Note>) {
    let find = |name: &str| {
        let name = name
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(name)
            .to_lowercase();
        let bare = |p: &str| p.rsplit_once('.').map_or(p, |(b, _)| b).to_lowercase();
        photos
            .iter()
            .position(|p| p.to_lowercase() == name)
            .or_else(|| photos.iter().position(|p| bare(p) == name))
    };
    if said.starts_with("http://") || said.starts_with("https://") {
        return (Some(Photo::Link(said.to_string())), None);
    }
    let by_code = || (!code.is_empty()).then(|| find(code)).flatten();
    if said.is_empty() {
        return (by_code().map(Photo::File), None);
    }
    match find(said).or_else(by_code) {
        Some(i) => (Some(Photo::File(i)), None),
        None => (None, Some(Note::NoPhotoFile(said.to_string()))),
    }
}

/// What `table` adds to `inv`. `photos` are the names of the files that came with it, `apart`
/// the rows that are a new item though one has the same name.
pub fn check(
    inv: &Inventory,
    table: &Table,
    photos: &[String],
    apart: &HashSet<u32>,
) -> Result<Check, NotASheet> {
    let mut lines = table.iter();
    let heads = lines.next().map(|l| l.1.clone()).unwrap_or_default();
    let at = places(&heads);
    if at[NAME].is_none() {
        return Err(NotASheet::NoName);
    }
    let rows: Vec<(u32, &Vec<String>, [String; 6])> = lines
        .map(|(n, cells)| {
            let cell = |i: Option<usize>| i.and_then(|i| cells.get(i)).cloned().unwrap_or_default();
            (*n, cells, at.map(cell))
        })
        .filter(|(_, _, r)| r.iter().any(|c| !c.is_empty()))
        .collect();
    if rows.len() > ROWS {
        return Err(NotASheet::TooMany);
    }

    let by_code: HashMap<String, &Item> = inv
        .items
        .iter()
        .map(|i| (i.code.to_uppercase(), i))
        .collect();
    let by_name: HashMap<String, &Item> =
        inv.items.iter().rev().map(|i| (fold(&i.name), i)).collect();
    let mut codes = Codes::new(inv, rows.iter().map(|r| r.2[0].to_uppercase()));
    // By name and by letters; the sheet's own join them.
    let mut known: HashMap<String, (String, String)> = HashMap::new();
    for c in &inv.categories {
        known.insert(fold(&c.code), (c.code.clone(), c.name.clone()));
    }
    for c in &inv.categories {
        known.insert(fold(&c.name), (c.code.clone(), c.name.clone()));
    }
    let mut taken: HashSet<String> = inv.categories.iter().map(|c| c.code.clone()).collect();

    let mut got = Check {
        heads: heads.clone(),
        ..Default::default()
    };
    // Where each item is in `send`: by its id, or by its new code; and the sheet's new names.
    let mut sent: HashMap<String, usize> = HashMap::new();
    let mut made: HashMap<String, usize> = HashMap::new();
    let mut rows_of: Vec<u32> = Vec::new();

    for (n, cells, row) in rows {
        let [code, name, category, many, description, photo] = row;
        let code = code.to_uppercase();
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let there = by_code.get(&code).copied().filter(|_| !code.is_empty());
        let count = number(&many);
        let long = [
            ("inv-code", &code, 24),
            ("inv-name", &name, 120),
            ("inv-category", &category, 60),
            ("inv-description", &description, 2000),
        ]
        .into_iter()
        .find(|(_, s, most)| s.chars().count() > *most as usize);
        let same = by_name.get(&fold(&name)).copied();
        let new = there.is_none() && (!code.is_empty() || same.is_none());
        let (picture, no_file) = photo_of(&photo, &code, photos);
        // Its own, else what the same item was given further up.
        let to = there.or(same.filter(|_| code.is_empty()));
        let fills = to.map(|i| {
            let words = i.description.as_deref().unwrap_or("").trim().is_empty();
            (
                words && !description.is_empty(),
                i.photo.is_none() && picture.is_some(),
            )
        });
        let why = if name.is_empty() && there.is_none() {
            Some(Why::NoName)
        } else if many.is_empty() {
            Some(Why::NoNumber)
        } else if count.is_none() {
            Some(Why::NotANumber)
        } else if let Some((key, _, most)) = long {
            Some(Why::TooLong(key, most))
        } else if count == Some(0) && fills == Some((false, false)) && !apart.contains(&n) {
            Some(Why::Nothing)
        } else {
            None
        };
        if let Some(why) = why {
            got.out.push(OutRow {
                at: n,
                code,
                name,
                category,
                many,
                why,
                cells: cells.clone(),
            });
            continue;
        }
        let count = count.unwrap_or_default();

        // To an item that is there.
        if let Some(to) = to
            && !(there.is_none() && apart.contains(&n))
        {
            let (words, image) = fills.unwrap_or_default();
            let mut notes = Vec::new();
            if there.is_some() && !name.is_empty() && fold(&name) != fold(&to.name) {
                notes.push(Note::KeepsName(to.name.clone()));
            }
            match (words, image) {
                (true, true) => notes.push(Note::FillsBoth),
                (true, false) => notes.push(Note::FillsDescription),
                (false, true) => notes.push(Note::FillsPhoto),
                _ => {}
            }
            if to.photo.is_none() {
                notes.extend(no_file);
            }
            let photo = picture.filter(|_| image);
            match sent.get(&to.id) {
                Some(&i) => add(&mut got.send[i], count, &description, photo.clone()),
                None => {
                    sent.insert(to.id.clone(), got.send.len());
                    rows_of.push(n);
                    got.send.push((
                        StockRow {
                            item: Some(to.id.clone()),
                            code: to.code.clone(),
                            name: to.name.clone(),
                            category: None,
                            n: count,
                            description,
                        },
                        photo.clone(),
                    ));
                }
            }
            got.to.push(ToRow {
                at: n,
                asks: there.is_none().then_some(None),
                code,
                name,
                n: count,
                to: to.clone(),
                photo,
                notes,
            });
            continue;
        }

        // A new one, or one the sheet had further up: the same code, or the same name without one.
        let mut notes = Vec::new();
        let before = if code.is_empty() {
            made.get(&fold(&name)).filter(|_| new).copied()
        } else {
            sent.get(&code).copied()
        };
        if let Some(i) = before {
            notes.push(Note::WithRow(rows_of[i]));
            notes.extend(no_file);
            add(&mut got.send[i], count, &description, picture.clone());
            let of = &got.send[i].0;
            got.new.push(NewRow {
                at: n,
                code: of.code.clone(),
                name,
                category: of
                    .category
                    .as_ref()
                    .and_then(|c| known.get(&fold(c)))
                    .map(|c| c.1.clone())
                    .unwrap_or_default(),
                n: count,
                photo: picture,
                notes,
            });
            continue;
        }
        // Its category: by its name or its letters, else what its code starts with.
        let mut said = known.get(&fold(&category)).cloned();
        if category.is_empty() {
            said = code
                .rsplit_once('-')
                .and_then(|(l, _)| known.get(&fold(l)))
                .filter(|c| code.starts_with(&c.0))
                .cloned();
        } else if said.is_none() {
            let of = letters(&category, &taken);
            taken.insert(of.clone());
            said = Some((of.clone(), category.clone()));
            known.insert(fold(&category), (of.clone(), category.clone()));
            known
                .entry(fold(&of))
                .or_insert((of.clone(), category.clone()));
            got.categories.push(NewCategory {
                code: of.clone(),
                name: category.clone(),
            });
            notes.push(Note::NewCategory(of));
        }
        notes.extend(no_file);
        let code = if code.is_empty() {
            codes.next(said.as_ref().map_or("ITM", |c| &c.0))
        } else {
            code
        };
        sent.insert(code.clone(), got.send.len());
        if new {
            made.entry(fold(&name)).or_insert(got.send.len());
        }
        rows_of.push(n);
        got.send.push((
            StockRow {
                item: None,
                code: code.clone(),
                name: name.clone(),
                category: said.as_ref().map(|c| c.0.clone()),
                n: count,
                description,
            },
            picture.clone(),
        ));
        match to.filter(|_| there.is_none()) {
            // It stays under the question it answers.
            Some(to) if !new => got.to.push(ToRow {
                at: n,
                asks: Some(Some(code)),
                code: String::new(),
                name,
                n: count,
                to: to.clone(),
                photo: picture,
                notes,
            }),
            _ => got.new.push(NewRow {
                at: n,
                code,
                name,
                category: said.map(|c| c.1).unwrap_or_default(),
                n: count,
                photo: picture,
                notes,
            }),
        }
    }
    Ok(got)
}

/// Another row of the same item: the counts together, and what was still empty.
fn add(to: &mut (StockRow, Option<Photo>), n: u32, description: &str, photo: Option<Photo>) {
    to.0.n = (to.0.n + n).min(MOST);
    if to.0.description.is_empty() {
        to.0.description = description.to_string();
    }
    if to.1.is_none() {
        to.1 = photo;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::Category;

    fn inventory() -> Inventory {
        let item =
            |id: &str, code: &str, name: &str, words: Option<&str>, photo: Option<&str>| Item {
                id: id.into(),
                code: code.into(),
                name: name.into(),
                total: 5,
                description: words.map(Into::into),
                photo: photo.map(Into::into),
                ..Default::default()
            };
        let category = |code: &str, name: &str| Category {
            id: code.to_lowercase(),
            code: code.into(),
            name: name.into(),
        };
        Inventory {
            edits: true,
            categories: vec![
                category("MCU", "Microcontrollers"),
                category("SEN", "Sensors"),
            ],
            items: vec![
                item("uno", "MCU-001", "Arduino Uno", Some("ATmega"), Some("p")),
                item("nano", "MCU-004", "Arduino Nano", None, None),
                item("sonar", "SEN-001", "Ultrasonic sensor", None, None),
            ],
            ..Default::default()
        }
    }
    fn table(heads: &str, rows: &[&str]) -> Table {
        std::iter::once(&heads)
            .chain(rows)
            .enumerate()
            .map(|(i, r)| {
                let cells = r.split('|').map(|c| c.trim().to_string()).collect();
                (i as u32 + 1, cells)
            })
            .collect()
    }
    const HEADS: &str = "Code|Name|Category|How many|Description|Photo";
    fn of(rows: &[&str], photos: &[&str], apart: &[u32]) -> Check {
        let photos: Vec<String> = photos.iter().map(|p| p.to_string()).collect();
        check(
            &inventory(),
            &table(HEADS, rows),
            &photos,
            &apart.iter().copied().collect(),
        )
        .unwrap()
    }

    #[test]
    fn a_new_item_gets_the_next_code_of_its_category() {
        let c = of(
            &[
                "|Raspberry Pi Pico|microcontrollers|6||",
                "sen-002|Flame|SEN|8||",
                "|Soil moisture|Sensors|10||",
                "|PLA filament|3D printing|4||",
                "|Nozzle|3d Printing|20||",
                "SEN-009|Gas||1||",
                "|Tape||2||",
            ],
            &[],
            &[],
        );
        let codes: Vec<_> = c.new.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(
            codes,
            [
                "MCU-005", "SEN-002", "SEN-010", "3DP-001", "3DP-002", "SEN-009", "ITM-001"
            ],
            "past what the sheet gives too"
        );
        assert_eq!(c.new[3].notes, [Note::NewCategory("3DP".into())]);
        assert!(c.new[4].notes.is_empty(), "said once");
        assert_eq!(c.new[5].category, "Sensors", "from its code");
        assert_eq!(c.categories.len(), 1);
        assert_eq!(c.send[6].0.category, None);
        assert_eq!((c.rows(), c.to.len(), c.out.len()), (7, 0, 0));
    }

    #[test]
    fn a_known_code_goes_to_its_item_and_only_fills_what_is_empty() {
        let c = of(
            &[
                "MCU-001|arduino UNO R3||5|Other words|",
                "sen-001|ultrasonic  SENSOR||10|HC-SR04|",
                "SEN-001|||0||",
                "MCU-004|Arduino Nano||0||",
            ],
            &["sen-001.PNG", "MCU-001.jpg", "MCU-004.png"],
            &[],
        );
        assert_eq!(c.to[0].notes, [Note::KeepsName("Arduino Uno".into())]);
        assert_eq!(c.to[0].photo, None, "it has one");
        assert_eq!(c.to[1].notes, [Note::FillsBoth]);
        assert_eq!(c.to[3].notes, [Note::FillsPhoto]);
        assert_eq!((c.to[3].n, c.rows()), (0, 4), "0 only fills");
        assert_eq!(c.send.len(), 3, "each item once");
        assert_eq!(c.send[1].0.n, 10);
        assert_eq!(c.send[1].1, Some(Photo::File(0)));
        assert_eq!(c.send[1].0.item.as_deref(), Some("sonar"));
    }

    #[test]
    fn the_same_name_without_a_code_asks() {
        let rows = ["|arduino nano||2||", "|ESP32||1||"];
        let c = of(&rows, &[], &[]);
        assert_eq!((c.to.len(), c.new.len()), (1, 1));
        assert_eq!(c.to[0].asks, Some(None));
        assert_eq!(c.send[0].0.item.as_deref(), Some("nano"));
        let c = of(&rows, &[], &[2]);
        assert_eq!(
            c.to[0].asks,
            Some(Some("ITM-001".into())),
            "still under its question"
        );
        assert_eq!(c.send[0].0.item, None);
        assert_eq!(c.new[0].code, "ITM-002");
    }

    #[test]
    fn rows_of_the_same_new_item_are_one() {
        let c = of(
            &[
                "RC-1|Resistor|RC kit|10||",
                "rc-1|Resistor 1k||5|Carbon|",
                "|Tape||1||",
                "|TAPE||2||",
            ],
            &[],
            &[],
        );
        assert_eq!(c.send.len(), 2);
        assert_eq!((c.send[0].0.n, c.send[1].0.n), (15, 3));
        assert_eq!(c.send[0].0.description, "Carbon");
        assert_eq!(c.new[1].notes, [Note::WithRow(2)]);
        assert_eq!(c.new[3].notes, [Note::WithRow(4)]);
        assert_eq!(c.new[1].category, "RC kit");
    }

    #[test]
    fn a_row_with_a_problem_is_left_out() {
        let long = format!("|{}||1||", "x".repeat(121));
        let c = of(
            &[
                "|Jumper wires|Others|||",
                "PWR-009||Power|2||",
                "|Wires||a few||",
                "|Wires||-2||",
                "MCU-001|Arduino Uno||0|New words|",
                &long,
                "||||A note alone|",
                "|||||",
            ],
            &["MCU-001.png"],
            &[],
        );
        let why: Vec<_> = c.out.iter().map(|o| (o.at, o.why)).collect();
        assert_eq!(
            why,
            [
                (2, Why::NoNumber),
                (3, Why::NoName),
                (4, Why::NotANumber),
                (5, Why::NotANumber),
                (6, Why::Nothing),
                (7, Why::TooLong("inv-name", 120)),
                (8, Why::NoName),
            ]
        );
        assert_eq!(c.out[0].cells[1], "Jumper wires");
        assert_eq!(c.rows(), 0);
    }

    #[test]
    fn a_photo_is_a_file_a_link_or_missing() {
        let photos = ["nema17.JPG", "SEN-006.png"];
        let c = of(
            &[
                "|Motor||1||photos/NEMA17.jpg",
                "|Motor 2||1||nema17",
                "|Motor 3||1||other.jpg",
                "SEN-006|Flame||1||https://example.com/f.png",
                "SEN-006|Flame||1||",
            ],
            &photos,
            &[],
        );
        assert_eq!(c.new[0].photo, Some(Photo::File(0)));
        assert_eq!(c.new[1].photo, Some(Photo::File(0)));
        assert_eq!(c.new[2].notes, [Note::NoPhotoFile("other.jpg".into())]);
        assert!(matches!(c.new[3].photo, Some(Photo::Link(_))));
        assert_eq!(c.new[4].photo, Some(Photo::File(1)), "by its code");
    }

    #[test]
    fn the_columns_are_known_in_every_language_and_order() {
        let french = table("Combien|Nom", &["3|Fils"]);
        let c = check(&inventory(), &french, &[], &HashSet::new()).unwrap();
        assert_eq!(c.send[0].0.n, 3);
        let bare = table("Component|Quantity", &["Uno|3"]);
        assert_eq!(
            check(&inventory(), &bare, &[], &HashSet::new()),
            Err(NotASheet::NoName)
        );
        assert_eq!(
            check(&inventory(), &Table::new(), &[], &HashSet::new()),
            Err(NotASheet::NoName)
        );
    }

    #[test]
    fn numbers_as_people_and_excel_write_them() {
        for (s, n) in [
            ("5", Some(5)),
            ("5.0", Some(5)),
            ("5,00", Some(5)),
            ("1,000", Some(1000)),
            ("1 000", Some(1000)),
            ("٢٥", Some(25)),
            ("0", Some(0)),
            ("2.5", None),
            ("-1", None),
            ("ten", None),
            ("9000000", None),
        ] {
            assert_eq!(number(s), n, "{s}");
        }
    }

    #[test]
    fn a_new_category_gets_letters_that_are_free() {
        let taken: HashSet<String> = ["SOL".to_string(), "CAT".to_string()].into();
        assert_eq!(letters("3D printing", &taken), "3DP");
        assert_eq!(letters("Soldering", &taken), "SOD");
        assert_eq!(letters("555 timers", &taken), "55T");
        assert_eq!(letters("Énergie", &taken), "ENE");
        assert_eq!(letters("لحام", &taken), "C2");
    }
}
