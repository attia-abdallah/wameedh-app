//! What just happened in Logistics, said at the top of its pages: written off (335:34917) or
//! not (335:35405), removed, added to another item (386:46052), merged (339:45478). Undo stays
//! for 6 seconds.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;

use super::logistics_inventory::{one_piece, with_n};
use super::logistics_words::{of, to_whom, within};
use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    WrittenOff {
        item: String,
        name: String,
        n: u32,
        left: u32,
    },
    NotWrittenOff {
        item: String,
        name: String,
        code: String,
    },
    Added {
        item: String,
        name: String,
        n: u32,
        here: u32,
    },
    NotAdded {
        item: String,
        name: String,
        code: String,
    },
    Removed {
        name: String,
    },
    NotRemoved {
        name: String,
        code: String,
    },
    /// The count went to the item that had the code; the name typed was dropped, when it was
    /// another one.
    AddedTo {
        n: u32,
        name: String,
        code: String,
        dropped: Option<String>,
    },
    WithoutPhoto {
        name: String,
        code: String,
    },
    Merged {
        into: String,
        n: u32,
    },
    NotMerged {
        name: String,
        code: String,
    },
    CategoryRemoved {
        name: String,
    },
    Lent {
        n: u32,
        who: String,
    },
    TookBack {
        n: u32,
        who: String,
        left: u32,
        /// Of those, how many came back broken; and how many won't come back.
        broken: u32,
        gone: u32,
    },
    /// Fewer came back than was marked: `n` are with them again.
    Corrected {
        n: u32,
        who: String,
    },
    Pardoned {
        n: u32,
        who: String,
    },
    /// The loans of someone without an account are in theirs now.
    Linked {
        who: String,
    },
    /// A reminder went to whoever has a late loan.
    Reminded {
        who: String,
    },
    /// The group's name or people changed.
    GroupSaved,
    /// A file was taken back.
    FileUndone {
        name: String,
    },
    NotUndone {
        code: String,
    },
}

impl Notice {
    fn failed(&self) -> bool {
        matches!(
            self,
            Notice::NotWrittenOff { .. }
                | Notice::NotAdded { .. }
                | Notice::NotRemoved { .. }
                | Notice::WithoutPhoto { .. }
                | Notice::NotMerged { .. }
                | Notice::NotUndone { .. }
        )
    }

    /// `here` is the item whose page shows it: elsewhere the item is named.
    fn words(&self, lang: Lang, here: Option<&str>) -> String {
        let mut a = FluentArgs::new();
        let code_of = |a: &mut FluentArgs, c: &str| a.set("code", one_piece(c));
        let key = match self {
            Notice::WrittenOff { n, left, .. } => {
                a.set("n", *n);
                a.set("left", *left);
                "it-written-off"
            }
            Notice::NotWrittenOff { code, .. } => {
                code_of(&mut a, code);
                "it-not-written-off"
            }
            Notice::Added { n, here, .. } => {
                a.set("n", *n);
                a.set("here", *here);
                "it-added-more"
            }
            Notice::NotAdded { code, .. } => {
                code_of(&mut a, code);
                "it-not-added"
            }
            Notice::Removed { name } => {
                a.set("name", name.clone());
                "itf-removed"
            }
            Notice::NotRemoved { name, code } => {
                a.set("name", name.clone());
                code_of(&mut a, code);
                "itf-not-removed"
            }
            Notice::AddedTo {
                n,
                name,
                code,
                dropped,
            } => {
                a.set("n", *n);
                a.set("name", name.clone());
                code_of(&mut a, code);
                match dropped {
                    Some(d) => {
                        a.set("dropped", d.clone());
                        "itf-added-to"
                    }
                    None => "itf-added-to-bare",
                }
            }
            Notice::WithoutPhoto { name, code } => {
                a.set("name", name.clone());
                code_of(&mut a, code);
                "itf-without-photo"
            }
            Notice::Merged { into, n } => {
                a.set("name", into.clone());
                a.set("n", *n);
                "cat-merged"
            }
            Notice::NotMerged { name, code } => {
                a.set("name", name.clone());
                code_of(&mut a, code);
                "cat-not-merged"
            }
            Notice::CategoryRemoved { name } => {
                a.set("name", name.clone());
                "cat-removed"
            }
            Notice::Lent { n, who } => {
                a.set("n", *n);
                a.set("who", to_whom(lang, who));
                "ln-lent"
            }
            Notice::TookBack { n, who, left, .. } => {
                a.set("n", *n);
                a.set("who", within(lang, who));
                a.set("left", *left);
                if *left == 0 {
                    "ln-took-back-all"
                } else {
                    "ln-took-back"
                }
            }
            Notice::Pardoned { n, who } => {
                a.set("n", *n);
                a.set("who", to_whom(lang, who));
                "ln-pardoned-said"
            }
            Notice::Corrected { n, who } => {
                a.set("n", *n);
                a.set("who", within(lang, who));
                "ln-corrected-said"
            }
            Notice::Linked { who } => {
                a.set("of", of(lang, who));
                a.set("who", who.clone());
                "ln-linked"
            }
            Notice::Reminded { who } => {
                a.set("who", to_whom(lang, who));
                "ln-reminded"
            }
            Notice::GroupSaved => "ln-gr-saved",
            Notice::FileUndone { name } => {
                a.set("file", name.clone());
                "sf-undone"
            }
            Notice::NotUndone { code } => {
                code_of(&mut a, code);
                "ln-not-undone"
            }
        };
        let words = t(lang, key, Some(&a));
        match self {
            Notice::WrittenOff { item, name, .. }
            | Notice::NotWrittenOff { item, name, .. }
            | Notice::Added { item, name, .. }
            | Notice::NotAdded { item, name, .. }
                if here != Some(item) =>
            {
                format!("{name}. {words}")
            }
            Notice::TookBack {
                n,
                who,
                broken,
                gone,
                ..
            } => {
                let gone = (*gone > 0).then(|| {
                    let (n, who) = (*gone, who.clone());
                    Notice::Pardoned { n, who }.words(lang, here)
                });
                let broken = (*broken > 0).then(|| with_n(lang, "ln-wrote-off-too", *broken));
                // Nothing came back: only what was pardoned.
                let back = (*n > 0).then_some(words);
                let all: Vec<_> = back.into_iter().chain(gone).chain(broken).collect();
                all.join(" ")
            }
            _ => words,
        }
    }
}

/// The notice and, while it can be undone, its turn.
pub type Said = Option<(Notice, Option<u32>)>;

#[component]
pub fn NoticeLine(
    said: Signal<Said>,
    on_undo: Callback<u32>,
    #[prop(optional, into)] here: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let (notice, turn) = said.get()?;
        let lang = ui.lang.get();
        let failed = notice.failed();
        let words = here.with(|h| notice.words(lang, h.as_deref()));
        Some(view! {
            <p class="form-message t-label-regular lg-message" class:form-message-error=failed class:form-message-success=!failed
                role=if failed { "alert" } else { "status" }>
                <IconView icon=if failed { Icon::Alert } else { Icon::Check } size=18 />
                <span>
                    {words}
                    {turn.map(|n| view! {
                        " "
                        <button type="button" class="message-action" on:click=move |_| on_undo.run(n)>{t(lang, "settings-undo", None)}</button>
                    })}
                </span>
            </p>
        })
    }
}
