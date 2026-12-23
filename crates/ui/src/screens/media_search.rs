//! P5.13 Search pictures (phone 190:30284, PC 190:30664; R61): one field for a workshop, a
//! session, a date or a person. What is chosen becomes a term; the pictures match all of
//! them, or any of them. People only for whoever may search by person (R91).
//!
//! The albums, sessions and days are matched here, not in the database, so that "6 dec",
//! "6 déc" and "6 ديسمبر" all find the same day.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::media::{Places, Tile};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, SearchField, SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::deleting::{Choosing, SelectBar, left};
use crate::screens::media::{MediaTile, Thumbs, how_many, kind_and_month, load_error};
use crate::screens::no_posts::Finder;
use crate::screens::search::plain;

/// One thing searched for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// "album", "session", "day" or "person", as the database takes it.
    pub kind: &'static str,
    /// Its id; a day's is "2026-12-06".
    pub id: String,
    pub name: String,
    /// A session's number.
    pub n: Option<u32>,
}

impl Term {
    pub fn label(&self, lang: Lang) -> String {
        match (self.kind, self.n) {
            ("day", _) => Day::parse(&self.id)
                .map(|d| d.format_with_weekday(lang))
                .unwrap_or_default(),
            (_, Some(n)) => {
                let mut a = FluentArgs::new();
                a.set("name", self.name.clone());
                a.set("n", n);
                t(lang, "mu-place", Some(&a))
            }
            _ => self.name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundState {
    Loading,
    Error(String),
    Ready(Vec<Tile>),
}

/// Kept by the app, so that coming back from a picture finds the same search.
#[derive(Clone, Copy)]
pub struct PictureSearch {
    /// The field, and the people it finds.
    pub finder: Finder,
    pub terms: RwSignal<Vec<Term>>,
    /// Any of them, instead of all.
    pub any: RwSignal<bool>,
    pub places: RwSignal<Option<Places>>,
    pub found: RwSignal<FoundState>,
    /// The phone's page.
    pub open: RwSignal<bool>,
}

impl PictureSearch {
    pub fn new() -> Self {
        Self {
            finder: Finder::new(),
            terms: RwSignal::new(Vec::new()),
            any: RwSignal::new(false),
            places: RwSignal::new(None),
            found: RwSignal::new(FoundState::Loading),
            open: RwSignal::new(false),
        }
    }

    pub fn clear(&self) {
        self.finder.words.set(String::new());
        self.terms.set(Vec::new());
        self.any.set(false);
        self.open.set(false);
    }

    fn pick(&self, term: Term) {
        self.terms.update(|v| v.push(term));
        self.finder.words.set(String::new());
    }
}

/// Every word typed is somewhere in the text; a number starts one of its numbers, so "6"
/// finds the 6th and not the 16th.
fn matches(text: &str, typed: &str) -> bool {
    let text = plain(text).replace(['\u{2068}', '\u{2069}'], "");
    let split = |s: &str| {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| {
                // "06/12" is the 6th, too.
                let bare = w.trim_start_matches('0');
                if bare.is_empty() || !w.chars().all(|c| c.is_ascii_digit()) {
                    w.to_string()
                } else {
                    bare.to_string()
                }
            })
            .collect::<Vec<_>>()
    };
    let has = split(&text);
    let typed = split(&plain(typed));
    !typed.is_empty()
        && typed.iter().all(|w| {
            if w.chars().all(|c| c.is_ascii_digit()) {
                has.iter()
                    .any(|h| h == w || (w.len() > 2 && h.starts_with(w.as_str())))
            } else {
                text.contains(w.as_str())
            }
        })
}

/// A heading and its rows: what it is, and what is said at the row's end.
pub type Group = (&'static str, Vec<(Term, String)>);

/// What the typed words may mean, by kind; what is already chosen isn't offered again.
pub fn suggest(
    lang: Lang,
    places: &Places,
    people: &[FoundPerson],
    typed: &str,
    chosen: &[Term],
    today: &str,
) -> Vec<Group> {
    if typed.trim().is_empty() {
        return Vec::new();
    }
    let new = |t: &Term| !chosen.iter().any(|c| c.kind == t.kind && c.id == t.id);
    let people = people
        .iter()
        .map(|p| {
            let user = p.username.as_ref();
            (
                Term {
                    kind: "person",
                    id: p.id.clone(),
                    name: p.name.clone(),
                    n: None,
                },
                user.map(|u| format!("\u{2066}@{u}\u{2069}"))
                    .unwrap_or_default(),
            )
        })
        .filter(|(t, _)| new(t));
    let albums = places.albums.iter().map(|a| {
        (
            Term {
                kind: "album",
                id: a.id.clone(),
                name: a.name.clone(),
                n: None,
            },
            kind_and_month(lang, &a.kind, &a.day),
        )
    });
    // This year's days go without the year.
    let short = |iso: &str| {
        Day::parse(iso).map(|d| {
            if iso.get(..4) == today.get(..4) {
                d.short_with_weekday(lang)
            } else {
                d.format_with_weekday(lang)
            }
        })
    };
    let sessions = places.sessions.iter().map(|s| {
        (
            Term {
                kind: "session",
                id: s.id.clone(),
                name: s.name.clone(),
                n: Some(s.n),
            },
            s.day.as_deref().and_then(short).unwrap_or_default(),
        )
    });
    let days = places.days.iter().map(|d| {
        (
            Term {
                kind: "day",
                id: d.day.clone(),
                name: String::new(),
                n: None,
            },
            how_many(lang, d.pictures, d.videos).unwrap_or_default(),
        )
    });
    let named = |t: &Term| new(t) && matches(&t.label(lang), typed);
    // "6 Dec 2026" as written, and 6/12/2026.
    let dated = |t: &Term| {
        let numbers = Day::parse(&t.id)
            .map(|d| format!("{} {} {}", d.day, d.month, d.year))
            .unwrap_or_default();
        new(t) && (matches(&t.label(lang), typed) || matches(&numbers, typed))
    };
    [
        ("ms-people", people.take(5).collect::<Vec<_>>()),
        (
            "md-albums",
            albums.filter(|(t, _)| named(t)).take(5).collect(),
        ),
        (
            "ms-sessions",
            sessions.filter(|(t, _)| named(t)).take(6).collect(),
        ),
        ("ms-dates", days.filter(|(t, _)| dated(t)).take(5).collect()),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .collect()
}

/// The suggestions under the field, each kind in its card.
#[component]
fn Suggestions(search: PictureSearch, #[prop(into)] today: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let groups = Memo::new(move |_| {
        let typed = search.finder.words.get();
        search.places.with(|p| {
            p.as_ref().map(|p| {
                search.finder.found.with(|people| {
                    search
                        .terms
                        .with(|c| suggest(ui.lang.get(), p, people, &typed, c, &today))
                })
            })
        })
    });
    move || {
        let lang = ui.lang.get();
        match groups.get() {
            // Still on their way.
            None => view! { <div role="status" aria-label=t(lang, "md-loading", None)><SkeletonRow /></div> }.into_any(),
            Some(g) if g.is_empty() => {
                view! { <p class="t-body ms-nothing" role="status">{t(lang, "ms-nothing", None)}</p> }.into_any()
            }
            Some(g) => g
                .into_iter()
                .map(|(key, rows)| {
                    view! {
                        <h2 class="t-label ms-kind">{t(lang, key, None)}</h2>
                        <div class="list-card">
                            {rows.into_iter().map(|(term, end)| {
                                let label = term.label(lang);
                                view! {
                                    <button type="button" class="row row-button ms-row" on:click=move |_| search.pick(term.clone())>
                                        <span class="row-text t-body">{label}</span>
                                        <span class="row-value t-body">{end}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                })
                .collect_view()
                .into_any(),
        }
    }
}

/// The field at the top of Media. On PC the suggestions open under it, over the list; a
/// phone opens the search's own page.
#[component]
pub fn SearchBox(search: PictureSearch, phone: bool, #[prop(into)] today: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    if phone {
        return view! {
            <button type="button" class="field-box search ms-opens" on:click=move |_| search.open.set(true)>
                <IconView icon=Icon::Search size=20 />
                <span class="t-body">{tr("md-search")}</span>
            </button>
        }
        .into_any();
    }
    let words = search.finder.words;
    let typing = Memo::new(move |_| words.with(|w| !w.trim().is_empty()));
    let today = StoredValue::new(today);
    let anchor = NodeRef::<leptos::html::Div>::new();
    view! {
        <div class="ms-anchor" node_ref=anchor on:keydown=move |ev| match ev.key().as_str() {
            "Escape" if typing.get_untracked() => {
                ev.prevent_default();
                words.set(String::new());
            }
            "Enter" => pick_first(&ev, anchor.get_untracked().map(Into::into)),
            _ => {}
        }>
            <SearchField hint=tr("md-search") value=words clear_label=tr("search-clear") />
            <Show when=move || typing.get()>
                <div class="menu-away" on:click=move |_| words.set(String::new())></div>
                <div class="ms-panel"><Suggestions search=search today=today.get_value() /></div>
            </Show>
        </div>
    }
    .into_any()
}

/// Enter in the field takes the first suggestion.
fn pick_first(ev: &leptos::ev::KeyboardEvent, within: Option<web_sys::Element>) {
    use wasm_bindgen::JsCast;
    let in_field = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        .is_some();
    if !in_field || ev.is_composing() {
        return;
    }
    ev.prevent_default();
    if let Some(row) = within
        .and_then(|w| w.query_selector(".ms-row").ok().flatten())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        row.click();
    }
}

/// What is searched for and the pictures found: beside the list on PC, and under the field
/// on the phone's page.
#[component]
pub fn PictureResults(
    search: PictureSearch,
    phone: bool,
    thumbs: Thumbs,
    /// A picture, and all those found with it.
    on_open: Callback<(String, Vec<String>)>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let terms = search.terms;
    let several = Memo::new(move |_| terms.with(|v| v.len() > 1));
    let choosing = Choosing {
        on: RwSignal::new(false),
        picked: RwSignal::new(Vec::new()),
    };
    let rows = move || {
        let lang = ui.lang.get();
        terms
            .get()
            .into_iter()
            .map(|term| {
                let label = term.label(lang);
                let mut a = FluentArgs::new();
                a.set("name", label.clone());
                view! {
                    <div class="ms-term">
                        <span class="t-body">{label}</span>
                        <button type="button" class="tg-off" aria-label=t(lang, "mf-without", Some(&a))
                            on:click=move |_| terms.update(|v| v.retain(|x| *x != term))>
                            <IconView icon=Icon::Close size=19 />
                        </button>
                    </div>
                }
            })
            .collect_view()
    };
    let mode = move |any: bool, key: &'static str| {
        view! {
            <button type="button" class="pq-segment t-label"
                aria-selected=move || if search.any.get() == any { "true" } else { "false" }
                on:click=move |_| search.any.set(any)>{tr(key)}</button>
        }
    };
    let count = move || {
        search.found.with(|f| match f {
            FoundState::Ready(v) => {
                let v = left(v.clone());
                let lang = ui.lang.get();
                let videos = v.iter().filter(|x| x.kind == "video").count() as u32;
                how_many(lang, v.len() as u32 - videos, videos).or_else(|| {
                    let mut a = FluentArgs::new();
                    a.set("n", 0);
                    Some(t(lang, "md-pictures", Some(&a)))
                })
            }
            _ => None,
        })
    };
    let wall = move || {
        match search.found.get() {
        FoundState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")><SkeletonCard /><SkeletonCard /></div>
        }
        .into_any(),
        FoundState::Error(code) => load_error(ui.lang.get(), "ms-error", code, on_retry),
        FoundState::Ready(v) if left(v.clone()).is_empty() => {
            let all = several.get() && !search.any.get();
            view! {
                <StateBlock icon=Icon::Workshop title=tr(if all { "ms-none-all" } else { "mf-no-match" }) body="" />
                {all.then(|| view! {
                    <div class="ms-any">
                        <Button label=tr("ms-show-any") kind=ButtonKind::Secondary on_click=Callback::new(move |_| search.any.set(true)) />
                    </div>
                })}
            }
            .into_any()
        }
        FoundState::Ready(v) => {
            let v = left(v);
            let all = StoredValue::new(v.iter().map(|x| x.id.clone()).collect::<Vec<_>>());
            view! {
                <div class="md-wall">
                    {v.into_iter().map(|x| {
                        let (id, item) = (x.id.clone(), x.id.clone());
                        view! {
                            <button type="button" class="md-open" data-item=item
                                on:click=move |_| on_open.run((id.clone(), all.get_value()))>
                                <MediaTile tile=x thumbs=thumbs />
                            </button>
                        }
                    }).collect_view()}
                </div>
            }
            .into_any()
        }
    }
    };
    view! {
        <section class=if phone { "ms ms-phone" } else { "ms md-album-pc" }>
            {(!phone).then(|| view! { <h2 class="t-title ms-title">{tr("ms-title")}</h2> })}
            <div class="ms-terms">{rows}</div>
            <div class="ms-mode">
                <Show when=move || several.get()>
                    <div class="pq-segments">{mode(false, "ms-all")}{mode(true, "ms-any")}</div>
                </Show>
                <span class="t-label-regular ms-count" role="status">{count}</span>
            </div>
            {wall}
            // One opened from here and deleted: Undo.
            <SelectBar choosing=choosing phone=phone edits=false />
        </section>
    }
}

/// The phone's page: the field, then what it finds.
#[component]
pub fn SearchPage(
    search: PictureSearch,
    #[prop(into)] today: String,
    thumbs: Thumbs,
    on_open: Callback<(String, Vec<String>)>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let words = search.finder.words;
    let typing = Memo::new(move |_| words.with(|w| !w.trim().is_empty()));
    let today = StoredValue::new(today);
    let page = NodeRef::<leptos::html::Div>::new();
    // Opened to type; back from a picture it stays on what was found.
    Effect::new(move |done: Option<bool>| {
        let Some(p) = page.get() else { return false };
        if done != Some(true) && search.terms.with_untracked(Vec::is_empty) {
            request_animation_frame(move || {
                use wasm_bindgen::JsCast;
                if let Some(i) = p
                    .query_selector("input")
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = i.focus();
                }
            });
        }
        true
    });
    view! {
        <div class="ms-page" node_ref=page on:keydown=move |ev| if ev.key() == "Enter" {
            pick_first(&ev, page.get_untracked().map(Into::into))
        }>
            <nav class="auth-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| search.clear()) /></nav>
            <div class="ms-body">
                <SearchField hint=tr("md-search") value=words clear_label=tr("search-clear") />
                <Show when=move || typing.get() fallback=move || view! {
                    <Show when=move || search.terms.with(|v| !v.is_empty())>
                        <PictureResults search=search phone=true thumbs=thumbs on_open=on_open on_retry=on_retry />
                    </Show>
                }>
                    <Suggestions search=search today=today.get_value() />
                </Show>
            </div>
        </div>
    }
}

/// Debug pages: Figma's search, at `#media-search{workshop,person,date,all,any,none,nothing,
/// loading,error}`.
#[cfg(debug_assertions)]
pub(crate) fn debug_search(state: &str, tiles: Vec<Tile>) -> PictureSearch {
    use wameedh_supa::media::{PlaceAlbum, PlaceDay, PlaceSession};
    let s = PictureSearch::new();
    let album = |id: &str, kind: &str, name: &str, day: &str| PlaceAlbum {
        id: id.into(),
        kind: kind.into(),
        name: name.into(),
        day: day.into(),
    };
    let session = |n: u32, day: &str| PlaceSession {
        id: format!("s{n}"),
        name: "Embedded Systems".into(),
        n,
        day: Some(day.into()),
    };
    let day = |day: &str, pictures: u32| PlaceDay {
        day: day.into(),
        pictures,
        videos: 0,
    };
    s.places.set(Some(Places {
        albums: vec![
            album("e", "workshop", "Embedded Systems", "2026-12-06"),
            album("w", "event", "Welcome day 2026", "2026-10-04"),
        ],
        sessions: vec![
            session(1, "2026-11-29"),
            session(2, "2026-12-06"),
            session(3, "2026-12-10"),
        ],
        days: vec![
            day("2026-12-10", 24),
            day("2026-12-06", 61),
            day("2026-10-04", 96),
        ],
    }));
    let Some(state) = state.strip_prefix("search") else {
        return s;
    };
    s.open.set(true);
    match state {
        "workshop" => s.finder.words.set("emb".into()),
        "date" => s.finder.words.set("6 12".into()),
        "nothing" => s.finder.words.set("zzz".into()),
        "person" => {
            s.finder.words.set("ami".into());
            s.finder.found.set(
                [
                    ("1", "Amina Belkacem", "amina.bk"),
                    ("2", "Amine Kaci", "amine.k"),
                ]
                .map(|(id, name, user)| FoundPerson {
                    id: id.into(),
                    name: name.into(),
                    username: Some(user.into()),
                })
                .to_vec(),
            );
        }
        _ => {
            s.terms.set(vec![
                Term {
                    kind: "session",
                    id: "s2".into(),
                    name: "Embedded Systems".into(),
                    n: Some(2),
                },
                Term {
                    kind: "person",
                    id: "1".into(),
                    name: "Amina Belkacem".into(),
                    n: None,
                },
            ]);
            s.any.set(state == "any");
            s.found.set(match state {
                "none" => FoundState::Ready(Vec::new()),
                "loading" => FoundState::Loading,
                "error" => FoundState::Error("D-503".into()),
                _ => FoundState::Ready(tiles),
            });
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::media::{PlaceAlbum, PlaceDay, PlaceSession};

    fn places() -> Places {
        Places {
            albums: vec![PlaceAlbum {
                id: "e".into(),
                kind: "workshop".into(),
                name: "Embedded Systems".into(),
                day: "2026-12-06".into(),
            }],
            sessions: (1..=2)
                .map(|n| PlaceSession {
                    id: format!("s{n}"),
                    name: "Embedded Systems".into(),
                    n,
                    day: Some(format!("2026-12-0{n}")),
                })
                .collect(),
            days: ["2026-12-06", "2026-12-16"]
                .map(|d| PlaceDay {
                    day: d.into(),
                    pictures: 61,
                    videos: 0,
                })
                .to_vec(),
        }
    }

    fn found(lang: Lang, typed: &str, chosen: &[Term]) -> Vec<String> {
        suggest(lang, &places(), &[], typed, chosen, "2026-12-23")
            .into_iter()
            .flat_map(|(_, rows)| rows)
            .map(|(t, _)| t.id)
            .collect()
    }

    #[test]
    fn a_name_finds_the_album_and_its_sessions() {
        assert_eq!(found(Lang::En, "emb", &[]), ["e", "s1", "s2"]);
        assert_eq!(found(Lang::En, "embedded session 2", &[]), ["s2"]);
        assert_eq!(found(Lang::En, "roboko", &[]), Vec::<String>::new());
        assert_eq!(found(Lang::En, " ", &[]), Vec::<String>::new());
    }

    #[test]
    fn a_date_in_words_or_numbers() {
        for (lang, typed) in [
            (Lang::En, "6 dec"),
            (Lang::Fr, "6 déc"),
            (Lang::Fr, "6 dec"),
            (Lang::Ar, "6 ديسمبر"),
            (Lang::En, "06/12"),
            (Lang::En, "6/12/2026"),
        ] {
            assert_eq!(found(lang, typed, &[]), ["2026-12-06"], "{typed}");
        }
        assert_eq!(found(Lang::En, "dec", &[]), ["2026-12-06", "2026-12-16"]);
    }

    #[test]
    fn what_is_chosen_is_not_offered_again() {
        let chosen = Term {
            kind: "album",
            id: "e".into(),
            name: "Embedded Systems".into(),
            n: None,
        };
        assert_eq!(found(Lang::En, "emb", &[chosen]), ["s1", "s2"]);
    }
}
