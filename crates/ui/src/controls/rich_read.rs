//! Formatted text as its readers see it (Figma P3.07 1238:65035): the blocks the editor
//! (`rich_text`) keeps, drawn one by one. A kind this app doesn't know is left out, and a
//! link that isn't a web address or an email is only its words. Code has Copy.

use leptos::prelude::*;
use wameedh_supa::text::{Block, Piece, Site, is_safe_link};

use super::{Button, ButtonKind, StateBlock, TextFiles};
use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::when_seen;
use crate::screens::video::VideoPlayer;
use crate::shared::direction::dir_of;

#[component]
fn Words(pieces: Vec<Piece>) -> impl IntoView {
    pieces
        .into_iter()
        .map(|p| {
            let text =
                p.t.split('\n')
                    .enumerate()
                    .map(|(n, l)| view! { {(n > 0).then(|| view! { <br /> })}{l.to_string()} })
                    .collect_view();
            let words = view! {
                <span class:rt-b=p.b class:rt-i=p.i class:rt-u=p.u>{text}</span>
            };
            match p.href.filter(|h| is_safe_link(h)) {
                Some(h) => view! {
                    <a href=h target="_blank" rel="noopener noreferrer">{words}</a>
                }
                .into_any(),
                None => words.into_any(),
            }
        })
        .collect_view()
}

#[component]
pub fn RichRead(
    blocks: Vec<Block>,
    /// What shows its pictures and plays its videos.
    #[prop(optional_no_strip)]
    files: Option<TextFiles>,
) -> impl IntoView {
    let list = |items: Vec<Vec<Piece>>| {
        items
            .into_iter()
            .map(|i| view! { <li><Words pieces=i /></li> })
            .collect_view()
    };
    let blocks = blocks
        .into_iter()
        .map(|b| match b {
            Block::P { c } if c.is_empty() => view! { <p><br /></p> }.into_any(),
            Block::P { c } => view! { <p><Words pieces=c /></p> }.into_any(),
            Block::Ul { items } => view! { <ul>{list(items)}</ul> }.into_any(),
            Block::Ol { items } => view! { <ol>{list(items)}</ol> }.into_any(),
            Block::Code { t } => view! { <Code t=t /> }.into_any(),
            Block::Table { rows } => {
                let mut rows = rows.into_iter();
                let head = rows.next().map(|r| {
                    r.into_iter()
                        .map(|c| view! { <th scope="col"><Words pieces=c /></th> })
                        .collect_view()
                });
                let rest = rows
                    .map(|r| {
                        let cells = r
                            .into_iter()
                            .map(|c| view! { <td><Words pieces=c /></td> })
                            .collect_view();
                        view! { <tr>{cells}</tr> }
                    })
                    .collect_view();
                view! {
                    <table class="rt-table t-label-regular">
                        <thead><tr>{head}</tr></thead>
                        <tbody>{rest}</tbody>
                    </table>
                }
                .into_any()
            }
            Block::Picture { file, name, gif } => match files {
                Some(f) => view! { <Picture file=file name=name gif=gif files=f /> }.into_any(),
                None => ().into_any(),
            },
            Block::Video { file, name } => match files {
                Some(f) => {
                    let name = name.unwrap_or_default();
                    view! {
                        <figure class="rt-figure">
                            <div class="rt-video">
                                <VideoPlayer id=file name=name.clone() seconds=None originals=f.originals />
                            </div>
                            {(!name.is_empty()).then(|| view! { <figcaption class="t-caption">{name}</figcaption> })}
                        </figure>
                    }
                    .into_any()
                }
                None => ().into_any(),
            },
            Block::Clip { at, id, name } => view! { <Clip at=at id=id name=name.unwrap_or_default() /> }.into_any(),
            Block::Unknown => ().into_any(),
        })
        .collect_view();
    view! { <div class="rt-text rt-read t-body">{blocks}</div> }
}

/// A video on YouTube or Drive (P6.17 239:78016): its picture, which the player replaces once
/// pressed (239:78094). A picture that doesn't come means the site doesn't answer, or the
/// video isn't there for everyone (239:78134).
#[component]
pub fn Clip(
    at: Site,
    id: String,
    name: String,
    /// A drawn state, on the debug pages.
    #[prop(optional)]
    lost: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lost = RwSignal::new(lost);
    let playing = RwSignal::new(false);
    let id = StoredValue::new(id);
    let name = StoredValue::new(name);
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let said = move || name.get_value();
    let shown = move || {
        if playing.get() {
            return view! {
                <iframe class="clip-shown" src=at.player(&id.get_value()) title=said()
                    allow="autoplay; encrypted-media; picture-in-picture; fullscreen" allowfullscreen=true
                    referrerpolicy="strict-origin-when-cross-origin"></iframe>
            }
            .into_any();
        }
        let label = move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("name", said());
            t(ui.lang.get(), "clip-play", Some(&a))
        };
        view! {
            <button type="button" class="clip-shown" aria-label=label on:click=move |_| playing.set(true)>
                <img src=at.poster(&id.get_value()) alt="" referrerpolicy="no-referrer" on:error=move |_| lost.set(true) />
                <span class="clip-play"><IconView icon=Icon::Video size=24 /></span>
            </button>
        }
        .into_any()
    };
    let gone = move || {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("site", at.name());
        view! {
            <StateBlock icon=Icon::Alert title=tr("clip-lost") body=t(ui.lang.get(), "clip-lost-body", Some(&a))
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=Callback::new(move |()| lost.set(false)) />
                }.into_any()) />
        }
    };
    view! {
        <figure class="clip">
            <Show when=move || lost.get() fallback=shown>{gone}</Show>
            {move || (!lost.get() && !name.with_value(String::is_empty)).then(|| view! {
                <figcaption class="t-body-strong" dir=dir_of(&said())>{said()}</figcaption>
            })}
        </figure>
    }
}

#[component]
fn Code(t: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let copied = RwSignal::new(false);
    let words = StoredValue::new(t.clone());
    let copy = move |_| {
        leptos::task::spawn_local(async move {
            let write = window()
                .navigator()
                .clipboard()
                .write_text(&words.get_value());
            if wasm_bindgen_futures::JsFuture::from(write).await.is_ok() {
                let _ = copied.try_set(true);
                set_timeout(
                    move || {
                        let _ = copied.try_set(false);
                    },
                    std::time::Duration::from_secs(3),
                );
            }
        });
    };
    view! {
        <div class="rt-code-box">
            <pre class="rt-code t-code" dir="ltr" tabindex="0">{t}</pre>
            <button type="button" class="rt-copy t-label" on:click=copy>
                {move || crate::i18n::t(ui.lang.get(), if copied.get() { "of-copied" } else { "of-copy" }, None)}
            </button>
        </div>
    }
}

/// A picture, fetched when it comes on screen.
#[component]
fn Picture(file: String, name: Option<String>, gif: bool, files: TextFiles) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let node = NodeRef::<leptos::html::Span>::new();
    let id = StoredValue::new(file);
    when_seen(
        node,
        Callback::new(move |_| {
            let id = id.get_value();
            if !files.shown.urls.with_untracked(|u| u.contains_key(&id)) {
                files.shown.want.run(id);
            }
        }),
    );
    let url = Memo::new(move |_| {
        files
            .shown
            .urls
            .with(|u| id.with_value(|i| u.get(i).cloned()))
    });
    let alt = name.clone().unwrap_or_default();
    view! {
        <figure class="rt-figure">
            <span class="rt-shown" class:sk=move || url.get().is_none() node_ref=node>
                {move || match url.get() {
                    Some(u) if u.is_empty() => view! {
                        <span class="rt-lost t-label-regular" role="status">
                            <IconView icon=Icon::Image size=20 />
                            {t(ui.lang.get(), "rt-picture-lost", None)}
                        </span>
                    }
                    .into_any(),
                    Some(u) => view! { <img src=u alt=alt.clone() /> }.into_any(),
                    None => ().into_any(),
                }}
            </span>
            {gif.then(|| view! { <span class="rt-gif">"GIF"</span> })}
            {name.map(|n| view! { <figcaption class="t-caption">{n}</figcaption> })}
        </figure>
    }
}
