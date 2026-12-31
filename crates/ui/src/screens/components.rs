//! P9.11 Public components (section 340:42087): what the club has for members' projects, in a
//! grid or a list (340:42088, phone 340:44943), and how logistics changes it (340:43047): what
//! is shown, its name and a note for the public, and one the club doesn't have.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::components::{Component, Components, Saying};
use wameedh_supa::people::Catalogue;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption, Sheet,
    SkeletonRow, StateBlock, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::audience::{AudienceEditor, AudiencePane, OnlySee};
use crate::screens::logistics_form::{photo_refused, tidy};
use crate::screens::logistics_inventory::{offline_line, one_piece, with_n};
use crate::screens::logistics_notice::{NoticeLine, Said};
use crate::screens::logistics_photo::{ItemPhoto, KINDS, check};
use crate::screens::media::Thumbs;
use crate::screens::workshop_editor::AudienceForm;
use crate::shared::load::{Load, load_error};

pub type ComponentsState = Load<Components>;

/// What the database keeps of each.
const NAME_MAX: usize = 120;
const NOTE_MAX: usize = 300;

/// A photo of one the club doesn't have; an item's is changed in the inventory.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Pick {
    #[default]
    None,
    /// The one it has.
    Old(String),
    /// Chosen here and sent when it is saved: its name, and its picture when this device
    /// can draw it.
    New(String, Option<String>),
}

/// The window over the list: one component, or a new one.
#[derive(Clone, Copy)]
pub struct ComponentForm {
    pub open: RwSignal<bool>,
    /// The one being changed; none while adding.
    pub of: RwSignal<Option<Component>>,
    pub shown: RwSignal<bool>,
    pub name: RwSignal<String>,
    pub note: RwSignal<String>,
    pub category: RwSignal<String>,
    pub photo: RwSignal<Pick>,
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    pub photo_error: RwSignal<Option<String>>,
    pub name_missing: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    /// The code it wasn't saved with.
    pub failed: RwSignal<Option<String>>,
}

impl ComponentForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(None),
            shown: RwSignal::new(true),
            name: RwSignal::new(String::new()),
            note: RwSignal::new(String::new()),
            category: RwSignal::new(String::new()),
            photo: RwSignal::new(Pick::None),
            file: StoredValue::new_local(None),
            photo_error: RwSignal::new(None),
            name_missing: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn start(self, of: Option<Component>) {
        let c = of.clone().unwrap_or_default();
        self.shown.set(!c.hidden);
        self.name.set(c.name);
        self.note.set(c.note.unwrap_or_default());
        self.category.set(c.category.unwrap_or_default());
        self.set_photo(c.photo.map_or(Pick::None, Pick::Old));
        self.file.set_value(None);
        self.photo_error.set(None);
        self.name_missing.set(false);
        self.failed.set(None);
        self.busy.set(false);
        self.of.set(of);
        self.open.set(true);
    }

    /// The picture shown before it is let go.
    pub fn set_photo(self, new: Pick) {
        if let Pick::New(_, Some(old)) = self.photo.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&old);
        }
        self.photo.set(new);
    }

    /// One the club doesn't have: new, or added before.
    fn added(self) -> bool {
        self.of.with(|o| o.as_ref().is_none_or(Component::added))
    }

    /// What is typed; none when a name is missing.
    pub fn says(self) -> Option<Saying> {
        let added = untrack(|| self.added());
        let name = tidy(&self.name.get_untracked());
        if added && name.is_empty() {
            self.name_missing.set(true);
            return None;
        }
        Some(Saying {
            shown: self.shown.get_untracked(),
            name,
            note: self.note.get_untracked().trim().to_string(),
            category: Some(self.category.get_untracked()).filter(|c| added && !c.is_empty()),
        })
    }
}

impl Default for ComponentForm {
    fn default() -> Self {
        Self::new()
    }
}

/// What is typed and picked above the list.
#[derive(Clone, Copy)]
pub struct Look {
    pub words: RwSignal<String>,
    pub category: RwSignal<String>,
    /// The grid (R120), or the list; the device remembers it.
    pub grid: RwSignal<bool>,
}

impl Look {
    pub fn new(grid: bool) -> Self {
        Self {
            words: RwSignal::new(String::new()),
            category: RwSignal::new(String::new()),
            grid: RwSignal::new(grid),
        }
    }
    pub fn clear(self) {
        self.words.set(String::new());
        self.category.set(String::new());
    }
}

/// The ones whose name, item's name or category has every word typed.
fn matching(all: &Components, words: &str, category: &str) -> Vec<Component> {
    use crate::screens::search::plain;
    let words: Vec<String> = words.split_whitespace().map(plain).collect();
    all.components
        .iter()
        .filter(|c| category.is_empty() || c.category.as_deref() == Some(category))
        .filter(|c| {
            let of = all.category_of(c).map_or("", |c| c.name.as_str());
            let own = c.own_name.as_deref().unwrap_or("");
            let text = plain(&format!("{} {own} {of}", c.name));
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .cloned()
        .collect()
}

/// "Microcontrollers. 15 in the club"; while managing, how many isn't the question, and a
/// hidden one says so.
fn under_name(lang: Lang, all: &Components, c: &Component, managing: bool) -> String {
    if c.hidden {
        return t(lang, "cp-hidden", None);
    }
    let of = all.category_of(c).map(|x| x.name.clone());
    let n =
        c.n.filter(|_| !managing)
            .map(|n| with_n(lang, "cp-count", n));
    of.into_iter().chain(n).collect::<Vec<_>>().join(". ")
}

#[derive(Clone, Copy)]
pub struct ComponentsActions {
    /// Opens the managing page from the members'; only shown to who may.
    pub manage: Callback<()>,
    pub edit: Callback<Component>,
    pub add: Callback<()>,
    /// Who sees the list; one component's is in its window.
    pub who: Callback<()>,
    pub undo: Callback<u32>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

#[component]
pub fn ComponentsScreen(
    #[prop(into)] state: Signal<ComponentsState>,
    /// The page where they are hidden, renamed and added.
    managing: bool,
    phone: bool,
    /// On a phone, the tabs show under the page.
    #[prop(optional)]
    tabs: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] read_at: Signal<String>,
    look: Look,
    thumbs: Thumbs,
    said: Signal<Said>,
    actions: ComponentsActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let Look {
        words,
        category,
        grid,
    } = look;
    let shown = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(all) => words.with(|w| category.with(|c| matching(all, w, c))),
            _ => Vec::new(),
        })
    });
    let full = Memo::new(move |_| {
        state.with(|s| matches!(s, Load::Ready(all) if !all.components.is_empty()))
    });
    let loading = Memo::new(move |_| state.with(|s| matches!(s, Load::Loading)));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(all) if all.edits)));

    let switch = move || {
        let other = move || {
            t(
                ui.lang.get(),
                if grid.get() { "inv-list" } else { "inv-grid" },
                None,
            )
        };
        view! {
            <button type="button" class="view view-link t-label lg-layout" on:click=move |_| grid.update(|g| *g = !*g)>{other}</button>
        }
    };
    let categories = Signal::derive(move || {
        let all = SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "inv-all", None),
        };
        state.with(|s| match s {
            // One without components would only show nothing.
            Load::Ready(l) => std::iter::once(all)
                .chain(
                    l.categories
                        .iter()
                        .filter(|c| {
                            l.components
                                .iter()
                                .any(|x| x.category.as_ref() == Some(&c.id))
                        })
                        .map(|c| SelectOption {
                            value: c.id.clone(),
                            label: c.name.clone(),
                        }),
                )
                .collect(),
            _ => vec![all],
        })
    });
    let filters = move || {
        let search = view! { <TextField label=tr("inv-search") value=words kind="search" /> };
        if phone {
            return view! { {search}<div class="cp-switch">{switch()}</div> }.into_any();
        }
        view! {
            <div class="lg-filters cp-filters">
                <div class="cp-search">{search}</div>
                <div class="cp-pick"><Select label=tr("inv-category") options=categories value=category /></div>
                <span class="lg-space"></span>
                {switch()}
            </div>
        }
        .into_any()
    };
    let show_filters = Memo::new(move |_| full.get() || (loading.get() && !phone));

    let one = move |c: Component, as_card: bool| {
        let lang = ui.lang.get();
        let under = state.with_untracked(|s| match s {
            Load::Ready(all) => under_name(lang, all, &c, managing),
            _ => String::new(),
        });
        let class = if as_card {
            "cp-photo-card"
        } else {
            "cp-photo-line"
        };
        let photo = c.photo.clone().map(|p| {
            view! { <ItemPhoto item=c.id.clone() photo=p thumbs=thumbs class=class /> }
        });
        let hidden = c.hidden;
        let inside = view! {
            <span class="cp-photo">{photo}</span>
            <span class="cp-text">
                <span class="t-body-strong lg-name lg-own">{c.name.clone()}</span>
                {(!under.is_empty()).then(|| view! { <span class="t-caption lg-copy lg-own">{under}</span> })}
                {c.note.clone().map(|n| view! { <span class="t-caption lg-copy lg-own cp-note">{n}</span> })}
            </span>
        };
        let class = if as_card { "cp-card" } else { "cp-line" };
        if managing {
            view! {
                <button type="button" class=class class:cp-hidden=hidden disabled=offline
                    on:click=move |_| actions.edit.run(c.clone())>{inside}</button>
            }
            .into_any()
        } else {
            view! { <div class=class role="listitem">{inside}</div> }.into_any()
        }
    };
    let none_shown = move || {
        let lang = ui.lang.get();
        let q = words.with(|w| w.trim().to_string());
        if q.is_empty() || category.with(|c| !c.is_empty()) {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "cp-no-match", None) body=t(lang, "inv-no-match-body", None)
                    action=Box::new(move || view! {
                        <Button label=tr("inv-clear") kind=ButtonKind::Secondary on_click=Callback::new(move |_| look.clear()) />
                    }.into_any()) />
            }
            .into_any();
        }
        let mut a = FluentArgs::new();
        a.set("q", q);
        let body = if managing {
            "cp-spelling"
        } else {
            "cp-nothing-body"
        };
        view! { <StateBlock icon=Icon::Workshop title=t(lang, "cp-nothing", Some(&a)) body=t(lang, body, None) /> }
            .into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        if loading.get() {
            let n = if phone { 8 } else { 10 };
            return view! {
                <div class="lg-loading" aria-busy="true">{(0..n).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any();
        }
        if let Some(code) = state.with(|s| match s {
            Load::Error(c) => Some(c.clone()),
            _ => None,
        }) {
            return load_error(lang, "cp-error-title", one_piece(&code), actions.on_retry);
        }
        if !full.get() {
            let body = if managing {
                "cp-none-manage"
            } else {
                "cp-none-body"
            };
            return view! { <StateBlock icon=Icon::Workshop title=t(lang, "cp-none", None) body=t(lang, body, None) /> }
                .into_any();
        }
        let list = shown.get();
        if list.is_empty() {
            return none_shown();
        }
        let as_cards = grid.get();
        let role = (!managing).then_some("list");
        let all = list.into_iter().map(|c| one(c, as_cards)).collect_view();
        view! { <div class=if as_cards { "cp-cards" } else { "cp-lines" } role=role>{all}</div> }
            .into_any()
    };

    let title = view! {
        <h1 class="t-large-title lg-title">{tr(if managing { "cp-manage-title" } else { "cp-title" })}</h1>
    };
    let back = move || view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back /> };
    let manage = move || {
        (!managing && edits.get()).then(|| {
            view! {
                <Button label=tr("cp-manage") kind=ButtonKind::Quiet on_click=actions.manage />
            }
        })
    };
    let who = move || {
        (managing && edits.get()).then(|| {
            view! { <Button label=tr("aud-see") kind=ButtonKind::Quiet disabled=offline on_click=actions.who /> }
        })
    };
    let add =
        move || {
            (managing && edits.get()).then(|| {
            let kind = if phone { ButtonKind::Secondary } else { ButtonKind::Quiet };
            view! { <Button label=tr("cp-add") kind=kind disabled=offline on_click=actions.add /> }
        })
        };
    let head = if phone {
        view! {
            <nav class="lg-nav">
                {back()}
                <span class="lg-space"></span>
                {manage}
                {who}
            </nav>
            {title}
        }
        .into_any()
    } else {
        view! {
            <header class="cp-top">{managing.then(back)}{title}<span class="lg-space"></span>{manage}{who}{add}</header>
        }
        .into_any()
    };
    let foot = move || {
        edits.get().then(
            || view! { <div class="lg-foot lg-foot-wide" class:lg-foot-tabs=tabs>{add}</div> },
        )
    };
    view! {
        <div class="lg cp" class:lg-phone=phone class:lg-full=phone && !tabs class:lg-with-foot=phone && managing>
            <div class="lg-main">
                {head}
                {(!phone && !managing).then(|| view! { <p class="t-body lg-copy">{tr("cp-says")}</p> })}
                {offline_line(ui, offline, read_at, full.into(), "cp-offline")}
                <NoticeLine said=said on_undo=actions.undo />
                <Show when=move || show_filters.get()>{filters()}</Show>
                {body}
            </div>
            {(phone && managing).then_some(foot)}
        </div>
    }
}

/// Who can see it (1454:208796, phone 1454:209002): the workshop editor's audience, asked for
/// the whole list, or for one component, which can also follow the list.
#[component]
pub fn ComponentsWho(
    /// The component's name; none for the list.
    of: Option<String>,
    audience: AudienceForm,
    #[prop(into)] catalogue: Signal<Catalogue>,
    phone: bool,
    on_back: Callback<()>,
    on_save: Callback<()>,
) -> impl IntoView {
    let pane = AudiencePane {
        on_save,
        saving: audience.saving.into(),
        can_edit: true,
        only_see: Some(if of.is_some() {
            OnlySee::One
        } else {
            OnlySee::List
        }),
    };
    view! {
        <div class="cp-who" class:cp-who-phone=phone>
            <AudienceEditor name=of.unwrap_or_default() rule=audience.rule subjects=audience.subjects
                catalogue=catalogue count=audience.count failed=audience.failed phone=phone on_back=on_back pane=pane />
        </div>
    }
}

/// One component (340:44000): shown or not, what the public calls it, and a note. One the club
/// doesn't have also has its category and its photo, and can be removed.
#[component]
pub fn ComponentWindow(
    form: ComponentForm,
    #[prop(into)] state: Signal<ComponentsState>,
    offline: Signal<bool>,
    thumbs: Thumbs,
    on_save: Callback<()>,
    on_remove: Callback<Component>,
    /// Opens who sees this one; what is typed here waits.
    on_who: Callback<Component>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let phone = !crate::screens::shell::use_pc().get_untracked();
    let added = Memo::new(move |_| form.added());
    let title = Signal::derive(move || {
        form.of.with(|o| match o {
            None => t(ui.lang.get(), "cp-add", None),
            Some(c) => c.own_name.clone().unwrap_or_else(|| c.name.clone()),
        })
    });
    let categories = Signal::derive(move || {
        let none = SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "itf-no-category", None),
        };
        std::iter::once(none)
            .chain(state.with(|s| {
                match s {
                    Load::Ready(l) => l
                        .categories
                        .iter()
                        .map(|c| SelectOption {
                            value: c.id.clone(),
                            label: c.name.clone(),
                        })
                        .collect::<Vec<_>>(),
                    _ => Vec::new(),
                }
            }))
            .collect::<Vec<_>>()
    });
    let name_error = Signal::derive(move || {
        let long = form.name.with(|n| n.trim().chars().count() > NAME_MAX);
        let lang = ui.lang.get();
        if form.name_missing.get() && form.name.with(|n| n.trim().is_empty()) {
            Some(t(lang, "itf-no-name", None))
        } else {
            long.then(|| with_n(lang, "itf-too-long", NAME_MAX as u32))
        }
    });
    let note_error = Signal::derive(move || {
        form.note
            .with(|n| n.trim().chars().count() > NOTE_MAX)
            .then(|| with_n(ui.lang.get(), "itf-too-long", NOTE_MAX as u32))
    });
    let input = NodeRef::<leptos::html::Input>::new();
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // Picking the same file again must count as a change.
        i.set_value("");
        let Some(f) = file else { return };
        if let Some(code) = check(&f.name(), f.size()) {
            form.photo_error.set(Some(photo_refused(
                ui.lang.get_untracked(),
                code,
                f.size() / 1_000_000.0,
            )));
            return;
        }
        form.photo_error.set(None);
        // Most browsers can't draw a HEIC: its name shows.
        let heic = f.name().to_lowercase();
        let draws = !(heic.ends_with(".heic") || heic.ends_with(".heif"));
        let url = draws
            .then(|| web_sys::Url::create_object_url_with_blob(&f).ok())
            .flatten();
        form.set_photo(Pick::New(f.name(), url));
        form.file.set_value(Some(f));
    };
    let choose = Callback::new(move |_| {
        if let Some(i) = input.get_untracked() {
            i.click()
        }
    });
    let photo = move || {
        let picture = match form.photo.get() {
            Pick::None => {
                return view! {
                    <div class="lg-form-photo"><Button label=tr("itf-photo-add") kind=ButtonKind::Secondary disabled=form.busy on_click=choose /></div>
                }
                .into_any();
            }
            Pick::Old(p) => {
                let id = form.of.with_untracked(|o| o.as_ref().map(|c| c.id.clone()));
                view! { <ItemPhoto item=id.unwrap_or_default() photo=p thumbs=thumbs class="lg-photo-form" /> }.into_any()
            }
            Pick::New(_, Some(u)) => view! {
                <span class="lg-photo lg-photo-form" aria-hidden="true"><img src=u alt="" /></span>
            }
            .into_any(),
            Pick::New(name, None) => {
                view! { <p class="t-body lg-own lg-form-file">{name}</p> }.into_any()
            }
        };
        view! {
            <div class="lg-form-photo">
                {picture}
                <div class="lg-form-change">
                    <Button label=tr("itf-photo-change") kind=ButtonKind::Secondary disabled=form.busy on_click=choose />
                    <Button label=tr("itf-photo-remove") kind=ButtonKind::Quiet disabled=form.busy on_click=Callback::new(move |_| {
                        form.photo_error.set(None);
                        form.file.set_value(None);
                        form.set_photo(Pick::None);
                    }) />
                </div>
            </div>
        }
        .into_any()
    };
    let failed = move || {
        form.failed.get().map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", one_piece(&code));
            view! {
                <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "cp-not-saved", Some(&a))}</span>
                </p>
            }
        })
    };
    let wrong = Memo::new(move |_| {
        form.name.with(|n| n.trim().chars().count() > NAME_MAX) || note_error.get().is_some()
    });
    let save_label = Signal::derive(move || {
        let key = if form.of.with(Option::is_none) {
            "cp-add-it"
        } else {
            "itf-save"
        };
        t(ui.lang.get(), key, None)
    });
    let body = move || {
        view! {
            <ListCard>
                <ListRow title=tr("cp-shown") end=RowEnd::Switch(form.shown) />
                {move || form.of.get().map(|c| {
                    let own = if c.who.is_some() { "cp-own-choice" } else { "aud-like-list" };
                    view! {
                        <ListRow title=tr("aud-see") caption=tr(own) end=RowEnd::Chevron
                            on_click=Callback::new(move |_| if !offline.get_untracked() && !form.busy.get_untracked() { on_who.run(c.clone()) }) />
                    }
                })}
            </ListCard>
            {move || if added.get() {
                view! {
                    <TextField label=tr("itf-name") value=form.name error=name_error />
                    <Select label=tr("inv-category") options=categories value=form.category />
                }.into_any()
            } else {
                view! { <TextField label=tr("cp-name") value=form.name error=name_error /> }.into_any()
            }}
            <TextArea label=tr("cp-note") value=form.note error=note_error />
            {move || added.get().then(|| view! {
                {photo}
                {move || form.photo_error.get().map(|e| view! {
                    <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{e}</span>
                    </p>
                })}
            })}
            {failed}
        }
    };
    let remove = move || {
        form.of.get().filter(Component::added).map(|c| view! {
            <Button label=tr("itf-photo-remove") kind=ButtonKind::Destructive disabled=Signal::derive(move || offline.get() || form.busy.get())
                on_click=Callback::new(move |_| on_remove.run(c.clone())) />
        })
    };
    let actions = move || {
        view! {
            {remove}
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| form.open.set(false)) />
            <Button label=save_label busy=form.busy disabled=Signal::derive(move || offline.get() || wrong.get()) on_click=on_save />
        }
        .into_any()
    };
    view! {
        <input type="file" accept=KINDS hidden node_ref=input on:change=on_pick />
        <Sheet open=form.open title=title form=true wide=!phone actions=Box::new(actions)>
            <div class="lg-form">{body()}</div>
        </Sheet>
    }
}

/// Debug pages: `#pc-*`, with Figma's ten components (P9.11) and the design's stand-in photos.
#[cfg(debug_assertions)]
#[component]
pub fn ComponentsPreview(state: String) -> impl IntoView {
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    use wameedh_supa::components::Category;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let managing = matches!(
        state.as_str(),
        "manage"
            | "managelist"
            | "one"
            | "add"
            | "added"
            | "noname"
            | "notsaved"
            | "removed"
            | "manageoffline"
            | "managenone"
            | "who"
            | "whoone"
    );
    let inv = sample::inventory(lang, "full");
    let mut all = Components {
        who: None,
        edits: managing || state == "counts",
        categories: inv
            .categories
            .iter()
            .map(|c| Category {
                id: c.id.clone(),
                name: c.name.clone(),
            })
            .collect(),
        components: inv
            .items
            .iter()
            .filter(|i| i.photo.is_some())
            .map(|i| Component {
                id: i.id.clone(),
                name: i.name.clone(),
                category: i.category.clone(),
                photo: i.photo.clone(),
                n: (state == "counts").then_some(i.total),
                own_name: managing.then(|| i.name.clone()),
                ..Default::default()
            })
            .collect(),
    };
    let blue = all.components.iter().position(|c| c.id == "MCU-003");
    if let Some(c) = blue.filter(|_| managing).map(|i| &mut all.components[i]) {
        c.hidden = true;
    }
    let pi = Component {
        id: "pi".into(),
        name: "Raspberry Pi 4".into(),
        category: Some("MCU".into()),
        note: Some(say(
            "For projects that need Linux. Tell logistics two weeks before.",
            "Pour les projets qui demandent Linux. Préviens la logistique deux semaines avant.",
            "للمشاريع التي تحتاج Linux. أخبر اللوجستيك قبل أسبوعين.",
        )),
        ..Default::default()
    };
    if matches!(state.as_str(), "note" | "added" | "manage" | "managelist") {
        all.components.push(pi.clone());
    }
    if matches!(state.as_str(), "none" | "managenone") {
        all.components.clear();
    }
    let st = RwSignal::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(all),
    });
    let look = Look::new(!matches!(state.as_str(), "list" | "managelist"));
    match state.as_str() {
        "nothing" => look.words.set("raspberry".into()),
        "nomatch" => {
            look.words.set("raspberry".into());
            look.category.set("SEN".into());
        }
        _ => {}
    }
    let form = ComponentForm::new();
    match state.as_str() {
        "one" | "notsaved" => {
            form.start(st.with_untracked(|s| match s {
                Load::Ready(l) => l.get("MCU-003").cloned(),
                _ => None,
            }));
            form.failed
                .set((state == "notsaved").then(|| "D-503".into()));
        }
        "add" => {
            form.start(None);
            form.name.set("Raspberry Pi 4".into());
            form.category.set("MCU".into());
        }
        "added" => form.start(Some(pi)),
        "noname" => {
            form.start(None);
            form.name_missing.set(true);
        }
        _ => {}
    }
    let said: Said = (state == "removed").then(|| {
        (
            Notice::Removed {
                name: "Raspberry Pi 4".into(),
            },
            Some(1),
        )
    });
    let nothing = Callback::new(|_: ()| ());
    let actions = ComponentsActions {
        manage: nothing,
        edit: Callback::new(move |c| form.start(Some(c))),
        add: Callback::new(move |_| form.start(None)),
        who: nothing,
        undo: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = Signal::stored(state.ends_with("offline"));
    let thumbs = sample::thumbs();
    // Who sees them: whoever was accepted in a workshop, or for one, like the list.
    let who = matches!(state.as_str(), "who" | "whoone").then(|| {
        use wameedh_supa::audience::{AudienceCount, AudienceRule, Condition};
        let audience = AudienceForm::new();
        let (subjects, ..) = crate::screens::audience::sample(false);
        audience.subjects.set(subjects);
        let mut rule = AudienceRule::default();
        if state == "who" {
            rule.see.mode = "conditions".into();
            rule.see.groups = vec![vec![Condition {
                on: "workshop".into(),
                op: "one_of".into(),
                value: serde_json::json!(["any"]),
                ..Default::default()
            }]];
            audience.count.set(Some(AudienceCount {
                see: 74,
                apply: 74,
                worst: None,
            }));
        } else {
            rule.see.mode = "same".into();
        }
        audience.rule.set(rule);
        (
            audience,
            (state == "whoone").then(|| "Blue Pill STM32F103C8T6".to_string()),
        )
    });
    let screen = move |phone: bool| {
        if let Some((audience, of)) = who.clone() {
            return view! {
                <ComponentsWho of=of audience=audience catalogue=Catalogue::default() phone=phone
                    on_back=nothing on_save=nothing />
            }
            .into_any();
        }
        view! {
            <ComponentsScreen state=st managing=managing phone=phone tabs=managing offline=offline
                read_at=Signal::stored("10:42".to_string()) look=look thumbs=thumbs said=Signal::stored(said.clone()) actions=actions />
            {managing.then(|| view! {
                <ComponentWindow form=form state=st offline=offline thumbs=thumbs
                    on_save=Callback::new(move |_| { form.says(); }) on_remove=Callback::new(|_| ()) on_who=Callback::new(|_| ()) />
            })}
        }
        .into_any()
    };
    let screen = StoredValue::new(screen);
    let screen = move |phone: bool| screen.with_value(|f| f(phone));
    if managing {
        sample::shell(screen).into_any()
    } else {
        sample::full_in("club", screen).into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::components::Category;

    fn all() -> Components {
        let one = |id: &str, name: &str, own: Option<&str>, category: Option<&str>| Component {
            id: id.into(),
            name: name.into(),
            own_name: own.map(str::to_string),
            category: category.map(str::to_string),
            ..Default::default()
        };
        Components {
            who: None,
            edits: true,
            categories: vec![Category {
                id: "m".into(),
                name: "Motors".into(),
            }],
            components: vec![
                one("1", "Small servo", Some("SG90"), Some("m")),
                one("2", "ESP32", Some("ESP32"), None),
            ],
        }
    }

    #[test]
    fn found_by_name_category_or_the_items_own_name() {
        let ids = |w: &str, c: &str| {
            matching(&all(), w, c)
                .into_iter()
                .map(|c| c.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("", ""), ["1", "2"]);
        assert_eq!(ids("SERVO motor", ""), ["1"]);
        assert_eq!(ids("sg90", ""), ["1"]);
        assert_eq!(ids("", "m"), ["1"]);
        assert!(ids("raspberry", "").is_empty());
    }

    #[test]
    fn how_many_only_when_it_is_told() {
        let all = all();
        let mut c = all.components[0].clone();
        assert_eq!(under_name(Lang::En, &all, &c, false), "Motors");
        c.n = Some(15);
        assert_eq!(
            under_name(Lang::En, &all, &c, false),
            "Motors. \u{2068}15\u{2069} in the club"
        );
        assert_eq!(under_name(Lang::En, &all, &c, true), "Motors");
        c.category = None;
        assert_eq!(
            under_name(Lang::En, &all, &c, false),
            "\u{2068}15\u{2069} in the club"
        );
        c.hidden = true;
        assert_eq!(
            under_name(Lang::En, &all, &c, false),
            "Hidden from the public list"
        );
    }
}
