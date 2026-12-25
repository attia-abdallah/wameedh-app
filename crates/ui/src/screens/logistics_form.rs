//! P9.03 New or edit item (section 339:36820): a dialog on PC (339:36821), its own page on a
//! phone (339:43822). Only the name is required (R78); the code follows the category (R114)
//! until someone types another. A code that is another item's adds to that one (R131,
//! 355:73483). The photo is sent at once and becomes the item's when it is saved.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wameedh_core::Lang;
use wameedh_supa::logistics::{Field, Inventory, Item, NotSaved, Taken};

use super::logistics_categories::{CategoryFields, CategoryForm};
use super::logistics_inventory::{InventoryState, one_piece, with_n};
use super::logistics_own::OwnRows;
use super::logistics_photo::{ItemPhoto, KINDS, LIMIT, check};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Select, SelectOption, Sheet, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::Thumbs;
use crate::shared::own_field::{self, AddField, OwnValue};

/// A row of the item's own while the form is open.
#[derive(Clone, Copy)]
pub struct OwnField {
    pub(super) key: u32,
    /// Saved before: its name is its label.
    pub(super) known: bool,
    pub(super) name: RwSignal<String>,
    pub(super) says: OwnValue,
}

/// The photo the item will have.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Picture {
    #[default]
    None,
    /// The one it has.
    Old(String),
    /// Just sent, not the item's yet.
    New(Sent),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sent {
    pub drive_id: String,
    pub small: Option<String>,
    /// "uno-front.jpg", shown when the picture can't be (a HEIC).
    pub name: String,
    /// The picture on this device.
    pub url: Option<String>,
}

/// Kept by the section, so what was typed stays while the page behind changes.
#[derive(Clone, Copy)]
pub struct ItemForm {
    pub open: RwSignal<bool>,
    /// The item being changed; none for a new one.
    pub item: RwSignal<Option<Item>>,
    pub name: RwSignal<String>,
    pub category: RwSignal<String>,
    /// A category being made without leaving the form.
    pub new_category: CategoryForm,
    pub code: RwSignal<String>,
    pub total: RwSignal<String>,
    pub description: RwSignal<String>,
    pub fields: RwSignal<Vec<OwnField>>,
    pub picture: RwSignal<Picture>,
    /// The file on its way: "uno-front.jpg, 2.1 MB".
    pub sending: RwSignal<Option<String>>,
    /// Why the photo wasn't taken.
    pub photo_error: RwSignal<Option<String>>,
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    /// Add or Save was pressed: what is missing says so.
    pub tried: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    /// Add was pressed while the photo was on its way: it is saved once the photo is there.
    pub queued: RwSignal<bool>,
    /// What the database answered.
    pub refused: RwSignal<Option<NotSaved>>,
    /// The code the category gave; typed over, it no longer follows.
    given: RwSignal<String>,
    /// "Remove Arduino Uno?", with how many are lent.
    pub blocked: RwSignal<Option<(String, u32)>>,
    owner: StoredValue<Option<Owner>>,
    next: StoredValue<u32>,
}

impl ItemForm {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            open: RwSignal::new(false),
            item: RwSignal::new(None),
            name: text(),
            category: text(),
            new_category: CategoryForm::new(),
            code: text(),
            total: text(),
            description: text(),
            fields: RwSignal::new(Vec::new()),
            picture: RwSignal::new(Picture::None),
            sending: RwSignal::new(None),
            photo_error: RwSignal::new(None),
            file: StoredValue::new_local(None),
            tried: RwSignal::new(false),
            busy: RwSignal::new(false),
            queued: RwSignal::new(false),
            refused: RwSignal::new(None),
            given: text(),
            blocked: RwSignal::new(None),
            owner: StoredValue::new(Owner::current()),
            next: StoredValue::new(0),
        }
    }

    fn row(&self, f: &Field, known: bool) -> OwnField {
        self.next.update_value(|n| *n += 1);
        let make = || OwnField {
            key: self.next.get_value(),
            known,
            name: RwSignal::new(f.name.clone()),
            says: OwnValue::new(f.kind, &f.value, &f.choices),
        };
        // They live as long as the form, not as the button that added them.
        match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        }
    }

    /// A new item, in this category.
    pub fn add(&self, inv: &Inventory, category: Option<String>) {
        let code = inv.next_code(category.as_deref());
        self.start(None, category, code, "1".into());
    }

    pub fn edit(&self, item: Item) {
        let (category, code, total) = (item.category.clone(), item.code.clone(), item.total);
        self.start(Some(item), category, code, total.to_string());
    }

    fn start(&self, item: Option<Item>, category: Option<String>, code: String, total: String) {
        let old = item.clone().unwrap_or_default();
        self.fields
            .set(old.fields.iter().map(|f| self.row(f, true)).collect());
        self.name.set(old.name);
        self.description.set(old.description.unwrap_or_default());
        self.picture
            .set(old.photo.map_or(Picture::None, Picture::Old));
        self.given.set(if item.is_none() {
            code.clone()
        } else {
            String::new()
        });
        self.item.set(item);
        self.category.set(category.unwrap_or_default());
        self.new_category.of.set(None);
        self.code.set(code);
        self.total.set(total);
        self.sending.set(None);
        self.photo_error.set(None);
        self.file.set_value(None);
        self.tried.set(false);
        self.busy.set(false);
        self.queued.set(false);
        self.refused.set(None);
        self.open.set(true);
    }

    /// The category changed: an untouched code follows it.
    fn follow(&self, inv: &Inventory) {
        let next =
            inv.next_code(Some(self.category.get_untracked().as_str()).filter(|c| !c.is_empty()));
        if self.item.with_untracked(Option::is_none)
            && self
                .code
                .with_untracked(|c| self.given.with_untracked(|g| c == g || c.trim().is_empty()))
        {
            self.code.set(next.clone());
            self.given.set(next);
        }
    }

    /// The code to send: none when it is the one the category gives, or was left empty.
    pub fn own_code(&self) -> Option<String> {
        let code = tidy(&self.code.get_untracked());
        (!code.is_empty() && !self.given.with_untracked(|g| *g == code)).then_some(code)
    }

    pub fn rows(&self) -> Vec<Field> {
        self.fields.with_untracked(|l| {
            l.iter()
                .map(|f| Field {
                    name: tidy(&f.name.get_untracked()),
                    value: untrack(|| f.says.value()),
                    kind: f.says.kind.get_untracked(),
                    choices: untrack(|| f.says.options()),
                })
                .filter(|f| !f.name.is_empty())
                .collect()
        })
    }

    pub fn problems(&self, inv: &Inventory) -> Problems {
        let mut p = self.item.with(|item| {
            problems(
                inv,
                item.as_ref(),
                &self.name.get(),
                &self.code.get(),
                &self.total.get(),
            )
        });
        // The database knows what others did meanwhile.
        let same = |a: &str, b: &str| tidy(a).to_lowercase() == b.to_lowercase();
        self.refused.with(|r| match r {
            Some(NotSaved::Name(t)) if same(&self.name.get(), &t.name) => {
                p.name = Some(Why::Taken(t.clone()));
            }
            Some(NotSaved::Code(t)) if same(&self.code.get(), &t.code) => {
                if self.item.with(Option::is_some) {
                    p.code = Some(Why::Taken(t.clone()));
                } else if p.same.is_none() {
                    p.same = Some(t.clone());
                }
            }
            Some(NotSaved::Lent(n)) if number(&self.total.get()).is_some_and(|x| x < *n) => {
                p.total = Some(Why::Lent(*n));
            }
            _ => {}
        });
        p.field = self.fields.with(|l| {
            l.iter()
                .find(|f| f.name.with(|n| n.trim().is_empty()) && !f.says.value().is_empty())
                .map(|f| f.key)
        });
        p
    }
}

impl Default for ItemForm {
    fn default() -> Self {
        Self::new()
    }
}

/// Spaces cut and made one, as the database keeps it.
pub fn tidy(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How many were typed; nothing is 0. None when it isn't a number.
pub fn number(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.is_empty() {
        return Some(0);
    }
    s.parse().ok().filter(|n| *n <= 1_000_000)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    Missing,
    TooLong(u32),
    Taken(Taken),
    NotANumber,
    Lent(u32),
}

/// What stands in the way of saving.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Problems {
    pub name: Option<Why>,
    pub code: Option<Why>,
    pub total: Option<Why>,
    /// A new item whose code is this one's: the count goes there.
    pub same: Option<Taken>,
    /// A row of its own with something in it and no name.
    pub field: Option<u32>,
}

impl Problems {
    pub fn any(&self) -> bool {
        self.name.is_some() || self.code.is_some() || self.total.is_some() || self.field.is_some()
    }
}

fn problems(inv: &Inventory, item: Option<&Item>, name: &str, code: &str, total: &str) -> Problems {
    let (name, code) = (tidy(name), tidy(code));
    let taken = |i: &Item| Taken {
        id: i.id.clone(),
        name: i.name.clone(),
        code: i.code.clone(),
    };
    let others = || {
        inv.items
            .iter()
            .filter(|i| item.is_none_or(|o| o.id != i.id))
    };
    let same_name = |i: &&Item| i.name.to_lowercase() == name.to_lowercase();
    let has_code = others().find(|i| !code.is_empty() && i.code.eq_ignore_ascii_case(&code));
    let mut p = Problems::default();
    let kept = item.is_some_and(|o| o.name.to_lowercase() == name.to_lowercase());
    p.name = if name.is_empty() {
        Some(Why::Missing)
    } else if name.chars().count() > 120 {
        Some(Why::TooLong(120))
    } else {
        others()
            .find(same_name)
            .filter(|_| !kept)
            .map(|i| Why::Taken(taken(i)))
    };
    match (has_code, item) {
        (Some(i), Some(_)) => p.code = Some(Why::Taken(taken(i))),
        (Some(i), None) => p.same = Some(taken(i)),
        _ if code.chars().count() > 24 => p.code = Some(Why::TooLong(24)),
        _ => {}
    }
    p.total = match number(total) {
        None => Some(Why::NotANumber),
        Some(n) => item.filter(|o| n < o.lent).map(|o| Why::Lent(o.lent)),
    };
    p
}

fn say(lang: Lang, why: &Why, of_code: bool) -> String {
    match why {
        Why::Missing => t(lang, "itf-no-name", None),
        Why::TooLong(n) => with_n(lang, "itf-too-long", *n),
        Why::NotANumber => t(lang, "itf-not-a-number", None),
        Why::Lent(n) => with_n(lang, "itf-fewer", *n),
        Why::Taken(x) => {
            let mut a = FluentArgs::new();
            a.set("name", x.name.clone());
            a.set("code", one_piece(&x.code));
            let key = if of_code {
                "itf-code-taken"
            } else {
                "itf-name-taken"
            };
            t(lang, key, Some(&a))
        }
    }
}

/// Why the photo wasn't taken, with its code.
pub fn photo_refused(lang: Lang, code: &str, mb: f64) -> String {
    let mut a = FluentArgs::new();
    match code {
        "F-413" => {
            a.set("mb", format!("{:.0}", mb.max(1.0)));
            a.set("n", LIMIT);
            t(lang, "itf-photo-big", Some(&a))
        }
        "F-415" => t(lang, "itf-photo-kind", None),
        _ => {
            a.set("code", one_piece(code));
            t(lang, "itf-photo-stopped", Some(&a))
        }
    }
}

#[derive(Clone, Copy)]
pub struct FormActions {
    /// Sends `form.file`.
    pub send: Callback<()>,
    /// The photo is not wanted any more.
    pub drop: Callback<()>,
    pub save: Callback<()>,
    /// Saves the category being made, then picks it.
    pub save_category: Callback<()>,
    pub remove: Callback<()>,
}

/// The Category menu's last row.
const NEW: &str = "+";

#[component]
pub fn ItemFormView(
    form: ItemForm,
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    thumbs: Thumbs,
    actions: FormActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let is_new = Memo::new(move |_| form.item.with(Option::is_none));
    let known = move |f: &dyn Fn(&Inventory) -> Problems| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => f(inv),
            _ => f(&Inventory::default()),
        })
    };
    let wrong = Memo::new(move |_| known(&|inv| form.problems(inv)));
    let shown = move |of: fn(&Problems) -> &Option<Why>, of_code: bool| {
        Signal::derive(move || {
            wrong.with(|p| {
                of(p)
                    .as_ref()
                    // An empty name isn't an error before Add is pressed.
                    .filter(|w| form.tried.get() || matches!(w, Why::NotANumber))
                    .map(|w| say(ui.lang.get(), w, of_code))
            })
        })
    };
    // The code follows the category.
    Effect::new(move |was: Option<String>| {
        let now = form.category.get();
        if was.is_some_and(|w| w != now) && form.open.get_untracked() {
            state.with_untracked(|s| {
                if let InventoryState::Ready(inv) = s {
                    form.follow(inv);
                }
            });
        }
        now
    });
    let categories = Signal::derive(move || {
        let none = SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "itf-no-category", None),
        };
        std::iter::once(none)
            .chain(state.with(|s| {
                match s {
                    InventoryState::Ready(inv) => inv
                        .categories
                        .iter()
                        .map(|c| SelectOption {
                            value: c.id.clone(),
                            label: c.name.clone(),
                        })
                        .collect::<Vec<_>>(),
                    _ => vec![],
                }
            }))
            .chain(std::iter::once(SelectOption {
                value: NEW.into(),
                label: t(ui.lang.get(), "cat-new", None),
            }))
            .collect::<Vec<_>>()
    });
    let pick_category = Callback::new(move |v: String| {
        if v != NEW {
            form.new_category.of.set(None);
            form.category.set(v);
            return;
        }
        if form.new_category.of.with_untracked(Option::is_none) {
            form.new_category.open(None);
        }
        request_animation_frame(|| {
            if let Ok(Some(i)) = document().query_selector(".lg-form .lg-cat-name input")
                && let Ok(i) = i.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = i.focus();
            }
        });
    });

    // The photo.
    let picker = NodeRef::<leptos::html::Input>::new();
    let camera = NodeRef::<leptos::html::Input>::new();
    let on_pick = move |of: NodeRef<leptos::html::Input>| {
        let Some(i) = of.get_untracked() else { return };
        let file = i.files().and_then(|f| f.get(0));
        // Picking the same file again must count as a change.
        i.set_value("");
        let Some(f) = file else { return };
        let mb = f.size() / 1_000_000.0;
        if let Some(code) = check(&f.name(), f.size()) {
            form.photo_error
                .set(Some(photo_refused(ui.lang.get_untracked(), code, mb)));
            return;
        }
        form.photo_error.set(None);
        form.sending
            .set(Some(format!("{}, {:.1} MB", f.name(), mb.max(0.1))));
        form.file.set_value(Some(f));
        actions.send.run(());
    };
    let press = move |of: NodeRef<leptos::html::Input>| {
        Callback::new(move |_| {
            if let Some(i) = of.get_untracked() {
                i.click()
            }
        })
    };
    let on_way = Signal::derive(move || form.sending.with(Option::is_some));
    let photo = move || {
        let caption = move || {
            form.sending
                .get()
                .map(|n| view! { <p class="t-caption lg-copy lg-own" role="status">{n}</p> })
        };
        let picture = match form.picture.get() {
            Picture::None => {
                return if phone {
                    view! {
                        <div class="lg-form-photo">
                            <Button label=tr("itf-photo-take") kind=ButtonKind::Secondary busy=on_way on_click=press(camera) />
                            {move || (!on_way.get()).then(|| view! {
                                <Button label=tr("itf-photo-choose") kind=ButtonKind::Quiet on_click=press(picker) />
                            })}
                            {caption}
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="lg-form-photo">
                            <Button label=tr("itf-photo-add") kind=ButtonKind::Secondary busy=on_way on_click=press(picker) />
                            {caption}
                        </div>
                    }
                    .into_any()
                };
            }
            Picture::Old(p) => {
                let id = form
                    .item
                    .with_untracked(|i| i.as_ref().map(|i| i.id.clone()));
                view! { <ItemPhoto item=id.unwrap_or_default() photo=p thumbs=thumbs class="lg-photo-form" /> }
                    .into_any()
            }
            Picture::New(Sent { url: Some(u), .. }) => view! {
                <span class="lg-photo lg-photo-form" aria-hidden="true"><img src=u alt="" /></span>
            }
            .into_any(),
            Picture::New(s) => {
                view! { <p class="t-body lg-own lg-form-file">{s.name}</p> }.into_any()
            }
        };
        view! {
            <div class="lg-form-photo">
                {picture}
                <div class="lg-form-change">
                    <Button label=tr("itf-photo-change") kind=ButtonKind::Secondary busy=on_way on_click=press(picker) />
                    {move || (!on_way.get()).then(|| view! {
                        <Button label=tr("itf-photo-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                            form.photo_error.set(None);
                            actions.drop.run(());
                        }) />
                    })}
                </div>
                {caption}
            </div>
        }
        .into_any()
    };

    let failed = move || {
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
    // The code is another item's: what adding will do.
    let same = Memo::new(move |_| wrong.with(|p| p.same.clone()));
    let same_line = move || {
        let s = same.get()?;
        let mut a = FluentArgs::new();
        let name = tidy(&form.name.get());
        a.set("code", one_piece(&s.code));
        a.set("other", s.name.clone());
        a.set("n", number(&form.total.get()).unwrap_or(0));
        let drops = !name.is_empty() && name.to_lowercase() != s.name.to_lowercase();
        a.set("name", name);
        let key = if drops {
            "itf-same-code"
        } else {
            "itf-same-code-bare"
        };
        Some(view! {
            <p class="form-message t-label-regular lg-message" role="status">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), key, Some(&a))}</span>
            </p>
        })
    };
    let nameless = Signal::derive(move || wrong.with(|p| p.field).filter(|_| form.tried.get()));
    let category = move || {
        view! { <div class="lg-f-category"><Select label=tr("inv-category") options=categories value=form.category on_pick=pick_category /></div> }
    };
    let making = Memo::new(move |_| form.new_category.of.with(Option::is_some));
    let new_category = move || {
        let c = form.new_category;
        let close = Callback::new(move |_| c.of.set(None));
        making.get().then(|| view! {
            <form class="lg-f-new"
                on:submit=move |ev| { ev.prevent_default(); actions.save_category.run(()) }
                on:keydown=move |ev| if ev.key() == "Escape" { ev.stop_propagation(); ev.prevent_default(); close.run(()) }>
                <CategoryFields form=c state=state new=true in_item=true />
                <div class="lg-f-new-buttons">
                    <Button label=tr("cat-add") kind=ButtonKind::Secondary busy=Signal::derive(move || c.busy.get()) disabled=offline
                        on_click=actions.save_category />
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
                </div>
            </form>
        })
    };
    let code = move || {
        view! { <div class="lg-f-code"><TextField label=tr("inv-code") value=form.code error=shown(|p| &p.code, true) autocomplete="off" /></div> }
    };
    let total = move || {
        view! { <div class="lg-f-total"><TextField label=tr("it-how-many") value=form.total error=shown(|p| &p.total, false) inputmode="numeric" autocomplete="off" /></div> }
    };
    let body = view! {
        {failed}
        <p class="t-label lg-copy">{tr("inv-photo")}</p>
        <input type="file" accept=KINDS hidden node_ref=picker on:change=move |_| on_pick(picker) />
        {phone.then(|| view! {
            <input type="file" accept="image/*" capture="environment" hidden node_ref=camera on:change=move |_| on_pick(camera) />
        })}
        {photo}
        {move || form.photo_error.get().map(|e| view! { <p class="t-caption lg-form-why" role="alert">{e}</p> })}
        <TextField label=tr("itf-name") value=form.name error=shown(|p| &p.name, false) autocomplete="off" />
        <div class="lg-form-row">
            {if phone {
                view! { {category()}{total()}{new_category}{code()} }.into_any()
            } else {
                view! { {category()}{code()}{total()}{new_category} }.into_any()
            }}
        </div>
        {same_line}
        <div class="lg-form-about"><TextArea label=tr("inv-description") value=form.description /></div>
        <OwnRows form=form state=state nameless=nameless phone=phone />
        {move || (form.fields.with(Vec::len) < 20).then(|| view! {
            <div class="lg-form-more">
                <AddField kind=ButtonKind::Quiet
                    on_pick=Callback::new(move |kind| {
                        let f = form.row(&Field { kind, ..Field::default() }, false);
                        form.fields.update(|l| l.push(f));
                        // On to its name, which may be under what shows of the form.
                        request_animation_frame(|| {
                            if let Ok(all) = document().query_selector_all(".lg-own-name input")
                                && let Some(i) = all.item(all.length().saturating_sub(1))
                                && let Ok(i) = i.dyn_into::<web_sys::HtmlElement>()
                            {
                                let _ = i.focus();
                            }
                        });
                    }) />
            </div>
        })}
    };
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        form.item.with(|i| match i {
            Some(i) => {
                let mut a = FluentArgs::new();
                a.set("name", i.name.clone());
                t(lang, "itf-edit", Some(&a))
            }
            None => t(lang, "inv-add", None),
        })
    });
    let word = Signal::derive(move || {
        let lang = ui.lang.get();
        match (is_new.get(), same.get()) {
            (false, _) => t(lang, "itf-save", None),
            (true, None) => t(lang, "itf-add", None),
            (true, Some(s)) => {
                let mut a = FluentArgs::new();
                a.set("name", s.name);
                t(lang, "itf-add-to", Some(&a))
            }
        }
    });
    let busy = Signal::derive(move || form.busy.get() || form.queued.get());
    let save =
        move || view! { <Button label=word busy=busy disabled=offline on_click=actions.save /> };
    let remove = move || {
        (!is_new.get()).then(|| {
            view! {
                <Button label=tr("itf-remove") kind=ButtonKind::Destructive disabled=Signal::derive(move || busy.get() || offline.get())
                    on_click=actions.remove />
            }
        })
    };
    let close = Callback::new(move |_| form.open.set(false));
    if phone {
        view! {
            <div class="lg lg-phone lg-full lg-form-page">
                <div class="lg-main">
                    <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=close /></nav>
                    <h1 class="t-large-title lg-title lg-own">{title}</h1>
                    <div class="lg-form">
                        {body}
                        {move || (!is_new.get()).then(|| view! { <div class="lg-form-more">{remove()}</div> })}
                    </div>
                </div>
                <div class="lg-foot lg-foot-wide">{save()}</div>
            </div>
        }
        .into_any()
    } else {
        view! {
            <Sheet open=form.open title=title form=true wide=true
                actions=Box::new(move || view! {
                    {remove}
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
                    {save()}
                }.into_any())>
                <div class="lg-form">{body}</div>
            </Sheet>
        }
        .into_any()
    }
}

/// "Remove Arduino Uno?" (339:43213): not while some are lent.
#[component]
pub fn RemoveBlocked(
    blocked: RwSignal<Option<(String, u32)>>,
    on_loans: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(blocked.with_untracked(Option::is_some));
    // The words stay while the dialog closes.
    let last = RwSignal::new(blocked.get_untracked().unwrap_or_default());
    Effect::new(move |_| {
        if let Some(b) = blocked.get() {
            last.set(b);
            open.set(true);
        }
    });
    Effect::new(move |_| {
        if !open.get() && blocked.with_untracked(Option::is_some) {
            blocked.set(None);
        }
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", last.with(|l| l.0.clone()));
        t(ui.lang.get(), "itf-remove-title", Some(&a))
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                {on_loans.map(|go| view! {
                    <Button label=tr("itf-open-loans") kind=ButtonKind::Secondary on_click=Callback::new(move |_| { open.set(false); go.run(()) }) />
                })}
            }.into_any())>
            <p class="t-body lg-ink">{move || with_n(ui.lang.get(), "itf-remove-lent", last.with(|l| l.1))}</p>
        </Sheet>
    }
}

/// Debug pages: `#itf-*`, with Figma's samples, over the inventory.
#[cfg(debug_assertions)]
#[component]
pub fn ItemFormPreview(state: String) -> impl IntoView {
    use super::logistics_inventory::InventoryPreview;
    use super::logistics_sample as sample;
    use wameedh_core::ErrorCode;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut inv = sample::inventory(lang, "form");
    let form = ItemForm::new();
    let uno = inv.item("MCU-001").cloned().unwrap_or_default();
    let filled = |form: ItemForm| {
        form.name.set("Arduino Uno".into());
        form.total.set("15".into());
    };
    let picture = Picture::New(Sent {
        drive_id: "d".into(),
        small: None,
        name: "uno-front.jpg".into(),
        url: None,
    });
    let pc = crate::screens::shell::use_pc();
    let names = state == "names";
    if names {
        sample::with_names(lang, &mut inv);
    }
    // Figma opens the names while adding on PC, while editing on a phone.
    let editing = (names && !pc.get_untracked())
        || matches!(
            state.as_str(),
            "own" | "order" | "codetaken" | "fewer" | "remove" | "edit"
        );
    if editing {
        let mut u = uno.clone();
        if matches!(state.as_str(), "own" | "order") {
            sample::with_fields(lang, &mut inv);
            if state == "order" {
                sample::with_voltage(lang, &mut inv);
            }
            u = inv.item("MCU-001").cloned().unwrap_or_default();
        }
        form.edit(u);
    } else {
        // Figma adds the Arduino Uno: it isn't there yet.
        if !matches!(
            state.as_str(),
            "new" | "there" | "category" | "newcategory" | "categorythere"
        ) {
            inv.items.retain(|i| i.id != "MCU-001");
        }
        form.add(&inv, Some("MCU".into()));
        form.total.set("15".into());
    }
    match state.as_str() {
        "filled" | "saving" => {
            filled(form);
            form.code.set("MCU-001".into());
            form.description
                .set(uno.description.clone().unwrap_or_default());
            form.picture.set(picture);
            form.busy.set(state == "saving");
        }
        "uploading" => {
            filled(form);
            form.code.set("MCU-001".into());
            form.sending.set(Some("uno-front.jpg, 2.1 MB".into()));
        }
        "big" | "wrong" | "stopped" => {
            filled(form);
            form.code.set("MCU-001".into());
            let code = match state.as_str() {
                "big" => "F-413",
                "wrong" => "F-415",
                _ => "F-502",
            };
            form.photo_error.set(Some(photo_refused(lang, code, 31.2)));
        }
        "noname" => {
            form.tried.set(true);
        }
        "there" => {
            filled(form);
            form.code.set("MCU-005".into());
            form.tried.set(true);
        }
        "notsaved" => {
            filled(form);
            form.code.set("MCU-001".into());
            form.description
                .set(uno.description.clone().unwrap_or_default());
            form.picture.set(picture);
            form.refused.set(Some(NotSaved::Error(ErrorCode::D500)));
        }
        "other" => {
            filled(form);
            form.code.set("MCU-002".into());
            form.description
                .set(uno.description.clone().unwrap_or_default());
            form.picture.set(picture);
        }
        "newfield" => {
            filled(form);
            form.code.set("MCU-001".into());
            let f = form.row(
                &Field {
                    value: "5 V".into(),
                    ..Field::default()
                },
                false,
            );
            form.fields.update(|l| l.push(f));
            form.tried.set(true);
        }
        "names" => {
            if !editing {
                filled(form);
                form.code.set("MCU-001".into());
            }
            let f = form.row(&Field::default(), false);
            form.fields.update(|l| l.push(f));
        }
        "kinds" => {
            filled(form);
            form.code.set("MCU-001".into());
            for f in own_field::sample(lang) {
                let f = Field {
                    name: f.0,
                    kind: f.1,
                    value: f.2,
                    choices: f.3,
                };
                let f = form.row(&f, false);
                form.fields.update(|l| l.push(f));
            }
        }
        "newcategory" | "categorythere" => {
            let c = form.new_category;
            c.open(None);
            if state == "newcategory" {
                c.name.set(sample::soldering(lang));
                c.code.set("SOL".into());
            } else {
                let sensors = inv.categories.iter().find(|c| c.code == "SEN");
                c.name
                    .set(sensors.map(|c| c.name.clone()).unwrap_or_default());
                c.code.set("SNS".into());
                c.tried.set(true);
            }
        }
        "codetaken" => {
            form.code.set("MCU-002".into());
            form.tried.set(true);
        }
        "fewer" => {
            form.total.set("2".into());
            form.tried.set(true);
        }
        "remove" => {
            form.open.set(false);
            form.blocked.set(Some(("Arduino Uno".into(), 3)));
        }
        _ => {}
    }
    if let Picture::New(mut s) = form.picture.get_untracked() {
        // The design's stand-in picture.
        s.url = Some(sample::photo_url("4"));
        form.picture.set(Picture::New(s));
    }
    let nothing = Callback::new(|_: ()| ());
    let actions = FormActions {
        send: nothing,
        drop: Callback::new(move |_| form.picture.set(Picture::None)),
        save: Callback::new(move |_| form.tried.set(true)),
        save_category: Callback::new(move |_| form.new_category.tried.set(true)),
        remove: nothing,
    };
    let thumbs = sample::thumbs();
    // Pressed once it is drawn.
    let press = match state.as_str() {
        "names" => ".lg-own-name input",
        "order" => ".lg-own-field:nth-child(2) .lg-own-handle",
        "category" => ".lg-f-category button",
        _ => "",
    };
    if !press.is_empty() {
        let press = move || {
            if let Ok(Some(e)) = document().query_selector(press)
                && let Ok(e) = e.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = e.focus();
                e.click();
            }
        };
        set_timeout(press, std::time::Duration::from_millis(300));
    }
    let st = StoredValue::new(InventoryState::Ready(inv));
    let blocked = state == "remove";
    let view_form = move |phone: bool| {
        view! {
            <ItemFormView form=form state=Signal::stored(st.get_value()) phone=phone offline=Signal::stored(false)
                thumbs=thumbs actions=actions />
        }
    };
    view! {
        <Show when=move || pc.get() || blocked fallback=move || view! { <div class="edit-phone">{view_form(true)}</div> }>
            <InventoryPreview state="closed".to_string() />
            {(!blocked).then(|| view_form(false))}
            <RemoveBlocked blocked=form.blocked on_loans=Some(nothing) />
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::Category;

    fn inventory() -> Inventory {
        let item = |code: &str, name: &str, total, lent| Item {
            id: code.into(),
            code: code.into(),
            name: name.into(),
            category: Some("m".into()),
            total,
            lent,
            ..Default::default()
        };
        Inventory {
            edits: true,
            categories: vec![Category {
                id: "m".into(),
                code: "MCU".into(),
                name: "Microcontrollers".into(),
            }],
            items: vec![
                item("MCU-001", "Arduino Uno", 15, 3),
                item("MCU-002", "ESP32", 6, 2),
            ],
            ..Default::default()
        }
    }

    #[test]
    fn a_new_item_needs_a_name_of_its_own() {
        let inv = inventory();
        let p = problems(&inv, None, "  ", "MCU-003", "");
        assert_eq!(p.name, Some(Why::Missing));
        assert!(p.any() && p.total.is_none() && p.same.is_none());
        let p = problems(&inv, None, " arduino   UNO ", "MCU-003", "4");
        assert!(matches!(p.name, Some(Why::Taken(t)) if t.id == "MCU-001"));
        assert!(!problems(&inv, None, "Arduino Mega", "", "4").any());
    }

    #[test]
    fn a_new_item_with_a_known_code_goes_into_that_one() {
        let p = problems(&inventory(), None, "ESP32 DevKit", "mcu-002", "4");
        assert!(!p.any());
        assert_eq!(p.same.map(|t| t.name).as_deref(), Some("ESP32"));
    }

    #[test]
    fn an_edited_item_keeps_its_own_name_and_code() {
        let inv = inventory();
        let uno = &inv.items[0];
        assert!(!problems(&inv, Some(uno), "ARDUINO UNO", "MCU-001", "15").any());
        let p = problems(&inv, Some(uno), "Arduino Uno", "MCU-002", "2");
        assert!(matches!(p.code, Some(Why::Taken(t)) if t.name == "ESP32"));
        assert_eq!(p.total, Some(Why::Lent(3)), "three are lent");
        assert!(p.same.is_none());
    }

    #[test]
    fn how_many_is_a_number() {
        assert_eq!(number(" 12 "), Some(12));
        assert_eq!(number(""), Some(0));
        for no in ["-1", "2.5", "a", "2000000"] {
            assert_eq!(number(no), None, "{no}");
        }
    }
}
