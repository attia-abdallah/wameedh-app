//! Formatted text as its readers see it (Figma P3.07 1238:65035): the blocks the editor
//! (`rich_text`) keeps, drawn one by one. A kind this app doesn't know is left out, and a
//! link that isn't a web address or an email is only its words. Code has Copy.

use leptos::prelude::*;
use wameedh_supa::text::{Block, Piece, is_safe_link};

use super::TextFiles;
use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::when_seen;
use crate::screens::video::VideoPlayer;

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
            Block::Unknown => ().into_any(),
        })
        .collect_view();
    view! { <div class="rt-text rt-read t-body">{blocks}</div> }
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
