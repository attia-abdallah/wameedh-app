//! P5.03 Review (PC 162:3428 and Grid 162:3934, phone 162:4417 and Grid 177:22853): rate A,
//! B, C or F and the next picture opens; H hides it, and it then shows only under Hidden.
//! Who can see it and a comment stay beside the picture. PC works from the keys written
//! under the picture; a phone swipes.
//!
//! Every mark is kept on the device until the server has it, so a rating is never lost to a
//! bad connection (162:5661, 162:5854).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::media::{Review, ReviewItem, Step, Tile};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListRow, RowEnd, Select, SelectOption,
    SkeletonCard, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::media::{MediaTile, Thumbs};
use crate::screens::media_filter::{Chosen, Filter, MediaFilter};
use crate::screens::tagging::{NoPostsNotes, OnPicture, TagSheet, Tagging, some_names};
use crate::screens::video::{Originals, VideoPlayer};
use crate::screens::who_sees::{PEOPLE, SeenBy, SeenBySheet, seen_names, who_sees};
use crate::shared::load::Load;

pub type ReviewState = Load<Option<Review>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    NotRated,
    All,
    Hidden,
}

/// One change, for one picture or a selection, waiting for the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub items: Vec<String>,
    pub change: Value,
}

/// The review that is open, and the marks still to be saved.
#[derive(Clone, Copy)]
pub struct Reviews {
    pub state: RwSignal<ReviewState>,
    pub queue: RwSignal<Vec<Mark>>,
    /// The last try failed with this code; it is tried again by itself.
    pub failed: RwSignal<Option<String>>,
    pub seen: SeenBy,
    sending: StoredValue<bool>,
}

fn store_key(user: &str) -> String {
    format!("wameedh.review.{user}")
}

/// Writes one mark onto the pictures shown.
pub fn apply(items: &mut [ReviewItem], mark: &Mark) {
    for i in items.iter_mut().filter(|i| mark.items.contains(&i.id)) {
        if let Some(r) = mark.change.get("rating") {
            i.rating = r.as_str().map(str::to_string);
        }
        if let Some(h) = mark.change.get("hidden").and_then(Value::as_bool) {
            i.hidden = h;
        }
        if let Some(w) = mark.change.get("shared_with").and_then(Value::as_str) {
            i.shared_with = w.to_string();
            i.seen_by = mark
                .change
                .get("seen_by")
                .and_then(|p| serde_json::from_value(p.clone()).ok())
                .unwrap_or_default();
        }
        if let Some(c) = mark.change.get("comment") {
            i.comment = c.as_str().filter(|c| !c.is_empty()).map(str::to_string);
        }
    }
}

/// The next picture not rated after this one, going round; none when all are.
pub fn next_open(items: &[ReviewItem], cur: Option<&str>) -> Option<String> {
    let at = cur
        .and_then(|c| items.iter().position(|i| i.id == c))
        .map_or(0, |p| p + 1);
    let open = |i: &&ReviewItem| i.rating.is_none() && !i.hidden && Some(i.id.as_str()) != cur;
    items[at.min(items.len())..]
        .iter()
        .find(open)
        .or_else(|| items.iter().find(open))
        .map(|i| i.id.clone())
}

fn in_tab(i: &ReviewItem, tab: Show) -> bool {
    match tab {
        Show::NotRated => i.rating.is_none() && !i.hidden,
        Show::All => !i.hidden,
        Show::Hidden => i.hidden,
    }
}

/// What the filter asks of a picture. Hidden and the rating are the tabs' here.
fn facts(i: &ReviewItem) -> Tile {
    Tile {
        id: i.id.clone(),
        kind: i.kind.clone(),
        seconds: i.seconds,
        size: i.size,
        by: i.by.clone(),
        people: i.people.clone(),
        ..Default::default()
    }
}

impl Reviews {
    pub fn new() -> Self {
        Self {
            state: RwSignal::new(ReviewState::Loading),
            queue: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
            seen: SeenBy::new(),
            sending: StoredValue::new(false),
        }
    }

    /// What the server sent, with the marks it doesn't have yet.
    pub fn show(self, mut got: Option<Review>) {
        if let Some(r) = &mut got {
            self.queue
                .with_untracked(|q| q.iter().for_each(|m| apply(&mut r.items, m)));
        }
        self.state.set(ReviewState::Ready(got));
    }

    /// Marks left from before the app was closed.
    pub fn restore(self, user: &str) {
        let kept = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item(&store_key(user)).ok().flatten())
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        self.queue.set(kept);
        self.failed.set(None);
    }

    fn keep(self, user: &str) {
        let Some(store) = window().local_storage().ok().flatten() else {
            return;
        };
        let _ = self.queue.with_untracked(|q| {
            if q.is_empty() {
                store.remove_item(&store_key(user))
            } else {
                store.set_item(
                    &store_key(user),
                    &serde_json::to_string(q).unwrap_or_default(),
                )
            }
        });
    }

    pub fn mark(self, m: Mark) {
        self.state.update(|s| {
            if let ReviewState::Ready(Some(r)) = s {
                apply(&mut r.items, &m);
            }
        });
        self.queue.update(|q| q.push(m));
    }

    /// Sends what waits, in order, until nothing does.
    pub fn send(self, account: crate::session::Account) {
        let me = move || {
            account
                .session
                .with_untracked(|s| s.as_ref().map(|s| s.user.id.clone()))
        };
        let Some(user) = me() else { return };
        self.keep(&user);
        if self.sending.get_value() {
            return;
        }
        self.sending.set_value(true);
        leptos::task::spawn_local(async move {
            while me().as_deref() == Some(user.as_str()) {
                let Some(m) = self.queue.with_untracked(|q| q.first().cloned()) else {
                    self.failed.set(None);
                    break;
                };
                let got = match account.server() {
                    Ok((supa, s)) => supa.media_mark(&s, &m.items, &m.change).await,
                    Err(code) => Err(code),
                };
                if me().as_deref() != Some(user.as_str()) {
                    break;
                }
                match got {
                    Err(code) if code != ErrorCode::A403 => {
                        self.failed.set(
                            window()
                                .navigator()
                                .on_line()
                                .then(|| code.as_str().to_string()),
                        );
                        crate::screens::upload_media::pause(5000).await;
                    }
                    // A403: no longer theirs to review; sending it again can't help.
                    _ => {
                        self.queue.update(|q| {
                            q.remove(0);
                        });
                        self.keep(&user);
                    }
                }
            }
            self.sending.set_value(false);
        });
    }
}

/// The day and the time ("15:42") of a moment, on this device.
pub(crate) fn local(at: &str) -> Option<(Day, String)> {
    let d = js_sys::Date::new(&at.into());
    if d.get_time().is_nan() {
        return None;
    }
    let day = Day::parse(&format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    ))?;
    Some((day, format!("{:02}:{:02}", d.get_hours(), d.get_minutes())))
}

/// "Sun 6 Dec 15:42", in this device's time.
pub(crate) fn taken(lang: Lang, at: &str) -> Option<String> {
    let (day, time) = local(at)?;
    Some(format!("{} {time}", day.short_with_weekday(lang)))
}

pub(crate) const RATINGS: [(&str, &str); 4] =
    [("A", "rv-a"), ("B", "rv-b"), ("C", "rv-c"), ("F", "rv-f")];

/// What Ctrl+Z puts back: each picture's rating and whether it was hidden.
type Before = Vec<(String, Option<String>, bool)>;

#[component]
pub fn ReviewScreen(
    reviews: Reviews,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    thumbs: Thumbs,
    /// The same pictures, drawn large.
    large: Thumbs,
    originals: Originals,
    tagging: Tagging,
    filter: Filter,
    /// Marks were added: send them.
    on_mark: Callback<()>,
    on_retry: Callback<()>,
    /// Leaves; the id is the album to show ("Back to the album").
    on_leave: Callback<Option<String>>,
    /// Debug pages: what is on screen from the start.
    #[prop(optional_no_strip)]
    start: Option<(Show, bool, Vec<String>)>,
    /// Debug pages: this picture, just rated.
    #[prop(optional_no_strip)]
    said_first: Option<String>,
    /// Debug pages: the video as it plays.
    #[prop(optional_no_strip)]
    video: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let num = move |key: &str, args: &[(&'static str, u32)]| {
        let mut a = FluentArgs::new();
        for (k, v) in args {
            a.set(*k, *v);
        }
        t(ui.lang.get(), key, Some(&a))
    };
    let (show0, grid0, picked0) = start.unwrap_or((Show::NotRated, false, Vec::new()));
    let show = RwSignal::new(show0);
    let grid = RwSignal::new(grid0);
    let picked = RwSignal::new(picked0);
    let anchor = RwSignal::new(None::<String>);
    let cur = RwSignal::new(None::<String>);
    let begun = RwSignal::new(false);
    // "Rated A, opening the next": the picture stays a moment with its key lit.
    let said = RwSignal::new(said_first.clone());
    let turn = StoredValue::new(0u32);
    let before = StoredValue::new(None::<Before>);
    let comment = RwSignal::new(String::new());
    let shared = RwSignal::new(String::new());
    let root = NodeRef::<leptos::html::Div>::new();

    let all = Memo::new(move |_| {
        reviews.state.with(|s| match s {
            ReviewState::Ready(Some(r)) => r.items.clone(),
            _ => Vec::new(),
        })
    });
    // Only those the filter lets through (P5.12).
    let tiles = Memo::new(move |_| all.with(|v| v.iter().map(facts).collect::<Vec<_>>()));
    let chosen = Memo::new(move |_| filter.chosen());
    let items = Memo::new(move |_| {
        chosen.with(|c| {
            all.with(|v| {
                v.iter()
                    .filter(|i| c.count() == 0 || c.matches(&facts(i)))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    });
    let ready = Memo::new(move |_| {
        reviews
            .state
            .with(|s| matches!(s, ReviewState::Ready(Some(_))))
    });
    let now = Memo::new(move |_| {
        let id = cur.get()?;
        all.with(|v| v.iter().find(|i| i.id == id).cloned())
    });
    // One by one goes through all of them (or the hidden ones), so a rating can be gone back
    // to; "Not rated" only decides which one opens next. A picture just hidden stays until
    // it is left.
    let line_up = Memo::new(move |_| {
        let (hidden, c) = (show.get() == Show::Hidden, cur.get());
        items.with(|v| {
            v.iter()
                .filter(|i| i.hidden == hidden || Some(&i.id) == c.as_ref())
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let wall = Memo::new(move |_| {
        let s = show.get();
        items.with(|v| {
            v.iter()
                .filter(|i| in_tab(i, s))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let first_of = move |s: Show| {
        items.with_untracked(|v| match s {
            Show::NotRated => next_open(v, None),
            Show::All => v.iter().find(|i| !i.hidden).map(|i| i.id.clone()),
            Show::Hidden => v.iter().find(|i| i.hidden).map(|i| i.id.clone()),
        })
    };

    let push = move |ids: Vec<String>, change: Value| {
        if ids.is_empty() {
            return;
        }
        reviews.mark(Mark { items: ids, change });
        on_mark.run(());
    };
    let save_comment = move || {
        let Some(i) = now.get_untracked() else { return };
        let text: String = comment.get_untracked().trim().chars().take(500).collect();
        if text != i.comment.clone().unwrap_or_default() {
            push(vec![i.id], json!({ "comment": text }));
        }
    };
    let go = move |to: Option<String>| {
        save_comment();
        turn.update_value(|x| *x += 1);
        said.set(None);
        cur.set(to);
    };
    // The first picture, once they are there.
    Effect::new(move |_| {
        if ready.get() && !begun.get_untracked() {
            begun.set(true);
            let first = said_first
                .clone()
                .or_else(|| first_of(show.get_untracked()));
            cur.set(first);
        }
    });
    // Beside the picture: its own comment and who sees it.
    Effect::new(move |was: Option<Option<String>>| {
        let i = now.get();
        let id = i.as_ref().map(|i| i.id.clone());
        shared.set(
            i.as_ref()
                .map(|i| i.shared_with.clone())
                .unwrap_or_default(),
        );
        if was.is_none_or(|w| w != id) {
            comment.set(i.and_then(|i| i.comment).unwrap_or_default());
        }
        id
    });
    let pick_who = Callback::new(move |v: String| {
        let Some(i) = now.get_untracked() else {
            return;
        };
        if v == PEOPLE {
            reviews.seen.show(i.seen_by);
        } else if v != i.shared_with {
            push(vec![i.id], json!({ "shared_with": v }));
        }
    });
    let seen_names = Signal::derive(move || {
        now.with(|i| {
            i.as_ref()
                .and_then(|i| seen_names(ui.lang.get(), &i.shared_with, &i.seen_by))
        })
    });
    let seen_sheet = move || {
        view! {
            <SeenBySheet seen=reviews.seen title=tr("rv-who") on_save=Callback::new(move |people: Vec<Step>| {
                if let Some(i) = now.get_untracked() {
                    push(vec![i.id], json!({ "shared_with": PEOPLE, "seen_by": people }));
                }
            }) />
        }
    };
    on_cleanup(save_comment);
    // The one open is still among those chosen, or the first of them opens.
    Effect::new(move |was: Option<Chosen>| {
        let c = chosen.get();
        if was.is_some_and(|w| w != c) {
            picked.set(Vec::new());
            let gone = cur.with_untracked(|c| {
                c.as_ref()
                    .is_none_or(|c| !items.with_untracked(|v| v.iter().any(|i| i.id == *c)))
            });
            if gone {
                go(first_of(show.get_untracked()));
            }
        }
        c
    });
    // This one large, then the next, so it is there when it opens.
    Effect::new(move |_| {
        let Some(id) = cur.get() else { return };
        large.want.run(id.clone());
        let next = items.with_untracked(|v| {
            if show.get_untracked() == Show::NotRated {
                next_open(v, Some(&id))
            } else {
                let at = v.iter().position(|i| i.id == id)?;
                v[at + 1..].iter().find(|i| !i.hidden).map(|i| i.id.clone())
            }
        });
        if let Some(n) = next {
            large.want.run(n);
        }
    });

    let step = move |by: i32| {
        let to = line_up.with_untracked(|v| {
            let c = cur.get_untracked()?;
            let at = v.iter().position(|i| i.id == c)? as i32 + by;
            usize::try_from(at)
                .ok()
                .and_then(|n| v.get(n))
                .map(|i| i.id.clone())
        });
        if to.is_some() {
            go(to);
        }
    };
    let on_from = move || {
        let c = cur.get_untracked();
        if show.get_untracked() == Show::NotRated {
            go(items.with_untracked(|v| next_open(v, c.as_deref())));
        } else {
            step(1);
        }
    };
    let remember = move |ids: &[String]| {
        before.set_value(Some(items.with_untracked(|v| {
            v.iter()
                .filter(|i| ids.contains(&i.id))
                .map(|i| (i.id.clone(), i.rating.clone(), i.hidden))
                .collect()
        })));
    };
    let rate = move |r: &'static str| {
        if grid.get_untracked() {
            let ids = picked.get_untracked();
            if !ids.is_empty() {
                remember(&ids);
                push(ids, json!({ "rating": r }));
                picked.set(Vec::new());
            }
            return;
        }
        // A key pressed while the last one is still showing is for the next picture.
        if said.get_untracked().is_some() {
            on_from();
        }
        let Some(id) = cur.get_untracked() else {
            return;
        };
        remember(std::slice::from_ref(&id));
        push(vec![id.clone()], json!({ "rating": r }));
        said.set(Some(id));
        turn.update_value(|x| *x += 1);
        let mine = turn.get_value();
        set_timeout(
            move || {
                if turn.try_get_value() == Some(mine) {
                    on_from();
                }
            },
            std::time::Duration::from_millis(450),
        );
    };
    let hide = move || {
        if grid.get_untracked() {
            let ids = picked.get_untracked();
            if !ids.is_empty() {
                remember(&ids);
                push(
                    ids,
                    json!({ "hidden": show.get_untracked() != Show::Hidden }),
                );
                picked.set(Vec::new());
            }
            return;
        }
        if said.get_untracked().is_some() {
            on_from();
        }
        if let Some(i) = now.get_untracked() {
            remember(std::slice::from_ref(&i.id));
            push(vec![i.id], json!({ "hidden": !i.hidden }));
        }
    };
    let undo = move || {
        let Some(old) = before.get_value() else {
            return;
        };
        before.set_value(None);
        for (id, rating, hidden) in &old {
            push(
                vec![id.clone()],
                json!({ "rating": rating, "hidden": hidden }),
            );
        }
        if !grid.get_untracked()
            && let [(id, ..)] = old.as_slice()
        {
            go(Some(id.clone()));
        }
    };
    let pick_show = move |s: Show| {
        show.set(s);
        picked.set(Vec::new());
        go(first_of(s));
    };
    let pick_view = move |g: bool| {
        grid.set(g);
        picked.set(Vec::new());
        if !g && cur.with_untracked(Option::is_none) {
            go(first_of(show.get_untracked()));
        }
    };
    let open_one = move |id: String| {
        go(Some(id));
        pick_view(false);
    };
    let leave = Callback::new(move |_: ()| {
        save_comment();
        on_leave.run(None);
    });
    let toggle = move |id: String, range: bool| {
        let from = anchor.get_untracked().filter(|_| range);
        if let Some(from) = from {
            wall.with_untracked(|v| {
                let at = |x: &str| v.iter().position(|i| i.id == x);
                if let (Some(a), Some(b)) = (at(&from), at(&id)) {
                    picked.update(|p| {
                        for i in &v[a.min(b)..=a.max(b)] {
                            if !p.contains(&i.id) {
                                p.push(i.id.clone());
                            }
                        }
                    });
                }
            });
        } else {
            picked.update(|p| match p.iter().position(|x| *x == id) {
                Some(n) => {
                    p.remove(n);
                }
                None => p.push(id.clone()),
            });
        }
        anchor.set(Some(id));
    };

    if !phone {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            let target = ev
                .target()
                .and_then(|e| e.dyn_into::<web_sys::Element>().ok());
            let within = |what: &str| {
                target
                    .as_ref()
                    .is_some_and(|e| e.closest(what).ok().flatten().is_some())
            };
            if ev.default_prevented() || !ready.get_untracked() || filter.open.get_untracked() {
                return;
            }
            if within("input, textarea") {
                // Enter and Esc end the comment, so the keys work on the picture again.
                if within(".rv") && matches!(ev.key().as_str(), "Enter" | "Escape") {
                    ev.prevent_default();
                    if let Some(e) = target
                        .as_ref()
                        .and_then(|e| e.dyn_ref::<web_sys::HtmlElement>())
                    {
                        let _ = e.blur();
                    }
                }
                return;
            }
            if within("dialog, .menu, [aria-expanded='true']") {
                return;
            }
            let key = ev.key();
            if ev.ctrl_key() || ev.meta_key() {
                if key.eq_ignore_ascii_case("z") {
                    ev.prevent_default();
                    undo();
                }
                return;
            }
            if ev.alt_key() {
                return;
            }
            // Held down, a key would run through the whole album.
            if ev.repeat() && !key.starts_with("Arrow") {
                return;
            }
            let ltr = ui.lang.get_untracked() != Lang::Ar;
            match key.as_str() {
                "ArrowRight" if !grid.get_untracked() => step(if ltr { 1 } else { -1 }),
                "ArrowLeft" if !grid.get_untracked() => step(if ltr { -1 } else { 1 }),
                "Escape" if picked.with_untracked(|p| !p.is_empty()) => picked.set(Vec::new()),
                "Escape" => leave.run(()),
                " " if grid.get_untracked() => {
                    // The picture the keyboard is on, else the one selected.
                    let id = target
                        .as_ref()
                        .and_then(|e| e.get_attribute("data-item"))
                        .or_else(|| picked.with_untracked(|p| p.last().cloned()));
                    if let Some(id) = id {
                        ev.prevent_default();
                        open_one(id);
                    }
                }
                "m" | "M" if !grid.get_untracked() => {
                    let field = root
                        .get_untracked()
                        .and_then(|r| r.query_selector(".rv-comment input").ok().flatten())
                        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
                    if let Some(f) = field {
                        ev.prevent_default();
                        let _ = f.focus();
                    }
                }
                "h" | "H" => hide(),
                k => {
                    if let Some((r, _)) = RATINGS.iter().find(|(r, _)| r.eq_ignore_ascii_case(k)) {
                        rate(r);
                    }
                }
            }
        });
        on_cleanup(move || keys.remove());
    }

    let place = move || {
        reviews.state.with(|s| {
            let ReviewState::Ready(Some(r)) = s else {
                return None;
            };
            Some(match r.n {
                Some(n) => {
                    let mut a = FluentArgs::new();
                    a.set("name", r.name.clone());
                    a.set("n", n);
                    t(ui.lang.get(), "mu-place", Some(&a))
                }
                None => r.name.clone(),
            })
        })
    };
    let open_n =
        move || all.with(|v| v.iter().filter(|i| i.rating.is_none() && !i.hidden).count()) as u32;
    let rated_n =
        move || items.with(|v| v.iter().filter(|i| i.rating.is_some() && !i.hidden).count()) as u32;
    let where_at = move || {
        if !ready.get() {
            return None;
        }
        let lang = ui.lang.get();
        // "Not rated, with Amina Belkacem. 8 of 43" (177:22686).
        if grid.get() && chosen.with(|c| c.count() > 0) {
            let s = show.get();
            let first = match s {
                Show::NotRated => Some(t(lang, "mf-none", None)),
                Show::All => None,
                Show::Hidden => Some(t(lang, "md-hidden", None)),
            };
            let mut a = FluentArgs::new();
            a.set("words", chosen.with(|c| c.words(lang, first)));
            a.set("n", wall.with(Vec::len) as u32);
            a.set(
                "total",
                all.with(|v| v.iter().filter(|i| in_tab(i, s)).count()) as u32,
            );
            return Some(t(lang, "mf-line", Some(&a)));
        }
        if grid.get() || cur.with(Option::is_none) {
            let open = open_n();
            return Some(if open == 0 {
                num("rv-rated-n", &[("n", rated_n())])
            } else {
                num("rv-open-n", &[("n", open)])
            });
        }
        let at = line_up.with(|v| {
            let c = cur.get();
            v.iter()
                .position(|i| Some(&i.id) == c.as_ref())
                .map(|p| (p as u32 + 1, v.len() as u32))
        })?;
        let line = num("rv-at", &[("n", at.0), ("total", at.1)]);
        let rated = said
            .get()
            .filter(|_| !phone)
            .and_then(|_| now.get())
            .and_then(|i| i.rating);
        Some(match rated {
            Some(r) => {
                let mut a = FluentArgs::new();
                a.set("at", line);
                a.set("rating", r);
                t(lang, "rv-said", Some(&a))
            }
            None => line,
        })
    };
    let subtitle = move || {
        let (p, w) = (place(), where_at());
        let text = [p, w].into_iter().flatten().collect::<Vec<_>>().sentences();
        view! { <p class="t-label-regular rv-line" role="status">{text}</p> }
    };
    let shows = move || {
        let seg = move |s: Show, label: Signal<String>| {
            view! {
                <button type="button" class="view t-label"
                    aria-pressed=move || if show.get() == s { "true" } else { "false" }
                    on:click=move |_| pick_show(s)>{label}</button>
            }
        };
        let open_label = Signal::derive(move || match open_n() {
            0 => t(ui.lang.get(), "rv-open", None),
            n => num("rv-open-tab", &[("n", n)]),
        });
        view! {
            <div class="views rv-shows">
                {seg(Show::NotRated, open_label)}
                {seg(Show::All, tr("md-all"))}
                {seg(Show::Hidden, tr("md-hidden"))}
            </div>
        }
    };
    // One word that changes the layout to the other one, on PC as on a phone.
    let other_layout = move || {
        view! {
            <Button label=Signal::derive(move || t(ui.lang.get(), if grid.get() { "rv-one" } else { "rv-grid" }, None))
                kind=ButtonKind::Quiet on_click=Callback::new(move |_| pick_view(!grid.get_untracked())) />
        }
    };
    let note = move || {
        let lang = ui.lang.get();
        let line = |icon: Icon, bad: bool, text: String| {
            view! {
                <p class="form-message t-label-regular rv-note" class:form-message-error=bad role="status">
                    <IconView icon=icon size=18 /><span>{text}</span>
                </p>
            }
        };
        if !ready.get() {
            return None;
        }
        if offline.get() {
            return Some(line(Icon::Offline, false, t(lang, "rv-offline", None)));
        }
        if let Some(code) = reviews.failed.get() {
            let mut a = FluentArgs::new();
            a.set("n", reviews.queue.with(Vec::len) as u32);
            a.set("code", code);
            return Some(line(Icon::Alert, true, t(lang, "rv-not-saved", Some(&a))));
        }
        let just = !grid.get()
            && show.get() != Show::Hidden
            && now.with(|i| i.as_ref().is_some_and(|i| i.hidden));
        just.then(|| {
            line(
                Icon::Alert,
                false,
                t(lang, if phone { "rv-hid-phone" } else { "rv-hid" }, None),
            )
        })
    };

    let key = move |r: &'static str, what: &'static str, words: bool| {
        let on = move || {
            !grid.get() && now.with(|i| i.as_ref().is_some_and(|i| i.rating.as_deref() == Some(r)))
        };
        view! {
            <button type="button" class="rv-key" class:rv-key-on=on
                aria-pressed=move || if on() { "true" } else { "false" }
                aria-label=move || format!("{r}, {}", t(ui.lang.get(), what, None))
                on:click=move |_| rate(r)>
                <span class="rv-letter">{r}</span>
                {words.then(|| view! { <span class="t-caption">{tr(what)}</span> })}
            </button>
        }
    };
    let hide_word = Signal::derive(move || {
        let back = if grid.get() {
            show.get() == Show::Hidden
        } else {
            now.with(|i| i.as_ref().is_some_and(|i| i.hidden))
        };
        t(
            ui.lang.get(),
            if back { "rv-unhide" } else { "rv-hide" },
            None,
        )
    });
    let hide_key = move || {
        view! {
            <button type="button" class="rv-key rv-key-hide" on:click=move |_| hide()>
                <span class="rv-letter">"H"</span>
                <span class="t-caption">{hide_word}</span>
            </button>
        }
    };
    let hints = move || {
        let hint = move |k: &'static str, what: &'static str| {
            view! { <span class="rv-hint"><kbd>{tr(k)}</kbd><span class="t-caption">{tr(what)}</span></span> }
        };
        view! {
            <div class="rv-hints">
                {move || if grid.get() {
                    view! {
                        {hint("rv-k-click", "rv-h-select")}{hint("rv-k-rate", "rv-h-rate-all")}
                        {hint("rv-k-hide", "rv-hide")}{hint("rv-k-space", "rv-h-open")}
                    }.into_any()
                } else {
                    view! {
                        {hint("rv-k-arrows", "rv-h-arrows")}{hint("rv-k-rate", "rv-h-rate")}
                        {hint("rv-k-hide", "rv-hide")}{hint("rv-k-comment", "rv-h-comment")}
                        <button type="button" class="rv-hint" on:click=move |_| leave.run(())>
                            <kbd>{tr("rv-k-esc")}</kbd><span class="t-caption">{tr("rv-h-leave")}</span>
                        </button>
                    }.into_any()
                }}
            </div>
        }
    };

    // A swipe on a phone: more across than down.
    let from = StoredValue::new(None::<(i32, i32)>);
    let stage = move || {
        let id = Memo::new(move |_| now.with(|i| i.as_ref().map(|i| i.id.clone())));
        let src = move || {
            let id = id.get()?;
            large
                .urls
                .with(|u| u.get(&id).cloned())
                .or_else(|| thumbs.urls.with(|u| u.get(&id).cloned()))
        };
        Effect::new(move |_| {
            if let Some(id) = id.get() {
                thumbs.want.run(id);
            }
        });
        let film = Memo::new(move |_| {
            now.with(|i| {
                i.as_ref()
                    .filter(|i| i.kind == "video")
                    .map(|i| (i.id.clone(), i.name.clone(), i.seconds))
            })
        });
        let ends = move |by: i32| {
            line_up.with(|v| {
                let c = cur.get();
                let at = v.iter().position(|i| Some(&i.id) == c.as_ref());
                match at {
                    Some(0) if by < 0 => true,
                    Some(n) => by > 0 && n + 1 == v.len(),
                    None => true,
                }
            })
        };
        view! {
            <div class="rv-stage"
                on:pointerdown=move |ev| if phone { from.set_value(Some((ev.client_x(), ev.client_y()))) }
                on:pointercancel=move |_| from.set_value(None)
                on:pointerup=move |ev| {
                    let Some((x, y)) = from.get_value() else { return };
                    from.set_value(None);
                    // Dragging the video's position isn't a swipe.
                    let on_bar = ev.target().and_then(|e| e.dyn_into::<web_sys::Element>().ok())
                        .is_some_and(|e| e.closest(".vd-bar").ok().flatten().is_some());
                    let (dx, dy) = (ev.client_x() - x, ev.client_y() - y);
                    if !on_bar && dx.abs() > 48 && dx.abs() > dy.abs() * 2 {
                        let ltr = ui.lang.get_untracked() != Lang::Ar;
                        step(if (dx < 0) == ltr { 1 } else { -1 });
                    }
                }>
                {move || src().map(|s| view! {
                    <img src=s draggable="false" alt=move || now.with(|i| i.as_ref().map(|i| i.name.clone())) />
                })}
                // Drawn once per video, so a rating doesn't stop it.
                {move || film.get().map(|(id, name, seconds)| view! {
                    <VideoPlayer id=id name=name seconds=seconds originals=originals start=video />
                })}
                {(!phone).then(|| view! {
                    <button type="button" class="rv-arrow rv-previous" aria-label=tr("rv-previous")
                        disabled=move || ends(-1) on:click=move |_| step(-1)><IconView icon=Icon::ChevronStart /></button>
                    <button type="button" class="rv-arrow rv-next" aria-label=tr("rv-next")
                        disabled=move || ends(1) on:click=move |_| step(1)><IconView icon=Icon::Chevron /></button>
                })}
            </div>
        }
    };
    let tile_of = |i: &ReviewItem| Tile {
        id: i.id.clone(),
        kind: i.kind.clone(),
        seconds: i.seconds,
        ..Default::default()
    };
    let strip = move || {
        let bar = NodeRef::<leptos::html::Div>::new();
        // The open one stays in the middle of the strip.
        Effect::new(move |_| {
            let (Some(el), Some(id)) = (bar.get(), cur.get()) else {
                return;
            };
            request_animation_frame(move || {
                let kids = el.children();
                for n in 0..kids.length() {
                    if let Some(k) = kids
                        .item(n)
                        .and_then(|k| k.dyn_into::<web_sys::HtmlElement>().ok())
                        && k.get_attribute("data-item").as_deref() == Some(id.as_str())
                    {
                        el.set_scroll_left(
                            k.offset_left() - (el.client_width() - k.offset_width()) / 2,
                        );
                    }
                }
            });
        });
        view! {
            <div class="rv-strip" node_ref=bar>
                <For each=move || line_up.get() key=|i| i.id.clone() let:i>
                    {
                        let id = StoredValue::new(i.id.clone());
                        let is = move || cur.with(|c| c.as_ref().is_some_and(|c| id.with_value(|i| i == c)));
                        let rated = move || items.with(|v| id.with_value(|id| v.iter().any(|i| i.id == *id && i.rating.is_some())));
                        view! {
                            <button type="button" class="rv-thumb" class:rv-rated=rated tabindex="-1"
                                data-item=i.id.clone() aria-label=i.name.clone()
                                aria-current=move || if is() { "true" } else { "false" }
                                on:click=move |_| go(Some(id.get_value()))>
                                <MediaTile tile=tile_of(&i) thumbs=thumbs />
                            </button>
                        }
                    }
                </For>
            </div>
        }
    };

    let who = Signal::derive(move || {
        let of_workshop = reviews
            .state
            .with(|s| !matches!(s, ReviewState::Ready(Some(r)) if r.kind != "workshop"));
        who_sees(ui.lang.get(), of_workshop)
    });
    let comment_field = move || {
        view! {
            <div class="rv-comment" on:focusout=move |_| save_comment()>
                <TextField label=tr("rv-comment") value=comment />
            </div>
        }
    };
    let people = Signal::derive(move || {
        now.with(|i| i.as_ref().map(|i| i.people.clone()).unwrap_or_default())
    });
    let at = Signal::derive(move || now.with(|i| i.as_ref().map(|i| i.id.clone())));
    let tag_open = RwSignal::new(false);
    let tag_now = Callback::new(move |_| tag_open.set(true));
    let tag_sheet = move || {
        view! {
            <TagSheet open=tag_open item=at
                people=people runs=true edits=true tagging=tagging />
        }
    };
    let beside = move || {
        let options = Signal::derive(move || {
            who.get()
                .into_iter()
                .map(|(value, label)| SelectOption { value, label })
                .collect::<Vec<_>>()
        });
        let has = Memo::new(move |_| now.with(Option::is_some));
        view! {
            <aside class="rv-beside">
                {move || match reviews.state.with(|s| matches!(s, ReviewState::Loading)) {
                    true => (0..4).map(|_| view! { <SkeletonRow /> }).collect_view().into_any(),
                    false => ().into_any(),
                }}
                <Show when=move || has.get() && !grid.get()>
                    <p class="t-label rv-name" dir="ltr">{move || now.get().map(|i| i.name)}</p>
                    <p class="t-caption rv-by">{move || now.get().map(|i| {
                        let lang = ui.lang.get();
                        let at = taken(lang, &i.at).unwrap_or_default();
                        match i.by {
                            Some(by) => {
                                let mut a = FluentArgs::new();
                                a.set("name", by);
                                a.set("at", at);
                                t(lang, "rv-by", Some(&a))
                            }
                            None => at,
                        }
                    })}</p>
                    <Select label=tr("rv-who") options=options value=shared on_pick=pick_who shown=seen_names />
                    {seen_sheet}
                    <OnPicture people=people item=at tagging=tagging on_tag=tag_now />
                    {tag_sheet}
                    {comment_field()}
                </Show>
            </aside>
        }
    };

    let filter_button = move || {
        view! {
            <Show when=move || ready.get() && !all.with(Vec::is_empty)>
                <MediaFilter filter=filter phone=phone tiles=tiles shown=Signal::derive(move || wall.with(Vec::len) as u32)
                    runs=true review=true tab=Signal::derive(move || show.get() != Show::All) />
            </Show>
        }
    };
    let empty = move || {
        let lang = ui.lang.get();
        // Some are there, only none the filter lets through.
        if chosen.with(|c| c.count() > 0) && all.with(|v| v.iter().any(|i| in_tab(i, show.get()))) {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "mf-no-match", None) body=""
                    action=Box::new(move || view! {
                        <Button label=tr("mf-clear") kind=ButtonKind::Secondary on_click=Callback::new(move |_| filter.clear()) />
                    }.into_any()) />
            }
            .into_any();
        }
        if show.get() == Show::Hidden {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "rv-none-hidden", None) body="" />
            }
            .into_any();
        }
        let album = reviews.state.with(|s| match s {
            ReviewState::Ready(Some(r)) => Some(r.album.clone()),
            _ => None,
        });
        let parts = items.with(|v| {
            RATINGS
                .iter()
                .filter_map(|(r, _)| {
                    let n = v
                        .iter()
                        .filter(|i| !i.hidden && i.rating.as_deref() == Some(*r))
                        .count();
                    (n > 0).then(|| format!("{r} {n}"))
                })
                .collect::<Vec<_>>()
        });
        let hidden = items.with(|v| v.iter().filter(|i| i.hidden).count()) as u32;
        let mut body = parts.join(&t(lang, "rv-comma", None));
        if !body.is_empty() {
            body.push('.');
        }
        if hidden > 0 {
            body = format!("{body} {}", num("rv-hidden-n", &[("n", hidden)]));
        }
        let title = match rated_n() {
            0 => t(lang, "rv-nothing", None),
            n => num("rv-all-rated", &[("n", n)]),
        };
        view! {
            <StateBlock icon=Icon::Workshop title=title body=body.trim().to_string()
                action=Box::new(move || view! {
                    <Button label=tr(if album.is_some() { "rv-back" } else { "rv-back-media" }) kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| { save_comment(); on_leave.run(album.clone()) }) />
                }.into_any()) />
        }
        .into_any()
    };

    // Touch and hold on a phone starts a selection; after it, a tap adds or takes away.
    let held = StoredValue::new(false);
    let press = StoredValue::new(0u32);
    let grid_view = move || {
        view! {
            <div class="rv-wall">
                <For each=move || wall.get() key=|i| i.id.clone() let:i>
                    {
                        let id = StoredValue::new(i.id.clone());
                        let on = move || picked.with(|p| id.with_value(|i| p.contains(i)));
                        view! {
                            <button type="button" class="rv-cell" data-item=i.id.clone()
                                aria-label=i.name.clone()
                                aria-pressed=move || if on() { "true" } else { "false" }
                                on:contextmenu=move |ev| if phone { ev.prevent_default() }
                                on:pointerdown=move |_| if phone {
                                    held.set_value(false);
                                    press.update_value(|p| *p += 1);
                                    let mine = press.get_value();
                                    set_timeout(move || {
                                        if press.try_get_value() == Some(mine) {
                                            held.set_value(true);
                                            toggle(id.get_value(), false);
                                        }
                                    }, std::time::Duration::from_millis(450));
                                }
                                on:pointerup=move |_| press.update_value(|p| *p += 1)
                                on:pointercancel=move |_| press.update_value(|p| *p += 1)
                                on:dblclick=move |_| if !phone { open_one(id.get_value()) }
                                on:click=move |ev| {
                                    if !phone {
                                        toggle(id.get_value(), ev.shift_key());
                                    } else if held.get_value() {
                                        held.set_value(false);
                                    } else if picked.with_untracked(Vec::is_empty) {
                                        open_one(id.get_value());
                                    } else {
                                        toggle(id.get_value(), false);
                                    }
                                }>
                                <MediaTile tile=tile_of(&i) thumbs=thumbs />
                            </button>
                        }
                    }
                </For>
            </div>
        }
    };
    let selection = move || {
        let n = picked.with(Vec::len) as u32;
        (grid.get() && n > 0).then(|| {
            view! {
                <div class="rv-selection">
                    <span class="rv-count t-label" role="status">{num("rv-selected", &[("n", n)])}</span>
                    {RATINGS.map(|(r, what)| key(r, what, false))}
                    {hide_key()}
                </div>
            }
        })
    };

    #[derive(Clone, Copy, PartialEq)]
    enum Body {
        Loading,
        Error,
        Empty,
        One,
        Grid,
    }
    let body = Memo::new(move |_| {
        reviews.state.with(|s| match s {
            ReviewState::Loading => Body::Loading,
            ReviewState::Error(_) => Body::Error,
            ReviewState::Ready(None) => Body::Empty,
            ReviewState::Ready(Some(_)) if grid.get() => {
                if wall.with(Vec::is_empty) {
                    Body::Empty
                } else {
                    Body::Grid
                }
            }
            ReviewState::Ready(Some(_)) if now.with(Option::is_some) => Body::One,
            // Before the first one is chosen, not "all rated" for a blink.
            ReviewState::Ready(Some(_)) if !begun.get() => Body::Loading,
            ReviewState::Ready(Some(_)) => Body::Empty,
        })
    });
    let error = move || {
        let code = reviews.state.with(|s| match s {
            ReviewState::Error(c) => c.clone(),
            _ => String::new(),
        });
        let mut a = FluentArgs::new();
        a.set("code", code);
        view! {
            <StateBlock icon=Icon::Alert title=t(ui.lang.get(), "rv-error", None)
                body=t(ui.lang.get(), "server-error", Some(&a))
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                }.into_any()) />
        }
    };

    if phone {
        let menu = RwSignal::new(false);
        let who_now = Signal::derive(move || {
            if let Some(names) = seen_names.get() {
                return names;
            }
            let v = shared.get();
            who.get()
                .into_iter()
                .find(|(k, _)| *k == v)
                .map(|(_, l)| l)
                .unwrap_or_default()
        });
        return view! {
            <div class="rv rv-phone" class:rv-selecting=move || grid.get() && picked.with(|p| !p.is_empty()) node_ref=root>
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=leave />
                    <span class="rv-spacer"></span>
                    {filter_button()}
                    {other_layout()}
                </nav>
                <div class="rv-head">
                    <h1 class="t-title">{tr("rv-title")}</h1>
                    {subtitle}
                </div>
                {note}
                <Show when=move || grid.get() && ready.get()>{shows()}</Show>
                {move || match body.get() {
                    Body::Loading => view! {
                        <div class="rv-loading" role="status" aria-label=tr("md-loading")>
                            <SkeletonCard />{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}
                        </div>
                    }.into_any(),
                    Body::Error => error().into_any(),
                    Body::Empty => empty(),
                    Body::Grid => view! {
                        {grid_view()}
                        <Show when=move || picked.with(Vec::is_empty)>
                            <p class="t-caption rv-tip">{tr("rv-tip")}</p>
                        </Show>
                    }.into_any(),
                    Body::One => view! {
                        {stage()}
                        <div class="rv-keys">{RATINGS.map(|(r, what)| key(r, what, false))}</div>
                        <div class="rv-more">
                            <Button label=Signal::derive(move || t(ui.lang.get(),
                                    if now.with(|i| i.as_ref().is_some_and(|i| i.hidden)) { "rv-undo" } else { "rv-hide-button" }, None))
                                kind=ButtonKind::Secondary on_click=Callback::new(move |_| hide()) />
                            <Button label=tr("tg-title") kind=ButtonKind::Quiet on_click=tag_now />
                            <span class="rv-spacer"></span>
                            <Button label=tr("rv-next-button") kind=ButtonKind::Quiet on_click=Callback::new(move |_| on_from()) />
                        </div>
                        <div class="rv-rows">
                            <ListRow title=tr("rv-who") caption=who_now end=RowEnd::Chevron
                                on_click=Callback::new(move |_| menu.set(true)) />
                            <ChoiceMenu title=tr("rv-who") options=who value=shared open=menu phone=true on_pick=pick_who />
                            {seen_sheet}
                            <Show when=move || !people.with(Vec::is_empty)>
                                <ListRow title=tr("tg-on") end=RowEnd::Chevron on_click=tag_now
                                    caption=Signal::derive(move || people.with(|p| some_names(ui.lang.get(), p, 2))) />
                            </Show>
                        </div>
                        <NoPostsNotes people=people item=at tagging=tagging />
                        {tag_sheet}
                        {comment_field()}
                    }.into_any(),
                }}
                {selection}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="rv rv-pc" node_ref=root>
            <div class="rv-main" class:rv-in-grid=move || grid.get()>
                <div class="rv-top">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=leave />
                    <div class="rv-head">
                        <h1 class="t-title">{tr("rv-title")}</h1>
                        {subtitle}
                    </div>
                </div>
                <div class="rv-views">
                    {shows()}
                    <span class="rv-spacer"></span>
                    {filter_button()}
                    {other_layout()}
                </div>
                {note}
                {move || match body.get() {
                    Body::Loading => view! {
                        <div class="rv-loading" role="status" aria-label=tr("md-loading")>
                            <SkeletonCard /><SkeletonRow />
                        </div>
                    }.into_any(),
                    Body::Error => error().into_any(),
                    Body::Empty => empty(),
                    Body::Grid => view! { {grid_view()}{selection}{hints()} }.into_any(),
                    Body::One => view! {
                        {stage()}
                        <div class="rv-keys">
                            {RATINGS.map(|(r, what)| key(r, what, true))}
                            <span class="rv-spacer"></span>
                            {hide_key()}
                        </div>
                        {strip()}
                        {hints()}
                    }.into_any(),
                }}
            </div>
            <Show when=move || !grid.get()>{beside()}</Show>
        </div>
    }
    .into_any()
}

/// Debug pages: `#review-{full,grid,select,rated,hidden,comment,done,none,loading,error,
/// unsaved,offline,video}`.
#[cfg(debug_assertions)]
#[component]
pub fn ReviewPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let pc = use_pc();
    let r = Reviews::new();
    // `#review-gridfilter`, `#review-filter`.
    let filter = Filter::new();
    if state == "gridfilter" {
        filter
            .people
            .set(crate::screens::tagging::debug_people()[..1].to_vec());
    }
    filter.open.set(state == "filter");
    // Figma's 61, 43 of them still to rate; the twelve that show come first.
    let art = [2, 6, 3, 9, 1, 21, 11, 5, 22, 4, 2, 6];
    let is_grid = matches!(state.as_str(), "grid" | "select" | "gridfilter");
    let items: Vec<ReviewItem> = (0..61u32)
        .map(|n| {
            // One by one opens on the 18th.
            let shown = if is_grid { n } else { (n + 1) % 12 };
            let pic = if n == 17 {
                11
            } else {
                art[shown as usize % 12]
            };
            let done = state == "done" || (if is_grid { n >= 43 } else { n < 17 || n == 60 });
            ReviewItem {
                id: format!("{pic}.r{n}"),
                kind: if state == "video" && n == 17 {
                    "video"
                } else {
                    "picture"
                }
                .into(),
                seconds: (state == "video" && n == 17).then_some(75),
                name: if state == "video" && n == 17 {
                    "VID_4382.mp4".into()
                } else {
                    format!("IMG_{}.jpg", 4364 + n)
                },
                by: Some("Rania Saidi".into()),
                at: "2026-12-06T15:42:00".into(),
                rating: done.then(|| {
                    match n {
                        0..9 => "A",
                        9..39 => "B",
                        39..53 => "C",
                        _ => "F",
                    }
                    .to_string()
                }),
                hidden: state == "hidden" && n == 17,
                shared_with: "album".into(),
                seen_by: Vec::new(),
                comment: (state == "comment" && n == 17)
                    .then(|| "Crop the left side for the workshop page".into()),
                size: Some(4_000_000),
                people: if n == 17 || (state == "gridfilter" && n < 8) {
                    crate::screens::tagging::debug_people()
                } else {
                    Vec::new()
                },
            }
        })
        .map(|mut i| {
            if state == "rated" && i.id == "11.r17" {
                i.rating = Some("A".into());
            }
            i
        })
        .collect();
    let mut items = items;
    if state == "done" {
        for n in 0..5 {
            let mut h = items[n].clone();
            h.id = format!("1.h{n}");
            h.hidden = true;
            items.push(h);
        }
    }
    let select: Vec<String> = if state == "select" || (state == "grid" && pc.get_untracked()) {
        [1, 2, 5]
            .iter()
            .map(|n: &usize| items[*n].id.clone())
            .collect()
    } else {
        Vec::new()
    };
    r.state.set(match state.as_str() {
        "loading" => ReviewState::Loading,
        "error" => ReviewState::Error("D-503".into()),
        _ => ReviewState::Ready(Some(Review {
            album: "e".into(),
            name: "Embedded Systems".into(),
            kind: "workshop".into(),
            session: Some("s2".into()),
            n: Some(2),
            items,
        })),
    });
    if state == "unsaved" {
        r.queue.set(
            (0..3)
                .map(|_| Mark {
                    items: vec![],
                    change: json!({}),
                })
                .collect(),
        );
        r.failed.set(Some("D-500".into()));
    }
    let thumbs = crate::screens::media::debug_thumbs();
    let show = if state == "none" {
        Show::Hidden
    } else {
        Show::NotRated
    };
    let start = StoredValue::new(Some((show, is_grid, select)));
    let first = StoredValue::new(
        matches!(state.as_str(), "rated" | "hidden").then(|| "11.r17".to_string()),
    );
    let offline = state == "offline";
    let film = (state == "video").then_some("playing");
    let screen = move |phone: bool| {
        view! {
            <ReviewScreen reviews=r phone=phone offline=offline thumbs=thumbs large=thumbs
                on_mark=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                on_leave=Callback::new(|_| ()) start=start.get_value() said_first=first.get_value()
                originals=Originals { url: Callback::new(|_| ()) } video=film
                tagging=crate::screens::tagging::debug_tagging("") filter=filter />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("media")>{screen(false)}</PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, rating: Option<&str>, hidden: bool) -> ReviewItem {
        ReviewItem {
            id: id.into(),
            kind: "picture".into(),
            seconds: None,
            name: String::new(),
            by: None,
            at: String::new(),
            size: None,
            rating: rating.map(str::to_string),
            hidden,
            shared_with: "album".into(),
            seen_by: Vec::new(),
            comment: None,
            people: Vec::new(),
        }
    }

    #[test]
    fn the_next_one_goes_round_and_skips_rated_and_hidden() {
        let v = [
            item("a", None, false),
            item("b", Some("A"), false),
            item("c", None, true),
            item("d", None, false),
        ];
        assert_eq!(next_open(&v, Some("a")).as_deref(), Some("d"));
        assert_eq!(next_open(&v, Some("d")).as_deref(), Some("a"));
        assert_eq!(next_open(&v, None).as_deref(), Some("a"));
        assert_eq!(next_open(&v[..2], Some("a")), None);
    }

    #[test]
    fn a_mark_changes_only_what_it_names() {
        let mut v = [item("a", Some("B"), true), item("b", None, false)];
        v[0].comment = Some("crop".into());
        let mark = |change| Mark {
            items: vec!["a".into()],
            change,
        };
        apply(&mut v, &mark(json!({ "hidden": false })));
        assert_eq!((v[0].rating.as_deref(), v[0].hidden), (Some("B"), false));
        apply(&mut v, &mark(json!({ "rating": null, "comment": "" })));
        assert_eq!((v[0].rating.clone(), v[0].comment.clone()), (None, None));
        assert_eq!(v[1], item("b", None, false));
    }
}
