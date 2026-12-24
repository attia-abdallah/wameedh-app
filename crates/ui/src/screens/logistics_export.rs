//! Export to PDF (P9.01, 1032:389528): which items, by the same search and filters as the page,
//! which start as they are there, and what the list says of each. And the lists themselves:
//! the CSV has the columns "Add from a file" reads (R112), so it can be added again.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::logistics::{Inventory, Item};

use super::logistics_inventory::{
    Filter, Find, InventoryState, comma, filter_picks, matching, with_n,
};
use super::logistics_lend::{form_page, wrong};
use super::logistics_photo::photo_key;
use super::logistics_words::counts;
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, TextField};
use crate::i18n::t;
use crate::pdf;
use crate::screens::media::Thumbs;
use crate::screens::{media_export, people};

/// What can appear beside the code and the name, in the order of the page.
const PHOTO: usize = 0;
const PARTS: [(&str, f64); 6] = [
    ("inv-photo", 0.0),
    ("inv-category", 1.6),
    ("inv-description", 3.0),
    ("inv-cabinet", 1.1),
    ("inv-lent", 0.8),
    ("inv-who", 2.0),
];

type Heads = Vec<(String, f64)>;
type Rows = Vec<Vec<String>>;

#[derive(Clone, Copy)]
pub struct ExportForm {
    pub open: RwSignal<bool>,
    pub find: Find,
    pub parts: [RwSignal<bool>; 6],
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<bool>,
}

impl ExportForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            find: Find::new(),
            parts: std::array::from_fn(|_| RwSignal::new(true)),
            busy: RwSignal::new(false),
            failed: RwSignal::new(false),
        }
    }

    /// Starts with what the page shows; what to print stays as last time.
    pub fn start(&self, page: Find) {
        self.find.same_as(page);
        self.failed.set(false);
        self.open.set(true);
    }
}

impl Default for ExportForm {
    fn default() -> Self {
        Self::new()
    }
}

fn category(inv: &Inventory, i: &Item) -> String {
    inv.category_of(i).map_or(String::new(), |c| c.name.clone())
}

fn csv_rows(lang: Lang, inv: &Inventory, items: &[Item]) -> (Heads, Rows) {
    let heads = [
        "inv-code",
        "inv-name",
        "inv-category",
        "inv-how-many",
        "inv-description",
        "inv-photo",
    ];
    let row = |i: &Item| {
        vec![
            i.code.clone(),
            i.name.clone(),
            category(inv, i),
            i.total.to_string(),
            i.description.clone().unwrap_or_default(),
            i.photo_name.clone().unwrap_or_default(),
        ]
    };
    (
        heads.map(|k| (t(lang, k, None), 1.0)).to_vec(),
        items.iter().map(row).collect(),
    )
}

/// The code and the name, then each part that is ticked; the photo is drawn beside them.
fn pdf_rows(lang: Lang, inv: &Inventory, items: &[Item], parts: [bool; 6]) -> (Heads, Rows) {
    let picked = |k: usize| parts[k] && k != PHOTO;
    let head = |(k, share): (&str, f64)| (t(lang, k, None), share);
    let heads = [("inv-code", 1.1), ("inv-name", 2.6)]
        .into_iter()
        .chain((0..6).filter(|k| picked(*k)).map(|k| PARTS[k]))
        .map(head)
        .collect();
    let row = |i: &Item| {
        let who = || {
            // Each on its own line, so names in both scripts keep their order.
            let all = i.who.iter().map(|h| counts(lang, [(h.name.as_str(), h.n)]));
            all.collect::<Vec<_>>().join("\n")
        };
        let part = |k: usize| match k {
            1 => category(inv, i),
            2 => i.description.clone().unwrap_or_default(),
            3 => i.in_cabinet().to_string(),
            4 if i.lent == 0 => String::new(),
            4 => i.lent.to_string(),
            _ => who(),
        };
        [i.code.clone(), i.name.clone()]
            .into_iter()
            .chain((0..6).filter(|k| picked(*k)).map(part))
            .map(|s| s.replace(['\u{2068}', '\u{2069}'], ""))
            .collect()
    };
    (heads, items.iter().map(row).collect())
}

pub fn save_csv(lang: Lang, inv: &Inventory, items: &[Item]) {
    let (heads, rows) = csv_rows(lang, inv, items);
    people::download(
        &media_export::csv(&heads, &rows),
        &format!("{}.csv", t(lang, "inv-title", None)),
        "text/csv;charset=utf-8",
    );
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

/// Makes the PDF and saves it; false when it couldn't be made.
async fn save_pdf(
    lang: Lang,
    inv: Inventory,
    items: Vec<Item>,
    parts: [bool; 6],
    thumbs: Thumbs,
) -> bool {
    let (heads, rows) = pdf_rows(lang, &inv, &items, parts);
    let title = t(lang, "inv-title", None);
    let day = Day::parse(&crate::screens::tickets::today()).map(|d| d.format(lang));
    let line = std::iter::once(with_n(lang, "inv-count", items.len() as u32))
        .chain(day)
        .collect::<Vec<_>>()
        .join(comma(lang));
    let table = pdf::Table {
        title: title.clone(),
        line: line.replace(['\u{2068}', '\u{2069}'], ""),
        heads,
        rows,
        rtl: lang == Lang::Ar,
        logo: true,
        photos: if parts[PHOTO] {
            photos(&items, thumbs).await
        } else {
            vec![]
        },
    };
    let blob = pdf::table(&table)
        .await
        .and_then(|b| media_export::made(&b, "application/pdf"));
    blob.map(|b| people::save_blob(&b, &format!("{title}.pdf")))
        .is_some()
}

#[component]
pub fn ExportView(
    form: ExportForm,
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    thumbs: Thumbs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let filter = Memo::new(move |_| Filter::of(form.find));
    let items = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => filter.with(|f| matching(inv, f)),
            _ => vec![],
        })
    });
    let none = Signal::derive(move || items.with(Vec::is_empty));
    let close = Callback::new(move |_: ()| form.open.set(false));
    let go = Callback::new(move |_: ()| {
        let InventoryState::Ready(inv) = state.get_untracked() else {
            return;
        };
        if form.busy.get_untracked() {
            return;
        }
        let (lang, items) = (ui.lang.get_untracked(), items.get_untracked());
        let parts = form.parts.map(|p| p.get_untracked());
        form.failed.set(false);
        form.busy.set(true);
        leptos::task::spawn_local(async move {
            let ok = save_pdf(lang, inv, items, parts, thumbs).await;
            form.busy.set(false);
            form.failed.set(!ok);
            if ok {
                form.open.set(false);
            }
        });
    });
    let part = move |k: usize| {
        let label = tr(PARTS[k].0);
        view! {
            <div class="lg-part">
                <Checkbox checked=form.parts[k] label=label />
                <span class="t-body">{label}</span>
            </div>
        }
    };
    let body = view! {
        {move || form.failed.get().then(|| wrong(t(ui.lang.get(), "inv-x-failed", None)))}
        <TextField label=tr("inv-search") value=form.find.words kind="search" />
        <div class="lg-export-picks">{filter_picks(form.find, state)}</div>
        <p class="t-label lg-copy">{tr("inv-x-what")}</p>
        <div class="lg-parts" role="group" aria-label=tr("inv-x-what")>{(0..6).map(part).collect_view()}</div>
        <p class="t-caption lg-copy" role="status">{move || with_n(ui.lang.get(), "inv-count", items.with(Vec::len) as u32)}</p>
    }
    .into_any();
    let main =
        move || view! { <Button label=tr("inv-x-go") busy=form.busy disabled=none on_click=go /> };
    let actions = ViewFn::from(move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
            {main}
        }
    });
    let foot = ViewFn::from(move || view! { <div class="lg-foot lg-foot-wide">{main}</div> });
    form_page(phone, form.open, tr("inv-pdf"), close, body, actions, foot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::{Category, Holder};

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

    #[test]
    fn the_csv_can_be_added_again_from_a_file() {
        let inv = inventory();
        let (heads, rows) = csv_rows(Lang::En, &inv, &inv.items);
        let heads: Vec<_> = heads.iter().map(|h| h.0.as_str()).collect();
        assert_eq!(
            heads,
            [
                "Code",
                "Name",
                "Category",
                "How many",
                "Description",
                "Photo"
            ]
        );
        assert_eq!(
            rows[0],
            [
                "MCU-001",
                "Arduino Uno",
                "Microcontrôleurs",
                "15",
                "5 V",
                "MCU-001.jpg"
            ]
        );
    }

    #[test]
    fn the_pdf_says_what_is_ticked() {
        let inv = inventory();
        let (heads, rows) = pdf_rows(Lang::En, &inv, &inv.items, [true; 6]);
        assert_eq!(heads.len(), 7);
        assert_eq!(
            rows[0][2..],
            [
                "Microcontrôleurs",
                "5 V",
                "12",
                "3",
                "Team Volt 2\nRami Ziani 1"
            ]
        );
        assert_eq!(rows[1][2..], ["Microcontrôleurs", "5 V", "1", "", ""]);
        let (heads, rows) = pdf_rows(Lang::En, &inv, &inv.items, [false; 6]);
        assert_eq!((heads.len(), rows[1].len()), (2, 2));
    }
}
