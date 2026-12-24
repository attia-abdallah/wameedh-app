//! P5.15 Folders (phone 906:59899, PC 947:59546): what belongs to no workshop, event,
//! competition or trip. A folder can hold others, says what it is, and has its own people;
//! inside, its pictures are a wall like any album's (906:60107, 947:60097).

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::media::{AlbumCard, Folder, FolderCard, FolderChange, Folders, Step};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonCard, StateBlock, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::deleting::{Choosing, SelectBar, SelectButton, left};
use crate::screens::media::{
    AlbumState, MediaTile, MediaTools, Thumbs, Wall, counted, filter_words, how_many, offline_note,
};
use crate::screens::media_filter::{Chosen, FilterLine, MediaFilter};
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;
use crate::screens::workshop_management::DeleteStep;
use crate::shared::load::{Load, load_error};

pub type FoldersState = Load<Folders>;

/// The longest name the database takes.
const NAME: usize = 80;

/// The New folder and Edit folder sheet, and what is typed in it.
#[derive(Clone, Copy)]
pub struct FolderForm {
    pub open: RwSignal<bool>,
    /// The one being changed; none makes a new one.
    id: RwSignal<Option<String>>,
    parent: RwSignal<Option<String>>,
    name: RwSignal<String>,
    description: RwSignal<String>,
    people: RwSignal<Vec<Step>>,
    pub finder: Finder,
    pub busy: RwSignal<bool>,
    /// The code of a save that didn't work.
    pub failed: RwSignal<Option<String>>,
}

impl FolderForm {
    pub fn new() -> Self {
        let f = Self {
            open: RwSignal::new(false),
            id: RwSignal::new(None),
            parent: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            description: RwSignal::new(String::new()),
            people: RwSignal::new(Vec::new()),
            finder: Finder::new(),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        };
        // What was wrong with the name goes when it is typed again.
        Effect::new(move |_| {
            f.name.track();
            f.failed.set(None);
        });
        f
    }

    fn show(self, of: FolderChange, people: Vec<Step>) {
        self.id.set(of.id);
        self.parent.set(of.parent);
        self.name.set(of.name);
        self.description.set(of.description);
        self.people.set(people);
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.failed.set(None);
        self.open.set(true);
    }

    /// A new one, in `parent` or outermost.
    pub fn make(self, parent: Option<String>) {
        let of = FolderChange {
            parent,
            ..Default::default()
        };
        self.show(of, Vec::new());
    }

    pub fn change(self, id: String, name: String, f: &Folder) {
        let of = FolderChange {
            id: Some(id),
            name,
            description: f.description.clone().unwrap_or_default(),
            ..Default::default()
        };
        let own = f.people.iter().filter(|p| p.tagged).map(|p| Step {
            id: p.id.clone(),
            name: p.name.clone(),
        });
        self.show(of, own.collect());
    }

    pub fn typed(self) -> FolderChange {
        FolderChange {
            id: self.id.get_untracked(),
            parent: self.parent.get_untracked(),
            name: self.name.get_untracked().trim().to_string(),
            description: self.description.get_untracked().trim().to_string(),
            people: self
                .people
                .with_untracked(|p| p.iter().map(|p| p.id.clone()).collect()),
        }
    }
}

/// Deleting a folder: it leaves at once, with Undo for 6 seconds.
#[derive(Clone, Copy)]
pub struct FolderDeleting {
    pub removed: RwSignal<HashSet<String>>,
    /// The last one, and how it went.
    pub note: RwSignal<Option<(Step, DeleteStep)>>,
    pub go: Callback<Step>,
    pub undo: Callback<()>,
}

/// "3 folders, 140 pictures" on a card; "3 folders and 140 pictures" on its page.
fn what(lang: Lang, folders: u32, pictures: u32, videos: u32, page: bool) -> String {
    let media = how_many(lang, pictures, videos);
    if folders == 0 {
        return media.unwrap_or_default();
    }
    let mut a = FluentArgs::new();
    a.set("n", folders);
    let folders = t(lang, "fd-folders", Some(&a));
    let Some(media) = media else {
        return folders;
    };
    a.set("folders", folders);
    a.set("media", media);
    // "3 folders, 140 pictures and 4 videos": one "and" is enough.
    let and = page && (pictures == 0 || videos == 0);
    t(lang, if and { "fd-and" } else { "fd-comma" }, Some(&a))
}

/// "With Nour Haddad, Rania Saidi and 12 others".
fn with_people(lang: Lang, names: &[&str]) -> Option<String> {
    let mut a = FluentArgs::new();
    for (key, name) in ["a", "b", "c"].into_iter().zip(names) {
        a.set(key, name.to_string());
    }
    a.set("n", names.len().saturating_sub(2) as u32);
    let key = match names.len() {
        0 => return None,
        1 => "fd-with-1",
        2 => "fd-with-2",
        3 => "fd-with-3",
        _ => "fd-with-more",
    };
    Some(t(lang, key, Some(&a)))
}

/// The folder's shape: a tab behind, up to three pictures, and its front with the name.
#[component]
fn FolderShape(children: Children) -> impl IntoView {
    view! {
        <span class="fd-back"></span>
        <svg class="fd-tab" viewBox="0 0 76 13" preserveAspectRatio="none" aria-hidden="true">
            <path d="M0 13V12A12 12 0 0 1 12 0H64L76 12V13Z" />
            <path class="fd-edge" d="M.5 13V12A11.5 11.5 0 0 1 12 .5H63.8L76 12.5" />
        </svg>
        {children()}
    }
}

/// The folders side by side, those just deleted left out.
#[component]
fn Cards(
    #[prop(into)] folders: Signal<Vec<FolderCard>>,
    thumbs: Thumbs,
    on_folder: Callback<Step>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let list = folders.get();
        (!list.is_empty()).then(|| {
            let cards = list.into_iter().map(|f| {
                let to = Step { id: f.id, name: f.name.clone() };
                let line = what(ui.lang.get(), f.folders, f.pictures, f.videos, false);
                view! {
                    <button type="button" class="fd-card" on:click=move |_| on_folder.run(to.clone())>
                        <FolderShape>
                            <span class="fd-strip">
                                {f.strip.into_iter().map(|x| view! { <MediaTile tile=x thumbs=thumbs /> }).collect_view()}
                            </span>
                            <span class="fd-front">
                                <span class="t-headline" dir="auto">{f.name}</span>
                                <span class="t-label-regular fd-what">{line}</span>
                            </span>
                        </FolderShape>
                    </button>
                }
            }).collect_view();
            view! { <div class="fd-cards">{cards}</div> }
        })
    }
}

/// "Condor, Mar 2026 deleted" and Undo, or that it wasn't (946:60578).
#[component]
fn DeletedNote(deleting: FolderDeleting) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let (folder, step) = deleting.note.get()?;
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("name", folder.name);
        match step {
            DeleteStep::Undo => Some(view! {
                <div class="fd-note">
                    <span class="t-label-regular" role="status">{t(lang, "fd-deleted", Some(&a))}</span>
                    <Button label=t(lang, "settings-undo", None) kind=ButtonKind::Quiet on_click=deleting.undo />
                </div>
            }.into_any()),
            DeleteStep::Gone => None,
            DeleteStep::Failed(code) => {
                a.set("code", code.as_str());
                Some(view! {
                    <p class="form-message form-message-error t-label-regular md-note" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{t(lang, "fd-not-deleted", Some(&a))}</span>
                    </p>
                }.into_any())
            }
        }
    }
}

fn shown(cards: &[FolderCard], deleting: FolderDeleting) -> Vec<FolderCard> {
    deleting.removed.with(|gone| {
        cards
            .iter()
            .filter(|c| !gone.contains(&c.id))
            .cloned()
            .collect()
    })
}

/// The outermost folders.
#[component]
pub fn FoldersScreen(
    #[prop(into)] state: Signal<FoldersState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    form: FolderForm,
    deleting: FolderDeleting,
    thumbs: Thumbs,
    on_folder: Callback<Step>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let folders = Signal::derive(move || {
        state.with(|s| match s {
            FoldersState::Ready(f) => shown(&f.folders, deleting),
            _ => Vec::new(),
        })
    });
    let edits = Memo::new(move |_| {
        state.with(|s| matches!(s, FoldersState::Ready(f) if f.edits)) && !offline.get()
    });
    let new = move || {
        view! { <Button label=tr("fd-new") on_click=Callback::new(move |_| form.make(None)) /> }
    };
    let body = move || {
        match state.get() {
        FoldersState::Loading => view! {
            <div class="fd-cards" role="status" aria-label=tr("md-loading")>
                {(0..4).map(|_| view! {
                    <span class="fd-card">
                        <FolderShape>
                            <span class="fd-strip">{(0..3).map(|_| view! { <span class="md-tile"></span> }).collect_view()}</span>
                            <span class="fd-front"><span class="fd-bar"></span><span class="fd-bar fd-bar-short"></span></span>
                        </FolderShape>
                    </span>
                }).collect_view()}
            </div>
        }
        .into_any(),
        FoldersState::Error(code) => load_error(ui.lang.get(), "fd-error", code, on_retry),
        FoldersState::Ready(_) => view! {
            {move || (offline.get()).then(|| offline_note(ui.lang.get(), "fd-offline"))}
            <Show when=move || folders.with(Vec::is_empty)>
                <StateBlock icon=Icon::Workshop title=tr("fd-empty") body=tr("fd-empty-body") />
            </Show>
            <Cards folders=folders thumbs=thumbs on_folder=on_folder />
        }
        .into_any(),
    }
    };
    view! {
        <section class=if phone { "md-album md-album-phone fd fd-phone" } else { "md-album md-album-pc fd" }>
            {if phone {
                view! {
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
                    <DeletedNote deleting=deleting />
                    <h1 class="t-large-title">{tr("fd-title")}</h1>
                }.into_any()
            } else {
                view! {
                    <div class="fd-head">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                        <h2 class="t-title">{tr("fd-title")}</h2>
                        <Show when=move || edits.get()>{new()}</Show>
                    </div>
                    <DeletedNote deleting=deleting />
                }.into_any()
            }}
            {body}
            <Show when=move || phone && edits.get()><div class="md-bar">{new()}</div></Show>
        </section>
    }
}

/// Inside one: what it says, the folders in it, and its own pictures.
#[component]
pub fn FolderScreen(
    #[prop(into)] state: Signal<AlbumState>,
    /// Its name, before it is loaded.
    #[prop(into)]
    known: Signal<Option<AlbumCard>>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// Filter, Review, Upload and Export.
    tools: MediaTools,
    form: FolderForm,
    deleting: FolderDeleting,
    thumbs: Thumbs,
    on_folder: Callback<Step>,
    on_open: Callback<(String, Vec<String>)>,
    /// The picture just looked at: the wall opens where it is.
    #[prop(optional_no_strip)]
    last: Option<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Debug pages: the ⋯ menu open.
    #[prop(optional)]
    menu_shown: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let last = StoredValue::new(last);
    let menu = RwSignal::new(menu_shown);
    let me = Memo::new(move |_| {
        state.with(|s| match s {
            AlbumState::Ready(a) => Some(Step {
                id: a.card.id.clone(),
                name: a.card.name.clone(),
            }),
            _ => known.with(|k| {
                k.as_ref().map(|k| Step {
                    id: k.id.clone(),
                    name: k.name.clone(),
                })
            }),
        })
    });
    let folder = Memo::new(move |_| {
        state.with(|s| match s {
            AlbumState::Ready(a) => a.folder.clone(),
            _ => None,
        })
    });
    let inside = Signal::derive(move || {
        folder.with(|f| {
            f.as_ref()
                .map(|f| shown(&f.inside, deleting))
                .unwrap_or_default()
        })
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, AlbumState::Ready(_))));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, AlbumState::Ready(a) if a.edits)));
    let changes = Memo::new(move |_| edits.get() && !offline.get());
    let waiting = Memo::new(move |_| {
        state.with(|s| match s {
            AlbumState::Ready(a) => a.to_review.unwrap_or(0),
            _ => 0,
        })
    });
    let mine = Memo::new(move |_| {
        state.with(|s| match s {
            AlbumState::Ready(a) => left(a.items.clone()),
            _ => Vec::new(),
        })
    });
    let chosen = Memo::new(move |_| tools.filter.map(|f| f.chosen()).unwrap_or_default());
    let tiles = Memo::new(move |_| chosen.with(|c| mine.with(|v| c.apply(v.clone()))));
    let ids =
        Signal::derive(move || tiles.with(|v| v.iter().map(|x| x.id.clone()).collect::<Vec<_>>()));
    let choosing = Choosing::new(ids);
    // Another folder starts on all of it.
    Effect::new(move |was: Option<Option<String>>| {
        let now = me.with(|m| m.as_ref().map(|m| m.id.clone()));
        if was.is_some_and(|w| w != now) {
            choosing.stop();
            menu.set(false);
            if let Some(f) = tools.filter {
                f.clear();
                f.open.set(false);
            }
        }
        now
    });
    let any = Memo::new(move |_| !mine.with(Vec::is_empty));
    let nothing = Memo::new(move |_| ready.get() && !any.get() && inside.with(Vec::is_empty));

    let name = move || me.get().map(|m| m.name);
    // "3 folders and 140 pictures. Every company that opened its doors to the club."; an
    // empty one says where it is.
    let line = move || {
        let f = folder.get()?;
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        let first = if nothing.get() {
            let at = f.path.len().checked_sub(2)?;
            a.set("name", f.path[at].name.clone());
            t(lang, "fd-in", Some(&a))
        } else {
            what(
                lang,
                inside.with(Vec::len) as u32,
                f.pictures,
                f.videos,
                true,
            )
        };
        let says = f.description.unwrap_or_default();
        Some(match (first.is_empty(), says.is_empty()) {
            (_, true) => first,
            (true, _) => says,
            _ => {
                a.set("what", first);
                a.set("says", says);
                t(lang, "fd-line", Some(&a))
            }
        })
    };
    let line = move || {
        line()
            .or_else(|| folder.get().and_then(|f| f.description))
            .filter(|l| !l.is_empty())
            .map(|l| view! { <p class="t-label-regular">{l}</p> })
    };
    let people = move || {
        let f = folder.get()?;
        let names: Vec<&str> = f.people.iter().map(|p| p.name.as_str()).collect();
        with_people(ui.lang.get(), &names).map(|l| view! { <p class="t-label-regular">{l}</p> })
    };

    let new = move || {
        view! {
            <Show when=move || changes.get()>
                <Button label=tr("fd-new") kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| form.make(me.get_untracked().map(|m| m.id))) />
            </Show>
        }
    };
    let filter = move || {
        tools.filter.filter(|_| any.get()).map(|filter| view! {
            <MediaFilter filter=filter phone=phone tiles=mine shown=Signal::derive(move || tiles.with(Vec::len) as u32) runs=true />
        })
    };
    let upload = move || {
        tools.upload.filter(|_| edits.get()).map(|go| {
            view! {
                <Button label=tr("md-upload") kind=ButtonKind::Secondary on_click=go />
            }
        })
    };
    let review = move || {
        tools.review.filter(|_| edits.get() && waiting.get() > 0).map(|go| view! {
            <Button label=counted(ui.lang.get(), "md-review", "md-review-n", waiting.get()) on_click=Callback::new(move |_| go.run(None)) />
        })
    };
    let row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let edit = Callback::new(move |_: ()| {
        if let (Some(m), Some(f)) = (me.get_untracked(), folder.get_untracked()) {
            form.change(m.id, m.name, &f);
        }
    });
    let more = move || {
        (ready.get() && (changes.get() || any.get())).then(|| view! {
            <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" { menu.set(false) }>
                <IconButton icon=Icon::More label=tr("fd-more") on_click=Callback::new(move |_| menu.update(|o| *o = !*o)) />
                <Show when=move || menu.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu" role="menu" aria-label=tr("fd-more")>
                        {move || changes.get().then(|| row("fd-edit", edit))}
                        {move || (edits.get() && any.get()).then(|| row("md-select", Callback::new(move |_| choosing.on.set(true))))}
                        {move || tools.export.filter(|_| any.get()).map(|go| row("md-export", go))}
                        {move || (changes.get() && nothing.get()).then(|| row("fd-delete", Callback::new(move |_| {
                            if let Some(m) = me.get_untracked() { deleting.go.run(m) }
                        })))}
                    </div>
                </Show>
            </span>
        })
    };
    // Choosing is ended where it was begun: beside the ⋯.
    let stop = move || {
        choosing
            .on
            .get()
            .then(|| view! { <SelectButton choosing=choosing /> })
    };

    let words = Signal::derive(move || {
        let lang = ui.lang.get();
        chosen.with(|c| filter_words(lang, c, &mine.read(), &tiles.read()))
    });
    let body = move || {
        match state.get() {
        AlbumState::Loading => view! {
            <div class="md-loading" role="status" aria-label=tr("md-loading")><SkeletonCard /><SkeletonCard /></div>
        }
        .into_any(),
        AlbumState::Error(code) => load_error(ui.lang.get(), "fd-one-error", code, on_retry),
        AlbumState::Ready(_) => view! {
            <Cards folders=inside thumbs=thumbs on_folder=on_folder />
            {tools.filter.map(|filter| view! {
                <Show when=move || any.get() && !chosen.with(Chosen::plain)><FilterLine text=words filter=filter /></Show>
            })}
            {move || {
                let list = tiles.get();
                if !list.is_empty() {
                    return Some(view! {
                        <Wall tiles=list by_rating=chosen.with(|c| c.order == "rating") thumbs=thumbs on_open=Some(on_open)
                            choosing=choosing last=last.try_update_value(Option::take).flatten() />
                    }.into_any());
                }
                let key = if any.get() { "mf-no-match" } else if nothing.get() { "md-empty" } else { return None };
                Some(view! { <StateBlock icon=Icon::Workshop title=tr(key) body="" /> }.into_any())
            }}
        }
        .into_any(),
    }
    };
    let note = move || {
        (offline.get() && ready.get()).then(|| offline_note(ui.lang.get(), "md-album-offline"))
    };
    let bar =
        move || view! { <SelectBar choosing=choosing phone=phone all=Some(ids) edits=edits /> };
    if phone {
        view! {
            <section class="md-album md-album-phone fd-phone">
                <nav class="auth-nav give-nav fd-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                    {stop}
                    {more}
                </nav>
                <DeletedNote deleting=deleting />
                <div class="md-album-text"><h1 class="t-large-title">{name}</h1>{line}{people}</div>
                {note}
                <Show when=move || ready.get()><div class="md-tools">{review}{upload}{new()}{filter}</div></Show>
                {body}
                {bar()}
            </section>
        }
        .into_any()
    } else {
        view! {
            <section class="md-album md-album-pc">
                <div class="fd-head">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                    <h2 class="t-title" dir="auto">{name}</h2>
                    {stop}
                    <div class="fd-tools">{new()}{filter}{upload}{review}</div>
                    {more}
                </div>
                <DeletedNote deleting=deleting />
                <Show when=move || ready.get()><div class="md-album-text fd-about">{line}{people}</div></Show>
                {note}
                {body}
                {bar()}
            </section>
        }
        .into_any()
    }
}

/// New folder and Edit folder (946:60261, 946:60450; PC 947:61765, 947:62096).
#[component]
pub fn FolderSheet(form: FolderForm, on_save: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = Signal::derive(move || {
        let key = if form.id.with(Option::is_some) {
            "fd-edit"
        } else {
            "fd-new"
        };
        t(ui.lang.get(), key, None)
    });
    let too_long = move || form.name.with(|n| n.trim().chars().count() > NAME);
    let taken = move || form.failed.with(|f| f.as_deref() == Some("D-409"));
    let wrong = Signal::derive(move || {
        let mut a = FluentArgs::new();
        let key = if too_long() {
            a.set("n", NAME as u32);
            "fd-long"
        } else if taken() {
            a.set("name", form.name.get().trim().to_string());
            "fd-taken"
        } else {
            return None;
        };
        Some(t(ui.lang.get(), key, Some(&a)))
    });
    let failed = move || {
        form.failed.get().filter(|c| c != "D-409").map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{t(ui.lang.get(), "np-failed", Some(&a))}</span>
                </p>
            }
        })
    };
    let cannot = Signal::derive(move || {
        too_long()
            || form.name.with(|n| n.trim().is_empty())
            || form.description.with(|d| d.trim().chars().count() > 600)
    });
    let pick = Callback::new(move |p: FoundPerson| {
        form.people.update(|l| {
            if !l.iter().any(|x| x.id == p.id) {
                l.push(Step {
                    id: p.id,
                    name: p.name,
                });
            }
        });
        form.finder.words.set(String::new());
        form.finder.found.set(Vec::new());
    });
    let first = Callback::new(move |_: ()| {
        if let Some(p) = form.finder.found.get_untracked().into_iter().next() {
            pick.run(p);
        }
    });
    let people = move || {
        let list = form.people.get();
        (!list.is_empty()).then(|| {
            let rows = list.into_iter().map(|p| {
                let mut a = FluentArgs::new();
                a.set("name", p.name.clone());
                view! {
                    <div class="tg-row">
                        <span class="t-body">{p.name}</span>
                        <button type="button" class="tg-off" aria-label=t(ui.lang.get(), "mf-without", Some(&a))
                            on:click=move |_| form.people.update(|l| l.retain(|x| x.id != p.id))>
                            <IconView icon=Icon::Close size=19 />
                        </button>
                    </div>
                }
            }).collect_view();
            view! { <div class="fd-people">{rows}</div> }
        })
    };
    let long_text = Signal::derive(move || {
        form.description
            .with(|d| d.trim().chars().count() > 600)
            .then(|| {
                let mut a = FluentArgs::new();
                a.set("n", 600);
                t(ui.lang.get(), "fd-long", Some(&a))
            })
    });
    let open = form.open;
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("np-save") busy=form.busy disabled=cannot on_click=on_save />
            }.into_any())>
            <TextField label=tr("fd-name") value=form.name error=wrong autocomplete="off" />
            <TextField label=tr("fd-description") value=form.description error=long_text autocomplete="off" />
            <PersonSearch finder=form.finder label=tr("fd-people") help=tr("np-find-help") free=false
                on_pick=pick on_enter=first open=RwSignal::new(false) />
            {people}
            {failed}
        </Sheet>
    }
}

/// Debug pages: `#folders-…` is the list, `#folder-…` inside one.
#[cfg(debug_assertions)]
pub(crate) fn debug_folders(state: &str, inside: bool) -> (FoldersState, AlbumState) {
    use wameedh_core::ErrorCode;
    let strip = |of: &[u32]| -> Vec<serde_json::Value> {
        of.iter()
            .map(|n| serde_json::json!({ "id": format!("{n}.fd"), "kind": "picture" }))
            .collect()
    };
    let card = |id: &str, name: &str, folders: u32, pictures: u32, of: [u32; 3]| {
        serde_json::json!({ "id": id, "name": name, "folders": folders, "pictures": pictures,
            "videos": 0, "strip": strip(&of) })
    };
    let list = match state {
        "empty" => Vec::new(),
        _ => vec![
            card("c", "Club room", 0, 62, [1, 6, 2]),
            card("v", "Visits to companies", 3, 140, [14, 16, 11]),
            card("l", "Logo and posters", 0, 24, [4, 7, 20]),
            card("b", "Before 2024", 6, 512, [17, 18, 12]),
        ],
    };
    let folders = match state {
        "loading" if !inside => FoldersState::Loading,
        "error" if !inside => FoldersState::Error(ErrorCode::D503.as_str().into()),
        _ => serde_json::from_value(serde_json::json!({ "edits": true, "folders": list }))
            .map_or(FoldersState::Loading, FoldersState::Ready),
    };
    let mut items: Vec<serde_json::Value> = [
        2, 6, 3, 9, 1, 21, 11, 5, 22, 4, 7, 10, 12, 20, 19, 13, 8, 23,
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| serde_json::json!({ "id": format!("{n}.in{i}"), "kind": "picture", "rating": "A" }))
    .collect();
    let empty = matches!(state, "empty" | "menuempty");
    let gone = state == "deleted";
    let mut held = vec![
        card("s", "Sonelgaz, Oct 2026", 0, 58, [1, 6, 2]),
        card("o", "Condor, Mar 2026", 0, 44, [14, 16, 11]),
        card("i", "Iris, Nov 2025", 0, 38, [4, 7, 20]),
    ];
    if gone {
        held.remove(1);
    }
    let folder = if empty {
        items.clear();
        serde_json::json!({ "folders": 0, "pictures": 0, "videos": 0,
            "path": [{ "id": "v", "name": "Visits to companies" }, { "id": "o", "name": "Condor, Mar 2026" }] })
    } else {
        let mut people = vec![
            serde_json::json!({ "id": "n", "name": "Nour Haddad", "tagged": true }),
            serde_json::json!({ "id": "r", "name": "Rania Saidi", "tagged": true }),
        ];
        people.extend(
            (0..12).map(
                |n| serde_json::json!({ "id": n.to_string(), "name": "Amina", "tagged": false }),
            ),
        );
        serde_json::json!({ "folders": 3, "pictures": if gone { 96 } else { 140 }, "videos": 0, "inside": held,
            "description": "Every company that opened its doors to the club.", "people": people,
            "path": [{ "id": "v", "name": "Visits to companies" }] })
    };
    let album = match state {
        "loading" => AlbumState::Loading,
        "error" => AlbumState::Error(ErrorCode::D503.as_str().into()),
        _ => serde_json::from_value(serde_json::json!({
            "id": if empty { "o" } else { "v" }, "kind": "folder",
            "name": if empty { "Condor, Mar 2026" } else { "Visits to companies" },
            "day": "2026-12-20", "pictures": items.len(), "videos": 0, "sessions": 0, "edits": true,
            "to_review": if empty { 0 } else { 12 }, "folder": folder, "items": items,
        }))
        .map_or(AlbumState::Loading, AlbumState::Ready),
    };
    (folders, album)
}

/// The page beside Media's list, or over the phone: `#folders-{full,empty,loading,error,
/// offline,new,taken,deleted}` and `#folder-{full,empty,loading,error,offline,menu,menuempty,
/// edit,deleted}`.
#[cfg(debug_assertions)]
#[component]
pub fn FoldersDebug(
    state: String,
    inside: bool,
    phone: bool,
    thumbs: Thumbs,
    tools: MediaTools,
) -> impl IntoView {
    let (folders, album) = debug_folders(&state, inside);
    let form = FolderForm::new();
    let step = |id: &str, name: &str| Step {
        id: id.into(),
        name: name.into(),
    };
    let note = RwSignal::new(
        (state == "deleted").then(|| (step("o", "Condor, Mar 2026"), DeleteStep::Undo)),
    );
    let removed = RwSignal::new(HashSet::new());
    let deleting = FolderDeleting {
        removed,
        note,
        go: Callback::new(move |s: Step| {
            removed.update(|r| {
                r.insert(s.id.clone());
            });
            note.set(Some((s, DeleteStep::Undo)));
        }),
        undo: Callback::new(move |_| {
            removed.set(HashSet::new());
            note.set(None);
        }),
    };
    match state.as_str() {
        "new" | "taken" => form.make(None),
        "edit" => {
            if let AlbumState::Ready(a) = &album
                && let Some(f) = &a.folder
            {
                form.change(a.card.id.clone(), a.card.name.clone(), f);
            }
        }
        _ => {}
    }
    if state == "taken" {
        form.name.set("Club room".into());
        // After the name's own effect, which clears it.
        request_animation_frame(move || form.failed.set(Some("D-409".into())));
    }
    let known =
        serde_json::from_value::<AlbumCard>(serde_json::json!({ "id": "v", "kind": "folder",
        "name": "Visits to companies", "day": "", "pictures": 0, "videos": 0, "sessions": 0 }))
        .ok();
    let offline = state == "offline";
    let nothing = Callback::new(|_| ());
    let page = if inside {
        view! {
            <FolderScreen state=Signal::stored(album) known=Signal::stored(known) phone=phone offline=offline tools=tools form=form
                deleting=deleting thumbs=thumbs on_folder=Callback::new(|_| ()) on_open=Callback::new(|_| ())
                on_retry=nothing on_back=nothing menu_shown=state.starts_with("menu") />
        }
        .into_any()
    } else {
        view! {
            <FoldersScreen state=Signal::stored(folders) phone=phone offline=offline form=form deleting=deleting thumbs=thumbs
                on_folder=Callback::new(|_| ()) on_retry=nothing on_back=nothing />
        }
        .into_any()
    };
    view! { {page}<FolderSheet form=form on_save=Callback::new(move |_| form.open.set(false)) /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn what_is_in_a_folder() {
        let en = |f, p, v, page| plain(what(Lang::En, f, p, v, page));
        assert_eq!(en(3, 140, 0, false), "3 folders, 140 pictures");
        assert_eq!(en(3, 140, 0, true), "3 folders and 140 pictures");
        assert_eq!(en(3, 140, 4, true), "3 folders, 140 pictures and 4 videos");
        assert_eq!(en(1, 0, 0, true), "1 folder");
        assert_eq!(en(0, 62, 0, false), "62 pictures");
        assert_eq!(en(0, 0, 0, false), "");
        assert_eq!(plain(what(Lang::Ar, 3, 140, 0, true)), "3 مجلدات و140 صورة");
    }

    #[test]
    fn who_it_is_about() {
        let en = |names: &[&str]| with_people(Lang::En, names).map(plain);
        assert_eq!(en(&[]), None);
        assert_eq!(en(&["Nour"]).as_deref(), Some("With Nour"));
        assert_eq!(
            en(&["Nour", "Rania"]).as_deref(),
            Some("With Nour and Rania")
        );
        assert_eq!(
            en(&["Nour", "Rania", "Lina"]).as_deref(),
            Some("With Nour, Rania and Lina")
        );
        assert_eq!(
            en(&["Nour", "Rania", "Lina", "Sara"]).as_deref(),
            Some("With Nour, Rania and 2 others")
        );
    }
}
