//! Meetings (P7.14, R136): those to come (407:50272, none 408:84928) and the history
//! (408:84872), and on PC the one picked beside them (408:85024).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::meetings::{Lists, Row};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SearchField, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::pdf::{self, Look::Plain};
use crate::screens::contacts::{capital, comma, not_loaded, offline_line};
use crate::screens::search::plain;
use crate::screens::shell::{PanelClose, on_empty};
use crate::screens::ticket_words::{args, day_said};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;

pub type ListsState = Load<Lists>;

/// What is shown, kept while the app is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub history: RwSignal<bool>,
    pub picked: RwSignal<Option<String>>,
    pub words: RwSignal<String>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            history: RwSignal::new(false),
            picked: RwSignal::new(None),
            words: RwSignal::new(String::new()),
        }
    }

    pub fn clear(&self) {
        self.history.set(false);
        self.picked.set(None);
        self.words.set(String::new());
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub retry: Callback<()>,
    pub add: Callback<()>,
    pub leave: Callback<()>,
}

/// "Sun 14 Dec, 18:00, club room. 10 invited".
fn to_come(lang: Lang, r: &Row, today: Day) -> String {
    let when = [
        day_said(lang, &r.day, today),
        r.time.clone(),
        r.place.clone(),
    ]
    .join(comma(lang));
    let n = t(
        lang,
        "mee-n-invited",
        Some(&args([("n", r.invited.into())])),
    );
    [when, n].sentences()
}

/// Who wrote its report, or that there is none.
fn report_line(lang: Lang, r: &Row) -> String {
    match &r.report_by {
        _ if r.closed => t(lang, "mee-row-closed", None),
        Some(name) if r.reported => t(
            lang,
            "mee-report-by",
            Some(&args([("name", name.clone().into())])),
        ),
        _ if r.reported => t(lang, "mee-report", None),
        _ => t(lang, "mee-no-report", None),
    }
}

fn past(lang: Lang, r: &Row, today: Day) -> String {
    [day_said(lang, &r.day, today), report_line(lang, r)].sentences()
}

/// Every word typed is in its title, its people or its report.
fn found(r: &Row, typed: &str) -> bool {
    let said = plain(&format!("{} {} {}", r.title, r.names.join(" "), r.words));
    plain(typed).split_whitespace().all(|w| said.contains(w))
}

/// "December", with its year when it isn't this one.
fn month(lang: Lang, day: &str, today: Day) -> String {
    let Some(d) = Day::parse(day) else {
        return String::new();
    };
    let full = d.month_year(lang);
    let year = format!(" {}", d.year);
    capital(if d.year == today.year {
        full.strip_suffix(&year).unwrap_or(&full)
    } else {
        &full
    })
}

/// The rows by month, as they come.
fn by_month(rows: Vec<Row>) -> Vec<Vec<Row>> {
    let mut out: Vec<Vec<Row>> = Vec::new();
    for r in rows {
        match out.last_mut() {
            Some(l) if l[0].day.get(..7) == r.day.get(..7) => l.push(r),
            _ => out.push(vec![r]),
        }
    }
    out
}

const PARTS: [&str; 4] = ["mee-day", "mee-time", "mee-place", "mee-report"];

fn table(c: &Chosen, rows: &[&Row]) -> pdf::Table {
    let lang = c.lang;
    let columns: [Column<Row>; 5] = [
        ("mee-title", 240.0, Plain, &|r| r.title.clone()),
        ("mee-day", 100.0, Plain, &|r| {
            if c.pdf {
                Day::parse(&r.day).map_or_else(String::new, |d| d.format(lang))
            } else {
                r.day.clone()
            }
        }),
        ("mee-time", 60.0, Plain, &|r| r.time.clone()),
        ("mee-place", 150.0, Plain, &|r| r.place.clone()),
        ("mee-report", 190.0, Plain, &|r| report_line(lang, r)),
    ];
    list_table(
        c,
        "mee-meetings",
        String::new(),
        "mee-title",
        rows,
        &columns,
    )
}

#[component]
pub fn Meetings(
    #[prop(into)] state: Signal<ListsState>,
    look: Look,
    acts: Acts,
    today: Day,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// One is being called or changed.
    #[prop(into)]
    writing: Signal<bool>,
    /// A report is being written: a click on empty space doesn't close it, what was typed stays.
    #[prop(into)]
    reporting: Signal<bool>,
    form: ViewFn,
    one: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let lists = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(l) => Some(l.clone()),
            _ => None,
        })
    });
    let call = Memo::new(move |_| lists.with(|l| l.as_ref().is_some_and(|l| l.call)));
    let old = Memo::new(move |_| {
        let typed = look.words.get();
        lists.with(|l| {
            l.as_ref().map_or(vec![], |l| {
                l.history
                    .iter()
                    .filter(|r| found(r, &typed))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    });
    let views = move || {
        let coming = Signal::derive(move || {
            let lang = ui.lang.get();
            match lists.with(|l| l.as_ref().map_or(0, |l| l.upcoming.len())) {
                0 => t(lang, "mee-upcoming", None),
                n => t(
                    lang,
                    "mee-upcoming-n",
                    Some(&args([("n", (n as u32).into())])),
                ),
            }
        });
        let view = move |history: bool, label: Signal<String>| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (look.history.get() == history).to_string()
                    on:click=move |_| if look.history.get_untracked() != history { look.history.set(history); look.picked.set(None); }>{label}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("mee-meetings")>
                {view(false, coming)}
                {view(true, tr("mee-history"))}
            </div>
        }
    };
    let rows = move |all: Vec<Row>, came: bool| {
        let lang = ui.lang.get();
        view! {
            <ListCard>
                {all.into_iter().map(|r| {
                    let caption = if came { past(lang, &r, today) } else { to_come(lang, &r, today) };
                    let id = StoredValue::new(r.id);
                    let on = Signal::derive(move || !phone && look.picked.with(|p| p.as_deref() == Some(id.read_value().as_str())));
                    view! {
                        <ListRow title=r.title caption=caption selected=on end=RowEnd::Chevron
                            on_click=Callback::new(move |()| look.picked.set(Some(id.get_value()))) />
                    }
                }).collect_view()}
            </ListCard>
        }
    };
    let empty = move |key: &'static str| {
        view! { <StateBlock icon=Icon::List title=tr(key) body=Signal::stored(String::new()) /> }
            .into_any()
    };
    let list = move || {
        let l = match state.with(|s| match s {
            Load::Loading => Err(None),
            Load::Error(code) => Err(Some(code.clone())),
            Load::Ready(l) => Ok(l.clone()),
        }) {
            Err(None) => {
                return view! {
                    <div class="ib-loading" role="status" aria-label=tr("mee-loading")>
                        {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
                    </div>
                }
                .into_any();
            }
            Err(Some(code)) => return not_loaded(ui.lang.get(), "mee-error", code, acts.retry),
            Ok(l) => l,
        };
        if !look.history.get() {
            return if l.upcoming.is_empty() {
                empty("mee-none")
            } else {
                rows(l.upcoming, false).into_any()
            };
        }
        if l.history.is_empty() {
            return empty("mee-none-past");
        }
        let lang = ui.lang.get();
        view! {
            <SearchField hint=tr("mee-search") value=look.words clear_label=tr("search-clear") />
            {move || {
                let shown = old.get();
                if shown.is_empty() {
                    return view! { <p class="t-body mee-none" role="status">{tr("mee-no-match")}</p> }.into_any();
                }
                by_month(shown).into_iter().map(|m| view! {
                    <section class="mee-month">
                        <h2 class="t-label">{month(lang, &m[0].day, today)}</h2>
                        {rows(m, true)}
                    </section>
                }).collect_view().into_any()
            }}
        }
        .into_any()
    };

    let export = ExportForm::new("meetings", &PARTS);
    let window = export_list(
        export,
        old.into(),
        "mee-n",
        move |lang, r: &Row| ExportRow {
            id: r.id.clone(),
            title: r.title.clone(),
            line: past(lang, r, today),
        },
        table,
    );
    let any_old = Memo::new(move |_| look.history.get() && old.with(|l| !l.is_empty()));
    let files = move || {
        any_old.get().then(|| {
            let one = |label: &'static str, kind: &'static str| {
                view! {
                    <Button label=tr(label) kind=ButtonKind::Secondary
                        on_click=Callback::new(move |()| export.start_as(kind)) />
                }
            };
            view! { {one("mee-pdf", "pdf")}{one("mee-csv", "csv")} }
        })
    };
    let offline_note = move || {
        (offline.get() && lists.with(Option::is_some) && !writing.get())
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };

    if phone {
        return view! {
            <div class="tkt mee ct-phone">
                {move || {
                    if writing.get() {
                        return form.run();
                    }
                    if look.picked.with(Option::is_some) {
                        return one.run();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.leave />
                        </div>
                        <div class="ct-page mee-page">
                            <h1 class="t-large-title">{tr("mee-meetings")}</h1>
                            {offline_note}
                            {views}
                            {list}
                        </div>
                        {move || {
                            if any_old.get() {
                                return Some(view! { <div class="ct-form-bar mee-bar">{files}</div> }.into_any());
                            }
                            (!look.history.get() && call.get()).then(|| view! {
                                <div class="ct-form-bar"><Button label=tr("mee-new") disabled=offline on_click=acts.add /></div>
                            }.into_any())
                        }}
                    }
                    .into_any()
                }}
                {window}
            </div>
        }
        .into_any();
    }
    let pane = move || {
        if writing.get() {
            return form.run();
        }
        if look.picked.with(Option::is_some) {
            return view! {
                <PanelClose on_close=Callback::new(move |()| look.picked.set(None)) />
                {one.run()}
            }
            .into_any();
        }
        let any = lists.with(|l| {
            l.as_ref()
                .is_some_and(|l| l.upcoming.len() + l.history.len() > 0)
        });
        any.then(|| view! { <div class="inspector-empty"><p class="t-body">{tr("mee-choose")}</p></div> })
            .into_any()
    };
    view! {
        <div class="tkt mee pc-main">
            <section class="list-pane tkt-pane mee-list" on:click=move |ev| if on_empty(&ev) && !reporting.get_untracked() { look.picked.set(None) }>
                <div class="ct-head">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.leave />
                    <h1 class="t-title">{tr("mee-meetings")}</h1>
                    {move || call.get().then(|| view! {
                        <Button label=tr("mee-new") disabled=offline kind=if writing.get() { ButtonKind::Secondary } else { ButtonKind::Primary } on_click=acts.add />
                    })}
                </div>
                {offline_note}
                {views}
                {list}
                <div class="mee-files">{files}</div>
            </section>
            <section class="inspector tkt-one mee-one">{pane}</section>
            {window}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(day: &str) -> Row {
        Row {
            title: "Réunion du bureau".into(),
            day: day.into(),
            names: vec!["Meriem Kaci".into()],
            words: "the bus to Oran".into(),
            ..Row::default()
        }
    }

    #[test]
    fn searched_by_title_person_or_word() {
        let r = row("2026-12-14");
        assert!(found(&r, "reunion kaci"));
        assert!(found(&r, "ORAN"));
        assert!(!found(&r, "oran yanis"));
    }

    #[test]
    fn months() {
        let today = Day::parse("2026-12-16").unwrap();
        assert_eq!(month(Lang::En, "2026-11-16", today), "November");
        assert_eq!(month(Lang::Fr, "2025-12-16", today), "Décembre 2025");
        let by = by_month(vec![
            row("2026-12-14"),
            row("2026-12-03"),
            row("2025-12-03"),
        ]);
        assert_eq!(by.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1]);
    }
}
