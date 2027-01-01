//! P6.04 One achievement (187:31702; PC 187:32341, the whole window 266:88076): its pictures
//! or the media team's poster, what was won and how, its story and moments, the team, the
//! project and the files. What is empty shows nothing (R78).

use leptos::portal::Portal;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::achievements::{Mate, Page, Part, Shot, file_key};
use wameedh_supa::session_content::Attached;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RowEnd, SectionHeader, Sheet,
    SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::achievements::{Shots, Shown, Swipe, full_line, video_mark, whole_screen};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::comma;
use crate::screens::task_words::say;
use crate::screens::video::{Originals, VideoPlayer};
use crate::screens::workshop_task_files::{FileRows, Opens};
use crate::shared::load::Load;

pub type PageState = Load<Page>;

/// Opens a result in Club, from any page.
#[derive(Clone, Copy)]
pub struct OpensResult(pub Callback<String>);

/// The moments that show before "All 24": two rows or so.
const FEW: usize = 6;
const FEW_PC: usize = 8;

/// What is open over the page.
#[derive(Clone, Copy)]
pub struct Look {
    /// A cover or a moment, by its place among them all.
    pub moment: RwSignal<bool>,
    pub at: RwSignal<usize>,
    /// PC: the page on the whole window.
    pub full: RwSignal<bool>,
    pub about: RwSignal<bool>,
    /// Every moment, not the first ones.
    pub all: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// Its link was copied just now.
    pub copied: RwSignal<bool>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            moment: RwSignal::new(false),
            at: RwSignal::new(0),
            full: RwSignal::new(false),
            about: RwSignal::new(false),
            all: RwSignal::new(false),
            failed: RwSignal::new(None),
            copied: RwSignal::new(false),
        }
    }

    pub fn clear(self) {
        for s in [self.moment, self.full, self.about, self.all, self.copied] {
            s.set(false);
        }
        self.failed.set(None);
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub edit: Callback<()>,
    pub share: Callback<()>,
    /// From this one on.
    pub present: Callback<()>,
    /// Opens somebody's profile; nobody's for a visitor.
    pub person: Signal<Option<Callback<(String, String)>>>,
    pub file: Opens,
    /// The ticket that asks Media for pictures.
    pub task: Callback<String>,
}

/// Its facts, and the club's results there when there is more than this one.
fn facts(lang: Lang, p: &Page) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = p
        .parts
        .iter()
        .filter_map(|x| match x {
            Part::Fact { label, value } => Some((label.clone(), value.clone())),
            _ => None,
        })
        .collect();
    if p.others.len() > 1 {
        let years = p.others.iter().map(|o| {
            say(
                lang,
                "ach-in-year",
                [("result", o.result.clone()), ("year", o.year.to_string())],
            )
        });
        let years = years.collect::<Vec<_>>().join(comma(lang));
        all.push((t(lang, "ach-ours", None), years));
    }
    all
}

pub fn fact_rows(all: Vec<(String, String)>) -> impl IntoView {
    view! {
        <ListCard>
            {all.into_iter().map(|(k, v)| view! {
                <div class="row ach-fact">
                    <span class="row-text"><span class="row-title t-body" dir="auto">{k}</span></span>
                    <span class="row-value t-body" dir="auto">{v}</span>
                </div>
            }).collect_view()}
        </ListCard>
    }
}

#[component]
pub fn Achievement(
    #[prop(into)] state: Signal<PageState>,
    look: Look,
    shots: Shots,
    originals: Originals,
    acts: Acts,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => Some(p.clone()),
            _ => None,
        })
    });
    let edits = Memo::new(move |_| page.with(|p| p.as_ref().is_some_and(|p| p.edits)));
    let nav = move || {
        view! {
            <nav class="cb-nav" class:cb-nav-phone=phone>
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                <span class="ach-buttons">
                    {move || edits.get().then(|| view! { <Button label=tr("clb-edit") kind=ButtonKind::Quiet on_click=acts.edit /> })}
                    {move || page.with(Option::is_some).then(|| view! { <IconButton icon=Icon::Share label=tr("wp-share") on_click=acts.share /> })}
                </span>
            </nav>
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.with(|s| match s {
            Load::Loading => Load::Loading,
            Load::Error(c) => Load::Error(c.clone()),
            Load::Ready(_) => Load::Ready(()),
        }) {
            Load::Loading => view! {
                <div class="ach-waits" role="status" aria-label=tr("clb-loading")>
                    <span class="sk ach-big"></span>
                    <span class="sk ach-sk-line"></span><span class="sk ach-sk-place"></span>
                    <span class="sk ach-sk-text"></span><span class="sk ach-sk-text"></span>
                    {(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) if code == "W-404" => view! {
                <StateBlock icon=Icon::Trophy title=t(lang, "ach-gone", None) body=t(lang, "ach-gone-body", None)
                    action=Box::new(move || view! { <Button label=tr("ach-title") kind=ButtonKind::Secondary on_click=acts.back /> }.into_any()) />
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "ach-one-not-loaded", code, acts.retry),
            Load::Ready(()) => {
                let old = move || {
                    let at = loaded_at.get();
                    (offline.get() || at.is_some()).then(|| offline_line(ui.lang.get(), at))
                };
                view! {
                    {old}
                    {move || page.get().map(|p| view! { <Whole page=p look=look shots=shots acts=acts phone=phone full=false /> })}
                }
                .into_any()
            }
        }
    };
    let over = move || {
        page.get().map(|p| {
            let all: Vec<Shot> = p.covers.iter().chain(&p.moments).cloned().collect();
            let lang = ui.lang.get();
            let (title, about, rows) = (p.row.event.clone(), p.about.clone(), facts(lang, &p));
            let (full, all) = (StoredValue::new(p.clone()), StoredValue::new(all));
            view! {
                <Sheet open=look.about title=title>
                    {about.map(|a| view! { <p class="t-body ach-about" dir="auto">{a}</p> })}
                    {(!rows.is_empty()).then(|| fact_rows(rows))}
                </Sheet>
                <Show when=move || look.full.get()>
                    <Portal><FullWindow page=full.get_value() look=look shots=shots acts=acts /></Portal>
                </Show>
                <Show when=move || look.moment.get()>
                    <Portal><Moment all=all.get_value() look=look shots=shots originals=originals /></Portal>
                </Show>
            }
        })
    };
    view! {
        <div class="pj-page ach-one" class:cb-pane=!phone role="region" aria-label=tr("ach-title")>
            {nav}
            {move || look.copied.get().then(|| view! { <p class="t-label-regular pj-quiet" role="status">{tr("ach-copied")}</p> })}
            {body}
            {over}
        </div>
    }
}

/// The whole page's content: one column on a phone, two on PC, and the large one.
#[component]
fn Whole(
    page: Page,
    look: Look,
    shots: Shots,
    acts: Acts,
    phone: bool,
    full: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let lang = ui.lang.get_untracked();
    let covers = page.covers.len();
    let open = move |n: usize| {
        look.at.set(n);
        look.moment.set(true);
    };
    let line = full_line(
        lang,
        &page.row.event,
        page.row.day.as_deref(),
        page.location.as_deref(),
    );
    let (line, big) = match &page.row.result {
        Some(r) => (line, r.clone()),
        None => (
            full_line(lang, "", page.row.day.as_deref(), page.location.as_deref()),
            page.row.event.clone(),
        ),
    };
    let has_about = page.about.is_some() || !facts(lang, &page).is_empty();
    let draft = page.row.draft;
    let actions = move || {
        let any = has_about || !draft || (!phone && !full);
        any.then(|| view! {
            <div class="ach-actions">
                {has_about.then(|| view! { <Button label=tr("ach-about") kind=ButtonKind::Secondary on_click=Callback::new(move |()| look.about.set(true)) /> })}
                {(!full && !draft).then(|| view! { <Button label=tr("ach-present") kind=ButtonKind::Quiet on_click=acts.present /> })}
                {(!phone && !full).then(|| view! { <Button label=tr("ach-full") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.full.set(true)) /> })}
            </div>
        })
    };
    let poster = page.row.poster.clone();
    let artwork = poster.is_some();
    let top = match poster {
        Some(p) => {
            let named = format!("{big}{}{}", comma(lang), page.row.event);
            let of = Attached {
                file: Some(p.file.clone()),
                name: Some(p.name.clone()),
                mime: Some(p.mime.clone()),
                ..Attached::default()
            };
            Some(view! {
                <button type="button" class="ach-poster" on:click=move |_| acts.file.run(of.clone())>
                    <Shown key=file_key(&p.file) of=shots.large alt=named />
                </button>
            }.into_any())
        }
        None if covers > 0 => Some(view! {
            <Covers covers=page.covers.clone() shots=shots event=page.row.event.clone() phone=phone on_open=Callback::new(open) />
        }.into_any()),
        None => None,
    };
    let asked = page.asked.clone().map(|a| {
        let day = crate::screens::task_words::day(lang, &a.on);
        let words = say(
            lang,
            if a.mine { "ach-asked" } else { "ach-asked-them" },
            [("day", day)],
        );
        let task = a.task.clone();
        view! {
            <div class="ach-asked t-label-regular">
                <IconView icon=Icon::Alert size=18 />
                <span>{words} " " {a.mine.then(|| view! {
                    <button type="button" class="link-button t-label" on:click=move |_| acts.task.run(task.clone())>{tr("ach-asked-open")}</button>
                })}</span>
            </div>
        }
    });
    let words = view! {
        <div class="ach-words">
            {if artwork {
                view! { <h1 class="rcp-heard">{format!("{big}{}{}", comma(lang), page.row.event)}</h1> }.into_any()
            } else {
                view! {
                    {(!line.is_empty()).then(|| view! { <p class="t-label ach-line" dir="auto">{line}</p> })}
                    <h1 class="t-display ach-place" dir="auto">{big}</h1>
                }.into_any()
            }}
            {draft.then(|| view! { <p class="t-label-regular pj-quiet">{tr("ach-draft-who")}</p> })}
            {page.strong.clone().map(|s| view! { <p class="t-body ach-strong" dir="auto">{s}</p> })}
            {actions}
        </div>
    };
    let parts = page
        .parts
        .iter()
        .filter_map(|x| match x {
            Part::Text { title, body } => {
                let title = match title.trim() {
                    "" => t(lang, "ach-story", None),
                    x => x.to_string(),
                };
                let body = body.clone();
                Some(view! { <section class="ach-part"><SectionHeader title=title /><RichRead blocks=body files=None /></section> })
            }
            _ => None,
        })
        .collect_view();
    let all = StoredValue::new(page.moments.clone());
    let total = page.moments.len();
    let few = if phone { FEW } else { FEW_PC };
    let moments = (total > 0).then(|| {
        let tiles = move || {
            let n = if look.all.get() { total } else { few };
            all.get_value()
                .into_iter()
                .take(n)
                .enumerate()
                .map(|(k, s)| {
                    let label = s.caption.clone().unwrap_or_else(|| {
                        t(ui.lang.get_untracked(), if s.is_video() { "ach-a-video" } else { "ach-picture" }, None)
                    });
                    view! {
                        <button type="button" class="ach-tile" aria-label=label on:click=move |_| open(covers + k)>
                            <Shown key=s.key() of=shots.small />
                            {s.is_video().then(video_mark)}
                        </button>
                    }
                })
                .collect_view()
        };
        view! {
            <section class="ach-part">
                {move || if total > few && !look.all.get() {
                    let all = Signal::derive(move || say(ui.lang.get(), "ach-all", [("n", total.to_string())]));
                    view! { <SectionHeader title=tr("ach-moments") action=all on_action=Callback::new(move |()| look.all.set(true)) /> }.into_any()
                } else {
                    view! { <SectionHeader title=tr("ach-moments") /> }.into_any()
                }}
                <div class="ach-tiles">{tiles}</div>
            </section>
        }
    });
    let team = (!page.team.is_empty()).then(|| {
        let rows = page.team.iter().cloned().map(|m| mate(m, acts, full)).collect_view();
        view! { <section class="ach-part"><SectionHeader title=tr("ach-team") /><ListCard>{rows}</ListCard></section> }
    });
    let project = {
        let link = page.repository.clone();
        let name = page.row.project.clone().or_else(|| {
            link.as_deref().map(|l| {
                l.trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .to_string()
            })
        });
        name.map(|name| {
            let row = match link {
                Some(l) => {
                    let hub = if l.contains("github.com") { "GitHub".to_string() } else { t(lang, "ach-link", None) };
                    let of = Attached { link: Some(l), name: Some(name.clone()), ..Attached::default() };
                    view! { <ListRow title=name caption=hub end=RowEnd::Chevron on_click=Callback::new(move |()| acts.file.run(of.clone())) /> }.into_any()
                }
                None => view! { <div class="row"><span class="row-text"><span class="row-title t-body" dir="auto">{name}</span></span></div> }.into_any(),
            };
            view! { <section class="ach-part"><SectionHeader title=tr("ach-project") /><ListCard>{row}</ListCard></section> }
        })
    };
    let files = (!page.files.is_empty()).then(|| {
        let failed = move || look.failed.get().map(|m| view! {
            <p class="form-message form-message-error t-label-regular" role="alert"><IconView icon=Icon::Alert size=18 /><span>{m}</span></p>
        });
        view! {
            <section class="ach-part"><SectionHeader title=tr("ach-files") />{failed}<FileRows files=page.files.clone() on_open=acts.file handed=true /></section>
        }
    });
    if phone {
        return view! { {top} {asked} {words} {parts} {moments} {team} {project} {files} }
            .into_any();
    }
    if full {
        return view! {
            <div class="ach-full-top"><div class="ach-full-cover">{top}</div>{words}</div>
            <div class="ach-two">
                <div class="ach-left">{parts}{moments}{files}</div>
                <div class="ach-right">{team}{project}</div>
            </div>
        }
        .into_any();
    }
    view! {
        {top}
        {asked}
        <div class="ach-two">
            <div class="ach-left">{words}{parts}{moments}{files}</div>
            <div class="ach-right">{team}{project}</div>
        </div>
    }
    .into_any()
}

/// Somebody of the team. In the large page their part is under the name (266:88076).
pub fn mate(m: Mate, acts: Acts, under: bool) -> impl IntoView {
    move || {
        let part = m.part.clone().unwrap_or_default();
        let open = acts.person.get().zip(m.id.clone()).map(|(open, id)| {
            let who = (id, m.name.clone());
            Callback::new(move |()| open.run(who.clone()))
        });
        let name = m.name.clone();
        match open {
            Some(go) if under && !part.is_empty() => view! { <ListRow title=name caption=part end=RowEnd::Chevron on_click=go /> }.into_any(),
            Some(go) if under => view! { <ListRow title=name end=RowEnd::Chevron on_click=go /> }.into_any(),
            Some(go) => view! { <ListRow title=name end=RowEnd::Value(Signal::stored(part)) on_click=go /> }.into_any(),
            None => view! {
                <div class="row">
                    <span class="row-text"><span class="row-title t-body" dir="auto">{name}</span></span>
                    <span class="row-value t-body" dir="auto">{part}</span>
                </div>
            }.into_any(),
        }
    }
}

/// Up to three, side by side: a finger goes from one to the next, and a PC has arrows.
#[component]
fn Covers(
    covers: Vec<Shot>,
    shots: Shots,
    event: String,
    phone: bool,
    on_open: Callback<usize>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let of = covers.len();
    let at = RwSignal::new(0usize);
    let rail = NodeRef::<leptos::html::Div>::new();
    let on_scroll = move |_| {
        if let Some(r) = rail.get_untracked() {
            let wide = f64::from(r.client_width()).max(1.0);
            let n = (f64::from(r.scroll_left()).abs() / wide).round() as usize;
            if at.get_untracked() != n {
                at.set(n.min(of - 1));
            }
        }
    };
    let go = move |by: i32| {
        if let Some(r) = rail.get_untracked() {
            let along = if ui.lang.get_untracked() == Lang::Ar {
                -1
            } else {
                1
            };
            let to = (at.get_untracked() as i32 + by).clamp(0, of as i32 - 1);
            r.set_scroll_left(to * along * r.client_width());
        }
    };
    let all = covers
        .into_iter()
        .enumerate()
        .map(|(k, s)| {
            let alt = s.caption.clone().unwrap_or_else(|| event.clone());
            view! {
                <button type="button" class="ach-big" on:click=move |_| on_open.run(k)>
                    <Shown key=s.key() of=shots.large alt=alt />
                    {s.is_video().then(video_mark)}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="ach-covers">
            <div class="ach-rail" node_ref=rail on:scroll=on_scroll>{all}</div>
            {(of > 1).then(|| view! {
                <span class="ach-count t-caption">{move || say(ui.lang.get(), "ach-n-of", [("n", (at.get() + 1).to_string()), ("of", of.to_string())])}</span>
            })}
            {(of > 1 && !phone).then(|| view! {
                <span class="ach-arrows">
                    <IconButton icon=Icon::ChevronStart label=tr("ach-previous") disabled=Signal::derive(move || at.get() == 0) on_click=Callback::new(move |()| go(-1)) />
                    <IconButton icon=Icon::Chevron label=tr("ach-next") disabled=Signal::derive(move || at.get() + 1 == of) on_click=Callback::new(move |()| go(1)) />
                </span>
            })}
        </div>
    }
}

/// One picture or video over everything (266:87951), with its caption and who took it.
#[component]
pub fn Moment(all: Vec<Shot>, look: Look, shots: Shots, originals: Originals) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<leptos::html::Div>::new();
    let of = all.len();
    let all = StoredValue::new(all);
    let step = move |by: i32| {
        look.at
            .update(|n| *n = (*n as i32 + by).clamp(0, of.saturating_sub(1) as i32) as usize)
    };
    let along = move || {
        if ui.lang.get_untracked() == Lang::Ar {
            -1
        } else {
            1
        }
    };
    let close = whole_screen(root, look.moment, move |key| match key {
        "ArrowRight" => step(along()),
        "ArrowLeft" => step(-along()),
        _ => {}
    });
    let swipe = Swipe::new();
    let one = move || {
        let n = look.at.get();
        let s = all.with_value(|a| a.get(n).cloned())?;
        let lang = ui.lang.get();
        let by = s.by.clone().map(|by| {
            let key = if s.is_video() {
                "ach-video-by"
            } else {
                "ach-photo-by"
            };
            say(lang, key, [("name", by)])
        });
        let (key, caption) = (s.key(), s.caption.clone());
        let named = caption.clone().unwrap_or_default();
        Some(view! {
            <div class="mom-stage">
                <Shown key=key.clone() of=shots.large alt=named.clone() />
                {s.is_video().then(|| view! { <VideoPlayer id=key name=named seconds=s.seconds originals=originals /> })}
            </div>
            <div class="mom-words" aria-live="polite">
                {caption.map(|c| view! { <p class="t-body" dir="auto">{c}</p> })}
                {by.map(|b| view! { <p class="t-caption pj-quiet" dir="auto">{b}</p> })}
            </div>
        })
    };
    let count = move || {
        let n = (look.at.get() + 1).to_string();
        say(
            ui.lang.get(),
            "ach-n-of",
            [("n", n), ("of", of.to_string())],
        )
    };
    view! {
        <div class="mom" node_ref=root tabindex="-1" role="dialog" aria-modal="true" aria-label=count
            on:pointerdown=move |ev| swipe.down(&ev)
            on:pointerup=move |ev| {
                // Dragging the video's position isn't a swipe.
                use wasm_bindgen::JsCast;
                let on_bar = ev.target().and_then(|e| e.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|e| e.closest(".vd-bar").ok().flatten().is_some());
                if let Some(by) = swipe.up(&ev).filter(|_| !on_bar) { step(by * along()) }
            }>
            <nav class="mom-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=close />
                <span class="t-label">{count}</span>
                <span class="mom-steps">
                    <IconButton icon=Icon::ChevronStart label=tr("ach-previous") disabled=Signal::derive(move || look.at.get() == 0) on_click=Callback::new(move |()| step(-1)) />
                    <IconButton icon=Icon::Chevron label=tr("ach-next") disabled=Signal::derive(move || look.at.get() + 1 >= of) on_click=Callback::new(move |()| step(1)) />
                </span>
            </nav>
            {one}
        </div>
    }
}

/// PC: the page on the whole window (266:88076).
#[component]
fn FullWindow(page: Page, look: Look, shots: Shots, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<leptos::html::Div>::new();
    let draft = page.row.draft;
    let name = page.row.event.clone();
    let close = whole_screen(root, look.full, |_| {});
    view! {
        <div class="ach-full" node_ref=root tabindex="-1" role="dialog" aria-modal="true" aria-label=name>
            <nav class="ach-full-nav">
                <span class="t-label pj-quiet">{tr("ach-title")}</span>
                {(!draft).then(|| view! { <Button label=tr("ach-present") kind=ButtonKind::Quiet on_click=acts.present /> })}
                <Button label=tr("ach-full-exit") kind=ButtonKind::Secondary on_click=close />
            </nav>
            <Whole page=page look=look shots=shots acts=acts phone=false full=true />
        </div>
    }
}

/// What the head says to who shares it: "1st place, Roboko 2026".
pub fn said(lang: Lang, event: &str, result: Option<&str>) -> String {
    match result {
        Some(r) => format!("{r}{}{event}", comma(lang)),
        None => event.to_string(),
    }
}
