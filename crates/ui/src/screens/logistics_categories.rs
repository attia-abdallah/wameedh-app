//! P9.08 Categories (section 339:43929, PC 339:43930, phone 339:47031): the groups the items
//! are in, the fullest first. On PC one is added or renamed in the list itself (339:45985,
//! 339:44440); on a phone in a sheet. Merge moves its items into another (339:44953); an
//! empty one is removed. Both can be undone for 6 seconds.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::logistics::{Category, Inventory, NotSaved, Taken};

use super::logistics_form::tidy;
use super::logistics_inventory::{
    InventoryState, InventoryTools, LogisticsTab, offline_line, one_piece, tabs, with_n,
};
use super::logistics_notice::{NoticeLine, Said};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption, Sheet,
    SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::shared::load::load_error;

/// The category being added or renamed. Kept by the section: it closes when it is saved.
#[derive(Clone, Copy)]
pub struct CategoryForm {
    /// None: closed; `Some(None)`: a new one.
    pub of: RwSignal<Option<Option<Category>>>,
    pub name: RwSignal<String>,
    pub code: RwSignal<String>,
    pub tried: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub refused: RwSignal<Option<NotSaved>>,
}

impl CategoryForm {
    pub fn new() -> Self {
        Self {
            of: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            code: RwSignal::new(String::new()),
            tried: RwSignal::new(false),
            busy: RwSignal::new(false),
            refused: RwSignal::new(None),
        }
    }

    pub fn open(&self, of: Option<Category>) {
        self.name
            .set(of.as_ref().map_or(String::new(), |c| c.name.clone()));
        self.code
            .set(of.as_ref().map_or(String::new(), |c| c.code.clone()));
        self.tried.set(false);
        self.busy.set(false);
        self.refused.set(None);
        self.of.set(Some(of));
    }

    pub fn problems(&self, inv: &Inventory) -> Problems {
        let id = self
            .of
            .with(|o| o.as_ref().and_then(|c| c.as_ref().map(|c| c.id.clone())));
        let mut p = problems(inv, id.as_deref(), &self.name.get(), &self.code.get());
        self.refused.with(|r| match r {
            Some(NotSaved::Name(t))
                if tidy(&self.name.get()).to_lowercase() == t.name.to_lowercase() =>
            {
                p.name = Some(Why::Taken(t.clone()));
            }
            Some(NotSaved::Code(t))
                if self.code.with(|c| c.trim().eq_ignore_ascii_case(&t.code)) =>
            {
                p.code = Some(Why::Taken(t.clone()));
            }
            _ => {}
        });
        p
    }
}

impl Default for CategoryForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Why {
    Missing,
    TooLong,
    NotLetters,
    Taken(Taken),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Problems {
    name: Option<Why>,
    code: Option<Why>,
}

impl Problems {
    pub fn any(&self) -> bool {
        self.name.is_some() || self.code.is_some()
    }
}

fn problems(inv: &Inventory, id: Option<&str>, name: &str, code: &str) -> Problems {
    let (name, code) = (tidy(name), code.trim().to_uppercase());
    let taken = |c: &Category| {
        Why::Taken(Taken {
            id: c.id.clone(),
            name: c.name.clone(),
            code: c.code.clone(),
        })
    };
    let others = || inv.categories.iter().filter(|c| Some(c.id.as_str()) != id);
    Problems {
        name: if name.is_empty() {
            Some(Why::Missing)
        } else if name.chars().count() > 60 {
            Some(Why::TooLong)
        } else {
            others()
                .find(|c| c.name.to_lowercase() == name.to_lowercase())
                .map(taken)
        },
        code: if !(2..=4).contains(&code.len())
            || !code.bytes().all(|b| b.is_ascii_alphanumeric())
            || !code.bytes().any(|b| b.is_ascii_alphabetic())
        {
            Some(Why::NotLetters)
        } else {
            others().find(|c| c.code == code).map(taken)
        },
    }
}

fn say(lang: Lang, why: &Why, of_code: bool) -> String {
    match why {
        Why::Missing => t(lang, "cat-no-name", None),
        Why::TooLong => with_n(lang, "itf-too-long", 60),
        Why::NotLetters => t(lang, "cat-code-wrong", None),
        Why::Taken(x) => {
            let mut a = FluentArgs::new();
            a.set("name", x.name.clone());
            a.set("code", x.code.clone());
            let key = if of_code {
                "cat-code-taken"
            } else {
                "cat-name-taken"
            };
            t(lang, key, Some(&a))
        }
    }
}

/// The fullest first, then by name, each with how many items it has.
fn sorted(inv: &Inventory) -> Vec<(Category, u32)> {
    let mut l: Vec<_> = inv
        .categories
        .iter()
        .map(|c| (c.clone(), inv.count_in(&c.id)))
        .collect();
    l.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.name.cmp(&b.0.name)));
    l
}

#[derive(Clone, Copy)]
pub struct CategoryActions {
    pub save: Callback<()>,
    /// Its id, and the one its items go to.
    pub merge: Callback<(String, String)>,
    pub remove: Callback<String>,
    pub undo: Callback<u32>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

#[component]
pub fn CategoriesScreen(
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] read_at: Signal<String>,
    said: Signal<Said>,
    tools: InventoryTools,
    form: CategoryForm,
    actions: CategoryActions,
    /// The debug pages: "merge" or "options" opens that on the category named after it.
    #[prop(optional)]
    start: (&'static str, &'static str),
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => sorted(inv),
            _ => vec![],
        })
    });
    let edits =
        Memo::new(move |_| state.with(|s| !matches!(s, InventoryState::Ready(i) if !i.edits)));
    let full = Memo::new(move |_| all.with(|l| !l.is_empty()));
    let editing = Memo::new(move |_| {
        form.of
            .with(|o| o.as_ref().map(|c| c.as_ref().map(|c| c.id.clone())))
    });
    let start_of = |what: &str| (start.0 == what).then(|| start.1.to_string());
    // The one being merged, and on a phone the one whose options are open.
    let merging = RwSignal::new(start_of("merge"));
    let options = RwSignal::new(start_of("options"));
    let find = move |id: &str| all.with(|l| l.iter().find(|(c, _)| c.id == id).cloned());

    let add = Callback::new(move |_| form.open(None));
    let inputs = move |new: bool| {
        let wrong = Memo::new(move |_| {
            state.with(|s| match s {
                InventoryState::Ready(inv) => form.problems(inv),
                _ => Problems::default(),
            })
        });
        let shown = move |of: fn(&Problems) -> &Option<Why>, of_code: bool| {
            Signal::derive(move || {
                wrong.with(|p| {
                    of(p)
                        .as_ref()
                        .filter(|_| form.tried.get())
                        .map(|w| say(ui.lang.get(), w, of_code))
                })
            })
        };
        let name = if new { "cat-new" } else { "cat-name" };
        view! {
            <div class="lg-cat-name"><TextField label=tr(name) value=form.name error=shown(|p| &p.name, false) autocomplete="off" /></div>
            <div class="lg-cat-code"><TextField label=tr("inv-code") value=form.code error=shown(|p| &p.code, true) autocomplete="off" /></div>
        }
    };
    let not_saved = move || {
        let code = form.refused.with(|r| match r {
            Some(NotSaved::Error(c)) => Some(c.as_str().to_string()),
            _ => None,
        })?;
        let mut a = FluentArgs::new();
        a.set("code", one_piece(&code));
        Some(view! {
            <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), "itf-failed", Some(&a))}</span>
            </p>
        })
    };
    let busy = Signal::derive(move || form.busy.get());
    let save = move |new: bool| {
        view! { <Button label=tr(if new { "itf-add" } else { "itf-save" }) busy=busy disabled=offline on_click=actions.save /> }
    };
    // PC: in the list itself.
    let line = move |new: bool| {
        view! {
            <form class="lg-cat-form" class:lg-cat-new=new
                on:submit=move |ev| { ev.prevent_default(); actions.save.run(()) }
                on:keydown=move |ev| if ev.key() == "Escape" { ev.stop_propagation(); form.of.set(None) }>
                {not_saved}
                <div class="lg-cat-fields">
                    {inputs(new)}
                    <div class="lg-cat-buttons">
                        {save(new)}
                        <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| form.of.set(None)) />
                    </div>
                </div>
            </form>
        }
    };
    let count = move |lang: Lang, n: u32| {
        if n == 0 {
            t(lang, "cat-empty", None)
        } else {
            with_n(lang, "inv-count", n)
        }
    };
    let rename = move |c: Category| {
        options.set(None);
        form.open(Some(c));
    };
    let list = move || {
        let lang = ui.lang.get();
        let changes = edits.get();
        if phone {
            let rows = all.get().into_iter().map(|(c, n)| {
                let id = c.id.clone();
                let end = if changes && !offline.get() { RowEnd::Chevron } else { RowEnd::Nothing };
                match matches!(end, RowEnd::Chevron) {
                    true => view! {
                        <ListRow title=Signal::stored(c.name) caption=Signal::stored(count(lang, n)) end=end
                            on_click=Callback::new(move |_| options.set(Some(id.clone()))) />
                    }.into_any(),
                    false => view! { <ListRow title=Signal::stored(c.name) caption=Signal::stored(count(lang, n)) end=end /> }.into_any(),
                }
            }).collect_view();
            return view! { <ListCard>{rows}</ListCard> }.into_any();
        }
        let alone = all.with(|l| l.len() < 2);
        let rows = all.get().into_iter().map(|(c, n)| {
            if editing.get() == Some(Some(c.id.clone())) {
                return view! { <li class="lg-cat-open">{line(false)}</li> }.into_any();
            }
            let words = |key: &str| {
                let mut a = FluentArgs::new();
                a.set("name", c.name.clone());
                t(lang, key, Some(&a))
            };
            // Each button says which one it is for, to a screen reader.
            let (renames, merges) = (words("cat-rename-name"), words("cat-merge-name"));
            let (id, id2) = (c.id.clone(), c.id.clone());
            let of = c.clone();
            view! {
                <li class="lg-cat">
                    <span class="lg-code lg-cat-letters">{c.code.clone()}</span>
                    <span class="t-body lg-cat-title lg-own">{c.name.clone()}</span>
                    <span class="t-body lg-copy">{count(lang, n)}</span>
                    {changes.then(|| view! {
                        <span role="group" aria-label=renames>
                            <Button label=tr("cat-rename") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |_| rename(of.clone())) />
                        </span>
                        {if n == 0 {
                            view! { <Button label=tr("cat-remove") kind=ButtonKind::Quiet disabled=offline
                                on_click=Callback::new(move |_| actions.remove.run(id.clone())) /> }.into_any()
                        } else {
                            view! {
                                <span role="group" aria-label=merges>
                                    <Button label=tr("cat-merge") kind=ButtonKind::Quiet disabled=Signal::derive(move || alone || offline.get())
                                        on_click=Callback::new(move |_| merging.set(Some(id2.clone()))) />
                                </span>
                            }.into_any()
                        }}
                    })}
                </li>
            }.into_any()
        }).collect_view();
        view! { <ul class="lg-cats">{rows}</ul> }.into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.with(|s| match s {
            InventoryState::Loading => Some(Ok(())),
            InventoryState::Error(c) => Some(Err(c.clone())),
            InventoryState::Ready(_) => None,
        }) {
            Some(Ok(())) => view! {
                <div class="lg-loading" aria-busy="true">{(0..8).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            Some(Err(code)) => load_error(lang, "inv-error-title", one_piece(&code), actions.on_retry),
            None if !full.get() && editing.get().is_none() => {
                let body = if edits.get() { "cat-none-body" } else { "cat-none-here" };
                view! { <StateBlock icon=Icon::Workshop title=t(lang, "cat-none", None) body=t(lang, body, None) /> }.into_any()
            }
            None => list(),
        }
    };
    let new_line = move || (!phone && editing.get() == Some(None)).then(|| line(true));
    let out = Signal::derive(move || {
        state.with(|s| {
            matches!(s, InventoryState::Ready(_))
                .then(|| match s {
                    InventoryState::Ready(i) => i.out,
                    _ => 0,
                })
                .unwrap_or(0)
        })
    });
    let views = move || {
        tabs(
            ui.lang.get(),
            out.get(),
            phone,
            LogisticsTab::Categories,
            tools,
        )
    };
    let title = view! { <h1 class="t-large-title lg-title">{tr("inv-logistics")}</h1> };
    // One blue action: Add or Save, while a line is open (R144).
    let add_button = move || {
        edits.get().then(|| {
            let kind = if !phone && editing.with(Option::is_some) {
                ButtonKind::Secondary
            } else {
                ButtonKind::Primary
            };
            view! { <Button label=tr("cat-add") kind=kind disabled=offline on_click=add /> }
        })
    };
    let head = if phone {
        view! {
            <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back /></nav>
            {title}
            {views}
        }
        .into_any()
    } else {
        view! { <header class="lg-top">{title}{views}<span class="lg-space"></span>{add_button}</header> }
            .into_any()
    };
    let sheets = phone.then(|| {
        view! { <PhoneSheets form=form options=options merging=merging find=Callback::new(move |id: String| find(&id))
            alone=Signal::derive(move || all.with(|l| l.len() < 2))
            inputs=Callback::new(move |new| view! { {not_saved}{inputs(new)} }.into_any())
            save=Callback::new(move |new| save(new).into_any())
            on_remove=actions.remove on_rename=Callback::new(rename) /> }
    });
    view! {
        <div class="lg" class:lg-phone=phone class:lg-with-foot=phone>
            <div class="lg-main">
                {head}
                {offline_line(ui, offline, read_at, full.into(), "cat-offline")}
                <NoticeLine said=said on_undo=actions.undo />
                {new_line}
                {body}
            </div>
            {phone.then_some(move || edits.get().then(|| view! { <div class="lg-foot lg-foot-wide lg-foot-tabs">{add_button}</div> }))}
        </div>
        {sheets}
        <MergeSheet all=all.into() merging=merging on_merge=actions.merge />
    }
}

/// Phone: a category's options, then adding or renaming one, each in a sheet.
#[component]
fn PhoneSheets(
    form: CategoryForm,
    options: RwSignal<Option<String>>,
    merging: RwSignal<Option<String>>,
    find: Callback<String, Option<(Category, u32)>>,
    /// There is no other to merge into.
    alone: Signal<bool>,
    inputs: Callback<bool, AnyView>,
    save: Callback<bool, AnyView>,
    on_remove: Callback<String>,
    on_rename: Callback<Category>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let menu = RwSignal::new(false);
    // The last one opened: its name stays while the sheet closes.
    let of = RwSignal::new(None::<(Category, u32)>);
    Effect::new(move |_| match options.get() {
        Some(id) => {
            of.set(untrack(|| find.run(id)));
            menu.set(true);
        }
        None => menu.set(false),
    });
    Effect::new(move |_| {
        if !menu.get() && options.with_untracked(Option::is_some) {
            options.set(None);
        }
    });
    let editing = RwSignal::new(false);
    let is_new = RwSignal::new(true);
    let renamed = RwSignal::new(String::new());
    Effect::new(move |_| {
        let now = form.of.get();
        editing.set(now.is_some());
        if let Some(c) = now {
            is_new.set(c.is_none());
            // Its name stays too.
            if let Some(c) = c {
                renamed.set(c.name);
            }
        }
    });
    Effect::new(move |_| {
        if !editing.get() && form.of.with_untracked(Option::is_some) {
            form.of.set(None);
        }
    });
    let of_name = Signal::derive(move || {
        of.with(|o| o.as_ref().map(|(c, _)| c.name.clone()).unwrap_or_default())
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if is_new.get() {
            t(lang, "cat-add", None)
        } else {
            let mut a = FluentArgs::new();
            a.set("name", renamed.get());
            t(lang, "cat-rename-name", Some(&a))
        }
    });
    let rows = move || {
        let (c, n) = of.get()?;
        let id = c.id.clone();
        let id2 = c.id.clone();
        Some(view! {
            <ListCard>
                <ListRow title=tr("cat-rename") end=RowEnd::Chevron on_click=Callback::new(move |_| { menu.set(false); on_rename.run(c.clone()) }) />
                {if n == 0 {
                    view! { <ListRow title=tr("cat-remove") end=RowEnd::Nothing on_click=Callback::new(move |_| { menu.set(false); on_remove.run(id.clone()) }) /> }.into_any()
                } else if alone.get_untracked() {
                    ().into_any()
                } else {
                    view! { <ListRow title=tr("cat-merge") end=RowEnd::Chevron on_click=Callback::new(move |_| { menu.set(false); merging.set(Some(id2.clone())) }) /> }.into_any()
                }}
            </ListCard>
        })
    };
    view! {
        <Sheet open=menu title=of_name form=true>{rows}</Sheet>
        <Sheet open=editing title=title form=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| editing.set(false)) />
                {move || save.run(is_new.get())}
            }.into_any())>
            {move || inputs.run(false)}
        </Sheet>
    }
}

/// Merge (339:44953): where its items go, and that it goes away.
#[component]
fn MergeSheet(
    all: Signal<Vec<(Category, u32)>>,
    merging: RwSignal<Option<String>>,
    on_merge: Callback<(String, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    let into = RwSignal::new(String::new());
    let of = RwSignal::new(None::<(Category, u32)>);
    let others = move |id: &str| {
        all.with(|l| {
            let mut l: Vec<_> = l
                .iter()
                .filter(|(c, _)| c.id != id)
                .map(|(c, _)| c.clone())
                .collect();
            l.sort_by(|a, b| a.name.cmp(&b.name));
            l
        })
    };
    Effect::new(move |_| match merging.get() {
        Some(id) => untrack(|| {
            into.set(others(&id).first().map_or(String::new(), |c| c.id.clone()));
            of.set(all.with(|l| l.iter().find(|(c, _)| c.id == id).cloned()));
            open.set(true);
        }),
        None => open.set(false),
    });
    Effect::new(move |_| {
        if !open.get() && merging.with_untracked(Option::is_some) {
            merging.set(None);
        }
    });
    let options = Signal::derive(move || {
        let id = of.with(|o| o.as_ref().map(|(c, _)| c.id.clone()).unwrap_or_default());
        others(&id)
            .into_iter()
            .map(|c| SelectOption {
                value: c.id,
                label: c.name,
            })
            .collect::<Vec<_>>()
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "name",
            of.with(|o| o.as_ref().map(|(c, _)| c.name.clone()).unwrap_or_default()),
        );
        t(ui.lang.get(), "cat-merge-name", Some(&a))
    });
    let words = move || {
        let (c, n) = of.get()?;
        let to = options.with(|l| {
            l.iter()
                .find(|o| into.with(|i| *i == o.value))
                .map(|o| o.label.clone())
        })?;
        let mut a = FluentArgs::new();
        a.set("name", c.name);
        a.set("n", n);
        a.set("into", to);
        Some(view! { <p class="t-body lg-ink">{t(ui.lang.get(), "cat-merge-body", Some(&a))}</p> })
    };
    let go = Callback::new(move |_| {
        let id = of.with_untracked(|o| o.as_ref().map(|(c, _)| c.id.clone()));
        let to = into.get_untracked();
        open.set(false);
        if let Some(id) = id.filter(|_| !to.is_empty()) {
            on_merge.run((id, to));
        }
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("cat-merge") on_click=go />
            }.into_any())>
            <Select label=tr("cat-into") options=options value=into />
            {words}
        </Sheet>
    }
}

/// Debug pages: `#cat-*`, with Figma's categories.
#[cfg(debug_assertions)]
#[component]
pub fn CategoriesPreview(state: String) -> impl IntoView {
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut inv = sample::categories(lang);
    let form = CategoryForm::new();
    let named =
        |inv: &Inventory, code: &str| inv.categories.iter().find(|c| c.code == code).cloned();
    let mut said = None;
    match state.as_str() {
        "rename" => {
            form.open(named(&inv, "OTH"));
            if let Some(c) = named(&inv, "TLS") {
                form.name.set(c.name);
                form.code.set(c.code);
            }
        }
        "add" | "nametaken" | "codetaken" | "notsaved" | "noname" => {
            form.open(None);
            let (name, code) = match state.as_str() {
                "nametaken" => (
                    named(&inv, "PWR")
                        .map(|c| c.name.to_lowercase())
                        .unwrap_or_default(),
                    "POW",
                ),
                "noname" => (String::new(), ""),
                "codetaken" => (sample::printing(lang), "PWR"),
                _ => (sample::printing(lang), "3DP"),
            };
            form.name.set(name);
            form.code.set(code.into());
            form.tried.set(state != "add");
            if state == "notsaved" {
                form.refused.set(Some(NotSaved::Error(ErrorCode::D500)));
            }
        }
        "merged" => {
            let into = named(&inv, "COM").map(|c| c.name).unwrap_or_default();
            for i in &mut inv.items {
                if i.category.as_deref() == Some("CNV") {
                    i.category = Some("COM".into());
                }
            }
            inv.categories.retain(|c| c.id != "CNV");
            said = Some((Notice::Merged { into, n: 8 }, Some(1)));
        }
        "notmerged" => {
            let name = named(&inv, "CNV").map(|c| c.name).unwrap_or_default();
            said = Some((
                Notice::NotMerged {
                    name,
                    code: "D-500".into(),
                },
                None,
            ));
        }
        "empty" => {
            inv.items.retain(|i| i.category.as_deref() != Some("INP"));
            // Figma draws these ten rows.
            inv.categories.retain(|c| c.code != "TLS");
        }
        "none" => {
            inv.categories.clear();
            inv.items.clear();
        }
        "view" => inv.edits = false,
        _ => {}
    }
    let start = match state.as_str() {
        "merge" => ("merge", "CNV"),
        "options" => ("options", "CNV"),
        _ => ("", ""),
    };
    let st = match state.as_str() {
        "loading" => InventoryState::Loading,
        "error" => InventoryState::Error("D-503".into()),
        _ => InventoryState::Ready(inv),
    };
    let nothing = Callback::new(|_: ()| ());
    let live = matches!(state.as_str(), "live" | "view");
    let tools = InventoryTools {
        inventory: Some(nothing),
        loans: (!live).then_some(nothing),
        categories: Some(nothing),
        ..Default::default()
    };
    let actions = CategoryActions {
        save: Callback::new(move |_| form.tried.set(true)),
        merge: Callback::new(|_| ()),
        remove: Callback::new(|_| ()),
        undo: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = state == "offline";
    let (st, said) = (StoredValue::new(st), StoredValue::new(said));
    sample::shell(move |phone| {
        view! {
            <CategoriesScreen state=Signal::stored(st.get_value()) phone=phone offline=Signal::stored(offline)
                read_at=Signal::stored("10:42".to_string()) said=Signal::stored(said.get_value()) tools=tools
                form=form actions=actions start=start />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::Item;

    fn inventory() -> Inventory {
        let c = |code: &str, name: &str| Category {
            id: code.into(),
            code: code.into(),
            name: name.into(),
        };
        let of = |c: &str| Item {
            category: Some(c.into()),
            ..Default::default()
        };
        Inventory {
            categories: vec![c("INP", "Input"), c("PWR", "Power"), c("DSP", "Display")],
            items: vec![of("PWR"), of("PWR"), of("DSP")],
            ..Default::default()
        }
    }

    #[test]
    fn the_fullest_come_first() {
        let l = sorted(&inventory());
        let l: Vec<_> = l.iter().map(|(c, n)| (c.code.as_str(), *n)).collect();
        assert_eq!(l, [("PWR", 2), ("DSP", 1), ("INP", 0)]);
    }

    #[test]
    fn a_name_and_letters_of_its_own() {
        let inv = inventory();
        assert!(!problems(&inv, None, "3D printing", "3dp").any());
        assert!(
            matches!(problems(&inv, None, "power", "POW").name, Some(Why::Taken(t)) if t.code == "PWR")
        );
        assert!(
            matches!(problems(&inv, None, "3D", "pwr").code, Some(Why::Taken(t)) if t.name == "Power")
        );
        assert!(
            !problems(&inv, Some("PWR"), "Power supply", "PWR").any(),
            "its own"
        );
        assert_eq!(problems(&inv, None, " ", "P").name, Some(Why::Missing));
        for no in ["P", "POWER", "12", "P-W", "ÉLE", ""] {
            assert_eq!(
                problems(&inv, None, "X", no).code,
                Some(Why::NotLetters),
                "{no}"
            );
        }
    }
}
