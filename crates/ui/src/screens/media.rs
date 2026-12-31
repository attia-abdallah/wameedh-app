//! P5.01 Media (phone 157:204, PC 157:425) and an album (157:313, a member's 157:373).
//! Media is its albums: each one's name, its line and its four newest. An album is a wall
//! of squares, all of it or one session's. What isn't built yet (upload, review, hidden,
//! search, filter, export) has no button: it comes with its own screen.
//!
//! "Don't want to appear in posts" (P5.11) is in the ⋯ menu, not on the page (190:30554;
//! abdallah, 22 Dec).

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::media::{Album, AlbumCard, HiddenGroup, MediaHome, Tile};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SkeletonCard, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::deleting::{Choosing, SelectBar, SelectButton, left};
use crate::screens::media_filter::{Chosen, Filter, FilterLine, MediaFilter, place};
use crate::screens::media_search::{PictureSearch, SearchBox};
use crate::screens::shell::InboxBell;
use crate::shared::load::{Load, load_error};

pub type MediaState = Load<MediaHome>;

pub type AlbumState = Load<Album>;

/// The pictures' small copies, held as object URLs. A tile asks for its own when it comes
/// into view, so a long album loads as it is scrolled.
#[derive(Clone, Copy)]
pub struct Thumbs {
    pub urls: RwSignal<HashMap<String, String>>,
    pub want: Callback<String>,
}

/// What opens the screens around Media; one that is `None` isn't built yet, or isn't for
/// this person, and shows nothing.
#[derive(Clone, Copy, Default)]
pub struct MediaTools {
    pub upload: Option<Callback<()>>,
    /// From an album, with the session shown.
    pub review: Option<Callback<Option<String>>>,
    pub hidden: Option<Callback<()>>,
    /// Every picture together (P5.16).
    pub all: Option<Callback<()>>,
    pub search: Option<PictureSearch>,
    pub filter: Option<Filter>,
    pub export: Option<Callback<()>>,
    /// Tags to confirm, and how many.
    pub tags: Option<(Signal<u32>, Callback<()>)>,
    /// Upload limits, for the Media settings power (abdallah, 22 Dec).
    pub limits: Option<Callback<()>>,
    /// P5.15 Folders; the list's row to it is filled while one shows beside it.
    pub folders: Option<Callback<()>>,
}

/// What All's filter offers: every album and folder, to tick as many as one wants. A folder
/// brings those under it, their ids after its own.
pub fn album_names(lang: Lang, s: &MediaState) -> Vec<(String, String)> {
    let MediaState::Ready(h) = s else {
        return Vec::new();
    };
    let folders = h.folders.iter().map(|f| {
        let mut ids = vec![f.id.as_str()];
        let mut at = 0;
        while let Some(id) = ids.get(at).copied() {
            let under = h.folders.iter().filter(|x| x.parent.as_deref() == Some(id));
            ids.extend(under.map(|x| x.id.as_str()));
            at += 1;
        }
        let parent = h.folders.iter().find(|x| Some(&x.id) == f.parent.as_ref());
        let name = match parent {
            Some(p) => {
                let mut a = FluentArgs::new();
                a.set("name", f.name.clone());
                a.set("folder", p.name.clone());
                t(lang, "fd-name-in", Some(&a))
            }
            None => f.name.clone(),
        };
        (ids.join(" "), name)
    });
    let albums = h.albums.iter().map(|a| (a.id.clone(), a.name.clone()));
    albums.chain(folders).collect()
}

/// "Dec 2026", from "2026-12-06".
pub fn month(lang: Lang, iso: &str) -> String {
    let full = Day::parse(iso).map(|d| d.format(lang)).unwrap_or_default();
    full.split_once(' ')
        .map(|(_, m)| m.to_string())
        .unwrap_or(full)
}

/// "Workshop", "Event", "Folder".
pub fn kind_name(lang: Lang, kind: &str) -> String {
    let key = match kind {
        "event" => "md-event",
        "competition" => "md-competition",
        "trip" => "md-trip",
        "folder" => "md-folder",
        _ => "md-workshop",
    };
    t(lang, key, None)
}

fn kind_args(lang: Lang, kind: &str, day: &str) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    a.set("kind", kind_name(lang, kind));
    a.set("month", month(lang, day));
    a
}

/// "Workshop, Dec 2026".
pub fn kind_and_month(lang: Lang, kind: &str, day: &str) -> String {
    // A folder has no day of its own.
    if kind == "folder" {
        return t(lang, "md-folder", None);
    }
    t(lang, "md-line-empty", Some(&kind_args(lang, kind, day)))
}

/// "146 pictures and 4 videos".
pub fn how_many(lang: Lang, pictures: u32, videos: u32) -> Option<String> {
    let count = |key: &str, n: u32| {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, key, Some(&a))
    };
    match (pictures, videos) {
        (0, 0) => None,
        (p, 0) => Some(count("md-pictures", p)),
        (0, v) => Some(count("md-videos", v)),
        (p, v) => {
            let mut a = FluentArgs::new();
            a.set("pictures", count("md-pictures", p));
            a.set("videos", count("md-videos", v));
            Some(t(lang, "md-both", Some(&a)))
        }
    }
}

fn count_of(lang: Lang, tiles: &[Tile]) -> Option<String> {
    let videos = tiles.iter().filter(|x| x.kind == "video").count() as u32;
    how_many(lang, tiles.len() as u32 - videos, videos)
}

/// "Workshop, Dec 2026. 146 pictures and 4 videos in 3 sessions".
pub fn album_line(lang: Lang, c: &AlbumCard) -> String {
    let what = what_in(lang, c.pictures, c.videos, c.sessions);
    let mut a = kind_args(lang, &c.kind, &c.day);
    if what.is_empty() {
        return t(lang, "md-line-empty", Some(&a));
    }
    a.set("what", what);
    t(lang, "md-line", Some(&a))
}

/// "146 pictures and 4 videos in 3 sessions"; empty when there are none.
pub fn what_in(lang: Lang, pictures: u32, videos: u32, sessions: u32) -> String {
    let Some(what) = how_many(lang, pictures, videos) else {
        return String::new();
    };
    if sessions == 0 {
        return what;
    }
    let mut a = FluentArgs::new();
    a.set("what", what);
    a.set("n", sessions);
    t(lang, "md-in-sessions", Some(&a))
}

/// "1:15", "1:02:09".
pub fn length(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub(crate) fn counted(lang: Lang, key: &str, with_n: &str, n: u32) -> String {
    if n == 0 {
        return t(lang, key, None);
    }
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, with_n, Some(&a))
}

pub(crate) fn offline_note(lang: Lang, key: &str) -> impl IntoView + use<> {
    view! {
        <p class="form-message t-label-regular md-note" role="status">
            <IconView icon=Icon::Offline size=18 />
            <span>{t(lang, key, None)}</span>
        </p>
    }
}

/// Runs once, when `node` first comes into view.
pub(crate) fn when_seen(node: NodeRef<leptos::html::Span>, run: Callback<()>) {
    type Watching = (
        web_sys::IntersectionObserver,
        Closure<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>,
    );
    let watching = StoredValue::new_local(None::<Watching>);
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let seen = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
            move |entries: js_sys::Array, o: web_sys::IntersectionObserver| {
                let shows = entries.iter().any(|e| {
                    e.unchecked_into::<web_sys::IntersectionObserverEntry>()
                        .is_intersecting()
                });
                if shows {
                    o.disconnect();
                    run.run(());
                }
            },
        );
        if let Ok(o) = web_sys::IntersectionObserver::new(seen.as_ref().unchecked_ref()) {
            o.observe(&el);
            watching.set_value(Some((o, seen)));
        }
    });
    on_cleanup(move || {
        let _ = watching.try_update_value(|w| {
            if let Some((o, _)) = w.as_ref() {
                o.disconnect();
            }
        });
    });
}

#[component]
pub(crate) fn MediaTile(tile: Tile, thumbs: Thumbs) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let node = NodeRef::<leptos::html::Span>::new();
    let id = StoredValue::new(tile.id.clone());
    when_seen(
        node,
        Callback::new(move |_| {
            let id = id.get_value();
            if !thumbs.urls.with_untracked(|u| u.contains_key(&id)) {
                thumbs.want.run(id);
            }
        }),
    );
    let url = Memo::new(move |_| thumbs.urls.with(|u| id.with_value(|id| u.get(id).cloned())));
    let plate = tile.seconds.map(length);
    let named = plate.clone();
    let video = tile.kind == "video";
    let label = move || {
        let lang = ui.lang.get();
        if !video {
            return t(lang, "md-picture", None);
        }
        let mut a = FluentArgs::new();
        a.set("length", named.clone().unwrap_or_default());
        t(lang, "md-video", Some(&a))
    };
    view! {
        <span class="md-tile" role="img" aria-label=label node_ref=node>
            {move || url.get().map(|u| view! { <img src=u alt="" /> })}
            {plate.map(|p| view! { <span class="md-length" aria-hidden="true">{p}</span> })}
        </span>
    }
}

/// The albums: a phone's whole tab, or PC's list beside the open album.
/// The head of a page behind the ⋯ menu (P5.09, P5.11, P5.14): the way back and the title on
/// one line beside the albums on PC, the title under it on a phone.
#[component]
pub(crate) fn PaneHead(
    #[prop(into)] title: Signal<String>,
    phone: bool,
    on_back: Callback<()>,
    /// Under the title on PC: "3 names typed by guests".
    #[prop(optional, into)]
    line: Signal<Option<String>>,
    /// At the end of the line on PC.
    #[prop(optional, into)]
    end: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let back = move || {
        let label = Signal::derive(move || t(ui.lang.get(), "go-back", None));
        view! { <IconButton icon=Icon::Back label=label on_click=on_back /> }
    };
    if phone {
        return view! {
            <nav class="auth-nav give-nav md-pane-nav">{back()}</nav>
            <h1 class="t-large-title md-pane-title">{title}</h1>
        }
        .into_any();
    }
    view! {
        <div class="md-pane-head">
            {back()}
            <div class="md-album-text">
                <h2 class="t-title">{title}</h2>
                {move || line.get().map(|l| view! { <p class="t-label-regular">{l}</p> })}
            </div>
            {end.run()}
        </div>
    }
    .into_any()
}

#[component]
pub fn MediaHomeScreen(
    #[prop(into)] state: Signal<MediaState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    tools: MediaTools,
    /// The album open beside the list (PC).
    #[prop(into)]
    open: Signal<Option<String>>,
    thumbs: Thumbs,
    on_album: Callback<AlbumCard>,
    /// How many don't want to appear in posts, once known.
    #[prop(into)]
    no_posts: Signal<Option<u32>>,
    on_no_posts: Callback<()>,
    on_retry: Callback<()>,
    /// The phone's bell.
    #[prop(into)]
    inbox: Signal<u32>,
    on_inbox: Callback<()>,
    /// All or Hidden instead of the albums: a phone shows it here, PC beside the list.
    #[prop(name = "view")]
    shows: RwSignal<MediaView>,
    all_view: ViewFn,
    hidden_view: ViewFn,
    /// Folders shows beside the list.
    #[prop(optional, into)]
    in_folders: Signal<bool>,
    /// "2026-12-22": the search leaves out this year.
    #[prop(into)]
    today: String,
    /// Debug pages: the ⋯ menu open.
    #[prop(optional)]
    menu_shown: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let menu = RwSignal::new(menu_shown);
    let menu_row = move |key: &'static str, n: Option<u32>, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
                {n.map(|n| view! { <span class="md-menu-count">{n.to_string()}</span> })}
            </button>
        }
    };
    let more = move || {
        view! {
            <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" { menu.set(false) }>
                <IconButton icon=Icon::More label=tr("md-more")
                    on_click=Callback::new(move |_| menu.update(|o| *o = !*o)) />
                <Show when=move || menu.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu" role="menu" aria-label=tr("md-more")>
                        {tools.tags.map(|(n, go)| menu_row("md-tags", Some(n.get()), go))}
                        {move || menu_row("np-title", no_posts.get(), on_no_posts)}
                        {tools.limits.map(|go| menu_row("ul-title", None, go))}
                    </div>
                </Show>
            </span>
        }
    };
    let ready = Memo::new(move |_| {
        state.with(|s| matches!(s, MediaState::Ready(h) if !h.albums.is_empty()))
    });
    let counts = move || {
        state.with(|s| match s {
            MediaState::Ready(h) => (h.to_review, h.hidden),
            _ => (0, 0),
        })
    };
    // "Albums" alone would be a choice of one.
    let segments = move || {
        (tools.review.is_some() || tools.hidden.is_some() || tools.all.is_some()).then(|| {
            let lang = ui.lang.get();
            let (review, hidden_n) = counts();
            let word = move |of: MediaView, label: String, go: Callback<()>| {
                view! {
                    <button type="button" class="view t-label" aria-pressed=move || if shows.get() == of { "true" } else { "false" }
                        on:click=move |_| go.run(())>{label}</button>
                }
            };
            view! {
                <div class="views md-segments">
                    {word(MediaView::Albums, t(lang, "md-albums", None), Callback::new(move |_| shows.set(MediaView::Albums)))}
                    {tools.all.map(|go| word(MediaView::All, t(lang, "md-all-media", None), go))}
                    {tools.hidden.map(|go| word(MediaView::Hidden, counted(lang, "md-hidden", "md-hidden-n", hidden_n), go))}
                    // Not a view of this page: it opens the review, so it reads as a link.
                    {tools.review.map(|go| view! {
                        <button type="button" class="view view-link t-label" on:click=move |_| go.run(None)>
                            {counted(lang, "md-to-review", "md-to-review-n", review)}
                            <IconView icon=Icon::Chevron size=16 />
                        </button>
                    })}
                </div>
            }
        })
    };
    // How many are outermost. Whoever can't make one doesn't see a way to none.
    let folders = Memo::new(move |_| {
        state.with(|s| match s {
            MediaState::Error(_) => None,
            MediaState::Loading => Some(None),
            MediaState::Ready(h) => {
                let n = h.folders.iter().filter(|f| f.parent.is_none()).count();
                (n > 0 || tools.upload.is_some()).then_some(Some(n).filter(|n| *n > 0))
            }
        })
    });
    let to_folders = move || {
        let (go, n) = (tools.folders?, folders.get()?);
        Some(view! {
            <button type="button" class="fd-row" on:click=move |_| go.run(())
                aria-current=move || (!phone && in_folders.get()).then_some("true")>
                <IconView icon=Icon::Folder size=24 />
                <span class="t-headline">{tr("fd-title")}</span>
                {n.map(|n| view! { <span class="t-label-regular fd-row-n">{n.to_string()}</span> })}
                <IconView icon=Icon::Chevron size=16 />
            </button>
        })
    };
    let albums = move || match state.get() {
        MediaState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")>
                {phone.then(|| view! { <SkeletonCard /> })}
                {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        MediaState::Error(code) => load_error(ui.lang.get(), "md-error", code, on_retry),
        MediaState::Ready(h) if h.albums.is_empty() => view! {
            <StateBlock icon=Icon::Workshop title=tr("md-empty") body=tr("md-empty-body") />
        }
        .into_any(),
        MediaState::Ready(h) => {
            let lang = ui.lang.get();
            let cards = h
                .albums
                .into_iter()
                .map(|c| {
                    let line = album_line(lang, &c);
                    let id = c.id.clone();
                    let strip = c.strip.clone();
                    let name = c.name.clone();
                    view! {
                        <button type="button" class="md-album-card"
                            aria-current=move || (!phone && open.with(|o| o.as_ref() == Some(&id))).then_some("true")
                            on:click=move |_| on_album.run(c.clone())>
                            <span class=if phone { "t-headline md-album-name" } else { "t-body-strong md-album-name" }>{name}</span>
                            <span class=if phone { "t-label-regular md-album-line" } else { "t-caption md-album-line" }>{line}</span>
                            <span class="md-strip">
                                {strip.into_iter().map(|x| view! { <MediaTile tile=x thumbs=thumbs /> }).collect_view()}
                            </span>
                        </button>
                    }
                })
                .collect_view();
            view! { <div class="md-albums">{cards}</div> }.into_any()
        }
    };
    view! {
        <div class=if phone { "md-home md-home-phone" } else { "md-home md-home-pc" }>
            <div class="md-head">
                <h1 class=if phone { "t-large-title" } else { "t-title" }>{tr("md-title")}</h1>
                {(!phone).then(|| tools.upload.map(|go| view! {
                    <Button label=tr("md-upload") on_click=go />
                }))}
                {more}
                {phone.then(|| view! { <InboxBell count=inbox on_click=on_inbox /> })}
            </div>
            {move || (offline.get() && ready.get()).then(|| offline_note(ui.lang.get(), "md-offline"))}
            {move || (ready.get() && !(phone && shows.get() != MediaView::Albums)).then(|| tools.search.map(|search| view! {
                <SearchBox search=search phone=phone today=today.get_value() />
            }))}
            {segments}
            {move || match shows.get() {
                MediaView::All if phone => all_view.run(),
                MediaView::Hidden if phone => hidden_view.run(),
                _ => view! {
                    {to_folders}
                    {albums}
                    {phone.then(|| tools.upload.map(|go| view! {
                        <div class="md-bar"><Button label=tr("md-upload-pictures") on_click=go /></div>
                    }))}
                }.into_any(),
            }}
        </div>
    }
}

pub type HiddenState = Load<Vec<HiddenGroup>>;

/// P5.05 Hidden (phone 166:4665, PC 453:133859): what members don't see, by album and
/// session. Tap pictures to choose them, and Show again puts them back.
#[component]
pub fn HiddenPictures(
    #[prop(into)] state: Signal<HiddenState>,
    phone: bool,
    /// May put them back.
    #[prop(into)]
    edits: Signal<bool>,
    picked: RwSignal<Vec<String>>,
    #[prop(into)] busy: Signal<bool>,
    /// The code of a change that didn't save.
    #[prop(into)]
    failed: Signal<Option<String>>,
    thumbs: Thumbs,
    on_show: Callback<Vec<String>>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let tile = move |x: Tile| {
        let id = StoredValue::new(x.id.clone());
        let on = move || picked.with(|p| id.with_value(|id| p.contains(id)));
        view! {
            <button type="button" class="md-open md-pick" disabled=move || !edits.get()
                aria-pressed=move || if on() { "true" } else { "false" }
                on:click=move |_| picked.update(|p| {
                    let id = id.get_value();
                    match p.iter().position(|x| *x == id) {
                        Some(at) => { p.remove(at); }
                        None => p.push(id),
                    }
                })>
                <MediaTile tile=x thumbs=thumbs />
            </button>
        }
    };
    let body = move || {
        match state.get() {
        HiddenState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")><SkeletonCard /><SkeletonCard /></div>
        }
        .into_any(),
        HiddenState::Error(code) => load_error(ui.lang.get(), "md-hidden-error", code, on_retry),
        HiddenState::Ready(g) if g.is_empty() => view! {
            <div class="state-block"><IconView icon=Icon::Workshop size=32 /><h2 class="t-headline">{tr("md-hidden-none")}</h2></div>
        }
        .into_any(),
        HiddenState::Ready(mut groups) => {
            for g in &mut groups {
                g.items = left(std::mem::take(&mut g.items));
            }
            groups.retain(|g| !g.items.is_empty());
            let lang = ui.lang.get();
            view! {
                <p class="t-label-regular md-hidden-why">{t(lang, "md-hidden-why", None)}</p>
                {groups.into_iter().map(|g| {
                    let place = match g.n {
                        Some(n) => {
                            let mut a = FluentArgs::new();
                            a.set("name", g.name);
                            a.set("n", n);
                            t(lang, "mu-place", Some(&a))
                        }
                        None => g.name,
                    };
                    view! {
                        <section class="md-hidden-group">
                            <h2 class="t-label">{place}</h2>
                            <div class="md-hidden-wall">{g.items.into_iter().map(tile).collect_view()}</div>
                        </section>
                    }
                }).collect_view()}
            }
            .into_any()
        }
    }
    };
    let choosing = Choosing {
        on: RwSignal::new(false),
        picked,
    };
    let own = ViewFn::from(move || {
        view! {
            <Button label=tr("pi-show") busy=busy on_click=Callback::new(move |_| on_show.run(picked.get_untracked())) />
        }
    });
    let note = move || {
        failed.get().map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular md-note" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{t(ui.lang.get(), "pi-not-saved", Some(&a))}</span>
                </p>
            }
        })
    };
    view! {
        <section class="md-hidden" class:md-hidden-pc=!phone>
            {(!phone).then(|| view! { <h2 class="t-title md-hidden-title">{tr("md-hidden")}</h2> })}
            {note}
            {body}
            <SelectBar choosing=choosing phone=phone tabs=true edits=edits own=Some(own) />
        </section>
    }
}

/// How many tiles are drawn at a time; more come as the end of the wall nears.
const BATCH: usize = 240;

/// A wall of squares. By rating, each rating has its heading (177:22103).
#[component]
pub(crate) fn Wall(
    tiles: Vec<Tile>,
    by_rating: bool,
    thumbs: Thumbs,
    on_open: Option<Callback<(String, Vec<String>)>>,
    /// The picture just looked at: the wall opens where it is.
    last: Option<String>,
    /// While choosing, a press picks the picture instead of opening it.
    choosing: Choosing,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let all: StoredValue<Vec<String>> =
        StoredValue::new(tiles.iter().map(|x| x.id.clone()).collect());
    let total = tiles.len();
    let at = last
        .as_ref()
        .and_then(|id| tiles.iter().position(|x| x.id == *id))
        .unwrap_or(0);
    let limit = RwSignal::new((at / BATCH + 1) * BATCH);
    if let Some(id) = last {
        request_animation_frame(move || {
            if let Ok(Some(e)) =
                document().query_selector(&format!(".md-wall [data-item=\"{id}\"]"))
            {
                e.scroll_into_view_with_bool(false);
            }
        });
    }
    let square = move |x: Tile| {
        let item = x.id.clone();
        let id = StoredValue::new(x.id.clone());
        let pressed = move || {
            choosing.on.get().then(|| {
                let on = choosing.picked.with(|p| id.with_value(|id| p.contains(id)));
                if on { "true" } else { "false" }
            })
        };
        view! {
            <button type="button" class="md-open md-pick" data-item=item aria-pressed=pressed
                on:click=move |_| {
                    if choosing.on.get_untracked() {
                        id.with_value(|id| choosing.toggle(id));
                    } else if let Some(go) = on_open {
                        go.run((id.get_value(), all.get_value()));
                    }
                }>
                <MediaTile tile=x thumbs=thumbs />
            </button>
        }
    };
    // `from` is where these start among all of them.
    let wall_of = move |tiles: Vec<Tile>, from: usize| {
        let batches: Vec<_> = tiles
            .chunks(BATCH)
            .enumerate()
            .map(|(n, c)| {
                let c = StoredValue::new(c.to_vec());
                let drawn = Memo::new(move |_| from + n * BATCH < limit.get());
                view! {
                    <Show when=move || drawn.get()>{c.get_value().into_iter().map(square).collect_view()}</Show>
                }
            })
            .collect();
        view! { <div class="md-wall">{batches}</div> }
    };
    let walls = if by_rating {
        let mut from = 0;
        tiles
            .chunk_by(|x, y| place(x.rating.as_deref()) == place(y.rating.as_deref()))
            .map(|g| {
                let start = from;
                from += g.len();
                let rating = g[0].rating.clone();
                let videos = g.iter().filter(|x| x.kind == "video").count() as u32;
                let pictures = g.len() as u32 - videos;
                let title = move || {
                    let lang = ui.lang.get();
                    let mut args = FluentArgs::new();
                    args.set(
                        "rating",
                        rating.clone().unwrap_or_else(|| t(lang, "mf-none", None)),
                    );
                    args.set("what", how_many(lang, pictures, videos).unwrap_or_default());
                    t(lang, "mf-group", Some(&args))
                };
                view! {
                    <h2 class="t-label md-by-rating">{title}</h2>
                    {wall_of(g.to_vec(), start)}
                }
                .into_any()
            })
            .collect::<Vec<_>>()
    } else {
        vec![wall_of(tiles, 0).into_any()]
    };
    let more = move || {
        (limit.get() < total).then(|| {
            view! { <NearEnd on_near=Callback::new(move |_| limit.update(|n| *n += BATCH)) /> }
        })
    };
    view! { {walls}{more} }
}

/// Sits at the end of what is drawn, and says when the reader gets near it.
#[component]
pub(crate) fn NearEnd(on_near: Callback<()>) -> impl IntoView {
    type Watching = (
        web_sys::IntersectionObserver,
        Closure<dyn FnMut(js_sys::Array)>,
    );
    let node = NodeRef::<leptos::html::Div>::new();
    let watching = StoredValue::new_local(None::<Watching>);
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let seen = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let near = entries.iter().any(|e| {
                e.unchecked_into::<web_sys::IntersectionObserverEntry>()
                    .is_intersecting()
            });
            if near {
                // After this one is done: what it does takes this place away.
                set_timeout(move || on_near.run(()), std::time::Duration::ZERO);
            }
        });
        if let Ok(o) = web_sys::IntersectionObserver::new(seen.as_ref().unchecked_ref()) {
            o.observe(&el);
            watching.set_value(Some((o, seen)));
        }
    });
    on_cleanup(move || {
        let _ = watching.try_update_value(|w| {
            if let Some((o, _)) = w.as_ref() {
                o.disconnect();
            }
        });
    });
    view! { <div class="md-near-end" node_ref=node aria-hidden="true"></div> }
}

/// What Media shows: its albums, every picture together (P5.16), or the hidden ones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MediaView {
    #[default]
    Albums,
    All,
    Hidden,
}

pub type AllState = Load<Vec<Tile>>;

/// P5.16 All (phone 902:55359, PC 902:56047): every picture and video of the club, newest
/// first, and the filter that also chooses among albums.
#[component]
pub fn AllPictures(
    #[prop(into)] state: Signal<AllState>,
    phone: bool,
    filter: Filter,
    /// The albums the filter offers: ids and names.
    #[prop(into)]
    albums: Signal<Vec<(String, String)>>,
    thumbs: Thumbs,
    on_open: Callback<(String, Vec<String>)>,
    /// The picture just looked at.
    #[prop(optional_no_strip)]
    last: Option<String>,
    /// May delete them.
    #[prop(into)]
    edits: Signal<bool>,
    /// Debug pages: choosing from the start.
    #[prop(optional)]
    choose: bool,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let last = StoredValue::new(last);
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            AllState::Ready(v) => left(v.clone()),
            _ => Vec::new(),
        })
    });
    let chosen = Memo::new(move |_| filter.chosen());
    let shown = Memo::new(move |_| chosen.with(|c| all.with(|v| c.apply(v.clone()))));
    let any = Memo::new(move |_| !all.with(Vec::is_empty));
    let ids =
        Signal::derive(move || shown.with(|v| v.iter().map(|x| x.id.clone()).collect::<Vec<_>>()));
    let choosing = Choosing::new(ids);
    choosing.on.set(choose);
    if choose {
        // The debug address shows three chosen, as drawn (1009:63079).
        choosing.picked.set(state.with_untracked(|s| {
            match s {
                AllState::Ready(v) => [0, 2, 4]
                    .iter()
                    .filter_map(|i| v.get(*i))
                    .map(|x| x.id.clone())
                    .collect(),
                _ => Vec::new(),
            }
        }));
    }
    // Hidden ones aren't counted: Hidden has its own count beside it.
    let line = move || {
        all.with(|v| {
            let videos = v.iter().filter(|x| !x.hidden && x.kind == "video").count() as u32;
            let seen = v.iter().filter(|x| !x.hidden).count() as u32;
            how_many(ui.lang.get(), seen - videos, videos)
        })
    };
    let words = Signal::derive(move || {
        let lang = ui.lang.get();
        chosen.with(|c| filter_words(lang, c, &all.read(), &shown.read()))
    });
    let button = move || {
        any.get().then(|| view! {
            {move || edits.get().then(|| view! { <SelectButton choosing=choosing /> })}
            <MediaFilter filter=filter phone=phone tiles=all shown=Signal::derive(move || shown.with(Vec::len) as u32)
                runs=true albums=albums />
        })
    };
    let body = move || {
        match state.get() {
        AllState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")><SkeletonCard /><SkeletonCard /><SkeletonCard /></div>
        }
        .into_any(),
        AllState::Error(code) => load_error(ui.lang.get(), "md-error", code, on_retry),
        AllState::Ready(_) if !any.get() => view! {
            <StateBlock icon=Icon::Workshop title=tr("md-empty") body=tr("md-empty-body") />
        }
        .into_any(),
        AllState::Ready(_) => {
            let tiles = shown.get();
            if tiles.is_empty() {
                let key = if chosen.with(|c| c.count() > 0) { "mf-no-match" } else { "md-empty" };
                return view! { <StateBlock icon=Icon::Workshop title=tr(key) body="" /> }.into_any();
            }
            view! {
                <Wall tiles=tiles by_rating=chosen.with(|c| c.order == "rating") thumbs=thumbs on_open=Some(on_open) choosing=choosing
                    last=last.try_update_value(Option::take).flatten() />
            }
            .into_any()
        }
    }
    };
    let filtered = move || {
        (any.get() && !chosen.with(Chosen::plain))
            .then(|| view! { <FilterLine text=words filter=filter /> })
    };
    if phone {
        view! {
            <section class="md-all" aria-label=tr("md-all-media")>
                <Show when=move || any.get()>
                    <div class="md-all-head"><p class="t-label-regular">{line}</p>{button}</div>
                </Show>
                {filtered}
                {body}
                <SelectBar choosing=choosing phone=true tabs=true all=Some(ids) edits=edits />
            </section>
        }
        .into_any()
    } else {
        view! {
            <section class="md-album md-album-pc">
                <div class="md-album-head">
                    <div class="md-album-text">
                        <h2 class="t-title">{tr("md-all-media")}</h2>
                        <p class="t-label-regular">{line}</p>
                    </div>
                    <div class="md-tools">{button}</div>
                </div>
                {filtered}
                {body}
                <SelectBar choosing=choosing phone=false all=Some(ids) edits=edits />
            </section>
        }
        .into_any()
    }
}

/// "Rating A, with Amina Belkacem. 12 of 98", or only the order and what there is.
pub(crate) fn filter_words(lang: Lang, c: &Chosen, of: &[Tile], shown: &[Tile]) -> String {
    let mut a = FluentArgs::new();
    a.set("words", c.words(lang, None));
    if c.count() == 0 {
        a.set("what", count_of(lang, shown).unwrap_or_default());
        return t(lang, "mf-line-order", Some(&a));
    }
    let with_hidden = c.marks.contains(&"hidden");
    a.set("n", shown.len() as u32);
    a.set(
        "total",
        of.iter().filter(|x| with_hidden || !x.hidden).count() as u32,
    );
    t(lang, "mf-line", Some(&a))
}

/// One album: its own page on a phone, beside the list on PC.
#[component]
pub fn AlbumScreen(
    #[prop(into)] state: Signal<AlbumState>,
    /// What the list already said of it, shown while it loads.
    #[prop(into)]
    known: Signal<Option<AlbumCard>>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    tools: MediaTools,
    thumbs: Thumbs,
    /// "2026-12-22": whether a session with no pictures is still to come.
    #[prop(into)]
    today: String,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// A picture is opened (P5.04), with all that show, in order.
    #[prop(optional_no_strip)]
    on_open: Option<Callback<(String, Vec<String>)>>,
    /// The session chosen, kept by the app so coming back from a picture finds it.
    #[prop(optional_no_strip)]
    session: Option<RwSignal<Option<String>>>,
    /// The picture just looked at: the wall opens where it is.
    #[prop(optional_no_strip)]
    last: Option<String>,
    /// Debug pages: this session chosen.
    #[prop(optional_no_strip)]
    start: Option<String>,
    /// PC: a page of its own (a workshop's), with a way back, not the pane beside the list.
    #[prop(optional)]
    alone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let card = Memo::new(move |_| match state.get() {
        AlbumState::Ready(a) => Some(a.card),
        _ => known.get(),
    });
    let session = session.unwrap_or_else(|| RwSignal::new(start));
    let last = StoredValue::new(last);
    // Another album starts on all of it.
    Effect::new(move |was: Option<Option<String>>| {
        let now = card.with(|c| c.as_ref().map(|c| c.id.clone()));
        if was.is_some_and(|w| w.is_some() && w != now) {
            session.set(None);
            if let Some(f) = tools.filter {
                f.clear();
                f.open.set(false);
            }
        }
        now
    });
    // The session's pictures, and those of them the filter lets through.
    let mine = Memo::new(move |_| {
        let chosen = session.get();
        state.with(|s| match s {
            AlbumState::Ready(a) => left(
                a.items
                    .iter()
                    .filter(|i| chosen.is_none() || i.session == chosen)
                    .cloned()
                    .collect::<Vec<_>>(),
            ),
            _ => Vec::new(),
        })
    });
    let chosen = Memo::new(move |_| tools.filter.map(|f| f.chosen()).unwrap_or_default());
    let shown = Memo::new(move |_| chosen.with(|c| mine.with(|v| c.apply(v.clone()))));
    let ids =
        Signal::derive(move || shown.with(|v| v.iter().map(|x| x.id.clone()).collect::<Vec<_>>()));
    let choosing = Choosing::new(ids);
    Effect::new(move |was: Option<Option<String>>| {
        let now = card.with(|c| c.as_ref().map(|c| c.id.clone()));
        if was.is_some_and(|w| w != now) {
            choosing.stop();
        }
        now
    });
    let edits =
        Signal::derive(move || state.with(|s| matches!(s, AlbumState::Ready(a) if a.edits)));
    let today = StoredValue::new(today);

    let name = move || card.with(|c| c.as_ref().map(|c| c.name.clone()));
    let line = move || card.with(|c| c.as_ref().map(|c| album_line(ui.lang.get(), c)));
    let buttons = move || {
        let AlbumState::Ready(a) = state.get() else {
            return None;
        };
        let lang = ui.lang.get();
        // A member has only Filter: the rest is for the pictures power (157:373).
        let n = a.to_review.unwrap_or(0);
        let runs = a.to_review.is_some();
        let days = a.days.clone();
        let review = tools.review.filter(|_| n > 0 && a.edits).map(|go| {
            let kind = if phone {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            };
            view! { <Button label=counted(lang, "md-review", "md-review-n", n) kind=kind on_click=Callback::new(move |_| go.run(session.get_untracked())) /> }
        });
        let filter = tools.filter.filter(|_| !a.items.is_empty()).map(|filter| {
            view! {
                <MediaFilter filter=filter phone=phone tiles=mine shown=Signal::derive(move || shown.with(Vec::len) as u32)
                    runs=runs session=Some(session) days=Signal::stored(days) />
            }
        });
        let export = tools.export.filter(|_| runs).map(
            |go| view! { <Button label=tr("md-export") kind=ButtonKind::Quiet on_click=go /> },
        );
        let upload = tools.upload.filter(|_| phone && a.edits).map(
            |go| view! { <Button label=tr("md-upload") kind=ButtonKind::Secondary on_click=go /> },
        );
        let select =
            (a.edits && !a.items.is_empty()).then(|| view! { <SelectButton choosing=choosing /> });
        if review.is_none() && filter.is_none() && export.is_none() && upload.is_none() {
            return None;
        }
        Some(if phone {
            view! { <div class="md-tools">{review}{upload}{export}{filter}{select}</div> }
                .into_any()
        } else {
            view! { <div class="md-tools">{select}{filter}{review}{export}</div> }.into_any()
        })
    };
    let segments = move || {
        let AlbumState::Ready(a) = state.get() else {
            return None;
        };
        (a.days.len() > 1).then(|| {
            let lang = ui.lang.get();
            let option = move |id: Option<String>, label: String| {
                let mine = id.clone();
                view! {
                    <button type="button" class="view t-label"
                        aria-pressed=move || if session.with(|s| *s == mine) { "true" } else { "false" }
                        on:click=move |_| session.set(id.clone())>{label}</button>
                }
            };
            view! {
                <div class="views md-segments">
                    {option(None, t(lang, "md-all", None))}
                    {a.days.iter().map(|d| {
                        let mut args = FluentArgs::new();
                        args.set("n", d.n);
                        option(Some(d.id.clone()), t(lang, "md-session", Some(&args)))
                    }).collect_view()}
                </div>
            }
        })
    };
    let wall = move || match state.get() {
        AlbumState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")>
                <SkeletonCard /><SkeletonCard />
            </div>
        }
        .into_any(),
        AlbumState::Error(code) => load_error(ui.lang.get(), "md-album-error", code, on_retry),
        AlbumState::Ready(a) => {
            let chosen_session = session.get();
            let tiles = shown.get();
            if !tiles.is_empty() {
                return view! {
                    <Wall tiles=tiles by_rating=chosen.with(|c| c.order == "rating") thumbs=thumbs on_open=on_open choosing=choosing
                        last=last.try_update_value(Option::take).flatten() />
                }
                .into_any();
            }
            // There are pictures, only none the filter lets through.
            if chosen.with(|c| c.count() > 0) && !mine.with(Vec::is_empty) {
                return view! {
                    <StateBlock icon=Icon::Workshop title=t(ui.lang.get(), "mf-no-match", None) body="" />
                }
                .into_any();
            }
            let lang = ui.lang.get();
            let Some(d) = a
                .days
                .iter()
                .find(|d| Some(&d.id) == chosen_session.as_ref())
            else {
                return view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "md-empty", None) body="" />
                }
                .into_any();
            };
            let mut args = FluentArgs::new();
            args.set("n", d.n);
            let title = t(lang, "md-session-empty", Some(&args));
            let body = d
                .day
                .as_deref()
                .and_then(Day::parse)
                .map(|day| {
                    let past = d.day.as_deref() < Some(today.get_value().as_str());
                    args.set("day", day.short_with_weekday(lang));
                    t(
                        lang,
                        if past {
                            "md-session-was"
                        } else {
                            "md-session-is"
                        },
                        Some(&args),
                    )
                })
                .unwrap_or_default();
            view! { <StateBlock icon=Icon::Workshop title=title body=body /> }.into_any()
        }
    };
    let note = move || {
        (offline.get() && matches!(state.get(), AlbumState::Ready(_)))
            .then(|| offline_note(ui.lang.get(), "md-album-offline"))
    };
    let line_text = Signal::derive(move || {
        let lang = ui.lang.get();
        chosen.with(|c| filter_words(lang, c, &mine.read(), &shown.read()))
    });
    let filtered = move || {
        let filter = tools.filter?;
        let on = Memo::new(move |_| !chosen.with(|c| c.plain()) && !mine.with(Vec::is_empty));
        Some(
            view! { <Show when=move || on.get()><FilterLine text=line_text filter=filter /></Show> },
        )
    };
    if phone {
        view! {
            <div class="md-album md-album-phone">
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
                <div class="md-album-text">
                    <h1 class="t-large-title">{name}</h1>
                    <p class="t-label-regular">{line}</p>
                </div>
                {note}
                {buttons}
                {segments}
                {filtered}
                {wall}
                <SelectBar choosing=choosing phone=true all=Some(ids) edits=edits />
            </div>
        }
        .into_any()
    } else {
        view! {
            <section class="md-album md-album-pc">
                {alone.then(|| view! {
                    <nav class="auth-nav give-nav">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                    </nav>
                })}
                <div class="md-album-head">
                    <div class="md-album-text">
                        <h2 class="t-title">{name}</h2>
                        <p class="t-label-regular">{line}</p>
                    </div>
                    {buttons}
                </div>
                {note}
                {segments}
                {filtered}
                {wall}
                <SelectBar choosing=choosing phone=false all=Some(ids) edits=edits />
            </section>
        }
        .into_any()
    }
}

/// Debug pages: the design's stand-in pictures. A tile's id is its picture's number, then
/// its place: "14.b1".
#[cfg(debug_assertions)]
pub(crate) fn debug_thumbs() -> Thumbs {
    const PICTURES: [&[u8]; 24] = [
        include_bytes!("../../assets/debug-media/01.jpg"),
        include_bytes!("../../assets/debug-media/02.jpg"),
        include_bytes!("../../assets/debug-media/03.jpg"),
        include_bytes!("../../assets/debug-media/04.jpg"),
        include_bytes!("../../assets/debug-media/05.jpg"),
        include_bytes!("../../assets/debug-media/06.jpg"),
        include_bytes!("../../assets/debug-media/07.jpg"),
        include_bytes!("../../assets/debug-media/08.jpg"),
        include_bytes!("../../assets/debug-media/09.jpg"),
        include_bytes!("../../assets/debug-media/10.jpg"),
        include_bytes!("../../assets/debug-media/11.jpg"),
        include_bytes!("../../assets/debug-media/12.jpg"),
        include_bytes!("../../assets/debug-media/13.jpg"),
        include_bytes!("../../assets/debug-media/14.jpg"),
        include_bytes!("../../assets/debug-media/15.jpg"),
        include_bytes!("../../assets/debug-media/16.jpg"),
        include_bytes!("../../assets/debug-media/17.jpg"),
        include_bytes!("../../assets/debug-media/18.jpg"),
        include_bytes!("../../assets/debug-media/19.jpg"),
        include_bytes!("../../assets/debug-media/20.jpg"),
        include_bytes!("../../assets/debug-media/21.jpg"),
        include_bytes!("../../assets/debug-media/22.jpg"),
        include_bytes!("../../assets/debug-media/23.jpg"),
        include_bytes!("../../assets/debug-media/24.jpg"),
    ];
    let urls = RwSignal::new(HashMap::new());
    Thumbs {
        urls,
        want: Callback::new(move |id: String| {
            let n = id.split('.').next().and_then(|n| n.parse::<usize>().ok());
            if let Some(u) = n
                .and_then(|n| PICTURES.get(n - 1))
                .and_then(|b| crate::screens::public_profile::bytes_url(b))
            {
                urls.update(|m| {
                    m.insert(id, u);
                });
            }
        }),
    }
}

/// Debug pages: `#media-{full,menu,loading,empty,error,offline,long}` and
/// `#album-{full,member,loading,session,error,offline}`, with the design's stand-in pictures.
#[cfg(debug_assertions)]
#[component]
pub fn MediaPreview(
    state: String,
    album: bool,
    /// `#folders-` (false) or `#folder-` (true) beside the list.
    #[prop(optional_no_strip)]
    folders: Option<bool>,
    /// A page behind the ⋯ menu: beside the list on PC, alone on a phone.
    #[prop(optional_no_strip)]
    pane: Option<Callback<bool, AnyView>>,
) -> impl IntoView {
    use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who, use_pc};
    let thumbs = debug_thumbs();
    let tiles = |of: &str, list: &[(u32, u32)]| -> Vec<Tile> {
        list.iter()
            .enumerate()
            .map(|(i, (n, seconds))| Tile {
                id: format!("{n}.{of}{i}"),
                kind: if *seconds > 0 { "video" } else { "picture" }.into(),
                seconds: (*seconds > 0).then_some(*seconds),
                session: Some(if i % 2 == 0 { "s1" } else { "s2" }.into()),
                album: Some(if i % 2 == 0 { "r" } else { "t" }.into()),
                size: Some(if *seconds > 0 { 48_000_000 } else { 4_000_000 }),
                by: Some(
                    if i % 3 == 0 {
                        "Rania Saidi"
                    } else {
                        "Nour Hamidi"
                    }
                    .into(),
                ),
                rating: (i < 14).then(|| ["A", "B", "B", "C"][i % 4].to_string()),
                hidden: false,
                people: if i % 3 == 0 {
                    crate::screens::tagging::debug_people()
                } else {
                    Vec::new()
                },
            })
            .collect()
    };
    let card =
        |id: &str, kind: &str, name: &str, day: &str, n: (u32, u32, u32), strip: &[(u32, u32)]| {
            AlbumCard {
                id: id.into(),
                kind: kind.into(),
                name: name.into(),
                day: day.into(),
                pictures: n.0,
                videos: n.1,
                sessions: n.2,
                strip: tiles(id, strip),
            }
        };
    let long = state == "long";
    let first = card(
        "e",
        "workshop",
        if long {
            "Introduction to embedded systems with STM32 and FreeRTOS, second edition"
        } else {
            "Embedded Systems"
        },
        "2026-12-06",
        match (state.as_str(), album) {
            ("member", _) => (98, 0, 3),
            ("full", true) => (146, 4, 3),
            _ => (146, 0, 3),
        },
        &[(1, 0), (6, 0), (2, 0), (9, 0)],
    );
    let none = state == "empty" && folders.is_none();
    let home = MediaHome {
        to_review: if none { 0 } else { 43 },
        hidden: if none || state == "hiddennone" { 0 } else { 12 },
        tags: 3,
        folders: if none {
            Vec::new()
        } else {
            [
                ("c", "Club room", None),
                ("v", "Visits to companies", None),
                ("l", "Logo and posters", None),
                ("b", "Before 2024", None),
                ("o", "Condor, Mar 2026", Some("v")),
            ]
            .into_iter()
            .map(|(id, name, parent)| wameedh_supa::media::FolderName {
                id: id.into(),
                name: name.into(),
                parent: parent.map(str::to_string),
            })
            .collect()
        },
        albums: if none {
            Vec::new()
        } else {
            vec![
                first.clone(),
                card(
                    "r",
                    "competition",
                    "Roboko 2026",
                    "2026-11-20",
                    (212, 0, 0),
                    &[(14, 75), (16, 0), (11, 0), (15, 0)],
                ),
                card(
                    "p",
                    "workshop",
                    "PCB design in KiCad",
                    "2026-11-07",
                    (88, 0, 2),
                    &[(4, 0), (7, 0), (20, 42), (19, 0)],
                ),
                card(
                    "t",
                    "trip",
                    "Trip to Tikjda",
                    "2026-10-23",
                    (134, 0, 0),
                    &[(17, 0), (18, 0), (12, 0), (13, 0)],
                ),
                card(
                    "w",
                    "event",
                    "Welcome day 2026",
                    "2026-10-04",
                    (96, 0, 0),
                    &[(13, 0), (8, 0), (12, 0), (11, 0)],
                ),
            ]
        },
    };
    let member = state == "member";
    let open = Album {
        card: first.clone(),
        edits: !member,
        to_review: (!member).then_some(43),
        days: (1..=3)
            .map(|n| wameedh_supa::media::AlbumDay {
                id: format!("s{n}"),
                n,
                day: Some(["2026-12-06", "2026-12-08", "2026-12-10"][n as usize - 1].into()),
            })
            .collect(),
        folder: None,
        items: tiles(
            "x",
            &[
                (2, 0),
                (6, 0),
                (3, 0),
                (9, 0),
                (1, 75),
                (21, 0),
                (11, 0),
                (5, 0),
                (22, 0),
                (4, 0),
                (7, 42),
                (10, 0),
                (12, 0),
                (20, 0),
                (19, 0),
                (13, 0),
                (8, 0),
                (23, 0),
            ],
        ),
    };
    let home_state = StoredValue::new(match state.as_str() {
        "loading" if !album && folders.is_none() => MediaState::Loading,
        "error" if !album && folders.is_none() => MediaState::Error("D-503".into()),
        _ => MediaState::Ready(home),
    });
    let album_state = StoredValue::new(match state.as_str() {
        "loading" => AlbumState::Loading,
        "error" if album => AlbumState::Error("D-503".into()),
        _ => AlbumState::Ready(open),
    });
    // Beside a list that didn't load, or is empty, nothing is open.
    let beside = album || !matches!(state.as_str(), "error" | "empty");
    let known = StoredValue::new((album || state != "loading").then_some(first));
    let offline = state == "offline";
    let menu = state == "menu" && folders.is_none();
    let start = StoredValue::new((state == "session").then(|| "s3".to_string()));
    let nothing = Callback::new(|_| ());
    // `#album-filter`, `#album-filtered`, `#album-filternone`, `#album-filterrating`.
    let filter = Filter::new();
    match state.as_str() {
        "filter" | "filtered" => {
            filter.marks[0].set(true);
            filter
                .people
                .set(crate::screens::tagging::debug_people()[..1].to_vec());
            filter.open.set(state == "filter");
        }
        "filternone" => {
            filter.marks[3].set(true);
        }
        "filterrating" => filter.order.set("rating".into()),
        _ => {}
    }
    let search = crate::screens::media_search::debug_search(
        &state,
        tiles(
            "s",
            &[
                (5, 0),
                (6, 0),
                (13, 0),
                (11, 0),
                (8, 0),
                (22, 0),
                (2, 0),
                (9, 0),
                (1, 0),
                (12, 0),
                (10, 0),
                (23, 0),
            ],
        ),
    );
    use crate::screens::media_export::{MediaExport, debug_export, debug_start};
    let lang = expect_context::<Ui>().lang;
    let ex = debug_export(&state, lang.get_untracked());
    let ex_start = Callback::new(move |_| debug_start(ex, lang.get_untracked()));
    let results = move || {
        use crate::screens::media_search::PictureResults;
        view! {
            <PictureResults search=search phone=false thumbs=thumbs on_open=Callback::new(|_| ()) on_retry=nothing />
        }
    };
    let tools = MediaTools {
        upload: Some(nothing),
        review: Some(Callback::new(|_| ())),
        hidden: Some(nothing),
        all: Some(nothing),
        search: Some(search),
        filter: Some(filter),
        export: Some(Callback::new(move |_| ex.open.set(true))),
        tags: Some((Signal::stored(3), nothing)),
        limits: Some(nothing),
        folders: Some(nothing),
    };
    // `#media-hidden`, `#media-hiddennone`, `#media-hiddenpicked`, `#media-hiddenerror`.
    // `#media-allpick`, `#media-alldeleted`, `#media-allkept` (P5.17).
    let choose = state == "allpick";
    {
        use crate::screens::workshop_management::DeleteStep;
        crate::screens::deleting::debug_deleting(match state.as_str() {
            "alldeleted" => Some(DeleteStep::Undo),
            "allkept" => Some(DeleteStep::Failed(wameedh_core::ErrorCode::F502)),
            _ => None,
        });
    }
    // `#media-all`, `#media-all{filter,filtered,none,loading,error,rating}` (P5.16).
    let shows = RwSignal::new(if state.starts_with("hidden") {
        MediaView::Hidden
    } else if state.starts_with("all") {
        MediaView::All
    } else {
        MediaView::Albums
    });
    let a_state = StoredValue::new(match state.as_str() {
        "allloading" => AllState::Loading,
        "allerror" => AllState::Error("D-503".into()),
        _ => {
            let of: Vec<(u32, u32)> = (0..681)
                .map(|i| {
                    (
                        [5, 13, 12, 6, 9, 21, 8, 11, 2, 16][i % 10],
                        if i % 136 == 135 { 75 } else { 0 },
                    )
                })
                .collect();
            let mut v = tiles("a", &of);
            for (i, x) in v.iter_mut().enumerate() {
                x.rating = (i % 5 > 0).then(|| ["A", "B", "C", "B"][i % 4].to_string());
            }
            AllState::Ready(v)
        }
    });
    if state.starts_with("all") {
        let of = |id: &str, name: &str| (id.to_string(), name.to_string());
        match state.as_str() {
            "allfilter" | "allfiltered" => {
                filter.marks[0].set(true);
                filter.marks[1].set(true);
                filter
                    .albums
                    .set(vec![of("r", "Roboko 2026"), of("t", "Trip to Tikjda")]);
                filter.open.set(state == "allfilter");
            }
            "allnone" => {
                filter.marks[3].set(true);
                filter.albums.set(vec![of("w", "Welcome day 2026")]);
            }
            "allrating" => filter.order.set("rating".into()),
            _ => {}
        }
    }
    let all_view = move |phone: bool| {
        view! {
            <AllPictures state=Signal::derive(move || a_state.get_value()) phone=phone filter=filter
                albums=Signal::derive(move || home_state.with_value(|s| album_names(lang.get(), s))) thumbs=thumbs
                on_open=Callback::new(|_| ()) edits=true choose=choose on_retry=nothing />
        }
    };
    let h_state = StoredValue::new(match state.as_str() {
        "hiddennone" => HiddenState::Ready(Vec::new()),
        "hiddenerror" => HiddenState::Error("D-503".into()),
        _ => HiddenState::Ready(vec![
            HiddenGroup {
                album: "e".into(),
                name: "Embedded Systems".into(),
                n: Some(2),
                items: tiles(
                    "h",
                    &[(5, 0), (3, 0), (8, 0), (10, 0), (1, 0), (6, 0), (2, 0)],
                ),
            },
            HiddenGroup {
                album: "r".into(),
                name: "Roboko 2026".into(),
                n: None,
                items: tiles("i", &[(14, 0), (16, 0), (15, 0), (13, 0), (11, 0)]),
            },
        ]),
    });
    let h_picked = RwSignal::new(if state == "hiddenpicked" {
        vec!["5.h0".to_string(), "8.h2".to_string()]
    } else {
        Vec::new()
    });
    let nothing_failed = Signal::stored(None::<String>);
    let hidden_view = move |phone: bool| {
        view! {
            <HiddenPictures state=Signal::derive(move || h_state.get_value()) phone=phone edits=true picked=h_picked busy=false
                failed=nothing_failed thumbs=thumbs on_show=Callback::new(|_| ()) on_retry=nothing />
        }
    };
    let one = move |phone: bool| {
        let start = start.get_value();
        view! {
            <AlbumScreen state=Signal::derive(move || album_state.get_value()) known=Signal::derive(move || known.get_value())
                phone=phone offline=offline tools=tools thumbs=thumbs today="2026-12-09" on_retry=nothing on_back=nothing start=start />
        }
    };
    let of = StoredValue::new(state.clone());
    let in_folders = move |phone: bool| {
        folders.map(|inside| view! {
            <crate::screens::folders::FoldersDebug state=of.get_value() inside=inside phone=phone thumbs=thumbs tools=tools />
        })
    };
    let list = move |phone: bool| {
        view! {
            <MediaHomeScreen in_folders=Signal::stored(folders.is_some()) state=Signal::derive(move || home_state.get_value()) phone=phone offline=offline && !album && folders.is_none()
                tools=tools open=Signal::derive(move || (beside && folders.is_none() && pane.is_none() && shows.get() == MediaView::Albums).then(|| "e".to_string())) thumbs=thumbs on_album=Callback::new(|_| ())
                no_posts=Some(4u32) on_no_posts=nothing on_retry=nothing inbox=3u32 on_inbox=nothing menu_shown=menu
                view=shows all_view=ViewFn::from(move || all_view(true)) hidden_view=ViewFn::from(move || hidden_view(true)) today="2026-12-09" />
        }
    };
    let pc = use_pc();
    view! {
        <MediaExport ex=ex on_start=ex_start />
        <Show when=move || pc.get() fallback=move || {
            if let Some(p) = pane {
                return view! { <div class="edit-phone">{p.run(true)}</div> }.into_any();
            }
            if folders.is_some() {
                return view! { <div class="edit-phone">{in_folders(true)}</div> }.into_any();
            }
            if album {
                return view! { <div class="edit-phone">{one(true)}</div> }.into_any();
            }
            if search.open.get() {
                use crate::screens::media_search::SearchPage;
                return view! {
                    <div class="edit-phone">
                        <SearchPage search=search today="2026-12-09" thumbs=thumbs on_open=Callback::new(|_| ()) on_retry=nothing />
                    </div>
                }
                .into_any();
            }
            view! {
                <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage) bare=true
                    inbox=3u32 offline=false on_inbox=nothing on_search=nothing>{list(true)}</PhoneShell>
            }
            .into_any()
        }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("media")>
                <div class="md">
                    {list(false)}
                    <Show when=move || search.terms.with(Vec::is_empty) fallback=results>
                        {move || match shows.get() {
                            _ if pane.is_some() => pane.map(|p| p.run(false)),
                            MediaView::Hidden => Some(hidden_view(false).into_any()),
                            MediaView::All => Some(all_view(false).into_any()),
                            MediaView::Albums if folders.is_some() => Some(in_folders(false).into_any()),
                            MediaView::Albums => beside.then(|| one(false).into_any()),
                        }}
                    </Show>
                </div>
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(kind: &str, pictures: u32, videos: u32, sessions: u32) -> AlbumCard {
        AlbumCard {
            id: "a".into(),
            kind: kind.into(),
            name: "Embedded Systems".into(),
            day: "2026-12-06".into(),
            pictures,
            videos,
            sessions,
            strip: Vec::new(),
        }
    }

    fn line(lang: Lang, c: &AlbumCard) -> String {
        album_line(lang, c).replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn an_albums_line() {
        assert_eq!(
            line(Lang::En, &card("workshop", 146, 4, 3)),
            "Workshop, Dec 2026. 146 pictures and 4 videos in 3 sessions"
        );
        assert_eq!(
            line(Lang::En, &card("trip", 1, 0, 0)),
            "Trip, Dec 2026. 1 picture"
        );
        assert_eq!(line(Lang::En, &card("event", 0, 0, 0)), "Event, Dec 2026");
        assert_eq!(
            line(Lang::Ar, &card("workshop", 88, 0, 2)),
            "ورشة، ديسمبر 2026. 88 صورة في حصتين"
        );
    }

    #[test]
    fn a_videos_length() {
        assert_eq!(length(75), "1:15");
        assert_eq!(length(42), "0:42");
        assert_eq!(length(3729), "1:02:09");
    }
}
