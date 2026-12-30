//! P5.12 Filter pictures (phone sheet 177:21851, PC panel 177:22185): order, session, type,
//! length and size for everyone; rating, hidden and who is on the picture for the pictures
//! power. What is chosen applies at once; a line over the wall says it, with Clear. Review
//! has the same filter without what its own tabs already do.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::media::{AlbumDay, Tagged, Tile};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, Select, SelectOption, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;

/// The rating boxes, in the order drawn.
const MARKS: [&str; 6] = ["A", "B", "C", "F", "none", "hidden"];
const MB: u64 = 1_000_000;

/// The choices, kept by the app so that coming back from a picture finds them.
#[derive(Clone, Copy)]
pub struct Filter {
    /// "", "oldest", "rating", "longest" or "largest"; "" is the newest first.
    pub order: RwSignal<String>,
    /// "", "picture" or "video".
    pub kind: RwSignal<String>,
    pub length: RwSignal<String>,
    pub size: RwSignal<String>,
    pub by: RwSignal<String>,
    pub marks: [RwSignal<bool>; 6],
    pub people: RwSignal<Vec<Tagged>>,
    /// The albums chosen, in All: each one's id and name. A folder's id is followed by those
    /// of the folders under it, a space between them: they are chosen with it.
    pub albums: RwSignal<Vec<(String, String)>>,
    pub open: RwSignal<bool>,
}

/// What is chosen, to filter with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chosen {
    pub order: String,
    pub kind: String,
    pub length: String,
    pub size: String,
    pub by: String,
    pub marks: Vec<&'static str>,
    pub people: Vec<Tagged>,
    pub albums: Vec<(String, String)>,
}

impl Filter {
    pub fn new() -> Self {
        let empty = || RwSignal::new(String::new());
        Self {
            order: empty(),
            kind: empty(),
            length: empty(),
            size: empty(),
            by: empty(),
            marks: MARKS.map(|_| RwSignal::new(false)),
            people: RwSignal::new(Vec::new()),
            albums: RwSignal::new(Vec::new()),
            open: RwSignal::new(false),
        }
    }

    pub fn chosen(&self) -> Chosen {
        Chosen {
            order: self.order.get(),
            kind: self.kind.get(),
            length: self.length.get(),
            size: self.size.get(),
            by: self.by.get(),
            marks: MARKS
                .into_iter()
                .zip(self.marks)
                .filter(|(_, on)| on.get())
                .map(|(m, _)| m)
                .collect(),
            people: self.people.get(),
            albums: self.albums.get(),
        }
    }

    pub fn clear(&self) {
        for s in [self.order, self.kind, self.length, self.size, self.by] {
            s.set(String::new());
        }
        for m in self.marks {
            m.set(false);
        }
        self.people.set(Vec::new());
        self.albums.set(Vec::new());
    }
}

impl Chosen {
    /// How many things narrow the wall; the order doesn't.
    pub fn count(&self) -> u32 {
        [&self.kind, &self.length, &self.size, &self.by]
            .iter()
            .filter(|s| !s.is_empty())
            .count() as u32
            + (self.marks.len() + self.people.len() + self.albums.len()) as u32
    }

    pub fn plain(&self) -> bool {
        self.order.is_empty() && self.count() == 0
    }

    /// Hidden pictures stay out until Hidden is ticked; with only Hidden ticked, they are all
    /// that shows. Several people: all of them on the picture.
    pub fn matches(&self, x: &Tile) -> bool {
        let marked = if x.hidden {
            self.marks.contains(&"hidden")
        } else {
            self.marks.is_empty() || self.marks.contains(&x.rating.as_deref().unwrap_or("none"))
        };
        let length = match (self.length.as_str(), x.seconds) {
            ("", _) => true,
            ("under1", Some(s)) => s < 60,
            ("over1", Some(s)) => s >= 60,
            ("1to5", Some(s)) => (60..=300).contains(&s),
            ("over5", Some(s)) => s > 300,
            _ => false,
        };
        let size = match (self.size.as_str(), x.size) {
            ("", _) => true,
            ("under10", Some(b)) => b < 10 * MB,
            ("10to100", Some(b)) => (10 * MB..=100 * MB).contains(&b),
            ("over100", Some(b)) => b > 100 * MB,
            _ => false,
        };
        marked
            && length
            && size
            && (self.kind.is_empty() || self.kind == x.kind)
            && (self.by.is_empty() || x.by.as_ref() == Some(&self.by))
            && (self.albums.is_empty()
                || self
                    .albums
                    .iter()
                    .any(|(id, _)| id.split(' ').any(|id| x.album.as_deref() == Some(id))))
            && self
                .people
                .iter()
                .all(|p| x.people.iter().any(|y| y.id == p.id))
    }

    /// The matching ones, in the chosen order; they come newest first.
    pub fn apply(&self, mut all: Vec<Tile>) -> Vec<Tile> {
        all.retain(|x| self.matches(x));
        match self.order.as_str() {
            "oldest" => all.reverse(),
            "rating" => all.sort_by_key(|x| place(x.rating.as_deref())),
            "longest" => all.sort_by_key(|x| std::cmp::Reverse(x.seconds)),
            "largest" => all.sort_by_key(|x| std::cmp::Reverse(x.size)),
            _ => {}
        }
        all
    }

    /// "Rating A, with Amina Belkacem". `first` goes before the rest (Review's own tab).
    pub fn words(&self, lang: Lang, first: Option<String>) -> String {
        let say = |key: &str, arg: &'static str, v: String| {
            let mut a = FluentArgs::new();
            a.set(arg, v);
            t(lang, key, Some(&a))
        };
        let comma = t(lang, "rv-comma", None);
        let mut parts: Vec<String> = first.into_iter().collect();
        let label = |list: &[(&str, &'static str)], v: &str| {
            list.iter()
                .find(|(k, _)| *k == v && !v.is_empty())
                .map(|(_, key)| t(lang, key, None))
        };
        parts.extend(label(&ORDERS, &self.order));
        let ratings: Vec<&str> = self
            .marks
            .iter()
            .copied()
            .filter(|m| m.len() == 1)
            .collect();
        if !ratings.is_empty() {
            parts.push(say("mf-w-rating", "list", ratings.join(&comma)));
        }
        for (m, key) in [("none", "mf-none"), ("hidden", "md-hidden")] {
            if self.marks.contains(&m) {
                parts.push(t(lang, key, None));
            }
        }
        parts.extend(label(&KINDS, &self.kind));
        parts.extend(label(&LENGTHS, &self.length));
        parts.extend(label(&SIZES, &self.size));
        let and = |a: String, b: String| {
            let mut args = FluentArgs::new();
            args.set("a", a);
            args.set("b", b);
            t(lang, "mf-and", Some(&args))
        };
        let albums = self.albums.iter().map(|(_, n)| n.clone()).reduce(and);
        parts.extend(albums.map(|n| say("mf-w-from", "names", n)));
        let names = self.people.iter().map(|p| p.name.clone()).reduce(and);
        parts.extend(names.map(|n| say("mf-w-with", "names", n)));
        if !self.by.is_empty() {
            parts.push(say("mf-w-by", "name", self.by.clone()));
        }
        parts
            .iter()
            .enumerate()
            .map(|(n, p)| first_letter(p, n == 0))
            .collect::<Vec<_>>()
            .join(&comma)
    }
}

/// Ratings in order, not rated last.
pub fn place(rating: Option<&str>) -> usize {
    MARKS
        .iter()
        .position(|m| Some(*m) == rating)
        .unwrap_or(MARKS.len())
}

/// Big at the start of the line, small after a comma. "A, B" and names keep theirs.
fn first_letter(s: &str, big: bool) -> String {
    let mut c = s.chars();
    let Some(f) = c.next() else {
        return String::new();
    };
    if big {
        f.to_uppercase().chain(c).collect()
    } else {
        f.to_lowercase().chain(c).collect()
    }
}

const ORDERS: [(&str, &str); 5] = [
    ("", "mf-newest"),
    ("oldest", "mf-oldest"),
    ("rating", "mf-by-rating"),
    ("longest", "mf-longest"),
    ("largest", "mf-largest"),
];
const KINDS: [(&str, &str); 3] = [
    ("", "md-all"),
    ("picture", "mf-pictures"),
    ("video", "mf-videos"),
];
const LENGTHS: [(&str, &str); 5] = [
    ("", "mf-any"),
    ("under1", "mf-under-1"),
    ("over1", "mf-over-1"),
    ("1to5", "mf-1-to-5"),
    ("over5", "mf-over-5"),
];
const SIZES: [(&str, &str); 4] = [
    ("", "mf-any"),
    ("under10", "mf-under-10"),
    ("10to100", "mf-10-to-100"),
    ("over100", "mf-over-100"),
];

/// The line over a filtered wall, and Clear.
#[component]
pub(crate) fn FilterLine(#[prop(into)] text: Signal<String>, filter: Filter) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || t(ui.lang.get(), "mf-clear", None));
    view! {
        <div class="mf-line">
            <p class="t-label-regular" role="status">{text}</p>
            <Button label=label kind=ButtonKind::Quiet on_click=Callback::new(move |_| filter.clear()) />
        </div>
    }
}

/// The Filter button and what it opens.
#[component]
pub(crate) fn MediaFilter(
    filter: Filter,
    phone: bool,
    /// All the filter chooses among.
    #[prop(into)]
    tiles: Signal<Vec<Tile>>,
    /// How many match now.
    #[prop(into)]
    shown: Signal<u32>,
    /// The pictures power: rating, hidden and people.
    #[prop(into)]
    runs: Signal<bool>,
    /// Review's tabs already choose the rating, the hidden ones and the session.
    #[prop(optional)]
    review: bool,
    /// One of Review's tabs narrows it too, and counts once something else does.
    #[prop(optional, into)]
    tab: Signal<bool>,
    #[prop(optional_no_strip)] session: Option<RwSignal<Option<String>>>,
    #[prop(optional, into)] days: Signal<Vec<AlbumDay>>,
    /// All of the club's pictures: the albums to choose among, their ids and names.
    #[prop(optional, into)]
    albums: Signal<Vec<(String, String)>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = filter.open;
    let label = Signal::derive(move || {
        let n = filter.chosen().count();
        if phone || n == 0 {
            return t(ui.lang.get(), "md-filter", None);
        }
        let mut a = FluentArgs::new();
        a.set("n", n + u32::from(tab.get()));
        t(ui.lang.get(), "mf-filter-n", Some(&a))
    });
    let fields = move || {
        view! { <Fields filter=filter tiles=tiles runs=runs review=review session=session days=days albums=albums /> }
    };
    let show = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", shown.get());
        t(ui.lang.get(), "mf-show", Some(&a))
    });
    let actions = move || {
        view! {
            <Button label=tr("mf-clear") kind=ButtonKind::Quiet on_click=Callback::new(move |_| filter.clear()) />
            <Button label=show on_click=Callback::new(move |_| open.set(false)) />
        }
    };
    let button = view! { <Button label=label kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.update(|o| *o = !*o)) /> };
    if phone {
        view! {
            {button}
            <Sheet open=open title=tr("md-filter") form=true tall=true
                actions=Box::new(move || actions().into_any())>{fields()}</Sheet>
        }
        .into_any()
    } else {
        view! {
            <div class="menu-anchor"
                on:keydown=move |ev| {
                    // Esc in one of its lists closes that list only.
                    use wasm_bindgen::JsCast;
                    let in_list = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                        .is_some_and(|e| e.closest(".menu").ok().flatten().is_some());
                    if ev.key() == "Escape" && !in_list {
                        open.set(false);
                    }
                }>
                {button}
                <Show when=move || open.get()>
                    <div class="menu-away" on:click=move |_| open.set(false)></div>
                    <div class="mf-panel" role="dialog" aria-label=tr("md-filter")>
                        <h2 class="t-headline">{tr("md-filter")}</h2>
                        {fields()}
                        <div class="mf-actions">{actions()}</div>
                    </div>
                </Show>
            </div>
        }
        .into_any()
    }
}

#[component]
fn Fields(
    filter: Filter,
    tiles: Signal<Vec<Tile>>,
    runs: Signal<bool>,
    review: bool,
    session: Option<RwSignal<Option<String>>>,
    days: Signal<Vec<AlbumDay>>,
    albums: Signal<Vec<(String, String)>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let options = move |list: &'static [(&'static str, &'static str)]| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            list.iter()
                .filter(|(v, _)| *v != "rating" || runs.get())
                .map(|(v, key)| SelectOption {
                    value: v.to_string(),
                    label: t(lang, key, None),
                })
                .collect::<Vec<_>>()
        })
    };
    // The session is the same choice as the tabs over the wall.
    let of = RwSignal::new(String::new());
    if let Some(session) = session {
        Effect::new(move |_| {
            let v = session.get().unwrap_or_default();
            if of.get_untracked() != v {
                of.set(v);
            }
        });
        Effect::new(move |was: Option<String>| {
            let v = of.get();
            if was.is_some_and(|w| w != v) && session.get_untracked().unwrap_or_default() != v {
                session.set((!v.is_empty()).then(|| v.clone()));
            }
            v
        });
    }
    let sessions = Signal::derive(move || {
        let lang = ui.lang.get();
        let all = SelectOption {
            value: String::new(),
            label: t(lang, "mf-all-sessions", None),
        };
        std::iter::once(all)
            .chain(days.get().into_iter().map(|d| {
                let mut a = FluentArgs::new();
                a.set("n", d.n);
                SelectOption {
                    value: d.id,
                    label: t(lang, "md-session", Some(&a)),
                }
            }))
            .collect::<Vec<_>>()
    });
    let photographers = Signal::derive(move || {
        let mut names: Vec<String> =
            tiles.with(|v| v.iter().filter_map(|x| x.by.clone()).collect());
        names.sort_by_key(|n| n.to_lowercase());
        names.dedup();
        let anyone = SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "mf-anyone", None),
        };
        std::iter::once(anyone)
            .chain(names.into_iter().map(|n| SelectOption {
                value: n.clone(),
                label: n,
            }))
            .collect::<Vec<_>>()
    });
    // Only those already on one of these pictures, the most tagged first.
    let tagged = Memo::new(move |_| {
        let mut all: Vec<(Tagged, u32)> = Vec::new();
        tiles.with(|v| {
            for p in v.iter().flat_map(|x| &x.people) {
                match all.iter_mut().find(|(q, _)| q.id == p.id) {
                    Some((_, n)) => *n += 1,
                    None => all.push((p.clone(), 1)),
                }
            }
        });
        all.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        all.into_iter().map(|(p, _)| p).collect::<Vec<_>>()
    });
    let finder = Finder::new();
    let adding = RwSignal::new(false);
    Effect::new(move |_| {
        if !adding.get() {
            return;
        }
        let q = finder.words.get().trim().to_lowercase();
        let on = filter.people.get();
        let found: Vec<FoundPerson> = tagged.with(|v| {
            v.iter()
                .filter(|p| p.name.to_lowercase().contains(&q) && !on.iter().any(|o| o.id == p.id))
                .take(6)
                .map(|p| FoundPerson {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    username: None,
                    ..Default::default()
                })
                .collect()
        });
        finder.none.set(found.is_empty() && !q.is_empty());
        finder.found.set(found);
    });
    let add = Callback::new(move |p: FoundPerson| {
        filter.people.update(|v| {
            v.push(Tagged {
                id: p.id,
                name: p.name,
                no_posts: false,
            })
        });
        finder.words.set(String::new());
        adding.set(false);
    });
    let off = move |name: String, on_click: Callback<()>| {
        let mut a = FluentArgs::new();
        a.set("name", name.clone());
        view! {
            <div class="tg-row">
                <span class="t-body">{name}</span>
                <button type="button" class="tg-off" aria-label=t(ui.lang.get(), "mf-without", Some(&a))
                    on:click=move |_| on_click.run(())>
                    <IconView icon=Icon::Close size=19 />
                </button>
            </div>
        }
    };
    let mark = move |n: usize, key: Option<&'static str>| {
        let label = Signal::derive(move || {
            key.map_or_else(|| MARKS[n].to_string(), |k| t(ui.lang.get(), k, None))
        });
        view! {
            <div class="mf-mark" on:click=move |ev| {
                // The words tick the box too; the box itself already does.
                use wasm_bindgen::JsCast;
                let inside = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|e| e.closest(".check").ok().flatten().is_some());
                if !inside { filter.marks[n].update(|on| *on = !*on) }
            }>
                <Checkbox checked=filter.marks[n] label=label />
                <span class="t-body" aria-hidden="true">{label}</span>
            </div>
        }
    };
    view! {
        <div class="mf">
            {(!review).then(|| view! {
                <div class="mf-two">
                    <Select label=tr("mf-order") options=options(&ORDERS) value=filter.order />
                    <Show when=move || days.with(|d| d.len() > 1)>
                        <Select label=tr("mf-session") options=sessions value=of />
                    </Show>
                </div>
            })}
            <Show when=move || !albums.with(Vec::is_empty)>
                <div class="mf-group" role="group" aria-label=tr("md-albums")>
                    <span class="t-label">{tr("md-albums")}</span>
                    <div class="mf-albums">
                        {move || albums.get().into_iter().map(|a| {
                            let (id, name) = a.clone();
                            view! {
                                <label class="wt-person mf-album">
                                    <input type="checkbox" class="check-input"
                                        prop:checked=move || filter.albums.with(|v| v.iter().any(|(q, _)| *q == id))
                                        on:change=move |ev| {
                                            let on = event_target_checked(&ev);
                                            filter.albums.update(|v| {
                                                v.retain(|(q, _)| *q != a.0);
                                                if on {
                                                    v.push(a.clone());
                                                }
                                            });
                                        } />
                                    <span class="check-box" aria-hidden="true"><IconView icon=Icon::Check size=18 /></span>
                                    <span class="t-body wt-name">{name}</span>
                                </label>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </Show>
            <div class="mf-group">
                <span class="t-label" id="mf-type">{tr("mf-type")}</span>
                <div class="pq-segments" role="group" aria-labelledby="mf-type">
                    {KINDS.map(|(v, key)| view! {
                        <button type="button" class="pq-segment t-label"
                            aria-pressed=move || if filter.kind.with(|k| k == v) { "true" } else { "false" }
                            on:click=move |_| filter.kind.set(v.into())>{tr(key)}</button>
                    })}
                </div>
            </div>
            <div class="mf-two">
                <Select label=tr("mf-length") options=options(&LENGTHS) value=filter.length />
                <Select label=tr("mf-size") options=options(&SIZES) value=filter.size />
            </div>
            <Show when=move || runs.get() && !review>
                <div class="mf-group" role="group" aria-label=tr("pi-rating")>
                    <span class="t-label">{tr("pi-rating")}</span>
                    <div class="mf-marks">{(0..4).map(|n| mark(n, None)).collect_view()}</div>
                    <div class="mf-marks">{mark(4, Some("mf-none"))}{mark(5, Some("md-hidden"))}</div>
                </div>
            </Show>
            <Show when=move || runs.get() && !tagged.with(Vec::is_empty)>
                <div class="mf-group">
                    <span class="t-label">{tr("tg-people")}</span>
                    {move || filter.people.get().into_iter().map(|p| {
                        let id = p.id;
                        off(p.name, Callback::new(move |_| filter.people.update(|v| v.retain(|q| q.id != id))))
                    }).collect_view()}
                    <Show when=move || adding.get() fallback=move || view! {
                        <Button label=tr("np-add") kind=ButtonKind::Quiet on_click=Callback::new(move |_| adding.set(true)) />
                    }>
                        <PersonSearch finder=finder label=tr("np-person") help="" free=false open=adding on_pick=add
                            on_enter=Callback::new(|_| ()) />
                    </Show>
                </div>
            </Show>
            <Select label=tr("mf-photographer") options=photographers value=filter.by />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: &str, rating: Option<&str>) -> Tile {
        Tile {
            id: id.into(),
            kind: "picture".into(),
            rating: rating.map(str::to_string),
            ..Default::default()
        }
    }

    fn who(id: &str, name: &str) -> Tagged {
        Tagged {
            id: id.into(),
            name: name.into(),
            no_posts: false,
        }
    }

    fn ids(v: Vec<Tile>) -> String {
        v.into_iter().map(|x| x.id).collect()
    }

    fn all() -> Vec<Tile> {
        let mut hidden = tile("h", Some("A"));
        hidden.hidden = true;
        let mut film = tile("v", None);
        film.kind = "video".into();
        film.seconds = Some(75);
        film.size = Some(120 * MB);
        let mut a = tile("a", Some("A"));
        a.people = vec![who("1", "Amina Belkacem")];
        a.size = Some(4 * MB);
        vec![tile("n", None), tile("b", Some("B")), hidden, film, a]
    }

    #[test]
    fn hidden_pictures_show_only_when_asked_for() {
        let marks = |m: &[&'static str]| Chosen {
            marks: m.to_vec(),
            ..Default::default()
        };
        assert_eq!(ids(Chosen::default().apply(all())), "nbva");
        assert_eq!(ids(marks(&["hidden"]).apply(all())), "h");
        assert_eq!(ids(marks(&["A"]).apply(all())), "a");
        assert_eq!(ids(marks(&["A", "hidden"]).apply(all())), "ha");
        assert_eq!(ids(marks(&["none"]).apply(all())), "nv");
    }

    #[test]
    fn length_size_and_people_narrow_it() {
        let c = |f: fn(&mut Chosen)| {
            let mut c = Chosen::default();
            f(&mut c);
            ids(c.apply(all()))
        };
        assert_eq!(c(|c| c.length = "over1".into()), "v");
        assert_eq!(c(|c| c.length = "over5".into()), "");
        assert_eq!(c(|c| c.size = "over100".into()), "v");
        assert_eq!(c(|c| c.size = "under10".into()), "a");
        assert_eq!(c(|c| c.people = vec![who("1", "Amina Belkacem")]), "a");
        assert_eq!(
            c(|c| c.people = vec![who("1", "Amina Belkacem"), who("2", "Yanis")]),
            ""
        );
    }

    #[test]
    fn several_albums() {
        let of = |id: &str, album: &str| Tile {
            album: Some(album.into()),
            ..tile(id, None)
        };
        let c = Chosen {
            albums: vec![("r".into(), "R".into()), ("t".into(), "T".into())],
            ..Default::default()
        };
        let all = vec![of("1", "r"), of("2", "e"), of("3", "t"), tile("4", None)];
        assert_eq!(ids(c.apply(all)), "13");
    }

    #[test]
    fn the_orders() {
        let by = |o: &str| {
            ids(Chosen {
                order: o.into(),
                ..Default::default()
            }
            .apply(all()))
        };
        assert_eq!(by("oldest"), "avbn");
        assert_eq!(by("rating"), "abnv");
        assert_eq!(by("longest"), "vnba");
        assert_eq!(by("largest"), "vanb");
    }

    #[test]
    fn the_words_over_the_wall() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let c = Chosen {
            marks: vec!["A"],
            people: vec![who("1", "Amina Belkacem")],
            ..Default::default()
        };
        assert_eq!(c.count(), 2);
        let from = Chosen {
            marks: vec!["A", "B"],
            albums: vec![
                ("r".into(), "Roboko 2026".into()),
                ("t".into(), "Trip to Tikjda".into()),
            ],
            ..Default::default()
        };
        assert_eq!(from.count(), 4);
        assert_eq!(
            plain(from.words(Lang::En, None)),
            "Rating A, B, from Roboko 2026 and Trip to Tikjda"
        );
        assert_eq!(
            plain(c.words(Lang::En, None)),
            "Rating A, with Amina Belkacem"
        );
        assert_eq!(
            plain(c.words(Lang::Ar, None)),
            "التقييم A، مع Amina Belkacem"
        );
        let o = Chosen {
            order: "rating".into(),
            ..Default::default()
        };
        assert_eq!(plain(o.words(Lang::En, None)), "Rating, A first");
        assert!(o.count() == 0 && !o.plain());
        let r = Chosen {
            people: c.people.clone(),
            ..Default::default()
        };
        assert_eq!(
            plain(r.words(Lang::En, Some("Not rated".into()))),
            "Not rated, with Amina Belkacem"
        );
    }
}
