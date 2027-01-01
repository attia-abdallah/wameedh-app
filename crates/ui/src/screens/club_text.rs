//! The club's own words, on About Wameedh (P6.02) and in the first-year guide (P6.17): the
//! ones the app comes with, the club's instead once somebody wrote them, and the page that
//! writes them (239:78297). They are written one language at a time, the app's.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::club::{Words, Written};
use wameedh_supa::text::{Block, Piece};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, RichText, Sheet, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::from_media::{FromMedia, MediaPicker};
use crate::screens::media::Thumbs;
use crate::screens::ticket::failure;

/// As the database takes them.
pub const PICTURES: usize = 12;

pub fn title_key(page: &str) -> &'static str {
    match page {
        "what" => "clb-what",
        "why" => "clb-why",
        "when" => "clb-when",
        "videos" => "clb-videos",
        _ => "clb-about",
    }
}

/// "Your *first semester* is the best time": bold between the stars.
fn starred(text: &str) -> Block {
    Block::P {
        c: text
            .split('*')
            .enumerate()
            .filter(|(_, w)| !w.is_empty())
            .map(|(k, w)| Piece {
                t: w.into(),
                b: k % 2 == 1,
                ..Piece::default()
            })
            .collect(),
    }
}

/// The app's own words for a page; the videos have none.
pub fn builtin(lang: Lang, page: &str) -> Vec<Block> {
    let keys: &[&'static str] = match page {
        "about" => &["clb-about-text"],
        "what" => &["clb-what-1", "clb-what-2"],
        "why" => &["clb-why-1", "clb-why-2"],
        "when" => &["clb-when-1", "clb-when-2"],
        _ => &[],
    };
    keys.iter().map(|k| starred(&t(lang, k, None))).collect()
}

/// What a page says in `lang`: the club's words, else the app's, else the club's in another
/// language.
pub fn words(lang: Lang, written: Option<&Written>, page: &str) -> Words {
    let mine = written
        .and_then(|w| w.get(lang.tag()))
        .filter(|w| !w.body.is_empty())
        .cloned();
    let own = builtin(lang, page);
    let found = mine
        .or_else(|| {
            (!own.is_empty()).then_some(Words {
                title: None,
                body: own,
            })
        })
        .or_else(|| {
            written.and_then(|w| {
                ["en", "fr", "ar"]
                    .iter()
                    .filter_map(|l| w.get(*l))
                    .find(|w| !w.body.is_empty())
                    .cloned()
            })
        })
        .unwrap_or_default();
    Words {
        title: Some(
            found
                .title
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| t(lang, title_key(page), None)),
        ),
        body: found.body,
    }
}

/// A page being written.
#[derive(Clone, Copy)]
pub struct ClubTextForm {
    pub open: RwSignal<bool>,
    pub page: RwSignal<&'static str>,
    /// The language it opened in: changing the app's meanwhile doesn't move the text.
    pub lang: RwSignal<Lang>,
    pub title: RwSignal<String>,
    pub body: RwSignal<Vec<Block>>,
    /// About's wall, out of Media.
    pub pictures: RwSignal<Vec<String>>,
    pub choosing: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    was: RwSignal<(String, Vec<Block>, Vec<String>)>,
}

impl ClubTextForm {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            page: RwSignal::new("about"),
            lang: RwSignal::new(Lang::En),
            title: RwSignal::new(String::new()),
            body: RwSignal::new(Vec::new()),
            pictures: RwSignal::new(Vec::new()),
            choosing: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            was: RwSignal::new(Default::default()),
        }
    }

    pub fn start(&self, lang: Lang, page: &'static str, words: Words, pictures: Vec<String>) {
        let title = words.title.unwrap_or_default();
        self.page.set(page);
        self.lang.set(lang);
        self.title.set(title.clone());
        self.body.set(words.body.clone());
        self.pictures.set(pictures.clone());
        self.was.set((title, words.body, pictures));
        self.choosing.set(false);
        self.saving.set(false);
        self.failed.set(None);
        self.open.set(true);
    }

    pub fn words_changed(&self) -> bool {
        self.was
            .with(|w| self.title.with(|t| *t != w.0) || self.body.with(|b| *b != w.1))
    }

    pub fn pictures_changed(&self) -> bool {
        self.was.with(|w| self.pictures.with(|p| *p != w.2))
    }

    /// The words are kept already: trying again sends only what is left.
    pub fn words_kept(&self) {
        let now = (self.title.get_untracked(), self.body.get_untracked());
        self.was.update(|w| (w.0, w.1) = now);
    }
}

/// One picture of the club, once it has come.
#[component]
pub fn ClubPicture(id: String, thumbs: Thumbs) -> impl IntoView {
    thumbs.want.run(id.clone());
    let url = Memo::new(move |_| thumbs.urls.with(|u| u.get(&id).cloned()));
    view! {
        <span class="ab-picture">
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
        </span>
    }
}

#[component]
pub fn ClubTextPage(
    form: ClubTextForm,
    phone: bool,
    thumbs: Thumbs,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_back: Callback<()>,
    /// A drawn state of the text, on the debug pages.
    #[prop(optional_no_strip)]
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let about = move || form.page.get() == "about";
    let tried = RwSignal::new(false);
    let untitled = move || form.title.with(|v| v.trim().is_empty());
    let save = Callback::new(move |()| {
        tried.set(true);
        if about() || !untitled() {
            on_save.run(());
        }
    });
    let no_title = Signal::derive(move || {
        (tried.get() && untitled()).then(|| t(ui.lang.get(), "clb-no-title", None))
    });
    let message = move || {
        let lang = ui.lang.get();
        if offline.get() {
            return Some(
                view! {
                    <p class="offline-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 /><span>{t(lang, "ct-form-offline", None)}</span>
                    </p>
                }
                .into_any(),
            );
        }
        failure(lang, "prj-not-saved", form.failed.get()).map(IntoAny::into_any)
    };
    let media = use_context::<FromMedia>();
    let pictures = move || {
        about().then(|| {
            let wall = move || {
                form.pictures
                    .get()
                    .into_iter()
                    .map(|id| {
                        let gone = StoredValue::new(id.clone());
                        view! {
                            <li class="ab-chosen">
                                <ClubPicture id=id thumbs=thumbs />
                                <IconButton icon=Icon::Close label=tr("rt-remove-picture")
                                    on_click=Callback::new(move |_| form.pictures.update(|v| gone.with_value(|g| v.retain(|x| x != g)))) />
                            </li>
                        }
                    })
                    .collect_view()
            };
            let more = move || {
                (media.is_some() && form.pictures.with(Vec::len) < PICTURES).then(|| view! {
                    <Button label=tr("clb-add-pictures") kind=ButtonKind::Secondary on_click=Callback::new(move |_| form.choosing.set(true)) />
                })
            };
            view! {
                <div class="ab-pictures">
                    <span class="t-label">{tr("clb-pictures")}</span>
                    <p class="t-caption pj-quiet">{tr("clb-pictures-who")}</p>
                    <ul class="ab-wall">{wall}</ul>
                    {more}
                </div>
            }
        })
    };
    let pick = Callback::new(move |id: String| {
        form.pictures.update(|v| {
            if !v.contains(&id) && v.len() < PICTURES {
                v.push(id);
            }
        });
        form.choosing.set(false);
    });
    let button = move || view! { <Button label=tr("profile-save") busy=form.saving disabled=offline on_click=save /> };
    view! {
        <div class="pj-page cb-form" class:cb-pane=!phone>
            <nav class="cb-nav" class:cb-nav-phone=phone>
                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| on_back.run(())) />
                {button}
            </nav>
            <div class="pj-fields">
                {message}
                {move || (!about()).then(|| view! { <TextField label=tr("mee-title") value=form.title error=no_title autocomplete="off" /> })}
                <RichText label=tr("mee-text") value=form.body disabled=form.saving files=None clips=true start=start />
                {pictures}
            </div>
            {media.map(|from| view! {
                <Sheet open=form.choosing title=tr("clb-add-pictures")>
                    <MediaPicker from=from bringing=Signal::stored(None::<String>) on_pick=pick />
                </Sheet>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str) -> Words {
        Words {
            title: Some("Mine".into()),
            body: vec![starred(text)],
        }
    }

    #[test]
    fn bold_between_stars() {
        let Block::P { c } = starred("Your *first semester* is best") else {
            panic!()
        };
        let all: Vec<(&str, bool)> = c.iter().map(|p| (p.t.as_str(), p.b)).collect();
        assert_eq!(
            all,
            [
                ("Your ", false),
                ("first semester", true),
                (" is best", false)
            ]
        );
    }

    #[test]
    fn the_reader_s_language_first() {
        let w = Written::from([("en".to_string(), said("New"))]);
        assert_eq!(words(Lang::En, Some(&w), "what"), said("New"));
        // The app's own French, rather than the club's English.
        assert_eq!(
            words(Lang::Fr, Some(&w), "what").body,
            builtin(Lang::Fr, "what")
        );
        // The videos have none of the app's: the club's in any language.
        assert_eq!(words(Lang::Ar, Some(&w), "videos").body, said("New").body);
        assert!(words(Lang::Ar, None, "videos").body.is_empty());
    }
}
