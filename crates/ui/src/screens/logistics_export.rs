//! Export (P9.01, 1032:389528): which items, by the same search and filters as the page, and
//! what the list says of each, in the window every list exports from (`shared/export`). The CSV
//! has the columns "Add from a file" reads (R112), so it can be added again.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::logistics::{Category, Holder, Inventory, Item};

use super::logistics_inventory::{Filter, Find, InventoryState, filter_picks, matching, with_n};
use super::logistics_photo::photo_key;
use super::logistics_words::counts;
use crate::i18n::t;
use crate::pdf;
use crate::screens::media::Thumbs;
use crate::screens::media_export;
use crate::shared::export::{Chosen, ExportForm, ExportRow, ExportWindow, Making};

/// What can appear beside the code and the name, in the order of the page.
const PARTS: [&str; 6] = [
    "inv-photo",
    "inv-category",
    "inv-description",
    "inv-cabinet",
    "inv-lent",
    "inv-who",
];

/// The window, and the page's filters in it.
#[derive(Clone, Copy)]
pub struct InventoryExport {
    form: ExportForm,
    find: Find,
}

impl InventoryExport {
    pub fn new() -> Self {
        let form = ExportForm::new("inventory", &PARTS);
        let find = Find {
            words: form.words,
            ..Find::new()
        };
        Self { form, find }
    }

    /// Starts with what the page shows.
    pub fn start(&self, page: Find) {
        self.find.same_as(page);
        self.form.start(page.words.get_untracked());
    }

    #[cfg(debug_assertions)]
    pub fn failed(&self, failed: bool) {
        self.form.failed.set(failed);
    }

    pub fn close(&self) {
        self.form.open.set(false);
    }
}

impl Default for InventoryExport {
    fn default() -> Self {
        Self::new()
    }
}

fn category(inv: &Inventory, i: &Item) -> String {
    inv.category_of(i).map_or(String::new(), |c| c.name.clone())
}

/// The code, the name, how many there are and what is ticked.
fn csv_table(c: &Chosen, inv: &Inventory, items: &[&Item]) -> pdf::Table {
    type Cell = fn(&Chosen, &Inventory, &Item) -> String;
    let columns: [(&str, bool, Cell); 9] = [
        ("inv-code", true, |_, _, i| i.code.clone()),
        ("inv-name", true, |_, _, i| i.name.clone()),
        ("inv-category", c.has("inv-category"), |_, inv, i| {
            category(inv, i)
        }),
        ("inv-how-many", true, |_, _, i| i.total.to_string()),
        ("inv-description", c.has("inv-description"), |_, _, i| {
            i.description.clone().unwrap_or_default()
        }),
        ("inv-photo", c.has("inv-photo"), |_, _, i| {
            i.photo_name.clone().unwrap_or_default()
        }),
        ("inv-cabinet", c.has("inv-cabinet"), |_, _, i| {
            i.in_cabinet().to_string()
        }),
        ("inv-lent", c.has("inv-lent"), |_, _, i| i.lent.to_string()),
        ("inv-who", c.has("inv-who"), |c, _, i| {
            let who = i.who.iter().map(|h| (h.name.as_str(), h.n));
            counts(c.lang, who)
        }),
    ];
    let columns: Vec<_> = columns.into_iter().filter(|x| x.1).collect();
    pdf::Table {
        title: t(c.lang, "inv-title", None),
        heads: columns
            .iter()
            .map(|x| (t(c.lang, x.0, None), 1.0))
            .collect(),
        rows: items
            .iter()
            .map(|i| columns.iter().map(|x| x.2(c, inv, i)).collect())
            .collect(),
        ..Default::default()
    }
}

fn plain(s: String) -> String {
    s.replace(['\u{2068}', '\u{2069}'], "")
}

/// The code, the name and what is ticked; the items under their categories when that is
/// ticked, in the order given otherwise. The photos come after, in the order of the items.
fn pdf_table(c: &Chosen, inv: &Inventory, items: &mut [Item]) -> pdf::Table {
    let lang = c.lang;
    let mut groups = vec![];
    if c.has("inv-category") {
        let place = |i: &Item| {
            let at = |c: &Category| Some(&c.id) == i.category.as_ref();
            inv.categories.iter().position(at).unwrap_or(usize::MAX)
        };
        items.sort_by_key(place);
        let mut at = 0;
        for part in items.chunk_by(|a, b| place(a) == place(b)) {
            let title = match category(inv, &part[0]) {
                c if c.is_empty() => t(lang, "inv-x-no-category", None),
                c => c,
            };
            groups.push((
                at,
                title,
                plain(with_n(lang, "inv-count", part.len() as u32)),
            ));
            at += part.len();
        }
    }
    let columns: Vec<_> = [
        (true, "inv-code", 1.1, pdf::Look::Code),
        (true, "inv-name", 5.2, pdf::Look::Name),
        (c.has("inv-cabinet"), "inv-cabinet", 1.3, pdf::Look::Count),
        (c.has("inv-lent"), "inv-lent", 0.9, pdf::Look::Number),
        (c.has("inv-who"), "inv-who", 2.6, pdf::Look::Plain),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, c)| c.0)
    .collect();
    let cell = |i: &Item, column: usize| match column {
        0 => i.code.clone(),
        1 => i.name.clone(),
        2 => i.in_cabinet().to_string(),
        3 if i.lent == 0 => String::new(),
        3 => i.lent.to_string(),
        _ => {
            // Each on its own line, so names in both scripts keep their order.
            let one = |h: &Holder| counts(lang, [(h.name.as_str(), h.n)]);
            plain(i.who.iter().map(one).collect::<Vec<_>>().join("\n"))
        }
    };
    let row = |i: &Item| columns.iter().map(|(k, _)| cell(i, *k)).collect();
    let note = |i: &Item| i.description.clone().unwrap_or_default();
    pdf::Table {
        title: t(lang, "inv-title", None),
        heads: columns
            .iter()
            .map(|(_, c)| (t(lang, c.1, None), c.2))
            .collect(),
        looks: columns.iter().map(|(_, c)| c.3).collect(),
        rows: items.iter().map(row).collect(),
        notes: if c.has("inv-description") {
            items.iter().map(note).collect()
        } else {
            vec![]
        },
        groups,
        rtl: lang == Lang::Ar,
        ..Default::default()
    }
}

/// Each item's photo as an address on the device, empty for one without or that can't be had.
/// A few at a time, for a slow connection.
async fn photos(items: &[Item], thumbs: Thumbs) -> Vec<String> {
    const TOGETHER: usize = 8;
    let keys: Vec<Option<String>> = items
        .iter()
        .map(|i| i.photo.as_ref().map(|p| photo_key(&i.id, p)))
        .collect();
    let all: Vec<&String> = keys.iter().flatten().collect();
    for few in all.chunks(TOGETHER) {
        let there = |k: &str| thumbs.urls.with_untracked(|u| u.contains_key(k));
        for k in few.iter().filter(|k| !there(k)) {
            thumbs.want.run(k.to_string());
        }
        // Half a minute at most for each few.
        for _ in 0..300 {
            if few.iter().all(|k| there(k)) {
                break;
            }
            media_export::pause(100).await;
        }
    }
    let url = |k: Option<String>| {
        k.and_then(|k| thumbs.urls.with_untracked(|u| u.get(&k).cloned()))
            .unwrap_or_default()
    };
    keys.into_iter().map(url).collect()
}

#[component]
pub fn ExportView(
    export: InventoryExport,
    #[prop(into)] state: Signal<InventoryState>,
    thumbs: Thumbs,
    #[prop(optional)] asks: bool,
) -> impl IntoView {
    let filter = Memo::new(move |_| Filter::of(export.find));
    let rows = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => filter
                .with(|f| matching(inv, f))
                .into_iter()
                .map(|i| ExportRow {
                    id: i.id,
                    title: i.name,
                    line: i.code,
                })
                .collect(),
            _ => vec![],
        })
    });
    let make = Callback::new(move |c: Chosen| {
        let inv = match state.get_untracked() {
            InventoryState::Ready(inv) => inv,
            _ => Inventory::default(),
        };
        let making: Making = Box::pin(async move {
            let items = c.of(&inv.items, |i| &i.id);
            if !c.pdf {
                return csv_table(&c, &inv, &items);
            }
            let mut items: Vec<Item> = items.into_iter().cloned().collect();
            let mut table = pdf_table(&c, &inv, &mut items);
            if c.has("inv-photo") {
                table.photos = photos(&items, thumbs).await;
                // No room kept for photos when there is none.
                if table.photos.iter().all(String::is_empty) {
                    table.photos.clear();
                }
            }
            table
        });
        making
    });
    let picks = ViewFn::from(move || filter_picks(export.find, state));
    let values = Signal::derive(move || {
        let f = export.find;
        [f.category, f.stock, f.lent].map(|s| s.get()).join(" ")
    });
    view! {
        <ExportWindow form=export.form rows=rows count="inv-count" make=make filters=(picks, values) asks=asks />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory() -> Inventory {
        let item = |code: &str, name: &str, total, lent| Item {
            id: code.into(),
            code: code.into(),
            name: name.into(),
            category: Some("MCU".into()),
            description: Some("5 V".into()),
            total,
            lent,
            photo: None,
            photo_name: Some(format!("{code}.jpg")),
            who: vec![],
            fields: vec![],
        };
        let mut uno = item("MCU-001", "Arduino Uno", 15, 3);
        uno.who = [("Team Volt", 2), ("Rami Ziani", 1)]
            .map(|(name, n)| Holder {
                loan: "l".into(),
                borrower: "b".into(),
                name: name.into(),
                n,
                purpose: None,
                since: "2026-12-07".into(),
            })
            .to_vec();
        Inventory {
            edits: true,
            out: 1,
            categories: vec![Category {
                id: "MCU".into(),
                code: "MCU".into(),
                name: "Microcontrôleurs".into(),
            }],
            items: vec![uno, item("MCU-002", "ESP32", 1, 0)],
        }
    }

    fn chosen(parts: &[&'static str]) -> Chosen {
        Chosen::sample(parts)
    }

    #[test]
    fn the_csv_can_be_added_again_from_a_file() {
        let inv = inventory();
        let items: Vec<&Item> = inv.items.iter().collect();
        let table = csv_table(&chosen(&PARTS), &inv, &items);
        let rows = &table.rows;
        let heads: Vec<_> = table.heads.iter().map(|h| h.0.as_str()).collect();
        assert_eq!(
            heads,
            [
                "Code",
                "Name",
                "Category",
                "How many",
                "Description",
                "Photo",
                "In the cabinet",
                "Lent",
                "Who has it"
            ]
        );
        let first: Vec<String> = rows[0].iter().map(|s| plain(s.clone())).collect();
        assert_eq!(
            first,
            [
                "MCU-001",
                "Arduino Uno",
                "Microcontrôleurs",
                "15",
                "5 V",
                "MCU-001.jpg",
                "12",
                "3",
                "Team Volt 2, Rami Ziani 1"
            ]
        );
    }

    #[test]
    fn the_pdf_says_what_is_ticked() {
        let mut inv = inventory();
        inv.categories.insert(
            0,
            Category {
                id: "SEN".into(),
                code: "SEN".into(),
                name: "Sensors".into(),
            },
        );
        let mut sensor = inv.items[1].clone();
        sensor.category = Some("SEN".into());
        sensor.name = "DHT22".into();
        inv.items.push(sensor);
        let mut items = inv.items.clone();
        let all = pdf_table(&chosen(&PARTS), &inv, &mut items);
        assert_eq!(all.heads.len(), 5);
        assert_eq!(
            all.groups,
            [
                (0, "Sensors".into(), "1 item".into()),
                (1, "Microcontrôleurs".into(), "2 items".into())
            ]
        );
        assert_eq!(
            all.rows[1],
            [
                "MCU-001",
                "Arduino Uno",
                "12",
                "3",
                "Team Volt 2\nRami Ziani 1"
            ]
        );
        assert_eq!(all.rows[0], ["MCU-002", "DHT22", "1", "", ""]);
        assert_eq!(all.notes[1], "5 V");
        // As given, and only the code and the name.
        let mut items = inv.items.clone();
        let few = pdf_table(&chosen(&[]), &inv, &mut items);
        assert_eq!(
            (few.heads.len(), few.groups.len(), few.notes.len()),
            (2, 0, 0)
        );
        assert_eq!(few.rows[0], ["MCU-001", "Arduino Uno"]);
    }
}
