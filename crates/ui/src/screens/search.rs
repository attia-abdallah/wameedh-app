//! P1.02 Search (phone 53:1995, 53:2039, 53:2079, 138:103870, 138:103933, 138:103986; PC
//! 453:93698 to 453:95233): workshops by name, summary, session, instructor or room. What was searched
//! last shows while the field is empty; When and Open to apply narrow the list. Offline it
//! looks through the week and month saved on the device. Topic (in Figma) waits until
//! workshops carry one.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::{FoundWorkshop, WeekItem};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SearchField, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::people::Filter;

#[derive(Debug, Clone, PartialEq)]
pub enum SearchState {
    /// Nothing asked yet: the recent searches.
    Recent,
    Searching,
    Found(Vec<FoundWorkshop>),
    Error(String),
}

#[derive(Clone, Copy)]
pub struct SearchForm {
    pub words: RwSignal<String>,
    /// "", "week", "month" or "past".
    pub when: RwSignal<String>,
    /// "" or "open".
    pub open: RwSignal<String>,
    pub state: RwSignal<SearchState>,
    pub recent: RwSignal<Vec<String>>,
}

impl SearchForm {
    pub fn new() -> Self {
        Self {
            words: RwSignal::new(String::new()),
            when: RwSignal::new(String::new()),
            open: RwSignal::new(String::new()),
            state: RwSignal::new(SearchState::Recent),
            recent: RwSignal::new(Vec::new()),
        }
    }

    /// What the web address keeps (P1.02): "?q=stm32&when=past&open=1"; nothing asked, nothing.
    pub fn address(&self) -> String {
        let Ok(q) = web_sys::UrlSearchParams::new() else {
            return String::new();
        };
        for (key, v) in [("q", self.words), ("when", self.when), ("open", self.open)] {
            let v = v.with(|v| v.trim().to_string());
            if !v.is_empty() {
                q.append(key, if key == "open" { "1" } else { &v });
            }
        }
        let q = String::from(q.to_string());
        if q.is_empty() { q } else { format!("?{q}") }
    }

    /// Asks again what an address kept; a filter there isn't is left out.
    pub fn ask_again(&self, kept: &str) {
        let Ok(q) = web_sys::UrlSearchParams::new_with_str(kept) else {
            return;
        };
        self.words
            .set(q.get("q").unwrap_or_default().chars().take(100).collect());
        self.when.set(
            q.get("when")
                .filter(|w| matches!(w.as_str(), "week" | "month" | "past"))
                .unwrap_or_default(),
        );
        self.open.set(if q.get("open").as_deref() == Some("1") {
            "open".into()
        } else {
            String::new()
        });
    }

    /// Whether something is asked: a word or a filter.
    pub fn asks(&self) -> bool {
        self.words.with(|w| !w.trim().is_empty())
            || self.when.with(|w| !w.is_empty())
            || self.open.with(|o| !o.is_empty())
    }
}

/// The newest first, each once, five at most.
pub fn remember(recent: &mut Vec<String>, words: &str) {
    let words = words.trim();
    if words.is_empty() {
        return;
    }
    recent.retain(|r| !r.eq_ignore_ascii_case(words));
    recent.insert(0, words.to_string());
    recent.truncate(5);
}

/// Capitals and accents don't matter, as in the database's app.plain.
pub(crate) fn plain(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ÿ' => 'y',
            c => c,
        })
        .collect()
}

/// Offline: the same search over the sessions saved on the device.
pub fn search_saved(
    items: &[WeekItem],
    words: &str,
    when: &str,
    open_only: bool,
    today: Day,
) -> Vec<FoundWorkshop> {
    let words = plain(words);
    let parts: Vec<&str> = words.split_whitespace().collect();
    let (from, to) = match when {
        "week" => {
            let first = today.add_days(-(((today.weekday() + 2) % 7) as i32));
            (first.iso(), first.add_days(6).iso())
        }
        "month" => {
            let m = &today.iso()[..7];
            (format!("{m}-01"), format!("{m}-31"))
        }
        _ => (String::new(), "9999".into()),
    };
    let today = today.iso();
    let mut out: Vec<(FoundWorkshop, String, bool)> = Vec::new();
    for x in items {
        let last = x.ends_day.clone().unwrap_or_else(|| x.day.clone());
        let during = x.day <= to && last >= from;
        let said = [Some(x.name.as_str()), x.title.as_deref(), x.room.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        if let Some((w, hay, on)) = out.iter_mut().find(|(w, ..)| w.id == x.workshop) {
            w.first = w.first.take().min(Some(x.day.clone()));
            w.last = w.last.take().max(Some(last));
            hay.push(' ');
            hay.push_str(&plain(&said));
            *on |= during;
        } else {
            out.push((
                FoundWorkshop {
                    id: x.workshop.clone(),
                    name: x.name.clone(),
                    slug: x.slug.clone(),
                    first: Some(x.day.clone()),
                    last: Some(last),
                    room: x.room.clone(),
                    past: false,
                    status: Some(x.status.clone()),
                    came: None,
                },
                plain(&said),
                during,
            ));
        }
    }
    let mut found: Vec<FoundWorkshop> = out
        .into_iter()
        .filter(|(_, hay, on)| *on && parts.iter().all(|p| hay.contains(p)))
        .map(|(mut w, ..)| {
            w.past = w.last.as_ref().is_some_and(|l| *l < today);
            w
        })
        .filter(|w| {
            (when != "past" || w.past)
                && (!open_only
                    || !w.past && matches!(w.status.as_deref(), Some("open" | "tonight")))
        })
        .collect();
    found.sort_by(|a, b| {
        a.past.cmp(&b.past).then_with(|| {
            if a.past {
                b.last.cmp(&a.last)
            } else {
                a.first.cmp(&b.first)
            }
        })
    });
    found
}

/// "Tue 8 to Sun 13 Dec, A103. Applied"; "Past, 21 attended", or its last day when nobody was
/// checked in.
fn line(lang: Lang, w: &FoundWorkshop) -> String {
    let day = |d: &Option<String>| d.as_deref().and_then(Day::parse);
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    if let Some(n) = w.came.filter(|_| w.past) {
        let mut a = FluentArgs::new();
        a.set("n", n);
        return t(lang, "se-past-came", Some(&a));
    }
    if w.past {
        return [
            Some(t(lang, "se-past", None)),
            day(&w.last).map(|d| d.format(lang)),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep);
    }
    let days = match (day(&w.first), day(&w.last)) {
        (Some(a), Some(b)) if b > a => {
            let mut from = a.short_with_weekday(lang);
            if (a.year, a.month) == (b.year, b.month)
                && let Some((short, _)) = from.rsplit_once(' ')
            {
                from = short.to_string();
            }
            let mut x = FluentArgs::new();
            x.set("from", from);
            x.set("to", b.short_with_weekday(lang));
            Some(t(lang, "wh-span", Some(&x)))
        }
        (Some(a), _) => Some(a.short_with_weekday(lang)),
        _ => None,
    };
    let at = [days, w.room.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep);
    let status = match w.status.as_deref() {
        Some("applied") => "se-applied",
        Some("waiting") => "se-waiting",
        Some("in") => "se-in",
        Some("open") => "se-open",
        Some("tonight") => "se-tonight",
        Some("members") => "se-members",
        Some("chosen") => "se-chosen",
        Some("closed") => "se-closed",
        _ => return at,
    };
    let status = t(lang, status, None);
    if at.is_empty() {
        status
    } else {
        [at, status].sentences()
    }
}

#[component]
pub fn Search(
    form: SearchForm,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_open: Callback<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// The field is ready to type in when the screen opens.
    #[prop(optional)]
    focus: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    if focus {
        Effect::new(move |_| {
            request_animation_frame(|| {
                if let Some(field) = document()
                    .query_selector(".se .field-input")
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = field.focus();
                }
            });
        });
    }
    let whens = Signal::derive(move || {
        ["week", "month", "past"]
            .map(|k| {
                (
                    k.to_string(),
                    t(ui.lang.get(), &format!("se-when-{k}"), None),
                )
            })
            .to_vec()
    });
    let opens =
        Signal::derive(move || vec![("open".to_string(), t(ui.lang.get(), "se-open", None))]);
    let results = move || match form.state.get() {
        SearchState::Recent => {
            let recent = form.recent.get();
            (!recent.is_empty())
                .then(|| {
                    view! {
                        <section class="se-recent">
                            <h2 class="t-label-regular se-recent-title">{tr("palette-recent")}</h2>
                            {recent.into_iter().map(|r| {
                                let words = r.clone();
                                view! {
                                    <button type="button" class="t-body se-recent-row" dir="auto"
                                        on:click=move |_| form.words.set(words.clone())>{r}</button>
                                }
                            }).collect_view()}
                        </section>
                    }
                })
                .into_any()
        }
        SearchState::Searching => view! {
            <div class="se-loading" role="status" aria-label=tr("se-searching")>
                {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        SearchState::Error(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <StateBlock icon=Icon::Alert title=tr("se-error")
                    body=t(ui.lang.get(), "server-error", Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any()
        }
        SearchState::Found(l) if l.is_empty() => {
            let lang = ui.lang.get();
            let words = form.words.with(|w| w.trim().to_string());
            let title = if words.is_empty() {
                t(lang, "se-none", None)
            } else {
                let mut a = FluentArgs::new();
                a.set("query", words);
                t(lang, "palette-none", Some(&a))
            };
            // Past is already chosen: only the way back to everything is left.
            let past = form.when.with(|w| w == "past");
            let (body, label) = if past {
                ("se-none-past", "se-clear")
            } else {
                ("se-none-body", "se-see-past")
            };
            view! {
                <StateBlock icon=Icon::Workshop title=title body=tr(body)
                    action=Box::new(move || view! {
                        <Button label=tr(label) kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| {
                                form.open.set(String::new());
                                if past {
                                    form.when.set(String::new());
                                } else {
                                    form.words.set(String::new());
                                    form.when.set("past".into());
                                }
                            }) />
                    }.into_any()) />
            }
            .into_any()
        }
        SearchState::Found(l) => {
            let lang = ui.lang.get();
            let rows = l
                .into_iter()
                .map(|w| {
                    let caption = line(lang, &w);
                    let id = w.id;
                    view! {
                        <ListRow title=w.name caption=caption end=RowEnd::Nothing
                            on_click=Callback::new(move |_| on_open.run(id.clone())) />
                    }
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }.into_any()
        }
    };
    view! {
        <div class="se" role="search" aria-label=tr("search-workshops") class:se-phone=phone class:se-pc=!phone>
            {phone.then(|| view! {
                <nav class="auth-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <div class="se-body">
                <div class="se-top">
                    <SearchField hint=tr("se-hint") value=form.words clear_label=tr("clear-search") />
                    <Show when=move || offline.get()>
                        <p class="form-message t-label-regular se-offline" role="status">
                            <IconView icon=Icon::Offline size=18 />
                            <span>{tr(if phone { "se-offline" } else { "se-offline-pc" })}</span>
                        </p>
                    </Show>
                    <div class="people-filters">
                        <Filter label=tr("se-when") options=whens value=form.when phone=phone />
                        <Filter label=tr("se-open") options=opens value=form.open phone=phone />
                    </div>
                </div>
                {results}
            </div>
        </div>
    }
}

/// Figma's two Embedded Systems: `#search-{full,recent,none,searching,error,offline}`.
#[cfg(debug_assertions)]
#[component]
pub fn SearchPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let form = SearchForm::new();
    form.recent
        .set(["kicad", "A103", "Lina Kaci"].map(String::from).to_vec());
    if state != "recent" {
        form.words.set(
            if state == "none" {
                "stm32 linux"
            } else {
                "stm32"
            }
            .into(),
        );
    }
    let one = |id: &str, name: &str, first: &str, last: &str, past, status: &str| FoundWorkshop {
        id: id.into(),
        name: name.into(),
        slug: None,
        first: Some(first.into()),
        last: Some(last.into()),
        room: Some("A103".into()),
        past,
        status: Some(status.into()),
        came: past.then_some(21),
    };
    form.state.set(match state.as_str() {
        "recent" => SearchState::Recent,
        "none" => SearchState::Found(vec![]),
        "searching" => SearchState::Searching,
        "error" => SearchState::Error("D-503".into()),
        _ => SearchState::Found(vec![
            one(
                "a",
                "Embedded Systems",
                "2026-12-08",
                "2026-12-13",
                false,
                "applied",
            ),
            one(
                "b",
                "Embedded Systems 2025",
                "2025-12-02",
                "2025-12-13",
                true,
                "closed",
            ),
        ]),
    });
    let offline = state == "offline";
    let pc = use_pc();
    let page = move |phone: bool| {
        view! {
            <Search form=form phone=phone offline=offline on_open=Callback::new(|_| ())
                on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || page(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::Media])
                selected=RwSignal::new("workshops")>
                {page(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, name: &str, day: &str, ends: Option<&str>, room: &str) -> WeekItem {
        WeekItem {
            workshop: id.into(),
            name: name.into(),
            slug: None,
            session: None,
            title: None,
            day: day.into(),
            ends_day: ends.map(String::from),
            starts: None,
            room: Some(room.into()),
            status: "open".into(),
        }
    }

    #[test]
    fn saved_workshops_are_searched_as_the_database_does() {
        let l = [
            item("a", "Électronique", "2026-12-08", None, "A103"),
            item("a", "Électronique", "2026-12-13", None, "A103"),
            item("b", "Git", "2026-12-01", Some("2026-12-02"), "B12"),
        ];
        let today = Day::parse("2026-12-07").unwrap();
        let ids = |words: &str, when: &str, open| {
            search_saved(&l, words, when, open, today)
                .into_iter()
                .map(|w| w.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("", "", false), ["a", "b"]);
        assert_eq!(ids("ELECTRO a103", "", false), ["a"]);
        assert_eq!(ids("git a103", "", false), Vec::<String>::new());
        assert_eq!(ids("", "past", false), ["b"]);
        assert_eq!(ids("", "week", false), ["a"]);
        assert_eq!(ids("", "month", false), ["a", "b"]);
        assert_eq!(ids("", "", true), ["a"]);
        let a = &search_saved(&l, "electro", "", false, today)[0];
        assert_eq!(
            line(Lang::En, a).replace(['\u{2068}', '\u{2069}'], ""),
            "Tue 8 to Sun 13 Dec, A103. Open to apply"
        );
        let mut past = search_saved(&l, "", "past", false, today)[0].clone();
        assert!(line(Lang::En, &past).starts_with("Past, "));
        past.came = Some(21);
        let says = |lang| line(lang, &past).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(says(Lang::En), "Past, 21 attended");
        assert_eq!(says(Lang::Fr), "Passé, 21 présents");
    }

    #[test]
    fn recent_searches_show_once_newest_first() {
        let mut r = vec!["kicad".to_string(), "A103".into()];
        remember(&mut r, " KiCad ");
        remember(&mut r, "  ");
        assert_eq!(r, ["KiCad", "A103"]);
        for w in ["1", "2", "3", "4"] {
            remember(&mut r, w);
        }
        assert_eq!(r.len(), 5);
    }
}
