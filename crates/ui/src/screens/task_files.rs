//! What a session, a task or a team's job shows to its readers (P3.02, P3.03, P3.07): its
//! text, and its files in one card, each with the way to save or open it.

use leptos::prelude::*;
use wameedh_supa::session_content::Attached;
use wameedh_supa::text::Block;

use crate::app::Ui;
use crate::controls::{ListCard, RichRead, TextFiles};
use crate::icons::{Icon, IconView};
use crate::screens::certificate_design::size_words;
use crate::screens::session_files::{caption, is_github};

/// Opens a file or a link.
pub type Opens = Callback<Attached>;

pub fn name_of(f: &Attached) -> String {
    f.name.clone().or(f.link.clone()).unwrap_or_default()
}

/// The files of a page: a download mark for a file, a share mark for a link. `handed`: what
/// someone handed in, a chevron each and only how big it is (P3.05).
#[component]
pub fn FileRows(
    files: Vec<Attached>,
    on_open: Opens,
    #[prop(optional)] handed: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    if files.is_empty() {
        return ().into_any();
    }
    let rows = files
        .into_iter()
        .map(|f| {
            let of = f.clone();
            let line = move || {
                let lang = ui.lang.get();
                match of.size.filter(|_| handed) {
                    Some(s) => size_words(lang, s as f64),
                    None => caption(lang, &of),
                }
            };
            let end = match (handed, &f.link) {
                (true, _) => Icon::Chevron,
                (false, Some(_)) => Icon::Share,
                (false, None) => Icon::Export,
            };
            let caption_class = if handed {
                "row-caption t-caption"
            } else {
                "row-caption t-label-regular"
            };
            let (hub, name) = (is_github(&f), name_of(&f));
            view! {
                <button type="button" class="row row-button" class:ls-file=!handed on:click=move |_| on_open.run(f.clone())>
                    {hub.then(|| view! { <span class="row-lead ls-hub"><IconView icon=Icon::GitHub size=20 /></span> })}
                    <span class="row-text">
                        <span class="row-title t-body" dir="auto">{name}</span>
                        <span class=caption_class>{line}</span>
                    </span>
                    <IconView icon=end size=20 />
                </button>
            }
        })
        .collect_view();
    view! { <ListCard>{rows}</ListCard> }.into_any()
}

/// Only words, with no marks and no lists: read in the page's quieter colour, as drawn.
fn is_plain(blocks: &[Block]) -> bool {
    blocks.iter().all(|b| match b {
        Block::P { c } => c.iter().all(|p| !p.b && !p.i && !p.u && p.href.is_none()),
        _ => false,
    })
}

#[component]
pub fn Words(
    blocks: Vec<Block>,
    #[prop(optional_no_strip)] files: Option<TextFiles>,
) -> impl IntoView {
    if blocks.is_empty() {
        return ().into_any();
    }
    let quiet = is_plain(&blocks);
    view! { <div class="ls-words" class:ls-quiet=quiet><RichRead blocks=blocks files=files /></div> }
        .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::text::Piece;

    #[test]
    fn a_text_with_marks_is_not_plain() {
        let p = |b| Block::P {
            c: vec![Piece {
                t: "Read it".into(),
                b,
                ..Piece::default()
            }],
        };
        assert!(is_plain(&[p(false)]));
        assert!(!is_plain(&[p(false), p(true)]));
        assert!(!is_plain(&[Block::Code { t: "x".into() }]));
    }
}
