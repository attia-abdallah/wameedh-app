//! P5.04 Picture (phone 163:3703, PC 163:3785): one picture or video from an album, with its
//! credit. Whoever runs Media also rates it, hides it, says who can see it and comments; a
//! member (163:3757) sees the picture, the credit and Download.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::media::{Comment, Picture, Step};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListRow, RowEnd, Select, SelectOption,
    SkeletonCard, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::deleting::Deleting;
use crate::screens::media::{Thumbs, length};
use crate::screens::review::{Mark, RATINGS, apply, local, taken};
use crate::screens::tagging::{NoPostsNotes, OnPicture, TagSheet, Tagging, some_names};
use crate::screens::video::{Originals, VideoPlayer, save_original};
use crate::screens::who_sees::{PEOPLE, SeenBy, SeenBySheet, seen_names, who_sees};
use crate::shared::load::Load;

pub type PictureState = Load<Box<Picture>>;

/// What the last change says above the buttons.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// Who sees it now (163:4403).
    Seen(String),
    NotSaved(String),
}

/// The picture that is open, and its neighbours in the album.
#[derive(Clone, Copy)]
pub struct Pictures {
    pub open: RwSignal<Option<String>>,
    pub around: RwSignal<Vec<String>>,
    pub state: RwSignal<PictureState>,
    pub said: RwSignal<Option<Said>>,
    /// What is typed under Add a comment; it comes back if it couldn't be saved.
    pub typed: RwSignal<String>,
    pub seen: SeenBy,
}

impl Pictures {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(None),
            around: RwSignal::new(Vec::new()),
            state: RwSignal::new(PictureState::Loading),
            said: RwSignal::new(None),
            typed: RwSignal::new(String::new()),
            seen: SeenBy::new(),
        }
    }

    /// Writes a change on the picture shown.
    pub fn write(self, m: &Mark) {
        self.state.update(|s| {
            if let PictureState::Ready(p) = s {
                write(p, m);
            }
        });
    }
}

/// One change on a picture, a new comment included.
pub fn write(p: &mut Picture, m: &Mark) {
    apply(std::slice::from_mut(&mut p.item), m);
    if m.items.contains(&p.item.id)
        && let Some(body) = m.change.get("say").and_then(Value::as_str)
    {
        p.comments.push(Comment {
            by: None,
            at: String::from(js_sys::Date::new_0().to_iso_string()),
            body: body.to_string(),
        });
    }
}

/// "Embedded Systems, session 2".
fn place(lang: Lang, p: &Picture) -> String {
    match p.n {
        Some(n) => {
            let mut a = FluentArgs::new();
            a.set("name", p.album_name.clone());
            a.set("n", n);
            t(lang, "mu-place", Some(&a))
        }
        None => p.album_name.clone(),
    }
}

fn day_of(lang: Lang, p: &Picture) -> Option<String> {
    p.day
        .as_deref()
        .and_then(Day::parse)
        .or_else(|| local(&p.item.at).map(|(d, _)| d))
        .map(|d| d.short_with_weekday(lang))
}

/// "By Rania Saidi. Embedded Systems, session 2, Sun 6 Dec. 0:42"; no name when it isn't
/// known (171:21499).
fn credit(lang: Lang, p: &Picture) -> String {
    let by = p.item.by.as_ref().map(|name| {
        let mut a = FluentArgs::new();
        a.set("name", name.clone());
        t(lang, "pi-by", Some(&a))
    });
    let at = [Some(place(lang, p)), day_of(lang, p)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(&t(lang, "rv-comma", None));
    [by, Some(at), p.item.seconds.map(length)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .sentences()
}

#[component]
pub fn PictureScreen(
    pictures: Pictures,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// Changes wait on the device.
    #[prop(into)]
    waiting: Signal<bool>,
    thumbs: Thumbs,
    large: Thumbs,
    originals: Originals,
    tagging: Tagging,
    /// One change (`rating`, `hidden`, `shared_with` or `say`) for the picture open.
    on_change: Callback<Value>,
    on_go: Callback<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Debug pages: the video as it plays, or doesn't.
    #[prop(optional_no_strip)]
    video: Option<&'static str>,
    /// Debug pages: Tag people open, and what it says.
    #[prop(optional_no_strip)]
    tag_start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let state = pictures.state;
    let pic = Memo::new(move |_| {
        state.with(|s| match s {
            PictureState::Ready(p) => Some((**p).clone()),
            _ => None,
        })
    });
    let with = move |f: fn(&Picture) -> bool| pic.with(|p| p.as_ref().is_some_and(f));
    let runs = Memo::new(move |_| with(|p| p.runs));
    let edits = Memo::new(move |_| with(|p| p.edits));
    let hidden = Memo::new(move |_| with(|p| p.item.hidden));
    let people = Signal::derive(move || {
        pic.with(|p| {
            p.as_ref()
                .map(|p| p.item.people.clone())
                .unwrap_or_default()
        })
    });
    let tag_open = RwSignal::new(tag_start.is_some());
    let tag_now = Callback::new(move |_| tag_open.set(true));
    let tag_sheet = move || {
        view! {
            <TagSheet open=tag_open item=pictures.open people=people runs=runs edits=edits tagging=tagging start=tag_start />
        }
    };
    let shared = RwSignal::new(String::new());
    let rating = RwSignal::new(String::new());
    Effect::new(move |_| {
        let p = pic.get();
        let of = |f: fn(&Picture) -> String| p.as_ref().map(f).unwrap_or_default();
        shared.set(of(|p| p.item.shared_with.clone()));
        rating.set(of(|p| p.item.rating.clone().unwrap_or_default()));
    });
    let change = move |v: Value| on_change.run(v);
    // The rating menu writes its signal; only what differs from the picture is a change.
    let pick_who = Callback::new(move |v: String| {
        let Some(p) = pic.get_untracked().filter(|p| p.edits) else {
            return;
        };
        if v == PEOPLE {
            pictures.seen.show(p.item.seen_by.clone());
        } else if v != p.item.shared_with {
            change(json!({ "shared_with": v }));
        }
    });
    let seen_names = Signal::derive(move || {
        pic.with(|p| {
            p.as_ref()
                .and_then(|p| seen_names(ui.lang.get(), &p.item.shared_with, &p.item.seen_by))
        })
    });
    let seen_sheet = move || {
        view! {
            <SeenBySheet seen=pictures.seen title=tr("rv-who") on_save=Callback::new(move |people: Vec<Step>| {
                change(json!({ "shared_with": PEOPLE, "seen_by": people }));
            }) />
        }
    };
    Effect::new(move |_| {
        let v = rating.get();
        if let Some(p) = pic.get_untracked()
            && p.edits
            && !v.is_empty()
            && Some(&v) != p.item.rating.as_ref()
        {
            change(json!({ "rating": v }));
        }
    });

    let step = move |by: i32| {
        let to = pictures.around.with_untracked(|v| {
            let c = pictures.open.get_untracked()?;
            let at = v.iter().position(|i| *i == c)? as i32 + by;
            usize::try_from(at).ok().and_then(|n| v.get(n)).cloned()
        });
        if let Some(to) = to {
            on_go.run(to);
        }
    };
    if !phone {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            let within = ev
                .target()
                .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
                .and_then(|e| {
                    e.closest("input, textarea, dialog, .menu, [aria-expanded='true']")
                        .ok()
                        .flatten()
                })
                .is_some();
            if ev.default_prevented() || within || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                return;
            }
            let ltr = ui.lang.get_untracked() != Lang::Ar;
            match ev.key().as_str() {
                "ArrowRight" => step(if ltr { 1 } else { -1 }),
                "ArrowLeft" => step(if ltr { -1 } else { 1 }),
                "Escape" if document().fullscreen_element().is_none() => on_back.run(()),
                _ => {}
            }
        });
        on_cleanup(move || keys.remove());
    }

    // The picture's own things are drawn once per picture, so a rating doesn't stop a video.
    let shown = Memo::new(move |_| {
        pic.with(|p| {
            p.as_ref().map(|p| {
                let i = &p.item;
                (i.id.clone(), i.kind == "video", i.name.clone(), i.seconds)
            })
        })
    });
    Effect::new(move |_| {
        if let Some((id, ..)) = shown.get() {
            thumbs.want.run(id.clone());
            large.want.run(id);
        }
    });
    let from = StoredValue::new(None::<(i32, i32)>);
    let stage = move || {
        shown.get().map(|(id, is_video, name, seconds)| {
            let (key, alt) = (id.clone(), name.clone());
            let src = move || {
                large.urls.with(|u| u.get(&key).cloned())
                    .or_else(|| thumbs.urls.with(|u| u.get(&key).cloned()))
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
                    {move || src().map(|s| view! { <img src=s draggable="false" alt=alt.clone() /> })}
                    {is_video.then(|| view! {
                        <VideoPlayer id=id.clone() name=name.clone() seconds=seconds originals=originals start=video />
                    })}
                </div>
            }
        })
    };

    let getting = RwSignal::new(false);
    let download = Callback::new(move |_| {
        let Some(id) = pictures.open.get_untracked() else {
            return;
        };
        if getting.get_untracked() {
            return;
        }
        getting.set(true);
        pictures.said.set(None);
        originals.url.run((
            id,
            Callback::new(move |got: Result<String, ErrorCode>| {
                let _ = getting.try_set(false);
                match got {
                    Ok(url) => save_original(&url),
                    Err(code) => pictures
                        .said
                        .set(Some(Said::NotSaved(format!("!{}", code.as_str())))),
                }
            }),
        ));
    });
    // It leaves for the wall, which says so, with Undo (P5.17).
    let deleting = use_context::<Deleting>();
    let delete = move || {
        deleting.filter(|_| edits.get()).map(|d| {
            let go = Callback::new(move |_| {
                if let Some(id) = pictures.open.get_untracked() {
                    on_back.run(());
                    d.go.run(vec![id]);
                }
            });
            view! { <Button label=tr("pq-delete") kind=ButtonKind::Quiet on_click=go /> }
        })
    };
    let hide = Callback::new(move |_| change(json!({ "hidden": !hidden.get_untracked() })));
    let hide_label = Signal::derive(move || {
        t(
            ui.lang.get(),
            if hidden.get() {
                "pi-show"
            } else {
                "rv-hide-button"
            },
            None,
        )
    });
    let note = move || {
        let lang = ui.lang.get();
        let line = |icon: Icon, class: &'static str, text: String| {
            view! {
                <p class=format!("form-message t-label-regular rv-note {class}") role="status">
                    <IconView icon=icon size=18 /><span>{text}</span>
                </p>
            }
        };
        if pic.with(Option::is_none) {
            return None;
        }
        if offline.get() || waiting.get() {
            return Some(line(Icon::Offline, "", t(lang, "pi-offline", None)));
        }
        match pictures.said.get() {
            Some(Said::NotSaved(code)) => {
                let mut a = FluentArgs::new();
                let (key, code) = match code.strip_prefix('!') {
                    Some(c) => ("pi-not-downloaded", c.to_string()),
                    None => ("pi-not-saved", code),
                };
                a.set("code", code);
                Some(line(
                    Icon::Alert,
                    "form-message-error",
                    t(lang, key, Some(&a)),
                ))
            }
            Some(Said::Seen(who)) => {
                let key = match who.as_str() {
                    "admin" => "pi-seen-admin",
                    "media" => "pi-seen-media",
                    "board" => "pi-seen-board",
                    PEOPLE => "pi-seen-people",
                    _ => "pi-seen-album",
                };
                Some(line(
                    Icon::Check,
                    "form-message-success",
                    t(lang, key, None),
                ))
            }
            None => hidden
                .get()
                .then(|| line(Icon::Alert, "", t(lang, "pi-hidden", None))),
        }
    };
    let who = Signal::derive(move || {
        who_sees(
            ui.lang.get(),
            !pic.with(|p| p.as_ref().is_some_and(|p| p.album_kind != "workshop")),
        )
    });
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
    let say = move || {
        let text: String = pictures
            .typed
            .get_untracked()
            .trim()
            .chars()
            .take(500)
            .collect();
        if !text.is_empty() {
            pictures.typed.set(String::new());
            change(json!({ "say": text }));
        }
    };
    let comments = move || {
        view! {
            <Show when=move || runs.get() && (edits.get() || with(|p| !p.comments.is_empty()))>
                <section class="pi-comments">
                    <h2 class="t-label">{tr("pi-comments")}</h2>
                    {move || pic.get().map(|p| p.comments).unwrap_or_default().into_iter().map(|c| {
                        let lang = ui.lang.get();
                        let day = local(&c.at).map(|(d, _)| d.short_with_weekday(lang));
                        let head = [c.by, day].into_iter().flatten().collect::<Vec<_>>().join(&t(lang, "rv-comma", None));
                        view! { <div class="pi-comment"><span class="t-caption">{head}</span><p class="t-body"><bdi>{c.body}</bdi></p></div> }
                    }).collect_view()}
                    <Show when=move || edits.get()>
                        <div on:keydown=move |ev| if ev.key() == "Enter" && !ev.is_composing() { ev.prevent_default(); say() }>
                            <TextField label=tr("pi-add") value=pictures.typed />
                        </div>
                    </Show>
                </section>
            </Show>
        }
    };
    let loading = move || {
        view! {
            <div class="rv-loading" role="status" aria-label=tr("md-loading")>
                <SkeletonCard />{phone.then(|| view! { <SkeletonRow /> })}
            </div>
        }
    };
    let error = move |code: String| {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("code", code.clone());
        let gone = code == "W-404";
        let (title, body, label, go) = if gone {
            ("pi-gone", "pi-gone-why", "rv-back", on_back)
        } else {
            ("pi-error", "server-error", "me-retry", on_retry)
        };
        view! {
            <StateBlock icon=Icon::Alert title=t(lang, title, None) body=t(lang, body, Some(&a))
                action=Box::new(move || view! { <Button label=tr(label) kind=ButtonKind::Secondary on_click=go /> }.into_any()) />
        }
    };
    // Loading, an error or the picture: not drawn again for a change on it.
    let body = Memo::new(move |_| {
        state.with(|s| match s {
            PictureState::Loading => Err(None),
            PictureState::Error(c) => Err(Some(c.clone())),
            PictureState::Ready(_) => Ok(()),
        })
    });

    if phone {
        let (rate_open, who_open) = (RwSignal::new(false), RwSignal::new(false));
        let rate_label = Signal::derive(move || {
            let lang = ui.lang.get();
            match pic.with(|p| p.as_ref().and_then(|p| p.item.rating.clone())) {
                Some(r) => {
                    let mut a = FluentArgs::new();
                    a.set("rating", r);
                    t(lang, "pi-rated", Some(&a))
                }
                None => t(lang, "pi-rate", None),
            }
        });
        let ratings = Signal::derive(move || {
            let lang = ui.lang.get();
            RATINGS
                .iter()
                .map(|(r, k)| {
                    let label = format!("{r}{}{}", t(lang, "rv-comma", None), t(lang, k, None));
                    (r.to_string(), label)
                })
                .collect::<Vec<_>>()
        });
        return view! {
            <div class="rv rv-phone pi-phone">
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                    <span class="rv-spacer"></span>
                    {delete}
                </nav>
                {move || match body.get() {
                    Err(None) => loading().into_any(),
                    Err(Some(code)) => error(code).into_any(),
                    Ok(()) => view! {
                        {stage}
                        <div class="pi-details">
                            <p class="t-label-regular rv-line">{move || pic.get().map(|p| credit(ui.lang.get(), &p))}</p>
                            {note}
                            <div class="pi-tools">
                                <Show when=move || edits.get()>
                                    <Button label=rate_label kind=ButtonKind::Secondary on_click=Callback::new(move |_| rate_open.set(true)) />
                                    <Button label=hide_label kind=ButtonKind::Quiet on_click=hide />
                                </Show>
                                {move || view! { <Button label=tr("pi-download") on_click=download
                                    kind=if edits.get() { ButtonKind::Quiet } else { ButtonKind::Secondary } /> }}
                                <Show when=move || !runs.get()>
                                    <Button label=tr("tg-title") kind=ButtonKind::Quiet on_click=tag_now />
                                </Show>
                            </div>
                            <Show when=move || runs.get()>
                                <ChoiceMenu title=tr("pi-rating") options=ratings value=rating open=rate_open phone=true />
                                <div class="rv-rows">
                                    <Show when=move || edits.get()>
                                        <ListRow title=tr("rv-who") caption=who_now end=RowEnd::Chevron
                                            on_click=Callback::new(move |_| who_open.set(true)) />
                                        <ChoiceMenu title=tr("rv-who") options=who value=shared open=who_open phone=true on_pick=pick_who />
                                        {seen_sheet}
                                    </Show>
                                    {move || if people.with(Vec::is_empty) {
                                        view! { <ListRow title=tr("tg-title") end=RowEnd::Chevron on_click=tag_now /> }.into_any()
                                    } else {
                                        view! {
                                            <ListRow title=tr("tg-on") end=RowEnd::Chevron on_click=tag_now
                                                caption=Signal::derive(move || people.with(|p| some_names(ui.lang.get(), p, 3))) />
                                        }.into_any()
                                    }}
                                </div>
                                <NoPostsNotes people=people item=pictures.open tagging=tagging />
                            </Show>
                            {tag_sheet}
                            {comments()}
                        </div>
                    }.into_any(),
                }}
            </div>
        }
        .into_any();
    }
    let options = Signal::derive(move || {
        who.get()
            .into_iter()
            .map(|(value, label)| SelectOption { value, label })
            .collect::<Vec<_>>()
    });
    let subtitle = move || {
        let p = pic.get()?;
        let lang = ui.lang.get();
        let at = pictures.around.with(|v| {
            v.iter().position(|i| *i == p.item.id).map(|n| {
                let mut a = FluentArgs::new();
                a.set("n", n as u32 + 1);
                a.set("total", v.len() as u32);
                t(lang, "rv-at", Some(&a))
            })
        });
        Some(
            [Some(place(lang, &p)), at]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .sentences(),
        )
    };
    let hint = move |k: &'static str, what: &'static str| {
        view! { <kbd>{tr(k)}</kbd><span class="t-caption">{tr(what)}</span> }
    };
    view! {
        <div class="rv rv-pc">
            {move || match body.get() {
                Err(Some(code)) => view! { <div class="rv-main">{error(code)}</div> }.into_any(),
                Err(None) => view! {
                    <div class="rv-main">{loading()}</div>
                    <aside class="rv-beside">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</aside>
                }.into_any(),
                Ok(()) => view! {
                    <div class="rv-main pi-main">
                        <div class="rv-top">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            <div class="rv-head">
                                <h1 class="t-title pi-name"><bdi>{move || pic.get().map(|p| p.item.name)}</bdi></h1>
                                <p class="t-label-regular">{subtitle}</p>
                            </div>
                            <span class="rv-spacer"></span>
                            <Button label=tr("pi-download") kind=ButtonKind::Quiet on_click=download />
                            <Show when=move || edits.get()><Button label=hide_label kind=ButtonKind::Quiet on_click=hide /></Show>
                            {delete}
                        </div>
                        {stage}
                        <div class="rv-hints">
                            <Show when=move || pictures.around.with(|v| v.len() > 1)>
                                <span class="rv-hint">{hint("rv-k-arrows", "rv-h-arrows")}</span>
                            </Show>
                            <button type="button" class="rv-hint" on:click=move |_| on_back.run(())>{hint("rv-k-esc", "pi-h-back")}</button>
                        </div>
                    </div>
                    <aside class="rv-beside">
                        <p class="t-label-regular rv-by">{move || pic.get().map(|p| {
                            let lang = ui.lang.get();
                            let at = taken(lang, &p.item.at).unwrap_or_default();
                            match p.item.by {
                                Some(by) => {
                                    let mut a = FluentArgs::new();
                                    a.set("name", by);
                                    a.set("at", at);
                                    t(lang, "rv-by", Some(&a))
                                }
                                None => at,
                            }
                        })}</p>
                        {note}
                        <Show when=move || edits.get()>
                            <div class="pi-keys">
                                {RATINGS.map(|(r, what)| {
                                    let on = move || rating.with(|v| v == r);
                                    view! {
                                        <button type="button" class="rv-key" class:rv-key-on=on
                                            aria-pressed=move || if on() { "true" } else { "false" }
                                            aria-label=move || format!("{r}, {}", t(ui.lang.get(), what, None))
                                            on:click=move |_| rating.set(r.to_string())><span class="rv-letter">{r}</span></button>
                                    }
                                })}
                            </div>
                            <Select label=tr("rv-who") options=options value=shared on_pick=pick_who shown=seen_names />
                            {seen_sheet}
                        </Show>
                        <OnPicture people=people item=pictures.open tagging=tagging on_tag=tag_now />
                        {tag_sheet}
                        {comments()}
                    </aside>
                }.into_any(),
            }}
        </div>
    }
    .into_any()
}

/// Debug pages: the address a check put in `window.wameedhFilm`; none is no connection.
#[cfg(debug_assertions)]
fn debug_film((_, done): (String, Callback<Result<String, ErrorCode>>)) {
    let url = js_sys::Reflect::get(&window(), &"wameedhFilm".into())
        .ok()
        .and_then(|u| u.as_string());
    done.run(url.ok_or(ErrorCode::D503));
}

/// Debug pages: `#picture-{full,member,unknown,loading,gone,saved,unsaved,offline,hidden,
/// video,playing,lost,bad,person}`, and `#picture-tag{type,short,found,added,nobody,guest,waits,people}`.
#[cfg(debug_assertions)]
#[component]
pub fn PicturePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let pc = use_pc();
    crate::screens::deleting::debug_deleting(None);
    let p = Pictures::new();
    let video = match state.as_str() {
        "video" => Some("rest"),
        "playing" => Some("playing"),
        "lost" => Some("lost"),
        "bad" => Some("bad"),
        _ => None,
    };
    // `#picture-tag-{type,short,found,added,nobody,guest,waits,people}`: Tag people open.
    let tag = state.strip_prefix("tag");
    let tagging = crate::screens::tagging::debug_tagging(tag.unwrap_or_default());
    let tag_start = tag.map(|t| match t {
        "added" => "added",
        "waits" => "waits",
        _ => "open",
    });
    let runs = state != "member" && tag.is_none_or(|t| t == "people");
    let made: Picture = serde_json::from_value(json!({
        "id": "11.r17", "kind": if video.is_some() { "video" } else { "picture" },
        "seconds": video.map(|_| 42),
        "name": if video.is_some() { "VID_4390.mov" } else { "IMG_4381.jpg" },
        "by": (state != "unknown").then_some("Rania Saidi"), "at": "2026-12-06T15:42:00",
        "album": "e", "album_kind": "workshop", "album_name": "Embedded Systems", "n": 2,
        "day": "2026-12-06", "runs": runs, "edits": runs, "rating": "A", "hidden": state == "hidden",
        "shared_with": match state.as_str() { "saved" => "admin", "savedpeople" => PEOPLE, _ => "album" },
        "seen_by": if state == "savedpeople" { json!([{ "id": "n", "name": "Nour Haddad" }, { "id": "r", "name": "Rania Saidi" }]) } else { json!([]) },
        "people": if runs { crate::screens::tagging::debug_people() } else { Vec::new() },
        "comments": [
            { "by": "Rania Saidi", "at": "2026-12-06T18:00:00", "body": "Good one for the workshop page" },
            { "by": "Nour Hamidi", "at": "2026-12-07T09:00:00", "body": "Crop the left side first" }
        ]
    }))
    .expect("the sample picture");
    p.open.set(Some("11.r17".into()));
    p.around.set(
        (0..61)
            .map(|n| {
                if n == 17 {
                    "11.r17".into()
                } else {
                    format!("2.r{n}")
                }
            })
            .collect(),
    );
    p.state.set(match state.as_str() {
        "loading" => PictureState::Loading,
        "gone" => PictureState::Error("W-404".into()),
        _ => PictureState::Ready(Box::new(made)),
    });
    p.said.set(match state.as_str() {
        "saved" => Some(Said::Seen("admin".into())),
        "savedpeople" => Some(Said::Seen(PEOPLE.into())),
        "unsaved" => Some(Said::NotSaved("D-500".into())),
        _ => None,
    });
    let thumbs = crate::screens::media::debug_thumbs();
    // `#picture-person`: the first of them, opened from the note.
    let person = RwSignal::new(
        (state == "person").then(|| crate::screens::tagging::debug_people().remove(0)),
    );
    let offline = state == "offline";
    let screen = move |phone: bool| {
        view! {
            <PictureScreen pictures=p phone=phone offline=offline waiting=false thumbs=thumbs large=thumbs
                originals=Originals { url: Callback::new(debug_film) } tagging=tagging tag_start=tag_start
                on_change=Callback::new(move |change| p.write(&Mark { items: vec!["11.r17".into()], change }))
                on_go=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ())
                video=video />
            <crate::screens::tagged_person::TaggedSheet person=person item=p.open tagging=tagging />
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
