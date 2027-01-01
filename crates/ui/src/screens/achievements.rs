//! P6.03 Achievements (187:31277; PC 453:148187): what the club won, the latest first, on a
//! copper trace, with pictures for the two latest. And the same results on a projector
//! (187:32865), one after the other.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::achievements::{Home, Row, file_key};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::comma;
use crate::screens::media::Thumbs;
use crate::screens::task_words::say;
use crate::shared::load::Load;

pub type HomeState = Load<Home>;

/// How many have their picture in the list.
const SHOWN: usize = 2;

/// Its pictures, small for tiles and large to look at.
#[derive(Clone, Copy)]
pub struct Shots {
    pub small: Thumbs,
    pub large: Thumbs,
}

/// What stands for it: its cover, or the media team's poster.
pub fn face(r: &Row) -> Option<String> {
    r.poster
        .as_ref()
        .map(|p| file_key(&p.file))
        .or_else(|| r.cover.as_ref().map(|c| c.key()))
}

/// "Roboko 2026, November"; the year after the month when the name hasn't it.
pub fn event_line(lang: Lang, r: &Row) -> String {
    let Some(d) = r.day.as_deref().and_then(Day::parse) else {
        return r.event.clone();
    };
    let mut when = d.month_year(lang);
    let year = d.year.to_string();
    if r.event.contains(&year) {
        when = when.trim_end_matches(&year).trim_end().to_string();
    }
    format!("{}{}{when}", r.event, comma(lang))
}

/// "Roboko 2026, Sat 21 Nov, ENP Algiers".
pub fn full_line(lang: Lang, event: &str, day: Option<&str>, location: Option<&str>) -> String {
    let day = day.and_then(Day::parse).map(|d| {
        if event.contains(&d.year.to_string()) {
            d.short_with_weekday(lang)
        } else {
            d.format_with_weekday(lang)
        }
    });
    [
        Some(event.to_string()),
        day,
        location.map(|l| l.trim().to_string()),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(comma(lang))
}

/// A picture as it comes; what it is of, for a screen reader.
#[component]
pub fn Shown(
    #[prop(into)] key: String,
    of: Thumbs,
    #[prop(optional, into)] alt: String,
) -> impl IntoView {
    of.want.run(key.clone());
    let url = Memo::new(move |_| of.urls.with(|u| u.get(&key).cloned()));
    view! {
        <span class="ach-shown">
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt=alt.clone() draggable="false" /> })}
        </span>
    }
}

#[derive(Clone, Copy)]
pub struct ListActs {
    pub back: Callback<()>,
    pub open: Callback<String>,
    /// Shows them one after the other, from the first.
    pub present: Callback<()>,
    pub add: Callback<()>,
    pub retry: Callback<()>,
}

#[component]
pub fn Achievements(
    #[prop(into)] state: Signal<HomeState>,
    shots: Shots,
    acts: ListActs,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// A result that was just deleted, its Undo, or that it wasn't.
    #[prop(into)]
    note: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(h) if h.edits)));
    let any = Memo::new(move |_| {
        state.with(|s| matches!(s, Load::Ready(h) if h.results.iter().any(|r| !r.draft)))
    });
    let buttons = move || {
        view! {
            <div class="ach-buttons">
                {any.get().then(|| view! { <Button label=tr("ach-present") kind=ButtonKind::Quiet on_click=acts.present /> })}
                {edits.get().then(|| view! { <Button label=tr("ach-new") kind=ButtonKind::Secondary on_click=acts.add /> })}
            </div>
        }
    };
    let row = move |k: usize, r: Row| {
        let lang = ui.lang.get();
        let id = r.id.clone();
        let line = event_line(lang, &r);
        let (small, big) = match &r.result {
            Some(x) => (line.clone(), x.clone()),
            None => (
                r.day
                    .as_deref()
                    .and_then(Day::parse)
                    .map(|d| d.month_year(lang))
                    .unwrap_or_default(),
                r.event.clone(),
            ),
        };
        let cover = face(&r).filter(|_| k < SHOWN);
        let draft = r.draft.then(|| t(lang, "ach-draft", None));
        view! {
            <li class="ach-row ach-stop">
                <button type="button" class="ach-open" on:click=move |_| acts.open.run(id.clone())>
                    {(!small.is_empty() || draft.is_some()).then(|| view! {
                        <span class="t-label ach-line">
                            <span dir="auto">{small}</span>
                            {draft.map(|d| view! { <span class="ach-draft">{d}</span> })}
                        </span>
                    })}
                    <span class="t-display ach-place" dir="auto">{big}</span>
                    {cover.map(|key| view! { <span class="ach-cover"><Shown key=key of=shots.large /></span> })}
                </button>
            </li>
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <ul class="ach-list" aria-busy="true" aria-label=tr("clb-loading")>
                    {(0..3).map(|k| view! {
                        <li class="ach-row ach-stop">
                            <span class="sk ach-sk-line"></span><span class="sk ach-sk-place"></span>
                            {(k < SHOWN).then(|| view! { <span class="sk ach-cover"></span> })}
                        </li>
                    }).collect_view()}
                </ul>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "ach-not-loaded", code, acts.retry),
            Load::Ready(h) if h.results.is_empty() => view! {
                <div class="state-block"><IconView icon=Icon::Trophy size=32 /><h2 class="t-headline">{t(lang, "ach-none", None)}</h2></div>
            }
            .into_any(),
            Load::Ready(h) => {
                let old = move || {
                    let at = loaded_at.get();
                    (offline.get() || at.is_some()).then(|| offline_line(ui.lang.get(), at))
                };
                view! {
                    {old}
                    <ul class="ach-list">{h.results.into_iter().enumerate().map(|(k, r)| row(k, r)).collect_view()}</ul>
                }
                .into_any()
            }
        }
    };
    view! {
        <div class="pj-page ach" class:cb-pane=!phone role="region" aria-label=tr("ach-title")>
            {phone.then(|| view! {
                <nav class="cb-nav cb-nav-phone">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                    {buttons}
                </nav>
            })}
            <header class="ach-head">
                <h1 class="t-large-title">{tr("ach-title")}</h1>
                {(!phone).then_some(buttons)}
            </header>
            {note.run()}
            {body}
        </div>
    }
}

/// "Line follower Nour. Mehdi, Lina, Yanis and Sara."
fn who(lang: Lang, r: &Row) -> String {
    let first: Vec<String> = r
        .names
        .iter()
        .map(|n| crate::shared::names::first_name(n).to_string())
        .collect();
    let team = match first.split_last() {
        Some(_) if first.len() > 6 => {
            crate::screens::task_words::count(lang, "ach-team-of", first.len() as u32)
        }
        Some((last, rest)) if !rest.is_empty() => say(
            lang,
            "ls-and",
            [("names", rest.join(comma(lang))), ("last", last.clone())],
        ),
        Some((last, _)) => last.clone(),
        None => String::new(),
    };
    let parts = r
        .project
        .clone()
        .into_iter()
        .chain((!team.is_empty()).then_some(team));
    crate::screens::task_words::sentences(parts)
}

/// Every result on the whole screen, for a projector: the arrows, a press on either half or
/// a swipe goes from one to the next.
#[component]
pub fn Present(
    #[prop(into)] rows: Signal<Vec<Row>>,
    at: RwSignal<usize>,
    shots: Shots,
    open: RwSignal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<leptos::html::Div>::new();
    let step = move |by: i32| {
        let all = rows.with_untracked(Vec::len);
        at.update(|n| *n = (*n as i32 + by).clamp(0, all.saturating_sub(1) as i32) as usize);
    };
    let along = move || {
        if ui.lang.get_untracked() == Lang::Ar {
            -1
        } else {
            1
        }
    };
    let close = whole_screen(root, open, move |key| match key {
        "ArrowRight" => step(along()),
        "ArrowLeft" => step(-along()),
        "PageDown" | " " | "ArrowDown" => step(1),
        "PageUp" | "ArrowUp" => step(-1),
        _ => {}
    });
    // The next one is ready before it is asked for.
    Effect::new(move |_| {
        let n = at.get();
        let key = rows.with(|r| r.get(n + 1).and_then(face));
        if let Some(key) = key {
            shots.large.want.run(key);
        }
    });
    let swipe = Swipe::new();
    let shown = move || {
        let lang = ui.lang.get();
        let n = at.get();
        let r = rows.with(|r| r.get(n).cloned())?;
        let (line, big) = match &r.result {
            Some(x) => (r.event.clone(), x.clone()),
            None => (String::new(), r.event.clone()),
        };
        let sides = |(k, v): (&'static str, i32)| {
            view! { <button type="button" class="prs-side" aria-label=tr(k) on:click=move |_| step(v)></button> }
        };
        Some(view! {
            <div class="prs-picture">
                {face(&r).map(|key| view! { <Shown key=key of=shots.large alt=r.event.clone() /> })}
            </div>
            <div class="prs-words" aria-live="polite">
                <div class="prs-said">
                    {(!line.is_empty()).then(|| view! { <p class="prs-event" dir="auto">{line}</p> })}
                    <h1 class="prs-place" dir="auto">{big}</h1>
                    <p class="prs-who" dir="auto">{who(lang, &r)}</p>
                </div>
            </div>
            <div class="prs-sides">{[("ach-previous", -1), ("ach-next", 1)].map(sides).into_iter().collect_view()}</div>
        })
    };
    let count = move || {
        say(
            ui.lang.get(),
            "ach-n-of",
            [
                ("n", (at.get() + 1).to_string()),
                ("of", rows.with(Vec::len).to_string()),
            ],
        )
    };
    view! {
        <div class="prs" node_ref=root tabindex="-1" role="dialog" aria-modal="true" aria-label=tr("ach-present")
            on:pointerdown=move |ev| swipe.down(&ev)
            on:pointerup=move |ev| if let Some(by) = swipe.up(&ev) { step(by * along()) }>
            {shown}
            <div class="prs-foot">
                <span class="t-body">{count}</span>
                <span class="prs-keys" aria-hidden="true">
                    <kbd class="mono t-caption">"← →"</kbd><span class="t-caption">{tr("ach-keys-move")}</span>
                    <kbd class="mono t-caption">{tr("ach-keys-esc")}</kbd><span class="t-caption">{tr("ach-keys-leave")}</span>
                </span>
            </div>
            <span class="prs-close"><IconButton icon=Icon::Close label=tr("ach-present-close") on_click=close /></span>
        </div>
    }
}

/// How far a finger went across: to the next one or back.
#[derive(Clone, Copy)]
pub struct Swipe(StoredValue<Option<(i32, i32)>>);

impl Swipe {
    pub fn new() -> Self {
        Self(StoredValue::new(None))
    }

    pub fn down(self, ev: &web_sys::PointerEvent) {
        if ev.pointer_type() != "mouse" {
            self.0.set_value(Some((ev.client_x(), ev.client_y())));
        }
    }

    /// 1 when it went to the left, -1 to the right.
    pub fn up(self, ev: &web_sys::PointerEvent) -> Option<i32> {
        let (x, y) = self.0.try_update_value(Option::take).flatten()?;
        let (dx, dy) = (ev.client_x() - x, ev.client_y() - y);
        (dx.abs() > 48 && dx.abs() > 2 * dy.abs()).then_some(if dx < 0 { 1 } else { -1 })
    }
}

thread_local! {
    /// Those open over the app, the last one on top: only it hears the keyboard.
    static OVER: std::cell::RefCell<Vec<RwSignal<bool>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What stands over the whole app: the keyboard is its own, Esc and Back leave it, and what
/// it was opened from gets the keyboard back. What closes it.
pub fn whole_screen(
    root: NodeRef<leptos::html::Div>,
    open: RwSignal<bool>,
    key: impl Fn(&str) + 'static,
) -> Callback<()> {
    use wasm_bindgen::JsCast;
    let no = Signal::stored(false);
    let on_close = crate::shared::leaving::Leaving::page(open, no, no).close();
    OVER.with_borrow_mut(|o| o.push(open));
    let before = document()
        .active_element()
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    let before = StoredValue::new_local(before);
    Effect::new(move |_| {
        if let Some(r) = root.get() {
            let _ = r.focus();
        }
    });
    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        let over = ev
            .target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest("dialog, input, .menu").ok().flatten())
            .is_some();
        let top = OVER.with_borrow(|o| o.last() == Some(&open));
        if !top || ev.default_prevented() || over || ev.ctrl_key() || ev.meta_key() || ev.alt_key()
        {
            return;
        }
        match ev.key().as_str() {
            "Escape" if document().fullscreen_element().is_none() => {
                ev.prevent_default();
                on_close.run(());
            }
            "Tab" => hold_tab(root, &ev),
            // A button in it is pressed with Space.
            " " if document()
                .active_element()
                .is_some_and(|e| e.tag_name() == "BUTTON") => {}
            k => key(k),
        }
    });
    on_cleanup(move || {
        keys.remove();
        OVER.with_borrow_mut(|o| o.retain(|x| *x != open));
        if let Some(Some(b)) = before.try_get_value() {
            let _ = b.focus();
        }
    });
    on_close
}

/// Tab goes round inside it.
fn hold_tab(root: NodeRef<leptos::html::Div>, ev: &web_sys::KeyboardEvent) {
    use wasm_bindgen::JsCast;
    let Some(r) = root.get_untracked() else {
        return;
    };
    let Ok(all) = r.query_selector_all("button:not([disabled]), a[href], video, [tabindex=\"0\"]")
    else {
        return;
    };
    let at = |k: u32| {
        all.item(k)
            .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
    };
    let n = all.length();
    if n == 0 {
        ev.prevent_default();
        return;
    }
    let (first, last) = (at(0), at(n - 1));
    let now = document().active_element();
    let is = |e: &Option<web_sys::HtmlElement>| matches!((e, &now), (Some(e), Some(now)) if e.is_same_node(Some(now)));
    let inside = now.as_ref().is_some_and(|e| r.contains(Some(e)));
    let to = match ev.shift_key() {
        true if is(&first) || !inside || now.as_ref().is_some_and(|e| r.is_same_node(Some(e))) => {
            last
        }
        false if is(&last) || !inside => first,
        _ => return,
    };
    if let Some(e) = to {
        ev.prevent_default();
        let _ = e.focus();
    }
}

/// The round mark over a video that isn't playing.
pub fn video_mark() -> impl IntoView {
    view! { <span class="ach-video"><IconView icon=Icon::Video /></span> }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(event: &str) -> Row {
        Row {
            event: event.into(),
            day: Some("2026-11-21".into()),
            ..Row::default()
        }
    }

    #[test]
    fn the_year_is_said_once() {
        assert_eq!(
            event_line(Lang::En, &row("Roboko 2026")),
            "Roboko 2026, November"
        );
        assert_eq!(
            event_line(Lang::En, &row("IEEE Xtreme 18.0")),
            "IEEE Xtreme 18.0, November 2026"
        );
        assert_eq!(
            full_line(Lang::En, "Roboko 2026", Some("2026-11-21"), Some("ENP")),
            "Roboko 2026, Sat 21 Nov, ENP"
        );
        assert_eq!(full_line(Lang::En, "Roboko", None, None), "Roboko");
    }

    #[test]
    fn who_did_it() {
        let r = Row {
            project: Some("Nour".into()),
            names: vec!["Mehdi Saadi".into(), "Lina Haddad".into()],
            ..row("Roboko")
        };
        let said = who(Lang::En, &r).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(said, "Nour. Mehdi and Lina");
    }
}
